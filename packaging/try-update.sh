#!/usr/bin/env bash
# Lets an installed copy renew itself, for real, on macOS and Linux. Both versions and the
# key that signs them are made for this alone; the letters come from this computer.
# Changes update/key.txt and Cargo.toml, so use it on a fresh copy of the code only.
# It deletes nothing: every round gets a home and a place of its own in one new folder.
set -euo pipefail
cd "$(dirname "$0")/.."
code=$PWD work=$(mktemp -d) port=3591 bad=0 round=0
mkdir -p "$work/web/changed" "$work/web/forged" "$work/web/foreign" "$work/web/good"
says() { if eval "$2"; then echo "  ok   $1"; else echo "  BAD  $1"; bad=$((bad + 1)); fi; }

if [ "$(uname)" = Darwin ]; then
  system=macos parcel=RE-Arrange.dmg letter=update-macos.txt
  CHIPS=$(uname -m | sed 's/arm64/aarch64/'); export CHIPS
else
  system=linux parcel=RE-Arrange-linux.tar.gz letter=update-linux.txt
fi
stamp() { cargo run -q -p re-arrange-update --example stamp -- "$@"; }
stamp --new-key "$work/key" > "$work/open"; cp "$work/open" update/key.txt
one=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
bash packaging/$system.sh "$work/one" >/dev/null
sed -i.was "s/^version = \"$one\"/version = \"9.9.9\"/" Cargo.toml
bash packaging/$system.sh "$work/two" >/dev/null
stamp "$work/key" $system "$work/two/$parcel" 9.9.9 "جديد" "New" > "$work/letter"

# What the server hands out: as it should be, and three ways in which it must not be believed.
for what in changed forged foreign good; do cp "$work/two/$parcel" "$work/web/$what/$parcel"; cp "$work/letter" "$work/web/$what/$letter"; done
printf x | dd of="$work/web/changed/$parcel" bs=1 seek=90000 conv=notrunc 2>/dev/null
sed 's/9\.9\.9/9.9.8/' "$work/letter" > "$work/web/forged/$letter"
sed 's/^\(RE Arrange update\) for .*/\1/' "$work/letter" > "$work/web/foreign/$letter"
python3 -m http.server $port --bind 127.0.0.1 --directory "$work/web" >/dev/null 2>&1 & server=$!
trap 'kill $server 2>/dev/null || true' EXIT
from() { export RE_ARRANGE_HOME="http://127.0.0.1:$port/$1/"; }
export RE_ARRANGE_WATCH=1; from good
for _ in $(seq 50); do curl -sf -o /dev/null "$RE_ARRANGE_HOME$letter" && break; sleep .1; done

# A reader who has never used the program.
fresh() {
  round=$((round + 1)); export HOME="$work/reader$round"; mkdir -p "$HOME"
  export XDG_CONFIG_HOME="$HOME/.config" XDG_DATA_HOME="$HOME/.local/share"
  if [ $system = macos ]; then settings="$HOME/Library/Application Support/RE Arrange test"; else settings="$XDG_CONFIG_HOME/RE Arrange test"; fi
}
# How asking ended: 0 nothing newer, 10 renewed, 11 locked folder, 1 refused.
ask() { local end=0; "$1" --update now || end=$?; echo $end; }
is() { [ "$("$1" --version 2>/dev/null)" = "RE Arrange $2" ]; }
wait_for() { for _ in $(seq 120); do is "$1" 9.9.9 && return 0; sleep .5; done; return 1; }
shut() { pkill -x re-arrange || true; sleep 1; }
cheats() {
  for what in changed forged foreign nothing; do
    from $what; says "$what: refused, and the program stays as it is" '[ "$(ask "$exe")" = 1 ] && is "$exe" "$one"'
    echo "       $(cat "$settings/update-failed")"
  done
  from good
}

