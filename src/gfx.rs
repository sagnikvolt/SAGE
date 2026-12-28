//! Direct3D 11 rendering: one shared device, one small swap chain per monitor.
use crate::widgets::{self, show::{Lens, Show}};
use crate::{clock, shell, usage, Settings, SCENES};
use std::cell::{OnceCell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use windows::core::{w, Interface, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL};
use windows::Win32::UI::WindowsAndMessaging::*;

#[repr(C)]
struct Frame {
    res: [f32; 2],
    time: f32,
    pad: f32,
}

struct Surface {
    hwnd: HWND,
    monitor: RECT,
    size: (u32, u32),
    swap: IDXGISwapChain1,
    target: Option<ID3D11RenderTargetView>,
    visible: bool,
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// The name of the graphics card that is used, for the log.
pub static CARD: Mutex<String> = Mutex::new(String::new());

/// Whether something in the window moves right now. `prepare_scenes` then waits a little, as it would make that jerky.
pub static MOVING: AtomicBool = AtomicBool::new(false);

/// Which scenes `prepare_scenes` has finished.
pub type Ready = Arc<[AtomicBool; SCENES.len()]>;

/// Draws every scene once on other threads. The graphics driver compiles a scene when it is first drawn, which takes
/// up to two seconds the first time on a computer, and keeps the result for every later device. Goes by `order`.
pub fn prepare_scenes(order: Vec<usize>) -> Ready {
    let ready: Ready = Arc::new([const { AtomicBool::new(false) }; SCENES.len()]);
    let (next, order) = (Arc::new(AtomicUsize::new(0)), Arc::new(order));
    // Each has a graphics device of its own, which takes memory
    let most = if usage::total_memory() < 6 << 30 { 1 } else { 4 };
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, most);
    for _ in 0..threads {
        let (ready, next, order) = (ready.clone(), next.clone(), order.clone());
        std::thread::spawn(move || {
            // On a small processor the window and everything else go first
            let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) };
            let device = || -> Result<_> {
                let mut gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
                gpu.hand_over = true;
                let desc = D3D11_TEXTURE2D_DESC {
                    Width: 400,
                    Height: 225,
                    MipLevels: 1,
                    ArraySize: 1,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
                    ..Default::default()
                };
                let (mut texture, mut target) = (None, None);
                unsafe {
                    gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
                    gpu.device.CreateRenderTargetView(&texture.unwrap(), None, Some(&mut target))?;
                }
                let strips = gpu.interface()?.strips;
                let desc = DXGI_SWAP_CHAIN_DESC1 {
                    Width: 8,
                    Height: 8,
                    Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                    BufferCount: 2,
                    SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                    AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                    ..Default::default()
                };
                // Belongs to no window
                let shown = unsafe { gpu.factory.CreateSwapChainForComposition(&gpu.device, &desc, None)? };
                Ok((gpu, target.unwrap(), strips, shown))
            };
            let device = device().ok();
            loop {
                let Some(&scene) = order.get(next.fetch_add(1, Relaxed)) else { break };
                let done = &ready[scene];
                for _ in 0..60 {
                    if !MOVING.load(Relaxed) {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(25));
                }
                if let Some((gpu, target, strips, shown)) = &device {
                    // The driver compiles a scene again after showing it about ten times, so it is shown here, where
                    // nobody sees or waits for it. One row of pixels is enough for that.
                    let row = RECT { left: 0, top: 0, right: 64, bottom: 1 };
                    for i in 0..14 {
                        for size in [(400, 225), (1280, 720)] {
                            let _ = gpu.draw_rows(target, size, scene, 28.0 + i as f32 / 30.0, Some((strips, row)));
                        }
                        let _ = unsafe { shown.Present(0, DXGI_PRESENT(0)) };
                    }
                }
                done.store(true, Relaxed); // also after a failure: the window then draws the scene without this help
            }
        });
    }
    ready
}

pub struct WindowLook {
    shaders: [ID3D11PixelShader; 5],
    constants: ID3D11Buffer,
    pub strips: ID3D11RasterizerState,
}

/// Which shader of `interface.hlsl`.
#[derive(Clone, Copy)]
pub enum Look {
    Panel,
    Soften,
    Mist,
    Ambient,
    Emblem,
}

/// See `interface.hlsl`.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Panel {
    pub bounds: [f32; 4],
    pub uv: [f32; 4],
    pub tilt: [f32; 2],
    pub radius: f32,
    pub alpha: f32,
    pub light: [f32; 2],
    pub shine: f32,
    pub shadow: f32,
    pub fade: [f32; 4],
    pub ring: [f32; 4],
    pub shade: f32,
    pub unit: f32,
    pub melt: f32,
    pub edge: f32,
    /// Turned by this angle; without its colours; darker towards the foot, for words.
    pub spin: f32,
    pub grey: f32,
    pub dusk: f32,
    pub spare: f32,
}

/// See `widgets.hlsl`.
#[repr(C)]
pub struct Sprite {
    pub turn: [f32; 4],
    pub middle: [f32; 2],
    pub size: [f32; 2],
    pub part: [f32; 4],
    pub alpha: f32,
    pub shine: f32,
    pub wave: f32,
    pub wave_length: f32,
    pub phase: f32,
    /// Over how many pixels a cut edge fades.
    pub soft: f32,
    /// Water in a glass: where its surface is, and how far it leans.
    pub pour: [f32; 2],
}

/// A device on the low-power GPU, able to draw any scene. Used by the wallpaper and the gallery.
pub struct Gpu {
    pub factory: IDXGIFactory2,
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    vertex: ID3D11VertexShader,
    scenes: [OnceCell<Option<ID3D11PixelShader>>; SCENES.len()], // loaded when first drawn
    // Both also hold whether that was the painting itself, or the small copy of one that is not downloaded yet
    artwork: RefCell<Vec<(usize, bool, ID3D11ShaderResourceView)>>, // the last few that were drawn large
    small: [RefCell<Option<(bool, ID3D11ShaderResourceView)>>; crate::ART.len()], // for small pictures
    name: Option<ID3D11ShaderResourceView>,
    signature: Option<ID3D11ShaderResourceView>,
    apart: Option<ID3D11ShaderResourceView>,
    s_shape: bool, // the name begins with S, a shape that some scenes can take
    sprite: ID3D11PixelShader,
    sprite_constants: ID3D11Buffer,
    over: ID3D11BlendState, // premultiplied alpha
    constants: ID3D11Buffer,
    hand_over: bool, // leave decoded paintings in `DECODED`
}

// Store sprite IDs in the unused alpha channel. Each span starts at the given
// scanline and ends at the next step in the trouser, ankle or sandal outline.
fn mark_sunset_parts(pixels: &mut [[u8; 4]], stride: usize) {
    let spans: [(usize, usize, usize); 24] = [
        (665,1278,1353), (681,1275,1351), (687,1272,1346), (705,1264,1346),
        (713,1264,1336), (729,1263,1336), (745,1271,1336), (753,1271,1312),
        (762,1269,1312), (777,1269,1310), (781,1260,1315), (804,1262,1315),
        (810,1262,1309), (815,1254,1309), (827,1253,1309), (834,1253,1315),
        (835,1245,1315), (846,1239,1315), (854,1231,1315), (862,1224,1307),
        (870,1217,1294), (880,1217,1285), (889,1223,1271), (898,0,0),
    ];
    // Clear the antialiased fringe in the stationary background only.
    // ID 0 marks the narrow border outside a sprite, never the moving part.
    for pair in spans.windows(2) {
        let (top, left, right) = pair[0];
        for y in top..pair[1].0 {
            let radius = if y < 690 { 1 } else { 3 };
            for row in y.saturating_sub(radius)..=y + radius {
                for px in &mut pixels[row * stride + left - radius..row * stride + right + radius] {
                    px[3] = 0;
                }
            }
        }
    }
    for pair in spans.windows(2) {
        let (top, left, right) = pair[0];
        for y in top..pair[1].0 {
            for px in &mut pixels[y * stride + left..y * stride + right] {
                px[3] = 64;
            }
        }
    }
    for y in 282..375 {
        for x in 1448..1597 {
            if pixels[y * stride + x][0] < 170 {
                for row in y-2..=y+2 {
                    for px in &mut pixels[row * stride + x-2..row * stride + x+3] {
                        px[3] = 0;
                    }
                }
            }
        }
    }
    for y in 282..375 {
        for x in 1448..1597 {
            let px = &mut pixels[y * stride + x];
            if px[0] < 170 {
                px[3] = if y < 331 { 128 } else { 192 };
            }
        }
    }
}

// Trace the two separate silhouettes in forest.png. The lid, lower body
// and sword have independent joints in journey.hlsl. RGB stays untouched.
fn mark_travellers(pixels: &mut [[u8; 4]], stride: usize) {
    let body = [
        (492,409),(660,407),(681,410),(662,399),(671,386),(657,380),
        (675,366),(665,357),(678,350),(661,346),(684,331),(671,321),
        (688,316),(676,290),(705,294),(705,270),(744,276),(744,261),
        (762,271),(789,274),(805,301),(814,324),(806,339),(808,367),
        (815,373),(804,389),(803,410),(778,412),(780,438),(792,467),
        (810,472),(812,499),(795,507),(800,582),(774,584),(774,618),
        (712,614),(679,681),(652,697),(625,681),(590,674),(558,699),
        (508,693),(516,660),(495,654),(492,557),(488,544),(492,464),
        (496,454),(489,436)
    ];
    let sister = [
        (510,409),(533,362),(551,331),(570,311),(605,302),(625,311),
        (638,310),(636,323),(654,325),(651,343),(641,346),(654,394),
        (660,399),(657,416),(630,416),(628,407),(586,407),(583,416),(553,416),(552,409)
    ];
    for (outline, id) in [(&body[..], 64), (&sister[..], 128)] {
        for y in 260..700 {
            let mut crossings = Vec::new();
            for (&(x0, y0), &(x1, y1)) in outline.iter().zip(outline.iter().cycle().skip(1)) {
                if (y0 > y) != (y1 > y) {
                    crossings.push(x0 + (x1 - x0) * (y - y0) / (y1 - y0));
                }
            }
            crossings.sort_unstable();
            for span in crossings.chunks_exact(2) {
                for x in span[0]..span[1] {
                    pixels[y as usize * stride + x as usize][3] = id;
                }
            }
        }
    }
}

type Art = (u32, u32, Vec<[u8; 4]>);

/// Paintings that `prepare_scenes` decoded, for the window to pick up: it would stand still for as long as that takes.
static DECODED: [Mutex<Option<(bool, u32, u32, Vec<u8>)>>; crate::ART.len()] = [const { Mutex::new(None) }; crate::ART.len()];

/// Up to this width a wallpaper is drawn from a smaller, packed copy of its painting. With a hundred wallpapers the large
/// ones would take half a gigabyte.
const SMALL: u32 = 500;
/// How many large paintings are kept: the one that is on, the one before it while they change, and one more.
const KEPT: usize = 3;

