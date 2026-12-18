#!/usr/bin/env bash
set -euo pipefail
export CODEX_HOME="$(mktemp -d)"
export LIBGL_ALWAYS_SOFTWARE=1
unset DEEPSEEK_API_KEY
mkdir -p previews
target/debug/deepseek-for-codex &
app=$!
trap 'kill "$app" 2>/dev/null || true' EXIT
win=$(timeout 30 xdotool search --sync --onlyvisible --all --pid "$app" --name 'DeepSeek for Codex' | head -1)
xdotool windowfocus "$win"
capture() {
  xdotool mousemove 0 0
  sleep 0.5
  import -window "$win" "previews/$1.png"
}
click() {
  xdotool mousemove --window "$win" "$1" "$2"
  sleep 0.2
  xdotool click 1
  sleep 0.3
}
sleep 1
capture setup
click 673 477
capture invalid-key
click 320 289
xdotool type --delay 35 sk-test-placeholder
click 300 186
click 670 478
capture confirm
xdotool key Escape
sleep 0.3
click 110 123
capture backup
test ! -e "$CODEX_HOME/config.toml"
test ! -e "$CODEX_HOME/models.json"
