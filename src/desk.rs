//! What the user wrote or set for the widgets: notes, tasks, timers, a big day, cities and glasses of water.
//! It is kept in `sage.desk`, on this PC only. The app and the wallpaper both read and write it, always from the file on.
use crate::data_file;
use std::fs;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::PCWSTR;
use windows::Win32::Foundation::SYSTEMTIME;
use windows::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
use windows::Win32::System::Time::*;

pub const MOST_TASKS: usize = 12;
/// Letters in a note, and in a task or a name.
pub const LONG: usize = 600;
pub const SHORT: usize = 60;
pub const GLASSES: u32 = 8;
/// Minutes of work, of a short rest and of a long one, which comes after four rounds.
const FOCUS: [u32; 3] = [25, 5, 15];

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub enum Mode {
    /// Work and rest in turns.
    Focus,
    /// Counts down once.
    Timer,
    /// Counts up.
    Stopwatch,
}
pub const MODES: [Mode; 3] = [Mode::Focus, Mode::Timer, Mode::Stopwatch];

#[derive(Clone, Copy, PartialEq, Debug, Hash)]
pub struct Timer {
    pub mode: Mode,
    /// How long `Mode::Timer` takes.
    pub minutes: u32,
    /// While it runs: when it ends, or for the stopwatch when it began, in milliseconds since 1970.
    pub running: Option<u64>,
    /// While it stands: milliseconds left, or on the stopwatch.
    pub rest: u64,
    /// Rounds of work and rest so far: even ones are work.
    pub round: u32,
}

#[derive(Clone, PartialEq, Debug, Hash)]
pub struct Task {
    pub done: bool,
    pub text: String,
}

#[derive(Clone, PartialEq, Debug, Hash)]
pub struct Desk {
    pub note: String,
    pub tasks: Vec<Task>,
    pub timer: Timer,
    pub day_name: String,
    /// Year, month and day.
    pub day: [i32; 3],
    /// Indices in `CITIES`.
    pub cities: [usize; 3],
    pub glasses: u32,
    /// The day that `glasses` belongs to.
    pub glasses_day: i32,
    pub monday: bool,
}

/// Names, and what Windows calls their time zones.
pub const CITIES: [(&str, &str); 24] = [
    ("Auckland", "New Zealand Standard Time"), ("Bangkok", "SE Asia Standard Time"), ("Beijing", "China Standard Time"),
    ("Berlin", "W. Europe Standard Time"), ("Cairo", "Egypt Standard Time"), ("Chicago", "Central Standard Time"),
    ("Delhi", "India Standard Time"), ("Denver", "Mountain Standard Time"), ("Dhaka", "Bangladesh Standard Time"),
    ("Dubai", "Arabian Standard Time"), ("Istanbul", "Turkey Standard Time"), ("Johannesburg", "South Africa Standard Time"),
    ("Karachi", "Pakistan Standard Time"), ("Kathmandu", "Nepal Standard Time"), ("Kolkata", "India Standard Time"),
    ("London", "GMT Standard Time"), ("Los Angeles", "Pacific Standard Time"), ("New York", "Eastern Standard Time"),
    ("Paris", "Romance Standard Time"), ("São Paulo", "E. South America Standard Time"), ("Seoul", "Korea Standard Time"),
    ("Singapore", "Singapore Standard Time"), ("Sydney", "AUS Eastern Standard Time"), ("Tokyo", "Tokyo Standard Time"),
];

