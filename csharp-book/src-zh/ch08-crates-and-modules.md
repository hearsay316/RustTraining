## 模块和 crate：代码是怎样组织起来的

> **你将学到什么：** Rust 的模块系统和 C# 的命名空间、程序集比起来是什么样的；`pub` / `pub(crate)` / `pub(super)` 这几种可见性；
> 按文件来组织模块的办法；还有 crate 是怎样对应到 .NET 的程序集的。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **模块（module）**：crate 里分出来的一块代码。一个 crate 太大，就拆成几块，每块管一件事，每一块就是一个模块。模块里面还可以再套小模块。
> - **crate**：Rust 里的一个“包”——一整个程序，或者一个库（别人写好、你可以拿来用的代码）。
> - **命名空间（namespace）**：C# 里给代码分门别类的“文件夹”。名字一样的类放在不同的命名空间里，就不会搞混。
> - **程序集（assembly）**：.NET 里编译出来的一个文件，通常是 `.dll` 或 `.exe`，里面装着编译好的代码，是 .NET 打包和复用的单位。.NET 是运行 C# 程序的那套基础环境。
> - **NuGet 包**：大家放到 NuGet 上、让别人下载来用的包。NuGet 是 C# 的包仓库，也就是存放包的地方，像一所图书馆。
> - **依赖（dependency）**：你的程序要用到的、别人写好的东西。“A 依赖 B”就是说 A 离不开 B，构建 A 的时候得先把 B 准备好。
> - **可见性（visibility）**：一样东西“谁能看见、谁能用”。**私有**（private）表示只有自己这一小块里能用；**公开**（public）表示别的地方也能用。

要想把代码组织好、把依赖管好，就必须弄懂 Rust 的模块系统。对 C# 程序员来说，这就好比要去弄懂命名空间、程序集和 NuGet 包。

### Rust 的模块对比 C# 的命名空间 {#rust-modules-vs-c-namespaces}

先打个比方。

> **💡 生活比喻**
> 把一个程序想成一家公司。C# 的命名空间，像贴在文件上的分类标签，比如“Models”、“Services”。标签只管帮你找东西，不负责锁门：只要东西本身是公开的，别的文件照样能拿来用，不管它贴的是哪个标签。Rust 的模块像公司里真正的部门：每个部门里的东西，默认只有本部门的代码能用；想让别的部门也用，得在它上面贴一张“公开”的牌子，这张牌子就是 `pub`。
>
> 还有一点：在 Rust 里，新建一个 `.rs` 文件还不算数。要在最外面那个文件（`lib.rs` 或 `main.rs`）里用 `mod` 写一行登记，它才成为公司的一个部门。
>
> 对应到程序里：标签是命名空间（`namespace`），部门是模块（用 `mod` 声明）；“公开”的牌子是 `pub`；从别的部门把东西拿过来用，是 `use`。

#### C# 用命名空间来组织代码
```csharp
// 文件：Models/User.cs
namespace MyApp.Models
{
    public class User
    {
        public string Name { get; set; }
        public int Age { get; set; }
    }
}

// 文件：Services/UserService.cs
using MyApp.Models;

namespace MyApp.Services
{
    public class UserService
    {
        public User CreateUser(string name, int age)
        {
            return new User { Name = name, Age = age };
        }
    }
}

// 文件：Program.cs
using MyApp.Models;
using MyApp.Services;

namespace MyApp
{
    class Program
    {
        static void Main(string[] args)
        {
            var service = new UserService();
            var user = service.CreateUser("Alice", 30);
        }
    }
}
```

这三个文件的做法是：每个文件用 `namespace` 说明自己贴的是哪个标签。`User.cs` 属于 `MyApp.Models`，`UserService.cs` 属于 `MyApp.Services`，`Program.cs` 属于最外层的 `MyApp`。想用别的标签下的类，就在文件开头写一行 `using`，把它引进来。所以 `UserService.cs` 能用 `User`，`Program.cs` 两样都能用。还有一处要留意：`CreateUser` 是写在 `UserService` 类里面的方法，要先 `new` 一个 `UserService` 对象，再通过这个对象去调用它。

