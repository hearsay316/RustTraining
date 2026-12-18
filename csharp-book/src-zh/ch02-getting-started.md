## 安装和准备工作 {#installation-and-setup}

> **你将学到什么：** 怎样安装 Rust、怎样设置你的 IDE；Cargo 构建系统和 MSBuild、NuGet 比起来有什么不同；你的第一个 Rust 程序，以及它和 C# 写法的对照；还有怎样读取命令行输入。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **IDE**（Integrated Development Environment，集成开发环境）：专门用来写代码的软件。写代码、运行程序、查错，都在它里面做。
> - **构建系统**（build system）：负责把一整个项目的代码变成能运行的程序的那套工具。C# 常用 MSBuild，Rust 用 Cargo。
> - **NuGet**：C# 的包仓库，大家把写好的包放在那里，要用就去取。
> - **命令行**（command line）：一种不用鼠标、只靠敲字来指挥电脑的窗口。你敲一行命令，按下回车，电脑就照着做。
> - **命令行输入**（command-line input）：程序从命令行拿到的信息，比如运行时你敲进去的字，或者跟在命令后面的参数。

### 安装 Rust
```bash
# Install Rust (works on Windows, macOS, Linux)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# On Windows, you can also download from: https://rustup.rs/
```

这个代码块里的注释是英文（这种代码块不能改），这里用中文说一遍。第一行注释的意思是：安装 Rust，Windows、macOS、Linux 上都能用。那条命令分成前后两半，中间的 `|` 表示“把前一半得到的东西交给后一半”：前一半用 `curl` 从 `https://sh.rustup.rs` 这个网址下载一个安装脚本，后一半的 `sh` 把下载到的脚本运行起来。最后一行注释的意思是：在 Windows 上，也可以直接去 `https://rustup.rs/` 下载。

> **📖 名词解释**
> - **`rustup`**：上面那条命令装的就是它。它是 Rust 的安装工具，安装 Rust、以后升级 Rust，都靠它。
> - **`curl`**：从网上下载文件的小工具。命令里跟着的几个选项是在提要求：只走加密的 HTTPS 连接（`--proto '=https'`、`--tlsv1.2`），不显示进度、但出了错要报告，而且一出错就直接算失败（`-sSf`）。
> - **脚本**（script）：把一连串命令写在一起存成的文件。运行它，就等于把这些命令依次执行一遍。
> - **终端**（terminal）：输入命令行的那个窗口。

### Rust 的工具和 C# 的工具对照

先打个比方。

> **💡 生活比喻**
> 整套厨具换了个牌子。名字都不一样了，可每一样都对得上号：旧的那套里有菜刀、炒锅、蒸锅，新的这套里也有，只是换了叫法。做饭的步骤一点没变：切菜、下锅、装盘。
>
> 对应到程序里：旧厨具是 C# 的工具，新厨具是 Rust 的工具；切菜、下锅、装盘，就是新建项目、编译、运行这几步。下面这张表就是“哪样对哪样”的对照单。

| C# 的工具 | Rust 里对应的东西 | 用途 |
|---------|----------------|---------|
| `dotnet new` | `cargo new` | 新建项目 |
| `dotnet build` | `cargo build` | 编译项目 |
| `dotnet run` | `cargo run` | 运行项目 |
| `dotnet test` | `cargo test` | 运行测试 |
| NuGet | Crates.io | 包仓库 |
| MSBuild | Cargo | 构建系统 |
| Visual Studio | VS Code + rust-analyzer | IDE |

### 设置 IDE
1. **VS Code**（推荐初学者用）
   - 安装 “rust-analyzer” 扩展
   - 安装 “CodeLLDB”，用来调试

2. **Visual Studio**（Windows 上用）
   - 安装支持 Rust 的扩展

3. **JetBrains RustRover**（一个完整的 IDE）
   - 用起来和 C# 用的 Rider 差不多

