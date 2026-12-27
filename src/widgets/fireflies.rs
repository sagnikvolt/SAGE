//! Fireflies: the time glows among the leaves, and a jar of light is the battery.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.155), (0.24, 0.17), (0.785, 0.20)] };

const GLOW: u32 = 0xE6F27A;
const PALE: u32 = 0xFBFFE2;
const DARK: u32 = 0x02140E;
const LEAF: u32 = 0x3F9A68;

fn soft(size: f32, weight: i32) -> Font {
    font(w!("Candara"), size, weight)
}

/// A firefly with its light, in the middle of a square of 6 radii.
fn fly(c: &mut Canvas, x: f32, y: f32, r: f32) {
    c.haze(GLOW, |px, py| 0.8 * (1.0 - (px - x).hypot(py - y) / (3.0 * r)).max(0.0).powi(2));
    c.disc((x, y), r * 0.55, solid(PALE));
}

/// A leaf from its stem at (x, y), pointing at `angle`.
fn leaf(c: &mut Canvas, x: f32, y: f32, len: f32, angle: f32) {
    let (sin, cos) = angle.sin_cos();
    c.shape(Paint { top: 0x7CCB8E, bottom: LEAF, alpha: 1.0 }, |px, py| {
        let (u, v) = ((px - x) * cos + (py - y) * sin, (py - y) * cos - (px - x) * sin);
        let t = (u / len).clamp(0.0, 1.0);
        (v.abs() - len * 0.21 * (t * std::f32::consts::PI).sin().max(0.0).powf(0.8)).max(-u).max(u - len)
    });
    c.line((x, y), (x + cos * len * 0.8, y + sin * len * 0.8), 0.9, faded(0x0D3A28, 0.7));
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(620.0, 270.0);
    let (time, date) = (i.time(), i.date(w!("dddd, d MMMM")));
    s.layer("shade", (), [0.0, 0.0, 620.0, 270.0], &[], |c| {
        c.haze(DARK, |x, y| 0.55 * (1.0 - (((x - 310.0) / 310.0).powi(2) + ((y - 135.0) / 135.0).powi(2))).clamp(0.0, 1.0).powf(0.6));
    });
    s.layer("ground", date.is_empty(), [20.0, 176.0, 580.0, 124.0], &[], |c| if !date.is_empty() {
        c.haze(DARK, |x, y| 0.86 * (1.0 - (((x - 290.0) / 290.0).powi(4) + ((y - 66.0) / 58.0).powi(2))).clamp(0.0, 1.0).powf(0.7));
    });
    s.layer("time", &time, [0.0, 0.0, 620.0, 190.0], &[], |c| {
        c.text(&time, &soft(176.0, 400), 310.0, 152.0, Paint { top: 0xFFFFFF, bottom: 0xE9F6A0, alpha: 1.0 });
        c.halo(0x7BA83C, 15.0, 0.55);
    });
    let stem = |x: f32| 24.0 + 6.0 * (x * 0.017).sin();
    s.layer("vine", (), [60.0, 164.0, 500.0, 56.0], &[Bob { by: (0.0, 1.6), seconds: 8.0, phase: 0.0 }], |c| {
        c.shape(solid(LEAF), |x, y| (y - stem(x)).abs().max((x - 250.0).abs() - 226.0) - 1.6);
        for n in 0..15 {
            let x = 30.0 + n as f32 * 31.0;
            let up = if n % 2 == 0 { -1.0 } else { 1.0 };
            leaf(c, x, stem(x), 21.0 + 5.0 * (n as f32 * 1.7).sin(), up * (0.62 + 0.15 * (n as f32).sin()));
        }
        c.halo(DARK, 7.0, 0.8);
    });
    s.layer("date", &date, [40.0, 212.0, 540.0, 58.0], &[], |c| {
        c.text(&date, &fit(&date, soft(34.0, 700), 500.0), 270.0, 33.0, solid(PALE));
        c.halo(DARK, 9.0, 1.0);
    });
    let flies = [(66.0, 60.0, 7.0, 6.5), (560.0, 96.0, 8.0, 8.0), (520.0, 178.0, 6.0, 5.5), (112.0, 186.0, 5.5, 7.3), (318.0, 26.0, 5.0, 9.0)];
    for (n, (x, y, r, seconds)) in flies.into_iter().enumerate() {
        let phase = n as f32 * 0.23;
        let motions = [Bob { by: (13.0, 9.0 - 4.0 * n as f32), seconds: seconds * 1.7, phase }, Breathe { low: 0.12, seconds, phase }];
        s.layer(&format!("fly{n}"), (), [x - 24.0, y - 24.0, 48.0, 48.0], &motions, |c| fly(c, 24.0, 24.0, r));
    }
}

