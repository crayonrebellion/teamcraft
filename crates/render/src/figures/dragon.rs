//! The body of all dragons, and the special parts of the fourteen usual types. The file `colossal.rs` has the parts of the other eight types.

use super::*;

/// All other parts of this file use the size of a small dragon. This number makes the complete figure larger.
pub static DRAGON_SIZE: f32 = 2.0;
/// The size of one type of dragon.
pub fn size(kind: AnimalKind, breed: u8, coat: AnimalCoat) -> f32 {
    if kind == AnimalKind::Dragon { DRAGON_SIZE * coat.dragon_scale(breed) as f32 } else { 1.0 }
}
/// The height of the high saddle on a colossal dragon, in blocks
pub fn saddle_rise(coat: AnimalCoat) -> f32 { if coat.is_colossal && !coat.is_egg { coat.dragon_scale(0) as f32 * 0.5 - 0.5 } else { 0.0 } }
/// The type of the body. The order is the same as the order of the coats.
#[derive(Clone, Copy, PartialEq)]
pub enum DragonBody { Ember, Cinder, Rime, Gale, Bloom, Crag, Moss, Tide, Sol, Prism, Glacier, Dusk, Glow, Dune, Aurora, Abyss, Clockwork, Nebula, Plume, Lantern, Phantom, Hive }

impl DragonBody {
    /// True for the types from the eggs of the Tide Warden.
    pub fn is_great(self) -> bool { self as u8 >= AnimalKind::FIRST_GREAT }
}

pub fn dragon_body(breed: u8) -> DragonBody {
    body_of(breed)
}
/// The types of the parts of one dragon. They are equal for a usual dragon. A baby of two types has parts from both of them.
#[derive(Clone, Copy)]
struct Parts { body: DragonBody, head: DragonBody, tail: DragonBody, wing: DragonBody }

fn parts(breed: u8, coat: AnimalCoat) -> Parts {
    let body = dragon_body(breed);
    let others: Vec<u8> = coat.ancestors(breed).into_iter().filter(|a| *a != breed).collect();
    if others.is_empty() { return Parts { body, head: body, tail: body, wing: body }; }
    let (first, second) = (dragon_body(others[coat.pattern as usize / 2 % others.len()]), dragon_body(others[coat.pattern as usize / 7 % others.len()]));
    // The horns come from one parent, and the tail and the wings come from the other parent.
    if coat.pattern % 2 == 0 { Parts { body, head: first, tail: body, wing: body } } else { Parts { body, head: body, tail: first, wing: second } }
}
/// The width of the body.
pub fn dragon_girth(breed: u8, coat: AnimalCoat) -> f32 { coat.ancestors(breed).iter().map(|a| girth(*a)).sum::<f32>() / 4.0 }

fn girth(breed: u8) -> f32 {
    match dragon_body(breed) {
        DragonBody::Crag => 1.22,
        DragonBody::Gale => 0.8,
        DragonBody::Cinder => 1.12,
        DragonBody::Glacier => 1.28,
        DragonBody::Dusk => 0.84,
        DragonBody::Glow => 1.08,
        DragonBody::Abyss | DragonBody::Hive => 1.16,
        DragonBody::Clockwork => 1.1,
        DragonBody::Aurora | DragonBody::Phantom => 0.86,
        _ => 1.0,
    }
}
#[derive(Clone, Copy)]
struct DragonCoat { main: u32, back: u32, belly: u32, wing: u32, stone: u32 }
/// The colors of each type. The order is the same as the order of the bodies.
static DRAGONS: [DragonCoat; 22] = [DragonCoat { main: 0xB5462E, back: 0x5A2A2E, belly: 0xF2B45A, wing: 0xE07A3A, stone: 0xFF8A2E }, DragonCoat { main: 0x443B40, back: 0xD9622E, belly: 0x7A5A50, wing: 0xA8402A, stone: 0xFF6A2E }, DragonCoat { main: 0xA9D4E6, back: 0x5C8FBF, belly: 0xF2FAFF, wing: 0x7FB6DC, stone: 0x8FE4FF }, DragonCoat { main: 0x5A5FA8, back: 0x2E3368, belly: 0xF2D95A, wing: 0x7D84D6, stone: 0xFFE75A }, DragonCoat { main: 0x7FB56A, back: 0x3F7A55, belly: 0xF6C7D4, wing: 0xE89AB6, stone: 0xFF7FA8 }, DragonCoat { main: 0x9A8C78, back: 0x5E564C, belly: 0xD9CDB4, wing: 0x7E9A6C, stone: 0xE8D2A0 }, DragonCoat { main: 0x3E6B34, back: 0x6B4A2C, belly: 0xB9C77A, wing: 0x5FA03C, stone: 0xB8F04A },
    DragonCoat { main: 0x2F8F9E, back: 0x1F5C74, belly: 0xF4DDB0, wing: 0x59C9BE, stone: 0x8CFFE6 }, DragonCoat { main: 0xE0A63A, back: 0xA8542A, belly: 0xFFF0C2, wing: 0xF2C84E, stone: 0xFFE27A },
    DragonCoat { main: 0xC4B6EA, back: 0x7B57C4, belly: 0xF3EEFF, wing: 0x9ADFE6, stone: 0xE58CFF }, DragonCoat { main: 0x5E93C4, back: 0x34608F, belly: 0xDDF1FF, wing: 0x9CC8EC, stone: 0xBFF0FF },
    DragonCoat { main: 0x3B2F63, back: 0x241C42, belly: 0x8E73BE, wing: 0x6A4FA8, stone: 0xFFF2B8 }, DragonCoat { main: 0x35506B, back: 0x233A52, belly: 0x9FC9C4, wing: 0x3F8FA0, stone: 0x86FFE4 },
    DragonCoat { main: 0xD9B77C, back: 0x9C6B3C, belly: 0xF6E7C6, wing: 0xC98E52, stone: 0xFFC46A },
    DragonCoat { main: 0xDDF0EE, back: 0x4FA8A0, belly: 0xFFFFFF, wing: 0x55E6B0, stone: 0xE77BFF }, DragonCoat { main: 0x16264A, back: 0x0C1530, belly: 0x3E8AA8, wing: 0x2450A0, stone: 0x38E8FF },
    DragonCoat { main: 0xB9782F, back: 0x5E4030, belly: 0xEBD59A, wing: 0x7F9A9C, stone: 0x4FF0C8 }, DragonCoat { main: 0x24154A, back: 0x4A1F7A, belly: 0xD468D8, wing: 0x3B2C9E, stone: 0xFFE9A0 },
    DragonCoat { main: 0x1F9C8E, back: 0xE8523C, belly: 0xFFE9B8, wing: 0x2E6BE0, stone: 0xFFC83A }, DragonCoat { main: 0xC7262E, back: 0xF2B632, belly: 0xFFF1D0, wing: 0xE8602E, stone: 0xFFD75A },
    DragonCoat { main: 0x3C4C62, back: 0x26303F, belly: 0xE6E4D4, wing: 0x55708C, stone: 0x7CFFD0 }, DragonCoat { main: 0xE8A321, back: 0x3A2618, belly: 0xFFE08A, wing: 0xFFE9A8, stone: 0xFFB01E }];
