# Reviewer B, round twenty-eight: the edges of what is new in 1.4

## What I read

- `corpus/m144/BRIEF.md`.
- `docs/reference/generics.md`, `functions-and-blocks.md`, `methods.md`,
  `errors.md`, `structs-and-enums.md` (tuple destructuring), `csv.md`,
  `postgres.md`, `json.md`, `printing.md`, `names.md` (unused names, rebinding),
  `numbers.md` (integer division), `io.md` (`File`, `Dir`, `Path`, `Time`),
  `collections.md` (generators, `Iterator[T]`), and `docs/stability.md`.
- `packages/csv/lib.lume` and its `test.expected`; `packages/postgres/lib.lume`,
  its `rust:` block included (how parameters are sent, arrays read, `copy`
  written, and savepoints numbered).
- `examples/postgres_demo/` (`main.lume`, `check.expected`, `check.sh`),
  `examples/found_by_mdm.lume`, `examples/mdm/FINDINGS.md`, `lume.toml` and the
  `try_map`/`and_then` uses in `examples/mdm/*.lume`, and
  `examples/blocks_of_your_own.lume`.
- `examples/errors/`: the `extend_where_*`, `extend_bound_*`, `destructure_*`,
  `block_takes_iterator_twice`, `block_kept_*`, `generic_bound_unmet`,
  `iface_generic_unmet`, `iterable_bound_unmet`, `try_map_cannot_fail`,
  `and_then_plain_value`, `dropped_*`, `reassign`, `untyped_empty` and a few
  more, for the exact shape of messages; and `examples/errors/UNREACHED.md`.

## The programs

| id | what it probes | meant to |
|---|---|---|
| b01_where_bounds | `where` on `T?` and `(A, B)`, met: optional in optional, tuple in tuple, a list's bound written with `where`, through a generic function | RUN |
| b02_where_twice_optional | `extend T? with Show where T: Show, T: Show` | FAIL |
| b03_where_through_generic | a `Float?` handed to `shown[T: Show]`, where only `T?` with `T: Show` is `Show` | FAIL |
| b04_try_map_edges | `try_map` failing first, last, never; empty list; `?`, `return Error`, `return value` in its block; on chains; with a function's name; passed on with `?` | RUN |
| b05_try_map_stop | `try_map` on `take(2)`, then failing at the third item; the fourth never tried; `!` stops | STOP |
| b06_and_then | `and_then` on `T?` and `T or Error`: `None`/`Error` steps, passing through, chained, `?` and `return` in `do` blocks | RUN |
| b07_and_then_plain_result | `and_then` on a `T or Error` with a block giving a plain `Int` | FAIL |
| b08_tuple_assign | `(a, b) = ...` on `var`s: swap, from a function, in a loop, three parts, new names, `_` | RUN |
| b09_tuple_assign_wrong_type | `(count, label) = (label, count)` with an `Int` and a `Str` | FAIL |
| b10_error_wanted | `Error("...")` and plain values as arguments (incl. generic), typed bindings, a list's items, a struct field, beside `T?` | RUN |
| b11_block_once | an iterator-taking block called once, once per branch of `if`, in one `match` arm; a `next`-only block called twice | RUN |
| b12_block_once_loop | the same block given to a function that calls it in a loop | FAIL |
| b13_csv_edges/ | quotes, line breaks in quotes, CRLF, BOM, blank lines, empty fields, spaces, the three syntax errors and their lines, ragged rows (rows, not lines), empty text, `value` on a short row, round trip, a row of one empty field, CRLF inside quotes, a file's error, `!` | STOP |
| b14_pg_arrays/ | empty arrays, NULL items via `[T?].sql`, uuid arrays, `strs`/`ints` on the wrong kind, NULL array, `= ANY` (empty, with NULL, uuid), a nested list parameter, a 2-D array read, `copy` of awkward arrays | RUN |
| b15_pg_time_and_tx/ | `time_ms`/`time` before 1970 and with sub-millisecond fractions, a date from 1969's last second; transactions inside transactions: undone alone, kept then outer undone, failed-but-went-on, three deep | RUN |

