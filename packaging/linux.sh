#!/usr/bin/env bash
# Packs the program for Linux. Build it on an old system: it then runs on newer ones too.
# Usage: bash packaging/linux.sh <folder for the result>
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:?where to}; mkdir -p "$out"; out=$(cd "$out" && pwd)
cargo build --release -p re-arrange
work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
place="$work/RE Arrange"; mkdir -p "$place"
install -m 755 target/release/re-arrange "$place/re-arrange"
install -m 644 brand/icon-512.png "$place/re-arrange.png"
install -m 644 packaging/re-arrange.desktop "$place/re-arrange.desktop"
install -m 755 packaging/add-to-menu.sh "$place/add-to-menu.sh"
tar -C "$work" --owner=0 --group=0 -czf "$out/RE-Arrange-linux.tar.gz" "RE Arrange"
