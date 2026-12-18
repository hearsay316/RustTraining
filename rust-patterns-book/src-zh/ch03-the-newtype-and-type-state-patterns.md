# 3. Newtype 模式与类型状态（Type-State）模式 🟡

> **你将学到：**
> - Newtype 模式：把一个已有的类型“套个壳”，变成一个新类型，让编译器在程序运行之前就替你把关，而且不多花一点性能
> - 类型状态模式：让“不按顺序来”的操作连写都写不出来，直接变成编译错误
> - 结合类型状态的 Builder 模式：逼着调用的人按顺序把必填的字段一个一个填好，漏填一项就编译不过
> - Config trait 模式：收拾“泛型参数越来越多、到处重复”的局面（叫“泛型参数爆炸”）

> **📖 名词解释**（先混个眼熟，看不懂没关系，后面还会细讲）
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器（替你检查代码的那个程序）正在逐行检查；运行时是“真正开火炒菜”——程序正在跑。
> - **类型（type）**：给数据贴的“种类标签”。比如 `u32` 是一种整数类型，`String` 是一段自己拥有的文字。
> - **类型安全（type safety）**：靠着这些标签，让编译器能拦住“把一种东西当成另一种东西用”的错误。
> - **零成本 / 零开销（zero-cost / zero-overhead）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。
> - **结构体（struct）**：把一个或几个数据打包在一起组成的一种类型。里面装数据的一个“格子”叫**字段（field）**。
> - **元组结构体（tuple struct）**：字段没有名字、只按位置编号的结构体，写法像 `struct Age(u32);`，里面的东西用 `.0` 来取。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。`Connection<State>` 里的 `State` 就是这样一个空格，叫**类型参数**。
> - **trait（能力清单）**：规定“会做哪些事”的清单。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **`impl` 块**：给某个类型配方法、或者实现某份能力清单的一段代码。

## Newtype：零成本的类型安全

先打个比方。

> **💡 生活比喻**
> 公司登记员工信息，每人交两张一模一样的空白纸条，上面只写一个数：一张是年龄，一张是工号。收表的人只看纸条，根本分不出哪张是哪个——两张都写着“30”，放反了也看不出来。
>
> 后来换了办法：年龄装进贴着“年龄”标签的信封，工号装进贴着“工号”标签的信封。标签只是写给收表的人看的，纸条本身一个字没改，可收表的人一眼就能看出有没有装错。
>
> 对应到程序里：纸条上的数是已有的类型（比如整数类型 `u32`），信封就是 Newtype 造出来的新类型（比如 `Age`），收表的人是编译器。它在“看菜谱”的阶段（编译期）就按标签检查，装错了直接不让通过。

回到技术本身。**Newtype 模式**的做法是：把一个已有的类型，装进一个只有一个字段的元组结构体里，这样造出一个独一无二的类型。新类型和里面原来的类型，在编译器眼里是两种完全不同的东西，所以像“参数顺序填反”这样的 bug（程序错误），编译器在编译期就能抓住。而且运行时不多花一分性能：这个“信封”在内存里的摆法，和里面装的类型一模一样。

```rust
// ============================================================
// 重点：Newtype 模式的基础——把已有的类型装进壳里，造出一个新类型
// ============================================================
// 核心概念：newtype 把一个已有的类型装进一个只有一个格子的结构体
// （叫“元组结构体”，tuple struct）里，造出一个全新的、独一无二的类型。
// 新类型和里面原来的类型，在编译器眼里是两种完全不同的东西，
// 所以“参数顺序填反”这类 bug（程序错误），编译器在程序运行之前（编译期）
// 就能抓住。而且运行时不多花一分性能：这个壳在内存里的摆法，和里面的类型一模一样。

// 不用 newtype —— 很容易搞混：
// ↓ 前两个参数都是 String（文字），后两个都是 u32（整数），编译器分不出谁是谁
fn create_user(name: String, email: String, age: u32, employee_id: u32) { }
// create_user(name, email, age, id);  —— 可要是把 age 和 id 的位置换了呢？
// create_user(name, email, id, age);  —— 照样能编译通过，但其实是个 BUG（程序错误）

// 用 newtype —— 编译器就能抓住错误：
// ↓ 下面四个结构体各是一种独一无二的类型，哪怕里面装的东西类型一样
struct UserName(String);   // → 这种“元组结构体”的字段没有名字，要用 .0 来取；运行时不多花性能
struct Email(String);
struct Age(u32);
struct EmployeeId(u32);

// ↓ 现在每个参数都有自己的类型，编译器会逼着你按正确的顺序填
fn create_user(name: UserName, email: Email, age: Age, id: EmployeeId) { }
// create_user(name, email, EmployeeId(42), Age(30));
// ❌ 编译错误：这里应该给一个 Age，你给的却是 EmployeeId
```

### 给 Newtype 实现 `impl Deref`：很方便，但有坑

Newtype 这层“壳”（比喻里的信封）还有一个诱人的便利：你可以让它“免费”用上壳里面那个类型的所有方法。先打个比方。

> **💡 生活比喻**
> 上一节的信封，外面贴着标签，收表的人只认标签。可要是你再加一条规矩：“在信封上找不到要的东西，就拆开信封，直接拿里面的东西用”，会怎么样？别人手里拿着的是“Email”信封，却能把它当成一张普通的纸条，随便裁、随便剪。裁下来的纸条上已经没有“Email”这个标签了，“里面一定是合格的邮箱”这个保证也就没人管了。
>
> 对应到程序里：“拆信封”就是实现 `Deref`（解引用）；被随便用的“纸条”是壳里面包着的类型，这里是 `&str`（一段借来用的文字）；“里面一定是合格的邮箱”这种规矩，叫**不变式**。

回到技术本身。给 newtype 实现 `Deref`，它就能被自动转换成内部类型的引用（专业叫法：**强制转换**，coerce）。于是你不用自己写一行代码，就“免费”得到了内部类型的所有方法：

```rust
// ============================================================
// 重点：给 Newtype 实现 Deref——让它能自动“拆壳”，借用里面类型的全部方法
// ============================================================
// 核心概念：Deref 是一份能力清单（trait，完整名字 std::ops::Deref），
// 规定“怎样解引用”（顺着引用摸到里面的东西）。
// 给 Email 实现它以后，你在 Email 上找一个它自己没有的方法时，
// 编译器会自动调用 deref() 拿到里面的 &str，再到 &str 上去找这个方法。
// 这个自动拆壳的动作叫“解引用强制转换”（deref coercion）。
//
// 好处：newtype 不用自己写，就“免费”得到了里面类型的所有方法。
// 代价：你这层壳的防线被削弱了——里面类型的每一个方法都能被外面调用到，
// 哪怕你根本不想给别人用。

use std::ops::Deref;  // → 把 Deref 这份能力清单拿进来；它要求你实现一个 deref 方法

struct Email(String);

impl Email {
    // ↓ 构造函数（专门用来造出 Email 的函数）：收一段文字，返回“成功或失败”
    //   成功（Ok）时装着一个检查过的 Email，失败（Err）时装着一句错误信息
    fn new(raw: &str) -> Result<Self, &'static str> {
        // ↓ contains('@') 检查这段文字里有没有 @，结果是“有”（true）或“没有”（false）
        if raw.contains('@') {
            // ↓ to_string() 把借来的文字（&str）复制成一份自己拥有的文字（String）
            //   再用 Email(...) 把它装进壳里，造出一个 Email
            Ok(Email(raw.to_string()))
        } else {
            Err("invalid email: missing @")
        }
    }
}

// ↓ 这一行是给 Email 实现 Deref 这份能力清单
//   type Target = str 是在填一个空格（关联类型）：拆壳以后露出来的是 str，不是 String
impl Deref for Email {
    type Target = str;
    // ↓ deref 方法：把里面的文字借出来给人看（返回 &str，只能读，拿不走）
    //   self.0 是壳里的第 0 个格子，装着一个 String；
    //   &self.0 是“借它来看”的引用，会被自动当成 &str 来用
    fn deref(&self) -> &str { &self.0 }
}

// 现在 Email 会自动拆壳成 &str：
// ↓ unwrap()：成功就把 Ok 里的值取出来；要是失败了，程序当场报错停下（panic）
let email = Email::new("user@example.com").unwrap();
// ↓ email.len()：Email 自己没有 len 这个方法 → 自动拆壳成 &str → 调用文字的 len()
// → len() 返回字节的数量（类型是 usize），这里是通过 Deref 的自动转换间接调到的
println!("Length: {}", email.len()); // 通过 Deref 调用了 str 的 len
```

这很方便——但它实际上在你的 newtype 抽象边界上**凿了一个洞**：因为目标类型上的*每一个*方法，都会在你的包装类型上变得可调用。

> **📖 名词解释**
> - **包装类型 / 内部类型**：包装类型就是 newtype 这层壳（代码里的 `Email`）；内部类型是壳里面包着的那个类型（代码里的 `String`）。
> - **`Deref`**：一份能力清单，规定“怎样顺着引用摸到它指着的东西”，这个动作叫**解引用**（deref）。
> - **解引用强制转换（deref coercion）**：编译器自动多做一步“拆壳”。在一个类型上找不到某个方法时，它自动调用 `deref()`，换到里面那一层再找。
> - **目标类型（target type）**：拆壳以后露出来的类型，由代码里的 `type Target = str` 指定。
> - **方法（method）**：挂在某个类型上的函数，用 `.名字()` 的写法调用，比如 `email.len()`。
> - **引用 / 借用（reference / borrow）**：向值的主人借来用一用，借到手的“凭证”就是引用。写成 `&T` 的是只读借用，写成 `&mut T` 的是可写借用。
> - **`String` 和 `&str`**：`String` 是你自己拥有的一段文字，可以改、可以加长；`&str` 是借着看的文字，只能读，拿不走。
> - **`Result`、`Ok`、`Err`、`unwrap`**：`Result` 表示一次操作的成功或失败。成功是 `Ok`（装着结果），失败是 `Err`（装着错误信息）。`unwrap` 直接把 `Ok` 里的结果拿出来；要是里面是 `Err`，程序当场报错停下，这叫 **panic**。
> - **构造函数（constructor）**：专门用来造出某个类型的值的函数，代码里叫 `new`。`Email` 的“必须包含 @”检查就是在这里做的。
> - **关联类型（associated type）**：能力清单里留的一个空格，用来写明“结果是哪种类型”。
> - **`Self`**：在 `impl` 块里代表“当前这个类型自己”的简写。
> - **不变式（invariant）**：一个值必须永远满足的规矩，比如“`Email` 里必须有 @”。要是别人能绕开壳直接改里面，这条规矩就保不住了。
> - **抽象边界（abstraction boundary）**：你这层壳划出的界线。界线里面是你的私事，外面的人只该看到你愿意给的东西。

#### 什么时候适合用 `Deref`

`Deref` 并不是一律不能用。下面三种情况，用它就没有问题：

| 场景 | 示例 | 为什么没问题 |
|----------|---------|---------------|
| 智能指针做的包装器 | `Box<T>`、`Arc<T>`、`MutexGuard<T>` | 这种包装器存在的目的，本来就是让自己用起来就像 `T` 一样 |
| 透明的“薄”包装器 | `String` → `str`、`PathBuf` → `Path`、`Vec<T>` → `[T]` | 包装器本身就是在目标类型上多加了一点东西（它是目标类型的**超集**），全部给出来也不心疼 |
| 你的 newtype 确实就是内部类型 | `struct Hostname(String)`，而且你总是想用上全部的字符串操作 | 反正你也不打算限制别人怎么用它，限制 API 不会带来任何价值 |

> **📖 名词解释**
> - **智能指针**：带额外管理功能的收纳盒，比如自动清理、数有几人在用。
> - **`Box<T>` / `Arc<T>` / `MutexGuard<T>`**：三种智能指针。`Box` 把东西放到堆（仓库）里，自己只留一张“东西在哪里”的记录；`Arc` 让几个人共用一件东西，上面记着“现在有几人在用”；`MutexGuard` 是给 `Mutex`（一间一次只能进一个人的房间）上锁以后拿到的凭证，交还它就自动开锁。
> - **超集（superset）**：把对方的内容全部包含进来、自己还多出一些东西的那一方。
> - **`PathBuf` / `Path`、`Vec<T>` / `[T]`**：同样是“自己拥有的版本 / 借来用的版本”，前一组管文件路径，后一组管一串元素。它们和 `String` → `str` 的关系一样。
> - **主机名（hostname）**：网络上一台机器的名字，比如 `example.com`。
> - **API**：别人使用你写的代码时看到的那一面，比如能调用哪些方法。**限制 API** 就是有意只给出一部分方法。

#### 什么时候 `Deref` 反而成了坏写法（反模式）

下面三种情况，实现 `Deref` 就是在给自己挖坑：

| 场景 | 问题 |
|----------|---------|
| **带不变式的领域类型** | `Email` 能解引用成 `&str`，于是调用的人可以用 `.split_at()`（从指定位置切成两段）、`.trim()`（去掉两头的空白）等方法——这些方法都不保证“必须包含 @”这条不变式。要是有人把裁剪过的 `&str` 存下来，再拿它重新构造一个值，不变式就丢了。 |
| **你希望限制 API 的类型** | 给 `struct Password(String)` 加上 `Deref<Target = str>`，会把 `.as_bytes()`（把文字变成一串字节）、`.chars()`（一个一个取出字符）、`Debug` 输出（调试时把内容打印出来）都泄漏出去——这些恰好是你想藏起来的东西。 |
| **虚假的继承** | 用 `Deref` 让 `ManagerWidget` 自动解引用成 `Widget`，来模仿面向对象编程（OOP）里的继承。这是明确不推荐的做法——参见 Rust API 指南（C-DEREF）。 |

> **📖 名词解释**
> - **领域类型（domain type）**：代表你的程序所处理的那摊业务里某个概念的类型，比如“邮箱”“密码”。这摊业务就是**领域（domain）**。
> - **反模式（anti-pattern）**：看起来行得通、其实公认不该这么用的写法。
> - **OOP 继承（inheritance）**：面向对象编程（OOP）里，一个“类”可以自动拥有另一个类的字段和方法。`ManagerWidget`、`Widget` 是假设的两个类名。

> **经验法则**：如果你的 newtype 存在的目的，是*增加类型安全*或者*限制 API*，那就不要实现 `Deref`。如果它存在的目的，是在保留内部类型全部方法的同时*增加能力*（比如智能指针），那么 `Deref` 是正确的选择。

