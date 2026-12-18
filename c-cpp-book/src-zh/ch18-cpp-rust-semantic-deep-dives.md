## C++ → Rust 语义深入剖析

> **你将学到什么：** C++ 里有一批概念，在 Rust 中找不到一眼就能看出来的对应物。这一章把它们逐个对照清楚：四种各有名字的类型转换（cast）、SFINAE 和 trait 约束的对比、CRTP 和关联类型的对比，还有改写代码时其他常见的卡壳点。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **类型转换**（cast）：把一个值从一种类型变成另一种类型。C++ 有四种专门的转换写法，名字里都带 cast，这一章先讲它们各自对应 Rust 里的什么。
> - **SFINAE**：C++ 模板的一套技巧，全称的意思是“替换失败不算错误”：编译器在挑选合适的模板时，某个候选版本把类型填进去不成立，就悄悄跳过它，不报错。这一章会讲怎样用 trait 约束和 `where` 从句来代替它。
> - **trait 约束**（trait bound）：对泛型提的条件，也就是“填进来的类型，必须会做能力清单上的这些事”。
> - **CRTP**：C++ 模板的一种写法，全称 Curiously Recurring Template Pattern，直译是“奇特的递归模板模式”：让一个类去继承某个模板，而填给这个模板的参数，正是这个类自己。
> - **关联类型**（associated type）：trait 这张能力清单上留的一个“类型空格”，谁来照着做，谁就把它填上。第 12 章的 `Item` 就是。
> - **摩擦点**（friction point）：就是上面说的“卡壳点”，指两种语言的做法对不上、改写代码时容易出错的地方。

下面各节要对照的，就是这样一些 C++ 概念：它们在 Rust 里没有明显的一一对应物。也正是这些差别，经常让 C++ 程序员在把代码翻译成 Rust 的时候栽跟头。

### 类型转换的体系：C++ 的四种转换 → Rust 里对应的写法

先打个比方。

> **💡 生活比喻**
> 第 11 章把类型转换比作倒水：水在大桶和小杯子之间倒来倒去，小杯子装不下的那部分会溢掉。C++ 的四种转换，就像四种不同的倒法和用法，各有各的规矩。
>
> `static_cast` 是照着换算表倒水：从哪种杯子倒到哪种杯子，表上查得到才行，所以“做饭前看菜谱”的时候（编译期）就有编译器替你核对。`dynamic_cast` 是开箱验货：你手里只有一个写着“里面是零件”的箱子（父类的指针），你说“我要的是 A 型零件”（子类）。它不猜，等到“真正开火炒菜”的时候（运行时）才打开箱子核对：拿指针去转，确实是 A 型，才把它当 A 型零件交给你；不是，就交给你一个空指针。`const_cast` 是撕标签：东西上贴着“只读，不许改”，它把标签撕掉，让你硬去改。`reinterpret_cast` 是换一种读法：同一串 0 和 1，一个都没动，却硬按另一种类型去读。好比同一串数字，当电话号码读是一个意思，当身份证号读就是另一回事。
>
> 对应到程序里：水是值，杯子是类型，四种倒法和用法就是 C++ 的四种 cast。Rust 不照搬这四种写法，而是换成了几样更明确的工具，一样一样列在下面。

C++ 有四种各有名字的转换。Rust 换用了另一些办法来取代它们，写得更明白：

```cpp
// C++ 的类型转换体系
int i = static_cast<int>(3.14);            // 1. 数值转换 / 向上转型
Derived* d = dynamic_cast<Derived*>(base); // 2. 运行时的向下转型
int* p = const_cast<int*>(cp);              // 3. 去掉 const
auto* raw = reinterpret_cast<char*>(&obj); // 4. 按比特位重新解释
```

> **📖 名词解释**
> - **`static_cast`**：C++ 里最普通的一种转换，编译的时候编译器会检查类型对不对得上。常用在两件事上：数和数之间的转换，以及向上转型。
> - **向上转型**（up-cast）和**向下转型**（downcast）：C++ 的类可以继承：子类是从父类“派生”出来的，所以子类也叫派生类（Derived）。把子类的指针当成父类的指针来用，叫向上转型；反过来，把一个父类指针说成“其实是某种子类的指针”，叫向下转型。
> - **`dynamic_cast`**：做向下转型的写法。程序运行的时候，它检查“这个指针指向的对象，是不是真的属于那个子类”。对指针来说，是就转换成功，不是就得到空指针（什么都不指的指针）。
> - **`const`**：C++ 的一个关键字，意思是“只读，不许改”。**`const_cast`** 就是把 `const` 去掉的转换。
> - **`reinterpret_cast`**：按比特位重新解释。比特（bit）就是内存里的 0 和 1。这种转换一个比特都不动，只是换一种类型去读同一串比特。

| C++ 的转换 | Rust 里对应的写法 | 安全性 | 说明 |
|----------|----------------|--------|-------|
| `static_cast`（数值） | `as` 关键字 | 安全，但可能截断或回绕 | `let i = 3.14_f64 as i32;` —— 截断成 3 |
| `static_cast`（数值，经过检查的） | `From`/`Into` | 安全，编译期验证过 | `let i: i32 = 42_u8.into();` —— 只会拓宽 |
| `static_cast`（数值，可能失败的） | `TryFrom`/`TryInto` | 安全，返回 `Result` | `let i: u8 = 300_u16.try_into()?;` —— 返回 Err |
| `dynamic_cast`（向下转型） | 对枚举用 `match` / `Any::downcast_ref` | 安全 | 枚举用模式匹配；trait 对象用 `Any` |
| `const_cast` | 没有对应写法 | | Rust 没有办法在安全代码里把 `&` 变成 `&mut`。要内部可变性，就用 `Cell`/`RefCell` |
| `reinterpret_cast` | `std::mem::transmute` | **`unsafe`** | 重新解释比特模式。几乎总是错的 —— 更推荐 `from_le_bytes()` 这类办法 |

> **📖 名词解释**（上面这张表里的词）
> - **`as` 关键字**：Rust 里做显式转换的写法，第 11 章讲过。`3.14_f64 as i32` 就是把小数 `3.14` 转成整数 `i32`。
> - **截断**（truncate）和**回绕**（wrap）：截断是把装不下的那部分直接切掉：`3.14` 转成整数只剩 `3`，小数部分没了。回绕是像时钟那样绕一圈回来：`300` 装不进只能装 0 到 255 的 `u8`，结果变成 `300 - 256 = 44`。
> - **拓宽**（widening）和**收窄**（narrowing）：把数从范围小的类型换成范围大的类型，叫拓宽，一滴不洒；反过来叫收窄，可能装不下，丢数据。`42_u8` 变成 `i32` 就是拓宽。
> - **`From` / `Into` 和 `TryFrom` / `TryInto`**：第 11 章讲过的两组转换。`From`/`Into` 做“不会失败的转换”，只会拓宽；`TryFrom`/`TryInto` 做“可能失败的转换”，装不下的时候不硬塞，而是给出 `Err`。
> - **编译期验证**：程序还没跑，编译器对着代码就已经检查过“这个转换一定装得下”。
> - **模式匹配**（pattern matching）：第 6 章学过的 `match`，用来看枚举到底是哪一种情况。
> - **`Any` 和向下转型**：`Any` 是标准库的一张特殊清单，什么类型都算“会做它”，所以 `&dyn Any` 这种 trait 对象里，什么类型都能装。可是“什么类型都行”也就等于“不知道具体是哪种类型”，这叫**类型擦除**（type erasure）。想再弄清楚里面到底是哪种类型，就用 `Any::downcast_ref` 来问一句：“你其实是某某类型吗？”
> - **`&` 和 `&mut`**：只读借用和可写借用。第 7 章讲过，同一时刻要么大家都只是读，要么只有一个人在写。手里只有只读的 `&`，却硬把它当成 `&mut` 来用，这在 Rust 的安全代码里办不到。
> - **内部可变性**（interior mutability）：第 7.2 节讲过。外面的人只是“借来看看”，你却能改它里面的某一部分。`Cell` 和 `RefCell` 就是提供这种能力的收纳盒。
> - **`unsafe`**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **`std::mem::transmute`**：Rust 里和 `reinterpret_cast` 对应的东西。它把一个值直接当成另一种类型来用，一串比特原样不动。编译器检查不了这样对不对，所以必须写在 `unsafe` 里。
> - **比特模式**（bit pattern）：一个值在内存里实际存着的那一串 0 和 1。

```rust
// Rust 里对应的写法：

// 1. 数值转换 —— 做拓宽用 From/Into，比 `as` 更好
let widened: u32 = 42_u8.into();             // 不会失败的拓宽 —— 永远优先用它
let truncated = 300_u16 as u8;                // ⚠ 回绕成 44！数据悄悄丢了
let checked: Result<u8, _> = 300_u16.try_into(); // Err —— 安全的“可能失败的转换”

// 2. 向下转型：用枚举（首选），或者用 Any（需要类型擦除的时候）
use std::any::Any;

fn handle_any(val: &dyn Any) {
    if let Some(s) = val.downcast_ref::<String>() {
        println!("Got string: {s}");
    } else if let Some(n) = val.downcast_ref::<i32>() {
        println!("Got int: {n}");
    }
}

// 3. “const_cast” → 内部可变性（用不着 unsafe）
use std::cell::Cell;
struct Sensor {
    read_count: Cell<u32>,  // 通过 &self 来修改
}
impl Sensor {
    fn read(&self) -> f64 {
        self.read_count.set(self.read_count.get() + 1); // 是 &self，不是 &mut self
        42.0
    }
}

// 4. reinterpret_cast → transmute（几乎从来都用不着）
// 优先用安全的替代办法：
let bytes: [u8; 4] = 0x12345678_u32.to_ne_bytes();  // ✅ 安全
let val = u32::from_ne_bytes(bytes);                   // ✅ 安全
// unsafe { std::mem::transmute::<u32, [u8; 4]>(val) } // ❌ 避免
```

这段代码有三处，注释没有展开，这里多说一句：

- **`Any` 怎么“问”**：`handle_any` 拿到的是一个 `&dyn Any`，它只知道“这里有一个值”，不知道值是什么类型。`val.downcast_ref::<String>()` 是在问：“你里面装的其实是 `String` 吗？”尖括号里写的就是问的那个类型。是，就给出 `Some(...)`，里面是指向它的引用；不是，就给出 `None`，于是接着问下一个类型。
- **`Cell` 为什么用不着 `unsafe`**：`read` 手里只有只读的 `&self`，却把 `read_count` 加了 1。能这样做，是因为 `read_count` 是一个 `Cell<u32>`，它就是第 7.2 节那块“能翻的小牌子”：规矩本来就允许别人只读着它、却能改它里面的值。C++ 里要靠 `const_cast` 撕掉“只读”标签才做得到的事，Rust 交给一个专门设计的类型来做，护栏不用拆。
- **`transmute` 为什么几乎总是错的**：它只是把同一串比特换个类型来读，编译器完全不知道你这样对不对。要拆字节、拼字节，就用上面那两个安全办法。

> **📖 名词解释**
> - **`to_ne_bytes()` 和 `from_ne_bytes()`**：`to_ne_bytes()` 把一个 `u32` 拆成 4 个字节，交给你一个 `[u8; 4]` 数组；`from_ne_bytes()` 把 4 个字节拼回一个 `u32`。两步都是安全的。
> - **字节序**（endianness）和名字里的 `ne`、`le`：一个 4 字节的数在内存里是一个字节一个字节摆着的，哪个字节摆在最前面，不同的机器有不同的约法，这就是字节序。`ne` 是 native endian，意思是“按这台机器自己的摆法”；`le` 是 little endian（小端序），意思是“低位的那一个字节摆在最前面”。所以表里推荐的 `from_le_bytes()`，就是“把这 4 个字节按小端序拼回一个数”。

> **准则**：照地道的 Rust 写法，`as` 应该很少出现（拓宽用 `From`/`Into`，收窄用 `TryFrom`/`TryInto`），`transmute` 应该是例外；`const_cast` 则没有对应写法，因为内部可变性这些类型让它变得没有必要了。

---

### 预处理器 → `cfg`、feature 开关和 `macro_rules!`

先打个比方。

