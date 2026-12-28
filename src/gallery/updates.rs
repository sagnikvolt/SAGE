//! The page about updates: where the user stands, and a table of what the new version brings next to the old one.
use super::*;
use windows::Win32::Graphics::Gdi::*;

const ROW: f32 = 42.0;
const HEAD: f32 = 48.0;
/// A sign with the room around it.
const SIGN: f32 = 21.6;

impl App {
    /// The version to get, if there is a newer one and this copy looks for itself.
    pub(super) fn newer(&self) -> Option<update::Version> {
        self.news.known.newer().filter(|_| update::own_way())
    }

    /// A fan of living pictures, and below it what matters now: a new version, wallpapers to be had, or that all is well.
    pub(super) fn update_page(&mut self, width: f32, bottom: f32, unit: f32, there: f32) {
        // A search takes a moment even if the answer is there at once: it should be seen to happen
        if let Some(child) = &mut self.news.looking {
            if !matches!(child.try_wait(), Ok(None)) && self.news.since > 0.7 {
                (self.news.looking, self.news.known) = (None, update::Known::load());
            }
        }
        let looking = self.news.looking.is_some() || self.news.since < 0.7;
        self.motion.moving |= looking;
        let known = self.news.known;
        let new = self.newer();
        if let Some(v) = new.filter(|&v| known.told != Some(v) && !cfg!(test)) {
            update::told(v); // no message about it any more
            self.news.known.told = Some(v);
        }
        // What the next version brings, or else what this one brought
        if self.news.table.as_ref().map(|t| t.0) != Some(new) {
            self.news.table = Some((new, update::table(new)));
        }
        let table = self.news.table.as_ref().and_then(|t| t.1.clone());
        let inner = width - 2.0 * PAD;
        let open = self.motion.ease(key("table", 0), self.news.open as u8 as f32, 10.0);
        let small = bottom - TOP < 440.0;
        let middle = width / 2.0;

        // The table takes the place of everything else
        if let Some(table) = &table {
            let floor = bottom - 58.0;
            let high = (HEAD + table.rows.len() as f32 * ROW + 6.0).min(floor - TOP - 8.0);
            let top = (TOP + 8.0 + floor - high) / 2.0;
            let wide = inner.min(820.0);
            self.table(table, rect(middle - wide / 2.0, top + (1.0 - open) * 26.0, wide, high), there * open);
        }
        let shut = there * (1.0 - open * 1.6).max(0.0);

        let own = update::name(update::own());
        let store = !update::own_way();
        let pictures = self.about_getting();
        // The pictures come first, unless a new version waits; while they come, nothing else matters
        let version_first = pictures.is_none() || (new.is_some() && !self.is_getting());
        let (title, about) = if !version_first {
            pictures.clone().unwrap()
        } else if store {
            ("Always up to date".to_string(), "The Microsoft Store brings you new versions by itself.".to_string())
        } else if looking {
            ("Checking".to_string(), "This takes a moment.".to_string())
        } else if let Some(v) = new {
            (format!("SAGE {} is ready", update::name(v)), "Download it and open the file. Your wallpaper and settings stay.".to_string())
        } else if known.tried == 0 {
            ("Is there a new version?".to_string(), "Click the button to find out.".to_string())
        } else if !known.worked {
            ("Could not check".to_string(), "Is this PC online? Try again in a moment.".to_string())
        } else {
            ("You have the newest SAGE".to_string(), format!("Checked {}.", known.when()))
        };

        // From the bottom up: a quiet line, the button, the words, and the fan in the rest
        let foot = bottom - if small { 38.0 } else { 46.0 };
        let button = foot - if small { 32.0 } else { 44.0 };
        let about_top = button - 24.0 - if small { 34.0 } else { 44.0 };
        let title_top = about_top - if small { 38.0 } else { 50.0 };
        let fan = D2D_RECT_F { left: PAD, right: width - PAD, top: if small { 16.0 } else { TOP + 10.0 }, bottom: title_top - if small { 10.0 } else { 26.0 } };
        self.fan(D2D_RECT_F { top: fan.top - 30.0 * open, bottom: fan.bottom - 30.0 * open, ..fan }, unit, shut);

        // New words come up softly
        if self.news.said.0 != title {
            self.news.said = (title.clone(), 0.0);
        }
        self.news.said.1 += self.motion.dt;
        let come = |wait: f32| if self.motion.still { 1.0 } else { settle((self.news.said.1 - wait).max(0.0) / 0.55) };
        let (first, second) = (come(0.0), come(0.09));
        self.motion.moving |= second < 1.0;
        self.veil = shut * first;
        self.text(&title, &self.fonts.headline[small as usize], rect(PAD, title_top + (1.0 - first) * 14.0, inner, 48.0 - if small { 10.0 } else { 0.0 }), TEXT);
        self.veil = shut * second;
        self.text(&about, &self.fonts.line, rect(PAD, about_top + (1.0 - second) * 14.0, inner, 24.0), blend(MUTED, TEXT, 0.6));
        self.veil = shut;
        if there < 0.5 {
            self.veil = 1.0;
            return; // the buttons are not there to be clicked
        }
        if self.news.open || shut < 0.4 {
            self.veil = there * open;
            if self.news.open && self.link((middle - self.wide_of("Back", &self.fonts.label) / 2.0, bottom - 42.0), "Back") {
                self.news.open = false;
            }
            self.veil = 1.0;
            return;
        }
        let at = (middle, button);
        if !version_first {
            self.button_for_getting(at);
        } else if store {
            if self.capsule(at, "Open the Store", icon::GET, None, true) {
                update::get();
            }
        } else if new.is_some() && !looking {
            if self.capsule(at, "Get the update", icon::GET, None, true) && !cfg!(test) {
                update::get();
            }
        } else if self.capsule(at, if looking { "One moment" } else { "Check now" }, icon::AGAIN, None, !looking) && !looking {
            self.look();
        }

        // The quiet line: what is not said above
        const NEWS: &str = "What's new";
        let said = if store {
            format!("SAGE {own}")
        } else if version_first {
            format!("You have version {own}")
        } else if looking {
            format!("SAGE {own}, checking")
        } else if known.worked && known.tried != 0 {
            format!("SAGE {own}, the newest one")
        } else {
            format!("SAGE {own}")
        };
        let other = if version_first {
            pictures.as_ref().map(|_| "More wallpapers")
        } else if !store && !looking {
            Some("Check for updates")
        } else {
            None
        };
        const GAP: f32 = 26.0;
        let wide = |app: &App, s: &str| app.wide_of(s, &app.fonts.label);
        let total = wide(self, &said) + GAP + wide(self, NEWS) + other.map_or(0.0, |o| wide(self, o) + GAP);
        let mut x = middle - total / 2.0;
        let line = foot + if small { 4.0 } else { 8.0 };
        self.text(&said, &self.fonts.label, rect(x, line, wide(self, &said) + 8.0, 28.0), MUTED);
        x += wide(self, &said) + GAP;
        if let Some(other) = other {
            self.fill(rect(x - GAP / 2.0 - 1.5, line + 13.0, 3.0, 3.0), 1.5, MUTED, 0.7);
            if self.link((x, line), other) {
                if version_first {
                    self.get_all();
                } else {
                    self.look();
                }
            }
            x += wide(self, other) + GAP;
        }
        self.fill(rect(x - GAP / 2.0 - 1.5, line + 13.0, 3.0, 3.0), 1.5, MUTED, 0.7);
        if self.link((x, line), NEWS) {
            if table.is_some() {
                self.news.open = true;
            } else if !cfg!(test) {
                update::news();
            }
        }
        self.veil = 1.0;
    }

