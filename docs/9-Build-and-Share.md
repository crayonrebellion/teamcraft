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

This command makes the signed app for macOS in the folder `dist`. Apple checks the app, so other Macs open it without a warning. The zip file is for the other Macs:

```bash
./packaging/macos/build.sh --notarize
```

- The Mac must stay unlocked during the check, because the command reads the saved sign-in.
- Without `--notarize`, the command makes only the app for this Mac, without the check by Apple and without the zip file.

This command makes the files for Windows and Linux in the folder `dist`. It needs Docker:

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

## Release on GitHub

The workflow `release.yml` makes the files for the three systems with the same scripts. It puts them in a GitHub release:

- `Glimmerdeep-0.9.5-macOS.zip`, which Apple checked
- `Glimmerdeep-0.9.5-Windows.zip`
- `Glimmerdeep-0.9.5-Linux.tar.gz`

GitHub needs your certificate and your key from Apple to sign the Mac app. Do these steps one time:

1. Open Keychain Access, and select **login**, and then **My Certificates**.
2. Export the certificate `Developer ID Application` as a `.p12` file with a password.
3. Find the `AuthKey_XXXX.p8` file of your App Store Connect API key. The issuer ID is on the page [App Store Connect API](https://appstoreconnect.apple.com/access/integrations/api).
4. Run this command, and answer the questions:

   ```bash
   ./scripts/set-secrets.sh
   ```

5. Delete the `.p12` file.

Do these steps for each release:

1. Change `version` in `Cargo.toml`, and run `cargo check` to update `Cargo.lock`.
2. Put the change on `main`.
3. Push a tag with the same version:

   ```bash
   git tag -a v0.9.5 -m "v0.9.5" && git push origin v0.9.5
   ```

The workflow stops a release if the tag and the version in `Cargo.toml` are different, or if a secret is missing.

## Builds without a release

The workflow also makes the files for the three systems after each change of the game on `main`, and after a manual start. It does not make a release then. The files stay on the page of the run for 30 days.

If the secrets of Apple do not exist, the file for macOS has the name `Glimmerdeep-0.9.5-macOS-test.zip`. macOS blocks this app at the first start. To open it, click **Open Anyway** in **System Settings**, **Privacy & Security**.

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
