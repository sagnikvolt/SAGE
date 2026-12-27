//! The page with the widgets: a tile for each, a small screen with all of them, and what can be set or written in the one that is picked.
use super::frame::{accent, ROWS};
use super::write::Field;
use super::*;
use crate::desk::{self, Mode, CITIES, MODES};

/// The least height of the panel for the picked widget.
const LEAST: f32 = 296.0;
const TILE: f32 = 52.0;
const TILES: usize = 7;

/// Their marks in the system's icon font.
const MARKS: [&str; widgets::ALL] = [
    "\u{E823}", "\u{E9D9}", "\u{E83F}", "\u{E8BF}", "\u{E787}", "\u{E70B}", "\u{E73A}",
    "\u{E916}", "\u{E7C1}", "\u{E774}", "\u{E708}", "\u{E81C}", "\u{EB42}", "\u{E8BD}",
];

impl App {
    /// Whether this widget is on for the wallpaper that is on.
    fn has(&self, kind: usize) -> bool {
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
        self.clocks = Clocks::default();
        // Only the looks below come in again
        self.cards = [Card::default(); 32];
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

    /// Returns where the cards begin.
    pub(super) fn widget_page(&mut self, width: f32, height: f32, scroll: f32, screen: D2D_RECT_F, page: f32, unit: f32) -> f32 {
        let arrived = if self.motion.still { 1.0 } else { settle(((self.tab_age - 0.09) / 0.45).max(0.0)) };
        let away = (1.0 - (scroll - height * 0.10) / (height * 0.40)).clamp(0.0, 1.0);
        self.picked_age += self.motion.dt;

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

        let rise = (1.0 - arrived) * 14.0;
        let top = TOP + 10.0 - scroll + rise;
        let tall = (screen.bottom - screen.top).max(LEAST);
        let shown = arrived * away;
        self.pointed = None;
        self.panel(rect(PAD, top, ROWS, tall), shown);

        // A tile for every widget
        let y = top + tall + 12.0;
        let inner = width - 2.0 * PAD;
        let wide = (inner - 8.0 * (TILES - 1) as f32) / TILES as f32;
        let place = |kind: usize| rect(PAD + (kind % TILES) as f32 * (wide + 8.0), y + (kind / TILES) as f32 * (TILE + 8.0), wide, TILE);
        let fade = ((y - 6.0) / (TOP - 6.0)).clamp(0.0, 1.0);
        for kind in 0..widgets::ALL {
            // One after another
            let late = if self.motion.still { 1.0 } else { settle(((self.tab_age - 0.10 - (kind % TILES) as f32 * 0.03 - (kind / TILES) as f32 * 0.05) / 0.45).max(0.0)) };
            self.motion.moving |= late < 1.0;
            let mut r = place(kind);
            (r.top, r.bottom) = (r.top + (1.0 - late) * 16.0, r.bottom + (1.0 - late) * 16.0);
            self.veil = late * fade;
            self.tile(r, kind);
        }
        // The frame glides to the one that is picked
        let goal = place(self.picked);
        let mark = rect(
            self.motion.ease(key("picked", 0), goal.left, 20.0), self.motion.ease(key("picked", 1), goal.top - y, 20.0) + y, wide, TILE,
        );
        self.veil = arrived * fade;
        self.outline(grow(mark, 1.0), CONTROL + 1.0, 2.0, self.accent, 1.0);

        // On the small screen: the one that is picked or under the mouse, and a click picks it
        self.veil = alpha;
        let areas: Vec<_> = self.stage.areas().into_iter().map(|(kind, a, _)| {
            (kind, rect(screen.left + a[0] / unit, screen.top + a[1] / unit, (a[2] - a[0]) / unit, (a[3] - a[1]) / unit))
        }).collect();
        for (kind, r) in areas {
            let response = self.widget(grow(r, 4.0));
            let lit = (response.hover || self.pointed == Some(kind)) && there[kind];
            let lit = self.motion.ease(key("pointed", kind), if lit { 1.0 } else { 0.0 }, 14.0);
            let picked = self.motion.ease(key("picked on", kind), (self.picked == kind) as u8 as f32, 12.0);
            let strong = lit.max(picked * 0.42);
            if strong > 0.01 {
                self.outline(grow(r, 7.0 - 3.0 * strong), 8.0, 1.0 + lit, self.accent, strong);
            }
            if response.clicked {
                self.pick(kind);
            }
        }

        // And its looks
        let next = y + scroll - rise + 2.0 * TILE + 8.0 + 16.0;
        let at = next - scroll + rise;
        self.veil = arrived * ((at - 6.0) / (TOP - 6.0)).clamp(0.0, 1.0);
        self.text(&format!("Pick a look: {}", widgets::KINDS[self.picked].0), &self.fonts.strong, rect(PAD, at, inner, 24.0), TEXT);
        let first = format!("The first one is made for {}. Click any other to use it instead.", SCENES[self.scene].0);
        self.text(&first, &self.fonts.body, rect(PAD, at + 23.0, inner, 24.0), MUTED);
        self.veil = 1.0;
        next + 62.0
    }

    /// Name, mark and a small switch. The tile picks the widget, its switch also turns it on.
    fn tile(&mut self, r: D2D_RECT_F, kind: usize) {
        let can = kind != widgets::BATTERY || widgets::battery().is_some();
        let on = self.has(kind);
        let response = self.widget(r);
        let knob = rect(r.right - 38.0, r.top + 4.0, 36.0, 28.0);
        let used = self.widget(knob);
        if response.hover || response.focus {
            self.pointed = Some(kind);
        }
        let lit = self.motion.ease(key("tile on", kind), on as u8 as f32, 12.0);
        let hover = self.motion.ease(key("tile over", kind), response.hover as u8 as f32, 16.0);
        let press = self.motion.ease(key("tile down", kind), response.down as u8 as f32, 24.0);
        let master = self.motion.ease(key("widgets on", 0), self.settings.widgets as u8 as f32, 12.0);
        let veil = self.veil;
        self.veil *= mix(0.55, 1.0, master) * if can { 1.0 } else { 0.5 };
        let r = grow(r, hover - press * 2.0);
        // Dark enough for the words, whatever shines through from below
        self.fill(r, CONTROL, blend(PANEL, self.accent, 0.04 + 0.13 * lit), 0.72);
        self.fill(r, CONTROL, 0xFFFFFF, 0.04 + 0.05 * hover);
        self.text(MARKS[kind], &self.fonts.mark, rect(r.left + 12.0, r.top + 8.0, 18.0, 18.0), blend(MUTED, self.accent, lit));
        self.text(widgets::KINDS[kind].0, &self.fonts.label, rect(r.left + 12.0, r.bottom - 23.0, r.right - r.left - 16.0, 18.0), blend(MUTED, TEXT, lit.max(hover)));
        // The small switch
        let over = self.motion.ease(key("knob over", kind), used.hover as u8 as f32, 16.0);
        let track = rect(r.right - 34.0, r.top + 10.0, 25.0, 14.0);
        self.fill(track, 7.0, 0xFFFFFF, (0.17 + 0.12 * over) * (1.0 - lit));
        self.fill(track, 7.0, self.accent, lit);
        self.fill(rect(mix(track.left + 2.5, track.right - 11.5, lit), track.top + 2.5, 9.0, 9.0), 4.5, blend(TEXT, self.on_accent(), lit), 1.0);
        self.veil = veil;
        self.focus_ring(r, CONTROL, &response);
        self.focus_ring(grow(track, 1.0), 8.0, &used);
        if used.clicked && can {
            self.set_kind(kind, !(on && self.settings.widgets));
        }
        if response.clicked || used.clicked {
            self.pick(kind);
        }
    }

    /// Everything about the picked widget.
    fn panel(&mut self, r: D2D_RECT_F, shown: f32) {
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
        if self.row(rect(r.left, r.top + 2.0 + slide, ROWS, 54.0), widgets::KINDS[kind].0, about, on && self.settings.widgets, can) {
            self.set_kind(kind, !(on && self.settings.widgets));
        }
        self.fill(rect(r.left + 16.0, r.top + 57.0, ROWS - 32.0, 1.0), 0.0, 0xFFFFFF, 0.08);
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
                if self.toggle(inside.left, inside.top, ROWS - 32.0, "Show the day below it", date) {
                    self.switch(shell::ID_DATE, !date);
                }
                self.say("Every wallpaper has its own clock. There are fifteen more below.", inside, 46.0);
            }
            widgets::USAGE => {
                let all = self.settings.bars == crate::ALL_BARS;
                if self.toggle(inside.left, inside.top, ROWS - 32.0, "On every wallpaper", all) {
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
                let wide = (ROWS - 38.0) / 2.0;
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
                    let line = rect(inside.left - 6.0, inside.top + slot as f32 * 50.0, ROWS - 20.0, 44.0);
                    let response = self.widget(line);
                    let hover = self.motion.ease(key("city", slot), response.hover as u8 as f32, 16.0);
                    self.fill(line, CONTROL, 0xFFFFFF, 0.05 + 0.07 * hover);
                    self.text(CITIES[city].0, &self.fonts.strong, rect(line.left + 12.0, line.top, 130.0, 44.0), TEXT);
                    if let Some(t) = desk::prepared().then(|| desk::there(city)).flatten() {
                        self.text(&now.of(&t), &self.fonts.strong, rect(line.left + 146.0, line.top, 64.0, 44.0), self.accent);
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
        self.text(widgets::TINTS[tint].0, &self.fonts.right_small, rect(inside.left + 80.0, y, ROWS - 112.0, 18.0), TEXT);
        let step = (ROWS - 32.0 - 20.0) / (widgets::TINTS.len() - 1) as f32;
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
    fn tiny(&mut self, r: D2D_RECT_F, sign: &str, name: &str) -> bool {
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
        let line = rect(r.left, r.top, ROWS - 32.0, 34.0);
        self.field(line, Field::Task, if full { "Tick one first: the list is full" } else { "Add a task and press Enter" });
        let list = D2D_RECT_F { left: r.left - 6.0, top: r.top + 40.0, right: r.right + 6.0, bottom: r.bottom + 2.0 };
        const HIGH: f32 = 28.0;
        self.roll_area = Some((list, (all.tasks.len() as f32 * HIGH - (list.bottom - list.top)).max(0.0)));
        let rolled = self.rolled();
        if all.tasks.is_empty() {
            self.say("Nothing to do. Enjoy it, or write the first one above.", r, 48.0);
        }
        let outer = self.clip;
        let inner = D2D_RECT_F { top: list.top.max(outer.map_or(0.0, |c| c.top)), bottom: list.bottom.min(outer.map_or(1e5, |c| c.bottom)), ..list };
        self.clip = Some(inner);
        unsafe { self.dc.PushAxisAlignedClip(&list, D2D1_ANTIALIAS_MODE_ALIASED) };
        let mut act = None;
        for (i, task) in all.tasks.iter().enumerate() {
            let line = rect(list.left, list.top + i as f32 * HIGH - rolled, list.right - list.left, HIGH);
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
        if let Some((i, gone)) = act {
            desk::change(|d| {
                if gone && i < d.tasks.len() {
                    d.tasks.remove(i);
                } else if let Some(t) = d.tasks.get_mut(i) {
                    t.done = !t.done;
                }
            });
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
        let wide = ROWS - 32.0;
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
        let wide = ROWS - 32.0;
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
        let step = (ROWS - 32.0) / desk::GLASSES as f32;
        for i in 0..desk::GLASSES {
            let place = rect(r.left + i as f32 * step, r.top + 54.0, step, 36.0);
            let response = self.widget(place);
            let full = self.motion.ease(key("glass", i as usize), (i < drunk) as u8 as f32, 14.0);
            let hover = self.motion.ease(key("glass over", i as usize), response.hover as u8 as f32, 18.0);
            let up = -2.0 * hover;
            self.text("\u{EB42}", &self.fonts.drop, rect(place.left - 4.0, place.top + up, step + 8.0, 36.0), blend(blend(PANEL, MUTED, 0.45 + 0.3 * hover), self.accent, full));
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
        let at = self.motion.ease(key(name, 3), on as u8 as f32, 17.0);
        self.fill(grow(r, -4.0), 9.0, 0xFFFFFF, 0.07 * hover);
        let middle = (r.top + r.bottom) / 2.0;
        self.text(name, &self.fonts.strong, rect(r.left + 16.0, middle - 20.0, r.right - r.left - 80.0, 21.0), TEXT);
        self.text(about, &self.fonts.small, rect(r.left + 16.0, middle, r.right - r.left - 80.0, 18.0), MUTED);
        self.switch_mark(r.right - 54.0, middle - 10.0, at, hover, press);
        self.focus_ring(grow(r, -4.0), 9.0, &response);
        response.clicked && can
    }

    pub(super) fn widget_dock(&mut self, top: f32, places: [Point; 5], items: [f32; 5]) {
        let (x, y) = places[0];
        let on = self.settings.widgets;
        if self.toggle(x, top + y, items[0], "Show widgets", on) {
            self.switch(shell::ID_WIDGETS, !on);
        }
        let (x, y) = places[1];
        self.text("Size", &self.fonts.body, rect(x, top + y, 36.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 36.0, top + y, 74.0, &clock::SIZES.map(|s| s.0.to_string()), self.settings.clock_size) {
            self.change(shell::ID_SIZE + i as u32);
        }
        let (x, y) = places[2];
        self.text("Time", &self.fonts.body, rect(x, top + y, 40.0, 34.0), MUTED);
        if let Some(i) = self.segments(x + 40.0, top + y, 60.0, &["1:30", "13:30"].map(String::from), self.settings.h24 as usize) {
            self.switch(shell::ID_H24, i == 1);
        }
        let (x, y) = places[3];
        if self.button(rect(x, top + y, items[3], 34.0), "Move widgets", icon::MOVE, false) {
            self.place_clock = on && (0..widgets::ALL).any(|kind| self.has(kind));
        }
    }
}