    /// Old and new side by side. The lines come in one after another.
    fn table(&mut self, table: &update::Table, r: D2D_RECT_F, there: f32) {
        if there <= 0.0 {
            (self.news.seen, self.roll_area) = (0.0, None);
            return;
        }
        self.paint_signs(table);
        self.news.seen += self.motion.dt;
        let seen = self.news.seen;
        let still = self.motion.still;
        let late = |wait: f32, long: f32| if still { 1.0 } else { settle((seen - wait).max(0.0) / long) };
        let wide = r.right - r.left;
        let (old_x, new_x) = (r.left + wide * 0.36, r.left + wide * 0.62);
        self.veil = there;
        // In the colours of the wallpaper
        let (back, soft) = (blend(PANEL, self.accent, 0.15), blend(MUTED, self.accent, 0.30));
        self.fill(r, 16.0, back, 0.96);
        self.outline(grow(r, -0.5), 16.0, 1.0, self.accent, 0.30);
        // The side of the new version is lit
        let grown = late(0.05, 0.6);
        self.motion.moving |= seen < 1.6;
        let side = rect(new_x - 12.0, r.top + 6.0, r.right - new_x + 6.0, (r.bottom - r.top - 12.0) * grown);
        self.fill(side, 11.0, self.accent, 0.15);
        self.outline(grow(side, -0.5), 11.0, 1.0, self.accent, 0.34);
        self.text("What is new", &self.fonts.strong, rect(r.left + 18.0, r.top + 2.0, 140.0, HEAD), TEXT);
        self.text(&format!("Before, {}", table.old), &self.fonts.label, rect(old_x, r.top + 2.0, new_x - old_x - 14.0, HEAD), soft);
        self.text(&format!("Now, {}", table.new), &self.fonts.label, rect(new_x, r.top + 2.0, r.right - new_x - 10.0, HEAD), self.accent);

        let list = D2D_RECT_F { left: r.left + 6.0, top: r.top + HEAD, right: r.right - 6.0, bottom: r.bottom - 4.0 };
        self.roll_area = Some((list, (table.rows.len() as f32 * ROW - (list.bottom - list.top)).max(0.0)));
        let rolled = self.rolled();
        unsafe { self.dc.PushAxisAlignedClip(&list, D2D1_ANTIALIAS_MODE_ALIASED) };
        for (i, [mark, name, old, new]) in table.rows.iter().enumerate() {
            let came = late(0.12 + i as f32 * 0.055, 0.5);
            let y = list.top + i as f32 * ROW - rolled + (1.0 - came) * 12.0;
            let line = rect(list.left, y, list.right - list.left, ROW);
            let over = self.input.mouse.is_some_and(|p| contains(&line, p) && contains(&list, p));
            let hover = self.motion.ease(key("news line", i), over as u8 as f32, 16.0);
            self.veil = there * came;
            self.fill(rect(line.left + 10.0, y, line.right - line.left - 20.0, 1.0), 0.0, self.accent, 0.16);
            self.fill(grow(line, -2.0), 8.0, self.accent, 0.10 * hover);
            let lift = hover * 2.0;
            self.sign_of(mark, (r.left + 28.0 + lift, y + ROW / 2.0), came);
            self.text(name, &self.fonts.cell_strong, rect(r.left + 46.0 + lift, y, old_x - r.left - 52.0, ROW), TEXT);
            for (words, x, right, wait, tone) in [(old, old_x, new_x - 14.0, 0.0, soft), (new, new_x, r.right - 8.0, 0.16, TEXT)] {
                let (sign, words) = words.split_once(' ').unwrap_or(("", words));
                // The tick comes a little after its line
                let pop = late(0.16 + i as f32 * 0.055 + wait, 0.42);
                let at = (x + 8.0, y + ROW / 2.0);
                let half = 9.5 * pop;
                let mark = rect(at.0 - half, at.1 - half, half * 2.0, half * 2.0);
                self.veil = there * pop;
                match sign.trim_end_matches('\u{FE0F}') {
                    "✅" => {
                        self.fill(mark, half, self.accent, 1.0);
                        self.text(icon::CHECK, &self.fonts.small_icon, mark, self.on_accent());
                    }
                    "❌" => {
                        self.outline(grow(mark, -1.0), half - 1.0, 1.2, soft, 0.55);
                        self.text(icon::CROSS, &self.fonts.small_icon, grow(mark, 1.0), soft);
                    }
                    "⚠" => {
                        self.fill(mark, half, self.accent, 0.24);
                        self.text("!", &self.fonts.centered, mark, self.accent);
                    }
                    _ => self.sign_of(sign, at, pop),
                }
                self.veil = there * pop;
                self.text(words, &self.fonts.cell, rect(x + 24.0, y, right - x - 24.0, ROW), tone);
            }
        }
        unsafe { self.dc.PopAxisAlignedClip() };
        self.veil = 1.0;
    }

