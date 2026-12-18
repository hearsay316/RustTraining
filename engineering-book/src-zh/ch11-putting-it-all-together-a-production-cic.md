# 把前面学的全用上 —— 搭一条正式上线用的 CI/CD 流水线 🟡

> **你将学到什么：**
> - 怎样组织一条分好几站的 GitHub Actions CI 工作流（检查 → 测试 → 覆盖率 → 安全 → 交叉编译 → 发布）
> - 用 `rust-cache` 做缓存的几种策略，以及 `save-if` 的调法
> - 让 Miri 和 sanitizers 每天夜里按固定时间自动运行
> - 用 `Makefile.toml` 和提交前钩子（pre-commit hooks）把任务自动化
> - 用 `cargo-dist` 自动发布新版本
>
> **另请参阅：** [第 1 章 — 构建脚本](ch01-build-scripts-buildrs-in-depth.md) · [第 2 章 — 交叉编译](ch02-cross-compilation-one-source-many-target.md) · [第 3 章 — 基准测试](ch03-benchmarking-measuring-what-matters.md) · [第 4 章 — 代码覆盖率](ch04-code-coverage-seeing-what-tests-miss.md) · [第 5 章 — Miri 与 sanitizers](ch05-miri-valgrind-and-sanitizers-verifying-u.md) · [第 6 章 — 依赖管理](ch06-dependency-management-and-supply-chain-s.md) · [第 7 章 — 发布配置](ch07-release-profiles-and-binary-size.md) · [第 8 章 — 编译期工具](ch08-compile-time-and-developer-tools.md) · [第 9 章 — `no_std`](ch09-no-std-and-feature-verification.md) · [第 10 章 — Windows](ch10-windows-and-conditional-compilation.md)

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **CI（持续集成，Continuous Integration）**：每次有人交来新代码，机器就自动把它编译、检查、测试一遍，看有没有弄坏东西。
> - **CD（持续部署，Continuous Deployment，也叫持续交付）**：各项检查都通过以后，自动把程序打包好、发布出去，不用人动手。
> - **流水线（pipeline）**：工厂里的流水线。代码像零件一样，从第一站走到最后一站，每一站只干一件事，哪一站不合格就把零件拦下来。
> - **GitHub Actions**：GitHub（一个存放代码、大家一起写代码的网站）自带的“机器人”。你写一张清单，告诉它什么时候干活、干哪些活，它就替你把活干完。
> - **工作流（workflow）**：上面说的那张清单，写在一个文件里，规定“什么时候触发”和“依次做哪些事”。
> - **runner（运行器）**：真正干活的电脑。清单交给它，它就在上面把命令一条条跑完。
> - **sanitizers（消毒器）**：第 5 章讲的一类工具，专门检查程序有没有用错内存。
> - **提交前钩子（pre-commit hook）**：你把代码提交进 Git 之前，自动先跑一遍检查的小脚本。

> **💡 生活比喻**
> 把这一章想成一家汽车工厂。前面 10 章介绍的每个工具，都是一位专门的师傅：有的负责检查代码写得规不规范，有的负责跑测试，有的负责看测试漏掉了哪些地方。以前是你挨个去请师傅；现在要修一条流水线，让每个新零件一进门，就自动从每位师傅面前过一遍。哪位师傅说“不行”，零件就被拦下，退回去改。
>
> 对应到程序里：新零件是你推送上来的新代码；流水线是 CI/CD 流水线；各位师傅是流水线上的一个个检查步骤。

单个工具各有各的用处。可要是有一条流水线，每次你一推送（push）代码，它就自动把这些工具挨个调度起来，那带来的变化可就大了。这一章把第 1 章到第 10 章的工具组装起来，拼成一套完整的 CI/CD 工作流。

### 完整的 GitHub Actions 工作流

只要一个工作流文件，就能并行（同时）跑完所有检查步骤：

