//! The cat, the villager, and the armor of pets.

use super::*;

pub static ARMOR_COLORS: [u32; 3] = [0xD98450, 0xDCE3E8, 0xA98CF0];

pub fn armor(kind: AnimalKind, look: AnimalLook, coat: AnimalCoat, neck: &[Vec3], position: DVec3, yaw: f32, light: Vec4) -> Vec<Shape> {
    let figure = ShapeBuilder::new(position, yaw, light);
    let level = coat.armor;
    let metal = rgb(ARMOR_COLORS[(level.max(1).min(3) as i32 - 1) as usize]).skin(Skin::Metal);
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
            let wide = dragon_girth(look.breed, coat);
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
    scaled(&figure, look.is_young, size(kind, look.breed, coat))
}
#[derive(Clone, Copy)]
struct CatCoat { main: u32, mark: u32, belly: u32, eye: u32, style: i32 }
/// Style 0 is plain, 1 has stripes, 2 has patches, and 3 has a dark face, dark feet, and a dark tail.
static CATS: [CatCoat; 12] = [CatCoat { main: 0xE08A3C, mark: 0xB4602A, belly: 0xF7E3C4, eye: 0x7DC85A, style: 1 }, CatCoat { main: 0x2A2830, mark: 0x2A2830, belly: 0x3A3842, eye: 0xF2C84A, style: 0 }, CatCoat { main: 0xF4F1EA, mark: 0xF4F1EA, belly: 0xFFFFFF, eye: 0x4C8FD9, style: 0 }, CatCoat { main: 0x8D929B, mark: 0x5C616B, belly: 0xD9DBDE, eye: 0xF2A33A, style: 1 }, CatCoat { main: 0xF1ECE2, mark: 0xD9813A, belly: 0xFFFFFF, eye: 0x6FAE4F, style: 2 }, CatCoat { main: 0xEAD9BE, mark: 0x5A4036, belly: 0xF4E9D6, eye: 0x4C8FD9, style: 3 }, CatCoat { main: 0xF1ECE2, mark: 0x2F2C34, belly: 0xFFFFFF, eye: 0x7DC85A, style: 2 }, CatCoat { main: 0x7A5636, mark: 0x4A3322, belly: 0xCFAE84, eye: 0xF2C84A, style: 1 }, CatCoat { main: 0x6F7F99, mark: 0x6F7F99, belly: 0x9AA8BE, eye: 0xF2A33A, style: 0 }, CatCoat { main: 0xDDBB8A, mark: 0xB98A56, belly: 0xF6E8CE, eye: 0x2FA7A0, style: 1 }, CatCoat { main: 0xD9CFC8, mark: 0x7B6A72, belly: 0xEFE8E2, eye: 0x7D6BD6, style: 3 }, CatCoat { main: 0x3A3036, mark: 0xE08A3C, belly: 0xF1ECE2, eye: 0x6FAE4F, style: 2 }];
/// The color of the paws of a cat on the head of the player.
pub fn paw_color(look: AnimalLook, coat: AnimalCoat) -> Paint {
    let of = |breed: u8| CATS[breed as usize % CATS.len()];
    let is_dark = of(coat.one(look.breed, 1)).style == 3;
    blend(look, coat, |b| if is_dark { of(b).mark } else { of(b).belly }).skin(Skin::Fur)
}

