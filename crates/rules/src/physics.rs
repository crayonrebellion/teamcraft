use crate::block::{Block, BlockKind as K, BlockShape};
use crate::cell;
use crate::position::BlockPosition;
use crate::recipe::Station;
use crate::underglow;
use glam::{DVec2, DVec3, IVec3};

/// Supplies blocks for movement and selection.
pub trait BlockSource {
    /// Returns None when the world at this position is not available.
    fn block(&self, x: i32, y: i32, z: i32) -> Option<Block>;

    fn at(&self, p: BlockPosition) -> Option<Block> { self.block(p.x, p.y, p.z) }

    /// The stations that a player at this position can use.
    fn stations(&self, position: DVec3) -> Vec<Station> {
        let mut found = vec![Station::Hands];
        let p = BlockPosition::at(position);
        for dy in -2..=3 {
            for dz in -4..=4 {
                for dx in -4..=4 {
                    let station = match self.block(p.x + dx, p.y + dy, p.z + dz).map(|b| b.kind()) {
                        Some(K::Workbench) => Station::Workbench,
                        Some(K::Kiln) => Station::Kiln,
                        Some(K::Kettle) => Station::Kettle,
                        Some(K::Stove | K::HotStove) => Station::Stove,
                        _ => continue,
                    };
                    if !found.contains(&station) { found.push(station); }
                }
            }
        }
        found
    }

    /// Finds the first block on a line. The direction must have a length of one.
    fn first_block(&self, start: DVec3, direction: DVec3, reach: f64, stops_at_water: bool) -> Option<BlockHit> {
        let mut cell = start.floor().as_ivec3();
        let (mut step, mut next, mut delta) = (IVec3::ZERO, DVec3::INFINITY, DVec3::INFINITY);
        let (mut normal, mut distance) = (IVec3::ZERO, 0.0);
        for axis in 0..3 {
            if direction[axis] == 0.0 { continue; }
            let is_positive = direction[axis] > 0.0;
            step[axis] = if is_positive { 1 } else { -1 };
            delta[axis] = (1.0 / direction[axis]).abs();
            next[axis] = (cell[axis] as f64 + if is_positive { 1.0 } else { 0.0 } - start[axis]) / direction[axis];
        }
        while distance <= reach {
            let block = self.block(cell.x, cell.y, cell.z)?;
            let place = BlockPosition::new(cell.x, cell.y, cell.z);
            match block.definition().shape {
                BlockShape::Parts => if let Some(hit) = box_hit(block, place, start, direction).filter(|h| h.distance <= reach) { return Some(hit); },
                BlockShape::Empty => {}
                BlockShape::Fluid if !stops_at_water => {}
                _ => return Some(BlockHit { position: place, normal, distance, point: start + direction * distance }),
            }
            let axis = if next.x < next.y { if next.x < next.z { 0 } else { 2 } } else if next.y < next.z { 1 } else { 2 };
            distance = next[axis];
            if !distance.is_finite() { return None; }
            next[axis] += delta[axis];
            cell[axis] += step[axis];
            normal = IVec3::ZERO;
            normal[axis] = -step[axis];
        }
        None
    }
}

/// Finds the nearest small box of one block on the line.
fn box_hit(block: Block, place: BlockPosition, start: DVec3, direction: DVec3) -> Option<BlockHit> {
    let corner = place.corner();
    let mut best: Option<BlockHit> = None;
    for part in block.boxes() {
        // A flat part is difficult to select, so the line can touch a small space above it.
        let (mut low, mut high) = part.corners();
        if block.is_wire() { (low, high) = (DVec3::ZERO, DVec3::new(1.0, 0.12, 1.0)); }
        let (low, high) = (corner + low, corner + high);
        let (mut near, mut far, mut side, mut is_hit) = (0.0f64, f64::INFINITY, IVec3::ZERO, true);
        for axis in 0..3 {
            if direction[axis] == 0.0 {
                if start[axis] < low[axis] || start[axis] > high[axis] { is_hit = false; }
                continue;
            }
            let (a, b) = ((low[axis] - start[axis]) / direction[axis], (high[axis] - start[axis]) / direction[axis]);
            if a.min(b) > near {
                near = a.min(b);
                side = IVec3::ZERO;
                side[axis] = if direction[axis] > 0.0 { -1 } else { 1 };
            }
            far = far.min(a.max(b));
        }
        if is_hit && near <= far && near < best.as_ref().map_or(f64::INFINITY, |b| b.distance) {
            best = Some(BlockHit { position: place, normal: side, distance: near, point: start + direction * near });
        }
    }
    best
}

