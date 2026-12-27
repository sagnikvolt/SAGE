//! The page with the widgets: a tile for each, a small screen with all of them, and what can be set or written in the one that is picked.
use super::frame::{accent, ROWS};
use super::write::Field;
use super::*;
use crate::desk::{self, Mode, CITIES, MODES};

/// The least height of the panel for the picked widget.
const LEAST: f32 = 296.0;
/// By how much the settings may grow beyond `ROWS`.
const WIDER: f32 = 132.0;

/// Their marks in the system's icon font.
const MARKS: [&str; widgets::ALL] = [
    "\u{E823}", "\u{E9D9}", "\u{E83F}", "\u{E8BF}", "\u{E787}", "\u{E70B}", "\u{E73A}",
    "\u{E916}", "\u{E7C1}", "\u{E774}", "\u{E708}", "\u{E81C}", "\u{EB42}", "\u{E8BD}",
];

/// The widgets in the order of the list, in groups.
const GROUPS: [(&str, &[usize]); 3] = [
    ("Essentials", &[widgets::CLOCK, widgets::DATE, widgets::CALENDAR, widgets::BATTERY, widgets::USAGE]),
    ("Get things done", &[widgets::NOTES, widgets::TASKS, widgets::TIMER, widgets::COUNTDOWN]),
    ("Nice to have", &[widgets::WORLD, widgets::MOON, widgets::YEAR, widgets::WATER, widgets::WATER + 1]),
];

/// Where everything is on the page with the widgets.
pub(super) struct Bench {
    list: D2D_RECT_F,
    /// Whether there is room for switches in the list.
    switches: bool,
    panel: D2D_RECT_F,
    pub screen: D2D_RECT_F,
    /// The row of looks: the line above it, its ends, how high a picture is, and what of it can be seen.
    title: f32,
    pub left: f32,
    pub right: f32,
    pub image: f32,
    pub gap: f32,
    pub sides: (f32, f32),
}

impl Bench {
    /// On the way from one to another.
    pub fn between(a: Bench, b: Bench, t: f32) -> Bench {
        if t <= 0.0 { return a }
        if t >= 1.0 { return b }
        let r = |a: D2D_RECT_F, b: D2D_RECT_F| D2D_RECT_F {
            left: mix(a.left, b.left, t), top: mix(a.top, b.top, t), right: mix(a.right, b.right, t), bottom: mix(a.bottom, b.bottom, t),
        };
        Bench {
            list: r(a.list, b.list), switches: b.switches, panel: a.panel, screen: r(a.screen, b.screen),
            title: mix(a.title, b.title, t), left: mix(a.left, b.left, t), right: b.right, image: mix(a.image, b.image, t), gap: b.gap,
            sides: (mix(a.sides.0, b.sides.0, t), b.sides.1),
        }
    }

    /// `folded`: without the settings.
    pub fn new(width: f32, bottom: f32, folded: bool) -> Self {
        const SPACE: f32 = 12.0;
        /// The line above the looks and their names.
        const WORDS: f32 = 32.0 + 30.0;
        let (top, bottom) = (TOP + 2.0, bottom - 6.0);
        let tall = bottom - top;
        let switches = width >= 940.0 || folded;
        let first = if switches { 190.0 } else { 122.0 };
        let beside = PAD + first + 10.0;
        let mut left = if folded { beside + 6.0 } else { beside + ROWS + 16.0 };
        let mut room = width - PAD - left;
        // The looks take what the screen leaves, but never too little
        let least = (tall * 0.135).clamp(58.0, 120.0);
        let screen = room.min((tall - SPACE - WORDS - least) * 16.0 / 9.0);
        let high = screen * 9.0 / 16.0;
        // What the screen cannot use goes to the settings first, and then to both of its sides
        let wider = if folded { 0.0 } else { (room - screen).min(WIDER) };
        (left, room) = (left + wider, room - wider);
        let mut image = (tall - high - SPACE - WORDS).clamp(least, 136.0);
        let mut upper = tall - image - WORDS - SPACE;
        // In a low window the looks are below the screen only, so that the settings keep their room
        let whole = upper >= LEAST || folded;
        if !whole {
            image = image.min((room * 0.62) * 9.0 / 16.0);
            upper = tall - image - WORDS - SPACE;
        }
        let side = if whole { upper } else { tall };
        let over = ((upper - high) / 2.0).max(0.0);
        let start = if whole && !folded { beside } else { left };
        Bench {
            list: rect(PAD, top, first, tall),
            switches,
            panel: rect(beside, top, ROWS + wider, side),
            screen: rect(width - PAD - screen - (room - screen) / 2.0, top + over, screen, high),
            title: top + upper + SPACE,
            left: start,
            right: width - PAD,
            image,
            gap: 14.0,
            sides: (start - 8.0, width),
        }
    }
}

impl App {
    /// Whether this widget is on for the wallpaper that is on.
    pub(super) fn has(&self, kind: usize) -> bool {
        self.settings.shows(kind) && (kind != widgets::BATTERY || widgets::battery().is_some())
    }

    fn set_kind(&mut self, kind: usize, on: bool) {
        if on && !self.settings.widgets {
            self.switch(shell::ID_WIDGETS, true); // wanting one means wanting to see it
        }
        if kind != widgets::CLOCK {
            return self.switch(shell::ID_KIND + kind as u32, on);
        }
        if self.settings.clock != 0 {
            self.last_clock = self.settings.clock;
        }
        self.change(shell::ID_CLOCK + if on { self.last_clock as u32 } else { 0 });
    }

    pub(super) fn pick(&mut self, kind: usize) {
        if self.picked == kind {
            return;
        }
        self.stop_writing();
        (self.picked, self.picked_age, self.choosing) = (kind, 0.0, None);
        (self.roll, self.roll_to) = (Spring::default(), 0.0);
        self.undo = None;
        self.clocks = Clocks::default();
        self.strip_find = true;
        // Only the looks below come in again
        self.cards = [Card::default(); CARDS];
    }

