//! The gallery window: live previews of every scene, plus the settings.
//! It runs as its own process, so closing it gives back all the memory it used.
use crate::{clock, gfx::Gpu, shell, Settings, FPS, QUALITY, SCENES};
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const THUMB: (u32, u32) = (480, 270);
const FRAME_MS: u32 = 33;
const PAD: f32 = 32.0;
const GAP: f32 = 18.0;
const HEADER: f32 = 96.0;
const LABEL: f32 = 38.0;

const BACKGROUND: u32 = 0x101318;
const PANEL: u32 = 0x181C23;
const CONTROL: u32 = 0x262C36;
const CONTROL_HOVER: u32 = 0x323A47;
const TEXT: u32 = 0xF1F4F8;
const MUTED: u32 = 0x9BA6B5;
const ACCENT: u32 = 0x5CE6A8;
const ON_ACCENT: u32 = 0x06231A;

fn color(rgb: u32, a: f32) -> D2D1_COLOR_F {
    let c = |shift: u32| (rgb >> shift & 255) as f32 / 255.0;
    D2D1_COLOR_F { r: c(16), g: c(8), b: c(0), a }
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: x, top: y, right: x + w, bottom: y + h }
}

fn grow(r: D2D_RECT_F, by: f32) -> D2D_RECT_F {
    D2D_RECT_F { left: r.left - by, top: r.top - by, right: r.right + by, bottom: r.bottom + by }
}

type Point = (f32, f32);

fn contains(r: &D2D_RECT_F, p: Point) -> bool {
    p.0 >= r.left && p.0 < r.right && p.1 >= r.top && p.1 < r.bottom
}

struct Thumb {
    target: ID3D11RenderTargetView,
    brush: ID2D1BitmapBrush1,
}

/// Clock pictures for the cards, and what they were drawn for.
#[derive(Default)]
struct Clocks {
    key: Option<(usize, u32, u32)>,
    images: Vec<ID2D1Bitmap1>,
}

#[derive(Default)]
struct Input {
    mouse: Option<Point>,
    press: Option<Point>,
    click: Option<(Point, Point)>,
    activate: bool, // Enter or Space
    focus: Option<usize>,
}

/// What a widget should show, and whether it was just used.
struct Response {
    hover: bool,
    focus: bool,
    clicked: bool,
}

struct App {
    hwnd: HWND,
    gpu: Gpu,
    dc: ID2D1DeviceContext,
    swap: IDXGISwapChain1,
    thumbs: Vec<Thumb>,
    clocks: Clocks,
    clock_tab: bool,
    hover: [f32; 32], // how far each card has grown
    brush: ID2D1SolidColorBrush,
    title: IDWriteTextFormat,
    body: IDWriteTextFormat,
    strong: IDWriteTextFormat,
    centered: IDWriteTextFormat,

    input: Input,
    widgets: usize, // how many were laid out so far this frame
    clip: Option<D2D_RECT_F>,
    pointer: bool,
    scroll: f32,
    max_scroll: f32,