/// The block that a player looks at.
#[derive(Clone, Debug, PartialEq)]
pub struct BlockHit {
    pub position: BlockPosition,
    /// The empty side of the block that the line touches first.
    pub normal: IVec3,
    pub distance: f64,
    /// The exact point on the surface.
    pub point: DVec3,
}

impl BlockHit {
    pub fn neighbor(&self) -> BlockPosition { self.position + self.normal }
}

/// The controls of a player for one moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveInput {
    /// From -1 to 1. A positive value moves in the direction of the view.
    pub forward: f32,
    /// From -1 to 1. A positive value moves to the right.
    pub side: f32,
    pub jump: bool,
    pub sneak: bool,
    pub sprint: bool,
}

/// The body of a player. The position is the center of the feet.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerBody {
    pub position: DVec3,
    pub velocity: DVec3,
    pub is_flying: bool,
    /// When this is true, the player climbs a step of one block without a jump.
    pub climbs_steps: bool,
    /// Drinks change these values.
    pub speed_factor: f64,
    pub jump_factor: f64,
    /// The direction of the view of a player who flies on a dragon. The dragon goes in this direction.
    pub flight_look: Option<DVec3>,
    /// The largest speed of a fall, or None. Tame birds make a fall slow.
    pub fall_limit: Option<f64>,
    /// True for a player. A geyser throws only players up, so animals and people stay at their places.
    pub rides_geysers: bool,
    /// The height that a horse or a dragon adds to its rider.
    pub extra_height: f64,
    pub is_on_ground: bool,
    pub is_in_water: bool,
    pub is_on_ladder: bool,
    /// The distance of the last fall. The value is zero until the player touches the ground.
    pub landing_distance: f64,
    highest_point: f64,
}

const GRAVITY: f64 = 26.0;
const JUMP_SPEED: f64 = 8.1;
const GAP: f64 = 0.0001;

/// The speed at the start of the way up. The geyser is much weaker on the surface, because a fall hurts more there.
fn geyser_speed(state: u8, is_underglow: bool) -> f64 {
    let height = if state == 0 { 44.0 } else { state as f64 * 4.0 };
    let (height, gravity) = if is_underglow { (height, GRAVITY * underglow::GRAVITY) } else { (height * 0.14, GRAVITY) };
    (2.0 * gravity * height).sqrt()
}

fn touches(a: DVec3, b: DVec3, low: DVec3, high: DVec3) -> bool { a.cmplt(high).all() && b.cmpgt(low).all() }

/// Finds the solid boxes that are in a space. A block that is not available is solid.
fn solid_boxes<W: BlockSource + ?Sized>(low: DVec3, high: DVec3, world: &W, mut visit: impl FnMut(DVec3, DVec3)) {
    // A fence is higher than one block, so the search starts one block lower.
    for y in cell(low.y) - 1..=cell(high.y) {
        for z in cell(low.z)..=cell(high.z) {
            for x in cell(low.x)..=cell(high.x) {
                let corner = DVec3::new(x as f64, y as f64, z as f64);
                let mut add = |a: DVec3, b: DVec3| if touches(a, b, low, high) { visit(a, b) };
                match world.block(x, y, z) {
                    None => add(corner, corner + 1.0),
                    Some(block) => {
                        let definition = block.definition();
                        if !definition.is_solid { continue; }
                        if definition.shape != BlockShape::Parts { add(corner, corner + 1.0); continue; }
                        for part in block.walls() {
                            let (a, b) = part.corners();
                            add(corner + a, corner + b);
                        }
                    }
                }
            }
        }
    }
}

impl PlayerBody {
    pub const WIDTH: f64 = 0.6;
    pub const HEIGHT: f64 = 1.7;
    pub const EYE_HEIGHT: f64 = 1.52;

    /// The body of a player. A geyser throws it up.
    pub fn for_player(position: DVec3) -> Self { Self { rides_geysers: true, ..Self::new(position) } }

    pub fn new(position: DVec3) -> Self {
        Self {
            position, velocity: DVec3::ZERO, is_flying: false, climbs_steps: true, speed_factor: 1.0, jump_factor: 1.0, flight_look: None, fall_limit: None, rides_geysers: false,
            extra_height: 0.0, is_on_ground: false, is_in_water: false, is_on_ladder: false, landing_distance: 0.0, highest_point: position.y,
        }
    }

    pub fn eye(&self) -> DVec3 { self.position + DVec3::new(0.0, Self::EYE_HEIGHT + self.extra_height, 0.0) }