    /// How far the text or the list in the panel is rolled up.
    pub(super) fn rolled(&mut self) -> f32 {
        let most = self.roll_area.map_or(0.0, |a| a.1);
        self.roll_to = self.roll_to.clamp(0.0, most);
        self.motion.go(&mut self.roll, self.roll_to, 18.0, 0.1)
    }

    /// Chooses a look for the picked widget.
    pub(super) fn choose_look(&mut self, look: usize) {
        let kind = self.picked;
        if kind == widgets::CLOCK {
            if !self.settings.widgets {
                self.switch(shell::ID_WIDGETS, true);
            }
            return self.change(shell::ID_CLOCK + 1 + look as u32);
        }
        self.change(shell::ID_STYLE + (kind * 16 + look) as u32);
        if !self.has(kind) || !self.settings.widgets {
            self.set_kind(kind, true);
        }
    }

    /// Laid out like a video editor: the widgets and what can be set at the left, the screen at the top right, and
    /// the looks in a row below. Returns where the cards begin.
    pub(super) fn widget_page(&mut self, bench: &Bench, page: f32, unit: f32, fold: f32) -> f32 {
        let arrived = if self.motion.still { 1.0 } else { settle(((self.tab_age - 0.09) / 0.45).max(0.0)) };
        self.picked_age += self.motion.dt;
        let screen = bench.screen;

        // The small screen
        let alpha = ((page - 0.9) * 10.0).clamp(0.0, 1.0) * if self.growing.is_some() { 0.0 } else { 1.0 };
        let size = (((screen.right - screen.left) * unit).round() as u32, ((screen.bottom - screen.top) * unit).round() as u32);
        if self.stage.size != size {
            self.stage.resize(size, widgets::free(size));
        }
        self.use_stage(screen, unit, alpha > 0.8);
        // A look is tried on as soon as the mouse rests on it
        const RESTS: f32 = 0.14;
        let mut worn = self.settings;
        let tried = self.trying.filter(|t| t.0 != self.look_of() || !self.has(self.picked));
        self.motion.moving |= tried.is_some_and(|t| t.1 <= RESTS);
        let tried = tried.filter(|t| t.1 > RESTS && (self.picked != widgets::BATTERY || widgets::battery().is_some()));
        if let Some((look, _)) = tried {
            self.wear(&mut worn, look);
        }
        let mut want = Want::new(&worn, Show::unit(size), None);
        if let Some(hand) = self.hand.as_ref().filter(|h| h.moved) {
            // Stretched while a corner is pulled, painted once that is over
            want.sizes[hand.kind] = hand.before.sizes[hand.kind][self.settings.scene];
        }
        let there = want.shown;
        let _ = self.stage.update(&self.gpu, &self.settings, want);
        self.motion.moving |= self.stage.busy() || self.stage.lively() || self.stage.gliding();
        // They come once the screen has arrived
        self.stage_at = Some(((screen.left * unit, screen.top * unit), alpha));

        let rise = (1.0 - arrived) * 14.0;
        let down = |r: D2D_RECT_F| D2D_RECT_F { top: r.top + rise, bottom: r.bottom + rise, ..r };
        self.pointed = None;

        // The list of all widgets
        let list = down(bench.list);
        self.veil = arrived;
        self.fill(list, 14.0, PANEL, 0.55);
        self.fill(list, 14.0, 0xFFFFFF, 0.05);
        self.outline(grow(list, -0.5), 14.0, 1.0, 0xFFFFFF, 0.07);
        // With their names if there is room, or else only a little apart
        let named = list.bottom - list.top >= 380.0;
        let head = if named { 24.0 } else { 7.0 };
        let heads = if named { GROUPS.len() } else { GROUPS.len() - 1 } as f32;
        let high = ((list.bottom - list.top - 12.0 - heads * head) / widgets::ALL as f32).min(38.0);
        let mut y = list.top + 6.0;
        let mut rows = [0.0; widgets::ALL];
        for (i, (name, kinds)) in GROUPS.iter().enumerate() {
            if named {
                self.text(name, &self.fonts.small, rect(list.left + 15.0, y + 3.0, list.right - list.left - 20.0, head - 3.0), blend(MUTED, self.accent, 0.35));
            }
            if i > 0 {
                self.fill(rect(list.left + 14.0, y + if named { 1.0 } else { 3.0 }, list.right - list.left - 28.0, 1.0), 0.0, 0xFFFFFF, 0.08);
            }
            y += if named || i > 0 { head } else { 0.0 };
            for &kind in *kinds {
                rows[kind] = y;
                y += high;
            }
        }
        let place = |kind: usize| rect(list.left + 6.0, rows[kind], list.right - list.left - 12.0, high);
        // The mark glides to the one that is picked
        let y = self.motion.ease(key("picked", 1), rows[self.picked] - list.top, 20.0) + list.top;
        let mark = grow(rect(list.left + 6.0, y, list.right - list.left - 12.0, high), -0.5);
        self.fill(mark, 9.0, self.accent, 0.20);
        self.outline(mark, 9.0, 1.4, self.accent, 0.85);
        for kind in GROUPS.iter().flat_map(|g| g.1.iter().copied()) {
            // One after another
            let late = if self.motion.still { 1.0 } else { settle(((self.tab_age - 0.10 - kind as f32 * 0.02) / 0.45).max(0.0)) };
            self.motion.moving |= late < 1.0;
            let r = place(kind);
            self.veil = late;
            self.tile(rect(r.left - (1.0 - late) * 14.0, r.top, r.right - r.left, high), kind, bench.switches);
        }

        if fold < 0.98 {
            // It leaves to the left, before the screen gets there
            let there = (1.0 - fold * 2.2).clamp(0.0, 1.0);
            let mut r = down(bench.panel);
            (r.left, r.right) = (r.left - fold * 40.0, r.right - fold * 40.0);
            if there > 0.0 {
                self.panel(r, arrived * there, !bench.switches);
            }
        } else {
            self.roll_area = None;
        }

        // On the small screen: the one that is picked or under the mouse, and a click picks it
        self.veil = alpha;
        let areas: Vec<_> = self.stage.seen().into_iter().map(|(kind, a)| {
            (kind, rect(screen.left + a[0] / unit, screen.top + a[1] / unit, (a[2] - a[0]) / unit, (a[3] - a[1]) / unit))
        }).collect();
        for (kind, r) in areas {
            let response = self.widget(grow(r, 4.0));
            let lit = (response.hover || self.pointed == Some(kind)) && there[kind];
            let lit = self.motion.ease(key("pointed", kind), if lit { 1.0 } else { 0.0 }, 14.0);
            let picked = self.motion.ease(key("picked on", kind), (self.picked == kind) as u8 as f32, 12.0);
            let strong = if self.hand.is_some() { picked * 0.42 } else { lit.max(picked * 0.42) };
            if strong > 0.01 {
                self.outline(grow(r, 7.0 - 3.0 * strong), 8.0, 1.0 + lit, self.accent, strong);
            }
            if response.clicked {
                self.pick(kind);
            }
        }

        self.draw_stage(screen, unit, alpha);

        // And its looks
        self.veil = arrived;
        let at = bench.title + rise;
        let said = self.stage_words(tried.is_some());
        let mut name = format!("Looks for {}", widgets::KINDS[self.picked].0);
        let urgent = tried.is_some() || self.bench.sure > 0.0 || self.hand.as_ref().is_some_and(|h| h.moved);
        if urgent && self.wide_of(&name, &self.fonts.strong) + self.wide_of(said.last().unwrap(), &self.fonts.body) + 94.0 > bench.right - bench.left {
            name = said.last().unwrap().clone(); // no room for both
        }
        self.text(&name, &self.fonts.strong, rect(bench.left, at, bench.right - bench.left, 26.0), TEXT);
        let x = bench.left + self.wide_of(&name, &self.fonts.strong) + 14.0;
        if let Some(words) = said.iter().find(|w| **w != name && x + self.wide_of(w, &self.fonts.body) < bench.right - 80.0) {
            self.text(words, &self.fonts.body, rect(x, at, bench.right - x, 26.0), blend(MUTED, TEXT, 0.4));
        }
        // Two buttons to slide them, for as long as there is more on that side
        for (right, sign, name) in [(bench.right - 34.0, icon::BACK, "looks back"), (bench.right, icon::NEXT, "looks on")] {
            let on = name == "looks on";
            let more = if on { self.strip_to < self.strip_most - 1.0 } else { self.strip_to > 1.0 };
            self.veil = arrived * mix(0.35, 1.0, self.motion.ease(key(name, 3), more as u8 as f32, 12.0)) * if self.strip_most > 0.0 { 1.0 } else { 0.0 };
            if self.strip_most > 0.0 && self.tiny(rect(right - 28.0, at, 28.0, 26.0), sign, name) {
                let by = (bench.right - bench.left) * 0.7;
                self.scroll_by(if on { by } else { -by });
            }
        }
        self.veil = 1.0;
        bench.title + 32.0
    }

