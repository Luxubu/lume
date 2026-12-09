# Review corpus

Programs written by an independent reviewer after milestone 14, without
knowledge of the compiler: nine realistic programs (`p*.lume`) and small
edge-case probes (`edge/*.lume`). At the time of the review, none of the
nine compiled as first written, and about 40% of all probes ended in a
leaked rustc error. See the consolidated review for the ranked findings.

These are not in `tests/run.sh` yet. They are the bar for milestones
15–17: every file here either runs correctly or fails with a Lume error.

## m17/ — second review round

Thirty programs written by a second independent reviewer after milestone 17,
from the README and three examples only, aimed at the new surface: `|`
alternatives, the exhaustiveness checker, the new methods, statements in
inline blocks. Their first run: 20 ok, 5 rustc leaks (two causes: `map_values`
with a method call in the block, `Str` parameter `+` literal), 1 crash
(`clamp` with the bounds reversed spoke Rust), 4 correct compile errors,
**0 wrong outputs**. All three defects are fixed; `REPORT.md` is the
reviewer's report as written. Every file has an `.expected` and runs in
`tests/run.sh`.

## m18/ — third review round

Thirty programs by a third independent reviewer after milestone 18, from the
README and the examples only, on sets, character slicing, and how those
combine with interfaces, modules, async, tests and the formatter. Their first
run: 14 ok, 9 Lume errors, 7 rustc leaks, 1 crash, 2 silently wrong outputs
(a change landing on a temporary copy), 1 formatter defect — and, again, no
wrong set or slice semantics. All ten ranked problems are fixed; `REPORT.md`
is the reviewer's report. `s31_block_param_matrix.lume` is not the reviewer's:
it is the regression test written while fixing finding 3, every block method
over every item shape (225 cells). `*.exp` files are the reviewer's
hand-computed expectations, kept as evidence; `*.expected` is what the suite
compares.

## m176/ — ownership review round

Forty-six programs (`o*.lume`) by a reviewer who learned Lume from the
README, the tour and the reference alone, aimed at what a compiler that
works out ownership could get wrong: a value used twice in a call, fields
moved out of a value still in use, blocks that capture and change, `for var`,
`match` arms that change what they match, maps of lists, generics,
recursion. Their first run: 33 ok, 9 rustc leaks, 4 Lume errors (3 of them
doubtful), 0 crashes. Cut down, with 38 more probes (`r_*.lume`), the leaks
were nine causes, and one change was silently lost: `self = ...` in a `var
self` method. Every cause is fixed (milestone 176); a `for var` whose body
reads the list it changes is now refused with a way that works.
`REPORT.md` is the reviewer's report; `BRIEF.md` is what they were asked.
The `o09`, `o27`, `o29` and `o30` here are their first tries, refused then,
running now. `*.exp` are their hand-computed outputs (`o46.exp` has a slip
of theirs: `r_p3` expects what Lume prints); `*.expected` is what the suite
compares.

## m177: a form on its way out, warned first

`w01_self_replace_warned`: `self = ...` where it can replace nothing —
outside a method, in a read-only one, with a value of another type. Lume
1.9 compiled each as a new name never read; 1.10 warned and did the same,
as the promise asks before a form compiled is refused, and 1.11 refuses
them: the program no longer builds, and its first error is what it prints.
`examples/errors/self_replace_*` hold each of the three. In a `var self`
method of the right type it replaces the value.

## m183: a lent item, on an older rustc

`a01_lent_text_item`: an item of a text list lent where it is (milestone
178) and handed to a function taking `Str`, a method, a `match`, a
comparison and an interpolation. rustc 1.95 took the `&str` wanted there for
the type of the list's items and refused it; the newest rustc did not, so CI
passed and a Mac with 1.95 could not build the suite's own runner.

## m185: what the program generator found

`g01_generated_shapes`: the shapes `tools/lumegen` wrote in its first
runs that Lume accepted and rustc refused. Each was cut down from a
generated program and is written here as one line or loop, with its output
worked out by hand:
- a lazy step added to a list;
- `+=` of lazy steps;
- `+=` on a list's item, a `var` parameter, and the item of `for var`;
- `for` and `each` over lazy steps of a list the body changes;
- a field walked by a block that changes `self`;
- a map entry set from the map;
- `l = l` in a block.

