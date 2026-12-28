//! Wallpapers whose painting is not in the program: the mark on their cards, and the fan of pictures on the page about
//! updates, in which they arrive. See `crate::paintings`.
use super::frame::Piece;
use super::*;
use crate::paintings;

pub struct Getting {
    child: Option<std::process::Child>,
    /// The scenes that it was started for and that are not there yet.
    going: Vec<usize>,
    /// The one that was clicked: it is put on as soon as it is there. And where its card is.
    wish: Option<usize>,
    place: Option<D2D_RECT_F>,
    /// How many there were when all of them were asked for; 0 if they were not.
    all: usize,
    /// Those of them that were shown arriving, one bit for each scene.
    shown: u128,
    /// All of them have come, while this page was open.
    done: bool,
    /// Why the last download stopped.
    trouble: i32,
    looked: f32,

    /// The pictures of the fan. It has no end: after the last comes the first again.
    deck: Vec<usize>,
    /// Which one is in front, and which one is to be.
    at: Spring,
    to: f32,
    /// When it was leafed through last, and how far the cards are dealt.
    turned: f32,
    dealt: Spring,
}

impl Default for Getting {
    fn default() -> Self {
        Getting {
            child: None, going: Vec::new(), wish: None, place: None, all: 0, shown: 0, done: false, trouble: 0, looked: 0.0,
            deck: Vec::new(), at: Spring::default(), to: 0.0, turned: 0.0, dealt: Spring::default(),
        }
    }
}

/// "41 MB", or "0.7 MB".
fn megabytes(bytes: usize) -> String {
    let mb = bytes as f32 / 1e6;
    if mb >= 9.95 { format!("{mb:.0} MB") } else { format!("{:.1} MB", mb.max(0.1)) }
}

/// How a card lies in the fan, so many places beside the one in front: how far beside it and below it, in widths and heights
/// of that one, its size, its angle and how dark it is.
fn lies(places: f32) -> [f32; 5] {
    const HOW: [[f32; 5]; 5] = [
        [0.0, 0.0, 1.0, 0.0, 0.0], [0.72, 0.075, 0.80, 0.085, 0.16], [1.28, 0.21, 0.63, 0.170, 0.34],
        [1.66, 0.36, 0.50, 0.235, 0.5], [1.9, 0.5, 0.42, 0.28, 0.6],
    ];
    let far = places.abs().min(3.999);
    let (i, t) = (far as usize, far.fract());
    let mut how: [f32; 5] = std::array::from_fn(|n| mix(HOW[i][n], HOW[i + 1][n], t));
    how[0] *= places.signum();
    how[3] *= places.signum();
    how
}

impl App {
    /// Gets these before anything else that is still under way.
    fn bring(&mut self, first: Vec<usize>, wish: Option<usize>) {
        if !cfg!(test) {
            paintings::refresh();
        }
        let mut list: Vec<usize> = first.into_iter().chain(self.getting.going.iter().copied()).filter(|&s| !paintings::here(s)).collect();
        let mut seen = 0u128;
        list.retain(|&s| {
            let new = seen >> s & 1 == 0;
            seen |= 1 << s;
            new
        });
        self.end_child(); // what it has finished is kept
        self.getting.child = paintings::get(&list);
        let trouble = if self.getting.child.is_none() && !cfg!(test) { paintings::NO_ROOM } else { 0 };
        (self.getting.going, self.getting.wish, self.getting.trouble) = (if trouble == 0 { list } else { Vec::new() }, wish, trouble);
    }

