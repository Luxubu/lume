# How Lume changes

Lume moves one milestone at a time, and each milestone is one commit that
leaves `tests/run.sh` passing. A milestone is done when:

1. **The feature works**, with an example under `examples/` whose output is
   checked (`name.lume` beside `name.expected`).
2. **Every way to get it wrong has an example** in `examples/errors/`: the
   smallest program that makes `lume check` give the message, with its
   output in `name.expected`. `tests/lumecheck.sh coverage` counts the
   compiler's messages that some test shows, and the suite fails if that
   number falls below `tests/message_coverage.min`; raise it when you add
   examples. A message that cannot be reached goes in
   `examples/errors/UNREACHED.md` with the reason.
3. **The docs say it**, in the page a reader would look in first. Every
   ```` ```lume ```` example there is run by `tests/docs.sh` and must print what
   it claims. An example with a `test` in it is run by `lume test` too: its
   tests must pass, or print what the ```` ```text ```` block after it shows.
   ```` ```lume-tests ```` holds tests for the ```` ```lume ```` program above it.
4. **`HISTORY.md` has a row**: what was built, and what building it found.

Where Lume has to choose how something behaves, it does what Rust does,
unless there is a reason written down not to.

**A change to a settled part** — one listed as settled in
[docs/stability.md](docs/stability.md) — that would stop a working program
compiling, or change what it does, is made in two releases. The first adds a
warning wherever the old form is used, saying what to write instead, and a
`CHANGELOG.md` item beginning **Changing:**; the old form keeps working. For
a method or a namespace's function renamed, that warning is one line in
`compiler/src/deprecated.rs` — the type or namespace, the old name, the new
one, and the release the old goes in — and a program under
`tests/deprecated/` showing it; the call of the old name is the call of the
new, and the warning says so wherever it is written. Any other change
writes its warning by hand, with an example beside that one. The next
release may then make the change, and take the line away. Fixing a program that reached rustc, or that did something other
than the docs say, is a bug fix and needs no warning release. A change to a
preview needs only a `CHANGELOG.md` item beginning **Preview:**. Settling a
preview, or adding a new one, updates the lists in `docs/stability.md`.

Every few milestones a **review round** checks the docs against people who
have not seen the compiler. Reviewers write programs from `docs/` and
`examples/` alone, predict every output by hand, and count what they had to
guess. See `corpus/*/BRIEF.md` and `corpus/*/REPORT.md`.

**Licensing.** Lume is under the MIT licence or the Apache License 2.0, at
the user's choice ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).
Unless you say otherwise, a contribution you send to be included is offered
under the same two licences, with no other terms.
