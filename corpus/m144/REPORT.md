# Milestone 144 review corpus — REPORT (twenty-eighth review round)

This round tested what milestones 139–143 made on the way to 1.4:

- `where` bounds on an `extend`, and optionals that are `ToJson` and `Sql`;
- `try_map`, `and_then`, and `(a, b) = (b, a)`;
- `?` and `return` in a block that gives back a `T or Error`, and
  `Error("...")` wherever a `T or Error` is wanted;
- blocks called once that may give away an iterator;
- the `csv` package;
- `postgres` lists, milliseconds and transactions inside transactions;
- `examples/mdm/`, the whole service built on them.

Three reviewers wrote thirty programs from `docs/`, `examples/` and
`packages/` alone, with nothing run and no database touched. The brief is
in `BRIEF.md`. No page changed until all three were done.

| set | reviewer aimed at |
|---|---|
| `a01`–`a09` | everyday code: a CSV report, books loaded with `copy` and found with `= ANY`, transactions inside transactions, settings through `and_then`, a `where`-bounded interface of their own, swaps, a to-do service over PostgreSQL, two refusals |
| `b01`–`b15` | the edges: `where` met, twice, through a generic; `try_map` failing first, last, never, stopped; `and_then` both ways; tuple assignment right and wrong; `Error(...)` wanted everywhere; blocks called once, per branch, in a loop; csv's corners; arrays empty, with NULLs, nested; times before 1970; transactions three deep |
| `c01`–`c06` | whole programs of several modules: a customer-dedup service in the shape of `examples/mdm/`, an inventory with orders as transactions inside one, an audit log in milliseconds, a CSV export read back, a ledger library with its tests, a command-line importer |

## The numbers

| | round twenty-seven | round twenty-eight |
|---|---|---|
| guesses | 55 | **52** (A 13, B 26, C 13) |
| meant to run or test, right on the first run | 23 of 25 | **20 of 23** |
| refused as predicted | 5 of 5 | **5 of 7**, word for word |
| rustc leak | 0 | **0** |
| wrong output | 0 | 0 |

Two programs that the compare first marked wrong were right:

- **c05** was recorded from inside its folder, though its header says to
  run it from the repository root.
- **b13** prints a message that it also expects on standard error, and the
  compare took one for the other.

Every program that touched PostgreSQL, the six whole programs among them,
printed what its author worked out by hand. The worked-out results include
COPY's arrays, savepoints three deep, and times before 1970.

## What the programs found

1. **`and_then` on a `T?`, with `?` in its block and a plain value at its
   end, was refused** (b06): ``the block of `and_then` gives a `Str` ``. A
   block that uses `?` on an optional gives an optional now, its plain value
   the implied `Some`, as `try_map`'s and a result's `and_then`'s already
   did.
2. **`Error("...")` was not everywhere a `T or Error` is wanted** (b10):
   - an item of a list literal, `[1, Error("two")]`, was refused;
   - an argument to a generic function, `pick(Error("a"), 7)`, reached
     rustc;
   - so did a plain value bound to a typed name, `count: Int or Error = 3`.

   Each is wrapped as it would be on its own now.
3. **A generic function's unmet bound named the wrong fix** (b03):
   ``extend Float? with Show``, where the `extend T? ... where T: Show` is
   what is not met. It names that bound now, as a method call already did.
4. **`csv.write` lost a row of one empty field** (B's notes): written as a
   blank line, read back as no row, where `csv.md` promises a round trip.
   It is written `""` now.
5. **csv's errors counted rows two ways** (B and C's notes): a ragged row by
   its row number, the rest by line. A field over two lines made them
   differ. Every error names a line now.
6. **A transaction inside another, undone for a failed statement, said
   `` `COMMIT`: ``** (B's notes), though only a savepoint was involved. Each
   says which it was now: ``a statement in the transaction inside failed,
   so that part was undone``.

## What the docs now say

- `io.md`: a relative path starts from the folder the program was run in
  (A, C: no page said how a program finds a file kept beside it).
- `methods.md`:
  - a tuple has no methods of its own, but an `extend` may give it some (B:
    two pages disagreed);
  - `r.ok?` is the method `ok?`, and `(r.ok)?` is `?` on `r.ok` (a04, which
    wrote the first meaning the second).
- `csv.md`: errors by line, and the round trip of an empty field.
- `postgres.md`: the two messages of a transaction undone.

## Left

- **a09: `?` inside `map`'s block.** Its caret is at the start of the
  expression, not at the `?`, and its help speaks of blocks in general.
  The reviewer's guess was better: that `map`'s block gives a plain value,
  and `try_map` is for one that may fail.
- **Nested arrays** — a `[[Int]]` parameter, a 2-D array column — are not
  sent or read. Each says so, as b14 predicted.
- `stability.md` opens with "Lume is at 1.3" beside the `csv` preview "since
  1.4" (A, B, C). Release 1.4.0, milestone 145, makes that true.
