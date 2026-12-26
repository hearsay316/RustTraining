## Capstone Project, Continued: Save to a File, Delete Short Links and More Tests

> **What you'll learn:** how to make the URL shortener of Chapter 17 remember its links after the program
> has stopped: `Serialize` and `Deserialize` from serde, so that a `Link` can be saved and read back; a
> `Store` that holds all the links and the path of the file, with `load` to read the file (starting from an
> empty store when the file does not exist) and `save` to write it; a delete endpoint, `DELETE /links/{id}`;
> and a few more tests with `tower::ServiceExt::oneshot`.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Saving to a file**: writing data from memory (where a program keeps its data while it runs; Chapter 7) into a file on disk, and reading it back the next time the program starts. The links of Chapter 17 all live in memory, and they are gone as soon as the program stops; once they are saved in a file, they are no longer lost.
> - **Serialize / deserialize**: packing data into text (JSON here) and unpacking that text back into data. serde is the crate in charge of both (Chapter 17): `Serialize` does the first, `Deserialize` the second.
> - **File path**: where a file is on the computer, together with its name, for example `C:\Users\YourName\AppData\Local\Temp\links.json`.
> - **Temporary folder**: the folder in which the operating system keeps temporary files. The Rust examples of this chapter all write their file there, so that your project folder stays tidy. The Express version is different: it puts its file in the project folder.
> - **`Store`**: the new struct of this chapter. In Chapter 17 the map that held the links was called the store; now the store holds all the links, the place of the ledger file (the file the links are saved in) and a counter. The counter remembers which number the next short code gets.
> - **`DELETE`**: a request method that means "delete this thing". Chapter 17 used `GET` and `POST`.
> - **204**: a status code that means "done, but there is nothing to send back".
> - **`500`**: a status code that means "the server itself went wrong"; it is not the fault of the client.
> - **`oneshot`**: the way a test hands one request straight to the router without opening a port (Chapter 17).

The service of Chapter 17 has one big weakness: all its links live in memory, and they are all gone as
soon as the program stops. This chapter gives it a ledger file: every change to the links is saved to the
file at once, and the file is read back when the service starts. Along the way, it adds the delete
endpoint and a few more tests. There is no new dependency to add; simply carry on with the project of
Chapter 17.

An analogy first.

> **💡 Analogy**
> The store of Chapter 17 is really a whiteboard in a shop: when the shop closes, the whiteboard is wiped,
> and the records are gone. So now the shop keeps a ledger as well. Every time the whiteboard has been
> changed, all of it is copied into the ledger; and before the shop opens each day, someone opens the
> ledger and copies the records back onto the whiteboard. The first page of the ledger also says which
> number to hand out next; without it, the next day would start handing out numbers from the beginning
> again and give out a number that somebody was given yesterday.
>
> In program terms: the whiteboard is the link table in memory; the ledger is the file `links.json`;
> copying into the ledger is `save()`; copying back onto the whiteboard before the shop opens is `load()`;
> and the number on the first page is the counter.

### The Express Version: Saving the Links as a JSON File

Look at the Express version first. The block below lists only what is different from Chapter 17: the new
parts, each marked "new" on its first line; the `links` and `counter` lines carry no mark, because they
come unchanged from Chapter 17 and are only here so that the context makes sense. `encode`, `isHttpUrl`
and the handler that returns the statistics are unchanged. The other two handlers (create a link,
redirect) each got one more line, a call to `save()`, right after they change the links.

```js
// JavaScript — the Express version, continued: only what differs from Chapter 17, the new parts marked "new"
import fs from "node:fs";               // new: the module Node comes with for files

const FILE = "links.json";              // new: the ledger file, in the folder of the project
const links = new Map();                // short code → { id, target, visits }
let counter = 0;

function save() {                       // new: write the counter and all the links as JSON
  fs.writeFileSync(FILE, JSON.stringify({ counter, links: [...links.values()] }, null, 2));
}

if (fs.existsSync(FILE)) {              // new: when the ledger file is already there at start-up, read it back
  const saved = JSON.parse(fs.readFileSync(FILE, "utf8"));
  counter = saved.counter;
  for (const link of saved.links) links.set(link.id, link);
}

app.delete("/links/:id", (req, res) => {   // new: the delete endpoint
  if (!links.delete(req.params.id)) return res.status(404).json({ error: "no such link" });
  save();                               // new: save after every change to the links
  res.status(204).end();                // 204: done, but there is nothing to send back
});
```