> **💡 生活比喻**
> 第 2 章说过，C/C++ 的预处理像编辑器里的“查找并替换”：正式编译之前，有个复印员先把稿子里 `#define` 的名字按字面换成别的内容。他不懂句子意思，只认字面，换出来的东西也没人检查。
>
> Rust 不请复印员，这些事都由编辑本人（编译器）来做：常量写明是什么类型；宏要先读懂结构再盖章；没选中的代码段，干脆不排进正式版。feature 开关第 8 章也讲过，像点套餐时的勾选项：没勾的菜，后厨根本不做。
>
> 对应到程序里：查找并替换是预处理器；编辑是编译器；常量是 `const` 和 `const fn`；“只把选中的排进正式版”就是条件编译。

C++ 的条件编译、常量和代码生成，都非常依赖预处理器。Rust 不靠这道额外的工序，而是用语言自带的功能，把这些活儿全部接了过去。

#### `#define` 常量 → `const` 或 `const fn`

```cpp
// C++
#define MAX_RETRIES 5
#define BUFFER_SIZE (1024 * 64)
#define SQUARE(x) ((x) * (x))  // 宏 —— 文本替换，没有类型安全
```

```rust
// Rust —— 类型安全、有作用域、不做文本替换
const MAX_RETRIES: u32 = 5;
const BUFFER_SIZE: usize = 1024 * 64;
const fn square(x: u32) -> u32 { x * x }  // 在编译期求值

// 可以用在 const 上下文里：
const AREA: u32 = square(12);  // 在编译期算出来
static BUFFER: [u8; BUFFER_SIZE] = [0; BUFFER_SIZE];
```

> **📖 名词解释**
> - **作用域**（scope）：一个名字在哪些代码里有效。说 `const` 常量“有作用域”，意思是它只在自己所在的那块代码里有效，不会满篇都是。
> - **`const fn`**（常量函数）：能在编译期就算出结果的函数。普通的函数要到程序运行时才运行，`const fn` 在编译的时候就能算。
> - **const 上下文**（const context）：必须在编译期就把结果算出来的地方。`const AREA: u32 = square(12);` 的等号右边就是这样的地方，所以那里只能调用 `const fn`。
> - **`[0; BUFFER_SIZE]`**：造一个长度是 `BUFFER_SIZE` 的数组，每个元素都是 `0`。
> - **`static`**：整个程序里只此一份、从程序开始一直存在到结束的变量。`BUFFER_SIZE` 是一个 `usize` 类型的常量，所以可以直接拿来做数组的长度。

C++ 那三行 `#define` 都只是文本替换：`SQUARE` 不是一个真正的函数，换出来的东西也没人检查类型。Rust 这边，`square` 是一个真正的函数，要过类型检查，只是把计算挪到了编译期。

#### `#ifdef` / `#if` → `#[cfg()]` 和 `cfg!()`

```cpp
// C++
#ifdef DEBUG
    log_verbose("Step 1 complete");
#endif

#if defined(LINUX) && !defined(ARM)
    use_x86_path();
#else
    use_generic_path();
#endif
```

```rust
// Rust —— 靠属性来做的条件编译
#[cfg(debug_assertions)]
fn log_verbose(msg: &str) { eprintln!("[VERBOSE] {msg}"); }

#[cfg(not(debug_assertions))]
fn log_verbose(_msg: &str) { /* 发布构建里被编译掉 */ }

// 把条件组合起来：
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
fn use_x86_path() { /* ... */ }

#[cfg(not(all(target_os = "linux", target_arch = "x86_64")))]
fn use_generic_path() { /* ... */ }

// 运行时检查（条件仍然在编译期就定下来，只是可以用在表达式里）：
if cfg!(target_os = "windows") {
    println!("Running on Windows");
}
```

> **📖 名词解释**
> - **属性**（attribute）：写在 `#[...]` 里、贴在代码前面的标记。`#[cfg(...)]` 是其中一种，意思是“条件成立，才把后面这段代码编译进去”。
> - **`debug_assertions`**：Rust 编译器自带的一个条件。平时开发用的构建（debug 构建，前面比作“草稿”）里它成立；发布构建（release 构建，“定稿”）里不成立。
> - **`all(...)` 和 `not(...)`**：`all(a, b)` 是“a 和 b 都成立”，`not(a)` 是“a 不成立”。两者可以套着用。
> - **`target_os` 和 `target_arch`**：目标（target）是程序将来要运行的那种机器和系统，第 8 章讲过。`target_os = "linux"` 问的是“目标操作系统是不是 Linux”；`target_arch = "x86_64"` 问的是“目标 CPU 是不是 x86_64 这一种”。
> - **`cfg!()`**：一个宏。编译的时候，它就被换成了 `true` 或者 `false`，所以可以像普通条件一样用在 `if` 里。

对照着看：`#ifdef DEBUG` 到 `#endif` 之间的代码，只有定义了 `DEBUG` 时才留下；Rust 里把条件写成 `#[cfg(debug_assertions)]`，它贴在哪个版本前面，哪个版本就只在调试构建里存在。C++ 的 `#if defined(LINUX) && !defined(ARM)` 读作“定义了 LINUX，并且没有定义 ARM”；Rust 里用 `all(...)` 表示“并且”，再用 `not(...)` 把整个条件反过来。所以 `use_x86_path` 和 `use_generic_path` 的条件正好相反，任何一次编译都只会编译进去其中一个。

最后那个 `cfg!(target_os = "windows")` 看着像运行时的判断，其实条件在编译期就已经定下来了。它的用处是能写在表达式里，比如 `if` 后面的括号里。

#### `Cargo.toml` 里的 feature 开关

```toml
# Cargo.toml — replace #ifdef FEATURE_FOO
[features]
default = ["json"]
json = ["dep:serde_json"]       # Optional dependency
verbose-logging = []            # Flag with no extra dependency
gpu-support = ["dep:cuda-sys"]  # Optional GPU support
```

代码块里的英文注释不能改，在这里用中文说一遍：

- 第一行注释的意思是：这是 `Cargo.toml`，用它来代替 `#ifdef FEATURE_FOO`（“如果定义了 FEATURE_FOO 这个宏”）。
- `[features]` 这一段列出这个 crate 有哪些 feature（特性开关，第 8 章讲过）。
- `default = ["json"]`：默认打开的 feature 是 `json`。
- `json = ["dep:serde_json"]`：打开 `json` 这个 feature，就连带启用可选依赖 `serde_json`（注释：可选依赖）。
- `verbose-logging = []`：只是一个开关，不连带任何依赖（注释：不带额外依赖的开关）。
- `gpu-support = ["dep:cuda-sys"]`：打开它，就连带启用可选依赖 `cuda-sys`（注释：可选的 GPU 支持。GPU 是显卡上的处理器）。

```rust
// 由 feature 开关控制的代码：
#[cfg(feature = "json")]
pub fn parse_config(data: &str) -> Result<Config, Error> {
    serde_json::from_str(data).map_err(Error::from)
}

#[cfg(feature = "verbose-logging")]
macro_rules! verbose {
    ($($arg:tt)*) => { eprintln!("[VERBOSE] {}", format!($($arg)*)); }
}
#[cfg(not(feature = "verbose-logging"))]
macro_rules! verbose {
    ($($arg:tt)*) => { }; // 编译出来什么都没有
}
```

打开的开关不同，编进程序里的代码就不同。`parse_config` 前面贴着 `#[cfg(feature = "json")]`，所以只有打开 `json` 这个 feature，它才会被编译进去。`verbose!` 这个宏定义了两遍，各带一个条件：打开了 `verbose-logging`，用第一遍，它会打印一行以 `[VERBOSE]` 开头的话；没打开，用第二遍，它里面什么都没有，调用它等于什么都没做。

#### `#define MACRO(x)` → `macro_rules!`

```cpp
// C++ —— 文本替换，出了名地容易出错
#define DIAG_CHECK(cond, msg) \
    do { if (!(cond)) { log_error(msg); return false; } } while(0)
```

```rust
// Rust —— 卫生的、做类型检查、处理的是语法树
macro_rules! diag_check {
    ($cond:expr, $msg:expr) => {
        if !($cond) {
            log_error($msg);
            return Err(DiagError::CheckFailed($msg.to_string()));
        }
    };
}

fn run_test() -> Result<(), DiagError> {
    diag_check!(temperature < 85.0, "GPU too hot");
    diag_check!(voltage > 0.8, "Rail voltage too low");
    Ok(())
}
```

> **📖 名词解释**
> - **`do { ... } while(0)`**：C++ 宏里的一种固定写法，把好几条语句包成一条，这样宏后面接分号也不会出问题。
> - **`$cond:expr` 和 `$msg:expr`**：宏“样式”里的空格。`expr` 表示“这里要填一个表达式”，也就是一段能算出值的代码；`$cond`、`$msg` 是给填进来的东西起的名字，右边展开出来的代码就用这两个名字。

`DIAG_CHECK(cond, msg)` 的意思是：条件 `cond` 不成立，就记一条错误日志，然后让所在的函数返回 `false`。Rust 版的 `diag_check!` 做的事差不多，只是检查没通过时返回的是 `Err(...)`。用它的时候，括号里先是条件，后是要记下的话：`temperature < 85.0` 不成立（温度到了 85.0 或更高），就记下 `"GPU too hot"`，意思是“GPU 太热了”；`voltage > 0.8` 不成立（电压太低），就记下 `"Rail voltage too low"`，意思是“供电电压太低”。

注释里说的“卫生的”“做类型检查”“处理语法树”，第 2 章讲过：Rust 的宏像一枚懂语法的印章，盖出来的代码要过类型检查，不是查找并替换。

| C++ 预处理器的写法 | Rust 里对应的写法 | 好处 |
|-----------------|----------------|-----------|
| `#define PI 3.14` | `const PI: f64 = 3.14;` | 有类型、有作用域，调试器看得见 |
| `#define MAX(a,b) ((a)>(b)?(a):(b))` | `macro_rules!` 或者泛型函数 `fn max<T: Ord>` | 不会出现重复求值的 bug |
| `#ifdef DEBUG` | `#[cfg(debug_assertions)]` | 编译器会检查，不怕拼错 |
| `#ifdef FEATURE_X` | `#[cfg(feature = "x")]` | feature 由 Cargo 管理，而且顾得上各个依赖 |
| `#include "header.h"` | `mod module;` + `use module::Item;` | 用不着包含保护，也不会循环包含 |
| `#pragma once` | 不需要 | 每个 `.rs` 文件都是一个模块，只会被包含一次 |

> **📖 名词解释**（上面这张表里的词）
> - **调试器**（debugger）：让你一步一步运行程序、随时查看变量值的工具。`const` 常量带着名字和类型，调试器认识它，能直接显示“`PI` 现在是多少”；`#define` 只是文字替换，程序里没有一个叫 `PI` 的东西可给它显示。
> - **重复求值**（double evaluation）：一个表达式被算了两遍甚至更多遍。`MAX(a, b)` 被替换成 `((a)>(b)?(a):(b))`，`a` 和 `b` 在里面各出现了两处。要是你传进来的不是单个变量，而是一个会做事的表达式（比如一次函数调用），它就可能被算不止一遍，结果出错，或者白白多算。
> - **拼错的风险**（typo risk）：比如把 `DEBUG` 拼错成 `DEBGU`，`#ifdef` 不会报错，只当作“没定义这个宏”，那段代码就悄悄没了。
> - **`fn max<T: Ord>`**：一个泛型函数 `max`，要求填进来的类型 `T` 会比大小（实现了 `Ord` 这张清单）。它和 `macro_rules!` 都能代替 `#define MAX(a,b)`。
> - **依赖感知**（dependency-aware）：Cargo 管着所有的 feature，也知道哪个 feature 会连带启用哪个依赖，比如 `json` 连带 `serde_json`。
> - **包含保护**（include guard）：头文件被包含两次，里面的内容就会出现两份。所以 C++ 程序员会在头文件开头写上 `#ifndef`、`#define`，结尾写上 `#endif`，意思是“这个文件已经包含过了，别再包含第二次”。
> - **循环包含**（circular include）：头文件 A 包含了 B，B 又包含了 A，像两个人互相说“你先请”。
> - **`#pragma once`**：写在头文件里的一行指令，意思是“这个文件只包含一次”，作用和包含保护一样。

---

### 头文件和 `#include` → 模块和 `use`

先打个比方。

