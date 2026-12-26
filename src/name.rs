//! The name built into the scenery. It comes from the `name=` line of the settings file.
//! The shaders get a picture of how far each point is from the edge of the letters, so each scene can
//! carve them, light them or bend light through them.
use crate::clock::{font, solid, Canvas};
use windows::core::{w, PCWSTR};

/// Height of the picture. The letters fill the middle half.
pub const HEIGHT: usize = 128;

/// The name as somebody would sign it: "by Name".
pub fn signature(name: &str) -> Option<(usize, Vec<u8>)> {
    let mut letters = name.trim().chars();
    let first = letters.next()?;
    let rest: String = letters.collect();
    let rest = if name.to_uppercase() == name { rest.to_lowercase() } else { rest };
    draw(&format!("by {first}{rest}"), w!("Segoe Print"))
}

/// The name in heavy letters.
pub fn picture(name: &str) -> Option<(usize, Vec<u8>)> {
    draw(name, w!("Segoe UI Black"))
}

/// The same letters one by one, each in the middle of its own cell.
pub fn letters_apart(name: &str) -> Option<(usize, Vec<u8>)> {
    const CELL: usize = 160;
    let name: Vec<char> = name.trim().chars().collect();
    let width = name.len() * CELL;
    let mut out = vec![0; width * HEIGHT];
    for (i, letter) in name.iter().enumerate() {
        let Some((w, px)) = picture(&letter.to_string()) else { continue };
        let (used, skip) = (w.min(CELL), w.saturating_sub(CELL) / 2);
        let left = i * CELL + (CELL - used) / 2;
        for y in 0..HEIGHT {
            out[y * width + left..][..used].copy_from_slice(&px[y * w + skip..][..used]);
        }
    }
    (width > 0).then_some((width, out))
}

/// Width and distances: 128 is the edge, 255 is deep inside and 0 is half a letter height outside.
fn draw(name: &str, face: PCWSTR) -> Option<(usize, Vec<u8>)> {
    let name: String = name.trim().chars().take(20).collect();
    if name.is_empty() {
        return None;
    }
    // Drawn at twice the size for accurate edges
    let (h, margin) = (HEIGHT * 2, HEIGHT / 2);
    let room = name.chars().count() * 190 + 2 * margin;
    let mut c = Canvas::new(room as f32, h as f32, 1.0).ok()?;
    let mut f = font(face, 183.0, 900);
    f.tracking = 14.0;
    c.text(&name, &f, room as f32 / 2.0, (h * 3 / 4) as f32, solid(0xFFFFFF));
    let ink = |x: usize, y: usize| c.image.px[y * room + x][3] > 127;
    let used = |x: &usize| (0..h).any(|y| ink(*x, y));
    let (first, last) = ((0..room).find(used)?, (0..room).rfind(used)?);
    let w = (last + 1 - first + 2 * margin) & !1;
    let inside: Vec<bool> = (0..w * h)
        .map(|i| (i % w + first).checked_sub(margin).is_some_and(|x| x < room && ink(x, i / w)))
        .collect();
    let (to_ink, to_gap) = (distances(&inside, w, h, true), distances(&inside, w, h, false));
    let out = (0..w / 2 * HEIGHT)
        .map(|i| {
            let at = i / (w / 2) * 2 * w + i % (w / 2) * 2;
            let d = to_ink[at] - to_gap[at];
            (127.5 - d / h as f32 * 255.0).round().clamp(0.0, 255.0) as u8
        })
        .collect();
    Some((w / 2, out))
}

/// How far every point is from the nearest one that is `wanted`, up to a limit.
fn distances(inside: &[bool], w: usize, h: usize, wanted: bool) -> Vec<f32> {
    const FAR: usize = HEIGHT;
    // First straight up and down, then sideways
    let mut column = vec![FAR; w * h];
    for x in 0..w {
        let mut run = FAR;
        for y in (0..h).chain((0..h).rev()) {
            run = if inside[y * w + x] == wanted { 0 } else { (run + 1).min(FAR) };
            column[y * w + x] = column[y * w + x].min(run);
        }
    }
    (0..w * h)
        .map(|i| {
            let (x, row) = (i % w, i / w * w);
            let near = x.saturating_sub(FAR / 2)..(x + FAR / 2 + 1).min(w);
            let best = near.map(|o| column[row + o].pow(2) + o.abs_diff(x).pow(2)).min().unwrap_or(0);
            (best as f32).sqrt()
        })
        .collect()
}
