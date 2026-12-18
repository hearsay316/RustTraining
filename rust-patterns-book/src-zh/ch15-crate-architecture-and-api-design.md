# 15. Crate 架构与 API 设计 🟡

> **你将学到：**
> - 模块按什么习惯摆放，以及“再导出”该怎么用
> - 一个精心打磨的 crate（包）的公共 API，要对照检查的设计清单
> - 让调用的人少写代码的参数写法：`impl Into`、`AsRef`、`Cow`
> - 用 `TryFrom` 和“已验证类型”来实践“解析，而非校验”
> - 特性开关（feature flags）、条件编译，以及工作区（workspace）怎么组织

## 模块布局约定：文件该怎么摆

先打个比方。

把一个 crate 想成一家小店。crate 就是一个“包”：一整个程序，或者一个库。店里有几间**后屋**，分别放着不同的东西。顾客能看到的只有**门口的柜台**：想买什么，在柜台前说一声就行，用不着自己钻进后屋去翻。

对应到程序里：

- 小店就是这个 crate。
- 后屋就是一个个**模块**（module）：把相关的代码归在一起的一小块。
- 门口的柜台叫 **crate 根**（crate root）。对一个库来说，它就是 `lib.rs` 这个文件。
- 顾客就是用你这个 crate 的人，也就是别人的代码。

下面是大家习惯用的目录布局。`├──`、`└──` 这些线画出“哪个文件夹里有哪些文件”：

```text
my_crate/
├── Cargo.toml
├── src/
│   ├── lib.rs          # Crate 根 — 再导出与公共 API
│   ├── config.rs       # 功能模块
│   ├── parser/         # 包含子模块的复杂模块
│   │   ├── mod.rs      # 或在父级使用 parser.rs（Rust 2018+）
│   │   ├── lexer.rs
│   │   └── ast.rs
│   ├── error.rs        # 错误类型
│   └── utils.rs        # 内部辅助函数（pub(crate)）
├── tests/
│   └── integration.rs  # 集成测试
├── benches/
│   └── perf.rs         # 基准测试
└── examples/
    └── basic.rs        # cargo run --example basic
```

> **📖 名词解释**
> - **子模块**：模块里面再分出来的小模块。`parser` 是一个模块，`parser/` 里的 `lexer`、`ast` 是它的子模块。
> - **`parser.rs`（Rust 2018+）**：Rust 2018 版以后，带子模块的模块可以不建 `mod.rs`，改成在上一级目录放一个同名的 `.rs` 文件。
> - **`Cargo.toml`**：这个 crate 的登记表，写着名字、版本和依赖（要用到的别的包）。
> - **`tests/`、`benches/`、`examples/`**：分别放集成测试（从外面像用户一样使用这个 crate 的测试）、基准测试（量代码跑得多快）和给用户看的小例子程序。

对照比喻：`utils.rs` 后面标着 `pub(crate)`，意思是这间后屋只给本店自己用。那柜台该怎么摆？看 `lib.rs`：

```rust
// lib.rs — 用“再导出”把公共 API 仔细摆好：
// → mod 声明：登记有哪些子模块（一间间后屋）。默认是私有的，
//   外面的人顺着模块的路径也进不去。
mod config;
mod error;
mod parser;
mod utils;

// 把用户需要的东西摆到“门口”（crate 根）：
// → pub use（再导出）：把子模块里的类型重新拿出来，放在 crate 根，
//   这样用户写 my_crate::Config 就行，不用写 my_crate::config::Config。
pub use config::Config;
pub use error::Error;
pub use parser::Parser;

// 公共类型都在 crate 根 — 用户这样写：
// use my_crate::Config;
// 而不是：use my_crate::config::Config;
```

对照比喻：`pub use config::Config;` 把 `Config` 这件东西**摆到了门口的柜台上**，这就是“再导出”。好处是用户只记一个短路径 `my_crate::Config`，不用知道它其实放在 `config` 这间后屋里。

> **📖 名词解释**
> - **`mod` 声明**：写 `mod config;`，就是在告诉 Rust“这里有一个叫 `config` 的子模块”。没加 `pub` 的模块默认是私有的，外面看不到。
> - **`pub use`（再导出，re-export）**：把子模块里的东西挂到另一个位置（这里是 crate 根）给大家用，多一个好找的入口。
> - **路径**：像 `my_crate::config::Config` 这样用 `::` 连起来的一串名字，说明东西放在哪一层。

**可见性修饰符**。“可见性”回答的是一个问题：这件东西，谁能看到、谁能用？修饰符就是写在类型、函数、模块前面的那几个词。接着用小店的比方，它规定的是“谁能进哪间屋”：

| 修饰符 | 对谁可见 |
|----------|-----------|
| `pub` | 所有人：本 crate 里的和外面的代码都能用 |
| `pub(crate)` | 仅本 crate：只有这个包里面的代码能用 |
| `pub(super)` | 父模块（上一层模块）里面的代码能用 |
| `pub(in path)` | 特定的祖先模块：只在 `path` 指的那个模块范围内能用 |
| （无） | 当前模块及其子模块，别处都不行 |

### 公共 API 设计清单：一条一条对照

API 是一个库对外开放的一批函数和类型，别人写程序时就是调用它们。**公共 API** 就是你的 crate 摆在柜台上、给外人用的那一面。想把它打磨好，下面 8 条要一条一条对照：

1. **接受引用，返回拥有的类型** — 例子：`fn process(input: &str) -> String`。别人只把数据借给你用；你交回去的，是一份归调用的人所有的东西。
2. **参数用 `impl Trait` 写** — `fn read(r: impl Read)` 和 `fn read<R: Read>(r: R)` 是一个意思，但前者的签名（函数名、参数、返回值组成的那一行）更简洁。
3. **返回 `Result`，不要 `panic!`** — 出了错就把错误交回去，让调用的人自己决定怎么处理。
4. **实现标准 trait** — `Debug`、`Display`、`Clone`、`Default`、`From`/`Into`。
5. **让不合法的状态根本写不出来** — 用类型状态（type state）和新类型模式（newtype）。
6. **配置很复杂时，用建造者模式（builder pattern）** — 如果有必须填的字段，就配合类型状态一起用。
7. **密封（seal）你不希望用户实现的 trait** — `pub trait Sealed: private::Sealed {}`
8. **给类型和函数标上 `#[must_use]`** — 防止别人把重要的返回值悄悄扔掉。标上以后，调用的人要是没接住返回值（比如重要的 `Result`、守卫（guard）或别的值），编译器会提醒他。凡是“忽略返回值几乎肯定是个 bug”的类型，都应该加上：
   ```rust
   #[must_use = "dropping the guard immediately releases the lock"]
   pub struct LockGuard<'a, T> { /* ... */ }

   #[must_use]
   pub fn validate(input: &str) -> Result<ValidInput, ValidationError> { /* ... */ }
   ```

> **📖 名词解释**
> - **借用 / 所有权**：每个值都有唯一的主人。借用是向主人借来用一用，东西还是主人的；归调用的人所有，就是他拿到了所有权。
> - **`impl Trait`（写在参数位置）**：一种简写，意思是“这个参数是什么类型都行，只要它实现了这份能力清单”。
> - **`Result`**：一个表示“成功或失败”的盒子：成功是 `Ok`，失败是 `Err`。
> - **panic**：程序发现自己出了错，当场停下并报错。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。标准 trait 是 Rust 自带的那些：`Debug`（变成给程序员排查问题用的文字）、`Display`（变成给大家看的文字）、`Clone`（复制出一份新的）、`Default`（有一个默认值）、`From` / `Into`（从别的类型变过来 / 变成别的类型）。
> - **类型状态（type state）**：把“现在走到哪一步”记在类型上，顺序不对就编译不过。
> - **新类型模式（newtype）**：把一个已有的类型另外包一层，变成一个全新的类型。
> - **建造者模式（builder pattern）**：像拼积木一样一项一项地配置，最后拼出一个完整的东西。
> - **守卫（guard）**：替你看住一样东西的小对象。比如锁的守卫：它在，锁就锁着；它被扔掉，锁就打开了。`#[must_use = "..."]` 引号里那句提示说的就是这个：“守卫一扔掉，锁马上就释放”。

第 7 条说的“密封”长什么样？先打个比方。

> **💡 生活比喻**
> 一个社团规定：想办一张“正式成员证”，申请表上必须盖社团的公章。可这枚公章锁在社团自己的保险柜里，外人拿不到。于是，谁都能凭这张证享受成员的待遇；但谁也没法在外面自己印一张证。
>
> 对应到程序里：公章就是私有模块里的 `Sealed` trait；保险柜就是私有模块 `private`；“办证”就是实现 `DatabaseDriver` 这个 trait。

```rust
// 密封 trait 模式 — 用户能用这个 trait，但不能自己实现它：
// → 密封模式（sealed trait）：用一个外人拿不到的 trait 当门锁，
//   结果只有本 crate 里的类型能实现它。这样对外 API 以后怎么演变，都由我们控制。
mod private {
    // → private::Sealed 是私有模块里的 trait：外面的人连它的名字都写不出来，
    //   更别说实现它。它就是这把门锁。
    pub trait Sealed {}
}

// → DatabaseDriver: private::Sealed 的意思是：想实现 DatabaseDriver，
//   就必须同时实现 Sealed。可 Sealed 在私有模块里，外面实现不了，
//   所以外面也没法实现 DatabaseDriver。
pub trait DatabaseDriver: private::Sealed {
    fn connect(&self, url: &str) -> Connection;
}

// 只有本 crate 里的类型才能实现 Sealed → 只有我们能实现 DatabaseDriver
pub struct PostgresDriver;
impl private::Sealed for PostgresDriver {}
impl DatabaseDriver for PostgresDriver {
    fn connect(&self, url: &str) -> Connection { /* ... */ }
}
```

对照比喻：成员证只有社团自己能发。所以对外的 API 以后怎么变，主动权都在你手里。

> **📖 名词解释**
> - **密封（seal）**：把一个 trait 封起来，让外面的人只能用、不能实现。
> - **私有模块**：外面看不到的模块。

> **`#[non_exhaustive]`（“没列全”）** — 给对外的枚举和结构体打上这个标记。以后你往里面加新的变体或字段，就不算破坏性变更。代价是：用你这个 crate 的下游 crate，在 `match` 里必须写一条兜底的通配分支（`_ =>`），而且不能用结构体字面量的写法来构造这个类型：
> ```rust
> #[non_exhaustive]
> pub enum DiagError {
>     Timeout,
>     HardwareFault,
>     // 以后在新版本里再加新的变体，不算语义版本意义上的破坏性变更。
> }
> ```