/// Something kind for every day.
const LINES: [&str; 40] = [
    "Small steps still count.", "Start where you are.", "Done is a lovely word.", "Make room for one good thing.",
    "You have time for this.", "Rest is part of the work.", "Be kind to your future self.", "One thing at a time.",
    "Quiet days grow big things.", "Begin badly, then make it better.", "Look up. The sky changed.", "Your pace is a good pace.",
    "Drink some water, then decide.", "Leave a little better than you found it.", "Curiosity is a good compass.",
    "Nothing blooms all year.", "Finish one thing today.", "Breathe out slowly.", "It can be simple.",
    "Progress is often invisible.", "Say yes to the walk.", "Tidy desk, lighter head.", "Ask the easy question first.",
    "A slow morning is allowed.", "You already did hard things.", "Keep the promise you made to yourself.",
    "Let good enough be good.", "Make something nobody asked for.", "Tomorrow likes a head start.", "Open a window.",
    "Notice what went well.", "Today is a fresh page.", "Trust the next step.", "Call someone you miss.",
    "Learn one new word.", "Less hurry, more care.", "The view is part of the climb.", "Save some light for the evening.",
    "Laugh at least once.", "You are allowed to begin again.",
];

/// What this process knows, and when the file with it was written.
static HELD: Mutex<Option<(Option<SystemTime>, Arc<Desk>)>> = Mutex::new(None);

/// As it was at the last `refresh` or `change`.
pub fn held() -> Arc<Desk> {
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    held.get_or_insert_with(|| (Desk::changed(), Arc::new(Desk::load()))).1.clone()
}

/// Reads the file again if it was written since. Returns whether it was.
pub fn refresh() -> bool {
    let changed = Desk::changed();
    let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
    if held.as_ref().is_some_and(|h| h.0 == changed) {
        return false;
    }
    *held = Some((changed, Arc::new(Desk::load())));
    true
}

/// Changes what is in the file now, so that nothing the other process wrote is lost.
pub fn change(act: impl FnOnce(&mut Desk)) {
    let mut d = if cfg!(test) { (*held()).clone() } else { Desk::load() };
    act(&mut d);
    if !cfg!(test) {
        // Never half a file, whenever the PC goes off
        let new = data_file("desk.new");
        if let Err(e) = fs::write(&new, d.write()).and_then(|_| fs::rename(new, data_file("desk"))) {
            crate::log(&format!("Could not save notes and tasks: {e}"));
        }
    }
    *HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some((Desk::changed(), Arc::new(d)));
}

/// Milliseconds since 1970.
pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Days since 1970, in the calendar we use.
pub fn days([y, m, d]: [i32; 3]) -> i32 {
    let (y, m) = (if m <= 2 { y - 1 } else { y }, (m + 9) % 12);
    let (era, of) = (y.div_euclid(400), y.rem_euclid(400));
    era * 146_097 + of * 365 + of / 4 - of / 100 + (153 * m + 2) / 5 + d - 1 - 719_468
}

pub fn month_days(y: i32, m: i32) -> i32 {
    let next = if m == 12 { [y + 1, 1, 1] } else { [y, m + 1, 1] };
    days(next) - days([y, m, 1])
}

/// 0 is Sunday.
pub fn weekday(day: [i32; 3]) -> i32 {
    (days(day) + 4).rem_euclid(7)
}

pub fn date_of(t: &SYSTEMTIME) -> [i32; 3] {
    [t.wYear as i32, t.wMonth as i32, t.wDay as i32]
}

pub fn today() -> [i32; 3] {
    date_of(&unsafe { GetLocalTime() })
}

pub fn line(day: [i32; 3]) -> &'static str {
    LINES[(days(day) as usize).wrapping_mul(17) % LINES.len()]
}

/// How old the moon is, from 0 (new) over 0.5 (full) to 1.
pub fn moon(day: [i32; 3]) -> f32 {
    // A new moon was on 6 January 2000 at 18:14
    let since = (days(day) - days([2000, 1, 6])) as f64 + 0.5 - 0.76;
    (since / 29.530_588_853).rem_euclid(1.0) as f32
}

pub fn moon_name(age: f32) -> &'static str {
    match (age * 29.53).round() as i32 {
        0 | 1 | 29 | 30 => "New moon",
        2..=6 => "Waxing crescent",
        7 | 8 => "First quarter",
        9..=13 => "Waxing moon",
        14..=16 => "Full moon",
        17..=21 => "Waning moon",
        22 | 23 => "Last quarter",
        _ => "Waning crescent",
    }
}

