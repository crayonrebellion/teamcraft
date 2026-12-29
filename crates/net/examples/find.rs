//! Shows the games of the family on this network for ten seconds. This helps when a computer does not find a game.
use std::time::Duration;

fn main() -> Result<(), String> {
    let finder = teamcraft_net::GameFinder::start().map_err(|e| e.to_string())?;
    for _ in 0..5 {
        std::thread::sleep(Duration::from_secs(2));
        println!("{:?}", finder.games());
    }
    Ok(())
}
