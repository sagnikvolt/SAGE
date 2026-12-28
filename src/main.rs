//! SAGE, the Sagnik Advanced Graphics Engine. A low-memory animated wallpaper: one GPU shader drawn behind the desktop icons.
#![windows_subsystem = "windows"]

mod clock;
mod day;
mod desk;
mod gallery;
mod gfx;
mod name;
mod paintings;
mod shell;
mod store;
mod update;
mod usage;
mod widgets;

use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::{fs, path::PathBuf, time::Instant};
use windows::core::{w, Result, PCWSTR};
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::*;
use windows::Win32::System::SystemServices::GUID_CONSOLE_DISPLAY_STATE;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

// `extras` is set by build.rs when the private scenes are there. They are not in the public code.
/// A wallpaper from `src/more`; see `more` in build.rs.
pub struct More {
    pub name: &'static str,
    shader: &'static [u8],
    pub shelves: &'static [&'static str],
    pub day: &'static [&'static str],
    pub effort: u32,
    /// Paper, ink, accent and trim of its widgets, and whether these are dark.
    pub print: (u32, u32, u32, u32, bool),
    pub dial: usize,
    /// Where the clock goes, and the side for the other widgets.
    pub spot: (f32, f32),
    pub calm: f32,
    /// Which of the drawn seals its widgets carry.
    pub stamp: usize,
}
include!(concat!(env!("OUT_DIR"), "/more.rs"));