static ZONES: OnceLock<Vec<Option<DYNAMIC_TIME_ZONE_INFORMATION>>> = OnceLock::new();

/// Windows takes a moment to name all time zones, so another thread asks before they are needed.
pub fn prepare() {
    std::thread::spawn(|| there(0));
}

/// Whether `there` answers at once.
pub fn prepared() -> bool {
    ZONES.get().is_some()
}

/// The time in a city, if Windows knows its zone.
pub fn there(city: usize) -> Option<SYSTEMTIME> {
    let zones = ZONES.get_or_init(|| {
        let mut zones = vec![None; CITIES.len()];
        let mut zone = DYNAMIC_TIME_ZONE_INFORMATION::default();
        for i in 0..400 {
            if unsafe { EnumDynamicTimeZoneInformation(i, &mut zone) } != 0 {
                break;
            }
            let end = zone.TimeZoneKeyName.iter().position(|&c| c == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&zone.TimeZoneKeyName[..end]);
            for (found, _) in zones.iter_mut().zip(CITIES).filter(|(_, city)| city.1 == name) {
                *found = Some(zone);
            }
        }
        zones
    });
    let zone = zones.get(city)?.as_ref()?;
    let mut local = SYSTEMTIME::default();
    unsafe { SystemTimeToTzSpecificLocalTimeEx(Some(zone), &GetSystemTime(), &mut local).ok()? };
    Some(local)
}

impl Timer {
    /// How long this part takes, in milliseconds. 0 for the stopwatch.
    pub fn whole(&self) -> u64 {
        let minutes = match self.mode {
            Mode::Focus if self.round % 2 == 0 => FOCUS[0],
            Mode::Focus => FOCUS[if self.round % 8 == 7 { 2 } else { 1 }],
            Mode::Timer => self.minutes,
            Mode::Stopwatch => 0,
        };
        minutes as u64 * 60_000
    }

    /// Milliseconds left, or on the stopwatch.
    pub fn left(&self, now: u64) -> u64 {
        match (self.running, self.mode) {
            (None, _) => self.rest,
            (Some(began), Mode::Stopwatch) => now.saturating_sub(began),
            (Some(end), _) => end.saturating_sub(now).min(self.whole()),
        }
    }

    /// "24:59", or "1:02:03"
    pub fn text(&self, now: u64) -> String {
        let left = self.left(now);
        // Down to nothing, a second is over when it is over
        let s = if self.mode == Mode::Stopwatch { left / 1000 } else { left.div_ceil(1000) };
        if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{:02}:{:02}", s / 60, s % 60) }
    }