#### `DerefMut`：风险翻倍

要是你连 `DerefMut` 也实现了，调用的人就可以直接*修改*里面的值，你在构造函数里做的任何验证都会被绕过：

```rust
// ============================================================
// 重点：DerefMut——风险加倍，因为它允许别人直接改壳里的东西
// ============================================================
// 核心概念：DerefMut（完整名字 std::ops::DerefMut）是 Deref 的“可修改”版本。
// 实现它以后，别人可以直接拿到里面那个值的可写借用（&mut 引用），
// 于是构造函数里做的所有检查都被绕开了，想写什么值就写什么值。

use std::ops::{Deref, DerefMut};  // → 同时引入“只读拆壳”和“可写拆壳”两份能力清单

struct PortNumber(u16);

impl Deref for PortNumber {
    type Target = u16;
    // ↓ deref 给出只读借用：别人可以看里面的数，但改不了
    fn deref(&self) -> &u16 { &self.0 }
}

impl DerefMut for PortNumber {
    // ↓ deref_mut 给出可写借用（&mut u16）：别人可以直接改写里面的数
    //   返回 &mut self.0，等于把壳里那个格子整个交出去让人随便改
    fn deref_mut(&mut self) -> &mut u16 { &mut self.0 }
}

let mut port = PortNumber(443);
// ↓ *port = 0：先通过 deref_mut 拿到可写借用，再把里面的数改成 0
// ⚠️ 所有检查都被绕过了——如果 PortNumber 有“必须大于 0”的规矩（不变式），这一刻它已经被破坏
// → 编译器完全察觉不到，因为类型系统不懂你的业务规矩（领域不变式）
*port = 0; // 绕过了所有检查 —— 现在这是一个无效的端口号
```

只有当内部类型没有需要保护的不变式时，才去实现 `DerefMut`。

> **📖 名词解释**
> - **`DerefMut`**：`Deref` 的“可写”版本。它让调用的人拿到里面那个值的可写借用（`&mut` 引用），于是可以直接改写。
> - **`u16` / 端口号**：`u16` 是一种整数类型。端口号（port）是程序在网络上和别人通信时用的一个编号。

#### 更推荐的做法：显式委托

当你只想要内部类型的*部分*方法时，请显式委托。意思是：不拆信封，改成在信封上开一个小窗口。

> **💡 生活比喻**
> 信封不拆开。你在信封上开一个服务小窗，旁边挂一块牌子，只写几项服务：“读出内容”“数一数有多长”“看 @ 后面是什么”。想用信封里那张纸条的人，只能点牌子上的项目；每一项都由信封里的纸条自己去办。
>
> 对应到程序里：信封是 newtype（`Email`），里面的纸条是内部类型（`String`），牌子上的服务项就是你亲手写出来的那几个方法。牌子上没写的，谁也点不了。

```rust
// ============================================================
// 重点：显式委托（explicit delegation）——比 Deref 更安全的做法
// ============================================================
// 核心概念：不用 Deref 把所有方法都放出去，而是亲手给 newtype 写几个方法，
// 只写你真正想给外面用的那几个。每个方法里面，再去调用里面类型的对应方法
// （这个“转交别人去做”的动作叫委托）。
// 这样哪些方法能用、哪些不能用，全由你说了算——没写的方法，外面根本调不到。

struct Email(String);

impl Email {
    // ↓ 构造函数：先检查，通过了才造出 Email；结果是“成功或失败”
    fn new(raw: &str) -> Result<Self, &'static str> {
        if raw.contains('@') { Ok(Email(raw.to_string())) }
        else { Err("missing @") }
    }

    // 只把有意义的方法交出去：
    // ↓ as_str：把里面的文字借出来给人看，只能读，改不了
    pub fn as_str(&self) -> &str { &self.0 }
    // ↓ len：转交给里面文字自己的 len 去算，返回字节的数量（usize）
    pub fn len(&self) -> usize { self.0.len() }
    // ↓ domain：取出 @ 后面的那一段（也就是域名）
    //   split('@') 用 @ 把文字切成几段；nth(1) 取其中第 2 段（从 0 数起）
    //   unwrap_or("")：要是取不到，就给一段空文字，免得程序报错停下
    pub fn domain(&self) -> &str {
        self.0.split('@').nth(1).unwrap_or("")
    }
    // .split_at()、.trim()、.replace() 这些方法没有写出来，所以外面调不到
    // 这样就保住了 Email 的规矩（不变式）：必须包含 @
}
```

#### Clippy 与生态系统

- **`clippy::wrong_self_convention`** 这条检查可能会被触发：当 `Deref` 强制转换导致方法解析出人意料时（例如 `is_empty()` 解析到了内部类型的版本，而不是你想要覆盖的那个版本）。
- **Rust API 指南**（C-DEREF）指出：*“只有智能指针才应该实现 `Deref`。”* 把它当成一条强有力的默认规则；只有在理由充分时才偏离它。
- 如果你需要 trait 兼容性（例如把 `Email` 传给一个期望 `&str` 的函数），考虑改成实现 `AsRef<str>` 和 `Borrow<str>`——它们是显式转换，不会有自动强制转换带来的意外。

> **📖 名词解释**
> - **生态系统（ecosystem，常简称“生态”）**：围绕一门语言发展出来的各种工具和代码库，以及大家慢慢形成的习惯。
> - **Clippy**：Rust 官方的一个代码检查工具（装 Rust 时通常一起装上）。它会读你的代码，指出可疑的写法并给出建议。
> - **`clippy::wrong_self_convention`**：Clippy 的一条检查规则，名字的意思是“`self` 参数的写法不合惯例”。有的方法名约定了 `self` 该怎么传，传得不对它就提醒。
> - **方法解析（method resolution）**：编译器决定“这个 `.名字()` 到底调用的是哪一个方法”的过程。**覆盖（override）** 是指：你也给 newtype 写了一个同名方法，想用它顶替内部类型的那个。
> - **Rust API 指南（Rust API Guidelines）**：Rust 社区整理的一套写库的建议，C-DEREF 是其中一条的编号。
> - **trait 兼容性**：你的类型能不能直接放进“要求有某份能力清单”的位置上去用。
> - **`AsRef<str>` / `Borrow<str>`**：标准库里的两份能力清单，意思是“我可以交出一个 `&str`”。只有你亲口调用时才转换，不像 `Deref` 那样自动发生。

#### 决策矩阵

决策矩阵（decision matrix）就是把几个问题按顺序排好，你一路回答“是”或“否”，最后落到一个结论上。下面这张图就是，从第一行的问题开始，顺着箭头走：

```text
你是否希望内部类型的所有方法都可调用？
  ├─ 是 → 你的类型是否维护不变式或限制 API？
  │    ├─ 否  → impl Deref ✅  (智能指针 / 透明包装器)
  │    └─ 是 → 不要 impl Deref ❌ (不变式会泄漏)
  └─ 否  → 不要 impl Deref ❌  (改用 AsRef / 显式委托)
```

### 类型状态模式：让编译器逼你按顺序来

**类型状态（type-state）模式**利用类型系统，强制各种操作按正确的顺序发生（这套必须遵守的顺序，也叫协议，protocol）。它做到的地步是：非法的状态**无法表达**——不是“运行时会被拦下”，而是你连写都写不出来。

先打个比方。

> **💡 生活比喻**
> 去办事大厅办事，要过三个窗口，顺序不能乱。规矩是：每个窗口都会**收走**你手里的单子，再发一张新的给你。第一个窗口收申请表，发“受理单”；第二个窗口只认受理单，收走它，发“领取凭证”；第三个窗口只认领取凭证。
>
> 你没法拿着申请表直接冲到第三个窗口，因为那里只认领取凭证。你也没法拿着受理单再回去排第二个窗口，因为受理单早就被收走了。
>
> 对应到程序里：三种单子是三种不同类型的连接——`Connection<Disconnected>`、`Connection<Connected>`、`Connection<Authenticated>`；三个窗口是代码里三块分开的 `impl`；“收走旧单、发给新单”就是每个转换方法都拿走 `self`、再返回一个新类型；只认单子的“窗口人员”是编译器，它在看菜谱的阶段（编译期）就检查你手里拿的是哪一种单子。

下面这张状态图画出了：一个网络连接要经过哪几步，哪几步走不通。

```mermaid
stateDiagram-v2
    [*] --> Disconnected: new()
    Disconnected --> Connected: connect()
    Connected --> Authenticated: authenticate()
    Authenticated --> Authenticated: request()
    Authenticated --> [*]: drop

    Disconnected --> Disconnected: ❌ request() 无法编译
    Connected --> Connected: ❌ request() 无法编译
```

> 每次转换都*拿走*（消费）`self`，并返回一个新类型——编译器强制执行有效的顺序。

图要这样看：上面几行是走得通的路。`new()` 造出连接，这时是“未连接”（`Disconnected`）；`connect()` 之后变成“已连接”（`Connected`）；`authenticate()` 之后变成“已认证”（`Authenticated`）；在“已认证”状态下可以一次又一次地 `request()`（发请求）；最后 `drop`（扔掉）结束。最后两行带 ❌ 的是说：在前两个状态下调用 `request()`，根本编译不过。

```rust
// ============================================================
// 重点：类型状态模式（Type-State Pattern）——让编译器逼你按状态机的顺序走
// ============================================================
// 核心概念：把“现在处在哪个状态”写进类型参数里。每个状态只在自己那一块
// impl 里列出允许用的方法。想换到下一个状态，就得把旧状态的连接交出去
// （方法拿走 self），换回来一个新类型的连接——旧的被 move 走了，再用不了。
// 不该做的操作直接变成编译错误，运行时不多花一分性能。
//
// 四个关键点：
//   1. PhantomData<State> —— 一个不占内存的标记，只负责“告诉编译器状态是谁”
//   2. 状态类型（Disconnected / Connected / Authenticated）—— 三个不占内存的标记类型
//   3. 分状态的 impl 块 —— 只有处在某个特定状态时，那一块里的方法才存在
//   4. 拿走 self 的转换 —— 比如 fn connect(self) -> Connection<Connected>

// 要解决的问题：一个网络连接必须按下面的顺序来：
// 1. 创建
// 2. 建立连接
// 3. 完成认证（证明自己是谁）
// 4. 然后才能用它发请求
// 如果还没 authenticate() 就调用 request()，应该直接报编译错误。

// --- 状态标记（零大小类型：不占内存的类型） ---
// ↓ 这三个结构体一个字段都没有（叫“单元结构体”）：编译期存在，运行时消失
struct Disconnected;
struct Connected;
struct Authenticated;

// --- 带状态参数的 Connection ---
// ↓ <State> 是泛型的类型参数（一个空格），这里填的是“连接现在的状态”
//   _state: PhantomData<State> —— PhantomData 不占内存，
//   只是让编译器知道这个结构体和 State 这个类型“有关系”
//   （变型检查和 drop 检查会用到这条信息）
struct Connection<State> {
    address: String,
    _state: std::marker::PhantomData<State>,
}

// 只有“未连接”的连接才能 connect：
// ↓ impl Connection<Disconnected>：这一块 impl 只在状态是 Disconnected 时管用。
//   也就是说，new() 和 connect() 只有在 Connection<Disconnected> 上才存在
impl Connection<Disconnected> {
    // ↓ new 构造函数：收下一个地址，造出一个 Connection<Disconnected>
    fn new(address: &str) -> Self {
        Connection {
            address: address.to_string(),
            // ↓ PhantomData 不占内存、也没有数据，所以直接写它的名字就行（惯用写法）
            _state: std::marker::PhantomData,
        }
    }

    // ↓ connect 把 self 整个拿走（按值接收），交回一个 Connection<Connected>
    //   “拿走”的意思是：旧的“未连接”连接被 move 了，以后再用它，编译器就报错
    fn connect(self) -> Connection<Connected> {
        println!("Connecting to {}...", self.address);
        Connection {
            address: self.address,
            _state: std::marker::PhantomData,
        }
    }
}

// 只有“已连接”的连接才能 authenticate：
impl Connection<Connected> {
    // ↓ authenticate(self, token) -> Connection<Authenticated>
    //   同样拿走 self，把状态推进到“已认证”
    fn authenticate(self, _token: &str) -> Connection<Authenticated> {
        println!("Authenticating...");
        Connection {
            address: self.address,
            _state: std::marker::PhantomData,
        }
    }
}

// 只有“已认证”的连接才能发请求：
impl Connection<Authenticated> {
    // ↓ request(&self, path) -> String：注意这里是 &self（借来用用），不拿走 self。
    //   因为“已认证”是最后一站，可以一次又一次地调用 request
    fn request(&self, path: &str) -> String {
        // ↓ format! 是一个宏（会写代码的代码）：把文字拼成想要的样子，返回一个新的 String
        format!("GET {} from {}", path, self.address)
    }
}

fn main() {
    // ↓ Connection::new 返回的是 Connection<Disconnected>
    let conn = Connection::new("api.example.com");
    // conn.request("/data"); // ❌ 编译错误：Connection<Disconnected> 上根本没有 `request` 这个方法

    // ↓ connect() 拿走旧的 conn，交回一个 Connection<Connected>，还用 conn 这个名字接住
    let conn = conn.connect();
    // conn.request("/data"); // ❌ 编译错误：Connection<Connected> 上也没有 `request` 这个方法

    // ↓ authenticate() 再拿走一次，推进到 Connection<Authenticated>
    let conn = conn.authenticate("secret-token");
    let response = conn.request("/data"); // ✅ 到这一步才能用
    println!("{response}");
}
```

> **核心洞见**：每次状态转换都*消费* `self`，并返回一个新类型。
> 转换以后，你没法再用旧状态——编译器会强制做到这一点。
> 而且零运行时开销——`PhantomData` 是零大小的，状态信息在编译期就被擦掉了。

