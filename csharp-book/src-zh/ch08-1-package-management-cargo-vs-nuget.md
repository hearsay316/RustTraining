## 包管理：Cargo 和 NuGet 的对比 {#package-management-cargo-vs-nuget}

> **你将学到什么：** `Cargo.toml` 和 `.csproj` 比起来各自怎么写；版本说明符（version specifier），也就是“要哪个版本的包”的写法；`Cargo.lock` 是干什么的；怎样用特性开关（feature flags）做条件编译；还有常用的 Cargo 命令分别相当于哪条 NuGet/dotnet 命令。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **包管理**（package management）：管“用别人写好的包”这一整件事：包从哪里来，用哪个版本，怎样下载，怎样更新。替你做这些事的工具叫**包管理器**（package manager）。Rust 的包管理器是 Cargo，C# 的是 NuGet。
> - **包仓库**（package repository）：存放包的公共仓库，像一所图书馆，要用就去取（第 2 章讲过）。Cargo 的官方包仓库是 crates.io；NuGet 的官方包仓库网站叫 nuget.org。
> - **版本说明符**（version specifier）：写在依赖后面的那个版本号，比如 `"1.0"`。它说的不是“就要这一个版本”，而是“哪些版本都可以”。
> - **特性开关**（feature flags）和**条件编译**（conditional compilation）：一个包里可以单独打开或关掉的功能，叫特性；只把你打开的那部分代码编译进程序，叫条件编译。后面细讲。

### 怎样声明依赖

先打个比方。

> **💡 生活比喻**
> 第 2 章说过，Cargo 像一位**管家**：你把要买的东西写在**购物单**上，他照着单子去**超市**（crates.io）买。这一节先把 C# 和 Rust 的两张购物单摊开来，看看上面都能写什么。
>
> 购物单上通常有三类东西：从超市买的现成商品；不用买、直接拿自家做的东西来用的；还有只在试菜时才用得上的工具，正式做菜用不着。
>
> 对应到程序里：现成商品是从包仓库下载的**依赖**（dependency，第 8 章讲过：你的程序要用到的、别人写好的东西）；自家做的东西是“本地依赖”，按路径找到你自己电脑上的另一个项目；试菜用的工具是“开发依赖”，只在写测试、跑测试时才用。C# 的购物单是 `.csproj` 文件，Rust 的购物单是 `Cargo.toml` 文件。

#### C# 的 NuGet 依赖
```xml
<!-- MyApp.csproj -->
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <TargetFramework>net8.0</TargetFramework>
  </PropertyGroup>
  
  <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
  <PackageReference Include="Serilog" Version="3.0.1" />
  <PackageReference Include="Microsoft.AspNetCore.App" />
  
  <ProjectReference Include="../MyLibrary/MyLibrary.csproj" />
</Project>
```

这是一个 `.csproj` 文件，也就是 C# 的项目文件，用的是 XML 格式（一种用成对的尖括号标签来写信息的格式）。第一行注释写的是它的文件名 `MyApp.csproj`。代码块不能改，这里按项用中文说明：

- `<Project Sdk="Microsoft.NET.Sdk">`：最外层的标签，说明这是一个 .NET 项目。
- `<PropertyGroup>` 这一段是项目的设置。`<TargetFramework>net8.0</TargetFramework>` 的意思是：这个项目面向 .NET 8.0（TargetFramework 是“目标框架”，也就是做出来的程序要在哪个版本的 .NET 上运行）。
- 三行 `<PackageReference ... />` 是三个 NuGet 包（PackageReference 的意思是“包引用”）：`Newtonsoft.Json`，版本 `13.0.3`；`Serilog`，版本 `3.0.1`；还有 `Microsoft.AspNetCore.App`，这一行没有写版本号。
- 最后一行 `<ProjectReference Include="../MyLibrary/MyLibrary.csproj" />` 是“项目引用”（ProjectReference）。它引用的不是 NuGet 上的包，而是你自己电脑上的另一个项目：`../MyLibrary/MyLibrary.csproj` 是那个项目的项目文件的路径，`..` 表示上一级文件夹。

