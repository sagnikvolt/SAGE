//! The small screen as a place to work: widgets are dragged and pulled larger on it, lines show what they are level with,
//! and every step can be undone. Nothing is told to the wallpaper before the mouse lets go.
use super::*;

/// Left, top, right and bottom.
type Area = [f32; 4];

/// How near a line has to be to pull, how far the mouse goes before it is a drag, and how wide a corner is to take hold of.
const PULL: f32 = 6.0;
const STILL: f32 = 3.0;
const CORNER: f32 = 11.0;
/// How many steps can be undone.
const STEPS: usize = 60;

/// A widget that the mouse holds.
pub(super) struct Hand {
    pub kind: usize,
    /// A corner is pulled; otherwise it is moved.
    pub pulls: bool,
    from: Point,
    /// Where it was, where its own point is from there, and how large it was.
    start: Area,
    anchor: Point,
    percent: u8,
    pub moved: bool,
    pub before: Settings,
    /// The lines that it is level with now: one down the screen, one across.
    lines: [Option<f32>; 2],
    pub covers: Covers,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Covers {
    Nothing,
    Widget,
    Icons,
}

/// What belongs to that place besides.
#[derive(Default)]
pub(super) struct Tools {
    /// The settings beside the list are put away, to leave more room for the small screen.
    pub folded: bool,
    /// In the strip at the top, by which the window is moved everywhere else.
    pub area: D2D_RECT_F,
    pub cursor: Option<PCWSTR>,
    pressed: Option<Point>,
    icons: Vec<Area>,
    asked: Option<Receiver<Vec<Area>>>,
    past: Vec<Settings>,
    ahead: Vec<Settings>,
    /// The frame in which the last step was kept: all changes in one frame are one step.
    mark: Option<f32>,
    stepping: bool,
    /// For how long a second click still means yes.
    pub sure: f32,
    pub over: bool,
    #[cfg(test)]
    pub without: u8,
}

impl Tools {
    pub fn find_icons(&mut self) {
        if cfg!(test) {
            return; // the films show an example
        }
        let (send, receive) = channel();
        std::thread::spawn(move || send.send(icons::on_desktop()));
        self.asked = Some(receive);
    }

    #[cfg(test)]
    pub fn example_icons(&mut self) {
        self.icons = (0..7).map(|i| [0.005, 0.01 + i as f32 * 0.115, 0.05, 0.10 + i as f32 * 0.115]).collect();
    }

