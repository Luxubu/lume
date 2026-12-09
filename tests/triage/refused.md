A list that takes the wrong item
I expected this to be refused with a clear message, and it is, but is the help right?

```lume
def main:
  var ns = [1, 2]
  ns.push("three")
  puts ns
```
