//! Sky Isles, a regatta above the clouds.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.235, 0.155), (0.225, 0.375), (0.875, 0.135)] };
const INK: u32 = 0x233A60;
const PAPER: u32 = 0xFFF7D9;
const EDGE: u32 = 0xF1B568;
const A: u32 = 0xFF885B;
const B: u32 = 0xFFD15A;
const C: u32 = 0x66E9D4;
const LOW: u32 = 0xFF6656;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 25.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 25.0, Paint{top: 0x376490, bottom: 0x254362, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 25.0, 3.0, solid(PAPER));
}

fn balloon(c: &mut Canvas, x: f32, y: f32, r: f32, hue: u32) {
    for sign in [-1.0, 1.0] {
        c.line((x+sign*r*0.6, y+r*0.65), (x+sign*r*0.19, y+r*1.41), 1.6, solid(PAPER));
    }
    c.plate(x-r*0.27, y+r*1.3, r*0.54, r*0.36, 1.0, solid(EDGE));
    c.disc((x, y), r, solid(hue));
    c.shape(faded(PAPER, 0.63), |u, v|((u-x)*2.1).hypot(v-y)-r);
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(436.0, 192.0);
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
        for n in 0..5 {
            let x = 20.0+n as f32*14.0;
            let y = 35.0-(n as f32-2.0).abs()*4.0;
            c.poly(&[(x, y), (x+12.0, y), (x+6.0, y+13.0)], solid([A, B, C][n%3]));
        }});
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [100.0, 14.0, 306.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let f = fit(&time, font(w!("Georgia"), 116.0, 600), 306.0);
        c.text(&time, &f, 153.0, mid+f.size*0.35, solid(PAPER));
    });
    s.layer("date", &date, [100.0, 136.0, 306.0, 40.0], &[], |c|label(c, &date, 153.0, 28.0, 26.0, 298.0, B));
    s.layer("flight", (), [12.0, 53.0, 82.0, 119.0], &[Bob {by: (1.0, 4.0), seconds: 7.0, phase: 0.1}], |c|balloon(c, 41.0, 43.0, 38.0, A));
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(344.0, 152.0);
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for x in [64.0, 172.0, 280.0] {
            c.block(x-1.0, 21.0, 2.0, 66.0, faded(PAPER, 0.33));
            for y in [22.0, 42.0, 62.0, 82.0] {
                c.block(x-6.0, y, 12.0, 2.0, solid(PAPER));
            }}
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 111.0, 19.0, 101.0, PAPER);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("flight{n}"), (), [x-23.0, 52.0, 46.0, 43.0], &[Slide {to: (0.0, -40.0), by}], |c|balloon(c, 23.0, 16.0, 15.0, hue));
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 113.0, 100.0, 26.0], &[], |c| {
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
        c.line((19.0, 107.0), (19.0, 34.0), 3.0, solid(PAPER));
        c.disc((19.0, 33.0), 4.0, solid(B));
        c.poly(&[(21.0, 38.0), (68.0, 52.0), (68.0, 65.0), (21.0, 63.0)], solid(INK));
    });
    s.layer("sock", low, [21.0, 38.0, 47.0, 27.0], &[Fill {from: Side::Left, by: Level::Battery}], |c| {
        c.poly(&[(0.0, 0.0), (47.0, 14.0), (47.0, 27.0), (0.0, 25.0)], solid(color));
        for x in [10.0, 29.0] {
            c.poly(&[(x, x*0.3), (x+7.0, x*0.3+2.0), (x+7.0, 25.0+x*0.04), (x, 25.0+x*0.04)], solid(PAPER));
        }
    });
    s.layer("charge", (&value, state, low), [64.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}

pub const SKIN: Skin = Skin {
    ink: PAPER, soft: 0xD2EDFF, accent: B, on_accent: INK, edge: (INK, 0.0),
    title: font(w!("Georgia"), 20.0, 700),
    body: font(w!("Segoe UI"), 20.0, 400),
    number: font(w!("Georgia"), 60.0, 700),
    ground, mark, life, calm: (0.41, 0.56),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y + 4.0, w, h, 23.0, solid(INK));
    c.plate(x, y, w, h, 23.0, Paint { top: 0x315B83, bottom: 0x203B5A, alpha: 1.0 });
    c.frame(x, y, w, h, 23.0, 3.0, solid(PAPER));
    for (n, hue) in [A, B, C, A].into_iter().enumerate() {
        let u = x + 23.0 + n as f32 * 13.0;
        c.poly(&[(u, y + 2.0), (u + 11.0, y + 2.0), (u + 5.5, y + 14.0)], solid(hue));
    }
    // Two banks of cloud, with warm sunlit tops.
    for j in 0..((w - 32.0) / 9.0) as usize {
        let u = x + 18.0 + j as f32 * 9.0;
        let r = 7.5 + 3.0 * (u * 0.12 + h).sin();
        let v = y + h - 3.0;
        c.disc((u, v), r, solid(if j % 3 == 1 { PAPER } else { 0xDFEBFF }));
        c.disc((u, v + 2.0), r - 1.0, solid(0x96C9ED));
        c.block(u - 5.0, v + 1.0, 10.0, 3.0, solid(0x96C9ED));
    }
    c.halo(INK, 8.0, 0.5);
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    super::skin::round_mark(c, at, r, full, k);
    c.block(at.0 - r * 0.32, at.1 + r - 0.5, r * 0.64, 2.4, solid(if full { B } else { k.soft }));
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // Offset the motion so nearby cards do not move in lockstep.
    let phase = (h * 0.013 + w * 0.019).fract();
    s.layer("aerostat", (), [-16.0, h * 0.52 - 19.0, 32.0, 40.0],
        &[Bob { by: (1.0, 7.0), seconds: 8.0, phase: (phase + 0.4).fract() }], |c| {
            balloon(c, 16.0, 15.0, 13.0, A);
        });
    s.layer("cloud", (), [w * 0.54, h - 16.0, 40.0, 20.0],
        &[Bob { by: (12.0, 0.0), seconds: 13.0, phase: (phase + 0.3).fract() }], |c| {
            for (x, r) in [(8.0, 6.0), (19.0, 9.0), (30.0, 6.0)] {
                c.disc((x, 15.0 - r * 0.5), r, solid(PAPER));
            }
        });
}
