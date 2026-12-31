## 实战：并发抓取网页的小爬虫

> **你将学到什么：** 怎样用 `reqwest` 抓下一个网页、检查状态码、取出正文。怎样用 `join_all` 同时抓很多个网页，它对应 JavaScript 的 `Promise.all`。怎样用 `timeout` 定一个时限。失败了怎样重试，而且每次等得久一点。怎样用信号量（`Semaphore`）限制同时进行的请求数。不用正则表达式、只用字符串查找，从网页里找出链接。最后把它们拼成一个 `crawl` 函数，并且抓得有礼貌。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **爬虫（crawler）**：一个自己去访问网页、把内容记下来的程序。“抓取”（crawl）就是“访问一个网页，把它的内容拿回来”。
> - **HTML 和链接（link）**：网页本身是一大段带标记的文字，叫 HTML。其中可以点、点了就跳到另一个网址的东西叫链接，写成 `<a href="网址">文字</a>`。
> - **请求和响应（request / response）**：你的程序发给对方服务器的一条消息，和对方回给你的那条。`reqwest` 是 Rust 里专门发请求的 crate（第 15.1 章讲过）。
> - **状态码（status code）**：响应开头的一个三位数。`200` 表示成功，`404` 表示没有这个网页。
> - **并发（concurrency）**：同时进行好几件事。这一章里指几个请求一起发出去、一起等。
> - **`Promise.all` 和 `join_all`**：JavaScript 和 Rust 里“让好几件事同时进行、等它们全部做完”的办法。
> - **超时（timeout）**：事先定下一个时限，到了时间还没完成，就不再等它。
> - **重试（retry）**：失败以后隔一会儿再试一次。
> - **信号量（`Semaphore`）**：tokio 里的一个计数器。这一章把它当一叠通行证用：拿到通行证的请求才能进行。
> - **正则表达式（regular expression）**：一种描述“文字长什么样”的记号，常用来从一大段文字里找东西。这一章不用它。

这一章我们做一个很小的爬虫。你给它一个起始网页。它把这个网页抓下来，从里面找出同一个网站的其他网页。再把那几个也抓下来。最后它报告哪些抓到了、哪些没抓到。

网页要从别人的服务器上取回来，等的时间很长。所以爬虫得会同时发好几个请求。下面一步一步地给它装上这些本领：同时抓、超时、重试、限制数量。每一步都带你亲手敲代码。最后再说说怎样抓得有礼貌。先打个比方。

> **💡 生活比喻**
> 你替老师去图书馆查 30 份资料，每份都要等管理员找上两分钟。一份查完再递下一张单子，要等上一个小时。可要是把 30 张单子一口气全塞进窗口，管理员就得先应付你一个人，排在后面的别的读者全被卡住了。稳妥的办法是：一次最多递 3 张单子，查完一张再补一张。哪一张等得太久，就先撤回来。管理员说“这份暂时找不到”，就过一会儿再来问，而且一次比一次等得久。
>
> 对应到程序里：单子是请求，管理员是对方的服务器。“一次最多递 3 张”是信号量。“等得太久就撤回”是超时。“过一会儿再问”是重试。把几张单子一起递进窗口，靠的是 `join_all`。

***

## 第 1 步：创建项目

> **📖 名词解释**（这一节的词）
> - **crate**：Rust 的包，相当于 npm 的包。**依赖（dependency）**：你的项目要用到的别人的包。
> - **特性（feature）**：一个 crate 里可以单独打开或关上的一小块功能。用不到的关着，编译起来更快。
> - **`anyhow`**：管错误的 crate。它的 `Result` 什么错误都装得下，适合程序用（第 9 章讲过）。
> - **`futures`**：装着各种“组合 Future 的小工具”的 crate。这一章用的 `join_all` 就在里面。
> - **运行时（runtime）**：在背后推动异步代码往前走的服务台。这一章用的是 `tokio`（第 13.1 章讲过）。

这一章新建一个项目，叫 `crawler`（“爬虫”）。前面项目的东西都用不着。

**先打开终端。** 用文件资源管理器打开你放项目的那个文件夹。在地址栏输入 `powershell`，按回车。终端就开在这个文件夹里了。提示符的最后是你放项目的地方，就说明对了。提示符是终端里每次等你打字的那一串，第 2 章说过。

**再切英文输入法。** 按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。

**然后一条一条地输入下面的命令。** 每打完一条，按一下回车。等它跑完，再打下一条：

```bash
$ cargo new crawler
$ cd crawler
$ cargo add tokio --features full
$ cargo add reqwest@0.12 --no-default-features --features json,rustls-tls
$ cargo add futures
$ cargo add anyhow
```

`cargo add` 是第 8.1 章讲过的命令。它把一个 crate 写进 `Cargo.toml` 的依赖里。每一条跑完，屏幕上都有好几行英文。找到 `Adding tokio v1.55.1 to dependencies` 这样的一行就对了。版本号可能和书上不同。

这几条命令里，有三处要说明：

- `--features full`：`full` 是 tokio 的一个特性，意思是“tokio 里常用的功能全部打开”。cargo 列出来的功能里，前面带 `-` 的仍然是关着的，不用管。第 13.1 章写的 `features = ["full"]` 就是它。
- `reqwest@0.12`：指定用 0.12 这一系列的版本。不写的话，会装上更新的 0.13 版。0.13 改过功能的名字，这一章的代码只在 0.12 上试过。
- `--no-default-features` 和 `--features json,rustls-tls`：前一个先关掉 reqwest 默认打开的功能，后一个再打开两项。`rustls-tls` 负责给 `https://` 加密，没有它就访问不了 `https://` 开头的网址。`json` 是读 JSON 用的（第 15.1 章讲过），这一章用不到，先和那一章保持一致。

打完以后，用编辑器打开 `crawler` 文件夹里的 `Cargo.toml` 看一眼。`[dependencies]` 下面应该是这样：

```toml
[dependencies]
anyhow = "1.0.105"
futures = "0.3.34"
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }
tokio = { version = "1.55.1", features = ["full"] }
```

版本号可能不同。要有的是 `reqwest` 那一行里的 `default-features = false` 和 `features = ["json", "rustls-tls"]`。

再做两件事，后面一直在用：

- 编辑器里点“文件”→“打开文件夹”，选 `crawler`。再点开 `src` 里的 `main.rs`。下面说“换进 `src/main.rs`”，指的就是这个文件。
- 下面所有的 `cargo` 命令都在 `crawler` 文件夹里打。提示符的最后要是 `crawler`。不是的话，输入 `cd crawler`。

***

## 第 2 步：抓一个网页

先看 JavaScript 是怎样做的。第 15.1 章比较过 `fetch` 和 `reqwest`。这里复习一遍，再往上加东西：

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

上面这段 JavaScript 代码做的事：`async function` 定义一个异步函数 `fetchPage`。`fetch` 是 JavaScript 自带的发请求的函数。`fetch(网址)` 发出请求。`await` 的意思是“等它有结果再往下走”。结果交给 `response`（响应）。`response.ok` 在状态码表示成功时才是 `true`。不是成功，就 `throw`（抛出）一个错误。两个反引号之间是模板字符串（第 3 章讲过）。`${…}` 里的东西会被算出来填进去。没出错的话，`response.text()` 把正文当作一大段文字交出来。

Rust 的写法是这样的。它会联网，结果要等你亲手运行才看得到。

**先把输入法切成英文。** 然后把下面的代码抄进 `src/main.rs`，替换掉里面原来的内容。第一行注释可以不打。抄完按 Ctrl+S 保存：

```rust,ignore
// Rust —— 抓一个网页（函数部分）。它会联网
use anyhow::{bail, Context, Result};
use reqwest::Client;
async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send().await                 // 准备请求、发出去、等对方回应
        .context(format!("连不上 {url}"))?;                      // 断网、域名写错了：交回 Err，并附上这句说明
    if !response.status().is_success() {             // 状态码不是 2xx：对方回应了，但没有给内容
        bail!("{url} 回了状态码 {}", response.status());
    }
    let html = response.text().await.context(format!("读不完 {url} 的正文"))?;
    Ok(html)                                         // 正文：网页的 HTML，一大段文字
}
```

逐行说明。下面的行号，是把第一行注释算进去的。你没抄注释的话，行号各减 1。

