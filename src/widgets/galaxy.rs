//! Galaxy: two planets carry the time around a quiet system of orbits.
use super::prelude::*;

pub const FACE: Face = Face { clock, usage, battery, places: [(0.175, 0.29), (0.80, 0.80), (0.835, 0.185)] };

const STAR: u32 = 0xFFE7C2;
const INK: u32 = 0xF6F1FF;
const BLUE: u32 = 0x9AA8FF;
const DEEP: u32 = 0x05040F;

/// A round body, lit from the upper left.
fn planet(c: &mut Canvas, x: f32, y: f32, r: f32, light: u32, dark: u32) {
    c.disc((x, y), r, solid(dark));
    let mut day = c.another();
    day.disc((x, y), r - 0.4, solid(light));
    day.mask(|px, py| 1.0 - (((px - x + r * 0.45).hypot(py - y + r * 0.5) - r * 0.35) / (r * 1.0)).clamp(0.0, 1.0));
    c.lay(&day);
    c.halo(light, r * 0.9, 0.7);
}

fn thin(size: f32) -> Font {
    font(w!("Segoe UI Light"), size, 300)
}

fn clock(s: &mut Stage, i: &Info) {
    s.size(430.0, 430.0);
    s.layer("orbits", (), [0.0, 0.0, 430.0, 430.0], &[], |c| {
        c.haze(DEEP, |x, y| 0.62 * (1.0 - ((x - 215.0).hypot(y - 215.0) - 120.0) / 90.0).clamp(0.0, 1.0));
        c.arc((215.0, 215.0), 196.0, 1.6, 1.0, faded(BLUE, 0.65), faded(BLUE, 0.0));
        c.arc((215.0, 215.0), 164.0, 1.4, 1.0, faded(STAR, 0.45), faded(STAR, 0.0));
        for n in 0..12 {
            let a = n as f32 * std::f32::consts::TAU / 12.0;
            let r = if n % 3 == 0 { 3.0 } else { 1.7 };
            c.disc((215.0 + 196.0 * a.sin(), 215.0 - 196.0 * a.cos()), r, faded(INK, 0.95));
        }
    });
    // One lap an hour outside, one in twelve hours inside
    s.layer("minute", (), [180.0, -16.0, 70.0, 70.0], &[Turn { pivot: (35.0, 231.0), from: 0.0, to: 360.0, by: Level::Minute }], |c| {
        planet(c, 35.0, 35.0, 12.5, 0xBFD0FF, 0x3E4A9A);
    });
    s.layer("hour", (), [180.0, 16.0, 70.0, 70.0], &[Turn { pivot: (35.0, 199.0), from: 0.0, to: 360.0, by: Level::Hour }], |c| {
        c.shape(faded(STAR, 0.9), |x, y| {
            let (u, v) = ((x - 35.0) * 0.94 + (y - 35.0) * 0.34, (y - 35.0) * 0.94 - (x - 35.0) * 0.34);
            ((u / 20.0).hypot(v / 6.0) - 1.0).abs() * 6.0 - 1.1
        });
        planet(c, 35.0, 35.0, 10.5, 0xFFDDB0, 0x9A5A62);
    });
    let (time, date) = (i.time(), i.date(w!("dddd")));
    let day = i.date(w!("d MMMM"));
    s.layer("words", (&time, &date, &day), [45.0, 90.0, 340.0, 250.0], &[], |c| {
        c.text(&time, &fit(&time, thin(116.0), 282.0), 170.0, 148.0, Paint { top: 0xFFFFFF, bottom: 0xD9D6FF, alpha: 1.0 });
        let f = Font { tracking: 1.5, ..font(w!("Segoe UI"), 24.0, 400) };
        c.text(&date, &fit(&date, f, 230.0), 170.0, 188.0, solid(STAR));
        c.text(&day, &fit(&day, f, 200.0), 170.0, 219.0, solid(INK));
        c.halo(DEEP, 12.0, 0.9);
    });
}