if [ $system = macos ]; then
  app="/Applications/RE Arrange.app" exe="/Applications/RE Arrange.app/Contents/MacOS/re-arrange"
  put() { fresh; if [ -e "$app" ]; then mv "$app" "$work/aside$round"; fi; ditto "$work/one/RE Arrange.app" "$app"; }
  start() { open -n "$app" --env HOME="$HOME" --env RE_ARRANGE_WATCH=1 --env RE_ARRANGE_HOME="$RE_ARRANGE_HOME"; }
  echo "asked for in the window"; put; cheats
  says "it renews itself" '[ "$(ask "$exe")" = 10 ] && is "$exe" 9.9.9'
  says "the new one is whole" 'codesign --verify --strict "$app"'
  says "then there is nothing newer" '[ "$(ask "$exe")" = 0 ]'
  echo "by itself, opened as a person would"; put; start
  says "it renews itself while the window is open" 'wait_for "$exe"'
  sleep 2; says "the window goes on" 'pgrep -x re-arrange >/dev/null'
  ls -la /Applications | grep "RE Arrange" || true; cat "$settings/update-failed" 2>/dev/null || true
  shut; start; sleep 6
  says "the new one opens" 'pgrep -x re-arrange >/dev/null'
  says "nothing of the old one is left" '[ "$(ls /Applications | grep -c "^RE Arrange")" = 1 ]'
  shut
  echo "from the disk image, which cannot be written to"; fresh; mkdir "$work/disk"
  hdiutil attach -quiet -readonly -nobrowse -mountpoint "$work/disk" "$work/one/RE-Arrange.dmg"
  says "it says so" '[ "$(ask "$work/disk/RE Arrange.app/Contents/MacOS/re-arrange")" = 11 ]'
  hdiutil detach -quiet "$work/disk"; mv "$app" "$work/aside"
else
  running() { local pid; pid=$(pgrep -x re-arrange | head -1) && readlink "/proc/$pid/exe"; }
  put() { fresh; place="$work/place$round"; mkdir "$place"; tar -C "$place" -xzf "$work/one/RE-Arrange-linux.tar.gz"; exe="$place/RE Arrange/re-arrange"; }
  echo "the plain folder"; put; cheats
  says "it renews itself" '[ "$(ask "$exe")" = 10 ] && is "$exe" 9.9.9'
  says "then there is nothing newer" '[ "$(ask "$exe")" = 0 ]'
  put; "$exe" "$code/app" &
  says "it does so by itself while the window is open" 'wait_for "$exe"'
  shut; "$exe" "$code/app" & sleep 5
  says "the new one opens" '[ "$(running)" = "$exe" ]'
  says "nothing of the old one is left" '[ "$(ls "$place/RE Arrange" | grep -c "^re-arrange ")" = 0 ]'
  shut
  put; mkdir "$work/bin"; for tool in tar gzip wget; do ln -s "$(command -v $tool)" "$work/bin/$tool"; done
  says "without curl, wget does it" '[ "$(PATH="$work/bin" "$exe" --update now; echo $?)" = 10 ]'
  put; chmod a-w "$place/RE Arrange"
  says "a locked folder is told of" '[ "$(ask "$exe")" = 11 ]'

  echo "the package"; sudo apt-get install -y --allow-downgrades "$work/one/RE-Arrange.deb" >/dev/null; fresh
  mine="$XDG_DATA_HOME/RE Arrange test"; own="$mine/re-arrange"
  re-arrange "$code/app" &
  says "it renews itself without a password" 'wait_for "$own"'
  for _ in $(seq 20); do [ -e "$mine/version" ] && break; sleep .2; done
  says "the files of the system stay as they are" 'is /usr/bin/re-arrange "$one" && dpkg --verify re-arrange'
  shut; re-arrange "$code/app" & sleep 5
  says "the menu entry opens the new one" '[ "$(running)" = "$own" ]'
  says "which has arrived" '[ ! -e "$mine/starting" ]'
  says "and has nothing newer to fetch" '[ "$(ask "$own")" = 0 ]'
  shut
  mv "$own" "$own.whole"; printf '#!/bin/sh\nexit 3\n' > "$own"; chmod +x "$own"; re-arrange "$code/app" || true
  re-arrange "$code/app" & sleep 4
  says "when that one breaks, the installed one opens" '[ "$(running)" = /usr/bin/re-arrange ]'
  shut; touch -d "1 hour ago" "$mine/starting"; re-arrange "$code/app" & sleep 4
  says "and the broken one is given up" '[ "$(running)" = /usr/bin/re-arrange ] && [ ! -e "$mine/version" ] && [ "$(cat "$settings/refused")" = 9.9.9 ]'
  shut; fresh
  says "whoever may do everything is left alone" '[ "$(sudo -E re-arrange --update now >/dev/null; echo $?)" = 0 ] && is /usr/bin/re-arrange "$one"'
  sudo apt-get remove -y re-arrange >/dev/null
fi
echo "went wrong: $bad"; [ $bad = 0 ]
