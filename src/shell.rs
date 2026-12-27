//! Everything that touches Explorer: the desktop window, the tray icon and its menu.
use crate::{clock, store, Settings, ALL_BARS, FPS, QUALITY, SCENES};
use windows::core::{w, Result, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::*;
use windows::Win32::System::StationsAndDesktops::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::Shell::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
/// The gallery sends one of the IDs below in WPARAM.
pub const WM_CHANGE: u32 = WM_APP + 2;
/// The gallery asks for the current settings; the answer is `Settings::pack`, `Settings::pack_bars` if WPARAM is 1,
/// or `Settings::pack_spots` if it is 2.
pub const WM_QUERY: u32 = WM_APP + 3;
pub const CONTROL_CLASS: PCWSTR = w!("SageControl");
pub const GALLERY_CLASS: PCWSTR = w!("SageGallery");

pub const ID_QUIT: u32 = 1;
pub const ID_PAUSE: u32 = 2;
pub const ID_BATTERY: u32 = 3;
pub const ID_AUTOSTART: u32 = 4;
pub const ID_OPEN: u32 = 5;
pub const ID_H24: u32 = 6;
pub const ID_DATE: u32 = 7;
/// The use of the PC in every scene.
pub const ID_ALL_BARS: u32 = 8;
/// All widgets.
pub const ID_WIDGETS: u32 = 9;
/// The widget with the battery.
pub const ID_CHARGE: u32 = 10;
/// Puts the widgets of the current scene back where they belong.
pub const ID_PUT_BACK: u32 = 11;
/// Added to a switch's ID to set it, instead of flipping it. Repeating these is harmless.
pub const SET_OFF: u32 = 1 << 16;
pub const SET_ON: u32 = 2 << 16;
/// Marks a command that holds a clock position instead of one of the other IDs. See `spot_id`.
const ID_SPOT: u32 = 1 << 31;
pub const ID_SCENE: u32 = 100;
pub const ID_FPS: u32 = 200;
pub const ID_QUALITY: u32 = 300;
pub const ID_CLOCK: u32 = 400;
pub const ID_PLACE: u32 = 500;
pub const ID_SIZE: u32 = 600;
/// The usage bars in one scene.
pub const ID_BARS: u32 = 700;

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_NAME: PCWSTR = w!("SAGE");

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// ---- desktop ----

pub struct Desktop {
    parent: HWND,
    /// Windows 11 24H2 and later: the icon view, which our window must sit directly beneath.
    icons: Option<HWND>,
}

/// Whether the user left animations on in Windows.
pub fn animations() -> bool {
    let mut on = TRUE;
    unsafe {
        let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some((&mut on as *mut BOOL).cast()), Default::default());
    }
    on.as_bool()
}

/// Finds the window to draw in, between the static wallpaper and the icons.
pub fn find_desktop() -> Result<Desktop> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), None)?;
        // Undocumented but long-standing: asks Explorer to split the wallpaper from the icons.
        SendMessageTimeoutW(progman, 0x052C, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, None);

        // 24H2+: Progman itself holds both the icon view and the wallpaper window.
        let ex = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32;
        if ex & WS_EX_NOREDIRECTIONBITMAP.0 != 0 {
            let icons = FindWindowExW(progman, None, w!("SHELLDLL_DefView"), None)?;
            return Ok(Desktop { parent: progman, icons: Some(icons) });
        }

        // Older: the wallpaper is the top-level WorkerW just behind the one holding the icons.
        let mut top = HWND::default();
        while let Ok(next) = FindWindowExW(None, top, None, None) {
            top = next;
            if FindWindowExW(top, None, w!("SHELLDLL_DefView"), None).is_ok() {
                let worker = FindWindowExW(None, top, w!("WorkerW"), None)?;
                return Ok(Desktop { parent: worker, icons: None });
            }
        }
        Err(E_FAIL.into())
    }
}

