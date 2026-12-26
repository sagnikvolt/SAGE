//! Desktop clocks. The scene supplies the colours and the position, the style supplies the shape.
//! A clock is drawn once a minute into a small picture; each frame only copies that over the scene.
use crate::Settings;
use std::f32::consts::TAU;
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::Globalization::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::SystemInformation::GetLocalTime;

pub const STYLES: [&str; 15] = [
    "Nordic", "Stack", "Horizon", "Words", "Orbit", "Tide", "Frost", "Glade", "Neon", "Haiku", "Pixel", "Comic",
    "Compass", "Dusk", "Lantern",
];
/// The style designed for each scene.
const MATCH: [usize; crate::SCENES.len()] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 4,
    #[cfg(extras)]
    10, // Pixel Quest
    11, 7, 5, 9, 1, 2,
    #[cfg(extras)]
    12,
    #[cfg(extras)]
    13,
    #[cfg(extras)]
    14,
    10, // Blockbound
    8, // Midnight Pursuit
];
/// `Settings::clock`: 0 is off, 1 follows the scene, and from 2 on it is a fixed style.
pub const CHOICES: usize = STYLES.len() + 2;
pub const PLACES: [&str; 4] = ["Auto", "Left", "Center", "Right"];
pub const SIZES: [(&str, f32); 3] = [("Small", 0.75), ("Medium", 1.0), ("Large", 1.3)];

pub fn choice_name(i: usize) -> &'static str {
    match i {
        0 => "No clock",
        1 => "Match scene",
        _ => STYLES[i - 2],
    }
}

/// The style to draw, if any.
pub fn style_for(choice: usize, scene: usize) -> Option<usize> {
    match choice {
        0 => None,
        1 => Some(MATCH[scene % MATCH.len()]),
        n => Some(n - 2),
    }
}

/// How a clock should look in front of one scene.
struct Look {
    ink: u32,
    accent: u32,
    second: u32, // the other end of gradients
    halo: u32,   // soft edge that keeps the clock readable
    halo_strength: f32,
    center: (f32, f32), // a calm part of the picture, as a fraction of the screen
}

const fn look(ink: u32, accent: u32, second: u32, halo: u32, halo_strength: f32, center: (f32, f32)) -> Look {
    Look { ink, accent, second, halo, halo_strength, center }
}

const LOOKS: [Look; crate::SCENES.len()] = [
    look(0xEFFFF8, 0x7DF5C0, 0xA78BFF, 0x0B4A3A, 0.9, (0.50, 0.17)),  // Aurora
    look(0xFFF4EC, 0xFFC09A, 0xFF8FB0, 0x140A24, 0.8, (0.50, 0.45)),  // Silk
    look(0xFFF3DF, 0xFFD09A, 0xFF9A7A, 0x35123A, 0.7, (0.50, 0.19)),  // Sunset
    look(0xFFF1E4, 0xFFB56E, 0xFF7FA5, 0x05060F, 1.0, (0.50, 0.44)),  // Rainy Window
    look(0xF4EEFF, 0xFFD9A8, 0x9AA8FF, 0x05040F, 0.7, (0.17, 0.27)),  // Galaxy
    look(0xF0F4FF, 0xB4CBF5, 0x7FA3E6, 0x040814, 0.7, (0.24, 0.29)),  // Moonlit Sea
    look(0xFFFFFF, 0xFFD79A, 0xFFB08C, 0x1B1F4A, 0.8, (0.50, 0.24)),  // Snowfall
    look(0xF7FCDD, 0xE6F27A, 0x9BE08A, 0x02140E, 0.9, (0.50, 0.115)), // Fireflies
    look(0xFFEAF8, 0xFF4FC3, 0x35E6FF, 0xE0188F, 1.0, (0.19, 0.20)),  // Neon Drive
    look(0x33285A, 0xC93A78, 0x7A5BB5, 0xFFF4F6, 0.8, (0.13, 0.27)),  // Sakura
    look(0xFFFFFF, 0xFFC94D, 0xFF5D7A, 0x0A0B2C, 0.6, (0.16, 0.26)),  // Cosmos
    #[cfg(extras)]
    look(0xFFFFFF, 0xFFD34A, 0x5BE3F0, 0x17142A, 1.0, (0.44, 0.27)),  // Pixel Quest
    look(0xFFFFFF, 0xFFD23F, 0xF0503C, 0x0D0D12, 1.0, (0.50, 0.21)),  // Sheep War
    look(0xF0FFFC, 0xFFC9A8, 0x5FD8DC, 0x03283C, 0.9, (0.17, 0.20)),  // Reef
    look(0xFFF6E8, 0xFFC98A, 0xE79AA8, 0x0C0A26, 0.8, (0.70, 0.24)),  // Night Train
    look(0xFFFDF4, 0xFFD27A, 0xF4A6BC, 0x1B2B3A, 1.0, (0.13, 0.27)),  // Wanderer
    look(0xFFF1E2, 0xFFC46E, 0xFF8A78, 0x2A1440, 0.8, (0.16, 0.30)),  // Sentinel
    look(0xFFFFFF, 0xFFF0B8, 0xFFD27A, 0x1B4F92, 0.9, (0.27, 0.155)), // Sky Isles
    #[cfg(extras)]
    look(0xFFFFFF, 0xFFE35C, 0xA1ECFF, 0x082453, 1.0, (0.16, 0.27)), // Thousand Sunny
    #[cfg(extras)]
    look(0xFFF8DE, 0xFFDC89, 0xFFB287, 0x442544, 1.0, (0.46, 0.105)), // Konoha Sunset
    #[cfg(extras)]
    look(0xFFF4C0, 0xA5E8CD, 0xA6C9FE, 0x08112B, 1.0, (0.61, 0.13)), // Moonlit Forest
    look(0xFFFFEF, 0xFFD15B, 0xBAFFDA, 0x142747, 1.0, (0.18, 0.16)), // Blockbound
    look(0xECFAFF, 0xFF4671, 0x4EEAFF, 0x06091D, 1.0, (0.17, 0.15)), // Midnight Pursuit
];