    fn end_child(&mut self) {
        if let Some(mut child) = self.getting.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    /// Gets the painting of a scene, and then puts it on.
    pub(super) fn bring_one(&mut self, scene: usize) {
        self.bring(vec![scene], Some(scene));
    }

    /// All that are missing, beginning with the one in front and the ones that follow it in the fan.
    fn bring_all(&mut self) {
        let mut all = paintings::missing();
        let (deck, front) = (&self.getting.deck, self.getting.to.round() as i32);
        let place = |s: usize| deck.iter().position(|&d| d == s).map_or(999, |i| (i as i32 - front).rem_euclid(deck.len() as i32));
        all.sort_by_key(|&s| place(s));
        (self.getting.all, self.getting.shown, self.getting.done) = (all.len(), 0, false);
        // Only these from now on
        let turn = self.getting.to.round();
        self.getting.at.at -= turn;
        self.getting.to = 0.0;
        self.getting.deck = Self::enough(all.clone(), self.settings.scene);
        self.bring(all, None);
        if self.getting.trouble != 0 {
            self.getting.all = 0;
        }
    }

    pub(super) fn get_all(&mut self) {
        self.bring_all();
    }

    pub(super) fn is_getting(&self) -> bool {
        self.getting.all > 0 || self.getting.done
    }

    fn stop_bringing(&mut self) {
        self.end_child();
        (self.getting.going, self.getting.wish, self.getting.all) = (Vec::new(), None, 0);
    }

    /// Notices what has come. Called with every picture.
    pub(super) fn follow_getting(&mut self) {
        let busy = !self.getting.going.is_empty();
        self.motion.moving |= busy;
        if !paintings::AWAY.is_empty() && !cfg!(test) && (self.wall - self.getting.looked).abs() >= if busy { 0.15 } else { 1.5 } {
            self.getting.looked = self.wall;
            // Asked before looking, so that nothing that comes in between is taken for missing
            let ended = self.getting.child.as_mut().and_then(|c| match c.try_wait() {
                Ok(None) => None,
                Ok(Some(status)) => Some(status.code().unwrap_or(paintings::OFFLINE)),
                Err(_) => Some(paintings::OFFLINE),
            });
            paintings::refresh();
            let come: Vec<usize> = self.getting.going.iter().copied().filter(|&s| paintings::here(s)).collect();
            self.has_come(&come);
            if let Some(code) = ended {
                self.getting.child = None;
                if !self.getting.going.is_empty() {
                    self.getting.trouble = if code == 0 { paintings::OFFLINE } else { code };
                }
                (self.getting.going, self.getting.wish) = (Vec::new(), None);
            }
        }
        self.show_arrivals();
    }

    fn has_come(&mut self, come: &[usize]) {
        self.getting.going.retain(|s| !come.contains(s));
        if self.getting.all == 0 {
            come.iter().for_each(|&s| self.flash(s));
        }
        if let Some(scene) = self.getting.wish.filter(|s| come.contains(s)) {
            self.getting.wish = None;
            self.origin = self.getting.place.take(); // it grows out of its card
            self.put_on(scene);
            if self.tab == Tab::Updates {
                self.show_tab(Tab::Scenes);
            }
        }
    }

    fn flash(&mut self, scene: usize) {
        self.motion.springs.insert(key("flash", scene), Spring::new(1.0));
    }

    /// One after another they get their colours in front, however fast they came.
    fn show_arrivals(&mut self) {
        if self.getting.all == 0 {
            return;
        }
        self.motion.moving = true;
        let waiting: Vec<usize> = (0..self.getting.all.min(self.getting.deck.len()))
            .filter(|&i| self.getting.shown >> self.getting.deck[i] & 1 == 0 && paintings::here(self.getting.deck[i])).collect();
        let Some(&next) = waiting.first() else {
            if self.getting.going.is_empty() {
                self.getting.all = 0;
                self.getting.done = paintings::missing().is_empty();
                self.getting.turned = self.wall;
            }
            return;
        };
        let pause = (3.0 / waiting.len() as f32).clamp(0.26, 0.85);
        if self.wall - self.getting.turned < pause && self.tab == Tab::Updates {
            return;
        }
        let scene = self.getting.deck[next];
        self.getting.turned = self.wall;
        self.getting.shown |= 1 << scene;
        self.getting.to = next as f32;
        self.flash(scene);
    }

    pub(super) fn put_on(&mut self, scene: usize) {
        self.change(shell::ID_SCENE + scene as u32);
        self.scroll_to = 0.0; // to watch it arrive
        if !self.running && self.starting.is_none() {
            self.start();
        }
    }

    /// How far a picture has lost its colours, because it is still to come, and how bright the line around it is, as it came
    /// just now.
    pub(super) fn colours_of(&mut self, scene: usize) -> (f32, f32) {
        let waits = if self.getting.all > 0 {
            self.getting.shown >> scene & 1 == 0 && (self.getting.going.contains(&scene) || paintings::away(scene).is_some())
                && self.getting.deck.iter().take(self.getting.all).any(|&s| s == scene)
        } else {
            self.getting.going.contains(&scene)
        };
        let grey = self.motion.ease(key("grey", scene), if waits { 0.86 } else { 0.0 }, if waits { 7.0 } else { 9.0 });
        (grey, self.motion.ease(key("flash", scene), 0.0, 2.6))
    }

    /// A part of a circle, from the top and clockwise.
    fn arc(&self, middle: Point, radius: f32, from: f32, long: f32, width: f32, rgb: u32, alpha: f32) {
        let on = |turn: f32| {
            let (s, c) = (turn * std::f32::consts::TAU).sin_cos();
            D2D_POINT_2F { x: middle.0 + radius * s, y: middle.1 - radius * c }
        };
        unsafe {
            let made = (|| -> Result<ID2D1PathGeometry> {
                let path = self.dc.GetFactory()?.CreatePathGeometry()?;
                let sink = path.Open()?;
                sink.BeginFigure(on(from), D2D1_FIGURE_BEGIN_HOLLOW);
                sink.AddArc(&D2D1_ARC_SEGMENT {
                    point: on(from + long.clamp(0.001, 0.999)), size: D2D_SIZE_F { width: radius, height: radius }, rotationAngle: 0.0,
                    sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
                    arcSize: if long > 0.5 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL },
                });
                sink.EndFigure(D2D1_FIGURE_END_OPEN);
                sink.Close()?;
                Ok(path)
            })();
            if let Ok(path) = made {
                self.dc.DrawGeometry(&path, self.paint(rgb, alpha), width, None);
            }
        }
    }

