//! Rainy Window: the time written with a finger on misted glass, and drops that fill.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.29), (0.42, 0.575), (0.632, 0.575)] };

const MIST: u32 = 0xC9D3E6;
const WARM: u32 = 0xFFC98C;

/// Breath on glass: soft at its edge, and a little uneven.
fn mist(c: &mut Canvas, w: f32, h: f32, solid: f32) {
    c.haze(MIST, |x, y| {
        // How far inside a round patch, in pixels
        let (dx, dy) = ((x - w / 2.0).abs() - w / 2.0 + 120.0, (y - h / 2.0).abs() - h / 2.0 + 100.0);
        let inside = 100.0 - dx.max(0.0).hypot(dy.max(0.0));
        let uneven = (x * 0.019).sin() * (y * 0.031 + 1.0).cos() + 0.6 * (x * 0.043 + y * 0.027).sin();
        let t = ((inside - 14.0 + uneven * 7.0) / 62.0).clamp(0.0, 1.0);
        solid * t * t * (3.0 - 2.0 * t) * (1.0 + uneven * 0.05)
    });
}

fn hand(size: f32) -> Font {
    font(w!("Segoe Print"), size, 700)
}

/// Writes into the mist: clear glass, with a wet edge that catches the light.
fn write(c: &mut Canvas, s: &str, f: &Font, x: f32, y: f32) {
    let mut words = c.another();
    words.text(s, f, x, y, solid(0xFFFFFF));
    c.cut(&words);
    c.text(s, f, x, y, faded(0x0B0E1A, 0.62));
    let mut edge = c.another();
    edge.text(s, f, x - 1.6, y - 2.2, faded(0xFFFFFF, 0.75));
    edge.cut(&words);
    c.lay(&edge);
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(780.0, 350.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("glass", (&time, &date), [0.0, 0.0, 780.0, 350.0], &[], |c| {
        mist(c, 780.0, 350.0, 0.60);
        // Where water ran out of the letters
        let mut runs = c.another();
        for (x, to) in [(152.0, 292.0), (627.0, 318.0)] {
            runs.line((x, 196.0), (x, to), 5.0, solid(0xFFFFFF));
            runs.disc((x, to), 5.5, solid(0xFFFFFF));
        }
        c.cut(&runs);
        write(c, &time, &hand(172.0), 390.0, 210.0);
        write(c, &date, &fit(&date, hand(35.0), 440.0), 390.0, 280.0);
    });
    for (n, (x, y, by, seconds)) in [(152.0, 288.0, 44.0, 9.0), (627.0, 314.0, 26.0, 11.0)].into_iter().enumerate() {
        let run = Travel { by: (0.0, by), seconds, phase: n as f32 * 0.37 };
        s.layer(&format!("bead{n}"), (), [x - 11.0, y - 14.0, 22.0, 28.0], &[run], |c| bead(c, 11.0, 15.0, 7.0));
    }
}

/// A drop on the glass: dark above and light below, as it turns the world upside down.
fn bead(c: &mut Canvas, x: f32, y: f32, r: f32) {
    c.shape(Paint { top: 0x1A2136, bottom: 0xE8EEFA, alpha: 0.8 }, move |px, py| drop(px - x, py - y, r));
    c.disc((x - r * 0.35, y - r * 0.2), r * 0.24, faded(0xFFFFFF, 0.95));
}

/// The outline of a drop: round, with a point upwards.
fn drop(x: f32, y: f32, r: f32) -> f32 {
    if y > -r * 0.5 {
        return x.hypot(y) - r;
    }
    // Along the straight sides to the point
    let k = ((x.abs()) * 0.866 + (y + 2.0 * r) * -0.5).max(x.hypot(y) - 2.0 * r);
    k
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(470.0, 236.0);
    let used = i.used();
    s.layer("glass", (), [0.0, 0.0, 470.0, 236.0], &[], |c| {
        mist(c, 470.0, 236.0, 0.80);
        for (n, name) in ["Graphics", "Processor", "Memory"].into_iter().enumerate() {
            let x = 115.0 + n as f32 * 120.0;
            let mut hole = c.another();
            hole.shape(solid(0xFFFFFF), |px, py| drop(px - x, py - 102.0, 29.0));
            c.cut(&hole);
            write(c, name, &hand(21.0), x, 164.0);
        }
    });
    let colors = [(0xFFD6A2, 0xFF9A4D), (0xFFB3C8, 0xFF6E98), (0xBFD6FF, 0x6E9CFF)];
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = 115.0 + n as f32 * 120.0;
        let area = [x - 40.0, 36.0, 80.0, 106.0];
        s.layer(&format!("water{n}"), (), [x - 29.0, 44.0, 58.0, 87.0], &[Fill { from: Side::Bottom, by }], |c| {
            c.shape(Paint { top: colors[n].0, bottom: colors[n].1, alpha: 0.92 }, |px, py| drop(px - 29.0, py - 58.0, 28.0));
        });
        s.layer(&format!("drop{n}"), (), area, &[Shine { seconds: 9.0, phase: n as f32 * 0.09 }], |c| {
            c.shape(faded(0x0A0E1C, 0.22), |px, py| drop(px - 40.0, py - 66.0, 29.0));
            c.shape(faded(0xFFFFFF, 0.85), |px, py| { let d = drop(px - 40.0, py - 66.0, 29.0); d.max(-1.8 - d) });
            c.line((25.0, 62.0), (23.0, 74.0), 4.5, faded(0xFFFFFF, 0.8));
        });
        s.layer(&format!("used{n}"), &used[n], [x - 55.0, 170.0, 110.0, 28.0], &[], |c| {
            c.text(&used[n], &hand(18.0), 55.0, 19.0, solid(0xFFFFFF));
            c.halo(0x10131F, 5.0, 0.7);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(340.0, 236.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    s.layer("glass", (&charge, charging), [0.0, 0.0, 340.0, 236.0], &[], |c| {
        mist(c, 340.0, 236.0, 0.80);
        write(c, &charge, &hand(54.0), 170.0, 106.0);
        let mut hole = c.another();
        hole.plate(71.0, 127.0, 198.0, 22.0, 11.0, solid(0xFFFFFF));
        c.cut(&hole);
        c.plate(71.0, 127.0, 198.0, 22.0, 11.0, faded(0x0A0E1C, 0.35));
        write(c, i.power(), &hand(21.0), 170.0, 180.0);
    });
    s.layer("water", i.low(), [73.0, 129.0, 194.0, 18.0], &[Fill { from: Side::Left, by: Level::Battery }, Shine { seconds: 8.0, phase: 0.5 }], |c| {
        c.plate(0.0, 0.0, 194.0, 18.0, 9.0, Paint { top: if i.low() { 0xFFB0A0 } else { 0xFFE2BA }, bottom: if i.low() { 0xF0503F } else { WARM }, alpha: 0.95 });
        c.plate(8.0, 3.0, 178.0, 4.0, 2.0, faded(0xFFFFFF, 0.55));
    });
    s.layer("edge", (), [69.0, 125.0, 202.0, 26.0], &[], |c| c.frame(1.5, 1.5, 199.0, 23.0, 11.5, 1.6, faded(0xFFFFFF, 0.8)));
}

pub const SKIN: Skin = Skin {
    ink: 0x10141F, soft: 0x36405A, accent: 0x9A3F14, on_accent: 0xFFF1E0, edge: (0xE4EBF7, 0.35),
    title: font(w!("Segoe Print"), 20.0, 700), body: font(w!("Segoe Print"), 18.5, 700), number: font(w!("Segoe Print"), 56.0, 700),
    ground, mark: skin::round_mark, life, calm: (0.84, 0.30),
};

/// A breath on the glass, just large enough to write in.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.haze(0xCFD8E9, |px, py| {
        let (dx, dy) = ((px - x - w / 2.0).abs() - w / 2.0 + 34.0, (py - y - h / 2.0).abs() - h / 2.0 + 34.0);
        let inside = 34.0 - dx.max(0.0).hypot(dy.max(0.0));
        let uneven = (px * 0.031).sin() * (py * 0.043 + 1.0).cos() + 0.6 * (px * 0.067 + py * 0.039).sin();
        let t = ((inside + 19.0 + uneven * 4.0) / 30.0).clamp(0.0, 1.0);
        0.86 * t * t * (3.0 - 2.0 * t) * (1.0 + uneven * 0.03)
    });
}

fn life(s: &mut Stage, w: f32, h: f32) {
    for (n, (x, seconds)) in [(w - 13.0, 11.0), (13.0, 14.0)].into_iter().enumerate() {
        let run = Travel { by: (0.0, 54.0), seconds, phase: n as f32 * 0.45 };
        s.layer(&format!("bead{n}"), (), [x - 10.0, h - 50.0, 20.0, 26.0], &[run], |c| bead(c, 10.0, 14.0, 5.5));
    }
}
