//! Snowfall: a pane of frosted glass on which snow settles during the hour.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.185), (0.20, 0.20), (0.79, 0.20)] };

const SNOW: u32 = 0xFFFFFF;
const NIGHT: u32 = 0x232A5C;
const WARM: u32 = 0xFFD79A;

/// The upper edge of lying snow, down from its highest point.
fn drift(x: f32, seed: f32) -> f32 {
    5.0 + 3.6 * (x * 0.034 + seed).sin() + 2.2 * (x * 0.083 + seed * 1.7).sin()
}

/// Snow on an edge that begins at `x` and lies at `y`.
fn cap(c: &mut Canvas, x: f32, y: f32, w: f32, thick: f32, seed: f32) {
    c.shape(Paint { top: SNOW, bottom: 0xC9D6FF, alpha: 1.0 }, |px, py| {
        let t = ((px - x) / w).clamp(0.0, 1.0);
        let end = (t.min(1.0 - t) * w / 16.0).min(1.0).sqrt();
        let top = y - (thick + drift(px, seed)) * end;
        let bottom = y + 3.0 + (2.5 + 3.0 * (px * 0.09 + seed).sin().max(0.0)) * end;
        ((top - py).max(py - bottom)).max((px - x - w / 2.0).abs() - w / 2.0)
    });
}

/// Cold glass: deep blue with frost growing from its edges.
fn glass(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.plate(x, y, w, h, 18.0, Paint { top: 0x37407E, bottom: 0x2B3068, alpha: 0.84 });
    let mut frost = c.another();
    frost.plate(x, y, w, h, 18.0, solid(0xE6EEFF));
    frost.mask(|px, py| {
        let d = (px - x).min(x + w - px).min((py - y).min(y + h - py)).max(0.0);
        let ray = ((px * 0.071 + (py * 0.043).sin() * 1.7).sin() + (py * 0.083 + (px * 0.037).sin() * 2.1).sin()) * 0.25;
        let grain = 0.5 + ray + 0.10 * ((px * 1.31 + py * 0.57).sin() * (py * 1.13 - px * 0.41).sin());
        0.62 * (1.0 - d / (16.0 + 22.0 * grain)).max(0.0).powf(1.4)
    });
    c.lay(&frost);
    c.frame(x, y, w, h, 18.0, 1.6, faded(SNOW, 0.75));
    c.halo(0x141840, 18.0, 0.55);
}

