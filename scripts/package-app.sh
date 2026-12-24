#!/bin/zsh
# Builds the app, signs it with the Developer ID certificate, and writes a zip file to ~/Downloads.
# With --notarize, Apple also checks the app. This needs the saved sign-in with the name "glimmerdeep".
set -euo pipefail
cd "${0:A:h}/.."
./scripts/build-app.sh
identity=$(security find-identity -v -p codesigning | awk '/Developer ID Application/ { print $2; exit }')
[[ -n "$identity" ]] || { echo "This Mac has no Developer ID certificate."; exit 1; }
app=build/Package/Glimmerdeep.app zip=~/Downloads/Glimmerdeep.zip
rm -rf build/Package
mkdir -p build/Package
ditto build/Products/Release/Glimmerdeep.app "$app"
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
