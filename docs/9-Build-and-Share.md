# 9. Build and share the game

This page is for the person who makes the game. You need Rust from <https://rustup.rs>. Use the commands in the project folder.

## Test on this computer

Start the game:

```bash
cargo run --release -p glimmerdeep
```

Run all tests:

```bash
cargo test --release --workspace
```

## Share with other computers

This command makes the signed app for macOS in `~/Downloads`. Apple checks the app, so other Macs open it without a warning. The zip file is for the other Macs:

```bash
./packaging/macos/build.sh --notarize
```

- The Mac must stay unlocked during the check, because the command reads the saved sign-in.
- Without `--notarize`, the command makes only the app for this Mac, without the check by Apple and without the zip file.

This command makes the files for Windows and Linux in `~/Downloads`. It needs Docker:

```bash
./packaging/build.sh
```

This command makes only the file for Windows:

```bash
./packaging/build.sh windows
```

This command runs all tests on Linux, and it also starts the game in a window there:

```bash
./packaging/build.sh tests
```

Make new files after each change, and copy them to all computers.

The files contain a page with the licenses of the libraries. After a change of `Cargo.lock`, make this page again:

```bash
python3 packaging/licenses.py
```

The script stops if a new library has an unknown license.

Loose Threads and Speeders have the same build scripts. Keep the three games equal.

## Listen to the sounds

This command writes all sounds to the folder `~/Downloads/Glimmerdeep-Sounds`:

```bash
cargo run --release -p glimmer-audio --example sounds -- ~/Downloads/Glimmerdeep-Sounds
```

## Self-tests

The app has self-tests that use a temporary folder. Each test writes a report and pictures.

| Arguments | Work |
|---|---|
| `--demo-look <folder>` | Makes pictures of all panels. Add `--size 900x560` for a different window size. |
| `--demo-tour <folder>` | Visits a village, a storm, and the Underglow, and flies on a dragon |
| `--demo-exit <folder>` | Ends the game with Command-Q in full screen on macOS (`--buttons` uses the green and the red button, `--exit-button` uses the button **Exit** of the first screen, `--old-way` ends the game immediately, for a comparison) |
| `--demo-speed <folder>` | Measures the time of each picture |
| `--demo-styles <folder>` | Selects each look of the world, measures the time of the change, and makes a picture of each look |
| `--demo-host <folder> --port <number>` | Opens a world, and waits for a guest |
| `--demo-join <folder> --port <number>` | Joins the world |

- `--no-window` runs a test without a window.
- `--mode survival` uses a survival world.
- `--graphics dx12` or `--graphics vulkan` selects the graphics system on Windows.
- `--remote-mouse` uses the mouse control and the drawing for Remote Desktop on a computer with a usual mouse.
- `--folder <folder>` starts the usual game with a different folder for the worlds.
