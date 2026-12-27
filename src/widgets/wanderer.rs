//! Wanderer: a hand-drawn map. The marker walks its trail once an hour.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.215, 0.215), (0.185, 0.505), (0.885, 0.135)] };

const INK: u32 = 0x4A3426;
const RED: u32 = 0xB5432E;
const MOSS: u32 = 0x5E7F45;
const SHADE: u32 = 0x14201C;

fn hand(size: f32, weight: i32) -> Font {
    font(w!("Palatino Linotype"), size, weight)
}

/// Old paper with torn edges and darker corners.
fn map(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    let edge = move |px: f32, py: f32| {
        let rough = 1.7 * (px * 0.21 + py * 0.13).sin() + 1.3 * (px * 0.47 - py * 0.39).sin();
        ((px - x - w / 2.0).abs() - w / 2.0).max((py - y - h / 2.0).abs() - h / 2.0) + 3.0 + rough
    };
    c.shape(Paint { top: 0xF9E9C4, bottom: 0xE9CD98, alpha: 0.98 }, edge);
    c.haze(0xA8763E, |px, py| {
        let d = -edge(px, py);
        if d < 0.0 { 0.0 } else { 0.42 * (1.0 - d / 26.0).max(0.0).powi(2) }
    });
    for t in [1.0 / 3.0, 2.0 / 3.0] {
        c.block(x + w * t, y + 5.0, 1.4, h - 10.0, faded(0x9A6E3C, 0.26)); // folds
        c.block(x + w * t + 1.4, y + 5.0, 1.4, h - 10.0, faded(0xFFFFFF, 0.30));
    }
    c.halo(SHADE, 15.0, 0.62);
}