pub fn create_behind_icons(desktop: &Desktop, class: PCWSTR, inst: HINSTANCE, monitor: &RECT, solid: u8) -> Result<HWND> {
    unsafe {
        let mut origin = [POINT { x: monitor.left, y: monitor.top }];
        MapWindowPoints(None, desktop.parent, &mut origin);
        // The new desktop is composited, so children only show up if they are layered.
        let ex = if desktop.icons.is_some() { WS_EX_LAYERED } else { WINDOW_EX_STYLE(0) };
        let hwnd = CreateWindowExW(
            ex, class, None, WS_CHILD, origin[0].x, origin[0].y,
            monitor.right - monitor.left, monitor.bottom - monitor.top, desktop.parent, None, inst, None,
        )?;
        if let Some(icons) = desktop.icons {
            SetLayeredWindowAttributes(hwnd, COLORREF(0), solid, LWA_ALPHA)?;
            SetWindowPos(hwnd, icons, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)?;
        }
        let _ = ShowWindow(hwnd, SW_SHOWNA);
        Ok(hwnd)
    }
}

/// How solid a window behind the icons is. Older desktops show it as it is.
pub fn set_solid(hwnd: HWND, solid: f32) {
    unsafe {
        if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_LAYERED.0 != 0 {
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), (solid * 255.0).round() as u8, LWA_ALPHA);
        }
    }
}

pub fn monitors() -> Vec<RECT> {
    unsafe extern "system" fn add(_: HMONITOR, _: HDC, rect: *mut RECT, out: LPARAM) -> BOOL {
        (*(out.0 as *mut Vec<RECT>)).push(*rect);
        TRUE
    }
    let mut out: Vec<RECT> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(add), LPARAM(&mut out as *mut _ as isize));
    }
    out
}

/// The parts of the main monitor: all of it, and without the taskbar.
pub fn main_monitor() -> Option<(RECT, RECT)> {
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { GetMonitorInfoW(MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY), &mut info).as_bool() }
        .then_some((info.rcMonitor, info.rcWork))
}

/// Samples a grid of points: is the desktop the topmost thing at any of them?
pub fn desktop_visible(m: &RECT) -> bool {
    const COLS: i32 = 12;
    const ROWS: i32 = 8;
    let (w, h) = (m.right - m.left, m.bottom - m.top);
    (0..COLS * ROWS).any(|i| unsafe {
        let pt = POINT {
            x: m.left + w * (2 * (i % COLS) + 1) / (2 * COLS),
            y: m.top + h * (2 * (i / COLS) + 1) / (2 * ROWS),
        };
        let root = GetAncestor(WindowFromPoint(pt), GA_ROOT);
        let mut name = [0u16; 16];
        let n = GetClassNameW(root, &mut name) as usize;
        let name = String::from_utf16_lossy(&name[..n]);
        name == "Progman" || name == "WorkerW"
    })
}

/// The lock screen and UAC prompts live on another desktop that we may not open.
pub fn is_locked() -> bool {
    unsafe {
        match OpenInputDesktop(DESKTOP_CONTROL_FLAGS(0), false, DESKTOP_READOBJECTS) {
            Ok(d) => {
                let _ = CloseDesktop(d);
                false
            }
            Err(_) => true,
        }
    }
}

// ---- tray ----

fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, ..Default::default() }
}

/// The icon embedded by build.rs.
pub fn app_icon(size: i32) -> HICON {
    unsafe {
        let module = GetModuleHandleW(None).unwrap_or_default();
        LoadImageW(module, PCWSTR(1 as _), IMAGE_ICON, size, size, LR_SHARED).map(|h| HICON(h.0)).unwrap_or_default()
    }
}

pub fn add_tray(hwnd: HWND) {
    let mut d = tray_data(hwnd);
    d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    d.uCallbackMessage = WM_TRAY;
    d.hIcon = app_icon(32);
    let tip = wide("SAGE");
    d.szTip[..tip.len()].copy_from_slice(&tip);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }
}

pub fn remove_tray(hwnd: HWND) {
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &tray_data(hwnd));
    }
}

