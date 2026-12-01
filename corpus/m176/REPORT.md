# Review 176: ownership edge cases

The reviewer's report, as written. File names are theirs: `oNN_*` are here
as they are; their `min/` repros are here as `r_*`.

Compiler: `/tmp/lumebin/lume` (1.9.0), every run with `LUME_INCREMENTAL=0`.
I learned the language from README.md, docs/tour.md and docs/reference/*,
and did not read compiler/src.

## Totals (o01–o46, each program as first written)

| class | count | programs |
|---|---|---|
| ok | 33 | o01–o08, o10–o26, o28, o35–o40, o42 |
| rustc leak | 9 | o30, o31, o32, o33, o34, o43, o44, o45, o46 |
| wrong output | 0 visible, 1 hidden | o44: once its leak is cut out, it prints the wrong value. The same bug shows in min/q5, q6, p14. |
| Lume error | 4 | o09, o27, o29 (doubtful); o41 (right) |
| crash/panic | 0 | |

All four refused programs run correctly once rewritten. Cutting the failures
down, plus 38 small probes in `min/`, gave 9 distinct leak classes and 1
silent wrong-output bug. Apart from those bugs, every hand-computed `.exp`
matched.

## Findings, ranked by how likely a real user is to hit them

### 1. RUSTC LEAK: `+=` on a Str or list field outside the type's own methods (E0308 / E0368)

The most common case: it is how anyone builds a report, buffer or log held
in a struct. Every right-hand side fails: a literal, a local, interpolated
text, another struct's field. Inside a `var self` method it works; `x.n += 1`
on an Int field also works.

```lume
struct P:
  name: Str

def main:
  var p = P("ab")
  p.name += "!"
  puts p.name
```

Expected `ab!`; rustc: expected `&str`, found `String`. The same for
`p.name += s`, `p.name += q.name`, `ps[0].name += "!"`, `r.body += "- " +
item + "\n"` in a loop, `p.name += p.name`. On a list field, `p.tags +=
["y"]`: `+=` cannot be applied to type `Vec<String>`.

### 2. WRONG OUTPUT (silent): `self = ...` in a `var self` method is thrown away

Lume accepts it with no warning, but the generated Rust is a new unused
local. This is the natural way to write an enum state machine.

```lume
enum Light:
  Red
  Green

  def flip(var self):
    match self:
      Red -> self = Green
      Green -> self = Red

def main:
  var l = Light.Red
  l.flip
  puts l
```

Expected `Green`, got `Red`. The same on a struct, on payload variants, and
in o44's `Door`. The docs never say `self` can be assigned. If it can't be,
Lume should refuse it.

### 3. RUSTC LEAK: match on a field in a `var self` method, assign that field in the arm, then use the bound name (E0506)

The "take the pending item" pattern, and the shape of state machines. If the
assignment is the last use of the binding, it compiles.

```lume
enum State:
  Playing(track: Str)
  Paused(track: Str)

struct Player:
  state: State

  def toggle(var self):
    match state:
      Playing(t) ->
        state = Paused(t)
        puts "paused #{t}"
      Paused(t) -> state = Playing(t)
```

rustc: cannot assign to `self.state` because it is borrowed. The same in o34
and o44. On locals it works, and so does a method's own list field.

### 4. RUSTC LEAK: a map entry's method whose argument reads the same map (E0502)

```lume
def main:
  var index: {Str: [Int]} = {}
  for w in ["a", "b", "a"]:
    index[w].push(index.len)
  puts index
```

The same with `m["b"].push(m["a"].or([]).sum)` and in o46.

### 5. RUSTC LEAK: in a `for var` body, reading the list being walked or calling a method of `self` (E0502)

```lume
struct C:
  n: Int

def main:
  var cs = [C(1), C(2)]
  for var c in cs:
    c.n += cs.len
  puts cs
```

Inside a method it fails the same way: `for var c in cells: c.n += size`,
where `def size = cells.len`. Reading another field works.

### 6. RUSTC LEAK: a block that changes the collection, or `self`, that it is walking (E0502 / E0500)

The docs promise "changing a collection while looping over it walks a copy",
and `for x in xs: xs.push(..)` does work. The block forms don't:
`zs.each { |z| zs.push(z + 1) }`; a user-defined `each(xs) { |x| xs.push(x *
10) }`; `pending.each { |p| record(p) }` inside a `var self` method, where
`record` is a `var self` method.

### 7. RUSTC LEAK: a `var` receiver or `var` parameter given an argument that reads the same value (E0502)

```lume
struct Bag:
  items: [Str]

  def add_from(var self, xs: [Str]):
    for x in xs:
      items.push(x)

def main:
  var c = Bag(["q"])
  c.add_from(c.items)
  puts c
```

Also inside a method, `add_from(extra)`; `ps[0].befriend(ps.at(1).name)`;
`a.absorb(a)`; and a free function with a `var` parameter given the same
list twice, `add_all(a, a)`.

### 8. RUSTC LEAK: `for var x in xs` that replaces the whole item, `x = ...` (E0308)

For numbers this is refused ("would change copies"). For `Str` items or a
generic `T`, Lume accepts `for var w in ws: w = w.upcase` and emits `x =
value` where `x: &mut T`. The fix is either to emit `*x = ...` or to refuse
it as for numbers.

### 9. RUSTC LEAK (rare): self-append, `s += s` / `xs += xs` (E0502)

`s = s + s` works.

## Doubtful Lume errors

1. **`ps[1].inv.push("shield")`** (o27) is refused: "`.push` would change a
   temporary copy". The README says `xs[i].field = v` and `xs[i].method(...)`
   reach the item directly, and `ps[1].inv[0] = "axe"` is accepted.
2. **`fs.push({ |x| x * k })`** (o09) is refused: "`push` does not take a
   block", with `fs: [(Int) -> Int]` declared. Binding it first works.
3. **`puts t.0.1`** (o29): `0.1` is lexed as a float.
4. **Changing a recursive enum in place**: `match self: Node(l, x, r) ->
   l.insert(v)` is refused with help "declare it with `var l = ...` on line
   8". Line 8 is the match pattern, where no `var` can go.
5. **A field named `next`**: accepted in the declaration and as `s.next` from
   outside; bare `next` inside a method gives "unexpected keyword `next`
   here".
6. o41 (judged right): `def bump(var self)` in an interface needs a return
   type. The help example `def area -> Float` should mention `-> ()`.

## What held up

The same value twice in one read-only call; partial field moves with the
struct used afterwards, nested three deep; blocks capturing and changing
`var`s, kept blocks in fields and lists; loops that reuse a list afterwards;
`for var` with `var self` methods; early returns from loops over borrowed
lists; matching on enums with Str/List payloads then using the value again;
`group_by`, `sort_by`, `partition`, `max_by`, `enumerate` over fields;
generic `Holder[T]` and `Cell[T]` with moves; interface values used twice;
recursive enum trees; swapping and shadowing; maps: insert then use,
`groups[i.name].push(i)`, merge, walking one map while reading another.