- 第 2、3 行用 `use` 请来四样东西。`bail`、`Context`、`Result` 来自 `anyhow`，`Client` 来自 `reqwest`。花括号里的三个用逗号隔开，是一次请来同一个 crate 里的三样。这段为了省地方，`use` 和函数之间没有空行。
- 第 4 行是函数的签名。`async fn` 说它是异步函数，里面可以 `.await`。第 13.1 章讲过。
- `client: &Client` 是发请求用的客户端，借来用。`url: &str` 是网址，也是借来的文字。
- `-> Result<String>` 是返回类型。顺利时交回一段文字，也就是网页的 HTML。不顺利时交回一个错误。这个 `Result` 是 anyhow 的简写，第 9 章讲过。
- 第 5、6 两行是一整句。`client.get(url)` 准备一个请求。`.send().await` 发出去，等对方回应。
- `.context(…)` 是 anyhow 给错误加一句说明的办法，第 9 章讲过。连不上时，错误里带着“连不上 某网址”。最后的 `?` 把错误交给调用这个函数的人。
- 第 7、8 行检查状态码。`response.status()` 取出状态码。它打印出来是 `404 Not Found` 这个样子：三位数后面跟着一句英文。`is_success()` 问的是“状态码是 2 开头吗”。`2xx` 的意思是“2 开头的三位数”，比如 200。不是，就 `bail!`。`bail!` 等于 `return Err(…)`：造一个错误，马上从函数返回。
- 第 10 行：`response.text().await` 把正文取出来，交给 `html`。后面跟着的 `.context(…)` 和 `?`，是说读不完正文时也交回一个带说明的错误。
- 第 11 行的 `Ok(html)` 把正文装进 `Ok` 交回去。这是函数的最后一行，没写分号。这是第 4 章讲的“代码能算出一个值”。

只抄函数还不够，程序要有 `main`。把下面这段接在 `fetch_page` 的后面，中间空一行：

```rust,ignore
// Rust —— 抓一个网页（main 部分）。接在 fetch_page 的后面
#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::new();
    let html = fetch_page(&client, "https://rust-lang.org/").await?;
    println!("{}", html.len());                        // 书上运行时是 18595
    println!("{}", html.lines().next().unwrap());      // <!doctype html>
    Ok(())
}
```

上面这段 Rust 代码做的事，逐行看：

- `#[tokio::main]` 启动 tokio 这个服务台，第 13.1 章讲过。`main` 的返回类型写成 `Result<()>`，里面才能用 `?`。`()` 表示“不交回任何值”。
- `Client::new()` 造一个客户端。建一个就能反复用。
- `fetch_page(&client, …)` 里的 `&` 是把客户端借给它，不是交出去。第 7 章讲过借用。
- `html.len()` 数正文有多少字节。字节是电脑存文字的单位：一个英文字母占一个字节，一个汉字占好几个。`html.lines()` 把正文按行切开。`.next()` 取出第一行，第 12 章的迭代器讲过它。正文不会一行都没有，所以直接 `unwrap()`。

在 `crawler` 文件夹里运行 `cargo run`。第一次运行要把 tokio、reqwest 这些包都编译一遍，得等一两分钟。屏幕上先刷出许多 `Compiling` 开头的行，最后才是程序打印的两行：

```text
18595
<!doctype html>
```

这两行是书上的一次运行结果，只是示例。网页随时会变，你看到的数字多半不同。第二行应该一样。这个网站打不开的话，把网址换成 `https://example.com`。它的网页只有一行，所以第二行会打印出整个网页。

新一点的 cargo 在这一步还会提醒一句，说 `futures` 这个依赖没用上，建议删掉。别删。`futures` 到第 3 步才用得上。这条提醒不影响运行。后面几步还会轮到 `anyhow`、`reqwest` 被提醒“没用上”，同样别删。第 7 步的爬虫四个都要用，删了就编译不过。

想看看失败时是什么样，把 `main` 里的网址换成一个没有的网页，比如 `https://example.com/no-such-page`。保存，再运行。屏幕上是：

```text
Error: https://example.com/no-such-page 回了状态码 404 Not Found
```

这是程序打印的。网址后面那句话，就是 `fetch_page` 第 8 行的 `bail!` 写的。`404 Not Found` 是“没找到”。程序停下以后，cargo 还会多打一行红字，以 `error: process didn't exit successfully` 开头，结尾是 `(exit code: 1)`。第 9 章讲过退出码。

再把网址换成 `https://no-such-host.invalid/`。域名是网址里 `//` 后面、第一个斜杠前面的那一段。这里没有叫这个名字的服务器。`.invalid` 专门留出来造“肯定不存在的名字”，永远不会分给任何人。这次屏幕上是：

```text
Error: 连不上 https://no-such-host.invalid/

Caused by:
    0: error sending request for url (https://no-such-host.invalid/)
    1: client error (Connect)
    2: dns error
```

第一行是第 6 行的 `.context(…)` 加的那句说明。`Caused by:` 是“起因是”。它下面一行一行列出更深的原因。你的电脑上最后几行可能不同，也可能多一两行。最后同样以退出码 1 结束。看完把网址改回 `https://rust-lang.org/`。

***

## 第 3 步：同时抓多个网页

一个一个抓太慢。每个网页都要等，等待的时间全都加在一起。JavaScript 里让几个请求同时进行的办法是 `Promise.all`：

```js
// JavaScript —— Promise.all：几个请求同时发出，等它们全部有结果
const urls = ["https://rust-lang.org/", "https://rust-lang.org/learn", "https://no-such-host.invalid/"];
const results = await Promise.all(
  urls.map(async (url) => {
    try {
      return { url, bytes: (await fetchPage(url)).length };      // 成功：记下网址和正文的长度
    } catch (error) {
      return { url, bytes: null, problem: error.message };       // 失败：也记成一条结果
    }
  }),
);
for (const r of results) console.log(r.url, r.bytes ?? `失败：${r.problem}`);
```

上面这段 JavaScript 代码做的事：`urls` 是三个网址。最后一个的域名不存在，请求会失败。`urls.map(…)` 对每个网址调用一次后面那个 `async` 函数。三个请求立刻一起发出去了，第 13.1 章讲过。`Promise.all` 等它们全部有结果，再按原来的顺序排成一个数组，交给 `results`。它本来的规矩是“有一个失败，整体就算失败”。所以每个请求外面各包了一层 `try … catch`。`try` 的花括号里出了错，不往外报，跳到 `catch` 的花括号里去处理。于是失败也变成了一条结果。最后一行逐条打印。`??` 的意思是“左边没有值，就用右边”。

Rust 里对应的是 `futures` 这个 crate 提供的 `join_all`。给它一串 Future，它同时推动全部，等它们都完成。结果按输入的顺序装进一个 `Vec` 交回来。这一点和 `Promise.all` 一样。先不联网，用三个假下载试一试。把 `src/main.rs` 整个换成下面这样：

```rust
// Rust —— join_all：同时进行，按交出去的顺序收结果
use futures::future::join_all;
use tokio::time::sleep;
async fn fake_download(id: usize, millis: u64) -> usize {
    sleep(std::time::Duration::from_millis(millis)).await;   // 冒充一次要等 millis 毫秒的请求
    id
}
#[tokio::main]
async fn main() {
    let downloads = [fake_download(0, 300), fake_download(1, 100), fake_download(2, 200)];
    println!("{:?}", join_all(downloads).await);  // [0, 1, 2]：按交出去的顺序，不是 1、2、0
}
```

运行 `cargo run`，屏幕上是：

```text
[0, 1, 2]
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2、3 行请来两样东西。`join_all` 在 `futures` 里面的 `future` 里面。`::` 读作“里面的”，第 2 章讲过。`sleep` 是 tokio 里的“睡”。第 5 行的 `std::time::Duration` 是“一段时间”，这里写的是全名。
- 第 4 到第 7 行是 `fake_download`（假下载）。`id` 是编号，`millis` 是要等多少毫秒。它先睡一会儿，再把编号交回去。最后一行没写分号，交回去的就是 `id`。
- 第 8、9 行是启动服务台的 `#[tokio::main]` 和 `main`。
- 第 10 行把三个 Future 放进一个数组，交给 `downloads`。调用 `async fn` 只是写出一张取餐小票，这时还什么都没发生。第 13.1 章讲过。
- 第 11 行的 `join_all(downloads).await` 把三张小票一起交给服务台，等三张都好。`{:?}` 把交回来的列表原样打印出来。

0 号等 300 毫秒，1 号等 100 毫秒，2 号等 200 毫秒。所以做好的先后是 1、2、0。可打印出来是 `[0, 1, 2]`，和交出去的顺序一样。整个程序只花了大约 300 毫秒，不是三个加起来的 600 毫秒。

`join_all` 和 `Promise.all` 也有不一样的地方。它不会“整体失败”：每个 Future 各自交回各自的结果。所以 JavaScript 那段里的 `try … catch`，在 Rust 这边用不着。失败本身就装在 `Result` 的 `Err` 里，也是一条结果。真要“有一个失败就整体失败”，用同一个 crate 里的 `try_join_all`。

***

## 第 4 步：超时和重试

> **💡 生活比喻**
> 打电话给同学没人接，你不会一直举着手机等到天黑：响二十声没人接就挂了，这是超时。挂了以后也不是立刻再拨，而是先等一会儿。还是没人接，就等得更久一点才拨第三次。这是重试，而且越等越久。
>
> 对应到程序里：拨号是发请求。“响二十声就挂”是 `timeout`。“先等一会儿再拨”是 `sleep`。“越等越久”是每次把等待时间乘以 2。

第 4、5、6 步的实验都不联网。每个实验都是一个完整的小程序，互相用不着对方的代码。做法都一样：把 `src/main.rs` 整个换掉。第 2、3 步的程序以后用不着了，想留着就先另存一份。