> **📖 名词解释**
> - **类型系统（type system）**：Rust 里关于“有哪些类型、它们各自能怎么用”的一整套规则。
> - **状态机（state machine）**：一本进度记录册，记着“做到第几步了”。每一步叫一个**状态**，从一步走到下一步叫**状态转换**。
> - **所有权 / move（移动）**：每个值都有唯一的主人。主人把它整个交出去（move）以后，自己就不能再用它。代码里 `connect(self)` 这种把 `self` 直接写进参数的写法，就是“把旧的连接整个拿走”，专业说法叫**消费** `self`。
> - **`PhantomData`**：Rust 自带的一个标记类型。它像一张不占地方的标签，只告诉编译器“这个结构体和 `State` 这个类型有关系”，自己一个字节都不占。
> - **零大小类型（zero-sized type）**：不占任何内存的类型。编译的时候它存在，程序跑起来以后它就消失了。
> - **单元结构体（unit struct）**：一个字段都没有的结构体，比如 `struct Connected;`。
> - **变型 / drop 检查**：编译器针对泛型做的两项检查。这里不用弄懂，只要记住：`PhantomData` 会让编译器把 `State` 考虑进去。
> - **认证（authentication）与请求（request）**：认证是证明“你是谁”，比如登录时出示密码（代码里的 token，令牌，就是证明身份的一串文字）；请求是连上对方、证明身份以后，向对方要一样东西。
> - **宏（macro）**：会写代码的代码，名字后面带 `!`。代码里的 `println!` 把文字打印到屏幕上，`format!` 把文字和值拼成一段新的文字。

**与 C++/C# 对比**：在 C++ 或 C# 中（这是另外两种编程语言），你会用运行时检查（`if (!authenticated) throw ...`）来强制执行这一点——好比所有人拿的都是同一种单子，只能等顾客到了窗口，每次都问一句“认证过了吗”，没认证就把人赶出去（`throw` 是这两种语言里报错、打断正常流程的写法）。Rust 的类型状态模式将这些检查移到了编译期——非法状态在类型系统中根本无法表达。

### 结合类型状态的 Builder（构建器）模式

类型状态的思路前面已经讲过：把“现在处在哪一步”记在类型上，每一步只允许做该做的事。这一节看一个很实际的用法——**一个强制要求必填字段的构建器**：该填的没填齐，程序就通不过编译。

> **📖 名词解释**
> - **Builder（构建器）模式**：造一个复杂的东西时，不一口气写完，而是先拿到一个“半成品”，一栏一栏往里填，最后一步再“组装”出成品。就像填表：先领一张空表，一栏一栏填，填完再交上去。
> - **字段（field）**：表里的一个栏目。**必填字段**不填，这张表就不算数；**可选字段**不填也行，会自动用默认值。
> - **`Option`**：一个“可能有、也可能没有”的盒子。有东西时是 `Some`，没有时是 `None`。
> - **`unwrap()`**：把 `Option` 盒子里的东西直接拿出来。盒子要是空的，程序会当场出错停掉。所以只有确定“盒子不空”的地方才能用它。
> - **`impl` 块**：给某个类型配方法的一段代码。方法写在哪个 `impl` 块里，就只有哪个类型能用。
> - **链式调用**：用点号把好几步连在一行，前一步交出来的东西直接交给下一步，像接力赛一棒接一棒。
> - **编译期 / 运行时**：编译期是程序还没跑、编译器正在检查代码的时候（像做饭前先看菜谱）；运行时是程序真正跑起来的时候（真正开火炒菜）。

先打个比方。

> **💡 生活比喻**
> 去办事大厅办一张证。进门先领一张空白申请表，表的右上角盖着一个“进度章”，空表上的章是“还缺姓名”。
>
> 1 号窗口只收盖着“还缺姓名”章的表。你填上姓名，窗口把旧表收走，递回来一张盖着“还缺端口”章的新表。2 号窗口只收“还缺端口”的表，办完递回盖着“填齐了”章的表。只有盖着“填齐了”章的表，才能交到出件窗口换成证件。
>
> 想跳过 1 号窗口，拿着“还缺姓名”的表直接去 2 号？那边的办事员根本不受理——不是口头提醒你一句，而是“对你这种表，压根没有这项业务”。
>
> 对应到程序里：申请表是 `ServerConfig`；进度章是尖括号里的状态类型 `NeedsName`、`NeedsPort`、`Ready`；每个窗口是一个 `impl` 块，窗口能办的业务就是里面写的方法；“收走旧表、递回新表”就是方法拿走旧的 `self`，返回一个新状态的表；最后换到的证件是 `Server`。查章的人是编译器，而且是在程序运行之前就查完。

下面是代码。重点看三个 `impl` 块的开头：每个块只属于一种“章”，所以块里的方法也只有那种状态的表才能用。

```rust
// ============================================================
// 结合类型状态的 Builder 模式 —— 编译期强制必填字段的填写顺序
// ============================================================
// 核心思路：把“还缺哪些字段”记在类型上。每个必填字段都配一个专门填它的方法
// （叫 setter，设置器），而且只放在特定的 impl 块里；调用之后表的“章”变了，
// 下一个字段的方法才被解锁。
// build() 只在 Ready（填齐了）这个状态下存在——漏掉任何一个必填字段，编译都通不过。

use std::marker::PhantomData;

// 必填字段的标记类型：NeedsName（还缺姓名）、NeedsPort（还缺端口）、Ready（填齐了）
// ↓ 这些都是零大小标记类型（不占内存，只给编译器看），代表“现在填到哪一步了”
struct NeedsName;
struct NeedsPort;
struct Ready;

// ↓ <State> 这个泛型参数（模板里的空格）代表“现在填到哪一步”
struct ServerConfig<State> {
    name: Option<String>,        // → 装在 Option 盒子里：这一栏可能填了，也可能还没填
    port: Option<u16>,
    max_connections: usize, // 可选字段：不填就用默认值
    _state: PhantomData<State>,
}

// ↓ 盖着 NeedsName 章（还缺姓名）的表：只有 new()（领空表）和 name()（填姓名）能用
impl ServerConfig<NeedsName> {
    fn new() -> Self {
        ServerConfig {
            name: None,
            port: None,
            max_connections: 100,  // → 默认值：不填就是 100
            _state: PhantomData,
        }
    }

    // ↓ name(self, name) -> ServerConfig<NeedsPort>
    //   旧表被收走（self 交出去了），递回来一张盖着 NeedsPort 章的新表，这时才解锁 port()
    fn name(self, name: &str) -> ServerConfig<NeedsPort> {
        ServerConfig {
            name: Some(name.to_string()),
            port: self.port,
            max_connections: self.max_connections,
            _state: PhantomData,
        }
    }
}

// ↓ 盖着 NeedsPort 章（还缺端口）的表：只有 port() 能用
impl ServerConfig<NeedsPort> {
    // ↓ port(self, port) -> ServerConfig<Ready>
    //   填上端口后，换成盖 Ready 章（填齐了）的表，这才解锁 build()
    fn port(self, port: u16) -> ServerConfig<Ready> {
        ServerConfig {
            name: self.name,
            port: Some(port),
            max_connections: self.max_connections,
            _state: PhantomData,
        }
    }
}

// ↓ 盖着 Ready 章（填齐了）的表：填可选字段的方法和 build() 都能用
impl ServerConfig<Ready> {
    // ↓ max_connections(mut self, n) -> Self：self 被整个拿进来，而且允许修改（mut），改完再交回去
    //   交回去的还是 Ready 状态的表（Self 指“这个类型自己”），所以能用点号接着往下写（链式调用）
    fn max_connections(mut self, n: usize) -> Self {
        self.max_connections = n;
        self
    }

    // ↓ build(self) -> Server：把表收走（self 被消费），交出最终成品 Server
    //   unwrap() 从 Option 盒子里取值——这里保证取得出来，因为只有 Ready 状态才有 build()，
    //   而能走到 Ready，name 和 port 就都已经填过了
    fn build(self) -> Server {
        Server {
            name: self.name.unwrap(),
            port: self.port.unwrap(),
            max_connections: self.max_connections,
        }
    }
}

struct Server {
    name: String,
    port: u16,
    max_connections: usize,
}

fn main() {
    // 必须先填 name，再填 port，然后才能 build：
    // ↓ 一行连着写（链式调用）：new() 给出 NeedsName 状态，name() 变成 NeedsPort，port() 变成 Ready
    let server = ServerConfig::new()
        .name("my-server")
        .port(8080)
        .max_connections(500)
        .build();

    // ServerConfig::new().port(8080); // ❌ 编译错误：盖着 NeedsName 章的表上，根本没有 port 这个方法
    // ServerConfig::new().name("x").build(); // ❌ 编译错误：盖着 NeedsPort 章的表上，根本没有 build 这个方法
}
```

**为什么这样写**：`build()` 里直接用了 `unwrap()`，看上去有点冒险。其实很安全：`build()` 只存在于 `Ready` 这个状态下，而要走到 `Ready`，只有一条路——先调 `name()`，再调 `port()`，这两个方法刚好把两个必填字段填上。所以轮到 `build()` 时，两个盒子保证不是空的。“漏填”这种错，在编译期就被拦下了，根本轮不到运行时才发现。

还有一处值得留意：`name()` 和 `port()` 的第一个参数都是 `self`，不是借用。旧表被收走以后，你手里只剩新状态的表，想拿旧表再用一次也不行。

***

## 案例研究：类型安全的连接池

真实写的软件里，只要用到数据库，就离不开**连接池**。池子里的每一条连接，都会在几个明确规定的状态之间流转。下面看类型状态模式怎样在一个能用在真实产品里的连接池中强制正确性：

> **📖 名词解释**
> - **数据库（database）**：一个专门保管大量资料、让别人来查询和修改的程序。网站的用户名、订单，一般都存在它那里。
> - **连接（connection）**：程序和数据库之间的一条“通话线路”。要查、要改资料，都得先有一条连接。
> - **连接池（connection pool）**：把若干条连接放在一起统一管理的地方。要用就拿一条，用完还回去，连接可以反复使用。
> - **事务（transaction）**：必须“要么全部做成，要么全部不算”的一组操作。比如转账：A 账户扣钱、B 账户加钱，两步缺一不可。
> - **提交 / 回滚（commit / rollback）**：结束事务的两种方式。提交是“确认，全部算数”；回滚是“取消，当作没发生过”。
> - **数据库锁（lock）**：事务还没结束时，数据库先把正在改的资料“按住”，不让别人动，免得改乱。
> - **泄漏（leak）**：占着的东西一直不放手。连接“泄漏”，是它没按规矩归还就没了；锁“泄漏”，是锁上了却一直没人来打开。
> - **生产级 / 生产环境（production）**：真正交给用户使用的版本，不是自己练习、测试用的那种。

> **💡 生活比喻**
> 一家公司的前台只有一排公用电话线，数量有限。员工要联系外面的资料库，就从前台拿一条线，用完放回去。这排公用线就是连接池。每条线上挂着一块状态牌，它和上一节申请表上的“进度章”是一回事，只写两种情况：“空闲”，或者“办事中”。
>
> 有的事得分几步交代，而且“要么全办成，要么全不办”。比如“从 A 账户扣一笔钱，再给 B 账户加一笔钱”。这一整段委托就是一次事务。你一开始交代，线的状态牌就翻成“办事中”。为了不让别人中途插手改乱，资料库那边会先把 A、B 两个账户按住（上锁），等你回话——“办好了”（提交），或者“不算了”（回滚）。你一回话，事情有了了结，状态牌才翻回“空闲”。
>
> 前台有条死规矩：只收状态牌是“空闲”的线。为什么？想象话才说一半，你就把线还回前台、自己走人了。既没说“办好了”，也没说“不算了”。资料库还在等你的回话，两个账户就一直被按着，别人谁也动不了。
>
> 对应到程序里：公用电话线是连接（`PooledConnection`）；前台是连接池（`Pool`）；状态牌是连接的两种状态，`Idle`（空闲）和 `InTransaction`（事务还没办完）；前台“只收空闲的线”这条规矩，就是 `release` 只接受 `PooledConnection<Idle>`。查牌的不是哪位员工，而是编译器——程序还没跑，它就把“话没说完就还线”的代码拦下来了。

下面这张图是连接的状态变化。`[*]` 是起点和终点的记号，箭头上写着“调用了哪个方法，于是从一个状态变成另一个状态”。图里的 `Active` 和代码里的 `InTransaction` 是同一个意思，都是“事务还没办完”。

```mermaid
stateDiagram-v2
    [*] --> Idle: pool.acquire()
    Idle --> Active: conn.begin_transaction()
    Active --> Active: conn.execute(query)
    Active --> Idle: conn.commit() / conn.rollback()
    Idle --> [*]: pool.release(conn)

    Active --> [*]: ❌ 无法在事务中途释放
```

图里最后一行标着 ❌ 的箭头是重点：从“事务还没办完”直接走到“归还”，这条路不通。把这张图翻译成代码就是这样：

