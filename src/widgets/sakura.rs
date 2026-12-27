//! Sakura: strips of paper that hang in the wind, and twigs that come into bloom.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.165, 0.275), (0.265, 0.84), (0.475, 0.84)] };

const PAPER: Paint = Paint { top: 0xFFFBF4, bottom: 0xFBE6E4, alpha: 0.97 };
const INK: u32 = 0x3A2A58;
const RED: u32 = 0xC93A78;
const PINK: u32 = 0xF7A6C4;
const BARK: u32 = 0x6B4654;

fn brush(size: f32, weight: i32) -> Font {
    font(w!("Constantia"), size, weight)
}

/// Five round petals with a notch, and a heart.
fn blossom(c: &mut Canvas, x: f32, y: f32, r: f32, petals: usize, turn: f32) {
    for n in 0..petals {
        let a = turn + n as f32 * std::f32::consts::TAU / 5.0;
        let (sin, cos) = a.sin_cos();
        c.shape(Paint { top: 0xFFE3EC, bottom: PINK, alpha: 1.0 }, |px, py| {
            let (u, v) = ((px - x) * cos + (py - y) * sin, (px - x) * sin - (py - y) * cos);
            let petal = (u / 0.80).hypot(v - r * 0.56) - r * 0.44;
            petal.max(r * 0.11 - u.hypot(v - r * 1.03))
        });
    }
    c.disc((x, y), r * 0.17, solid(RED));
}

fn paper(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.plate(x, y, w, h, 5.0, PAPER);
    c.haze(0xE9A9BC, |px, py| if px > x && px < x + w && py > y && py < y + h { 0.10 * (px * 0.9 + (py * 0.05).sin() * 9.0).sin().max(0.0) } else { 0.0 });
    c.frame(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 2.0, 1.4, faded(RED, 0.55));
    c.halo(0x4A3A78, 15.0, 0.42);
}

fn petal(c: &mut Canvas) {
    c.shape(Paint { top: 0xFFDCE8, bottom: PINK, alpha: 1.0 }, |x, y| {
        let (u, v) = ((x - 13.0) * 0.8 + (y - 13.0) * 0.6, (y - 13.0) * 0.8 - (x - 13.0) * 0.6);
        ((u / 9.0).hypot(v / 5.6) - 1.0) * 5.6
    });
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(300.0, 520.0);
    let (hour, minute) = (i.hour(), i.minute());
    let (day, date) = (i.date(w!("dddd")), i.date(w!("d MMMM")));
    s.layer("strip", (&hour, &minute, &day, &date), [-30.0, 0.0, 360.0, 548.0], &[Sway { pivot: (180.0, 0.0), degrees: 1.4, seconds: 9.0, phase: 0.0 }], |c| {
        c.line((180.0, 0.0), (180.0, 74.0), 2.6, solid(RED));
        paper(c, 60.0, 62.0, 240.0, 444.0);
        c.disc((180.0, 82.0), 6.0, solid(RED));
        let f = brush(158.0, 400);
        c.text(&hour, &f, 180.0, 220.0, solid(INK));
        c.text(&minute, &f, 180.0, 358.0, solid(RED));
        c.block(120.0, 390.0, 120.0, 1.5, faded(INK, 0.45));
        c.text(&day, &fit(&day, brush(30.0, 700), 200.0), 180.0, 430.0, solid(INK));
        c.text(&date, &fit(&date, brush(27.0, 400), 200.0), 180.0, 466.0, solid(INK));
        blossom(c, 278.0, 488.0, 25.0, 5, 0.3);
        blossom(c, 249.0, 500.0, 15.0, 5, 1.0);
    });
    for (n, (x, seconds)) in [(18.0, 13.0), (262.0, 17.0)].into_iter().enumerate() {
        let motions = [Travel { by: (46.0, 330.0), seconds, phase: 0.3 + n as f32 * 0.4 }, Sway { pivot: (13.0, 13.0), degrees: 38.0, seconds: 5.0, phase: n as f32 * 0.5 }];
        s.layer(&format!("petal{n}"), (), [x, 90.0, 26.0, 26.0], &motions, petal);
    }
}

