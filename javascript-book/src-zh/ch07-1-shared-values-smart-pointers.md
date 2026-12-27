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

***

## 进阶：三样工具各管什么麻烦

这一章讲了三样工具：`Rc`、`RefCell`、`Arc`。三样的写法很像，名字后面都跟着 `::new(…)`，容易记混。这一节先放下写法，只说每一样管的是什么麻烦。记住三句话就够了。

> **📖 名词解释**（这一节的词）
> - **编译期 / 运行时**：编译期是程序还没跑的时候，运行时是程序正在跑的时候。这一节要反复用这两个词。
> - **主人**：这一章把 `Rc` 计数里的每一个人，叫作这个值的主人。手里拿着一个指向这个值的 `Rc` 变量，就算一个主人。
> - **线程**：可以想成一个工人，这是本章开头的说法。第 2 章叫它厨师，是同一样东西。你的 `hello` 只有一个线程。第 13 章会细讲。
> - **`drop(…)`**：Rust 自带的一个函数，意思是“现在就丢弃括号里的那个变量”，不等它自己离开作用域。它和第 7 章的 `drop` 方法只是同名。那个方法是一个值被丢弃时，自动运行的一小段代码。

### 第一句：`Rc` 是“一件东西几个人共同管着，最后一个走的人负责收拾”

它管的麻烦：在 Rust 里，一个值只能有一个主人。前面想把同一份 `Settings` 放进 `Profile`，再放进 `Draft`，第二个就装不进去。`Rc` 的办法，是在值旁边记一个数：现在有几人在用。

- **几个人共同管着**：好几个变量各拿着一个 `Rc`，指的是同一份值。每多一个人，写一次 `Rc::clone(…)`。值不复制，只有数加一。
- **最后一个走的人负责收拾**：最后一个拿着它的变量被丢弃时，值才被丢弃。“收拾”就是第 7 章说的丢弃。

它管不了的事：通过 `Rc` 只能读，不能改。这是第二句要解决的。

### 第二句：`RefCell` 是“借用的规矩从编译时挪到运行时来查”

它管的麻烦：包在 `Rc` 里的东西，谁都只能读。JavaScript 里的对象是谁都能改的。这一点不解决，`Rc` 还是代替不了 JavaScript 的对象。

先回头看看规矩本身。第 7 章讲过借用的第一条规则。同一时刻，要么很多人借着读，要么一个人借着改，两样不能一起来。那里是由编译器在编译期检查的。违反了，编译不过，程序根本不会跑。

`RefCell` 的办法：规矩还在，一个字不改，只是不等到编译时才查。所以 `Rc` 没法在编译时拦你，编译器这次放行。等程序跑起来，每次调用 `borrow()` 或者 `borrow_mut()`，`RefCell` 当场查一遍：此刻有没有人借着。没人借，就放你进去改。有人借着读，就不许借去改。有人借着改，别的读和改都不许。到运行时谁违规，谁当场停下。

前面把 `RefCell` 比作一间装了监控的自习室。对应到程序里：

- 自习室是 `RefCell` 里包着的值。
- 进去看书，是调用 `borrow()`，借来读。
- 进去写字，是调用 `borrow_mut()`，借来改。
- 编译器不在编译期查，是门口没有管理员。
- 运行时才查，是屋里的监控。
- 程序在那一行停下，是当场被监控抓住。这个“停下”叫 panic，前面说过，意思是崩溃。

### 第三句：`Arc` 是“给多个线程用的 `Rc`”

它管的麻烦：`Rc` 不能交给别的线程。`Rc` 盒子上那个数，是个普通的数字。两个线程同一时刻去改它，就可能少算一次。好比两个工人同时看到计数是 5，各自加一，各自写回 6。该是 7，却成了 6。所以编译器干脆不许 `Rc` 离开原来的线程。

`Arc` 的办法：和 `Rc` 一模一样，也在值旁边记一个数。区别只有一处：`Arc` 的数，几个线程同时去改也不会少算。所以一个值要交给几个线程共用，就把 `Rc` 换成 `Arc`。几个线程共用，还要能改，就再套一层 `Mutex`，写成 `Arc<Mutex<T>>`。第 13 章会细讲它。