/// The trail along the bottom of the map.
fn trail(x: f32) -> f32 {
    26.0 + 7.0 * (x * 0.026).sin()
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(560.0, 320.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("map", (&time, &date), [-20.0, -16.0, 600.0, 360.0], &[], |c| {
        map(c, 20.0, 16.0, 560.0, 320.0);
        c.text(&time, &hand(150.0, 700), 262.0, 168.0, solid(INK));
        c.text(&date, &fit(&date, Font { italic: true, ..hand(32.0, 400) }, 400.0), 262.0, 224.0, solid(RED));
        for (px, py) in [(60.0, 300.0), (84.0, 306.0), (520.0, 262.0), (546.0, 268.0)] {
            c.poly(&[(px, py - 26.0), (px + 9.0, py), (px - 9.0, py)], solid(MOSS)); // trees
            c.block(px - 1.2, py, 2.4, 6.0, solid(INK));
        }
    });
    s.layer("trail", (), [80.0, 236.0, 400.0, 52.0], &[], |c| {
        for n in 0..27 {
            let x = 12.0 + n as f32 * 14.0;
            c.line((x, trail(x)), (x + 7.0, trail(x + 7.0)), 3.0, faded(INK, 0.8));
        }
        c.line((382.0, 18.0), (394.0, 32.0), 4.0, solid(RED));
        c.line((394.0, 18.0), (382.0, 32.0), 4.0, solid(RED));
    });
    s.layer("marker", (), [76.0, 218.0, 32.0, 46.0], &[Slide { to: (364.0, 0.0), by: Level::Minute }], |c| {
        c.shape(solid(RED), |x, y| {
            let round = (x - 16.0).hypot(y - 14.0) - 11.0;
            let point = ((x - 16.0).abs() * 0.88 + (y - 40.0) * 0.47).max(17.0 - y);
            round.min(point)
        });
        c.disc((16.0, 14.0), 4.4, solid(0xF9E9C4));
    });
    s.layer("rose", (), [446.0, 30.0, 92.0, 92.0], &[], |c| {
        c.arc((46.0, 46.0), 38.0, 2.0, 1.0, solid(INK), solid(0));
        c.arc((46.0, 46.0), 32.0, 1.0, 1.0, faded(INK, 0.6), solid(0));
        for n in 0..8 {
            let (sin, cos) = (n as f32 * std::f32::consts::PI / 4.0).sin_cos();
            let from = if n % 2 == 0 { 25.0 } else { 29.0 };
            c.line((46.0 + from * sin, 46.0 - from * cos), (46.0 + 37.0 * sin, 46.0 - 37.0 * cos), 2.0, solid(INK));
        }
    });
    s.layer("needle", (), [446.0, 30.0, 92.0, 92.0], &[Sway { pivot: (46.0, 46.0), degrees: 7.0, seconds: 6.0, phase: 0.0 }], |c| {
        c.poly(&[(56.0, 20.0), (51.0, 48.0), (41.0, 44.0)], solid(RED));
        c.poly(&[(36.0, 72.0), (51.0, 48.0), (41.0, 44.0)], solid(INK));
        c.disc((46.0, 46.0), 3.0, solid(0xF9E9C4));
    });
}

/// Three hills, each with a shape of its own: how far below the top of the picture the ground is.
fn hill(n: usize, x: f32) -> f32 {
    let t = (x - 60.0) / 60.0;
    let top = [0.0, 0.18, -0.14][n];
    let side = 1.0 - (t - top).abs() / (1.0 + if t > top { -top } else { top });
    88.0 - 80.0 * side.max(0.0).powf([1.0, 0.72, 0.86][n]) + 2.4 * (x * 0.4 + n as f32).sin() * side.max(0.0).sqrt()
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(420.0, 202.0);
    let used = i.used();
    s.layer("map", (), [-20.0, -16.0, 460.0, 242.0], &[], |c| {
        map(c, 20.0, 16.0, 420.0, 202.0);
        for (n, name) in ["Graphics", "Processor", "Memory"].into_iter().enumerate() {
            c.text(name, &hand(22.0, 700), 96.0 + n as f32 * 134.0, 164.0, solid(INK));
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = 16.0 + n as f32 * 134.0;
        s.layer(&format!("hill{n}"), (), [x, 28.0, 120.0, 92.0], &[], |c| {
            c.shape(faded(INK, 0.16), |px, py| (hill(n, px) - py).max(py - 88.0) * 0.7);
            c.shape(solid(INK), |px, py| ((py - hill(n, px)).abs() * 0.62).max((px - 60.0).abs() - 58.0) - 1.2);
        });
        s.layer(&format!("climbed{n}"), (), [x, 28.0, 120.0, 92.0], &[Fill { from: Side::Bottom, by }], |c| {
            c.shape(Paint { top: 0xA9C06A, bottom: MOSS, alpha: 1.0 }, |px, py| (hill(n, px) + 3.0 - py).max(py - 88.0) * 0.7);
        });
        s.layer(&format!("used{n}"), &used[n], [x, 152.0, 120.0, 36.0], &[], |c| {
            c.text(&used[n], &hand(20.0, 700), 60.0, 22.0, solid(RED));
        });
    }
}

/// A flame that stands on (0, 0).
fn flame(x: f32, y: f32, r: f32) -> f32 {
    let t = (-y / (r * 2.7)).clamp(0.0, 1.0);
    let half = r * (t * 6.0).min(1.0).sqrt() * (1.0 - t).powf(0.75);
    ((x - r * 0.28 * (t * 5.0).sin() * t).abs() - half).max(y).max(-y - r * 2.7)
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(196.0, 202.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    s.layer("map", (&charge, charging), [-20.0, -16.0, 236.0, 242.0], &[], |c| {
        map(c, 20.0, 16.0, 196.0, 202.0);
        c.text(&charge, &hand(29.0, 700), 118.0, 170.0, solid(RED));
        c.text(i.power(), &hand(22.0, 700), 118.0, 197.0, solid(if i.low() { RED } else { INK }));
        for (r, rgb) in [(23.0, 0x8A6A4A), (14.0, 0x8A6A4A)] {
            c.shape(faded(rgb, 0.45), |x, y| flame(x - 118.0, y - 124.0, r).abs() - 0.9);
        }
    });
    // The fuller the battery, the higher the fire
    let up = Fill { from: Side::Bottom, by: Level::Battery };
    for (n, (r, top, bottom, seconds)) in [(30.0, 0xFFB347, 0xD9482B, 3.4), (19.0, 0xFFF0A8, 0xFF9A3C, 2.6)].into_iter().enumerate() {
        let sway = Sway { pivot: (45.0, 86.0), degrees: 3.5, seconds, phase: n as f32 * 0.4 };
        s.layer(&format!("flame{n}"), (), [53.0, 22.0, 90.0, 88.0], &[sway, up, Breathe { low: 0.86, seconds: seconds * 0.8, phase: 0.2 }], |c| {
            c.shape(Paint { top, bottom, alpha: 1.0 }, |x, y| flame(x - 45.0, y - 86.0, r));
        });
    }
    s.layer("logs", (), [48.0, 94.0, 100.0, 34.0], &[], |c| {
        c.line((16.0, 24.0), (84.0, 12.0), 10.0, solid(0x6B4329));
        c.line((16.0, 12.0), (84.0, 24.0), 10.0, solid(0x835636));
        c.disc((84.0, 24.0), 4.0, solid(0xE2BE8C));
        c.disc((84.0, 12.0), 4.0, solid(0xD3AB78));
    });
}

pub const SKIN: Skin = Skin {
    ink: INK, soft: 0x80624A, accent: RED, on_accent: 0xFFF6E0, edge: (0xFFFFFF, 0.0),
    title: font(w!("Palatino Linotype"), 21.0, 700), body: font(w!("Palatino Linotype"), 21.0, 400), number: font(w!("Palatino Linotype"), 62.0, 700),
    ground: |c, [x, y, w, h], _| map(c, x, y, w, h), mark, life: skin::no_life, calm: (0.78, 0.40),
};

/// A cross where it was, as on a map; or a place still to find.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        let d = r * 0.62;
        c.line((at.0 - d, at.1 - d), (at.0 + d, at.1 + d), r * 0.34, solid(k.accent));
        c.line((at.0 + d, at.1 - d * 0.9), (at.0 - d * 0.9, at.1 + d), r * 0.34, solid(k.accent));
    } else {
        for n in 0..8 {
            let (sin, cos) = (n as f32 * std::f32::consts::TAU / 8.0).sin_cos();
            c.disc((at.0 + cos * r * 0.82, at.1 + sin * r * 0.82), (r * 0.13).max(1.0), faded(k.ink, 0.65));
        }
    }
}