    engine: Option<HWND>,
    settings: Settings,
    running: bool,
    autostart: bool,
    starting: Option<Instant>,
    next_query: Instant,
    clock: f32,
    last_frame: Instant,
    drawn_once: bool,
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

impl App {
    fn new(hwnd: HWND) -> Result<Self> {
        unsafe {
            let gpu = Gpu::new(D3D11_CREATE_DEVICE_BGRA_SUPPORT)?;
            let dxgi: IDXGIDevice = gpu.device.cast()?;
            let dc = D2D1CreateDevice(&dxgi, None)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_NONE,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let swap = gpu.factory.CreateSwapChainForHwnd(&gpu.device, hwnd, &desc, None, None)?;

            let mut thumbs = Vec::new();
            for _ in SCENES {
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: THUMB.0,
                    Height: THUMB.1,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
                    ..Default::default()
                };
                let (mut texture, mut target) = (None, None);
                gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
                let texture = texture.unwrap();
                gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
                let bitmap = dc.CreateBitmapFromDxgiSurface(&texture.cast::<IDXGISurface>()?, None)?;
                thumbs.push(Thumb { target: target.unwrap(), brush: dc.CreateBitmapBrush(&bitmap, None, None)? });
            }

            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let format = |size: f32, weight: DWRITE_FONT_WEIGHT, align: DWRITE_TEXT_ALIGNMENT| -> Result<IDWriteTextFormat> {
                let f = write.CreateTextFormat(
                    w!("Segoe UI"), None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"),
                )?;
                f.SetTextAlignment(align)?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                Ok(f)
            };
            let mut app = App {
                hwnd,
                brush: dc.CreateSolidColorBrush(&color(TEXT, 1.0), None)?,
                title: format(28.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                body: format(13.5, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                strong: format(14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_LEADING)?,
                centered: format(13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_TEXT_ALIGNMENT_CENTER)?,
                gpu,
                dc,
                swap,
                thumbs,
                clocks: Clocks::default(),
                clock_tab: false,
                hover: [0.0; 32],
                input: Input::default(),
                widgets: 0,
                clip: None,
                pointer: false,
                scroll: 0.0,
                max_scroll: 0.0,
                engine: None,
                settings: Settings::load(),
                running: false,
                autostart: shell::autostart(),
                starting: None,
                next_query: Instant::now(),
                clock: 28.0,
                last_frame: Instant::now(),
                drawn_once: false,
            };
            if app.engine().is_none() {
                app.start();
            }
            Ok(app)
        }
    }

    // ---- talking to the wallpaper process ----

    /// The wallpaper's control window. Remembered, because a search can miss it while windows come and go.
    fn engine(&mut self) -> Option<HWND> {
        unsafe {
            if !self.engine.is_some_and(|h| IsWindow(h).as_bool()) {
                self.engine = FindWindowW(shell::CONTROL_CLASS, None).ok();
            }
        }
        self.engine
    }

    fn switch(&mut self, id: u32, on: bool) {
        self.change(id | if on { shell::SET_ON } else { shell::SET_OFF });
    }

    fn start(&mut self) {
        shell::launch(true);
        self.starting = Some(Instant::now());
    }

    fn query(&mut self) {
        self.next_query = Instant::now() + Duration::from_millis(250);
        let mut reply = 0usize;
        if let Some(hwnd) = self.engine() {
            unsafe {
                SendMessageTimeoutW(hwnd, shell::WM_QUERY, WPARAM(0), LPARAM(0), SMTO_ABORTIFHUNG, 200, Some(&mut reply));
            }
        }
        self.running = reply != 0;
        if self.running {
            self.settings = Settings::unpack(reply as isize);
            self.starting = None;
        }
        self.starting = self.starting.filter(|t| t.elapsed() < Duration::from_secs(5));
        self.autostart = shell::autostart();
    }

    /// Hands a change to the wallpaper, or saves it for later if that is switched off.
    fn change(&mut self, id: u32) {
        match self.engine() {
            Some(hwnd) => unsafe {
                let _ = PostMessageW(hwnd, shell::WM_CHANGE, WPARAM(id as usize), LPARAM(0));
            },
            None => {
                shell::apply(id, &mut self.settings);
                self.settings.save();
            }
        }
        self.next_query = Instant::now() + Duration::from_millis(60);
    }

    // ---- drawing helpers ----

    fn paint(&self, rgb: u32, alpha: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&color(rgb, alpha)) };
        &self.brush
    }

    fn fill(&self, r: D2D_RECT_F, radius: f32, rgb: u32, alpha: f32) {
        let rounded = D2D1_ROUNDED_RECT { rect: r, radiusX: radius, radiusY: radius };
        unsafe { self.dc.FillRoundedRectangle(&rounded, self.paint(rgb, alpha)) };
    }

    fn outline(&self, r: D2D_RECT_F, radius: f32, width: f32, rgb: u32, alpha: f32) {
        let rounded = D2D1_ROUNDED_RECT { rect: r, radiusX: radius, radiusY: radius };
        unsafe { self.dc.DrawRoundedRectangle(&rounded, self.paint(rgb, alpha), width, None) };
    }

    fn text(&self, s: &str, format: &IDWriteTextFormat, r: D2D_RECT_F, rgb: u32) {
        let wide: Vec<u16> = s.encode_utf16().collect();
        unsafe {
            self.dc.DrawText(
                &wide, format, &r, self.paint(rgb, 1.0), D2D1_DRAW_TEXT_OPTIONS_CLIP, DWRITE_MEASURING_MODE_NATURAL,
            )
        };
    }