```rust
// ============================================================
// 案例研究：类型安全的连接池 —— 防止事务做到一半就把连接还回去
// ============================================================
// 核心概念：连接池里的连接有两种状态：Idle（空闲）和 InTransaction（事务还没办完）。
// 类型状态模式保证：只有 Idle 状态的连接才能还给连接池——
// 事务做到一半就归还连接，会让数据库的锁一直不放开（锁泄漏），
// 这在真实上线的产品里是很严重的 bug。
// 编译器靠检查类型，把这件事变成不可能发生。

use std::marker::PhantomData;

// 两种状态的标记类型
struct Idle;          // → 空闲：可以还给连接池，也可以开始一个事务
struct InTransaction; // → 事务还没办完：不能还给连接池

// ↓ 泛型参数 State 记着连接现在处于哪种状态
struct PooledConnection<State> {
    id: u32,
    _state: PhantomData<State>,
}

struct Pool {
    next_id: u32,
}

impl Pool {
    fn new() -> Self { Pool { next_id: 0 } }

    // ↓ acquire(&mut self) -> PooledConnection<Idle>
    //   &mut self：可写借用连接池，因为下面要改它的编号；返回一条 Idle（空闲）状态的连接
    fn acquire(&mut self) -> PooledConnection<Idle> {
        self.next_id += 1;
        println!("[pool] Acquired connection #{}", self.next_id);
        PooledConnection { id: self.next_id, _state: PhantomData }
    }

    // 只有 Idle（空闲）状态的连接才能归还 —— 防止事务做到一半就泄漏
    // ↓ release(&self, conn: PooledConnection<Idle>)
    //   参数的类型写死了，必须是 Idle 状态的连接；连接是按值传进来的（所有权交出去，这条连接被消费掉）
    //   如果传进来的是 InTransaction 状态的，类型对不上，编译通不过
    fn release(&self, conn: PooledConnection<Idle>) {
        println!("[pool] Released connection #{}", conn.id);
    }
}

// ↓ Idle（空闲）状态的连接，只会 begin_transaction（开始事务）这一件事
impl PooledConnection<Idle> {
    // ↓ begin_transaction(self) -> PooledConnection<InTransaction>
    //   self 被消费（旧连接交出去），换回一条事务还没办完的新连接
    fn begin_transaction(self) -> PooledConnection<InTransaction> {
        println!("[conn #{}] BEGIN", self.id);
        PooledConnection { id: self.id, _state: PhantomData }
    }
}

// ↓ InTransaction（事务还没办完）状态的连接，可以 execute / commit / rollback
impl PooledConnection<InTransaction> {
    // ↓ execute(&self, query)：只是借用 self（连接没被拿走），状态不变，所以可以调用很多次
    fn execute(&self, query: &str) {
        println!("[conn #{}] EXEC: {}", self.id, query);
    }

    // ↓ commit(self) -> PooledConnection<Idle>：消费 self，提交事务（全部算数），换回空闲状态的连接
    fn commit(self) -> PooledConnection<Idle> {
        println!("[conn #{}] COMMIT", self.id);
        PooledConnection { id: self.id, _state: PhantomData }
    }

    // ↓ rollback(self) -> PooledConnection<Idle>：消费 self，回滚事务（全部作废），换回空闲状态的连接
    fn rollback(self) -> PooledConnection<Idle> {
        println!("[conn #{}] ROLLBACK", self.id);
        PooledConnection { id: self.id, _state: PhantomData }
    }
}

fn main() {
    let mut pool = Pool::new();

    // ↓ acquire 返回一条 Idle（空闲）状态的连接
    let conn = pool.acquire();
    // ↓ begin_transaction 拿走 Idle 连接，换回一条 InTransaction（事务还没办完）状态的连接
    let conn = conn.begin_transaction();
    // ↓ execute 只是借用这条连接（&self），连接的状态不变
    conn.execute("INSERT INTO users VALUES ('Alice')");
    conn.execute("INSERT INTO orders VALUES (1, 42)");
    // ↓ commit 拿走 InTransaction 连接，提交之后换回 Idle（空闲）状态的
    let conn = conn.commit(); // 回到 Idle
    // ↓ release 只接受 Idle 连接——这里的 conn 正好是 Idle，类型对得上 ✅
    pool.release(conn);       // ✅ 只有 Idle 连接才能归还

    // pool.release(conn_active); // ❌ 编译错误：InTransaction 状态的连接不能归还
}
```

**为什么这在生产中很重要**：一个在事务中途泄漏的连接，会无限期地持有数据库锁——就是比喻里那两个一直被按着、谁也动不了的账户。类型状态模式让这变得不可能：在事务提交或回滚之前，你根本没办法把连接归还给连接池。想归还，手里的连接得是 `Idle` 状态；事务做到一半的连接，类型对不上，编译器直接报错。

***

## Config Trait 模式 —— 驯服泛型参数爆炸

### 问题所在

当一个结构体要管的事情越来越多，而每件事都靠一个泛型参数来支撑（每个参数还带着 trait 约束）时，它的类型签名就会变得难以管理。下面这个 `DiagController` 就是例子：

> **📖 名词解释**
> - **trait 约束（trait bound）**：写在泛型“空格”旁边的条件，规定“这个空格只能填会做某事的类型”。trait 是能力清单，所以 `S: SpiBus` 的意思是：`S` 必须会做 `SpiBus` 清单上的事。
> - **总线（bus）**：电路板上，芯片和其他零件之间传数据用的线路，外加大家约好的传法。`SpiBus`、`ComPort`、`I3cBus`、`SmBus`、`GpioBus` 是代码里为几种硬件接口定义的 trait。你不用懂硬件，只要知道它们是五种不同的“说话方式”，各有各的规矩。
> - **类型签名（type signature）**：一行说明，写着“叫什么名字、带哪些类型参数、接收什么、返回什么”。
> - **`u8` / `u16` / `u32` / `usize`**：几种不带负号的整数类型。`u8`、`u16`、`u32` 当中，数字越大，能装下的数越大。
> - **`&[u8]`**：借来用的一串 `u8`，常用来表示“一串字节”（字节是计算机里数据的小块单位）。
> - **`BusError`**：这段代码自己定义的错误类型，是一个枚举（enum，“多选一”的盒子），总线操作出错时用它说明出了什么错。

> **💡 生活比喻**
> 全班搞活动，老师每次叫这一组，都得把五个人的名字挨个念一遍：“张三、李四、王五、赵六、钱七！”点名册这么写，通知这么写，签到表也这么写。第六个人一来，所有地方的名单都得重抄一遍。
>
> 对应到程序里：这一组人是结构体 `DiagController`，五个名字是它的五个泛型参数 `S`、`C`、`I`、`M`、`G`；点名册、通知和签到表，就是各个 `impl` 块、函数的参数，还有用到这个结构体的其他代码。

```rust
// ============================================================
// 问题：泛型参数爆炸（Generic Parameter Explosion）
// ============================================================
// 核心概念：结构体的每种零件都用一个单独的泛型参数来表示，
// 于是每多一种零件，就要多加一个泛型参数。这一串参数会在所有 impl 块、
// 函数签名和调用它的地方反复出现，很难维护。

// ↓ 每个 trait（能力清单）规定一种总线“会做哪些事”
//   拿第一行举例：fn spi_transfer(&self, tx: &[u8], rx: &mut [u8]) -> Result<(), BusError>
//   —— &self 表示只读借用（只是读一下设备，不改它）；返回 Result，用来标记这次是成功（Ok）还是失败（Err）
trait SpiBus   { fn spi_transfer(&self, tx: &[u8], rx: &mut [u8]) -> Result<(), BusError>; }
trait ComPort  { fn com_send(&self, data: &[u8]) -> Result<usize, BusError>; }
trait I3cBus   { fn i3c_read(&self, addr: u8, buf: &mut [u8]) -> Result<(), BusError>; }
trait SmBus    { fn smbus_read_byte(&self, addr: u8, cmd: u8) -> Result<u8, BusError>; }
trait GpioBus  { fn gpio_set(&self, pin: u32, high: bool); }

// ❌ 每多一种总线 trait，就要多一个泛型参数
// ↓ S: SpiBus 表示 S 必须实现 SpiBus 这个 trait（这叫 trait 约束，英文 bound）
//   一共 5 个参数，意味着每次提到这个结构体，都得把 DiagController<S, C, I, M, G> 一个不落地写全
struct DiagController<S: SpiBus, C: ComPort, I: I3cBus, M: SmBus, G: GpioBus> {
    spi: S,
    com: C,
    i3c: I,
    smbus: M,
    gpio: G,
}
// impl 块、函数签名和调用它的地方，都得把这一长串参数原样再抄一遍。
// 想加第 6 种总线，就得把每一处的 DiagController<S, C, I, M, G> 都改一遍。
```

这种越滚越多的毛病，通常被称为 **“泛型参数爆炸”（generic parameter explosion）**。它在 `impl` 块、函数参数和下游消费者之间不断累积——下游消费者（downstream consumer）就是“用到这个结构体的其他代码”。每一处都必须重复完整的参数列表。

### 解决办法：Config Trait

办法是：把所有零件的类型当作关联类型，一起打包进**一个** trait。因为打包用的这个 trait 像一张“配置单”（Config），所以叫 Config trait 模式。这样，无论结构体包含多少个零件类型，它都只有**一个**泛型参数：

> **📖 名词解释**
> - **关联类型（associated type）**：在 trait 里用 `type` 关键字留出的一个“空格”，由实现这个 trait 的类型来填上具体类型。
> - **驱动（driver）**：专门负责跟某一种硬件打交道的那段代码。

> **💡 生活比喻**
> 后来老师换了个办法：给这一组起了个名字，叫“第三小组”，再贴一张成员表，写明“第三小组的组长是谁、记录员是谁、联络员是谁”。以后老师只说“第三小组”；要找具体的人，就翻成员表——“第三小组的记录员”。小组想多设一个岗位，只要在成员表上加一行，所有写着“第三小组”的地方一个字都不用改。
>
> 对应到程序里：“第三小组”是唯一的泛型参数 `Cfg`；成员表是 `BoardConfig` 这个 trait，表上的每个岗位是一个关联类型；成员表上“记录员：必须会记录”这类要求，就是冒号后面的 trait 约束（`type Spi: SpiBus`）；“第三小组的记录员”就是 `Cfg::Spi` 这样的写法。

```rust
// ============================================================
// 解决方案：Config Trait —— 把所有零件的类型打包进关联类型
// ============================================================
// 核心概念：定义一个 Config trait（像一张“配置单”），每种零件在里面占一个关联类型
// （associated type）。结构体只需要一个泛型参数 Cfg: BoardConfig，
// 具体的零件类型用 Cfg::Spi、Cfg::Com 这样的写法去取。
// 以后要加零件，只要给 Config trait 加一个关联类型，其他地方的签名完全不用改。

#[derive(Debug)]
// ↓ #[derive(Debug)]：让编译器自动替这个枚举实现 Debug trait（这叫“派生”），之后就能用 {:?} 的格式把它打印出来
enum BusError {
    Timeout,
    NakReceived,
    HardwareFault(String),
}

// --- 总线的 trait（和上面一样，没变） ---
trait SpiBus {
    // ↓ &self：只读借用设备；tx 是要发出去的数据，rx 是收进来的数据放的地方
    //   返回 Result<(), BusError> —— 成功时是 Ok(())，() 表示“不带任何值，只报个成功”；失败时是 Err(错误)
    fn spi_transfer(&self, tx: &[u8], rx: &mut [u8]) -> Result<(), BusError>;
    fn spi_write(&self, data: &[u8]) -> Result<(), BusError>;
}

trait ComPort {
    fn com_send(&self, data: &[u8]) -> Result<usize, BusError>;
    fn com_recv(&self, buf: &mut [u8], timeout_ms: u32) -> Result<usize, BusError>;
}

trait I3cBus {
    fn i3c_read(&self, addr: u8, buf: &mut [u8]) -> Result<(), BusError>;
    fn i3c_write(&self, addr: u8, data: &[u8]) -> Result<(), BusError>;
}

// --- Config trait：每种零件对应一个关联类型 ---
// ↓ 关联类型（associated type）：用 type 关键字声明的“空格”，冒号后面是填空格的条件（trait 约束）
//   type Spi: SpiBus 表示“这份配置必须指定一个类型来当 Spi，而且这个类型必须实现 SpiBus”
trait BoardConfig {
    type Spi: SpiBus;   // → 这份配置里，SPI 总线用的驱动是哪种类型
    type Com: ComPort;  // → 这份配置里，串口用的驱动是哪种类型
    type I3c: I3cBus;   // → 这份配置里，I3C 总线用的驱动是哪种类型
}

// --- DiagController 现在恰好只有一个泛型参数 ---
// ↓ Cfg: BoardConfig 是唯一的泛型参数（意思是 Cfg 必须实现 BoardConfig 这个 trait）
//   Cfg::Spi / Cfg::Com / Cfg::I3c 的意思是：“在 Cfg 这份配置里，Spi / Com / I3c 这几个位置填的是哪种类型”（也就是具体的驱动类型）
struct DiagController<Cfg: BoardConfig> {
    spi: Cfg::Spi,
    com: Cfg::Com,
    i3c: Cfg::I3c,
}
```

`DiagController<Cfg>` 永远不会再增加泛型参数。增加第 4 个总线，意味着向 `BoardConfig` 添加一个关联类型，以及向 `DiagController` 添加一个字段——不需要修改下游签名。

### 实现控制器：给它写上具体的方法

上一节已经定好了 `DiagController<Cfg: BoardConfig>` 的样子：它只有**一个**泛型参数 `Cfg`。这一节给它写上具体的方法。先打个比方，把整套东西的关系理清楚。

> **💡 生活比喻**
> 配一台电脑之前，先要写一张**配置单**：CPU 用哪一款、显卡用哪一款、内存用哪一款。电脑的线路板只规定“每个插槽要插会做什么事的零件”，不关心零件是哪家厂做的。只要合乎规格，哪个牌子的都能插上干活。
>
> 关键就在这张配置单：电脑自己**只留一个口**，用来“读配置单”。配置单里想写多少行都行，电脑那边不用改。想给电脑多加一种零件？配置单上多写一行，线路板上多开一个插槽，别的地方都不用动。
>
> 对应到程序里：
> - “电脑”是诊断控制器 `DiagController`。
> - 它留的那“一个口”，就是泛型参数 `Cfg`。它是一个空格：填哪个类型都行，只要那个类型照着 `BoardConfig` 做了。
> - “配置单”是 `BoardConfig` 这份能力清单。它上面的三行（SPI、COM、I3C 各用哪种零件），就是三个关联类型。
> - “插槽的规格”是三份能力清单：`SpiBus`、`ComPort`、`I3cBus`。它们规定插进来的驱动“会做哪些事”。
> - “具体零件”是一个个驱动类型，比如下一节会见到的 `PlatformSpi`、`UartCom`、`LinuxI3c`。

> **📖 名词解释**
> - **关联类型（associated type）**：能力清单上留的空格，写法像 `type Spi: SpiBus;`。谁来照着 `BoardConfig` 这份清单做，谁就把空格填成自己的类型。
> - **`impl` 块**：给一个类型写方法的地方。`impl<Cfg: BoardConfig> DiagController<Cfg>` 的意思是：下面写的方法，对填进 `Cfg` 的每一个类型都管用。
> - **静态分发（static dispatch）**：该调用哪一份代码，在编译期就定下来了（编译期：程序还没跑，编译器在检查菜谱）。做法是**单态化**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。所以程序跑起来不多花时间，这叫**零运行时开销**（零开销）。
> - **构造函数（constructor）**：用来“造出一个值”的函数，习惯上起名叫 `new`。
> - **总线（bus）**：主板上让芯片之间互相传数据的一套线，外加大家都要遵守的规矩。SPI、I3C、SMBus 是三种不同的总线。
> - **驱动（driver）**：专门负责跟某一种硬件打交道的代码。别的代码想用这个硬件，都得通过它。
> - **闪存（flash）和 JEDEC ID**：闪存是板子上一块存数据的芯片；JEDEC ID 是这种芯片出厂时自带的“身份证号”。
> - **BMC（Baseboard Management Controller，主板管理控制器）**：服务器主板上专门负责管理的芯片。
> - **缓冲区（buffer）**：提前准备好的一块空位，用来装马上要读进来的数据。
> - **大端序（big-endian）**：一个数要占好几个字节时，高位（最大的那一位）的字节排在前面。名字里的 `be` 就是 big-endian 的缩写。

