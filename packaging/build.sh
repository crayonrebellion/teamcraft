#!/bin/zsh
# Makes the programs for Windows and Linux in a container, and writes the files to ~/Downloads.
# The variable OUTPUT selects a different folder.
# With "windows" or "linux", it makes only that program.
# With "tests", it runs all the tests on Linux instead. The results are in the folder "packaging/out/tests".
# Docker must run. The variable DOCKER_CONTEXT selects a different container system.
set -euo pipefail
cd "${0:A:h}/.."
output=${${OUTPUT:-$HOME/Downloads}:A}
mkdir -p "$output"
name="Glimmerdeep" file=Glimmerdeep program=glimmerdeep
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
short=${version%.0}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
make() {
    # Old results must not stay when a build fails.
    rm -rf packaging/out/$1
    docker build -f packaging/Dockerfile --target $1 --output type=local,dest=packaging/out/$1 .
}
if [[ "$*" == tests ]]; then
    make tests
    # The container keeps the results also when a test fails.
    code=$(<packaging/out/tests/exit-code.txt)
    (( code == 0 )) && echo "All tests passed." || echo "A test FAILED. Look at the files in packaging/out/tests." >&2
    exit $code
fi
systems=("$@"); (( $# )) || systems=(windows linux)
for system in $systems; do
    [[ $system == (windows|linux) ]] || { echo "usage: packaging/build.sh [windows] [linux] | tests" >&2; exit 1; }
done
for system in $systems; do
    make $system
    folder="$work/$system/$name $short"
    mkdir -p "$folder"
    cp packaging/$system/Read-Me.txt "$folder/Read Me.txt"
    cp packaging/licenses.html "$folder/Licenses.html"
    if [[ $system == windows ]]; then
        cp "packaging/out/windows/$name.exe" "$folder/"
        zip="$output/$file-$short-Windows.zip"
        rm -f "$zip"
        # The option -X keeps the hidden files of macOS out of the zip file.
        (cd "$work/windows" && zip -qrX "$zip" "$name $short")
    else
        cp packaging/out/linux/$program "$folder/"
        cp src/app/assets/icon.png "$folder/icon.png"
        tar --no-xattrs --no-mac-metadata -C "$work/linux" -czf "$output/$file-$short-Linux.tar.gz" "$name $short"
    fi
    ls -l "$output/$file-$short"-${(C)system}.*
done
