//! The widgets on the desktop: a clock, how hard the PC works, and the battery, drawn anew for every wallpaper.
//! A widget is a few layers. Each is painted once, and again only when what it says changes; the graphics card moves them.
//! To add a set: write a file in `widgets/` with a `FACE`, and name it in `FACES`, in the order of `SCENES`.
use crate::usage::Reading;
use crate::{clock, shell, Settings, SCENES};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use windows::core::Result;
use windows::Win32::System::Power::*;

pub mod show;

/// What the files with the sets need.
pub mod prelude {
    pub use super::{Face, Info, Level, Motion::*, Side, Stage};
    pub use crate::clock::{faded, fit, font, mix, solid, Canvas, Font, Paint};
    pub use windows::core::w;
}
pub use crate::clock::Canvas;

pub const CLOCK: usize = 0;
pub const USAGE: usize = 1;
pub const BATTERY: usize = 2;

/// A set of widgets. Each function paints one of them on a stage; `places` says where their middles go on the screen.
pub struct Face {
    pub clock: fn(&mut Stage, &Info),
    pub usage: fn(&mut Stage, &Info),
    pub battery: fn(&mut Stage, &Info),
    pub places: [(f32, f32); 3],
}

#[cfg(extras)]
mod moonlit_forest;
mod midnight_pursuit;
#[cfg(extras)]
mod crowfall;
mod blockbound;
#[cfg(extras)]
mod thousand_sunny;
mod sky_isles;
#[cfg(extras)]
mod konoha_sunset;
mod sheep_war;
mod sentinel;
mod reef;
#[cfg(extras)]
mod pixel_quest;
mod cosmos;
mod aurora;
mod silk;
mod sunset;
mod galaxy;
mod moonlit_sea;
mod snowfall;
mod fireflies;
mod sakura;
mod wanderer;
mod rainy_window;
mod neon_drive;
mod night_train;

/// One for each of `SCENES`.
const FACES: [&Face; SCENES.len()] = [
    &aurora::FACE, // aurora
    &silk::FACE, // silk
    &sunset::FACE, // sunset
    &rainy_window::FACE, // rainy_window
    &galaxy::FACE, // galaxy
    &moonlit_sea::FACE, // moonlit_sea
    &snowfall::FACE, // snowfall
    &fireflies::FACE, // fireflies
    &neon_drive::FACE, // neon_drive
    &sakura::FACE, // sakura
    &cosmos::FACE, // cosmos
    #[cfg(extras)]
    &pixel_quest::FACE, // pixel_quest
    &sheep_war::FACE, // sheep_war
    &reef::FACE, // reef
    &night_train::FACE, // night_train
    &wanderer::FACE, // wanderer
    &sentinel::FACE, // sentinel
    &sky_isles::FACE, // sky_isles
    #[cfg(extras)]
    &thousand_sunny::FACE, // thousand_sunny
    #[cfg(extras)]
    &konoha_sunset::FACE, // konoha_sunset
    #[cfg(extras)]
    &moonlit_forest::FACE, // moonlit_forest
    &blockbound::FACE, // blockbound
    &midnight_pursuit::FACE, // midnight_pursuit
    #[cfg(extras)]
    &crowfall::FACE, // crowfall
];

/// Something between 0 and 1 that a layer can follow.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Level {
    Graphics,
    Processor,
    Memory,
    Battery,
    /// How much of the hour is over.
    Minute,
    /// How much of the twelve hours on a dial is over.
    Hour,
}

