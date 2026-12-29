//! Prints a place in each area, near the start of the world, and the share of each area.
//! Example: cargo run --release -p teamcraft-rules --example areas -- 42

use teamcraft_rules::*;
use std::collections::HashMap;

fn main() {
    let generator = TerrainGenerator::new(std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(42));
    let (mut counts, mut places): (HashMap<Biome, i32>, HashMap<Biome, (i32, i32)>) = Default::default();
    for z in (-4000..4000).step_by(40) { for x in (-4000..4000).step_by(40) {
        let ground = generator.surface(x, z);
        *counts.entry(ground.biome).or_default() += 1;
        // The place must be in the middle of its area.
        let is_inside = ground.height > world_size::SEA_LEVEL + 3 && [(-70, 0), (70, 0), (0, -70), (0, 70)].iter().all(|d| generator.surface(x + d.0, z + d.1).biome == ground.biome);
        let old = places.get(&ground.biome).map_or(i32::MAX, |p| p.0.abs().max(p.1.abs()));
        if is_inside && x.abs().max(z.abs()) < old { places.insert(ground.biome, (x, z)); }
    } }
    let total: i32 = counts.values().sum();
    for biome in Biome::ALL { println!("{}: {:.1} percent, {:?}", biome.name(), counts.get(biome).copied().unwrap_or(0) as f64 * 100.0 / total as f64, places.get(biome)); }
}
