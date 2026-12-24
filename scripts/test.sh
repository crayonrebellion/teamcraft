#!/bin/zsh
# Builds and runs all package tests. The script stops if the build fails, so it never runs old tests.
set -uo pipefail
cd "${0:A:h}/../Packages/GameKit"
log=$(mktemp)
trap 'rm -f "$log"' EXIT
if ! swift build -c release --build-tests > "$log" 2>&1; then
  grep -E "error" "$log" | sort -u | head -40
  echo "BUILD FAILED"
  exit 1
fi
grep -E "warning:" "$log" | sort -u | head -20
swift test -c release --skip-build > "$log" 2>&1
result=$?
grep -E "✘|Test run with|Fatal" "$log" | cut -c1-300 | head -40
exit $result
