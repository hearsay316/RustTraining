# 基准测试 —— 测量真正要紧的东西 🟡

> **你将学到什么：**
> - 为什么用 `Instant::now()` 简单掐一下表，结果靠不住
> - 用统计方法做基准测试的 Criterion.rs，以及更轻量的替代品 Divan
> - 用 `perf`、火焰图和 PGO 给热点做性能分析
> - 在 CI 里搭好持续基准测试，自动抓住性能退步
>
> **另请参阅：** [发布配置](ch07-release-profiles-and-binary-size.md) —— 找到热点以后，怎样优化二进制文件 · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md) —— 流水线里的基准测试任务 · [代码覆盖率](ch04-code-coverage-seeing-what-tests-miss.md) —— 覆盖率告诉你哪些代码被测过，基准测试告诉你哪些代码跑得快

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **基准测试（benchmark）**：给程序里的一段代码“掐表计时”，量出它跑得有多快，再拿结果来做比较。
> - **性能退步（regression）**：改了代码以后，程序反而比以前慢了、变差了。
> - **热点（hot spot）**：程序里花时间最多的那几处代码。
> - **CI（持续集成，Continuous Integration）**：一个自动检查的机器人。每次有人提交代码，它就自动把代码拿来编译、跑测试。这里说的是让它在检查时也跑一遍基准测试。

先打个比方。

> **💡 生活比喻**
> 想知道一个同学跑 100 米要多久，你可以掏出手机，让他跑一次，大概掐一下表，说“差不多 15 秒”。这样的成绩靠不住：也许他没热身，也许你按表按慢了半拍，也许他中间偷了点懒。
>
> 正规比赛不一样：发令枪一响，电子计时器开始计；同一组要跑好几次；还要和上一次的正式成绩比一比，看是进步了还是退步了。
>
> 基准测试就是给程序办的“正式计时赛跑”：跑的不是同学，而是程序里的一段代码；成绩就是“这段代码跑得多快”的数字。

“那些细小的效率问题，大约 97% 的时间里我们都该忘掉：过早优化是万恶之源。但在那关键的 3% 里，有机会我们也不该放过。” —— Donald Knuth（高德纳，计算机科学家）

这里的“过早优化（premature optimization）”是说：还没量过、不知道哪里真的慢，就急着去优化。

难的并不是*写*基准测试，而是写出能给出**有意义、可复现、能指导行动**的数字的基准测试。这一章介绍各种工具和技巧，帮你从“感觉挺快的”一路走到“我们有统计学上的证据：PR #347 让解析吞吐量退步了 4.2%”。

> **📖 名词解释**
> - **有意义、可复现、能指导行动**：数字量的是你真正关心的东西（有意义）；别人照着你的步骤再跑一遍，能得到差不多的结果（可复现）；看了数字就知道该不该改、该改哪里（能指导行动）。
> - **PR（Pull Request，拉取请求）**：一份“我改了一些代码，请检查后合并进主仓库”的申请，每份都有编号。PR #347 就是编号 347 的那一份。
> - **解析（parsing）**：把一段按格式写好的文字拆开、读懂，变成程序里能用的数据。
> - **吞吐量（throughput）**：单位时间里能处理完多少东西。这里说的是单位时间里能解析多少数据。

### 为什么不直接用 `std::time::Instant`？

很顺手的写法是这样的：

```rust
// ❌ 朴素的手动计时 —— 结果靠不住
use std::time::Instant;

fn main() {
    let start = Instant::now();
    let result = parse_device_query_output(&sample_data);
    let elapsed = start.elapsed();
    println!("Parsing took {:?}", elapsed);
    // 问题 1：编译器可能把 `result` 优化掉（死代码消除）
    // 问题 2：只测了一次 —— 没有统计显著性
    // 问题 3：CPU 频率会变、过热会降速、还有别的进程在运行
    // 问题 4：冷缓存和热缓存没有控制
}
```

这段代码先记下开始的时间，跑一次 `parse_device_query_output`，再算出用了多久，打印出来。

> **💡 生活比喻**
> 你花了一下午做了一份报表，可这份报表从来没有人看。老板发现了，就说：“既然没人看，以后这份报表就别做了。”编译器就像这位老板：它发现 `result` 这个结果算出来以后没人用，就可能把这段计算整个省掉 —— 反正做不做，程序看到的结果都一样。
>
> 对应到程序里：报表是 `result`，说“别做了”的老板是编译器，这个“省掉不做”的动作就是死代码消除。
>
> 其余几个问题也能用赛跑来对照：只跑一次（只测一次）；没热身（第一次跑，身体还没活动开）；跑道的状况会变（CPU 的速度不是恒定的，电脑过热还会降速）；旁边有人在抢跑道（电脑上还有别的程序在运行）。

手动计时有这几个问题：

1. **死代码消除（dead code elimination）** —— 如果算出来的结果没人用，编译器可能干脆把这段计算整个跳过。
2. **没有热身（warm-up）** —— 第一次运行的时间里，混进了缓存没命中、JIT 的影响（Rust 里没有这一条，但操作系统的缺页是存在的）和惰性初始化这些额外的开销。
3. **没有统计分析** —— 只测一次，你对波动大小、离群值、置信区间一无所知。
4. **没有性能退步检测** —— 你没法和以前运行的结果比较。

