## 写给 Python 开发者的地道 Rust 写法 {#idiomatic-rust-for-python-developers}

> **你将学到什么：** 要养成的 10 个好习惯；常见的坑和对应的补救办法；一份按部就班安排好的 3 个月学习路线；
> 完整的 Python→Rust 对照表（“罗塞塔石碑”）；以及推荐的学习资源。
>
> **难度：** 🟡 中级

这一章不再教新的语法，而是把前面各章里“怎样把 Rust 写得地道”的好习惯集中列一遍，再配上常犯的错误、性能对比、学习计划和练习。

先打个比方。

> **💡 生活比喻**
> 前面各章教的，是每一样食材怎么切、每一件工具怎么用。这一章不一样，它像贴在厨房墙上的一张**厨房守则**：上面写着老厨师的好习惯（刀用完马上放回原处）、几种常犯的失误和补救办法（盐放多了怎么办）、一张“新旧菜谱用料对照表”，还有一份“从新手练到大厨要多久”的练习计划。
>
> 对应到程序里：食材和工具是 Rust 的各种语法；好习惯是下面要讲的 10 条；失误和补救办法是“常见的坑”那一节；对照表是“罗塞塔石碑”；练习计划是 3 个月的学习路线。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **地道（idiomatic）**：老手们习惯的、最能发挥这门语言长处的写法。别人一读，就知道这是懂行的人写的。
> - **坑（pitfall）**：容易做错、出了问题又不好查的地方。
> - **罗塞塔石碑（Rosetta Stone）**：一块刻着同一段文字好几种写法的石碑，学者靠它破译了古埃及的象形文字。这里是“对照表”的意思：同一件事，Python 怎么写、Rust 怎么写，并排列出来，方便对照。

```mermaid
flowchart LR
    A["🟢 第 1–2 周<br/>打基础<br/>'怎么编译不过？'"] --> B["🟡 第 3–4 周<br/>核心概念<br/>'哦，它是在保护我'"] 
    B --> C["🟡 第 2 个月<br/>中级<br/>'我明白这为什么重要了'"]
    C --> D["🔴 第 3 个月起<br/>高级<br/>'在编译期就抓到了一个 bug！'"]
    D --> E["🏆 第 6 个月<br/>运用自如<br/>'写哪种语言都更厉害了'"]
    style A fill:#d4edda
    style B fill:#fff3cd
    style C fill:#fff3cd
    style D fill:#f8d7da
    style E fill:#c3e6cb,stroke:#28a745
```

这张图从左到右画的是学 Rust 的几个阶段。每个框里有三行字：最上面是颜色圆点和大致时间（🟢 入门、🟡 中级、🔴 高级），中间是这个阶段的名字，下面引号里是学到那一步时你心里的话。可以对照着看看，自己现在走到了哪一步。

### 要养成的 10 个好习惯

下面 10 条，是写给 Python 开发者的 Rust 好习惯。每一条先说做法，破折号后面说原因。

1. **遇到枚举，用 `match`，别用 `if isinstance()`**
   ```python
   # Python                              # Rust
   if isinstance(shape, Circle): ...     match shape { Shape::Circle(r) => ... }
   ```

   代码块里，左边（写着 `# Python` 的那一半）是 Python 的写法：用 `isinstance(shape, Circle)` 判断 `shape` 是不是 `Circle` 这个类。右边（写着 `# Rust` 的那一半）是 Rust 的写法：用 `match` 拿 `shape` 去和 `Shape::Circle(r)` 这个样子对一对，对上了，就把里面的 `r` 取出来用。

2. **让编译器给你带路**——认真读报错信息。Rust 的编译器是所有语言里最好的：它不光告诉你哪儿错了，还告诉你怎么改。

3. **函数的参数，优先用 `&str`，别用 `String`**——接收最通用的那种类型。`&str` 既能接 `String`，也能接字符串字面量。

4. **用迭代器，别用按下标的循环**——迭代器链写出来更地道，而且常常比 `for i in 0..vec.len()` 更快。

