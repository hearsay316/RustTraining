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

## 进阶：调用一个工具，三种结果都要想到

第 2 步的 JavaScript 代码调用过 Rust 工具。那是最顺利的一种结果：工具跑完了，结果在 `stdout` 里。真正放进项目里，还得想到另外两种。工具可能跑了，但没成功。工具也可能根本没能启动。调用它的 JavaScript 代码，三种都要处理好。

先认识这三种结果：

1. **顺利结束。** 工具的退出码是 0，结果在 `stdout` 里。
2. **跑了，但没成功。** 退出码不是 0。原因写在标准错误里，也就是 `stderr`。
3. **没能启动。** 操作系统找不到这个程序。这时连退出码都没有。

后两种长什么样，用 JavaScript 看一次。先看第 2 种。下面这段代码里的 `run`，和第 2 步一样：

```js
// JavaScript —— 第 2 种结果：工具跑了，但以退出码 1 结束
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const tool = "./target/release/inactive.exe";   // 工具的路径，从运行命令的文件夹数起
const run = promisify(execFile);
try {
  await run(tool, ["oops.json"]);              // oops.json 里不是 JSON
} catch (error) {
  console.log(error.code, error.stderr);       // 1 Error: expected value at line 1 column 1
}
```

再看第 3 种。下面这段接着上一段写，在同一个文件里：

```js
// JavaScript —— 第 3 种结果：根本没能启动
try {
  await run("no-such-tool");                   // 没有这个程序
} catch (error) {
  console.log(error.code);                     // ENOENT
}
```

上面两段 JavaScript 代码做的事：`tool` 是工具的路径。`./` 的意思是“从现在所在的文件夹数起”。第 2 步说过，调用时可以直接写出工具的路径，不用改 `PATH`。`run` 是改成 Promise 写法的 `execFile`，第 2 步讲过。`try { … }` 的意思是“先试着做大括号里的事”。中间报了错，就不往下走了。它跳到 `catch (error) { … }` 的大括号里去做。`error` 就是交回来的那个错误对象。`console.log` 里用逗号隔开的几样东西都会打印出来，中间隔一个空格。

- 第 2 种结果：工具读到 `oops.json`，里面不是 JSON。`oops` 是“哎呀”，这里只是个文件名。工具以退出码 1 结束。`error.code` 是 `1`。`error.stderr` 是工具写到标准错误里的那句话。`expected value` 的意思是“本该读到一个值，没读到”。`at line 1 column 1` 的意思是“在第 1 行第 1 个字符”：文件一开头就不对。
- 第 3 种结果：操作系统找不到 `no-such-tool` 这个程序。程序没有启动，也就没有退出码。`error.code` 是 `ENOENT`。它是操作系统的一个错误码，意思是“没有这个文件或目录”。

三种结果，接着该做什么也分三种：

- **第 1 种，顺利结束**：拿 `stdout` 里的文字去 `JSON.parse`，和别的 JSON 一样处理。
- **第 2 种，跑了但没成功**：把 `error.stderr` 里的原因记下来。给人看的话，换成一句中文说明。
- **第 3 种，没能启动**：先检查路径写对了没有。`./` 开头的路径，是从运行 `node` 的那个文件夹数起的。再检查工具有没有构建出来。

想亲眼看一次，照下面做：

1. 先照第 1 步把 `inactive` 项目建好，就是 `cargo new inactive` 那几条命令。然后在 `inactive` 文件夹里运行 `cargo build --release`。第 2 步说过，它把 `inactive.exe` 写进 `target\release` 文件夹。
2. 在 `inactive` 文件夹里新建 `oops.json`。里面写一个 `hello`，别的什么都不加。别写 `123` 或 `true`，它们自己就是合法的 JSON。
3. 把上面两段存成一个 `call.mjs`，也放在 `inactive` 文件夹里。macOS 上 `tool` 的路径写成 `./target/release/inactive`，不带 `.exe`。
4. 在 `inactive` 文件夹里打开终端，提示符的最后要是 `inactive`。运行 `node call.mjs`。屏幕上是两行：先是 `1 Error: expected value at line 1 column 1`，再是 `ENOENT`。第一行后面多出一个空行，正常。在别的文件夹里运行，两行都会是 `ENOENT`。

还有一件事要想到：启动一个程序，本身就要花时间，第 2 步说过。要处理 1000 个用户，别启动 1000 次、每次送 1 个。让工具一次读完 1000 个，只启动一次。

***

## 进阶：隔着文字边界，通道和名字要对齐

