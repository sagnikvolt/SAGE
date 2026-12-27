//! Sheep War — a timber field sign, hoisted standards and baled hay.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.50, 0.175), (0.225, 0.235), (0.735, 0.13)] };
const INK: u32 = 0x43283A;
const PAPER: u32 = 0xFFF4CE;
const EDGE: u32 = 0xA35736;
const A: u32 = 0x62B8FF;
const B: u32 = 0xF96755;
const C: u32 = 0xFFE057;
const LOW: u32 = 0xD12925;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 10.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 10.0, Paint{top: 0xFFCD78, bottom: 0xCE793F, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 10.0, 3.0, solid(INK));
    c.frame(11.0, 10.0, w-22.0, h-25.0, 7.0, 2.0, solid(EDGE));
    for x in [16.0, w-16.0] {
        for y in [16.0, h-21.0] {
            c.disc((x, y), 4.0, solid(INK));
            c.disc((x-1.0, y-1.0), 1.6, solid(PAPER));
        }}
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(436.0, 192.0);
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [34.0, 14.0, 368.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let f = fit(&time, font(w!("Georgia"), 112.0, 600), 368.0);
        c.text(&time, &f, 184.0, mid+f.size*0.35, solid(INK));
    });
    s.layer("date", &date, [34.0, 136.0, 368.0, 40.0], &[], |c|label(c, &date, 184.0, 28.0, 26.0, 360.0, INK));
    s.layer("tacks", (), [16.0, 53.0, 404.0, 45.0], &[], |c| {
        for (x, hue) in [(21.0, A), (383.0, B)]{
            c.disc((x, 22.0), 15.0, solid(INK));
            c.disc((x, 22.0), 12.0, solid(hue));
            c.disc((x-4.0, 18.0), 3.0, solid(PAPER));
        }
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(344.0, 152.0);
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for x in [40.0, 148.0, 256.0] {
            c.line((x, 22.0), (x, 85.0), 4.0, solid(INK));
            c.disc((x, 21.0), 5.0, solid(INK));
            c.block(x-6.0, 83.0, 17.0, 3.0, solid(INK));
        }
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 108.0, 19.0, 101.0, INK);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("flag{n}"), (), [x-24.0, 53.0, 55.0, 32.0], &[Slide {to: (0.0, -28.0), by}, Wave{size: 1.5, length: 32.0, seconds: 4.5}], |c| {
            c.poly(&[(0.0, 0.0), (54.0, 0.0), (42.0, 14.0), (54.0, 29.0), (0.0, 29.0)], solid(INK));
            c.poly(&[(3.0, 3.0), (47.0, 3.0), (36.0, 14.0), (47.0, 26.0), (3.0, 26.0)], solid(hue));
            c.block(9.0, 6.0, 20.0, 3.0, faded(PAPER, 0.8));
        });
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 110.0, 100.0, 26.0], &[], |c| {
            label(c, &used[n], 50.0, 19.0, 18.0, 96.0, INK);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(184.0, 140.0);
    let low = i.battery.percent<20 && !i.battery.charging;
    let state = if i.battery.charging {"Charging"} else {"Battery"};
    let value = i.charge();
    s.layer("case", (), [0.0, 0.0, 184.0, 140.0], &[], |c| { panel(c, 184.0, 140.0);
        c.plate(14.0, 31.0, 51.0, 78.0, 5.0, solid(INK));
    });
    s.layer("hay", low, [17.0, 34.0, 45.0, 72.0], &[Fill {from: Side::Bottom, by: Level::Battery}], |c| {
        c.shape(solid(if low {LOW}else{C}), |_, y|y%18.0-16.0);
        c.shape(faded(EDGE, 0.6), |x, y|(y%18.0-16.0).max((x%23.0-11.0).abs()-2.0));
        c.shape(faded(PAPER, 0.65), |_, y| y%18.0-3.0);
    });
    s.layer("charge", (&value, state, low), [61.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, INK);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {INK});
    });
}

pub const SKIN: Skin = Skin {
    ink: INK, soft: 0x553037, accent: 0x702135, on_accent: PAPER, edge: (INK, 0.0),
    title: font(w!("Georgia"), 20.0, 700),
    body: font(w!("Constantia"), 20.0, 400),
    number: font(w!("Georgia"), 60.0, 700),
    ground, mark, life, calm: (0.45, 0.46),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y + 4.0, w, h, 12.0, solid(INK));
    c.plate(x, y, w, h, 12.0, Paint { top: 0xFFD28A, bottom: 0xEDA45A, alpha: 1.0 });
    c.frame(x, y, w, h, 12.0, 3.0, solid(INK));
    c.frame(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 6.0, 1.5, solid(EDGE));
    for u in [x + 10.0, x + w - 10.0] {
        for v in [y + 10.0, y + h - 10.0] {
            c.disc((u, v), 4.0, solid(INK));
            c.disc((u - 0.5, v - 1.0), 2.0, solid(PAPER));
        }
    }
    // Stained wood and a strip of meadow with little daisies.
    c.haze(EDGE, |u, v| {
        if u < x + 10.0 || u > x + w - 10.0 || v < y + 10.0 || v > y + h - 7.0 {
            return 0.0;
        }
        let grain = v + 2.0 * (u * 0.035 + (v * 0.14).sin()).sin();
        0.058 * (grain * 1.7).sin().max(0.0)
    });
    let base = y + h - 1.0;
    for j in 0..((w - 40.0) / 4.0) as usize {
        let u = x + 20.0 + j as f32 * 4.0;
        let rise = 5.0 + 3.0 * (u * 0.07 + h).sin() + (j % 3) as f32;
        c.block(u, base - rise, 4.1, rise, solid(0x557B40));
        c.block(u, base - rise, 4.1, 2.0, solid(0xBBD55D));
        if j % 13 == 4 {
            c.disc((u, base - rise - 1.0), 3.4, solid(PAPER));
            c.disc((u, base - rise - 1.0), 1.6, solid(EDGE));
        }
    }
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    let (x, y) = at;
    c.line((x - r * 0.76, y - r), (x - r * 0.76, y + r), 2.0, solid(INK));
    let flag = [(x - r * 0.76, y - r * 0.85), (x + r, y - r * 0.85),
        (x + r * 0.6, y - r * 0.1), (x + r, y + r * 0.56), (x - r * 0.76, y + r * 0.56)];
    if full {
        c.poly(&flag, solid(k.accent));
        if r > 7.0 {
            super::skin::tick(c, (x, y - 1.0), 0.85 * r, PAPER);
        }
    } else {
        for pair in flag.windows(2) {
            c.line(pair[0], pair[1], 1.6, solid(k.soft));
        }
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // Offset the motion so nearby cards do not move in lockstep.
    let phase = (h * 0.013 + w * 0.019).fract();
    s.layer("ribbon", (), [w * 0.33, -12.0, 40.0, 32.0],
        &[Sway { pivot: (3.0, 28.0), degrees: 6.0, seconds: 5.0, phase: (phase + 0.2).fract() }], |c| {
            c.block(2.0, 1.0, 4.0, 26.0, solid(INK));
            c.poly(&[(6.0, 2.0), (38.0, 2.0), (30.0, 10.0), (38.0, 18.0), (6.0, 18.0)], solid(INK));
            c.poly(&[(6.0, 4.0), (33.0, 4.0), (27.0, 10.0), (33.0, 16.0), (6.0, 16.0)], solid(B));
            c.block(9.0, 6.0, 12.0, 2.0, solid(PAPER));
        });
}
