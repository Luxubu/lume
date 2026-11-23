# Lume for VS Code

It is a tool beside Lume, outside [the promise](../../docs/stability.md):
what it offers may change in any release. What it is built on — the
protocol `lume lsp` speaks — is settled.

Highlighting for `.lume` files, and Lume's own errors and warnings in the
editor as you type: the extension starts `lume lsp`, which checks the
program a file belongs to — the package's `main.lume`, the program whose
imports reach the file, or the file on its own — using the text you have
not saved yet.

## Install

The `lume` command must be on your `PATH`, or its full path set in the
setting `lume.path`. Then, from this folder:

    npm install
    npx @vscode/vsce package
    code --install-extension lume-1.8.0.vsix

To try it without installing anything into your own VS Code, run it from
this folder in a window of its own:

    code --extensionDevelopmentPath="$PWD" path/to/your/program

`tools/lumecheck/lsp.lume` drives `lume lsp` with the messages VS Code sends —
opening and changing files, hover, go to definition, completion, the
outline, references, rename, signature help, formatting and quick fixes — and
`tests/lumecheck.sh keywords` checks that the highlighting knows every
keyword; both run in `tests/run.sh`.

Hover over a name to see its type or signature. Go to definition
(F12, or Cmd/Ctrl-click) jumps to where it was written, across modules and
packages. Completion offers a value's fields and methods after `.`, a
module's items after its name and `.`, and the names in scope elsewhere.

Find all references (Shift-F12) and rename (F2) cover every place a name
the project defines stands, across its modules; rename is refused, with
why, for a built-in, a keyword, or while the program has errors. Format
Document is `lume fmt`'s. The outline and Go to Symbol list a file's
functions, types, fields, variants, methods and tests. Typing a call shows
its parameters, the one being written marked. A message whose help names
an exact fix — `_x` for a name not used, the name a misspelling meant,
`var`, `await` — offers it as a quick fix (Cmd/Ctrl-.).

**Lume: Run This File** and **Lume: Run the Tests**, from the command
palette or the buttons on a Lume file's title bar, run it in a terminal:
`lume run` on the file, and `lume test` on its package, or on the file
when it has none. A `rust:` block is highlighted as Rust.

The server answers what the `lume` it runs knows: these need Lume 1.9 or
later; an older `lume` gives highlighting, errors as you type, hover, go
to definition, completion and the commands.