#### Rust 用模块来组织代码
```rust
// 文件：src/models.rs
pub struct User {
    pub name: String,
    pub age: u32,
}

impl User {
    pub fn new(name: String, age: u32) -> User {
        User { name, age }
    }
}

// 文件：src/services.rs
use crate::models::User;

pub struct UserService;

impl UserService {
    pub fn create_user(name: String, age: u32) -> User {
        User::new(name, age)
    }
}

// 文件：src/lib.rs（或者 main.rs）
pub mod models;
pub mod services;

use models::User;
use services::UserService;

fn main() {
    let service = UserService;
    let user = UserService::create_user("Alice".to_string(), 30);
}
```

和 C# 那边一一对照，有几处写法不同：

- C# 用 `namespace MyApp.Models` 说明自己属于哪个标签；Rust 在 `lib.rs`（或者 `main.rs`）里写 `pub mod models;`，声明 `models` 是这个 crate 里的一个模块，而且它是公开的。`services` 同理。Rust 规定：新建一个 `.rs` 文件，还得像这样用 `mod` 写一行登记，编译器才会去读它。
- C# 的 `using MyApp.Models;`，对应 Rust 的 `use crate::models::User;`。`crate::` 的意思是“从 crate 根开始找”，`models::User` 读作“`models` 模块里的 `User`”。
- `pub struct User` 定义了一个公开的结构体（struct）。结构体是把几样相关的数据打包在一起的一种类型。`name` 和 `age` 是它的两个字段，前面的 `pub` 表示别的模块也能用它们。
- `impl User { ... }` 这一段里，写着属于 `User` 的函数。`User::new(name, age)` 是我们自己写的一个用来造出 `User` 的函数，作用相当于 C# 的 `new User { ... }`。
- 调用的写法也不一样。C# 要先 `new` 出对象，再调用方法；这里的 `create_user` 直接用类型名调用：`UserService::create_user(...)`。其中 `"Alice".to_string()` 是把一段文字变成 `String`，因为这个函数要求传进来的名字是 `String` 类型。

> **📖 名词解释**
> - **crate 根（crate root）**：整个 crate 最外面的那一层，也就是“从哪个文件开始看”。程序从 `main.rs` 开始，库从 `lib.rs` 开始。模块都从这里往下长。
> - **`::`（路径分隔符）**：`crate::models::User` 读作“从 crate 根进去，到 `models` 模块里，找 `User`”。它像文件夹路径里的斜杠，一级一级地告诉你东西在哪里。
> - **结构体（struct）和字段（field）**：结构体是自己定义的一种数据类型，字段是它里面的一个个格子。`User` 是结构体，`name` 和 `age` 是它的字段。
> - **`String`**：Rust 里一段可以变长、变短的文字。

### 模块的层级和可见性

先打个比方。

> **💡 生活比喻**
> 还是把 crate 想成一家公司。公司里有部门，部门里还可以再分小部门，一层套一层，这就是层级。每个部门抽屉里的东西，默认是部门内部用的。想放出去给人用，牌子有三种贴法：
>
> 1. 贴“公开”（`pub`）：在哪里都能用。
> 2. 贴“仅限公司内部”（`pub(crate)`）：本公司里哪个部门都能用，公司外面不行。
> 3. 贴“只给上一级部门”（`pub(super)`）：交给套着自己的那个部门，从它往下都能用，再往外就不行。
>
> 对应到程序里：公司是 crate；部门和小部门是模块，套在里面的叫子模块（child module），套着它的叫父模块（parent module），也就是前面说的“上一级模块”；三种牌子就是写在东西前面的 `pub`、`pub(crate)`、`pub(super)`。

