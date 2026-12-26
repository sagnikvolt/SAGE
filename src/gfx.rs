//! Direct3D 11 rendering: one shared device, one small swap chain per monitor.
use crate::{clock, shell, Settings, SCENES};
use std::cell::OnceCell;
use windows::core::{w, Interface, Result};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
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
    target: ID3D11RenderTargetView,
    visible: bool,
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

/// A device on the low-power GPU, able to draw any scene. Used by the wallpaper and the gallery.
pub struct Gpu {
    pub factory: IDXGIFactory6,
    pub device: ID3D11Device,
    pub context: ID3D11DeviceContext,
    vertex: ID3D11VertexShader,
    scenes: [OnceCell<Option<ID3D11PixelShader>>; SCENES.len()], // loaded when first drawn
    artwork: [OnceCell<ID3D11ShaderResourceView>; crate::ART.len()],
    name: Option<ID3D11ShaderResourceView>,
    signature: Option<ID3D11ShaderResourceView>,
    apart: Option<ID3D11ShaderResourceView>,
    s_shape: bool, // the name begins with S, a shape that some scenes can take
    clock: ID3D11PixelShader,
    over: ID3D11BlendState, // premultiplied alpha
    constants: ID3D11Buffer,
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

impl Gpu {
    pub fn new(extra: D3D11_CREATE_DEVICE_FLAG) -> Result<Self> {
        unsafe {
            let factory: IDXGIFactory6 = CreateDXGIFactory1()?;
            // The integrated GPU: it drives the panel, and the discrete one can stay asleep.
            let adapter: IDXGIAdapter1 = factory.EnumAdapterByGpuPreference(0, DXGI_GPU_PREFERENCE_MINIMUM_POWER)?;
            let (mut device, mut context) = (None, None);
            D3D11CreateDevice(
                &adapter,
                D3D_DRIVER_TYPE_UNKNOWN,
                None,
                D3D11_CREATE_DEVICE_SINGLETHREADED | D3D11_CREATE_DEVICE_PREVENT_INTERNAL_THREADING_OPTIMIZATIONS | extra,
                Some(&[D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_10_0]),
                D3D11_SDK_VERSION,
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
            let (device, context) = (device.unwrap(), context.unwrap());
            device.cast::<IDXGIDevice1>()?.SetMaximumFrameLatency(1)?;

            let mut vertex = None;
            device.CreateVertexShader(include_bytes!(concat!(env!("OUT_DIR"), "/vs_main.cso")), None, Some(&mut vertex))?;
            let mut clock = None;
            device.CreatePixelShader(include_bytes!(concat!(env!("OUT_DIR"), "/clock.cso")), None, Some(&mut clock))?;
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
            let mut constants = None;
            device.CreateBuffer(
                &D3D11_BUFFER_DESC {
                    ByteWidth: size_of::<Frame>() as u32,
                    Usage: D3D11_USAGE_DEFAULT,
                    BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                    ..Default::default()
                },
                None,
                Some(&mut constants),
            )?;
            let text = crate::Settings::name();
            let name = Self::text_view(&device, crate::name::picture(&text));
            let signature = Self::text_view(&device, crate::name::signature(&text));
            let apart = Self::text_view(&device, crate::name::letters_apart(&text));
            let s_shape = text.starts_with(['S', 's']);
            Ok(Gpu { name, signature, apart, s_shape, factory, device, context, vertex: vertex.unwrap(), scenes: Default::default(), artwork: Default::default(), clock: clock.unwrap(), over: over.unwrap(), constants: constants.unwrap() })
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

    fn artwork_view(&self, index: usize) -> Result<ID3D11ShaderResourceView> {
        let slot = &self.artwork[index];
        if let Some(view) = slot.get() {
            return Ok(view.clone());
        }
        // Embedded RGB8 files are decoded once on first use. Only the GPU copy persists.
        let invalid = |_| windows::core::Error::from(E_INVALIDARG);
        let mut reader = png::Decoder::new(std::io::Cursor::new(crate::ART[index]))
            .read_info().map_err(invalid)?;
        let mut rgb = vec![0; reader.output_buffer_size().ok_or(E_INVALIDARG)?];
        let info = reader.next_frame(&mut rgb).map_err(invalid)?;
        if info.color_type != png::ColorType::Rgb || info.bit_depth != png::BitDepth::Eight {
            return Err(E_INVALIDARG.into());
        }
        let mut rgba: Vec<_> = rgb.chunks_exact(3).map(|p| [p[0], p[1], p[2], 255]).collect();
        if index == 0 {
            // Mark the blue sky and the three original clouds for separate scrolling.
            for (i, px) in rgba.iter_mut().enumerate() {
                let (x, y) = (i % info.width as usize, i / info.width as usize);
                let sky = px[0] < 105 && px[1] > 94 && px[2] > 195 && px[2].saturating_sub(px[1]) > 43;
                let cloud = y < 218 && !(630..1170).contains(&x);
                if sky || cloud { px[3] = 0; }
            }
        }
        if index == 1 {
            mark_sunset_parts(&mut rgba, info.width as usize);
        }
        if index == 2 {
            mark_travellers(&mut rgba, info.width as usize);
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: info.width, Height: info.height, MipLevels: 1, ArraySize: 1,
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            ..Default::default()
        };
        let data = D3D11_SUBRESOURCE_DATA {
            pSysMem: rgba.as_ptr().cast(), SysMemPitch: info.width * 4, SysMemSlicePitch: 0,
        };
        let (mut texture, mut view) = (None, None);
        unsafe {
            self.device.CreateTexture2D(&desc, Some(&data), Some(&mut texture))?;
            self.device.CreateShaderResourceView(&texture.unwrap(), None, Some(&mut view))?;
        }
        let view = view.unwrap();
        let _ = slot.set(view.clone());
        Ok(view)
    }

    pub fn draw_scene(&self, target: &ID3D11RenderTargetView, size: (u32, u32), scene: usize, time: f32) -> Result<()> {
        let shader = self.scenes[scene].get_or_init(|| {
            let mut shader = None;
            // Only fails if the GPU was lost, and then the next Present reports it.
            let _ = unsafe { self.device.CreatePixelShader(SCENES[scene].1, None, Some(&mut shader)) };
            shader
        });
        let (w, h) = (size.0 as f32, size.1 as f32);
        let index = scene.checked_sub(crate::FIRST_ART).filter(|&i| i < crate::ART.len());
        let art = index.map(|i| self.artwork_view(i)).transpose()?;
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
            c.Draw(3, 0);
        }
        Ok(())
    }

    /// Copies the clock over the scene that was just drawn.
    fn draw_clock(&self, view: &ID3D11ShaderResourceView, at: (u32, u32), size: (u32, u32)) {
        let (x, y) = (at.0 as f32, at.1 as f32);
        let frame = Frame { res: [x, y], time: 0.0, pad: 0.0 };
        let c = &self.context;
        unsafe {
            c.UpdateSubresource(&self.constants, 0, None, (&frame as *const Frame).cast(), 0, 0);
            c.RSSetViewports(Some(&[D3D11_VIEWPORT {
                TopLeftX: x,
                TopLeftY: y,
                Width: size.0 as f32,
                Height: size.1 as f32,
                MinDepth: 0.0,
                MaxDepth: 1.0,
            }]));
            c.PSSetShader(&self.clock, None);
            c.PSSetShaderResources(0, Some(&[Some(view.clone())]));
            c.OMSetBlendState(&self.over, None, u32::MAX);
            c.Draw(3, 0);
        }
    }
}

pub struct Renderer {
    gpu: Gpu,
    surfaces: Vec<Surface>,
    clock: Clock,
}

/// The current clock picture, on the monitor `main`.
#[derive(Default)]
struct Clock {
    key: Option<clock::Key>,
    main: usize,
    picture: Option<(ID3D11ShaderResourceView, (u32, u32), (u32, u32))>, // image, corner, size
}

impl Renderer {
    pub fn new(quality: u32) -> Result<Self> {
        let desktop = shell::find_desktop()?;
        let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
        let surfaces = shell::monitors()
            .into_iter()
            .map(|m| Surface::new(&gpu.factory, &gpu.device, &desktop, m, quality))
            .collect::<Result<Vec<_>>>()?;
        // The main monitor is the one at the origin.
        let main = surfaces.iter().position(|s| s.monitor.left == 0 && s.monitor.top == 0).unwrap_or(0);
        Ok(Renderer { gpu, surfaces, clock: Clock { main, ..Default::default() } })
    }

    /// Draws a new clock picture if the minute or a setting has changed; returns whether it did.
    pub fn update_clock(&mut self, settings: &Settings) -> Result<bool> {
        let key = clock::key(settings);
        if self.clock.key == Some(key) || self.surfaces.is_empty() {
            return Ok(false);
        }
        self.clock.key = Some(key);
        self.clock.picture = None;
        if let Some((image, at)) = clock::place(settings, self.surfaces[self.clock.main].size)? {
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
                self.gpu.device.CreateTexture2D(&desc, Some(&data), Some(&mut texture))?;
                self.gpu.device.CreateShaderResourceView(&texture.unwrap(), None, Some(&mut view))?;
            }
            self.clock.picture = Some((view.unwrap(), at, size));
        }
        Ok(true)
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

    /// Draws the monitors that can be seen, or with `all` every one of them.
    pub fn draw(&self, scene: usize, time: f32, all: bool) -> Result<()> {
        unsafe {
            for (i, s) in self.surfaces.iter().enumerate().filter(|(_, s)| all || s.visible) {
                self.gpu.draw_scene(&s.target, s.size, scene, time)?;
                if let Some((view, at, size)) = self.clock.picture.as_ref().filter(|_| i == self.clock.main) {
                    self.gpu.draw_clock(view, *at, *size);
                }
                s.swap.Present(1, DXGI_PRESENT(0)).ok()?;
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
    fn new(
        factory: &IDXGIFactory6, device: &ID3D11Device, desktop: &shell::Desktop, monitor: RECT, quality: u32,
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
            let hwnd = shell::create_behind_icons(desktop, class, inst, &monitor)?;

            let size = ((w as u32 * quality / 100).max(8), (h as u32 * quality / 100).max(8));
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
                Ok((swap, target)) => Ok(Surface { hwnd, monitor, size, swap, target, visible: false }),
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
    for (i, bytes) in crate::ART.iter().enumerate() {
        let mut reader = png::Decoder::new(std::io::Cursor::new(bytes)).read_info().unwrap();
        let mut rgb = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut rgb).unwrap();
        let (w, h) = (info.width, info.height);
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
            let times: &[f32] = if i == 0 {
                &[0., 0.75, 4., 6.3, 7., 12., 16., 20., 24., 32., 39.5, 40.]
            } else if i == 2 {
                &[0.0, 0.75, 11.25, 12.8, 24.0, 29.25, 35.0, 43.0, 57.8, 61.5, 75.0]
            } else { &[0.0, 0.75, 1.5, 2.25, 3.0] };
            for &time in times {
                gpu.draw_scene(&target, (w, h), crate::FIRST_ART + i, time)?;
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
                        if time == 0.0 && i == 1 {
                            assert_eq!(&pixel[..3], old, "scene {i}, ({x}, {y})");
                        } else if old.iter().zip(pixel).any(|(a,b)| a.abs_diff(*b) > 24) {
                            changed += 1;
                        }
                        old.copy_from_slice(&pixel[..3]);
                    }
                }
                gpu.context.Unmap(&staging, 0);
                if i != 1 && time == 0.0 { start_frame = rgb.clone(); }
                if time == 75.0 || time == 40.0 { assert!(rgb == start_frame, "visible loop seam"); }
                if time > 0.0 {
                    println!("{} at {time}s changed {changed} pixels", SCENES[crate::FIRST_ART + i].0);
                    assert!(changed > 3000);
                }
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_journey() -> Result<()> { render_scene_preview(crate::FIRST_ART + 2) }

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_quest() -> Result<()> {
    let scene = SCENES.iter().position(|s| s.0 == "Pixel Quest").unwrap();
    render_scene_preview(scene)
}

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_sunny() -> Result<()> { render_scene_preview(crate::FIRST_ART) }

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_blockbound() -> Result<()> { render_scene_preview(SCENES.len() - 2) }

#[test]
#[ignore = "Manual preview requires FFmpeg"]
fn render_pursuit() -> Result<()> { render_scene_preview(SCENES.len() - 1) }

#[cfg(test)]
fn render_scene_preview(scene: usize) -> Result<()> {
    use std::io::Write;
    let gpu = Gpu::new(D3D11_CREATE_DEVICE_FLAG(0))?;
    let quest = SCENES[scene].0 == "Pixel Quest";
    let i = scene.saturating_sub(crate::FIRST_ART);
    let blocks = SCENES[scene].0 == "Blockbound";
    let pursuit = SCENES[scene].0 == "Midnight Pursuit";
    let ship = SCENES[scene].0 == "Thousand Sunny";
    let full = std::env::var_os(if ship { "FULL_SUNNY" } else { "FULL_JOURNEY" }).is_some();
    let times = if pursuit { (0..480).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if blocks { (0..960).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if quest { (0..384).map(|n| n as f32 / 24.).collect::<Vec<_>>() } else if ship && !full {
        vec![0.,1.2,2.5,3.5,4.5,5.7,6.18,6.55,7.15,8.4,11.,13.,15.,17.,19.,21.,23.,25.,27.,29.,31.,33.,35.,37.,39.96]
    } else if full { (0..if ship {960} else {1800}).map(|n| n as f32 / 24.).collect::<Vec<_>>() }
        else { vec![0., 12.8, 23., 28.5, 29., 29.25, 29.5, 30., 34., 36., 43., 50., 52., 56.5, 57.5, 57.9, 58.3, 58.65, 59., 74.96] };
    let (w,h) = if quest { (1440,810) } else if ship {(1672,942)} else {(1280,720)};
    let dimensions = format!("{w}x{h}");
    let mut video = std::process::Command::new("ffmpeg")
        .args(["-loglevel","error","-y","-f","rawvideo","-pix_fmt","rgba","-s",&dimensions,"-r","24","-i","-",
            "-pix_fmt","yuv420p","-crf","16","-preset","veryfast","-movflags","+faststart",
            if quest { "Pixel-Quest.mp4" } else if blocks { "Blockbound.mp4" } else if pursuit { "Midnight-Pursuit.mp4" }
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
