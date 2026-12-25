# Glimmerdeep

Glimmerdeep is an original block-building game for macOS. Players on the same local network dig, build, and explore together.

The name is a working title. The game has its own world, creatures, art, sounds, and rules.

## Play

1. Open the app and enter your name.
2. One player makes a world with **New World**. The option **Family can join** must be on.
3. The host presses Esc to see the family code.
4. The other players select the game in **Family games** and enter the code.

Select **Allow** when macOS asks for access to the local network. If the list does not show the game, select **Enter an Address**. The host sees the address after Esc.

The guide on the screen shows new players one goal at a time.

The folder [Instructions](Instructions/README.md) shows all options: controls, animals, villages, recipes, circuits, magic, and host options.

## Requirements

- A Mac with Apple silicon
- macOS 26 or newer
- Xcode 27 and XcodeGen, only to build the app

## Files

| Folder | Contents |
|---|---|
| `Packages/GameKit/Sources/GameCore` | Blocks, items, recipes, terrain, light, and rules |
| `Packages/GameKit/Sources/GameNet` | Messages, the host, the client, and Bonjour |
| `Packages/GameKit/Sources/GameRender` | Metal renderer, textures, and figures |
| `Packages/GameKit/Sources/GameAudio` | Sounds and music |
| `Packages/GameKit/Sources/GlimmerTool` | Test pictures and the app icon |
| `App` | Window, controls, and screens |
| `rust` | The present version in Rust for Windows, Linux, and macOS |
| `Instructions` | Instructions for players and for the person who makes the app |

The app keeps worlds in `~/Library/Application Support/Glimmerdeep/Worlds`. It keeps five backups of each world.

## Scripts

| Script | Result |
|---|---|
| `scripts/test.sh` | Runs all tests |
| `scripts/build-app.sh` | Makes `build/Products/Release/Glimmerdeep.app` for this Mac |
| `scripts/make-icon.sh` | Draws the app icon again in `App/Assets.xcassets` |
| `scripts/make-recipes.sh` | Writes the recipe page in `Instructions` again |
| `scripts/package-app.sh` | Signs the app and writes `~/Downloads/Glimmerdeep.zip` |
| `scripts/package-app.sh --notarize` | Also sends the app to Apple for the notarization check |