### 三句话放进一张表

| 你遇到的麻烦 | 用什么 | 一句话 |
|---|---|---|
| 一个值要好几个变量共用 | `Rc` | 一件东西几个人共同管着，最后一个走的人负责收拾 |
| 共用的值还要能改 | `RefCell` | 借用的规矩从编译时挪到运行时来查 |
| 共用的值要交给几个线程 | `Arc` | 给多个线程用的 `Rc` |

两样麻烦一起有，就把两样套在一起写。前面“套路”那一节的 `Rc<RefCell<Settings>>`，要从里往外读，分三层：

- 最里面是 `Settings`，就是值本身。
- 中间一层 `RefCell<…>`：这个值可以借来改。
- 最外面一层 `Rc<…>`：这个值由几个人共用。

最后回头看这一章开头的话。它列了四样要学的事，现在能对上了：

- 几个变量共同拥有同一个值，该怎么办：`Rc`。
- 怎样修改一个别人也在用的值：`RefCell`。
- 值要交给几个线程共用时，有什么变化：`Arc`。

第四样是 `Weak`：一条回头指的链接，不算主人。它不在这三句话里，记住“不算主人”就行。

### 亲眼看一次：计数怎样跟着变

“几个人共同管着”可以亲眼看。先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。

然后把 `hello` 项目里的 `src/main.rs` 换成下面这段。再在 `hello` 文件夹里运行 `cargo run`。提示符的最后是 `hello`，就说明站对了地方。

```rust
// Rust —— 主人一个一个走，计数跟着减
use std::rc::Rc;

fn main() {
    let a = Rc::new(String::from("shared"));
    let b = Rc::clone(&a);
    println!("{}", Rc::strong_count(&a));   // 2
    drop(b);                                // b 走了，东西还在
    println!("{} {}", a, Rc::strong_count(&a));   // shared 1
    drop(a);                                // 最后一个主人也走了：东西在这里被丢弃
}
```

逐行说明。行号把第一行注释算进去。你没抄那行注释的话，行号各减 1。第 2 行把 `Rc` 请进来，前面每一节都是这么写的。

- 第 5 行把一段文字装进带计数的盒子，起名叫 `a`。`a` 是第一个主人，计数是 1。`shared` 是“共用的”。
- 第 6 行的 `Rc::clone(&a)` 多一个主人，起名叫 `b`。数据没有复制，`a` 和 `b` 指的是同一份文字。计数变成 2。
- 第 7 行的 `Rc::strong_count(&a)` 读出现在的主人数，打印 `2`。
- 第 8 行的 `drop(b)` 丢弃的是 `b` 这一个主人。计数变成 1。东西本身还在，因为还有 `a` 在用它。
- 第 9 行打印 `a` 看到的文字和计数：`shared 1`。东西真的还在。
- 第 10 行的 `drop(a)` 丢弃最后一个主人。计数变成 0，东西本身在这一行被丢弃。

运行结果就两行：先是 `2`，再是 `shared 1`。`drop(a)` 之后再想用 `a`，编译不过。报的是第 7 章的 `E0382`：`a` 已经交给了 `drop`，手里没有东西了。

第 7 章说过，值被丢弃的那一刻，它的 `drop` 方法会运行。包在 `Rc` 里的值，这一刻就是最后一个主人被丢弃的时候。这就是“最后一个走的人负责收拾”。

试完把它改回去。`main` 里只留原来那一行 `println!("Hello, world!");`。

***

## 进阶：这一章常见的三个错误

看报错的方法第 2 章讲过，只看三处。`error:` 那一行是结论。`-->` 那一行是地点，说出错在第几行。代码下面的箭头，指出在这一行的哪个位置。下面三个错误，前两个编译器会拦住，第三个要自己认。

下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。第一行中文注释可以不打，不打的话报错里的行号各减 1。看完把它换下来，再换下一段。

