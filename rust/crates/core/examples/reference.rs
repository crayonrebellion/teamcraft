//! Prints a report about the rules and the terrain. A Swift program printed the same report from version 0.6,
//! so a comparison of the two shows that both versions of the game make the same worlds.
use glimmer_core::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn fnv(values: impl IntoIterator<Item = u64>) -> String {
    format!("{:x}", values.into_iter().fold(0xcbf29ce484222325u64, |h, v| (h ^ v).wrapping_mul(0x100000001b3)))
}
fn join<T>(list: impl IntoIterator<Item = T>, by: &str, text: impl Fn(T) -> String) -> String { list.into_iter().map(text).collect::<Vec<_>>().join(by) }
fn camel(value: impl std::fmt::Debug) -> String {
    let text = format!("{value:?}");
    text[..1].to_lowercase() + &text[1..]
}
fn stacks(list: Vec<ItemStack>) -> String { join(list, ",", |s| format!("{}x{}", s.item.raw(), s.count)) }
fn number(value: f64) -> String { format!("{value:?}") }

fn recipe(r: &Recipe) -> String {
    format!("{} {} {} {} {}", r.id, r.result.item.raw(), r.result.count, r.station as u8,
        join(&r.ingredients, ";", |i| format!("{}x{}:{}", i.name, i.count, join(&i.options, ",", |o| o.raw().to_string()))))
}

fn main() {
    for d in DEFINITIONS.iter() {
        println!("block {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", d.kind as u16, d.name, camel(d.shape), d.is_solid, d.opacity, d.light[0], d.light[1], d.light[2],
            d.hardness.to_bits(), camel(d.tool), d.minimum_tier, d.kind.is_turf(), d.kind.usual_kind() as u16, d.kind.is_furniture(), d.is_breakable());
    }
    let items: Vec<Item> = (0..1600).filter_map(Item::from_raw).collect();
    for i in &items {
        let armor = i.armor().map_or("-".into(), |a| format!("{} {} {} {}", a.part as u8, a.tier, a.protection().to_bits(), a.durability()));
        let tool = i.tool().map_or("-".into(), |t| format!("{} {} {} {} {} {}", camel(t.kind), t.tier, t.is_weapon, t.durability(), t.speed().to_bits(), t.damage().to_bits()));
        println!("item {} {} {} {} {} {} {} {} {}", i.raw(), i.name(), i.largest_count(), number(i.food().unwrap_or(-1.0) as f64), i.effect().map_or(0, |e| e as u8), armor,
            i.pet_armor().unwrap_or(0), tool, farming::crop(Some(*i)).map_or(0, |k| k as u16));
    }
    for r in Recipe::all() { println!("recipe {}", recipe(r)); }
    for t in Trade::all() { println!("trade {} {} {}", t.id, t.job as u8, recipe(&t.recipe)); }
    for job in Job::ALL { for p in 0..6 { for day in 0..8 { println!("offers {} {p} {day} {}", *job as u8, join(Trade::offers(*job, p, day), ",", |t| t.id.to_string())); } } }
    for raw in 0..=u16::MAX {
        let b = Block(raw);
        if BlockKind::from_raw(raw & 0x3FF).is_none() { continue; }
        let boxes = join(b.boxes(), "/", |b| format!("{} {} {} {} {} {} {}", b.low[0], b.low[1], b.low[2], b.high[0], b.high[1], b.high[2], b.part as u8));
        let walls = join(b.walls(), "/", |b| format!("{} {} {} {} {} {}", b.low[0], b.low[1], b.low[2], b.high[0], b.high[1], b.high[2]));
        println!("shape {raw} {} {} {} {} {} {} {} {boxes} | {walls}", placement::is_correct(b), placement::support_direction(b).map_or(-1, |d| d as i32), number(b.top()),
            furniture::look(b), furniture::next(b).0, farming::burned(b).map_or(9999, |b| b.0), farming::is_growing(b));
    }
    let tools: Vec<Option<ToolInfo>> = std::iter::once(None).chain(items.iter().filter_map(|i| i.tool()).map(Some)).collect();
    for k in BlockKind::ALL { for (n, t) in tools.iter().enumerate() { for state in [0, 1, 2, 3, 9] {
        let r = join([0.0, 0.05, 0.3, 0.55, 0.65, 0.75, 0.8, 0.9, 0.99], ";", |r| stacks(mining::drops(Block::with(*k, state), t.as_ref(), r)));
        println!("drops {} {n} {state} {} {r}", *k as u16, mining::time(*k, t.as_ref()).map_or("-".into(), |t| t.to_bits().to_string()));
    } } }
    let raw = |i: Option<Item>| i.map_or(0, |i| i.raw());
    for k in AnimalKind::ALL {
        println!("animal {} {} {} {} {} {} {} {} {} {} {} {} {}", *k as u8, k.word(), number(k.health() as f64), number(k.strength() as f64), number(k.reach()), k.breed_count(), raw(k.food()),
            raw(k.breeding_food()), raw(k.gift_tool()), k.gift().map_or("-".into(), |g| format!("{} {}", g.0.raw(), number(g.1))), k.can_be_tame(),
            join(k.powers(), ",", |p| (p as u8).to_string()), join([0.1, 0.9], ";", |r| stacks(k.drops(r))));
    }
    for k in CreatureKind::ALL {
        println!("creature {} {} {} {} {}", *k as u8, number(k.strength() as f64), number(k.health() as f64), k.glimmer(), join([0.1, 0.45, 0.65, 0.9], ";", |r| stacks(k.drops(r))));
    }
    for b in Biome::ALL {
        println!("biome {} {} [{}] {} {:?}", *b as u8, b.name(), join(AnimalKind::residents(*b), ", ", |k| format!("\"{}\"", *k as u8)), AnimalKind::has_wolves(*b), AnimalKind::dragons(*b));
    }
    for p in WolfPower::ALL { println!("power {} {}|{}|{}|{}", *p as u8, p.name(), p.about(), p.breath_name(), p.breath_about()); }
    for c in WolfCharacter::ALL { println!("character {} {}|{}", *c as u8, c.name(), c.about()); }
    for seed in [1, 77, 4_000_000_000] { for state in 1..=5 { for n in 0..40 {
        println!("treasure {seed} {state} {n} {}", stacks(treasure::items(BlockPosition::new(n * 37 - 500, 20 + n, n * 91 - 900), state, seed)));
    } } }
    for seed in [1, 77, 4_000_000_000, 123456] { terrain(seed); }
}