5. **放心用 `Option` 和 `Result`**——别对什么都 `.unwrap()`。要用 `?`、`map`、`and_then`、`unwrap_or_else`。

6. **放心大胆地派生 trait**——大多数结构体上都该写上 `#[derive(Debug, Clone, PartialEq)]`。它不花任何代价，而且让写测试更容易。

7. **雷打不动地用 `cargo clippy`**——它能查出好几百种写法上的和正确性上的问题。把它当成 Rust 版的 `ruff`。

8. **别跟借用检查器较劲**——如果你正在跟它较劲，多半是你把数据的结构安排错了。改一改代码，让“谁归谁管”清清楚楚。

9. **写状态机用枚举**——别用字符串当标记，也别用布尔值，用枚举。编译器会保证每一种状态你都处理到了。

10. **先 clone，以后再优化**——学的时候，想用 `.clone()` 就用，先绕开所有权带来的麻烦。只有性能分析表明确实有需要了，才去优化。

> **📖 名词解释**
> - **`match` 和 `isinstance()`**：Python 的 `isinstance(shape, Circle)` 是在问：“`shape` 是不是 `Circle` 这个类？”Rust 的 `match` 是拿一个值去和几种“样子”逐个对照，对上哪一种，就按哪一种处理，而且编译器会检查你一种情况都没漏。
> - **字符串字面量（string literal）**：直接写在代码里、带引号的那段文字，比如 `"hello"`。
> - **迭代器链（iterator chain）**：迭代器是一条传送带，每次吐出一个元素；把几个迭代器首尾相接，像流水线上一道接一道的工序，就是迭代器链。`for i in 0..vec.len()` 是按下标 0、1、2……一个一个去取的循环。
> - **`.unwrap()` 和 panic**：`Option` 和 `Result` 都是盒子，里面可能有东西，也可能没有（`None`），或者装的是一次失败（`Err`）。`.unwrap()` 是不管三七二十一，硬把东西掏出来；盒子里要是空的、或者装的是错误，程序就当场崩溃。这种崩溃叫 **panic**。
> - **`?`、`map`、`and_then`、`unwrap_or_else`**：四种好好处理盒子的办法。`?`：盒子里是成功的结果，就把东西取出来接着往下走；是失败，就把失败原样交回给上一级。`map`：成功的话，对里面的东西做一步加工。`and_then`：和 `map` 像，只是这一步加工本身也可能失败。`unwrap_or_else`：盒子里是空的，就按你给的办法另算一个值出来。
> - **派生（derive）**：在结构体上面写一行 `#[derive(...)]`，让编译器自动替你把括号里那几个 trait 的实现写好，不用自己动手。trait 是一张“能力清单”，规定会做哪些事。
> - **`cargo clippy`**：Rust 自带的一位“挑刺的审稿人”。它读你的代码，把写法不够好、或者可能有问题的地方一条一条列出来。`ruff` 是 Python 那边干类似事情的常用工具：检查代码写法，顺手整理。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。规矩是：很多人可以同时只读借，但同一时刻只能有一个人可写借。
> - **状态机（state machine）**：进度记录册，记着做到第几步、每一步是什么情况。用枚举写状态机，就是把每一步写成枚举的一种情况。
> - **`.clone()`**：复制一份。复制出来的新的一份归你，原来那份还是原来的主人的。
> - **性能分析（profiling）**：给程序计时、数次数，查出时间到底花在哪一段代码上。

### Python 开发者常犯的错误

| 错误做法 | 为什么是错的 | 怎么改 |
|---------|-----|-----|
| `.unwrap()` 用得到处都是 | 程序运行时会崩溃（panic） | 改用 `?` 或 `match` |
| 该用 `&str` 的地方用了 `String` | 多做了一次没必要的内存分配 | 参数用 `&str` |
| `for i in 0..vec.len()` | 写法不地道 | 改成 `for item in &vec` |
| 不理 clippy 的警告 | 白白错过轻松就能做的改进 | 跑 `cargo clippy` |
| `.clone()` 调用太多 | 有性能上的开销 | 重新整理所有权 |
| 一个巨大无比的 `main()` 函数 | 很难写测试 | 把代码拆到 `lib.rs` 里 |
| 不用 `#[derive()]` | 重复造轮子 | 派生常用的 trait |
| 一出错就 panic | 崩溃以后没法恢复 | 返回 `Result<T, E>` |

