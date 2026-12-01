# Brief: ownership edge cases (milestone 176)

Lume works out ownership itself: the programmer never writes `&` or
`.clone()`. Its largest risk is a program it accepts whose generated Rust
does not compile, a *rustc leak*. Find leaks and wrong outputs around
ownership.

- Learn the language from README.md, docs/tour.md and docs/reference/ only;
  do not read the compiler.
- Write about thirty small programs, each printing enough to check, with the
  output worked out by hand in `.exp` before the first run.
- Aim at: one value used twice in a call; fields moved out of a value still
  used; lists of structs, maps of lists, optionals of structs; blocks that
  capture and change; loops that consume then reuse; returning a field or a
  borrowed item; `match` on enums with text and list payloads; chains over
  fields; text built with `+=`; generics and interfaces with moves;
  recursion over a tree; shadowing and swapping; maps updated in place.
- Class each as ok, wrong output, Lume error (right, or a false refusal),
  rustc leak, or crash; rank what is wrong by how likely a user is to meet
  it, each with the smallest program that shows it.
