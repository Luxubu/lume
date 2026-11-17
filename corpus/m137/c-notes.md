# Reviewer C — notes, round twenty-seven (m137)

Six whole programs, each a folder of several modules, as an app on Lume
1.3 with the `postgres` preview would be built. Nothing was compiled or
run, and no database was touched: every expected output was worked out by
hand from the pages below, with the package sources under `packages/` read
where the pages stop. Arithmetic (sums, paddings, the 60-character cut of
a statement in a message, Levenshtein distances) was checked with a few
lines of Python, which is not Lume and touched nothing else.

## What I read

- `corpus/m137/BRIEF.md`.
- `docs/reference/postgres.md`, `docs/stability.md`, `docs/macos.md`,
  `docs/tour.md`.
- `docs/reference/`: `strings.md`, `errors.md`, `functions-and-blocks.md`,
  `concurrency.md`, `http.md`, `testing.md`, `packages.md`, `modules.md`,
  `printing.md`, `numbers.md`, `io.md`, `collections.md`, `methods.md`,
  `json.md`, and parts of `names.md`, `control-flow.md`, `patterns.md`.
- `docs/examples.md`.
- `packages/postgres/lib.lume` and `lume.toml` (whole), `packages/http/`
  (its signatures and `lume.toml`), `packages/json/lib.lume` (`ToJson`,
  `show`).
- `examples/postgres_demo/` (main, check.sh, check.expected),
  `examples/mdm/` (every file, `FINDINGS.md`, `check.expected`),
  `examples/http_server/`, `examples/unused_names.*`, `examples/crate.*`.

One slip to own up to: a `grep -n "^import" */*.lume` run from
`corpus/m137/` to check my own imports also printed the `import` lines of
the other reviewers' folders (a01…, b01…). Only those import lines were
shown; I read nothing else of theirs, and nothing of mine depends on them.

## The programs

| program | modules | what it probes | ends |
|---|---|---|---|
| `c01_booking/` | main, store, api, client | an HTTP booking service on `127.0.0.1:0` and its own client in a `spawn:` task; `connect`; a `date` column written with `postgres.time` and read with `row.time`; a night taken twice refused by `UNIQUE` through `ON CONFLICT DO NOTHING RETURNING id` and `query_opt`; forms, a query string, DELETE twice; `count(DISTINCT ...)` | RUN, exit 0 |
| `c02_ledger/` | main, money, book, transfer | a double-entry ledger: opening balances by `copy`, each transfer a `db.transaction { \|tx\| ... }` that reads `FOR UPDATE`; one refused before any change, one refused after its debit (undone), one amount that does not parse; the table's CHECK refusing an UPDATE, in the server's words; the journal, and a `HAVING` query that every transfer balances | RUN, exit 0 |
| `c03_import/` | main, csv, sales, table, report | an importer: a CSV written under `/tmp/lume-review-c/c03/` and read back, a CSV parser of its own (`cs[i + 1] == Some("\"")` against a `Char?`), rows checked, a bad row reported by line, `copy` with `date` and `numeric(8, 2)` values, a second `copy` refused whole by a CHECK; reports by `sum`, `count`, `round(avg ...)`, `to_char`, `GROUP BY`, `HAVING` with a parameter, money read as `numeric` digits | RUN, exit 0 |
| `c04_jobs/` | main, queue, work | a job queue in a table worked by four tasks over `postgres.pool(url, 4)`, each a `spawn:` with no `await` (the blocking pool) claiming with `FOR UPDATE SKIP LOCKED` through `query_opt`; only totals, states counted by SQL, and results by id are printed | RUN, exit 0 |
| `c05_search/` | main, normalize, fuzzy, index | a search over addresses: mdm's `address` normalization and abbreviation table, and its Levenshtein, ported; words kept a row each, loaded by `copy`; typos put right to the nearest word; the JSON-array parameter `IN (SELECT jsonb_array_elements_text($1))` with `postgres.data(words.to_json)` | RUN, exit 0 |
| `c06_money/` | lib, amount, alloc, sql | a library package with `test` blocks in every module and in `lib.lume`, run with `lume test`; money as cents, a largest-remainder allocation, and Money to and from `postgres.Value` and `postgres.Row` made by hand, with the package's own `Error` messages for a NULL, a column not there and a column of another kind | `lume test`, 13 pass |

All six take `LUME_PG_URL` from the environment (c06 needs none), and each
works only in its own schema, `r137_c01` … `r137_c05`, dropped and made
afresh first. None prints a clock, a port, or anything whose order depends
on which task ran first. None uses `!` outside a test or `shared var`, so
none should warn; each `EXPECTED STDERR` is empty and so left out.

## Guesses

1. **No warnings come from the packages themselves.** All six expect an
   empty standard error, so a warning from compiling `packages/postgres`,
   `http` or `json` would break every one. `postgres/lib.lume`'s `op` uses
   `id`, `params` and `rows` only inside its `rust:` block; I took it that
   such a use counts, as `word_count` in `docs/reference/crates.md` and
   `examples/crate.lume` (`rust("s.split_whitespace()...")`, no warning in
   `crate.expected`) suggest. `examples/mdm/check.sh` filters `^warning`
   lines out of one run and the demo's `check.sh` sends standard error to
   `/dev/null`, so neither shows whether a program using the package gets
   any. *All six programs.* Looked: `packages/postgres/lib.lume`,
   `examples/postgres_demo/check.sh`, `examples/mdm/check.sh`,
   `examples/crate.lume` and `.expected`, `docs/reference/names.md`
   ("A name that is never used").
