# Functions and blocks

## Two shapes for a body

A `def` ends in `:` and an indented body, or in `= expr` on one line. They
mean the same thing. The last expression of a body is its result; there is no
`return` keyword at the end.

```lume
def add(a: Int, b: Int) -> Int:
  a + b

def mul(a: Int, b: Int) -> Int = a * b

def main:
  puts add(1, 2)    #=> 3
  puts mul(3, 4)    #=> 12
```

The `= expr` form may break after the `=` when the expression is long:

```lume
def shout(s: Str) -> Str =
  s.upcase + "!"

def main:
  puts shout("hi")    #=> HI!
```

`return` exists for leaving early, not for the last line:

```lume
def clamp(n: Int, lo: Int, hi: Int) -> Int:
  if n < lo:
    return lo
  if n > hi:
    return hi
  n

def main:
  puts clamp(0, 1, 3)    #=> 1
  puts clamp(2, 1, 3)    #=> 2
  puts clamp(5, 1, 3)    #=> 3
```

## Declared and inferred results

`-> T` is optional. Leave it off and the result is read from the body; this
works for a recursive function too.

```lume
def sub(a: Int, b: Int) = a - b

def neg(a: Int):
  0 - a

def fact(n: Int) = if n <= 1: 1 else: n * fact(n - 1)

def main:
  puts sub(9, 4)    #=> 5
  puts neg(7)       #=> -7
  puts fact(5)      #=> 120
```

Writing `-> T` makes the compiler check the body against it, and the mismatch
is reported at the body rather than at the call:

```lume-bad
def label(a: Int) -> Str:
  a

def main:
  puts label(1)
#! `label` returns `Str`, but this is an `Int`
```

A function whose body is only side effects has no result. Nothing is written
and nothing comes back:

```lume
def noisy(s: Str):
  puts s

def main:
  noisy("a")        #=> a
  puts "after"      #=> after
```

## A no-argument function needs `()`; a no-argument method does not

> Reviewers asked this round after round. The asymmetry is real.

**A function call always carries `()`, even with no arguments — a bare name
is a value, not a call. A method needs none, because the `.` already made it
a call; writing `()` on one anyway is allowed.**

```lume
def greet -> Str = "hi"

struct P:
  x: Int

  def double = x * 2

def main:
  puts greet()            #=> hi
  p = P(3)
  puts p.double           #=> 6
  puts p.double()         #=> 6
```

Dropping the `()` from the function is an error, and the compiler says so:

```lume-bad
def greet -> Str = "hi"

def main:
  puts greet
#! `greet` is a function; call it with `greet()`
```

## Changing an argument: `var` parameters

**A parameter marked `var` is the caller's own value, and the function may
change it.** Nothing is marked at the call — the declaration says it:

```lume
def add_one(var xs: [Int]):
  xs.push(1)

def main:
  var nums = [5]
  add_one(nums)
  puts nums    #=> [5, 1]
```

The caller's binding must itself be a `var`. Every other parameter is read
only, which is why most functions need no marking at all.

## The three block forms

A block is behaviour handed to a call. There are three spellings: an inline
`{ |x| ... }`, a `do |x|` with an indented body, and the `_` shorthand for
the simplest case.

```lume
xs = [1, 2, 3]
puts xs.map { |n| n * n }.join(",")    #=> 1,4,9
puts xs.map(_ * 10).join(",")          #=> 10,20,30
```

`do |x|` takes an indented body, for when one expression is not enough:

```lume
var total = 0
[1, 2, 3].each do |n|
  doubled = n * 2
  total += doubled
puts total    #=> 12
```

A block taking two names is written the same way:

```lume
puts [1, 2, 3].fold(0) { |acc, n| acc + n }    #=> 6
for i, w in ["a", "b"].enumerate:
  puts "#{i}:#{w}"                             #=> 0:a
                                               #=> 1:b
```

## How deep `_` goes

**`_` stands for the one argument, and everything after it is an ordinary
expression.** Method calls, chains of them, comparisons and arithmetic all
work; `_` is not limited to a single operator.