> **📖 名词解释**
> - **破坏性变更**：一处改动让别人的代码由好变坏：原来能编译，一升级就编译不过。
> - **下游 crate**：用到你这个 crate 的那些代码。
> - **变体（variant）**：枚举（“多选一”的盒子）里的一种情况。
> - **通配分支（`_ =>`）**：`match` 里兜底的那一条，前面的情况都没对上时就走它。
> - **结构体字面量**：把每个字段都写出来、直接造出一个结构体的写法，比如 `Point { x: 1, y: 2 }`。
> - **语义版本（Semantic Versioning）**：一种给软件版本编号的通行规矩，版本号写成“主版本号.次版本号.修订号”；有了破坏性变更，主版本号就要加一。

### 让参数写起来顺手（人体工程学）— `impl Into`、`AsRef`、`Cow`

**人体工程学**在这里指“用起来顺不顺手”。Rust 里最有影响力的 API 写法之一，就是让函数的参数接受**最通用的类型**。这样，调用的人就不用在每一次调用时都自己先转换一遍，比如反复写 `.to_string()`、`&*s` 或 `.as_ref()`。这是 Rust 版的“对交上来的东西，宽容一点”。

先打个比方。

> **💡 生活比喻**
> 你是课代表，要收全班的周记。怎么收，看你拿周记做什么：
>
> - **要收走，存进班级档案**：手写稿、打印稿都收，收到后统一整理成档案要的格式。大家不用先自己改成指定格式再交。
> - **只是检查写没写完**：不用收走。大家把周记摊开给你看一眼就行，看完还是各自的。
> - **要检查，偶尔还要帮着改**：大多数周记看原件就够了；只有真要改的那几篇，才复印一份，在复印件上改。
>
> 对应到程序里：收周记的人是你的函数；周记是传进来的数据；“摊开看一眼”是借用，东西还是调用的人的；“收走存档”是你拿到了所有权；“复印一份”是克隆（复制一份新的）。

下面三小节，就是这三种收法。

#### `impl Into<T>` — 任何能转换过来的类型都接受

这是比喻里“要收走存档”的收法。

```rust
// ❌ 有摩擦（用起来别扭）：每次调用，调用的人都得自己先转换一遍
fn connect(host: String, port: u16) -> Connection {
    // ...
}
connect("localhost".to_string(), 5432);  // 烦人的 .to_string()
connect(hostname.clone(), 5432);          // 手头本来就是 String，这次 clone（复制一份）完全多余

// ✅ 用起来顺手：只要能变成 String 的类型，都收
// → impl Into<String>：这个参数收任何“会变成 String”的类型，
//   也就是实现了 Into<String> 的类型。
//   Into 是 From 的镜像：一个类型只要实现了 From（“从……变过来”），
//   就自动有了 Into（“能变成……”）。
//   &str 能变成 String（靠 From<&str>）；String 也能变成 String（变成自己，原样交出去）。
fn connect(host: impl Into<String>, port: u16) -> Connection {
    let host = host.into();  // 进了门，在函数里只转换这一次
    // ...
}
connect("localhost", 5432);     // &str — 零摩擦
connect(hostname, 5432);        // String — 直接把所有权交过来（move），不用 clone
```

为什么可行？因为 Rust 的 `From`/`Into` 是一对成套的 trait，专门管“转换”。你在参数上写 `impl Into<T>`，意思就是告诉调用的人：“只要你知道怎么变成 `T`，交给我就行。”

对照比喻：`String` 像打印稿，直接交出去；`&str` 像手写稿，进门后转录成电子版，转换一次。两种人都不用先自己复印（`clone`）。

> **📖 名词解释**
> - **`String` / `&str`**：都是字符串（一段文字）。`String` 是自己拥有一份、可以修改的那种；`&str` 是借来看的那种。
> - **clone（克隆）/ move（移动）**：克隆是复制出一份新的，原来那份还在；移动是把东西整个交出去，自己不再拥有。

#### `AsRef<T>` — 借来看一看，不拿走

这是比喻里“只是摊开看一眼”的收法。`AsRef<T>` 相当于 `Into<T>` 的“只借不拿”版。当你只需要*读取*数据、不需要把数据收归己有时，就用它：

```rust
use std::path::Path;

// ❌ 逼着调用的人先把东西转换成 &Path
fn file_exists(path: &Path) -> bool {
    path.exists()
}
file_exists(Path::new("/tmp/test.txt"));  // 多此一举，很别扭

// ✅ 任何能“借出”一个 &Path 的类型都收
// → impl AsRef<Path>：这个参数收任何能通过 .as_ref() 借出一个 &Path 的类型。
//   str、String、Path、PathBuf 都会做这件事（都实现了 AsRef<Path>）。
//   和 Into 不一样：AsRef 只借着看，不把东西拿走归自己 —— 适合“只读”的场合。
fn file_exists(path: impl AsRef<Path>) -> bool {
    // → AsRef::as_ref：把手里的东西借成目标类型 &Path。
    path.as_ref().exists()
}
file_exists("/tmp/test.txt");                    // &str ✅
file_exists(String::from("/tmp/test.txt"));      // String ✅
file_exists(Path::new("/tmp/test.txt"));         // &Path ✅
file_exists(PathBuf::from("/tmp/test.txt"));     // PathBuf ✅

// 同样的写法也适合“像字符串”的参数：
fn log_message(msg: impl AsRef<str>) {
    println!("[LOG] {}", msg.as_ref());
}
log_message("hello");                    // &str ✅
log_message(String::from("hello"));      // String ✅
```

> **📖 名词解释**
> - **`Path` / `PathBuf`**：标准库里表示“文件路径”（文件在哪个文件夹里、叫什么名字）的两种类型。`Path` 是借来看的那种，`PathBuf` 是自己拥有一份的那种，关系就像 `str` 和 `String`。“只读”就是只看、不改。

#### `Cow<T>` — 写入时克隆（要改的时候才复制）

这是比喻里“偶尔要帮着改”的收法。

`Cow<'a, T>` 的全名是 Clone on Write，意思是**写入时克隆**：平时不复制，等真要改的时候才复制。它把“分配”这件事，推迟到确实需要修改的那一刻。它手里拿的东西有两种可能：要么是借来的 `&T`，要么是自己拥有的一份 `T::Owned`。大多数调用都不需要修改数据时，用它最合适：

```rust
// → std::borrow::Cow<'a, B>：一个“写入时克隆”（Clone-on-Write）的智能指针。
//   其实是个“二选一”的盒子：要么是 Cow::Borrowed（借来的 &'a B），
//   要么是 Cow::Owned（自己拥有的 <B as ToOwned>::Owned）。
//   B 必须实现 ToOwned（比如 str 拥有后的类型 Owned 就是 String）。
//   'a 是生命周期标记：借来的东西能活多久，跟它的主人绑在一起。
use std::borrow::Cow;

/// 把诊断消息整理成统一的格式 — 只有确实要修改内容时，才会分配内存。
// → 返回 Cow<'_, str>：调用的人拿到手后，可以靠 Deref 把它当 &str 用；
//   想修改的话，调用 into_owned() 或 to_mut()，这时才会克隆一次。
fn normalize_message(msg: &str) -> Cow<'_, str> {
    if msg.contains('\t') || msg.contains('\r') {
        // 必须分配新内存 — 因为我们要修改内容
        // → str::replace：返回一个全新的 String（已经分配了内存），再包进 Cow::Owned。
        Cow::Owned(msg.replace('\t', "    ").replace('\r', ""))
    } else {
        // 不分配 — 只是借用原来的数据
        // → Cow::Borrowed：零成本地借用原来的 &str，不做任何分配。
        Cow::Borrowed(msg)
    }
}

// 大多数消息不用分配内存就能通过：
let clean = normalize_message("All tests passed");          // Borrowed — 免费（没有分配）
let fixed = normalize_message("Error:\tfailed\r\n");        // Owned — 分配过了

// Cow<str> 实现了 Deref<Target=str>，所以用起来就像 &str：
// → 编译器会通过 Deref 自动“拆掉一层包装”，所以 clean/fixed 可以直接当 &str 用（打印、调用方法都行）。
println!("{}", clean);
println!("{}", fixed.to_uppercase());
```

对照比喻：不用改的消息，直接退回原件（`Cow::Borrowed`）；要改的，才复印一份，在复印件上改好再退回（`Cow::Owned`）。

> **📖 名词解释**
> - **分配（内存分配）**：在仓库（堆）里新申请一块地方放数据。要花功夫，所以能省就省。
> - **智能指针**：带额外管理功能的收纳盒。
> - **`ToOwned`**：一份能力清单，规定“怎样从一件借来的东西，造出一份自己的”。
> - **生命周期标记（`'a`、`'_`）**：给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。`'a` 绑着借来的来源；`'_` 不起名字，意思是“和传进来的参数一样长”。
> - **`Deref`**：一份能力清单，意思是“可以透过我这层包装，直接用里面的东西”。编译器会自动替你做这一步，叫自动解引用。

#### 快速参考：到底该用哪个

拿不准的时候，先问自己一句：函数里需不需要把这份数据**收归己有**？下面这张图从第一行的问题开始，顺着“是”和“否”往下走：

```text
你需要函数内部数据的所有权吗？
├── 是 → impl Into<T>
│        "给我任何能变成 T 的东西"
└── 否  → 你只需要读取它吗？
     ├── 是 → impl AsRef<T> 或 &T
     │        "给我任何能借用为 &T 的东西"
     └── 也许（有时可能需要修改？）
          └── Cow<'_, T>
              "尽可能借用，只在必须时才克隆"
```

整理成一张表。“分配”一栏的意思：从是一次也不分配，转换时是只在转换那一下分配，仅修改时是只有改数据时才分配。

| 模式 | 所有权 | 分配 | 何时使用 |
|---------|-----------|------------|-------------|
| `&str` | 借用 | 从不 | 简单的字符串参数 |
| `impl AsRef<str>` | 借用 | 从不 | `String`、`&str` 等都接受 — 只读 |
| `impl Into<String>` | 拥有 | 转换时 | `&str`、`String` 都接受 — 函数要把数据存下来、归自己所有 |
| `Cow<'_, str>` | 二者皆可 | 仅修改时 | 处理时通常不用修改数据 |
| `&[u8]` / `impl AsRef<[u8]>` | 借用 | 从不 | 面向字节的 API |

