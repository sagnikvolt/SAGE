//! Is there a newer SAGE? Once a day, and when the user asks, a short-lived copy of this program looks up the number
//! of the newest release on GitHub and writes it down, with the short list of what is new in it. No program is
//! downloaded or installed, and nothing about the user or the PC is sent. `paintings` gets pictures in the same way. The Microsoft Store updates its own copy, so that one never asks.
use crate::{data_file, shell, store};
use std::fs;
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, PostQuitMessage, MSG, SW_SHOWNORMAL};

/// Starts the program only to look.
pub const LOOK: &str = "--check-update";
const HOST: PCWSTR = w!("github.com");
const PATH: PCWSTR = w!("/sagnikvolt/SAGE/releases/latest");
// Fixed, so that no answer from the internet can choose what is opened
const GET: PCWSTR = w!("https://sage.sagniknath.in");
const NEWS: PCWSTR = w!("https://github.com/sagnikvolt/SAGE/releases/latest");
const STORE: PCWSTR = w!("ms-windows-store://pdp/?ProductId=9NRFV1GZC93R");

/// Where the list of news of every version lies.
const FILES: PCWSTR = w!("raw.githubusercontent.com");
const SITE: PCWSTR = w!("sage.sagniknath.in");
/// Of this version, built in.
const OWN_NEWS: &str = include_str!("../news.txt");
const MOST_NEWS: usize = 8 * 1024;

const HOUR: u64 = 3600;

pub type Version = [u32; 3];

/// "0.1.2", and nothing else.
fn version(text: &str) -> Option<Version> {
    let mut parts = text.trim().split('.').map(|p| {
        let plain = !p.is_empty() && p.len() <= 6 && p.bytes().all(|b| b.is_ascii_digit());
        if plain { p.parse().ok() } else { None }
    });
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

/// The release that GitHub's answer leads to: ".../releases/tag/v0.1.2".
fn release(address: &str) -> Option<Version> {
    version(address.rsplit_once("/releases/tag/v")?.1)
}

pub fn name(v: Version) -> String {
    format!("{}.{}.{}", v[0], v[1], v[2])
}

pub fn own() -> Version {
    version(env!("CARGO_PKG_VERSION")).unwrap_or_default()
}

/// What is new in a version, next to the one before it.
#[derive(Clone, PartialEq, Debug)]
pub struct Table {
    pub old: String,
    pub new: String,
    /// A sign, a name, how it was and how it is.
    pub rows: Vec<[String; 4]>,
}

impl Table {
    /// Lines of "sign | name | before | now" after one with the two versions. It may come from the internet:
    /// it is only ever shown as words, and only so many of them.
    fn read(text: &str) -> Option<Table> {
        let cell = |s: &str, most: usize| -> String {
            // Without what could turn the order of letters around
            let odd = |c: char| c.is_control() || matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}');
            s.trim().chars().filter(|&c| !odd(c)).take(most).collect()
        };
        let mut lines = text.trim_start_matches('\u{FEFF}').lines();
        let (old, new) = lines.next()?.split_once('|')?;
        let rows: Vec<_> = lines.filter_map(|l| {
            let parts: Vec<&str> = l.split('|').collect();
            let [sign, name, was, is] = parts[..] else { return None };
            Some([cell(sign, 6), cell(name, 40), cell(was, 40), cell(is, 64)])
        }).take(12).collect();
        (!rows.is_empty()).then_some(Table { old: name(version(old)?), new: name(version(new)?), rows })
    }
}

/// What this version brings, or the newer one, if that is known.
pub fn table(newer: Option<Version>) -> Option<Table> {
    let Some(v) = newer else { return Table::read(OWN_NEWS) };
    Table::read(&fs::read_to_string(data_file("news")).ok()?).filter(|t| t.new == name(v))
}

/// What `sage.update` holds.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Known {
    /// When it was last tried, in seconds since 1970. 0 is never.
    pub tried: u64,
    pub worked: bool,
    pub latest: Option<Version>,
    /// The version that the user already heard about.
    pub told: Option<Version>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

