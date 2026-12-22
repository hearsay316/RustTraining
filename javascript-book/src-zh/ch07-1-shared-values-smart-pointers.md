## 共享的值：Rc、RefCell 和 Arc

> **你将学到什么：** 几个变量必须共同拥有同一个值时该怎么办（`Rc<T>`）；怎样修改一个别人也在用的值（`RefCell<T>`）；一条“回头指”的链接怎样做到不把东西一直留在内存里（`Weak<T>`）；值要被多个线程共用时有什么变化（`Arc<T>` 和 `Mutex<T>`）。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **智能指针（smart pointer）**：带额外管理功能的收纳盒，比如自动清理、数有几人在用。这一章讲的 `Rc`、`RefCell`、`Weak`、`Arc` 和 `Mutex` 都是智能指针。
> - **`<T>`**：尖括号里的 `T` 是一个空位（第 5 章讲过）：用的时候把盒子里装的值的类型填进去，`Rc<Settings>` 就是“装着一个 `Settings` 的 `Rc`”。
> - **引用计数（reference counting）**：在一个值上面记一个数字，写着“现在有几人在用”。多一个人，数字加一；走一个人，数字减一；减到 0，说明没人要了，就把这个值扔掉。`Rc` 就是“引用计数”的英文缩写。
> - **`Rc<T>`**：一个带计数的收纳盒，可以让好几个变量共同拥有同一个值。
> - **`RefCell<T>`**：一个“可以在别人共用的时候修改”的收纳盒。借用的规矩还在，只不过改成了运行时（程序正在跑的时候）才检查。
> - **`Weak<T>`**：一种“弱”的链接：它指向一个值，但不把自己算进引用计数里，所以不会让这个值一直活着。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。第 13 章会细讲。
> - **线程安全（thread-safe）**：一件东西让几个线程同时用也不会出乱子，就说它是线程安全的。
> - **`Arc<T>`**：线程安全版的 `Rc`，几个线程共用一个值时用它。和 `Rc` 一样：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`Mutex<T>`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **引用循环**：两个值互相指着对方，谁也不让谁被扔掉。

第 7 章说过，每个值都只有唯一的一个主人。这条规矩让 Rust 不用垃圾回收器也能释放内存，可是写 JavaScript 的时候到处都在“共用”：一个设置对象被二十个函数用着，一个缓存被好几个模块填着，树上的一个节点，它的父节点和子节点都认识它。这一章讲的就是 Rust 为这些情况准备的工具，以及每个工具要付出的代价。它们都属于同一类工具，叫**智能指针**：带额外管理功能的收纳盒，比如自动清理、数有几人在用。

先打个比方。

> **💡 生活比喻**
> JavaScript 里，一个对象像放在公共储物柜里的一件东西，谁想要就复印一张柜子号码条。人手一张，谁都能去拿这件东西来改。
>
> Rust 里默认没有公共柜：每件东西都登记在一个人的名下。如果确实需要几个人“共同拥有”一件东西，可以用 `Rc`：这件东西上记着“现在有几人在用”。每来一个人，加一；每走一个人，减一；最后一个走的人负责关灯，把东西收掉。
>
> 对应到程序里：号码条（也就是指路牌）是引用；公共柜的管理员是垃圾回收器；共用的那件东西是值；“现在有几人在用”是 `Rc` 的计数，这一章把计数里的每一个人叫作这个值的“主人”；关灯，就是值被丢弃。

### 问题：一个值，不止一个主人

在 JavaScript 里，一个值可以从任意多个地方被找到。在 Rust 里，把一个值放进第二个结构体，它就移动过去了，第一个结构体手里就空了。

```js
// JavaScript —— 一个对象，三个地方都能找到它
const settings = { theme: "dark" };
const profile = { name: "Ada", settings };    // profile 里装的是它的引用
const draft = { title: "Notes", settings };   // draft 里也是
settings.theme = "light";
console.log(profile.settings.theme);           // "light" —— 还是同一个对象
```

