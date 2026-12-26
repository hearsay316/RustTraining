## 逐步采用的策略

> **你将学到什么：** Rust 可以放进 JavaScript 项目的四个位置——一个命令行工具、一个 WebAssembly 模块、一个后端服务、一个原生扩展（native addon）；怎样挑出一个边界清楚的第一小块，并把它和调用它的 JavaScript 代码连起来；怎样让新旧两份代码并排运行；什么时候不该迁移。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Rust 和 JavaScript**：两种编程语言。Rust 的代码要先编译成能直接运行的程序，运行之前编译器会把代码检查一遍；JavaScript 的代码由浏览器或者 Node.js（在电脑上直接运行 JavaScript 的程序，不用打开浏览器）一边读一边运行。
> - **编译和构建（compile / build）**：编译是把人写的代码翻译成计算机能直接运行的指令；构建是把一个项目变成能用的程序或包的整个过程，编译是其中最主要的一步。
> - **迁移（migrate）**：把一段代码从一种语言改写成另一种语言。对这本书来说，就是把 JavaScript 代码改写成 Rust 代码。
> - **逐步采用（incremental adoption）**：不一口气重写整个项目，一次只换一小块；换好一块、确认它可靠，再换下一块。
> - **代码库（code base）**：一个项目的全部源代码。“JavaScript 代码库”就是这个项目里所有的 JavaScript 代码。
> - **命令行工具**：在命令行（不打开窗口，只靠输入文字来操作电脑的方式）里敲一个名字就能运行的小程序，比如 `node`。
> - **模块（module）**：一段打好包、可以让别处导入来用的代码。
> - **WebAssembly**：浏览器和 Node.js 都能运行的一种“编译好的程序”的格式。Rust 代码可以编译成它，这样网页里和 Node.js 里都能调用 Rust 写的函数（第 14 章）。
> - **后端服务（backend service）**：在服务器上运行、专门接收请求再返回数据的程序，比如网站背后处理“登录”“下单”的那一部分。
> - **原生扩展（native addon）**：用 Rust 这样的语言编译出来的机器码模块。Node.js 能把它直接装进自己的进程（process，一个正在运行的程序）里，像调用普通函数一样调用它。
> - **调用（call）**：使用一个函数。调用者把数据交给函数，函数把结果交回来。
> - **边界（boundary）**：两段代码之间交接的地方：规定好这边交出什么、那边交回什么。边界以内各自怎么写，两边互不干涉。
> - **并排运行（side by side）**：让旧代码和新代码同时存在，喂给它们同样的输入，比较结果是不是一样。

没有人会把一个正在运行的应用一口气重写一遍。Rust 进入一个 JavaScript 项目，是一小块一小块进来的：你挑一个边界清楚的小部分，用 Rust 把它写出来；在新代码证明自己可靠之前，旧代码先留着；然后让新旧两边隔着那条边界对话。这一章讲的就是这件事里要做的各种决定。

先打个比方。

> **💡 生活比喻**
> 一家还在营业的餐馆想换一间新厨房，总不能关门几个月等新厨房盖好。常见的做法是：先挑一道菜，比如一道汤，放到新厨房里试做；试做期间，老厨房照常出这道汤；等两边做出来的汤味道一样了，才把这道汤正式交给新厨房。别的菜以后再说。
>
> 对应到程序里：还在营业的餐馆是一直在运行的 JavaScript 项目；老厨房是现有的 JavaScript 代码；新厨房是 Rust 代码；那道汤是挑出来的第一小块；“两边的汤味道一样”就是新旧两份代码给出相同的结果。

## Rust 适合放在哪里