/// Shows the menu and returns the chosen command, or 0.
pub fn menu(hwnd: HWND, s: &Settings) -> u32 {
    unsafe fn item(m: HMENU, id: u32, text: &str, checked: bool) {
        let flags = if checked { MF_STRING | MF_CHECKED } else { MF_STRING };
        let _ = AppendMenuW(m, flags, id as usize, PCWSTR(wide(text).as_ptr()));
    }
    unsafe fn submenu(m: HMENU, text: PCWSTR, first: u32, names: &[String], current: usize) -> Result<()> {
        let sub = CreatePopupMenu()?;
        for (i, name) in names.iter().enumerate() {
            item(sub, first + i as u32, name, i == current);
        }
        AppendMenuW(m, MF_POPUP, sub.0 as usize, text)
    }
    let build = || unsafe {
        let m = CreatePopupMenu()?;
        item(m, ID_OPEN, "Open gallery", false);
        SetMenuDefaultItem(m, ID_OPEN, 0)?;
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        for (i, (name, _)) in SCENES.iter().enumerate() {
            item(m, ID_SCENE + i as u32, name, i == s.scene);
        }
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        let clocks: Vec<String> = (0..clock::CHOICES).map(|i| clock::choice_name(i).to_string()).collect();
        item(m, ID_WIDGETS, "Show widgets", s.widgets);
        submenu(m, w!("Clock"), ID_CLOCK, &clocks, s.clock)?;
        item(m, ID_BARS + s.scene as u32, "PC usage", s.bars >> s.scene & 1 != 0);
        item(m, ID_CHARGE, "Battery", s.battery);
        submenu(m, w!("Frame rate"), ID_FPS, &FPS.map(|f| format!("{f} fps")), s.fps)?;
        submenu(m, w!("Resolution"), ID_QUALITY, &QUALITY.map(|q| q.0.to_string()), s.quality)?;
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        item(m, ID_PAUSE, "Pause", s.paused);
        item(m, ID_BATTERY, "Pause on battery", s.pause_on_battery);
        item(m, ID_AUTOSTART, "Start with Windows", autostart());
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        item(m, ID_QUIT, "Quit", false);
        Ok::<_, windows::core::Error>(m)
    };
    let Ok(m) = build() else { return 0 };
    unsafe {
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd); // otherwise clicking elsewhere does not close the menu
        let chosen = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, pt.x, pt.y, 0, hwnd, None);
        let _ = DestroyMenu(m);
        chosen.0 as u32
    }
}

/// The command that puts a widget here in the current scene.
pub fn spot_id(kind: usize, spot: clock::Spot) -> u32 {
    ID_SPOT | (kind as u32) << 28 | (spot.0 as u32) << 14 | spot.1 as u32
}

pub fn apply(id: u32, s: &mut Settings) {
    if id & ID_SPOT != 0 {
        let part = |shift: u32| ((id >> shift & 0x3FFF) as u16).min(clock::SPOT_MAX);
        if let Some(spots) = s.spots.get_mut((id >> 28 & 7) as usize) {
            spots[s.scene] = Some((part(14), part(0)));
        }
        return;
    }
    let (id, set) = (id & 0xFFFF, id & !0xFFFF);
    let switch = |now: bool| if set == 0 { !now } else { set == SET_ON };
    match id {
        ID_PAUSE => s.paused = switch(s.paused),
        ID_BATTERY => s.pause_on_battery = switch(s.pause_on_battery),
        ID_H24 => s.h24 = switch(s.h24),
        ID_DATE => s.date = switch(s.date),
        ID_ALL_BARS => s.bars = if switch(s.bars != 0) { ALL_BARS } else { 0 },
        ID_WIDGETS => s.widgets = switch(s.widgets),
        ID_CHARGE => s.battery = switch(s.battery),
        ID_PUT_BACK => {
            s.spots.iter_mut().for_each(|spots| spots[s.scene] = None);
            s.clock_place = 0;
        }
        ID_AUTOSTART => set_autostart(switch(autostart())),
        _ => {
            let pick = |first: u32, len: usize| id.checked_sub(first).map(|n| n as usize).filter(|&n| n < len);
            if let Some(n) = pick(ID_SCENE, SCENES.len()) {
                s.scene = n;
                s.paused = false; // choosing a scene means wanting to see it
            } else if let Some(n) = pick(ID_FPS, FPS.len()) {
                s.fps = n;
            } else if let Some(n) = pick(ID_QUALITY, QUALITY.len()) {
                s.quality = n;
            } else if let Some(n) = pick(ID_CLOCK, clock::CHOICES) {
                s.clock = n;
            } else if let Some(n) = pick(ID_PLACE, clock::PLACES) {
                s.clock_place = n;
                s.spots[0][s.scene] = None;
            } else if let Some(n) = pick(ID_SIZE, clock::SIZES.len()) {
                s.clock_size = n;
            } else if let Some(n) = pick(ID_BARS, SCENES.len()) {
                let on = switch(s.bars >> n & 1 != 0);
                s.bars = s.bars & !(1 << n) | (on as u32) << n;
            }
        }
    }
}

