#!/bin/zsh
# Makes the programs for Windows and Linux in a container, and writes the files to the folder "dist" of this repository.
# Each system gets two files: one for Intel and AMD processors, and one for ARM processors.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.
#
# The variable OUTPUT selects a different folder.
# With "windows" or "linux", it makes only that program.
# The script test.sh in this folder runs the tests.
# Docker must run. The variable DOCKER_CONTEXT selects a different container system.
set -euo pipefail
cd "${0:A:h}/.."
source packaging/game.sh
output=${${OUTPUT:-dist}:A}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
# Usage: make <target of the Dockerfile> <folder for the results>
make() { docker build -f packaging/Dockerfile --target $1 --build-arg "PROGRAM=$program" --build-arg "NAME=$name" --output "type=local,dest=$2" . }
systems=("$@"); (( $# )) || systems=(windows linux)
for system in $systems; do
    [[ $system == (windows|linux) ]] || { echo "usage: packaging/build.sh [windows] [linux]" >&2; exit 1; }
done
mkdir -p "$output"
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
short=${version%.0}
for system in $systems; do
    make $system "$work/programs/$system"
    for kind in Intel ARM; do
        parent="$work/$system/$kind"
        folder="$parent/$name $short"
        mkdir -p "$folder"
        cp packaging/$system/Read-Me.txt "$folder/Read Me.txt"
        cp packaging/licenses.html "$folder/Licenses.html"
        if [[ $system == windows ]]; then
            cp "$work/programs/windows/$kind/$name.exe" "$folder/"
            zip="$output/$file-$short-Windows-$kind.zip"
            rm -f "$zip"
            # The option -X keeps the hidden files of macOS out of the zip file.
            (cd "$parent" && zip -qrX "$zip" "$name $short")
        else
            cp "$work/programs/linux/$kind/$program" "$folder/"
            cp crates/app/assets/window.png "$folder/icon.png"
            # The tar program of macOS must not add its own data. The tar program of Linux does not know these options.
            flags=(); [[ $OSTYPE == darwin* ]] && flags=(--no-xattrs --no-mac-metadata)
            tar $flags -C "$parent" -czf "$output/$file-$short-Linux-$kind.tar.gz" "$name $short"
        fi
    done
    ls -l "$output/$file-$short"-${(C)system}-*
done
