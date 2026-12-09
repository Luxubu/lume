#!/usr/bin/env bash
# tools/lumetriage on four issues, with no API key, so the facts alone
# decide: a program refused, one that runs, one Lume accepts and cannot
# build (`LUME_RUSTC_FAILURE_TEST=1` breaks its Rust), and a question with
# no program. The release named in each comment is the one being tested.
#
#   tests/triage.sh path/to/lume
set -u
cd "$(dirname "$0")/.." || exit 1
LUME="${1:-lume}"
D=$(mktemp -d)
"$LUME" build tools/lumetriage/main.lume -o "$D/lumetriage" >/dev/null 2>&1 || echo "lumetriage did not build"
for i in refused runs no_build none; do
  echo "== $i"
  if [ "$i" = no_build ]; then
    LUME_RUSTC_FAILURE_TEST=1 "$D/lumetriage" reproduce "tests/triage/$i.md" --lume "$LUME" --out "$D/$i"
  else
    "$D/lumetriage" reproduce "tests/triage/$i.md" --lume "$LUME" --out "$D/$i"
  fi
  env -u ANTHROPIC_API_KEY "$D/lumetriage" respond "tests/triage/$i.md" "$D/$i/facts.json" --out "$D/$i"
  echo "-- comment"
  cat "$D/$i/comment.md"
  echo "-- labels"
  cat "$D/$i/labels.txt"
done 2>&1 | sed -E 's/lume [0-9]+\.[0-9]+\.[0-9]+/lume X.Y.Z/'
rm -rf "$D" tools/lumetriage/.lume