    /// Steps belong to one wallpaper.
    pub fn forget(&mut self) {
        self.past.clear();
        self.ahead.clear();
    }
}

fn overlap(a: &Area, b: &Area) -> bool {
    a[0] < b[2] - 0.5 && b[0] < a[2] - 0.5 && a[1] < b[3] - 0.5 && b[1] < a[3] - 0.5
}

fn at(r: &Area, x: f32, y: f32) -> Area {
    [x, y, x + r[2] - r[0], y + r[3] - r[1]]
}

fn within(r: &Area, area: &Area) -> Area {
    at(r, r[0].min(area[2] - r[2] + r[0]).max(area[0]), r[1].min(area[3] - r[3] + r[1]).max(area[1]))
}

/// The nearest place where it lies on no other and inside `area`. Where it is, if there is none.
pub(super) fn clear(r: &Area, others: &[Area], area: &Area, gap: f32) -> Area {
    let r = within(r, area);
    let free = |r: &Area| !others.iter().any(|o| overlap(r, o));
    if free(&r) {
        return r;
    }
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    let mut xs = vec![r[0], area[0], area[2] - w];
    let mut ys = vec![r[1], area[1], area[3] - h];
    for o in others {
        xs.extend([o[2] + gap, o[0] - gap - w]);
        ys.extend([o[3] + gap, o[1] - gap - h]);
    }
    let far = |p: &Area| (p[0] - r[0]).hypot(p[1] - r[1]);
    xs.iter().flat_map(|&x| ys.iter().map(move |&y| (x, y)))
        .map(|(x, y)| within(&at(&r, x, y), area))
        .filter(free)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(r)
}

/// Pulls it level with the middle of the screen, its margins and the other widgets, if one of those is near.
fn level(r: &Area, others: &[Area], area: &Area, middle: Point, margin: f32, pull: f32) -> (Area, [Option<f32>; 2]) {
    let mut moved = *r;
    let mut lines = [None; 2];
    for axis in 0..2 {
        let (a, b) = (r[axis], r[axis + 2]);
        let whole = if axis == 0 { middle.0 } else { middle.1 };
        let mut best = pull;
        let mut by = 0.0;
        let mut try_line = |line: f32, edge: f32, weight: f32| {
            let gap = line - edge;
            if gap.abs() * weight < best {
                (best, by, lines[axis]) = (gap.abs() * weight, gap, Some(line));
            }
        };
        try_line(whole, (a + b) / 2.0, 0.8);
        try_line(area[axis] + margin, a, 1.0);
        try_line(area[axis + 2] - margin, b, 1.0);
        for o in others {
            let (c, d) = (o[axis], o[axis + 2]);
            try_line(c, a, 1.0);
            try_line(d, b, 1.0);
            try_line((c + d) / 2.0, (a + b) / 2.0, 1.0);
        }
        moved[axis] += by;
        moved[axis + 2] += by;
    }
    (moved, lines)
}

/// The commands that make the widgets in this wallpaper look like those in `to`.
pub(super) fn changes(from: &Settings, to: &Settings) -> Vec<u32> {
    let set = |on: bool| if on { shell::SET_ON } else { shell::SET_OFF };
    let scene = to.scene;
    let mut ids = Vec::new();
    let place = from.clock_place != to.clock_place;
    if place {
        ids.push(shell::ID_PLACE + to.clock_place as u32); // takes the clock's own place away
    }
    for kind in 0..widgets::ALL {
        let old = from.spots[kind][scene].filter(|_| !place || kind != widgets::CLOCK);
        match to.spots[kind][scene] {
            spot if spot == old => {}
            Some(spot) => ids.push(shell::spot_id(kind, spot)),
            None => ids.push(shell::unplace_id(kind)),
        }
        if from.sizes[kind][scene] != to.sizes[kind][scene] {
            ids.push(shell::size_id(kind, to.sizes[kind][scene]));
        }
        if from.styles[kind] != to.styles[kind] {
            ids.push(shell::ID_STYLE + (kind * 16) as u32 + to.styles[kind] as u32);
        }
        if from.tints[kind] != to.tints[kind] {
            ids.push(shell::ID_TINT + (kind * 16) as u32 + to.tints[kind] as u32);
        }
        if kind >= widgets::BATTERY && from.shows(kind) != to.shows(kind) {
            ids.push(shell::ID_KIND + kind as u32 | set(to.shows(kind)));
        }
    }
    for n in (0..SCENES.len()).filter(|n| (from.bars ^ to.bars) >> n & 1 != 0) {
        ids.push(shell::ID_BARS + n as u32 | set(to.bars >> n & 1 != 0));
    }
    if from.clock != to.clock {
        ids.push(shell::ID_CLOCK + to.clock as u32);
    }
    if from.clock_size != to.clock_size {
        ids.push(shell::ID_SIZE + to.clock_size as u32);
    }
    for (id, old, new) in [(shell::ID_WIDGETS, from.widgets, to.widgets), (shell::ID_H24, from.h24, to.h24), (shell::ID_DATE, from.date, to.date)] {
        if old != new {
            ids.push(id | set(new));
        }
    }
    ids
}

/// Whether a command is about the widgets, and nothing else.
fn about_widgets(id: u32) -> bool {
    let n = id & 0xFFFF;
    id >> 31 != 0
        || [shell::ID_WIDGETS, shell::ID_H24, shell::ID_DATE, shell::ID_ALL_BARS, shell::ID_PUT_BACK, shell::ID_CHARGE].contains(&n)
        || (shell::ID_CLOCK..shell::ID_SCENE).contains(&n)
        || (shell::ID_BARS..shell::ID_LIKE).contains(&n)
}

/// In short where there is little room.
const HINT: [&str; 2] = ["Adjust positions of widgets", "Adjust positions"];

impl App {
    /// Keeps the settings as they are before a change, for Undo.
    pub(super) fn remember(&mut self, id: u32) {
        if id == shell::ID_EVERY {
            return self.bench.forget(); // it changes other wallpapers too
        }
        if self.tab != Tab::Widgets || self.bench.stepping || self.bench.mark == Some(self.wall) || !about_widgets(id) {
            return;
        }
        let mut new = self.settings;
        shell::apply(id, &mut new);
        if changes(&self.settings, &new).is_empty() {
            return;
        }
        self.bench.mark = Some(self.wall);
        self.bench.ahead.clear();
        self.bench.past.push(self.settings);
        if self.bench.past.len() > STEPS {
            self.bench.past.remove(0);
        }
    }

