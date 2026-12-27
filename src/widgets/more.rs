//! The widgets that every wallpaper shares: each is a plan, and a skin makes it belong.
use super::skin::*;
use super::{prelude::*, Action};
use crate::desk::{self, Mode};
use std::f32::consts::TAU;

/// The ground, with what lives on it. `w` and `h` are the widget's size.
fn ground(s: &mut Stage, k: &Skin, w: f32, h: f32) {
    s.size(w, h);
    s.layer("ground", (), [-ROOM, -ROOM, w + 2.0 * ROOM, h + 2.0 * ROOM], &[], |c| (k.ground)(c, [ROOM, ROOM, w, h], k));
}

/// Words on the ground: their layer is as large as the widget.
fn words(s: &mut Stage, k: &Skin, name: &str, says: impl std::hash::Hash, (w, h): (f32, f32), paint: impl FnOnce(&mut Canvas)) {
    s.layer(name, says, [0.0, 0.0, w, h], &[], |c| {
        paint(c);
        if k.edge.1 > 0.0 {
            c.halo(k.edge.0, 7.0, k.edge.1);
        }
    });
}

/// A bar that a level fills.
fn bar(s: &mut Stage, k: &Skin, name: &str, [x, y, w, h]: [f32; 4], by: Level) {
    s.layer(&format!("{name} dim"), (), [x, y, w, h], &[], |c| c.plate(0.0, 0.0, w, h, h / 2.0, faded(k.ink, 0.20)));
    s.layer(&format!("{name} lit"), (), [x, y, w, h], &[Fill { from: Side::Left, by }], |c| c.plate(0.0, 0.0, w, h, h / 2.0, solid(k.accent)));
}

/// The day on a page of its own.
pub fn date(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (196.0, 214.0);
    ground(s, k, w, h);
    let t = desk::time_of(i.day);
    let (name, month) = (desk::named(&t, w!("dddd")), desk::named(&t, w!("MMMM")));
    words(s, k, "date", (i.day, &name, &month), (w, h), |c| {
        c.text(&name, &fit(&name, k.title.at(24.0), w - 36.0), w / 2.0, 46.0, solid(k.accent));
        c.text(&i.day[2].to_string(), &k.number.at(100.0), w / 2.0, 140.0, solid(k.ink));
        c.text(&month, &fit(&month, k.body.at(23.0), w - 36.0), w / 2.0, 188.0, solid(k.soft));
    });
    (k.life)(s, w, h);
}

pub fn calendar(s: &mut Stage, i: &Info, k: &Skin) {
    let [y, m, d] = i.day;
    let first = (desk::weekday([y, m, 1]) - i.desk.monday as i32).rem_euclid(7);
    let count = desk::month_days(y, m);
    let rows = ((first + count + 6) / 7) as f32;
    let (w, h) = (344.0, 112.0 + rows * 38.0);
    ground(s, k, w, h);
    let at = |cell: i32| (41.0 + (cell % 7) as f32 * 43.6, 118.0 + (cell / 7) as f32 * 38.0);
    let title = desk::named(&desk::time_of(i.day), w!("MMMM yyyy"));
    words(s, k, "month", (i.day, i.desk.monday, &title), (w, h), |c| {
        c.text_at(&title, &fit(&title, k.title.at(25.0), w - 48.0), 24.0, 46.0, solid(k.ink), 0.0);
        for n in 0..7 {
            // 4 January 2026 was a Sunday
            let name = desk::named(&desk::time_of([2026, 1, 4 + (n + i.desk.monday as i32) % 7]), w!("ddd"));
            let name: String = name.chars().take(2).collect();
            c.text(&name, &k.title.at(16.0), at(n).0, 82.0, solid(k.soft));
        }
        c.disc(at(first + d - 1), 18.0, solid(k.accent));
        for n in 1..=count {
            let (x, y) = at(first + n - 1);
            let weekend = desk::weekday([i.day[0], m, n]) % 6 == 0;
            let rgb = if n == d { k.on_accent } else if weekend { k.soft } else { k.ink };
            c.text(&n.to_string(), &if n == d { k.title.at(19.0) } else { k.body.at(19.0) }, x, y + 6.8, solid(rgb));
        }
    });
    (k.life)(s, w, h);
}