/// The painting at half its size, with half a byte for each point (BC1).
fn pack(art: &Art) -> (u32, u32, Vec<u8>) {
    let (w, h) = (art.0 / 8 * 4, art.1 / 8 * 4);
    let at = |x: u32, y: u32| art.2[(y * art.0 + x) as usize];
    let half = |x: u32, y: u32| -> [i32; 3] {
        let four = [at(x * 2, y * 2), at(x * 2 + 1, y * 2), at(x * 2, y * 2 + 1), at(x * 2 + 1, y * 2 + 1)];
        std::array::from_fn(|c| (four.iter().map(|p| p[c] as i32).sum::<i32>() + 2) / 4)
    };
    let pack565 = |c: [i32; 3]| ((c[0] * 31 + 127) / 255) << 11 | ((c[1] * 63 + 127) / 255) << 5 | (c[2] * 31 + 127) / 255;
    let back = |v: i32| [(v >> 11) * 255 / 31, (v >> 5 & 63) * 255 / 63, (v & 31) * 255 / 31];
    let mut out = Vec::with_capacity((w * h / 2) as usize);
    for by in 0..h / 4 {
        for bx in 0..w / 4 {
            let points: [[i32; 3]; 16] = std::array::from_fn(|i| half(bx * 4 + i as u32 % 4, by * 4 + i as u32 / 4));
            // The two points that are furthest apart are the ends of the scale
            let far = |from: [i32; 3]| *points.iter().max_by_key(|p| (0..3).map(|c| (p[c] - from[c]).pow(2)).sum::<i32>()).unwrap();
            let one = far(points[0]);
            let (a, b) = (pack565(one), pack565(far(one)));
            let (a, b) = (a.max(b), a.min(b));
            let (ca, cb) = (back(a), back(b));
            let scale: [[i32; 3]; 4] = [ca, cb, std::array::from_fn(|c| (2 * ca[c] + cb[c]) / 3), std::array::from_fn(|c| (ca[c] + 2 * cb[c]) / 3)];
            let mut picks = 0u32;
            for (i, p) in points.iter().enumerate().filter(|_| a != b) {
                let best = (0..4).min_by_key(|&k| (0..3).map(|c| (p[c] - scale[k][c]).pow(2)).sum::<i32>()).unwrap();
                picks |= (best as u32) << (2 * i);
            }
            out.extend((a as u16).to_le_bytes());
            out.extend((b as u16).to_le_bytes());
            out.extend(picks.to_le_bytes());
        }
    }
    (w, h, out)
}

/// A small copy, twice as large: `pack` then leaves all of it.
fn doubled(art: Art) -> Art {
    if art.0 > 1000 {
        return art;
    }
    let (w, h) = (art.0 * 2, art.1 * 2);
    (w, h, (0..w * h).map(|i| art.2[(i / w / 2 * art.0 + i % w / 2) as usize]).collect())
}

fn decode(index: usize) -> Result<Art> {
    let downloaded = crate::paintings::read(crate::ART_SCENES[index]);
    decode_file(index, downloaded.as_deref().unwrap_or(crate::ART[index]))
}

fn decode_file(index: usize, file: &[u8]) -> Result<Art> {
    // Embedded RGB8 files are decoded once on first use. Only the GPU copy persists.
    let invalid = |_| windows::core::Error::from(E_INVALIDARG);
    if file.starts_with(&[0xFF, 0xD8]) {
        let mut reader = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(file));
        let rgb = reader.decode().map_err(|_| E_INVALIDARG)?;
        let (width, height) = reader.dimensions().ok_or(E_INVALIDARG)?;
        if rgb.len() != width * height * 3 { return Err(E_INVALIDARG.into()); }
        return Ok((width as u32, height as u32, rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect()));
    }
    let mut reader = png::Decoder::new(std::io::Cursor::new(file))
        .read_info().map_err(invalid)?;
    let mut rgb = vec![0; reader.output_buffer_size().ok_or(E_INVALIDARG)?];
    let info = reader.next_frame(&mut rgb).map_err(invalid)?;
    if info.color_type != png::ColorType::Rgb || info.bit_depth != png::BitDepth::Eight {
        return Err(E_INVALIDARG.into());
    }
    let mut rgba: Vec<_> = rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect();
    if cfg!(extras) && index == 0 {
        // Mark the blue sky and the three original clouds for separate scrolling.
        for (i, px) in rgba.iter_mut().enumerate() {
            let (x, y) = (i % info.width as usize, i / info.width as usize);
            let sky = px[0] < 105 && px[1] > 94 && px[2] > 195 && px[2].saturating_sub(px[1]) > 43;
            let cloud = y < 218 && !(630..1170).contains(&x);
            if sky || cloud { px[3] = 0; }
        }
    }
    if cfg!(extras) && index == 1 {
        mark_sunset_parts(&mut rgba, info.width as usize);
    }
    if cfg!(extras) && index == 2 {
        mark_travellers(&mut rgba, info.width as usize);
    }
    Ok((info.width, info.height, rgba))
}

impl Gpu {
    pub fn new(extra: D3D11_CREATE_DEVICE_FLAG) -> Result<Self> {
        unsafe {
            let factory: IDXGIFactory2 = CreateDXGIFactory1()?;
            // Sorts the cards by power; Windows before 1803 cannot
            let sorted = factory.cast::<IDXGIFactory6>().ok();
            let levels = [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_1, D3D_FEATURE_LEVEL_10_0];
            let old = cfg!(test) && std::env::var_os("SAGE_OLD_GPU").is_some(); // as a card from 2007
            let start = |adapter: Option<&IDXGIAdapter>, flags: D3D11_CREATE_DEVICE_FLAG| -> Result<_> {
                let (mut device, mut context) = (None, None);
                D3D11CreateDevice(
                    adapter,
                    if adapter.is_some() { D3D_DRIVER_TYPE_UNKNOWN } else { D3D_DRIVER_TYPE_WARP },
                    None,
                    flags | extra,
                    Some(&levels[if old { 2 } else { 0 }..]),
                    D3D11_SDK_VERSION,
                    Some(&mut device),
                    None,
                    Some(&mut context),
                )?;
                Ok((device.unwrap(), context.unwrap()))
            };
            let usual = D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS;
            // The integrated GPU first: it drives the panel, and the discrete one can stay asleep. An old one may be too
            // simple or its driver broken, so then the others get their turn, and last the processor draws.
            let mut made = None;
            let hardware = !cfg!(test) || std::env::var_os("SAGE_NO_GPU").is_none();
            for i in (0..8).take_while(|_| hardware) {
                let adapter = match &sorted {
                    Some(f) => f.EnumAdapterByGpuPreference::<IDXGIAdapter>(i, DXGI_GPU_PREFERENCE_MINIMUM_POWER),
                    None => factory.EnumAdapters(i),
                };
                let Ok(adapter) = adapter else { break };
                // Some older drivers refuse the second flag
                made = start(Some(&adapter), usual).or_else(|_| start(Some(&adapter), D3D11_CREATE_DEVICE_SINGLETHREADED)).ok();
                if made.is_some() {
                    if let Ok(d) = adapter.GetDesc() {
                        let name = String::from_utf16_lossy(&d.Description);
                        *CARD.lock().unwrap() = name.trim_end_matches('\0').to_string();
                    }
                    break;
                }
            }
            let (device, context) = match made {
                Some(made) => made,
                None => {
                    *CARD.lock().unwrap() = "none that can be used, the processor draws".to_string();
                    start(None, D3D11_CREATE_DEVICE_SINGLETHREADED)?
                }
            };
            device.cast::<IDXGIDevice1>()?.SetMaximumFrameLatency(1)?;

            let mut vertex = None;
            device.CreateVertexShader(include_bytes!(concat!(env!("OUT_DIR"), "/vs_main.cso")), None, Some(&mut vertex))?;
            let mut sprite = None;
            device.CreatePixelShader(include_bytes!(concat!(env!("OUT_DIR"), "/sprite.cso")), None, Some(&mut sprite))?;
            let mut blend = D3D11_BLEND_DESC::default();
            blend.RenderTarget[0] = D3D11_RENDER_TARGET_BLEND_DESC {
                BlendEnable: true.into(),
                SrcBlend: D3D11_BLEND_ONE,
                DestBlend: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOp: D3D11_BLEND_OP_ADD,
                SrcBlendAlpha: D3D11_BLEND_ONE,
                DestBlendAlpha: D3D11_BLEND_INV_SRC_ALPHA,
                BlendOpAlpha: D3D11_BLEND_OP_ADD,
                RenderTargetWriteMask: D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8,
            };
            let mut over = None;
            device.CreateBlendState(&blend, Some(&mut over))?;
            let buffer = |bytes: usize| {
                let desc = D3D11_BUFFER_DESC {
                    ByteWidth: bytes as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                };
                let mut made = None;
                device.CreateBuffer(&desc, None, Some(&mut made)).map(|_| made.unwrap())
            };
            let constants = buffer(size_of::<Frame>())?;
            let sprite_constants = buffer(size_of::<Sprite>())?;
            let text: String = crate::Settings::name().chars().take(20).collect();
            let name = Self::text_view(&device, crate::name::picture(&text));
            let signature = Self::text_view(&device, crate::name::signature(&text));
            let apart = Self::text_view(&device, crate::name::letters_apart(&text));
            let s_shape = text.starts_with(['S', 's']);
            Ok(Gpu { name, signature, apart, s_shape, factory, device, context, vertex: vertex.unwrap(), scenes: std::array::from_fn(|_| OnceCell::new()), artwork: Default::default(), small: std::array::from_fn(|_| RefCell::new(None)), sprite: sprite.unwrap(), sprite_constants, over: over.unwrap(), constants, hand_over: false })
        }
    }