    /// How much of it is over, from 0 to 1. For the stopwatch, of this minute.
    pub fn part(&self, now: u64) -> f32 {
        match self.mode {
            Mode::Stopwatch => (self.left(now) % 60_000) as f32 / 60_000.0,
            _ => 1.0 - self.left(now) as f32 / self.whole().max(1) as f32,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.mode {
            Mode::Focus if self.round % 2 == 0 => "Focus",
            Mode::Focus if self.round % 8 == 7 => "Long break",
            Mode::Focus => "Short break",
            Mode::Timer => "Timer",
            Mode::Stopwatch => "Stopwatch",
        }
    }

    pub fn toggle(&mut self, now: u64) {
        let left = self.left(now);
        self.running = match (self.running, self.mode) {
            (Some(_), _) => {
                self.rest = left;
                None
            }
            (None, Mode::Stopwatch) => Some(now.saturating_sub(self.rest)),
            (None, _) => Some(now + if self.rest == 0 { self.whole() } else { self.rest }),
        };
    }

    /// Back to the start, standing still.
    pub fn reset(&mut self, mode: Mode) {
        (self.mode, self.running, self.round) = (mode, None, 0);
        self.rest = self.whole();
    }

    pub fn over_now(&self) -> bool {
        self.mode != Mode::Stopwatch && self.running.is_some_and(|end| now() >= end)
    }

    /// If its time is over: goes on to what comes next, and returns what to tell the user.
    pub fn over(&mut self, now: u64) -> Option<(&'static str, &'static str)> {
        let end = self.running.filter(|&end| self.mode != Mode::Stopwatch && now >= end)?;
        if self.mode == Mode::Timer {
            self.reset(Mode::Timer);
            return Some(("Time is up", "Your timer has finished."));
        }
        let worked = self.round % 2 == 0;
        self.round += 1;
        // Without a pause, unless the PC slept through it
        let next = if now - end < 60_000 { end } else { now };
        self.running = Some(next + self.whole());
        self.rest = self.whole();
        Some(if worked { ("Time for a break", "Well done. Stand up and look out of the window.") } else { ("Back to it", "The break is over. 25 minutes for one thing.") })
    }
}

impl Default for Desk {
    fn default() -> Self {
        let today = today();
        let mut timer = Timer { mode: Mode::Focus, minutes: 10, running: None, rest: 0, round: 0 };
        timer.reset(Mode::Focus);
        Desk {
            note: String::new(), tasks: Vec::new(), timer,
            day_name: "New Year".into(), day: [today[0] + 1, 1, 1],
            cities: [15, 17, 23], glasses: 0, glasses_day: 0, monday: true,
        }
    }
}

/// One line without anything that could end it early.
fn tidy(text: &str, most: usize) -> String {
    text.chars().filter(|c| !c.is_control()).take(most).collect()
}

impl Desk {
    fn load() -> Self {
        Self::read(&fs::read_to_string(data_file("desk")).unwrap_or_default())
    }

    /// When the file was last changed.
    fn changed() -> Option<SystemTime> {
        fs::metadata(data_file("desk")).ok()?.modified().ok()
    }

    fn read(text: &str) -> Self {
        let mut d = Desk::default();
        let numbers = |v: &str| -> Vec<i64> { v.split(',').filter_map(|n| n.trim().parse().ok()).collect() };
        for line in text.lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            let n = numbers(value);
            match key {
                "note" => {
                    let mut letters = value.chars();
                    let mut note = String::new();
                    while let Some(c) = letters.next() {
                        note.push(if c != '\\' { c } else if letters.next() == Some('n') { '\n' } else { '\\' });
                    }
                    d.note = note.chars().filter(|&c| c == '\n' || !c.is_control()).take(LONG).collect();
                }
                "task" if d.tasks.len() < MOST_TASKS => {
                    if let Some((done, text)) = value.split_once(',') {
                        d.tasks.push(Task { done: done == "1", text: tidy(text, SHORT) });
                    }
                }
                "timer" if n.len() == 5 => {
                    let mode = MODES[n[0].clamp(0, 2) as usize];
                    d.timer = Timer { mode, minutes: n[1].clamp(1, 600) as u32, running: (n[2] > 0).then_some(n[2] as u64), rest: n[3].max(0) as u64, round: n[4].clamp(0, 9999) as u32 };
                    if mode != Mode::Stopwatch {
                        d.timer.rest = d.timer.rest.min(d.timer.whole());
                    }
                }
                "day_name" => d.day_name = tidy(value, SHORT),
                "day" if n.len() == 3 => {
                    let (y, m) = (n[0].clamp(1970, 2999) as i32, n[1].clamp(1, 12) as i32);
                    d.day = [y, m, n[2].clamp(1, month_days(y, m) as i64) as i32];
                }
                "cities" if n.len() == 3 => d.cities = std::array::from_fn(|i| n[i].clamp(0, CITIES.len() as i64 - 1) as usize),
                "glasses" if n.len() == 2 => (d.glasses, d.glasses_day) = (n[0].clamp(0, 99) as u32, n[1].clamp(0, 1 << 30) as i32),
                "monday" => d.monday = value.trim() != "0",
                _ => {}
            }
        }
        d
    }

