//! The gallery window: live previews of every scene, plus the settings.
//! It runs as its own process, so closing it gives back all the memory it used.
use crate::widgets::{self, show::{Lens, Show}, Want};
use crate::{clock, gfx::{prepare_scenes, Gpu, Panel, Ready, WindowLook}, shell, shell::animations, update, Settings, FPS, QUALITY, SCENES};
use std::cell::RefCell;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};
use windows::core::{w, Interface, Result, PCWSTR};
use windows::Foundation::Numerics::Matrix3x2;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct2D::Common::*;
use windows::Win32::Graphics::Direct2D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectWrite::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::WaitForSingleObject;
use windows::Win32::UI::Controls::WM_MOUSELEAVE;
use windows::Win32::UI::HiDpi::*;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[cfg(test)]
mod film;
mod dock;
mod frame;
mod getting;
mod hand;
mod icons;
mod motion;
mod mover;
mod panel;
mod shelf;
mod updates;
mod write;
#[cfg(test)]
pub use shelf::best;
use motion::{blend, key, light, mix, settle, Motion, Spring};

const THUMB: (u32, u32) = (400, 225);
const PAD: f32 = 32.0;
const GAP: f32 = 20.0;
const LABEL: f32 = 38.0;
/// How round buttons are; what lies in them is less so.
const CONTROL: f32 = 10.0;
/// The strip with the tabs, by which the window can be moved.
const TOP: f32 = 52.0;
/// While something moves the window follows the screen; the wallpapers in it need no more than this.
const SCENE_SECONDS: f32 = 1.0 / 30.0;

/// What the wallpaper says about itself, and what else is read again from time to time.
struct Answer {
    /// Everything, whether it follows the day, the places, the widgets. 0 is no answer.
    said: [isize; 4],
    /// The usage bars and the favourites.
    masks: [isize; crate::MASKS],
    /// More about each kind of widget, if that changed.
    kinds: Vec<isize>,
    known: update::Known,
    autostart: bool,
}

impl Answer {
    /// `more`: what is known here about the widgets.
    fn get(engine: Option<isize>, more: isize) -> Self {
        crate::desk::refresh();
        let ask = |what: usize| {
            let mut reply = 0usize;
            if let Some(hwnd) = engine {
                unsafe { SendMessageTimeoutW(HWND(hwnd as *mut _), shell::WM_QUERY, WPARAM(what), LPARAM(0), SMTO_ABORTIFHUNG, 200, Some(&mut reply)) };
            }
            reply as isize
        };
        let said = [0, 1, 2, 3].map(ask);
        let masks = std::array::from_fn(|i| ask(shell::ASK_MASK + i));
        let kinds = if said[3] != 0 && said[3] != more { (0..widgets::ALL).map(|kind| ask(shell::ASK_KIND + kind)).collect() } else { Vec::new() };
        Answer { said, masks, kinds, known: update::Known::load(), autostart: shell::autostart() }
    }
}

/// How hard the graphics card works on the wallpapers in this window. If they are too much for it they move less often,
/// so that the window itself stays quick.
struct Effort {
    timer: crate::usage::GpuTimer,
    since: f32,
    /// How many times longer a picture stays than it should.
    slower: f32,
    /// Whether the large view has fewer pixels.
    small: bool,
    /// About how long a frame takes while something moves, in seconds.
    frame: f32,
    /// Not back to more before this time, and how much longer it takes at the next attempt.
    until: f32,
    patience: f32,
}

impl Effort {
    fn follow(&mut self, wall: f32) {
        let seconds = wall - self.since;
        if seconds < 0.5 {
            return;
        }
        self.since = wall;
        let busy = self.timer.take(seconds).unwrap_or(0.0);
        #[cfg(test)]
        if std::env::var_os("SAGE_TELL").is_some() {
            println!("{wall:.1} s: busy {busy:.2}, frame {:.1} ms, {} times", self.frame * 1000.0, self.slower);
        }
        let late = self.frame > 0.023; // fewer than about 45 a second
        if busy > 0.9 || late && (busy > 0.5 || self.slower < 4.0) {
            self.slower = (self.slower * if busy > 1.0 { 4.0 } else { 2.0 }).min(32.0);
            self.small |= self.slower > 2.0;
            self.until = wall + self.patience;
            self.patience = (self.patience * 2.0).min(60.0);
        } else if busy < 0.15 && !late && wall > self.until {
            self.slower = (self.slower / 2.0).max(1.0);
        }
    }

    fn seconds(&self) -> f32 {
        SCENE_SECONDS * self.slower
    }
}

const PANEL: u32 = 0x14171D;
const TEXT: u32 = 0xF6F8FB;
const MUTED: u32 = 0xBCC4D0;

/// Pictures in the system's own icon font.
mod icon {
    pub const PAUSE: &str = "\u{E769}";
    pub const PLAY: &str = "\u{E768}";
    pub const POWER: &str = "\u{E7E8}";
    pub const GET: &str = "\u{E896}";
    pub const AGAIN: &str = "\u{E72C}";
    pub const MOVE: &str = "\u{E7C2}";
    pub const NEXT: &str = "\u{E76C}";
    pub const BACK: &str = "\u{E76B}";
    pub const UP: &str = "\u{E70E}";
    pub const DOWN: &str = "\u{E70D}";
    pub const LESS: &str = "\u{E738}";
    pub const MORE: &str = "\u{E710}";
    pub const CROSS: &str = "\u{E711}";
    pub const CHECK: &str = "\u{E73E}";
    pub const UNDO: &str = "\u{E7A7}";
    pub const RESET: &str = "\u{E777}";
    pub const COPY: &str = "\u{E8C8}";
    pub const SHUT: &str = "\u{E89F}";
    pub const OPEN: &str = "\u{E8A0}";
    pub const HEART: [&str; 2] = ["\u{EB51}", "\u{EB52}"];
    pub const SPARK: &str = "\u{E734}";
    pub const WINDOW: [&str; 4] = ["\u{E921}", "\u{E922}", "\u{E8BB}", "\u{E923}"];
}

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

fn swap_chain_desc() -> DXGI_SWAP_CHAIN_DESC1 {
    DXGI_SWAP_CHAIN_DESC1 {
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: 2,
        Scaling: DXGI_SCALING_NONE,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
        ..Default::default()
    }
}

