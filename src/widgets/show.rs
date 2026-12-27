//! Widgets on the graphics card: keeps their layers and draws them where they are at this moment.
use super::*;
use crate::gfx::{Gpu, Sprite};
use std::f32::consts::TAU;
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use windows::Win32::Graphics::Direct3D11::*;

/// How long a layer takes to change, and a widget to appear, in seconds.
const CHANGE: f32 = 0.45;
const FLIP: f32 = 0.5;
const ARRIVE: f32 = 0.9;

struct Kept {
    key: u64,
    view: ID3D11ShaderResourceView,
    /// What it showed before, until it has changed.
    old: Option<ID3D11ShaderResourceView>,
    size: (f32, f32),
    changed: f32,
    /// It changes all the time, which is no reason to draw more often.
    calm: bool,
}

struct Shown {
    piece: Piece,
    at: (f32, f32),
    /// How many times its usual size it has now, and with which it was painted. Until it is painted anew, the old picture is stretched.
    times: f32,
    painted: f32,
    /// Where and how large it is seen, on its way to `at` and `times`.
    seen: Option<[f32; 3]>,
    born: f32,
}

type Job = (u64, Receiver<Vec<Piece>>);

/// The widgets on one picture.
pub struct Show {
    pub size: (u32, u32),
    pub free: clock::Area,
    scene: usize,
    unit: f32,
    kept: HashMap<u64, Kept>,
    pieces: Vec<Shown>,
    key: Option<u64>,
    job: Option<Job>,
    asked: Option<Want>,
    levels: [f32; 6],
    goals: [f32; 6],
    /// Follows the glasses of water slowly. The water moves for as long as it is behind.
    calmed: f32,
    time: f32,
    /// The user switched animations off in Windows.
    pub still: bool,
    fresh: bool,
    /// Widgets glide to a new place, except for the one that the mouse holds.
    pub glides: bool,
    pub held: Option<usize>,
    /// For what `arrange` found the places.
    placed: u64,
}

/// How to draw them, other than in their places.
#[derive(Clone, Copy)]
pub struct Lens {
    /// Only this one, with its middle here.
    pub only: Option<(usize, (f32, f32))>,
    /// Where the picture's own corner is on the target.
    pub corner: (f32, f32),
    pub zoom: f32,
    pub alpha: f32,
}

impl Default for Lens {
    fn default() -> Self {
        Lens { only: None, corner: (0.0, 0.0), zoom: 1.0, alpha: 1.0 }
    }
}

impl Show {
    pub fn new(size: (u32, u32), free: clock::Area) -> Self {
        Show {
            size, free, scene: usize::MAX, unit: 1.0, kept: HashMap::new(), pieces: Vec::new(), key: None, job: None, asked: None,
            levels: [0.0; 6], goals: [0.0; 6], calmed: 0.0, time: 0.0, still: false, fresh: true, glides: false, held: None, placed: 0,
        }
    }

    /// For a picture of this size on the desktop; `s.clock_size` comes on top.
    pub fn unit(size: (u32, u32)) -> f32 {
        size.0.min(size.1) as f32 / 1080.0
    }

    /// Paints what changed, on another thread, and takes over what is done. Returns whether something new can be seen.
    pub fn update(&mut self, gpu: &Gpu, s: &Settings, want: Want) -> Result<bool> {
        self.goals = levels(&want.info);
        if self.unit != want.unit {
            // What is there is stretched until it is painted anew
            let by = self.unit / want.unit;
            self.pieces.iter_mut().for_each(|p| p.painted *= by);
            self.unit = want.unit;
        }
        let key = want.key();
        if self.key != Some(key) && self.job.as_ref().map(|j| j.0) != Some(key) && self.job.is_none() {
            let have: HashMap<u64, u64> = self.kept.iter().map(|(&name, k)| (name, k.key)).collect();
            let (send, receive) = channel();
            self.asked = Some(want.clone());
            std::thread::spawn(move || {
                let _ = send.send(want.paint(&have));
            });
            self.job = Some((key, receive));
        }
        let Some((key, painted)) = &self.job else {
            self.arrange(s);
            return Ok(false);
        };
        let key = *key;
        let pieces = match painted.try_recv() {
            Ok(pieces) => pieces,
            Err(TryRecvError::Empty) => return Ok(false),
            Err(TryRecvError::Disconnected) => Vec::new(), // it failed: show nothing rather than try for ever
        };
        self.job = None;
        self.take(gpu, s, key, pieces)?;
        Ok(true)
    }

