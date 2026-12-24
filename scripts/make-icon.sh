#!/bin/zsh
# Draws the app icon, and writes it to App/Assets.xcassets.
set -euo pipefail
cd "${0:A:h}/.."
work=$(mktemp -d) set=App/Assets.xcassets/AppIcon.appiconset
trap 'rm -rf "$work"' EXIT
swift run -c release --package-path Packages/GameKit GlimmerTool icon --out "$work/icon.png"
mkdir -p "$set"
print '{ "info" : { "author" : "xcode", "version" : 1 } }' > App/Assets.xcassets/Contents.json
images=()
for size in 16 32 128 256 512; do
  for scale in 1 2; do
    pixels=$((size * scale)) file="icon-$size@$scale.png"
    sips -z $pixels $pixels "$work/icon.png" --out "$set/$file" > /dev/null
    images+="    { \"filename\" : \"$file\", \"idiom\" : \"mac\", \"scale\" : \"${scale}x\", \"size\" : \"${size}x${size}\" }"
  done
done
print -l '{' '  "images" : [' "${(pj:,\n:)images}" '  ],' '  "info" : { "author" : "xcode", "version" : 1 }' '}' > "$set/Contents.json"