上面这段 JavaScript 代码做的事：先建了一个设置对象 `settings`，然后把它放进另外两个对象里。因为放进去的是引用，三处指的是同一个对象，所以把 `settings.theme` 改成 `"light"` 以后，从 `profile` 那边看过去也变了。

```rust
// Rust —— 一个值只有一个主人，所以没法同时放进两个结构体
struct Settings {
    theme: String,
}

struct Profile {
    settings: Settings,
}

struct Draft {
    settings: Settings,
}

fn main() {
    let settings = Settings { theme: String::from("dark") };
    let profile = Profile { settings };          // 这个 Settings 移动进了 profile
    // let draft = Draft { settings };           // ❌ error[E0382]: use of moved value: `settings`
    println!("{}", profile.settings.theme);      // dark
}
```

在 Rust 里，`Profile { settings }` 把 `Settings` 的所有权移动进了 `profile`。再想把它放进 `Draft`，就等于又用了一次已经被移走的 `settings`，编译器报 `E0382`，所以那一行只能注释掉。

把 `Settings` 复制两份当然也行，但那样就有了两份互不相干的副本，改了其中一份，另一份看不见——这和上面 JavaScript 代码的效果不一样。你真正想要的，是**一个值，几个主人**。

### `Rc<T>`：一件东西，记着“现在有几人在用”

`Rc` 的全称是 reference counting，引用计数。一个 `Rc<T>` 把值和一个计数放在一起，计数记着它有几个主人。对应到开头的比喻：共用的那件东西是值；“现在有几人在用”就是这个计数。每多一个主人（多一个人来用），计数加一；一个主人被丢弃（走一个人），计数减一；减到零，值就被丢弃——比喻里说的“最后一个走的人负责关灯”，就是这件事。

```rust
// Rust —— Rc 让几个变量共同拥有一个值
use std::rc::Rc;

struct Settings {
    theme: String,
}

fn main() {
    let settings = Rc::new(Settings { theme: String::from("dark") });
    let for_profile = Rc::clone(&settings);      // 多一个主人 —— 数据没有复制
    let for_draft = Rc::clone(&settings);        // 再多一个
    println!("owners: {}", Rc::strong_count(&settings));   // owners: 3
    println!("{}", for_profile.theme);                     // dark
}
```

上面这段 Rust 代码做的事：`Rc::new(…)` 把设置对象装进一个带计数的盒子里，这时计数是 1。`Rc::clone(&settings)` 没有复制设置对象，只是让计数加一，再交给一个新的变量。所以 `Rc::strong_count`（读取当前的主人数）打印出 3。三个变量看到的都是同一份设置。

要注意写成 `Rc::clone(&settings)`。`settings.clone()` 的意思不一样：它是去复制 `Settings` 本身（前提是这个类型会复制自己），而且不会改变主人数。

`Rc<T>` 只提供共享的、只读的访问：每个主人看到的都是同一个值，而且谁都不能通过这个 `Rc` 去改它。这是有意设计的。`Rc` 单靠自己代替不了 JavaScript 对象，有两个原因：一个是它的计数不是线程安全的（后面讲 `Arc` 时会说）；另一个就是这里说的——通过 `Rc` 只能读，不能改。

### `RefCell<T>`：在共享的引用后面修改

第 7 章介绍过借用的两条规则：可以有任意多个共享引用（`&T`），或者恰好一个可变引用（`&mut T`），两种不能同时存在——换成大白话：很多人可以同时只读借，但同一时刻只能有一个人可写借。那里是编译器在编译期（程序还没跑的时候）检查的。`RefCell<T>` 把同样的检查挪到了运行时（程序正在跑的时候）：你调用 `borrow()` 得到一个用起来像 `&T` 的东西，调用 `borrow_mut()` 得到一个用起来像 `&mut T` 的东西。如果违反了规则，程序不会编译失败，而是在运行到那一行时发生一次 panic（崩溃）。

```rust
// Rust —— RefCell：借用规则改到程序运行时检查
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    *score.borrow_mut() += 5;          // borrow_mut() 就是那一个可变引用
    println!("{}", score.borrow());    // 15
}
```

