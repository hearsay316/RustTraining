# 依赖管理和供应链安全 🟢

> **你将学到什么：**
> - 用 `cargo-audit` 扫描已知的漏洞
> - 用 `cargo-deny` 执行许可证、安全通告和来源这三方面的规矩
> - 用 Mozilla 出品的 `cargo-vet` 验证供应链信不信得过
> - 追踪过时的依赖，检测破坏兼容性的 API 改动
> - 把依赖树画出来，并且给它去重
>
> **另请参阅：** [发布配置](ch07-release-profiles-and-binary-size.md) — 用 `cargo-udeps` 砍掉在这里发现的多余依赖 · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md) — 流水线里的 audit（审计）和 deny 两个任务 · [构建脚本](ch01-build-scripts-buildrs-in-depth.md) — `build-dependencies` 也是你供应链的一部分

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **crate（包）**：一个“包”——一整个程序，或者一个库（别人写好、供大家使用的那部分代码）。
> - **依赖（dependency）**：你的项目要用到的、别人写好的 crate。
> - **传递依赖（transitive dependency）**：“依赖的依赖”。你用一个 crate，它自己又要用别的 crate，别的 crate 还要用更多的，一层一层牵下去。
> - **依赖树（dependency tree）**：你的项目用了谁、它们又用了谁，一层一层画出来的“家谱”。
> - **`Cargo.lock`（锁文件，lock file）**：Cargo 自动记下的“精确采购单”，写着每个依赖（包括传递依赖）具体用的是哪个版本。对从注册表下载来的 crate，它还记着一个**校验和（checksum）**：按文件内容算出来的一串“指纹”，文件只要被改动一个字，指纹就对不上。
> - **注册表（registry）**：存放 crate 的“批发市场”。作者把写好的 crate 发布（上传）上去，要用的人从那里下载。Rust 最常用的注册表叫 crates.io。
> - **供应链（supply chain）**：你的程序用到的所有第三方代码，以及它们各自又用到的东西。你的程序要靠很多别人写好的 crate 拼起来，就像餐厅靠各家供应商送食材；供应链安全，就是保证这些“送来的东西”没被人动过手脚。
> - **漏洞（vulnerability）**：程序里的一处弱点，坏人可以利用它来搞破坏。
> - **恶意 crate（malicious crate）**：有人故意发布的、包藏着坏东西的 crate，比如偷偷偷走你的密码、删掉你的文件。

> **💡 生活比喻**
> 餐厅的每道菜，背后都连着一张长长的进货单：菜要用酱油，酱油厂要用盐，盐厂又要用别的。所以供货的队伍里只要有一家出问题——某一批食材不干净、某家的供货条款餐厅接受不了、有人故意混进了坏货——麻烦最后都会落到做菜的人头上。
>
> 对应到程序里：餐厅是你的项目；进货单是 `Cargo.lock` 里列着的全部依赖；不干净的食材是漏洞；供货条款是许可证；故意混进来的坏货是恶意 crate。

一个 Rust 二进制（编译出来的程序文件）里装的不只是你写的代码——`Cargo.lock` 里的每一个传递依赖，也都装在里面。那棵树上的任何一个地方出了漏洞、违反了许可证，或者混进了一个恶意 crate，都成了*你*的麻烦。这一章介绍的几件工具，能让依赖管理变得可以审查，也可以自动完成。

### cargo-audit —— 扫描已知的漏洞

先打个比方。

> **💡 生活比喻**
> 一发“问题食品通报”，餐厅就得翻自己的进货单，看有没有进过被通报的那一批。进货单上要是写着每一批货的准确批次号（这就是 `Cargo.lock` 的作用），翻起来就又快又准。
>
> 对应到程序里：进货单是 `Cargo.lock`；问题食品通报，是 RustSec 的安全通告数据库；拿进货单去对照通报，就是 `cargo-audit` 干的活。