    /// The mark in the corner of a card that is still to be downloaded: an arrow, a ring that runs around it, and a tick.
    pub(super) fn mark_away(&mut self, scene: usize, card: D2D_RECT_F, hover: f32) {
        if paintings::away(scene).is_none() {
            return;
        }
        let here = paintings::here(scene);
        let there = self.motion.ease(key("away", scene), !here as u8 as f32, 1.6); // the tick stays for a moment
        if there <= 0.02 {
            return;
        }
        if self.getting.wish == Some(scene) {
            self.getting.place = Some(card);
        }
        let place = self.getting.going.iter().position(|&s| s == scene);
        let runs = self.motion.ease(key("runs", scene), place.is_some_and(|p| p < 3) as u8 as f32, 9.0);
        let (pop, _) = self.motion.bounce(key("tick", scene), here as u8 as f32, 17.0, 0.5);
        let veil = self.veil;
        self.veil *= (there * 3.0).min(1.0);
        let r = grow(rect(card.left + 10.0, card.top + 10.0, 28.0, 28.0), 1.5 * hover + 3.0 * (pop - here as u8 as f32).max(0.0));
        let round = (r.right - r.left) / 2.0;
        let lit = pop.clamp(0.0, 1.0).max(if place.is_none() { hover } else { 0.0 });
        self.fill(r, round, 0x0B0D12, 0.56);
        self.fill(r, round, self.accent, lit);
        self.outline(grow(r, -0.5), round, 1.0, 0xFFFFFF, 0.22 * (1.0 - lit));
        let bob = if runs > 0.0 && !self.motion.still { (self.wall * 5.5).sin() * 1.3 * runs } else { 0.0 };
        let sign = D2D_RECT_F { top: r.top + bob, bottom: r.bottom + bob, ..r };
        self.text(if here { icon::CHECK } else { icon::GET }, &self.fonts.icon, sign, blend(TEXT, self.on_accent(), lit));
        if runs > 0.02 {
            let middle = ((r.left + r.right) / 2.0, (r.top + r.bottom) / 2.0);
            let (from, long) = if self.motion.still { (0.0, 0.3) } else { (self.wall * 0.9, 0.34 + 0.20 * (self.wall * 2.3).sin()) };
            self.arc(middle, round + 2.5, from.fract(), long, 2.2, self.accent, runs);
        }
        self.veil = veil;
    }