> **`Borrow<T>` 和 `AsRef<T>` 有什么不一样**：两个都能交出一个 `&T`。区别在于，`Borrow<T>` 多保证了一件事：拿“原来的形式”和“借来的形式”分别去判断相等（`Eq`）、比较大小（`Ord`）、算哈希值（`Hash`），结果必须**一致**。这正是 `HashMap<String, V>::get()` 的参数写成 `&Q where String: Borrow<Q>`、而不用 `AsRef` 的原因：查找时要比对钥匙，两种形式比出来的结果不一样，就会找不到。所以，借来的东西要当“查找键”用时，用 `Borrow`；只是想要一个“给我一个引用”的普通参数，用 `AsRef`。

> **📖 名词解释**
> - **`HashMap`**：一种“按键查值”的表，像按学号查姓名的花名册。“键”就是查找时用的那个名字。
> - **`Eq` / `Ord` / `Hash`**：三份能力清单，分别是判断相等、比较大小、算出一个用来定位的短数字（哈希值）。
> - **`&Q where String: Borrow<Q>`**：读法是“参数是一个指向 `Q` 的引用，条件是 `String` 必须能借出一个 `Q`”。
> - **字节（byte，类型写成 `u8`）**：电脑存放数据的小格子，每格放一个 0 到 255 之间的整数。`[u8]` 是一串这样的格子。

#### 把几种转换组合进一个 API

把上面几种写法放进同一个 API 里，看看它们怎么配合：

```rust
/// 一个设计得不错的诊断 API：参数都用了“用起来顺手”的写法：
pub struct DiagRunner {
    // → 里面的字段存的是“自己拥有”的类型（String、PathBuf）：要存下来，就得自己拿着所有权。
    name: String,
    config_path: PathBuf,
    results: HashMap<String, TestResult>,
}

impl DiagRunner {
    /// name 可以传任何“像字符串”的类型，config 可以传任何“像路径”的类型。
    // → 构造函数用 impl Into 收参数，再在函数里用 .into() 转换成“自己拥有”的类型存起来。
    pub fn new(
        name: impl Into<String>,
        config_path: impl Into<PathBuf>,
    ) -> Self {
        DiagRunner {
            name: name.into(),
            config_path: config_path.into(),
        }
    }

    /// 只是查一查（只读）的时候，接受任何实现了 AsRef<str> 的类型。
    // → 查询方法用 impl AsRef<str> 把“钥匙”借过来看一眼，不拿走所有权。
    //   HashMap::get 的键参数类型是 &Q where K: Borrow<Q>，所以借出一个 &str 就够了。
    pub fn get_result(&self, test_name: impl AsRef<str>) -> Option<&TestResult> {
        self.results.get(test_name.as_ref())
    }
}

// 下面三种写法都能直接用，调用的人一点多余功夫都不用做（零摩擦）：
let runner = DiagRunner::new("GPU Diag", "/etc/diag_tool/config.json");
let runner = DiagRunner::new(format!("Diag-{}", node_id), config_path);
let runner = DiagRunner::new(name_string, path_buf);
```

对照比喻：`new` 要把名字和路径**收走存档**，所以用 `impl Into`；`get_result` 只是**翻一下记录**，所以用 `impl AsRef<str>`。

***

## 案例研究：设计公共 Crate API — 改造前后

下面是一个真实的例子：一个“参数全是字符串”的内部 API，怎样改造成用起来顺手、又类型安全的公共 API。例子是一个用来解析配置文件的 crate。

先打个比方。

> **💡 生活比喻**
> 社团发了一张报名表，每一栏都是空白方框，随便你填。“年级”一栏，有人写“初一”，有人写“7 年级”，有人写“Grade 7”；“是否住校”一栏，有人写“是”，有人打勾，有人干脆空着。填错的、看不懂的，只能等到用的时候才发现。
>
> 后来表格改了：“年级”变成只能三选一的勾选框，“是否住校”只能二选一。填错的表，在交表那一刻就被退回。
>
> 对应到程序里：报名表上的空白方框，是 `&str` 这种“什么字符串都能传”的参数；勾选框和二选一，是枚举和专门的类型（`Format`、`Strictness`、`&Path`）；交表时检查的老师，就是编译器。老师查表发生在**编译期**（做饭前看菜谱：程序还没跑，编译器在检查）；旧表格那种“用到时才发现”，发生在**运行时**（真正开火炒菜：程序正在跑）。

**改造前**（参数全是字符串，容易用错）：

```rust
// ❌ 所有参数都是字符串 — 编译器在编译期什么也查不出来
pub fn parse_config(path: &str, format: &str, strict: bool) -> Result<Config, String> {
    // 什么格式才算合法？"json"？"JSON"？"Json"？
    // path 是文件路径，还是网址（URL）？
    // "strict"（严格）到底是什么意思？
    // → todo!()：一个占位记号，表示“这里还没写”。程序运行到这儿会 panic；编译期不报错。
    todo!()
}
```

对照比喻：三个参数就是三个空白方框，该怎么填全靠大家心照不宣。

**改造后**（类型安全，自文档化，也就是一看名字就懂）：

```rust
use std::path::Path;

/// 这个 crate 支持的配置文件格式。
// → #[non_exhaustive]（“没列全”）：给枚举打上这个标记，以后再加新的变体也不算破坏性变更；
//   代价是：下游 crate 写 match 时必须带一条通配分支 _ =>，也不能用字面量的写法来构造它。
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]  // 以后添加新格式，不会弄坏下游 crate 的代码
pub enum Format {
    Json,
    Toml,
    Yaml,
}

/// 控制解析时有多严格。
// → #[derive(Default)] + #[default]：让这个枚举有一个默认值（Default trait 规定的那个值）。
#[derive(Debug, Clone, Copy, Default)]
pub enum Strictness {
    /// 遇到不认识的字段就报错（这个库默认这样做）
    // → #[default]：指定这一个变体就是“默认值”。
    #[default]
    Strict,
    /// 遇到不认识的字段就跳过（想让程序“前向兼容”时有用）
    Lenient,
}

pub fn parse_config(
    path: &Path,          // 类型把关：传进来的必须是文件系统里的路径
    format: Format,       // 是枚举：不可能传进一个无效的格式
    strictness: Strictness,  // 用有名字的选项，而不是一个光秃秃的 bool
) -> Result<Config, ConfigError> {
    todo!()
}
```

对照比喻：格式栏变成了只有三个选项的勾选框（`Format`）；严格程度变成了有名字的二选一（`Strictness`）；路径栏只收专门的路径类型（`&Path`）。填错了，交表那一刻，也就是编译期，就被退回来。

> **📖 名词解释**
> - **类型安全**：该是什么类型就是什么类型。类型对不上，编译器会拦住，不让程序编译通过。
> - **自文档化**：一看类型和名字，就知道该怎么用，不用另外翻文档。
> - **`#[derive(...)]`**：让编译器自动帮你实现括号里列的那几份能力清单。
> - **`todo!()`**：一个占位记号，意思是“这里还没写”。程序运行到它就会 panic；编译期不报错。
> - **前向兼容**：旧程序遇到新版本才有的东西（比如没见过的配置项），也不会出问题。

**改进了什么**：

| 方面 | 改造前 | 改造后 |
|--------|--------|-------|
| 格式校验 | 等程序跑起来再比较字符串（运行时） | 编译期就由枚举把关 |
| 路径类型 | 光秃秃的 `&str`（什么字符串都能传） | `&Path`（专门表示文件系统路径） |
| 严格度 | 让人猜不透的 `bool` | 一看名字就懂的枚举 |
| 错误类型 | `String`（只是一段文字，看不出结构） | `ConfigError`（有明确的结构） |
| 可扩展性 | 一改就是破坏性变更 | 加了 `#[non_exhaustive]`，可以放心扩展 |

> **经验法则**：如果你发现自己在对一个字符串的值写 `match`，就考虑把这个参数换成枚举。如果某个参数是个布尔值（`bool`，只有“真”“假”两种取值），光看调用它的那一行，根本看不出它什么意思，就换成有两个变体的枚举来代替。

***

### 解析而非校验 —— 用 `TryFrom` 得到“已验证类型”

这一节讲一条原则，叫 **“解析，而非校验”**（英文：parse, don't validate）。它的意思是：**不要检查完数据，还接着把没检查过的原始数据传来传去 —— 而是把数据解析成一种类型，这种类型只有在数据有效时才造得出来。** 在 Rust 里，实现这条原则的标准工具是 `TryFrom` trait。

> **📖 名词解释**
> - **校验（validate）**：检查数据合不合格，不合格就报错。
> - **解析（parse）**：不只是检查，还把原始数据“翻译”成程序里更好用的形式，比如把文字 `"8080"` 变成数字 `8080`。
> - **已验证类型**：一种只有数据合格时才造得出来的类型。手里有这种类型的一个值，就等于拿着一张“检查过了”的证明。
> - **`TryFrom`**：Rust 自带的一个 trait（能力清单），意思是“试着变成我”：**尝试**把别的类型的值变成这种类型，而且**可能失败**。前面讲过的 `From` 是“一定能变”，`TryFrom` 是“试着变，变不了就报错”。
> - **`Result` / `Ok` / `Err`**：装着“一次操作结果”的盒子，成功是 `Ok(值)`，失败是 `Err(错误)`。
> - **`?`**：写在可能失败的表达式后面。成功了就把 `Ok` 里的值取出来接着往下走；失败了就把错误交给上一层，本函数到此结束。
> - **端口（port）**：电脑上每个联网程序分到的“门牌号”，范围是 1–65535。TCP 是上网传数据常用的协议（大家约好的规矩）。

> **💡 生活比喻**
> 去看演唱会。**只校验**的做法是：检票员看一眼你的票，点点头，把票还给你，让你进去。可进了场，每到一处看台，工作人员还得把票重新查一遍。为什么？因为“手里拿着票”不等于“检过票”——有人可能没走检票口，自己画了一张就混进来了。
>
> **解析**的做法是：检票员查完票，把票收走，给你换一个**手环**。手环只有检票通过才发。之后每处看台只看一件事：有没有手环。
>
> 对应到程序里：票是原始数据；检票口是**边界（boundary）**，也就是数据进入你程序的那道“门口”；检票是 `TryFrom` 里写的检查；手环是“已验证类型”的值（比如下面的 `Port`）；看台入口是把参数写成 `Port` 的那些函数。查手环的不是工作人员，而是编译器——程序还没跑，它就把“没手环想进去”的代码拦下来了。

#### 问题：检查了，却没人强制

先看“只查票、不换手环”是什么样子：

