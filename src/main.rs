//! SAGE, the Sagnik Advanced Graphics Engine. A low-memory animated wallpaper: one GPU shader drawn behind the desktop icons.
#![windows_subsystem = "windows"]

mod clock;
mod gallery;
mod gfx;
mod name;
mod shell;
mod store;

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::{fs, path::PathBuf, time::Instant};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// `extras` is set by build.rs when the private scenes are there. They are not in the public code.
pub const SCENES: [(&str, &[u8]); if cfg!(extras) { 23 } else { 19 }] = [
    ("Aurora", include_bytes!(concat!(env!("OUT_DIR"), "/aurora.cso"))),
    ("Silk", include_bytes!(concat!(env!("OUT_DIR"), "/silk.cso"))),
    ("Sunset", include_bytes!(concat!(env!("OUT_DIR"), "/sunset.cso"))),
    ("Rainy Window", include_bytes!(concat!(env!("OUT_DIR"), "/rain.cso"))),
    ("Galaxy", include_bytes!(concat!(env!("OUT_DIR"), "/galaxy.cso"))),
    ("Moonlit Sea", include_bytes!(concat!(env!("OUT_DIR"), "/moonsea.cso"))),
    ("Snowfall", include_bytes!(concat!(env!("OUT_DIR"), "/snowfall.cso"))),
    ("Fireflies", include_bytes!(concat!(env!("OUT_DIR"), "/fireflies.cso"))),
    ("Neon Drive", include_bytes!(concat!(env!("OUT_DIR"), "/neon.cso"))),
    ("Sakura", include_bytes!(concat!(env!("OUT_DIR"), "/sakura.cso"))),
    ("Cosmos", include_bytes!(concat!(env!("OUT_DIR"), "/cosmos.cso"))),
    #[cfg(extras)]
    ("Pixel Quest", include_bytes!(concat!(env!("OUT_DIR"), "/quest.cso"))),
    ("Sheep War", include_bytes!(concat!(env!("OUT_DIR"), "/sheepwar.cso"))),
    ("Reef", include_bytes!(concat!(env!("OUT_DIR"), "/reef.cso"))),
    ("Night Train", include_bytes!(concat!(env!("OUT_DIR"), "/train.cso"))),
    ("Wanderer", include_bytes!(concat!(env!("OUT_DIR"), "/wander.cso"))),
    ("Sentinel", include_bytes!(concat!(env!("OUT_DIR"), "/sentinel.cso"))),
    ("Sky Isles", include_bytes!(concat!(env!("OUT_DIR"), "/skyisles.cso"))),
    #[cfg(extras)]
    ("Thousand Sunny", include_bytes!(concat!(env!("OUT_DIR"), "/sunny.cso"))),
    #[cfg(extras)]
    ("Konoha Sunset", ART_SHADER),
    #[cfg(extras)]
    ("Moonlit Forest", include_bytes!(concat!(env!("OUT_DIR"), "/journey.cso"))),
    ("Blockbound", include_bytes!(concat!(env!("OUT_DIR"), "/blockbound.cso"))),
    ("Midnight Pursuit", include_bytes!(concat!(env!("OUT_DIR"), "/pursuit.cso"))),
];
#[cfg(extras)]
const ART_SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/artwork.cso"));
const ART: [&[u8]; if cfg!(extras) { 3 } else { 0 }] = [
    #[cfg(extras)]
    include_bytes!("../art/voyage.png"),
    #[cfg(extras)]
    include_bytes!("../art/sunset.png"),
    #[cfg(extras)]
    include_bytes!("../art/forest.png"),
];
const FIRST_ART: usize = if cfg!(extras) { 18 } else { SCENES.len() };
pub const FPS: [u32; 4] = [15, 24, 30, 60];
/// Render resolution, as a percentage of the screen in each direction.
pub const QUALITY: [(&str, u32); 3] = [("Low (50%)", 50), ("Medium (75%)", 75), ("Full (100%)", 100)];

