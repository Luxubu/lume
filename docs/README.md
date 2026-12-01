# Lume documentation

**New here?** [Install it](install.md), then take [the tour](tour.md) —
half an hour — or learn it properly, a chapter at a time, with
[*Lume, a Lunch at a Time*](tutorial/README.md). Coming from Ruby or
Python? [This page](from-ruby-or-python.md) says what carries over.

Every example in these pages is compiled, run, and checked against the output
it claims by `tests/docs.sh`. If an answer here is wrong, the build fails.

## Reference

| | |
|---|---|
| [Printing and laying things out](reference/printing.md) | how every value prints, `pad`, `join`, blank lines |
| [Lists, maps and sets](reference/collections.md) | lazy chains, `.to_list`, ordering; the methods are in [every method](reference/methods.md) |
| [Every method, by type](reference/methods.md) | what each type has, what it takes and gives, which work on a chain |
| [Numbers](reference/numbers.md) | `Int` and `Float`, division and `%`, rounding, how floats print and sort |
| [Strings](reference/strings.md) | characters vs bytes, `Char`, slicing, `split` |
| [Names](reference/names.md) | the keywords, which words are reserved, capitals, binding a name again |
| [Operators and precedence](reference/operators.md) | the precedence table, `and`/`or`, arithmetic, `\|>` |
| [Control flow](reference/control-flow.md) | `if` as an expression, `for`, `while`, `next`, `break` |
| [Patterns](reference/patterns.md) | everything `match` can take apart: lists, tuples, nesting, guards, `\|` |
| [Functions and blocks](reference/functions-and-blocks.md) | the three block forms, `_`, blocks of your own |
| [Structs and enums](reference/structs-and-enums.md) | fields, `var self`, variants, `match` |
| [Absence and failure](reference/errors.md) | `T?`, `T or Error`, `?`, and the failures you cannot drop |
| [Interfaces](reference/interfaces.md) | structural conformance, defaults, `extend` |
| [Generics](reference/generics.md) | type parameters, bounds, generic `extend` |
| [Modules](reference/modules.md) | `import` paths and forms, `pub`, constants, `pub import`, where `extend` reaches |
| [Packages](reference/packages.md) | `lume.toml`, `lib.lume`, importing another package, the orphan rule, `[rust]`, git and `lume.lock` |
| [Tests](reference/testing.md) | `test` and `assert`, what a failure says, `lume test` by name, `async test` |
| [Concurrency](reference/concurrency.md) | `async def`, `spawn:`, `await`, `shared var`, what a lock covers |
| [HTTP](reference/http.md) | the `http` package: get, post, send; a 404 is a response, a lost connection an `Error` |
| [PostgreSQL](reference/postgres.md) | the `postgres` package: connections and a pool, statements, rows read by column name, transactions, `COPY` |
| [Rust crates](reference/crates.md) | `import rust.x`, what the bridge maps, builders that use their value up, `rust:` blocks |
| [Crypto](reference/crypto.md) | the `crypto` package: passwords, hashes, random tokens, signed values |
| [Log](reference/log.md) | the `log` package: levels, fields, and JSON lines, to standard error |
| [CSV](reference/csv.md) | the `csv` package: reading a header and rows, and writing them back |
| [JSON](reference/json.md) | the `json` package: parsing, reading, decoding into your types, writing |
| [Input and output](reference/io.md) | `File`, `Dir`, `Path`, `Env`, `Time`, `Process`: every function, and what a failure looks like |

## Guides

- [Coming from Ruby or Python](from-ruby-or-python.md) — what carries over,
  what is different, and the path to a service in production.
- [The tour](tour.md) — the language in half an hour.
- [The examples](examples.md) — 7,000 lines of working programs, in a reading
  order.
- [Installing](install.md) — and the commands.
- [Lume on macOS, for a real app](macos.md) — a project from `lume new` to a
  release binary run by `launchd`.
- [What is settled](stability.md) — what you can build on, what is a
  preview, and how a settled part is allowed to change.

## About these docs

[QUESTIONS.md](QUESTIONS.md) is where this came from: eighteen independent
reviewers wrote Lume programs across six rounds, from the README alone, and
recorded every question they had to guess the answer to. There were 210 of
them. That list is the table of contents, and the reason each page leads with
the question rather than the feature.

Writing these pages found four places where the compiler accepted a program
and then produced Rust that did not compile. Documentation you run is a test
suite.