The generator runs in the suite with a fixed seed, and nightly with a new
one.

## m187: the program generator, in async code

`g01_async_method_lent`: an `async def` method given a field, a part of
the value it is called on, or a list built for the call. Lume 1.11.2
accepted `await b.more(b.nums)` and then did not build it. Found by
`tools/lumegen` once it wrote async methods.

## m188: a name read with `?` after a copy of it

`a01_try_after_copy`: `u = t`, and then `t?`, in each place the copy and
the `?` can be. The lexer keeps `t?` as one word, and the code generator
did not count it as a use of `t`, so the copy moved `t`. Lume 1.11.2
accepted each function and rustc refused it. Found in milestone 184.

## m189: the program generator, in blocks

Found by `tools/lumegen` once it wrote blocks; each did not build with
Lume 1.11.2.

`g01_block_reads_all_self`: in a `var self` method, a block handed a
field that changes another field and reads all of `self`.

`g02_block_replaces_what_it_closes_over`: `ws = ws.map { ... }` in a block
handed to a function of the program's own.

A block handed to a call that changes what it reads, the third, is now
refused at the line: `examples/errors/block_uses_what_call_changes.lume`
and `block_uses_var_argument.lume`.

## m191: the program generator, writing wrong programs

Found by `lumegen wrong`, which breaks one rule in each program lumegen
writes, and by writing it; each did not build with Lume 1.11.3.

`g01_long_tuples`: a tuple of four items or more, printed and handed to a
generic function.

`g02_near_the_new_refusals`: what is a step away from the programs now
refused, and builds as before: a block reading one field while a method
changes an item of another, a `for var` body reading a field beside its
list, a task started inside a block that waits, a field of a `var`
changed through a method, and a bare value stored where an optional is
wanted, in a field too.

The rest are now refused at the line, in `examples/errors`:
`list_item_wrong_type`, `field_assign_wrong_type`,
`list_position_assign_wrong_type`, `at_wrong_type`,
`field_of_immutable_changed`, `await_in_block`,
`block_return_without_value`, `block_uses_list_of_item`,
`for_var_holder_used`, `kept_block_calls_own_method`,
`task_list_in_own_loop`, `tuple_too_long`; and
`message_names_argument` names an argument as written.

## m194: a program whose file's name starts with a digit

`1st_with_tasks`: a program that starts tasks, so cargo builds it, in a
file whose name starts with a digit. Cargo names the project after the
file, and refuses such a name; Lume 1.11.4 accepted the program and then
said the Rust it made did not compile.

## m195: a task given away in a loop or a block that runs again

`a01_given_away_and_left`: tasks and a generator from outside a loop,
given away in it where nothing can come round to them gone — the loop is
left by `break` or `return` after, in every arm of a `match`, or the name
is given a new task first — and in blocks called at most once. Lume 1.11.4
built each of these too; the ones it should not have built, where the
loop or block does come round, are now refused, and are in
`examples/errors`.

## m196: what a sweep of the program generator found before 1.11.5

`a01_replaced_in_a_block`: `s = Cell(i, s).label`, and `s` put in a list,
in blocks called again, a block inside a block, a block called once with
`s` used after it, and a generator's loop, where `s` is from outside. Lume
1.11.4 accepted each and the Rust it made did not compile, as the old
value went into the new one without a copy. The same in a plain loop
built, and still does.

`a02_changed_only_in_a_block`: a `shared var` changed only in a block
inside a `spawn:` — a kept block, in tasks a loop starts, a block handed
to a function, an `each` block, a task in the task — and read after the
task; and a `var` put in a struct or a list, then changed only in a
block. Lume 1.11.4 accepted each and the Rust it made did not compile, as
a name a block only gives a value was not counted as used there.

The other two findings mean nothing Rust can build, and are refused: an
async generator walked inside a block, in
`examples/errors/async_walk_in_block.lume`, and `.at` given a position
that is not an `Int` where its item is handed to a function, in
`examples/errors/at_position_handed_on.lume`.