```mermaid
graph TD
    Crate["crate（根）"] --> ModA["mod data"]
    Crate --> ModB["mod api"]
    ModA --> SubA1["pub struct Repo"]
    ModA --> SubA2["fn helper（私有）"]
    ModB --> SubB1["pub fn handle()"]
    ModB --> SubB2["pub(crate) fn internal()"]
    ModB --> SubB3["pub(super) fn parent_only()"]

    style SubA1 fill:#c8e6c9,color:#000
    style SubA2 fill:#ffcdd2,color:#000
    style SubB1 fill:#c8e6c9,color:#000
    style SubB2 fill:#fff9c4,color:#000
    style SubB3 fill:#fff9c4,color:#000
```

> 🟢 绿色 = 完全公开，在哪里都能用 &nbsp;|&nbsp; 🟡 黄色 = 可见范围受限 &nbsp;|&nbsp; 🔴 红色 = 私有

把图翻译成大白话：最上面的方框是 crate，也就是模块树的根，别的东西都从它这里往下长。箭头表示“里面有什么”：crate 里有 `data` 和 `api` 两个模块。`data` 模块里有一个公开的结构体 `Repo`（绿框，在哪里都能用），和一个私有的函数 `helper`（红框，只有 `data` 自己里面能用）。`api` 模块里有三个函数，正好是三种公开范围：`handle` 前面写的是 `pub`，完全公开（绿框）；`internal` 前面写的是 `pub(crate)`，只在本 crate 里公开（黄框）；`parent_only` 前面写的是 `pub(super)`，只对上一级模块公开（黄框）。

#### C# 的可见性修饰符
```csharp
namespace MyApp.Data
{
    // public（公开）—— 在哪里都能访问
    public class Repository
    {
        // private（私有）—— 只有这个类自己里面能用
        private string connectionString;
        
        // internal（内部）—— 只在这个程序集里面能用
        internal void Connect() { }
        
        // protected（受保护）—— 这个类和它的子类能用
        protected virtual void Initialize() { }
        
        // public（公开）—— 在哪里都能访问
        public void Save(object data) { }
    }
}
```

C# 用四个关键字来分档：`public`、`private`、`internal`、`protected`。每一档管到哪里，代码里的注释已经写了。其中 `internal` 这一档值得记住：它划的范围是“同一个程序集”，也就是同在一个 `.dll` 或 `.exe` 里面。下面看 Rust 的 `pub(crate)` 时，可以拿它来对照。

#### Rust 的可见性规则
```rust
// 在 Rust 里，一切默认都是私有的
mod data {
    struct Repository {  // 私有的结构体
        connection_string: String,  // 私有的字段
    }
    
    impl Repository {
        fn new() -> Repository {  // 私有的函数
            Repository {
                connection_string: "localhost".to_string(),
            }
        }
        
        pub fn connect(&self) {  // 公开的方法
            // 只有本模块和它里面的小模块能访问
        }
        
        pub(crate) fn initialize(&self) {  // 在整个 crate 里公开
            // 在这个 crate 的任何地方都能访问
        }
        
        pub(super) fn internal_method(&self) {  // 对上一级模块公开
            // 在上一级模块里能访问
        }
    }
    
    // 公开的结构体 —— 从模块外面也能访问
    pub struct PublicRepository {
        pub data: String,  // 公开的字段
        private_data: String,  // 私有的字段（没写 pub）
    }
}

pub use data::PublicRepository;  // 重新导出，让外面能用
```

这段代码里有四条规矩：