```lume
ws = ["ada", "bo"]
puts ws.map(_.upcase)            #=> ["ADA", "BO"]
puts ws.map(_.upcase.reverse)    #=> ["ADA", "OB"]
puts ws.filter(_.len == 2)       #=> ["bo"]
puts ws.map(_.len + 1)           #=> [4, 3]
puts [1, 2, 3].map(_ * 2 + 1)    #=> [3, 5, 7]
puts [1, 2, 3].filter(_ > 1)     #=> [2, 3]
```

The one rule is that **`_` may appear once**. A second one has nothing to
name it, so write the block out:

```lume-bad
puts [1, 2, 3].map(_ + _)
#! `_` may appear only once in a shorthand block
```

Once each, in two different blocks, is fine — an inner `_` belongs to the
inner block:

```lume
puts [[1, 2], [3]].map(_.map(_ * 2))    #=> [[2, 4], [6]]
```

## A function's name as a block

Where a block is expected, the name of a function that fits works instead.
No `()`, because the function is being handed over rather than called.

```lume
def double(n: Int) -> Int = n * 2

def main:
  puts [1, 2, 3].map(double)          #=> [2, 4, 6]
  puts ["a", "bb"].map(_.len).map(double)    #=> [2, 4]
```

A function of an imported module works the same way, by its qualified name:
with `import lib.text`, `words.map(text.shout)` and `words.filter(text.long?)`
hand over `text`'s functions, and so does passing `text.shout` to a block
parameter of your own. A module function that takes no arguments is still a
call when written bare — `text.banner` is its value — because there is nothing
to hand it.

```lume-skip
import lib.text

def main:
  puts ["ab", "lume"].map(text.shout)    # ["AB", "LUME"]
```

## Blocks of your own

A parameter typed `(A) -> B` takes a block, so the built-in methods are not a
closed set. `()` as the result means the block is run for what it does.

```lume
def keep[T](xs: [T], ok: (T) -> Bool) -> [T]:
  var out: [T] = []
  for x in xs:
    if ok(x):
      out.push(x)
  out

def times(n: Int, f: (Int) -> ()):
  var i = 0
  while i < n:
    f(i)
    i += 1

def main:
  puts keep([1, 2, 3, 4]) { |n| n % 2 == 1 }    #=> [1, 3]
  puts keep([1, 2, 3, 4], _ > 2)                #=> [3, 4]
  times(3) { |i| puts "run #{i}" }              #=> run 0
                                                #=> run 1
                                                #=> run 2
```

A block closes over what is around it, and may change it:

```lume
def each[T](xs: [T], f: (T) -> ()):
  for x in xs:
    f(x)

def main:
  factor = 10
  var total = 0
  each([1, 2, 3]) { |n| total += n * factor }
  puts total    #=> 60
```

**But not what the call it is handed to changes.** The block runs while
the call changes it: the receiver of a `var self` method, or what a `var`
parameter is given. It may use another field beside it, or what it needs
of it worked out first, as a `for var` body may not read its list:

```lume-bad
def grow_with(var ns: [Int], f: (Int) -> Int):
  for x in ns.to_list:
    ns.push(f(x))

def main:
  var ns = [1, 2]
  grow_with(ns) { |n| n + ns.len }
#! and this block runs while it does, so it cannot also use `ns`
```

```lume
def grow_with(var ns: [Int], f: (Int) -> Int):
  for x in ns.to_list:
    ns.push(f(x))

def main:
  var ns = [1, 2]
  k = ns.len
  grow_with(ns) { |n| n + k }
  puts ns    #=> [1, 2, 3, 4]
```

**A block a function calls at most once may give away what it closes
over** — an iterator, which can be walked only once — as Rust's `FnOnce` may.
A function that calls its block in a loop, or more than once on one path,
cannot be handed such a block:

```lume
def once(work: (Int) -> Int) -> Int = work(1)

def add_all(start: Int, xs: Iterator[Int]) -> Int:
  var t = start
  for x in xs:
    t += x
  t

def nums -> Iterator[Int]:
  for i in 1..3:
    yield i

def main:
  xs = nums()
  puts once { |n| add_all(n, xs) }    #=> 7
```

Handed to a function that may call it twice, the same block is refused, with
what to do instead; a block that only steps the iterator, `xs.next`, borrows
it, and may be called any number of times:

```lume-bad
def twice(work: (Int) -> Int) -> Int = work(1) + work(2)

def add_all(start: Int, xs: Iterator[Int]) -> Int:
  var t = start
  for x in xs:
    t += x
  t

def nums -> Iterator[Int]:
  for i in 1..3:
    yield i

def main:
  xs = nums()
  puts twice { |n| add_all(n, xs) }
#! this block takes `xs`, an iterator, which can be walked only once, but it may be called more than once
```

Methods take blocks the same way:

```lume
struct Bag[T]:
  items: [T]

  def each(f: (T) -> ()):
    for x in items:
      f(x)

def main:
  Bag(items: [1, 2]).each { |n| puts n }    #=> 1
                                            #=> 2
```

## A block with no argument

There is one, written `() -> ()`. **It needs either the empty `()` on the
call or the `do` form** — a bare `name { ... }` with nothing before the brace
and nothing inside the bars is not a call the parser will take. (A block that
*does* take parameters is fine after a bare name: `find_first { |i| i > 3 }`
works, because the `|` says it is a block.)

```lume
def twice(f: () -> ()):
  f()
  f()

def main:
  twice() { puts "tick" }    #=> tick
                             #=> tick
  twice do
    puts "tock"              #=> tock
                             #=> tock
```

```lume-bad
def twice(f: () -> ()):
  f()
  f()

def main:
  twice { puts "tick" }
#! expected the end of the line, found `{`
```

When some other argument already puts parentheses on the call, `{ ... }`
follows it with nothing else needed:

```lume
def time_it(label: Str, work: () -> ()):
  work()
  puts "done #{label}"

def main:
  time_it("a") { puts "inside" }    #=> inside
                                    #=> done a
  time_it("b") do
    puts "inside b"                 #=> inside b
                                    #=> done b
```

## What fits inside `{ }`

**One expression.** Lume ends a statement at the end of a line, and an inline
block is one line, so there is nowhere for a second statement to go. There is
no `;`.

```lume-bad
puts [1, 2, 3].map { |n| n * 2; n + 1 }
#! unexpected character `;`
```

```lume-bad
puts [1, 2, 3].map { |n| n * 2
  n + 1 }
#! expected the end of the line, found `n`
```

That one expression may be as large as you like, including an `if`:

```lume
puts [1, 2, 3].map { |n| if n % 2 == 0: "even" else: "odd" }.join(",")
#=> odd,even,odd
```

For more than one statement, use `do`.

## Names inside a block

A block parameter may reuse a name from around it. The outer one is untouched
after the block:

```lume
x = 5
puts [1, 2, 3].map { |x| x * 2 }    #=> [2, 4, 6]
puts x                              #=> 5
```

## `await` and `return` inside a block

**A block cannot wait.** It is a plain function, called by what it is handed
to, so `await` inside one is refused, in an `async def` too. Wait before the
call, or walk the items with a `for` loop, which can:

```lume-bad
def double(n: Int) -> Task[Int] = spawn: n * 2

async def main:
  puts [1, 2].map { |n| await double(n) }.to_list
#! `await` cannot be inside a block
```

```lume
def double(n: Int) -> Task[Int] = spawn: n * 2

async def main:
  puts await [1, 2].map { |n| double(n) }.to_list    #=> [2, 4]
```

Walking an async generator waits for each item, so it is refused inside a
block too: `.to_list`, `.sum`, `.each` or a `for` over one. Walk it before
the call, or in a `for` loop in place of the block:

```lume-bad
async def doubled(ns: [Int]) -> Iterator[Int]:
  for n in ns:
    t = spawn: n * 2
    yield await t

async def main:
  [1, 2].each do |n|
    puts doubled([n]).to_list
#! `.to_list` waits for items that arrive later, and it cannot be inside a block
```

**`return` in a block ends the block, not the function**, and Lume warns
that it does. What it ends it with is what the block gives back: a block
that gives back an `Int` needs `return` with one, and one that gives back
nothing takes `return` alone:

```lume-bad
def remap(xs: [Int], f: (Int) -> Int) -> [Int] = xs.map { |x| f(x) }.to_list

def main:
  puts remap([1, 2]) do |x|
    return if x > 1
    x
#! this block gives back an `Int`, so its `return` needs one
```

## `?` inside a block

> Reviewers guessed at this across rounds. The answer is narrow.

**`?` inside a block leaves the block, never the function around it** — and it
is only allowed when the block's own result type can carry the failure. A
block handed to `map` or `each` returns a plain value, so `?` there is
refused outright:

```lume-bad
def parse_each(xs: [Str]) -> [Int] or Error:
  xs.map { |s| s.to_int? }.to_list

def main:
  puts parse_each(["1"])
#! `?` cannot be used inside a block
```

**`try_map`, and `and_then` on a `T or Error`, are made for a block that may
fail.** Their block's result carries the failure, so `?` in it leaves the
block, and the first failure is what the call gives; `return` leaves it
too, with its value:

```lume
def parse_each(xs: [Str]) -> [Int] or Error:
  xs.try_map do |s|
    n = s.trim.to_int?
    if n < 0:
      return Error("#{n} is below zero")
    n

def main:
  puts parse_each(["1", " 2"])    #=> Ok([1, 2])
  puts parse_each(["1", "x"])     #=> Error("`x` is not an integer")
  puts parse_each(["-3"])         #=> Error("-3 is below zero")
```

A parameter typed `(A) -> B or Error` is a different matter. There `?` is the
block's own early exit, and the caller of the block sees an `Error`:

```lume
def run(f: (Str) -> Int or Error) -> Str:
  match f("nope"):
    Ok(n)    -> "got #{n}"
    Error(e) -> "the block stopped: #{e}"

def caller -> Str:
  r = run do |s|
    n = s.to_int?
    n * 2
  "and we carried on — #{r}"

def main:
  puts caller()
  #=> and we carried on — the block stopped: Error("`nope` is not an integer")
```

Note the last line of that block: a bare value where `T or Error` is wanted is
the implied `Ok`, exactly as in a function, and `return Error(...)` leaves the
block as it would a function. **A block whose result is a `T?`
has the matching implied `Some`**: its last line may be the bare value, and
`?` on an optional value leaves the block with `None`. Writing `Some(...)` out,
as below, means the same.

```lume
def pick(f: (Int) -> Str?) -> Str:
  f(0).or("nothing")

def main:
  puts pick do |n|
    s = ["a", "b"][n]?
    Some(s.upcase)
  #=> A
```

## Blocks as values

**A block can be kept: put in a binding, a field, a list, a map or a tuple,
or handed back from a function.** Its type says what it takes and gives, and where it goes
has to say it, because a block on its own names no types:

```lume
def double(n: Int) -> Int = n * 2

def adder(n: Int) -> (Int) -> Int = { |x| x + n }

def main:
  f: (Int) -> Int = { |x| x * 3 }
  g: (Int) -> Int = double
  add10 = adder(10)
  steps: [(Int) -> Int] = [f, g, add10]
  puts steps.map { |s| s(1) }.to_list    #=> [3, 2, 11]
  puts add10                             #=> <block>
```

A block kept in a map is found by its key and called at once, `ops["add"]!(2,
3)`; one in a tuple is called by its part, `rule.1(7)`:

```lume
def main:
  ops: {Str: (Int, Int) -> Int} = {"add": { |a, b| a + b }, "mul": { |a, b| a * b }}
  rule: (Str, (Int) -> Bool) = ("even", { |n| n % 2 == 0 })
  puts ops["mul"]!(6, 7)             #=> 42
  puts "#{rule.0}: #{rule.1(4)}"     #=> even: true
  puts ops                           #=> {"add": <block>, "mul": <block>}
```

A kept block is called like a function, `f(1)`. One in a field is called like
a method, `rule.check(s)`, or by its bare name inside the type. A kept block
can be handed on wherever a block is wanted: `xs.map(add10)`, or to a
function of your own.

A block that is the value of an expression is called straight away by
writing the arguments right after it, with no space — `adder(1)(5)`,
`steps.at(0)(3)` — and can be handed on without a name, as in
`run_on(twice(double), 3)`:

```lume
def adder(n: Int) -> (Int) -> Int = { |x| x + n }

def main:
  puts adder(1)(5)                  #=> 6
  puts adder(1)(adder(2)(3))        #=> 6
  steps: [(Int) -> Int] = [adder(10)]
  puts steps.at(0)(3)               #=> 13
```

A value that may be absent must be unwrapped first — `steps.first!(3)` — and
only a block can be called this way:

```lume-bad
def double(n: Int) -> Int = n * 2

def main:
  puts double(2)(3)
#! `double(...)` is an `Int`, not a block, so it cannot be called
```

**It copies in what it uses when it is made**, as Rust's `move` closure does
and as `spawn:` does. So it can outlive the function that made it — `adder`'s
`n` lives on in the block it returns — and it may go to another task. For the
same reason it cannot change a `var` it copied, because the change would land
on the copy; a `shared var` is the one thing it changes where it lives:

```lume-bad
def main:
  var count = 0
  inc: () -> () = do
    count += 1
  inc()
#! `count` was copied into this block when the block was made
```

```lume
def main:
  shared var total = 0
  add: (Int) -> () = { |x| total += x }
  add(3)
  add(4)
  puts total    #=> 7
```

A `var` the block copied can still be changed or replaced outside it; the
block keeps the copy it made:

```lume
def main:
  var xs = [1, 2]
  size: () -> Int = do
    xs.len
  xs = xs + [3]
  puts size()   #=> 2
  puts xs.len   #=> 3
```

Because a `shared var` is not copied, a kept block that reads one sees the
value as it is when the block runs, not when it was made:

```lume
def main:
  shared var total = 0
  report: () -> Int = do
    total
  total += 5
  puts report()    #=> 5
  total += 1
  puts report()    #=> 6
```

A kept block inside a method cannot use `self` or its fields — it may outlive
the value — so bind what it needs to a name first.

**A function may keep the blocks it is given.** `compose` below keeps `f` and
`g` in the block it returns, and `twice` keeps its `f` by handing it to
`compose`. Nothing is written to say so: Lume sees it, and passes a kept block
where one is kept and an ordinary one everywhere else.

```lume
def double(n: Int) -> Int = n * 2

def compose(f: (Int) -> Int, g: (Int) -> Int) -> (Int) -> Int = { |x| g(f(x)) }

def twice(f: (Int) -> Int) -> (Int) -> Int = compose(f, f)

def main:
  inc_then_double = compose({ |x| x + 1 }, double)
  quad = twice(double)
  puts inc_then_double(3)    #=> 8
  puts quad(5)               #=> 20
```

**A block has no `==`.** Whether two blocks do the same thing cannot be
checked, as in Rust, so `==` on blocks — or on a struct holding one — is
refused. Such a struct still prints, with `<block>` for the block:

```lume
struct Rule:
  name: Str
  check: (Str) -> Bool

def main:
  r = Rule(name: "long", check: { |s| s.len > 3 })
  puts r.check("hello")    #=> true
  puts r                   #=> Rule(name: "long", check: <block>)
```

```lume-bad
def main:
  f = { |x| x + 1 }
#! a block used as a value needs its type said where it goes
```

In Rust a kept block is an `Arc<dyn Fn>`, called through a pointer. A block
handed straight to a call is not kept, and costs nothing: it is compiled into
the call, as before.

### When an enum is the better choice

**When the choices are known, name them in an `enum` and `match` on it.** The
enum can be printed, compared and saved, which a list of blocks cannot:

```lume
enum Step:
  Double
  AddOne
  Square

def apply(s: Step, n: Int) -> Int:
  match s:
    Double -> n * 2
    AddOne -> n + 1
    Square -> n * n

struct Pipeline:
  steps: [Step]

  def run(n: Int) -> Int:
    var out = n
    for s in steps:
      out = apply(s, out)
    out

def main:
  p = Pipeline(steps: [Double, AddOne, Square])
  puts p.run(3)              #=> 49
  puts p                     #=> Pipeline(steps: [Double, AddOne, Square])
  puts p.steps.contains?(Square)    #=> true
```

Keep blocks for behaviour that comes from outside the type — a caller's rule,
a callback, a step built at run time.

`examples/blocks.lume`, `examples/blocks_of_your_own.lume` and `examples/kept_blocks.lume` are longer
runnable versions of this page.