> **💡 生活比喻**
> `RefCell` 像一间公共自习室，门口没有管理员一直盯着（编译器不在编译期检查），但屋里装了监控（运行时检查）。规矩还是那两条：很多人可以同时进去看书，但同一时刻只能有一个人进去写字；有人在里面改动时，别人不能进。谁坏了规矩，不是提前被拦下来，而是当场被监控抓住。
>
> 对应到程序里：自习室是 `RefCell` 里包着的值；一起进去看书，是调用 `borrow()` 拿到共享引用；一个人进去写字，是调用 `borrow_mut()` 拿到可变引用；门口没人盯着，是编译器不在编译期检查；监控是运行时的检查；当场被抓住，就是程序在这一行发生一次 panic（崩溃）。

`borrow()` 和 `borrow_mut()` 返回的东西叫**守卫**（guard；它和第 6 章模式后面的那个“守卫”不是一回事，只是英文名字相同），它是一个值；这次借用一直持续到守卫被丢弃——通常就是这条语句结束的时候。违反规则，程序就在那一行崩溃：

```rust
// Rust —— 手里还拿着共享引用，又要可变引用
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();           // 这个守卫会一直活到 main 结束
    // let write = score.borrow_mut();   // ❌ 崩溃："already borrowed: BorrowMutError"
    println!("{}", read);                // 10
}
```

因为 `read` 被存进了一个变量，它要到 `main` 结束才被丢弃，所以 `borrow_mut()` 的那一行一定违反规则，运行结果是崩溃（panic），提示“已经被借用了”。希望“被拒绝”的时候能处理一下而不是让程序崩溃，就用 `try_borrow()` 和 `try_borrow_mut()`：它们返回一个 `Result`（第 6.1 章见过的“成功或者失败”的盒子：成功是 `Ok(值)`，失败是 `Err(错误)`，第 9 章细讲）。

### 套路：`Rc<RefCell<T>>`

把两者合起来，就得到了 Rust 里最接近 JavaScript 对象的东西：多个主人，而且每个都能改。

```js
// JavaScript —— 修改一个共用的设置对象
const settings = { theme: "dark" };

function setTheme(config, theme) {
  config.theme = theme;
}

const view = settings;
setTheme(view, "light");
console.log(settings.theme);       // "light"
```

上面这段 JavaScript 代码做的事：函数 `setTheme` 收到一个对象和一个新主题，直接改对象的 `theme` 属性。因为 `view` 和 `settings` 指的是同一个对象，通过 `view` 改了，从 `settings` 看到的也是新值。

```rust
// Rust —— 多个主人，而且每一个都能改
use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug)]
struct Settings {
    theme: String,
}

fn set_theme(settings: &Rc<RefCell<Settings>>, theme: &str) {
    settings.borrow_mut().theme = String::from(theme);
}

fn main() {
    let settings = Rc::new(RefCell::new(Settings { theme: String::from("dark") }));
    let view = Rc::clone(&settings);
    set_theme(&view, "light");
    println!("{:?}", settings.borrow());    // Settings { theme: "light" }
}
```

运行结果和 JavaScript 版本一样。区别在于没有任何事情是藏在暗处的：类型里的 `RefCell` 明说了“这个值可能会被改”；而且一旦犯错（两段代码都以为只有自己在改），程序会停在出事的那一行，而不是悄悄把数据弄乱。

### 引用循环：`Weak<T>`

引用计数有一个盲点。如果两个值互相拥有对方，每一个都让对方身上的计数大于零，于是谁也不会被释放。JavaScript 的垃圾回收器看的是“程序还够得着哪些值”，所以一个没有别的入口指着它的循环会被收走。用 `Rc` 的时候，这样的循环就一直占着内存，这叫**内存泄漏**。

最常见的情况是树（一种一层一层往下分叉的结构，像家谱）：子节点有一条链接指向父节点，父节点拥有它的子节点。解决办法是 `Weak<T>`：一种不算主人的链接。