- **默认是私有的。** 不写 `pub` 的东西，只有本模块和它里面的小模块能用。所以 `Repository`、它的 `connection_string` 字段和 `new` 函数，都是模块 `data` 内部自己用的。
- **公开的范围可以往小了收。** `connect` 前面写 `pub`，是公开的；`initialize` 前面写 `pub(crate)`，只在本 crate 里能调用；`internal_method` 前面写 `pub(super)`，只有上一级模块里能调用。
- **结构体公开了，字段不会跟着公开。** `PublicRepository` 是 `pub` 的，模块外面能看见它。可它的 `private_data` 字段前面没写 `pub`，外面还是看不见。外面能用的，只有 `data` 这个字段。
- **`pub use` 是重新导出。** 最后一行 `pub use data::PublicRepository;` 把 `data` 模块里的 `PublicRepository` 再挂到外面一层来。这样外面的人不用写 `data::PublicRepository` 这么长的路径。

有一处容易看糊涂：`connect` 的函数体里有一行注释，说“只有本模块和它里面的小模块能访问”。这句话说的是上面第一条规矩，也就是不写 `pub` 的东西的范围。`connect` 自己前面写的是 `pub`，意思是“公开”，并不是只有模块内部才能访问。

> **📖 名词解释**
> - **修饰符（modifier）**：写在定义前面、用来改变定义性质的一个词。C# 的 `public`、`private`、`internal`、`protected`，Rust 的 `pub`，都是修饰符。所以标题里说的“可见性修饰符”，就是规定“谁能看见、谁能用”的那几个词。
> - **子模块（child module）和父模块（parent module）**：模块里面再套的小模块叫子模块，套着它的那个叫父模块，也就是前面说的“上一级模块”。
> - **重新导出（re-export）**：把模块里面的东西，在外面一层再挂个牌，让别人可以从外面这一层找到它。写法是 `pub use`。

### 模块的文件组织

先打个比方。

> **💡 生活比喻**
> Rust 要求部门和文件夹对得上：一个文件夹就是一个部门（模块），文件夹里的每个 `.rs` 文件是它的小部门（子模块）。每个文件夹里有一个 `mod.rs`，像贴在文件夹封面上的目录卡，写着“这个文件夹里还有哪几个小部门”。
>
> 对应到程序里：文件夹是模块；目录卡是 `mod.rs`；真正干活的代码，写在文件夹里其他的 `.rs` 文件中。

#### C# 项目的结构
```text
MyApp/
├── MyApp.csproj
├── Models/
│   ├── User.cs
│   └── Product.cs
├── Services/
│   ├── UserService.cs
│   └── ProductService.cs
├── Controllers/
│   └── ApiController.cs
└── Program.cs
```

这张图画的是 `MyApp` 项目的文件夹结构，要从上往下看。最上面的 `MyApp/` 文件夹里有项目文件 `MyApp.csproj`，有三个子文件夹 `Models/`、`Services/`、`Controllers/`，还有一个 `Program.cs`。像树杈一样的线条表示“里面有什么”：`Models/` 里是 `User.cs` 和 `Product.cs`；`Services/` 里是 `UserService.cs` 和 `ProductService.cs`；`Controllers/` 里是 `ApiController.cs`。

#### Rust 模块的文件结构
```text
my_app/
├── Cargo.toml
└── src/
    ├── main.rs (or lib.rs)
    ├── models/
    │   ├── mod.rs        // Module declaration
    │   ├── user.rs
    │   └── product.rs
    ├── services/
    │   ├── mod.rs        // Module declaration
    │   ├── user_service.rs
    │   └── product_service.rs
    └── controllers/
        ├── mod.rs
        └── api_controller.rs
```

Rust 这边的结构几乎一样，只是换了名字：`Cargo.toml` 对应 `MyApp.csproj`；`src/main.rs`（或者 `lib.rs`）对应 `Program.cs`；`.cs` 文件换成了 `.rs` 文件。多出来的是每个文件夹里的 `mod.rs`。这个代码块不能改，所以里面的注释还是英文：`// Module declaration` 的意思是“模块声明”。

还要注意一个区别：前面第一个 Rust 例子里，模块 `models` 的代码直接放在 `src/models.rs` 文件里；这里改成了放进 `src/models/` 文件夹，用文件夹里的 `mod.rs` 当这个模块的入口。两种写法都可以。

