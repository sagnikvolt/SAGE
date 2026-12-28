//! The wallpaper that fits the hour: bright by day, warm in the evening, dark and calm at night.
use crate::{desk, Settings, SCENES};
use windows::Win32::System::SystemInformation::GetLocalTime;

pub struct Part {
    pub name: &'static str,
    /// The hour at which it begins.
    pub from: i32,
    scenes: &'static [&'static str],
}

pub const PARTS: [Part; 4] = [
    Part { name: "Morning", from: 6, scenes: &["Sakura", "Sky Isles", "Moonlit Forest", "Glacier Milk", "Matcha Valley", "Poppy Diary", "Wisteria Rain", "Daisy Chain", "Cafe Apricot", "Porcelain"] },
    Part { name: "Afternoon", from: 12, scenes: &["Sheep War", "Wanderer", "Pixel Quest", "Thousand Sunny", "Gull Point", "Sunday Balloons", "Olive Summer", "Blue Roofs", "Pearl Bath", "Papillon"] },
    Part { name: "Evening", from: 17, scenes: &["Sunset", "Silk", "Konoha Sunset", "Saffron Dunes", "Wild Oats", "Canal Glass", "Wish Festival", "Cloud Cradle", "Rose Organza"] },
    Part { name: "Night", from: 21, scenes: &["Moonlit Sea", "Galaxy", "Night Train", "Aurora", "Fireflies", "Lotus Hour", "Catnap", "Opal Orbit", "Starwhale", "Gold Eclipse", "Perseid", "Malachite"] },
];

/// Which part of which day it is, in one number. The night goes on after midnight.
fn at(day: [i32; 3], hour: i32) -> u32 {
    let days = desk::days(day) - (hour < PARTS[0].from) as i32;
    let part = PARTS.iter().rposition(|p| hour >= p.from).unwrap_or(PARTS.len() - 1);
    days as u32 * PARTS.len() as u32 + part as u32
}

pub fn now() -> u32 {
    let t = unsafe { GetLocalTime() };
    at(desk::date_of(&t), t.wHour as i32)
}

pub fn part_of(slot: u32) -> usize {
    slot as usize % PARTS.len()
}

/// The wallpaper for a part of a day. Each day it is the next one that fits.
pub fn scene(slot: u32) -> usize {
    let part = &PARTS[part_of(slot)];
    let more = crate::MORE.iter().filter(|m| m.day.contains(&part.name)).map(|m| &m.name);
    let fits: Vec<usize> = part.scenes.iter().chain(more).filter_map(|n| SCENES.iter().position(|s| s.0 == *n)).collect();
    // Only those whose painting is there; all of them if that is none
    let there: Vec<usize> = fits.iter().copied().filter(|&s| crate::paintings::here(s)).collect();
    let fits = if there.is_empty() { fits } else { there };
    fits[slot as usize / PARTS.len() % fits.len()]
}

/// The wallpapers of the day that `slot` belongs to.
pub fn plan(slot: u32) -> [usize; PARTS.len()] {
    let first = slot - part_of(slot) as u32;
    std::array::from_fn(|i| scene(first + i as u32))
}

impl Settings {
    /// Changes the wallpaper when another part of the day has begun. One that was chosen by hand stays until then.
    pub fn follow_day(&mut self, slot: u32) -> bool {
        if !self.auto || self.auto_slot == slot {
            return false;
        }
        crate::paintings::refresh();
        (self.auto_slot, self.scene) = (slot, scene(slot));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DAY: [i32; 3] = [2026, 12, 27];

    #[test]
    fn parts_of_the_day() {
        for (hour, part) in [(0, 3), (5, 3), (6, 0), (11, 0), (12, 1), (16, 1), (17, 2), (20, 2), (21, 3), (23, 3)] {
            assert_eq!(part_of(at(DAY, hour)), part, "{hour}");
        }
        // Nothing changes at midnight, and the day goes on through a new year
        assert_eq!(at(DAY, 23), at([2026, 12, 28], 3));
        assert_eq!(at([2026, 12, 31], 22), at([2027, 1, 1], 5));
        assert_eq!(at([2026, 12, 31], 22) + 1, at([2027, 1, 1], 6));
    }

    #[test]
    fn every_part_has_wallpapers() {
        for slot in at(DAY, 6)..at(DAY, 6) + 60 {
            let name = SCENES[scene(slot)].0;
            let part = &PARTS[part_of(slot)];
            assert!(part.scenes.contains(&name) || crate::more(scene(slot)).is_some_and(|m| m.day.contains(&part.name)));
            assert_ne!(scene(slot), scene(slot + PARTS.len() as u32), "the same two days running");
        }
    }

    #[test]
    fn a_choice_stays_until_the_next_part() {
        let mut s = Settings::load();
        assert!(!s.auto && !s.follow_day(at(DAY, 9)));
        s.auto = true;
        assert!(s.follow_day(at(DAY, 9)) && !s.follow_day(at(DAY, 10)));
        s.scene = 4;
        assert!(!s.follow_day(at(DAY, 11)) && s.scene == 4);
        assert!(s.follow_day(at(DAY, 12)) && s.scene == plan(at(DAY, 9))[1]);
        // The window and the wallpaper agree about it
        let mut copy = Settings::load();
        copy.unpack_bars(s.pack_bars());
        (0..crate::MASKS).for_each(|i| copy.unpack_mask(i, s.pack_mask(i)));
        assert!(copy.auto && copy.bars == s.bars);
    }
}
