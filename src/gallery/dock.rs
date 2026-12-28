//! The dock at the bottom: the pages, what can be done on this one, and the settings.
//! Icons grow under the pointer, hop when they are used, and open a bubble where there is a choice.
use super::*;
use crate::day;
use windows::Foundation::Numerics::Matrix3x2;

const HIGH: f32 = 88.0;
const WIDE: f32 = 88.0;
const ICON: f32 = 44.0;
/// Room between two groups of icons.
const SPACE: f32 = 17.0;
/// The line, from the top of the dock, on which everything stands that grows.
const FLOOR: f32 = 62.0;
/// How much larger the icon under the pointer gets, and how far to the sides that reaches.
const GROW: f32 = 0.14;
/// How much wider its place gets then.
const SWELL: f32 = 9.0;
const REACH: f32 = 120.0;

#[derive(Clone, Copy, PartialEq)]
enum Item {
    Scenes,
    Widgets,
    Updates,
    Power,
    Surprise,
    Smooth,
    Sharp,
    Auto,
    Shown,
    Size,
    Hours,
    Settings,
}

/// What hangs below the icon.
enum Badge {
    Switch(bool),
    Value(String),
    Nothing,
}

#[derive(Default)]
pub(super) struct Dock {
    open: Option<Item>,
    last: Option<Item>,
    /// What was used, and how many seconds ago.
    hop: Option<(Item, f32)>,
    /// The choice that the words in the bubble are about, and for how long.
    said: (usize, f32),
    area: D2D_RECT_F,
    bubble: D2D_RECT_F,
    held: Option<(Option<Point>, Option<Point>, Option<(Point, Point)>)>,
}

impl Dock {
    #[cfg(test)]
    pub fn settings_open(&self) -> bool {
        self.open == Some(Item::Settings)
    }

    /// Returns whether something was open.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some()
    }
}

impl App {
    /// What belongs to this page; the pages stand before it and the settings behind it.
    fn dock_items(&self) -> Vec<(Item, f32)> {
        const PAGES: &[Item] = &[Item::Scenes, Item::Widgets, Item::Updates];
        let groups: &[&[Item]] = match self.tab {
            Tab::Scenes => &[PAGES, &[Item::Power, Item::Surprise, Item::Auto, Item::Smooth, Item::Sharp], &[Item::Settings]],
            Tab::Widgets => &[PAGES, &[Item::Shown, Item::Size, Item::Hours], &[Item::Settings]],
            Tab::Updates => &[PAGES, &[Item::Settings]],
        };
        groups.iter().enumerate()
            .flat_map(|(g, group)| group.iter().enumerate().map(move |(i, &item)| (item, if g > 0 && i == 0 { SPACE } else { 0.0 })))
            .collect()
    }

    fn dock_tab(item: Item) -> Option<Tab> {
        match item {
            Item::Scenes => Some(Tab::Scenes),
            Item::Widgets => Some(Tab::Widgets),
            Item::Updates => Some(Tab::Updates),
            _ => None,
        }
    }

    /// Picture, name, and what it does in a few words.
    fn dock_words(&self, item: Item) -> (&'static str, &'static str, &'static str) {
        match item {
            Item::Power if !self.running => (icon::POWER, "Turn on", "Start the moving wallpaper"),
            Item::Power if self.settings.paused => (icon::PLAY, "Play", "Let the wallpaper move again"),
            Item::Power => (icon::PAUSE, "Pause", "Hold the wallpaper still"),
            Item::Surprise => ("\u{E8B1}", "Surprise me", "Put on another wallpaper"),
            // The sun by day, the moon in the evening
            Item::Auto => (if day::part_of(day::now()) < 2 { "\u{E706}" } else { "\u{E708}" }, "Day & night", "Bright by day, calm at night, all by itself"),
            Item::Smooth => ("\u{EC4A}", "Smoothness", "How smoothly it moves"),
            Item::Sharp => ("\u{E7B3}", "Sharpness", "How sharp it looks"),
            Item::Scenes => ("\u{E8B9}", "Wallpapers", "Choose a wallpaper"),
            Item::Widgets => ("\u{F0E2}", "Widgets", "Clocks, notes, tasks and more"),
            Item::Updates => ("\u{E896}", "Updates", if self.newer().is_some() { "A new version is ready" } else { "See what is new" }),
            Item::Shown => ("\u{E7F4}", "On desktop", "Show the widgets on your desktop"),
            Item::Size => ("\u{E8E9}", "Size", "How big the widgets are"),
            Item::Hours => ("\u{E823}", "Clock", "How the time is written"),
            Item::Settings => ("\u{E713}", "Settings", "Battery, start-up and reset"),
        }
    }

