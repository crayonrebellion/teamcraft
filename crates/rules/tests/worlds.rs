use teamcraft_rules::*;
use std::collections::HashMap;

#[test]
fn column_is_the_same_after_compression() {
    let column = TerrainGenerator::new(7).make_column(ColumnPosition::new(3, -5));
    let bytes = column.encoded().unwrap();
    assert!(bytes.len() < 60_000, "{} bytes", bytes.len());
    assert_eq!(Column::decoded(column.position, &bytes).unwrap(), column);
}

#[test]
fn incorrect_column_data_gives_an_error() {
    let position = ColumnPosition::new(0, 0);
    let bytes = TerrainGenerator::new(7).make_column(position).encoded().unwrap();
    for wrong in [&[][..], &[255, 255, 255, 255, 1, 2], &bytes[..bytes.len() / 2]] { assert!(Column::decoded(position, wrong).is_err()); }
    for _ in 0..200 {
        let mut broken = bytes.clone();
        for _ in 0..8 {
            let place = chance::whole(0..=broken.len() as i64 - 1) as usize;
            broken[place] = chance::number() as u8;
        }
        // The result can be a column or an error, but the program must not stop.
        let _ = Column::decoded(position, &broken);
    }
}

#[test]
fn reader_checks_all_limits() {
    let mut writer = ByteWriter::new();
    writer.write_text("Lantern");
    writer.write(f64::NAN);
    let mut reader = ByteReader::new(&writer.bytes);
    assert_eq!(reader.read_text(20).unwrap(), "Lantern");
    assert!(reader.read::<f64>().is_err());
    assert_eq!(ByteReader::new(&writer.bytes).read_text(3), Err(DataError::TooLarge));
}

#[test]
fn world_is_the_same_after_a_save() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("world.teamcraft");
    let mut column = TerrainGenerator::new(1).make_column(ColumnPosition::new(-2, 6));
    column.set(4, 200, 9, Block::with(BlockKind::Lantern, 3));
    let mut settings = WorldSettings::new("Family", 1, Mode::Creative);
    settings.time_of_day = 0.7;
    settings.guarded_areas.push(BlockPosition::new(1, 2, 3));
    {
        let mut store = WorldStore::open(&path).unwrap();
        assert_eq!(store.settings().unwrap(), None);
        store.save_settings(&settings).unwrap();
        store.save_columns(&[&column], 0).unwrap();
        store.save_player("one", &[1, 2, 3]).unwrap();
        store.save_detail("a", Some(&[4])).unwrap();
        store.save_detail("a", None).unwrap();
    }
    let store = WorldStore::open(&path).unwrap();
    assert_eq!(store.settings().unwrap(), Some(settings));
    assert_eq!(store.column(column.position, 0).unwrap(), Some(column.clone()));
    assert_eq!(store.column(column.position, 1).unwrap(), None);
    assert_eq!((store.player("one").unwrap(), store.detail("a").unwrap()), (Some(vec![1, 2, 3]), None));
}

#[test]
fn settings_of_an_old_world_get_usual_values() {
    let old: WorldSettings = serde_json::from_str(r#"{"name":"Old","seed":5,"mode":"survival","weather":1}"#).unwrap();
    assert_eq!((old.terrain_version, old.keeps_items, old.time_of_day, old.weather), (1, true, 0.3, Weather::Rain));
}

#[test]
fn only_the_newest_backups_stay() {
    let folder = tempfile::tempdir().unwrap();
    let store = WorldStore::open(&folder.path().join("world.teamcraft")).unwrap();
    let backups = folder.path().join("backups");
    for _ in 0..8 {
        store.make_backup(&backups, 5).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(3));
    }
    assert_eq!(std::fs::read_dir(&backups).unwrap().count(), 5);
}