> **📖 名词解释**
> - **编译器（compiler）**：把你写的代码翻译成 CPU 能执行的指令的程序。翻译时它还会自作主张地“走捷径”，让程序更快。
> - **死代码消除（dead code elimination）**：编译器发现某段计算的结果从来没人用，就把它当成“没用的代码”删掉，省得白做。
> - **热身（warm-up）**：正式计时前先空跑几遍，让那些“只有第一次才有”的额外开销先消化掉。
> - **缓存（cache）与缓存没命中（cache miss）**：缓存是 CPU 手边的小抽屉，放着刚用过的数据。要的数据正好在抽屉里，叫“命中”，拿得快；不在，叫“没命中”，要去远处的大仓库（内存）拿，慢得多。“冷缓存”是抽屉还空着，“热缓存”是抽屉里已经有了要用的东西。
> - **JIT（即时编译，Just-In-Time compilation）**：有些语言（比如 Java、JavaScript）是等程序运行起来以后，才边跑边把代码翻译成机器指令，所以刚启动的那一会儿比较慢。Rust 是提前编译好的，没有这个现象。
> - **缺页（page fault）**：操作系统把程序要用的内存分成一页一页，用到哪一页才把哪一页真正准备好。第一次碰到某一页时要多等一下，这就是缺页。
> - **惰性初始化（lazy initialization）**：有些东西不提前准备好，等第一次用到时才临时去建，所以第一次用特别慢。
> - **波动大小（variance）**：多次测量结果上下相差多少。相差得越多，单次结果越不可信。
> - **离群值（outlier）**：和大多数测量结果差得很远的个别数值。比如某一次，电脑刚好在忙别的事，那一次就慢了一大截。
> - **置信区间（confidence interval）**：根据多次测量算出来的一个范围，意思是“真实的值大概率落在这个范围里”。范围越窄，说明测量越可靠。

### Criterion.rs —— 用统计方法做基准测试

> **💡 生活比喻**
> Criterion 像一位严谨的体育老师。同一个项目，他让你反复跑很多次，把每一次的成绩都记下来，然后告诉你：“你的成绩大多落在 13.2 秒到 13.5 秒之间。”他还留着上学期的成绩单，一比就知道你是进步了还是退步了。
>
> 对应到程序里：“反复跑很多次”是多次测量；“落在 13.2 秒到 13.5 秒之间”是置信区间；“上学期的成绩单”是上一次基准测试留下的结果，拿来一比，就能发现性能退步。