    /// Waits for what `update` began.
    #[cfg(test)]
    pub fn finish(&mut self, gpu: &Gpu, s: &Settings) -> Result<()> {
        if let Some((key, painted)) = self.job.take() {
            self.take(gpu, s, key, painted.recv().unwrap())?;
        }
        Ok(())
    }

    fn take(&mut self, gpu: &Gpu, s: &Settings, key: u64, mut pieces: Vec<Piece>) -> Result<()> {
        let want = self.asked.take();
        let same = want.as_ref().is_some_and(|w| w.scene == s.scene);
        if !same {
            // Another wallpaper was chosen meanwhile
            self.key = None;
            return Ok(());
        }
        let unit = want.map_or(self.unit, |w| w.unit) / self.unit;
        let stayed = self.scene == s.scene;
        self.scene = s.scene;
        self.key = Some(key);
        let mut names = Vec::new();
        for layer in pieces.iter_mut().flat_map(|p| &mut p.layers) {
            names.push(layer.name);
            let Some(image) = layer.image.take() else { continue };
            let view = gpu.layer(&image)?;
            let size = (image.w as f32, image.h as f32);
            let before = self.kept.remove(&layer.name).filter(|k| k.size == size && !self.still);
            let changed = if before.is_some() { self.time } else { f32::MIN };
            self.kept.insert(layer.name, Kept { key: layer.key, view, old: before.map(|k| k.view), size, changed, calm: layer.motions.iter().any(|m| matches!(m, Motion::Tick)) });
        }
        self.kept.retain(|name, _| names.contains(name));
        let old = std::mem::take(&mut self.pieces);
        let time = self.time;
        // One after another, but one that comes alone is there at once
        let mut waiting = 0.0;
        self.pieces = pieces.into_iter().map(|piece| {
            // One that was there already does not arrive again
            let first = piece.layers.first().map(|l| l.name);
            let born = old.iter().find(|o| o.piece.layers.first().map(|l| l.name) == first).map(|o| o.born);
            let born = born.unwrap_or_else(|| {
                waiting += 0.14;
                if self.still { f32::MIN } else { time + waiting - 0.14 }
            });
            let seen = old.iter().find(|o| o.piece.kind == piece.kind && stayed).and_then(|o| o.seen);
            let times = piece.percent as f32 / 100.0;
            Shown { times, painted: times * unit, seen, piece, at: (0.0, 0.0), born }
        }).collect();
        self.placed = 0;
        if std::mem::take(&mut self.fresh) && self.still {
            self.levels = self.goals;
            self.calmed = self.goals[5];
        }
        self.arrange(s);
        Ok(())
    }

    /// Puts the widgets where the settings say.
    pub fn arrange(&mut self, s: &Settings) {
        // This is asked for with every picture, so it is only worked out when something is different
        let sizes: Vec<_> = self.pieces.iter().map(|p| (p.piece.kind, [p.piece.size.0, p.piece.size.1, p.piece.anchor.0, p.piece.anchor.1].map(f32::to_bits))).collect();
        let spots: [_; ALL] = std::array::from_fn(|kind| s.spots[kind][s.scene]);
        let percent: [_; ALL] = std::array::from_fn(|kind| s.sizes[kind][s.scene]);
        let placed = hashed((sizes, percent, spots, s.scene, s.clock_place, s.clock > 1, self.unit.to_bits(), self.size, self.free));
        if self.placed == placed {
            return;
        }
        self.placed = placed;
        let pieces: Vec<Piece> = self.pieces.iter().map(|p| Piece { layers: Vec::new(), buttons: Vec::new(), ..p.piece }).collect();
        for (shown, at) in self.pieces.iter_mut().zip(super::arrange(s, &pieces, self.unit, self.size, self.free)) {
            shown.at = at;
            shown.times = times(s, shown.piece.kind);
        }
    }

    /// Another size of the picture. The widgets stay, and are painted anew for it.
    pub fn resize(&mut self, size: (u32, u32), free: clock::Area) {
        let by = (size.0 as f32 / self.size.0 as f32, size.1 as f32 / self.size.1 as f32);
        for seen in self.pieces.iter_mut().filter_map(|p| p.seen.as_mut()) {
            (seen[0], seen[1]) = (seen[0] * by.0, seen[1] * by.1);
        }
        (self.size, self.free) = (size, free);
    }