// ---- drawing ----

/// Premultiplied BGRA pixels.
pub struct Image {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[u8; 4]>,
}

#[derive(Clone, Copy)]
pub struct Paint {
    top: u32,
    bottom: u32,
    alpha: f32,
}

pub fn solid(rgb: u32) -> Paint {
    Paint { top: rgb, bottom: rgb, alpha: 1.0 }
}

fn faded(rgb: u32, alpha: f32) -> Paint {
    Paint { top: rgb, bottom: rgb, alpha }
}

pub struct Font {
    face: PCWSTR,
    size: f32,
    weight: i32,
    italic: bool,
    pub tracking: f32,
}

pub fn font(face: PCWSTR, size: f32, weight: i32) -> Font {
    Font { face, size, weight, italic: false, tracking: 0.0 }
}

/// Text is drawn by GDI at this many times the size and averaged down, for smooth edges.
const SS: usize = 2;

/// A transparent canvas. All coordinates are in 1080p pixels, scaled by `unit`.
pub struct Canvas {
    pub image: Image,
    unit: f32,
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap);
            let _ = DeleteDC(self.dc);
        }
    }
}

fn dib(dc: HDC, w: usize, h: usize) -> Result<(HBITMAP, *mut u32)> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w as i32,
            biHeight: -(h as i32), // top row first
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bitmap = unsafe { CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)? };
    Ok((bitmap, bits.cast()))
}

