#!/bin/zsh
# Builds the app for macOS, signs it with the Developer ID certificate, and writes it to the folder "dist" of this repository.
#
# The variable OUTPUT selects a different folder.
# With --notarize, Apple also checks the app, and the script writes a disk image for other Macs.
# With --test, the app has no certificate, and the disk image is only for tests. GitHub uses this when the secrets do not exist.
# The option --notarize needs the saved sign-in for notarytool with the name "crayonrebellion".
# On GitHub, the variables ASC_KEY_FILE, ASC_KEY_ID, and ASC_ISSUER_ID replace the saved sign-in.
set -euo pipefail
cd "${0:A:h}/../.."
source packaging/game.sh
# The oldest version of macOS that the game supports. The guide in the folder docs also contains it.
oldest=14.0
output=${${OUTPUT:-dist}:A}
[[ $# == 0 || "$*" == (--notarize|--test) ]] || { echo "usage: packaging/macos/build.sh [--notarize | --test]" >&2; exit 1; }
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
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
app="$work/$name.app"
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
# Makes the disk image. The player opens it and drags the game to the folder Applications.
# Usage: make_image <path of the image>
make_image() {
    python3 -m venv "$work/tools"
    "$work/tools/bin/pip" install --quiet --disable-pip-version-check dmgbuild==2.0.0 ds_store==1.3.4 mac_alias==2.2.4
    rm -f "$1"
    "$work/tools/bin/dmgbuild" -s packaging/macos/dmg.py -D "app=$app" "$name" "$1" >/dev/null
    [[ $identity == - ]] || codesign $timestamp --sign "$identity" "$1"
}
if [[ "${1:-}" == --notarize ]]; then
    account=(--keychain-profile crayonrebellion)
    [[ -n "${ASC_KEY_FILE:-}" ]] && account=(--key "$ASC_KEY_FILE" --key-id "$ASC_KEY_ID" --issuer "$ASC_ISSUER_ID")
    # Apple checks the app first, so the app has its own ticket and also starts without internet.
    ditto -c -k --keepParent "$app" "$work/app.zip"
    xcrun notarytool submit "$work/app.zip" $account --wait
    # The command stops here if Apple refused the app.
    xcrun stapler staple "$app"
    spctl --assess --type execute --verbose "$app"
    image="$output/$file.dmg"
    make_image "$image"
    xcrun notarytool submit "$image" $account --wait
    xcrun stapler staple "$image"
    echo "The file for other Macs is $image"
fi
if [[ "${1:-}" == --test ]]; then
    make_image "$output/$file-test.dmg"
    echo "The file for tests is $output/$file-test.dmg"
fi
# A new folder replaces the old one, so a copy of the game that runs now is not damaged.
rm -rf "$output/$name.app"
ditto "$app" "$output/$name.app"
echo "The app is $output/$name.app"