> **📖 名词解释**
> - **编译**（compile）：把人写的代码翻译成电脑能直接运行的指令。干这件事的程序叫编译器（compiler）。
> - **包仓库**（package repository）：大家把写好的包存放、登记在一起的地方，像一所图书馆。C# 的包仓库是 NuGet，Rust 的包仓库是 Crates.io。
> - **扩展**（extension）：也叫插件（plug-in），给软件添上新功能的小程序。
> - **`rust-analyzer`**：让编辑器“看懂”Rust 代码的工具。有了它，编辑器才能帮你补全代码、指出错误。
> - **调试**（debugging）：让程序一步一步地跑，边跑边看，找出错在哪里。`CodeLLDB` 就是给 VS Code 加上调试功能的扩展。
> - **JetBrains**：一家开发编程软件的公司。它给 C# 做的 IDE 叫 Rider，给 Rust 做的叫 RustRover。

***

## 你的第一个 Rust 程序 {#your-first-rust-program}

先打个比方。

> **💡 生活比喻**
> 一场演出总有个固定的开场：锣一响，就从这里往下演。程序也一样，有一个固定的起点，你一运行它，它就从这里开始跑。C# 的起点叫 `Main`，Rust 的起点叫 `main`，只是大小写不一样。
>
> 开场说的第一句台词是 “Hello, World!”。C# 用 `Console.WriteLine` 把它说出去，Rust 用 `println!`。`println!` 的名字后面跟着一个感叹号，因为它不是函数，而是一个**宏**：会写代码的代码，像一枚印章，编译之前替你盖出一模一样的一段代码。
>
> 对应到程序里：开场是程序的**入口**（entry point），也就是 `Main` 和 `main`；第一句台词是打印到屏幕上的那句话；印章是宏 `println!`。

### C# 版的 Hello World
```csharp
// 文件名：Program.cs
using System;

namespace HelloWorld
{
    class Program
    {
        static void Main(string[] args)
        {
            Console.WriteLine("Hello, World!");
        }
    }
}
```

### Rust 版的 Hello World
```rust
// 文件名：main.rs
fn main() {
    println!("Hello, World!");
}
```

### C# 程序员要留意的几个关键区别

先打个比方。

> **💡 生活比喻**
> 行末的分号，像一句话末尾的句号。写了句号，这句话就只是“做了一件事”，说完就完了。句号不写，这句话就成了这一段的“回答”：它算出来的值会被交出去，当作整个代码块的结果。

对照上面两个程序，下面五点最值得留意：

1. **不需要类**（class）：函数可以直接写在顶层（top level），也就是文件的最外层。C# 那边，`Main` 装在类 `Program` 里；Rust 这边，`main` 外面什么都不套。
2. **没有命名空间**（namespace）：改用模块（module）系统。C# 程序里 `namespace HelloWorld` 那一层，在 Rust 程序里没有。
3. **`println!` 是一个宏**（macro）：注意名字后面那个 `!`。
4. **分号很要紧**：一行末尾的分号省掉不写，这一行就不再是一条语句（statement），而变成了一个返回表达式（return expression）：它算出来的值会被当作函数的结果交出去。
5. **不用写返回类型**：`main` 返回的是 `()`，也就是单元类型（unit type）。

> **📖 名词解释**
> - **类**（class）：C# 里把相关的函数和数据装在一起的一种“容器”。
> - **函数**（function）：一小段有名字的代码。喊它的名字，它就从头到尾跑一遍。
> - **顶层**（top level）：文件的最外层，也就是没包在任何大括号里的位置。
> - **命名空间**（namespace）：C# 里给代码分组用的“文件夹”，上面的例子里叫 `HelloWorld`。
> - **模块**（module）：Rust 里给代码分组用的单位，作用和命名空间差不多。
> - **语句和表达式**（statement / expression）：表达式是能算出一个值的写法，比如 `1 + 2`；语句是“做一件事”的指令，不交出值来。行末的分号，就是把表达式变成语句的那个记号。
> - **返回类型**（return type）：一个函数交出来的结果属于哪种类型。
> - **单元类型**（unit type）：`()` 这种类型只有一个值，就是 `()` 自己，意思是“什么结果都不带”。`main` 返回 `()`，就是说它做完不用交出任何东西。

### 创建你的第一个项目
```bash
# Create new project (like 'dotnet new console')
cargo new hello_rust
cd hello_rust

# Project structure created:
# hello_rust/
# ├── Cargo.toml      (like .csproj file)
# └── src/
#     └── main.rs     (like Program.cs)

# Run the project (like 'dotnet run')
cargo run
```