fn terrain(seed: u32) {
    let g = TerrainGenerator::new(seed);
    let s = g.spawn_point();
    println!("spawn {seed} {} {} {}", s.x, s.y, s.z);
    println!("surface {seed} {}", fnv((-400..400).flat_map(|z| (-400..400).map(move |x| (x, z))).map(|(x, z)| { let q = g.surface(x * 7, z * 7); (q.height as u64) << 8 | q.biome as u64 })));
    if let Some(w) = g.nearest_well(0, 0) { println!("well {} {} {}", w.x, w.y, w.z); }
    let village = g.nearest_village(0, 0);
    if let Some(v) = &village {
        println!("village {} {} {} {} {} {}", v.center.x, v.center.y, v.center.z, v.biome as u8,
            join(&v.plots, " ", |p| format!("{}:{},{},{}", p.kind as u8, p.place.x, p.place.y, p.place.z)), join(v.residents(), " ", |r| format!("{}.{}.{}.{}", r.kind as u8, r.breed, r.x, r.z)));
    }
    println!("villages {}", join(g.villages_around(100, -300), " ", |p| format!("{},{}", p.x, p.z)));
    let mut places: Vec<ColumnPosition> = (-9..9).flat_map(|z| (-9..9).map(move |x| ColumnPosition::new(x, z))).collect();
    if let Some(v) = &village { for z in -1..=1 { for x in -1..=1 { places.push(ColumnPosition::new((v.center.x >> 5) + x, (v.center.z >> 5) + z)); } } }
    let reef = underglow::CENTER.x >> 5;
    for z in -13..13 { for x in -13i32..13 { if (x + z) % 2 == 0 { places.push(ColumnPosition::new(reef + x, z)); } } }
    for i in 0..60 { places.push(ColumnPosition::new(i * 41 - 1200, i * -29 + 900)); }
    let (next, results) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); places.len()]));
    std::thread::scope(|scope| for _ in 0..6 {
        scope.spawn(|| loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            let Some(p) = places.get(i) else { break };
            let c = g.make_column(*p);
            let hash = fnv((0..256).flat_map(|y| (0..1024).map(move |i| (y, i))).map(|(y, i)| c.get(i & 31, y, i >> 5).0 as u64));
            results.lock().unwrap()[i] = format!("column {seed} {} {} {hash} {}", p.x, p.z, c.surface_height(5, 9));
        });
    });
    for line in results.into_inner().unwrap() { println!("{line}"); }
    for (cx, cz) in [(0, 0), (3, -4), (reef, 0)] {
        let nine: Vec<Column> = (0..9).map(|i| g.make_column(ColumnPosition::new(cx + i % 3 - 1, cz + i / 3 - 1))).collect();
        let r = LitRegion::new(&std::array::from_fn(|i| &nine[i]));
        let hash = fnv((0..256).flat_map(|y| (0..1024).map(move |i| (y, i))).map(|(y, i)| {
            let (sky, c) = r.light(i & 31, y, i >> 5);
            sky as u64 | (c[0] as u64) << 8 | (c[1] as u64) << 16 | (c[2] as u64) << 24
        }));
        println!("light {seed} {cx} {cz} {} {hash}", r.height);
    }
}
