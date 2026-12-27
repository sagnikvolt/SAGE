//! Silk: a sewn label, its letters stitched with shining thread.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.34), (0.424, 0.615), (0.633, 0.615)] };

const CLOTH: Paint = Paint { top: 0x232B5E, bottom: 0x191C44, alpha: 0.95 };
const GOLD: u32 = 0xFFD2A6;
const ROSE: u32 = 0xFF9DB6;
const CREAM: u32 = 0xFFF1E4;

/// A piece of cloth: a fine weave, and a row of stitches along its edge.
fn label(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.plate(x, y, w, h, 16.0, CLOTH);
    let mut weave = c.another();
    weave.haze(0xFFFFFF, |px, py| 0.05 * ((px * 2.1).sin() * (py * 2.1).sin()).max(0.0));
    weave.haze(0xFF9DB6, |px, py| 0.13 * (0.5 + 0.5 * (px * 0.011 + (py * 0.017).sin() * 1.4).sin()).powi(3));
    weave.mask(|px, py| if px > x + 2.0 && px < x + w - 2.0 && py > y + 2.0 && py < y + h - 2.0 { 1.0 } else { 0.0 });
    let mut round = c.another();
    round.plate(x, y, w, h, 16.0, solid(0xFFFFFF));
    let mut outside = c.another();
    outside.block(0.0, 0.0, 4000.0, 4000.0, solid(0xFFFFFF));
    outside.cut(&round);
    weave.cut(&outside);
    c.lay(&weave);
    stitches(c, x + 11.0, y + 11.0, w - 22.0, h - 22.0, GOLD);
    c.halo(0x080718, 18.0, 0.75);
}

fn stitches(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, rgb: u32) {
    for (n, len) in [((w / 13.0).round(), w), ((h / 13.0).round(), h)] {
        let step = len / n;
        for k in 0..n as usize {
            let a = k as f32 * step + 2.5;
            for far in [0.0, 1.0] {
                if len == w {
                    c.line((x + a, y + far * h + 0.8), (x + a + step - 5.0, y + far * h - 0.8), 2.4, faded(rgb, 0.9));
                } else {
                    c.line((x + far * w + 0.8, y + a), (x + far * w - 0.8, y + a + step - 5.0), 2.4, faded(rgb, 0.9));
                }
            }
        }
    }
}

