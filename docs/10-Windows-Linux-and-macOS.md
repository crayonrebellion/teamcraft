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

| System | File | Steps |
| --- | --- | --- |
| macOS | `Teamcraft.dmg` | Open the file. Drag **Teamcraft** to the **Applications** folder. Then open the game from that folder. |
| Windows | `Teamcraft-Setup.exe` | Open the file, and click **Install**. The game is then in the Start menu. |
| Linux | `Teamcraft-Intel.AppImage` | Permit the file to run, and then open it. |

- **Windows** can show the message **Windows protected your PC**, because the installer has no signature. Click **More info**, and then click **Run anyway**. The installer does not need the password of an administrator. To remove the game, open **Settings**, **Apps**, **Installed apps**.
- **Linux:** to permit the file to run, open its properties and select **Executable as Program**. The command `chmod +x Teamcraft-Intel.AppImage` does the same. The Intel file is also for AMD processors, so it is correct for most computers. If the command `uname -m` shows `aarch64`, take the file with `ARM` in its name.
- **macOS** blocks the file with the name `Teamcraft-test.dmg`, because Apple did not check it. Try to open the app one time. Then open **System Settings**, **Privacy & Security**, and click **Open Anyway**.
- **The local network:** Windows can ask about the network when you open a world for your family. Permit private networks.

If a library is missing on Ubuntu or Debian, use this command. Ubuntu 24.04 and Debian 13 use the name `libasound2t64` in place of `libasound2`.

```bash
sudo apt install libasound2 libvulkan1 mesa-vulkan-drivers libxkbcommon-x11-0
```

## Updates

The game looks for a new version on GitHub when it starts. It sends no data about you. Without internet, the game starts as usual.

If there is a new version, the first screen shows a message with three buttons:

- **Update** downloads and installs the new version. The game then starts again. Your worlds and your settings stay.
- **Skip this version** hides the message until the next version comes out.
- **Later** hides the message until you start the game again.

The message can show **Open the Page** in place of **Update**. The game then cannot replace itself, for example because you started it from the disk image. Download the new version from the page.

All players in one game need the same version. If one player updates the game, the other players must update it too.

The versions 0.9.5 and earlier do not look for updates. Download the new version one time by hand.

## Worlds

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/Teamcraft/Worlds` |
| Windows | `%APPDATA%\Teamcraft\Worlds` |
| Linux | `~/.local/share/Teamcraft/Worlds` |

- Version 0.9.5 and older versions use a different folder, so they do not show the same worlds. See **Worlds from version 0.9.5 or older** below.
- On a Mac, all newer versions show the same worlds. Do not open one world in two versions at the same time, because the versions then write over each other.
- After you play a world in a new version, do not open it in an older version. The older version does not know the new blocks and animals.
- You can copy a world to a different computer. Quit the game first, and then copy the file with the ending `.teamcraft`. Older worlds have the ending `.glimmer`, and the game opens them too. On the different computer you are a new player in this world, so you do not have your items there.

### Worlds from version 0.9.5 or older

The older versions keep the worlds, the maps, and the settings in the folder `Glimmerdeep`. This folder is in the same place as the folder `Teamcraft`. Do these steps before you start the new version for the first time:

1. Quit the old game.
2. Copy the complete folder `Glimmerdeep`.
3. Change the name of the copy to `Teamcraft`.

Copy the complete folder, and not only the worlds. The file `settings.json` contains the ID of your player. Without this ID, the game sees you as a new player, and you do not have your items in the old worlds.

If you started the new version before, the folder `Teamcraft` exists already. Quit the game, and give this folder a different name. Then do the steps. The worlds in the renamed folder do not show in the game.

## Help

- **The list does not show the game:** select **Enter an Address**. The host sees the address after Esc.
- **The game is slow:** press Esc, select **Settings > Screen**, and make the view distance smaller.
- **The game is still slow:** press Esc, and read the small lines at the bottom of the panel. They show the time for the game, the time for the graphics card, and the time that the game waits for the screen. They also show the name of the graphics card.
- **The game is slow in Remote Desktop:** Remote Desktop shows a maximum of 30 pictures each second. A smaller size of the remote screen, such as 1920 x 1080, makes the pictures faster. For the best result, play at the computer itself.
- **The graphics system:** on Windows, start the game with `--graphics dx12` or `--graphics vulkan` to select DirectX 12 or Vulkan.
- **The game does not start, or it stops:** look at the file `last-problem.txt` in the folder that contains the folder `Worlds`.
- **The mouse does not turn the view:** click **Continue** in the pause panel.

The page [9. Build and share](9-Build-and-Share.md) shows how to build the game.