/// Something a scene can be drawn into, and the same as a picture for the window.
fn picture(gpu: &Gpu, dc: &ID2D1DeviceContext, size: (u32, u32)) -> Result<(ID3D11RenderTargetView, ID2D1Bitmap1)> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: size.0,
        Height: size.1,
        MipLevels: 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
        ..Default::default()
    };
    let (mut texture, mut target) = (None, None);
    unsafe {
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        let texture = texture.unwrap();
        gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        Ok((target.unwrap(), dc.CreateBitmapFromDxgiSurface(&texture.cast::<IDXGISurface>()?, Some(&props))?))
    }
}

fn contains(r: &D2D_RECT_F, p: Point) -> bool {
    p.0 >= r.left && p.0 < r.right && p.1 >= r.top && p.1 < r.bottom
}

/// Something a scene can be drawn into, and then shown as a card or as the large view.
struct Surface {
    target: ID3D11RenderTargetView,
    view: ID3D11ShaderResourceView,
}

fn surface(gpu: &Gpu, size: (u32, u32), format: DXGI_FORMAT) -> Result<Surface> {
    let desc = D3D11_TEXTURE2D_DESC {
        Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: format,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
        ..Default::default()
    };
    let (mut texture, mut target, mut view) = (None, None, None);
    unsafe {
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        let texture = texture.unwrap();
        gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
        gpu.device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
    }
    Ok(Surface { target: target.unwrap(), view: view.unwrap() })
}

/// The large view. A new picture is made in strips over several frames while the last one is shown.
struct Hero {
    size: (u32, u32),
    /// Shown, being made, and the wallpaper before this one.
    faces: [Surface; 3],
    scenes: [Option<usize>; 3],
    /// How many strips are drawn, of how many, and the rows they cover.
    strip: u32,
    parts: u32,
    rows: [f32; 2],
    time: f32,
    made: f32,
}

/// The new wallpaper on its way into the large view: from the card that was clicked, if any.
struct Growing {
    from: Option<D2D_RECT_F>,
    at: Spring,
}

#[derive(Clone, Copy, Default)]
struct Card {
    hover: Spring,
    press: Spring,
    tilt: [Spring; 2],
    chosen: Spring,
    shown: Spring,
    light: Point,
    /// Seconds since it could be seen, and how long it waits for its turn.
    age: f32,
    delay: f32,
}

/// Clocks take a while to draw, so another thread does it and hands them over one by one.
struct Painter(Receiver<(usize, Option<clock::Image>)>);

impl Painter {
    fn new(count: usize, paint: impl Fn(usize) -> Option<clock::Image> + Send + 'static) -> Self {
        let (send, receive) = channel();
        std::thread::spawn(move || {
            // Stops early if nobody wants them any more
            let _ = (0..count).try_for_each(|i| send.send((i, paint(i))));
        });
        Painter(receive)
    }
}

/// One for each wallpaper, or for each look of a widget.
const CARDS: usize = if SCENES.len() > 32 { SCENES.len() } else { 32 };

/// Pictures of a widget for the cards, what they were drawn for, and how long each was seen.
#[derive(Default)]
struct Clocks {
    key: Option<u64>,
    images: Vec<Option<ID2D1Bitmap1>>,
    ages: Vec<f32>,
    painter: Option<Painter>,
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
#[derive(Default)]
struct Response {
    hover: bool,
    down: bool,
    focus: bool,
    clicked: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Scenes,
    Widgets,
    Updates,
}

/// What is known about new versions.
struct News {
    known: update::Known,
    /// The search that is under way.
    looking: Option<std::process::Child>,
    /// Seconds since it was started.
    since: f32,
    /// The words on the page, and for how long.
    said: (String, f32),
    /// What a version brings, for the one that can be had.
    table: Option<(Option<update::Version>, Option<update::Table>)>,
    /// For how long it can be seen, and whether it was opened in a narrow window.
    seen: f32,
    open: bool,
    /// Pictures of its emojis, and those that are still being painted.
    signs: Vec<(String, Option<ID2D1Bitmap1>)>,
    painter: Option<Painter>,
    waiting: Vec<usize>,
}

struct Fonts {
    write: IDWriteFactory,
    large: IDWriteTextFormat,
    digits: IDWriteTextFormat,
    /// In the middle of the page about updates: large, the same in a small window, and the line below.
    headline: [IDWriteTextFormat; 2],
    line: IDWriteTextFormat,
    /// Takes as many lines as it needs.
    area: IDWriteTextFormat,
    right_small: IDWriteTextFormat,
    centered_small: IDWriteTextFormat,
    mark: IDWriteTextFormat,
    drop: IDWriteTextFormat,
    quote: IDWriteTextFormat,
    cell: IDWriteTextFormat,
    cell_strong: IDWriteTextFormat,
    name: IDWriteTextFormat,
    label: IDWriteTextFormat,
    body: IDWriteTextFormat,
    strong: IDWriteTextFormat,
    small: IDWriteTextFormat,
    centered: IDWriteTextFormat,
    icon: IDWriteTextFormat,
    dock: IDWriteTextFormat,
    badge: IDWriteTextFormat,
    small_icon: IDWriteTextFormat,
}

struct App {
    hwnd: HWND,
    gpu: Gpu,
    look: WindowLook,
    dc: ID2D1DeviceContext,
    swap: IDXGISwapChain2,
    /// Signalled when the screen can take another picture.
    vsync: HANDLE,
    brush: ID2D1SolidColorBrush,
    fonts: Fonts,

    thumbs: Vec<Surface>,
    drawn: [Option<f32>; SCENES.len()], // when, in seconds of `wall`
    hero: Option<Hero>,
    growing: Option<Growing>,
    glow: Surface,
    glowed: Option<f32>,
    /// The glow as it is shown behind everything, and whether it is up to date.
    mist: Surface,
    misty: bool,
    effort: Effort,
    panels: Vec<frame::Piece>, // what this frame shows, from back to front
    on_top: Option<frame::Piece>,