下面的实验用一个不太靠谱的“下载”来练手。它第一次慢得要等 10 秒，第二次很快地报错，第三次才成功。把 `src/main.rs` 整个换成下面这样。这一块没有第一行注释，行号从第一行 `use` 数起：

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};
async fn flaky_download(attempt: u32) -> Result<String, String> {
    sleep(Duration::from_millis(if attempt == 1 { 10_000 } else { 20 })).await;
    if attempt == 2 { Err(String::from("服务器太忙")) } else { Ok(String::from("网页内容")) }
}
#[tokio::main]
async fn main() {
    for attempt in 1..=3 {
        println!("第 {attempt} 次：{:?}", timeout(Duration::from_millis(200), flaky_download(attempt)).await);
    }
}
```

运行 `cargo run`，屏幕上是：

```text
第 1 次：Err(Elapsed(()))
第 2 次：Ok(Err("服务器太忙"))
第 3 次：Ok(Ok("网页内容"))
```

上面这段 Rust 代码做的事，逐行看：

- 第 3 到第 6 行是 `flaky_download`。`flaky` 是“靠不住的”，`attempt` 是“第几次尝试”。第 4 行睡一会儿：`attempt == 1` 时睡 10 秒，不然只睡 20 毫秒。括号里的 `if` 也能算出一个值，第 4 章讲过。`10_000` 中间的下划线只是为了好读，就是 10000。
- 第 5 行：第二次交回一个 `Err`，里面是“服务器太忙”。别的次数交回 `Ok`。这里的 `Result<String, String>` 两边都是文字，是我们自己写的简单版，没用 anyhow。
- 第 10 行括号里的 `timeout(时长, 一个 Future)` 让一段时间和一个 Future 赛跑。时限是 200 毫秒。第 13.1 章见过它。外面的 `{:?}` 把结果原样打印出来。

`timeout` 的结果是两层 `Result` 套在一起。外层说的是“超时了没有”：没超时是 `Ok`，超时了是 `Err`。里层才是下载自己的结果。所以三种情况要分开看：

```text
Err(Elapsed(()))            超时了。Elapsed 是“时间过去了”，后面的 (()) 不用管
Ok(Err("服务器太忙"))       没超时，可是下载自己失败了
Ok(Ok("网页内容"))          没超时，下载也成功了
```

超时的那一次并没有真的等 10 秒。200 毫秒一到，`timeout` 就把里面那个 Future 丢弃了。丢弃就是取消，第 13.1 章讲过。

现在加重试。`flaky_download` 不用动。把 `main` 整个换成下面这样。它有点长，分两段抄，中间不空行：

```rust,ignore
#[tokio::main]
async fn main() {
    let mut delay_ms = 100;                           // 第一次失败后等 100 毫秒
    for attempt in 1..=4 {                            // 最多试 4 次
        let problem = match timeout(Duration::from_millis(200), flaky_download(attempt)).await {
            Ok(Ok(text)) => {                         // 没超时，下载也成功了
                println!("第 {attempt} 次成功了：{text}");
                return;                               // 成功了就结束程序
            }
            Ok(Err(problem)) => problem,              // 没超时，但下载自己失败了
            Err(_) => String::from("超时了"),          // 等到 200 毫秒就不等了
        };
```

```rust,ignore
        println!("第 {attempt} 次没成功（{problem}），{delay_ms} 毫秒后再试");
        sleep(Duration::from_millis(delay_ms)).await;   // 先等一会儿
        delay_ms *= 2;                                // 100 → 200 → 400：每次等得比上次久
    }
}
```

运行 `cargo run`，屏幕上是：

```text
第 1 次没成功（超时了），100 毫秒后再试
第 2 次没成功（服务器太忙），200 毫秒后再试
第 3 次成功了：网页内容
```

这两段合起来是新的 `main`。行号从第一段的 `#[tokio::main]` 数起：

- 第 3 行的 `delay_ms` 是失败以后要等多久，单位是毫秒。一开始是 100。`mut` 说它以后会变。
- 第 4 行的 `1..=4` 是“1 到 4，两头都算”，第 4 章讲过。最多试 4 次。
- 第 5 到第 12 行是一整句 `match`。它算出一个值，交给 `problem`（问题）。三种情况分三支写。成功的那一支打印一句，然后 `return`，整个 `main` 到这里结束。两支失败的情况，各交回一句说明。
- 第 13 行打印一句。括号里是问题，后面是等多久。
- 第 14 行的 `sleep(…).await` 真的等一会儿。
- 第 15 行的 `delay_ms *= 2` 是“`delay_ms` 乘以 2，再存回 `delay_ms`”。`*=` 和 `+=` 是同一类写法。于是 100 变 200，200 变 400。
- 第 16、17 行的两个花括号，一个结束 `for`，一个结束 `main`。

每失败一次，下一次等得更久。这种做法叫退避（backoff）。等得久一点，是给对方的服务器留出喘气的时间。

不是所有的失败都值得重试。404 这种“再试一百次也一样”的失败，再试只是白白给对方添麻烦。值得重试的是连不上、太慢、5 开头的状态码这类“过一会儿可能就好了”的失败。这一章的程序为了简单，什么失败都会试上几次。

***

## 第 5 步：别一次发太多请求

> **💡 生活比喻**
> 游乐园的过山车一次只能坐 3 个人。想玩的 8 个人都到了，入口的工作人员只放 3 个人进去，另外 5 个在栏杆里排着。有人坐完出来，排在最前面的那一个才补进去。
>
> 对应到程序里：游客是 8 个请求。3 个座位是 3 张通行证。入口放人的工作人员是 `acquire().await`。“坐完出来”是通行证被丢弃。

JavaScript 自己没有信号量。npm 上有 `p-limit` 这样的包专门做这件事。tokio 自带了一个。下面两个实验都不联网，用 `sleep` 冒充请求。

先看没有限制的样子。把 `src/main.rs` 整个换成下面这样：

```rust
// Rust —— 8 个假下载一起开始
use futures::future::join_all;
use tokio::time::sleep;
async fn fake_download(id: usize) {
    println!("开始 {id}");
    sleep(std::time::Duration::from_millis(100)).await;   // 冒充一次要花 100 毫秒的请求
    println!("完成 {id}");
}
#[tokio::main]
async fn main() {
    join_all((0..8).map(|id| fake_download(id))).await;
}
```

运行 `cargo run`，屏幕上先是 8 行“开始”，再是 8 行“完成”：

```text
开始 0
开始 1
……
开始 7
完成 0
完成 1
……
完成 7
```

上面这段 Rust 代码做的事：`fake_download` 每次打印“开始”，睡 100 毫秒，再打印“完成”。第 11 行里，`(0..8)` 是 0 到 7 八个编号，第 4 章讲过 `..`。`.map(…)` 把每个编号换成一个 `fake_download(…)` 小票，第 12 章讲过 `map`。`join_all` 把 8 张小票一起交给服务台。8 个请求同时发出去，对方的服务器就得同时应付 8 个。

再加上信号量。把 `src/main.rs` 再整个换成下面这样：

```rust
// Rust —— 信号量：8 个请求，同一时刻最多 3 个在进行
async fn fake_download(id: usize, semaphore: &tokio::sync::Semaphore) {
    let _permit = semaphore.acquire().await.unwrap();   // 拿一张通行证；没有空着的，就在这里等
    println!("开始 {id}");
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;   // 冒充一次要花 100 毫秒的请求
    println!("完成 {id}");
}
#[tokio::main]
async fn main() {
    let semaphore = tokio::sync::Semaphore::new(3);     // 一共只有 3 张通行证
    futures::future::join_all((0..8).map(|id| fake_download(id, &semaphore))).await;
}
```

运行 `cargo run`，屏幕上是：

```text
开始 0
开始 1
开始 2
完成 0
完成 1
完成 2
开始 3
开始 4
开始 5
完成 3
完成 4
完成 5
开始 6
开始 7
完成 6
完成 7
```

“开始”三行三行地冒出来，一共三轮。上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 这一段没写 `use` 行，直接写了全名。`tokio::sync::Semaphore` 读作“tokio 里面的 sync 里面的 Semaphore”。`sync` 是“同步”，管几件事怎样排队的工具都放在这里。`futures::future::join_all`、`tokio::time::sleep`、`std::time::Duration` 也是同样的读法。全名省下了四行 `use`。
- 第 2 行多了一个参数 `semaphore: &tokio::sync::Semaphore`，是借来的信号量。
- 第 3 行是拿通行证。`acquire` 是“取得”。`.await` 等到有空着的通行证才往下走。交回来的 `_permit` 就是那张通行证。`acquire` 交回的也是 `Result`，只有信号量被关掉时才会是 `Err`，所以直接 `unwrap()`。
- 第 10 行造一个信号量。`new(3)` 说它一共只有 3 张通行证。
- 第 11 行把信号量借给每一个 `fake_download`。

为什么会三轮？`join_all` 一开始就把 8 张小票都推动了一遍，8 个都想开始。可每个都停在第 3 行等通行证。只有拿到通行证的 3 个能往下走。100 毫秒后它们睡醒，函数结束。`_permit` 跟着被丢弃，通行证自动还回去。排在前面的几个才拿到通行证。信号量是公平的，先来排队的先拿到。

