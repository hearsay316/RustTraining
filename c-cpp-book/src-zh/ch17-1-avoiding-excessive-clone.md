## 避免过多的 clone() {#avoiding-excessive-clone}

> **你将学到什么：** 为什么在 Rust 里，到处调用 `.clone()` 是一种代码坏味道（code smell）；怎样重新安排所有权，把不必要的复制去掉；还有哪几种具体的写法，一出现就说明所有权的设计出了问题。

- 从 C++ 过来的人，会觉得 `.clone()` 是个安全的默认做法——“复制一份就行”。可是复制得太多，会把所有权的问题盖住，还会拖慢程序。
- **经验法则**：如果你调用 `.clone()` 只是为了让借用检查器满意，那你多半应该重新安排所有权，而不是复制。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **代码坏味道（code smell）**：光看语法并没有错，程序也能跑，可它“闻起来不对劲”：往往说明背后藏着一个设计上的隐患。`.clone()` 就是典型的一种：用一次不算犯错，可是到处都在用，就该停下来想一想。
> - **`.clone()`**：给一份数据再做一个一模一样的副本。要是这份数据放在堆（仓库）里，复制就得另外找地方、把内容照抄一遍，这两件事都要花时间。它和移动不一样：移动只是换一个主人，不用抄（第 7 章讲过）。
> - **分配（allocation）**：在堆上给数据找一块地方。这一节里说的“零分配”，就是“一次堆空间都不用找”，所以快。
> - **借用检查器（borrow checker）**：编译器里专门检查借用规不规矩的那一部分（第 7 章讲过）。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move，移动）以后，自己就不能再用了。这里说的“重新安排所有权”，就是重新想一想：这份数据到底该归谁，谁只是借来用一用。

先打个比方。

> **💡 生活比喻**
> 同学想看你手里的一本书。他有三种办法：向你借（看完就还，书还是你的）；去复印一整本（费纸、费时间，但他自己就有了一本）；或者让你把书直接送给他（书归他了，你手上就没有了）。
>
> 很多时候对方只是想“看一眼”，借给他就够了，根本用不着复印。到处调用 `.clone()`，就是不管谁想看，都给他复印一本：复印出来的书越来越多，纸和时间都白白花掉。
>
> 对应到程序里：书是一份数据；借书是借用（比如 `&str`）；复印是 `.clone()`；把书送人是移动（move）。

### 什么时候 clone() 是错的

先看一个错的做法，再看改对以后的做法。

```rust
// 错误做法：只是为了把一个 String 交给一个只读它的函数，就先复制一份
fn log_message(msg: String) {  // 没有必要地拿走了所有权
    println!("[LOG] {}", msg);
}
let message = String::from("GPU test passed");
log_message(message.clone());  // 浪费：另外分配了一整个新的 String
log_message(message);           // 原件被用掉了——刚才的 clone 白做了
```

```rust
// 正确做法：接收一个借用——零分配
fn log_message(msg: &str) {    // 只是借用，不拥有
    println!("[LOG] {}", msg);
}
let message = String::from("GPU test passed");
log_message(&message);          // 不 clone，不分配
log_message(&message);          // 可以再调用一次——message 没有被用掉
```

错在哪里？第一个例子里，函数的参数写的是 `msg: String`。这意味着调用它时，要把整个 `String` 的所有权交给它。这样一来，把原件 `message` 传进去，`message` 就被用掉了，后面没法再用——于是有人就想到，先用 `.clone()` 复制一份。可是你看最后一行：原件照样能传进去。这恰恰说明，前面那次复制完全是白做的。真正的问题出在函数的签名上，而不是“要不要复制”：这个函数只是读一读这段文字，根本不需要拥有它。

第二个例子把参数改成了 `&str`，也就是一段文字的借用。函数只借来读，不拿走所有权，所以 `message` 一直留在你手里，想调用几次就调用几次，一次复制、一次分配都没有。

> **📖 名词解释**
> - **签名（signature）**：函数开头那一行写的内容：函数叫什么，接收哪些参数、各是什么类型，返回什么。`fn log_message(msg: String)` 和 `fn log_message(msg: &str)` 的区别，就在签名的参数类型上。
> - **`&str`**：一段文字的借用。`String` 是自己拥有文字的类型；`&str` 只是借来指向一段文字，并不拥有它（第 5 章讲过）。

### 真实例子：返回 `&str`，而不是复制一份

```rust
// 例子：healthcheck.rs——返回的是一个借来的视图，零分配
pub fn serial_or_unknown(&self) -> &str {
    self.serial.as_deref().unwrap_or(UNKNOWN_VALUE)
}

pub fn model_or_unknown(&self) -> &str {
    self.model.as_deref().unwrap_or(UNKNOWN_VALUE)
}
```

这两个函数都不复制数据。`as_deref()` 把 `Option` 盒子里自己拥有数据的那个值，换成一个借来的 `&str` 来看；`unwrap_or(UNKNOWN_VALUE)` 的意思是：盒子里有东西就用它，是空的就用默认值 `UNKNOWN_VALUE`（名字的意思是“未知的值”）。

用 C++ 写，对应的做法是返回 `const std::string&` 或 `std::string_view`——可是在 C++ 里，这两个都不做生命周期检查。在 Rust 里，借用检查器保证返回的那个 `&str` 不会比 `self` 活得久。

“不会比 `self` 活得久”是什么意思？只要你手里还拿着这个返回的 `&str`，编译器就不许把 `self`（连同它背后的数据）扔掉，所以这个引用永远不会指向一份数据已经没了的地方。

