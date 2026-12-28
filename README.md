# Glimmerdeep

Glimmerdeep is an original block-building game for Windows, macOS, and Linux. Players on the same local network dig, build, and explore together.

The name is a working title. The game has its own world, creatures, art, sounds, and rules.

## Play

1. Open the app and enter your name.
2. One player makes a world with **New World**. The option **Family can join** must be on.
3. The host presses Esc to see the family code.
4. The other players select the game in **Family games** and enter the code.

Select **Allow** when macOS asks for access to the local network. If the list does not show the game, select **Enter an Address**. The host sees the address after Esc.

The guide on the screen shows new players one goal at a time.

The folder [docs](docs/README.md) shows all options: controls, animals, villages, recipes, circuits, magic, and host options.

## Requirements

- macOS 14 or later on a Mac with Apple silicon, Windows 10 or later, or 64-bit Linux. Windows and Linux can have an Intel, AMD, or ARM processor.
- Rust from <https://rustup.rs>, only to build the game
- Docker, only to make the files for Windows and Linux on a Mac, and to run all tests

## Build

| Command | Result |
| --- | --- |
| `cargo run --release` | Starts the game |
| `cargo test --workspace` | Runs the tests on this computer |
| `./packaging/test.sh` | Runs all tests for macOS, Linux, and Windows on a Mac |
| `./packaging/macos/build.sh` | Makes the signed app for this Mac in the folder `dist` |
| `./packaging/macos/build.sh --notarize` | Apple also checks the app. It also makes a zip file for other Macs. |
| `./packaging/build.sh` | Makes the files for Windows and Linux in the folder `dist` |
| `python3 packaging/licenses.py` | Makes the page with the licenses again after a change of the libraries |

The page [9. Build and share the game](docs/9-Build-and-Share.md) shows all the details.

## Files

| Folder | Contents |
| --- | --- |
| `crates/app` | The game: the window, the controls, the menus, and the panels |
| `crates/rules` | The rules of the game: blocks, items, recipes, terrain, light, and saved worlds |
| `crates/net` | Messages, the host, the client, and the search for games |
| `crates/render` | The renderer with `wgpu`, the textures, the icons, and the figures |
| `crates/audio` | Sounds and music |
| `docs` | Instructions for players and for the person who makes the game |
| `packaging` | Scripts and files for each system: `macos`, `windows`, and `linux`. The file `game.sh` has the name of the game. |
| `scripts` | The scripts for the Git account and for the secrets of a release on GitHub |
| `dist` | The files for the players, after a build. Git ignores this folder. |

[CHANGELOG.md](CHANGELOG.md) lists the changes of each version.

These parts can come later. Each part has its place:

| Part | Place | Notes |
| --- | --- | --- |
| Server | `crates/server` | `Cargo.toml` finds it automatically. It can use `rules` and `net`, because they do not need a window, graphics, or sound. |
| Website | `website` | It is not a part of the Rust workspace. |
| Installer for Windows | `packaging/windows` | It installs the program from `packaging/build.sh`. |

The game keeps five backups of each world.

When you change the messages or the blocks, increase `VERSION` in `crates/net/src/messages.rs`. All players in one game must have the same number.

Version 0.6 and older versions were in Swift. The tag `v0.6` contains the last Swift version.

## License

Glimmerdeep has the [MIT license](LICENSE). The file `packaging/licenses.html` has the licenses of the libraries.
