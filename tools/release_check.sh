#!/usr/bin/env bash
# The checks a release makes beyond the suite, against the release before
# it: tools/lumesame (every program the old compiler accepts is accepted
# and given the same Rust, unless it did not build before), over this
# checkout's programs and each app's; then each app's own tests, on a clean
# copy of its last commit, with the new compiler first on the PATH.
#
#   tools/release_check.sh <previous tag> [--app DIR[:COMMAND]]... [-j N]
#
#   tools/release_check.sh v1.12.0 --app ../verity-lume:scripts/test.sh
#
# The old compiler is built from its tag once, and kept in
# $LUME_RELEASE_CHECK_DIR (a folder under $TMPDIR). The Rust of each program
# that changed is kept there too, under out/. It exits 0 when every check
# passes; otherwise it says which did not, and exits 1, or 2 when the only
# finding is Rust that changed for programs that built, which the release's
# CHANGELOG must explain.
set -u
cd "$(dirname "$0")/.." || exit 1
here=$(pwd)

tag=${1:-}
if [ -z "$tag" ] || [ "${tag#-}" != "$tag" ]; then
  echo "usage: tools/release_check.sh <previous tag> [--app DIR[:COMMAND]]... [-j N]"; exit 64
fi
shift
apps=()
jobs=4
while [ $# -gt 0 ]; do
  case "$1" in
    --app) apps+=("$2"); shift 2 ;;
    -j) jobs=$2; shift 2 ;;
    *) echo "unknown argument: $1"; exit 64 ;;
  esac
done

work=${LUME_RELEASE_CHECK_DIR:-${TMPDIR:-/tmp}/lume-release-check}
mkdir -p "$work" || exit 1
work=$(cd "$work" && pwd)

echo "== the new compiler"
(cd compiler && cargo build --release -q) >"$work/build.log" 2>&1 || { echo "it did not build: $work/build.log"; exit 1; }
new="$here/compiler/target/release/lume"
"$new" --version

echo "== the old compiler, $tag"
old="$work/$tag/lume"
if [ ! -x "$old" ]; then
  git rev-parse -q --verify "refs/tags/$tag" >/dev/null || { echo "no tag $tag here: git fetch --tags"; exit 1; }
  src="$work/$tag/src"
  rm -rf "$src"
  mkdir -p "$src"
  git archive "$tag" | tar -x -C "$src" || exit 1
  cargo build --release -q --manifest-path "$src/compiler/Cargo.toml" --target-dir "$work/$tag/target" >"$work/$tag/build.log" 2>&1 || { echo "$tag did not build: $work/$tag/build.log"; exit 1; }
  cp "$work/$tag/target/release/lume" "$old"
  rm -rf "$src" "$work/$tag/target"
fi
"$old" --version

# each app as its last commit holds it, not as its working tree does
app_dirs=()
for a in ${apps[@]+"${apps[@]}"}; do
  dir=${a%%:*}
  name=$(basename "$dir")
  copy="$work/apps/$name"
  rm -rf "$copy"
  mkdir -p "$copy"
  (cd "$dir" && git archive HEAD) | tar -x -C "$copy" || { echo "could not copy $dir"; exit 1; }
  app_dirs+=(--app "$copy")
done

echo "== the same Rust (tools/lumesame)"
"$new" build tools/lumesame/main.lume -o "$work/lumesame" >/dev/null 2>&1 || { echo "lumesame did not build"; exit 1; }
rm -rf "$work/out"
"$work/lumesame" --old "$old" --new "$new" -j "$jobs" --out "$work/out" ${app_dirs[@]+"${app_dirs[@]}"}
same=$?
rm -rf tools/lumesame/.lume
[ -d "$work/out" ] && [ -n "$(ls "$work/out")" ] && echo "the Rust of each program that changed: $work/out"

status=$same
for a in ${apps[@]+"${apps[@]}"}; do
  case "$a" in *:*) ;; *) continue ;; esac
  dir=${a%%:*}
  command=${a#*:}
  name=$(basename "$dir")
  echo "== $name: $command"
  # a built web app, or other output the copy does not hold, is the app's
  # to make: its command runs as it would in its own checkout
  (cd "$work/apps/$name" && PATH="$here/compiler/target/release:$PATH" bash -c "$command")
  code=$?
  echo "$name: exit $code"
  [ $code -ne 0 ] && status=1
done

echo "=="
case $status in
  0) echo "every check passed" ;;
  2) echo "only Rust changed, in programs that built: the CHANGELOG must say why" ;;
  *) echo "a check failed" ;;
esac
exit $status