> **📖 名词解释**
> - **`self`**：方法被调用时，调用它的那个对象自己。`&self` 表示只是借来用，不拿走它。
> - **`const std::string&`**：C++ 里对一个字符串的只读引用：只看，不改，也不拥有。
> - **`std::string_view`**：C++ 里“只看一段文字、不拥有它”的类型，和 Rust 的 `&str` 很像。
> - **生命周期检查**：编译器替你核对，借来的东西有没有比它的主人活得久（第 7 章讲过）。

### 真实例子：静态字符串切片——完全不碰堆

```rust
// 例子：healthcheck.rs——编译期就定好的字符串表
const HBM_SCREEN_RECIPES: &[&str] = &[
    "hbm_ds_ntd", "hbm_ds_ntd_gfx", "hbm_dt_ntd", "hbm_dt_ntd_gfx",
    "hbm_burnin_8h", "hbm_burnin_24h",
];
```

在 C++ 里，这种表通常会写成 `std::vector<std::string>`（第一次用到时才在堆上分配）。Rust 的 `&'static [&'static str]` 直接放在只读内存里——运行时零开销。

> **📖 名词解释**
> - **字符串切片（string slice）**：就是 `&str`，指向一段文字的借用。标题里的“静态”，意思是这段文字在程序运行的整个期间都在。
> - **`'static`**：一种生命周期标记，意思是“在程序运行的整个期间都一直存在”。`&'static [&'static str]` 读作：一个借用，指向一串 `&str`，而且这个借用和这串里的每一段文字，都是整个程序运行期间一直存在的。
> - **只读内存**：程序里放着固定不变的数据的那一块地方，运行的时候不许改。写死在代码里的文字就放在这里。
> - **`std::vector<std::string>`**：C++ 里“装了很多个字符串的动态数组”，和 Rust 的 `Vec<String>` 类似。

### 什么时候 clone() 是合适的

`.clone()` 并不是一律不能用。下面这几种情况，用它是对的：

| **情况** | **为什么这时 clone 没问题** | **例子** |
|--------------|--------------------|-----------|
| 在多个线程之间共享：`Arc::clone()` | 只是把引用计数加 1（约 1 纳秒），不复制数据 | `let flag = stop_flag.clone();` |
| 要把数据移交给新开的线程 | 线程需要一份属于自己的数据 | `let ctx = ctx.clone(); thread::spawn(move \|\| { ... })` |
| 从 `&self` 的字段里取值 | 没法从借用里把值移走 | 要返回归自己所有的 `String` 时，写 `self.name.clone()` |
| 包在 `Option` 里的小型 `Copy` 类型 | 用 `.copied()` 比 `.clone()` 意思更清楚 | 对 `Option<&u32>` 用 `opt.get(0).copied()`，得到 `Option<u32>` |

> **📖 名词解释**
> - **`Arc::clone()`**：给 `Arc` 多记一个“正在用的人”。它只是把引用计数加 1，不复制数据（第 13 章讲过）。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人（第 13 章讲过）。“新开的线程”是用 `thread::spawn` 叫来的一个新工人。
> - **字段（field）**：结构体里的每一项。`self.name` 就是 `self` 上的 `name` 字段。“没法从借用里把值移走”是说：你手里只有借来的 `&self`，借来的东西不是你的，不能把里面归主人所有的值直接拿走。想交出一个自己拥有的 `String`，就只好复制一份。
> - **`Option<&u32>` 和 `.copied()`**：`Option<&u32>` 是“盒子里可能装着一个小整数的借用”。`.copied()` 把借来的整数照着抄一个小副本，于是得到 `Option<u32>`。`u32` 是 `Copy` 类型，抄一个整数非常便宜，用 `.copied()` 这个名字也更清楚地说明了“只是抄了一个小副本”。

### 真实例子：用 Arc::clone 在线程之间共享

```rust
// 例子：workload.rs——Arc::clone 很便宜（只是把引用计数加 1）
let stop_flag = Arc::new(AtomicBool::new(false));
let stop_flag_clone = stop_flag.clone();   // 约 1 纳秒，不复制数据
let ctx_clone = ctx.clone();               // 复制一份上下文，好把它移进线程

let sensor_handle = thread::spawn(move || {
    // ...这里会用到 stop_flag_clone 和 ctx_clone
});
```

> **💡 生活比喻**
> 几个工人合用一间房。门口挂一块计数牌，记着“现在有几人在用”，最后一个走的人负责关灯。`Arc::clone()` 只是在牌子上加 1，多算一个人，房间本身不用再造一间。所以它非常便宜：大约 1 纳秒，而且不复制数据。
>
> 对应到程序里：房间是 `stop_flag` 背后的数据；计数牌是引用计数；在牌子上加 1，是 `Arc::clone()`（也就是对 `Arc` 调用 `.clone()`）；新来的那个人，是要用这份数据的新线程。

`ctx_clone` 那一行是另一种情况：新开的线程什么时候做完说不准，它可能比创建它的函数活得还久，所以不能借用那个函数里的局部变量，只能自己带一份走。`move ||` 里的 `move`，就是让这个闭包把用到的东西一起带走（第 12、13 章讲过）。

### 检查清单：我该不该 clone？

1. **能不能改成接收 `&str` / `&T`，而不是 `String` / `T`？** → 用借用，别复制
2. **能不能重新安排，让这份数据用不着两个主人？** → 改成按引用传递，或者利用作用域
3. **我调用的是 `Arc::clone()` 吗？** → 那没问题，它是 O(1)
4. **我是不是要把数据移交给线程或闭包？** → 那就必须复制
5. **我是不是在热循环里复制？** → 先做性能分析，再考虑改成借用或 `Cow<T>`