    /// Puts a look of the picked widget on these settings only.
    fn wear(&self, s: &mut Settings, look: usize) {
        let kind = self.picked;
        if kind == widgets::CLOCK {
            shell::apply(shell::ID_CLOCK + 1 + look as u32, s);
        } else {
            shell::apply(shell::ID_STYLE + (kind * 16 + look) as u32, s);
            shell::apply(shell::ID_KIND + kind as u32 | shell::SET_ON, s);
        }
        s.widgets = true;
    }

    /// How far the row of looks has slid.
    pub(super) fn slide(&mut self, bench: &Bench, count: usize, card: f32) -> f32 {
        let room = bench.right - bench.left;
        self.strip_most = (count as f32 * (card + bench.gap) - bench.gap - room).max(0.0);
        if std::mem::take(&mut self.strip_find) {
            // Another widget: at once where its look is
            let at = self.look_of().min(count) as f32 * (card + bench.gap);
            self.strip_to = (at - (room - card) / 2.0).clamp(0.0, self.strip_most);
            self.strip = Spring::new(self.strip_to);
        }
        self.strip_to = self.strip_to.clamp(0.0, self.strip_most);
        self.motion.go(&mut self.strip, self.strip_to, 13.0, 0.08)
    }

    /// Mark, name and a small switch in one line. The line picks the widget, its switch also turns it on.
    fn tile(&mut self, r: D2D_RECT_F, kind: usize, switch: bool) {
        let can = kind != widgets::BATTERY || widgets::battery().is_some();
        let on = self.has(kind);
        let response = self.widget(r);
        let middle = (r.top + r.bottom) / 2.0;
        let knob = rect(r.right - 42.0, r.top, 42.0, r.bottom - r.top);
        let used = if switch { self.widget(knob) } else { Response::default() };
        if response.hover || response.focus {
            self.pointed = Some(kind);
        }
        let lit = self.motion.ease(key("tile on", kind), on as u8 as f32, 12.0);
        let hover = self.motion.ease(key("tile over", kind), response.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key("tile down", kind), response.down as u8 as f32, 24.0);
        let picked = self.motion.ease(key("tile picked", kind), (self.picked == kind) as u8 as f32, 14.0);
        let master = self.motion.ease(key("widgets on", 0), self.settings.widgets as u8 as f32, 12.0);
        let veil = self.veil;
        self.veil *= mix(0.6, 1.0, master) * if can { 1.0 } else { 0.5 };
        self.fill(grow(r, -1.0 - press), 9.0, 0xFFFFFF, 0.07 * hover);
        self.text(MARKS[kind], &self.fonts.mark, rect(r.left + 9.0, middle - 9.0, 18.0, 18.0), blend(MUTED, self.accent, lit));
        let room = if switch { 82.0 } else { 34.0 };
        let small = r.bottom - r.top < 26.0;
        let font = if small { &self.fonts.small } else { &self.fonts.label };
        self.text(widgets::KINDS[kind].0, font, rect(r.left + 34.0, r.top, r.right - r.left - room, r.bottom - r.top), blend(MUTED, TEXT, lit.max(hover).max(picked)));
        if switch {
            let over = self.motion.ease(key("knob over", kind), used.hover as u8 as f32, 16.0);
            let track = rect(r.right - 36.0, middle - 8.0, 28.0, 16.0);
            self.switch_mark(key("tile switch", kind), track, on, over, used.down as u8 as f32);
            self.focus_ring(grow(track, 1.0), 8.0, &used);
        }
        self.veil = veil;
        self.focus_ring(grow(r, -3.0), 7.0, &response);
        if used.clicked && can {
            self.set_kind(kind, !(on && self.settings.widgets));
        }
        if response.clicked || used.clicked {
            self.pick(kind);
        }
    }

