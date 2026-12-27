//! Placing the widgets by hand: the wallpaper fills the main screen, and a widget follows the mouse.
//! Nothing is saved until the user says so.
use super::*;

const CLASS: PCWSTR = w!("SageMover");
/// How near the middle of the screen a widget has to come before it jumps there.
const SNAP: f32 = 0.008;

pub struct Mover {
    pub hwnd: HWND,
    pub(super) swap: IDXGISwapChain1,
    /// The scene is drawn at the wallpaper's own resolution, so that what is seen here is what the desktop gets.
    size: (u32, u32),
    target: ID3D11RenderTargetView,
    scene: ID2D1Bitmap1,
    show: Show,
    /// The part of the screen without the taskbar, as fractions of the screen.
    free: [f32; 4],
    /// The settings to go back to on Cancel.
    before: Settings,
    /// Everything goes back to where it belongs, except for what is dragged after that.
    put_back: bool,
    /// The widget that was taken last; the arrow keys move it.
    held: usize,
    /// While dragging: from the mouse to the widget's middle.
    grab: Option<Point>,
    /// The hint with the buttons. Dragging does not start on it.
    panel: D2D_RECT_F,
}

impl Drop for Mover {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

impl Mover {
    pub(super) fn new(gpu: &Gpu, dc: &ID2D1DeviceContext, owner: HWND, settings: &Settings) -> Result<Self> {
        unsafe {
            let (all, work) = shell::main_monitor().ok_or(E_FAIL)?;
            let (w, h) = (all.right - all.left, all.bottom - all.top);
            let quality = QUALITY[settings.quality].1;
            let size = ((w as u32 * quality / 100).max(8), (h as u32 * quality / 100).max(8));

            let inst: HINSTANCE = GetModuleHandleW(None)?.into();
            // Registering again the next time fails harmlessly.
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(mover_proc),
                hInstance: inst,
                lpszClassName: CLASS,
                ..Default::default()
            });
            let hwnd = CreateWindowExW(
                WINDOW_EX_STYLE(0), CLASS, w!("SAGE - Move the widgets"), WS_POPUP, all.left, all.top, w, h, owner, None, inst, None,
            )?;
            let made = (|| {
                let desc = swap_chain_desc();
                let swap = gpu.factory.CreateSwapChainForHwnd(&gpu.device, hwnd, &desc, None, None)?;
                let (target, scene) = picture(gpu, dc, size)?;
                Ok((swap, target, scene))
            })();
            let (swap, target, scene) = match made {
                Ok(made) => made,
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            let free = [
                (work.left - all.left) as f32 / w as f32,
                (work.top - all.top) as f32 / h as f32,
                (work.right - all.left) as f32 / w as f32,
                (work.bottom - all.top) as f32 / h as f32,
            ];
            let mut show = Show::new(size, widgets::free(size));
            show.still = !animations();
            Ok(Mover {
                hwnd, swap, size, target, scene, free, show,
                before: *settings,
                put_back: false,
                held: 0,
                grab: None,
                panel: rect(0.0, 0.0, 0.0, 0.0),
            })
        }
    }

    /// Which widget, where it is as fractions of the screen, and its middle.
    fn widgets(&self) -> Vec<(usize, [f32; 4], Point)> {
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        self.show.areas().into_iter().map(|(kind, a, m)| (kind, [a[0] / w, a[1] / h, a[2] / w, a[3] / h], (m.0 / w, m.1 / h))).collect()
    }

    /// Moves the held widget's middle here, keeping all of it on the screen and off the taskbar.
    fn move_to(&mut self, (x, y): Point, s: &mut Settings) {
        let Some((kind, a, m)) = self.widgets().into_iter().find(|w| w.0 == self.held) else { return };
        let free = self.free;
        let x = x.min(free[2] - a[2] + m.0).max(free[0] - a[0] + m.0);
        let y = y.min(free[3] - a[3] + m.1).max(free[1] - a[1] + m.1);
        // The others stay where they are seen now, whatever this one covers
        for (kind, _, m) in self.widgets() {
            s.spots[kind][s.scene].get_or_insert(clock::spot(m));
        }
        s.spots[kind][s.scene] = Some(clock::spot((x, y)));
        self.show.arrange(s);
    }
}