/// Closes the gallery and the wallpaper, if they were started from this same file, and waits until they are gone.
pub fn close_running() {
    let Ok(own) = std::env::current_exe() else { return };
    let own = own.to_string_lossy().to_lowercase();
    let mut closing = Vec::new();
    for class in [GALLERY_CLASS, CONTROL_CLASS] {
        let mut window = HWND::default();
        while let Ok(next) = unsafe { FindWindowExW(None, window, class, None) } {
            window = next;
            unsafe {
                let mut id = 0;
                GetWindowThreadProcessId(window, Some(&mut id));
                let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE;
                let Ok(process) = OpenProcess(access, false, id) else { continue };
                let (mut path, mut len) = ([0u16; 1024], 1024);
                let named = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
                if named.is_ok() && String::from_utf16_lossy(&path[..len as usize]).to_lowercase() == own {
                    let _ = PostMessageW(window, WM_CLOSE, WPARAM(0), LPARAM(0));
                    closing.push(process);
                } else {
                    let _ = CloseHandle(process);
                }
            }
        }
    }
    for process in closing {
        unsafe {
            WaitForSingleObject(process, 5000);
            let _ = CloseHandle(process);
        }
    }
}

/// Takes the start-up entry away, unless it belongs to a copy somewhere else.
pub fn forget_autostart() {
    let Ok(own) = std::env::current_exe() else { return };
    let (mut value, mut size) = ([0u16; 1024], 2048);
    let read = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, Some(value.as_mut_ptr().cast()), Some(&mut size))
    };
    let own = format!("\"{}\"", own.display()).to_lowercase();
    if read.is_ok() && String::from_utf16_lossy(&value).to_lowercase().starts_with(&own) {
        set_autostart(false);
    }
}

/// Starts another copy of this program: the wallpaper itself, or the gallery.
pub fn launch(background: bool) {
    let Ok(exe) = std::env::current_exe() else { return };
    let mut command = std::process::Command::new(exe);
    if background {
        command.arg("--background");
    }
    let _ = command.spawn();
}

pub fn autostart() -> bool {
    if store::folder().is_some() {
        return store::autostart();
    }
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, RRF_RT_REG_SZ, None, None, None).is_ok() }
}

pub fn set_autostart(on: bool) {
    if store::folder().is_some() {
        return store::set_autostart(on);
    }
    unsafe {
        if on {
            let Ok(exe) = std::env::current_exe() else { return };
            let value = wide(&format!("\"{}\" --background", exe.display()));
            let _ = RegSetKeyValueW(
                HKEY_CURRENT_USER, RUN_KEY, RUN_NAME, REG_SZ.0, Some(value.as_ptr().cast()), value.len() as u32 * 2,
            );
        } else {
            let _ = RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, RUN_NAME);
        }
    }
}