    /// Everything about the picked widget.
    /// `switch`: whether it can be turned on here, as the list has no room for that.
    fn panel(&mut self, r: D2D_RECT_F, shown: f32, switch: bool) {
        let kind = self.picked;
        let on = self.has(kind);
        let power = widgets::battery();
        let can = kind != widgets::BATTERY || power.is_some();
        self.veil = shown;
        self.fill(r, 14.0, PANEL, 0.55);
        self.fill(r, 14.0, 0xFFFFFF, 0.05);
        self.outline(grow(r, -0.5), 14.0, 1.0, 0xFFFFFF, 0.07);

        // The words of another widget come up softly
        let came = if self.motion.still { 1.0 } else { settle(self.picked_age / 0.38) };
        self.motion.moving |= came < 1.0;
        let about = match kind {
            widgets::CLOCK => "Always the right time",
            widgets::USAGE => "How hard your PC works",
            widgets::BATTERY if !can => "This PC has none",
            widgets::BATTERY => "How much is left",
            widgets::DATE => "Today, large and clear",
            widgets::CALENDAR => "The whole month",
            widgets::NOTES => "Things to remember",
            widgets::TASKS => "Tick them on the desktop too",
            widgets::TIMER => "Click it on the desktop to start",
            widgets::COUNTDOWN => "Days until a big day",
            widgets::WORLD => "What time it is far away",
            widgets::MOON => "As it looks tonight",
            widgets::YEAR => "How far this year has come",
            widgets::WATER => "Click it for every glass",
            _ => "Kind words, new every day",
        };
        self.veil = shown * came;
        let slide = (1.0 - came) * 10.0;
        let rows = r.right - r.left;
        let top = rect(r.left, r.top + 2.0 + slide, rows, 54.0);
        if !switch {
            self.text(widgets::KINDS[kind].0, &self.fonts.strong, rect(top.left + 16.0, top.top + 7.0, rows - 32.0, 21.0), TEXT);
            self.text(about, &self.fonts.small, rect(top.left + 16.0, top.top + 27.0, rows - 32.0, 18.0), MUTED);
        } else if self.row(top, widgets::KINDS[kind].0, about, on && self.settings.widgets, can) {
            self.set_kind(kind, !(on && self.settings.widgets));
        }
        self.fill(rect(r.left + 16.0, r.top + 57.0, rows - 32.0, 1.0), 0.0, 0xFFFFFF, 0.08);
        let inside = D2D_RECT_F { left: r.left + 16.0, top: r.top + 68.0 + slide, right: r.right - 16.0, bottom: r.bottom - 62.0 + slide };
        self.roll_area = None;
        if let Some(slot) = self.choosing.filter(|_| kind == widgets::WORLD) {
            self.cities(D2D_RECT_F { bottom: r.bottom - 10.0, ..inside }, slot);
            self.veil = 1.0;
            return;
        }
        match kind {
            widgets::CLOCK => {
                let date = self.settings.date;
                if self.toggle(inside.left, inside.top, rows - 32.0, "Show the day below it", date) {
                    self.switch(shell::ID_DATE, !date);
                }
                self.say("Every wallpaper has its own clock. There are 21 more below.", inside, 46.0);
            }
            widgets::USAGE => {
                let all = self.settings.bars == crate::ALL_BARS;
                if self.toggle(inside.left, inside.top, rows - 32.0, "On every wallpaper", all) {
                    self.switch(shell::ID_ALL_BARS, !all);
                }
                self.say("Graphics, processor and memory, as they are right now. Full bars mean your PC is busy.", inside, 46.0);
            }
            widgets::BATTERY => {
                let (large, small) = match power {
                    Some(b) if b.charging => (format!("{} %", b.percent), "It is charging."),
                    Some(b) => (format!("{} %", b.percent), "It runs on battery."),
                    None => ("No battery".to_string(), "This PC always runs on mains power."),
                };
                self.large(&large, inside);
                self.say(small, inside, 58.0);
            }
            widgets::DATE => {
                let day = desk::time_of(desk::today());
                self.large(&desk::named(&day, w!("d MMMM")), inside);
                self.say(&desk::named(&day, w!("dddd, yyyy")), inside, 58.0);
            }
            widgets::CALENDAR => {
                self.text("The week starts on", &self.fonts.body, rect(inside.left, inside.top, 200.0, 24.0), MUTED);
                let monday = desk::held().monday;
                let wide = (rows - 38.0) / 2.0;
                if let Some(i) = self.segments(inside.left, inside.top + 30.0, wide, &["Sunday", "Monday"].map(String::from), monday as usize) {
                    desk::change(|d| d.monday = i == 1);
                }
                self.say("Today is always marked.", inside, 80.0);
            }
            widgets::NOTES => self.field(inside, Field::Note, "Write anything here. It shows on your desktop at once."),
            widgets::TASKS => self.tasks(inside),
            widgets::TIMER => self.timer(inside),
            widgets::COUNTDOWN => self.countdown(inside),
            widgets::WORLD => {
                let now = clock::Now::get(&self.settings);
                for slot in 0..3 {
                    let city = desk::held().cities[slot];
                    let line = rect(inside.left - 6.0, inside.top + slot as f32 * 50.0, rows - 20.0, 44.0);
                    let response = self.widget(line);
                    let hover = self.motion.ease(key("city", slot), response.hover as u8 as f32, 16.0);
                    self.fill(line, CONTROL, 0xFFFFFF, 0.05 + 0.07 * hover);
                    self.text(CITIES[city].0, &self.fonts.strong, rect(line.left + 12.0, line.top, 130.0, 44.0), TEXT);
                    if let Some(t) = desk::prepared().then(|| desk::there(city)).flatten() {
                        self.text(&now.of(&t), &self.fonts.strong, rect(line.right - 122.0, line.top, 64.0, 44.0), self.accent);
                    }
                    self.text(icon::NEXT, &self.fonts.small_icon, rect(line.right - 30.0 + 2.0 * hover, line.top, 20.0, 44.0), MUTED);
                    self.focus_ring(line, CONTROL, &response);
                    if response.clicked {
                        (self.choosing, self.picked_age) = (Some(slot), 0.0);
                    }
                }
            }
            widgets::MOON => {
                self.large(desk::moon_name(desk::moon(desk::today())), inside);
                self.say("The widget draws its light and shadow for every single night.", inside, 58.0);
            }
            widgets::YEAR => {
                let [y, ..] = desk::today();
                let (gone, all) = (desk::days(desk::today()) - desk::days([y, 1, 1]), desk::days([y + 1, 1, 1]) - desk::days([y, 1, 1]));
                self.large(&format!("{} %", gone * 100 / all), inside);
                let left = all - gone;
                self.say(&format!("of {y} is over. {left} {} to go.", if left == 1 { "day" } else { "days" }), inside, 58.0);
            }
            widgets::WATER => self.water(inside),
            _ => {
                let words = desk::line(desk::today());
                self.text(words, &self.fonts.quote, D2D_RECT_F { top: inside.top + 4.0, ..inside }, TEXT);
                self.say("Tomorrow brings another one.", inside, 88.0);
            }
        }

        // Its colour
        let y = r.bottom - 54.0 + slide;
        self.veil = shown * came;
        let tint = self.settings.tints[kind] as usize;
        self.text("Colour", &self.fonts.small, rect(inside.left, y, 80.0, 18.0), MUTED);
        self.text(widgets::TINTS[tint].0, &self.fonts.right_small, rect(inside.left + 80.0, y, rows - 112.0, 18.0), TEXT);
        let step = (rows - 32.0 - 20.0) / (widgets::TINTS.len() - 1) as f32;
        for (i, (_, rgb)) in widgets::TINTS.into_iter().enumerate() {
            let (x, y) = (inside.left + 10.0 + i as f32 * step, y + 33.0);
            let response = self.widget(rect(x - step / 2.0, y - 14.0, step, 28.0));
            let hover = self.motion.ease(key("tint over", i), response.hover as u8 as f32, 16.0);
            let chosen = self.motion.ease(key("tint", i), (tint == i) as u8 as f32, 16.0);
            let r = 9.0 + 1.2 * hover - 1.8 * chosen;
            self.fill(rect(x - r, y - r, 2.0 * r, 2.0 * r), r, if rgb == 0 { accent(self.scene) } else { rgb }, 1.0);
            if rgb == 0 {
                self.text(icon::SPARK, &self.fonts.small_icon, rect(x - 9.0, y - 9.0, 18.0, 18.0), PANEL);
            }
            self.outline(rect(x - 10.5, y - 10.5, 21.0, 21.0), 10.5, 1.8, TEXT, chosen);
            self.focus_ring(rect(x - 10.0, y - 10.0, 20.0, 20.0), 10.0, &response);
            if response.clicked {
                self.change(shell::ID_TINT + (kind * 16 + i) as u32);
                self.clocks.key = None;
            }
        }
        self.veil = 1.0;
    }