/// The side from which a layer fills.
#[allow(dead_code)] // sets may use any side
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// How a layer moves. Points and distances are in 1080p pixels, times in seconds; `phase` (0 to 1) sets layers apart.
#[derive(Clone, Copy, Debug)]
pub enum Motion {
    /// Swings about a point of the layer.
    Sway { pivot: (f32, f32), degrees: f32, seconds: f32, phase: f32 },
    /// Goes to and fro.
    Bob { by: (f32, f32), seconds: f32, phase: f32 },
    /// Grows fainter, down to `low`, and brighter again.
    Breathe { low: f32, seconds: f32, phase: f32 },
    /// Goes along, appears and vanishes on the way, then starts again.
    Travel { by: (f32, f32), seconds: f32, phase: f32 },
    /// Turns all the time.
    Spin { pivot: (f32, f32), seconds: f32 },
    /// Points like a needle, from one angle to another, clockwise from how it was painted.
    Turn { pivot: (f32, f32), from: f32, to: f32, by: Level },
    /// Moves this far when the level is full.
    Slide { to: (f32, f32), by: Level },
    /// Only this much of it is there, from one side on.
    Fill { from: Side, by: Level },
    /// The edge up to which it is filled fades over this many pixels.
    Soft(f32),
    /// How solid it is, from an empty to a full level.
    Fade { low: f32, high: f32, by: Level },
    /// A band of light passes over it now and then.
    Shine { seconds: f32, phase: f32 },
    /// Ripples like cloth that is held at its upper edge.
    Wave { size: f32, length: f32, seconds: f32 },
    /// When it changes, it turns over like a board at a station. Others change softly.
    Flip,
}

impl Motion {
    /// The same movement for something this many times as large.
    fn larger(self, k: f32) -> Self {
        let both = |p: (f32, f32)| (p.0 * k, p.1 * k);
        match self {
            Motion::Sway { pivot, degrees, seconds, phase } => Motion::Sway { pivot: both(pivot), degrees, seconds, phase },
            Motion::Bob { by, seconds, phase } => Motion::Bob { by: both(by), seconds, phase },
            Motion::Travel { by, seconds, phase } => Motion::Travel { by: both(by), seconds, phase },
            Motion::Spin { pivot, seconds } => Motion::Spin { pivot: both(pivot), seconds },
            Motion::Turn { pivot, from, to, by } => Motion::Turn { pivot: both(pivot), from, to, by },
            Motion::Slide { to, by } => Motion::Slide { to: both(to), by },
            Motion::Wave { size, length, seconds } => Motion::Wave { size: size * k, length: length * k, seconds },
            Motion::Soft(edge) => Motion::Soft(edge * k),
            other => other,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Battery {
    /// 0 to 100
    pub percent: u8,
    pub charging: bool,
}

pub fn battery() -> Option<Battery> {
    let mut p = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut p).ok()? };
    let some = p.BatteryFlag & 128 == 0 && p.BatteryLifePercent <= 100;
    some.then_some(Battery { percent: p.BatteryLifePercent, charging: p.ACLineStatus == 1 })
}

/// What the widgets can say.
#[derive(Clone)]
pub struct Info {
    pub now: clock::Now,
    pub usage: Option<Reading>,
    /// Always there while the battery's widget is painted.
    pub battery: Battery,
}

impl Info {
    /// "9:05" or "21:05"
    pub fn time(&self) -> String {
        self.now.digits(":")
    }
    /// "9" or "21"
    pub fn hour(&self) -> String {
        self.now.hour_text()
    }
    /// "05"
    pub fn minute(&self) -> String {
        format!("{:02}", self.now.minute())
    }
    /// The date in the user's language, such as `w!("dddd, d MMMM")`. Empty if it is switched off.
    pub fn date(&self, format: windows::core::PCWSTR) -> String {
        self.now.date(format)
    }
    /// Graphics, processor and memory as short texts. Empty where nothing was measured.
    pub fn used(&self) -> [String; 3] {
        let Some(r) = self.usage else { return Default::default() };
        if r.megabytes == 0 {
            return Default::default(); // nothing yet
        }
        let percent = |v: f32| if v < 0.05 { "<0.1%".into() } else if v < 9.95 { format!("{v:.1}%") } else { format!("{v:.0}%") };
        [r.gpu.map_or(String::new(), percent), percent(r.cpu), format!("{} MB", r.megabytes)]
    }

    /// Nearly empty and not being charged.
    pub fn low(&self) -> bool {
        self.battery.percent < 20 && !self.battery.charging
    }

    /// What to call the battery now.
    pub fn power(&self) -> &'static str {
        if self.battery.charging { "Charging" } else if self.low() { "Battery low" } else { "Battery" }
    }
    /// "82%"
    pub fn charge(&self) -> String {
        format!("{}%", self.battery.percent)
    }
}