> **📖 名词解释**（这一节的词）
> - **脚本（script）**：为了完成某件小事而写的一段程序，通常不长。
> - **JSON**：一种把数据写成文字的通用格式，长这样：`{"name": "Ada", "id": 1}`。花括号里是“键：值”一对一对的。
> - **标准输入和标准输出（standard input / output）**：程序和外界交换文字的两条默认通道。标准输入是程序默认读取的地方（键盘敲进去的文字，或者别的程序传来的文字）；标准输出是程序默认写出的地方（屏幕，或者传给别的程序）。
> - **CI（持续集成）**：每次有人提交代码，就让机器自动把代码编译一遍、跑一遍测试、做一遍检查的流程。
> - **可执行文件（executable）**：能直接运行程序的文件。在 Windows 上，它的文件名以 `.exe` 结尾。
> - **npm 包和 `npx`**：npm 包是用 npm 安装的一套代码或工具（第 8.1 章讲过）；`npx` 是 npm 自带的一条命令，不用先安装，就能直接运行某个 npm 包里的工具。
> - **CPU**：计算机里负责计算的那块芯片。说一段代码“主要耗 CPU”，意思是时间都花在计算本身上，而不是花在等网络、等硬盘上。
> - **打包工具（bundler）**：把项目里的许多文件（你写的代码、用到的包、图片等）整理、合并成浏览器能直接加载的几个文件的工具。webpack 和 Vite 都是 JavaScript 项目里常用的打包工具。
> - **axum**：Rust 的一个 Web 框架，也就是用来写后端服务的一套工具库。
> - **HTTP**：浏览器（或者 Node.js）和服务器之间说话的规矩：一方发出“请求”，另一方回一个“应答”。
> - **`fetch`**：JavaScript 里发送 HTTP 请求的函数，可以想成“向一个地址要东西，然后等它回话”。
> - **路由（route）**：后端服务里的一个入口，比如“`/login` 这个地址的请求归这段代码处理”。一个后端服务有很多条路由。
> - **反向代理（reverse proxy）**：挡在服务器前面的“传达室”：它看着每个请求的地址，决定把这个请求转给后面的哪一个服务。
> - **进程（process）**：计算机里一个正在运行的程序。一个进程有自己的一块内存，别的进程不能随便进来动它。
> - **`napi-rs`**：一组工具，用来把 Rust 函数做成 Node.js 的原生扩展。

Rust 可以放进 JavaScript 项目的四个位置，每个位置的边界都不一样。

- **一个命令行工具，或者一个构建工具。** 一个自己有独立任务的程序：准备数据的脚本、CI 里的一项检查、给团队用的小工具。它像任何 Node 脚本一样，读文件或者读标准输入，往标准输出写东西，而且没有别的代码依赖它内部是怎么写的——所以这是最安全的起点。`cargo build --release` 生成一个可执行文件（`--release` 的意思是“做发布构建”，也就是 release build：多花点时间优化，让程序跑得更快），启动它不需要 Node；一个 npm 包可以把它带上，团队就能用 `npx` 来运行它。
- **一个 WebAssembly 模块。** 在浏览器应用里或者在 Node 进程里，主要耗 CPU 的代码：图像处理、压缩、解析。`wasm-pack` 把它构建成一个包，前端代码导入的就是这个包（见第 14 章，下面的第 2 步还会再讲）。
- **一个后端服务。** 把一个 Node 服务，或者它的一条路由，换成一个用 axum 写的 Rust 服务（第 15 章和第 17 章）。这里的边界是 HTTP：进去的是 JSON，出来的也是 JSON。后端其余的部分照常运行，用 `fetch` 去调用新服务；或者由一个反向代理把一部分路径转给新服务。
- **一个 Node 原生扩展。** 一个编译好的模块，Node 把它装进自己的进程里。用 `napi-rs`，一个 Rust 函数就变成了 Node 可以直接调用的函数——不用启动别的程序，中间也没有网络——不过，这个扩展必须针对你的用户所用的每一种操作系统和 CPU 各构建一份。

***

## 第 1 步：从一个边界清楚的小块开始

> **📖 名词解释**（这一节的词）
> - **状态（state）**：程序记住的东西，比如变量里的值。“共用状态”就是两段代码都能改同一份数据，一边改了，另一边也会受影响。
> - **字节（bytes）**：计算机保存数据的基本单位。任何文件说到底都是一串字节。
> - **参数（argument）**：运行程序时跟在命令后面的附加信息，比如要处理的文件名。
> - **标准错误（standard error）**：标准输出之外的另一条输出通道，专门写给人看的提示信息，这样提示信息就不会混进写给别的程序的数据里。
> - **退出码（exit code）**：程序结束时交给调用者的一个数字。0 表示成功，别的数字表示出了错。
> - **crate**：Rust 的“包”，相当于 npm 的包。你自己写的程序是一个 crate，你用到的每个库也各是一个 crate（第 8 章讲过）。
> - **clap**：Rust 的一个 crate，专门帮你读取和检查命令行参数。
> - **serde**：Rust 的一个 crate，专门在结构体和 JSON 这样的文字格式之间来回转换（第 15.1 章讲过）。
> - **anyhow**：Rust 的一个 crate，提供一个几乎什么错误都能装的错误类型（第 9 章讲过）。

