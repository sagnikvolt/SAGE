//! Where the icons on the desktop are, so that a widget is not put on them by accident. Only asked for, never changed.
use crate::shell;
use windows::core::{Interface, Result, VARIANT};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

/// More than this many do not make it clearer.
const MOST: i32 = 300;

/// Left, top, right and bottom of each icon, as parts of the main screen. Empty if they are hidden or cannot be asked for.
pub fn on_desktop() -> Vec<[f32; 4]> {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            return Vec::new();
        }
        let icons = look();
        #[cfg(test)]
        println!("{:.2?}", icons.as_ref().map(|i| &i[..i.len().min(4)]));
        let icons = icons.unwrap_or_default();
        CoUninitialize();
        icons
    }
}

unsafe fn look() -> Result<Vec<[f32; 4]>> {
    let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_ALL)?;
    let (nothing, mut hwnd) = (VARIANT::default(), 0);
    let desktop = windows.FindWindowSW(&nothing, &nothing, SWC_DESKTOP, &mut hwnd, SWFO_NEEDDISPATCH)?;
    let browser: IShellBrowser = desktop.cast::<IServiceProvider>()?.QueryService(&SID_STopLevelBrowser)?;
    let shown = browser.QueryActiveShellView()?;
    let view: IFolderView2 = shown.cast()?;
    let hidden = view.GetCurrentFolderFlags()? & FWF_NOICONS.0 as u32 != 0;
    #[cfg(test)]
    println!("hidden: {hidden}, items: {}", view.ItemCount(SVGIO_ALLVIEW)?);
    if hidden && !cfg!(test) {
        return Ok(Vec::new());
    }
    let mut corner = POINT::default();
    let _ = ClientToScreen(shown.GetWindow()?, &mut corner);
    let mut cell = POINT::default();
    view.GetSpacing(&mut cell)?;
    let (all, _) = shell::main_monitor().ok_or(E_FAIL)?;
    let (w, h) = ((all.right - all.left).max(1) as f32, (all.bottom - all.top).max(1) as f32);
    let mut icons = Vec::new();
    for i in 0..view.ItemCount(SVGIO_ALLVIEW)?.min(MOST) {
        let item = view.Item(i)?;
        let at = view.GetItemPosition(item);
        CoTaskMemFree(Some(item as _));
        let at = at?;
        let (x, y) = ((at.x + corner.x - all.left) as f32, (at.y + corner.y - all.top) as f32);
        let r = [x / w, y / h, (x + cell.x as f32 * 0.86) / w, (y + cell.y as f32 * 0.86) / h];
        if r[0] < 1.0 && r[1] < 1.0 && r[2] > 0.0 && r[3] > 0.0 {
            icons.push(r); // not one on another screen
        }
    }
    Ok(icons)
}

#[test]
#[ignore = "asks the desktop of this computer"]
fn finds_them() {
    let start = std::time::Instant::now();
    let icons = on_desktop();
    println!("{} icons in {} ms", icons.len(), start.elapsed().as_millis());
    assert!(icons.iter().all(|r| r[0] < r[2] && r[1] < r[3]));
}