    /// Letters for the scenes, or nothing if no name is set. Scenes then leave them out.
    fn text_view(device: &ID3D11Device, picture: Option<(usize, Vec<u8>)>) -> Option<ID3D11ShaderResourceView> {
        let (width, px) = picture?;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width as u32, Height: crate::name::HEIGHT as u32, MipLevels: 1, ArraySize: 1,
            Format: DXGI_FORMAT_R8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: px.as_ptr().cast(), SysMemPitch: width as u32, SysMemSlicePitch: 0 };
        let (mut texture, mut view) = (None, None);
        unsafe {
            device.CreateTexture2D(&desc, Some(&data), Some(&mut texture)).ok()?;
            device.CreateShaderResourceView(&texture?, None, Some(&mut view)).ok()?;
        }
        view
    }

    fn artwork_view(&self, index: usize, small: bool) -> Result<ID3D11ShaderResourceView> {
        let there = || crate::paintings::here(crate::ART_SCENES[index]);
        let real = there();
        let small = small || index < crate::PRIVATE_ART; // these are read point by point and have one size
        if small {
            if let Some((_, view)) = self.small[index].borrow().as_ref().filter(|s| s.0 == real) {
                return Ok(view.clone());
            }
        } else if let Some((_, _, view)) = self.artwork.borrow().iter().find(|a| (a.0, a.1) == (index, real)) {
            return Ok(view.clone());
        }
        let view = if small && index >= crate::PRIVATE_ART {
            let ready = DECODED[index].lock().ok().and_then(|mut d| d.take()).filter(|d| d.0 == real);
            let (w, h, blocks) = match ready {
                Some((_, w, h, blocks)) => (w, h, blocks),
                None => pack(&doubled(decode(index)?)),
            };
            let view = self.painting((w, h), DXGI_FORMAT_BC1_UNORM, &blocks, w * 2)?;
            if self.hand_over {
                if let Ok(mut place) = DECODED[index].lock() {
                    *place = Some((there(), w, h, blocks));
                }
            }
            view
        } else {
            let (w, h, rgba) = decode(index)?;
            self.painting((w, h), DXGI_FORMAT_R8G8B8A8_UNORM, rgba.as_flattened(), w * 4)?
        };
        if small {
            *self.small[index].borrow_mut() = Some((there(), view.clone())); // a damaged file is found out only now
        } else {
            let mut kept = self.artwork.borrow_mut();
            kept.retain(|a| a.0 != index);
            kept.truncate(KEPT - 1);
            kept.insert(0, (index, there(), view.clone()));
        }
        Ok(view)
    }

    fn painting(&self, size: (u32, u32), format: DXGI_FORMAT, bytes: &[u8], row: u32) -> Result<ID3D11ShaderResourceView> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1,
            Format: format,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: bytes.as_ptr().cast(), SysMemPitch: row, SysMemSlicePitch: 0 };
        let (mut texture, mut view) = (None, None);
        unsafe {
            self.device.CreateTexture2D(&desc, Some(&data), Some(&mut texture))?;
            self.device.CreateShaderResourceView(&texture.unwrap(), None, Some(&mut view))?;
        }
        Ok(view.unwrap())
    }

    pub fn draw_scene(&self, target: &ID3D11RenderTargetView, size: (u32, u32), scene: usize, time: f32) -> Result<()> {
        self.draw_rows(target, size, scene, time, None)
    }

    /// Draws a scene, or only the rows inside `strip`: large scenes can then be spread over several frames.
    pub fn draw_rows(
        &self, target: &ID3D11RenderTargetView, size: (u32, u32), scene: usize, time: f32,
        strip: Option<(&ID3D11RasterizerState, RECT)>,
    ) -> Result<()> {
        let shader = self.scenes[scene].get_or_init(|| {
            let mut shader = None;
            // Only fails if the GPU was lost, and then the next Present reports it.
            let _ = unsafe { self.device.CreatePixelShader(SCENES[scene].1, None, Some(&mut shader)) };
            shader
        });
        let (w, h) = (size.0 as f32, size.1 as f32);
        let index = crate::ART_SCENES.iter().position(|&id| id == scene);
        let art = index.map(|i| self.artwork_view(i, size.0 <= SMALL || self.hand_over)).transpose()?;
        let frame = Frame { res: [w, h], time, pad: index.unwrap_or(self.s_shape as usize) as f32 };
        let c = &self.context;
        unsafe {
            c.UpdateSubresource(&self.constants, 0, None, (&frame as *const Frame).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: w, Height: h, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vertex, None);
            c.PSSetShaderResources(1, Some(&[art, self.name.clone(), self.signature.clone(), self.apart.clone()]));
            c.PSSetShader(shader.as_ref(), None);
            c.PSSetConstantBuffers(0, Some(&[Some(self.constants.clone())]));
            c.OMSetBlendState(None, None, u32::MAX);
            if let Some((state, rows)) = &strip {
                c.RSSetState(*state);
                c.RSSetScissorRects(Some(&[*rows]));
            }
            c.Draw(3, 0);
            if strip.is_some() {
                c.RSSetState(None);
            }
        }
        Ok(())
    }

    /// What the app's window needs on top. The wallpaper process never loads it.
    pub fn interface(&self) -> Result<WindowLook> {
        unsafe {
            let shader = |code: &[u8]| {
                let mut shader = None;
                self.device.CreatePixelShader(code, None, Some(&mut shader)).map(|_| shader.unwrap())
            };
            let mut constants = None;
            self.device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of::<Panel>() as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut constants),
            )?;
            let mut strips = None;
            self.device.CreateRasterizerState(
                &D3D11_RASTERIZER_DESC {
                    FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE,
                    ScissorEnable: true.into(), DepthClipEnable: true.into(), ..Default::default()
                },
                Some(&mut strips),
            )?;
            Ok(WindowLook {
                shaders: [
                    shader(include_bytes!(concat!(env!("OUT_DIR"), "/panel.cso")))?,
                    shader(include_bytes!(concat!(env!("OUT_DIR"), "/soften.cso")))?,
                    shader(include_bytes!(concat!(env!("OUT_DIR"), "/mist.cso")))?,
                    shader(include_bytes!(concat!(env!("OUT_DIR"), "/ambient.cso")))?,
                    shader(include_bytes!(concat!(env!("OUT_DIR"), "/emblem.cso")))?,
                ],
                constants: constants.unwrap(),
                strips: strips.unwrap(),
            })
        }
    }

    /// Draws one picture of the app's window. `margin` is how far its shadow and glow reach outside it.
    pub fn draw_panel(
        &self, with: &WindowLook, look: Look, target: &ID3D11RenderTargetView, image: &ID3D11ShaderResourceView,
        panel: &Panel, margin: f32,
    ) {
        let c = &self.context;
        let [x, y, w, h] = panel.bounds;
        unsafe {
            c.UpdateSubresource(&with.constants, 0, None, (panel as *const Panel).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: (x - margin).floor(), TopLeftY: (y - margin).floor(),
                Width: (w + 2.0 * margin).ceil() + 1.0, Height: (h + 2.0 * margin).ceil() + 1.0,
                MinDepth: 0.0, MaxDepth: 1.0,
            }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vertex, None);
            c.PSSetShader(&with.shaders[look as usize], None);
            c.PSSetShaderResources(0, Some(&[Some(image.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(with.constants.clone())]));
            c.OMSetBlendState(&self.over, None, u32::MAX);
            c.Draw(3, 0);
        }
    }

    /// From here on only the columns of pixels from one to the other are drawn, or everything again.
    pub fn only_between(&self, with: &WindowLook, sides: Option<(f32, f32)>) {
        unsafe {
            match sides {
                Some((left, right)) => {
                    self.context.RSSetScissorRects(Some(&[RECT { left: left as i32, top: 0, right: right as i32, bottom: 1 << 14 }]));
                    self.context.RSSetState(&with.strips);
                }
                None => self.context.RSSetState(None),
            }
        }
    }

    /// Hands a layer of a widget to the graphics card.
    pub fn layer(&self, image: &clock::Image) -> Result<ID3D11ShaderResourceView> {
        let size = (image.w as u32, image.h as u32);
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0,
            Height: size.1,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA { pSysMem: image.px.as_ptr().cast(), SysMemPitch: size.0 * 4, SysMemSlicePitch: 0 };
        let (mut texture, mut view) = (None, None);
        unsafe {
            self.device.CreateTexture2D(&desc, Some(&data), Some(&mut texture))?;
            self.device.CreateShaderResourceView(&texture.unwrap(), None, Some(&mut view))?;
        }
        Ok(view.unwrap())
    }

    /// Draws such a layer over what is on the target, inside this area (left, top, right, bottom).
    pub fn draw_layer(&self, view: &ID3D11ShaderResourceView, area: [f32; 4], sprite: &Sprite) {
        if sprite.alpha < 0.004 {
            return;
        }
        let (x, y) = (area[0].floor(), area[1].floor());
        let c = &self.context;
        unsafe {
            c.UpdateSubresource(&self.sprite_constants, 0, None, (sprite as *const Sprite).cast(), 0, 0);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: x,
                TopLeftY: y,
                Width: area[2].ceil() - x + 1.0,
                Height: area[3].ceil() - y + 1.0,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&self.vertex, None);
            c.PSSetShader(&self.sprite, None);
            c.PSSetShaderResources(0, Some(&[Some(view.clone())]));
            c.PSSetConstantBuffers(0, Some(&[Some(self.sprite_constants.clone())]));
            c.OMSetBlendState(&self.over, None, u32::MAX);
            c.Draw(3, 0);
        }
    }

    /// Something to draw in, and the same as a picture.
    pub fn canvas(&self, size: (u32, u32)) -> Result<(ID3D11RenderTargetView, ID3D11ShaderResourceView)> {
        let desc = D3D11_TEXTURE2D_DESC {
            Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BindFlags: (D3D11_BIND_RENDER_TARGET | D3D11_BIND_SHADER_RESOURCE).0 as u32,
            ..Default::default()
        };
        let (mut texture, mut target, mut view) = (None, None, None);
        unsafe {
            self.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.unwrap();
            self.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
            self.device.CreateShaderResourceView(&texture, None, Some(&mut view))?;
        }
        Ok((target.unwrap(), view.unwrap()))
    }

    /// A picture that covers the target.
    fn draw_cover(&self, view: &ID3D11ShaderResourceView, size: (u32, u32), alpha: f32) {
        let (w, h) = (size.0 as f32, size.1 as f32);
        self.draw_layer(view, [0.0, 0.0, w, h], &Sprite {
            turn: [1.0, 0.0, 0.0, 1.0], middle: [w / 2.0, h / 2.0], size: [w, h], part: [0.0, 0.0, 1.0, 1.0],
            alpha, shine: -9.0, wave: 0.0, wave_length: 1.0, phase: 0.0, soft: 1.0, pour: [-1e6, 0.0],
        });
    }
}

pub struct Renderer {
    gpu: Gpu,
    surfaces: Vec<Surface>,
    /// The monitor with the widgets.
    main: usize,
    show: Show,
    timer: usage::GpuTimer,
    meter: usage::Meter,
    covered: bool,
    /// The scene that is measured, if its use of the PC is shown.
    measured: Option<usize>,
    /// The sharpness that was chosen, and what this PC can do of it.
    quality: u32,
    pace: Pace,
    /// Since when it has been too much.
    strained: Option<std::time::Instant>,
    /// The scene that was drawn last, and pictures of the one before it while that fades away.
    scene: Option<usize>,
    before: Vec<Option<ID3D11ShaderResourceView>>,
    faded: f32,
    /// How far the first wallpaper has appeared over the one of Windows, from 0 to 1.
    here: f32,
}

/// How sharp and how smooth the wallpaper is drawn: as chosen, or less where the graphics card cannot keep up.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pace {
    pub quality: u32,
    pub fps: u32,
}

/// The largest part of the graphics card's time that a wallpaper may take before it is drawn more simply, and the part
/// it should take then. A card that is not busy runs slowly to save power, so a smaller part says little, and it gets
/// `PATIENCE` seconds to speed up.
const TOO_BUSY: f32 = 0.7;
const PATIENCE: f32 = 2.5;
const FINE: f32 = 0.45;

impl Pace {
    /// What to change to, if one picture takes `seconds` at `self`. Never more than what was `chosen`.
    fn better(self, chosen: Pace, seconds: f32) -> Pace {
        if seconds * self.fps as f32 <= TOO_BUSY {
            return self;
        }
        let area = |quality: u32| (quality * quality) as f32;
        let mut last = self;
        // Fewer pictures are noticed less than blurred ones, down to a point
        for (quality, fps) in [(100, 24), (75, 24), (75, 20), (50, 24), (50, 20), (50, 15), (35, 15), (25, 12)] {
            let next = Pace { quality: quality.min(chosen.quality).min(self.quality), fps: fps.min(chosen.fps).min(self.fps) };
            last = next;
            if seconds * area(next.quality) / area(self.quality) * next.fps as f32 <= FINE {
                break;
            }
        }
        last
    }
}