    /// Registers something clickable. Tab order is the order of these calls.
    fn widget(&mut self, r: D2D_RECT_F) -> Response {
        let index = self.widgets;
        self.widgets += 1;
        let clip = self.clip;
        let inside = |p: Point| contains(&r, p) && clip.map_or(true, |c| contains(&c, p));
        let hover = self.input.mouse.is_some_and(inside);
        self.pointer |= hover;
        let focus = self.input.focus == Some(index);
        let clicked = self.input.click.is_some_and(|(down, up)| inside(down) && inside(up))
            || (focus && self.input.activate);
        Response { hover, focus, clicked }
    }

    fn focus_ring(&self, r: D2D_RECT_F, radius: f32, response: &Response) {
        if response.focus {
            self.outline(grow(r, 3.0), radius + 3.0, 2.0, TEXT, 1.0);
        }
    }

    fn button(&mut self, r: D2D_RECT_F, label: &str, primary: bool) -> bool {
        let response = self.widget(r);
        let (back, front) = match (primary, response.hover) {
            (true, _) => (ACCENT, ON_ACCENT),
            (false, true) => (CONTROL_HOVER, TEXT),
            (false, false) => (CONTROL, TEXT),
        };
        self.fill(r, 8.0, back, if primary && response.hover { 0.88 } else { 1.0 });
        self.text(label, &self.centered, r, front);
        self.focus_ring(r, 8.0, &response);
        response.clicked
    }

    /// A row of mutually exclusive choices; returns the one just picked.
    fn segments(&mut self, x: f32, y: f32, width: f32, labels: &[String], current: usize) -> Option<usize> {
        let mut picked = None;
        self.fill(rect(x, y, width * labels.len() as f32 + 6.0, 34.0), 8.0, CONTROL, 1.0);
        for (i, label) in labels.iter().enumerate() {
            let r = rect(x + 3.0 + width * i as f32, y + 3.0, width, 28.0);
            let response = self.widget(r);
            if i == current {
                self.fill(r, 6.0, ACCENT, 1.0);
            } else if response.hover {
                self.fill(r, 6.0, CONTROL_HOVER, 1.0);
            }
            self.text(label, &self.centered, r, if i == current { ON_ACCENT } else { TEXT });
            self.focus_ring(r, 6.0, &response);
            if response.clicked && i != current {
                picked = Some(i);
            }
        }
        picked
    }

    fn toggle(&mut self, x: f32, y: f32, width: f32, label: &str, on: bool) -> bool {
        let response = self.widget(rect(x, y, width, 34.0));
        let track = rect(x, y + 7.0, 38.0, 20.0);
        let back = if on { ACCENT } else if response.hover { 0x4A5464 } else { 0x3A4351 };
        self.fill(track, 10.0, back, 1.0);
        let knob = rect(if on { x + 21.0 } else { x + 3.0 }, y + 10.0, 14.0, 14.0);
        self.fill(knob, 7.0, if on { ON_ACCENT } else { TEXT }, 1.0);
        self.text(label, &self.body, rect(x + 48.0, y, width - 48.0, 34.0), TEXT);
        self.focus_ring(track, 10.0, &response);
        response.clicked
    }

    // ---- one frame ----

    fn frame(&mut self) -> Result<()> {
        let result = self.draw_frame();
        // Cleared even after an error, so that one click is never acted on twice.
        self.input.click = None;
        self.input.activate = false;
        result
    }