    /// Left, top, right and bottom of the widgets as they are seen, also on their way.
    pub fn seen(&self) -> Vec<(usize, [f32; 4])> {
        self.pieces.iter().map(|p| {
            let [x, y, times] = p.seen.unwrap_or([p.at.0, p.at.1, p.times]);
            let u = self.unit * times;
            (p.piece.kind, [x, y, x + p.piece.size.0 * u, y + p.piece.size.1 * u])
        }).collect()
    }

    /// Whether one is on its way.
    pub fn gliding(&self) -> bool {
        self.pieces.iter().any(|p| p.seen.is_some_and(|s| s != [p.at.0, p.at.1, p.times]))
    }

    /// Left, top, right and bottom of the widgets in the picture, and the point that is saved as their place.
    pub fn areas(&self) -> Vec<(usize, [f32; 4], (f32, f32))> {
        self.pieces.iter().map(|p| {
            let u = self.unit * p.times;
            let (x, y) = p.at;
            (p.piece.kind, [x, y, x + p.piece.size.0 * u, y + p.piece.size.1 * u], (x + p.piece.anchor.0 * u, y + p.piece.anchor.1 * u))
        }).collect()
    }

    /// What a click at this point of the picture is meant for.
    pub fn hit(&self, (x, y): (f32, f32)) -> Option<Action> {
        self.pieces.iter().rev().flat_map(|p| p.piece.buttons.iter().rev().map(move |b| (p, b))).find(|(p, (_, a))| {
            let u = self.unit * p.times;
            let (x, y) = ((x - p.at.0) / u - a[0], (y - p.at.1) / u - a[1]);
            (0.0..a[2]).contains(&x) && (0.0..a[3]).contains(&y)
        }).map(|(_, b)| b.0)
    }

    /// How high the clock for this wallpaper is, before it is made larger or smaller.
    pub fn height(&self, scene: usize) -> Option<f32> {
        self.pieces.iter().find(|p| p.piece.kind == CLOCK && self.scene == scene).map(|p| p.piece.size.1)
    }

    /// Lets time pass.
    pub fn step(&mut self, seconds: f32) {
        self.time += seconds;
        let near = |pull: f32| if self.still { 1.0 } else { 1.0 - (-seconds * pull).exp() };
        for (level, goal) in self.levels.iter_mut().zip(self.goals) {
            *level += (goal - *level) * near(2.6);
        }
        let (pull, jump) = (near(15.0), self.still || !self.glides);
        for p in &mut self.pieces {
            let goal = [p.at.0, p.at.1, p.times];
            p.seen = Some(match p.seen {
                Some(seen) if !jump && self.held != Some(p.piece.kind) => {
                    let next: [f32; 3] = std::array::from_fn(|i| seen[i] + (goal[i] - seen[i]) * pull);
                    if (next[0] - goal[0]).abs() < 0.3 && (next[1] - goal[1]).abs() < 0.3 && (next[2] - goal[2]).abs() < 0.002 { goal } else { next }
                }
                _ => goal,
            });
        }
        // Water is poured faster than the other levels move
        self.levels[5] += (self.goals[5] - self.levels[5]) * near(2.4);
        self.calmed += (self.goals[5] - self.calmed) * near(1.5);
    }

    /// Whether something is being painted.
    pub fn busy(&self) -> bool {
        self.job.is_some()
    }

    /// Whether a widget arrives or changes: worth a few more pictures a second.
    pub fn lively(&self) -> bool {
        self.pieces.iter().any(|p| self.time - p.born < ARRIVE)
            || self.kept.values().any(|k| !k.calm && self.time - k.changed < FLIP)
            || (self.pieces.iter().any(|p| p.piece.kind == WATER) && (self.goals[5] - self.calmed).abs() > 0.02)
    }

    fn level(&self, l: Level, parts: [f32; 2]) -> f32 {
        match l {
            Level::Graphics => self.levels[0],
            Level::Processor => self.levels[1],
            Level::Memory => self.levels[2],
            Level::Battery => self.levels[3],
            Level::Timer => self.levels[4],
            Level::Minute => parts[0],
            Level::Hour => parts[1],
        }
    }