    tab: Tab,
    tab_age: f32,
    visible: u128, // the scenes that cards show
    clocks: Clocks,
    /// The clock on the large view, and where its middle is and how solid.
    front: Show,
    front_at: Option<(Point, f32)>,
    /// All widgets as they are on the desktop, and where the corner of that picture is and how solid.
    stage: Show,
    stage_at: Option<(Point, f32)>,
    /// The widget that the mouse holds on the small screen, and what can be undone.
    hand: Option<hand::Hand>,
    bench: hand::Tools,
    shelf: usize, // which wallpapers are shown, see `shelf::SHELVES`
    pointed: Option<usize>, // the widget whose switch is under the mouse
    mover: Option<mover::Mover>,
    place_clock: bool, // the button for it was just used
    /// The widget whose panel is open, and for how long.
    picked: usize,
    picked_age: f32,
    dock: dock::Dock,
    choosing: Option<usize>, // which of the cities is being changed
    writing: Option<write::Writing>,
    write_now: Option<write::Field>, // the desktop asked for it
    /// The text or list in the panel that can be rolled, and how far it goes.
    roll: Spring,
    roll_to: f32,
    roll_area: Option<(D2D_RECT_F, f32)>,
    /// The task that was just removed: where it was, and for how long it can still come back.
    undo: Option<(usize, crate::desk::Task, f32)>,
    /// The row at which the list opens or closes, by how much of a row, and whether a task came back there.
    gap: (usize, Spring, bool),
    hold: (u64, f32, u32), // the button that is held, for how long, and how often it acted
    last_clock: usize, // what to show when the clock is switched on again

    motion: Motion,
    wides: RefCell<std::collections::HashMap<u64, f32>>, // see `wide_of`
    cards: [Card; CARDS],
    accent: u32,
    scene: usize,         // the one that the window shows
    before: usize,        // and the one until then
    /// Whether the first wallpaper is there. Until then the app's sign is in its place.
    opened: bool,
    emblem: Option<Panel>,
    renamed: Spring,      // from the old name to the new one
    veil: f32,            // how solid text and controls are drawn now
    origin: Option<D2D_RECT_F>, // the card that was just clicked

    input: Input,
    last_input: Instant,
    widgets: usize, // how many were laid out so far this frame
    clip: Option<D2D_RECT_F>,
    pointer: bool,
    beam: bool, // the mouse is over something to write in
    caption: Option<usize>, // the window button under the mouse
    grid: (usize, usize, usize), // first card, how many, columns
    reveal: bool,           // the focus moved: bring it into view
    scroll: Spring,
    scroll_to: f32,
    max_scroll: f32,
    /// The looks on the page with the widgets slide sideways: where they are, where they go, how far they can.
    strip: Spring,
    strip_to: f32,
    strip_most: f32,
    strip_find: bool, // begin at the look that is on
    /// The look under the mouse, and for how long: the small screen tries it on.
    trying: Option<(usize, f32)>,

    news: News,
    getting: getting::Getting,
    engine: Option<HWND>,
    settings: Settings,
    running: bool,
    autostart: bool,
    starting: Option<Instant>,
    next_query: Instant,
    answer: Option<Receiver<Answer>>,
    clock: f32,
    wall: f32,
    filmed: bool, // by a test: every frame is as long, and none waits for the screen
    period: f32, // between two frames, about
    last_frame: Instant,
    ready: Ready,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.vsync);
        }
    }
}

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

const WAITABLE: DXGI_SWAP_CHAIN_FLAG = DXGI_SWAP_CHAIN_FLAG_FRAME_LATENCY_WAITABLE_OBJECT;

