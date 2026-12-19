# Installing Lume

Lume compiles to Rust and `rustc` compiles that to a native binary, so you
need a Rust toolchain — [rustup.rs](https://rustup.rs) is the usual way.
Lume supports rustc 1.95 (April 2026) and newer: the test suite runs on that
version as well as on the newest, so a program Lume accepts builds with
either. `rustc --version` says which you have, and `rustup update` moves it
on. On macOS, rustc links with Apple's command line tools: `xcode-select --install`
puts them there. [Lume on macOS](macos.md) goes from that to a service run
by `launchd`.

Get Lume's source at a release, and install it:

```sh
git clone https://github.com/Luxubu/lume
cd lume
git checkout v1.12.0
./install.sh
```

That builds the compiler (a minute or two the first time) and puts `lume` in
`~/.local/bin`. Pass a different directory if you want one:

```sh
./install.sh /usr/local/bin
```

If `~/.local/bin` is not on your `PATH`, the script says so and gives you the
line to add to your shell profile — on macOS, whose shell is zsh, that is
`~/.zshrc`.

Check it:

```sh
lume --version
lume run examples/fib.lume
```

**Where it is tested.** The whole test suite runs on Linux (Ubuntu), macOS
and Windows for every push, with the newest stable Rust
(`.github/workflows/test.yml`). On Windows, run `install.sh` and the suite
from Git's bash; ten checks that drive Unix programs as only Unix has them
are left out there, and the suite says so (`tools/lumecheck/plan.lume`,
`UNIX_ONLY`). [Input and output](reference/io.md#process) says how running a
program differs on Windows. A program that
uses `async` or a Rust crate downloads and builds those crates the first
time — tokio for `async` — which takes a few seconds once.

**What you can build on.** Every part of Lume is settled; a few things
beside it — the VS Code extension, a `rust:` block, the Rust Lume writes —
are outside the promise. [What is settled](stability.md) says which.

## A ready-built compiler

Each release from 1.11.1 on has the compiler ready-built on its GitHub
release page, so building it is a step you can skip. You still need Rust,
because the compiler hands its output to `rustc`:

| machine | archive |
|---|---|
| Linux, x86-64, glibc 2.35 or later (Debian 12, Ubuntu 22.04 and newer) | `lume-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| macOS, Apple silicon | `lume-<version>-aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `lume-<version>-x86_64-apple-darwin.tar.gz` |
| Windows, x86-64 | `lume-<version>-x86_64-pc-windows-msvc.zip` |

Each has a `.sha256` beside it. Unpack it, and put `lume` somewhere on your
`PATH`:

```sh
tar -xzf lume-1.12.0-aarch64-apple-darwin.tar.gz
shasum -a 256 -c lume-1.12.0-aarch64-apple-darwin.tar.gz.sha256
cp lume-1.12.0-aarch64-apple-darwin/lume ~/.local/bin/
```

On macOS, a file a browser downloaded is held back until you say it may
run, as the binary is not signed by Apple. `xattr -d com.apple.quarantine
~/.local/bin/lume` says so. A file `curl` or `gh release download` fetched
is not held back.

The archives are made by `.github/workflows/release.yml` when a tag is
pushed, with `tools/package.sh`, which also packs a compiler you built
yourself.

## Without installing

If you would rather not copy anything:

```sh
cargo build --release --manifest-path compiler/Cargo.toml
compiler/target/release/lume run examples/fib.lume
```

## The commands

```sh
lume run   file.lume [-- args...]   compile and run it
lume build file.lume [-o binary]    compile it, fully optimised (--checked keeps overflow checks)
lume test  file.lume [name]         run the file's `test` blocks (those with `name` in theirs)
lume check file.lume                parse and type-check only
lume fmt   file.lume [--stdout]     rewrite in the canonical layout (--stdout: print it instead)
lume emit  file.lume                print the generated Rust
lume crate file.lume <crate>        what a Rust crate offers, in Lume types
lume clean file.lume                remove build output
lume new   name [--lib]             make a package: a folder with lume.toml
lume update [package]               move git dependencies on, rewrite lume.lock
lume check file.lume --json         errors and warnings as JSON, for tools
lume lsp                            a language server, for editors
```

An option such as `--json` or `--stdout` may come before the file or after
it. Inside a package the file can be left out: `lume run`, `lume test` and the
rest use the package the current folder is in. See
[Packages](reference/packages.md).

`lume run` trades some of the program's optimisation for compile speed, so
edit-and-run takes about 0.2 s. `lume build` is the one to measure. As in
Rust, `lume run` and `lume test` stop the program when an `Int` overflows,
and `lume build` does not check, unless given `--checked`; see
[Numbers](reference/numbers.md#what-stops-the-program).

`lume run` and `lume test` end with the program's own exit code. A program a
signal stops — killed, or crashed — is named with the signal,
``error: `.lume/main` was stopped by signal 9 (killed)``, and `lume` exits
128 + the signal's number, as a shell does.

Warnings are shown when a program is compiled, as cargo shows them, not
again each time an unchanged program runs. `lume check` always shows them.

**A program Lume accepted should always build.** When its Rust does not
compile, that is a bug in Lume, and the message says so: it names the Lume
line the first error is at, what rustc said in a line, and a report it
wrote beside the program, `.lume/<name>-rustc-failure.md`, with rustc's
whole message, the Rust it made there and the lines of your program around
it, to send to [the issues page](https://github.com/Luxubu/lume/issues).
`LUME_RUSTC_ERRORS=1` prints rustc's message too. An error inside a `rust:`
block is Rust written by hand, and is shown as rustc gives it.

**`up to date`** is what `lume build` says when it compiles nothing: the code
is as the last build found it, and the file you asked for is the one that
build made. A file that is anything else — an older build, or one stripped
or signed since — is built again.

**Rebuilding after an edit** takes about 0.75 s for a 9,000-line program and
1.6 s for 27,000 lines: Lume's own work is a small part of that (0.15 s at
27,000 lines, which is all `lume check` does), and rustc's incremental cache
does the rest. An unchanged program is not rebuilt at all.

Generated Rust and binaries go in a `.lume/` directory next to the source
file. Programs that use a crate or `async` are built with cargo, which shares
one build cache per machine (`~/.cache/lume/target`, or `$LUME_CACHE_DIR/target`),
so a crate is compiled once rather than once per program. The cache keeps
the builds of the 300 programs built most recently — `LUME_CACHE_KEEP=50`
keeps fewer, for a small disk — and an older one is rebuilt when it is run
again. Deleting the folder is always safe.

A program built for `lume run` keeps rustc's incremental state beside it,
in `.lume/`, so the next build after an edit is quick; it is most of what a
build leaves. `LUME_INCREMENTAL=0` keeps none, for a machine that builds
each program once, as a test suite or CI does.

## Editors

`editors/vscode/` is an extension for VS Code: highlighting, Lume's errors
and warnings as you type, and everything below that `lume lsp` answers. Its
README says how to install it.

Other editors can use the same server. `lume lsp` speaks the Language Server
Protocol over stdin and stdout. It checks the program a file belongs to on
every change, using the text not yet saved, and reports what `lume check`
would. **Hover** shows what a name is: a local's type, a function's
signature, a struct's fields, a field's or method's type, or what a built-in
method gives back there. **Go to definition** jumps to where it was
written, in this file, another module or another package. **Completion**
offers, after `x.`, the fields and methods of `x`'s type; after `module.`,
that module's items; and elsewhere, the locals, the file's own items, what
it imports, and the keywords. It works while the file is half typed and
does not parse, from what the last check that got far enough learned. For tools that want data rather than text, `lume check --json`
prints every error and warning with its file, line, column, message and
help:

```sh
lume check --json main.lume
```

```json
{
  "diagnostics": [
    {
      "col": 8,
      "file": "main.lume",
      "help": null,
      "line": 4,
      "message": "`add` is missing an argument: b",
      "severity": "error"
    }
  ],
  "ok": false
}
```

The exit status is 1 when there is an error, as with `lume check`.

What a tool may rely on, as [what is settled](stability.md) promises:

| field | is |
|---|---|
| `ok` | `true` when there is no error; warnings alone leave it `true` |
| `diagnostics` | every error and warning, in the order `lume check` prints them: warnings by where they are written |
| `severity` | `"error"` or `"warning"` |
| `file` | the file, as `lume check` names it: as given, or found from it |
| `line`, `col` | where, counted from 1; a column counts characters, not bytes |
| `message`, `help` | the text, and the help or `null` |

Fields may be added; those above keep their names and meaning. The words of
`message` and `help` are not promised, as no message's are. Warnings come
only when the program compiles, so a file with an error shows its errors.

`lume lsp` speaks the protocol's own messages — `initialize`,
`textDocument/didOpen`, `didChange`, `didSave` and `didClose`,
`publishDiagnostics`, `hover`, `definition` and `completion`, and since
1.9 `references`, `rename` and `prepareRename`, `formatting`,
`documentSymbol`, `signatureHelp` and `codeAction`, `inlayHint`,
`typeDefinition` and `workspace/symbol` — and those are settled
as the protocol defines them. What a hover, a completion, a quick fix or a hint
says is not, as no message's words are, and neither is which fixes or
hints are offered.

- **Rename** changes every place a name the project defines stands: where
  it is written, each use, and each argument named by it, `Person(name:
  ..)`. It is refused for a name built into Lume or written in a package
  outside the project, for a keyword, for a new name that changes what its
  first letter says (a type's capital) or its `?` or `!`, and while the
  program has errors, when not every use is known.
- **Formatting** is `lume fmt`'s, on the text not saved yet.
- **Quick fixes** are the changes a message's help names exactly: `_x` for
  a name not used, the name a misspelling meant, `var` for a binding that is
  changed, `await` for a call whose result arrives later.
- **Inlay hints** give the type the compiler found for each name bound
  without one — a local, a block's parameter, a `for`'s variable, a part of
  a tuple taken apart — except where its value says it (a literal, or the
  type called by name, `Person(..)`); and a parameter's name before an
  argument that is a bare number or `true`/`false`, unless the parameter's
  name is one letter or ends the function's own (`set_width(3)`).
- **Type definition** goes from a value to where its type is written: the
  program's types it is made of, `Person` for a `[Person]` or a `Person?`;
  nothing for a type built into Lume.
- **Workspace symbols** are the functions, types, members, constants and
  tests of every Lume file under the folder the server runs in and of each
  program checked so far, a package's own files left out, whose names hold
  the letters asked for in order.

`LUME_LSP_LOG=<file>` makes the server write each message it reads, and
why it stops, to that file.

## What to read next

- [A tour of Lume](tour.md) — half an hour, start to finish.
- [The reference](README.md) — the specific answers.
