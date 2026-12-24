## 实战：并发抓取网页的小爬虫

> **你将学到什么：** 怎样用 `reqwest` 的 `Client` 抓下一个网页、检查状态码、取出正文；怎样用 `join_all` 同时抓很多个网页（对照 JavaScript 的 `Promise.all`）；怎样用 `tokio::time::timeout` 定一个时限；失败了怎样重试，而且每次等得久一点；怎样用信号量（`Semaphore`）限制同时进行的请求数；不用正则表达式、只用字符串查找，从网页里找出链接；最后把它们拼成一个 `crawl` 函数，并且抓得有礼貌。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **爬虫（crawler）**：一个自己去访问网页、把内容记下来的程序。“抓取”（crawl）就是“访问一个网页，把它的内容拿回来”。
> - **HTML 和链接（link）**：网页本身是一大段带标记的文字，叫 HTML。其中可以点、点了就跳到另一个网址的东西叫链接，写成 `<a href="网址">文字</a>`。
> - **请求 / 响应（request / response）**：你的程序发给对方服务器的一条消息，和对方回给你的那条。`reqwest` 是 Rust 里专门发请求的 crate（第 15.1 章讲过）。
> - **状态码（status code）**：响应开头的一个三位数，`200` 表示成功，`404` 表示没有这个网页。
> - **并发（concurrency）**：同时进行好几件事。这一章里指几个请求一起发出去、一起等，不用等一个抓完了才发下一个。
> - **`Promise.all` 和 `join_all`**：JavaScript 和 Rust 里“让好几件事同时进行、等它们全部做完”的办法。
> - **超时（timeout）**：事先定下一个时限，到了时间还没完成，就不再等它。
> - **重试（retry）**：失败以后隔一会儿再试一次。
> - **信号量（`Semaphore`）**：tokio 里的一个计数器。这一章把它当一叠通行证用：拿到通行证的请求才能进行。
> - **正则表达式（regular expression）**：一种描述“文字长什么样”的记号，常用来从一大段文字里找东西。这一章不用它。

这一章我们做一个很小的爬虫。你给它一个起始网页，它把这个网页抓下来，从里面找出同一个网站的其他网页，再把那几个也抓下来，最后报告哪些抓到了、哪些没抓到。网页要从别人的服务器上取回来，等待的时间很长，所以爬虫得会同时发好几个请求。下面一步一步地给它装上这些本领：同时抓、超时、重试、限制数量，最后再说说怎样抓得有礼貌。先打个比方。

> **💡 生活比喻**
> 你替老师去图书馆查 30 份资料，每份都要等管理员找上两分钟。一份查完再递下一张单子，要等上一个小时。可要是把 30 张单子一口气全塞进窗口，管理员就得先应付你一个人，排在后面的别的读者全被卡住了。稳妥的办法是：一次最多递 3 张单子，查完一张再补一张；哪一张等得太久，就先撤回来；管理员说“这份暂时找不到”，就过一会儿再来问，而且一次比一次等得久。
>
> 对应到程序里：单子是请求，管理员是对方的服务器；“一次最多递 3 张”是信号量；“等得太久就撤回”是超时；“过一会儿再问”是重试；把几张单子一起递进窗口，靠的是 `join_all`。

***

## 第 1 步：创建项目

> **📖 名词解释**（这一节的词）
> - **crate**：Rust 的包，就相当于 npm 的包。**依赖（dependency）**：你的项目要用到的别人的包。
> - **特性（feature）**：一个 crate 里可以单独打开或关上的一小块功能。用不到的关着，编译起来更快。
> - **`anyhow`**：管错误的 crate。它的 `Result` 什么错误都装得下，适合程序用（第 9 章讲过）。
> - **`futures`**：装着各种“组合 Future 的小工具”的 crate，这一章用的 `join_all` 就在里面。
> - **运行时（runtime）**：在背后推动异步代码往前走的服务台。这一章用的是 `tokio`（第 13.1 章讲过）。

打开终端，新建一个项目，再把要用的 crate 加进去：

```bash
$ cargo new tiny-crawler
$ cd tiny-crawler
$ cargo add tokio --features full
$ cargo add reqwest@0.12 --no-default-features --features json,rustls-tls
$ cargo add futures
$ cargo add anyhow
```

`cargo add` 会把 crate 写进 `Cargo.toml` 的依赖里（第 8.1 章讲过）。tokio 那一条里的 `full` 是一个特性，意思是“tokio 的功能全部打开”，第 13.1 章写的 `features = ["full"]` 就是它。reqwest 这一条长了些：`reqwest@0.12` 指定用 0.12 这一系列的版本。不写的话会装上更新的 0.13 版，它改过功能的名字（`rustls-tls` 在那里叫 `rustls`），而这一章的代码都只在 0.12 上试过。`--no-default-features` 先关掉它默认打开的功能，`--features json,rustls-tls` 再打开两项：`rustls-tls` 负责给 `https://` 加密，默认功能关掉以后，没有它就访问不了 `https://` 开头的网址；`json` 是读 JSON 用的（第 15.1 章讲过，这一章用不到，先和那一章保持一致）。加完以后打开 `Cargo.toml` 看一眼：`reqwest` 那一行里应该有 `default-features = false` 和 `features = ["json", "rustls-tls"]`。