#[test]
fn terrain_is_repeatable_and_starts_are_dry() {
    let place = ColumnPosition::new(-4, 9);
    let first = TerrainGenerator::new(42).make_column(place);
    assert_eq!(first, TerrainGenerator::new(42).make_column(place));
    assert_ne!(first, TerrainGenerator::new(43).make_column(place));
    for seed in [1, 42, 2026, 99_999] {
        let generator = TerrainGenerator::new(seed);
        let spawn = generator.spawn_point();
        assert!(spawn.y > world_size::SEA_LEVEL);
        assert!(generator.make_column(spawn.column()).get(spawn.local_x(), spawn.y - 1, spawn.local_z()).definition().is_solid);
        let village = generator.nearest_village(spawn.x, spawn.z).unwrap();
        assert!((village.center.x - spawn.x).pow(2) + (village.center.z - spawn.z).pow(2) < 500 * 500);
        assert_eq!(generator.villages_around(spawn.x, spawn.z)[0], village.center);
    }
}

#[test]
fn world_has_all_biomes_land_and_water() {
    let generator = TerrainGenerator::new(42);
    let (mut counts, mut water, mut total) = (HashMap::new(), 0, 0);
    for z in (-4000..4000).step_by(40) { for x in (-4000..4000).step_by(40) {
        let ground = generator.surface(x, z);
        *counts.entry(ground.biome).or_insert(0) += 1;
        water += (ground.height < world_size::SEA_LEVEL) as i32;
        total += 1;
    } }
    for biome in Biome::ALL { assert!(counts[biome] * 100 > total, "{biome:?} is too rare"); }
    assert!(water * 100 > total * 8 && water * 100 < total * 55);
}

#[test]
fn reef_and_wells_are_in_the_world() {
    let generator = TerrainGenerator::new(42);
    let block = |p: BlockPosition| generator.make_column(p.column()).get(p.local_x(), p.y, p.local_z());
    assert_eq!((block(underglow::WELL).kind(), block(underglow::BELL).kind()), (BlockKind::GlowWell, BlockKind::TideBell));
    let feet = BlockPosition::at(underglow::ARRIVAL);
    assert!(block(feet).is_air() && block(feet - IVec3::Y).definition().is_solid);
    assert_eq!(block(generator.nearest_well(0, 0).unwrap()).kind(), BlockKind::DryWell);
}

#[test]
fn underglow_has_three_villages_of_its_own_people() {
    for seed in [1, 42, 7777, 4_000_000_000] {
        let generator = TerrainGenerator::new(seed);
        let mut columns: HashMap<ColumnPosition, Column> = HashMap::new();
        let mut block = |x: i32, y: i32, z: i32| {
            let p = BlockPosition::new(x, y, z);
            columns.entry(p.column()).or_insert_with(|| generator.make_column(p.column())).get(p.local_x(), y, p.local_z())
        };
        let mut jobs = std::collections::HashSet::new();
        for village in generator.reef_villages() {
            let (mut beds, mut chests, mut lamps) = (0, 0, 0);
            for z in -26..=26 { for x in -26..=26 { for y in -1..20 {
                let part = block(village.x + x, village.y + y, village.z + z);
                match part.kind() {
                    BlockKind::Bed => beds += 1,
                    BlockKind::JellyLamp => lamps += 1,
                    BlockKind::Chest => { assert!(treasure::is_new(part)); chests += 1; }
                    _ => {}
                }
            } } }
            // Four homes have a bed, and the workshop has a kiln.
            assert!(beds == 8 && chests == 5 && lamps >= 14, "seed {seed} at {village:?}: {beds} {chests} {lamps}");
            let center = village.column();
            let people: Vec<Resident> = (-2..=2).flat_map(|x| (-2..=2).map(move |z| (x, z))).flat_map(|(x, z)| generator.residents(ColumnPosition::new(center.x + x, center.z + z))).collect();
            assert_eq!(people.len(), 6, "seed {seed}");
            for person in people {
                let job = Job::from_raw(person.breed).unwrap();
                assert!(person.kind == AnimalKind::Villager && job.is_deep());
                jobs.insert(job as u8);
                assert!(block(person.x, village.y - 1, person.z).definition().is_solid && block(person.x, village.y, person.z).is_air() && block(person.x, village.y + 1, person.z).is_air(), "{job:?}");
            }
        }
        assert_eq!(jobs.len(), 4);
        for shrine in generator.reef_shrines() {
            assert_eq!(block(shrine.x, shrine.y, shrine.z).kind(), BlockKind::GloomNest);
            assert!(treasure::is_new(block(shrine.x, shrine.y, shrine.z + 3)));
        }
        // No person of the surface lives in the Underglow.
        let start = ColumnPosition::new(underglow::START >> 5, 0);
        for x in (0..64).step_by(1) { for z in -13..13 { assert!(generator.residents(ColumnPosition::new(start.x + x, z)).iter().all(|r| Job::from_raw(r.breed).unwrap().is_deep())); } }
    }
}