```rust
// ❌ 反面例子：先检查、再使用。检查完之后，没有任何东西能拦住别人继续用不合格的值
//   process_port 的参数 port 只是一个普通的数字（u16），谁都能往里传
fn process_port(port: u16) {
    if port == 0 || port > 65535 {
        panic!("Invalid port");           // 这里确实查过了，可是……
    }
    start_server(port);                    // 要是有人绕开检查，直接调用 start_server(0) 呢？
}

// ❌ 反面例子：email 只是一个 String（一串文字），什么乱七八糟的内容都能传进来
fn send_email(to: String, body: String) {
    // to 真的是一个有效的邮箱地址吗？不知道。
    // 有人可能传入 "not-an-email"（根本不是邮箱），而我们要等到 SMTP 服务器（真正负责发邮件的那一方）才发现。
}
```

两个函数的毛病一样：检查全靠大家自觉，票还在每个人手里。想让检查有强制力，就得换一种做法：检查通过，才发“手环”。

#### 解决办法：用 `TryFrom` 解析成已验证的新类型

办法是把“检查”和“发手环”合成一步：检查通过，才交出一个 `Port`。`Port` 用的就是前面讲过的**新类型模式（newtype）**：新建一个结构体，把原始的 `u16` 包在里面。

```rust
use std::convert::TryFrom;
use std::fmt;

/// 一个已验证的 TCP 端口号（1–65535）。
/// 只要你手里有一个 `Port`，它就保证是有效的。
// → 新类型模式（newtype）：struct Port(u16) 把原始的数字类型包了一层。
//   里面的 u16 字段是私有的，外面碰不到，所以没法直接造出一个 Port，
//   只能走 TryFrom 这扇门 —— 这样“造出来就是有效的”就有了保证。
//   它是“解析，而非校验”最核心的落脚点（就是比喻里的手环）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Port(u16);

// → TryFrom<T> 的意思是“试着从 T 这种类型变过来”，而且可能失败。
//   type Error = PortError 是在说明（这种写法叫关联类型）：失败时，错误用 PortError 这种类型表示。
//   还有个好处：实现了 TryFrom，会自动得到反方向的 TryInto，调用的人就能写 .try_into()。
impl TryFrom<u16> for Port {
    type Error = PortError;

    // → fn try_from(value) -> Result<Self, Self::Error>：
    //   检查传进来的值。合格就交出 Ok(Port(value))，不合格就交出 Err（说明哪里不合格）。
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value == 0 {
            Err(PortError::Zero)
        } else {
            Ok(Port(value))
        }
    }
}

impl Port {
    // → get 是一个“访问器”：只让外面看一眼里面的数字，
    //   但不提供任何自己动手造 Port 的办法。
    pub fn get(&self) -> u16 { self.0 }
}

#[derive(Debug)]
pub enum PortError {
    Zero,
    InvalidFormat,
}

// → 给 PortError 实现 Display（展示）：让它能变成一串人能读懂的文字。这是处理错误的好习惯。
impl fmt::Display for PortError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PortError::Zero => write!(f, "port must be non-zero"),
            PortError::InvalidFormat => write!(f, "invalid port format"),
        }
    }
}

// → 再实现 std::error::Error，它就成了一个正式的错误类型：
//   可以被 ? 一层层往上传，传进 Box<dyn Error>（什么错误都能装的通用盒子），
//   也能接进 thiserror（一个帮库作者少写错误类型代码的工具库）搭起来的错误链里。
impl std::error::Error for PortError {}

// 到这里，靠类型就把“有效性”管住了：
// → 参数的类型是 Port，不再是 u16 —— 调用的人必须交出一个检查过的 Port，
//   想直接传 0 或者随便一个数字？类型对不上，编译器不答应。
fn start_server(port: Port) {
    // 这里不用再检查 —— Port 只能通过 TryFrom 造出来，
    // 而造的时候就已经检查过了。
    println!("Listening on port {}", port.get());
}

// 用法：
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // → TryFrom::try_from(8080) 返回 Result<Port, PortError>：要么拿到 Port，要么拿到 PortError。
    //   后面的 ?：结果是 Err，就带着错误立刻从本函数返回；结果是 Ok，就把 Port 取出来，交给变量 port。
    let port = Port::try_from(8080)?;   // ✅ 在边界处检查这一次
    start_server(port);                  // 后面任何地方都不用再检查

    let bad = Port::try_from(0);         // ❌ 得到 Err(PortError::Zero)
    Ok(())
}
```

**为什么这样写**：注意，`start_server` 里一行检查都没写。它敢这么放心，是因为参数类型是 `Port`，而 `Port` 只有一个来历：`TryFrom` 检查通过。这就是比喻里的“手环”：戴着它才能进看台，门口的人不用再问票是哪儿买的。

#### 真实例子：已验证的 IPMI 地址

> **📖 名词解释**
> - **IPMI（智能平台管理接口）**：服务器上一套“不进操作系统也能查看和管理硬件”的标准接口，比如查温度、风扇转速。
> - **从地址（slave address）**：发 IPMI 命令时要填的一个编号，代表要对话的那台设备。
> - **不变量（invariant）**：一条“永远要成立”的规矩。这个例子里有两条：必须是偶数，而且要在 `0x20` 到 `0xFE` 之间。
> - **十六进制**：逢 16 进 1 的记数法，`0x` 开头的数就是它。`u8` 是一种不带负号的整数类型。

还是同一个套路，只是规矩从一条变成了两条：

```rust
/// 一个已验证的 IPMI 从地址（0x20–0xFE，仅偶数）。
// → 和上面一样的新类型套路：IpmiAddr(u8) 里装着一个 u8。
//   它随身带着两条“永远要成立”的规矩（不变量）：必须是偶数，而且必须在范围内。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IpmiAddr(u8);

// → 这个错误枚举的每一种情况（变体）里都带着一个 u8，把“到底是哪个值不合格”也记下来，
//   排查问题（诊断）的时候一眼就能看出原因。
#[derive(Debug)]
pub enum IpmiAddrError {
    Odd(u8),
    OutOfRange(u8),
}

impl fmt::Display for IpmiAddrError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // → {v:02X}：把数字写成两位的十六进制、字母用大写，比如 0x21。
            IpmiAddrError::Odd(v) => write!(f, "IPMI address 0x{v:02X} must be even"),
            IpmiAddrError::OutOfRange(v) => {
                write!(f, "IPMI address 0x{v:02X} out of range (0x20..=0xFE)")
            }
        }
    }
}

impl TryFrom<u8> for IpmiAddr {
    type Error = IpmiAddrError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        // ↓ 先查第一条规矩：是奇数（value % 2 != 0）就报 Odd 错误，并把这个值一起带上
        if value % 2 != 0 {
            Err(IpmiAddrError::Odd(value))
        } else if value < 0x20 || value > 0xFE {
            // ↓ 再查第二条规矩：小于 0x20 或者大于 0xFE，就报 OutOfRange（超出范围）
            Err(IpmiAddrError::OutOfRange(value))
        } else {
            Ok(IpmiAddr(value))  // ↓ 两条规矩都通过，才交出一个 IpmiAddr
        }
    }
}

impl IpmiAddr {
    pub fn get(&self) -> u8 { self.0 }
}

// 后面用到 IpmiAddr 的代码，永远不用再检查一遍：
// → 参数写的是 addr: IpmiAddr，而不是 u8 —— 类型本身就是“检查过的证明”，编译器替你把关。
fn send_ipmi_command(addr: IpmiAddr, cmd: u8, data: &[u8]) -> Result<Vec<u8>, IpmiError> {
    // addr.get() 保证是一个有效的、偶数的 IPMI 地址
    raw_ipmi_send(addr.get(), cmd, data)
}
```

#### 用 `FromStr` 从文字里解析

很多时候，数据刚到手时是一段**文字**：命令行参数、配置文件里的内容都是。一个类型如果经常要从文字里解析出来，就给它实现 `FromStr`。

> **📖 名词解释**
> - **`FromStr`**：Rust 自带的一个 trait（能力清单），意思是“能从一段文字里解析出来”。
> - **`.parse()`**：Rust 自带的“把文字翻译成别的类型”的方法，翻译不了就返回错误。
> - **CLI（命令行界面）**：在黑框框里敲命令来运行的那种程序。

> **💡 生活比喻**
> 还是那场演唱会。检票员（`TryFrom`）只认标准门票，可门口常有人递来一张手写纸条。于是在检票口前再设一个“读纸条”的小窗（`FromStr`）：它把纸条誊成标准票，再交给**同一位**检票员去查。查票的规矩只写了一遍，两个口共用。

```rust
// → std::str::FromStr：从一段文字里解析的 trait。
//   实现了它，就可以写 "x".parse::<T>()，或者 let x: T = "x".parse()?。
//   下面这一行 type Err = PortError 是在说明：解析失败时，错误用 PortError 这种类型表示。
use std::str::FromStr;

impl FromStr for Port {
    type Err = PortError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // → s.parse()：把文字变成数字。它内部其实是请 u16 自己的 FromStr 来干活。
        //   可要是文字根本不是数字（比如 "abc"），parse 会给出它自己的错误类型 ParseIntError。
        //   map_err 只动“失败”的那一半：把 ParseIntError 换成我们自己的 PortError::InvalidFormat。
        let n: u16 = s.parse().map_err(|_| PortError::InvalidFormat)?;
        // → 接着直接用上面写好的 TryFrom：格式对不对、数字合不合格（业务规则：端口不能是 0），
        //   一次全查完。检查的代码不用再抄一遍（这个原则叫 DRY，Don't Repeat Yourself）。
        Port::try_from(n)
    }
}

// 现在可以用 .parse() 了：
let port: Port = "8080".parse()?;   // 一步就完成检查

// 也能配合 clap 解析命令行参数（clap 是 Rust 里常用的命令行参数解析库）：
// → clap 的 derive 宏（让编译器自动生成代码的标注）会对每个字段的类型调用 FromStr，
//   自动把用户敲的命令行文字解析成相应的类型。
// #[derive(Parser)]
// struct Args {
//     #[arg(short, long)]
//     port: Port,   // clap 自动调用 FromStr
// }
```

命令行参数是数据进入程序的主要“门口”之一：在这里就把文字换成 `Port`，后面就不用再碰没检查过的字符串。

#### 复杂一点的校验：把 `TryFrom` 串成一条链

真实项目里要检查的常常不是单独一个数，而是一整份配置。思路是把“手环”再往上叠一层：每个字段各是一个“小手环”类型，整份配置是一个“大手环”。只有三个小手环都发下来了，大手环才发得出来。

> **📖 名词解释**
> - **生产环境（production）**：真正交给用户使用的环境，不是自己练习、测试用的。
> - **反序列化**：把文字或字节“拆包还原”成程序里的数据。反过来叫序列化。

```rust
// 下面这几样只是这个示例用的“替身”（桩，stub），先简单顶在位置上，例子才看得懂。
// 真正上线的产品里（生产环境），Hostname、Timeout 这些类型会各自放在自己的模块里，
// 并且都有自己完整的 TryFrom 实现。
```