The last addition is the delete endpoint: `app.delete("/links/:id", …)` registers `DELETE`, and it
answers `404` when the short code is unknown and `204` — done, with no body — when the link is gone. One
rule to remember, here as in the Rust version below: call `save()` after every change to the links. Miss
one place, and the change made there never reaches the file.

***

## Building It in Rust

> **📖 Glossary**
> - **`std::fs`**: the module of the Rust standard library for files (`fs` is file system). `std::fs::write` writes a file, and `std::fs::read_to_string` reads a whole file into one `String`.
> - **`PathBuf`**: the type that holds a file path. `std::env::temp_dir()` returns the path of the temporary folder, and `.join("file-name")` adds a file name to it; to print it, use `path.display()`, which turns the path into text that people can read.
> - **`std::io::Error`, `ErrorKind` and `std::io::Result<T>`**: the error that a failed read or write returns, its "kind", and the `Result` that holds this error. `std::io::Result<T>` is a Result alias the standard library has already made for you (Chapter 9.1); it means `Result<T, std::io::Error>`. When the file does not exist, the kind of the error is `ErrorKind::NotFound`.
> - **`let _ = …`**: deliberately not looking at a `Result`. For example, deleting a file that may not be there in the first place: whether it works does not matter.

### Step 1: A `Link` That Can Be Saved and Read Back

The `Link` of Chapter 17 derives only `Serialize`: it can become JSON and be sent out, but it cannot come
back from JSON. Add `Deserialize`, and both directions work. `Serialize` packs a `Link` into text like the
text below (`serde_json::to_string_pretty`, Chapter 15.1), and `Deserialize` unpacks such text back into a
`Link` (`serde_json::from_str`). Each link in the ledger file is stored as exactly this text:

```json
{
  "id": "3d7",
  "target": "https://www.rust-lang.org",
  "visits": 4
}
```

### Step 2: The Complete Service, with Saving and Deleting

Here is the new `src/main.rs`. It replaces the version of Chapter 17 completely (copy the three old tests
somewhere else first; Step 3 brings them back). Where it differs from Chapter 17, a comment says "new" or
"changed"; the `mod tests` at the end of the file is the subject of Step 3.

