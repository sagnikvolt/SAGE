//! Midnight Pursuit, a backlit stereo with twin tuning knobs.
use super::prelude::*;
pub const FACE: Face = Face { clock, usage, battery, places: [(0.27, 0.171), (0.215, 0.745), (0.836, 0.775)] };
const INK: u32 = 0x080F20;
const PAPER: u32 = 0xE4FCFF;
const EDGE: u32 = 0x517599;
const A: u32 = 0x41F6FB;
const B: u32 = 0xF957AB;
const C: u32 = 0xFFD15C;
const LOW: u32 = 0xFF635D;
const LEVELS: [Level;3] = [Level::Graphics, Level::Processor, Level::Memory];
const LABELS: [&str;3] = ["Graphics", "Processor", "Memory"];

fn label(c: &mut Canvas, text: &str, x: f32, y: f32, size: f32, max: f32, color: u32) {
    let f = fit(text, font(w!("Bahnschrift SemiBold"), size, 600), max);
    c.text(text, &f, x, y, solid(color));
}

fn panel(c: &mut Canvas, w: f32, h: f32) {
    c.plate(3.0, 6.0, w-6.0, h-7.0, 13.0, solid(INK));
    c.plate(4.0, 3.0, w-8.0, h-11.0, 13.0, Paint{top: 0x202846, bottom: 0x11162D, alpha: 1.0});
    c.frame(5.0, 4.0, w-10.0, h-13.0, 13.0, 3.0, solid(EDGE));
    c.frame(11.0, 10.0, w-22.0, h-25.0, 8.0, 2.0, solid(INK));
}

fn clock(s: &mut Stage, i: &Info) {
    s.larger(1.2);
    s.size(436.0, 192.0);
    s.layer("body", (), [0.0, 0.0, 436.0, 192.0], &[], |c| {panel(c, 436.0, 192.0);
        for x in [37.0, 399.0] {
            c.disc((x, 78.0), 24.0, solid(INK));
            c.disc((x, 78.0), 20.0, solid(EDGE));
            c.disc((x, 78.0), 17.0, solid(INK));
            c.line((x+6.0, 72.0), (x+13.0, 65.0), 3.0, solid(B));
        }
    });
    let time = i.time();
    let date = i.date(w!("dddd, d MMMM"));
    s.layer("time", (&time, date.is_empty()), [68.0, 14.0, 300.0, 158.0], &[], |c| {
        let mid = if date.is_empty() {82.0}else{62.0};
        let f = fit(&time, font(w!("Consolas"), 121.0, 600), 300.0);
        c.text(&time, &f, 150.0, mid+f.size*0.35, solid(A));
    });
    if !date.is_empty() {
        s.layer("dialline", (), [26.0, 134.0, 384.0, 2.0], &[], |c|c.block(0.0, 0.0, 384.0, 2.0, solid(B)));
    }
    s.layer("date", &date, [68.0, 136.0, 300.0, 40.0], &[], |c|label(c, &date, 150.0, 28.0, 26.0, 292.0, PAPER));
}

fn usage(s: &mut Stage, i: &Info) {
    s.larger(1.2);
    s.size(344.0, 152.0);
    let used = i.used();
    s.layer("base", (), [0.0, 0.0, 344.0, 152.0], &[], |c| {
        panel(c, 344.0, 152.0);
        for (n, text) in LABELS.iter().enumerate() {
            let f = fit(text, font(w!("Bahnschrift SemiBold"), 20.0, 600), 96.0);
            c.text_at(text, &f, 22.0, 42.0+n as f32*41.0, solid(PAPER), 0.0);
        }
    });
    for (n, by) in LEVELS.into_iter().enumerate() {
        let y = 35.0+41.0*n as f32;
        let hue = [A, B, C][n];
        for lit in [false, true] {
            let fill = [Fill {from: Side::Left, by}];
            s.layer(&format!("segments{n}{lit}"), (), [120.0, y-11.0, 116.0, 22.0], if lit{&fill}else{&[]}, |c| {
                for j in 0..13 {
                    let x = j as f32*9.0;
                    c.plate(x, 1.0, 7.0, 20.0, 2.0, if lit{solid(hue)}else{faded(hue, 0.19)});
                }
            });
        }
        s.layer(&format!("value{n}"), &used[n], [239.0, y-15.0, 88.0, 30.0], &[], |c| {
            let f = fit(&used[n], font(w!("Bahnschrift SemiBold"), 19.0, 600), 84.0);
            c.text_at(&used[n], &f, 84.0, 22.0, solid(PAPER), 1.0);
        });
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.larger(1.2);
    s.size(184.0, 140.0);
    let low = i.battery.percent<20 && !i.battery.charging;
    let color = if low { LOW } else { A };
    let state = if i.battery.charging {"Charging"} else {"Battery"};
    let value = i.charge();
    s.layer("case", (), [0.0, 0.0, 184.0, 140.0], &[], |c| { panel(c, 184.0, 140.0);
        c.block(19.0, 102.0, 146.0, 18.0, solid(INK));
    });
    s.layer("lightbar", low, [21.0, 104.0, 142.0, 14.0], &[Fill {from: Side::Left, by: Level::Battery}], |c| {
        for n in 0..12 {
            c.block(n as f32*12.0, 0.0, 10.0, 14.0, solid(color));
        }});
    s.layer("charge", (&value, state, low), [35.0, 19.0, 114.0, 78.0], &[], |c| {
        label(c, state, 57.0, 22.0, 21.0, 106.0, PAPER);
        label(c, &value, 57.0, 67.0, 43.0, 104.0, if low {LOW} else {PAPER});
    });
}