    /// Draws the widgets on the target that is set, over what is there.
    pub fn draw(&mut self, gpu: &Gpu, scene: usize, now: &clock::Now, lens: Lens) {
        if scene != self.scene {
            return; // those for the new wallpaper are still being painted
        }
        let parts = now.parts();
        for shown in &self.pieces {
            let p = &shown.piece;
            let [x, y, times] = shown.seen.unwrap_or([shown.at.0, shown.at.1, shown.times]);
            // `u` is what it was painted with, `stretch` what is missing to its size now
            let (u, stretch) = (self.unit * shown.painted, times / shown.painted);
            let stretch = if (stretch - 1.0).abs() < 1e-4 { 1.0 } else { stretch };
            let corner = match lens.only {
                Some((kind, _)) if kind != p.kind => continue,
                Some((_, c)) => (c.0 - p.size.0 / 2.0 * u * stretch * lens.zoom, c.1 - p.size.1 / 2.0 * u * stretch * lens.zoom),
                None => (lens.corner.0 + x * lens.zoom, lens.corner.1 + y * lens.zoom),
            };
            let age = ((self.time - shown.born) / ARRIVE).clamp(0.0, 1.0);
            let rest = 1.0 - (1.0 - age).powi(3);
            let rise = (1.0 - rest) * 18.0;
            for layer in &p.layers {
                let Some(kept) = self.kept.get(&layer.name) else { continue };
                let mut at = Move { alpha: rest * lens.alpha, shift: (0.0, rise), ..Move::default() };
                let mut flip = false;
                for m in &layer.motions {
                    if let Motion::Pour { glass, empty, full } = *m {
                        let of = |level: f32| (level - glass as f32).clamp(0.0, 1.0);
                        let (now, calm) = (of(self.levels[5]), of(self.calmed));
                        at.pour = (empty + (full - empty) * now, (now - calm) * 11.0 * (now * 2.0).min(1.0) * (self.time * 10.5).sin());
                        at.alpha *= (now * 12.0).min(1.0);
                    }
                    flip |= matches!(m, Motion::Flip);
                    at.apply(m, if self.still { 0.0 } else { self.time }, self.still, |l| self.level(l, parts));
                }
                if at.alpha <= 0.0 {
                    continue; // an empty glass
                }
                if p.crisp && at.turn == 0.0 {
                    at.shift = ((at.shift.0 * u).round() / u, (at.shift.1 * u).round() / u);
                }
                let changing = ((self.time - kept.changed) / if flip { FLIP } else if kept.calm { 0.22 } else { CHANGE }).clamp(0.0, 1.0);
                let put = |view: &ID3D11ShaderResourceView, alpha: f32, tall: f32| {
                    let scale = lens.zoom * stretch;
                    let (sin, cos) = at.turn.sin_cos();
                    let half = (kept.size.0 / 2.0, kept.size.1 / 2.0);
                    // About the pivot, which lies this far from the layer's middle
                    let off = (at.pivot.0 * u - half.0, at.pivot.1 * u - half.1);
                    let turned = (off.0 * cos - off.1 * sin, off.0 * sin + off.1 * cos);
                    let middle = (
                        ((layer.area[0] + at.shift.0) * u + half.0 + off.0 - turned.0) * scale + corner.0,
                        ((layer.area[1] + at.shift.1) * u + half.1 + off.1 - turned.1) * scale + corner.1,
                    );
                    // Whole pixels where nothing turns, so that letters stay sharp
                    let middle = if at.turn == 0.0 && scale == 1.0 && at.whole {
                        ((middle.0 - half.0).round() + half.0, (middle.1 - half.1).round() + half.1)
                    } else {
                        middle
                    };
                    let tall = tall.max(0.004);
                    let reach = (
                        (half.0 * cos.abs() + half.1 * sin.abs() + at.wave.0.abs() * u) * scale,
                        (half.0 * sin.abs() + half.1 * cos.abs()) * scale * tall,
                    );
                    gpu.draw_layer(view, [middle.0 - reach.0, middle.1 - reach.1, middle.0 + reach.0, middle.1 + reach.1], &Sprite {
                        turn: [cos / scale, sin / scale, -sin / scale / tall, cos / scale / tall],
                        middle: [middle.0, middle.1],
                        size: [kept.size.0, kept.size.1],
                        part: at.part,
                        alpha: at.alpha * alpha,
                        shine: at.shine,
                        wave: at.wave.0 * u,
                        wave_length: at.wave.1 * u,
                        phase: at.wave.2,
                        soft: (at.soft * u).max(1.0),
                        pour: [at.pour.0 * u, at.pour.1 * u],
                    });
                };
                match &kept.old {
                    Some(old) if changing < 1.0 && flip => {
                        let t = changing * 2.0;
                        if t < 1.0 { put(old, 1.0, 1.0 - t * t) } else { put(&kept.view, 1.0, 1.0 - (2.0 - t).powi(2)) }
                    }
                    Some(old) if changing < 1.0 => {
                        let t = changing * changing * (3.0 - 2.0 * changing);
                        put(old, 1.0 - t, 1.0);
                        put(&kept.view, t, 1.0);
                    }
                    _ => put(&kept.view, 1.0, 1.0),
                }
            }
        }
        // Old pictures are not needed any more
        for k in self.kept.values_mut() {
            if self.time - k.changed > FLIP {
                k.old = None;
            }
        }
    }
}

