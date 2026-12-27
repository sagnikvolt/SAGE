//! Aurora: thin light over a line of hills, and curtains that rise as the PC works.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.165), (0.41, 0.815), (0.655, 0.815)] };

const MINT: u32 = 0x7DF5C0;
const ICE: u32 = 0xEFFFF8;
const VIOLET: u32 = 0xA78BFF;
const NIGHT: u32 = 0x031410;

/// The outline of the hills under the time.
fn hills(x: f32) -> f32 {
    7.0 * (x * 0.0125).sin() + 4.0 * (x * 0.031 + 1.2).sin()
}

/// Light that hangs in folds: brightest at its lower edge, violet towards the top.
fn curtain(c: &mut Canvas, w: f32, h: f32, seed: f32, strength: f32) {
    let fold = move |x: f32| 0.55 + 0.30 * (x * 0.16 + seed).sin() + 0.15 * (x * 0.37 + seed * 2.0).sin();
    let side = move |x: f32| { let t = (x.min(w - x) / (w * 0.22)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) };
    let low = move |x: f32, y: f32| ((h - 4.0 + 2.5 * (x * 0.11 + seed).sin() - y) / 5.0).clamp(0.0, 1.0);
    c.haze(VIOLET, move |x, y| strength * 0.55 * fold(x) * side(x) * low(x, y) * (y / h).powf(0.7));
    c.haze(MINT, move |x, y| strength * fold(x) * side(x) * low(x, y) * (y / h).powf(1.7));
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(640.0, 262.0);
    for (n, (x, w, seconds)) in [(40.0, 250.0, 11.0), (210.0, 230.0, 14.0), (380.0, 220.0, 9.0)].into_iter().enumerate() {
        let phase = n as f32 * 0.31;
        let motions = [Bob { by: (16.0, 0.0), seconds, phase }, Breathe { low: 0.45, seconds: seconds * 0.7, phase }];
        s.layer(&format!("curtain{n}"), (), [x, 20.0, w, 172.0], &motions, |c| curtain(c, w, 172.0, n as f32 * 1.9, 0.36));
    }
    let time = i.time();
    s.layer("time", &time, [0.0, 0.0, 640.0, 190.0], &[], |c| {
        let f = Font { tracking: 6.0, ..font(w!("Segoe UI Light"), 172.0, 300) };
        c.text(&time, &f, 320.0, 158.0, Paint { top: 0xFFFFFF, bottom: 0xA9FBD8, alpha: 1.0 });
        c.halo(0x0B4A3A, 22.0, 1.0);
    });
    s.layer("hills", (), [40.0, 176.0, 560.0, 50.0], &[Shine { seconds: 10.0, phase: 0.1 }], |c| {
        c.shape(solid(MINT), |x, y| (y - 22.0 - hills(x)).abs() - 1.4);
        c.mask(|x, _| (x.min(560.0 - x) / 170.0).min(1.0));
        c.halo(MINT, 9.0, 0.9);
    });
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("date", &date, [60.0, 212.0, 520.0, 50.0], &[], |c| {
        let f = Font { tracking: 2.0, ..font(w!("Segoe UI Semilight"), 29.0, 350) };
        c.text(&date, &fit(&date, f, 500.0), 260.0, 33.0, solid(ICE));
        c.halo(NIGHT, 9.0, 1.0);
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(440.0, 196.0);
    let used = i.used();
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = n as f32 * 150.0;
        s.layer(&format!("dim{n}"), (), [x + 10.0, 0.0, 120.0, 126.0], &[], |c| curtain(c, 120.0, 126.0, n as f32 * 2.1, 0.16));
        let phase = n as f32 * 0.27;
        s.layer(&format!("lit{n}"), (), [x + 10.0, 0.0, 120.0, 126.0], &[Fill { from: Side::Bottom, by }, Soft(34.0), Breathe { low: 0.8, seconds: 5.0, phase }], |c| {
            curtain(c, 120.0, 126.0, n as f32 * 2.1, 1.0);
        });
        s.layer(&format!("name{n}"), &used[n], [x - 10.0, 116.0, 160.0, 80.0], &[], |c| {
            c.shape(solid(MINT), |x, y| (y - 9.0 - hills(x + n as f32 * 90.0) * 0.4).abs().max((x - 80.0).abs() - 62.0) - 1.2);
            c.text(["Graphics", "Processor", "Memory"][n], &font(w!("Segoe UI Semibold"), 21.0, 600), 80.0, 39.0, solid(ICE));
            c.text(&used[n], &font(w!("Segoe UI"), 19.0, 400), 80.0, 65.0, solid(MINT));
            c.halo(NIGHT, 7.0, 0.9);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(200.0, 196.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    // The glow behind a hill before the light comes
    let glow = |c: &mut Canvas, rgb: u32, strength: f32| c.haze(rgb, |x, y| {
        let d = (x - 100.0).hypot((y - 122.0) * 1.15);
        let above = ((120.0 - 14.0 * (1.0 - ((x - 100.0) / 100.0).powi(2)) - y) / 3.0).clamp(0.0, 1.0);
        strength * above * (1.0 - d / 98.0).max(0.0).powf(0.8)
    });
    s.layer("dim", (), [0.0, 0.0, 200.0, 126.0], &[], |c| glow(c, VIOLET, 0.35));
    s.layer("lit", i.low(), [0.0, 0.0, 200.0, 126.0], &[Fill { from: Side::Bottom, by: Level::Battery }, Soft(20.0), Breathe { low: 0.82, seconds: 6.0, phase: 0.0 }], |c| {
        glow(c, if i.low() { 0xFFB26B } else { MINT }, 0.95);
    });
    s.layer("words", (&charge, charging), [0.0, 30.0, 200.0, 166.0], &[], |c| {
        c.shape(solid(MINT), |x, y| (y - 92.0 + 14.0 * (1.0 - ((x - 100.0) / 100.0).powi(2))).abs().max((x - 100.0).abs() - 92.0) - 1.3);
        c.text(&charge, &font(w!("Segoe UI Semilight"), 42.0, 350), 100.0, 66.0, solid(0xFFFFFF));
        c.text(i.power(), &font(w!("Segoe UI Semibold"), 21.0, 600), 100.0, 125.0, solid(ICE));
        c.halo(NIGHT, 8.0, 0.85);
    });
}

pub const SKIN: Skin = Skin {
    ink: ICE, soft: 0xA9D9C8, accent: MINT, on_accent: 0x04261B, edge: (NIGHT, 0.6),
    title: font(w!("Segoe UI Semibold"), 20.0, 600), body: font(w!("Segoe UI"), 20.0, 400), number: font(w!("Segoe UI Light"), 60.0, 300),
    ground, mark: skin::round_mark, life, calm: (0.80, 0.50),
};

/// The night over the hills, with their edge catching the light.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 24.0, Paint { top: 0x06281F, bottom: NIGHT, alpha: 0.74 });
    c.frame(x, y, w, h, 24.0, 1.3, Paint { top: MINT, bottom: 0x1B6A50, alpha: 0.42 });
    c.halo(NIGHT, 18.0, 0.6);
}

fn life(s: &mut Stage, w: f32, _: f32) {
    // Light hangs from above the upper edge, as in the sky
    for (n, (part, seconds)) in [(0.05, 13.0), (0.42, 17.0)].into_iter().enumerate() {
        let phase = n as f32 * 0.4;
        let motions = [Bob { by: (12.0, 0.0), seconds, phase }, Breathe { low: 0.35, seconds: seconds * 0.6, phase }];
        let wide = w * 0.52;
        s.layer(&format!("light{n}"), (), [w * part, -40.0, wide, 46.0], &motions, |c| curtain(c, wide, 46.0, n as f32 * 2.3, 0.55));
    }
}
