#!/bin/zsh
# Makes the files for Windows and Linux in a container, and writes them to the folder "dist" of this repository.
# Windows gets one installer for all processors. Linux gets two files: one for Intel and AMD processors, and one for ARM processors.
# The names have no version, so the links to the newest release always stay the same.
#
# The variable OUTPUT selects a different folder.
# With "windows" or "linux", it makes only the files for that system.
# The script test.sh in this folder runs the tests.
# Docker must run. The variable DOCKER_CONTEXT selects a different container system.
set -euo pipefail
cd "${0:A:h}/.."
source packaging/game.sh
output=${${OUTPUT:-dist}:A}
systems=("$@"); (( $# )) || systems=(windows linux)
for system in $systems; do
    [[ $system == (windows|linux) ]] || { echo "usage: packaging/build.sh [windows] [linux]" >&2; exit 1; }
done
mkdir -p "$output"
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
for system in $systems; do
    docker build -f packaging/Dockerfile --target $system --build-arg "PROGRAM=$program" --build-arg "NAME=$name" \
        --build-arg "FILE=$file" --build-arg "VERSION=$version" --output "type=local,dest=$output" .
done
(( ! $systems[(Ie)windows] )) || ls -l "$output/$file-Setup.exe"
(( ! $systems[(Ie)linux] )) || ls -l "$output/$file"-{Intel,ARM}.AppImage