impl App {
    pub fn open_mover(&mut self) {
        match Mover::new(&self.gpu, &self.dc, self.hwnd, &self.settings) {
            Ok(mover) => {
                let hwnd = mover.hwnd;
                self.mover = Some(mover);
                self.input = Input::default();
                if let Err(e) = self.draw_mover() {
                    crate::log(&format!("{e:?}"));
                    self.mover = None;
                    return;
                }
                unsafe {
                    let _ = ShowWindow(hwnd, SW_SHOW);
                    let _ = SetForegroundWindow(hwnd);
                }
            }
            Err(e) => crate::log(&format!("{e:?}")),
        }
    }

    pub fn close_mover(&mut self, save: bool) {
        self.input = Input::default();
        if let Some(mover) = self.mover.take() {
            let new = std::mem::replace(&mut self.settings, mover.before);
            if save {
                if mover.put_back {
                    self.change(shell::ID_PUT_BACK);
                }
                for kind in 0..widgets::ALL {
                    let spot = new.spots[kind][new.scene];
                    if let Some(at) = spot.filter(|_| spot != self.settings.spots[kind][new.scene]) {
                        self.change(shell::spot_id(kind, at));
                    }
                }
            }
        }
    }

    /// The mouse went down, moved or came up; `p` is in the mover's own units.
    pub(super) fn drag(&mut self, p: Point, down: Option<bool>) {
        let Some(m) = &mut self.mover else { return };
        let (w, h) = view(m.hwnd);
        let at = (p.0 / w, p.1 / h);
        match down {
            Some(true) if !contains(&m.panel, p) => {
                // The one on top, or one that is near
                let near = |a: &[f32; 4], room: f32| at.0 > a[0] - room && at.0 < a[2] + room && at.1 > a[1] - room && at.1 < a[3] + room;
                let all = m.widgets();
                let Some((kind, _, middle)) = all.iter().rev().find(|w| near(&w.1, 0.0)).or(all.iter().rev().find(|w| near(&w.1, 0.02))) else { return };
                m.held = *kind;
                m.grab = Some((middle.0 - at.0, middle.1 - at.1));
                unsafe { SetCapture(m.hwnd) };
            }
            Some(true) => return,
            _ => {}
        }
        let Some(grab) = m.grab else { return };
        let snap = |v: f32| if (v - 0.5).abs() < SNAP { 0.5 } else { v };
        m.move_to((snap(at.0 + grab.0), snap(at.1 + grab.1)), &mut self.settings);
        if down == Some(false) {
            m.grab = None;
            // Not on top of another one
            let all = m.widgets();
            if let Some((_, r, middle)) = all.iter().find(|w| w.0 == m.held) {
                // In units of the window, so that near means the same in both directions
                let whole = |a: &[f32; 4]| [a[0] * w, a[1] * h, a[2] * w, a[3] * h];
                let others: Vec<_> = all.iter().filter(|o| o.0 != m.held).map(|o| whole(&o.1)).collect();
                let to = super::hand::clear(&whole(r), &others, &whole(&m.free), 14.0 * h / 1080.0);
                let by = (to[0] / w - r[0], to[1] / h - r[1]);
                if by.0.abs() > 1e-4 || by.1.abs() > 1e-4 {
                    m.move_to((middle.0 + by.0, middle.1 + by.1), &mut self.settings);
                }
            }
            unsafe {
                let _ = ReleaseCapture();
            }
        }
    }

