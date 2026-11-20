# Reviewer C — round twenty-eight (m144)

Whole programs of several modules, each a package folder, built the way
`examples/mdm/` is. Nothing was compiled or run, and no database was
touched; every expected output is worked out by hand.

## What I read

- `corpus/m144/BRIEF.md`.
- `docs/reference/`: `postgres.md`, `csv.md`, `http.md`, `json.md`,
  `errors.md`, `functions-and-blocks.md`, `methods.md`, `generics.md` (the
  `where` section), `structs-and-enums.md` (structs, enums, tuple
  destructuring and assignment), `testing.md`, `packages.md`, `modules.md`
  (first half), `io.md` (File, Dir, Env, Time, failures), `concurrency.md`
  (tasks and their failures, warnings), `printing.md`, `strings.md`,
  `names.md` (unused names), `interfaces.md` (conformance, interface-typed
  bindings), parts of `collections.md`, `numbers.md`, `patterns.md`.
- `docs/stability.md`.
- `examples/mdm/` closely: `main.lume`, `store.lume`, `api.lume`,
  `FINDINGS.md`, `check.sh`, `check.expected`, the heads of the rest.
- `examples/postgres_demo/` (`main.lume`, `check.expected`),
  `examples/http_server/`, `examples/found_by_mdm.lume`,
  `examples/unused_names.lume`, `examples/tests/parse.expected`,
  `examples/generic_extend.lume`.
- `packages/csv/lib.lume` whole; `packages/postgres/lib.lume` whole (the
  Lume, and the Rust in its `rust:` block: `pg_error`, `short`, `copy_field`,
  `civil`, the transaction `begin`/`end` with savepoints); in
  `packages/http/lib.lume` the request and reply helpers.

## The programs

| id | what it is | modules | run as | ends |
|---|---|---|---|---|
| `c01_dedup` | customer dedup service: CSV in its folder, joined into masters (a chain of keys joins two groups), PostgreSQL, an HTTP API answered to its own client task | `customer`, `cluster`, `store`, `api`, `main`; `data/customers.csv` | `lume run corpus/m144/c01_dedup/main.lume` | exit 0 |
| `c02_inventory` | inventory with `text[]` tags (`= ANY`, `&&`, `array_append`), a batch of orders in one transaction, each order a nested transaction, one refused by the program and one by the server, a `copy` inside, and a block that goes past a failed statement | `stock`, `orders`, `main` | `lume run corpus/m144/c02_inventory/main.lume` | exit 0 |
| `c03_audit` | audit log with millisecond times: `time_ms` both ways, `copy` of fractions, two events in one second written out of order, a window by two `time_ms` parameters, `time` dropping the fraction, gaps by `(prev, cur) = (cur, ...)`, `Show` for `T?` and pairs by `where`, an `interval` not read | `show`, `audit`, `main` | `lume run corpus/m144/c03_audit/main.lume` | exit 0 |
| `c04_export` | CSV export endpoint written with `csv.write` (comma, quotes, line break, leading space) and read back by the client with `csv.parse`, written again and through a file; CSV imports checked with try_map before a `copy` | `catalog`, `web`, `main` | `lume run corpus/m144/c04_export/main.lume` | exit 0 |
| `c05_ledger` | a library package `ledger` with `test` blocks in four files, one test failing on purpose | `lib`, `money`, `entry`, `report`, `show` | `lume test corpus/m144/c05_ledger/lib.lume` | exit 1 |
| `c06_importer` | command-line importer: rows checked with `and_then` chains, all at once with try_map, then each bad line told on stderr; good rows copied in; `main` ends with an `Error` | `rules`, `members`, `main`; `data/members.csv` | `lume run corpus/m144/c06_importer/main.lume` | exit 1 |

Every program that uses PostgreSQL works only in its own schema,
`r144_c01` … `r144_c06`, dropped and made afresh first. c01 and c06 read a
file kept in their folder; since I could not tell whether a folder program
runs with the repository's root or its own folder as the working directory,
each tries `corpus/m144/<id>/data/...` and falls back to `data/...`. c04
writes only under `/tmp/lume-review-c/`.

## Guesses

1. **`$1 = ANY(tags)` and `tags && $1`** (c02): that PostgreSQL types the
   parameter as `text` in the first and `text[]` in the second, so
   `"hardware".sql` and `["brass", "oak, white"].sql` go as those. Only
   `name = ANY($1)` is shown. Looked: `postgres.md` ("Many rows… lists"),
   `examples/postgres_demo/main.lume`.
2. **A serial taken by an undone order stays taken** (c02): orders 2 and 3
   take ids 2 and 3 before they fail and are rolled back to their savepoint,
   so the kept orders are 1 and 4. PostgreSQL's own sequence rule; the docs
   say nothing. Looked: `postgres.md` (Transactions), the `begin`/`end`
   Rust in `packages/postgres/lib.lume`.
