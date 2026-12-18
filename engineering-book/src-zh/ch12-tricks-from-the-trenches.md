# 一线实战小技巧 🟡

> **你将学到什么：**
> - 一些经过实战检验的做法，它们不好整齐地归进某一章
> - 一些常见的坑和补救办法——从 CI 时灵时不灵，到可执行文件变得臃肿
> - 一些今天就能用在任何 Rust 项目上、马上见效的小技巧
>
> **另请参阅：** 这本书里的每一章——这些技巧横跨了所有主题

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **CI（持续集成，Continuous Integration）**：一台替你自动干活的机器。每次你把代码传上去，它就从头编译、测试一遍，再告诉你结果。下面的比喻里叫它“验收站”。
> - **crate**：Rust 里的一个“包”，可以是一整个程序，也可以是一个库。你的项目用到的别的库，叫**依赖（dependency）**。

这一章收集了一些工程上的做法，它们在正式投入使用的 Rust 项目里会反复出现。每个技巧都是独立的——按什么顺序读都行。

---

### 1. 小心 `deny(warnings)` 这个陷阱

> **💡 生活比喻**
> 把编译器想成批作业的老师：小毛病只在旁边画条线提醒（警告，warning），作业照样算通过；大错才退回重做（错误，error）。`deny(warnings)` 是立规矩“小毛病也一律退回”，而且写在作业本的每一页上；老师哪天多了一条挑毛病的新标准，昨天的作业也会被退回。

> **📖 名词解释**
> - **lint（检查项）**：一条条自动检查代码的规则。编译器自带一批，Clippy 又补充了一大堆。
> - **Clippy**：Rust 的代码检查员，编译时顺便指出可以改进的地方。
> - **属性（attribute）**：写在代码里、给编译器看的附加说明。
> - **环境变量（environment variable）**：操作系统给程序看的一张“设置单”。`CARGO_ENCODED_RUSTFLAGS` 是 Cargo 认识的一个，用来给编译器传参数，比如 `-Dwarnings`（把警告当错误）。

**问题**：源代码里写着 `#![deny(warnings)]`，Clippy 一新增检查项，构建就会失败——昨天还能编译的代码，今天忽然编不过了。

**解决办法**：在 CI 里改用 `CARGO_ENCODED_RUSTFLAGS`，不要在源代码里写属性：

```yaml
# CI: treat warnings as errors without touching source
env:
  CARGO_ENCODED_RUSTFLAGS: "-Dwarnings"
```

或者用 `[workspace.lints]`，这样能管得更细：

```toml
# Cargo.toml
[workspace.lints.rust]
unsafe_code = "deny"

[workspace.lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
```

上面这段写在 `Cargo.toml` 里：`unsafe` 代码一律禁止（`deny`）；Clippy 的 `all` 这一组也一律禁止，`pedantic` 这一组只警告（`warn`）不报错。

> 完整写法请看 [编译期工具：工作区 lint](ch08-compile-time-and-developer-tools.md)。

---

### 2. 只编译一次，各种测试都能跑

> **📖 名词解释**
> - **单元测试 / 集成测试 / 文档测试（unit / integration / doc test）**：分别检查“一个个小零件”、“零件拼起来能不能配合”、“注释里的示例代码能不能跑通”。
> - **profile（编译配置档）**：Cargo 的一套编译设置，像洗衣机的“模式”：一换模式，机器就得从头走一遍。
> - **`cargo nextest`**：另一个跑测试的工具，速度快：测试并行跑，编译好的结果还能复用。

**问题**：在 `--lib`、`--doc`、`--test` 之间来回切换时，`cargo test` 每次都要重新编译，因为它们用的 profile 不一样。

**解决办法**：单元测试和集成测试改用 `cargo nextest`，文档测试单独跑：

```bash
cargo nextest run --workspace        # Fast: parallel, cached
cargo test --workspace --doc         # Doc-tests (nextest can't run these)
```

> `cargo-nextest` 的设置方法，请看 [编译期工具](ch08-compile-time-and-developer-tools.md)。

---

### 3. 功能开关（feature）要讲卫生

> **💡 生活比喻**
> 你卖的烤箱上有个“标准配件”开关，出厂默认打开，厂里测试时从来不关它。有一天顾客把它关了再用，烤箱罢工了——因为没人试过关掉的情况。

