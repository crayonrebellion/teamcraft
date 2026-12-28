#!/bin/zsh
# Runs all tests on this Mac for macOS, Linux, and Windows. Run it before each release.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.
#
# Usage: packaging/test.sh [macos] [linux] [windows]
#
#  * macOS: the tests run directly. The script also compares the page of licenses with the libraries.
#  * Linux: the tests run in a container. The game also starts in a real window there.
#  * Windows: the container makes Windows programs of the tests, and Wine runs them.
#    Wine needs an Intel processor. Colima makes a small second container system with the name "games" for it,
#    because Apple's translator Rosetta must be on. The script stops this system at the end.
#
# The results are in the folder "packaging/out/tests". Docker must run for Linux and Windows.
set -euo pipefail
cd "${0:A:h}/.."
systems=("$@"); (( $# )) || systems=(macos linux windows)
for system in $systems; do
    [[ $system == (macos|linux|windows) ]] || { echo "usage: packaging/test.sh [macos] [linux] [windows]" >&2; exit 1; }
done
results=${PWD}/packaging/out/tests
# Old results must not stay when a test fails.
rm -rf "$results"
mkdir -p "$results"/$^systems
stop_games=
trap '[[ -z "$stop_games" ]] || colima stop games >/dev/null 2>&1' EXIT

test_macos() {
    { cargo test --locked --workspace && python3 packaging/licenses.py --check } > "$results/macos/tests.txt" 2>&1
}
# Usage: make <target of the Dockerfile> <folder for the results> <file for the text>
make() { docker build -f packaging/Dockerfile --target $1 --output "type=local,dest=$2" . > "$3" 2>&1 }
test_linux() {
    make linux-tests "$results/linux" "$results/linux/build.txt" || return 1
    # The container keeps the results also when a test fails, so the exit code is in a file.
    [[ $(<"$results/linux/exit-code.txt") == 0 ]]
}
test_windows() {
    local programs="$results/windows/programs" wine
    make windows-test-programs "$programs" "$results/windows/build.txt" || return 1
    if (( $+commands[colima] )); then
        if ! colima status games >/dev/null 2>&1; then
            stop_games=1
            colima start games --cpu 4 --memory 4 --disk 20 --vm-type vz --vz-rosetta --mount none --activate=false >> "$results/windows/build.txt" 2>&1 || return 1
        fi
        local -x DOCKER_CONTEXT=colima-games
    fi
    docker build --tag games-wine packaging/windows >> "$results/windows/build.txt" 2>&1 || return 1
    wine=$(docker create games-wine 2>> "$results/windows/build.txt") || return 1
    local code=0
    docker cp --quiet "$programs" "$wine:/tests" && docker start --attach "$wine" > "$results/windows/tests.txt" 2>&1 || code=1
    docker rm --force "$wine" >/dev/null
    rm -rf "$programs"
    return $code
}
report() { [[ $2 == 0 ]] && echo "$1: all tests passed" || { echo "$1: FAILED. Look at the files in packaging/out/tests/$1." >&2; failed=1; } }

failed=0 macos=
echo "The tests run now. The first run takes much longer than the next runs."
# The Mac and one container work at the same time. Two containers need too much memory.
if (( $systems[(Ie)macos] )); then test_macos & macos=$!; fi
for system in linux windows; do
    (( $systems[(Ie)$system] )) || continue
    code=0; test_$system || code=$?
    report $system $code
done
if [[ -n "$macos" ]]; then code=0; wait $macos || code=$?; report macos $code; fi
exit $failed