impl Canvas {
    pub fn new(w: f32, h: f32, unit: f32) -> Result<Self> {
        let (w, h) = ((w * unit).ceil() as usize, (h * unit).ceil() as usize);
        unsafe {
            let dc = CreateCompatibleDC(None);
            let (bitmap, bits) = dib(dc, w * SS, h * SS)?;
            let old = SelectObject(dc, bitmap);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0xFFFFFF));
            SetTextAlign(dc, TA_BASELINE | TA_LEFT);
            Ok(Canvas { image: Image { w, h, px: vec![[0; 4]; w * h] }, unit, dc, bitmap, old, bits })
        }
    }

    fn blend(&mut self, x: usize, y: usize, rgb: u32, alpha: f32) {
        let p = &mut self.image.px[y * self.image.w + x];
        for (i, shift) in [0, 8, 16].into_iter().enumerate() {
            let c = (rgb >> shift & 255) as f32;
            p[i] = (c * alpha + p[i] as f32 * (1.0 - alpha)).round() as u8;
        }
        p[3] = (255.0 * alpha + p[3] as f32 * (1.0 - alpha)).round() as u8;
    }

    /// Draws one line of text centred on x, standing on a baseline.
    pub fn text(&mut self, s: &str, f: &Font, x: f32, baseline: f32, paint: Paint) {
        let k = self.unit * SS as f32;
        let wide: Vec<u16> = s.encode_utf16().collect();
        let (w, h) = (self.image.w, self.image.h);
        unsafe {
            let mut lf = LOGFONTW {
                lfHeight: -(f.size * k).round() as i32,
                lfWeight: f.weight,
                lfItalic: f.italic as u8,
                lfCharSet: DEFAULT_CHARSET,
                lfQuality: ANTIALIASED_QUALITY,
                ..Default::default()
            };
            let face = f.face.as_wide();
            lf.lfFaceName[..face.len()].copy_from_slice(face);
            let handle = CreateFontIndirectW(&lf);
            let old = SelectObject(self.dc, handle);
            let tracking = (f.tracking * k).round() as i32;
            SetTextCharacterExtra(self.dc, tracking);
            let mut size = SIZE::default();
            let _ = GetTextExtentPoint32W(self.dc, &wide, &mut size);
            let width = size.cx - tracking; // none after the last letter
            let left = x * k - width as f32 / 2.0;
            std::ptr::write_bytes(self.bits, 0, w * SS * h * SS);
            let _ = TextOutW(self.dc, left.round() as i32, (baseline * k).round() as i32, &wide);
            let _ = GdiFlush();
            SelectObject(self.dc, old);
            let _ = DeleteObject(handle);

            let mask = std::slice::from_raw_parts(self.bits, w * SS * h * SS);
            let (y0, y1) = ((baseline - f.size * 0.72) * self.unit, baseline * self.unit);
            for y in 0..h {
                let t = ((y as f32 - y0) / (y1 - y0)).clamp(0.0, 1.0);
                let rgb = mix(paint.top, paint.bottom, t);
                for x in 0..w {
                    let mut sum = 0;
                    for sy in 0..SS {
                        for sx in 0..SS {
                            sum += mask[(y * SS + sy) * w * SS + x * SS + sx] >> 8 & 255;
                        }
                    }
                    if sum > 0 {
                        self.blend(x, y, rgb, sum as f32 / (255 * SS * SS) as f32 * paint.alpha);
                    }
                }
            }
        }
    }

    /// Fills wherever `distance` (in 1080p pixels, negative inside) says so.
    fn shape(&mut self, paint: Paint, distance: impl Fn(f32, f32) -> f32) {
        for y in 0..self.image.h {
            let rgb = mix(paint.top, paint.bottom, y as f32 / self.image.h as f32);
            for x in 0..self.image.w {
                let d = distance((x as f32 + 0.5) / self.unit, (y as f32 + 0.5) / self.unit) * self.unit;
                let a = (0.5 - d).clamp(0.0, 1.0) * paint.alpha;
                if a > 0.0 {
                    self.blend(x, y, rgb, a);
                }
            }
        }
    }

    /// The size of a pixel-art square nearest to `size`, in whole screen pixels so all squares are even.
    fn cell(&self, size: f32) -> f32 {
        (size * self.unit).round().max(1.0) / self.unit
    }

    /// Fills whole squares of a pixel grid centred on `c`. `inside` gets each square's distance from it, in squares.
    fn squares(&mut self, c: (f32, f32), cell: f32, paint: Paint, inside: impl Fn(f32, f32) -> bool) {
        self.shape(paint, |x, y| {
            if inside(((x - c.0) / cell).round(), ((y - c.1) / cell).round()) { -1e3 } else { 1e3 }
        });
    }

    /// Square digits, five squares high, centred on x.
    fn digits(&mut self, time: &str, x: f32, top: f32, cell: f32, paint: Paint) {
        const DIGITS: [u16; 11] =
            [0o75557, 0o26227, 0o71747, 0o71717, 0o55711, 0o74717, 0o74757, 0o71122, 0o75757, 0o75717, 0o02020];
        let width = |ch: char| if ch == ':' { 2.0 } else { 4.0 } * cell;
        let mut left = x - (time.chars().map(width).sum::<f32>() - cell) / 2.0;
        for ch in time.chars() {
            let glyph = DIGITS[ch.to_digit(10).unwrap_or(10) as usize];
            let shift = if ch == ':' { cell } else { 0.0 }; // the dots sit in the middle column
            self.shape(paint, |x, y| {
                let (gx, gy) = ((x - left + shift) / cell, (y - top) / cell);
                let inside = gx >= 0.0 && gx < 3.0 && gy >= 0.0 && gy < 5.0;
                let on = inside && glyph >> ((4 - gy as u16) * 3 + 2 - gx as u16) & 1 != 0;
                if on { -1e3 } else { 1e3 }
            });
            left += width(ch);
        }
    }

    fn disc(&mut self, c: (f32, f32), r: f32, paint: Paint) {
        self.shape(paint, |x, y| (x - c.0).hypot(y - c.1) - r);
    }

    fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, paint: Paint) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        self.shape(paint, |x, y| {
            let t = (((x - a.0) * dx + (y - a.1) * dy) / len2).clamp(0.0, 1.0);
            (x - a.0 - t * dx).hypot(y - a.1 - t * dy) - width / 2.0
        });
    }

    /// A ring, bright from the top clockwise to `turn` (0 to 1) and faint after it.
    fn arc(&mut self, c: (f32, f32), r: f32, width: f32, turn: f32, bright: Paint, faint: Paint) {
        let angle = move |x: f32, y: f32| ((x - c.0).atan2(c.1 - y) / TAU).rem_euclid(1.0);
        let ring = move |x: f32, y: f32| ((x - c.0).hypot(y - c.1) - r).abs() - width / 2.0;
        self.shape(faint, ring);
        self.shape(bright, move |x, y| if angle(x, y) <= turn { ring(x, y) } else { 1e6 });
    }

    /// Puts a blurred copy of everything drawn so far behind it.
    fn halo(&mut self, rgb: u32, radius: f32, strength: f32) {
        let (w, h) = (self.image.w, self.image.h);
        let mut a: Vec<f32> = self.image.px.iter().map(|p| p[3] as f32 / 255.0).collect();
        let r = ((radius * self.unit / 2.0).round() as usize).max(1);
        for _ in 0..3 {
            blur(&mut a, w, h, r, true);
            blur(&mut a, w, h, r, false);
        }
        for (p, a) in self.image.px.iter_mut().zip(a) {
            let under = (a * strength).min(1.0) * (1.0 - p[3] as f32 / 255.0);
            for (i, shift) in [0, 8, 16].into_iter().enumerate() {
                p[i] = (p[i] as f32 + (rgb >> shift & 255) as f32 * under).min(255.0) as u8;
            }
            p[3] = (p[3] as f32 + 255.0 * under).min(255.0) as u8;
        }
    }
}

