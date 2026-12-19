# Changes

## Unreleased

Milestone 202: a name given away in what a `match` looks at, then read by
an arm.

- **Fixed:** a name given away in what a `match` looks at, and read again
  by an arm or its guard: `match (if c: s else: t).to_int:`, with an arm
  that reads `t`. What is matched is worked out before any arm runs, but
  the arms were not counted as reading what it gave away, so the `else`
  gave `t` away without a copy, and Lume said the Rust it made did not
  compile. So did a struct made there from the name, a list sorted there,
  a field of a struct given away there, and an optional's `.or` as what is
  matched. Each is copied now, as it was when the `if` was worked out on a
  line before the `match`. Found while writing `verity-lume`.
  `corpus/m202/a01_given_away_in_what_is_matched`. (In 1.12.0.)
- **Fixed:** a field of a struct given away in a branch inside a call, and
  read again by an argument after it: `Pair(a: if c: p.name else: "none",
  b: p.name)`. The arguments still to come were counted where the field
  was written in the statement itself, but not in a branch of an `if` in
  it. The field is copied now when the rest of the statement reads it, or
  the struct whole; another field of it is still read after the move.
  `corpus/m202/a02_field_given_away_in_an_argument`. (In 1.12.0.)
- **Changed:** a generator used up, or a task awaited, in what a `match`
  looks at, and read again by an arm, which Lume accepted and rustc then
  refused: `lume check` now refuses it at the line, as it does one used up
  on the line before the `match`. A name an arm's pattern makes is the
  arm's own: a task awaited there with an arm `t -> ...` builds as before.
  `examples/errors/generator_used_up_in_match.lume` and
  `task_awaited_in_match.lume`; `corpus/m202/a03_matched_by_its_own_name`.
  (In 1.12.0.)

Milestone 203: a name given away in a branch of an `if`, then read by
another part of its statement.

- **Fixed:** a name given away in a branch of an `if` that is one part of
  a statement, and read by a part worked out after it:
  `(if c: t else: "x", t)`. A branch counted the lines after its
  statement, but not the rest of the statement it is in, so it gave `t`
  away without a copy, and Lume said the Rust it made did not compile. The
  same came of a field, `(if c: w.s else: "x", w.s)`, and of a name read
  by the right side of `==`, `or` or `+`, as in
  `(if c: xs else: []) + xs`; by a map's later value; by a method's
  arguments, or its block, after what it is called on; by a call's later
  arguments, in the order its function takes them; by a string's later
  part; by the `where` or the body of a `for` after what it walks; and by
  the body of a `while` after its condition, or by the condition itself
  the next time round. Each branch copies the name now, as it did when the
  `if` was worked out on a line before. A block names its own items, as a
  loop does, wherever it is in the statement:
  `(if c: [t] else: []).map { |t| t + "!" }` reads its own `t`, and the
  branch still gives the other away.
  `corpus/m203/a01_read_by_a_later_part` and `a02_held_or_walked_again`;
  `a03_read_before_or_its_own` holds statements that built before, with
  the same Rust. (In 1.12.0.)
- **Fixed:** a name given away in such a branch while an earlier part of
  the statement holds it lent, until the whole is worked out: what `==`
  or `<` compares, `t == (if c: t else: "x")`; every piece text's `+`
  joins; what a method is called on, `t.starts_with?(if c: t else: "x")`;
  a list read at a place; a string's earlier parts; an argument a
  function or a method is lent, `joined(t, if c: t else: "x")`, an
  interface's default and a method from an `extend` too; and the value a
  type's own operator is called on, `p + (if c: p else: q)`, or
  `m > (if c: m else: n)` with the `<` a type writes. rustc said the name
  was given away while lent; the branch copies it now.
  `corpus/m203/a02_held_or_walked_again` and
  `a04_held_by_an_operator_or_interface`. (In 1.12.0.)

Milestone 204: a name called `key`, read by what `sort_by`, `min_by` or
`max_by` walks.

- **Fixed:** a name of the program's own called `key` — a parameter, a
  variable — read in what `sort_by`, `min_by` or `max_by` is called on:
  `choices.filter { |c| c.value_key == key }.max_by { |c| c.made_ms }`.
  The Rust held the block in a name of its own, `key`, before it worked
  out the list, so the filter read the block, not the program's `key`, and
  Lume said the Rust it made did not compile. The block is held as
  `lume_key` now, as the other methods with a block already held theirs.
  Found while writing `verity-lume`. `corpus/m204/a01_named_key`. (In
  1.12.0.) The Rust of every program that calls one of the three changes
  by those names alone: `key`, `kv`, `x`, `a` and `b` there are
  `lume_key`, `lume_kv`, `lume_x`, `lume_a` and `lume_b`, and nothing else
  differs.

Milestone 205: a method asked of a task.