第 1 步说，新旧两边隔着一条边界交数据。命令行工具这条边界上，走的是文字。文字有两样东西容易对不上。一样是走哪条通道，另一样是名字怎么拼。通道对不上，JavaScript 那边读不懂 Rust 写出来的结果。名字对不上，Rust 这边读不懂 JavaScript 写的 JSON。

这一节的 Rust 例子用到三个 crate：`serde_json`、`serde` 和 `anyhow`。想亲手跑，先在 `hello` 文件夹里把它们请进来。`cargo add` 是第 8.1 章讲过的命令：

```bash
$ cargo add serde --features derive
$ cargo add serde_json
$ cargo add anyhow
```

下面每段代码，都是换进 `hello` 项目的 `src/main.rs` 来试的。抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。引号里的中文，比如“处理到一半了”，要切回中文输入法打。都试完以后，把 `src/main.rs` 改回原来那一行 `println!("Hello, world!");`。

### 通道：给人看的话，别混进结果里

第 1 步的第一条规则是：只有结果才能写到标准输出。下面这段代码犯了这条。

```rust
// Rust —— ❌ 把给人看的进度写进了标准输出
fn main() {
    let names = ["Grace", "Alan"];
    println!("处理到一半了");                                  // ❌ 写给人看的一句话，进了标准输出
    println!("{}", serde_json::to_string(&names).unwrap());    // 结果也写进了标准输出
}
```

自己运行它，两行都老老实实打印出来了，看不出问题：

```text
处理到一半了
["Grace","Alan"]
```

看不出问题，是因为终端把两条通道的东西都显示出来，分不出谁是谁。能分清的，是调用它的 JavaScript 代码。它只把标准输出当成结果，照旧 `JSON.parse(stdout)`。写一个最小的调用程序，亲眼看一次。把下面这段存成 `call.mjs`，放在 `hello` 文件夹里，和 `Cargo.toml` 并排：

```js
// JavaScript —— 调用 hello，把它的标准输出当成 JSON 来读
import { execFile } from "node:child_process";
import { promisify } from "node:util";

const run = promisify(execFile);
const { stdout } = await run("./target/debug/hello.exe");
console.log(JSON.parse(stdout));
```

上面这段 JavaScript 代码做的事：`run` 和上一节一样。它是改成 Promise 写法的 `execFile`。路径 `./target/debug/hello.exe` 是第 2 章说过的：`hello` 文件夹里的 `target` 里的 `debug` 里的 `hello.exe`。macOS 和 Linux 上，最后不带 `.exe`。`const { stdout } = …` 把结果里叫 `stdout` 的那一项拿出来，第 2 步也这么写过。

然后照下面做，都在 `hello` 文件夹的终端里：

1. 把上面那段 ❌ 的 Rust 代码换进 `src/main.rs`。运行 `cargo build`。它重新做出 `target\debug\hello.exe`，最后一行以 `Finished` 开头。
2. 运行 `node call.mjs`。Node 报错了。屏幕上有好几行英文，只看这两行：

```text
SyntaxError: Unexpected token '处', "处理到一半了
["G"... is not valid JSON
```

`SyntaxError` 的意思是“这段文字不合语法”。`Unexpected token` 是“碰到了不该在这里的东西”。`is not valid JSON` 是“不是合法的 JSON”。引号里抄的是它读到的前几个字。结果本该以 `[` 开头，开头却先冒出了一句“处理到一半了”。

怎样改：把那句 `println!` 换成 `eprintln!`。

```rust
// Rust —— ✅ 给人看的话写到标准错误，标准输出只留结果
fn main() {
    let names = ["Grace", "Alan"];
    eprintln!("处理到一半了");                                 // ✅ 写到标准错误：调用它的代码读不到它
    println!("{}", serde_json::to_string(&names).unwrap());   // 结果写进标准输出
}
```

上面这段 Rust 代码做的事：`eprintln!` 和 `println!` 只差一个字母 `e`。它写到标准错误，不写到标准输出。把 ✅ 这段换进 `src/main.rs`，运行 `cargo run`。屏幕的最后两行，还是那两行，看不出改好了没有。因为终端把两条通道的东西都显示出来。再运行 `cargo build`，再运行 `node call.mjs`。这次屏幕上只有一行：`[ 'Grace', 'Alan' ]`。`call.mjs` 从标准输出读到的只有结果，`JSON.parse` 能读了。那句“处理到一半了”去了标准错误，不在这个结果里。`serde_json::to_string(&names)` 把列表写成一行 JSON，不带换行和缩进。第 15.1 章讲过它，也讲过带缩进的 `to_string_pretty`。