```rust
// Rust — src/main.rs: the URL shortener that saves its links; the tests are at the end of the file
use axum::{extract::{Path, State}, http::StatusCode, response::{IntoResponse, Redirect}, routing::{delete, get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone, Serialize, Deserialize)]      // changed: Deserialize added, so a Link can be read back from the file
struct Link {
    id: String,
    target: String,
    visits: u64,
}

#[derive(Deserialize)]
struct CreateLink {
    target: String,
}

#[derive(Serialize, Deserialize)]            // new: this is what is written into the file and read back from it
struct Data {
    counter: usize,                          // the number of the next link
    links: HashMap<String, Link>,            // short code → link
}

struct Store {                               // new: it replaces the `type Store = Arc<Mutex<HashMap<…>>>` of Chapter 17
    path: PathBuf,                           // where the ledger file is; this field is not written into the file
    data: Data,                              // the ledger as it is right now
}

impl Store {
    fn load(path: PathBuf) -> std::io::Result<Store> {
        let data = match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text)?,                        // the file is there: read its contents back
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Data { counter: 0, links: HashMap::new() },   // no file: start with an empty ledger
            Err(e) => return Err(e),                                         // any other problem (no permission, say): pass it on to the caller
        };
        Ok(Store { path, data })
    }

    fn save(&self) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(&self.data).unwrap();        // pack its own data; this cannot fail
        std::fs::write(&self.path, text)                                     // a missing file is created, an existing one is overwritten whole
    }
}

#[derive(Debug, thiserror::Error)]
enum ApiError {
    #[error("target must be an http or https URL")]
    InvalidUrl,
    #[error("no such link")]
    NotFound,
    #[error("could not save the links file")]                                // new: writing the file failed
    Save(#[from] std::io::Error),                                            // the io::Error that save() returns; ? wraps it in here on its own
}

impl IntoResponse for ApiError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            ApiError::InvalidUrl => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Save(_) => StatusCode::INTERNAL_SERVER_ERROR,          // 500: the server itself went wrong
        };
        let body = Json(serde_json::json!({ "error": self.to_string() }));
        (status, body).into_response()
    }
}

const ALPHABET: &str = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn encode(mut number: usize) -> String {
    let mut digits = Vec::new();
    loop {
        digits.push(ALPHABET.as_bytes()[number % 62] as char);   // the last digit, as a character
        number /= 62;                                            // drop it
        if number == 0 { break; }
    }
    digits.reverse();                      // the digits came out last one first
    digits.into_iter().collect()           // a Vec<char> collected into a String (Chapter 12)
}

fn validate(target: &str) -> Result<(), ApiError> {
    let after_scheme = target.strip_prefix("https://").or_else(|| target.strip_prefix("http://"));
    match after_scheme {
        Some(rest) if !rest.is_empty() && !rest.starts_with('/') => Ok(()),
        _ => Err(ApiError::InvalidUrl),
    }
}

type Shared = Arc<Mutex<Store>>;           // changed: the Mutex no longer locks a map but the whole store

async fn create_link(State(store): State<Shared>, Json(body): Json<CreateLink>) -> Result<(StatusCode, Json<Link>), ApiError> {
    validate(&body.target)?;
    let mut store = store.lock().unwrap();
    let id = encode(store.data.counter);          // changed: the short code comes from the counter, no longer from len()
    store.data.counter += 1;                      // that number has been used
    let link = Link { id: id.clone(), target: body.target, visits: 0 };
    store.data.links.insert(id, link.clone());    // one copy for the map, and the answer needs another
    store.save()?;                               // new: save after recording the change
    Ok((StatusCode::CREATED, Json(link)))
}

async fn redirect(State(store): State<Shared>, Path(id): Path<String>) -> Result<Redirect, ApiError> {
    let mut store = store.lock().unwrap();
    let link = store.data.links.get_mut(&id).ok_or(ApiError::NotFound)?;
    link.visits += 1;
    let target = link.target.clone();            // last use of link: its borrow of the map ends here
    store.save()?;                               // new: the visit count changed, so save again
    Ok(Redirect::temporary(&target))
}

async fn stats(State(store): State<Shared>, Path(id): Path<String>) -> Result<Json<Link>, ApiError> {
    let store = store.lock().unwrap();
    let link = store.data.links.get(&id).ok_or(ApiError::NotFound)?;
    Ok(Json(link.clone()))
}

async fn remove_link(State(store): State<Shared>, Path(id): Path<String>) -> Result<StatusCode, ApiError> {
    let mut store = store.lock().unwrap();
    store.data.links.remove(&id).ok_or(ApiError::NotFound)?;   // removed is Some; no such link is None, which answers 404
    store.save()?;                                            // new: save after deleting too
    Ok(StatusCode::NO_CONTENT)                                // 204: done, but there is nothing to send back
}

fn app(store: Shared) -> Router {                   // changed: the store is passed in by the caller
    Router::new()
        .route("/links", post(create_link))
        .route("/links/{id}", delete(remove_link))  // new: in axum 0.8 a path parameter is written in braces
        .route("/{id}", get(redirect))
        .route("/stats/{id}", get(stats))
        .with_state(store)
}

#[tokio::main]
async fn main() {
    let store = Store::load(std::env::temp_dir().join("links.json")).expect("could not read the links file");
    println!("saving links to {}", store.path.display());               // print where the ledger file is
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app(Arc::new(Mutex::new(store)))).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;                 // brings `oneshot` into scope

    fn fresh_app(name: &str) -> Router {   // changed: a new ledger gets a router of its own (this used to be app() without a parameter)
        let path = std::env::temp_dir().join(name);   // every test uses its own file, so the tests do not disturb each other
        let _ = std::fs::remove_file(&path);          // delete what an earlier run left behind; if there is none, that is fine too
        app(Arc::new(Mutex::new(Store::load(path).unwrap())))
    }

    async fn body_of(response: axum::response::Response) -> String {
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX).await.unwrap();
        String::from_utf8(bytes.to_vec()).unwrap()
    }

    fn post_link(target: &str) -> Request<Body> {
        Request::builder().method("POST").uri("/links").header("content-type", "application/json")
            .body(Body::from(format!(r#"{{"target":"{target}"}}"#))).unwrap()
    }

    fn delete_link(id: &str) -> Request<Body> {
        Request::builder().method("DELETE").uri(format!("/links/{id}")).body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn create_then_delete() {
        let app = fresh_app("links-test-delete.json");
        let response = app.clone().oneshot(post_link("https://www.rust-lang.org")).await.unwrap();
        assert_eq!(response.status(), StatusCode::CREATED);

        let response = app.clone().oneshot(delete_link("0")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);            // deleted: 204

        let request = Request::builder().uri("/stats/0").body(Body::empty()).unwrap();
        let response = app.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);             // asking for it again: 404
    }

    #[tokio::test]
    async fn deleting_a_missing_link_is_404() {
        let response = fresh_app("links-test-missing.json").oneshot(delete_link("nope")).await.unwrap();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(body_of(response).await, r#"{"error":"no such link"}"#);
    }

    #[tokio::test]
    async fn saved_links_load_again() {
        let app = fresh_app("links-test-save.json");
        app.clone().oneshot(post_link("https://www.rust-lang.org")).await.unwrap();
        app.oneshot(post_link("https://doc.rust-lang.org")).await.unwrap();

        let path = std::env::temp_dir().join("links-test-save.json");     // the same file that fresh_app used
        let reopened = Store::load(path).unwrap();                        // stand in for a restart: read it back from the file
        assert_eq!(reopened.data.counter, 2);
        assert_eq!(reopened.data.links["0"].target, "https://www.rust-lang.org");
        assert_eq!(reopened.data.links["1"].target, "https://doc.rust-lang.org");
    }
}
```