    /// A small picture from the emoji font around this point. It grows to its size.
    fn sign_of(&self, sign: &str, at: Point, size: f32) {
        if let Some((_, Some(picture))) = self.news.signs.iter().find(|s| s.0 == sign).filter(|_| size > 0.02) {
            let half = SIGN / 2.0 * size;
            let place = rect(at.0 - half, at.1 - half, 2.0 * half, 2.0 * half);
            unsafe { self.dc.DrawBitmap(picture, Some(&place), self.veil * size.min(1.0), D2D1_INTERPOLATION_MODE_LINEAR, None, None) };
        }
    }

    /// Emojis take long to draw, so another thread paints each of them once.
    fn paint_signs(&mut self, table: &update::Table) {
        let signs = |[mark, _, old, new]: &[String; 4]| {
            let first = |s: &String| s.split_once(' ').map_or(String::new(), |s| s.0.to_string());
            [mark.clone(), first(old), first(new)]
        };
        for sign in table.rows.iter().flat_map(signs) {
            if self.news.painter.is_none() && !sign.is_empty() && !self.news.signs.iter().any(|s| s.0 == sign) {
                self.news.signs.push((sign, None));
            }
        }
        let missing: Vec<String> = self.news.signs.iter().filter(|s| s.1.is_none()).map(|s| s.0.clone()).collect();
        if self.news.painter.is_none() && !missing.is_empty() {
            let side = (SIGN * unsafe { GetDpiForWindow(self.hwnd) } as f32 / 96.0).round() as i32;
            self.news.painter = Some(Painter::new(missing.len() + 1, move |i| {
                if i == 0 {
                    return None;
                }
                emoji(&missing[i - 1], side).ok()
            }));
            self.news.waiting = self.news.signs.iter().enumerate().filter(|(_, s)| s.1.is_none()).map(|(i, _)| i).collect();
        }
        let Some(painter) = &self.news.painter else { return };
        for (i, image) in painter.0.try_iter().take(4) {
            if let Some(image) = image {
                let to = self.news.waiting[i - 1];
                self.news.signs[to].1 = self.overlay(&image, 96.0).ok();
            }
            if i == self.news.waiting.len() {
                self.news.painter = None;
                break;
            }
        }
        self.motion.moving = true;
    }
}

