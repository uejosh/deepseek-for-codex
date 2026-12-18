#!/usr/bin/env bash
set -euo pipefail
export CODEX_HOME="$(mktemp -d)"
export LIBGL_ALWAYS_SOFTWARE=1
export WINIT_X11_SCALE_FACTOR=1
unset DEEPSEEK_API_KEY
mkdir -p previews
launch() {
  target/debug/deepseek-for-codex &
  app=$!
  trap 'kill "$app" 2>/dev/null || true' EXIT
  win=$(timeout 30 xdotool search --sync --onlyvisible --name '^DeepSeek for Codex$' | head -1)
  xdotool windowfocus "$win"
  sleep 1
}
capture() {
  xdotool mousemove 0 0
  sleep 0.5
  if command -v magick >/dev/null; then
    magick import -window "$win" "previews/$1.png"
  else
    import -window "$win" "previews/$1.png"
  fi
}
click() {
  xdotool mousemove --window "$win" "$1" "$2"
  sleep 0.2
  xdotool click 1
  sleep 0.3
}
launch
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

# A modal's height varies with its text. Find the solid left edge of its
# primary button in a one-pixel column below the middle of the window.
accept_dialog() {
  local y
  local tool=convert
  if command -v magick >/dev/null; then tool=magick; fi
  y=$("$tool" "previews/$1.png" -crop 1x175+508+255 +repage -depth 8 gray:- | python3 -c '
import sys
pixels = sys.stdin.buffer.read()
rows = [i for i, p in enumerate(pixels) if p < 48]
assert len(rows) >= 24, "Missing confirmation button"
print(255 + rows[-1] - 14)
')
  click 508 "$y"
  sleep 0.5
}

click 110 83
click 670 478
capture install
accept_dialog install
capture success
grep -q 'deepseek-v4-pro' "$CODEX_HOME/config.toml"
test -e "$CODEX_HOME/models.json"
xdotool key Escape
sleep 0.4
capture configured
click 300 130
click 670 478
capture switch
accept_dialog switch
grep -q 'deepseek-flash' "$CODEX_HOME/config.toml"
xdotool key Escape
sleep 0.4
click 110 123
capture saved
old_config=$(mktemp)
cp "$CODEX_HOME/config.toml" "$old_config"
click 670 478
capture restore
accept_dialog restore
capture restored
check_openai() {
  grep -q 'model_provider = "openai"' "$CODEX_HOME/config.toml"
  if grep -Eq 'deepseek|model_catalog_json|forced_login_method|preferred_auth_method' "$CODEX_HOME/config.toml"; then
    exit 1
  fi
  test ! -e "$CODEX_HOME/models.json"
  test ! -e "$CODEX_HOME/backup-deepseek"
}
check_openai
xdotool key Escape
sleep 0.4
capture openai

# Simulate returning to the utility after v1.0.0 already removed the backup.
cp "$old_config" "$CODEX_HOME/config.toml"
click 739 25
click 670 478
capture repair
accept_dialog repair
check_openai
cmp "$old_config" "$CODEX_HOME"/before-openai-*/config.toml
rm "$old_config"

# Repeat the initial view at 200% scaling to catch high-DPI layout regressions.
kill "$app"
wait "$app" || true
export WINIT_X11_SCALE_FACTOR=2
launch
capture setup-2x