> **📖 名词解释**
> - **feature（功能开关）**：库的作者给库装的开关，用的人可以在 `Cargo.toml` 里决定开哪些、关哪些。`default = ["std"]` 的意思是“没特别说明时，默认打开 `std` 这个 feature”。
> - **嵌入式（embedded）**：电饭煲、电子表这类小设备，芯片上没有完整的操作系统，很多平常的功能用不了。
> - **`cargo-hack`**：一个专门把各种 feature 挨个试一遍的检查工具。

**问题**：一个库 crate 写着 `default = ["std"]`，可是没有人测试过 `--no-default-features` 的情况。终于有一天，一位嵌入式用户报告说：它编译不过。

**解决办法**：把 `cargo-hack` 加进 CI：

```yaml
- name: Feature matrix
  run: |
    cargo hack check --each-feature --no-dev-deps
    cargo check --no-default-features
    cargo check --all-features
```

三条命令依次是：每个 feature 单独打开查一遍；默认 feature 全关掉查一遍；所有 feature 全打开查一遍。

> 完整做法请看 [`no_std` 与 feature 验证](ch09-no-std-and-feature-verification.md)。

---

### 4. 锁文件的争论：该提交，还是该忽略？

> **💡 生活比喻**
> 餐厅进货时留一张小票，记着每样食材的牌子和批次。直接给客人上菜的餐厅（应用程序）要收好它，以后照着进货，菜就一模一样；卖半成品给别的餐厅的（库），就别把小票硬塞给人家。

**经验法则：**

| crate 的类型 | 要提交 `Cargo.lock` 吗？ | 为什么 |
|------------|---------------------|-----|
| 可执行程序 / 应用 | **要** | 构建可以复现 |
| 库 | **不要**（写进 `.gitignore`） | 让下游自己选版本 |
| 两种都有的工作区 | **要** | 以可执行程序为准 |

> **📖 名词解释**
> - **锁文件（lock file）**：就是 `Cargo.lock`，一张记着“实际用了哪些依赖、每个是哪个版本”的清单。
> - **提交（commit）**：在 git 里把文件正式记进版本记录。`.gitignore` 是一个清单文件，写在里面的东西 git 不替你记录。
> - **可复现的构建（reproducible build）**：同样的源代码，不管谁、什么时候编译，结果都一模一样。
> - **下游（downstream）**：使用你这个库的那些项目。

再加一个 CI 检查，保证锁文件一直是最新的：

```yaml
- name: Check lock file
  run: cargo update --locked  # Fails if Cargo.lock is stale
```

`--locked` 的意思是“不许改动 `Cargo.lock`”。所以 `Cargo.lock` 一过期，这条命令就失败。

---

### 5. 调试版程序，配上优化过的依赖

> **💡 生活比喻**
> 你在组装机器：自己做的零件还在反复改，每次改完都得很快再做一个；买来的现成零件不会再改。那就让自己的零件“快而粗糙”地做，买来的零件“精细”地做一次，多花的工夫只花一次。

> **📖 名词解释**
> - **调试版（debug build）**：给开发者自己用的版本，保留了很多方便找 bug 的信息，但没做优化，所以跑得慢。
> - **`dev` profile 和 `opt-level`（优化等级）**：前者是开发时用的那套编译设置；后者是其中一项，0 表示完全不优化，数字越大编译越慢。
> - **`serde` / `regex`**：两个很常用的库，前者负责把数据打包成文字或字节、再拆包还原，后者在文字里按格式查找内容。**解析器（parser）**：把一段文字按格式拆开、读懂它的程序。

**问题**：调试版程序跑起来慢得让人难受，因为依赖（尤其是 `serde`、`regex`）没做优化。

**解决办法**：在 `dev` profile 里给依赖做优化，同时让你自己的代码保持不优化，这样重新编译才快：

```toml
# Cargo.toml
[profile.dev.package."*"]
opt-level = 2  # Optimize all dependencies in dev mode
```

`package."*"` 里的 `*` 是通配符，代表“所有的依赖”。

这样第一次编译会稍微慢一点，但开发时程序跑起来快得多。对带数据库的服务和解析器，效果尤其明显。

