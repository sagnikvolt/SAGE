//! Which wallpapers the page shows: favourites and collections; and how much work each is for the computer.
use super::*;

/// The collections. A wallpaper may be in several, and has to be in one at least.
pub const SHELVES: [(&str, &[&str]); 7] = [
    ("All", &[]),
    ("Favourites", &[]),
    ("Nature", &["Glacier Milk", "Gull Point", "Matcha Valley", "Olive Summer", "Poppy Diary", "Wisteria Rain", "Lotus Hour", "Daisy Chain", "Aurora", "Sunset", "Moonlit Sea", "Snowfall", "Fireflies", "Sakura", "Reef", "Sky Isles", "Konoha Sunset", "Moonlit Forest"]),
    ("Calm", &["Saffron Dunes", "Wild Oats", "Porcelain", "Rose Organza", "Pearl Bath", "Malachite", "Papillon", "Silk", "Rainy Window", "Moonlit Sea", "Snowfall", "Fireflies", "Aurora", "Night Train", "Wanderer"]),
    ("Space", &["Opal Orbit", "Cloud Cradle", "Starwhale", "Gold Eclipse", "Perseid", "Galaxy", "Cosmos", "Aurora"]),
    ("Adventure", &["Sunday Balloons", "Wish Festival", "Sheep War", "Wanderer", "Sentinel", "Blockbound", "Midnight Pursuit", "Pixel Quest", "Thousand Sunny", "Crowfall", "Night Train", "Sky Isles"]),
    ("City lights", &["Catnap", "Cafe Apricot", "Canal Glass", "Blue Roofs", "Neon Drive", "Night Train", "Rainy Window", "Midnight Pursuit"]),
];
/// The best looking first: three judges marked 100 pictures without names, each alone, twice and in orders of their own.
/// The five of the personal build were not voted on: they come last.
const ORDER: &[&str] = &[
    "Greenhouse Nap", "Jellyfish Ballroom", "Bookshop Rain", "Sky Isles", "Lantern River",
    "Starwhale", "Catnap", "Library Loft", "Balcony Stars", "Potion Kitchen",
    "Koi Dream", "Maple Tea House", "Moon Garden", "Wish Festival", "Swan Lake",
    "Glass Garden", "Lavender Evening", "First Snow", "Umbrella Street", "Butterfly Grove",
    "Ice Palace", "Coral Lagoon", "Summer Hill", "Winter Cabin", "Ribbon Aurora",
    "Star Shepherd", "Study Rain", "Tulip Mill", "Canal Glass", "Rooftop Dusk",
    "Crystal Cave", "Seaside Window", "Wisteria Rain", "Papercut Moon", "Gull Point",
    "Carousel Night", "Night Train", "Blue Roofs", "Kitten Cafe", "Peony Vanity",
    "Bunny Meadow", "Cafe Apricot", "Mushroom Village", "Zodiac Sky", "Matcha Valley",
    "Snow Spring", "Origami Cranes", "Hydrangea Steps", "Cherry Tram", "Cloud Train",
    "Flower Boat", "Ink Koi", "Stained Rose", "Rose Carriage", "Ballet Morning",
    "Moon Phases", "Stitched Meadow", "Olive Summer", "Kintsugi", "Strawberry Picnic",
    "Sunflower Road", "Watercolour Bloom", "Poppy Diary", "Saffron Dunes", "Desert Stars",
    "Daisy Chain", "Wild Oats", "Papillon", "Lace Mandala", "Pearl Bath",
    "Liquid Pearl", "Gold Eclipse", "Marble Tide", "Sakura", "Cloud Cradle",
    "Glacier Milk", "Blush Bokeh", "Malachite", "Sunday Balloons", "Perseid",
    "Moonlit Sea", "Rose Organza", "Opal Orbit", "Aurora", "Galaxy",
    "Snowfall", "Neon Drive", "Rainy Window", "Wanderer", "Fireflies",
    "Blockbound", "Lotus Hour", "Cosmos", "Reef", "Sunset",
    "Midnight Pursuit", "Sentinel", "Silk", "Porcelain", "Sheep War",
    "Konoha Sunset", "Crowfall", "Moonlit Forest", "Thousand Sunny", "Pixel Quest",
];
/// The wallpapers of this build in that order. New ones, on which nobody voted yet, come last.
static BEST: std::sync::LazyLock<Vec<usize>> = std::sync::LazyLock::new(|| {
    let mut all: Vec<usize> = (0..SCENES.len()).collect();
    all.sort_by_key(|&scene| ORDER.iter().position(|&name| name == SCENES[scene].0).unwrap_or(ORDER.len()));
    all
});
#[cfg(test)]
pub fn best() -> &'static [usize] {
    &BEST
}
/// All wallpapers in the order in which they are needed: the one that is on, and then as they lie on the page.
pub fn first(on: usize) -> Vec<usize> {
    std::iter::once(on).chain(BEST.iter().copied().filter(|&scene| scene != on)).collect()
}
pub const LIKED: usize = 1;
/// The height of their row, with the room below it.
pub const HIGH: f32 = 46.0;