最容易踩的坑是第 3 行开头的 `let _permit =` 这几个字。想亲眼看，把它删掉，让这一行变成 `semaphore.acquire().await.unwrap();`。保存，运行。编译时多了一条以 `warning:` 开头的提醒，第一行是：

```text
warning: unused `SemaphorePermit` that must be used
```

`unused` 是“没用上”，`must be used` 是“必须被用上”。合起来：拿到一张通行证，却没用上。程序照样能跑，可 8 行“开始”一口气全部打印出来。因为那张通行证在这一行结束时就丢掉了，等于刚拿到手立刻还回去。

提醒的末尾还有一句 `help: use let _ = ...`，是编译器给的建议。别照做。写成 `let _ = semaphore.acquire().await.unwrap();`，提醒确实没了，程序也照跑。可 `let _ =` 等于拿到通行证就扔。限制悄悄没了，再没有任何提示。要写成 `let _permit =` 这样带名字的。名字开头的下划线，是在告诉编译器“这个变量后面不再读它，别提醒我”。可它得有名字，通行证才能攥到函数结束。看完把 `let _permit =` 加回去。

***

## 第 6 步：从网页里找出链接

网页里的链接写成 `<a href="https://…">文字</a>`。要找的就是 `href="` 和后面那个 `"` 之间的那一串。JavaScript 里做这件事一般用正则表达式，比如 `/href="([^"]+)"/g`。两条斜线之间描述“要找的文字长什么样”，括号把中间那串字符单独记住。Rust 的标准库没有正则表达式，要用得另外加一个 crate。我们不加，直接用字符串查找：按 `href="` 把整段文字切成几段，每一段都从一个链接的开头起步。

下面的实验不联网，也不需要 `tokio`。它只是普通的函数。把 `src/main.rs` 整个换成下面这样：

```rust
// Rust —— 不用正则，只用字符串查找：从网页里找出链接
fn find_hrefs(html: &str) -> Vec<&str> {
    html.split("href=\"")                                  // 按 href=" 切成几段
        .skip(1)                                           // 第一段在第一个链接之前，不是链接，扔掉
        .map(|piece| piece.split('"').next().unwrap())     // 到下一个引号为止，就是链接
        .collect()
}
fn main() {
    let html = r#"<a href="/learn">学习</a> <a href="https://blog.rust-lang.org/">博客</a>"#;
    println!("{:?}", find_hrefs(html));                    // ["/learn", "https://blog.rust-lang.org/"]
    println!("{:?}", find_hrefs("<p>一个链接都没有</p>"));  // []
}
```

运行 `cargo run`，屏幕上是：

```text
["/learn", "https://blog.rust-lang.org/"]
[]
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2 行是签名。`find_hrefs` 是“找 href”。参数 `html: &str` 是借来的一段文字。返回类型 `Vec<&str>` 是一个列表，里面每一项都是从 `html` 里借来的一段文字。第 7 章讲过借用。
- 第 3 行，`split` 像一把剪刀，每看到一个 `href="` 就剪一刀，把文字切成几段。引号里的 `\"` 是一个双引号字符。反斜杠是说“这个引号不是字符串的结尾”。
- 第 4 行，`skip(1)` 扔掉第一段。它在第一个链接之前，不是链接。
- 第 5 行，剪出来的每一段都正好从一个链接的开头起步。`piece.split('"')` 再按引号剪开，`.next()` 取第一段。引号前面的就是要的链接。单引号里的 `'"'` 也是一个双引号字符。
- 第 6 行的 `.collect()` 把这些链接收进一个 `Vec`，第 12 章讲过。
- 第 9 行的 `r#"…"#` 是一种字符串写法，里面的双引号不用加反斜杠，第 15.1 章用过。这一段写着两个链接。
- 第 10、11 行各调用一次，打印出来。第二个里一个链接都没有，交回空列表 `[]`。

找到了链接，还要挑一挑。只留同一个网站的，别的网站的不抓。还要把 `/learn` 这种写法补成完整的网址。把下面的函数抄在 `main` 的前面：

```rust,ignore
fn same_site_links(html: &str, site: &str) -> Vec<String> {
    let mut links = Vec::new();
    for href in find_hrefs(html) {
        let mut full = href.to_string();               // 已经是完整网址：先原样留下
        if href.starts_with('/') && !href.starts_with("//") {
            full = format!("{site}{}", &href[1..]);    // 站内写法 /learn → https://rust-lang.org/learn
        }
        if full.starts_with(site) { links.push(full); }   // 别的网站的、mailto: 之类的：不要
    }
    links
}
```

逐行看。行号把这个代码框的第一行算作第 1 行：

- 第 1 行是签名。`same_site_links` 是“同一个网站的链接”。`site` 是站点地址，比如 `"https://rust-lang.org/"`。交回的是一个列表，里面是完整的网址。
- 第 2 行先造一个空列表 `links`。`push` 是“放进去”，第 5 章讲过 `Vec`。
- 第 3 行对每一个找到的链接做一遍。
- 第 4 行先把链接原样复制成一份自己的 `String`，交给 `full`。等一下可能会改写它，所以有 `mut`。
- 第 5、6 行：如果它以 `/` 开头，并且不是以 `//` 开头，那是本站的网页。前面补上站点地址，改写 `full`。`&&` 是“并且”。`starts_with` 是“以……开头”。`href[1..]` 是去掉第一个字符 `/`，第 7 章讲过切片。前面的 `&` 是借来这一段，不复制。
- 第 8 行只留下以站点地址开头的。别的网站的、`mailto:` 开头的电子邮件地址，都不要。花括号里只有一句话时，可以和 `if` 写在同一行。

再把 `main` 整个换成下面这样：

```rust,ignore
fn main() {
    let html = r#"<a href="/learn">学习</a> <a href="https://blog.rust-lang.org/">博客</a> <a href="mailto:hi@rust-lang.org">邮件</a>"#;
    println!("{:?}", same_site_links(html, "https://rust-lang.org/"));   // ["https://rust-lang.org/learn"]
}
```

运行 `cargo run`，屏幕上是：

```text
["https://rust-lang.org/learn"]
```

三个链接里，`/learn` 补全以后留下来了。博客是别的网站，`mailto:` 是电子邮件，都被扔掉了。`site` 要以 `/` 结尾，比如 `"https://rust-lang.org/"`。因为补全时去掉了 `/learn` 开头的斜杠，接在 `site` 后面。`site` 自己不以 `/` 结尾，补出来的网址就少一条斜杠。

第 14.1 章讲过测试。这两个函数不用联网，正好用测试来检查。把下面这段接在 `main.rs` 的最后，中间空一行。它先检查“按顺序都找到”：

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_links_in_order() {
        let html = r#"<a href="/a">a</a><a href="/b">b</a>"#;
        assert_eq!(find_hrefs(html), ["/a", "/b"]);
    }
}
```

再在最后那个 `}` 的前面，加一个测试。它检查“只留本站的”。加完，`}` 还是把整个 `tests` 模块包在最下面：

```rust,ignore
    #[test]
    fn keeps_only_same_site_links() {
        let html = r#"<a href="/learn">学</a><a href="https://example.org/">别的网站</a>"#;
        assert_eq!(same_site_links(html, "https://rust-lang.org/"), ["https://rust-lang.org/learn"]);
    }
```

运行 `cargo test`，最后几行是：

```text
running 2 tests
test tests::finds_links_in_order ... ok
test tests::keeps_only_same_site_links ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

两个测试的名字后面都跟着 `ok`。一个检查“按顺序都找到”，一个检查“只留本站的”。

这个办法很简单，也就有照顾不到的地方：

- 它只认双引号的 `href="…"`，单引号的 `href='…'` 找不到。
- `learn` 这种不带斜杠的写法没有补全，被当成别的网站的链接扔掉了。
- 样式表和图标的地址也用 `href`，会被一起当成链接。

真正的爬虫会用专门的 HTML 解析 crate，比如 `scraper`。

***

## 第 7 步：把它们串起来

这一步写出完整的爬虫。它要联网。思路你在前面都见过：

- `fetch_once` 是第 2 步的抓法加上第 4 步的超时，只试一次。
- `fetch_page` 在它外面套上第 4 步的重试。它和第 2 步那个 `fetch_page` 名字相同、内容不同。所以要把整个文件换掉，不能两份都留着。两份都留着的话，编译器会报同一个名字定义了两次。
- `fetch_one` 拿着第 5 步的通行证去调用 `fetch_page`。
- 找链接的两个函数原样来自第 6 步。
- 新的只有 `Fetched`、`fetch_all` 和 `crawl` 三样，代码框后面会讲。

**先备份。** 第 6 步的程序以后用不着了，想留着就先另存一份。然后把 `src/main.rs` 清空。从第一行开始，一块一块地往下抄。一共 8 块，每块之间空一行。有的函数太长，一块放不下，分上下两半。下半紧接上半，中间不空行。

第 1 块是开头：请来要用的东西，再定两个常量。

```rust,ignore
// Rust —— 完整的爬虫（第 1 块，共 8 块）：开头
use anyhow::{bail, Result};
use futures::future::join_all;
use reqwest::Client;
use std::time::Duration;
use tokio::sync::Semaphore;
use tokio::time::{sleep, timeout};

const SITE: &str = "https://rust-lang.org/";     // 只抓这个网站（要以 / 结尾）
const MAX_LINKS: usize = 5;                      // 第二批最多抓几个网页：少抓一点，别给对方添麻烦
```

