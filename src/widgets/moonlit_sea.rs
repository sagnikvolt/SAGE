//! Moonlit Sea: the time stands on the horizon, and the water carries its reflection.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.845, 0.585), (0.255, 0.80), (0.465, 0.80)] };

const SILVER: u32 = 0xF0F4FF;
const PALE: u32 = 0xB4CBF5;
const DEEP: u32 = 0x040814;

fn serif(size: f32) -> Font {
    font(w!("Palatino Linotype"), size, 400)
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(480.0, 340.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    let numbers = |c: &mut Canvas, y: f32| c.text(&time, &fit(&time, serif(158.0), 430.0), 240.0, y, Paint { top: 0xFFFFFF, bottom: 0xA9C2F0, alpha: 1.0 });
    s.layer("water", (), [0.0, 168.0, 480.0, 130.0], &[], |c| {
        c.haze(DEEP, |x, y| 0.55 * (x.min(480.0 - x) / 90.0).min(1.0) * (1.0 - y / 130.0));
    });
    s.layer("reflection", &time, [0.0, 170.0, 480.0, 122.0], &[Wave { size: 7.0, length: 27.0, seconds: 4.5 }, Breathe { low: 0.72, seconds: 7.0, phase: 0.2 }], |c| {
        numbers(c, 116.0);
        c.mirror();
        // Broken by the waves, and lost in the deep
        c.mask(|_, y| (0.68 - y / 180.0) * (0.72 + 0.28 * (y * 0.62 + (y * 0.05).sin() * 3.0).sin()));
    });
    s.layer("time", &time, [0.0, 0.0, 480.0, 200.0], &[], |c| {
        numbers(c, 166.0);
        c.halo(DEEP, 16.0, 0.7);
    });
    s.layer("tide", (), [20.0, 162.0, 440.0, 24.0], &[Bob { by: (9.0, 0.0), seconds: 8.0, phase: 0.0 }, Shine { seconds: 9.0, phase: 0.4 }], |c| {
        c.shape(solid(PALE), |x, y| (y - 11.0 - 1.6 * (x * 0.07).sin()).abs() - 1.3);
        c.mask(|x, _| (x.min(440.0 - x) / 130.0).min(1.0));
        c.halo(PALE, 6.0, 0.6);
    });
    s.layer("date", &date, [0.0, 280.0, 480.0, 60.0], &[], |c| {
        c.text(&date, &fit(&date, Font { italic: true, ..serif(32.0) }, 440.0), 240.0, 34.0, solid(SILVER));
        c.halo(DEEP, 10.0, 1.0);
    });
}

fn swell(x: f32) -> f32 {
    // Waves that lean a little, like real ones
    let t = x * std::f32::consts::TAU / 38.0;
    4.6 * (t + 0.45 * t.sin()).sin()
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(430.0, 160.0);
    let used = i.used();
    s.layer("deep", (), [0.0, 0.0, 430.0, 160.0], &[], |c| {
        c.haze(DEEP, |x, y| 0.6 * (x.min(430.0 - x) / 40.0).clamp(0.0, 1.0) * (y.min(160.0 - y) / 30.0).clamp(0.0, 1.0));
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let y = 10.0 + n as f32 * 48.0;
        let line = |c: &mut Canvas, paint: Paint, width: f32| c.shape(paint, |px, py| (py - 22.0 - swell(px)).abs().max((px - 95.0).abs() - 92.0) * 0.9 - width);
        s.layer(&format!("name{n}"), &used[n], [0.0, y, 430.0, 44.0], &[], |c| {
            c.text_at(["Graphics", "Processor", "Memory"][n], &serif(23.0), 22.0, 30.0, solid(SILVER), 0.0);
            c.text_at(&used[n], &font(w!("Palatino Linotype"), 20.0, 700), 412.0, 30.0, solid(PALE), 1.0);
            c.halo(DEEP, 6.0, 0.8);
        });
        s.layer(&format!("sea{n}"), (), [130.0, y, 190.0, 44.0], &[], |c| line(c, faded(PALE, 0.26), 1.2));
        s.layer(&format!("wave{n}"), (), [130.0, y, 190.0, 44.0], &[Fill { from: Side::Left, by }, Shine { seconds: 7.0, phase: n as f32 * 0.17 }], |c| {
            line(c, solid(0xDDE8FF), 2.4);
            c.halo(0x7FA3E6, 6.0, 0.9);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(200.0, 180.0);
    let (percent, charging) = (i.battery.percent, i.battery.charging);
    let low = percent < 20 && !charging;
    // As much of the moon is lit as there is left
    s.layer("moon", (percent, low), [35.0, 0.0, 130.0, 124.0], &[], |c| {
        let (x0, y0, r) = (65.0, 62.0, 42.0);
        c.disc((x0, y0), r, faded(0x1B2A4C, 0.95));
        let lit = 1.0 - 2.0 * percent as f32 / 100.0; // where the shadow ends, from right to left
        let mut light = c.another();
        light.shape(Paint { top: 0xFFFFFF, bottom: if low { 0xFFB48E } else { 0xC9D8F8 }, alpha: 1.0 }, |x, y| {
            let half = (r * r - (y - y0).powi(2)).max(0.0).sqrt();
            ((x - x0).hypot(y - y0) - r).max((lit * half) - (x - x0))
        });
        let craters = [(48.0, 46.0, 9.0), (80.0, 52.0, 6.0), (62.0, 78.0, 11.0), (88.0, 76.0, 5.0)];
        light.mask(|x, y| craters.iter().fold(1.0, |k, &(cx, cy, cr)| k - 0.20 * (1.0 - ((x - cx).hypot(y - cy) - cr + 1.0).clamp(0.0, 1.0))));
        c.lay(&light);
        light.halo(0x9DB9F0, 14.0, 0.75);
        c.halo(0x9DB9F0, 12.0, 0.32);
    });
    let charge = i.charge();
    s.layer("words", (&charge, charging), [0.0, 110.0, 200.0, 70.0], &[], |c| {
        c.text(&charge, &font(w!("Palatino Linotype"), 27.0, 700), 100.0, 27.0, solid(0xFFFFFF));
        c.text(i.power(), &serif(21.0), 100.0, 54.0, solid(PALE));
        c.halo(DEEP, 9.0, 1.0);
    });
}

pub const SKIN: Skin = Skin {
    ink: SILVER, soft: PALE, accent: 0xDCE8FF, on_accent: 0x0C1730, edge: (DEEP, 0.5),
    title: font(w!("Palatino Linotype"), 20.0, 700), body: font(w!("Palatino Linotype"), 20.0, 400), number: font(w!("Palatino Linotype"), 60.0, 400),
    ground, mark, life, calm: (0.20, 0.32),
};

/// Night air above, and the sea along the lower edge.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 16.0, Paint { top: 0x15233F, bottom: 0x0A1428, alpha: 0.80 });
    c.frame(x, y, w, h, 16.0, 1.2, Paint { top: SILVER, bottom: 0x5F7DB0, alpha: 0.45 });
    c.halo(DEEP, 18.0, 0.65);
}

/// The moon, full or only its rim.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        c.disc(at, r, Paint { top: 0xFFFFFF, bottom: 0xB9CBEC, alpha: 1.0 });
        if r > 7.0 { skin::tick(c, at, r, k.on_accent) } else { c.disc((at.0 - r * 0.2, at.1 + r * 0.2), r * 0.24, faded(0x7F95BE, 0.5)) }
    } else {
        c.shape(faded(PALE, 0.8), |x, y| ((x - at.0).hypot(y - at.1) - r).max(r * 0.96 - (x - at.0 - r * 0.38).hypot(y - at.1 + r * 0.24)));
        c.arc_only(at, r - 0.8, 1.0, faded(PALE, 0.4));
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    for n in 0..2 {
        let motions = [Bob { by: (7.0 - n as f32 * 14.0, 0.0), seconds: 9.0 + n as f32 * 4.0, phase: n as f32 * 0.3 }, Breathe { low: 0.45, seconds: 6.0 + n as f32, phase: n as f32 * 0.5 }];
        s.layer(&format!("swell{n}"), (), [22.0, h - 10.0 + n as f32 * 4.0, w - 44.0, 12.0], &motions, |c| {
            let wide = w - 44.0;
            c.haze(SILVER, |x, y| {
                let line = 5.0 + 1.8 * (x * 0.075 + n as f32 * 2.0).sin();
                0.75 * (1.3 - (y - line).abs()).clamp(0.0, 1.0) * (x.min(wide - x) / 60.0).clamp(0.0, 1.0)
            });
        });
    }
}
