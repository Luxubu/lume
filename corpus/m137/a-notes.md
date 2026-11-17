# Reviewer A, round twenty-seven

## What I read

- `corpus/m137/BRIEF.md`
- `docs/reference/postgres.md`, `docs/macos.md`, `docs/stability.md`,
  `docs/reference/strings.md`, `docs/reference/errors.md`,
  `docs/reference/functions-and-blocks.md`, `docs/reference/concurrency.md`
  (most of it), `docs/reference/http.md`, `docs/reference/json.md`,
  `docs/reference/printing.md`, `docs/reference/io.md` (the `Time` and `Env`
  parts), `docs/reference/packages.md` (the messages), parts of
  `docs/reference/modules.md` and `docs/reference/control-flow.md`
- `docs/tutorial/27-a-small-web-service.md`, and the parts of lunch 4 and the
  answers page that show a type error and a failing `main`
- `packages/postgres/lume.toml` and `packages/postgres/lib.lume`, whole
- `examples/postgres_demo/` (main, check.sh, check.expected),
  `examples/mdm/` (main, store, lume.toml, check.sh, check.expected,
  FINDINGS.md), `examples/http_server/`
- `examples/errors/`: the messages of `arity`, `builtin_arg_type`,
  `dropped_failure`, `dropped_result`, `method_on_result`, `result_method`,
  `iface_mismatch`, `char_or_str`, `untyped_empty`, `packages/private`,
  `packages/variant`, and every `error:` line, searched for argument
  mismatches; `examples/unused_names.lume`, `examples/moves*.lume`

Nothing run, nothing compiled, no database.

## The programs

| id | what | meant to | uses |
|---|---|---|---|
| `a01_notes_store/` | insert with `maybe`, every row read with plain and `opt_` forms, update, NULL set, `columns`/`values` printed, `query_one`, `query_opt` (none, one, too many), wrong kind, missing column, delete, `count(*)` | RUN | postgres |
| `a02_transfers/` | transactions: kept; undone by a CHECK; undone by the block's own `Error`; one giving a value; one breaking a primary key; one-line `{ \|tx\| ... }` with and without `?` | RUN | postgres |
| `a03_bulk_copy/` | `copy` of 7,000 rows from a generator (two parts), NULLs in it, text with tab, line break and backslash, a load that breaks a key and leaves nothing | RUN | postgres |
| `a04_json_events/` | `jsonb` and `json` columns side by side, `->>`, `@>` with a JSON parameter, `\|\| $1::jsonb`, a JSON array as a list parameter, `jsonb_agg`, NULL, text read as JSON, JSON sent to text | RUN | postgres, json |
| `a05_uuid_numeric_time/` | uuid both ways, numeric from `decimal`/`Int`/`Float` read with `str`/`float`/`int`, numeric product, timestamp/timestamptz/date, fractions dropped, a bad uuid, `time` and `interval` refused | RUN | postgres |
| `a06_books_service/` | a JSON service on `127.0.0.1:0` with `pool(url, 2)`, a task per request, its own client; 201, 200, 400 (not JSON), 400 (missing field), 500 (database error), 404 | RUN | postgres, json, http |
| `a07_maybe_wants_a_value/` | `postgres.maybe(nickname)` with a `Str?` | FAIL | postgres |
| `a08_read_without_question/` | `r.int("age")` used with `+` | FAIL | postgres |
| `a09_char_checks.lume` | `s[i] == Some("-")` and `!=`, either side, past the end, beyond ASCII, typed `Char?`, in a filter | RUN | none |

Where pages disagree, or promise what nothing shows:

- **`int` on a whole numeric.** postgres.md's table says a numeric reads
  with `int` "if it is whole". `lib.lume`'s `opt_int` asks `to_int` of the
  digits, and a `numeric(10, 2)` holding 5 comes back as `"5.00"`, so (I
  expect) it is refused, though it is whole (a05). No example reads a
  scaled whole numeric with `int`; the package's own test reads `"12.50"`.
- **The `-->` path of a folder.** The brief says `--> main.lume:7:3`
  inside a folder (for warnings under `lume run`); `examples/errors/packages/`
  shows `lume check` from the root naming the file from the root. I
  followed the examples for `lume check` (a07, a08). Guess 1.
- **`db.transaction { |tx| ... }?` with no binding.** postgres.md says "the
  binding says what the block gives" and shows only the bound `do` form;
  `lib.lume`'s header comment shows the one-line form with `?` and no
  binding. a02 uses both. Guess 9.
- **postgres.md's `relation "nobody" does not exist`** is the server's words
  for an unqualified name; the demo shows them for a qualified one. Not a
  disagreement, but worth knowing that the name is as written.
- **A newcomer's deadlock** that no page warns of: with `connect` (one
  connection), calling `db` rather than `tx` inside `db.transaction` waits
  for the connection the transaction holds, for ever. Not in a program, as
  it prints nothing; postgres.md could say it.

## Guesses

1. **The path in a `lume check` error for a folder** is from the root:
   `corpus/m137/a07_maybe_wants_a_value/main.lume:21:45`, not `main.lume:…`.
   a07, a08. Looked: the brief; `examples/errors/packages/*/expected`;
   `docs/reference/packages.md` (`app/main.lume`).
