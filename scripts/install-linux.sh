#!/usr/bin/env bash
# Builds CPS Tester and installs it for the current user: binary in ~/.local/bin, icon and
# app menu entry in ~/.local/share. Needs Rust.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo build --release
install -Dm755 target/release/cps-tester "$HOME/.local/bin/cps-tester"
install -Dm644 assets/icon-256.png "$HOME/.local/share/icons/hicolor/256x256/apps/cps-tester.png"
install -Dm644 /dev/stdin "$HOME/.local/share/applications/cps-tester.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=CPS Tester
Comment=Tiny CPS test and drag click counter
Exec=$HOME/.local/bin/cps-tester
Icon=cps-tester
Terminal=false
Categories=Utility;
StartupWMClass=cps-tester
DESKTOP
echo "Installed: $HOME/.local/bin/cps-tester (CPS Tester is in the app menu)"
