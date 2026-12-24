#!/bin/zsh
# Writes the recipe page of the instructions from the recipe list of the game.
set -euo pipefail
cd "${0:A:h}/.."
swift run -c release --package-path Packages/GameKit GlimmerTool recipes --out "$PWD/Instructions/5-Recipes.md"