#[test]
fn a_geyser_throws_a_player_to_its_island() {
    let mut count = 0;
    for seed in [1, 42, 7777] {
        let generator = TerrainGenerator::new(seed);
        for x in ((underglow::CENTER.x - 256) >> 5)..((underglow::CENTER.x + 256) >> 5) { for z in -8..8 {
            let column = generator.make_column(ColumnPosition::new(x, z));
            for (i, y) in (0..1024).flat_map(|i| (54..110).map(move |y| (i, y))) {
                let block = column.get(i & 31, y, i >> 5);
                if block.kind() != BlockKind::Geyser { continue; }
                count += 1;
                let speed = (2.0 * 26.0 * underglow::GRAVITY * block.state() as f64 * 4.0).sqrt();
                assert!(block.state() >= 5 && speed < 46.0, "{}", block.state());
                assert!((0..12).all(|h| column.get(i & 31, y + 1 + h, i >> 5).is_air()));
            }
        } }
    }
    assert!(count >= 15, "{count} geysers");
}

/// Each building must be complete, also when it is in two or more columns.
#[test]
fn houses_have_a_door_a_full_chest_and_a_roof() {
    let generator = TerrainGenerator::new(42);
    let mut columns: HashMap<ColumnPosition, Column> = HashMap::new();
    let mut block = |x: i32, y: i32, z: i32| {
        let p = BlockPosition::new(x, y, z);
        columns.entry(p.column()).or_insert_with(|| generator.make_column(p.column())).get(p.local_x(), y, p.local_z())
    };
    for (x, z) in [(-900, -900), (0, 0), (900, 600)] {
        let village = generator.nearest_village(x, z).unwrap();
        for plot in village.plots.iter().filter(|p| !matches!(p.kind, PlotKind::Field | PlotKind::Pen)) {
            let (p, mut doors, mut chests, mut lanterns) = (plot.place, 0, 0, 0);
            for z in -4..=4 { for x in -4..=4 { for y in 0..8 {
                let block = block(p.x + x, p.y + y, p.z + z);
                doors += block.kind().is_door() as i32;
                lanterns += (block.kind() == BlockKind::Lantern) as i32;
                if block.kind() == BlockKind::Chest {
                    assert!(treasure::is_new(block));
                    assert!((6..=8).contains(&treasure::items(p, block.state(), 42).len()));
                    chests += 1;
                }
            } } }
            assert!(doors == 2 && chests >= 1 && lanterns >= 1, "{:?} at {p:?}: {doors} {chests} {lanterns}", plot.kind);
            assert!(!block(p.x, p.y + 6, p.z).is_air() && block(p.x, p.y, p.z).is_air() && block(p.x, p.y - 1, p.z).definition().is_solid);
        }
    }
}

/// Version 0.8 of the game printed these numbers. All computers must make the same worlds.
#[test]
fn worlds_are_the_same_on_all_computers() {
    let hash = |generator: &TerrainGenerator, x, z| {
        let column = generator.make_column(ColumnPosition::new(x, z));
        let mut h = 0xcbf29ce484222325u64;
        for y in 0..256 { for i in 0..1024 { h = (h ^ column.get(i & 31, y, i >> 5).0 as u64).wrapping_mul(0x100000001b3); } }
        format!("{h:x}")
    };
    for line in include_str!("columns.txt").lines() {
        let part: Vec<&str> = line.split(' ').collect();
        let generator = TerrainGenerator::new(part[1].parse().unwrap());
        assert_eq!(hash(&generator, part[2].parse().unwrap(), part[3].parse().unwrap()), part[4], "{line}");
    }
}