上面这段 Rust 代码做的事：第 2 到第 7 行是六行 `use`，每一样前面都见过。第 9、10 行是两个常量。`const` 是“常量”，定了就不变。`SITE` 是只抓这个网站。它要以 `/` 结尾，第 6 步说过原因。`MAX_LINKS` 是第二批最多抓几个网页。故意设得很小，别给对方添麻烦。`usize` 是“数个数用的非负整数”，第 3 章讲过。

第 2 块是 `fetch_once`，试一次：

```rust,ignore
// Rust —— 完整的爬虫（第 2 块，共 8 块）：试一次，5 秒内没有回应就放弃
async fn fetch_once(client: &Client, url: &str) -> Result<String> {
    let response = match timeout(Duration::from_secs(5), client.get(url).send()).await {
        Ok(Ok(response)) => response,                 // 时限之内，对方回应了
        Ok(Err(_)) => bail!("连不上对方的服务器"),
        Err(_) => bail!("太慢了，5 秒内没有回应"),
    };
    if !response.status().is_success() {              // 状态码不是 2xx：对方回应了，可是没给内容
        bail!("回了状态码 {}", response.status());
    }
    Ok(response.text().await?)                        // 交回正文
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 3 到第 7 行是第 4 步的 `match`，三种情况分三支。时限改成了 5 秒。`Duration::from_secs(5)` 是“5 秒那么长”。成功的那一支把响应交给 `response`。两支失败各 `bail!` 一句说明。
- 第 8、9 行检查状态码，和第 2 步一样。
- 第 11 行取出正文交回去。`?` 是说读不完正文就交回错误。

第 3 块是 `fetch_page`，套上重试。先抄上半段：

```rust,ignore
// Rust —— 完整的爬虫（第 3 块，共 8 块）：抓一个网页，失败了就重试。上半段
async fn fetch_page(client: &Client, url: &str) -> Result<String> {
    let mut delay_ms = 500;                           // 第一次失败后等 500 毫秒
    let mut last_problem = String::from("还没有试过");
    for attempt in 1..=4 {                            // 最多试 4 次
        match fetch_once(client, url).await {
            Ok(html) => return Ok(html),              // 成功了：马上交出去
            Err(problem) => last_problem = problem.to_string(),   // 记下这一次的问题
        }
        if attempt < 4 {                              // 第 4 次也没成，就不用再等了
```

接着抄下半段。它紧接上一块，中间不空行：

```rust,ignore
            println!("第 {attempt} 次没抓到 {url}：{last_problem}；{delay_ms} 毫秒后再试");
            sleep(Duration::from_millis(delay_ms)).await;
            delay_ms *= 2;                            // 500 → 1000 → 2000
        }
    }
    bail!("试了 4 次也没抓到 {url}：{last_problem}")
}
```

这两块合起来是 `fetch_page`。行号从上半段的第一行注释数起，一直数下来：

- 第 3、4 行的两个变量都会变，所以都有 `mut`。`delay_ms` 是失败以后等多久。`last_problem` 是“上一个问题”，记着最近一次失败的原因。一开始是“还没有试过”。
- 第 5 到第 9 行：试一次。成功了就把正文交回去，函数到此结束。失败了，把问题记进 `last_problem`。`problem.to_string()` 是把错误变成一段文字。第 9 章的 `format!("not a port: {error}")` 做过同样的事，这里用的是更短的办法。
- 第 10 行：前 3 次失败才等一等。第 4 次也失败了，就不用再等了，直接出去报告失败。
- 第 11 行打印一句。第 12 行等一会儿。第 13 行把等待时间翻倍。
- 最后的 `bail!` 要等 4 次都失败了才走到。它报告试了几次、最后一次的问题是什么。

第 4 块是 `Fetched` 和 `fetch_one`：

```rust,ignore
// Rust —— 完整的爬虫（第 4 块，共 8 块）：抓取结果，和拿着通行证去抓的那一个
struct Fetched {                                      // 一个网页的抓取结果
    url: String,
    html: Result<String>,                             // Ok(正文)，或者说明为什么失败的 Err
}
async fn fetch_one(client: &Client, url: &str, semaphore: &Semaphore) -> Fetched {
    let _permit = semaphore.acquire().await.unwrap();  // 拿到通行证才开始；函数结束时它被丢弃，通行证才还回去
    Fetched { url: url.to_string(), html: fetch_page(client, url).await }
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2 到第 5 行的 `Fetched`（抓到的）是一个结构体，第 1 章见过。它记着两样东西：网址，和抓它的结果。结果是 `Result<String>`。成功时装着正文，失败时装着说明原因的错误。这样成功了、失败了都不会丢。
- 第 6 行的 `fetch_one` 比 `fetch_page` 多了一个参数 `semaphore`。
- 第 7 行先拿通行证，再去抓。`_permit` 攥在手里，直到函数结束才被丢弃。所以整个抓取期间，通行证都被它占着。
- 第 8 行造一个 `Fetched`。`url.to_string()` 把借来的网址复制成一份自己的 `String`。这一行没写分号，交回去的就是这个结构体。

第 5 块是 `fetch_all`，同时抓一整批：

```rust,ignore
// Rust —— 完整的爬虫（第 5 块，共 8 块）：同时抓一批
async fn fetch_all(client: &Client, urls: &[String], semaphore: &Semaphore) -> Vec<Fetched> {
    let futures = urls.iter().map(|url| fetch_one(client, url, semaphore));
    join_all(futures).await                           // 同时进行，全部结束后按原来的顺序交回来
}
```

上面这段 Rust 代码做的事：参数 `urls: &[String]` 是借来的一个列表，里面是网址。切片第 7 章讲过。返回类型 `Vec<Fetched>` 是一个结果列表。第 3 行，`urls.iter()` 一个一个交出网址，第 5 章讲过。`.map(…)` 把每个网址换成一个 `fetch_one(…)` 小票。第 4 行用 `join_all` 同时抓。第 3 步说过，结果按原来的顺序回来。

第 6 块是第 6 步的两个函数。回到第 6 步，把 `find_hrefs` 和 `same_site_links` 原样抄过来，接在 `fetch_all` 的后面。一个字都不用改。

第 7 块是 `crawl`，把它们串起来。先抄上半段：

```rust,ignore
// Rust —— 完整的爬虫（第 7 块，共 8 块）：串起来。上半段
async fn crawl(client: &Client, starts: &[String], limit: usize) -> Vec<Fetched> {
    let semaphore = Semaphore::new(limit);            // 同时最多 limit 个请求
    let mut pages = fetch_all(client, starts, &semaphore).await;       // 第一批：起始网页
    let mut next = Vec::new();                                        // 第二批：第一批网页里找到的本站链接
    for page in &pages {
        if let Ok(html) = &page.html {
            next.extend(same_site_links(html, SITE));
        }
    }
```

接着抄下半段。它紧接上一块，中间不空行：

```rust,ignore
    next.sort();
    next.dedup();                                   // dedup 只去掉挨着的重复项，所以前面要先排序
    next.retain(|link| !starts.contains(link));     // 起始网页已经抓过了，不再抓
    next.truncate(MAX_LINKS);                       // 只留前几个
    pages.extend(fetch_all(client, &next, &semaphore).await);
    pages
}
```

`crawl`（爬）是整个爬虫的总调度。上面这两段 Rust 代码做的事，逐行看。行号从上半段的第一行注释数起：

- 参数 `starts` 是起始网页的列表。`limit` 是同时最多几个请求。
- 第 2 行造信号量，通行证的张数就是 `limit`。
- 第 3 行抓第一批，也就是起始网页。交回来的结果列表交给 `pages`。
- 第 4 到第 9 行，从第一批抓到的网页里收集本站的链接，放进 `next`。`if let Ok(html) = &page.html` 说的是“这个网页抓成功了，正文叫 `html`”。失败的网页没有正文，跳过。`extend` 是“把另一个列表的东西全都放进来”。
- 第 11 行的 `sort()` 是排序。
- 第 12 行的 `dedup()` 去掉挨着的重复项。所以前面要先排序，一样的才会挨着。
- 第 13 行的 `retain(…)` 只留下满足条件的。条件是“它不是起始网页”。起始网页已经抓过了，不再抓。`contains` 是“里面有吗”，`!` 是“不是”。
- 第 14 行的 `truncate(MAX_LINKS)` 只留前几个。
- 最后两行抓第二批，把结果接在 `pages` 的后面，再交回去。`pages` 这一行没写分号，交回去的就是它。

第 8 块是 `main`。先抄上半段：

```rust,ignore
// Rust —— 完整的爬虫（第 8 块，共 8 块）：main。上半段
#[tokio::main]
async fn main() -> Result<()> {
    let client = Client::builder()
        .user_agent("crawler/0.1 (a school project; contact: you@example.com)")   // 说明我是谁
        .build()?;
    let starts = vec![String::from(SITE)];                                   // 起始网页只有一个
    let pages = crawl(&client, &starts, 3).await;                            // 同时最多 3 个请求
```

接着抄下半段。它紧接上一块，中间不空行：

```rust,ignore
    for page in &pages {
        match &page.html {
            Ok(html) => println!("{} → {} 个字节", page.url, html.len()),       // 抓到了：网址和正文的长度
            Err(problem) => println!("{} → 失败：{problem}", page.url),          // 没抓到：网址和原因
        }
    }
    Ok(())
}
```

上面这两段 Rust 代码做的事，逐行看。行号从上半段的第一行注释数起：

- 第 4 到第 6 行造客户端。`Client::builder()` 是另一种造客户端的办法。它先交回一个 `builder`（建造者）。你一样一样地设置它，最后 `.build()` 把客户端造出来。`user_agent(…)` 是设置“我是谁”，下一小节细说。
- 第 7 行的 `vec![…]` 造一个列表，第 5 章讲过。里面只有起始网页。
- 第 8 行调用 `crawl`。`3` 是同时最多 3 个请求。
- 第 9 到第 14 行的 `for` 循环把每个结果打印成一行。`match &page.html` 分成功、失败两种情况。成功的打印网址和正文有多少字节，失败的打印网址和原因。

抄完以后，`src/main.rs` 从上到下应该是这样：开头、`fetch_once`、`fetch_page`、`Fetched`、`fetch_one`、`fetch_all`。再往下是 `find_hrefs`、`same_site_links`、`crawl`、`main`。按 Ctrl+S 保存。

运行之前先做一件事：把 `main` 里的 `you@example.com` 换成能联系到你的邮箱。不方便写邮箱，就把引号里删到只剩 `"crawler/0.1"`。原因下一小节说。然后在 `crawler` 文件夹里运行 `cargo run`。屏幕上先是 cargo 的几行，然后是程序打印的 6 行。下面是书上的一次运行结果，只是示例。网页随时会变，你的数字多半不同：

```text
https://rust-lang.org/ → 18595 个字节
https://rust-lang.org/community → 17557 个字节
https://rust-lang.org/funding → 38566 个字节
……
```

框里的“……”是省掉的后三行。它们是 `governance`、`learn` 和 `learn/get-started`，各带着自己的字节数。第一行是起始网页。后面 5 行是第二批：从起始网页里找到的本站链接，排好序、去掉重复，只留前 5 个。一共 6 个网页。

想看重试的样子，把 `String::from(SITE)` 里的 `SITE` 换成 `"https://no-such-host.invalid/"`。保存，运行。屏幕上是：

```text
第 1 次没抓到 https://no-such-host.invalid/：连不上对方的服务器；500 毫秒后再试
第 2 次没抓到 https://no-such-host.invalid/：连不上对方的服务器；1000 毫秒后再试
第 3 次没抓到 https://no-such-host.invalid/：连不上对方的服务器；2000 毫秒后再试
https://no-such-host.invalid/ → 失败：试了 4 次也没抓到 https://no-such-host.invalid/：连不上对方的服务器
```

前三行是第 4 步的重试在干活，等待时间一次比一次长。最后一行是报告的结果。看完把它换回 `SITE`。起始网页换成一个没有的网页（回 404）也一样会重试三次。第 4 步说过，这个程序分不清失败的种类。

最后把完整的爬虫另存一份。后面几节要往 `src/main.rs` 里换别的代码，做完再贴回来。

### 抓得有礼貌

你写的爬虫每发一个请求，对方的服务器就要忙一下。只抓几个网页不算什么。可要是请求又多又急，就可能拖慢别人的网站。人家也常常会直接把你的程序封掉。所以写爬虫有几条大家都该守的规矩。

**先看 robots.txt。** 很多网站在自己的根目录放了一个叫 `robots.txt` 的文件，告诉爬虫哪些地方不要抓。比如 `https://blog.rust-lang.org/robots.txt`，书上写到这里时它有三行。你打开时可能多出一行 `Sitemap:`，那是网站地图的地址，和这里无关。`User-agent: *` 是“对没有被单独点名的爬虫说”。`Disallow:` 后面什么都没写，是什么都不禁止。`Allow: /` 是全部允许。要是写着 `Disallow: /releases`，意思就是不要抓以 `/releases` 开头的网址。

网站没有这个文件（回 404）时，按规矩可以抓。取这个文件时服务器出了错（状态码 5 开头），或者根本连不上，就要当作全都不许抓。这一章的爬虫没有替你做这一步。所以运行它之前，先自己在浏览器里打开对方的 `robots.txt` 看一眼。很多网站没有这个文件，打开是 404。

**别抓太快。** 同时进行的请求要少，这一章是 3 个。只抓你真正需要的网页，`MAX_LINKS` 不要设得很大。要抓得多，还得在两次请求之间加上停顿。

**说明你是谁。** 浏览器发的每个请求都带着一个叫 User-Agent 的请求头。请求头是随请求一起发出去的附加信息，里面写着它自己的名字。0.12 版的 reqwest 默认不替你写这一项，别的版本不保证。所以上面的 `main` 用 `Client::builder().user_agent(…)` 自己加上。写程序的名字、版本，最好再写一个能联系到你的邮箱。不方便写邮箱，只写名字和版本也行。示例里的邮箱记得换成你自己的，或者删掉。

请求头的值里只能用英文的字母、数字、标点和空格。想亲眼看看写了中文会怎样，把 `user_agent` 括号里的内容改成带中文的，比如 `"crawler/0.1（学生作业）"`。保存，运行。屏幕上是：

```text
Error: builder error

Caused by:
    failed to parse header value
```

`build()` 发现请求头不合法，交回一个错误。`main` 里的 `?` 接到它，程序就带着错误结束了。`failed to parse header value` 是“请求头的值读不懂”。看完改回英文。

***

## 深入一点：另一种同时抓几个的办法（选读）

读不懂可以先跳过，不影响后面的内容。

`join_all` 加信号量，不是限制同时数量的唯一办法。`futures` 这个 crate 里还有一个 `buffer_unordered`，思路正好相反。

> **💡 生活比喻**
> 食堂有两个打饭窗口。左边窗口前，所有人都排在大厅里，保安一次放 3 个人进去打饭。打完的人回到自己原来的位置站好，最后大家按来的顺序一列一列走出来。右边窗口的大厅里最多只留 3 个人，谁先打好谁先走出来，外面的队伍再补一个进去。
>
> 对应到程序里：左边是 `join_all` 加信号量，所有 Future 一开始就都创建好，结果按输入的顺序交回来。右边是 `buffer_unordered`，同一时刻只推动最多 3 个 Future，谁先完成，谁的结果先交回来。

把 `src/main.rs` 整个换成下面这样：

```rust
// Rust —— buffer_unordered：最多同时 3 个，谁先完成，谁的结果先交回来
use futures::stream::{self, StreamExt};
use std::time::Duration;
use tokio::time::sleep;
#[tokio::main]
async fn main() {
    let jobs = [(0, 300), (1, 100), (2, 200), (3, 50), (4, 400), (5, 150)];   // （编号，要花多少毫秒）
    let finished: Vec<usize> = stream::iter(jobs)
        .map(|(id, millis)| async move { sleep(Duration::from_millis(millis)).await; id })
        .buffer_unordered(3).collect().await;
    println!("先完成的编号依次是：{finished:?}");       // 先完成的编号依次是：[1, 3, 2, 0, 5, 4]
}
```

运行 `cargo run`，屏幕上是：

```text
先完成的编号依次是：[1, 3, 2, 0, 5, 4]
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算进去：

- 第 2、3、4 行请来三样东西。`stream` 是“流”，`StreamExt` 是流上的各种方法。
- 第 7 行的 `jobs` 是 6 项工作。每一项是“编号，要花多少毫秒”。
- 第 8 行的 `stream::iter(jobs)` 把数组变成一条异步的传送带，叫流。它和迭代器是亲戚，只不过交出下一项之前可能要等。
- 第 9 行的 `.map(…)` 把每一项换成一个 `async move { … }` 代码块。这种写法叫异步代码块，前面的章没有正式讲过。花括号里的代码和 `async fn` 的函数体一样，里面可以 `.await`。区别只是它没有名字、不带参数，写在哪儿就造出一个 Future。
- `move` 和第 13 章闭包前面的 `move` 是同一个意思。它把用到的 `id` 和 `millis` 搬进去，让这个代码块自己拥有一份。
- 第 10 行连着两步。`buffer_unordered(3)` 最多同时推动 3 个。谁先完成，就把谁的结果交给后面的 `.collect()`。`.collect()` 要等整条传送带走完才交得出整个 `Vec`，所以它后面有一个 `.await`。

结果不是 `[0, 1, 2, 3, 4, 5]`，而是按完成的先后排的。一开始推动的是 0、1、2 号。1 号只要 100 毫秒，最先完成。它一出来，3 号补进去。3 号只要 50 毫秒，第二个完成。2 号等满 200 毫秒，第三个完成。这时 0 号还没到 300 毫秒，所以 2 排在 0 前面。

两种办法怎么选：

- 要按输入的顺序拿到全部结果，代码越简单越好：用 `join_all`。
- 想完成一个就处理一个，比如随时打印进度：用 `buffer_unordered`。网址特别多、不想一口气造出那么多 Future，也用它。这时要像这里一样带着编号。真正的爬虫要带着网址，事后才认得出每个结果是谁的。
- 不管用哪一种，同时进行的数量都不要大。请求再多，对方的服务器和你的网速也只有那么多。开得太大只会让每个请求都变慢，还容易被封。

***

## 进阶：这一章常见的两个错误

这一章的代码长，报错看起来也比前面几章吓人。跑不起来的时候，先对照下面两个。

下面的命令都在 `crawler` 文件夹里打。两段都是写错的代码，看它错在哪就行。想亲眼看报错，把写错的那段换进 `crawler` 的 `src/main.rs`，运行一次 `cargo run`，看报错。看完把它换下来，换成同一题里“改完是这样”的那块，再运行一次，确认编译通过。然后换下一段。第一行中文注释可以不打。不打的话，报错里的行号各减 1。

每段末尾都有一行 `fn main() {}`。它里面什么都没有，只是为了让程序有个入口。它们报的错都和 `main` 无关。

### 错误一：`send()` 后面少了 `.await`

Future 是“懒”的。光调用 `send()` 只是造出一张取餐小票，没人去推动它。第 13.1 章讲过。下面这段编译不过：

```rust,ignore
// Rust —— ❌ send() 后面少了 .await，编译不过
use anyhow::Result;
use reqwest::Client;

async fn status_of(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send();                // ❌ 只造出了一个 Future，请求还没发出去
    Ok(format!("{}", response.status()))                  // ❌
}
fn main() {}
```

`status_of` 是“查出状态码”。编译器报的错很长，只留下最重要的几行：

```text
error[E0599]: no method named `status` found for opaque type `impl Future<Output = Result<Response, reqwest::Error>>` in the current scope
 --> src/main.rs:7:31
  |
7 |     Ok(format!("{}", response.status()))                  // ❌
  |                               ^^^^^^ method not found in `impl Future<Output = Result<Response, reqwest::Error>>`
```

按三处来看。看报错的办法第 2 章说过，只看 `error:` 那一行、`-->` 那一行和箭头：

- **结论**（第一行）：`no method named status found` 是“找不到叫 status 的方法”。`opaque type` 是“一种里面细节先不给你看的类型”。中间那一长串 `impl Future<Output = …>` 是编译器在说 `response` 的类型。它是一个 Future，将来会交出响应或者错误。
- **地点**（第二行）：`src/main.rs:7:31`，第 7 行、第 31 个字符。Windows 上这里可能写成 `src\main.rs`，斜杠的方向不同，是同一个文件。数的时候，空格也算。第 7 行正是 `response.status()` 那一行。
- **箭头**（最后两行）：`^^^^^^` 指着 `status`。后面那句还是“这个方法找不到”。
- **为什么错**：`response` 现在是一个 Future，上面当然没有 `status`。请求根本没发出去。
- **怎么改**：在 `send()` 后面补上 `.await?`。这里要补的是两样东西，少一样都不行。`.await` 等对方回应，`?` 在连不上的时候把错误交出去。第 2 步的 `fetch_page` 也是这样写的。改完是这样：

```rust
// Rust —— ✅ send() 后面补上 .await 和 ?
use anyhow::Result;
use reqwest::Client;

async fn status_of(client: &Client, url: &str) -> Result<String> {
    let response = client.get(url).send().await?;      // .await 等对方回应，? 把错误交出去
    Ok(format!("{}", response.status()))
}
fn main() {}
```

上面这段 Rust 代码做的事：和错的那段比，只改了第 6 行。行号把第一行注释算进去。运行 `cargo run`，编译通过。这个 `main` 是空的，什么也不打印，程序马上就结束。

只补 `.await`、漏了 `?` 的话，`response` 是一个 `Result`，装着“响应或者错误”。上面也没有 `status`。报错还是 `E0599`。只是 `status` 找不到的那种类型，从 Future 换成了 `Result<T, E>`。

### 错误二：用了 `?`，函数却没有写成返回 `Result`

`?` 的意思是“出了错，就把错误交给调用我的人”。所以用它的人自己得交回 `Result`。下面这个函数忘了这一点：

```rust,ignore
// Rust —— ❌ show_status 里用了 ?，返回类型里却没有 Result，编译不过
use reqwest::Client;

async fn show_status(client: &Client, url: &str) {
    let response = client.get(url).send().await?;      // ❌
    println!("{}", response.status());
}
fn main() {}
```

`show_status` 是“显示状态码”。编译器报的错是这样的。中间省掉了两行，下面会说：

```text
error[E0277]: the `?` operator can only be used in an async function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:5:48
  |
4 |   async fn show_status(client: &Client, url: &str) {
  |  __________________________________________________-
5 | |     let response = client.get(url).send().await?;      // ❌
  | |                                                ^ cannot use the `?` operator in an async function that returns `()`
  | |_- this function should return `Result` or `Option` to accept `?`
```

屏幕上，`^` 那一行和最后一行之间还有两行，是函数里的第 6、7 行代码。书里省掉了。按三处来看：

- **结论**（第一行）：`?` 只能用在返回 `Result` 或 `Option` 的异步函数里。`can only be used in` 是“只能用在”。括号里那串 `FromResidual` 先不用管。
- **地点**（第二行）：`src/main.rs:5:48`，第 5 行、第 48 个字符。正是 `?` 这个符号。
- **两种记号**：这次有两种记号。`^` 指着 `?`，旁边的话是说“不能在一个返回 `()` 的异步函数里用 `?`”。紧挨在签名那一行下面的一排短横线，指着函数签名。最后一行的 `-` 指着函数的结尾。旁边的话是说：要用 `?`，这个函数就得返回 `Result` 或 `Option`。
- **为什么错**：`show_status` 的签名里没有写返回类型。没写就是 `()`，什么都不交回。出了错，`?` 不知道把错误交给谁。
- **怎么改**：改三处。把函数签名那一行改成 `async fn show_status(client: &Client, url: &str) -> Result<()> {`。在 `println!` 后面加一行 `Ok(())`。再到文件开头补上 `use anyhow::Result;`。改完是这样：

```rust
// Rust —— ✅ 返回类型改成 Result<()>，最后交回 Ok(())，开头补上 use anyhow::Result;
use anyhow::Result;
use reqwest::Client;

async fn show_status(client: &Client, url: &str) -> Result<()> {
    let response = client.get(url).send().await?;
    println!("{}", response.status());
    Ok(())
}
fn main() {}
```

上面这段 Rust 代码做的事：和错的那段比，改了三处。行号把第一行注释算进去。第 2 行是新加的。第 5 行的末尾多了 `-> Result<()>`。第 8 行是新加的。不打第一行注释的话，这三个行号各减 1。运行 `cargo run`，编译通过，什么也不打印。

第三处不能漏。这里的 `Result<()>` 是 anyhow 的简写，第 9 章讲过。不补那一行 `use`，编译器会接着报 `error[E0107]: enum takes 2 generic arguments but 1 generic argument was supplied`。意思是“这个 `Result` 要写两个类型参数，你只写了一个”。它说的是标准库自己的 `Result`，不是 anyhow 的。

两段都试完，把第 7 步的完整爬虫贴回 `src/main.rs`。

***

## 练习

照着书把项目做出来，是第一遍。真正学会它要靠第二遍：自己动手改一改。下面两道题，由易到难。每道题只给骨架和提示，答案折叠在后面。先自己填，填不出来再看。

动手之前记住四件事：

- **先回到项目。** 提示符的最后要是 `crawler`，不是的话先 `cd crawler`。编辑器里开的也该是 `crawler` 的 `src/main.rs`。
- **爬虫先放着。** 两道题都不联网，会把 `src/main.rs` 整个换掉。做完把第 7 步的爬虫贴回来。
- **空位怎么填。** `/*  */` 平时是注释的写法，这里当成留给你的空位。把 `/*`、`*/` 连同中间的空格整个删掉。把代码写在原来的地方。
- **中文注释可以不打。** 不打第一行注释的话，下面说的行号各减 1。

<details>
<summary><strong>🏋️ 练习一：找出网页的标题</strong>（点击展开）</summary>

**要做成什么样**：网页的标题写在 `<title>` 和 `</title>` 之间。照着 `find_hrefs` 的思路，写一个函数 `fn title(html: &str) -> Option<&str>`，把标题的文字找出来。

**第 1 步**：把 `src/main.rs` 换成下面的骨架。把三处 `/*  */` 换成真正的代码：

```rust,ignore
// Rust —— 骨架：找出 <title> 和 </title> 之间的文字
fn title(html: &str) -> Option<&str> {
    /* (1) */                      // 找到 "<title>" 的位置，加上它的 7 个字符，交给 start
    /* (2) */                      // 从 start 往后找 "</title>"，位置交给 end
    /* (3) */                      // 交回 html 的 start 到 end 这一段，去掉两头的空白
}
fn main() {
    let page = "<html><head><title>\n      Rust 编程语言\n    </title></head></html>";
    println!("{}", title(page).unwrap());
    println!("{:?}", title("<p>这段文字没有标题</p>"));
}
```

**第 2 步**：先认识几样东西，一样一条：

- 返回类型 `Option<&str>`：找到了是一段借来的文字，找不到是 `None`，第 6 章讲过。
- `html.find("<title>")` 是在 `html` 里找这一小段文字。第 3 章见过 `email.find('@')`。找到时交回的是位置，从 0 数起，按字节算。找不到是 `None`。
- `?` 在返回 `Option` 的函数里也能用，第 6.1 章讲过：碰到 `None`，就立刻交回 `None`。
- 第 8 行里的 `\n` 是“换行”字符。所以 `page` 的标题两头带着空格和换行。

**第 3 步**：提示，分三处：

- (1) 写 `let start = html.find("<title>")? + 7;`。`"<title>"` 正好 7 个字符，所以位置要加 7，才是标题开始的地方。
- (2) 写 `let end = html[start..].find("</title>")? + start;`。和 (1) 比有两处不同。`find` 前面不是 `html`，是 `html[start..]`，也就是从 `start` 往后的那一段，第 7 章讲过切片。找到的位置是从 `start` 数起的，所以最后要 `+ start`。
- (3) 这一处自己写，写完对照参考答案。想想第 6 章：找到了要用 `Some(…)` 包起来。括号里是 `html` 的 `start` 到 `end` 这一段。后面接 `.trim()`，第 3 章讲过，去掉两头的空白。

**第 4 步**：运行 `cargo run`。应该打印两行：

```text
Rust 编程语言
None
```

**再想一想**：第二行为什么是 `None`？先想一想，答案在参考答案里。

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

上面这段 Rust 代码做的事：第 2 行找 `<title>`，位置加 7，是标题开始的地方。第 3 行从那里往后找 `</title>`，是标题结束的地方。第 4 行取出中间的一段，去掉两头的空白，包进 `Some(…)` 交回去。

**再想一想**的答案：第二段文字里找不到 `<title>`，`find` 交回 `None`。`?` 看到了，就把 `None` 交给 `main`。`{:?}` 把它打印成 `None`。

**关键要点**：`?` 在返回 `Option` 的函数里也能用：遇到 `None` 就立刻交回 `None`。`find` 给出的是字节位置。`<title>` 这 7 个字符都是 ASCII，也就是英文字母、数字和常见符号，每个只占一个字节。所以算出来的位置一定落在一个字符的开头，可以放心地切片。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：数一数“同时最多几个”</strong>（点击展开）</summary>

**要做成什么样**：第 5 步的实验只能靠肉眼看“三个三个地开始”。请写一个程序，真的数出同一时刻最多有几个“下载”在进行。8 个各要 30 毫秒的假下载，用信号量限制同时最多 `limit` 个。用一个共用的计数器记下见过的最大值。

**第 1 步**：把 `src/main.rs` 换成下面的骨架第一段。这是会数数的假下载。把三处 `/*  */` 换成真正的代码。行号把第一行 `use` 算作第 1 行：

```rust,ignore
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::{sync::Semaphore, time::sleep};
async fn fake_download(semaphore: &Semaphore, running: &Arc<Mutex<(usize, usize)>>) {
    /* (1) */                           // 拿一张通行证，自己保管到函数结束
    let mut counts = running.lock().unwrap();   // 拿钥匙进房间，手里的是守卫 counts
    counts.0 += 1;                      // 现在多了一个正在进行的
    /* (2) */                           // 记下见过的最大值；再写 drop(counts); 把锁还回去
    sleep(Duration::from_millis(30)).await;
    /* (3) */                           // 这个做完了：正在进行的少了一个
}
```

**第 2 步**：先认识几样东西，一样一条：

- 计数器是 `Arc<Mutex<(usize, usize)>>`，第 13 章讲过的写法。`Arc` 让 8 个下载共用同一个计数器。`Mutex` 是一间一次只能进一个人的房间。
- 房间里放着一个元组，第 3 章讲过：两个数。`.0` 是“现在有几个在进行”，`.1` 是“见过的最大值”。
- 第 6 行的 `running.lock().unwrap()` 是拿钥匙进房间。交回来的 `counts` 叫守卫，第 13 章讲过。拿着它，才能改里面的数。
- `drop(counts)` 是主动把守卫丢掉。`drop(…)` 是“现在就丢弃括号里的变量”，第 7.1 章讲过。守卫一丢，钥匙就还回去了。
- `a.max(b)` 取两个数里较大的那个。

**第 3 步**：把骨架第二段接在第一段后面，中间空一行。把一处 `/*  */` 换成真正的代码：

```rust,ignore
// Rust —— 骨架第二段：让 limit 依次是 1、3、8，各跑一遍
use futures::future::join_all;
#[tokio::main]
async fn main() {
    for limit in [1, 3, 8] {
        let semaphore = Semaphore::new(limit);
        let running = Arc::new(Mutex::new((0, 0)));   // 两个数都从 0 开始
        join_all((0..8).map(|_| fake_download(&semaphore, &running))).await;
        /* (4) */                          // 先把 running 里的 .1 交给 peak，再打印一行
    }
}
```

第二段开头有一行 `use`。`use` 写在文件中间也行，不用都挤在最上面。

**第 4 步**：提示，分四处：

- (1) 第 5 步的那一行原样照抄：`let _permit = semaphore.acquire().await.unwrap();`。变量名要带下划线，原因第 5 步说过。
- (2) 写两行。第一行 `counts.1 = counts.1.max(counts.0);`。第二行 `drop(counts);`。想一想：为什么要先“加 1”再记最大值？
- (3) 这一处自己写，写完对照参考答案。想想第 7 行是怎样把 `.0` 加 1 的，反过来写就是减 1。可 `counts` 已经丢掉了，要重新拿钥匙：从 `running.lock().unwrap()` 开始。
- (4) 写两行。第一行 `let peak = running.lock().unwrap().1;`，`peak` 是“顶峰”。第二行照第 5 步的样子写一个 `println!`，把 `limit` 和 `peak` 打印出来。

**第 5 步**：运行 `cargo run`。应该打印三行。文字是你自己写的，数字应该一样：

```text
最多同时 1 个 → 实际最多 1 个在进行
最多同时 3 个 → 实际最多 3 个在进行
最多同时 8 个 → 实际最多 8 个在进行
```

**再想一想**：把 (2) 里的 `drop(counts);` 那一行删掉，程序会怎样？先猜，再试。试的时候可能会卡住，要按 Ctrl+C（同时按 Ctrl 键和 C 键）才能停下来。

<details>
<summary>🔑 参考答案</summary>

第一段填好是这样：

```rust
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::{sync::Semaphore, time::sleep};
async fn fake_download(semaphore: &Semaphore, running: &Arc<Mutex<(usize, usize)>>) {
    let _permit = semaphore.acquire().await.unwrap();
    let mut counts = running.lock().unwrap();
    counts.0 += 1;                                   // 现在多了一个正在进行的
    counts.1 = counts.1.max(counts.0);               // 记下见过的最大值
    drop(counts);                                    // 先把锁还回去，再去等
    sleep(Duration::from_millis(30)).await;
    running.lock().unwrap().0 -= 1;                  // 这个做完了
}
```

第二段填好是这样：

```rust,ignore
// Rust —— 答案第二段：接在第一段后面，中间空一行
use futures::future::join_all;
#[tokio::main]
async fn main() {
    for limit in [1, 3, 8] {
        let semaphore = Semaphore::new(limit);
        let running = Arc::new(Mutex::new((0, 0)));
        join_all((0..8).map(|_| fake_download(&semaphore, &running))).await;
        let peak = running.lock().unwrap().1;                    // peak 是“顶峰”：见过的最大值
        println!("最多同时 {limit} 个 → 实际最多 {peak} 个在进行");
    }
}
```

上面两段 Rust 代码做的事：拿到通行证，进房间，把“正在进行的”加 1，再看一眼最大值。然后马上出来、还钥匙，再去等 30 毫秒。等完重新进房间，把“正在进行的”减 1。`main` 里三遍的信号量分别是 1、3、8 张通行证。每遍做完，打印见过的最大值。

**再想一想**的答案：程序卡住了，一行也不打印。每个下载都攥着钥匙去睡。别人想改计数，却拿不到锁。自己睡醒了想再进房间，也进不去。钥匙还在自己手里，最后一行又要拿一次钥匙。所以锁要在 `sleep` 之前就还回去。

**关键要点**：记最大值那一行，要放在“加 1”之后、“减 1”之前。这样记下的才是同一时刻的数量。锁在 `sleep` 之前就还回去。三遍打印的最大值正好是 1、3、8，说明信号量真的把数量卡住了。

</details>
</details>

做完两道题，把第 7 步的爬虫贴回 `src/main.rs`。到这儿，你已经会同时发请求、给它们定时限、失败了重试，还会给它们排队。以后要抓别的东西，还是这同样的几步。

> 📌 **另请参阅：** [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) 讲 `async`、`.await`、`tokio::spawn` 和取消的原理，这一章的超时就建在它上面；[第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) 更详细地讲了 `reqwest` 的 `.json()`、查询参数和请求头。

***