**The `Store` struct.** What Chapter 17 locked in a `Mutex` was a map, `HashMap<String, Link>`. Now
there is one more thing to keep track of: the number of the next short code. So a new struct `Data`
holds the counter and the map together, and `Store` holds the `Data` and the file path. Only `Data`
derives `Serialize` and `Deserialize`: the file records the ledger, and where that file lives is the
business of the program itself, so that is not written into it. The type alias that Chapter 17 called
`Store` (`Arc<Mutex<HashMap<…>>>`) is renamed `Shared`, because the name `Store` now goes to the new
struct.

`load` reads the file and tells three cases apart. When the file is there, its text is unpacked into a
`Data`; when the unpacking fails, the `?` at the end of that line turns the JSON error into an
`io::Error` as well and returns it. When the file is not there, the store starts with an empty ledger.
Any other problem, no permission for example, is passed on to the caller unchanged. `save` first packs
`self.data` into text and then writes all of it into the file.

**The handlers.** In `create_link` the short code now comes from the counter, and the counter goes up
by one for every number that is used. The three handlers that change the links (create, redirect,
delete) each call `store.save()?` once. Writing a file can fail, for example when the disk is full or
you have no permission to write. Such a failure has to go out as a `Result`, not through `unwrap()`
(Chapter 9). When `save()` fails, what it returns is an `io::Error`; as soon as `?` sees it, it wraps it
in `ApiError::Save` and returns that — `#[from]` writes this conversion for you (Chapter 9.1). The
status code that goes with `Save` is `500`: the server itself went wrong, which is not the fault of the
client. What the client receives is `500` and `{"error":"could not save the links file"}`.