fn flake(c: &mut Canvas, r: f32) {
    let m = r + 3.0;
    for n in 0..3 {
        let a = n as f32 * std::f32::consts::PI / 3.0;
        c.line((m - r * a.sin(), m - r * a.cos()), (m + r * a.sin(), m + r * a.cos()), 1.7, solid(SNOW));
        for side in [-1.0, 1.0] {
            for b in [-0.6, 0.6f32] {
                let (px, py) = (m + side * r * 0.55 * a.sin(), m + side * r * 0.55 * a.cos());
                c.line((px, py), (px + side * r * 0.36 * (a + b).sin(), py + side * r * 0.36 * (a + b).cos()), 1.4, solid(SNOW));
            }
        }
    }
    c.halo(NIGHT, 4.0, 0.6);
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(600.0, 280.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("glass", (), [-24.0, 0.0, 648.0, 306.0], &[], |c| glass(c, 24.0, 28.0, 600.0, 252.0));
    s.layer("time", &time, [20.0, 34.0, 560.0, 180.0], &[], |c| {
        c.text(&time, &font(w!("Segoe UI Semilight"), 156.0, 350), 280.0, 146.0, solid(SNOW));
        c.halo(NIGHT, 14.0, 0.8);
    });
    s.layer("date", &date, [20.0, 206.0, 560.0, 60.0], &[], |c| {
        c.text(&date, &fit(&date, font(w!("Segoe UI"), 30.0, 400), 500.0), 280.0, 34.0, solid(WARM));
        c.halo(NIGHT, 8.0, 0.8);
    });
    for (n, (x, r, seconds)) in [(92.0, 10.0, 12.0), (505.0, 13.0, 15.0), (446.0, 8.0, 10.0)].into_iter().enumerate() {
        let run = [Travel { by: (-14.0, 190.0), seconds, phase: n as f32 * 0.37 }];
        s.layer(&format!("flake{n}"), (), [x, 46.0, 2.0 * r + 6.0, 2.0 * r + 6.0], &run, |c| flake(c, r));
    }
    s.layer("cap", (), [-6.0, 0.0, 612.0, 50.0], &[], |c| cap(c, 8.0, 29.0, 596.0, 3.0, 0.6));
    // More of it with every minute, until the hour is over
    s.layer("more", (), [-6.0, -8.0, 612.0, 58.0], &[Fade { low: 0.0, high: 1.0, by: Level::Minute }], |c| cap(c, 14.0, 37.0, 584.0, 14.0, 2.1));
}

/// An icicle that hangs from y 0: `len` long, with a few swellings.
fn icicle(x: f32, y: f32, len: f32, wide: f32) -> f32 {
    let t = (y / len).clamp(0.0, 1.0);
    let half = wide * (1.0 - t).powf(0.8) * (1.0 + 0.10 * (y * 0.22).sin());
    ((x.abs() - half) * 0.95).max(y - len).max(-y)
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(410.0, 250.0);
    let used = i.used();
    s.layer("shade", (), [-10.0, 156.0, 430.0, 100.0], &[], |c| {
        c.haze(NIGHT, |x, y| 0.80 * (x.min(430.0 - x) / 36.0).clamp(0.0, 1.0) * (y.min(100.0 - y) / 24.0).clamp(0.0, 1.0));
    });
    s.layer("beam", (), [0.0, 0.0, 410.0, 60.0], &[], |c| {
        c.plate(12.0, 26.0, 386.0, 15.0, 5.0, Paint { top: 0x5A4152, bottom: 0x33263F, alpha: 1.0 });
        cap(c, 8.0, 27.0, 394.0, 6.0, 1.3);
        c.halo(0x141840, 9.0, 0.5);
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = 10.0 + n as f32 * 130.0;
        s.layer(&format!("ice{n}"), (), [x, 40.0, 130.0, 136.0], &[], |c| {
            c.shape(faded(0x2B3468, 0.75), |px, py| icicle(px - 65.0, py, 124.0, 17.0));
            c.shape(faded(0xE6EEFF, 0.75), |px, py| { let d = icicle(px - 65.0, py, 124.0, 17.0); d.max(-1.5 - d) });
            c.halo(0x141840, 7.0, 0.5);
        });
        s.layer(&format!("lit{n}"), (), [x, 40.0, 130.0, 124.0], &[Fill { from: Side::Top, by }, Shine { seconds: 8.0, phase: n as f32 * 0.2 }], |c| {
            c.shape(Paint { top: 0xF4F8FF, bottom: 0x7FB6FF, alpha: 0.96 }, |px, py| icicle(px - 65.0, py, 124.0, 17.0));
            c.line((60.0, 6.0), (62.5, 70.0), 2.6, faded(SNOW, 0.95));
        });
        s.layer(&format!("name{n}"), &used[n], [x - 10.0, 168.0, 150.0, 82.0], &[], |c| {
            c.text(["Graphics", "Processor", "Memory"][n], &font(w!("Segoe UI Semibold"), 21.0, 600), 75.0, 32.0, solid(SNOW));
            c.text(&used[n], &font(w!("Segoe UI Semibold"), 21.0, 600), 75.0, 58.0, solid(WARM));
            c.halo(NIGHT, 8.0, 1.0);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(220.0, 250.0);
    let charge = i.charge();
    let (x0, y0, r) = (110.0, 88.0, 74.0);
    // A snow globe: the more snow in it, the fuller the battery
    s.layer("ball", (), [0.0, 0.0, 220.0, 176.0], &[], |c| {
        c.disc((x0, y0), r, Paint { top: 0x3C4790, bottom: 0x2A2F66, alpha: 0.92 });
        for (x, h) in [(84.0, 52.0), (136.0, 66.0), (113.0, 40.0)] {
            for k in 0..3 {
                let y = 148.0 - h + k as f32 * h * 0.27;
                let w = 9.0 + k as f32 * 6.0;
                c.poly(&[(x, y), (x + w, y + h * 0.42), (x - w, y + h * 0.42)], solid(0x1B2150));
            }
        }
        c.halo(0x141840, 14.0, 0.6);
    });
    s.layer("snow", (), [x0 - r, y0 - r, 2.0 * r, 2.0 * r], &[Fill { from: Side::Bottom, by: Level::Battery }], |c| {
        c.disc((r, r), r - 3.0, Paint { top: SNOW, bottom: 0xBFD0FF, alpha: 0.88 });
    });
    for n in 0..3 {
        let x = [70.0, 112.0, 150.0][n];
        s.layer(&format!("fall{n}"), (), [x, 34.0, 8.0, 8.0], &[Travel { by: (6.0, 74.0), seconds: 7.0 + n as f32, phase: n as f32 * 0.4 }], |c| {
            c.disc((4.0, 4.0), 2.6, solid(SNOW));
        });
    }
    s.layer("rim", (), [0.0, 0.0, 220.0, 250.0], &[], |c| {
        c.arc((x0, y0), r, 2.4, 1.0, faded(SNOW, 0.85), solid(0));
        c.shape(faded(SNOW, 0.6), |x, y| ((x - x0).hypot(y - y0) - 62.0).abs().max(x - 70.0).max(y - 72.0) - 2.4);
        c.poly(&[(62.0, 148.0), (158.0, 148.0), (170.0, 178.0), (50.0, 178.0)], Paint { top: 0x8A5A5C, bottom: 0x4E3348, alpha: 1.0 });
        cap(c, 52.0, 177.0, 116.0, -2.0, 0.4);
        c.halo(0x141840, 8.0, 0.5);
    });
    s.layer("charge", &charge, [30.0, 60.0, 160.0, 64.0], &[], |c| {
        c.text(&charge, &font(w!("Segoe UI Semibold"), 42.0, 600), 80.0, 44.0, solid(if i.battery.percent >= 45 { NIGHT } else if i.low() { 0xFFA08C } else { SNOW }));
        c.halo(if i.battery.percent >= 45 { SNOW } else { NIGHT }, 7.0, 0.9);
    });
    s.layer("name", i.power(), [20.0, 184.0, 180.0, 50.0], &[], |c| {
        c.text(i.power(), &font(w!("Segoe UI Semibold"), 21.0, 600), 90.0, 30.0, solid(SNOW));
        c.halo(NIGHT, 8.0, 1.0);
    });
}

pub const SKIN: Skin = Skin {
    ink: SNOW, soft: 0xC6D2F7, accent: WARM, on_accent: 0x33284A, edge: (NIGHT, 0.55),
    title: font(w!("Segoe UI Semibold"), 20.0, 600), body: font(w!("Segoe UI"), 20.0, 400), number: font(w!("Segoe UI Semilight"), 60.0, 350),
    ground: frozen, mark: skin::round_mark, life, calm: (0.16, 0.50),
};

/// Frosted glass that it has snowed on.
fn frozen(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    glass(c, x, y, w, h);
    let mut snow = c.another();
    cap(&mut snow, x + 2.0, y + 4.0, w - 4.0, 7.0, w * 0.01);
    c.lay(&snow);
}

fn life(s: &mut Stage, w: f32, h: f32) {
    for (n, (x, r, seconds)) in [(w - 9.0, 7.0, 13.0), (-9.0, 5.5, 17.0)].into_iter().enumerate() {
        let run = [Travel { by: (-5.0 + n as f32 * 10.0, h - 30.0), seconds, phase: n as f32 * 0.43 }];
        s.layer(&format!("flake{n}"), (), [x, 10.0, 2.0 * r + 6.0, 2.0 * r + 6.0], &run, |c| flake(c, r));
    }
}