```rust
// ============================================================
// 实现 DiagController —— 诊断控制器的具体方法
// ============================================================
// 核心概念：impl<Cfg: BoardConfig> 的意思是“不管 Cfg 这个空格里填的是哪个类型，
// 只要它照着 BoardConfig 这份能力清单做了，下面这些方法对它就都管用”。
// 方法里用 Cfg::Spi、Cfg::Com、Cfg::I3c 这些关联类型去找具体的驱动。
// 调用的是哪一份驱动代码，编译时就定下来了（静态分发、单态化），运行时零开销。

// ↓ 带“空格”的 impl 块：Cfg 是空格，实现了 BoardConfig 的类型都能填进来
impl<Cfg: BoardConfig> DiagController<Cfg> {
    // ↓ new 是构造函数（用它造出一个 DiagController）
    //   三个参数的类型，就是配置单上填的 Cfg::Spi、Cfg::Com、Cfg::I3c
    //   -> Self 表示返回的就是 DiagController<Cfg> 自己这个类型
    fn new(spi: Cfg::Spi, com: Cfg::Com, i3c: Cfg::I3c) -> Self {
        DiagController { spi, com, i3c }
    }

    // ↓ read_flash_id(&self) -> Result<u32, BusError>
    //   通过 SPI 总线读出闪存芯片的 JEDEC ID
    //   成功带回一个 u32 整数，失败带回一个 BusError 错误
    fn read_flash_id(&self) -> Result<u32, BusError> {
        let cmd = [0x9F]; // 发给芯片的命令字节：0x9F 的意思是“报出你的 JEDEC ID”
        let mut id = [0u8; 4]; // → 接收缓冲区：4 个字节，先全填 0
        // ↓ ? 运算符：如果 spi_transfer 返回 Err，就立刻带着这个错误从本函数返回
        //   spi_transfer 是 trait 上的方法，实际干活的是配置单上填的那个 Cfg::Spi 驱动
        self.spi.spi_transfer(&cmd, &mut id)?;
        // ↓ u32::from_be_bytes(id)：把这 4 个字节（大端序）拼成一个 u32 整数
        Ok(u32::from_be_bytes(id))
    }

    // ↓ send_bmc_command：给 BMC（主板上的管理芯片）发一条命令 cmd，
    //   把它的回复带回来（Vec<u8>：装着回复内容的一串字节）
    fn send_bmc_command(&self, cmd: &[u8]) -> Result<Vec<u8>, BusError> {
        self.com.com_send(cmd)?;
        let mut resp = vec![0u8; 256]; // → 用 vec! 宏造出一个 256 字节的 Vec（放在堆上），先全填 0
        // ↓ com_recv 把回复读进 resp，返回实际读到的字节数（usize）
        //   1000 是最多等多久，单位是毫秒
        let n = self.com.com_recv(&mut resp, 1000)?;
        resp.truncate(n); // → 只保留前 n 个字节，后面的砍掉
        Ok(resp)
    }

    // ↓ read_sensor_temp：读一个温度传感器的温度（单位是摄氏度），sensor_addr 是传感器的地址
    //   返回 i16：可以带负号的整数（温度可能是零下）
    fn read_sensor_temp(&self, sensor_addr: u8) -> Result<i16, BusError> {
        let mut buf = [0u8; 2];
        self.i3c.i3c_read(sensor_addr, &mut buf)?;
        // ↓ i16::from_be_bytes：把这 2 个字节（大端序）拼成一个 i16 整数
        Ok(i16::from_be_bytes(buf))
    }

    // ↓ run_full_diag：做一次完整体检，依次读闪存 ID、问 BMC 版本号、读两个温度
    //   0x48 是 CPU 温度传感器的地址，0x49 是 GPU 温度传感器的地址
    fn run_full_diag(&self) -> Result<DiagReport, BusError> {
        let flash_id = self.read_flash_id()?;
        // ↓ b"VERSION\n" 是一条字节串命令，意思是“报一下你的版本号”
        let bmc_resp = self.send_bmc_command(b"VERSION\n")?;
        let cpu_temp = self.read_sensor_temp(0x48)?;
        let gpu_temp = self.read_sensor_temp(0x49)?;

        Ok(DiagReport {
            flash_id,
            // ↓ String::from_utf8_lossy：把一串字节转成文字（String）；
            //   碰到拼不成合法 UTF-8 文字的字节，就用一个替代符号顶上，不会报错
            bmc_version: String::from_utf8_lossy(&bmc_resp).to_string(),
            cpu_temp_c: cpu_temp,
            gpu_temp_c: gpu_temp,
        })
    }
}

// ↓ #[derive(Debug)]：让编译器自动替 DiagReport 写好“怎么把它打印出来”的代码
#[derive(Debug)]
struct DiagReport {
    // ↓ 四个字段依次是：闪存 ID、BMC 版本号、CPU 温度、GPU 温度（温度单位是摄氏度）
    flash_id: u32,
    bmc_version: String,
    cpu_temp_c: i16,
    gpu_temp_c: i16,
}
```

几个方法里没有出现任何具体驱动的名字：用到哪个驱动，全靠 `Cfg::Spi`、`Cfg::Com`、`Cfg::I3c` 这几个关联类型去指。所以后面不管换成哪一套配置，这段代码一个字都不用改。

### 正式上线时怎么接线（生产环境接线）

上面的诊断控制器还不知道自己用的是哪种硬件。现在写一个 `impl BoardConfig`，把具体的硬件驱动选好：

> **📖 名词解释**
> - **单元结构体（unit struct）**：一个字段都没有的结构体，比如 `struct ProductionBoard;`。它不存数据，只当一个名字用。
> - **切片（slice）**：向主人借来用的一小段连续的数据，比如一串字节里的前 4 个。写法是 `&[u8]`。
> - **`ioctl`**：Linux 系统提供的一个接口，程序用它给设备驱动下命令。
> - **波特率（baud）**：串口传输数据的速率。

```rust
// ============================================================
// 生产环境接线：为真实硬件实现 Config
// ============================================================
// 核心概念：先写出真正的驱动结构体，并且给它们实现总线 trait；
// 再在一个单元结构体 ProductionBoard 上实现 BoardConfig，
// 把三个关联类型各自指向一个具体的驱动。
// 这是“类型定下来”的集中地点——所有具体类型都在这里“组装”到一起。

// ↓ 三个真正的驱动。dev 是设备在 Linux 系统里的路径（系统把硬件设备也当成文件，
//   写明路径就能找到它）；speed_hz 是 SPI 时钟的速度（赫兹，每秒多少次）；
//   baud 是串口的传输速率（波特率）
struct PlatformSpi  { dev: String, speed_hz: u32 }
struct UartCom      { dev: String, baud: u32 }
struct LinuxI3c     { dev: String }

// ↓ 给 PlatformSpi 实现 SpiBus 这份能力清单（下面几个 impl 块同理）
//   参数名开头有下划线（如 _data）表示：这个参数用不着，先搁着不管
impl SpiBus for PlatformSpi {
    fn spi_transfer(&self, tx: &[u8], rx: &mut [u8]) -> Result<(), BusError> {
        // 真正的生产环境里，这一步要用 Linux 的 ioctl(SPI_IOC_MESSAGE) 去和 SPI 设备打交道
        // ↓ copy_from_slice：把一串字节（源切片）复制到另一串字节（目标切片）里，
        //   两边的长度必须相等。这里是把闪存 ID 的 4 个字节填进 rx 的前 4 格
        rx[0..4].copy_from_slice(&[0xEF, 0x40, 0x18, 0x00]);
        Ok(())
    }
    fn spi_write(&self, _data: &[u8]) -> Result<(), BusError> { Ok(()) }
}

impl ComPort for UartCom {
    fn com_send(&self, _data: &[u8]) -> Result<usize, BusError> { Ok(0) }
    fn com_recv(&self, buf: &mut [u8], _timeout: u32) -> Result<usize, BusError> {
        // ↓ b"BMC..." 是“字节字符串字面量”（直接写在代码里的一串字节）：
        //   引号前面加个 b，里面装的就不是文字，而是一串字节
        //   它的类型是 &[u8; N]，意思是“指向一个长度为 N 的字节数组的引用”
        let resp = b"BMC v2.4.1\n";
        buf[..resp.len()].copy_from_slice(resp);
        Ok(resp.len())
    }
}

impl I3cBus for LinuxI3c {
    fn i3c_read(&self, _addr: u8, buf: &mut [u8]) -> Result<(), BusError> {
        buf[0] = 0x00; buf[1] = 0x2D; // 温度 45°C：按大端序写成 2 个字节是 0x002D，也就是 45
        Ok(())
    }
    fn i3c_write(&self, _addr: u8, _data: &[u8]) -> Result<(), BusError> { Ok(()) }
}

// ✅ 一个结构体，配一个 impl —— 所有具体类型都在这里定下来
// ↓ ProductionBoard 是单元结构体（没有字段），只当作 BoardConfig 的“类型标签”用
struct ProductionBoard;
// ↓ impl BoardConfig for ProductionBoard：在这里把各个关联类型“绑”到具体的驱动上
//   type Spi = PlatformSpi 的意思是：BoardConfig 里 Spi 这个空格，填 PlatformSpi
impl BoardConfig for ProductionBoard {
    type Spi = PlatformSpi;
    type Com = UartCom;
    type I3c = LinuxI3c;
}

fn main() {
    // ↓ DiagController::<ProductionBoard>::new：用 ::<> 这种写法（叫 turbofish 语法）明说
    //   “Cfg 这个空格我要填 ProductionBoard”
    //   .into() 用 Into 这份能力清单自动转换类型（这里是 &str → String）
    //   数字里的下划线（10_000_000）只是为了好读，它的值就是一千万
    let ctrl = DiagController::<ProductionBoard>::new(
        PlatformSpi { dev: "/dev/spidev0.0".into(), speed_hz: 10_000_000 },
        UartCom     { dev: "/dev/ttyS0".into(),     baud: 115200 },
        LinuxI3c    { dev: "/dev/i3c-0".into() },
    );
    // ↓ run_full_diag 返回的是 Result；unwrap 把 Ok 里的值取出来
    //   （如果是 Err，程序就 panic：停下来报错）
    let report = ctrl.run_full_diag().unwrap();
    // ↓ {report:#?} 用 Debug 的“美化”格式打印：自动换行、缩进，看起来清楚
    println!("{report:#?}");
}
```

所有具体类型都集中在这一个 `impl` 里定下来。想知道“正式版用了哪些驱动”，看这一处就够了。

注意这是示例：`spi_transfer` 只是把 4 个固定的字节复制进 `rx`，并没有真的去读芯片。

### 测试时怎么接线：用 Mock（模型零件）

想测试控制器，手头又没有真硬件，怎么办？办法是：再定义一个不一样的 `BoardConfig`，就能把整个硬件层换掉。先打个比方。

> **💡 生活比喻**
> 手机店柜台里摆着**模型机**：外观、按键和真机一模一样，可它不能打电话。你一按，它只会显示几张固定的演示画面。
>
> “模型零件”（Mock）就是这样的东西：规格和真零件一模一样（照着同一份能力清单做），插得上、用得了。但它不去碰真硬件，只会回答事先写好的答案。
>
> 对应到程序里：`MockSpi`、`MockCom`、`MockI3c` 是三个模型零件。`TestBoard` 是另一张配置单，上面三个空填的全是模型零件。电脑本身（`DiagController` 的那些方法）一个字不用改。

> **📖 名词解释**
> - **Mock（模拟对象）**：测试用的“假零件”。它和真零件遵守同一份能力清单，但不做真的事，只返回事先准备好的数据。
> - **`HashMap`**：一张查找表。给它一个键（key），它查出对应的值（value）。
> - **条件编译**：给一段代码加一个条件，条件满足才编译它，不满足就当它不存在。`#[cfg(test)]` 的意思是“只有在跑测试的时候才编译这段”。
> - **`cargo test`**：让 Cargo（Rust 的管家工具）自动把标了 `#[test]` 的函数都跑一遍。