impl Known {
    pub fn load() -> Self {
        Self::read(&fs::read_to_string(data_file("update")).unwrap_or_default())
    }

    fn read(text: &str) -> Self {
        let value = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='));
        Known {
            tried: value("tried").and_then(|v| v.trim().parse().ok()).unwrap_or(0),
            worked: value("worked") == Some("1"),
            latest: value("latest").and_then(version),
            told: value("told").and_then(version),
        }
    }

    fn write(&self) -> String {
        let mut text = format!("tried={}\nworked={}\n", self.tried, self.worked as u8);
        for (key, v) in [("latest", self.latest), ("told", self.told)] {
            if let Some(v) = v {
                text += &format!("{key}={}\n", name(v));
            }
        }
        text
    }

    fn save(&self) {
        let _ = fs::write(data_file("update"), self.write());
    }

    /// The version to get, if there is a newer one.
    pub fn newer(&self) -> Option<Version> {
        self.latest.filter(|&v| v > own())
    }

    /// Once a day; sooner if there was no connection.
    fn due(&self, now: u64) -> bool {
        let pause = if self.worked { 24 * HOUR } else { 4 * HOUR };
        self.tried > now || now - self.tried >= pause
    }

    /// "today", in words.
    pub fn when(&self) -> String {
        let some = |n: u64, what: &str| format!("{n} {what}{} ago", if n == 1 { "" } else { "s" });
        match now().saturating_sub(self.tried) {
            s if s < 90 => "just now".into(),
            s if s < HOUR => some(s / 60, "minute"),
            s if s < 24 * HOUR => some(s / HOUR, "hour"),
            s => some(s / (24 * HOUR), "day"),
        }
    }
}

/// The user knows about this version now.
pub fn told(v: Version) {
    let mut known = Known::load();
    if known.told != Some(v) {
        known.told = Some(v);
        known.save();
    }
}

/// Does this copy look for itself?
pub fn own_way() -> bool {
    store::folder().is_none()
}

/// Looks in another process, so that what Windows loads for it is gone again afterwards.
pub fn look() -> Option<Child> {
    let exe = std::env::current_exe().ok()?;
    Command::new(exe).arg(LOOK).spawn().ok()
}

/// Windows shows a waiting pointer until a new program takes its first message.
pub fn no_waiting() {
    unsafe {
        PostQuitMessage(0);
        let _ = GetMessageW(&mut MSG::default(), None, 0, 0);
    }
}

/// A file of at most this size, from SAGE's own page or from the source, both on GitHub's servers. Some providers do not
/// reach every address of the second; the one that worked last is asked first.
pub fn fetch_either(page: &str, source: &str, most: usize) -> Option<Vec<u8>> {
    static PAGE_FIRST: AtomicBool = AtomicBool::new(true);
    let from = |on_page: bool| {
        let path = HSTRING::from(if on_page { page } else { source });
        let found = fetch(if on_page { SITE } else { FILES }, PCWSTR(path.as_ptr()), most).ok();
        if found.is_some() {
            PAGE_FIRST.store(on_page, Relaxed);
        }
        found
    };
    let first = PAGE_FIRST.load(Relaxed);
    from(first).or_else(|| from(!first))
}

/// What that process does.
pub fn look_here() {
    no_waiting();
    if !own_way() {
        return;
    }
    let found = ask(HOST, PATH).ok().and_then(|address| release(&address));
    let mut known = Known::load();
    (known.tried, known.worked) = (now(), found.is_some());
    known.latest = found.or(known.latest);
    if let Some(v) = known.newer().filter(|&v| table(Some(v)).is_none()) {
        // Only numbers go into the address, and only what can be read as such a list is kept
        let v = name(v);
        let text = fetch_either(&format!("/news/{v}.txt"), &format!("/sagnikvolt/SAGE/v{v}/news.txt"), MOST_NEWS).and_then(|bytes| String::from_utf8(bytes).ok());
        if let Some(text) = text.filter(|t| Table::read(t).is_some_and(|t| t.new == v)) {
            let _ = fs::write(data_file("news"), text);
        }
    }
    known.save();
}

