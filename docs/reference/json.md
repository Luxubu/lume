# JSON

> A first-party package, not part of the language: `packages/json/` in this
> repository. It began as the milestone 19 dogfood program, `examples/json/`.

## Using it

In a package's `lume.toml`, by path from a checkout of this repository, or
by git from anywhere:

```toml
[dependencies]
json = { path = "../lume/packages/json" }
# or
json = { git = "https://github.com/Luxubu/lume", tag = "…" }
```

The repository holds more than one package. A git dependency finds the one
named `json` by the name in its `lume.toml`, as Cargo does; see
[Packages](packages.md#packages-from-git-and-lumelock).

`examples/json_config/` is a whole program built on it, and its output is
checked by `tests/run.sh`.

`import json` is all a file needs: the package's `ToJson` extends of text,
numbers, `Bool`, lists and optional values come with it, as any `extend` does. Import
`json.Json` or `json.ToJson` by name only to write them without the prefix.
Messages still name them `json.Json` and `json.ToJson`.

## Reading

```lume-skip
import json
import json.Json

doc = json.parse(text)?          # Json or Error; the error gives the position
puts json.show(doc)              # one line, no spaces
puts json.pretty(doc)            # two spaces per level
```

A `Json` is one of `Null`, `Bool(b)`, `Num(n)` (a `Float`), `Str(s)`,
`Arr(items)` and `Obj(pairs)`. An object keeps its keys in the order they
were written. Match on it, or ask for what you expect:

| method | gives | |
|---|---|---|
| `get(key)` | `Json?` | the value under a key of an object |
| `at(i)` | `Json?` | an item of an array |
| `path("users.0.name")` | `Json?` | keys and positions separated by dots |
| `str`, `num`, `int`, `bool` | `Str?`, `Float?`, `Int?`, `Bool?` | the value, when it is that kind (`int` wants a number with no fraction, up to 2^53 either way, which a `Float` holds exactly) |
| `null?` | `Bool` | |
| `items` | `[Json]` | an array's items, or none; so `for x in doc` walks an array, and `doc.filter { .. }` works on it |
| `pairs`, `keys` | `[(Str, Json)]`, `[Str]` | an object's entries, or none |
| `kind` | `Str` | `"null"`, `"bool"`, `"number"`, `"string"`, `"array"` or `"object"` |

## A type's JSON, from its fields

**In a program that uses the package, a struct or an enum whose fields can
all be JSON has `to_json` and `T.from_json(doc)` already.** Nothing is
declared, and the file that defines the type need not import `json`: as with
an [interface](interfaces.md), having the parts is enough.

```lume-skip
import json

struct Address:
  street: Str
  zip: Str?

struct Member:
  name: Str
  years: Int
  address: Address
  tags: [Str]

def main:
  m = Member(name: "Ada", years: 12, address: Address(street: "1 Loop Rd", zip: None), tags: ["ops"])
  text = json.show(m.to_json)
  puts text     #=> {"name":"Ada","years":12,"address":{"street":"1 Loop Rd","zip":null},"tags":["ops"]}
  back = Member.from_json(json.parse(text)?)?
```

| a field of type | is written as | and read from |
|---|---|---|
| `Str`, `Int`, `Float`, `Bool` | a string, a number, `true` or `false` | the same; an `Int` wants a whole number |
| `json.Json` | the document as it is | anything at all |
| `[T]` | an array | an array |
| `T?` | the value, or `null` for `None` | the value; `null` or a missing key is `None`, as serde reads an `Option` |
| `{Str: T}` | an object, its keys in the map's order | an object |
| a struct or enum of yours | its own JSON | its own JSON |

An object's keys are the field names, in the order written. **An enum
whose variants hold nothing is a string**, its variant's name in snake
case: `Role.ReadOnly` is `"read_only"`. **One whose variants hold fields is
an object**, with the variant under `kind` and its fields beside it:
`Shape.Rect(2.0, 3.0)` is `{"kind":"rect","w":2,"h":3}`, and `Shape.Dot`
is `{"kind":"dot"}` — the discriminated union TypeScript reads.

**What was wrong is said with where it was**, as `path` writes a place:

| JSON read as a `Member` | error |
|---|---|
| `[1, 2]` | ``the JSON is an array, not an object`` |
| `{"name": "Ada"}` | `` `years` is missing `` |
| `{..., "address": {"street": "x", "zip": 2139}}` | `` `address.zip` is a number, not a string `` |
| `{..., "tags": ["a", 7]}` | `` `tags.1` is a number, not a string `` |
| an enum's string | `` `role` is `boss`, not one of `admin`, `steward`, `read_only` `` |

**A method of your own wins.** A type that writes its own `to_json`, or its
own `self.from_json(j: Json) -> T or Error`, keeps it, and a type holding
it uses it; an error from your own is told with where it was:
`` in `balance`: a sum of money is a string ``. A type may write one and be
given the other.

**A field that cannot be JSON leaves the type without the method** — a
block, a tuple, a `Db`, a map whose keys are not text, a type that has no
`to_json` of its own — and so does a type that takes type parameters.
Calling it says why:

```
error: `Job` has no field or method named `to_json`
  --> main.lume:9:19
  help: `Job` gets no `to_json` from its fields: `run` is a `(Int) -> Int`, which has none. Text, numbers, `Bool`, `json.Json`, lists, optional values and `{Str: T}` maps of them, and types with `to_json` have one
```

A program's own files get these methods. A package's types are as their
author wrote them: one meant to be JSON has its own `to_json`.

**The methods are made with the `json` package the program uses**, so they
take the one of Lume 1.6.0 or later. A program pinned to an older one builds
as it did when that was new, and its types have no `from_json` but their
own; nor has a type a `to_json`, where a field of it is of a type the older
package cannot write, as `T?` before 1.4.0 and `{Str: T}` before 1.6.0.
Calling one says so, and what to change:

```
error: `Todo` has no function `from_json`
  --> main.lume:8:12
  help: `Todo` gets no `from_json` from its fields: that takes the `json` package of Lume 1.6.0 or later, and this program has an older one. In `lume.toml`, take `json` with `tag = "v1.12.0"`
```

`http`, `log` and `postgres` bring the `json` of their own release with
them, and a program has one copy of a package: move them all to one tag.

`T.from_json_at(doc, at)` is the same as `from_json`, reading a value found
at `at` in a larger document, and the functions it uses are the package's
own: `json.str_at(v, at)`, `int_at`, `num_at`, `bool_at`, `items_at`,
`field_at(v, key, at)`, `list_at`, `map_at`, `opt_at` and `within`.
`examples/json_types/` is a program of such types.

## Reading a document field by field

A document of no type of yours is read a field at a time: `need_…` gives a
`T or Error` whose message names the field and what was wrong with it, and
`?` passes the first failure up:

```lume-skip
port = doc.need_int("port")?
```

| method | gives | the error, when it fails |
|---|---|---|
| `need(key)` | `Json or Error` | ``` `key` is missing ``` |
| `need_str(key)`, `need_num(key)`, `need_int(key)`, `need_bool(key)` | `T or Error` | ``` `years` is a string, not a whole number ``` |
| `need_items(key)` | `[Json] or Error` | ``` `members` is an object, not an array ``` |
| `opt_str(key)`, `opt_int(key)`, `opt_num(key)`, `opt_bool(key)` | `T? or Error` | missing or `null` is `None`; only the wrong kind is an error |

An optional field with a default is `opt_…` and `.or`, as serde reads an
`Option` field:

```lume-skip
port = j.opt_int("port")?.or(8080)     # absent or null: 8080; "80": an error
```

A number too large to be an `Int` exactly says so:
``` `size` is too large a number to be an `Int` exactly ```.

Add where you are with `map_error`, as `examples/json_config/` does for each
member of a list: ``Error("member #{i + 1}: #{e.message}")``.

## What `parse` refuses

It is strict RFC 8259, and every error ends with where it stopped:

| text | error |
|---|---|
| `[1, 2` | ``expected `,` or `]` at position 5`` |
| `{"a" 1}` | ``expected `:`, found `1` at position 5`` |
| `[1,]` | ``unexpected character `]` at position 3`` |
| `tru` | ``expected `true` at position 3`` |
| `"a\x"` | ``bad escape `\x` at position 4`` |
| `"\ud800"`, `"\udc00"`, `"\ud800A"` | ``lone surrogate at position …`` |
| `"abc` | ``unterminated string at position 4`` |
| `01` | ``a number cannot start with `0` at position 0`` |
| `1 2` | ``trailing characters at position 2`` |
| (nothing) | ``unexpected end of input at position 0`` |

Printing is strict too: a character below a space other than `\n`, `\t` and
`\r` is written as `\u00XX`, so what `show` writes always parses back.

## Writing

A type with `def to_json -> Json` fits the package's `ToJson` interface.
`Str`, `Int`, `Float`, `Bool`, a `Json` document itself, and lists,
optional values and `{Str: T}` maps of anything with `to_json` have it
already — `None` is `null` — so a list of your own values, or of documents,
writes itself, and a `Str?` field is one `.to_json`. A struct's own, which
it has [from its fields](#a-types-json-from-its-fields) unless it writes
one, is written by hand as:

```lume-skip
struct Member:
  name: Str
  years: Int

  def to_json -> Json = json.obj([("name", name.to_json), ("years", years.to_json)])

puts json.show(members.to_json)   # [{"name":"Ada","years":12},...]
```

`json.obj(pairs)` makes an object with its keys in that order. A number with
no fraction, up to 2^53, is written without one: `12`, not `12.0`.
