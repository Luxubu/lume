# What porting a slice of Verity found

Milestone 136 wrote this program to try the `postgres` preview on real
work before 1.3 settles it. The work is a slice of
[Verity](https://github.com/Luxubu/verity), a master-data service in Rust:
how it decides that two records are one person.

- **Normalizing** each field (`normalize.lume`, from `normalize.rs`).
- **Comparing** two values, exactly or fuzzily (`fuzzy.lume`, from `fuzzy.rs`):
  Levenshtein written in Lume, and double metaphone from the Rust crate
  rphonetic, which Verity uses too.
- **Filing** each record under block keys (`person.lume`), as Verity's server
  does.
- **Scoring** a pair under Verity's rules (`rules.lume`, from `score.rs` and
  `sql/reference_data.sql`).
- **Storing** the records and keys in PostgreSQL (`store.lume`), loaded with
  `COPY`, and a service that answers `POST /match`.

Verity's own unit tests for the ported functions are ported with them, case
for case, and pass.

`data/people.csv` is the first 2,000 rows of Verity's `test_10k.csv`.
Verity is under the MIT licence, copyright 2024 Master Data Management
Project.

## What it does

```text
loaded 2000 records from data/people.csv, under 4629 block keys
2000 records; 1929 pairs share a block key, of 1999000 pairs in all
    587  SOW_05_FIRST_LAST_DOB_ADDR (review)
   1342  SOW_06_FIRST_DOB_FUZZY_ADDR_CITY (review)
2000 records are 815 people
```

815 is the number of distinct people the file holds, by name and birth
date. A record sent to `POST /match` is matched as Verity matches it:

- the same person written another way (`CONOR`, `10/04/1954`, `Massachusetts`,
  `50373-0001`) matches by rule 5;
- `Connor` matches only by rule 16, the loose review rule;
- a typo in the street matches by rule 6, which compares the street fuzzily.

Loading the 2,000 records and scoring every pair takes 0.4 seconds, once the
program is built.

## In `postgres`: one shape to change before it settles

- **An optional value is not a parameter by itself.** `postgres.maybe` takes a
  `Value?`, so a record's `Str?` fields went in as
  `postgres.maybe(v.map { |s| s.sql })`, through a helper of the program's
  own, six times.

  Better would be `.sql` on any `T?` whose `T` is `Sql`, `None` as `NULL`,
  as `ToSql` is for `Option<T>` in Rust. Lume could not say that yet (see
  below). **Since milestone 139 it can**, and does: `p.first_name.sql`, and
  the helper is gone.
- **No list parameters.** The keys to look up went as a JSON array,
  `WHERE key IN (SELECT jsonb_array_elements_text($1))`. That works, and
  PostgreSQL plans it well, but a `[Str]` sent as a `text[]`, for `= ANY($1)`,
  is what a reader expects. It goes in the reference's "Not in it yet".

Everything else did what `postgres.md` says, the first time:

- `pool` with a request per task;
- `copy` of 2,000 records and 4,629 keys;
- `query_opt`, `opt_str` and a `jsonb` parameter.

## In the language

### Fixed

- **`s[i] == Some("-")`** was refused: ``== cannot combine a `Char?` and a
  `Str?` ``. A one-character literal is a `Char` where one is wanted, and now
  it is inside `Some` too, on either side of `==` and `!=`.
- **`{ |(k, v)| ... }`**, a pair taken apart as a Rust closure does it, said
  only ``expected a block parameter, found `(` ``. It now also says that a
  block takes a tuple's parts as names of their own, `{ |k, v| ... }`, which
  is what this program wanted.

### Left, each worth a decision

- **Nothing turns `[T or Error]` into `[T] or Error`.** Rust's
  `collect::<Result<Vec<_>, _>>()` does it. Here it was a loop, twice
  (**since milestone 140, `rows.try_map(from_row)`**):

  ```text
  var out: [Person] = []
  for r in rows:
    out.push(from_row(r)?)
  Ok(out)
  ```

- **An `extend` cannot put a bound on an optional's `T`.** `extend T? with
  Holder[T]` works, but a bound can only be written inside `[...]`, where
  `extend [T: Show]? with Show` means an optional *list*. So `T?` cannot be
  `ToJson` when `T` is, or `Sql`, and a `Str?` field went to JSON through a
  helper, `v.map { |s| s.to_json }.or(Json.Null)`. This needs a syntax, which
  is a choice for the language, not for this program. **Milestone 139 chose
  one**, `extend T? with ToJson where T: ToJson`, and the `json` and
  `postgres` packages use it: a `Str?` is `.to_json` and `.sql` now.
- **`T?` has `map` but no `and_then`.** A key from two optional names was a
  `match` inside a `match`. (**Milestone 140 added it.**)
- **No assignment to two names at once.** `(prev, curr) = (curr, prev)` is
  refused, since `(a, b) = ...` makes new names. Rust has allowed it since
  1.59. Levenshtein swapped its rows in three lines. (**Since milestone
  140, when every name is a `var`, the parts are assigned: one line.**)

## In Verity: for its own authors

- **Rules 15 and 16 need no birth date to match.** Each has a minimum score
  of 0.80, which is what its other four fields add up to (0.20 each). So two
  records alike in all but the birth date go to a steward. The test "another
  birth date still meets rule 16" shows it. Every other rule's minimum is
  0.95, above what is left without the birth date.
- **Most ZIPs in `test_10k.csv` are not ZIPs.** Two thirds of them (69%)
  have three or four digits: leading zeros lost somewhere. They normalize to no ZIP, and every
  rule that wants one cannot judge them. Here, 1,342 of 1,929 pairs matched
  by rule 6 only because it is the one address rule without a ZIP.
- **Block keys.** `block_keys.rs` makes eleven kinds of key. The server
  files records under three (`ingest.rs`) and says why: the others found
  only pairs the rules turn down. This port follows the server. With the
  crate's phonetic name key as well, two people whose names share a bucket
  (`ALT|MN`) were compared and, rightly, matched by no rule.
- **A key's text.** Verity separates a key's kind from its value with
  `\0`, which PostgreSQL's `text` cannot hold. This port writes `KIND:value`.

## Size

| | Verity, Rust | this port, Lume |
|---|---|---|
| `fuzzy` (bucket, Levenshtein, threshold, similarity) | 82 lines | 56 lines |
| `score_pair` and its result | 34 lines | 13 lines |

Lines of code, without comments, blank lines or tests. Verity's
`score_pair` does more: it also keeps each field's part of the score, and
checks a rule's CIL scope, which this port leaves out. `normalize` is left
out of the table: Verity writes its state table twice, by name and by code,
so the count would say more about the table than about either language.
