#!/usr/bin/env bash
# The README's programs compile: each ```ruby block in README.md that has a
# `def main` is checked by `lume check`, in a folder of its own whose
# lume.toml gives it this repository's packages. The README is what most
# people read first, and it is not under docs/, so tests/docs.sh does not
# see it.
#
#   tests/readme.sh path/to/lume
set -u
cd "$(dirname "$0")/.."
LUME="${1:-lume}"
# inside the repository, so lume.toml can name the packages by a relative
# path, which Lume reads the same way on Windows as Git's bash writes it
tmp=tests/.readme
rm -rf "$tmp"
mkdir -p "$tmp"
awk -v d="$tmp" '
  /^```ruby$/ { n++; f = d "/b" n ".lume"; on = 1; next }
  /^```/ { on = 0 }
  on { print > f }
' README.md
for f in $(ls "$tmp"/b*.lume | sort -V); do
  b="$(basename "$f" .lume)"
  grep -q "^def main\|^async def main" "$f" || continue
  first="$(grep -v '^import\|^$' "$f" | head -1)"
  mkdir -p "$tmp/$b"
  mv "$f" "$tmp/$b/main.lume"
  printf '[package]\nname = "readme"\nversion = "0.1.0"\n\n[dependencies]\nhttp = { path = "../../../packages/http" }\njson = { path = "../../../packages/json" }\n' > "$tmp/$b/lume.toml"
  if out="$(cd "$tmp/$b" && "$LUME" check main.lume 2>&1)"; then
    echo "ok: $first"
  else
    echo "FAILED: $first"
    echo "$out"
  fi
done
rm -rf "$tmp"
