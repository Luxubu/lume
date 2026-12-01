#!/usr/bin/env bash
# A map whose keys' hashes are the same, as two keys' 64-bit hashes next to
# never are: corpus/m174/a01_maps_same as Lume writes it, with every hash cut
# to four bits, so sixteen hashes are shared by every key. What it prints must
# be what it prints with whole hashes — the map tells keys apart by `extra`.
#
#   tests/map_collide.sh path/to/lume
set -u
cd "$(dirname "$0")/.."
LUME="$1"
D=$(mktemp -d)
trap 'rm -rf "$D"' EXIT
"$LUME" emit corpus/m174/a01_maps_same.lume > "$D/m.rs" || { echo "emit failed"; exit 1; }
sed 's/        self.hasher.hash_one(k)$/        self.hasher.hash_one(k) \& 0xF/' "$D/m.rs" > "$D/c.rs"
echo "hashes cut: $(grep -c 'hash_one(k) & 0xF' "$D/c.rs")"
rustc -O --edition 2021 -o "$D/c.exe" "$D/c.rs" 2>&1 | grep -E "^error" -A5
"$D/c.exe" > "$D/out.txt" 2>&1
code=$?
echo "exit: $code"
# as the suite runs a corpus program: what it prints, then how it ended
echo "exit: $code" >> "$D/out.txt"
if diff "$D/out.txt" corpus/m174/a01_maps_same.expected >/dev/null; then
  echo "the same as with whole hashes"
else
  diff "$D/out.txt" corpus/m174/a01_maps_same.expected | head -20
fi