#### Rust 的 Cargo 依赖
```toml
# Cargo.toml
[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
serde_json = "1.0"               # From crates.io (like NuGet)
serde = { version = "1.0", features = ["derive"] }  # With features
log = "0.4"
tokio = { version = "1.0", features = ["full"] }

# Local dependencies (like ProjectReference)
my_library = { path = "../my_library" }

# Git dependencies
my_git_crate = { git = "https://github.com/user/repo" }

# Development dependencies (like test packages)
[dev-dependencies]
criterion = "0.5"               # Benchmarking
proptest = "1.0"               # Property testing
```

Rust 这边把同样的事写在 `Cargo.toml` 里，用的是 TOML 格式（一种“方括号小标题，下面一行写一项”的配置格式）。代码块里的注释是英文，这里用中文说一遍：

- 第一行注释是文件名。`[package]` 这一段是这个包自己的信息：名字叫 `my_app`，版本 `0.1.0`，用的是 Rust 语言的 2021 版（`edition = "2021"`）。
- `[dependencies]` 这一段列出要用到的依赖。前四行都是从 crates.io 下载的包，第一行后面的注释说的是“从 crates.io 来的，就像从 NuGet 来一样”：
    - `serde_json = "1.0"`：要用 `1.0` 系列的 `serde_json`。`serde` 是做序列化和反序列化的库（第 8 章讲过），`serde_json` 是它专门处理 JSON 的搭档。
    - `serde = { version = "1.0", features = ["derive"] }`：注释是“带特性”。大括号里除了版本，还写了要打开哪些特性。
    - `log = "0.4"`：记日志的库。
    - `tokio = { version = "1.0", features = ["full"] }`：异步运行时库（第 8 章讲过），`features = ["full"]` 的意思是把它的特性全部打开。
- 注释是“本地依赖（就像 ProjectReference）”的那一行：`my_library = { path = "../my_library" }`。`path` 指向你自己电脑上的一个文件夹，里面是你自己写的另一个 crate，和 C# 的项目引用是一回事。
- 注释是“Git 依赖”的那一行：`my_git_crate = { git = "https://github.com/user/repo" }`。`git` 后面是一个代码仓库的网址，Cargo 会直接去那里把代码下载下来当依赖，不去超市。
- 最后一段的注释是“开发依赖（就像测试用的包）”。`[dev-dependencies]` 这一段列的依赖，只有写测试、跑测试时才用得到：`criterion = "0.5"`，注释是“基准测试”；`proptest = "1.0"`，注释是“属性测试”。

> **📖 名词解释**
> - **声明**（declare）：写下来，明明白白地告诉大家。声明依赖，就是在项目文件里写清楚“我要用哪些包”。
> - **JSON**：一种通用的用文字写数据的格式，人和程序都容易读，比如 `{"id": 1, "name": "小明"}`。
> - **Git 和 GitHub**：Git 是一个记录代码改动历史的工具；GitHub 是一个存放代码的网站。写 `git = "…"` 的依赖，就是让管家不去超市，直接去某个代码仓库取货。
> - **基准测试**（benchmarking）：给代码计时，看它跑得有多快。
> - **属性测试**（property testing）：让工具自动编出很多很多组输入，替你反复检查“不管输入是什么，某条规矩都成立”。

### 版本管理

先打个比方。

> **💡 生活比喻**
> 购物单上写“要酱油”，一般不会写“就要某年某月某日生产的那一瓶”，而是写一个范围：“这个牌子的 1 系列，越新越好。”管家照着单子买回来以后，还会记一本**账**：这一次每样东西实际买的是哪一批，一五一十写下来。下次照着这本账再买一遍，买回来的东西一模一样。
>
> 对应到程序里：购物单上写的范围是版本说明符；管家的账本是**锁文件**（lock file），里面记的是精确的版本号，Rust 的叫 `Cargo.lock`，C# 的叫 `packages.lock.json`。照着账本买、每次都买得一样，叫作**可重现的构建**（reproducible builds）。

#### C# 里怎样写包的版本
```xml
<!-- Centralized package management (Directory.Packages.props) -->
<Project>
  <PropertyGroup>
    <ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>
  </PropertyGroup>
  
  <PackageVersion Include="Newtonsoft.Json" Version="13.0.3" />
  <PackageVersion Include="Serilog" Version="3.0.1" />
</Project>

<!-- packages.lock.json for reproducible builds -->
```

这是 C# 的“集中管理包版本”（Centralized package management）的写法，放在 `Directory.Packages.props` 文件里，第一行注释说的就是这件事。代码块不能改，这里用中文说明：

