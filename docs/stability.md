# What is settled, and what may change

Lume is at 1.12, and still growing. This page says which parts of it you can
build on — write programs in, teach, write tutorials about — and
what the promise does not cover. It also says how a settled part is allowed
to change, so that what you write keeps working.

It follows the spirit of Rust's own promise, *stability without
stagnation*: the language keeps getting better, and a program that works
keeps working.

## The promise

**A settled part of Lume does not change in a way that stops a working
program from compiling, or makes it behave differently, without warning
first.** When a settled part must change, the release before the change
makes Lume warn wherever a program uses the old form, saying what to write
instead; the old form keeps working for at least that one release. The
`CHANGELOG.md` entry for each of those releases says so, in an item that
begins **Changing:**.

A fault is not part of the promise: a program Lume compiled to do
something other than what it says — a change it said to make, thrown away
— does what it says once the fault is fixed, and the release lists the fix
under **Fixed**. Where a fix would refuse a program that compiled, the
release before warns, as for any change.

Such a warning looks like this, and the program still runs:

```
warning: `Str.shout` is going away in Lume 1.2: write `upcase`
  --> menu.lume:4:28
  |
4 | def loud(s: Str) -> Str = s.shout
  |                            ^
  help: it still works until then, as `upcase` does; `CHANGELOG.md` says why, under **Changing:**
```

(`shout` is made up: nothing is going yet. `tests/deprecated/` shows the
warning with a test form, so the means of keeping the promise is checked
before it is needed.)

**A preview may change in any release**, with no warning release. Every
change to one is listed in that release's `CHANGELOG.md` entry, in an item
that begins **Preview:**, so you can see what to update. A preview becomes settled when
a release says so; from then on the promise above covers it.

## Settled