/// Letters in satin stitch: slanted threads side by side.
fn sew(c: &mut Canvas, s: &str, f: &Font, x: f32, y: f32, top: u32, bottom: u32) {
    c.text(s, f, x + 1.5, y + 3.0, faded(0x05051A, 0.8));
    c.text(s, f, x, y, Paint { top, bottom, alpha: 1.0 });
    let mut thread = c.another();
    thread.text(s, f, x, y, solid(mix(bottom, 0x40204A, 0.75)));
    thread.mask(|px, py| 0.42 * (0.5 + 0.5 * ((px + py * 0.55) * 1.9).sin()).powi(2));
    c.lay(&thread);
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(600.0, 290.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("label", (), [-24.0, -20.0, 648.0, 338.0], &[], |c| label(c, 24.0, 20.0, 600.0, 290.0));
    s.layer("time", &time, [20.0, 14.0, 560.0, 190.0], &[], |c| {
        sew(c, &time, &font(w!("Georgia"), 158.0, 700), 280.0, 154.0, 0xFFF4EA, GOLD);
    });
    s.layer("date", &date, [20.0, 200.0, 560.0, 70.0], &[], |c| {
        let f = Font { italic: true, ..font(w!("Georgia"), 33.0, 400) };
        sew(c, &date, &fit(&date, f, 510.0), 280.0, 42.0, ROSE, ROSE);
    });
    s.layer("sheen", (), [0.0, 0.0, 600.0, 290.0], &[Shine { seconds: 9.0, phase: 0.2 }], |c| {
        c.plate(0.0, 0.0, 600.0, 290.0, 16.0, faded(0xFFE8DC, 0.10));
    });
}

/// How a thread lies between two points.
fn wave(x: f32) -> f32 {
    3.2 * (x * 0.115).sin()
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(450.0, 206.0);
    let used = i.used();
    s.layer("label", (), [-24.0, -20.0, 498.0, 254.0], &[], |c| {
        label(c, 24.0, 20.0, 450.0, 206.0);
        for (n, name) in ["Graphics", "Processor", "Memory"].into_iter().enumerate() {
            let y = 67.0 + n as f32 * 52.0;
            c.text_at(name, &font(w!("Georgia"), 23.0, 400), 54.0, y + 8.0, solid(CREAM), 0.0);
            c.shape(faded(0xFFFFFF, 0.20), |px, py| (py - y - wave(px - 172.0)).abs().max((px - 262.0).abs() - 86.0) - 1.0);
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let (y, rgb) = (30.0 + n as f32 * 52.0, [GOLD, ROSE, 0xA9BEFF][n]);
        s.layer(&format!("thread{n}"), (), [148.0, y, 180.0, 34.0], &[Fill { from: Side::Left, by }, Shine { seconds: 7.0, phase: n as f32 * 0.2 }], |c| {
            c.shape(solid(rgb), |px, py| (py - 17.0 - wave(px)).abs().max((px - 90.0).abs() - 87.0) - 2.6);
            let mut twist = c.another();
            twist.shape(solid(mix(rgb, 0x301840, 0.6)), |px, py| (py - 17.0 - wave(px)).abs().max((px - 90.0).abs() - 87.0) - 2.6);
            twist.mask(|px, py| 0.7 * (0.5 + 0.5 * ((px - py) * 1.3).sin()).powi(3));
            c.lay(&twist);
        });
        // The needle that pulls it
        s.layer(&format!("needle{n}"), (), [140.0, y, 60.0, 34.0], &[Slide { to: (180.0, 0.0), by }], |c| {
            c.shape(Paint { top: 0xFFFFFF, bottom: 0x9AA3C4, alpha: 1.0 }, |px, py| {
                let t = ((px - 6.0) / 36.0).clamp(0.0, 1.0);
                (px - 6.0 - t * 36.0).hypot(py - 17.0) - 2.6 * (1.0 - t * 0.8)
            });
            c.plate(8.0, 16.3, 7.0, 1.5, 0.7, solid(0x1B1E48));
            c.halo(0x080718, 3.0, 0.8);
        });
        s.layer(&format!("used{n}"), &used[n], [350.0, y, 80.0, 34.0], &[], |c| {
            c.text_at(&used[n], &font(w!("Georgia"), 20.0, 700), 72.0, 24.0, solid(rgb), 1.0);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(220.0, 206.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    s.layer("label", (), [-24.0, -20.0, 268.0, 254.0], &[], |c| label(c, 24.0, 20.0, 220.0, 206.0));
    s.layer("words", (&charge, charging), [0.0, 0.0, 220.0, 206.0], &[], |c| {
        sew(c, &charge, &font(w!("Georgia"), 54.0, 700), 110.0, 88.0, 0xFFF4EA, GOLD);
        c.text(i.power(), &font(w!("Georgia"), 23.0, 400), 110.0, 168.0, solid(CREAM));
        row(c, faded(0xFFFFFF, 0.20));
    });
    s.layer("row", i.low(), [0.0, 0.0, 220.0, 206.0], &[Fill { from: Side::Left, by: Level::Battery }], |c| row(c, solid(if i.low() { 0xFF7F78 } else { GOLD })));
}

/// Ten crosses, as in cross-stitch. They lie so that a full level reaches the last one.
fn row(c: &mut Canvas, paint: Paint) {
    for n in 0..10 {
        let x = 29.0 + n as f32 * 18.0;
        c.line((x - 5.0, 112.0), (x + 5.0, 124.0), 3.4, paint);
        c.line((x + 5.0, 112.0), (x - 5.0, 124.0), 3.4, paint);
    }
}

pub const SKIN: Skin = Skin {
    ink: CREAM, soft: 0xD9B9BE, accent: GOLD, on_accent: 0x2A1B3E, edge: (0x080718, 0.0),
    title: font(w!("Georgia"), 20.0, 700), body: font(w!("Georgia"), 20.0, 400), number: font(w!("Georgia"), 60.0, 700),
    ground: |c, [x, y, w, h], _| label(c, x, y, w, h), mark, life: skin::no_life, calm: (0.82, 0.34),
};

/// A button to sew on, or one that is.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if r < 7.0 || !full {
        return skin::round_mark(c, at, r, full, k);
    }
    c.disc(at, r, Paint { top: 0xFFE4C4, bottom: 0xE9A97C, alpha: 1.0 });
    c.arc_only(at, r * 0.74, 1.0, faded(0x5A2C3A, 0.5));
    for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        c.disc((at.0 + dx * r * 0.24, at.1 + dy * r * 0.24), r * 0.13, solid(0x4A2438));
    }
    c.line((at.0 - r * 0.24, at.1 - r * 0.24), (at.0 + r * 0.24, at.1 + r * 0.24), 1.6, solid(ROSE));
    c.line((at.0 + r * 0.24, at.1 - r * 0.24), (at.0 - r * 0.24, at.1 + r * 0.24), 1.6, solid(ROSE));
}