```rust
# struct Hostname(String);
# impl TryFrom<String> for Hostname {
#     type Error = String;
#     fn try_from(s: String) -> Result<Self, String> { Ok(Hostname(s)) }
# }
# struct Timeout(u64);
# impl TryFrom<u64> for Timeout {
#     type Error = String;
#     fn try_from(ms: u64) -> Result<Self, String> {
#         if ms == 0 { Err("timeout must be > 0".into()) } else { Ok(Timeout(ms)) }
#     }
# }
# struct RawConfig { host: String, port: u16, timeout_ms: u64 }
# #[derive(Debug)]
# enum ConfigError {
#     InvalidHost(String),
#     InvalidPort(PortError),
#     InvalidTimeout(String),
# }
# impl From<std::io::Error> for ConfigError {
#     fn from(e: std::io::Error) -> Self { ConfigError::InvalidHost(e.to_string()) }
# }
# impl From<serde_json::Error> for ConfigError {
#     fn from(e: serde_json::Error) -> Self { ConfigError::InvalidHost(e.to_string()) }
# }
/// 一个已验证的配置：只有所有字段都有效时，它才造得出来。
// → 把好几个“已验证类型”组合在一起：Hostname、Port、Timeout 都是检查过的类型，
//   三个字段都解析成功，才造得出一个 ValidConfig。
//   这样“整份配置是有效的”就成了编译器认得的保证，拿着 ValidConfig 走到哪儿，保证就跟到哪儿。
pub struct ValidConfig {
    pub host: Hostname,
    pub port: Port,
    pub timeout_ms: Timeout,
}

impl TryFrom<RawConfig> for ValidConfig {
    type Error = ConfigError;

    // → 三个字段各调用一次自己的 TryFrom（各过一遍各的检查），map_err 把各自原本的错误
    //   换成统一的 ConfigError 里对应的那一种。
    //   只要有一个字段不合格，整份配置就算失败 —— 错误都汇总在这一个入口处（错误聚合在边界处）。
    fn try_from(raw: RawConfig) -> Result<Self, Self::Error> {
        Ok(ValidConfig {
            host: Hostname::try_from(raw.host)
                .map_err(ConfigError::InvalidHost)?,
            port: Port::try_from(raw.port)
                .map_err(ConfigError::InvalidPort)?,
            timeout_ms: Timeout::try_from(raw.timeout_ms)
                .map_err(ConfigError::InvalidTimeout)?,
        })
    }
}

// 只在边界处解析一次，然后到处都放心地用“已验证类型”：
// → load_config 就是系统的边界（入口）：读进原始数据，一口气把它解析成 ValidConfig。
fn load_config(path: &str) -> Result<ValidConfig, ConfigError> {
    // → serde_json::from_str：把文件里的文字拆包还原（反序列化）成 RawConfig —— 还没检查过的中间形态。
    //   两个 ?：读文件、拆包都可能失败，失败了就带着错误从本函数返回。
    //   读文件的错误是 io::Error 类型，本函数要的是 ConfigError，? 会自动通过示例里写好的
    //   From<io::Error> for ConfigError 把它转换成 ConfigError。
    let raw: RawConfig = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    ValidConfig::try_from(raw)  // 所有的检查都发生在这一行
}
```

**为什么这样写**：没检查过的 `RawConfig` 只在 `load_config` 里活了一行，交出去的已经是 `ValidConfig`。所以所有检查都在这道口做一次，程序内部拿到的全是检查过的东西。

#### 小结：校验和解析，差在哪里

> **📖 名词解释**
> - **编译期 / 运行时**：编译期是程序还没跑、编译器正在检查代码的时候（像做饭前先看菜谱）；运行时是程序真正跑起来的时候（真正开火炒菜）。
> - **`assert`**：一个检查用的宏。条件不成立，程序就当场报错停下。它和 `if` 一样，都要等程序跑起来才检查。
> - **类型系统**：编译器检查类型用的那套规矩。
> - **字节切片**：借来用的一串字节（字节是计算机里数据的小块单位）。

| 方法 | 数据查过了吗？ | 编译器替你把关吗？ | 还要不要再查一遍？ |
|----------|:---:|:---:|:---:|
| 运行时检查（`if` / `assert`） | ✅ | ❌ | 每到一个函数门口都得再查 |
| 已验证的新类型 + `TryFrom` | ✅ | ✅ | 从不用 —— 类型本身就是证明 |

规则：**在边界处解析，内部各处使用已验证的类型。**
原始字符串、整数和字节切片从外面进入你的系统时，通过 `TryFrom`/`FromStr` 被解析成已验证的类型。从那一刻起，类型系统替你作保：它们一定是有效的。

### 特性开关与条件编译

一个 crate 可以带着几种“可选功能”。用这个 crate 的人想要哪种，就打开对应的开关。

> **📖 名词解释**
> - **特性（feature，也叫特性开关 feature flag）**：crate 上的开关。用这个 crate 的人自己决定打开哪些功能。没打开的功能，相关代码根本不编译进去。
> - **条件编译（conditional compilation）**：某段代码“满足条件才编译”。这里的条件是“某个特性开没开”。
> - **可选依赖（optional dependency）**：平时不启用，打开对应特性才启用的依赖。
> - **`serde_json` / `quick-xml`**：分别处理 JSON 和 XML 的两个库。JSON、XML 是两种常见的“把数据写成文字”的格式。

> **💡 生活比喻**
> 学校门口的小餐馆（你的 crate）。菜单上有两道可单点的菜：“JSON”和“XML”。不点的菜，后厨连原料都不进——这就是“可选依赖”。你不开口，店家默认上“标准套餐”，里面有 JSON。菜单上还有一项“全席”：它本身不是菜，只是替你把两道菜一起点了（这叫元特性）。客人什么都没点就想吃饭？店员当场拦住：“至少点一道。”
>
> 对应到程序里：菜是特性 `json`、`xml`；原料是 `serde_json` 和 `quick-xml` 这两个依赖；“标准套餐”是 `default`；“全席”是 `full`；客人“点菜”就是在编译时写上 `--features`。后厨“只做点了的东西”是条件编译；“至少点一道”是编译报错。

```toml
# Cargo.toml
[features]
default = ["json"]          # 默认启用
json = ["dep:serde_json"]   # 启用 JSON 支持
xml = ["dep:quick-xml"]     # 启用 XML 支持
full = ["json", "xml"]      # 元特性：启用全部

[dependencies]
serde = "1"
serde_json = { version = "1", optional = true }
quick-xml = { version = "0.31", optional = true }
```

看懂这份 `Cargo.toml`：`[features]` 下每一行是一个特性。`json = ["dep:serde_json"]` 的意思是“打开 `json`，就启用 `serde_json` 这个依赖”（`dep:` 后面跟的是依赖的名字）。`default = ["json"]` 是默认套餐：不特别指定，`json` 就是打开的。`full` 自己不对应任何依赖，只是把两个特性一起打开。`serde_json` 和 `quick-xml` 都标了 `optional = true`，所以是可选依赖。

```rust
// 下面这些代码，编不编译要看特性开没开（条件编译）：
// → #[cfg(feature = "json")]：一个写给编译器看的标注（属性）。只有 "json" 这个特性打开时，
//   紧跟在它下面的这一项才参与编译；特性没开，这一项就像没写过一样。
//   特性是在 Cargo.toml 的 [features] 里定义的，用 cargo build --features 来控制开哪些。
#[cfg(feature = "json")]
// → T: serde::Serialize 是一个 trait 约束（能力要求）：要求传进来的 value 是可序列化的类型
//   （能被打包成文字或字节）。函数里的 unwrap() 是把 Ok 里的值直接取出来，遇到 Err 程序就当场报错停下。
pub fn to_json<T: serde::Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap()
}

// 同样的道理：只有打开 "xml" 特性时，下面这个函数才参与编译
#[cfg(feature = "xml")]
pub fn to_xml<T: serde::Serialize>(value: &T) -> String {
    quick_xml::se::to_string(value).unwrap()
}

// 如果需要的特性一个都没开，就让编译直接报错：
// → compile_error!：一个在编译期直接报“硬错误”的宏，用来强制用的人打开某些特性。
//   cfg(not(any(...))) 读作“下面这些一个都不成立”，也就是“json 和 xml 都没开”时，这一项才生效。
#[cfg(not(any(feature = "json", feature = "xml")))]
compile_error!("At least one format feature (json, xml) must be enabled");
```

**几条好习惯（最佳实践）**：

- 保持 `default` 特性最小化 —— 用户可以按需启用
- 对可选依赖使用 `dep:` 语法（Rust 1.60+），避免产生“隐式特性”
- 在 README 和 crate 级文档中记录特性

> **📖 名词解释**
> - **隐式特性**：不写 `dep:` 的时候，一个依赖只要标了 `optional = true`，Cargo 就会自动生成一个和它同名的特性。你没写，它自己冒了出来，所以叫“隐式”。写了 `dep:`，就没有这种自动生成的特性了。
> - **README**：放在项目最外面的那份说明文件。
> - **crate 级文档**：写在 crate 最开头、介绍整个 crate 的说明文字。

### 工作区组织

项目大了，一个 crate 装不下，就会拆成好几个。这时可以用 Cargo（Rust 的管家工具）的**工作区（workspace）**，让它们共用依赖和构建产物：

> **📖 名词解释**
> - **工作区（workspace）**：把好几个 crate 放在同一个大项目文件夹里统一管理。里面的每个 crate 叫一个**成员（member）**。
> - **二进制（binary）**：能直接运行的程序。
> - **构建产物 / 构建缓存**：编译出来的文件，以及存放它们的“仓库”。已经编译过的东西放在那儿，下次直接拿来用。
> - **`Cargo.lock`**：Cargo 自动生成的文件，记着每个依赖确切用的是哪个版本。

> **💡 生活比喻**
> 一个学校有好几个班（好几个 crate）。以前各班自己买教具：同一本练习册，一班买第一版，二班买第二版，各买各的。用了工作区，学校统一采购：采购单上写明“要哪几样、各是哪一版”，各班只说一句“要学校统一采购的那个”。学校只记一本采购账，还有一间共用的储藏室。
>
> 对应到程序里：采购单是 `[workspace.dependencies]`；“要学校统一采购的那个”是 `serde = { workspace = true }`；采购账是 `Cargo.lock`；共用储藏室是共享的构建缓存。

```toml
# 根 Cargo.toml
[workspace]
members = [
    "core",         # 共享类型和 trait
    "parser",       # 解析库
    "server",       # 二进制 — 主应用
    "client",       # 客户端库
    "cli",          # CLI 二进制
]

# 共享依赖版本：
[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["full"] }
tracing = "0.1"

# 在每个成员的 Cargo.toml 中：
# [dependencies]
# serde = { workspace = true }
```