| part | where it is described |
|---|---|
| The language: values, names and `var`, functions, `if`, `match`, loops, blocks, structs, enums, interfaces, generics, `T?` and `T or Error`, `?`, modules, `pub`, `import` | [the reference](README.md), lunches 1–13 |
| Collections: lists, maps, sets and their methods; lazy chains | [Collections](reference/collections.md), [Every method](reference/methods.md) |
| Generators: `yield`, `Iterator[T]`, generator methods | [Collections](reference/collections.md#generators-yield), lunch 16 |
| Files, folders, paths, the environment, time: `File`, `Dir`, `Path`, `Env`, `Time` | [Input and output](reference/io.md), lunch 15 |
| Running a program and waiting for it: `Process.run`, `Process.run_in` | [Input and output](reference/io.md#process), lunch 17 |
| A program running alongside: `Process.spawn`, `Process.spawn_in`, `Child` — settled in 0.7 | [Input and output](reference/io.md#a-program-running-alongside-processspawn), lunch 20 |
| Tasks: `async def`, `await`, `spawn:`, `shared var`, `next_done` | [Concurrency](reference/concurrency.md), lunch 18 |
| Async sequences: async generators, their chains and the methods that wait for their items, `async Iterator[T]`, an interface requiring one — settled in 0.7 | [Collections](reference/collections.md#async-generators-async-def-with-yield), lunch 19 |
| Tests: `test` blocks, `assert`, `lume test` and its name filter, `async test` (settled in 0.7) | [Tests](reference/testing.md), lunch 14 |
| Packages: `lume.toml`, dependencies by path and git, `lume.lock` | [Packages](reference/packages.md), lunch 13 |
| The `json` package | [JSON](reference/json.md) |
| The `http` package's requests — settled in 0.8 — and its URL and form helpers, `encode`, `decode`, `form`, `parse_form`, `.with_form` and `.with_query` (1.1), and `value` (1.2). A `Request` and an `Opened` may gain fields: read them freely, but build a request with `http.request` and its steps rather than by naming every field, and do not depend on how one prints; `Opened.held`, what a body not yet read is kept by, is Lume's own | [HTTP](reference/http.md), lunch 21 |
| The commands: `lume run`, `build`, `check`, `test`, `fmt`, `new`, `clean`, `update` | [Install](install.md#the-commands) |
| Rust crates: `import rust.<crate>`, `[rust]` in `lume.toml`, how a crate's types are read, builders, `lume crate` — settled in 0.8 | [Rust crates](reference/crates.md) |
| Serving HTTP: `http.listen`, `Server`, `Incoming`, `Reply` — settled in 1.2. An `Incoming` and a `Reply` may gain fields, as a `Request` may: build a reply with `http.reply` and its steps; `held` is Lume's own. `Server.close_on_signal`, `Server.open?` and `Reply.secure_cookies` — new in 1.8, settled with it | [HTTP](reference/http.md#serving), lunch 27 |
| For editors and tools: the fields of `lume check --json`, and the protocol `lume lsp` speaks — settled in 0.8; the requests it answers since 1.9, references, rename, formatting, the outline, signature help, quick fixes, inlay hints, type definitions and workspace symbols, settled with it. What a hover, a completion, a quick fix or a hint says is not, as no message's words are, nor which fixes and hints are offered | [Install](install.md#editors) |
| The `postgres` package: `connect`, `pool`, `Db` and its statements, `transaction`, `copy`, `Row` and its readers, the parameters, `Value` — settled in 1.4. A `Value` may gain variants as the package reads more of PostgreSQL's types: a `match` on one keeps a `_` arm. What an `Error` says is the server's words, and not promised, as no message's are. `Db.begin`, `Db.finish` and `held` are the package's own | [PostgreSQL](reference/postgres.md) |
| `Db.each`, a query's rows as they arrive, and `Db.migrate`, SQL files applied once each, in the `postgres` package — settled in 1.7. The table `lume_migrations` is the package's own: read it, but do not write to it | [PostgreSQL](reference/postgres.md#rows-as-they-arrive) |
| The `csv` package: `csv.read`, `parse`, `rows`, `each`, `Sheet`, `write`, `line`, `field` — settled in 1.7 | [CSV](reference/csv.md) |
| Serving files: `http.serve_file`, `http.serve_app`, `http.content_type`, `Reply.with_file` — settled in 1.7. `content_type` may come to know more kinds of file | [HTTP](reference/http.md#serving-files) |
| Cookies for a server: `Incoming.cookie`, `Reply.set_cookie`, `Reply.clear_cookie` — settled in 1.7. A cookie is set `HttpOnly`, `SameSite=Lax` and for the path `/`; more of a cookie's attributes may come as steps of their own | [HTTP](reference/http.md#serving) |
| Uploads and answers made as they are sent: `Server.whole_bodies`, `Incoming.save_parts`, `save_body`, `respond_parts`, `body_left`, `upload?`, `Part`, and `Request.with_upload` — settled in 1.7 | [HTTP](reference/http.md#uploads-and-long-bodies) |
| The `crypto` package: passwords, hashes, tokens, `crypto.equal`, encodings — settled in 1.7, but for signed values, below | [Crypto](reference/crypto.md) |
| JSON from a type's fields: the `to_json`, `from_json` and `from_json_at` a struct or enum has in a program using `json`, how each kind of field and variant is written, and the package's `…_at` readers, `list_at`, `map_at`, `opt_at` and `within` — settled in 1.7. A way to give a field another name in JSON may come, as a form of its own; what a failed read says is a message, and not promised | [JSON](reference/json.md#a-types-json-from-its-fields) |
| The `log` package: `log.debug`, `info`, `warning`, `error`, `with`, `Logger`, `Level`, `enabled?`, `LUME_LOG` and `LUME_LOG_FORMAT`, its fields any value that can be JSON, `[(Str, json.ToJson)]` — settled in 1.8. A JSON line may gain keys of its own: read what it holds by name | [Log](reference/log.md) |

## Previews

A part added before it has been used enough to be sure of its shape is a
preview, listed here; its changes are listed under **Preview:**. Serving
HTTP, a preview in 1.1, is settled since 1.2; the `postgres` package, a
preview in 1.3, since 1.4; in 1.7, after a web app was built on them
(`verity-lume`), most of what 1.4 to 1.6 added; and in 1.8 the `log`
package, after that app wrote every line of its log with it. Each part
still here says why it is.

| part | since | why it is still a preview | where it is described |
|---|---|---|---|
| Signed values in the `crypto` package: `crypto.sign`, `crypto.sign_until`, `crypto.unsign` | 1.6 | a value that should stop being good after a while has its place now, `sign_until` (new in 1.10), and one service uses it, for the tickets its live feed is opened with; a release of that use first | [Crypto](reference/crypto.md#signed-values) |
| Another origin: `http.preflight`, `Reply.allow_origin` | 1.6 | nothing has used them yet but an example: a page served by its own service, as `verity-lume`'s is, needs neither | [HTTP](reference/http.md#another-origin) |
| Server-sent events: `Incoming.respond_events`, `http.Event`, `http.event`, `http.ping`, `Opened.events` | 1.8 | one service and its dashboard have used them; a stream that sends its own pings, rather than one the package keeps open for it, wants more use first | [HTTP](reference/http.md#events-as-they-happen) |
| `Held`, what a package's Rust keeps, let go with the last copy of what holds it | 1.8 | the packages Lume has are what has used it: one written elsewhere may want what it holds closed by its own code, not only by the Rust value's `Drop` | [Rust crates](reference/crates.md#when-the-bridge-cannot-rust) |
| Notices: `postgres.listen`, `Listener`, `Notice`, `Db.notify` | 1.8 | one service has used them, a listener an instance; how a lost connection is listened again is the program's for now | [PostgreSQL](reference/postgres.md#told-of-changes-listen-and-notify) |

## Not covered by the promise

- **The VS Code extension**, in `editors/vscode/`: a tool beside Lume,
  versioned with it, as Rust's editor extensions are beside Rust. It is
  built on what `lume lsp` speaks, which is settled; what the extension
  itself offers — its settings, how it shows things — may change in any
  release.
- **The wording of messages.** Errors and warnings are improved all the
  time, and a better message is never a breaking change — though which
  programs compile is covered, so a program Lume accepted is not refused
  without warning first.
- **The Rust that Lume writes.** `lume emit` shows it, and it changes
  freely; nothing should depend on its names or shape. **A `rust:` block**
  sits next to it, and so stays outside the promise for good, as Rust keeps
  `unsafe` code and its nightly features apart from what it promises; the
  helpers a `rust:` block may call, such as `lume_park`, are outside it
  with the block.
- **Speed.** Lume tries never to get slower, and the benchmarks in
  `bench/` guard that, but a program's exact speed is not a promise.
- **Bugs.** A program that leaked an error from rustc, or did something
  other than what the docs say, may be fixed to do what they say. Lume 0.6
  refusing `price = price` — which compiled before and did nothing — is
  such a fix.
- **What `lume lsp` offers an editor**, beyond its being a language server.

## How the promise is kept

Every example in `docs/` — the reference and the tutorial — every program
in `examples/`, and every refused program in `examples/errors/` is run on
every change, on Linux, macOS and Windows, and must print exactly what it
shows (a few that drive Unix programs Windows lacks run on the other two).
A change that alters a settled behaviour fails those checks, so it cannot
happen unnoticed: it has to be made on purpose, with its warning release
and its `CHANGELOG.md` entry, by the rules in `CONTRIBUTING.md`.

## Across 1.x

The promise lasts across every 1.x release, as Rust's has since its 1.0:
a program that builds on 1.0 builds, and does the same, on every 1.x after
it, but for the warning releases above and the bugs this page names. New
parts may come in a 1.x release — as a preview first, if their shape is not
yet sure — and a settled part may gain methods and fields.

**Its packages need not move with it**: a program whose `lume.toml` takes
`tag = "v1.2.1"` goes on building with each newer Lume. A part that a newer
Lume makes over a package may need a newer one, and says so where it is
used, as JSON [from a type's fields](reference/json.md#a-types-json-from-its-fields)
does, which takes the `json` of 1.6.0 or later.

## Which releases get fixes

The newest 1.x gets every fix; the one before it gets security fixes for
three months after the newer one is out; older releases get none, as the
promise keeps a program building on the newest.
[SECURITY.md](../SECURITY.md) says how to report a vulnerability, and how
soon it is answered.
