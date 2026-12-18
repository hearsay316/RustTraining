# 代码覆盖率——看清测试漏掉了什么 🟢

> **你将学到什么：**
> - 用 `cargo-llvm-cov` 做基于源码的覆盖率统计（Rust 里最准确的覆盖率工具）
> - 用 `cargo-tarpaulin` 和 Mozilla 的 `grcov` 快速检查覆盖率
> - 在 CI 里配合 Codecov 和 Coveralls 设好覆盖率闸门
> - 一套“跟着覆盖率走”的测试策略，先处理高风险的盲点
>
> **另请参阅：** [Miri 和 sanitizer](ch05-miri-valgrind-and-sanitizers-verifying-u.md)——覆盖率找出没被测到的代码，Miri 找出被测过的代码里的未定义行为（UB）· [基准测试](ch03-benchmarking-measuring-what-matters.md)——覆盖率显示 *哪些被测过*，基准测试显示 *哪些跑得快* · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md)——流水线里的覆盖率闸门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **测试（test）**：你专门写的一段小程序，用来自动检查“别的代码做得对不对”。
> - **crate / Cargo**：crate 是一个“包”（一整个程序或一个库）；Cargo 是 Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **覆盖率（coverage）**：测试一共跑过了你代码的百分之多少。
> - **CI（持续集成，Continuous Integration）**：一套自动流程。每次你交上新代码，它就自动帮你编译、跑测试。
> - **基准测试（benchmark）**：给代码计时，看它跑一次要多久。它不管对错，只量快慢。
> - **Miri**：一个专门用来检查 Rust 程序的解释器。它不把程序变成机器码直接运行，而是一步一步“推演”程序的动作，专门抓出违反 Rust 规矩的地方。
> - **sanitizer**：编译器给程序加上的自动检查器。程序运行时一出现越界读写内存这类错误，它就立刻报告。
> - **未定义行为（UB，undefined behavior）**：规矩没有说明“该怎么办”的行为。程序一旦做出这种事，结果就说不准了。

先打个比方。

> **💡 生活比喻**
> 把你的代码想成一间大屋子，把测试想成进去巡查的人。巡查完，你最想知道的是：哪些房间有人进去过，哪些房间根本没人碰过？覆盖率就是那张巡查记录，一处一处标着“来过”还是“没来过”。
>
> 但要注意：有人来过，不代表房间就没问题——巡查的人可能只是路过，没细看。同样的道理，一行代码被测试“跑过”，不代表它一定是对的。
>
> 对应到程序里：大屋子是你的代码，巡查的人是测试，“来过没来过”的记录就是覆盖率，从没人进过的房间就是**盲点**。

**代码覆盖率**（code coverage）衡量的是：你的测试真正执行到了哪些行、哪些分支、哪些函数。它证明不了代码是对的（一行代码被覆盖到了，照样可能有 bug，也就是程序里的错误），但它能可靠地暴露**盲点（blind spot）**——也就是没有任何一个测试碰过的代码路径。

这个项目有很多个 crate，一共 1,006 个测试，在测试上下的本钱不小。覆盖率分析回答的问题是：“这些本钱，有没有花到真正要紧的代码上？”

### 用 `llvm-cov` 做基于源码的覆盖率统计

工具怎么知道哪些代码“被跑过”？先打个比方。

> **💡 生活比喻**
> 展览馆想知道每个展厅有没有人进去过，就在每个展厅门口放一台打卡机，谁进来就打一次卡。闭馆后看一眼记录：一台都没响过的展厅，就是没人去过的。
>
> 对应到程序里：展厅是你的一行行代码，打卡机是编译时悄悄加进代码里的“计数器”，进来的游客是你的测试。往代码里放“打卡机”这件事，叫**插桩（instrumentation）**。