    /// Undoes the last step, or does it again.
    pub(super) fn step_back(&mut self, again: bool) {
        if self.hand.is_some() {
            return;
        }
        let found = if again { self.bench.ahead.pop() } else { self.bench.past.pop() };
        let Some(goal) = found else { return };
        let now = self.settings;
        if again { self.bench.past.push(now) } else { self.bench.ahead.push(now) }
        self.bench.stepping = true;
        for id in changes(&now, &goal) {
            self.change(id);
        }
        self.bench.stepping = false;
        self.touched();
    }

    /// Hands over what was tried out on `settings` since `before`.
    fn commit(&mut self, before: Settings) {
        let new = std::mem::replace(&mut self.settings, before);
        for id in changes(&before, &new) {
            self.change(id);
        }
    }

    /// Lets go of a widget without moving it. Returns whether one was held.
    pub(super) fn let_go(&mut self) -> bool {
        self.stage.held = None;
        let Some(hand) = self.hand.take().filter(|h| h.moved) else { return false };
        self.settings = hand.before;
        true
    }

    /// The part of the small screen without the taskbar.
    fn stage_free(&self) -> Area {
        self.stage.free.map(|v| v as f32)
    }

    fn others(&self, kind: usize) -> Vec<Area> {
        self.stage.areas().into_iter().filter(|a| a.0 != kind).map(|a| a.1).collect()
    }

    /// Puts a widget's top left corner here, in pixels of the small screen.
    fn put(&mut self, kind: usize, corner: Point, anchor: Point) {
        let size = (self.stage.size.0 as f32, self.stage.size.1 as f32);
        self.settings.spots[kind][self.settings.scene] = Some(clock::spot(((corner.0 + anchor.0) / size.0, (corner.1 + anchor.1) / size.1)));
        self.stage.arrange(&self.settings);
    }

    /// Moves a widget that lies on another one beside it.
    fn make_clear(&mut self, kind: usize) {
        let Some((_, r, m)) = self.stage.areas().into_iter().find(|a| a.0 == kind) else { return };
        let gap = 14.0 * self.stage.size.1 as f32 / 1080.0;
        let to = clear(&r, &self.others(kind), &self.stage_free(), gap);
        if (to[0] - r[0]).abs() > 0.5 || (to[1] - r[1]).abs() > 0.5 {
            self.put(kind, (to[0], to[1]), (m.0 - r[0], m.1 - r[1]));
        }
    }

    /// Everybody stays where they are seen now.
    fn pin(&mut self) {
        let size = (self.stage.size.0 as f32, self.stage.size.1 as f32);
        for (kind, _, m) in self.stage.areas() {
            self.settings.spots[kind][self.settings.scene].get_or_insert(clock::spot((m.0 / size.0, m.1 / size.1)));
        }
    }

    /// Makes the picked widget this much larger or smaller.
    pub(super) fn grow_picked(&mut self, by: i32) {
        let (kind, scene, before) = (self.picked, self.settings.scene, self.settings);
        let most = self.most(kind);
        let now = self.settings.sizes[kind][scene] as i32;
        // On to the next whole ten
        let goal = if by > 0 { (now / 10 + 1) * 10 } else { (now + 9) / 10 * 10 - 10 };
        self.settings.sizes[kind][scene] = widgets::fair(goal.max(1) as usize).min(most);
        self.stage.arrange(&self.settings);
        if self.settings.spots[kind][scene].is_some() {
            self.make_clear(kind);
        }
        self.commit(before);
    }

    /// The largest size with which it still fits on the screen.
    fn most(&self, kind: usize) -> u8 {
        let free = self.stage_free();
        let percent = self.settings.sizes[kind][self.settings.scene] as f32;
        self.stage.areas().iter().find(|a| a.0 == kind).map_or(widgets::LARGEST, |(_, r, _)| {
            let times = ((free[2] - free[0]) / (r[2] - r[0]).max(1.0)).min((free[3] - free[1]) / (r[3] - r[1]).max(1.0));
            widgets::fair((percent * times) as usize)
        })
    }