- **Changed:** any method or field asked of a task, `t.cancel` or
  `t.no_such_thing`, which Lume accepted and rustc then refused: `lume
  check` now refuses it at the line, as it does for a value of any other
  type, wherever the task is: in a local, taken from a list, a tuple or an
  optional, passed to a function, or given back by one. A task has no
  methods, and the help says what it has instead: `await`, and
  `next_done` on a `var` list of tasks, which works as before. Asked for
  something of what the task gives, as in `t.len`, it says to write
  `(await t).len`; asked to `cancel`, `abort`, `stop` or `kill`, it says
  how a task that loops can end itself. `.or`, `.or_error`, `.ok`, `.error`
  and a block given to a task were refused already, and have that help too.
  So is `.to_s` on a task in a program with a `Task` of its own, which
  reached rustc as well. `examples/errors/task_no_method.lume`,
  `task_unknown_method.lume`, `task_method_of_result.lume`,
  `task_field_of_result.lume`, `task_next_done.lume`,
  `task_takes_no_block.lume` and `own_task_to_s.lume`;
  [the reference](docs/reference/concurrency.md#a-task-has-no-methods).
  (In 1.12.0.)

Milestone 206: four more programs with nothing, or a task, where neither
goes, and `next_done` on a list that is lent.

- **Fixed:** `next_done` on a `var` parameter of an `async def`, `async def
  drain(var jobs: [Task[Int]])` with `await jobs.next_done` in it, and on
  the item of a `for var`. The Rust took a `&mut` of a name that was one
  already, and Lume said the Rust it made did not compile.
  `corpus/m206/a01_next_done_lent`. (In 1.12.0.)
- **Changed:** a method or a field asked of `()`, `f().cancel` where `f`
  ends in `puts`, or `xs.push(2).len`, which Lume accepted and rustc then
  refused: `lume check` now refuses it at the line. The help names what
  gave nothing back, and says what to ask instead: the list itself, for a
  `push`. `.or`, `.or_error`, `.ok`, `.error` and a block given to a `()`
  were refused already, and have that help too.
  `examples/errors/unit_no_method.lume`, `unit_field.lume`,
  `unit_method_of_change.lume` and `unit_or.lume`. (In 1.12.0.)
- **Changed:** in a program with a `Task` of its own, what `spawn:` gives
  is refused wherever it is in any other program: printed or put in a
  string, compared, kept in a struct, an enum or a map, and, for a list of
  them, indexed, sorted, joined or copied. Each reached rustc there. The
  program's own `Task` does all of these as before.
  `examples/errors/own_task_printed.lume`, `own_tasks_compared.lume`,
  `own_tasks_in_text.lume` and `own_task_in_generic.lume`. (In 1.12.0.)
- **Changed:** a task kept in a `shared` or a `shared var` value, and
  awaited there: `shared t = spawn: 1`, then `await t`, reached rustc. So
  did `await` on another name for it, `next_done` and a `for` on a
  `shared` list of tasks, and reading one out of a `shared var`. Each is
  refused at the line now, and the help says to leave out `shared` and
  await the task first, or, for a `shared var` list, to take one out with
  `remove_at(0)` and await that. A `shared` task that is only kept, looked
  at or given another name builds as before; another name for a `shared`
  list of tasks is read as the first is now, which changes its Rust and
  not what it does.
  `examples/errors/task_shared_await.lume`, `task_shared_other_name.lume`,
  `task_shared_typed.lume`, `tasks_shared_var_await.lume`,
  `tasks_shared_var_copied.lume`, `tasks_shared_walked.lume`,
  `tasks_shared_next_done.lume` and `tasks_shared_next_done_readonly.lume`;
  [the reference](docs/reference/concurrency.md#await-takes-the-task).
  (In 1.12.0.)
- **Changed:** `extend Task[Int] with Stop:`, which reached rustc whether
  or not its methods were called, is refused at the `extend`, as is one of
  a list, an optional or a tuple that holds tasks, and a method an `extend
  [T]` gives, asked of a list of tasks. The message for a task passed
  where an interface is wanted no longer says to write such an `extend`.
  The help gives the function to write in its place.
  `examples/errors/task_extended.lume`, `tasks_extended.lume`,
  `tasks_generic_extend.lume` and `task_as_interface.lume`. (In 1.12.0.)

`corpus/m206/a02_still_builds` holds programs beside these that built
before, and do still.

Milestone 207: a program pinned to an older `json` package.

- **Fixed:** a program whose `lume.toml` takes the `json` package of a
  release before 1.6.0 compiles again. Lume 1.6.0 to 1.12.0 made a
  `from_json` from the fields of each type in it, over readers that package
  does not have, and refused the program for code nobody wrote: "module
  `json` has no `int_at`", at a line with nothing of the sort on it. A
  program that takes only `http` had the same, as `http` brings the `json`
  of its own release. A method is made now only when the package in use has
  what it calls, and is still made where it has: a type keeps its `to_json`
  with the package of 1.2.1, unless a field of it is a `T?`, which 1.4.0
  was the first to write, or a `{Str: T}`, 1.6.0.
  `corpus/m207/a01_old_json`.
- **Changed:** `from_json` or `to_json` called on a type that has none
  because the program's `json` is too old says that, and what to change in
  `lume.toml`: the tag to take, and for which packages, as one copy of
  `json` serves them all; the folder it is in, when it is taken by path; or
  the package it comes with, when another asks for it.
  `examples/errors/packages/json_too_old`; `tests/git_packages.sh`.
- **Changed:** three messages say why a type has no `to_json` or
  `from_json` where they did not: `from_json` called on an enum, which said
  the enum has no such variant; `to_json` called on a list or an optional of
  the type; and a `match` on what `T.from_json` gives, which said only that
  the type of the value matched could not be told. A `match` on any value
  with an error of its own gives that error now.
  `corpus/m207/b01_enum_unreadable` and `b02_list_unwritable`.

Milestone 208: `lume build -o` over an older program.

- **Fixed:** `lume build -o app` said `up to date: app` and left an older
  program in `app`, when the code as it is now had last been built under
  another name: `lume build -o other`, then `lume build -o app`. Lume
  remembered the code it last compiled, but not which file it made, and
  took any file of the name asked for to be the one. So did `lume build`
  with no name after one with a name, for `.lume/main`. A build is `up to
  date` now only when the file asked for is, to the byte, the one the last
  build made; an older program put back by hand, or one stripped or signed
  since, is built again. The first build of each program with this Lume
  compiles it once more. `tests/rebuild.sh`;
  [the commands](docs/install.md#the-commands). (In 1.12.0.)

## 1.12.0 — where a request came from, and a release that checks its promise

Three milestones after 1.11.5 (198–200). A request a server is given now
says where it came from, its `peer`: a new field in the `http` package,
and so a 1.12 rather than a 1.11.6. A release now checks its promise
with a tool, `tools/release_check.sh`, as this one was checked, and
`SECURITY.md` says how to report a vulnerability and which releases get
fixes: with 1.12 out, 1.11 gets security fixes for three months. Each
new issue gets a first look, its programs tried with the newest release.
Two of `lume check`'s helps say better what to write. No program that
built is refused, and each gets the Rust 1.11.5 gave it, to the byte.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.12.0
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain, rustc 1.95 or newer
(<https://rustup.rs>), as the compiler hands its output to `rustc`. On
Windows, run it from Git's bash. Take the packages with `tag = "v1.12.0"`;
`http`, `json`, `postgres`, `csv`, `crypto` and `log` are at 1.12.0.
`http` has `Incoming.peer`; the others are unchanged but for their
version.

### New

- A request a server is given, an `http.Incoming`, has `peer`: the
  address its connection came from, without its port, `"203.0.113.5"` or
  `"::1"`, and `""` when it is not known. An IPv4 client of a server
  listening on `[::]` is told as IPv4. Behind a proxy it is the proxy's;
  [the reference](docs/reference/http.md#behind-a-proxy) says how to read
  the client's own from the header the proxy sets, and when to believe
  it. `verity-lume` wanted it, to limit tries at signing in by where they
  come from. `corpus/m200/a01_peer`. (Milestone 200.)

### Added

- `tools/release_check.sh <last tag>` makes the checks a release made by
  hand. It builds the last release's compiler from its tag, and
  `tools/lumesame` runs both over every program in the checkout and in
  each app given with `--app`. A program the last release built must not
  be refused, and must get the same Rust, to the byte, but for the
  runtime every program carries; a program whose Rust did not build
  before may change, as a fix. It then runs each app's own tests with the
  new compiler on a clean copy of the app's last commit. (Milestone 198.)
- `SECURITY.md`: how to report a vulnerability privately, what counts as
  one, how soon it is answered, and which releases get fixes — the newest
  1.x line every fix, the one before it security fixes for three months.
  `docs/stability.md` says the same in short, and `CONTRIBUTING.md` lists
  a release's steps. (Milestone 198.)
- `.github/workflows/triage.yml` and `tools/lumetriage`. When an issue is
  opened, each ```` ```lume ```` block in it is tried with the newest
  release: does `lume check` accept it, does it build, what does it
  print. A comment says what came of each, and labels it. It runs a
  stranger's code, so the job that tries it holds no secret and a token
  that can only read, and runs each program in a container with no
  network, for ten seconds; the job that comments never runs it, and
  reads what was found as data. With the repository secret
  `ANTHROPIC_API_KEY`, Claude reads the issue and the facts and says what
  kind of issue it is — one of a fixed list, which picks the labels — and
  what is missing; its words name no one, and it never closes, assigns or
  promises. Without it, the facts alone decide. An issue form asks for the
  program in such a block, and for the report `lume build` writes when the
  fault is Lume's. (Milestone 199.)

### Changed

- Text where an `Int` is wanted is told to drop its quotes when it is
  written in the program, `ns.push("three")`, and to be parsed when it is
  not, naming what to parse: `line.trim.to_int?`, where it said
  `x.to_int?` (`examples/errors/text_where_int_wanted.lume`). (Milestone
  199.)
- A program that builds an `Incoming` itself, as the `http` package's own
  tests do, gives it a `peer` now. [What is settled](docs/stability.md)
  lets an `Incoming` gain fields; a server is given its requests by
  `Server.accept`, and builds none. (Milestone 200.)

### Fixed

- A help naming an operation that a method is called on left its
  brackets out: `"-" * (n + 1).max(3)` was told to write
  `.repeat(n + 1.max(...))`, which means something else; it says
  `.repeat((n + 1).max(...))` (`examples/errors/repeat_on_operation.lume`).
  The same for an index, a `?`, a `-` and `not`. (Milestone 199.)

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows with the newest rustc, and on Linux with rustc 1.95, with
  PostgreSQL for the `postgres` package's checks.
- **The promise**: `tools/release_check.sh v1.11.5 --app
  ../verity-lume:scripts/test.sh`, its first use for a release. Of the
  1,971 programs among the examples, the corpus, the packages, the
  benchmarks, the tools and `verity-lume`, 1.11.5 accepts 1,254; this
  release refuses none of them and accepts none it refused. 929 get the
  Rust 1.11.5 gave, to the byte. The 325 it counts as "the same Rust but
  the prelude" are files `lume emit` refuses alone with both compilers,
  a module's file with no `main`; none has a different runtime.
- **`verity-lume`**: its own tests, its web app's build, its check and
  its test of many at once, on a clean copy of its last commit, built
  with this release; its web app's packages were installed in the copy
  first, as its CI installs them.

## 1.11.5 — what the program generator found next, and a file named `1st.lume`

Four milestones after 1.11.4 (193–196). The nightly run of
`tools/lumegen`'s wrong programs, and a sweep of eight more seeds before
this release, found six more kinds of program Lume accepted and rustc
then refused, in 1.11.4 too. Three build now: a name given a new value
from its old one in a block, `s = Cell(5, s).label`; a `shared var`
changed only in a block inside a task; and a `var` given away before a
block that changes it. The other three mean nothing Rust can build, and
`lume check` now says so at the line: a task or a generator given away
in a loop that comes round to it, an async generator walked inside a
block, and `.at` given a position that is not an `Int`. A program in a
file whose name starts with a digit now builds when cargo builds it, and
a release tagged out of order no longer takes the Latest badge. No
program that built is refused.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.5
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain, rustc 1.95 or newer
(<https://rustup.rs>), as the compiler hands its output to `rustc`. On
Windows, run it from Git's bash. Take the packages with `tag = "v1.11.5"`;
`http`, `json`, `postgres`, `csv`, `crypto` and `log` are at 1.11.5,
unchanged but for their version.

### Changed

Each of these Lume accepted, and the generated Rust did not compile, in
1.11.4 too: `lume check` now refuses it at its line and says why.

- A task, a generator, or a value holding tasks, made outside a loop and
  given away in it — pushed to a list, handed to a function, awaited
  through another name, or, for a generator, used up — when the loop
  comes round to it again, and one given away in a block that may run
  more than once. `lume check` says how to keep it: give it away after
  the loop, start one inside it, or leave the loop with `break` or
  `return` once it is given away; for a generator, keep its items with
  `.to_list` first. A loop left after it, in every branch, or that gives
  the name a new value before coming round, and a block called at most
  once, such as an optional's `map`, build as before. Found by the
  nightly run (seed 4, case 1738). `corpus/m195`, and
  `examples/errors/task_given_away_in_loop.lume`,
  `task_given_away_in_block.lume` and `generator_used_up_in_loop.lume`.
- Walking an async generator — `.to_list`, `.first`, `.count`, `.sum`,
  `.next`, `.each`, `.fold` and the like, or a `for` over it — inside a
  block, even in an `async def`: it waits for each item, as `await` does,
  and a block cannot wait. Making one in a block, and a `spawn:` in a
  block, are no matter. `examples/errors/async_walk_in_block.lume`.
- `.at` given a position that is not an `Int`, where its item is handed
  to a function, `size_of(cs.at("1"))`: milestone 191's check missed the
  item lent where it is. `examples/errors/at_position_handed_on.lume`.

### Fixed

The first three did not build in 1.11.4; each builds now.

- A name given a new value worked out from its old one, `s = Cell(5,
  s).label` or `s = [s, "x"].join(",")`, inside a block, where the name is
  from outside the block: the old value went into the new one without a
  copy, and Rust gives nothing away from what a block closes over. So in
  a block called once with the name used after it, and in a generator's
  loop. It is copied now; in a plain loop it is given away, as before.
  `corpus/m196/a01_replaced_in_a_block`.
- A name that a block only gives a new value, `h += 1` or `h = 0`, was
  not counted as used by the statement holding the block. A `shared var`
  changed only in a block inside a `spawn:` — a kept block, a block
  handed to a call, a task in the task — was not copied into the task, so
  the task took it, and reading it after did not build; and a `var`
  given away before a block that changes it was given away without a
  copy. `corpus/m196/a02_changed_only_in_a_block`.
- A program in a file whose name starts with a digit, such as
  `1st.lume`, that cargo builds, as it does one that starts tasks or
  imports a Rust crate: cargo names the project after the file, and
  refuses a name that starts with a digit. Lume said the Rust it made did
  not compile and that the fault was its own, or, for a crate, that it
  could not read the crate's signatures. The project's name now starts
  with `_`. `corpus/m194`.
- The release workflow let GitHub mark the release it published last as
  Latest, whatever its version: 1.11.3, tagged after 1.11.4, took the
  badge from it until it was given back by hand. A release is now marked
  Latest only if no release already out has a higher version; this one is
  the first it marks.
- `lumegen wrong` took a message naming a program's own name that holds
  `i64`, such as case 641's loop name `i641_8`, for one naming Rust's
  type. Rust's words count only on their own now, and `tools/lumegen` has
  tests of its own, which the suite runs.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows with the newest rustc, and on Linux with rustc 1.95, with
  PostgreSQL for the `postgres` package's checks; the docs' examples,
  `tools/lumegen`'s own tests, and 240 of its programs and 240 of its
  wrong ones among it.
- **The generator**: 32,000 programs and wrong programs on eight more
  seeds, 5 to 12; each that failed was fixed in milestone 196, and its
  seed run again without a failure.
- **The same Rust**: of the 937 programs among the examples, the corpus,
  the packages, the benchmarks and the tools that 1.11.4 accepts, and
  `verity-lume`, this release refuses none, and gives the Rust 1.11.4
  gave, to the byte, for all but `corpus/m196`'s two, which 1.11.4 could
  not build.
- **`verity-lume`**: its own tests and its check, built with this
  release.

## 1.11.4 — the program generator writes wrong programs, and what it found

One milestone after 1.11.3 (191). `tools/lumegen` now also writes wrong
programs on purpose: it takes each program it writes and makes one change
that breaks one of Lume's rules, or may, and each must be refused by
`lume check`, at a line and in Lume's own words, or build. It found some
fifteen kinds of program Lume accepted and rustc then refused, in 1.11.3
too. Some build now: tuples of four items or more printed, a list of
tasks in a `spawn:`, an optional field given a bare value. The rest mean
nothing Rust can build, such as a string stored in a list of numbers or
`await` inside a block, and `lume check` now says so at the line. No
program that built is refused; a tuple of more than twelve items is warned
about, and goes in 1.12.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.4
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain, rustc 1.95 or newer
(<https://rustup.rs>), as the compiler hands its output to `rustc`. On
Windows, run it from Git's bash. Take the packages with `tag = "v1.11.4"`;
`http`, `json`, `postgres`, `csv`, `crypto` and `log` are at 1.11.4,
unchanged but for their version.

### Changing

- **Changing:** a tuple of more than twelve items, as many as Rust's
  compare, hash and print by, is warned about wherever one is written:
  "a tuple of more than 12 items is going away in Lume 1.12". It still
  builds where only its items are read, `row.12`, as it did; printed,
  compared or used as a key it never built. Lume 1.12 refuses it: give
  the items names in a `struct`. `tests/deprecated/tuple/long_tuple.lume` shows
  the warning.

### Added

- `lumegen wrong` takes each program `tools/lumegen` writes and makes one
  change that breaks one of Lume's rules, or may: a `var` or a `var self`
  taken out, a parameter changed, an `await` taken out or a line that
  waits written twice, a value of the wrong type or a name of another, a
  method that is not there, an argument too many or too few, `?` where
  nothing fails, a `break`, `next` or `return` put anywhere, a match arm
  or an `else` taken out, a list used in its own loop, two lines swapped
  or one taken out, a statement moved into a task, a kept block, a block
  handed to a call or a loop, and some thirty statements put in, from a
  task kept in a struct to a block that uses what its call changes. Each
  must be refused by `lume check`, at a line and in Lume's own words, or
  build: Rust's compiler refusing it, Lume crashing, or a message naming
  what only the compiler made (`__arg1`, `i64`, `Vec<`) is a failure, cut
  down as the other failures are. `lumegen show-wrong SEED K` shows one.
  The suite runs 240 of them; the nightly job, 2,000 on a new seed.

### Changed

Each of these Lume accepted, and the generated Rust did not compile, in
1.11.3 too: `lume check` now refuses it at its line and says why.

- What is stored with `=` or `+=` is checked against where it goes: a
  list's item, a map's value, a field, and a field written bare in a
  method. `ns[0] = "a"`, `c.n = "a"` and `c.n += puts(1)` were accepted.
- A part of a value changes when the value does: `b.items.push(x)` and
  `b.light.turn` on an immutable `b`, a parameter, a name a `spawn:`
  copied or one a kept block copied were accepted, as only a name changed
  whole was checked.
- `await` cannot be inside a block, in an `async def` too: a block is a
  plain function, called by what it is handed to, and every such program
  failed in rustc. `lume check` says to wait before the call or walk the
  items with `for`.
- A `for var` body cannot use what holds the list it walks: `b`, or a
  method of `b`'s that changes it, while `b.cells` is walked, or `self =
  ...` in a method walking a field. `b.log` beside it is no matter.
- A block handed to a method that changes an item of a list,
  `cs[0].bump_by { |v| v + cs[1].n }`, cannot use the list: milestone
  189's rule did not see an item's method.
- A kept block and a `spawn:` in a method cannot call one of the type's
  own methods bare, or give a field a value, `nums = p`, as they cannot
  read a field: each uses `self`.
- `return` in a block ends it with what the block gives back: a bare
  `return` in one that gives back an `Int`, and `return x` in one that
  gives back nothing, as an `each` block, are refused.
- `.at`, `.take` and `.skip` check that what they are given is an `Int`,
  on a list and on a chain, and a position written to, `cs["0"].n += 1`,
  is checked as one read is.
- A loop over a list of tasks cannot use the list: the loop takes the
  tasks.

### Fixed

The first three did not build in 1.11.3; each builds now.

- A tuple of four items or more could not be printed, nor handed to a
  generic function: `puts (1, 2, 3, "x")` did not build. Lume's own
  printing knew pairs and triples only; it knows tuples up to twelve now.
- A list of tasks used in a `spawn:`, `u = spawn: await ts`, did not
  build: the task copied it, as it copies other values. It takes it, as it
  takes a task, and says so when it is used after.
- A field given a bare value where it is optional, `b.best = 7` for `best:
  Int?`, did not build: the value was not wrapped in `Some`, as it is for
  a name.
- A message about an argument worked out before its call named it as the
  compiler did, `write "#{__arg1}"`; it names it as written. `b.nums_x[0]
  = 1`, a field that is not there, said so only in rustc's words.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, with 240 of
  `tools/lumegen`'s programs and 240 of its wrong ones among it, and the
  docs' examples.
- **The generator**: 4,000 wrong programs on four more seeds, each
  refused at a line in Lume's words or built, and 1,000 programs on
  another, each printing what its model says.
- **The same Rust**: of the 907 programs among the examples, the corpus,
  the packages, the benchmarks and the tools that 1.11.3 accepts, this
  release refuses none, and gives the Rust 1.11.3 gave, but for the
  printing of longer tuples, which every program's runtime now has.

## 1.11.3 — the program generator in async code and blocks, and what it found

Three milestones after 1.11.2 (187–189). `tools/lumegen`, which writes
Lume programs at random with what each must print, now writes async code
and blocks, and found four kinds of program Lume accepted and rustc then
refused; milestone 184 had found a fifth. Four build now: an `async def`
method given what it borrows, `await b.more(b.nums)`; a name read with
`?` after a line that copied it, `u = t` and then `t?`; and two kinds of
block. The other, a block handed to a call that changes something and
using that too, `b.remap { |n| n + b.nums.len }`, means nothing Rust can
build, and `lume check` now says so at the block, as it does of a
`for var` body that reads its list. Nothing settled has changed.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.3
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain, rustc 1.95 or newer
(<https://rustup.rs>), as the compiler hands its output to `rustc`. On
Windows, run it from Git's bash. Take the packages with `tag = "v1.11.3"`;
`http`, `json`, `postgres`, `csv`, `crypto` and `log` are at 1.11.3,
unchanged but for their version.

### Added

- `tools/lumegen` writes async code too. Half its programs are
  `async def`, with these shapes:
  - `spawn:` and `await`, with statements in between that change what the
    task copied when it started;
  - a `spawn:` body of several lines, and one that changes its own copy of
    a struct;
  - lists of tasks made in a loop, by a function, or through a `var`
    parameter, and awaited all at once, with `for` or with `next_done`;
  - a task in a pair, a task in an optional taken with `?`, and a task a
    function returns;
  - `?` inside `spawn:`, `shared var` numbers and lists, and an async
    generator;
  - `async def` methods with `var self`;
  - `await` in an argument.

  It also writes optionals and results (`match`, `.or`, `?`, a plain value
  where one is wanted), the interface `Sized` with a `var self` method
  called through `for var`, and the generic `largest[T: Ordered]`.
- `tools/lumegen` writes blocks too:
  - functions of the program's own that take them (`each_of`, `times`,
    `twice_do`, `map_all`, `fold_all`), with bodies that change what is
    around them;
  - a bag's own `each_num` and `each_item`, which only read it, with blocks
    that change it;
  - blocks handed to calls that change something: a `var self` method
    (`remap`, a cell's `bump_by`) and a `var` parameter (`grow_with`),
    reading the fields beside what they change;
  - kept blocks: made by `adder` and `compose`, written out, in a struct's
    field and in a list, used after statements that change what they
    copied, handed to `apply` and `map_all`, called in a `spawn:` and on
    an awaited task;
  - `fold_all` inside a `spawn:`, and blocks in methods on `self`.

### Fixed

- An `async def` method given something it borrows, such as a
  field, a part of the value it is called on, or a list built for the
  call, did not build: `await b.more(b.nums)` was accepted, and then the
  generated Rust did not compile (`__arg1` does not live long enough).
  The call is now awaited while what it was lent is still there. (In
  1.11.2.)
- A local read with `?` after a line that copied it, such as
  `u = t` and then `j = t?`, was accepted, and then the generated Rust did
  not compile (use of moved value). Lume did not count `t?` as a later use
  of `t`, so the copy moved `t` instead of copying it. It counts now. The
  copy can be a binding, a `var`, a struct field, a list or a pair, and the
  `t?` can be in a binding, `puts`, a method call, a string, a `match` or an
  `if`, for an optional or a result; `corpus/m188` holds each. (In
  1.11.2.) A task kept this way is now refused with milestone 184's
  message, that it is given away, rather than reaching rustc.
- A block handed to a call that changes something — the receiver
  of a `var self` method, what a `var` parameter is given — and using that
  too, `b.remap { |n| n + b.nums.len }` or
  `grow_with(ns) { |n| n + ns.len }`, was accepted, and then the generated
  Rust did not compile. No copy gives it a meaning, so `lume check` now
  says so at the block, as it does of a `for var` body that reads its
  list, and to work out what the block needs before the call.
  `examples/errors/block_uses_what_call_changes.lume` and
  `block_uses_var_argument.lume` show the two, and "Blocks of your own",
  in the reference's page on functions and blocks, says so. Another field
  beside it is no matter: `grow_with(b.nums) { |n| n + b.items.len }`
  builds as before. (In 1.11.2.)
- In a `var self` method, a block handed a field of `self` that
  changed another field and read all of `self`,
  `each_of(cells) do |c| nums.push(c.n + weight(self))`, did not build.
  The field is now a copy made first. (In 1.11.2.)
- A block handed to a function of the program's own that gave a
  local it closes over a new value worked out from the old one,
  `ws = ws.map { ... }`, did not build: the old value was given away,
  which a block that runs again cannot do. It is copied, as in a block
  handed to a built-in. (In 1.11.2.) `corpus/m189` holds this and the
  one before it.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows with the newest rustc, and on Linux with rustc 1.95, with
  PostgreSQL for the `postgres` package's checks; the docs' examples and
  240 of `tools/lumegen`'s programs among it.
- **The same Rust**: of the 932 programs among the examples, the corpus,
  the packages, the benchmarks and the tools that 1.11.2 accepts, and
  `verity-lume`, this release refuses none, and gives the Rust 1.11.2
  gave, to the byte, for all but the four that 1.11.2 could not build:
  `corpus/m187`'s, `corpus/m188`'s and `corpus/m189`'s two.
- **`verity-lume`**: its own tests and its check, built with this
  release.

## 1.11.2 — a task kept only where it can be, and programs written at random

Two milestones after 1.11.1 (184–185). A task is a handle to running work,
and cannot be copied, compared or printed; kept where it would be — a
struct's field, a map's values, a copy of a list of tasks still needed —
it was accepted, and then the generated Rust did not compile. `lume check`
now says which, at the line, and what to keep instead. `tools/lumegen`
writes Lume programs at random, with what each must print; its first runs
found 14 more shapes Lume accepted and rustc refused, and each is fixed.
Lume names the oldest rustc it supports, 1.95 (April 2026), and checks
every change on it. Nothing settled has changed.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.2
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain, rustc 1.95 or newer
(<https://rustup.rs>), as the compiler hands its output to `rustc`. On Windows, run it from Git's bash.
Take the packages with `tag = "v1.11.2"`; `http`, `json`, `postgres`,
`csv`, `crypto` and `log` are at 1.11.2, unchanged but for their version.

### Added

- `tools/lumegen` writes Lume programs at random from a seed:
  structs and enums with `var self` methods, `for var`, `match` arms that
  change what they matched, blocks over a list they change, maps of lists,
  lent items, `var` parameters. It also works out what each must print.
  Every program `lume check` accepts must build, run to its end, and print
  that. A failure is cut down to the few lines that still fail. The suite
  runs 240 programs of one seed, and a nightly job runs 2,000 of a new
  seed on two versions of rustc.
- The oldest rustc Lume supports is named: 1.95 (April 2026).
  The suite runs on it in CI as well as on the newest, and the compiler's
  `Cargo.toml` says so, so an older cargo says what it needs.

### Fixed

- A task kept where a task cannot be — a struct's or an enum's
  field, a generic type given one, a map's values — was accepted, and then
  the generated Rust did not compile, as a struct is copied and compared
  and a task can be neither. So was printing a task, comparing tasks with
  `==`, and a list method that copies a task out (`.first`, `.at`,
  `xs[i]`), compares tasks (`.contains?`, `.sort`) or prints them
  (`.join`). `lume check` now says which, and what to keep instead:
  "struct `Pending` cannot hold a task, and `job` is a `Task[Int]`". A task
  in a tuple or an optional, which worked, still does.
- A list of tasks still needed after a line that copied it —
  `kept = jobs`, `jobs.take(1)`, `jobs.filter { .. }.to_list` — reached
  rustc too; it moves as a task does, and Lume says it was given away, or
  that keeping its tasks would copy them. At the list's last use each
  works, as before.
- A task a `match` or a `for` binds from a pair or an optional
  is lent to the arm or the loop, and awaiting it is refused, as 1.11.1
  made it; its message named the function's caller, and now names the
  `match` or the `for`, and how to take the task out.
  "Where a task can be kept", in the concurrency page, says all of this.
- The generator's first runs found these. Each was accepted by
  `lume check`, and then the generated Rust did not compile;
  `corpus/m185` holds each one:
  - A lazy step added to a list, `xs.map { .. } + ys`. Whatever used the
    sum treated it as a lazy step still (`.sum`, `.to_list`, `puts`).
  - `+=` of lazy steps (`ns += xs.map { .. }.filter { .. }`), onto a name,
    a field or a list's item.
  - `+=` on a list's item of text or lists, `ws[i] += t`, `xss[i] += ys`.
  - `+=` on a `var` parameter of text, `def shout(var s: Str): s += "!"`,
    and on the item of `for var` over text. This was never built in any
    release. Such a loop also no longer warns that its item is never used.
  - A `for` or an `each` over lazy steps of a list the body changes:
    `for i, x in xs.enumerate: xs.push(..)`, `xs.map { .. }.each do ..`, a
    block that reads the list, a list given to a `var` parameter in the
    body, a `for var` over it, or an item set inside a block in the body.
    The steps' items are gathered first, as a plain `for x in xs` already
    walked a copy.
  - In a method, a field walked by a block that changes `self` and reads
    all of it (`items.each do |x| cells[0].bump(total)`), or by a `for`
    whose body calls a `var self` method.
  - `m[k] = m[k].or(d) + x` where `x` reads the map.
  - `l = l` inside a block.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows with the newest rustc, and on Linux with rustc 1.95, with
  PostgreSQL for the `postgres` package's checks; the docs' examples and
  240 of `tools/lumegen`'s programs among it.
- **The same Rust**: of the 926 programs among the examples, the corpus,
  the packages and the benchmarks that 1.11.1 accepts, and `verity-lume`,
  this release refuses none, and gives the Rust 1.11.1 gave, to the byte,
  for all but three: `corpus/m185`'s, and two loops over `0...xs.len`
  whose body changes `xs`, which now gather the indices first and print
  the same.
- **`verity-lume`**: its own tests and its check, built with this
  release.

## 1.11.1 — ready-built compilers that run where they say

Two milestones after 1.11.0 (182–183), and the release itself fixed. 1.11.0's
ready-built compiler for Linux started only on a system with glibc 2.39 or
later — Ubuntu 24.04 and after, not Debian 12 or Ubuntu 22.04 — and it had
none for Windows; 1.10.0 had no ready-built compilers at all. Each of the
four is here, and the release checks the Linux one starts on Debian 12 and
Ubuntu 22.04. Nothing settled has changed.

### Install

From the release's page, take the archive for your machine — Linux
x86-64 with glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer), macOS
on Apple silicon or Intel, Windows x86-64 — check it against its
`.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.1
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain (<https://rustup.rs>), as the
compiler hands its output to `rustc`. On Windows, run it from Git's bash.
Take the packages with `tag = "v1.11.1"`; `http`, `json`, `postgres`,
`csv`, `crypto` and `log` are at 1.11.1, unchanged but for their version.

### Fixed

- A function that awaits a task it was given — a parameter
  `job: Task[T]`, a list of tasks (`var` or not), one walked with `for`, a
  task in a field of a parameter or of `self` — was accepted, and then the
  generated Rust did not compile (`&JoinHandle` is not a future). A
  parameter is lent, and awaiting takes the task, so `lume check` now says
  so: "`await` takes this task, but `job` is only lent here, so it is not
  this function's to take", with the fix — await it where it was made, and
  pass on what came back. A bare `var job: Task[T]` is awaited through the
  caller's `&mut`, as before. `examples/errors/task_param_lent`,
  `tasks_param_lent` and `tasks_walked_lent` show each.
- An archive `tools/package.sh` makes on a Mac no longer holds
  a `._` file beside each file, macOS's tar's copy of its attributes.
- An item of a text list lent where it is (1.11's `xs.at(i)`, when
  nothing changes the list) and handed to a function taking `Str` —
  `kind(lines.at(i))` — did not build with rustc 1.95 and before, which
  took the `&str` wanted there for the type of the list's items. The item's
  type now comes from the list alone. Lume's own test runner was such a
  program; `corpus/m183` keeps the shape. (In 1.11.0.)
- **The ready-built compilers.** The Linux one is built on Ubuntu 22.04,
  so it asks for glibc 2.35, not 2.39 (in 1.11.0). The Windows one is
  there, in a zip with `/` between folders, as the format says, so any
  `unzip` reads it; Windows PowerShell's `Compress-Archive` wrote `\`
  (in the 1.10.0 build, never published). The release checks there are
  four archives and that no zip has a `\` in a path.
- The README and `HISTORY.md` linked to a design document only its author
  can open; they no longer do.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows.
- **The ready-built compilers**, downloaded from the release, checked
  against their sums; the Linux one run on Debian 12 and Ubuntu 22.04.

## 1.11.0 — items read where they are, and a copy that keeps the server busy

Four milestones after 1.10.0 (178–181). An item of a list that is only
read is read where it is, by `xs.at(i)` and by `xs.enumerate`, rather than
copied out first, and `db.copy` makes the next part while PostgreSQL reads
the last. verity-lume's load of a million records went from 29.2 s to
24.5 s with these. The form 1.10 warned about is refused, as it said it
would be; nothing else settled has changed.

### Install

From the release's page, take the archive for your machine — Linux
x86-64, macOS on Apple silicon or Intel, Windows x86-64 — check it against
its `.sha256`, and put `lume` on your `PATH`;
[installing](docs/install.md#a-ready-built-compiler) says how. Or build
it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.11.0
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain (<https://rustup.rs>), as the
compiler hands its output to `rustc`. On Windows, run it from Git's bash.
Take the packages with `tag = "v1.11.0"`; `http`, `json`, `postgres`,
`csv`, `crypto` and `log` are at 1.11.0.

### Changing

- **Changing:** `self = ...` where it can replace nothing — outside a
  method, in a method whose `self` is read-only, or with a value of
  another type — is an error, as 1.10 warned it would be ("from Lume 1.11
  this is an error"). 1.9 compiled each as a new name never read, and threw
  the value away. `examples/errors/self_replace_*` show the three, and
  `corpus/m177` the program 1.10 warned about, which no longer builds.

### Quicker

- **`xs.at(i)` lends the item when it is only read.** When the list is a
  name bound with `=` or a parameter, never a `var`, an item whose field is
  read (`people.at(i).name`), whose `self`-reading method is called
  (`people.at(i).label`), or which is passed to a function
  (`same(people.at(i), people.at(j))`) is no longer copied out first. It is
  borrowed, as Rust's `&xs[i]`. Reading one field of a record in a list of a
  million now costs that field, not the whole record. An item that is kept
  (bound to a name, pushed, returned), a `var` list, or a parameter of an
  open type `T` is copied as before. Nothing a program prints changes, and
  the Rust for every earlier benchmark is unchanged.
  `examples/lend_items.lume` shows each case. The new `b10_items`
  benchmark runs at 104% of Rust, where 1.10.0 took about 950%. verity-lume
  finds and judges the pairs of a million records in 4.4 s instead of 5.5 s,
  with the same verdicts and no change to its own code.

- **`xs.enumerate` no longer copies every item into its pair.** Over a
  list that is needed again, a block of `map`, `flat_map`, `try_map`,
  `each`, `sum`, `count`, `any?`, `all?` or `fold`, and a
  `for i, x in xs.enumerate:` loop, get each item where it is, as `xs.map`
  and `for x in xs` already did. `filter`, `reject` and `take_while` test
  the items where they are and copy only those they keep; an item a block
  gives back, or a loop keeps, is copied then. A list not needed again
  gives its items away, as before, and every other method on
  `xs.enumerate` takes the pairs as values, as before. Nothing a program
  prints changes. `examples/lend_enumerate.lume` shows each case. The new
  `b11_enumerate` benchmark runs at 87% of Rust, where 1.10.0 took about
  1000%.
  verity-lume's load of a million records is unchanged by it (44.1 s and
  44.8 s, three loads of each): the records it copied this way were not
  where its time goes.

- **`db.copy` goes in parts of 50,000 rows, each made while PostgreSQL
  reads the one before.** A part is written out as `COPY`'s text on the
  thread that made it and handed to the connection without waiting; the
  program waits for it only when the next part is ready, so one part is in
  the server's hands at a time. Parts were 5,000 rows, each waited for, and
  each copied once more on its way to the connection. All the rows go in,
  or none, as before, and a row the server refuses is still the `Error`
  `copy` gives: `examples/postgres_demo` now copies three parts, and has a
  bad row found while the part after it is made.
  verity-lume's load of a million records: 29.2 s to 24.5 s with jemalloc,
  41.2 s to 32.4 s with glibc's allocator (three loads of each). Its block
  keys, 3.6 million rows of two columns, went from 7.5 s to 5.3 s, and its
  records and masters from 9.7 s to 7.1 s. Handing the part over unwritten,
  for the connection's thread to write out and let go, was a second faster
  still with jemalloc, and 4 s slower with glibc: its allocator takes a lock
  when a value is let go on another thread than made it.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows, with PostgreSQL for the `postgres` package's checks; the docs'
  examples among it.
- **The benchmarks**, within budget but for `b8_logq`, whose Rust is the
  same as 1.10.0's to the byte: on the shared machine it was measured on,
  it ran at 165% to 233% of Rust against a baseline of 130%, from run to
  run, and `b3_wordcount` once at 147% and then at 123%, against 107%.
- **`verity-lume`**: its own tests and its check, built with this release
  and its packages, and its load of a million records the same to the row.

## 1.10.0 — ready for others, and a program accepted is a program built

Five milestones after 1.9.0 (173–177). Lume has a licence, a compiler you
need not build, and a first page that says who it is for: people who know
Ruby or Python and need Rust's speed, mostly for backend services. A
program Lume accepts whose Rust does not compile now says the bug is
Lume's, and a review round aimed at ownership closed nine ways that could
happen. A map with many keys is twice as quick. Nothing settled has
changed but for the faults below; one form that compiled to nothing warns
that it will be refused in 1.11.

### Install

A ready-built compiler, for the first time: from the release's page, take
the archive for your machine — Linux x86-64, macOS on Apple silicon or
Intel, Windows x86-64 — check it against its `.sha256`, and put `lume` on
your `PATH`; [installing](docs/install.md#a-ready-built-compiler) says
how. Or build it:

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.10.0
./install.sh
lume run examples/fib.lume
```

Either way it needs a Rust toolchain (<https://rustup.rs>), as the
compiler hands its output to `rustc`. On Windows, run it from Git's bash.
See `docs/install.md`, and on a Mac `docs/macos.md`. Take the packages
with `tag = "v1.10.0"`; `http`, `json`, `postgres`, `csv`, `crypto` and
`log` are at 1.10.0.

### Licence

- **Lume is under the MIT licence or the Apache License 2.0**, at your
  choice, as Rust is (`LICENSE-MIT`, `LICENSE-APACHE`); the compiler's
  `Cargo.toml` and the VS Code extension say so, and `CONTRIBUTING.md`
  says a contribution comes under the same two.

### Changing

- **Changing:** `self = ...` where it can replace nothing — outside a
  method, in a method whose `self` is read-only, or with a value of
  another type — compiled in 1.9 as a new name never read, and the value
  was thrown away. 1.10 warns, "from Lume 1.11 this is an error", and
  does the same; 1.11 refuses it. In a `var self` method, with a value of
  its type, it replaces the value: see **Fixed**.

### New, and settled with what they belong to

- **A program Lume accepted whose Rust does not compile says it is Lume's
  bug**, not the program's: "Lume accepted this program, but the generated
  Rust did not compile", at the Lume line the first error is at, with what
  rustc said in a line. It writes `.lume/<name>-rustc-failure.md` beside
  the program, with rustc's whole message, the Rust made there and the
  lines of the program around it, to send to the issues page it names.
  `LUME_RUSTC_ERRORS=1` prints rustc's message too. An error inside a
  `rust:` block says the Rust is the program's own, and shows rustc's
  message whole. The words are a message's, and not promised.
- **Ready-built compilers**: a tag pushed builds `lume` for the four
  machines above, checks each says the tag's version and compiles a
  program, and puts the archives, with their SHA-256 sums, on the tag's
  GitHub release, whose notes are its section of this file
  (`.github/workflows/release.yml`). `tools/package.sh` packs a compiler
  built here the same way.
- **Refused before, now taken**: `ps[1].inv.push(x)`; a field or an item
  as a `var` argument, `add_all(inv.items, b)`; `fs.push({ |x| x * k })`
  on a list of blocks; `t.0.1`, which was read as `t.(0.1)`.
- **Messages that say what to do**: a bare `next` where a value goes says
  it is the loop keyword, and how to reach a field of that name; a name a
  pattern took out, then changed, says to put the whole back; `for var c
  in cells` whose body reads `cells`, or calls a method of the type that
  does, is refused — it never built — with a way that does.
- **The README opens with who Lume is for**, with a JSON service in place
  of `fib`, and why Lume rather than Rust, Crystal, Go, or Ruby and Python
  with a Rust extension, with what you give up; the suite checks its
  programs compile. **[Coming from Ruby or Python](docs/from-ruby-or-python.md)**
  is a new guide: what carries over, idiom by idiom; what is different;
  the path to a service; and what you give up.

### Quicker

- **A map keeps each key once**: `{K: V}` stores a key only in its entry,
  and finds it through std's own table of the keys' hashes, kept beside
  them. 400,000 distinct keys put in and each looked up in 27 ms, where
  1.9.0 took 50 and the Rust a person would write, a `HashMap<String, _>`,
  takes 34; `bench/b9_index` keeps it so, at 80% of Rust. Order,
  overwriting, removal, a key put back going last, equality and printing
  are as they were; a tally of few keys is as quick as it was. Two keys
  with one hash — next to never, as each map's are seeded afresh — are
  told apart (`tests/map_collide.sh`).

### Previews, changed in this release

- **Preview:** **`crypto.sign_until(secret, value, until)`**: a value
  signed with the time it is good until — `Time.now + 60` for a minute.
  `crypto.unsign` gives the value until then, and after it an `Error`
  that says so. The time is signed with the value: one moved, or taken
  off, is a changed value, and refused as one. A value signed with `sign`
  is read as before. `verity-lume` opens its live feed with such a
  ticket, for an `EventSource`, which sends no header of its own.

### Still previews

Each says why in [what is settled](docs/stability.md#previews).

- **Signed values**, `crypto.sign`, `sign_until` and `unsign`: one service
  uses them now; a release of that use first.
- **Another origin**, `http.preflight` and `Reply.allow_origin`;
  **server-sent events** (`http`), **`LISTEN` and `NOTIFY`** (`postgres`)
  and **`Held`**, new in 1.8.

### Fixed

Each was in 1.9.0 and before. The first lost a change silently; the rest
were programs Lume accepted whose Rust did not compile, found by a review
round aimed at ownership (`corpus/m176`: 46 programs and 38 probes by a
reviewer who read only the docs).

- **`self = ...` in a `var self` method replaces the value**, as an enum's
  state machine wants. It was taken as a new name, and the change was
  lost.
- `+=` on a field of text or a list: `p.name += "!"`, `ps[0].tags +=
  ["x"]`, `text += other.text` in a method.
- A `match` arm that changes what it matches, then uses what it bound.
- A call that changes a value, given an argument that reads it:
  `c.add_from(c.items)`, `m[k].push(m.len)`, `add_all(a, a)`.
- A block that changes the list its method walks walks a copy, as `for`
  does: `xs.each { |x| xs.push(x) }`, and in a method,
  `pending.each { |p| record(p) }`.
- `for var w in words: w = w.upcase` replaces the item.
- `s += s`, `xs += xs`.
- Server-sent events: each event is sent in one write, so it reaches its
  client at once on Windows too, where it could come a second late.

### How it was checked

- **The suite**: `tests/run.sh`, byte for byte, on Linux, macOS and
  Windows; among it the README's programs, a program made to fail in
  rustc on purpose (`tests/rustc_failure.sh`), and every reviewer program
  of milestone 176 giving the output they worked out by hand.
- **The benchmarks**, all within budget.
- **`verity-lume`**: its own tests and its check, on the release.
- **The ready-built compilers**, downloaded from the release, checked
  against their sums, and run.

## 1.9.0 — the editor, and text quicker

Three milestones after 1.8.0 (169–171). `lume lsp`, and so the VS Code
extension and every editor that speaks the protocol, came to answer what
an editor is used for beyond errors, hover and completion: references and
rename, formatting, the outline, signature help, quick fixes, inlay hints,
type definitions and workspace symbols. A log parsed and summed up went
from 156% of the time the Rust a person would write takes to 130%. Nothing
settled has changed; no preview has settled, as each still wants use.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.9.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.9.0"`; `http`, `json`, `postgres`, `csv`,
`crypto` and `log` are at 1.9.0, unchanged but for their version.

### New, and settled with what they belong to

The protocol `lume lsp` speaks has been settled since 0.8; each request it
answers now is settled as the protocol defines it. What a hover, a quick
fix or a hint says is not, as no message's words are, nor which fixes and
hints are offered.

- **Find all references, and rename** (`references`, `rename`,
  `prepareRename`), across a program's modules, from what the compiler
  resolved — each place a name is written, used, or names an argument,
  `Person(name: ..)`. A rename is refused, with why, for a name built into
  Lume or a package's, a keyword, a new name that changes a capital or a
  `?`, and while the program has errors.
- **Formatting**, `lume fmt`'s, on the text not saved yet.
- **The outline** (`documentSymbol`): functions, types and their fields,
  variants and methods, constants and tests.
- **Signature help**: a function's parameters, or a struct's fields, as
  its call is written, the one being written marked.
- **Quick fixes** (`codeAction`), where a message's help names the change
  exactly: `_x` for a name not used, the name a misspelling meant, `var`,
  `await`.
- **Inlay hints**: the type the compiler found for each name bound without
  one — a local, a block's parameter, a `for`'s variable, a part of a
  tuple taken apart: `names: [Str] = people.map { |p: Person| p.name }` —
  but not where its value says it already, a literal or `Person(..)`; and
  a parameter's name before an argument that is a bare number or
  `true`/`false`, `scale(p, by: 3, round: true)`, unless the parameter's
  name is one letter or ends the function's own, `set_width(3)`.
- **Go to type definition**: from a value to where its type is written, the
  program's types it is made of — `Person` for a `[Person]`, a `Person?` or
  a `{Int: [Person]}`.
- **Workspace symbols**: every function, type, member, constant and test of
  the project by name, the letters typed in order, best matches first.
- **The VS Code extension**, 1.9.0: all of the above, and Lume: Run This
  File and Lume: Run the Tests, in a terminal, from the palette or the
  title bar; a `rust:` block is highlighted as Rust. Against an older
  `lume` it gives what that one answers.

### Quicker

`bench/b8_logq`, a log parsed and summed up, from 156% of the Rust a
person would write to 130%, its budget with it; nothing else slower.

- **`Time.parse`** reads a pattern of numbers — `%Y %m %d %H %M %S` and
  what stands between them — byte by byte, twice as quick; anything else,
  and any mismatch, is read as before, with the same words for what is
  wrong.
- **`group_by` on a text field**, `{ |e| e.path }`, or on the item itself,
  borrows it to look it up, and copies it only for a key not seen yet.
- **A slice of ASCII text** is cut by bytes, not counted character by
  character.
- **A list just made by a chain** is sorted as it is, not copied first.

### Still previews

Each says why in [what is settled](docs/stability.md#previews); none has
been used more since 1.8.0.

- **Server-sent events** (`http`), **`LISTEN` and `NOTIFY`** (`postgres`)
  and **`Held`**, new in 1.8.
- **Signed values**, `crypto.sign` and `crypto.unsign`, and **another
  origin**, `http.preflight` and `Reply.allow_origin`.

### Fixed

- In a program using `json`, the JSON methods the compiler writes for each
  type reached the editor's index at places near the type, where nothing
  is written: a hover there could answer for one of their names. Nothing
  in them reaches it now, so references, rename and hints stand only where
  something is written. (In 1.8.0.)

### How it was checked

- **The suite**: `tests/run.sh`, 1546 checks and 719 docs examples, byte
  for byte; among them the language server driven as an editor drives it,
  each new request played. PostgreSQL's checks run where there is a
  server: on Linux in CI, and in Docker on a Mac.
- **`verity-lume`**: its own tests and its check, built and run on the
  release installed from a clean copy, and its Docker image built on it;
  the hints read over its modules.
- **The benchmarks**, all within budget.
- **Installed from a clean copy and run**; the extension packaged and
  installed in VS Code.

## 1.8.0 — a service in a container, its changes as they happen, and letting go

Four milestones after 1.7.0 (165–168). `verity-lume` went into a Docker
image beside PostgreSQL, with a `fly.toml`; it came to note each change to
its masters as Verity's outbox does, and to send each as it happens to its
dashboard; and what a value holds — a connection, a listener, a server —
came to be let go with its last copy, as Rust lets an `Arc`'s value go.
The `log` package is settled. Nothing settled has changed but for the
faults below.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.8.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.8.0"`; `http`, `json`, `postgres`, `csv`,
`crypto` and `log` are at 1.8.0.

### Settled in this release

- **The `log` package** (a preview since 1.6), with its fields any value
  that can be JSON, `[(Str, json.ToJson)]` — `[("status", 200), ("path",
  req.path)]` — since milestone 165; a JSON line writes a number as a
  number. `verity-lume` wrote every line of its log with it, in a
  container and out. A line with no fields still says `[]`, as a Lume
  function is given every argument.

### New, and settled with what they belong to

- **`Server.close_on_signal`** (`http`): the server closes when the
  program is told to stop — SIGTERM, as Docker, Fly and systemd send, or
  Ctrl-C — so `requests` and `incoming` end and the program finishes what
  it is answering; a second signal ends it at once.
- **`Server.open?`**: false once the server is closed, by `close` or a
  signal, for work beside it to stop with it.
- **`Reply.secure_cookies`**: each cookie the reply sets goes back only over
  HTTPS, for a service behind a proxy that has TLS.
- **`Opened`'s timeout is for each piece of the body**, as for the status
  and headers, not for all of it: a stream that sends something that often
  is read as long as it goes on. It ended any body still coming after 30
  seconds.
- **A tuple may hold an interface value in one of its places**, as `(Str,
  ToJson)`, and a list of them: written out, added with `+` and `+=`,
  pushed, and from a list of plain values or plain tuples where these are
  wanted, each item boxed as it is passed. `None` or `[]` alone in such a
  place is refused, saying to name it with its type.
- **A struct's `shared var` field is changed through any copy** — assigned,
  `+=`, from outside the struct or in a method whose `self` is read-only —
  and read from outside it, each under its lock.
- **What `http`, `postgres` and `csv` hold is let go with the last copy of
  the value holding it**: a `Db`'s connections, a `Listener`'s, a server's
  socket, a body not read, a file `csv.each` was reading when its loop
  stopped early. A request let go unanswered is answered `500` at once;
  a transaction's `Db` let go without `finish` is undone, and its
  connection goes back clean.
- **`lume build -o out/bin/app`** makes the folder when it is not there, as
  cargo does.

### Previews, new in this release

Each says why in [what is settled](docs/stability.md#previews).

- **Server-sent events** (`http`): `req.respond_events(events)` sends
  `http.event(data)`s, `.named` and `.with_id`, each as it is made, with
  `http.ping()` for a quiet while; `Opened.events` reads them at the other
  end, as a browser's `EventSource` does.
- **`LISTEN` and `NOTIFY`** (`postgres`): `db.notify(channel, payload)`
  sends a notice — in a transaction, when it is kept — and
  `postgres.listen(url, channels)` hears each as it is sent, with
  `wait(ms)`, `notices` and `close`.
- **`Held`**, what a package's Rust keeps, shared by every copy of the
  value holding it and let go with the last: `lume_handle(lume_hold(x))`
  in a `rust:` block, `h.id` its number. `Held(...)` in Lume is refused; a
  program's own `Held`, a type or a variant, takes the name.

### Still previews

- **Signed values**, `crypto.sign` and `crypto.unsign`, and **another
  origin**, `http.preflight` and `Reply.allow_origin`: nothing but an
  example has used them yet.

### Fixed

Each was in 1.7.0.

- `xs += ys` on a list — a local, a field, a `shared var` — had Lume ask
  Rust for a `+=` that `Vec` does not have, and rustc refused. It adds the
  items in place, as `xs = xs + ys` already did.
- A list of plain values where a list of interface values is wanted — a
  `[Int]` given for a `[ToJson]` — had rustc refuse the program; each item
  is boxed as it is passed.
- A reply that set two cookies sent only the second: of two headers with
  one name only the later is sent, but `Set-Cookie` is one for each cookie,
  and every one is sent now.
- `respond_parts` held the parts until 8 KB of them had come (tiny_http's
  own writer); each is sent as it is made.
- A program whose `main` had returned waited for ever for a task still
  running that waits without `await`. It ends with `main`, as Rust's
  threads do, and as a task that awaits already did.
- A `for` over an async sequence that stopped early, with `break`, held the
  sequence until its function returned; it is let go as the loop ends, so
  an HTTP body's connection closes then.
- A `shared var` field of a struct, assigned or read from outside it,
  reached rustc, and asked for `var` it did not need.
- A request a handler dropped unanswered kept its client waiting until the
  program ended; a transaction let go unfinished gave its connection back
  still in the transaction.

### How it was checked

- **The suite**: `tests/run.sh`, 1545 checks and 719 docs examples, byte
  for byte, on Linux, macOS and Windows (where twelve that drive Unix
  programs as Unix has them are left out). PostgreSQL's checks run where
  there is a server: on Linux in CI, and in Docker on a Mac.
- **`verity-lume`**: its own tests and its check — an event stream heard
  while its client works among them — built and run on the release
  installed from a clean copy; its Docker image built on it.
- **The benchmarks**, all within budget.
- Installed from a clean copy and run.

## 1.7.0 — what a web app was built on, settled

Five milestones after 1.6.0 (159–162 and 164). `verity-lume`, the
Verity-style web app over Lume and PostgreSQL, grew a master's history and
undoing a merge, survivorship, a health plan's ids and all sixteen of the
SOW's rules, and data-quality rules, on 1.6.0 as it was released: four
milestones of an app, and one fault in the compiler, fixed here. Then each
preview was looked at against what that app made of it, and most of what
1.4 to 1.6 added is settled. Nothing settled has changed.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.7.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.7.0"`; `http`, `json`, `postgres`, `csv`,
`crypto` and `log` are at 1.7.0.

### Settled in this release

A program that works with these keeps working across 1.x
([what is settled](docs/stability.md#settled)). None has changed since
1.6.0; each was used by `verity-lume` for what it is for.

- **The `csv` package** (a preview since 1.4): `csv.read`, `parse`, `rows`,
  `each`, `Sheet`, `write`, `line`, `field`. `verity-lume` reads every file a
  steward loads with `csv.each`, a row at a time, a million rows in 40
  seconds, and writes its export with `csv.line`.
- **Serving files** (since 1.5): `http.serve_file`, `http.serve_app`,
  `http.content_type`, `Reply.with_file`. `content_type` may come to know
  more kinds of file.
- **Cookies for a server**: `Incoming.cookie`, `Reply.set_cookie`,
  `Reply.clear_cookie`, which signing in and out are made of. A cookie is
  set `HttpOnly`, `SameSite=Lax` and for `/`; more of its attributes, as
  `Secure`, may come as steps of their own.
- **Uploads and answers made as they are sent**: `Server.whole_bodies`,
  `Incoming.save_parts`, `save_body`, `respond_parts`, `body_left`,
  `upload?`, `Part`, and `Request.with_upload` for a client and a test.
- **The `crypto` package**, but for signed values: passwords, hashes,
  tokens, `crypto.equal`, encodings.
- **`Db.each` and `Db.migrate`** in the `postgres` package: a query's rows
  as they arrive, and SQL files applied once each. The table
  `lume_migrations` is the package's own.
- **JSON from a type's fields**: `to_json`, `from_json` and `from_json_at`,
  how each kind of field and variant is written, and the `…_at` readers,
  `list_at`, `map_at`, `opt_at` and `within`. `verity-lume`'s API answers
  and reads its types with them, a hundred calls. A way to name a field
  differently in JSON may come, as a form of its own.

### Still previews

Each says why in [what is settled](docs/stability.md#previews).

- **The `log` package.** Every field is a `Str`, so a JSON line writes a
  number as text — `"ms": "41"` — which a log store cannot add up; and a
  line with no fields still needs `[]`. Both may change.
- **Signed values**, `crypto.sign` and `crypto.unsign`: nothing has used
  them yet, and a value that should stop being good after a while, a
  session say, may want a place in their shape.
- **Another origin**, `http.preflight` and `Reply.allow_origin`: nothing
  but an example has used them, as a page served by its own service needs
  neither.

### Fixed

- A struct holding a crate's type that has no `==` — a `regex.Regex` —
  inside an optional value, a list, a tuple or a map, `pattern:
  regex.Regex?`, had Lume ask Rust to compare it, and rustc refused. It is
  compared by its other fields, as a struct holding the type itself already
  was. `verity-lume`'s data-quality rules found it
  (`corpus/m162/a01_crate_type_inside`).

### How it was checked

- **The suite**: `tests/run.sh`, 1534 checks and 716 docs examples,
  byte for byte, on Linux, macOS and Windows (where eleven that drive Unix
  programs as Unix has them are left out). PostgreSQL's checks run where
  there is a server: on Linux in CI, and in Docker on a Mac.
- **`verity-lume`**: its own tests and its check, built and run on the
  release, and its pages in a browser.
- **The benchmarks**, all within budget.
- Installed from a clean copy and run.

## 1.6.0 — logins, uploads, JSON from a type's fields, and a million records

Nine milestones after 1.5.0 (150–158), each made for what `verity-lume`, a
Verity-style web app over Lume and PostgreSQL, needed next: logins, then
JSON for its API, uploads and a file loaded in batches, a database's rows
as they arrive, migrations and a log, and then a million records through
it, which found faults that are fixed here. Every new part is a preview;
nothing settled has changed.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.6.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.6.0"`; `http`, `json`, `postgres`, `csv`,
`crypto` and `log` are at 1.6.0.

### Previews

Their shape may change in a 1.x release ([what is settled](docs/stability.md#previews)).

- **The `crypto` package**, what an app's logins and keys need:
  `crypto.hash_password` and `crypto.verify_password` (argon2id),
  `crypto.sha256`, `crypto.sha512` and `crypto.hmac_sha256`, random tokens
  from the operating system (`crypto.token`, `crypto.random_int`), base64
  and hex, `crypto.equal` for secrets in constant time, and values signed so
  they cannot be changed unseen (`crypto.sign`, `crypto.unsign`).
  [Crypto](docs/reference/crypto.md).
- **Cookies for a server.** `req.cookie(name)` reads one the
  browser sent; `.set_cookie(name, value, max_age)` sets one, `HttpOnly`
  and `SameSite=Lax`, and `.clear_cookie(name)` forgets it.
  [HTTP](docs/reference/http.md#serving).
- **JSON from a type's fields.** In a program that uses the
  `json` package, a struct or enum whose fields can all be JSON has
  `to_json` and `T.from_json(doc)`, with nothing declared: objects keyed by
  field name, a plain enum as a snake-case string, an enum with fields as
  an object with its variant under `kind`. A read that fails says where:
  `` `address.zip` is a number, not a string ``. A type's own methods win,
  and a type that gets none is told why when one is called.
  [JSON](docs/reference/json.md#a-types-json-from-its-fields).
- **Uploads, long bodies, and answers sent as they are made.** A
  server that reads `whole_bodies(up_to)` leaves an upload, and any longer
  body, for `req.save_parts(dir, most)` — a form's files written to disk as
  they arrive, byte for byte, and its values kept — or `req.save_body(path,
  most)`; past `most` it is an `Error` and nothing is left. `http.listen`
  reads every body whole, as before. `req.respond_parts(reply, parts)` sends
  a body made by a generator, in chunks: an export never held whole.
  `Request.with_upload(fields, files)` sends a form with files, each read
  as it is sent. `http.preflight` and `Reply.allow_origin` answer a page of
  another origin. [HTTP](docs/reference/http.md#uploads-and-long-bodies).
- **`csv.each(path)`**, a file a row at a time as it is read,
  never held whole: 200,000 rows in 0.13 s and under 2 MB. Each row comes
  with the line it starts on. [CSV](docs/reference/csv.md#a-file-a-row-at-a-time).
- **`db.each(sql, params)`**, a query's rows as they arrive, a few
  hundred at a time, never all held: 200,000 rows in a tenth of a second
  in 8 MB. A loop stopped early lets the connection go at once; a
  statement inside the loop that would wait for it forever is an `Error`.
  [PostgreSQL](docs/reference/postgres.md#rows-as-they-arrive).
- **`db.migrate(dir)`**: the SQL files in a folder, each run once,
  in order, in a transaction of its own, noted with a checksum; one changed
  after it was applied is an `Error`, and one that fails is undone.
  [PostgreSQL](docs/reference/postgres.md#migrations).
- **the `log` package**: `log.info(message, fields)` and its
  levels, `log.with(fields)` for a logger with fields of its own,
  `LUME_LOG` for the least written, and `LUME_LOG_FORMAT=json` for JSON
  lines. [Log](docs/reference/log.md).

### Changed

- **Quicker: the `postgres` package keeps each statement prepared**, one
  table of them a connection, where it prepared it each time it ran:
  planning a query can take longer than running it. A row at a time into a
  million records went from 178 to 319 a second. `batch` forgets them, as
  SQL that changes the tables does, and a statement whose table changed
  under it is prepared afresh.
- **The `json` package**: maps with text keys have `to_json` (an object),
  and values are read where they are with `json.str_at(v, at)` and its
  kin, which `need_str` and the rest now use.
- **`flat_map` is a chain**, as `map` is: each item's list is made as it is
  walked, so `db.copy(target, people.flat_map { ... })` never holds every
  row at once. Where a list is wanted it is one, as before.

### Fixed

- **Five faults the last milestones found**, each of which Lume let
  through to rustc, or explained wrongly:
  - a parameter or binding named as a function the code calls —
    `batch(db, batch)` — hid the function in the Rust Lume writes;
  - in a function giving an `Iterator`, the lists in a tuple of an earlier
    statement came out as iterators;
  - a name read off a tuple, `out.stdout`, was not refused: it is now, with
    how a tuple's parts are named;
  - `parts[0].to_int?` said `?` was given an `Int`; it says the item may be
    absent, as the call without `?` does;
  - `r: Int or Error = if ok: Ok(1) else: Error("no")` was refused, its
    branches said to differ; the type wanted says what they are, as a
    function's result type does at its end.
- A chain handed to a method that takes an `Iterator` —
  `db.copy(target, people.map { ... })` — was worked out whole before the
  call, so a million rows were held at once. It is walked as the method
  takes it, as a function's argument already was.
- A program importing a Rust crate that a package it uses
  imports too — `import rust.sha2` beside the `crypto` package — named the
  crate twice in the `Cargo.toml` Lume writes, which Cargo refused. It is
  named once.
- A function named as a Rust crate the file imports —
  `def base64` beside `import rust.base64` — reached rustc. A crate's own
  name needs no `use` in the Rust Lume writes, and has none now.

### How it was checked

- **The suite**: `tests/run.sh`, 1533 checks and 716 docs examples,
  byte for byte, on Linux, macOS and Windows (where eleven that drive Unix
  programs as Unix has them are left out). PostgreSQL's checks run where
  there is a server: on Linux in CI, and in Docker on a Mac.
- **`verity-lume`**: its own tests and its check, its pages in a browser at
  a desk's width and a phone's — signing in, loading a file, fixing a row
  in quarantine — and a million records loaded and a file of 10,000 read
  into them (`verity-lume/docs/SCALE.md`).
- **The benchmarks**, all within budget.
- Installed from a clean copy and run.

## 1.5.0 — serving a web app, and a fix for macOS

Three milestones after 1.4.1 (147–149). A Lume service can serve a web app
built with React, Vue or any tool, as a preview, and a program rebuilt on
macOS is no longer killed as it starts. Nothing settled has changed.
`verity-lume`, a Verity-style web app over Lume and PostgreSQL, is built
on both.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.5.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.5.0"`; `http`, `json`, `postgres` and `csv` are at
1.5.0.

### Preview: serving files

Its shape may change in a 1.x release ([what is settled](docs/stability.md#previews)).
[HTTP](docs/reference/http.md#serving-files) describes it.

- `http.serve_file(root, req)` answers a `GET` or `HEAD` with the file of a
  folder the path names, and `http.serve_app(root, req)` with the folder's
  `index.html` for a page's path that names none, as an app with routes of
  its own wants. Each with its `Content-Type`, an `ETag` and a `304`, and a
  year's caching for a name with a build's hash in it; never a path outside
  the folder, a hidden file, or another method.
- `Reply.with_file(path, content_type)` sends a file as it is on disk,
  images and fonts too.
- `examples/static_files/` serves a folder to its own client.

### Fixed

- **On macOS, a program rebuilt after an earlier build of it had run could
  be killed as it started**, and `lume run` ended with exit 1 and no word.
  The build was written over the old file, whose code signature macOS
  remembered; it is put in place as a new file now.
- **A program a signal stops** is named, with the signal:
  ``error: `.lume/main` was stopped by signal 9 (killed)``, and `lume run`
  and `lume test` exit 128 + its number, as a shell does. It was exit 1,
  silently.
- `examples/mdm/`'s review cards wrap a long rule's name on a narrow screen.

### How it was checked

- **The suite**: `tests/run.sh`, 1521 checks and 716 docs
  examples, byte for byte, on Linux, macOS and Windows (where eleven that
  drive Unix programs as Unix has them are left out). PostgreSQL's checks
  run where there is a server: on Linux in CI, and in Docker on a Mac.
- **`verity-lume`**: its own tests, and its pages in a browser, at a
  desk's width and a phone's; a program rebuilt while an earlier build of
  it ran started as it should.
- **The benchmarks**, all within budget.
- Installed from a clean copy and run.

## 1.4.1 — the right `csv` from git

A fix. Nothing else changed: the packages are as they were in 1.4.0.

```sh
cd lume && git fetch --tags && git checkout v1.4.1 && ./install.sh
```

Take the packages with `tag = "v1.4.1"`.

### Fixed

- **`csv = { git = "https://github.com/Luxubu/lume", tag = "v1.4.0" }`
  took the wrong package**: `examples/csvq/csv/`, lunch 22's, which is
  named `csv` too, and has no `write`. A package in a repository is the
  shallowest of its name now, folder level by folder level, so
  `packages/csv` is found before an example's own; of two at one level,
  the one in `packages/`.
- **A checkout of a package from git** was once refused by git as changed
  under it, while another fetch wrote to the cache; it is copied now, not
  hardlinked.

### How it was checked

- The suite, with a repository holding two packages of one name in
  `tests/git_packages.sh`.
- `http`, `json`, `postgres` and `csv` taken from GitHub at the tag, each
  used against PostgreSQL.

## 1.4.0 — PostgreSQL, settled

Seven milestones after 1.3.0 (139–145). The `postgres` package, a preview
in 1.3, is settled, with what a whole service built on it found missing:
lists, milliseconds, transactions inside transactions, optional values as
parameters. The `csv` package is new, as a preview. The language grows
what that service wanted: `where` bounds on an `extend`, `try_map`,
`and_then`, assigning a tuple's parts, and blocks that may give away what
they close over. `examples/mdm/` is the service: a slice of Verity, with a
steward's web page.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.4.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.4.0"`; `http`, `json`, `postgres` and `csv` are at
1.4.0.

### Settled in this release

- **The `postgres` package**: `connect`, `pool`, `Db` and its statements,
  `transaction`, `copy`, `Row` and its readers, the parameters, `Value`. A
  `Value` may gain variants as more of PostgreSQL's types are read; the
  words of an `Error` are not promised. Its changes since 1.3.0, each
  listed here under **Preview:**, are the last.

### Preview: the `csv` package

Its shape may change in a 1.x release ([what is settled](docs/stability.md#previews)).
[CSV](docs/reference/csv.md) describes it.

- `csv.read(path)` and `csv.parse(text)` give a header and rows, as RFC 4180
  has CSV: quoted fields keep their commas, quotes and line breaks, `\r\n`
  and a byte-order mark are read, and what is not CSV, or a row of the wrong
  length, says on which line.
- `csv.write`, `csv.line` and `csv.field` write it back, quoting only where
  they must, so what `write` writes `parse` reads back as it was.

### What is new

- **`where` bounds on an `extend`**: `extend T? with Show where T: Show:`,
  and `extend (A, B) with Show where A: Show, B: Show:`, for targets with no
  brackets to write a bound in, as Rust's `impl<T: Show> Show for
  Option<T>`. Where a bound is not met, the method is not there, and the
  message — at a call, or at a generic function's bound — says which.
- **`json`: an optional value is `ToJson`**, `None` as `null`. A program
  with an `extend` of its own of optionals with `json.ToJson` now overlaps
  it, and is refused, as two Rust impls would be; none of the 880 review
  programs of 1.3 has one.
- **`xs.try_map { |x| ... }`**: each item through a block that may fail,
  giving every value or the first failure, as Rust's `collect` into a
  `Result`. Its block may use `?` and `return`, and a plain value at its end
  is the implied `Ok`.
- **`and_then`** on a `T?` and on a `T or Error`: the next step, with a
  block that may itself give `None` or fail, `?` in it as in `try_map`'s.
- **`(a, b) = (b, a)`**: when every name is a `var` already, the parts are
  assigned to them, as Rust's destructuring assignment. A mix of names old
  and new, or one that is not a `var`, is refused, saying which.
- **`return` in a block that gives back a `T or Error` or a `T?`** leaves
  it with its value, as in a function.
- **`Error("...")` wherever a `T or Error` is wanted** — an argument, a
  typed binding, a list's item — is the failure, as a plain value is `Ok`.
- **A block a function calls at most once may give away what it closes
  over**, an iterator say, as Rust's `FnOnce` may. Handed to a function that
  may call it more than once, it is refused, saying so.
- **`s[i] == Some("-")`**: a one-character literal is a `Char` inside `Some`
  too, on either side.
- **`examples/mdm/`**: a slice of Verity, a master-data service — SSNs
  hashed, records matched under Verity's rules, joined into master records
  in PostgreSQL, a steward's review queue, records added one at a time, and
  a web page. Its `FINDINGS.md` says what building it found.

### Preview: `postgres`, before it settled

- **Lists**: `["a", "b"].sql` and `ids.sql` are arrays, for `= ANY($1)` and
  for array columns, in parameters and in `copy`; `row.strs`, `row.ints`
  and `row.list` read them back.
- **A fraction of a second**: `postgres.time_ms` and `row.time_ms`; `time`
  stays in seconds. A `Value.Time` holds microseconds, as PostgreSQL does.
- **An optional value is a parameter**, `None` as `NULL`: `nickname.sql`.
  `postgres.maybe` stays, for a `Value?` and for `NULL` alone.
- **A transaction undone at its end for a failed statement** says so,
  ``a statement in the transaction failed, so all of it was undone``, or,
  inside another, ``... the transaction inside failed, so that part was
  undone``; both began `` `COMMIT`: ``.
- `copy` is a `transaction` around its rows, so inside a transaction it is
  a part of it, as `transaction` is.

### Fixed

- Each of these reached rustc:
  - a `?` in `or_error`'s message;
  - `find` on a text's `lines`;
  - a plain value passed for a `T or Error` or `T?` parameter that is not
    `Copy`, or to a generic function's;
  - a plain value bound to a typed `T or Error`;
  - a module named as one of Rust's words, `box`, `type`, `std`;
  - a list of a program's own type, where an `extend`'s bound was not met.
- A program using one version of a crate, while a package's crates use
  another, could not read its own.
- `{ |(k, v)| ... }` now says to write `{ |k, v| ... }`.

### How it was checked

- **The suite**: `tests/run.sh`, 1519 checks and 716 docs
  examples, byte for byte, on Linux, macOS and Windows (where ten that drive
  Unix programs as Unix has them are left out). PostgreSQL's checks run
  where there is a server: on Linux in CI, and in Docker on a Mac.
- **Review round twenty-eight** (`corpus/m144/`): thirty programs by three
  reviewers from the docs alone; 52 guesses, 20 of 23 right on the first
  run, no leak to rustc, and every PostgreSQL program right as worked out
  by hand.
- **`examples/mdm/`'s page**, tried in a browser at a desk's width and a
  phone's.
- **The benchmarks**, all within budget.
- Installed from a clean checkout and run.

## 1.3.0 — PostgreSQL, as a preview

Six milestones after 1.2.1 (133–138). The `postgres` package, for
PostgreSQL, is new, as a preview: a service built on it, a slice of a real
one, found what it needed, and a review round found five faults in it,
each fixed. Nothing settled has changed.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.3.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`, and on a Mac `docs/macos.md`. Take the
packages with `tag = "v1.3.0"`; `http` and `json` are at 1.3.0, as they
were in 1.2, and `postgres` is at 0.1.0.

### Preview: the `postgres` package

Its shape may change in a 1.x release, each change listed here under
**Preview:** ([what is settled](docs/stability.md#previews)).
[PostgreSQL](docs/reference/postgres.md) describes it.

- **`postgres.connect(url)`**, and **`postgres.pool(url, size)`** for
  connections that run statements at once, each on a thread of its own, as
  much from async code as from plain. TLS as libpq has it, from `sslmode`
  in the URL. The password is `***` in every message.
- **`execute`, `query`, `query_one`, `query_opt` and `batch`**, with `$1`
  parameters beside the SQL — `"Ada".sql`, `36.sql`, `postgres.data(doc)`,
  `postgres.maybe(v)`, `postgres.decimal(digits)`, `postgres.time(seconds)`
  — each sent as the type the server asks for, or an `Error` naming `$n`.
- **Rows read by column name**: `int`, `float`, `str`, `bool`, `json`,
  `time`, and an `opt_` form of each for `NULL`; `uuid`, `numeric` (exact,
  as its digits), `timestamp`, `timestamptz` and `date` among the types.
- **`db.transaction { |tx| ... }`**, kept together or undone together. A
  statement that fails undoes it all, even if the block goes on. A
  `transaction` or `copy` on `tx` is a part of it of its own.
- **`db.copy(target, rows)`**: rows loaded with `COPY`, from a list or a
  generator, in parts, all or none.
- Every `Error` names the statement and gives the server's own words.
- `examples/postgres_demo/` tries each part against a real server, which CI
  starts on Linux.

### What is new

- **`examples/mdm/`**: a slice of Verity's record matching, ported to Lume
  and run against PostgreSQL. It normalizes fields, compares them fuzzily,
  files records under block keys, scores pairs under Verity's rules, loads
  with `COPY`, and answers `POST /match`. Verity's own tests are ported
  with it. Its `FINDINGS.md` says what it found.
- **`s[i] == Some("-")`**: a one-character literal is a `Char` inside `Some`
  too, against a `Char?`, on either side, as it is bare against a `Char`.
- **A crate whose name has a dash** — `native-tls` — is `import
  rust.native_tls`, as Rust names it, and `[rust]` may name it either way.

### Fixed

- A block a module's function takes was given the module's types
  unqualified, so `tx` in `db.transaction { |tx| ... }` had no methods.
- `{ |(k, v)| ... }` is still refused, and now says to write
  `{ |k, v| ... }`.
- Found by the review round, in the `postgres` package before it was
  released:
  - a transaction whose block went on past a failed statement was given
    back as kept, though the server had undone it;
  - a `copy` or `transaction` on a `tx` committed the outer transaction
    there and then;
  - the password was shown in the `key=value` form and in a `?password=`;
  - `int` refused a whole `numeric` with a fraction of zeros, `5.00`;
  - four messages were worded wrongly.

### How it was checked

- **The suite**: `tests/run.sh`, 1476 checks and 707 docs examples,
  byte for byte, on Linux, macOS and Windows (where ten that drive Unix
  programs as Unix has them are left out). PostgreSQL's checks run where
  there is a server: on Linux in CI, and in Docker on a Mac.
- **Review round twenty-seven** (`corpus/m137/`): thirty programs by three
  reviewers from the docs alone; 55 guesses, 23 of 25 right on the first
  run, every refusal word for word, no leak to rustc.
- **The benchmarks**, all within budget.
- Installed from a clean checkout and run.

## 1.2.1 — two packages from one repository

A fix, and a guide. Nothing else changed: the `http` and `json` packages
are as they were in 1.2.0.

```sh
cd lume && git fetch --tags && git checkout v1.2.1 && ./install.sh
```

### Fixed

- **Two packages from one repository at one tag** — `http` and `json` from
  Lume's own, as `http.md` and the tutorial show them — failed: the second
  said it had no such tag. Each package had a copy of the repository of its
  own, and the second's was never fetched. There is one copy of each
  repository now, and one checkout of each commit, as `packages.md` always
  said; and a package named by a path beside it in that checkout, as
  `http` names `json`, is the same package, not one from two places.

### New

- **[Lume on macOS, for a real app](docs/macos.md)**: from nothing installed
  to a service built for release and run by `launchd`, every step done on a
  Mac. `install.md` says what macOS needs first, and to take a release's
  tag.

### How it was checked

- The suite, with a case of two packages from one repository in
  `tests/git_packages.sh`.
- The guide's steps, on macOS 26: Lume installed from a clean clone of its
  repository, a package with `http` and `json` from git, its tests, a
  release build, and the service answering `curl`.

## 1.2.0 — settled serving

Five milestones after 1.1.0 (128–132). Serving HTTP, the preview of 1.1, is
settled, unchanged: a whole service built on it found nothing to change.
Lunch 27 teaches it. Generators that are a loop around one `yield` run as
fast as an iterator written by hand. There are no previews.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.2.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`. Take the packages with
`tag = "v1.2.0"`; `http` and `json` are at 1.2.0.

### Settled in this release

- **Serving HTTP**: `http.listen`, `Server`, `Incoming`, `Reply`, as they
  were in 1.1. An `Incoming` and a `Reply` may gain fields, as a `Request`
  may: build a reply with `http.reply` and its steps.
- **`http.value(pairs, name)`**, the value of a name in a query or a form.

### What is new

- **Lunch 27, A small web service**: a café's orders, routes as a `match`,
  a `shared var` many requests share, forms and JSON, a program that is its
  own client, and tests with no network. The tutorial is twenty-seven
  lunches.
- **`examples/notes/`**: a notes service with a JSON store on disk, a task
  per request, JSON and form bodies, its own tests and client; its
  `FINDINGS.md` says what building it found.
- **A generator that is a loop around one `yield`** — names bound to plain
  values, then a `while` with one `yield` at its top — runs as a plain Rust
  iterator, with no coroutine, and does its work when, and in the order, it
  did. `bench/b7_generators` went from 130% of the same iterator written by
  hand in Rust to 100%.
- **A `Json` document is `ToJson`**, so a list of documents writes itself.
- **`LUME_CACHE_KEEP`** sets how many programs' builds the shared cache
  keeps (300); **`LUME_INCREMENTAL=0`** keeps no incremental state, a tenth
  of what a build leaves. The test suite sets the second, and with
  `LUME_CACHE_KEEP=50` needs under a gigabyte of disk.

### Fixed

- A method of `extend [T: I]` on a list of built-in values that are not
  `I` reached rustc; the bound is checked, and the error names it.
- A `() or Error` call that ends a branch at the end of a `() or Error`
  function was refused as dropped; it is the function's value, as on the
  function's own last line. A dropped one is named at its call.
- A guard reading a name that a list pattern inside another binds reached
  rustc.
- A docs example on `next_done` gave its tasks too little time apart for a
  busy machine.

### How it was checked

- **The suite**: `tests/run.sh`, 1443 checks and 706 docs examples, byte
  for byte, on Linux, macOS and Windows (where ten that drive Unix programs
  as Unix has them are left out).
- **Review round twenty-six** (`corpus/m131/`): thirty programs by three
  reviewers from the docs alone; 34 guesses, no wrong answer, and the one
  leak to rustc fixed. Every generator did its work where its author said.
- **The benchmarks**, all within budget.
- Installed from a clean checkout and run.

## 1.1.0 — serving

Six milestones after 1.0.0 (122–127), the first release under the 1.x
promise. Nothing that worked in 1.0 stops working. The `http` package can
answer requests now, as a preview, and has the URL and form helpers a
request and a server both need; the tutorial's longest lunch is three;
and a log parsed and summarised runs a fifth faster.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.1.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`. Take the packages with
`tag = "v1.1.0"`; the `http` package is at 1.1.0.

### Preview

**Serving HTTP**, the first preview since 0.8: its shape may change in a
1.x release, with each change listed here under **Preview:**.
`http.listen(address)` gives a `Server`; `accept`, `requests` and, in async
code, `incoming` give each request as an `Incoming` — its method, path,
query, headers and body, and `params` and `form` decoded — and
`req.respond(reply)` answers it once. `http.reply`, `http.reply_json`,
`.header` and `.with_body` build a `Reply`. Built on the Rust crate
tiny_http; `examples/http_server/` is a server and its own client.

### Settled in this release

- **URLs and forms** in the `http` package: `http.encode` and
  `http.decode` for a piece of a URL; `http.form` and `http.parse_form` for
  `a=1&b=two+words`; the request steps `.with_form(pairs)` and
  `.with_query(pairs)`, the second before a `#fragment`. Lunch 21 teaches
  them.

### What is new

- **The tutorial is twenty-six lunches.** Lunch 12 is three: 12,
  Generics; 13, Modules and packages, which makes a library package of
  your own and takes one from git; 14, Tests, which tests work that may
  fail and a package's tests. Lunches 13–24 are 15–26.
- **Faster, by copying less.** `match f(x):` takes apart the value the call
  gave; a list made in a chain — `to_list`, `sort_by`, a call's result — is
  walked without a copy of each item; `group_by`, `partition`, `sort_by`
  and `min_by` take their items one at a time; `first` and `last` of a
  list made just now give its item up; a map not needed again gives its
  entries to `to_list`. `bench/b8_logq` went from 200% of the same program
  in Rust to 155%.
- **A `for` over a list of tasks** walks the tasks themselves, so each can
  be awaited in turn; using the list after the loop is refused, saying so.
- **A method an optional or a result lacks** is named as missing, with the
  one meant — `is_error?`, `is_ok` and Rust's `is_err` for `error?` and
  `ok?`, `unwrap_or` for `or`, `map_err` for `map_error` — not that the
  value must be unwrapped first.
- **`http`: of two headers with one name, in any case, only the later is
  sent**, as `http.md` now says; `headers` keeps both, as you built it.
  ureq sent the later of two in the same case, both of two in different
  cases, and both of any beginning `X-`.

### Fixed

- A `for` over a list of tasks, `xs[i % xs.len] = xs.at(i) + 1`, and a
  list pattern inside another pattern each reached rustc.
- `await t` in a loop said `t` was used again below, when a later `for t
  in ...` named its own `t`.
- A stray `Error(...)` at the end of an `if` in a loop that ends a `() or
  Error` function was taken as the function's value, and left it. A loop's
  body is not the function's end; the line is refused, as such a line is
  everywhere else, by the rule for bugs in `stability.md`.
- Alternatives of `|` of different shapes point at the one that differs.

### How it was checked

- **The suite**: `tests/run.sh`, 1408 checks and 703 docs examples, byte
  for byte, on Linux, macOS and Windows (where ten that drive Unix programs
  as Unix has them are left out).
- **Review round twenty-five** (`corpus/m126/`): thirty programs by three
  reviewers from the docs alone, fourteen of them a server and its own
  client; 35 guesses, no wrong answer, and the one leak to rustc fixed.
- **The benchmarks**, all within budget.
- Installed from a clean checkout and run.

## 1.0.0 — the promise, for all of 1.x

Four milestones after 0.8.0 (118–121). Every part of Lume is settled, and
`docs/stability.md`'s promise now lasts across every 1.x release: a program
that builds on 1.0 builds, and does the same, on each 1.x after it, unless
a release before warns it about the form it uses. The means of that
warning was built and checked before anything needs it. A last review
round, the twenty-fourth, aimed at everything 1.0 promises rather than one
release's changes.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v1.0.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`.

### Settled

Everything `docs/stability.md` lists: the language, collections,
generators, files and folders, running programs and talking to them as
they run, tasks and async sequences, tests, packages, the `json` and
`http` packages, Rust crates, the commands, and what `lume check --json`
and `lume lsp` give editors and tools. **There are no previews.** Outside
the promise, for good: the VS Code extension, a tool beside the language;
the Rust Lume writes, and `rust:` blocks beside it; the words of messages;
speed.

The `json` and `http` packages are at 1.0.0 too; take them with
`tag = "v1.0.0"`.

### What is new

- **Deprecation warnings, ready before they are needed**: a method or a
  namespace's function on its way out is one line in
  `compiler/src/deprecated.rs`; while it is listed, a call of it works as
  the call of its new name and is warned about wherever it is written, with
  what to write and the release it goes in. Nothing is listed: nothing is
  going. The suite checks the warning with a test form.
- **A list pattern goes inside any other pattern**, as `patterns.md` always
  said: `Say([w])`, `Some([first, ..rest])`, `(cmd, ["hi" | "yo", ..])`,
  `[[a, b], [c]]`. Alternatives of `|` that name nothing may differ in
  shape and hold literals, as `("a", _) | (_, 2)`.
- The VS Code extension, the last preview, is outside the promise: a tool
  beside Lume, versioned with it, built on the protocol `lume lsp` speaks,
  which is settled. Lunch 24 is no longer a preview.

### Fixed

- By the rule for bugs in `stability.md`: in a `-> () or Error` function,
  an `Error(...)` on a line of its own that does not end the function left
  it, unlike in every other function, where it is refused; `errors.md`
  said it was thrown away. It is refused there too now, with the same
  message and fix: `return Error(...)`. One that ends a branch at the
  function's end is still its value, nested `if`s and `match`es included.
- A list pattern inside anything but a list matched on its own reached
  rustc.
- `xs.push(1)` inside `spawn:` on an outside `var` said `xs` was not a
  `var`; it says, as `xs = ...` does, that the task changes its own copy.
  A chain's list of methods in an error left out `at`.
- Two examples in the I/O reference used one folder, and the docs check,
  which runs examples side by side, could have one remove it while the
  other read it — as 0.8.0's own check on Linux did.

### How it was checked

- **The suite**: `tests/run.sh`, 1374 checks and 697 docs examples, byte
  for byte, on Linux, macOS and Windows (where ten that drive Unix programs
  as Unix has them are left out).
- **Review round twenty-four** (`corpus/m120/`): thirty programs by three
  reviewers from the docs alone, one for each settled part among them;
  42 guesses, no wrong answer, and the one leak to rustc fixed.
- **An audit** of every settled part against its page, and about fifteen
  places where two pages disagreed brought to one answer.
- **The benchmarks**, all within budget; `bench/BASELINE` holds 1.0's.
- Installed from a clean checkout and run.

## 0.8.0 — the last previews

Six milestones after 0.7.0 (112–117). Every part of Lume that was a
preview is settled now but one, the VS Code extension: the `http` package,
Rust crates, and what `lume lsp` and `lume check --json` give editors and
tools. On the way the language server learned to answer an editor on
Windows by the editor's own names for its files, integers crossing to a
crate learned to be checked, and a review round, the twenty-third, checked
it all.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.8.0
./install.sh
lume run examples/process_spawn.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`.

### Settled

`docs/stability.md` promises that a settled part does not break a working
program without a warning release first. Settled in this release:

- **The `http` package.** A `Request` and an `Opened` may gain fields: read
  them, but build a request with `http.request` and its steps.
- **Rust crates**: `import rust.<crate>`, `[rust]` in `lume.toml`, how a
  crate's types are read — now a table in `docs/reference/crates.md` —
  builders, and `lume crate`. **A `rust:` block stays outside the promise
  for good**, as the Rust Lume writes does.
- **For editors and tools**: the fields of `lume check --json`, written down
  field by field, and the protocol `lume lsp` speaks. What a hover or a
  completion says is not promised, as no message's words are.

Lunches 19 and 23 are no longer previews. The one preview left is the VS
Code extension.

### What is new

- **A body sent as it is made**: `.with_file(path, content_type)` sends a
  file as it is read, never held whole; `req.send_parts(parts)` sends a
  sequence's parts in chunks as it makes them.
- **An async sequence has `join`, `max`, `min`, `max_by`, `min_by`, `sort`,
  `sort_by`, `last` and `reverse`**: what needs every item keeps them, as
  `.to_list` would, and gives what a list's would.
- **`LUME_LSP_LOG=<file>`** makes the language server write what it reads,
  checks and publishes, and why it stops.
- **Warnings come in the order they are written**, whatever found them.

### Fixed

- On Windows, `lume lsp` published diagnostics under a uri of its own
  making, not the one the editor opened a file by (`file:///d%3A/...` from
  VS Code); it answers by the editor's own now. This is what kept the
  suite's language-server test off Windows, which runs there again.
- An `Int` handed to a crate's narrower integer was cast — 300 for a `u8`
  became 44 — and a returned `u64` past `Int`'s largest wrapped; both are
  checked now, as Rust's `TryFrom` is, a list of them item by item, and a
  value that does not fit stops the program on its line.
- `xs == []` with a list of `Str` reached rustc.
- `lume check --json main.lume`, the file after the option, said there was
  no file.
- A request given two bodies sent two `Content-Type` headers; a missing
  file's `Error` did not name the method and URL.
- `lume lsp` stopped at a message it could not read; it passes over it.
- A program's output whose reading failed ended without a word.
- `lume fmt` moved a comment between or after a chain's steps.
- `.uniq` on an async sequence said it could not be printed, not that it
  has no `uniq`.

### How it was checked

- **The suite**: `tests/run.sh`, 1338 checks and 696 docs examples, byte
  for byte, on Linux, macOS and Windows.
- **Review round twenty-three** (`corpus/m116/`): thirty programs by three
  reviewers from the docs alone, with nothing run; no wrong answer, and
  what reached rustc fixed.
- Installed from a clean checkout and run.

### Previews

No preview changed shape. Three were settled; the VS Code extension
remains.

## 0.7.0 — settling

Six milestones after 0.6.0 (106–111). Lume runs on Windows now, warns
about names it is given and never reads, and settles what 0.5 introduced:
async sequences — which an interface may now require — and programs run
alongside, with `Child`'s edges tried and written down. A review round,
the twenty-second, checked it all.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.7.0
./install.sh
lume run examples/async_interfaces.lume
```

It needs a Rust toolchain (<https://rustup.rs>). On Windows, run it from
Git's bash. See `docs/install.md`.

### Settled

`docs/stability.md` promises that a settled part does not break a working
program without a warning release first. Settled in this release, with
nothing in their shape changed:

- **Async sequences**: async generators, their chains and the methods that
  wait for their items, and `async Iterator[T]`. Lunch 17 is no longer a
  preview.
- **`Process.spawn`, `Process.spawn_in` and `Child`**, after each of
  `Child`'s edges was tried and written down: a write after the program
  ended is an `Error`; `wait` gives the same code each time; `kill` after
  the end keeps the code it ended with; a `Child` let go of runs on, as in
  Rust. Lunch 18 is no longer a preview.
- **`async test`.**

What is left a preview: the `http` package, the Rust bridge, and editor
support.

### What is new

- **Tested on Windows**: the suite runs on Linux, macOS and Windows for
  every push. Ten checks that need Unix programs as only Unix has them —
  Windows' own `sort` comes first, it has no signals, and Git's tools drop
  a newline inside an argument — are left out on Windows, and the suite
  says so.
- **Unused names are warned about**, as Rust's `unused_variables` lint
  does: a local given a value and never read, a parameter, a `for`
  variable, a block's parameter, a name a pattern binds. A name beginning
  with `_` says it is meant, and `_` may stand more than once among a
  block's, a `for`'s or a function's names (`{ |_, v| v }`). Warnings never
  stop a program; Lume's own examples and docs have none.
- **An interface may require an async generator**: `async def items ->
  Iterator[T]`, or `def items -> async Iterator[T]`, written by each type
  that fits — the gap 0.5.0 listed. A default one written in the interface
  is refused, with what to write instead.
- **`await c.read(n)` never cuts a character in two.**

### Fixed

- On Windows: a built program is `name.exe`; messages write paths with
  `/`; a missing file is told in the same words as elsewhere, `No such
  file or directory (os error 2)`; `kill` makes a program give `-1`;
  fetching a package from git no longer fails on the `\\?\` Windows puts
  before a path; the language server reads and writes `file:///C:/...`;
  the build cache is found without `HOME`; `http` says "timed out".
- A pipe read that was only interrupted ended a program's output.
- A type with an async generator method did not fit a generic interface
  requiring one, and reached rustc; a generic interface whose `T` appears
  only in `async Iterator[T]` was refused as never using it.
- A `() or Error` function could not end with a call giving `() or Error`,
  as `= child.write(...)`.
- `await c.receive?` was refused, where the `?` belongs to the `await`.
- A program with a generator could not `extend [Str]` with an `items` of
  its own: Lume's own `Iterable` was given to lists unasked.
- `lume fmt` wrote `{ |_| x }`, a block that ignores its item, as the
  shorthand `(x)`, which means something else.
- A program with its own type named `Fn` hid Rust's `Fn` trait from the
  code Lume writes, and reached rustc.

### How it was checked

- **The suite**: `tests/run.sh`, 1307 checks and 695 docs examples, byte
  for byte, on Linux, macOS and Windows.
- **Review round twenty-two** (`corpus/m110/`): thirty programs by three
  reviewers from the docs alone, with nothing run; no wrong answer, no
  rustc error, all seven refusals predicted word for word, and 27 of 30
  as predicted after the fixes.
- Installed from a clean checkout and run.

### Previews

No preview changed shape. Settling moved three out of the list; the
`http` package, the Rust bridge and editor support remain.

## 0.6.0 — kinder when it breaks

Eight milestones after 0.5.0 (98–105). Lume got ready to be taught: a
tutorial, *Lume, a Lunch at a Time*, tried by three beginners; a promise of
what is settled; and a program that goes wrong now says where, in Lume's
words. Tests got the care the docs get, and can test async code. Two
review rounds — the tutorial's dry run and round twenty-one — checked it.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.6.0
./install.sh
lume run examples/chains_over_lines.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is new

- **A tutorial**: *Lume, a Lunch at a Time*, in `docs/tutorial/` — 24
  chapters, each about an hour, from a first program to a language-server
  client, with exercises and answers. Every example in it is run by the
  test suite, its tests included.
- **What is settled**: `docs/stability.md` says which parts of Lume are
  settled and which are previews, and promises that a settled part does not
  break a working program without a warning release first. From here on, a
  change to a preview is listed in an item beginning **Preview:**, and a
  coming change to a settled part in one beginning **Changing:**.
- **A program that stops says where**: `xs.at(9)`, `!` on a failure, a
  division by zero, an overflow or an `assert` name the file and line they
  stopped on, and show the line, as a compile error does — the line it
  happened on, in a method, a block, a generator, a module, a task, or a
  step of a chain. Rust's "index out of bounds" reads `no item at 7 — the
  list has 3`, and a failed `assert` outside a test `assert failed: ...`.
- **A task that stops is told where it is awaited**, in the form of any
  other stop, so what a program prints does not depend on when its tasks
  stop. One never awaited is told when the program ends.
- **A chain over several lines**: a line starting with `.name` continues the
  line above, so a long chain can put one step on each line, with comments
  and blank lines between them. `lume fmt` keeps it so.
- **Structs with no fields**: `struct Marker` alone, or a struct whose block
  has only methods — a type that is all behaviour, made with `Marker()`, as
  Rust's unit structs.
- **`async test`** *(preview)*: a test that can `await`, run on its own
  tokio runtime, as Rust's `#[tokio::test]`.
- **`lume test file.lume name`** runs only the tests with `name` in theirs,
  as `cargo test name` does. A failing test names its file as it was
  given, and its line for any stop, not only an `assert`.
- **A Tests page** in the reference.
- **Tested on Linux**: the suite runs on Ubuntu and macOS for every push,
  with the newest stable Rust.

### Refused, with a message

- `price = price`, which changes nothing — the help says `self.price =
  price` when a field has that name. It compiled before.
- A keyword used as a name, called one.
- A line starting with `.` that begins a block, after `:`, `do` or `do |x|`.
- `struct Marker:` with nothing under it — the help says to drop the `:`.
- `await` in a plain `test`, with the `async test` to write.

### Fixed

- A list or map literal of values behind an interface reached rustc when
  given to a field, a parameter or a function's result.
- With Rust 1.99, a program whose interface has an `async` method that can
  fail did not compile: the prelude's types were private.
- An `async def` call printed, put in text or in a list without `await`
  reached rustc.
- A `Char` as the key of a `{Str: Int}` map reached rustc.
- `take` and `skip` with a negative count wrapped around.
- `-> async Iterator[T]` on an async generator broke its callers.
- Each side of an `assert` comparison is worked out once, as `assert_eq!`
  does: a failed `assert it.next == Some(1)` showed the item after the one
  compared, and an `await` on a side did not compile.
- Better help for a missing `await` inside a task or a plain `def`, a
  statement after a one-line `spawn:`, `+=` on a task's copy of a name, and
  a field named as an interface's method.

### How it was checked

- **The suite**: `tests/run.sh`, 1273 checks and 693 docs examples, byte
  for byte, on Linux and macOS. The docs check now also runs the indented
  examples under list items, and `lume test` on every example with tests.
- **The tutorial's dry run** (milestone 99): three reviewers worked through
  all 24 lunches as Python programmers new to Lume, typing every example
  and doing every exercise; what they found is fixed (`corpus/m99/`).
- **Review round twenty-one** (`corpus/m104/`): thirty programs by three
  reviewers from the docs alone, with nothing run; after the fixes all
  thirty print what their authors predicted.
- Installed from a clean checkout and run.

### Previews

Async generators, `Process.spawn`, the `http` package, the Rust bridge,
editor support and now `async test` are previews; see `docs/stability.md`.
None of the previews from 0.5.0 changed shape in this release.

## 0.5.0 — talking to the world

Five milestones after 0.4.0 (92–96). A Lume program can now drive another
program while it runs and read an HTTP body as it arrives, both as async
sequences, which gained the methods that wait for their items. The
language-server test moved to Lume on top of it, and a review round checked
it all.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.5.0
./install.sh
lume run examples/process_spawn.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is new

- **`Process.spawn(program, args)`** and `Process.spawn_in(dir, ...)`: a
  program running alongside, as Rust's `tokio::process::Child`. Its output
  is an async sequence of lines (`lines`, `error_lines`), or read a line
  or a number of bytes at a time (`await read_line`, `await read(n)`); its
  input is written to (`write`, `close_input`); `await wait` gives its exit
  code, and `kill` stops it.
- **The methods that wait for an async sequence's items**: `first`,
  `count`, `sum`, `any?`, `all?`, `find`, `each` and `fold`, as Rust's
  `StreamExt` has them. Each item is handled as it arrives; `find`, `any?`,
  `all?` and `first` stop at their answer, so they work on an endless
  sequence; their block may change the names around it.
- **`async Iterator[T]` as a type**: a `def` may hand on an async sequence
  without `yield`, and a parameter takes one by move, as Rust takes a
  `Stream`.
- **`http`, streamed**: `http.request(method, url)` builds a request with
  `.header`, `.with_body` and `.timeout(ms)`. `send` waits for the whole
  answer, `await fetch` waits in async code as other tasks go on, and
  `open` gives the status and headers at once and the body as it arrives,
  as `lines` or `chunks`. `get`, `post` and the rest are as before.
- **`==` on a `Child`**, or on a value holding one, is refused, as on a
  block: compare what it gives.

### Fixed

- The shared build cache, `~/.cache/lume/target`, kept every program's
  build for good, and reached 13 GB on one machine before the disk filled.
  It now keeps the 300 programs built most recently.
- A bare call of an `async` sibling method could not be awaited.
- A struct holding a `Child` did not compile.
- An async generator taking an `async Iterator[T]` reached rustc.
- A `next_done` example in the docs depended on a 40 ms margin.

### How it was checked

- **The suite**: `tests/run.sh`, 1220 checks and 424 docs examples, byte for
  byte. Its language-server test is `tools/lumecheck/lsp.lume` now, a Lume
  program on `Process.spawn` that prints what the Python one did, byte for
  byte; the only Python left is three local HTTP servers the tests start.
- **Error messages**: 375 of the compiler's 391 messages are shown by a test.
- **Review round twenty**: 30 programs written from the docs alone, 34
  guesses, 20 of 22 right on the first run, no wrong output; all six whole
  programs — driving `sort`, `tr`, `sh` loops and framed output — right on
  the first run.
- **Streaming**: against a local server writing a line every 400 ms, the
  lines arrive 400 ms apart.
- **Benchmarks**: eight programs against the Rust a person would write; six
  are within 10% of it, as at 0.4.0.

### Known limits

- **HTTP**: a request's own body is sent whole, and Lume cannot serve HTTP.
- **Async generators** cannot be declared in an interface.
- **VS Code**: packaged, and its language server checked with VS Code's
  messages, but not yet looked at in an editor window.
- **Time zones**: dates and times are UTC only.
- **No registry**: packages come from paths and git.

## 0.4.0 — sequences that wait

Eight milestones after 0.3.0 (83–90). Sequences learned to wait: an
`async def` may `yield`, the sequence it gives has the chains a generator
has, a method may be one, and tasks can be taken as they finish. The test
suite was rewritten in Lume and runs on these features, and two review
rounds checked them.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.4.0
./install.sh
lume run examples/async_generators.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is new

- **Async generators**: an `async def` that gives `Iterator[T]` and has
  `yield` may `await` in its body. It runs as a task never more than one
  item ahead, is walked with `for`, `next` and `.to_list` in async code,
  and letting go of it ends it.
- **Chains over them**: `map`, `filter`, `reject`, `take_while`, `take`,
  `skip` and `enumerate`, lazy as Rust's `StreamExt`, so a chain over an
  endless sequence ends. A chain's block copies in the names it uses.
- **Async generator methods**, on structs, enums and generic types.
- **`await tasks.next_done`**: whichever task in a `var` list finishes
  first, taken out of the list, as tokio's `JoinSet::join_next`. With it
  a fixed number of tasks can work through a long list.
- **Generators in an `extend`**, of your own types and of built-in ones
  such as `[T]` and `Str`.
- **Generators that keep a block or an interface value**, plain or async,
  functions or methods; an interface method that gives a sequence keeps
  its block, so a generator can implement it.
- **`Process.run_in(dir, program, args)`** runs a program in a folder.
- **A task takes what cannot be copied**: a generator, an async sequence
  or another task it uses is moved into it, and using it after is refused.

### The test suite, in Lume

- **`tools/lumecheck/`** holds the suite's checks, written in Lume: the
  plan of every check, the docs examples, message coverage and the editor
  grammar. Only the language-server driver, `tests/lsp_test.py`, is still
  Python.
- **`tests/run.sh`** runs it, a check starting as each finishes, through
  an async generator and `next_done`: about 2½ minutes, from 15. It tells
  each failure as soon as it is known, stops at the first with `-x`, and
  names each pass with `-v`.

### Fixed

- A block for `filter`, `reject`, `take_while`, `count`, `any?`, `all?`,
  `find` or `partition` that did not give a `Bool`.
- `for w in split(" ")` inside an `extend Str`.
- A method building a chain over a block an interface keeps, and one
  keeping a block an interface lends: both refused now, with their own
  messages.
- Two programs with the same file name, built at the same time, could run
  each other's binary; a generator from another module lost the type of
  its items.
- A program's own `struct Box` could shadow the one the runtime uses.

All of these reached rustc before; each now runs or gets a Lume message.

### How it was checked

- **The suite**: `tests/run.sh`, 1185 checks and 422 docs examples, byte for
  byte.
- **Error messages**: 372 of the compiler's 389 messages are shown by a test;
  the rest are listed in `examples/errors/UNREACHED.md` with why.
- **Review rounds**: rounds eighteen and nineteen, 60 programs written from
  the docs alone. Round nineteen: 51 guesses, 20 of 22 programs right on the
  first run, no wrong output, and after its fixes all thirty print what
  their authors predicted.
- **Benchmarks**: eight programs against the Rust a person would write; six
  are within 10% of it, and none is slower than at 0.3.0.

### Known limits

- **Async sequences**: no `count`, `fold` or the other methods that wait for
  every item (keep the items with `.to_list`); an async generator cannot be
  declared in an interface.
- **VS Code**: packaged and installed, and its language server checked with
  VS Code's messages, but not yet looked at in an editor window.
- **`http` package**: no streaming bodies, and a fixed 30-second timeout.
- **Time zones**: dates and times are UTC only.
- **No registry**: packages come from paths and git.

## 0.3.0 — interfaces all the way

Eight milestones after 0.2.0 (75–81). Generators became complete enough
to build programs around: methods may be generators, interfaces may give
sequences and take and give each other, and every function that says
`-> Iterator[T]` hands one back. Two programs were written on them, two
review rounds checked them, and the VS Code extension was packaged for
the first time.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.3.0
./install.sh
lume run examples/interface_signatures.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is new

- **Generator methods**: a method of a struct or enum may have `yield`. It
  walks its own copy of the value, taken at the call.
- **Interfaces in signatures**: an interface method may take an interface
  value (`def bigger?(o: Shape)`), give one back (`-> Shape`), and give a
  sequence (`-> Iterator[T]`); a default may be a generator built from the
  interface's other methods. The trait stays usable through a pointer.
- **`-> Iterator[T]` on any function**, with `yield` or without: a function
  may hand back a generator, a chain, a list or a sequence of your own, as
  Rust's `-> impl Iterator` does.
- **Lazy into generators**: a chain that starts from a generator, a range
  or a sequence of your own stays lazy when given to a generator, so an
  endless one works: `evens(naturals().map { |n| n * k })`.
- **Blocks over tuples**: a block names one argument for each part of a
  tuple, three or more as well as two, as `for` does.
- **VS Code**: `editors/vscode/` packages to a `.vsix` and installs; `yield`
  is coloured; completion after `.` on a generator, and go to definition on
  an interface's default method.
- **`examples/deps/`**: a dependency-graph tool whose every answer is a
  generator method.

### Faster

- **Reading text in place**: a name bound to an item of a split line, and a
  `.slice` read by a text method, are slices of the line, not copies.
  `logq`'s parse and summary of a 500,000-line log is 2.0 times the
  hand-written Rust, from 2.2.

### Fixed

- A struct or variant built at the head of an `if`, `while`, `for` or
  `match`.
- `-> Shape or Error` giving a plain value.
- A list literal, or a `match` head, moving a value the same statement
  reads again.
- `enumerate` and `zip` over split text, and `text.split(sep).at(i)`
  followed by a text method.

### How it was checked

- **The suite**: `tests/run.sh`, 1110 checks and 415 docs examples, byte for
  byte, with the language server driven by VS Code's own messages and the
  editor grammar checked against every keyword.
- **Error messages**: 365 of the compiler's 380 messages are shown by a test.
- **Review rounds**: rounds sixteen and seventeen, 59 programs written from
  the docs alone. Round seventeen: 12 guesses, 26 of 27 programs right on the
  first run, no wrong output.
- **Benchmarks**: eight programs against the Rust a person would write; six
  are within 10% of it.

### Known limits

- **Generators**: not yet `async`, nor in an `extend`, nor taking a block.
- **VS Code**: packaged and installed, and its language server checked with
  VS Code's messages, but not yet looked at in an editor window.
- **Time zones**: dates and times are UTC only.
- **No registry**: packages come from paths and git.

## 0.2.0 — sequences

Nine milestones after 0.1.0 (65–73). The theme is sequences: types of your
own that `for` and every list method work on, lazy and endless ones,
generators written with `yield`, and functions that take any of them. Along
the way came the `http` package, Rust builders through the bridge, and two
programs written to find what was missing.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.2.0
./install.sh
lume run examples/generators.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is new

- **Sequences of your own** ([Collections](docs/reference/collections.md)):
  - a type with `def items -> [T]` works with `for` and every list method
    (`Iterable[T]`, as Rust's `IntoIterator`);
  - a type with `def next(var self) -> T?` is a lazy sequence, possibly
    endless, and compiles to a Rust `impl Iterator` (`Iterator[T]`);
  - bounds `[C: Iterable[T]]` and `[S: Iterator[T]]` take them, and an
    interface's required method may now take `var self`.
- **Generators**: a function that gives `Iterator[T]` hands out its items
  with `yield`, one at a time, so it may be endless. In Rust it is an
  `impl Iterator` whose body rustc turns into a state machine. A generator
  moves as a Rust iterator does: walking it uses it up.
- **Sequence parameters**: `xs: Iterator[T]` takes a generator, a lazy
  chain, a list, a set or a type with `next`, by move, so generators chain:
  `evens(naturals()).take(3)`.
- **`zip`** stays lazy on a chain and takes a sequence of your own.
- **`packages/http`**: `get`, `post`, `post_json` and `send`, with a
  `Response` that has `ok?`, headers and `.json`. A 404 is a response; only
  a request that could not be made is an `Error`. Depend on it with
  `http = { git = "https://github.com/Luxubu/lume", tag = "v0.2.0" }`.
- **Rust builders**: crate methods that take `self` by value can be called
  through the bridge, which is how most Rust builders work.
- **Blocking tasks**: a `spawn:` body that awaits nothing runs on Tokio's
  pool for blocking work, as `spawn_blocking` does, so requests, program
  runs and computations in tasks run at once.
- **Two programs written to find what was missing**:
  - `examples/healthcheck/` checks services at once, on `http` and `json`;
  - `examples/logq/` answers questions about an access log, on generators.
- **Layout**: lists, maps, calls and parameter lists may be written across
  lines, one item to a line.
- **Docs**: new pages [HTTP](docs/reference/http.md) and
  [Rust crates](docs/reference/crates.md); sections on sequences,
  generators and sequence parameters.

### Faster

- **Generators** run at 1.3 times a hand-written Rust iterator, and
  sequences of your own level with it.
- **`split` and `lines`** give a list of slices of the text, not a copy of
  each piece, when the list is only read by position.
- **`Time.parse`** no longer allocates: 2.7 times faster.
- **`logq`'s parse and summary** of a 500,000-line log went from 4.7 to 2.2
  times the hand-written Rust.

### Fixed

- A `var`, field, list position or map key held as an interface could not
  be given a value of another type.
- `_ = ...` worked once per block.
- A task put in a list was copied; it now moves, and using it afterwards is
  refused with a message.
- A function ending in `Env.exit` with no return type could not be typed.
- Messages: "an `Ones`"; built-in interfaces named `lume.Iterable`; `Time`
  used as a type; help lines for a `next` of the wrong shape and for a
  `var self` call on a parameter.

### How it was checked

- **The suite**: `tests/run.sh`, 1045 checks and 411 docs examples, byte for
  byte.
- **Error messages**: 364 of the compiler's 379 messages are shown by a test.
- **Review rounds**: rounds fourteen and fifteen, 59 programs by six
  reviewers, written from the docs alone. Round fifteen: 37 guesses, 20 of 21
  programs right on the first run, no wrong output.
- **Benchmarks**: eight programs against the Rust a person would write; six
  are within 10% of it.

### Known limits

- **Generators**: a method cannot be one yet, nor an `async def`, and a
  lazy chain given to a generator is worked out at the call, so an endless
  one never returns.
- **Time zones**: dates and times are UTC only.
- **Build caching**: a whole program is one Rust crate.
- **VS Code**: the extension has still not been tried in VS Code itself.
- **No registry**: packages come from paths and git.

## 0.1.0 — the first release

Lume is a language with Ruby's feel that compiles to Rust and runs at Rust's
speed. This is its first tagged release, after 64 milestones. `HISTORY.md`
has every one, with what building it found.

### Install

```sh
git clone https://github.com/Luxubu/lume && cd lume && git checkout v0.1.0
./install.sh
lume run examples/fib.lume
```

It needs a Rust toolchain (<https://rustup.rs>). See `docs/install.md`.

### What is in it

- **The language**:
  - values without an ownership word: moves at the last use, copies where
    needed;
  - structs, enums, `match` checked for every case;
  - interfaces that a type fits by having the methods, with defaults and
    `extend`;
  - generics with bounds, and Rust's coherence and orphan rules;
  - blocks, kept blocks and blocks as values;
  - `T?` and `T or Error` with `?`, `map_error`, and failures that cannot be
    dropped;
  - `async def`, `spawn:`, `await` and `shared var` for concurrency;
  - a `rust:` block, and `import rust.<crate>` for any crate, typed from its
    signatures.
- **Built in**:
  - `File`, `Dir`, `Path`, `Env` and `Time`;
  - `Process.run` to run another program;
  - dates and times in UTC: `Time.format`, `Time.parse`, `Time.date`.
- **Packages**:
  - `lume.toml`, with dependencies by path or git and `lume.lock`;
  - `lib.lume` as a package's public surface;
  - `lume new` and `lume update`.
- **The first package**: `packages/json/`, for parsing, typed reads,
  decoding into your own types with errors that name the field, and writing
  through `ToJson`. Depend on it from anywhere with
  `json = { git = "https://github.com/Luxubu/lume", tag = "v0.1.0" }`.
- **Tools**:
  - `lume fmt`, `lume test` and `lume check --json`;
  - `lume lsp`, a language server with errors as you type, hover, go to
    definition and completion;
  - `editors/vscode/`, a VS Code extension.
- **Speed**: level with hand-written Rust on four of five benchmarks, 107% on
  the fifth. Since milestone 64, overflow checks follow Rust:
  - `lume run` and `lume test` stop the program when an `Int` overflows;
  - `lume build` does not check, unless it is given `--checked`.

### How it was checked

- **The suite**: `tests/run.sh` runs every example, every error example, the
  docs' examples and the review programs, and compares each output byte for
  byte.
- **Error messages**: 346 of the compiler's 359 messages are shown by a test.
- **Review rounds**: thirteen rounds of reviewers wrote programs from the docs
  alone, without the compiler, and predicted every output. The last round had
  31 guesses across 27 programs, and no wrong output.

### Known limits

- **Time zones**: dates and times are UTC only.
- **Build caching**: a whole program is one Rust crate, so a 27,000-line
  program rebuilds in about 1.6 s after an edit.
- **VS Code**: the extension has not yet been tried in VS Code itself.
- **No registry**: packages come from paths and git.