Rust 用的是 LLVM，它能提供基于源码的覆盖率插桩（source-based coverage instrumentation）——这是现有办法里最准确的覆盖率统计方法。推荐用的工具是 [`cargo-llvm-cov`](https://github.com/taiki-e/cargo-llvm-cov)：

```bash
# Install
cargo install cargo-llvm-cov

# Or via rustup component (for the raw llvm tools)
rustup component add llvm-tools-preview
```

注释说的是：第一条是安装 `cargo-llvm-cov`；第二条是另一种方式——用 `rustup` 添加 `llvm-tools-preview` 这个组件，装的是 LLVM 的底层工具。

> **📖 名词解释**
> - **LLVM**：Rust 编译器背后的“翻译能手”。Rust 编译器先检查你的代码，再交给 LLVM 把它变成机器能执行的代码。基于源码的覆盖率插桩，就是 LLVM 自带的本事。
> - **基于源码（source-based）**：对着你写的源代码一行一行地记录，所以报告能对应到你写的每一行。
> - **`rustup` 和组件（component）**：`rustup` 是管理 Rust 各个版本的工具；组件是可以单独加装的小零件，`llvm-tools-preview` 就是其中一个。

**基本用法：**

```bash
# Run tests and show per-file coverage summary
cargo llvm-cov

# Generate HTML report (browsable, line-by-line highlighting)
cargo llvm-cov --html
# Output: target/llvm-cov/html/index.html

# Generate LCOV format (for CI integrations)
cargo llvm-cov --lcov --output-path lcov.info

# Workspace-wide coverage (all crates)
cargo llvm-cov --workspace

# Include only specific packages
cargo llvm-cov --package accel_diag --package topology_lib

# Coverage including doc tests
cargo llvm-cov --doctests
```

这几条命令，按注释的顺序：第一条运行测试，并列出每个文件的覆盖率总结；`--html` 生成能用浏览器点开、逐行标色的 HTML 报告，它输出在 `target/llvm-cov/html/index.html`；`--lcov --output-path lcov.info` 生成 LCOV 格式，方便接到 CI 里；`--workspace` 统计整个工作区（所有 crate）；`--package` 只统计指定的包；`--doctests` 把文档测试也算进覆盖率。

> **📖 名词解释**
> - **工作区（workspace）**：放在同一个项目里的一组 crate。`--workspace` 的意思就是“所有 crate 都算上”。
> - **文档测试（doc test）**：写在文档注释里的示例代码，会被当成测试真的跑一遍。
> - **LCOV**：覆盖率数据的一种通用文件格式，很多工具和服务都认它。

**看懂 HTML 报告：**

```text
target/llvm-cov/html/index.html
├── Filename          │ Function │ Line   │ Branch │ Region
├─ accel_diag/src/lib.rs │  78.5%  │ 82.3% │ 61.2% │  74.1%
├─ sel_mgr/src/parse.rs│  95.2%  │ 96.8% │ 88.0% │  93.5%
├─ topology_lib/src/.. │  91.0%  │ 93.4% │ 79.5% │  89.2%
└─ ...

Green = covered    Red = not covered    Yellow = partially covered (branch)
```

这是一份示例。每一行是一个文件，几列从左到右是文件名（Filename）、函数（Function）、行（Line）、分支（Branch）、区域（Region）的覆盖率。最后一行是颜色的意思：**绿色 = 覆盖到了，红色 = 没覆盖，黄色 = 只覆盖了一部分**（分支只走了一边）。

**几种覆盖率，分别量的是什么：**

| 类型 | 它量的是什么 | 有什么用 |
|------|------------------|-------------|
| **行覆盖率（line coverage）** | 哪些源代码行被执行过 | 最基本的“这行代码被走到过吗？” |
| **分支覆盖率（branch coverage）** | `if`/`match` 的哪几条分支被走过 | 找出没测过的条件 |
| **函数覆盖率（function coverage）** | 哪些函数被调用过 | 找出死代码 |
| **区域覆盖率（region coverage）** | 哪些代码区域（表达式里的小片段）被执行过 | 量得最细 |

行覆盖和分支覆盖的区别，值得多想一下。

> **💡 生活比喻**
> 一条路你走到了头，只能说明你走过这条路。可路上要是有个岔路口，你每次都往左，那右边那条支路你就一次也没去过。
>
> 对应到程序里：这条路是代码的一行，岔路口是 `if` 和 `match`，岔路口的每个方向是一条**分支**（arm）。行覆盖只问“这条路走过没有”；分支覆盖要问“每个岔路口，是不是每个方向都去过”。

> **📖 名词解释**
> - **死代码（dead code）**：从来没有人调用的代码。
> - **表达式（expression）**：代码里能算出一个值的一小段。区域覆盖率看的，就是这些小片段有没有被执行过。

### `cargo-tarpaulin`：快速检查的捷径

[`cargo-tarpaulin`](https://github.com/xd009642/tarpaulin) 是一个只能在 Linux 上用的覆盖率工具，配置起来更简单（不需要装 LLVM 的组件）：

```bash
# Install
cargo install cargo-tarpaulin

# Basic coverage report
cargo tarpaulin

# HTML output
cargo tarpaulin --out Html

# With specific options
cargo tarpaulin \
    --workspace \
    --timeout 120 \
    --out Xml Html \
    --output-dir coverage/ \
    --exclude-files "*/tests/*" "*/benches/*" \
    --ignore-panics

# Skip certain crates
cargo tarpaulin --workspace --exclude diag_tool  # exclude the binary crate
```

注释的意思：先安装；`cargo tarpaulin` 给出最基本的覆盖率报告；`--out Html` 输出成 HTML。接下来那一条带了不少具体选项：统计整个工作区、超时上限设为 120、同时输出 Xml 和 Html 两种格式、结果放进 `coverage/` 目录、把 `tests/` 和 `benches/` 目录排除在外、忽略测试里的 panic。最后一条是跳过某些 crate：把 `diag_tool` 这个可执行程序的 crate 排除掉。

**tarpaulin 和 llvm-cov 的对比：**

| 比较项 | `cargo-llvm-cov` | `cargo-tarpaulin` |
|---------|----------------|-----------------|
| 准确度 | 基于源码（最准确） | 基于 ptrace（偶尔会多算） |
| 支持的平台 | 任何平台（基于 llvm） | 只有 Linux |
| 分支覆盖率 | 支持 | 有限 |
| 文档测试 | 支持 | 不支持 |
| 安装 | 需要 `llvm-tools-preview` | 自己带齐，不用另装 |
| 速度 | 更快（编译时插桩） | 更慢（ptrace 带来的额外开销） |
| 稳定性 | 非常稳定 | 偶尔误报 |

> **📖 名词解释**
> - **ptrace**：Linux 提供的一种“盯梢”机制，让一个程序能一步一步盯着另一个程序运行（调试器用的就是它）。盯着要花时间，所以会拖慢速度。
> - **可执行程序的 crate（binary crate）**：编译出来是一个能直接运行的程序的 crate。另一种叫库 crate（library crate），编译出来是给别的程序用的零件。
> - **panic**：程序因为出错而直接中止，同时打印一条报错。

**建议**：想要准确，就用 `cargo-llvm-cov`。只想快速查一下、又不想装 LLVM 工具的时候，用 `cargo-tarpaulin`。

### `grcov`：Mozilla 的覆盖率工具

[`grcov`](https://github.com/mozilla/grcov) 是 Mozilla 出品的覆盖率**汇总工具**（aggregator，“把几份合成一份”）。它读取 LLVM 产生的原始剖析数据，生成多种格式的报告：

```bash
# Install
cargo install grcov

# Step 1: Build with coverage instrumentation
export RUSTFLAGS="-Cinstrument-coverage"
export LLVM_PROFILE_FILE="target/coverage/%p-%m.profraw"
cargo build --tests

# Step 2: Run tests (generates .profraw files)
cargo test

# Step 3: Aggregate with grcov
grcov target/coverage/ \
    --binary-path target/debug/ \
    --source-dir . \
    --output-types html,lcov \
    --output-path target/coverage/report \
    --branch \
    --ignore-not-existing \
    --ignore "*/tests/*" \
    --ignore "*/.cargo/*"

# Step 4: View report
open target/coverage/report/html/index.html
```

一共四步，对应注释里的 Step 1 到 Step 4：

1. 带着覆盖率插桩编译所有测试。前面两行 `export` 是在设置环境变量：第一个告诉编译器“编译时加上覆盖率插桩”，第二个指定原始记录文件放在哪里。
2. 运行测试。这一步会生成 `.profraw` 文件，也就是原始记录文件。
3. 用 `grcov` 把这些记录汇总起来，生成 HTML 和 LCOV 两种格式的报告。
4. 打开报告看。

**什么时候用 `grcov`**：它最有用的场合，是你需要把**好几次测试运行的覆盖率合并**起来（比如单元测试 + 集成测试 + 模糊测试），合成一份报告。

> **📖 名词解释**
> - **剖析数据（profiling data）**：程序运行时留下的记录，写着“哪些地方被执行过”。`.profraw` 就是这种记录的原始文件。
> - **环境变量（environment variable）**：操作系统交给程序随身带着的一张“小抄”，一条条写着“名字 = 值”。`export` 是设置它的命令。
> - **单元测试（unit test）**：对一个小函数、一个小模块做的测试。
> - **集成测试（integration test）**：把几个部分拼在一起，整体检查它们配合得对不对。
> - **模糊测试（fuzz test）**：给程序喂大量乱七八糟的随机输入，看它会不会崩溃。

### 在 CI 里统计覆盖率：Codecov 和 Coveralls

先打个比方。

> **💡 生活比喻**
> 每次考完试，老师都把全班平均分记进成绩册。这样不光看得到这一次考得怎样，还看得到成绩是一路进步还是慢慢下滑。要是再定一条“平均分不能低于 80”的及格线，一旦掉下去，就得马上补课。
>
> 对应到程序里：考试是 CI 里的每一次覆盖率统计，成绩册是 Codecov、Coveralls 这样的跟踪服务，及格线就是后面要讲的“覆盖率闸门”（coverage gate）。

把覆盖率数据上传到一个专门做跟踪的服务，就能看到覆盖率随时间的变化趋势，还能在 PR 里自动加上批注：

```yaml
# .github/workflows/coverage.yml
name: Code Coverage

on: [push, pull_request]

jobs:
  coverage:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview

      - name: Install cargo-llvm-cov
        uses: taiki-e/install-action@cargo-llvm-cov

      - name: Generate coverage
        run: cargo llvm-cov --workspace --lcov --output-path lcov.info

      - name: Upload to Codecov
        uses: codecov/codecov-action@v4
        with:
          files: lcov.info
          token: ${{ secrets.CODECOV_TOKEN }}
          fail_ci_if_error: true

      # Optional: enforce minimum coverage
      - name: Check coverage threshold
        run: |
          cargo llvm-cov --workspace --fail-under-lines 80
          # Fails the build if line coverage drops below 80%
```

这份工作流配置的意思：只要有人推送代码（push）或者提交 PR，就会在一台 Ubuntu 机器上依次做这几步——取出代码；装好 Rust 工具链和 `llvm-tools-preview` 组件；安装 `cargo-llvm-cov`；生成覆盖率的 LCOV 数据；上传到 Codecov（`fail_ci_if_error: true` 的意思是“上传出错，就让这次 CI 失败”）。最后一段是可选项：检查覆盖率的最低线，行覆盖率一旦低于 80%，就让这次构建失败。

> **📖 名词解释**
> - **PR（pull request）**：把自己改好的代码提交给大家审查、请求合并进来的一次请求。
> - **工作流（workflow）**：写给 CI 的一张任务单，写着在什么情况下、按哪些步骤干活。上面这份文件就是一张任务单。
> - **GitHub Actions**：GitHub 自带的 CI 服务，工作流文件就放在它的 `.github/workflows/` 目录里。
> - **跟踪服务**：专门替你保存每一份统计数据、画出变化趋势的网站服务，Codecov 和 Coveralls 都是。

**覆盖率闸门（coverage gate）**——读 JSON 输出，给每个 crate 强制设一条最低线。闸门就像及格线：低于它，CI 就直接判不通过。

```bash
# Get per-crate coverage as JSON
cargo llvm-cov --workspace --json | jq '.data[0].totals.lines.percent'

# Fail if below threshold
cargo llvm-cov --workspace --fail-under-lines 80
cargo llvm-cov --workspace --fail-under-functions 70
cargo llvm-cov --workspace --fail-under-regions 60
```

注释的意思：第一组命令用 `jq` 从 JSON 输出里读出行覆盖率的百分比；后面三条是“低于最低线就失败”——行覆盖率低于 80%、函数覆盖率低于 70%、区域覆盖率低于 60%，都会报失败。

> **📖 名词解释**
> - **JSON**：一种很常见的、按“名字：值”来写的数据格式，程序之间常用它传数据。
> - **`jq`**：一个专门从 JSON 数据里取内容的小工具。

### 跟着覆盖率走的测试策略

光有一个覆盖率数字，没有策略，它什么也说明不了。下面讲怎样把覆盖率数据用好：

**第 1 步：按风险分出轻重缓急（triage）**

“triage”原本是医院里“分诊”的意思：病人多的时候，先抢救最危急的。这里也一样，先看哪一块没测到的代码最危险。下面每一行是一种“覆盖率 × 风险”的组合，箭头后面是该怎么做：

```text
High coverage, high risk     → ✅ Good — maintain it
High coverage, low risk      → 🔄 Possibly over-tested — skip if slow
Low coverage, high risk      → 🔴 Write tests NOW — this is where bugs hide
Low coverage, low risk       → 🟡 Track but don't panic
```

- 覆盖率高、风险也高：✅ 很好，保持住。
- 覆盖率高、风险低：🔄 可能测得太多了，要是这些测试跑得慢，可以跳过。
- 覆盖率低、风险高：🔴 **现在就**补测试——bug 就藏在这里。
- 覆盖率低、风险也低：🟡 记一笔，但不用慌。

**第 2 步：盯住分支覆盖率，别只看行覆盖率**

还记得前面说的岔路口吗？行覆盖率只会说“这条路走过”，却不管每个岔路口是不是每个方向都走过。看下面这个给温度分类的函数：

```rust
// 行覆盖率 100%，分支覆盖率 50% —— 还是有风险！
pub fn classify_temperature(temp_c: i32) -> ThermalState {
    if temp_c > 105 {       // ← 用 temp=110 测过 → 结果是 Critical（危急）
        ThermalState::Critical
    } else if temp_c > 85 { // ← 用 temp=90 测过 → 结果是 Warning（警告）
        ThermalState::Warning
    } else if temp_c < -10 { // ← 从来没测过 → 漏掉了传感器出错的情况
        ThermalState::SensorError
    } else {
        ThermalState::Normal  // ← 用 temp=25 测过 → 结果是 Normal（正常）
    }
}
```

按注释所说，这个函数的行覆盖率已经有 100%，分支覆盖率却只有 50%：`temp_c < -10` 这条分支从来没测过，传感器出错的情况就这样被漏掉了。

**第 3 步：把干扰项排除掉**

```bash
# Exclude test code from coverage (it's always "covered")
cargo llvm-cov --workspace --ignore-filename-regex 'tests?\.rs$|benches/'

# Exclude generated code
cargo llvm-cov --workspace --ignore-filename-regex 'target/'
```

注释的意思：测试代码在跑测试时肯定会被执行，所以总是算“被覆盖”，要把它排除在统计之外；自动生成的代码也排除掉。

在代码里，把没法测的部分标出来：

```rust
// 覆盖率工具认得这个写法
#[cfg(not(tarpaulin_include))]  // tarpaulin 用的标记
fn unreachable_hardware_path() {
    // 这条路径要有真的 GPU 硬件才能触发
}

// 对 llvm-cov，用一个更有针对性的办法：
// 干脆接受“有些路径需要集成测试或硬件测试，
// 单元测试测不到”这个事实。把它们记进一份“覆盖率例外清单”。
```

### 配合使用的其他测试工具

**`proptest`——基于属性的测试（property-based testing）**，能找到手写测试漏掉的边界情况。

先打个比方。

> **💡 生活比喻**
> 老师想确认你真的掌握了一条规律。办法一：亲手出三道题，一道一道对答案。办法二：用一台出题机，随机出成千上万道题，题题都按同一条规律来判。出题机还有个本事：一旦哪道题做错了，它会自己把这道题越改越简单，最后交给你一道“最短的错题”。
>
> 对应到程序里：出题机是 `proptest` 这个库；“题题都按它来判”的那条规律，叫**属性**（property）；“越改越简单”，叫**缩减**（shrinking）。

```toml
[dev-dependencies]
proptest = "1"
```

这是在 `Cargo.toml` 里写下：测试时用到的依赖（dev-dependencies）里加上 `proptest`，版本 1。

```rust
use proptest::prelude::*;

proptest! {
    #[test]
    fn parse_never_panics(input in "\\PC*") {
        // proptest 会随机生成成千上万条字符串
        // 只要 parse_gpu_csv 在任何一条输入上 panic，测试就失败，
        // 而且 proptest 会替你把出错的输入缩减到最简单。
        let _ = parse_gpu_csv(&input);
    }

    #[test]
    fn temperature_roundtrip(raw in 0u16..4096) {
        let temp = Temperature::from_raw(raw);
        let md = temp.millidegrees_c();
        // 属性：毫摄氏度（millidegrees）应该总是能由原始值（raw）算出来
        assert_eq!(md, (raw as i32) * 625 / 10);
    }
}
```

第一个测试的意思是：不管给它什么随机字符串，解析函数都不能崩溃。第二个测试的意思是：温度的原始值换算成毫摄氏度以后，必须始终等于“原始值 × 625 ÷ 10”。

**`insta`——快照测试（snapshot testing）**，专门对付又大又有固定结构的输出（JSON、文字报告）。

先打个比方。

> **💡 生活比喻**
> 全班合照洗出来以后，老师把这张照片贴在墙上。以后每次再拍，就拿新照片和墙上的比：一模一样就通过；哪里变了，就指给你看。
>
> 对应到程序里：照片是第一次运行时存下来的“快照”（snapshot）文件；拍照是运行测试；对照片是比较。

```toml
[dev-dependencies]
insta = { version = "1", features = ["json"] }
```

```rust
#[test]
fn test_der_report_format() {
    let report = generate_der_report(&test_results);
    // 第一次运行：生成一个快照文件。以后每次运行：拿新结果和它比较。
    // 运行 `cargo insta review`，可以一条一条地确认、接受改动。
    insta::assert_json_snapshot!(report);
}
```

> **📖 名词解释**
> - **边界情况（edge case）**：最“靠边”的那些输入，比如空字符串、0、特别大的数。它们最容易让代码出岔子，也最容易被忘掉。
> - **断言（assertion）**：测试里那句“结果必须等于……”的检查。
> - **DER**：一种把结构化数据编码成二进制的格式。

> **什么时候该加上 proptest 或 insta**：如果你的单元测试全是“顺利路径”（happy path，一切都按理想情况发生的例子），proptest 会帮你找到漏掉的边界情况。如果你在测很大的输出格式（JSON 报告、DER 记录），用 insta 快照比手写一条条断言更快，也更好维护。

### 应用：给 1,000 多个测试画一张覆盖率地图

这个项目有 1,000 多个测试，可是一直没有跟踪过覆盖率。把覆盖率统计加上以后，就能看出测试的本钱都花到了哪里。没被覆盖到的路径，最适合拿来用 [Miri 和 sanitizer](ch05-miri-valgrind-and-sanitizers-verifying-u.md) 做进一步检查：

**推荐的覆盖率配置：**

```bash
# Quick workspace coverage (proposed CI command)
cargo llvm-cov --workspace \
    --ignore-filename-regex 'tests?\.rs$' \
    --fail-under-lines 75 \
    --html

# Per-crate coverage for targeted improvement
for crate in accel_diag event_log topology_lib network_diag compute_diag fan_diag; do
    echo "=== $crate ==="
    cargo llvm-cov --package "$crate" --json 2>/dev/null | \
        jq -r '.data[0].totals | "Lines: \(.lines.percent | round)%  Branches: \(.branches.percent | round)%"'
done
```

注释的意思：第一组是快速统计整个工作区的覆盖率（建议放进 CI 的命令），排除测试文件，行覆盖率低于 75% 就报失败，并生成 HTML 报告。第二组是一个 `for` 循环：给列表里的六个 crate 逐个统计覆盖率，好有针对性地改进。

**预计覆盖率很高的 crate**（根据测试的密集程度判断）：
- `topology_lib`——有一套 922 行的黄金文件测试（golden-file test）
- `event_log`——一张登记表（registry），配了 `create_test_record()` 这样的辅助函数
- `cable_diag`——用了 `make_test_event()` / `make_test_context()` 这样的辅助函数写法

**预计的覆盖缺口**（根据读代码的判断）：
- 和 IPMI 通信的那条路上，处理出错的那些分支
- GPU 硬件相关的分支（要有真的 GPU 才能走到）
- 解析 `dmesg` 输出时的边界情况（输出内容取决于平台）

> **📖 名词解释**
> - **黄金文件测试（golden-file test）**：把程序的输出和事先存好的一份“标准答案文件”比对。
> - **覆盖缺口（coverage gap）**：没有被任何测试执行到的代码。
> - **IPMI**：一种和服务器上的管理硬件“对话”的标准接口。
> - **GPU**：图形处理器，一般就是显卡里的那块芯片。
> - **`dmesg`**：Linux 的一条命令，用来查看内核（操作系统的核心）打出来的消息。

> **覆盖率的 80/20 法则**：把覆盖率从 0% 提到 80%，是顺顺当当的事。从 80% 提到 95%，就要编出越来越刻意、越来越别扭的测试场景。从 95% 提到 100%，就得靠 `#[cfg(not(...))]` 这类排除手段，而且多半不值得花这个力气。把**行覆盖率 80%、分支覆盖率 70%** 当作一条实际的最低线。

### 覆盖率统计出问题时怎么查

| 症状 | 原因 | 解决办法 |
|---------|-------|-----|
| `llvm-cov` 对所有文件都显示 0% | 插桩没有生效 | 一定要运行 `cargo llvm-cov`，不要把 `cargo test` 和 `llvm-cov` 分成两步、各跑各的 |
| 覆盖率把 `unreachable!()` 算成没覆盖 | 这些分支在编译出来的代码里确实存在 | 用 `#[cfg(not(tarpaulin_include))]`，或者把它们加进排除用的正则表达式里 |
| 加上覆盖率统计后，测试程序崩溃 | 插桩和 sanitizer 冲突 | 不要把 `cargo llvm-cov` 和 `-Zsanitizer=address` 放在一起用；分开各跑一次 |
| `llvm-cov` 和 `tarpaulin` 算出的覆盖率不一样 | 两者的插桩办法不同 | 以 `llvm-cov` 为准（它是编译器自带的）；差距很大时，就去提 issue |
| 报错 `error: profraw file is malformed` | 测试程序跑到一半崩溃了 | 先修好让测试崩溃的问题；程序异常退出时，profraw 文件就是坏的 |
| 分支覆盖率低得不像话 | 优化器会为 `match` 的各条分支、`unwrap` 等等另外生成一些分支 | 定最低线时看*行*覆盖率更实际；分支覆盖率天生就更低 |

> **📖 名词解释**
> - **正则表达式（regular expression，regex）**：一种描述“文字长什么样”的匹配式子，比如“名字以 `tests.rs` 结尾的文件”。
> - **优化器（optimizer）**：编译器里负责让程序跑得更快的部分。
> - **issue**：挂在开源项目上的一条问题报告，用来报告 bug 或者提出意见。

### 动手试试

1. **给你的项目量一量覆盖率**：运行 `cargo llvm-cov --workspace --html`
   并打开报告。找出覆盖率最低的三个文件。它们是压根没写测试，还是天生就难测（依赖硬件的代码）？

2. **设一道覆盖率闸门**：把 `cargo llvm-cov --workspace --fail-under-lines 60`
   加进你的 CI。故意把一个测试注释掉，确认 CI 真的会失败。然后，把最低线提高到“你项目实际覆盖率减去 2%”的位置。

3. **分支覆盖率和行覆盖率比一比**：写一个带 3 条分支的 `match` 的函数，
   只测其中 2 条。比较行覆盖率（可能显示 66%）和分支覆盖率（可能显示 50%）。对你的项目来说，哪个指标更有用？

### 怎么挑选覆盖率工具

```mermaid
flowchart TD
    START["需要统计代码覆盖率？"] --> ACCURACY{"最看重什么？"}
    
    ACCURACY -->|"要最准确"| LLVM["cargo-llvm-cov<br/>基于源码，编译器自带"]
    ACCURACY -->|"只想快速查一下"| TARP["cargo-tarpaulin<br/>只能在 Linux 上用，速度快"]
    ACCURACY -->|"要合并多次运行的结果"| GRCOV["grcov<br/>Mozilla 出品，合并多份剖析数据"]
    
    LLVM --> CI_GATE["CI 覆盖率闸门<br/>--fail-under-lines 80"]
    TARP --> CI_GATE
    
    CI_GATE --> UPLOAD{"上传到哪里？"}
    UPLOAD -->|"Codecov"| CODECOV["codecov/codecov-action"]
    UPLOAD -->|"Coveralls"| COVERALLS["coverallsapp/github-action"]
    
    style LLVM fill:#91e5a3,color:#000
    style TARP fill:#e3f2fd,color:#000
    style GRCOV fill:#e3f2fd,color:#000
    style CI_GATE fill:#ffd43b,color:#000
```

这张图怎么读：从“需要统计代码覆盖率？”出发，先问自己最看重什么。要最准确，选 `cargo-llvm-cov`；只想快速查一下，选 `cargo-tarpaulin`；要把好几次测试运行的结果合并起来，选 `grcov`。选好工具以后，在 CI 里设一道覆盖率闸门（比如 `--fail-under-lines 80`）。最后一步是决定把数据上传到哪个服务：Codecov 或者 Coveralls。图里最后两个方框（`codecov/codecov-action`、`coverallsapp/github-action`）是 GitHub Actions 里现成的“动作”（action）的名字，拿来就能用。

### 🏋️ 练习

#### 🟢 练习 1：第一份覆盖率报告

安装 `cargo-llvm-cov`，在随便哪个 Rust 项目上运行它，然后打开 HTML 报告。找出行的覆盖率最低的三个文件。

<details>
<summary>参考答案</summary>

```bash
cargo install cargo-llvm-cov
cargo llvm-cov --workspace --html --open
# The report sorts files by coverage — lowest at the bottom
# Look for files under 50% — those are your blind spots
```

注释里说的是：报告会按覆盖率给文件排序，最低的排在最下面。找一找低于 50% 的文件——它们就是你的盲点。
</details>

#### 🟡 练习 2：CI 覆盖率闸门

给 GitHub Actions 的工作流加一道覆盖率闸门：行覆盖率一旦低于 60%，就判失败。把一个测试注释掉，验证它真的管用。

<details>
<summary>参考答案</summary>

```yaml
# .github/workflows/coverage.yml
name: Coverage
on: [push, pull_request]
jobs:
  coverage:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview
      - run: cargo install cargo-llvm-cov
      - run: cargo llvm-cov --workspace --fail-under-lines 60
```

把一个测试注释掉，推送上去，然后看着工作流失败。
</details>

### 关键要点

- `cargo-llvm-cov` 是 Rust 里最准确的覆盖率工具——它用的是编译器自带的插桩
- 覆盖率证明不了代码是对的，但**覆盖率为零就证明完全没测过**——用它来找盲点
- 在 CI 里设一道覆盖率闸门（比如 `--fail-under-lines 80`），防止覆盖率往回退
- 别追着 100% 的覆盖率跑——把力气花在高风险的代码路径上（错误处理、`unsafe`、解析）
- 绝不要把覆盖率插桩和 sanitizer 放在同一次运行里一起用

---
