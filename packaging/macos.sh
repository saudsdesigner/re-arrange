#!/usr/bin/env bash
# Makes "RE Arrange.app" and a disk image of it. Runs on macOS only.
# Usage: bash packaging/macos.sh <folder for the result>
set -euo pipefail
cd "$(dirname "$0")/.."
out=${1:?where to}; mkdir -p "$out"; out=$(cd "$out" && pwd)
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
export MACOSX_DEPLOYMENT_TARGET=11.0
# One copy for both kinds of Mac. A trial run may do with its own kind.
chips=${CHIPS:-aarch64 x86_64}
rustup target add $(printf '%s-apple-darwin ' $chips)
for chip in $chips; do cargo build --release -p re-arrange --target $chip-apple-darwin; done

work=$(mktemp -d); trap 'rm -rf "$work"' EXIT
app="$work/disk/RE Arrange.app"; mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$work/icon.iconset"
lipo -create -output "$app/Contents/MacOS/re-arrange" $(printf 'target/%s-apple-darwin/release/re-arrange ' $chips)
icon() { sips -z "$1" "$1" brand/icon-512.png --out "$work/icon.iconset/icon_$2.png" >/dev/null; }
for size in 16 32 128 256; do icon $size ${size}x$size; icon $((size * 2)) ${size}x$size@2x; done
icon 512 512x512
iconutil -c icns "$work/icon.iconset" -o "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleName</key><string>RE Arrange</string>
  <key>CFBundleDisplayName</key><string>RE Arrange</string>
  <key>CFBundleIdentifier</key><string>app.re-arrange</string>
  <key>CFBundleExecutable</key><string>re-arrange</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$version</string>
  <key>CFBundleVersion</key><string>$version</string>
  <key>CFBundleLocalizations</key><array><string>ar</string><string>en</string></array>
  <key>LSMinimumSystemVersion</key><string>11.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.utilities</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
# Without a signature of any kind an Apple silicon Mac does not start it at all. This
# one costs nothing and names nobody, so macOS still asks before the first start.
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ln -s /Applications "$work/disk/Applications"
hdiutil create -quiet -volname "RE Arrange" -srcfolder "$work/disk" -format UDZO -ov "$out/RE-Arrange.dmg"
ditto "$app" "$out/RE Arrange.app"