2. **a07's whole message**: ``error: `postgres.maybe` takes `v:
   postgres.Value?`, but this is a `Str?` `` — the function named with its
   prefix, the parameter with its name and type, the type with its package,
   the caret at the argument, and no help line. a07. Looked: lunch 4
   (``#! `price` takes `count: Int`, but this is a `Str` ``, one line, so no
   help); packages.md ("Messages name an imported type with its package");
   `examples/errors/builtin_arg_type` (caret at the argument). Nothing shows
   a call through a module prefix with a wrong argument.
3. **a08's caret inside an interpolation** is at `age`'s column in the
   source line (37), and the message and help are as for
   `examples/errors/result_method`. a08. Looked: errors.md,
   `result_method.expected`; nothing shows an error inside `#{...}`.
4. **A `Value` prints with its fields named**: `[Text(s: "milk"), Null,
   Bool(b: true)]`. a01. Looked: printing.md (`Circle(radius: 1.5)`), the
   field names in `lib.lume`, packages.md ("a value prints by its bare type
   name").
5. **A typed list of three-part tuples holding `Some`/`None`**, `notes:
   [(Str, Str?, Int?)] = [...]` written over several lines, and `for title,
   body, stars in notes`, compile. a01 (and a04's `[(Str, Json?)]`). Looked:
   the demo's `for what, sql, params in [...]`; `examples/errors/for_three_names`.
6. **The server's words for a CHECK**, and the constraint's default name:
   `new row for relation "accounts" violates check constraint
   "accounts_balance_check"`. a02. Not in postgres.md; PostgreSQL 16 as I
   know it.
7. **The server's words for a duplicate key**: `duplicate key value violates
   unique constraint "accounts_pkey"` (a02) and `"readings_pkey"` (a03),
   with nothing after them (the detail `Key (id)=(1) already exists.` is not
   added: `pg_error` adds only a hint). Not in postgres.md.
8. **A multi-line `if`/`else` whose `if` branch is `Error(...)`** is accepted
   as the last statement of a `do` block, and gives that `Error`, so the
   transaction is undone. a02. Looked: errors.md (the last expression of a
   branch is returned, shown for functions); functions-and-blocks.md (a
   block's implied `Ok`).
9. **`db.transaction { |tx| ... }?` infers `T`** with no binding, and a
   one-line block whose body is a call of my own giving `Str or Error`
   (`balances(tx)`) works with a binding. a02. Looked: postgres.md,
   `lib.lume`'s header comment.
10. **A generator `def readings(n) -> Iterator[[Value]]` is taken by
    `copy`**, and `if i % 10 == 0: postgres.maybe(None) else: (i * 2).sql`
    is one `Value`. a03. Looked: postgres.md ("a list of rows, or a
    generator of them"), `copy`'s signature, collections are settled per
    stability.md; no example passes a `def` generator to `copy`.
11. **A COPY's failure message is the server's words alone**, `` `target`:
    duplicate key ... ``, with no `, line 2` after it (the demo cuts its bad
    copy's message at `", line"`, which suggests something may follow). a03.
    Looked: the demo, `pg_error` in `lib.lume`.
12. **`jsonb` reorders an object's keys, shorter first then by bytes**, and a
    `json` column gives back the text exactly as it was sent (so `json.show`
    of it is as `json.show` wrote it). a04. Not in any page; PostgreSQL as I
    know it.
13. **`payload @> $1` and `$1::jsonb` make the server type `$1` as `jsonb`**,
    so `postgres.data` goes. a04. Looked: postgres.md (prepared, so the
    server says each type); mdm's `jsonb_array_elements_text($1)`.
14. **`int` on a numeric `5.00` is refused**, ``column `amount` is 5.00, not a
    whole number``, because `"5.00".to_int` is an `Error`; and `"3"` (an
    unscaled numeric) reads as `Ok(3)`. a05. Looked: postgres.md (says
    whole works), `lib.lume` `opt_int`, strings.md (only `"x".to_int` and
    `"09".to_int` are shown).
15. **A numeric product's scale is the sum of the scales**: `5.00 * 2.5` is
    `12.500`, `19.99 * 3` is `59.97`. a05. PostgreSQL as I know it; the demo
    shows only `* 2`.
16. **`interval`'s type name and the article**: ``column `i` is a
    `interval`, which this package does not read yet: write `i::text` in the
    query``. a05. Looked: the format string in `lib.lume` (always "a"); the
    name as the crate gives it is my guess.
17. **A `timestamptz` literal with `+02` reads as 10:00 UTC**, and a date
    `1970-01-02` as 86400. a05. Looked: postgres.md ("in UTC"), the code's
    `PG_EPOCH`; the server's reading of the literal is PostgreSQL's.
18. **The JSON parser's words for `title=Dune`**: ``expected `true` at
    position 1``. a06. Looked: mdm's `first_name=Ada` → ``expected `false`
    at position 1``, json.md's `tru` → position 3.
19. **A `Some("-")` on the left of `==` and `!=`, and against a typed `Char?`
    binding, compile and compare as on the right.** a09. Looked: strings.md
    (right side only), FINDINGS.md ("on either side of `==` and `!=`").
20. **`chars.count { |ch| ch == "-" }`** takes a block and counts. a09.
    Looked: only `examples/errors/count_without_block`'s message.
21. **Nothing goes to standard error** in the RUN programs: the server's
    NOTICE for `DROP SCHEMA IF EXISTS` on a schema not there is not shown,
    and no warning is given (no `!`, no `shared var`, no unused name). All
    RUN programs. Looked: concurrency.md's warnings, unused_names; nothing
    says what becomes of a server's notices.

21 guesses.
