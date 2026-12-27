//! What a widget is made of: its ground, ink, letters and marks. Every wallpaper has a skin of its own, and there are
//! seven more that take their colours from the wallpaper. The widgets in `more.rs` are drawn with any of them.
use super::prelude::*;
use crate::clock;

/// Room around the ground for its shadow or glow.
pub const ROOM: f32 = 26.0;

#[derive(Clone, Copy)]
pub struct Skin {
    /// Words and numbers.
    pub ink: u32,
    /// Less important words. Still readable.
    pub soft: u32,
    /// Marks, bars and today.
    pub accent: u32,
    /// Words on the accent.
    pub on_accent: u32,
    /// A dark or light edge behind the words, where the ground alone is not enough. Its strength, 0 to 1.
    pub edge: (u32, f32),
    pub title: Font,
    pub body: Font,
    pub number: Font,
    /// Draws the ground with its corner at x, y and this width and height. The canvas is `ROOM` larger on every side.
    pub ground: fn(&mut Canvas, [f32; 4], &Skin),
    /// A small round thing with this middle and radius: empty, or full. For tasks, glasses, rounds and months.
    pub mark: fn(&mut Canvas, (f32, f32), f32, bool, &Skin),
    /// Up to two small things that move on or around the ground, as layers of their own.
    pub life: fn(&mut Stage, f32, f32),
    /// Where on the screen, as fractions, the picture is calm enough for more widgets.
    pub calm: (f32, f32),
}

pub fn no_life(_: &mut Stage, _: f32, _: f32) {}

/// A ring, or a disc with a tick.
pub fn round_mark(c: &mut Canvas, at: (f32, f32), r: f32, full: bool, k: &Skin) {
    if full {
        c.disc(at, r, solid(k.accent));
        if r > 7.0 {
            tick(c, at, r, k.on_accent);
        }
    } else {
        c.arc_only(at, r - 1.0, 1.8, faded(k.ink, 0.55));
    }
}

pub fn tick(c: &mut Canvas, (x, y): (f32, f32), r: f32, rgb: u32) {
    c.line((x - r * 0.42, y + r * 0.04), (x - r * 0.10, y + r * 0.36), r * 0.24, solid(rgb));
    c.line((x - r * 0.10, y + r * 0.36), (x + r * 0.46, y - r * 0.32), r * 0.24, solid(rgb));
}

pub fn square_mark(c: &mut Canvas, (x, y): (f32, f32), r: f32, full: bool, k: &Skin) {
    let (r, corner) = (r * 0.92, r * 0.30);
    if full {
        c.plate(x - r, y - r, 2.0 * r, 2.0 * r, corner, solid(k.accent));
        if r > 7.0 {
            tick(c, (x, y), r, k.on_accent);
        }
    } else {
        c.frame(x - r, y - r, 2.0 * r, 2.0 * r, corner, 1.8, faded(k.ink, 0.55));
    }
}

impl Font {
    pub fn at(self, size: f32) -> Font {
        Font { size, ..self }
    }
}

/// The skins for every wallpaper. 0 is the wallpaper's own.
pub const STYLES: [&str; 8] = ["Made for this one", "Glass", "Paper", "Neon", "Clear", "Candy", "Pocket", "Midnight"];

const UI: windows::core::PCWSTR = w!("Segoe UI Semibold");
const THIN: windows::core::PCWSTR = w!("Segoe UI Light");

/// A start for a new set.
#[allow(dead_code)]
pub const PLAIN: Skin = Skin {
    ink: 0xFFFFFF, soft: 0xD5DCE8, accent: 0xFFD27A, on_accent: 0x201A10, edge: (0x05070C, 0.0),
    title: font(UI, 20.0, 600), body: font(w!("Segoe UI"), 20.0, 400), number: font(THIN, 60.0, 300),
    ground: glass, mark: round_mark, life: no_life, calm: (0.84, 0.45),
};

