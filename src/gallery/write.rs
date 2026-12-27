//! Writing in the window: a caret, a selection, and the keys everybody knows.
use super::*;
use crate::desk;
use windows::Win32::System::DataExchange::*;
use windows::Win32::System::Memory::*;
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::Win32::UI::Input::Ime::*;

/// What can be written.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Field {
    Note,
    /// A new task.
    Task,
    DayName,
}

impl Field {
    fn most(self) -> usize {
        if self == Field::Note { desk::LONG } else { desk::SHORT }
    }

    fn saved(self) -> String {
        match self {
            Field::Note => desk::held().note.clone(),
            Field::Task => String::new(),
            Field::DayName => desk::held().day_name.clone(),
        }
    }
}

/// The text under the caret. Places in it count UTF-16 units, as Windows does.
pub struct Writing {
    pub field: Field,
    text: Vec<u16>,
    caret: usize,
    /// Where the selection began.
    from: usize,
    /// Where the caret wants to be when it goes up and down.
    goal: Option<f32>,
    blink: f32,
    /// How far a single line is pushed to the left.
    push: f32,
    /// The mouse selects.
    held: bool,
    pressed: Option<(Instant, Point)>,
    /// Seconds until it is saved.
    unsaved: Option<f32>,
    undo: Vec<(Vec<u16>, usize)>,
    typing: bool,
    /// The first half of a letter that takes two.
    half: Option<u16>,
    wide: f32,
    /// Among the controls, for the Tab key.
    index: usize,
    /// Bring the caret into view.
    show: bool,
    seen: bool,
    caret_at: (i32, i32),
}

fn down(key: VIRTUAL_KEY) -> bool {
    unsafe { GetKeyState(key.0 as i32) < 0 }
}

impl Writing {
    fn new(field: Field) -> Self {
        let text: Vec<u16> = field.saved().encode_utf16().collect();
        let caret = text.len();
        Writing {
            field, text, caret, from: caret, goal: None, blink: 0.0, push: 0.0, held: false, pressed: None, unsaved: None,
            undo: Vec::new(), typing: false, half: None, wide: 200.0, index: 0, show: true, seen: true, caret_at: (-1, -1),
        }
    }

    fn selected(&self) -> std::ops::Range<usize> {
        self.caret.min(self.from)..self.caret.max(self.from)
    }

    fn remember(&mut self) {
        self.undo.push((self.text.clone(), self.caret));
        if self.undo.len() > 60 {
            self.undo.remove(0);
        }
    }

    fn changed(&mut self) {
        (self.unsaved, self.goal, self.blink, self.show) = (Some(0.3), None, 0.0, true);
    }

    /// Puts this in place of the selection, as much as there is room for.
    fn insert(&mut self, new: &str, typed: bool) {
        if !(typed && self.typing) || new == " " || new == "\n" {
            self.remember();
        }
        self.typing = typed;
        let part = self.selected();
        self.text.drain(part.clone());
        let room = self.field.most().saturating_sub(String::from_utf16_lossy(&self.text).chars().count());
        let new: Vec<u16> = new.replace("\r\n", "\n").chars()
            .map(|c| if (c == '\n' && self.field != Field::Note) || c == '\t' { ' ' } else { c })
            .filter(|&c| c == '\n' || !c.is_control())
            .take(room).collect::<String>().encode_utf16().collect();
        self.caret = part.start + new.len();
        self.from = self.caret;
        self.text.splice(part.start..part.start, new);
        self.changed();
    }

    /// Takes away the selection, or up to here.
    fn erase(&mut self, to: usize) {
        if self.selected().is_empty() {
            self.from = to;
        }
        let part = self.selected();
        if part.is_empty() {
            return;
        }
        if !self.typing {
            self.remember();
        }
        self.typing = false;
        self.text.drain(part.clone());
        (self.caret, self.from) = (part.start, part.start);
        self.changed();
    }