/// How long one wallpaper takes to become another, in seconds.
const FADE: f32 = 0.8;

impl Renderer {
    /// `first`: nothing was on the desktop yet, so the wallpaper fades in.
    pub fn new(quality: u32, first: bool) -> Result<Self> {
        let here = if first && shell::animations() { 0.0 } else { 1.0 };
        let desktop = shell::find_desktop()?;
        let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
        let surfaces = shell::monitors()
            .into_iter()
            .map(|m| Surface::new(&gpu.factory, &gpu.device, &desktop, m, quality, here))
            .collect::<Result<Vec<_>>>()?;
        // The main monitor is the one at the origin.
        let main = surfaces.iter().position(|s| s.monitor.left == 0 && s.monitor.top == 0).unwrap_or(0);
        let size = surfaces.get(main).map_or((1, 1), |s| s.size);
        let mut show = Show::new(size, widgets::free(size));
        show.still = !shell::animations();
        Ok(Renderer {
            timer: usage::GpuTimer::new(&gpu.device), meter: usage::Meter::new(), covered: false, measured: None,
            quality, pace: Pace { quality, fps: u32::MAX }, strained: None,
            gpu, surfaces, main, show, scene: None, before: Vec::new(), faded: FADE, here,
        })
    }

    /// Paints what changed on the widgets, and measures the PC while that is shown. Returns whether there is something
    /// new to see. `moving`: the wallpaper was drawn all the time since the last call.
    pub fn update_widgets(&mut self, settings: &Settings, moving: bool) -> Result<bool> {
        if self.surfaces.is_empty() {
            return Ok(false);
        }
        let scene = settings.scene;
        let wanted = (settings.widgets && settings.bars >> scene & 1 != 0).then_some(scene);
        if self.measured != wanted {
            self.measured = wanted;
            self.meter.reading = None; // that was another scene's
            self.meter.restart(&mut self.timer);
        } else if wanted.is_some() && moving {
            self.meter.update(&mut self.timer);
        } else if wanted.is_some() {
            self.meter.restart(&mut self.timer);
        }
        self.show.free = widgets::free(self.show.size);
        self.covered = !moving;
        self.poll_widgets(settings)
    }

    /// Takes over what was painted since.
    pub fn poll_widgets(&mut self, settings: &Settings) -> Result<bool> {
        let mut want = widgets::Want::new(settings, Show::unit(self.show.size), self.meter.reading);
        want.measured();
        if self.covered {
            want.info.ms -= want.info.ms % 60_000; // nobody sees the seconds
        }
        self.show.update(&self.gpu, settings, want)
    }

    /// How many pictures a second to draw of the `chosen` ones. Draws more simply if this PC cannot keep up.
    /// `window`: the app's window is in use, which goes first on a card that has much to do.
    pub fn keep_up(&mut self, chosen: u32, window: bool) -> Result<u32> {
        let now = Pace { fps: self.pace.fps.min(chosen), ..self.pace };
        let seconds = self.timer.picture().filter(|_| !self.lively());
        if window && seconds.is_some_and(|s| s > 0.02) {
            return Ok(now.fps.min(10));
        }
        let Some(seconds) = seconds else { return Ok(now.fps) };
        // Every monitor gets a picture of its own
        let shown = self.surfaces.iter().filter(|s| s.visible).count().max(1) as f32;
        let next = now.better(Pace { quality: self.quality, fps: chosen }, seconds * shown);
        if next == now {
            self.strained = None;
        } else if self.strained.get_or_insert_with(std::time::Instant::now).elapsed().as_secs_f32() < PATIENCE {
            return Ok(now.fps);
        } else {
            self.strained = None;
            crate::log(&format!("{:.0} ms for a picture, drawn at {}% and {} fps from now on", seconds * 1000.0, next.quality, next.fps));
            self.pace.fps = next.fps;
            self.set_quality(next.quality)?;
            self.timer.forget();
        }
        Ok(next.fps)
    }

    fn set_quality(&mut self, quality: u32) -> Result<()> {
        if quality == self.pace.quality {
            return Ok(());
        }
        self.pace.quality = quality;
        self.before.clear();
        unsafe { self.gpu.context.ClearState() };
        for s in &mut self.surfaces {
            s.resize(&self.gpu.device, quality)?;
        }
        if let Some(s) = self.surfaces.get(self.main) {
            let still = self.show.still;
            self.show = Show::new(s.size, widgets::free(s.size));
            self.show.still = still;
        }
        Ok(())
    }

    /// What a click at this point of the screen is meant for.
    pub fn hit(&self, at: POINT) -> Option<widgets::Action> {
        let s = self.surfaces.get(self.main)?;
        let m = &s.monitor;
        let part = |v: i32, from: i32, to: i32, size: u32| (v - from) as f32 * size as f32 / (to - from).max(1) as f32;
        self.show.hit((part(at.x, m.left, m.right, s.size.0), part(at.y, m.top, m.bottom, s.size.1)))
    }

    /// Whether widgets are being painted.
    pub fn busy(&self) -> bool {
        self.show.busy()
    }

    /// Whether something happens that deserves more pictures a second than a wallpaper needs.
    pub fn lively(&self) -> bool {
        self.faded < FADE || self.here < 1.0 || self.show.lively()
    }

    /// Returns whether any monitor needs drawing.
    pub fn update_visibility(&mut self, allowed: bool) -> bool {
        for s in &mut self.surfaces {
            s.visible = allowed && shell::desktop_visible(&s.monitor);
        }
        self.surfaces.iter().any(|s| s.visible)
    }

    /// Hands the driver's spare buffers back to Windows while nothing is being drawn.
    pub fn trim(&self) {
        unsafe {
            self.gpu.context.ClearState();
            self.gpu.context.Flush();
            if let Ok(d) = self.gpu.device.cast::<IDXGIDevice3>() {
                d.Trim();
            }
        }
    }

    /// Draws the monitors that can be seen, or with `all` every one of them, `passed` seconds after the last time.
    pub fn draw(&mut self, settings: &Settings, time: f32, passed: f32, all: bool) -> Result<()> {
        let scene = settings.scene;
        let now = clock::Now::get(settings);
        if self.scene != Some(scene) {
            // Another scene may be easier to draw
            self.pace.fps = u32::MAX;
            self.strained = None;
            self.set_quality(self.quality)?;
            self.timer.forget();
        }
        if let Some(old) = self.scene.filter(|&old| old != scene && !self.show.still) {
            self.before = self.surfaces.iter().enumerate().map(|(i, s)| {
                if !s.visible {
                    return None;
                }
                let (target, view) = self.gpu.canvas(s.size).ok()?;
                self.gpu.draw_scene(&target, s.size, old, time).ok()?;
                if i == self.main {
                    self.show.draw(&self.gpu, old, &now, Lens::default());
                }
                Some(view)
            }).collect();
            self.faded = 0.0;
        } else {
            self.faded = (self.faded + passed).min(FADE);
        }
        self.scene = Some(scene);
        if self.faded >= FADE {
            self.before.clear();
        }
        self.show.step(passed);
        let appearing = self.here < 1.0;
        if appearing {
            // Together with the widgets, which take a moment to be painted. At once if nobody can see it.
            let seen = self.surfaces.iter().any(|s| s.visible);
            self.here = if !seen { 1.0 } else if self.show.busy() { 0.0 } else { (self.here + passed.min(0.05) / FADE).min(1.0) };
        }
        unsafe {
            for (i, s) in self.surfaces.iter().enumerate().filter(|(_, s)| all || s.visible) {
                self.timer.begin(&self.gpu.context);
                let Some(target) = &s.target else { return Err(E_FAIL.into()) };
                self.gpu.draw_scene(target, s.size, scene, time)?;
                if i == self.main {
                    self.show.draw(&self.gpu, scene, &now, Lens::default());
                }
                if let Some(Some(before)) = self.before.get(i) {
                    let t = self.faded / FADE;
                    self.gpu.draw_cover(before, s.size, 1.0 - t * t * (3.0 - 2.0 * t));
                }
                self.timer.end(&self.gpu.context);
                s.swap.Present(1, DXGI_PRESENT(0)).ok()?;
                if appearing {
                    shell::set_solid(s.hwnd, self.here * self.here * (3.0 - 2.0 * self.here));
                }
                if !IsWindow(s.hwnd).as_bool() {
                    return Err(E_FAIL.into());
                }
            }
            Ok(())
        }
    }
}

extern "system" fn surface_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_ERASEBKGND => LRESULT(1),
            _ => DefWindowProcW(hwnd, msg, wp, lp),
        }
    }
}

impl Surface {
    fn pixels(w: i32, h: i32, quality: u32) -> (u32, u32) {
        ((w as u32 * quality / 100).max(8), (h as u32 * quality / 100).max(8))
    }

    /// Draws sharper or less sharp from now on. The last picture stays until the next one.
    fn resize(&mut self, device: &ID3D11Device, quality: u32) -> Result<()> {
        let m = &self.monitor;
        self.size = Self::pixels(m.right - m.left, m.bottom - m.top, quality);
        self.target = None;
        unsafe {
            self.swap.ResizeBuffers(0, self.size.0, self.size.1, DXGI_FORMAT_UNKNOWN, DXGI_SWAP_CHAIN_FLAG(0))?;
            let buffer: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            device.CreateRenderTargetView(&buffer, None, Some(&mut self.target))
        }
    }

    fn new(
        factory: &IDXGIFactory2, device: &ID3D11Device, desktop: &shell::Desktop, monitor: RECT, quality: u32, here: f32,
    ) -> Result<Self> {
        unsafe {
            let inst: HINSTANCE = GetModuleHandleW(None)?.into();
            let class = w!("SageSurface");
            // Registering again after a rebuild fails harmlessly.
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(surface_proc),
                hInstance: inst,
                lpszClassName: class,
                ..Default::default()
            });
            let (w, h) = (monitor.right - monitor.left, monitor.bottom - monitor.top);
            let hwnd = shell::create_behind_icons(desktop, class, inst, &monitor, (here * 255.0) as u8)?;

            let size = Self::pixels(w, h, quality);
            let desc = DXGI_SWAP_CHAIN_DESC1 {
                Width: size.0,
                Height: size.1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
                BufferCount: 2,
                Scaling: DXGI_SCALING_STRETCH,
                SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
                AlphaMode: DXGI_ALPHA_MODE_IGNORE,
                ..Default::default()
            };
            let made = (|| {
                let swap = factory.CreateSwapChainForHwnd(device, hwnd, &desc, None, None)?;
                let buffer: ID3D11Texture2D = swap.GetBuffer(0)?;
                let mut target = None;
                device.CreateRenderTargetView(&buffer, None, Some(&mut target))?;
                Ok((swap, target.unwrap()))
            })();
            match made {
                Ok((swap, target)) => Ok(Surface { hwnd, monitor, size, swap, target: Some(target), visible: false }),
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    Err(e)
                }
            }
        }
    }
}