### 名字：JSON 里的键，要和结构体的字段对上

另一种对不上是名字。JavaScript 项目里的名字常用驼峰写法。驼峰写法是：第一个单词小写，后面每个单词的首字母大写，比如 `isActive`。Rust 的习惯是全小写，单词之间用下划线，比如 `is_active`。两边说的其实是同一个字段，只是拼法不同。下面代码框里的行号，把第一行注释算在内。你没抄那行注释，行号各减 1。

```rust
// Rust —— ❌ JSON 里写的是 isActive，结构体里写的是 is_active
#[derive(serde::Deserialize)]
struct User {
    is_active: bool,            // Rust 的习惯：全小写，单词之间用下划线
}

fn main() -> anyhow::Result<()> {
    let users: Vec<User> = serde_json::from_str(r#"[{"name": "Ada", "isActive": true}]"#)?;   // ❌ 能编译，运行到这里才出错
    println!("{}", users[0].is_active);
    Ok(())
}
```

这段代码能编译。编译器看不出错：结构体写对了，类型也对。错要等到运行的时候。第 8 行的 `serde_json::from_str(…)?` 照着结构体去找键 `is_active`。JSON 里只有一个拼法不同的 `isActive`。serde 不会替你猜。程序打印下面这句，以退出码 1 结束：

```text
Error: missing field `is_active` at line 1 column 34
```

`missing field` 的意思是“找不到这个字段”。`at line 1 column 34` 是它读到的位置：第 1 行、第 34 个字符。那个位置正好是对象末尾的 `}`。serde 把整个对象读完了，才发现少了一个键。

程序停下以后，cargo 还会多打一行红字，以 `error: process didn't exit successfully` 开头，结尾是 `(exit code: 1)`。两行长得很像，只差大小写。`Error:` 大写开头的，是程序用 serde 打的，说错在哪。`error:` 小写开头的，是 cargo 打的，只说程序以退出码 1 结束，第 9 章讲过。

JSON 里的 `name`，结构体里没写，serde 直接跳过，第 15.1 章说过。注意 `Error:` 这句和编译器无关，前面没有 `error[E…]` 那样的编号。它是 serde 这个 crate 在运行时报的。所以编译器帮不上忙，要靠并排运行才发现。

怎样改：告诉 serde，两边的名字按驼峰拼写对应。

```rust
// Rust —— ✅ 告诉 serde：JSON 里的键是驼峰写法
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]       // is_active 对应 JSON 里的 isActive
struct User {
    is_active: bool,
}

fn main() -> anyhow::Result<()> {
    let users: Vec<User> = serde_json::from_str(r#"[{"name": "Ada", "isActive": true}]"#)?;
    println!("{}", users[0].is_active);    // true
    Ok(())
}
```

上面这段 Rust 代码做的事：和上一段比，只多了第 3 行的 `#[serde(rename_all = "camelCase")]`。`main` 一个字没改。这一行是第 15.1 章用过的写法，它管两个方向。读 JSON 时，把 `isActive` 认成 `is_active`。以后用第 15.1 章的 `Serialize` 写 JSON 时，也把 `is_active` 写成 `isActive`。JavaScript 那边读到的，才是它熟悉的键。`r#"…"#` 是第 1 章讲过的引号写法：里面的双引号不用加反斜杠。`#[derive(serde::Deserialize)]` 也是第 1 章的写法，直接写全名，不用先 `use`。改完以后，程序打印 `true`：`isActive` 被认出来了。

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

## 进阶：先从哪儿开始

前面讲了两件事。一件事是 Rust 能放进项目的四个位置。另一件事是哪几种代码不要迁移。可是打开自己的项目，几百个文件，还是不知道该动哪一个。这一节把项目里的活分成四类。哪一类先换，哪一类先别动，为什么，一次说清。

### 四类活

先说结论，一张表：