/// One pass of a box blur along rows or columns.
fn blur(a: &mut [f32], w: usize, h: usize, r: usize, rows: bool) {
    let (lines, len, step, stride) = if rows { (h, w, 1, w) } else { (w, h, w, 1) };
    let mut line = vec![0.0; len];
    for l in 0..lines {
        for (i, v) in line.iter_mut().enumerate() {
            *v = a[l * stride + i * step];
        }
        let mut sum: f32 = line[..r.min(len)].iter().sum();
        for i in 0..len {
            if i + r < len {
                sum += line[i + r];
            }
            if i > r {
                sum -= line[i - r - 1];
            }
            a[l * stride + i * step] = sum.max(0.0) / (2 * r + 1) as f32;
        }
    }
}

fn mix(a: u32, b: u32, t: f32) -> u32 {
    [0, 8, 16].into_iter().fold(0, |out, shift| {
        let (x, y) = ((a >> shift & 255) as f32, (b >> shift & 255) as f32);
        out | ((x + (y - x) * t).round() as u32) << shift
    })
}

// ---- telling the time ----

pub struct Now {
    time: SYSTEMTIME,
    h24: bool,
    date: bool,
}

impl Now {
    pub fn get(s: &Settings) -> Self {
        Now { time: unsafe { GetLocalTime() }, h24: s.h24, date: s.date }
    }

    /// Changes whenever a clock needs drawing again.
    pub fn stamp(&self) -> u32 {
        let t = &self.time;
        ((t.wMonth as u32 * 31 + t.wDay as u32) * 1440 + t.wHour as u32 * 60 + t.wMinute as u32) << 2
            | (self.h24 as u32) << 1
            | self.date as u32
    }

    fn minute(&self) -> usize {
        self.time.wMinute as usize
    }

    fn hour(&self) -> usize {
        let h = self.time.wHour as usize;
        if self.h24 { h } else { (h + 11) % 12 + 1 }
    }

    fn hour_text(&self) -> String {
        if self.h24 { format!("{:02}", self.hour()) } else { self.hour().to_string() }
    }

    fn digits(&self, separator: &str) -> String {
        format!("{}{separator}{:02}", self.hour_text(), self.minute())
    }

    /// The date in the user's own language, or nothing if it is switched off.
    fn date(&self, format: PCWSTR) -> String {
        if !self.date {
            return String::new();
        }
        let mut out = [0u16; 80];
        let n = unsafe { GetDateFormatEx(None, ENUM_DATE_FORMATS_FLAGS(0), Some(&self.time), format, Some(&mut out), None) };
        String::from_utf16_lossy(&out[..(n as usize).saturating_sub(1)])
    }
}

/// Whether this PC is set to a 24-hour clock.
pub fn system_h24() -> bool {
    let mut out = [0u16; 4];
    unsafe { GetLocaleInfoEx(None, LOCALE_ITIME, Some(&mut out)) > 0 && out[0] == b'1' as u16 }
}