pub fn notes(s: &mut Stage, i: &Info, k: &Skin) {
    let w = 344.0;
    let f = k.body.at(21.0);
    let empty = i.desk.note.trim().is_empty();
    let lines = if empty { vec!["Write something in the app".to_string()] } else { wrap(i.desk.note.trim_end(), &f, w - 48.0, 9) };
    let h = 74.0 + lines.len().max(3) as f32 * 29.0;
    ground(s, k, w, h);
    s.button(Action::Notes, [0.0, 0.0, w, h]);
    words(s, k, "note", (&lines, empty), (w, h), |c| {
        c.text_at("Notes", &k.title.at(24.0), 24.0, 45.0, solid(k.accent), 0.0);
        for (n, line) in lines.iter().enumerate() {
            c.text_at(line, &f, 24.0, 82.0 + n as f32 * 29.0, solid(if empty { k.soft } else { k.ink }), 0.0);
        }
    });
    (k.life)(s, w, h);
}

pub fn tasks(s: &mut Stage, i: &Info, k: &Skin) {
    let all = &i.desk.tasks;
    let shown = all.len().min(8);
    let more = all.len() - shown;
    let (w, row) = (344.0, 36.0);
    let h = 82.0 + shown.max(2) as f32 * row + if more > 0 { 26.0 } else { 0.0 };
    ground(s, k, w, h);
    let done = all.iter().filter(|t| t.done).count();
    let count = if all.is_empty() { String::new() } else if done == all.len() { "All done".into() } else { format!("{done} of {}", all.len()) };
    words(s, k, "title", (&count, more, h as u32), (w, h), |c| {
        c.text_at("Tasks", &k.title.at(24.0), 24.0, 45.0, solid(k.accent), 0.0);
        c.text_at(&count, &k.body.at(18.0), w - 24.0, 44.0, solid(k.soft), 1.0);
        if all.is_empty() {
            c.text_at("Nothing to do.", &k.body.at(21.0), 24.0, 88.0, solid(k.ink), 0.0);
            c.text_at("Add tasks in the app", &k.body.at(18.0), 24.0, 116.0, solid(k.soft), 0.0);
        }
        if more > 0 {
            c.text_at(&format!("and {more} more"), &k.body.at(18.0), 60.0, h - 22.0, solid(k.soft), 0.0);
        }
    });
    if all.is_empty() {
        s.button(Action::Tasks, [0.0, 0.0, w, h]);
    }
    if more > 0 {
        s.button(Action::Tasks, [10.0, h - 46.0, w - 20.0, 40.0]);
    }
    // Each on its own layer, so that only the one that is ticked changes
    for (n, task) in all.iter().take(shown).enumerate() {
        let y = 62.0 + n as f32 * row;
        s.button(Action::Task(n as u8), [10.0, y, w - 20.0, row]);
        s.layer(&format!("task{n}"), (&task.text, task.done), [0.0, y, w, row], &[], |c| {
            (k.mark)(c, (36.0, row / 2.0), 11.0, task.done, k);
            let f = k.body.at(21.0);
            let text = short(&task.text, &f, w - 84.0);
            let end = 60.0 + crate::clock::width(&text, &f);
            c.text_at(&text, &f, 60.0, row / 2.0 + 7.0, solid(if task.done { k.soft } else { k.ink }), 0.0);
            if task.done {
                c.line((60.0, row / 2.0 + 1.0), (end, row / 2.0 + 1.0), 1.6, solid(k.soft));
            }
            if k.edge.1 > 0.0 {
                c.halo(k.edge.0, 7.0, k.edge.1);
            }
        });
    }
    (k.life)(s, w, h);
}

pub fn timer(s: &mut Stage, i: &Info, k: &Skin) {
    let t = &i.desk.timer;
    let focus = t.mode == Mode::Focus;
    let (w, h) = (324.0, if focus { 204.0 } else { 178.0 });
    ground(s, k, w, h);
    let running = t.running.is_some();
    s.button(Action::Timer, [0.0, 0.0, w, h]);
    words(s, k, "name", (t.name(), running, focus, t.round % 8), (w, h), |c| {
        c.text_at(t.name(), &k.title.at(24.0), 24.0, 45.0, solid(k.accent), 0.0);
        // What a click does
        let (x, y) = (w - 42.0, 37.0);
        c.disc((x, y), 18.0, solid(k.accent));
        if running {
            for dx in [-6.4, 1.8] {
                c.plate(x + dx, y - 7.5, 4.6, 15.0, 1.4, solid(k.on_accent));
            }
        } else {
            c.poly(&[(x - 5.0, y - 8.0), (x - 5.0, y + 8.0), (x + 8.5, y)], solid(k.on_accent));
        }
        for n in 0..if focus { 4 } else { 0 } {
            (k.mark)(c, (31.0 + n as f32 * 23.0, h - 28.0), 6.5, n < t.round % 8 / 2 + t.round % 2, k);
        }
        if focus {
            c.text_at("4 rounds, then a long break", &fit("4 rounds, then a long break", k.body.at(16.0), 180.0), w - 24.0, h - 22.0, solid(k.soft), 1.0);
        }
    });
    // Every number has a place and a layer of its own: nothing jumps, and only what changes is painted
    let text = t.text(i.ms);
    let zeros: String = text.chars().map(|c| if c == ':' { ':' } else { '0' }).collect();
    let f = fit(&zeros, k.number.at(if zeros.len() > 5 { 62.0 } else { 78.0 }), w - 48.0);
    let (wide, colon) = (crate::clock::width("0", &f), crate::clock::width(":", &f));
    let mut x = 24.0;
    for (n, ch) in text.chars().enumerate() {
        let step = if ch == ':' { colon } else { wide } + f.tracking;
        s.layer(&format!("digit{n}"), (ch, text.len()), [x - 8.0, 54.0, step + 16.0, 86.0], &[Tick], |c| {
            c.text(&ch.to_string(), &f, 8.0 + step / 2.0, 64.0, solid(k.ink));
            if k.edge.1 > 0.0 {
                c.halo(k.edge.0, 7.0, k.edge.1);
            }
        });
        x += step;
    }
    bar(s, k, "time", [24.0, 142.0, w - 48.0, 8.0], Level::Timer);
    (k.life)(s, w, h);
}