这张表从左到右三栏：错在哪、为什么错、怎么改。

> **📖 名词解释**
> - **内存分配（allocation）**：在内存里给一份数据找地方、登记上。这一步要花时间，能省就省。
> - **重复造轮子（re-inventing the wheel）**：别人早就写好的东西，自己又从头写一遍。
> - **`lib.rs`**：Rust 项目里放“库”的那部分代码的文件，和放 `main()` 的 `main.rs` 相对。把干活的代码从 `main()` 里搬到这儿，测试才好直接调用它们。

***

## 性能对比

口说 Rust 快没有用，下面用数字来比。两张表都是纯文本，原样照搬，里面的英文不动；每张表的后面用中文说一遍。

### 基准测试：常见操作
```text
Operation              Python 3.12    Rust (release)    Speedup
─────────────────────  ────────────   ──────────────    ─────────
Fibonacci(40)          ~25s           ~0.3s             ~80x
Sort 10M integers      ~5.2s          ~0.6s             ~9x
JSON parse 100MB       ~8.5s          ~0.4s             ~21x
Regex 1M matches       ~3.1s          ~0.3s             ~10x
HTTP server (req/s)    ~5,000         ~150,000          ~30x
SHA-256 1GB file       ~12s           ~1.2s             ~10x
CSV parse 1M rows      ~4.5s          ~0.2s             ~22x
String concatenation   ~2.1s          ~0.05s            ~42x
```

表里从左到右四栏：做的是哪件事、Python 3.12 花了多久、Rust 正式发布版花了多久、Rust 快了多少倍。`~` 表示“大约”，`s` 表示秒。逐行看：

- Fibonacci(40)：算斐波那契数列的第 40 项，一道经典的算题。Python 约 25 秒，Rust 约 0.3 秒，快约 80 倍。
- Sort 10M integers：给 1000 万个整数排序。约 5.2 秒对约 0.6 秒，快约 9 倍。
- JSON parse 100MB：解析 100 MB 的 JSON 数据。约 8.5 秒对约 0.4 秒，快约 21 倍。
- Regex 1M matches：用正则表达式做 100 万次匹配。约 3.1 秒对约 0.3 秒，快约 10 倍。
- HTTP server (req/s)：HTTP 服务器每秒能处理多少个请求（req/s 是 requests per second，“每秒请求数”）。Python 约 5,000 个，Rust 约 150,000 个，约 30 倍。
- SHA-256 1GB file：给一个 1 GB 的文件算 SHA-256 校验值。约 12 秒对约 1.2 秒，快约 10 倍。
- CSV parse 1M rows：解析 100 万行的 CSV 数据。约 4.5 秒对约 0.2 秒，快约 22 倍。
- String concatenation：把很多段字符串拼接起来。约 2.1 秒对约 0.05 秒，快约 42 倍。

> **📖 名词解释**
> - **基准测试（benchmark）**：让不同的程序做同一件事，量一量各花多少时间、占多少内存，用来比较快慢。
> - **release 模式**：编译正式发布版时用的模式，编译器会多花工夫做优化，程序跑得快。平时开发用的 debug 模式编译得快，但程序跑得慢。
> - **正则表达式（regex）**：一种按“样子”找文字的写法，比如“找出所有连续的数字”。
> - **JSON 和 CSV**：两种常见的、用纯文本存数据的格式。JSON 把数据写成花括号里的“键: 值”；CSV 一行一条记录，各项用逗号隔开。
> - **SHA-256**：一种校验值算法。给它一份数据，它算出一串固定长度的“指纹”，数据变了一点，指纹就完全不同。
> - **HTTP 服务器**：在网络上等着别人来要网页或数据、收到了就回一份的程序。