const FIRST: usize = if cfg!(extras) { 50 } else { 45 };
pub const SCENES: [(&str, &[u8]); FIRST + MORE.len()] = {
    let mut all: [(&str, &[u8]); FIRST + MORE.len()] = [("", &[]); FIRST + MORE.len()];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < FIRST {
            let (name, shader) = FIRST_SCENES[i];
            match painted_anew(name) {
                Some(n) => (name, INSTEAD[n].1),
                None => (name, shader),
            }
        } else { (MORE[i - FIRST].name, MORE[i - FIRST].shader) };
        i += 1;
    }
    all
};
const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() && a[i] == b[i] {
        i += 1;
    }
    i == a.len() && i == b.len()
}
/// The place in `INSTEAD` of an older wallpaper that has a new painting.
const fn painted_anew(name: &str) -> Option<usize> {
    let mut n = 0;
    while n < INSTEAD.len() {
        if same(INSTEAD[n].0, name) {
            return Some(n);
        }
        n += 1;
    }
    None
}
const fn scene_called(name: &str) -> usize {
    let mut i = 0;
    while !same(FIRST_SCENES[i].0, name) {
        i += 1;
    }
    i
}
/// What `src/more` says about a scene, if it is from there.
pub fn more(scene: usize) -> Option<&'static More> {
    MORE.get(scene.checked_sub(FIRST)?)
}
const FIRST_SCENES: [(&str, &[u8]); FIRST] = [
    ("Aurora", include_bytes!(concat!(env!("OUT_DIR"), "/aurora.cso"))),
    ("Silk", include_bytes!(concat!(env!("OUT_DIR"), "/silk.cso"))),
    ("Sunset", include_bytes!(concat!(env!("OUT_DIR"), "/sunset.cso"))),
    ("Rainy Window", include_bytes!(concat!(env!("OUT_DIR"), "/rain.cso"))),
    ("Galaxy", include_bytes!(concat!(env!("OUT_DIR"), "/galaxy.cso"))),
    ("Moonlit Sea", include_bytes!(concat!(env!("OUT_DIR"), "/moonsea.cso"))),
    ("Snowfall", include_bytes!(concat!(env!("OUT_DIR"), "/snowfall.cso"))),
    ("Fireflies", include_bytes!(concat!(env!("OUT_DIR"), "/fireflies.cso"))),
    ("Neon Drive", include_bytes!(concat!(env!("OUT_DIR"), "/neon.cso"))),
    ("Sakura", include_bytes!(concat!(env!("OUT_DIR"), "/sakura.cso"))),
    ("Cosmos", include_bytes!(concat!(env!("OUT_DIR"), "/cosmos.cso"))),
    #[cfg(extras)]
    ("Pixel Quest", include_bytes!(concat!(env!("OUT_DIR"), "/quest.cso"))),
    ("Sheep War", include_bytes!(concat!(env!("OUT_DIR"), "/sheepwar.cso"))),
    ("Reef", include_bytes!(concat!(env!("OUT_DIR"), "/reef.cso"))),
    ("Night Train", include_bytes!(concat!(env!("OUT_DIR"), "/train.cso"))),
    ("Wanderer", include_bytes!(concat!(env!("OUT_DIR"), "/wander.cso"))),
    ("Sentinel", include_bytes!(concat!(env!("OUT_DIR"), "/sentinel.cso"))),
    ("Sky Isles", include_bytes!(concat!(env!("OUT_DIR"), "/skyisles.cso"))),
    #[cfg(extras)]
    ("Thousand Sunny", include_bytes!(concat!(env!("OUT_DIR"), "/sunny.cso"))),
    #[cfg(extras)]
    ("Konoha Sunset", ART_SHADER),
    #[cfg(extras)]
    ("Moonlit Forest", include_bytes!(concat!(env!("OUT_DIR"), "/journey.cso"))),
    ("Blockbound", include_bytes!(concat!(env!("OUT_DIR"), "/blockbound.cso"))),
    ("Midnight Pursuit", include_bytes!(concat!(env!("OUT_DIR"), "/pursuit.cso"))),
    #[cfg(extras)]
    ("Crowfall", include_bytes!(concat!(env!("OUT_DIR"), "/crowfall.cso"))),
    ("Glacier Milk", include_bytes!(concat!(env!("OUT_DIR"), "/petal0.cso"))),
    ("Saffron Dunes", include_bytes!(concat!(env!("OUT_DIR"), "/petal1.cso"))),
    ("Gull Point", include_bytes!(concat!(env!("OUT_DIR"), "/petal2.cso"))),
    ("Matcha Valley", include_bytes!(concat!(env!("OUT_DIR"), "/petal3.cso"))),
    ("Sunday Balloons", include_bytes!(concat!(env!("OUT_DIR"), "/petal4.cso"))),
    ("Olive Summer", include_bytes!(concat!(env!("OUT_DIR"), "/petal5.cso"))),
    ("Poppy Diary", include_bytes!(concat!(env!("OUT_DIR"), "/petal6.cso"))),
    ("Wisteria Rain", include_bytes!(concat!(env!("OUT_DIR"), "/petal7.cso"))),
    ("Lotus Hour", include_bytes!(concat!(env!("OUT_DIR"), "/petal8.cso"))),
    ("Daisy Chain", include_bytes!(concat!(env!("OUT_DIR"), "/petal9.cso"))),
    ("Wild Oats", include_bytes!(concat!(env!("OUT_DIR"), "/petal10.cso"))),
    ("Catnap", include_bytes!(concat!(env!("OUT_DIR"), "/petal11.cso"))),
    ("Cafe Apricot", include_bytes!(concat!(env!("OUT_DIR"), "/petal12.cso"))),
    ("Canal Glass", include_bytes!(concat!(env!("OUT_DIR"), "/petal13.cso"))),
    ("Blue Roofs", include_bytes!(concat!(env!("OUT_DIR"), "/petal14.cso"))),
    ("Wish Festival", include_bytes!(concat!(env!("OUT_DIR"), "/petal15.cso"))),
    ("Opal Orbit", include_bytes!(concat!(env!("OUT_DIR"), "/petal16.cso"))),
    ("Cloud Cradle", include_bytes!(concat!(env!("OUT_DIR"), "/petal17.cso"))),
    ("Starwhale", include_bytes!(concat!(env!("OUT_DIR"), "/petal18.cso"))),
    ("Gold Eclipse", include_bytes!(concat!(env!("OUT_DIR"), "/petal19.cso"))),
    ("Perseid", include_bytes!(concat!(env!("OUT_DIR"), "/petal20.cso"))),
    ("Porcelain", include_bytes!(concat!(env!("OUT_DIR"), "/petal21.cso"))),
    ("Rose Organza", include_bytes!(concat!(env!("OUT_DIR"), "/petal22.cso"))),
    ("Pearl Bath", include_bytes!(concat!(env!("OUT_DIR"), "/petal23.cso"))),
    ("Malachite", include_bytes!(concat!(env!("OUT_DIR"), "/petal24.cso"))),
    ("Papillon", include_bytes!(concat!(env!("OUT_DIR"), "/petal25.cso"))),
];
#[cfg(extras)]
const ART_SHADER: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/artwork.cso"));
const PRIVATE_ART: usize = if cfg!(extras) { 4 } else { 0 };
const FIRST_ART: [&[u8]; PRIVATE_ART + 8] = [
    #[cfg(extras)]
    include_bytes!("../art/voyage.png"),
    #[cfg(extras)]
    include_bytes!("../art/sunset.png"),
    #[cfg(extras)]
    include_bytes!("../art/forest.png"),
    #[cfg(extras)]
    include_bytes!("../art/itachi.png"),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting3.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting5.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting7.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting10.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting11.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting12.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting13.jpg")),
    include_bytes!(concat!(env!("OUT_DIR"), "/painting15.jpg")),
];
// Gallery positions are stable across upgrades, even for nonadjacent paintings.
const FIRST_ART_SCENES: [usize; FIRST_ART.len()] = [
    #[cfg(extras)] 18,
    #[cfg(extras)] 19,
    #[cfg(extras)] 20,
    #[cfg(extras)] 23,
    FIRST - 23, // Matcha Valley
    FIRST - 21, // Olive Summer
    FIRST - 19, // Wisteria Rain
    FIRST - 16, // Wild Oats
    FIRST - 15, // Catnap
    FIRST - 14, // Cafe Apricot
    FIRST - 13, // Canal Glass
    FIRST - 11, // Wish Festival
];
const PAINTINGS: usize = FIRST_ART.len() + MORE_ART.len() + INSTEAD.len();
const ANEW: usize = PAINTINGS - INSTEAD.len();
/// The paintings, and the scene of each.
const ART: [&[u8]; PAINTINGS] = {
    let mut all: [&[u8]; PAINTINGS] = [&[]; PAINTINGS];
    let mut i = 0;
    while i < PAINTINGS {
        all[i] = if i < FIRST_ART.len() {
            // A scene is looked up by its first painting here, so a new painting must stand in the old one's place
            match painted_anew(FIRST_SCENES[FIRST_ART_SCENES[i]].0) { Some(n) => INSTEAD[n].2, None => FIRST_ART[i] }
        } else if i < ANEW { MORE_ART[i - FIRST_ART.len()].1 } else { INSTEAD[i - ANEW].2 };
        i += 1;
    }
    all
};
const ART_SCENES: [usize; PAINTINGS] = {
    let mut all = [0; PAINTINGS];
    let mut i = 0;
    while i < PAINTINGS {
        all[i] = if i < FIRST_ART.len() { FIRST_ART_SCENES[i] } else if i < ANEW { FIRST + MORE_ART[i - FIRST_ART.len()].0 } else { scene_called(INSTEAD[i - ANEW].0) };
        i += 1;
    }
    all
};
pub const FPS: [u32; 4] = [15, 24, 30, 60];
/// Render resolution, as a percentage of the screen in each direction.
pub const QUALITY: [(&str, u32); 3] = [("Low (50%)", 50), ("Medium (75%)", 75), ("Full (100%)", 100)];

/// `Settings::bars` with every scene.
pub const ALL_BARS: u128 = (1 << SCENES.len()) - 1;

/// How many scenes one message about the masks holds, and how many messages it takes.
const MASK: usize = 28;
pub const MASKS: usize = SCENES.len().div_ceil(MASK);