/// A wallpaper uses a few hundredths of a computer. The square root makes such small parts visible: 1% fills a tenth.
fn filled(percent: f32) -> f32 {
    (percent / 100.0).clamp(0.0, 1.0).sqrt()
}

/// Graphics, processor, memory, battery.
fn levels(info: &Info) -> [f32; 4] {
    let r = info.usage;
    let used = r.map_or([0.52, 0.30, 0.42], |r| [filled(r.gpu.unwrap_or(0.0)), filled(r.cpu), filled(r.memory)]);
    [used[0], used[1], used[2], info.battery.percent as f32 / 100.0]
}

/// One layer, as painted.
pub struct Layer {
    name: u64,
    key: u64,
    /// Left, top, width and height in the widget, in 1080p pixels.
    area: [f32; 4],
    motions: Vec<Motion>,
    /// Nothing if the last one is still right.
    image: Option<clock::Image>,
}

/// Where a widget is painted. Coordinates are 1080p pixels from its top left corner.
pub struct Stage<'a> {
    unit: f32,
    seed: u64,
    have: &'a HashMap<u64, u64>,
    layers: Vec<Layer>,
    size: (f32, f32),
    anchor: Option<(f32, f32)>,
    crisp: bool,
    larger: f32,
}

fn hashed(v: impl Hash) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

impl Stage<'_> {
    /// How large the widget is. It is kept on the screen, so nothing important may lie outside.
    pub fn size(&mut self, w: f32, h: f32) {
        self.size = (w * self.larger, h * self.larger);
    }

    /// Makes everything that follows this many times as large.
    pub fn larger(&mut self, times: f32) {
        self.larger = times;
    }

    /// For pixel art: layers move in whole pixels.
    pub fn crisp(&mut self) {
        self.crisp = true;
    }

    /// Adds a layer over the others. `area` is left, top, width and height; in `paint` its corner is (0, 0).
    /// `says` is everything that `paint` depends on, such as the text: it is painted again only when that changes.
    pub fn layer(&mut self, name: &str, says: impl Hash, area: [f32; 4], motions: &[Motion], paint: impl FnOnce(&mut Canvas)) {
        let name = hashed((self.seed, name));
        let key = hashed((says, area.map(f32::to_bits), self.larger.to_bits(), self.unit.to_bits()));
        let image = (self.have.get(&name) != Some(&key)).then(|| {
            Canvas::new(area[2], area[3], self.unit * self.larger).map(|mut c| {
                paint(&mut c);
                c.take()
            }).unwrap_or(clock::Image { w: 1, h: 1, px: vec![[0; 4]] })
        });
        self.layers.push(Layer { name, key, area: area.map(|v| v * self.larger), motions: motions.iter().map(|m| m.larger(self.larger)).collect(), image });
    }
}

/// A painted widget.
pub struct Piece {
    kind: usize,
    size: (f32, f32),
    /// The point that is put at its place on the screen.
    anchor: (f32, f32),
    crisp: bool,
    layers: Vec<Layer>,
}

/// Everything that decides what the widgets look like.
#[derive(Clone)]
pub struct Want {
    pub scene: usize,
    /// One of the fixed clock styles, instead of the clock of this set.
    pub style: Option<usize>,
    pub shown: [bool; 3],
    pub moved: bool,
    pub unit: f32,
    pub info: Info,
}

impl Want {
    pub fn new(s: &Settings, unit: f32, usage: Option<Reading>) -> Self {
        let power = battery();
        Want {
            scene: s.scene,
            style: s.clock.checked_sub(2),
            shown: [s.widgets && s.clock != 0, s.widgets && s.bars >> s.scene & 1 != 0, s.widgets && s.battery && power.is_some()],
            moved: s.spots[CLOCK][s.scene].is_some(),
            unit: unit * clock::SIZES[s.clock_size].1,
            info: Info { now: clock::Now::get(s), usage, battery: power.unwrap_or(Battery { percent: 100, charging: true }) },
        }
    }

    /// For the desktop: until there is a reading, the levels are empty instead of an example.
    pub fn measured(&mut self) {
        self.info.usage.get_or_insert(Reading { gpu: None, cpu: 0.0, memory: 0.0, megabytes: 0 });
    }

