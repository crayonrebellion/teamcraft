//! The look control for a mouse that gives places on the screen, and no steps.
//!
//! A usual mouse tells the game how far it moved. Remote Desktop, virtual computers, and tablets tell the game only
//! where the pointer is. For these, the game measures the distance between two places. It moves the pointer back to
//! the center when the pointer comes near a side of the window. Some programs for remote control do not permit this
//! move. Then the view continues to turn while the pointer stays near the side.

/// A place or a step, in pixels.
pub type Pair = (f64, f64);

/// The part of the window at each side where the pointer must go back.
const SIDE: f64 = 0.15;
/// The longest time in seconds until the other computer moves its pointer.
const WAIT: f64 = 1.0;
/// The speed of the turn at the side of the window, in pixels for each second.
const TURN: f64 = 900.0;

#[derive(Default)]
pub struct Pointer {
    /// The last place that counts for the next step.
    last: Pair,
    /// The place before the game moved the pointer, until the other computer shows that it moved the pointer too.
    old: Option<Pair>,
    target: Pair,
    move_time: f64,
    refusals: u32,
    moves: u32,
}

fn distance(a: Pair, b: Pair) -> f64 { (a.0 - b.0).hypot(a.1 - b.1) }

/// The depth of a place in the side area: -1 at the start of the window, 0 in the middle area, and 1 at the end.
fn depth(place: f64, size: f64) -> f64 {
    let part = place / size.max(1.0);
    if part < SIDE { (part / SIDE - 1.0).max(-1.0) } else if part > 1.0 - SIDE { ((part - 1.0) / SIDE + 1.0).min(1.0) } else { 0.0 }
}

impl Pointer {
    /// The other computer does not move its pointer when the game asks for it.
    fn is_fixed(&self) -> bool { self.refusals >= 2 }

    /// Starts the control. The pointer is at the given place. Returns the place where the game must put the pointer.
    pub fn start(&mut self, place: Pair, size: Pair, now: f64) -> Pair {
        self.last = place;
        self.go_back(size, now)
    }

    fn go_back(&mut self, size: Pair, now: f64) -> Pair {
        // Windows ignores a second move to the same place, so the target changes a little each time.
        self.moves += 1;
        self.target = ((size.0 / 2.0).floor() + (self.moves % 3) as f64, (size.1 / 2.0).floor());
        (self.old, self.last, self.move_time) = (Some(self.last), self.target, now);
        self.target
    }

    /// Returns the step of the mouse, and the place where the game must put the pointer.
    pub fn moved(&mut self, place: Pair, size: Pair, now: f64) -> (Pair, Option<Pair>) {
        let from = match self.old {
            // This is the message about the move of the game. It does not show what the other computer does.
            Some(_) if distance(place, self.target) < 1.5 => return ((0.0, 0.0), None),
            Some(old) if distance(place, old) <= distance(place, self.last) => {
                self.old = Some(place);
                if now - self.move_time > WAIT { (self.old, self.last, self.refusals) = (None, place, self.refusals + 1); }
                old
            }
            Some(_) => {
                (self.old, self.refusals) = (None, 0);
                std::mem::replace(&mut self.last, place)
            }
            None => std::mem::replace(&mut self.last, place),
        };
        // A very large step is a jump of the pointer, and not a movement of the hand. A slow computer gives large steps too,
        // so the limit is high.
        let step = if distance(place, from) > size.0.max(size.1) / 2.0 { (0.0, 0.0) } else { (place.0 - from.0, place.1 - from.1) };
        let is_at_side = depth(place.0, size.0) != 0.0 || depth(place.1, size.1) != 0.0;
        (step, (is_at_side && self.old.is_none() && !self.is_fixed()).then(|| self.go_back(size, now)))
    }

    /// The step for a pointer that stays near a side, when the game cannot move the pointer back.
    pub fn turn(&self, size: Pair, time: f64) -> Pair {
        if !self.is_fixed() || self.old.is_some() { return (0.0, 0.0); }
        (depth(self.last.0, size.0) * TURN * time, depth(self.last.1, size.1) * TURN * time)
    }
}

/// True when the mouse gives places and no steps.
#[cfg(not(windows))]
pub fn gives_places() -> bool { is_forced() }

#[cfg(not(windows))]
pub fn is_remote() -> bool { is_forced() }

/// The option for a test of this control on a computer with a usual mouse.
fn is_forced() -> bool {
    static IS_FORCED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| crate::demo::has("--remote-mouse"));
    *IS_FORCED
}

#[cfg(windows)]
pub use windows::{gives_places, is_remote, watch};