    /// What the mouse does on the small screen. Goes before it is drawn, so that a widget never lags behind.
    pub(super) fn use_stage(&mut self, screen: D2D_RECT_F, unit: f32, ready: bool) {
        if let Some(Ok(icons)) = self.bench.asked.as_ref().map(|a| a.try_recv()) {
            (self.bench.icons, self.bench.asked) = (icons, None);
        }
        self.bench.cursor = None;
        let press = self.input.press;
        let fresh = press.is_some() && self.bench.pressed != press;
        self.bench.pressed = press;
        let mouse = self.input.mouse;
        self.bench.over = ready && mouse.is_some_and(|p| contains(&screen, p));
        let pixel = |p: Point| ((p.0 - screen.left) * unit, (p.1 - screen.top) * unit);

        if self.hand.is_none() && ready {
            let Some(p) = mouse.filter(|p| contains(&grow(screen, CORNER), *p)).or(press.filter(|_| fresh)) else { return };
            let (x, y) = pixel(p);
            let all = self.stage.areas();
            let room = CORNER * unit;
            // The corners of the one that is picked come first, then the one on top
            let corner = all.iter().find(|a| a.0 == self.picked).and_then(|(_, r, _)| {
                let room = room.min((r[2] - r[0]) / 3.0).min((r[3] - r[1]) / 2.5).max(room * 0.5);
                let near = |a: f32, b: f32| (a - b).abs() < room;
                let out = 4.0 * unit;
                let (left, right, top, low) = (near(x, r[0] - out), near(x, r[2] + out), near(y, r[1] - out), near(y, r[3] + out));
                ((left || right) && (top || low)).then_some((left && top) || (right && low))
            });
            let near = 4.0 * unit;
            let body = all.iter().rev().find(|(_, r, _)| x > r[0] - near && x < r[2] + near && y > r[1] - near && y < r[3] + near).map(|a| a.0);
            let Some(kind) = corner.map(|_| self.picked).or(body) else { return };
            self.bench.cursor = Some(match corner {
                Some(true) => IDC_SIZENWSE,
                Some(false) => IDC_SIZENESW,
                None => IDC_SIZEALL,
            });
            if fresh && contains(&grow(screen, CORNER), press.unwrap()) {
                let (_, r, m) = all.into_iter().find(|a| a.0 == kind).unwrap();
                self.hand = Some(Hand {
                    kind, pulls: corner.is_some(), from: press.unwrap(), start: r, anchor: (m.0 - r[0], m.1 - r[1]),
                    percent: self.settings.sizes[kind][self.settings.scene], moved: false, before: self.settings, lines: [None; 2], covers: Covers::Nothing,
                });
                self.pick(kind);
            }
            return;
        }
        let Some(mut hand) = self.hand.take() else { return };
        self.motion.moving = true;
        let scene = self.settings.scene;
        let free = self.stage_free();
        if let (Some(_), Some(p)) = (press, mouse) {
            let by = (p.0 - hand.from.0, p.1 - hand.from.1);
            if !hand.moved && by.0.hypot(by.1) >= STILL {
                (hand.moved, hand.before) = (true, self.settings);
                self.pin();
            }
            if hand.moved {
                self.stage.held = Some(hand.kind);
                let others = self.others(hand.kind);
                if hand.pulls {
                    let far = |p: Point| {
                        let (x, y) = pixel(p);
                        (x - hand.start[0] - hand.anchor.0).hypot(y - hand.start[1] - hand.anchor.1).max(4.0)
                    };
                    let percent = hand.percent as f32 * far(p) / far(hand.from);
                    // The usual size is easy to find again
                    let percent = if (percent - 100.0).abs() < 2.5 { 100.0 } else { percent };
                    let most = self.most(hand.kind);
                    self.settings.sizes[hand.kind][scene] = widgets::fair(percent.max(1.0) as usize).min(most);
                    self.stage.arrange(&self.settings);
                } else {
                    let r = at(&hand.start, hand.start[0] + by.0 * unit, hand.start[1] + by.1 * unit);
                    let r = within(&r, &free);
                    let middle = (self.stage.size.0 as f32 / 2.0, self.stage.size.1 as f32 / 2.0);
                    let margin = 28.0 * self.stage.size.1 as f32 / 1080.0;
                    let (r, lines) = level(&r, &others, &free, middle, margin, PULL * unit);
                    hand.lines = lines;
                    self.put(hand.kind, (r[0], r[1]), hand.anchor);
                }
                let r = self.stage.areas().into_iter().find(|a| a.0 == hand.kind).map(|a| a.1).unwrap_or(hand.start);
                let size = (self.stage.size.0 as f32, self.stage.size.1 as f32);
                let part = [r[0] / size.0, r[1] / size.1, r[2] / size.0, r[3] / size.1];
                hand.covers = if others.iter().any(|o| overlap(&r, o)) {
                    Covers::Widget
                } else if self.bench.icons.iter().any(|i| i[0] < part[2] && i[2] > part[0] && i[1] < part[3] && i[3] > part[1]) {
                    Covers::Icons
                } else {
                    Covers::Nothing
                };
            }
        }
        if press.is_some() {
            self.hand = Some(hand);
            return;
        }
        // Let go: beside the others, if it lies on one
        self.stage.held = None;
        if hand.moved {
            self.make_clear(hand.kind);
            self.commit(hand.before);
            self.input.click = None;
        }
    }

