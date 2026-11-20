# CSV

> A first-party package, not part of the language: `packages/csv/` in this
> repository, written in Lume. **A preview**, new in 1.4: its shape may
> change in a 1.x release, each change listed in `CHANGELOG.md` under
> **Preview:** ([what is settled](../stability.md#previews)).
> `examples/mdm/` loads a file of 2,000 records with it.

## Using it

```toml
[dependencies]
csv = { git = "https://github.com/Luxubu/lume", tag = "…" }
```

```lume-skip
import csv

def main -> () or Error:
  sheet = csv.read("people.csv")?
  name = sheet.column("name")?
  for row in sheet.rows:
    puts row.at(name)
  File.write("names.csv", csv.write(["name"], sheet.rows.map { |r| [r.at(name)] }.to_list))
```

**It reads CSV as RFC 4180 has it**, as spreadsheets and Python's `csv`
write it:

- a field may be quoted, and a quoted field keeps its commas and line
  breaks; `""` inside quotes is one quote;
- spaces are part of a field, as they are in the RFC;
- a line ends in `\n` or `\r\n`, and a byte-order mark at the start is
  dropped;
- a blank line is no row.

## Reading

| | gives | |
|---|---|---|
| `csv.read(path)` | `Sheet or Error` | a file: its header, then its rows |
| `csv.parse(text)` | `Sheet or Error` | the same from text |
| `csv.rows(text)` | `[[Str]] or Error` | every row, the header among them, for a file with no header |

A `Sheet` has the `headers` and the `rows`, each row a `[Str]` as long as
the header; a shorter or longer row is an `Error` that names the line it
starts on: ``line 3 has 2 fields, and the header has 4``. Every `Error`
counts lines as a text editor does, so a field over two lines moves the
rows after it down one.

| on a `Sheet` | gives | |
|---|---|---|
| `column(name)` | `Int or Error` | the column's position: ``no column `zip`; the columns are name, age`` |
| `value(row, name)` | `Str or Error` | a row's field, by the column's name |
| `records` | `[[(Str, Str)]]` | each row as names and values, in the header's order |

What is not CSV says where it is:

```text
line 2: a quote is never closed
line 1: a quote inside a field that is not quoted; quote the whole field, and write a quote as ""
line 4: `x` after a quoted field's closing quote
```

## Writing

| | gives | |
|---|---|---|
| `csv.field(text)` | `Str` | one field, quoted if it holds a comma, a quote, a line break, or space at either end |
| `csv.line(fields)` | `Str` | one row, with no line ending |
| `csv.write(headers, rows)` | `Str` | a whole file, each line ended with `\n` |

What `write` writes, `parse` reads back as it was: a row of one empty
field is written `""`, since a blank line is no row.

## Not in it yet

- **Reading a file as it arrives**, a row at a time; `read` holds it whole.
- **Another separator**, a tab or a semicolon.