    fn go(&mut self, to: usize, select: bool) {
        self.caret = to.min(self.text.len());
        if !select {
            self.from = self.caret;
        }
        (self.typing, self.blink, self.show) = (false, 0.0, true);
    }

    /// Where a word ends, or begins if it goes back.
    fn word(&self, at: usize, back: bool) -> usize {
        let space = |i: usize| char::from_u32(self.text[i] as u32).is_some_and(char::is_whitespace);
        let mut i = at;
        if back {
            while i > 0 && space(i - 1) { i -= 1 }
            while i > 0 && !space(i - 1) { i -= 1 }
        } else {
            while i < self.text.len() && !space(i) { i += 1 }
            while i < self.text.len() && space(i) { i += 1 }
        }
        i
    }
}

fn layout(fonts: &Fonts, text: &[u16], field: Field, wide: f32) -> Result<IDWriteTextLayout> {
    unsafe {
        let l = fonts.write.CreateTextLayout(text, &fonts.area, if field == Field::Note { wide } else { 1e5 }, 1e5)?;
        if field != Field::Note {
            l.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
        }
        Ok(l)
    }
}

/// The next place for the caret: letters of several parts, such as emoji, are not cut apart.
fn beside(l: &IDWriteTextLayout, at: usize, back: bool) -> usize {
    unsafe {
        let mut count = 0;
        let _ = l.GetClusterMetrics(None, &mut count);
        let mut parts = vec![DWRITE_CLUSTER_METRICS::default(); count as usize];
        let _ = l.GetClusterMetrics(Some(&mut parts), &mut count);
        let mut place = 0;
        for p in &parts {
            let next = place + p.length as usize;
            if (back && next >= at) || (!back && place >= at && next > at) {
                return if back { place } else { next };
            }
            place = next;
        }
        place
    }
}

/// The place in the text under a point.
fn under(l: &IDWriteTextLayout, p: Point) -> usize {
    let (mut after, mut inside, mut m) = (FALSE, FALSE, DWRITE_HIT_TEST_METRICS::default());
    unsafe {
        let _ = l.HitTestPoint(p.0, p.1, &mut after, &mut inside, &mut m);
    }
    m.textPosition as usize + if after.as_bool() { m.length as usize } else { 0 }
}

/// Left, top and height of the caret.
fn caret(l: &IDWriteTextLayout, at: usize) -> (f32, f32, f32) {
    let (mut x, mut y, mut m) = (0.0, 0.0, DWRITE_HIT_TEST_METRICS::default());
    unsafe {
        let _ = l.HitTestTextPosition(at as u32, FALSE, &mut x, &mut y, &mut m);
    }
    (x, y, if m.height > 0.0 { m.height } else { 18.0 })
}

fn copy(hwnd: HWND, text: &[u16]) {
    if cfg!(test) {
        return; // the user's clipboard is theirs
    }
    unsafe {
        if OpenClipboard(hwnd).is_err() {
            return;
        }
        let _ = EmptyClipboard();
        if let Ok(memory) = GlobalAlloc(GMEM_MOVEABLE, (text.len() + 1) * 2) {
            let to = GlobalLock(memory) as *mut u16;
            if !to.is_null() {
                std::ptr::copy_nonoverlapping(text.as_ptr(), to, text.len());
                *to.add(text.len()) = 0;
                let _ = GlobalUnlock(memory);
                // From here on it belongs to Windows
                if SetClipboardData(CF_UNICODETEXT.0 as u32, HANDLE(memory.0)).is_err() {
                    let _ = GlobalFree(memory);
                }
            }
        }
        let _ = CloseClipboard();
    }
}

