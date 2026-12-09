# HTTP

> A first-party package, not part of the language: `packages/http/` in this
> repository, built on the Rust crate ureq. `examples/http_demo/` uses it,
> and `tests/http_local.sh` runs that against a server on this machine.

## Using it

```toml
[dependencies]
http = { git = "https://github.com/Luxubu/lume", tag = "…" }
json = { git = "https://github.com/Luxubu/lume", tag = "…" }   # for .json
```

```lume-skip
import http
import json

def main -> () or Error:
  r = http.get("https://api.example.com/items")?
  if not r.ok?:
    warn "the server said #{r.status}"
    Env.exit(1)
  items = r.json?                    # the body, parsed
  puts items.path("0.name").map(json.show).or("none")
  ()
```

## Requests

| call | sends |
|---|---|
| `http.get(url)`, `http.delete(url)` | no body |
| `http.post(url, body, content_type)`, `http.put(…)` | a body, with its `Content-Type` |
| `http.post_json(url, doc)` | a `Json` document, as `application/json` |
| `http.send(method, url, headers, body)` | any method, headers of your own as `[(Str, Str)]`, a body (`""` for none) |

Each gives `Response or Error`. **Only a request that could not be made is
an `Error`**: no connection, a URL that does not parse, no answer in time
(30 seconds, unless the request says otherwise). The message names the method and the URL. **A 404 or a 500 is a
`Response`** like any other, as Python's `requests` and Rust's `reqwest`
have it: look at `ok?` or `status`. **A redirect is followed**, up to
five, as ureq does: a `301`, `302`, `303`, `307` or `308` with a
`Location` gives the answer from there. Any other status, a `201` with a
`Location` among them, is the answer.

### Built a step at a time

**`http.request(method, url)` gives a `Request`**, and each step gives a
new one, as Rust's `reqwest::RequestBuilder` does:

| step | |
|---|---|
| `.header(name, value)` | one more header; of two with one name, in any case, only the later is sent |
| `.with_body(text, content_type)` | a body, with its `Content-Type` |
| `.with_file(path, content_type)` | a file as the body, read as it is sent, never held whole; its length goes first, as `Content-Length` |
| `.with_form(pairs)` | a form as the body, `[(Str, Str)]` written as `http.form` writes it, as `application/x-www-form-urlencoded` |
| `.with_upload(fields, files)` | a form with files, as a browser sends an upload (`multipart/form-data`): `fields` are names and values, `files` are names, paths and types (`""` for `application/octet-stream`); each file is read as it is sent, and the length of it all goes first |
| `.with_query(pairs)` | names and values added to the URL's query — after a `?`, or the query it has, and before a `#fragment` |
| `.timeout(ms)` | how long to wait for an answer, in milliseconds |

A body step sets the request's `Content-Type`, taking the place of one an
earlier step gave; a later body step takes the place of an earlier body.

and then one of:

| call | gives | |
|---|---|---|
| `req.send` | `Response or Error` | waits for the whole answer |
| `await req.fetch` | `Response or Error` | the same, in async code, as other tasks go on |
| `req.open` | `Opened or Error` | the status and headers as soon as they arrive; the body after, as it arrives |
| `req.send_parts(parts)` | `Response or Error` | a body of the parts of an `Iterator[T]` of `Str`, each sent as the sequence makes it, then waits for the whole answer |

```lume-skip
r = http.request("GET", url).header("Accept", "text/plain").timeout(5000).send?
```

## Responses

| field or method | is |
|---|---|
| `status` | the status code, an `Int` |
| `ok?` | a 2xx status |
| `body` | the body, as text |
| `header(name)` | `Str?`, the name in any case |
| `headers` | `[(Str, Str)]`, names in lower case, in the order sent |
| `json` | `Json or Error`: the body, parsed with the `json` package |

## A body as it arrives: `open`

**`req.open` gives an `Opened`**: `status`, `headers`, `ok?` and
`header(name)` at once, and the body after, through one of