这个代码块里的注释也是英文（代码块不能改），这里用中文说一遍：

- `cargo new hello_rust`：新建一个项目，相当于 C# 的 `dotnet new console`。
- `cd hello_rust`：进入刚刚建好的 `hello_rust` 文件夹。
- 中间几行注释画的是自动生成的项目结构：`hello_rust/` 文件夹里有一个 `Cargo.toml`（作用相当于 `.csproj` 文件）和一个 `src/` 文件夹；`src/` 里是 `main.rs`（作用相当于 `Program.cs`）。像树杈一样的线条，表示“里面有什么”。
- `cargo run`：运行这个项目，相当于 C# 的 `dotnet run`。

***

## Cargo 和 NuGet/MSBuild 的对比 {#cargo-vs-nugetmsbuild}

先打个比方。

> **💡 生活比喻**
> 做菜时，有些酱料不用自己熬，直接买现成的。要买什么，你写在一张**购物单**上，交给一位**管家**，他照着单子去**超市**买。酱料厂家自己要用的瓶子和盖子，也由他一并买回来，不用你操心。
>
> 对应到程序里：现成的酱料是**依赖**（dependency），也就是你的项目要用到的、别人写好的包；购物单是 `Cargo.toml`；管家是 Cargo；超市是 Crates.io。C# 那边也有同样的一套：购物单是 `.csproj` 文件，超市是 NuGet，负责构建的是 MSBuild。

### 项目配置

**C#**（`.csproj` 文件）
```xml
<Project Sdk="Microsoft.NET.Sdk">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net8.0</TargetFramework>
  </PropertyGroup>
  
  <PackageReference Include="Newtonsoft.Json" Version="13.0.3" />
  <PackageReference Include="Serilog" Version="3.0.1" />
</Project>
```

这是一个 `.csproj` 文件，用的是 XML 格式（一种用成对的尖括号标签来写信息的格式）。这个代码块不能改，这里按项用中文说明：

- `<Project Sdk="Microsoft.NET.Sdk">`：最外层的标签，说明这是一个 .NET 项目。
- `<PropertyGroup>` 这一段是项目的几项设置。`<OutputType>Exe</OutputType>` 说明做出来的是一个能直接运行的程序（Exe 就是“可执行程序”）；`<TargetFramework>net8.0</TargetFramework>` 说明这个项目面向的是 .NET 8.0。
- 两行 `<PackageReference ... />` 写的是项目引用的两个 NuGet 包：`Newtonsoft.Json`，版本 `13.0.3`；`Serilog`，版本 `3.0.1`。

**Rust**（`Cargo.toml` 文件）
```toml
[package]
name = "hello_rust"
version = "0.1.0"
edition = "2021"

[dependencies]
serde_json = "1.0"    # Like Newtonsoft.Json
log = "0.4"           # Like Serilog
```

Rust 这边把配置写在 `Cargo.toml` 里，用的是 TOML 格式（一种“方括号小标题，下面一行写一项”的配置格式）。代码块里的两行注释是英文，一起在这里用中文说明：

- `[package]` 这一段写的是这个包自己的信息：名字叫 `hello_rust`，版本是 `0.1.0`，用的是 Rust 语言的 2021 版（`edition = "2021"`，edition 的意思是“版本纪元”）。
- `[dependencies]` 这一段列出要用到的依赖包：`serde_json = "1.0"`（注释说它相当于 Newtonsoft.Json），`log = "0.4"`（注释说它相当于 Serilog）。

### 常用的 Cargo 命令
```bash
# Create new project
cargo new my_project
cargo new my_project --lib  # Create library project

# Build and run
cargo build          # Like 'dotnet build'
cargo run            # Like 'dotnet run'
cargo test           # Like 'dotnet test'

# Package management
cargo add serde      # Add dependency (like 'dotnet add package')
cargo update         # Update dependencies

# Release build
cargo build --release  # Optimized build
cargo run --release    # Run optimized version

# Documentation
cargo doc --open     # Generate and open docs
```

这个代码块里的注释也是英文，这里按组用中文说一遍：