> 按单个 crate 覆盖 profile 设置的办法，请看 [发布 profile](ch07-release-profiles-and-binary-size.md)。

---

### 6. CI 缓存越攒越多的问题

> **💡 生活比喻**
> 厨房里有个“半成品柜”，切好洗好的菜放进去，下次直接用。可要是每个帮厨（每个 PR）做完菜都往柜子里塞一盒新的，柜子很快就塞满，找东西越来越慢。改法：只有主厨（`main` 分支）能往里放新的，谁来借都可以。

> **📖 名词解释**
> - **缓存（cache）**：把编译好的中间结果存起来，下次直接用，不用重新编译。
> - **PR（Pull Request，拉取请求）**：你改好了代码，请大家检查，同意后合并进主干。
> - **分支（branch）**：代码的一条版本线，`main` 分支是项目正式版本所在的那条。**`Swatinem/rust-cache@v2`**：CI 里一个现成的插件，负责存和取 Rust 的编译缓存。

**问题**：`Swatinem/rust-cache@v2` 每来一个 PR 就保存一份新缓存，占的存储越来越多，恢复缓存也越来越慢。

**解决办法**：只从 `main` 分支保存缓存，但从哪个分支都可以恢复：

```yaml
- uses: Swatinem/rust-cache@v2
  with:
    save-if: ${{ github.ref == 'refs/heads/main' }}
```

对于有多个可执行程序的工作区，再加一个 `shared-key`：

```yaml
- uses: Swatinem/rust-cache@v2
  with:
    shared-key: "ci-${{ matrix.target }}"
    save-if: ${{ github.ref == 'refs/heads/main' }}
```

两段配置里，`save-if` 是保存的条件：只有当前分支是 `main` 时才保存。`shared-key` 是给缓存起的共用名字，让几个 CI 任务用同一份缓存。

> 完整的工作流程请看 [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md)。

---

### 7. `RUSTFLAGS` 和 `CARGO_ENCODED_RUSTFLAGS` 有什么不同

> **💡 生活比喻**
> 一栋楼里有你自己的办公室，也有租给别人的房间（第三方的 crate）。`RUSTFLAGS` 像用整栋楼的广播喇叭喊规定，每间房都得照办；`CARGO_ENCODED_RUSTFLAGS` 像把规定贴在自己办公室的门上，只管你自己的房间。

> **📖 名词解释**
> - **`RUSTFLAGS`**：一个环境变量，用来给编译器传参数，比如 `-Dwarnings`（把警告当错误）。
> - **构建脚本（build script）**：就是 `build.rs`，一段在编译之前先运行的小程序，替你的 crate 做准备工作。
> - **过程宏（proc-macro）**：一种在编译期间替你生成代码的宏。**第三方（third-party）**：不是你自己写的，是别人写好、你拿来用的。

**问题**：`RUSTFLAGS="-Dwarnings"` 对**所有东西**都生效——包括构建脚本和过程宏。`serde_derive` 的 `build.rs` 里冒出一个警告，你的 CI 就失败了。

**解决办法**：改用 `CARGO_ENCODED_RUSTFLAGS`，它只对最上层的 crate（你自己的 crate）生效：

```bash
# BAD — breaks on third-party build script warnings
RUSTFLAGS="-Dwarnings" cargo build

# GOOD — only affects your crate
CARGO_ENCODED_RUSTFLAGS="-Dwarnings" cargo build

# ALSO GOOD — workspace lints (Cargo.toml)
[workspace.lints.rust]
warnings = "deny"
```

三段依次是：不好的写法（会被第三方构建脚本的警告弄坏）、好的写法（只影响你自己的 crate）、也可以的写法（在 `Cargo.toml` 里设置工作区 lint）。

---

### 8. 用 `SOURCE_DATE_EPOCH` 做出可复现的构建

> **💡 生活比喻**
> 同一张图纸，哪个工人、哪一天照着做，做出来的东西都该一模一样。可要是每件产品都盖一个“几点几分做好”的章，两件产品就永远对不上。改法：不看墙上的钟，改看一张写着“这批货算作某个时刻做的”的纸条；没有纸条，才去看钟。