/// One of the seven, in a colour of the wallpaper or of the user.
pub fn common(style: usize, rgb: u32) -> Skin {
    // Strong enough on dark ground
    let accent = (0..10).fold(rgb, |c, _| if light(c) < 0.42 { mix(c, 0xFFFFFF, 0.1) } else { c });
    let base = Skin {
        ink: 0xFFFFFF, soft: mix(accent, 0xFFFFFF, 0.62), accent, on_accent: mix(accent, 0x05070C, 0.88), edge: (0x05070C, 0.0),
        title: font(UI, 20.0, 600), body: font(w!("Segoe UI"), 20.0, 400), number: font(THIN, 60.0, 300),
        ground: glass, mark: round_mark, life: no_life, calm: (0.84, 0.45),
    };
    let deep = mix(accent, 0x10131C, 0.80);
    match style {
        1 => base,
        2 => Skin {
            ink: 0x2E2A33, soft: 0x6D6470, accent: ripe(mix(accent, 0x4A2338, 0.25)), on_accent: 0xFFFDF8,
            title: font(w!("Georgia"), 20.0, 700), body: font(w!("Georgia"), 20.0, 400), number: font(w!("Georgia"), 60.0, 400),
            ground: paper, mark: square_mark, ..base
        },
        3 => Skin {
            soft: mix(accent, 0xFFFFFF, 0.45), edge: (accent, 0.55), title: Font { tracking: 1.5, ..font(w!("Bahnschrift"), 20.0, 600) },
            body: font(w!("Bahnschrift"), 20.0, 400), number: font(w!("Bahnschrift"), 60.0, 600), ground: neon, ..base
        },
        4 => Skin { edge: (0x05070C, 0.85), ground: clear, ..base },
        5 => Skin {
            ink: mix(accent, 0x2A1C3C, 0.86), soft: mix(accent, 0x3A2A50, 0.68), accent: ripe(mix(accent, 0xF0568C, 0.25)), on_accent: 0xFFFFFF,
            title: font(w!("Segoe UI Black"), 20.0, 900), body: font(UI, 20.0, 600), number: font(w!("Segoe UI Black"), 60.0, 900),
            ground: candy, ..base
        },
        6 => Skin {
            ink: 0x1E2A1C, soft: 0x3E4F38, accent: 0x1E2A1C, on_accent: 0xC6D4A4,
            title: font(w!("Consolas"), 20.0, 700), body: font(w!("Consolas"), 20.0, 700), number: font(w!("Consolas"), 60.0, 700),
            ground: pocket, mark: square_mark, ..base
        },
        _ => Skin { soft: mix(deep, 0xFFFFFF, 0.70), ground: midnight, number: font(UI, 60.0, 600), ..base },
    }
}

/// Dark enough to be read on light ground, and for white on it.
fn ripe(rgb: u32) -> u32 {
    (0..16).fold(rgb, |c, _| if light(c) > 0.43 { mix(c, 0x000000, 0.06) } else { c })
}

pub fn light(rgb: u32) -> f32 {
    let c = |shift: u32| (rgb >> shift & 255) as f32 / 255.0;
    0.30 * c(16) + 0.59 * c(8) + 0.11 * c(0)
}

fn glass(c: &mut Canvas, [x, y, w, h]: [f32; 4], k: &Skin) {
    let tint = |t: f32| mix(k.accent, 0x0D1018, t);
    c.plate(x, y, w, h, 22.0, Paint { top: tint(0.66), bottom: tint(0.86), alpha: 0.66 });
    // Light from above catches the edge
    c.frame(x, y, w, h, 22.0, 1.4, faded(0xFFFFFF, 0.30));
    let mut gleam = c.another();
    gleam.plate(x + 1.4, y + 1.4, w - 2.8, h - 2.8, 20.6, solid(0xFFFFFF));
    gleam.mask(|_, py| 0.15 * (1.0 - (py - y) / (h * 0.55)).clamp(0.0, 1.0).powi(2));
    c.lay(&gleam);
    c.halo(0x05070C, 16.0, 0.55);
}

fn paper(c: &mut Canvas, [x, y, w, h]: [f32; 4], k: &Skin) {
    c.plate(x, y, w, h, 5.0, Paint { top: 0xFFFDF7, bottom: mix(0xF3EADB, k.accent, 0.05), alpha: 0.98 });
    c.block(x, y, w, 7.0, faded(k.accent, 0.85));
    let mut grain = c.another();
    grain.haze(0x8A7A66, |px, py| 0.055 * ((px * 1.7).sin() * (py * 2.3).cos() + (px * 0.31 + py * 0.47).sin()).max(0.0));
    grain.mask(|px, py| if px > x && px < x + w && py > y + 7.0 && py < y + h { 1.0 } else { 0.0 });
    c.lay(&grain);
    c.halo(0x0A080C, 14.0, 0.55);
}

fn neon(c: &mut Canvas, [x, y, w, h]: [f32; 4], k: &Skin) {
    c.frame(x, y, w, h, 20.0, 2.6, solid(mix(k.accent, 0xFFFFFF, 0.5)));
    c.halo(k.accent, 8.0, 0.85);
    c.halo(k.accent, 20.0, 0.45);
    let mut inside = c.another();
    inside.plate(x + 2.6, y + 2.6, w - 5.2, h - 5.2, 17.4, Paint { top: mix(k.accent, 0x0A0714, 0.86), bottom: 0x08060F, alpha: 0.86 });
    c.lay(&inside);
}

fn clear(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    // Only a breath of shade
    c.haze(0x05070C, |px, py| {
        let d = ((px - x - w / 2.0) / (w * 0.56)).powi(4) + ((py - y - h / 2.0) / (h * 0.56)).powi(4);
        0.36 * (1.0 - d).clamp(0.0, 1.0)
    });
}