合适的第一小块是这样的：

- **只做一件事**：有数据进去，有数据出来，不和其余代码共用状态；
- **能靠输出检查**：输入是你能放进文件里的东西（文字、JSON、字节），这样新旧两份都能跑一遍，再比较结果；
- **小到做得完**：一个函数、一个模块、一条路由——而不是一个带数据库的服务；
- **值得花力气，但不关键**：它可以很慢，或者经常出错，但就算它坏上一个小时，也不是什么灾难。

例子是一个报告“哪些用户还没激活”的工具。先用 Node 写一遍，再用 Rust 写一遍，两份做的是同一件事。

```js
// JavaScript —— Node 里的这个工具：用户数据进去，没激活的用户出来
import { readFileSync } from "node:fs";

const file = process.argv[2] ?? 0;              // 一个文件名；或者写 0，0 是标准输入的编号
const users = JSON.parse(readFileSync(file, "utf8") || "[]");   // 输入是空的，就当成一个空列表
const inactive = users
  .filter((user) => !user.is_active)
  .map(({ id, name }) => ({ id, name }));       // 只留下调用者需要的字段
console.log(JSON.stringify(inactive, null, 2));
```

上面这段 JavaScript 代码做的事：`process.argv` 是运行程序时跟在命令后面的那一串参数，`process.argv[2]` 是其中属于你的第一个（下标从 0 开始数，前两个被程序名和脚本名占掉了），这里应该是一个文件名。没给参数时，`??` 在左边是 `undefined`（这里没有值）的情况下取右边的 `0`，而 `readFileSync(0, "utf8")` 读的就是编号为 0 的标准输入。读到的文字如果是空字符串，`||` 就改用 `"[]"`（一个空列表）；`JSON.parse` 再把这段文字变成一个对象的列表。`filter` 筛出 `is_active` 不为真的用户（`(user) => !user.is_active` 是一个箭头函数，也就是一种简写的函数写法，意思是“给它一个用户，它回答这个用户是不是没激活”），`map` 把每个用户精简成只带 `id` 和 `name` 的对象，最后 `JSON.stringify(inactive, null, 2)` 把结果排成带缩进的 JSON 文字并打印出来。

```rust
// Rust —— 同一个工具，用 clap 和 serde 来写：文件或标准输入进去，JSON 出来
use clap::Parser;
use serde::{Deserialize, Serialize};
use std::{fs, io::Read, path::PathBuf};

#[derive(Parser)]
struct Args {
    /// 一个装着用户数据的 JSON 文件；省略时读标准输入
    file: Option<PathBuf>,           // Option：这个参数可以不写
}

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
    is_active: bool,                 // 少了这个键是错误，不会当成 false
}

#[derive(Serialize)]
struct Inactive {
    id: u32,
    name: String,
}

fn main() -> anyhow::Result<()> {    // 返回 Err 时会打印 "Error: …"（意思是“出错了”），并以退出码 1 结束
    let args = Args::parse();
    let text = match args.file {
        Some(path) => fs::read_to_string(path)?,      // 文件不存在就是一个错误
        None => {
            let mut buffer = String::new();
            std::io::stdin().read_to_string(&mut buffer)?;
            buffer
        }
    };
    let users: Vec<User> = if text.trim().is_empty() {
        Vec::new()                                    // 没有输入：没有用户
    } else {
        serde_json::from_str(&text)?                  // 每个用户的形状都在这里检查
    };
    let inactive: Vec<Inactive> = users
        .into_iter()
        .filter(|user| !user.is_active)
        .map(|user| Inactive { id: user.id, name: user.name })
        .collect();
    println!("{}", serde_json::to_string_pretty(&inactive)?);   // 输入为空时打印 []
    Ok(())
}
```