    fn write(&self) -> String {
        let t = &self.timer;
        let mode = MODES.iter().position(|&m| m == t.mode).unwrap_or(0);
        let mut text = format!("note={}\n", self.note.replace('\\', "\\\\").replace('\n', "\\n"));
        for task in &self.tasks {
            text += &format!("task={},{}\n", task.done as u8, task.text);
        }
        text + &format!(
            "timer={mode},{},{},{},{}\nday_name={}\nday={},{},{}\ncities={},{},{}\nglasses={},{}\nmonday={}\n",
            t.minutes, t.running.unwrap_or(0), t.rest, t.round, self.day_name, self.day[0], self.day[1], self.day[2],
            self.cities[0], self.cities[1], self.cities[2], self.glasses, self.glasses_day, self.monday as u8,
        )
    }

    /// What a click on a widget does to it.
    pub fn act(&mut self, action: crate::widgets::Action) {
        use crate::widgets::Action::*;
        match action {
            Task(n) => {
                if let Some(task) = self.tasks.get_mut(n as usize) {
                    task.done = !task.done;
                }
            }
            Timer => self.timer.toggle(now()),
            Water => self.drink(1),
            Notes | Tasks => {}
        }
    }

    /// Moves the big day: `part` is 0 for the year, 1 for the month and 2 for the day.
    pub fn shift_day(&mut self, part: usize, by: i32) {
        let [mut y, mut m, d] = self.day;
        let mut day = d;
        match part {
            0 => y += by,
            1 => (y, m) = (y + (m - 1 + by).div_euclid(12), (m - 1 + by).rem_euclid(12) + 1),
            _ => day = (d - 1 + by).rem_euclid(month_days(y, m)) + 1,
        }
        y = y.clamp(1970, 2999);
        self.day = [y, m, day.min(month_days(y, m))];
    }

    /// Glasses of water today.
    pub fn drunk(&self, today: [i32; 3]) -> u32 {
        if self.glasses_day == days(today) { self.glasses } else { 0 }
    }

    pub fn drink(&mut self, more: i32) {
        let today = today();
        self.glasses = (self.drunk(today) as i32 + more).clamp(0, 20) as u32;
        self.glasses_day = days(today);
    }

    /// For pictures.
    #[cfg(test)]
    pub fn example(day: [i32; 3]) -> Self {
        let task = |done, text: &str| Task { done, text: text.into() };
        let mut d = Desk {
            note: "Buy flowers for the kitchen\nCall Maya about Sunday\nIdea: a small shelf by the window".into(),
            tasks: vec![task(true, "Water the plants"), task(true, "Send the photos"), task(false, "Book train tickets"), task(false, "Read ten pages")],
            ..Desk::default()
        };
        d.timer.rest = 17 * 60_000 + 24_000;
        (d.glasses, d.glasses_day) = (5, days(day));
        (d.day_name, d.day) = ("Trip to the sea".into(), [2027, 1, 16]);
        d
    }
}

#[cfg(test)]
impl Desk {
    /// As full as it can be, or with nothing in it.
    pub fn extreme(full: bool) -> Self {
        let mut d = Desk { day_name: String::new(), ..Desk::default() };
        if full {
            d.note = "Averylongwordthatdoesnotfitanywhereonasinglelineatall and then some words after it, again and again. ".repeat(6);
            d.note.truncate(LONG);
            d.tasks = (0..MOST_TASKS).map(|n| Task { done: n % 2 == 0, text: "Something that takes many more words to say than fit".into() }).collect();
            d.day_name = "The day when we all go on a very long holiday".into();
            d.day = [1999, 9, 30];
            (d.timer.mode, d.timer.minutes, d.timer.rest, d.cities) = (Mode::Timer, 600, 36_000_000, [11, 13, 19]);
            d.drink(20);
        } else {
            (d.timer.round, d.timer.rest) = (7, 1000);
            d.day = today();
        }
        d
    }
}

