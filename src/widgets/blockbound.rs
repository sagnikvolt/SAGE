//! Blockbound, a slate sign held together with copper.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.27, 0.165), (0.785, 0.165), (0.525, 0.165)] };
const INK: u32 = 0x13212C;
const PAPER: u32 = 0xFFFDDC;
const EDGE: u32 = 0xC98754;
const A: u32 = 0x58FFCE;
const B: u32 = 0xFFD341;
const C: u32 = 0x75BEFF;
const LOW: u32 = 0xFF7359;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    let d = c.cell(4.0);
    c.squares((w/2.0, h/2.0), d, solid(INK), |x, y|{
        let u = w/2.0-x.abs()*d;
        let v = h/2.0-y.abs()*d;
        u>=2.0 && v>=2.0 && u+v>=17.0});
    c.block(7.0, 8.0, w-14.0, h-18.0, solid(EDGE));
    c.block(11.0, 13.0, w-22.0, h-28.0, solid(0x253E4D));
    c.block(10.0, 8.0, w-20.0, 4.0, solid(0xF7C780));
    for x in [10.0, w-22.0] {
        for y in [10.0, h-25.0] {
            c.block(x, y, 12.0, 12.0, solid(INK));
            c.block(x+2.0, y+2.0, 7.0, 6.0, solid(0x90ABB2));
        }}
}