```rust
// ============================================================
// 测试接线：用 Mock 实现替换整个硬件层
// ============================================================
// 核心概念：另写一套 Mock 驱动（“模型零件”）。它们实现的总线 trait 和真驱动
// 一模一样，只是不去碰硬件，直接返回事先准备好的数据。
// 再定义一个 TestBoard 实现 BoardConfig，把三个关联类型都指向这些 Mock。
// 测试时 DiagController<TestBoard> 用的就是 Mock 驱动，完全用不着真实硬件。
// 也不需要条件编译：不用拿 #[cfg] 把实现代码包起来（零条件编译）。

// ↓ 三个“模型零件”（Mock 驱动）：每个只记着“等会儿要装作读到的数据”
//   flash_id 是装作读到的闪存 ID，response 是装作收到的 BMC 回复
struct MockSpi  { flash_id: [u8; 4] }
struct MockCom  { response: Vec<u8> }
// ↓ HashMap<u8, i16>：一张查找表，键是传感器的地址，值是对应的温度
struct MockI3c  { temps: std::collections::HashMap<u8, i16> }

impl SpiBus for MockSpi {
    // 不管收到什么命令，都把事先存好的闪存 ID 填进 rx 的前 4 格
    fn spi_transfer(&self, _tx: &[u8], rx: &mut [u8]) -> Result<(), BusError> {
        rx[..4].copy_from_slice(&self.flash_id);
        Ok(())
    }
    fn spi_write(&self, _data: &[u8]) -> Result<(), BusError> { Ok(()) }
}

impl ComPort for MockCom {
    fn com_send(&self, _data: &[u8]) -> Result<usize, BusError> { Ok(0) }
    fn com_recv(&self, buf: &mut [u8], _timeout: u32) -> Result<usize, BusError> {
        // ↓ .min() 取两个长度里较小的那个，要复制的字节数就不会超过缓冲区的大小（避免缓冲区溢出）
        let n = self.response.len().min(buf.len());
        buf[..n].copy_from_slice(&self.response[..n]);
        Ok(n)
    }
}

impl I3cBus for MockI3c {
    fn i3c_read(&self, addr: u8, buf: &mut [u8]) -> Result<(), BusError> {
        // ↓ HashMap::get(&addr) 按地址查温度，返回 Option<&i16>：查到了是 Some，没查到是 None
        //   .copied() 把“指向温度的引用”换成温度本身：Option<&i16> 变成 Option<i16>
        //   .unwrap_or(0) 在 None 时返回默认值 0
        let temp = self.temps.get(&addr).copied().unwrap_or(0);
        // ↓ i16::to_be_bytes()：把温度变成 2 个字节（大端序：高位字节在前），
        //   填进 buf 的前 2 格
        buf[..2].copy_from_slice(&temp.to_be_bytes());
        Ok(())
    }
    fn i3c_write(&self, _addr: u8, _data: &[u8]) -> Result<(), BusError> { Ok(()) }
}

// ↓ TestBoard 绑定到 Mock 驱动——和 ProductionBoard 平行的另一套配置
struct TestBoard;
impl BoardConfig for TestBoard {
    type Spi = MockSpi;
    type Com = MockCom;
    type I3c = MockI3c;
}

// ↓ #[cfg(test)] 表示此模块仅在测试构建时编译
#[cfg(test)]
mod tests {
    // ↓ use super::* 引入父模块的所有公开项
    //   （super 是“上一层的模块”，* 表示“全部”）
    use super::*;

    // ↓ make_test_controller：造一个用“模型零件”装配的诊断控制器，给下面的测试用
    fn make_test_controller() -> DiagController<TestBoard> {
        // 往查找表里填两条：地址 0x48 的温度是 45，地址 0x49 的温度是 72
        let mut temps = std::collections::HashMap::new();
        temps.insert(0x48, 45i16);
        temps.insert(0x49, 72i16);

        DiagController::<TestBoard>::new(
            MockSpi  { flash_id: [0xEF, 0x40, 0x18, 0x00] },
            // ↓ .to_vec() 把字节切片转为 Vec<u8>
            MockCom  { response: b"BMC v2.4.1\n".to_vec() },
            MockI3c  { temps },
        )
    }

    // ↓ #[test] 标记为测试函数，cargo test 会自动运行
    #[test]
    fn test_flash_id() {
        let ctrl = make_test_controller();
        // ↓ assert_eq! 断言两个值相等，不等则 panic 并打印两者
        assert_eq!(ctrl.read_flash_id().unwrap(), 0xEF401800);
    }

    #[test]
    fn test_sensor_temps() {
        let ctrl = make_test_controller();
        assert_eq!(ctrl.read_sensor_temp(0x48).unwrap(), 45);
        assert_eq!(ctrl.read_sensor_temp(0x49).unwrap(), 72);
    }

    #[test]
    fn test_full_diag() {
        let ctrl = make_test_controller();
        let report = ctrl.run_full_diag().unwrap();
        assert_eq!(report.flash_id, 0xEF401800);
        assert_eq!(report.cpu_temp_c, 45);
        assert_eq!(report.gpu_temp_c, 72);
        // ↓ str::contains 检查是否包含子串，返回 bool
        assert!(report.bmc_version.contains("2.4.1"));
    }
}
```

为什么要多写这一套 Mock？因为这样测试完全不用接真硬件。Mock 给的数据又是固定的，测试里可以直接写明“答案应该是多少”。

### 以后要添加新总线怎么办

以后想再加第 4 条总线，要改的地方只有两处——`BoardConfig` 和 `DiagController`。**下游签名不用改。** 泛型参数还是只有 1 个：

> **📖 名词解释**
> - **下游（downstream）**：用到 `DiagController` 的那些代码，比如调用它的函数、别人写的用了它的代码。
> - **签名（signature）**：一个函数或一个类型的“招牌”：叫什么名字、要什么类型、给出什么类型。`DiagController<Cfg>` 就是别人引用它时要写的“招牌”。

```rust
// ============================================================
// 扩展：新增一个总线只需三处修改，泛型参数仍是 1 个
// ============================================================
// 核心概念：Config Trait 模式很好扩展——想加一个新零件，只要做三件事：
//   1. 给 BoardConfig 加一个关联类型（配置单上多一行）
//   2. 给 DiagController 加一个字段（电脑上多一个插槽）
//   3. 在每一份配置里（每个 impl BoardConfig 里）填上这个空格该用的具体类型
// 泛型参数的个数始终是 1，下游签名完全不用改。

// ↓ 新增的总线 trait（SMBus 也是一种总线）
//   它规定了一个方法：fn smbus_read_byte(&self, addr, cmd) -> Result<u8, BusError>
//   意思是“按地址 addr、命令 cmd 读回一个字节”：成功是 Ok(那个字节)，失败是 Err(错误)
trait SmBus {
    fn smbus_read_byte(&self, addr: u8, cmd: u8) -> Result<u8, BusError>;
}

// 1. 新增一个关联类型：
trait BoardConfig {
    type Spi: SpiBus;
    type Com: ComPort;
    type I3c: I3cBus;
    type Smb: SmBus;     // ← 新增：冒号后面是条件，填进来的类型必须实现了 SmBus
}

// 2. 新增一个字段：
struct DiagController<Cfg: BoardConfig> {
    spi: Cfg::Spi,
    com: Cfg::Com,
    i3c: Cfg::I3c,
    smb: Cfg::Smb,       // ← 新增：类型就是配置单上填的那个 Cfg::Smb
}

// 3. 在每个 config impl 中提供具体类型：
impl BoardConfig for ProductionBoard {
    type Spi = PlatformSpi;
    type Com = UartCom;
    type I3c = LinuxI3c;
    type Smb = LinuxSmbus; // ← 新增：绑定到一个具体的驱动
}
```

正文数的是“两处”：`BoardConfig` 和 `DiagController`。代码开头数的是“三处”：它把“在每一份配置里填上具体类型”也算成了一处。两种数法说的是同一件事：配置单上多了一行，每张配置单自然都要把这一行填上。而所有下游代码写的还是 `DiagController<Cfg>`，一个字不用动。

### 什么时候该用这个模式

该不该用 Config trait，整理成了一张表。有不认识的词没关系，表后面有小词典：

| 场景 | 用 Config Trait 吗？ | 替代方案 |
|---|:-:|---|
| 结构体上有 3 个以上带 trait 约束的泛型 | ✅ 用 | — |
| 需要替换整个硬件/平台层 | ✅ 用 | — |
| 只有 1-2 个泛型 | ❌ 杀鸡用牛刀 | 直接用泛型 |
| 需要运行时多态 | ❌ 不用 | `dyn Trait` 对象 |
| 开放式插件系统 | ❌ 不用 | Type-map / `Any` |
| 各组件的 trait 正好能自然地归成一组（比如一块主板、一个平台要用到的全部零件） | ✅ 用 | — |

> **📖 名词解释**
> - **平台层**：程序里直接跟操作系统、硬件打交道的那一层。
> - **运行时多态（runtime polymorphism）**：程序跑起来以后，才决定手上这个值是哪种类型、该调用谁的代码。同一个变量，这次装的是甲类型，下次可以换乙类型。
> - **`dyn Trait` 对象（trait 对象）**：在 trait 名字前写上 `dyn`，意思是“不写死是哪个类型，只要它实现了这个 trait 就行”。程序运行时靠一张叫 vtable 的表，查出该调用哪个方法。
> - **vtable（虚表）**：一张“方法地址表”，记着一个类型的每个方法在哪儿。
> - **开放式插件系统**：别人写的插件（给程序加功能的小模块），在你把程序编译好**之后**才加进来。
> - **Type-map / `Any`**：`Any` 是标准库里的一个 trait，程序运行时能问一个值“你到底是什么类型”，再按类型把它取出来用；Type-map 是“拿类型当钥匙”的查找表，按类型一查就能拿到对应的东西。

### 这个模式的关键特性

- **永远只有一个泛型参数** —— `DiagController<Cfg>` 永远不会再多出 `<A, B, C, ...>` 这样的一长串
- **完全静态分发** —— 调用哪个方法在编译期就定下来了。所以用不着 vtable，用不着 `dyn`，也不用把 trait 对象放到堆上
- **测试替换很干净** —— 用 mock 实现定义一个 `TestBoard` 就行，零条件编译
- **编译期安全** —— 哪份配置忘了填某个关联类型，直接就是编译错误，而不是等程序跑起来才崩溃
- **久经考验** —— Substrate / Polkadot（Substrate 是一个搭建区块链的框架，Polkadot 是用它搭出来的）的 frame 系统用的就是这个模式：靠单独一个 `Config` trait，管理 20 多个关联类型

> **核心要点 —— Newtype 与类型状态**
> - Newtype 不花一分运行时成本，就换来了编译期的类型安全
> - 类型状态把“不合法的状态切换”变成编译错误，而不是运行时才冒出来的 bug
> - Config trait 管住了大型系统里的泛型参数爆炸

> **参见：** [第 4 章 —— PhantomData](ch04-phantomdata-types-that-carry-no-data.md) 讲的是给类型状态撑腰的“零大小标记”（不占任何内存、只用来做记号的类型）。[第 2 章 —— Traits 深入](ch02-traits-in-depth.md) 讲的是 Config trait 模式里用到的关联类型。

---

## 案例研究：双轴类型状态 —— 厂商 × 协议状态

先打个比方。

> **💡 生活比喻**
> 想象甲、乙两个牌子的手机。你现在能按哪些键，要同时看两件事：
>
> - 看**牌子**：有的功能只有甲牌手机才有，乙牌手机上连这个键都没有。
> - 看**状态**：就算手机有这个功能，锁屏的时候也按不了，得先解锁。
>
> 两道门都开了，这个操作才存在。
>
> 对应到程序里：牌子就是厂商（`Vendor`），锁屏和解锁就是状态（`State`）。一道门是厂商 trait 约束，管“这个牌子有没有这个功能”；另一道门是状态标记 trait，管“现在是不是能用的状态”。

上面的模式一次只管一个“轴”：类型状态负责管*协议顺序*，trait 抽象负责管*多个厂商*。真实系统往往要**两样一起管**：做一个包装器 `Handle<Vendor, State>`，它上面有哪些方法能调用，同时取决于两件事——*插进来的是哪个厂商* **以及** *句柄处于哪个状态*。

这一节要展示的是**双轴条件 `impl`** 模式。“双轴”是同时管两个方向。“条件”是说，一个 `impl` 块要同时过两道门才生效：一道是厂商 trait 约束，另一道是状态标记 trait。这种“过不了门就不生效”的做法，叫门控（gating）。

> **📖 名词解释**
> - **轴（axis）**：一个可以单独变化的方向。“厂商”是一个轴，“状态”是另一个轴。
> - **协议（protocol）**：双方约好的一套步骤和规矩。*协议顺序*就是“必须先做哪一步，才能做哪一步”。
> - **trait 抽象**：用 trait（能力清单）把不同厂商设备的共同点抽出来，只写“它们都会做什么”，不写具体是哪一家。
> - **包装器（wrapper）**：把真正的东西包在里面的一层壳，你只跟这层壳打交道。
> - **句柄（handle）**：拿在手里的“操作把手”。你不直接碰设备，而是通过这个把手下命令。
> - **厂商（vendor）**：做设备的厂家。`Handle<Vendor, State>` 里，`Vendor` 填“哪家厂商”，`State` 填“现在处于哪个状态”。
> - **约束（constraint）**：填空格的条件。比如“厂商必须实现某个 trait”。
> - **标记 trait（marker trait）**：空的能力清单，一个方法也不要求，只是给类型贴个标签用。
> - **门控（gating）**：像一道门，条件满足才放行，代码才生效。

### 二维问题：两个方向一起变

这一节换一个新例子，来自硬件：**调试探针**。先把它说清楚。

> **📖 名词解释**
> - **调试探针（debug probe）**：一台小硬件。一头接电脑，一头接芯片，电脑靠它去查看和操控芯片的内部。
> - **JTAG / SWD**：电脑和芯片“对话”时要遵守的两套规矩。不同芯片用的规矩可能不一样。
> - **寄存器（register）**：芯片里的小格子，每个格子存一个数。读写这些格子，就能查看或者改变芯片的情况。
> - **厂商（vendor）**：制造探针的公司。
> - **方法（method）**：挂在某个类型上的函数，用点号调用，比如 `jtag.unlock()`。
> - **句柄（handle）**：握在手上的那张“操作凭证”。后面的 `Jtag<V, S>` 就是一个句柄，你通过它给探针下命令。

先打个比方。

> **💡 生活比喻**
> 想一想手机。手机锁着屏的时候，你什么也干不了。先解锁，才能用普通功能，比如看照片。想付款，还得再验证一次指纹。再假设一件事：不是每个牌子的手机都带付款功能。
>
> 对应到程序里：你手里的手机就是句柄；手机的**牌子**是厂商；锁屏、已解锁、解锁后又验证过，是三种**状态**；手机有哪些功能能用，对应句柄有哪些方法存在。一个功能你能不能用，要同时看两件事：手机是什么牌子，它现在处在哪个状态。

回到探针。很多厂商都造探针。不管是哪一家的探针，都得先**解锁**，才能读写寄存器。还有一些厂商额外支持直接读内存（芯片里存放数据的地方）——但必须先做一次**扩展解锁**，把内存访问端口配置好，才行。

探针的状态是这样走的，从左边看起。实线箭头是换状态；虚线箭头是停在这个状态里能用的方法。

```mermaid
graph LR
    subgraph "所有厂商都要走这一步"
        L["🔒 Locked"] -- "unlock()" --> U["🔓 Unlocked"]
    end
    subgraph "只有内存厂商才有这一步"
        U -- "extended_unlock()" --> E["🔓🧠 ExtendedUnlocked"]
    end

    U -. "read_reg() / write_reg()" .-> U
    E -. "read_reg() / write_reg()" .-> E
    E -. "read_memory() / write_memory()" .-> E

    style L fill:#fee,stroke:#c33
    style U fill:#efe,stroke:#3a3
    style E fill:#eef,stroke:#33c
```

解锁之后到底能用哪些方法，还跟厂商有关。把“哪家厂商”和“哪个状态”交叉起来，就得到一张**能力矩阵**。它回答的问题是：每一种（厂商、状态）的组合下，到底有哪些方法存在。注意，这张表是**二维**的：一个方向是厂商，另一个方向是状态。每个方向，术语叫一个**轴**（axis）。

看图的办法：每行是一种厂商，每列是一种状态，一个格子就是一种组合。右上角那格写着“到不了这里”，因为基础厂商根本没有 `extended_unlock()`，永远走不进 `ExtendedUnlocked`。

