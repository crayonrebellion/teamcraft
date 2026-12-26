#!/bin/bash
# Starts the game in a real window, and closes the window. Then it starts the game again, and opens a world.
# A graphics device in software is slow, so the test does not wait until the world is complete.
# Usage: xvfb-run bash window-test.sh <program> <folder for the pictures>
program=$1 out=$2
export XDG_DATA_HOME=$(mktemp -d) XDG_CONFIG_HOME=$(mktemp -d)
# The window needs a window manager to close in the usual way.
openbox 2>/dev/null & manager=$!
trap 'kill $manager 2>/dev/null' EXIT
sleep 1
fail() { echo "FAILED: $1"; import -window root "$out/window-end.png"; kill $game 2>/dev/null; exit 1; }
runs() { kill -0 $game 2>/dev/null; }
# Starts the game, and waits for its window.
start() {
    "$program" --quiet "$@" 2> >(grep -v "ALSA lib\|XDG_RUNTIME_DIR" >&2) & game=$!
    for _ in $(seq 60); do
        sleep 0.5
        window=$(xdotool search --onlyvisible --name "Glimmerdeep" | tail -1)
        [[ -n "$window" ]] && return
    done
    fail "there is no window"
}
# Saves a picture when the window has more colors than an empty window.
picture() {
    for _ in $(seq "$2"); do
        runs || fail "the game stopped too soon"
        import -window "$window" "$out/window-$1.png"
        (( $(identify -format %k "$out/window-$1.png") > 500 )) && return
        sleep 1
    done
    fail "the game does not draw: $1"
}

start --folder "$(mktemp -d)"
picture menu 60
xdotool windowactivate "$window"; sleep 1
xdotool key alt+F4
for _ in $(seq 60); do sleep 0.5; runs || break; done
runs && fail "the game did not stop"
wait $game; code=$?
(( code == 0 )) || fail "the game stopped with the code $code"
echo "ok: the game showed the first screen and stopped"

start --demo-exit "$(mktemp -d)"
sleep 60
picture world 10
kill $game
cmp -s "$out/window-menu.png" "$out/window-world.png" && fail "the game did not open the world"
echo "ok: the game opened a world"