> **📖 名词解释**
> - **哈希值（hash）**：给一份文件算出来的一串“指纹”，内容差一点，指纹就完全不同。
> - **`chrono` 和时间戳（timestamp）**：前者是处理日期和时间的库；后者是一个整数，表示从 1970 年 1 月 1 日零点起到某个时刻过了多少秒。
> - **`SOURCE_DATE_EPOCH`**：一个环境变量，值是一个时间戳，意思是“这次构建统一算作在这个时刻做的”。

**问题**：在 `build.rs` 里把 `chrono::Utc::now()`（当前时间）嵌进程序，构建就不可复现了——每次构建出来的程序文件，哈希值都不一样。

**解决办法**：认下 `SOURCE_DATE_EPOCH` 这个环境变量，有它就按它说的办：

```rust
// 下面是 build.rs 里的代码
let timestamp = std::env::var("SOURCE_DATE_EPOCH")
    .ok()
    .and_then(|s| s.parse::<i64>().ok())
    .unwrap_or_else(|| chrono::Utc::now().timestamp());
println!("cargo:rustc-env=BUILD_TIMESTAMP={timestamp}");
```

这段代码先找环境变量 `SOURCE_DATE_EPOCH`，找得到而且能读成整数，就拿它当构建时间；找不到，才用 `chrono::Utc::now()` 取当前时间。最后一行是告诉 Cargo：把构建时间存进一个叫 `BUILD_TIMESTAMP` 的环境变量，编译时你的代码能读到它。

> 完整的 `build.rs` 写法，请看 [构建脚本](ch01-build-scripts-buildrs-in-depth.md)。

---

### 9. 用 `cargo tree` 给依赖去重的流程

> **💡 生活比喻**
> 你做菜要用酱油，酱油厂要用盐，盐厂又要用别的……一路追下去是一张很长的进货单。要是“酱油”在单子上出现 5 次、还是 5 个不同批次，厨房就得分别处理 5 遍。去重，就是让大家统一用同一个批次。

> **📖 名词解释**
> - **依赖树（dependency tree）**：你的项目用了谁、它们又用了谁，一层层画出来的“家谱”。
> - **`--duplicates` / `--invert`**：前者只列出有多个版本的依赖；后者把树倒过来画，看“谁用了我”。
> - **`syn` / `tokio-util`**：两个常用的库，前者是很多过程宏用来读懂代码的解析器，后者是 `tokio`（一个异步运行时）的辅助工具库。

**问题**：`cargo tree --duplicates` 显示 `syn` 有 5 个版本，`tokio-util` 有 3 个。编译起来慢得让人痛苦。

**解决办法**：按一套固定的流程去重：

```bash
# Step 1: Find duplicates
cargo tree --duplicates

# Step 2: Find who pulls the old version
cargo tree --invert --package syn@1.0.109

# Step 3: Update the culprit
cargo update -p serde_derive  # Might pull in syn 2.x

# Step 4: If no update available, pin in [patch]
# [patch.crates-io]
# old-crate = { git = "...", branch = "syn2-migration" }

# Step 5: Verify
cargo tree --duplicates  # Should be shorter
```

这五步是：

1. 找出重复的依赖。
2. 找出是谁把旧版本拉进来的：用 `--invert` 倒着查 `syn@1.0.109` 是谁在用。
3. 更新那个“罪魁祸首”：`cargo update -p serde_derive`，这一步可能会顺带把 `syn` 换成 2.x 版本。
4. 如果没有可用的更新，就在 `[patch]` 里指定，把旧的那个 crate 换成别的来源（比如某个 git 仓库里已经迁移到 `syn` 2 的分支）。
5. 验证：再跑一次 `cargo tree --duplicates`，列表应该变短了。

> `cargo-deny` 和供应链安全，请看 [依赖管理](ch06-dependency-management-and-supply-chain-s.md)。

---

### 10. 推送之前，先做个“冒烟测试”

> **💡 生活比喻**
> 寄包裹前自己先检查一遍：地址写清楚了吗，东西装齐了吗。花两分钟，少跑一趟快递点；省了这一步，包裹可能半天后才被退回来，只因为地址写歪了一点。“冒烟测试”就是这个意思：用最快的办法，先把最明显的问题挑出来。

