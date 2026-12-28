//! Films the window without showing it: cargo test film -- --ignored. Every frame is one sixtieth of a second.
use super::*;
use std::io::Write;

/// What is in the window: size and pixels.
fn grab(app: &App) -> Result<(u32, u32, Vec<u8>)> {
    unsafe {
        let shown: ID3D11Texture2D = match &app.mover {
            Some(m) => m.swap.GetBuffer(0)?,
            None => app.swap.GetBuffer(0)?,
        };
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        shown.GetDesc(&mut desc);
        let copy = D3D11_TEXTURE2D_DESC {
            Usage: D3D11_USAGE_STAGING, BindFlags: 0, MiscFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..desc
        };
        let mut texture = None;
        app.gpu.device.CreateTexture2D(&copy, None, Some(&mut texture))?;
        let texture = texture.unwrap();
        app.gpu.context.CopyResource(&texture, &shown);
        let mut map = D3D11_MAPPED_SUBRESOURCE::default();
        app.gpu.context.Map(&texture, 0, D3D11_MAP_READ, 0, Some(&mut map))?;
        let mut rgb = Vec::with_capacity((desc.Width * desc.Height * 3) as usize);
        for y in 0..desc.Height {
            let row = std::slice::from_raw_parts((map.pData as *const u8).add((y * map.RowPitch) as usize), desc.Width as usize * 4);
            rgb.extend(row.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]));
        }
        app.gpu.context.Unmap(&texture, 0);
        Ok((desc.Width, desc.Height, rgb))
    }
}

fn save(app: &App, path: &str) -> Result<()> {
    let (width, height, rgb) = grab(app)?;
    let file = std::fs::File::create(path).map_err(|_| E_FAIL)?;
    let mut encoder = png::Encoder::new(file, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.write_header().and_then(|mut w| w.write_image_data(&rgb)).map_err(|_| E_FAIL.into())
}

fn window(width: i32, height: i32) -> Result<HWND> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        CreateWindowExW(WS_EX_NOACTIVATE, w!("STATIC"), w!("film"), WS_POPUP, 0, 0, width, height, None, None, None, None)
    }
}

fn encoder(path: &str, width: u32, height: u32) -> std::process::Child {
    std::process::Command::new("ffmpeg")
        .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb24", "-framerate", "60"])
        .args(["-video_size", &format!("{width}x{height}"), "-i", "-", "-vf", "crop=trunc(iw/2)*2:trunc(ih/2)*2"])
        .args(["-c:v", "libx264", "-crf", "17", "-preset", "fast", "-pix_fmt", "yuv420p", "-movflags", "+faststart", path])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("ffmpeg")
}