pub fn cat(figure: &ShapeBuilder, look: AnimalLook, coat: AnimalCoat, seconds: f32, speed: f32) -> f32 {
    figure.set_grain(1.0 / 56.0);
    let of = |breed: u8| CATS[breed as usize % CATS.len()];
    // The marks of a baby come from one ancestor, and the colors come from all of them.
    let style = of(coat.one(look.breed, 1)).style;
    let mark = blend(look, coat, |b| of(b).mark).skin(Skin::Fur);
    let main = blend(look, coat, |b| of(b).main).mark(mark).skin(match style { 1 => Skin::Stripes, 2 => Skin::Spots, _ => Skin::Fur });
    let belly = blend(look, coat, |b| of(b).belly).skin(Skin::Fur);
    let foot = if style == 3 { mark } else { belly };
    let end = if style == 0 { main } else { mark };
    let mut neck = v(0.0, 0.40, -0.25);
    if look.is_sitting {
        let lean = turn(0.8, v(1.0, 0.0, 0.0));
        figure.turned(v(0.0, 0.20, 0.03), v(0.09, 0.085, 0.17), main, lean);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.05, 0.11, -0.09), v(0.026, 0.11, 0.028), main);
            figure.add(v(side * 0.05, 0.018, -0.105), v(0.030, 0.018, 0.042), foot);
            figure.add(v(side * 0.085, 0.06, 0.10), v(0.032, 0.06, 0.08), main * 0.92);
            for toe in [-1.0, 0.0, 1.0] { figure.add(v(side * 0.05 + toe * 0.018, 0.014, -0.150), v(0.007, 0.012, 0.006), foot * 0.88); }
        }
        // The tail goes around the feet.
        figure.add(v(0.10, 0.03, 0.20), v(0.09, 0.026, 0.028), main);
        figure.add(v(0.18, 0.03, 0.11), v(0.026, 0.026, 0.08), end);
        neck = v(0.0, 0.41, -0.13);
    } else {
        legs(figure, 0.055, -0.16, 0.17, 0.22, 0.027, main, foot, 0.05, seconds, speed * 1.5, 8.0);
        figure.add(v(0.0, 0.285, 0.01), v(0.085, 0.07, 0.23), main);
        figure.add(v(0.0, 0.212, 0.01), v(0.066, 0.01, 0.19), belly);
        for side in [-1.0, 1.0] {
            figure.add(v(side * 0.080, 0.265, 0.165), v(0.014, 0.060, 0.055), main * 0.95);
            figure.add(v(side * 0.080, 0.275, -0.155), v(0.012, 0.050, 0.045), main * 0.95);
        }
        figure.add(v(0.0, 0.29, -0.232), v(0.060, 0.050, 0.014), belly);
        // The tail stands up, and its end moves.
        let sway = turn((seconds * 2.3).sin() * 0.25, v(0.0, 0.0, 1.0)) * turn(if look.is_fighting { -0.9 } else { -0.25 }, v(1.0, 0.0, 0.0));
        let root = v(0.0, 0.32, 0.23);
        figure.turned(root + (sway * v(0.0, 0.10, 0.02)), v(0.024, 0.11, 0.024), main, sway);
        figure.turned(root + (sway * v(0.0, 0.16, 0.032)), v(0.030, 0.035, 0.030), end * 0.94, sway);
        figure.turned(root + (sway * v(0.0, 0.24, 0.045)), v(0.026, 0.045, 0.026), end, sway);
    }
    let nod = turn((seconds * 1.7).sin() * 0.05, v(1.0, 0.0, 0.0));
    let face = |place: Vec3, half: Vec3, color: Paint, glow: f32| {
        figure.both(neck + (nod * place), half, color, nod, glow);
    };
    face(v(0.0, 0.0, -0.03), v(0.105, 0.085, 0.085), main, 0.0);
    face(v(0.0, -0.035, -0.12), v(0.05, 0.034, 0.018), if style == 3 { mark } else { belly }, 0.0);
    face(v(0.0, -0.012, -0.141), v(0.014, 0.010, 0.005), rgb(0xE59A86), 0.0);
    if style == 1 {
        for x in [-0.045, 0.0, 0.045] { face(v(x, 0.075, -0.05), v(0.011, 0.012, 0.068), mark, 0.0); }
    }
    face(v(0.0, -0.045, -0.1385), v(0.004, 0.018, 0.003), *DARK, 0.0);
    face(v(0.0, -0.064, -0.1365), v(0.020, 0.004, 0.004), *DARK, 0.0);
    for side in [-1.0, 1.0] {
        face(v(side * 0.065, 0.105, -0.01), v(0.030, 0.030, 0.018), end, 0.0);
        face(v(side * 0.065, 0.145, -0.01), v(0.016, 0.016, 0.014), end, 0.0);
        face(v(side * 0.065, 0.105, -0.030), v(0.017, 0.020, 0.004), rgb(0xE59A86), 0.0);
        face(v(side * 0.052, 0.046, -0.119), v(0.026, 0.006, 0.006), end * 0.8, 0.0);
        face(v(side * 0.108, -0.030, -0.060), v(0.010, 0.040, 0.040), belly, 0.0);
        face(v(side * 0.052, 0.018, -0.117), v(0.022, 0.020, 0.005), rgb(of(coat.one(look.breed, 2)).eye), 0.25);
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
    use Skin::{Cloth, Leather, Metal};
    let job = Job::from_raw(look.breed).unwrap_or(Job::Farmer);
    let skin = rgb([0xF0CBA4, 0xC98F66, 0x8A5A3E, 0xE3B48C][mix.pattern as usize % 4]).skin(Skin::Skin);
    let hair = rgb([0x3A2A22, 0x9A5B34, 0xD9B36A, 0x8E8A8C, 0x1F1B1E][mix.pattern as usize % 5]).skin(Skin::Fur);
    let (coat, trim) = match job {
        Job::Farmer => (0x7E9A4E, 0xE8D3A0), Job::Smith => (0x7A4A3A, 0x3A3436), Job::Fisher => (0xE8B93E, 0x2F6F8F), Job::Keeper => (0xA8624A, 0xEFE3CF), Job::Scholar => (0x4A5AA8, 0xE9D27A),
        // The people of the Underglow have their own figure.
        _ => (0x24708F, 0xF4F0FF),
    };
    let (coat, trim) = (rgb(coat).skin(Cloth), rgb(trim).skin(Cloth));
    let (belt, boot, gold, iron) = (rgb(0x5A3B28).skin(Leather), rgb(0x4A342B).skin(Leather), rgb(0xE8C25A), rgb(0xB9BEC4).skin(Metal));
    let trousers = if job == Job::Scholar { coat * 0.8 } else { rgb(0x4E4A55).skin(Cloth) };
    let step = (seconds * 6.0).sin() * 0.45 * (speed / 1.2).min(1.0);
    let breath = (seconds * 1.8).sin() * 0.008;
    for side in [-1.0, 1.0] {
        let swing = turn(side * step, v(1.0, 0.0, 0.0));
        let hip = v(side * 0.11, 0.62, 0.0);
        let leg = |place: Vec3, half: Vec3, color: Paint| figure.turned(hip + (swing * place), half, color, swing);
        leg(v(0.0, -0.26, 0.0), v(0.085, 0.28, 0.09), trousers);
        leg(v(0.0, -0.57, -0.03), v(0.095, 0.05, 0.13), boot);
        leg(v(0.0, -0.50, 0.0), v(0.097, 0.035, 0.102), boot * 1.3);
        leg(v(0.0, -0.545, -0.163), v(0.05, 0.012, 0.004), gold * 0.8);
        // The left knee has a small patch, because the villagers work hard.
        if side < 0.0 && job != Job::Scholar { leg(v(0.0, -0.27, -0.092), v(0.045, 0.045, 0.005), trousers * 1.7); }
        let arm = turn(-side * step * 0.8 + (if look.is_happy && side > 0.0 { 2.6 + (seconds * 9.0).sin() * 0.3 } else { 0.1 }), v(1.0, 0.0, 0.0));
        let shoulder = v(side * 0.29, 1.17, 0.0);
        let sleeve = |place: Vec3, half: Vec3, color: Paint| figure.turned(shoulder + (arm * place), half, color, arm);
        sleeve(v(0.0, -0.19, 0.0), v(0.065, 0.21, 0.08), coat * 0.92);
        sleeve(v(0.0, -0.375, 0.0), v(0.072, 0.028, 0.087), if job == Job::Smith { belt } else { trim });
        sleeve(v(0.0, -0.44, 0.0), v(0.055, 0.05, 0.065), skin);
        sleeve(v(-side * 0.052, -0.43, -0.045), v(0.016, 0.028, 0.020), skin * 0.94);
        // The collar
        figure.turned(v(side * 0.075, 1.245 + breath, -0.128), v(0.065, 0.028, 0.026), trim, turn(side * 0.35, v(0.0, 0.0, 1.0)));
    }
    figure.add(v(0.0, 0.94 + breath, 0.0), v(0.225, 0.34, 0.14), coat);
    figure.add(v(0.0, 0.76 + breath, 0.0), v(0.232, 0.032, 0.147), belt);
    figure.add(v(0.0, 0.76 + breath, -0.150), v(0.038, 0.036, 0.006), gold);
    let head = v(0.0, 1.50 + breath, 0.0);
    let on_head = |place: Vec3, half: Vec3, color: Paint| figure.add(head + place, half, color);
    figure.add(v(0.0, 1.29 + breath, 0.0), v(0.09, 0.04, 0.08), skin * 0.9);
    on_head(Vec3::ZERO, v(0.175, 0.185, 0.165), skin);
    on_head(v(0.0, 0.05, 0.03), v(0.185, 0.15, 0.155), hair);
    on_head(v(0.0, -0.10, 0.075), v(0.165, 0.075, 0.105), hair * 0.9);
    on_head(v(0.0, -0.025, -0.180), v(0.022, 0.034, 0.018), skin * 0.9);
    // Some hair is above the forehead. Its form is different for each villager.
    for lock in 0..4 { on_head(v(-0.125 + lock as f32 * 0.083, 0.135 - ((lock + mix.pattern as usize) % 3) as f32 * 0.018, -0.166), v(0.040, 0.040, 0.012), hair * (0.94 + (lock % 2) as f32 * 0.12)); }
    for side in [-1.0, 1.0] {
        // The eyes are white with a color, and they close for a short moment.
        let open = if (seconds * 0.31 + mix.pattern as f32 * 0.17).fract() < 0.025 { 0.15 } else { 1.0 };
        on_head(v(side * 0.078, 0.015, -0.167), v(0.034, 0.026 * open, 0.004), rgb(0xF8F4EC));
        on_head(v(side * 0.070, 0.015, -0.171), v(0.017, 0.024 * open, 0.004), rgb([0x3F6F9E, 0x5A3B24, 0x4E7A45][mix.pattern as usize % 3]));
        on_head(v(side * 0.070, 0.015, -0.174), v(0.008, 0.014 * open, 0.003), *DARK);
        on_head(v(side * 0.078, 0.063, -0.170), v(0.038, 0.010, 0.007), hair * 0.8);
        on_head(v(side * 0.12, -0.065, -0.166), v(0.028, 0.018, 0.003), rgb(0xE59A86));
        on_head(v(side * 0.186, -0.015, 0.0), v(0.014, 0.040, 0.030), skin * 0.93);
    }
    on_head(v(0.0, -0.110, -0.167), v(0.045, 0.012, 0.004), rgb(0x9B4A44));
    // Three buttons
    if matches!(job, Job::Farmer | Job::Keeper | Job::Scholar) { for y in [0.88, 0.99, 1.10] { figure.add(v(0.0, y + breath, -if job == Job::Farmer { 0.160 } else { 0.170 }), v(0.014, 0.014, 0.006), gold); } }
    match job {
        Job::Farmer => {
            let straw = trim.skin(Skin::Sand);
            on_head(v(0.0, 0.18, 0.0), v(0.33, 0.022, 0.33), straw);
            on_head(v(0.0, 0.25, 0.0), v(0.17, 0.06, 0.17), straw * 0.9);
            on_head(v(0.0, 0.212, 0.0), v(0.176, 0.016, 0.176), rgb(0xB4482E).skin(Cloth));
            figure.add(v(0.0, 0.88, -0.145), v(0.13, 0.22, 0.012), trim * 0.8);
            // The pocket has a carrot and some grain.
            figure.add(v(0.0, 0.715, -0.160), v(0.085, 0.06, 0.010), trim * 0.65);
            figure.add(v(-0.035, 0.785, -0.160), v(0.020, 0.030, 0.008), rgb(0xF08A2E));
            figure.add(v(-0.035, 0.825, -0.160), v(0.026, 0.016, 0.008), rgb(0x5FA03C));
            for x in [0.02, 0.05] { figure.add(v(x, 0.80, -0.160), v(0.007, 0.05, 0.006), rgb(0xE8C25A)); }
            for side in [-1.0, 1.0] { figure.add(v(side * 0.12, 1.17, -0.143), v(0.022, 0.10, 0.008), trim * 0.7); }
        }
        Job::Smith => {
            let apron = trim.skin(Leather) * 1.6;
            figure.add(v(0.0, 0.84, -0.148), v(0.18, 0.34, 0.015), apron);
            for (x, y) in [(-0.155, 1.15), (0.155, 1.15), (-0.155, 0.54), (0.155, 0.54)] { figure.add(v(x, y, -0.166), v(0.012, 0.012, 0.005), iron); }
            figure.add(v(0.06, 0.66, -0.168), v(0.075, 0.07, 0.008), apron * 0.75);
            // A nail and small tools look out of the pocket.
            for (x, high) in [(0.02, 0.05), (0.06, 0.035), (0.10, 0.045)] { figure.add(v(x, 0.74 + high * 0.5, -0.168), v(0.010, high, 0.006), iron); }
            on_head(v(0.0, 0.13, 0.0), v(0.19, 0.045, 0.18), rgb(0xC9433A).skin(Cloth));
            on_head(v(0.19, 0.10, 0.12), v(0.02, 0.07, 0.025), rgb(0xA8352E).skin(Cloth));
            // The beard and some black dust
            on_head(v(0.0, -0.155, -0.145), v(0.13, 0.060, 0.045), hair);
            on_head(v(0.0, -0.215, -0.140), v(0.08, 0.035, 0.035), hair * 0.9);
            on_head(v(0.10, -0.045, -0.169), v(0.022, 0.010, 0.003), rgb(0x4A3A36));
            // The hammer is on the belt.
            figure.add(v(0.25, 0.72, 0.0), v(0.02, 0.15, 0.02), rgb(0x8A6242).skin(Skin::Bark));
            figure.add(v(0.25, 0.86, 0.0), v(0.045, 0.045, 0.09), iron);
        }
        Job::Fisher => {
            on_head(v(0.0, 0.17, 0.0), v(0.24, 0.025, 0.24), trim);
            on_head(v(0.0, 0.24, 0.0), v(0.18, 0.06, 0.175), trim * 1.15);
            on_head(v(0.10, 0.225, -0.178), v(0.028, 0.014, 0.006), rgb(0xE0604C));
            figure.add(v(0.0, 0.94, -0.146), v(0.012, 0.33, 0.01), trim);
            for y in [0.86, 0.98, 1.10] { figure.add(v(0.05, y, -0.15), v(0.02, 0.012, 0.01), gold); }
            figure.add(v(-0.12, 0.90, -0.147), v(0.065, 0.055, 0.008), coat * 0.75);
            // A fish hangs from the belt, and a line is on the shoulder.
            let fish = rgb(0x8FB8C8).skin(Skin::Fish);
            figure.add(v(0.255, 0.62, -0.03), v(0.022, 0.12, 0.055), fish);
            figure.add(v(0.255, 0.475, -0.03), v(0.012, 0.035, 0.075), fish * 0.8);
            figure.add(v(0.279, 0.69, -0.055), v(0.004, 0.012, 0.012), *DARK);
            for step in 0..4 { figure.turned(v(-0.13 + step as f32 * 0.075, 1.13 - step as f32 * 0.11, -0.152), v(0.055, 0.014, 0.012), rgb(0xD9C7A2), turn(-0.95, v(0.0, 0.0, 1.0))); }
        }
        Job::Keeper => {
            let wool = trim.skin(Skin::Wool);
            figure.add(v(0.0, 1.24, 0.0), v(0.20, 0.06, 0.17), wool);
            figure.add(v(0.09, 1.08, -0.155), v(0.05, 0.13, 0.02), wool * 0.94);
            figure.add(v(0.0, 0.645, 0.0), v(0.236, 0.035, 0.152), wool);
            on_head(v(0.0, 0.19, 0.02), v(0.19, 0.05, 0.18), rgb(0x6B4B43).skin(Cloth));
            on_head(v(0.0, 0.165, -0.19), v(0.13, 0.012, 0.06), rgb(0x5A3D36).skin(Cloth));
            on_head(v(-0.15, 0.27, 0.05), v(0.010, 0.07, 0.022), rgb(0xE8B93E).skin(Skin::Feather));
            // A bag with a small bell
            figure.add(v(-0.265, 0.66, 0.0), v(0.045, 0.09, 0.09), belt * 1.3);
            figure.add(v(-0.27, 0.72, 0.0), v(0.050, 0.030, 0.094), belt);
            figure.lit(v(-0.318, 0.68, 0.0), v(0.008, 0.016, 0.016), gold, 0.15);
        }
        Job::Scholar => {
            figure.add(v(0.0, 0.42, 0.0), v(0.235, 0.22, 0.15), coat);
            figure.add(v(0.0, 0.225, 0.0), v(0.241, 0.022, 0.156), trim);
            on_head(v(0.0, 0.24, 0.0), v(0.18, 0.09, 0.17), coat * 0.8);
            on_head(v(0.0, 0.17, 0.0), v(0.188, 0.022, 0.178), trim);
            on_head(v(0.0, 0.345, 0.03), v(0.11, 0.045, 0.10), coat * 0.75);
            figure.lit(head + v(0.0, 0.25, -0.174), v(0.026, 0.026, 0.006), rgb(0x8FE4FF), 0.6);
            figure.add(v(0.0, 0.80, -0.155), v(0.05, 0.40, 0.012), trim);
            // Square glasses
            for side in [-1.0, 1.0] { for (x, y, w, h) in [(0.078, 0.052, 0.046, 0.006), (0.078, -0.022, 0.046, 0.006), (0.120, 0.015, 0.006, 0.040), (0.036, 0.015, 0.006, 0.040)] { on_head(v(side * x, y, -0.181), v(w, h, 0.004), gold); } }
            // The book has pages and a sign on its cover.
            figure.add(v(-0.24, 0.78, -0.10), v(0.05, 0.11, 0.09), rgb(0x9B3A4C).skin(Leather));
            figure.add(v(-0.235, 0.78, -0.105), v(0.038, 0.102, 0.092), rgb(0xF4ECD8).skin(Skin::Plates));
            figure.add(v(-0.291, 0.79, -0.10), v(0.004, 0.035, 0.030), gold);
        }
        _ => {}
    }
    1.9
}