    /// What stands beside the name of such a card.
    pub(super) fn size_of(&self, scene: usize) -> Option<String> {
        if paintings::here(scene) {
            return None;
        }
        Some(match self.getting.going.iter().position(|&s| s == scene) {
            Some(0..=2) => "Downloading".into(),
            Some(_) => "Waiting".into(),
            None => megabytes(paintings::size(scene)),
        })
    }

    // ---- the page ----

    /// With fewer than nine the same picture would be in the fan twice.
    fn enough(mut deck: Vec<usize>, on: usize) -> Vec<usize> {
        if deck.len() < 9 {
            let more: Vec<usize> = shelf::first(on).into_iter().skip(1).filter(|s| !deck.contains(s)).take(9 - deck.len()).collect();
            deck.extend(more);
        }
        deck
    }

    /// The fan as the page opens: those that can be had, or else the best ones.
    pub(super) fn lay_out(&mut self) {
        self.getting.dealt = Spring::default();
        if self.getting.all > 0 {
            return;
        }
        self.getting.done = false;
        let order = shelf::first(self.settings.scene);
        let missing: Vec<usize> = order.iter().copied().filter(|&s| !paintings::here(s)).collect();
        self.getting.deck = if missing.is_empty() { order.into_iter().skip(1).take(40).collect() } else { Self::enough(missing, self.settings.scene) };
        (self.getting.at, self.getting.to, self.getting.turned) = (Spring::default(), 0.0, self.wall);
    }

    /// Leafs through the fan.
    pub(super) fn leaf(&mut self, by: f32) {
        if self.getting.all == 0 {
            self.getting.to = (self.getting.to + by.clamp(-3.0, 3.0)).round();
            self.getting.turned = self.wall + 4.0;
        }
    }

