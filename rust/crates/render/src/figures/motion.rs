use super::*;
use std::f32::consts::TAU;

/// The movement of one dragon. The app keeps this value for each dragon, so the wings never jump from one position to another.
#[derive(Clone, Copy, Debug)]
pub struct DragonMotion {
    /// From 0 (the wings are on the body) to 1 (the wings are open).
    pub spread: f32,
    /// From 0 (the dragon glides) to 1 (the dragon beats its wings).
    pub effort: f32,
    /// The angle of the wing beat.
    pub phase: f32,
    /// A positive value turns the head up.
    pub pitch: f32,
    /// A positive value puts the left wing down.
    pub bank: f32,
    /// The direction of the body. A large animal turns slowly.
    pub yaw: f32,
    /// A player rides the dragon.
    pub is_ridden: bool,
    clock: f32,
    rise: f32,
    last: Option<(DVec3, f32, f64)>,
}

impl Default for DragonMotion {
    fn default() -> Self { Self { spread: 0.0, effort: 1.0, phase: 0.0, pitch: 0.0, bank: 0.0, yaw: 0.0, is_ridden: false, clock: 0.0, rise: 0.0, last: None } }
}

/// The new goal of a dragon.
#[derive(Clone, Copy)]
pub struct DragonGoal {
    pub position: DVec3,
    pub yaw: f32,
    pub is_flying: bool,
    pub is_ridden: bool,
    /// The angle of the view of a player who rides this dragon. Then the head of the dragon stays below the view.
    pub view: Option<f32>,
    /// A small dragon has a high pace, so it beats its wings faster than a large dragon.
    pub pace: f32,
}

/// The shortest turn from one direction to another.
fn shortest(angle: f32) -> f32 { angle - (angle / TAU).round_ties_even() * TAU }

impl DragonMotion {
    /// One fixed moment, for pictures and tests.
    pub fn moment(seconds: f32, is_flying: bool, effort: f32, pitch: f32, bank: f32) -> Self {
        Self { spread: if is_flying { 1.0 } else { 0.0 }, effort, phase: seconds * 5.0, pitch, bank, ..Self::default() }
    }

    pub fn update(&mut self, goal: &DragonGoal, now: f64) {
        self.is_ridden = goal.is_ridden;
        let Some(last) = self.last.filter(|l| now - l.2 < 1.5) else {
            (self.last, self.yaw, self.spread) = (Some((goal.position, goal.yaw, now)), goal.yaw, if goal.is_flying { 1.0 } else { 0.0 });
            return;
        };
        if now <= last.2 {
            // The rider and the dragon always look in the same direction.
            if goal.is_ridden { self.yaw = goal.yaw; }
            return;
        }
        // A long pause between two pictures becomes some short steps.
        let (count, turn) = ((((now - last.2) / 0.05).ceil() as i32).max(1), shortest(goal.yaw - last.1));
        for index in 1..=count {
            let part = index as f64 / count as f64;
            let goal = DragonGoal { position: last.0 + (goal.position - last.0) * part, yaw: last.1 + turn * part as f32, ..*goal };
            self.step(&goal, last.2 + (now - last.2) * part);
        }
    }

    fn step(&mut self, goal: &DragonGoal, now: f64) {
        let Some(last) = self.last else { return };
        let time = (now - last.2) as f32;
        if time <= 0.0 { return; }
        let ease = |value: &mut f32, goal: f32, rate: f32| *value += (goal - *value) * (rate * time).min(1.0);
        let mut way = (goal.position - last.0).as_vec3() / time;
        // The host moved the dragon to a new place.
        if way.length() > 90.0 { way = Vec3::ZERO; }
        let (ahead, turn) = (Vec2::new(way.x, way.z).length(), shortest(goal.yaw - self.yaw));
        let turn_speed = if goal.is_ridden { shortest(goal.yaw - last.1) / time } else { turn * 3.0 };
        self.yaw = if goal.is_ridden { goal.yaw } else { self.yaw + turn * ((if goal.is_flying { 3.0 } else { 8.0 }) * time).min(1.0) };
        self.last = Some((goal.position, goal.yaw, now));
        self.clock += time;
        ease(&mut self.rise, way.y, 5.0);

        self.spread = (self.spread + if goal.is_flying { time / 0.7 } else { -time / 0.6 }).clamp(0.0, 1.0);
        // The dragon beats its wings to climb and to stay at one place. On a level path it beats them, and then it glides.
        let wish = if !goal.is_flying { 0.6 } else if self.rise > 1.0 { 1.0 } else if self.rise < -1.5 { 0.06 } else if ahead < 3.0 { 0.8 }
            else if (self.clock * 0.95).sin() > -0.15 { 0.75 } else { 0.06 };
        ease(&mut self.effort, wish, 1.8);
        self.phase = (self.phase + time * goal.pace * (2.0 + 3.6 * self.effort)) % (200.0 * PI);
        let mut climb = if goal.is_flying { (self.rise.atan2(ahead.max(5.0)) * 0.7).clamp(-0.5, 0.42) } else { 0.0 };
        if let Some(view) = goal.view { climb = climb.min(view * 0.7 + 0.08); }
        ease(&mut self.pitch, climb, 2.6);
        ease(&mut self.bank, if goal.is_flying { (-turn_speed * 0.32).clamp(-0.6, 0.6) * ahead / (ahead + 4.0) } else { 0.0 }, 2.4);
    }

    /// A smooth value from 0 to 1. The outer joints of a wing open later than the inner joints.
    pub fn open(&self, joint: i32) -> f32 {
        let t = (self.spread * 1.6 - joint as f32 * 0.13).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}