#[test]
fn artwork_matches_source_and_animates() -> Result<()> {
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    for i in 0..crate::ART.len() {
        let (w, h, pixels) = decode(i)?;
        let mut rgb: Vec<u8> = pixels.iter().flat_map(|p| [p[0], p[1], p[2]]).collect();
        let mut desc = D3D11_TEXTURE2D_DESC {
            Width: w, Height: h, MipLevels: 1, ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
        };
        unsafe {
            let (mut texture, mut target, mut staging) = (None, None, None);
            gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
            let texture = texture.unwrap();
            gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
            let target = target.unwrap();
            desc.BindFlags = 0;
            desc.Usage = D3D11_USAGE_STAGING;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            gpu.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.unwrap();
            let mut start_frame = Vec::new();
            let painted = i >= crate::PRIVATE_ART;
            let times: &[f32] = if painted { &[0., 3.] } else if i == 3 {
                &[0., 4., 6., 7., 9., 11., 13., 14., 16., 24., 30., 38., 40.]
            } else if i == 0 {
                &[0., 0.75, 4., 6.3, 7., 12., 16., 20., 24., 32., 39.5, 40.]
            } else if i == 2 {
                &[0.0, 0.75, 11.25, 12.8, 24.0, 29.25, 35.0, 43.0, 57.8, 61.5, 75.0]
            } else { &[0.0, 0.75, 1.5, 2.25, 3.0] };
            for &time in times {
                gpu.draw_scene(&target, (w, h), crate::ART_SCENES[i], time)?;
                let mut changed = 0;
                gpu.context.CopyResource(&staging, &texture);
                let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                gpu.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                for y in 0..h {
                    let start = mapped.pData.cast::<u8>().add((y * mapped.RowPitch) as usize);
                    let row = std::slice::from_raw_parts(start, w as usize * 4);
                    for (x, pixel) in row.chunks_exact(4).enumerate() {
                        let offset = (y as usize * w as usize + x) * 3;
                        let old = &mut rgb[offset..offset + 3];
                        // Crowfall starts with the Mangekyo active over the supplied eyes.
                        let eye_area = x.abs_diff(1108) <= 72 && y.abs_diff(189) <= 58;
                        if !painted && time == 0.0 && (i == 1 || (i == 3 && !eye_area)) {
                            assert_eq!(&pixel[..3], old, "scene {i}, ({x}, {y})");
                        } else if old.iter().zip(pixel).any(|(a,b)| a.abs_diff(*b) > if painted { 1 } else { 24 }) {
                            changed += 1;
                        }
                        old.copy_from_slice(&pixel[..3]);
                    }
                }
                gpu.context.Unmap(&staging, 0);
                if i != 1 && time == 0.0 { start_frame = rgb.clone(); }
                if time == 75.0 || time == 40.0 { assert!(rgb == start_frame, "visible loop seam"); }
                if time > 0.0 {
                    println!("{} at {time}s changed {changed} pixels", SCENES[crate::ART_SCENES[i]].0);
                    assert!(changed > if painted { 400 } else { 3000 }, "art {i} did not animate");
                }
            }
        }
    }
    Ok(())
}

#[cfg(extras)]
#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_journey() -> Result<()> { render_scene_preview(crate::ART_SCENES[2]) }

#[cfg(extras)]
#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_quest() -> Result<()> {
    let scene = SCENES.iter().position(|s| s.0 == "Pixel Quest").unwrap();
    render_scene_preview(scene)
}

#[cfg(extras)]
#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_sunny() -> Result<()> { render_scene_preview(crate::ART_SCENES[0]) }

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_blockbound() -> Result<()> { render_scene_preview(SCENES.iter().position(|s| s.0 == "Blockbound").unwrap()) }

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_pursuit() -> Result<()> { render_scene_preview(SCENES.iter().position(|s| s.0 == "Midnight Pursuit").unwrap()) }

#[cfg(extras)]
#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_crowfall() -> Result<()> { render_scene_preview(crate::ART_SCENES[3]) }

