//! Reads each value of a saved world. Use a copy of the world: `cargo run --example checkworld copy.teamcraft`
use teamcraft_rules::*;
use rusqlite::Connection;

fn main() {
    for path in std::env::args().skip(1) {
        let store = WorldStore::open(path.as_ref()).expect("open");
        println!("{:?}", store.settings().expect("settings"));
        let database = Connection::open(&path).unwrap();
        let mut query = database.prepare("SELECT dimension, x, z FROM columns").unwrap();
        let places: Vec<(i32, i32, i32)> = query.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap().map(|r| r.unwrap()).collect();
        let mut unknown = 0;
        for (dimension, x, z) in &places {
            let column = store.column(ColumnPosition::new(*x, *z), *dimension).expect("column").unwrap();
            assert_eq!(Column::decoded(column.position, &column.encoded().unwrap()).unwrap(), column);
            for y in 0..256 { for i in 0..1024 { if BlockKind::from_raw(column.get(i & 31, y, i >> 5).0 & 0x3FF).is_none() { unknown += 1; } } }
        }
        println!("{} columns are correct, {unknown} unknown blocks", places.len());
        for table in ["details", "players"] {
            let keys: Vec<String> = database.prepare(&format!("SELECT * FROM {table}")).unwrap()
                .query_map([], |r| Ok(format!("{} ({} bytes)", r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?.len()))).unwrap().map(|r| r.unwrap()).collect();
            println!("{table}: {}", keys.join(", "));
        }
    }
}