    /// Lines, corners and what is in the way, over the small screen.
    /// Says what can be done here as soon as the mouse is on the preview. A click opens the whole screen for it.
    fn stage_hint(&mut self, screen: D2D_RECT_F, unit: f32, alpha: f32) {
        if alpha < 0.8 || !self.settings.widgets || !(0..widgets::ALL).any(|kind| self.has(kind)) {
            return;
        }
        // Less of it on a small preview
        let little = screen.right - screen.left < 420.0;
        let high = if little { 24.0 } else { 28.0 };
        let room = screen.right - screen.left - 24.0;
        let whole = |app: &Self, words| app.wide_of(words, if little { &app.fonts.small } else { &app.fonts.strong }) + if little { 38.0 } else { 48.0 };
        let words = if whole(self, HINT[0]) < room { HINT[0] } else { HINT[1] };
        let wide = whole(self, words).min(room);
        // Where it covers no widget
        let areas = self.stage.areas();
        let across = [(screen.left + screen.right - wide) / 2.0, screen.left + 8.0, screen.right - wide - 8.0];
        let down = [screen.bottom - high - 8.0, screen.top + 8.0, (screen.top + screen.bottom - high) / 2.0];
        let mut spots = down.into_iter().flat_map(|y| across.map(|x| (x, y)));
        let clear = |&(x, y): &Point| {
            let r = [(x - screen.left) * unit, (y - screen.top) * unit, (x + wide - screen.left) * unit, (y + high - screen.top) * unit];
            areas.iter().all(|a| !overlap(&r, &a.1))
        };
        let (x, y) = spots.find(clear).unwrap_or((across[0], down[0]));
        let r = rect(x, y, wide, high);
        let response = self.widget(r);
        let there = (self.bench.over || response.focus) && self.hand.is_none();
        let there = self.motion.ease(key("stage hint", 0), there as u8 as f32, 12.0);
        let hover = self.motion.ease(key("stage hint over", 0), response.hover as u8 as f32, 16.0);
        self.veil = there * alpha;
        self.fill(r, high / 2.0, 0x0B0D12, 0.82);
        self.fill(r, high / 2.0, self.accent, hover);
        self.outline(r, high / 2.0, 1.0, self.accent, 0.7);
        let front = blend(TEXT, self.on_accent(), hover);
        self.text(icon::MOVE, &self.fonts.small_icon, rect(r.left + 8.0, r.top, 24.0, high), front);
        let (font, start) = if little { (&self.fonts.small, 30.0) } else { (&self.fonts.strong, 35.0) };
        self.text(words, font, rect(r.left + start, r.top + (high - 26.0) / 2.0, wide - start - 2.0, 26.0), front);
        self.focus_ring(r, high / 2.0, &response);
        self.veil = 1.0;
        if response.clicked && self.hand.is_none() {
            self.place_clock = true;
        }
    }