pub fn countdown(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (300.0, 196.0);
    ground(s, k, w, h);
    let left = desk::days(i.desk.day) - desk::days(i.day);
    let name = if i.desk.day_name.trim().is_empty() { "The big day" } else { i.desk.day_name.trim() };
    let (number, about) = match left {
        0 => ("Today".to_string(), "It is here!"),
        1 => ("1".into(), "day to go"),
        n if n > 0 => (n.to_string(), "days to go"),
        -1 => ("1".into(), "day ago"),
        n => ((-n).to_string(), "days ago"),
    };
    let when = desk::named(&desk::time_of(i.desk.day), w!("d MMMM yyyy"));
    words(s, k, "day", (name, &number, about, &when), (w, h), |c| {
        let title = k.title.at(24.0);
        c.text_at(&short(name, &title, w - 48.0), &title, 24.0, 45.0, solid(k.accent), 0.0);
        let f = fit(&number, k.number.at(92.0), if left == 0 { w - 48.0 } else { 150.0 });
        c.text_at(&number, &f, 22.0, 132.0, solid(k.ink), 0.0);
        let end = 34.0 + crate::clock::width(&number, &f);
        if left != 0 {
            c.text_at(about, &fit(about, k.body.at(22.0), w - 18.0 - end), end, 131.0, solid(k.ink), 0.0);
        }
        c.text_at(&when, &fit(&when, k.body.at(19.0), w - 48.0), 24.0, 170.0, solid(k.soft), 0.0);
    });
    (k.life)(s, w, h);
}

pub fn world(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, row) = (324.0, 56.0);
    let h = 28.0 + 3.0 * row;
    ground(s, k, w, h);
    let rows: Vec<(&str, String, &str, bool)> = i.desk.cities.iter().map(|&city| {
        let name = desk::CITIES[city].0;
        let Some(t) = desk::there(city) else { return (name, "–".into(), "", true) };
        let day = match desk::days(desk::date_of(&t)) - desk::days(desk::today()) {
            0 => "Today",
            d if d > 0 => "Tomorrow",
            _ => "Yesterday",
        };
        (name, i.now.of(&t), day, (6..18).contains(&t.wHour))
    }).collect();
    words(s, k, "cities", &rows, (w, h), |c| {
        for (n, (name, time, day, sun)) in rows.iter().enumerate() {
            let y = 14.0 + n as f32 * row;
            if n > 0 {
                c.block(24.0, y, w - 48.0, 1.2, faded(k.ink, 0.16));
            }
            // The sun is up there, or the moon
            let at = (36.0, y + row / 2.0);
            if *sun {
                c.disc(at, 7.0, solid(k.accent));
                for a in 0..8 {
                    let (sin, cos) = (a as f32 * TAU / 8.0).sin_cos();
                    c.line((at.0 + cos * 10.0, at.1 + sin * 10.0), (at.0 + cos * 12.5, at.1 + sin * 12.5), 1.8, solid(k.accent));
                }
            } else {
                c.shape(solid(k.soft), |x, y| ((x - at.0).hypot(y - at.1) - 10.0).max(9.0 - (x - at.0 - 5.0).hypot(y - at.1 + 3.5)));
            }
            c.text_at(name, &fit(name, k.title.at(21.0), 120.0), 60.0, y + 26.0, solid(k.ink), 0.0);
            c.text_at(day, &k.body.at(16.0), 60.0, y + 45.0, solid(k.soft), 0.0);
            c.text_at(time, &fit(time, k.number.at(36.0), 128.0), w - 24.0, y + 40.0, solid(k.ink), 1.0);
        }
    });
    (k.life)(s, w, h);
}

