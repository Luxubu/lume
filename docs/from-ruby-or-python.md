# Lume, coming from Ruby or Python

This page is for someone who writes Ruby or Python for a living, has a
service or a tool that has outgrown it, and wants Rust's speed without
learning Rust. It says what carries over, what is different, and the
shortest path from here to a service running in production.

Every ```` ```lume ```` example on this page is run by the test suite, and
prints what the `#=>` comments say.

## What carries over

Most of what your hands already do:

| Ruby | Python | Lume |
|---|---|---|
| `puts "hi #{name}"` | `print(f"hi {name}")` | `puts "hi #{name}"` |
| `xs.map { \|x\| x * 2 }` | `[x * 2 for x in xs]` | `xs.map { \|x\| x * 2 }` or `xs.map(_ * 2)` |
| `xs.select(&:even?)` | `[x for x in xs if x % 2 == 0]` | `xs.filter(_.even?)` |
| `xs.each_with_index` | `enumerate(xs)` | `xs.enumerate`, giving `(i, x)` |
| `{ "a" => 1 }` | `{"a": 1}` | `{"a": 1}`, a `{Str: Int}` |
| `h.fetch(k, 0)` | `d.get(k, 0)` | `m[k].or(0)` |
| `xs.group_by(&:zip)` | `itertools.groupby` (sorted first) | `xs.group_by { \|r\| r.zip }` |
| `class Point` with `attr_reader` | `@dataclass class Point` | `struct Point:` with fields |
| `nil` | `None` | `None`, of a `T?` |
| `raise` / `rescue` | `raise` / `except` | `Error("…")`, and `?` or `match` |
| duck typing | duck typing, `Protocol` | an `interface`: having the methods is enough |
| `require "x"` | `import x` | `import x` |
| Gemfile, `requirements.txt` | `pyproject.toml` | `lume.toml` |
| RSpec, Minitest | pytest | `test "…":` blocks and `lume test` |

```lume
struct Person:
  name: Str
  city: Str

def main:
  people = [Person(name: "Ada", city: "Leeds"), Person(name: "Bo", city: "Oslo"), Person(name: "Cy", city: "Leeds")]
  for city, here in people.group_by { |p| p.city }:
    puts "#{city}: #{here.map(_.name).join(", ")}"
  #=> Leeds: Ada, Cy
  #=> Oslo: Bo
  counts = {"soup": 2}
  puts counts["soup"].or(0) + counts["pie"].or(0)    #=> 2
```

A map keeps the order its keys went in, as a Ruby `Hash` and a Python
`dict` do.

## What is different

**Types are checked before the program runs.** Inside a function they are
worked out for you; at a function's edges you write them, so a reader and
the compiler both know what goes in and what comes out:

```lume
def total(prices: [Int]) -> Int = prices.sum

def main:
  puts total([3, 4, 5])    #=> 12
```

A mistake is found when you compile, with a message that names the fix,
not when a request reaches the bad line at three in the morning.

**There is no `nil` that can turn up anywhere.** A value that may be missing
is a `T?`, and Lume will not let you use it until you have said what
happens when it is missing:

```lume
def main:
  ages = {"ada": 36}
  puts ages["ada"].or(0)      #=> 36
  match ages["bo"]:
    Some(n) -> puts n
    None    -> puts "no age for bo"    #=> no age for bo
```

**Failure is a value, not an exception.** A function that can fail returns
`T or Error`. `?` hands the failure to the caller, as an exception would
travel up, but you can see it at every step, and a failure nobody looks at
is a compile error rather than a surprise:

```lume
def port(text: Str) -> Int or Error:
  n = text.to_int?
  if n < 1 or n > 65535:
    return Error("#{n} is not a port")
  n

def main:
  puts port("8080").or(0)     #=> 8080
  match port("99999"):
    Ok(p)    -> puts p
    Error(e) -> puts e.message    #=> 99999 is not a port
```

