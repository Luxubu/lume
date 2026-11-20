# Absence and failure

Lume has two different things, and keeping them apart is most of what there is
to learn.

| | written | means | built from |
|---|---|---|---|
| absence | `T?` | there may be nothing here | `Some(x)` / `None` |
| failure | `T or Error` | this may have gone wrong, and there is a reason | `Ok(x)` / `Error("why")` |

**`T?` when nothing is wrong** — a lookup that missed, a list that was empty.
**`T or Error` when something went wrong and you want to say what.**

```lume
puts [10, 20][1]     #=> Some(20)
puts [10, 20][9]     #=> None
puts "42".to_int     #=> Ok(42)
puts "x".to_int      #=> Error("`x` is not an integer")
```

## A bare value is the implied `Some` and the implied `Ok`

**In a function that returns `T?`, a plain `T` means `Some(it)`; in one that
returns `T or Error`, it means `Ok(it)`.** You write the good case as a plain
value and only the bad case by name:

```lume
def first_even(xs: [Int]) -> Int?:
  for x in xs:
    if x % 2 == 0:
      return x
  None

def half(n: Int) -> Int or Error:
  if n % 2 == 1:
    return Error("odd")
  n / 2

def main:
  puts first_even([3, 4, 5])    #=> Some(4)
  puts half(8)                  #=> Ok(4)
```

A `() or Error` function that reaches its end without failing has succeeded;
nothing needs writing at the end.

**So it is wherever a `T?` or a `T or Error` is wanted**: an argument for
such a parameter, and a binding declared so. A plain value is `Some` or
`Ok`, and `Error("...")` is the failure:

```lume
def described(age: Int or Error) -> Str:
  match age:
    Ok(n) -> "#{n} years"
    Error(e) -> "unknown: #{e.message}"

def main:
  puts described(36)                       #=> 36 years
  puts described(Error("not given"))       #=> unknown: not given
  later: Str or Error = Error("not yet")
  puts later                               #=> Error("not yet")
```

## `.or(default)`

The shortest way past either one. It takes the value or the default, and gives
you a plain `T` you can go on using:

```lume
puts [10, 20][1].or(0)     #=> 20
puts [10, 20][9].or(0)     #=> 0
puts "42".to_int.or(0)     #=> 42
puts "x".to_int.or(0)      #=> 0
puts "x".to_int.or(0).abs  #=> 0
```

## `match` on `Ok(x)` / `Error(e)`

```lume
def main:
  for s in ["42", "x"]:
    match s.to_int:
      Ok(n) -> puts "got #{n}"
      Error(e) -> puts "failed: #{e.message}"

#=> got 42
#=> failed: `x` is not an integer
```

`Some(x)` / `None` is the same shape for a `T?`:

```lume
def main:
  for i in [1, 9]:
    match [10, 20][i]:
      Some(n) -> puts "item #{n}"
      None -> puts "nothing there"

#=> item 20
#=> nothing there
```

## `Error` carries a message, and nothing else

`Error` has exactly one field:

```lume-bad
match "x".to_int:
  Ok(n) -> puts n
  Error(e) -> puts e.code
#! `Error` has fields message
```

`e.message` is the text. Printing the `Error` itself shows it quoted, the way
[printing](printing.md) shows any value inside another:

```lume
def main:
  match "x".to_int:
    Ok(n) -> puts n
    Error(e) ->
      puts e              #=> Error("`x` is not an integer")
      puts e.message      #=> `x` is not an integer
```

The built-in failures say what they were given:

```lume
puts "x".to_int      #=> Error("`x` is not an integer")
puts "x".to_float    #=> Error("`x` is not a number")
```

## Returning a failure

A function that may fail says `-> T or Error`.

**A bare `T` returned from such a function is wrapped in `Ok` for you.** You
never write `Ok(...)` yourself:

```lume
def half(n: Int) -> Int or Error:
  if n % 2 != 0:
    return Error("#{n} is odd")
  return n / 2

def main:
  puts half(10)   #=> Ok(5)
  puts half(7)    #=> Error("7 is odd")
```

**A value that is already a `T or Error` passes through — it is not wrapped
again.** So a function can simply hand back what it got:

```lume
def parse(s: Str) -> Int or Error:
  return s.to_int

def main:
  puts parse("5")   #=> Ok(5)
  puts parse("x")   #=> Error("`x` is not an integer")
```

There is no `Ok(Ok(5))` anywhere in that.

The last expression of the function is its value, as usual, so the `return` is
optional at the end — including on an `if`/`else` where one branch fails:

```lume
def half(n: Int) -> Int or Error:
  if n % 2 != 0:
    Error("#{n} is odd")
  else:
    n / 2

def main:
  puts half(10)   #=> Ok(5)
  puts half(7)    #=> Error("7 is odd")
```

## A failure nothing looks at is a compile error

> New in milestone 34, and the rule most likely to catch you out if you have
> written Go or Rust: there is no dropping a failure by accident.

Lume will not let a failure go unlooked-at. There are three forms of the rule.

**An `Error(...)` written as a statement does nothing, so it is rejected.** You
meant `return`:

```lume-bad
def check(n: Int) -> Int or Error:
  if n < 0:
    Error("negative")
  n * 2

def main:
  puts check(3)
#! this failure is thrown away, because nothing returns it
#! write `return Error(...)` to stop here with it
```

The fix is `return Error("negative")`. An `Error(...)` that *is* the function's
value — the last expression, or the last expression of a branch — is fine, as
in `half` above; that one is returned.

The same holds in a function declared `-> () or Error`: an `Error(...)` on a
line of its own, other than the last, is refused with the same message, and
the fix is the same `return`.

**At the end of such a function, a branch's last call is its value**, as
the function's own last line is: when an `if` or a `match` ends the
function, an arm that ends in a call giving `() or Error` gives what that
call gave.

```lume
def save(name: Str) -> () or Error:
  return Error("no name") if name.empty?
  puts "saved #{name}"

def store(names: [Str]) -> () or Error:
  match names.first:
    Some(n) -> save(n)
    None -> save("")

def main:
  puts store(["ada"])    #=> saved ada
                         #=> Ok(())
  puts store([])         #=> Error("no name")
```

With a line after the `match`, the arm is no longer the function's end, and
its call is a failure nothing looks at, refused as any other.

**A call that can fail, standing on its own line, is rejected**:

```lume-bad
def may_fail() -> Int or Error:
  return Error("nope")

def main:
  may_fail()
  puts "done"
#! can fail, and nothing here looks at the result
#! pass the failure on with `?`, handle it with `match`, or say you mean to drop it: `_ = ...`
```

For a call that gives `() or Error`, which has no result to look at, the
message ends "nothing here looks at whether it did" instead.

**`_ = ...` is how you say you mean to drop it.** Nothing is hidden: the
intent is right there in the line. `_` is no name: write `_ = ...` as many
times as you like, for any value, including an optional you do not need.

```lume
def may_fail() -> Int or Error:
  return Error("nope")

def main:
  _ = may_fail()
  puts "done"    #=> done
```

## `?` — pass the failure up

`?` unwraps the value, or returns from the current function with the failure.
It is how a function that calls failing things stays readable:

```lume
def double(s: Str) -> Int or Error:
  n = s.to_int?
  return n * 2

def main:
  puts double("21")   #=> Ok(42)
  puts double("x")    #=> Error("`x` is not an integer")
```

**`?` only works where the failure has somewhere to go** — in a function whose
own return type can carry it. In a plain `main` it is rejected, with the fix
spelled out:

```lume-bad
n = "x".to_int?
puts n
#! `?` returns the error early, but `main` does not return `T or E`
#! write `def main(...) -> Type or Error`, or handle the error with `match` or `.or(default)`
```

`main` may declare it, and then a failure ends the program with that message
and exit status 1:

```lume
def load(s: Str) -> Int or Error:
  return s.to_int

def main -> () or Error:
  n = load("21")?
  puts n * 2     #=> 42
  return ()
```

`?` works on a `T?` too, in a function that returns a `T?`:

```lume
def head(xs: [Int]) -> Int?:
  first = xs.first?
  return first + 0

def main:
  puts head([5, 6])   #=> Some(5)
  puts head([])       #=> None
```

The two do not mix, and the compiler names the conversion for each direction.
`?` on a failure inside a `T?` function:

```lume-bad
def f(s: Str) -> Int?:
  n = s.to_int?
  return n

def main:
  puts f("3")
#! `?` on an `Int or Error` returns the error, but `f` returns `Int?`
```

`?` on an absence inside a `T or Error` function:

```lume-bad
def f(xs: [Int]) -> Int or Error:
  n = xs.first?
  return n

def main:
  puts f([3])
#! `?` on an optional value returns `None`, but `f` returns `Int or Error`
#! turn the absence into an error first: `.or_error("what went wrong")?`
```

`.or_error(msg)` is that bridge — it turns a `T?` into a `T or Error` by
giving the absence a reason:

```lume
def f(xs: [Int]) -> Int or Error:
  n = xs.first.or_error("empty list")?
  return n

def main:
  puts f([3])   #=> Ok(3)
  puts f([])    #=> Error("empty list")
```

## `Error(e) -> e`, not `Error(e) -> Error(e)`

> Reviewers who wrote a `match` over a failure reached for `Error(e)` first,
> round after round.

When you `match` on a failure, the `e` bound by `Error(e)` **is already an
`Error`**. To pass it on, give it back as it is:

```lume
def parse(s: Str) -> Int or Error:
  match s.to_int:
    Ok(n) -> n * 2
    Error(e) -> e

def main:
  puts parse("21")   #=> Ok(42)
  puts parse("x")    #=> Error("`x` is not an integer")
```

Writing `Error(e)` wraps an `Error` in an `Error`, and the compiler stops you:

```lume-bad
def parse(s: Str) -> Int or Error:
  match s.to_int:
    Ok(n) -> n * 2
    Error(e) -> Error(e)

def main:
  puts parse("21")
#! `Error` field `message` is `Str`, but this is an `Error`
```

