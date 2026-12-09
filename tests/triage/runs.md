Sorting by two keys prints the wrong order?
This prints Bo before Al, which I did not expect:

```lume
struct P:
  name: Str
  age: Int

def main:
  ps = [P(name: "Bo", age: 30), P(name: "Al", age: 30)]
  for p in ps.sort_by { |p| p.age }:
    puts "#{p.name} ```"
```

@someone said sort_by is stable.
