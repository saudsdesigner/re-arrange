#!/usr/bin/env bash
# Packs the program for Linux, twice: as a package that Ubuntu, Debian and Mint install, and
# as a plain folder for all others. Build it on an old system: it then runs on newer ones too.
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

deb="$work/deb"; home=$(tr -d '[:space:]' < update/home.txt)
install -Dm 755 target/release/re-arrange "$deb/usr/bin/re-arrange"
install -Dm 644 brand/icon-512.png "$deb/usr/share/icons/hicolor/512x512/apps/re-arrange.png"
install -Dm 644 site/licences.txt "$deb/usr/share/doc/re-arrange/copyright"
# Folders keep opening in the file manager, so the package does not offer itself for them.
mkdir -p "$deb/usr/share/applications" "$deb/DEBIAN"
sed '/^MimeType=/d' packaging/re-arrange.desktop > "$deb/usr/share/applications/re-arrange.desktop"
chmod 644 "$deb/usr/share/applications/re-arrange.desktop"
# The window libraries are looked up while it runs, so no tool can find them in the program.
cat > "$deb/DEBIAN/control" <<END
Package: re-arrange
Version: $(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
Architecture: amd64
Maintainer: RE Arrange <$home>
Homepage: $home
Section: utils
Priority: optional
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: libc6 (>= 2.35), libgcc-s1, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0
Recommends: curl | wget, libwayland-client0, xdg-desktop-portal, xdg-utils
Description: See what is inside a folder before you open it
 Shows how many files a folder holds, of which kinds, how big and how old they
 are. It only reads: it never changes, moves or deletes a file.
END
# xz, because older systems cannot open the newer way of packing.
dpkg-deb --root-owner-group -Zxz --build "$deb" "$out/RE-Arrange.deb"