    fn large(&self, words: &str, r: D2D_RECT_F) {
        self.text(words, &self.fonts.large, rect(r.left - 1.0, r.top + 4.0, r.right - r.left + 8.0, 44.0), TEXT);
    }

    /// A few words that may take several lines.
    fn say(&self, words: &str, r: D2D_RECT_F, down: f32) {
        self.text(words, &self.fonts.area, D2D_RECT_F { top: r.top + down, bottom: r.bottom + 6.0, ..r }, MUTED);
    }

    /// A small button with a sign, which goes on while it is held.
    pub(super) fn tiny(&mut self, r: D2D_RECT_F, sign: &str, name: &str) -> bool {
        let response = self.widget(r);
        let id = key(name, 9);
        let hover = self.motion.ease(key(name, 1), response.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key(name, 2), response.down as u8 as f32, 26.0);
        let shown = grow(r, -press);
        self.fill(shown, 8.0, 0xFFFFFF, 0.08 + 0.10 * hover);
        self.text(sign, &self.fonts.small_icon, r, blend(MUTED, TEXT, hover));
        self.focus_ring(r, 8.0, &response);
        let mut again = false;
        if response.down {
            if self.hold.0 != id {
                self.hold = (id, 0.0, 0);
            }
            self.hold.1 += self.motion.dt;
            let due = if self.hold.1 > 0.45 { ((self.hold.1 - 0.45) / 0.075) as u32 + 1 } else { 0 };
            again = due > self.hold.2;
            self.hold.2 = due;
            self.motion.moving = true;
        } else if self.hold.0 == id {
            let held = std::mem::take(&mut self.hold).2 > 0;
            return response.clicked && !held;
        }
        again || response.clicked
    }