/// How often to look again at whether the desktop can be seen.
const CHECK_MS: u32 = 500;

// Set by the window procedure, handled by the main loop (same thread).
static COMMAND: AtomicU32 = AtomicU32::new(0);
static REBUILD: AtomicBool = AtomicBool::new(false);
static DISPLAY_ON: AtomicBool = AtomicBool::new(true);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

#[derive(Clone, Copy)]
pub struct Settings {
    pub scene: usize,
    pub fps: usize,
    pub quality: usize,
    pub pause_on_battery: bool,
    pub paused: bool,
    /// See `clock::CHOICES`.
    pub clock: usize,
    pub clock_place: usize,
    /// Where the user dragged the clock, the use of the PC and the battery to, in each scene. Goes before `clock_place`.
    pub spots: [[Option<clock::Spot>; SCENES.len()]; widgets::ALL],
    pub clock_size: usize,
    /// How large each widget is in each scene, in percent, on top of `clock_size`.
    pub sizes: [[u8; SCENES.len()]; widgets::ALL],
    pub h24: bool,
    pub date: bool,
    /// One bit for each scene that shows how much of the computer it uses.
    pub bars: u128,
    /// One bit for each favourite scene.
    pub liked: u128,
    /// All widgets: the clock, the use of the PC and the battery.
    pub widgets: bool,
    pub battery: bool,
    /// Whether to look for a new version every day.
    pub updates: bool,
    /// Whether the wallpaper follows the day, and the part of the day it was last changed for. See `day`.
    pub auto: bool,
    pub auto_slot: u32,
    /// One bit for each of the other widgets that is on, from `widgets::DATE`.
    pub more: u32,
    /// For each widget one of `skin::STYLES` (the clock has its own) and of `widgets::TINTS`.
    pub styles: [u8; widgets::ALL],
    pub tints: [u8; widgets::ALL],
}

/// `sage.ini`, `sage.log` or `sage.update`: beside the program, or in the package's data folder.
fn data_file(extension: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default().with_extension(extension);
    match store::folder() {
        Some(folder) => folder.join(exe.file_name().unwrap_or_default()),
        None => exe,
    }
}

/// In `sage.ini`, before a scene's name: the scenes' numbers can change with an update.
fn spot_key(kind: usize) -> String {
    if kind == 0 { "clock_on_".into() } else { format!("{}_at_", widgets::KINDS[kind].1) }
}
/// Likewise; written for the scenes without the usage bars.
const BARS_KEY: &str = "usage_on_";
/// Likewise, for the favourites.
const LIKED_KEY: &str = "favourite_";
/// Likewise, after a widget's name: how large it is there.
fn size_key(kind: usize) -> String {
    format!("size_{}_on_", widgets::KINDS[kind].1)
}