`redirect` has one more line, `let target = link.target.clone();`, because `link` still borrows the map,
while `save()` needs to borrow the whole `store`. This line is the last use of `link`, so the borrow ends
here (Chapter 7), and the next line can call `save()`.

**The delete endpoint.** `remove_link` calls the `remove` method of the map (Chapter 5; it returns an
`Option`). If a link was removed, it is `Some(link)`, and `?` lets the handler go on; if there is no
such link, it is `None`, `ok_or` turns that into `ApiError::NotFound`, and the answer is `404` with
`{"error":"no such link"}`. On success the handler does not return the link, only the status code `204`.
The line that registers the route is `.route("/links/{id}", delete(remove_link))`: `delete` belongs to
the same family as `get` and `post`, and all of them come from `axum::routing`. The path parameter is
written in braces, which is the axum 0.8 syntax; `/links/{id}` matches `/links/0`.

**Putting it together.** `app` now receives the store, so it is called as `app(store)`. `main` first
builds the path of the ledger file with `std::env::temp_dir().join("links.json")`: a file called
`links.json` in the temporary folder. Then it reads it with `Store::load`, which starts from an empty
ledger when there is no file yet. Finally it wraps the store in `Arc::new(Mutex::new(…))` and hands it
to `app`. The `expect` carries a message: when the ledger cannot be read (because somebody broke the
file, say), the program stops, which is better than starting the service with half a ledger.

Start the service with `cargo run`. It first prints `saving links to …`, where the three dots stand for
the path of the ledger file — on Windows something like
`C:\Users\YourName\AppData\Local\Temp\links.json`; on other systems the folder is somewhere else. Then
it prints `listening on http://127.0.0.1:3000`. Leave it running, and try the service from a second
terminal. The results below assume that there is no `links.json` in the temporary folder yet. If this
program has saved links for you before (because you did this section a second time, for example), the
new short codes carry on from the number the last run reached, so they differ from the ones shown here;
to start from `0` again, stop the service, delete that file, and start the service once more. The three
calls made with `-i` show only their status line here; the response headers are left out:

```bash
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://www.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"0","target":"https://www.rust-lang.org","visits":0}
$ curl -i -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://doc.rust-lang.org"}'
HTTP/1.1 201 Created
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -i -X DELETE http://127.0.0.1:3000/links/0
HTTP/1.1 204 No Content
$ curl http://127.0.0.1:3000/stats/0
{"error":"no such link"}
```

Deleting `0` gives `204`, with no body; when you ask for its statistics, the answer is already `404`.
Now stop the service with Ctrl+C, wait a second or two, start it again with `cargo run`, and then:

```bash
$ curl http://127.0.0.1:3000/stats/1
{"id":"1","target":"https://doc.rust-lang.org","visits":0}
$ curl -X POST http://127.0.0.1:3000/links -H "content-type: application/json" -d '{"target":"https://blog.rust-lang.org"}'
{"id":"2","target":"https://blog.rust-lang.org","visits":0}
```

The service has been restarted and link `1` is still there; the new link got the short code `2` and did
not start over at `0`. That is what the ledger file is for. Open the file whose path was printed at
start-up: inside is a JSON object with two fields, `counter` and `links`.

### Step 3: More Tests

The tests of Chapter 17 each call `app()` and start with an empty map. Now that `app` receives the
store, a test has to make one first: `fresh_app` deletes the old file of the same name from the
temporary folder, reads in a new ledger with `Store::load`, and hands it to `app`. Every test uses its
own file name, so the tests can run at the same time without looking into the ledger of another.
`post_link` and `delete_link` are two small helpers, so that no test has to write out `Request::builder()`
again; `post_link` builds the body with `format!`, in which `{{` and `}}` become an ordinary pair of
braces.

Three tests were added to the list. `create_then_delete` creates a link, deletes it and asserts the
status code `204`; then it asks for the statistics of that link and asserts `404`.
`deleting_a_missing_link_is_404` deletes a short code that does not exist, `nope`, and asserts `404` with
the error message. `saved_links_load_again` creates two links and then sends no request at all: it reads
the same file again with `Store::load` and asserts that the counter and both links are the same as what
was saved a moment ago. That is what "restarting" looks like in a test.