```mermaid
block-beta
    columns 4
    space header1["Locked"] header2["Unlocked"] header3["ExtendedUnlocked"]
    basic["基础厂商"]:1 b1["unlock()"] b2["read_reg()<br/>write_reg()"] b3["— 到不了这里 —"]
    memory["内存厂商"]:1 m1["unlock()"] m2["read_reg()<br/>write_reg()<br/>extended_unlock()"] m3["read_reg()<br/>write_reg()<br/>read_memory()<br/>write_memory()"]

    style b1 fill:#ffd,stroke:#aa0
    style b2 fill:#efe,stroke:#3a3
    style b3 fill:#eee,stroke:#999,stroke-dasharray: 5 5
    style m1 fill:#ffd,stroke:#aa0
    style m2 fill:#efe,stroke:#3a3
    style m3 fill:#eef,stroke:#33c
```

难点在这里：要把这张矩阵**完全在编译期**表达出来，而且用静态分发。目标是——在基础探针上调用 `extended_unlock()`，或者在“已解锁但没做扩展解锁”的句柄上调用 `read_memory()`，都直接变成**编译错误**。

> **📖 名词解释**
> - **编译器 / 编译期 / 运行时**：编译器是“程序还没跑之前，先替你检查代码”的那个程序。编译期像做饭前看菜谱——程序还没跑，编译器在逐行检查；运行时才是真正开火炒菜——程序正在跑。
> - **编译错误**：编译器检查时挑出来的毛病。有编译错误，程序根本跑不起来。
> - **静态分发（static dispatch）**：编译器在编译期就替每一次调用定好“到底去执行哪一段代码”，程序运行时不用再查。泛型就是这样：编译器为每一种填进来的具体类型各抄一份专用代码（单态化）。好处是不多花运行时间。
> - **内存访问端口**：调试时专门用来读写芯片内存的一道“出入口”。扩展解锁做的事，就是把它配置好。

### 解决方案：带标记 trait 的 `Jtag<V, S>`

办法是：让句柄 `Jtag<V, S>` 带上两个泛型参数——`V` 是厂商，`S` 是状态。整个方案分三步。先认识几个词。

> **📖 名词解释**
> - **泛型（generic）/ 泛型参数**：泛型是带“空格”的代码模板，用的时候把具体类型填进去；这些空格就叫泛型参数。`V` 和 `S` 就是两个空格。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **标记 trait（marker trait）**：一份**空白**的能力清单——一条要求都不写，只用来当标签。谁贴了这张标签，就表示谁有某种能力。
> - **`impl` 块**：给一个类型写方法的那段代码，以 `impl` 开头。

> **💡 生活比喻**
> 游泳馆的深水区只认标签：入口只看你身上有没有“会游泳”的标签，不问你是谁。
>
> 对应到程序里：`Locked`、`Unlocked`、`ExtendedUnlocked` 是三个状态；`HasRegAccess`、`HasMemAccess` 是两张标签。后面写的方法只认“有没有这张标签”，不认“你是哪一个状态”。

**第 1 步 —— 准备状态令牌和能力标记：**

“令牌”是代表某个状态的小牌子；“能力标记”是贴在牌子上的标签。

```rust,ignore
// ============================================================
// 第 1 步：造出代表状态的小牌子，再准备两张“能力标签”（标记 trait）
// ============================================================
// 核心概念：用“什么都不装”的小结构体（单元结构体）代表三种状态，
// 再用空的标记 trait（marker trait，里面一个方法都没有）给这些状态贴标签，
// 表示它们各自会做哪些事。
// 有了标签，后面的 impl 块就可以按“有没有这种能力”来提条件，
// 不用把具体是哪个状态一个个写死。

use std::marker::PhantomData;

// 代表三种状态的小牌子 —— 它们什么都不装，所以运行时一点开销都没有
struct Locked;
struct Unlocked;
struct ExtendedUnlocked;

// 下面两个标记 trait，就是两张“能力标签”
// ↓ HasRegAccess 是一个空 trait（里面没有方法），只当“标签”用
//   impl HasRegAccess for X 的意思是“X 这个状态有读写寄存器的资格”
trait HasRegAccess {}
impl HasRegAccess for Unlocked {}
impl HasRegAccess for ExtendedUnlocked {}

// ↓ HasMemAccess 也一样，只是只有 ExtendedUnlocked 一个状态贴了这张标签
trait HasMemAccess {}
impl HasMemAccess for ExtendedUnlocked {}
```

> **为什么用标记 trait，而不仅仅是具体状态？**
> 写 `impl<V, S: HasRegAccess> Jtag<V, S>`，意思是：`read_reg()` 在*任何*贴着 `HasRegAccess` 标签的状态里都能用。今天贴这张标签的是 `Unlocked` 和 `ExtendedUnlocked`。要是明天你新增一个 `DebugHalted` 状态，只要加一行：
> `impl HasRegAccess for DebugHalted {}`。所有跟寄存器打交道的函数，自动就能配合它工作——原来的代码一行都不用改。

这就是“只认标签”的好处：明天新来一个状态，只要给它发一张标签，所有认这张标签的方法自动都认它。

**第 2 步 —— 厂商 trait（原始操作）：**

> **📖 名词解释**
> - **原始操作（raw operation）**：直接跟硬件打交道、最底层的几个操作。它们的名字都以 `raw_` 开头。
> - **超 trait（supertrait）/ 子 trait（subtrait）**：写 `trait B: A`，表示 B 是 A 的子 trait，A 是 B 的超 trait（“上级清单”）。想实现 B，就必须先实现 A。
> - **`&self` / `&mut self`**：向自己“借来用一用”。`&self` 是只读地借，`&mut self` 是可写地借。
> - **`()`**：表示“什么都不返回”。
> - **`u8` / `u32` / `u64`**：三种不带负号的整数类型，`u8` 占一个字节（电脑存数据的小单位）。
> - **`&[u8]` / `&mut [u8]`**：一段字节。带 `&` 是只读地借来看，带 `&mut` 是可写地借着改。

各家厂商的差别，全被关在这一层。外面的句柄只负责调用这些原始操作，自己不碰硬件。

```rust,ignore
// ============================================================
// 第 2 步：厂商 trait —— 规定直接操作硬件的“原始操作”
// ============================================================
// 核心概念：各家厂商的差别，全都被关在“原始操作”这一层（名字以 raw_ 开头的方法）。
// 外面的包装器 Jtag<V, S> 只调用这些 raw_* 方法，自己不碰硬件。
// JtagMemoryVendor 是 JtagVendor 的子 trait（subtrait），表示“能力更多一层”：
// 它的上级清单（超 trait）就是 JtagVendor。

// 每一家探针厂商都要做到这几件事
// ↓ raw_unlock(&mut self)：可写地借来用一用，执行解锁的一串操作，什么都不返回（返回 ()）
//   raw_read_reg(&self, addr) -> u32：只读借用，按地址 addr 读一个寄存器，把读到的数返回
trait JtagVendor {
    fn raw_unlock(&mut self);
    fn raw_read_reg(&self, addr: u32) -> u32;
    fn raw_write_reg(&mut self, addr: u32, val: u32);
}

// 支持读写内存的厂商，还要额外做到这几件事
// ↓ JtagMemoryVendor: JtagVendor 表示前者是后者的子 trait
//   想实现 JtagMemoryVendor，就必须先实现 JtagVendor（这是上级清单的要求）
trait JtagMemoryVendor: JtagVendor {
    fn raw_extended_unlock(&mut self);
    fn raw_read_memory(&self, addr: u64, buf: &mut [u8]);
    fn raw_write_memory(&mut self, addr: u64, data: &[u8]);
}
```

**第 3 步 —— 带条件 `impl` 块的包装器：**

> **📖 名词解释**
> - **包装器（wrapper）**：套在外面的一层。它不自己干活，只把你下的命令转交给里面的厂商。
> - **`PhantomData<S>`**：一张不占内存的占位标签。它让结构体“记着”自己处在哪个状态 `S`。
> - **泛型约束（constraint）**：写在泛型参数后面的条件。`V: JtagVendor` 读作“`V` 必须做到 `JtagVendor` 清单上的事”。带条件的 `impl` 块，意思是“条件满足时，这些方法才存在”。
> - **`Self`**：在 `impl` 块里，指“正在给它写方法的这个类型”。
> - **消费（consume）**：把一个值的所有权拿走。`unlock(mut self)` 拿走了旧句柄，从那以后旧句柄就不能再用。

现在把能力矩阵的格子，一个一个写出来：

```rust,ignore
// ============================================================
// 第 3 步：包装器 Jtag<V, S> —— 每个 impl 块带不同的条件，正好拼出能力矩阵
// ============================================================
// 核心概念：每个 impl 块开头的条件（泛型约束）都不一样，
// 各自代表能力矩阵里的一个格子。
// 只有厂商和状态都满足条件时，这个块里的方法才存在。
// V 代表厂商（一个空格），S 代表状态（一个空格，不填时默认是 Locked）。

// ↓ <V, S = Locked>：S 不填时默认是 Locked，所以 Jtag<V> 和 Jtag<V, Locked> 是一个意思
struct Jtag<V, S = Locked> {
    vendor: V,
    _state: PhantomData<S>,
}

// 造句柄 —— 一律从 Locked（锁着）开始
// ↓ impl<V: JtagVendor> Jtag<V, Locked>：这块的方法只属于 Locked 状态
impl<V: JtagVendor> Jtag<V, Locked> {
    // ↓ new(vendor: V) -> Self：收下一个厂商，交还一个 Locked 状态的句柄
    fn new(vendor: V) -> Self {
        Jtag { vendor, _state: PhantomData }
    }

    // ↓ unlock(mut self) -> Jtag<V, Unlocked>
    //   拿走旧句柄（mut self：要能改动里面的 vendor），
    //   旧句柄从此作废（被消费了），交还一个 Unlocked 状态的新句柄
    fn unlock(mut self) -> Jtag<V, Unlocked> {
        self.vendor.raw_unlock(); // → 转手交给厂商自己的原始解锁操作去做
        Jtag { vendor: self.vendor, _state: PhantomData }
    }
}

// 读写寄存器 —— 任何厂商都行，状态只要贴着 HasRegAccess 标签就行
// ↓ <V: JtagVendor, S: HasRegAccess>：厂商、状态各提一个条件
//   状态只要有读写寄存器的资格，read_reg/write_reg 就存在
impl<V: JtagVendor, S: HasRegAccess> Jtag<V, S> {
    fn read_reg(&self, addr: u32) -> u32 {
        self.vendor.raw_read_reg(addr)
    }
    fn write_reg(&mut self, addr: u32, val: u32) {
        self.vendor.raw_write_reg(addr, val);
    }
}

// 扩展解锁 —— 只有内存厂商才有，而且只能从 Unlocked 出发
// ↓ <V: JtagMemoryVendor>：只有内存厂商才有这个方法
//   <..., Unlocked>：只有手里是 Unlocked 状态时，才能做扩展解锁
impl<V: JtagMemoryVendor> Jtag<V, Unlocked> {
    fn extended_unlock(mut self) -> Jtag<V, ExtendedUnlocked> {
        self.vendor.raw_extended_unlock();
        Jtag { vendor: self.vendor, _state: PhantomData }
    }
}

// 读写内存 —— 只有内存厂商才有，而且只属于 ExtendedUnlocked
// ↓ <V: JtagMemoryVendor, S: HasMemAccess>：两道门，两道都要过
//   厂商得是内存厂商，状态还得有读写内存的资格，这两个方法才存在
impl<V: JtagMemoryVendor, S: HasMemAccess> Jtag<V, S> {
    fn read_memory(&self, addr: u64, buf: &mut [u8]) {
        self.vendor.raw_read_memory(addr, buf);
    }
    fn write_memory(&mut self, addr: u64, data: &[u8]) {
        self.vendor.raw_write_memory(addr, data);
    }
}
```

回头看，每个 `impl` 块正好对应能力矩阵里的一个格子（或者一整行）。整张矩阵都由编译器把关，程序里没有任何一处运行时检查。也就是说，写错的地方不是在炒菜（运行时）时才冒出来，而是在看菜谱（编译期）时就被拦住了。

### 厂商实现：每家厂商只写一个结构体

接下来，替真正的硬件把这些原始操作写出来。添加一家厂商，你要做的只是写出**一个结构体**，在它上面实现那些原始方法。不用为每种状态再复制一份结构体，也不用写委托样板代码——就是那种一行行“转手交给别人做”的重复代码。

> **📖 名词解释**
> - **委托（delegate）**：自己不动手，把活转交给里面那一层去做。
> - **样板代码（boilerplate）**：几乎每处长得都一样、却又不得不写的重复代码。

```rust,ignore
// ============================================================
// 厂商实现：针对具体的硬件，把原始操作真正写出来
// ============================================================
// 核心概念：每家厂商只写一个结构体，在它身上实现 JtagVendor（内存厂商再外加 JtagMemoryVendor）。
// 不用为每种状态复制一份结构体，也不用写“转手叫别人做”的重复代码——
// 状态这件事，全交给 PhantomData 去记。

// 厂商 A：基础探针 —— 只会读写寄存器
// 函数体里 /* ... */ 写的是“这一步要做哪件硬件操作”（真正的代码省略了）：
//   TAP 是芯片里的调试接口；DR 是数据寄存器；扫描 = 把数据一位一位地移进移出
struct BasicProbe { port: u16 }

impl JtagVendor for BasicProbe {
    fn raw_unlock(&mut self)                    { /* 让 TAP 复位的一串信号 */ }
    fn raw_read_reg(&self, addr: u32) -> u32    { /* 扫描 DR 读出数据 */ 0 }
    fn raw_write_reg(&mut self, addr: u32, val: u32) { /* 扫描 DR 写入数据 */ }
}
// BasicProbe 没有实现 JtagMemoryVendor。
// 所以在 Jtag<BasicProbe, _> 上调用 extended_unlock()，编译不过。

// 厂商 B：全功能探针 —— 寄存器和内存都会
// ↓ DapProbe 同时实现了 JtagVendor 和 JtagMemoryVendor，所以能力齐全
//   SWD 是另一套调试规矩；DPIDR 是调试口的“身份编号”寄存器；AP 是访问端口；MEM-AP 是内存访问端口
struct DapProbe { serial: String }

impl JtagVendor for DapProbe {
    fn raw_unlock(&mut self)                    { /* 切换到 SWD，读出 DPIDR */ }
    fn raw_read_reg(&self, addr: u32) -> u32    { /* 读 AP 里的寄存器 */ 0 }
    fn raw_write_reg(&mut self, addr: u32, val: u32) { /* 往 AP 的寄存器里写 */ }
}

// ↓ 想实现 JtagMemoryVendor，就得先满足它上级清单 JtagVendor 的要求（上面已经做到了）
impl JtagMemoryVendor for DapProbe {
    fn raw_extended_unlock(&mut self)           { /* 选中 MEM-AP，再上电 */ }
    fn raw_read_memory(&self, addr: u64, buf: &mut [u8])  { /* 经 MEM-AP 读内存 */ }
    fn raw_write_memory(&mut self, addr: u64, data: &[u8]) { /* 经 MEM-AP 写内存 */ }
}
```