[`cargo-audit`](https://github.com/rustsec/rustsec/tree/main/cargo-audit) 拿你的 `Cargo.lock` 去对照 [RustSec 安全通告数据库](https://rustsec.org/)。这个数据库专门记录已经发布的 crate 里已知的漏洞。

> **📖 名词解释**
> - **安全通告（advisory）**：公开出来的“问题通报”。某个 crate 的某个版本被发现有漏洞，就发一份通告，写明是哪个 crate、哪个版本、出了什么问题、该怎么解决。
> - **RustSec**：Rust 社区里专门负责安全的一组人。他们维护着这份安全通告数据库，每条通告有一个编号，形如 `RUSTSEC-2020-0159`。

```bash
# Install
cargo install cargo-audit

# Scan for known vulnerabilities
cargo audit

# Output:
# Crate:     chrono
# Version:   0.4.19
# Title:     Potential segfault in localtime_r invocations
# Date:      2020-11-10
# ID:        RUSTSEC-2020-0159
# URL:       https://rustsec.org/advisories/RUSTSEC-2020-0159
# Solution:  Upgrade to >= 0.4.20

# Check and fail CI if vulnerabilities exist
cargo audit --deny warnings

# Generate JSON output for automated processing
cargo audit --json

# Fix vulnerabilities by updating Cargo.lock
cargo audit fix
```

> **📖 名词解释**（这段命令里的词）
> - **`cargo install`**：安装一个 cargo 小工具。装好以后，就能用 `cargo` 加上它的名字来运行它。
> - **CI（持续集成）**：每次提交代码，就让机器自动编译、跑测试、做检查，哪一项没过就报失败。
> - **JSON**：一种很常见的、用文字存数据的格式，程序处理起来很方便。
> - **段错误（segfault）**：程序访问了不该访问的内存，被操作系统强行终止，也就是直接崩溃。

这段命令的意思，按顺序是：

1. `cargo install cargo-audit`：安装。
2. `cargo audit`：扫描已知的漏洞。注释里的“Output”是一段示例输出，逐行是：
   - `Crate`：出问题的 crate 是 `chrono`，一个处理日期和时间的库。
   - `Version`：版本是 `0.4.19`。
   - `Title`：问题是“调用 `localtime_r` 时可能出现段错误”。
   - `Date` 和 `ID`：通告的日期是 `2020-11-10`，编号是 `RUSTSEC-2020-0159`。
   - `URL`：这条通告的网页地址。
   - `Solution`：解决办法，升级到不低于 `0.4.20` 的版本。
3. `cargo audit --deny warnings`：再检查一遍，查出漏洞就判失败，CI 也就跟着失败。`--deny warnings` 的意思是“警告也算不通过”。
4. `cargo audit --json`：输出 JSON 格式的结果，方便交给别的程序自动处理。
5. `cargo audit fix`：通过更新 `Cargo.lock` 来修复漏洞，也就是把有问题的依赖换成没问题的版本。

**接入 CI（持续集成）：**

```yaml
# .github/workflows/audit.yml
name: Security Audit
on:
  schedule:
    - cron: '0 0 * * *'  # Daily check — advisories appear continuously
  push:
    paths: ['Cargo.lock']

jobs:
  audit:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: rustsec/audit-check@v2
        with:
          token: ${{ secrets.GITHUB_TOKEN }}
```

> **📖 名词解释**
> - **GitHub Actions**：GitHub（一个存放代码、大家一起写代码的网站）自带的 CI 服务。你把“要做哪些步骤”写成一个文件放进代码仓库，它就照着做。
> - **工作流（workflow）**：上面说的那个文件，规定“什么时候触发”和“依次做哪些事”。
> - **cron**：写“定时”的一种固定写法，五个位置依次表示分、时、日、月、星期。`0 0 * * *` 就是每天的 0 点 0 分，`*` 表示“任意”。
> - **推送（push）**：把你本地的代码上传到 GitHub 上的代码仓库。

这是一个 GitHub Actions 工作流文件，路径是 `.github/workflows/audit.yml`。它的意思是：

- 整套流程的名字叫 `Security Audit`（安全审计）。
- 它在两种情况下触发。第一种是定时：`cron: '0 0 * * *'` 表示每天零点跑一次，注释说的是“每天查一遍——新的安全通告会不停地出现”。第二种是有人推送代码，而且这次改动碰到了 `Cargo.lock`（`paths: ['Cargo.lock']`）。
- 任务 `audit` 在一台装着最新版 Ubuntu（一种 Linux 系统）的机器上跑，分两步：先用 `actions/checkout@v4` 把代码取下来；再用 `rustsec/audit-check@v2` 执行 `cargo audit`。`token: ${{ secrets.GITHUB_TOKEN }}` 是 GitHub 自动发给这次运行的一张“通行证”，`audit-check` 靠它把扫描结果报告回 GitHub。

### cargo-deny —— 全面执行你定下的规矩

> **💡 生活比喻**
> 验收员收货时，手里不只一张“问题食品通报”，而是有四本规矩要对照。一看通报：这批货有没有被通报过。二看供货条款：这家供应商定的条条款款，餐厅能不能接受。三看禁用名单：哪个牌子的货不许进，同一种货进了两个批次也要管。四看来源：只收指定供应商送的货，来路不明的一律不收。
>
> 对应到程序里：验收员是 `cargo-deny`；四本规矩就是下面说的四个方面——安全通告、许可证、禁用清单和来源。

[`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) 做的事远远不止扫描漏洞。它从四个方面执行你定下的规矩：

1. **安全通告（Advisories）**——已知的漏洞（和 cargo-audit 做的一样）
2. **许可证（Licenses）**——一张许可证清单，写明哪些允许、哪些禁止
3. **禁用清单（Bans）**——哪些 crate 禁止使用，或者同一个 crate 不许出现重复的版本
4. **来源（Sources）**——允许从哪些注册表和哪些 git 源下载依赖

```bash
# Install
cargo install cargo-deny

# Initialize configuration
cargo deny init
# Creates deny.toml with documented defaults

# Run all checks
cargo deny check

# Run specific checks
cargo deny check advisories
cargo deny check licenses
cargo deny check bans
cargo deny check sources
```

这段命令的意思：先安装。`cargo deny init` 是初始化配置，注释说它会生成一个 `deny.toml`，里面是带着说明的默认值。`cargo deny check` 跑全部检查。后面四条各只跑其中一项检查。

**`deny.toml` 的例子：**

```toml
# deny.toml

[advisories]
vulnerability = "deny"        # Fail on known vulnerabilities
unmaintained = "warn"         # Warn on unmaintained crates
yanked = "deny"               # Fail on yanked crates
notice = "warn"               # Warn on informational advisories

[licenses]
allow = [
    "MIT",
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Unicode-DFS-2016",
]
copyleft = "deny"             # No GPL/LGPL/AGPL in this project
default = "deny"              # Deny anything not explicitly allowed

[bans]
multiple-versions = "warn"    # Warn if same crate appears at 2 versions
wildcards = "deny"            # No path = "*" in dependencies
highlight = "all"             # Show all duplicates, not just first

# Ban specific problematic crates
deny = [
    # openssl-sys pulls in C OpenSSL — prefer rustls
    { name = "openssl-sys", wrappers = ["native-tls"] },
]

# Allow specific duplicate versions (when unavoidable)
[[bans.skip]]
name = "syn"
version = "1.0"               # syn 1.x and 2.x often coexist

[sources]
unknown-registry = "deny"     # Only allow crates.io
unknown-git = "deny"          # No random git dependencies
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
```

> **📖 名词解释**
> - **许可证（license）**：代码作者给使用者定的“使用条款”：你可以怎样用这份代码，有什么条件。
> - **著佐权（copyleft）**：一类“带传染性”的许可证，GPL、LGPL、AGPL 都属于这一类。它的要求是：把它用进你的作品、再对外发布时，也得公开源代码，并且用同样的许可证发布。
> - **不再维护（unmaintained）**：crate 的作者已经不管它了，出了漏洞也没人修。
> - **被撤回（yanked）**：crate 的作者把已经发布的某个版本标成“别再用这一版”。
> - **不通过和警告**（`"deny"` 和 `"warn"`）：前者是“发现就判不通过”，后者是“只提醒一下，不算失败”。
> - **git 源（git source）**：不从注册表下载，而是直接从某个 git 代码仓库下载依赖。
> - **`syn`**：很多过程宏（会写代码的代码）用来读懂代码的解析器。
> - **加密通信库**：程序之间加密通话用的工具。`openssl-sys` 是给 C 语言写的 OpenSSL（一套这样的库）包的一层“接口外壳”，用它就会把 C 代码带进你的项目；`rustls` 是用 Rust 写的另一个选择；`native-tls` 也是一个做加密通信的 crate，它内部要靠 `openssl-sys` 这样的 crate 去干活。

这份 `deny.toml` 里英文注释的意思，按四段说：

- `[advisories]`（安全通告）：发现已知漏洞，判不通过；对不再维护的 crate，警告；用到被撤回的 crate，判不通过；对只是提醒一下的通告，警告。
- `[licenses]`（许可证）：`allow` 是允许清单，这里放行 MIT、Apache-2.0、BSD-2-Clause、BSD-3-Clause、ISC、Unicode-DFS-2016 这六种许可证。`copyleft = "deny"` 是这个项目里不要 GPL、LGPL、AGPL。`default = "deny"` 是没有明确写进允许清单的，一律禁止。
- `[bans]`（禁用清单）：`multiple-versions = "warn"`，同一个 crate 出现两个版本时警告。`wildcards = "deny"`，依赖的版本号不许用 `*` 来写（星号叫通配符，wildcard，意思是“随便哪个都行”；代码块里的注释把它写成了 `path = "*"`）。`highlight = "all"`，把所有重复的版本都显示出来，而不是只显示第一个。中间的 `deny = [...]` 是禁用特定的、会惹麻烦的 crate：这里禁的是 `openssl-sys`，因为它会把 C 语言的 OpenSSL 带进来，注释建议改用 rustls；后面的 `wrappers = ["native-tls"]` 是开的一个口子，通过 `native-tls` 这个 crate 间接用到它是允许的。最后的 `[[bans.skip]]` 是对实在躲不开的重复版本放行：这里放行 `syn` 的 `1.0` 版，注释说 syn 1.x 和 2.x 经常同时出现。
- `[sources]`（来源）：`unknown-registry = "deny"`，只允许 crates.io 这个注册表。`unknown-git = "deny"`，不许用随随便便的 git 依赖。`allow-registry` 列出的那个网址，是 crates.io 的“商品目录”所在的 git 仓库，写上它等于说“只认这一个注册表”。

**许可证检查**对商业项目特别有用：

```bash
# Check which licenses are in your dependency tree
cargo deny list

# Output:
# MIT          — 127 crates
# Apache-2.0   — 89 crates
# BSD-3-Clause — 12 crates
# MPL-2.0      — 3 crates   ← might need legal review
# Unicode-DFS  — 1 crate
```

> **📖 名词解释**
> - **MPL-2.0**：Mozilla 公开许可证 2.0 版，一种带著佐权要求的许可证（要求比 GPL 松），不像 MIT 那样宽松。
> - **法务**：公司里专门处理法律问题的人。

`cargo deny list` 列出你的依赖树里都用了哪些许可证。示例输出是：MIT 许可证的 crate 有 127 个，Apache-2.0 有 89 个，BSD-3-Clause 有 12 个，MPL-2.0 有 3 个，Unicode-DFS 有 1 个。MPL-2.0 那一行后面的箭头是个提醒：这一种可能需要请法务审一审。

### cargo-vet —— 验证供应链信不信得过

> **💡 生活比喻**
> 查通报只能知道“这批货有没有被通报过”，不能说明它到底干不干净。更踏实的办法是：请一位信得过的老师傅，亲口验一批货，验完在验收单上签字。别的餐厅要是信得过这位老师傅，就可以直接认他签过字的验收单，不用自己再验一遍。
>
> 对应到程序里：老师傅验货，是人真的读过这个 crate 的代码，这叫审查（review）；签字，是 `cargo-vet` 记下的认证（certification）；认别家签的单子，是从信得过的组织导入（import）审查记录。

[`cargo-vet`](https://github.com/mozilla/cargo-vet) 是 Mozilla 出品的。它回答的是另一个问题。它问的不是“这个 crate 有没有已知的 bug？”，而是“有没有一个信得过的人，真的审查过这份代码？”

> **📖 名词解释**
> - **Mozilla**：开发 Firefox 浏览器的组织。
> - **`serde`**：Rust 里常用的一个库，用来把数据打包成文字或字节，再还原回来。

```bash
# Install
cargo install cargo-vet

# Initialize (creates supply-chain/ directory)
cargo vet init

# Check which crates need review
cargo vet

# After reviewing a crate, certify it:
cargo vet certify serde 1.0.203
# Records that you've audited serde 1.0.203 for your criteria

# Import audits from trusted organizations
cargo vet import mozilla
cargo vet import google
cargo vet import bytecode-alliance
```

这段命令的意思：

1. `cargo vet init`：初始化，会新建一个 `supply-chain/` 目录。
2. `cargo vet`：检查哪些 crate 还需要审查。
3. `cargo vet certify serde 1.0.203`：审查完一个 crate 以后，为它签字认证。注释说的是：这条命令记下“你已经按你定的标准审查过 serde 1.0.203”。
4. `cargo vet import mozilla`、`cargo vet import google`、`cargo vet import bytecode-alliance`：从信得过的组织导入审查记录。这三行导入的是 mozilla、google 和 bytecode-alliance（三个组织的名字）的记录。

**它是这样工作的：**

```text
supply-chain/
├── audits.toml       ← Your team's audit certifications
├── config.toml       ← Trust configuration and criteria
└── imports.lock      ← Pinned imports from other organizations
```

`supply-chain/` 目录里有三个文件，箭头后面的注释说的是：`audits.toml` 是你的团队签字的审查认证；`config.toml` 是信任配置和审查标准，也就是“信任谁”和“按什么标准审查”；`imports.lock` 是从别的组织导入的记录，而且钉（pin）在了确定的版本上，不会悄悄变。

`cargo-vet` 对供应链要求很严的组织最有用，比如政府部门、金融行业和基础设施（给整个社会提供基础服务的系统，比如网络、交通、供电）的运营方。对大多数团队来说，`cargo-deny` 提供的保护已经够用了。

### cargo-outdated 和 cargo-semver-checks

> **💡 生活比喻**
> 这里是两件事。第一件是盘货：看仓库里哪些货出了新批次，可以换了。第二件只跟自己也生产零件卖的人有关：你改了零件上的插口，就得在摆上货架之前，先拿老客户手里的插头试一试，看还插不插得上。
>
> 对应到程序里：盘货是 `cargo-outdated`；改插口，是库 crate 改了 API；拿老插头试，是 `cargo-semver-checks` 在检查破坏兼容性的改动。

> **📖 名词解释**
> - **工作区（workspace）**：把好几个 crate 放在同一个大项目文件夹里统一管理。`--workspace` 就是“工作区里的 crate 全都查”。
> - **库 crate**：发布出去、给别的程序用的 crate。它对外提供的那套函数和类型，叫 **API**（应用程序接口）。
> - **语义化版本（semantic versioning，简称 semver）**：给版本号定的规矩。版本号写成“主版本号.次版本号.修订号”（MAJOR.MINOR.PATCH）：做了破坏兼容的改动，把主版本号加 1；只是加了向后兼容的新功能，把次版本号加 1；只是修修补补，把修订号加 1。
> - **破坏性改动（breaking change）**：改了 API，原来能正常用这个库的代码，升级以后编不过了，或者结果不对了。
> - **公开和私有（public / private）**：公开的函数，用这个库的人都能调用；私有的函数，只有库自己的代码能用。
> - **结构体（struct）和字段（field）**：结构体是一种自己定义的数据类型，字段是它里面的每一项数据。

**`cargo-outdated`**——找出有更新版本的依赖：

```bash
cargo install cargo-outdated

cargo outdated --workspace
# Output:
# Name        Project  Compat  Latest   Kind
# serde       1.0.193  1.0.203 1.0.203  Normal
# regex       1.9.6    1.10.4  1.10.4   Normal
# thiserror   1.0.50   1.0.61  2.0.3    Normal  ← major version available
```

`cargo outdated --workspace` 查的是整个工作区。示例输出是一张表：`Name` 是依赖的名字；`Project` 是项目现在用的版本；`Compat` 是不改 `Cargo.toml` 就能直接升到的最新版本；`Latest` 是最新的版本；`Kind` 是依赖的种类。前两行，`serde` 和 `regex` 都有能直接升的新版本。第三行 `thiserror` 的 `Latest` 是 `2.0.3`，箭头在提醒：有主版本号（major version）可以升。

**`cargo-semver-checks`**——在发布之前，检测破坏兼容性的 API 改动。对库 crate 来说必不可少：

```bash
cargo install cargo-semver-checks

# Check if your changes are semver-compatible
cargo semver-checks

# Output:
# ✗ Function `parse_gpu_csv` is now private (was public)
#   → This is a BREAKING change. Bump MAJOR version.
#
# ✗ Struct `GpuInfo` has a new required field `power_limit_w`
#   → This is a BREAKING change. Bump MAJOR version.
#
# ✓ Function `parse_gpu_csv_v2` was added (non-breaking)
```

`cargo semver-checks` 检查你做的改动是不是还符合语义化版本的规矩。示例输出里，前两条前面打的是叉（✗）：函数 `parse_gpu_csv` 现在变成私有的了（原来是公开的）；结构体 `GpuInfo` 多了一个必须填的字段 `power_limit_w`。这两件事都是破坏性改动（BREAKING change），所以提示要把主版本号（MAJOR）加 1。最后一条前面打的是勾（✓）：新增了函数 `parse_gpu_csv_v2`，这不破坏兼容。

### cargo-tree —— 画出依赖树，给它去重

> **💡 生活比喻**
> 盘点一家餐厅的进货，从一道菜开始追：菜要用酱油，酱油厂要用盐，盐厂又要用别的……一路追下去，画出来正好是一棵树，树根是你的项目。盘货时最怕同一种货在单子上出现好几次，还是好几个批次：厨房得分别处理好几遍。所以要做两件事：把这棵树画出来看清楚，再想办法把重复的批次统一成一个。
>
> 对应到程序里：这棵树是依赖树；菜、酱油、盐是各个 crate；“同一种货的几个批次”，是同一个 crate 的几个版本。

`cargo tree` 是 Cargo 自带的，不用另外安装。想看懂自己的依赖关系图（dependency graph），它特别管用：

```bash
# Full dependency tree
cargo tree

# Find why a specific crate is included
cargo tree --invert --package openssl-sys
# Shows all paths from your crate to openssl-sys

# Find duplicate versions
cargo tree --duplicates
# Output:
# syn v1.0.109
# └── serde_derive v1.0.193
#
# syn v2.0.48
# ├── thiserror-impl v1.0.56
# └── tokio-macros v2.2.0

# Show only direct dependencies
cargo tree --depth 1

# Show dependency features
cargo tree --format "{p} {f}"

# Count total dependencies
cargo tree | wc -l
```

> **📖 名词解释**
> - **依赖关系图（dependency graph）**：“谁用了谁”的关系图。画成一棵树的样子时，就叫依赖树。
> - **直接依赖（direct dependency）**：你自己写进 `Cargo.toml`、直接拿来用的 crate。它们各自带进来的，是传递依赖。
> - **管道 `|` 和 `wc -l`**：`|` 把前一条命令的输出，交给后一条命令当输入；`wc -l` 用来数行数。

这段命令的意思：

- `cargo tree`：画出完整的依赖树。
- `cargo tree --invert --package openssl-sys`：查一个具体的 crate 为什么会被带进来。它把树倒过来画，列出从你的 crate 走到 `openssl-sys` 的所有路径，也就是“谁用了它，又是谁用了那个谁”。
- `cargo tree --duplicates`：找出重复的版本。示例输出里，`syn` 出现了两次：`v1.0.109` 是 `serde_derive v1.0.193` 在用；`v2.0.48` 是 `thiserror-impl v1.0.56` 和 `tokio-macros v2.2.0` 在用。输出里的 `└──`、`├──` 是画树的连线，表示“上面那个 crate 用到了这一行的 crate”。
- `cargo tree --depth 1`：只显示直接依赖。
- `cargo tree --format "{p} {f}"`：显示每个依赖的名字，以及它打开了哪些 feature（功能开关）。
- `cargo tree | wc -l`：数一数依赖一共有多少行。

**去重策略**：`cargo tree --duplicates` 显示同一个 crate 有两个大版本时，看看能不能更新那条依赖链，把它们统一起来。每多一个重复，编译时间就更长，二进制也更大。

### 应用：让多 crate 项目的依赖保持整洁

> **💡 生活比喻**
> 连锁餐厅不许各分店自己随便进货。总部写一张“统一进货标准”：酱油要哪个牌子、哪个批次，全写在一张纸上；分店要用酱油，只能照这张纸拿。这样就不会出现这家店用一批、那家店用另一批的情况。
>
> 对应到程序里：连锁餐厅是工作区（workspace），分店是工作区里的各个 crate，统一进货标准是 `[workspace.dependencies]`。

这个工作区用 `[workspace.dependencies]` 集中管理版本——这是一个非常好的做法。再配合 [`cargo tree --duplicates`](ch07-release-profiles-and-binary-size.md) 做体积分析，就能防止版本漂移，减少二进制体积的虚胖：

```toml
# Root Cargo.toml — all versions pinned in one place
[workspace.dependencies]
serde = { version = "1.0", features = ["derive"] }
serde_json = { version = "1.0", features = ["preserve_order"] }
regex = "1.10"
thiserror = "1.0"
anyhow = "1.0"
rayon = "1.8"
```

这段写在根目录的 `Cargo.toml` 里（“根”是指工作区最外层的那个文件夹）。注释说的是：所有版本都钉在一个地方。下面六行是统一规定的依赖：`serde` 和 `serde_json` 是把数据打包成文字、再还原成数据的工具，后者专门处理 JSON 这种格式；`regex` 用来按模式找文字（正则表达式）；`thiserror` 和 `anyhow` 是两个帮你处理错误的 crate；`rayon` 让一批数据分给几个 CPU 核心同时算。`version = "1.0"` 规定的是允许的版本范围。`features = [...]` 是要打开的功能开关，比如 `serde` 的 `derive`（让编译器自动替你的数据类型写好打包、还原的代码），`serde_json` 的 `preserve_order`（保持数据里各项的先后顺序）。

**建议给这个项目加上的：**

```bash
# Add to CI pipeline:
cargo deny init              # One-time setup
cargo deny check             # Every PR — licenses, advisories, bans
cargo audit --deny warnings  # Every push — vulnerability scanning
cargo outdated --workspace   # Weekly — track available updates
```

注释的意思是，把这几条加进 CI 流水线：`cargo deny init` 只做一次（初始设置）；`cargo deny check` 每一份 PR 都跑，查许可证、安全通告和禁用清单；`cargo audit --deny warnings` 每次推送都跑，扫描漏洞；`cargo outdated --workspace` 每周跑一次，跟进有哪些更新可用。PR 是拉取请求（pull request）的简称：一份“我改了一些代码，请检查后合并进主仓库”的申请。

**建议这个项目用的 `deny.toml`：**

```toml
[advisories]
vulnerability = "deny"
yanked = "deny"

[licenses]
allow = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Unicode-DFS-2016"]
copyleft = "deny"     # Hardware diagnostics tool — no copyleft

[bans]
multiple-versions = "warn"   # Track duplicates, don't block yet
wildcards = "deny"

[sources]
unknown-registry = "deny"
unknown-git = "deny"
```

这份配置比前面的例子精简，四个方面的意思是：发现已知漏洞、用到被撤回的 crate，都判不通过。许可证只允许那六种，注释说的是“这是个硬件诊断工具——不要任何著佐权许可证”。重复版本只警告，注释说的是“先盯着重复的依赖，暂时不拦下来”；通配符判不通过。来路不明的注册表和 git 源，都判不通过。

### 供应链审计流水线

下面这张图是一张**流程图**（flowchart），`LR` 表示从左往右画。看图的方法：方框是一步要做的事，箭头表示先做哪一步、后做哪一步；箭头上带着文字的，意思是“满足了那个条件，才走这条路”。

```mermaid
flowchart LR
    PR["拉取请求（PR）"] --> AUDIT["cargo audit<br/>已知的 CVE 漏洞"]
    AUDIT --> DENY["cargo deny check<br/>许可证 + 禁用清单 + 来源"]
    DENY --> OUTDATED["cargo outdated<br/>每周定时跑"]
    OUTDATED --> SEMVER["cargo semver-checks<br/>只针对库 crate"]
    
    AUDIT -->|"没通过"| BLOCK["❌ 拦下，不许合并"]
    DENY -->|"没通过"| BLOCK
    SEMVER -->|"有破坏性改动"| BUMP["把主版本号加 1"]
    
    style BLOCK fill:#ff6b6b,color:#000
    style BUMP fill:#ffd43b,color:#000
    style PR fill:#e3f2fd,color:#000
```

把图翻译成大白话：有人提交了拉取请求（PR），先跑 `cargo audit` 查已知的 CVE 漏洞，再跑 `cargo deny check` 查许可证、禁用清单和来源，然后（按每周的安排）跑 `cargo outdated`；库 crate 再跑 `cargo semver-checks`。`cargo audit` 或者 `cargo deny check` 没通过，就拦下这次合并（红色方框）；`cargo semver-checks` 查出破坏兼容的改动，就要把主版本号加 1（黄色方框）。

> **📖 名词解释**
> - **CVE（Common Vulnerabilities and Exposures，通用漏洞披露）**：给公开披露的安全漏洞统一编号的一套体系。每个漏洞有一个编号，大家凭编号就能对上说的是哪一个漏洞。
> - **合并（merge）**：把一份拉取请求里的改动，并进主代码仓库。

### 🏋️ 练习

#### 🟢 练习 1：审计你的依赖

随便挑一个 Rust 项目，运行 `cargo audit` 和 `cargo deny init && cargo deny check`。查出了几条安全通告？你的依赖树里有几类许可证？

<details>
<summary>参考答案</summary>

```bash
cargo audit
# Note any advisories — often chrono, time, or older crates

cargo deny init
cargo deny list
# Shows license breakdown: MIT (N), Apache-2.0 (N), etc.

cargo deny check
# Shows full audit across all four dimensions
```

答案的思路：`cargo audit` 跑完，把查出的安全通告记下来。注释说，出问题的常常是 `chrono`、`time`（都是处理日期和时间的 crate）或者一些老 crate。接着 `cargo deny init` 建好配置，`cargo deny list` 列出许可证的分布，比如 MIT 有几个、Apache-2.0 有几个（括号里的 N 是个数）。最后 `cargo deny check` 把四个方面完整地检查一遍。另外，`&&` 的意思是“前一条命令成功了，才接着跑后一条”。

</details>

#### 🟡 练习 2：找出并消灭重复的依赖

在一个工作区上运行 `cargo tree --duplicates`。找一个出现了两个版本的 crate。你能不能更新 `Cargo.toml`，把它们统一成一个？量一量这样做对编译时间和二进制体积各有多大影响。

<details>
<summary>参考答案</summary>

```bash
cargo tree --duplicates
# Typical: syn 1.x and syn 2.x

# Find who pulls in the old version:
cargo tree --invert --package syn@1.0.109
# Output: serde_derive 1.0.xxx -> syn 1.0.109

# Check if a newer serde_derive uses syn 2.x:
cargo update -p serde_derive
cargo tree --duplicates
# If syn 1.x is gone, you've eliminated a duplicate

# Measure impact:
time cargo build --release  # Before and after
cargo bloat --release --crates | head -20
```

答案的思路：先运行 `cargo tree --duplicates`，典型的情况是 `syn` 同时有 1.x 和 2.x。然后找出是谁把旧版本带进来的：`cargo tree --invert --package syn@1.0.109`，输出类似 `serde_derive 1.0.xxx -> syn 1.0.109`，意思是 `serde_derive` 用到了 `syn 1.0.109`。再看更新的 `serde_derive` 是不是已经改用 `syn` 2.x：`cargo update -p serde_derive` 只更新 `serde_derive` 这一个依赖，然后再跑一次 `cargo tree --duplicates`。要是 `syn` 1.x 不见了，你就消灭了一个重复。最后量效果：`time cargo build --release` 测编译要花多久，改动之前、之后各测一次；`cargo bloat --release --crates | head -20` 按 crate 列出谁最占体积，`head -20` 表示只看前 20 行。

</details>

### 关键要点

- `cargo audit` 能抓出已知的 CVE 漏洞——每次推送都跑一遍，每天再定时跑一遍
- `cargo deny` 执行四个方面的规矩：安全通告、许可证、禁用清单和来源
- 用 `[workspace.dependencies]` 把版本管理集中起来，统一管好一个多 crate 的工作区
- `cargo tree --duplicates` 能揪出让体积虚胖的东西；每多一个重复，编译时间就更长，二进制也更大
- `cargo-vet` 是给安全要求很高的环境用的；对大多数团队来说，`cargo-deny` 已经够用

---