    pub(super) fn draw_stage(&mut self, screen: D2D_RECT_F, unit: f32, alpha: f32) {
        self.stage_hint(screen, unit, alpha);
        let held = self.hand.as_ref().filter(|h| h.moved).map(|h| (h.kind, h.pulls, h.lines, h.covers));
        let drag = self.motion.ease(key("dragging", 0), held.is_some() as u8 as f32, 14.0) * alpha;
        let size = (self.stage.size.0 as f32, self.stage.size.1 as f32);
        let (w, h) = (screen.right - screen.left, screen.bottom - screen.top);
        self.veil = drag;
        if drag > 0.01 {
            // Where the taskbar is
            let free = self.stage_free();
            for r in [
                rect(screen.left, screen.top + free[3] / unit, w, (size.1 - free[3]) / unit), rect(screen.left, screen.top, w, free[1] / unit),
                rect(screen.left, screen.top, free[0] / unit, h), rect(screen.left + free[2] / unit, screen.top, (size.0 - free[2]) / unit, h),
            ] {
                if r.right - r.left > 1.0 && r.bottom - r.top > 1.0 {
                    self.fill(r, 3.0, 0x000000, 0.45);
                }
            }
            let covers = held.is_some_and(|h| h.3 == Covers::Icons);
            let warm = self.motion.ease(key("on icons", 0), covers as u8 as f32, 14.0);
            for i in &self.bench.icons {
                let r = rect(screen.left + i[0] * w, screen.top + i[1] * h, (i[2] - i[0]) * w, (i[3] - i[1]) * h);
                self.fill(grow(r, -1.0), 4.0, blend(0xFFFFFF, 0xFFC45C, warm), 0.16 + 0.14 * warm);
            }
        }
        if let Some((_, _, lines, _)) = held {
            if let Some(x) = lines[0] {
                self.fill(rect(screen.left + x / unit - 0.75, screen.top, 1.5, h), 0.0, self.accent, 0.95);
            }
            if let Some(y) = lines[1] {
                self.fill(rect(screen.left, screen.top + y / unit - 0.75, w, 1.5), 0.0, self.accent, 0.95);
            }
        }
        // The corners of the one that is picked
        let near = self.bench.over || self.hand.is_some();
        let there = self.motion.ease(key("corners", 0), near as u8 as f32, 12.0) * alpha;
        let picked = self.stage.seen().into_iter().find(|a| a.0 == self.picked).map(|a| a.1);
        let Some(r) = picked.filter(|_| there > 0.01) else { return self.veil = 1.0 };
        let r = grow(rect(screen.left + r[0] / unit, screen.top + r[1] / unit, (r[2] - r[0]) / unit, (r[3] - r[1]) / unit), 4.0);
        self.veil = there;
        let covers = held.is_some_and(|h| h.3 == Covers::Widget);
        let tone = blend(self.accent, 0xFFC45C, self.motion.ease(key("on widget", 0), covers as u8 as f32, 14.0));
        self.outline(r, 8.0, 1.6, tone, 0.9);
        for (x, y) in [(r.left, r.top), (r.right, r.top), (r.left, r.bottom), (r.right, r.bottom)] {
            self.fill(rect(x - 5.0, y - 5.0, 10.0, 10.0), 5.0, 0x0B0D12, 0.55);
            self.fill(rect(x - 4.0, y - 4.0, 8.0, 8.0), 4.0, 0xFFFFFF, 1.0);
            self.outline(rect(x - 4.0, y - 4.0, 8.0, 8.0), 4.0, 1.4, tone, 1.0);
        }
        if held.is_some_and(|h| h.1) {
            // How large it is, beside it
            let words = format!("{} %", self.settings.sizes[self.picked][self.settings.scene]);
            let x = ((r.left + r.right) / 2.0 - 27.0).clamp(screen.left + 4.0, screen.right - 58.0);
            let y = if r.bottom + 32.0 < screen.bottom { r.bottom + 9.0 } else { (r.top - 31.0).max(screen.top + 4.0) };
            let b = rect(x, y, 54.0, 22.0);
            self.fill(b, 11.0, 0x0B0D12, 0.85);
            self.text(&words, &self.fonts.centered_small, b, TEXT);
        }
        self.veil = 1.0;
    }

    /// One thing to say about what can be done here, the longest first.
    pub(super) fn stage_words(&self, tried: bool) -> Vec<String> {
        let name = widgets::KINDS[self.picked].0;
        let off = !self.has(self.picked) || !self.settings.widgets;
        let say = |words: &[&str]| words.iter().map(|w| w.to_string()).collect();
        if self.bench.sure > 0.0 {
            return say(&["Click again to give every wallpaper this layout.", "Click again to confirm."]);
        }
        match self.hand.as_ref().filter(|h| h.moved) {
            Some(h) if h.covers == Covers::Widget => return say(&["Let go and it moves beside the other widget.", "It will move beside it."]),
            Some(h) if h.covers == Covers::Icons => return say(&["This covers some of the icons on your desktop.", "Covers desktop icons."]),
            Some(h) if h.pulls => return say(&["Pull away to make it bigger, or in to make it smaller.", "Pull to resize."]),
            Some(_) => return say(&["Let go where you like it. The lines help you keep things tidy.", "Let go to place it."]),
            None => {}
        }
        if tried && off {
            return vec![format!("Trying it on. Click to keep it and turn {name} on."), "Click to turn it on.".into()];
        }
        if tried {
            return say(&["Trying it on. Click to keep it.", "Click to keep it."]);
        }
        if self.bench.over {
            return say(&["Drag a widget to move it. Pull a corner to change its size.", "Drag to move it."]);
        }
        if off {
            return vec![format!("{name} is off. Choosing a look turns it on."), "A click turns it on.".into()];
        }
        say(&["Point at one to try it on. Click to keep it.", "Point to try one on."])
    }