pub fn moon(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (214.0, 246.0);
    ground(s, k, w, h);
    let age = desk::moon(i.day);
    let (name, full) = (desk::moon_name(age), ((0.5 - age).rem_euclid(1.0) * 29.53).round() as i32);
    let about = match full {
        0 | 30 => "Look up tonight".to_string(),
        1 => "Full tomorrow".into(),
        n => format!("Full in {n} days"),
    };
    s.layer("moon", (age * 500.0) as i32, [27.0, 10.0, 160.0, 160.0], &[Breathe { low: 0.90, seconds: 8.0, phase: 0.0 }], |c| {
        let (at, r) = (80.0, 56.0);
        c.disc((at, at), r, solid(0x2A2F3E));
        let mut lit = c.another();
        lit.disc((at, at), r, Paint { top: 0xFFFBEE, bottom: 0xE6DEC8, alpha: 1.0 });
        for (x, y, q) in [(-20.0, -14.0, 13.0), (12.0, -26.0, 8.0), (18.0, 12.0, 15.0), (-14.0, 24.0, 9.0), (-34.0, 10.0, 6.0)] {
            lit.disc((at + x, at + y), q, faded(0xBDB49E, 0.42));
        }
        // The edge of the shadow is half an ellipse
        let bulge = (age * TAU).cos();
        lit.mask(|x, y| {
            let half = (r * r - (y - at).powi(2)).max(0.0).sqrt();
            let d = if age < 0.5 { x - at - half * bulge } else { at - half * bulge - x };
            (d / 1.6 + 0.5).clamp(0.0, 1.0)
        });
        c.lay(&lit);
        c.halo(0xFFF1CF, 16.0, 0.5 * (1.0 - bulge) / 2.0);
    });
    words(s, k, "phase", (name, &about), (w, h), |c| {
        c.text(name, &fit(name, k.title.at(22.0), w - 32.0), w / 2.0, 194.0, solid(k.ink));
        c.text(&about, &fit(&about, k.body.at(18.0), w - 32.0), w / 2.0, 220.0, solid(k.soft));
    });
    (k.life)(s, w, h);
}

pub fn year(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (344.0, 172.0);
    ground(s, k, w, h);
    let [y, m, d] = i.day;
    let (all, over) = (desk::days([y + 1, 1, 1]) - desk::days([y, 1, 1]), desk::days(i.day) - desk::days([y, 1, 1]) + 1);
    let left = all - over;
    let about = if left == 0 { "The last day".to_string() } else { format!("{left} day{} left", if left == 1 { "" } else { "s" }) };
    let percent = format!("{}%", over * 100 / all);
    words(s, k, "year", i.day, (w, h), |c| {
        c.text_at(&y.to_string(), &k.title.at(24.0), 24.0, 45.0, solid(k.accent), 0.0);
        c.text_at(&about, &k.body.at(18.0), w - 24.0, 44.0, solid(k.soft), 1.0);
        c.text_at(&percent, &k.number.at(58.0), 22.0, 108.0, solid(k.ink), 0.0);
        // A mark for every month
        for n in 1..=12 {
            let x = 31.0 + (n - 1) as f32 * 25.6;
            if n == m {
                let part = d as f32 / desk::month_days(y, m) as f32;
                c.disc((x, 140.0), 8.5, faded(k.ink, 0.22));
                c.disc((x, 140.0), 8.5 * part.max(0.25).sqrt(), solid(k.accent));
            } else {
                (k.mark)(c, (x, 140.0), 6.9, n < m, k);
            }
        }
    });
    (k.life)(s, w, h);
}