Rust 这边的写法有两处明显不同。第一，数据的形状要先写出来：`struct User` 列出每个用户有哪些字段，`#[derive(Deserialize)]` 让 serde 照着这个结构体去检查 JSON——所以少了 `is_active` 的记录在这里是一个错误，而不会被悄悄当成 `false`。第二，参数写成 `Option<PathBuf>`，意思是“可以有一个文件路径，也可以没有”；`Args::parse()` 让 clap 把命令行参数填进去。`?` 的意思是“这一步出错了，就把错误交给上一层”：于是在 `main` 里返回 `Err`，程序打印 `Error: …`，并以退出码 1 结束。

用下面这几条命令建一个项目（`cargo new` 是第 2 章讲过的，`cargo add` 是第 8.1 章讲过的）：

```bash
$ cargo new inactive
$ cd inactive
$ cargo add clap --features derive
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add anyhow
```

把 Rust 代码保存为 `src/main.rs`；再把前面那段 JavaScript 代码保存成 `inactive.mjs`，和下面这个 `users.json` 一起放进项目文件夹：

```json
[ { "id": 1, "name": "Ada", "is_active": true },
  { "id": 2, "name": "Grace", "is_active": false },
  { "id": 3, "name": "Alan", "is_active": false } ]
```

`cargo run --quiet -- users.json`（`--` 表示“cargo 自己的参数到此为止”，后面的都是给程序的）和 `node inactive.mjs users.json` 打印的输出一模一样：一个 JSON 列表，列出所有没激活的用户，每个用户只带 `id` 和 `name`。这是因为 `JSON.stringify(value, null, 2)` 和 `serde_json::to_string_pretty` 排版简单数据的方式相同。

有三条规则，能让这条边界保持干净。第一，只有结果才能写到标准输出——如果夹一句“处理到一半了”之类的进度消息，另一边的 `JSON.parse` 就解析不了了；给人看的文字要写到标准错误里（用 `eprintln!`）。第二，退出码说明这一次运行成没成功：`Ok(())` 让 `main` 以退出码 0 结束；返回 `Err` 时，程序打印 `Error: …`，并以退出码 1 结束（第 9 章讲过）。第三，除了数据，这个工具和调用它的代码之间不共享任何东西。

***

## 第 2 步：选定两边怎样接头

> **📖 名词解释**（这一节的词）
> - **子进程（child process）**：一个程序在运行时启动的另一个程序。启动它的叫父进程，被启动的叫子进程。父进程可以等子进程跑完，再读它打印出来的东西。
> - **`spawn` 和 `execFile`**：Node.js 提供的两个启动子进程的函数。
> - **`PATH`**：操作系统查找命令用的一张目录清单。一个程序放在清单里的目录中，敲它的名字就能运行。
> - **回调函数（callback）**：交给别人、让别人在合适的时机替你调用的函数。
> - **Promise（“以后才会有结果”的凭证）**：JavaScript 里表示“结果以后才有”的东西，可以对着它说“有结果了再做什么”。
> - **事件循环（event loop）**：Node.js 干活的排队规则：它一次只处理一件事，做完一件，再从队列里取下一件。
> - **shell**：命令行解释程序，负责读懂你敲的命令，再交给操作系统去执行。
> - **同步（synchronous）**：原地等着，事情不做完就不往下走。“异步”则是不站在原地干等。
> - **属性（attribute）**：写在 `#[…]` 里、贴在一段代码上的标注，是给编译器看的，比如 `#[napi]`。
> - **插件（plugin）**：给工具加功能的小程序。装上它，打包工具就多会一样本事。
> - **设置（setting）**：工具配置文件里的一个选项。
> - **目标（target）**：构建时指定的运行环境，比如“在浏览器网页里运行”。

有四种边界能把新旧两边连起来。在能满足需要的几种里，选最简单的那一种；后两种需要额外的工具。