> **📖 名词解释**
> - **按引用传递（pass by reference）**：不把数据本身交出去，只把“东西在哪儿”告诉对方，让对方借来用。
> - **作用域（scope）**：一个变量还“活着”的那段代码范围，通常就是它所在的那对大括号 `{ }` 里面（第 7 章讲过）。把作用域安排好，有时就能让“两个人同时都要用它”变成“一前一后用”，也就用不着复制了。
> - **O(1)**：不管数据有多大，花的时间都差不多，是个固定的量。
> - **热循环（hot loop）**：程序里被执行得最频繁的那段循环。在热循环里复制，一次一次累积起来，就会明显拖慢程序。
> - **性能分析（profiling）**：用工具量一量，程序的运行时间到底花在了哪些地方。
> - **`Cow<T>`**：下面马上要讲的一种类型：能借用就借用，必须复制时才复制。

----

## `Cow<'a, T>`：写时复制（Clone-on-Write）——能借用就借用，必须复制时才复制

`Cow`（Clone on Write，“写时复制”）是一个枚举，里面装的**要么**是一个借来的引用，**要么**是一个归你所有的值。它就是 Rust 版的这句话：“能不分配就不分配，可要是你需要修改，那就分配。”C++ 里没有直接对应的东西——最接近的，是一个有时候返回 `const std::string&`、有时候返回 `std::string` 的函数。

先打个比方。

> **💡 生活比喻**
> 你从图书馆借了一本手册，想在上面做笔记。规矩是：借来的书上不能写字。于是有两个办法：只是看看，就把“这本书在哪个书架”记在便条上，原书一本不动；真要往上写，就先复印一本，在复印本上写。
>
> 最后交到你手上的，是两种东西里的一种：一张写着“原书在哪儿”的便条（借来的），或者一本你自己拥有的本子（比如复印出来的那本）。不管是哪一种，你翻开看的动作都一样。
>
> 对应到程序里：原书是传进来的那段文字（`&str`）；写着位置的便条是 `Cow::Borrowed`；你自己的本子是 `Cow::Owned`；“翻开看的动作都一样”，是 `Cow` 能自动当成 `&str` 来用（靠的是 `Deref`，下面会讲）。

> **📖 名词解释**
> - **`Cow<'a, T>`**：标准库里的一个枚举，名字是 Clone on Write 的缩写，“写的时候才复制”。它只有两种情况：`Cow::Borrowed`（里面是一个借来的引用）和 `Cow::Owned`（里面是一个归你所有的值）。`<'a, T>` 里的 `T` 是里面装的值的类型，`'a` 是那个借来的引用能活多久的标记，也就是生命周期（第 7 章讲过）。
> - **写时复制（Clone on Write）**：能借用就先借用；只有真要修改内容的时候，才复制一份自己的来改。

### 为什么需要 `Cow`

```rust
// 不用 Cow——你只能二选一：要么总是借用，要么总是复制
fn normalize(s: &str) -> String {          // 总是要分配！
    if s.contains(' ') {
        s.replace(' ', "_")               // 新的 String（需要分配）
    } else {
        s.to_string()                     // 没有必要的分配！
    }
}

// 用 Cow——没改动时就借用，只有修改时才分配
use std::borrow::Cow;

fn normalize(s: &str) -> Cow<'_, str> {
    if s.contains(' ') {
        Cow::Owned(s.replace(' ', "_"))    // 要分配（必须修改）
    } else {
        Cow::Borrowed(s)                   // 零分配（原样传过去）
    }
}
```

两个函数做的是同一件事：把字符串里的空格换成下划线（`normalize` 就是“规范化”）。不用 `Cow` 的那个，返回类型写死了是 `String`，所以不管输入里有没有空格，都得新造一个 `String`——哪怕一个空格都没有，也要走 `s.to_string()`，白白复制一遍。用了 `Cow` 的那个，不需要修改时就把借来的 `s` 原样传出去（`Cow::Borrowed`），一次分配都不做；只有真的要修改，才造一个新的 `String`（`Cow::Owned`）。

### `Cow` 是怎样工作的

```rust
use std::borrow::Cow;

// Cow<'a, str> 本质上就是下面这样：
// enum Cow<'a, str> {
//     Borrowed(&'a str),     // 零成本的引用
//     Owned(String),          // 分配在堆上的、归你所有的值
// }

fn greet(name: &str) -> Cow<'_, str> {
    if name.is_empty() {
        Cow::Borrowed("stranger")         // 静态字符串——不用分配
    } else if name.starts_with(' ') {
        Cow::Owned(name.trim().to_string()) // 改动过了——需要分配
    } else {
        Cow::Borrowed(name)               // 原样传过去——不用分配
    }
}

fn main() {
    let g1 = greet("Alice");     // Cow::Borrowed("Alice")
    let g2 = greet("");          // Cow::Borrowed("stranger")
    let g3 = greet(" Bob ");     // Cow::Owned("Bob")
    
    // Cow<str> 实现了 Deref<Target = str>，所以可以把它当成 &str 来用：
    println!("Hello, {g1}!");    // 能用——Cow 会自动解引用成 &str
    println!("Hello, {g2}!");
    println!("Hello, {g3}!");
}
```

要点在最后三行打印：`g1`、`g2` 是借来的，`g3` 是新造的，可是 `println!` 用的是同一种写法，用不着区分。因为 `Cow<str>` 实现了 `Deref<Target = str>`，凡是需要 `&str` 的地方，它都会自动“走过去”当成 `&str` 来用。所以调用 `greet` 的人不用关心里面到底是哪一种情况。

