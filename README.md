# Lume

**Write it like Ruby. Ship it like Rust.**

Lume is a programming language for people who know Ruby or Python and need
Rust's speed, mostly for backend services. You write indentation, blocks
and types that are worked out for you; Lume compiles that to Rust, and
`rustc` makes a native binary. There is no garbage collector and no
interpreter, you never write `&`, `.clone()` or a lifetime, and every crate
on crates.io is one `import rust.<crate>` away.

```ruby
import http
import json

struct Order:
  id: Int
  dish: Str
  table: Int

def answer(req: http.Incoming, orders: [Order]) -> http.Reply:
  match (req.method, req.path.split("/").reject(_.empty?).to_list):
    ("GET", ["orders"]) -> http.reply_json(200, orders.to_json)
    ("GET", ["orders", id]) ->
      match orders.find { |o| o.id.to_s == id }:
        Some(o) -> http.reply_json(200, o.to_json)
        None    -> http.reply(404, "no order #{id}")
    _ -> http.reply(404, "nothing at #{req.path}")

def main -> () or Error:
  orders = [Order(id: 1, dish: "soup", table: 4), Order(id: 2, dish: "pie", table: 9)]
  server = http.listen("127.0.0.1:8080")?
  puts "listening on http://#{server.address}"
  for req in server.requests:
    req.respond(answer(req, orders))?
  ()
```

```
$ lume build main.lume -o orders     # a 1 MB binary, nothing to install beside it
$ curl localhost:8080/orders/2
{"id":2,"dish":"pie","table":9}
```

*Which Lume?* This one is a compiled programming language, whose files end
in `.lume`. It is not Lume the static site generator for Deno, nor Lume the
virtual machine tool for macOS.

## Start here

```sh
./install.sh                    # builds the compiler, puts `lume` on your PATH
lume run examples/fib.lume
```