To add context, `map_error` replaces the failure and lets a value through,
as Rust's `map_err` does:

```lume
def retries(v: Str) -> Int or Error = v.to_int.map_error { |e| Error("retries: #{e.message}") }

def main:
  puts retries("3")    #=> Ok(3)
  puts retries("x")    #=> Error("retries: `x` is not an integer")
```

Or, with more to do on each side, take the result apart with `match` and
build a new `Error` from the text:

```lume
def parse(s: Str) -> Int or Error:
  match s.to_int:
    Ok(n) -> n * 2
    Error(e) -> Error("parsing #{s}: #{e.message}")

def main:
  puts parse("21")   #=> Ok(42)
  puts parse("x")    #=> Error("parsing x: `x` is not an integer")
```

## `!` — unwrap or stop

`!` takes the value out, and **stops the program** if there is none. It is the
blunt instrument, and the compiler warns every time you use it:

```lume
puts "7".to_int!    #=> 7
```

That runs and prints `7`, but the compiler writes this to standard error on
the way past:

```
warning: `!` stops the program if the value is missing or an error
  --> quick.lume:2:18
  |
2 |   puts "7".to_int!
  |                  ^
  help: fine in tests and quick scripts; elsewhere use `match`, `?` or `.or(default)`
```

Give it a failure instead and the run ends there, with the message and
status 101, as every stop does:

```
$ lume run bad.lume       # bad.lume says: puts "x".to_int!
error: `x` is not an integer
  --> bad.lume:1
  |
1 | puts "x".to_int!
```

Use it in a test or a throwaway script. In anything that has to keep running,
use `.or`, `match` or `?`.

## Where the program stopped

Whatever stops a program while it runs — `!` on a failure, `xs.at(i)` past
the end, a division by zero, an overflow, an `assert` outside a test — Lume
says what happened, then where: the file, the line, and the line itself, as
a compile error does.

```
$ lume run seats.lume
door
error: no item at 5 — the list has 3
  --> seats.lume:5
  |
5 |   puts tables.at(5)
```

Below the message come the file as it was named on the command line, the
line, and the line itself: `  --> file:line`, two spaces in, as a compile
error has it. There is no column and no caret: the whole line is what ran. As in a compile error, the gutter is as wide as the line
number, so line 12 is shown as `12 | ...` under `   |`.

The line is the one the failure happened on, which is not always the one
that called it: a method, a type's own function, a block, a generator,
another module, or a task stops on its own line — and a step of a chain
written over several lines (`.map { |n| n.to_int! }`) on that step's line.

**An `assert` outside a test** says `assert failed:`, as Rust's
`assertion failed:` does, with both sides when it compares:

```
error: assert failed: total == 5
  left:  4
  right: 5
  --> stock.lume:4
  |
4 |   assert total == 5
```

**A task that stops is told where it is awaited**, which is where it stops
the program — as Rust's `JoinHandle` hands a task's panic on, and as a
task's `T or Error` comes home there. Until then the program goes on, and
the line named is the task's own:

```
$ lume run kitchen.lume
waiting for the kitchen
error: no item at 2 — the list has 2
  --> kitchen.lume:1
  |
1 | async def cook(dishes: [Str], i: Int) -> Str = dishes.at(i)
```

So what a program prints does not depend on when its tasks happen to stop.
A task that stops and is never awaited does not stop the program, as in
Rust, but is not lost: when the program ends it is told, as `error: a task
that was never awaited stopped: ...`. A test
that stops is told by `lume test` in the form of a failed `assert`, as
`bill.lume:12: stopped: ...` (see [Tests](testing.md#what-a-failure-says)).

`LUME_BACKTRACE=1` adds the line of the generated Rust, for a bug in Lume
itself. A stack overflow, from recursion too deep, is still told the way Rust
tells it, with no line.

## The other methods

On a `T?`:

```lume
def main:
  x: Int? = Some(3)
  y: Int? = None
  puts x.some?                  #=> true
  puts y.none?                  #=> true
  puts x.map { |n| n * 2 }      #=> Some(6)
  puts x.or_error("nothing")    #=> Ok(3)
  puts y.or_error("nothing")    #=> Error("nothing")
```

On a `T or Error`:

```lume
def main:
  r = "x".to_int
  puts r.ok?                 #=> false
  puts r.error?              #=> true
  puts r.ok                  #=> None
  puts r.or(0)               #=> 0
  puts r.map { |n| n + 1 }   #=> Error("`x` is not an integer")
```

`r.ok` is a `T?` — the value if it succeeded. `r.error` is an `Error?`, the
other way round:

```lume
def main:
  puts "x".to_int.error    #=> Some(Error("`x` is not an integer"))
  puts "7".to_int.error    #=> None
```

Neither `T?` nor `T or Error` can be used as if it were the value. A method or
some arithmetic straight on one is an error, and the message tells you how to
get past it:

```lume-bad
x = "abc"[1]
puts x.upcase
#! it may be absent, so `.upcase` cannot be called on it directly
#! unwrap it first: `match` on `Some(x)`/`None`, or `.or(default).upcase`
```