/// A twig that rises to the right.
fn twig(x: f32) -> f32 {
    20.0 + 5.0 * (x * 0.024).sin() - x * 0.02
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(460.0, 210.0);
    let used = i.used();
    s.layer("paper", (), [-20.0, -16.0, 500.0, 250.0], &[], |c| {
        paper(c, 20.0, 16.0, 460.0, 210.0);
        for (n, name) in ["Graphics", "Processor", "Memory"].into_iter().enumerate() {
            c.text_at(name, &brush(24.0, 700), 48.0, 71.0 + n as f32 * 60.0, solid(INK), 0.0);
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let y = 24.0 + n as f32 * 60.0;
        s.layer(&format!("twig{n}"), (), [146.0, y, 210.0, 46.0], &[], |c| {
            c.shape(solid(BARK), |px, py| (py - twig(px)).abs().max((px - 105.0).abs() - 98.0) - 2.6 + px * 0.006);
            for k in 0..7 {
                let x = 20.0 + k as f32 * 28.0;
                c.disc((x, twig(x) + if k % 2 == 0 { -8.0 } else { 7.0 }), 3.8, solid(0xDE86A6)); // buds
            }
        });
        s.layer(&format!("bloom{n}"), (), [146.0, y, 210.0, 46.0], &[Fill { from: Side::Left, by }], |c| {
            for k in 0..7 {
                let x = 20.0 + k as f32 * 28.0;
                blossom(c, x, twig(x) + if k % 2 == 0 { -7.0 } else { 7.0 }, 14.0, 5, k as f32 * 0.9);
            }
        });
        s.layer(&format!("used{n}"), &used[n], [356.0, y, 90.0, 46.0], &[], |c| {
            c.text_at(&used[n], &brush(21.0, 700), 80.0, 31.0, solid(RED), 1.0);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(210.0, 210.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    // Every petal is a fifth of the battery
    let petals = (i.battery.percent as usize).div_ceil(20);
    s.layer("paper", (&charge, charging, petals), [-20.0, -16.0, 250.0, 250.0], &[], |c| {
        paper(c, 20.0, 16.0, 210.0, 210.0);
        for n in 0..5 {
            let (sin, cos) = (n as f32 * std::f32::consts::TAU / 5.0).sin_cos();
            c.shape(faded(PINK, 0.8), |px, py| {
                let (u, v) = ((px - 125.0) * cos + (py - 82.0) * sin, (px - 125.0) * sin - (py - 82.0) * cos);
                ((u / 0.80).hypot(v - 26.0) - 19.6).abs() - 0.7
            });
        }
        blossom(c, 125.0, 82.0, 46.0, petals, 0.0);
        c.text(&charge, &brush(33.0, 700), 125.0, 168.0, solid(RED));
        c.text(i.power(), &brush(23.0, 700), 125.0, 199.0, solid(if i.low() { RED } else { INK }));
    });
}

pub const SKIN: Skin = Skin {
    ink: INK, soft: 0x7A5F86, accent: RED, on_accent: 0xFFFFFF, edge: (0xFFFFFF, 0.0),
    title: font(w!("Constantia"), 21.0, 700), body: font(w!("Constantia"), 21.0, 400), number: font(w!("Constantia"), 62.0, 400),
    ground, mark, life, calm: (0.83, 0.60),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    paper(c, x, y, w, h);
    blossom(c, x + w - 8.0, y + 5.0, 19.0, 5, 0.3);
    blossom(c, x + w - 31.0, y - 4.0, 11.0, 5, 1.0);
}

/// A bud, or the blossom.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        blossom(c, at.0, at.1, r * 1.18, 5, 0.0);
    } else {
        skin::round_mark(c, at, r, false, k);
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    let run = [Travel { by: (9.0, h * 0.85), seconds: 15.0, phase: 0.3 }, Sway { pivot: (12.0, 12.0), degrees: 38.0, seconds: 4.6, phase: 0.0 }];
    s.layer("petal", (), [w - 15.0, 8.0, 24.0, 24.0], &run, petal);
}
