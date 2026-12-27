//! One picture of the window: what is where, how it moves, and in which order it is drawn.
use super::*;
use crate::gfx::Look;

/// The size of the picture that the soft glow comes from.
pub const GLOW: (u32, u32) = (32, 18);
/// The window's own buttons, at the top right.
pub const BUTTON: Point = (46.0, 34.0);
const BACK: u32 = 0x090B10;
const LABEL_GAP: f32 = 12.0;
/// How wide the switches for the widgets are.
const ROWS: f32 = 268.0;
/// Where the large view begins to melt into the glow.
const MELT: f32 = 0.60;

/// A picture on its way to the screen, in pixels.
pub struct Piece {
    panel: Panel,
    view: ID3D11ShaderResourceView,
    margin: f32,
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
        self.input.click = None;
        self.input.activate = false;
        if std::mem::take(&mut self.place_clock) {
            self.open_mover();
        }
        result
    }

    fn draw_frame(&mut self) -> Result<()> {
        // Asking the wallpaper can take a moment, so it waits until nothing moves, but not for ever.
        let late = Instant::now().saturating_duration_since(self.next_query);
        if self.starting.is_some() || (late > Duration::ZERO && (!self.motion.moving || late > Duration::from_secs(1))) {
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

            let now = Instant::now();
            let passed = if self.filmed { 1.0 / 60.0 } else { (now - self.last_frame).as_secs_f32() };
            self.last_frame = now;
            self.period = mix(self.period, passed.min(0.05), 0.1);
            self.wall += passed.min(0.25);
            self.motion.dt = passed.min(0.05); // after a hiccup things go on from where they were
            self.motion.moving = false;
            // Wallpapers move only while this window is the one in use.
            let active = cfg!(test) || GetForegroundWindow() == self.hwnd;
            if active {
                self.clock += passed.min(0.25);
            }

            self.follow_scene();
            self.gpu.context.ClearState();
            self.draw_scenes(active, client.right as u32, width / unit, height / unit)?;

            // The controls decide where the pictures go, but are drawn on top of them.
            let list = self.dc.CreateCommandList()?;
            self.dc.SetTarget(&list);
            self.dc.SetDpi(96.0, 96.0);
            self.dc.BeginDraw();
            self.layout(width / unit, height / unit, unit);
            self.dc.EndDraw(None, None)?;
            self.dc.SetTarget(None);
            list.Close()?;

            let texture: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            let mut target = None;
            self.gpu.device.CreateRenderTargetView(&texture, None, Some(&mut target))?;
            let target = target.unwrap();
            let base = color(BACK, 1.0);
            let ambient = Panel {
                bounds: [0.0, 0.0, width, height],
                ring: [base.r, base.g, base.b, 0.0],
                unit, alpha: 1.0,
                ..Panel::default()
            };
            self.gpu.draw_panel(&self.look, Look::Ambient, &target, &self.glow.view, &ambient, 0.0);
            for p in self.panels.iter().chain(&self.on_top) {
                self.gpu.draw_panel(&self.look, Look::Panel, &target, &p.view, &p.panel, p.margin);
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

    /// The height of the large view, and the rows of the scene that fit in it.
    fn hero_shape(width: f32, height: f32) -> (f32, [f32; 2]) {
        let tall = (width * 0.40).min(height * 0.54).max(236.0);
        let span = (tall / (width * 9.0 / 16.0)).min(1.0);
        let top = (1.0 - span) * 0.42;
        (tall, [top, top + span])
    }

    /// Draws the scenes that can be seen: a few at a time while something moves, so that it never waits for them.
    fn draw_scenes(&mut self, active: bool, pixels: u32, width: f32, height: f32) -> Result<()> {
        let fast = self.wait() == 0;
        let size = if pixels <= 1000 { (960, 540) } else { (1280, 720) };
        let new = self.hero.as_ref().map_or(true, |h| h.size != size);
        if new {
            let face = || surface(&self.gpu, size, DXGI_FORMAT_B8G8R8A8_UNORM);
            self.hero = Some(Hero { size, faces: [face()?, face()?, face()?], scenes: [None; 3], strip: 0, parts: 1, rows: [0.0, 1.0], time: 0.0, made: -1.0 });
            self.growing = None;
        }
        let scene = self.scene;
        let (_, rows) = Self::hero_shape(width, height);
        // All of it while it grows, as the card shows all of it
        let whole = self.growing.is_some() || self.tab == Tab::Widgets || self.motion.springs.get(&key("page", 0)).is_some_and(|p| p.at > 0.0);
        let rows = if whole { [0.0, 1.0] } else { [(rows[0] - 0.05).max(0.0), (rows[1] + 0.05).min(1.0)] };
        let hero = self.hero.as_mut().unwrap();
        let wanted = self.ready[scene].load(Relaxed)
            && (hero.strip > 0 || hero.scenes[0] != Some(scene) || (active && self.wall - hero.made >= SCENE_SECONDS - 0.004));
        let mut finished = false;
        if wanted {
            if hero.strip == 0 {
                (hero.time, hero.made, hero.rows) = (self.clock, self.wall, rows);
                hero.parts = if fast && !new { (SCENE_SECONDS / self.period.max(0.001)).round().clamp(1.0, 4.0) as u32 } else { 1 };
            }
            let (top, tall) = (hero.rows[0] * size.1 as f32, (hero.rows[1] - hero.rows[0]) * size.1 as f32);
            let row = |part: u32| (top + tall * part as f32 / hero.parts as f32).round() as i32;
            let area = RECT { left: 0, top: row(hero.strip), right: size.0 as i32, bottom: row(hero.strip + 1) };
            self.gpu.draw_rows(&hero.faces[1].target, size, scene, hero.time, Some((&self.look.strips, area)))?;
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
        }

        // The cards, those that waited longest first
        let mut due: Vec<usize> = (0..SCENES.len())
            .filter(|&i| self.visible >> i & 1 != 0 && self.ready[i].load(Relaxed))
            .filter(|&i| self.drawn[i].map_or(true, |t| active && self.wall - t >= SCENE_SECONDS - 0.004))
            .collect();
        due.sort_by(|&a, &b| self.drawn[a].unwrap_or(-1.0).total_cmp(&self.drawn[b].unwrap_or(-1.0)));
        if !fast || due.len() < 2 {
            // Time to get one ready that will only be seen after scrolling
            due.extend((0..SCENES.len()).find(|&i| self.drawn[i].is_none() && self.ready[i].load(Relaxed) && !due.contains(&i)));
        }
        for i in due.into_iter().take(if fast { 3 } else { SCENES.len() }) {
            self.gpu.draw_scene(&self.thumbs[i].target, THUMB, i, self.clock)?;
            self.drawn[i] = Some(self.wall);
        }
        Ok(())
    }

    fn layout(&mut self, width: f32, height: f32, unit: f32) {
        self.widgets = 0;
        self.pointer = false;
        self.visible = 0;
        self.veil = 1.0;
        self.panels.clear();
        self.on_top = None;
        self.tab_age += self.motion.dt;
        let scroll = self.motion.go(&mut self.scroll, self.scroll_to, 15.0, 0.08);
        let view = rect(0.0, TOP, width, height - TOP);

        let (tall, rows) = Self::hero_shape(width, height);
        self.top_strip(width);
        // From the large view to a small screen beside the switches, and back
        let page = self.motion.ease(key("page", 0), (self.tab == Tab::Widgets) as u8 as f32, 9.0).clamp(0.0, 1.0);
        let screen = Self::screen(width, height, scroll);
        let grown = self.hero_view(width, tall, rows, scroll, unit, page, screen);

        // The dock grows and shrinks with its lines, and what it covers cannot be clicked
        let (places, items, lines) = self.dock_places(width);
        let dock_height = self.motion.ease(key("dock", 0), 34.0 + (lines - 1) as f32 * 42.0 + 28.0, 14.0);
        let dock = rect(PAD - 14.0, height - dock_height - 14.0, width - 2.0 * PAD + 28.0, dock_height);
        self.clip = Some(D2D_RECT_F { bottom: dock.top, ..view });
        // The words of one page are gone before those of the other come
        self.hero_words(width, tall, scroll, (1.0 - page * 3.2).max(0.0));
        if self.tab != Tab::Widgets {
            // Gone before the small screen begins to grow
            self.stage_at = self.stage_at.map(|(at, _)| (at, (page * 12.0 - 11.0).max(0.0))).filter(|s| s.1 > 0.0);
        }
        let tall = if self.tab == Tab::Widgets { self.widget_page(width, height, scroll, screen, page, unit) } else { tall };
        self.card_grid(width, height, tall, scroll, dock.top, grown, unit);
        self.clip = None;
        self.draw_dock(dock, places, items);
    }

    /// The strip at the top: tabs and the window's own buttons.
    fn top_strip(&mut self, width: f32) {
        self.text("SAGE", &self.fonts.strong, rect(PAD, 0.0, 120.0, TOP), TEXT);
        let tabs = ["Wallpapers", "Widgets"].map(String::from);
        let wide = 2.0 * 112.0 + 6.0;
        let left = ((width - wide) / 2.0).round();
        self.solid = vec![rect(left, 9.0, wide, 34.0)];
        self.fill(rect(left, 9.0, wide, 34.0), CONTROL, 0x000000, 0.46);
        if let Some(tab) = self.segments(left, 9.0, 112.0, &tabs, self.tab as usize) {
            self.tab = [Tab::Scenes, Tab::Widgets][tab];
            self.scroll_to = 0.0;
            self.cards = [Card::default(); 32];
            self.tab_age = 0.0;
        }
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
        let here = self.motion.ease(key("hero", 0), (fresh || views[1].is_some()) as u8 as f32, 7.0);
        let crop = [0.0, mix(rows[0], 0.0, page), 1.0, mix(rows[1], 1.0, page)];
        let (melt, round) = (mix(MELT, 1.0, page), 14.0 * unit * page);
        let large = Panel {
            uv: crop, shade: 1.0 - page, melt, alpha: here * away, unit, radius: round, shadow: page, edge: page,
            fade: [-2.0, -1.0, 1e5, 2e5],
            ..Panel::default()
        };
        let around = if page > 0.0 { 48.0 * unit } else { 0.0 };
        let mut show = |r: D2D_RECT_F, panel: Panel, view: ID3D11ShaderResourceView, margin: f32| {
            let bounds = [r.left, r.top, r.right - r.left, r.bottom - r.top].map(|v| v * unit);
            self.panels.push(Piece { panel: Panel { bounds, ..panel }, view, margin });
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
        self.on_top = Some(Piece { panel: Panel { bounds, ..panel }, view, margin });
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

    /// Name, state and buttons on the large view, and the clock as it is on the desktop.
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
            (want.shown, want.moved, want.unit) = ([want.shown[0], false, false], false, 0.0);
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

        // The name: the old one leaves upwards as the new one comes
        for (scene, alpha, shift) in [(self.before, 1.0 - renamed * 2.0, -16.0 * renamed), (self.scene, renamed * 2.0 - 1.0, 16.0 * (1.0 - renamed))] {
            let alpha = if self.before == self.scene { (scene == self.scene) as u8 as f32 } else { alpha };
            if alpha > 0.0 {
                self.veil = alpha.min(1.0) * solid * start;
                self.text(SCENES[scene].0, &self.fonts.name, rect(PAD - 2.0, y - 142.0 + shift + (1.0 - start) * 18.0, width * 0.6, 60.0), TEXT);
            }
            if self.before == self.scene {
                break;
            }
        }
        if there < 0.5 {
            self.veil = 1.0;
            return; // the buttons are not there to be clicked
        }
        self.veil = solid * start;
        let (state, lit) = if self.running && self.settings.paused {
            ("Paused", false)
        } else if self.running {
            ("On your desktop now", true)
        } else if self.starting.is_some() {
            ("Starting", true)
        } else {
            ("Off", false)
        };
        let lit = self.motion.ease(key("state", 0), lit as u8 as f32, 9.0);
        let dot = rect(PAD + 1.0, y - 163.5, 7.0, 7.0);
        self.fill(dot, 3.5, blend(MUTED, self.accent, lit), 1.0);
        self.text(state, &self.fonts.label, rect(PAD + 17.0, y - 171.0, 260.0, 22.0), TEXT);

        let r = |x: f32, w: f32| rect(PAD + x, y - 72.0, w, 36.0);
        if self.running {
            let paused = self.settings.paused;
            let (label, picture) = if paused { ("Resume", icon::PLAY) } else { ("Pause", icon::PAUSE) };
            if self.button(r(0.0, 106.0), label, picture, true) {
                self.switch(shell::ID_PAUSE, !paused);
            }
            if self.button(r(116.0, 112.0), "Turn off", icon::POWER, false) {
                self.change(shell::ID_QUIT);
            }
        } else if self.starting.is_none() && self.button(r(0.0, 112.0), "Turn on", icon::POWER, true) {
            self.start();
        }
        self.veil = 1.0;
    }

    /// Where the small screen is on the page with the widgets.
    fn screen(width: f32, height: f32, scroll: f32) -> D2D_RECT_F {
        let room = width - 2.0 * PAD;
        let wide = (room - ROWS - 30.0).min((height * 0.56).max(236.0) * 16.0 / 9.0);
        // In the middle of the room beside the switches
        rect(PAD + ROWS + 30.0 + (room - ROWS - 30.0 - wide) / 2.0, TOP + 10.0 - scroll, wide, wide * 9.0 / 16.0)
    }

    /// Switches for the widgets beside a small screen that shows them as they are on the desktop.
    /// Returns where the cards begin.
    fn widget_page(&mut self, width: f32, height: f32, scroll: f32, screen: D2D_RECT_F, page: f32, unit: f32) -> f32 {
        let arrived = if self.motion.still { 1.0 } else { settle(((self.tab_age - 0.09) / 0.45).max(0.0)) };
        let away = (1.0 - scroll / (height * 0.34)).clamp(0.0, 1.0);

        // The small screen
        let size = (((screen.right - screen.left) * unit).round() as u32, ((screen.bottom - screen.top) * unit).round() as u32);
        if self.stage.size != size {
            self.stage = Show::new(size, widgets::free(size));
        }
        let want = Want::new(&self.settings, Show::unit(size), None);
        let there = want.shown;
        let _ = self.stage.update(&self.gpu, &self.settings, want);
        self.motion.moving |= self.stage.busy() || self.stage.lively();
        // They come once the screen has arrived
        let alpha = ((page - 0.9) * 10.0).clamp(0.0, 1.0) * away * if self.growing.is_some() { 0.0 } else { 1.0 };
        self.stage_at = Some(((screen.left * unit, screen.top * unit), alpha));
        let screen_used = self.widget(screen);
        let over = self.motion.ease(key("screen", 0), screen_used.hover as u8 as f32, 12.0);

        let (x, mut y) = (PAD, TOP + 10.0 - scroll + (1.0 - arrived) * 14.0);
        let on = self.settings.widgets;
        let lit = self.motion.ease(key("widgets on", 0), on as u8 as f32, 12.0);
        self.veil = arrived * away;
        self.fill(rect(x, y, ROWS, 54.0), 12.0, 0xFFFFFF, 0.09);
        if self.row(rect(x, y, ROWS, 54.0), "Show widgets", "Made for each wallpaper", on, true) {
            self.switch(shell::ID_WIDGETS, !on);
        }
        y += 62.0;
        let scene = self.settings.scene;
        let bars = self.settings.bars >> scene & 1 != 0;
        let some = self.settings.clock != 0;
        let power = widgets::battery().is_some();
        let rows = [
            ("Clock", "Always the right time", some, true),
            ("Date", if some { "Day and month" } else { "Needs the clock" }, self.settings.date && some, some),
            ("PC usage", "How hard your PC works", bars, true),
            ("Battery", if power { "How much is left" } else { "This PC has none" }, self.settings.battery && power, power),
        ];
        self.pointed = None;
        self.fill(rect(x, y, ROWS, 4.0 * 48.0 + 8.0), 12.0, 0xFFFFFF, 0.05);
        for (i, (name, about, set, can)) in rows.into_iter().enumerate() {
            let r = rect(x, y + 4.0 + i as f32 * 48.0, ROWS, 48.0);
            self.veil = arrived * away * mix(0.38, 1.0, lit) * if can { 1.0 } else { 0.5 };
            let before = self.widgets;
            let used = self.row(r, name, about, set && can, on && can);
            if self.input.mouse.is_some_and(|p| contains(&r, p)) || self.input.focus == Some(before) {
                self.pointed = Some([widgets::CLOCK, widgets::CLOCK, widgets::USAGE, widgets::BATTERY][i]);
            }
            if used {
                match i {
                    0 => {
                        if some {
                            self.last_clock = self.settings.clock;
                        }
                        self.change(shell::ID_CLOCK + if some { 0 } else { self.last_clock as u32 });
                    }
                    1 => self.switch(shell::ID_DATE, !self.settings.date),
                    2 => self.switch(shell::ID_BARS + scene as u32, !bars),
                    _ => self.switch(shell::ID_CHARGE, !self.settings.battery),
                }
            }
        }
        y += 4.0 * 48.0 + 18.0;
        self.veil = arrived * away * mix(0.38, 1.0, lit);
        if self.button(rect(x, y, ROWS, 38.0), "Move widgets", icon::MOVE, false) || screen_used.clicked {
            self.place_clock = on && there.contains(&true);
        }
        y += 38.0;

        // The widget that belongs to the switch under the mouse
        self.veil = alpha;
        for (kind, area, _) in self.stage.areas() {
            let shown = self.motion.ease(key("pointed", kind), (self.pointed == Some(kind) && there[kind]) as u8 as f32, 14.0);
            if shown > 0.01 {
                let r = rect(screen.left + area[0] / unit, screen.top + area[1] / unit, (area[2] - area[0]) / unit, (area[3] - area[1]) / unit);
                self.outline(grow(r, 7.0 - 3.0 * shown), 8.0, 2.0, self.accent, shown);
            }
        }
        if over > 0.01 && there.contains(&true) {
            let r = rect((screen.left + screen.right) / 2.0 - 78.0, screen.bottom - 52.0 + (1.0 - over) * 6.0, 156.0, 32.0);
            self.fill(r, CONTROL, PANEL, 0.88 * over);
            self.text("Click to move them", &self.fonts.centered, r, blend(PANEL, TEXT, over));
        }

        // And the other clocks
        let y = (y + scroll).max(screen.bottom + scroll) + 26.0;
        let at = y - scroll + (1.0 - arrived) * 14.0;
        self.veil = arrived * ((at - 6.0) / (TOP - 6.0)).clamp(0.0, 1.0);
        self.text("Want another clock?", &self.fonts.strong, rect(PAD, at, width - 2.0 * PAD, 24.0), TEXT);
        self.text("The first one is made for this wallpaper. Click any other to use it instead.", &self.fonts.body, rect(PAD, at + 23.0, width - 2.0 * PAD, 24.0), MUTED);
        self.veil = 1.0;
        y + 62.0
    }

    /// A line with a name, a few words about it, and a switch. Returns whether it was used.
    fn row(&mut self, r: D2D_RECT_F, name: &str, about: &str, on: bool, can: bool) -> bool {
        let response = self.widget(r);
        let hover = self.motion.ease(key(name, 1), (response.hover && can) as u8 as f32, 16.0);
        let press = self.motion.ease(key(name, 2), (response.down && can) as u8 as f32, 24.0);
        let at = self.motion.ease(key(name, 3), on as u8 as f32, 17.0);
        self.fill(grow(r, -4.0), 9.0, 0xFFFFFF, 0.07 * hover);
        let middle = (r.top + r.bottom) / 2.0;
        self.text(name, &self.fonts.strong, rect(r.left + 16.0, middle - 20.0, r.right - r.left - 80.0, 21.0), TEXT);
        self.text(about, &self.fonts.small, rect(r.left + 16.0, middle, r.right - r.left - 80.0, 18.0), MUTED);
        self.switch_mark(r.right - 54.0, middle - 10.0, at, hover, press);
        self.focus_ring(grow(r, -4.0), 9.0, &response);
        response.clicked && can
    }

    /// One card per scene, or one per clock in front of the current scene.
    #[allow(clippy::too_many_arguments)]
    fn card_grid(&mut self, width: f32, height: f32, tall: f32, scroll: f32, bottom: f32, grown: Option<D2D_RECT_F>, unit: f32) {
        let clock_tab = self.tab == Tab::Widgets;
        let inner = width - 2.0 * PAD;
        let least = if inner < 900.0 { 200.0 } else { 225.0 };
        let (count, narrowest, most) = if clock_tab { (clock::CHOICES - 1, least * 0.8, 6) } else { (SCENES.len(), least, 5) };
        let columns = (((inner + GAP) / (narrowest + GAP)) as usize).clamp(1, most);
        let card = (inner - GAP * (columns - 1) as f32) / columns as f32;
        let image = card * 9.0 / 16.0;
        let row = image + LABEL + LABEL_GAP;
        self.max_scroll = (tall + row * count.div_ceil(columns) as f32 - bottom + 6.0).max(0.0);
        self.scroll_to = self.scroll_to.min(self.max_scroll);
        self.grid = (self.widgets, count, columns);
        if clock_tab {
            self.draw_clocks(image);
        }

        // Brings what the keyboard reached into view
        if std::mem::take(&mut self.reveal) {
            match self.input.focus.map(|f| f.checked_sub(self.widgets)) {
                Some(Some(i)) if i < count => {
                    let y = tall + (i / columns) as f32 * row;
                    let (low, high) = (y + row - bottom + 10.0, y - TOP - 24.0);
                    self.scroll_to = if i < columns && low <= 0.0 { 0.0 } else { self.scroll_to.max(low).min(high) }.clamp(0.0, self.max_scroll);
                }
                Some(None) => self.scroll_to = 0.0,
                _ => {}
            }
        }

        let selected = if clock_tab { self.settings.clock.wrapping_sub(1) } else { self.settings.scene };
        let on = self.running || self.starting.is_some();
        let mut chosen = None;
        for i in 0..count {
            let scene = if clock_tab { self.scene } else { i };
            let (column, line) = (i % columns, i / columns);
            let r = rect(PAD + column as f32 * (card + GAP), tall + line as f32 * row - scroll, card, image);
            let response = self.widget(D2D_RECT_F { bottom: r.bottom + LABEL, ..r });
            let mut c = self.cards[i];
            if r.bottom + LABEL < 0.0 || r.top > height {
                // Out of sight: nothing to draw
                (c.hover, c.press, c.tilt) = Default::default();
                self.cards[i] = c;
                continue;
            }
            self.visible |= 1 << scene;

            // They arrive one after another
            if c.age == 0.0 {
                c.delay = column as f32 * 0.035 + if self.tab_age < 0.3 { line as f32 * 0.06 } else { 0.0 };
            }
            c.age += self.motion.dt;
            let arrived = if self.motion.still { 1.0 } else { settle((c.age - c.delay) / 0.55) };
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
            self.cards[i] = c;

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
                    ring: [tint.r, tint.g, tint.b, mark],
                    shade: 0.0, unit, melt: 1.0, edge: 1.0,
                },
                view: self.thumbs[scene].view.clone(),
                margin: 48.0 * unit,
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
                let alpha = arrived * ready * edge(middle.1) * covered;
                unsafe { self.dc.DrawBitmap(picture, Some(&rect(at.0, at.1, w, h)), alpha, D2D1_INTERPOLATION_MODE_LINEAR, None, None) };
            }
            if response.focus {
                self.outline(grow(shown, 7.0), 18.0, 2.0, TEXT, 1.0);
            }
            let name = if clock_tab { clock::choice_name(i + 1) } else { SCENES[i].0 };
            let y = r.bottom + 7.0 + (1.0 - arrived) * 30.0;
            self.text(name, &self.fonts.strong, rect(r.left + 3.0, y, card - 66.0, 26.0), blend(blend(MUTED, TEXT, 0.55 + 0.45 * hover), TEXT, mark));
            if mark > 0.0 {
                let badge = rect(r.right - 38.0, y + 2.5, 38.0, 21.0);
                self.fill(badge, 6.0, self.accent, 0.22 * mark);
                let veil = self.veil;
                self.veil *= mark;
                self.text("On", &self.fonts.centered, badge, self.accent);
                self.veil = veil;
            }
            self.veil = 1.0;
            if response.clicked {
                chosen = Some((i, shown));
            }
        }
        let Some((i, from)) = chosen else { return };
        if clock_tab {
            if !self.settings.widgets {
                self.switch(shell::ID_WIDGETS, true); // choosing a clock means wanting to see it
            }
            self.change(shell::ID_CLOCK + 1 + i as u32);
        } else {
            self.origin = Some(from);
            self.change(shell::ID_SCENE + i as u32);
            self.scroll_to = 0.0; // to watch it arrive
        }
        if !self.running && self.starting.is_none() {
            self.start();
        }
    }

    /// Where each setting goes in the dock: it wraps onto more lines when the window is narrow.
    fn dock_places(&self, width: f32) -> ([Point; 5], [f32; 5], usize) {
        let items: [f32; 5] = match self.tab {
            Tab::Scenes => [280.0, 306.0, 160.0, 170.0, 0.0],
            Tab::Widgets => [288.0, 170.0, 230.0, 0.0, 0.0],
        };
        let mut places = [(0.0, 0.0); 5];
        let (mut x, mut line) = (0.0, 0);
        for (place, w) in places.iter_mut().zip(items) {
            if x > 0.0 && x + w > width - 2.0 * PAD - 8.0 {
                x = 0.0;
                line += 1;
            }
            *place = (PAD + 4.0 + x, line as f32 * 42.0);
            x += w + 22.0;
        }
        (places, items, line + 1)
    }

    fn draw_dock(&mut self, dock: D2D_RECT_F, places: [Point; 5], items: [f32; 5]) {
        self.fill(dock, 16.0, blend(PANEL, self.accent, 0.05), 0.96);
        self.outline(grow(dock, -0.5), 16.0, 1.0, 0xFFFFFF, 0.10);
        // What belongs to another tab comes in softly
        let here = if self.motion.still { 1.0 } else { settle(self.tab_age / 0.45) };
        self.motion.moving |= here < 1.0;
        self.veil = here;
        let top = dock.top + 14.0 + (1.0 - here) * 8.0;
        unsafe { self.dc.PushAxisAlignedClip(&dock, D2D1_ANTIALIAS_MODE_ALIASED) };
        match self.tab {
            Tab::Scenes => self.scene_dock(top, places, items),
            Tab::Widgets => self.widget_dock(top, places, items),
        }
        unsafe { self.dc.PopAxisAlignedClip() };
        self.veil = 1.0;
    }

    fn scene_dock(&mut self, top: f32, places: [Point; 5], items: [f32; 5]) {
        let (x, y) = places[0];
        self.text("Frame rate", &self.fonts.body, rect(x, top + y, 78.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 78.0, top + y, 49.0, &FPS.map(|f| f.to_string()), self.settings.fps) {
            self.change(shell::ID_FPS + i as u32);
        }
        let (x, y) = places[1];
        self.text("Sharpness", &self.fonts.body, rect(x, top + y, 78.0, 34.0), MUTED);
        let labels = QUALITY.map(|q| q.0.split(' ').next().unwrap_or_default().to_string());
        if let Some(i) = self.segments(x + 78.0, top + y, 74.0, &labels, self.settings.quality) {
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

    fn widget_dock(&mut self, top: f32, places: [Point; 5], items: [f32; 5]) {
        let (x, y) = places[0];
        self.text("Size", &self.fonts.body, rect(x, top + y, 36.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 36.0, top + y, 82.0, &clock::SIZES.map(|s| s.0.to_string()), self.settings.clock_size) {
            self.change(shell::ID_SIZE + i as u32);
        }
        let (x, y) = places[1];
        self.text("Time", &self.fonts.body, rect(x, top + y, 40.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 40.0, top + y, 62.0, &["1:30", "13:30"].map(String::from), self.settings.h24 as usize) {
            self.switch(shell::ID_H24, i == 1);
        }
        let (x, y) = places[2];
        let all = self.settings.bars == crate::ALL_BARS;
        if self.toggle(x, top + y, items[2], "PC usage on every wallpaper", all) {
            self.switch(shell::ID_ALL_BARS, !all);
        }
    }

    /// Has the clocks painted for cards this tall. Each is drawn to fill its card, not to scale.
    fn draw_clocks(&mut self, card_height: f32) {
        let dpi = unsafe { GetDpiForWindow(self.hwnd) } as f32;
        let height = card_height * dpi / 96.0;
        let now = clock::Now::get(&self.settings);
        let (scene, key) = (self.scene, (self.scene, now.stamp(), height as u32));
        if self.clocks.key != Some(key) {
            self.clocks.key = Some(key);
            let settings = self.settings;
            self.clocks.painter = Some(Painter::new(clock::CHOICES - 1, move |i| {
                if i == 0 {
                    return widgets::card(scene, &settings, (height * 16.0 / 9.0, height));
                }
                let style = clock::style_for(i + 1, scene)?;
                clock::render(style, scene, &now, height / clock::preview_height(style)).ok()
            }));
        }
        let painter = self.clocks.painter.take();
        self.clocks.painter = self.collect(painter, clock::CHOICES - 1, dpi, |a| &mut a.clocks.images);
    }

    /// Takes over what was painted so far; older pictures stay until then. Returns the painter if it is still at work.
    fn collect(
        &mut self, painter: Option<Painter>, count: usize, dpi: f32, list: fn(&mut App) -> &mut Vec<Option<ID2D1Bitmap1>>,
    ) -> Option<Painter> {
        let painter = painter?;
        list(self).resize(count, None);
        for (i, image) in painter.0.try_iter().take(3) {
            let picture = image.and_then(|image| self.overlay(&image, dpi).ok());
            list(self)[i] = picture;
            if i + 1 == count {
                return None;
            }
        }
        self.motion.moving = true;
        Some(painter)
    }
}