/// How often to look again at whether the desktop can be seen.
const CHECK_MS: u32 = 500;

// Set by the window procedure, handled by the main loop (same thread).
static COMMAND: AtomicU32 = AtomicU32::new(0);
static REBUILD: AtomicBool = AtomicBool::new(false);
static DISPLAY_ON: AtomicBool = AtomicBool::new(true);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub struct Settings {
    pub scene: usize,
    pub fps: usize,
    pub quality: usize,
    pub pause_on_battery: bool,
    pub paused: bool,
    /// See `clock::CHOICES`.
    pub clock: usize,
    pub clock_place: usize,
    pub clock_size: usize,
    pub h24: bool,
    pub date: bool,
}

/// `sage.ini` or `sage.log`: beside the program, or in the package's data folder.
fn data_file(extension: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default().with_extension(extension);
    match store::folder() {
        Some(folder) => folder.join(exe.file_name().unwrap_or_default()),
        None => exe,
    }
}

impl Settings {
    fn path() -> PathBuf {
        data_file("ini")
    }
    fn load() -> Self {
        let mut s = Settings {
            scene: 0,
            fps: 1, // 24
            quality: 1,
            pause_on_battery: false,
            paused: false,
            clock: 1,
            clock_place: 0,
            clock_size: 1,
            h24: clock::system_h24(),
            date: true,
        };
        for line in fs::read_to_string(Self::path()).unwrap_or_default().lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let Ok(n) = value.trim().parse::<usize>() else { continue };
            match key.trim() {
                "scene" if n < SCENES.len() => s.scene = n,
                "fps" => s.fps = FPS.iter().position(|&f| f as usize == n).unwrap_or(s.fps),
                "quality" => s.quality = QUALITY.iter().position(|q| q.1 as usize == n).unwrap_or(s.quality),
                "clock" if n < clock::CHOICES => s.clock = n,
                "clock_place" if n < clock::PLACES.len() => s.clock_place = n,
                "clock_size" if n < clock::SIZES.len() => s.clock_size = n,
                "clock_24h" => s.h24 = n != 0,
                "clock_date" => s.date = n != 0,
                "pause_on_battery" => s.pause_on_battery = n != 0,
                _ => {}
            }
        }
        s
    }
    /// The name built into the scenes. Only the file holds it: change it there, then restart the program.
    pub fn name() -> String {
        let text = fs::read_to_string(Self::path()).unwrap_or_default();
        text.lines().find_map(|l| l.strip_prefix("name=")).unwrap_or_default().trim().to_string()
    }
    /// Everything in one integer, so that it fits in a window message reply. Never 0.
    fn pack(&self) -> isize {
        1 | (self.paused as isize) << 1
            | (self.pause_on_battery as isize) << 2
            | (self.fps as isize) << 4
            | (self.quality as isize) << 8
            | (self.scene as isize) << 12
            | (self.clock as isize) << 20
            | (self.clock_place as isize) << 25
            | (self.clock_size as isize) << 27
            | (self.h24 as isize) << 29
            | (self.date as isize) << 30
    }
    fn unpack(v: isize) -> Self {
        Settings {
            paused: v >> 1 & 1 != 0,
            pause_on_battery: v >> 2 & 1 != 0,
            fps: (v >> 4 & 15) as usize % FPS.len(),
            quality: (v >> 8 & 15) as usize % QUALITY.len(),
            scene: (v >> 12 & 255) as usize % SCENES.len(),
            clock: (v >> 20 & 31) as usize % clock::CHOICES,
            clock_place: (v >> 25 & 3) as usize % clock::PLACES.len(),
            clock_size: (v >> 27 & 3) as usize % clock::SIZES.len(),
            h24: v >> 29 & 1 != 0,
            date: v >> 30 & 1 != 0,
        }
    }
    fn save(&self) {
        let text = format!(
            "scene={}\nfps={}\nquality={}\npause_on_battery={}\n\
             clock={}\nclock_place={}\nclock_size={}\nclock_24h={}\nclock_date={}\n",
            self.scene, FPS[self.fps], QUALITY[self.quality].1, self.pause_on_battery as u8,
            self.clock, self.clock_place, self.clock_size, self.h24 as u8, self.date as u8
        ) + &format!("name={}\n", Self::name());
        let _ = fs::write(Self::path(), text);
    }
}