    /// The living pictures, spread like postcards. `area` is the room for them.
    pub(super) fn fan(&mut self, area: D2D_RECT_F, unit: f32, there: f32) {
        if there <= 0.01 || self.getting.deck.is_empty() {
            return;
        }
        let (wide, high) = (area.right - area.left, area.bottom - area.top);
        let five = wide >= 900.0;
        let (sides, reach) = if five { (2.0, 3.24) } else { (1.0, 2.30) };
        let w = (wide / reach).min(high * 0.86 * 16.0 / 9.0).min(470.0);
        let h = w * 9.0 / 16.0;
        let middle = ((area.left + area.right) / 2.0, area.top + (high - h * 1.12).max(0.0) * 0.60 + h / 2.0);
        let still = self.motion.still;
        let mut at = self.getting.at;
        at.at = self.motion.go(&mut at, self.getting.to, if self.getting.all > 0 { 6.5 } else { 5.0 }, 0.0005);
        self.getting.at = at;
        let mut dealt = self.getting.dealt;
        if still {
            dealt = Spring::new(1.0);
        } else {
            self.motion.moving |= dealt.swing(1.0, 6.5, 0.72, self.motion.dt, 0.001);
        }
        self.getting.dealt = dealt;
        let dealt = dealt.at;
        let (spread, _) = self.motion.bounce(key("spread", 0), self.getting.done as u8 as f32, 5.0, 0.42);
        let count = self.getting.deck.len() as i32;
        let front = at.at.round() as i32;

        // Where each lies. The one in front is asked for the mouse first
        let places = sides as i32 + 1;
        let mut cards: Vec<(i32, f32, D2D_RECT_F, [f32; 5])> = (front - places..=front + places).map(|i| {
            let beside = i as f32 - at.at;
            let how = lies(beside);
            let calm = |n: f32| if still { 0.0 } else { (self.wall * std::f32::consts::TAU / n + i as f32 * 1.7).sin() };
            let x = middle.0 + how[0] * w * dealt * (1.0 + 0.055 * spread);
            let y = middle.1 + how[1] * h * dealt + (1.0 - dealt) * 46.0 + 3.0 * calm(6.0);
            let size = how[2] * mix(0.86, 1.0, dealt);
            let half = (w * size / 2.0, h * size / 2.0);
            let how = [how[0], how[1], size, how[3] * dealt + 0.006 * calm(7.4), how[4]];
            (i, beside, rect(x - half.0, y - half.1, half.0 * 2.0, half.1 * 2.0), how)
        }).collect();
        cards.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
        let mouse = self.input.mouse;
        let under = cards.iter().find(|c| c.1.abs() < sides + 0.4 && mouse.is_some_and(|p| {
            // Turned back, the point is simply inside or not
            let m = ((c.2.left + c.2.right) / 2.0, (c.2.top + c.2.bottom) / 2.0);
            let ((s, k), d) = (c.3[3].sin_cos(), (p.0 - m.0, p.1 - m.1));
            contains(&c.2, (m.0 + d.0 * k + d.1 * s, m.1 - d.0 * s + d.1 * k))
        })).map(|c| c.0);
        let pressed = std::mem::take(&mut self.input.click);
        let (mut chosen, mut caption) = (None, None);
        for (i, beside, r, how) in cards.into_iter().rev() {
            let near = 1.0 - (beside.abs() - sides).clamp(0.0, 1.0);
            if near <= 0.0 {
                continue;
            }
            let scene = self.getting.deck[i.rem_euclid(count) as usize];
            let mut hover = false;
            if near > 0.6 && there > 0.6 {
                self.input.click = pressed.filter(|_| under == Some(i));
                let response = self.widget(r);
                hover = response.hover && under == Some(i) || response.focus;
                if response.clicked {
                    chosen = Some((i, scene, r));
                }
            }
            let over = self.motion.ease(key("fan over", i.rem_euclid(count) as usize), hover as u8 as f32, 10.0);
            self.visible |= 1 << scene;
            let seen = self.motion.ease(key("fan seen", scene), self.drawn[scene].is_some() as u8 as f32, 9.0);
            let (grey, flash) = self.colours_of(scene);
            let up = 10.0 * over + 14.0 * flash * flash;
            let r = grow(D2D_RECT_F { top: r.top - up, bottom: r.bottom - up, ..r }, 5.0 * over + 5.0 * flash);
            let (wide, high) = (r.right - r.left, r.bottom - r.top);
            let lean = |p: f32, from: f32, size: f32| if still { 0.0 } else { ((p - from) / size).clamp(-1.0, 1.0) };
            let look = mouse.map_or((0.0, 0.0), |p| (lean(p.0, (r.left + r.right) / 2.0, w), lean(p.1, (r.top + r.bottom) / 2.0, w)));
            let look = [0, 1].map(|n| self.motion.ease(key("fan look", (i.rem_euclid(count) as usize) * 2 + n), if n == 0 { look.0 } else { look.1 }, 6.0));
            let line = color(blend(self.accent, 0xFFFFFF, 0.25), 1.0);
            let spin = how[3] * (1.0 - 0.75 * over);
            self.panels.push(Piece {
                panel: Panel {
                    bounds: [r.left, r.top, wide, high].map(|v| v * unit), uv: [0.0, 0.0, 1.0, 1.0],
                    tilt: [look[0] * 0.20, look[1] * 0.20], light: [look[0] * wide * unit, look[1] * high * unit], shine: 0.25 + 0.75 * over,
                    radius: 16.0 * how[2].max(0.7) * (w / 260.0).min(1.0) * unit, alpha: there * near * seen, shadow: 0.9, fade: [-2.0, -1.0, 1e5, 2e5],
                    ring: [line.r, line.g, line.b, flash], unit, melt: 1.0, edge: 1.3,
                    spin, grey: grey.max(how[4] * 0.35 * (1.0 - over)),
                    dusk: how[4] * (1.0 - over),
                    ..Panel::default()
                },
                view: self.thumbs[scene].view.clone(),
                margin: 48.0 * unit + (wide.max(high) * spin.abs().sin() / 2.0 + 4.0) * unit,
                sides: None,
            });
            if i == front {
                if self.getting.wish == Some(scene) {
                    self.getting.place = Some(r);
                }
                caption = Some((scene, r, (1.0 - beside.abs() * 2.6).max(0.0) * seen, over));
            }
        }
        self.input.click = if chosen.is_some() || under.is_some() { None } else { pressed };

        if let Some((scene, r, clear, over)) = caption.filter(|_| w > 200.0) {
            // Its name lies on the picture in front
            let here = paintings::here(scene);
            let loads = self.getting.wish == Some(scene);
            let over = if loads { 0.0 } else { over };
            let words = if loads { "Downloading" } else if over > 0.5 && self.getting.all == 0 { if here { "Put it on" } else { "Get this one" } } else { SCENES[scene].0 };
            let long = self.wide_of(words, &self.fonts.label);
            let long = self.motion.ease(key("caption long", 0), long, 14.0);
            let tag = rect(r.left + 12.0, r.bottom - 40.0, long + 45.0, 28.0);
            self.veil = there * clear * (1.0 - (1.0 - dealt).abs()).clamp(0.0, 1.0);
            self.fill(tag, 14.0, 0x0B0D12, 0.60);
            self.fill(tag, 14.0, self.accent, over * (self.getting.all == 0) as u8 as f32);
            let front = blend(TEXT, self.on_accent(), over * (self.getting.all == 0) as u8 as f32);
            let sign = if here { icon::CHECK } else { icon::GET };
            self.text(sign, if loads { &self.fonts.small_icon } else { &self.fonts.icon }, rect(tag.left + 9.0, tag.top, 16.0, 28.0), front);
            self.text(words, &self.fonts.label, rect(tag.left + 32.0, tag.top, long + 8.0, 28.0), front);
            if loads {
                self.arc((tag.left + 17.0, tag.top + 14.0), 10.0, (self.wall * 0.9).fract(), 0.4, 2.0, self.accent, 1.0);
            }
            self.veil = 1.0;
        }
        if let Some((i, scene, r)) = chosen {
            if i != front {
                self.leaf((i - front) as f32);
            } else if self.getting.all == 0 {
                if paintings::here(scene) {
                    self.origin = Some(r);
                    self.put_on(scene);
                    self.show_tab(Tab::Scenes);
                } else {
                    self.bring_one(scene); // it grows out of the fan when it is there
                }
            }
        } else if self.getting.all == 0 && self.getting.wish.is_none() && !still && under.is_none() && dealt > 0.9 && self.wall - self.getting.turned > 5.0 {
            // By itself, slowly: there are many to see
            self.getting.to = self.getting.to.round() + 1.0;
            self.getting.turned = self.wall;
        }
    }

