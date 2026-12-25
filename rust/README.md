# Glimmerdeep in Rust

This folder contains the version of the game for Windows, Linux, and macOS.

| Folder | Contents |
|---|---|
| `crates/core` | Blocks, items, recipes, terrain, light, rules, and saved worlds |
| `crates/net` | Messages, the host, the client, and the search for games |
| `crates/render` | The renderer with `wgpu`, the textures, the icons, and the figures |
| `crates/audio` | Sounds and music |
| `app` | The window, the controls, the menus, and the panels |
| `packages` | Scripts that make the apps for each system |

Until version 0.7, the saved worlds and the network messages were the same as in the Swift version. Version 0.8 opens the older worlds, but the Swift version cannot open a world that version 0.8 changed. When you change the messages or the blocks, increase `VERSION` in `crates/net/src/messages.rs`.

The command `cargo run --release -p glimmer-audio --example sounds -- <folder>` writes all sounds to files, so you can listen to them.

The page [10. The version for Windows, Linux, and macOS](../Instructions/10-Windows-and-Linux.md) shows how to build and to share the game.

## Self-tests

The app has self-tests that use a temporary folder. Each test writes a report and pictures.

| Arguments | Work |
|---|---|
| `--demo-look <folder>` | Makes pictures of all panels |
| `--demo-tour <folder>` | Visits a village, a storm, and the Underglow, and flies on a dragon |
| `--demo-exit <folder>` | Ends the game with Command-Q in full screen on macOS (`--buttons` uses the green and the red button, `--old-way` ends the game immediately, for a comparison) |
| `--demo-speed <folder>` | Measures the time of each picture |
| `--demo-host <folder> --port <number>` | Opens a world, and waits for a guest |
| `--demo-join <folder> --port <number>` | Joins the world |

- `--no-window` runs a test without a window.
- `--mode survival` uses a survival world.
- `--graphics dx12` or `--graphics vulkan` selects the graphics system on Windows.
- `--remote-mouse` uses the mouse control and the drawing for Remote Desktop on a computer with a usual mouse.
- `--folder <folder>` starts the usual game with a different folder for the worlds.