| 这一类活 | 例子 | 换不换 | 为什么 |
|---|---|---|---|
| 命令行小工具 | 稳定下来的脚本：半夜跑的报表、CI 里的一项检查、给团队用的小工具 | 最先换 | 自己干活：读文件、写文件。没有别的代码管它里面怎么写 |
| 算得慢的一段 | 缩小图片、压缩、解析一大段文字 | 第二个换 | 时间花在计算上，换了才快。要多学一样工具：第 14 章的 `wasm-pack`，或者第 2 步表里的 `napi-rs` |
| 一个独立的后端服务 | 一条路由、一个专门处理图片的服务 | 第三个换 | 隔着 HTTP 说话，进去和出来的都是 JSON。别先拿最关键的服务试 |
| 和别的代码天天黏在一起的部分 | 页面上的按钮、天天在变的原型、靠 `Proxy` 的代码 | 先别动 | 和周围的代码共用状态，没有清楚的边界。换了它，旁边十处都得跟着改 |

表里的“换不换”不是规矩，是大多数项目里的顺序。这张表还要和前面“什么时候不要迁移”那一节对上。那一节说“原型、脚本和内部小工具”继续留在 JavaScript 里。两边说的是一回事，分界线是稳不稳定。随时会改的一次性原型、只有自己用的小脚本，留在 JavaScript。已经稳定下来、每次都一样跑的小工具和 CI 检查，适合先换。

### 为什么独立的好换，黏在一起的难换

还用这一章开头餐馆换厨房的比方。那一节说，先挑一道汤放到新厨房试做。为什么挑汤，不挑一锅炖菜？

> **💡 生活比喻**
> 一道汤是单独装的。老厨房做一碗，新厨房做一碗，端出来，客人只比味道。两间厨房里面各怎么做，谁也不用知道。两碗汤味道一样了，就把这道汤交给新厨房。
>
> 一锅炖菜不一样。十样食材炖在一个锅里，味道互相掺在一起。想只换其中一样食材的做法，整锅的味道都会跟着变。想换一样，就得整锅重做。

对应到程序里：一道单独装的汤，是有边界的代码。数据进去，结果出来，外面的人只看结果。一锅炖菜，是和周围代码共用状态的代码。它的变量被别人改，它也改别人的变量。第 1 步说的“只做一件事，不和其余代码共用状态”，挑的就是汤，不是炖菜。

黏在一起的代码难换，还有一个原因。Rust 最讲究一份数据是谁的。第 7 章讲过，同一时间，一份数据只能借给一个要改它的人。黏在一起的 JavaScript 代码，一个对象被十处改来改去。搬到 Rust 里，每搬一处都要回答“这是谁的”，寸步难行。独立的小工具不用回答这个问题。它读进来一份，写出去一份，中间都是自己的。

### 怎么决定：三步

打开一个文件，照下面三步问自己。

**第一步：找边界。** 问：这段代码的输入是什么，输出是什么？输入能写成文件、JSON 或者命令行参数交进去，输出能写成文字交出来，它就有边界。答案要是“它用的是旁边那个变量，旁边也在改它”，它就没有边界。没有边界的，先别动。

**第二步：量一量。** 问：它的时间花在计算上，还是花在等数据库、等网络上？花在等上的，换了语言也没用。前面“什么时候不要迁移”说过，该修的是那条查询。查询是向数据库要数据的那句话。

**第三步：挑小的、不关键的。** 问：它坏上一个小时，会怎么样？没什么大不了的，就适合当第一块。换好以后，照第 3 步并排运行。两边结果一样了，再挑下一块。

第 1 步列过合适的第一小块的四条。只做一件事，能靠输出检查，小到做得完，值得花力气但不关键。四条和三步是这样对上的：

- 第一步找边界，对上“只做一件事”和“能靠输出检查”。
- 第二步量一量，对上“值得花力气”：它慢，或者经常出错。
- 第三步挑小的，对上“小到做得完”和“不关键”。

三步走下来，一块也没挑出来？那就先别换。等哪段代码的边界变清楚了，再来。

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

***

## 进阶：这一章常见的三个错误

这一章的三个错，和别的章不一样。只有错误二会报错。错误一是一个决定错了，没有哪段代码会报错。错误三是两段代码各自都没错，合起来却错了。后两个编译器帮不上忙，只能靠事先知道。

错误二的报错，看法第 2 章说过，只看三处。`error:` 那一行是结论。`-->` 那一行是地点。代码下面的箭头指出是哪个位置。

### 错误一：第一步就想把整个项目重写

先讲一个小故事。一个小组维护着一个网上商店，用 JavaScript 写。他们读完了这本书，决定把整个商店换成 Rust。第一步就是重写全部代码。

半年过去了。旧代码还在，因为商店每天都得开门。这半年里，旧代码天天有人改：改价格、加活动、修 bug。新代码永远追不上。半年后，新代码只写完了三分之一。没人敢把它放上去给用户用。项目就这么停了。