/// Where a layer is, compared to where it was painted.
struct Move {
    shift: (f32, f32),
    turn: f32,
    pivot: (f32, f32),
    alpha: f32,
    part: [f32; 4],
    shine: f32,
    /// How far, how long, and where in it
    wave: (f32, f32, f32),
    whole: bool,
    soft: f32,
    /// Where the water ends, and how far it leans
    pour: (f32, f32),
}

impl Default for Move {
    fn default() -> Self {
        Move { shift: (0.0, 0.0), turn: 0.0, pivot: (0.0, 0.0), alpha: 1.0, part: [0.0, 0.0, 1.0, 1.0], shine: -9.0, wave: (0.0, 1.0, 0.0), whole: true, soft: 0.0, pour: (-1e4, 0.0) }
    }
}

impl Move {
    fn apply(&mut self, m: &Motion, time: f32, still: bool, level: impl Fn(Level) -> f32) {
        let wave = |seconds: f32, phase: f32| if still { 0.0 } else { ((time / seconds + phase) * TAU).sin() };
        // Two movements at once never add up to a rhythm that the eye picks up
        let loose = |seconds: f32, phase: f32| wave(seconds, phase) * 0.72 + wave(seconds * 0.618, phase * 1.7) * 0.28;
        match *m {
            Motion::Sway { pivot, degrees, seconds, phase } => {
                self.pivot = pivot;
                self.turn += degrees.to_radians() * loose(seconds, phase);
            }
            Motion::Bob { by, seconds, phase } => {
                let t = loose(seconds, phase);
                self.shift = (self.shift.0 + by.0 * t, self.shift.1 + by.1 * t);
                self.whole = false;
            }
            Motion::Breathe { low, seconds, phase } => {
                self.alpha *= if still { 1.0 } else { low + (1.0 - low) * (0.5 + 0.5 * loose(seconds, phase)) };
            }
            Motion::Travel { by, seconds, phase } => {
                let t = (time / seconds + phase).rem_euclid(1.0);
                self.shift = (self.shift.0 + by.0 * t, self.shift.1 + by.1 * t);
                self.alpha *= (t * 6.0).min((1.0 - t) * 4.0).clamp(0.0, 1.0);
                self.whole = false;
            }
            Motion::Spin { pivot, seconds } => {
                self.pivot = pivot;
                self.turn += time / seconds * TAU;
            }
            Motion::Turn { pivot, from, to, by } => {
                self.pivot = pivot;
                self.turn += (from + (to - from) * level(by)).to_radians();
            }
            Motion::Slide { to, by } => {
                let t = level(by);
                self.shift = (self.shift.0 + to.0 * t, self.shift.1 + to.1 * t);
                self.whole = false;
            }
            Motion::Fill { from, by } => {
                let t = level(by);
                match from {
                    Side::Left => self.part[2] = t,
                    Side::Right => self.part[0] = 1.0 - t,
                    Side::Top => self.part[3] = t,
                    Side::Bottom => self.part[1] = 1.0 - t,
                }
            }
            Motion::Fade { low, high, by } => self.alpha *= (low + (high - low) * level(by)).clamp(0.0, 1.0),
            // Passes in about a second and a half
            Motion::Shine { seconds, phase } => {
                if !still {
                    self.shine = -0.4 + (time / seconds + phase).rem_euclid(1.0) * seconds * 1.2;
                }
            }
            Motion::Wave { size, length, seconds } => {
                if !still {
                    self.wave = (size, length, -time / seconds * TAU);
                }
            }
            Motion::Soft(edge) => self.soft = edge,
            Motion::Flip | Motion::Tick | Motion::Pour { .. } => {}
        }
    }
}