The three old tests of Chapter 17 stay too; move them into `mod tests`: paste them before the last `}`,
that is, inside the braces of `mod tests { … }`. Two of them call `app()`: replace every `app()` with
`fresh_app("…")`, giving a file name that only this test uses, for example
`fresh_app("links-test-create.json")` — not one of the names the three tests above use; the rest stays
as it is. That makes 6 tests in total. Run `cargo test` (the order of the lines may differ from one run
to the next):

```text
running 6 tests
test tests::base62_counts_like_a_number_system ... ok
test tests::deleting_a_missing_link_is_404 ... ok
test tests::errors_carry_a_status_and_a_message ... ok
test tests::create_then_delete ... ok
test tests::create_redirect_and_stats ... ok
test tests::saved_links_load_again ... ok

test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

These tests leave a few ledger files in the temporary folder, all with names that start with
`links-test-` (`links-test-create.json`, `links-test-delete.json` and so on). They are only for the
tests, and you can delete them whenever you like; leaving them does not affect the program either,
because the next test replaces its own file as soon as it starts.

### Common Mistakes

**Mistake 1: reading the ledger file with `unwrap()`; the program panics on its first start.**

```rust,ignore
// Rust — ❌ as long as the ledger file has not been created yet, the program stops as soon as it starts
fn main() {
    let path = std::env::temp_dir().join("no-such-file.json");
    let text = std::fs::read_to_string(&path).unwrap();   // ❌ the file does not exist, so unwrap() panics
    println!("{text}");
}
```

```text
thread 'main' (41904) panicked at src\main.rs:4:47:
called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "The system cannot find the file specified." }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

Look at `kind: NotFound` only: the kind of the error is "not found". On a first start the ledger file
does not exist yet; that is the normal situation, not a mistake in the program, which is why `unwrap()`
must not be used here. The other details change from one machine, system and Rust version to the next,
and it does not matter if they do not match your screen. `src\main.rs:4:47` is the place where it
happened: line 4 of `main.rs` in the `src` folder, and 47 is the position in that line counted from the
left — the very beginning of `unwrap`; the backslash in between is the Windows way of writing it, on
other systems it is `src/main.rs`. The number in parentheses after `'main'` is the id of the thread,
different on every run; some Rust versions do not print it. The `message` part is what the operating
system says, so it depends on your system: the quote shows what a Windows set to English prints, a
Windows set to Chinese prints this sentence in Chinese, and macOS and Linux print `No such file or directory`.

```rust
// Rust — ✅ look at the kind of the error first: NotFound only means "there is no ledger yet"
fn main() {
    let path = std::env::temp_dir().join("no-such-file.json");
    match std::fs::read_to_string(&path) {
        Ok(text) => println!("{text}"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => println!("no ledger yet, starting from an empty one"),
        Err(e) => panic!("could not read the links file: {e}"),
    }
}
```

`Store::load` uses exactly this `match`, only with `Data` as the result of the three cases: when the
file is not there, it returns an empty ledger; only other errors go up.

**Mistake 2: copying an old tutorial and writing the path as `:id`.**

```rust,ignore
// Rust — ❌ this is how it was written up to axum 0.7; 0.8 no longer accepts it
use axum::{extract::Path, routing::delete, Router};

async fn remove_link(Path(id): Path<String>) -> String {
    format!("removed {id}")
}

fn main() {
    let _: Router = Router::new().route("/links/:id", delete(remove_link));   // ❌ a colon
    // the line above is right when it reads .route("/links/{id}", delete(remove_link))     // ✅ braces
    println!("routes registered");
}
```

