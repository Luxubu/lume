#!/usr/bin/env bash
# `lume build -o name` leaves the program as it is now in `name`, whatever
# was there: it is "up to date" only when that file is the one the last
# build made. Each case says what Lume said and what the program prints.
#
#   tests/rebuild.sh path/to/lume
set -u
LUME=$1
D=$(mktemp -d)
# on Windows, Git's `/tmp/...` is `C:/...` to Lume: name it the way both read
command -v cygpath >/dev/null && D=$(cygpath -m "$D")
trap 'rm -rf "$D"' EXIT

# what `lume build` said, without the folder, the time it took, and the
# `.exe` a program it names itself has on Windows
build() {
  "$LUME" build "$D/main.lume" "$@" 2>&1 | sed -e "s|$D/||g" -e 's/ in [0-9.]*s.*//' -e 's/\.exe$//' | sed 's/^/  /'
}
prints() {
  [ -x "$D/$1" ] || { echo "  no $1 was made"; exit 1; }
  echo "  $1 prints: $("$D/$1")"
}

# $1: what the program is, $2: its code, with WORD where the word goes
try() {
  echo "== $1"
  rm -rf "$D"/*  "$D/.lume"
  printf '%s\n' "${2/WORD/one}" > "$D/main.lume"
  echo "first built"
  build -o "$D/app"; prints app
  cp "$D/app" "$D/kept"
  echo "nothing changed"
  build -o "$D/app"; prints app
  printf '%s\n' "${2/WORD/two}" > "$D/main.lume"
  echo "changed, and built under another name first"
  build -o "$D/other"; prints other
  build -o "$D/app"; prints app
  echo "nothing changed since"
  build -o "$D/app"; prints app
  echo "the old program put back by hand"
  cp "$D/kept" "$D/app.back" && mv "$D/app.back" "$D/app"
  build -o "$D/app"; prints app
  echo "with no name given, after a build that had one"
  build
  printf '%s\n' "${2/WORD/three}" > "$D/main.lume"
  build -o "$D/app"
  build
  prints .lume/main
}

try "a program rustc compiles" 'def main:
  puts "WORD"'
try "a program cargo compiles, for the crates it needs" 'async def word -> Str:
  "WORD"

async def main:
  t = spawn: await word()
  said = await t
  puts said'
