# 10. The version for Windows, Linux, and macOS

The versions from 0.7 are in the language Rust. Version 0.8 adds furniture, natural sounds, five areas, and seven dragons.

## Play together

- All players must have version 0.8. A player with an older version cannot join the game.
- All computers must be in the same home network.
- The controls are the same as on page [2. Controls](2-Controls.md). On Windows and Linux, the key **Alt** does the work of **Option**.

## Install

| System | File | Steps |
|---|---|---|
| macOS 13 or newer | `Glimmerdeep-0.8.1-macOS.zip` | Open the zip file. Then open **Glimmerdeep 0.8.1**. |
| Windows 10 or newer | `Glimmerdeep-0.8.1-Windows.zip` | Extract the files. Then open **Glimmerdeep.exe**. |
| Linux, 64-bit | `Glimmerdeep-0.8.1-Linux.tar.gz` | Extract the files. Then start **glimmerdeep**. |

- The macOS app is only for Macs with Apple silicon.
- Windows can show the message **Windows protected your PC**, because the program has no Windows certificate. Click **More info**, and then click **Run anyway**.
- Windows can ask about the network when you open a world for your family. Permit private networks.

## Worlds

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/Glimmerdeep/Worlds` |
| Windows | `%APPDATA%\Glimmerdeep\Worlds` |
| Linux | `~/.local/share/Glimmerdeep/Worlds` |

- On a Mac, all versions show the same worlds. Do not open one world in two versions at the same time, because the versions then write over each other.
- After you play a world in version 0.8, do not open it in an older version. The older version does not know the new blocks.
- You can copy a world to a different computer. Quit the game first, and then copy the file with the ending `.glimmer`.

## Help

- **The list does not show the game:** select **Enter an Address**. The host sees the address after Esc.
- **The game is slow:** press Esc, select **Settings**, and make the view distance smaller.
- **The game is still slow:** press Esc, and read the small lines at the bottom of the panel. They show the time for the game, the time for the graphics card, and the time that the game waits for the screen. They also show the name of the graphics card.
- **The game is slow in Remote Desktop:** Remote Desktop shows a maximum of 30 pictures each second. A smaller size of the remote screen, such as 1920 x 1080, makes the pictures faster. For the best result, play at the computer itself.
- **The graphics system:** on Windows, start the game with `--graphics dx12` or `--graphics vulkan` to select DirectX 12 or Vulkan.
- **The game does not start, or it stops:** look at the file `last-problem.txt` in the folder that contains the folder `Worlds`.
- **The mouse does not turn the view:** click **Continue** in the pause panel.

## Build

You need Rust from <https://rustup.rs>. Use these commands in the folder `rust`.

Start the game:

```bash
cargo run --release -p glimmerdeep
```

Run all tests:

```bash
cargo test --release --workspace
```

Make the signed app for macOS in `~/Downloads`:

```bash
./packages/package-mac.sh --notarize
```

Make the programs for Windows and Linux in `~/Downloads`. This command needs Docker:

```bash
./packages/build.sh
```
