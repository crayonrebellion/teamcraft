//! Tests of the updates with a small web server on this computer.

use sha2::{Digest, Sha256};
use teamcraft::update::{Place, Release, Step, Updates, find, numbers};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::PathBuf;

fn sum(data: &[u8]) -> String {
    Sha256::digest(data).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn answer(tag: &str, address: &str, file: &[u8], digest: &str) -> String {
    let name = Place::file();
    format!(
        r#"{{"tag_name":"{tag}","assets":[{{"name":"other.txt","size":1,"digest":null,"browser_download_url":""}},
        {{"name":"{name}","size":{},"digest":"sha256:{digest}","browser_download_url":"{address}/file"}}]}}"#,
        file.len()
    )
}

/// Starts a server with the answer of GitHub and one file. Returns its address.
fn serve(tag: &'static str, file: Vec<u8>, digest: String) -> String {
    let server = TcpListener::bind("127.0.0.1:0").expect("The computer has a free port.");
    let address = format!("http://{}", server.local_addr().expect("The server has an address."));
    let own = address.clone();
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            let lines: Vec<String> = BufReader::new(&stream).lines().map_while(Result::ok).take_while(|line| !line.is_empty()).collect();
            let body = if lines[0].contains("/file") { file.clone() } else { answer(tag, &own, &file, &digest).into_bytes() };
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(&body);
        }
    });
    address
}

/// An empty folder for one test.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("game-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("The computer accepts files.");
    folder
}

#[test]
fn versions_have_an_order() {
    assert_eq!(numbers("v1.2.3"), Some([1, 2, 3]));
    assert_eq!(numbers("0.2"), Some([0, 2, 0]));
    assert!(numbers("0.10.0") > numbers("0.9.9"));
    for text in ["", "one", "1.2.3.4", "1.2-test"] {
        assert_eq!(numbers(text), None, "{text}");
    }
}

#[test]
fn only_a_newer_version_with_a_file_for_this_computer_counts() {
    let name = Place::file();
    let look = |tag: &str, skipped, file: &str| find(answer(tag, "", b"game", &sum(b"game")).as_bytes(), "0.2.0", skipped, file).map(|r| r.version);
    assert_eq!(look("v0.3.0", None, &name).as_deref(), Some("0.3.0"));
    assert_eq!(look("v0.2.0", None, &name), None);
    assert_eq!(look("v0.1.9", None, &name), None);
    assert_eq!(look("v0.3.0", Some("0.3.0"), &name), None);
    assert_eq!(look("v0.3.1", Some("0.3.0"), &name).as_deref(), Some("0.3.1"));
    assert_eq!(look("v0.3.0", None, "a different file"), None);
    assert_eq!(look("v0.3.0", None, "other.txt"), None, "The file has no number for the check.");
    assert_eq!(find(b"a page without data", "0.2.0", None, &name), None);
}

#[test]
fn an_update_replaces_the_file_of_the_game() {
    let folder = folder("replace");
    let game = folder.join("My game.AppImage");
    std::fs::write(&game, "old").expect("The folder accepts files.");
    let new: Vec<u8> = (0..300_000u32).map(|i| (i % 251) as u8).collect();
    let updates = Updates::new(&serve("v0.3.0", new.clone(), sum(&new)), Place::Image(game.clone()), folder.join("update"));
    updates.look("0.2.0", None);
    let Step::Ready(release) = updates.step() else { panic!("There is no new version: {:?}", updates.step()) };
    updates.run(&release);
    assert_eq!(updates.step(), Step::Installed);
    assert_eq!(std::fs::read(&game).ok(), Some(new));
    #[cfg(unix)]
    assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&game).expect("The game exists.").permissions()) & 0o777, 0o755);
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_damaged_file_does_not_replace_the_game() {
    let folder = folder("damaged");
    let game = folder.join("game.AppImage");
    std::fs::write(&game, "old").expect("The folder accepts files.");
    let updates = Updates::new(&serve("v0.3.0", b"changed".to_vec(), sum(b"correct")), Place::Image(game.clone()), folder.join("update"));
    updates.look("0.2.0", None);
    let Step::Ready(release) = updates.step() else { panic!("There is no new version.") };
    updates.run(&release);
    assert!(matches!(updates.step(), Step::Failed(_)));
    assert_eq!(std::fs::read(&game).ok().as_deref(), Some(&b"old"[..]));
    let _ = std::fs::remove_dir_all(folder);
}

#[test]
fn a_computer_without_internet_shows_no_message() {
    // Nobody answers at this address, because the server stops before the question.
    let address = TcpListener::bind("127.0.0.1:0").and_then(|server| server.local_addr()).expect("The computer has a free port.");
    let updates = Updates::new(&format!("http://{address}"), Place::Other, PathBuf::new());
    updates.look("0.2.0", None);
    assert_eq!(updates.step(), Step::None);
}

/// This test needs the internet, so the usual tests do not run it. Start it with "--ignored".
#[test]
#[ignore = "It needs the internet."]
fn the_encrypted_connection_to_github_works() {
    let folder = folder("internet");
    let feed = concat!("https://api.github.com/repos/crayonrebellion/", env!("CARGO_PKG_NAME"), "/releases/latest");
    let updates = Updates::new(feed, Place::Other, folder.clone());
    // The answer comes, but it is not the file that we expect.
    updates.run(&Release { url: feed.into(), size: 1, ..Default::default() });
    let Step::Failed(problem) = updates.step() else { panic!("The game accepted a wrong file.") };
    assert!(problem.contains("damaged"), "{problem}");
    let _ = std::fs::remove_dir_all(folder);
}