**You write when something changes, and nothing else about memory.** A
binding is fixed unless it is `var`; a method that changes its struct says
`var self`. There is no garbage collector, and no `&`, `.clone()` or
lifetime anywhere in your code: the compiler decides, for each use, whether
a value is lent, moved or copied, as a Rust programmer would by hand.

```lume
struct Cart:
  items: [Str]

  def add(var self, item: Str):
    items.push(item)

def main:
  var cart = Cart(items: [])
  cart.add("tea")
  cart.add("scone")
  puts cart.items.len    #=> 2
```

**There is a compile step.** `lume run app.lume` compiles and runs in one go;
the first build of a program that uses crates takes a while, and after that
an edit rebuilds in about a second. `lume build` makes the binary you deploy:
one file, with nothing to install beside it.

**An `Int` that overflows stops the program** under `lume run` and `lume
test`, rather than quietly becoming a big number as in Ruby and Python, or
wrapping as in C. `Int` is 64 bits.

## A service, the way you would write one

The packages a backend needs are in this repository, and settled:
[`http`](reference/http.md) to make requests and answer them,
[`postgres`](reference/postgres.md), [`json`](reference/json.md),
[`csv`](reference/csv.md), [`crypto`](reference/crypto.md) for passwords
and signed values, and [`log`](reference/log.md). Anything else is a crate
from crates.io, through [`import rust.<crate>`](reference/crates.md), with
no glue written by hand.

A struct whose fields can be JSON has `to_json` and `from_json` already, so
a JSON API is mostly routing:

```lume-skip
import http
import json

struct Order:
  id: Int
  dish: Str
  table: Int

def answer(req: http.Incoming, orders: [Order]) -> http.Reply:
  match (req.method, req.path.split("/").reject(_.empty?).to_list):
    ("GET", ["orders"]) -> http.reply_json(200, orders.to_json)
    ("GET", ["orders", id]) ->
      match orders.find { |o| o.id.to_s == id }:
        Some(o) -> http.reply_json(200, o.to_json)
        None    -> http.reply(404, "no order #{id}")
    _ -> http.reply(404, "nothing at #{req.path}")

def main -> () or Error:
  orders = [Order(id: 1, dish: "soup", table: 4), Order(id: 2, dish: "pie", table: 9)]
  server = http.listen("127.0.0.1:8080")?
  puts "listening on http://#{server.address}"
  for req in server.requests:
    req.respond(answer(req, orders))?
  ()
```

```text
$ curl localhost:8080/orders/2
{"id":2,"dish":"pie","table":9}
```

From here:

1. **[The tutorial](tutorial/README.md)**, lunches 1 to 14 for the language
   (an hour each; skim what you know), then
   [lunch 21](tutorial/21-http.md) for requests and
   [lunch 27](tutorial/27-a-small-web-service.md) for a service that answers
   them, with state that many requests share.
2. **[Lume on macOS, for a real app](macos.md)**: a service built for
   release and run by `launchd`, from nothing installed.
3. **[What is settled](stability.md)**: the parts you can build on, and the
   promise that a working program does not break without a warning release
   first.

## What you give up

Being straight about it:

- **You need a Rust toolchain** ([rustup.rs](https://rustup.rs)) wherever you
  build, because Lume's output is Rust. The binary you deploy needs nothing.
- **The first build is slow**; the crates a program uses are compiled once
  and shared by every program on the machine.
- **The ecosystem of Lume packages is small.** The crates are there instead,
  and most of what you would reach for a gem or a PyPI package to do has a
  crate.
- **Lume is young**, and largely the work of one person. The
  [stability promise](stability.md) and a suite of about 1,500 checks are
  the answer to that, but it is not yet a language with a community behind
  it.
- **A gap in the compiler can still reach rustc**: a program Lume accepted
  whose Rust does not compile. Lume says so plainly when it happens, and
  writes a report to send; it is always a bug in Lume, never in your
  program.