| 路线 | Rust 代码运行在…… | JavaScript 用什么调用它 | 什么时候选它 |
|---|---|---|---|
| 子进程 | 一个独立的程序里 | `execFile` 或 `spawn` | 一次调用干一件事：处理一个文件、跑一批任务、做一步构建 |
| HTTP 服务 | 一个独立的服务器程序里 | `fetch` | Node 后端需要它，而且多走一趟网络也无所谓 |
| napi-rs 扩展 | Node 进程内部 | 一个导入进来的函数 | 这个函数调用得太频繁，不能每次都启动一个程序 |
| wasm-bindgen 包 | 以 WebAssembly 的形式，在浏览器里或者 Node 里 | 一个导入进来的函数，要先加载模块 | 这段代码必须在浏览器里运行 |

对第 1 步的那个工具来说，用子进程就够了。`cargo build --release` 把可执行文件写到 `target/release` 里；把它所在的目录加进 `PATH`，或者在调用时直接写出它的路径。原来的 JavaScript 代码这样调用它：

```js
// JavaScript —— 原有的代码把 Rust 工具当作子进程来调用
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile);                        // 把回调函数的写法变成 Promise
const { stdout } = await run("inactive", ["users.json"]);   // 等工具运行完，但不挡住事件循环
const inactive = JSON.parse(stdout);                    // 工具的输出，和别的 JSON 一样处理
console.log(inactive.map((user) => user.name).join(", "));   // Grace, Alan
```

上面这段 JavaScript 代码做的事：`execFile` 本来用的是回调函数的写法——“工具跑完了，请调用这个函数”。`promisify` 把它改成返回 Promise 的写法，于是可以用 `await` 等它（`await` 的意思是“等它有结果了，再往下走”）。`await run("inactive", ["users.json"])` 启动工具、等它结束，把工具写到标准输出的内容交给你，放在 `stdout` 里；这个 `await` 并不挡住事件循环，等待期间别的事照常处理。接下来 `JSON.parse` 把输出变回对象，`map` 取出每个用户的名字，`join(", ")` 用逗号把它们连成一行打印出来，结果是 `Grace, Alan`。

`execFile` 直接启动程序，中间不经过 shell。工具的退出码不是 0 时，Promise 得不到结果，而是报错，交出一个错误对象：它的 `code` 属性就是那个退出码，`stderr` 属性是工具写到标准错误里的内容。不要在服务器里用同步的 `execFileSync`：它会停住事件循环，一直等到工具结束。另外，启动一个程序本身就要花时间，所以这条路线适合一次调用只干一件事的场合。

原生扩展的写法看起来就是普通的 Rust 代码，只是在函数上面多了一个属性。下面这块代码本书不编译：它需要 `napi` 和 `napi-derive` 这两个 crate，而书里的例子并没有安装它们。

```rust,ignore
// Rust —— 一个给 napi-rs 用的函数：这个属性把它导出给 Node
use napi_derive::napi;

#[napi]
pub fn slugify(text: String) -> String {
    text.to_lowercase().replace(' ', "-")
}
```

运行 `napi build`（npm 包 `@napi-rs/cli` 里的一个命令）之后，这个 crate 就变成了一个 `.node` 文件，旁边还有一个 TypeScript 声明文件。TypeScript 是给 JavaScript 加上类型标注的一种写法；声明文件是一份说明，告诉编辑器每个导出函数的参数和返回值是什么类型。Node 调用 `slugify` 时，就像调用别的导入进来的函数一样。

用 `wasm-bindgen` 和 `wasm-pack` 构建出来的 WebAssembly 模块（第 14 章）给出的也是导入进来的函数，而且它是唯一一条 Rust 代码能在浏览器里运行的路线。

打包工具需要什么，取决于 `wasm-pack build` 的 `--target` 选项。用 `--target web` 时（第 14 章就是这么构建的），`init()` 会自己去取 `.wasm` 文件，webpack 和 Vite 都不需要任何设置或插件。默认的 `bundler` 目标没有 `init`：只要写 `import { add } from "./pkg/hello_wasm.js"`，`.wasm` 文件由打包工具去加载。这两种打包工具目前的版本开箱就能做到；旧版本会报错，错误信息里会写明缺的是什么：webpack 5 在 5.110 之前缺的是设置 `experiments.asyncWebAssembly: true`，Vite 7 和更早的版本缺的是插件 `vite-plugin-wasm`。