impl App {
    fn new(hwnd: HWND) -> Result<Self> {
        unsafe {
            let gpu = Gpu::new(D3D11_CREATE_DEVICE_BGRA_SUPPORT)?;
            let dxgi: IDXGIDevice = gpu.device.cast()?;
            let dc = D2D1CreateDevice(&dxgi, None)?.CreateDeviceContext(D2D1_DEVICE_CONTEXT_OPTIONS_NONE)?;
            dc.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE); // the background moves
            let desc = DXGI_SWAP_CHAIN_DESC1 { Flags: WAITABLE.0 as u32, ..swap_chain_desc() };
            let effort = Effort { timer: crate::usage::GpuTimer::new(&gpu.device), since: 0.0, slower: 1.0, small: false, frame: 0.0, until: 0.0, patience: 4.0 };
            let swap: IDXGISwapChain2 = gpu.factory.CreateSwapChainForHwnd(&gpu.device, hwnd, &desc, None, None)?.cast()?;
            swap.SetMaximumFrameLatency(1)?;

            let thumbs = SCENES.iter().map(|_| surface(&gpu, THUMB, DXGI_FORMAT_B8G8R8A8_UNORM)).collect::<Result<Vec<_>>>()?;
            let settings = Settings::load();
            let ready = prepare_scenes(shelf::first(settings.scene));
            let mut app = App {
                hwnd,
                look: gpu.interface()?,
                brush: dc.CreateSolidColorBrush(&color(TEXT, 1.0), None)?,
                fonts: Fonts::new()?,
                glow: surface(&gpu, frame::GLOW, DXGI_FORMAT_R16G16B16A16_FLOAT)?,
                mist: surface(&gpu, frame::MIST, DXGI_FORMAT_R16G16B16A16_FLOAT)?,
                misty: false,
                vsync: swap.GetFrameLatencyWaitableObject(),
                gpu, dc, swap, thumbs,
                drawn: [None; SCENES.len()],
                hero: None,
                growing: None,
                glowed: None,
                effort,
                panels: Vec::new(),
                on_top: None,
                tab: Tab::Scenes,
                tab_age: 0.0,
                visible: 0,
                clocks: Clocks::default(),
                front: Show::new((1, 1), [0, 0, 1, 1]),
                front_at: None,
                stage: { let mut show = Show::new((1, 1), [0, 0, 1, 1]); show.glides = true; show },
                stage_at: None,
                hand: None,
                bench: Default::default(),
                shelf: 0,
                pointed: None,
                mover: None,
                place_clock: false,
                picked: widgets::CLOCK,
                picked_age: 9.0,
                undo: None,
                gap: (0, Spring::default(), false),
                dock: Default::default(),
                choosing: None,
                writing: None,
                write_now: None,
                roll: Spring::default(),
                roll_to: 0.0,
                roll_area: None,
                hold: Default::default(),
                last_clock: 1,
                motion: Motion { still: !animations(), ..Default::default() },
                cards: [Card::default(); CARDS],
                wides: Default::default(),
                accent: frame::accent(settings.scene),
                scene: settings.scene,
                before: settings.scene,
                opened: false,
                emblem: None,
                renamed: Spring::new(1.0),
                veil: 1.0,
                origin: None,
                input: Input::default(),
                last_input: Instant::now(),
                widgets: 0,
                clip: None,
                pointer: false,
                beam: false,
                caption: None,
                grid: (0, 0, 1),
                reveal: false,
                scroll: Spring::default(),
                scroll_to: 0.0,
                max_scroll: 0.0,
                strip: Spring::default(),
                strip_to: 0.0,
                strip_most: 0.0,
                strip_find: true,
                trying: None,
                news: News { known: update::Known::load(), looking: None, since: 9.0, said: Default::default(), table: None, seen: 0.0, open: false, signs: Vec::new(), painter: None, waiting: Vec::new() },
                getting: Default::default(),
                engine: None,
                settings,
                running: false,
                autostart: shell::autostart(),
                starting: None,
                next_query: Instant::now(),
                answer: None,
                clock: 28.0,
                wall: 0.0,
                filmed: false,
                period: 1.0 / 60.0,
                last_frame: Instant::now(),
                ready,
            };
            crate::desk::prepare();
            if app.engine().is_none() {
                app.start();
            }
            if !cfg!(test) {
                let engine = app.engine().map(|h| h.0 as isize);
                app.hear(Answer::get(engine, app.settings.pack_more()));
            }
            (app.scene, app.before, app.accent) = (app.settings.scene, app.settings.scene, frame::accent(app.settings.scene));
            Ok(app)
        }
    }

    // ---- talking to the wallpaper process ----

    /// The wallpaper's control window. Remembered, because a search can miss it while windows come and go.
    fn engine(&mut self) -> Option<HWND> {
        if cfg!(test) {
            return None; // tests leave the real wallpaper alone
        }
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

    /// Looks for a new version now.
    fn look(&mut self) {
        self.news.since = 0.0;
        if !cfg!(test) {
            self.news.looking = update::look();
        }
    }

    /// Something outside this window asked for a page: 0 for updates, 1 for notes, 2 for tasks.
    fn show_page(&mut self, page: usize) {
        if page == 0 {
            return self.show_tab(Tab::Updates);
        }
        self.show_tab(Tab::Widgets);
        self.pick(if page == 1 { widgets::NOTES } else { widgets::TASKS });
        self.write_now = Some(if page == 1 { write::Field::Note } else { write::Field::Task });
        self.bench.folded = false; // to have somewhere to write
    }

    /// Rolls what is under the mouse, or the page.
    fn wheel(&mut self, by: f32) {
        self.touched();
        let over = self.roll_area.filter(|(r, most)| *most > 0.0 && self.input.mouse.is_some_and(|p| contains(r, p)));
        match over {
            Some((_, most)) => self.roll_to = (self.roll_to - by * 0.5).clamp(0.0, most),
            None => self.scroll_by(by * -0.95),
        }
    }

    fn show_tab(&mut self, tab: Tab) {
        self.stop_writing();
        self.let_go();
        self.dock.close();
        if tab == Tab::Widgets {
            self.bench.find_icons();
        }
        (self.roll, self.roll_to, self.roll_area) = (Spring::default(), 0.0, None);
        (self.news.seen, self.news.open) = (0.0, false);
        self.tab = tab;
        if tab == Tab::Updates {
            self.lay_out();
        }
        self.scroll_to = 0.0;
        (self.strip_find, self.trying) = (true, None);
        self.cards = [Card::default(); CARDS];
        self.tab_age = 0.0;
        self.touched();
    }

    fn start(&mut self) {
        if cfg!(test) {
            self.running = true;
            return;
        }
        if self.engine().is_some() {
            shell::reset(); // it is there, but does not answer
        } else {
            shell::launch(Some(shell::BACKGROUND));
        }
        self.starting = Some(Instant::now());
    }

    /// Closes the wallpaper, however stuck it is, and starts it again.
    fn reset(&mut self) {
        self.answer = None; // the old one may never give it
        self.settings.paused = false;
        self.running = false;
        self.starting = Some(Instant::now());
        self.next_query = Instant::now() + Duration::from_millis(400);
        if cfg!(test) {
            return self.start();
        }
        shell::reset();
    }

    /// Asks the wallpaper how things are, on another thread: it may be busy drawing, and clicks must not wait for that.
    fn query(&mut self) {
        self.next_query = Instant::now() + Duration::from_millis(250);
        if cfg!(test) {
            return;
        }
        if let Some(answer) = &self.answer {
            match answer.try_recv() {
                Ok(answer) => {
                    self.answer = None;
                    self.hear(answer);
                }
                Err(TryRecvError::Empty) => self.next_query = Instant::now() + Duration::from_millis(15),
                Err(TryRecvError::Disconnected) => self.answer = None,
            }
            return;
        }
        let (send, receive) = channel();
        let (engine, more) = (self.engine().map(|h| h.0 as isize), self.settings.pack_more());
        std::thread::spawn(move || send.send(Answer::get(engine, more)));
        self.answer = Some(receive);
        self.next_query = Instant::now() + Duration::from_millis(15);
    }

    fn hear(&mut self, answer: Answer) {
        if self.news.looking.is_none() {
            self.news.known = answer.known; // the wallpaper looks as well
        }
        let [reply, bars, spots, _] = answer.said;
        self.running = reply != 0;
        if self.running {
            let old = self.settings;
            let mut new = Settings::unpack(reply);
            (new.bars, new.auto, new.liked, new.more, new.styles, new.tints, new.sizes) = (old.bars, old.auto, old.liked, old.more, old.styles, old.tints, old.sizes);
            (1..widgets::ALL).for_each(|kind| new.spots[kind] = old.spots[kind]);
            if bars >= 1 {
                new.unpack_bars(bars);
            }
            answer.masks.iter().enumerate().for_each(|(i, &v)| new.unpack_mask(i, v));
            if spots != 0 {
                new.unpack_spots(spots);
            }
            for (kind, &v) in answer.kinds.iter().enumerate().filter(|k| *k.1 != 0) {
                new.unpack_kind(kind, v);
            }
            self.settings = new;
            self.starting = None;
        }
        if !self.running && crate::desk::held().timer.over_now() {
            crate::desk::change(|d| { d.timer.over(crate::desk::now()); }); // otherwise the wallpaper does it, and says so
        }
        self.starting = self.starting.filter(|t| t.elapsed() < Duration::from_secs(8));
        self.autostart = answer.autostart;
    }

    /// Hands a change to the wallpaper, or saves it for later if that is switched off. The window shows it at once.
    fn change(&mut self, id: u32) {
        self.remember(id);
        self.answer = None; // it may be from before this change
        match self.engine() {
            Some(hwnd) => {
                unsafe {
                    let _ = PostMessageW(hwnd, shell::WM_CHANGE, WPARAM(id as usize), LPARAM(0));
                }
                match id {
                    shell::ID_QUIT => self.running = false,
                    _ if id & 0xFFFF == shell::ID_AUTOSTART => self.autostart = !self.autostart,
                    _ => shell::apply(id, &mut self.settings),
                }
            }
            None if cfg!(test) => match id {
                shell::ID_QUIT => self.running = false,
                _ if id & 0xFFFF == shell::ID_AUTOSTART => {}
                _ => shell::apply(id, &mut self.settings),
            },
            None => {
                self.settings = Settings::load(); // the wallpaper told us about one scene's widgets only
                shell::apply(id, &mut self.settings);
                self.settings.save();
                self.autostart = shell::autostart();
            }
        }
        self.next_query = Instant::now() + Duration::from_millis(400);
    }

    // ---- drawing helpers ----

    fn paint(&self, rgb: u32, alpha: f32) -> &ID2D1SolidColorBrush {
        unsafe { self.brush.SetColor(&color(rgb, alpha * self.veil)) };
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
        Response { hover, down: hover && self.input.press.is_some_and(inside), focus, clicked }
    }

    fn focus_ring(&self, r: D2D_RECT_F, radius: f32, response: &Response) {
        if response.focus {
            self.outline(grow(r, 3.0), radius + 3.0, 2.0, TEXT, 1.0);
        }
    }

    /// Dark or white, whichever can be read on the accent.
    fn on_accent(&self) -> u32 {
        blend(self.accent, 0x05070A, 0.86)
    }

    fn button(&mut self, r: D2D_RECT_F, label: &str, picture: &str, primary: bool) -> bool {
        let response = self.widget(r);
        let hover = self.motion.ease(key(label, 1), response.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key(label, 2), response.down as u8 as f32, 26.0);
        let first = self.motion.ease(key(label, 3), primary as u8 as f32, 12.0);
        let shown = grow(r, hover * 0.8 - press * 1.8);
        let round = CONTROL;
        self.fill(shown, round, 0xFFFFFF, (0.13 + 0.09 * hover) * (1.0 - first));
        self.outline(grow(shown, -0.5), round, 1.0, 0xFFFFFF, (0.14 + 0.14 * hover) * (1.0 - first));
        self.fill(shown, round, blend(self.accent, 0xFFFFFF, 0.25 * hover), first);
        let front = blend(TEXT, self.on_accent(), first);
        if picture.is_empty() {
            self.text(label, &self.fonts.centered, r, front);
        } else {
            self.text(picture, &self.fonts.icon, rect(r.left + 14.0, r.top, 16.0, r.bottom - r.top), front);
            self.text(label, &self.fonts.centered, D2D_RECT_F { left: r.left + 34.0, right: r.right - 14.0, ..r }, front);
        }
        self.focus_ring(r, CONTROL, &response);
        response.clicked
    }

    /// A row of mutually exclusive choices; returns the one just picked.
    fn segments(&mut self, x: f32, y: f32, width: f32, labels: &[String], current: usize) -> Option<usize> {
        let mut picked = None;
        self.fill(rect(x, y, width * labels.len() as f32 + 6.0, 34.0), CONTROL, 0xFFFFFF, 0.08);
        // The mark flows to the choice, its front edge first, and settles there; there may be none
        let any = self.motion.ease(key(&labels[0], 1), (current < labels.len()) as u8 as f32, 16.0);
        let goal = if current < labels.len() { current as f32 } else { 0.0 };
        let at = self.motion.ease(key(&labels[0], 2), goal, 17.0);
        let (first, last) = if goal > at { (15.0, 27.0) } else { (27.0, 15.0) };
        let (left, _) = self.motion.bounce(key(&labels[0], 4), goal, first, 0.72);
        let (right, _) = self.motion.bounce(key(&labels[0], 5), goal, last, 0.72);
        let long = (right - left).clamp(-0.12, 1.5);
        let flat = 28.0 * (0.17 * long).clamp(-0.03, 0.2);
        let least = x + 1.0;
        let most = x + 5.0 + width * labels.len() as f32;
        let mark = D2D_RECT_F {
            left: (x + 3.0 + width * left).max(least), right: (x + 3.0 + width * (left + 1.0 + long)).min(most),
            top: y + 3.0 + flat / 2.0, bottom: y + 31.0 - flat / 2.0,
        };
        self.fill(mark, CONTROL - 3.0, blend(0xFFFFFF, self.accent, 0.35), 0.24 * any);
        self.outline(grow(mark, -0.5), CONTROL - 3.5, 1.0, 0xFFFFFF, 0.10 * any);
        for (i, label) in labels.iter().enumerate() {
            let r = rect(x + 3.0 + width * i as f32, y + 3.0, width, 28.0);
            let response = self.widget(r);
            let on = (1.0 - (at - i as f32).abs()).clamp(0.0, 1.0) * any;
            let hover = self.motion.ease(key(&labels[0], 10 + i), response.hover as u8 as f32, 16.0);
            self.fill(r, CONTROL - 3.0, 0xFFFFFF, 0.10 * hover * (1.0 - on));
            self.text(label, &self.fonts.centered, r, blend(MUTED, TEXT, hover.max(on)));
            self.focus_ring(r, CONTROL - 3.0, &response);
            if response.clicked && i != current {
                picked = Some(i);
            }
        }
        picked
    }

    /// A switch. Its knob is soft: it gets long on the way and flat against the end.
    fn switch_mark(&mut self, id: u64, track: D2D_RECT_F, on: bool, hover: f32, press: f32) {
        let (at, speed) = self.motion.bounce(id, on as u8 as f32, 19.0, 0.42);
        let held = self.motion.ease(id ^ 0x5157, press, 24.0);
        let past = (at - 1.0).max(-at).max(0.0);
        let at = at.clamp(0.0, 1.0);
        let fast = if past > 0.0 { 0.0 } else { (speed.abs() * 1.9).min(1.0) };
        let high = track.bottom - track.top;
        let shown = D2D_RECT_F { top: track.top + high * 0.05 * fast, bottom: track.bottom - high * 0.05 * fast, ..track };
        self.fill(shown, high / 2.0, 0xFFFFFF, (0.18 + 0.08 * hover) * (1.0 - at));
        self.fill(shown, high / 2.0, self.accent, at);
        let edge = high * 0.14;
        let round = high - 2.0 * edge;
        let wide = round * (1.0 + 0.62 * fast + 0.28 * held - (past * 1.5).min(0.32));
        let tall = round * (1.0 - 0.26 * fast + (past * 0.6).min(0.14));
        let left = mix(track.left + edge, track.right - edge - wide, at);
        let knob = rect(left, (track.top + track.bottom - tall) / 2.0, wide, tall);
        self.fill(knob, tall.min(wide) / 2.0, blend(TEXT, self.on_accent(), at), 1.0);
    }

    fn toggle(&mut self, x: f32, y: f32, width: f32, label: &str, on: bool) -> bool {
        let response = self.widget(rect(x, y, width, 34.0));
        let at = self.motion.ease(key(label, 4), on as u8 as f32, 18.0);
        let hover = self.motion.ease(key(label, 2), response.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key(label, 3), response.down as u8 as f32, 24.0);
        self.switch_mark(key(label, 1), rect(x, y + 6.0, 40.0, 22.0), on, hover, press);
        self.text(label, &self.fonts.body, rect(x + 50.0, y, width - 50.0, 34.0), blend(MUTED, TEXT, hover.max(at)));
        self.focus_ring(rect(x, y + 6.0, 40.0, 22.0), 11.0, &response);
        response.clicked
    }

    /// The picture that a window shows next, to draw in.
    fn window_target(&self, swap: &IDXGISwapChain1, dpi: f32) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_IGNORE },
            dpiX: dpi,
            dpiY: dpi,
            bitmapOptions: D2D1_BITMAP_OPTIONS_TARGET | D2D1_BITMAP_OPTIONS_CANNOT_DRAW,
            ..Default::default()
        };
        unsafe { self.dc.CreateBitmapFromDxgiSurface(&swap.GetBuffer::<IDXGISurface>(0)?, Some(&props)) }
    }

    /// A clock as a picture for the window.
    fn overlay(&self, image: &clock::Image, dpi: f32) -> Result<ID2D1Bitmap1> {
        let props = D2D1_BITMAP_PROPERTIES1 {
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: dpi,
            dpiY: dpi,
            ..Default::default()
        };
        let size = D2D_SIZE_U { width: image.w as u32, height: image.h as u32 };
        unsafe { self.dc.CreateBitmap(size, Some(image.px.as_ptr().cast()), size.width * 4, &props) }
    }

    fn resize(&mut self) -> Result<()> {
        unsafe {
            self.dc.SetTarget(None);
            self.gpu.context.ClearState();
            self.swap.ResizeBuffers(0, 0, 0, DXGI_FORMAT_UNKNOWN, WAITABLE)
        }
    }

    fn key(&mut self, key: VIRTUAL_KEY) {
        self.touched();
        if self.write_key(key) {
            return;
        }
        let last = self.widgets.saturating_sub(1);
        let back = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        if ctrl && self.tab == Tab::Widgets && self.mover.is_none() && (key == VK_Z || key == VK_Y) {
            return self.step_back(key == VK_Y);
        }
        let (first, count, columns) = self.grid;
        let page = 420.0;
        match key {
            VK_PRIOR => return self.scroll_by(-page),
            VK_NEXT => return self.scroll_by(page),
            VK_HOME => return self.scroll_by(f32::MIN),
            VK_END => return self.scroll_by(f32::MAX),
            _ => {}
        }
        let step = match key {
            VK_TAB if back => -1,
            VK_TAB | VK_RIGHT | VK_DOWN => 1,
            VK_LEFT | VK_UP => -1,
            // The heart of the wallpaper that the arrows reached
            VK_F if self.tab == Tab::Scenes && !ctrl => {
                let i = self.input.focus.and_then(|f| f.checked_sub(first)).filter(|&i| i < count);
                if let Some(scene) = i.and_then(|i| self.on_shelf().get(i).copied()) {
                    self.like(scene);
                }
                return;
            }
            VK_RETURN | VK_SPACE => {
                self.input.activate = true;
                return;
            }
            _ => return,
        };
        self.reveal = true;
        let arrow = key != VK_TAB && self.mover.is_none();
        let card = self.input.focus.and_then(|f| f.checked_sub(first)).filter(|&i| i < count);
        let on = if self.tab == Tab::Widgets { self.look_of() } else { self.on_shelf().iter().position(|&s| s == self.settings.scene).unwrap_or(0) };
        self.input.focus = Some(match (self.input.focus, card) {
            // The arrows start at the wallpaper that is on, and move by rows as well
            (None, _) if arrow && count > 0 => first + on.min(count - 1),
            (_, Some(i)) if key == VK_DOWN => first + if i + columns < count { i + columns } else { i },
            (_, Some(i)) if key == VK_UP && i >= columns => first + i - columns,
            (None, _) => 0,
            (Some(i), _) if step > 0 => if i >= last { 0 } else { i + 1 },
            (Some(i), _) => if i == 0 { last } else { i - 1 },
        });
    }

    fn scroll_by(&mut self, by: f32) {
        if self.tab == Tab::Widgets {
            self.strip_to = (self.strip_to + by).clamp(0.0, self.strip_most);
            return self.touched();
        }
        if self.tab == Tab::Updates && !self.news.open {
            self.leaf(by / 100.0);
            return self.touched();
        }
        self.scroll_to = (self.scroll_to + by).clamp(0.0, self.max_scroll);
        self.touched();
    }

    /// The user did something: follow the screen's own speed for a moment.
    fn touched(&mut self) {
        self.last_input = Instant::now();
    }

    /// How long the next picture can wait, in milliseconds. 0 follows the screen.
    fn wait(&self) -> u32 {
        let since = self.last_frame.elapsed().as_millis() as u32;
        let left = |ms: u32| ms.saturating_sub(since).max(1);
        if self.mover.is_some() || self.motion.moving || self.last_input.elapsed() < Duration::from_millis(900) {
            0
        } else if unsafe { GetForegroundWindow() } == self.hwnd {
            left(if self.effort.slower > 1.0 { (33.0 * self.effort.slower).min(130.0) as u32 } else if self.tab == Tab::Widgets { 16 } else { 33 }) // widgets are small, and are looked at closely
        } else {
            left(250)
        }
    }
}

