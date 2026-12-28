#!/bin/zsh
# Makes sure that the Mac app is complete. The script build.sh runs it.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.
#
# Usage: packaging/macos/check-app.sh <path of the app>
set -euo pipefail
app=${1:?usage: packaging/macos/check-app.sh <path of the app>}
app=${app:A}
cd "${0:A:h}/../.."
source packaging/game.sh
program_file="$app/Contents/MacOS/$name"
fail() { echo "FAILED: $1" >&2; exit 1; }
lipo "$program_file" -verify_arch arm64 || fail "the program does not support Apple silicon"
# A new version of macOS can remove private functions of the window server, so the program must not import them.
private=$(nm -arch arm64 -u "$program_file" | grep -E '_(CGS|SLS)[A-Z]' || true)
[[ -z "$private" ]] || fail "the program imports private functions: $private"
for resource in AppIcon.icns Credits.html; do
    [[ -f "$app/Contents/Resources/$resource" ]] || fail "$resource is not in the app"
done
app_version=$(plutil -extract CFBundleShortVersionString raw "$app/Contents/Info.plist")
[[ "$app_version" == "$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)" ]] || fail "the app has the version $app_version"
echo "ok: the app is complete, version $app_version, $(du -sh "$app" | cut -f1)"
