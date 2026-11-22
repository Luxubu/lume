# Log

> A first-party package, not part of the language: `packages/log/` in this
> repository. **A preview**, new in 1.6: its shape may change in a 1.x
> release, each change listed in `CHANGELOG.md` under **Preview:**
> ([what is settled](../stability.md#previews)).

What a program does, written to standard error as it happens: when, how
much it matters, what happened, and fields that say more. A service reads
better from its log than from `warn`, and a program that reads logs gets
them as JSON lines.

```toml
[dependencies]
log = { git = "https://github.com/Luxubu/lume", tag = "…" }
```

## Writing

```lume-skip
import log

log.info("serving", [("address", server.address)])
log.warning("slow query", [("ms", ms), ("sql", short)])
log.error("a batch failed", [("why", e.message)])
```

writes

```text
2026-11-21T13:29:16.112Z INFO serving address=http://127.0.0.1:8080
2026-11-21T13:29:16.139Z WARNING slow query ms=812 sql="SELECT * FROM people"
2026-11-21T13:29:16.520Z ERROR a batch failed why="there is no column `zip`"
```

| | |
|---|---|
| `log.debug(message, fields)` | what helps find a fault, and nothing else |
| `log.info(message, fields)` | what the program does: started, answered, read a batch |
| `log.warning(message, fields)` | what is not right, though the program goes on |
| `log.error(message, fields)` | what failed |

`fields` are names and values, `[(Str, json.ToJson)]`, written in their
order; `[]` for none. A value is anything that can be JSON — a string, a
number, `true`, an optional value, a list, a type of the program's own —
and need not be the same type as the next: `[("status", 200), ("path",
req.path)]`. A string is written as it is, but quoted when it has a space,
a quote or `=`, or is empty, as JSON quotes it; anything else as JSON
writes it, `41`, `true`, `null`. The time is UTC, to the millisecond.

**`log.with(fields)` gives a `Logger` whose every line has those fields** —
a request's id, a batch's number — with `debug`, `info`, `warning` and
`error` of its own, and `with` for more:

```lume-skip
at = log.with([("batch", id), ("source", source)])
at.info("reading a batch", [("file", name)])
at.info("read a batch", [("rows", n)])
```

`log.enabled?(log.Level.Debug)` says whether a level is written, for a line
whose fields take work to make.

## What is written, and how

| `LUME_LOG` | writes |
|---|---|
| `debug` | everything |
| `info`, or not set | all but `debug` |
| `warning` | warnings and errors |
| `error` | errors |
| `off` | nothing |

**`LUME_LOG_FORMAT=json` writes each line as a JSON object**, with `time`,
`level` and `message` first, then the fields, a number as a number, so a
log store can add them up:

```text
{"time":"2026-11-21T13:29:24.502Z","level":"info","message":"serving","address":"http://127.0.0.1:8080"}
{"time":"2026-11-21T13:29:25.117Z","level":"info","message":"answered","method":"GET","path":"/api/health","status":200,"ms":0}
```

Both are read when the program starts.

`verity-lume` logs each request it answers — its method, path, status and
milliseconds — and each batch it reads.

## Not in it yet

- **A level for each module**, as `RUST_LOG=http=debug` gives.
- **Writing to a file**, or somewhere other than standard error: send
  standard error there.
