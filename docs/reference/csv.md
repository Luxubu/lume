# CSV

> A first-party package, not part of the language: `packages/csv/` in this
> repository, written in Lume. **Settled in 1.7**, after a preview from
> 1.4: a program that works with it keeps working across 1.x
> ([what is settled](../stability.md)).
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
| `csv.each(path)` | `Iterator[(Int, [Str]) or Error]` | a file a row at a time, as it is read, never held whole: the line each starts on, and its fields |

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

### A file a row at a time

**`csv.each(path)` reads a file as it is walked**, with the rules `rows`
has, so a file of a million rows takes the memory of one: 200,000 rows of
five fields are read in 0.13 s in under 2 MB. The header is a row like any
other, each row comes with the line it starts on, and each may be any
length: what to do with a short row is the program's to say. What is not
CSV is an `Error`, naming the file and the line, and ends it; a file that
cannot be read is an `Error` at the start. The file is closed at its end,
or as soon as a loop stops early, with `break` or `return`.

```lume-skip
var header: [Str] = []
for got in csv.each("people.csv"):
  (line, row) = got?
  if header.empty?:
    header = row
  elif row.len != header.len:
    warn "line #{line} has #{row.len} fields"
  else:
    keep(header.zip(row))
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

- **Another separator**, a tab or a semicolon.