## Where the pages disagree, or promise what nothing shows

- **`csv.md`: "What `write` writes, `parse` reads back as it was."** Not for a
  row of one empty field: `csv.write(["h"], [[""], ["x"]])` is `h\n\nx\n`, and
  the empty row is a blank line, which "is no row". b13 expects the code's
  answer, `[["x"]]`; the page promises `[[""], ["x"]]`. Writing a lone empty
  field as `""` would keep the promise.
- `csv.md` says a short or long row's error "names it" as `row 3`; it is the
  row's number counting the header as row 1, not the line — a quoted field
  over two lines makes them differ (b13). A quote never closed is named by
  the line it opened on, a character after a closing quote by the line it is
  on (b13). Neither page says so.
- `methods.md` says "A tuple has no methods", while `generics.md` gives a
  tuple one by `extend (A, B) with Show where ...` (b01). The first wants "no
  methods of its own".
- `docs/stability.md` opens "Lume is at 1.3", yet lists the `csv` preview
  "since 1.4".
- `postgres.md` names arrays `text[]`, `uuid[]`, `int[]`, and says nothing of
  more than one dimension; the package sends each item as the array's item
  type, so a `[[Int]]` parameter cannot go (b14), and a 2-D array cannot be
  read.
- `postgres.md` gives the COMMIT error for a transaction a failed statement
  spoiled; inside a transaction the same is said by a savepoint, still as
  `` `COMMIT`: ``, though no `COMMIT` was run (b15).
- `generics.md`: "A list's may be written either way" — no example shows a
  list's bound after `where` (b01).
- `functions-and-blocks.md`: "A function that calls its block in a loop ...
  cannot be handed such a block" — no example shows the loop (b12), or a
  block called once in each branch (b11).

## Guesses

1. **b02** — two `where` bounds on one parameter give the same message as a
   bound in the target and one after `where`: "`T` is bounded twice", the
   caret on the second `T`, and the same help. Looked: `generics.md`,
   `examples/errors/extend_where_twice`.
2. **b03** — a `Float?` handed to a generic function bounded by `Show` is
   refused at the call, as `generic_bound_unmet` is, naming `Float?`; the
   help line (that `show` is there for `T?` where `T` is `Show`) is borrowed
   from `extend_where_unmet` and wholly guessed. Looked: `generics.md`,
   `examples/errors/generic_bound_unmet`, `iface_generic_unmet`,
   `extend_where_unmet`.
3. **b01** — a list's bound written after `where` is accepted
   (`extend [T] with Show where T: Show`). Looked: `generics.md`.
4. **b01** — the optional's `extend` applies again to an optional inside an
   optional (`Some(Some(5))`, `Some(b)`), and the tuple's to a tuple holding a
   tuple and a list, and to an empty `[Int?]`, through `shown[T: Show]`.
   Looked: `generics.md`.