fn usage(s: &mut Stage, i: &Info) {
    s.size(460.0, 200.0);
    let used = i.used();
    let bodies = [(0xBFD0FF, 0x3E4A9A), (0xFFC3E4, 0x8A3A74), (0xFFE1B4, 0x9A5A3C)];
    s.layer("system", (), [0.0, 0.0, 460.0, 200.0], &[], |c| {
        c.haze(DEEP, |x, y| 0.6 * ((x.min(460.0 - x) / 40.0).min(1.0) * (y.min(200.0 - y) / 40.0).min(1.0)).max(0.0));
        let mut rings = c.another();
        for (n, r) in [58.0, 92.0, 126.0].into_iter().enumerate() {
            rings.arc((140.0, 164.0), r, 1.8, 1.0, faded(bodies[n].0, 0.55), solid(0));
        }
        rings.mask(|_, y| if y < 164.0 { 1.0 } else { 0.0 });
        c.lay(&rings);
        let mut sun = c.another();
        sun.disc((140.0, 164.0), 15.0, solid(STAR));
        sun.halo(0xFFC98A, 13.0, 0.9);
        c.lay(&sun);
        for n in 0..3 {
            c.disc((294.0, 54.0 + n as f32 * 46.0), 5.5, solid(bodies[2 - n].0));
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let r = [126.0, 92.0, 58.0][n];
        let body = bodies[2 - n];
        s.layer(&format!("planet{n}"), (), [115.0, 139.0 - r, 50.0, 50.0], &[Turn { pivot: (25.0, 25.0 + r), from: -90.0, to: 90.0, by }], |c| {
            planet(c, 25.0, 25.0, 10.0, body.0, body.1);
        });
        s.layer(&format!("used{n}"), &used[n], [300.0, 36.0 + n as f32 * 46.0, 160.0, 46.0], &[], |c| {
            c.text_at(["Graphics", "Processor", "Memory"][n], &font(w!("Segoe UI Semibold"), 19.0, 600), 10.0, 22.0, solid(INK), 0.0);
            c.text_at(&used[n], &font(w!("Segoe UI"), 16.0, 400), 10.0, 42.0, solid(body.0), 0.0);
            c.halo(DEEP, 6.0, 0.8);
        });
    }
}

/// A star with four long points.
fn spark(x: f32, y: f32, r: f32) -> f32 {
    ((x / r).abs().sqrt() + (y / r).abs().sqrt() - 1.0) * r * 0.42
}

fn battery(s: &mut Stage, i: &Info) {
    s.size(230.0, 220.0);
    let (charge, charging) = (i.charge(), i.battery.charging);
    let low = i.low();
    let rgb = if low { 0xFF8E70 } else { STAR };
    s.layer("glow", low, [25.0, -20.0, 180.0, 180.0], &[Fade { low: 0.15, high: 1.0, by: Level::Battery }, Breathe { low: 0.75, seconds: 5.0, phase: 0.0 }], |c| {
        c.haze(rgb, |x, y| 0.8 * (1.0 - (x - 90.0).hypot(y - 90.0) / 88.0).max(0.0).powi(3));
        c.shape(solid(rgb), |x, y| spark(x - 90.0, y - 90.0, 66.0));
    });
    s.layer("heart", (), [25.0, -20.0, 180.0, 180.0], &[], |c| {
        c.shape(solid(0xFFFFFF), |x, y| spark(x - 90.0, y - 90.0, 38.0));
        c.disc((90.0, 90.0), 9.0, solid(0xFFFFFF));
    });
    let stars = |c: &mut Canvas, paint: Paint| (0..10).for_each(|n| {
        c.shape(paint, |x, y| spark(x - 11.0 - n as f32 * 18.0, y - 12.0, 11.0));
    });
    s.layer("stars", (), [25.0, 144.0, 184.0, 24.0], &[], |c| stars(c, faded(INK, 0.28)));
    s.layer("lit", low, [25.0, 144.0, 184.0, 24.0], &[Fill { from: Side::Left, by: Level::Battery }], |c| stars(c, solid(rgb)));
    s.layer("words", (&charge, charging), [0.0, 168.0, 230.0, 52.0], &[], |c| {
        let says = format!("{} {charge}", i.power());
        c.text(&says, &font(w!("Segoe UI Semibold"), 21.0, 600), 115.0, 28.0, solid(INK));
        c.halo(DEEP, 8.0, 0.9);
    });
}

pub const SKIN: Skin = Skin {
    ink: INK, soft: 0xB9BBE6, accent: STAR, on_accent: 0x1A1530, edge: (DEEP, 0.5),
    title: font(w!("Segoe UI Semibold"), 20.0, 600), body: font(w!("Segoe UI"), 20.0, 400), number: font(w!("Segoe UI Light"), 60.0, 300),
    ground, mark, life, calm: (0.16, 0.78),
};

/// Deep space behind a fine orbit, with a few stars.
fn ground(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 28.0, Paint { top: 0x171337, bottom: 0x090718, alpha: 0.80 });
    c.frame(x, y, w, h, 28.0, 1.4, Paint { top: BLUE, bottom: STAR, alpha: 0.50 });
    for n in 0..14 {
        let (u, v) = ((n as f32 * 0.6180).fract(), (n as f32 * 0.7549 + 0.13).fract());
        c.disc((x + 14.0 + u * (w - 28.0), y + 10.0 + v * (h - 20.0)), 0.7 + (n % 3) as f32 * 0.3, faded(INK, 0.30));
    }
    c.halo(DEEP, 16.0, 0.7);
}

/// A star that shines, or a place for one.
fn mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        c.shape(Paint { top: 0xFFFFFF, bottom: STAR, alpha: 1.0 }, |x, y| spark(x - at.0, y - at.1, r * 1.25));
        c.haze(STAR, |x, y| 0.35 * (1.0 - (x - at.0).hypot(y - at.1) / (r * 1.5)).max(0.0).powi(2));
    } else {
        c.arc_only(at, r - 1.5, 1.4, faded(k.ink, 0.45));
        c.disc(at, 1.4, faded(k.ink, 0.6));
    }
}

fn life(s: &mut Stage, w: f32, _: f32) {
    // A small planet with its moon sits on the orbit
    s.layer("planet", (), [w * 0.62 - 20.0, -20.0, 40.0, 40.0], &[], |c| planet(c, 20.0, 20.0, 10.0, 0xFFC48A, 0x6A2F4A));
    s.layer("satellite", (), [w * 0.62 - 30.0, -30.0, 60.0, 60.0], &[Spin { pivot: (30.0, 30.0), seconds: 17.0 }], |c| planet(c, 50.0, 30.0, 3.4, 0xDDE2FF, 0x3A4078));
}
