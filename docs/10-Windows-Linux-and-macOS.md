# 10. Windows, Linux, and macOS

## What a computer needs

| System | Needs |
| --- | --- |
| macOS | Version 14 or later, Apple silicon |
| Windows | Version 10 or later, 64-bit Intel, AMD, or ARM processor, DirectX 12 or Vulkan |
| Linux | 64-bit Intel, AMD, or ARM processor, glibc 2.35 or later, X11 or Wayland, ALSA, Vulkan |

## Play together

- All players must have the same version of the game. A player with a different version usually cannot join.
- All computers must be in the same home network.
- The controls are the same as on page [2. Controls](2-Controls.md). On Windows and Linux, the key **Alt** does the work of **Option**.

## Install

The letters `X.Y` are the version of the game.

| System | File | Steps |
|---|---|---|
| macOS | `Teamcraft-X.Y-macOS.zip` | Open the zip file. Move **Teamcraft X.Y** to the Applications folder, and open it. |
| Windows | `Teamcraft-X.Y-Windows-Intel.zip` | Extract the files. Then open **Teamcraft.exe**. |
| Linux | `Teamcraft-X.Y-Linux-Intel.tar.gz` | Extract the files. Then start **teamcraft**. |

The Intel files are for Intel and AMD processors, so they are correct for most computers. For a computer with an ARM processor, take the file with `ARM` in place of `Intel` in its name. On Windows, open **Settings**, **System**, **About** to see the type of the processor. On Linux, the command `uname -m` shows `aarch64` for an ARM processor.

- **macOS** blocks the file with the name `Teamcraft-X.Y-macOS-test.zip`, because Apple did not check it. Try to open the app one time. Then open **System Settings**, **Privacy & Security**, and click **Open Anyway**.
- Windows can show the message **Windows protected your PC**, because the program has no Windows certificate. Click **More info**, and then click **Run anyway**.
- Windows can ask about the network when you open a world for your family. Permit private networks.

## Worlds

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/Teamcraft/Worlds` |
| Windows | `%APPDATA%\Teamcraft\Worlds` |
| Linux | `~/.local/share/Teamcraft/Worlds` |

- Version 0.9.5 and older versions use a different folder, so they do not show the same worlds.
- On a Mac, all newer versions show the same worlds. Do not open one world in two versions at the same time, because the versions then write over each other.
- After you play a world in a new version, do not open it in an older version. The older version does not know the new blocks and animals.
- You can copy a world to a different computer. Quit the game first, and then copy the file with the ending `.teamcraft`. Older worlds have the ending `.glimmer`, and the game opens them too.

## Help

- **The list does not show the game:** select **Enter an Address**. The host sees the address after Esc.
- **The game is slow:** press Esc, select **Settings > Screen**, and make the view distance smaller.
- **The game is still slow:** press Esc, and read the small lines at the bottom of the panel. They show the time for the game, the time for the graphics card, and the time that the game waits for the screen. They also show the name of the graphics card.
- **The game is slow in Remote Desktop:** Remote Desktop shows a maximum of 30 pictures each second. A smaller size of the remote screen, such as 1920 x 1080, makes the pictures faster. For the best result, play at the computer itself.
- **The graphics system:** on Windows, start the game with `--graphics dx12` or `--graphics vulkan` to select DirectX 12 or Vulkan.
- **The game does not start, or it stops:** look at the file `last-problem.txt` in the folder that contains the folder `Worlds`.
- **The mouse does not turn the view:** click **Continue** in the pause panel.

The page [9. Build and share](9-Build-and-Share.md) shows how to build the game.