> **注意**：Python 配上 C 语言写的扩展（比如 NumPy）以后，在做数值计算时，差距会大大缩小。上面这些基准测试比的是纯 Python 对纯 Rust。

> **📖 名词解释**
> - **C 扩展（C extension）**：用 C 语言写出来、专门给 Python 调用的模块，跑得比纯 Python 快得多。NumPy 是 Python 里做数值计算最有名的库，靠的就是 C 扩展。

### 内存占用
```text
Python:                                 Rust:
─────────                               ─────
- Object header: 28 bytes/object       - No object header
- int: 28 bytes (even for 0)           - i32: 4 bytes, i64: 8 bytes
- str "hello": 54 bytes                - &str "hello": 16 bytes (ptr + len)
- list of 1000 ints: ~36 KB            - Vec<i32>: ~4 KB
  (8 KB pointers + 28 KB int objects)
- dict of 100 items: ~5.5 KB           - HashMap of 100: ~2.4 KB

Total for typical application:
- Python: 50-200 MB baseline           - Rust: 1-5 MB baseline
```

这张表左边是 Python，右边是 Rust，一行比一样东西。字节（byte）、KB、MB 都是计量内存大小的单位，1 KB = 1024 字节，1 MB = 1024 KB。

- 对象头：Python 里每个对象都带着一个“对象头”，每个对象占 28 字节；Rust 没有对象头。
- 整数：Python 的 `int` 占 28 字节，连 0 也一样；Rust 的 `i32` 占 4 字节，`i64` 占 8 字节。
- 字符串 `"hello"`：Python 的 `str` 占 54 字节；Rust 的 `&str` 只占 16 字节（一个指针加一个长度）。
- 1000 个整数组成的列表：Python 约 36 KB，其中 8 KB 是指针、28 KB 是整数对象本身；Rust 的 `Vec<i32>` 约 4 KB。
- 100 项的字典：Python 的 `dict` 约 5.5 KB；Rust 的 100 项 `HashMap` 约 2.4 KB。

最后两行说的是一个典型的应用程序的基础内存占用（baseline）：什么正经事都还没干，就先占着这么多。Python 要 50–200 MB，Rust 只要 1–5 MB。

> **📖 名词解释**
> - **对象头（object header）**：Python 里每个对象头上都挂着的一小段信息，记着“我是什么类型”“现在有几处地方在用我”之类的事。
> - **指针（pointer）**：记着“某样东西放在内存的哪个位置”的一个地址。
> - **基础内存占用（baseline）**：程序刚启动、还没开始干正经事时就已经占着的内存。

***

## 常见的坑和解决办法 {#common-pitfalls-and-solutions}

下面是四个常见的坑。每个坑先看代码，再说为什么。

### 坑 1：“借用检查器不让我这么写”

标题里引号中的话，就是你被编译器拦下时心里的抱怨。先看代码：

```rust
// 问题：想一边遍历，一边修改
let mut items = vec![1, 2, 3, 4, 5];
// for item in &items {
//     if *item > 3 { items.push(*item * 2); }  // ❌ 别人还在只读借用的时候，你不能再去可写借用
// }

// 解法 1：先把要加的内容收集起来，遍历结束以后再动手
let additions: Vec<i32> = items.iter()
    .filter(|&&x| x > 3)
    .map(|&x| x * 2)
    .collect();
items.extend(additions);

// 解法 2：用 retain / extend
items.retain(|&x| x <= 3);
```

> **💡 生活比喻**
> 你把笔记本借给同学看（只读借），他还没看完，你就想抢过来在上面写字（可写借）。这不行：一个在读、一个在写，读的人就会看到写了一半的内容。
>
> 解法 1 就像：先把要加的内容写在便利贴上，等同学看完、把笔记本还给你了，再把便利贴一起贴进去。
>
> 对应到程序里：笔记本是 `items`；`for item in &items` 是只读借；`items.push(...)` 是想写；便利贴是 `additions`，最后用 `items.extend(additions)` 一次贴上去。