#### 声明模块的几种写法
```rust
// src/models/mod.rs
pub mod user;      // 声明 user.rs 是一个子模块
pub mod product;   // 声明 product.rs 是一个子模块

// 把常用的类型重新导出
pub use user::User;
pub use product::Product;

// src/main.rs
mod models;     // 声明 models/ 文件夹是一个模块
mod services;   // 声明 services/ 文件夹是一个模块

// 只导入特定的几样东西
use models::{User, Product};
use services::UserService;

// 或者把整个模块都导入
use models::user::*;  // 把 user 模块里所有公开的东西都导入
```

这个代码块里出现了五种写法：

- `pub mod user;` 和 `pub mod product;`（写在 `src/models/mod.rs` 里）：声明 `models` 下面还有 `user` 和 `product` 两个子模块，它们的代码在同一个文件夹里的 `user.rs` 和 `product.rs` 文件中。前面的 `pub` 表示这两个子模块也是公开的。
- `pub use user::User;` 和 `pub use product::Product;`：这是**重新导出（re-export）**。它把子模块里的 `User` 和 `Product` 挂到 `models` 这一层，这样外面的人写 `models::User` 就能找到，不用写全 `models::user::User`。
- `mod models;` 和 `mod services;`（写在 `src/main.rs` 里）：声明 `models/` 和 `services/` 两个文件夹是两个模块，它们各自的内容从文件夹里的 `mod.rs` 开始看。
- `use models::{User, Product};`：只把要用的东西拿进来，这里是 `User` 和 `Product`。大括号的意思是“一次写好几样”。正因为上一条重新导出了，这里才能写 `models::User`。`use services::UserService;` 也是只拿一样东西进来。
- `use models::user::*;`：`*` 是通配符，表示“全部”。它把 `user` 模块里所有公开的东西都拿进来。

***

## crate 和 .NET 程序集的对比 {#crates-vs-net-assemblies}

### 弄懂 crate

先打个比方。

> **💡 生活比喻**
> crate 这个英文词，本来的意思就是装货的大木箱。Rust 借它来打比方：编译器干活按“箱”算，一箱代码是一个整体，一起编译；把代码发给别人用，也按“箱”算，一箱一箱地发。C# 那边对应的东西叫程序集：编译器把许多 `.cs` 文件装配成一个成品，通常是一个 `.dll` 或 `.exe` 文件，给别人用时给的就是这个文件。
>
> 对应到程序里：一箱货是 crate；装配好的成品是程序集（assembly）。

在 Rust 里，**crate** 是编译和分发代码的基本单位，就像 .NET 里的**程序集**（assembly）一样。

#### C# 的程序集模型
```csharp
// MyLibrary.dll —— 编译出来的程序集
namespace MyLibrary
{
    public class Calculator
    {
        public int Add(int a, int b) => a + b;
    }
}

// MyApp.exe —— 可执行的程序集，它引用了 MyLibrary.dll
using MyLibrary;

class Program
{
    static void Main()
    {
        var calc = new Calculator();
        Console.WriteLine(calc.Add(2, 3));
    }
}
```

这里是两个程序集。`MyLibrary.dll` 是一个类库，里面有一个公开的类 `Calculator`，它的 `Add` 方法把两个整数加起来。`MyApp.exe` 是一个可执行的程序集，它引用了 `MyLibrary.dll`。所以它的文件开头写了 `using MyLibrary;`，在 `Main` 里就能直接用 `Calculator`：先 `new` 一个对象，再调用 `Add(2, 3)`，把结果打印出来。

#### Rust 的 crate 模型
```toml
# Cargo.toml for library crate
[package]
name = "my_calculator"
version = "0.1.0"
edition = "2021"

[lib]
name = "my_calculator"
```