/// An emoji in its colours, in a square of so many pixels.
fn emoji(sign: &str, side: i32) -> Result<clock::Image> {
    unsafe {
        let factory: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
        let write: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
        let format = write.CreateTextFormat(
            w!("Segoe UI Emoji"), None, DWRITE_FONT_WEIGHT_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, side as f32 * 0.70, w!("en-us"),
        )?;
        format.SetTextAlignment(DWRITE_TEXT_ALIGNMENT_CENTER)?;
        format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
        format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        let target = factory.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED },
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        })?;
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: side, biHeight: -side, biPlanes: 1, biBitCount: 32, ..Default::default()
            },
            ..Default::default()
        };
        let dc = CreateCompatibleDC(None);
        let mut bits = std::ptr::null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let old = SelectObject(dc, bitmap);
        let area = RECT { left: 0, top: 0, right: side, bottom: side };
        let drawn = target.BindDC(dc, &area).and_then(|_| {
            let brush = target.CreateSolidColorBrush(&color(TEXT, 1.0), None)?;
            let words: Vec<u16> = sign.encode_utf16().collect();
            target.BeginDraw();
            target.Clear(None);
            let all = rect(-20.0, 0.0, side as f32 + 40.0, side as f32);
            target.DrawText(&words, &format, &all, &brush, D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, DWRITE_MEASURING_MODE_NATURAL);
            target.EndDraw(None, None)
        });
        let _ = GdiFlush();
        let px = std::slice::from_raw_parts(bits as *const [u8; 4], (side * side) as usize).to_vec();
        SelectObject(dc, old);
        let _ = DeleteObject(bitmap);
        let _ = DeleteDC(dc);
        drawn.map(|_| clock::Image { w: side as usize, h: side as usize, px })
    }
}