    /// The same moment and battery in every picture.
    #[cfg(test)]
    pub fn example(&mut self) {
        self.info.now = clock::Now::fixed(false);
        let percent = std::env::var("SAGE_POWER").map_or(82, |v| v.parse().unwrap());
        self.info.battery = Battery { percent, charging: percent == 100 };
        self.shown = [true; 3];
    }

    /// The same key means the same pictures.
    fn key(&self) -> u64 {
        let i = &self.info;
        let used = if self.shown[USAGE] { i.used() } else { Default::default() };
        let power = if self.shown[BATTERY] { (i.battery.percent, i.battery.charging) } else { (0, false) };
        let now = if self.shown[CLOCK] { i.now.stamp() } else { 0 };
        hashed((self.scene, self.style, self.shown, self.moved, self.unit.to_bits(), now, used, power))
    }

    /// Paints what is not in `have` (names and keys of layers).
    pub fn paint(&self, have: &HashMap<u64, u64>) -> Vec<Piece> {
        let face = FACES[self.scene];
        (0..3).filter(|&kind| self.shown[kind]).map(|kind| {
            let seed = hashed((self.scene, kind, self.style.filter(|_| kind == CLOCK)));
            let mut stage = Stage { unit: self.unit, seed, have, layers: Vec::new(), size: (100.0, 100.0), anchor: None, crisp: false, larger: 1.0 };
            match (kind, self.style) {
                (CLOCK, Some(style)) => fixed(&mut stage, style, self),
                (CLOCK, None) => (face.clock)(&mut stage, &self.info),
                (USAGE, _) => (face.usage)(&mut stage, &self.info),
                _ => (face.battery)(&mut stage, &self.info),
            }
            let Stage { size, anchor, crisp, layers, .. } = stage;
            Piece { kind, size, anchor: anchor.unwrap_or((size.0 / 2.0, size.1 / 2.0)), crisp, layers }
        }).collect()
    }
}

/// The clock that belongs to a scene as one picture that fits in a card of this size, at rest.
pub fn card(scene: usize, s: &Settings, card: (f32, f32)) -> Option<clock::Image> {
    let mut want = Want::new(s, 1.0, None);
    (want.scene, want.style, want.shown, want.unit) = (scene, None, [true, false, false], 0.02);
    let size = want.paint(&HashMap::new()).pop()?.size;
    let unit = (card.0 * 0.86 / size.0).min(card.1 * 0.80 / size.1);
    want.unit = unit;
    let piece = want.paint(&HashMap::new()).pop()?;
    let mut c = Canvas::new(card.0, card.1, 1.0).ok()?;
    let corner = ((card.0 - size.0 * unit) / 2.0, (card.1 - size.1 * unit) / 2.0);
    for layer in piece.layers {
        let image = layer.image?;
        let part = layer.motions.iter().fold([0.0, 0.0, 1.0, 1.0], |part, m| match m {
            Motion::Fill { from: Side::Bottom, .. } => [0.0, 0.5, 1.0, 1.0],
            Motion::Fill { from: Side::Left, .. } => [0.0, 0.0, 0.5, 1.0],
            _ => part,
        });
        let at = ((corner.0 + layer.area[0] * unit).round() as i32, (corner.1 + layer.area[1] * unit).round() as i32);
        let hidden = layer.motions.iter().any(|m| matches!(m, Motion::Shine { .. } | Motion::Travel { .. }));
        c.stamp(&image, at, part, if hidden { 0.35 } else { 1.0 });
    }
    Some(c.take())
}

/// One of the clocks that go with every wallpaper, as a single layer.
fn fixed(stage: &mut Stage, style: usize, want: &Want) {
    let unit = want.unit;
    let key = hashed((want.info.now.stamp(), want.moved, unit.to_bits()));
    let name = hashed((stage.seed, "fixed"));
    let Ok(mut image) = clock::render(style, want.scene, &want.info.now, unit) else { return };
    let gap = (14.0 * unit) as i32;
    let [l, t, r, b] = image.visible();
    let (l, t) = ((l - gap).max(0), (t - gap).max(0));
    let (r, b) = ((r + gap).min(image.w as i32), (b + gap).min(image.h as i32));
    if want.moved {
        clock::shade(&mut image, want.scene, unit, 0.62);
    }
    let area = [0.0, 0.0, image.w as f32 / unit, image.h as f32 / unit];
    stage.size = ((r - l) as f32 / unit, (b - t) as f32 / unit);
    stage.anchor = Some((area[2] / 2.0 - l as f32 / unit, area[3] / 2.0 - t as f32 / unit));
    let area = [-l as f32 / unit, -t as f32 / unit, area[2], area[3]];
    let image = (stage.have.get(&name) != Some(&key)).then_some(image);
    stage.layers.push(Layer { name, key, area, motions: Vec::new(), image });
}