> **💡 生活比喻**
> C++ 的做法像一本合编的工具书：每一章（每个 `.cpp` 文件）开头，都要附上别人写好的“目录卡片”，也就是头文件。卡片上只写着“有这些东西”，正文（真正的代码）在各自的书里。于是每一章送去印的时候，都是“复印来的卡片，加上自己的正文”。这张卡片每一章都要复印一份，用到它的章越多，复印得越多。
>
> Rust 不用目录卡片。每样东西只写在一个地方，“有这个东西”和“它具体是什么”挨在一起。哪一章要用别处的东西，就写一行“我要用第几章的什么”。
>
> 对应到程序里：目录卡片是头文件（`.h` 文件）；复印卡片是 `#include`，它按文本把头文件整个搬进来；那一行“我要用……”就是 `use`。

在 C++ 里，编译的方式就是围着“按文本包含”转的：

```cpp
// widget.h —— 每个用到 Widget 的翻译单元都要包含它
#pragma once
#include <string>
#include <vector>

class Widget {
public:
    Widget(std::string name);
    void activate();
private:
    std::string name_;
    std::vector<int> data_;
};
```

```cpp
// widget.cpp —— 定义单独写在这里
#include "widget.h"
Widget::Widget(std::string name) : name_(std::move(name)) {}
void Widget::activate() { /* ... */ }
```

在 Rust 里，**没有头文件，没有向前声明，也没有包含保护**：

```rust
// src/widget.rs —— 声明和定义写在同一个文件里
pub struct Widget {
    name: String,         // 默认是私有的
    data: Vec<i32>,
}

impl Widget {
    pub fn new(name: String) -> Self {
        Widget { name, data: Vec::new() }
    }
    pub fn activate(&self) { /* ... */ }
}
```

```rust
// src/main.rs —— 按模块路径导入
mod widget;  // 告诉编译器把 src/widget.rs 纳进来
use widget::Widget;

fn main() {
    let w = Widget::new("sensor".to_string());
    w.activate();
}
```

| C++ | Rust | 为什么更好 |
|-----|------|-----------------|
| `#include "foo.h"` | 在父模块里写 `mod foo;` + `use foo::Item;` | 没有文本包含，不会违反 ODR |
| `#pragma once` / 包含保护 | 不需要 | 每个 `.rs` 文件都是一个模块，只编译一次 |
| 向前声明 | 不需要 | 编译器看得见整个 crate，顺序无所谓 |
| `class Foo;`（不完整类型） | 不需要 | 不用把声明和定义分开写 |
| 每个类一对 `.h` + `.cpp` | 一个 `.rs` 文件就够 | 不会出现声明和定义对不上的 bug |
| `using namespace std;` | `use std::collections::HashMap;` | 永远明明白白，不污染全局命名空间 |
| 嵌套的 `namespace a::b` | 嵌套的 `mod a { mod b { } }`，或者 `a/b.rs` | 文件系统的结构和模块树一模一样 |

> **📖 名词解释**（上面这张表里的词）
> - **翻译单元**（translation unit）：一个 `.cpp` 文件，加上它 `#include` 进来的全部内容，合在一起算一个翻译单元。编译器是一个翻译单元一个翻译单元地分别编译，最后再把它们拼成一个程序。所以 `widget.h` 会被每一个用到 `Widget` 的 `.cpp` 文件各复印一份。
> - **`Widget::Widget`、`Widget::activate`**：写在类外面的成员函数，名字前面要带上“类名加两个冒号”，用来说明它属于哪个类。前一个是 `Widget` 的构造函数，也就是造 `Widget` 对象时运行的那个函数。
> - **向前声明**（forward declaration）：只说“有一个叫 `Foo` 的类”，先不说它里面有什么。`class Foo;` 就是向前声明。这时候的 `Foo` 叫**不完整类型**（incomplete type）：名字有了，内容还没齐。
> - **声明和定义**（declaration / definition）：声明是说“有这个东西”；定义是写清“它到底是什么”，比如函数里的代码。C++ 把两者分开放：`.h` 里写声明，`.cpp` 里写定义。Rust 用不着这样分开。
> - **ODR**（单一定义规则，One Definition Rule）：C++ 的一条规矩：同一个东西在整个程序里只能有一份定义。有了文本包含，头文件里一不小心写了定义，又被包含了好几次，就会出现好几份定义，这叫违反 ODR。
> - **`using namespace std;`**：C++ 里的一句话，意思是“把 `std` 这个命名空间里的名字全都搬到眼前来，以后用它们不用再写 `std::`”。
> - **命名空间**（namespace）：给名字分区的记号，像名字前面的姓氏。`std::string` 就是 `std` 这个命名空间里的 `string`；`a::b` 是“`a` 里面的 `b`”。
> - **全局命名空间污染**（global namespace pollution）：没带命名空间的名字，全都挤在同一个“全局”区里。`using namespace std;` 把 `std` 里的名字一股脑儿倒进这个区，很容易和自己起的名字撞上。Rust 的 `use std::collections::HashMap;` 每次都明明白白，只拿出要用的那一样东西。
> - **嵌套模块**：模块里面再套小模块。`mod a { mod b { } }` 是写在代码里的写法；也可以按文件夹放，`a` 模块是一个文件夹，里面的 `b.rs` 文件就是 `b` 模块。
> - **模块树**（module tree）：模块一层套一层，画出来像一棵倒过来的树。表里说“文件系统的结构和模块树一模一样”，意思是文件夹怎么分层，模块就怎么分层。

---

### `friend` 和访问控制 → 模块可见性

先打个比方。

> **💡 生活比喻**
> 第 8 章把 crate 想成一栋房子，模块是里面的房间，房间里的东西默认是这个房间的私人物品。C++ 的规矩不一样：东西归某一个类私有，别的类不能碰，哪怕两个类写在同一个文件里也不行。想给哪个类开个口子，就专门发它一张**亲友通行证**，也就是 `friend`，只有拿证的类或函数能动私人物品。
>
> Rust 没有亲友通行证，也不按“哪个类”来分私有：东西默认是“整个房间”里的人都能用，房间外面的人才碰不到。想让 `Car` 能动 `Engine` 的私有字段？不用发证，让它们住进同一个房间就行了。
>
> 对应到程序里：房间是模块；亲友通行证是 `friend`；`Engine` 和 `Car` 住在同一个模块 `vehicle` 里，所以 `Car` 能直接读写 `Engine` 的私有字段 `rpm`。

C++ 用 `friend` 让指定的类或函数，可以访问私有成员。Rust 没有 `friend` 这个关键字。它的办法是换了一条规矩：**私有是按模块划范围的**：

```cpp
// C++
class Engine {
    friend class Car;   // Car 可以访问私有成员
    int rpm_;
    void set_rpm(int r) { rpm_ = r; }
public:
    int rpm() const { return rpm_; }
};
```

```rust
// Rust —— 同一个模块里的东西可以访问所有字段，用不着 `friend`
mod vehicle {
    pub struct Engine {
        rpm: u32,  // 对模块私有（不是对结构体私有！）
    }

    impl Engine {
        pub fn new() -> Self { Engine { rpm: 0 } }
        pub fn rpm(&self) -> u32 { self.rpm }
    }

    pub struct Car {
        engine: Engine,
    }

    impl Car {
        pub fn new() -> Self { Car { engine: Engine::new() } }
        pub fn accelerate(&mut self) {
            self.engine.rpm = 3000; // ✅ 同一个模块 —— 直接访问字段
        }
        pub fn rpm(&self) -> u32 {
            self.engine.rpm  // ✅ 同一个模块 —— 可以读私有字段
        }
    }
}

fn main() {
    let mut car = vehicle::Car::new();
    car.accelerate();
    // car.engine.rpm = 9000;  // ❌ 编译错误：`engine` 是私有的
    println!("RPM: {}", car.rpm()); // ✅ Car 上的公开方法
}
```

对照着看：`main` 在 `vehicle` 模块外面，连读一下 `car.engine` 都不行，想拿转速只能调用公开方法 `car.rpm()`；`Car` 的方法在模块里面，可以直接改 `engine.rpm`。

| C++ 的访问级别 | Rust 里对应的写法 | 范围 |
|-----------|----------------|-------|
| `private` | （默认，没有对应的关键字） | 只有同一个模块里能访问 |
| `protected` | 没有直接对应 | 想让父模块访问，就用 `pub(super)` |
| `public` | `pub` | 哪里都能访问 |
| `friend class Foo` | 把 `Foo` 放进同一个模块 | 按模块划私有范围，代替了 friend |
| — | `pub(crate)` | 在这个 crate 里看得见，但依赖它的外部 crate 看不见 |
| — | `pub(super)` | 只有父模块看得见 |
| — | `pub(in crate::path)` | 只在某个模块子树里看得见（那个模块和它里面的各级子模块） |

> **📖 名词解释**（上面这张表里的词）
> - **访问控制**（access control）：规定“谁能用、谁不能用”的规矩。
> - **成员**（member）：类里面的东西，包括它的变量和函数。写在 `private` 后面的，叫私有成员。
> - **`private`、`protected`、`public`**：C++ 类里的三档。`private` 后面的，只有本类自己（和 `friend`）能用；`protected` 后面的，本类和它的子类能用；`public` 后面的，谁都能用。
> - **模块可见性**（module visibility）：可见性第 8 章讲过，就是“一样东西谁能看见、谁能用”。按模块来划，就是这里的“模块可见性”。
> - **父模块**：上一层模块。第 8 章讲过，`super` 指的就是它。
> - **外部依赖者**（external dependents）：把你的 crate 当依赖来用的别的 crate。
> - **模块子树**：从一个模块往下，连同它里面的各级子模块，合起来算一棵“子树”。
> - **住在一起**（colocated）：原文的说法，指两个类型放在同一个模块里。

> **关键洞察**：C++ 的私有是按类算的，Rust 的私有是按模块算的。这意味着，你想让谁能访问谁，办法就是决定“哪些类型住在同一个模块里”：住在同一个模块里的类型，可以完全访问彼此的私有字段。

---

### `volatile` → 原子类型和 `read_volatile`/`write_volatile`

先打个比方。

> **💡 生活比喻**
> 你家的门铃连着一台机器，按一下就是给它下命令。站在旁边的助手看你按了门铃却没人应，心想“按了也白按”，下次就自作主张，替你把这一步省了。可对这台机器来说，“按”这个动作本身就是命令，一次都省不得。所以你得事先跟助手打招呼：“这个门铃，每次都要真按。”
>
> `volatile` 就是这句打招呼。编译器为了让程序跑得更快，会自动改写代码，把它认为“做了也白做”的步骤删掉：写进去一个值却没人读，这一写可能被删掉；同一个地方连着读两次、中间没人改过，第二次读也可能被删掉。对普通的内存，这样想没错。可硬件寄存器不一样：往里写，是给硬件下命令；从里读，是问硬件此刻的状态。每一次读写都算数，所以要拿 `volatile` 拦住编译器，不让它省。
>
> 对应到程序里：门铃是硬件寄存器；助手是编译器；打招呼是 `volatile`；下面 C++ 代码里的 `*GPIO_REG = 0x01`，就是“按一下门铃”。

在 C++ 里，`volatile` 告诉编译器：不许把对它的读和写优化掉。它通常用来读写内存映射的硬件寄存器。**Rust 没有 `volatile` 这个关键字。**

```cpp
// C++：用 volatile 读写硬件寄存器
volatile uint32_t* const GPIO_REG = reinterpret_cast<volatile uint32_t*>(0x4002'0000);
*GPIO_REG = 0x01;              // 这次写入不会被优化掉
uint32_t val = *GPIO_REG;     // 这次读取不会被优化掉
```

```rust
// Rust：显式的 volatile 操作 —— 只能用在 unsafe 代码里
use std::ptr;

const GPIO_REG: *mut u32 = 0x4002_0000 as *mut u32;

// SAFETY: GPIO_REG 是一个有效的内存映射 I/O 地址。
unsafe {
    ptr::write_volatile(GPIO_REG, 0x01);   // 这次写入不会被优化掉
    let val = ptr::read_volatile(GPIO_REG); // 这次读取不会被优化掉
}
```