`members` 列出工作区里的 crate，后面的注释说明了各自是做什么的。`[workspace.dependencies]` 是统一采购单：给 `serde`（序列化工具库）、`tokio`（异步运行时）、`tracing`（记录运行日志的库）定了版本。括号里的 `features = [...]` 就是上一节的特性。最后注释掉的三行是说：成员自己的 `Cargo.toml` 里写 `serde = { workspace = true }`，意思就是“`serde` 用采购单上定的那个版本”。

**好处**：

- 单一 `Cargo.lock` —— 所有 crate 使用相同的依赖版本
- `cargo test --workspace` 一条命令就能运行所有测试
- 共享构建缓存 —— 编译一个 crate，所有 crate 都跟着受益
- 组件之间清晰的依赖边界

### `.cargo/config.toml`：整个项目一起用的 Cargo 设置

先打个比方。

> **💡 生活比喻**
> 家里请了一位管家，帮你买菜、做饭、试吃。`Cargo.toml` 是你交给管家的清单：家里叫什么名字、这次要用到哪些食材。可还有些要求跟哪一顿饭都没关系，是在这个家里干活都得照办的规矩，比如“垃圾统一扔后门的桶”。这种规矩不必在每张清单上重抄一遍，单独写一张“工作须知”贴在墙上就行。
>
> 对应到程序里：管家是 Cargo（Rust 的管家工具，帮你下载依赖、编译、跑测试），清单是 `Cargo.toml`，墙上的工作须知就是 `.cargo/config.toml`。

`.cargo/config.toml` 是一个配置文件，可以放在两个地方：工作区根目录（整个工作区最外面那一层文件夹），或者 `$HOME/.cargo/`（`$HOME` 是你的用户主目录，也就是登录后属于你自己的那个个人文件夹）。前一份只管这个工作区，后一份是你这个用户的个人设置。有了它，你**不用改 `Cargo.toml`**，就能让 Cargo 按你的要求做事：

```toml
# .cargo/config.toml

# 本工作区的默认目标
[build]
target = "x86_64-unknown-linux-gnu"

# 自定义运行器 — 例如，通过 QEMU 运行交叉编译的二进制
[target.aarch64-unknown-linux-gnu]
runner = "qemu-aarch64-static"
linker = "aarch64-linux-gnu-gcc"

# Cargo 别名 — 自定义快捷命令
[alias]
xt = "test --workspace --release"        # cargo xt = release 模式运行所有测试
ci = "clippy --workspace -- -D warnings" # cargo ci = 警告即报错的 lint
cov = "llvm-cov --workspace"             # cargo cov = 覆盖率（需要 cargo-llvm-cov）

# 构建脚本的环境变量
[env]
IPMI_LIB_PATH = "/usr/lib/bmc"

# 使用自定义注册表（用于内部包）
# [registries.internal]
# index = "https://gitlab.internal/crates/index"
```

> **📖 名词解释**（上面配置文件里出现的词）
> - **构建（build）**：把源代码做成能运行的程序的全过程，主要就是编译。
> - **编译目标（target）**：做出来的程序打算在哪一种机器上运行。`x86_64-unknown-linux-gnu` 这种写法叫**目标三元组（target triple）**，像一张收货地址：第一段是 CPU 的种类（`x86_64` 是常见的电脑 CPU，`aarch64` 是手机和很多嵌入式设备用的 ARM CPU），后面几段写明操作系统等。
> - **交叉编译（cross compilation）**：在一种机器上，做出给另一种机器用的程序。
> - **运行器（runner）**：Cargo 要运行编好的程序（比如跑测试）时，替它“代跑”的程序。交叉编译出来的程序是给别的机器用的，本机跑不起来，所以交给 `qemu-aarch64-static` 代跑。**QEMU** 是一个模拟器，能在你的电脑上假装成另一种机器。
> - **链接器（linker）**：打包员。编译器把代码一块块编译好以后，由它拼成一个完整的程序。
> - **别名（alias）**：给一条长命令起的短名字。`xt = "test --workspace --release"` 的意思是：敲 `cargo xt`，就等于敲 `cargo test --workspace --release`（给工作区里所有 crate 跑测试，并且用发布模式编译）。
> - **lint**：给代码挑毛病的自动检查。**Clippy** 是 Rust 常用的 lint 工具，`-D warnings` 的意思是“有警告就按错误处理”。
> - **覆盖率（coverage）**：测试一共跑过了你代码的百分之多少。
> - **环境变量（environment variable）**：操作系统交给程序随身带着的一张“小抄”，一条条写着“名字 = 值”。下一小节细讲。
> - **注册表（registry）**：Cargo 下载 crate 的“商店”。默认的商店是公开的 crates.io；公司内部也可以自己搭一个，只放内部的包。
> - **静态构建**：把程序要用到的库，全部打进程序自己的文件里，拿到别的机器上也能直接运行。

对照比喻：`[alias]` 那一段最像“工作须知”：它给三条长命令各起了绰号，比如敲 `cargo xt`，就等于敲了 `cargo test --workspace --release`。文件最后两行以 `#` 开头，是被注释掉的示例，演示怎么指定内部的商店（注册表）。

常见的配置写法有下面这些（表里的 `X` 要换成具体的目标三元组）：

| 设置 | 用途 | 示例 |
|---------|---------|---------|
| `[build] target` | 默认给哪种机器编译 | `x86_64-unknown-linux-musl` 用于静态构建 |
| `[target.X] runner` | 编好的程序用什么来运行 | `"qemu-aarch64-static"` 用于交叉编译 |
| `[target.X] linker` | 用哪个链接器 | `"aarch64-linux-gnu-gcc"` |
| `[alias]` | 自定义 `cargo` 子命令（跟在 `cargo` 后面的那条命令） | `xt = "test --workspace"` |
| `[env]` | 构建时用的环境变量 | 比如库路径、特性开关 |
| `[net] offline` | 阻止访问网络 | 填 `true`，用于隔离网络的构建 |

### 编译时就定下来的环境变量：`env!()` 和 `option_env!()`

先打个比方。

> **💡 生活比喻**
> 印海报的时候，把日期直接印在海报上。海报一印出来，日期就定死了，以后再翻日历也没用。另一种做法是在门口挂一块小白板，每天派人看一眼日历再写上去。
>
> 对应到程序里：印海报是**编译期**（程序还没跑，编译器正在干活，好比做饭前看菜谱），印上去的日期就是用 `env!()` 塞进程序里的值。小白板则是等程序跑起来（运行时）才去查环境变量的做法。

Rust 可以在**编译期**就把环境变量的值直接塞进做好的程序里。这对版本字符串、构建信息和配置都很有用：

```rust
// ↓ env!()：变量缺失时，在编译期就 panic（编译失败并报错）
// → env!("VAR")：编译的时候去读环境变量 VAR，把读到的内容变成程序里固定不变的一段文字（&'static str）。
//   要是根本没有这个变量，编译就失败。它最常用来读 Cargo 自动提供的“基本信息”（元数据）。
const VERSION: &str = env!("CARGO_PKG_VERSION"); // 比如 "0.1.0"，来自 Cargo.toml
const PKG_NAME: &str = env!("CARGO_PKG_NAME");   // crate 的名字，来自 Cargo.toml

// ↓ option_env!()：返回 Option<&str>，变量缺失时也不 panic
// → option_env!("VAR")：返回 Option<&'static str>：有这个变量，就是装着文字的 Some；
//   没有，就是空盒子 None。适合读那些“可能有、也可能没有”的可选构建信息。
const BUILD_SHA: Option<&str> = option_env!("GIT_SHA");
const BUILD_TIME: Option<&str> = option_env!("BUILD_TIMESTAMP");

fn print_version() {
    println!("{PKG_NAME} v{VERSION}");
    // → if let Some(sha) = BUILD_SHA：盒子里有东西，就取出来叫 sha，再打印；盒子是空的，就跳过。
    if let Some(sha) = BUILD_SHA {
        println!("  commit: {sha}");
    }
    if let Some(time) = BUILD_TIME {
        println!("  built:  {time}");
    }
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一段代码。`env!()` 和 `option_env!()` 都是宏，名字后面跟着 `!`。
> - **`const` 与 `&'static str`**：`const` 定义的是常量，也就是固定不变的值。`&'static str` 是一段文字，`'static` 表示它一直活到程序结束，因为它是直接写进程序里的。
> - **`Option<&str>`**：一个盒子，里面可能有一段文字（`Some`），也可能什么都没有（`None`）。
> - **二进制文件**：这里指编译做出来的、能直接运行的程序文件。
> - **元数据**：关于程序的“基本信息”，比如名字、版本号、作者。

对照比喻：`VERSION` 是印在海报上的日期。程序做好以后，哪怕环境变量变了，它也不会变。两种写法的区别只在一点：变量不存在时怎么办。`env!()` 直接连编译都过不去；`option_env!()` 给你一个空盒子，由你自己决定怎么办，所以 `print_version` 里用了 `if let`。

Cargo 在编译时会自动设置很多有用的环境变量，常用的几个：

| 变量 | 值 | 可以用来做什么 |
|----------|-------|----------|
| `CARGO_PKG_VERSION` | `"1.2.3"` | 报告版本号 |
| `CARGO_PKG_NAME` | `"diag_tool"` | 认出这是哪个程序 |
| `CARGO_PKG_AUTHORS` | 来自 `Cargo.toml` | 写进“关于”或帮助文字 |
| `CARGO_MANIFEST_DIR` | `Cargo.toml` 所在文件夹的绝对路径 | 顺着路径找测试数据文件 |
| `OUT_DIR` | 构建时放产出文件的文件夹 | `build.rs` 把生成的代码放进去 |
| `TARGET` | 目标三元组 | `build.rs` 里按平台做不同的事 |

> **📖 名词解释**（表里出现的词）
> - **绝对路径**：从最外层开始、一级不落地写全的地址，比如从盘符开始一路写到那个文件夹。

你还可以在 `build.rs` 里设置自己的环境变量：

```rust
// build.rs：构建脚本。Cargo 在编译你的 crate 之前，会先自动运行这个小程序。
// ↓ 这两行是写给 Cargo 看的指令，格式是 cargo::rustc-env=名字=值：
//   “请把名叫 GIT_SHA 的环境变量设成这个值”。名字里的 rustc 是 Rust 编译器的名字。
fn main() {
    println!("cargo::rustc-env=GIT_SHA={}", git_sha());
    println!("cargo::rustc-env=BUILD_TIMESTAMP={}", timestamp());
}
```

