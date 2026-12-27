//! Sunset: the sun goes down behind the date once an hour.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.185), (0.40, 0.815), (0.66, 0.815)] };

const CREAM: u32 = 0xFFF3DF;
const SUN: u32 = 0xFFE3A0;
const PLUM: u32 = 0x3A1740;
const CORAL: u32 = 0xFF9A7A;

fn serif(size: f32) -> Font {
    font(w!("Georgia"), size, 400)
}

/// A bank of cloud: flat below and rounded above.
fn cloud(x: f32, y: f32, w: f32, h: f32) -> f32 {
    let ball = |cx: f32, cy: f32, r: f32| ((x - cx * w).hypot(y - cy * h) - r * h).min(1e3);
    let bar = {
        let r = h * 0.29;
        let dx = ((x - w / 2.0).abs() - w / 2.0 + r + 1.0).max(0.0);
        dx.hypot(y - h + r + 1.0) - r
    };
    bar.min(ball(0.28, 0.52, 0.34)).min(ball(0.47, 0.40, 0.39)).min(ball(0.68, 0.55, 0.32)).max(y - h + 1.0)
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(620.0, 316.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("time", &time, [0.0, 0.0, 620.0, 180.0], &[], |c| {
        c.text(&time, &serif(160.0), 310.0, 138.0, Paint { top: 0xFFFFFF, bottom: 0xFFDDB0, alpha: 1.0 });
        c.halo(PLUM, 20.0, 0.75);
    });
    // One hour from above the hill to behind it
    s.layer("sun", (), [250.0, 134.0, 120.0, 120.0], &[Slide { to: (0.0, 66.0), by: Level::Minute }], |c| {
        c.haze(0xFFB070, |x, y| 0.75 * (1.0 - (x - 60.0).hypot(y - 60.0) / 60.0).max(0.0).powi(2));
        c.disc((60.0, 60.0), 27.0, Paint { top: 0xFFF6CF, bottom: 0xFFC772, alpha: 1.0 });
    });
    s.layer("hill", &date, [0.0, 200.0, 620.0, 140.0], &[], |c| {
        let rise = |x: f32| 32.0 - 14.0 * (1.0 - ((x - 310.0) / 310.0).powi(2)) + 2.5 * (x * 0.03).sin();
        c.shape(Paint { top: 0x7A2F58, bottom: 0x5C2149, alpha: 1.0 }, |x, y| rise(x) - y);
        c.shape(faded(0xFFC48A, 0.9), |x, y| (y - rise(x)).abs() - 1.1);
        // Lost in the dusk to both sides and below, but solid where the sun is behind it
        c.mask(|x, y| {
            let t = (((x - 310.0) / 300.0).powi(2) + ((y - 24.0).max(0.0) / 112.0).powi(2)).sqrt();
            let k = ((1.0 - t) / 0.55).clamp(0.0, 1.0);
            k * k * (3.0 - 2.0 * k)
        });
        let f = fit(&date, Font { italic: true, ..serif(33.0) }, 460.0);
        c.text(&date, &f, 310.0, 76.0, solid(CREAM));
        c.halo(PLUM, 8.0, 0.4);
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(590.0, 150.0);
    let used = i.used();
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = n as f32 * 200.0;
        let drift = Bob { by: (5.0, 0.0), seconds: 11.0 + n as f32 * 2.0, phase: n as f32 * 0.3 };
        s.layer(&format!("dim{n}"), (), [x, 0.0, 190.0, 92.0], &[drift], |c| {
            c.shape(Paint { top: 0x8C3C63, bottom: 0x5E2550, alpha: 0.92 }, |px, py| cloud(px - 10.0, py - 8.0, 170.0, 76.0));
            c.halo(0x250E30, 9.0, 0.5);
        });
        s.layer(&format!("lit{n}"), (), [x, 0.0, 190.0, 92.0], &[drift, Fill { from: Side::Left, by }, Soft(26.0)], |c| {
            c.shape(Paint { top: 0xFFE9B8, bottom: CORAL, alpha: 1.0 }, |px, py| cloud(px - 10.0, py - 8.0, 170.0, 76.0));
        });
        s.layer(&format!("name{n}"), &used[n], [x, 86.0, 190.0, 64.0], &[], |c| {
            c.text(["Graphics", "Processor", "Memory"][n], &serif(22.0), 95.0, 26.0, solid(CREAM));
            c.text(&used[n], &font(w!("Georgia"), 20.0, 700), 95.0, 52.0, solid(0xFFC48A));
            c.halo(0x250E30, 7.0, 0.9);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(200.0, 150.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    let low = i.low();
    // The higher the sun, the fuller the battery
    s.layer("sky", (), [30.0, 0.0, 140.0, 92.0], &[], |c| {
        c.arc((70.0, 84.0), 66.0, 2.0, 1.0, faded(CREAM, 0.45), faded(CREAM, 0.0));
        c.mask(|_, y| if y < 84.0 { 1.0 } else { 0.0 });
    });
    s.layer("sun", low, [50.0, 56.0, 100.0, 100.0], &[Slide { to: (0.0, -56.0), by: Level::Battery }], |c| {
        let rgb = if low { 0xFF7A5C } else { SUN };
        c.haze(rgb, |x, y| 0.6 * (1.0 - (x - 50.0).hypot(y - 50.0) / 50.0).max(0.0).powi(2));
        c.disc((50.0, 50.0), 22.0, Paint { top: 0xFFF6CF, bottom: rgb, alpha: 1.0 });
    });
    s.layer("hill", (&charge, charging), [0.0, 76.0, 200.0, 80.0], &[], |c| {
        c.plate(8.0, 8.0, 184.0, 66.0, 14.0, Paint { top: 0x7A2F58, bottom: 0x45183F, alpha: 1.0 });
        c.block(20.0, 8.0, 160.0, 1.8, faded(0xFFC48A, 0.9));
        c.text(i.power(), &serif(20.0), 100.0, 31.0, solid(CREAM));
        c.text(&charge, &font(w!("Georgia"), 26.0, 700), 100.0, 60.0, solid(SUN));
    });
}

pub const SKIN: Skin = Skin {
    ink: CREAM, soft: 0xF0BFAE, accent: SUN, on_accent: PLUM, edge: (0x250E30, 0.35),
    title: font(w!("Georgia"), 20.0, 700), body: font(w!("Georgia"), 20.0, 400), number: font(w!("Georgia"), 60.0, 400),
    ground, mark, life, calm: (0.82, 0.33),
};

/// The hills at dusk, one behind the other.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 20.0, Paint { top: 0x7C335E, bottom: 0x3C173F, alpha: 0.92 });
    let mut hills = c.another();
    for (n, rgb) in [0x6E2A55, 0x55204A].into_iter().enumerate() {
        let from = y + h - 46.0 + n as f32 * 20.0;
        hills.haze(rgb, |px, py| ((py - from - 9.0 * (px * 0.021 + n as f32 * 2.0).sin()) / 1.5).clamp(0.0, 0.75));
    }
    let mut round = c.another();
    round.plate(x, y, w, h, 20.0, solid(0xFFFFFF));
    let mut outside = c.another();
    outside.block(0.0, 0.0, 4000.0, 4000.0, solid(0xFFFFFF));
    outside.cut(&round);
    hills.cut(&outside);
    c.lay(&hills);
    c.frame(x, y, w, h, 20.0, 1.4, Paint { top: 0xFFC48A, bottom: 0x7A2F58, alpha: 0.8 });
    c.halo(0x250E30, 16.0, 0.55);
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        c.disc(at, r, Paint { top: 0xFFF6CF, bottom: 0xFFB45E, alpha: 1.0 });
        if r > 7.0 {
            skin::tick(c, at, r, k.on_accent);
        }
    } else {
        skin::round_mark(c, at, r, false, k);
    }
}

fn life(s: &mut Stage, w: f32, _: f32) {
    s.layer("cloud", (), [w - 86.0, -24.0, 84.0, 40.0], &[Bob { by: (9.0, 0.0), seconds: 13.0, phase: 0.2 }], |c| {
        c.shape(Paint { top: 0xFFD7A6, bottom: 0xE27F72, alpha: 1.0 }, |x, y| cloud(x - 6.0, y - 4.0, 70.0, 31.0));
        c.halo(0x250E30, 6.0, 0.35);
    });
}