```text
thread 'main' (38436) panicked at src\main.rs:9:35:
Path segments must not start with `:`. For capture groups, use `{capture}`. If you meant to literally match a segment starting with a colon, call `without_v07_checks` on the router.
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

This is not a compile error: the compiler knows nothing about the path syntax of axum, so the program
compiles all the same and panics only when it reaches the line that registers the route. `9:35` refers
to line 9 of this small block, the place where `.route(…)` is called; in your own project that line
number will be wherever you wrote that line, so do not mind it. The details that vary in the first line
are the same as in the previous error. The error on the second line is axum's own, and it is the same on
every system. The second line of the error is the answer: the part of a path that says "anything goes
here" is called a capture group, and it is written in braces, `{id}` for example. A tutorial on the web
that was written for axum 0.7 or an earlier version shows `:id`; copy it, and you get this panic. The
`:id` in the Express version above is the JavaScript way of writing it, and it has not changed.

### Going Deeper: Why the Counter Is Saved to the File Too

> **💡 Analogy**
> A bank has a machine that hands out numbers to the customers waiting in its hall. If its memory were
> bad, it could go wrong in two ways. In the first, it does not remember which number it has called and
> only counts how many people are still standing in the hall: when somebody has been helped and leaves,
> it goes back to a lower number and hands out again one that somebody still waiting already holds. In
> the second, it goes back to zero every morning: today's number 1 is the same as the number held by a
> customer who has been waiting since yesterday.
>
> In program terms: the number machine is the way the numbers are handed out; "how many people are still
> standing in the hall" is `links.len()`; the number machine that goes back to zero every day is a counter
> that was not saved into the file.

Chapter 17 used `links.len()` (how many links there are right now) as the number for the next short
code. There was no deleting then, and the number could only grow, so that was fine. This chapter adds
deleting, and the number can no longer be trusted. Here are the three ways side by side in one program
(the demo uses plain decimal numbers as short codes and leaves out `encode`):

```rust
// Rust — three ways to hand out numbers; only the third survives deleting and restarting
use std::collections::HashMap;

fn main() {
    let mut links = HashMap::new();                   // short code → long URL
    for number in 0..3 {
        links.insert(number.to_string(), format!("old link {number}"));   // three links to begin with: 0, 1, 2
    }
    links.remove("1");                                // then 1 is deleted

    let next = links.len();                           // ❌ way 1: "how many are there now" as the number
    links.insert(next.to_string(), String::from("new link"));
    println!("{:?}", links.get("2"));                 // Some("new link") — the old 2 was quietly overwritten

    let next = 0;                                     // ❌ way 2: the counter was not saved into the file, so after a restart it is 0 again
    links.insert(next.to_string(), String::from("newer link"));
    println!("{:?}", links.get("0"));                 // Some("newer link") — 0 was overwritten too

    let next = 3;                                     // ✅ way 3: the counter was saved into the file, and 3 was read back
    println!("{}", links.contains_key(&next.to_string()));   // false — nobody has used the number 3 yet
}
```

`len()` gets smaller as soon as a link is deleted, and the counter is zero again after a restart: the
first two ways both hand out a short code that belongs to somebody else. That is why this chapter keeps
`counter` in the same file as the links, and `load` reads back the counter together with the links. The
`save` of the Express version writes `counter` into the file for the same reason. The test
`saved_links_load_again` asserts that `counter` is 2, which checks exactly this.

To check your own program for these two faults, two experiments are enough: delete a link and create a
new one, and see whether the new short code is the same as that of a link that is still there; restart
the service and create a link, and see whether it overwrites an old one.

There is one more detail to know. When `save` fails (the disk is full, say, or another program is using
the file at that moment), the ledger in memory has already been changed, while the file still holds the
old one. So a link that was just created can be found until the service restarts, and is gone after
that. This chapter only reports the failure to the caller (with a `500`); it does not put the ledger in
memory back as it was. To do it more rigorously, you would change the ledger in memory only after the
file has been written.

This approach has its limits too. With hundreds of thousands of links, rewriting the whole ledger after
every change becomes slow; and when several processes use the same file at the same time, one `Mutex`
cannot keep them in order. That is the time to replace the ledger with a database.

> 📌 **See also**: [Ch. 17 — Capstone Project: Build a URL Shortener API](ch17-capstone-project.md) is where this service comes from: the data model, the extractors and the way the `oneshot` tests are written; [Ch. 14.1 — Testing](ch14-1-testing.md) explains where tests go and how to select and run them.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Save Your Own Data to a File</strong> (click to expand)</summary>

**Challenge**: Following the approach of this chapter, write something of your own choice into a file,
and read it back. The solution picks a song.

1. Define a struct with at least two fields, and derive `Serialize` and `Deserialize` for it.
2. Build a path with `std::env::temp_dir().join("…")`. Pack your data into JSON and write it into this
   file; then read the file into a `String` and unpack it back into the struct.
3. Print the unpacked data, and delete the file at the end.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — exercise solution: write the data of a song into a file, and read it back
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]       // both are derived: it can be saved, and it can be read
struct Song {
    title: String,
    seconds: u32,
}

fn main() {
    let song = Song { title: String::from("Rust Belt"), seconds: 181 };
    let path = std::env::temp_dir().join("song.json");
    let text = serde_json::to_string_pretty(&song).unwrap();     // ① pack it into JSON text
    std::fs::write(&path, &text).unwrap();                        // ② write it into the file
    let text = std::fs::read_to_string(&path).unwrap();           // ③ read it back
    let back: Song = serde_json::from_str(&text).unwrap();        // ④ unpack it into a Song
    println!("{} {}", back.title, back.seconds);                  // Rust Belt 181
    std::fs::remove_file(&path).unwrap();                         // clean up
}
```