- `<ManagePackageVersionsCentrally>true</ManagePackageVersionsCentrally>`：把“集中管理包版本”这个开关打开（`true` 就是“是”）。打开以后，各个项目的 `.csproj` 文件里只写要用哪个包，不写版本号。
- 两行 `<PackageVersion ... />`：版本号统一写在这里，每个包只写一次。`Newtonsoft.Json` 用 `13.0.3`，`Serilog` 用 `3.0.1`。
- 最后一行注释的意思是：`packages.lock.json` 这个文件是用来做可重现的构建的。

#### Rust 的版本管理
```toml
# Cargo.toml - Semantic versioning
[dependencies]
serde = "1.0"        # Compatible with 1.x.x (>=1.0.0, <2.0.0)
log = "0.4.17"       # Compatible with 0.4.x (>=0.4.17, <0.5.0)
regex = "=1.5.4"     # Exact version
chrono = "^0.4"      # Caret requirements (default)
uuid = "~1.3.0"      # Tilde requirements (>=1.3.0, <1.4.0)

# Cargo.lock - Exact versions for reproducible builds (auto-generated)
[[package]]
name = "serde"
version = "1.0.163"
# ... exact dependency tree
```

Rust 的 `Cargo.toml` 用的是语义化版本（Semantic versioning），第一行注释说的就是这件事。其余的注释是英文，这里逐行说一遍：

- `serde = "1.0"`：和 1.x.x 系列兼容，也就是大于等于 `1.0.0`、小于 `2.0.0` 的版本都接受（`>=1.0.0, <2.0.0`）。第一位 `1` 不变，后两位随便。
- `log = "0.4.17"`：和 0.4.x 系列兼容（`>=0.4.17, <0.5.0`）。前两位 `0.4` 不变，只让最后一位变。
- `regex = "=1.5.4"`：精确版本。前面加一个等号，意思是要一模一样的 `1.5.4`，别的都不要。
- `chrono = "^0.4"`：插入符号写法（caret），这是默认的写法。`^` 就是键盘上的插入符号。前面什么都不写时（比如上面的 `"1.0"`），Cargo 就按 `^` 来理解。
- `uuid = "~1.3.0"`：波浪号写法（tilde），范围是 `>=1.3.0, <1.4.0`，比 `^` 的范围窄。

这个代码块的后半段是另一份文件。注释说：`Cargo.lock` 记下的是精确的版本，用来做可重现的构建，而且是自动生成的。`[[package]]` 开始记录一个包，这里记的是 `serde`，精确版本是 `1.0.163`。最后一条注释的意思是：后面还长得很，整棵依赖树的精确版本都会记下来。

> **📖 名词解释**
> - **语义化版本**（Semantic versioning）：版本号写成用点隔开的三段，比如 `1.0.163`，依次是主版本号、次版本号、修订号。规矩是：只修小毛病，就把第三段加 1；加了新东西、但和原来兼容，就把第二段加 1；改得不兼容了，就把第一段加 1。注释里的 `1.x.x` 是说“第一位是 1 就行，后两位随便”。
> - **依赖树**（dependency tree）：你的程序用到哪些包，这些包又用到哪些包，一层一层展开，像一棵倒过来的树。

### 包的来源（包源）

先打个比方。

> **💡 生活比喻**
> 管家默认去官方大超市买东西。可是有些配料是自家公司内部做的，外面买不到，只在公司内部的小卖部有。这时就得告诉管家：还有哪家店可以去；或者“这类东西别去超市了，改去小卖部买”。
>
> 对应到程序里：超市是官方包仓库，小卖部是公司自己搭的**包源**（package source，也叫“源”）。告诉管家的话，C# 写在 `nuget.config` 文件里，Cargo 写在 `.cargo/config.toml` 文件里。

#### C# 的包源
```xml
<!-- nuget.config -->
<configuration>
  <packageSources>
    <add key="nuget.org" value="https://api.nuget.org/v3/index.json" />
    <add key="MyCompanyFeed" value="https://pkgs.dev.azure.com/company/_packaging/feed/nuget/v3/index.json" />
  </packageSources>
</configuration>
```

这是 `nuget.config` 文件。第一行注释是文件名。`<packageSources>` 这一段列出可以去的包源，每行 `<add ... />` 添加一个：一个叫 `nuget.org`，地址是 `https://api.nuget.org/v3/index.json`，就是官方的大超市；另一个叫 `MyCompanyFeed`，地址在 `https://pkgs.dev.azure.com` 上，是这家公司自己内部的源。

