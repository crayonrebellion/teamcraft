# Changelog

This file lists the important changes to Teamcraft. The newest version is at the top.

## [Unreleased]

## [0.11.0] - 2026-12-30

### Added

- The Tide Warden guards a dragon egg for each player. Put the egg on the ground, and a baby dragon comes out after one day of the game.
- Eight new dragons come only from these eggs. Each player gets a different dragon with its own body and its own breath. With food, the dragon becomes 32 blocks long.
- A dragon from an egg needs food, and it tells you when it is hungry. Hit it with a stick to see its growth. It can also have babies.
- The Underglow has its own people, the Glimfolk. They have three villages with special homes, and they trade new items.
- The Underglow has three new animals: the fanhorn, the moonray, and the lamp snail. You can ride a fanhorn.
- The Underglow has shrines with treasure, pearl clams, geysers, and a new monster, the gulpjaw.
- New blocks: nacre, kelp weave, bubble glass, jelly lamps, and geysers.
- Each wooden fence has a gate. The pens of new villages use a gate and no door.
- Grain seeds breed all the animals of a farm.
- Right-click the ground with an egg to get a baby puddle hen.

### Changed

- The Tide Warden is much larger and much harder to beat. It has new attacks: a wave, a run, and a beam of light.
- The Tide Warden gives better rewards. A player who has a dragon from an egg gets a Tide Trident and food for the dragon.
- All players need the new version to play together.

### Fixed

- Planks look like long boards in the painted looks, for example in Watercolor. Before, they looked like bricks.
- The villagers of the surface do not appear in the Underglow.
- The game starts on Windows computers with an Intel or AMD processor. Version 0.10.0 stopped immediately on many of them.

## [0.10.0] - 2026-12-29

### Added

- The game looks for a new version when it starts. You can update it with one click, or skip the version.
- Windows has a normal installer. It puts the game in the Start menu, and it can also remove the game.

### Changed

- The Mac game comes in a disk image. Drag the game to the Applications folder.
- The Linux game is one AppImage file. You do not extract it.
- The game has the new name Teamcraft.
- The game keeps the worlds and the settings in the folder `Teamcraft`. It does not move them from the folder of an older version. New worlds have the ending `.teamcraft`, and the game still opens worlds with the ending `.glimmer`.
- To play your older worlds, quit the game. Then copy the complete folder `Glimmerdeep`, and give the copy the name `Teamcraft`. The guide has the exact steps.
- The Mac app has the new ID `us.vucetic.teamcraft`. macOS asks one time again for access to the local network.
- The game does not find the games of older versions in the local network. All players need the new version.
- Teamcraft is now open source with the MIT license.

### Fixed

- The music continues with a new song after a few seconds. Before, the game was silent for up to 70 seconds.

## [0.9.5] - 2026-12-28

### Added

- The player can select the color of furniture, and the furniture keeps its color in the item.
- Files for Windows and Linux on ARM processors.

### Changed

- The Mac app needs macOS 14 or later.
- The Mac app has a new ID. macOS asks one time again for access to the local network. The worlds stay in the same folder.
- The icon has small sizes for Windows, and no empty border on Windows and Linux.

### Fixed

- The game shows the reason on a Mac when it cannot start.
- The Mac app does not use private functions of macOS.
- The pillars of the arena are the same on Windows and on the other systems.

## [0.9.4] - 2026-12-26

- The settings stay at one size, and the first screen has an **Exit** button.

## [0.9.3] - 2026-12-25

- The settings and the other screens have more space.

## [0.9.2] - 2026-12-25

- The look "Color pencils" is new.

## [0.9.1] - 2026-12-25

- A setting changes the look of the world, and the ice is smooth.

## [0.9.0] - 2026-12-25

- All creatures have detailed skins, and each young animal is a new blend of its parents.
- Players can name, follow, and share waypoints.
- A new crafting panel shows the materials of each item.

## [0.8.1] - 2026-12-25

- The game draws faster through Remote Desktop, and the pause panel shows the times.

## [0.8.0] - 2026-12-25

- Furniture, natural sounds, five areas, and seven dragons are new.

## [0.7.2] - 2026-12-25

- The mouse also works in Remote Desktop.

## [0.7.1] - 2026-12-25

- The Mac app leaves full screen before the game ends.

Version 0.6 and older versions were in Swift. The tag `v0.6` contains the last Swift version.

[Unreleased]: https://github.com/crayonrebellion/teamcraft/compare/v0.11.0...main
[0.11.0]: https://github.com/crayonrebellion/teamcraft/compare/v0.10.0...v0.11.0
[0.10.0]: https://github.com/crayonrebellion/teamcraft/compare/v0.9.5...v0.10.0
[0.9.5]: https://github.com/crayonrebellion/teamcraft/releases/tag/v0.9.5