***

## 第 3 步：让新旧两份代码并排运行

> **📖 名词解释**（这一节的词）
> - **测试样本（fixture）**：专门留下来、可以反复重跑的一组输入，常常连同“标准答案”一起保存。
> - **流量（traffic）**：用户发来的请求。
> - **环境变量（environment variable）**：操作系统里留给程序读的一个设置值，程序运行时读它来决定自己怎么做。
> - **功能开关（feature flag）**：程序里的一个开关，用来决定“这段逻辑走新代码，还是走旧代码”。
> - **正式环境（production）**：真正给用户用的那一套系统。
> - **发布（release）**：把新版本的程序交给用户使用。

现在新旧两份代码都有了——正是比较它们的时候。先把输入收集起来：真实的文件，去掉里面的隐私部分；再加上一些奇奇怪怪的情况——空的、坏的、缺了一个字段的记录——然后让新旧两份代码在每个输入上各跑一遍：

```js
// JavaScript —— 让旧工具和新工具跑同样的文件，比较它们打印出来的东西
import { spawnSync } from "node:child_process";
import { readdirSync } from "node:fs";

const run = (command, args) => {
  const result = spawnSync(command, args, { encoding: "utf8" });   // 一直等到工具运行结束
  return `${result.status}\n${result.stdout}`;                      // 退出码和输出，拼成一段文字
};

const files = readdirSync("fixtures").filter((name) => name.endsWith(".json"));
for (const file of files) {
  const before = run("node", ["inactive.mjs", `fixtures/${file}`]);
  const after = run("inactive", [`fixtures/${file}`]);             // 在 PATH 里，或者写出它的路径
  console.log(before === after ? "same" : "DIFFERENT", file);      // 两边一致时打印 "same users.json"
}
```

上面这段 JavaScript 代码做的事：`run` 是一个小函数，它用 `spawnSync` 启动一个工具（和 `execFile` 一样是启动子进程，只是 `spawnSync` 会原地等工具结束），然后把退出码 `result.status` 和标准输出 `result.stdout` 拼成一段文字返回。`readdirSync("fixtures")` 列出 `fixtures` 文件夹里的所有文件，`filter` 只留下名字以 `.json` 结尾的。接着对每个文件调用两次 `run`：先用旧的 Node 工具，再用新的 Rust 工具。两段文字一样就打印 `same`，不一样就打印 `DIFFERENT`。

如果 `fixtures` 文件夹里只有 `users.json` 和一个空文件 `empty.json`，这个脚本对两个文件都打印 `same`（脚本只看名字以 `.json` 结尾的文件）。放一个内容不是 JSON 的文件进去，结果也是 `same`：两个工具都以退出码 1 结束，什么也没打印。再加一个没有 `is_active` 字段的用户，它就打印 `DIFFERENT` 了：Node 工具把这个用户算成了没激活的，因为 `!undefined` 的结果是 `true`；而 Rust 工具拒绝这条记录。这正是做比较的目的：要么是 Node 代码一直在默默接受坏掉的记录，要么是 Rust 代码太严格——总得有人来决定是哪一种。

同样的办法也适用于别的路线。对一个服务来说：可以把请求和应答录下来当作测试样本；也可以把每个请求同时发给新服务一份，只记录两边的差别，并不采用它的应答；然后先放一小部分流量过去，再全部放过去。对一个 WebAssembly 模块或者一个原生扩展，可以在同一个测试文件里用同样的输入调用新旧两个版本（测试本身是第 14.1 章的内容）。还有一条：把旧代码留在一个环境变量或者功能开关后面，这样想退回去只要改一个设置，不用重新发布；只有当新代码在正式环境里运行的时间达到了你事先定好的期限，才把旧代码删掉。

***

## 什么时候不要迁移

