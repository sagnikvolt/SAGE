//! Cosmos — orbit patch and a recessed telemetry console.
use super::prelude::*;
pub const FACE: Face  =  Face { clock, usage, battery, places: [(0.235, 0.20), (0.225, 0.46), (0.865, 0.62)] };
const INK: u32  =  0x100F39;
const PAPER: u32  =  0xFFF4D2;
const EDGE: u32  =  0x8175DD;
const A: u32  =  0x51EEE4;
const B: u32  =  0xFFBB58;
const C: u32  =  0xFF7292;
const LOW: u32  =  0xFF655D;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 26.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 26.0, Paint{top: 0x353175, bottom: 0x181445, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 26.0, 3.0, solid(EDGE));
    c.frame(13.0, 12.0, w-26.0, h-29.0, 18.0, 1.5, faded(EDGE, 0.55));
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(436.0, 192.0);
    s.crisp();
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [122.0, 14.0, 286.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let d = c.cell(15.0);
        c.digits(&time, 143.0, mid-2.5*d+4.0, d, solid(INK));
        c.digits(&time, 143.0, mid-2.5*d, d, solid(PAPER));
    });
    s.layer("date", &date, [122.0, 136.0, 286.0, 40.0], &[], |c|label(c, &date, 143.0, 28.0, 26.0, 278.0, B));
    s.layer("patch", (), [15.0, 38.0, 109.0, 109.0], &[], |c| {
        c.disc((54.0, 54.0), 50.0, solid(INK));
        c.arc((54.0, 54.0), 46.0, 2.0, 1.0, solid(B), solid(B));
        let d = c.cell(3.0);
        c.squares((54.0, 54.0), d, solid(C), |x, y| x*x+y*y<80.0);
        c.squares((54.0, 54.0), d, solid(B), |x, y| x*x+y*y<80.0 && (y==-3.0 || (y>1.0 && y<5.0 && x<4.0)));
        c.squares((54.0, 54.0), d, solid(A), |x, y|{
            let v = y+x*0.36;
            let n = x*x+v*v*10.0;
            (114.0..181.0).contains(&n) && (v>0.0 || x.abs()>8.0)});
    });
    s.layer("orbiter", (), [15.0, 38.0, 109.0, 109.0], &[Spin{pivot: (54.0, 54.0), seconds: 29.0}], |c| {
        c.disc((54.0, 8.0), 5.0, solid(PAPER));
        c.halo(B, 6.0, 0.7);
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(344.0, 152.0);
    s.crisp();
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for (n, label_text) in LABELS.iter().enumerate() {
            label(c, label_text, 64.0+108.0*n as f32, 110.0, 19.0, 101.0, PAPER);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let x = 64.0+108.0*n as f32;
        let hue = [A, B, C][n];
        s.layer(&format!("dial{n}"), (), [x-37.0, 15.0, 74.0, 74.0], &[], |c| {
            c.disc((37.0, 37.0), 34.0, solid(INK));
            c.arc((37.0, 37.0), 29.0, 4.0, 1.0, faded(hue, 0.55), solid(INK));
            for a in 0..12 {
                let angle = a as f32*std::f32::consts::TAU/12.0;
                c.disc((37.0+22.0*angle.sin(), 37.0-22.0*angle.cos()), 1.6, solid(PAPER));
            }
            c.disc((37.0, 37.0), 6.0, solid(hue));
        });
        s.layer(&format!("signal{n}"), (), [x-37.0, 15.0, 74.0, 74.0], &[Turn{pivot: (37.0, 37.0), from: -140.0, to: 140.0, by}], |c| {
            c.line((37.0, 37.0), (37.0, 8.0), 3.0, solid(hue));
            c.disc((37.0, 8.0), 5.0, solid(hue));
            c.halo(hue, 5.0, 0.65);
        });
        s.layer(&format!("value{n}"), &used[n], [x-50.0, 112.0, 100.0, 26.0], &[], |c| {
            label(c, &used[n], 50.0, 19.0, 18.0, 96.0, PAPER);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.larger(1.25);
    s.size(184.0, 140.0);
    s.crisp();
    let low = i.battery.percent<20 && !i.battery.charging;
    let color = if low { LOW } else { A };
    let state = if i.battery.charging {"Charging"} else {"Battery"};
    let value = i.charge();
    s.layer("case", (), [0.0, 0.0, 184.0, 140.0], &[], |c| { panel(c, 184.0, 140.0);
        c.plate(26.0, 29.0, 35.0, 81.0, 6.0, solid(INK));
        c.block(35.0, 22.0, 17.0, 6.0, solid(EDGE));
    });
    s.layer("cell", low, [29.0, 32.0, 29.0, 75.0], &[Fill {from: Side::Bottom, by: Level::Battery}], |c|c.shape(solid(color), |_, y|y%15.0-12.0));
    s.layer("charge", (&value, state, low), [62.0, 32.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}

pub const SKIN: Skin = Skin {
    ink: PAPER, soft: 0xD1CFFF, accent: B, on_accent: INK, edge: (INK, 0.0),
    title: font(w!("Bahnschrift"), 20.0, 600),
    body: font(w!("Segoe UI"), 20.0, 400),
    number: font(w!("Bahnschrift"), 60.0, 600),
    ground, mark, life, calm: (0.87, 0.38),
};

fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y + 4.0, w, h, 24.0, solid(INK));
    c.plate(x, y, w, h, 24.0, Paint { top: 0x353175, bottom: 0x181445, alpha: 1.0 });
    c.frame(x, y, w, h, 24.0, 3.0, solid(EDGE));
    c.frame(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 18.0, 1.5, faded(EDGE, 0.65));
    for (n, color) in [A, C, B].into_iter().enumerate() {
        c.disc((x + 27.0 + n as f32 * 10.0, y + 7.0), 2.8, solid(color));
    }
    // A band of stardust follows the lower orbit.
    for n in 0..46 {
        let t = (n as f32 * 0.618 + h * 0.013).fract();
        let u = x + 24.0 + t * (w - 48.0);
        let v = y + h - 7.0 - (n as f32 * 1.6).sin() * 4.0;
        let color = [PAPER, B, C, A][n % 4];
        if n % 11 == 0 {
            c.line((u - 4.0, v), (u + 4.0, v), 1.3, solid(color));
            c.line((u, v - 4.0), (u, v + 4.0), 1.3, solid(color));
        } else {
            c.disc((u, v), 0.9, faded(color, 0.8));
        }
    }
    c.haze(0x965BFF, |u, v| {
        let d = (u - x - w * 0.49).hypot((v - y) * 1.7);
        0.4 * (1.0 - d / 76.0).max(0.0).powi(2)
    });
    c.halo(INK, 9.0, 0.55);
}

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    c.disc(at, r, solid(A));
    c.disc(at, r - 1.8, solid(if full { k.accent } else { INK }));
    if full && r > 7.0 {
        super::skin::tick(c, at, r, k.on_accent);
    }
}

fn life(s: &mut Stage, w: f32, _: f32) {
    // A tiny moon travels around a ringed planet.
    let x = w * 0.49;
    s.layer("planet", (), [x - 21.0, -14.0, 42.0, 34.0], &[], |c| {
        c.disc((21.0, 17.0), 13.0, solid(INK));
        c.disc((21.0, 17.0), 11.0, Paint { top: C, bottom: B, alpha: 1.0 });
        c.line((2.0, 22.0), (40.0, 12.0), 3.0, solid(A));
    });
    s.layer("satellite", (), [x - 22.0, -19.0, 44.0, 44.0], &[Spin { pivot: (22.0, 22.0), seconds: 24.0 }], |c| {
        c.disc((22.0 + 16.0 * w.sin(), 22.0 + 16.0 * w.cos()), 3.1, solid(PAPER));
    });
}
