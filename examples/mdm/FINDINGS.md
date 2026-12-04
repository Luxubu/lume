# What porting a slice of Verity found

Milestone 136 wrote this program to try the `postgres` preview on real
work before 1.3 settles it. The work is a slice of Verity, a master-data
service in Rust: how it decides that two records are one person.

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

`data/people.csv` is the first 2,000 rows of Verity's `test_10k.csv`, its
made-up emails moved to the domains kept for examples (`example.com`,
`.net` and `.org`). Verity is under the MIT licence, copyright 2024 Master
Data Management Project.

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
  (**Since milestone 142, `keys.sql` is a `text[]`, and the query is
  `key = ANY($1)`.**)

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

## Milestone 143: the rest of a service

Milestone 143 grew the slice into a service a steward could use:

- **SSNs**, hashed as Verity hashes them (SHA-256 of a salt and the nine
  digits, through a `rust:` block over the crate sha2), and Verity's own
  SSN tests ported;
- **rules 1–3**, the ones an SSN anchors, which merge with no steward;
- **master records**, kept in PostgreSQL: the pairs a rule may merge are
  joined (`cluster.lume`), and each master shows what most of its records
  say;
- **a steward's queue**: the pairs a rule finds alike but may not merge,
  decided with `POST /reviews/<id>`, a merge done in one transaction;
- **a record at a time**, `POST /records`, scored against what it shares a
  key with, merged or made a master of its own;
- **a web page**, `web/index.html`, served at `/`: find a person, see their
  master and its records, and decide what waits.

Verity's file has only the last four digits of an SSN. `data/people.csv` is
`data/source.csv` with an SSN made up for each person, and some faults as
sources have them: `fixture.lume` says how.

### What it does

```text
loaded 2000 records, under 6549 block keys
1929 pairs share a key, of 1999000 pairs in all:
   1583  SOW_01_FIRST_LAST_DOB_SSN (merge)
     32  SOW_03_FUZZY_FIRST_DOB_SSN (merge)
     75  SOW_05_FIRST_LAST_DOB_ADDR (review)
    165  SOW_06_FIRST_DOB_FUZZY_ADDR_CITY (review)
     21  SOW_16_REVIEW_LOOSE_FIRST_DOB_ADDR (review)
     53  no rule met
2000 records are 964 master records; 126 pairs wait for a steward
```

Against the truth the fixture knows: no master holds two people, and 148 of
the 815 people are split over more than one master. Those are records with
no SSN or a mistyped one, which only a steward may join, and a few with a
first name too short for rule 3 to forgive (below). A release build is a
5.5 MB binary, and loads, scores and joins the 2,000 records in 0.65
seconds.

### Fixed on the way

- **A `?` in `or_error`'s message** reached rustc: the message is worked out
  in a closure, where `?` has nowhere to go. A message that uses `?` is
  worked out first now.
- **`find` on a text's `lines`** reached rustc.
- **`Error("...")` where a `T or Error` is wanted** — an argument, a typed
  binding — was refused, though a function may give it. It is the failure
  now, as a plain value is `Ok`. And a plain value passed for a non-`Copy`
  `T or Error` or `T?` parameter reached rustc.
- **Two versions of one crate in a build** — this program's sha2 0.10, and
  the one `postgres`'s crates use — stopped the bridge from reading the
  program's: Cargo found the name ambiguous. The version the program asks
  for is read.

`examples/found_by_mdm.lume` keeps the first three.

### For Verity

- **Rule 3 forgives a typo only in a long name.** Its first name weighs 0.34
  of a 0.95 minimum, so the name's similarity must be 0.86 or more: one
  letter wrong in seven. "Jon" for "John" is 0.75, and goes to a steward by
  the address, if the address can; with no ZIP, rule 16 cannot judge it, and
  the pair is left apart. Here 53 pairs met no rule, most of them so.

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