被注释掉的那三行，就是出问题的写法：`for item in &items` 是把 `items` 只读借过来，一个一个地看；看着看着，又想用 `items.push(...)` 往里面加东西。加东西是“写”，按借用的规矩，别人还在读的时候不能写，所以编译器不放行（注释里的 ❌ 说的就是这件事）。

两种解法：

- 解法 1：先用一条迭代器链，把“大于 3 的数，各自乘 2”收集进一个新的 `Vec`，存进变量 `additions`；等遍历结束、只读借用已经还回去了，再用 `items.extend(additions)` 一次加进去。
- 解法 2：直接用 `retain`。`retain` 的意思是“只留下满足条件的元素”：这里留下小于等于 3 的，其余的删掉。

### 坑 2：“字符串类型也太多了”

Rust 里装文字的类型不止一种，容易让人不知道该选哪个。拿不准的时候，照这段代码注释里的三条来：

```rust
// 拿不准的时候，照这三条来：
// - 函数的参数用 &str
// - 结构体的字段和返回值用 String
// - 直接写在代码里的文字（比如 "hello"）是 &str，凡是需要 &str 的地方都能用

fn process(input: &str) -> String {    // 收 &str，返回 String
    format!("Processed: {}", input)
}
```

一句话总结：**函数收参数用 `&str`，结构体的字段和返回值用 `String`**。`&str` 是借来的一段文字，只能看；`String` 是自己拥有一段文字的盒子，可以往里加、往外减。函数收参数时收“借来的”最省事：别人手里的 `String` 和直接写在代码里的 `"hello"`，都能传进来。

### 坑 3：“我好想念 Python 的简单”

标题这句话说的是：Python 里的一行，到了 Rust 要写好几行。

```rust
// Python 里的一行写法：
// result = [x**2 for x in data if x > 0]

// Rust 里等价的写法：
let result: Vec<i32> = data.iter()
    .filter(|&&x| x > 0)
    .map(|&x| x * x)
    .collect();

// 写起来是啰嗦了一点，但是：
// - 编译期就保证类型安全
// - 快 10 到 100 倍
// - 运行时不可能出现类型错误
// - 内存是什么时候分配的，写得明明白白（.collect()）
```

两种写法是这样对上的：`if x > 0` 对应 `.filter(|&&x| x > 0)`（只留下大于 0 的），`x**2` 对应 `.map(|&x| x * x)`（每个数算平方），最外面那对中括号对应 `.collect()`（把结果收集成一个新的 `Vec`）。

### 坑 4：“我的 REPL 去哪儿了？”

> **📖 名词解释**
> - **REPL**（也叫“交互式解释器”）：打开以后敲一行代码，回车，立刻看到结果；再敲一行，再看结果。Python 装好以后，在命令行里敲 `python` 进去的那个 `>>>` 界面，就是 REPL。Rust 的代码要先编译成程序才能跑，所以 Rust 没有 REPL。
> - **调试（debug）**：找出程序哪里不对的过程。
> - **`dbg!()`**：一个宏（会写代码的代码），打印一个表达式的值，顺便告诉你它是哪个文件、哪一行里的。调试的时候用它快速看一眼变量。
> - **`cargo watch`**：一个单独安装的小工具，它盯着你的文件，你一保存，它就自动替你跑你指定的命令。

```rust
// Rust 没有 REPL。可以改用这些办法：
// 1. 把 `cargo test` 当成你的 REPL —— 写几个小测试来试东西
// 2. 用 Rust Playground（play.rust-lang.org）做快速实验
// 3. 用 `dbg!()` 宏快速打印调试信息
// 4. 用 `cargo watch -x test`，一保存文件就自动跑测试

#[test]
fn playground() {
    // 把这个测试当成你的“REPL”——用 `cargo test playground` 来运行它
    let result = "hello world"
        .split_whitespace()
        .map(|w| w.to_uppercase())
        .collect::<Vec<_>>();
    dbg!(&result);  // 打印出来是：[src/main.rs:5] &result = ["HELLO", "WORLD"]
}
```