> **📖 名词解释**（这一节的词）
> - **DOM**：浏览器里代表网页的那棵对象树，页面上的每个按钮、每段文字都是树上的一个对象。JavaScript 靠改这棵树来改页面。
> - **前端框架**：帮你更方便地写页面界面的一套现成的 JavaScript 代码。
> - **性能分析（profile）**：测一测程序运行时把时间花在了哪些地方。
> - **编译期**：程序还没运行、编译器正在检查代码的那个阶段。
> - **原型（prototype）**：为了快速验证一个想法而写的试验性代码。
> - **`Proxy`**：JavaScript 的一个功能，可以拦下对一个对象的读取和修改，在中间做别的事。

重写花的时间总是比看上去的长。遇到下面这些情况，代码就继续留在 JavaScript 里：

- **这段代码的时间花在等待上，而不是计算上。** 一条路由如果把时间都耗在数据库或者别的服务上，换成更快的语言一点好处也没有；该修的是那条查询。
- **它是用户界面。** DOM 和前端框架是 JavaScript 的家（第 1 章讲过）。
- **没有人量过问题。** “Rust 更快”这句话对很多程序来说是真的，但在性能分析告诉你时间花在哪之前，它和你手上的程序无关。先量，再定目标，然后才动手。
- **这段代码天天在变。** 原型、脚本和内部小工具从编译期的检查里得不到多少好处，却要为一个“证明不了就不肯放过”的编译器付出代价。
- **已经有一个 npm 包做这件事了**，或者这段代码靠着 JavaScript 的动态小把戏——`Proxy`、程序运行时形状会变的对象（一会儿多出一个字段、一会儿又少一个字段的对象）——而这些在 Rust 里没有对应物。
- **没有人会维护这段 Rust 代码。** 如果唯一学会 Rust 的那个人可能会走，团队接手的就是一段没人能改的代码。

***

## 一个粗略的计划，以及它的风险

> **📖 名词解释**（这一节的词）
> - **工具链（toolchain）**：编译、构建一种语言的项目所需要的整套工具。
> - **缓存（cache）**：把上次算好的结果存起来，下次直接拿来用，省得重新算一遍。
> - **目标平台（target）**：操作系统和 CPU 的一种组合，比如“64 位的 Windows”。编译时要说明是为哪个目标平台编译的。
> - **分支（branch）**：代码的一份平行副本。你在分支上改代码，不影响主线；把改动并回主线叫合并（merge）。

不要拿最关键的那个服务来学 Rust。一个能把风险压得很小的计划分三个阶段。

| 阶段 | 大致时间 | 做什么 |
|---|---|---|
| 学习 | 第 1–4 周 | 读这本书，写一些没人依赖的小程序。在你的项目里挑一个简单的函数，用 Rust 再写一遍，放在一条永远不合并的分支上。 |
| 第一个工具 | 第 5–8 周 | 一个真正投入使用的命令行工具或者构建步骤，和它要替换的脚本并排运行。两个人一起做。 |
| 第一个模块或服务 | 第 9 周起 | 为一个很慢的函数做一个 WebAssembly 模块，或者把一条路由挪到一个功能开关后面的 Rust 服务里，直到新代码证明了自己。 |

这些周数只是一个建议，不是承诺。每个阶段都伴随着四个风险：

- **只有一个人懂这段代码。** 趁 Rust 部分还小，让两个人一起写最初的那几块，并且每一处 Rust 改动都由两个人一起审阅。
- **构建变得更复杂。** CI 需要装上 Rust 工具链，还要给 `target/` 目录做缓存。WebAssembly 模块和原生扩展要针对好几个目标平台构建：把它们各构建一次、发布出去，而不是让每个用户都去装编译器。
- **新代码的行为和旧代码不一样。** 第 3 步的并排运行能在用户发现之前找出这些差别，而那个开关只要改一个设置，就能把旧代码换回来。
- **范围越做越大，或者好处没有兑现。** “顺手也把那个改了吧”会把一个小工具变成整个后端的重写；而如果一开始定下的目标没有达到，就保留旧代码，放弃新代码。

> 📌 **另请参阅：** [第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) 讲怎样用 `wasm-bindgen` 和 `wasm-pack` 构建一个模块；[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 和 [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 展示了一个服务的 Rust 那一侧是怎么写的；[第 14.1 章 — 测试](ch14-1-testing.md) 讲的是两边的测试。

***