这里的 `git_sha()` 和 `timestamp()` 是两个函数（这段里没写出它们的内容），一个算出当前代码对应的 commit 编号，一个算出现在的时间。这样，上面例子里的 `option_env!("GIT_SHA")` 就能读到值了。

> **📖 名词解释**（上面代码里出现的词）
> - **`build.rs`（构建脚本）**：编译之前先运行的一个小程序，用来做准备工作，比如找到某个库、生成一些代码、设置环境变量。
> - **commit 与 SHA**：Git 是记录代码每次改动历史的工具，每保存一次叫一次 commit；每次 commit 都有一串独一无二的编号，叫 SHA。

### `cfg_attr`：满足条件才贴上的属性

先打个比方。

> **💡 生活比喻**
> 收拾行李箱去参加比赛，有两种决定。一种是“这件东西带不带”：条件不满足，整件东西就不放进箱子。另一种是“东西照带，但看情况贴不贴标签”：T 恤一定带，但只有去参加测试赛时，才在上面别一枚“可以互相比较”的徽章。
>
> 对应到程序里：行李箱是编译出来的程序。“带不带”是 `#[cfg()]`（条件编译：条件不满足，整项代码就不编译）；“贴不贴标签”就是 `cfg_attr`：代码照常保留，只在条件成立时，才多贴一个属性（attribute，写在代码上方、以 `#` 开头的标注）。

`cfg_attr` 的意思是：**只有**括号里的条件成立，才把后面那个属性贴上去。它比 `#[cfg()]` 管得更细：`#[cfg()]` 管的是“整样东西在还是不在”，`cfg_attr` 管的是“某一个属性有还是没有”：

```rust
// ↓ 只有开着 "serde" 这个特性时，才让 DiagResult 能被序列化（打包成文字）和反序列化（拆包还原）：
// → cfg_attr(cond, attr)：cond 是 condition（条件），attr 是 attribute（属性）。条件成立就应用这个属性，不成立就当没有这一行。
//   它比 #[cfg()] 管得更细 —— cfg 决定“这一整项代码在不在”，cfg_attr 决定“某一个属性在不在”。
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Debug, Clone)]
pub struct DiagResult {
    pub fc: u32,
    pub passed: bool,
    pub message: String,
}
// 没开 "serde" 特性：完全用不着 serde 这个依赖
// 开了 "serde" 特性：DiagResult 可以序列化

// 用在测试上的条件属性：
// → 只在测试构建里才派生 PartialEq（让它学会“怎么判断两个值相等”）。
//   平时发布的正式版本（生产环境）里，不给大型结构体加上这个用不上的能力。
#[cfg_attr(test, derive(PartialEq))]  // 只在测试构建中派生 PartialEq
pub struct LargeStruct { /* ... */ }

// 平台相关的函数属性：
// → target_os = "linux" 是 Rust 自带的一个条件（内置 cfg 键），只在编译给 Linux 时成立。
//   link_name 改的是链接时用的名字：告诉链接器“这个函数在 C 那边的真名叫什么”，
//   这样同一个 Rust 函数，在不同平台上可以对应到不同的 C 函数名。
#[cfg_attr(target_os = "linux", link_name = "ioctl")]
#[cfg_attr(target_os = "freebsd", link_name = "__ioctl")]
// → extern "C"：声明一个按 C 语言的规矩来调用的函数，能和 C 语言做出来的程序配合使用。
extern "C" fn platform_ioctl(fd: i32, request: u64) -> i32;
```

> **📖 名词解释**（上面代码里出现的词）
> - **属性（attribute）**：写在代码上方、以 `#` 开头的标注，是给编译器看的说明。本章前面见过的 `#[cfg(feature = "json")]`、`#[non_exhaustive]` 都是属性。
> - **`derive(...)`（派生）**：请编译器自动替你的类型实现某张能力清单（trait）。比如 `derive(PartialEq)` 就是“让编译器自动写好‘怎么判断两个值相等’”。
> - **`serde`**：Rust 里一个很常用的序列化库。序列化是把数据打包成文字或字节，反序列化是拆包还原。`Serialize`、`Deserialize` 就是这两件事各自对应的能力清单。
> - **测试构建（`test`）**：跑 `cargo test` 时用的那种编译方式。这时条件 `test` 成立，平时编译程序时不成立。
> - **FreeBSD**：另一种开源操作系统，和 Linux 不是一回事，但用处相似。
> - **FFI（外部函数接口）**：让 Rust 调用 C 等其他语言写好的函数的办法。**ABI** 是函数调用时双方约好的规矩，按 C 的 ABI 来，才能和 C 做出来的程序兼容。

对照比喻：`LargeStruct` 是那件一定带走的 T 恤，`derive(PartialEq)` 是只在测试赛时才别上的徽章。最后那两行叠在同一个函数上的 `cfg_attr` 也是同样的道理：在 Linux 上只有第一行生效，在 FreeBSD 上只有第二行生效。

| 写法 | 作用 |
|---------|-------------|
| `#[cfg(feature = "x")]` | 决定整样东西（比如一个结构体）要不要：条件不成立，整项都不编译 |
| `#[cfg_attr(feature = "x", derive(Foo))]` | 只有特性 “x” 开启时，才加上 `derive(Foo)` 这张标签 |
| `#[cfg_attr(test, allow(unused))]` | 只在测试构建里关掉“有东西没用上”的警告 |
| `#[cfg_attr(doc, doc = "...")]` | 只在跑 `cargo doc` 时才出现的文档 |

### `cargo deny` 和 `cargo audit`：给依赖做“进货检查”（供应链安全）

先打个比方。

> **💡 生活比喻**
> 一家餐厅的菜安不安全，很大程度上取决于进货。酱料、面粉都从外面买，这些外购的原料就是**依赖**：你的项目要用到的、别人写的 crate。哪家供应商出了问题，你的菜也跟着出问题。这一整条“从供应商到你桌上”的路，叫**供应链**。所以进货要查四件事：这批货有没有被通报过有问题；每家的使用条款你能不能接受；有没有自己点名不买的供应商；货是不是都来自认可的渠道。
>
> 对应到程序里：四件事依次是**公告**（公开的安全漏洞通报）、**许可证**、**禁用名单**和**来源**。`cargo audit` 查第一件；`cargo deny check` 四件一起查，查的规矩写在 `deny.toml` 里。

先装上两个检查工具，再用它们检查：

```bash
# 安装安全审计工具
cargo install cargo-deny
cargo install cargo-audit

# 检查依赖中的已知漏洞
cargo audit

# 全面检查：许可证、禁用、公告、来源
cargo deny check
```

`cargo deny` 按工作区根目录的 `deny.toml` 文件里的规矩来检查：

```toml
# deny.toml
[advisories]
vulnerability = "deny"      # 发现已知漏洞则失败
unmaintained = "warn"        # 发现未维护 crate 则警告

[licenses]
allow = ["MIT", "Apache-2.0", "BSD-2-Clause", "BSD-3-Clause"]
deny = ["GPL-3.0"]          # 拒绝 copyleft 许可证

[bans]
multiple-versions = "warn"  # 同一 crate 多版本时警告
deny = [
    { name = "openssl" },   # 强制使用 rustls 替代
]

[sources]
allow-git = []              # 生产环境不允许 git 依赖
```

> **📖 名词解释**（上面命令和配置里出现的词）
> - **`cargo install`**：把一个工具装到自己电脑上。装好以后，它就成了 `cargo` 的一条子命令，比如 `cargo audit`。
> - **审计（audit）**：仔细检查一遍。
> - **漏洞与 CVE**：漏洞是程序里会被坏人利用的安全缺口。公开披露的漏洞都有统一编号，叫 CVE。
> - **许可证**：代码作者给使用者定的“使用条款”：这份代码可以怎么用，要不要注明出处，能不能拿去做商业产品。MIT、Apache-2.0、BSD 这几种都很宽松。GPL-3.0 是一种 **copyleft**（著佐权）许可证：基于它改出来的作品，也得同样公开源代码。
> - **未维护**：作者已经不再更新，也不修 bug 了。
> - **`rustls` 和 `openssl`**：两个给网络连接加密的库。`openssl` 用 C 语言写成，`rustls` 用 Rust 写成。
> - **git 依赖**：不从商店（注册表）下载，而是直接从 Git 仓库（一个存放代码的地方）拿到的依赖。
> - **CI 流水线**：一个自动值班的机器人。每次你提交代码，它就自动把编译、测试这些步骤跑一遍。CI 是 continuous integration（持续集成）的缩写。

对照比喻：`deny.toml` 就是进货时那张“检查单”。文件里反复出现两个词：`deny` 表示“发现就判不合格，检查失败”，`warn` 表示“只提醒，不判失败”。比如同一个 crate 进来了两个版本，只会提醒一下；但想带进 `openssl`，就直接判不合格。

| 工具 | 查什么 | 什么时候跑 |
|------|---------|-------------|
| `cargo audit` | 依赖里有没有已知的漏洞（CVE） | CI 流水线上、发布之前 |
| `cargo deny check` | 许可证、禁用、公告、来源，四样全查 | CI 流水线上 |
| `cargo deny check licenses` | 只查许可证合不合规 | 开源之前 |
| `cargo deny check bans` | 拦住特定的 crate，不让它进来 | 需要强制执行架构决定的时候 |

### 文档测试：写在说明书里的测试

你的 crate 对外公开的东西，说明书就是**文档注释**（`///`，写在函数上方的说明）。写说明书总要举例子。Rust 的办法是：例子直接写成代码块，而且这些代码块**会被真的编译，并当成测试运行**。这样的测试叫**文档测试（doc test）**。例子跑不通，测试就失败，说明书也就不会和代码对不上：