```rust
// src/lib.rs —— 库 crate
pub struct Calculator;

impl Calculator {
    pub fn add(&self, a: i32, b: i32) -> i32 {
        a + b
    }
}
```

```toml
# Cargo.toml for binary crate that uses the library
[package]
name = "my_app"
version = "0.1.0"
edition = "2021"

[dependencies]
my_calculator = { path = "../my_calculator" }
```

```rust
// src/main.rs —— 二进制 crate
use my_calculator::Calculator;

fn main() {
    let calc = Calculator;
    println!("{}", calc.add(2, 3));
}
```

Rust 这边把同一个例子拆成了四个文件。两个 `Cargo.toml` 代码块不能改，里面的注释是英文，意思在这里说一遍：

- 第一个 `Cargo.toml`（注释：库 crate 的 `Cargo.toml`）属于库 crate。`[package]` 里写着它叫 `my_calculator`，版本是 `0.1.0`，用的是 2021 版。`[lib]` 这一段写着这个库的名字也叫 `my_calculator`。它对应 C# 的 `MyLibrary.dll`。
- `src/lib.rs` 是这个库的源代码，对应 `MyLibrary` 里的 `Calculator` 类：`add` 把两个 `i32` 整数加起来。
- 第二个 `Cargo.toml`（注释：使用这个库的二进制 crate 的 `Cargo.toml`）属于二进制 crate，也就是能运行的程序。`[dependencies]` 里的 `my_calculator = { path = "../my_calculator" }` 是在说：“我要用到 `my_calculator` 这个库，它在我上一级文件夹的 `my_calculator` 文件夹里。”这一行就相当于 C# 里对 `MyLibrary.dll` 的引用。
- `src/main.rs` 是程序的源代码，对应 `MyApp.exe`。`use my_calculator::Calculator;` 把库里的 `Calculator` 拿进来，`main` 里调用 `calc.add(2, 3)`，再把结果打印出来。

> **📖 名词解释**
> - **库 crate（library crate）**：做成“库”的 crate。它自己不运行，是写好给别人拿去用的代码，代码从 `src/lib.rs` 开始。
> - **二进制 crate（binary crate）**：做成“能直接运行的程序”的 crate，代码从 `src/main.rs` 开始，程序从 `main` 函数跑起。“二进制”指的是电脑能直接运行的机器码文件。
> - **`[package]` 和 `[dependencies]`**：`Cargo.toml` 里的两段。前一段写着这个包叫什么、是哪个版本；后一段写着它要用到哪些别的包。
> - **`path = "../my_calculator"`**：告诉 Cargo 这个依赖在哪里。`..` 表示上一级文件夹，所以它的意思是“上一级文件夹里的 `my_calculator` 文件夹”。
> - **`i32`**：一种整数类型，占 32 位，可以是负数。

### crate 类型对比

| C# 里的概念 | Rust 里对应的东西 | 用途 |
|------------|----------------|---------|
| 类库（.dll） | 库 crate（library crate） | 可以重复使用的代码 |
| 控制台程序（.exe） | 二进制 crate（binary crate） | 能直接运行的程序 |
| NuGet 包 | 发布出去的 crate（published crate） | 分发（distribution）的单位 |
| 程序集（.dll/.exe） | 编译好的 crate（compiled crate） | 编译的单位 |
| 解决方案（.sln） | 工作区（workspace） | 同时管理多个项目的组织方式 |

> **📖 名词解释**（上面这张表里的词）
> - **类库（class library）和控制台程序（console app）**：类库是 C# 里做成 `.dll` 的项目，自己不运行，是写给别人拿来用的；控制台程序是在命令行窗口里运行的程序，做成 `.exe` 文件。所以前者对应库 crate，后者对应二进制 crate。
> - **NuGet 包和发布出去的 crate**：两者都是上传到包仓库、让大家下载来用的包，Rust 的包仓库叫 Crates.io。说它们是“分发的单位”，意思是：别人拿到手时，拿到的就是这样一份。
> - **程序集和编译好的 crate**：两者都是“编译的单位”，也就是编译器一次打包出来的东西。C# 那边是一个 `.dll` 或 `.exe` 文件，Rust 那边是编译好的一个 crate。
> - **解决方案（solution）和工作区（workspace）**：把好几个项目放在一起管理的办法。C# 叫解决方案，文件是 `.sln`；Rust 叫工作区。下面细讲。