    fn dock_badge(&self, item: Item) -> Badge {
        match item {
            Item::Shown => Badge::Switch(self.settings.widgets),
            Item::Auto => Badge::Switch(self.settings.auto),
            Item::Smooth | Item::Sharp | Item::Size | Item::Hours => {
                let (labels, at, ..) = self.dock_choice(item);
                Badge::Value(labels.get(at).cloned().unwrap_or_default())
            }
            _ => Badge::Nothing,
        }
    }

    /// What can be chosen in the bubble, what is chosen, how wide each is, and what each means.
    fn dock_choice(&self, item: Item) -> (Vec<String>, usize, f32, &'static [&'static str]) {
        let first = |s: &str| s.split(' ').next().unwrap_or_default().to_string();
        match item {
            Item::Smooth => (FPS.iter().map(|f| f.to_string()).collect(), self.settings.fps, 70.0, &[
                "Saves battery, but feels a little choppy.", "Great balance. Moves like a film.",
                "A little smoother, for a little more battery.", "Smoothest, but drains the battery faster.",
            ]),
            Item::Sharp => (QUALITY.iter().map(|q| first(q.0)).collect(), self.settings.quality, 92.0, &[
                "Saves battery, but looks a little soft.", "Great balance. Sharp and light.", "Sharpest, but drains the battery faster.",
            ]),
            Item::Size => (clock::SIZES.iter().map(|s| s.0.to_string()).collect(), self.settings.clock_size, 92.0, &[
                "Small and tidy. Leaves room for the wallpaper.", "Great balance. Easy to read.", "Easy to read from far away.",
            ]),
            _ => (["1:30", "13:30"].map(String::from).to_vec(), self.settings.h24 as usize, 112.0, &["Counts to 12, then starts again.", "Counts through all 24 hours."]),
        }
    }

    fn dock_can(&self, item: Item) -> bool {
        match item {
            Item::Power => self.starting.is_none(),
            _ => true,
        }
    }

    fn dock_use(&mut self, item: Item) {
        if !self.dock_can(item) {
            return;
        }
        self.dock.hop = Some((item, 0.0));
        let open = self.dock.open.take();
        match item {
            Item::Power if self.running => self.switch(shell::ID_PAUSE, !self.settings.paused),
            Item::Power => self.start(),
            Item::Surprise => {
                let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.subsec_nanos() / 100);
                let others: Vec<usize> = (0..SCENES.len()).filter(|&s| s != self.settings.scene && crate::paintings::here(s)).collect();
                self.change(shell::ID_SCENE + others[now as usize % others.len()] as u32);
                self.scroll_to = 0.0; // to watch it arrive
                if !self.running && self.starting.is_none() {
                    self.start();
                }
            }
            Item::Auto => {
                let on = !self.settings.auto;
                self.switch(shell::ID_AUTO, on);
                if on {
                    self.scroll_to = 0.0;
                    (self.dock.open, self.dock.last) = (Some(item), Some(item)); // says what will come
                    if !self.running && self.starting.is_none() {
                        self.start();
                    }
                }
            }
            Item::Shown => self.switch(shell::ID_WIDGETS, !self.settings.widgets),
            Item::Scenes | Item::Widgets | Item::Updates => {
                let tab = Self::dock_tab(item).unwrap();
                if tab != self.tab {
                    self.show_tab(tab);
                } else {
                    self.scroll_to = 0.0;
                }
            }
            Item::Smooth | Item::Sharp | Item::Size | Item::Hours | Item::Settings => {
                self.dock.open = Some(item).filter(|_| open != Some(item));
                self.dock.last = Some(item);
            }
        }
    }

    /// Where the dock begins, for what has to stay above it.
    pub(super) fn dock_top(height: f32) -> f32 {
        height - HIGH - 14.0
    }

    /// What lies below the dock and its bubble must not feel the pointer. An open bubble closes with a click elsewhere.
    pub(super) fn dock_shield(&mut self) {
        let open = self.dock.open.is_some();
        let (area, bubble) = (self.dock.area, self.dock.bubble);
        let ours = |p: Point| contains(&area, p) || (open && contains(&bubble, p));
        let kept = |p: Point| ours(p) || (open && p.1 > TOP);
        let input = &mut self.input;
        let held = (
            input.mouse.filter(|&p| kept(p) && input.press.is_none_or(kept)),
            input.press.filter(|&p| kept(p)),
            input.click.filter(|c| kept(c.0) || kept(c.1)),
        );
        if held.0.is_some() { input.mouse = None }
        if held.1.is_some() { input.press = None }
        if let Some((down, up)) = held.2 {
            input.click = None;
            if !ours(down) && !ours(up) {
                self.dock.open = None;
            }
        }
        self.dock.held = Some(held);
    }

    /// Measured once for the same words: this is asked for with every picture.
    pub(super) fn wide_of(&self, words: &str, format: &IDWriteTextFormat) -> f32 {
        let name = key(words, format.as_raw() as usize);
        if let Some(wide) = self.wides.borrow().get(&name) {
            return *wide;
        }
        let wide = self.measure(words, format);
        let mut wides = self.wides.borrow_mut();
        if wides.len() > 1000 {
            wides.clear();
        }
        wides.insert(name, wide);
        wide
    }

    fn measure(&self, words: &str, format: &IDWriteTextFormat) -> f32 {
        let words: Vec<u16> = words.encode_utf16().collect();
        let mut size = DWRITE_TEXT_METRICS::default();
        unsafe {
            if let Ok(l) = self.fonts.write.CreateTextLayout(&words, format, 1e4, 100.0) {
                let _ = l.GetMetrics(&mut size);
            }
        }
        size.width
    }

    /// Everything drawn next is stretched around a point, and moved up.
    fn stretch(&self, at: Point, by: Point, up: f32) {
        let m = Matrix3x2 { M11: by.0, M12: 0.0, M21: 0.0, M22: by.1, M31: at.0 * (1.0 - by.0), M32: at.1 * (1.0 - by.1) - up };
        unsafe { self.dc.SetTransform(&m) };
    }

    pub(super) fn draw_dock(&mut self, width: f32, height: f32) {
        if let Some((mouse, press, click)) = self.dock.held.take() {
            self.input.mouse = mouse.or(self.input.mouse);
            self.input.press = press.or(self.input.press);
            self.input.click = click.or(self.input.click);
        }
        let items = self.dock_items();
        let spaces: f32 = items.iter().map(|i| i.1).sum();
        // Narrower in a narrow window, with room left to grow
        let each = ((width - 72.0 - spaces) / items.len() as f32).min(WIDE);
        let rest = each * items.len() as f32 + spaces;

        // Icons near the pointer grow, those beside them make room
        let top = Self::dock_top(height);
        let near = self.input.mouse.filter(|&p| contains(&self.dock.area, p) && self.dock.open.is_none());
        let awake = self.motion.ease(key("dock awake", 0), near.is_some() as u8 as f32, 13.0);
        let at = self.motion.ease(key("dock at", 0), near.map_or_else(|| self.motion.springs.get(&key("dock at", 0)).map_or(0.0, |s| s.at), |p| p.0 - width / 2.0), if awake < 0.05 { 400.0 } else { 30.0 });
        let mut x = -rest / 2.0;
        let sizes: Vec<f32> = items.iter().map(|&(_, space)| {
            let middle = x + space + each / 2.0;
            x += space + each;
            let far = ((at - middle) / REACH).clamp(-1.0, 1.0);
            let near = (far * std::f32::consts::FRAC_PI_2).cos().powi(2);
            if self.motion.still { 0.0 } else { near * awake }
        }).collect();
        let more: f32 = sizes.iter().map(|s| s * SWELL).sum();

        // It glides to its new width when the page changes
        let (wide, _) = self.motion.bounce(key("dock wide", 0), rest, 26.0, 0.95);
        let goal_wide = rest + more + 20.0;
        let wide = wide + more + 20.0;
        let area = rect((width - wide) / 2.0, top, wide, HIGH);
        // Clicks count where it is and also where it is going, as a quick hand is there before it
        let goal_area = rect((width - goal_wide) / 2.0, top, goal_wide, HIGH);
        self.dock.area = D2D_RECT_F { left: area.left.min(goal_area.left), right: area.right.max(goal_area.right), ..area };
        self.fill(rect(area.left, area.top + 4.0, wide, HIGH), 24.0, 0x000000, 0.16);
        self.fill(area, 22.0, blend(PANEL, self.accent, 0.07), 0.99);
        self.outline(grow(area, -0.5), 21.5, 1.0, 0xFFFFFF, 0.13);

        if let Some((item, since)) = self.dock.hop {
            self.dock.hop = Some((item, since + self.motion.dt)).filter(|_| since < 0.9 && !self.motion.still);
            self.motion.moving = true;
        }
        // The pages keep to the left end and the settings to the right end while it does
        let last = items.len() - 1;
        let right = area.right - 10.0 - each - sizes[last] * SWELL;
        let on_way = goal_area.right - area.right;
        let mut x = area.left + 10.0;
        let (mut hint, mut anchor) = (None, None);

        // The pill flows to the page that is open, its front edge first
        let goal = self.tab as usize as f32;
        let (first, second) = if goal > self.motion.springs.get(&key("page pill", 0)).map_or(goal, |s| s.at) { (13.0, 25.0) } else { (25.0, 13.0) };
        let (from, _) = self.motion.bounce(key("page pill", 0), goal, first, 0.9);
        let (to, _) = self.motion.bounce(key("page pill", 1), goal, second, 0.9);
        let edge = |at: f32| {
            let whole = (at.max(0.0) as usize).min(3);
            let before: f32 = sizes[..whole].iter().map(|s| each + s * SWELL).sum();
            x + before + (at - whole as f32) * (each + sizes[whole.min(2)] * SWELL)
        };
        let flat = 5.0 * (to - from).clamp(0.0, 1.0);
        let pill = D2D_RECT_F {
            left: (edge(from) + 3.0).max(area.left + 5.0), right: edge(to + 1.0).max(edge(from) + 20.0) - 3.0,
            top: top + 5.0 + flat, bottom: top + HIGH - 5.0 - flat,
        };
        self.fill(pill, 17.0, blend(0xFFFFFF, self.accent, 0.45), 0.15);
        self.outline(grow(pill, -0.5), 16.5, 1.0, blend(0xFFFFFF, self.accent, 0.45), 0.14);

        for (i, &(item, space)) in items.iter().enumerate() {
            let own = i > 2 && i < last;
            if i == last {
                x = right - space;
            }
            // What belongs to the page comes in one after another
            let here = if self.motion.still { 1.0 } else { settle((if own { self.tab_age - 0.03 } else { self.wall - 0.1 } - i as f32 * 0.018) / 0.28) };
            self.motion.moving |= here < 1.0;
            self.veil = here;
            if space > 0.0 {
                self.fill(rect(x + space / 2.0 - 0.5, top + 20.0, 1.0, HIGH - 40.0), 0.5, 0xFFFFFF, 0.14);
            }
            let tile = rect(x + space, top, each + sizes[i] * SWELL, HIGH);
            x = tile.right;
            let middle = (tile.left + tile.right) / 2.0;
            if own {
                // Not over the settings while the dock is still growing
                let room = D2D_RECT_F { left: area.left, top: top - 60.0, right: right - SPACE / 2.0, bottom: area.bottom };
                unsafe { self.dc.PushAxisAlignedClip(&room, D2D1_ANTIALIAS_MODE_ALIASED) };
            }
            let feels = if i == last { D2D_RECT_F { left: tile.left + on_way.min(0.0), right: tile.right + on_way.max(0.0), ..tile } } else if own { D2D_RECT_F { right: tile.right.min(right), ..tile } } else { tile }; // not where it is hidden
            let hovered = self.dock_tile(item, tile, feels, middle, sizes[i], (1.0 - here) * 16.0);
            if own {
                unsafe { self.dc.PopAxisAlignedClip() };
            }
            if hovered > 0.0 && self.dock.open.is_none() {
                hint = Some((item, middle, sizes[i], hovered));
            }
            if self.dock.last == Some(item) {
                anchor = Some((item, middle));
            }
        }
        self.veil = 1.0;
        if let Some((item, middle, size, there)) = hint {
            let words = self.dock_words(item).2;
            let wide = self.wide_of(words, &self.fonts.centered_small) + 24.0;
            let left = (middle - wide / 2.0).clamp(8.0, width - wide - 8.0);
            let r = rect(left, top + FLOOR - 54.0 * (1.0 + GROW * size) - 38.0 - 4.0 * there, wide, 28.0);
            self.veil = there;
            self.fill(r, 9.0, blend(PANEL, 0x000000, 0.25), 0.97);
            self.outline(grow(r, -0.5), 9.0, 1.0, 0xFFFFFF, 0.14);
            self.text(words, &self.fonts.centered_small, r, TEXT);
            self.veil = 1.0;
        }
        match anchor {
            Some((item, middle)) => self.dock_bubble(item, middle, top, width),
            None => (self.dock.open, self.dock.last) = (None, None), // it belonged to another page
        }
    }

    /// One icon with its badge and name. Returns how clearly its hint can be seen.
    fn dock_tile(&mut self, item: Item, tile: D2D_RECT_F, feels: D2D_RECT_F, middle: f32, size: f32, low: f32) -> f32 {
        let part = item as usize;
        let (picture, name, _) = self.dock_words(item);
        let badge = self.dock_badge(item);
        let can = self.dock_can(item);
        let response = self.widget(feels);
        let hover = self.motion.ease(key("dock over", part), (response.hover || response.focus) as u8 as f32, 16.0);
        let hint = self.motion.ease(key("dock hint", part), (response.hover || response.focus) as u8 as f32, if response.hover || response.focus { 6.5 } else { 22.0 });
        let (press, _) = self.motion.bounce(key("dock down", part), response.down as u8 as f32, 30.0, 0.5);
        let lit = match &badge {
            Badge::Switch(on) => *on,
            // Off or paused should be seen, as nothing else says so
            _ if item == Item::Power => !self.running || self.settings.paused,
            _ => self.dock.open == Some(item) || Self::dock_tab(item) == Some(self.tab),
        };
        let lit = self.motion.ease(key("dock lit", part), lit as u8 as f32, 13.0);

        // Used, it lifts a little and settles
        let (mut up, mut flat) = (0.0, 0.10 * press);
        if let Some((_, t)) = self.dock.hop.filter(|h| h.0 == item) {
            let wave = (t * 11.0).min(std::f32::consts::PI).sin();
            up = 6.0 * wave;
            flat -= 0.02 * wave;
        }
        let whole = 1.0 + GROW * size;
        let veil = self.veil;
        self.veil *= if can { 1.0 } else { 0.45 };
        let floor = tile.top + FLOOR + low;
        self.stretch((middle, floor), (whole * (1.0 + flat), whole * (1.0 - flat)), up);
        let r = rect(middle - ICON / 2.0, floor - 53.0, ICON, ICON);
        self.fill(r, 13.0, blend(blend(PANEL, 0xFFFFFF, 0.13 + 0.05 * hover), blend(self.accent, 0xFFFFFF, 0.12 * hover), lit), 1.0);
        self.outline(grow(r, -0.5), 12.5, 1.0, 0xFFFFFF, 0.10 + 0.08 * hover);
        self.text(picture, &self.fonts.dock, D2D_RECT_F { bottom: r.bottom - if matches!(badge, Badge::Nothing) { 0.0 } else { 6.0 }, ..r }, blend(blend(TEXT, self.accent, 0.35 * hover), self.on_accent(), lit));
        match badge {
            Badge::Switch(on) => {
                let track = rect(middle - 15.0, floor - 17.0, 30.0, 17.0);
                self.fill(grow(track, 2.0), 10.5, blend(PANEL, self.accent, 0.07), 1.0);
                self.switch_mark(key("dock switch", part), track, on, hover, response.down as u8 as f32);
            }
            Badge::Value(value) => {
                let wide = (self.wide_of(&value, &self.fonts.badge) + 14.0).max(30.0);
                let r = rect(middle - wide / 2.0, floor - 17.0, wide, 17.0);
                self.fill(grow(r, 2.0), 10.5, blend(PANEL, self.accent, 0.07), 1.0);
                self.fill(r, 8.5, blend(PANEL, self.accent, 0.34), 1.0);
                self.text(&value, &self.fonts.badge, r, TEXT);
            }
            Badge::Nothing => {}
        }
        if item == Item::Updates {
            // A new version waits there
            let new = self.motion.ease(key("new", 0), (self.newer().is_some() && self.tab != Tab::Updates) as u8 as f32, 9.0);
            if new > 0.0 {
                let dot = grow(rect(r.right - 9.0, r.top - 3.0, 12.0, 12.0), 6.0 * (new - 1.0));
                self.fill(grow(dot, 2.0 * new), 8.0, blend(PANEL, self.accent, 0.07), 1.0);
                self.fill(dot, 6.0, self.accent, 1.0);
            }
        }
        self.stretch((0.0, 0.0), (1.0, 1.0), 0.0);
        self.text(name, &self.fonts.centered_small, rect(middle - WIDE / 2.0, tile.top + 65.0 + low, WIDE, 17.0), blend(MUTED, TEXT, hover.max(lit)));
        self.veil = veil;
        self.focus_ring(grow(tile, -5.0), 14.0, &response);
        if response.clicked {
            self.dock_use(item);
        }
        ((hint - 0.72) / 0.28).clamp(0.0, 1.0)
    }

    /// The choices for one icon, in a bubble that springs out of it.
    fn dock_bubble(&mut self, item: Item, middle: f32, top: f32, width: f32) {
        let open = self.dock.open == Some(item);
        let (size, _) = self.motion.bounce(key("bubble", 0), open as u8 as f32, if open { 22.0 } else { 30.0 }, if open { 0.86 } else { 1.0 });
        if size <= 0.004 && !open {
            self.dock.last = None;
            self.dock.bubble = D2D_RECT_F::default();
            return;
        }
        let (settings, auto) = (item == Item::Settings, item == Item::Auto);
        let (labels, at, each, advice) = self.dock_choice(item);
        let choices = each * labels.len() as f32 + 6.0;
        let wide = if settings || auto { 316.0 } else { choices.max(advice.iter().map(|a| self.wide_of(a, &self.fonts.body)).fold(0.0, f32::max) + 2.0) + 32.0 };
        let high = if settings { 309.0 } else if auto { 222.0 } else { 116.0 };
        let left = (middle - wide / 2.0).clamp(10.0, (width - wide - 10.0).max(10.0));
        let r = rect(left, top - high - 18.0, wide, high);
        self.dock.bubble = D2D_RECT_F { bottom: top, ..r };
        self.veil = (size * 1.6).clamp(0.0, 1.0);
        let whole = mix(0.7, 1.0, size);
        self.stretch((middle, r.bottom + 8.0), (whole, whole), 0.0);
        let back = blend(blend(PANEL, self.accent, 0.07), 0xFFFFFF, 0.03);
        self.fill(rect(r.left, r.top + 4.0, wide, high), 20.0, 0x000000, 0.22);
        self.fill(r, 18.0, back, 1.0);
        self.outline(grow(r, -0.5), 17.5, 1.0, 0xFFFFFF, 0.15);
        // The tip that points at the icon
        for i in 0..7 {
            let half = 8.0 - i as f32 * 1.15;
            self.fill(rect(middle - half, r.bottom - 1.0 + i as f32, half * 2.0, 1.2), 0.0, back, 1.0);
        }
        if settings || auto {
            if auto { self.dock_day(r) } else { self.dock_settings(r, open) }
            self.stretch((0.0, 0.0), (1.0, 1.0), 0.0);
            self.veil = 1.0;
            return;
        }
        self.text(self.dock_words(item).2, &self.fonts.strong, rect(r.left + 17.0, r.top + 11.0, wide - 32.0, 22.0), TEXT);
        let picked = self.segments(r.left + 16.0, r.top + 40.0, (wide - 38.0) / labels.len() as f32, &labels, at);
        // About the choice under the pointer, or else the one that is made
        let each = (wide - 38.0) / labels.len() as f32;
        let row = rect(r.left + 19.0, r.top + 40.0, each * labels.len() as f32 - 0.1, 34.0);
        let over = self.input.mouse.filter(|p| open && contains(&row, *p)).map(|p| ((p.0 - row.left) / each) as usize);
        let about = over.unwrap_or(at).min(advice.len() - 1);
        if self.dock.said.0 != about {
            self.dock.said = (about, 0.0);
        }
        self.dock.said.1 += self.motion.dt;
        let came = if self.motion.still { 1.0 } else { settle(self.dock.said.1 / 0.3) };
        self.motion.moving |= came < 1.0;
        let veil = self.veil;
        self.veil *= came;
        self.text(advice[about], &self.fonts.body, rect(r.left + 17.0, r.top + 81.0 + (1.0 - came) * 5.0, wide - 32.0, 22.0), blend(MUTED, TEXT, 0.6));
        self.veil = veil;
        self.stretch((0.0, 0.0), (1.0, 1.0), 0.0);
        self.veil = 1.0;
        if let Some(i) = picked.filter(|_| open) {
            match item {
                Item::Smooth => self.change(shell::ID_FPS + i as u32),
                Item::Sharp => self.change(shell::ID_QUALITY + i as u32),
                Item::Size => self.change(shell::ID_SIZE + i as u32),
                _ => self.switch(shell::ID_H24, i == 1),
            }
        }
    }

    /// What the day will bring.
    fn dock_day(&mut self, r: D2D_RECT_F) {
        let (x, wide) = (r.left + 17.0, r.right - r.left - 34.0);
        self.text("Today", &self.fonts.strong, rect(x, r.top + 11.0, wide, 22.0), TEXT);
        let slot = day::now();
        let now = day::part_of(slot);
        for (i, (part, scene)) in day::PARTS.iter().zip(day::plan(slot)).enumerate() {
            let line = rect(x - 7.0, r.top + 40.0 + i as f32 * 32.0, wide + 14.0, 30.0);
            let lit = (i == now) as u8 as f32;
            self.fill(line, 9.0, self.accent, 0.20 * lit);
            let clock = match part.from {
                h if self.settings.h24 => format!("{h}:00"),
                h if h > 12 => format!("{} pm", h - 12),
                12 => "12 pm".into(),
                h => format!("{h} am"),
            };
            self.text(&clock, &self.fonts.body, rect(x, line.top, 56.0, 30.0), blend(MUTED, self.accent, lit));
            self.text(part.name, &self.fonts.label, rect(x + 60.0, line.top, 90.0, 30.0), TEXT);
            self.text(SCENES[scene].0, &self.fonts.body, rect(x + 152.0, line.top, wide - 152.0, 30.0), blend(MUTED, TEXT, lit));
        }
        self.text("Pick one yourself and it stays until the next.", &self.fonts.small, rect(x, r.bottom - 47.0, wide, 34.0), MUTED);
    }

    fn dock_settings(&mut self, r: D2D_RECT_F, open: bool) {
        let (x, wide) = (r.left + 17.0, r.right - r.left - 34.0);
        self.text("Settings", &self.fonts.strong, rect(x, r.top + 11.0, wide, 22.0), TEXT);
        self.text(&format!("SAGE {}", update::name(update::own())), &self.fonts.right_small, rect(x, r.top + 11.0, wide, 22.0), MUTED);
        let line = |i: usize| r.top + 42.0 + i as f32 * 38.0;
        let used = self.toggle(x, line(0), wide, "Pause when on battery", self.settings.pause_on_battery);
        if used && open {
            self.switch(shell::ID_BATTERY, !self.settings.pause_on_battery);
        }
        let used = self.toggle(x, line(1), wide, "Start with Windows", self.autostart);
        if used && open {
            self.switch(shell::ID_AUTOSTART, !self.autostart);
        }
        if update::own_way() {
            let used = self.toggle(x, line(2), wide, "Look for updates every day", self.settings.updates);
            if used && open {
                self.switch(shell::ID_AUTO_UPDATE, !self.settings.updates);
            }
        } else {
            self.text("The Microsoft Store keeps SAGE up to date.", &self.fonts.body, rect(x, line(2), wide, 34.0), MUTED);
        }
        let y = r.bottom - 142.0;
        self.fill(rect(x, y, wide, 1.0), 0.5, 0xFFFFFF, 0.12);
        self.text("Wallpaper stuck?", &self.fonts.label, rect(x, y + 15.0, wide - 118.0, 20.0), TEXT);
        self.text("Widgets and notes stay.", &self.fonts.small, rect(x, y + 35.0, wide - 118.0, 18.0), MUTED);
        if self.button(rect(r.right - 17.0 - 108.0, y + 17.0, 108.0, 36.0), "Reset", "\u{E72C}", false) && open {
            self.reset();
            self.dock.open = None;
        }
        self.fill(rect(x, r.bottom - 71.0, wide, 1.0), 0.5, 0xFFFFFF, 0.12);
        let half = (wide - 10.0) / 2.0;
        let (words, picture) = if self.running { ("Turn off SAGE", icon::POWER) } else { ("Turn on SAGE", icon::POWER) };
        if self.button(rect(x, r.bottom - 54.0, half, 36.0), words, picture, false) && open {
            if self.running {
                self.change(shell::ID_QUIT);
            } else if self.starting.is_none() {
                self.start();
            }
            self.dock.open = None;
        }
        if self.button(rect(x + half + 10.0, r.bottom - 54.0, half, 36.0), "Website", "\u{E774}", false) && open {
            if !cfg!(test) {
                update::site();
            }
            self.dock.open = None;
        }
    }
}
