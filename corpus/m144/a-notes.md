# Reviewer A — round twenty-eight

## What I read

- `corpus/m144/BRIEF.md`
- `docs/reference/csv.md`, `postgres.md`, `generics.md`, `functions-and-blocks.md`,
  `methods.md`, `errors.md`, `structs-and-enums.md` (tuple destructuring),
  `json.md`, `http.md`, `io.md` (File, Dir, Path, Env), `printing.md` (`pad`),
  `names.md` (unused names), `docs/stability.md`
- `packages/csv/lib.lume` and `test.expected`; `packages/postgres/lib.lume`
  (the Lume part, and the `begin`/`end` savepoint code and `short`);
  `packages/json/lib.lume` (the reading part)
- `examples/postgres_demo/` (main and `check.expected`), `examples/http_server/`,
  `examples/mdm/` (`main.lume`, `api.lume`, `store.lume`, `FINDINGS.md`,
  `check.sh`), `examples/found_by_mdm.lume`
- `examples/errors/`: `try_map_cannot_fail`, `and_then_plain_value`,
  `destructure_*`, `block_takes_iterator_twice`, `extend_where_*`,
  `extend_list_own_unmet`, `block_tuple_param`, and the folder errors under
  `packages/` and `travel/` (for how a folder's path is shown)

I ran nothing: no compiler, no program, no database.

## My programs

| id | kind | probes | meant to |
|---|---|---|---|
| `a01_csv_report/` | folder, `csv` | `csv.read` of a file in the folder, `column`, `try_map` with `?` and `return Error`, `group_by`, `csv.write` quoting, `parse` back, `records`, `value`, `and_then` on `Sheet or Error`, the package's errors (short row, open quote, empty text, a file's row with its path) | RUN |
| `a02_pg_books/` | folder, `postgres` + `csv` | CSV loaded with `copy` (text years into `int`, `[Str].sql` into `text[]`), `= ANY($1)` on `[Str]` and `[Int]`, `$1 = ANY(tags)`, `strs`, `try_map` rows into structs, `array_append`, text items for `int[]`, a bad `copy` that keeps nothing | RUN |
| `a03_pg_savepoints/` | folder, `postgres` | `tx.transaction` inside `db.transaction`: kept, undone by `return Error`, undone by the server (NULL from a `Str?`'s `.sql`), outer `return Error` undoing a kept part, COMMIT after a failed statement; `time_ms` both ways and `time` | RUN |
| `a04_settings.lume` | file | `and_then` on `T?` (with `?` inside) and on `T or Error` (inline and `do` with `return`), `try_map` with `return`, `Error("...")` and plain values as arguments, typed bindings | RUN |
| `a05_table_cells.lume` | file | `extend T? with Cell where T: Cell`, `extend (A, B) ... where`, `extend [T: Cell]`, a struct's own method meeting the bound, the interface's default on each, `Int??`, a generic `[T: Cell]` given `[Int?]` | RUN |
| `a06_swaps_and_once.lume` | file | `(a, b) = (b, a % b)`, a swap inside `if`, Levenshtein's row swap of lists, a three-way rotation; a no-argument block called once, and on one path of an `if`, giving away a generator | RUN |
| `a07_tasks_service/` | folder, `http` + `json` + `postgres` | a to-do service answering its own client task: `need_str`/`opt_str`, `Str?` `.sql` and `.to_json`, `[Task].to_json`, `RETURNING`, `?ids=` read with `try_map` and `= ANY($1)`, errors as 400/404 | RUN |
| `a08_swap_not_var.lume` | file | a swap of names bound without `var` | FAIL |
| `a09_csv_question_in_map/` | folder, `csv` | `?` inside `map`'s block over a sheet's rows | FAIL |

## Guesses

1. **The working directory is the repository root.** a01 and a02 name their
   CSV files as `corpus/m144/<id>/....csv`, since the brief says programs
   run as `lume run <file>` from the root, and nothing says `lume run` moves
   into the program's folder. (a01, a02; brief, `csv.md`, `io.md`,
   `examples/mdm/check.sh`, which `cd`s into its folder first.) No page says
   how a program finds a file kept beside it: worth a line in `io.md` or
   `csv.md`, whose example reads `"people.csv"`.
