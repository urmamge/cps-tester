#!/usr/bin/env bash
# Installs Click Speed Test for the current user: the app in ~/.local/bin, icon and app menu entry in
# ~/.local/share. In the release download it installs the app next to it, in a clone of the repo
# it builds it first (needs Rust).
set -euo pipefail
cd "$(dirname "$0")"

if [ -f ../Cargo.toml ]; then
    cd ..
    cargo build --release
    bin=target/release/cps-tester
    icon=assets/icon-256.png
else
    bin=cps-tester
    icon=cps-tester.png
fi

install -Dm755 "$bin" "$HOME/.local/bin/cps-tester"
install -Dm644 "$icon" "$HOME/.local/share/icons/hicolor/256x256/apps/cps-tester.png"
install -Dm644 /dev/stdin "$HOME/.local/share/applications/cps-tester.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=Click Speed Test
Comment=Tiny CPS test and drag click counter
Exec="$HOME/.local/bin/cps-tester"
Icon=cps-tester
Terminal=false
Categories=Utility;
StartupWMClass=cps-tester
DESKTOP
echo "Installed, Click Speed Test is in the app menu"