```rust
// Rust —— 子节点指回父节点，但不拥有它
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Node {
    name: String,
    parent: RefCell<Weak<Node>>,            // 弱链接：不会让父节点一直活着
    children: RefCell<Vec<Rc<Node>>>,       // 强链接：拥有子节点
}

fn main() {
    let root = Rc::new(Node {
        name: String::from("root"),
        parent: RefCell::new(Weak::new()),  // 根节点没有父节点
        children: RefCell::new(vec![]),
    });
    let child = Rc::new(Node {
        name: String::from("child"),
        parent: RefCell::new(Rc::downgrade(&root)),   // 一条指向 root 的弱链接
        children: RefCell::new(vec![]),
    });
    root.children.borrow_mut().push(Rc::clone(&child));
    println!("owners of root: {}", Rc::strong_count(&root));   // owners of root: 1

    let parent_link = child.parent.borrow().upgrade();   // root 还活着，所以是 Some(Rc<Node>)
    if let Some(parent) = parent_link {
        println!("parent of {} is {}", child.name, parent.name);   // parent of child is root
    }
}
```

上面这段 Rust 代码做的事：建了一个根节点和一个子节点。子节点的 `parent` 是用 `Rc::downgrade(&root)` 做出来的弱链接，所以把它放进去以后，`root` 的主人数仍然是 1——只有变量 `root` 自己。最后用 `upgrade()`（升级）把弱链接换回一个正常的 `Rc`：如果那个值还活着，就得到 `Some(…)`；如果它已经被丢弃了，就得到 `None`。`if let` 检查的正是这一点。

### `Arc<T>`：给几个线程用的 `Rc`

`Rc` 只能在一个线程里用：它的计数是一个普通的数字，两个线程同一时刻去改它，就可能少算一次。`Arc<T>`（atomically reference counted，原子引用计数）做的是同一件事，但它的计数可以安全地从多个线程去改。“原子”的意思是：改计数这个动作不可分割，要么还没改，要么已经改完，别的线程不可能撞见改到一半的数字。每多一个主人要多花一点时间，而且只要一个值要交给另一个线程，就该用它。

比喻和 `Rc` 是同一个：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。区别只有一点：`Rc` 的那几个人必须都在同一个线程里，`Arc` 的人可以来自不同的线程。

```rust
// Rust —— Arc 是线程安全版的 Rc
use std::sync::Arc;

fn main() {
    let settings = Arc::new(String::from("dark"));
    let another_owner = Arc::clone(&settings);
    println!("{} {}", another_owner, Arc::strong_count(&settings));   // dark 2
}
```

用法和 `Rc` 一模一样，只是换了个名字。

`RefCell` 也因为同样的原因只能在一个线程里用。跨线程的时候，这一对换成了 `Arc<Mutex<T>>`。`Mutex` 是一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁），所以同一时刻只有一个线程能改这个值。第 13 章会详细讲。

### 速查表：JavaScript 和 Rust 里怎样共享一个值

| 你想要 | JavaScript | Rust |
|---|---|---|
| 一个值在几处使用 | 共用引用 | `Rc<T>`——或者借用，或者复制一份 |
| 修改一个别人也在用的值 | 在哪里都能改 | `Rc<RefCell<T>>` |
| 一条回头指的链接，但不想让被指的东西一直活着 | 一个引用，交给垃圾回收器 | `Weak<T>` |
| 同一个值给几个线程用 | `postMessage`、`SharedArrayBuffer` | `Arc<T>`、`Arc<Mutex<T>>` |
| 复制数据 | 结构化克隆、展开运算符 | 对里面的值调用 `.clone()` |

这些工具留到最后再用。在 JavaScript 里，共用是默认的，复制是例外；Rust 正好反过来。把一个值包进 `Rc<RefCell<…>>` 之前，先看看传一个引用（`&T`、`&mut T`）或者复制一个小值够不够用——大多数时候那样更简单，而且编译器仍然能在编译期把一切都检查一遍。

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 讲的是移动和借用规则，这一章是在那些规则上开的口子；[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) 讲的是引用比它指向的值活得更久会怎样；[第 13 章 — 并发](ch13-concurrency.md) 会在多个线程里用到 `Arc` 和 `Mutex`。

***
