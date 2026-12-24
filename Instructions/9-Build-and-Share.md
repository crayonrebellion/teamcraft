# 9. Build and share the app

This page is for the person who makes the app. You need Xcode 27 and XcodeGen. Use the commands in the project folder.

## Test on this Mac

Build the app:

```bash
./scripts/build-app.sh
```

Open the app:

```bash
open build/Products/Release/Glimmerdeep.app
```

Run all tests:

```bash
./scripts/test.sh
```

## Share with other Macs

This command builds and signs the app, and writes `~/Downloads/Glimmerdeep.zip`:

```bash
./scripts/package-app.sh
```

This command also sends the app to Apple for a check. Other Macs then open the app without a warning:

```bash
./scripts/package-app.sh --notarize
```

- The Mac must stay unlocked during the check, because the command reads the saved sign-in.
- Make a new zip file after each change, and copy it to all Macs.

## Update generated files

Draw the app icon again:

```bash
./scripts/make-icon.sh
```

Write the recipe page again after a change of the recipes:

```bash
./scripts/make-recipes.sh
```