**Key takeaway**: `Serialize` is what makes saving possible and `Deserialize` what makes reading
possible, so derive both; what the file holds is JSON text, so any struct that derives both can be saved
and read in the same way.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Saving and Loading a Scoreboard</strong> (click to expand)</summary>

**Challenge**: Following `load` and `save` of `Store`, write a "save" function and a "load" function for
a scoreboard. The struct `Score` is already defined in the solution: `name` is the name of the player,
and `points` the score. The `&Path` in the signatures is a borrowed file path: a `PathBuf` owns its
path, and a `Path` is the kind you only borrow to look at, just like a `String` and a `&str`.

1. `fn save_scores(path: &Path, scores: &[Score]) -> std::io::Result<()>`: pack the whole list into JSON
   text and write it into the file.
2. `fn load_scores(path: &Path) -> std::io::Result<Vec<Score>>`: read the file and unpack it; return an
   empty `Vec` when the file does not exist; return every other error to the caller as usual.
3. In `main`, first call `load_scores` with a path that does not exist yet (you should get 0 scores);
   then save two scores, read them back, and print the name and the score of the second one.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — exercise solution: write a scoreboard into a file, and read it back
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Serialize, Deserialize)]
struct Score {
    name: String,
    points: u32,
}

fn save_scores(path: &Path, scores: &[Score]) -> std::io::Result<()> {
    let text = serde_json::to_string_pretty(scores).unwrap();            // the whole list, packed into JSON
    std::fs::write(path, text)
}

fn load_scores(path: &Path) -> std::io::Result<Vec<Score>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(serde_json::from_str(&text)?),                             // the file is there: unpack it into a list
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),     // it is not: there are no scores yet
        Err(e) => Err(e),                                                         // another problem: pass it on to the caller
    }
}

fn main() {
    let path = std::env::temp_dir().join("scores.json");
    let _ = std::fs::remove_file(&path);                                  // delete the file an earlier run left behind
    println!("{}", load_scores(&path).unwrap().len());                     // 0 — the file does not exist yet: start from empty
    let scores = [
        Score { name: String::from("Ada"), points: 9 },
        Score { name: String::from("Grace"), points: 10 },
    ];
    save_scores(&path, &scores).unwrap();
    let back = load_scores(&path).unwrap();
    println!("{} {}", back[1].name, back[1].points);                       // Grace 10
    std::fs::remove_file(&path).unwrap();                                  // clean up
}
```

**Key takeaway**: in a program that saves data, "the file does not exist" is often not an error but
"there is no data yet". Tell it apart from the real errors with a `match` and
`e.kind() == std::io::ErrorKind::NotFound`.

</details>
</details>

***