#[cfg(test)]
fn render_scene_preview(scene: usize) -> Result<()> {
    use std::io::Write;
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let quest = SCENES[scene].0 == "Pixel Quest";
    let i = crate::ART_SCENES.iter().position(|&id| id == scene).unwrap_or(usize::MAX);
    let crowfall = SCENES[scene].0 == "Crowfall";
    let blocks = SCENES[scene].0 == "Blockbound";
    let pursuit = SCENES[scene].0 == "Midnight Pursuit";
    let ship = SCENES[scene].0 == "Thousand Sunny";
    let full = std::env::var_os(if ship { "FULL_SUNNY" } else { "FULL_JOURNEY" }).is_some();
    let times = if pursuit { (0..480).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if blocks || crowfall { (0..960).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if quest { (0..384).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if ship && !full {
        vec![0.,1.2,2.5,3.5,4.5,5.7,6.18,6.55,7.15,8.4,11.,13.,15.,17.,19.,21.,23.,25.,27.,29.,31.,33.,35.,37.,39.96]
    } else if full { (0..if ship {960} else {1800}).map(|n| n as f32 / 24.).collect::<Vec<_>>() }
        else { vec![0., 12.8, 23., 28.5, 29., 29.25, 29.5, 30., 34., 36., 43., 50., 52., 56.5, 57.5, 57.9, 58.3, 58.65, 59., 74.96] };
    let (w,h) = if crowfall { (1672,942) } else if quest { (1440,810) } else if ship {(1672,942)} else {(1280,720)};
    let dimensions = format!("{w}x{h}");
    let mut video = std::process::Command::new("ffmpeg")
        .args(["-loglevel","error","-y","-f","rawvideo","-pix_fmt","rgba","-s",&dimensions,"-r","24","-i","-",
            "-pix_fmt","yuv420p","-crf","16","-preset","veryfast","-movflags","+faststart",
            if crowfall { "Crowfall.mp4" } else if quest { "Pixel-Quest.mp4" } else if blocks { "Blockbound.mp4" } else if pursuit { "Midnight-Pursuit.mp4" }
            else if i==0 { if full { "Thousand-Sunny.mp4" } else { "target/sunny-check.mp4" } }
            else if full { "Moonlit-Forest.mp4" } else { "target/journey-check.mp4" }])
        .stdin(std::process::Stdio::piped()).spawn().unwrap();
    let mut writer = std::io::BufWriter::new(video.stdin.take().unwrap());
    let mut desc = D3D11_TEXTURE2D_DESC {
        Width: w, Height: h, MipLevels: 1, ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
    };
    unsafe {
        let (mut texture, mut target, mut staging) = (None, None, None);
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        let texture = texture.unwrap();
        gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
        let target = target.unwrap();
        desc.BindFlags = 0;
        desc.Usage = D3D11_USAGE_STAGING;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        gpu.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging = staging.unwrap();
        for time in times {
            gpu.draw_scene(&target, (w, h), scene, time)?;

            gpu.context.CopyResource(&staging, &texture);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            gpu.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for y in 0..h {
                let start = mapped.pData.cast::<u8>().add((y * mapped.RowPitch) as usize);
                let row = std::slice::from_raw_parts(start, w as usize * 4);
                writer.write_all(row).unwrap();
            }
            gpu.context.Unmap(&staging, 0);
        }
    }
    drop(writer);
    assert!(video.wait().unwrap().success());
    Ok(())
}

/// How long the scenes hold up the window. Copy the test program to a new name first, or the driver remembers them.
#[test]
#[ignore]
fn first_draw_times() -> Result<()> {
    let start = std::time::Instant::now();
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_BGRA_SUPPORT)?;
    let desc = D3D11_TEXTURE2D_DESC {
        Width: 480, Height: 270, MipLevels: 1, ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
    };
    let (mut texture, mut target) = (None, None);
    unsafe {
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        gpu.device.CreateRenderTargetView(&texture.unwrap(), None, Some(&mut target))?;
    }
    let ready = prepare_scenes((0..SCENES.len()).collect());
    let mut drawn = [false; SCENES.len()];
    while drawn.contains(&false) {
        for i in 0..SCENES.len() {
            if !drawn[i] && ready[i].load(Relaxed) {
                let draw = std::time::Instant::now();
                gpu.draw_scene(target.as_ref().unwrap(), (480, 270), i, 28.0)?;
                unsafe { gpu.context.Flush() };
                drawn[i] = true;
                println!("{:>5} ms: {} held the window for {} ms", start.elapsed().as_millis(), SCENES[i].0, draw.elapsed().as_millis());
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    Ok(())
}

/// In front of every wallpaper, a click on each part of a widget does what it is for.
#[test]
fn clicks_reach_widgets() -> Result<()> {
    use widgets::Action::*;
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let size = (1920, 1080);
    for scene in 0..SCENES.len() {
        let mut settings = Settings::load();
        settings.scene = scene;
        let mut show = Show::new(size, [0, 0, 1920, 1032]);
        let mut want = widgets::Want::new(&settings, Show::unit(size), None);
        want.example();
        want.shown = std::array::from_fn(|kind| [widgets::NOTES, widgets::TASKS, widgets::TIMER, widgets::WATER].contains(&kind));
        let mut desk = crate::desk::Desk::clone(&want.info.desk);
        show.update(&gpu, &settings, want)?;
        show.finish(&gpu, &settings)?;
        let mut found = Vec::new();
        for (x, y) in (0..1080).step_by(6).flat_map(|y| (0..1920).step_by(6).map(move |x| (x, y))) {
            found.extend(show.hit((x as f32, y as f32)).filter(|a| !found.contains(a)));
        }
        for action in [Notes, Task(0), Task(1), Task(2), Task(3), Timer, Water] {
            assert!(found.contains(&action), "{}: nothing to click for {action:?}, only {found:?}", SCENES[scene].0);
        }
        assert_eq!(show.hit((2.0, 2.0)), None);
        let (done, ran, drunk) = (desk.tasks[2].done, desk.timer.running.is_some(), desk.drunk(crate::desk::today()));
        for action in [Task(2), Timer, Water] {
            desk.act(action);
        }
        assert!(desk.tasks[2].done != done && desk.timer.running.is_some() != ran && desk.drunk(crate::desk::today()) == drunk + 1);
    }
    Ok(())
}

/// Every wallpaper with its widgets, as pictures in target/widget-check. SAGE_SCENES picks some by name, SAGE_TIMES
/// says after how many seconds (default 4), SAGE_SIZE which size of clock (0 to 2), SAGE_WIDE the width (default 1920).
#[test]
#[ignore = "Manual check of the widgets in front of each wallpaper"]
fn render_widgets() -> Result<()> {
    use std::io::Write;
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let var = |name: &str| std::env::var(name).ok();
    let w = var("SAGE_WIDE").map_or(1920, |v| v.parse::<u32>().unwrap());
    let size = (w, w * 9 / 16);
    let folder = std::path::Path::new("target/widget-check");
    std::fs::create_dir_all(folder).unwrap();
    let names = var("SAGE_SCENES").unwrap_or_default();
    let times: Vec<f32> = var("SAGE_TIMES").unwrap_or("4".into()).split(',').map(|t| t.parse().unwrap()).collect();
    let (target, _) = gpu.canvas(size)?;
    // SAGE_REEL: a video instead, with this many frames for each
    let reel: Option<u32> = var("SAGE_REEL").map(|v| v.parse().unwrap());
    let mut video = reel.map(|_| {
        std::process::Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-framerate", "60", "-video_size", &format!("{}x{}", size.0, size.1), "-i", "-"])
            .args(["-c:v", "libx264", "-crf", "17", "-preset", "veryfast", "-pix_fmt", "yuv420p", "target/widget-check/reel.mp4"])
            .stdin(std::process::Stdio::piped()).spawn().unwrap()
    });
    let mut before: Vec<u8> = Vec::new();
    for scene in 0..SCENES.len() {
        if !names.is_empty() && !names.split(',').any(|n| n == SCENES[scene].0) {
            continue;
        }
        let mut settings = Settings::load();
        settings.scene = scene;
        settings.clock_size = var("SAGE_SIZE").map_or(1, |v| v.parse().unwrap());
        // As with a taskbar
        let mut show = Show::new(size, [0, 0, size.0 as i32, size.1 as i32 - (48 * w / 1920) as i32]);
        let reading = usage::Reading { gpu: Some(12.4), cpu: 1.6, memory: 0.5, megabytes: 48 };
        let mut want = widgets::Want::new(&settings, Show::unit(size), Some(reading));
        want.example();
        // SAGE_KINDS: these widgets, by number; SAGE_LOOK: their style and colour; SAGE_LONG: a full desk, or an empty one
        if let Some(kinds) = var("SAGE_KINDS") {
            let kinds: Vec<usize> = kinds.split(',').map(|k| k.parse().unwrap()).collect();
            want.shown = std::array::from_fn(|kind| kinds.contains(&kind));
        }
        if let Some((style, tint)) = var("SAGE_LOOK").as_deref().and_then(|v| v.split_once(',')) {
            want.styles = [style.parse().unwrap(); widgets::ALL];
            want.tints = [tint.parse().unwrap(); widgets::ALL];
        }
        if let Some(long) = var("SAGE_LONG") {
            want.info.desk = crate::desk::Desk::extreme(long == "1").into();
        }
        let begin = std::time::Instant::now();
        show.update(&gpu, &settings, want.clone())?;
        show.finish(&gpu, &settings)?;
        let ms = begin.elapsed().as_secs_f32() * 1000.0;
        if let (Some(frames), Some(video)) = (reel, &mut video) {
            for n in 0..frames {
                // SAGE_DRINK: a glass of water halfway
                if n == frames / 2 && var("SAGE_DRINK").is_some() {
                    let mut desk = crate::desk::Desk::clone(&want.info.desk);
                    desk.glasses += 1;
                    want.info.desk = desk.into();
                    show.update(&gpu, &settings, want.clone())?;
                    show.finish(&gpu, &settings)?;
                }
                show.step(1.0 / 60.0);
                gpu.draw_scene(&target, size, scene, 40.0 + n as f32 / 60.0)?;
                show.draw(&gpu, scene, &want.info.now, Lens::default());
                let mut rgb = gpu.pixels(&target, size)?;
                if n < 16 && !before.is_empty() {
                    let part = (n as i32 + 1) * 15;
                    rgb.iter_mut().zip(&before).for_each(|(new, &old)| *new = (old as i32 + (*new as i32 - old as i32) * part / 255) as u8);
                }
                video.stdin.as_mut().unwrap().write_all(&rgb).unwrap();
                if n == frames - 1 {
                    before = rgb;
                }
            }
            continue;
        }
        let mut at = 0.0;
        for &time in &times {
            while at < time {
                show.step(1.0 / 30.0);
                at += 1.0 / 30.0;
            }
            gpu.draw_scene(&target, size, scene, 40.0 + time)?;
            show.draw(&gpu, scene, &want.info.now, Lens::default());
            gpu.save(&target, size, &folder.join(format!("{scene:02}-{}-{time}.png", SCENES[scene].0)))?;
        }
        println!("{scene:02} {} painted in {ms:.0} ms {:?}", SCENES[scene].0, show.areas().iter().map(|a| a.1.map(|v| v as i32)).collect::<Vec<_>>());
    }
    if let Some(mut video) = video {
        drop(video.stdin.take());
        video.wait().unwrap();
    }
    Ok(())
}

#[cfg(test)]
impl Gpu {
    fn save(&self, target: &ID3D11RenderTargetView, size: (u32, u32), path: &std::path::Path) -> Result<()> {
        let mut e = png::Encoder::new(std::fs::File::create(path).unwrap(), size.0, size.1);
        e.set_color(png::ColorType::Rgb);
        e.set_compression(png::Compression::Fast);
        e.write_header().unwrap().write_image_data(&self.pixels(target, size)?).unwrap();
        Ok(())
    }

    fn pixels(&self, target: &ID3D11RenderTargetView, size: (u32, u32)) -> Result<Vec<u8>> {
        unsafe {
            let texture: ID3D11Texture2D = target.GetResource()?.cast()?;
            let mut desc = D3D11_TEXTURE2D_DESC::default();
            texture.GetDesc(&mut desc);
            (desc.BindFlags, desc.Usage, desc.CPUAccessFlags) = (0, D3D11_USAGE_STAGING, D3D11_CPU_ACCESS_READ.0 as u32);
            let mut staging = None;
            self.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.unwrap();
            self.context.CopyResource(&staging, &texture);
            let mut map = D3D11_MAPPED_SUBRESOURCE::default();
            self.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
            let mut rgb = Vec::new();
            for y in 0..size.1 {
                let row = std::slice::from_raw_parts(map.pData.cast::<u8>().add((y * map.RowPitch) as usize), size.0 as usize * 4);
                rgb.extend(row.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]));
            }
            self.context.Unmap(&staging, 0);
            Ok(rgb)
        }
    }
}

/// The cards in the app draw from small copies of the paintings. They must show the same as the desktop: nothing that moves may
/// be missing or lie elsewhere.
#[test]
fn cards_show_what_the_desktop_shows() -> Result<()> {
    let mut gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let size = (SMALL + 140, (SMALL + 140) * 9 / 16);
    let (target, _) = gpu.canvas(size)?;
    for &scene in &crate::ART_SCENES[crate::PRIVATE_ART..] {
        let mut shots = Vec::new();
        for small in [false, true] {
            gpu.hand_over = small;
            gpu.draw_scene(&target, size, scene, 12.0)?;
            shots.push(gpu.pixels(&target, size)?);
        }
        // In squares of 20 points, so that only what is really different counts
        let (w, h) = (size.0 as usize, size.1 as usize);
        let worst = (0..h / 20).flat_map(|y| (0..w / 20).map(move |x| (x, y))).map(|(bx, by)| {
            let sum = |s: &[u8]| (0..400).map(|i| { let at = ((by * 20 + i / 20) * w + bx * 20 + i % 20) * 3; s[at] as i32 + s[at + 1] as i32 + s[at + 2] as i32 }).sum::<i32>();
            (sum(&shots[0]) - sum(&shots[1])).abs() / 1200
        }).max().unwrap();
        println!("{}: {worst}", SCENES[scene].0);
        assert!(worst < 24, "{} differs by {worst} on its card", SCENES[scene].0);
    }
    Ok(())
}

/// What the widgets add to each picture on the desktop, in time and memory.
#[test]
#[ignore = "Manual check of what the widgets cost"]
fn cost_of_widgets() -> Result<()> {
    use std::time::Instant;
    use windows::Win32::System::{ProcessStatus::*, Threading::GetCurrentProcess};
    let private = || unsafe {
        let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
        let size = std::mem::size_of_val(&c) as u32;
        GetProcessMemoryInfo(GetCurrentProcess(), (&mut c as *mut PROCESS_MEMORY_COUNTERS_EX).cast(), size).unwrap();
        c.PrivateUsage as f32 / 1048576.0
    };
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let size = (1920, 1080);
    let (target, _) = gpu.canvas(size)?;
    let (small, _) = gpu.canvas((8, 8))?;
    let (mut worst, mut sum) = (0.0f32, 0.0);
    for scene in 0..SCENES.len() {
        let mut settings = Settings::load();
        settings.scene = scene;
        let mut show = Show::new(size, [0, 0, 1920, 1032]);
        let mut want = widgets::Want::new(&settings, Show::unit(size), Some(usage::Reading { gpu: Some(12.4), cpu: 1.6, memory: 0.5, megabytes: 48 }));
        want.example();
        // Copying one small picture waits until the graphics card is done
        let time = |with: Option<&mut Show>, now: &clock::Now| -> Result<f32> {
            let mut all = Vec::new();
            let mut with = with;
            for n in 0..40 {
                let begin = Instant::now();
                gpu.draw_scene(&target, size, scene, 40.0 + n as f32 / 24.0)?;
                if let Some(show) = &mut with {
                    show.step(1.0 / 24.0);
                    show.draw(&gpu, scene, now, Lens::default());
                }
                gpu.pixels(&small, (8, 8))?;
                all.push(begin.elapsed().as_secs_f32() * 1000.0);
            }
            all.sort_by(f32::total_cmp);
            Ok(all[all.len() / 2])
        };
        let now = want.info.now;
        let bare = time(None, &now)?;
        let before = private();
        show.update(&gpu, &settings, want)?;
        show.finish(&gpu, &settings)?;
        let full = time(Some(&mut show), &now)?;
        let more = full - bare;
        println!("{scene:02} {:18} {bare:5.2} ms, widgets {more:+.2} ms, {:+.1} MB", SCENES[scene].0, private() - before);
        worst = worst.max(more);
        sum += more;
    }
    println!("widgets: {:.2} ms on average, {worst:.2} ms at most", sum / SCENES.len() as f32);
    Ok(())
}

/// Bounded offscreen exercise for both the personal and share builds.
/// Timing covers rendering and a synchronous readback, not presentation.
#[test]
#[ignore = "Manual Direct3D scene-switch stress test"]
fn scene_switch_stress() -> Result<()> {
    use std::time::{Duration, Instant};
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_BGRA_SUPPORT)?;
    let mut desc = D3D11_TEXTURE2D_DESC {
        Width: 1280, Height: 720, MipLevels: 1, ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
    };
    let (mut texture, mut target, mut staging) = (None, None, None);
    unsafe {
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        let texture = texture.unwrap();
        gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
        let target = target.unwrap();
        desc.BindFlags = 0;
        desc.Usage = D3D11_USAGE_STAGING;
        desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
        gpu.device.CreateTexture2D(&desc, None, Some(&mut staging))?;
        let staging = staging.unwrap();
        for round in 0..=3 {
            let mut samples = Vec::new();
            for sweep in 0..if round == 0 { 3 } else { 20 } {
                for (i, (name, _)) in SCENES.iter().enumerate() {
                    let start = Instant::now();
                    let t = (round * 20 + sweep) as f32 * 1.37;
                    gpu.context.ClearRenderTargetView(&target, &[0.; 4]);
                    gpu.draw_scene(&target, (desc.Width, desc.Height), i, t)?;
                    assert!(matches!(gpu.scenes[i].get(), Some(Some(_))), "{name} shader");
                    gpu.context.CopyResource(&staging, &texture);
                    let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
                    gpu.context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
                    samples.push(start.elapsed().as_micros());
                    let mut lit = false;
                    for y in (0..desc.Height).step_by(24) {
                        let row = mapped.pData.cast::<u8>().add((y * mapped.RowPitch) as usize);
                        let bytes = std::slice::from_raw_parts(row, desc.Width as usize * 4);
                        lit |= bytes.chunks_exact(4).step_by(24).any(|p| p[..3].iter().any(|&v| v > 8));
                    }
                    gpu.context.Unmap(&staging, 0);
                    assert!(lit, "blank sample in {name} at {t}");
                    std::thread::sleep(Duration::from_millis(16).saturating_sub(start.elapsed()));
                }
            }
            samples.sort_unstable();
            let n = samples.len();
            println!("round={round} frames={n} median_us={} p95_us={} p99_us={}",
                samples[n/2], samples[n*95/100], samples[n*99/100]);
        }
        gpu.device.GetDeviceRemovedReason()?;
    }
    Ok(())
}

/// Runs scenes as the wallpaper would, to compare the usage bars with Task Manager or Windows' performance counters.
#[test]
#[ignore = "Manual check of the usage readings"]
fn usage_of_scenes() -> Result<()> {
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let desc = D3D11_TEXTURE2D_DESC {
        Width: 1440, Height: 810, MipLevels: 1, ArraySize: 1,
        Format: DXGI_FORMAT_R8G8B8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
    };
    let (mut texture, mut target) = (None, None);
    unsafe {
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        gpu.device.CreateRenderTargetView(&texture.unwrap(), None, Some(&mut target))?;
    }
    let (mut timer, mut meter) = (usage::GpuTimer::new(&gpu.device), usage::Meter::new());
    println!("pid {}", std::process::id());
    for scene in [0, 3, 12, 17] {
        gpu.draw_scene(target.as_ref().unwrap(), (1440, 810), scene, 0.0)?;
        meter.reading = None;
        meter.restart(&mut timer);
        let start = std::time::Instant::now();
        while start.elapsed().as_secs() < 9 {
            timer.begin(&gpu.context);
            gpu.draw_scene(target.as_ref().unwrap(), (1440, 810), scene, 20.0 + start.elapsed().as_secs_f32())?;
            timer.end(&gpu.context);
            unsafe { gpu.context.Flush() };
            meter.update(&mut timer);
            std::thread::sleep(std::time::Duration::from_millis(41));
        }
        println!("{} {:?}", SCENES[scene].0, meter.reading.unwrap());
        assert!(meter.reading.unwrap().gpu.is_some());
    }
    Ok(())
}

/// How long the graphics card works on one picture of each scene, at the usual sharpness on a Full HD screen.
/// `day::effort` sorts them by it.
#[test]
#[ignore = "Manual measurement of every scene"]
fn effort_of_scenes() -> Result<()> {
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let size = (1440, 810);
    let desc = D3D11_TEXTURE2D_DESC {
        Width: size.0, Height: size.1, MipLevels: 1, ArraySize: 1, Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32, ..Default::default()
    };
    unsafe {
        let (mut texture, mut target) = (None, None);
        gpu.device.CreateTexture2D(&desc, None, Some(&mut texture))?;
        gpu.device.CreateRenderTargetView(&texture.unwrap(), None, Some(&mut target))?;
        let target = target.unwrap();
        let query = |kind| -> Result<ID3D11Query> {
            let mut q = None;
            gpu.device.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut q))?;
            Ok(q.unwrap())
        };
        let (whole, first, last) = (query(D3D11_QUERY_TIMESTAMP_DISJOINT)?, query(D3D11_QUERY_TIMESTAMP)?, query(D3D11_QUERY_TIMESTAMP)?);
        let read = |q: &ID3D11Query, to: *mut core::ffi::c_void, bytes: u32| {
            for _ in 0..2000 {
                if gpu.context.GetData(q, Some(to), bytes, 0).is_ok() && *(to as *const u64) != u64::MAX {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_micros(500));
            }
        };
        let rounds = std::env::var("SAGE_ROUNDS").map_or(36, |n| n.parse().unwrap());
        for scene in 0..SCENES.len() {
            let mut times = Vec::new();
            for i in 0..rounds {
                gpu.context.Begin(&whole);
                gpu.context.End(&first);
                for part in 0..4 {
                    gpu.draw_scene(&target, size, scene, 7.0 + i as f32 * 9.3 + part as f32)?;
                }
                gpu.context.End(&last);
                gpu.context.End(&whole);
                let (mut from, mut to) = (u64::MAX, u64::MAX);
                let mut rate = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT { Frequency: u64::MAX, Disjoint: TRUE };
                read(&first, (&mut from as *mut u64).cast(), 8);
                read(&last, (&mut to as *mut u64).cast(), 8);
                read(&whole, (&mut rate as *mut D3D11_QUERY_DATA_TIMESTAMP_DISJOINT).cast(), size_of::<D3D11_QUERY_DATA_TIMESTAMP_DISJOINT>() as u32);
                if !rate.Disjoint.as_bool() && i >= rounds / 9 {
                    times.push((to - from) as f64 * 1000.0 / rate.Frequency as f64 / 4.0);
                }
            }
            times.sort_by(f64::total_cmp);
            println!("{:<18} {:.2} ms", SCENES[scene].0, times.get(times.len() / 2).copied().unwrap_or(-1.0));
        }
    }
    Ok(())
}