> **📖 名词解释**
> - **优化**（optimization）和“优化掉”：编译器为了让程序跑得更快，会自动改写你的代码。“优化掉”就是把它认为做了也没用的步骤删掉。
> - **硬件寄存器**（hardware register）：硬件上一小格可以读写的地方。程序往里写，是给硬件下命令；从里面读，是问硬件现在的状态。
> - **内存映射**和 **MMIO**（Memory-Mapped I/O，内存映射输入输出）：把硬件寄存器安排在内存地址里。程序想操作硬件，就到约定的那个地址去读写，就像读写普通内存一样。
> - **`GPIO_REG`**：名字的意思是“GPIO 寄存器”。GPIO 是芯片上一些可以由程序直接控制通、断的引脚。
> - **`uint32_t` 和 `u32`**：32 位的无符号整数（只能表示 0 和正数）。前一个是 C++ 的写法，后一个是 Rust 的写法。
> - **`0x4002'0000` 和 `0x4002_0000`**：同一个内存地址。开头的 `0x` 表示这是十六进制数；数字中间的单引号（C++）或下划线（Rust）只是为了好读。
> - **指针**（pointer）：记着“某个东西在内存的哪个位置”的值。Rust 的 `*mut u32` 是一种 **裸指针**：它只知道“那个位置有一个 `u32`”，编译器不替你检查它指的地方靠不靠谱。
> - **`unsafe`**：拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。
> - **`// SAFETY:` 注释**：Rust 里的习惯写法。写 `unsafe` 之前，先用这样一行注释说明“为什么这里可以放心”。

对照着看：C++ 那边，`volatile` 写在类型里，读写和平常一样，用 `*GPIO_REG` 就行。Rust 这边换成了两个专门的函数：`ptr::write_volatile(GPIO_REG, 0x01)` 是“往这个地址做一次 volatile 写”，`ptr::read_volatile(GPIO_REG)` 是“从这个地址做一次 volatile 读”。它们都是 `unsafe` 的，必须放进 `unsafe` 块里：那个地址上是不是真有一个硬件寄存器，编译器查不了，只能由你来保证。

先打个比方。

> **💡 生活比喻**
> 车间墙上挂着一盏“停工灯”。一个工人负责开灯，别的工人时不时抬头看一眼：灯亮了，就停下手里的活。几个人同时抬头看，本来没事。麻烦出在有人正伸手开灯的那一刻，另一个人也凑过去看或者去碰开关：两个人同时碰同一盏灯，又没有约定先后，结果谁也说不准。
>
> C++ 里用 `volatile` 做这盏灯，只做到了“每次都要真的抬头看，不许凭记忆”，却没有管“两个人同时碰灯”该怎么办。Rust 的原子类型管的正是这件事：改它的那一下，中间不会有人插进来。
>
> 对应到程序里：停工灯是 `stop_flag`；抬头看是 `load`，开灯是 `store`；两个人同时碰灯，就是数据竞争；“改的那一下中间不会有人插进来”，就是“原子”的意思。

至于**几个线程同时共用的状态**（这是 C++ 里 `volatile` 的另一种常见用法），Rust 用的是原子类型：

```cpp
// C++：光靠 volatile 并不能保证线程安全（常见的错误！）
volatile bool stop_flag = false;  // ❌ 数据竞争 —— 在 C++11 及以后是未定义行为（UB）

// 正确的 C++ 写法：
std::atomic<bool> stop_flag{false};
```

```rust
// Rust：要在多个线程之间共享可变状态，原子类型是唯一的办法
use std::sync::atomic::{AtomicBool, Ordering};

static STOP_FLAG: AtomicBool = AtomicBool::new(false);

// 在另一个线程里：
STOP_FLAG.store(true, Ordering::Release);

// 检查：
if STOP_FLAG.load(Ordering::Acquire) {
    println!("Stopping");
}
```

Rust 这段代码先把 `STOP_FLAG` 存成 `true`，再读一次它；读到 `true`，就打印 `"Stopping"`（意思是“停下”）。

| C++ 里的用法 | Rust 里对应的写法 | 说明 |
|-----------|----------------|-------|
| 用 `volatile` 读写硬件寄存器 | `ptr::read_volatile` / `ptr::write_volatile` | 必须放在 `unsafe` 里 —— 对 MMIO 来说是正确的做法 |
| 用 `volatile` 在线程之间发信号 | `AtomicBool` / `AtomicU32` 等 | 这么用 C++ 的 `volatile` 也是错的！ |
| `std::atomic<T>` | `std::sync::atomic::AtomicT` | 语义相同，可用的内存顺序也相同 |
| `std::atomic<T>::load(memory_order_acquire)` | `AtomicT::load(Ordering::Acquire)` | 一一对应 |

> **📖 名词解释**（上面这张表里的词）
> - **线程**（thread）：程序里一条独立干活的流水线，可以想成一个工人。
> - **原子类型**（atomic type）：能“一步到位”地修改的变量：一个线程改它的那个动作，中间不会被别的线程插进来。C++ 的写法是 `std::atomic<T>`；Rust 把这类类型放在标准库的 `std::sync::atomic` 模块里。表里的 `AtomicT` 只是个占位写法，`T` 换成具体类型：`AtomicBool` 放布尔值（真或假），`AtomicU32` 放 32 位无符号整数。
> - **数据竞争**（data race）：两个工人同时去碰同一份数据，其中至少有一个在改，又没有排队打招呼——结果谁也说不准，数据可能被弄乱。
> - **未定义行为**（undefined behavior，简称 UB）：语言没有规定“这时候会发生什么”的情况。程序可能崩溃，可能给出莫名其妙的结果，也可能看起来一切正常——总之什么都不保证。
> - **`store` 和 `load`**：原子类型的两个基本操作。`store(值, 顺序)` 是存进去（写），`load(顺序)` 是读出来。
> - **内存顺序**（memory ordering）和 `Ordering`：第 13 章讲过，它规定一个线程改了东西以后，别的线程按什么顺序看到这些改动。`Ordering::Release` 和 `Ordering::Acquire` 是其中两种规则，C++ 里对应的写法是 `memory_order_acquire` 这类名字。

---

### `static` 变量 → `static`、`const`、`LazyLock`、`OnceLock`

先打个比方。

> **💡 生活比喻**
> 几家分店同一天早上做开店准备。有的东西搬来就能用；有的却要当场组装，组装时还可能用到别家分店准备好的东西。可是“哪家先准备完”，谁也没规定。甲店组装时伸手去拿乙店的东西，乙店那边还没准备好，甲店拿到的就是半成品。
>
> Rust 的规矩把这件事从根上堵住了：放进 `static` 的东西必须“出厂就能用”，没有“到场再组装”这一步。那真要到场才能准备好的东西怎么办？两个办法。一是等第一位客人来要的时候再做，做好留着，这是 `LazyLock`。二是先摆一个空格子，开张以后由程序往里填一次，填好就不再改，这是 `OnceLock`。
>
> 对应到程序里：分店是翻译单元（一个 `.cpp` 文件加上它包含进来的全部内容，本章前面讲过）；到场组装是构造函数；谁先谁后没规定，就是下面说的“初始化顺序没有规定”；出厂就能用的东西是编译期常量；等客人来要才做，是“第一次用到时才初始化”。

#### 基本的 `static` 和 `const`

```cpp
// C++
const int MAX_RETRIES = 5;                    // 编译期常量
static std::string CONFIG_PATH = "/etc/app";  // 静态初始化 —— 顺序没规定！
```

```rust
// Rust
const MAX_RETRIES: u32 = 5;                   // 编译期常量，会被内联
static CONFIG_PATH: &str = "/etc/app";         // 'static 生命周期，地址固定
```

> **📖 名词解释**
> - **`static`**：整个程序里只此一份、从程序开始一直存在到结束的变量。
> - **`const`**：常量，固定不变的值。
> - **编译期常量**（compile-time constant）：程序还没跑，编译的时候就已经算好的值。
> - **内联**（inline）：编译器不为它单独安排一个存放的地方，而是在每一处用到它的位置，直接把值本身抄过去。所以注释说 `MAX_RETRIES` 是“编译期常量，会被内联”。
> - **`'static` 生命周期**：生命周期标记的一种，意思是“活到程序结束”。`&str` 是一段文字的借用。`static CONFIG_PATH: &str = "/etc/app";` 的意思是：`CONFIG_PATH` 放在一个固定的地址上，里面是一段一直存在、不会消失的文字。
> - **构造函数**（constructor）：造一个对象时运行的那个函数。C++ 那行 `static std::string CONFIG_PATH = "/etc/app";` 要造一个字符串对象，所以这是一次“静态初始化”，而谁先谁后没有规定。

对照着看：两边的常量都是编译期定好的。差别在第二个：C++ 的 `CONFIG_PATH` 是一个要在程序启动时“造出来”的对象；Rust 的 `CONFIG_PATH` 只是一段文字的借用，用不着造任何东西。

#### 静态初始化顺序的难题

C++ 有一个出了名的问题：不同翻译单元里的全局变量，构造函数执行的先后顺序是**没有规定的**。Rust 从根上避开了这个问题 —— `static` 的值必须是编译期常量（没有构造函数这一步）。

对于要到运行时才能初始化的全局变量，用 `LazyLock`（Rust 1.80 起可以用）或者 `OnceLock`：

```rust
use std::sync::LazyLock;

// 相当于 C++ 的 `static std::regex` —— 第一次用到时才初始化，而且是线程安全的
static CONFIG_REGEX: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^[a-z]+_diag$").expect("invalid regex")
});

fn is_valid_diag(name: &str) -> bool {
    CONFIG_REGEX.is_match(name)  // 第一次调用时初始化；之后的调用都很快
}
```

```rust
use std::sync::OnceLock;

// OnceLock：只初始化一次，可以用运行时才拿到的数据来设置
static DB_CONN: OnceLock<String> = OnceLock::new();

fn init_db(connection_string: &str) {
    DB_CONN.set(connection_string.to_string())
        .expect("DB_CONN already initialized");
}

fn get_db() -> &'static str {
    DB_CONN.get().expect("DB not initialized")
}
```

> **📖 名词解释**
> - **翻译单元**（translation unit）：一个 `.cpp` 文件，加上它 `#include` 进来的全部内容，合在一起算一个翻译单元。编译器是一个翻译单元一个翻译单元地分别编译的。
> - **全局变量**（global variable）：写在所有函数外面、从程序一开始就存在的变量。
> - **静态初始化顺序难题**（static initialization order fiasco）：C++ 的一个出了名的坑。全局变量里那些需要运行构造函数的，在不同翻译单元之间的构造先后顺序没有规定。
> - **`LazyLock`**：标准库里的一种“晚点再准备”的盒子。里面的值要到第一次有人用的时候才造出来，而且只造一次。Rust 1.80 起可以用。
> - **`OnceLock`**：标准库里“只填一次”的格子。先是空的，第一次有人往里放值就成功；以后再放，放不进去。
> - **惰性**（lazy）：不急不动手。没有人来要用结果，就一步也不做；等真的有人来要了再做。
> - **闭包**（closure）：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`|| { ... }` 就是一个闭包。
> - **正则表达式**（regex）：一种“按样子找文字”的规则。`regex` 是 Rust 里专门处理正则表达式的一个 crate（包）。代码里的 `r"^[a-z]+_diag$"` 是一条规则：一串小写字母，后面跟着 `_diag`，到这里结束。
> - **`.expect(...)`**：结果是出错或者“没有值”时，让程序 panic（程序发现自己处在没法继续的状态，当场停下来报告错误），并把括号里的那句话显示出来；没出事就取出里面的值。
> - **`bool`**：只有 `true`（真）和 `false`（假）两种值的类型。
> - **数据库**（database，缩写 DB）和**连接字符串**（connection string）：数据库是专门存放和查找数据的地方；连接字符串是程序要连上它时需要的一串信息。`DB_CONN` 这个名字的意思就是“数据库连接”。

对照着看。第一个例子里，`CONFIG_REGEX` 是一个 `LazyLock`，里面装着一个正则表达式。交给 `LazyLock::new` 的那个闭包，要等到第一次有人用 `CONFIG_REGEX` 时才被调用，把正则表达式造出来；以后的调用直接用现成的，所以很快。`is_valid_diag` 用这个正则表达式检查一个名字：名字是“一串小写字母加上 `_diag`”，就回答 `true`。

