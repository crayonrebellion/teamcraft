//! The app of Teamcraft: the window, the menus, and the controls.

pub mod demo;
pub mod game;
pub mod guide;
#[cfg(target_os = "macos")]
pub mod mac;
pub mod map;
pub mod model;
pub mod pad;
pub mod pointer;
pub mod screen;
pub mod session;
pub mod settings;
pub mod timer;
pub mod ui;
pub mod update;
pub mod window;

/// The name of the game. The updates use it to find the files of a release.
pub const NAME: &str = "Teamcraft";