```yaml
# .github/workflows/ci.yml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

env:
  CARGO_TERM_COLOR: always
  CARGO_ENCODED_RUSTFLAGS: "-Dwarnings"  # Treat warnings as errors (top-level crate only)
  # NOTE: Unlike RUSTFLAGS, CARGO_ENCODED_RUSTFLAGS does not affect build scripts
  # or proc-macros, which avoids false failures from third-party warnings.
  # Use RUSTFLAGS="-Dwarnings" instead if you want to enforce on build scripts too.

jobs:
  # ─── Stage 1: Fast feedback (< 2 min) ───
  check:
    name: Check + Clippy + Format
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy, rustfmt

      - uses: Swatinem/rust-cache@v2  # Cache dependencies

      - name: Check Cargo.lock
        run: cargo fetch --locked

      - name: Check doc
        run: RUSTDOCFLAGS='-Dwarnings' cargo doc --workspace --all-features --no-deps

      - name: Check compilation
        run: cargo check --workspace --all-targets --all-features

      - name: Clippy lints
        run: cargo clippy --workspace --all-targets --all-features -- -D warnings

      - name: Formatting
        run: cargo fmt --all -- --check

  # ─── Stage 2: Tests (< 5 min) ───
  test:
    name: Test (${{ matrix.os }})
    needs: check
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - uses: Swatinem/rust-cache@v2

      - name: Run tests
        run: cargo test --workspace

      - name: Run doc tests
        run: cargo test --workspace --doc

  # ─── Stage 3: Cross-compilation (< 10 min) ───
  cross:
    name: Cross (${{ matrix.target }})
    needs: check
    strategy:
      matrix:
        include:
          - target: x86_64-unknown-linux-musl
            os: ubuntu-latest
          - target: aarch64-unknown-linux-gnu
            os: ubuntu-latest
            use_cross: true
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          targets: ${{ matrix.target }}

      - name: Install musl-tools
        if: contains(matrix.target, 'musl')
        run: sudo apt-get install -y musl-tools

      - name: Install cross
        if: matrix.use_cross
        uses: taiki-e/install-action@cross

      - name: Build (native)
        if: "!matrix.use_cross"
        run: cargo build --release --target ${{ matrix.target }}

      - name: Build (cross)
        if: matrix.use_cross
        run: cross build --release --target ${{ matrix.target }}

      - name: Upload artifact
        uses: actions/upload-artifact@v4
        with:
          name: binary-${{ matrix.target }}
          path: target/${{ matrix.target }}/release/diag_tool

  # ─── Stage 4: Coverage (< 10 min) ───
  coverage:
    name: Code Coverage
    needs: check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: llvm-tools-preview
      - uses: taiki-e/install-action@cargo-llvm-cov

      - name: Generate coverage
        run: cargo llvm-cov --workspace --lcov --output-path lcov.info

      - name: Enforce minimum coverage
        run: cargo llvm-cov --workspace --fail-under-lines 75

      - name: Upload to Codecov
        uses: codecov/codecov-action@v4
        with:
          files: lcov.info
          token: ${{ secrets.CODECOV_TOKEN }}

  # ─── Stage 5: Safety verification (< 15 min) ───
  miri:
    name: Miri
    needs: check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@nightly
        with:
          components: miri

      - name: Run Miri
        run: cargo miri test --workspace
        env:
          MIRIFLAGS: "-Zmiri-backtrace=full"

  # ─── Stage 6: Benchmarks (PR only, < 10 min) ───
  bench:
    name: Benchmarks
    if: github.event_name == 'pull_request'
    needs: check
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable

      - name: Run benchmarks
        run: cargo bench -- --output-format bencher | tee bench.txt

      - name: Compare with baseline
        uses: benchmark-action/github-action-benchmark@v1
        with:
          tool: 'cargo'
          output-file-path: bench.txt
          github-token: ${{ secrets.GITHUB_TOKEN }}
          alert-threshold: '115%'
          comment-on-alert: true
```

文件里一共有 6 站，每一站是一个**任务（job）**，任务里的每一条是一个步骤（step）：`check`（检查代码）、`test`（跑测试）、`cross`（交叉编译）、`coverage`（覆盖率）、`miri`（用 Miri 检查）、`bench`（基准测试，只在有人提交 PR 时才跑）。后面五站都写着 `needs: check`，意思是要等第一站通过了才开始。所以严格地说，是“先过第一关，后面五站同时开跑”。

> **📖 名词解释**
> - **PR（pull request，拉取请求）**：在 GitHub 上发起的一个请求：“我改了一些代码，请大家检查，没问题就合并进主线。”
> - **`main`**：项目的主分支，也就是大家公认的主线代码。

