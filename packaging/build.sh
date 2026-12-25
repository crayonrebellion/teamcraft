#!/bin/zsh
# Makes the programs for Windows and Linux in a container, and writes the zip files to ~/Downloads.
# With "linux" or "windows", it makes only that program. With "tests", it runs all the tests on Linux instead. The result is in the folder "packaging/out".
# Docker must run. The variable DOCKER_CONTEXT selects a different container system.
set -euo pipefail
cd "${0:A:h}/.."
version=$(awk -F'"' '/^version/ { print $2; exit }' Cargo.toml)
short=${version%.0}
make() { docker build -f packaging/Dockerfile --target "$1" --output "type=local,dest=packaging/out/$1" . }
if [[ "${1:-}" == "tests" ]]; then make tests; exit; fi
systems=("$@")
(( $# )) || systems=(linux windows)
for system in $systems; do
  make $system
  work=$(mktemp -d) folder="Glimmerdeep $short"
  mkdir "$work/$folder"
  if [[ $system == linux ]]; then cp packaging/out/linux/glimmerdeep src/app/assets/icon.png "$work/$folder/"; else cp packaging/out/windows/Glimmerdeep.exe "$work/$folder/"; fi
  cp packaging/$system/Read-Me.txt "$work/$folder/Read Me.txt"
  if [[ $system == linux ]]; then tar --no-xattrs --no-mac-metadata -C "$work" -czf ~/Downloads/Glimmerdeep-$short-Linux.tar.gz "$folder"; else ditto -c -k --keepParent "$work/$folder" ~/Downloads/Glimmerdeep-$short-Windows.zip; fi
done
ls -l ~/Downloads/Glimmerdeep-$short-*