**错在哪：** 他们挑的不是“一小块”，是“全部”。重写花的时间，总是比看上去的长。前面“什么时候不要迁移”一开头就说了。旧代码还在天天改。新代码照着上个月的旧代码写，写好了也对不上现在的。

**怎样避免：** 照前面“进阶：先从哪儿开始”的三步，挑一块小的、不关键的。第 1 步的四条也要对上：只做一件事，能靠输出检查，小到做得完，坏了也不是灾难。换好一块，并排运行。两边结果一样了，再换下一块。商店一直开着，谁也不用等。

### 错误二：新旧两边的类型对不上

隔着边界交过去的，多半是文字。命令行参数是文字。标准输入的一行是文字。JSON 也是文字。JavaScript 不太计较文字和数字的区别。Rust 计较。

先看 JavaScript 这边。下面这段代码从命令行读一个上限，拿它和 3 比大小：

```js
// JavaScript —— 从命令行读来的 limit 是文字，JavaScript 照样拿它比大小
const limit = process.argv[2] ?? "50";
console.log(3 > limit);
```

上面这段 JavaScript 代码做的事：`process.argv[2]` 是命令行上属于你的第一个参数。第 1 步讲过它。没给参数时，`??` 取右边的 `"50"`。`limit` 的意思是“上限”。把这两行存成 `loose.mjs`，放进 `hello` 文件夹。在 `hello` 文件夹的终端里运行 `node loose.mjs 2`，打印 `true`。运行 `node loose.mjs 5`，打印 `false`。`limit` 明明是文字 `"2"`，JavaScript 自己悄悄把它当成数字 2 去比。

再看 Rust 这边。照着同样的意思写：从命令行读一段文字，交给一个要数字的函数。下面是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`。在 `hello` 文件夹里运行一次 `cargo run`，看完换回下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。

```rust,ignore
// Rust —— ❌ 从命令行读来的是文字，函数要的是数字
fn too_many(count: u32, limit: u32) -> bool {
    count > limit
}

fn main() {
    let limit = std::env::args().nth(1).unwrap_or(String::from("50"));
    println!("{}", too_many(3, limit));     // ❌ limit 是文字，too_many 要的是数字
}
```

`too_many` 的意思是“太多了”。`count` 是“个数”。这个函数回答：个数是不是超过了上限。两边取第一个参数，数字不一样：JavaScript 写 `process.argv[2]`，Rust 写 `nth(1)`。第 1 步讲过，JavaScript 的前两项被程序名和脚本名占掉了。Rust 这边没有脚本文件，第 0 项是程序自己的名字。所以第一个参数，一边是第 2 项，一边是第 1 项。

这段代码连编译都过不了。编译器打印的报错很长，只留下最重要的几行：

```text
error[E0308]: mismatched types
 --> src/main.rs:8:32
  |
8 |     println!("{}", too_many(3, limit));
  |                    --------    ^^^^^ expected `u32`, found `String`
  |                    |
  |                    arguments to this function are incorrect
```

书里把第 8 行末尾的注释去掉了，省地方。你屏幕上这一行更长，后面还带着那句注释。

按三处来看：

- **结论**（报错的第 1 行）：`mismatched types` 的意思是“类型对不上”。`E0308` 是这类错的编号，第 2 章见过，不用背。
- **地点**（报错的第 2 行）：`src/main.rs:8:32`，第 8 行、第 32 个字符的位置。数的时候，空格也算。书上的代码框第一行是注释，所以 `println!` 在第 8 行。你没抄那行注释的话，它就在你的文件里的第 7 行。
- **箭头**（报错的最后五行）：出事的那一行代码被原样摘出来。`^^^^^` 指着 `limit`，后面说它是 `String`，也就是文字。`--------` 指着 `too_many`。它下面那句 `arguments to this function are incorrect` 的意思是“交给这个函数的参数不对”。

**为什么错：** 第 7 行的 `std::env::args().nth(1)` 读来的是命令行上的文字，类型是 `String`。`too_many` 的第二个参数写的是 `u32`，要的是数字。文字不是数字。Rust 不肯悄悄替你变，编译到这里就停下。

**怎样改：** 先 `parse()`。第 2 章“进阶：参数是文字，要当数字用，先 `parse()`”那一节讲过它。

```rust
// Rust —— ✅ 先把文字变成数字，再交给函数
fn too_many(count: u32, limit: u32) -> bool {
    count > limit
}