fn on_battery() -> bool {
    let mut p = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut p).is_ok() && p.ACLineStatus == 0 }
}

extern "system" fn control_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            shell::WM_TRAY if lp.0 as u32 == WM_LBUTTONUP => COMMAND.store(shell::ID_OPEN, Relaxed),
            shell::WM_CHANGE => COMMAND.store(wp.0 as u32, Relaxed),
            shell::WM_QUERY => {
                let settings = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Settings;
                return LRESULT(if settings.is_null() { 0 } else { (*settings).pack() });
            }
            shell::WM_TRAY if lp.0 as u32 == WM_RBUTTONUP => {
                let settings = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Settings;
                if !settings.is_null() {
                    COMMAND.store(shell::menu(hwnd, &*settings), Relaxed);
                }
            }
            WM_DISPLAYCHANGE => REBUILD.store(true, Relaxed),
            WM_POWERBROADCAST if wp.0 as u32 == PBT_POWERSETTINGCHANGE => {
                let s = &*(lp.0 as *const POWERBROADCAST_SETTING);
                if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                    DISPLAY_ON.store(s.Data[0] != 0, Relaxed);
                }
                return LRESULT(1);
            }
            WM_CLOSE => COMMAND.store(shell::ID_QUIT, Relaxed),
            // Explorer restarted: it took our windows and tray icon with it.
            _ if msg != 0 && msg == TASKBAR_CREATED.load(Relaxed) => {
                shell::add_tray(hwnd);
                REBUILD.store(true, Relaxed);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Keeps the latest problem in a file.
pub fn log(text: &str) {
    let _ = fs::write(data_file("log"), format!("{text}\n"));
}

/// Logs an error without repeating it on every retry.
fn log_once(e: &windows::core::Error, last: &mut i32) {
    if *last != e.code().0 {
        *last = e.code().0;
        log(&format!("{e:?}"));
    }
}

fn set_timer(timer: HANDLE, ms: u32) -> Result<()> {
    let due = -(ms as i64) * 10_000;
    unsafe { SetWaitableTimer(timer, &due, ms as i32, None, None, false) }
}

fn run() -> Result<()> {
    unsafe {
        let _mutex = CreateMutexW(None, true, w!("Local\\SageWallpaperInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        let mut settings = Box::new(Settings::load());
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = shell::CONTROL_CLASS;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(control_proc),
            hInstance: inst,
            lpszClassName: class,
            ..Default::default()
        });
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        // Top-level but never shown; message-only windows do not get broadcasts.
        let control = CreateWindowExW(
            WS_EX_TOOLWINDOW, class, w!("SAGE"), WS_POPUP, 0, 0, 0, 0, None, None, inst, None,
        )?;
        SetWindowLongPtrW(control, GWLP_USERDATA, &*settings as *const Settings as isize);
        shell::add_tray(control);
        if store::folder().is_none() && shell::autostart() {
            shell::set_autostart(true); // follows the program if it was moved or updated
        }
        let _ = RegisterPowerSettingNotification(control, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);

        let timer = CreateWaitableTimerExW(
            None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0,
        )?;

        let mut renderer: Option<gfx::Renderer> = None;
        let mut period = 0;
        let mut clock = 0f32; // advances only while drawing, so nothing jumps after a pause
        let mut last_frame = Instant::now();
        let mut last_check: Option<Instant> = None;
        let mut drawing = false;
        let mut last_error = 0;
        let mut redraw = false;

        loop {
            let mut msg = MSG::default();
            // One command at a time, so that quick clicks do not overwrite each other.
            while COMMAND.load(Relaxed) == 0 && PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let command = COMMAND.swap(0, Relaxed);
            if command == shell::ID_QUIT {
                break;
            }
            if command == shell::ID_OPEN {
                shell::launch(false);
            } else if command != 0 {
                let quality = settings.quality;
                shell::apply(command, &mut settings);
                settings.save();
                if settings.quality != quality {
                    REBUILD.store(true, Relaxed);
                }
                last_check = None;
                redraw = true;
            }
            if REBUILD.swap(false, Relaxed) {
                renderer = None;
                last_check = None;
            }

            if last_check.map_or(true, |t| t.elapsed().as_millis() >= CHECK_MS as u128) {
                last_check = Some(Instant::now());
                if renderer.is_none() {
                    // Fails while Explorer is still starting; the next check tries again.
                    match gfx::Renderer::new(QUALITY[settings.quality].1) {
                        Ok(r) => {
                            renderer = Some(r);
                            last_error = 0;
                            redraw = true;
                        }
                        Err(e) => log_once(&e, &mut last_error),
                    }
                }
                match renderer.as_mut().map(|r| r.update_clock(&settings)) {
                    Some(Ok(changed)) => redraw |= changed,
                    Some(Err(e)) => log_once(&e, &mut last_error),
                    None => {}
                }
                let allowed = !settings.paused
                    && DISPLAY_ON.load(Relaxed)
                    && !(settings.pause_on_battery && on_battery())
                    && !shell::is_locked();
                let was_drawing = drawing;
                drawing = renderer.as_mut().is_some_and(|r| r.update_visibility(allowed));
                if was_drawing && !drawing {
                    if let Some(r) = &renderer {
                        r.trim();
                    }
                }
                if drawing && !was_drawing {
                    last_frame = Instant::now();
                }
                let wanted = if drawing { 1000 / FPS[settings.fps] } else { CHECK_MS };
                if wanted != period {
                    period = wanted;
                    set_timer(timer, period)?;
                }
            }

            // `redraw` puts up one frame even while covered, so a reveal never shows a blank or old scene.
            if drawing || redraw {
                let now = Instant::now();
                clock = (clock + (now - last_frame).as_secs_f32().min(0.25)) % 14_400.0;
                last_frame = now;
                if let Some(r) = &renderer {
                    if let Err(e) = r.draw(settings.scene, clock, redraw) {
                        log_once(&e, &mut last_error);
                        // Driver update, GPU reset or Explorer restart: start over.
                        renderer = None;
                        drawing = false;
                    }
                }
                redraw = false;
            }

            MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }

        drop(renderer);
        shell::remove_tray(control);
        let _ = DestroyWindow(control);
    }
    Ok(())
}

fn main() {
    // The installer runs these before it replaces or removes the program.
    match std::env::args().nth(1).as_deref() {
        Some("--quit") => return shell::close_running(),
        Some("--uninstall") => {
            shell::close_running();
            shell::forget_autostart();
            for file in ["ini", "log"] {
                let _ = fs::remove_file(data_file(file));
            }
            return;
        }
        _ => {}
    }
    // Opened normally this is the gallery; the gallery starts the wallpaper as a second process.
    let background = std::env::args().any(|a| a == "--background") || store::started_at_sign_in();
    if let Err(e) = if background { run() } else { gallery::run() } {
        let text: Vec<u16> = format!("{e}\0").encode_utf16().collect();
        unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), w!("SAGE"), MB_ICONERROR) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests run where there is no settings file, as on a first start
    #[test]
    fn first_start() {
        assert!(!Settings::path().exists());
        assert_eq!(FPS[Settings::load().fps], 24);
        assert_eq!(Settings::name(), "");
    }
}
