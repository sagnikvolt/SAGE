//! Everything that touches Explorer: the desktop window, the tray icon and its menu.
use crate::{clock, day, store, update, widgets, Settings, ALL_BARS, FPS, QUALITY, SCENES};
use windows::core::{w, Result, PCWSTR, PWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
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
/// `Settings::pack_spots` if it is 2, `Settings::pack_more` if it is 3, or `Settings::pack_kind` from `ASK_KIND` on.
pub const WM_QUERY: u32 = WM_APP + 3;
/// Tells an open gallery to show the page about updates.
pub const WM_UPDATES: u32 = WM_APP + 4;
pub const ASK_KIND: usize = 16;
/// Asks for `Settings::pack_mask`, and the part is added.
pub const ASK_MASK: usize = 64;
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
/// Whether to look for a new version every day.
pub const ID_AUTO_UPDATE: u32 = 12;
/// The gallery's page about updates.
pub const ID_UPDATES: u32 = 13;
/// `sage.desk` has changed.
pub const ID_DESK: u32 = 14;
/// Whether the wallpaper follows the day.
pub const ID_AUTO: u32 = 15;
/// Every wallpaper gets the places and sizes of this one.
pub const ID_EVERY: u32 = 16;
/// Added to a switch's ID to set it, instead of flipping it. Repeating these is harmless.
pub const SET_OFF: u32 = 1 << 16;
pub const SET_ON: u32 = 2 << 16;
/// Marks a command that holds a clock position instead of one of the other IDs. See `spot_id`.
const ID_SPOT: u32 = 1 << 31;
/// The scenes have a thousand numbers each time: there are more than a hundred.
pub const ID_SCENE: u32 = 5000;
pub const ID_FPS: u32 = 200;
pub const ID_QUALITY: u32 = 300;
pub const ID_CLOCK: u32 = 400;
pub const ID_PLACE: u32 = 500;
pub const ID_SIZE: u32 = 600;
/// The usage bars in one scene.
pub const ID_BARS: u32 = 6000;
/// A widget's own switch; for the clock use `ID_CLOCK`.
pub const ID_KIND: u32 = 800;
/// Then the widget times 16, then its style or colour.
/// Favourites.
pub const ID_LIKE: u32 = 7000;
pub const ID_STYLE: u32 = 1000;
pub const ID_TINT: u32 = 1300;

pub const BACKGROUND: &str = "--background";
/// Opens the gallery at the page about updates.
pub const UPDATES: &str = "--updates";
/// Opens it where notes or tasks are written.
pub const WRITE_NOTES: &str = "--notes";
pub const WRITE_TASKS: &str = "--tasks";

/// NIN_BALLOONUSERCLICK, in LPARAM of `WM_TRAY`.
pub const NOTICE_CLICKED: u32 = WM_USER + 5;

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

pub fn gallery_in_use() -> bool {
    unsafe { FindWindowW(GALLERY_CLASS, None).is_ok_and(|w| w == GetForegroundWindow()) }
}

/// Whether what lies behind this window can be seen through it, as with the overlays of screen recorders, graphics
/// drivers and assistants. Some of them stay over the whole screen for hours without showing anything.
fn see_through(window: HWND) -> bool {
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let has = |bits: WINDOW_EX_STYLE| style & bits.0 == bits.0;
        if has(WS_EX_TRANSPARENT) || has(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) {
            return true;
        }
        if !has(WS_EX_LAYERED) {
            return false;
        }
        let (mut alpha, mut flags) = (255, LAYERED_WINDOW_ATTRIBUTES_FLAGS(0));
        // Fails for a window that is see-through in some places only
        GetLayeredWindowAttributes(window, None, Some(&mut alpha), Some(&mut flags)).is_err()
            || flags.contains(LWA_COLORKEY) || flags.contains(LWA_ALPHA) && alpha < 255
    }
}

/// Whether the desktop can be seen at this point.
fn desktop_at(at: POINT) -> bool {
    unsafe {
        let mut window = GetAncestor(WindowFromPoint(at), GA_ROOT);
        // Looks further down only below something see-through; there may be hundreds of windows
        let mut below = false;
        for _ in 0..2000 {
            if window.is_invalid() {
                return true; // nothing is in the way
            }
            let mut name = [0u16; 16];
            let n = GetClassNameW(window, &mut name) as usize;
            if ["Progman", "WorkerW"].contains(&String::from_utf16_lossy(&name[..n]).as_str()) {
                return true;
            }
            let mut r = RECT::default();
            let there = !below || IsWindowVisible(window).as_bool() && !IsIconic(window).as_bool() && !cloaked(window)
                && GetWindowRect(window, &mut r).is_ok() && PtInRect(&r, at).as_bool();
            if there && !see_through(window) {
                return false;
            }
            below = true;
            window = GetWindow(window, GW_HWNDNEXT).unwrap_or_default();
        }
        false
    }
}

