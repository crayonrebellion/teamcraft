#!/bin/zsh
# Builds the app for macOS, signs it with the Developer ID certificate, and writes it to the folder "dist" of this repository.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.
#
# The variable OUTPUT selects a different folder.
# With --notarize, Apple also checks the app, and the script writes a zip file for other Macs.
# With --test, the app has no certificate, and the zip file is only for tests. GitHub uses this when the secrets do not exist.
# The option --notarize needs the saved sign-in for notarytool with the name "glimmerdeep". All the games use it.
# On GitHub, the variables ASC_KEY_FILE, ASC_KEY_ID, and ASC_ISSUER_ID replace the saved sign-in.
set -euo pipefail
cd "${0:A:h}/../.."
source packaging/game.sh
# The oldest version of macOS that the game supports. The guide in the folder docs also contains it.
oldest=14.0
output=${${OUTPUT:-dist}:A}
[[ $# == 0 || "$*" == (--notarize|--test) ]] || { echo "usage: packaging/macos/build.sh [--notarize | --test]" >&2; exit 1; }
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
short=${version%.0}
mkdir -p "$output"
# The sign "-" makes a signature without a certificate. Apple silicon does not start an app without a signature.
identity=-
[[ "${1:-}" == --test ]] || identity=$(security find-identity -v -p codesigning | awk '/Developer ID Application/ { print $2; exit }')
[[ -n "$identity" ]] || { echo "This Mac has no Developer ID certificate." >&2; exit 1; }

timestamp=--timestamp; [[ $identity == - ]] && timestamp=--timestamp=none

target=aarch64-apple-darwin
MACOSX_DEPLOYMENT_TARGET=$oldest cargo build --locked --release -p $program --bin $program --target $target
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
app="$work/$name $short.app"
resources="$app/Contents/Resources" icons="$work/icon.iconset"
mkdir -p "$app/Contents/MacOS" "$resources" "$icons"
cp target/$target/release/$program "$app/Contents/MacOS/$name"
sed -e "s/\$(PRODUCT_NAME)/$name/; s/\$(EXECUTABLE_NAME)/$name/; s/\$(PRODUCT_BUNDLE_IDENTIFIER)/$id/" \
    -e "s/\$(MARKETING_VERSION)/$version/; s/\$(CURRENT_PROJECT_VERSION)/$version/; s/\$(MACOSX_DEPLOYMENT_TARGET)/$oldest/" \
    packaging/macos/Info.plist > "$app/Contents/Info.plist"
for size in 16 32 128 256 512; do
    sips -z $size $size crates/app/assets/icon.png --out "$icons/icon_${size}x$size.png" >/dev/null
    sips -z $((size * 2)) $((size * 2)) crates/app/assets/icon.png --out "$icons/icon_${size}x$size@2x.png" >/dev/null
done
iconutil --convert icns "$icons" --output "$resources/AppIcon.icns"
# The About window shows this file.
cp packaging/licenses.html "$resources/Credits.html"
codesign --force --options runtime $timestamp --sign "$identity" "$app"
codesign --verify --strict "$app"
packaging/macos/check-app.sh "$app"
if [[ "${1:-}" == --notarize ]]; then
    zip="$output/$file-$short-macOS.zip"
    ditto -c -k --keepParent "$app" "$work/app.zip"
    account=(--keychain-profile glimmerdeep)
    [[ -n "${ASC_KEY_FILE:-}" ]] && account=(--key "$ASC_KEY_FILE" --key-id "$ASC_KEY_ID" --issuer "$ASC_ISSUER_ID")
    xcrun notarytool submit "$work/app.zip" $account --wait
    # The command stops here if Apple refused the app.
    xcrun stapler staple "$app"
    spctl --assess --type execute --verbose "$app"
    ditto -c -k --keepParent "$app" "$zip"
    echo "The file for other Macs is $zip"
fi
if [[ "${1:-}" == --test ]]; then
    ditto -c -k --keepParent "$app" "$output/$file-$short-macOS-test.zip"
    echo "The file for tests is $output/$file-$short-macOS-test.zip"
fi
# A new folder replaces the old one, so a copy of the game that runs now is not damaged.
rm -rf "$output/$name $short.app"
ditto "$app" "$output/$name $short.app"
echo "The app is $output/$name $short.app"