第二个例子里，`DB_CONN` 是一个 `OnceLock<String>`。程序运行时调用 `init_db`，把连接字符串填进去。它只能填一次：填过之后再填，`set` 就会失败，`.expect(...)` 让程序 panic，并显示 `"DB_CONN already initialized"`（意思是“DB_CONN 已经初始化过了”）。`get_db` 把存着的内容取出来；要是还没填过就调用它，`.expect(...)` 同样让程序 panic，显示 `"DB not initialized"`（意思是“数据库还没初始化”）。

| C++ | Rust | 说明 |
|-----|------|-------|
| `const int X = 5;` | `const X: i32 = 5;` | 两边都是编译期确定。Rust 必须写明类型 |
| `constexpr int X = 5;` | `const X: i32 = 5;` | Rust 的 `const` 永远是 constexpr |
| `static int count = 0;`（文件作用域） | `static COUNT: AtomicI32 = AtomicI32::new(0);` | 可变的 static，要么读写时必须放在 `unsafe` 里，要么改用原子类型 |
| `static std::string s = "hi";` | `static S: &str = "hi";` 或者 `LazyLock<String>` | 简单的情况用不着运行时的构造函数 |
| `static MyObj obj;`（初始化很复杂） | `static OBJ: LazyLock<MyObj> = LazyLock::new(\|\| { ... });` | 线程安全、惰性、没有初始化顺序的问题 |
| `thread_local` | `thread_local! { static X: Cell<u32> = Cell::new(0); }` | 语义相同 |

> **📖 名词解释**（上面这张表里的词）
> - **类型标注**（type annotation）：在代码里写明一个值是什么类型。Rust 的 `const X: i32 = 5;` 里，`X` 后面的 `: i32` 就是类型标注，不能省。
> - **`constexpr`**：C++ 的关键字，表示“这个值在编译的时候就能算出来”。表里说 Rust 的 `const` “永远是 constexpr”，意思是 Rust 的 `const` 一律在编译期求值。
> - **文件作用域**（file scope）：写在所有函数外面、属于整个文件的范围。
> - **可变的 `static`**：Rust 里也能写“可以被修改的” `static`（写法是 `static mut`），但读写它必须放在 `unsafe` 里。表里的建议是：这样的场合改用原子类型，比如 `AtomicI32::new(0)`。
> - **`thread_local` 和 `thread_local!`**：“线程局部”变量：每个线程都有自己单独的一份，互相看不见。C++ 用关键字 `thread_local`，Rust 用宏 `thread_local!`。
> - **`Cell`**：第 7.2 节讲过的一种“能翻的小牌子”，让外面只是只读借用，也能改里面的值。
> - **初始化顺序的问题**（init order issues）：就是上面说的“谁先构造没有规定”的麻烦。`LazyLock` 等到第一次有人用才初始化，所以不存在这个问题。

---

### `constexpr` → `const fn`

先打个比方。

> **💡 生活比喻**
> 做饭前看菜谱的阶段（编译期），有些数就能提前算好。比如“一盒 6 个，装 5 盒一共多少个”，翻菜谱的时候就能算出是 30，直接写在菜谱上。等真正开火炒菜（运行时）的时候，不用再算一遍。
>
> C++ 用 `constexpr` 标记“可以提前算”的函数和变量。Rust 用 `const fn` 标记“能在看菜谱阶段运行的函数”，用 `const` 标记“提前算好的值”。
>
> 对应到程序里：提前算好、写在菜谱上的数，是 `const` 常量；能在看菜谱阶段运行的函数，是 `const fn`。

C++ 的 `constexpr` 用来标记可以在编译期求值的函数和变量。Rust 用 `const fn` 和 `const` 达到同样的目的：

```cpp
// C++
constexpr int factorial(int n) {
    return n <= 1 ? 1 : n * factorial(n - 1);
}
constexpr int val = factorial(5);  // 在编译期算出来 → 120
```

```rust
// Rust
const fn factorial(n: u32) -> u32 {
    if n <= 1 { 1 } else { n * factorial(n - 1) }
}
const VAL: u32 = factorial(5);  // 在编译期算出来 → 120

// 用在数组的长度和 match 的模式里也没问题：
const LOOKUP: [u32; 5] = [factorial(1), factorial(2), factorial(3),
                           factorial(4), factorial(5)];
```

对照着看。两边算的都是阶乘（factorial）：n 的阶乘就是 n × (n − 1) × … × 1，所以 5 的阶乘是 120。C++ 那行 `n <= 1 ? 1 : n * factorial(n - 1)` 里的“问号加冒号”是一种简写：条件成立，取前面的值；不成立，取后面的值。Rust 版里 `if n <= 1 { 1 } else { n * factorial(n - 1) }` 的意思是：n 不超过 1 就得 1，否则得 n 乘以 factorial(n − 1)。`LOOKUP` 是一个长度为 5 的数组，里面是 1 到 5 的阶乘。

| C++ | Rust | 说明 |
|-----|------|-------|
| `constexpr int f()` | `const fn f() -> i32` | 用意相同 —— 都能在编译期求值 |
| `constexpr` 变量 | `const` 变量 | Rust 的 `const` 永远在编译期求值 |
| `consteval`（C++20） | 没有对应写法 | `const fn` 也可以在运行时运行 |
| `if constexpr`（C++17） | 没有对应写法（用 `cfg!` 或泛型） | trait 的专门实现能顶上一部分用处 |
| `constinit`（C++20） | 用常量初始化的 `static` | Rust 的 `static` 默认必须用常量初始化 |

> **📖 名词解释**（上面这张表里的词）
> - **编译期求值**（compile-time evaluation）：在程序还没跑的时候，由编译器把结果算出来。
> - **`consteval`**（C++20）：C++ 的关键字，标记“只准在编译期求值”的函数。Rust 没有专门对应它的东西，因为 `const fn` 写出来的函数，放到运行时照样能调用。
> - **`if constexpr`**（C++17）：C++ 里的“编译期 if”：条件在编译期就判断好，不成立的那一支根本不会被编译。Rust 没有对应写法，可以用 `cfg!`（本章前面讲过的条件编译宏）或者泛型来达到相近的目的。
> - **`constinit`**（C++20）：C++ 的关键字，保证一个变量一开始就是定好的值，程序启动时不用再跑构造代码。Rust 用不着它：`static` 默认就必须用常量初始化。
> - **trait 的专门实现**（specialization）：泛型的版本是“不管填什么类型，都这么办”；专门的实现是“只在这一种类型上，换一种办法”。

> **`const fn` 目前的限制**（按 Rust 1.82 的稳定情况）：
> - 不支持 trait 方法（在 const 上下文里，不能对 `Vec` 调用 `.len()`）
> - 不能做堆分配（`Box::new`、`Vec::new` 都不是 const 的）
> - ~~不能做浮点数运算~~ —— **在 Rust 1.82 里已经稳定**
> - 不能用 `for` 循环（改用递归，或者用 `while` 循环加一个自己维护的下标）

> **📖 名词解释**
> - **稳定**（stabilized）：Rust 的新功能先放在“试用”阶段；等它定下来了，就说它“稳定”了，所有人都可以正式使用。
> - **浮点数运算**（floating-point arithmetic）：带小数点的数（比如 `3.14`）的加、减、乘、除。
> - **堆分配**（heap allocation）：把数据放到“堆”上。栈是手边的文具盒，拿取快、空间小、用完即收；堆是仓库，空间大，但要登记、找起来慢一点。`const fn` 里不能做堆分配，所以 `Box::new`、`Vec::new` 都用不了。
> - **递归**（recursion）：函数在自己里面调用自己。上面的 `factorial` 就是递归。`const fn` 里不能写 `for` 循环，所以要用递归，或者用 `while` 循环加一个自己手动加减的下标。

---

### SFINAE 和 `enable_if` → trait 约束和 `where` 从句

先打个比方。

> **💡 生活比喻**
> 泛型函数像一张印好了、却留着空格的表格：`T` 是空格，调用时把具体类型填进去。可空格不是什么都能填。C++ 的 SFINAE 办法有点绕：它不在表格旁边写条件，而是备了好几份内容不同的表格。你每来填一次，工作人员就把这几份逐一拿来试填；哪一份填不下去，就悄悄把它撤掉，不吭声；剩下那份能用的，就按它办。要是全都填不下去，才告诉你“办不了”。麻烦在于，那几份表格上的 `enable_if_t`、`is_integral_v` 写得太绕，读的人很难一眼看出它到底在提什么条件。
>
> Rust 的办法直截了当：条件就写在表格旁边——“填进来的类型必须会做这几件事”，这叫 trait 约束。想按类型给出不同的做法，也不靠撤表格，而是给每种类型各写一份清清楚楚的实现。
>
> 对应到程序里：表格是函数模板；试填是编译器把你传来的类型代进去；悄悄撤表，就是 SFINAE；写在旁边的条件，是 trait 约束和 `where` 从句；给每种类型各写一份的实现，是一个个 `impl` 块。

在 C++ 里，SFINAE（Substitution Failure Is Not An Error，“替换失败不算错误”）是“有条件的泛型编程”背后的机制。它很强大，但出了名地难读。Rust 用 **trait 约束**（trait bound）把它完全取代了：

```cpp
// C++：靠 SFINAE 写出来的“有条件”的函数（C++20 之前的写法）
template<typename T,
         std::enable_if_t<std::is_integral_v<T>, int> = 0>
T double_it(T val) { return val * 2; }

template<typename T,
         std::enable_if_t<std::is_floating_point_v<T>, int> = 0>
T double_it(T val) { return val * 2.0; }

// C++20 的 concepts —— 干净一些，但仍然啰嗦：
template<std::integral T>
T double_it(T val) { return val * 2; }
```

```rust
// Rust：trait 约束 —— 易读、能组合、报错信息非常清楚
use std::ops::Mul;

fn double_it<T: Mul<Output = T> + From<u8>>(val: T) -> T {
    val * T::from(2)
}

// 约束比较复杂的时候，可以用 where 从句来写：
fn process<T>(val: T) -> String
where
    T: std::fmt::Display + Clone + Send,
{
    format!("Processing: {}", val)
}

// 想让不同的类型有不同的行为，就分开写几个 impl（代替 SFINAE 的那一组重载）：
trait Describable {
    fn describe(&self) -> String;
}

impl Describable for u32 {
    fn describe(&self) -> String { format!("integer: {self}") }
}

impl Describable for f64 {
    fn describe(&self) -> String { format!("float: {self:.2}") }
}
```

对照着看。C++ 那三个版本都叫 `double_it`（“加倍”），区别只在于接收什么样的 `T`：

- 第一个版本：`std::is_integral_v<T>` 问的是“`T` 是不是整数类型”。是，`std::enable_if_t<..., int>` 就等于 `int`，这个版本能接着往下填；不是，它就不是个合法的类型，这个版本被悄悄跳过。
- 第二个版本：`std::is_floating_point_v<T>` 问的是“`T` 是不是浮点数（带小数点的数）”，办法和上面一样。所以只有传进来的类型是浮点数时，才会选中这个版本。
- 第三个版本是 C++20 的写法：`std::integral T` 直接写明“`T` 必须是整数类型”，这就是 concepts。干净了一些，但仍然啰嗦。

Rust 这边，`fn double_it<T: Mul<Output = T> + From<u8>>` 把条件直接写在尖括号里：`T` 要会做乘法，而且乘出来的结果还是 `T`（`Mul<Output = T>`）；`T` 还要能从一个 `u8`（一种无符号整数）造出来（`From<u8>`）。这样 `T::from(2)` 就造出了一个 `T` 类型的“2”，于是 `val * T::from(2)` 就是“加倍”。约束一多，可以挪到 `where` 从句里，像 `process` 那样：`T` 要能打印出来（`Display`）、要能复制（`Clone`）、要能交给别的线程带走（`Send`）。`Describable` 那一段是另一种思路：整数类型 `u32` 和浮点数类型 `f64` 各自实现 `describe`，一个照着 `"integer: {self}"` 的样子回答，一个照着 `"float: {self:.2}"` 的样子回答（小数点后保留两位）。想让不同的类型有不同的行为，像这样分开写 `impl` 就行了。