fn main() {
    let limit_text = std::env::args().nth(1).unwrap_or(String::from("50"));
    let limit = limit_text.parse::<u32>().unwrap_or(50);   // 变不成数字，就用 50
    println!("{}", too_many(3, limit));
}
```

上面这段 Rust 代码做的事：第 7 行读来的文字，起名叫 `limit_text`，提醒自己它是文字。第 8 行 `parse::<u32>()` 把文字变成数字。变不成，就用 `unwrap_or(50)` 拿 50。第 9 行把数字交给 `too_many`。`cargo run -- 2` 打印 `true`。`cargo run -- 5`、`cargo run`、`cargo run -- abc` 都打印 `false`。`abc` 在 JavaScript 那边也是 `false`，测过的这几个输入，两边的结果一样。不一样的只是谁来定 `abc` 怎么办。JavaScript 自己悄悄定了。Rust 这边是你用 `unwrap_or(50)` 写的。

隔着 JSON 这条边界，也有同样的事。JSON 里 `id` 该是数字，却写成了 `"7"`。serde 读的时候会拒绝，第 15.1 章提过。那种错编译器看不到，要到运行才报。

### 错误三：两边各有一份同样的逻辑，改了一边忘了另一边

这个错连报错都没有。先讲一个小故事。

还是那个小组。这回他们学乖了，只挑了一小块：第 1 步那个报告“哪些用户还没激活”的工具。Rust 版写好了，和旧的 Node 版并排跑过，结果一样。旧的 Node 版没删，留在功能开关后面，第 3 步说的那种。平时走 Rust 版。

三个月后，产品部定了一条新规则：激活了、但 30 天没登录的用户，也算没激活。一位同事接到任务。他打开熟悉的那个旧 Node 文件，改了一行，提交了。他忘了还有一份 Rust 的。

两份代码从此不是同一件事了。下面两段各是从两份代码里摘出来的一行，不是完整的程序，不用运行：

```js
// JavaScript —— 旧工具，规则改过了：没激活，或者 30 天没登录，都算没激活
const inactive = !user.is_active || user.days_since_login > 30;
```

```rust,ignore
// Rust —— 新工具，没人记得改：还是只看 is_active
let inactive = !user.is_active;
```

`||` 读作“或者”。`inactive` 的意思是“没激活的”。`days_since_login` 的意思是“上次登录是几天前”。JavaScript 那一行多了一个条件：30 天没登录，也算没激活。Rust 那一行还是老样子，只看有没有激活。

**后果：** 一位用户 Grace，激活了，40 天没登录。开关拨到 Rust 版，她不算没激活。开关拨回旧版，她算。有人跑了第 3 步的比较脚本，打印的还是 `same`。因为测试样本里，没有一个像 Grace 这样的用户。编译器更不会提醒：两行代码都没有写错，各自都能跑。

**怎样避免，三条：**

1. **旧代码还在一天，就是一份要跟着改的代码。** 改规则时两份一起改。在旧文件头上写一行注释：Rust 版在哪个文件夹，改这里也要改那里。
2. **规则一变，先给测试样本加一条。** 加一个能看出新旧差别的输入，比如 Grace 这样的用户。再跑一遍比较脚本。最好把脚本放进 CI，每次提交自动跑。
3. **给旧代码定一个下线日期。** 第 3 步说过：新代码在正式环境里跑够了期限，就把旧代码删掉。少一份，就少一件会忘的事。

> 📌 **另请参阅：** [第 14 章 — 不安全的 Rust 与 WebAssembly](ch14-unsafe-rust-and-webassembly.md) 讲怎样用 `wasm-bindgen` 和 `wasm-pack` 构建一个模块；[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 和 [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) 展示了一个服务的 Rust 那一侧是怎么写的；[第 14.1 章 — 测试](ch14-1-testing.md) 讲的是两边的测试。

***

## 进阶：两道练习

下面两道题，一道动手，一道只动笔。用的都是这一章讲过的东西。

<details>
<summary><strong>🏋️ 练习一：并排比较新旧两份代码</strong>（点击展开）</summary>

**挑战**：一个小组要给一个函数换新的写法。这个函数把文章标题变成网址里的那一段，比如把 `Hello World` 变成 `hello-world`。这种短短的一段叫 slug，是“网址里的短名字”。第 8 章的 `slugify` 就是它。旧代码照抄在下面。它只做两件事：全部变成小写，再把每个空格换成一个 `-`。新代码要多做两件事：去掉开头和结尾的空格；把连续的几个空格当成一个分隔。请写出新函数，再写一个比较函数，看哪些输入上两边的结果不一样。

1. 看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，意思是“现在可以输入了”。它的最后要是 `hello`，不是的话先 `cd hello`。下面的命令都在这个窗口里运行。
2. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。骨架最后 `println!` 里的“处不同”三个字是中文，打到那里切回中文输入法。
3. 把 `src/main.rs` 换成下面的骨架。先说清这个骨架怎么看：
   - 骨架分三个代码框。书里一个代码框最多放十二行，放不下整个程序，所以拆成三段。三段是同一个文件里的前后三段：第二段接在第一段后面，第三段接在第二段后面。中间空不空一行都行。
   - 第二个框的末尾故意少一个 `}`。它在第三个框里才关上，就是单独一行、顶头的那个 `}`。抄的时候别自己补。
   - 三处 `/*  */` 是留给你的空位。`/*  */` 平时是注释的写法，这里当成空位。把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。
   - `//` 开头的注释可以不打。里面的 (1) (2) (3) 只是给三处空位编的号。

   第一段：