#### Rust 的包源
```toml
# .cargo/config.toml
[source.crates-io]
replace-with = "my-awesome-registry"

[source.my-awesome-registry]
registry = "https://my-intranet:8080/index"

# Alternative registries
[registries]
my-registry = { index = "https://my-intranet:8080/index" }

# In Cargo.toml
[dependencies]
my_crate = { version = "1.0", registry = "my-registry" }
```

这是 Cargo 的配置文件 `.cargo/config.toml`。代码块里的注释是英文，这里用中文说一遍：

- `[source.crates-io]` 下面写着 `replace-with = "my-awesome-registry"`：本来该去 crates.io 买的东西，改成去名叫 `my-awesome-registry` 的源买（replace-with 就是“换成”）。
- `[source.my-awesome-registry]` 下面写着 `registry = "https://my-intranet:8080/index"`：这个源是一个注册表，它的目录在 `https://my-intranet:8080/index` 这个地址（`my-intranet` 的意思是“公司内部网络”）。
- 注释是“备用的注册表”。`[registries]` 这一段登记了一个叫 `my-registry` 的注册表，它的目录也在 `https://my-intranet:8080/index`。
- 最后一段的注释是“在 Cargo.toml 里”。这几行要写在 `Cargo.toml` 的 `[dependencies]` 下面：`my_crate = { version = "1.0", registry = "my-registry" }` 的意思是：`my_crate` 这个包不去 crates.io 拿，去 `my-registry` 这个注册表拿，版本要 `1.0` 系列。

> **📖 名词解释**
> - **注册表**（registry）：包仓库的正式叫法。它带一份目录（index，索引），上面登记着有哪些包、每个包有哪些版本。管家先查目录，再按目录去下载。

### 常用命令对照

| 要做的事 | C# 命令 | Rust 命令 |
|------|------------|-------------|
| 还原包（把要用的包下载下来） | `dotnet restore` | `cargo fetch` |
| 添加包 | `dotnet add package Newtonsoft.Json` | `cargo add serde_json` |
| 删除包 | `dotnet remove package Newtonsoft.Json` | `cargo remove serde_json` |
| 更新包 | `dotnet update` | `cargo update` |
| 列出包 | `dotnet list package` | `cargo tree` |
| 做安全审计 | `dotnet list package --vulnerable` | `cargo audit` |
| 清理构建产物（编译时生成的文件） | `dotnet clean` | `cargo clean` |

这张表把两边常做的事一对一对上。有三行值得多说一句：`cargo update` 按购物单上写的范围，把依赖换成范围内最新的版本，并把结果记进 `Cargo.lock`；`cargo tree` 列出来的不只是“用了哪些包”，而是整棵依赖树，谁用了谁一目了然；`cargo audit` 查的是 `Cargo.lock` 里有没有带着已知安全漏洞的包，它不是 Cargo 自带的，要另外安装。

### 特性开关：条件编译

先打个比方。

> **💡 生活比喻**
> 一道菜可以按客人的口味加料：点单时勾了“加辣”，厨房才放辣椒；没勾，就当没有这一步。菜谱是同一本，做出来的菜却不一样。
>
> 对应到程序里：菜谱是你的源代码；勾选框是**特性**（feature）；勾了才做的那几步，就是**条件编译**：编译器只把你勾中的代码编译进程序，没勾的当它不存在。

#### C# 的条件编译
```csharp
#if DEBUG
    Console.WriteLine("Debug mode");
#elif RELEASE
    Console.WriteLine("Release mode");
#endif

// 项目文件里的条件编译写法
<PropertyGroup Condition="'$(Configuration)'=='Debug'">
    <DefineConstants>DEBUG;TRACE</DefineConstants>
</PropertyGroup>
```

C# 这边用的是另一套办法：先定义一个**符号**，再用 `#if` 检查这个符号在不在。上面几行的意思是：如果定义了 `DEBUG`，就只编译第一行，打印 “Debug mode”（调试模式）；否则，如果定义了 `RELEASE`，就只编译第二行，打印 “Release mode”（发布模式）；`#endif` 表示这一段到此为止。

注释下面的三行是写在项目文件里的写法：`Condition` 是“条件”，`$(Configuration)` 是你当前选的构建配置（Debug 或 Release）。配置是 `Debug` 时，`<DefineConstants>DEBUG;TRACE</DefineConstants>` 就把 `DEBUG` 和 `TRACE` 这两个符号定义出来。