/// `SYSTEMTIME` of a day, to have Windows name it.
pub fn time_of([y, m, d]: [i32; 3]) -> SYSTEMTIME {
    SYSTEMTIME { wYear: y as u16, wMonth: m as u16, wDay: d as u16, wDayOfWeek: weekday([y, m, d]) as u16, ..Default::default() }
}

/// A day in the user's language, such as "dddd, d MMMM".
pub fn named(t: &SYSTEMTIME, format: PCWSTR) -> String {
    use windows::Win32::Globalization::{GetDateFormatEx, ENUM_DATE_FORMATS_FLAGS};
    let mut out = [0u16; 80];
    let n = unsafe { GetDateFormatEx(None, ENUM_DATE_FORMATS_FLAGS(0), Some(t), format, Some(&mut out), None) };
    String::from_utf16_lossy(&out[..(n as usize).saturating_sub(1)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar() {
        assert_eq!(days([1970, 1, 1]), 0);
        assert_eq!(days([2000, 3, 1]) - days([2000, 2, 28]), 2);
        assert_eq!(month_days(2100, 2), 28);
        assert_eq!(month_days(2026, 12), 31);
        assert_eq!(weekday([2026, 12, 27]), 0); // a Sunday
        // Known full moons
        for day in [[2026, 3, 3], [2026, 8, 28], [2026, 12, 24]] {
            assert_eq!(moon_name(moon(day)), "Full moon", "{day:?} {}", moon(day));
        }
        assert_eq!(moon_name(moon([2026, 8, 12])), "New moon");
    }

    #[test]
    fn big_day() {
        let mut d = Desk { day: [2027, 1, 31], ..Desk::default() };
        d.shift_day(1, 1);
        assert_eq!(d.day, [2027, 2, 28]);
        d.shift_day(2, 1);
        assert_eq!(d.day, [2027, 2, 1]);
        d.shift_day(1, -2);
        assert_eq!(d.day, [2026, 12, 1]);
    }

    #[test]
    fn desk_file() {
        let mut d = Desk::example(today());
        d.note = "one\\n two\nthree = 3".into();
        d.timer.toggle(5000);
        assert_eq!(Desk::read(&d.write()), d);
        let odd = Desk::read("task=1\ntimer=9,9\nday=2027,2,31\ncities=99,-1,3\nnote=\\\nglasses=-5,1\nrubbish");
        assert_eq!((odd.day, odd.cities, odd.tasks.len()), ([2027, 2, 28], [23, 0, 3], 0));
        assert_eq!(Desk::read(""), Desk::default());
    }

    #[test]
    fn timers() {
        let mut t = Desk::default().timer;
        assert_eq!((t.text(0), t.name()), ("25:00".into(), "Focus"));
        t.toggle(1000);
        assert_eq!(t.text(61_000), "24:00");
        t.toggle(61_000);
        assert_eq!(t.text(999_000), "24:00"); // it stands
        t.toggle(999_000);
        assert!(t.over(999_000 + 23 * 60_000).is_none());
        let end = 999_000 + 24 * 60_000;
        assert_eq!(t.over(end + 300).unwrap().0, "Time for a break");
        assert_eq!((t.name(), t.text(end)), ("Short break", "05:00".into()));
        for _ in 0..6 {
            let end = t.running.unwrap();
            t.over(end);
        }
        assert_eq!((t.name(), t.whole()), ("Long break", 15 * 60_000));
        t.reset(Mode::Timer);
        t.toggle(0);
        assert!(t.over(10 * 60_000).is_some() && t.running.is_none());
        t.reset(Mode::Stopwatch);
        t.toggle(0);
        assert_eq!(t.text(3_723_900), "1:02:03");
        assert!(t.over(u64::MAX).is_none());
    }

    #[test]
    fn cities_are_known() {
        for i in 0..CITIES.len() {
            assert!(there(i).is_some(), "{}", CITIES[i].0);
        }
    }
}