书里的路径写成 `src/main.rs`，用的是斜杠。Windows 上你屏幕上看到的是反斜杠：`src\main.rs`。说的是同一个文件。

书里每次只抄报错里最要紧的几行，下文说的“报错第几行”，数的也是这几行。你屏幕上的报错比书里的长，前后还会多出几行，先不用管。最后两行，一行是 `For more information about this error, try rustc --explain E0594`，最后的编号跟着错误变。它的意思是“想多了解这个错误，就运行这条命令”。另一行是 `error: could not compile …`，意思是“编译没通过”。

### 错误一：想直接改 `Rc` 里的东西

```rust,ignore
// Rust —— ❌ 想直接改 Rc 里的东西
use std::rc::Rc;

struct Settings {
    theme: String,
}

fn main() {
    let settings = Rc::new(Settings { theme: String::from("dark") });
    settings.theme = String::from("light");
}
```

这一段编译不过。编译器报的错不长，关键的是这几行：

```text
error[E0594]: cannot assign to data in an `Rc`
  --> src/main.rs:10:5
   |
10 |     settings.theme = String::from("light");
   |     ^^^^^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Settings>`
```

按三处来看：

- **结论**（报错第一行）：不能给 `Rc` 里的数据赋值。`assign` 是“赋值”，`data` 是“数据”。编号 `E0594` 第 7 章的练习里见过，意思相近：这个位置不许你赋值。
- **地点**（报错第二行）：`src/main.rs:10:5`，第 10 行、第 5 个字符。第 10 行开头有 4 个空格，第 5 个字符正是 `settings` 的 `s`。
- **箭头**（报错第五行）：`^^^^` 指着 `settings.theme`。后面的 `cannot assign` 还是“不能赋值”。

报错最后一行 `help` 是编译器附带的帮助，说的是原因。想隔着 `Rc` 去改里面的东西，得有一张叫 `DerefMut` 的能力清单。`Rc` 没有它。`RefCell` 有。所以套一层 `RefCell` 就能改：它先查一遍规矩，确认没人在借，才让你改。`modify through a dereference` 的意思是“隔着引用去改里面的东西”。能力清单就是 trait，第 7 章说过，第 10 章细讲。

- **为什么错**：`Rc` 里的值可能有好几个主人。别的主人也许正借着读它。有人正读着，你一改，读的人就可能读到已经不存在的东西。所以 `Rc` 不放任何人改，第一个主人也不行。
- **怎么改**：要改的部分交给 `RefCell`，在 `Rc` 里面再包一层：

```rust
// Rust —— ✅ 要改的部分交给 RefCell
use std::cell::RefCell;
use std::rc::Rc;