- **新建项目**：`cargo new my_project` 新建一个叫 `my_project` 的项目；后面加上 `--lib`（library，“库”），建的就是库项目，也就是给别人拿去用的包，不是能直接运行的程序。
- **编译和运行**：`cargo build` 编译项目，相当于 `dotnet build`；`cargo run` 运行项目，相当于 `dotnet run`；`cargo test` 跑测试，相当于 `dotnet test`。
- **管理依赖包**：`cargo add serde` 添加一个依赖（这里加的是叫 `serde` 的包），相当于 `dotnet add package`；`cargo update` 更新依赖。
- **发布版构建**（release build）：`cargo build --release` 是做过优化的构建；`cargo run --release` 运行的是优化过的版本。
- **生成文档**：`cargo doc --open` 生成文档，并自动打开给你看。

### 工作区（Workspace）和解决方案（Solution）

先打个比方。

> **💡 生活比喻**
> 一个书包里装着几本分开的练习本。书包是“一整套”，练习本是里面的“一个个小本子”，各写各的内容，但一起背着走。
>
> 对应到程序里：书包是一个“大项目”，练习本是里面几个独立的小项目。C# 把这个书包叫解决方案（solution），Rust 把它叫工作区（workspace）。

**C# 的解决方案**（`.sln` 文件）
```text
MySolution/
├── MySolution.sln
├── WebApi/
│   └── WebApi.csproj
├── Business/
│   └── Business.csproj
└── Tests/
    └── Tests.csproj
```

这个代码块画的是 C# 解决方案的文件夹结构：`MySolution/` 文件夹里放着解决方案文件 `MySolution.sln`，还有三个项目文件夹，每个里面是一个项目文件：`WebApi/` 里有 `WebApi.csproj`，`Business/` 里有 `Business.csproj`，`Tests/` 里有 `Tests.csproj`。

**Rust 的工作区**（`Cargo.toml` 文件）
```toml
[workspace]
members = [
    "web_api",
    "business", 
    "tests"
]
```

Rust 的工作区写在 `Cargo.toml` 里：`[workspace]` 这一段的 `members`（“成员”）列表里列着三个成员：`web_api`、`business`、`tests`，正好对应上面解决方案里的三个项目。

***

## 读取输入和命令行参数 {#reading-input-and-cli-arguments}

每位 C# 程序员都熟悉 `Console.ReadLine()`。下面讲在 Rust 里怎样处理三样东西：用户的输入、环境变量、命令行参数。

### 控制台输入

先打个比方。

> **💡 生活比喻**
> 程序和用户一问一答，像在柜台办事。工作人员（程序）先问一句“你叫什么？”，然后停下来等；你（用户）敲一行字，按下回车，这就算回答了；工作人员再接着办，说一句“你好，某某”。
>
> 有时他要你填的是一个数字，你却可能填了别的。所以他得先验一验：验过了，是数字，就照着办；验不过，就告诉你“这不是一个有效的数字”。Rust 让他把“验一验”的结果装进一个叫 `Result` 的盒子里：成功是 `Ok`，失败是 `Err`，两种情况都得处理到。
>
> 对应到程序里：提问是 `Console.Write` 和 `print!`；停下来等回答是 `Console.ReadLine()` 和 `io::stdin().read_line`；验一验是 `int.TryParse` 和 `parse::<i32>()`；装结果的盒子是 `Result`。

```csharp
// C# —— 读取用户的输入
Console.Write("Enter your name: ");
string? name = Console.ReadLine();  // 在 .NET 6 及以后的版本里，返回的类型是 string?
Console.WriteLine($"Hello, {name}!");

// 解析输入（把文字变成数字）
Console.Write("Enter a number: ");
if (int.TryParse(Console.ReadLine(), out int number))
{
    Console.WriteLine($"You entered: {number}");
}
else
{
    Console.WriteLine("That's not a valid number.");
}
```

```rust
use std::io::{self, Write};

fn main() {
    // 读一行输入
    print!("Enter your name: ");
    io::stdout().flush().unwrap(); // 先 flush（冲刷）：因为 print! 不会自己 flush

    let mut name = String::new();
    io::stdin().read_line(&mut name).expect("Failed to read line");
    let name = name.trim(); // 去掉末尾的换行符
    println!("Hello, {name}!");

    // 解析输入（把文字变成数字）
    print!("Enter a number: ");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read");
    match input.trim().parse::<i32>() {
        Ok(number) => println!("You entered: {number}"),
        Err(_)     => println!("That's not a valid number."),
    }
}
```

