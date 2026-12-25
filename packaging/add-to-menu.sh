#!/usr/bin/env sh
# Puts RE Arrange into the menu of programs, for this user only. Keep the folder where it is.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
menu="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$menu"
# A folder opens in the file manager as before: this only adds to the list of programs.
sed -e "s|^Exec=.*|Exec=\"$here/re-arrange\" %f|" -e "s|^Icon=.*|Icon=$here/re-arrange.png|" -e "/^MimeType=/d" \
  "$here/re-arrange.desktop" > "$menu/re-arrange.desktop"
echo "RE Arrange is in the menu now."