/// How long the graphics card works on one picture, in hundredths of a millisecond: `gfx::effort_of_scenes` measured it.
/// Another computer takes longer or shorter, but the order stays about the same.
const EFFORT: [(&str, u32); 50] = [
    ("Aurora", 234), ("Silk", 209), ("Sunset", 97), ("Rainy Window", 123), ("Galaxy", 205), ("Moonlit Sea", 117), ("Snowfall", 272),
    ("Fireflies", 342), ("Neon Drive", 36), ("Sakura", 412), ("Cosmos", 161), ("Pixel Quest", 83), ("Sheep War", 311), ("Reef", 212),
    ("Night Train", 161), ("Wanderer", 233), ("Sentinel", 148), ("Sky Isles", 331), ("Thousand Sunny", 46), ("Konoha Sunset", 33),
    ("Moonlit Forest", 184), ("Blockbound", 86), ("Midnight Pursuit", 103), ("Crowfall", 134),
    ("Glacier Milk", 456),
    ("Saffron Dunes", 196),
    ("Gull Point", 171),
    ("Matcha Valley", 99),
    ("Sunday Balloons", 344),
    ("Olive Summer", 92),
    ("Poppy Diary", 150),
    ("Wisteria Rain", 222),
    ("Lotus Hour", 306),
    ("Daisy Chain", 183),
    ("Wild Oats", 85),
    ("Catnap", 113),
    ("Cafe Apricot", 42),
    ("Canal Glass", 41),
    ("Blue Roofs", 199),
    ("Wish Festival", 163),
    ("Opal Orbit", 138),
    ("Cloud Cradle", 256),
    ("Starwhale", 211),
    ("Gold Eclipse", 141),
    ("Perseid", 213),
    ("Porcelain", 99),
    ("Rose Organza", 66),
    ("Pearl Bath", 186),
    ("Malachite", 108),
    ("Papillon", 210),
];

/// 0 for little work, 1 for some, 2 for the most.
pub fn effort(scene: usize) -> usize {
    match EFFORT.iter().find(|e| e.0 == SCENES[scene].0).map_or(crate::more(scene).map_or(200, |m| m.effort), |e| e.1) {
        ..=130 => 0,
        ..=250 => 1,
        _ => 2,
    }
}
pub const POWER: [&str; 3] = ["Low power", "Medium power", "High power"];
pub const POWER_LONG: [&str; 3] = ["Uses very little power", "Uses a little power", "Uses the most power, best when plugged in"];

fn lies_on(scene: usize, shelf: usize) -> bool {
    SHELVES[shelf].1.contains(&SCENES[scene].0) || crate::more(scene).is_some_and(|m| m.shelves.contains(&SHELVES[shelf].0))
}

impl App {
    /// The wallpapers that are shown, the best looking first.
    pub(super) fn on_shelf(&self) -> Vec<usize> {
        BEST.iter().copied().filter(|&scene| match self.shelf {
            0 => true,
            LIKED => self.settings.liked >> scene & 1 != 0,
            shelf => lies_on(scene, shelf),
        }).collect()
    }

    /// Makes it a favourite, or no longer.
    pub(super) fn like(&mut self, scene: usize) {
        self.switch(shell::ID_LIKE + scene as u32, self.settings.liked >> scene & 1 == 0);
    }