> **📖 名词解释**
> - **控制台**（console）：那个黑底的文字窗口。程序往上面打印字（输出），你也可以往里面敲字（输入）。
> - **标准输入和标准输出**（stdin / stdout）：程序和命令行窗口之间的两条通道。stdin 是程序读你敲的字的地方，stdout 是程序往外打印字的地方。
> - **缓冲和冲刷**（buffer / flush）：程序要打印的字，通常先放进一个“等待区”（缓冲区），攒一攒再一起送到屏幕上。`flush()` 的意思就是“别攒了，现在就送出去”。`print!` 不会自己冲刷，所以问问题之前要先手动冲刷一下，不然问题可能还卡在等待区里，用户看不见。
> - **`String`**：Rust 里一段可以变长、变短的文字。
> - **`mut`**：mutable，“可变的”。`let mut name` 是说，变量 `name` 里的内容以后可以改。`read_line(&mut name)` 是把读到的字添进 `name` 里，所以要把它可变地借用（`&mut`）过去。
> - **`i32`**：一种整数类型，占 32 位。
> - **`Result`**：装着“一次操作是成功还是失败”的盒子。成功是 `Ok(值)`，里面放着结果；失败是 `Err(错误)`，里面放着出错的原因。
> - **`match`**：分情况处理，像一个多路开关。把盒子打开看一眼：是 `Ok` 就走这一支，是 `Err` 就走那一支。
> - **`unwrap()` 和 `expect(...)`**：打开 `Result` 盒子的两种简单写法。拿到 `Ok`，就取出里面的值接着往下走；拿到 `Err`，程序就当场停下来报错。`expect` 比 `unwrap` 多带一句说明，出错时一起打印出来。

### 命令行参数

先打个比方。

> **💡 生活比喻**
> 命令行参数，像你递给工作人员的一张便签，上面写着这次具体要办什么。便签的第一行是固定格式，写着程序自己的名字（`args[0]`）；从第二行起，才是你交代的事（`args[1..]`）。要是便签上什么都没交代，工作人员就没法办，只能告诉你正确的用法，然后停下来。
>
> 对应到程序里：工作人员是程序；便签是参数列表 `args`；“什么都没交代”是列表里的项数少于 2；停下来是 `std::process::exit(1)`。

```csharp
// C# —— 读取命令行参数
static void Main(string[] args)
{
    if (args.Length < 1)
    {
        Console.WriteLine("Usage: program <filename>");
        return;
    }
    string filename = args[0];
    Console.WriteLine($"Processing {filename}");
}
```

```rust
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    //  args[0] = 程序的名字（相当于 C# 里的程序集名称）
    //  args[1..] = 真正的参数

    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]); // eprintln! → 输出到 stderr（标准错误输出）
        std::process::exit(1);
    }
    let filename = &args[1];
    println!("Processing {filename}");
}
```

> **📖 名词解释**
> - **命令行参数**（command-line arguments）：运行程序时，跟在程序名后面一起敲进去的那些词，用来告诉程序“这次具体要做什么”。
> - **`Vec<String>`**：一个列表，里面每一项都是一段文字。`Vec` 是“向量”，就是能装很多项的列表；`env::args()` 把命令行参数一项一项吐出来，`collect()` 把它们全部收进一个列表里。
> - **程序集**（assembly）：C# 里编译好的一个程序单位，比如一个 `.exe` 或 `.dll` 文件，它有自己的名字。
> - **`eprintln!`**：和 `println!` 很像，区别是它把文字打到 stderr（标准错误输出）。这是一条专门用来报错的通道，不和正常的输出混在一起。
> - **`std::process::exit(1)`**：让程序立刻停下来，并告诉外面“这次运行出了问题”（括号里的 1 是返回码）。

容易踩的坑：在 C# 的 `Main` 里，`args[0]` 是用户给的第一个参数；在 Rust 里，`args[0]` 是程序自己的名字，用户给的第一个参数是 `args[1]`。所以 C# 那边检查的是 `args.Length < 1`，Rust 这边检查的是 `args.len() < 2`。

