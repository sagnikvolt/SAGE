//! Neon Drive: the lit instruments of a car at night.
use super::{prelude::*, skin};

pub const FACE: Face = Face { clock, usage, battery, places: [(0.18, 0.19), (0.452, 0.85), (0.655, 0.85)] };

const PINK: u32 = 0xFF4FC3;
const CYAN: u32 = 0x35E6FF;
const NIGHT: u32 = 0x12041F;

fn light(rgb: u32) -> u32 {
    mix(rgb, 0xFFFFFF, 0.55)
}

/// Glass over the dark, with a lit tube around it.
fn glass(c: &mut Canvas, w: f32, h: f32, r: f32, rgb: u32) {
    let m = 26.0;
    c.frame(m, m, w - 2.0 * m, h - 2.0 * m, r, 3.0, solid(light(rgb)));
    c.halo(rgb, 9.0, 0.9);
    c.halo(rgb, 26.0, 0.55);
    let mut inside = c.another();
    inside.plate(m + 3.0, m + 3.0, w - 2.0 * m - 6.0, h - 2.0 * m - 6.0, r - 3.0, Paint { top: 0x2A0B45, bottom: NIGHT, alpha: 0.80 });
    c.lay(&inside);
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(560.0, 246.0);
    let (time, date) = (i.time(), i.date(w!("ddd d MMM")).to_uppercase());
    s.layer("glass", (), [-26.0, -26.0, 612.0, 298.0], &[], |c| glass(c, 612.0, 298.0, 34.0, PINK));
    let digits = Font { italic: true, tracking: 2.0, ..font(w!("Bahnschrift"), 172.0, 700) };
    s.layer("time", &time, [0.0, 0.0, 560.0, 200.0], &[], |c| {
        c.text(&time, &digits, 276.0, 158.0, Paint { top: 0xFFD3F0, bottom: 0xA5F3FF, alpha: 1.0 });
        c.halo(PINK, 8.0, 0.8);
        c.halo(PINK, 26.0, 0.5);
    });
    s.layer("date", &date, [0.0, 176.0, 560.0, 60.0], &[], |c| {
        let f = Font { italic: true, tracking: 8.0, ..font(w!("Bahnschrift"), 26.0, 600) };
        c.text(&date, &fit(&date, f, 460.0), 280.0, 34.0, solid(light(CYAN)));
        c.halo(CYAN, 8.0, 0.7);
    });
    s.layer("scan", (), [3.0, 3.0, 554.0, 240.0], &[Shine { seconds: 7.0, phase: 0.0 }], |c| {
        c.plate(0.0, 0.0, 554.0, 240.0, 31.0, faded(0xFFFFFF, 0.07));
    });
}

const R: f32 = 66.0;
const SPACE: f32 = 164.0;
const TUBES: [u32; 3] = [PINK, CYAN, 0xA06BFF];

/// A round instrument with its marks; the scale runs from lower left to lower right.
fn dial(c: &mut Canvas, x: f32, y: f32, rgb: u32) {
    c.arc((x, y), R, 3.0, 1.0, solid(light(rgb)), solid(light(rgb)));
    c.halo(rgb, 8.0, 0.9);
    let mut inside = c.another();
    inside.disc((x, y), R - 1.5, Paint { top: 0x2A0B45, bottom: NIGHT, alpha: 0.86 });
    c.lay(&inside);
    for n in 0..=10 {
        let a = (-135.0 + 27.0 * n as f32).to_radians();
        let from = if n % 5 == 0 { 42.0 } else { 47.0 };
        let rgb = if n > 7 && rgb != 0x52FFB0 { PINK } else { 0xE9E2FF };
        c.line((x + from * a.sin(), y - from * a.cos()), (x + 53.0 * a.sin(), y - 53.0 * a.cos()), if n % 5 == 0 { 3.4 } else { 2.0 }, solid(rgb));
    }
}