    /// The large button in the middle. While `part` is given it is wider and fills up instead.
    pub(super) fn capsule(&mut self, middle: Point, label: &str, picture: &str, part: Option<f32>, primary: bool) -> bool {
        let words = self.wide_of(label, &self.fonts.strong);
        let goal = if part.is_some() { 320.0 } else { (words + 88.0).max(200.0) };
        let (long, _) = self.motion.bounce(key("capsule", 0), goal / 100.0, 13.0, 0.72);
        let long = long * 100.0;
        let whole = rect(middle.0 - long / 2.0, middle.1 - 24.0, long, 48.0);
        let response = if part.is_none() { Some(self.widget(whole)) } else { None };
        let is = |f: fn(&Response) -> bool| response.as_ref().is_some_and(f) as u8 as f32;
        let hover = self.motion.ease(key("capsule", 1), is(|r| r.hover), 14.0);
        let press = self.motion.ease(key("capsule", 2), is(|r| r.down), 28.0);
        let fills = self.motion.ease(key("capsule", 3), part.is_some() as u8 as f32, 9.0);
        let first = self.motion.ease(key("capsule", 4), primary as u8 as f32, 10.0);
        let at = self.motion.ease(key("capsule", 5), part.unwrap_or(if fills > 0.05 { 1.0 } else { 0.0 }), 5.0);
        let r = grow(whole, 1.5 * hover - 2.5 * press);
        let round = (r.bottom - r.top) / 2.0;
        // A soft light around it, that breathes
        let breath = if self.motion.still { 0.5 } else { 0.5 + 0.5 * (self.wall * 1.9).sin() };
        for i in 1..=4 {
            self.fill(grow(r, i as f32 * 3.0), round + i as f32 * 3.0, self.accent, first * (0.035 + 0.02 * breath + 0.03 * hover));
        }
        self.fill(r, round, 0x14171D, 0.72 * fills.max(1.0 - first));
        self.outline(grow(r, -0.5), round, 1.0, blend(0xFFFFFF, self.accent, fills), 0.24 + 0.16 * hover);
        self.fill(r, round, blend(self.accent, 0xFFFFFF, 0.22 * hover), first * (1.0 - fills));
        let front = blend(TEXT, self.on_accent(), first * (1.0 - fills));
        let line = |app: &App, tone: u32| {
            let sign = if picture.is_empty() { 0.0 } else { 24.0 };
            let from = (r.left + r.right) / 2.0 - (words + sign) / 2.0;
            if !picture.is_empty() {
                app.text(picture, &app.fonts.icon, rect(from, r.top, 16.0, r.bottom - r.top), tone);
            }
            app.text(label, &app.fonts.strong, D2D_RECT_F { left: from + sign, right: from + sign + words + 8.0, ..r }, tone);
        };
        line(self, front);
        if fills > 0.02 {
            // What has come, with the words in the other colour where it lies under them
            let edge = r.left + (r.right - r.left) * at.clamp(0.0, 1.0);
            unsafe { self.dc.PushAxisAlignedClip(&D2D_RECT_F { right: edge.max(r.left + 48.0), ..r }, D2D1_ANTIALIAS_MODE_PER_PRIMITIVE) };
            let veil = self.veil;
            self.veil *= fills;
            let inner = grow(r, -3.0);
            let full = (inner.right.min(edge)).max(inner.left + inner.bottom - inner.top);
            self.fill(D2D_RECT_F { right: full, ..inner }, round - 3.0, self.accent, (at * 40.0).min(1.0));
            if !self.motion.still {
                let t = (self.wall * 0.5).fract();
                let run = r.left + 58.0 + (r.right - r.left - 116.0) * t;
                for i in 0..5 {
                    let half = 34.0 - i as f32 * 6.0;
                    self.fill(rect(run - half, r.top + 3.0, half * 2.0, r.bottom - r.top - 6.0), round - 3.0, 0xFFFFFF, 0.06 * (t * std::f32::consts::PI).sin());
                }
            }
            line(self, self.on_accent());
            self.veil = veil;
            unsafe { self.dc.PopAxisAlignedClip() };
        }
        if let Some(response) = &response {
            self.focus_ring(r, round, response);
        }
        response.is_some_and(|r| r.clicked)
    }

