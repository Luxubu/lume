A sum Lume accepts does not build

```lume
# What a gap in Lume looks like to the person whose program fell into it:
# `LUME_RUSTC_FAILURE_TEST=1` breaks the Rust made for the first statement
# here, as a gap in the compiler would.

def total(prices: [Int]) -> Int:
  sum = prices.sum
  sum

def main:
  puts total([3, 4, 5])
```