fn needle(s: &mut Stage, name: &str, x: f32, y: f32, by: Level, rgb: u32) {
    let turn = Turn { pivot: (20.0, 64.0), from: -135.0, to: 135.0, by };
    s.layer(name, rgb, [x - 20.0, y - 64.0, 40.0, 92.0], &[turn], |c| {
        c.poly(&[(17.6, 72.0), (22.4, 72.0), (21.0, 18.0), (19.0, 18.0)], solid(light(rgb)));
        c.disc((20.0, 64.0), 7.0, solid(0xF6EEFF));
        c.disc((20.0, 64.0), 3.0, solid(NIGHT));
        c.halo(rgb, 6.0, 0.9);
    });
}

fn label(c: &mut Canvas, s: &str, x: f32, y: f32) {
    let f = Font { tracking: 1.8, ..font(w!("Bahnschrift"), 17.0, 600) };
    c.text(s, &f, x, y, solid(0xFFFFFF));
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(2.0 * SPACE + 184.0, 206.0);
    let used = i.used();
    for (n, name) in ["GRAPHICS", "PROCESSOR", "MEMORY"].into_iter().enumerate() {
        s.layer(name, (), [SPACE * n as f32, 0.0, 184.0, 206.0], &[], |c| {
            dial(c, 92.0, 86.0, TUBES[n]);
            label(c, name, 92.0, 188.0);
            c.halo(NIGHT, 9.0, 0.9);
        });
    }
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let x = 92.0 + SPACE * n as f32;
        s.layer(&format!("used{n}"), &used[n], [x - 45.0, 114.0, 90.0, 28.0], &[], |c| {
            c.text(&used[n], &font(w!("Bahnschrift SemiBold Condensed"), 20.0, 600), 45.0, 20.0, solid(0xFFFFFF));
        });
        needle(s, &format!("needle{n}"), x, 86.0, by, TUBES[n]);
    }
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(184.0, 206.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    let rgb = if i.low() { 0xFF4C5E } else { 0x52FFB0 };
    s.layer("dial", (rgb, charging), [0.0, 0.0, 184.0, 206.0], &[], |c| {
        dial(c, 92.0, 86.0, rgb);
        let f = font(w!("Bahnschrift SemiBold Condensed"), 20.0, 600);
        c.text("E", &f, 60.0, 98.0, solid(PINK));
        c.text("F", &f, 124.0, 98.0, solid(rgb));
        label(c, if charging { "CHARGING" } else if i.low() { "BATTERY LOW" } else { "BATTERY" }, 92.0, 188.0);
        c.halo(NIGHT, 9.0, 0.8);
    });
    s.layer("charge", &charge, [47.0, 118.0, 90.0, 26.0], &[], |c| {
        c.text(&charge, &font(w!("Bahnschrift SemiBold Condensed"), 20.0, 600), 45.0, 20.0, solid(0xFFFFFF));
    });
    needle(s, "needle", 92.0, 86.0, Level::Battery, rgb);
}

pub const SKIN: Skin = Skin {
    ink: 0xFFFFFF, soft: 0xD9A8F0, accent: CYAN, on_accent: 0x0B1730, edge: (PINK, 0.45),
    title: Font { italic: true, tracking: 1.5, ..font(w!("Bahnschrift"), 20.0, 600) }, body: font(w!("Bahnschrift"), 20.0, 400),
    number: Font { italic: true, ..font(w!("Bahnschrift"), 60.0, 700) },
    ground: |c, [_, _, w, h], _| glass(c, w + 52.0, h + 52.0, 22.0, PINK), mark, life, calm: (0.83, 0.30),
};

fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        let mut tube = c.another();
        tube.disc(at, r * 0.86, solid(light(CYAN)));
        if r > 7.0 {
            skin::tick(&mut tube, at, r * 0.9, k.on_accent);
        }
        tube.halo(CYAN, 5.0, 0.9);
        c.lay(&tube);
    } else {
        c.arc_only(at, r - 1.2, 2.0, faded(PINK, 0.75));
    }
}

fn life(s: &mut Stage, w: f32, h: f32) {
    // A light runs along the tube
    s.layer("run", (), [-6.0, -6.0, w + 12.0, h + 12.0], &[Shine { seconds: 8.0, phase: 0.2 }], |c| {
        c.frame(6.0, 6.0, w, h, 22.0, 3.0, faded(light(PINK), 0.9));
    });
}
