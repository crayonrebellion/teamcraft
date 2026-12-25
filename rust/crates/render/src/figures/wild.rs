//! The cat, the villager, and the armor of pets.

use super::*;

pub static ARMOR_COLORS: [u32; 3] = [0xD98450, 0xDCE3E8, 0xA98CF0];

pub fn armor(kind: AnimalKind, look: AnimalLook, level: u8, neck: &[Vec3], position: DVec3, yaw: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let metal = rgb(ARMOR_COLORS[(level.max(1).min(3) as i32 - 1) as usize]);
    let glow: f32 = if level == 3 { 0.25 } else { 0.0 };
    let plate = |place: Vec3, half: Vec3, shade: f32, lean: f32| {
        figure.both(place, half, metal * shade, turn(lean, v(1.0, 0.0, 0.0)), glow);
    };
    match kind {
        AnimalKind::Wolf if look.is_sitting => plate(v(0.0, 0.44, 0.03), v(0.185, 0.175, 0.20), 1.0, 0.75),
        AnimalKind::Wolf => {
            plate(v(0.0, 0.60, 0.10), v(0.185, 0.135, 0.13), 1.0, 0.0);
            plate(v(0.0, 0.60, -0.17), v(0.19, 0.14, 0.11), 0.82, 0.0);
            plate(v(0.0, 0.60, 0.33), v(0.18, 0.13, 0.08), 0.82, 0.0);
        }
        AnimalKind::Cat if look.is_sitting => plate(v(0.0, 0.22, 0.02), v(0.105, 0.09, 0.10), 1.0, 0.7),
        AnimalKind::Cat => {
            plate(v(0.0, 0.30, 0.10), v(0.098, 0.075, 0.08), 1.0, 0.0);
            plate(v(0.0, 0.30, -0.06), v(0.10, 0.078, 0.06), 0.82, 0.0);
        }
        AnimalKind::Horse => {
            let y: f32 = if look.is_sitting { -0.70 } else { 0.0 };
            plate(v(0.0, 0.98 + y, -0.42), v(0.275, 0.235, 0.18), 1.0, 0.0);
            plate(v(0.0, 1.02 + y, 0.48), v(0.27, 0.22, 0.15), 0.82, 0.0);
            plate(v(0.0, 1.34 + y, -0.66), v(0.14, 0.13, 0.19), 0.9, -0.55);
        }
        AnimalKind::Dragon => {
            let y: f32 = if look.is_sitting { -0.55 } else { 0.0 };
            let wide = dragon_girth(look.breed);
            plate(v(0.0, 0.96 + y, -0.44), v(0.36 * wide, 0.25, 0.14), 1.0, 0.0);
            plate(v(0.0, 0.94 + y, 0.52), v(0.31 * wide, 0.22, 0.14), 0.82, 0.0);
            // The plates on the neck follow its joints.
            for (index, size) in [(1, 0.17), (2, 0.155)] {
                let way = neck[(index + 1) as usize] - neck[index as usize];
                figure.both((neck[index as usize] + neck[(index + 1) as usize]) / 2.0 + v(0.0, 0.02, 0.0), v(size, size, way.length() * 0.36), metal * 0.9, arc(v(0.0, 0.0, -1.0), way.normalize()), glow);
            }
        }
        _ => {}
    }
    scaled(&figure, look.is_young, size(kind, look.breed))
}
#[derive(Clone, Copy)]
struct CatCoat { main: u32, mark: u32, belly: u32, eye: u32, style: i32 }
/// Style 0 is plain, 1 has stripes, 2 has patches, and 3 has a dark face, dark feet, and a dark tail.
static CATS: [CatCoat; 12] = [CatCoat { main: 0xE08A3C, mark: 0xB4602A, belly: 0xF7E3C4, eye: 0x7DC85A, style: 1 }, CatCoat { main: 0x2A2830, mark: 0x2A2830, belly: 0x3A3842, eye: 0xF2C84A, style: 0 }, CatCoat { main: 0xF4F1EA, mark: 0xF4F1EA, belly: 0xFFFFFF, eye: 0x4C8FD9, style: 0 }, CatCoat { main: 0x8D929B, mark: 0x5C616B, belly: 0xD9DBDE, eye: 0xF2A33A, style: 1 }, CatCoat { main: 0xF1ECE2, mark: 0xD9813A, belly: 0xFFFFFF, eye: 0x6FAE4F, style: 2 }, CatCoat { main: 0xEAD9BE, mark: 0x5A4036, belly: 0xF4E9D6, eye: 0x4C8FD9, style: 3 }, CatCoat { main: 0xF1ECE2, mark: 0x2F2C34, belly: 0xFFFFFF, eye: 0x7DC85A, style: 2 }, CatCoat { main: 0x7A5636, mark: 0x4A3322, belly: 0xCFAE84, eye: 0xF2C84A, style: 1 }, CatCoat { main: 0x6F7F99, mark: 0x6F7F99, belly: 0x9AA8BE, eye: 0xF2A33A, style: 0 }, CatCoat { main: 0xDDBB8A, mark: 0xB98A56, belly: 0xF6E8CE, eye: 0x2FA7A0, style: 1 }, CatCoat { main: 0xD9CFC8, mark: 0x7B6A72, belly: 0xEFE8E2, eye: 0x7D6BD6, style: 3 }, CatCoat { main: 0x3A3036, mark: 0xE08A3C, belly: 0xF1ECE2, eye: 0x6FAE4F, style: 2 }];
/// The color of the paws of a cat on the head of the player.
pub fn paw_color(breed: u8) -> Vec3 {
    let coat = CATS[(breed as i32 % CATS.len() as i32) as usize];
    rgb(if coat.style == 3 { coat.mark } else { coat.belly })
}