| method | gives |
|---|---|
| `o.lines` | `async Iterator[Str]`: a line at a time, without line endings, as the server writes them |
| `o.chunks` | `async Iterator[Str]`: the pieces as they arrive, each whole characters |
| `o.events` | `async Iterator[http.Event]`: the body as [server-sent events](#events-as-they-happen), each as it arrives, as a browser's `EventSource` reads them; the pings between them passed over |

so a large body, or one the server writes slowly — a log, a feed — is
handled as it comes, never held whole. The body can be walked once; a loop
that stops early, with `break`, lets it go, and its connection closes.
**The request's timeout is how long to wait for the status and headers,
and then for each piece of the body**, not for all of it: a stream that
sends something that often — a ping — is read for as long as it goes on. These
are async sequences, with their chains and methods
([Async generators](collections.md#async-generators-async-def-with-yield)),
so they are walked in async code:

```lume-skip
async def main -> () or Error:
  o = http.request("GET", "https://example.com/events").open?
  puts o.status
  for line in o.lines.filter { |l| l.starts_with?("data:") }.take(10):
    puts line
  ()
```

## A body sent as it is made

**`.with_file(path, content_type)` sends a file as it is read**, so a
large one is never held whole; a file that is not there is an `Error`,
named with its method and URL, as every request's `Error` is: ``PUT
http://example.com/up: cannot read `/no/such/file`: No such file or
directory (os error 2)``.
**`req.send_parts(parts)` sends a body made of a sequence's parts**, each
as the sequence makes it — a generator's, say — in chunks, as HTTP/1.1
sends a body whose length is not known yet, the way Rust's `reqwest` sends
a body from a stream:

```lume-skip
def rows(n: Int) -> Iterator[Str]:
  for i in 1..n:
    yield "row #{i}\n"

def main -> () or Error:
  up = http.request("PUT", "https://example.com/upload").with_file("big.csv", "text/csv").send?
  puts up.status
  made = http.request("POST", "https://example.com/rows").header("Content-Type", "text/plain").send_parts(rows(10000))?
  puts made.status
  ()
```

`send_parts` takes the parts by move, as any `Iterator[T]` parameter does,
and sets aside a body `with_body` or `with_file` gave.

## URLs and forms

A URL carries only some characters as they are, and a form — what a
browser sends from a `<form>`, and what a query is — writes its names and
values a particular way. **These write and read them**, as Python's
`urllib.parse` does:

| call | gives | |
|---|---|---|
| `http.encode(text)` | `Str` | a piece of a URL — a path segment, a value — with every byte but letters, digits and `-._~` as `%XX` |
| `http.decode(text)` | `Str or Error` | the other way |
| `http.form(pairs)` | `Str` | names and values as `a=1&b=two+words`: each encoded, a space as `+` |
| `http.parse_form(text)` | `[(Str, Str)] or Error` | the other way, in order; a name with no `=` has the value `""` |
| `http.value(pairs, name)` | `Str?` | the value of `name` in such a list, the first if it comes twice: `http.value(req.params?, "q")` |

```lume-skip
import http

def main:
  puts http.encode("a café")                    #=> a%20caf%C3%A9
  puts http.decode("a%20caf%C3%A9")             #=> Ok("a café")
  puts http.form([("q", "pie & tea"), ("n", "2")])    #=> q=pie+%26+tea&n=2
  puts http.parse_form("q=pie+%26+tea&n=2")     #=> Ok([("q", "pie & tea"), ("n", "2")])
  puts http.decode("100%")
  #=> Error("`%` in `100%` is not a byte written as `%` and two hex digits")
```

**Decoding is an `Error`** for a `%` without two hex digits after it, and
for bytes that are not UTF-8 text: ``"`%FF` does not decode to UTF-8
text"``. The message names the text given to `decode`; for `parse_form`, the
name or value that would not decode. A query or a form is a list of pairs, not a map, because a name
may come more than once, and the order can matter; to look one up, use
`find`.

## Many requests at once

A request waits for its answer. To make many at once, `await req.fetch`
in `spawn:` bodies; or make each with `send` in a `spawn:` body that
awaits nothing, and it runs on a pool of its own (see
[Concurrency](concurrency.md#a-task-that-waits-without-await)).
`examples/healthcheck/` does this, and `examples/http_demo/` does both.

## Serving

Settled in 1.2, after a release as a preview; built on the Rust crate
tiny_http. Lunch 27 teaches it.

**`http.listen(address)` gives a `Server`**, or an `Error` when the
address cannot be listened on — one taken already, or one that does not
parse. Port 0 asks the system for a free one, which `server.port` then
says:

```lume-skip
import http

def main -> () or Error:
  server = http.listen("127.0.0.1:8080")?
  puts "listening on http://#{server.address}"
  for req in server.requests:
    match (req.method, req.path):
      ("GET", "/") -> req.respond(http.reply(200, "hello"))?
      _ -> req.respond(http.reply(404, "no #{req.path} here"))?
  ()
```

| on a `Server` | |
|---|---|
| `address`, `port` | where it listens: `127.0.0.1:8080` and `8080` |
| `accept` | waits for the next request: `Incoming or Error`, an `Error` once the server is closed |
| `requests` | every request as it comes, for a `for`, until the server is closed |
| `incoming` | the same as an async sequence: in async code, other tasks go on while it waits |
| `close` | stops listening; an `accept` waiting then gives an `Error` |
| `open?` | `Bool`: false once it is closed, by `close` or a signal — for work beside the server to stop with it |
| `close_on_signal` | the same server, closed when the program is told to stop ([below](#stopping-when-told-to)) |
| `whole_bodies(up_to)` | the same server, reading a body whole only up to `up_to` bytes: a longer one, and any upload, is left to be [saved as it arrives](#uploads-and-long-bodies) |

**Each request is an `Incoming`**, its body read whole before it is given:

| on an `Incoming` | |
|---|---|
| `method`, `path` | `"GET"`, `"/menu"`: the path without its query, as it was sent — `%20` stays `%20`; `http.decode` reads it |
| `query` | what follows `?` in the URL, as it was sent; `""` for none |
| `headers`, `header(name)` | as a `Response`'s: names in lower case, found in any case |
| `peer` | the address the connection came from, without its port: `"203.0.113.5"`, `"::1"`; `""` when it is not known. Behind a proxy, the proxy's ([below](#behind-a-proxy)) |
| `body`, `json` | the body as text, or parsed: an `Error` for a body that is not JSON, ``the body is not JSON: ...`` with the parser's words. On a server that reads [`whole_bodies`](#uploads-and-long-bodies) up to a length, an upload or a longer body is not read: `body` is `""` and `json` says how to read it |
| `body_left`, `upload?` | whether the body was left unread, and whether it is a form with files |
| `params` | the query's names and values, decoded as `http.parse_form` decodes them |
| `cookie(name)` | `Str?`: the value of the cookie of that name the request sent, read from its `Cookie` header |
| `form` | a form sent as the body, decoded the same way |
| `respond(reply)` | sends the answer: `() or Error` |
| `respond_parts(reply, parts)` | sends the answer with a body made as it is sent ([below](#an-answer-sent-as-it-is-made)) |
| `respond_events(events)` | sends server-sent events, each as it is made ([below](#events-as-they-happen)) |

**A request is answered once**: a second `respond` is an `Error` — ``GET
/menu has been answered already`` — and so is a status outside 100 to 599:
``600 is not an HTTP status: one from 100 to 599``. A refused answer sends
nothing, so the request can still be answered.
A request never answered — a handler that gave up, an `Error` passed on
before `respond` — is answered `500` as soon as the last copy of it goes,
so its client is not left waiting. **A server, too, is let go with its
last copy**: it stops listening, as `close` would. And a body `open`ed and
never read closes its connection when the `Opened` goes.

**An answer is a `Reply`**, built as a request is:

| | |
|---|---|
| `http.reply(status, text)` | text, as `text/plain; charset=utf-8` |
| `http.reply_json(status, doc)` | a `Json` document, as `application/json` |
| `.header(name, value)` | one more header; of two with one name, in any case, only the later is sent — but `Set-Cookie`, one for each cookie, every one |
| `.with_body(text, content_type)` | a body, in place of the one before |
| `.with_file(path, content_type)` | a file as the body, sent as it is on disk — an image, a font — and read as it is sent, never held whole |
| `.set_cookie(name, value, max_age)` | a cookie the browser keeps for `max_age` seconds and sends back on each request: `HttpOnly`, so a page's scripts cannot read it, `SameSite=Lax`, and for every path |
| `.clear_cookie(name)` | tells the browser to forget a cookie: a sign-out |
| `.secure_cookies` | each cookie this reply sets is sent back by the browser only over HTTPS (`Secure`): for a service reached through TLS, behind a proxy that has it |

**A session in a cookie**: signing in answers with
`.set_cookie("session", token, 8 * 60 * 60)`, and each request after it
finds the token with `req.cookie("session")`. The token is the browser's
proof of who it is, so keep only a hash of it (`crypto.sha256`) where it
is looked up; `verity-lume` does so.

`requests` handles one request at a time: the next waits until this one is
answered. A `for` over it ends when the server is closed, or at a `break`,
or after `.take(n)`. To answer many at once, walk `incoming` in async code and give
each request to a task, as `spawn: answer(req)`.

### Stopping when told to

**`.close_on_signal` closes the server when the program is told to
stop** — SIGTERM, which Docker, Fly and systemd send before they end a
service, or Ctrl-C — as `close` closes it: `requests` and `incoming` end.
A program that goes on to finish what it is answering, then returns,
stops cleanly, with nothing cut off; a second signal ends it at once.

```lume-skip
async def main -> () or Error:
  server = http.listen("0.0.0.0:8080")?.close_on_signal
  var answering: [Task[() or Error]] = []
  for req in server.incoming:
    answering.push(spawn: answer(req))
  log.info("stopping", [("still answering", answering.len)])
  for t in answering:
    await t?
  ()
```

Without it, a signal ends the program at once, mid-answer — and a program
that is the first process of its container is not ended by SIGTERM at all,
so it is killed when the container's time to stop runs out. Work beside the
server — a loop that waits for something to send, a task that cleans up —
looks at **`server.open?`** and stops when it is false. `verity-lume`
serves this way in its Docker image, keeping at most 64 requests in hand
with `next_done`.

`examples/http_server/` is a server and its own client in one program: it
listens on a port the system picks, and a task makes the requests it
answers. `examples/notes/` is a whole service: notes kept in a JSON file,
a task per request on one `shared var` store, and every method a REST
service needs.

### Uploads and long bodies

**`http.listen` gives a server that reads every body whole. One that takes
uploads says how much it reads whole, `server.whole_bodies(up_to)`: a longer
body, and any upload, is then left for the handler to write to disk as it
arrives**, never held whole, as Rails and Django spool an upload to a file:

```lume-skip
server = http.listen("0.0.0.0:8080")?.whole_bodies(8 * 1024 * 1024)
```

On such a server:

| on an `Incoming` | gives | |
|---|---|---|
| `req.save_parts(dir, most)` | `[Part] or Error` | a form with files (`multipart/form-data`): each file written to the folder `dir`, made if missing, as `1-people.csv`, `2-logo.png` — its number, then its name with any folder and odd character taken out; each value kept as text, up to a megabyte |
| `req.save_body(path, most)` | `Int or Error` | the body written to `path` byte for byte, its length in bytes; a body read whole already is written as its text |

Either is an `Error` once the body passes `most` bytes — ``the upload is more
than 1048576 bytes`` — and then no file of it is left: answer it with a
`413`. A body can be read once. Each `Part` has:

| | |
|---|---|
| `name` | the form's name for it |
| `file_name` | `Str?`: the file's name as the client gave it, `None` for a value |
| `content_type` | what it is, as the client said; `text/plain` when it did not |
| `file` | `Str?`: where it was written, `None` for a value |
| `value` | a value's text; `""` for a file |
| `size` | its length in bytes |

```lume-skip
("POST", "/batches") ->
  match req.save_parts("uploads/#{id}", 100 * 1024 * 1024):
    Error(e) -> http.reply(413, e.message)
    Ok(parts) -> load(parts)
```

A file is kept byte for byte, an image as much as text. On a server that
reads every body whole, as `listen` gives, an upload has been read already
— as text, which an image is not — and `save_parts` says to listen with
`whole_bodies`.

### An answer sent as it is made

**`req.respond_parts(reply, parts)` sends `reply`'s status and headers, then
a body of `parts`, each sent as the sequence makes it**, in chunks, as
HTTP/1.1 sends a body whose length is not known (`Transfer-Encoding:
chunked`): an export of a million rows, never held whole. Each part goes to
the client as soon as it is made, however short. `parts` is an
`Iterator[Str]`, as a generator gives; the reply's own body is set aside. A
client that goes away ends it: the sequence is asked for nothing more, and
the answer is not an `Error`.

```lume-skip
def rows(db: Db) -> Iterator[Str]:
  yield "id,name\n"
  for m in masters(db):
    yield "#{m.id},#{m.name}\n"

req.respond_parts(http.reply(200, "").with_body("", "text/csv"), rows(db))?
```

It is a call on the request, not a `Reply`, because the sequence is walked
while the request is answered: a generator may read what its caller lent it.

### Events as they happen

**`req.respond_events(events)` sends server-sent events** — what a
browser's `EventSource` reads, `text/event-stream` — each as the sequence
makes it, for as long as it goes on: changes as they happen, to a page or
another service. An event is made with **`http.event(data)`**, named with
`.named(name)` for the client to listen for it by name, and numbered with
`.with_id(id)`; a browser that reconnects sends the last id it had as
`Last-Event-ID`, so the stream can carry on from there. **`http.ping()`**
is a comment the client passes over: send one when there has been nothing
for a while, so a proxy keeps the connection open, and a client that went
away is found out when it cannot be sent.

```lume-skip
def changes(db: Db, server: http.Server, after: Int) -> Iterator[http.Event]:
  var last = after
  while server.open?:
    for c in since(db, last):
      yield http.event(json.show(c.to_json)).named(c.kind).with_id(c.id.to_s)
      last = c.id
    Time.sleep(250)

req.respond_events(changes(db, server, after))?
```

| on an `Event` | |
|---|---|
| `name` | what the client listens for: `"message"`, what `onmessage` hears, unless it is named |
| `data` | the event: text of any number of lines |
| `id` | `Str?`: where the client is |
| `comment` | `Str?`: a line the client passes over — `http.ping()`'s |
| `text` | as it goes on the wire: `event: merged\nid: 7\ndata: ...\n\n` |

A stream ends when the sequence does, when the client goes away, or — with
`server.open?` in its loop, as above — when the server closes, so a
program told to stop does not wait for it. `Opened.events` reads a stream
at the other end. *A preview*, new in 1.8 ([what is
settled](../stability.md#previews)).

### Another origin

A page served from one origin that calls a service on another is let read
the answer only when the answer says so. `.allow_origin(origin)` on a
`Reply` says it (`"*"` for any), and **`http.preflight(req, origins)`**
answers the question a browser asks first — an `OPTIONS` with
`Access-Control-Request-Method` — with a `204` allowing the usual methods
and the headers asked for, when the page's origin is one of `origins`, or a
`403` when it is not; any other request gives `None`, for the program's
routes. *A preview*, new in 1.6, as the rest of serving is not: nothing
but an example has used them yet ([what is settled](../stability.md#previews)).

```lume-skip
def answer(req: http.Incoming) -> http.Reply:
  match http.preflight(req, ["https://app.example"]):
    Some(r) -> return r
    None -> ()
  routes(req).allow_origin("https://app.example")
```

`examples/uploads/` is a service and its own client: a form with a value, a
text file and an image; a file over the limit; a body longer than
the server reads whole; an export of 100,000 rows; and a browser's question from two
origins.

### Behind a proxy

**`peer` is the address the connection came from**: a client's own when it
connects to the server, but a proxy's when one stands in front — Fly.io's,
a load balancer, nginx. The client's address is then in a header the proxy
sets: `Fly-Client-IP` on Fly.io, the last address of `X-Forwarded-For`
behind one proxy that adds to it. Any client can send such a header, so a
server believes it only when no one reaches the server but through that
proxy, and reads `peer` otherwise:

```lume-skip
# CLIENT_HEADER is set where the server runs behind a proxy, and only there
def client(req: http.Incoming) -> Str:
  match Env.get("CLIENT_HEADER").and_then { |h| req.header(h) }:
    Some(v) -> v.split(",").to_list.last.or(v).trim
    None -> req.peer
```

### Serving files

**`http.serve_file(root, req)` answers a `GET` or `HEAD` with a file of the
folder `root`**, the one the request's path names, or gives `None` for the
program's own routes, or a `404`, to answer. So a service answers its API
first, then its files:

```lume-skip
def answer(req: http.Incoming) -> http.Reply:
  if req.path.starts_with?("/api/"):
    return api(req)
  http.serve_app("dist", req).or(http.reply(404, "not found"))
```

| | gives | |
|---|---|---|
| `http.serve_file(root, req)` | `Reply?` | the file the path names; a folder's `index.html` for a folder |
| `http.serve_app(root, req)` | `Reply?` | the same, and for a page's path that names no file — `/masters/42` — the folder's `index.html`, as an app built with React or Vue wants: its own routes show the page. A path with an extension, `/missing.js`, is still `None` |
| `http.content_type(path)` | `Str` | what a file is by its extension, as `Content-Type` says it: `text/css; charset=utf-8`, `image/png`, `font/woff2`, … and `application/octet-stream` for one it does not know |

What it will not serve is `None`, as a file that is not there is: a path
outside `root` — `..`, written plainly or as `%2e%2e` — a hidden file such as
`.env`, a path that does not decode, and any method but `GET` and `HEAD`.

Each file goes with an `ETag`. A client that has it already, and says so with
`If-None-Match`, gets a `304` with no body. A name a build tool has put a
hash in, `app-4f2a9c1b.js`, may be kept by a cache for a year; any other is
asked about again each time (`Cache-Control: no-cache`).

`examples/static_files/` serves a folder to its own client, a file of each
kind.

## Not in it yet

Each of these could come later without changing what is here:

- **Cookies, for a client:** there is no cookie jar. Send and read the
  `Cookie` and `Set-Cookie` headers yourself; a server has `req.cookie`
  and `.set_cookie`. A cookie with a `Domain` is a `Set-Cookie` header
  written as `.header` writes any.
- **For serving**: TLS (`https://`): serve behind a proxy that has it, as
  most services do. A body read a line at a time as it arrives, rather
  than saved: save it, then read the file.