    fn draw_frame(&mut self) -> Result<()> {
        if self.starting.is_some() || Instant::now() >= self.next_query {
            self.query();
        }
        unsafe {
            let dpi = GetDpiForWindow(self.hwnd) as f32;
            let mut client = RECT::default();
            GetClientRect(self.hwnd, &mut client)?;
            if client.right == 0 || client.bottom == 0 {
                return Ok(());
            }

            // Previews move only while this window is the one in use.
            let now = Instant::now();
            let active = GetForegroundWindow() == self.hwnd;
            if active {
                self.clock += (now - self.last_frame).as_secs_f32().min(0.25);
            }
            self.last_frame = now;
            if active || !self.drawn_once {
                self.drawn_once = true;
                self.gpu.context.ClearState();
                for (i, t) in self.thumbs.iter().enumerate() {
                    self.gpu.draw_scene(&t.target, THUMB, i, self.clock)?;
                }
                self.gpu.context.OMSetRenderTargets(None, None);
            }

            let surface: IDXGISurface = self.swap.GetBuffer(0)?;
            let props = D2D1_BITMAP_PROPERTIES1 {
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
                dpiX: dpi,
                dpiY: dpi,
                bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
                ..Default::default()
            };
            let target = self.dc.CreateBitmapFromDxgiSurface(&surface, Some(&props))?;
            self.dc.SetTarget(&target);
            self.dc.SetDpi(dpi, dpi);
            self.dc.BeginDraw();
            self.dc.Clear(Some(&color(BACKGROUND, 1.0)));
            self.layout(client.right as f32 * 96.0 / dpi, client.bottom as f32 * 96.0 / dpi);
            self.dc.SetTarget(None);
            self.dc.EndDraw(None, None)?;
            self.swap.Present(1, DXGI_PRESENT(0)).ok()?;
        }
        Ok(())
    }

