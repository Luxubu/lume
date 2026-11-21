# Crypto

> A first-party package, not part of the language: `packages/crypto/` in
> this repository, built on the RustCrypto crates — argon2, sha2, hmac —
> and getrandom. **Settled in 1.7**, after a preview in 1.6: a program that
> works with it keeps working across 1.x ([what is settled](../stability.md)).
> [Signed values](#signed-values) are still a preview.

What an app's logins and keys need, and nothing a beginner can hold wrong:
no keys to size, no modes to choose.

```toml
[dependencies]
crypto = { git = "https://github.com/Luxubu/lume", tag = "…" }
```

## Passwords

```lume-skip
stored = crypto.hash_password(password)?      # keep this, never the password
if crypto.verify_password(attempt, stored):
  puts "welcome back"
```

| | gives | |
|---|---|---|
| `crypto.hash_password(password)` | `Str or Error` | argon2id, with a salt of its own, as one string that holds all `verify_password` needs: `$argon2id$v=19$m=19456,t=2,p=1$...`. Each call gives a different string for one password |
| `crypto.verify_password(password, stored)` | `Bool` | whether it is the password `stored` was made from; a `stored` that is not such a string is `false` |

argon2id at its default cost takes a few tens of milliseconds a password,
on purpose: that is what makes guessing slow.

## Tokens, and keeping them

```lume-skip
session = crypto.token(32)            # hand this to the client
keep = crypto.sha256(session)         # keep only this, and look it up by it
```

| | gives | |
|---|---|---|
| `crypto.token(bytes)` | `Str` | random bytes from the operating system, as URL-safe base64 with no padding: 32 bytes is 43 characters — a session id, an API key, a reset link's secret |
| `crypto.random_int(low, high)` | `Int` | a random whole number from `low` to `high`, both in, each as likely as another |
| `crypto.sha256(text)`, `crypto.sha512(text)` | `Str` | the hash, as hex digits |
| `crypto.hmac_sha256(key, text)` | `Str` | HMAC-SHA256, as hex: what proves a value came from someone with the key |
| `crypto.equal(a, b)` | `Bool` | whether two secrets are the same, taking as long whatever they hold — compare tokens and signatures with this, not `==`, so the time it takes tells nothing |

Keeping a token's hash, not the token, means a copy of the database gives
no one a session: it is what Verity does with its sessions and API keys.

## Signed values

```lume-skip
cookie = crypto.sign(secret, "user:42")       # "dXNlcjo0Mg.Xg8f..."
match crypto.unsign(secret, cookie):
  Ok(value) -> puts value                     # user:42
  Error(e) -> puts e.message                  # it was changed
```

`crypto.sign(secret, value)` gives the value, URL-safe, then `.` and its
HMAC-SHA256 signature. A client may keep it — in a cookie — and give it
back; `crypto.unsign(secret, signed)` gives the value only if no one without
the secret changed it, and an `Error` saying so if anyone did. It is signed,
not hidden: anyone may read the value inside.

*A preview*, new in 1.6, as the rest of the package is not: nothing has
used it yet, and a value that should stop being good after a while may
want a place in its shape ([what is settled](../stability.md#previews)).

## Encodings

| | gives | |
|---|---|---|
| `crypto.base64(text)` | `Str` | `"hi"` is `"aGk="` |
| `crypto.base64url(text)` | `Str` | URL-safe, `-` and `_`, no padding |
| `crypto.from_base64(text)` | `Str or Error` | either kind, padded or not; an `Error` for what is not base64, or not UTF-8 text |
| `crypto.hex(text)` | `Str` | `"hi"` is `"6869"` |

Text is hashed, signed and encoded as its UTF-8 bytes.

## Not in it yet

- **Encryption**, to hide a value rather than sign it.
- **Bytes** that are not text: a key or a file's contents as raw bytes.
- **JSON Web Tokens**, for a token another service reads.
