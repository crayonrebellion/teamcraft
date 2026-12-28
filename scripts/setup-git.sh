#!/bin/zsh
# Makes git use the GitHub account vucetica in this repo only. Run it one time after a clone.
# This file is the same in Glimmerdeep, Loose Threads, and Speeders. Change it in all three games.
#
# The gh helper gives a token only for the active account, so this repo asks gh for the correct one.
# Git gets the token from gh each time. The config does not contain the token.
set -euo pipefail
cd "${0:A:h}/.."
gh auth token --user vucetica >/dev/null || { echo "Sign in first: gh auth login --hostname github.com --web" >&2; exit 1; }
git config --local user.name "Aleksandar Vucetic"
git config --local user.email "aleksandar@vucetic.us"
key=credential.https://github.com.helper
git config --local --unset-all $key || true
git config --local --add $key ""
git config --local --add $key '!f() { test "$1" = get || exit 0; echo username=vucetica; echo "password=$(gh auth token --user vucetica)"; }; f'
echo "This repo now uses the GitHub account vucetica."