impl Settings {
    fn path() -> PathBuf {
        data_file("ini")
    }
    fn load() -> Self {
        let mut s = Settings {
            scene: 0,
            fps: 1, // 24
            quality: 1,
            pause_on_battery: false,
            paused: false,
            clock: 1,
            clock_place: 0,
            spots: [[None; SCENES.len()]; widgets::ALL],
            clock_size: 1,
            sizes: [[widgets::USUAL; SCENES.len()]; widgets::ALL],
            h24: clock::system_h24(),
            date: true,
            bars: ALL_BARS,
            liked: 0,
            widgets: true,
            battery: true,
            updates: true,
            auto: false,
            auto_slot: 0,
            more: 0,
            styles: [0; widgets::ALL],
            tints: [0; widgets::ALL],
        };
        let keys: Vec<String> = (0..widgets::ALL).map(spot_key).collect();
        let size_keys: Vec<String> = (0..widgets::ALL).map(size_key).collect();
        let scene = |name: &str| SCENES.iter().position(|scene| scene.0 == name);
        let kind = |name: &str| widgets::KINDS.iter().position(|k| k.1 == name);
        for line in fs::read_to_string(Self::path()).unwrap_or_default().lines() {
            let Some((key, value)) = line.split_once('=') else { continue };
            if let Some((kind, name)) = keys.iter().enumerate().find_map(|(i, k)| Some((i, key.strip_prefix(k.as_str())?))) {
                let part = |v: &str| v.trim().parse().ok().filter(|&n| n <= clock::SPOT_MAX);
                let spot = value.split_once(',').and_then(|(x, y)| Some((part(x)?, part(y)?)));
                if let Some(i) = SCENES.iter().position(|scene| scene.0 == name) {
                    s.spots[kind][i] = spot;
                }
                continue;
            }
            if let Some(name) = key.strip_prefix(BARS_KEY) {
                if let Some(i) = SCENES.iter().position(|scene| scene.0 == name && value.trim() == "0") {
                    s.bars &= !(1 << i);
                }
                continue;
            }
            let Ok(n) = value.trim().parse::<usize>() else { continue };
            if let Some((kind, name)) = size_keys.iter().enumerate().find_map(|(i, k)| Some((i, key.strip_prefix(k.as_str())?))) {
                if let Some(i) = scene(name) {
                    s.sizes[kind][i] = widgets::fair(n);
                }
                continue;
            }
            if let Some(i) = key.strip_prefix(LIKED_KEY).and_then(scene).filter(|_| n != 0) {
                s.liked |= 1 << i;
                continue;
            }
            if let Some(kind) = key.strip_prefix("widget_").and_then(kind).filter(|&k| k >= widgets::DATE) {
                s.more = s.more & !(1 << kind) | ((n != 0) as u32) << kind;
            } else if let Some(kind) = key.strip_prefix("style_").and_then(kind).filter(|_| n < widgets::skin::STYLES.len()) {
                s.styles[kind] = n as u8;
            } else if let Some(kind) = key.strip_prefix("colour_").and_then(kind).filter(|_| n < widgets::TINTS.len()) {
                s.tints[kind] = n as u8;
            }
            match key.trim() {
                "scene" if n < SCENES.len() => s.scene = n,
                "fps" => s.fps = FPS.iter().position(|&f| f as usize == n).unwrap_or(s.fps),
                "quality" => s.quality = QUALITY.iter().position(|q| q.1 as usize == n).unwrap_or(s.quality),
                "clock" if n < clock::CHOICES => s.clock = n,
                "clock_place" if n < clock::PLACES => s.clock_place = n,
                "clock_size" if n < clock::SIZES.len() => s.clock_size = n,
                "clock_24h" => s.h24 = n != 0,
                "clock_date" => s.date = n != 0,
                "widgets" => s.widgets = n != 0,
                "battery" => s.battery = n != 0,
                "check_updates" => s.updates = n != 0,
                "follow_day" => s.auto = n != 0,
                "follow_day_since" => s.auto_slot = n as u32,
                "pause_on_battery" => s.pause_on_battery = n != 0,
                _ => {}
            }
        }
        s
    }
    /// The name built into the scenes. Only the file holds it: change it there, then restart the program.
    pub fn name() -> String {
        let text = fs::read_to_string(Self::path()).unwrap_or_default();
        text.lines().find_map(|l| l.strip_prefix("name=")).unwrap_or_default().trim().chars().take(100).collect()
    }
    /// Everything in one integer, so that it fits in a window message reply. Never 0.
    /// Of the dragged clocks it holds only the current scene's.
    fn pack(&self) -> isize {
        let (x, y) = self.spots[0][self.scene].unwrap_or_default();
        1 | (self.paused as isize) << 1
            | (self.pause_on_battery as isize) << 2
            | (self.updates as isize) << 3
            | (self.fps as isize) << 4
            | (self.quality as isize) << 8
            | (self.scene as isize) << 12
            | (self.clock as isize) << 20
            | (self.clock_place as isize) << 25
            | (self.spots[0][self.scene].is_some() as isize) << 31
            | (x as isize) << 32
            | (y as isize) << 46
            | (self.clock_size as isize) << 27
            | (self.h24 as isize) << 29
            | (self.date as isize) << 30
    }
    /// Whether the wallpaper follows the day. Never 0. The masks for the scenes go in parts, see `pack_mask`.
    fn pack_bars(&self) -> isize {
        1 << 32 | (self.auto as isize) << 33
    }
    pub fn unpack_bars(&mut self, v: isize) {
        self.auto = v >> 33 & 1 != 0;
    }
    /// Which scenes show the usage bars and which are favourites, for the scenes from `part * MASK` on. Never 0.
    fn pack_mask(&self, part: usize) -> isize {
        let cut = |mask: u128| (mask >> (part * MASK)) as isize & ((1 << MASK) - 1);
        1 << 60 | cut(self.bars) << MASK | cut(self.liked)
    }
    pub fn unpack_mask(&mut self, part: usize, v: isize) {
        if v >> 60 == 1 {
            let (all, at) = ((1u128 << MASK) - 1, part * MASK);
            self.bars = (self.bars & !(all << at) | (v as u128 >> MASK & all) << at) & ALL_BARS;
            self.liked = (self.liked & !(all << at) | (v as u128 & all) << at) & ALL_BARS;
        }
    }
    /// The two other widgets: whether they are shown, and where in the current scene. Never 0.
    fn pack_spots(&self) -> isize {
        let mut v = 1 | (self.widgets as isize) << 1 | (self.battery as isize) << 2;
        for (i, spots) in self.spots[1..3].iter().enumerate() {
            if let Some((x, y)) = spots[self.scene] {
                v |= 1 << (3 + i) | (x as isize | (y as isize) << 14) << (5 + 28 * i);
            }
        }
        v
    }
    pub fn unpack_spots(&mut self, v: isize) {
        (self.widgets, self.battery) = (v >> 1 & 1 != 0, v >> 2 & 1 != 0);
        for (i, spots) in self.spots[1..3].iter_mut().enumerate() {
            let at = v >> (5 + 28 * i);
            spots[self.scene] = (v >> (3 + i) & 1 != 0).then_some(((at & 0x3FFF) as u16, (at >> 14 & 0x3FFF) as u16));
        }
    }
    /// Whether this widget is on, apart from the switch for all of them.
    pub fn shows(&self, kind: usize) -> bool {
        match kind {
            widgets::CLOCK => self.clock != 0,
            widgets::USAGE => self.bars >> self.scene & 1 != 0,
            widgets::BATTERY => self.battery,
            _ => self.more >> kind & 1 != 0,
        }
    }
    /// The look of one widget, and whether and where it is in the current scene. Never 0.
    fn pack_kind(&self, kind: usize) -> isize {
        let spot = self.spots[kind][self.scene].map_or(0, |at| 1 << 10 | (shell::spot_code(at) as isize) << 11);
        let size = (self.sizes[kind][self.scene] as isize) << 38;
        1 | ((self.more >> kind & 1) as isize) << 1 | (self.styles[kind] as isize) << 2 | (self.tints[kind] as isize) << 6 | spot | size
    }
    pub fn unpack_kind(&mut self, kind: usize, v: isize) {
        self.more = self.more & !(1 << kind) | ((v >> 1 & 1) as u32) << kind;
        self.styles[kind] = (v >> 2 & 15) as u8 % widgets::skin::STYLES.len() as u8;
        self.tints[kind] = (v >> 6 & 15) as u8 % widgets::TINTS.len() as u8;
        self.spots[kind][self.scene] = (v >> 10 & 1 != 0).then(|| shell::spot_from((v >> 11) as u32));
        self.sizes[kind][self.scene] = widgets::fair((v >> 38 & 255) as usize);
    }
    /// Different whenever one of the `pack_kind` is. Never 0.
    pub fn pack_more(&self) -> isize {
        let mut h = DefaultHasher::new();
        (0..widgets::ALL).for_each(|kind| self.pack_kind(kind).hash(&mut h));
        (h.finish() >> 1) as isize | 1
    }
    /// `bars` and what is in `pack_spots` is left for the caller.
    fn unpack(v: isize) -> Self {
        let scene = (v >> 12 & 255) as usize % SCENES.len();
        let mut spots = [[None; SCENES.len()]; widgets::ALL];
        if v >> 31 & 1 != 0 {
            spots[0][scene] = Some(((v >> 32 & 0x3FFF) as u16, (v >> 46 & 0x3FFF) as u16));
        }
        Settings {
            paused: v >> 1 & 1 != 0,
            pause_on_battery: v >> 2 & 1 != 0,
            fps: (v >> 4 & 15) as usize % FPS.len(),
            quality: (v >> 8 & 15) as usize % QUALITY.len(),
            scene,
            clock: (v >> 20 & 31) as usize % clock::CHOICES,
            clock_place: (v >> 25 & 3) as usize % clock::PLACES,
            spots,
            clock_size: (v >> 27 & 3) as usize % clock::SIZES.len(),
            sizes: [[widgets::USUAL; SCENES.len()]; widgets::ALL],
            h24: v >> 29 & 1 != 0,
            date: v >> 30 & 1 != 0,
            bars: ALL_BARS,
            liked: 0,
            widgets: true,
            battery: true,
            updates: v >> 3 & 1 != 0,
            auto: false,
            auto_slot: 0,
            more: 0,
            styles: [0; widgets::ALL],
            tints: [0; widgets::ALL],
        }
    }
    fn save(&self) {
        let spots = self.spots.iter().enumerate().flat_map(|(kind, spots)| {
            SCENES.iter().zip(spots).filter_map(move |(s, at)| at.map(|(x, y)| format!("{}{}={x},{y}\n", spot_key(kind), s.0)))
        });
        let sizes = self.sizes.iter().enumerate().flat_map(|(kind, sizes)| {
            SCENES.iter().zip(sizes).filter(|(_, &n)| n != widgets::USUAL).map(move |(s, n)| format!("{}{}={n}\n", size_key(kind), s.0))
        });
        let liked = SCENES.iter().enumerate().filter(|(i, _)| self.liked >> i & 1 != 0).map(|(_, s)| format!("{LIKED_KEY}{}=1\n", s.0));
        let looks = widgets::KINDS.iter().enumerate().flat_map(|(kind, (_, key))| {
            let on = (kind >= widgets::DATE && self.shows(kind)).then(|| format!("widget_{key}=1\n"));
            let look = |name: &str, n: u8| (n != 0).then(|| format!("{name}_{key}={n}\n"));
            [on, look("style", self.styles[kind]), look("colour", self.tints[kind])].into_iter().flatten()
        });
        let hidden = SCENES.iter().enumerate().filter(|(i, _)| self.bars >> i & 1 == 0).map(|(_, s)| format!("{BARS_KEY}{}=0\n", s.0));
        let text = format!(
            "scene={}\nfps={}\nquality={}\npause_on_battery={}\n\
             clock={}\nclock_place={}\nclock_size={}\nclock_24h={}\nclock_date={}\n\
             widgets={}\nbattery={}\ncheck_updates={}\nfollow_day={}\nfollow_day_since={}\n",
            self.scene, FPS[self.fps], QUALITY[self.quality].1, self.pause_on_battery as u8,
            self.clock, self.clock_place, self.clock_size, self.h24 as u8, self.date as u8,
            self.widgets as u8, self.battery as u8, self.updates as u8, self.auto as u8, self.auto_slot
        ) + &spots.chain(sizes).chain(hidden).chain(liked).chain(looks).collect::<String>() + &format!("name={}\n", Self::name());
        let _ = fs::write(Self::path(), text);
    }
}