| C++ 模板元编程 | Rust 里对应的写法 | 易读程度 |
|-----------------------------|----------------|-------------|
| `std::enable_if_t<cond>` | `where T: Trait` | 🟢 读起来就是明白的英文 |
| `std::is_integral_v<T>` | 对数值类的 trait 或者具体的类型加约束 | 🟢 没有 `_v` / `_t` 这样的后缀 |
| SFINAE 的一组重载 | 一块一块分开写的 `impl Trait for ConcreteType` | 🟢 每个 impl 都自成一体 |
| `if constexpr (std::is_same_v<T, int>)` | 靠 trait 的专门实现 | 🟢 编译期就分派好了 |
| C++20 的 `concept` | `trait` | 🟢 用意几乎一模一样 |
| `requires` 从句 | `where` 从句 | 🟢 位置相同，写法也相近 |
| 编译在模板深处失败 | 编译在调用处失败，提示 trait 不匹配 | 🟢 不会出现长达 200 行的连锁报错 |

> **📖 名词解释**（上面这张表里的词）
> - **模板元编程**（template metaprogramming）：让编译器在编译的时候，根据填进来的类型去挑选、生成不同代码的编程手法。SFINAE 就是其中的一种技巧。
> - **`std::enable_if_t<cond>`**：`cond` 是一个条件。条件成立，它才给出一个合法的类型；不成立，所在的那个模板版本就被悄悄跳过。
> - **重载**（overload）和**重载集合**（overload set）：同一个函数名准备好几个版本，由编译器按类型挑一个合适的；这几个版本合起来叫一组重载。
> - **`std::is_same_v<T, int>`**：问一句“`T` 和 `int` 是不是同一种类型”，答案是 `true` 或 `false`。
> - **专门的实现**（specialization）：泛型的版本是“不管填什么类型，都这么办”；专门的实现是“只在这一种类型上，换一种办法”。在 Rust 里，就是给不同的类型各写一个 `impl`。
> - **分派**（dispatch）：决定实际执行哪一个版本。“编译期分派”是在编译的时候就定好。
> - **concept 和 `requires` 从句**：都是 C++20 的东西。concept 是给模板参数定下的条件，比如“这个类型必须支持 `+`”，由编译器检查；`requires` 从句是写在模板参数列表后面的那一段条件，位置和 Rust 的 `where` 从句相当。
> - **连锁报错**（error cascade）：一个错误带出一长串别的报错。
> - **一等公民**（first-class）：语言里正式的、到处都能用的功能，不是事后打补丁加上去的。
> - **鸭子类型**（duck typing）：不写明“你必须会做什么”，只看用的时候能不能对得上。名字来自一句话：“走起来像鸭子，叫起来像鸭子，那就算它是鸭子。”传统 C++ 模板就是这样：类型填进去以后，发现哪一步做不了才报错，报错的位置又往往在模板深处。

> **关键洞察**：在 C++ 里，和 Rust 的 trait 最接近的东西是 concepts（C++20）。如果你已经熟悉 C++20 的 concepts，可以把 Rust 的 trait 想成这样的 concepts：它从 Rust 1.0 起就是语言自带的正式功能（“一等公民”），而且有一套成体系的实现方式（写 trait 实现），而不是靠鸭子类型。

---

### `std::function` → 函数指针、`impl Fn` 和 `Box<dyn Fn>`

先打个比方。

> **💡 生活比喻**
> 你要请人办事，有三种交代办法。
>
> 1. **只给地点**：告诉对方“这件事归某家固定的店铺办”，只留下一个地址。店是现成的，对方不用随身带任何东西。
> 2. **逐单交代**：你把要办的事，连同要用到的东西（比如“记住 10 这个数”），写清楚交给助理。助理为你这一单专门想好怎么办，中间没有别的环节。
> 3. **装进标准信封**：不管里面是哪种待办事项，都装进一模一样的信封，信封上只写着“这是一件事，可以照着办”。这样，很多封不同的信就能放进同一个抽屉，要用的时候抽出一封。代价是：信封本身要占地方，办之前还得先看一眼信封上的说明。
>
> 对应到程序里：待办事项是“可调用物”。只给地点，是函数指针；逐单交代、每单专办，是 `impl Fn`（编译时给每种闭包各准备一份专用代码）；标准信封是 `Box<dyn Fn>`，它把“具体是什么类型”抹掉，只留下“能调用”这一条；抽屉是 `Vec`。

C++ 的 `std::function<R(Args...)>` 是一种做了类型擦除的可调用物。Rust 有三种选择，各有各的取舍：

```cpp
// C++：什么都能装的一种写法（在堆上分配，做了类型擦除）
#include <functional>
std::function<int(int)> make_adder(int n) {
    return [n](int x) { return x + n; };
}
```

```rust
// Rust 的选择 1：fn 指针 —— 简单，不能捕获变量，不做内存分配
fn add_one(x: i32) -> i32 { x + 1 }
let f: fn(i32) -> i32 = add_one;
println!("{}", f(5)); // 6

// Rust 的选择 2：impl Fn —— 单态化，零开销，能捕获变量
fn apply(val: i32, f: impl Fn(i32) -> i32) -> i32 { f(val) }
let n = 10;
let result = apply(5, |x| x + n);  // 闭包捕获了 `n`

// Rust 的选择 3：Box<dyn Fn> —— 做了类型擦除，在堆上分配（和 std::function 一样）
fn make_adder(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}
let adder = make_adder(10);
println!("{}", adder(5));  // 15

// 存放各种各样的可调用物（就像 vector<function<int(int)>> 那样）：
let callbacks: Vec<Box<dyn Fn(i32) -> i32>> = vec![
    Box::new(|x| x + 1),
    Box::new(|x| x * 2),
    Box::new(make_adder(100)),
];
for cb in &callbacks {
    println!("{}", cb(5));  // 6, 10, 105
}
```

对照着看，Rust 的三种选择是这样的：

- **选择 1，函数指针**：`let f: fn(i32) -> i32 = add_one;` 是让 `f` 记下“`add_one` 这个函数在哪儿”，所以 `f(5)` 就是 `add_one(5)`，结果是 6。函数指针只能指向一个普通的函数，自己带不了任何东西。
- **选择 2，`impl Fn`**：`apply` 的第二个参数写的是 `impl Fn(i32) -> i32`，意思是“任何接受 `i32`、返回 `i32`、调用时不改自己的东西都行”。传进去的闭包 `|x| x + n` 用到了外面的 `n`（它的值是 10），这就叫捕获，结果是 5 + 10 = 15。
- **选择 3，`Box<dyn Fn>`**：`make_adder` 造出一个闭包，用 `Box` 装起来交给你。`move` 让闭包把 `n` 一起带走，所以它记住了 `n` 的值 10，`adder(5)` 的结果是 15。

最后一段是“标准信封”的用处。`callbacks` 这个 `Vec` 里装了三个 `Box<dyn Fn(i32) -> i32>`：两个是当场写的闭包，一个是 `make_adder(100)` 返回的。它们本来是三种不同的类型，装进同一种“信封”以后，就能放在同一个 `Vec` 里。逐个用 `5` 去调用，依次打印 6、10、105。

| 什么时候用 | C++ 里对应的东西 | Rust 里的选择 |
|------------|---------------|-------------|
| 顶层函数，不捕获任何变量 | 函数指针 | `fn(Args) -> Ret` |
| 接受可调用物的泛型函数 | 模板参数 | `impl Fn(Args) -> Ret`（静态分发） |
| 泛型里写 trait 约束 | `template<typename F>` | `F: Fn(Args) -> Ret` |
| 要存起来、做了类型擦除的可调用物 | `std::function<R(Args)>` | `Box<dyn Fn(Args) -> Ret>` |
| 会修改状态的回调 | 带可变 lambda 的 `std::function` | `Box<dyn FnMut(Args) -> Ret>` |
| 只用一次的回调（用掉就没了） | `std::function`（被移走的） | `Box<dyn FnOnce(Args) -> Ret>` |

> **📖 名词解释**（上面这张表里的词）
> - **可调用物**（callable）：能像函数一样被调用的东西。普通的函数、闭包（C++ 里叫 lambda）都算。
> - **类型擦除**（type erasure）：把“具体是什么类型”这条信息擦掉，只留下“它会做哪些事”。`std::function<int(int)>` 只记得“接受一个 `int`、返回一个 `int`”，不记得里面装的到底是哪个函数、哪种 lambda。
> - **`std::function<R(Args...)>`**：C++ 标准库里一种“什么可调用物都能装”的类型。`Args...` 是各个参数的类型，`R` 是返回值的类型。`int` 是 C++ 的整数类型；Rust 里对应的是 `i32`。
> - **lambda**：C++ 里写闭包的写法，分三段：`[n]`、`(int x)`、`{ return x + n; }`，读作：记住外面的 `n`，接受一个 `int` 的 `x`，返回 `x + n`。
> - **函数指针**（function pointer）：记着“某个函数在哪儿”的便条，可以当值传来传去，以后通过它调用那个函数。Rust 里 `fn(i32) -> i32` 就是“接受 `i32`、返回 `i32`”的函数指针类型；表里的 `fn(Args) -> Ret` 同理。
> - **顶层函数**：不写在任何类或结构体里面的普通函数。
> - **`Fn` / `FnMut` / `FnOnce`**：三张管“怎样调用”的清单，分别表示“调用时不改自己”“调用时可能改自己”“只能调用一次”。
> - **`impl Fn`**：写在参数位置，意思是“这里可以是任何实现了 `Fn` 的东西”。每一种具体类型都单独编译一份，所以它能捕获变量，又没有额外开销。
> - **`Box<dyn Fn>`**：用 `Box`（第 7 章讲过的智能指针）装在堆上的一个“标准信封”，里面可以是任何实现了 `Fn` 的东西。
> - **捕获**（capturing）：闭包把它外面用到的变量“记住”，以后调用时还能用到，这就叫捕获。
> - **`move`**：让闭包把用到的变量一起带走。
> - **单态化**（monomorphization）：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **静态分发**（static dispatch）：编译的时候就定好了去执行哪段代码。
> - **虚表**（vtable）：一张“函数地址表”。用 trait 对象调用方法时，程序要到运行时查这张表，才知道该执行哪一个版本，所以有开销。
> - **取舍**（trade-off）：有得有失：选了一种办法，就要接受它的代价。

> **性能提示**：`impl Fn` 没有额外开销（它会被单态化，和 C++ 模板一样）。`Box<dyn Fn>` 的开销和 `std::function` 一样（要查虚表，还要在堆上分配）。除非你要存放各种各样的可调用物，否则优先用 `impl Fn`。

---

### 容器对照：C++ STL → Rust 的 `std::collections`

先打个比方。

> **💡 生活比喻**
> 找东西有三种办法。`HashMap` 像一排带编号的储物柜：存东西时，拿钥匙算出一个柜子号，东西就放进那一格；取的时候用同一把钥匙再算一遍，直接走到那一格。`BTreeMap` 像一本按拼音排好序的字典：词条是有顺序的，翻到一半就知道要查的词在前半本还是后半本，所以键必须能比大小。`BinaryHeap` 像一个只认“最大那一件”的取件筐：每次只把当前最大的那一件取出来，C++ 的 `std::priority_queue` 默认也是这样。
>
> 对应到程序里：钥匙是键（key）；算柜子号的办法是哈希函数；字典里“按拼音排序”，对应“键能比大小”（`Ord`）；取件筐是最大堆。

下面这张表把 C++ STL 里的容器和 Rust 里对应的类型一个一个对上号：

| C++ STL 容器 | Rust 里对应的写法 | 说明 |
|------------------|----------------|-------|
| `std::vector<T>` | `Vec<T>` | 用法几乎一模一样。Rust 默认会检查下标有没有越界 |
| `std::array<T, N>` | `[T; N]` | 分配在栈上的定长数组 |
| `std::deque<T>` | `std::collections::VecDeque<T>` | 环形缓冲区。在两头添加、取出都很高效 |
| `std::list<T>` | `std::collections::LinkedList<T>` | 在 Rust 里很少用 —— 几乎总是 `Vec` 更快 |
| `std::forward_list<T>` | 没有对应写法 | 用 `Vec` 或者 `VecDeque` |
| `std::unordered_map<K, V>` | `std::collections::HashMap<K, V>` | 默认用 `SipHash`（能抵抗 DoS 攻击） |
| `std::map<K, V>` | `std::collections::BTreeMap<K, V>` | B 树；键是排好序的；要求 `K: Ord` |
| `std::unordered_set<T>` | `std::collections::HashSet<T>` | 要求 `T: Hash + Eq` |
| `std::set<T>` | `std::collections::BTreeSet<T>` | 排好序的集合；要求 `T: Ord` |
| `std::priority_queue<T>` | `std::collections::BinaryHeap<T>` | 默认是最大堆（和 C++ 一样） |
| `std::stack<T>` | 用 `Vec<T>` 配上 `.push()` / `.pop()` | 用不着单独的栈类型 |
| `std::queue<T>` | 用 `VecDeque<T>` 配上 `.push_back()` / `.pop_front()` | 用不着单独的队列类型 |
| `std::string` | `String` | 保证是 UTF-8 编码，结尾不带空字符 |
| `std::string_view` | `&str` | 借来的 UTF-8 字符串切片 |
| `std::span<T>`（C++20） | `&[T]` / `&mut [T]` | Rust 的切片从 1.0 起就是正式的类型 |
| `std::tuple<A, B, C>` | `(A, B, C)` | 有专门的语法，还能拆开取出各项 |
| `std::pair<A, B>` | `(A, B)` | 就是一个有两个元素的元组 |
| `std::bitset<N>` | 标准库里没有对应写法 | 用 `bitvec` crate 或者 `[u8; N/8]` |