/// The pictures on the scales, the back, and the wings of each type
fn skins(type_: DragonBody) -> (Skin, Skin, Skin) {
    use DragonBody as D;
    match type_ {
        D::Ember => (Skin::Scales, Skin::Scales, Skin::Membrane), D::Cinder => (Skin::Magma, Skin::Stone, Skin::Membrane), D::Rime => (Skin::Scales, Skin::Ice, Skin::Ice),
        D::Gale => (Skin::Storm, Skin::Scales, Skin::Membrane), D::Bloom => (Skin::Petal, Skin::Leaf, Skin::Petal), D::Crag => (Skin::Stone, Skin::Stone, Skin::Leaf),
        D::Moss => (Skin::Bark, Skin::Bark, Skin::Leaf), D::Tide => (Skin::Fish, Skin::Fish, Skin::Membrane), D::Sol => (Skin::Scales, Skin::Scales, Skin::Feather),
        D::Prism => (Skin::Crystal, Skin::Crystal, Skin::Crystal), D::Glacier => (Skin::Ice, Skin::Ice, Skin::Ice), D::Dusk => (Skin::Stars, Skin::Scales, Skin::Stars),
        D::Glow => (Skin::Cap, Skin::Hide, Skin::Cap), D::Dune => (Skin::Sand, Skin::Scales, Skin::Sand),
        D::Aurora => (Skin::Fur, Skin::Fur, Skin::Membrane), D::Abyss => (Skin::Fish, Skin::Hide, Skin::Membrane), D::Clockwork => (Skin::Metal, Skin::Metal, Skin::Metal),
        D::Nebula => (Skin::Stars, Skin::Stars, Skin::Stars), D::Plume => (Skin::Feather, Skin::Feather, Skin::Feather), D::Lantern => (Skin::Scales, Skin::Cloth, Skin::Cloth),
        D::Phantom => (Skin::Hide, Skin::Hide, Skin::Membrane), D::Hive => (Skin::Fur, Skin::Fur, Skin::Crystal),
    }
}
/// The two colors in the breath of a mixed dragon
pub fn breath_colors(look: AnimalLook, coat: AnimalCoat) -> (Paint, Paint) {
    let of = |breed: u8| DRAGONS[breed as usize % DRAGONS.len()];
    (blend(look, coat, |b| of(b).stone), blend(look, coat, |b| of(b).wing) * 1.1)
}
/// The colors of an egg: the shell, two types of spots, and the light in the cracks
pub fn egg_colors(look: AnimalLook, coat: AnimalCoat) -> [Paint; 4] {
    let of = |breed: u8| DRAGONS[breed as usize % DRAGONS.len()];
    let (scales, plates, _) = skins(dragon_body(look.breed));
    [blend(look, coat, |b| of(b).main).mark(blend(look, coat, |b| of(b).stone)).skin(scales), blend(look, coat, |b| of(b).back).skin(plates), blend(look, coat, |b| of(b).belly), blend(look, coat, |b| of(b).stone)]
}
/// The movement of the complete body: it goes down when the wings go up.
pub fn base(look: AnimalLook, motion: DragonMotion) -> f32 {
    if look.is_sitting { -0.55 } else { -(motion.phase - 0.4).sin() * 0.05 * motion.effort * motion.spread }
}
/// The four joints of the neck, and then the head. The neck is high on the ground, and it goes to the front in the air.
/// The lane is -1 or 1 for the two necks at the sides of a dragon with three heads.
pub fn dragon_neck(look: AnimalLook, coat: AnimalCoat, motion: DragonMotion, is_angry: bool, is_ridden: bool, lane: f32, seconds: f32) -> Vec<Vec3> {
    let high = [v(0.0, 1.02, -0.64), v(0.0, 1.17, -0.80), v(0.0, 1.33, -0.91), v(0.0, 1.48, -1.00), v(0.0, 1.64, -1.12)];
    let long = [v(0.0, 0.99, -0.68), v(0.0, 1.05, -0.88), v(0.0, 1.10, -1.07), v(0.0, 1.14, -1.26), v(0.0, 1.18, -1.48)];
    let part = motion.open(0).max(if is_ridden { 0.8 } else { 0.0 });
    let type_ = parts(look.breed, coat).head;
    // High horns must not cover the view of the rider, so these types hold their heads low during a ride.
    let drop: f32 = if !is_ridden && !motion.is_ridden { 0.0 } else {
        match type_ {
            DragonBody::Moss | DragonBody::Dusk | DragonBody::Glow => -0.40,
            DragonBody::Crag | DragonBody::Sol | DragonBody::Prism | DragonBody::Glacier | DragonBody::Gale | DragonBody::Bloom => -0.32,
            DragonBody::Rime => -0.24,
            type_ if type_.is_great() => -0.46,
            _ => -0.08,
        }
    };
    // The rider of a large dragon sits near its back, so all heads are low.
    let drop = if drop < 0.0 && coat.ancestors(look.breed).iter().any(|a| *a >= AnimalKind::FIRST_GREAT) { drop.min(-0.46) } else { drop };
    let low: f32 = (if is_angry { -0.16 } else { 0.0 }) + drop;
    (0..5).into_iter().map(|index| {
    let t = index as f32 / 4.0;
    let wave = (seconds * 1.3 - index as f32 * 0.5).sin() * 0.03 * t;
    let beat = (motion.phase - 1.0 - index as f32 * 0.5).sin() * 0.045 * motion.effort * motion.spread * t;
    // The necks at the sides go away from the center, and their heads are a small amount lower and farther back.
    let side = v(lane * (0.10 + 0.44 * t), lane.abs() * -0.10 * t, lane.abs() * 0.16 * t);
    high[index as usize] + (long[index as usize] - high[index as usize]) * part + side + v(wave * 0.6, wave + beat + low * t + base(look, motion), 0.0)
}).collect::<Vec<_>>()
}
pub fn dragon(figure: &ShapeBuilder, look: AnimalLook, mix: AnimalCoat, motion: DragonMotion, is_ridden: bool, seconds: f32, speed: f32) -> f32 {
    figure.set_grain(0.026);
    let of = |breed: u8| DRAGONS[breed as usize % DRAGONS.len()];
    let Parts { body: type_, head: head_type, tail: tail_type, wing: wing_type } = parts(look.breed, mix);
    let wide = dragon_girth(look.breed, mix);
    // The colors come from all ancestors. The pictures of the scales come from one ancestor.
    let (scales, _, _) = skins(dragon_body(mix.one(look.breed, 3)));
    let (_, plates, _) = skins(type_);
    let (_, _, film) = skins(wing_type);
    let stone = blend(look, mix, |b| of(b).stone);
    let main = blend(look, mix, |b| of(b).main).mark(if scales == Skin::Scales || scales == Skin::Fish { blend(look, mix, |b| of(b).wing) } else { stone }).skin(scales);
    let back = blend(look, mix, |b| of(b).back).skin(plates);
    let belly = blend(look, mix, |b| of(b).belly).skin(Skin::Plates);
    let wing = blend(look, mix, |b| of(b).wing).mark(stone).skin(film);
    let bone = rgb(0xF6F0E2).skin(Skin::Horn);
    let is_angry = look.is_fighting || mix.is_growling;
    let shake = if mix.is_growling { (seconds * 40.0).sin() * 0.012 } else { 0.0 };
    let b = v(shake, base(look, motion), 0.0);
    let thick: f32 = if matches!(type_, DragonBody::Crag | DragonBody::Glacier) { 1.4 } else if type_ == DragonBody::Gale { 0.8 } else { 1.0 };
    if look.is_sitting {
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.33 * wide, 0.10, -0.42), v(0.09 * thick, 0.09, 0.22), main);
            for toe in [-1.0, 0.0, 1.0] {
                figure.add(v(side * 0.33 * wide + toe * 0.055, 0.030, -0.67), v(0.017, 0.022, 0.040), bone);
                figure.add(v(side * 0.34 * wide + toe * 0.060, 0.030, 0.13), v(0.017, 0.022, 0.040), bone);
            }
            figure.add(v(side * 0.34 * wide, 0.14, 0.40), v(0.10 * thick, 0.13, 0.24), main * 0.92);
        }
    } else if look.is_flying {
        // The legs go to the back in the air. Each leg has two parts.
        for (z, side) in [(-0.38, -1.0), (-0.38, 1.0), (0.42, -1.0), (0.42, 1.0)] {
            let swing = (motion.phase - 1.5 - z).sin() * 0.08 * motion.effort;
            let part = motion.open(0);
            let fold = turn(-(if z < 0.0 { 0.9 } else { 1.2 }) * part + swing, v(1.0, 0.0, 0.0));
            let low = turn(-(if z < 0.0 { 1.5 } else { 1.35 }) * part + swing * 2.0, v(1.0, 0.0, 0.0));
            let joint = v(side * 0.22 * wide, 0.78, z) + b;
            let knee = joint + (fold * v(0.0, -0.30, 0.0));
            figure.turned(joint + (fold * v(0.0, -0.15, 0.0)), v(0.082 * thick, 0.18, 0.095 * thick), main * 0.9, fold);
            figure.turned(knee + (low * v(0.0, -0.13, 0.0)), v(0.062 * thick, 0.15, 0.07 * thick), main * 0.82, low);
            figure.turned(knee + (low * v(0.0, -0.29, 0.0)), v(0.08 * thick, 0.045, 0.09 * thick), back, low);
            for toe in [-1.0, 0.0, 1.0] { figure.turned(knee + (low * v(toe * 0.05 * thick, -0.325, -0.09 * thick)), v(0.015, 0.030, 0.020), bone, low); }
        }
    } else {
        legs(figure, 0.24 * wide, -0.40, 0.42, 0.72, 0.09 * thick, main * 0.92, back, 0.12, seconds, speed / size(AnimalKind::Dragon, look.breed, mix), 2.6);
    }
    figure.add(v(0.0, 0.92, 0.0) + b, v(0.30 * wide, 0.21, 0.62), main);
    figure.add(v(0.0, 0.95, -0.42) + b, v(0.325 * wide, 0.20, 0.18), main * 0.96);
    figure.add(v(0.0, 0.72, 0.0) + b, v(0.23 * wide, 0.02, 0.56), belly);
    for step in 0..4 {
        figure.add(v(0.0, 0.705, -0.45 + step as f32 * 0.28) + b, v(0.21 * wide, 0.02, 0.05), belly * 0.86);
    }
    for side in [-1.0, 1.0] {
        figure.add(v(side * (0.30 * wide + 0.004), 0.98, 0.10) + b, v(0.008, 0.10, 0.38), back);
        // The strong parts above the legs, and a row of small plates between them
        figure.add(v(side * 0.285 * wide, 0.84, -0.41) + b, v(0.045 * thick, 0.13, 0.14), main * 0.9);
        figure.add(v(side * 0.285 * wide, 0.84, 0.43) + b, v(0.050 * thick, 0.15, 0.17), main * 0.9);
        for step in 0..4 { figure.add(v(side * (0.30 * wide + 0.010), 0.795, -0.20 + step as f32 * 0.14) + b, v(0.012, 0.030, 0.050), belly * (0.92 - (step % 2) as f32 * 0.12)); }
        // Small plates are on the two sides of the back.
        if !matches!(type_, DragonBody::Moss | DragonBody::Bloom | DragonBody::Glow) {
            for z in [-0.48, 0.32, 0.46] { figure.add(v(side * 0.16 * wide, 1.142, z) + b, v(0.030, 0.022, 0.045), back * 1.12); }
        }
    }
    // Adds a box between two joints. The box is a small amount longer than the space, so there is no gap.
    let link = |a: Vec3, c: Vec3, half: Vec2, color: Paint| -> Quat {
        let way = c - a;
        let long = way.length().max(0.001);
        // The neck goes to the front and the tail goes to the back. The top of each part always stays at the top.
        let rotation = arc(v(0.0, 0.0, if way.z < 0.0 { -1.0 } else { 1.0 }), way / long);
        figure.turned((a + c) / 2.0, v(half.x, half.y, long / 2.0 + 0.035), color, rotation);
        rotation
    };
    // Adds a spike from three boxes. Each box is thinner than the box before it.
    let spike = |start: Vec3, way: Vec3, long: f32, width: f32, color: Paint, glow: f32| {
        let rotation = arc(v(0.0, 1.0, 0.0), way.normalize());
        for (from, to, part) in [(0.0, 0.45, 1.0), (0.40, 0.78, 0.66), (0.73, 1.0, 0.34)] {
            figure.both(start + (rotation * v(0.0, long * (from + to) / 2.0, 0.0)), v(width * part, long * (to - from) / 2.0, width * part), color * (0.88 + 0.2 * from), rotation, glow);
        }
    };
    // Adds five square petals around a point. The rotation shows the direction of the flower.
    let flower = |place: Vec3, rotation: Quat, size: f32, color: Paint| {
        for petal in 0..5 {
            let way = rotation * turn(petal as f32 / 5.0 * 2.0 * PI, v(0.0, 0.0, 1.0));
            figure.turned(place + (way * v(0.0, size * 1.1, 0.0)), v(size * 0.55, size * 0.75, size * 0.16), color * (if petal % 2 == 0 { 1.0 } else { 0.88 }), way);
        }
        figure.both(place, v(size * 0.45, size * 0.45, size * 0.3), rgb(0xFFE08A), rotation, 0.3);
    };
    // Adds thin boxes around a point, such as the light around the sun.
    let rays = |place: Vec3, rotation: Quat, near: f32, long: f32, width: f32| {
        for ray in 0..8 {
            let way = rotation * turn(ray as f32 / 8.0 * 2.0 * PI, v(0.0, 0.0, 1.0));
            let long = if ray % 2 == 0 { long } else { long * 0.68 };
            figure.both(place + (way * v(0.0, near + long, 0.0)), v(width, long, 0.018), if ray % 2 == 0 { stone } else { wing }, way, if ray % 2 == 0 { 0.45 } else { 0.1 });
        }
    };
    let crystals = [stone, wing, back * 1.3];
    let great = colossal::Parts { figure, main, back, belly, wing, stone, wide, seconds, b };
    if type_.is_great() { great.around(type_, !look.is_flying); }
    // The marks on the back. There is a free place for the rider.
    for (index, z) in [-0.50, 0.30, 0.42, 0.55].into_iter().enumerate() {
        let index = index as i32;
        let place = v(0.0, 1.13, z) + b;
        match type_ {
            DragonBody::Rime => {
                spike(place, v(0.0, 1.0, 0.45), if index == 0 { 0.26 } else { 0.46 - index as f32 * 0.05 }, 0.05, belly, 0.12);
                for side in [-1.0, 1.0] {
                    spike(place + v(side * 0.20, -0.04, 0.0), v(side * 0.8, 1.0, 0.5), if index == 0 { 0.18 } else { 0.30 }, 0.04, back * 1.2, 0.08);
                }
            }
            DragonBody::Crag => {
                // Uneven rocks with a small amount of moss.
                figure.add(place + v(if index % 2 == 0 { 0.10 } else { -0.09 }, 0.05, 0.0), v(0.15, 0.09 + (index % 3) as f32 * 0.03, 0.085), back * (if index % 2 == 0 { 1.25 } else { 1.0 }));
                figure.add(place + v(if index % 2 == 0 { -0.14 } else { 0.15 }, 0.02, 0.02), v(0.10, 0.07, 0.07), belly * 0.72);
                figure.add(place + v(if index % 2 == 0 { 0.10 } else { -0.09 }, 0.15 + (index % 3) as f32 * 0.03, 0.0), v(0.11, 0.014, 0.06), wing);
            }
            DragonBody::Moss => {
                // Small plants and square mushrooms grow on the back.
                figure.add(place, v(0.20, 0.03, 0.06), wing * 0.9);
                figure.add(place + v(if index % 2 == 0 { 0.09 } else { -0.08 }, 0.07, 0.0), v(0.018, 0.06, 0.018), rgb(0xEFE3CF));
                figure.lit(place + v(if index % 2 == 0 { 0.09 } else { -0.08 }, 0.14, 0.0), v(0.065, 0.03, 0.065), stone, 0.5);
                figure.add(place + v(if index % 2 == 0 { -0.10 } else { 0.12 }, 0.06, 0.0), v(0.02, 0.07, 0.05), wing * 1.15);
            }
            DragonBody::Bloom => if index > 0 {
                flower(place + v(if index % 2 == 0 { 0.08 } else { -0.08 }, 0.06, 0.0), turn(PI / 2.0, v(1.0, 0.0, 0.0)), 0.055, if index == 2 { belly } else { wing })
            },
            DragonBody::Tide => {
                // A thin sail, as on the back of a fish
                let high = if index == 0 { 0.08 } else { 0.21 - index as f32 * 0.03 };
                figure.add(place + v(0.0, high, 0.0), v(0.012, high, 0.065), wing);
                figure.add(place + v(0.0, high, -0.06), v(0.02, high + 0.03, 0.014), back);
            }
            DragonBody::Sol => spike(place, v(0.0, 1.0, 0.7), if index == 0 { 0.20 } else { 0.32 }, 0.045, if index % 2 == 0 { stone } else { back }, if index % 2 == 0 { 0.4 } else { 0.0 }),
            DragonBody::Prism => {
                for (n, side) in [-1.0f32, 0.0, 1.0].into_iter().enumerate() {
                    let long = if index == 0 { 0.16 } else { 0.40 - side.abs() * 0.16 - (index % 2) as f32 * 0.08 };
                    spike(place + v(side * 0.12, -0.02, 0.0), v(side * 0.55, 1.0, 0.25), long, 0.05, crystals[(n + index as usize) % 3], 0.55);
                }
            }
            DragonBody::Glacier => {
                // Plates of ice lie on each other.
                for (step, wide) in [0.27f32, 0.19, 0.10].into_iter().enumerate() {
                    if index == 0 && step == 2 { continue; }
                    figure.add(place + v(0.0, 0.03 + step as f32 * 0.10, step as f32 * 0.02), v(wide, 0.055, 0.075 - step as f32 * 0.012), [back * 1.5, wing, belly][step]);
                }
            }
            DragonBody::Dusk => {
                figure.add(place, v(0.03, 0.05, 0.06), back);
                for side in [-1.0, 1.0] { figure.lit(place + v(side * (0.10 + (index % 3) as f32 * 0.05), -0.005, side * 0.03), v(0.02, 0.012, 0.02), stone, 0.9 + (seconds * 2.0 + z * 9.0 + side).sin() * 0.3); }
            }
            DragonBody::Glow => {
                let side = if index % 2 == 0 { 0.08 } else { -0.07 };
                let high = if index == 0 { 0.06 } else { 0.10 + (index % 3) as f32 * 0.03 };
                figure.add(place + v(side, high * 0.5, 0.0), v(0.03, high, 0.03), belly);
                figure.lit(place + v(side, high * 1.6, 0.0), v(0.12, 0.04, 0.10), wing, 0.35);
                figure.lit(place + v(side, high * 1.6 + 0.045, 0.0), v(0.06, 0.012, 0.05), stone, 0.9);
            }
            DragonBody::Dune => {
                // Flat dark bands go across the back, as on a snake.
                figure.add(place + v(0.0, 0.005, 0.0), v(0.28, 0.018, 0.045), back);
                figure.add(place + v(0.0, 0.03, 0.0), v(0.10, 0.02, 0.03), wing);
            }
            _ if type_.is_great() => great.on_back(type_, index as usize, place),
            _ => {
                let high = 0.05 + (index % 2) as f32 * 0.03;
                figure.add(v(0.0, 1.16, z) + b, v(0.05, high, 0.045), back);
                figure.add(v(0.0, 1.16 + high + 0.022, z + 0.018) + b, v(0.030, 0.028, 0.028), back * 1.25);
            }
        }
    }
    if type_ == DragonBody::Tide {
        // Small fins at the sides
        for side in [-1.0, 1.0] {
            let swing = turn(side * (0.5 + (seconds * 1.7).sin() * 0.12), v(0.0, 0.0, 1.0));
            figure.turned(v(side * 0.34, 0.80, 0.30) + b + (swing * v(side * 0.10, 0.0, 0.06)), v(0.12, 0.012, 0.10), wing, swing);
        }
    }
    if matches!(type_, DragonBody::Dusk | DragonBody::Glow) {
        for (index, z) in [-0.40, -0.12, 0.16, 0.42].into_iter().enumerate() {
            for side in [-1.0, 1.0] {
                let size = if type_ == DragonBody::Glow { 0.045 } else { 0.022 };
                figure.lit(v(side * (0.30 * wide + 0.006), 0.92 + ((index * 3) % 4) as f32 * 0.045, z) + b, v(0.012, size, size), stone, 0.8 + (seconds * 1.6 + z * 7.0).sin() * 0.3);
            }
        }
    }
    if type_ == DragonBody::Glacier {
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.42, 1.04, -0.46) + b, v(0.11, 0.14, 0.17), wing);
            figure.add(v(side * 0.45, 1.16, -0.44) + b, v(0.08, 0.05, 0.11), belly);
            for (index, z) in [-0.30, 0.0, 0.30].into_iter().enumerate() { spike(v(side * 0.33, 0.76, z) + b, v(side * 0.2, -1.0, 0.0), 0.16 + (index % 2) as f32 * 0.06, 0.035, belly, 0.1); }
        }
    }
    if type_ == DragonBody::Crag {
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.40, 1.06, -0.48) + b, v(0.12, 0.13, 0.15), back * 1.2);
            figure.add(v(side * 0.42, 1.20, -0.46) + b, v(0.08, 0.05, 0.10), belly * 0.75);
            figure.add(v(side * 0.37, 1.00, 0.46) + b, v(0.10, 0.12, 0.14), back);
        }
    }
    if type_ == DragonBody::Moss {
        // Vines hang from the body, and they move slowly.
        for (index, z) in [-0.45, -0.15, 0.16, 0.44].into_iter().enumerate() {
            let index = index as i32;
            for side in [-1.0, 1.0] {
                let long = 0.11 + ((index + (if side > 0.0 { 1 } else { 0 })) % 3) as f32 * 0.05;
                let swing = turn((seconds * 1.4 + z * 3.0).sin() * 0.12, v(1.0, 0.0, 0.0));
                figure.turned(v(side * 0.27, 0.74, z) + b + (swing * v(0.0, -long, 0.0)), v(0.016, long, 0.03), wing * 0.8, swing);
                figure.turned(v(side * 0.27, 0.74, z) + b + (swing * v(0.0, -long * 2.0, 0.0)), v(0.03, 0.03, 0.04), wing * 1.1, swing);
            }
        }
    }
    // The neck has four parts, and the throat has the stone. One type has three necks, and one type has two necks.
    let neck = dragon_neck(look, mix, motion, is_angry, is_ridden, 0.0, seconds).into_iter().map(|it| it + v(shake, 0.0, 0.0)).collect::<Vec<_>>();
    // This box closes the space between the body and the neck.
    let first: f32 = if type_ == DragonBody::Gale { 0.8 } else { 1.0 };
    figure.add((neck[0] + v(0.0, 0.94, -0.56) + b) / 2.0, v(0.15 * first, 0.14 * first, 0.09), main * 0.97);
    let sides = if type_ == DragonBody::Cinder { &[0.0, -1.0, 1.0][..] } else if type_ == DragonBody::Dune { &[-0.62, 0.62][..] } else { &[0.0][..] };
    for lane in sides.iter().copied() {
        // The heads do not move together.
        let time = seconds + lane * 1.9;
        let joints = if lane == 0.0 { neck.clone() } else { dragon_neck(look, mix, motion, is_angry, is_ridden, lane, time).into_iter().map(|it| it + v(shake, 0.0, 0.0)).collect::<Vec<_>>() };
        let part: f32 = if matches!(type_, DragonBody::Cinder | DragonBody::Dune) { 0.84 } else if type_ == DragonBody::Gale { 0.8 } else if type_ == DragonBody::Dusk { 0.86 } else if matches!(type_, DragonBody::Crag | DragonBody::Glacier) { 1.28 } else { 1.0 };
        for index in 0..4 {
            let size = (0.165 - index as f32 * 0.014) * part;
            let rotation = link(joints[index as usize], joints[(index + 1) as usize], Vec2::new(size, size * 0.95), if index % 2 == 0 { main } else { main * 0.94 });
            let middle = (joints[index as usize] + joints[(index + 1) as usize]) / 2.0;
            match head_type {
                DragonBody::Rime => {
                    spike(middle + (rotation * v(0.0, size, 0.0)), rotation * v(0.0, 1.0, 0.5), 0.24, 0.036, belly, 0.12);
                    for side in [-1.0, 1.0] {
                        spike(middle + (rotation * v(side * size, 0.02, 0.0)), rotation * v(side, 0.35, 0.5), 0.16, 0.028, back * 1.2, 0.0);
                    }
                }
                DragonBody::Bloom => {
                    // Two rings of petals make a collar.
                    if index > 1 {
                        for petal in 0..8 {
                            let ring = rotation * turn(petal as f32 / 8.0 * 2.0 * PI + index as f32 * 0.39, v(0.0, 0.0, 1.0)) * turn(0.5, v(1.0, 0.0, 0.0));
                            figure.turned(middle + (ring * v(0.0, 0.20, 0.0)), v(0.062, 0.095, 0.014), (if index == 2 { wing } else { belly }) * (if petal % 2 == 0 { 1.0 } else { 0.9 }), ring);
                        }
                    }
                }
                DragonBody::Crag => figure.turned(middle + (rotation * v(if index % 2 == 0 { 0.05 } else { -0.05 }, size + 0.03, 0.0)), v(0.10, 0.06, 0.07), back * (if index % 2 == 0 { 1.2 } else { 1.0 }), rotation),
                DragonBody::Moss => {
                    let long = 0.07 + (index % 2) as f32 * 0.05;
                    figure.turned(middle + (rotation * v(0.0, size + 0.012, 0.0)), v(size * 0.8, 0.02, 0.07), wing * 0.95, rotation);
                    for side in [-1.0, 1.0] {
                        figure.add(middle + v(side * size * 0.8, -size - long * 0.8, 0.0), v(0.014, long, 0.026), wing * 0.8);
                    }
                }
                DragonBody::Tide => {
                    figure.turned(middle + (rotation * v(0.0, size + 0.05, 0.0)), v(0.012, 0.07, 0.085), wing, rotation);
                    // Three dark lines on each side of the neck
                    if index < 2 { for side in [-1.0, 1.0] { for line in 0..2 { figure.turned(middle + (rotation * v(side * (size + 0.004), 0.0, line as f32 * 0.06 - 0.03)), v(0.006, size * 0.6, 0.012), back, rotation); } } }
                }
                DragonBody::Sol => if index > 0 { rays(middle, rotation * turn(index as f32 * 0.39, v(0.0, 0.0, 1.0)), size, 0.10 + index as f32 * 0.012, 0.034) },
                DragonBody::Prism => {
                    let side = if index % 2 == 0 { 0.5 } else { -0.5 };
                    spike(middle + (rotation * v(side * 0.12, size - 0.02, 0.0)), rotation * v(side, 1.0, 0.4), 0.20, 0.038, crystals[index as usize % 3], 0.55);
                }
                DragonBody::Glacier => {
                    figure.turned(middle + (rotation * v(0.0, size + 0.02, 0.0)), v(size * 0.8, 0.045, 0.07), if index % 2 == 0 { wing } else { back * 1.5 }, rotation);
                    if index > 0 { spike(middle + (rotation * v(0.0, -size, 0.0)), v(0.0, -1.0, 0.1), 0.18, 0.04, belly, 0.1); }
                }
                DragonBody::Dusk | DragonBody::Glow => {
                    figure.turned(middle + (rotation * v(0.0, size + 0.015, 0.0)), v(0.025, 0.03, 0.05), back, rotation);
                    for side in [-1.0, 1.0] { figure.both(middle + (rotation * v(side * (size + 0.004), 0.02, 0.0)), v(0.008, 0.024, 0.024), stone, rotation, 0.8 + (time * 1.8 + index as f32).sin() * 0.3); }
                }
                DragonBody::Dune => {
                    // The wide and flat hood is behind the head.
                    let hood = [0.0, 0.20, 0.25, 0.17][index as usize];
                    if hood > 0.0 {
                        figure.turned(middle, v(hood, size * 0.55, 0.075), back, rotation);
                        figure.turned(middle + (rotation * v(0.0, -size * 0.4, 0.0)), v(hood * 0.86, size * 0.3, 0.05), belly, rotation);
                    }
                    figure.turned(middle + (rotation * v(0.0, size, 0.0)), v(size * 0.7, 0.014, 0.04), wing, rotation);
                }
                _ if head_type.is_great() => great.on_neck(head_type, index as usize, middle, rotation, size),
                _ => figure.turned(middle + (rotation * v(0.0, size + 0.025, 0.01)), v(0.03, 0.045, 0.045), back, rotation),
            }
            // Plates at the throat
            for step in [-0.045, 0.045] { figure.turned(middle + (rotation * v(0.0, -size * 0.95 - 0.006, step)), v(size * 0.72, 0.012, 0.036), belly, rotation); }
            if index == 1 {
                figure.both(middle + (rotation * v(0.0, -size - 0.01, 0.0)), v(0.055, 0.018, 0.055), stone, rotation, if is_angry { 1.4 } else { 0.8 + (time * 2.0).sin() * 0.2 });
            }
        }
        // The head looks a small amount to its own side when there are three heads.
        let nod = turn(-lane * 0.22 + (time * 0.7).sin() * (if lane == 0.0 { 0.0 } else { 0.12 }), v(0.0, 1.0, 0.0)) * turn((time * 1.6).sin() * 0.05 + (if is_angry { -0.1 } else { 0.0 }) - motion.pitch * 0.4, v(1.0, 0.0, 0.0));
        let head = joints[4];
        let large: f32 = if sides.len() > 1 { 0.9 } else if matches!(head_type, DragonBody::Crag | DragonBody::Glacier) { 1.2 } else if head_type == DragonBody::Bloom { 1.15 } else { 1.0 };
        let face = |place: Vec3, half: Vec3, color: Paint, glow: f32| {
            figure.both(head + (nod * place * large), half * large, color, nod, glow);
        };
        let horn = |place: Vec3, way: Vec3, long: f32, width: f32, color: Paint, glow: f32| {
            spike(head + (nod * place * large), nod * way, long * large, width * large, color, glow);
        };
        let jaw: f32 = if is_angry { 0.06 + (seconds * 8.0).sin().abs() * 0.02 } else { 0.0 };
        // A short nose makes the face of the small dragon friendly.
        let nose: f32 = if head_type == DragonBody::Bloom { 0.06 } else { 0.0 };
        face(v(0.0, 0.0, 0.0), v(0.18, 0.13, 0.18), main, 0.0);
        face(v(0.0, -0.02, -0.29 + nose), v(0.13, 0.075, 0.13), main * 1.08, 0.0);
        face(v(0.0, 0.045, -0.36 + nose), v(0.075, 0.018, 0.05), back, 0.0);
        face(v(0.0, -0.115 - jaw, -0.24 + nose), v(0.115, 0.022, 0.16), belly, 0.0);
        // The lips, the tongue, and rows of teeth
        for (index, z) in [-0.165, -0.225, -0.285, -0.345].into_iter().enumerate() {
            for side in [-1.0, 1.0] { face(v(side * 0.122, -0.098 - jaw * 0.2, z + nose), v(0.007, if index % 2 == 0 { 0.016 } else { 0.010 }, 0.010), bone, 0.0); }
        }
        for x in [-0.055, 0.0, 0.055] { face(v(x, -0.098 - jaw * 0.2, -0.424 + nose), v(0.010, 0.014, 0.006), bone, 0.0); }
        for (y, z) in [(0.137, 0.08), (0.140, 0.0)] { face(v(0.0, y, z), v(0.045, 0.012, 0.030), back, 0.0); }
        if is_angry {
            face(v(0.0, -0.090 - jaw, -0.27 + nose), v(0.05, 0.010, 0.12), rgb(0xD9596A), 0.0);
            for side in [-1.0, 1.0] {
                face(v(side * 0.085, -0.10 - jaw * 0.4, -0.39 + nose), v(0.014, 0.03, 0.014), bone, 0.0);
            }
        }
        for side in [-1.0, 1.0] {
            let eye: f32 = if matches!(head_type, DragonBody::Bloom | DragonBody::Glow) { 1.35 } else { 1.0 };
            face(v(side * 0.05, 0.03, -0.423 + nose), v(0.02, 0.014, 0.006), *DARK, 0.0);
            face(v(side * 0.13, 0.115, -0.13), v(0.045, 0.022, 0.07), back, 0.0);
            face(v(side * 0.182, 0.035, -0.08), v(0.008, 0.042 * eye, 0.05 * eye), if is_angry { rgb(0xFF5A36) } else { rgb(0xFFF1C4) }, if is_angry { 1.0 } else { 0.3 });
            face(v(side * 0.188, 0.035, -0.10), v(0.008, 0.034 * eye, 0.018 * eye), *DARK, 0.0);
            face(v(side * 0.193, 0.052, -0.108), v(0.005, 0.009, 0.007), rgb(0xFFFFFF), 0.4);
            // The eyelid closes for a short moment. The cheek has two small plates.
            let lid = if (time * 0.23 + 0.4).fract() < 0.02 { 0.040 } else { 0.010 };
            face(v(side * 0.186, 0.035 + 0.045 * eye - lid * 0.6, -0.08), v(0.012, lid, 0.056 * eye), main * 0.75, 0.0);
            for step in 0..2 { face(v(side * 0.184, -0.055 - step as f32 * 0.030, 0.02 + step as f32 * 0.055), v(0.012, 0.020, 0.040), back * 1.1, 0.0); }
            face(v(side * 0.05, 0.052, -0.415 + nose), v(0.028, 0.010, 0.014), main * 0.85, 0.0);
            match head_type {
                DragonBody::Ember => {
                    // Two flat fins go to the back, and a crown of small flames stands on the head.
                    let fin = turn(side * 0.35, v(0.0, 1.0, 0.0)) * turn(0.25, v(1.0, 0.0, 0.0));
                    figure.turned(head + (nod * v(side * 0.17, 0.10, 0.24)), v(0.02, 0.055, 0.16), wing, nod * fin);
                    figure.turned(head + (nod * v(side * 0.18, -0.02, 0.20)), v(0.016, 0.04, 0.10), back, nod * fin);
                    for flame in 0..2 {
                        horn(v(side * (0.05 + flame as f32 * 0.08), 0.12, 0.02 + flame as f32 * 0.07), v(side * 0.25, 1.0, 0.55), 0.20 - flame as f32 * 0.04 + (seconds * 9.0 + flame as f32 * 2.0 + side).sin() * 0.02, 0.036, stone, 0.9);
                    }
                }
                DragonBody::Cinder => {
                    horn(v(side * 0.12, 0.10, 0.06), v(side * 0.35, 0.8, 1.0), 0.24, 0.04, back, 0.0);
                    face(v(side * 0.17, -0.02, 0.18), v(0.016, 0.06, 0.09), wing, 0.0);
                }
                DragonBody::Rime => {
                    horn(v(side * 0.12, 0.10, 0.04), v(side * 0.45, 1.0, 0.8), 0.36, 0.042, belly, 0.12);
                    horn(v(side * 0.16, 0.02, 0.08), v(side, 0.35, 0.8), 0.26, 0.034, back * 1.2, 0.0);
                    horn(v(side * 0.15, -0.08, 0.06), v(side, -0.35, 0.8), 0.18, 0.028, belly, 0.12);
                }
                DragonBody::Gale => {
                    // Each horn has the form of a flash, and two long ribbons hang from the nose.
                    for (index, place) in [v(0.10, 0.19, 0.05), v(0.17, 0.27, 0.12), v(0.12, 0.35, 0.20), v(0.20, 0.43, 0.28)].into_iter().enumerate() {
                        let index = index as i32;
                        face(v(side * place.x, place.y, place.z), v(0.045 - index as f32 * 0.007, 0.055, 0.04 - index as f32 * 0.006), stone, 0.45);
                    }
                    let mut ribbon = v(side * 0.11, -0.04, -0.34);
                    for step in 0..5 {
                        let next = ribbon + v(side * (0.07 - step as f32 * 0.012), (seconds * 2.2 - step as f32 * 0.8).sin() * 0.05 - 0.02, 0.12);
                        figure.turned(head + (nod * (ribbon + next) / 2.0), v(0.013, 0.02 - step as f32 * 0.002, 0.072), if step % 2 == 0 { belly } else { wing }, nod);
                        ribbon = next;
                    }
                }
                DragonBody::Bloom => {
                    // Two thin feelers have a small bright flower at their ends.
                    horn(v(side * 0.08, 0.12, -0.04), v(side * 0.5, 1.0, 0.1), 0.24, 0.016, back, 0.0);
                    flower(head + (nod * v(side * 0.20, 0.42, -0.02)), nod, 0.042, wing);
                    face(v(side * 0.20, 0.06, 0.12), v(0.014, 0.08, 0.10), wing, 0.0);
                }
                DragonBody::Crag => {
                    horn(v(side * 0.15, 0.06, 0.04), v(side, 0.55, 0.1), 0.20, 0.065, back * 1.3, 0.0);
                    horn(v(side * 0.30, 0.17, 0.05), v(side * 0.15, 0.8, -0.8), 0.20, 0.05, back * 1.5, 0.0);
                    // Two large teeth go up from the jaw.
                    horn(v(side * 0.125, -0.10 - jaw, -0.33), v(side * 0.15, 1.0, -0.1), 0.13, 0.026, bone, 0.0);
                }
                DragonBody::Moss => {
                    // The branches have three ends with leaves.
                    let bark = back * 1.1;
                    horn(v(side * 0.10, 0.10, 0.04), v(side * 0.55, 1.0, 0.5), 0.44, 0.032, bark, 0.0);
                    horn(v(side * 0.18, 0.27, 0.12), v(side * 1.0, 0.5, -0.2), 0.22, 0.024, bark, 0.0);
                    horn(v(side * 0.22, 0.36, 0.17), v(side * -0.2, 1.0, 0.9), 0.20, 0.022, bark, 0.0);
                    for (x, y, z) in [(0.31, 0.49, 0.25), (0.38, 0.37, 0.08), (0.19, 0.55, 0.32)] {
                        face(v(side * x, y, z), v(0.07, 0.045, 0.06), wing * (if y > 0.45 { 1.1 } else { 0.92 }), 0.0);
                    }
                }
                DragonBody::Tide => {
                    // Fins with three bones open and close at the sides of the head.
                    let open = 0.25 + (time * 1.1).sin() * 0.12;
                    for step in 0..3 {
                        let way = nod * turn(side * (0.5 + open), v(0.0, 1.0, 0.0)) * turn(0.75 - step as f32 * 0.6, v(1.0, 0.0, 0.0));
                        figure.turned(head + (nod * v(side * 0.17, 0.03, 0.10)) + (way * v(0.0, 0.0, 0.17)), v(0.012, 0.055, 0.17 - step as f32 * 0.02), wing, way);
                        figure.turned(head + (nod * v(side * 0.17, 0.03, 0.10)) + (way * v(0.0, 0.05, 0.18)), v(0.016, 0.012, 0.19 - step as f32 * 0.02), back, way);
                    }
                    horn(v(side * 0.10, -0.12, -0.30), v(side * 0.5, -0.9, 0.5), 0.20, 0.014, wing, 0.0);
                }
                DragonBody::Sol => {
                    for step in 0..3 {
                        horn(v(side * (0.05 + step as f32 * 0.05), 0.12 - step as f32 * 0.05, 0.08), v(side * (0.25 + step as f32 * 0.55), 1.0 - step as f32 * 0.35, 0.45), 0.28 - step as f32 * 0.03, 0.036, if step == 1 { back } else { stone }, if step == 1 { 0.0 } else { 0.45 });
                    }
                    face(v(side * 0.184, -0.05, 0.04), v(0.006, 0.03, 0.10), stone, 0.3);
                }
                DragonBody::Prism => {
                    horn(v(side * 0.07, 0.10, 0.02), v(side * 0.2, 1.0, 0.5), 0.30, 0.045, crystals[0], 0.6);
                    horn(v(side * 0.14, 0.08, 0.06), v(side * 0.8, 0.8, 0.6), 0.24, 0.04, crystals[1], 0.6);
                    horn(v(side * 0.16, -0.02, 0.08), v(side, 0.05, 0.9), 0.18, 0.034, crystals[2], 0.4);
                }
                DragonBody::Glacier => {
                    // Thick horns go to the sides and then down to the front.
                    horn(v(side * 0.14, 0.08, 0.04), v(side, 0.25, 0.25), 0.24, 0.07, wing, 0.05);
                    horn(v(side * 0.36, 0.13, 0.10), v(side * 0.25, -0.75, -0.7), 0.30, 0.055, belly, 0.1);
                    for step in 0..2 { horn(v(side * (0.03 + step as f32 * 0.06), -0.12 - jaw, -0.20 - step as f32 * 0.08), v(0.0, -1.0, 0.15), 0.20 - step as f32 * 0.06, 0.03, belly, 0.1); }
                }
                DragonBody::Dusk => {
                    // Two bent horns have the form of the moon.
                    for (index, place) in [v(0.13, 0.15, 0.06), v(0.20, 0.23, 0.09), v(0.22, 0.32, 0.11), v(0.18, 0.40, 0.12), v(0.11, 0.45, 0.13)].into_iter().enumerate() {
                        face(v(side * place.x, place.y, place.z), v(0.046 - index as f32 * 0.006, 0.05, 0.036 - index as f32 * 0.004), belly * (1.0 + index as f32 * 0.12), 0.1 + index as f32 * 0.12);
                    }
                    horn(v(side * 0.17, 0.0, 0.10), v(side * 0.7, 0.1, 1.0), 0.26, 0.03, back, 0.0);
                }
                DragonBody::Glow => {
                    let fin = turn(side * 0.7, v(0.0, 1.0, 0.0)) * turn(0.35 + (time * 1.3).sin() * 0.1, v(1.0, 0.0, 0.0));
                    figure.turned(head + (nod * v(side * 0.24, 0.05, 0.20)), v(0.016, 0.09, 0.17), wing, nod * fin);
                    figure.both(head + (nod * v(side * 0.255, 0.05, 0.20)), v(0.012, 0.035, 0.08), stone, nod * fin, 0.7);
                }
                DragonBody::Dune => {
                    horn(v(side * 0.11, 0.10, 0.02), v(side * 0.3, 0.45, 1.0), 0.22, 0.034, back, 0.0);
                    face(v(side * 0.20, -0.04, 0.14), v(0.09, 0.13, 0.03), back, 0.0);
                    face(v(side * 0.20, -0.04, 0.108), v(0.05, 0.08, 0.006), wing, 0.0);
                }
                _ => great.on_head(head_type, side, head, nod, large, jaw),
            }
        }
        great.on_head_center(head_type, head, nod, large);
        if head_type == DragonBody::Dusk { face(v(0.0, 0.134, -0.10), v(0.035, 0.008, 0.035), stone, 1.0); }
        if head_type == DragonBody::Glow {
            // A small lamp hangs from a bent branch in front of the head.
            let swing = (time * 1.9).sin() * 0.03;
            for (y, z) in [(0.17, -0.06), (0.24, -0.15), (0.28, -0.26), (0.27, -0.37)] { face(v(swing * -z * 2.0, y, z), v(0.016, 0.04, 0.05), back, 0.0); }
            face(v(swing, 0.20, -0.42), v(0.055, 0.06, 0.055), stone, 1.3 + (time * 2.4).sin() * 0.2);
        }
        if head_type == DragonBody::Crag {
            horn(v(0.0, 0.05, -0.33), v(0.0, 1.0, -0.35), 0.20, 0.05, back * 1.4, 0.0);
        }
    }
    // The tail has eight parts or more. A wave goes through it from the body to its end.
    let air = motion.spread;
    let count = match tail_type { DragonBody::Gale => 13, DragonBody::Dusk | DragonBody::Dune | DragonBody::Lantern | DragonBody::Phantom => 11, DragonBody::Aurora | DragonBody::Nebula => 10, _ => 8 };
    for lane in (if tail_type == DragonBody::Moss { &[-1.0, 1.0][..] } else { &[0.0][..] }).iter().copied() {
        let mut joint = v(lane * 0.11, 0.92, 0.56) + b;
        for step in 0..count {
            let t = step as f32;
            let f = t * 8.0 / count as f32;
            let size = (0.185 - f * (if tail_type == DragonBody::Crag { 0.012 } else { 0.0175 })) * (if tail_type == DragonBody::Gale { 0.8 } else if tail_type == DragonBody::Dusk { 0.86 } else if matches!(tail_type, DragonBody::Crag | DragonBody::Glacier) { 1.25 } else if lane == 0.0 { 1.0 } else { 0.78 });
            let bend = (seconds * 1.5 - t * 0.55 + lane * 0.6).sin() * (0.03 + t * 0.028) * (1.0 - air * 0.4) * (if tail_type == DragonBody::Gale { 0.7 } else { 1.0 }) + lane * (if step < 4 { 0.055 } else { 0.02 });
            let lift = (motion.phase - 1.2 - t * 0.55 + lane * 0.5).sin() * (0.02 + f * 0.022) * air * (0.35 + motion.effort * 0.65) - (if look.is_sitting { 0.0 } else { (1.0 - air) * (if step < 4 { 0.055 } else if tail_type == DragonBody::Gale { -0.008 } else { -0.02 }) });
            let next = joint + v(bend, lift, 0.19);
            let rotation = link(joint, next, Vec2::new(size, size * 0.9), if step % 2 == 0 { main } else { main * 0.92 });
            let middle = (joint + next) / 2.0;
            if step < count - 1 {
                match tail_type {
                    DragonBody::Rime => spike(middle + (rotation * v(0.0, size * 0.85, 0.0)), rotation * v(0.0, 1.0, 0.6), 0.30 - f * 0.022, 0.04 - f * 0.002, belly, 0.12),
                    DragonBody::Crag => figure.turned(middle + (rotation * v(if step % 2 == 0 { 0.04 } else { -0.04 }, size * 0.9 + 0.025, 0.0)), v(0.09 - f * 0.005, 0.05, 0.06), back * (if step % 2 == 0 { 1.2 } else { 1.0 }), rotation),
                    DragonBody::Moss => figure.turned(middle + (rotation * v(0.0, size * 0.9 + 0.012, 0.0)), v(size * 0.7, 0.018, 0.06), wing * 0.95, rotation),
                    DragonBody::Tide => figure.turned(middle + (rotation * v(0.0, size * 0.9 + 0.05, 0.0)), v(0.012, 0.09 - f * 0.007, 0.09), wing, rotation),
                    DragonBody::Prism => spike(middle + (rotation * v(0.0, size * 0.8, 0.0)), rotation * v(if step % 2 == 0 { 0.4 } else { -0.4 }, 1.0, 0.5), 0.24 - f * 0.018, 0.042 - f * 0.002, crystals[step % 3], 0.5),
                    DragonBody::Glacier => figure.turned(middle + (rotation * v(0.0, size * 0.9 + 0.02, 0.0)), v(size * 0.75, 0.045, 0.065), if step % 2 == 0 { wing } else { back * 1.5 }, rotation),
                    DragonBody::Dusk | DragonBody::Glow => figure.both(middle + (rotation * v(0.0, size * 0.9 + 0.01, 0.0)), v(0.026, 0.014, 0.026), stone, rotation, 0.8 + (seconds * 1.8 - t * 0.7).sin() * 0.4),
                    DragonBody::Dune => figure.turned(middle, v(size + 0.012, size * 0.9 + 0.012, 0.035), back, rotation),
                    _ if tail_type.is_great() => great.on_tail(tail_type, step, middle, rotation, size),
                    _ => figure.turned(middle + (rotation * v(0.0, size * 0.9 + 0.025, 0.0)), v(0.024, 0.038, 0.04), back, rotation),
                }
            }
            joint = next;
            if !(step == count - 1) {
                continue;
            }
            match tail_type {
                DragonBody::Ember => {
                    // A flame burns at the end of the tail.
                    for (index, place) in [v(0.0, 0.0, 0.08), v(0.05, 0.05, 0.17), v(-0.04, 0.02, 0.24), v(0.01, 0.07, 0.31)].into_iter().enumerate() {
                        let index = index as i32;
                        let size = 0.10 - index as f32 * 0.018 + (seconds * 8.0 + index as f32 * 1.7).sin() * 0.008;
                        figure.both(next + (rotation * place), v(size, size, size), if index % 2 == 0 { stone } else { rgb(0xFFD25A) }, rotation, 1.1);
                    }
                }
                DragonBody::Rime => {
                    for (x, y) in [(0.0, 1.0), (0.95, 0.3), (0.6, -0.8), (-0.6, -0.8), (-0.95, 0.3)] {
                        spike(next + (rotation * v(0.0, 0.0, 0.06)), rotation * v(x, y, 0.5), 0.26, 0.036, belly, 0.12);
                    }
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.06)), v(0.09, 0.09, 0.09), back * 1.2, rotation);
                }
                DragonBody::Gale => {
                    for side in [-1.0, 1.0] {
                        figure.turned(next + (rotation * v(side * 0.11, 0.0, 0.18)), v(0.05, 0.012, 0.24), if side > 0.0 { wing } else { belly }, rotation * turn(side * 0.35, v(0.0, 1.0, 0.0)));
                    }
                }
                DragonBody::Bloom => flower(next + (rotation * v(0.0, 0.0, 0.10)), rotation, 0.15, wing),
                DragonBody::Crag => {
                    // A heavy rock is at the end of the tail.
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.12)), v(0.21, 0.16, 0.17), back * 1.15, rotation);
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.12)), v(0.25, 0.08, 0.10), belly * 0.75, rotation);
                    figure.turned(next + (rotation * v(0.0, 0.17, 0.12)), v(0.13, 0.02, 0.11), wing, rotation);
                }
                DragonBody::Moss => {
                    for side in [-1.0, 1.0] {
                        figure.turned(next + (rotation * v(side * 0.07, 0.01, 0.10)), v(0.07, 0.016, 0.12), wing * (if side > 0.0 { 1.1 } else { 0.95 }), rotation * turn(side * 0.5, v(0.0, 1.0, 0.0)));
                    }
                }
                DragonBody::Tide => {
                    // A wide tail, as on a whale
                    for side in [-1.0, 1.0] {
                        let way = rotation * turn(side * 0.75, v(0.0, 1.0, 0.0));
                        figure.turned(next + (rotation * v(side * 0.13, 0.0, 0.14)), v(0.075, 0.016, 0.20), wing, way);
                        figure.turned(next + (rotation * v(side * 0.10, 0.0, 0.10)), v(0.03, 0.024, 0.16), back, way);
                    }
                }
                DragonBody::Sol => {
                    figure.both(next + (rotation * v(0.0, 0.0, 0.08)), v(0.10, 0.10, 0.03), stone, rotation, 1.0);
                    rays(next + (rotation * v(0.0, 0.0, 0.08)), rotation * turn(seconds * 0.5, v(0.0, 0.0, 1.0)), 0.10, 0.09, 0.03);
                }
                DragonBody::Prism => for (index, (x, y)) in [(0.0, 0.1), (0.8, 0.5), (-0.8, 0.5), (0.6, -0.7), (-0.6, -0.7)].into_iter().enumerate() {
                    spike(next, rotation * v(x, y, 1.0), if index == 0 { 0.38 } else { 0.24 }, 0.05, crystals[index % 3], 0.6);
                },
                DragonBody::Glacier => {
                    // A heavy hammer of ice
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.12)), v(0.24, 0.13, 0.13), wing, rotation);
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.12)), v(0.16, 0.19, 0.10), belly, rotation);
                    for side in [-1.0, 1.0] { spike(next + (rotation * v(side * 0.22, 0.0, 0.12)), rotation * v(side, 0.0, 0.2), 0.18, 0.06, belly, 0.1); }
                }
                DragonBody::Dusk => {
                    // The moon is at the end of the tail.
                    for (x, y) in [(0.02, 0.17), (-0.08, 0.13), (-0.13, 0.05), (-0.13, -0.05), (-0.08, -0.13), (0.02, -0.17)] {
                        figure.both(next + (rotation * v(x, y, 0.10)), v(0.05, 0.05, 0.025), stone, rotation, 0.8);
                    }
                }
                DragonBody::Glow => {
                    let swing = turn((seconds * 1.7).sin() * 0.2, v(1.0, 0.0, 0.0));
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.06)) + (swing * v(0.0, -0.07, 0.0)), v(0.014, 0.08, 0.014), back, swing);
                    figure.both(next + (rotation * v(0.0, 0.0, 0.06)) + (swing * v(0.0, -0.20, 0.0)), v(0.085, 0.085, 0.085), stone, swing, 1.2);
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.06)) + (swing * v(0.0, -0.11, 0.0)), v(0.10, 0.018, 0.10), back, swing);
                }
                DragonBody::Dune => for index in 0..4 {
                    // The rings shake and make a small noise when the dragon is angry.
                    let shake = if is_angry { (seconds * 45.0 + index as f32).sin() * 0.02 } else { 0.0 };
                    let size = 0.085 - index as f32 * 0.013;
                    figure.turned(next + (rotation * v(shake, 0.0, 0.05 + index as f32 * 0.085)), v(size, size, 0.034), if index % 2 == 0 { belly } else { back }, rotation);
                },
                DragonBody::Cinder => {
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.13)), v(0.21, 0.020, 0.14), wing, rotation);
                    figure.turned(next + (rotation * v(0.0, 0.0, 0.12)), v(0.03, 0.030, 0.16), back, rotation);
                }
                _ => great.tail_end(tail_type, next, rotation),
            }
        }
    }
    // Each side has a large wing with five joints and a small wing with four joints. The small wing moves later.
    let reach: f32 = if wing_type == DragonBody::Gale { 1.18 } else if wing_type == DragonBody::Dusk { 1.12 } else if wing_type == DragonBody::Crag { 0.95 } else if matches!(wing_type, DragonBody::Aurora | DragonBody::Nebula) { 1.15 } else { 1.0 };
    let glow = match wing_type { DragonBody::Aurora => 0.55, DragonBody::Nebula | DragonBody::Hive => 0.3, DragonBody::Phantom => 0.25, DragonBody::Lantern => 0.12, _ => 0.0 };
    let chord: f32 = if wing_type == DragonBody::Gale { 0.8 } else if matches!(wing_type, DragonBody::Bloom | DragonBody::Tide | DragonBody::Glow | DragonBody::Abyss | DragonBody::Plume) { 1.15 } else if wing_type == DragonBody::Hive { 0.72 } else { 1.0 };
    dragon_wing(figure, v(0.30 * wide, 1.07, -0.34) + b, &[0.40, 0.46, 0.44, 0.38, 0.30].into_iter().map(|it| it * reach).collect::<Vec<_>>(), 0.60 * chord, 0.0, 0.55, motion, back, wing, glow);
    dragon_wing(figure, v(0.30 * wide, 1.03, 0.28) + b, &[0.30, 0.34, 0.32, 0.26].into_iter().map(|it| it * reach).collect::<Vec<_>>(), 0.46 * chord, 1.3, 0.10, motion, back, wing * 0.92, glow);
    if look.is_tame {
        let part: f32 = if matches!(type_, DragonBody::Crag | DragonBody::Glacier) { 1.28 } else if type_ == DragonBody::Dune { 1.2 } else if type_ == DragonBody::Cinder { 0.95 } else { 1.0 };
        let _ = link(neck[0] + (neck[1] - neck[0]) * 0.35, neck[0] + (neck[1] - neck[0]) * 0.65, Vec2::new(0.182 * part, 0.175 * part), owner_color(look));
        if !look.is_young {
            let leather = rgb(0x6B432E).skin(Skin::Leather);
            let metal = rgb(0xE8C25A).skin(Skin::Metal);
            // A colossal dragon has a high saddle, so its rider sees over the head.
            let up = v(0.0, saddle_rise(mix) / (DRAGON_SIZE * mix.dragon_scale(look.breed) as f32), 0.0);
            // The rider does not grow, so the saddle of a large dragon is a small part of its back.
            let part = if mix.is_colossal { (mix.dragon_scale(look.breed) as f32).powf(-0.75) } else { 1.0 };
            let seat = |place: Vec3, half: Vec3, color: Paint| figure.add(v(place.x * part, place.y, -0.10 + (place.z + 0.10) * part) + b + up, v(half.x * part, half.y * part, half.z * part), color);
            if up.y > 0.0 {
                figure.add(v(0.0, 1.13, -0.10) + b + up / 2.0, v(0.13 * part, up.y / 2.0 + 0.02, 0.11 * part), leather * 0.8);
                for x in [-1.0, 1.0] { for z in [-1.0, 1.0] { figure.add(v(x * 0.14 * part, 1.13, z * 0.12 * part - 0.10) + b + up / 2.0, v(0.014 * part, up.y / 2.0 + 0.03, 0.014 * part), metal); } }
            }
            for side in [-1.0, 1.0] {
                figure.add(v(side * (0.315 * wide + 0.006), 0.90, -0.10) + b, v(0.010, 0.17, 0.030), leather);
                figure.add(v(side * (0.315 * wide + 0.014), 0.72, -0.10) + b, v(0.018, 0.014, 0.055), metal);
                seat(v(side * 0.10, 1.145, -0.255), v(0.022, 0.030, 0.020), metal);
            }
            figure.add(v(0.0, 1.10, -0.10) + b, v(0.315 * wide, 0.045, 0.17 * part.sqrt()), owner_color(look));
            seat(v(0.0, 1.15, -0.10), v(0.17, 0.025, 0.14), leather);
            seat(v(0.0, 1.18, 0.05), v(0.13, 0.045, 0.025), leather * 1.25);
        }
    }
    1.8
}
/// Adds one wing on each side. The front value turns the first part of the wing to the front, so the wing has an elbow. Each part of the wing starts at the end of the part before it, so a wave goes from the body to the tip.
#[allow(clippy::too_many_arguments)]
pub fn dragon_wing(figure: &ShapeBuilder, root: Vec3, lengths: &[f32], chord: f32, late: f32, front: f32, motion: DragonMotion, bone: Paint, skin: Paint, glow: f32) {
    let film = skin.skin;
    // On the ground, the parts lie on the side of the body. The first number of each part shows its direction: 1 is the back, and -1 is the front.
    let folded = |way: f32| -> Quat {
        Quat::from_mat3(&Mat3::from_cols(v(0.0, 0.0, way), v(-way, 0.0, 0.0), v(0.0, -1.0, 0.0)))
    };
    let ways = [1.0, -1.0, 1.0, 1.0, 1.0];
    let rest = [0.20, -0.02, -0.06, -0.08, -0.10];
    let beat = [0.46, 0.20, 0.24, 0.27, 0.30];
    let bends = [0.02, 0.10, 0.15, 0.15, 0.14];
    let power = 0.10 + 0.90 * motion.effort;
    let mut joint = root;
    let mut lift: f32 = 0.0;
    let mut sweep = -front;
    joint.x += 0.03 * (1.0 - motion.open(0));
    for (index, length) in lengths.iter().enumerate() {
        let index = index as i32;
        let t = index as f32;
        let phase = motion.phase - late - t * 0.62;
        let open = motion.open(index);
        lift += rest[index as usize] + beat[index as usize] * power * phase.sin();
        // The wing bends to the back when it goes up, and it is straight when it goes down.
        sweep += 0.05 + front * 0.28 + bends[index as usize] * power * phase.cos().max(0.0);
        let twist = phase.cos() * 0.20 * power;
        let flight = turn(lift, v(0.0, 0.0, 1.0)) * turn(-sweep, v(0.0, 1.0, 0.0)) * turn(twist, v(1.0, 0.0, 0.0));
        let ground = turn(if index < 2 { -0.06 * ways[index as usize] } else { 0.10 }, v(1.0, 0.0, 0.0)) * folded(ways[index as usize]);
        let rotation = ground.slerp(flight, open);
        let end = joint + (rotation * v(*length, 0.0, 0.0));
        // The wing becomes smaller at its tip, and the skin is narrow on the ground.
        let wide = chord * (1.0 - t * t * 0.035) * (0.58 + 0.42 * open);
        let thick = 0.040 - t * 0.0055;
        let color = skin * (if index % 2 == 0 { 1.0 } else { 0.90 });
        let add = |place: Vec3, half: Vec3, color: Paint| {
            let p = joint + (rotation * place);
            let glow = if color.skin == film { glow } else { 0.0 };
            figure.both(p, half, color, rotation, glow);
            // The other side is a mirror picture.
            let mirror = Quat::from_xyzw(rotation.x, -rotation.y, -rotation.z, rotation.w);
            figure.both(v(-p.x, p.y, p.z), half, color, mirror, glow);
        };
        add(v(length / 2.0, 0.0, 0.0), v(length / 2.0 + 0.02, thick, thick * 1.15), bone);
        add(v(0.0, 0.0, 0.0), v(thick * 1.45, thick * 1.45, thick * 1.6), bone * 1.12);
        add(v(length / 2.0, -0.004, wide * 0.42), v(length / 2.0 + 0.012, 0.011, wide * 0.42), color);
        // The back edge has steps, and a thin bone goes through the skin at each joint.
        add(v(length * 0.32, -0.004, wide * 0.90), v(length * 0.32, 0.009, wide * 0.10), color * 0.86);
        add(v(0.01, 0.004, wide * 0.48), v(0.014, 0.018, wide * 0.50), bone * 1.05);
        // A second thin bone, and small points at the back edge
        add(v(length * 0.52, 0.002, wide * 0.40), v(0.009, 0.014, wide * 0.42), bone * 0.95);
        for step in 0..2 { add(v(length * (0.18 + step as f32 * 0.34), -0.004, wide * 1.015), v(length * 0.085, 0.008, 0.022), color * 0.78); }
        if index > 0 && index < 4 { add(v(0.0, 0.012, -thick * 2.0), v(thick * 0.45, thick * 0.45, thick * 1.1), rgb(0xF0E8D6).skin(Skin::Horn)); }
        if index == lengths.len() as i32 - 1 {
            add(v(length + 0.03, -0.002, wide * 0.24), v(0.045, 0.010, wide * 0.22), color * 0.86);
        }
        joint = end;
        // The parts of a closed wing lie on each other.
        joint.x += 0.012 * (1.0 - open);
    }
}