fn on_battery() -> bool {
    let mut p = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut p).is_ok() && p.ACLineStatus == 0 }
}

extern "system" fn control_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            shell::WM_TRAY if lp.0 as u32 == WM_LBUTTONUP => COMMAND.store(shell::ID_OPEN, Relaxed),
            shell::WM_TRAY if lp.0 as u32 == shell::NOTICE_CLICKED => COMMAND.store(shell::ID_UPDATES, Relaxed),
            shell::WM_CHANGE => COMMAND.store(wp.0 as u32, Relaxed),
            shell::WM_QUERY => {
                let settings = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Settings;
                return LRESULT(match wp.0 {
                    _ if settings.is_null() => 0,
                    1 => (*settings).pack_bars(),
                    2 => (*settings).pack_spots(),
                    3 => (*settings).pack_more(),
                    n if (shell::ASK_MASK..shell::ASK_MASK + MASKS).contains(&n) => (*settings).pack_mask(n - shell::ASK_MASK),
                    n if (shell::ASK_KIND..shell::ASK_KIND + widgets::ALL).contains(&n) => (*settings).pack_kind(n - shell::ASK_KIND),
                    _ => (*settings).pack(),
                });
            }
            shell::WM_TRAY if lp.0 as u32 == WM_RBUTTONUP => {
                let settings = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *const Settings;
                if !settings.is_null() {
                    COMMAND.store(shell::menu(hwnd, &*settings), Relaxed);
                }
            }
            WM_DISPLAYCHANGE => REBUILD.store(true, Relaxed),
            WM_POWERBROADCAST if wp.0 as u32 == PBT_POWERSETTINGCHANGE => {
                let s = &*(lp.0 as *const POWERBROADCAST_SETTING);
                if s.PowerSetting == GUID_CONSOLE_DISPLAY_STATE {
                    DISPLAY_ON.store(s.Data[0] != 0, Relaxed);
                }
                return LRESULT(1);
            }
            WM_CLOSE => COMMAND.store(shell::ID_QUIT, Relaxed),
            // Explorer restarted: it took our windows and tray icon with it.
            _ if msg != 0 && msg == TASKBAR_CREATED.load(Relaxed) => {
                shell::add_tray(hwnd);
                REBUILD.store(true, Relaxed);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Keeps the latest problem in a file.
pub fn log(text: &str) {
    if cfg!(test) {
        return println!("{text}");
    }
    let card = gfx::CARD.lock().map(|c| c.clone()).unwrap_or_default();
    let _ = fs::write(data_file("log"), format!("{text}\nSAGE {}, graphics card: {card}\n", env!("CARGO_PKG_VERSION")));
}

/// Logs an error without repeating it on every retry.
fn log_once(e: &windows::core::Error, last: &mut i32) {
    if *last != e.code().0 {
        *last = e.code().0;
        log(&format!("{e:?}"));
    }
}

fn set_timer(timer: HANDLE, ms: u32) -> Result<()> {
    let due = -(ms as i64) * 10_000;
    unsafe { SetWaitableTimer(timer, &due, ms as i32, None, None, false) }
}

fn run() -> Result<()> {
    unsafe {
        let _mutex = CreateMutexW(None, true, w!("Local\\SageWallpaperInstance"))?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return Ok(());
        }
        let mut settings = Box::new(Settings::load());
        let inst: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = shell::CONTROL_CLASS;
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(control_proc),
            hInstance: inst,
            lpszClassName: class,
            ..Default::default()
        });
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        // Top-level but never shown; message-only windows do not get broadcasts.
        let control = CreateWindowExW(
            WS_EX_TOOLWINDOW, class, w!("SAGE"), WS_POPUP, 0, 0, 0, 0, None, None, inst, None,
        )?;
        SetWindowLongPtrW(control, GWLP_USERDATA, &*settings as *const Settings as isize);
        shell::add_tray(control);
        if store::folder().is_none() && shell::autostart() {
            shell::set_autostart(true); // follows the program if it was moved or updated
        }
        let _ = RegisterPowerSettingNotification(control, &GUID_CONSOLE_DISPLAY_STATE, DEVICE_NOTIFY_WINDOW_HANDLE);

        // Windows before 1803 has only the plain kind
        let make = |kind| CreateWaitableTimerExW(None, PCWSTR::null(), kind, TIMER_ALL_ACCESS.0);
        let timer = make(CREATE_WAITABLE_TIMER_HIGH_RESOLUTION).or_else(|_| make(0))?;

        let mut renderer: Option<gfx::Renderer> = None;
        let mut period = 0;
        let mut clock = 0f32; // advances only while drawing, so nothing jumps after a pause
        let mut last_frame = Instant::now();
        let mut first = true;
        let mut last_check: Option<Instant> = None;
        let mut drawing = false;
        let mut last_error = 0;
        let mut redraw = false;
        let mut watch = update::Watch::new();
        let mut need = paintings::Need::default();
        let mut pressed: Option<POINT> = None;
        let mut noticed = false;
        let mut gallery = false;

        loop {
            let mut msg = MSG::default();
            // One command at a time, so that quick clicks do not overwrite each other.
            while COMMAND.load(Relaxed) == 0 && PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            let command = COMMAND.swap(0, Relaxed);
            if command == shell::ID_QUIT {
                break;
            }
            if command == shell::ID_OPEN {
                shell::launch(None);
            } else if command == shell::ID_UPDATES {
                // The last message was about the timer, or about a new version
                shell::launch((!noticed).then_some(shell::UPDATES));
            } else if command == shell::ID_DESK {
                desk::refresh();
                last_check = None;
                redraw = true;
            } else if command != 0 {
                let quality = settings.quality;
                shell::apply(command, &mut settings);
                settings.save();
                if settings.quality != quality {
                    REBUILD.store(true, Relaxed);
                }
                last_check = None;
                redraw = true;
            }
            if REBUILD.swap(false, Relaxed) {
                renderer = None;
                last_check = None;
            }

            if last_check.map_or(true, |t| t.elapsed().as_millis() >= CHECK_MS as u128) {
                last_check = Some(Instant::now());
                if settings.follow_day(day::now()) {
                    settings.save();
                    redraw = true;
                }
                redraw |= need.step(settings.updates, settings.scene);
                if watch.step(settings.updates, control) {
                    noticed = false;
                }
                desk::refresh();
                if let Some((title, text)) = desk::held().timer.clone().over(desk::now()) {
                    desk::change(|d| {
                        d.timer.over(desk::now());
                    });
                    noticed = true;
                    if settings.shows(widgets::TIMER) {
                        shell::notify(control, title, text);
                    }
                }
                if renderer.is_none() {
                    // Fails while Explorer is still starting; the next check tries again.
                    match gfx::Renderer::new(QUALITY[settings.quality].1, first) {
                        Ok(r) => {
                            renderer = Some(r);
                            first = false;
                            last_error = 0;
                            redraw = true;
                        }
                        Err(e) => log_once(&e, &mut last_error),
                    }
                }
                let allowed = !settings.paused
                    && (DISPLAY_ON.load(Relaxed) || shell::just_used())
                    && !(settings.pause_on_battery && on_battery())
                    && !shell::is_locked();
                gallery = shell::gallery_in_use();
                let was_drawing = drawing;
                drawing = renderer.as_mut().is_some_and(|r| r.update_visibility(allowed));
                if was_drawing && !drawing {
                    if let Some(r) = &renderer {
                        r.trim();
                    }
                }
                if drawing && !was_drawing {
                    last_frame = Instant::now();
                }
                if let Some(r) = &mut renderer {
                    match r.update_widgets(&settings, drawing && was_drawing) {
                        Ok(changed) => redraw |= changed,
                        Err(e) => log_once(&e, &mut last_error),
                    }
                }
            } else if let Some(r) = renderer.as_mut().filter(|r| r.busy() || drawing && settings.shows(widgets::TIMER) && desk::held().timer.running.is_some()) {
                match r.poll_widgets(&settings) {
                    Ok(changed) => redraw |= changed,
                    Err(e) => log_once(&e, &mut last_error),
                }
            }
            // A click on the bare desktop, where a widget has something to click
            if drawing && settings.widgets {
                let (down, at) = shell::mouse();
                match (pressed, down) {
                    (None, true) => pressed = Some(at),
                    (Some(from), false) => {
                        pressed = None;
                        let still = (from.x - at.x).abs() < 6 && (from.y - at.y).abs() < 6;
                        let hit = renderer.as_ref().filter(|_| still).and_then(|r| r.hit(at));
                        if let Some(action) = hit.filter(|_| shell::bare_desktop(at)) {
                            match action {
                                widgets::Action::Notes => shell::launch(Some(shell::WRITE_NOTES)),
                                widgets::Action::Tasks => shell::launch(Some(shell::WRITE_TASKS)),
                                action => {
                                    desk::change(|d| d.act(action));
                                    last_check = None;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                pressed = None;
            }
            // A change of wallpaper or widget runs smoothly, whatever the usual rate is
            let lively = renderer.as_ref().is_some_and(|r| r.lively());
            let mut fps = FPS[settings.fps];
            if let Some(r) = renderer.as_mut().filter(|_| drawing) {
                match r.keep_up(fps, gallery) {
                    Ok(n) => fps = n,
                    Err(e) => {
                        log_once(&e, &mut last_error);
                        renderer = None;
                        drawing = false;
                    }
                }
            }
            let wanted = if drawing { 1000 / fps.max(if lively { 60 } else { 0 }) } else { CHECK_MS };
            if wanted != period {
                period = wanted;
                set_timer(timer, period)?;
            }

            // `redraw` puts up one frame even while covered, so a reveal never shows a blank or old scene.
            if drawing || redraw {
                let now = Instant::now();
                let passed = (now - last_frame).as_secs_f32().min(0.25);
                clock = (clock + passed) % 14_400.0;
                last_frame = now;
                if let Some(r) = &mut renderer {
                    // A single picture while covered shows every change finished, never halfway
                    if let Err(e) = r.draw(&settings, clock, if drawing { passed } else { 1.0 }, redraw) {
                        log_once(&e, &mut last_error);
                        // Driver update, GPU reset or Explorer restart: start over.
                        renderer = None;
                        drawing = false;
                    }
                }
                redraw = false;
            }

            MsgWaitForMultipleObjectsEx(Some(&[timer]), INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
        }

        drop(renderer);
        shell::remove_tray(control);
        let _ = DestroyWindow(control);
    }
    Ok(())
}

fn main() {
    // The installer runs these before it replaces or removes the program.
    match std::env::args().nth(1).as_deref() {
        Some(update::LOOK) => return update::look_here(),
        Some(paintings::GET) => std::process::exit(paintings::get_here(std::env::args().skip(2))),
        Some("--quit") => return shell::close_running(),
        Some("--uninstall") => {
            shell::close_running();
            shell::forget_autostart();
            for file in ["ini", "log", "update", "news", "desk", "desk.new"] {
                let _ = fs::remove_file(data_file(file));
            }
            paintings::forget();
            return;
        }
        _ => {}
    }
    paintings::refresh();
    // Opened normally this is the gallery; the gallery starts the wallpaper as a second process.
    let background = std::env::args().any(|a| a == shell::BACKGROUND) || store::started_at_sign_in();
    if let Err(e) = if background { run() } else { gallery::run() } {
        log(&format!("{e:?}"));
        let text = format!("SAGE could not start on this PC. Updating Windows and the graphics driver usually helps.\n\n{e}\0");
        let text: Vec<u16> = text.encode_utf16().collect();
        unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), w!("SAGE"), MB_ICONERROR) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Tests run where there is no settings file, as on a first start
    #[test]
    fn first_start() {
        assert!(!Settings::path().exists());
        assert_eq!(FPS[Settings::load().fps], 24);
        assert_eq!(Settings::name(), "");
    }

    #[test]
    fn placed_clock_survives_messages() {
        for spot in [(0, 0), (10_000, 10_000), (1234, 9876)] {
            let mut s = Settings::load();
            shell::apply(shell::ID_SCENE + SCENES.len() as u32 - 1, &mut s);
            shell::apply(shell::spot_id(0, spot), &mut s);
            let copy = Settings::unpack(s.pack());
            assert_eq!((copy.spots, copy.scene), (s.spots, SCENES.len() - 1));
            assert_eq!(copy.spots[0][copy.scene], Some(spot));
            assert_eq!((copy.clock, copy.clock_place, copy.clock_size, copy.date, copy.fps), (1, 0, 1, true, 1));
            // Another scene keeps its own place, and a fixed place takes over again
            shell::apply(shell::ID_SCENE, &mut s);
            assert_eq!(Settings::unpack(s.pack()).spots[0][0], None);
            shell::apply(shell::ID_SCENE + SCENES.len() as u32 - 1, &mut s);
            shell::apply(shell::ID_PLACE + 3, &mut s);
            assert_eq!((s.spots[0][s.scene], s.clock_place), (None, 3));
        }
    }

    #[test]
    fn bars_are_kept_for_each_scene() {
        let mut s = Settings::load();
        assert_eq!(s.bars, ALL_BARS);
        shell::apply(shell::ID_BARS + 2 | shell::SET_OFF, &mut s);
        let mut copy = Settings::unpack(s.pack());
        copy.unpack_bars(s.pack_bars());
        (0..MASKS).for_each(|i| copy.unpack_mask(i, s.pack_mask(i)));
        assert_eq!((s.bars, copy.bars), (ALL_BARS & !4, ALL_BARS & !4));
        shell::apply(shell::ID_BARS + 2, &mut s); // flips it back, as the tray menu does
        assert_eq!(s.bars, ALL_BARS);
        shell::apply(shell::ID_ALL_BARS | shell::SET_OFF, &mut s);
        assert_eq!(s.bars, 0);
        shell::apply(shell::ID_BARS + SCENES.len() as u32 - 1 | shell::SET_ON, &mut s);
        assert_eq!(s.bars, 1 << (SCENES.len() - 1));
    }

    #[test]
    fn widgets_survive_messages() {
        let mut s = Settings::load();
        assert!(s.widgets && s.battery);
        shell::apply(shell::ID_CHARGE | shell::SET_OFF, &mut s);
        for (kind, spot) in [(1, (10_000, 0)), (2, (1, 10_000))] {
            shell::apply(shell::spot_id(kind, spot), &mut s);
        }
        let mut copy = Settings::unpack(s.pack());
        assert_eq!(copy.spots[0], [None; SCENES.len()]);
        copy.unpack_spots(s.pack_spots());
        assert_eq!((copy.spots, copy.widgets, copy.battery), (s.spots, true, false));
        assert_eq!((copy.spots[1][0], copy.spots[2][0]), (Some((10_000, 0)), Some((1, 10_000))));
        shell::apply(shell::ID_PUT_BACK, &mut s);
        assert_eq!(s.spots, [[None; SCENES.len()]; widgets::ALL]);
    }

    #[test]
    fn every_gallery_bit_survives_messages() {
        let mut s = Settings::load();
        for i in 0..SCENES.len() {
            s.scene = i;
            s.auto = i % 2 == 0;
            s.liked = 1 << i;
            s.bars = ALL_BARS ^ s.liked;
            let mut copy = Settings::unpack(s.pack());
            copy.unpack_bars(s.pack_bars());
            (0..MASKS).for_each(|i| copy.unpack_mask(i, s.pack_mask(i)));
            assert_eq!((copy.scene, copy.auto, copy.liked, copy.bars), (i, s.auto, s.liked, s.bars));
        }
    }

    #[test]
    fn sizes_and_favourites_survive_messages() {
        let mut s = Settings::load();
        let (before, last) = (s.pack_more(), SCENES.len() as u32 - 1);
        shell::apply(shell::ID_SCENE + last, &mut s);
        for kind in 0..widgets::ALL {
            shell::apply(shell::size_id(kind, 60 + kind as u8 * 5), &mut s);
            shell::apply(shell::spot_id(kind, (10_000, kind as u16)), &mut s);
        }
        shell::apply(shell::ID_LIKE + last | shell::SET_ON, &mut s);
        shell::apply(shell::ID_LIKE, &mut s);
        assert_ne!(s.pack_more(), before);
        let mut copy = Settings::unpack(s.pack());
        copy.unpack_bars(s.pack_bars());
        (0..MASKS).for_each(|i| copy.unpack_mask(i, s.pack_mask(i)));
        (0..widgets::ALL).for_each(|kind| copy.unpack_kind(kind, s.pack_kind(kind)));
        assert_eq!((copy.sizes, copy.spots, copy.liked, copy.bars, copy.auto), (s.sizes, s.spots, 1 | 1 << last, ALL_BARS, false));
        // On all wallpapers, taken away one by one, and all at once
        shell::apply(shell::ID_EVERY, &mut s);
        assert!((0..widgets::ALL).all(|k| s.sizes[k] == [60 + k as u8 * 5; SCENES.len()] && s.spots[k] == [Some((10_000, k as u16)); SCENES.len()]));
        shell::apply(shell::unplace_id(13), &mut s);
        assert_eq!((s.spots[13][last as usize], s.spots[13][0], s.spots[12][last as usize]), (None, Some((10_000, 13)), Some((10_000, 12))));
        shell::apply(shell::ID_PUT_BACK, &mut s);
        assert!((0..widgets::ALL).all(|k| s.sizes[k][last as usize] == widgets::USUAL && s.spots[k][last as usize].is_none() && s.spots[k][0].is_some()));
        // Nonsense is made harmless
        shell::apply(shell::size_id(0, 255), &mut s);
        shell::apply(shell::size_id(15, 100), &mut s);
        assert_eq!(s.sizes[0][s.scene], widgets::LARGEST);
    }

    #[test]
    fn looks_survive_messages() {
        let mut s = Settings::load();
        let before = s.pack_more();
        for (n, kind) in (0..widgets::ALL).enumerate() {
            shell::apply(shell::ID_STYLE + kind as u32 * 16 + (n % widgets::skin::STYLES.len()) as u32, &mut s);
            shell::apply(shell::ID_TINT + kind as u32 * 16 + (n % widgets::TINTS.len()) as u32, &mut s);
            shell::apply(shell::spot_id(kind, (10_000 - n as u16, n as u16)), &mut s);
        }
        shell::apply(shell::ID_KIND + widgets::WATER as u32 | shell::SET_ON, &mut s);
        shell::apply(shell::ID_KIND + widgets::LINE as u32, &mut s);
        shell::apply(shell::ID_KIND + widgets::BATTERY as u32 | shell::SET_OFF, &mut s);
        assert!(s.pack_more() != before && s.shows(widgets::WATER) && s.shows(widgets::LINE) && !s.shows(widgets::NOTES) && !s.shows(widgets::BATTERY));
        let mut copy = Settings::unpack(s.pack());
        (0..widgets::ALL).for_each(|kind| copy.unpack_kind(kind, s.pack_kind(kind)));
        assert_eq!((copy.spots, copy.styles, copy.tints, copy.more), (s.spots, s.styles, s.tints, s.more));
        assert_eq!(copy.pack_more(), s.pack_more());
        // Settings from before these widgets, or with nonsense, are read as well
        assert_eq!(s.styles[1], 1);
    }
}

#[cfg(test)]
mod new_paintings {
    use super::*;
    /// The new movement of a scene needs its new painting: with the old one its parts are missing.
    #[test]
    fn come_with_their_own_picture() {
        for (name, _, picture) in INSTEAD {
            let scene = scene_called(name);
            let shown = ART_SCENES.iter().position(|&id| id == scene).unwrap();
            assert!(ART[shown] == *picture, "{name} is drawn on its old painting");
        }
    }
}