/// Places in a swarm, from low to high.
const SWARM: [(f32, f32); 12] = [
    (52.0, 101.0), (77.0, 95.0), (34.0, 85.0), (62.0, 79.0), (92.0, 74.0), (43.0, 64.0),
    (74.0, 58.0), (28.0, 48.0), (56.0, 41.0), (88.0, 38.0), (42.0, 23.0), (70.0, 18.0),
];

fn usage(s: &mut Stage, i: &Info) {
    s.size(420.0, 196.0);
    let used = i.used();
    s.layer("shade", (), [0.0, 0.0, 420.0, 196.0], &[], |c| {
        c.haze(DARK, |x, y| 0.62 * (x.min(420.0 - x) / 50.0).clamp(0.0, 1.0) * (y.min(196.0 - y) / 40.0).clamp(0.0, 1.0));
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = 15.0 + n as f32 * 135.0;
        let turn = |(px, py): (f32, f32)| if n == 1 { (120.0 - px, py) } else { (px, py) };
        s.layer(&format!("dark{n}"), (), [x, 0.0, 120.0, 120.0], &[], |c| {
            c.shape(faded(0xB9D6A0, 0.42), |px, py| SWARM.iter().map(|&p| turn(p)).map(|p| (px - p.0).hypot(py - p.1)).fold(1e3, f32::min) - 3.0);
        });
        let motions = [Fill { from: Side::Bottom, by }, Breathe { low: 0.62, seconds: 4.0 + n as f32 * 0.7, phase: n as f32 * 0.3 }];
        s.layer(&format!("lit{n}"), (), [x, 0.0, 120.0, 120.0], &motions, |c| SWARM.iter().for_each(|&p| fly(c, turn(p).0, turn(p).1, 5.6)));
        s.layer(&format!("name{n}"), &used[n], [x - 10.0, 114.0, 140.0, 76.0], &[], |c| {
            c.text(["Graphics", "Processor", "Memory"][n], &soft(23.0, 700), 70.0, 29.0, solid(PALE));
            c.text(&used[n], &soft(21.0, 400), 70.0, 56.0, solid(GLOW));
            c.halo(DARK, 7.0, 1.0);
        });
    }
}

/// The inside of the jar.
fn jar(x: f32, y: f32, less: f32) -> f32 {
    let body = {
        let (dx, dy) = ((x - 80.0).abs() - 58.0 + 24.0 + less, (y - 98.0).abs() - 66.0 + 24.0 + less);
        dx.max(dy).min(0.0) + dx.max(0.0).hypot(dy.max(0.0)) - 24.0
    };
    body.min(((x - 80.0).abs() - 42.0 + less).max((y - 36.0).abs() - 14.0))
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(200.0, 250.0);
    let charge = i.charge();
    let low = i.low();
    let sway = Sway { pivot: (80.0, -14.0), degrees: 1.8, seconds: 8.0, phase: 0.0 };
    s.layer("back", (), [20.0, 14.0, 160.0, 178.0], &[sway], |c| {
        c.arc((80.0, 26.0), 38.0, 2.0, 1.0, faded(0xC9D2B8, 0.9), solid(0));
        c.mask(|_, y| if y < 24.0 { 1.0 } else { 0.0 });
        c.shape(faded(0x0A2A20, 0.82), |x, y| jar(x, y, 0.0));
        c.halo(DARK, 12.0, 0.7);
    });
    s.layer("light", low, [20.0, 14.0, 160.0, 178.0], &[sway, Fill { from: Side::Bottom, by: Level::Battery }, Breathe { low: 0.78, seconds: 5.0, phase: 0.0 }], |c| {
        c.shape(Paint { top: 0x9CC24E, bottom: if low { 0xFFA35C } else { 0xF2F59A }, alpha: 0.85 }, |x, y| jar(x, y, 5.0));
    });
    for (n, (x, y)) in [(76.0, 86.0), (112.0, 150.0), (128.0, 98.0)].into_iter().enumerate() {
        let phase = n as f32 * 0.31;
        s.layer(&format!("fly{n}"), (), [x - 20.0, y - 20.0, 40.0, 40.0], &[Bob { by: (6.0, 7.0), seconds: 9.0 + n as f32, phase }, Breathe { low: 0.2, seconds: 4.5, phase }], |c| fly(c, 20.0, 20.0, 6.0));
    }
    s.layer("glass", &charge, [20.0, 14.0, 160.0, 178.0], &[sway], |c| {
        c.shape(faded(0xF0FFF0, 0.75), |x, y| { let d = jar(x, y, 0.0); d.max(-1.8 - d) });
        c.plate(35.0, 20.0, 90.0, 15.0, 4.0, Paint { top: 0xE2D9A8, bottom: 0x8B8250, alpha: 1.0 });
        c.line((34.0, 76.0), (34.0, 128.0), 4.0, faded(0xFFFFFF, 0.55));
        let mut words = c.another();
        // Dark on the light, light where the jar is empty
        let full = i.battery.percent >= 45;
        words.text(&charge, &soft(42.0, 700), 80.0, 115.0, solid(if full { 0x0C2B1D } else { PALE }));
        words.halo(if full { 0xF6FBC0 } else { DARK }, 8.0, 0.9);
        c.lay(&words);
    });
    s.layer("name", i.power(), [0.0, 184.0, 200.0, 56.0], &[], |c| {
        c.text(i.power(), &soft(23.0, 700), 100.0, 32.0, solid(PALE));
        c.halo(DARK, 9.0, 1.0);
    });
}

pub const SKIN: Skin = Skin {
    ink: PALE, soft: 0xB9D6B0, accent: GLOW, on_accent: 0x12301A, edge: (DARK, 0.6),
    title: font(w!("Candara"), 21.0, 700), body: font(w!("Candara"), 21.0, 400), number: font(w!("Candara"), 62.0, 400),
    ground, mark, life, calm: (0.82, 0.55),
};

/// A clearing between leaves.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 24.0, Paint { top: 0x0D3A2A, bottom: 0x052218, alpha: 0.86 });
    c.frame(x, y, w, h, 24.0, 1.8, Paint { top: 0x6FC58A, bottom: 0x2A6B4B, alpha: 0.7 });
    // A twig grows around two of the corners
    for (n, (len, angle)) in [(26.0, -2.7), (22.0, -1.9), (24.0, 2.5), (18.0, -1.0)].into_iter().enumerate() {
        leaf(c, x + 9.0 + n as f32 * 3.0, y + 13.0 - n as f32 * 3.0, len, angle);
    }
    for (n, (len, angle)) in [(24.0, 0.45), (21.0, 1.25), (22.0, -0.5)].into_iter().enumerate() {
        leaf(c, x + w - 11.0 - n as f32 * 3.0, y + h - 13.0 + n as f32 * 3.0, len, angle);
    }
    c.halo(DARK, 14.0, 0.7);
}

/// A firefly, asleep or awake.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        c.haze(GLOW, |x, y| 0.75 * (1.0 - (x - at.0).hypot(y - at.1) / (r * 1.6)).max(0.0).powi(2));
        c.disc(at, r * 0.72, Paint { top: PALE, bottom: GLOW, alpha: 1.0 });
        if r > 7.0 {
            skin::tick(c, at, r * 0.85, k.on_accent);
        }
    } else {
        c.arc_only(at, r * 0.72, 1.6, faded(k.ink, 0.5));
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    for (n, (x, y, r)) in [(w - 34.0, -6.0, 6.0), (4.0, h - 40.0, 5.0)].into_iter().enumerate() {
        let phase = n as f32 * 0.37;
        let motions = [Bob { by: (13.0, 7.0 - n as f32 * 16.0), seconds: 8.0 + n as f32 * 3.0, phase }, Breathe { low: 0.15, seconds: 4.0 + n as f32, phase }];
        s.layer(&format!("fly{n}"), (), [x - 3.0 * r, y - 3.0 * r, 6.0 * r, 6.0 * r], &motions, |c| fly(c, 3.0 * r, 3.0 * r, r));
    }
}