### 工作区对比解决方案

先打个比方。

> **💡 生活比喻**
> 一个书包里装着几本分开的练习本。书包是“一整套”，练习本是里面的一个个小本子，各写各的内容，但是一起背着走。C# 把这个书包叫解决方案（solution），Rust 把它叫工作区（workspace）。
>
> 这套东西还共用一张购物单：每本练习本都要用同一种笔，就在公共购物单上写一笔“笔：某某牌”。哪本练习本要用，只写一句“按公共购物单来”，不用各写各的牌子。
>
> 对应到程序里：书包是工作区；练习本是一个个 crate；公共购物单是 `[workspace.dependencies]`；“按公共购物单来”是 `workspace = true`。

#### C# 解决方案的结构
```xml
<!-- MySolution.sln structure -->
<Solution>
    <Project Include="WebApi/WebApi.csproj" />
    <Project Include="Business/Business.csproj" />
    <Project Include="DataAccess/DataAccess.csproj" />
    <Project Include="Tests/Tests.csproj" />
</Solution>
```

这段 XML 描述的是 `MySolution.sln` 这个解决方案文件的结构。这个代码块不能改，第一行注释的意思就是“`MySolution.sln` 的结构”。它列出了解决方案里的四个项目：`WebApi`、`Business`、`DataAccess`、`Tests`。每个项目各在自己的文件夹里，有一个 `.csproj` 项目文件。

#### Rust 工作区的结构
```toml
# Cargo.toml at workspace root
[workspace]
members = [
    "web_api",
    "business",
    "data_access",
    "tests"
]

[workspace.dependencies]
serde = "1.0"           # Shared dependency versions
tokio = "1.0"
```

```toml
# web_api/Cargo.toml
[package]
name = "web_api"
version = "0.1.0"
edition = "2021"

[dependencies]
business = { path = "../business" }
serde = { workspace = true }    # Use workspace version
tokio = { workspace = true }
```

这两个 `Cargo.toml` 代码块里的注释也是英文，意思在这里说一遍：

- 第一个是放在工作区最外层（根目录）的 `Cargo.toml`，注释说的是“工作区根目录的 `Cargo.toml`”。`[workspace]` 里的 `members` 是成员名单，列着四个成员：`web_api`、`business`、`data_access`、`tests`，正好对应上面解决方案的四个项目。`[workspace.dependencies]` 是整个工作区共用的依赖清单，注释说的是“共用的依赖版本”：`serde` 的版本写的是 `1.0`，`tokio` 写的是 `1.0`。
- 第二个是成员 `web_api` 自己的 `Cargo.toml`。它的 `[dependencies]` 里有三行。`business = { path = "../business" }` 表示要用到上一级文件夹里的 `business` 这个 crate。`serde = { workspace = true }` 和 `tokio = { workspace = true }` 后面注着“使用工作区的版本”，意思是：这两个依赖按工作区共用清单上写的版本来，这里不用再写一遍版本号。

> **📖 名词解释**
> - **`serde`**：Rust 里最常用的序列化库。序列化是把数据打包成文字或字节，方便保存和运输；反序列化是再拆包还原。
> - **`tokio`**：Rust 里常用的异步运行时，也就是负责催单的服务台，不停地推动异步任务往前走。

---

## 练习

<details>
<summary><strong>🏋️ 练习：设计一棵模块树</strong>（点击展开）</summary>

下面给定的是一个 C# 项目的布局，请设计出和它等价的 Rust 模块树：

