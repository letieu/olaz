#!/usr/bin/env bash
# Rebuild olaz and install it into the existing macOS app bundle.
# Data/session in ~/Library/Application Support/olaz are untouched.
set -euo pipefail

cd "$(dirname "$0")/.."
export CMAKE_POLICY_VERSION_MINIMUM="${CMAKE_POLICY_VERSION_MINIMUM:-3.5}"

APP=""
for candidate in /Applications/Olaz.app "$HOME/Applications/Olaz.app"; do
    if [[ -d "$candidate" ]]; then
        APP="$candidate"
        break
    fi
done
if [[ -z "$APP" ]]; then
    echo "error: Olaz.app not found in /Applications or ~/Applications" >&2
    echo "create the bundle first (see README.md), then re-run this script" >&2
    exit 1
fi
BIN="$APP/Contents/MacOS/olaz"
[[ -x "$BIN" ]] || { echo "error: $BIN is missing or not executable" >&2; exit 1; }

# Quit the running instance gracefully; never swap a live binary.
if pgrep -x olaz >/dev/null; then
    echo "Quitting running Olaz..."
    osascript -e 'tell application "Olaz" to quit' >/dev/null 2>&1 || true
    for _ in $(seq 1 50); do
        pgrep -x olaz >/dev/null || break
        sleep 0.2
    done
    if pgrep -x olaz >/dev/null; then
        echo "error: Olaz is still running — quit it manually (Cmd+Q) and re-run" >&2
        exit 1
    fi
fi

echo "Building release binary..."
cargo build --release --locked --bin olaz

echo "Installing into $APP..."
cp target/release/olaz "$BIN"
codesign --force --deep --sign - "$APP"
codesign --verify --deep "$APP"

echo "Launching Olaz..."
open "$APP"
echo "Done — Olaz updated in place."
