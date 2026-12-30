#!/bin/bash
# Makes one AppImage: a file that contains the game and starts on most Linux systems. The Dockerfile uses this script.
# The first part of the file is a small program that opens the second part, a compressed folder with the game.
# Usage: make-appimage.sh <program> <name of the game> <name of the program> <start part> <result>
set -euo pipefail
program=$1 name=$2 id=$3 start=$4 result=$5
work=$(mktemp -d)
folder="$work/game"
mkdir -p "$folder/usr/bin" "$folder/usr/share/icons/hicolor/256x256/apps" "$folder/usr/share/licenses/$id"
install -m 755 "$program" "$folder/usr/bin/$id"
cp licenses.html "$folder/usr/share/licenses/$id/"
cp window.png "$folder/$id.png"
cp window.png "$folder/usr/share/icons/hicolor/256x256/apps/$id.png"
ln -s "$id.png" "$folder/.DirIcon"
ln -s "usr/bin/$id" "$folder/AppRun"
cat > "$folder/$id.desktop" <<END
[Desktop Entry]
Type=Application
Name=$name
Exec=$id
Icon=$id
Categories=Game;
END
mksquashfs "$folder" "$work/files" -root-owned -noappend -quiet -no-progress -comp zstd -Xcompression-level 19
cat "$start" "$work/files" > "$result"
chmod 755 "$result"
rm -rf "$work"
