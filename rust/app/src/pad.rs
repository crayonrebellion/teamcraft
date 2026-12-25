//! Reads a game controller. In the world it moves the player. In menus it moves the pointer.

use crate::game::Game;
use crate::session::{LEFT, Panel, RIGHT};
use crate::settings::Action;
use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, PointerButton, Pos2, TouchPhase, Vec2 as Size};
use gilrs::{Axis, Button, Gilrs};
use glam::DVec2;
use std::collections::HashSet;

/// The controller part of the game. Some computers do not permit controllers.
pub struct Pad { gilrs: Option<Gilrs>, old: HashSet<Button>, pointer: Option<Pos2> }

const BUTTONS: [Button; 11] = [
    Button::South, Button::East, Button::West, Button::North, Button::LeftTrigger, Button::RightTrigger, Button::LeftTrigger2, Button::RightTrigger2, Button::Start, Button::LeftThumb, Button::DPadDown,
];

/// Removes the small values around the center, and gives fine control near it.
pub fn stick(x: f32, y: f32) -> DVec2 {
    let value = DVec2::new(x as f64, y as f64);
    let length = value.length();
    if length <= 0.14 { return DVec2::ZERO; }
    let strength = ((length - 0.14) / 0.82).min(1.0);
    value / length * strength * strength
}

impl Default for Pad { fn default() -> Self { Self { gilrs: Gilrs::new().ok(), old: HashSet::new(), pointer: None } } }

impl Pad {
    /// Returns the events for the interface.
    pub fn update(&mut self, game: &mut Game, is_active: bool, time: f64) -> Vec<Event> {
        let Some(gilrs) = &mut self.gilrs else { return vec![] };
        while gilrs.next_event().is_some() {}
        let Some((_, pad)) = gilrs.gamepads().next().filter(|_| is_active) else {
            // A controller that stops must not continue to hold a button.
            let old = std::mem::take(&mut self.old);
            if !old.is_empty() { reset(game); }
            return vec![];
        };
        let now: HashSet<Button> = BUTTONS.into_iter().filter(|b| pad.button_data(*b).is_some_and(|d| d.is_pressed() || d.value() > 0.4)).collect();
        let (move_, look) = (stick(pad.value(Axis::LeftStickX), pad.value(Axis::LeftStickY)), stick(pad.value(Axis::RightStickX), pad.value(Axis::RightStickY)));
        let old = std::mem::replace(&mut self.old, now.clone());
        let (pressed, released): (Vec<_>, Vec<_>) = (now.difference(&old).copied().collect(), old.difference(&now).copied().collect());
        if !game.is_controlling() {
            if !old.is_empty() && let Some(session) = game.session() { session.pad_move = Default::default(); }
            return self.move_pointer(game, move_, look, &pressed, &released, time);
        }
        self.pointer = None;
        let Some(session) = game.session() else { return vec![] };
        session.pad_move = move_.as_vec2();
        if look != DVec2::ZERO { session.look(look.x * 1250.0 * time, -look.y * 900.0 * time); }
        for button in pressed {
            match button {
                Button::South => session.press(Action::Jump),
                Button::East => session.press(Action::Sneak),
                Button::LeftThumb => session.press(Action::Run),
                Button::West => session.press(Action::Inventory),
                Button::North => session.press(Action::Map),
                Button::DPadDown => session.press(Action::Drop),
                Button::LeftTrigger => session.change_slot(-1),
                Button::RightTrigger => session.change_slot(1),
                Button::RightTrigger2 => session.button_down(LEFT),
                Button::LeftTrigger2 => session.button_down(RIGHT),
                _ => session.open(Panel::Pause),
            }
        }
        for button in released {
            match button {
                Button::South => session.release(Action::Jump),
                Button::East => session.release(Action::Sneak),
                Button::LeftThumb => session.release(Action::Run),
                Button::RightTrigger2 => session.button_up(LEFT),
                Button::LeftTrigger2 => session.button_up(RIGHT),
                _ => {}
            }
        }
        vec![]
    }

    fn move_pointer(&mut self, game: &mut Game, move_: DVec2, scroll: DVec2, pressed: &[Button], released: &[Button], time: f64) -> Vec<Event> {
        let (mut events, area, modifiers) = (vec![], game.ctx.content_rect(), Modifiers::NONE);
        let place = game.ctx.input(|i| i.pointer.latest_pos()).or(self.pointer).unwrap_or(area.center());
        if move_ != DVec2::ZERO {
            let new = (place + Size::new(move_.x as f32, -move_.y as f32) * 900.0 * time as f32).clamp(area.min, area.max);
            self.pointer = Some(new);
            events.push(Event::PointerMoved(new));
        }
        if scroll.y.abs() > 0.05 {
            events.push(Event::MouseWheel { unit: MouseWheelUnit::Point, delta: Size::new(0.0, (scroll.y * 1100.0 * time) as f32), phase: TouchPhase::Move, source: MouseWheelSource::Unknown, modifiers });
        }
        let place = self.pointer.unwrap_or(place);
        if pressed.contains(&Button::South) { events.push(Event::PointerButton { pos: place, button: PointerButton::Primary, pressed: true, modifiers }); }
        if released.contains(&Button::South) { events.push(Event::PointerButton { pos: place, button: PointerButton::Primary, pressed: false, modifiers }); }
        if pressed.iter().any(|b| matches!(b, Button::East | Button::Start)) && let Some(session) = game.session() {
            if session.client.faint_reason.is_some() { session.client.wake_up(); } else { session.close_panel(); }
        }
        events
    }

    /// The place of the pointer when the controller moved it.
    pub fn pointer(&self) -> Option<Pos2> { self.pointer }
}

fn reset(game: &mut Game) {
    let Some(session) = game.session() else { return };
    session.pad_move = Default::default();
    for action in [Action::Jump, Action::Sneak, Action::Run] { session.release(action); }
    for button in [LEFT, RIGHT] { session.button_up(button); }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_center_of_a_stick_is_quiet() {
        assert_eq!(stick(0.1, 0.05), DVec2::ZERO);
        assert!((stick(0.0, 1.0).y - 1.0).abs() < 1e-6 && stick(0.4, 0.0).x < 0.2);
    }
}
