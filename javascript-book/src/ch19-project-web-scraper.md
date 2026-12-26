## Project: A Small Concurrent Web Crawler

> **What you'll learn:** how to fetch a web page with the `Client` of `reqwest`, check the status code
> and take out the body, how to fetch many pages at once with `join_all` (the counterpart of
> `Promise.all` in JavaScript), how to set a time limit with `tokio::time::timeout`, how to try again
> after a failure and wait a little longer each time, how to limit the number of requests that run at
> the same time with a semaphore (`Semaphore`), how to find the links of a page with plain string
> search and no regular expression, and how to put it all together into a `crawl` function that
> crawls politely.
>
> **Difficulty:** 🟡 Intermediate

> **📖 Glossary** (do not worry if you do not know these words yet; they come back later)
> - **Crawler**: a program that visits web pages by itself and writes down what it finds. To *crawl* is to visit a page and bring its content back.
> - **HTML and link**: a web page is a long piece of text with markers in it, called HTML. The things in it that you can click on to go to another URL are called links, and a link is written `<a href="URL">text</a>`.
> - **Request / response**: the message your program sends to the other server, and the message that server sends back. `reqwest` is the Rust crate made for sending requests (Chapter 15.1).
> - **Status code**: a three-digit number at the start of the response: `200` means success, `404` means there is no such page.
> - **Concurrency**: doing several things at the same time. In this chapter it means that several requests are sent together and waited for together, instead of waiting for one page to be fetched before asking for the next.
> - **`Promise.all` and `join_all`**: the way to let several things run at once and wait until they have all finished, in JavaScript and in Rust.
> - **Timeout**: a time limit fixed in advance; when the time is up and the work is not done, you stop waiting for it.
> - **Retry**: trying again a little while after a failure.
> - **Semaphore** (`Semaphore`): a counter in tokio. This chapter uses it as a stack of passes: only a request that holds a pass may go on.
> - **Regular expression**: a notation for describing "what the text looks like", often used to find things in a long piece of text. This chapter does not use one.

In this chapter you build a very small crawler. You give it one page to start from; it fetches that
page, finds the other pages of the same site in it, fetches those too, and at the end reports which
ones it got and which ones it did not. Pages have to be fetched from somebody else's server, and
waiting takes a long time, so a crawler has to be able to send several requests at once. Step by
step, you give it these abilities: fetching in parallel, timeouts, retries and a limit on the number
of requests, and at the end there are a few words on how to crawl politely. First, an analogy.

> **💡 Analogy**
> You go to the library for your teacher to look up 30 documents, and each one takes the librarian two minutes to find. Handing in one slip at a time and waiting for each one means waiting for an hour. But if you push all 30 slips through the slot at once, the librarian has to deal with you alone first, and every other reader behind you is stuck. The sensible way: hand in at most 3 slips at a time, and add one each time one is done; when a slip has been waiting for too long, take it back for now; when the librarian says "I cannot find this one right now", come back and ask again a little later, and wait a little longer each time.
>
> In program terms: the slips are the requests and the librarian is the other server; "at most 3 slips at a time" is the semaphore; "take it back when it waits too long" is the timeout; "ask again a little later" is the retry; handing several slips through the slot together is what `join_all` does.

***

## Step 1: Create the Project

> **📖 Glossary** (terms of this section)
> - **crate**: a Rust package, the same thing as an npm package. **Dependency**: a package of somebody else that your project needs.
> - **Feature**: a small piece of the functionality of a crate that can be switched on or off on its own. What you do not use stays off, and the crate compiles faster.
> - **`anyhow`**: the crate that takes care of errors. Its `Result` holds every kind of error, which makes it a good fit for programs (Chapter 9).
> - **`futures`**: a crate full of small tools for combining futures; the `join_all` this chapter uses is one of them.
> - **Runtime**: the service counter in the background that pushes asynchronous code along. This chapter uses `tokio` (Chapter 13.1).

Open a terminal, create a new project, and add the crates you need:

```bash
$ cargo new tiny-crawler
$ cd tiny-crawler
$ cargo add tokio --features full
$ cargo add reqwest@0.12 --no-default-features --features json,rustls-tls
$ cargo add futures
$ cargo add anyhow
```