```rust,ignore
// Rust —— 骨架第一段：旧代码照抄，新代码有一处空位
fn old_slug(title: &str) -> String {
    title.to_lowercase().replace(' ', "-")       // 全部变小写，空格换成 -
}

fn slug(title: &str) -> String {
    title
        .trim()                                  // 去掉开头和结尾的空白
        .to_lowercase()                          // 全部变成小写
        /* (1) */                                // 按空白切成一段一段；连续的空白算一个分隔
        .collect::<Vec<_>>().join("-")           // 收进一个 Vec，再用 - 连起来
}
```

第二段是比较函数的前一半，最后那个花括号还没关：

```rust,ignore
// Rust —— 骨架第二段：比较函数，前一半
fn compare(inputs: &[&str]) -> usize {
    let mut different = 0;
    for input in inputs {
        /* (2) */                                // 造一个元组：before 是旧结果，after 是新结果
        if before == after {
            println!("same: {input:?}");
        } else {
            println!("DIFFERENT: {input:?}, old {before:?}, new {after:?}");
            /* (3) */                            // 不一样的个数加一
        }
    }
```

第三段先关上比较函数，再写 `main`。这一段不用改，照抄就行：

```rust,ignore
// Rust —— 骨架第三段：比较函数的后一半，和 main
    different
}

fn main() {
    let different = compare(&["hello world", "Hello   World", " Rust is fun "]);
    println!("{different} 处不同");
}
```

4. 先认识几样东西，一样一条：
   - `&str` 是借来的文字，第 3 章讲过。`&[&str]` 是“一串借来的文字”，第 11 章用过这个写法。
   - `replace(' ', "-")` 把每个空格换成一个 `-`。
   - `trim()` 去掉开头和结尾的空白。空白是空格、换行这类看不见的字符。这道题的输入里只有空格。
   - `.collect::<Vec<_>>()` 第 12 章讲过：把切出来的一段一段收进一个 `Vec`。
   - `.join("-")` 是新写法。它把 `Vec` 里的各段用 `-` 连成一段文字。和 JavaScript 的 `join` 一样。
   - `{input:?}` 把输入原样打印，连引号都带上。第 12 章用过 `{doubled:?}`。这样，开头和结尾的空格也看得见。
   - `usize` 是数个数用的整数，第 3 章讲过。`different` 的意思是“不一样的”。`compare` 交回的是“有几处不一样”。
   - `compare` 最后那个 `different` 后面没有分号。这是把它的值交回去，第 4 章讲过。
   - `same` 是“一样”，`DIFFERENT` 是“不一样”，`old` 和 `new` 是旧结果和新结果。
5. 提示，分三处：
   - **(1)** 不给代码，只指路。第 7.2 章的 `first_word` 用过一行 `text.split_whitespace().next().unwrap_or("")`。只要 `.split_whitespace()` 这一段，后面的 `.next()`、`.unwrap_or("")` 都不要。前面带一个点，和上一行的 `.to_lowercase()` 一样。
   - **(2)** 写 `let (before, after) = (old_slug(input), slug(input));`。这是第 5 章讲过的解构：`let (width, height) = pair;`。
   - **(3)** 不给代码，只指路。想想第 4 章讲循环时，计数器每转一圈是怎么加一的。这里照着写，让 `different` 加一。这一行自己写，写完再对照参考答案。
6. 测一测：运行 `cargo run`，打印四行：