pub fn cat(figure: &ShapeBuilder, look: AnimalLook, seconds: f32, speed: f32) -> f32 {
    let coat = CATS[(look.breed as i32 % CATS.len() as i32) as usize];
    let main = rgb(coat.main);
    let mark = rgb(coat.mark);
    let belly = rgb(coat.belly);
    let foot = if coat.style == 3 { mark } else { belly };
    let end = if coat.style == 0 { main } else { mark };
    let mut neck = v(0.0, 0.40, -0.25);
    if look.is_sitting {
        let lean = turn(0.8, v(1.0, 0.0, 0.0));
        figure.turned(v(0.0, 0.20, 0.03), v(0.09, 0.085, 0.17), main, lean);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.05, 0.11, -0.09), v(0.026, 0.11, 0.028), main);
            figure.add(v(side * 0.05, 0.018, -0.105), v(0.030, 0.018, 0.042), foot);
            figure.add(v(side * 0.085, 0.06, 0.10), v(0.032, 0.06, 0.08), main * 0.92);
        }
        // The tail goes around the feet.
        figure.add(v(0.10, 0.03, 0.20), v(0.09, 0.026, 0.028), main);
        figure.add(v(0.18, 0.03, 0.11), v(0.026, 0.026, 0.08), end);
        neck = v(0.0, 0.41, -0.13);
    } else {
        legs(&figure, 0.055, -0.16, 0.17, 0.22, 0.027, main, foot, 0.05, seconds, speed * 1.5, 8.0);
        figure.add(v(0.0, 0.285, 0.01), v(0.085, 0.07, 0.23), main);
        figure.add(v(0.0, 0.212, 0.01), v(0.066, 0.01, 0.19), belly);
        // The tail stands up, and its end moves.
        let sway = turn((seconds * 2.3).sin() * 0.25, v(0.0, 0.0, 1.0)) * turn(if look.is_fighting { -0.9 } else { -0.25 }, v(1.0, 0.0, 0.0));
        let root = v(0.0, 0.32, 0.23);
        figure.turned(root + (sway * v(0.0, 0.10, 0.02)), v(0.024, 0.11, 0.024), main, sway);
        figure.turned(root + (sway * v(0.0, 0.24, 0.045)), v(0.026, 0.045, 0.026), end, sway);
        if coat.style == 1 {
            for z in [-0.12, 0.0, 0.12] {
                figure.add(v(0.0, 0.30, z), v(0.0875, 0.058, 0.018), mark);
            }
        }
        if coat.style == 2 {
            figure.add(v(0.05, 0.33, 0.08), v(0.0385, 0.027, 0.07), mark);
            figure.add(v(-0.04, 0.30, -0.09), v(0.0475, 0.057, 0.05), mark);
        }
    }
    let nod = turn((seconds * 1.7).sin() * 0.05, v(1.0, 0.0, 0.0));
    let face = |place: Vec3, half: Vec3, color: Vec3, glow: f32| {
        figure.both(neck + (nod * place), half, color, nod, glow);
    };
    face(v(0.0, 0.0, -0.03), v(0.105, 0.085, 0.085), main, 0.0);
    face(v(0.0, -0.035, -0.12), v(0.05, 0.034, 0.018), if coat.style == 3 { mark } else { belly }, 0.0);
    face(v(0.0, -0.012, -0.141), v(0.014, 0.010, 0.005), rgb(0xE59A86), 0.0);
    if coat.style == 1 {
        for x in [-0.045, 0.0, 0.045] {
            face(v(x, 0.075, -0.05), v(0.011, 0.012, 0.068), mark, 0.0);
        }
    }
    if coat.style == 2 {
        face(v(0.058, 0.045, -0.04), v(0.049, 0.045, 0.079), mark, 0.0);
    }
    for side in [-1.0, 1.0] {
        face(v(side * 0.065, 0.105, -0.01), v(0.030, 0.030, 0.018), end, 0.0);
        face(v(side * 0.065, 0.145, -0.01), v(0.016, 0.016, 0.014), end, 0.0);
        face(v(side * 0.052, 0.018, -0.117), v(0.022, 0.020, 0.005), rgb(coat.eye), 0.25);
        face(v(side * 0.052, 0.018, -0.122), v(0.007, 0.018, 0.004), *DARK, 0.0);
        for step in 0..2 {
            face(v(side * 0.10, -0.035 - step as f32 * 0.02, -0.125), v(0.045, 0.003, 0.003), rgb(0xF6F2E8), 0.0);
        }
    }
    if look.is_tame {
        figure.add(neck + (if look.is_sitting { v(0.0, -0.095, 0.01) } else { v(0.0, -0.055, 0.075) }), if look.is_sitting { v(0.08, 0.016, 0.07) } else { v(0.078, 0.062, 0.016) }, owner_color(look));
        figure.lit(neck + v(0.0, -0.115, if look.is_sitting { -0.07 } else { 0.045 }), v(0.016, 0.018, 0.012), rgb(0xF4C04A), 0.4);
    }
    0.6
}
// MARK: Villager
/// The clothes and the tools of a villager show the job.
pub fn villager(figure: &ShapeBuilder, look: AnimalLook, mix: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    let job = Job::from_raw(look.breed).unwrap_or(Job::Farmer);
    let skin = rgb([0xF0CBA4, 0xC98F66, 0x8A5A3E, 0xE3B48C][(mix.pattern as i32 % 4) as usize]);
    let hair = rgb([0x3A2A22, 0x9A5B34, 0xD9B36A, 0x8E8A8C, 0x1F1B1E][(mix.pattern as i32 % 5) as usize]);
    let coat: Vec3;
    let trim: Vec3;
    match job {
        Job::Farmer => {
            (coat, trim) = (rgb(0x7E9A4E), rgb(0xE8D3A0));
        }
        Job::Smith => {
            (coat, trim) = (rgb(0x7A4A3A), rgb(0x3A3436));
        }
        Job::Fisher => {
            (coat, trim) = (rgb(0xE8B93E), rgb(0x2F6F8F));
        }
        Job::Keeper => {
            (coat, trim) = (rgb(0xA8624A), rgb(0xEFE3CF));
        }
        Job::Scholar => {
            (coat, trim) = (rgb(0x4A5AA8), rgb(0xE9D27A));
        }
    }
    let step = (seconds * 6.0).sin() * 0.45 * (speed / 1.2).min(1.0);
    let breath = (seconds * 1.8).sin() * 0.008;
    for side in [-1.0, 1.0] {
        let swing = turn(side * step, v(1.0, 0.0, 0.0));
        let hip = v(side * 0.11, 0.62, 0.0);
        figure.turned(hip + (swing * v(0.0, -0.26, 0.0)), v(0.085, 0.28, 0.09), if job == Job::Scholar { coat * 0.8 } else { rgb(0x4E4A55) }, swing);
        figure.turned(hip + (swing * v(0.0, -0.57, -0.03)), v(0.095, 0.05, 0.13), rgb(0x4A342B), swing);
        let arm = turn(-side * step * 0.8 + (if look.is_happy && side > 0.0 { 2.6 + (seconds * 9.0).sin() * 0.3 } else { 0.1 }), v(1.0, 0.0, 0.0));
        let shoulder = v(side * 0.29, 1.17, 0.0);
        figure.turned(shoulder + (arm * v(0.0, -0.19, 0.0)), v(0.065, 0.21, 0.08), coat * 0.92, arm);
        figure.turned(shoulder + (arm * v(0.0, -0.44, 0.0)), v(0.055, 0.05, 0.065), skin, arm);
    }
    figure.add(v(0.0, 0.94 + breath, 0.0), v(0.225, 0.34, 0.14), coat);
    let head = v(0.0, 1.50 + breath, 0.0);
    figure.add(v(0.0, 1.29 + breath, 0.0), v(0.09, 0.04, 0.08), skin * 0.9);
    figure.add(head, v(0.175, 0.185, 0.165), skin);
    figure.add(head + v(0.0, 0.05, 0.03), v(0.185, 0.15, 0.155), hair);
    for side in [-1.0, 1.0] {
        figure.add(head + v(side * 0.075, 0.01, -0.168), v(0.024, 0.032, 0.006), *DARK);
        figure.add(head + v(side * 0.12, -0.07, -0.167), v(0.028, 0.018, 0.005), rgb(0xE59A86));
    }
    figure.add(head + v(0.0, -0.105, -0.167), v(0.045, 0.012, 0.005), rgb(0x9B4A44));
    match job {
        Job::Farmer => {
            figure.add(head + v(0.0, 0.18, 0.0), v(0.33, 0.022, 0.33), trim);
            figure.add(head + v(0.0, 0.25, 0.0), v(0.17, 0.06, 0.17), trim * 0.9);
            figure.add(v(0.0, 0.88, -0.145), v(0.13, 0.22, 0.012), trim * 0.8);
        }
        Job::Smith => {
            figure.add(v(0.0, 0.84, -0.148), v(0.18, 0.34, 0.015), trim);
            figure.add(head + v(0.0, 0.13, 0.0), v(0.19, 0.045, 0.18), rgb(0xC9433A));
            // The hammer is on the belt.
            figure.add(v(0.25, 0.72, 0.0), v(0.02, 0.15, 0.02), rgb(0x8A6242));
            figure.add(v(0.25, 0.86, 0.0), v(0.045, 0.045, 0.09), rgb(0xB9BEC4));
        }
        Job::Fisher => {
            figure.add(head + v(0.0, 0.17, 0.0), v(0.24, 0.025, 0.24), trim);
            figure.add(head + v(0.0, 0.24, 0.0), v(0.18, 0.06, 0.175), trim * 1.15);
            figure.add(v(0.0, 0.94, -0.146), v(0.012, 0.33, 0.01), trim);
            for y in [0.80, 1.0] {
                figure.add(v(0.05, y, -0.15), v(0.02, 0.02, 0.01), trim);
            }
        }
        Job::Keeper => {
            figure.add(v(0.0, 1.24, 0.0), v(0.20, 0.06, 0.17), trim);
            figure.add(v(0.09, 1.08, -0.155), v(0.05, 0.13, 0.02), trim * 0.94);
            figure.add(head + v(0.0, 0.19, 0.02), v(0.19, 0.05, 0.18), rgb(0x6B4B43));
        }
        Job::Scholar => {
            figure.add(v(0.0, 0.42, 0.0), v(0.235, 0.22, 0.15), coat);
            figure.add(head + v(0.0, 0.24, 0.0), v(0.18, 0.09, 0.17), coat * 0.8);
            figure.add(head + v(0.0, 0.17, 0.0), v(0.188, 0.022, 0.178), trim);
            figure.add(v(0.0, 0.80, -0.155), v(0.05, 0.40, 0.012), trim);
            figure.add(v(-0.24, 0.78, -0.10), v(0.05, 0.11, 0.09), rgb(0x9B3A4C));
        }
    }
    1.9
}
