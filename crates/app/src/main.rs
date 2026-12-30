#![cfg_attr(windows, windows_subsystem = "windows")]

use teamcraft::{demo, game::Game, settings, update::Updates, window::{App, Work}};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use winit::event_loop::EventLoop;

fn main() {
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |facts| { write_problem(&format!("{facts}\n{}", std::backtrace::Backtrace::force_capture())); usual(facts); }));
    if let Err(problem) = start() {
        write_problem(&problem);
        eprintln!("{problem}");
        if demo::wanted().is_none() { show(&format!("{problem}\n\nInstall the newest driver for your graphics card, and then start the game again.")); }
        std::process::exit(1);
    }
}

/// Keeps the problems of the last bad run in a file, because a program with a window has no place for its messages.
fn write_problem(text: &str) {
    static IS_OPEN: AtomicBool = AtomicBool::new(false);
    let is_first = !IS_OPEN.swap(true, Ordering::Relaxed);
    let _ = std::fs::create_dir_all(settings::folder());
    let file = std::fs::OpenOptions::new().create(true).write(true).truncate(is_first).append(!is_first).open(settings::folder().join("last-problem.txt"));
    if let Ok(mut file) = file { let _ = writeln!(file, "Teamcraft {} on {}\n{text}\n", env!("CARGO_PKG_VERSION"), std::env::consts::OS); }
}

#[cfg(windows)]
fn show(text: &str) {
    #[link(name = "user32")]
    unsafe extern "system" { fn MessageBoxW(window: *const u8, text: *const u16, title: *const u16, kind: u32) -> i32; }
    let text = format!("The game cannot start.\n\n{text}");
    let wide = |text: &str| text.encode_utf16().chain([0]).collect::<Vec<u16>>();
    unsafe { MessageBoxW(std::ptr::null(), wide(&text).as_ptr(), wide("Teamcraft").as_ptr(), 0x10); }
}

#[cfg(target_os = "macos")]
fn show(text: &str) { teamcraft::mac::alert(text); }

// The terminal already shows the problem.
#[cfg(not(any(windows, target_os = "macos")))]
fn show(_: &str) {}

fn start() -> Result<(), String> {
    let test = demo::wanted();
    if let Some((name, folder)) = &test { demo::prepare(name, folder); } else if let Some(folder) = demo::value("--folder") { settings::set_folder(folder.into()); }
    if let Some((name, folder)) = test.clone().filter(|_| demo::has("--no-window")) {
        let (sender, receiver) = channel::<Work>();
        demo::start(name, folder, Box::new(move |work| { let _ = sender.send(work); }));
        return demo::run_without_window(Game::new(false), &receiver);
    }
    let mut builder = EventLoop::<Work>::with_user_event();
    #[cfg(windows)]
    winit::platform::windows::EventLoopBuilderExtWindows::with_msg_hook(&mut builder, teamcraft::pointer::watch);
    let event_loop = builder.build().map_err(|e| e.to_string())?;
    let mut game = Game::new(!demo::has("--quiet"));
    // A self-test does not look for a new version.
    if let Some((name, folder)) = test {
        let proxy = event_loop.create_proxy();
        demo::start(name, folder, Box::new(move |work| { let _ = proxy.send_event(work); }));
    } else { game.updates = Updates::start(settings::read(|s| s.skipped_version.clone())); }
    App::new(game).run(event_loop)
}