    fn layout(&mut self, width: f32, height: f32) {
        self.widgets = 0;
        self.pointer = false;
        let inner = width - 2.0 * PAD;

        // Settings bar: wraps onto a second line when the window is narrow.
        let items: [f32; 4] = if self.clock_tab { [346.0, 292.0, 128.0, 128.0] } else { [292.0, 330.0, 172.0, 176.0] };
        let mut places = [(0.0, 0.0); 4];
        let (mut x, mut line) = (0.0, 0.0);
        for (place, w) in places.iter_mut().zip(items) {
            if x > 0.0 && x + w > inner {
                x = 0.0;
                line += 1.0;
            }
            *place = (PAD + x, line * 46.0);
            x += w + 24.0;
        }
        let bar = 34.0 + line * 46.0 + 2.0 * 20.0;
        let bar_top = height - bar;

        // Header
        self.text("Wallpapers", &self.title, rect(PAD, 22.0, 320.0, 38.0), TEXT);
        let status = if self.running && self.settings.paused {
            "Paused".to_string()
        } else if self.running {
            format!("{} is on your desktop", SCENES[self.settings.scene].0)
        } else if self.starting.is_some() {
            "Starting...".to_string()
        } else {
            "Off. Pick a scene to turn it on".to_string()
        };
        self.text(&status, &self.body, rect(PAD, 58.0, 236.0, 22.0), MUTED);
        let tabs = ["Scenes", "Clocks"].map(String::from);
        if let Some(tab) = self.segments(PAD + 250.0, 33.0, 78.0, &tabs, self.clock_tab as usize) {
            self.clock_tab = tab == 1;
            self.scroll = 0.0;
            self.hover = [0.0; 32];
        }
        let right = width - PAD;
        if self.running {
            let paused = self.settings.paused;
            if self.button(rect(right - 214.0, 32.0, 100.0, 36.0), if paused { "Resume" } else { "Pause" }, paused) {
                self.switch(shell::ID_PAUSE, !paused);
            }
            if self.button(rect(right - 104.0, 32.0, 104.0, 36.0), "Turn off", false) {
                self.change(shell::ID_QUIT);
            }
        } else if self.starting.is_none() && self.button(rect(right - 104.0, 32.0, 104.0, 36.0), "Turn on", true) {
            self.start();
        }

        // Cards: one per scene, or one per clock in front of the current scene
        let clock_tab = self.clock_tab;
        let (count, narrowest, most) = if clock_tab { (clock::CHOICES, 165.0, 6) } else { (SCENES.len(), 200.0, 5) };
        let view = D2D_RECT_F { left: 0.0, top: HEADER, right: width, bottom: bar_top };
        let columns = (((inner + GAP) / (narrowest + GAP)) as usize).clamp(1, most);
        let card = (inner - GAP * (columns - 1) as f32) / columns as f32;
        let image = card * 9.0 / 16.0;
        let row = image + LABEL + 10.0;
        let rows = count.div_ceil(columns);
        self.max_scroll = (row * rows as f32 + 6.0 - (bar_top - HEADER)).max(0.0);
        self.scroll = self.scroll.clamp(0.0, self.max_scroll);
        if clock_tab {
            self.draw_clocks(image);
        }
        unsafe { self.dc.PushAxisAlignedClip(&view, D2D1_ANTIALIAS_MODE_ALIASED) };
        self.clip = Some(view);
        let mut chosen = None;
        for i in 0..count {
            let name = if clock_tab { clock::choice_name(i) } else { SCENES[i].0 };
            let scene = if clock_tab { self.settings.scene } else { i };
            let x = PAD + (i % columns) as f32 * (card + GAP);
            let mut y = HEADER + 6.0 + (i / columns) as f32 * row - self.scroll;
            // Keep the card reached by keyboard in view.
            if self.input.focus == Some(self.widgets) && self.max_scroll > 0.0 {
                let shift = (y + row - bar_top).max(0.0) - (HEADER + 6.0 - y).max(0.0);
                self.scroll += shift;
                y -= shift;
            }
            let r = rect(x, y, card, image);
            let response = self.widget(rect(x, y, card, image + LABEL));
            self.hover[i] += ((response.hover as u8 as f32) - self.hover[i]) * 0.35;
            let lift = self.hover[i] * 4.0;
            let shown = grow(r, lift);
            let (sx, sy) = ((card + 2.0 * lift) / THUMB.0 as f32, (image + 2.0 * lift) / THUMB.1 as f32);
            let rounded = D2D1_ROUNDED_RECT { rect: shown, radiusX: 10.0, radiusY: 10.0 };
            unsafe {
                let m = Matrix3x2 { M11: sx, M12: 0.0, M21: 0.0, M22: sy, M31: shown.left, M32: shown.top };
                self.thumbs[scene].brush.SetTransform(&m);
                self.dc.FillRoundedRectangle(&rounded, &self.thumbs[scene].brush);
                if let Some(picture) = i.checked_sub(1).filter(|_| clock_tab).and_then(|n| self.clocks.images.get(n)) {
                    let size = picture.GetSize();
                    let place = rect(x + (card - size.width) / 2.0, y + (image - size.height) / 2.0, size.width, size.height);
                    self.dc.DrawBitmap(picture, Some(&place), 1.0, D2D1_INTERPOLATION_MODE_LINEAR, None, None);
                }
            }
            let selected = if clock_tab { self.settings.clock } else { self.settings.scene };
            let current = i == selected && (self.running || self.starting.is_some());
            if current {
                self.outline(grow(shown, 2.5), 12.0, 2.5, ACCENT, 1.0);
            } else {
                self.outline(shown, 10.0, 1.0, 0xFFFFFF, if response.hover { 0.40 } else { 0.10 });
            }
            if response.focus {
                self.outline(grow(shown, 6.0), 15.0, 2.0, TEXT, 1.0);
            }
            self.text(name, &self.strong, rect(x + 2.0, y + image + 6.0, card - 62.0, 26.0), TEXT);
            if current {
                let badge = rect(x + card - 58.0, y + image + 9.0, 58.0, 21.0);
                self.fill(badge, 10.5, ACCENT, 0.16);
                self.text("Active", &self.centered, badge, ACCENT);
            }
            if response.clicked {
                chosen = Some(i);
            }
        }
        self.clip = None;
        unsafe { self.dc.PopAxisAlignedClip() };
        if let Some(i) = chosen {
            self.change(if clock_tab { shell::ID_CLOCK } else { shell::ID_SCENE } + i as u32);
            if !self.running && self.starting.is_none() {
                self.start();
            }
        }

        // Settings bar
        self.fill(rect(0.0, bar_top, width, bar), 0.0, PANEL, 1.0);
        let top = bar_top + 20.0;
        if clock_tab {
            self.clock_bar(top, places, items);
            return;
        }
        let (x, y) = places[0];
        self.text("Frame rate", &self.body, rect(x, top + y, 80.0, 34.0), MUTED);
        let labels = FPS.map(|f| f.to_string());
        if let Some(i) = self.segments(x + 80.0, top + y, 50.0, &labels, self.settings.fps) {
            self.change(shell::ID_FPS + i as u32);
        }
        let (x, y) = places[1];
        self.text("Resolution", &self.body, rect(x, top + y, 80.0, 34.0), MUTED);
        let labels = QUALITY.map(|q| q.0.split(' ').next().unwrap_or_default().to_string());
        if let Some(i) = self.segments(x + 80.0, top + y, 80.0, &labels, self.settings.quality) {
            self.change(shell::ID_QUALITY + i as u32);
        }
        let (x, y) = places[2];
        if self.toggle(x, top + y, items[2], "Pause on battery", self.settings.pause_on_battery) {
            self.switch(shell::ID_BATTERY, !self.settings.pause_on_battery);
        }
        let (x, y) = places[3];
        if self.toggle(x, top + y, items[3], "Start with Windows", self.autostart) {
            self.switch(shell::ID_AUTOSTART, !self.autostart);
        }
    }

