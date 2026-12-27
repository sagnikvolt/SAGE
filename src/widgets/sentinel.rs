//! Sentinel — enamel armour and the robot's smoked visor.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.235, 0.17), (0.195, 0.41), (0.385, 0.41)] };
const INK: u32 = 0x201935;
const PAPER: u32 = 0xFFEECF;
const EDGE: u32 = 0xB18893;
const A: u32 = 0x68F3ED;
const B: u32 = 0xFFC862;
const C: u32 = 0xFF93AC;
const LOW: u32 = 0xFF6552;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 32.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 32.0, Paint{top: 0xFFF2CC, bottom: 0xD7A499, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 32.0, 3.0, solid(INK));
    c.block(10.0, h*0.54, w-20.0, 4.0, solid(EDGE));
    c.plate(17.0, 17.0, w-34.0, h-38.0, 21.0, solid(INK));
    for x in [10.0, w-10.0] {
        c.disc((x, h*0.5), 4.0, solid(INK));
        c.disc((x, h*0.5), 2.0, solid(A));
    }
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(436.0, 192.0);
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [50.0, 14.0, 336.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let f = fit(&time, font(w!("Bahnschrift SemiBold"), 131.0, 600), 336.0);
        c.text(&time, &f, 168.0, mid+f.size*0.35, solid(PAPER));
    });
    s.layer("date", &date, [50.0, 136.0, 336.0, 40.0], &[], |c|label(c, &date, 168.0, 28.0, 26.0, 328.0, A));
    s.layer("scan", (), [21.0, 21.0, 394.0, 146.0], &[Shine {seconds: 13.0, phase: 0.4}], |c|c.plate(0.0, 0.0, 394.0, 146.0, 19.0, faded(A, 0.12)));
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(344.0, 152.0);
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 96.0, 19.0, 101.0, PAPER);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("socket{n}"), (), [x-33.0, 20.0, 66.0, 58.0], &[], |c| {
            c.disc((33.0, 29.0), 28.0, solid(EDGE));
            c.disc((33.0, 29.0), 25.0, solid(INK));
            c.disc((33.0, 29.0), 21.0, faded(hue, 0.16));
            c.arc((33.0, 29.0), 21.0, 1.5, 1.0, solid(hue), solid(hue));
        });
        s.layer(&format!("lamp{n}"), (), [x-20.0, 29.0, 40.0, 40.0], &[Fill {from: Side::Bottom, by}], |c|c.disc((20.0, 20.0), 20.0, solid(hue)));
        s.layer(&format!("glow{n}"), (), [x-31.0, 18.0, 62.0, 62.0], &[Fade {low: 0.07, high: 0.9, by}], |c| {
            c.disc((31.0, 31.0), 14.0, solid(hue));
            c.halo(hue, 14.0, 0.9);
        });
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 98.0, 100.0, 26.0], &[], |c| {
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
        c.plate(27.0, 32.0, 34.0, 72.0, 4.0, solid(0x463553));
        c.block(36.0, 26.0, 16.0, 6.0, solid(EDGE));
    });
    s.layer("reactor", low, [30.0, 35.0, 28.0, 66.0], &[Fill {from: Side::Bottom, by: Level::Battery}], |c| {
        c.shape(solid(color), |x, y|(y+x*0.23).rem_euclid(11.0)-8.0);
    });
    s.layer("charge", (&value, state, low), [54.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}

pub const SKIN: Skin = Skin {
    ink: PAPER, soft: 0xDDC6D8, accent: A, on_accent: INK, edge: (INK, 0.0),
    title: font(w!("Bahnschrift"), 20.0, 600),
    body: font(w!("Segoe UI"), 20.0, 400),
    number: font(w!("Bahnschrift"), 60.0, 600),
    ground, mark, life, calm: (0.445, 0.69),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y + 4.0, w, h, 26.0, solid(INK));
    c.plate(x, y, w, h, 26.0, Paint { top: 0xFFF2CC, bottom: 0xD7A499, alpha: 1.0 });
    c.frame(x, y, w, h, 26.0, 3.0, solid(INK));
    c.plate(x + 10.0, y + 10.0, w - 20.0, h - 20.0, 17.0, solid(INK));
    for u in [x + 6.0, x + w - 6.0] {
        c.disc((u, y + h * 0.51), 4.0, solid(INK));
        c.disc((u, y + h * 0.51), 2.2, solid(A));
    }
    // Cut vents, a recessed grille and a little light reflected in the visor.
    let base = y + h - 5.0;
    for n in -4..=4 {
        let u = x + w * 0.5 + n as f32 * 7.0;
        c.line((u - 1.5, base + 2.0), (u + 1.5, base - 2.0), 3.0, solid(INK));
    }
    for u in [x + 23.0, x + w - 51.0] {
        c.plate(u, base - 3.0, 28.0, 6.0, 3.0, solid(INK));
        c.plate(u + 2.0, base - 1.5, 24.0, 3.0, 1.5, solid(B));
    }
    c.haze(A, |u, v| {
        let d = (u - x - w * 0.47).hypot((v - y - 8.0) * 2.0);
        0.36 * (1.0 - d / 64.0).max(0.0).powi(2)
    });
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    c.disc(at, r, solid(EDGE));
    c.disc(at, r - 1.8, solid(if full { k.accent } else { 0x3E3054 }));
    if full && r > 7.0 {
        super::skin::tick(c, at, r, k.on_accent);
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // Offset the motion so nearby cards do not move in lockstep.
    let phase = (h * 0.013 + w * 0.019).fract();
    s.layer("sensor", (), [w * 0.47 - 22.0, -7.0, 44.0, 22.0], &[], |c| {
        c.plate(0.0, 1.0, 44.0, 20.0, 9.0, solid(INK));
        c.plate(5.0, 6.0, 34.0, 10.0, 5.0, solid(0x38506A));
    });
    s.layer("beam", (), [w * 0.47 - 6.0, -2.0, 12.0, 12.0],
        &[Bob { by: (10.0, 0.0), seconds: 6.0, phase }], |c| {
            c.disc((6.0, 6.0), 4.5, solid(A));
            c.halo(A, 2.0, 0.75);
        });
}