/// Whether Windows hides this window, as on another virtual desktop.
fn cloaked(window: HWND) -> bool {
    let mut how = 0u32;
    unsafe { DwmGetWindowAttribute(window, DWMWA_CLOAKED, (&mut how as *mut u32).cast(), 4).is_ok() && how != 0 }
}

/// Whether the mouse or the keyboard was used in the last seconds, so somebody is looking at the screen.
pub fn just_used() -> bool {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let mut last = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    unsafe { GetLastInputInfo(&mut last).as_bool() && GetTickCount().wrapping_sub(last.dwTime) < 5000 }
}

/// Samples a grid of points: can the desktop be seen at any of them?
pub fn desktop_visible(m: &RECT) -> bool {
    const COLS: i32 = 12;
    const ROWS: i32 = 8;
    let (w, h) = (m.right - m.left, m.bottom - m.top);
    (0..COLS * ROWS).any(|i| {
        desktop_at(POINT { x: m.left + w * (2 * (i % COLS) + 1) / (2 * COLS), y: m.top + h * (2 * (i / COLS) + 1) / (2 * ROWS) })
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

/// A message from Windows' corner. Clicking it sends `NOTICE_CLICKED`.
pub fn notify(hwnd: HWND, title: &str, text: &str) {
    let mut d = tray_data(hwnd);
    d.uFlags = NIF_INFO;
    d.dwInfoFlags = NIIF_USER | NIIF_LARGE_ICON | NIIF_RESPECT_QUIET_TIME;
    d.hBalloonIcon = app_icon(unsafe { GetSystemMetrics(SM_CXICON) });
    let (title, text) = (wide(title), wide(text));
    d.szInfoTitle[..title.len()].copy_from_slice(&title);
    d.szInfo[..text.len()].copy_from_slice(&text);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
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
        crate::paintings::refresh();
        for (i, (name, _)) in SCENES.iter().enumerate().filter(|&(i, _)| i == s.scene || crate::paintings::here(i)) {
            item(m, ID_SCENE + i as u32, name, i == s.scene);
        }
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        item(m, ID_AUTO, "Bright by day, calm at night", s.auto);
        let clocks: Vec<String> = (0..clock::CHOICES).map(|i| clock::choice_name(i).to_string()).collect();
        item(m, ID_WIDGETS, "Show widgets", s.widgets);
        submenu(m, w!("Clock"), ID_CLOCK, &clocks, s.clock)?;
        item(m, ID_BARS + s.scene as u32, "PC usage", s.bars >> s.scene & 1 != 0);
        item(m, ID_CHARGE, "Battery", s.battery);
        let more = CreatePopupMenu()?;
        for kind in widgets::DATE..widgets::ALL {
            item(more, ID_KIND + kind as u32, widgets::KINDS[kind].0, s.shows(kind));
        }
        AppendMenuW(m, MF_POPUP, more.0 as usize, w!("More widgets"))?;
        submenu(m, w!("Frame rate"), ID_FPS, &FPS.map(|f| format!("{f} fps")), s.fps)?;
        submenu(m, w!("Resolution"), ID_QUALITY, &QUALITY.map(|q| q.0.to_string()), s.quality)?;
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        item(m, ID_PAUSE, "Pause", s.paused);
        item(m, ID_BATTERY, "Pause on battery", s.pause_on_battery);
        item(m, ID_AUTOSTART, "Start with Windows", autostart());
        AppendMenuW(m, MF_SEPARATOR, 0, None)?;
        let new = update::Known::load().newer().filter(|_| update::own_way());
        let news = new.map_or("Check for updates".into(), |v| format!("Get SAGE {}", update::name(v)));
        item(m, ID_UPDATES, &news, false);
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
    ID_SPOT | (kind as u32) << 27 | spot_code(spot)
}

/// The command that gives a widget this size in the current scene, in percent. It takes the number of a widget that is not there.
pub fn size_id(kind: usize, percent: u8) -> u32 {
    ID_SPOT | 15 << 27 | (kind as u32) << 8 | percent as u32
}

/// The command that puts a widget back where it belongs in the current scene.
pub fn unplace_id(kind: usize) -> u32 {
    ID_SPOT | 14 << 27 | kind as u32
}

/// A place in 27 bits.
pub fn spot_code((x, y): clock::Spot) -> u32 {
    x.min(clock::SPOT_MAX) as u32 * (clock::SPOT_MAX as u32 + 1) + y.min(clock::SPOT_MAX) as u32
}

pub fn spot_from(code: u32) -> clock::Spot {
    let row = clock::SPOT_MAX as u32 + 1;
    (((code & 0x7FF_FFFF) / row).min(clock::SPOT_MAX as u32) as u16, ((code & 0x7FF_FFFF) % row) as u16)
}

/// Whether the left button is down, and where the mouse is.
pub fn mouse() -> (bool, POINT) {
    use windows::Win32::UI::Input::KeyboardAndMouse::*;
    let mut at = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut at);
        // The lowest bit: it was pressed since the last look, however short
        let main = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        (GetAsyncKeyState(main.0 as i32) as u16 & 0x8001 != 0, at)
    }
}

/// Whether the desktop itself is at this point, and no icon was just clicked there.
pub fn bare_desktop(at: POINT) -> bool {
    use windows::Win32::UI::Controls::LVM_GETSELECTEDCOUNT;
    unsafe {
        let window = WindowFromPoint(at);
        let name = |window: HWND| {
            let mut name = [0u16; 32];
            let n = GetClassNameW(window, &mut name) as usize;
            String::from_utf16_lossy(&name[..n])
        };
        if !["Progman", "WorkerW"].contains(&name(GetAncestor(window, GA_ROOT)).as_str()) {
            return false;
        }
        let mut chosen = 0;
        if name(window) == "SysListView32" {
            SendMessageTimeoutW(window, LVM_GETSELECTEDCOUNT, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 100, Some(&mut chosen));
        }
        chosen == 0
    }
}

pub fn apply(id: u32, s: &mut Settings) {
    if id & ID_SPOT != 0 {
        match id >> 27 & 15 {
            15 => {
                if let Some(sizes) = s.sizes.get_mut((id >> 8 & 255) as usize) {
                    sizes[s.scene] = widgets::fair((id & 255) as usize);
                }
            }
            14 => {
                if let Some(spots) = s.spots.get_mut((id & 255) as usize) {
                    spots[s.scene] = None;
                }
            }
            kind => {
                if let Some(spots) = s.spots.get_mut(kind as usize) {
                    spots[s.scene] = Some(spot_from(id));
                }
            }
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
        ID_AUTO_UPDATE => s.updates = switch(s.updates),
        ID_AUTO => {
            (s.auto, s.auto_slot) = (switch(s.auto), 0);
            s.follow_day(day::now());
        }
        ID_PUT_BACK => {
            s.spots.iter_mut().for_each(|spots| spots[s.scene] = None);
            s.sizes.iter_mut().for_each(|sizes| sizes[s.scene] = widgets::USUAL);
            s.clock_place = 0;
        }
        ID_EVERY => {
            for kind in 0..widgets::ALL {
                s.spots[kind] = [s.spots[kind][s.scene]; SCENES.len()];
                s.sizes[kind] = [s.sizes[kind][s.scene]; SCENES.len()];
            }
        }
        ID_AUTOSTART => set_autostart(switch(autostart())),
        _ => {
            let pick = |first: u32, len: usize| id.checked_sub(first).map(|n| n as usize).filter(|&n| n < len);
            if let Some(n) = pick(ID_SCENE, SCENES.len()) {
                s.scene = n;
                s.paused = false; // choosing a scene means wanting to see it
                s.auto_slot = day::now(); // and to keep it for now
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
                s.bars = s.bars & !(1 << n) | (on as u128) << n;
            } else if let Some(n) = pick(ID_LIKE, SCENES.len()) {
                let on = switch(s.liked >> n & 1 != 0);
                s.liked = s.liked & !(1 << n) | (on as u128) << n;
            } else if let Some(n) = pick(ID_KIND, widgets::ALL) {
                let on = switch(s.shows(n));
                match n {
                    widgets::CLOCK => {}
                    widgets::USAGE => s.bars = s.bars & !(1 << s.scene) | (on as u128) << s.scene,
                    widgets::BATTERY => s.battery = on,
                    _ => s.more = s.more & !(1 << n) | (on as u32) << n,
                }
            } else if let Some(n) = pick(ID_STYLE, widgets::ALL * 16).filter(|n| n % 16 < widgets::skin::STYLES.len()) {
                s.styles[n / 16] = (n % 16) as u8;
            } else if let Some(n) = pick(ID_TINT, widgets::ALL * 16).filter(|n| n % 16 < widgets::TINTS.len()) {
                s.tints[n / 16] = (n % 16) as u8;
            }
        }
    }
}

/// Closes the gallery and the wallpaper, if they were started from this same file, and waits until they are gone.
pub fn close_running() {
    let Ok(own) = std::env::current_exe() else { return };
    close(&[GALLERY_CLASS, CONTROL_CLASS], Some(&own.to_string_lossy().to_lowercase()), 5000, false);
}

/// Starts the wallpaper afresh, even if the one that runs no longer answers. The settings and notes are in files and stay.
pub fn reset() {
    std::thread::spawn(|| {
        close(&[CONTROL_CLASS], None, 2500, true);
        launch(Some(BACKGROUND));
    });
}

/// Closes these windows and waits for each program to end, for `patience` milliseconds. `own`: only that program.
/// `force`: ends it if it has not closed by then.
fn close(classes: &[PCWSTR], own: Option<&str>, patience: u32, force: bool) {
    let mut closing = Vec::new();
    for &class in classes {
        let mut window = HWND::default();
        while let Ok(next) = unsafe { FindWindowExW(None, window, class, None) } {
            window = next;
            unsafe {
                let mut id = 0;
                GetWindowThreadProcessId(window, Some(&mut id));
                let access = PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE | if force { PROCESS_TERMINATE } else { Default::default() };
                let Ok(process) = OpenProcess(access, false, id) else { continue };
                let (mut path, mut len) = ([0u16; 1024], 1024);
                let named = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut len);
                if own.is_none_or(|own| named.is_ok() && String::from_utf16_lossy(&path[..len as usize]).to_lowercase() == own) {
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
            if WaitForSingleObject(process, patience) != WAIT_OBJECT_0 && force {
                let _ = TerminateProcess(process, 1);
                WaitForSingleObject(process, patience);
            }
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

/// Starts another copy of this program: the gallery, or the wallpaper itself with `BACKGROUND`.
pub fn launch(how: Option<&str>) {
    let Ok(exe) = std::env::current_exe() else { return };
    let _ = std::process::Command::new(exe).args(how).spawn();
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

/// An invisible window over everything, as some overlays put there, must not stop the wallpaper; a real one must.
#[test]
#[ignore = "shows windows on the desktop for a moment"]
fn sees_through_overlays() -> Result<()> {
    unsafe {
        let (all, _) = main_monitor().unwrap();
        let _ = windows::Win32::UI::HiDpi::SetThreadDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // Of the class of buttons: they feel the mouse, as an overlay may
        let cover = |ex: WINDOW_EX_STYLE, alpha: Option<u8>| -> Result<bool> {
            let hwnd = CreateWindowExW(
                ex | WS_EX_TOPMOST, w!("Button"), None, WS_POPUP | WS_VISIBLE, all.left, all.top, all.right - all.left, all.bottom - all.top, None, None, None, None,
            )?;
            if let Some(alpha) = alpha {
                SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA)?;
            }
            let seen = (0..40).map(|_| {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() { DispatchMessageW(&msg); }
                std::thread::sleep(std::time::Duration::from_millis(5));
                desktop_visible(&all)
            }).last().unwrap();
            DestroyWindow(hwnd)?;
            Ok(seen)
        };
        let before = desktop_visible(&all);
        let begin = std::time::Instant::now();
        (0..20).for_each(|_| { desktop_visible(&all); });
        println!("the desktop can be seen: {before}, asked in {:.2} ms", begin.elapsed().as_secs_f32() * 50.0);
        assert_eq!(cover(WS_EX_LAYERED, Some(1))?, before, "nearly invisible");
        assert_eq!(cover(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, Some(255))?, before, "an overlay at work");
        assert!(!cover(WINDOW_EX_STYLE(0), None)?, "a window in front");
        assert!(!cover(WS_EX_LAYERED, Some(255))?, "a solid one of the layered kind");
        Ok(())
    }
}