Lume compiles through Rust, so it needs a Rust toolchain
([rustup.rs](https://rustup.rs)) wherever you build. A program you build
needs nothing. There are also [ready-built compilers](docs/install.md#a-ready-built-compiler)
for Linux, macOS and Windows on each release.

Then:

- **[Coming from Ruby or Python](docs/from-ruby-or-python.md)**: what carries
  over, what is different, and the path to a service in production.
- **[A tour of Lume](docs/tour.md)**: the language in half an hour.
- **[The tutorial](docs/tutorial/README.md)**: twenty-seven lunch-sized
  chapters, from hello to a web service.
- **[The reference](docs/README.md)**: how a value prints, what `pad` fills,
  which methods a list has, the precedence table.
- **[The examples](docs/examples.md)**: 7,000 lines of working programs, in a
  reading order.
- **[Installing](docs/install.md)**, and what each command does.
- **[Changes](CHANGELOG.md)**: what each release holds; 1.12.0 is the latest.
- **[What is settled](docs/stability.md)**: the parts you can build on,
  what the promise does not cover, and how a settled part is allowed to
  change.
- **[Security](SECURITY.md)**: how to report a vulnerability, how soon it
  is answered, and which releases get fixes.
- **[Lume on macOS, for a real app](docs/macos.md)**: from nothing
  installed to a service built for release and run by `launchd`.

Every example in the documentation is compiled, run, and checked against the
output it claims, by `tests/docs.sh`. An answer that stops being true fails
the build.

## Why Lume, and not…

**Rust itself.** Lume gives you Rust's results: its speed, its memory without
a collector, its crates, its deployment. You don't pay for them in ownership,
borrowing and lifetimes, which Lume works out for you. If you already enjoy
writing Rust, keep writing Rust. Lume's output is plain Rust you can read,
and a `rust:` block takes Rust written by hand where you need it.

**Crystal**, the closest relative: Ruby-like and compiled. Crystal has a
garbage collector, its own runtime and its own library ecosystem. Lume has no
collector and no runtime, and uses Rust's ecosystem directly. A failure is a
value (`T or Error`) rather than an exception, and a missing value is a `T?`
rather than a `nil` that can turn up anywhere.

**Go**: a fast compiler, a mature ecosystem and a simple language. Lume reads
closer to Ruby and Python, has no `nil` and no collector's pauses, and
checks more before a program runs: every case of an `enum` matched, and every
failure handled or handed on.

**Ruby or Python with a Rust extension**: two languages, a boundary between
them, and the slow part is still the part you didn't rewrite. A Lume program
is one language, fast all the way through.

**What you give up**, said plainly in
[Coming from Ruby or Python](docs/from-ruby-or-python.md#what-you-give-up):
a compile step, a Rust toolchain where you build, a small ecosystem of Lume
packages (the crates make up for most of it), and a young language that is
largely one person's work.

## What it is

Lume is a compiled language. Indentation makes blocks, types are inferred and
written where they help, and there is no garbage collector and no runtime.
Ownership is worked out at compile time, and the output is a native binary.
`fib(35)` runs in about 30 ms; the same program takes about 1 s in Python
and 1.4 s in Ruby.

```ruby
struct Record:
  name: Str
  zip: Str

def main:
  rows = [Record(name: "Ada", zip: "90210"), Record(name: "Bo", zip: "10001")]
  by_zip = rows.group_by { |r| r.zip }
  for zip, people in by_zip:
    puts "#{zip}: #{people.map(_.name).join(", ")}"
```

It is sound in a way that is meant to be load-bearing: twenty-eight review rounds,
each by reviewers who had never seen the compiler, wrote programs from the docs
alone and predicted their output by hand, and every problem they found was
fixed — the 910 programs they left behind are run on every change and must
print what they print today. What Lume refuses, it refuses with a message that
names the fix — `examples/errors/` is 459 programs kept around to prove it.

**Where it is.** Version 1.12. The language, the collections, files and
folders, running programs and talking to them as they run, tasks and async
sequences, tests, packages and the commands are settled, and so are the
`http` package, making requests, answering them, cookies and uploads, the
`postgres` package, for PostgreSQL, the `csv` and `crypto` packages, JSON
from a type's fields, Rust crates through `import rust.<crate>`, and what
`lume lsp` and `lume check --json` give editors and tools:
[docs/stability.md](docs/stability.md) promises that a working program does
not break without a warning release first, across every 1.x release. The
`log` package is settled since 1.8. Previews, whose shape may still change
in a 1.x release, each change listed: server-sent events, PostgreSQL's
`LISTEN` and `NOTIFY`, `Held` for a package's own Rust, signed values and
answering another origin. The VS Code extension, a tool
beside the language, and a `rust:` block of Rust written by hand are
outside the promise. Packages depend on one another by path
or by git, through `lume.toml`; there is no package registry. Rust crates
are most of what a young standard library would otherwise be for.

[HISTORY.md](HISTORY.md) is the record of how it got here, milestone by
milestone, with what each step found.

## Speed

"As fast as Rust" is a claim, so it is measured. Each benchmark is a Lume
program and the Rust a person would have written for the same job, timing the
work itself rather than the process start or the file read.

| benchmark | Lume | Rust | |
| --- | --- | --- | --- |
| generic helpers taking blocks, ten rounds over 2M ints | 36 ms | 36 ms | 100% |
| 4M interface values, dispatched in a loop, ten rounds | 59 ms | 59 ms | 100% |
| counting a million words into a `{Str: Int}` | 15 ms | 14 ms | 107% |
| building 200k lines with interpolation and `join` | 11 ms | 11 ms | 100% |
| printing 200k lines | 91 ms | 91 ms | 100% |

(`tests/bench.sh`, best of five, `lume build` against `rustc -O`, measured at
milestone 64.)

One is above parity. Word count is a deliberate trade: Lume's map keeps
insertion order, which Rust's `HashMap` does not, so a lookup reads a
key-to-position index and then the ordered entries. That is one hash and one
compare, the same as Rust's, plus one indirection.

Overflow checks follow Rust. `lume run` and `lume test` stop the program
when an `Int` overflows, as a debug build does. `lume build` leaves the
checks out, as `cargo build --release` does, unless it is given `--checked`.
Until milestone 64 Lume kept them in every build, and the benchmark of
generic helpers taking blocks, which is almost nothing but arithmetic, read
115% because of them; built the way Rust builds, it reads 100%.

```sh
tests/bench.sh            # build both sides, best of five, compare to bench/BASELINE
tests/bench.sh --update   # accept the current ratios as the new budget
```

The guard is the *ratio*, not the millisecond count, so it says the same
thing on a slower machine; a benchmark fails when it is more than 25% over
its number in `bench/BASELINE`. `bench/gen.py` makes the inputs, so nothing
large is checked in.

Two things worth knowing when you measure your own program:

- **Benchmark what `lume build` produces, not what `lume run` does.**
  `lume run` builds your program at `opt-level = 1` on top of fully
  optimised dependencies, which is what makes edit-and-run take 0.2 s.
  `lume build` is the real thing. On word count the difference is 11 ms
  against 9 ms.
- **Overflow still stops the program in a built binary.** That is milestone
  15's rule and it is not traded away for speed.


## Tests

```sh
tests/run.sh      # every example's output and every error message, diffed
tests/docs.sh     # every example in docs/, run and checked against its claims
tests/bench.sh    # the benchmarks, against their budget
```

The suite also runs `lume test` on `examples/tests/`, `lume fmt` on
`examples/fmt/`, checks that formatting every example is idempotent and leaves
the generated Rust unchanged, and runs the review corpora (programs written by
independent reviewers who did not know the compiler).
Every review program is checked against the output it gives today, and
none may leak a rustc error. Each round has a `REPORT.md` beside its programs.
And `tools/lumegen` writes programs at random, from a seed, with what each
must print: the suite runs one seed, and a nightly job a new one, on the
newest rustc and the oldest Lume supports (1.95).

Tests in a Lume file:

```ruby
test "parse_user reads a valid line":
  u = parse_user("Ana, 31")!
  assert u.age == 31
```

```
$ lume test examples/tests/parse.lume
test parse_user reads a valid line ... ok
test this one fails on purpose ... FAILED
    parse.lume:37: assert u.age == 41
      left:  40
      right: 41

5 tests: 4 passed, 1 failed
```

Ownership: `Int`/`Float`/`Bool` pass by value; `Str`, lists, maps and structs
are passed by reference and copied only where an owned value is needed. Since
milestone 16 that decision is an analysis, not a guess: when a value is given
away (stored in a list, bound to another name, returned) the compiler copies
it if the name is used again later in the function, or inside a loop or block
that will run again, and moves it if not. `us = [u]; puts u` works, and `kept
= big` with no later use of `big` costs nothing. The programmer writes
mutability, never ownership: `var self` on a method that changes fields, `var
xs: [Int]` on a parameter changed in place, `for var a in xs` to change the
items of a list, and `xs[i].method(...)` / `xs[i].field = v` to reach one
item (a bare `xs[i]` as a value is a `T?`, since the position may be out of
range; the method and field forms reach the item directly and stop the
program if it is missing). A recursive `enum Tree: Leaf / Node(left: Tree, ...)` works as written;
the `Box` Rust needs is emitted for you (a nested pattern on such a field is
an error that says to `match` the field in the arm). Milestone 7
measured zero ownership syntax across 202 lines of ported programs
(`examples/port/`), so the memory policy is settled: Rust-faithful inferred
ownership, no reference-counting fallback. Milestone 12 measured the last
case, values shared between threads: 5 `shared` words in 97 lines of async
code, all of them at the declaration of the shared thing (`shared var
store`), none at its uses. That is the one ownership word in Lume.

Speed: computation runs at Rust speed (`fib(35)`: 27 ms from `lume build`,
56 ms with overflow checks on as under `lume run`; Python 1.04 s). Division
by zero and an out-of-range position stop the program with a Lume message
and the line it stopped on, in every build, and so does overflow under `lume
run`, `lume test` and `lume build --checked` (`error: Int overflow in `+``),
never with a Rust trace unless `LUME_BACKTRACE=1` is set.
String-and-map code is within 20% of hand-written Rust after milestone 8
(word count over 360k words: hand-written Rust 19 ms, Lume 23 ms, Python
79 ms). What made the difference: `split`/`lines` are lazy and yield string
slices, `m[k] = m[k].or(0) + 1` compiles to one entry lookup, a key that is
not used afterwards is moved rather than cloned, and `{K: V}` is an
insertion-ordered hash map (Ruby's order, hash speed) written in the prelude.
Parsing, after milestone 19: `examples/json/json.lume` parses 867 KB of JSON
in 13 ms and prints it in 21 ms, against 10 ms and 16 ms for the same
algorithm written by hand in Rust, and 135 ms / 76 ms for the same algorithm
in Python. Before `Char` existed the Lume version took 100 ms, because
`s.chars` was a list of one-character heap strings — `examples/json/bench.sh`
reproduces all of it, including a Rust build with that handicap put back.


## Layout

```
compiler/src/lexer.rs    tokens, INDENT/DEDENT, string interpolation
compiler/src/parser.rs   hand-written recursive descent; all syntax errors
compiler/src/ast.rs      the tree
compiler/src/codegen.rs  Rust emission plus name/mutability checks
compiler/src/error.rs    error rendering (line, caret, help)
compiler/src/loader.rs   resolves imports to files, orders modules, rejects cycles
compiler/src/fmt.rs      lume fmt: prints the tree back out, with comments and blank lines
compiler/src/bridge.rs   crate signatures: rustdoc JSON -> Lume types and conversions
compiler/src/main.rs     the CLI
examples/                programs that must keep compiling
examples/port/           the design doc's sample programs and the graph program; app_async.lume is sample 3 on threads
examples/async.lume      async/await, spawn, Task[T], shared var
examples/ownership.lume  copy or move by analysis, a recursive enum, for var, xs[i].method
examples/patterns.lume   `|` alternatives and what the exhaustiveness check catches
examples/sets.lume       sets, set algebra, struct keys, character slicing
examples/collections.lume  a word index in a map of sets, tuple destructuring, interface defaults
examples/chars.lume      Char: roman numerals, an expression evaluator, character tables
examples/json/           a JSON parser, printer and query tool (350 lines) with its own tests,
                         plus the same algorithm in Rust and Python and a benchmark script
examples/mini/           a small language in four modules: lexer, parser, evaluator, driver,
                         with the same interpreter in Python beside it
examples/site/           a static site generator: Markdown in, an HTML tree out, incremental
examples/stdlib.lume     the built-in methods, one line each
examples/crate.lume      regex through the bridge: types, iterators, errors, a rust: block
examples/crates.lume     hex and urlencoding, with nothing written for them
examples/modules/        a three-file program: app.lume imports users/model and users/store
examples/interfaces.lume interfaces, extend, operator methods
examples/generics.lume   generic functions, structs and enums; Ordered, Hashable, interface bounds
examples/blocks_of_your_own.lume  functions that take behaviour: each, map, keep, fold, retry, time_it
examples/generic_interfaces.lume  interfaces with type parameters: bounds, defaults, values, extend
examples/generic_extend.lume      generic `extend`: lists, sets, maps and your own generic type under one interface
examples/travel/                  a library that ships its conformances, and a consumer that writes no `extend`
examples/shipping/                `pub import`: a library passes its own dependency on to its consumers
examples/printing.lume            how every kind of value prints, as a runnable table
examples/match/          a concurrent record matcher: block, fan out across tasks,
                         collect, report — and FINDINGS.md, what writing it exposed
examples/lib/            a library written in Lume: seq (generic helpers), table (typed CSV),
                         a report program that uses both, and what writing it exposed
bench/                   five benchmarks, each with the Rust a person would have written
                         beside it; gen.py makes the inputs, BASELINE holds the budget
docs/                    the manual: a tour, a reference, and the questions
                         six review rounds could not answer (QUESTIONS.md)
install.sh               builds the compiler and puts `lume` on your PATH
examples/tests/          files with `test` blocks; expected `lume test` output
examples/fmt/            badly spaced input; expected `lume fmt` output
examples/errors/         programs that must keep failing, with good messages
```

## Licence

Lume is free to use, change and share, under either of

- the [Apache License, Version 2.0](LICENSE-APACHE), or
- the [MIT licence](LICENSE-MIT),

at your choice, as Rust itself is. Unless you say otherwise, anything you
send to be included in Lume is offered under the same two licences, with no
other terms.