    fn tasks(&mut self, r: D2D_RECT_F) {
        let all = desk::held();
        let full = all.tasks.len() >= desk::MOST_TASKS && !all.tasks.iter().any(|t| t.done);
        let line = rect(r.left, r.top, r.right - r.left, 34.0);
        self.field(line, Field::Task, if full { "Tick one first: the list is full" } else { "Add a task and press Enter" });
        // Makes room for the offer to bring a task back
        let offer = self.motion.ease(key("undo", 0), self.undo.is_some() as u8 as f32, 15.0);
        let list = D2D_RECT_F { left: r.left - 6.0, top: r.top + 40.0, right: r.right + 6.0, bottom: r.bottom + 2.0 - 42.0 * offer };
        const HIGH: f32 = 28.0;
        self.roll_area = Some((list, (all.tasks.len() as f32 * HIGH - (list.bottom - list.top)).max(0.0)));
        let rolled = self.rolled();
        let gap = {
            let mut spring = self.gap.1;
            let at = self.motion.go(&mut spring, 0.0, 17.0, 0.002);
            self.gap.1 = spring;
            at
        };
        let veil = self.veil;
        if all.tasks.is_empty() {
            self.say("Nothing to do. Enjoy it, or write the first one above.", r, 48.0);
        }
        let outer = self.clip;
        let inner = D2D_RECT_F { top: list.top.max(outer.map_or(0.0, |c| c.top)), bottom: list.bottom.min(outer.map_or(1e5, |c| c.bottom)), ..list };
        self.clip = Some(inner);
        unsafe { self.dc.PushAxisAlignedClip(&list, D2D1_ANTIALIAS_MODE_ALIASED) };
        let mut act = None;
        for (i, task) in all.tasks.iter().enumerate() {
            // The rows below a task that went or came back move up or down to their places
            let back = self.gap.2 && i == self.gap.0;
            let late = if back || i < self.gap.0 { 0.0 } else { gap * HIGH };
            self.veil = if back { veil * (1.0 + gap) } else { veil };
            let line = rect(list.left, list.top + i as f32 * HIGH - rolled + late, list.right - list.left, HIGH);
            let response = self.widget(line);
            let cross = rect(line.right - 28.0, line.top, 26.0, HIGH);
            let gone = self.widget(cross);
            let hover = self.motion.ease(key("task", i), response.hover as u8 as f32, 18.0);
            let done = self.motion.ease(key("task done", i), task.done as u8 as f32, 14.0);
            self.fill(grow(line, -1.0), 7.0, 0xFFFFFF, 0.07 * hover);
            let (x, y) = (line.left + 16.0, line.top + HIGH / 2.0);
            self.outline(rect(x - 7.0, y - 7.0, 14.0, 14.0), 7.0, 1.4, blend(MUTED, self.accent, done), 0.8);
            let size = 7.6 * done;
            self.fill(rect(x - size, y - size, 2.0 * size, 2.0 * size), size, self.accent, done);
            if done > 0.3 {
                self.text(icon::CHECK, &self.fonts.small_icon, rect(x - 9.0, y - 9.0, 18.0, 18.0), self.on_accent());
            }
            let words = rect(line.left + 32.0, line.top, line.right - line.left - 60.0, HIGH);
            self.text(&task.text, &self.fonts.body, words, blend(TEXT, blend(PANEL, MUTED, 0.75), done));
            if done > 0.0 {
                // The line is drawn through the words as they are ticked
                let wide = self.width_of(&task.text).min(words.right - words.left);
                self.fill(rect(words.left, y, wide * done, 1.2), 0.0, MUTED, 0.8);
            }
            let over = self.motion.ease(key("task gone", i), gone.hover as u8 as f32, 18.0);
            self.text(icon::CROSS, &self.fonts.small_icon, cross, blend(blend(PANEL, MUTED, hover.max(over)), TEXT, over));
            self.focus_ring(grow(line, -3.0), 6.0, &response);
            self.focus_ring(grow(cross, -4.0), 6.0, &gone);
            if gone.clicked {
                act = Some((i, true));
            } else if response.clicked {
                act = Some((i, false));
            }
        }
        unsafe { self.dc.PopAxisAlignedClip() };
        self.clip = outer;
        self.veil = veil;
        self.offer_undo(r, offer);
        if let Some((i, gone)) = act {
            let mut taken = None;
            desk::change(|d| {
                if gone && i < d.tasks.len() {
                    taken = Some(d.tasks.remove(i));
                } else if let Some(t) = d.tasks.get_mut(i) {
                    t.done = !t.done;
                }
            });
            if let Some(task) = taken {
                self.undo = Some((i, task, 0.0));
                self.open_gap(i, 1.0);
            }
        }
    }

    /// The rows from here on belong to other tasks now: they glide to their places, and their ticks do not move.
    fn open_gap(&mut self, row: usize, by: f32) {
        self.gap = (row, Spring::new(if self.motion.still { 0.0 } else { by }), by < 0.0);
        for i in row..=desk::MOST_TASKS {
            self.motion.springs.remove(&key("task done", i));
        }
        self.motion.moving = true;
    }

    /// For a few seconds, a removed task can come back with one click.
    fn offer_undo(&mut self, r: D2D_RECT_F, offer: f32) {
        const STAYS: f32 = 7.0;
        let Some((row, task, age)) = self.undo.clone() else { return };
        let bar = rect(r.left - 4.0, r.bottom - 32.0 + (1.0 - offer) * 12.0, r.right - r.left + 8.0, 32.0);
        let over = self.input.mouse.is_some_and(|p| contains(&bar, p));
        let place = rect(bar.right - 66.0, bar.top + 3.0, 62.0, 26.0);
        let used = self.widget(place);
        // It waits for as long as the mouse is on it
        let age = if over || used.focus { age.min(STAYS - 1.5) } else { age + self.motion.dt };
        self.undo = (age < STAYS).then(|| (row, task.clone(), age));
        self.motion.moving = true;
        let hover = self.motion.ease(key("undo over", 0), used.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key("undo down", 0), used.down as u8 as f32, 26.0);
        let veil = self.veil;
        self.veil *= offer * ((STAYS - age) / 0.3).clamp(0.0, 1.0);
        self.fill(bar, 9.0, 0xFFFFFF, 0.09);
        self.text("Task removed", &self.fonts.body, rect(bar.left + 12.0, bar.top, place.left - bar.left - 16.0, 32.0), TEXT);
        self.fill(grow(place, hover * 0.6 - press * 1.6), 7.0, self.accent, 0.16 + 0.16 * hover);
        self.text("Undo", &self.fonts.centered, place, blend(self.accent, TEXT, 0.35 + 0.4 * hover));
        self.focus_ring(grow(place, -2.0), 6.0, &used);
        self.veil = veil;
        if used.clicked {
            self.undo = None;
            let mut at = row;
            desk::change(|d| {
                at = row.min(d.tasks.len());
                if d.tasks.len() < desk::MOST_TASKS {
                    d.tasks.insert(at, task);
                }
            });
            self.open_gap(at, -1.0);
        }
    }

