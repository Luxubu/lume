# PostgreSQL

> A first-party package, not part of the language: `packages/postgres/` in
> this repository, built on the Rust crate postgres. **Settled in 1.4**, after
> a preview in 1.3: a program that works with it keeps working across 1.x
> ([what is settled](../stability.md)).
> `examples/postgres_demo/` tries every part of it against a real server, and
> `examples/mdm/` uses it for a service that matches records.

## Using it

```toml
[dependencies]
postgres = { git = "https://github.com/Luxubu/lume", tag = "…" }
json = { git = "https://github.com/Luxubu/lume", tag = "…" }   # for JSON columns
```

```lume-skip
import postgres

def main -> () or Error:
  db = postgres.connect("postgresql://app:secret@localhost:5432/app")?
  db.execute("INSERT INTO people (name, age) VALUES ($1, $2)", ["Ada".sql, 36.sql])?
  for row in db.query("SELECT name, age FROM people WHERE age > $1", [30.sql])?:
    puts "#{row.str("name")?} is #{row.opt_int("age")?.or(0)}"
  ()
```

**`postgres.connect(url)` gives a `Db`**, or an `Error` that names the URL
with its password shown as `***`: the `user:password@` of a URL, a
`password=` in its query, or the `password=` of the `key=value` form. The URL is
`postgresql://user:password@host:port/dbname`, or the `key=value` form
`host=localhost user=app dbname=app`. **`postgres.pool(url, size)`** gives
a `Db` of `size` connections: as many statements run at once, for a
service that answers its requests in tasks.

**TLS** is as PostgreSQL's own client, libpq, has it. With no `sslmode`
in the URL, the connection is encrypted if the server offers it.
`sslmode=require` insists on it, and does not check the server's
certificate; `sslmode=verify-full` checks it, and the host's name in it;
`sslmode=disable` never encrypts.

## Statements and queries

| on a `Db` | gives | |
|---|---|---|
| `execute(sql, params)` | `Int or Error` | runs a statement: how many rows it changed |
| `query(sql, params)` | `[Row] or Error` | runs a query: its rows |
| `query_one(sql, params)` | `Row or Error` | the one row: an `Error` for none, or more |
| `query_opt(sql, params)` | `Row? or Error` | the row or `None`: an `Error` for more than one |
| `batch(sql)` | `() or Error` | statements with no parameters, any number of them: a schema, say |
| `transaction { \|tx\| ... }` | what the block gives | the block's statements, kept together or undone together |
| `copy(target, rows)` | `Int or Error` | many rows at once, with `COPY`: how many went in |
| `close` | `()` | ends every connection now; using the `Db` after is an `Error` |

**A `Db`'s connections end when its last copy goes**: one made in a
function for a while, a `pool` a task kept, is let go with it, as Rust lets
a value go at the end of its scope; `close` ends them sooner. Copies share
the connections, so a copy going ends nothing while another is still held.

**Parameters are `$1`, `$2` and so on in the SQL, and a list of values
beside it.** A value goes to the server apart from the query's text, so what
a user typed — `O'Neil; DROP TABLE people` — is a value and nothing more,
and is never written into the SQL by hand.

| parameter | is | for a parameter of type |
|---|---|---|
| `"Ada".sql` | `Text` | `text`, `varchar`, `char`, `name` |
| `36.sql` | `Int` | `smallint`, `int`, `bigint` — an `Error` if it does not fit, ``$1: 70000 does not fit a parameter of type `int2` `` — or `real`, `double precision` |
| `9.5.sql` | `Float` | `real`, `double precision` |
| `true.sql` | `Bool` | `boolean` |
| `"7f1c…".sql` | `Text` | `uuid` too: its text, with or without dashes |
| `postgres.decimal("12.50")` | `Decimal` | `numeric`, exactly; an `Int` or a `Float` goes there too |
| `postgres.time(seconds)` | `Time` | `timestamp`, `timestamptz` and `date`: seconds since 1970, as `Time.now` and `Time.parse` give them |
| `postgres.time_ms(ms)` | `Time` | the same in milliseconds, as `Time.now_ms` gives them, to keep a fraction of a second |
| `["a", "b"].sql`, `ids.sql` | `List` | an array, `text[]` or `int[]`, and so for `= ANY($1)`: each item as the array's item type asks |
| `postgres.data(doc)` | `Data` | `json`, `jsonb`: a `json.Json` document |
| `nickname.sql` | the value, or `Null` | an optional value of any of these, a `Str?` or an `Int?`: `None` is SQL's `NULL` |
| `postgres.maybe(v)` | the value, or `Null` | a `Value?`; `postgres.maybe(None)` is `NULL` alone, where `None.sql` would not say of what |