fn pasted(hwnd: HWND) -> Option<String> {
    if cfg!(test) {
        return None;
    }
    unsafe {
        OpenClipboard(hwnd).ok()?;
        let text = GetClipboardData(CF_UNICODETEXT.0 as u32).ok().and_then(|h| {
            let memory = HGLOBAL(h.0);
            let from = GlobalLock(memory) as *const u16;
            if from.is_null() {
                return None;
            }
            // Never more than can be used, or than there is
            let most = (GlobalSize(memory) / 2).min(desk::LONG * 4);
            let all = std::slice::from_raw_parts(from, most);
            let text = String::from_utf16_lossy(&all[..all.iter().position(|&c| c == 0).unwrap_or(most)]);
            let _ = GlobalUnlock(memory);
            Some(text)
        });
        let _ = CloseClipboard();
        text
    }
}

impl App {
    /// A box to write in.
    pub(super) fn field(&mut self, r: D2D_RECT_F, field: Field, hint: &str) {
        let response = self.widget(r);
        let index = self.widgets - 1;
        self.beam |= response.hover;
        let text_area = D2D_RECT_F { left: r.left + 11.0, top: r.top + 8.0, right: r.right - 11.0, bottom: r.bottom - 7.0 };
        let wide = text_area.right - text_area.left;
        let clip = self.clip;
        let press = self.input.press.filter(|&p| contains(&r, p) && clip.map_or(true, |c| contains(&c, p)));
        let asked = self.write_now == Some(field);
        if !self.writing.as_ref().is_some_and(|w| w.field == field) && (press.is_some() || response.clicked || response.focus || asked) {
            self.stop_writing();
            self.writing = Some(Writing::new(field));
            self.write_now = None;
            self.input.focus = None;
            if !cfg!(test) {
                unsafe {
                    let _ = CreateCaret(self.hwnd, None, 1, 20); // never shown: it tells Windows where to put its emoji panel
                }
            }
        }
        // While it is written in, it is lifted out of the app
        let mut w = self.writing.take_if(|w| w.field == field);
        let on = self.motion.ease(key("field", field as usize), w.is_some() as u8 as f32, 16.0);
        let hover = self.motion.ease(key("field over", field as usize), response.hover as u8 as f32, 16.0);
        self.fill(r, CONTROL, 0x000000, 0.26 + 0.10 * on);
        self.outline(grow(r, -0.5), CONTROL, 1.0, 0xFFFFFF, (0.10 + 0.10 * hover) * (1.0 - on));
        self.outline(grow(r, -0.5), CONTROL, 1.5, self.accent, on);

        let saved: Vec<u16>;
        let text = match &w {
            Some(w) => &w.text,
            None => {
                saved = field.saved().encode_utf16().collect();
                &saved
            }
        };
        let empty = text.is_empty();
        let few = text.iter().filter(|&&c| c & 0xFC00 == 0xD800).count() <= 5;
        let Ok(l) = layout(&self.fonts, text, field, wide) else {
            self.writing = self.writing.take().or(w);
            return;
        };
        let mut size = DWRITE_TEXT_METRICS::default();
        let _ = unsafe { l.GetMetrics(&mut size) };
        let high = text_area.bottom - text_area.top;
        let line = field != Field::Note;
        if !line {
            self.roll_area = Some((r, (size.height - high).max(0.0)));
        }
        let rolled = if line { 0.0 } else { self.rolled() };
        // A single line stands in the middle
        let top = if line { (r.top + r.bottom - size.height.max(17.0)) / 2.0 } else { text_area.top };
        let push = w.as_ref().map_or(0.0, |w| w.push);
        let corner = (text_area.left - push, top - rolled);

        if let Some(w) = &mut w {
            (w.seen, w.index, w.wide) = (true, index, wide);
            // The mouse puts the caret somewhere, selects, or takes a whole word
            if let Some(p) = press.or(self.input.press.filter(|_| w.held)) {
                let now = under(&l, (self.input.mouse.unwrap_or(p).0 - corner.0, self.input.mouse.unwrap_or(p).1 - corner.1));
                if !w.held {
                    let twice = w.pressed.is_some_and(|(t, q)| t.elapsed() < Duration::from_millis(420) && (p.0 - q.0).hypot(p.1 - q.1) < 5.0);
                    w.pressed = Some((Instant::now(), p));
                    w.go(now, down(VK_SHIFT) && !twice);
                    if twice {
                        w.from = w.word((now + 1).min(w.text.len()), true);
                        w.caret = w.word(w.from, false);
                        while w.caret > w.from && w.text[w.caret - 1] == b' ' as u16 { w.caret -= 1 }
                    }
                    w.held = true;
                } else if w.pressed.is_some_and(|(_, q)| self.input.mouse.is_some_and(|m| (m.0 - q.0).hypot(m.1 - q.1) > 3.0)) {
                    w.go(now, true);
                }
                w.goal = None;
            } else {
                w.held = false;
            }
        }

        unsafe { self.dc.PushAxisAlignedClip(&grow(text_area, 3.0), D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
        if let Some(w) = &w {
            let part = w.selected();
            if !part.is_empty() {
                let mut count = 0;
                unsafe {
                    let _ = l.HitTestTextRange(part.start as u32, part.len() as u32, 0.0, 0.0, None, &mut count);
                    let mut lines = vec![DWRITE_HIT_TEST_METRICS::default(); count as usize];
                    let _ = l.HitTestTextRange(part.start as u32, part.len() as u32, 0.0, 0.0, Some(&mut lines), &mut count);
                    for m in lines {
                        self.fill(rect(corner.0 + m.left, corner.1 + m.top, m.width.max(4.0), m.height), 3.0, self.accent, 0.36);
                    }
                }
            }
        }
        if empty {
            self.text(hint, &self.fonts.area, rect(text_area.left, top, wide, high), blend(PANEL, MUTED, 0.72));
        } else {
            // A few emojis are in colour. Many of them would take too long in every frame
            let how = if few { D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT } else { D2D1_DRAW_TEXT_OPTIONS_NONE };
            unsafe {
                self.dc.DrawTextLayout(D2D_POINT_2F { x: corner.0, y: corner.1 }, &l, self.paint(TEXT, 1.0), how);
            }
        }
        if let Some(w) = &mut w {
            let (x, y, tall) = caret(&l, w.caret);
            // It glides from letter to letter
            let (gx, gy) = (self.motion.ease(key("caret", field as usize), x, 42.0), self.motion.ease(key("caret down", field as usize), y, 42.0));
            w.blink += self.motion.dt;
            let blink = if w.blink < 0.5 || self.motion.still { 1.0 } else { 0.5 + 0.5 * ((w.blink - 0.5) * 6.0).cos() };
            self.fill(rect(corner.0 + gx - 0.75, corner.1 + gy + 1.0, 1.75, tall - 2.0), 0.9, self.accent, blink);
            if std::mem::take(&mut w.show) {
                if line {
                    w.push = w.push.clamp((x - wide + 2.0).max(0.0), x.max(0.0));
                } else {
                    self.roll_to = self.roll_to.min(y).max(y + tall - high).max(0.0);
                }
            }
            let scale = unsafe { GetDpiForWindow(self.hwnd) } as f32 / 96.0;
            let at = (((corner.0 + x) * scale) as i32, ((corner.1 + y) * scale) as i32);
            if at != w.caret_at && !cfg!(test) {
                w.caret_at = at;
                unsafe {
                    let _ = SetCaretPos(at.0, at.1);
                    let input = ImmGetContext(self.hwnd);
                    let _ = ImmSetCompositionWindow(input, &COMPOSITIONFORM { dwStyle: CFS_POINT, ptCurrentPos: POINT { x: at.0, y: at.1 }, ..Default::default() });
                    let _ = ImmReleaseContext(self.hwnd, input);
                }
            }
        }
        unsafe { self.dc.PopAxisAlignedClip() };
        if let Some(w) = w {
            let count = String::from_utf16_lossy(&w.text).chars().count();
            if count * 5 > field.most() * 4 && !line {
                let sign = rect(r.right - 82.0, r.bottom - 24.0, 74.0, 18.0);
                self.fill(sign, 6.0, PANEL, 0.9);
                self.text(&format!("{count} of {}", field.most()), &self.fonts.centered_small, sign, MUTED);
            }
            self.writing = Some(w);
        }
    }

    /// Once in every frame, after everything was laid out.
    pub(super) fn after_writing(&mut self) {
        let Some(w) = &mut self.writing else { return };
        let elsewhere = self.input.press.is_some() && !w.held;
        if !std::mem::take(&mut w.seen) || elsewhere {
            return self.stop_writing();
        }
        w.unsaved = w.unsaved.map(|t| t - self.motion.dt);
        if w.unsaved.is_some_and(|t| t <= 0.0) {
            self.keep_writing();
        }
    }

    /// Saves what was written.
    pub(super) fn keep_writing(&mut self) {
        let Some(w) = &mut self.writing else { return };
        if w.unsaved.take().is_none() {
            return;
        }
        let text = String::from_utf16_lossy(&w.text);
        match w.field {
            Field::Note => desk::change(|d| d.note = text),
            Field::DayName => desk::change(|d| d.day_name = text),
            Field::Task => {}
        }
    }

    pub(super) fn stop_writing(&mut self) {
        self.keep_writing();
        if self.writing.take().is_some() && !cfg!(test) {
            unsafe {
                let _ = DestroyCaret();
            }
        }
    }

    /// The new task joins the others. The oldest one that is done makes room, if there is none.
    pub(super) fn add_task(&mut self) {
        let Some(w) = self.writing.as_mut().filter(|w| w.field == Field::Task) else { return };
        let text = String::from_utf16_lossy(&w.text).trim().to_string();
        let tasks = &desk::held().tasks;
        if text.is_empty() || (tasks.len() >= desk::MOST_TASKS && !tasks.iter().any(|t| t.done)) {
            return;
        }
        *w = Writing { index: w.index, ..Writing::new(Field::Task) };
        self.undo = None; // the new one may have taken its room
        desk::change(|d| {
            if d.tasks.len() >= desk::MOST_TASKS {
                if let Some(old) = d.tasks.iter().position(|t| t.done) {
                    d.tasks.remove(old);
                }
            }
            d.tasks.push(desk::Task { done: false, text });
        });
        self.roll_to = f32::MAX; // to see it arrive
    }

    pub(super) fn write_char(&mut self, unit: u16) {
        self.touched();
        let Some(w) = &mut self.writing else { return };
        let text = match (unit, w.half.take()) {
            (0xD800..=0xDBFF, _) => {
                w.half = Some(unit);
                return;
            }
            (0xDC00..=0xDFFF, Some(half)) => String::from_utf16_lossy(&[half, unit]),
            (0xDC00..=0xDFFF, None) | (0..=0x1F, _) | (0x7F, _) => return,
            _ => String::from_utf16_lossy(&[unit]),
        };
        w.insert(&text, true);
    }

    /// Whether a key was meant for the text.
    pub(super) fn write_key(&mut self, vk: VIRTUAL_KEY) -> bool {
        let Some(w) = &mut self.writing else { return false };
        let (ctrl, shift) = (down(VK_CONTROL) && !down(VK_MENU), down(VK_SHIFT));
        let Ok(l) = layout(&self.fonts, &w.text, w.field, w.wide) else { return true };
        let goal = w.goal;
        match vk {
            VK_ESCAPE => self.stop_writing(),
            VK_TAB => {
                self.input.focus = Some(w.index);
                self.stop_writing();
                return false;
            }
            VK_RETURN => match w.field {
                Field::Note => w.insert("\n", false),
                Field::Task => self.add_task(),
                Field::DayName => self.stop_writing(),
            },
            VK_LEFT | VK_RIGHT => {
                let (back, part) = (vk == VK_LEFT, w.selected());
                let to = if !shift && !part.is_empty() {
                    if back { part.start } else { part.end }
                } else if ctrl {
                    w.word(w.caret, back)
                } else {
                    beside(&l, w.caret, back)
                };
                w.go(to, shift);
                w.goal = None;
            }
            VK_UP | VK_DOWN => {
                let (x, y, tall) = caret(&l, w.caret);
                let x = goal.unwrap_or(x);
                let y = if vk == VK_UP { y - tall * 0.5 } else { y + tall * 1.5 };
                let mut size = DWRITE_TEXT_METRICS::default();
                let _ = unsafe { l.GetMetrics(&mut size) };
                w.go(if y < 0.0 { 0 } else if y > size.height { w.text.len() } else { under(&l, (x, y)) }, shift);
                w.goal = Some(x);
            }
            VK_HOME | VK_END => {
                let (_, y, tall) = caret(&l, w.caret);
                let to = if ctrl { if vk == VK_HOME { 0 } else { w.text.len() } } else { under(&l, (if vk == VK_HOME { -1.0 } else { 1e5 }, y + tall / 2.0)) };
                w.go(to, shift);
                w.goal = None;
            }
            VK_BACK => w.erase(if ctrl { w.word(w.caret, true) } else { beside(&l, w.caret, true) }),
            VK_DELETE => w.erase(if ctrl { w.word(w.caret, false) } else { beside(&l, w.caret, false) }),
            VK_A if ctrl => {
                w.go(w.text.len(), false);
                w.from = 0;
            }
            VK_C | VK_X if ctrl && !w.selected().is_empty() => {
                copy(self.hwnd, &w.text[w.selected()]);
                if vk == VK_X {
                    w.erase(w.caret);
                }
            }
            VK_V if ctrl => {
                if let Some(text) = pasted(self.hwnd) {
                    w.insert(&text, false);
                }
            }
            VK_Z if ctrl => {
                if let Some((text, at)) = w.undo.pop() {
                    (w.text, w.caret, w.from, w.typing) = (text, at, at, false);
                    w.changed();
                }
            }
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writing() -> Result<()> {
        let fonts = Fonts::new()?;
        let mut w = Writing { text: Vec::new(), caret: 0, from: 0, ..Writing::new(Field::Note) };
        for c in ["B", "u", "y", " ", "m", "i", "l", "k", "👩‍🚀"] {
            w.insert(c, true);
        }
        let l = layout(&fonts, &w.text, w.field, 200.0)?;
        // An astronaut is one letter
        let to = beside(&l, w.caret, true);
        assert_eq!(to, 8);
        assert_eq!(beside(&l, to, false), w.text.len());
        w.erase(to);
        assert_eq!(String::from_utf16_lossy(&w.text), "Buy milk");
        w.go(w.word(w.caret, true), false);
        assert_eq!(w.caret, 4);
        w.go(8, true);
        w.insert("two\r\nlines\u{7}", false);
        assert_eq!(String::from_utf16_lossy(&w.text), "Buy two\nlines");
        let (text, _) = w.undo.pop().unwrap();
        assert_eq!(String::from_utf16_lossy(&text), "Buy milk");
        // Never longer than what is saved, and one line stays one
        w.insert(&"é".repeat(2000), false);
        assert_eq!(w.text.len(), desk::LONG);
        let mut t = Writing::new(Field::Task);
        t.insert("a\nb", false);
        assert_eq!(String::from_utf16_lossy(&t.text), "a b");
        // The caret in an empty box, and after the last line
        let l = layout(&fonts, &[], Field::Note, 200.0)?;
        assert!(caret(&l, 0).2 > 10.0 && beside(&l, 0, true) == 0 && beside(&l, 0, false) == 0);
        let two: Vec<u16> = "a\n".encode_utf16().collect();
        let l = layout(&fonts, &two, Field::Note, 200.0)?;
        assert!(caret(&l, 2).1 > caret(&l, 0).1);
        Ok(())
    }
}