    /// Moves the body. Use a time of 1/60 second or less.
    pub fn step<W: BlockSource + ?Sized>(&mut self, input: &MoveInput, yaw: f32, world: &W, time: f64) {
        self.landing_distance = 0.0;
        // The body waits when the ground is not available.
        let Some(middle) = world.block(cell(self.position.x), cell(self.position.y + 0.5), cell(self.position.z)) else {
            self.velocity = DVec3::ZERO;
            return;
        };
        self.is_in_water = middle.definition().shape == BlockShape::Fluid;
        self.is_on_ladder = !self.is_flying && middle.kind() == K::Ladder;

        let (sin, cos) = (yaw.sin() as f64, yaw.cos() as f64);
        let (forward, side) = (input.forward as f64, input.side as f64);
        let mut wish = DVec2::new(sin * forward + cos * side, -cos * forward + sin * side);
        let length = wish.length();
        if length > 1.0 { wish /= length; }
        let mut speed = if input.sprint { 6.4 } else { 4.4 };
        if self.is_flying { speed = if input.sprint { 20.0 } else { 10.0 }; }
        else if self.is_in_water { speed = if input.sprint { 4.2 } else { 3.0 }; }
        else if input.sneak { speed = 1.7; }
        if !self.is_flying { speed *= self.speed_factor; }
        if self.flight_look.is_some() { self.is_flying = true; }
        let control = if self.is_flying { 9.0 } else if self.is_in_water { 6.0 } else if self.is_on_ground { 16.0 } else { 3.5 };
        let blend = f64::min(control * time, 1.0);
        if self.flight_look.is_none() {
            self.velocity.x += (wish.x * speed - self.velocity.x) * blend;
            self.velocity.z += (wish.y * speed - self.velocity.z) * blend;
        }

        if let Some(look) = self.flight_look {
            // The dragon goes to the place that the player looks at. It is large, so it changes its speed slowly.
            // It waits in the air when no key is down.
            let quick = if input.sprint { 22.0 } else { 13.0 };
            let mut goal = look * (forward * quick) + DVec3::new(cos, 0.0, sin) * (side * quick * 0.6);
            if input.jump { goal.y += quick * 0.6; }
            self.velocity += (goal - self.velocity) * f64::min(3.2 * time, 1.0);
        } else if self.is_flying {
            let rise = input.jump as i32 as f64 - input.sneak as i32 as f64;
            self.velocity.y += (rise * speed * 0.8 - self.velocity.y) * blend;
        } else if self.is_in_water {
            let target = if input.jump { 3.6 } else if input.sneak { -3.2 } else { -1.2 };
            self.velocity.y += (target - self.velocity.y) * f64::min(5.0 * time, 1.0);
        } else if self.is_on_ladder {
            self.velocity.y = if input.jump || input.forward > 0.1 { 2.8 } else if input.sneak { 0.0 } else { -2.4 };
        } else {
            self.velocity.y = (self.velocity.y - GRAVITY * if underglow::contains_x(self.position.x) { underglow::GRAVITY } else { 1.0 } * time).max(-48.0);
            if let Some(limit) = self.fall_limit.filter(|l| self.velocity.y < -l) { self.velocity.y = (self.velocity.y + 80.0 * time).min(-limit); }
            if input.jump && self.is_on_ground { self.velocity.y = JUMP_SPEED * self.jump_factor; }
            if self.rides_geysers && self.is_on_ground && !input.sneak
                && let Some(geyser) = world.block(cell(self.position.x), cell(self.position.y - 0.1), cell(self.position.z)).filter(|b| b.kind() == K::Geyser) {
                self.velocity.y = geyser_speed(geyser.state(), underglow::contains_x(self.position.x));
            }
        }

        let was_on_ground = self.is_on_ground;
        let fall_speed = self.velocity.y;
        let blocked = self.move_along(1, self.velocity.y * time, world);
        self.is_on_ground = blocked && fall_speed <= 0.0;
        if blocked { self.velocity.y = 0.0; }
        if self.is_on_ground && self.is_flying && input.sneak { self.is_flying = false; }
        if was_on_ground && !self.is_on_ground && self.velocity.y <= 0.0 && !self.is_flying && !self.is_in_water && !self.is_on_ladder { self.step_down(world); }

        let can_climb = self.climbs_steps && !input.sneak
            && (((was_on_ground || self.is_in_water || self.is_on_ladder) && !self.is_flying) || self.flight_look.is_some());
        for axis in [0, 2] {
            let before = self.position;
            let distance = self.velocity[axis] * time;
            if !self.move_along(axis, distance, world) {
                if input.sneak && self.is_on_ground && !self.is_flying && !self.touches_ground(world) {
                    self.position = before;
                    self.velocity[axis] = 0.0;
                }
                continue;
            }
            if can_climb && length > 0.1 && self.climb(axis, before, distance, world) { continue; }
            self.velocity[axis] = 0.0;
        }

        if self.is_on_ground {
            if !was_on_ground { self.landing_distance = (self.highest_point - self.position.y).max(0.0); }
            self.highest_point = self.position.y;
        } else if self.is_flying || self.is_in_water || self.is_on_ladder {
            self.highest_point = self.position.y;
        } else {
            self.highest_point = self.highest_point.max(self.position.y);
        }
    }