### 环境变量

先打个比方。

> **💡 生活比喻**
> 环境变量像启动程序时交给它的一张便签。便签上一行记一条：前面是名字，比如 `DATABASE_URL`，后面是对应的内容。程序想用哪一条，就按名字去查。
>
> 便签上的那一条可能根本没人写。所以 Rust 的 `env::var` 交回来的不是一段文字，更不是 null，而是一个 `Result` 盒子：查到了是 `Ok`，没查到是 `Err`。下面的例子在没查到时，就拿 `"localhost"` 来顶上。
>
> 对应到程序里：便签是环境变量；按名字查，在 Rust 里是 `env::var("DATABASE_URL")`，在 C# 里是 `Environment.GetEnvironmentVariable("DATABASE_URL")`。

```csharp
// C#
string dbUrl = Environment.GetEnvironmentVariable("DATABASE_URL") ?? "localhost";
```

```rust
use std::env;

let db_url = env::var("DATABASE_URL").unwrap_or_else(|_| "localhost".to_string());
// env::var 返回的是 Result<String, VarError>，没有 null！
```

“查不到就用 localhost”，两边的写法不一样：C# 用 `??`，意思是“如果是 null，就用后面的”；Rust 用 `unwrap_or_else(...)`，意思是“如果是 `Err`，就用后面那段代码算出来的值”。

### 用 `clap` 做正式的命令行程序

只要参数解析不只是最简单的那种，就该用 **`clap`** 这个 crate（包）。它在 Rust 里的地位，相当于 C# 的 `System.CommandLine`，或者 `CommandLineParser` 这类库。

先打个比方。

> **💡 生活比喻**
> 自己动手解析参数，像在门口一张一张地检查来宾递来的条子：格式对不对、该填的填了没有，规矩全得自己写。用 `clap`，像换成了网上填表：你只要列出“要问哪几个问题”，表单页面（解析参数）、检查填写（验证）、填表说明（帮助文字）都自动生成。
>
> 对应到程序里：“要问哪几个问题”是下面的 `Args` 结构体；自动生成靠的是 `#[derive(Parser)]`；填表说明是用 `--help` 打印出来的帮助信息。

```toml
# Cargo.toml
[dependencies]
clap = { version = "4", features = ["derive"] }
```

这段要写进 `Cargo.toml`：在 `[dependencies]` 下面加一行，表示要用 `clap`，版本是 4，并且打开它的 `derive` 功能（下面 `#[derive(Parser)]` 这种写法，靠的就是这个功能）。

```rust
use clap::Parser;

/// 一个简单的文件处理器 —— 这段文档注释会变成帮助文字
#[derive(Parser, Debug)]
#[command(name = "processor", version, about)]
struct Args {
    /// 要处理的输入文件
    #[arg(short, long)]
    input: String,

    /// 输出文件（默认输出到 stdout）
    #[arg(short, long)]
    output: Option<String>,

    /// 打开详细日志
    #[arg(short, long, default_value_t = false)]
    verbose: bool,

    /// 工作线程的数量
    #[arg(short = 'j', long, default_value_t = 4)]
    threads: usize,
}

fn main() {
    let args = Args::parse(); // 自动解析、自动验证，还会自动生成 --help

    if args.verbose {
        println!("Input:   {}", args.input);
        println!("Output:  {:?}", args.output);
        println!("Threads: {}", args.threads);
    }

    // 这里就可以用 args.input、args.output 等等了
}
```