fn number(n: usize) -> String {
    const ONES: [&str; 20] = [
        "", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
        "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    ];
    match n {
        0..=19 => ONES[n].into(),
        20 => "twenty".into(),
        _ => format!("twenty-{}", ONES[n - 20]),
    }
}

/// "twenty past", "nine"
fn in_words(hour: usize, minute: usize) -> (String, String) {
    let name = |h: usize| number((h + 11) % 12 + 1);
    match minute {
        0 => (name(hour), "o\u{2019}clock".into()),
        15 => ("quarter past".into(), name(hour)),
        30 => ("half past".into(), name(hour)),
        45 => ("quarter to".into(), name(hour + 1)),
        m if m < 30 => (format!("{} past", number(m)), name(hour)),
        m => (format!("{} to", number(60 - m)), name(hour + 1)),
    }
}

fn kanji(n: usize) -> String {
    const ONES: [&str; 10] = ["", "一", "二", "三", "四", "五", "六", "七", "八", "九"];
    match n {
        0 => "零".into(),
        1..=9 => ONES[n].into(),
        _ => format!("{}十{}", if n < 20 { "" } else { ONES[n / 10] }, ONES[n % 10]),
    }
}

// ---- the styles ----

/// The height, in 1080p pixels, that a preview card should show of each style.
pub fn preview_height(style: usize) -> f32 {
    [400.0, 500.0, 390.0, 490.0, 440.0, 370.0, 460.0, 330.0, 400.0, 510.0, 380.0, 370.0, 330.0, 340.0, 420.0][style]
}

pub fn render(style: usize, scene: usize, now: &Now, unit: f32) -> Result<Image> {
    let l = &LOOKS[scene % LOOKS.len()];
    let day = now.date(w!("dddd, d MMMM"));
    let short = now.date(w!("ddd d MMM")).to_uppercase();
    let mut canvas = match style {
        // Nordic: large, thin and airy
        0 => {
            let mut c = Canvas::new(700.0, 290.0, unit)?;
            c.text(&now.digits(":"), &font(w!("Segoe UI Light"), 176.0, 300), 350.0, 176.0, solid(l.ink));
            let f = Font { tracking: 7.0, ..font(w!("Segoe UI Semibold"), 22.0, 600) };
            c.text(&day.to_uppercase(), &f, 350.0, 232.0, solid(l.accent));
            c.halo(l.halo, 16.0, 0.9 * l.halo_strength);
            c
        }
        // Stack: heavy hours over minutes, like a poster
        1 => {
            let mut c = Canvas::new(400.0, 480.0, unit)?;
            let f = font(w!("Bahnschrift"), 214.0, 700);
            c.text(&format!("{:02}", now.hour()), &f, 200.0, 200.0, solid(l.ink));
            let paint = Paint { top: l.accent, bottom: l.second, alpha: 1.0 };
            c.text(&format!("{:02}", now.minute()), &f, 200.0, 372.0, paint);
            let f = Font { tracking: 5.0, ..font(w!("Bahnschrift"), 23.0, 600) };
            c.text(&short, &f, 200.0, 424.0, solid(l.ink));
            c.halo(l.halo, 20.0, 0.65 * l.halo_strength);
            c
        }
        // Horizon: old-style book numerals over a fine rule
        2 => {
            let mut c = Canvas::new(680.0, 290.0, unit)?;
            c.text(&now.digits(":"), &font(w!("Georgia"), 150.0, 400), 340.0, 156.0, solid(l.ink));
            c.line((200.0, 200.0), (480.0, 200.0), 1.6, faded(l.accent, 0.9));
            let f = Font { italic: true, tracking: 0.8, ..font(w!("Georgia"), 28.0, 400) };
            c.text(&day, &f, 340.0, 242.0, solid(l.accent));
            c.halo(l.halo, 16.0, 0.7 * l.halo_strength);
            c
        }
        // Words: the time as you would say it
        3 => {
            let mut c = Canvas::new(860.0, 350.0, unit)?;
            let (first, last) = in_words(now.time.wHour as usize, now.minute());
            let small = Font { italic: true, ..font(w!("Georgia"), 40.0, 400) };
            let large = Font { italic: true, ..font(w!("Georgia"), 96.0, 400) };
            c.text("it\u{2019}s", &small, 430.0, 70.0, faded(l.ink, 0.85));
            c.text(&first, &large, 430.0, 160.0, solid(l.ink));
            c.text(&last, &large, 430.0, 256.0, solid(l.accent));
            c.text(&day, &Font { size: 25.0, ..small }, 430.0, 310.0, faded(l.ink, 0.85));
            c.halo(l.halo, 24.0, 1.1 * l.halo_strength);
            c
        }
        // Orbit: the hour and the minute as two planets
        4 => {
            let mut c = Canvas::new(430.0, 430.0, unit)?;
            let o = (215.0, 215.0);
            let minute = now.minute() as f32 / 60.0;
            let hour = (now.time.wHour % 12) as f32 / 12.0 + minute / 12.0;
            let at = |turn: f32, r: f32| (o.0 + r * (turn * TAU).sin(), o.1 - r * (turn * TAU).cos());
            c.arc(o, 170.0, 2.4, minute, solid(l.second), faded(l.ink, 0.26));
            c.arc(o, 124.0, 2.4, hour, solid(l.accent), faded(l.ink, 0.26));
            for i in 0..12 {
                c.disc(at(i as f32 / 12.0, 191.0), if i % 3 == 0 { 2.8 } else { 1.6 }, faded(l.ink, 0.75));
            }
            c.disc(at(minute, 170.0), 9.0, solid(l.second));
            c.disc(at(hour, 124.0), 13.0, solid(l.accent));
            let up = if now.date { 0.0 } else { 9.0 };
            c.text(&now.digits(":"), &font(w!("Segoe UI Light"), 66.0, 300), 215.0, 230.0 + up, solid(l.ink));
            let f = Font { tracking: 3.0, ..font(w!("Segoe UI Semibold"), 15.0, 600) };
            c.text(&short, &f, 215.0, 262.0, faded(l.ink, 0.85));
            c.halo(l.halo, 12.0, 0.9 * l.halo_strength);
            c
        }
        // Tide: widely spaced classical numerals between two lines
        5 => {
            let mut c = Canvas::new(640.0, 280.0, unit)?;
            c.line((130.0, 44.0), (510.0, 44.0), 1.4, faded(l.accent, 0.7));
            let f = Font { tracking: 12.0, ..font(w!("Palatino Linotype"), 118.0, 400) };
            c.text(&now.digits(" "), &f, 320.0, 152.0, solid(l.ink));
            c.line((130.0, 184.0), (510.0, 184.0), 1.4, faded(l.accent, 0.7));
            let f = Font { tracking: 6.0, ..font(w!("Palatino Linotype"), 23.0, 400) };
            c.text(&day.to_uppercase(), &f, 320.0, 226.0, solid(l.accent));
            c.halo(l.halo, 16.0, 0.8 * l.halo_strength);
            c
        }
        // Frost: a quiet dial with two hands
        6 => {
            let mut c = Canvas::new(400.0, 450.0, unit)?;
            let o = (200.0, 194.0);
            let minute = now.minute() as f32 / 60.0;
            let hour = (now.time.wHour % 12) as f32 / 12.0 + minute / 12.0;
            let at = |turn: f32, r: f32| (o.0 + r * (turn * TAU).sin(), o.1 - r * (turn * TAU).cos());
            c.disc(o, 164.0, faded(l.halo, 0.26));
            for i in 0..12 {
                let turn = i as f32 / 12.0;
                let (len, width) = if i % 3 == 0 { (26.0, 5.5) } else { (13.0, 3.0) };
                c.line(at(turn, 152.0 - len), at(turn, 152.0), width, faded(l.ink, if i % 3 == 0 { 1.0 } else { 0.7 }));
            }
            c.line(at(hour + 0.5, 16.0), at(hour, 80.0), 9.0, solid(l.ink));
            c.line(at(minute + 0.5, 20.0), at(minute, 124.0), 5.5, solid(l.ink));
            c.disc(o, 9.0, solid(l.accent));
            let f = Font { tracking: 0.5, ..font(w!("Segoe UI Semibold"), 24.0, 600) };
            c.text(&day, &f, 200.0, 402.0, solid(l.ink));
            c.halo(l.halo, 12.0, 0.7 * l.halo_strength);
            c
        }
        // Glade: flowing storybook lettering
        7 => {
            let mut c = Canvas::new(600.0, 280.0, unit)?;
            c.text(&now.digits(":"), &font(w!("Gabriola"), 176.0, 400), 300.0, 140.0, solid(l.ink));
            c.text(&day, &font(w!("Gabriola"), 44.0, 400), 300.0, 222.0, solid(l.accent));
            c.halo(l.second, 18.0, 0.35);
            c.halo(l.halo, 12.0, 0.8 * l.halo_strength);
            c
        }
        // Neon: a slanted, glowing tube sign
        8 => {
            let mut c = Canvas::new(660.0, 330.0, unit)?;
            let f = Font { italic: true, tracking: 3.0, ..font(w!("Bahnschrift SemiBold Condensed"), 208.0, 600) };
            let paint = Paint { top: mix(l.accent, 0xFFFFFF, 0.42), bottom: mix(l.second, 0xFFFFFF, 0.30), alpha: 1.0 };
            c.text(&now.digits(":"), &f, 330.0, 204.0, paint);
            let f = Font { italic: true, tracking: 9.0, ..font(w!("Bahnschrift"), 25.0, 600) };
            c.text(&short, &f, 330.0, 258.0, solid(mix(l.second, 0xFFFFFF, 0.25)));
            c.halo(l.accent, 9.0, 0.75);
            c.halo(l.accent, 44.0, 0.75);
            c
        }
        // Pixel: square digits with a hard shadow
        10 => {
            let mut c = Canvas::new(560.0, 270.0, unit)?;
            let (time, cell) = (now.digits(":"), c.cell(24.0));
            c.digits(&time, 280.0 + cell / 2.0, 40.0 + cell / 2.0, cell, solid(l.halo));
            c.digits(&time, 280.0, 40.0, cell, Paint { top: l.ink, bottom: l.accent, alpha: 1.0 });
            let f = Font { tracking: 4.0, ..font(w!("Consolas"), 27.0, 700) };
            c.text(&short, &f, 283.0, 217.0, solid(l.halo));
            c.text(&short, &f, 280.0, 214.0, solid(l.ink));
            c.halo(l.halo, 3.0, l.halo_strength);
            c
        }
        // Comic: fat white digits with a black outline
        11 => {
            let mut c = Canvas::new(700.0, 290.0, unit)?;
            c.text(&now.digits(":"), &font(w!("Segoe UI Black"), 164.0, 900), 350.0, 170.0, solid(l.ink));
            c.text(&day, &font(w!("Segoe UI Black"), 30.0, 900), 350.0, 228.0, solid(l.accent));
            c.halo(l.halo, 7.0, 9.0); // strong enough to become a solid line
            c
        }
        // Compass: a ship's compass whose needles are the hands of a clock
        12 => {
            const INK: u32 = 0x2A1A2E;
            let mut c = Canvas::new(560.0, 220.0, unit)?;
            let (at, p) = ((104.0, 110.0), c.cell(4.0));
            for (r, paint) in [(23.0, INK), (21.6, 0xE0A63C), (18.4, 0x8A5426), (17.4, 0xFFF3D2)] {
                c.squares(at, p, solid(paint), |x, y| x.hypot(y) < r);
            }
            c.squares(at, p, solid(0xFFE08A), |x, y| (18.4..21.6).contains(&x.hypot(y)) && x + y < -20.0);
            c.squares(at, p, solid(0xEBD3A0), |x, y| x.abs() + y.abs() < 9.0 || x.abs().min(y.abs()) * 4.0 + x.abs().max(y.abs()) < 14.0);
            c.squares(at, p, solid(INK), |x, y| x.abs().min(y.abs()) < 1.0 && (14.5..17.0).contains(&x.hypot(y)));
            let minute = now.minute() as f32 / 60.0;
            let turn = (now.time.wHour as f32 % 12.0 + minute) / 12.0;
            for (turn, length, width, rgb) in [(turn, 10.0, 2.4, INK), (minute, 15.0, 1.7, 0xD8432F)] {
                let (sin, cos) = (turn * TAU).sin_cos();
                c.squares(at, p, solid(rgb), |x, y| {
                    let along = x * sin - y * cos;
                    along > -3.0 && along < length && (x * cos + y * sin).abs() < width * (1.0 - 0.45 * along.max(0.0) / length)
                });
            }
            c.squares(at, p, solid(0xE0A63C), |x, y| x.hypot(y) < 1.5);
            let (time, cell) = (now.digits(":"), c.cell(18.0));
            let x = 378.0;
            c.digits(&time, x + cell / 3.0, 44.0 + cell / 3.0, cell, solid(l.halo));
            c.digits(&time, x, 44.0, cell, Paint { top: l.ink, bottom: l.accent, alpha: 1.0 });
            let f = Font { tracking: 3.0, ..font(w!("Consolas"), 26.0, 700) };
            c.text(&short, &f, x + 2.0, 178.0, solid(l.halo));
            c.text(&short, &f, x, 176.0, solid(l.ink));
            c.halo(l.halo, 3.0, l.halo_strength);
            c
        }
        // Dusk: the time in front of a sun going down in stripes
        13 => {
            let mut c = Canvas::new(520.0, 224.0, unit)?;
            let (at, p) = ((260.0, 150.0), c.cell(5.0));
            c.squares(at, p, Paint { top: 0xFFC65C, bottom: 0xE8503C, alpha: 1.0 }, |x, y| {
                x.hypot(y) < 26.5 && y <= 0.0 && !(y > -14.0 && y.rem_euclid(4.0) < 1.0)
            });
            c.squares(at, p, solid(l.accent), |x, y| y == 2.0 && x.abs() < 46.0 || y == 4.0 && x.abs() < 30.0 && x.rem_euclid(9.0) > 1.0);
            let (time, cell) = (now.digits(":"), c.cell(20.0));
            c.digits(&time, 260.0 + cell / 3.0, 42.0 + cell / 3.0, cell, solid(l.halo));
            c.digits(&time, 260.0, 42.0, cell, solid(l.ink));
            let f = Font { tracking: 4.0, ..font(w!("Consolas"), 25.0, 700) };
            c.text(&short, &f, 262.0, 206.0, solid(l.halo));
            c.text(&short, &f, 260.0, 204.0, solid(l.ink));
            c.halo(l.halo, 3.0, l.halo_strength);
            c
        }
        // Lantern: hours over minutes on a glowing paper lantern
        14 => {
            const INK: u32 = 0x3A1A22;
            let mut c = Canvas::new(300.0, 340.0, unit)?;
            let (at, p) = ((150.0, 150.0), c.cell(5.0));
            let body = |x: f32, y: f32| (x / 20.0).abs().powf(2.6) + (y / 21.0).abs().powf(2.6);
            c.squares(at, p, solid(INK), |x, y| {
                body(x, y) < 1.16 || x.abs() < 1.0 && (-29.0..29.0).contains(&y) || x.abs() < 11.0 && (19.0..24.0).contains(&y.abs())
            });
            c.squares(at, p, Paint { top: 0xFFB347, bottom: 0xFF9A3C, alpha: 1.0 }, |x, y| body(x, y) < 1.0);
            c.squares(at, p, solid(0xFFD877), |x, y| body(x * 1.18, y * 1.12) < 1.0);
            c.squares(at, p, solid(0xFFEDB0), |x, y| body(x * 1.45, y * 1.3) < 1.0);
            c.squares(at, p, faded(0xC9622E, 0.35), |x, y| body(x, y) < 1.0 && y.rem_euclid(6.0) == 3.0);
            c.squares(at, p, solid(0xB23A32), |x, y| x.abs() < 10.0 && (20.0..23.0).contains(&y.abs()));
            c.squares(at, p, solid(0xD8503C), |x, y| x.abs() < 2.0 && (25.0..29.0).contains(&y));
            let cell = c.cell(14.0);
            c.digits(&now.hour_text(), 150.0, 76.0, cell, solid(INK));
            c.digits(&format!("{:02}", now.minute()), 150.0, 158.0, cell, solid(0xA62E2A));
            let f = Font { tracking: 3.0, ..font(w!("Consolas"), 24.0, 700) };
            c.text(&short, &f, 152.0, 326.0, solid(l.halo));
            c.text(&short, &f, 150.0, 324.0, solid(l.ink));
            c.halo(0xE08A34, 22.0, 0.55);
            c
        }
        // Haiku: the time in Japanese numerals, written downwards from right to left
        _ => {
            let mut c = Canvas::new(330.0, 500.0, unit)?;
            let f = font(w!("Yu Mincho"), 64.0, 400);
            let mut column = |s: String, x: f32, top: f32, paint: Paint| {
                for (i, ch) in s.chars().enumerate() {
                    c.text(&ch.to_string(), &f, x, top + i as f32 * 70.0, paint);
                }
            };
            let hour = format!("{}時", kanji(now.hour()));
            let below = 78.0 + hour.chars().count() as f32 * 70.0;
            column(hour, 218.0, 92.0, solid(l.ink));
            column(format!("{}分", kanji(now.minute())), 124.0, 126.0, solid(l.accent));
            c.text(&now.digits(":"), &font(w!("Georgia"), 27.0, 400), 218.0, below, faded(l.ink, 0.9));
            c.text(&now.date(w!("d MMM")), &font(w!("Georgia"), 19.0, 400), 218.0, below + 28.0, faded(l.ink, 0.8));
            c.halo(l.halo, 22.0, 0.75 * l.halo_strength);
            c
        }
    };
    let empty = Image { w: 0, h: 0, px: Vec::new() };
    Ok(std::mem::replace(&mut canvas.image, empty))
}

// ---- placing it on the screen ----

/// What the clock looks like depends on this alone; the same key means the same picture.
pub type Key = (usize, usize, usize, usize, u32);

pub fn key(s: &Settings) -> Key {
    (s.clock, s.scene, s.clock_place, s.clock_size, Now::get(s).stamp())
}

/// Draws the clock for a picture of this size, and says where its top left corner goes.
pub fn place(s: &Settings, size: (u32, u32)) -> Result<Option<(Image, (u32, u32))>> {
    let Some(style) = style_for(s.clock, s.scene) else { return Ok(None) };
    let unit = size.0.min(size.1) as f32 / 1080.0 * SIZES[s.clock_size].1;
    let image = render(style, s.scene, &Now::get(s), unit)?;
    let (cx, cy) = match s.clock_place {
        1 => (0.18, 0.30),
        2 => (0.50, 0.30),
        3 => (0.82, 0.30),
        _ => LOOKS[s.scene % LOOKS.len()].center,
    };
    let fit = |center: f32, size: usize, room: u32| {
        ((center * room as f32) as i32 - size as i32 / 2).clamp(0, (room as i32 - size as i32).max(0)) as u32
    };
    let at = (fit(cx, image.w, size.0), fit(cy, image.h, size.1));
    Ok(Some((image, at)))
}