没有 REPL，就把一个很小的测试当成 REPL：写一行，跑一下，看结果。`cargo test playground` 只会跑名字里带 `playground` 的测试，不用等所有测试都跑一遍。这个测试把 `"hello world"` 按空白切开、把每个词变成大写、再收进一个 `Vec`，最后用 `dbg!()` 打印出来。

***

## 学习路线和资源 {#learning-path-and-resources}

下面是一份 3 个月的学习计划，按时间分成四段。每项前面的方框 `[ ]` 是待办清单里的勾选框：做完一项，打一个勾。

### 第 1–2 周：打基础
- [ ] 安装 Rust，装好 VS Code，再配上 rust-analyzer
- [ ] 读完本指南的第 1–4 章（类型、控制流）
- [ ] 把 Python 脚本改写成 Rust，写 5 个小程序
- [ ] 用熟 `cargo build`、`cargo test`、`cargo clippy`

### 第 3–4 周：核心概念
- [ ] 读完第 5–8 章（结构体、枚举、所有权、模块）
- [ ] 把一个处理数据的 Python 脚本改写成 Rust
- [ ] 练 `Option<T>` 和 `Result<T, E>`，练到用起来很自然
- [ ] 认真读编译器的报错信息——那是在教你

### 第 2 个月：中级
- [ ] 读完第 9–12 章（错误处理、trait、迭代器）
- [ ] 用 `clap` 和 `serde` 做一个命令行工具
- [ ] 给一个 Python 项目的热点，写一个 PyO3 扩展
- [ ] 练迭代器链，练到感觉和写列表推导式一样顺手

### 第 3 个月：高级
- [ ] 读完第 13–16 章（并发、unsafe、测试）
- [ ] 用 `axum` 和 `tokio` 做一个网络服务
- [ ] 给一个开源的 Rust 项目做贡献
- [ ] 读一读《Programming Rust》（O'Reilly 出版），理解得更深

> **📖 名词解释**
> - **VS Code 和 rust-analyzer**：VS Code 是一款常用的代码编辑器；rust-analyzer 是装在它里面的“编程助手”，能自动补全代码、当场指出编译错误。
> - **`clap` 和 `serde`**：两个常用的 crate。`clap` 用来接收和解析命令行参数（使用者在命令行里敲进去的选项和值）；`serde` 用来做序列化和反序列化（把数据打包成文字，或者拆包还原）。
> - **热点（hotspot）**：程序里跑的次数最多、最花时间的那一小块代码。PyO3 是让 Rust 和 Python 互相调用的库；PyO3 扩展就是用 Rust 写出来、给 Python 用的一块功能。
> - **`axum` 和 `tokio`**：`tokio` 是 Rust 的异步运行时（负责催单的服务台），`axum` 是建在它上面的一个库，用来写网络服务（网站后端这一类程序）。
> - **开源（open-source）**：代码是公开的，任何人都能看，也能帮忙改进。

### 推荐资源
- **The Rust Book**（Rust 官方教程）：https://doc.rust-lang.org/book/（官方出的，非常好）
- **Rust by Example**（照着例子学）：https://doc.rust-lang.org/rust-by-example/（边做边学）
- **Rustlings**：https://github.com/rust-lang/rustlings（练习题）
- **Rust Playground**（Rust 在线练习场）：https://play.rust-lang.org/（在线编译器）
- **This Week in Rust**（Rust 本周动态）：https://this-week-in-rust.org/（简报）
- **PyO3 Guide**（PyO3 指南）：https://pyo3.rs/（Python 和 Rust 之间的桥）
- **Comprehensive Rust**（Google 出品）：https://google.github.io/comprehensive-rust/

### Python → Rust 对照表（罗塞塔石碑） {#rosetta-stone-python-to-rust}

