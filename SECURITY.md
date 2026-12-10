# Security

## Reporting a vulnerability

Report it privately, through **Report a vulnerability** on the repository's
**Security** tab on GitHub, not in a public issue. Say which release, the
smallest program or request that shows it, and what it lets someone do.

You will hear back within **7 days**: whether it is taken as a
vulnerability, and if so, what will be done and by when. The aim is a fixed
release within **30 days** of that answer, sooner when the fault is being
used. Once the fixed release is out, the `CHANGELOG.md` entry says what was
wrong and who found it, if they want to be named.

## What counts

- **The compiler** writing Rust that does something other than the Lume
  program says, in a way someone could use: a bounds check, an overflow
  check under `--checked`, or a `?` left out; a value given to the wrong
  place.
- **The runtime** every program carries (the prelude in `lume emit`'s
  output).
- **The first-party packages** in `packages/`: `http`, `json`, `postgres`,
  `csv`, `crypto` and `log`. For example, a query's parameters reaching SQL
  as text, or `http` not checking a certificate.
- **`lume` itself** fetching packages: a `lume.lock` not keeping the commit
  it names, or a package's path leaving its folder.
- **`lume lsp`** reading or writing outside the files an editor opened.

Not counted, though worth an ordinary issue: what a program's own logic
does; Rust written by hand in a `rust:` block; a fault in `rustc`, `cargo`
or a crate, which goes to that project first (Lume then takes the fixed
version); and a program that does not build, which is a bug, not a
vulnerability.

## Supported releases

| Release | Fixes |
|---|---|
| The newest 1.x line, such as 1.12 | every fix, in its next patch release |
| The line before it, such as 1.11 | security fixes only, for **3 months** after the newer one is out |
| Older | none: move to the newest, which [the promise](docs/stability.md) keeps your programs building on |

A security fix comes as a patch release of each supported line, with the
same promise as any release: a program that built, builds, and does the
same, but for the fault fixed. Before each release, `tools/release_check.sh`
checks that promise against the release before it (`CONTRIBUTING.md`, under
**A release**).