The statement is prepared first, so the server says what type each `$n`
is, and each value is sent as that type: `36.sql` goes to an `int` column
and a `bigint` alike. A value of another kind is an `Error` naming the
parameter and the type: ``$1: text cannot go to a parameter of type `int4` ``.

## Rows

**A `Row` is read by column name.** Each read gives the value or an
`Error`; the `opt_` form gives `None` for SQL's `NULL`, and the plain form
an `Error`, for a column that is never `NULL`:

| on a `Row` | gives |
|---|---|
| `int(name)`, `opt_int(name)` | `Int`, from `smallint`, `int` or `bigint` |
| `float(name)`, `opt_float(name)` | `Float`, from `real` or `double precision`, or an integer column |
| `str(name)`, `opt_str(name)` | `Str`, from `text`, `varchar`, `char` or `name` |
| `bool(name)`, `opt_bool(name)` | `Bool` |
| `json(name)`, `opt_json(name)` | `json.Json`, from `json` or `jsonb` |
| `time(name)`, `opt_time(name)` | seconds since 1970, in UTC, from `timestamp`, `timestamptz` or `date` — `Time.format` shows them |
| `time_ms(name)`, `opt_time_ms(name)` | the same in milliseconds |
| `strs(name)`, `ints(name)` | an array — `text[]`, `uuid[]`, `int[]` — as a `[Str]` or an `[Int]`: an item that is `NULL` is an `Error` |
| `list(name)`, `opt_list(name)` | an array's items as `Value`s, `NULL` among them |
| `str(name)` on a `uuid` | its text, `7f1c0e2a-58b4-…` |
| `str(name)`, `float(name)` on a `numeric` | its exact digits, `"1234.50"`, or the nearest `Float`; `int` if it is whole, `"5.00"` among them |
| `get(name)` | the `Value` as it came |
| `columns`, `values` | the columns' names, and their values, in order |

A column not there, or of another kind, is an `Error` that says so:
``no column `nmae`: the row has `name`, `age` `` and ``column `age` is
NULL``.

**Other column types** — `time`, `interval` and the rest — are not
read yet: the query says so, and how to read one as text meanwhile:
``column `t` is of type `time`, which this package does not read yet:
write `t::text` in the query``. PostgreSQL keeps a time to the microsecond;
`time` gives it to the second, and `time_ms` to the millisecond.

## When it fails

Every `Error` starts with the statement, cut short, then the server's own
words:

```text
`SELEC name FROM people`: syntax error at or near "SELEC"
`SELECT * FROM nobody`: relation "nobody" does not exist
`INSERT INTO people (name) VALUES ($1)`: null value in column "name" of relation "people" violates not-null constraint
`SELECT name FROM people WHERE age > $1 AND score > $2`: it has 2 parameters, and 1 was given
```

## Transactions

**`db.transaction { |tx| ... }` runs the block on one connection kept for
it**: what it does is kept if the block gives a value, and undone if it
gives an `Error`, or if the server will not keep it. `tx` is a `Db` like
any other while the block runs. A block of more than one line is a `do`
block, and what it gives is what `transaction` gives:

```lume-skip
moved = db.transaction do |tx|
  tx.execute("UPDATE accounts SET balance = balance - $1 WHERE id = $2", [10.sql, 1.sql])?
  tx.execute("UPDATE accounts SET balance = balance + $1 WHERE id = $2", [10.sql, 2.sql])
```