**主要区别**：
- Rust 的 `HashMap`/`HashSet` 要求键满足 `K: Hash + Eq` —— 这一条由编译器在类型这一层把关。C++ 则不一样：拿一个不能算哈希的类型当键去用，只会得到一条埋在 STL 深处的模板报错
- 给 `Vec` 用下标取元素（`v[i]`），下标越界时默认会 panic。想要 `Option<&T>` 就用 `.get(i)`；想完全不做越界检查，就用迭代器
- 没有 `std::multimap` 和 `std::multiset` 的对应物 —— 改用 `HashMap<K, Vec<V>>` 或者 `BTreeMap<K, Vec<V>>`

> **📖 名词解释**（上面这张表里的词）
> - **容器**（container）：用来装别的值的类型，比如数组、表、集合。
> - **STL**（Standard Template Library，标准模板库）：C++ 标准库里的现成工具，`std::` 开头的这些容器都在里面。`std::collections` 是 Rust 标准库里放容器的模块。
> - **环形缓冲区**（ring buffer）：一圈固定数目的格子，数据依次往里放，放到头就绕回开头，像一条首尾相接的传送带，所以在两头添加、取出都快。
> - **`LinkedList<T>`（链表）**：每个元素记着“下一个在哪儿”，像寻宝游戏里一站一站的线索。
> - **哈希**（hash）和**哈希函数**：把一段数据换算成一个数字“指纹”的办法，算指纹的函数叫哈希函数。哈希表靠它决定把东西放进哪一格。`SipHash` 是 Rust 的 `HashMap` 默认采用的一种哈希算法。
> - **DoS 攻击**（Denial of Service，拒绝服务攻击）：有人故意塞进大量数据，让程序慢得像卡死。对付哈希表的办法，是造出很多“指纹挤在同一格”的键。`SipHash` 让外人很难事先算出哪些键会撞在一起，所以能抵抗这种攻击。
> - **B 树**（B-tree）：一种按键排好序、一层一层分叉的查找结构。`BTreeMap` 和 `BTreeSet` 用的就是它，所以键始终是有序的。
> - **`Ord`、`Hash` 和 `Eq`**：三张能力清单。`Ord` 是“会比大小”，`Hash` 是“会算出哈希值”，`Eq` 是“会判断两个值相等”。表里写的 `K: Ord`、`T: Hash + Eq`，意思是“键（或者元素）的类型必须实现这几张清单”。
> - **最大堆**（max-heap）：一种每次只把“最大的那一个”交出来的结构。
> - **栈和队列**（stack / queue）：栈像叠盘子，最后放上去的最先拿走；队列像排队，先来的先走。
> - **UTF-8 和空字符结尾**：UTF-8 是一种把文字变成字节的通用编码办法。C 风格的字符串靠结尾的一个 0（空字符）表示“到此为止”；Rust 的 `String` 不这样，它保证是合法的 UTF-8，而且自己记着长度。
> - **切片**（slice）：借来的一段连续内容。`&str` 是借来的一段文字；`&[T]`、`&mut [T]` 是借来的一段 `T`，后一个还能改。
> - **元组**（tuple）和**解构**（destructuring）：元组把几个值按顺序捆在一起，比如 `(A, B, C)`。解构是把捆在一起的值拆开，分别交给几个变量。
> - **越界检查**（bounds check）：下标超出长度，叫越界。Rust 的 `v[i]` 发现越界，默认会让程序 panic。
> - **`Option<&T>`**：盒子里可能有，也可能没有。有这个元素就是 `Some`，里面是指向它的借用；没有就是 `None`。
> - **迭代器**（iterator）：一条传送带，每次吐出一个元素，直到没有为止。
> - **`std::multimap` 和 `std::multiset`**：允许“重复”的版本：`multimap` 里同一个键可以对上好几个值，`multiset` 里同一个值可以出现多次。Rust 用“一个键对应一个 `Vec`”的办法代替，也就是 `HashMap<K, Vec<V>>` 或者 `BTreeMap<K, Vec<V>>`。
> - **`std::bitset<N>` 和 `bitvec`**：`bitset` 是固定 `N` 个比特位的一排开关，每个位置只有 0 和 1 两种状态。标准库里没有对应的东西，所以表里推荐第三方的 `bitvec` crate，或者用 `[u8; N/8]`（长度为 N/8 的字节数组）自己存这些比特位。

---

### 异常安全 → panic 安全

先打个比方。

> **💡 生活比喻**
> 一位会计替你改账本。你关心的是：万一他改到一半病倒了（函数执行到一半出了错），账本会怎样？
>
> - **不抛出**：这位会计从不中途病倒。
> - **强保证**：要么把新账整整齐齐记好，要么账本和动手之前一模一样，绝不会留下一页记了一半的账。
> - **基本保证**：就算中途病倒，账本仍然是一本守着规矩的账本，比如每一页的合计和明细对得上。已经记上去的那几笔可能留着，但他借来的东西都还了，没有东西忘在外面。
>
> 做到强保证有个省事的办法：先在草稿纸上把新账全部算好，两步都没出错，才一次性把新的一页贴进账本。中间哪一步出了错，就直接带着错误报告去找上司，账本一页没动。Rust 的所有权模型让这个办法成了默认做法。
>
> 对应到程序里：会计是函数；病倒是出错；在草稿纸上算，是 `fetch_from_network()?` 和 `validate(new_data)?`，这两步都没碰 `config`；把新的一页贴进去，是 `*config = validated`；带着错误报告去找上司，是 `?` 提前返回。

C++ 把异常安全分成三级（统称 Abrahams guarantees，是按 C++ 专家 David Abrahams 的姓命名的）：

| C++ 里的等级 | 意思 | Rust 里对应的情况 |
|----------|---------|----------------|
| **不抛出**（No-throw） | 函数从不抛出异常 | 函数从不 panic（返回 `Result`） |
| **强保证**（Strong，提交或回滚） | 如果抛出了异常，状态保持不变 | 所有权模型让这件事自然而然 —— `?` 提前返回时，造了一半的值会被丢弃 |
| **基本保证**（Basic） | 如果抛出了异常，不变量仍然成立 | Rust 的默认情况 —— `Drop` 会运行，不会泄漏 |

> **📖 名词解释**（上面这张表里的词）
> - **异常**（exception）和**抛出**（throw）：C++ 处理错误的一种办法。函数出了错，不返回值，而是“把一个错误抛出来”，一路向上传，直到有人接住为止。
> - **异常安全**（exception safety）：一段代码在出异常的时候，数据会不会被弄坏的保证。
> - **提交和回滚**（commit / rollback）：记一笔账的两个结果。“提交”是正式让它生效；“回滚”是把已经动手做的改动全部撤回，恢复成动手之前的样子。
> - **不变量**（invariant）：一条“任何时候都必须成立”的规矩。
> - **泄漏**（leak）：申请来的内存或资源没有归还。
> - **`Result`**：盒子里装着一次操作的成功或失败：成功是 `Ok`，失败是 `Err`。第 9 章讲过。
> - **`Drop`**：Rust 的一张能力清单，内容是“这个值被扔掉时该做哪些收尾工作”，比如把内存还回去。它是自动的：值一离开作用域，这份收尾工作就会运行。

#### Rust 的所有权模型帮了什么忙

```rust
// 白得的强保证 —— 如果 file.write() 失败了，config 保持不变
fn update_config(config: &mut Config, path: &str) -> Result<(), Error> {
    let new_data = fetch_from_network()?; // 出错（Err）→ 提前返回，config 没被碰过
    let validated = validate(new_data)?;   // 出错（Err）→ 提前返回，config 没被碰过
    *config = validated;                   // 只有成功才会走到这里（提交）
    Ok(())
}
```

在 C++ 里，要做到强保证，得靠手动回滚，或者用“先复制再交换”（copy-and-swap）的老办法。在 Rust 里，大多数代码靠 `?` 向上传递错误，默认就做到了强保证。

> **📖 名词解释**
> - **`?`**：第 9 章讲过的写法。结果是 `Err`，就立刻带着错误从当前函数返回；结果是 `Ok`，就把里面的值取出来，接着往下走。
> - **`fetch_from_network` 和 `validate`**：两个假想的函数，一个从网络取数据，一个检查数据合不合格。它们都返回 `Result`，所以后面可以接 `?`。
> - **“先复制再交换”**（copy-and-swap）：C++ 里的一个老办法：先照着原件做一份副本，在副本上把事情全做完，而且没出错，再让副本和原件交换；出了错，把副本一扔，原件一点没动。
> - **`Result<(), Error>`**：要么成功，什么都不带（`Ok(())`）；要么带着一个 `Error` 失败。
> - **`*config = validated`**：`config` 是一个可写借用，`*config` 表示“借来的那个东西本身”，这一句是把它整个换成 `validated`。

#### `catch_unwind` —— Rust 里对应 `catch(...)`

C++ 的 `catch(...)` 能接住任何异常。Rust 里和它最接近的是 `panic::catch_unwind`，它能接住一次 panic，不让它继续往上冲。不过，它很少用得上。

```rust
use std::panic;

// 接住一次 panic（就像 C++ 里的 catch(...)）—— 很少用得上
let result = panic::catch_unwind(|| {
    // 可能会 panic 的代码
    let v = vec![1, 2, 3];
    v[10]  // 会 panic！（下标越界）
});

match result {
    Ok(val) => println!("Got: {val}"),
    Err(_) => eprintln!("Caught a panic — cleaned up"),
}
```

`v[10]` 想取一个只有 3 个元素的数组的第 10 个元素，所以会 panic。`catch_unwind` 接住以后，交回来的是一个 `Result`，于是这段代码走的是 `Err(_)` 这一支。

> **📖 名词解释**
> - **`catch(...)`**：C++ 里“不管抛出什么异常，都接住”的写法。
> - **`catch_unwind`**：标准库里“接住 panic”的函数。交给它一个闭包，闭包里是“可能出事”的代码。没出事，它返回 `Ok(...)`，里面是闭包算出来的值；出了 panic，它返回 `Err(...)`。
> - **`match result { Ok(val) => ..., Err(_) => ... }`**：看看结果是哪一种。`Ok(val)` 是没出事，`val` 是闭包算出来的值；`Err(_)` 是出了 panic，`_` 表示不关心里面装的是什么。
> - **`println!` 和 `eprintln!`**：都是打印一行字。前者打印到正常的输出，后者打印到“错误输出”，专门用来报告错误。所以这里打印的是 `"Caught a panic — cleaned up"`（意思是“接住了一次 panic —— 已经收拾干净了”）。

#### `UnwindSafe` —— 给类型贴上“panic 安全”的标记

`UnwindSafe` 是一张标记用的清单：一个类型实现了它，就等于声明“就算在我身上发生了 panic，我也不会停在坏掉的状态”。`catch_unwind` 要求交给它的闭包带上这份保证。

```rust
use std::panic::UnwindSafe;

// 放在 &mut 后面的类型默认不是 UnwindSafe —— 因为 panic 可能
// 让它们停在“改了一半”的状态
fn safe_execute<F: FnOnce() + UnwindSafe>(f: F) {
    let _ = std::panic::catch_unwind(f);
}

// 如果你已经检查过这段代码，想推翻默认的限制，就用 AssertUnwindSafe：
use std::panic::AssertUnwindSafe;
let mut data = vec![1, 2, 3];
let _ = std::panic::catch_unwind(AssertUnwindSafe(|| {
    data.push(4);
}));
```