fn candy(c: &mut Canvas, [x, y, w, h]: [f32; 4], k: &Skin) {
    let pale = mix(k.accent, 0xFFFFFF, 0.78);
    c.plate(x, y + 6.0, w, h - 2.0, 30.0, solid(mix(k.accent, 0xFFFFFF, 0.25)));
    c.plate(x, y, w, h - 4.0, 30.0, Paint { top: 0xFFFFFF, bottom: pale, alpha: 1.0 });
    c.halo(0x1A0F24, 14.0, 0.40);
}

fn pocket(c: &mut Canvas, [x, y, w, h]: [f32; 4], _: &Skin) {
    c.plate(x, y, w, h, 16.0, Paint { top: 0x4A4E56, bottom: 0x2B2E35, alpha: 1.0 });
    c.frame(x, y, w, h, 16.0, 1.5, faded(0xFFFFFF, 0.28));
    c.plate(x + 9.0, y + 9.0, w - 18.0, h - 18.0, 8.0, Paint { top: 0xC9D7A8, bottom: 0xB4C492, alpha: 1.0 });
    let mut lines = c.another();
    lines.haze(0x5C6B4A, |px, py| if px > x + 9.0 && px < x + w - 9.0 && py > y + 9.0 && py < y + h - 9.0 { 0.05 + 0.05 * (py * 2.1).sin() } else { 0.0 });
    c.lay(&lines);
    c.halo(0x05070C, 14.0, 0.6);
}

fn midnight(c: &mut Canvas, [x, y, w, h]: [f32; 4], k: &Skin) {
    let deep = |t: f32| mix(k.accent, 0x0B0D14, t);
    c.plate(x, y, w, h, 18.0, Paint { top: deep(0.86), bottom: deep(0.94), alpha: 0.96 });
    c.plate(x + 7.0, y + 20.0, 3.5, h - 40.0, 1.75, solid(k.accent)); // beside the words
    c.halo(0x000000, 16.0, 0.6);
}

/// Breaks a text into lines of this width. Long words are cut.
pub fn wrap(text: &str, f: &Font, most: f32, lines: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    'all: for part in text.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let longer = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if clock::width(&longer, f) <= most {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            for ch in word.chars() {
                line.push(ch);
                if clock::width(&line, f) > most {
                    line.pop();
                    out.push(std::mem::replace(&mut line, ch.to_string()));
                }
            }
            if out.len() > lines {
                break 'all;
            }
        }
        out.push(line);
        if out.len() > lines {
            break;
        }
    }
    if out.len() > lines {
        out.truncate(lines);
        if let Some(last) = out.last_mut() {
            while !last.is_empty() && clock::width(&format!("{last}…"), f) > most {
                last.pop();
            }
            last.push('…');
        }
    }
    out
}

/// One line that ends in "…" if it would be wider than this.
pub fn short(text: &str, f: &Font, most: f32) -> String {
    wrap(&text.replace('\n', " "), f, most, 1).pop().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines() {
        for f in crate::widgets::SKINS.iter().map(|k| k.body.at(21.0)) {
            for text in ["Buy flowers for Sunday Idea: a small shelf by the window", "one two  three", "Averylongwordthatdoesnotfitanywhereonasinglelineatall and then more"] {
                for most in [150.0, 220.0, 296.0] {
                    let rows = wrap(text, &f, most, 20);
                    assert!(rows.iter().all(|r| clock::width(r, &f) <= most));
                    // No line had room for the next word
                    for pair in rows.windows(2) {
                        let next = pair[1].split(' ').next().unwrap();
                        assert!(clock::width(&format!("{} {next}", pair[0]), &f) > most, "{pair:?}");
                    }
                }
            }
        }
    }

    /// Widths stay the same however many threads measure and paint.
    #[test]
    fn steady_widths() {
        fn all() -> Vec<f32> {
            let fonts = crate::widgets::SKINS.iter().flat_map(|k| [k.title.at(24.0), k.body.at(21.0), k.number.at(92.0)]);
            fonts.flat_map(|f| ["Buy flowers for Sunday", "small shelf by", "Idea: a", "17:24"].map(|w| clock::width(w, &f))).collect()
        }
        let first = all();
        let wrong: usize = std::thread::scope(|s| {
            let jobs: Vec<_> = (0..4).map(|_| s.spawn(|| (0..12).map(|_| {
                all().iter().zip(&first).filter(|(a, b)| a != b).inspect(|(a, b)| eprintln!("{a} for {b}")).count()
            }).sum::<usize>())).collect();
            jobs.into_iter().map(|j| j.join().unwrap()).sum()
        });
        assert_eq!(wrong, 0);
    }
}
