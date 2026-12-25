#![cfg_attr(windows, windows_subsystem = "windows")]

use glimmerdeep::{demo, game::Game, settings, window::{App, Work}};
use std::sync::mpsc::channel;
use winit::event_loop::EventLoop;

fn main() -> Result<(), String> {
    let test = demo::wanted();
    if let Some((name, folder)) = &test { demo::prepare(name, folder); } else if let Some(folder) = demo::value("--folder") { settings::set_folder(folder.into()); }
    if let Some((name, folder)) = test.clone().filter(|_| demo::has("--no-window")) {
        let (sender, receiver) = channel::<Work>();
        demo::start(name, folder, Box::new(move |work| { let _ = sender.send(work); }));
        return demo::run_without_window(Game::new(false), &receiver);
    }
    let event_loop = EventLoop::<Work>::with_user_event().build().map_err(|e| e.to_string())?;
    if let Some((name, folder)) = test {
        let proxy = event_loop.create_proxy();
        demo::start(name, folder, Box::new(move |work| { let _ = proxy.send_event(work); }));
    }
    App::new(Game::new(!demo::has("--quiet"))).run(event_loop)
}