impl Fonts {
    fn new() -> Result<Self> {
        unsafe {
            let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let mut installed = None;
            write.GetSystemFontCollection(&mut installed, false)?;
            let installed = installed.unwrap();
            // The newer fonts are only in Windows 11
            let family = |new: PCWSTR, old: PCWSTR| {
                let (mut index, mut found) = (0, FALSE);
                let _ = installed.FindFamilyName(new, &mut index, &mut found);
                if found.as_bool() { new } else { old }
            };
            let words = family(w!("Segoe UI Variable Text"), w!("Segoe UI"));
            let large = family(w!("Segoe UI Variable Display"), w!("Segoe UI"));
            let icons = family(w!("Segoe Fluent Icons"), w!("Segoe MDL2 Assets"));
            let format = |face: PCWSTR, size: f32, weight: DWRITE_FONT_WEIGHT, align: DWRITE_TEXT_ALIGNMENT| -> Result<IDWriteTextFormat> {
                let f = write.CreateTextFormat(face, None, weight, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, size, w!("en-us"))?;
                f.SetTextAlignment(align)?;
                f.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
                Ok(f)
            };
            let (left, middle) = (DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_CENTER);
            let area = format(words, 13.5, DWRITE_FONT_WEIGHT_NORMAL, left)?;
            area.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            area.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
            let quote = format(large, 22.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?;
            quote.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_NEAR)?;
            let cell = format(words, 13.0, DWRITE_FONT_WEIGHT_NORMAL, left)?;
            let cell_strong = format(words, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?;
            for f in [&quote, &cell, &cell_strong] {
                f.SetWordWrapping(DWRITE_WORD_WRAPPING_WRAP)?;
            }
            Ok(Fonts {
                quote, cell, cell_strong,
                large: format(large, 27.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?,
                headline: [format(large, 36.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, middle)?, format(large, 27.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, middle)?],
                line: format(words, 15.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                digits: format(large, 40.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, middle)?,
                area,
                right_small: format(words, 12.0, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_TEXT_ALIGNMENT_TRAILING)?,
                centered_small: format(words, 12.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                mark: format(icons, 16.0, DWRITE_FONT_WEIGHT_NORMAL, left)?,
                drop: format(icons, 25.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                name: format(large, 46.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?,
                label: format(words, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?,
                body: format(words, 13.5, DWRITE_FONT_WEIGHT_NORMAL, left)?,
                small: format(words, 12.0, DWRITE_FONT_WEIGHT_NORMAL, left)?,
                strong: format(words, 14.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, left)?,
                centered: format(words, 13.0, DWRITE_FONT_WEIGHT_SEMI_BOLD, middle)?,
                dock: format(icons, 20.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                badge: format(words, 10.5, DWRITE_FONT_WEIGHT_SEMI_BOLD, middle)?,
                icon: format(icons, 13.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                small_icon: format(icons, 10.0, DWRITE_FONT_WEIGHT_NORMAL, middle)?,
                write,
            })
        }
    }
}

/// Skipped when a message arrives while a frame is being drawn.
fn with_app(f: &mut dyn FnMut(&mut App)) {
    APP.with(|a| {
        if let Ok(mut a) = a.try_borrow_mut() {
            if let Some(app) = a.as_mut() {
                f(app);
            }
        }
    })
}

/// Draws the next picture, and builds everything again if the graphics card was reset.
fn draw(hwnd: HWND) {
    if unsafe { IsIconic(hwnd) }.as_bool() {
        return;
    }
    let mut lost = false;
    with_app(&mut |a| lost = a.frame().is_err());
    if lost {
        APP.with(|a| {
            let mut a = a.borrow_mut();
            *a = None;
            *a = App::new(hwnd).ok();
        });
    }
}

/// How thick the invisible edge is by which a window can be resized.
fn border(hwnd: HWND) -> i32 {
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        GetSystemMetricsForDpi(SM_CYFRAME, dpi) + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
    }
}

const WINDOW_BUTTONS: [u32; 3] = [HTMINBUTTON, HTMAXBUTTON, HTCLOSE];

extern "system" fn gallery_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let with = |f: &mut dyn FnMut(&mut App)| with_app(f);
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96) as f32;
    let point = || ((lp.0 as i16) as f32 * 96.0 / dpi, ((lp.0 >> 16) as i16) as f32 * 96.0 / dpi);
    let on_button = WINDOW_BUTTONS.iter().position(|&b| b as usize == wp.0);
    unsafe {
        match msg {
            // The window draws its own top; Windows keeps the other edges and the shadow.
            WM_NCCALCSIZE if wp.0 != 0 => {
                let area = lp.0 as *mut NCCALCSIZE_PARAMS;
                let top = (*area).rgrc[0].top;
                let result = DefWindowProcW(hwnd, msg, wp, lp);
                (*area).rgrc[0].top = top + if IsZoomed(hwnd).as_bool() { border(hwnd) } else { 0 };
                return result;
            }
            WM_NCHITTEST => {
                let usual = DefWindowProcW(hwnd, msg, wp, lp);
                if usual.0 != HTCLIENT as isize {
                    return usual;
                }
                let mut p = POINT { x: (lp.0 as i16) as i32, y: ((lp.0 >> 16) as i16) as i32 };
                let _ = ScreenToClient(hwnd, &mut p);
                let mut client = RECT::default();
                let _ = GetClientRect(hwnd, &mut client);
                let at = (p.x as f32 * 96.0 / dpi, p.y as f32 * 96.0 / dpi);
                let from_right = client.right as f32 * 96.0 / dpi - at.0;
                if at.1 < frame::BUTTON.1 && from_right < 3.0 * frame::BUTTON.0 {
                    return LRESULT(WINDOW_BUTTONS[2 - (from_right / frame::BUTTON.0).clamp(0.0, 2.0) as usize] as isize);
                }
                if p.y < border(hwnd) && !IsZoomed(hwnd).as_bool() {
                    return LRESULT(HTTOP as isize);
                }
                let mut tool = false;
                with(&mut |a| tool = contains(&a.bench.area, at));
                return LRESULT(if at.1 < TOP && !tool { HTCAPTION } else { HTCLIENT } as isize);
            }
            WM_NCMOUSEMOVE => {
                with(&mut |a| {
                    a.input.mouse = None;
                    if a.caption != on_button {
                        a.caption = on_button;
                        a.touched();
                    }
                });
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE | TME_NONCLIENT, hwndTrack: hwnd, dwHoverTime: 0,
                });
                return DefWindowProcW(hwnd, msg, wp, lp);
            }
            WM_NCMOUSELEAVE => with(&mut |a| a.caption = None),
            WM_NCLBUTTONDOWN if on_button.is_some() => {}
            WM_NCLBUTTONUP if on_button.is_some() => {
                let command = match on_button {
                    Some(0) => SC_MINIMIZE,
                    Some(1) if IsZoomed(hwnd).as_bool() => SC_RESTORE,
                    Some(1) => SC_MAXIMIZE,
                    _ => SC_CLOSE,
                };
                let _ = PostMessageW(hwnd, WM_SYSCOMMAND, WPARAM(command as usize), LPARAM(0));
            }
            // Windows runs its own loop while the window is moved or resized
            WM_ENTERSIZEMOVE => {
                SetTimer(hwnd, 1, USER_TIMER_MINIMUM, None);
            }
            WM_EXITSIZEMOVE => {
                let _ = KillTimer(hwnd, 1);
            }
            WM_TIMER => draw(hwnd),
            WM_SETTINGCHANGE => with(&mut |a| a.motion.still = !animations()),
            WM_ACTIVATE => with(&mut |a| a.touched()),
            WM_SIZE => with(&mut |a| {
                if wp.0 as u32 != SIZE_MINIMIZED && a.resize().is_ok() {
                    a.touched();
                    let _ = a.frame();
                }
            }),
            WM_MOUSEMOVE => {
                with(&mut |a| {
                    a.input.mouse = Some(point());
                    if wp.0 & 1 == 0 {
                        a.input.press = None; // it came up over another program
                    }
                    a.caption = None;
                    a.touched();
                });
                let _ = TrackMouseEvent(&mut TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0,
                });
            }
            WM_MOUSELEAVE => with(&mut |a| {
                a.input.mouse = None;
                a.touched();
            }),
            WM_LBUTTONDOWN => with(&mut |a| {
                SetCapture(hwnd); // a selection may go on outside
                a.input.press = Some(point());
                a.input.focus = None;
                a.touched();
            }),
            WM_LBUTTONUP => with(&mut |a| {
                let _ = ReleaseCapture();
                a.input.click = a.input.press.take().map(|down| (down, point()));
                a.touched();
                let _ = a.frame(); // at once, so that a second quick click cannot replace this one
            }),
            WM_MOUSEWHEEL => with(&mut |a| {
                a.input.focus = None;
                a.wheel((wp.0 >> 16) as i16 as f32);
            }),
            // Sideways with two fingers, for the looks of a widget
            WM_MOUSEHWHEEL => with(&mut |a| {
                if a.tab == Tab::Widgets {
                    a.scroll_by((wp.0 >> 16) as i16 as f32 * 0.95);
                }
            }),
            WM_KEYDOWN if wp.0 as u16 == VK_ESCAPE.0 => {
                let mut busy = false;
                with(&mut |a| {
                    busy = a.let_go() || a.writing.is_some() || a.choosing.is_some() || a.dock.close();
                    a.stop_writing();
                    a.choosing = None;
                    a.touched();
                });
                if !busy {
                    let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
            }
            WM_CHAR => with(&mut |a| a.write_char(wp.0 as u16)),
            WM_KILLFOCUS | WM_ENDSESSION => with(&mut |a| a.keep_writing()),
            WM_KEYDOWN => with(&mut |a| a.key(VIRTUAL_KEY(wp.0 as u16))),
            WM_SETCURSOR if lp.0 as u32 & 0xFFFF == HTCLIENT => {
                let (mut hand, mut beam, mut grip) = (false, false, None);
                with(&mut |a| (hand, beam, grip) = (a.pointer, a.beam, a.bench.cursor));
                SetCursor(LoadCursorW(None, if let Some(grip) = grip { grip } else if beam { IDC_IBEAM } else if hand { IDC_HAND } else { IDC_ARROW }).unwrap_or_default());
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
            shell::WM_UPDATES => with(&mut |a| a.show_page(wp.0)),
            WM_ERASEBKGND => return LRESULT(1),
            WM_DESTROY => {
                with(&mut |a| a.stop_writing());
                PostQuitMessage(0)
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}

pub fn run() -> Result<()> {
    let page = [shell::UPDATES, shell::WRITE_NOTES, shell::WRITE_TASKS].iter().position(|page| std::env::args().any(|a| a == *page));
    unsafe {
        if let Ok(open) = FindWindowW(shell::GALLERY_CLASS, None) {
            if IsIconic(open).as_bool() {
                let _ = ShowWindow(open, SW_RESTORE);
            }
            let _ = SetForegroundWindow(open);
            if let Some(page) = page {
                let _ = PostMessageW(open, shell::WM_UPDATES, WPARAM(page), LPARAM(0));
            }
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
        // Applies the window's own top
        SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE)?;

        let mut app = App::new(hwnd)?;
        if let Some(page) = page {
            app.show_page(page);
        }
        APP.with(|a| *a.borrow_mut() = Some(app));
        draw(hwnd); // so that it never opens empty
        let _ = ShowWindow(hwnd, SW_SHOWDEFAULT);

        loop {
            let (mut wait, mut vsync) = (250, HANDLE::default());
            with_app(&mut |a| (wait, vsync) = (a.wait(), a.vsync));
            if IsIconic(hwnd).as_bool() {
                wait = 250;
            }
            if wait == 0 {
                WaitForSingleObject(vsync, 50);
            } else {
                MsgWaitForMultipleObjectsEx(None, wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            }
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    APP.with(|a| a.borrow_mut().take());
                    return Ok(());
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            // A message may have come first: then only if the next picture is due as well
            let mut due = false;
            with_app(&mut |a| due = a.wait() <= 1);
            if due {
                draw(hwnd);
            }
        }
    }
}