**流水线的执行流程：**

```text
                    ┌─────────┐
                    │  check  │  ← clippy + fmt + cargo check (2 min)
                    └────┬────┘
           ┌─────────┬──┴──┬──────────┬──────────┐
           ▼         ▼     ▼          ▼          ▼
       ┌──────┐  ┌──────┐ ┌────────┐ ┌──────┐ ┌──────┐
       │ test │  │cross │ │coverage│ │ miri │ │bench │
       │ (2×) │  │ (2×) │ │        │ │      │ │(PR)  │
       └──────┘  └──────┘ └────────┘ └──────┘ └──────┘
         3 min    8 min     8 min     12 min    5 min

Total wall-clock: ~14 min (parallel after check gate)
```

图里最上面是 `check`；它通过以后，箭头指向下面五项，它们同时开跑，每项下面标着大概要用的时间。最后一行的意思是：过了 `check` 这一关以后，其余几项是并行跑的，所以整条流水线从头到尾一共只要约 14 分钟。

### CI 缓存策略

> **💡 生活比喻**
> 缓存就像把做好的半成品放进冰箱：下一次做饭，直接拿出来接着做，不用从洗菜、切菜重新来一遍。麻烦也有：冰箱放不下太多东西，放久了的东西还会变质。所以什么能放、放多久、什么时候清掉，都得定好规矩。
>
> 对应到程序里：半成品是上一次编译好的中间结果，冰箱是缓存（cache），这些规矩就是这一节要讲的“缓存策略”。