    /// The tools for the small screen, in the strip at the top of the window.
    pub(super) fn stage_tools(&mut self, width: f32, page: f32) {
        self.bench.sure = (self.bench.sure - self.motion.dt).max(0.0);
        self.motion.moving |= self.bench.sure > 0.0;
        if self.tab != Tab::Widgets {
            self.bench.area = D2D_RECT_F::default();
            return;
        }
        let words = width >= 940.0;
        let right = width - 3.0 * frame::BUTTON.0 - 18.0;
        let sure = self.bench.sure > 0.0;
        let fold = if self.bench.folded { "Show settings" } else { "Hide settings" };
        let every = if sure { "Yes, on all of them" } else { "Use on all wallpapers" };
        let wide = |a: &App, name: &str| if words { a.wide_of(name, &a.fonts.centered_small) + 42.0 } else { 34.0 };
        let sizes = [wide(self, "Hide settings"), wide(self, "Undo"), wide(self, "Reset layout"), 122.0, wide(self, "Use on all wallpapers")];
        let total = sizes.iter().sum::<f32>() + 6.0 * 4.0;
        let mut x = right - total;
        self.bench.area = rect(x - 4.0, 6.0, total + 8.0, 38.0);
        let mut next = |i: usize| {
            let r = rect(x, 9.0, sizes[i], 32.0);
            x = r.right + 6.0;
            r
        };
        let veil = ((page - 0.4) / 0.6).clamp(0.0, 1.0);
        self.veil = veil;
        if self.tool(next(0), if self.bench.folded { icon::OPEN } else { icon::SHUT }, fold, 0, words, true) {
            self.stop_writing();
            self.bench.folded = !self.bench.folded;
        }
        if self.tool(next(1), icon::UNDO, "Undo", 1, words, !self.bench.past.is_empty()) {
            self.step_back(false);
        }
        let scene = self.settings.scene;
        let changed = self.settings.clock_place != 0
            || (0..widgets::ALL).any(|k| self.settings.spots[k][scene].is_some() || self.settings.sizes[k][scene] != widgets::USUAL);
        if self.tool(next(2), icon::RESET, "Reset layout", 2, words, changed) {
            self.change(shell::ID_PUT_BACK);
        }

        // Smaller, the size, larger
        let r = next(3);
        let on = self.has(self.picked) && self.settings.widgets;
        self.veil = veil * if on { 1.0 } else { 0.4 };
        self.fill(r, 9.0, 0xFFFFFF, 0.06);
        let percent = self.settings.sizes[self.picked][scene];
        if self.tiny(rect(r.left + 2.0, r.top + 2.0, 30.0, 28.0), icon::LESS, "widget smaller") && on {
            self.grow_picked(-1);
        }
        self.text(&format!("{percent} %"), &self.fonts.centered_small, r, TEXT);
        if self.tiny(rect(r.right - 32.0, r.top + 2.0, 30.0, 28.0), icon::MORE, "widget larger") && on {
            self.grow_picked(1);
        }
        self.veil = veil;
        let any = on || (0..widgets::ALL).any(|k| self.has(k)) && self.settings.widgets;
        if self.tool(next(4), if sure { icon::CHECK } else { icon::COPY }, every, 4, words, any) {
            if sure {
                let before = self.settings;
                self.pin();
                self.commit(before);
                self.change(shell::ID_EVERY);
                self.bench.sure = 0.0;
            } else {
                self.bench.sure = 4.0;
            }
        }
        self.veil = 1.0;
    }