要看的是结构：`BasicProbe` 只实现了 `JtagVendor`，`DapProbe` 多实现了一个 `JtagMemoryVendor`。就这一点差别，决定了它们各自能走到矩阵里的哪些格子。

### 编译器阻止了什么

下面是四种写错的尝试。它们全都过不了编译：

| 你试着做的事 | 编译器报的错 | 为什么 |
|---------|-------|-----|
| 探针还锁着，就想读寄存器：`Jtag<_, Locked>::read_reg()` | no method `read_reg`（没有这个方法） | `Locked` 没有 `HasRegAccess` 这张标签 |
| 基础探针想做扩展解锁：`Jtag<BasicProbe, _>::extended_unlock()` | no method `extended_unlock`（没有这个方法） | `BasicProbe` 没有实现 `JtagMemoryVendor` |
| 解锁了但没做扩展解锁，就想读内存：`Jtag<_, Unlocked>::read_memory()` | no method `read_memory`（没有这个方法） | `Unlocked` 没有 `HasMemAccess` 这张标签 |
| 调用 `unlock()` 两次 | value used after move（值已经交出去了，还在用） | `unlock()` 消费了 `self` |

> **📖 名词解释**
> - **`_`**：表格里的 `_` 是占位符，意思是“这里填哪家厂商都一样”。
> - **panic**：程序报错并当场停下。
> - **`Option`**：一个“可能有、也可能没有”的盒子。有就是 `Some`，没有就是 `None`。
> - **枚举（enum）**：“多选一”的盒子，只能是其中一种情况。

这四个错误全都在**编译期**就被抓住了。程序里没有 panic，没有 `Option`，也没有一个运行时的状态枚举来回答“现在能不能做”。

### 编写泛型函数：只提自己需要的条件

你自己写函数时，可能也想让它同时对付好几种（厂商、状态）组合。做法是：在签名里只写它真正在乎的条件。

> **📖 名词解释**
> - **签名（signature）**：函数的第一行，写明函数名、泛型参数、参数和返回类型。
> - **硬编码（hardcode）**：把某个具体的值直接写死在代码里，情况一变就得改代码。

```rust,ignore
// ============================================================
// 编写泛型函数 —— 函数签名只写它真正在乎的那几个条件
// ============================================================
// 核心概念：泛型函数开头的 trait 约束，决定了它能接受哪些（厂商, 状态）组合。
// 条件提得越宽松，函数越通用；提得越严格，能用的场合就越少。
// 这正是标记 trait 的好处：按“有没有这种能力”提条件，而不是把某个具体状态写死。

/// 任何厂商都能用；状态只要有读写寄存器的资格就行。
// ↓ <V: JtagVendor, S: HasRegAccess>：厂商得做到 JtagVendor，状态得贴着 HasRegAccess 标签
//   至于是 Unlocked 还是 ExtendedUnlocked，它不管
fn read_idcode<V: JtagVendor, S: HasRegAccess>(jtag: &Jtag<V, S>) -> u32 {
    jtag.read_reg(0x00)
}

/// 只有内存厂商才编译得过，而且状态得是 ExtendedUnlocked（唯一有内存访问资格的状态）。
// ↓ <V: JtagMemoryVendor, S: HasMemAccess>：两个条件，更严格
//   厂商得是内存厂商，状态还得能读写内存，才调得动 read_memory
fn dump_firmware<V: JtagMemoryVendor, S: HasMemAccess>(jtag: &Jtag<V, S>) {
    // ↓ 造一个 256 字节的缓冲区（临时装数据的地方），先全部填 0
    let mut buf = [0u8; 256];
    // → 从地址 0x0800_0000 开始读出数据，装进缓冲区
    jtag.read_memory(0x0800_0000, &mut buf);
}
```

`read_idcode` 不在乎你手里是 `Unlocked` 还是 `ExtendedUnlocked`——它只要求 `HasRegAccess` 这张标签。用游泳馆的话说：门口只认标签，不问你叫什么。这就是标记 trait 比“在签名里硬编码某个具体状态”强的地方：明天多出一个贴着同样标签的状态，这个函数自动就能用。

### 相同模式，不同领域：存储后端

这套双轴技术不是硬件专用。换一个完全不同的领域：一个存储层，也就是程序里负责存数据、读数据的那部分。其中一些后端支持事务。你会发现，结构一模一样。

> **📖 名词解释**
> - **存储后端（storage backend）**：真正在底下存数据的那个角色，比如一个文件，或者一个数据库。
> - **事务（transaction）**：把几个操作捆成一组。要么全部生效，要么全部不算数，不会只做一半。
> - **`Vec<u8>`**：一串字节排成的列表。
> - **`todo!()`**：一个占位记号，意思是“这里还没写”。程序运行到它就会 panic。它提醒你：这是示意代码，省略了真正的构造过程。

> **💡 生活比喻**
> 用铅笔打草稿。动笔之前，先说好“接下来这段可以反悔”；写满意了，用钢笔誊清楚，定稿；不满意，就拿橡皮全擦掉，回到动笔之前的样子。
>
> 对应到程序里：说好“可以反悔”是 `begin()`，钢笔定稿是 `commit()`，橡皮擦掉是 `rollback()`。

```rust,ignore
// ============================================================
// 同一套写法换个领域：带事务的存储后端
// ============================================================
// 核心概念：双轴模式不是硬件专用。这里是存数据的一层——
// “谁提供的”（后端厂商）和“它处在什么状态”（Closed / Open / InTransaction）也是两个轴。
// 纯文件后端只实现 StorageBackend，调 begin() 就编译不过；
// 数据库后端再额外实现 TransactionalBackend，事务的那一圈操作就都能用了。

// 三种状态：关着、开着、正在事务中
struct Closed;
struct Open;
struct InTransaction;

// ↓ HasReadWrite 是一张标记 trait 标签：Open 和 InTransaction 都贴着它，表示都能读写
trait HasReadWrite {}
impl HasReadWrite for Open {}
impl HasReadWrite for InTransaction {}

// 厂商 trait：规定直接存取数据的原始操作
// ↓ raw_read 返回 Option<Vec<u8>> —— Some 表示找到了值，None 表示这个键（key）不存在
trait StorageBackend {
    fn raw_open(&mut self);
    fn raw_read(&self, key: &[u8]) -> Option<Vec<u8>>;
    fn raw_write(&mut self, key: &[u8], value: &[u8]);
}

// ↓ TransactionalBackend 是 StorageBackend 的子 trait，多了事务方面的能力
trait TransactionalBackend: StorageBackend {
    fn raw_begin(&mut self);
    fn raw_commit(&mut self);
    fn raw_rollback(&mut self);
}

// 包装器（和 Jtag<V, S> 一个套路）
// ↓ <B, S = Closed>：B 是后端厂商，S 是状态（不填时默认 Closed）
struct Store<B, S = Closed> { backend: B, _s: PhantomData<S> }

// ↓ 下面四个 impl 块，对应矩阵里的几个格子：Closed 时只能 open；
//   贴着 HasReadWrite 标签的状态能 read / write；
//   只有支持事务的后端，才能从 Open 走到 InTransaction，再走回来
impl<B: StorageBackend> Store<B, Closed> {
    fn open(mut self) -> Store<B, Open> { self.backend.raw_open(); /* ... */ todo!() }
}
impl<B: StorageBackend, S: HasReadWrite> Store<B, S> {
    fn read(&self, key: &[u8]) -> Option<Vec<u8>>  { self.backend.raw_read(key) }
    fn write(&mut self, key: &[u8], val: &[u8])    { self.backend.raw_write(key, val) }
}
impl<B: TransactionalBackend> Store<B, Open> {
    fn begin(mut self) -> Store<B, InTransaction>   { /* ... */ todo!() }
}
impl<B: TransactionalBackend> Store<B, InTransaction> {
    fn commit(mut self) -> Store<B, Open>           { /* ... */ todo!() }
    fn rollback(mut self) -> Store<B, Open>         { /* ... */ todo!() }
}
```

一个纯文件后端只实现 `StorageBackend`——所以 `begin()` 编译不过。在这个例子里，它就像手里只有钢笔：没有 `begin()` 这个方法，也就谈不上反悔。一个数据库后端额外实现 `TransactionalBackend`——完整的 `Open → InTransaction → Open` 循环就能用了。

### 何时使用此模式

先认识表里的几个词。

> **📖 名词解释**
> - **零成本**：写法更方便了，编译出来的代码却和亲手写的高效代码一样快，不多花性能。
> - **vtable**：一张“该找谁”的对照表。程序运行时查它，才知道这一次该调用哪段代码。
> - **`dyn`（动态分发）/ trait 对象**：不把具体类型写死，等程序跑起来再决定是哪个类型。代价是每次调用都要查 vtable。
> - **运行时多态（polymorphism）**：多态是“同一段代码能对付不同的具体类型”。运行时多态就是：具体是哪个类型，等程序跑起来才决定，靠的就是 `dyn`。
> - **关联类型（associated type）**：trait 里留的一个空格，用 `type` 声明，写明“跟它配套的某个东西是什么类型”。

什么时候该用双轴模式？出现下面这些信号，它就合适：

| 出现的信号 | 为什么双轴模式合适 |
|--------|--------------------|
| 有两个互相独立的方向：“谁提供的”和“它处在什么状态” | 一组带条件的 `impl` 块正好排成矩阵，两个方向一次写清 |
| 有的提供者能力严格更多（别人会的它都会，还多几样） | 超 trait（`MemoryVendor: Vendor`）+ 有条件的 `impl` 块 |
| 用错状态或用错能力，会造成安全问题或正确性 bug | 在编译期就防住，好过等到运行时再检查 |
| 你想要静态分发（不用 vtable） | `PhantomData` + 泛型 = 零成本 |

出现下面这些信号，就该考虑更简单的办法：

| 出现的信号 | 考虑更简单的办法 |
|--------|---------------------------|
| 只有一个方向会变（要么是状态，要么是厂商，不是两个都变） | 单轴的类型状态，或者普通的 trait 对象 |
| 有三个或更多互相独立的方向 | 上面的 Config Trait 模式：把这些方向打包进关联类型 |
| 可以接受运行时多态 | `enum` 状态 + `dyn` 分发，更简单 |

> **当两个轴变成三个或更多时：**
> 假设你发现自己在写 `Handle<V, S, D, T>`——厂商、状态、调试级别、传输方式，一共四个泛型参数。这么长的参数列表，其实是在提醒你：该换种写法了。
> 可以考虑把*厂商*这个方向折叠起来，放进一个 config trait 的关联类型里
> （也就是本章前面的 [Config Trait 模式](#config-trait-模式--驯服泛型参数爆炸)），
> 只把*状态*留作泛型参数：`Handle<Cfg, S>`。Config trait 把 `type Vendor`、`type Transport` 等打包进一个参数，
> 而状态这个方向，照样保留“只能在编译期按规矩转换”的保证。这是一种顺理成章的升级，不是推倒重写——你只是把跟厂商有关的类型
> 搬进 `Cfg`，类型状态的那套机制原封不动。

> **核心要点：** 双轴模式是类型状态和基于 trait 的抽象合在一起用，两者各管一个方向。每个 `impl` 块对应（厂商 × 状态）矩阵里的一个格子。整张矩阵由编译器把关——没有运行时的状态检查，不会因为出现“不可能的状态”而 panic，而且零成本。

---

### 练习：类型安全的状态机 ★★（约 30 分钟）

动手做一做：用类型状态模式搭一个交通灯状态机。灯必须按 `Red → Green → Yellow → Red` 的顺序变，别的顺序一律不许。

> **📖 名词解释**
> - **状态机（state machine）**：一本“进度记录册”，记着现在做到哪一步、这一步是什么情况。这里的交通灯只会处在红、绿、黄三种情况中的一种，而且只能按固定顺序变。

<details>
<summary>🔑 答案</summary>

```rust
// ============================================================
// 练习答案：类型安全的交通灯状态机
// ============================================================
// 核心概念：用类型状态逼着灯按 Red → Green → Yellow → Red 的顺序循环。
// 每变一次灯，旧灯都被交出去（消费 self），换回一个新类型；顺序错了就编译不过。

use std::marker::PhantomData;

struct Red;
struct Green;
struct Yellow;

// ↓ 泛型参数 State 记着现在亮的是哪种颜色；PhantomData 不占内存
struct TrafficLight<State> {
    _state: PhantomData<State>,
}

// ↓ 红灯（Red）只会两件事：new（开灯）和 go（变绿灯）
impl TrafficLight<Red> {
    fn new() -> Self {
        println!("🔴 Red — STOP");
        TrafficLight { _state: PhantomData }
    }

    // ↓ go(self) -> TrafficLight<Green>：交出红灯，换回一个绿灯
    fn go(self) -> TrafficLight<Green> {
        println!("🟢 Green — GO");
        TrafficLight { _state: PhantomData }
    }
}

// ↓ 绿灯（Green）只会一件事：caution（变黄灯）
impl TrafficLight<Green> {
    fn caution(self) -> TrafficLight<Yellow> {
        println!("🟡 Yellow — CAUTION");
        TrafficLight { _state: PhantomData }
    }
}

// ↓ 黄灯（Yellow）只会一件事：stop（变红灯）
impl TrafficLight<Yellow> {
    fn stop(self) -> TrafficLight<Red> {
        println!("🔴 Red — STOP");
        TrafficLight { _state: PhantomData }
    }
}

fn main() {
    let light = TrafficLight::new(); // 红灯
    let light = light.go();          // 绿灯
    let light = light.caution();     // 黄灯
    let _light = light.stop();       // 红灯

    // light.caution(); // ❌ 编译错误：红灯（Red）上没有 `caution` 这个方法
    // TrafficLight::new().stop(); // ❌ 编译错误：红灯（Red）上没有 `stop` 这个方法
}
```

**核心要点**：不按顺序换灯，是编译错误，不是运行时 panic。

</details>

***