`cargo add` writes each crate into the dependencies of `Cargo.toml` (Chapter 8.1). The `full` in the
tokio line is a feature; it means "switch on all of tokio's functionality", and it is what
`features = ["full"]` in Chapter 13.1 stands for. The reqwest line is longer: `reqwest@0.12` asks for
a version of the 0.12 series. Without it, cargo installs the newer 0.13, which renamed its features
(`rustls-tls` is called `rustls` there), and the code of this chapter has only been tried on 0.12.
`--no-default-features` switches off the features that are on by default, and
`--features json,rustls-tls` switches two back on: `rustls-tls` encrypts `https://`; once the default
features are off, you cannot open a URL that starts with `https://` without it. `json` is for reading
JSON (Chapter 15.1; this chapter does not need it, but it keeps the project the same as that
chapter's). When everything is added, open `Cargo.toml` and take a look: the `reqwest` line should
contain `default-features = false` and `features = ["json", "rustls-tls"]`.

***

## Step 2: Fetch One Web Page

First look at how JavaScript does it ([Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md)
compared `fetch` and `reqwest`; this is a recap, with things added on top):

```js
// JavaScript — fetch sends one request; you check the status code yourself
async function fetchPage(url) {
  const response = await fetch(url);                     // send the request and wait for the answer
  if (!response.ok) {                                    // response.ok is true only when the status code says success
    throw new Error(`${url} returned status ${response.status}`);
  }
  return await response.text();                          // the body: the HTML of the page, one long piece of text
}
```

`fetch` does not reject for a 404 or a 500: the promise resolves with a response, and `response.ok`
is how you find out that the status is not a success. `response.text()` waits for the whole body and
hands it over as one string.

In Rust:

```rust
// Rust — fetch one page. It uses the network, so only the function is here; the main that calls it is in the plain-text block below — copy both
use anyhow::{bail, Context, Result};
use reqwest::Client;

async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send().await                 // prepare the request, send it, wait for the answer
        .context(format!("could not connect to {url}"))?;        // no network, a misspelled domain: return Err, with this sentence attached
    let status = response.status();
    if !status.is_success() {                        // the status is not 2xx: the server answered, but sent no content
        bail!("{url} returned status {status}");     // make an error and return it at once
    }
    let html = response.text().await.context(format!("could not read the body of {url}"))?;
    Ok(html)                                         // the body: the HTML of the page, one long piece of text
}
```

What the Rust code above does: `Client` is the client that sends the requests; create one and use it again
and again. `client.get(url)` prepares a request, and `.send().await` sends it and waits for the
answer; `.context(…)` is anyhow's way of adding a sentence to an error (Chapter 9), and the `?`
behind it hands the error to the caller of this function. `status.is_success()` asks "does the status
code start with a 2?"; when it does not, `bail!` (the same as `return Err(…)`) returns an error at
once. `response.text().await` takes out the body.

The `main` that calls it is below. Because the example uses the network, the book does not put `main`
and the function into one code block; `main` stands in a plain-text block of its own: it looks like a
code block, only the text is all in one colour. Copy both blocks: put the `fetch_page` above and the
`main` below together into `src/main.rs`, replacing what is in it, and run `cargo run`. The `18595`
and the `<!doctype html>` in the comments at the ends of the lines are what it printed when I ran it
(an example: the number changes whenever the page is redesigned). A recent cargo warns at this point
about `unused dependency futures` and suggests removing it. Do not: `futures` is not needed before
Step 5, and the warning does not affect the run.

```text
#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::new();
    let html = fetch_page(&client, "https://rust-lang.org/").await?;
    println!("{}", html.len());                        // 18595
    println!("{}", html.lines().next().unwrap());      // <!doctype html>
    Ok(())
}
```

The return type of `main` is written `Result<()>`, so that `?` can be used inside (`()` means "no
value is returned"). `html.lines().next()` is the first line of the body. `html.len()` counts bytes,
not characters: an English letter is one byte, a Chinese character or an emoji is several; and
JavaScript's `.length` counts yet another unit, so as soon as the page contains Chinese characters or
emoji, the two numbers are not the same. To see what a failure looks like, change the URL to
`https://rust-lang.org/no-such-page` (there is no such page): the program prints
`Error: https://rust-lang.org/no-such-page returned status 404 Not Found` and ends with exit code 1.
Change it to `https://no-such-host.invalid/` (the domain is the part of a URL after the `//` and
before the first slash; no server has this name, and `.invalid` is reserved for making up names that
certainly do not exist, so it is never given to anyone), and the first line is
`Error: could not connect to https://no-such-host.invalid/`, followed by `Caused by:`, which lists
the deeper causes one line at a time; again the program ends with exit code 1.

***

## Step 3: Fetch Many Pages at Once

Fetching the pages one after the other is too slow: every page has to be waited for, and all the
waiting adds up. In JavaScript, the way to send several requests at once is `Promise.all`:

```js
// JavaScript — Promise.all: several requests go out at once; wait until all of them have a result
const urls = ["https://rust-lang.org/", "https://rust-lang.org/learn", "https://no-such-host.invalid/"];   // the last domain does not exist, so that request fails
const results = await Promise.all(
  urls.map(async (url) => {
    try {
      return { url, bytes: (await fetchPage(url)).length };      // success: note down the URL and the length of the body
    } catch (error) {
      return { url, bytes: null, problem: error.message };       // failure: noted down as a result too
    }
  }),
);

for (const r of results) {
  console.log(r.url, r.bytes ?? `failed: ${r.problem}`);
}
```

`Promise.all` rejects as a whole as soon as one request fails, so each request gets its own
`try … catch` here, and a failure becomes a result like any other. The results come back in the order
of the input.

The Rust counterpart is `join_all`, which the `futures` crate provides: give it a list of futures
and it polls all of them at once, waits until they have all finished, and returns the results in a
`Vec` in the order of the input — the same as `Promise.all` in that respect. There is a difference
too: `join_all` does not "fail as a whole"; every future returns its own result, so the `try … catch`
of the JavaScript version is not needed in Rust: a failure simply is one of the results (in the `Err`
of a `Result`). When you do want "one failure fails them all", use `try_join_all` from the same
crate. You see how `join_all` is written in the experiment of Step 5, and the `fetch_all` at the end
is written with it too.

***

## Step 4: Timeouts and Retries

> **💡 Analogy**
> You call a classmate and nobody picks up. You do not hold the phone until it gets dark: after twenty rings you hang up — that is the timeout. You do not dial again right away either; you wait a while first, and when nobody picks up again, you wait a little longer before the third call. That is a retry, with a longer wait each time.
>
> In program terms: dialling is sending the request; "hang up after twenty rings" is `timeout`; "wait a while before dialling again" is `sleep`; "longer each time" is multiplying the waiting time by 2 on every round.

The experiment below does not use the network; it practises on a rather unreliable "download": the
first time, it is so slow that you would wait 10 seconds; the second time, it fails quickly; only the
third time does it succeed. The three experiments of Steps 4, 5 and 6 are complete little programs:
first save a copy of your current `src/main.rs`, then copy the code of the experiment into it in
place of everything else, and run `cargo run`; Step 7 puts the complete crawler back. The
experiments use only some of the four crates, and Step 6 uses none of them, so a recent cargo warns
`unused dependency` (this dependency is not used), one line after the other. As in Step 2, these
warnings do not affect the run, and do not do what they say: the crawler of Step 7 needs all four.

```rust
// Rust — timeout and retry: the first attempt times out, the second fails, the third succeeds
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn flaky_download(attempt: u32) -> Result<String, String> {
    let millis = if attempt == 1 { 10_000 } else { 20 };     // the first one waits 10 seconds, so it certainly times out
    sleep(Duration::from_millis(millis)).await;
    if attempt == 2 {
        Err(String::from("the server is too busy"))           // the second: fails quickly
    } else {
        Ok(String::from("the content of the page"))           // the third: success
    }
}

#[tokio::main]
async fn main() {
    let mut delay_ms = 100;
    for attempt in 1..=4 {                            // at most 4 attempts
        let outcome = timeout(Duration::from_millis(200), flaky_download(attempt)).await;
        let problem = match outcome {
            Ok(Ok(text)) => {                         // no timeout, and the download succeeded too
                println!("attempt {attempt} succeeded: {text}");                    // attempt 3 succeeded: the content of the page
                return;
            }
            Ok(Err(problem)) => problem,              // no timeout, but the download itself failed
            Err(_) => String::from("timed out"),      // after 200 milliseconds it stops waiting
        };
        println!("attempt {attempt} did not succeed ({problem}); trying again in {delay_ms} ms");   // attempt 1 did not succeed (timed out); trying again in 100 ms
        sleep(Duration::from_millis(delay_ms)).await;
        delay_ms *= 2;                                // 100 → 200 → 400: each wait is longer than the last
    }
}
```

What the Rust code above does: the result of `timeout(duration, a future)` is two `Result`s nested one
inside the other: the outer one says whether it timed out, the inner one is the result of the
download itself, so there are three cases to write apart: `Ok(Ok(…))`, `Ok(Err(…))` and `Err(…)`.
The `for` loop tries at most 4 times: on success it returns; otherwise it prints a line, waits
`delay_ms` milliseconds, and doubles `delay_ms` before trying again. Waiting longer after each failure
is called *backoff*. The attempt that times out does not really wait 10 seconds: when the time is up,
`timeout` drops the future inside it, and dropping is cancelling (Chapter 13.1).

Not every failure deserves a retry. With a failure like a 404, "the same after a hundred more
tries", trying again only bothers the other server for nothing; the failures worth a retry are the
ones that may be over in a while: cannot connect, too slow, a status code that starts with 5. To
keep things simple, the program of this chapter retries every failure a few times.

***

## Step 5: Do Not Send Too Many Requests at Once

> **💡 Analogy**
> The roller coaster of an amusement park seats 3 people at a time. All 8 people who want a ride have arrived; the attendant at the entrance lets in 3, and the other 5 wait in line behind the barrier; only when somebody comes out after the ride does the first one in line take that place.
>
> In program terms: the visitors are 8 requests; the 3 seats are 3 passes; the attendant at the entrance who lets people in is `acquire().await`; "coming out after the ride" is the pass being dropped.

JavaScript has no semaphore of its own; on npm there are packages that do exactly this, such as
`p-limit`; tokio ships with one. The experiment below does not use the network; 8 calls to `sleep`
stand in for 8 requests:

```rust
// Rust — a semaphore: 8 requests, at most 3 of them running at the same time
use futures::future::join_all;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

async fn fake_download(id: usize, semaphore: &Semaphore) -> String {
    let _permit = semaphore.acquire().await.unwrap();   // take a pass; when none is free, wait on this line
    println!("start {id}");                              // when it runs: the first three lines appear together, three more after 100 milliseconds
    sleep(Duration::from_millis(100)).await;            // stands in for a request that takes 100 milliseconds
    format!("done {id}")
}   // _permit leaves its scope here: the pass goes back, and the first one waiting may start

#[tokio::main]
async fn main() {
    let semaphore = Semaphore::new(3);                  // only 3 passes in all
    let downloads = (0..8).map(|id| fake_download(id, &semaphore));
    let results = join_all(downloads).await;            // all 8 are handed to join_all
    println!("all {} finished", results.len());         // all 8 finished
}
```

What the Rust code above does: `.map(…)` turns each number from 0 to 7 into a future, and `join_all`
polls all 8 of them once at the start. All 8 requests want to begin, but each one stops at
`acquire().await`: this line means "take a pass", and when none is free it waits right there. Only
the 3 that got a pass go on and print `start`. After 100 milliseconds they wake up, the function
ends, `_permit` leaves its scope and is dropped, and the pass goes back by itself; now the first ones
in line get a pass and print `start`. So when you run it, the `start` lines come out three at a time,
three rounds in all. The semaphore is fair: whoever joins the line first gets a pass first. `acquire`
returns a `Result` too; it is an `Err` only when the semaphore has been closed, so `unwrap()` is fine
here.

The easiest trap to fall into is the `let _permit =` at the start of the line. Written as
`semaphore.acquire().await.unwrap();` the code compiles too; the compiler only warns
``unused `SemaphorePermit` that must be used`` (what you got has to be used). But that pass is dropped
at the end of the line, which comes down to handing it back the moment you get it, and the limit has
no effect at all: the 8 `start` lines are printed in one go. The underscore at the start of the
variable name tells the compiler "I do not use this variable on purpose; do not warn me".

***

## Step 6: Find the Links in a Page

A link in a page is written `<a href="https://…">text</a>`, and what you are looking for is the
stretch between `href="` and the next `"`. In JavaScript this is usually done with a regular
expression, for example `/href="([^"]+)"/g`: between the two slashes it describes what the text you
are looking for looks like, and the parentheses remember the characters in the middle on their own.
The standard library of Rust has no regular expressions; to use one you would have to add another
crate. This chapter does not, and uses plain string search instead: the whole text is cut into pieces
at every `href="`, and every piece starts at the beginning of a link.

```rust
// Rust — no regular expression, only string search: find the links in a page
fn find_hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")                                          // cut into pieces at every href="
        .skip(1)                                                   // the first piece comes before the first link: not a link, throw it away
        .map(|piece| piece.split('"').next().unwrap())             // up to the next quote mark: that is the link
        .collect()
}

// keep only the links to this site, and complete them into full URLs. site must end with /, for example "https://rust-lang.org/"
fn same_site_links(html: &str, site: &str) -> Vec<String> {
    let mut links = Vec::new();
    for href in find_hrefs(html) {
        let full = if href.starts_with('/') && !href.starts_with("//") {
            format!("{site}{}", &href[1..])                        // the on-site form /learn → https://rust-lang.org/learn
        } else {
            href.to_string()                                       // already a full URL: keep it as it is
        };
        if full.starts_with(site) {
            links.push(full);                                      // other sites, mailto: and the like: not wanted
        }
    }
    links
}

fn main() {
    let html = r#"<a href="/learn">Learn</a> <a href="https://blog.rust-lang.org/">Blog</a> <a href="mailto:hi@rust-lang.org">Email</a>"#;
    println!("{:?}", same_site_links(html, "https://rust-lang.org/"));   // ["https://rust-lang.org/learn"]
    println!("{:?}", find_hrefs("<p>not a single link here</p>"));        // []
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links_in_order() {
        let html = r#"<a href="/a">a</a><a href="/b">b</a>"#;
        assert_eq!(find_hrefs(html), ["/a", "/b"]);
    }

    #[test]
    fn keeps_only_same_site_links() {
        let html = r#"<a href="/learn">Learn</a><a href="https://example.org/">another site</a>"#;
        assert_eq!(same_site_links(html, "https://rust-lang.org/"), ["https://rust-lang.org/learn"]);
    }
}
```

What the Rust code above does: `split` works like a pair of scissors: every time it sees an `href="` it
makes a cut, and every piece it cuts off starts exactly at the beginning of a link; `skip(1)` throws
the first piece away, because it comes before the first link. `piece.split('"').next()` looks for
the first quote mark in each piece; what comes before the quote mark is the link you wanted.
`same_site_links` turns every link into a full URL: a form that starts with a slash, like `/learn`,
means a page of this site, so the site address is put in front; one that starts with `//…`, or one
that is already a full URL, is left alone. Then only the ones that start with the site address are
kept. `r#"…"#` is a way of writing a string in which double quotes need no backslash (Chapter 15.1
used it). `main` shows it once; `cargo run` prints the two lines in the comments. Below it are two
tests, one that checks "all found, in order" and one that checks "only this site's links are kept";
`cargo test` shows them passing.

This approach is simple, and so it has blind spots: it only recognizes `href="…"` with double
quotes; `href='…'` with single quotes is not found. A form without a slash, like `learn` (which
means: look in the folder of the current page), is not completed, and so it is thrown away as a link
to another site. The URLs of style sheets and icons use `href` too, and are counted as links along
with the rest. A real crawler uses a crate made for parsing HTML (such as `scraper`).

***

## Step 7: Put It All Together

Below is the complete crawler, except for `main`. You have seen every idea in it before:
`fetch_once` is the way of fetching from Step 2 plus the timeout of Step 4, tried once; `fetch_page`
wraps the retry of Step 4 around it. Note that it has the same name as the `fetch_page` of Step 2 but
different contents, so replace the old one entirely: with both kept, the compiler reports that the
same name is defined twice. `fetch_one` takes the pass of Step 5 and calls `fetch_page`; the two
functions that find the links come from Step 6 unchanged. Only `Fetched`, `fetch_all` and `crawl` are
worth a close look; they are explained after the code block. This one uses the network too, so again
only the functions are here, and `main` is in the plain-text block below.

```rust
// Rust — the complete crawler (except main). It uses the network, so only the functions are here
use anyhow::{bail, Result};
use futures::future::join_all;
use reqwest::Client;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

const SITE: &str = "https://rust-lang.org/";     // only this site is crawled (it must end with /)
const MAX_LINKS: usize = 5;                      // how many pages the second batch fetches at most: keep it small, do not trouble the other server

// one attempt: give up when there is no answer within 5 seconds
async fn fetch_once(client: &Client, url: &str) -> Result<String> {
    let response = match timeout(Duration::from_secs(5), client.get(url).send()).await {
        Ok(Ok(response)) => response,                 // within the time limit, the server answered
        Ok(Err(_)) => bail!("could not connect to the server"),
        Err(_) => bail!("too slow: no answer within 5 seconds"),
    };
    let status = response.status();
    if !status.is_success() {
        bail!("returned status {status}");
    }
    Ok(response.text().await?)
}

// fetch one page: on failure, try again, each time waiting longer than the last time
async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let mut delay_ms = 500;                           // after the first failure, wait 500 milliseconds
    let mut last_problem = String::from("not tried yet");
    for attempt in 1..=4 {                            // at most 4 attempts
        match fetch_once(client, url).await {
            Ok(html) => return Ok(html),              // success: hand it out at once
            Err(problem) => last_problem = problem.to_string(),
        }
        if attempt < 4 {
            println!("attempt {attempt} did not get {url}: {last_problem}; trying again in {delay_ms} ms");
            sleep(Duration::from_millis(delay_ms)).await;
            delay_ms *= 2;                            // 500 → 1000 → 2000
        }
    }
    bail!("tried 4 times and did not get {url}: {last_problem}")
}

struct Fetched {                                      // the result of fetching one page
    url: String,
    html: Result<String>,                             // Ok(the body), or an Err that says why it failed
}

// fetch one page, and keep to the limit of "at most so many at the same time"
async fn fetch_one(client: &Client, url: &str, semaphore: &Semaphore) -> Fetched {
    let _permit = semaphore.acquire().await.unwrap();  // start only with a pass; _permit is dropped when the function ends, only then does the pass go back
    Fetched { url: url.to_string(), html: fetch_page(client, url).await }
}

async fn fetch_all(client: &Client, urls: &[String], semaphore: &Semaphore) -> Vec<Fetched> {
    let futures = urls.iter().map(|url| fetch_one(client, url, semaphore));
    join_all(futures).await                           // all at once; returned in the original order when all of them have finished
}

fn find_hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")
        .skip(1)
        .map(|piece| piece.split('"').next().unwrap())
        .collect()
}

fn same_site_links(html: &str, site: &str) -> Vec<String> {
    let mut links = Vec::new();
    for href in find_hrefs(html) {
        let full = if href.starts_with('/') && !href.starts_with("//") {
            format!("{site}{}", &href[1..])
        } else {
            href.to_string()
        };
        if full.starts_with(site) {
            links.push(full);
        }
    }
    links
}

// put it together: fetch the start pages first, find the links of this site in them, fetch some of those
async fn crawl(client: &Client, starts: &[String], limit: usize) -> Vec<Fetched> {
    let semaphore = Semaphore::new(limit);
    let mut pages = fetch_all(client, starts, &semaphore).await;       // first batch: the start pages

    let mut next = Vec::new();                                        // second batch: links of this site found in the pages of the first batch
    for page in &pages {
        if let Ok(html) = &page.html {
            next.extend(same_site_links(html, SITE));
        }
    }
    next.sort();
    next.dedup();                                   // dedup only removes repeats that are next to each other, so sort first
    next.retain(|link| !starts.contains(link));     // the start pages have been fetched already: not again
    next.truncate(MAX_LINKS);                       // keep only the first few

    pages.extend(fetch_all(client, &next, &semaphore).await);
    pages
}
```

Copy this whole block into `src/main.rs` (replacing what is in it). `main` is in the plain-text block
below, followed by what it printed when I ran it: copy from the `#[tokio::main]` line down to the `}`
under `Ok(())`, put it after the block you just copied, and run `cargo run`. The lines that start
with `//` in the block are comments; copying them along does no harm:

```text
#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::builder()
        .user_agent("tiny-crawler/0.1 (a school project; contact: you@example.com)")
        .build()?;
    let starts = vec![String::from(SITE)];
    let pages = crawl(&client, &starts, 3).await;          // at most 3 requests at the same time
    for page in &pages {
        match &page.html {
            Ok(html) => println!("{} → {} bytes", page.url, html.len()),
            Err(problem) => println!("{} → failed: {problem}", page.url),
        }
    }
    Ok(())
}

// What it printed when I ran it (an example: web pages change all the time):
// https://rust-lang.org/ → 18595 bytes
// https://rust-lang.org/community → 17557 bytes
// https://rust-lang.org/funding → 38566 bytes
// … three more lines: governance, learn and learn/get-started — 6 pages in all
```

What the Rust code above does: `Fetched` holds two things, a URL and the result of fetching it, so nothing
is lost, neither a success nor a failure. `fetch_all` fetches a whole batch at once with `join_all`.
`crawl` works in two batches: first it fetches the start pages; then it collects the links of this
site from the pages it got, sorts them, removes the repeats and the start pages themselves, keeps
only the first 5, and fetches those as the second batch; at the end it returns the results of both
batches in one `Vec`. `sort`, `dedup`, `retain` and `truncate` are all methods of `Vec`: sort; remove
repeats that are next to each other; keep only the items that satisfy a condition; keep only the first
few. The `for` loop in `main` prints every result as one line. To see the retries at work, change
`String::from(SITE)` in `main` to `String::from("https://no-such-host.invalid/")`: you first see
three lines "attempt N did not get …", and at the end one line "failed: tried 4 times and did not get
…". With the page that does not exist from Step 2 (a 404) as the start page, it retries three times
as well: as Step 4 said, this program cannot tell the kinds of failure apart, to keep things simple.

### Crawling Politely

Every request your crawler sends gives the other server some work. Fetching a few pages is nothing,
but when the requests are many and fast, they can slow down somebody else's site, and quite often
that somebody simply blocks your program. So there are a few rules for writing a crawler that
everybody should keep.

**Read robots.txt first.** Many sites put a file called `robots.txt` in their root directory that
tells crawlers where not to go. For example, `https://blog.rust-lang.org/robots.txt` contains
`User-agent: *` (it speaks to every crawler that is not named separately), `Disallow:` (nothing
written behind it: nothing is forbidden) and `Allow: /`. `Disallow: /releases` would mean: do not
fetch URLs that start with `/releases`. When a site has no such file (a 404), the rules allow you to
crawl; when the server fails while serving the file (a status code starting with 5), or cannot be
reached at all, treat everything as forbidden. The crawler of this chapter does not do this step for
you, so before you run it, open the other site's `robots.txt` in your browser and take a look yourself
(many sites have no such file, and opening it gives a 404).

**Do not crawl too fast.** Keep the number of requests that run at the same time small (3 in this
chapter), fetch only the pages you really need, and do not set `MAX_LINKS` very high. To fetch a lot,
you also have to add a pause between two requests.

**Say who you are.** Every request a browser sends carries a request header called User-Agent (a
request header is extra information sent along with the request) that names the browser. Version 0.12
of reqwest does not write this one for you by default (that is what I found when I tried; other
versions are not guaranteed to behave the same), so the `main` above adds it itself with
`Client::builder().user_agent(…)`: the name of your program, its version, and ideally an email address
where you can be reached (remember to replace the address in the example with your own). The value of
a header may only contain English letters, digits, punctuation and spaces. With Chinese in it,
`build()` returns an `Err`; the `?` in `main` above passes it on, the program prints
`Error: builder error`, with `failed to parse header value` under `Caused by:`, and ends with exit
code 1.

### Common Mistakes

**Mistake 1: a missing `.await`.** A future is lazy: calling `send()` on its own only produces an order slip
that nobody hands in — nobody polls it (Chapter 13.1). So the code below does not compile:

```rust,ignore
// Rust — ❌ .await is missing after send()
use anyhow::Result;
use reqwest::Client;

async fn status_of(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send();                // ❌ only a future was created; the request has not been sent yet
    Ok(format!("{}", response.status()))                  // ❌
}
```

This is what the compiler reports. The line numbers are counted for this code block on its own; once
you copy it into your `src/main.rs`, they will be different:

```text
error[E0599]: no method named `status` found for opaque type `impl Future<Output = Result<Response, reqwest::Error>>` in the current scope
 --> src/main.rs:7:31
  |
7 |     Ok(format!("{}", response.status()))                  // ❌
  |                               ^^^^^^ method not found in `impl Future<Output = Result<Response, reqwest::Error>>`
```

Look only at the arrow: it points at `status` and says that this method cannot be found. `response`
is a future now, and of course there is no `status` on it. Add `.await?` after `send()`, and
`response` is a response. Two things have to be added here, and neither can be left out: `.await`
waits for the answer of the other side, and `?` passes the error on when you cannot connect; the
`fetch_page` of Step 2 is written the same way. With only `.await` added, `response` is a `Result`
holding "a response or an error", the error is still `E0599`, only with the headline
``no method named `status` found for enum `Result<T, E>` in the current scope``.

**Mistake 2: a `?` in a function that is not declared to return a `Result`.** `?` means "on an error, hand the
error to whoever called me", so the function that uses it has to return a `Result` itself. The
function below forgot that:

```rust,ignore
// Rust — ❌ show_status uses ?, but there is no Result in its return type
use reqwest::Client;

async fn show_status(client: &Client, url: &str) {
    let response = client.get(url).send().await?;      // ❌
    println!("{}", response.status());
}
```

The compiler reports (again with the line numbers counted for this code block):

```text
error[E0277]: the `?` operator can only be used in an async function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:5:48
  |
4 |   async fn show_status(client: &Client, url: &str) {
  |  __________________________________________________-
5 | |     let response = client.get(url).send().await?;      // ❌
  | |                                                ^ cannot use the `?` operator in an async function that returns `()`
6 | |     println!("{}", response.status());
7 | | }
  | |_- this function should return `Result` or `Option` to accept `?`
```

Look only at the two marks: `^` points at the `?`, and the words next to it say "the `?` operator
cannot be used in an async function that returns `()`"; the `-` at the end points at the end of the
function, and the words next to it say "to accept `?`, this function has to return `Result` or
`Option`". The fix has three parts: change the function signature line to
`async fn show_status(client: &Client, url: &str) -> Result<()> {`; add a line `Ok(())` after the
`println!`; and add `use anyhow::Result;` at the top of the file. The third part must not be left
out: `Result<()>` here is the anyhow shorthand (Chapter 9), and the code block at this point has only
`use reqwest::Client;`; without that line, the compiler goes on to report
``error[E0107]: enum takes 2 generic arguments but 1 generic argument was supplied``.

### Going Deeper

`join_all` with a semaphore is not the only way to limit how many run at once. The `futures` crate
also has `buffer_unordered`, which takes the opposite approach.

> **💡 Analogy**
> A canteen has two serving windows. At the left window, everybody waits in the hall; a guard lets 3 people in at a time to get their food, and when they have it, they go back and stand in their old places; at the end, everybody walks out in the order they came. In the hall of the right window, at most 3 people are kept at a time; whoever gets their food first walks out first, and the queue outside lets one more in.
>
> In program terms: the left window is `join_all` with a semaphore — all the futures are created at the start, and the results come back in the order of the input; the right window is `buffer_unordered` — at most 3 futures are polled at the same time, and whichever finishes first has its result returned first.

```rust
// Rust — buffer_unordered: at most 3 at the same time, and whichever finishes first has its result returned first
use futures::stream::{self, StreamExt};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let jobs = [(0, 300), (1, 100), (2, 200), (3, 50), (4, 400), (5, 150)];   // (number, how many milliseconds it takes)
    let finished: Vec<usize> = stream::iter(jobs)
        .map(|(id, millis)| async move {              // every item becomes a future: sleep long enough, then return the number
            sleep(Duration::from_millis(millis)).await;
            id
        })
        .buffer_unordered(3)                         // at most 3 are put in at the same time
        .collect()
        .await;
    println!("the numbers finished in this order: {finished:?}");       // the numbers finished in this order: [1, 3, 2, 0, 5, 4]
}
```

What the Rust code above does: `stream::iter(jobs)` turns the array into an asynchronous conveyor belt,
called a stream. It is a relative of the iterator, except that it may have to wait before it hands out
the next item. `.map(…)` turns every item into an `async move { … }` block. This is called an async
block; earlier chapters did not cover it properly: the code between the braces is like the body of an
`async fn`, and `.await` can be used inside; the only differences are that it has no name and takes no
parameters, and wherever it is written it produces a future. Like an `async fn`, nothing happens when
it is created; something has to come and poll it (Chapter 13.1).

`move` means the same as the `move` in front of a closure in Chapter 13: it moves the `id` and
`millis` that are used into the block, so that the block owns them itself. `buffer_unordered(3)`
polls at most 3 at the same time, and whichever finishes first has its result handed to the
`.collect()` behind it; `.collect()` can only hand out the whole `Vec` when the whole conveyor belt
has run through, so there is an `.await` behind it too.

The result is not `[0, 1, 2, 3, 4, 5]`; it is in the order in which the jobs finished. How to choose
between the two approaches:

- When you want all the results in the order of the input and the code as simple as possible: use
  `join_all`.
- When you want to handle each one as soon as it is finished (to print progress as you go, for
  example), or when there are so many URLs that you do not want to create that many futures at once:
  use `buffer_unordered`. Then carry a number along, as here (a real crawler carries the URL), or you
  cannot tell afterwards which result belongs to which.
- Whichever you use, keep the number that run at the same time small. However many requests you make,
  the other server and your own bandwidth stay the same; opening too many only makes every request
  slower, and it becomes more likely that you get blocked.

> 📌 **See also**: [Ch. 13.1 — Async Programming: Promises vs Futures](ch13-1-promises-vs-futures.md) covers `async`, `.await`, `tokio::spawn` and how cancelling works — the timeout of this chapter is built on that; [Ch. 15.1 — Essential Crates for JavaScript Developers](ch15-1-essential-crates-for-javascript-developers.md) goes deeper into `.json()`, query parameters and request headers of `reqwest`.

---

## Exercises

<details>
<summary><strong>🏋️ Exercise: Find the Title of a Page</strong> (click to expand)</summary>

**Challenge**: The title of a page is written between `<title>` and `</title>`. Following the
approach of `find_hrefs`, write a function `fn title(html: &str) -> Option<&str>` that finds the text
of the title.

1. When the page has no `<title>`, or has a `<title>` but no `</title>` can be found, return `None`.
2. The title of a real page often has line breaks and spaces at both ends; remove them with `trim()`.
3. Call it in `main` with a piece of HTML that has a title and one that has none, and print the
   results.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — find the text between <title> and </title>
fn title(html: &str) -> Option<&str> {
    let start = html.find("<title>")? + 7;                // no <title> found: `?` returns None at once
    let end = html[start..].find("</title>")? + start;    // look for </title> from start on
    Some(html[start..end].trim())                         // remove the whitespace and line breaks at both ends
}

fn main() {
    let page = "<html><head><title>\n      The Rust Programming Language\n    </title></head></html>";
    println!("{}", title(page).unwrap());                 // The Rust Programming Language
    println!("{:?}", title("<p>this text has no title</p>"));     // None
}
```

**Key takeaway**: `?` works in a function that returns an `Option` too (Chapter 6.1): on a `None` it
returns `None` at once. `find` gives byte positions, and the 7 characters of `<title>` are all ASCII
(English letters, digits and common signs, one byte each), so the position that comes out certainly
lies on a character boundary, and slicing is safe.

</details>
</details>

<details>
<summary><strong>🏋️ Exercise: Count How Many Run at the Same Time</strong> (click to expand)</summary>

**Challenge**: The experiment of Step 5 relies on your eyes to see "three start at a time". Write a
program that really counts the largest number of "downloads" that run at the same time: 8 fake
downloads of 30 milliseconds each, a semaphore that limits the number running at once to `limit`, and
a shared counter that records the largest number seen.

1. The counter is an `Arc<Mutex<(usize, usize)>>` (Chapter 13): `.0` is "how many are running now",
   `.1` is "the largest number seen".
2. After you have the pass, first add 1 to `.0`, then record the largest number with
   `.1 = .1.max(.0)` (`a.max(b)` gives the larger of the two numbers). Then give the lock back first,
   before the `sleep`.
3. After waking up, subtract 1 from `.0`.
4. In `main`, run it once each with `limit` equal to 1, 3 and 8, and print the largest number that
   really occurred.

<details>
<summary>🔑 Solution</summary>

```rust
// Rust — count it: at most how many "downloads" run at the same time
use futures::future::join_all;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

async fn fake_download(semaphore: &Semaphore, running: &Arc<Mutex<(usize, usize)>>) {
    let _permit = semaphore.acquire().await.unwrap();
    let mut counts = running.lock().unwrap();
    counts.0 += 1;                                   // one more running now
    counts.1 = counts.1.max(counts.0);               // record the largest number seen
    drop(counts);                                    // give the lock back first, then wait
    sleep(Duration::from_millis(30)).await;
    running.lock().unwrap().0 -= 1;                  // this one is done
}

#[tokio::main]
async fn main() {
    for limit in [1, 3, 8] {
        let semaphore = Semaphore::new(limit);
        let running = Arc::new(Mutex::new((0, 0)));
        let downloads = (0..8).map(|_| fake_download(&semaphore, &running));
        join_all(downloads).await;
        let peak = running.lock().unwrap().1;
        println!("at most {limit} at the same time → at most {peak} were really running");   // at most 1, 3 and 8 were really running, in turn
    }
}
```

**Key takeaway**: `.1 = .1.max(.0)` has to come after the "add 1" and before the "subtract 1", or
what is recorded is not the number running at the same time. The lock is given back before the
`sleep`: holding on to the key while you wait means that the other downloads cannot get the lock to
change the count, and the whole program hangs. The largest numbers printed by the three runs are
exactly 1, 3 and 8, which shows that the semaphore really keeps the number down.

</details>
</details>

***