> **📖 名词解释**
> - **CLI**（command-line interface，命令行界面）：在命令行里运行、靠敲字来打交道的程序。标题里说的“命令行程序”就是它。
> - **结构体**（struct）：把几样相关的数据打包在一起的一种类型。`Args` 这个结构体里，每个字段对应一个命令行选项。
> - **派生宏**（derive macro）：你在一个结构体上方写一行 `#[derive(...)]`，编译器就替你把指定的代码写出来。`#[derive(Parser)]` 是让 `clap` 自动生成“把命令行参数装进这个结构体”的代码。
> - **文档注释**（doc comment）：Rust 里用 `///` 开头的注释，写在某样东西的上方，说明它是做什么的。`clap` 会把 `Args` 和它的各个字段上的文档注释，拿去当帮助文字。
> - **`Option`**：盒子里可能有，也可能没有：有是 `Some`，没有是 `None`。`output: Option<String>` 的意思是，`--output` 这个参数可以不给。
> - **样板代码**（boilerplate）：每次都得照着抄一遍的固定格式的代码，本身没什么花样。
> - **类型安全**（type-safe）：类型是数据的种类，比如整数、文字。说一种写法“类型安全”，意思是类型对不对由编译器检查，不对就报错，不会等到程序跑起来才出乱子。

```bash
# Auto-generated help:
$ processor --help
A simple file processor

Usage: processor [OPTIONS] --input <INPUT>

Options:
  -i, --input <INPUT>      Input file to process
  -o, --output <OUTPUT>    Output file (defaults to stdout)
  -v, --verbose            Enable verbose logging
  -j, --threads <THREADS>  Number of worker threads [default: 4]
  -h, --help               Print help
  -V, --version            Print version
```

这个代码块展示的是 `clap` 自动生成的帮助信息（代码块不能改），这里用中文说一遍。第一行注释的意思是“自动生成的帮助”。`$ processor --help` 表示在命令行里输入 `processor --help`（`$` 是提示符，不用你输入）。程序打印出来的内容是：

- `A simple file processor`：一句简介，来自 `Args` 结构体上面那段文档注释。
- `Usage: processor [OPTIONS] --input <INPUT>`：用法。`--input <INPUT>` 没有套方括号，是必须给的；`[OPTIONS]` 套着方括号，是可有可无的。
- `Options:` 下面每行是一个选项，左边是短写法和长写法，右边是说明：
    - `-i, --input <INPUT>`：要处理的输入文件。
    - `-o, --output <OUTPUT>`：输出文件（默认是 stdout，也就是标准输出）。
    - `-v, --verbose`：打开详细日志（verbose logging，把运行时的细节尽量都记下来）。
    - `-j, --threads <THREADS>`：工作线程的数量，`[default: 4]` 表示不给的话默认是 4。
    - `-h, --help`：打印帮助。
    - `-V, --version`：打印版本号。

```csharp
// C# 里的等价写法，用的是 System.CommandLine（样板代码更多）：
var inputOption = new Option<string>("--input", "Input file") { IsRequired = true };
var verboseOption = new Option<bool>("--verbose", "Enable verbose logging");
var rootCommand = new RootCommand("A simple file processor");
rootCommand.AddOption(inputOption);
rootCommand.AddOption(verboseOption);
rootCommand.SetHandler((input, verbose) => { /* ... */ }, inputOption, verboseOption);
await rootCommand.InvokeAsync(args);
// clap 用 derive 宏的写法更简洁，也更类型安全
```

对比一下就能看出来：C# 这边要一个一个地新建选项，再一个一个地加到命令上，最后还要交给一个处理器；`clap` 这边只要把选项写成一个结构体，其余的事都交给 `Args::parse()`。

| C# | Rust | 说明 |
|----|------|-------|
| `Console.ReadLine()` | `io::stdin().read_line(&mut buf)` | 必须自己准备好缓冲区，返回 `Result` |
| `int.TryParse(s, out n)` | `s.parse::<i32>()` | 返回 `Result<i32, ParseIntError>` |
| `args[0]` | `env::args().nth(1)` | 在 Rust 里，`args[0]` 是程序的名字 |
| `Environment.GetEnvironmentVariable` | `env::var("KEY")` | 返回 `Result`，不是可空类型 |
| `System.CommandLine` | `clap` | 靠 derive 宏，自动生成帮助 |

> **📖 名词解释**
> - **缓冲区**（buffer）：一块事先准备好的空地，用来装读进来的数据。Rust 读输入时，要你先把这块空地准备好（`&mut buf`），再把读到的内容填进去。
> - **可空类型**（nullable type）：一种“可能是 null”的类型，比如 C# 里的 `string?`。null 表示“这里什么都没有”。
> - **`ParseIntError`**：把一段文字解析成整数、却失败了的时候，报告出来的那种错误类型。

***