```rust
/// 从字符串解析诊断故障码。
///
/// # 示例
///
/// ```
/// use my_crate::parse_fc;
///
/// let fc = parse_fc("FC:12345").unwrap();
/// assert_eq!(fc, 12345);
/// ```
///
/// 无效输入返回错误：
///
/// ```
/// use my_crate::parse_fc;
///
/// assert!(parse_fc("not-a-fc").is_err());
/// ```
// → 文档测试会把上面 ``` 代码块真的编译、真的运行。示例一直跑得通，文档就一直是准的。
pub fn parse_fc(input: &str) -> Result<u32, ParseError> {
    // → str::strip_prefix：看开头是不是某段文字（这里是 "FC:"）。是，就去掉这段开头，交回剩下的部分；不是，就交回空盒子 None。
    // → ok_or：把 Option 换成 Result。有东西就是 Ok；空盒子就换成你指定的错误（这里是 ParseError::MissingPrefix）。
    //   后面的 ? 的意思是：拿到 Err 就立刻把它交出去（提前返回），拿到 Ok 就取出值接着往下走。
    input.strip_prefix("FC:")
        .ok_or(ParseError::MissingPrefix)?
        // → str::parse()：把文字转成数字（这里是 u32）。转得出来是 Ok(数字)，转不出来是 Err(ParseIntError)。
        // → map_err：只给“失败那种情况”的错误换个类型：把 ParseIntError 换成本 crate 自己的 ParseError::InvalidNumber。
        .parse()
        .map_err(ParseError::InvalidNumber)
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **故障码（fault code）**：设备出故障时报出来的一个编号。例子里 `FC:12345` 就是“故障码 12345”，前面的 `FC:` 是固定的标记。
> - **前缀**：一段文字最开头的部分。
> - **`unwrap()`**：把 `Result` 盒子打开，取出成功的值；万一里面是失败（`Err`），程序就报错停下（panic）。
> - **`assert_eq!` 和 `assert!`**：断言。`assert_eq!(a, b)` 断定 a 和 b 相等，`assert!(x)` 断定 x 为真。断定不成立，测试就失败。
> - **`is_err()`**：问一句“这是失败（`Err`）吗？”，回答 true 或 false。
> - **`ParseError`**：这个例子里自己定义的错误类型。代码里用到了它的两种情况：`MissingPrefix`（开头少了 `FC:`）和 `InvalidNumber`（后面的不是合法数字）。

```bash
cargo test --doc  # 仅运行文档测试
cargo test        # 运行单元 + 集成 + 文档测试
```

第一条命令只跑文档测试；第二条把单元测试、集成测试和文档测试一起跑。

文档注释还有第二种写法，叫**模块级文档**。它写在文件的最顶上，用 `//!` 开头，说的是“整个模块（或者整个 crate）是干什么的”，而不是某一个函数：

```rust
// → //! 是模块级文档注释（写在文件顶部，说的是整个模块或 crate 是干什么的），
//   和 /// 不一样：/// 说的是紧跟着它的那一项（比如一个函数）。
//   运行 cargo doc 生成文档网页时，//! 的内容会显示在 crate 的首页。
//! # 诊断框架
//!
//! 本 crate 提供核心诊断执行引擎。
//! 它支持运行诊断测试、收集结果，
//! 并通过 IPMI 向 BMC 报告。
//!
//! ## 快速开始
//!
//! ```no_run
//! use diag_framework::Framework;
//!
//! let mut fw = Framework::new("config.json")?;
//! fw.run_all_tests()?;
//! ```
// → ```no_run：写在文档代码块开头的一个标记，意思是“只编译，不运行”。
//   用在有副作用的示例上（示例一运行就会真的去做事），免得 CI 流水线因此失败。
```

> **📖 名词解释**（上面代码里出现的词）
> - **`cargo doc`**：让 Cargo 把文档注释收在一起，做成一个能直接看的文档网页。
> - **副作用**：一段代码除了算出结果，还会改动外面的世界，比如写文件、发消息、让硬件动起来。
> - **IPMI 和 BMC**：IPMI 是远程管理服务器用的一套标准接口；BMC 是服务器主板上专门管这件事的一小块电脑，操作系统关了它也在工作。

### 用 criterion 给公共 API 做基准测试

> **完整覆盖**：想系统学会 `criterion` 的用法，请参阅第 13 章（测试与基准测试模式）中的
> [使用 criterion 进行基准测试](ch14-testing-and-benchmarking-patterns.md#使用-criterion-进行基准测试)
> 一节。那里有完整的 `criterion` 设置步骤、API 示例，以及它和 `cargo bench` 的对比表。
> 下面只讲和 crate 架构有关的那一点用法。

基准测试（benchmark）是给代码计时，看它跑一次要多久。先打个比方。

> **💡 生活比喻**
> 一家快餐店出餐快不快，主要看最忙的那条线：点单、出餐。出餐慢了十秒，整队人跟着等；角落里的调料台慢十秒，没几个人察觉。
>
> 对应到程序里：最忙的那条线叫**热路径**，也就是程序里被反复执行、最常被走到的那几段代码。给它们计时最有价值。

给你的 crate 公共 API 做基准测试时，记住两点：基准测试放在 `benches/` 目录里；只挑热路径来测。热路径通常是解析器（把文字按规则读成数据的代码）、序列化器（把数据打包成文字的代码）或者校验边界（数据刚进来、被检查的那道关口）：

```bash
cargo bench                  # 运行所有基准测试
cargo bench -- parse_config  # 运行特定基准测试
# 结果在 target/criterion/ 中，附带 HTML 报告
```

> **关键要点 — 架构与 API 设计**
> - 收参数时收得越宽越好（`impl Into`、`impl AsRef`、`Cow`）；交回去的东西越具体越好
> - 解析而非校验：用 `TryFrom` 造出“一造出来就合法”的类型
> - 给公开的枚举标上 `#[non_exhaustive]`，以后新增变体也不会造成破坏性变更（让别人已经写好的代码编译不过的改动）
> - `#[must_use]` 专门抓住“一声不响地扔掉重要返回值”的写法

> **另见：** [第 10 章 — 错误处理](ch10-error-handling-patterns.md) 讲公共 API 里的错误类型该怎么设计。[第 14 章 — 测试](ch14-testing-and-benchmarking-patterns.md) 讲怎么测试你 crate 的公共 API。

---

### 练习：重构一个 Crate 的 API ★★（约 30 分钟）

先打个比方。

> **💡 生活比喻**
> 演唱会入口只设一道检票闸机：谁进去都在闸机上刷一次票，票不对就进不去。闸机以里，工作人员就不再一个个查票，因为能站在里面的，票一定没问题。
>
> 对应到程序里：闸机是 `TryFrom`（试着把一个值变成目标类型，不合格就返回错误）。检过票的人是**已验证的类型**，比如 `Port`：手里有一个 `Port`，它就一定是合法的端口号。只在入口检查一次，这就是本章前面讲的“解析而非校验”。

下面这个 API 是“字符串类型”的：三个参数全都是字符串，很容易传错，比如主机名传成空的、端口号传成一段乱码，编译器都不会拦。请你把它重构（外在功能不变，只重新整理写法）成用 `TryFrom`、新类型模式和建造者模式的版本：

```rust,ignore
// 改造前：三个参数都是字符串，容易误用
fn create_server(host: &str, port: &str, max_conn: &str) -> Server { ... }
```

具体要求：设计一个 `ServerConfig`，用上三种已验证的类型 `Host`、`Port`（1–65535）和 `MaxConnections`（1–10000），不合法的值在解析时就被拒绝。

<details>
<summary>🔑 解答</summary>

```rust
#[derive(Debug, Clone)]
// → Host(String)：新类型模式。外面套一层叫 Host 的壳，里面其实是一个 String（主机名）。
//   造出来之前先检查：不能是空的，也不能带空格。
struct Host(String);

// → TryFrom<&str>：教编译器“怎么从一段文字造出 Host”。这里就是检票闸机：检查内容，不合格就返回 Err。
impl TryFrom<&str> for Host {
    // → type Error = String：规定失败时交回的错误是一段文字（String）。
    type Error = String;
    fn try_from(s: &str) -> Result<Self, String> {
        // → str::is_empty：看它是不是空字符串。
        if s.is_empty() { return Err("host cannot be empty".into()); }
        // → str::contains：看它里面有没有某个字符，这里是空格。
        if s.contains(' ') { return Err("host cannot contain spaces".into()); }
        Ok(Host(s.to_string()))
    }
}

#[derive(Debug, Clone, Copy)]
// → Port(u16)：壳里装着一个 u16。u16 是一种整数类型，只能装 0 到 65535 的数，
//   所以“不超过 65535”不用检查，只要挡住 0 就够了。
struct Port(u16);

impl TryFrom<u16> for Port {
    type Error = String;
    fn try_from(p: u16) -> Result<Self, String> {
        if p == 0 { return Err("port must be >= 1".into()); }
        Ok(Port(p))
    }
}

#[derive(Debug, Clone, Copy)]
// → MaxConnections(u32)：壳里装着一个 u32。u32 能装的数比一万大得多，所以两头都要检查：不能是 0，也不能超过 10_000。
//   （10_000 中间的下划线只是为了好读，就是一万。）
struct MaxConnections(u32);

impl TryFrom<u32> for MaxConnections {
    type Error = String;
    fn try_from(n: u32) -> Result<Self, String> {
        if n == 0 || n > 10_000 {
            return Err(format!("max_connections must be 1–10000, got {n}"));
        }
        Ok(MaxConnections(n))
    }
}

#[derive(Debug)]
// → ServerConfig 把三个已验证类型组合在一起：只要能造出一个 ServerConfig，它的三个字段就一定都合法。
struct ServerConfig {
    host: Host,
    port: Port,
    max_connections: MaxConnections,
}

impl ServerConfig {
    // → new 的三个参数都是已验证类型：想调用它，就必须先过闸机。所以里面一行检查都不用写。
    fn new(host: Host, port: Port, max_connections: MaxConnections) -> Self {
        ServerConfig { host, port, max_connections }
    }
}

fn main() {
    // → TryFrom::try_from 返回 Result；unwrap() 在这个示例里直接假定一定成功（失败了程序就报错停下）。
    let config = ServerConfig::new(
        Host::try_from("localhost").unwrap(),
        Port::try_from(8080).unwrap(),
        MaxConnections::try_from(100).unwrap(),
    );
    println!("{config:?}");

    // 不合法的值，在解析时就被拦下：
    // → Result::is_err：断定“构造失败了”，用来验证检查规则确实生效。
    assert!(Host::try_from("").is_err());
    assert!(Port::try_from(0).is_err());
    assert!(MaxConnections::try_from(99999).is_err());
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **主机名（host）**：服务器在网络上的“名字”，`localhost` 表示“就是这台电脑自己”。
> - **端口（port）**：同一台机器上，不同程序各用各的“门牌号”，是一个 1–65535 之间的数字。
> - **最大连接数（max connections）**：同一时刻最多允许多少个客户端连上来。
> - **`u16` 和 `u32`**：两种整数类型，只能是 0 或正数。`u16` 能装 0 到 65535，`u32` 最大能装到约 42.9 亿。
> - **`Copy`**：给小而简单的类型用的能力清单，意思是这个值可以随手原样复制一份（数字可以，`String` 不行）。
> - **`.into()`**：把一种值换成另一种，这里是把 `&str` 变成 `String`。
> - **`format!`**：按你给的模板拼出一段文字。
> - **`{config:?}`**：用“给程序员看的样式”（Debug 格式）把 `config` 打印出来。

</details>

***