fn crystal(c: &mut Canvas, x: f32, y: f32, hue: u32) {
    let d = c.cell(4.0);
    c.squares((x, y), d, solid(hue), |u, v|u.abs()<=5.0 && u.abs()+v.abs()<=8.0);
    c.squares((x, y), d, faded(INK, 0.38), |u, v|u>2.0 && u<=5.0 && u+v.abs()<=8.0);
    c.block(x-12.0, y-12.0, 6.0, 15.0, solid(PAPER));
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.15);
    s.size(436.0, 192.0);
    s.crisp();
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [33.0, 14.0, 370.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let d = c.cell(20.0);
        c.digits(&time, 185.0, mid-2.5*d+4.0, d, solid(INK));
        c.digits(&time, 185.0, mid-2.5*d, d, solid(PAPER));
    });
    s.layer("date", &date, [33.0, 136.0, 370.0, 40.0], &[], |c|label(c, &date, 185.0, 28.0, 26.0, 362.0, A));
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.15);
    s.size(344.0, 152.0);
    s.crisp();
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 109.0, 19.0, 101.0, PAPER);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("shaft{n}"), (), [x-21.0, 17.0, 42.0, 72.0], &[], |c|c.block(0.0, 0.0, 42.0, 72.0, solid(INK)));
        s.layer(&format!("tower{n}"), (), [x-18.0, 17.0, 36.0, 72.0], &[Fill {from: Side::Bottom, by}], |c| {
            for j in 0..6 {
                let y = j as f32*12.0;
                c.block(0.0, y+2.0, 36.0, 10.0, solid(hue));
                c.block(27.0, y+2.0, 9.0, 10.0, faded(INK, 0.39));
                c.block(0.0, y+2.0, 26.0, 3.0, faded(PAPER, 0.65));
            }
        });
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 111.0, 100.0, 26.0], &[], |c| {
            label(c, &used[n], 50.0, 19.0, 18.0, 96.0, PAPER);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.larger(1.15);
    s.size(184.0, 140.0);
    s.crisp();
    let low = i.battery.percent<20 && !i.battery.charging;
    let color = if low { LOW } else { A };
    let state = if i.battery.charging {"Charging"} else {"Battery"};
    let value = i.charge();
    s.layer("case", (), [0.0, 0.0, 184.0, 140.0], &[], |c| { panel(c, 184.0, 140.0);
        crystal(c, 42.0, 68.0, INK);
    });
    s.layer("gem", low, [17.0, 32.0, 50.0, 72.0], &[Fill {from: Side::Bottom, by: Level::Battery}], |c|crystal(c, 25.0, 36.0, color));
    s.layer("charge", (&value, state, low), [61.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}

pub const SKIN: Skin = Skin {
    ink: PAPER, soft: 0xC0DCE3, accent: A, on_accent: INK, edge: (INK, 0.0),
    title: font(w!("Bahnschrift"), 20.0, 700),
    body: font(w!("Bahnschrift"), 20.0, 400),
    number: font(w!("Consolas"), 60.0, 700),
    ground, mark, life, calm: (0.83, 0.46),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    // Stepped corners keep the outline crisp even on the short Daily line.
    c.block(x + 5.0, y, w - 10.0, h + 4.0, solid(INK));
    c.block(x, y + 5.0, w, h - 6.0, solid(INK));
    c.block(x + 4.0, y + 4.0, w - 8.0, h - 8.0, solid(EDGE));
    c.block(x + 8.0, y + 9.0, w - 16.0, h - 18.0, solid(0x253E4D));
    c.block(x + 6.0, y + 4.0, w - 12.0, 3.0, solid(0xFFCE89));
    for u in [x + 6.0, x + w - 16.0] {
        for v in [y + 5.0, y + h - 15.0] {
            c.block(u, v, 10.0, 10.0, solid(INK));
            c.block(u + 2.0, v + 2.0, 6.0, 5.0, solid(0xA4BBC1));
        }
    }
    // Copper-bound turf blocks with exposed ore.
    for j in 0..((w - 36.0) / 8.0) as usize {
        let u = x + 18.0 + 8.0 * j as f32;
        let v = y + h - 13.0;
        c.block(u, v, 8.0, 9.0, solid(0x6C4341));
        c.block(u, v, 8.0, 3.0 + (j % 3) as f32, solid(0x4ABD78));
        c.block(u, v, 8.0, 1.5, solid(0xAEF591));
        let ore = if j % 7 == 1 { A } else { EDGE };
        c.block(u + 3.0, v + 6.0, 3.0, 2.0, solid(ore));
    }
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    let (x, y) = (at.0 - r, at.1 - r);
    if full {
        c.plate(x, y, 2.0 * r, 2.0 * r, 0.0, solid(k.accent));
        if r > 7.0 {
            super::skin::tick(c, at, r, k.on_accent);
        }
    } else {
        c.frame(x, y, 2.0 * r, 2.0 * r, 0.0, 2.0, solid(k.soft));
    }
    if full {
        c.block(x, y, r * 2.0, 2.0, solid(PAPER));
        c.block(x, y + r * 2.0 - 2.0, r * 2.0, 2.0, faded(INK, 0.32));
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // Offset the motion so nearby cards do not move in lockstep.
    let phase = (h * 0.013 + w * 0.019).fract();
    s.layer("ore", (), [w * 0.43 - 14.0, -13.0, 28.0, 32.0],
        &[Bob { by: (0.0, 3.0), seconds: 5.0, phase: (phase + 0.4).fract() }], |c| {
            c.squares((14.0, 16.0), 3.0, solid(INK), |u, v| u.abs() <= 4.0 && u.abs() + v.abs() <= 5.0);
            c.squares((14.0, 16.0), 3.0, solid(A), |u, v| u.abs() <= 3.0 && u.abs() + v.abs() <= 4.0);
            c.block(8.0, 10.0, 4.0, 7.0, solid(PAPER));
            c.block(19.0, 12.0, 4.0, 9.0, solid(0x28A99E));
        });
    s.layer("spark", (), [w * 0.5 + 3.0, -11.0, 14.0, 14.0],
        &[Breathe { low: 0.15, seconds: 3.8, phase: (phase + 0.35).fract() }], |c| {
            c.block(1.0, 6.0, 12.0, 2.0, solid(PAPER));
            c.block(6.0, 1.0, 2.0, 12.0, solid(PAPER));
        });
}