2. **`$1 = ANY(tags)` and `array_append(tags, $1)`** make the server type
   `$1` as `text`, so `"scifi".sql` goes. PostgreSQL's own inference, not in
   the docs. (a02; `postgres.md`.)
3. **`to_char($1::timestamptz AT TIME ZONE 'UTC', ...)`** takes
   `postgres.time_ms(...)` as its `$1`, the server typing it `timestamptz`,
   and shows `.123` and `.999`. (a03; `postgres.md`, the ticks in
   `postgres_demo`.)
4. **`?` on an optional inside `and_then`'s block on a `T?`** leaves the
   block with `None`, and the bare value is the implied `Some`. The page
   shows this only for a block parameter of one's own typed `(Int) -> Str?`.
   (a04; `functions-and-blocks.md` "`?` inside a block", `methods.md`.)
5. **`Int??` is a type that can be written**, and `Some(None)` bound to it.
   Only `Some(Some("x")).sql` in the postgres tests shows an optional of an
   optional. (a05; `generics.md`, `packages/postgres/lib.lume` tests.)
6. **An interface's default method (`boxed`) comes with a bounded `extend`
   of `T?`**, on `Money?`, as it does with a list `extend`. (a05;
   `generics.md` "Generic `extend`".)
7. **A struct that is a `Cell` by its own method meets `where T: Cell`**,
   with no `extend Money with Cell`. Every `where` example extends the inner
   type itself. (a05; `generics.md`.)
8. **A generic `[T: Cell]` takes `[Int?]`**: the `T?` extend meets the bound
   for a parameter, not only for a method call. (a05; `generics.md`.)
9. **No warning for `var curr: [Int] = []`**, whose first value is never
   read (Rust's `unused_assignments`); only unused names warn. (a06;
   `names.md`.)
10. **A no-argument block called once may give away a generator**, and so
    may one called once on each path of an `if`/`else`. The page's example
    takes an argument and is called once on one path. (a06;
    `functions-and-blocks.md`, `examples/errors/block_takes_iterator_twice`.)
11. **`with_query` writes `,` as `%2C`**, as `http.form` and `encode` do,
    and `req.query` shows it as sent, so the server prints
    `ids=3%2C2%2C7`. (a07; `http.md` "URLs and forms", "Serving".)
12. **a08's message names `(a, b) = ...` as it is written, not `(lo, hi)`**,
    and its help is `declare it `var lo`, or pick new names`. Only programs
    whose names are `a` and `b` show it, though
    `examples/errors/destructure_field` (`(p.x, b)`) also says `(a, b)`.
    (a08; `structs-and-enums.md`, `examples/errors/destructure_not_var`.)
13. **a09's whole error**: the caret on the `?` (line 19, column 38), and the
    help line, which no page shows — `functions-and-blocks.md` gives only
    the first line. My help line is invented. (a09;
    `functions-and-blocks.md`, `errors.md`.)

**13 guesses.**

## Where pages disagree, or promise what no example shows

- `docs/stability.md` begins "Lume is at 1.3", but its previews table has
  the `csv` package "since 1.4", and `csv.md` calls it "new in 1.4".
- `postgres.md` says a failed `copy` gives the server's own words, and
  `postgres_demo` cuts them at `, line` without saying why. Neither page
  says what follows: a reader cannot know the whole message. a02 cuts it
  the same way.
- `postgres.md` says "`transaction` and `copy` on `tx` are parts of it, each
  kept or undone on its own", but no example in `examples/` nests a
  `transaction` in a `transaction` (`examples/mdm/store.lume` uses `copy` on
  `tx` only). a03 is the first, as far as I can tell.
- `functions-and-blocks.md` promises the implied `Some` and `?` on an
  optional for "a block whose result is a `T?`", and `methods.md` lists
  `and_then` on `T?`; no example puts the two together (guess 4).