    /// The words about the pictures and what the button does, if they are what matters now.
    pub(super) fn about_getting(&self) -> Option<(String, String)> {
        let missing = paintings::missing();
        let left = missing.len();
        if self.getting.all > 0 {
            return Some(("Your wallpapers are arriving".into(), "You can keep using SAGE in the meantime.".into()));
        }
        if self.getting.done {
            return Some(("They're all yours".into(), format!("All {} wallpapers are on this PC now.", SCENES.len())));
        }
        if left == 0 {
            return None;
        }
        if self.getting.trouble != 0 {
            return Some(match self.getting.trouble {
                paintings::OFFLINE => ("No connection".into(), "Is this PC online? What has arrived already is safe.".into()),
                paintings::DAMAGED => ("One did not arrive well".into(), "Nothing is broken. Please try again.".into()),
                _ => ("There is no room to save them".into(), "Free some space on this PC, then try again.".into()),
            });
        }
        let bytes = megabytes(missing.iter().map(|&s| paintings::size(s)).sum());
        Some(if left == 1 {
            ("One more wallpaper".into(), format!("It takes just {bytes}."))
        } else {
            (format!("{left} more wallpapers"), format!("Find a new favourite. All of them take just {bytes}."))
        })
    }

    /// The button for them, in the middle of the page.
    pub(super) fn button_for_getting(&mut self, middle: Point) {
        if self.getting.all > 0 {
            let come = self.getting.shown.count_ones() as usize;
            let part = come as f32 / self.getting.all as f32;
            self.capsule(middle, &format!("{come} of {} added", self.getting.all), "", Some(part), true);
            if self.link((middle.0 + 160.0 + 18.0, middle.1 - 14.0), "Stop") {
                self.stop_bringing();
            }
        } else if self.getting.done {
            if self.capsule(middle, "See my wallpapers", "", None, true) {
                self.show_tab(Tab::Scenes);
            }
        } else if self.getting.trouble != 0 {
            if self.capsule(middle, "Try again", icon::AGAIN, None, true) {
                self.bring_all();
            }
        } else if self.capsule(middle, "Download all", icon::GET, None, true) {
            self.bring_all();
        }
    }

