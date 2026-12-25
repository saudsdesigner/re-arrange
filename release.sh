#!/usr/bin/env bash
# Builds the copy for other people into `site`, which is all that gets published,
# and packs it into dist/re-arrange.zip.
# Usage: bash release.sh   (Git Bash on Windows)
#
# For a new version: raise `version` in Cargo.toml, write what is new into
# update/news.txt (first line Arabic, second English), run this, publish the ZIP.
# Every copy out there then renews itself within a day.
set -euo pipefail
cd "$(dirname "$0")"
key=${RE_ARRANGE_KEY:-$HOME/.re-arrange/update.key}
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml)
place=$(tr -d '[:space:]' < update/home.txt)
if [ -n "$place" ]; then
  [[ $place == https://*/ ]] || { echo "update/home.txt must start with https:// and end with /" >&2; exit 1; }
  [ -f "$key" ] || { echo "the key that signs new versions is not at $key" >&2; exit 1; }
fi

# No path of this computer stays inside, and nothing else has to be installed to run it.
home=$(cygpath -w "$USERPROFILE")
export CARGO_ENCODED_RUSTFLAGS="$(printf '%s\037%s\037%s\037%s' "--remap-path-prefix=$home=home" "--remap-path-prefix=$(cygpath -w "$PWD")=re-arrange" "-C" "target-feature=+crt-static")"
target=${CARGO_TARGET_DIR:-target}
cargo build --release -p re-arrange
exe="$target/release/re-arrange.exe"
if grep -a -q -i -F "$USERNAME" "$exe"; then echo "the user name is still inside, not copied" >&2; exit 1; fi
if grep -a -q -i "vcruntime140" "$exe"; then echo "it still needs the Visual C++ runtime, not copied" >&2; exit 1; fi
unset CARGO_ENCODED_RUSTFLAGS

letter=
if [ -n "$place" ]; then
  mapfile -t news < <(tr -d '\r' < update/news.txt)
  letter=$(cargo run -q -p re-arrange-update --example stamp -- "$key" "$exe" "$version" "${news[0]}" "${news[1]}")
fi
cp "$exe" "dist/RE Arrange.exe"
cp "$exe" site/RE-Arrange.exe
(cd site && sha256sum RE-Arrange.exe | tee RE-Arrange.exe.sha256)

# The copies for macOS and Linux are made on GitHub (.github/workflows/build.yml). They
# go along only when they were made from the very same program.
others="RE-Arrange.dmg RE-Arrange.deb RE-Arrange-linux.tar.gz"
(cd site && rm -f $others)
if git fetch -q origin ready 2>/dev/null && from=$(git show FETCH_HEAD:from.txt) &&
  git diff --quiet "$from" -- app core glass update packaging Cargo.toml Cargo.lock; then
  for f in $others; do git show "FETCH_HEAD:$f" > "site/$f"; done
  echo "with the copies for macOS and Linux"
else
  echo "WITHOUT macOS and Linux: push first and wait for the build on GitHub to finish"
fi
# The page may point to the code only when a stranger can open it, and shows how many stars it has.
code=$(tr -d '[:space:]' < github.txt)
if [ -n "$code" ]; then
  curl -sfL -o /dev/null "$code" || { echo "$code does not open for visitors: make the repository public, or empty github.txt" >&2; exit 1; }
  export STARS=$(curl -sf "https://api.github.com/repos/${code#https://github.com/}" | sed -n 's/^ *"stargazers_count": \([0-9]*\).*/\1/p')
fi
python page.py
if [ -n "$letter" ]; then
  printf '%s\n' "$letter" > site/update.txt
  # Pixlorm takes the whole site as one ZIP.
  python -c "import shutil; shutil.make_archive('dist/re-arrange', 'zip', 'site')"
  echo "version $version is ready in dist/re-arrange.zip, and will reach everyone from $place"
else
  rm -f site/update.txt dist/re-arrange.zip
  echo "NOT FOR PUBLISHING: update/home.txt is empty, so this copy could never renew itself"
fi