struct Settings {
    theme: String,
}
fn main() {
    let settings = Rc::new(RefCell::new(Settings { theme: String::from("dark") }));
    settings.borrow_mut().theme = String::from("light");
    println!("{}", settings.borrow().theme);
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行的注释算进去。

- 第 9 行分两层。里面一层 `RefCell::new(…)`，把设置装进“可以借来改”的盒子。外面一层 `Rc::new(…)`，再装进“几个人共用”的盒子。
- 第 10 行的 `settings.borrow_mut()` 是借来改。借着改的时候，把 `theme` 换成 `"light"`。这条语句一做完，守卫被丢弃，这次借用就还了。
- 第 11 行的 `settings.borrow()` 是借来读，打印 `light`。

这就是前面“套路：`Rc<RefCell<T>>`”那一节的写法。运行 `cargo run`，打印 `light`。

### 错误二：把 `Rc` 交给线程

前面说 `Arc` 是给几个线程用的 `Rc`，`Rc` 自己不能交给线程。这一段就写一个把 `Rc` 交给线程的程序，看编译器怎么说。它用到第 13 章的几个写法，这里照着抄就行，第 13 章会细讲。

三样写法，先各说一句：

- `use std::thread;`：把线程工具请进来。和前面 `use std::rc::Rc;` 是同一种写法。有了它，下面才能直接写 `thread::spawn`。
- `thread::spawn(…)`：开一个新线程。`spawn` 是“另开一个”的意思。好比再叫一个工人来，括号里交给他的代码，由他自己去跑。
- `move || { … }`：就是交给他的那段代码。`||` 是两个竖线，和 `\` 在同一个键上，按住 Shift 再按它，要按两次。`move` 的意思是：这段代码用到的东西，都交给新线程自己拿着。

```rust,ignore
// Rust —— ❌ 把 Rc 交给另一个线程
use std::rc::Rc;
use std::thread;

fn main() {
    let settings = Rc::new(String::from("dark"));
    let for_worker = Rc::clone(&settings);
    let handle = thread::spawn(move || {
        println!("{}", for_worker);
    });
    handle.join().unwrap();
}
```

这一段也编译不过。报错很长，有二十来行。只留最重要的几行，中间用 `...` 省略：

```text
error[E0277]: `Rc<String>` cannot be sent between threads safely
   --> src/main.rs:8:32
    |
  8 |       let handle = thread::spawn(move || {
    |                    ------------- ^------
    |  __________________|_____________within this `{closure@src/main.rs:8:32: 8:39}`
...
    = help: within `{closure@src/main.rs:8:32: 8:39}`, the trait `Send` is not implemented for `Rc<String>`
```

按三处来看：

- **结论**（报错第一行）：`Rc<String>` 不能安全地在线程之间传递。`sent` 是“送”，`safely` 是“安全地”，`between threads` 是“线程之间”。编号 `E0277` 前面没细讲过，记住这句中文就行。
- **地点**（报错第二行）：`src/main.rs:8:32`，第 8 行、第 32 个字符。数下去正是 `move` 这个词。`move` 本身没写错。编译器只是在这里发现：交给新线程的东西里，有一个 `Rc`。
- **箭头**（报错第五、六行）：`-------------` 指着 `thread::spawn`，`^------` 指着 `move ||`。报错第六行那条长横线和带 `closure` 的英文先不用管。`closure` 是“闭包”。

报错最后一行 `help` 说了原因：`Rc<String>` 没有 `Send` 这张能力清单。`Send` 的意思是“这个类型的值可以交给别的线程”。`...` 省略的那几行，指向 Rust 自带的源代码。你屏幕上，`help` 后面还有几行 `note:`，也是指向那里。看不懂的先不管。

- **为什么错**：`Rc` 盒子上的计数是个普通的数字。两个线程同一时刻去改它，就可能少算一次。就是前面那个例子：两个工人同时看到 5，都写回 6。所以编译器不许 `Rc` 离开原来的线程。
- **怎么改**：换成 `Arc`。一共改三处：

```rust
// Rust —— ✅ 换成 Arc，就能交给线程了
use std::sync::Arc;
use std::thread;

fn main() {
    let settings = Arc::new(String::from("dark"));
    let for_worker = Arc::clone(&settings);
    let handle = thread::spawn(move || {
        println!("{}", for_worker);
    });
    handle.join().unwrap();
}
```

改的三处：

1. 第 2 行的 `use std::rc::Rc;` 换成 `use std::sync::Arc;`。`sync` 是标准库里一个文件夹的名字，意思不用管。`Arc` 住在 std 的 `sync` 里面。
2. 第 6 行的 `Rc::new` 换成 `Arc::new`。
3. 第 7 行的 `Rc::clone` 换成 `Arc::clone`。

上面这段 Rust 代码做的事，逐行看：

- 第 6 行把一段文字装进 `Arc` 盒子，起名叫 `settings`。
- 第 7 行多一个主人，起名叫 `for_worker`。`for_worker` 是“给工人的”。
- 第 8 行到第 10 行是一整句：开一个新线程，把 `for_worker` 交给它，让它打印那段文字。运行起来，打印 `dark`。
- 第 11 行的 `handle.join().unwrap();`，意思是等新线程干完，`main` 再往下走。`handle` 是“把手”，这里就是那个新线程。拿着这个把手，才能等新线程干完。这是固定写法，第 13 章会讲。

### 错误三：`RefCell` 借了两次，程序跑到一半停下

前两个错误，编译器都拦住了。这一个它拦不住。代码能编译，程序也跑起来了，跑到一半才停下。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 前面的借用还没还，又要借去改
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();
    let write = score.borrow_mut();
    println!("{}", write);
}
```

编译的时候，先会看到一条黄色警告：`unused variable`（没再用过的变量），说的是 `read`（“读”）。它只是提醒，不是出错的原因，不用管。然后程序跑起来，屏幕上是：

```text
thread 'main' (29412) panicked at src/main.rs:7:23:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

这种消息第 5 章见过一次，那次是下标越界。屏幕最后 cargo 还会说一行 `error: process didn't exit successfully … (exit code: 101)`。`process` 是“进程”，`exit` 是“退出”。整句的意思是“程序没有正常结束”。第 5 章说过，`101` 的意思就是程序崩溃了。

编译报错看三处：结论、地点、箭头。程序停下时的消息没有箭头，看另外三处：地点、原因、提示。

- **地点**（报错第一行）：`thread 'main'` 是“名叫 `main` 的线程”，就是程序一开始就在跑的那个。后面 `panicked at src/main.rs:7:23:`，`panicked` 是“崩了”，Rust 把程序崩溃叫 panic。地点是第 7 行、第 23 个字符，正是 `borrow_mut` 这几个字。括号里的 `29412` 是线程的编号，每次运行都不一样。你屏幕上是别的数字，很正常。
- **原因**（报错第二行）：`RefCell already borrowed`，意思是“这个 `RefCell` 已经借出去了”。旧一点的 Rust 版本，这一行显示的是 `already borrowed: BorrowMutError`。两句话是同一件事。你手里还拿着借来读的，又要借去改。`RefCell` 不答应，程序就在这一行停下。手里拿着的是借来改的，又去借来改，也是这一句。
- **提示**（报错第三行）：`note: …` 说想看程序是从哪里走到这里的。想看，就要先设置一个叫 `RUST_BACKTRACE` 的环境变量。现在用不着，先不管。

消息读懂了。下面说为什么错，怎样改。

**为什么错**：第 6 行的 `score.borrow()` 是借来读，拿回来的是守卫。守卫被丢弃，这次借用才算还。`read` 存进了变量，要到 `main` 的结尾才被丢弃。所以第 7 行的时候，借来读的那次还没还。第 7 行的 `write`（“写”）又要借去改。这违反了借用的第一条规则：同一时刻，读和改不能一起借。这条规则是第 7 章讲的。

为什么 `read` 要到 `main` 的结尾才被丢弃？守卫什么时候被丢弃，分两种情况。第 7 章的引用是“最后一次用完就结束”，守卫和它不一样。

- 守卫没存进变量，拿来就用：比如前面 `*score.borrow_mut() += 5;` 那一行。那条语句一做完，守卫就丢弃，这次借用就还了。前面说的“通常就是这条语句结束”，指的是这一种。
- 守卫存进了变量：比如这里的 `let read = score.borrow();`。它一直活到自己所在的那对花括号结束。中间不管你再用不用它，都一直占着。

**怎么改**：让借来读的那一段先结束，再去借去改。办法是给它单独一对花括号：

```rust
// Rust —— ✅ 读完就还，再去借来改
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    {
        let read = score.borrow();
        println!("{}", read);
    }
    *score.borrow_mut() += 5;
    println!("{}", score.borrow());
}
```

上面这段 Rust 代码做的事，逐行看：

- 第 6 行到第 9 行是一对单独的花括号。作用域就是包着变量的那对花括号，第 7 章说过。`read` 的作用域就是这一对。
- 第 9 行花括号结束，`read` 被丢弃。借来读的这次，到这里才还。
- 第 10 行现在没人在读，可以借来改了。`*score.borrow_mut() += 5`，和前面的例子一样：借来改，加上 5。
- 第 11 行借来读，打印 `15`。

运行结果是先打印 `10`，再打印 `15`。要是只读一次，就别把守卫存进变量。像第 11 行那样直接放进 `println!`。这条语句一做完，守卫就被丢弃，就是上面的第一种情况。

想在借不到的时候做点别的，不让程序停下，就用 `try_borrow_mut()`。它借不到时不崩溃，而是交回一个 `Err`：

```rust
// Rust —— ✅ 借不到的时候，走另一条路
use std::cell::RefCell;

fn main() {
    let score = RefCell::new(10);
    let read = score.borrow();
    match score.try_borrow_mut() {
        Ok(write) => println!("got it: {}", write),
        Err(_) => println!("cannot borrow: someone is reading"),
    }
    println!("{}", read);
}
```

`try_borrow_mut()` 和 `borrow_mut()` 做的是同一件事。区别在借不到的时候：它不崩溃，交回一个 `Result`。`Result` 是“成功或者失败”的盒子，前面说过，第 9 章细讲。`match` 是第 6 章学的：两种情况各走一条路。借到了是 `Ok(write)`，里面是守卫，会打印 `got it`（“借到了”）。借不到是 `Err(_)`。括号里的 `_` 是第 6 章的万能写法：里面是什么，都不看。

- 第 7 行到第 10 行：`read` 还在手里，所以借不到。走的是 `Err(_)` 那一条，打印 `cannot borrow: someone is reading`，意思是“借不到：有人在读”。
- 第 11 行：程序没有停下，接着往下打印 `10`。

三段都看完，把 `src/main.rs` 换回原来那段：`main` 里只有一行 `println!("Hello, world!");`。

***

## 进阶：一个例子——几个人共用的计数器

把 `Rc` 和 `RefCell` 套在一起，就得到 Rust 里最像 JavaScript 对象的东西。它能让几个变量共用一份值，而且谁都能改。这一节看一个最小的例子。

JavaScript 里这样写：

```js
// JavaScript —— 两个变量指着同一个对象，谁都能加
const counter = { value: 0 };
const theirs = counter;
counter.value += 1;
theirs.value += 1;
theirs.value += 1;
console.log(counter.value);    // 3
console.log(theirs.value);     // 3
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去，不打的话各减 1。

- 第 2 行造出一个对象 `counter`，只有一格 `value`，一开始是 0。`counter` 是“计数器”，`value` 是“值”。
- 第 3 行把 `counter` 赋给 `theirs`，复制的是引用。两个变量指着同一个对象。`theirs` 是“他们的”。
- 第 4 行到第 6 行各加一次。不管从哪个变量加，加的都是同一格 `value`。
- 第 7 行和第 8 行各打印一次，都是 `3`。

Rust 里，一个值只有一个主人。想让两个变量共用一份计数，还都能加，要把两样工具套在一起：

```rust
// Rust —— 几个变量共用一份计数，谁都能加
use std::cell::RefCell;
use std::rc::Rc;
fn main() {
    let counter = Rc::new(RefCell::new(0));
    let theirs = Rc::clone(&counter);
    *counter.borrow_mut() += 1;
    *theirs.borrow_mut() += 1;
    *theirs.borrow_mut() += 1;
    println!("{}", counter.borrow());
    println!("{}", theirs.borrow());
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法和上面一样。想自己试，就把它换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`。它打印两个 `3`。

- 第 5 行是两层套着的，从里往外看。里面一层 `RefCell::new(0)`：把 `0` 装进一个能借来改的盒子。外面一层 `Rc::new(…)`：把它再装进一个能由几个人共用的盒子。整个东西的类型是 `Rc<RefCell<i32>>`，也是从里往外读。
- 第 6 行的 `Rc::clone(&counter)` 多一个主人，起名叫 `theirs`。`counter` 和 `theirs` 是同一份计数的两个主人。
- 第 7 行分两层。`counter.borrow_mut()` 是借来改，拿到守卫。外面的 `*` 是“背后的那个值”，第 7 章讲过。守卫的背后，就是那个数。整句的意思是：借来改，把那个数加 1。语句一做完，守卫被丢弃，这次借用就还了。
- 第 8 行和第 9 行，从另一个主人 `theirs` 那里借来改，各加 1。改的是同一份数。
- 第 10 行和第 11 行借来读，各打印 `3`。

两边对照一下。JavaScript 的 `theirs.value += 1` 是直接改。Rust 要先 `borrow_mut()`，语句一做完就还。两边的结果一样：从哪个变量看都是 `3`。

试一试，让 `RefCell` 当场抓住一次。在第 7 行的前面加一行 `let hold = counter.borrow_mut();`，再运行 `cargo run`。这一行借来改，存进了变量 `hold`，一直没还。`hold` 是“握在手里”。下一行又要借来改，程序就在那一行停下。

屏幕上的报错和“错误三”一样：第二行是 `RefCell already borrowed`，地点是第 8 行。旧一点的 Rust 版本写成 `already borrowed: BorrowMutError`，是同一件事。前面还会多一条黄色警告，说 `hold` 没再用过，不用管。看完把加的那一行删掉。

两样工具各管各的：`Rc` 管共用。`RefCell` 管的是规矩：有人违规，当场抓住。

### 动手做两道题

下面两道题都用 `hello` 项目。先把输入法切到英文，前面“亲眼看一次”说过怎么切。每道题做完，把 `src/main.rs` 换回原来那段：`main` 里只有一行 `println!("Hello, world!");`。

<details>
<summary><strong>🏋️ 练习：一本共用的日志本</strong>（点击展开）</summary>

**挑战**：写一个 `Logger`（记录器）。两个 `Logger` 共用同一本日志。谁都能往里记一条，记完把整本日志打印出来。前面的计数器例子，是直接拿着 `Rc` 用。这里多造一个 `Logger`，是为了练习给共用的东西写方法。

1. 下面两个代码块是同一个文件里的两段，不是两个文件。把它们都放进 `hello` 项目的 `src/main.rs`，中间空一行。第一段有两处 `/*  */`。`/*  */` 是一个空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。中文注释和 (1) (2) 可以不打。

```rust,ignore
use std::cell::RefCell;
use std::rc::Rc;
struct Logger { entries: Rc<RefCell<Vec<String>>> }
impl Logger {
    fn log(&self, message: &str) {
        // (1) 借来改，往日志里加一条
        /*  */
        // (2) 借来读，用 {:?} 打印整本日志
        /*  */
    }
}
```

```rust,ignore
fn main() {
    let app = Logger { entries: Rc::new(RefCell::new(Vec::new())) };
    let web = Logger { entries: Rc::clone(&app.entries) };
    app.log("start");
    web.log("request received");
    app.log("stop");
}
```

2. 先认识这段骨架。`Logger` 是一张登记表，只有一格 `entries`（“条目”）。这一格装的是一个 `Rc<RefCell<Vec<String>>>`：一本日志是一个装着 `String` 的 `Vec`，可以借来改，可以几个人共用。`log` 是一个方法，只要 `&self`，借着读自己这个 `Logger`。
3. 第二段不用改。它的第 2 行造出第一本空日志，装进 `Rc` 和 `RefCell` 两层盒子，登记成 `app`。第 3 行照着 `app` 的格子再造一个 `Logger`，起名叫 `web`。它的 `entries` 是 `Rc::clone(&app.entries)`：多一个主人。所以 `app` 和 `web` 共用同一本日志。`app` 是“应用程序”，`web` 是“网页这一边的”。
4. 提示。(1) 照前面计数器例子第 7 行的思路：先借来改，再动手。这里不写 `*` 和 `+= 1`，改成往里 `push` 一条。整行是 `self.entries.borrow_mut().push(String::from(message));`。`self.entries` 是“自己这个 `Logger` 的 `entries` 那一格”。`push` 是往列表末尾加一项。它要的是一个 `String`，所以先用 `String::from(…)` 把借来的文字变成 `String`。`message` 是“消息”。第 7 章练习的 `add` 方法，就是这样写的。
5. (2) 只指路，不给代码。只是读，用的不是 (1) 的 `borrow_mut()`。想想计数器例子第 10 行，借来读用的是哪个方法。`{:?}` 打印一个列表，第 5 章学过。这一行以 `println!("{:?}",` 开头，后面接上借来读的写法。
6. 两处填好，运行 `cargo run`。应该打印三行：先是 `["start"]`，再是 `["start", "request received"]`，最后是 `["start", "request received", "stop"]`。`start` 是“开始”，`request received` 是“收到请求”，`stop` 是“停”。
7. 再想一想：把第二段第 3 行的 `Rc::clone(&app.entries)` 换成 `Rc::new(RefCell::new(Vec::new()))`。`web` 就有了一本自己的空日志。再运行，三行各打印什么？

<details>
<summary>🔑 参考答案</summary>

```rust
use std::cell::RefCell;
use std::rc::Rc;
struct Logger { entries: Rc<RefCell<Vec<String>>> }
impl Logger {
    fn log(&self, message: &str) {
        self.entries.borrow_mut().push(String::from(message));
        println!("{:?}", self.entries.borrow());
    }
}
```

`main` 不用改，就是题目里那段。

再想一想：三行依次是 `["start"]`、`["request received"]`、`["start", "stop"]`。`web` 的日志和 `app` 的不再是同一本。`web` 记的那一条，`app` 看不见。

**关键要点**：几个变量共用一份值，用 `Rc`。要改它，里面再包一层 `RefCell`：改的时候 `borrow_mut()`，读的时候 `borrow()`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：数一数有几人在用</strong>（点击展开）</summary>

**挑战**：用 `Rc::strong_count` 亲眼看主人数怎样变。这一题只有 `main`，三处空位。

1. 把 `src/main.rs` 换成下面的骨架，把三处 `/*  */` 换成真正的代码。中文注释和 (1) (2) (3) 可以不打。

```rust,ignore
use std::rc::Rc;
fn main() {
    let shared = Rc::new(String::from("shared"));
    let mut owners = Vec::new();
    // (1) 往列表里放一个新主人，不复制数据
    /*  */
    // (2) 打印 shared 现在有几个主人
    /*  */
    owners.clear();
    // (3) 再打印一次
    /*  */
}
```

2. 先认识骨架。`owners`（“主人们”）是一个 `Vec`，用来装新来的主人。`owners.clear()` 是 `Vec` 自带的方法：把列表清空，里面装的东西全部丢弃。
3. 提示。(1) 要放进列表的是 `Rc::clone(&shared)`。外面套上 `owners.push( … );`，第 5 章学过。(2) 照抄前面“亲眼看一次”那一节的第 7 行，把 `a` 换成 `shared`。(3) 只指路，不给代码：和 (2) 一模一样，再写一遍。
4. 运行 `cargo run`。第一次打印 `2`，第二次打印 `1`。
5. 再想一想：为什么最后是 `1`，不是 `0`？

<details>
<summary>🔑 参考答案</summary>

```rust
use std::rc::Rc;
fn main() {
    let shared = Rc::new(String::from("shared"));
    let mut owners = Vec::new();
    owners.push(Rc::clone(&shared));
    println!("{}", Rc::strong_count(&shared));   // 2
    owners.clear();
    println!("{}", Rc::strong_count(&shared));   // 1
}
```

再想一想：`shared` 自己就是第一个主人。列表里的那一个走光了，它还在。只有它也离开作用域，值才会被丢弃。

**关键要点**：`Rc::clone` 多一个主人，`Rc::strong_count` 数主人数。最后一个主人还在，值就在。

</details>
</details>

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 讲的是移动和借用规则，这一章是在那些规则上开的口子；[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) 讲的是引用比它指向的值活得更久会怎样；[第 13 章 — 并发](ch13-concurrency.md) 会在多个线程里用到 `Arc` 和 `Mutex`。

***