Or the work is a function of its own, given `tx`, where `return Error(...)`
ends it: `db.transaction { |tx| transfer(tx, 1, 2, 10) }`.

**A statement that fails undoes the whole transaction**, as PostgreSQL has
it, even if the block goes on past its `Error`: the server will keep
nothing more of it. So the block's value is not given back; the
transaction is undone, and gives
``a statement in the transaction failed, so all of it was undone``. Inside
another transaction, only its own part is undone:
``a statement in the transaction inside failed, so that part was undone``.

**A transaction's `Db` let go without being ended** — `db.begin` without
its `finish`, the function that held it gone — is undone, and its
connection goes back to the others clean.

**Inside a transaction, use `tx`.** `transaction` and `copy` on `tx` are
parts of it, each kept or undone on its own — an `Error` in one undoes only
what it did — and kept for good only when the outer transaction is. The
`Db` the transaction came from is for other work: on `connect`'s one
connection, which the transaction holds, a statement on it waits until
the transaction ends, and so, from inside the block, for ever.

## Many rows at once

**`db.copy(target, rows)` loads rows with PostgreSQL's `COPY`**, many times
quicker than an `INSERT` each. `target` is the table and the columns the
values are for; `rows` is a list of rows, or a generator of them, each a
list of values:

```lume-skip
n = db.copy("people (name, age)", people.map { |p| [p.name.sql, p.age.sql] })?
```

All of the rows go in, or none of them: a load of more than a few thousand
goes in parts of 50,000, all in one transaction, so a generator of millions
is never held whole. Each part is made while the server reads the one
before, so the program and PostgreSQL work at once; a row the server
refuses is an `Error` from `copy` all the same, and none of the rows stay.

The values go as `COPY`'s text, and the server reads each by its column's
type, so `copy` takes what PostgreSQL's own text does: `"12".sql` goes into
an `int` column, and a uuid in braces is a uuid, where as a parameter each
is an `Error`.

## Rows as they arrive

**`db.each(sql, params)` gives a query's rows as they arrive**, a few
hundred at a time, never all held at once — an `Iterator[Row or Error]`
for a `for`, so a table of millions is walked in the memory of a few
batches: 200,000 rows are read in a tenth of a second in 8 MB. New in
1.6, and settled in 1.7.

```lume-skip
for got in db.each("SELECT id, name FROM people ORDER BY id", []):
  row = got?
  write(row.str("name")?)
```

A failure — a query the server refuses, or one that fails partway, as a
division by zero in its hundredth row — is an `Error` among the rows, after
the rows that came before it, and ends them.

**A connection is kept for the query until its last row is read**, or the
loop stops early, with `break` or `return`, when it is let go at once. So
a statement on the same `Db` inside the loop takes another connection: on a
`pool` with one to spare it runs, as any statement does. With none to spare
— a transaction, which has one connection, or a `connect` — it would wait
for the loop that waits for it, so it is an `Error` instead: ``every
connection of this Db is kept by the rows of an `each` this loop is
reading``. Read the rows first, or use a pool.

## Migrations

**`db.migrate(dir)` brings the database up to date with the SQL files in a
folder**, as Verity applies its `migrations/`: each file not applied yet is
run, in the order of the names — `001_people.sql`, `002_email.sql` — in a
transaction of its own, and noted in the table `lume_migrations`, with a
checksum of its text. It gives the names of the files it ran. New in 1.6,
and settled in 1.7.

```lume-skip
ran = db.migrate("migrations")?
warn "applied #{ran}" if not ran.empty?
```

- **A file runs once.** Run `migrate` at every start: what is applied is
  left alone.
- **A file is not changed once applied**: one whose text differs from its
  checksum is an `Error`, ``migrations/002_email.sql was applied, and has
  changed since: a change is a new file``.
- **A file that fails is undone**, all of it, with the server's words:
  ``migrations/004_pets.sql: relation "owners" does not exist``. The ones
  before it stay applied; the ones after it wait.
