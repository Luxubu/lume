# Milestone 137 review corpus — REPORT (twenty-seventh review round)

This round tested milestones 133–136 on the way to 1.3. The main subject was
the `postgres` preview:

- connecting, and a pool of connections;
- parameters and the types they go to;
- rows, `NULL`, transactions and `copy`;
- what each says when it fails;
- `examples/mdm/`, which is built on it.

It also tested a one-character literal inside `Some` against a `Char?`, and
the macOS guide. Three reviewers wrote thirty programs from `docs/`,
`examples/` and `packages/` alone, with nothing run and no database
touched. The brief is in `BRIEF.md`. No page changed until all three were
done.

The twenty-one programs that use `postgres` each work in a schema of their
own. They run through `tests/pg_corpus.sh`, against the server
`LUME_PG_URL` names, as `examples/postgres_demo/` does, and say they
skipped where there is none.

| set | reviewer aimed at |
|---|---|
| `a01`–`a09` | everyday code: a store with `NULL`s, transactions kept and undone, a bulk `copy`, JSON columns, uuid/numeric/time, a service over a pool, two refusals a newcomer meets, `s[i] == Some("x")` |
| `b01`–`b15` | the edges: each kind of parameter refused, counts and row numbers, every wrong read, numerics, uuids and times, transactions undone four ways, a closed `Db`, `copy`'s escapes and bad rows, a pool shared by forty tasks, no server, a stop, and three refusals |
| `c01`–`c06` | whole programs of several modules: a booking service, a double-entry ledger, a CSV importer with reports, a job queue worked by four tasks, a search ported from `examples/mdm/`, and a money library with its tests |

## The numbers

| | round twenty-six | round twenty-seven |
|---|---|---|
| guesses | 34 | **55** (A 21, B 27, C 7) |
| meant to run or test, right on the first run | 22 of 23 | **23 of 25** |
| refused as predicted | 5 of 7 | **5 of 5**, word for word |
| rustc leak | 1 | **0** |
| wrong output | 0 | 0 |

There are more guesses because a database brings words no page can give.
Most of them were the server's own words, for a duplicate key, a CHECK or
an aborted transaction. The reviewers counted each as a guess, as the brief
asked, and most were right.

Of the two that missed:

- **b11 was right, and the brief was wrong.** The brief said a warning
  inside a folder names `main.lume:32:71`. `lume run` names the file from
  the repository root, `corpus/m137/b11_stop_query_one/main.lume:32:71`,
  as `examples/errors/packages/` shows.
- **c05 named a field `shared`.** That is a keyword, so it was refused (see 1
  below). With the field renamed, every line of its output was as predicted.

## What the programs found

Every finding in the package was found by reading it. The reviewers worked
out from `packages/postgres/lib.lume` what it would do, and said where that
was not what `postgres.md` promises. They were right each time.

1. **A field cannot be named with a keyword** (c05). `names.md` said
   keywords cannot name "a variable, a parameter or a function"; it says
   "a field" too now.
2. **A transaction whose block went on past a failed statement was given
   back `Ok`** (b06), though the server had undone all of it. It is undone
   and an `Error` now:
   `` `COMMIT`: a statement in it failed, so all of it was undone ``.
3. **`copy` or `transaction` on a transaction's `tx` committed the outer
   transaction early** (C's notes). Each ran its own `BEGIN` and
   `COMMIT` on the connection the transaction held. They are savepoints now:
   kept or undone on their own, and kept for good only with the outer one.
4. **The password was shown in two of the URL's forms** (b10): in the
   `key=value` form, and in a `?password=`. A password holding an `@` was
   cut at the first one. Each form is `***` now.
5. **`int` refused a whole `numeric` with a fraction of zeros** (a05, b04):
   `5.00`, where the page says "if it is whole". It is `5` now.
6. **Wording** (b01, b02, b05):
   - "it has 1 parameters" is now "1 parameter";
   - "too big" was said of a value too small too; both now "do not fit";
   - "a `interval`" is now "of type `interval`".

## What the docs now say

- `postgres.md`:
  - each of the above;
  - `copy` takes what PostgreSQL's text does, looser than a parameter
    (`"12"` into an `int`, a uuid in braces) (B);
  - inside a transaction, use `tx`: on `connect`'s one connection, a
    statement on the outer `Db` waits for ever (A, B);
  - the one-line form that hands `tx` to a function (A, C).
- `strings.md`: `Some("-")` on either side, `!=`, and what is still two
  kinds (B).
- `testing.md`: a module's own imports' tests run before its own (C).
- `names.md`: a field, as 1.

## Left

- `stability.md` opens with "Lume is at 1.2" beside the `postgres` preview
  "since 1.3" (C). Release 1.3.0, milestone 138, makes that true.
- No example copies a `date` or a `numeric` (C). `c03` now does, and its
  output is as predicted.
- `postgres_demo` cuts a refused `copy`'s message at `", line"` (C). The
  server's words go on with where in the load it stopped. The page shows
  only how a message starts, which is what it promises.