pub fn water(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (324.0, 172.0);
    ground(s, k, w, h);
    s.button(Action::Water, [0.0, 0.0, w, h]);
    let drunk = i.desk.drunk(i.day);
    let about = if drunk >= desk::GLASSES { "Well done today".to_string() } else { format!("{drunk} of {} glasses", desk::GLASSES) };
    words(s, k, "title", &about, (w, h), |c| {
        c.text_at("Water", &k.title.at(24.0), 24.0, 45.0, solid(k.accent), 0.0);
        c.text_at(&about, &k.body.at(18.0), w - 24.0, 44.0, solid(k.soft), 1.0);
        c.text_at("Click after each glass", &k.body.at(17.0), 24.0, h - 22.0, solid(k.soft), 0.0);
    });
    for n in 0..desk::GLASSES {
        let area = [20.0 + n as f32 * 35.6, 62.0, 36.0, 60.0];
        // A glass: a little narrower at its foot
        let shape = |x: f32, y: f32, by: f32| ((x - 18.0).abs() - 13.0 + by + (y - 6.0) * 0.09).max(6.0 + by - y).max(y - 52.0 + by);
        // All the water it can hold; the graphics card shows as much of it as there is
        s.layer(&format!("water{n}"), k.accent, area, &[super::Motion::Pour { glass: n, empty: 52.0, full: 17.0 }], |c| {
            c.shape(Paint { top: mix(k.accent, 0xFFFFFF, 0.25), bottom: k.accent, alpha: 1.0 }, |x, y| shape(x, y, 3.0));
        });
        s.layer(&format!("glass{n}"), (), area, &[], |c| {
            c.shape(faded(k.ink, 0.16), |x, y| shape(x, y, 0.0));
            c.shape(faded(k.ink, 0.62), |x, y| { let d = shape(x, y, 0.0); d.max(-1.7 - d) });
        });
    }
    (k.life)(s, w, h);
}

pub fn line(s: &mut Stage, i: &Info, k: &Skin) {
    let f = k.title.at(27.0);
    let text = desk::line(i.day);
    // As narrow as it can be without another line, so that both lines are about as long
    let count = wrap(text, &f, 330.0, 3).len();
    let most = (0..24).map(|n| 330.0 - n as f32 * 8.0).take_while(|&w| wrap(text, &f, w, 3).len() == count).last().unwrap_or(330.0);
    let lines = wrap(text, &f, most, 3);
    let wide = lines.iter().map(|l| crate::clock::width(l, &f)).fold(0.0, f32::max);
    let (w, h) = (wide.max(200.0) + 64.0, 48.0 + lines.len() as f32 * 36.0);
    ground(s, k, w, h);
    words(s, k, "line", text, (w, h), |c| {
        for (n, line) in lines.iter().enumerate() {
            c.text(line, &f, w / 2.0, 54.0 + n as f32 * 36.0, solid(k.ink));
        }
    });
    (k.life)(s, w, h);
}

/// What the wallpaper uses, in the common styles.
pub fn usage(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (344.0, 170.0);
    ground(s, k, w, h);
    let used = i.used();
    words(s, k, "names", (), (w, h), |c| {
        for (n, name) in ["Graphics", "Processor", "Memory"].into_iter().enumerate() {
            c.text_at(name, &k.title.at(19.0), 24.0, 45.0 + n as f32 * 45.0, solid(k.ink), 0.0);
        }
    });
    for (n, by) in [Level::Graphics, Level::Processor, Level::Memory].into_iter().enumerate() {
        let y = 45.0 + n as f32 * 45.0;
        s.layer(&format!("used{n}"), &used[n], [w - 150.0, y - 22.0, 130.0, 30.0], &[], |c| {
            c.text_at(&used[n], &k.body.at(18.0), 126.0, 22.0, solid(k.soft), 1.0);
            if k.edge.1 > 0.0 {
                c.halo(k.edge.0, 6.0, k.edge.1);
            }
        });
        bar(s, k, &format!("bar{n}"), [24.0, y + 9.0, w - 48.0, 8.0], by);
    }
    (k.life)(s, w, h);
}

pub fn battery(s: &mut Stage, i: &Info, k: &Skin) {
    let (w, h) = (264.0, 148.0);
    ground(s, k, w, h);
    let (charge, power, low) = (i.charge(), i.power(), i.low());
    words(s, k, "charge", (&charge, power), (w, h), |c| {
        c.text_at(&charge, &k.number.at(56.0), 22.0, 70.0, solid(k.ink), 0.0);
        c.text_at(power, &fit(power, k.body.at(18.0), 100.0), w - 24.0, 68.0, solid(k.soft), 1.0);
        c.frame(24.0, 90.0, 202.0, 34.0, 9.0, 2.2, faded(k.ink, 0.75));
        c.plate(229.0, 99.0, 6.0, 16.0, 3.0, faded(k.ink, 0.75));
    });
    s.layer("full", low, [29.0, 95.0, 192.0, 24.0], &[Fill { from: Side::Left, by: Level::Battery }, Shine { seconds: 9.0, phase: 0.4 }], |c| {
        c.plate(0.0, 0.0, 192.0, 24.0, 5.0, solid(if low { 0xE8503A } else { k.accent }));
    });
    (k.life)(s, w, h);
}