    /// Draws one frame. Afterwards the mover may be gone, if a button was used.
    pub fn draw_mover(&mut self) -> Result<()> {
        let Some(mut m) = self.mover.take() else { return Ok(()) };
        let used = self.draw_mover_frame(&mut m);
        self.input.click = None;
        self.input.activate = false;
        self.mover = Some(m);
        if let Some(save) = used? {
            self.close_mover(save);
        }
        Ok(())
    }

    fn draw_mover_frame(&mut self, m: &mut Mover) -> Result<Option<bool>> {
        let now = Instant::now();
        self.motion.dt = if self.filmed { 1.0 / 60.0 } else { (now - self.last_frame).as_secs_f32().min(0.25) };
        self.clock += self.motion.dt;
        self.last_frame = now;
        self.veil = 1.0;
        unsafe {
            self.gpu.context.ClearState();
            let want = Want::new(&self.settings, Show::unit(m.size), None);
            m.show.update(&self.gpu, &self.settings, want)?;
            m.show.step(self.motion.dt);
            self.gpu.draw_scene(&m.target, m.size, self.settings.scene, self.clock)?;
            m.show.draw(&self.gpu, self.settings.scene, &clock::Now::get(&self.settings), Lens::default());
            self.gpu.context.OMSetRenderTargets(None, None);

            let dpi = GetDpiForWindow(m.hwnd) as f32;
            let (w, h) = view(m.hwnd);
            let target = self.window_target(&m.swap, dpi)?;
            self.dc.SetTarget(&target);
            self.dc.SetDpi(dpi, dpi);
            self.dc.BeginDraw();
            self.dc.DrawBitmap(&m.scene, Some(&rect(0.0, 0.0, w, h)), 1.0, D2D1_INTERPOLATION_MODE_LINEAR, None, None);
            let all = m.widgets();
            for (kind, a, middle) in &all {
                let held = m.grab.is_some() && *kind == m.held;
                if held {
                    // Shows that it sits exactly in the middle
                    if (middle.0 - 0.5).abs() < 0.0006 {
                        self.fill(rect(w / 2.0 - 0.5, 0.0, 1.0, h), 0.0, self.accent, 0.8);
                    }
                    if (middle.1 - 0.5).abs() < 0.0010 {
                        self.fill(rect(0.0, h / 2.0 - 0.5, w, 1.0), 0.0, self.accent, 0.8);
                    }
                }
                let r = grow(rect(a[0] * w, a[1] * h, (a[2] - a[0]) * w, (a[3] - a[1]) * h), 5.0);
                let over = held || m.grab.is_none() && self.input.mouse.is_some_and(|p| contains(&r, p));
                let lit = self.motion.ease(key("taken", *kind), over as u8 as f32, 16.0);
                self.outline(r, 12.0, 1.5 + lit * 0.7, blend(0xFFFFFF, self.accent, lit), 0.4 + 0.5 * lit);
            }

            // The hint and its buttons, at the end of the screen with more room
            self.widgets = 0;
            self.pointer = false;
            let (pw, ph) = (524.0, 60.0);
            let (top, bottom) = (m.free[1] * h + 24.0, m.free[3] * h - ph - 24.0);
            let covered = |y: f32| all.iter().any(|(_, a, _)| a[0] * w < (w + pw) / 2.0 && a[2] * w > (w - pw) / 2.0 && a[1] * h < y + ph && a[3] * h > y);
            let y = if covered(bottom) && !covered(top) { top } else { bottom };
            if m.grab.is_none() {
                m.panel = rect((w - pw) / 2.0, y, pw, ph);
            }
            let (x, y) = (m.panel.left, m.panel.top);
            // It steps back while something is dragged, which may go under it
            self.veil = self.motion.ease(key("hint", 0), if m.grab.is_some() { 0.12 } else { 1.0 }, 14.0);
            self.fill(m.panel, 14.0, PANEL, 0.94);
            self.outline(m.panel, 14.0, 1.0, 0xFFFFFF, 0.14);
            self.text("Drag them where you like", &self.fonts.strong, rect(x + 20.0, y + 12.0, 190.0, 36.0), TEXT);
            if self.button(rect(x + pw - 312.0, y + 12.0, 96.0, 36.0), "Put back", "", false) {
                m.put_back = true;
                shell::apply(shell::ID_PUT_BACK, &mut self.settings);
                m.show.arrange(&self.settings);
            }
            let save = self.button(rect(x + pw - 208.0, y + 12.0, 94.0, 36.0), "Save", "", true);
            let cancel = self.button(rect(x + pw - 106.0, y + 12.0, 94.0, 36.0), "Cancel", "", false);
            self.veil = 1.0;
            self.dc.SetTarget(None);
            self.dc.EndDraw(None, None)?;
            m.swap.Present(1, DXGI_PRESENT(0)).ok()?;
            let enter = self.input.activate && self.input.focus.is_none();
            Ok(if save || enter { Some(true) } else if cancel { Some(false) } else { None })
        }
    }
}