3. **The NULL `sku` message** (c02): `null value in column "sku" of relation
   "line" violates not-null constraint`, the template `postgres.md` shows for
   `name`/`people`, with no hint after it (`pg_error` adds one only when the
   server gives one). Counted, as the brief says any message not shown is.
4. **`l.sku || ' x' || l.qty`** (c02): text joined to an `int` is text, and
   `array_agg(... ORDER BY l.sku)` of it reads with `strs`. Server behaviour.
5. **`GROUP BY m.id` with `m.name`, `m.email`, … selected** (c01, and
   `GROUP BY o.id` in c02): allowed because `id` is the primary key.
   Server behaviour.
6. **`INSERT INTO r144_c01.master VALUES ((SELECT coalesce(max(id), 0) + 1
   ...), $1, $2, $3, $4, 0)`** (c01): the parameters are typed from the
   target columns (text), so `Str?` values with `None` go in as NULL.
7. **The type name of an `interval` column** (c03): ``column `span` is of
   type `interval`, which this package does not read yet: write `span::text`
   in the query``. `postgres.md` and the demo show the message for `time`;
   the name comes from the Rust crate's `Type::name()`, which I took to be
   `interval`.
8. **`numeric(8, 2)` keeps two places** (c04): `postgres.decimal("10")` and
   `"1234.5"`, copied in, read back by `str` as `10.00` and `1234.50`.
   `postgres.md` shows `1234.50` written as `1234.50`; that the column's
   scale pads one given with fewer places is PostgreSQL's rule, and that the
   package's `numeric_in` writes the scale the wire carries is from its
   source.
9. **`extend T? with Show where T: Show` met by a struct with a `show` of
   its own** (c05, `Money?` in "a memo never given shows as none"). The docs
   say conformance stays structural for bounds, but no example shows a
   `where` bound met by a user type rather than a built-in one.
10. **The order of a package's tests** (c05): `money`, `entry`, `report`,
    then `lib.lume`'s own unprefixed; a module imported twice
    (`pub import money` and `pub import money.Money`) runs its tests once;
    `show`, with none, prints nothing. Looked: `testing.md` (Tests in a
    package), `examples/mdm/check.expected`.
11. **Where a package test's failure is told** (c05): as
    `corpus/m144/c05_ledger/lib.lume:82:`, the file as named on the command
    line. Looked: `testing.md`, `examples/tests/parse.expected` (a single
    file, not a package).
12. **Time.parse's "month 13" error has the prefix** (c06):
    `` `2026-13-01` does not match `%Y-%m-%d`: month 13 is not 1 to 12 ``.
    `io.md` says each error comes "after the text and the pattern", but its
    one example of that is a position error.
13. **The header of a program whose `main` gives an `Error`** (c06): "Meant
    to RUN." with `EXPECTED EXIT: 1`, the `error: ...` line in `EXPECTED
    STDERR:`. The brief names STOP for exit 101 only.

13 guesses.

## Where pages disagree, or promise what no example shows

- `docs/stability.md` opens "Lume is at 1.3", but lists the `csv` package
  as a preview "since 1.4", and the brief is "on the way to 1.4".
- `csv` counts two ways: a parse error says `line N`, counting every line
  (blank ones, and those inside a quoted field), while a short row says
  `row N`, counting rows with the header as row 1 and skipping blank lines.
  `csv.md` shows both messages but not that they count differently, so a
  program reporting "line" from a row's place (c06) is right only for a
  file with neither.
- `postgres.md` promises `transaction` on `tx` ("parts of it, each kept or
  undone on its own"), but no example or test uses a transaction inside a
  transaction: `postgres_demo` has none, and `mdm` only `tx.copy`. c02 is
  the first. It also does not say what a nested block that goes on past a
  failed statement gives; the package's source gives the same
  `` `COMMIT`: a statement in it failed… `` there, though it is a savepoint
  that is undone.
- `examples/postgres_demo` cuts a failed `copy`'s message at `", line"`,
  as if the server's words might carry a COPY context; `postgres.md`'s list
  of messages does not say so. I kept failing statements out of `copy` for
  that reason.
- `postgres.md` gives `"12".sql` into an `int` column through `copy`; no
  example copies a date as text (c06 does, into a `date` column).
- No page says how a `Str` holding a line break prints inside a list
  (escaped as `\n`, as Rust's `Debug` would?). c04 avoids relying on it.
- No page says what the working directory is when `lume run` is given a
  package's `main.lume` from elsewhere: `packages.md` says module paths
  start at the package root, but says nothing of `File.read`'s relative
  paths. `examples/mdm/check.sh` `cd`s into the folder first.
