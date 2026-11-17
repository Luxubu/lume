# Round twenty-seven — the brief every reviewer was given

This round tests what milestones 133–136 made, on the way to 1.3:

- the `postgres` package, a preview: `connect` and `pool`, `execute`,
  `query`, `query_one`, `query_opt` and `batch`, parameters and the types
  they go to, rows read by column, `NULL`, `db.transaction { |tx| ... }`,
  `db.copy(target, rows)`, and what each says when it fails;
- `examples/postgres_demo/` and `examples/mdm/`, a service built on it, with
  its `FINDINGS.md`;
- a one-character literal inside `Some`, against a `Char?`: `s[i] ==
  Some("-")`;
- `docs/macos.md`, the guide to a real app on macOS.

`docs/reference/postgres.md`, `docs/stability.md`, `docs/reference/strings.md`,
`docs/reference/errors.md`, `docs/reference/functions-and-blocks.md`,
`docs/reference/concurrency.md` and `docs/macos.md` describe them. Lean on
what the pages promise, and say wherever two pages disagree, or a page
promises something no example shows.

**PostgreSQL.** A program that uses `postgres` is a folder
`corpus/m137/<id>_<name>/` with `lume.toml` and `main.lume`; the dependency
is by path, `postgres = { path = "../../../packages/postgres" }` (and `json`
the same way, if it needs it). It takes its database's URL from the
environment, `Env.get("LUME_PG_URL")`, and works only in a schema of its own,
named for the program — `r137_a01`, `r137_b07` — which it drops and makes
afresh first: `DROP SCHEMA IF EXISTS r137_a01 CASCADE; CREATE SCHEMA
r137_a01;`. Many programs run at once against one server, so never touch
another schema, and never print what depends on timing: a `serial`'s values
are fine within your own schema, a `now()` is not. The server is PostgreSQL
16; what it says when a statement fails is the server's own words, which
`postgres.md` shows a few of — any other is a guess, and counts as one.

**Warnings** go to standard error before anything the program prints, in
the order they are written. Give each, whole, in the `EXPECTED STDERR:`
block, as `lume run <file>` from the repository root names the file
(`--> corpus/m137/a01_name.lume:7:3`, or `--> main.lume:7:3` inside a
folder).

**A program that stops** writes what it printed first, then the stop to
standard error, and exits with code 101: give it in `EXPECTED STDERR:` and
add `EXPECTED EXIT: 101`. Any other exit code is given the same way, as
`EXPECTED EXIT: 1`.

A program checked another way says so in its header, on one line, as
**"Run with `lume test corpus/m137/<file>`"**, **"Run with `lume check
--json corpus/m137/<file>`"** or **"Run with `lume fmt --stdout
corpus/m137/<file>`"**, and gives the whole output that command prints. A
program that uses a package — `http`, `json` and `postgres` are packages —
is a folder, as above.

**HTTP**: a program may start its own server on `127.0.0.1:0` — a port the
system picks — and make requests to it from a task, as
`examples/http_server/` and `examples/mdm/` do. Nothing else: no other
address, except `http://127.0.0.1:9/`, where nothing listens. Never print
the port, and nothing whose order depends on timing.

**Read only:** everything under `docs/` except `docs/QUESTIONS.md`, and
everything under `examples/` and `packages/`. Nothing else: not the compiler
source, not `tests/`, not `tools/`, not `corpus/` (except this brief), not
`README.md`, not `HISTORY.md`, not `CHANGELOG.md`, not `bench/`, and no
folder named `.lume` anywhere (build output).

**Do not run the compiler**, do not run the programs you write, and do not
connect to any database. Every expected output is worked out by hand from
what the docs say. A guess only counts as a guess if you could not check it.

**The number that matters** is how many things you had to guess. Record every
one, with where you looked.

**Every program is one file**, `corpus/m137/<id>_<name>.lume` (or a folder,
as above). It starts with a header: what it probes, `Meant to RUN.`, `Meant
to STOP.` or `Meant to FAIL.`, and `EXPECTED OUTPUT:` as comment lines (a
line that is just `#` is a blank output line). For a program meant to
fail, give the whole error, as `lume check <file>` run from the repository
root would print it. Warnings, stops, and anything a program writes to
standard error, go in a separate `EXPECTED STDERR:` block after the output.

No network but the above, no clock in what you print, no reading files that
are not in the repository (a program may write and read its own files under
`/tmp/lume-review-<your letter>/`).

Write `corpus/m137/<letter>-notes.md` too, with three sections: what you read,
a table of your programs, and your guesses, numbered, each with the files
it touches and where you looked.