    /// The row above the cards. Returns how high it is.
    pub(super) fn shelves(&mut self, width: f32, y: f32, bottom: f32) -> f32 {
        const TALL: f32 = 32.0;
        let words: Vec<f32> = SHELVES.iter().map(|s| self.wide_of(s.0, &self.fonts.centered)).collect();
        // Closer together in a narrow window
        let total: f32 = words.iter().sum();
        let room = ((width - 2.0 * PAD - total - 6.0 * (SHELVES.len() - 1) as f32) / SHELVES.len() as f32).clamp(10.0, 30.0);
        let edge = ((y - 14.0) / (TOP - 6.0)).clamp(0.0, 1.0) * ((bottom + 6.0 - y) / 24.0).clamp(0.0, 1.0);
        let here = if self.motion.still { 1.0 } else { settle((self.tab_age - 0.02) / 0.28) };
        self.motion.moving |= here < 1.0;
        self.veil = edge * here;
        let mut x = PAD;
        for (i, (name, _)) in SHELVES.iter().enumerate() {
            let r = rect(x, y, words[i] + room, TALL);
            x = r.right + 6.0;
            let response = self.widget(r);
            let on = self.motion.ease(key("shelf", i), (self.shelf == i) as u8 as f32, 14.0);
            let hover = self.motion.ease(key("shelf over", i), response.hover as u8 as f32, 16.0);
            self.fill(r, TALL / 2.0, blend(PANEL, 0xFFFFFF, 0.06 + 0.10 * hover), 0.72);
            self.fill(r, TALL / 2.0, self.accent, on);
            self.outline(grow(r, -0.5), TALL / 2.0 - 0.5, 1.0, 0xFFFFFF, (0.13 + 0.12 * hover) * (1.0 - on));
            self.text(name, &self.fonts.centered, r, blend(TEXT, self.on_accent(), on));
            self.focus_ring(r, TALL / 2.0, &response);
            if response.clicked && self.shelf != i {
                self.shelf = i;
                self.cards = [Card::default(); CARDS];
                self.tab_age = self.tab_age.min(0.29).max(0.25); // the cards arrive row by row
                self.scroll_to = 0.0;
            }
        }
        self.veil = 1.0;
        HIGH
    }

    /// Instead of the cards, where there are none yet.
    pub(super) fn empty_shelf(&mut self, width: f32, y: f32) {
        self.text(icon::HEART[0], &self.fonts.drop, rect(0.0, y + 8.0, width, 34.0), self.accent);
        self.text("No favourites yet. Point at a wallpaper and click its heart.", &self.fonts.centered, rect(0.0, y + 44.0, width, 26.0), TEXT);
    }

    /// The heart in the corner of a card. It is no stop for the keyboard, which has the letter F. Returns whether it was clicked.
    pub(super) fn heart(&mut self, scene: usize, card: D2D_RECT_F, near: f32) -> bool {
        let r = rect(card.right - 40.0, card.top + 8.0, 32.0, 32.0);
        let clip = self.clip;
        let inside = |p: Point| contains(&r, p) && clip.map_or(true, |c| contains(&c, p));
        let over = self.input.mouse.is_some_and(inside);
        let liked = self.settings.liked >> scene & 1 != 0;
        let on = self.motion.ease(key("heart on", scene), liked as u8 as f32, 14.0);
        let hover = self.motion.ease(key("heart over", scene), over as u8 as f32, 16.0);
        let (jump, _) = self.motion.bounce(key("heart", scene), liked as u8 as f32, 18.0, 0.5);
        let there = near.max(on);
        if there > 0.01 {
            let veil = self.veil;
            self.veil *= there;
            let by = 1.0 * hover + 3.0 * (jump - on).clamp(-0.5, 0.6);
            self.fill(grow(r, by), 17.0, 0x0B0D12, 0.52 + 0.18 * hover);
            self.text(icon::HEART[liked as usize], &self.fonts.icon, D2D_RECT_F { top: r.top + 1.0, ..r }, blend(TEXT, self.accent, on));
            self.veil = veil;
        }
        self.input.click.is_some_and(|(down, up)| inside(down) && inside(up))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wallpaper_is_somewhere() {
        for (scene, (name, _)) in SCENES.iter().enumerate() {
            assert!((2..SHELVES.len()).any(|shelf| lies_on(scene, shelf)), "{name} is in no collection");
            let voted = ORDER.iter().filter(|&o| o == name).count();
            assert!(voted == 1, "{name} has no place in the order, or two");
            assert!(EFFORT.iter().any(|e| e.0 == *name) || crate::more(scene).is_some(), "{name} was not measured");
            assert_eq!(SCENES.iter().filter(|s| s.0 == *name).count(), 1, "two are called {name}");
        }
        for m in crate::MORE {
            assert!(m.shelves.iter().all(|s| SHELVES[2..].iter().any(|x| x.0 == *s)), "{}: no such collection", m.name);
            assert!(m.day.iter().all(|d| crate::day::PARTS.iter().any(|p| p.name == *d)), "{}: no such part of the day", m.name);
        }
        for shelf in 2..SHELVES.len() {
            assert!((0..SCENES.len()).filter(|&s| lies_on(s, shelf)).count() >= 2, "{} is nearly empty", SHELVES[shelf].0);
        }
        for level in 0..3 {
            assert!((0..SCENES.len()).any(|s| effort(s) == level));
        }
    }
}