这张表把常见的 Python 写法和对应的 Rust 写法并排列出来，最右边一栏是讲它的章节号。

| Python | Rust | 讲的章节 |
|--------|------|---------|
| `list` | `Vec<T>` | 5 |
| `dict` | `HashMap<K,V>` | 5 |
| `set` | `HashSet<T>` | 5 |
| `tuple` | `(T1, T2, ...)` | 5 |
| `class` | `struct` + `impl` | 5 |
| `@dataclass` | `#[derive(...)]` | 5, 12a |
| `Enum` | `enum` | 6 |
| `None` | `Option<T>` | 6 |
| `raise`/`try`/`except` | `Result<T,E>` + `?` | 9 |
| `Protocol`（PEP 544） | `trait` | 10 |
| `TypeVar` | 泛型 `<T>` | 10 |
| `__dunder__` 方法 | trait（`Display`、`Add` 等） | 10 |
| `lambda` | `\|args\| body` | 12 |
| 生成器的 `yield` | `impl Iterator` | 12 |
| 列表推导式 | `.map().filter().collect()` | 12 |
| `@decorator` | 高阶函数或宏 | 12a, 15 |
| `asyncio` | `tokio` | 13 |
| `threading` | `std::thread` | 13 |
| `multiprocessing` | `rayon` | 13 |
| `unittest.mock` | `mockall` | 14a |
| `pytest` | `cargo test` + `rstest` | 14a |
| `pip install` | `cargo add` | 8 |
| `requirements.txt` | `Cargo.lock` | 8 |
| `pyproject.toml` | `Cargo.toml` | 8 |
| `with`（上下文管理器） | 基于作用域的 `Drop` | 15 |
| `json.dumps/loads` | `serde_json` | 15 |

> **📖 名词解释**
> - **`__dunder__` 方法**：Python 里名字两头各带两条下划线的方法，比如 `__init__`、`__add__`（dunder 是 double underscore，“双下划线”）。它们规定了一个对象遇到某种操作时怎么做。Rust 里管这件事的是 trait：`Display` 规定怎么变成一段文字，`Add` 规定加法怎么做。
> - **高阶函数（higher-order function）**：接收函数当参数、或者把函数当结果交回来的函数。
> - **上下文管理器（context manager）**：Python 里 `with` 后面跟的东西。进了 `with` 那一块，先做一段准备工作；出来的时候，自动做一段收尾（比如把文件关上）。Rust 里对应的办法是 `Drop`：东西离开作用域（它所在的那对大括号）时，自动清理。

***

## 最后想对 Python 开发者说的话

下面这几段话放在代码块里，是英文原文，照原样保留。先用中文说一遍它的意思。

```rust
What you'll miss from Python:
- REPL and interactive exploration
- Rapid prototyping speed
- Rich ML/AI ecosystem (PyTorch, etc.)
- "Just works" dynamic typing
- pip install and immediate use

What you'll gain from Rust:
- "If it compiles, it works" confidence
- 10-100x performance improvement
- No more runtime type errors
- No more None/null crashes
- True parallelism (no GIL!)
- Single binary deployment
- Predictable memory usage
- The best compiler error messages in any language

The journey:
Week 1:   "Why does the compiler hate me?"
Week 2:   "Oh, it's actually protecting me from bugs"
Month 1:  "I see why this matters"
Month 2:  "I caught a bug at compile time that would've been a production incident"
Month 3:  "I don't want to go back to untyped code"
Month 6:  "Rust has made me a better programmer in every language"
```

你会想念 Python 的这几样东西：

- REPL 和交互式的摸索
- 快速做原型的速度
- 丰富的机器学习 / 人工智能生态（PyTorch 等）
- “随手就能跑”的动态类型
- pip install 装完马上就能用

你会从 Rust 得到这几样东西：

- “只要能编译通过，它就能用”的信心
- 10 到 100 倍的性能提升
- 再也没有运行时的类型错误
- 再也不会因为 None / null 崩溃
- 真正的并行（没有 GIL！）
- 只有一个可执行文件，部署起来简单
- 可以预料的内存占用
- 所有语言里最好的编译器报错信息