/// A slow graphics card gets less to do, a fast one what was chosen.
#[test]
fn slow_cards_get_less_to_do() {
    let chosen = Pace { quality: 75, fps: 24 };
    assert_eq!(chosen.better(chosen, 0.004), chosen); // this is an ordinary laptop
    for ms in [30.0, 60.0, 120.0, 250.0] {
        let next = chosen.better(chosen, ms / 1000.0);
        assert!(next.quality <= 75 && next.fps <= 24 && next != chosen, "{ms} ms: {next:?}");
        let ms = ms * (next.quality * next.quality) as f32 / (75.0 * 75.0);
        assert!(ms / 1000.0 * next.fps as f32 <= FINE, "{ms} ms: {next:?}");
        assert_eq!(next.better(chosen, ms / 1000.0), next); // and stays there
    }
    // What was chosen low is never raised
    let low = Pace { quality: 50, fps: 15 };
    let next = low.better(low, 0.1);
    assert!(next.quality <= 50 && next.fps <= 15);
}

/// The real wallpaper on this desktop for some seconds; with SAGE_NO_GPU as on a PC without a usable graphics card.
#[test]
#[ignore = "Shows on the desktop"]
fn keeps_up_on_the_desktop() -> Result<()> {
    let _ = unsafe { windows::Win32::UI::HiDpi::SetProcessDpiAwarenessContext(windows::Win32::UI::HiDpi::DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let (quality, chosen) = if std::env::var_os("SAGE_MOST").is_some() { (100, 60) } else { (75, 24) };
    let mut r = Renderer::new(quality, false)?;
    for name in ["Neon Drive", "Glacier Milk", "Neon Drive"] {
        let settings = Settings { scene: SCENES.iter().position(|s| s.0 == name).unwrap(), ..Settings::load() };
        let start = std::time::Instant::now();
        let (mut last, mut times, mut fps) = (start, Vec::new(), chosen);
        while start.elapsed().as_secs_f32() < 7.0 {
            r.update_visibility(true);
            fps = r.keep_up(chosen, false)?;
            let now = std::time::Instant::now();
            r.draw(&settings, 28.0 + (now - start).as_secs_f32(), (now - last).as_secs_f32(), true)?;
            times.push((now - last).as_secs_f32() * 1000.0);
            last = now;
            std::thread::sleep(std::time::Duration::from_secs_f32(1.0 / fps as f32).saturating_sub(now.elapsed()));
        }
        let end = &times[times.len() * 2 / 3..];
        println!("{name}: {}% {fps} fps {:?}, a picture every {:.0} ms at the end, one takes {:?}", r.pace.quality, r.surfaces[r.main].size, end.iter().sum::<f32>() / end.len() as f32, r.timer.picture());
    }
    Ok(())
}

#[cfg(test)]
fn decode_any(file: &[u8]) -> Result<Art> {
    if file.starts_with(&[0xFF, 0xD8]) {
        let mut reader = zune_jpeg::JpegDecoder::new(std::io::Cursor::new(file));
        let rgb = reader.decode().map_err(|_| E_INVALIDARG)?;
        let (w, h) = reader.dimensions().ok_or(E_INVALIDARG)?;
        return Ok((w as u32, h as u32, rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect()));
    }
    let mut decoder = png::Decoder::new(std::io::Cursor::new(file));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|_| E_INVALIDARG)?;
    let mut px = vec![0; reader.output_buffer_size().ok_or(E_INVALIDARG)?];
    let info = reader.next_frame(&mut px).map_err(|_| E_INVALIDARG)?;
    let n = info.color_type.samples();
    Ok((info.width, info.height, px[..info.buffer_size()].chunks_exact(n).map(|p| [p[0], p[1 % n], p[2 % n], 255]).collect()))
}

/// Shows a wallpaper from its files, without building the app: SAGE_LOOK is its number, or two numbers with a line between.
/// The pictures for the vote: each wallpaper large, four moments of it below, and at the end where it moved.
#[test]
#[ignore = "a tool for the vote"]
fn ballots() {
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0)).unwrap();
    std::fs::create_dir_all("target/ballots").unwrap();
    for scene in 0..SCENES.len() {
        let shot = |size: (u32, u32), time: f32| {
            let (target, _) = gpu.canvas(size).unwrap();
            gpu.draw_scene(&target, size, scene, time).unwrap();
            gpu.pixels(&target, size).unwrap()
        };
        let (large, small) = ((1280u32, 720u32), (256u32, 144u32));
        let mut sheet = shot(large, 12.0);
        let mut row: Vec<Vec<u8>> = [3.0f32, 5.0, 9.0, 47.0].iter().map(|&t| shot(small, t)).collect();
        let next = shot(small, 3.7);
        row.push(row[0].iter().zip(&next).map(|(a, b)| (a.abs_diff(*b) as u32 * 5).min(255) as u8).collect());
        let line = small.0 as usize * 3;
        for y in 0..small.1 as usize {
            for part in &row {
                sheet.extend_from_slice(&part[y * line..(y + 1) * line]);
            }
        }
        let mut e = png::Encoder::new(std::fs::File::create(format!("target/ballots/{}.png", SCENES[scene].0)).unwrap(), large.0, large.1 + small.1);
        e.set_color(png::ColorType::Rgb);
        e.write_header().unwrap().write_image_data(&sheet).unwrap();
    }
}