2. **`Time.parse("2026/12/05", "%Y-%m-%d")` says
   ``` `2026/12/05` does not match `%Y-%m-%d`: expected `-` at position 4 ```.**
   The form is `io.md`'s own example (`29/09/2024`, position 2); position 4
   is from "`%Y` reads up to four digits". *c01_booking (client line
   "Ed").* Looked: `docs/reference/io.md`, "Dates".
3. **A CHECK violation is told as
   `new row for relation "accounts" violates check constraint "accounts_balance_cents_check"`**:
   PostgreSQL 16's words, which `postgres.md` does not show, and the name
   the server gives an unnamed column CHECK, `<table>_<column>_check`. The
   statement before it is cut to 57 characters and `...` by `short` in
   `packages/postgres/lib.lume`. *c02_ledger.* Looked:
   `docs/reference/postgres.md` "When it fails", `lib.lume` `pg_error` (the
   message, and the hint only), `short`.
4. **`copy` of `postgres.time(...)` into a `date` column works.** The
   package writes a `Time` into COPY's text as `2026-10-03 00:00:00+00`
   (`civil` in `lib.lume`), and I took it that the server reads that as a
   date, dropping the time. `postgres.md` says `postgres.time` is for
   `date` too, but shows it only as a parameter, and `postgres_demo` copies
   no time at all. If this is wrong, c03's load fails and every line after
   the first two differs. *c03_import.* Looked: `postgres.md` "Many rows at
   once", `lib.lume` `copy_field` and `civil`, `examples/postgres_demo/`.
5. **The places PostgreSQL keeps on `numeric` arithmetic**: `sum(qty *
   price)` over `int * numeric(8, 2)` reads back as `44.00`, `85.00`
   (two places, trailing zeros kept), `round(avg(qty), 2)` as `4.00`, and
   `round(sum(...) / sum(qty), 2)` as `5.12`. The demo's `total * 2` read
   as `2469.00` is the one example; `lib.lume`'s `numeric_in` keeps the
   scale the server sends. *c03_import (every money figure).* Looked:
   `postgres.md` "Rows", `examples/postgres_demo/check.expected`,
   `lib.lume` `numeric_in`.
6. **A `"""` block may hold `""` inside it** (the CSV's
   `"The ""Best"" Shop"`) without ending: only three in a row end it.
   `strings.md` says a `"` needs no backslash inside `"""`, but not what
   two in a row do. *c03_import.* Looked: `docs/reference/strings.md`
   "Triple-quoted strings".
7. **The entry file's own tests are named without a prefix, and come after
   the modules'**, which come in the order `lib.lume` imports them:
   `amount`, `alloc`, `sql`. `testing.md` says modules' tests are named
   `module: test` and run before the entry file's; it does not say the
   entry file's are unprefixed. Its "in the order the entry file imports
   them" is also narrower than what `examples/mdm/check.expected` shows
   (`normalize` before `person`, `fuzzy` before `rules`: a module's own
   imports first); here the two readings give the same order. *c06_money.*
   Looked: `docs/reference/testing.md` "Tests in a package",
   `examples/mdm/check.expected`.

Not counted as guesses, because a page or a package source says them:
that `ON CONFLICT DO NOTHING RETURNING id` gives no row (so `query_opt`
gives `None`), the `Error` texts of `Row` (``column `price` is NULL``,
``no column `cost`: the row has `price`, `cur` ``,
``column `price` is a number, not text`` — the last from `wrong` in
`lib.lume`), that a transaction's `Error` comes out with the inner
statement's message and nothing added (`transaction` in `lib.lume`), that
a `copy` that fails loads nothing, that `requests.take(11)` answers in
the client's order, and that `"\""` is a one-character literal next to a
`Char?` (`strings.md`, after M136).

**7 guesses.** Of them, 1 touches all six programs, 4 and 5 most of
c03's output, and the others one line each.

## Where pages disagree, or promise what no example shows

- `docs/stability.md` opens "Lume is at 1.2", yet lists the `postgres`
  preview "since 1.3"; `docs/macos.md` installs `v1.2.1` and tells how to
  move to `v1.3.0`.
- `docs/reference/testing.md` orders a package's tests "in the order the
  entry file imports them"; `examples/mdm/check.expected` shows a module's
  own imports going first (guess 7).
- `postgres.md` says every `Error` is the statement and then "the server's
  own words", but `postgres_demo` cuts a bad `copy`'s message at
  `", line"` before printing it, which suggests the words go on past what
  the page shows (a line and column, perhaps); c03 prints only that the
  load was refused, not why.
- `postgres.md` promises `postgres.time` for `date`, and `copy` for "a
  list of values", but no example copies a time, a date or a `numeric`
  (guess 4).
- `postgres.md` shows `transaction` with a `do` block bound to a typed
  name; nothing shows the one-line `{ |tx| f(tx, ...) }` handing the work
  to a function of its own, which c02 does, and which keeps `return
  Error(...)` usable in the work.
- Nothing says whether `copy` may be called on a transaction's `tx`
  (reading `lib.lume`, it would `BEGIN` and `COMMIT` inside the open
  transaction); c02 writes its entries with `execute` to stay clear of it.