/// What is in the window, with the mouse pointer.
fn with_pointer(app: &App) -> Result<(u32, u32, Vec<u8>)> {
    let (w, h, mut rgb) = grab(app)?;
    let Some(p) = app.input.mouse else { return Ok((w, h, rgb)) };
    let scale = unsafe { GetDpiForWindow(app.mover.as_ref().map_or(app.hwnd, |m| m.hwnd)) } as f32 / 96.0;
    const ARROW: [Point; 7] = [(0.0, 0.0), (0.0, 17.0), (4.0, 13.4), (6.8, 19.6), (9.6, 18.4), (6.9, 12.4), (12.2, 12.0)];
    let (x0, y0) = ((p.0 * scale) as i32, (p.1 * scale) as i32);
    let k = scale * 1.35;
    for y in -3..(23.0 * k) as i32 {
        for x in -3..(16.0 * k) as i32 {
            let (px, py) = (x as f32 / k, y as f32 / k);
            let (mut inside, mut near) = (false, f32::MAX);
            for i in 0..ARROW.len() {
                let (a, b) = (ARROW[i], ARROW[(i + 1) % ARROW.len()]);
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let t = (((px - a.0) * dx + (py - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                near = near.min((px - a.0 - dx * t).hypot(py - a.1 - dy * t));
                if (a.1 > py) != (b.1 > py) && px < (b.0 - a.0) * (py - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            let d = if inside { -near } else { near };
            let (cover, white) = (((1.2 - d) * k).clamp(0.0, 1.0), (-d * k).clamp(0.0, 1.0));
            let (x, y) = (x0 + x, y0 + y);
            if cover > 0.0 && x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                let at = (y as u32 * w + x as u32) as usize * 3;
                for c in &mut rgb[at..at + 3] {
                    *c = (*c as f32 * (1.0 - cover) + 255.0 * white * cover) as u8;
                }
            }
        }
    }
    Ok((w, h, rgb))
}

fn run_mover(app: &mut App, frames: usize, record: bool, video: &mut Option<std::process::Child>, folder: &str) -> Result<()> {
    for _ in 0..frames {
        app.draw_mover()?;
        if !record {
            std::thread::sleep(Duration::from_millis(4)); // the widgets are painted meanwhile
            continue;
        }
        let (w, h, rgb) = with_pointer(app)?;
        let video = video.get_or_insert_with(|| encoder(&format!("{folder}/mover.mp4"), w, h));
        video.stdin.as_mut().unwrap().write_all(&rgb).map_err(|_| E_FAIL)?;
    }
    Ok(())
}

/// SAGE_FILM: a folder, and what to do in it. Lines of `wait N`, `move X Y N`, `click X Y`, `wheel N`, `key N`, `shot NAME`.
#[test]
#[ignore = "only for looking at the window"]
fn film() -> Result<()> {
    let folder = std::env::var("SAGE_FILM").expect("SAGE_FILM");
    let script = std::fs::read_to_string(format!("{folder}/script.txt")).expect("script.txt");
    let mut lines = script.lines();
    let first: Vec<i32> = lines.next().unwrap().split(' ').map(|n| n.parse().unwrap()).collect();
    let hwnd = window(first[0], first[1])?;
    let began = Instant::now();
    let mut app = App::new(hwnd)?;
    app.filmed = true;
    app.settings.scene = first[2] as usize;
    app.settings.clock = 1;
    app.motion.still = first[3] == 0;
    (app.scene, app.before, app.accent) = (first[2] as usize, first[2] as usize, frame::accent(first[2] as usize));
    app.running = true;
    // Makes a video of it, if wanted
    let mut video = (first[4] != 0).then(|| encoder(&format!("{folder}/film.mp4"), first[0] as u32, first[1] as u32));
    let mut moving = None;
    let mut pipe = video.as_mut().and_then(|v| v.stdin.take());
    while app.ready.iter().any(|r| !r.load(Relaxed)) {
        std::thread::sleep(Duration::from_millis(5));
    }
    println!("every scene ready after {} ms", began.elapsed().as_millis());
    let (mut count, mut times) = (0, Vec::new());
    let mut run = |app: &mut App, n: usize| -> Result<()> {
        for _ in 0..n {
            let start = Instant::now();
            app.frame()?;
            times.push((start.elapsed().as_secs_f32() * 1000.0, count));
            if let Some(pipe) = &mut pipe {
                pipe.write_all(&with_pointer(app)?.2).map_err(|_| E_FAIL)?;
            }
            count += 1;
        }
        Ok(())
    };
    for line in lines.filter(|l| !l.is_empty()) {
        let mut words = line.split(' ');
        let what = words.next().unwrap();
        let rest: Vec<&str> = words.collect();
        let n = |i: usize| rest[i].parse::<f32>().unwrap();
        app.touched();
        match what {
            "wait" => run(&mut app, n(0) as usize)?,
            "move" => {
                let (from, to) = (app.input.mouse.unwrap_or((n(0), n(1))), (n(0), n(1)));
                for i in 1..=n(2) as usize {
                    let t = i as f32 / n(2);
                    let t = t * t * (3.0 - 2.0 * t);
                    app.input.mouse = Some((mix(from.0, to.0, t), mix(from.1, to.1, t)));
                    run(&mut app, 1)?;
                }
            }
            "click" => {
                let p = (n(0), n(1));
                (app.input.mouse, app.input.press, app.input.focus) = (Some(p), Some(p), None);
                run(&mut app, 5)?;
                app.input.click = app.input.press.take().map(|down| (down, p));
                run(&mut app, 1)?;
            }
            // Holds the button from X Y to X Y for N frames, and lets go; `hold` keeps it
            "pull" | "hold" => {
                let (from, to) = ((n(0), n(1)), (n(2), n(3)));
                (app.input.mouse, app.input.press, app.input.focus) = (Some(from), Some(from), None);
                run(&mut app, 2)?;
                for i in 1..=n(4) as usize {
                    let t = i as f32 / n(4);
                    let t = t * t * (3.0 - 2.0 * t);
                    app.input.mouse = Some((mix(from.0, to.0, t), mix(from.1, to.1, t)));
                    app.touched();
                    run(&mut app, 1)?;
                }
                if what == "pull" {
                    app.input.click = app.input.press.take().map(|down| (down, to));
                    run(&mut app, 1)?;
                }
            }
            "let" => {
                app.input.click = app.input.press.take().zip(app.input.mouse);
                run(&mut app, 1)?;
            }
            "icons" => app.bench.example_icons(),
            "undo" => app.step_back(false),
            "redo" => app.step_back(true),
            "where" => {
                let scene = app.scene;
                println!("{:?}", app.stage.areas().iter().map(|a| (widgets::KINDS[a.0].0, a.1.map(|v| (v / 1.25) as i32), app.settings.sizes[a.0][scene])).collect::<Vec<_>>());
            }
            // As if the wallpapers took this many frames to prepare
            "load" => {
                let ready = std::mem::replace(&mut app.ready, std::sync::Arc::new(std::array::from_fn(|_| std::sync::atomic::AtomicBool::new(false))));
                run(&mut app, n(0) as usize)?;
                app.ready = ready;
            }
            // The screen for moving the widgets, without showing it, and a drag from X Y to X Y in its units
            "mover" => {
                if app.mover.is_none() {
                    app.mover = Some(mover::Mover::new(&app.gpu, &app.dc, app.hwnd, &app.settings)?);
                }
                run_mover(&mut app, n(0) as usize, first[4] != 0, &mut moving, &folder)?;
            }
            // Takes hold at X Y and lets go at X Y after N frames
            "drag" => {
                let (from, to) = ((n(0), n(1)), (n(2), n(3)));
                app.drag(from, Some(true));
                for i in 1..=n(4) as usize {
                    let t = i as f32 / n(4);
                    let t = t * t * (3.0 - 2.0 * t);
                    let p = (mix(from.0, to.0, t), mix(from.1, to.1, t));
                    app.input.mouse = Some(p);
                    app.drag(p, None);
                    run_mover(&mut app, 1, first[4] != 0, &mut moving, &folder)?;
                }
            }
            // The pointer goes to X Y in N frames, with nothing held
            "over" => {
                let from = app.input.mouse.unwrap_or((n(0), n(1)));
                for i in 1..=n(2) as usize {
                    let t = i as f32 / n(2);
                    let t = t * t * (3.0 - 2.0 * t);
                    app.input.mouse = Some((mix(from.0, n(0), t), mix(from.1, n(1), t)));
                    run_mover(&mut app, 1, first[4] != 0, &mut moving, &folder)?;
                }
            }
            "drop" => app.drag((n(0), n(1)), Some(false)),
            "saved" => {
                app.close_mover(false);
                println!("spots after cancel: {:?}", app.settings.spots.map(|k| k[app.scene]));
            }
            "tab" => app.press_tab(n(0) as usize),
            // What a search found: "new", "same", "failed" or "never"
            "news" => {
                let own = update::own();
                let latest = if rest[0] == "new" { [own[0], own[1], own[2] + 1] } else { own };
                let tried = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() - 7300;
                app.news.known = update::Known {
                    tried: if rest[0] == "never" { 0 } else { tried }, worked: rest[0] != "failed", latest: Some(latest), told: None,
                };
            }
            // Something in the notes, tasks and so on
            "desk" => crate::desk::change(|d| *d = crate::desk::Desk::example(crate::desk::today())),
            // Turns widgets on, or picks one
            "on" => rest.iter().for_each(|k| app.change((shell::ID_KIND + k.parse::<u32>().unwrap()) | shell::SET_ON)),
            "pick" => app.pick(n(0) as usize),
            "look" => app.choose_look(n(0) as usize),
            // One letter every N frames
            "type" => for c in rest[1..].join(" ").encode_utf16() {
                app.write_char(c);
                run(&mut app, n(0) as usize)?;
            },
            // The table of a newer version, as if it had been fetched
            "table" => {
                let new = app.newer();
                app.news.table = Some((new, update::table(None).map(|t| update::Table { old: t.new.clone(), new: update::name(new.unwrap()), ..t })));
            }
            "getting" => app.example_getting(rest[0], rest.get(1).map_or(0, |n| n.parse().unwrap())),
            "off" => app.running = false,
            "paused" => app.settings.paused = true,
            "spot" => app.settings.spots[0][app.scene] = Some((5000, 5000)),
            "wheel" => app.scroll_by(n(0)),
            "key" => {
                app.key(VIRTUAL_KEY(n(0) as u16));
                run(&mut app, 1)?;
            }
            "shot" => save(&app, &format!("{folder}/{}.png", rest[0]))?,
            _ => panic!("{line}"),
        }
    }
    drop(pipe);
    if let Some(mut video) = moving.take() {
        drop(video.stdin.take());
        let _ = video.wait();
    }
    if let Some(mut video) = video {
        let _ = video.wait();
    }
    times.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{count} frames, slowest (ms, frame): {:.1?}", &times[..times.len().min(8)]);
    println!("median {:.2} ms", times[times.len() / 2].0);
    unsafe { DestroyWindow(hwnd) }
}

impl App {
    fn press_tab(&mut self, tab: usize) {
        self.show_tab([Tab::Scenes, Tab::Widgets, Tab::Updates][tab]);
    }
}

/// Whether every frame reaches the screen in time. Shows a window for a few seconds.
#[test]
#[ignore = "shows a window"]
fn pace() -> Result<()> {
    let hwnd = window(1525, 988)?;
    let mut app = App::new(hwnd)?;
    app.running = true;
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        // Windows takes less care of a window behind others
        SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE)?;
    }
    let start = Instant::now();
    let (mut last, mut gaps, mut work) = (Instant::now(), Vec::new(), Vec::new());
    let mut step = 0;
    // Without this part of the page, to find out what it costs
    let without = std::env::var("SAGE_WITHOUT").unwrap_or_default();
    app.bench.without = without.bytes().next().unwrap_or(0);
    while start.elapsed().as_secs_f32() < 8.5 {
        unsafe {
            WaitForSingleObject(app.vsync, 100);
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        let t = start.elapsed().as_secs_f32();
        app.touched();
        app.input.mouse = Some((600.0 + 500.0 * (t * 1.7).sin(), 560.0 + 60.0 * (t * 2.3).sin()));
        // Down, up, another wallpaper, the clocks, and back
        let plan: [(f32, &dyn Fn(&mut App)); 7] = [
            (2.0, &|a| a.scroll_by(700.0)), (3.0, &|a| a.scroll_by(900.0)), (4.0, &|a| a.scroll_by(-9999.0)),
            (5.0, &|a| a.input.click = Some(((420.0, 520.0), (420.0, 520.0)))),
            (6.0, &|a| a.press_tab(1)),
            (7.0, &|a| a.press_tab(0)),
            (7.6, &|a| a.input.click = Some(((760.0, 520.0), (760.0, 520.0)))),
        ];
        if let Some((_, act)) = plan.get(step).filter(|p| t >= p.0) {
            act(&mut app);
            step += 1;
        }
        let begin = Instant::now();
        app.frame()?;
        work.push(begin.elapsed().as_secs_f32() * 1000.0);
        if t > 1.0 {
            gaps.push(((last.elapsed().as_secs_f32()) * 1000.0, t));
        }
        last = Instant::now();
    }
    let normal = { let mut g: Vec<f32> = gaps.iter().map(|g| g.0).collect(); g.sort_by(f32::total_cmp); g[g.len() / 2] };
    let late: Vec<_> = gaps.iter().filter(|g| g.0 > normal * 1.5).collect();
    println!("late (second, ms): {}", late.iter().map(|g| format!("{:.2}:{:.0}", g.1, g.0)).collect::<Vec<_>>().join(" "));
    work.sort_by(f32::total_cmp);
    println!("{} frames, one every {normal:.2} ms; {} late ({:.0}%), longest {:.1}", gaps.len(), late.len(), 100.0 * late.len() as f32 / gaps.len() as f32, gaps.iter().map(|g| g.0).fold(0.0, f32::max));
    println!("pictures {} times slower, frame {:.4}", app.effort.slower, app.effort.frame);
    println!("work: median {:.2}, 99% under {:.2} ms", work[work.len() / 2], work[work.len() * 99 / 100]);
    unsafe { DestroyWindow(hwnd) }
}

/// Whenever it comes after a change of page, one click on the settings opens them.
#[test]
fn one_click_opens_settings() -> Result<()> {
    let hwnd = window(1200, 800)?;
    let mut app = App::new(hwnd)?;
    app.filmed = true;
    app.running = true;
    let at = |tab: usize| ([(884.0, 555.0), (789.0, 555.0), (620.0, 555.0)][tab], tab);
    let mut missed = Vec::new();
    for ((spot, tab), from) in [(at(0), 1), (at(1), 0), (at(2), 0), (at(0), 2)] {
        for wait in [0, 2, 7, 14] {
            app.press_tab(from);
            app.input.mouse = None;
            (0..45).try_for_each(|_| app.frame())?;
            app.press_tab(tab);
            (0..wait).try_for_each(|_| app.frame())?;
            app.input.mouse = Some(spot);
            app.input.click = Some((spot, spot));
            app.frame()?;
            if !app.dock.settings_open() {
                missed.push((from, tab, wait));
            }
            app.dock.close();
        }
    }
    assert!(missed.is_empty(), "missed (from, to, frames): {missed:?}");
    unsafe { DestroyWindow(hwnd) }
}
