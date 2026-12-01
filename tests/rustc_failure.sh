#!/usr/bin/env bash
# A program Lume accepted whose Rust does not compile: the message names
# the Lume line, says the bug is Lume's, and writes a report to send. An
# error in a `rust:` block is the program's own, and says so.
#
#   tests/rustc_failure.sh path/to/lume
set -u
cd "$(dirname "$0")/rustc_failure"
LUME="${1:-lume}"
LUME_RUSTC_FAILURE_TEST=1 "$LUME" run gap.lume 2>&1; echo "exit: $?"
echo "-- the report"
# the generated line's number moves whenever the prelude grows
grep '^#\|^- program\|^- at\|^>' .lume/gap-rustc-failure.md | sed -E 's/^> +[0-9]{3,} \|/> (its line) |/'
echo "-- a rust: block"
"$LUME" run hand.lume 2>&1 | head -2; echo "exit: ${PIPESTATUS[0]}"
rm -rf .lume