[Criterion.rs](https://bheisler.github.io/criterion.rs/book/) 是 Rust **微型基准测试（micro-benchmark）** 事实上的标准。它用统计的方法给出可靠的测量结果，而且能自动发现性能退步。

> **📖 名词解释**
> - **微型基准测试（micro-benchmark）**：只给程序里很小的一段代码（比如一个函数）计时，而不是给整个程序计时。
> - **事实上的标准（de facto standard）**：没有哪份文件规定“必须用它”，但大家都在用，于是它就成了标准。

**怎么配置：**

```toml
# Cargo.toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports", "cargo_bench_support"] }

[[bench]]
name = "parsing_bench"
harness = false  # Use Criterion's harness, not the built-in test harness
```

> **📖 名词解释**
> - **`[dev-dependencies]`**：写在它下面的 crate，只在写测试、跑基准测试这类“开发阶段”才用，不会打进正式发布的程序里。
> - **`[[bench]]`**：告诉 Cargo“我有一个基准测试”。`name = "parsing_bench"` 说明它的文件是 `benches/parsing_bench.rs`。
> - **harness 和 `harness = false`**：harness 是 Cargo 自带的、负责跑测试的那一套。写 `false` 的意思是：不用它，改用 Criterion 自己的那一套来跑基准测试。

**一个完整的基准测试：**

```rust
// benches/parsing_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

/// 解析出来的 GPU 信息的数据类型
#[derive(Debug, Clone)]
struct GpuInfo {
    index: u32,
    name: String,
    temp_c: u32,
    power_w: f64,
}

/// 被测的函数 —— 模拟解析“设备查询”输出的 CSV 文本
fn parse_gpu_csv(input: &str) -> Vec<GpuInfo> {
    input
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let fields: Vec<&str> = line.split(", ").collect();
            if fields.len() >= 4 {
                Some(GpuInfo {
                    index: fields[0].parse().ok()?,
                    name: fields[1].to_string(),
                    temp_c: fields[2].parse().ok()?,
                    power_w: fields[3].parse().ok()?,
                })
            } else {
                None
            }
        })
        .collect()
}

fn bench_parse_gpu_csv(c: &mut Criterion) {
    // 有代表性的测试数据
    let small_input = "0, Acme Accel-V1-80GB, 32, 65.5\n\
                       1, Acme Accel-V1-80GB, 34, 67.2\n";

    let large_input = (0..64)
        .map(|i| format!("{i}, Acme Accel-X1-80GB, {}, {:.1}\n", 30 + i % 20, 60.0 + i as f64))
        .collect::<String>();

    c.bench_function("parse_2_gpus", |b| {
        b.iter(|| parse_gpu_csv(black_box(small_input)))
    });

    c.bench_function("parse_64_gpus", |b| {
        b.iter(|| parse_gpu_csv(black_box(&large_input)))
    });
}

criterion_group!(benches, bench_parse_gpu_csv);
criterion_main!(benches);
```

这段代码里，`parse_gpu_csv` 是被测的函数：它把一行行的 GPU 信息文本，拆成一个个 `GpuInfo`。`c.bench_function(...)` 登记一项基准测试；`b.iter(...)` 括号里的代码，就是被反复计时运行的那一段。

**运行并读懂结果：**

```bash
# Run all benchmarks
cargo bench

# Run a specific benchmark by name
cargo bench -- parse_64

# Output:
# parse_2_gpus        time:   [1.2345 µs  1.2456 µs  1.2578 µs]
#                      ▲            ▲           ▲
#                      │       confidence interval
#                   lower 95%    median    upper 95%
#
# parse_64_gpus       time:   [38.123 µs  38.456 µs  38.812 µs]
#                     change: [-1.2345% -0.5678% +0.1234%] (p = 0.12 > 0.05)
#                     No change in performance detected.
```

输出怎么读：

- `time:` 后面方括号里的三个数，依次是下限、中位数、上限。下限到上限之间，就是注释里说的 95% 置信区间。
- `change:` 那一行是和上一次的结果比较：负数表示变快了，正数表示变慢了。
- 括号里的 `p = 0.12 > 0.05` 是在说：这点差别很可能只是正常波动，不算真的变快或变慢。所以最后写着 “No change in performance detected.”（没有检测到性能变化）。

> **📖 名词解释**
> - **中位数（median）**：把所有成绩从小到大排好，站在正中间的那个数。个别特别快或特别慢的结果，不会把它带偏。
> - **p 值（p-value）**：统计学里用来判断“看到的差别是真的，还是只是运气”的一个数。它越小，越说明差别是真的。通常约定：小于 0.05 才算数。

> **💡 生活比喻**
> `black_box` 就像把输入装进一个不透明的箱子，再交给函数。编译器站在旁边盯着，可它看不穿箱子：不知道里面装的到底是什么，就没法提前把答案算好，只能等程序真正跑起来时，让函数老老实实地现算一遍。

**`black_box()` 做了什么**：它是给编译器的一个提示，用来阻止死代码消除，也阻止编译器做过头的常量折叠。编译器看不穿 `black_box`，所以它必须真的把结果算出来。

> **📖 名词解释**
> - **常量折叠（constant folding）**：编译器在编译时就把能提前算出的计算先算好，比如把 `3 * 4` 直接当成 `12`。做得过了头，就会把本来想在运行时测的那部分计算提前做掉，测出来的时间就不是真实的了。

### 带参数的基准测试和基准测试组

比较多种实现，或者比较不同的输入大小：

```rust
// benches/comparison_bench.rs
use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};

fn bench_parsing_strategies(c: &mut Criterion) {
    let mut group = c.benchmark_group("csv_parsing");

    // 用不同大小的输入分别测试
    for num_gpus in [1, 8, 32, 64, 128] {
        let input = generate_gpu_csv(num_gpus);

        // 设置吞吐量，这样报告里会给出“每秒处理多少字节”
        group.throughput(Throughput::Bytes(input.len() as u64));

        group.bench_with_input(
            BenchmarkId::new("split_based", num_gpus),
            &input,
            |b, input| b.iter(|| parse_split(input)),
        );

        group.bench_with_input(
            BenchmarkId::new("regex_based", num_gpus),
            &input,
            |b, input| b.iter(|| parse_regex(input)),
        );

        group.bench_with_input(
            BenchmarkId::new("nom_based", num_gpus),
            &input,
            |b, input| b.iter(|| parse_nom(input)),
        );
    }
    group.finish();
}

criterion_group!(benches, bench_parsing_strategies);
criterion_main!(benches);
```

> **📖 名词解释**
> - **参数化（parameterized）**：把“输入有多少个 GPU”当成一个可以换来换去的参数。同一份测试代码，对 1、8、32、64、128 这几种大小各跑一遍。
> - **基准测试组（benchmark group）**：把相关的几个基准测试放进同一组里，比如这里都叫 `csv_parsing` 的这一组，方便放在一起比较。
> - **吞吐量（`Throughput`）**：这里用 `Throughput::Bytes` 告诉 Criterion“每一次处理了这么多字节的输入”，报告里就会多给出“每秒处理了多少字节”。

**输出**：Criterion 会在 `target/criterion/report/index.html` 生成一份 HTML 报告，里面有小提琴图（violin plot）、对比图表和性能退步分析 —— 用浏览器打开就能看。

> **📖 名词解释**
> - **HTML**：网页用的文件格式，用浏览器就能打开。
> - **小提琴图（violin plot）**：一种统计图，形状像一把小提琴。图上某一段越宽，说明落在那附近的测量结果越多。

### Divan —— 更轻量的替代品

> **💡 生活比喻**
> Criterion 的写法像填一张专门的表格：要照它的格式，写上 `criterion_group!`、`criterion_main!` 这样的几行。Divan 的写法像贴标签：在函数头顶贴一张 `#[divan::bench]`，它就成了一个基准测试。

[Divan](https://github.com/nvzqz/divan) 是一个比较新的基准测试框架。它不用 Criterion 那种“宏 DSL”，而是用属性宏：

> **📖 名词解释**
> - **框架（framework）**：别人替你搭好骨架的一套工具，你只要把要测的代码填进去。
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **宏 DSL（macro DSL）**：用宏搭出来的一套“小语言”，要照专门的格式调用宏来写配置，比如 `criterion_group!(benches, bench_parse_gpu_csv)`。
> - **属性宏（attribute macro）**：一种宏，写成 `#[...]` 的样子，贴在函数头顶上。`#[divan::bench]` 的意思就是“这个函数是一个基准测试”。

```toml
# Cargo.toml
[dev-dependencies]
divan = "0.1"

[[bench]]
name = "parsing_bench"
harness = false
```

```rust
// benches/parsing_bench.rs
use divan::black_box;

const SMALL_INPUT: &str = "0, Acme Accel-V1-80GB, 32, 65.5\n\
                          1, Acme Accel-V1-80GB, 34, 67.2\n";

fn generate_gpu_csv(n: usize) -> String {
    (0..n)
        .map(|i| format!("{i}, Acme Accel-X1-80GB, {}, {:.1}\n", 30 + i % 20, 60.0 + i as f64))
        .collect()
}

fn main() {
    divan::main();
}

#[divan::bench]
fn parse_2_gpus() -> Vec<GpuInfo> {
    parse_gpu_csv(black_box(SMALL_INPUT))
}

#[divan::bench(args = [1, 8, 32, 64, 128])]
fn parse_n_gpus(n: usize) -> Vec<GpuInfo> {
    let input = generate_gpu_csv(n);
    parse_gpu_csv(black_box(&input))
}

// Divan 的输出是一张干净的表格：
// ╰─ parse_2_gpus   fastest  │ slowest  │ median   │ mean     │ samples │ iters
//                   1.234 µs │ 1.567 µs │ 1.345 µs │ 1.350 µs │ 100     │ 1600
```

**什么时候选 Divan 而不选 Criterion：**
- 接口（API）更简单（用属性宏，样板代码更少）
- 编译更快（依赖更少）
- 适合在开发过程中快速查一查性能

**什么时候选 Criterion：**
- 能用统计方法发现几次运行之间的性能退步
- 带图表的 HTML 报告
- 生态成熟，和 CI 的集成更多

> **📖 名词解释**
> - **Divan 输出表格的各列**：`fastest` 是最快的一次，`slowest` 是最慢的一次，`median` 是中位数，`mean` 是平均值，`samples` 是一共测了多少次，`iters` 是被测代码一共循环运行了多少遍。
> - **API（接口）**：一个库交给使用者的一套入口（函数、类型等）。接口简单，就是说要记的东西少、写起来省事。
> - **样板代码（boilerplate）**：每次都得照抄一遍的固定格式的代码，没什么含金量，可少了它就是跑不起来。
> - **依赖（dependency）**：你的项目要用到的别的 crate。依赖越多，编译要处理的东西就越多。
> - **生态（ecosystem）**：围绕一个工具，别人为它写好的各种配套工具和资料。

### 用 `perf` 和火焰图做性能分析

> **💡 生活比喻**
> 基准测试给出的，是一张只写着“总共花了多少时间”的总账单。性能分析给出的是账单的明细：其中多少花在了“拆分文本”，多少花在了“转成数字”，多少花在了“把结果收进列表”。想省时间，得先看明细，才知道该从哪一项下手。

基准测试告诉你*有多快*；性能分析（profiling）告诉你*时间都花在哪儿了*。

```bash
# Step 1: Build with debug info (release speed, debug symbols)
cargo build --release
# Ensure debug info is available:
# [profile.release]
# debug = true          # Add this temporarily for profiling

# Step 2: Record with perf
perf record --call-graph=dwarf ./target/release/diag_tool --run-diagnostics

# Step 3: Generate a flamegraph
# Install: cargo install flamegraph
# Install: cargo install addr2line --features=bin (optional, speedup cargo-flamegraph)
cargo flamegraph --root -- --run-diagnostics
# Opens an interactive SVG flamegraph

# Alternative: use perf + inferno
perf script | inferno-collapse-perf | inferno-flamegraph > flamegraph.svg
```

上面的命令分三步。第一步，带着调试信息编译发布版：速度还是发布版的速度，但程序里多留了一张对照表。第二步，用 `perf` 把程序运行时的情况录下来。第三步，用 `cargo flamegraph` 把录下的数据画成火焰图，它会打开一张可交互的 SVG 火焰图。最后一条命令是另一种办法：用 `perf` 配合 inferno 这套工具，同样能生成火焰图。

> **📖 名词解释**
> - **`perf`**：Linux 上的性能分析器。程序运行时，它隔一小会儿就“看一眼”CPU 正在执行哪个函数，把看到的都记下来。
> - **调试信息（debug info）**：编译器额外留在程序里的一张对照表，记着“哪条机器指令对应哪个函数、源代码的哪一行”。做性能分析时要靠它，才能在火焰图上认出函数的名字。
> - **SVG**：一种图片文件格式。用浏览器打开以后还能缩放、点击、查看细节，所以说是“可交互的”。
> - **火焰图（flamegraph）**：把性能分析的结果画成的一张图，样子像一片朝上的火苗。图上每一格是一个函数，一格上面叠着的，是它调用的函数。

> **💡 生活比喻**
> 火焰图像一张“谁叫了谁”的组织结构图：最底下是总经理（入口函数），往上一层是他叫来干活的人，再往上是这些人又叫来的人。每个人那一格有多宽，就表示他花了多少时间。看看谁顶着一块最宽的，谁就最费时间。

**怎样看火焰图：**
- **宽度** = 这个函数花掉的时间（越宽 = 越慢）
- **高度** = 调用栈的深度（越高 ≠ 越慢，只是层次更深）
- **底部** = 入口，**顶部** = 真正干活的叶子函数
- 找顶部那些宽宽的“平台” —— 那就是你的热点

> **📖 名词解释**
> - **调用栈（call stack）**：记着“谁叫了谁”的一摞便签。函数 A 调用 B，B 调用 C，C 就摞在最上面。摞得越高，调用得越深。
> - **入口（entry point）**：程序开始执行的地方，也就是图的最底下那一层。
> - **叶子函数（leaf function）**：调用链最顶上、自己不再调用别人的函数。真正干活的往往就是它们。

### 性能分析引导的优化（PGO）

> **💡 生活比喻**
> 食堂师傅想出餐更快。他没有急着改菜谱，而是先记了一个星期的账：哪些菜点得最多，每道菜客人常加什么配料。摸清了这些，他把最常用的食材挪到最顺手的位置。菜还是那些菜，做法也没变，可因为“照着客人的习惯重新摆过了”，整体就是快了。
>
> 对应到程序里：记账，是收集程序平时怎么运行的数据；客人最常点的菜，是程序最常走的分支；重新摆放食材，是编译器照着这些数据来调整优化。

PGO 全称 Profile-Guided Optimization，意思是“照着性能分析的结果来优化”。它是一种编译器优化技术，用来提升 **CPU 密集型**应用的性能。PGO 的基本思路是：先收集程序平时是怎么运行的数据（比如它通常会走哪条分支），再拿这些数据来指导优化，比如内联、机器码的排布、寄存器分配等。

> **📖 名词解释**
> - **CPU**：电脑里真正负责计算的零件，程序里的计算几乎都是它做的。
> - **CPU 密集型（CPU-intensive）**：程序的大部分时间都花在 CPU 计算上，而不是在等硬盘、等网络。
> - **分支（branch）**：程序里的“岔路口”，比如一个 `if` 判断：条件成立走这边，不成立走那边。
> - **内联（inlining）**：把被调用的那个函数的代码，直接抄到调用它的地方，省掉“跳过去、再跳回来”的开销。
> - **机器码排布（machine-code layout）**：机器指令在最终程序里的先后摆放顺序。把常常挨着执行的指令放得近些，CPU 取起来更快。
> - **寄存器分配（register allocation）**：寄存器是 CPU 手边最快的几个小格子。决定哪些数据放在这些格子里，就是寄存器分配。

收集程序运行数据有好几种办法。一种是让程序在性能分析器（比如 `perf`）里跑；另一种是做一个**带插桩的二进制文件（instrumented binary）**，也就是把“收集数据”的功能直接做进程序里，然后运行它。后一种办法给出的数据通常更准确，Rust 编译器（rustc）支持的也是这一种。

> **📖 名词解释**
> - **性能分析器（profiler）**：拿着秒表和记录本、站在旁边观察程序运行的人，专门记录时间都花在了哪里。
> - **插桩（instrumentation）**：在程序里插入一些专门用来“记账”的额外代码，让它运行时自己记下“我走了哪条路”。
> - **二进制文件（binary）**：编译出来的、能直接运行的程序文件。
> - **rustc**：Rust 的编译器，也就是把 Rust 代码翻译成机器指令的程序。

下面是一个基于插桩的 PGO 的例子：

```bash
# Step 1: Build with instrumentation
RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release

# Step 2: Run representative workloads
./target/release/diag_tool --run-full   # generates profiling data

# Step 3: Merge profiling data
# Use the llvm-profdata that matches rustc's LLVM version:
# $(rustc --print sysroot)/lib/rustlib/x86_64-unknown-linux-gnu/bin/llvm-profdata
# Or if llvm-tools is installed: rustup component add llvm-tools
llvm-profdata merge -o /tmp/pgo-data/merged.profdata /tmp/pgo-data/

# Step 4: Rebuild with profiling feedback
RUSTFLAGS="-Cprofile-use=/tmp/pgo-data/merged.profdata" cargo build --release
# Typical improvement: 5-20% for compute-bound code (parsing, crypto, codegen).
# I/O-bound or syscall-heavy code (like a large project) will see much less benefit
# because the CPU is mostly waiting, not executing hot loops.
```

上面四步依次是：第一步，带着插桩编译；第二步，跑一些有代表性的工作负载，让它把数据记下来；第三步，把记下来的数据合并成一个文件（用的是 `llvm-profdata`，它的版本要和 rustc 用到的 LLVM 对得上）；第四步，带着这些数据重新编译，让编译器照着数据来优化。

> **📖 名词解释**
> - **工作负载（workload）**：程序要干的活。“有代表性的工作负载”就是平时真的会让程序干的那些活。
> - **LLVM**：编译器后半段的“发动机”，负责把代码最终变成机器指令。rustc 用的也是它，所以要选用版本对得上的 `llvm-profdata`。

上面代码块最后三行注释说的是效果：对计算密集型代码（解析、加密、代码生成），典型的提升是 5-20%；而 I/O 密集或者系统调用特别多的代码（比如一个很大的项目），好处会小得多，因为 CPU 大部分时间在等，而不是在执行热点循环。

> **📖 名词解释**
> - **I/O（输入/输出）**：读写文件、读写网络这类“要等别人”的事。**I/O 密集**是说程序的大部分时间都花在等这些事上。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事，比如读一个文件。

除了直接调用编译器来做 PGO，你也可以选用 [cargo-pgo](https://github.com/kobzol/cargo-pgo)。它的命令行用法很直观，能帮你省掉上面那些手动步骤。

用 `cargo-pgo` 的话，上面那套优化流程可以这样写：

```bash
# Step 1: Build with instrumentation
cargo pgo build

# Step 2: Run representative workloads
cargo pgo run -- --run-full

# Step 3: Rebuild with profiling feedback
cargo pgo optimize
```

这三条命令对应上面的三步：`cargo pgo build` 带插桩编译，`cargo pgo run` 跑有代表性的工作负载，`cargo pgo optimize` 带着数据重新编译。

采样式 PGO（Sampling PGO，SPGO）是做法更复杂的一种 PGO，换来的是：和基于插桩的 PGO 相比，它运行时的额外开销更小。目前想了解它，最好的去处是 Clang 的 PGO [手册](https://clang.llvm.org/docs/UsersManual.html#using-sampling-profilers)。

> **📖 名词解释**
> - **采样式 PGO（Sampling PGO，SPGO）**：“采样”是指不往程序里插记账代码，而是让程序照常运行，由旁边的工具隔一小会儿“看一眼”它在执行什么，再从这些记录里推断出运行习惯。
> - **运行时开销（runtime overhead）**：程序为了“记账”这类额外的事而多花的时间。
> - **Clang**：一个 C/C++ 编译器。它和 rustc 在“把代码变成机器指令”这一步用的是同一套（LLVM）。

> **提示**：在花时间搞 PGO 之前，先确认你的[发布配置](ch07-release-profiles-and-binary-size.md)已经打开了 LTO —— 通常它费的心思更少，收效却更大。

> **📖 名词解释**
> - **发布配置（release profile）**：写在 `Cargo.toml` 里的一组设置，决定正式发布版怎么编译，比如优化到什么程度。
> - **LTO（链接时优化，Link-Time Optimization）**：程序是由很多个编译好的小模块拼装（链接）起来的。LTO 的意思是：不在各个小模块里各自优化，而是等拼装成整个程序时，再一起优化。

延伸阅读：

* rustc 官方文档里关于 PGO 的[指南](https://doc.rust-lang.org/rustc/profile-guided-optimization.html)。
* [Awesome PGO](https://github.com/zamazan4ik/awesome-pgo) —— 一个收录了“真实应用做 PGO 的基准测试”的清单，还包括面向不同编译器的 PGO 指南（也包括采样式 PGO）。
* [LLVM BOLT](https://github.com/llvm/llvm-project/blob/main/bolt/README.md) —— 一种“链接后优化”（Post-Link Optimization，PLO）技术。就算已经用上了 PGO，还可以再用 PLO 做进一步的优化，让性能更好。`cargo-pgo` 也支持 `llvm-bolt`。

> **📖 名词解释**
> - **链接（link）**：把编译好的各个小模块拼装成一个能运行的程序，这一步叫链接。
> - **链接后优化（Post-Link Optimization，PLO）**：连“拼装”都做完了，再回过头来对最终的可执行文件做一轮优化。LLVM BOLT 就是做这件事的工具。

### `hyperfine` — 快速测量端到端耗时

先打个比方。

> **💡 生活比喻**
> Criterion 像老师拿着秒表，只量你跑 100 米这一段用了多久；`hyperfine` 像看墙上的挂钟，量你从出家门到走进教室一共用了多久，路上等红灯、在门口登记花的时间全都算在里面。
>
> 对应到程序里：跑 100 米是一个函数；从出家门到进教室，是整个程序从启动到跑完的全过程。

[`hyperfine`](https://github.com/sharkdp/hyperfine) 给整条命令计时，而不是给单个函数计时。想量一个二进制文件（也就是整个程序）的表现，用它最合适：

```bash
# Install
cargo install hyperfine
# Or: sudo apt install hyperfine  (Ubuntu 23.04+)

# Basic benchmark
hyperfine './target/release/diag_tool --run-diagnostics'

# Compare two implementations
hyperfine './target/release/diag_tool_v1 --run-diagnostics' \
          './target/release/diag_tool_v2 --run-diagnostics'

# Warm-up runs + minimum iterations
hyperfine --warmup 3 --min-runs 10 './target/release/diag_tool --run-all'

# Export results as JSON for CI comparison
hyperfine --export-json bench.json './target/release/diag_tool --run-all'
```

代码块里以 `#` 开头的是注释。这几条命令的意思是：
- **安装**：`cargo install hyperfine`；或者在 Ubuntu 23.04 及更新的版本上用 `sudo apt install hyperfine`。
- **基本的基准测试**：直接给一条命令计时，这里量的是诊断工具带 `--run-diagnostics` 参数跑一次要多久。
- **比较两个版本**：把 v1 和 v2 两个程序放在一起比。
- **先热身，再定最少次数**：`--warmup 3` 先空跑 3 次热身，`--min-runs 10` 正式至少跑 10 次。
- **导出结果**：`--export-json bench.json` 把结果存成 JSON 文件，方便拿到 CI 里比较。

> **📖 名词解释**
> - **端到端（end-to-end）**：从命令开始跑到完全结束，整条路都算上。后面图里的“挂钟时间（wall-clock）”也是这个意思：像看墙上的钟，实际过去多久就是多久。
> - **二进制文件（binary）**：编译出来、能直接运行的那个程序，比如这里的 `diag_tool`。
> - **`cargo install`**：让 Cargo 下载一个工具，编译好，装到电脑上，以后在命令行里直接敲它的名字就能用。

**什么时候用 `hyperfine`，什么时候用 Criterion：**
- `hyperfine`：给整个程序计时；重构前后做对比；I/O 密集的工作负载
- Criterion：给单个函数做微基准测试；用统计的方法检测性能回归

> **📖 名词解释**
> - **重构（refactor）**：整理代码的内部写法，让它更清楚、更好改，但对外表现不变。
> - **I/O 密集（I/O-bound）**：程序的时间主要花在读写文件、读写网络这类“等别人”的事（I/O 就是输入和输出）上，而不是花在计算上。
> - **微基准测试（micro-benchmark）**：只量一个小函数快慢的基准测试。
> - **性能回归（regression）**：本来好好的速度，改了代码以后变慢了。

### 在 CI 里持续做基准测试

先打个比方。

> **💡 生活比喻**
> 与其等菜端上桌被客人抱怨“太咸了”，不如在厨房出口设一个尝味的岗位：每盘菜出锅前都尝一口，不合格就拦下来。
>
> 对应到程序里：每盘菜是一次交上来的代码改动；尝味是自动跑一遍基准测试；“太咸”是性能回归。

> **📖 名词解释**
> - **持续集成（CI，Continuous Integration）**：一个自动值班的机器人。每次有人提交代码，它就在一台干净的机器上自动编译、跑测试、报告结果。
> - **GitHub Actions**：GitHub 网站自带的 CI 服务。下面这个 YAML 文件就是交给它的任务单。
> - **拉取请求（pull request，简称 PR）**：把改好的代码交上去、请别人检查并合并进主代码的一份申请。
> - **YAML**：一种配置文件的写法，用缩进表示层次。

在性能回归跟着新版本发布出去之前，就先把它查出来：

```yaml
# .github/workflows/bench.yml
name: Benchmarks

on:
  pull_request:
    paths: ['**/*.rs', 'Cargo.toml', 'Cargo.lock']

jobs:
  benchmark:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4

      - uses: dtolnay/rust-toolchain@stable

      - name: Run benchmarks
        # Requires criterion = { features = ["cargo_bench_support"] } for --output-format
        run: cargo bench -- --output-format bencher | tee bench_output.txt

      - name: Store benchmark result
        uses: benchmark-action/github-action-benchmark@v1
        with:
          tool: 'cargo'
          output-file-path: bench_output.txt
          github-token: ${{ secrets.GITHUB_TOKEN }}
          auto-push: true
          alert-threshold: '120%'    # Alert if 20% slower
          comment-on-alert: true
          fail-on-alert: true        # Block PR if regression detected
```

这份任务单的意思是：
- 只有在拉取请求改动了 `.rs` 文件、`Cargo.toml` 或 `Cargo.lock` 时才触发；任务在一台最新版 Ubuntu 的机器上跑。
- 前两步：取来代码，装好稳定版 Rust。
- 第三步跑 `cargo bench`，用 `tee` 把结果同时显示出来、存进 `bench_output.txt`。块里的注释是在提醒：想用 `--output-format`，得先给 `criterion` 加上 `cargo_bench_support` 这个特性（feature，crate 的可选功能）。
- 第四步用现成的 `benchmark-action/github-action-benchmark@v1` 保存结果、和以前的数据比。`github-token` 是它做事时用的通行证，`auto-push: true` 让它自动把这次的结果存进仓库里专门放数据的分支，留作历史记录。`alert-threshold: '120%'` 后面的注释是说：比以前慢 20% 就报警。`comment-on-alert: true` 表示报警时自动留一条评论。`fail-on-alert: true` 后面的注释是说：一旦发现性能回归，就让这次检查失败，把 PR 拦下来。

**在 CI 里要特别注意的几点：**
- 用**专用的基准测试运行机（runner）**，不要和别人共用的 CI 机器，结果才稳定一致
- 用的是云端 CI 时，把运行机固定成某一种机型
- 保存历史数据，才能发现一点一点变慢的回归
- 阈值按你的工作负载能容忍多少来定（热路径 5%，冷路径 20%）

> **📖 名词解释**
> - **运行机（runner）**：真正动手跑这些任务的机器。
> - **阈值（threshold）**：慢到多少才算“有问题”的那条线。
> - **热路径 / 冷路径（hot path / cold path）**：热路径是程序最常走的代码；冷路径是很少走的代码。

### 应用：解析的性能

这个项目里有好几条对性能很敏感的解析（parsing，把一段文字读成程序能用的数据）路径，都值得做基准测试：

| 解析热点 | crate | 为什么要紧 |
|------------------|-------|----------------|
| 加速器查询（accelerator-query）的 CSV/XML 输出 | `device_diag` | 每块 GPU 调用一次，一次运行最多调用 8 次（8×） |
| 传感器事件解析 | `event_log` | 繁忙的服务器上有成千上万条记录 |
| PCIe 拓扑 JSON | `topology_lib` | 复杂的嵌套结构，用黄金文件校验过 |
| 报告 JSON 序列化 | `diag_framework` | 最终的报告输出，对体积敏感 |
| 配置 JSON 加载 | `config_loader` | 影响启动延迟 |

**建议第一个做的基准测试**是拓扑解析器（topology parser），因为它已经有现成的黄金文件测试数据：

> **📖 名词解释**
> - **解析器（parser）**：专门负责解析的那段代码。
> - **黄金文件（golden file）**：事先存好、内容公认正确的一份参考文件。测试时拿它当输入或标准答案，保证每次测的都是同一份内容。
> - **PCIe**：显卡这类硬件接到电脑上用的一种接口。“PCIe 拓扑”就是这些设备是怎样一层层连起来的。

```rust
// topology_lib/benches/parse_bench.rs（建议新建的基准测试文件）
use criterion::{criterion_group, criterion_main, Criterion, Throughput};
use std::fs;

fn bench_topology_parse(c: &mut Criterion) {
    let mut group = c.benchmark_group("topology_parse");

    for golden_file in ["S2001", "S1015", "S1035", "S1080"] {
        let path = format!("tests/test_data/{golden_file}.json");
        let data = fs::read_to_string(&path).expect("golden file not found");
        group.throughput(Throughput::Bytes(data.len() as u64));

        group.bench_function(golden_file, |b| {
            b.iter(|| {
                topology_lib::TopologyProfile::from_json_str(
                    criterion::black_box(&data)
                )
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_topology_parse);
criterion_main!(benches);
```

这是前半章讲过的 Criterion 写法：对四个黄金文件各测一项，用 `Throughput::Bytes` 让报告按“每秒多少字节”显示速度。

### 动手试试

1. **写一个 Criterion 基准测试**：在你的代码里任选一个解析函数。新建一个 `benches/` 目录，写一个 Criterion 基准测试，按“每秒多少字节”来量吞吐量。运行 `cargo bench`，然后仔细看 HTML 报告。

2. **生成火焰图**：在 `[profile.release]` 里设置 `debug = true` 来编译项目，然后运行 `cargo flamegraph -- <your-args>`。找出火焰图顶端最宽的三个栈——它们就是你的热点。

3. **和 `hyperfine` 对比**：安装 `hyperfine`，用不同的命令行参数（flags）给程序量总运行时间。拿它和 Criterion 量出的单个函数的时间比一比：Criterion 看不见的那些时间，花到哪儿去了？（答案：I/O、系统调用、进程启动。）

> **📖 名词解释**
> - **栈（stack，这里指调用栈 call stack）**：程序跑到某一刻，“谁调用了谁”叠起来的一串。火焰图里从下往上摞起来的一列就是它。
> - **系统调用（syscall）**：程序开口请操作系统帮忙做一件事，比如读文件。
> - **进程启动（process startup）**：程序刚启动时的准备工作，比如把程序本身装进内存，这时还没轮到你写的代码干活。

### 选择基准测试工具

```mermaid
flowchart TD
    START["想量性能吗？"] --> WHAT{"量哪一层？"}

    WHAT -->|"单个函数"| CRITERION["Criterion.rs<br/>用统计方法，能检测性能回归"]
    WHAT -->|"快速检查一个函数"| DIVAN["Divan<br/>更轻量，用属性宏"]
    WHAT -->|"整个程序"| HYPERFINE["hyperfine<br/>端到端，挂钟时间"]
    WHAT -->|"找热点"| PERF["perf + flamegraph<br/>CPU 采样分析器"]

    CRITERION --> CI_BENCH["在 GitHub Actions 里<br/>持续做基准测试"]
    PERF --> OPTIMIZE["剖析引导的优化<br/>(PGO)"]

    style CRITERION fill:#91e5a3,color:#000
    style DIVAN fill:#91e5a3,color:#000
    style HYPERFINE fill:#e3f2fd,color:#000
    style PERF fill:#ffd43b,color:#000
    style CI_BENCH fill:#e3f2fd,color:#000
    style OPTIMIZE fill:#ffd43b,color:#000
```

读法：先问自己要量哪一层，顺着连线找到工具。Criterion 和 `perf` 后面还各连着一步，是接下来可以做的事。

> **📖 名词解释**
> - **属性宏（attribute macro）**：写在函数上方、以 `#[...]` 的形式出现的宏。前半章介绍过的 Divan 就是靠它来标记“这个函数要测”。
> - **CPU 采样分析器（sampling profiler）**：隔一小会儿看一眼 CPU 正在执行哪个函数，记下来；看的次数多了，就能看出时间花在哪儿。
> - **剖析引导的优化（Profile-Guided Optimization，PGO）**：先记录程序平时怎么跑，再让编译器照着这份记录来优化。前半章介绍过。

### 🏋️ 练习

#### 🟢 练习 1：第一个 Criterion 基准测试

新建一个 crate，里面有一个函数，负责给一个装着 10,000 个随机元素的 `Vec<u64>` 排序。为它写一个 Criterion 基准测试；然后把排序换成 `.sort_unstable()`，在 HTML 报告里观察性能上的差别。

> **📖 名词解释**
> - **`Vec<u64>`**：一串 64 位无符号整数排成的列表（无符号就是只能装 0 和正整数）。
> - **稳定排序 / 不稳定排序**：`sort()` 是稳定排序，大小相同的元素排完以后，先后顺序和原来一样；`sort_unstable()` 是不稳定排序，不保证这一点。
> - **`rand`**：一个专门生成随机数的 crate。

<details>
<summary>参考答案</summary>

```toml
# Cargo.toml
[[bench]]
name = "sort_bench"
harness = false

[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }
rand = "0.8"
```

```rust
// benches/sort_bench.rs
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use rand::Rng;

// → 生成 n 个随机的 u64，装进一个 Vec
fn generate_data(n: usize) -> Vec<u64> {
    let mut rng = rand::thread_rng();
    (0..n).map(|_| rng.gen()).collect()
}

fn bench_sort(c: &mut Criterion) {
    let mut group = c.benchmark_group("sort-10k");

    // → 稳定排序
    group.bench_function("stable", |b| {
        // → iter_batched 分两步：第一个闭包造一份新的随机数据（这一步不计时），
        //   第二个闭包给这份数据排序（这一步才计时）
        // → SmallInput 的意思是：每份输入都很小
        b.iter_batched(
            || generate_data(10_000),
            |mut data| { data.sort(); black_box(&data); },
            criterion::BatchSize::SmallInput,
        )
    });

    // → 不稳定排序
    group.bench_function("unstable", |b| {
        b.iter_batched(
            || generate_data(10_000),
            |mut data| { data.sort_unstable(); black_box(&data); },
            criterion::BatchSize::SmallInput,
        )
    });

    group.finish();
}

criterion_group!(benches, bench_sort);
criterion_main!(benches);
```

```bash
cargo bench
open target/criterion/sort-10k/report/index.html
```

为什么要多写一步 `iter_batched`？因为生成 10,000 个随机数也要花时间。把“造数据”放在不计时的一步，量出来的才是排序本身的速度。最后两条命令：`cargo bench` 跑基准测试；`open` 是 macOS 上“用默认程序打开”的命令，打开的是 Criterion 生成的 HTML 报告。
</details>

#### 🟡 练习 2：火焰图找热点

在 `[profile.release]` 里设置 `debug = true` 来编译一个项目，然后生成火焰图。找出最宽的 3 个栈。

<details>
<summary>参考答案</summary>

```toml
# Cargo.toml
[profile.release]
debug = true  # Keep symbols for flamegraph
```

```bash
cargo install flamegraph
cargo flamegraph --release -- <your-args>
# Opens flamegraph.svg in browser
# The widest stacks at the top are your hot spots
```

`# Keep symbols for flamegraph` 这条注释的意思是：保留调试符号，火焰图才用得上。**调试符号**（debug symbols）是编译时顺带记下的一张对照表，写明机器码的哪一段对应源码里的哪个函数。bash 代码块里两条注释的意思是：命令会在浏览器里打开 `flamegraph.svg`；顶端最宽的那几个栈就是热点。
</details>

### 关键要点

- 千万不要用 `Instant::now()` 做基准测试——用 Criterion.rs，它在统计上更严谨，还能检测性能回归
- `black_box()` 能防止编译器把你测的目标优化掉
- `hyperfine` 量的是整个程序的挂钟时间；Criterion 量的是单个函数——两个都要用
- 火焰图告诉你时间花在*哪里*；基准测试告诉你花了*多少*时间
- 在 CI 里持续做基准测试，能在性能回归发布出去之前就抓住它

---
