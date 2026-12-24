#!/bin/zsh
# Builds the app for this Mac. The result is build/Products/Release/Glimmerdeep.app.
set -euo pipefail
cd "${0:A:h}/.."
mkdir -p build
xcodegen generate --quiet
xcodebuild -project Glimmerdeep.xcodeproj -scheme Glimmerdeep -configuration Release \
  -destination 'platform=macOS,arch=arm64' -derivedDataPath build/DerivedData \
  SYMROOT="$PWD/build/Products" build -quiet
