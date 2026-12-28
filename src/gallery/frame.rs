//! One picture of the window: what is where, how it moves, and in which order it is drawn.
use super::panel::Bench;
use super::*;
use crate::gfx::{Look, MOVING};

/// The size of the picture that the soft glow comes from.
pub const GLOW: (u32, u32) = (32, 18);
pub const MIST: (u32, u32) = (128, 72);
/// The window's own buttons, at the top right.
pub const BUTTON: Point = (46.0, 34.0);
const BACK: u32 = 0x090B10;
const LABEL_GAP: f32 = 12.0;
/// How wide the panel for one widget is.
pub const ROWS: f32 = 288.0;
/// Where the large view begins to melt into the glow.
const MELT: f32 = 0.60;

/// A picture on its way to the screen, in pixels.
pub struct Piece {
    pub panel: Panel,
    pub view: ID3D11ShaderResourceView,
    pub margin: f32,
    /// Drawn only between these two, from left to right.
    pub sides: Option<(f32, f32)>,
}

/// The colour of buttons and marks while a wallpaper is on.
pub fn accent(scene: usize) -> u32 {
    let rgb = match SCENES[scene].0 {
        "Silk" => 0xFF9FB4,
        "Galaxy" => 0xB3A6FF,
        "Snowfall" => 0xA9CBFF,
        "Sakura" => 0xFF8DBB,
        "Reef" => 0x5FE0DC,
        "Sky Isles" => 0x8FD2FF,
        _ => clock::accent(scene),
    };
    // Bright enough for dark letters on top
    (0..12).fold(rgb, |c, _| if light(c) < 0.36 { blend(c, 0xFFFFFF, 0.08) } else { c })
}

fn lerp(a: D2D_RECT_F, b: D2D_RECT_F, t: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: mix(a.left, b.left, t), top: mix(a.top, b.top, t),
        right: mix(a.right, b.right, t), bottom: mix(a.bottom, b.bottom, t),
    }
}

impl App {
    pub fn frame(&mut self) -> Result<()> {
        if self.mover.is_some() {
            return self.draw_mover(); // it covers this window
        }
        let result = self.draw_frame();
        // Cleared even after an error, so that one click is never acted on twice.
        self.after_writing();
        self.input.click = None;
        self.input.activate = false;
        if std::mem::take(&mut self.place_clock) {
            self.open_mover();
        }
        result
    }