    fn clock_bar(&mut self, top: f32, places: [Point; 4], items: [f32; 4]) {
        let (x, y) = places[0];
        self.text("Position", &self.body, rect(x, top + y, 60.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 60.0, top + y, 70.0, &clock::PLACES.map(String::from), self.settings.clock_place) {
            self.change(shell::ID_PLACE + i as u32);
        }
        let (x, y) = places[1];
        self.text("Size", &self.body, rect(x, top + y, 38.0, 34.0), MUTED);
        let labels = clock::SIZES.map(|s| s.0.to_string());
        if let Some(i) = self.segments(x + 38.0, top + y, 82.0, &labels, self.settings.clock_size) {
            self.change(shell::ID_SIZE + i as u32);
        }
        let (x, y) = places[2];
        if self.toggle(x, top + y, items[2], "24-hour", self.settings.h24) {
            self.switch(shell::ID_H24, !self.settings.h24);
        }
        let (x, y) = places[3];
        if self.toggle(x, top + y, items[3], "Show date", self.settings.date) {
            self.switch(shell::ID_DATE, !self.settings.date);
        }
    }

    /// Prepares the clock pictures for cards this tall. Each is drawn to fill its card, not to scale.
    fn draw_clocks(&mut self, card_height: f32) {
        let dpi = unsafe { GetDpiForWindow(self.hwnd) } as f32;
        let height = card_height * dpi / 96.0;
        let now = clock::Now::get(&self.settings);
        let key = (self.settings.scene, now.stamp(), height as u32);
        if self.clocks.key == Some(key) {
            return;
        }
        let scene = self.settings.scene;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: dpi,
            dpiY: dpi,
            ..Default::default()
        };
        self.clocks.images = (1..clock::CHOICES)
            .filter_map(|i| {
                let style = clock::style_for(i, scene)?;
                let image = clock::render(style, scene, &now, height / clock::preview_height(style)).ok()?;
                let size = D2D_SIZE_U { width: image.w as u32, height: image.h as u32 };
                unsafe { self.dc.CreateBitmap(size, Some(image.px.as_ptr().cast()), size.width * 4, &props).ok() }
            })
            .collect();
        self.clocks.key = Some(key);
    }

    fn resize(&mut self) -> Result<()> {
        unsafe {
            self.dc.SetTarget(None);
            self.swap.ResizeBuffers(0, 0, 0, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))
        }
    }

    fn key(&mut self, key: VIRTUAL_KEY) {
        let last = self.widgets.saturating_sub(1);
        let back = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let step = match key {
            VK_TAB if back => -1,
            VK_TAB | VK_RIGHT | VK_DOWN => 1,
            VK_LEFT | VK_UP => -1,
            VK_RETURN | VK_SPACE => {
                self.input.activate = true;
                return;
            }
            _ => return,
        };
        self.input.focus = Some(match self.input.focus {
            None => 0,
            Some(i) if step > 0 => if i >= last { 0 } else { i + 1 },
            Some(i) => if i == 0 { last } else { i - 1 },
        });
    }
}

