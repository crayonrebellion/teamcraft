# Glimmerdeep

A block-building game for up to 8 players on the same local network. It is a desktop app in Rust with wgpu, winit, egui, and cpal. All pictures, figures, sounds, and songs come from code. The only picture files are the icons and the small examples of the looks in the settings.

The name, the world, the creatures, and the art are original. Do not copy names, art, or sounds from a different game.

## Parts

- `crates/rules`: the rules without pictures, sound, or network.
  - `block.rs`, `item.rs`, and `recipe.rs` have the lists of all blocks, items, and recipes.
  - `terrain.rs`, `village.rs`, `structures.rs`, and `underglow.rs` make the world from a seed.
  - `store.rs` reads and writes the saved worlds. They are SQLite files.
- `crates/net`: the messages, the host, the client, and the search for games.
  - `host` controls the world: circuits, animals, monsters, trades, and magic. All players use a link to the host, also the player on the same computer.
  - `messages.rs` has all messages and their version.
- `crates/render`: the 3D pictures. `paint` makes the pictures of the blocks, `figures` makes the players and the animals, and `mesher.rs` makes the shapes of the world.
- `crates/audio`: the sounds and the music.
- `crates/app`: the window, the menus, and the controls.
  - `session` is one game that a player sees and controls. It has no code for a window or for the graphics device.
  - `ui` draws the menus and the panels. `demo.rs` has the self-tests.
- `docs`: the guide for the players. Page 9 explains the build and the release.
- `packaging`: the files for the players. `macos/build.sh` makes the Mac app. `build.sh` makes the programs for Windows and Linux in a container.

`app` uses all other parts. `net`, `render`, and `audio` use only `rules`. `rules` uses no other part. Keep these directions.

## Commands

```bash
cargo run --release -p glimmerdeep
cargo test --workspace
cargo clippy --workspace --all-targets
cargo run --release -p glimmerdeep -- --demo-look <folder> --no-window
cargo run -p glimmer-render --example snapshot -- --seed 42 --out <file.png>
cargo run --release -p glimmer-rules --example areas -- 42
cargo run --release -p glimmer-audio --example sounds -- <folder>
python3 packaging/licenses.py
packaging/macos/build.sh [--notarize | --test]
packaging/build.sh [windows] [linux]
packaging/build.sh tests
```

- `--demo-look` makes a picture of each panel. Look at the pictures after each change of the menus. Page 9 of the guide lists the other self-tests.
- `snapshot` draws one picture of the world. Look at it after each change of the blocks or the figures.
- `areas` prints a place in each area of a world.
- `clippy` reports errors about numbers that are near pi. They are old. Do not add new errors.
- `licenses.py` writes the licenses page again. Run it after each change of `Cargo.lock`.
- The two `build.sh` scripts write to `dist/`, and git ignores this folder. With `tests`, the second script runs the tests and the game on Linux, and writes the results to `packaging/out/tests`.
- `.github/workflows/release.yml` makes the same files on GitHub. It starts after each change of the game on `main`. A manual start with **Make a release** or a tag such as `v0.9.5` puts them in a GitHub release. The user runs `scripts/set-secrets.sh` to store the secrets.
- `.github/workflows/tests.yml` runs all tests on the three systems.
- Loose Threads and Speeders have the same build scripts and the same workflows. Keep the three games equal.

## Saved worlds and versions

- The worlds of the players must stay readable. Give each new field in a saved world a default value.
- Saved worlds contain the numbers of blocks, items, animals, and jobs. Add new cases only at the end of a list, and do not change the order.
- When you change the messages or the blocks, increase `VERSION` in `crates/net/src/messages.rs`. Players with different numbers cannot play together.
- The same seed must make the same world on all computers. `crates/rules/tests/columns.txt` has the expected terrain of some places. When a change gives different terrain, increase `VERSION` in `terrain.rs`.
- `version` in `Cargo.toml` is the version that players see.
- Use a copy of a world for each test. The self-tests use a temporary folder.

## GitHub

- The repository belongs to the GitHub account `vucetica`. The active `gh` account can be a different one, so put the token before each command: `GH_TOKEN=$(gh auth token --user vucetica) gh pr list`.
- All changes go to `main` through a pull request.
- Push a tag or make a release only when the user asks for it.
- Do not write a secret, a `.p8` file, or a `.p12` file to the repository.

## Conventions

- Do not run `cargo fmt`. The code has long lines and short functions on one line, and the command changes almost all files.
- `README.md` is short. Put the details in `docs`, and change the guide together with the game.
- Write all texts and comments in short, simple sentences.
