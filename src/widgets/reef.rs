//! Reef — a dive computer with a depth dial, bubble tubes and air cylinder.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.155), (0.225, 0.175), (0.80, 0.135)] };
const INK: u32 = 0x051E38;
const PAPER: u32 = 0xE4FFFA;
const EDGE: u32 = 0x429FBC;
const A: u32 = 0x61FBE0;
const B: u32 = 0x8DE3FF;
const C: u32 = 0xF8B2D7;
const LOW: u32 = 0xFF8375;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 42.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 42.0, Paint{top: 0x0C526B, bottom: 0x07253E, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 42.0, 3.0, solid(EDGE));
    c.frame(10.0, 9.0, w-20.0, h-23.0, 36.0, 1.5, faded(PAPER, 0.5));
}

fn bubble(c: &mut Canvas, p: (f32, f32), r: f32, hue: u32) {
    c.disc(p, r, faded(hue, 0.32));
    c.arc(p, r, 1.8, 1.0, solid(hue), solid(hue));
    c.disc((p.0-r*0.34, p.1-r*0.42), r*0.19, solid(PAPER));
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(436.0, 192.0);
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [125.0, 14.0, 284.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let f = fit(&time, font(w!("Bahnschrift SemiBold"), 108.0, 600), 284.0);
        c.text(&time, &f, 142.0, mid+f.size*0.35, solid(PAPER));
    });
    s.layer("date", &date, [125.0, 136.0, 284.0, 40.0], &[], |c|label(c, &date, 142.0, 28.0, 26.0, 276.0, A));
    s.layer("bezel", (), [15.0, 34.0, 116.0, 116.0], &[], |c| {
        c.disc((58.0, 58.0), 52.0, solid(INK));
        c.arc((58.0, 58.0), 48.0, 3.0, 0.72, solid(A), solid(C));
        for n in 0..24 {
            let a = n as f32*std::f32::consts::TAU/24.0;
            let point = |r: f32|(58.0+r*a.sin(), 58.0-r*a.cos());
            c.line(point(if n%3==0 {32.0}else{38.0}), point(43.0), 2.0, solid(PAPER));
        }
    });
    s.layer("minute hand", (), [15.0, 34.0, 116.0, 116.0], &[Turn{pivot: (58.0, 58.0), from: 0.0, to: 360.0, by: Level::Minute}], |c| {
        c.poly(&[(58.0, 15.0), (62.0, 68.0), (54.0, 68.0)], solid(C));
        c.disc((58.0, 58.0), 6.0, solid(PAPER));
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(344.0, 152.0);
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for x in [64.0, 172.0, 280.0]{
            c.plate(x-16.0, 15.0, 32.0, 74.0, 15.0, solid(INK));
            c.frame(x-16.0, 15.0, 32.0, 74.0, 15.0, 1.5, solid(EDGE));
        }
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 109.0, 19.0, 101.0, PAPER);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("tube{n}"), (), [x-12.0, 19.0, 24.0, 67.0], &[Fill {from: Side::Bottom, by}], |c|c.plate(1.0, 0.0, 22.0, 67.0, 11.0, faded(hue, 0.63)));
        s.layer(&format!("float{n}"), (), [x-13.0, 61.0, 26.0, 26.0], &[Slide {to: (0.0, -44.0), by}], |c|bubble(c, (13.0, 13.0), 10.0, hue));
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 111.0, 100.0, 26.0], &[], |c| {
            label(c, &used[n], 50.0, 19.0, 18.0, 96.0, PAPER);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(184.0, 140.0);
    let low = i.battery.percent<20 && !i.battery.charging;
    let color = if low { LOW } else { A };
    let state = if i.battery.charging {"Charging"} else {"Battery"};
    let value = i.charge();
    s.layer("case", (), [0.0, 0.0, 184.0, 140.0], &[], |c| { panel(c, 184.0, 140.0);
        c.plate(24.0, 34.0, 36.0, 79.0, 15.0, solid(INK));
        c.block(37.0, 21.0, 10.0, 15.0, solid(EDGE));
        c.plate(30.0, 20.0, 24.0, 6.0, 3.0, solid(PAPER));
        c.frame(24.0, 34.0, 36.0, 79.0, 15.0, 2.0, solid(B));
    });
    s.layer("air", low, [28.0, 38.0, 28.0, 71.0], &[Fill {from: Side::Bottom, by: Level::Battery}], |c| {
        c.plate(0.0, 0.0, 28.0, 71.0, 12.0, solid(color));
        c.block(6.0, 9.0, 4.0, 50.0, faded(PAPER, 0.7));
    });
    s.layer("rising air", (), [48.0, 42.0, 24.0, 50.0], &[Travel{by: (5.0, -35.0), seconds: 5.5, phase: 0.1}], |c| {bubble(c, (9.0, 12.0), 5.0, B);
        bubble(c, (13.0, 26.0), 3.0, A);
    });
    s.layer("charge", (&value, state, low), [62.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}

pub const SKIN: Skin = Skin {
    ink: PAPER, soft: 0xB5E6F4, accent: A, on_accent: INK, edge: (INK, 0.0),
    title: font(w!("Bahnschrift"), 20.0, 600),
    body: font(w!("Segoe UI"), 20.0, 400),
    number: font(w!("Bahnschrift"), 60.0, 600),
    ground, mark, life, calm: (0.45, 0.8),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y + 4.0, w, h, 29.0, solid(INK));
    c.plate(x, y, w, h, 29.0, Paint { top: 0x0C526B, bottom: 0x07253E, alpha: 1.0 });
    c.frame(x, y, w, h, 29.0, 3.0, solid(EDGE));
    c.frame(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 23.0, 1.5, faded(PAPER, 0.55));
    // Refraction across the glass, with branching coral on the rim.
    c.haze(A, |u, v| {
        let depth = (v - y) / h;
        let ray = ((u + v * 0.56) * 0.068 + h).sin().max(0.0);
        if depth < 0.0 || depth > 1.0 || u < x + 12.0 || u > x + w - 12.0 {
            return 0.0;
        }
        0.13 * ray.powi(5) * (1.0 - depth).powi(3)
    });
    for n in 0..7 {
        let u = x + 26.0 + (w - 52.0) * n as f32 / 6.0;
        let v = y + h - 1.0;
        let tip = v - 8.0 - 5.0 * (u * 0.17).sin();
        let hue = [A, B, C][n % 3];
        c.line((u, v), (u, tip), 2.5, solid(hue));
        for dx in [-5.0, 5.0] {
            c.line((u, v - 2.0), (u + dx, v - 5.0), 2.0, solid(hue));
            c.line((u + dx, v - 5.0), (u + dx, v - 8.0), 2.0, solid(hue));
        }
    }
    c.halo(INK, 10.0, 0.62);
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        super::skin::round_mark(c, at, r, true, k);
    } else {
        bubble(c, at, r - 1.0, B);
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // Offset the motion so nearby cards do not move in lockstep.
    let phase = (h * 0.013 + w * 0.019).fract();
    for n in 0..2 {
        let drift = Travel { by: (3.0, -h * 0.72), seconds: 10.0, phase: (phase + n as f32 * 0.48).fract() };
        s.layer(&format!("pearl{n}"), (), [-12.0, h * 0.83, 22.0, 22.0], &[drift], |c| {
            bubble(c, (11.0, 11.0), 8.0 - n as f32 * 3.0, B);
        });
    }
}