```text
same: "hello world"
DIFFERENT: "Hello   World", old "hello---world", new "hello-world"
DIFFERENT: " Rust is fun ", old "-rust-is-fun-", new "rust-is-fun"
2 处不同
```

7. 再想一想：把 `main` 里那三个输入换成一个 `"Rust"`，中间没有空格。打印什么？做完再看参考答案的最后一句。
8. 试完把 `src/main.rs` 改回原来的样子：`main` 里只留一行 `println!("Hello, world!");`。

<details>
<summary>🔑 参考答案</summary>

三处空位填的是：

- (1) 那一行填 `.split_whitespace()`。
- (2) 那一行填 `let (before, after) = (old_slug(input), slug(input));`。
- (3) 那一行填 `different += 1;`。

第 7 步：换成 `"Rust"` 以后，打印 `same: "Rust"` 和 `0 处不同`。没有空格的标题，两种写法结果相同。差别只在“多个空格”“开头结尾的空格”这些奇怪的情况里露出来。

**关键要点**：并排比较的价值就在这里。两个函数在正常的输入上结果相同，差别只在奇怪的情况里才露出来。换代码之前，先把这样的输入收集起来。差别由你发现，不由用户发现。这正是错误三说的：规则一变，先给测试样本加一条。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：给一个项目挑出第一小块</strong>（点击展开）</summary>

**挑战**：这一题不用写代码，只动笔。一个小组有一个网上商店，全部用 JavaScript 写。项目里有下面六样活。请给每一样做两个判断。第一，它属于“先从哪儿开始”那一节四类活里的哪一类，照那张表填。第二，现在换不换成 Rust。换不换不能光看类别，还要看这一样本身：稳不稳定，和别的代码黏不黏，时间花在计算上还是等待上。

1. 页面上的“加入购物车”按钮，和它点一下的小动画。
2. 每天半夜跑一次的脚本：读当天的订单文件，算出营业额，写成一个 JSON 文件。写好以后半年没改过。
3. 把商品图片缩小成缩略图的一段代码。很慢，时间都花在一个像素一个像素地算上。
4. 登录那条路由。大部分时间在等数据库查密码。
5. 结算页面。它的数据被项目里十几个地方读和改，产品部每周都要改它。
6. 项目里解析店铺自定义配置文件的一段代码。它不是一个独立的程序。进去一段文字，出来一张键值表。文件一大，它要算上好几秒。还经常在奇怪的输入上悄悄给出错的结果。

步骤：

1. 拿一张纸，画一张三列的表：活、属于哪一类、换不换。
2. 对每一样活，照“先从哪儿开始”的三步问一遍。它有没有边界？它的时间花在计算上，还是等待上？它坏了要不要紧？
3. 六样都写完，再看参考答案。

<details>
<summary>🔑 参考答案</summary>

| 活 | 哪一类 | 换不换 | 为什么 |
|---|---|---|---|
| 1 按钮 | 和别的代码黏在一起的部分 | 先别动 | 用户界面是 JavaScript 的家。前面“什么时候不要迁移”说过 |
| 2 半夜脚本 | 命令行小工具 | 最先换 | 读文件、写文件，边界最清楚。半年没改过，稳定。半夜坏了，白天就能发现 |
| 3 缩略图 | 算得慢的一段 | 第二个换 | 时间花在计算上，换了才快。要多学 `wasm-pack` 或 `napi-rs` 才能接进去 |
| 4 登录路由 | 一个独立的后端服务 | 先别换 | 类别照表填。可这一样本身不适合先换：时间花在等数据库上，换了语言没用，该修的是那条查询。登录又太关键，坏了是灾难 |
| 5 结算页面 | 和别的代码黏在一起的部分 | 先别动 | 共用状态，没有边界。还天天在变，不稳定 |
| 6 配置解析 | 算得慢的一段 | 第二个换 | 它不是一个独立的程序，所以不算命令行小工具。它是项目里的一段计算：进去文字，出来数据，边界最清楚。文件大时慢，Rust 的检查又正好治“悄悄出错” |

第 2 样是最好的第一块。它三步全过：有边界，时间花在计算上，半夜坏了也不影响白天的生意。它和第 1 步那个“哪些用户还没激活”的工具是同一类。第 4 样说明了一件事：类别只说明“换起来难不难”，这一样本身合不合适，还要再问一遍。

**关键要点**：先找边界，再量时间，最后挑小的、不关键的。四类活里，稳定的命令行小工具最适合当第一块。黏在一起的部分，留到最后再说。

</details>
</details>

***