```csharp
// C#
namespace MyApp.Services { public class AuthService { } }
namespace MyApp.Services { internal class TokenStore { } }
namespace MyApp.Models { public class User { } }
namespace MyApp.Models { public class Session { } }
```

要求：
1. `AuthService` 和两个模型类都必须是公开的
2. `TokenStore` 必须是 `services` 模块内部私有的
3. 既要给出文件的布局，**也要**给出 `lib.rs` 里的 `mod` / `pub` 声明

先看懂题目。**模块树**（module tree）说的是模块一层套一层的样子：最上面是 crate，往下是它的模块，再往下是模块里的小模块，像一棵倒过来的树。题目给的四个类分在两个命名空间里：`MyApp.Services` 里有 `AuthService` 和 `TokenStore`，`MyApp.Models` 里有 `User` 和 `Session`。

*提示*：回头看一眼前面的“Rust 模块的文件结构”和“声明模块的几种写法”。一个文件夹是一个模块，文件夹里的 `mod.rs` 写着它有哪些小模块。先自己动手写一写，再展开看答案。

<details>
<summary>🔑 参考答案</summary>

文件布局：

```
src/
├── lib.rs
├── services/
│   ├── mod.rs
│   ├── auth_service.rs
│   └── token_store.rs
└── models/
    ├── mod.rs
    ├── user.rs
    └── session.rs
```

```rust,ignore
// src/lib.rs
pub mod services;
pub mod models;

// src/services/mod.rs
mod token_store;          // 私有的 —— 有点像 C# 的 internal
pub mod auth_service;     // 公开的

// src/services/auth_service.rs
use super::token_store::TokenStore; // 在本模块里面可见

pub struct AuthService;

impl AuthService {
    pub fn login(&self) { /* 内部会用到 TokenStore */ }
}

// src/services/token_store.rs
pub(super) struct TokenStore; // 只有上一级（services）能看见

// src/models/mod.rs
pub mod user;
pub mod session;

// src/models/user.rs
pub struct User {
    pub name: String,
}

// src/models/session.rs
pub struct Session {
    pub user_id: u64,
}
```

答案是这样满足三条要求的：

1. **`AuthService` 和两个模型是公开的**：三个结构体前面都写了 `pub`。它们所在的模块也用 `pub mod` 声明了：`lib.rs` 里有 `pub mod services;` 和 `pub mod models;`，两个文件夹的 `mod.rs` 里又有 `pub mod auth_service;`、`pub mod user;` 和 `pub mod session;`。从外面找过来，一路上经过的模块都要是公开的，才找得到里面的东西。
2. **`TokenStore` 是 `services` 模块私有的**：`services/mod.rs` 里写的是 `mod token_store;`，前面没有 `pub`，所以 `token_store` 这个小模块只有 `services` 内部能看见。`TokenStore` 结构体前面写的是 `pub(super)`，意思是“只对上一级可见”。所以只有 `services` 这一层和它里面的小模块能用它。
3. **布局和声明都给出了**：文件布局是第一张图；`lib.rs` 里只有两行声明，`pub mod services;` 和 `pub mod models;`，其余的 `mod` 声明写在各文件夹的 `mod.rs` 里。

`auth_service.rs` 里的 `use super::token_store::TokenStore;` 也值得看一下：`super` 的意思是“上一级模块”，所以这一行是说“到上一级模块（`services`）里，找 `token_store` 模块，把 `TokenStore` 拿进来”。`AuthService` 的 `login` 函数内部会用到它。

> **📖 名词解释**
> - **`super`**：“上一级模块”的意思。`use super::...` 就是从上一级模块里拿东西。
> - **`&self`**：写在方法括号里的这个，表示要通过一个 `AuthService` 的值来调用它，而且只是借用这个值，不拿走。
> - **`u64`**：一种整数类型，占 64 位，不带负号。`Session` 的 `user_id` 字段用的就是它。

</details>
</details>

***
