#!/bin/bash
# Runs the Windows programs of the tests with Wine. The Dockerfile in this folder uses this script.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders.
# Usage: run-tests.sh <folder with the programs>
work=$(mktemp -d)
# Starts one test program, and keeps its text and its exit code.
run() {
    local name=$(basename "$1" .exe)
    timeout 1800 wine "$1" > "$work/$name.txt" 2>&1
    echo $? > "$work/$name.code"
}
# The sounds need much time, but only few threads. So they run beside the other programs, which run one after the other.
for program in "$1"/audio-*.exe; do [[ -f "$program" ]] && run "$program" & done
for program in "$1"/*.exe; do [[ $(basename "$program") == audio-* ]] || run "$program"; done
wait
failed=0 passed=0
for file in "$work"/*.code; do
    name=$(basename "$file" .code) code=$(<"$file")
    echo "== $name"
    cat "$work/$name.txt"
    if (( code == 0 )); then passed=$((passed + 1)); else echo "FAILED: $name stopped with the code $code"; failed=$((failed + 1)); fi
done
echo "$passed programs passed, $failed programs failed"
# An empty folder must not count as a success.
(( failed == 0 && passed > 0 ))