/// The size of a window, in units of 1/96 inch.
fn view(hwnd: HWND) -> Point {
    let mut r = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut r);
        let scale = 96.0 / GetDpiForWindow(hwnd).max(96) as f32;
        (r.right.max(1) as f32 * scale, r.bottom.max(1) as f32 * scale)
    }
}

extern "system" fn mover_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let with = |f: &mut dyn FnMut(&mut App)| with_app(f);
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32;
    let point = || ((lp.0 as i16) as f32 * 96.0 / dpi, ((lp.0 >> 16) as i16) as f32 * 96.0 / dpi);
    unsafe {
        match msg {
            WM_MOUSEMOVE => with(&mut |a| {
                a.input.mouse = Some(point());
                a.drag(point(), None);
            }),
            WM_LBUTTONDOWN => with(&mut |a| {
                a.input.press = Some(point());
                a.input.focus = None;
                a.drag(point(), Some(true));
            }),
            WM_LBUTTONUP => with(&mut |a| {
                let dragged = a.mover.as_ref().is_some_and(|m| m.grab.is_some());
                a.drag(point(), Some(false));
                a.input.click = a.input.press.take().filter(|_| !dragged).map(|down| (down, point()));
                let _ = a.draw_mover();
            }),
            // Something else took the mouse, such as Alt+Tab
            WM_CAPTURECHANGED => with(&mut |a| {
                if let Some(m) = &mut a.mover {
                    m.grab = None;
                }
            }),
            WM_CLOSE => with(&mut |a| a.close_mover(false)),
            WM_KEYDOWN => with(&mut |a| {
                let key = VIRTUAL_KEY(wp.0 as u16);
                let step = match key {
                    VK_ESCAPE => return a.close_mover(false),
                    VK_LEFT => (-1.0, 0.0),
                    VK_RIGHT => (1.0, 0.0),
                    VK_UP => (0.0, -1.0),
                    VK_DOWN => (0.0, 1.0),
                    _ => return a.key(key),
                };
                let (w, h) = view(hwnd);
                if let Some(m) = &mut a.mover {
                    let middle = m.widgets().into_iter().find(|w| w.0 == m.held).map(|w| w.2);
                    if let Some(at) = middle {
                        m.move_to((at.0 + step.0 * 4.0 / w, at.1 + step.1 * 4.0 / h), &mut a.settings);
                    }
                }
            }),
            WM_SETCURSOR if lp.0 as u32 & 0xFFFF == HTCLIENT => {
                let mut cursor = IDC_SIZEALL;
                with(&mut |a| {
                    let on_panel = a.mover.as_ref().zip(a.input.mouse).is_some_and(|(m, p)| m.grab.is_none() && contains(&m.panel, p));
                    if on_panel {
                        cursor = if a.pointer { IDC_HAND } else { IDC_ARROW };
                    }
                });
                SetCursor(LoadCursorW(None, cursor).unwrap_or_default());
                return LRESULT(1);
            }
            WM_ERASEBKGND => return LRESULT(1),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}