    /// How wide one line of the usual text is.
    pub(super) fn width_of(&self, words: &str) -> f32 {
        let words: Vec<u16> = words.encode_utf16().collect();
        let mut size = DWRITE_TEXT_METRICS::default();
        unsafe {
            if let Ok(l) = self.fonts.write.CreateTextLayout(&words, &self.fonts.body, 1e5, 30.0) {
                let _ = l.GetMetrics(&mut size);
            }
        }
        size.widthIncludingTrailingWhitespace
    }

    fn timer(&mut self, r: D2D_RECT_F) {
        let now = desk::now();
        let t = desk::held().timer;
        let wide = r.right - r.left;
        let mode = MODES.iter().position(|&m| m == t.mode).unwrap_or(0);
        if let Some(i) = self.segments(r.left, r.top, (wide - 6.0) / 3.0, &["Focus", "Timer", "Stopwatch"].map(String::from), mode) {
            desk::change(|d| d.timer.reset(MODES[i]));
        }
        let middle = rect(r.left, r.top + 38.0, wide, 52.0);
        self.text(&t.text(now), &self.fonts.digits, middle, TEXT);
        let started = t.running.is_some() || t.rest != t.whole();
        if t.mode == Mode::Timer && !started {
            for (by, x, sign, name) in [(-1i32, r.left, icon::LESS, "less time"), (1, r.right - 32.0, icon::MORE, "more time")] {
                if self.tiny(rect(x, r.top + 48.0, 32.0, 32.0), sign, name) {
                    desk::change(|d| {
                        let m = d.timer.minutes as i32;
                        let step = if m + by.min(0) < 10 { 1 } else if m + by.min(0) < 60 { 5 } else { 15 };
                        d.timer.minutes = ((m + by * step).div_euclid(step) * step).clamp(1, 600) as u32;
                        d.timer.reset(Mode::Timer);
                    });
                }
            }
        }
        let about = match t.mode {
            Mode::Focus if t.round % 2 == 0 => format!("Focus {} of 4", t.round / 2 % 4 + 1),
            Mode::Focus => t.name().to_string(),
            Mode::Timer => "A message tells you when it is over".to_string(),
            Mode::Stopwatch => "Counts up".to_string(),
        };
        self.text(&about, &self.fonts.centered_small, rect(r.left, r.top + 86.0, wide, 18.0), MUTED);
        let y = r.bottom - 32.0;
        let label = if t.running.is_some() { ("Pause", icon::PAUSE) } else if started { ("Go on", icon::PLAY) } else { ("Start", icon::PLAY) };
        if self.button(rect(r.left, y, (wide - 8.0) / 2.0, 36.0), label.0, label.1, t.running.is_none()) {
            desk::change(|d| d.timer.toggle(desk::now()));
            if !self.has(widgets::TIMER) || !self.settings.widgets {
                self.set_kind(widgets::TIMER, true); // it is the desktop's timer
            }
        }
        if self.button(rect(r.left + (wide + 8.0) / 2.0, y, (wide - 8.0) / 2.0, 36.0), "Reset", icon::AGAIN, false) {
            desk::change(|d| d.timer.reset(d.timer.mode));
        }
    }

    fn countdown(&mut self, r: D2D_RECT_F) {
        let wide = r.right - r.left;
        self.field(rect(r.left, r.top, wide, 34.0), Field::DayName, "What are you waiting for?");
        let d = desk::held();
        let day = desk::time_of(d.day);
        let part = (wide - 16.0) / 3.0;
        for (i, (part_of, text)) in [(2, d.day[2].to_string()), (1, desk::named(&day, w!("MMM"))), (0, d.day[0].to_string())].into_iter().enumerate() {
            let x = r.left + i as f32 * (part + 8.0);
            let y = r.top + 44.0;
            self.fill(rect(x, y, part, 74.0), CONTROL, 0xFFFFFF, 0.05);
            for (by, top, sign, name) in [(1, y + 2.0, icon::UP, "day up"), (-1, y + 50.0, icon::DOWN, "day down")] {
                if self.tiny(rect(x + 2.0, top, part - 4.0, 22.0), sign, &format!("{name}{i}")) {
                    desk::change(|d| d.shift_day(part_of, by));
                }
            }
            self.text(&text, &self.fonts.centered, rect(x, y + 24.0, part, 26.0), TEXT);
        }
        let left = desk::days(d.day) - desk::days(desk::today());
        let words = match left {
            0 => "That is today!".to_string(),
            1 => "That is tomorrow.".to_string(),
            -1 => "That was yesterday.".to_string(),
            2.. => format!("{left} days from now, on a {}.", desk::named(&day, w!("dddd"))),
            _ => format!("{} days ago, on a {}.", -left, desk::named(&day, w!("dddd"))),
        };
        self.text(&words, &self.fonts.centered_small, rect(r.left, r.top + 124.0, wide, 22.0), MUTED);
    }

    /// A list to choose a city from.
    fn cities(&mut self, r: D2D_RECT_F, slot: usize) {
        let rows = CITIES.len().div_ceil(2);
        let high = ((r.bottom - r.top) / rows as f32).min(26.0);
        let wide = (r.right - r.left) / 2.0;
        let now = desk::held().cities[slot];
        for (i, (name, _)) in CITIES.into_iter().enumerate() {
            let line = rect(r.left - 6.0 + (i / rows) as f32 * (wide + 6.0), r.top - 4.0 + (i % rows) as f32 * high, wide, high);
            let response = self.widget(line);
            let hover = self.motion.ease(key("choose", i), response.hover as u8 as f32, 22.0);
            let on = (i == now) as u8 as f32;
            self.fill(line, 6.0, self.accent, 0.22 * on);
            self.fill(line, 6.0, 0xFFFFFF, 0.10 * hover);
            self.text(name, &self.fonts.small, rect(line.left + 9.0, line.top, wide - 12.0, high), blend(MUTED, TEXT, hover.max(on)));
            self.focus_ring(grow(line, -2.0), 5.0, &response);
            if response.clicked {
                desk::change(|d| d.cities[slot] = i);
                (self.choosing, self.picked_age) = (None, 0.0);
            }
        }
    }