/// Films wallpapers without anything in front, for an ad: SAGE_RECORD="Night Train,12,3;Koi Dream,4,3" (name, first second, how long).
/// SAGE_SIZE_OF=1080x1920, SAGE_RATE=30, written to target/record.
#[test]
#[ignore = "a tool for making videos"]
fn record() {
    use std::io::Write;
    let var = |name: &str, or: &str| std::env::var(name).unwrap_or(or.into());
    let (size, rate) = (var("SAGE_SIZE_OF", "1080x1920"), var("SAGE_RATE", "30"));
    let (w, h) = size.split_once('x').unwrap();
    let (wide, fps) = ((w.parse::<u32>().unwrap(), h.parse::<u32>().unwrap()), rate.parse::<f32>().unwrap());
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0)).unwrap();
    let (target, _) = gpu.canvas(wide).unwrap();
    std::fs::create_dir_all("target/record").unwrap();
    for part in var("SAGE_RECORD", "").split(';') {
        let [name, from, long] = part.split(',').collect::<Vec<_>>()[..] else { panic!("name,from,long: {part}") };
        let scene = SCENES.iter().position(|s| s.0 == name).expect(name);
        let (from, long) = (from.parse::<f32>().unwrap(), long.parse::<f32>().unwrap());
        let mut video = std::process::Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-framerate", &rate, "-video_size", &size, "-i", "-"])
            .args(["-c:v", "libx264", "-crf", "12", "-preset", "veryfast", "-g", "15", "-pix_fmt", "yuv420p"])
            .arg(format!("target/record/{}-{w}.mp4", name.replace(' ', "-")))
            .stdin(std::process::Stdio::piped()).spawn().unwrap();
        for n in 0..(long * fps).round() as u32 {
            gpu.draw_scene(&target, wide, scene, from + n as f32 / fps).unwrap();
            video.stdin.as_mut().unwrap().write_all(&gpu.pixels(&target, wide).unwrap()).unwrap();
        }
        drop(video.stdin.take());
        assert!(video.wait().unwrap().success());
    }
}

/// Writes `team/sheets/NNN.jpg`-like pictures as PNG: six moments, and one moment large. Also says how long it takes.
#[test]
#[ignore = "a tool for whoever makes wallpapers"]
fn look() {
    use windows::Win32::Graphics::Direct3D::Fxc::*;
    let which = std::env::var("SAGE_LOOK").expect("SAGE_LOOK=101");
    let (from, to) = which.split_once('-').unwrap_or((&which, &which));
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0)).unwrap();
    println!("graphics card: {}", CARD.lock().unwrap());
    let kit = std::fs::read_to_string("src/more/kit.hlsl").unwrap();
    std::fs::create_dir_all("team/sheets").unwrap();
    for n in from.parse::<u32>().unwrap()..=to.parse().unwrap() {
        let Ok(text) = std::fs::read_to_string(format!("src/more/{n}.hlsl")) else { continue };
        let source = kit.replace("//SCENE_HERE", &format!("#line 1 \"{n}.hlsl\"\n{text}\n#line 1000 \"kit.hlsl\"\n"));
        let (mut code, mut errors) = (None, None);
        let bytes = |b: &windows::Win32::Graphics::Direct3D::ID3DBlob| unsafe { std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
        let made = unsafe { D3DCompile(source.as_ptr().cast(), source.len(), None, None, None, windows::core::s!("SAGE_MAIN"), windows::core::s!("ps_4_0"), D3DCOMPILE_OPTIMIZATION_LEVEL3, 0, &mut code, Some(&mut errors)) };
        if made.is_err() {
            println!("{n}: DOES NOT COMPILE\n{}", errors.map_or(String::new(), |e| String::from_utf8_lossy(&bytes(&e)).into_owned()));
            continue;
        }
        let code = bytes(&code.unwrap());
        let painting = ["src/more", "team/art"].iter().flat_map(|d| ["jpg", "png"].map(|e| format!("{d}/{n}.{e}"))).find_map(|p| std::fs::read(p).ok());
        let art = painting.map(|file| {
            let (w, h, rgba) = decode_any(&file).unwrap();
            gpu.painting((w, h), DXGI_FORMAT_R8G8B8A8_UNORM, rgba.as_flattened(), w * 4).unwrap()
        });
        let mut shader: Option<ID3D11PixelShader> = None;
        unsafe { gpu.device.CreatePixelShader(&code, None, Some(&mut shader)).unwrap() };
        let draw = |target: &ID3D11RenderTargetView, size: (u32, u32), time: f32| unsafe {
            let frame = Frame { res: [size.0 as f32, size.1 as f32], time, pad: 0.0 };
            let c = &gpu.context;
            c.UpdateSubresource(&gpu.constants, 0, None, (&frame as *const Frame).cast(), 0, 0);
            c.OMSetRenderTargets(Some(&[Some(target.clone())]), None);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT { Width: size.0 as f32, Height: size.1 as f32, MaxDepth: 1.0, ..Default::default() }]));
            c.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            c.VSSetShader(&gpu.vertex, None);
            c.PSSetShaderResources(1, Some(&[art.clone()]));
            c.PSSetShader(shader.as_ref(), None);
            c.PSSetConstantBuffers(0, Some(&[Some(gpu.constants.clone())]));
            c.OMSetBlendState(None, None, u32::MAX);
            c.Draw(3, 0);
        };
        let write = |name: String, size: (u32, u32), rgb: &[u8]| {
            let mut e = png::Encoder::new(std::fs::File::create(&name).unwrap(), size.0, size.1);
            e.set_color(png::ColorType::Rgb);
            e.write_header().unwrap().write_image_data(rgb).unwrap();
        };
        // Six moments side by side, and how much changes from each to the next
        let (size, times) = ((640u32, 360u32), [3.0f32, 3.7, 5.0, 9.0, 47.0, 4000.0]);
        let (target, _) = gpu.canvas(size).unwrap();
        let shots: Vec<Vec<u8>> = times.iter().map(|&t| { draw(&target, size, t); gpu.pixels(&target, size).unwrap() }).collect();
        let mut sheet = vec![0u8; (size.0 * 3 * size.1 * 2 * 3) as usize];
        for (i, shot) in shots.iter().enumerate() {
            for y in 0..size.1 as usize {
                let row = size.0 as usize * 3;
                let to = ((i / 3) * size.1 as usize + y) * row * 3 + (i % 3) * row;
                sheet[to..to + row].copy_from_slice(&shot[y * row..(y + 1) * row]);
            }
        }
        write(format!("team/sheets/{n}-moments.png"), (size.0 * 3, size.1 * 2), &sheet);
        // Where it moved, bright
        let moved: Vec<u8> = shots[0].iter().zip(&shots[1]).map(|(a, b)| (a.abs_diff(*b) as u32 * 5).min(255) as u8).collect();
        write(format!("team/sheets/{n}-moves.png"), size, &moved);
        let share = moved.chunks(3).filter(|p| p.iter().any(|&v| v > 30)).count() as f32 / (size.0 * size.1) as f32;
        let large = (1920, 1080);
        let (target, _) = gpu.canvas(large).unwrap();
        draw(&target, large, 12.0);
        write(format!("team/sheets/{n}-large.png"), large, &gpu.pixels(&target, large).unwrap());
        // Eight moments of one movement: SAGE_STRIP="first second,seconds between"; and a video, SAGE_VIDEO="first second,how long"
        let pair = |name: &str| std::env::var(name).ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.parse::<f32>().unwrap(), b.parse::<f32>().unwrap())));
        let (first, step) = pair("SAGE_STRIP").unwrap_or((6.0, 0.6));
        let (size, wide) = ((960u32, 540u32), 960 * 3usize);
        let (target, _) = gpu.canvas(size).unwrap();
        let mut strip = vec![0u8; wide * 2 * 540 * 4];
        for i in 0..8usize {
            draw(&target, size, first + i as f32 * step);
            for (y, row) in gpu.pixels(&target, size).unwrap().chunks(wide).enumerate() {
                let to = ((i / 2) * 540 + y) * wide * 2 + (i % 2) * wide;
                strip[to..to + wide].copy_from_slice(row);
            }
        }
        write(format!("team/sheets/{n}-strip.png"), (1920, 2160), &strip);
        if let Some((first, long)) = pair("SAGE_VIDEO") {
            let (target, _) = gpu.canvas((1280, 720)).unwrap();
            let mut video = std::process::Command::new("ffmpeg")
                .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-framerate", "30", "-video_size", "1280x720", "-i", "-"])
                .args(["-c:v", "libx264", "-crf", "18", "-preset", "veryfast", "-pix_fmt", "yuv420p", "-movflags", "+faststart", &format!("team/sheets/{n}.mp4")])
                .stdin(std::process::Stdio::piped()).spawn().unwrap();
            for i in 0..(long * 30.0) as u32 {
                draw(&target, (1280, 720), first + i as f32 / 30.0);
                std::io::Write::write_all(video.stdin.as_mut().unwrap(), &gpu.pixels(&target, (1280, 720)).unwrap()).unwrap();
            }
            drop(video.stdin.take());
            video.wait().unwrap();
        }
        // As the app's own list has it: at 1440 x 810, in hundredths of a millisecond
        let size = (1440, 810);
        let (target, _) = gpu.canvas(size).unwrap();
        let (small, _) = gpu.canvas((8, 8)).unwrap();
        let time = |rounds: u32| {
            draw(&target, size, 1.0);
            gpu.pixels(&small, (8, 8)).unwrap();
            let from = std::time::Instant::now();
            (0..rounds).for_each(|i| draw(&target, size, i as f32 * 0.4));
            gpu.pixels(&small, (8, 8)).unwrap(); // waits until all are done
            from.elapsed().as_secs_f32() / rounds as f32
        };
        time(20);
        let best = (0..4).map(|_| time(60)).fold(f32::MAX, f32::min);
        println!("{n}: effort {:.0} (hundredths of a millisecond), {:.0}% of it moves in 0.7 s", best * 100_000.0, share * 100.0);
    }
}

/// Until a painting is downloaded, its card and the wallpaper are drawn from the small copy in `src/small`: that must look the
/// same too, only less sharp.
#[test]
fn small_copies_show_the_same() -> Result<()> {
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let size = (480, 270);
    let (target, _) = gpu.canvas(size)?;
    let mut bad = Vec::new();
    for a in crate::paintings::AWAY {
        let scene = SCENES.iter().position(|s| s.0 == a.0).unwrap();
        let index = crate::ART_SCENES.iter().position(|&s| s == scene).unwrap();
        let source = std::fs::read(format!("{}/src/{}.jpg", env!("CARGO_MANIFEST_DIR"), a.1)).unwrap();
        let mut worst = (0, 0, 0);
        for time in [5.0, 12.0, 31.0] {
            let shots: Vec<_> = [&source[..], crate::ART[index]].iter().map(|file| {
                let (w, h, blocks) = pack(&doubled(decode_file(index, file)?));
                *gpu.small[index].borrow_mut() = Some((false, gpu.painting((w, h), DXGI_FORMAT_BC1_UNORM, &blocks, w * 2)?));
                gpu.draw_scene(&target, size, scene, time)?;
                gpu.pixels(&target, size)
            }).collect::<Result<_>>()?;
            for y in 0..(size.1 / 10) as usize {
                for x in 0..(size.0 / 10) as usize {
                    let sum = |shot: &Vec<u8>, c: usize| (0..100).map(|i| shot[((y * 10 + i / 10) * size.0 as usize + x * 10 + i % 10) * 3 + c] as i32).sum::<i32>() / 100;
                    let off = (0..3).map(|c| (sum(&shots[0], c) - sum(&shots[1], c)).abs()).max().unwrap();
                    worst = worst.max((off, x, y));
                }
            }
        }
        println!("{:3} at {:?} {}", worst.0, (worst.1, worst.2), a.0);
        if worst.0 > 34 {
            bad.push(a.0);
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
    Ok(())
}