#### Rust 的特性开关
```toml
# Cargo.toml
[features]
default = ["json"]              # Default features
json = ["serde_json"]          # Feature that enables serde_json
xml = ["serde_xml"]            # Alternative serialization
advanced = ["json", "xml"]     # Composite feature

[dependencies]
serde_json = { version = "1.0", optional = true }
serde_xml = { version = "0.4", optional = true }
```

这是 `Cargo.toml` 里的 `[features]` 这一段，用来定义一个 crate 有哪些特性。代码块里的注释是英文，这里逐行说一遍：

- `default = ["json"]`：默认打开的特性。用这个 crate 的人什么都没指定时，就打开 `json`。
- `json = ["serde_json"]`：定义一个叫 `json` 的特性，打开它，就会带上 `serde_json` 这个依赖。
- `xml = ["serde_xml"]`：另一种序列化办法。打开 `xml`，就带上 `serde_xml`。
- `advanced = ["json", "xml"]`：组合特性，打开它等于同时打开 `json` 和 `xml`。

下面 `[dependencies]` 里的两行都写着 `optional = true`，意思是“可选的依赖”：`serde_json` 和 `serde_xml` 平时并不编译进来，只有打开需要它们的特性时，才被拉进来。

```rust
// 根据特性做条件编译
#[cfg(feature = "json")]
use serde_json;

#[cfg(feature = "xml")]
use serde_xml;

pub fn serialize_data(data: &MyStruct) -> String {
    #[cfg(feature = "json")]
    return serde_json::to_string(data).unwrap();
    
    #[cfg(feature = "xml")]
    return serde_xml::to_string(data).unwrap();
    
    #[cfg(not(any(feature = "json", feature = "xml")))]
    return "No serialization feature enabled".to_string();
}
```

这段 Rust 代码演示怎样按特性做条件编译。`#[cfg(feature = "json")]` 是一个**属性**（attribute，写在 `#[]` 里、贴在某行代码上的小标签）：它贴在哪一行上面，哪一行就只有在打开 `json` 特性时才被编译。所以，打开的是 `json`，就引入 `serde_json`，`serialize_data` 函数（接收一个 `MyStruct`，交回一段文字 `String`）用 `serde_json::to_string` 把数据打包成文字；打开的是 `xml`，就换成 `serde_xml`。要是两个都没开，`#[cfg(not(any(feature = "json", feature = "xml")))]` 这一行才被编译（`not(any(...))` 的意思是“两个都没打开”），函数直接交回一句话，说没有打开任何序列化特性。

### 使用外部 crate

#### C# 开发者常用的 crate

下面这张表是一张“换家当”的对照单：你在 C# 里常用的库，到了 Rust 换成哪个 crate。

| C# 库 | Rust crate | 用途 |
|------------|------------|---------|
| System.Text.Json / Newtonsoft.Json | `serde_json` | JSON 序列化 |
| HttpClient | `reqwest` | HTTP 客户端 |
| Entity Framework | `diesel` / `sqlx` | ORM / SQL 工具包 |
| NLog/Serilog | `log` + `env_logger` | 记日志 |
| xUnit/NUnit | 内置的 `#[test]` | 单元测试 |
| Moq | `mockall` | 造假替身（mocking） |
| Flurl | `url` | 处理网址（URL） |
| Polly | `tower` | 容错模式（resilience patterns） |

> **📖 名词解释**（上面这张表里的词）
> - **JSON 序列化**：把程序里的数据打包成 JSON 文字，叫序列化；把 JSON 文字拆包还原成数据，叫反序列化。C# 里做这件事的是 `System.Text.Json` 和 `Newtonsoft.Json`，Rust 里对应的是 `serde_json`。
> - **HTTP 客户端**（HTTP client）：程序里专门用来向网站发请求、取回回答的那一部分。HTTP 是程序和网站之间说话的规矩。C# 的是 `HttpClient`，Rust 常用的是 `reqwest`。
> - **ORM**（对象关系映射）：把数据库里的表和代码里的对象自动对应起来的工具，你操作对象，它替你去和数据库打交道。SQL 是和数据库打交道用的语言。Entity Framework 是 C# 的 ORM；Rust 这边，`diesel` 是 ORM，`sqlx` 是直接写 SQL 的工具包。
> - **记日志**（logging）：程序运行时，把“发生了什么事”一条条记下来，出了问题好查。NLog 和 Serilog 是 C# 的日志库；Rust 的 `log` 定下“怎样记”的规矩，`env_logger` 负责把日志真正写出来。
> - **单元测试**（unit testing）：一小块一小块地检查代码写得对不对。xUnit 和 NUnit 是 C# 的测试库。Rust 不用另装测试库：写上 `#[test]` 的函数就是测试，`cargo test` 会去跑它们。
> - **造假替身**（mocking）：测试时用一个自己做出来的“假货”顶替真的东西（比如假的数据库），只检查你关心的那一小块。Moq 和 `mockall` 都是做这件事的库。
> - **容错模式**（resilience patterns）：出了问题时让程序撑得住的办法，比如失败了自动重试、设置超时。Polly 和 `tower` 提供的就是这类工具。