extern "system" fn gallery_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // Skipped when a message arrives while a frame is being drawn.
    let with = |f: &mut dyn FnMut(&mut App)| {
        APP.with(|a| {
            if let Ok(mut a) = a.try_borrow_mut() {
                if let Some(app) = a.as_mut() {
                    f(app);
                }
            }
        })
    };
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32;
    let point = || ((lp.0 as i16) as f32 * 96.0 / dpi, ((lp.0 >> 16) as i16) as f32 * 96.0 / dpi);
    unsafe {
        match msg {
            WM_TIMER => {
                if !IsIconic(hwnd).as_bool() {
                    let mut lost = false;
                    with(&mut |a| lost = a.frame().is_err());
                    if lost {
                        // The GPU was reset: build everything again.
                        APP.with(|a| {
                            let mut a = a.borrow_mut();
                            *a = None;
                            *a = App::new(hwnd).ok();
                        });
                    }
                }
            }
            WM_SIZE => with(&mut |a| {
                if wp.0 as u32 != SIZE_MINIMIZED && a.resize().is_ok() {
                    let _ = a.frame();
                }
            }),
            WM_MOUSEMOVE => {
                with(&mut |a| a.input.mouse = Some(point()));
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                });
            }
            WM_MOUSELEAVE => with(&mut |a| a.input.mouse = None),
            WM_LBUTTONDOWN => with(&mut |a| {
                a.input.press = Some(point());
                a.input.focus = None;
            }),
            WM_LBUTTONUP => with(&mut |a| {
                a.input.click = a.input.press.take().map(|down| (down, point()));
                let _ = a.frame(); // at once, so that a second quick click cannot replace this one
            }),
            WM_MOUSEWHEEL => with(&mut |a| {
                a.input.focus = None;
                a.scroll = (a.scroll - (wp.0 >> 16) as i16 as f32 * 0.7).clamp(0.0, a.max_scroll);
            }),
            WM_KEYDOWN if wp.0 as u16 == VK_ESCAPE.0 => {
                let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            WM_KEYDOWN => with(&mut |a| a.key(VIRTUAL_KEY(wp.0 as u16))),
            WM_SETCURSOR if lp.0 as u32 & 0xFFFF == HTCLIENT => {
                let mut hand = false;
                with(&mut |a| hand = a.pointer);
                SetCursor(LoadCursorW(None, if hand { IDC_HAND } else { IDC_ARROW }).unwrap_or_default());
                return LRESULT(1);
            }
            WM_GETMINMAXINFO => {
                let info = &mut *(lp.0 as *mut MINMAXINFO);
                info.ptMinTrackSize = POINT { x: (740.0 * dpi / 96.0) as i32, y: (480.0 * dpi / 96.0) as i32 };
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            WM_ERASEBKGND => return LRESULT(1),
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}

pub fn run() -> Result<()> {
    unsafe {
        if let Ok(open) = FindWindowW(shell::GALLERY_CLASS, None) {
            if IsIconic(open).as_bool() {
                let _ = ShowWindow(open, SW_RESTORE);
            }
            let _ = SetForegroundWindow(open);
            return Ok(());
        }
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(gallery_proc),
            hInstance: inst,
            hIcon: shell::app_icon(48),
            hIconSm: shell::app_icon(24),
            lpszClassName: shell::GALLERY_CLASS,
            ..Default::default()
        });

        // 1220 x 790 on a normal display, centred, and never larger than the work area.
        let mut work = RECT::default();
        SystemParametersInfoW(SPI_GETWORKAREA, 0, Some((&mut work as *mut RECT).cast()), Default::default())?;
        let scale = GetDpiForSystem() as f32 / 96.0;
        let (ww, wh) = (work.right - work.left, work.bottom - work.top);
        let (w, h) = (((1220.0 * scale) as i32).min(ww), ((790.0 * scale) as i32).min(wh));
        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0), shell::GALLERY_CLASS, w!("SAGE - Sagnik Advanced Graphics Engine"), WS_OVERLAPPEDWINDOW,
            work.left + (ww - w) / 2, work.top + (wh - h) / 2, w, h, None, None, inst, None,
        )?;
        let dark = TRUE;
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE, (&dark as *const BOOL).cast(), 4);
        let caption = COLORREF(0x181310); // BACKGROUND, as BGR
        let _ = DwmSetWindowAttribute(hwnd, DWMWA_CAPTION_COLOR, (&caption as *const COLORREF).cast(), 4);

        let app = App::new(hwnd)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = ShowWindow(hwnd, SW_SHOWDEFAULT);
        SetTimer(hwnd, 1, FRAME_MS, None);

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|a| a.borrow_mut().take());
        Ok(())
    }
}
