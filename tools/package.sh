#!/usr/bin/env bash
# Packs a built compiler as a release gives it out: the `lume` binary, the
# README, the changelog and the licences, in one archive named for the
# version and the machine it runs on, with its SHA-256 beside it.
#
#   tools/package.sh                       the compiler cargo built for this machine
#   tools/package.sh x86_64-apple-darwin   one built with --target x86_64-apple-darwin
#
# The archive goes in dist/: lume-1.11.1-aarch64-apple-darwin.tar.gz, or a
# .zip for Windows. .github/workflows/release.yml runs this for each target.
set -eu
cd "$(dirname "$0")/.."

target="${1:-}"
if [ -n "$target" ]; then
  built="compiler/target/$target/release"
else
  built="compiler/target/release"
  target="$(rustc -vV | sed -n 's/^host: //p')"
fi
exe=lume
case "$target" in *windows*) exe=lume.exe ;; esac
[ -x "$built/$exe" ] || { echo "no compiler at $built/$exe: build it first" >&2; exit 1; }

version="$(sed -n 's/^version = "\(.*\)"/\1/p' compiler/Cargo.toml | head -1)"
name="lume-$version-$target"
mkdir -p dist
stage="dist/$name"
rm -rf "$stage"
mkdir -p "$stage"
cp "$built/$exe" README.md CHANGELOG.md LICENSE-MIT LICENSE-APACHE "$stage/"

cd dist
case "$target" in
  *windows*)
    archive="$name.zip"
    rm -f "$archive"
    # Git's bash on a Windows runner has no `zip`, but Windows has its own
    # bsdtar, which writes `/` between folders, as the format says (Windows
    # PowerShell's Compress-Archive writes a backslash, which unzip
    # elsewhere takes as part of a file's name)
    wintar="$(cygpath -u "${SYSTEMROOT:-C:\\Windows}" 2>/dev/null || echo /c/Windows)/System32/tar.exe"
    if command -v zip >/dev/null; then zip -qr "$archive" "$name"
    elif [ -x "$wintar" ]; then "$wintar" -a -cf "$archive" "$name"
    else echo "no zip, and no Windows tar.exe, to pack $name" >&2; exit 1
    fi
    ;;
  *)
    archive="$name.tar.gz"
    # macOS's tar packs each file's extended attributes as a `._` file
    # beside it, which only a Mac unpacks back into attributes
    COPYFILE_DISABLE=1 tar -czf "$archive" "$name"
    ;;
esac
rm -rf "$name"
if command -v sha256sum >/dev/null; then sha256sum "$archive" > "$archive.sha256"
else shasum -a 256 "$archive" > "$archive.sha256"
fi
echo "dist/$archive"