5. **b04, b05** — a `var` outside may be changed inside a block given to the
   built-in `try_map` (shown only for a block of one's own, `each`). Looked:
   `functions-and-blocks.md`.
6. **b04, b06** — `return` inside a `try_map` or `and_then` block draws no
   warning; `UNREACHED.md` names a warning "`return` inside a block ends this
   item's block, not the function". `return value` (not an `Error`) leaves
   `try_map`'s block with that value. Looked: `functions-and-blocks.md`,
   `examples/errors/UNREACHED.md`.
7. **b04, b05** — `try_map` works on a lazy chain (`map`, `filter`, `take`).
   Looked: `methods.md` ("Every list method that does not change the list
   works directly on a chain").
8. **b06** — `?` on an optional inside an `and_then` block on a `T?` leaves
   the block with `None`, and its bare last line is the implied `Some`; the
   pages say so for a block parameter typed `-> U?`, and for `?` only on
   `and_then` of a `T or Error`. Looked: `functions-and-blocks.md`,
   `methods.md`.
9. **b07** — the wording for `and_then` on a `T or Error` with a plain
   block: "... but on a `T or Error` it must give a `T or Error`", and the
   same help as the optional's. Looked: `examples/errors/and_then_plain_value`,
   `try_map_cannot_fail`.
10. **b08** — `_` may stand beside `var`s in the assigning form,
    `(x, _) = (x * 10, y)`. Looked: `structs-and-enums.md`,
    `examples/errors/destructure_field`.
11. **b08** — three `var`s assigned at once, `(p, q, r) = (r, p, q)`; the
    page shows two. Looked: `structs-and-enums.md`.
12. **b09** — the message for a part of the wrong type in the assigning
    form, its words and its caret at the `(`. Looked:
    `structs-and-enums.md`, `examples/errors/destructure_*`.
13. **b10** — `Error("...")` as an argument of a generic function, `T` read
    from the other argument (`pick(Error("a failed"), 7)`). Looked:
    `errors.md`, `examples/found_by_mdm.lume`.
14. **b10** — `Error("...")` as an item of a list declared `[Int or Error]`,
    and as a struct field's argument. Looked: `errors.md` ("wherever a `T?`
    or a `T or Error` is wanted").
15. **b11** — a block called once in each branch of an `if`, or in one arm
    of a `match`, counts as called at most once. Looked:
    `functions-and-blocks.md`.
16. **b11** — a block stepping a `var` iterator with `ws.next` may be called
    twice, and `work(1) + work(2)` runs left to right. Looked:
    `functions-and-blocks.md`, `collections.md`.
17. **b12** — a block called in a loop is refused with the same words as
    one called twice. Looked: `functions-and-blocks.md`,
    `examples/errors/block_takes_iterator_twice`.
18. **b13, b14, b15** — nothing in the `csv` or `postgres` packages warns
    when a program using them is built, so standard error holds only the
    program's own. Looked: `examples/postgres_demo/check.sh` (which hides
    standard error), the packages' sources.
19. **b14** — a `[Str?]` and an `[Int?]` are `Sql` through
    `extend [T: Sql]` and `extend T? with Sql where T: Sql` together, `None`
    an item that is NULL. Looked: `packages/postgres/lib.lume`, `postgres.md`.
20. **b14** — a `[[Int]]` parameter fails as "`$2: a list cannot go to a
    parameter of type `int4``": the crate sends each item as `int4`, and says
    "error serializing parameter 1", which the package turns into `$2:`.
    Looked: `packages/postgres/lib.lume` (`P::to_sql`, `pg_error`).
21. **b14** — reading `ARRAY[[1, 2], [3, 4]]` fails in the crate, as
    "error deserializing column 0: array contains too many dimensions",
    under the package's "column `g`: ". The crate's words are from memory.
    Looked: `packages/postgres/lib.lume` (`R::from_sql`, the row loop).
22. **b14** — the server reads `$1 = ANY(ids)` as `$1` a `uuid`, and takes
    the uuid in capitals, with or without dashes. Looked: `postgres.md`,
    `packages/postgres/lib.lume`.
23. **b15** — the server's words for a check that fails, with its
    constraint named `acct_cents_check`: `new row for relation "acct"
    violates check constraint "acct_cents_check"` (no hint, so nothing
    added). Looked: `postgres.md` (its not-null example), the package's
    `pg_error`.
24. **b15** — `to_char(..., 'MS')` cuts a fraction finer than a millisecond
    off (`.0015` is `001`, `23:59:59.9995` is `.999`). Looked: the demo's
    `check.expected`.
25. **b15** — `Time.format` of a time before 1970 gives a 1969 date, as
    `%s` "with a `-` before 1970" suggests. Looked: `io.md`.
26. **b15** — `return Error(...)` in the `do` block of `transaction`, with
    `T` read from the block's last line `0`; and `postgres.Db` written with
    its prefix as a parameter's type. Looked: `postgres.md`, `json.md`
    (writing a package's type with its prefix).

26 guesses.