> **📖 名词解释**
> - **推送（push）**：把你电脑上改好的代码，上传到网上的代码仓库。
> - **`cargo fmt`**：自动给代码排版的工具，`--check` 表示只检查、不改动。
> - **`cargo-make`**：一个“把一串命令起个名字、以后一声令下全部执行”的工具，流程写在 `Makefile.toml` 里。
> - **git 钩子（hook）**：git 在特定时刻自动运行的脚本，`pre-push` 钩子在推送之前运行。

**问题**：你一推送，CI 要跑 10 分钟，最后却因为一个格式问题失败了。

**解决办法**：推送之前，先在本地（你自己的电脑上）把快的检查跑一遍：

```toml
# Makefile.toml (cargo-make)
[tasks.pre-push]
description = "Local smoke test before pushing"
script = '''
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --lib
'''
```

```bash
cargo make pre-push  # < 30 seconds
git push
```

`Makefile.toml` 里定义了一个叫 `pre-push` 的任务，依次做三件事：检查排版、用 Clippy 检查代码、跑单元测试。以后只要运行 `cargo make pre-push`（不到 30 秒），通过了再 `git push`。

或者用 git 的 `pre-push` 钩子：

```bash
#!/bin/sh
# .git/hooks/pre-push
cargo fmt --all -- --check && cargo clippy --workspace -- -D warnings
```

中间的 `&&` 表示“前一条通过了，才跑后一条”。

> `Makefile.toml` 的写法，请看 [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md)。

---

### 🏋️ 练习

#### 🟢 练习 1：用上三个技巧

从这一章里挑三个技巧，用到一个已有的 Rust 项目上。哪一个技巧效果最明显？

<details>
<summary>🔑 参考答案</summary>

效果通常最明显的组合是：

1. **`[profile.dev.package."*"] opt-level = 2`** —— 开发模式下程序运行的速度立刻变快（对于解析任务特别重的代码，能快 2-10×）

2. **`CARGO_ENCODED_RUSTFLAGS`** —— 第三方代码的警告再也不会让 CI“假失败”

3. **`cargo-hack --each-feature`** —— 在任何有 3+ 个 feature 的项目里，通常都能找出至少一个坏掉的 feature 组合

```bash
# Apply trick 5:
echo '[profile.dev.package."*"]' >> Cargo.toml
echo 'opt-level = 2' >> Cargo.toml

# Apply trick 7 in CI:
# Replace RUSTFLAGS with CARGO_ENCODED_RUSTFLAGS

# Apply trick 3:
cargo install cargo-hack
cargo hack check --each-feature --no-dev-deps
```

这段命令依次用上了技巧 5、技巧 7（在 CI 里把 `RUSTFLAGS` 换成 `CARGO_ENCODED_RUSTFLAGS`）和技巧 3。

</details>

#### 🟡 练习 2：给你的依赖树去重

在一个真实的项目上运行 `cargo tree --duplicates`。至少去掉一个重复的依赖。量一量去掉之前和之后，编译各要花多久。

<details>
<summary>🔑 参考答案</summary>

```bash
# Before
time cargo build --release 2>&1 | tail -1
cargo tree --duplicates | wc -l  # Count duplicate lines

# Find and fix one duplicate
cargo tree --duplicates
cargo tree --invert --package <duplicate-crate>@<old-version>
cargo update -p <parent-crate>

# After
time cargo build --release 2>&1 | tail -1
cargo tree --duplicates | wc -l  # Should be fewer

# Typical result: 5-15% compile time reduction per eliminated
# duplicate (especially for heavy crates like syn, tokio)
```

最后两行注释说：通常每去掉一个重复依赖，编译时间减少 5-15%（尤其是 `syn`、`tokio` 这样的大块头）。

</details>

### 关键要点

- 用 `CARGO_ENCODED_RUSTFLAGS` 代替 `RUSTFLAGS`，免得把第三方的构建脚本弄坏、让 CI 失败
- `[profile.dev.package."*"] opt-level = 2` 是改善开发体验最有效的一个技巧
- 调好缓存的保存规则（只在 `main` 分支上保存，`save-if`），能防止活跃仓库的 CI 缓存越攒越多
- `cargo tree --duplicates` 加上 `cargo update`，是不花本钱就能省下编译时间的办法——每个月做一次
- 推送之前在本地用 `cargo make pre-push` 做一遍快速检查，省得在 CI 上来回折腾、白白浪费时间

---