- **Two programs migrating at once take turns**, by an advisory lock.

A file is one transaction, so it writes no `BEGIN` or `COMMIT` of its own,
and nothing PostgreSQL will not run in one, as `CREATE INDEX
CONCURRENTLY`. Files whose names do not end in `.sql` are left alone.
`lume_migrations` goes in the connection's first schema, `public` unless
the URL or a `SET search_path` says otherwise.

## Told of changes: `LISTEN` and `NOTIFY`

**`db.notify(channel, payload)` sends a notice; `postgres.listen(url,
channels)` hears them**, with a connection of its own, as each is sent —
from this program, another, or SQL's own `pg_notify` — so a service hears
of a change as it happens, on whichever instance made it. A notice sent in
a transaction is sent when the transaction is kept, and not at all if it is
undone; the same notice twice in one transaction is sent once. *A preview*,
new in 1.8 ([what is settled](../stability.md#previews)).

```lume-skip
l = postgres.listen(url, ["changes"])?
db.execute("INSERT INTO change (what) VALUES ($1)", ["merged".sql])?
db.notify("changes", "")?
for got in l.notices:
  n = got?
  puts "#{n.channel}: #{n.payload}"
```

| on a `Listener` | |
|---|---|
| `wait(ms)` | `Notice? or Error`: the next notice, waiting at most `ms` milliseconds; `None` when none came |
| `notices` | `Iterator[Notice or Error]`: each as it comes, for a `for`, until the listener is closed |
| `close` | stops listening, and ends its connection; a `wait` or `notices` going on ends too. A `Listener` let go — its last copy, as a generator that held one and was stopped early — does the same |
| `channels` | the channels it listens on |

A `Notice` has the `channel`, the `payload` and the `process_id` of the
server process that sent it. A channel's name is taken as written — `"Mixed
Case"` is not `"mixed case"` — as `pg_notify` takes it. A lost connection —
the server restarted, say — is an `Error`, from `wait` and among the
`notices`, with the server's words; listen again then.

**A notice sent while nothing listens is not kept**, so a program that
must not miss a change keeps the changes in a table, and reads what is new
when it hears of it: the notice says *look*, the table says *what*.
`verity-lume` keeps its changes so, and one listener per instance tells
its event streams. `wait` with a timeout lets a loop stop when it should,
`while server.open?`, as a loop over `notices` cannot until the listener is
closed.

## Prepared once

**Each statement is prepared once a connection**, the first time it runs,
and kept: the server plans it then, and each run after only sends its
values. Planning a query can take longer than running it, so a loop of
small statements runs many times quicker for it. `batch` forgets what was
kept, as SQL that changes tables does; a statement whose table changed
under it since is prepared afresh and run again. A program that makes its
SQL as it goes, rather than sending its values as parameters, fills the
table: past a thousand statements a connection, it starts again.

## Many tasks

**Copies of a `Db` share its connections.** Each connection lives on a
thread of its own, and a statement waits for one that is free: one, for
`connect`, so tasks take turns; `size` of them, for `pool`, so that many
run at once. A call waits for its answer, as `http`'s `send` waits for its
server, the same from plain code and from async code; to let other tasks
go on meanwhile, run a call in a task of its own,
`spawn: db.query(...)`.

## Trying it on your machine

A server in Docker is the quickest, on a port of its own:

```sh
docker run -d --name lume-postgres -e POSTGRES_USER=lume -e POSTGRES_PASSWORD=lume -e POSTGRES_DB=lume -p 127.0.0.1:5440:5432 postgres:16-alpine
```

`postgresql://lume:lume@127.0.0.1:5440/lume` is then the URL. The suite's
check, `examples/postgres_demo/check.sh`, uses that server, or the one
`LUME_PG_URL` names, and says it skipped where there is none.

## Not in it yet

Each of these could come in a later release without changing what is here:

- **The types above** that are read as text for now.
- **Migrations that go back down.** A change is undone by a new file.