struct Handle(*mut core::ffi::c_void);

impl Handle {
    fn new(h: *mut core::ffi::c_void) -> Result<Self> {
        if h.is_null() { Err(windows::core::Error::from_win32()) } else { Ok(Handle(h)) }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            let _ = WinHttpCloseHandle(self.0);
        }
    }
}

/// Asks for a page. It is not followed anywhere else, and nothing but the page's address is sent.
fn request<T>(host: PCWSTR, path: PCWSTR, how: PCWSTR, take: impl FnOnce(&Handle) -> Result<T>) -> Result<T> {
    unsafe {
        let session = Handle::new(WinHttpOpen(w!("SAGE"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, None, None, 0))?;
        WinHttpSetTimeouts(session.0, 8000, 4000, 8000, 8000)?;
        let server = Handle::new(WinHttpConnect(session.0, host, INTERNET_DEFAULT_HTTPS_PORT, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            server.0, how, path, None, None, std::ptr::null(), WINHTTP_FLAG_SECURE,
        ))?;
        let off = WINHTTP_DISABLE_REDIRECTS | WINHTTP_DISABLE_COOKIES;
        WinHttpSetOption(Some(request.0), WINHTTP_OPTION_DISABLE_FEATURE, Some(&off.to_ne_bytes()))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut())?;
        take(&request)
    }
}

/// A file of at most this size. Longer ones are refused.
fn fetch(host: PCWSTR, path: PCWSTR, most: usize) -> Result<Vec<u8>> {
    request(host, path, w!("GET"), |request| unsafe {
        let (mut status, mut size) = (0u32, 4);
        let what = WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER;
        WinHttpQueryHeaders(request.0, what, None, Some((&mut status as *mut u32).cast()), &mut size, std::ptr::null_mut())?;
        let mut all = Vec::new();
        while status == 200 {
            let (mut part, mut read) = ([0u8; 16 * 1024], 0);
            WinHttpReadData(request.0, part.as_mut_ptr().cast(), part.len() as u32, &mut read)?;
            all.extend_from_slice(&part[..read as usize]);
            if read == 0 && !all.is_empty() {
                return Ok(all);
            }
            if read == 0 || all.len() > most {
                break;
            }
        }
        Err(windows::Win32::Foundation::E_FAIL.into())
    })
}

/// Where a page leads to.
fn ask(host: PCWSTR, path: PCWSTR) -> Result<String> {
    request(host, path, w!("HEAD"), |request| unsafe {
        let (mut text, mut size) = ([0u16; 1024], 2048);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_LOCATION, None, Some(text.as_mut_ptr().cast()), &mut size, std::ptr::null_mut())?;
        Ok(String::from_utf16_lossy(&text[..(size as usize / 2).min(text.len())]))
    })
}

pub fn site() {
    open(GET);
}

fn open(address: PCWSTR) {
    unsafe { ShellExecuteW(None, w!("open"), address, None, None, SW_SHOWNORMAL) };
}

/// Opens the page to download it from, or its page in the Store.
pub fn get() {
    open(if own_way() { GET } else { STORE });
}

/// What changed in the newest one.
pub fn news() {
    open(NEWS);
}

/// The wallpaper's part: looks when it is time, and tells about a new version once.
#[derive(Default)]
pub struct Watch {
    looking: Option<Child>,
    /// Steps of half a second until the next thought about it.
    rest: u32,
}

impl Watch {
    pub fn new() -> Self {
        Watch { looking: None, rest: 60 } // not while Windows is still starting
    }