> **📖 名词解释**
> - **`Deref`（解引用）**：第 5 章讲过，“解引用”是顺着引用走到它指的值上去。`Deref` 是一个 trait：一个类型实现了它，编译器就能在需要的时候自动替你做这个“走过去”的动作。`Cow<str>` 实现了 `Deref<Target = str>`，意思是：它走过去以后，落到的东西是一段 `str`。
> - **`'_`**：生命周期标记的一种简写，意思是“能借用多久，由编译器自己推断，用不着给它起名字”。
> - **静态字符串**：写死在代码里的文字，比如 `"stranger"`。它在程序运行的整个期间都在，所以借用它不用分配。

### 真实场景：把配置值规范化

```rust
use std::borrow::Cow;

/// 把 SKU 名称规范化：去掉首尾的空白，转成小写。
/// 如果本来就是规范形式，返回 Cow::Borrowed（零分配）。
fn normalize_sku(sku: &str) -> Cow<'_, str> {
    let trimmed = sku.trim();
    if trimmed == sku && sku.chars().all(|c| c.is_lowercase() || !c.is_alphabetic()) {
        Cow::Borrowed(sku)   // 已经是规范形式——不用分配
    } else {
        Cow::Owned(trimmed.to_lowercase())  // 需要修改——分配
    }
}

fn main() {
    let s1 = normalize_sku("server-x1");   // 借用——零分配
    let s2 = normalize_sku("  Server-X1 "); // 拥有——必须分配
    println!("{s1}, {s2}"); // 输出 "server-x1, server-x1"
}
```

这是一个真实项目里的用法：读进来的配置值，往往本来就是规范的，所以大多数调用一次分配都不用做。`normalize_sku` 先去掉首尾的空白，再看每个字符是不是“要么已经是小写，要么根本不是字母”（数字和连字符不用管）。两样都满足，就把原来的 `sku` 借过来直接返回；否则才造一个转成小写的新 `String`。

> **📖 名词解释**
> - **SKU**：Stock Keeping Unit，“库存单位”，可以理解成给每种货起的货号，比如例子里的 `server-x1`。

### 什么时候用 `Cow`

| **情况** | **要不要用 `Cow`？** |
|--------------|---------------|
| 函数大多数时候原样返回输入 | ✅ 要——省掉不必要的复制 |
| 解析或规范化字符串（修剪、转小写、替换） | ✅ 要——输入往往本来就是合格的 |
| 总是要修改——每条代码路径都要分配 | ❌ 不要——直接返回 `String` |
| 只是原样传过去（从不修改） | ❌ 不要——直接返回 `&str` |
| 数据要长期存进一个结构体里 | ❌ 不要——用 `String`（自己拥有的） |

> **📖 名词解释**
> - **解析（parse）**：把一段文字读成程序里的数据。
> - **规范化（normalize）**：把数据整理成统一的标准写法，比如去掉多余的空白、全部转成小写。
> - **代码路径（code path）**：函数里从开头走到结尾可能经过的一条路线。有 `if` 分支时，走不同的分支就是走不同的代码路径。
> - **`std::variant<...>`**：C++ 里“在几种类型里装其中一种”的类型，和 Rust 的枚举差不多（第 6 章讲过）。
> - **样板代码（boilerplate）**：为了办成一件事，每次都得照例重复写的固定代码。

> **C++ 对比**：`Cow<str>` 就像一个返回 `std::variant<std::string_view, std::string>` 的函数——区别是，`Cow` 能自动解引用，要取用里面的值，也不用写一堆样板代码。

----

## `Weak<T>`：打破引用循环——Rust 版的 `weak_ptr`

`Weak<T>` 是 C++ `std::weak_ptr<T>` 在 Rust 里的对应物。它握着一个指向 `Rc<T>` 或 `Arc<T>` 值的引用，但不拥有那个值（non-owning reference，“不拥有所有权的引用”）。哪怕还有 `Weak` 引用留着，那个值也可以被释放——值已经没了的时候，调用 `upgrade()` 会返回 `None`。

先打个比方。

> **💡 生活比喻**
> 第 7 章用合租房打过比方：规矩是“最后一个走的人关灯”，关灯就是把房间退掉。想象一对父子：父亲的口袋里装着“孩子和我住在一起”的登记卡，这张卡要算人数；孩子手里只有一张便签，写着“我爸爸住在那间房”，便签不算人数。
>
> 要是父子俩都拿登记卡，都算“在用这间房”的人，那父亲等孩子先走，孩子等父亲先走，谁也不是最后一个，房间永远退不掉。换成孩子只拿便签，父亲那边人走光了，房间就能退掉。孩子想找父亲时，先照着便签去看一眼：父亲还在，就一起用；已经搬走了，便签作废，孩子就知道“人不在了”。
>
> 对应到程序里：登记卡是 `Rc<Node>`（强引用）；便签是 `Weak<Node>`（弱引用）；“照着便签去看一眼”是调用 `upgrade()`；“人不在了”是 `upgrade()` 返回 `None`。

> **📖 名词解释**
> - **结点（node）**：树里的每一个元素。父结点是上一层的那个，子结点（孩子）是它连着的下一层的那些。
> - **强引用 / 弱引用（strong / weak reference）**：强引用算“在用的人”，只要有人拿着它，数据就不会被释放；弱引用只是“知道它在哪儿”，不算人数，也不会拦着数据被释放。
> - **`upgrade()`**：把一个 `Weak` 升级成 `Rc`（或 `Arc`）的办法。数据还在，就交出一个 `Rc`，装在 `Some` 里；数据已经没了，就交出 `None`。

### 为什么需要 `Weak`