/// Where a widget's anchor goes, as fractions of the screen, and whether the user put it there.
fn place(s: &Settings, kind: usize) -> ((f32, f32), bool) {
    if let Some((x, y)) = s.spots[kind][s.scene] {
        let part = |v: u16| v as f32 / clock::SPOT_MAX as f32;
        return ((part(x), part(y)), true);
    }
    match (kind, s.clock_place) {
        (CLOCK, 1) => ((0.18, 0.30), false),
        (CLOCK, 2) => ((0.50, 0.30), false),
        (CLOCK, 3) => ((0.82, 0.30), false),
        (CLOCK, _) if s.clock > 1 => (clock::calm(s.scene), false),
        _ => (FACES[s.scene].places[kind], false),
    }
}

/// The top left corner of every piece on a picture of this size, inside `free` and not on top of each other.
fn arrange(s: &Settings, pieces: &[Piece], unit: f32, size: (u32, u32), free: clock::Area) -> Vec<(f32, f32)> {
    let mut taken: Vec<[f32; 4]> = Vec::new();
    pieces.iter().map(|p| {
        let (w, h) = (p.size.0 * unit, p.size.1 * unit);
        let (wanted, moved) = place(s, p.kind);
        // Unless the user put it there, it keeps off the edges and the column of icons
        let short = size.0.min(size.1) as f32 / 1080.0;
        let (edge, icons) = if moved { (0.0, 0.0) } else { (12.0 * short, 104.0 * short) };
        let fit = |v: f32, len: f32, from: f32, to: f32| v.min(to - len).max(from).round();
        let inside = |x: f32, y: f32| (
            fit(x, w, free[0] as f32 + icons, free[2] as f32 - edge),
            fit(y, h, free[1] as f32 + edge, free[3] as f32 - edge),
        );
        let first = inside(wanted.0 * size.0 as f32 - p.anchor.0 * unit, wanted.1 * size.1 as f32 - p.anchor.1 * unit);
        let gap = 10.0 * short;
        let clear = |(x, y): (f32, f32), gap: f32| {
            taken.iter().all(|t| x >= t[2] + gap || x + w + gap <= t[0] || y >= t[3] + gap || y + h + gap <= t[1])
        };
        let spot = if moved || clear(first, 0.0) {
            first
        } else {
            // The nearest place that is free
            let step = size.0.min(size.1) as f32 / 48.0;
            let far = |a: (f32, f32)| (a.0 - first.0).hypot(a.1 - first.1);
            let (across, down) = ((size.0 as f32 / step) as i32, (size.1 as f32 / step) as i32);
            (-across..=across).flat_map(|x| (-down..=down).map(move |y| (x, y)))
                .map(|(x, y)| inside(first.0 + x as f32 * step, first.1 + y as f32 * step))
                .filter(|&at| clear(at, gap))
                .min_by(|&a, &b| far(a).total_cmp(&far(b)))
                .unwrap_or(first)
        };
        taken.push([spot.0, spot.1, spot.0 + w, spot.1 + h]);
        spot
    }).collect()
}

/// The part of the main screen without the taskbar, in the pixels of a picture of this size.
pub fn free(size: (u32, u32)) -> clock::Area {
    shell::main_monitor().map_or([0, 0, size.0 as i32, size.1 as i32], |(all, work)| {
        let x = |v: i32| (v - all.left) * size.0 as i32 / (all.right - all.left).max(1);
        let y = |v: i32| (v - all.top) * size.1 as i32 / (all.bottom - all.top).max(1);
        [x(work.left), y(work.top), x(work.right), y(work.bottom)]
    })
}