    fn tool(&mut self, r: D2D_RECT_F, sign: &str, name: &str, id: usize, words: bool, can: bool) -> bool {
        let response = self.widget(r);
        let can_now = self.motion.ease(key("tool can", id), can as u8 as f32, 14.0);
        let hover = self.motion.ease(key("tool", id), (response.hover && can) as u8 as f32, 16.0);
        let press = self.motion.ease(key("tool down", id), (response.down && can) as u8 as f32, 26.0);
        let veil = self.veil;
        self.veil *= mix(0.4, 1.0, can_now);
        let shown = grow(r, -press);
        self.fill(shown, 9.0, 0xFFFFFF, 0.06 + 0.10 * hover);
        self.outline(grow(shown, -0.5), 8.5, 1.0, 0xFFFFFF, 0.08 + 0.08 * hover);
        // The one that waits for a yes stands out
        let asks = self.motion.ease(key("tool asks", id), (id == 4 && self.bench.sure > 0.0) as u8 as f32, 14.0);
        self.fill(shown, 9.0, self.accent, asks);
        let front = blend(blend(blend(MUTED, TEXT, 0.5), TEXT, hover), self.on_accent(), asks);
        if words {
            self.text(sign, &self.fonts.icon, rect(r.left + 11.0, r.top, 16.0, 32.0), front);
            self.text(name, &self.fonts.small, rect(r.left + 33.0, r.top, r.right - r.left - 34.0, 31.0), front);
        } else {
            self.text(sign, &self.fonts.icon, r, front);
        }
        self.veil = veil;
        self.focus_ring(r, 9.0, &response);
        response.clicked && can
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Area = [0.0, 0.0, 1000.0, 540.0];

    #[test]
    fn widgets_move_beside_each_other() {
        let others = [[400.0, 200.0, 600.0, 300.0], [610.0, 200.0, 700.0, 300.0]];
        // Free already, and held inside
        assert_eq!(clear(&[10.0, 10.0, 110.0, 60.0], &others, &SCREEN, 10.0), [10.0, 10.0, 110.0, 60.0]);
        assert_eq!(clear(&[-50.0, 520.0, 50.0, 570.0], &others, &SCREEN, 10.0), [0.0, 490.0, 100.0, 540.0]);
        // From everywhere it ends on none of them, and not farther than it has to
        for x in (0..=90).map(|i| i as f32 * 10.0) {
            for y in (0..=49).map(|i| i as f32 * 10.0) {
                let r = [x, y, x + 100.0, y + 50.0];
                let to = clear(&r, &others, &SCREEN, 10.0);
                assert!(!others.iter().any(|o| overlap(&to, o)) && to[0] >= 0.0 && to[1] >= 0.0 && to[2] <= 1000.0 && to[3] <= 540.0);
                assert!((to[0] - x).hypot(to[1] - y) <= 160.0, "{r:?} {to:?}");
            }
        }
        // No room at all
        assert_eq!(clear(&[5.0, 5.0, 905.0, 505.0], &others, &SCREEN, 10.0), [5.0, 5.0, 905.0, 505.0]);
    }

    #[test]
    fn lines_pull_what_is_near() {
        let others = [[100.0, 100.0, 300.0, 200.0]];
        let (r, lines) = level(&[447.0, 103.0, 547.0, 153.0], &others, &SCREEN, (500.0, 270.0), 14.0, 6.0);
        assert_eq!((r, lines), ([450.0, 100.0, 550.0, 150.0], [Some(500.0), Some(100.0)]));
        let r = [620.0, 330.0, 720.0, 390.0];
        assert_eq!(level(&r, &others, &SCREEN, (500.0, 270.0), 14.0, 6.0), (r, [None, None]));
    }

    #[test]
    fn every_step_can_be_undone() {
        let pack = |s: &Settings| (s.spots, s.sizes, s.styles, s.tints, s.more, s.bars, s.battery, (s.clock, s.clock_place, s.clock_size, s.widgets, s.h24, s.date));
        let first = Settings::load();
        let mut states = vec![first];
        let steps: [&[u32]; 9] = [
            &[shell::spot_id(0, (5000, 1)), shell::spot_id(4, (1, 9999))],
            &[shell::size_id(0, 150), shell::size_id(13, 70)],
            &[shell::ID_STYLE + 3 * 16 + 2, shell::ID_TINT + 5 * 16 + 4],
            &[shell::ID_KIND + 6 | shell::SET_ON, shell::ID_KIND + 2 | shell::SET_OFF, shell::ID_KIND + 1 | shell::SET_OFF],
            &[shell::ID_CLOCK + 7, shell::ID_SIZE + 2, shell::ID_WIDGETS | shell::SET_OFF],
            &[shell::ID_PLACE + 3], &[shell::ID_ALL_BARS | shell::SET_OFF, shell::ID_H24, shell::ID_DATE],
            &[shell::spot_id(0, (77, 88))], &[shell::ID_PUT_BACK],
        ];
        for step in steps {
            let mut s = *states.last().unwrap();
            step.iter().for_each(|&id| shell::apply(id, &mut s));
            assert!(step.iter().all(|&id| about_widgets(id)));
            states.push(s);
        }
        for from in &states {
            for to in &states {
                let mut s = *from;
                changes(from, to).into_iter().for_each(|id| shell::apply(id, &mut s));
                assert!(pack(&s) == pack(to));
            }
        }
        for id in [shell::ID_AUTOSTART, shell::ID_QUIT, shell::ID_PAUSE, shell::ID_SCENE + 3, shell::ID_FPS, shell::ID_QUALITY, shell::ID_LIKE, shell::ID_EVERY, shell::ID_AUTO] {
            assert!(!about_widgets(id | shell::SET_ON));
        }
    }
}
