//! Night Train: the departure board of a small station. Its letters turn over when the minute changes.
use super::prelude::*;

pub const FACE: Face = Face { clock, usage, battery, places: [(0.70, 0.205), (0.652, 0.425), (0.812, 0.425)] };

const CREAM: u32 = 0xFFEBCB;
const AMBER: u32 = 0xFFB95E;
const BRASS: u32 = 0xC79658;

/// A hanging cabinet with a brass edge.
fn cabinet(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32) {
    c.plate(x, y, w, h, 14.0, Paint { top: 0x2B2440, bottom: 0x17122A, alpha: 0.96 });
    c.frame(x, y, w, h, 14.0, 2.5, Paint { top: 0xE9BE80, bottom: 0x7E5A3C, alpha: 1.0 });
    c.frame(x + 6.0, y + 6.0, w - 12.0, h - 12.0, 9.0, 1.0, faded(BRASS, 0.35));
    c.halo(0x07051A, 16.0, 0.75);
}

/// One letter on its two halves.
fn flap(c: &mut Canvas, w: f32, h: f32, letter: &str, size: f32, rgb: u32) {
    c.plate(1.0, 1.0, w - 2.0, h - 2.0, 7.0, Paint { top: 0x4B4164, bottom: 0x2C2444, alpha: 1.0 });
    c.plate(1.0, 1.0, w - 2.0, h / 2.0, 7.0, faded(0x0C0820, 0.42));
    c.text(letter, &font(w!("Bahnschrift SemiBold Condensed"), size, 600), w / 2.0, h / 2.0 + size * 0.35, solid(rgb));
    c.block(0.0, h / 2.0 - 1.0, w, 2.0, faded(0x0B0719, 0.9));
    c.block(2.0, h / 2.0 + 1.0, w - 4.0, 1.0, faded(0xFFFFFF, 0.13));
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(560.0, 272.0);
    s.layer("rods", (), [90.0, -60.0, 380.0, 90.0], &[], |c| {
        for x in [6.0, 368.0] {
            c.block(x, 0.0, 5.0, 80.0, Paint { top: 0x7E5A3C, bottom: BRASS, alpha: 1.0 });
        }
    });
    let date = i.date(w!("dddd d MMMM")).to_uppercase();
    s.layer("board", (), [-20.0, 0.0, 600.0, 292.0], &[], |c| cabinet(c, 20.0, 8.0, 560.0, 256.0));
    let hour = format!("{:>2}", i.hour());
    let letters: Vec<char> = hour.chars().chain(i.minute().chars()).collect();
    for (n, letter) in letters.into_iter().enumerate() {
        let x = 34.0 + n as f32 * 118.0 + if n > 1 { 32.0 } else { 0.0 };
        s.layer(&format!("letter{n}"), letter, [x, 34.0, 108.0, 146.0], &[Flip], |c| {
            flap(c, 108.0, 146.0, letter.encode_utf8(&mut [0; 4]).trim(), 148.0, CREAM);
        });
    }
    s.layer("dots", (), [262.0, 60.0, 36.0, 94.0], &[Breathe { low: 0.45, seconds: 2.4, phase: 0.0 }], |c| {
        for y in [28.0, 66.0] {
            c.disc((18.0, y), 7.0, solid(AMBER));
        }
        c.halo(AMBER, 10.0, 0.7);
    });
    s.layer("day", &date, [34.0, 196.0, 492.0, 46.0], &[Flip], |c| {
        c.plate(0.0, 0.0, 492.0, 46.0, 7.0, solid(0x352C4F));
        let f = Font { tracking: 4.0, ..font(w!("Bahnschrift SemiBold Condensed"), 31.0, 600) };
        c.text(&date, &fit(&date, f, 460.0), 246.0, 34.0, solid(AMBER));
    });
    // Lamplight that wanders over the board
    s.layer("light", (), [0.0, 8.0, 560.0, 256.0], &[Shine { seconds: 14.0, phase: 0.3 }], |c| {
        c.plate(0.0, 0.0, 560.0, 256.0, 14.0, faded(0xFFFFFF, 0.05));
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(368.0, 172.0);
    s.layer("board", (), [-20.0, -14.0, 408.0, 206.0], &[], |c| {
        for x in [60.0, 340.0] {
            c.block(x, 0.0, 4.0, 24.0, solid(BRASS));
        }
        cabinet(c, 20.0, 18.0, 368.0, 164.0);
        for (n, name) in ["GRAPHICS", "PROCESSOR", "MEMORY"].into_iter().enumerate() {
            let y = 36.0 + n as f32 * 44.0;
            c.plate(36.0, y, 336.0, 38.0, 6.0, solid(0x352C4F));
            let f = Font { tracking: 1.6, ..font(w!("Bahnschrift SemiBold Condensed"), 22.0, 600) };
            c.text_at(name, &f, 48.0, y + 27.0, solid(CREAM), 0.0);
            lamps(c, 156.0, y + 19.0, faded(CREAM, 0.16));
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        s.layer(&format!("lit{n}"), (), [130.0, 22.0 + n as f32 * 44.0, 130.0, 38.0], &[Fill { from: Side::Left, by }], |c| {
            lamps(c, 6.0, 19.0, solid(AMBER));
            c.halo(AMBER, 7.0, 0.6);
        });
        let used = i.used()[n].clone();
        s.layer(&format!("used{n}"), &used, [262.0, 22.0 + n as f32 * 44.0, 88.0, 38.0], &[], |c| {
            c.text_at(&used, &font(w!("Bahnschrift SemiBold Condensed"), 22.0, 600), 80.0, 27.0, solid(CREAM), 1.0);
        });
    }
}

/// Ten round lamps in a row.
fn lamps(c: &mut Canvas, x: f32, y: f32, paint: Paint) {
    c.shape(paint, |px, py| {
        let n = ((px - x) / 12.0).floor().clamp(0.0, 9.0);
        (px - x - (n + 0.5) * 12.0).hypot(py - y) - 4.2
    });
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(178.0, 172.0);
    let sway = Sway { pivot: (109.0, 12.0), degrees: 1.6, seconds: 7.0, phase: 0.0 };
    let (charge, charging) = (i.charge(), i.battery.charging);
    // A ticket on a nail
    s.layer("ticket", (&charge, charging), [-20.0, -12.0, 218.0, 210.0], &[sway], |c| {
        let hole = |x: f32, y: f32| {
            let paper = (x - 109.0).abs().max((y - 104.0).abs() * 71.0 / 86.0) - 71.0;
            let bites = ((x - 109.0).abs() - 71.0).hypot((y - 18.0).rem_euclid(14.333) - 7.166) - 4.0;
            paper.max(-bites).max(8.0 - (x - 109.0).hypot(y - 34.0))
        };
        c.shape(Paint { top: 0xFFF0D2, bottom: 0xEBCB9C, alpha: 1.0 }, hole);
        const INK: u32 = 0x4A2F4C;
        c.frame(48.0, 50.0, 122.0, 128.0, 4.0, 1.5, faded(INK, 0.55));
        c.text("BATTERY", &Font { tracking: 2.5, ..font(w!("Bahnschrift SemiBold Condensed"), 19.0, 600) }, 109.0, 74.0, solid(INK));
        c.text(&charge, &font(w!("Bahnschrift SemiBold Condensed"), 52.0, 600), 109.0, 124.0, solid(0xA8443C));
        c.text(if charging { "CHARGING" } else if i.low() { "BATTERY LOW" } else { "ADMIT ONE" }, &Font { tracking: 1.5, ..font(w!("Bahnschrift SemiBold Condensed"), 15.0, 600) }, 109.0, 170.0, solid(INK));
        c.plate(60.0, 134.0, 98.0, 14.0, 3.0, faded(INK, 0.22));
        c.halo(0x07051A, 13.0, 0.7);
    });
    s.layer("line", i.low(), [40.0, 122.0, 98.0, 14.0], &[Sway { pivot: (49.0, -122.0), degrees: 1.6, seconds: 7.0, phase: 0.0 }, Fill { from: Side::Left, by: Level::Battery }], |c| {
        c.plate(0.0, 0.0, 98.0, 14.0, 3.0, solid(if i.low() { 0xE5301F } else { 0xA8443C }));
    });
    s.layer("nail", (), [79.0, 12.0, 20.0, 20.0], &[], |c| {
        c.disc((10.0, 10.0), 5.0, solid(BRASS));
        c.disc((8.5, 8.5), 1.8, solid(0xFFE6B8));
    });
}