    fn draw_frame(&mut self) -> Result<()> {
        if self.hand.is_none() && Instant::now() >= self.next_query {
            self.query();
        }
        unsafe {
            let dpi = GetDpiForWindow(self.hwnd) as f32;
            let unit = dpi / 96.0;
            let mut client = RECT::default();
            GetClientRect(self.hwnd, &mut client)?;
            if client.right == 0 || client.bottom == 0 {
                return Ok(());
            }
            let (width, height) = (client.right as f32, client.bottom as f32);

            let quick = self.wait() == 0;
            let now = Instant::now();
            let passed = if self.filmed { 1.0 / 60.0 } else { (now - self.last_frame).as_secs_f32() };
            self.last_frame = now;
            self.period = mix(self.period, passed.min(0.05), 0.1);
            if quick && self.motion.moving && passed < 0.25 {
                self.effort.frame = mix(self.effort.frame, passed, 0.08);
            }
            self.wall += passed.min(0.25);
            self.motion.dt = passed.min(0.1); // on time even if frames are late, but after a hiccup things go on from where they were
            self.motion.moving = false;
            // Wallpapers move only while this window is the one in use.
            let active = cfg!(test) || GetForegroundWindow() == self.hwnd;
            if active {
                self.clock += passed.min(0.25);
            }

            self.follow_getting();
            self.follow_scene();
            self.gpu.context.ClearState();
            self.draw_scenes(active, client.right as u32, width / unit, height / unit)?;

            // The controls decide where the pictures go, but are drawn on top of them.
            let list = self.dc.CreateCommandList()?;
            self.dc.SetTarget(&list);
            self.dc.SetDpi(96.0, 96.0);
            self.dc.BeginDraw();
            self.layout(width / unit, height / unit, unit);
            MOVING.store(self.motion.moving, Relaxed);
            self.dc.EndDraw(None, None)?;
            self.dc.SetTarget(None);
            list.Close()?;

            let texture: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            let mut target = None;
            self.gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
            let target = target.unwrap();
            let base = color(BACK, 1.0);
            let whole = |size: (f32, f32)| Panel {
                bounds: [0.0, 0.0, size.0, size.1],
                ring: [base.r, base.g, base.b, 0.0],
                unit, alpha: 1.0,
                ..Panel::default()
            };
            if !self.misty {
                self.misty = true;
                self.gpu.draw_panel(&self.look, Look::Mist, &self.mist.target, &self.glow.view, &whole((MIST.0 as f32, MIST.1 as f32)), 0.0);
            }
            self.gpu.draw_panel(&self.look, Look::Ambient, &target, &self.mist.view, &whole((width, height)), 0.0);
            for p in self.panels.iter().chain(&self.on_top) {
                if p.sides.is_some() {
                    self.gpu.only_between(&self.look, p.sides);
                }
                self.gpu.draw_panel(&self.look, Look::Panel, &target, &p.view, &p.panel, p.margin);
                if p.sides.is_some() {
                    self.gpu.only_between(&self.look, None);
                }
            }
            if let Some(sign) = &self.emblem {
                self.gpu.draw_panel(&self.look, Look::Emblem, &target, &self.glow.view, sign, 60.0 * unit);
            }
            self.draw_widgets(&target, unit)?;
            self.gpu.context.ClearState();

            let target = self.window_target(&self.swap, 96.0)?;
            self.dc.SetTarget(&target);
            self.dc.BeginDraw();
            self.dc.SetTransform(&Matrix3x2 { M11: unit, M12: 0.0, M21: 0.0, M22: unit, M31: 0.0, M32: 0.0 });
            self.dc.DrawImage(&list, None, None, D2D1_INTERPOLATION_MODE_LINEAR, D2D1_COMPOSITE_MODE_SOURCE_OVER);
            self.dc.SetTransform(&Matrix3x2 { M11: 1.0, M12: 0.0, M21: 0.0, M22: 1.0, M31: 0.0, M32: 0.0 });
            self.dc.SetTarget(None);
            self.dc.EndDraw(None, None)?;
            if self.filmed {
                return Ok(());
            }
            self.swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }

    /// The widgets, over the pictures that were just drawn.
    fn draw_widgets(&mut self, target: &ID3D11RenderTargetView, _unit: f32) -> Result<()> {
        let now = clock::Now::get(&self.settings);
        for show in [&mut self.front, &mut self.stage] {
            show.still = self.motion.still;
            show.step(self.motion.dt);
        }
        unsafe { self.gpu.context.OMSetRenderTargets(Some(&[Some(target.clone())]), None) };
        if let Some((middle, alpha)) = self.front_at {
            self.front.draw(&self.gpu, self.scene, &now, Lens { only: Some((widgets::CLOCK, middle)), alpha, ..Lens::default() });
        }
        if let Some((corner, alpha)) = self.stage_at {
            self.stage.draw(&self.gpu, self.scene, &now, Lens { corner, alpha, ..Lens::default() });
        }
        Ok(())
    }

    /// Starts the change to another wallpaper, wherever it was chosen.
    fn follow_scene(&mut self) {
        let scene = self.settings.scene;
        if scene != self.scene {
            (self.before, self.scene) = (self.scene, scene);
            self.bench.forget();
            self.renamed = Spring::new(0.0);
            self.growing = Some(Growing { from: self.origin.take(), at: Spring::new(0.0) });
            if let Some(h) = &mut self.hero {
                if h.scenes[0].is_some() {
                    h.faces.swap(0, 2);
                    h.scenes.swap(0, 2);
                }
                (h.scenes[0], h.scenes[1], h.strip) = (None, None, 0);
            }
        }
        self.origin = None;
        let goal = accent(scene);
        let part = |s: u32| (goal >> s & 255) as f32;
        let now = [16, 8, 0].map(|s| self.motion.ease(key("accent", s as usize), part(s) / 255.0, 6.0));
        self.accent = now.iter().fold(0, |c, v| c << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32);
    }

    /// How many cards are beside each other, and how wide each is.
    fn columns(width: f32) -> (usize, f32) {
        let inner = width - 2.0 * PAD;
        let least = if inner < 900.0 { 200.0 } else { 225.0 };
        let columns = (((inner + GAP) / (least + GAP)) as usize).clamp(1, 5);
        (columns, (inner - GAP * (columns - 1) as f32) / columns as f32)
    }

    /// The height of the large view, and the rows of the scene that fit in it.
    /// `open` is 1 on the page about updates, which it fills.
    fn hero_shape(width: f32, height: f32, open: f32) -> (f32, [f32; 2]) {
        // Large, but the first cards and their names stay in sight above the dock
        let card = Self::columns(width).1 * 9.0 / 16.0;
        let room = Self::dock_top(height) - shelf::HIGH - card - LABEL;
        let tall = (width * 0.46).min(height * 0.585).min(room).max(240.0);
        #[cfg(test)]
        let tall = if std::env::var("SAGE_WITHOUT").is_ok_and(|w| w == "h") { (width * 0.40).min(height * 0.54).max(236.0) } else { tall };
        let tall = mix(tall, (height + 30.0).min(width * 9.0 / 16.0).max(tall), open);
        let span = (tall / (width * 9.0 / 16.0)).min(1.0);
        let top = (1.0 - span) * 0.42;
        (tall, [top, top + span])
    }

    /// Draws the scenes that can be seen: a few at a time while something moves, so that it never waits for them.
    fn draw_scenes(&mut self, active: bool, pixels: u32, width: f32, height: f32) -> Result<()> {
        let fast = self.wait() == 0;
        self.effort.follow(self.wall);
        let seconds = self.effort.seconds();
        let most = if self.effort.slower > 1.0 { 12.0 } else { 4.0 }; // into how many parts a large picture is cut
        let size = if self.effort.small { (640, 360) } else if pixels <= 1000 { (960, 540) } else { (1280, 720) };
        let new = self.hero.as_ref().map_or(true, |h| h.size != size);
        if new {
            let face = || surface(&self.gpu, size, DXGI_FORMAT_B8G8R8A8_UNORM);
            self.hero = Some(Hero { size, faces: [face()?, face()?, face()?], scenes: [None; 3], strip: 0, parts: 1, rows: [0.0, 1.0], time: 0.0, made: -1.0 });
            self.growing = None;
        }
        let scene = self.scene;
        let at = |name| self.motion.springs.get(&key(name, 0)).map_or(0.0, |p| p.at.clamp(0.0, 1.0));
        let (_, rows) = Self::hero_shape(width, height, at("open"));
        // All of it while it grows, as the card shows all of it
        let whole = self.growing.is_some() || self.tab != Tab::Scenes || at("page") > 0.0 || at("open") > 0.0;
        let rows = if whole { [0.0, 1.0] } else { [(rows[0] - 0.05).max(0.0), (rows[1] + 0.05).min(1.0)] };
        let hero = self.hero.as_mut().unwrap();
        let wanted = self.ready[scene].load(Relaxed)
            && (hero.strip > 0 || hero.scenes[0] != Some(scene) || (active && self.wall - hero.made >= seconds - 0.004));
        // A card with much to do draws no new pictures while the page moves
        let gliding = self.effort.slower > 1.0 && ((self.scroll.at - self.scroll_to).abs() > 1.0 || self.tab_age < 0.5);
        let mut finished = false;
        if wanted && !(gliding && hero.scenes[0] == Some(scene)) {
            if hero.strip == 0 {
                (hero.time, hero.made, hero.rows) = (self.clock, self.wall, rows);
                hero.parts = if fast && !new { (seconds / self.period.max(0.001)).round().clamp(1.0, most) as u32 } else { 1 };
            }
            let (top, tall) = (hero.rows[0] * size.1 as f32, (hero.rows[1] - hero.rows[0]) * size.1 as f32);
            let row = |part: u32| (top + tall * part as f32 / hero.parts as f32).round() as i32;
            let area = RECT { left: 0, top: row(hero.strip), right: size.0 as i32, bottom: row(hero.strip + 1) };
            self.effort.timer.begin(&self.gpu.context);
            self.gpu.draw_rows(&hero.faces[1].target, size, scene, hero.time, Some((&self.look.strips, area)))?;
            self.effort.timer.end(&self.gpu.context);
            hero.strip += 1;
            if hero.strip >= hero.parts {
                hero.faces.swap(0, 1);
                (hero.scenes[0], hero.strip, finished) = (Some(scene), 0, true);
            }
        }
        if finished {
            // Mixes the new picture into the glow
            let since = self.glowed.map(|t| self.wall - t);
            let some = Panel {
                bounds: [0.0, 0.0, GLOW.0 as f32, GLOW.1 as f32],
                unit: 1.0,
                alpha: since.map_or(1.0, |s| 1.0 - (-s * 3.0).exp()),
                ..Panel::default()
            };
            self.gpu.draw_panel(&self.look, Look::Soften, &self.glow.target, &hero.faces[0].view, &some, 0.0);
            self.glowed = Some(self.wall);
            self.misty = false;
        }

        // The cards, those that waited longest first
        let mut due: Vec<usize> = (0..SCENES.len())
            .filter(|&i| self.visible >> i & 1 != 0 && self.ready[i].load(Relaxed))
            .filter(|&i| self.drawn[i].map_or(true, |t| active && !gliding && self.wall - t >= seconds - 0.004))
            .collect();
        due.sort_by(|&a, &b| self.drawn[a].unwrap_or(-1.0).total_cmp(&self.drawn[b].unwrap_or(-1.0)));
        if !fast || due.len() < 2 {
            // Time to get one ready that will only be seen after scrolling
            due.extend((0..SCENES.len()).find(|&i| self.drawn[i].is_none() && self.ready[i].load(Relaxed) && !due.contains(&i)));
        }
        let at_once = if self.effort.slower > 1.0 { 1 } else if fast { 3 } else { SCENES.len() };
        for i in due.into_iter().take(at_once) {
            self.effort.timer.begin(&self.gpu.context);
            self.gpu.draw_scene(&self.thumbs[i].target, THUMB, i, self.clock)?;
            self.effort.timer.end(&self.gpu.context);
            self.drawn[i] = Some(self.wall);
        }
        Ok(())
    }

    fn layout(&mut self, width: f32, height: f32, unit: f32) {
        self.widgets = 0;
        (self.pointer, self.beam) = (false, false);
        self.visible = 0;
        self.veil = 1.0;
        self.dock_shield();
        self.panels.clear();
        self.on_top = None;
        self.tab_age += self.motion.dt;
        let scroll = self.motion.go(&mut self.scroll, self.scroll_to, 22.0, 0.08);
        let view = rect(0.0, TOP, width, height - TOP);

        self.news.since += self.motion.dt;
        let tools = self.motion.springs.get(&key("page", 0)).map_or(0.0, |s| s.at);
        self.top_strip(width, tools);
        let open = self.motion.ease(key("open", 0), (self.tab == Tab::Updates) as u8 as f32, 14.0).clamp(0.0, 1.0);
        let (tall, rows) = Self::hero_shape(width, height, open);
        // From the large view to a small screen beside the switches, and back
        let page = self.motion.ease(key("page", 0), (self.tab == Tab::Widgets) as u8 as f32, 15.0).clamp(0.0, 1.0);
        let fold = self.motion.ease(key("fold", 0), self.bench.folded as u8 as f32, 13.0).clamp(0.0, 1.0);
        let bench = |folded: bool| Bench::new(width, Self::dock_top(height), folded);
        let bench = Bench::between(bench(false), bench(true), fold);
        let grown = self.hero_view(width, tall, rows, scroll, unit, page, bench.screen);

        let dock_top = Self::dock_top(height);
        self.clip = Some(view);
        // The words of one page are gone before those of the other come
        self.hero_words(width, tall, scroll, (1.0 - (page + open) * 3.2).max(0.0));
        if self.tab != Tab::Widgets {
            // Gone before the small screen begins to grow
            self.stage_at = self.stage_at.map(|(at, _)| (at, (page * 12.0 - 11.0).max(0.0))).filter(|s| s.1 > 0.0);
        }
        let tall = match self.tab {
            Tab::Widgets => self.widget_page(&bench, page, unit, fold),
            Tab::Scenes => tall + self.shelves(width, tall - scroll, dock_top),
            Tab::Updates => tall,
        };
        if self.tab == Tab::Updates {
            (self.max_scroll, self.scroll_to, self.grid, self.reveal) = (0.0, 0.0, (0, 0, 1), false);
            self.update_page(width, dock_top, unit, ((open - 0.55) / 0.45).max(0.0));
        } else {
            self.card_grid(width, height, tall, scroll, dock_top, grown, unit, &bench);
        }
        self.clip = None;
        self.draw_dock(width, height);
    }

    /// The strip at the top, by which the window can be moved, and its own buttons.
    fn top_strip(&mut self, width: f32, page: f32) {
        self.stage_tools(width, page);
        self.text("SAGE", &self.fonts.strong, rect(PAD, 0.0, 120.0, TOP), TEXT);
        let zoomed = unsafe { IsZoomed(self.hwnd) }.as_bool();
        for i in 0..3 {
            let r = rect(width - (3 - i) as f32 * BUTTON.0, 0.0, BUTTON.0, BUTTON.1);
            let hover = self.motion.ease(key("caption", i), (self.caption == Some(i)) as u8 as f32, 20.0);
            self.fill(r, 0.0, if i == 2 { 0xC42B1C } else { 0xFFFFFF }, hover * if i == 2 { 1.0 } else { 0.14 });
            self.text(icon::WINDOW[if i == 1 && zoomed { 3 } else { i }], &self.fonts.small_icon, r, TEXT);
        }
    }

    /// The wallpaper that is on, large. Returns where the next one is while it grows into place.
    #[allow(clippy::too_many_arguments)]
    fn hero_view(&mut self, width: f32, tall: f32, rows: [f32; 2], scroll: f32, unit: f32, page: f32, screen: D2D_RECT_F) -> Option<D2D_RECT_F> {
        let place = lerp(rect(0.0, -scroll * 0.5, width, tall), screen, page);
        // The sign stands where the wallpaper will be, and grows into it as soon as that is ready
        let (mx, my) = ((place.left + place.right) / 2.0, (place.top + place.bottom) / 2.0);
        let tile = rect(mx - 62.0, my - 62.0, 124.0, 124.0);
        self.emblem = None;
        if !self.opened {
            self.motion.moving = true;
            if self.hero.as_ref().is_some_and(|h| h.scenes[0] == Some(self.scene)) {
                self.opened = true;
                self.growing = Some(Growing { from: Some(tile), at: Spring::new(0.0) });
                self.motion.springs.insert(key("hero", 0), Spring::new(1.0));
                self.motion.springs.insert(key("sign", 0), Spring::new(1.0));
            } else {
                self.sign(tile, unit, 1.0);
            }
        }
        let away = 1.0 - (scroll / tall * 0.9).clamp(0.0, mix(0.8, 1.0, page));
        let hero = self.hero.as_ref()?;
        let fresh = hero.scenes[0] == Some(self.scene);
        let views = [0, 2].map(|i| (hero.scenes[i].is_some()).then(|| hero.faces[i].view.clone()));
        let here = self.motion.ease(key("hero", 0), (fresh || views[1].is_some()) as u8 as f32, 12.0);
        let crop = [0.0, mix(rows[0], 0.0, page), 1.0, mix(rows[1], 1.0, page)];
        let open = self.motion.springs.get(&key("open", 0)).map_or(0.0, |s| s.at.clamp(0.0, 1.0));
        let (melt, round) = (mix(MELT, 1.0, page), 14.0 * unit * page);
        let large = Panel {
            uv: crop, shade: (1.0 - page) * (1.0 - 0.75 * open), dusk: open, melt, alpha: here * away, unit, radius: round, shadow: page, edge: page,
            fade: [-2.0, -1.0, 1e5, 2e5],
            ..Panel::default()
        };
        let around = if page > 0.0 { 48.0 * unit } else { 0.0 };
        let mut show = |r: D2D_RECT_F, panel: Panel, view: ID3D11ShaderResourceView, margin: f32| {
            let bounds = [r.left, r.top, r.right - r.left, r.bottom - r.top].map(|v| v * unit);
            self.panels.push(Piece { panel: Panel { bounds, ..panel }, view, margin, sides: None });
        };
        let [new, old] = views;
        let Some(growing) = &mut self.growing else {
            if let Some(view) = new {
                show(place, large, view, around);
            }
            return None;
        };
        if let Some(view) = old {
            show(place, large, view, around);
        }
        let small = self.drawn[self.scene].is_some().then(|| self.thumbs[self.scene].view.clone());
        let view = new.or(small)?; // not ready to be shown yet
        let t = self.motion.go(&mut growing.at, 1.0, 9.0, 0.002).clamp(0.0, 1.0);
        let mut r = place;
        let mut panel = Panel { alpha: t * away, ..large };
        if let Some(from) = growing.from {
            r = lerp(from, place, t);
            let whole = [0.0, 0.0, 1.0, 1.0];
            panel = Panel {
                uv: std::array::from_fn(|i| mix(whole[i], crop[i], t)),
                alpha: mix(1.0, large.alpha, t),
                radius: mix(if self.emblem_left() { 28.0 } else { 12.0 } * unit, round, t),
                melt: mix(1.0, melt, t),
                shade: t * (1.0 - page),
                shadow: mix(1.0, page, t),
                ..large
            };
        }
        let margin = 48.0 * unit * (1.0 - t).max((page > 0.0) as u8 as f32);
        let bounds = [r.left, r.top, r.right - r.left, r.bottom - r.top].map(|v| v * unit);
        self.on_top = Some(Piece { panel: Panel { bounds, ..panel }, view, margin, sides: None });
        let left = self.motion.ease(key("sign", 0), 0.0, 8.0);
        if left > 0.0 {
            self.sign(r, unit, left);
        }
        if t >= 1.0 && fresh {
            self.growing = None;
            if let Some(h) = &mut self.hero {
                h.scenes[2] = None;
            }
            return None;
        }
        Some(r)
    }

    /// Whether the sign has not faded away yet.
    fn emblem_left(&self) -> bool {
        self.motion.springs.get(&key("sign", 0)).is_some_and(|s| s.at > 0.0)
    }

    /// The app's sign in the colour of the wallpaper, here.
    fn sign(&mut self, r: D2D_RECT_F, unit: f32, alpha: f32) {
        let light = color(self.accent, 1.0);
        let rise = if self.motion.still { 1.0 } else { settle(self.wall / 0.9) };
        let wide = r.right - r.left;
        self.emblem = Some(Panel {
            bounds: [r.left, r.top, wide, r.bottom - r.top].map(|v| v * unit),
            uv: [if self.motion.still { 0.0 } else { self.wall }, rise, 0.0, 0.0],
            radius: 28.0 * unit * alpha,
            ring: [light.r, light.g, light.b, 0.0],
            shadow: alpha, edge: alpha, alpha, unit,
            ..Panel::default()
        });
    }

    /// The name on the large view, and the clock as it is on the desktop.
    fn hero_words(&mut self, width: f32, tall: f32, scroll: f32, there: f32) {
        let solid = there * (1.0 - scroll / (tall * 0.55)).clamp(0.0, 1.0);
        let y = tall - scroll;
        let renamed = self.motion.go(&mut self.renamed, 1.0, 9.0, 0.002);
        let start = if self.motion.still { 1.0 } else { settle((self.wall - 0.05) / 0.6) };

        // The clock, once the picture has nearly arrived
        let room = (tall - TOP - 40.0).min(width * 0.30);
        let scale = unsafe { GetDpiForWindow(self.hwnd) } as f32 / 96.0;
        self.front_at = None;
        let arrived = self.motion.ease(key("arrived", 0), self.opened as u8 as f32, 7.0);
        if renamed > 0.55 && there > 0.0 && arrived > 0.0 {
            let mut want = Want::new(&self.settings, 1.0, None);
            (want.shown, want.moved, want.unit) = (std::array::from_fn(|kind| kind == widgets::CLOCK && want.shown[kind]), false, 0.0);
            // A tall one gets smaller, so that all of it stays above the cards
            let most = (tall - TOP - 34.0) * scale;
            let fit = self.front.height(self.scene).map_or(f32::MAX, |h| most / h);
            want.unit = ((room * scale / 380.0).min(fit) * 64.0).floor() / 64.0;
            let _ = self.front.update(&self.gpu, &self.settings, want);
            self.motion.moving |= self.front.busy() || self.front.lively();
            let (wide, high) = self.front.areas().first().map_or((0.0, 0.0), |a| ((a.1[2] - a.1[0]) / scale, (a.1[3] - a.1[1]) / scale));
            let middle = (TOP + (tall - TOP) * 0.46).min(tall - 22.0 - high / 2.0);
            let middle = (width - PAD - (width * 0.17).max(wide / 2.0), middle - scroll * 0.75);
            let fits = high * scale <= most * 1.02 || self.front.height(self.scene).is_none();
            self.front_at = fits.then_some(((middle.0 * scale, middle.1 * scale), solid * arrived));
        }

        // A new version is offered below the name; in a narrow window the clock is there, and the mark on the tab has to do
        let offered = width > 780.0 && self.newer().is_some();
        let offer = self.motion.ease(key("offer", 0), offered as u8 as f32, 9.0);
        // The name: the old one leaves upwards as the new one comes
        for (scene, alpha, shift) in [(self.before, 1.0 - renamed * 2.0, -16.0 * renamed), (self.scene, renamed * 2.0 - 1.0, 16.0 * (1.0 - renamed))] {
            let alpha = if self.before == self.scene { (scene == self.scene) as u8 as f32 } else { alpha };
            if alpha > 0.0 {
                self.veil = alpha.min(1.0) * solid * start;
                let y = y - 48.0 * offer + shift + (1.0 - start) * 18.0;
                let (name, line) = (rect(PAD - 2.0, y - 108.0, width * 0.6, 60.0), rect(PAD, y - 52.0, width * 0.6, 22.0));
                // A soft edge, so that it can be read on snow and blossoms too
                let below = |r: D2D_RECT_F, by: f32| D2D_RECT_F { top: r.top + by, bottom: r.bottom + by, ..r };
                let veil = self.veil;
                self.veil *= 0.30;
                for by in [1.0, 2.5] {
                    self.text(SCENES[scene].0, &self.fonts.name, below(name, by), 0x000000);
                    self.text(shelf::POWER_LONG[shelf::effort(scene)], &self.fonts.strong, below(line, by * 0.6), 0x000000);
                }
                self.veil = veil;
                self.text(SCENES[scene].0, &self.fonts.name, name, TEXT);
                self.text(shelf::POWER_LONG[shelf::effort(scene)], &self.fonts.strong, line, blend(TEXT, self.accent, 0.25));
            }
            if self.before == self.scene {
                break;
            }
        }
        if there < 0.5 {
            self.veil = 1.0;
            return; // the buttons are not there to be clicked
        }
        self.veil = solid * start * offer;
        if offered && self.button(rect(PAD, y - 72.0, 158.0, 36.0), "Update available", icon::GET, true) {
            self.show_tab(Tab::Updates);
        }
        self.veil = 1.0;
    }

    /// One card per scene, or one per clock in front of the current scene.
    #[allow(clippy::too_many_arguments)]
    fn card_grid(&mut self, width: f32, height: f32, tall: f32, scroll: f32, bottom: f32, grown: Option<D2D_RECT_F>, unit: f32, bench: &Bench) {
        let clock_tab = self.tab == Tab::Widgets;
        let shelf = if clock_tab { Vec::new() } else { self.on_shelf() };
        let count = if clock_tab { self.looks() } else { shelf.len() };
        // The looks of a widget lie in one long row, which slides sideways
        let columns = if clock_tab { count.max(1) } else { Self::columns(width).0 };
        let card = if clock_tab { bench.image * 16.0 / 9.0 } else { Self::columns(width).1 };
        let gap = if clock_tab { bench.gap } else { GAP };
        let strip = clock_tab.then_some(bench.sides);
        let image = card * 9.0 / 16.0;
        let row = image + LABEL + LABEL_GAP;
        self.max_scroll = if clock_tab { 0.0 } else { (tall + row * count.div_ceil(columns) as f32 - bottom + 6.0).max(0.0) };
        let slid = if clock_tab { self.slide(bench, count, card) } else { 0.0 };
        let from = if clock_tab { bench.left - slid } else { PAD };
        self.scroll_to = self.scroll_to.min(self.max_scroll);
        self.grid = (self.widgets, count, columns);
        if clock_tab {
            self.draw_clocks(image);
        }

        // Brings what the keyboard reached into view
        if std::mem::take(&mut self.reveal) {
            match self.input.focus.map(|f| f.checked_sub(self.widgets)) {
                Some(Some(i)) if i < count && clock_tab => {
                    let x = i as f32 * (card + gap);
                    let room = bench.right - bench.left;
                    self.strip_to = self.strip_to.max(x + card + 24.0 - room).min((x - 24.0).max(0.0)).clamp(0.0, self.strip_most);
                }
                Some(Some(i)) if i < count => {
                    let y = tall + (i / columns) as f32 * row;
                    let (low, high) = (y + row - bottom + 10.0, y - TOP - 24.0);
                    self.scroll_to = if i < columns && low <= 0.0 { 0.0 } else { self.scroll_to.max(low).min(high) }.clamp(0.0, self.max_scroll);
                }
                Some(None) => self.scroll_to = 0.0,
                _ => {}
            }
        }

        let selected = if clock_tab { self.look_of() } else { shelf.iter().position(|&s| s == self.settings.scene).unwrap_or(usize::MAX) };
        if !clock_tab && count == 0 {
            self.empty_shelf(width, tall - scroll);
        }
        let on = self.running || self.starting.is_some();
        let (mut chosen, mut over) = (None, None);
        if let Some((left, right)) = strip {
            let view = D2D_RECT_F { left, right, top: tall - 40.0, bottom: tall + image + 60.0 };
            self.clip = Some(view);
            unsafe { self.dc.PushAxisAlignedClip(&view, D2D1_ANTIALIAS_MODE_ALIASED) };
        }
        for i in 0..count {
            let scene = if clock_tab { self.scene } else { shelf[i] };
            let own = if clock_tab { i } else { scene };
            let (column, line) = (i % columns, i / columns);
            let r = rect(from + column as f32 * (card + gap), tall + line as f32 * row - scroll, card, image);
            let response = self.widget(D2D_RECT_F { bottom: r.bottom + LABEL, ..r });
            if response.hover || response.focus {
                over = Some(i);
            }
            let mut c = self.cards[own];
            if r.bottom + LABEL < 0.0 || r.top > height || strip.is_some_and(|(left, right)| r.right < left - 8.0 || r.left > right + 8.0) {
                // Out of sight: nothing to draw
                (c.hover, c.press, c.tilt) = Default::default();
                self.cards[own] = c;
                continue;
            }
            self.visible |= 1 << scene;

            // They arrive one after another
            if c.age == 0.0 {
                c.delay = column as f32 * 0.02 + if self.tab_age < 0.3 { line as f32 * 0.035 } else { 0.0 };
            }
            c.age += self.motion.dt;
            let arrived = if self.motion.still { 1.0 } else { settle((c.age - c.delay) / 0.36) };
            self.motion.moving |= arrived < 1.0;

            let hover = self.motion.go(&mut c.hover, (response.hover || response.focus) as u8 as f32, 13.0, 0.003);
            let press = self.motion.go(&mut c.press, response.down as u8 as f32, 24.0, 0.003);
            let middle = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            let mut lean = (0.0, 0.0);
            if let Some(p) = self.input.mouse.filter(|_| response.hover) {
                c.light = (p.0 - middle.0, p.1 - middle.1);
                if !self.motion.still {
                    lean = ((c.light.0 / card).clamp(-0.5, 0.5) * 0.62, (c.light.1 / image).clamp(-0.5, 0.5) * 0.62);
                }
            }
            let tilt = [self.motion.go(&mut c.tilt[0], lean.0, 11.0, 0.002), self.motion.go(&mut c.tilt[1], lean.1, 11.0, 0.002)];
            let mark = self.motion.go(&mut c.chosen, (i == selected && on) as u8 as f32, 10.0, 0.003);
            let ready = self.motion.go(&mut c.shown, self.drawn[scene].is_some() as u8 as f32, 9.0, 0.003);
            self.cards[own] = c;

            let (grey, flash) = if clock_tab { (0.0, 0.0) } else { self.colours_of(scene) };
            let mut shown = grow(r, hover * 4.0 - press * 5.0);
            shown.top += (1.0 - arrived) * 30.0 - hover * 2.0;
            shown.bottom += (1.0 - arrived) * 30.0 - hover * 2.0;
            let tint = color(self.accent, 1.0);
            self.panels.push(Piece {
                panel: Panel {
                    bounds: [shown.left, shown.top, shown.right - shown.left, shown.bottom - shown.top].map(|v| v * unit),
                    uv: [0.0, 0.0, 1.0, 1.0],
                    tilt,
                    radius: 12.0 * unit,
                    alpha: arrived * ready,
                    light: [c.light.0 * unit, c.light.1 * unit],
                    shine: hover,
                    shadow: 0.55 + 0.45 * hover,
                    fade: [6.0 * unit, (TOP + 12.0) * unit, (bottom + 6.0) * unit, (bottom + 40.0) * unit],
                    ring: [tint.r, tint.g, tint.b, mark.max(flash)],
                    shade: 0.0, unit, melt: 1.0, edge: 1.0, grey,
                    ..Panel::default()
                },
                view: self.thumbs[scene].view.clone(),
                margin: 48.0 * unit,
                sides: strip.map(|(left, right)| (left * unit, right * unit)),
            });

            // Words fade out at both ends of the window, and under a picture that grows
            let covered = grown.is_some_and(|g| g.left < r.right && g.right > r.left && g.top < r.bottom + 30.0 && g.bottom > r.bottom + 8.0);
            let edge = |y: f32| ((y - 14.0) / (TOP - 6.0)).clamp(0.0, 1.0) * ((bottom + 22.0 - y) / 24.0).clamp(0.0, 1.0);
            if ready < 1.0 {
                // Something to see until its picture is there
                self.veil = arrived * (1.0 - ready) * edge(middle.1);
                self.fill(shown, 12.0, 0xFFFFFF, 0.055);
            }
            self.veil = arrived * edge(r.bottom + 18.0) * if covered { 0.0 } else { 1.0 };
            if let Some(Some(picture)) = self.clocks.images.get(i).filter(|_| clock_tab) {
                let size = unsafe { picture.GetSize() };
                let (zoom, moved) = ((shown.right - shown.left) / card, (tilt[0] * -7.0, tilt[1] * -7.0));
                let (w, h) = (size.width * zoom, size.height * zoom);
                let at = ((shown.left + shown.right - w) / 2.0 - moved.0, (shown.top + shown.bottom - h) / 2.0 - moved.1);
                let covered = if grown.is_some_and(|g| contains(&g, middle)) { 0.0 } else { 1.0 };
                let since = &mut self.clocks.ages[i];
                *since += self.motion.dt;
                let painted = if self.motion.still { 1.0 } else { settle(*since / 0.4) };
                self.motion.moving |= painted < 1.0;
                let alpha = arrived * ready * edge(middle.1) * covered * painted;
                unsafe { self.dc.DrawBitmap(picture, Some(&rect(at.0, at.1, w, h)), alpha, D2D1_INTERPOLATION_MODE_LINEAR, None, None) };
            }
            if response.focus {
                self.outline(grow(shown, 7.0), 18.0, 2.0, TEXT, 1.0);
            }
            let name = match self.picked {
                _ if !clock_tab => SCENES[scene].0,
                widgets::CLOCK => clock::choice_name(i + 1),
                _ => widgets::skin::STYLES[i],
            };
            let y = r.bottom + if clock_tab { 3.0 } else { 7.0 } + (1.0 - arrived) * 30.0;
            self.text(name, &self.fonts.strong, rect(r.left + 3.0, y, card - if clock_tab { 6.0 - gap } else { 66.0 }, 26.0),
                blend(blend(MUTED, TEXT, 0.55 + 0.45 * hover), if clock_tab { self.accent } else { TEXT }, mark));
            if mark > 0.0 && !clock_tab {
                let badge = rect(r.right - 38.0, y + 2.5, 38.0, 21.0);
                self.fill(badge, 6.0, self.accent, 0.22 * mark);
                let veil = self.veil;
                self.veil *= mark;
                self.text("On", &self.fonts.centered, badge, self.accent);
                self.veil = veil;
            }
            let mut hearted = false;
            if !clock_tab {
                // How much work it is, as far as there is room beside the name
                let size = self.size_of(scene); // or how large the download is
                let power = size.as_deref().unwrap_or(shelf::POWER[shelf::effort(scene)]);
                let room = card - self.wide_of(name, &self.fonts.strong) - 16.0;
                let veil = self.veil;
                if self.wide_of(power, &self.fonts.small) < room {
                    self.veil *= 1.0 - mark;
                    self.text(power, &self.fonts.right_small, rect(r.right - 110.0, y + 1.0, 107.0, 26.0), blend(MUTED, TEXT, 0.4 * hover));
                }
                self.veil = arrived * ready * edge(shown.top + 24.0) * if covered || grown.is_some_and(|g| contains(&g, middle)) { 0.0 } else { 1.0 };
                self.mark_away(scene, shown, hover);
                hearted = self.heart(scene, shown, hover);
                self.veil = veil;
            }
            self.veil = 1.0;
            if hearted {
                self.like(scene);
            } else if response.clicked {
                chosen = Some((own, shown));
            }
        }
        if strip.is_some() {
            unsafe { self.dc.PopAxisAlignedClip() };
            self.clip = None;
        }
        if clock_tab {
            let look = over.filter(|_| self.growing.is_none());
            self.trying = look.map(|i| (i, self.trying.filter(|t| t.0 == i).map_or(0.0, |t| t.1) + self.motion.dt));
        }
        let Some((i, from)) = chosen else { return };
        if clock_tab {
            self.choose_look(i);
        } else if !crate::paintings::here(i) {
            self.bring_one(i);
            return;
        } else {
            self.origin = Some(from);
            self.change(shell::ID_SCENE + i as u32);
            self.scroll_to = 0.0; // to watch it arrive
        }
        if !self.running && self.starting.is_none() {
            self.start();
        }
    }

    /// How many looks there are for the picked widget.
    fn looks(&self) -> usize {
        if self.picked == widgets::CLOCK { clock::CHOICES - 1 } else { widgets::skin::STYLES.len() }
    }

    pub(super) fn look_of(&self) -> usize {
        match self.picked {
            widgets::CLOCK => self.settings.clock.wrapping_sub(1),
            kind => self.settings.styles[kind] as usize,
        }
    }

    /// Has the looks of the picked widget painted for cards this tall. Each is drawn to fill its card, not to scale.
    fn draw_clocks(&mut self, card_height: f32) {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let dpi = unsafe { GetDpiForWindow(self.hwnd) } as f32;
        let height = card_height * dpi / 96.0;
        let now = clock::Now::get(&self.settings);
        let (scene, kind, count) = (self.scene, self.picked, self.looks());
        let mut said = DefaultHasher::new();
        // What was written shows in the looks as well. Of the timer only its kind: it need not run in all of them
        let desk = crate::desk::held();
        match kind {
            widgets::NOTES => desk.note.hash(&mut said),
            widgets::TASKS => desk.tasks.hash(&mut said),
            widgets::TIMER => (desk.timer.mode, desk.timer.round, desk.timer.minutes, desk.timer.running.is_some()).hash(&mut said),
            widgets::COUNTDOWN => (&desk.day_name, desk.day).hash(&mut said),
            widgets::WORLD => desk.cities.hash(&mut said),
            widgets::CALENDAR => desk.monday.hash(&mut said),
            widgets::WATER => desk.drunk(now.day()).hash(&mut said),
            _ => {}
        }
        (scene, kind, self.settings.tints[kind], now.stamp(), height as u32, self.settings.date).hash(&mut said);
        let key = said.finish();
        if self.clocks.key != Some(key) && !(self.clocks.painter.is_some() && self.writing.is_some()) {
            self.clocks.key = Some(key);
            let settings = self.settings;
            self.clocks.painter = Some(Painter::new(count, move |i| {
                if kind != widgets::CLOCK || i == 0 || i > clock::PETAL {
                    return widgets::card(scene, &settings, kind, i, (height * 16.0 / 9.0, height));
                }
                let style = clock::style_for(i + 1, scene)?;
                let mut image = clock::render(style, scene, &now, height / clock::preview_height(style)).ok()?;
                widgets::tinted(&mut image, settings.tints[kind]);
                Some(image)
            }));
        }
        let painter = self.clocks.painter.take();
        self.clocks.painter = self.collect(painter, count, dpi);
    }

    /// Takes over what was painted so far; older pictures stay until then. Returns the painter if it is still at work.
    fn collect(
        &mut self, painter: Option<Painter>, count: usize, dpi: f32,
    ) -> Option<Painter> {
        self.clocks.images.resize(count, None);
        self.clocks.ages.resize(count, 0.0);
        let painter = painter?;
        for (i, image) in painter.0.try_iter().take(3) {
            let picture = image.and_then(|image| self.overlay(&image, dpi).ok());
            self.clocks.images[i] = picture;
            if i + 1 == count {
                return None;
            }
        }
        self.motion.moving = true;
        Some(painter)
    }
}