[`Swatinem/rust-cache@v2`](https://github.com/Swatinem/rust-cache) 是 Rust 项目做 CI 缓存的标准动作（action，别人写好的一段常用操作，清单里写一行就能拿来用）。它把 `~/.cargo`（Cargo 管家放下载来的依赖包的目录）和 `target/`（放编译出来的东西的目录）存下来，留给下一次运行用；不过，很大的工作区（workspace，好几个 crate 放在一起组成的大项目）需要再调一调：

```yaml
# Basic (what we use above)
- uses: Swatinem/rust-cache@v2

# Tuned for a large workspace:
- uses: Swatinem/rust-cache@v2
  with:
    # Separate caches per job — prevents test artifacts bloating build cache
    prefix-key: "v1-rust"
    key: ${{ matrix.os }}-${{ matrix.target || 'default' }}
    # Only save cache on main branch (PRs read but don't write)
    save-if: ${{ github.ref == 'refs/heads/main' }}
    # Cache Cargo registry + git checkouts + target dir
    cache-targets: true
    cache-all-crates: true
```

**缓存失效的坑：**

缓存失效（cache invalidation）的意思是：旧缓存已经不能用了，要把它扔掉、重新做一份。这一步最容易出问题：

| 问题 | 解决办法 |
|---------|-----|
| 缓存越攒越大，没有尽头（超过 5 GB） | 把 `prefix-key: "v2-rust"` 设上去，强制换一份全新的缓存 |
| 不同的 feature 把缓存弄乱 | 用 `key: ${{ hashFiles('**/Cargo.lock') }}` |
| PR 的缓存把 `main` 的缓存覆盖掉 | 设置 `save-if: ${{ github.ref == 'refs/heads/main' }}` |
| 交叉编译的目标把缓存撑大 | 每个目标三元组（target triple）单独用一个 `key` |

> **📖 名词解释**
> - **feature（功能开关）**：第 9 章讲过的“可选功能”。开着的 feature 不同，编译出来的东西也不同，缓存也就对不上。
> - **`hashFiles`**：按文件内容算出一串“指纹”。`Cargo.lock` 是记着每个依赖确切版本的锁文件，它一变，指纹就变，缓存的 `key` 也跟着变。
> - **目标三元组（target triple）**：像 `x86_64-unknown-linux-musl` 这样，用三段名字写出“编译给哪种机器用”的目标。

**在各个任务之间共享缓存：**

`check` 这个任务负责把缓存存下来；排在它后面的几个任务（`test`、`cross`、`coverage`）负责读。因为 `save-if` 规定只有 `main` 分支才存缓存，所以 PR 的运行能直接用上已经缓存好的依赖，又不会写进过时的缓存。

> **在大型工作区上实测的效果**：从零开始编译（冷构建，cold build）大约 4 分钟 → 用上缓存以后大约 45 秒。光这一个缓存动作，流水线每跑一次就能省下大约 25 分钟的 CI 时间（把所有并行任务加在一起算）。

### 用 cargo-make 执行 `Makefile.toml` 里的任务

> **💡 生活比喻**
> 任务运行器（task runner）就像餐厅里的套餐。你只要说“来一份 A 套餐”，服务员就知道先上汤、再上主菜、最后上甜点，不用你把每道菜一样样报出来。
>
> 对应到程序里：套餐是一个有名字的任务，比如下面的 `cargo make dev`；“先上什么、后上什么”写在它的 `dependencies` 里。

[`cargo-make`](https://sagiegurari.github.io/cargo-make/) 提供了一个可移植的任务运行器，在各种操作系统上都能用（这一点和 `make`/`Makefile` 不一样）：

```bash
# Install
cargo install cargo-make
```

```toml
# Makefile.toml — at workspace root

[config]
default_to_workspace = false

# ─── Developer workflows ───

[tasks.dev]
description = "Full local verification (same checks as CI)"
dependencies = ["check", "test", "clippy", "fmt-check"]

[tasks.check]
command = "cargo"
args = ["check", "--workspace", "--all-targets"]

[tasks.test]
command = "cargo"
args = ["test", "--workspace"]

[tasks.clippy]
command = "cargo"
args = ["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"]

[tasks.fmt]
command = "cargo"
args = ["fmt", "--all"]

[tasks.fmt-check]
command = "cargo"
args = ["fmt", "--all", "--", "--check"]

# ─── Coverage ───

[tasks.coverage]
description = "Generate HTML coverage report"
install_crate = "cargo-llvm-cov"
command = "cargo"
args = ["llvm-cov", "--workspace", "--html", "--open"]

[tasks.coverage-ci]
description = "Generate LCOV for CI upload"
install_crate = "cargo-llvm-cov"
command = "cargo"
args = ["llvm-cov", "--workspace", "--lcov", "--output-path", "lcov.info"]

# ─── Benchmarks ───

[tasks.bench]
description = "Run all benchmarks"
command = "cargo"
args = ["bench"]

# ─── Cross-compilation ───

[tasks.build-musl]
description = "Build static binary (musl)"
command = "cargo"
args = ["build", "--release", "--target", "x86_64-unknown-linux-musl"]

[tasks.build-arm]
description = "Build for aarch64 (requires cross)"
command = "cross"
args = ["build", "--release", "--target", "aarch64-unknown-linux-gnu"]

[tasks.build-all]
description = "Build for all deployment targets"
dependencies = ["build-musl", "build-arm"]

# ─── Safety verification ───

[tasks.miri]
description = "Run Miri on all tests"
toolchain = "nightly"
command = "cargo"
args = ["miri", "test", "--workspace"]

[tasks.audit]
description = "Check for known vulnerabilities"
install_crate = "cargo-audit"
command = "cargo"
args = ["audit"]

# ─── Release ───

[tasks.release-dry]
description = "Preview what cargo-release would do"
install_crate = "cargo-release"
command = "cargo"
args = ["release", "--workspace", "--dry-run"]
```

文件里，每个 `[tasks.名字]` 下面写的是一个任务：`description` 是一句话说明；`dependencies` 列出“跑它之前要先跑完的任务”；`install_crate` 表示“电脑上还没装这个工具的话，先自动装上”；`toolchain` 指定用哪个工具链（跑 Miri 的那个任务指定了 `nightly`）。

**用法：**

```bash
# Equivalent of CI pipeline, locally
cargo make dev

# Generate and view coverage
cargo make coverage

# Build for all targets
cargo make build-all

# Run safety checks
cargo make miri

# Check for vulnerabilities
cargo make audit
```

每条命令对应文件里的一个同名任务：`dev` 在本地把 CI 那套检查跑一遍；`coverage` 生成覆盖率报告并打开来看；`build-all` 给所有目标编译；`miri` 做安全检查；`audit` 查有没有已知的漏洞。

### 提交前钩子：自己写脚本，或者用 `cargo-husky`

> **💡 生活比喻**
> 还是那家汽车工厂。流水线上的师傅再能干，也要等零件送进厂门才轮得到他们检查。提交前钩子就像每个工人自己工位旁的小检查台：零件装车送出去之前，自己先量一遍尺寸、看一眼外观，明显的毛病当场改掉。这样，带着毛病的零件根本不会上路，更不用等它上了流水线再被打回来。
>
> 对应到程序里：工人自检，是你提交代码之前自动跑的那段小脚本；装车送出去，是提交（commit）；流水线上的师傅，是 CI。

> **📖 名词解释**
> - **git 钩子（hook）**：git 在特定时刻自动运行的小脚本。**提交前钩子**（pre-commit hook）在你执行提交（commit，把改好的代码存进 Git 仓库）之前运行。脚本跑失败了，这次提交就会被拒绝，代码留在原地，等你先改好。
> - **shell 脚本**：写给命令行看的一串命令，按顺序一条条执行。第一行的 `#!/bin/sh` 就是在声明“这是一个 shell 脚本”。
> - **`set -e`**：只要有一条命令失败，整个脚本就立刻停下，并且报告失败。
> - **`cargo fmt --all -- --check`**：只检查代码排版、不改动；`--all` 表示工作区里所有 crate 都查。
> - **`cargo check`**：只做编译检查、不生成程序，所以快。`--workspace` 是整个工作区；`--all-targets` 表示库、程序、测试、示例全都查。
> - **`cargo clippy -- -D warnings`**：让 Clippy 挑代码里的毛病，并且把每一个警告都当成错误。
> - **`cargo test --lib`**：只跑库里的单元测试，所以快。

在问题进入 CI *之前*就把它拦住。推荐的做法是自己写一个 git 钩子——它简单、透明（每一步都写得明明白白，你看得见），也不依赖任何外部的东西：

```bash
#!/bin/sh
# .githooks/pre-commit

set -e

echo "=== Pre-commit checks ==="

# Fast checks first
echo "→ cargo fmt --check"
cargo fmt --all -- --check

echo "→ cargo check"
cargo check --workspace --all-targets

echo "→ cargo clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "→ cargo test (lib only, fast)"
cargo test --workspace --lib

echo "=== All checks passed ==="
```

开头两行注释里的 `.githooks/pre-commit` 是说：把这个脚本存成 `.githooks` 目录下的 `pre-commit` 文件。脚本先打印一行“=== Pre-commit checks ===”（提交前检查），然后照注释说的“先跑快的检查”，依次执行上面四项检查；每跑一项之前，`echo` 会先把接下来要跑的命令打印出来，让你知道进行到哪一步了。四项检查里只要有一项失败，脚本就停下来报告失败，这次提交也就被拦下了。全部通过以后，再打印“=== All checks passed ===”（全部检查通过）。

```bash
# Install the hook
git config core.hooksPath .githooks
chmod +x .githooks/pre-commit
```

注释写着“安装钩子”。两条命令是：`git config core.hooksPath .githooks` 告诉 git“钩子脚本都去 `.githooks` 这个目录里找”；`chmod +x .githooks/pre-commit` 给这个脚本加上“可以执行”的权限。

**另一种办法：`cargo-husky`**（它靠构建脚本自动把钩子装好）：

> ⚠️ **注意**：`cargo-husky` 从 2022 年起就没有更新过。它现在还能用，但实际上已经没人维护了。新项目请考虑用上面自己写钩子的办法。

```bash
cargo install cargo-husky
```

```toml
# Cargo.toml — add to dev-dependencies of root crate
[dev-dependencies]
cargo-husky = { version = "1", default-features = false, features = [
    "precommit-hook",
    "run-cargo-check",
    "run-cargo-clippy",
    "run-cargo-fmt",
    "run-cargo-test",
] }
```

第一条命令是安装 `cargo-husky`。第二段要加到根 crate（工作区最上面那一个）的 `Cargo.toml` 里，放进开发依赖下面：`version = "1"` 指定用大版本 1；`default-features = false` 把它默认的功能开关关掉，只打开后面列出的五个：`precommit-hook` 是装上提交前钩子，另外四个分别是自动运行 `cargo check`、`cargo clippy`、`cargo fmt`、`cargo test`。

> **📖 名词解释**
> - **构建脚本（build script，`build.rs`）**：第 1 章讲的“编译之前先运行的一段程序”。`cargo-husky` 就是靠它在编译时顺手把钩子装好。
> - **开发依赖（`[dev-dependencies]`）**：只在开发和测试时才用到的依赖，不会跟着你的库一起被别人用上。

### 发布新版本的流程：`cargo-release` 和 `cargo-dist`

> **💡 生活比喻**
> 工厂要出一批新产品，得办三件事：把铭牌上的型号改成新的；在成品上贴一张标签，写着“这一批是 2.0 版”；最后把货发出去。这些事琐碎，顺序又不能乱，漏一步就出岔子，于是请一位助理：你说一声“发 2.0 版”，他按顺序全办妥。至于发货，不同地方的客户要的包装不一样，得各打一个包裹。
>
> 对应到程序里：铭牌上的型号是版本号；标签是 git 标签（tag）；助理是 `cargo-release`；按各地要求打包发货的，是 `cargo-dist`。

> **📖 名词解释**
> - **版本号（version）**：像 `0.1.0` 这样由三段数字组成，中间用点隔开。只改最后一段，叫 patch（修订版）：`0.1.0 → 0.1.1`；改中间一段，叫 minor（次版本）：`0.1.1 → 0.2.0`。最前面一段叫 major（主版本）。
> - **git 标签（tag）**：贴在某一次提交上的牌子，名字通常像 `v0.2.0`，意思是“这就是 0.2.0 版”。
> - **crates.io**：Rust 的公共“应用商店”。大家把库发布（publish）到这里，别人才能让 Cargo 下载到它。
> - **占位符（placeholder）**：像 `{{version}}` 这样先占着位置的记号，运行时会被换成真正的版本号。
> - **`--dry-run`**：只预演，不真改任何东西。

**`cargo-release`** —— 它自动完成改版本号、打标签、发布这几件事：

```bash
# Install
cargo install cargo-release
```

这一条是安装命令。接着是它的配置文件：

```toml
# release.toml — at workspace root
[workspace]
consolidate-commits = true
pre-release-commit-message = "chore: release {{version}}"
tag-message = "v{{version}}"
tag-name = "v{{version}}"

# Don't publish internal crates
[[package]]
name = "core_lib"
release = false

[[package]]
name = "diag_framework"
release = false

# Only publish the main binary
[[package]]
name = "diag_tool"
release = true
```

`release.toml` 放在工作区根目录（第一行注释说的）。`[workspace]` 下面是整个工作区的发布规则：`consolidate-commits = true` 是把一次发布的改动合并成一次提交；`pre-release-commit-message` 是发布前那次提交的说明文字；`tag-message` 和 `tag-name` 分别是标签的说明和名字。后三项里都写着占位符 `{{version}}`，到时候会换成真正的版本号，比如标签名就成了 `v0.2.0`。再往下是逐个 crate 的设置。注释写着“内部 crate 不要发布”：`core_lib` 和 `diag_framework` 都是 `release = false`，不发布。注释又写着“只发布主程序”：`diag_tool` 是 `release = true`，要发布。

```bash
# Preview release
cargo release patch --dry-run

# Execute release (bumps version, commits, tags, optionally publishes)
cargo release patch --execute
# 0.1.0 → 0.1.1

cargo release minor --execute
# 0.1.1 → 0.2.0
```

三条命令是：先 `cargo release patch --dry-run`，注释写着 Preview release（预演发布），只演示一遍会做哪些事；再 `cargo release patch --execute`，真正执行发布——注释列了它会做的事：改版本号、提交、打标签，需要的话再发布；版本号从 `0.1.0 → 0.1.1`。最后 `cargo release minor --execute` 是升一级的发布，版本号从 `0.1.1 → 0.2.0`。

**`cargo-dist`** —— 给 GitHub Releases 生成可以下载的发布版程序：

```bash
# Install
cargo install cargo-dist

# Initialize (creates CI workflow + metadata)
cargo dist init

# Preview what would be built
cargo dist plan

# Generate the release (usually done by CI on tag push)
cargo dist build
```

四条命令依次是：安装；`cargo dist init` 做初始化，注释说它会创建 CI 工作流和一些配置信息（metadata）；`cargo dist plan` 预览将要构建哪些东西；`cargo dist build` 真正生成发布文件，注释提醒这一步通常由 CI 在有人推送标签时来做。

```toml
# Cargo.toml additions from `cargo dist init`
[workspace.metadata.dist]
cargo-dist-version = "0.28.0"
ci = "github"
targets = [
    "x86_64-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
]
install-path = "CARGO_HOME"
```

最后一段是 `cargo dist init` 自动加进 `Cargo.toml` 的配置，放在 `[workspace.metadata.dist]` 这个段里：`cargo-dist-version = "0.28.0"` 记下用的是哪个版本的 cargo-dist；`ci = "github"` 表示用 GitHub Actions 来跑；`targets` 列出要给哪四种目标编译（都是第 2 章讲过的目标三元组：三种 Linux，一种 Windows）；`install-path = "CARGO_HOME"` 指定把程序安装到哪里，`CARGO_HOME` 是 Cargo 管家放自己东西的目录。

这些配置会生成一份 GitHub Actions 工作流。只要有人推送了标签，这份工作流就做下面四件事：

1. 给所有目标平台编译出程序
2. 创建一个 GitHub Release（发布页），附上可以下载的 `.tar.gz` / `.zip` 压缩包
3. 生成安装脚本，有 shell 版和 PowerShell 版
4. 发布到 crates.io（如果配置了的话）

> **📖 名词解释**
> - **GitHub Releases**：GitHub 仓库里专门放“某个版本的下载文件”的发布页。
> - **`.tar.gz` / `.zip`**：两种压缩包。前者在 Linux 和 macOS 上常见，后者在 Windows 上常见。
> - **shell / PowerShell**：Linux、macOS 和 Windows 各自的命令行。这里的“安装脚本”是一段替用户把程序装好的命令，两种系统各写了一份。

### 亲自动手 —— 收官大练习

这个练习像学徒出师前的毕业作品：每一道工序前面都学过，这回要你一个人从头到尾把它做完整。它把每一章讲的内容都串在一起：你要给一个全新的 Rust 工作区搭出一条完整的工程流水线。

> **📖 名词解释**
> - **git 哈希值（git hash）**：每一次提交在 Git 里都对应一串“指纹”。把它嵌进程序，程序就能报告自己是用哪一次提交的代码构建的。
> - **时间戳（timestamp）**：一个整数，表示从 1970 年 1 月 1 日零点起到某个时刻过了多少秒。
> - **基准线（baseline）**：动手改代码之前先量一次、记下来的成绩。以后再量，都拿它来比。
> - **门槛（threshold）**：规定的最低达标线。覆盖率不到 80%，这一关就不通过。
> - **`deny.toml`**：`cargo-deny` 读的配置文件，里面写着“哪些依赖不许用、许可证要满足什么条件”。
> - **`openssl`**：一个做加密的库（第 2 章提过）。
> - **MIT / Apache-2.0**：两种常见的开源许可证，条款都很宽松，允许别人自由地使用和修改代码。
> - **可选依赖（optional dependency）**：平时不带上，打开了对应的开关才会编译进来的依赖。
> - **`lto = "thin"`、`strip = true`、`codegen-units = 1`**：第 7 章讲的三个发布配置项，用来优化发布版的程序。

1. **新建一个工作区**，里面放两个 crate：一个库（`core_lib`）和一个可执行程序（`cli`）。加一个 `build.rs`，用 `SOURCE_DATE_EPOCH` 把 git 哈希值和构建时间戳嵌进程序里（第 1 章）。

2. **配置交叉编译**，目标是 `x86_64-unknown-linux-musl` 和 `aarch64-unknown-linux-gnu`。用 `cargo zigbuild` 或 `cross` 验证这两个目标都能编译出来（第 2 章）。

3. **加一个基准测试**：用 Criterion 或 Divan，给 `core_lib` 里的一个函数测速。在本地跑一次，把结果记下来当基准线（第 3 章）。

4. **用 `cargo llvm-cov` 量代码覆盖率**。把最低门槛设成 80%，并验证它能达标通过（第 4 章）。

5. **运行 `cargo +nightly careful test` 和 `cargo miri test`**。如果你的代码里有 `unsafe` 代码，再加一个会运行到这些 `unsafe` 代码的测试（第 5 章）。

6. **配置 `cargo-deny`**：写一个 `deny.toml`，禁止使用 `openssl`，并且强制要求许可证是 MIT 或 Apache-2.0（第 6 章）。

7. **优化发布配置（release profile）**：设置 `lto = "thin"`、`strip = true` 和 `codegen-units = 1`。用 `cargo bloat` 量出优化前后的二进制文件大小（第 7 章）。

8. **加上 `cargo hack --each-feature` 验证**。给一个可选依赖建一个功能开关（feature flag），并确认只打开这一个开关时，代码也能编译通过（第 9 章）。

9. **写出 GitHub Actions 工作流**（本章内容），6 站全都要有。加上 `Swatinem/rust-cache@v2`，并用 `save-if` 调一调它什么时候保存缓存。

**成功的标准**：推送到 GitHub → CI 的每一站都亮绿灯 → `cargo dist plan` 列出了你的发布目标。做到这些，你就有了一条正式上线级别的 Rust 流水线。

### CI 流水线的整体结构

下面这张图就是那家“汽车工厂”墙上的流程牌，画的是这一章的流水线。看图的方法：

- 这是一张流程图，`LR` 是 Left to Right（从左到右）的缩写。
- 六个方框是流水线的六站，箭头是先后顺序：上一站通过了，才轮到下一站。
- 每个方框里写的是这一站要跑的命令，方框标题括号里是用时上限：第 1 站不到 2 分钟，第 2 站不到 5 分钟。第 6 站写着“只在推送 tag 时”，意思是平时推送代码不跑它，只有推送了标签才跑。

```mermaid
flowchart LR
    subgraph "第 1 站 —— 快速反馈（不到 2 分钟）"
        CHECK["cargo check<br/>cargo clippy<br/>cargo fmt"]
    end

    subgraph "第 2 站 —— 测试（不到 5 分钟）"
        TEST["cargo nextest<br/>cargo test --doc"]
    end

    subgraph "第 3 站 —— 覆盖率"
        COV["cargo llvm-cov<br/>fail-under 80%"]
    end

    subgraph "第 4 站 —— 安全"
        SEC["cargo audit<br/>cargo deny check"]
    end

    subgraph "第 5 站 —— 交叉编译"
        CROSS["musl static<br/>aarch64 + x86_64"]
    end

    subgraph "第 6 站 —— 发布（只在推送 tag 时）"
        REL["cargo dist<br/>GitHub Release"]
    end

    CHECK --> TEST --> COV --> SEC --> CROSS --> REL

    style CHECK fill:#91e5a3,color:#000
    style TEST fill:#91e5a3,color:#000
    style COV fill:#e3f2fd,color:#000
    style SEC fill:#ffd43b,color:#000
    style CROSS fill:#e3f2fd,color:#000
    style REL fill:#b39ddb,color:#000
```

> **📖 名词解释**
> - **`cargo nextest`**：一个跑测试的工具，把每个测试单独当成一项来跑。
> - **`cargo test --doc`**：只跑文档里的示例代码（文档测试），确认它们真的能编译、能运行。
> - **`fail-under 80%`**：覆盖率不到 80% 就判定这一站失败。
> - **`cargo audit` / `cargo deny check`**：前者查依赖里有没有已知的安全漏洞，后者查依赖有没有违反你定下的规则。
> - **musl static（musl 静态程序）**：第 2 章讲过。它不依赖目标机器上的系统库，拿过去就能运行。

### 关键要点

- 把 CI 组织成并行的几站：快的检查排在最前面，费时间的任务放在关卡（gate）后面，前面的关卡没过就不开跑
- 用 `Swatinem/rust-cache@v2`，再配上 `save-if: ${{ github.ref == 'refs/heads/main' }}`，能防止 PR 的缓存把事情搅乱（cache thrashing）：各个 PR 抢着存缓存，互相覆盖，缓存老是失效
- Miri 和更重的 sanitizers 放在每天夜里定时触发的 `schedule:` 上跑，不要每次推送都跑
- `Makefile.toml`（`cargo make`）把要用到好几个工具的流程打包成一条命令，方便在本地开发时用
- `cargo-dist` 自动完成跨平台的发布构建——别再手写平台矩阵（matrix）的 YAML 了

---