    /// Words that can be clicked. Their height is 28.
    pub(super) fn link(&mut self, at: Point, label: &str) -> bool {
        let long = self.wide_of(label, &self.fonts.label);
        let r = rect(at.0 - 8.0, at.1, long + 16.0, 28.0);
        let response = self.widget(r);
        let hover = self.motion.ease(key(label, 7), response.hover as u8 as f32, 16.0);
        self.fill(r, 14.0, 0xFFFFFF, 0.12 * hover);
        self.text(label, &self.fonts.label, rect(at.0, at.1, long + 8.0, 28.0), blend(blend(self.accent, 0xFFFFFF, 0.25), 0xFFFFFF, hover));
        self.focus_ring(r, 14.0, &response);
        response.clicked
    }

    /// For looking at the window: as if a download were under way, had brought some, or had failed.
    #[cfg(test)]
    pub(super) fn example_getting(&mut self, what: &str, many: usize) {
        match what {
            "all" => self.bring_all(),
            "come" => {
                let come: Vec<usize> = self.getting.going.iter().copied().take(many).collect();
                come.iter().for_each(|&s| paintings::pretend(s, true));
                self.has_come(&come);
            }
            "one" => {
                let next = self.on_shelf().into_iter().filter(|&s| !paintings::here(s)).nth(many).unwrap();
                self.bring_one(next);
            }
            "fail" => {
                self.stop_bringing();
                self.getting.trouble = paintings::OFFLINE;
            }
            _ => self.stop_bringing(),
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sizes_in_words() {
        assert_eq!((super::megabytes(40_739_803), super::megabytes(735_235), super::megabytes(0)), ("41 MB".into(), "0.7 MB".into(), "0.1 MB".into()));
    }

    #[test]
    fn the_fan_has_no_jumps() {
        for i in -400..400 {
            let (a, b) = (super::lies(i as f32 / 100.0), super::lies((i + 1) as f32 / 100.0));
            assert!((0..5).all(|n| (a[n] - b[n]).abs() < 0.03), "{i}");
        }
    }
}