#### 例子：HTTP 客户端从 C# 搬到 Rust

先打个比方。

> **💡 生活比喻**
> `ApiClient` 像一位跑腿的办事员。你给他一个编号，他去资料室（网站的服务器）取回这个人的资料，再把资料整理好交给你。资料在路上的样子，是一段按固定格式写好的文字；办事员照着格式把它读回来。
>
> 对应到程序里：办事员是 HTTP 客户端（C# 的 `HttpClient`，Rust 的 `reqwest`）；去资料室取资料是发请求；路上那段按格式写的文字是 JSON；把文字读回成资料，是反序列化。

```csharp
// C# 里 HttpClient 的用法
public class ApiClient
{
    private readonly HttpClient _httpClient;
    
    public async Task<User> GetUserAsync(int id)
    {
        var response = await _httpClient.GetAsync($"/users/{id}");
        var json = await response.Content.ReadAsStringAsync();
        return System.Text.Json.JsonSerializer.Deserialize<User>(json);
    }
}
```

上面是 C# 的写法。`ApiClient` 是一个类，里面存着一个 `HttpClient`（`_httpClient`）。它的 `GetUserAsync` 方法接收一个编号 `id`，做三件事：用 `GetAsync` 向 `/users/{id}` 这个地址发一个请求（`{id}` 会换成具体的编号）；把取回的回答读成一段文字 `json`；再用 `System.Text.Json.JsonSerializer.Deserialize<User>(json)` 把这段 JSON 文字拆包还原，交回一个 `User` 对象。`async` 和 `await` 的意思是：发请求、读回答都要等，等的时候不站在原地干等（第 0 章讲过）。

```rust
// Rust 里 reqwest 的用法
use reqwest;
use serde::Deserialize;

#[derive(Deserialize)]
struct User {
    id: u32,
    name: String,
}

struct ApiClient {
    client: reqwest::Client,
}

impl ApiClient {
    async fn get_user(&self, id: u32) -> Result<User, reqwest::Error> {
        let user = self.client
            .get(&format!("https://api.example.com/users/{}", id))
            .send()
            .await?
            .json::<User>()
            .await?;
        
        Ok(user)
    }
}
```

Rust 这边用 `reqwest` 做同样的事，一段一段对照着看：

- `use reqwest;` 和 `use serde::Deserialize;`：把要用的东西拿进来。
- `#[derive(Deserialize)]` 贴在 `struct User` 上，让 `User` 能被反序列化，也就是能从 JSON 文字拆包还原。`User` 有两个字段：`id` 是 `u32`（不带负号的 32 位整数），`name` 是一段文字。
- `ApiClient` 结构体里存着一个 `reqwest::Client`；`impl ApiClient { ... }` 里面写的是它的方法。
- `async fn get_user(&self, id: u32) -> Result<User, reqwest::Error>`：这是一个异步方法，借用自己（`&self`），收下一个编号，交回一个 `Result` 盒子：成功是 `User`，失败是 `reqwest::Error`，也就是 reqwest 自己的错误类型。
- `format!("https://api.example.com/users/{}", id)` 把编号填进网址里 `{}` 的位置；`.get(...)` 发出请求；`.send().await?` 把请求发出去，等回答，`?` 的意思是“出了错就把错误交回去，不再往下走”；`.json::<User>().await?` 把回答当成 JSON，还原成 `User`，`::<User>` 是在明说要还原成哪个类型。
- 最后 `Ok(user)` 把 `User` 装进成功的那一格，交回去。

***