如果两个值用 `Rc<T>` 或 `Arc<T>` 互相指着对方，就会形成引用循环——谁的数量都永远到不了 0，所以谁也不会被丢弃（这就是内存泄漏）。`Weak` 能打破这个循环：

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value: String,
    parent: RefCell<Weak<Node>>,      // 弱引用——不会阻止父结点被丢弃
    children: RefCell<Vec<Rc<Node>>>,  // 强引用——父结点拥有子结点
}

impl Node {
    fn new(value: &str) -> Rc<Node> {
        Rc::new(Node {
            value: value.to_string(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    fn add_child(parent: &Rc<Node>, child: &Rc<Node>) {
        // 子结点拿到一个指向父结点的弱引用（这样就不会成环）
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        // 父结点拿到一个指向子结点的强引用
        parent.children.borrow_mut().push(Rc::clone(child));
    }
}

fn main() {
    let root = Node::new("root");
    let child = Node::new("child");
    Node::add_child(&root, &child);

    // 通过 upgrade()，从子结点走到父结点
    if let Some(parent) = child.parent.borrow().upgrade() {
        println!("Child's parent: {}", parent.value); // 输出 "root"
    }
    
    println!("Root strong count: {}", Rc::strong_count(&root));  // 1
    println!("Root weak count: {}", Rc::weak_count(&root));      // 1
}
```

看最后两行打印的数：根结点的强引用计数是 1——只有变量 `root` 自己拿着它，孩子手里那张“便签”不算人数；弱引用计数是 1——就是孩子手里的那一张。所以程序结束时，计数能一路减到 0，整棵树都会被释放，不会泄漏。

> **📖 名词解释**
> - **`RefCell`**：第 7 章讲过的“带内部可变性”的收纳盒：外面只是借来看看，里面却可以改。代码里的 `.borrow()` 和 `.borrow_mut()`，分别是“借来看看”和“借来改一改”。
> - **`Rc::downgrade()`**：把一个 `Rc`（强引用）降级成指向同一份数据的 `Weak`（弱引用）。
> - **`Rc::strong_count()` / `Rc::weak_count()`**：读出这份数据现在有几个强引用、几个弱引用。

### 和 C++ 对比

```cpp
// C++——用 weak_ptr 打破 shared_ptr 之间的引用循环
struct Node {
    std::string value;
    std::weak_ptr<Node> parent;                  // 弱引用——不拥有
    std::vector<std::shared_ptr<Node>> children;  // 强引用——拥有子结点

    static auto create(const std::string& v) {
        return std::make_shared<Node>(Node{v, {}, {}});
    }
};

auto root = Node::create("root");
auto child = Node::create("child");
child->parent = root;          // 给 weak_ptr 赋值
root->children.push_back(child);

if (auto p = child->parent.lock()) {   // lock()——得到 shared_ptr，或者空指针
    std::cout << "Parent: " << p->value << std::endl;
}
```

| C++ | Rust | 说明 |
|-----|------|-------|
| `shared_ptr<T>` | `Rc<T>`（单线程）/ `Arc<T>`（多线程） | 意思一样 |
| `weak_ptr<T>` | 由 `Rc::downgrade()` / `Arc::downgrade()` 得到的 `Weak<T>` | 意思一样 |
| `weak_ptr::lock()` → 得到 `shared_ptr`，或者空指针（null） | `Weak::upgrade()` → `Option<Rc<T>>` | 已经被丢弃时得到 `None` |
| `shared_ptr::use_count()` | `Rc::strong_count()` | 含义相同 |

### 什么时候用 `Weak`

| **情况** | **写法** |
|--------------|-----------|
| 父结点和子结点之间的树形关系 | 父结点拿着 `Rc<Child>`，子结点拿着 `Weak<Parent>` |
| 观察者模式 / 事件监听器 | 事件源拿着 `Weak<Observer>`，观察者拿着 `Rc<Source>` |
| 不会拦着数据被释放的缓存 | `HashMap<Key, Weak<Value>>`——条目会自然过期 |
| 打破图结构里的循环 | 交叉的连接用 `Weak`，树的边用 `Rc`/`Arc` |

> **📖 名词解释**
> - **观察者模式（observer pattern）**：一种常见的写法。“事件源”是发出通知的一方（比如“按钮被按下了”），“观察者”也叫“监听器”，是想收通知的一方。事件源只是顺手记着“该通知谁”，不负责养着对方，所以用 `Weak` 拿着观察者；观察者倒是要一直有事件源可用，所以用 `Rc` 拿着事件源。
> - **缓存（cache）**：把算过或查过的结果先存起来，下次直接用，省得重算。**过期（stale）**：缓存里记着的东西其实已经被释放掉了，这条记录没用了。
> - **图（graph）**：像地铁线路图那样的数据：很多结点，中间用线连着，而且可能绕成圈。图里的线叫边（edge）。“交叉的连接”指在树形结构之外、另外连过去的那些线。

> **优先考虑仓库加编号的做法**（arena 模式，见第 16 章的案例研究 2）：写新代码时，树形结构尽量用它，而不是 `Rc/Weak`。`Vec<T>` 加下标的写法更简单、更快，也完全没有引用计数的开销。只有当你需要共享所有权，而且各份数据该活多久要到运行时才能确定（动态生命周期）时，才用 `Rc/Weak`。

> **📖 名词解释**
> - **仓库加编号的做法（arena 模式）**：把所有结点放进同一个 `Vec`（仓库）里，结点之间不用引用互相指着，只记对方的下标（编号）。下标只是整数，用不着数“有几人在用”。
> - **开销（overhead）**：为了多做一些额外的事而多花的时间和空间。这里的额外的事，是维护引用计数。

----

## Copy 和 Clone、PartialEq 和 Eq：该派生哪些

- **Copy ≈ C++ 的平凡可复制类型**（trivially copyable，也就是没有自定义的拷贝构造函数和析构函数）。像 `int`、`enum` 和简单的 POD 结构体这样的类型，编译器会自动生成一条按位复制的 `memcpy`。在 Rust 里，`Copy` 是同一个意思：赋值语句 `let b = a;` 做的是一次隐式的按位复制，赋值以后两个变量都还有效。
- **Clone ≈ C++ 的拷贝构造函数 / `operator=` 所做的深拷贝**（deep copy）。C++ 的一个类有了自定义的拷贝构造函数（比如为了把一个 `std::vector` 成员深拷贝一份），对应到 Rust，就是实现 `Clone`。你必须明明白白地调用 `.clone()`——Rust 绝不会把一次昂贵的复制藏在 `=` 的背后。
- **关键区别：** 在 C++ 里，简单的按位复制和深拷贝，都是用同一个 `=` 写法悄悄完成的。Rust 逼你做出选择：`Copy` 类型不出声地复制（便宜）；不是 `Copy` 的类型默认是**移动**（move）；想要一份昂贵的副本，就必须自己动手调用 `.clone()`。
- 同样地，C++ 的 `operator==` 也不区分这两种类型：一种是 `a == a` 永远成立（比如整数），另一种是不一定成立（比如含 NaN 的 `float`）。Rust 用 `PartialEq` 和 `Eq` 的区别来表达这件事。

先打个比方。

> **💡 生活比喻**
> 一张写着电话号码的小纸条，要给同学一份，照着抄一张就行，又快又省事——这是 `Copy`。一本带插图的厚讲义，要给同学一份，就得整本复印，每一页、每一张图都得印——这是 `Clone`（深拷贝）。
>
> C++ 的做法是：不管是一张纸条还是一本讲义，你都写同一个“复制”的动作，复印机自动开动，厚的薄的都照印，不提醒你。Rust 的做法是：小纸条照样悄悄抄；厚讲义默认不复印，而是直接把原件递过去（移动），你手里就没有了；真想要两本，你得明说“复印一份”（`.clone()`）。
>
> 对应到程序里：小纸条是 `Copy` 类型；厚讲义是拥有堆上数据的类型，比如 `String`、`Vec`；“直接递过去”是移动；“明说复印一份”是调用 `.clone()`。

> **📖 名词解释**
> - **平凡可复制（trivially copyable）**：C++ 的说法。指一种类型可以一个字节一个字节地照抄下来，结果就是一份正确的副本，用不着专门写复制逻辑。它没有自定义的拷贝构造函数，也没有自定义的析构函数。
> - **POD**：Plain Old Data，“朴素的老式数据”。C++ 里对简单数据类型的叫法：只有数据，没有自定义的构造函数、析构函数这类特殊成员函数，用起来和 C 语言里的结构体差不多。
> - **拷贝构造函数（copy constructor）/ 析构函数（destructor）**：第 7 章讲过。前者是“照着一个已有的对象做出一个新的”时运行的函数；后者是对象被销毁、要收拾东西时运行的函数。
> - **按位复制（bitwise copy）和 `memcpy`**：不问内容是什么，把内存里的字节原样抄一遍。`memcpy` 是 C 和 C++ 里做这件事的函数名。
> - **深拷贝（deep copy）**：不只抄“登记卡”，连卡片指向的仓库里的东西也照样复制一份。
> - **隐式 / 显式（implicit / explicit）**：隐式是你在代码里没写、编译器替你做了；显式是你自己明明白白写出来。
> - **派生（derive）**：写一行 `#[derive(...)]`，让编译器按默认规则自动替你实现某个 trait。这一节的标题问“该派生哪些”，就是在问：这个类型后面该写上哪几个 trait。

### Copy 和 Clone 的对比

| | **Copy** | **Clone** |
|---|---------|----------|
| **它是怎么做的** | 按位复制（隐式） | 自己写的逻辑（显式调用 `.clone()`） |
| **什么时候发生** | 赋值的时候：`let b = a;` | 只有你调用 `.clone()` 的时候 |
| **复制之后** | `a` 和 `b` 都有效 | `a` 和 `b` 都有效 |
| **两个都没有时** | `let b = a;` 会**移动** `a`（`a` 作废） | `let b = a;` 会**移动** `a`（`a` 作废） |
| **哪些类型可以** | 没有堆数据的类型 | 任何类型 |
| **C++ 里的类比** | 平凡可复制的类型 / POD 类型（没有自定义的拷贝构造函数） | 自定义的拷贝构造函数（深拷贝） |

### 真实例子：Copy——简单的枚举

```rust
// 摘自 fan_diag/src/sensor.rs——全是单元变体，1 个字节就装得下
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FanStatus {
    #[default]
    Normal,
    Low,
    High,
    Missing,
    Failed,
    Unknown,
}

let status = FanStatus::Normal;
let copy = status;   // 隐式复制——status 仍然有效
println!("{:?} {:?}", status, copy);  // 两个都能用
```

> **📖 名词解释**
> - **单元变体（unit variant）**：不带任何数据的变体。`Normal`、`Low` 这些都只是“现在是哪一种情况”的记号，所以这个枚举 1 个字节就装得下。
> - **`Default` 和 `#[default]`**：`Default` 是规定“这个类型的默认值是什么”的 trait。`#[default]` 标在哪个变体上，哪个变体就是默认值，这里是 `Normal`。
> - **`Debug`**：让这个类型能用 `{:?}` 打印出来的 trait。
> - **`Serialize` / `Deserialize`**：序列化（把数据打包成文字或字节，方便保存和运输）和反序列化（拆包还原）用的两个 trait。

### 真实例子：Copy——带整数数据的枚举

```rust
// 例子：healthcheck.rs——变体带的 u32 数据是 Copy 的，所以整个枚举也是
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthcheckStatus {
    Pass,
    ProgramError(u32),
    DmesgError(u32),
    RasError(u32),
    OtherError(u32),
    Unknown,
}
```

变体里带着的数据，叫载荷（payload）。`u32` 自己就是 `Copy` 类型，这里的载荷全是 `u32`，所以整个枚举也能派生 `Copy`。

### 真实例子：只能 Clone——带堆数据的结构体

```rust
// 例子：components.rs——有 String，就没法 Copy
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FruData {
    pub technology: DeviceTechnology,
    pub physical_location: String,      // ← String：分配在堆上，不能 Copy
    pub expected: bool,
    pub removable: bool,
}
// let a = fru_data;   → 移动（被移走的变量作废）
// let a = fru_data.clone();  → 复制（fru_data 仍然有效，但是多了一次堆分配）
```

`FruData` 里有一个 `String` 字段（`physical_location`），而 `String` 拥有堆上的数据，所以这个结构体不能 `Copy`，只能 `Clone`。注释最后两行对比了两种写法：直接 `let a = fru_data;` 是移动，值转到了 `a` 手里，`fru_data` 从此不能再用；`let a = fru_data.clone();` 是复制，`fru_data` 仍然有效，但多了一次堆分配。

### 一条规则：它能不能是 Copy？

```text
Does the type contain String, Vec, Box, HashMap,
Rc, Arc, or any other heap-owning type?
    YES → Clone only (cannot be Copy)
    NO  → You CAN derive Copy (and should, if the type is small)
```

上面这段话用中文说一遍，只有一问：

- 这个类型里有没有 `String`、`Vec`、`Box`、`HashMap`、`Rc`、`Arc`，或者别的自己拥有堆数据的类型？
- 有（YES）：只能 `Clone`，不能 `Copy`。
- 没有（NO）：你可以派生 `Copy`（而且如果这个类型很小，你就应该这么做）。

### PartialEq 和 Eq 的对比

先打个比方。

> **💡 生活比喻**
> 存物处的柜子是按编号排的。你存包时，管理员算出一个柜子号，把包放进去；你来取时，她算出同一个号，走到那个柜子前，再问一句“这个包就是你那个包吗？”，确认了才交给你。
>
> 这一套要行得通，有个不起眼但必须的前提：一个包得“就是它自己”。要是有个包很古怪，每次问“你就是你吗？”它都回答“不是”，那管理员就算站对了柜子，也没法确认，这个包永远取不出来。
>
> 对应到程序里：`HashMap` 是存物处；算柜子号是 `Hash`；“你就是你吗”是 `a == a`，这叫自反；那个古怪的包就是 NaN。

| | **PartialEq** | **Eq** |
|---|--------------|-------|
| **它给你什么** | `==` 和 `!=` 两个运算符 | 一个标记 trait，意思是“相等是自反的” |
| **自反吗？（a == a）** | 不保证 | **保证** |
| **为什么重要** | `f32::NAN != f32::NAN` | `HashMap` 的键**要求**有 `Eq` |
| **什么时候派生** | 几乎总是要派生 | 类型里没有 `f32`/`f64` 字段的时候 |
| **C++ 里的类比** | `operator==` | 没有直接对应的东西（C++ 不做这种检查） |

> **📖 名词解释**
> - **自反（reflexive）**：任何值都和自己相等，也就是 `a == a` 一定成立。
> - **NaN**：Not a Number，“不是数”。它是浮点数（`f32`、`f64`）里一个特殊的值，表示“这个结果不是正常的数”。NaN 最怪的一点是：NaN 不等于 NaN，连它自己也不等于自己。
> - **标记 trait（marker trait）**：不带任何方法、只用来“打个标记”的 trait。它告诉编译器：这个类型满足某个条件。`Eq` 就是给“相等是自反的”类型打的标记。
> - **`HashMap` 和 `Hash`**：`HashMap` 是一本“按键查值”的登记册（第 5 章讲过）：给一个键，查出对应的值。`Hash` 是把键换算成存放位置的 trait。要保证找得到，键必须既能算位置（`Hash`），又能可靠地判断“是不是同一个”（`Eq`）。

### 真实例子：Eq——当 HashMap 的键用

```rust
// 摘自 hms_trap/src/cpu_handler.rs——Hash 要求 Eq
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CpuFaultType {
    InvalidFaultType,
    CpuCperFatalErr,
    CpuLpddr5UceErr,
    CpuC2CUceFatalErr,
    // ...
}
// 用法：HashMap<CpuFaultType, FaultHandler>
// HashMap 的键必须同时有 Eq 和 Hash——只有 PartialEq 的话编译不过
```

`CpuFaultType` 同时派生了 `PartialEq`、`Eq` 和 `Hash`，所以能当 `HashMap` 的键。只派生 `PartialEq` 是不够的：那样编译不过。

### 真实例子：不可能有 Eq——类型里有 f32

```rust
// 例子：types.rs——有 f32，就没法 Eq
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TemperatureSensors {
    pub warning_threshold: Option<f32>,   // ← f32 里有 NaN ≠ NaN
    pub critical_threshold: Option<f32>,  // ← 不能派生 Eq
    pub sensor_names: Vec<String>,
}
// 不能当 HashMap 的键用。也不能派生 Eq。
// 原因：f32::NAN == f32::NAN 是 false，违反了自反性。
```

`TemperatureSensors` 里有 `Option<f32>` 字段。`f32` 里存在 NaN，而 NaN 不等于它自己，所以这个结构体派生不了 `Eq`，也就不能当 `HashMap` 的键。

### PartialOrd 和 Ord 的对比

先打个比方。

> **💡 生活比喻**
> 全班按身高从矮到高排队。只要任何两个人站到一起，都能说出谁高谁矮，这一队就排得起来——这就是全序。
>
> 可要是有一位同学的“身高”是空的（NaN），他和任何人比都比不出结果。完整的队就排不起来了，顶多只能做到“能比的先比，比不了的先放着”——这就是偏序（partial ordering）。
>
> 对应到程序里：比身高是 `<`、`>`；排出完整的队是 `Ord`，有了它才能 `.sort()`；“比不了的先放着”是 `PartialOrd`；那位身高为空的同学是 NaN。

| | **PartialOrd** | **Ord** |
|---|---------------|--------|
| **它给你什么** | `<`、`>`、`<=`、`>=` | `.sort()`、当 `BTreeMap` 的键 |
| **全序吗？** | 不是（有些值两两放在一起，没法比出大小） | **是**（任何两个值都能比出大小） |
| **含 f32/f64 吗？** | 只能到 PartialOrd 为止（NaN 会打乱顺序） | 不能派生 Ord |

> **📖 名词解释**
> - **全序（total ordering）**：随便拿哪两个值来，都能比出谁在前、谁在后。
> - **偏序（partial ordering）**：只有一部分值之间能比出先后，有些值放在一起比不出结果。
> - **`.sort()`**：把一个 `Vec` 里的元素按从小到大排好。它要求元素能实现 `Ord`。
> - **`BTreeMap`**：一种“按键查值”的登记册，里面的键始终按大小顺序排着，所以键必须能比大小，也就是要有 `Ord`。

### 真实例子：Ord——按严重程度排序

```rust
// 摘自 hms_trap/src/fault.rs——变体的排列顺序决定了严重程度
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaultSeverity {
    Info,      // 最低   （判别值 0）
    Warning,   //        （判别值 1）
    Error,     //        （判别值 2）
    Critical,  // 最高   （判别值 3）
}
// FaultSeverity::Info < FaultSeverity::Critical → true
// 于是可以这样写：if severity >= FaultSeverity::Error { escalate(); }
```

判别值（discriminant）是编译器给每个变体编的号（第 6 章“带判别值的联合”里说过）。这里变体写的先后顺序就是大小的顺序：`Info` 最小，`Critical` 最大。`escalate()` 这个函数，名字的意思是“往上报”。

### 真实例子：Ord——用来比较大小的诊断级别

```rust
// 例子：orchestration.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum GpuDiagLevel {
    #[default]
    Quick,     // 最低
    Standard,
    Extended,
    Full,      // 最高
}
// 于是可以这样写：if requested_level >= GpuDiagLevel::Extended { run_extended_tests(); }
```

`GpuDiagLevel` 还多派生了一个 `Default`，默认值是 `Quick`。有了 `Ord`，就能像最后一行那样，比较两个诊断级别谁高谁低。

### 派生的决策树

```text
                        Your new type
                            │
                   Contains String/Vec/Box?
                      /              \
                    YES                NO
                     │                  │
              Clone only          Clone + Copy
                     │                  │
              Contains f32/f64?    Contains f32/f64?
                /          \         /          \
              YES           NO     YES           NO
               │             │      │             │
         PartialEq       PartialEq  PartialEq  PartialEq
         only            + Eq       only       + Eq
                          │                      │
                    Need sorting?           Need sorting?
                      /       \               /       \
                    YES        NO            YES        NO
                     │          │              │          │
               PartialOrd    Done        PartialOrd    Done
               + Ord                     + Ord
                     │                        │
               Need as                  Need as
               map key?                 map key?
                  │                        │
                + Hash                   + Hash
```

图里全是英文，从上往下用中文说一遍：

1. 起点：你的新类型。第一问：里面有 `String`、`Vec` 或 `Box` 吗？
   - 有（YES）：只能 `Clone`。
   - 没有（NO）：`Clone` 加 `Copy`。
2. 左右两边接着问同一个问题：含 `f32`/`f64` 吗？
   - 含（YES）：只派生 `PartialEq`。图里这条路到这里就停了。
   - 不含（NO）：`PartialEq` 加 `Eq`，继续往下问。
3. 需要排序吗？
   - 需要（YES）：加上 `PartialOrd` 和 `Ord`，继续往下问。
   - 不需要（NO）：完成（Done）。
4. 最后一问，在图里接在“需要排序”那条路的下面：需要把它当映射的键吗？
   - 需要：再加上 `Hash`。

> **📖 名词解释**
> - **决策树（decision tree）**：把一连串“是/否”的问题画成一棵倒过来的树：从上往下，每个问题分出两根杈，走到头就是答案。
> - **映射（map）**：“按键查值”的登记册，比如 `HashMap` 和 `BTreeMap`。

### 速查：正式项目的 Rust 代码里常见的派生组合

| **类型类别** | **常用的派生** | **例子** |
|-------------------|--------------------|------------|
| 简单的状态枚举 | `Copy, Clone, PartialEq, Eq, Default` | `FanStatus` |
| 当 `HashMap` 的键用的枚举 | `Copy, Clone, PartialEq, Eq, Hash` | `CpuFaultType`、`SelComponent` |
| 可以按严重程度排序的枚举 | `Copy, Clone, PartialEq, Eq, PartialOrd, Ord` | `FaultSeverity`、`GpuDiagLevel` |
| 带 `String` 的数据结构体 | `Clone, Debug, Serialize, Deserialize` | `FruData`、`OverallSummary` |
| 可序列化的配置 | `Clone, Debug, Default, Serialize, Deserialize` | `DiagConfig` |

----