    /// Called about twice a second. Returns whether the user was told of a new version.
    pub fn step(&mut self, on: bool, control: windows::Win32::Foundation::HWND) -> bool {
        if let Some(child) = &mut self.looking {
            if matches!(child.try_wait(), Ok(None)) {
                return false;
            }
            (self.looking, self.rest) = (None, 0);
        }
        if self.rest > 0 {
            self.rest -= 1;
            return false;
        }
        self.rest = 600;
        if !on || !own_way() {
            return false;
        }
        let known = Known::load();
        if known.due(now()) {
            self.looking = look();
        } else if let Some(v) = known.newer().filter(|&v| known.told != Some(v)) {
            if shell::is_locked() {
                self.rest = 20; // nobody would see it
            } else {
                shell::notify(control, &format!("SAGE {} is ready", name(v)), "Click to see how to get it. Your settings stay as they are.");
                told(v);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(version("0.1.10"), Some([0, 1, 10]));
        assert!(version("0.1.10") > version("0.1.9"));
        for bad in ["", "1", "1.2", "1.2.3.4", "1.2.x", "v1.2.3", "+1.2.3", "1.2.3-beta", "1.2.99999999", "1..3"] {
            assert_eq!(version(bad), None, "{bad}");
        }
        assert_eq!(release("https://github.com/sagnikvolt/SAGE/releases/tag/v0.1.1"), Some([0, 1, 1]));
        assert_eq!(release("https://github.com/sagnikvolt/SAGE/releases"), None);
        assert_eq!(release("https://github.com/sagnikvolt/SAGE/releases/tag/v1.0.0/../../x"), None);
        assert_ne!(own(), [0; 3]);
    }

    #[test]
    fn known_versions() {
        let own = own();
        let next = [own[0], own[1], own[2] + 1];
        let mut k = Known { tried: 1000, worked: true, latest: Some(next), told: None };
        assert_eq!(Known::read(&k.write()), k);
        assert_eq!(k.newer(), Some(next));
        for same_or_older in [own, [0, 0, 9]] {
            k.latest = Some(same_or_older);
            assert_eq!(k.newer(), None);
        }
        assert_eq!(Known::read("rubbish\nlatest=<b>\ntried=-4"), Known::default());
        assert!(Known::default().due(now()));
        assert!(!k.due(1000 + 23 * HOUR) && k.due(1000 + 24 * HOUR));
        assert!(k.due(10)); // the PC's clock was put back
        k.worked = false;
        assert!(!k.due(1000 + 3 * HOUR) && k.due(1000 + 4 * HOUR));
    }

    #[test]
    fn tables() {
        // The list that is built in belongs to this version
        let t = table(None).unwrap();
        assert_eq!(t.new, name(own()));
        assert!(t.rows.len() >= 3 && t.rows.iter().flatten().all(|c| !c.is_empty()));
        for bad in ["", "hello", "0.1.2 | 0.1.3", "a | b\nx | y | z | w", "0.1.2 | 0.1.3\n<script>"] {
            assert_eq!(Table::read(bad), None, "{bad}");
        }
        let long = format!("0.1.2|0.1.3\n{}", format!("x|{}|\u{202E}b|c\u{7}\n", "n".repeat(500)).repeat(50));
        let t = Table::read(&long).unwrap();
        assert_eq!((t.rows.len(), t.rows[0][1].len(), &t.rows[0][2][..], &t.rows[0][3][..]), (12, 40, "b", "c"));
    }

    #[test]
    #[ignore = "needs the internet"]
    fn online() {
        let address = ask(HOST, PATH).unwrap();
        println!("{address} -> {:?}", release(&address));
        assert!(release(&address).is_some());
        let file = fetch(FILES, w!("/sagnikvolt/SAGE/v0.1.1/LICENSE"), MOST_NEWS).unwrap();
        println!("{} bytes", file.len());
        assert!(fetch(FILES, w!("/sagnikvolt/SAGE/v0.1.1/nothing-here.txt"), MOST_NEWS).is_err());
        assert!(fetch(FILES, w!("/sagnikvolt/SAGE/v0.1.1/src/scenes.hlsl"), MOST_NEWS).is_err()); // too long
        assert!(ask(w!("sage.invalid"), PATH).is_err());
        assert!(ask(w!("expired.badssl.com"), w!("/")).is_err());
    }
}