    /// Moves the body to a new place and ends all movement.
    pub fn place(&mut self, position: DVec3) {
        self.position = position;
        self.velocity = DVec3::ZERO;
        self.highest_point = position.y;
    }

    /// True when a block at this position would touch the body.
    pub fn overlaps(&self, block: BlockPosition) -> bool {
        let half = Self::WIDTH / 2.0;
        touches(block.corner(), block.corner() + 1.0, self.position - DVec3::new(half, 0.0, half), self.position + DVec3::new(half, Self::HEIGHT, half))
    }

    /// True when the solid part of a new block would touch the body.
    pub fn overlaps_block(&self, block: Block, place: BlockPosition) -> bool {
        if !block.definition().is_solid { return false; }
        if block.definition().shape != BlockShape::Parts { return self.overlaps(place); }
        let (low, high) = self.space(self.position);
        block.walls().iter().any(|part| {
            let (a, b) = part.corners();
            touches(place.corner() + a, place.corner() + b, low, high)
        })
    }

    // MARK: Collision

    fn space(&self, point: DVec3) -> (DVec3, DVec3) {
        let half = Self::WIDTH / 2.0 - GAP;
        (point + DVec3::new(-half, GAP, -half), point + DVec3::new(half, Self::HEIGHT + self.extra_height - GAP, half))
    }

    fn is_free<W: BlockSource + ?Sized>(&self, point: DVec3, world: &W) -> bool {
        let (low, high) = self.space(point);
        let mut is_free = true;
        solid_boxes(low, high, world, |_, _| is_free = false);
        is_free
    }

    fn touches_ground<W: BlockSource + ?Sized>(&self, world: &W) -> bool { !self.is_free(self.position - DVec3::new(0.0, 0.05, 0.0), world) }

    /// Moves along one axis. Returns true when a block stops the body.
    fn move_along<W: BlockSource + ?Sized>(&mut self, axis: usize, distance: f64, world: &W) -> bool {
        if distance == 0.0 { return false; }
        let limited = distance.clamp(-0.9, 0.9);
        let mut target = self.position;
        target[axis] += limited;
        if self.is_free(target, world) {
            self.position = target;
            return false;
        }
        // A body that is already in a block can move freely, so a player cannot become locked.
        if !self.is_free(self.position, world) {
            if axis == 1 && limited < 0.0 { return true; }
            self.position = target;
            return false;
        }
        let (low, high) = self.space(target);
        let (start, end) = if axis == 1 { (0.0, Self::HEIGHT + self.extra_height) } else { (-Self::WIDTH / 2.0, Self::WIDTH / 2.0) };
        let mut limit = if limited > 0.0 { f64::INFINITY } else { f64::NEG_INFINITY };
        solid_boxes(low, high, world, |box_low, box_high| {
            limit = if limited > 0.0 { limit.min(box_low[axis] - end - GAP) } else { limit.max(box_high[axis] - start + if axis == 1 { 0.0 } else { GAP }) };
        });
        target[axis] = limit;
        let is_forward = if limited > 0.0 { target[axis] >= self.position[axis] } else { target[axis] <= self.position[axis] };
        if is_forward && self.is_free(target, world) { self.position = target; }
        true
    }

    fn climb<W: BlockSource + ?Sized>(&mut self, axis: usize, start: DVec3, distance: f64, world: &W) -> bool {
        let mut target = start;
        target[axis] += distance + if distance > 0.0 { 0.05 } else { -0.05 };
        let (low, high) = self.space(target);
        let mut top = start.y;
        // A high part, such as a ceiling, is not a step.
        solid_boxes(low, high, world, |_, box_high| if box_high.y - start.y <= 1.01 { top = top.max(box_high.y) });
        if top <= start.y { return false; }
        let above = DVec3::new(start.x, top + GAP, start.z);
        target.y = above.y;
        if !self.is_free(above, world) || !self.is_free(target, world) { return false; }
        self.position = target;
        true
    }

    /// Keeps the body on the ground when it walks down a slope or a stair.
    fn step_down<W: BlockSource + ?Sized>(&mut self, world: &W) {
        if self.is_free(self.position - DVec3::new(0.0, 0.55, 0.0), world) { return; }
        self.move_along(1, -0.55, world);
        self.is_on_ground = true;
        self.velocity.y = 0.0;
    }
}
