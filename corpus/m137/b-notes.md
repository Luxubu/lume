# Reviewer B, round twenty-seven: the edges of what the pages promise

## What I read

- `corpus/m137/BRIEF.md`
- `docs/reference/postgres.md`, all of it
- `packages/postgres/lib.lume`, all of it, Rust included. This answered most
  of the postgres questions outright: each message the package writes
  itself is in it word for word.
- `examples/postgres_demo/main.lume`, `check.expected`, `check.sh`, `lume.toml`
- `examples/mdm/FINDINGS.md`, `store.lume`, and part of `normalize.lume`
- `docs/reference/strings.md`, all of it; `docs/reference/errors.md` (the
  sections on `Error`, `?`, `!`, where a program stopped, and the other methods);
  `docs/reference/operators.md` (precedence, comparison);
  `docs/reference/printing.md` (the rule, and structs and enums);
  `docs/reference/numbers.md` (`to_int`, `to_float`);
  `docs/reference/collections.md` (lazy chains, enumerate);
  `docs/reference/functions-and-blocks.md` (blocks as values);
  `docs/reference/concurrency.md` (async `main` and `await t?`);
  `docs/reference/packages.md` (`lume.toml`); `docs/reference/io.md` (Time rows)
- `docs/tutorial/answers.md` lunch 10 and `docs/tutorial/22-a-csv-query-tool.md`
  22.7 (what `main`'s Error prints, and its exit status)
- `examples/errors/`: `block_tuple_param`, `block_tuple_arity`,
  `equality_int_float`, `block_params_unclosed`, `char_list_type`,
  `char_or_str`, `char_pattern`, `generic_bound_unmet` (the `.lume` and the
  `.expected` of each)
- `examples/enumerate_blocks.lume` and `.expected`, `examples/generators.lume`,
  `examples/unused_names.lume` and `.expected`, `examples/moves_values.lume` (its start)

I did not run anything. I used `python3` and the shell only to count
characters and line numbers in my own files: the 57-character cut, and each
`-->` line and caret column.

## The programs

| id | what | meant to | database |
|---|---|---|---|
| `b01_param_kinds/` | a parameter of the wrong kind, and its `$n`; an Int too big (and too small) for smallint and int; Int to double and numeric; NULL | RUN | r137_b01 |
| `b02_counts_and_rows/` | execute's counts (a SELECT too); too few and too many parameters; the 60-character cut, at 60 and 61; a statement over several lines; query_one with 0/1/2 rows; query_opt with 0/1/2; a batch failing in the middle | RUN | r137_b02 |
| `b03_reading_columns/` | each read of the wrong kind; a missing column, and one in the wrong case; NULL by the plain form; `columns` and `values`; char(5) padding; a column the server named; two columns of one name | RUN | r137_b03 |
| `b04_numeric/` | numeric by str, float and int: whole numeric(10, 2) refused by `int`; `.5`, `5.`, `-0`, 20 digits; `1,5`, `1e3`, `""`; overflow | RUN | r137_b04 |
| `b05_uuid_and_time/` | uuid with and without dashes, capitals, dashes anywhere, short, braces; times 0, 1e9, -1, 86399 into timestamptz/timestamp/date; literals; fractions; interval and array not read | RUN | r137_b05 |
| `b06_transactions/` | kept; the block gives an Error; a statement fails inside; a failure caught inside then Ok; seen inside, not outside, on a pool of 2; `tx` used after its block | RUN | r137_b06 |
| `b07_after_close/` | every call after close, and on a copy of the Db; transaction and copy name `BEGIN`; close twice; a new connect | RUN | r137_b07 |
| `b08_copy/` | tab, line break, backslash, CR, `\N` and "" next to NULL; a generator; an empty list; text into int; bad row; short row; bad row in the second part of 5,000; uuid in braces; times | RUN | r137_b08 |
| `b09_pool_tasks/` | 30 inserts and 10 reads on a pool of 3; a task's failure; one connection shared by 10 tasks; pools of 0 and -2; a task on a closed pool | RUN | r137_b09 |
| `b10_no_server/` | 127.0.0.1:9; how the URL is shown: password, none, no user, a pool, `key=value`, `?password=`; then `main`'s Error | RUN, exit 1 | none |
| `b11_stop_query_one/` | `!` on a query_one of no rows: the warning, then the stop | STOP | r137_b11 |
| `b12_char_longer_literal.lume` | `date[4] == Some("--")` | FAIL | — |
| `b13_char_some_and_pairs.lume` | `Some("-")` on either side of `==` and `!=`, past the end, in a name, beyond ASCII, an escape, `chars.first`, `to_char`; two-name blocks over a list of pairs | RUN | — |
| `b14_str_opt_against_char_opt.lume` | a `Str?` in a name against `date[4]` | FAIL | — |
| `b15_block_tuple_param.lume` | `pairs.map { \|(k, v)\| ... }` | FAIL | — |

## Where pages disagree, or promise what no example shows

1. **`int` on a numeric "if it is whole"** (`postgres.md`, the Rows table).
   The package runs `Str.to_int` on the digits, and `numbers.md` says that
   takes whole numbers only. So a `numeric(10, 2)` holding 7 comes back as
   `"7.00"` and is refused: ``column `price` is 7.00, not a whole number``.
   Only a numeric with no scale is read (b04). The demo never reads a
   numeric with `int`.
2. **"its password shown as `***`"** (`postgres.md`, `connect`). This only
   covers `user:password@` in a URL. `hide_password` leaves the `key=value`
   form alone, and a `?password=` in the query too, so both show the
   password in the Error (b10). The package's own test even checks
   `host=db user=app` comes back unchanged, but has no password in it. Not
   tested, since it would need a DNS lookup: a password containing `@` is
   cut at the first `@`, and what comes after it is shown.
3. **"it has 1 parameters"**: the package writes `parameters` whatever the
   number (b02). The demo only shows 2.
4. **"a `interval`"**: the not-read-yet message writes "a" before every type
   name (b05). The page's example uses `time`, which reads fine with "a".
5. **"is too big for a parameter of type `int2`"** is also what a value too
   *small* gets: -32769 (b01).
6. **A transaction that catches its own failed statement and gives a value
   comes back `Ok`**, though the server undid everything (b06). The page
   says "undone … if the server will not keep it", which is right, but
   says nothing about the value the caller gets back.
7. **uuid "with or without dashes"**: the package drops every `-`, so
   dashes anywhere are accepted. It refuses braces, which PostgreSQL itself
   takes, and so `copy` (which sends text) does take them (b05, b08). The
   same goes for text into an int column: a parameter refuses `"12".sql`,
   but `copy` loads it (b08).
8. **A `connect` Db used inside its own transaction** would wait forever:
   the one connection belongs to `tx` until the block ends, and "a
   statement waits for one that is free". No page warns about it, and no
   program here does it (it would hang). On a pool of two it works, and
   the other connection does not see the transaction's rows (b06).
9. **`Some("-")` on the left of `==`**: `strings.md` only shows it on the
   right; `examples/mdm/FINDINGS.md` promises "either side of `==` and
   `!=`". No example has the left side, or `!=` (b13).
10. `postgres.md` never shows `query_opt` with two rows, `close` twice,
    `copy` from a function that `yield`s (the demo uses a chain), or what a
    `batch` keeps when its second statement fails.

## Guesses

Each one is something I could not check in what I was allowed to read.

1. **Type names in messages**: `bool`, `text`, `numeric`, `timestamptz`
   as the crate's `Type::name()` gives them. The demo only shows `int4`,
   `int2` and `float8`. Files: b01, b04. Looked: `postgres.md`,
   `lib.lume`'s `fail`, `check.expected`.
2. **`execute` on a SELECT gives 3**, the row count in the server's
   `SELECT 3` tag. File: b02. Looked: `lib.lume` (`c.execute`), `postgres.md`
   ("how many rows it changed").
3. **A `batch` of three statements runs as one implicit transaction**, so
   when the second fails nothing is kept, the first included: 3 rows after.
   File: b02. Looked: `lib.lume` (`batch_execute`); not in any page.
4. **The server's words for a duplicate key**: `duplicate key value
   violates unique constraint "p_pkey"`, and the default constraint name
   `<table>_pkey` (`t_pkey` in b06). Files: b02, b06. Looked: `postgres.md`
   "When it fails" (it shows other messages only).
5. **How a `Value` from the package prints**: `Int(n: 1)`, `Text(s: "Ada")`,
   `Null`, `Bool(b: true)`, `Float(f: 2.5)`, with no `Value.` in front, and
   `Ok(Null)` for `get`. Files: b03. Looked: `printing.md` (a local enum
   only), `lib.lume` (field names).
6. **A `char(5)` reads back with its padding**, `"ab   "`. File: b03.
   Looked: `lib.lume` (BPCHAR read as text); server behaviour.
7. **The names the server gives**: `?column?` for `SELECT 1 + 1`, `count`
   for `count(*)` (bigint, read by `int`). File: b03. Looked: nowhere in the docs.
8. **jsonb comes back so that `json.show` prints `{"a":1}`**. File: b03.
   Looked: demo (`["math","engines"]`), `lib.lume` (JSONB drops its version byte).
9. **`Str.to_int` on `"12345678901234567890"` gives an Error**, not a stop,
   so the package's message replaces it. File: b04. Looked: `numbers.md`,
   `strings.md` (no word on overflow in `to_int`).
10. **`numeric field overflow`** is the server's message (and has no hint)
    for 123456789.5 in numeric(10, 2). File: b04. Looked: `postgres.md`.
11. **How the server sends numerics back**: 3.14159 rounded to `3.14` by
    the column's scale; zero sent with no digit groups, read as `0` and
    `0.00`; `10000` as one group of weight 1. File: b04. Looked: `lib.lume`
    `numeric_in` (I traced each case through it).
12. **How these Floats print**: `0.1`, `3.14`, `10000.0`, `-0.5`, `1234.5`.
    File: b04. Looked: `printing.md` ("a Float keeps its point"), demo
    (`1234.5`, `0.05`).
13. **`interval` is named `interval` and `(interval '1 day')::text` is
    `1 day`**. File: b05. Looked: `postgres.md` (`time` example), `lib.lume`.
14. **An `int[]` is named `_int4`** in the not-read-yet message. File: b05.
    Looked: `lib.lume` (`col.type_().name()`).
15. **The server reads `'2026-11-13 11:30:00+02'::timestamptz` as the same
    moment as `09:30:00+00`, and a `timestamp` comes back as its wall clock
    whatever the server's TimeZone**, and `-0.5 s` before 1970 floors to -1.
    File: b05. Looked: `lib.lume` (binary read, `div_euclid`).
16. **`current transaction is aborted, commands ignored until end of
    transaction block`** is what the next statement gets after a failure
    in a transaction. File: b06. Looked: nowhere.
17. **`COMMIT` in an aborted transaction is no Error** (the server answers
    `ROLLBACK`), so the block's `Ok(7)` comes back and nothing is kept.
    File: b06. Looked: `lib.lume` (`finish(true)?`), `postgres.md` Transactions.
18. **A second connection of the pool does not see the open transaction's
    row** (count 2 outside, 3 inside). File: b06. Looked: `postgres.md`
    (pool), `lib.lume` (begin keeps one thread).
19. **`db.transaction { |tx| Ok(tx) }` compiles as a `Db or Error`**, and
    hands out a Db that is closed once the block is done. File: b06.
    Looked: `lib.lume` (`transaction[T]`, `finish` removes the queue).
20. **COPY's message for a short row**: `missing data for column "sq"`.
    File: b08. Looked: demo (only the bad-integer message).
21. **COPY accepts a uuid in braces.** File: b08. Looked: `lib.lume`
    (COPY sends text); server behaviour.
22. **A `date` column takes COPY's `2026-11-13 09:30:00+00`** (the
    package's `civil` text) as 2026-11-13. File: b08. Looked: `lib.lume`
    `civil`, `copy_field`.
23. **The crate's own connection error never contains `secret`**, and a URL
    with an empty user still fails to connect, with the same `cannot
    connect to …: ` start. File: b10. Looked: `lib.lume` `pool`, demo's
    `no server` line.
24. **A stop in a folder program names `main.lume`**, as the brief says
    warnings do, and nothing else (no build output) reaches standard error.
    File: b11. Looked: `errors.md` "Where the program stopped", BRIEF.
25. **The refusal of `Char?` against `Str?` has no help line**, and a
    two-character literal gets that same message, not one of its own as
    `char_pattern` has. Files: b12, b14. Looked: `FINDINGS.md` (the message
    without help), `equality_int_float.expected` (which has one).
26. **`"\t"` is a one-character literal**, so `Some("\t")` is a `Char?`.
    File: b13. Looked: `strings.md` (escapes; one-character literals).
27. **`any?` on a list of pairs takes a two-name block**, like `map`,
    `filter`, `find` and `count`. File: b13. Looked: `enumerate_blocks.lume`
    (no `any?`), `collections.md`.

**27 guesses.**