    fn water(&mut self, r: D2D_RECT_F) {
        let drunk = desk::held().drunk(desk::today());
        self.large(&format!("{drunk} of {}", desk::GLASSES), r);
        let step = (r.right - r.left) / desk::GLASSES as f32;
        for i in 0..desk::GLASSES {
            let place = rect(r.left + i as f32 * step, r.top + 54.0, step, 36.0);
            let response = self.widget(place);
            let full = self.motion.ease(key("glass", i as usize), (i < drunk) as u8 as f32, 14.0);
            let hover = self.motion.ease(key("glass over", i as usize), response.hover as u8 as f32, 18.0);
            let drop = rect(place.left - 4.0, place.top - 2.0 * hover, step + 8.0, 36.0);
            self.text("\u{EB42}", &self.fonts.drop, drop, blend(PANEL, MUTED, 0.45 + 0.3 * hover));
            // It fills from below, and the water leans to and fro until it is calm
            let calm = self.motion.ease(key("glass calm", i as usize), (i < drunk) as u8 as f32, 5.0);
            let lean = (full - calm) * 7.0 * (self.wall * 11.0).sin();
            let (low, high) = (drop.top + 31.0, drop.top + 5.0);
            let parts = if full <= 0.0 { 0 } else if (full - calm).abs() < 0.004 { 1 } else { 12 };
            for n in 0..parts {
                let side = |n: i32| drop.left + (drop.right - drop.left) * n as f32 / parts as f32;
                let across = if parts == 1 { 0.0 } else { (n as f32 + 0.5) / parts as f32 * 2.0 - 1.0 };
                let part = D2D_RECT_F { left: side(n), right: side(n + 1), top: mix(low, high, full) + lean * across, bottom: drop.bottom };
                // Parts that lie side by side must share whole pixels, or a line would show between them
                let edges = if parts == 1 { D2D1_ANTIALIAS_MODE_PER_PRIMITIVE } else { D2D1_ANTIALIAS_MODE_ALIASED };
                unsafe { self.dc.PushAxisAlignedClip(&part, edges) };
                self.text("\u{EB42}", &self.fonts.drop, drop, self.accent);
                unsafe { self.dc.PopAxisAlignedClip() };
            }
            self.focus_ring(grow(place, -3.0), 8.0, &response);
            if response.clicked {
                // The last full one empties again
                let goal = if i + 1 == drunk { i } else { i + 1 };
                desk::change(|d| d.drink(goal as i32 - drunk as i32));
            }
        }
        self.say(if drunk >= desk::GLASSES { "Well done, that is plenty." } else { "It starts again every morning." }, r, 104.0);
    }

    /// A line with a name, a few words about it, and a switch. Returns whether it was used.
    fn row(&mut self, r: D2D_RECT_F, name: &str, about: &str, on: bool, can: bool) -> bool {
        let response = self.widget(r);
        let hover = self.motion.ease(key(name, 1), (response.hover && can) as u8 as f32, 16.0);
        let press = self.motion.ease(key(name, 2), (response.down && can) as u8 as f32, 24.0);
        self.fill(grow(r, -4.0), 9.0, 0xFFFFFF, 0.07 * hover);
        let middle = (r.top + r.bottom) / 2.0;
        self.text(name, &self.fonts.strong, rect(r.left + 16.0, middle - 20.0, r.right - r.left - 80.0, 21.0), TEXT);
        self.text(about, &self.fonts.small, rect(r.left + 16.0, middle, r.right - r.left - 80.0, 18.0), MUTED);
        self.switch_mark(key(name, 3), rect(r.right - 56.0, middle - 11.0, 40.0, 22.0), on, hover, press);
        self.focus_ring(grow(r, -4.0), 9.0, &response);
        response.clicked && can
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_widget_is_in_one_group() {
        let mut all: Vec<usize> = GROUPS.iter().flat_map(|g| g.1.iter().copied()).collect();
        all.sort();
        assert_eq!(all, (0..widgets::ALL).collect::<Vec<_>>());
    }

    #[test]
    fn everything_has_its_place() {
        for (width, height) in [(740.0, 480.0), (900.0, 560.0), (940.0, 600.0), (1024.0, 576.0), (1200.0, 760.0), (1536.0, 816.0), (2560.0, 1400.0), (740.0, 1200.0), (1920.0, 480.0)] {
            let b = Bench::new(width, height - 102.0, false);
            let bottom = height - 102.0;
            let f = Bench::new(width, bottom, true);
            // Put away, the settings leave more room, or as much where the window is low and wide
            assert!(f.screen.right - f.screen.left >= b.screen.right - b.screen.left - 0.1 && f.screen.left >= f.list.right + 10.0 && f.switches);
            assert!(f.title + 32.0 + f.image + 28.0 <= bottom + 0.1 && f.screen.bottom < f.title && f.left > f.list.right);
            assert!(b.panel.bottom - b.panel.top >= LEAST && b.panel.bottom <= bottom, "{width}x{height}");
            assert!(b.screen.left >= b.panel.right + 10.0 && b.screen.right <= width - PAD + 0.01);
            assert!(b.screen.right - b.screen.left >= 200.0 && b.screen.top >= TOP && b.screen.bottom < b.title);
            // The screen lies beside the settings, or in the middle of what is left when they are as wide as they get
            let (before, after) = (b.screen.left - b.panel.right - 16.0, width - PAD - b.screen.right);
            assert!((before - after).abs() < 0.1 && (before < 0.1 || b.panel.right - b.panel.left > ROWS + WIDER - 0.1), "{width}x{height}");
            assert!(b.image >= 50.0 && b.title + 32.0 + b.image + 28.0 <= bottom + 0.1);
            assert!(b.left > b.list.right && (b.left == b.panel.left && b.title > b.panel.bottom || b.left > b.panel.right));
        }
    }
}