放在 `&mut` 后面的类型，默认**不**算 `UnwindSafe`。道理是：panic 可能恰好发生在改到一半的时候，这个值就停在了“改了一半”的状态。上面第一段代码里，`safe_execute` 只接受带 `UnwindSafe` 保证的 `f`，所以它可以直接交给 `catch_unwind`。第二段代码里，闭包要往 `data` 里添加元素，也就是通过 `&mut` 去改它。这样的闭包默认不算 `UnwindSafe`，所以要交给 `catch_unwind`，就得先用 `AssertUnwindSafe` 把它包起来。

> **📖 名词解释**
> - **`&mut`**：可写借用，也就是借来用，还能改里面的内容。
> - **回退**（unwind）：panic 发生以后，程序沿着函数调用的顺序一层一层往回收拾。`UnwindSafe` 名字里的 `Unwind` 就是它。
> - **`safe_execute`**：代码里假想的一个函数。参数 `f` 的条件是 `FnOnce() + UnwindSafe`：它是一个能调用一次、不带参数的可调用物，而且满足 `UnwindSafe`。
> - **`AssertUnwindSafe`**：一个“打包”用的东西。用它包住闭包，等于向编译器保证：“这段代码我检查过，panic 之后就算有东西停在半截状态，也不会出事。”
> - **`let _ = ...`**：把等号右边的结果直接扔掉，不去接它。这里是不去接 `catch_unwind` 的返回值，接住了就接住了，不再做别的处理。

| C++ 的异常写法 | Rust 里对应的写法 |
|-----------------------|-----------------|
| `throw MyException()` | `return Err(MyError::...)`（首选），或者 `panic!("...")` |
| `try { } catch (const E& e)` | `match result { Ok(v) => ..., Err(e) => ... }`，或者用 `?` |
| `catch (...)` | `std::panic::catch_unwind(...)` |
| `noexcept` | `-> Result<T, E>`（错误是值，不是异常） |
| 在栈回退时做 RAII 清理 | panic 回退的过程中会运行 `Drop::drop()` |
| `std::uncaught_exceptions()` | `std::thread::panicking()` |
| `-fno-exceptions` 编译标志 | 在 `Cargo.toml` 的 [profile] 里写 `panic = "abort"` |

> **📖 名词解释**（上面这张表里的词）
> - **`try { } catch (const E& e)`**：C++ 的写法。“先试着做花括号里的事；要是抛出了 `E` 这种类型的异常，就接住它，交给 `e`”。
> - **`panic!` 和 `assert!`**：`panic!` 让程序当场 panic，可以带一句说明；`assert!` 检查一个条件，条件不成立就 panic。
> - **`noexcept`**：C++ 的一个标记，意思是“这个函数保证不抛出异常”。
> - **错误是值**：Rust 把错误当成普通的值（放在 `Err` 里）传来传去，而不是另外准备一套“抛出”的机制。
> - **RAII**（Resource Acquisition Is Initialization，资源获取即初始化）：C++ 的一条做法：把内存、文件这类“用完要还”的资源交给一个对象看管，对象销毁时，资源自动归还。Rust 里对应的是 `Drop`。
> - **栈回退**（stack unwinding）：第 8 章说的“回退”。panic 发生以后，程序沿着函数调用的顺序一层一层往回收拾，每退出一层，这一层该收拾的东西就收拾掉。
> - **`std::uncaught_exceptions()` 和 `std::thread::panicking()`**：一个是 C++ 的函数，问你“现在有没有异常正被抛出、还没接住”；一个是 Rust 的函数，问你“当前这个线程是不是正在 panic”。
> - **`-fno-exceptions`**：C++ 编译器的一个选项，意思是“关掉异常功能”。`panic = "abort"` 是 `Cargo.toml` 里的一项设置：panic 时直接终止程序，不做栈回退。

> **一句话总结**：在 Rust 里，大多数代码用 `Result<T, E>`，而不是异常。所以出错时该怎么走，都明明白白写在代码里，而且能一段一段拼起来用。`panic!` 留给程序里的 bug（比如 `assert!` 检查失败），不用来处理平常的错误。这样一来，“异常安全”在很大程度上根本不是问题 —— 清理工作由所有权系统自动处理。

---

## 把 C++ 迁移到 Rust 的常见做法

这一节把前面讲的对应关系收拢成两样东西：一张速查表，一套迁移的步骤。

### 速查：C++ → Rust 惯用写法对照表

这是一张速查表：左边是 C++ 里常见的写法，右边是 Rust 里地道的写法。

| **C++ 的写法** | **Rust 的惯用写法** | **说明** |
|----------------|---------------|----------|
| `class Derived : public Base` | `enum Variant { A {...}, B {...} }` | 几种情况是固定的，就优先用枚举 |
| `virtual void method() = 0` | `trait MyTrait { fn method(&self); }` | 用在开放的、可以扩展的接口上 |
| `dynamic_cast<Derived*>(ptr)` | `match value { Variant::A(data) => ..., }` | 每种情况都列全了，运行时不会失败 |
| `vector<unique_ptr<Base>>` | `Vec<Box<dyn Trait>>` | 只在真的需要多态时才用 |
| `shared_ptr<T>` | `Rc<T>` 或者 `Arc<T>` | 优先考虑 `Box<T>`，或者直接拥有值 |
| `enable_shared_from_this<T>` | 竞技场模式（`Vec<T>` 加下标） | 彻底消除循环引用 |
| 每个类里都有一个 `Base* m_pFramework` | `fn execute(&mut self, ctx: &mut Context)` | 把上下文当参数传进来，不要存指针 |
| `try { } catch (...) { }` | `match result { Ok(v) => ..., Err(e) => ... }` | 或者用 `?` 来向上传递 |
| `std::optional<T>` | `Option<T>` | 必须用 `match` 处理，不可能忘掉 `None` |
| `const std::string&` 参数 | `&str` 参数 | `String` 和 `&str` 两种都能传 |
| `enum class Foo { A, B, C }` | `enum Foo { A, B, C }` | Rust 的枚举还能带着数据 |
| `auto x = std::move(obj)` | `let x = obj;` | 移动是默认行为，用不着 `std::move` |
| CMake + make + lint | `cargo build / test / clippy / fmt` | 一个工具全包了 |

> **📖 名词解释**（上面这张表里的词）
> - **惯用写法**（idiom）：大家约定俗成、最地道的写法。
> - **继承和 `class Derived : public Base`**：C++ 的类可以继承。这一行的意思是：`Derived`（派生类，也叫子类）是从 `Base`（基类，也叫父类）继承来的。Rust 没有继承。
> - **封闭的集合和开放的接口**：封闭的集合（closed set），是情况就这几种、一眼看得全；开放的（open），是别人以后还能往里加新的类型。枚举适合前者，trait 适合后者。
> - **`virtual void method() = 0`**：C++ 里声明“纯虚函数”的写法：`Base` 只说有这么一个函数，自己不写实现，留给子类去写。Rust 里 `trait MyTrait { fn method(&self); }` 也只是声明一个方法，谁来实现这个 trait，谁就把它写出来。
> - **`dynamic_cast<Derived*>(ptr)` 和 `match`**：`dynamic_cast` 是 C++ 做向下转型的写法，要到运行时才检查指针指的是不是那种子类。Rust 用 `match`（第 6 章的模式匹配）把枚举的每一种情况都列出来处理，不会漏，也不会在运行时失败。
> - **`unique_ptr`、`Box` 和多态**：`unique_ptr` 是 C++ 里“独占所有权”的智能指针，Rust 里对应 `Box`。`vector<unique_ptr<Base>>` 是“一排指向基类的指针”；`Vec<Box<dyn Trait>>` 是“一排 trait 对象”（运行时才知道具体是哪种类型的 trait）。多态（polymorphism）是：同一种调用，作用在不同类型的对象上，会有不同的行为。
> - **`shared_ptr`、`Rc` 和 `Arc`**：`shared_ptr` 是 C++ 的智能指针，几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。Rust 里对应 `Rc<T>`（只能在单个线程里用）和 `Arc<T>`（可以多个线程一起用）。
> - **`enable_shared_from_this<T>` 和循环引用**：这是 C++ 的一种写法，让一个正被 `shared_ptr` 管着的对象，能在自己的成员函数里拿到指向自己的 `shared_ptr`。循环引用（reference cycle）是几样东西互相记着“对方还在用”，结果谁的使用人数都到不了 0，谁都不释放。Rust 这边推荐的替代做法是竞技场模式（arena pattern）：把所有对象放进同一个大容器（一个 `Vec`），由它统一拥有；对象之间不存指向对方的指针，只记“你是容器里的第几号”。
> - **`Base* m_pFramework` 和上下文**：这是“每个类里都存一个指回框架的指针”的写法。做一件事时需要的外部信息，叫**上下文**（context）。Rust 的建议是：要用时把它当参数传进来（`ctx: &mut Context`），用完就还，不要在每个类里都存一个指向它的指针。
> - **`std::optional<T>` 和 `Option<T>`**：盒子里可能有，也可能没有。Rust 的 `Option` 只有 `Some`（有）和 `None`（没有）两种情况，取值必须用 `match` 把两种情况都处理到，所以忘不了 `None`。
> - **`const std::string&` 和 `&str`**：前者是 C++ 里“只读地借用一个字符串”的参数写法。Rust 的 `&str` 参数更灵活：`String`（自己拥有文字的字符串）和 `&str`（借来的一段文字）都能传进去。
> - **`enum class`**：C++ 的一种枚举写法，用里面的值时要带上名字前缀，比如 `Foo::A`。Rust 的 `enum Foo { A, B, C }` 用起来也是 `Foo::A`，而且每个选项还能带着自己的数据。
> - **`std::move` 和 `auto`**：`std::move(obj)` 在 C++ 里写明“把 `obj` 的所有权交出去”；`auto` 让编译器自己推断变量 `x` 的类型。Rust 里移动是默认行为：对会移动的类型来说，`let x = obj;` 这一句就已经把 `obj` 交给了 `x`，用不着再写 `std::move`。
> - **CMake、make、lint 和 Cargo 的几个命令**：CMake 和 make 是 C/C++ 常用的构建工具；lint 是挑出代码里可疑写法的代码检查工具。Rust 这边一个 Cargo 全包了：`cargo build` 编译，`cargo test` 跑测试，`cargo clippy` 做代码检查，`cargo fmt` 格式化代码。

### 迁移策略

1. **从数据类型开始**：先翻译结构体（struct）和枚举 —— 这会逼你先把所有权想清楚
2. **把工厂改成枚举**：如果一个工厂会造出好几种不同的派生类（子类）对象，那它多半应该改成 `enum` 加 `match`
3. **把“万能对象”改成组合起来的结构体**：把相关的字段归拢到各自只管一件事的小结构体里
4. **用借用替换指针**：把存起来的 `Base*` 指针，改成受生命周期约束的借用 `&'a T`
5. **少用 `Box<dyn Trait>`**：只在插件系统和测试替身里用
6. **让编译器给你带路**：Rust 的报错信息非常好 —— 仔细读它们

> **📖 名词解释**
> - **结构体**（struct）和**枚举**（enum）：结构体是把几个相关的值捆在一起的自定义类型；枚举是“多选一”的盒子，只能是其中一种情况。
> - **所有权**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。
> - **工厂**（factory）：把“造对象”这件事交给一个专门的地方去做的写法。调用的人只说“给我造一个”，不用管具体造出来的是哪一种。
> - **万能对象**（god object）：一个什么都管的类，把很多不相干的数据和功能全塞在一起。
> - **组合**（composition）：不靠“继承”往一个类里堆东西，而是把几个各自管一件事的小结构体，作为字段装进一个大的里面，像搭积木。
> - **借用和生命周期标记 `'a`**：借用是向主人借来用一用。`'a` 是给“借用关系能维持多久”做的标记，保证借来的东西还在用时不会被主人扔掉。第 7 章讲过。
> - **插件系统**（plugin system）：允许别人以后再写新的模块，接进你的程序里用。
> - **测试替身**（test double，也叫 mock）：测试时用来顶替真实对象的假对象。它按你事先安排好的内容回答，所以结果可以预料。