***

## 第 2 步：抓一个网页

先看 JavaScript 是怎样做的（[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 比较过 `fetch` 和 `reqwest`，这里复习一遍，再往上加东西）：

```js
// JavaScript —— fetch 发出一个请求；状态码要自己检查
async function fetchPage(url) {
  const response = await fetch(url);                     // 发出请求，等对方回应
  if (!response.ok) {                                    // 状态码表示成功时，response.ok 才是 true
    throw new Error(`${url} 回了状态码 ${response.status}`);
  }
  return await response.text();                          // 正文：网页的 HTML，一大段文字
}
```

上面这段 JavaScript 代码做的事：`async function` 定义一个异步函数 `fetchPage`。它先用 `fetch(网址)` 发出请求，`await` 的意思是“等它有结果再往下走”，结果交给 `response`。`response.ok` 在状态码表示成功时才是 `true`；不是成功就 `throw`（抛出）一个错误，错误信息里带着状态码（两个反引号之间是模板字符串，`${…}` 里的式子会被算出来填进去）。没出错的话，`response.text()` 把正文当作一大段文字交出来。

Rust 的写法：

```rust
// Rust —— 抓一个网页。它会联网，所以这里只写函数；调用它的 main 在后面的纯文本框里，两个框都要抄
use anyhow::{bail, Context, Result};
use reqwest::Client;

async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send().await                 // 准备请求、发出去、等对方回应
        .context(format!("连不上 {url}"))?;                      // 断网、域名写错了：交回 Err，并附上这句说明
    let status = response.status();
    if !status.is_success() {                        // 状态码不是 2xx：对方回应了，但没有给内容
        bail!("{url} 回了状态码 {status}");           // 造一个错误，马上从函数返回
    }
    let html = response.text().await.context(format!("读不完 {url} 的正文"))?;
    Ok(html)                                         // 正文：网页的 HTML，一大段文字
}
```

上面这段 Rust 代码做的事：`Client` 是发请求用的客户端，建一个就能反复用。`client.get(url)` 准备一个请求，`.send().await` 发出去并等对方回应；`.context(…)` 是 anyhow 给错误加一句说明的办法（第 9 章讲过），后面的 `?` 把错误交给调用这个函数的人。`status.is_success()` 问的是“状态码是 2 开头吗”，不是就 `bail!`（等于 `return Err(…)`）。`response.text().await` 把正文取出来。

调用它的 `main` 在下面。因为这个例子要联网，书上没有把 `main` 和函数放进同一个代码框，而是单独放在一个纯文本框里：样子和代码框一样，只是文字全是同一种颜色。两个框都要抄：把上面的 `fetch_page` 和下面的 `main` 一起抄进 `src/main.rs`，替换掉里面原来的内容，运行 `cargo run`。行尾注释里的 `18595` 和 `<!doctype html>` 是我运行时打印的结果（示例：网页一改版，数字就会变）。新一点的 cargo 在这一步会警告 `unused dependency futures`，还建议你删掉它。别删：`futures` 到第 5 步才用得上，这条警告不影响运行。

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

`main` 的返回类型写成 `Result<()>`，里面才能用 `?`（`()` 表示“不返回任何值”）。`html.lines().next()` 是正文的第一行。`html.len()` 数的是字节而不是字符：英文字母一个算一个字节，中文、表情符号一个要算好几个；JavaScript 的 `.length` 数的又是另一种单位，所以网页里只要有中文或者表情符号，两边的数字就不会一模一样。想看看失败时是什么样：把网址换成 `https://rust-lang.org/no-such-page`（没有这个网页），程序会打印 `Error: https://rust-lang.org/no-such-page 回了状态码 404 Not Found`，然后以退出码 1 结束；换成 `https://no-such-host.invalid/`（域名是网址里 `//` 后面、第一个斜杠前面的那一段，这里没有叫这个名字的服务器；`.invalid` 专门留出来造“肯定不存在的名字”，永远不会分给任何人），第一行是 `Error: 连不上 https://no-such-host.invalid/`，后面跟着 `Caused by:`，一行一行列出更深层的原因，最后同样以退出码 1 结束。

***

## 第 3 步：同时抓多个网页

一个一个抓太慢：每个网页都要等，等待的时间全都加在一起。JavaScript 里让几个请求同时进行的办法是 `Promise.all`：

```js
// JavaScript —— Promise.all：几个请求同时发出，等它们全部有结果
const urls = ["https://rust-lang.org/", "https://rust-lang.org/learn", "https://no-such-host.invalid/"];   // 最后一个域名不存在，请求会失败
const results = await Promise.all(
  urls.map(async (url) => {
    try {
      return { url, bytes: (await fetchPage(url)).length };      // 成功：记下网址和正文的长度
    } catch (error) {
      return { url, bytes: null, problem: error.message };       // 失败：也记成一条结果
    }
  }),
);

for (const r of results) {
  console.log(r.url, r.bytes ?? `失败：${r.problem}`);
}
```

上面这段 JavaScript 代码做的事：`urls.map(…)` 对每个网址调用一次后面那个 `async` 函数，三个请求立刻一起发出去了（Promise 一创建就开始跑，第 13.1 章讲过）。`Promise.all` 等它们全部有结果，再按原来的顺序排成一个数组。它本来的规矩是“有一个失败，整体就算失败”，所以我们在每个请求外面各包了一层 `try … catch`：`try` 的花括号里出了错，不往外报，而是跳到 `catch` 的花括号里去处理，出错的信息交给 `error`，于是失败也变成了一条结果。最后的 `for … of` 逐行打印，`??` 的意思是“如果左边是 null 或 undefined（都表示“这里没有值”），就用右边”。

Rust 里对应的是 `futures` 这个 crate 提供的 `join_all`：给它一串 Future，它同时推动全部，等它们都完成，再按输入的顺序把结果装进一个 `Vec` 交回来，这一点和 `Promise.all` 一样。也有不一样的地方：`join_all` 不会“整体失败”，每个 Future 各自交回各自的结果，所以 JavaScript 那段里的 `try … catch` 在 Rust 这边用不着，失败本身就是结果之一（装在 `Result` 的 `Err` 里）。真要“有一个失败就整体失败”，用同一个 crate 里的 `try_join_all`。`join_all` 的写法在第 5 步的实验里马上会见到，最后的 `fetch_all` 也是用它写的。

***

## 第 4 步：超时和重试

> **💡 生活比喻**
> 打电话给同学没人接，你不会一直举着手机等到天黑：响二十声没人接就挂了，这是超时。挂了以后也不是立刻再拨，而是先等一会儿；还是没人接，就等得更久一点才拨第三次。这是重试，而且越等越久。
>
> 对应到程序里：拨号是发请求；“响二十声就挂”是 `timeout`；“先等一会儿再拨”是 `sleep`；“越等越久”是每次把等待时间乘以 2。

下面的实验不联网，用一个不太靠谱的“下载”来练手：它第一次慢得要等 10 秒，第二次很快地报错，第三次才成功。第 4、5、6 步的三个实验都是完整的小程序：先把现在的 `src/main.rs` 另存一份，再把实验的代码整个抄进去，运行 `cargo run`；到第 7 步再换成完整的爬虫。实验只用得到四个 crate 里的一部分，第 6 步一个都用不到，所以新一点的 cargo 会一条一条地警告 `unused dependency`（这个依赖没用上）。和第 2 步一样，这些警告不影响运行，也不要照它说的去删：第 7 步的爬虫四个都要用。

```rust
// Rust —— 超时和重试：第一次超时，第二次出错，第三次成功
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn flaky_download(attempt: u32) -> Result<String, String> {
    let millis = if attempt == 1 { 10_000 } else { 20 };     // 第一次要等 10 秒，肯定超时
    sleep(Duration::from_millis(millis)).await;
    if attempt == 2 {
        Err(String::from("服务器太忙"))                      // 第二次：很快地报错
    } else {
        Ok(String::from("网页内容"))                          // 第三次：成功
    }
}

#[tokio::main]
async fn main() {
    let mut delay_ms = 100;
    for attempt in 1..=4 {                            // 最多试 4 次
        let outcome = timeout(Duration::from_millis(200), flaky_download(attempt)).await;
        let problem = match outcome {
            Ok(Ok(text)) => {                         // 没超时，下载也成功了
                println!("第 {attempt} 次成功了：{text}");                    // 第 3 次成功了：网页内容
                return;
            }
            Ok(Err(problem)) => problem,              // 没超时，但下载自己失败了
            Err(_) => String::from("超时了"),          // 等到 200 毫秒就不等了
        };
        println!("第 {attempt} 次没成功（{problem}），{delay_ms} 毫秒后再试");   // 第 1 次没成功（超时了），100 毫秒后再试
        sleep(Duration::from_millis(delay_ms)).await;
        delay_ms *= 2;                                // 100 → 200 → 400：每次等得比上次久
    }
}
```

上面这段 Rust 代码做的事：`timeout(时长, 一个 Future)` 的结果是两层 `Result` 套在一起：外层说的是“超时了没有”，内层才是下载自己的结果，所以要 `Ok(Ok(…))`、`Ok(Err(…))`、`Err(…)` 三种情况分开写。`for` 循环最多试 4 次：成功了就 `return`；没成功就打印一句，等 `delay_ms` 毫秒再试，并且把 `delay_ms` 翻倍。这种“每失败一次，下一次等得更久”的做法叫退避（backoff）。超时的那一次并没有真的等 10 秒：时间一到，`timeout` 就把里面那个 Future 丢弃了，丢弃就是取消（第 13.1 章讲过）。

不是所有的失败都值得重试。404 这种“再试一百次也一样”的失败，再试只是白白给对方添麻烦；值得重试的是连不上、太慢、5 开头的状态码这类“过一会儿可能就好了”的失败。这一章的程序为了简单，什么失败都会试上几次。

***

## 第 5 步：别一次发太多请求

> **💡 生活比喻**
> 游乐园的过山车一次只能坐 3 个人。想玩的 8 个人都到了，入口的工作人员只放 3 个人进去，另外 5 个在栏杆里排着；有人坐完出来，排在最前面的那一个才补进去。
>
> 对应到程序里：游客是 8 个请求；3 个座位是 3 张通行证；入口放人的工作人员是 `acquire().await`；“坐完出来”是通行证被丢弃。

JavaScript 自己没有信号量，npm 上有 `p-limit` 这样的包专门做这件事；tokio 自带了一个。下面这个实验不联网，用 8 个 `sleep` 冒充 8 个请求：

```rust
// Rust —— 信号量：8 个请求，同一时刻最多 3 个在进行
use futures::future::join_all;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

async fn fake_download(id: usize, semaphore: &Semaphore) -> String {
    let _permit = semaphore.acquire().await.unwrap();   // 拿一张通行证；没有空着的，就停在这一行等
    println!("开始 {id}");                              // 运行时：开头三行一起冒出来，过 100 毫秒再冒出三行
    sleep(Duration::from_millis(100)).await;            // 冒充一次要花 100 毫秒的请求
    format!("完成 {id}")
}   // _permit 在这里离开作用域：通行证还回去，排在前面的那一个才能开始

#[tokio::main]
async fn main() {
    let semaphore = Semaphore::new(3);                  // 一共只有 3 张通行证
    let downloads = (0..8).map(|id| fake_download(id, &semaphore));
    let results = join_all(downloads).await;            // 8 个都交给了 join_all
    println!("{} 个都完成了", results.len());           // 8 个都完成了
}
```

上面这段 Rust 代码做的事：`.map(…)` 把 0 到 7 每个编号换成一个 Future，`join_all` 一开始就把这 8 个 Future 都推动了一遍。8 个请求都想开始，但每个都停在 `acquire().await` 上：这一行是“拿一张通行证”，没有空着的就停在这儿等。只有拿到通行证的 3 个能往下走，打印“开始”。100 毫秒后它们睡醒，函数结束，`_permit` 离开作用域被丢弃，通行证自动还回去；排在最前面的几个才拿到通行证、打印“开始”。所以运行时你会看到“开始”三行三行地冒出来，一共三轮。信号量是公平的，先来排队的先拿到。`acquire` 交回的也是 `Result`，只有信号量被关掉时才会是 `Err`，所以这里直接 `unwrap()`。

最容易踩的坑是 `let _permit =` 这几个字。写成 `semaphore.acquire().await.unwrap();` 也能编译，编译器只是警告一句 ``unused `SemaphorePermit` that must be used``（拿到的东西必须被用上）。可那张通行证在这一行结束时就丢掉了，等于刚拿到手立刻还回去，限制完全不起作用：8 行“开始”会一口气全部打印出来。变量名开头的下划线是在告诉编译器“这个变量我故意不用，别警告我”。

***

## 第 6 步：从网页里找出链接

网页里的链接写成 `<a href="https://…">文字</a>`，要找的就是 `href="` 和后面那个 `"` 之间的那一串。JavaScript 里做这件事一般用正则表达式，比如 `/href="([^"]+)"/g`：两条斜线之间描述“要找的文字长什么样”，括号把中间那串字符单独记住。Rust 的标准库没有正则表达式，要用得另外加一个 crate。我们不加，直接用字符串查找：按 `href="` 把整段文字切成几段，每一段都从一个链接的开头起步。

```rust
// Rust —— 不用正则，只用字符串查找：从网页里找出链接
fn find_hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")                                          // 按 href=" 切成几段
        .skip(1)                                                   // 第一段在第一个链接之前，不是链接，扔掉
        .map(|piece| piece.split('"').next().unwrap())             // 到下一个引号为止，就是链接
        .collect()
}

// 只留下指向本站的链接，并且补全成完整的网址。site 要以 / 结尾，比如 "https://rust-lang.org/"
fn same_site_links(html: &str, site: &str) -> Vec<String> {
    let mut links = Vec::new();
    for href in find_hrefs(html) {
        let full = if href.starts_with('/') && !href.starts_with("//") {
            format!("{site}{}", &href[1..])                        // 站内写法 /learn → https://rust-lang.org/learn
        } else {
            href.to_string()                                       // 已经是完整网址：原样留下
        };
        if full.starts_with(site) {
            links.push(full);                                      // 别的网站的、mailto: 之类的：不要
        }
    }
    links
}

fn main() {
    let html = r#"<a href="/learn">学习</a> <a href="https://blog.rust-lang.org/">博客</a> <a href="mailto:hi@rust-lang.org">邮件</a>"#;
    println!("{:?}", same_site_links(html, "https://rust-lang.org/"));   // ["https://rust-lang.org/learn"]
    println!("{:?}", find_hrefs("<p>一个链接都没有</p>"));                // []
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
        let html = r#"<a href="/learn">学</a><a href="https://example.org/">别的网站</a>"#;
        assert_eq!(same_site_links(html, "https://rust-lang.org/"), ["https://rust-lang.org/learn"]);
    }
}
```

上面这段 Rust 代码做的事：`split` 像一把剪刀，每看到一个 `href="` 就剪一刀，剪出来的每一段都正好从一个链接的开头起步；`skip(1)` 扔掉第一段，因为它在第一个链接之前。`piece.split('"').next()` 是在每一段里找第一个引号，引号前面的就是要的链接。`same_site_links` 把每个链接变成完整的网址：`/learn` 这种以斜杠开头的写法指的是本站的网页，前面补上站点地址；`//…` 开头的和已经是完整网址的不补。然后只留下以站点地址开头的。`r#"…"#` 是一种字符串写法，里面的双引号不用加反斜杠（第 15.1 章用过）。`main` 演示了一遍，运行 `cargo run` 会打印注释里那两行；下面还有两个测试，检查“按顺序都找到”和“只留本站的”，运行 `cargo test` 可以看到它们通过。

这个办法很简单，也就有照顾不到的地方：它只认双引号的 `href="…"`，单引号的 `href='…'` 找不到；`learn` 这种不带斜杠的写法（意思是在当前网页所在的文件夹里找）没有补全，于是被当成别的网站的链接扔掉了；样式表和图标的地址也用 `href`，会被一起当成链接。真正的爬虫会用专门的 HTML 解析 crate（比如 `scraper`）。

***

## 第 7 步：把它们串起来

下面是完整的爬虫，除了 `main`。思路你在前面都见过：`fetch_once` 是第 2 步的抓法加上第 4 步的超时，只试一次；`fetch_page` 在它外面套上第 4 步的重试。注意它和第 2 步那个 `fetch_page` 名字相同、内容不同，所以要把旧的一份整个换掉：两份都留着的话，编译器会报同一个名字定义了两次。`fetch_one` 拿着第 5 步的通行证去调用 `fetch_page`；找链接的两个函数原样来自第 6 步。要细看的只有 `Fetched`、`fetch_all` 和 `crawl`，代码框后面会讲。它会联网，所以同样只写函数，`main` 还是放在后面的纯文本框里。

```rust
// Rust —— 完整的爬虫（除了 main）。它会联网，所以这里只写函数
use anyhow::{bail, Result};
use futures::future::join_all;
use reqwest::Client;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

const SITE: &str = "https://rust-lang.org/";     // 只抓这个网站（要以 / 结尾）
const MAX_LINKS: usize = 5;                      // 第二批最多抓几个网页：少抓一点，别给对方添麻烦

// 试一次：5 秒内没有回应就放弃
async fn fetch_once(client: &Client, url: &str) -> Result<String> {
    let response = match timeout(Duration::from_secs(5), client.get(url).send()).await {
        Ok(Ok(response)) => response,                 // 时限之内，对方回应了
        Ok(Err(_)) => bail!("连不上对方的服务器"),
        Err(_) => bail!("太慢了，5 秒内没有回应"),
    };
    let status = response.status();
    if !status.is_success() {
        bail!("回了状态码 {status}");
    }
    Ok(response.text().await?)
}

// 抓一个网页：失败了就重试，每次等得比上次久
async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let mut delay_ms = 500;                           // 第一次失败后等 500 毫秒
    let mut last_problem = String::from("还没有试过");
    for attempt in 1..=4 {                            // 最多试 4 次
        match fetch_once(client, url).await {
            Ok(html) => return Ok(html),              // 成功了：马上交出去
            Err(problem) => last_problem = problem.to_string(),
        }
        if attempt < 4 {
            println!("第 {attempt} 次没抓到 {url}：{last_problem}；{delay_ms} 毫秒后再试");
            sleep(Duration::from_millis(delay_ms)).await;
            delay_ms *= 2;                            // 500 → 1000 → 2000
        }
    }
    bail!("试了 4 次也没抓到 {url}：{last_problem}")
}

struct Fetched {                                      // 一个网页的抓取结果
    url: String,
    html: Result<String>,                             // Ok(正文)，或者说明为什么失败的 Err
}

// 抓一个网页，并且遵守“同时最多几个”的限制
async fn fetch_one(client: &Client, url: &str, semaphore: &Semaphore) -> Fetched {
    let _permit = semaphore.acquire().await.unwrap();  // 拿到通行证才开始；_permit 在函数结束时丢弃，通行证才还回去
    Fetched { url: url.to_string(), html: fetch_page(client, url).await }
}

async fn fetch_all(client: &Client, urls: &[String], semaphore: &Semaphore) -> Vec<Fetched> {
    let futures = urls.iter().map(|url| fetch_one(client, url, semaphore));
    join_all(futures).await                           // 同时进行，全部结束后按原来的顺序交回来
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

// 串起来：先抓起始网页，再从里面找出本站的链接，抓其中几个
async fn crawl(client: &Client, starts: &[String], limit: usize) -> Vec<Fetched> {
    let semaphore = Semaphore::new(limit);
    let mut pages = fetch_all(client, starts, &semaphore).await;       // 第一批：起始网页

    let mut next = Vec::new();                                        // 第二批：第一批网页里找到的本站链接
    for page in &pages {
        if let Ok(html) = &page.html {
            next.extend(same_site_links(html, SITE));
        }
    }
    next.sort();
    next.dedup();                                   // dedup 只去掉挨着的重复项，所以前面要先排序
    next.retain(|link| !starts.contains(link));     // 起始网页已经抓过了，不再抓
    next.truncate(MAX_LINKS);                       // 只留前几个

    pages.extend(fetch_all(client, &next, &semaphore).await);
    pages
}
```

把这一大段整个抄进 `src/main.rs`（替换掉原来的内容）。`main` 在下面这个纯文本框里，后面还带着我运行时打印的结果：从 `#[tokio::main]` 那一行抄到 `Ok(())` 下面的 `}`，接在刚才那一大段的后面，运行 `cargo run`。框里以 `//` 开头的那些行是注释，一起抄进去也不影响运行：

```text
#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::builder()
        .user_agent("tiny-crawler/0.1 (a school project; contact: you@example.com)")
        .build()?;
    let starts = vec![String::from(SITE)];
    let pages = crawl(&client, &starts, 3).await;          // 同时最多 3 个请求
    for page in &pages {
        match &page.html {
            Ok(html) => println!("{} → {} 个字节", page.url, html.len()),
            Err(problem) => println!("{} → 失败：{problem}", page.url),
        }
    }
    Ok(())
}

// 我运行时打印的是（示例：网页随时会变）：
// https://rust-lang.org/ → 18595 个字节
// https://rust-lang.org/community → 17557 个字节
// https://rust-lang.org/funding → 38566 个字节
// …还有三行：governance、learn 和 learn/get-started，一共 6 个网页
```

上面这段 Rust 代码做的事：`Fetched` 记着两样东西，一个网址和抓它的结果，这样成功了、失败了都不会丢。`fetch_all` 用 `join_all` 同时抓一整批。`crawl` 分两批：先抓起始网页；再从抓到的网页里收集本站的链接，排序、去掉重复、去掉起始网页自己、只留前 5 个，抓第二批；最后把两批结果合成一个 `Vec` 交回来。`sort`、`dedup`、`retain`、`truncate` 都是 `Vec` 的方法：排序、去掉挨着的重复项、只留下满足条件的、只留前几个。`main` 里的 `for` 循环把每个结果打印成一行。想看重试的样子，把 `main` 里的 `String::from(SITE)` 改成 `String::from("https://no-such-host.invalid/")`：你会先看到三行“第 N 次没抓到…”，最后看到一行“失败：试了 4 次也没抓到…”。起始网页换成第 2 步那个不存在的网页（回 404）也一样会重试三次：第 4 步说过，这个程序为了简单，分不清失败的种类。

### 抓得有礼貌

你写的爬虫每发一个请求，对方的服务器就要忙一下。只抓几个网页不算什么，可要是请求又多又急，就可能拖慢别人的网站，人家也常常会直接把你的程序封掉。所以写爬虫有几条大家都该守的规矩。

**先看 robots.txt。** 很多网站在自己的根目录放了一个叫 `robots.txt` 的文件，告诉爬虫哪些地方不要抓。比如 `https://blog.rust-lang.org/robots.txt` 里写着 `User-agent: *`（对没有被单独点名的爬虫说）、`Disallow:`（后面什么都没写：什么都不禁止）和 `Allow: /`。要是写着 `Disallow: /releases`，意思就是不要抓以 `/releases` 开头的网址。网站没有这个文件（回 404）时，按规矩可以抓；取这个文件时服务器出了错（状态码 5 开头），或者根本连不上，就要当作全都不许抓。这一章的爬虫没有替你做这一步，所以运行它之前，先自己在浏览器里打开对方的 `robots.txt` 看一眼（很多网站没有这个文件，打开是 404）。

**别抓太快。** 同时进行的请求要少（这一章是 3 个），只抓你真正需要的网页，`MAX_LINKS` 不要设得很大。要抓得多，还得在两次请求之间加上停顿。

**说明你是谁。** 浏览器发的每个请求都带着一个叫 User-Agent 的请求头（请求头是随请求一起发出去的附加信息），里面写着它自己的名字。0.12 版的 reqwest 默认不替你写这一项（我试过的是这样，别的版本不保证），所以上面的 `main` 用 `Client::builder().user_agent(…)` 自己加上：程序的名字、版本，最好还有一个能联系到你的邮箱（记得把示例里的邮箱换成你自己的）。请求头的值里只能用英文的字母、数字、标点和空格。写中文的话 `build()` 会交回 `Err`，上面 `main` 里的 `?` 接到它，程序打印 `Error: builder error`，`Caused by:` 下面写着 `failed to parse header value`，以退出码 1 结束。

### 常见错误

**少写了 `.await`。** Future 是“懒”的：光调用 `send()` 只是造出一张取餐小票，没人去推动它（第 13.1 章讲过）。下面的代码因此编译不过：

```rust,ignore
// Rust —— ❌ send() 后面少了 .await
use anyhow::Result;
use reqwest::Client;

async fn status_of(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send();                // ❌ 只造出了一个 Future，请求还没发出去
    Ok(format!("{}", response.status()))                  // ❌
}
```

编译器报的是下面这样。行号是按这个代码框单独数的，抄进你的 `src/main.rs` 以后会不一样：

```text
error[E0599]: no method named `status` found for opaque type `impl Future<Output = Result<Response, reqwest::Error>>` in the current scope
 --> src/main.rs:7:31
  |
7 |     Ok(format!("{}", response.status()))                  // ❌
  |                               ^^^^^^ method not found in `impl Future<Output = Result<Response, reqwest::Error>>`
```

只看箭头：它指着 `status`，说这个方法找不到。`response` 现在是一个 Future，上面当然没有 `status`。在 `send()` 后面补上 `.await?`，`response` 才是一个响应。这里要补的是两样东西，少一样都不行：`.await` 等对方回应，`?` 在连不上的时候把错误交出去，第 2 步的 `fetch_page` 也是这样写的。只补 `.await` 的话，`response` 是一个装着“响应或者错误”的 `Result`，报错还是 `E0599`，只是标题换成了 ``no method named `status` found for enum `Result<T, E>` in the current scope``。

**用了 `?`，函数却没有写成返回 `Result`。** `?` 的意思是“出了错，就把错误交给调用我的人”，所以用它的人自己得交回 `Result`。下面这个函数忘了这一点：

```rust,ignore
// Rust —— ❌ show_status 里用了 ?，返回类型里却没有 Result
use reqwest::Client;

async fn show_status(client: &Client, url: &str) {
    let response = client.get(url).send().await?;      // ❌
    println!("{}", response.status());
}
```

编译器报的是（行号同样是按这个代码框数的）：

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

只看两处记号：`^` 指着 `?`，旁边的话是说“不能在一个返回 `()` 的异步函数里用 `?`”；最后那个 `-` 指着函数的结尾，旁边的话是说“要用 `?`，这个函数就得返回 `Result` 或 `Option`”。改法有三处：把函数签名那一行改成 `async fn show_status(client: &Client, url: &str) -> Result<()> {`；在 `println!` 后面加一行 `Ok(())`；再到文件开头补上 `use anyhow::Result;`。第三处不能漏：这里的 `Result<()>` 是 anyhow 的简写（第 9 章讲过），代码框里现在只有 `use reqwest::Client;`，不补这一行，编译器会接着报 ``error[E0107]: enum takes 2 generic arguments but 1 generic argument was supplied``。

### 深入一点

`join_all` 加信号量，不是限制同时数量的唯一办法。`futures` 这个 crate 里还有一个 `buffer_unordered`，思路正好相反。

> **💡 生活比喻**
> 食堂有两个打饭窗口。左边窗口前，所有人都排在大厅里，保安一次放 3 个人进去打饭；打完的人回到自己原来的位置站好，最后大家按来的顺序一列一列走出来。右边窗口的大厅里最多只留 3 个人，谁先打好谁先走出来，外面的队伍再补一个进去。
>
> 对应到程序里：左边是 `join_all` 加信号量，所有 Future 一开始就都创建好，结果按输入的顺序交回来；右边是 `buffer_unordered`，同一时刻只推动最多 3 个 Future，谁先完成，谁的结果先交回来。

```rust
// Rust —— buffer_unordered：最多同时 3 个，谁先完成，谁的结果先交回来
use futures::stream::{self, StreamExt};
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let jobs = [(0, 300), (1, 100), (2, 200), (3, 50), (4, 400), (5, 150)];   // （编号，要花多少毫秒）
    let finished: Vec<usize> = stream::iter(jobs)
        .map(|(id, millis)| async move {              // 每一项换成一个 Future：睡够了交回编号
            sleep(Duration::from_millis(millis)).await;
            id
        })
        .buffer_unordered(3)                         // 同一时刻最多放进 3 个
        .collect()
        .await;
    println!("先完成的编号依次是：{finished:?}");       // 先完成的编号依次是：[1, 3, 2, 0, 5, 4]
}
```

上面这段 Rust 代码做的事：`stream::iter(jobs)` 把数组变成一条异步的传送带，叫流（stream）。它和迭代器是亲戚，只不过交出下一项之前可能要等。`.map(…)` 把每一项换成一个 `async move { … }` 代码块。这种写法叫异步代码块，前面的章没有正式讲过：花括号里的代码和 `async fn` 的函数体一样，里面可以 `.await`；区别只是它没有名字、不带参数，写在哪儿就造出一个 Future。和 `async fn` 一样，造出来的时候什么都不会发生，要等别人来推动它（第 13.1 章讲过）。

`move` 和第 13 章闭包前面的 `move` 是同一个意思：把用到的 `id` 和 `millis` 搬进去，让这个代码块自己拥有一份。`buffer_unordered(3)` 最多同时推动 3 个，谁先完成，就把谁的结果交给后面的 `.collect()`；`.collect()` 要等整条传送带走完才交得出整个 `Vec`，所以它后面也有一个 `.await`。

结果不是 `[0, 1, 2, 3, 4, 5]`，而是按完成的先后排的。两种办法怎么选：

- 要按输入的顺序拿到全部结果，代码越简单越好：用 `join_all`。
- 想完成一个就处理一个（比如随时打印进度），或者网址特别多、不想一口气造出那么多 Future：用 `buffer_unordered`。这时要像这里一样带着编号（真正的爬虫要带着网址），事后才认得出每个结果是谁的。
- 不管用哪一种，同时进行的数量都不要大。请求再多，对方的服务器和你的网速也只有那么多，开得太大只会让每个请求都变慢，还容易被封。

> 📌 **另请参阅：** [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) 讲 `async`、`.await`、`tokio::spawn` 和取消的原理，这一章的超时就建在它上面；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更详细地讲了 `reqwest` 的 `.json()`、查询参数和请求头。

---

## 练习

<details>
<summary><strong>🏋️ 练习：找出网页的标题</strong>（点击展开）</summary>

**挑战**：网页的标题写在 `<title>` 和 `</title>` 之间。照着 `find_hrefs` 的思路，写一个函数 `fn title(html: &str) -> Option<&str>`，把标题的文字找出来。

1. 网页里没有 `<title>`，或者有 `<title>` 却找不到 `</title>`，就返回 `None`。
2. 真实网页的标题两头常带着换行和空格，用 `trim()` 去掉。
3. 在 `main` 里分别用一段有标题、一段没有标题的 HTML 调用它，把结果打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 找出 <title> 和 </title> 之间的文字
fn title(html: &str) -> Option<&str> {
    let start = html.find("<title>")? + 7;                // 找不到 <title>：`?` 直接交回 None
    let end = html[start..].find("</title>")? + start;    // 从 start 往后找 </title>
    Some(html[start..end].trim())                         // 去掉两头的空白和换行
}

fn main() {
    let page = "<html><head><title>\n      Rust 编程语言\n    </title></head></html>";
    println!("{}", title(page).unwrap());                 // Rust 编程语言
    println!("{:?}", title("<p>这段文字没有标题</p>"));     // None
}
```

**关键要点**：`?` 在返回 `Option` 的函数里也能用（第 6.1 章讲过）：遇到 `None` 就立刻交回 `None`。`find` 给出的是字节位置，`<title>` 这 7 个字符都是 ASCII（英文字母、数字和常见符号，每个只占一个字节），所以算出来的位置一定落在字符的边界上，可以放心地切片。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：数一数“同时最多几个”</strong>（点击展开）</summary>

**挑战**：第 5 步的实验只能靠肉眼看“三个三个地开始”。请写一个程序，真的数出同一时刻最多有几个“下载”在进行：8 个各要 30 毫秒的假下载，用信号量限制同时最多 `limit` 个，用一个共享的计数器记下见过的最大值。

1. 计数器用 `Arc<Mutex<(usize, usize)>>`（第 13 章讲过）：`.0` 是“现在有几个在进行”，`.1` 是“见过的最大值”。
2. 拿到通行证以后，先把 `.0` 加 1，再用 `.1 = .1.max(.0)` 记下最大值（`a.max(b)` 取两个数里较大的那个）。然后先把锁还回去，再去 `sleep`。
3. 睡醒以后把 `.0` 减 1。
4. 在 `main` 里让 `limit` 依次等于 1、3、8 各跑一遍，打印实际的最大值。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 数一数：同一时刻最多有几个“下载”在进行
use futures::future::join_all;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::sleep;

async fn fake_download(semaphore: &Semaphore, running: &Arc<Mutex<(usize, usize)>>) {
    let _permit = semaphore.acquire().await.unwrap();
    let mut counts = running.lock().unwrap();
    counts.0 += 1;                                   // 现在多了一个正在进行的
    counts.1 = counts.1.max(counts.0);               // 记下见过的最大值
    drop(counts);                                    // 先把锁还回去，再去等
    sleep(Duration::from_millis(30)).await;
    running.lock().unwrap().0 -= 1;                  // 这个做完了
}

#[tokio::main]
async fn main() {
    for limit in [1, 3, 8] {
        let semaphore = Semaphore::new(limit);
        let running = Arc::new(Mutex::new((0, 0)));
        let downloads = (0..8).map(|_| fake_download(&semaphore, &running));
        join_all(downloads).await;
        let peak = running.lock().unwrap().1;
        println!("最多同时 {limit} 个 → 实际最多 {peak} 个在进行");   // 实际最多依次是 1、3、8 个在进行
    }
}
```

**关键要点**：`.1 = .1.max(.0)` 要放在“加 1”之后、“减 1”之前，记下的才是同一时刻的数量。锁在 `sleep` 之前就还回去：等着的时候还攥着钥匙，别的下载想改计数却拿不到锁，整个程序就卡住了。三遍打印的最大值正好是 1、3、8，说明信号量真的把数量卡住了。

</details>
</details>

***
