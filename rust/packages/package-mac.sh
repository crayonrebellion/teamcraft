#!/bin/zsh
# Builds the app for macOS, signs it with the Developer ID certificate, and writes a zip file to ~/Downloads.
# With --notarize, Apple also checks the app. This needs the saved sign-in with the name "glimmerdeep".
set -euo pipefail
cd "${0:A:h}/.."
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
short=${version%.0}
cargo build --release -p glimmerdeep
work=$(mktemp -d) app="$work/Glimmerdeep $short.app" zip=~/Downloads/Glimmerdeep-$short-macOS.zip
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/icon.iconset"
cp target/release/glimmerdeep "$app/Contents/MacOS/Glimmerdeep"
for size in 16 32 128 256 512; do
  cp "../App/Assets.xcassets/AppIcon.appiconset/icon-$size@1.png" "$work/icon.iconset/icon_${size}x$size.png"
  cp "../App/Assets.xcassets/AppIcon.appiconset/icon-$size@2.png" "$work/icon.iconset/icon_${size}x$size@2x.png"
done
iconutil --convert icns "$work/icon.iconset" --output "$app/Contents/Resources/Glimmerdeep.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>Glimmerdeep</string>
  <key>CFBundleDisplayName</key><string>Glimmerdeep $short</string>
  <key>CFBundleIdentifier</key><string>family.glimmerdeep.game7</string>
  <key>CFBundleExecutable</key><string>Glimmerdeep</string>
  <key>CFBundleIconFile</key><string>Glimmerdeep</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.adventure-games</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSLocalNetworkUsageDescription</key><string>The game finds and joins the games of your family on your home network.</string>
  <key>NSBonjourServices</key><array><string>_glimmerdeep._tcp</string></array>
</dict></plist>
PLIST
identity=$(security find-identity -v -p codesigning | awk '/Developer ID Application/ { print $2; exit }')
[[ -n "$identity" ]] || { echo "This Mac has no Developer ID certificate."; exit 1; }
codesign --force --options runtime --timestamp --sign "$identity" "$app"
codesign --verify --strict --verbose=1 "$app"
ditto -c -k --keepParent "$app" "$zip"
if [[ "${1:-}" == "--notarize" ]]; then
  xcrun notarytool submit "$zip" --keychain-profile glimmerdeep --wait
  # The command stops here if Apple refused the app.
  xcrun stapler staple "$app"
  ditto -c -k --keepParent "$app" "$zip"
  spctl --assess --type execute --verbose "$app"
fi
echo "The app is in $zip"