这一路走来，你的心情会这样变化：

- 第 1 周：“编译器为什么这么讨厌我？”
- 第 2 周：“哦，原来它是在保护我，不让我写出 bug”
- 第 1 个月：“我明白这为什么重要了”
- 第 2 个月：“我在编译期就抓住了一个 bug，要不然它就会变成一起线上事故”
- 第 3 个月：“我不想再回去写没有类型的代码了”
- 第 6 个月：“Rust 让我不管写哪种语言，都比以前写得更好”

> **📖 名词解释**
> - **原型（prototype）**：先粗粗做出的一个能跑的版本，用来看思路对不对，不追求完善。
> - **生态（ecosystem）**：一门语言周围，大家写好的库、工具和教程的总和。PyTorch 是 Python 里做机器学习最有名的库之一。
> - **部署（deployment）**：把做好的程序交到要运行它的电脑上，让它跑起来。Rust 编译出来就是一个可执行文件（在 Windows 上是一个 .exe 文件），拷过去就能用。
> - **线上事故（production incident）**：程序正式运行、有人在用的时候出了问题。

---

## 练习

<details>
<summary><strong>🏋️ 练习：代码审查清单</strong>（点击展开）</summary>

**挑战**：审查下面这段 Rust 代码（它是一位 Python 开发者写的），找出 5 处可以改得更地道的改进：

```rust
fn get_name(names: Vec<String>, index: i32) -> String {
    if index >= 0 && (index as usize) < names.len() {
        return names[index as usize].clone();
    } else {
        return String::from("");
    }
}

fn main() {
    let mut result = String::from("");
    let names = vec!["Alice".to_string(), "Bob".to_string()];
    result = get_name(names.clone(), 0);
    println!("{}", result);
}
```

先自己动手找一找，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

一共可以改进 5 处：

```rust
// 1. 参数用 &[String]，不要用 Vec<String>（不要把整个 vec 的所有权都要过来）
// 2. 下标用 usize（不要用 i32 —— 下标永远不可能是负数）
// 3. 返回 Option<&str>，不要用空字符串（要用上类型系统！）
// 4. 用 .get()，不要自己手动做边界检查
// 5. 在 main 里不要 clone()——传一个引用过去

fn get_name(names: &[String], index: usize) -> Option<&str> {
    names.get(index).map(|s| s.as_str())
}

fn main() {
    let names = vec!["Alice".to_string(), "Bob".to_string()];
    match get_name(&names, 0) {
        Some(name) => println!("{name}"),
        None => println!("Not found"),
    }
}
```

> **📖 名词解释**
> - **代码审查（code review）**：读别人（或者自己）写好的代码，找出可以改得更好的地方。
> - **哨兵值（sentinel value）**：拿一个普通的值来兼职表示“没有这东西”，比如用空字符串 `""` 表示“没找到”。麻烦在于：读到 `""` 的人得事先知道这个约定，编译器更是完全不知道它有特殊含义。`Option` 的 `None` 是明明白白写着“没有”。
> - **边界检查（bounds check）**：伸手去拿第 `index` 个元素之前，先确认 `index` 没有超出范围。`.get()` 自带这一步：在范围内就给出 `Some(元素)`，超出了就给 `None`，不会崩溃。
> - **`usize` 和 `i32`**：`i32` 是带正负号的整数，可以是负数；`usize` 是不带负号的整数，专门用来数个数、当下标。下标本来就不可能是负数，所以用 `usize` 更合适。

**关键要点**：下面这些 Python 习惯，到了 Rust 里会帮倒忙：什么都复制一份（应该用借用）；用 `""` 这类哨兵值（应该用 `Option`）；借用一下就够用，却把所有权要了过去；用带正负号的整数当下标。

</details>
</details>

***

*《写给 Python 程序员的 Rust 培训指南》全文完*
