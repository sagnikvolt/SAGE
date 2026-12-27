//! How everything in the window moves: springs, the same at every frame rate. Only what is small and was just used may bounce.
use std::collections::HashMap;

#[derive(Clone, Copy, Default)]
pub struct Spring {
    pub at: f32,
    speed: f32,
}

impl Spring {
    pub fn new(at: f32) -> Self {
        Spring { at, speed: 0.0 }
    }

    /// Moves towards `goal` for `dt` seconds; a higher `pull` arrives sooner. Returns whether it still moves.
    pub fn go(&mut self, goal: f32, pull: f32, dt: f32, rest: f32) -> bool {
        let gap = self.at - goal;
        let push = (self.speed + pull * gap) * dt;
        let fade = (-pull * dt).exp();
        self.speed = (self.speed - pull * push) * fade;
        self.at = goal + (gap + push) * fade;
        if (self.at - goal).abs() < rest && self.speed.abs() < rest * 12.0 {
            *self = Spring::new(goal);
            return false;
        }
        true
    }

    /// The same, but it swings past the goal: the less `calm` (below 1), the further.
    pub fn swing(&mut self, goal: f32, pull: f32, calm: f32, dt: f32, rest: f32) -> bool {
        let steps = (dt * 480.0).ceil().max(1.0);
        let dt = dt / steps;
        for _ in 0..steps as usize {
            self.speed += (pull * pull * (goal - self.at) - 2.0 * calm * pull * self.speed) * dt;
            self.at += self.speed * dt;
        }
        if (self.at - goal).abs() < rest && self.speed.abs() < rest * 12.0 {
            *self = Spring::new(goal);
            return false;
        }
        true
    }
}

/// Everything that moves, by name, and whether anything did in this frame.
#[derive(Default)]
pub struct Motion {
    pub springs: HashMap<u64, Spring>,
    pub dt: f32,
    pub moving: bool,
    /// The user switched animations off in Windows.
    pub still: bool,
}

pub fn key(name: &str, part: usize) -> u64 {
    name.bytes().fold(0xcbf29ce484222325 ^ part as u64, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3))
}

impl Motion {
    pub fn go(&mut self, spring: &mut Spring, goal: f32, pull: f32, rest: f32) -> f32 {
        if self.still {
            *spring = Spring::new(goal);
        }
        self.moving |= spring.go(goal, pull, self.dt, rest);
        spring.at
    }

    /// The same for something that is only known by name. It starts where it belongs.
    pub fn ease(&mut self, key: u64, goal: f32, pull: f32) -> f32 {
        let mut spring = *self.springs.entry(key).or_insert(Spring::new(goal));
        let at = self.go(&mut spring, goal, pull, 0.002);
        self.springs.insert(key, spring);
        at
    }

    /// With a little bounce. Returns where it is, and how fast it moves for its pull.
    pub fn bounce(&mut self, key: u64, goal: f32, pull: f32, calm: f32) -> (f32, f32) {
        let spring = self.springs.entry(key).or_insert(Spring::new(goal));
        if self.still {
            *spring = Spring::new(goal);
        }
        self.moving |= spring.swing(goal, pull, calm, self.dt, 0.002);
        (spring.at, spring.speed / pull)
    }
}

/// Starts fast and settles softly, from 0 to 1.
pub fn settle(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(4)
}

pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Between two colours.
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let part = |s: u32| (mix((a >> s & 255) as f32, (b >> s & 255) as f32, t).round() as u32) << s;
    part(16) | part(8) | part(0)
}

/// How bright a colour looks, from 0 to 1.
pub fn light(rgb: u32) -> f32 {
    let c = |s: u32| ((rgb >> s & 255) as f32 / 255.0).powf(2.2);
    0.2126 * c(16) + 0.7152 * c(8) + 0.0722 * c(0)
}