#[cfg(windows)]
mod windows {
    use std::ffi::c_void;
    use std::sync::LazyLock;
    use std::sync::atomic::{AtomicBool, Ordering};
    use windows_sys::Win32::UI::Input::{GetRawInputData, RAWINPUT, RAWINPUTHEADER, RID_INPUT, RIM_TYPEMOUSE};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, MSG, SM_REMOTESESSION, WM_INPUT};

    /// The flag of Windows for a mouse message with a place.
    const IS_PLACE: u16 = 1;

    /// Remote Desktop gives places. The first message of the mouse can change this value.
    static GIVES_PLACES: LazyLock<AtomicBool> = LazyLock::new(|| AtomicBool::new(unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0));

    /// Does the player see the game through Remote Desktop?
    pub fn is_remote() -> bool { super::is_forced() || unsafe { GetSystemMetrics(SM_REMOTESESSION) } != 0 }

    pub fn gives_places() -> bool { super::is_forced() || GIVES_PLACES.load(Ordering::Relaxed) }

    /// Looks at each message before the window gets it. The window library reads the places as steps, so the game must
    /// know the difference. Returns false, because the window must get the message too.
    pub fn watch(message: *const c_void) -> bool {
        // SAFETY: The window library gives a pointer to a message that is valid during this call.
        let message = unsafe { &*message.cast::<MSG>() };
        if message.message != WM_INPUT { return false; }
        // SAFETY: Zero is a correct value for all the fields. Windows writes no more than the given size.
        let mut input: RAWINPUT = unsafe { std::mem::zeroed() };
        let mut size = size_of::<RAWINPUT>() as u32;
        let count = unsafe { GetRawInputData(message.lParam as _, RID_INPUT, (&raw mut input).cast(), &mut size, size_of::<RAWINPUTHEADER>() as u32) };
        if count == u32::MAX || count == 0 || input.header.dwType != RIM_TYPEMOUSE { return false; }
        // SAFETY: The type in the header shows that the data is from a mouse.
        let mouse = unsafe { input.data.mouse };
        if mouse.lLastX != 0 || mouse.lLastY != 0 { GIVES_PLACES.store(mouse.usFlags & IS_PLACE != 0, Ordering::Relaxed); }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: Pair = (1000.0, 600.0);

    /// Moves the hand in small steps on the other computer, and returns the sum of the steps in the game.
    fn play(pointer: &mut Pointer, obeys: bool, delay: usize, echoes: bool, count: usize) -> f64 {
        let (mut place, mut sum, mut now) = ((900.0, 300.0), 0.0, 0.0);
        let mut orders = std::collections::VecDeque::from([(0, pointer.start(place, SIZE, now))]);
        for i in 0..count {
            now += 0.01;
            while let Some(&(time, target)) = orders.front() && i >= time + delay {
                orders.pop_front();
                if obeys { place = target; }
            }
            place = ((place.0 + 7.0).min(SIZE.0 - 1.0), place.1);
            let (step, target) = pointer.moved(place, SIZE, now);
            sum += step.0;
            if let Some(target) = target {
                orders.push_back((i, target));
                if echoes { assert_eq!(pointer.moved(target, SIZE, now), ((0.0, 0.0), None)); }
            }
            sum += pointer.turn(SIZE, 0.01).0;
        }
        sum
    }

    #[test]
    fn the_view_follows_the_hand_through_many_moves_of_the_pointer() {
        for delay in [0, 3, 10] {
            for echoes in [false, true] {
                let sum = play(&mut Pointer::default(), true, delay, echoes, 1000);
                assert!((6300.0..=7000.0).contains(&sum), "delay {delay}, echoes {echoes}: {sum}");
            }
        }
    }

    #[test]
    fn the_view_turns_at_the_side_when_the_pointer_cannot_go_back() {
        let mut pointer = Pointer::default();
        let sum = play(&mut pointer, false, 3, true, 1000);
        assert!(pointer.is_fixed() && sum > 4000.0, "{sum}");
        assert!(pointer.turn(SIZE, 1.0).0 > 800.0);
        // In the middle area, the view is quiet.
        for x in (500..990).rev().step_by(20) { pointer.moved((x as f64, 300.0), SIZE, 20.0); }
        assert_eq!(pointer.turn(SIZE, 1.0), (0.0, 0.0));
    }

    #[test]
    fn a_jump_of_the_pointer_does_not_turn_the_view() {
        let mut pointer = Pointer::default();
        pointer.start((500.0, 300.0), SIZE, 0.0);
        pointer.moved((510.0, 300.0), SIZE, 0.1);
        assert_eq!(pointer.moved((520.0, 300.0), SIZE, 0.2).0, (10.0, 0.0));
        assert_eq!(pointer.moved((820.0, 300.0), SIZE, 0.3).0, (300.0, 0.0));
        pointer.start((820.0, 300.0), SIZE, 1.0);
        pointer.moved((500.0, 300.0), SIZE, 1.1);
        pointer.moved((160.0, 300.0), SIZE, 1.2);
        assert_eq!(pointer.moved((840.0, 300.0), SIZE, 1.3).0, (0.0, 0.0));
    }
}
