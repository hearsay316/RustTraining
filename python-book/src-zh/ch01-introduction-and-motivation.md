## 讲师简介和这门课的总体思路

- 讲师简介
    - 微软 SCHIE 团队的首席固件架构师。SCHIE 的全称是“硅与云硬件基础设施工程”（Silicon and Cloud Hardware Infrastructure Engineering）。
    - 行业里的资深老手，擅长安全、系统编程（固件、操作系统、虚拟机监控器）、CPU 与平台架构，以及 C++ 系统开发。
    - 2017 年（@AWS EC2）开始用 Rust 编程，从此爱上了这门语言。
- 这门课打算做成尽量多互动的形式
    - 前提：你已经会 Python，也熟悉它周围的生态
    - 例子都特意把 Python 里的概念对到 Rust 里相应的写法
    - **任何时候都欢迎你提问，把不明白的地方弄清楚**

> **📖 名词解释**
> - **固件（firmware）**：藏在硬件设备里的软件，设备一通电它就开始干活，比如路由器里自带的那一小段程序。
> - **系统编程（systems programming）**：写操作系统这类“离硬件很近”的软件。
> - **虚拟机监控器（hypervisor）**：一台电脑上同时跑好几台“虚拟电脑”时，负责给它们分配和管理硬件的那层软件。
> - **CPU**：电脑里负责计算的零件，程序里“算数”的活基本都由它来干。
> - **平台架构（platform architecture）**：一台电脑内部是怎么搭起来的：用的是什么芯片，各个零件怎样连在一起。
> - **C++**：另一种编程语言，比 Rust 出现得早，常用来写系统软件。
> - **AWS EC2**：亚马逊公司（Amazon）的一项云服务，简单说就是在网上租电脑来跑程序。前面的“@”是“在……”的意思，也就是说这位讲师当时就在那里工作。
> - **生态（ecosystem）**：围着一门语言长起来的一整套东西：现成的库、工具，还有用它们的人。

---

## 为什么 Python 程序员该学 Rust {#the-case-for-rust-for-python-developers}

> **你将学到什么：** Python 程序员为什么开始用 Rust；真实世界里的性能大胜（Dropbox、Discord、Pydantic）；什么时候该选 Rust、什么时候该继续用 Python；以及这两种语言在最核心的想法上有什么不同。
>
> **难度：** 🟢 入门

### 性能：从几分钟到几毫秒

先打个比方。

> **💡 生活比喻**
> 同样是把一大摞账本一页一页地加总。Python 像一位每翻一页都要先查一遍手册的会计：这个数是什么种类、加法该怎么做，每次都得现查。Rust 像一位事先把整套步骤背熟的会计，拿起账本就直接算。账本只有几页时，两个人的差距看不太出来；账本厚到几百万页，差距就一下子拉开了。

Python 在 **CPU 密集**（CPU-bound）的工作上是出了名的慢。Rust 却能提供 C 语言级别的性能，写起来又有高级语言的手感。

下面两段代码做的是同一件事：算斐波那契数，算 1000 万次，比一比谁快。

```python
# Python — ~2 seconds for 10 million calls
import time

def fibonacci(n: int) -> int:
    if n <= 1:
        return n
    a, b = 0, 1
    for _ in range(2, n + 1):
        a, b = b, a + b
    return b

start = time.perf_counter()
results = [fibonacci(n % 30) for n in range(10_000_000)]
elapsed = time.perf_counter() - start
print(f"Elapsed: {elapsed:.2f}s")  # ~2s on typical hardware
```

Python 版的注释说：这样调用 1000 万次，大约要 2 秒（在普通硬件上大约是 2 秒）。

```rust
// Rust —— 同样是 1000 万次调用，大约只要 0.07 秒
use std::time::Instant;

fn fibonacci(n: u64) -> u64 {
    if n <= 1 {
        return n;
    }
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 2..=n {
        let temp = b;
        b = a + b;
        a = temp;
    }
    b
}

fn main() {
    let start = Instant::now();
    let results: Vec<u64> = (0..10_000_000).map(|n| fibonacci(n % 30)).collect();
    println!("Elapsed: {:.2?}", start.elapsed());  // ~0.07s
}
```

> 注意：要公平地比较性能，Rust 这边应该用**发布模式**（release mode）来跑，也就是 `cargo run --release`。
>
> **为什么会差这么多**？Python 每做一个 `+`，都要先查一次字典（dictionary lookup），才知道该执行哪段代码；整数是包在堆上的对象里的，得先拆开包装取出来（unbox）；每做一步操作，还要检查一遍类型。Rust 则把 `fibonacci` 直接编译成寥寥几条 x86 的 `add`/`mov` 指令——和 C 编译器生成的代码一样。

> **📖 名词解释**
> - **斐波那契数列（Fibonacci）**：从 0 和 1 开始，后面每个数都是前两个数之和：0、1、1、2、3、5、8……上面两段代码算的就是这个。
> - **CPU 密集（CPU-bound）**：程序快不快，主要看 CPU 算得快不快——时间大多花在计算上，而不是等网络、等硬盘。
> - **编译（compile）和编译器（compiler）**：编译是把人写的代码翻译成电脑能直接执行的指令；编译器是干这件事的程序。
> - **高级语言（high-level language）**：写起来更接近人的思路，不用操心电脑底层细节的语言。
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、跑测试。`cargo run --release` 就是“用发布模式编译并运行”。
> - **发布模式（release mode）**：Cargo 的一种编译设置。平时开发用的设置方便调试；发布模式会让编译器多做优化，程序跑起来快得多，代价是编译要更久。
> - **字典查找（dictionary lookup）**：像查字典一样，先按名字找到对应的内容，再照着做。Python 执行很多操作之前，都要先这样查一次。
> - **堆（heap）和堆对象**：堆是存放东西的“仓库”，空间大，但要登记、找起来慢一点。Python 的整数不是光秃秃的数字，而是包成一个对象放在堆上。
> - **拆箱（unbox）**：把包在对象里的整数拆出来，拿到光秃秃的数字。
> - **类型（type）**：一个值是“哪一种”东西：整数、文字，还是别的。类型检查就是查一查它是不是想要的那一种。
> - **指令（instruction）和 x86**：指令是 CPU 能直接执行的最基本的命令，`add` 是做加法，`mov` 是搬运数据。x86 是常见的一类 CPU，很多电脑用的都是它。

### 不用垃圾回收器，也能保证内存安全

先打个比方。

> **💡 生活比喻**
> 内存像一间仓库，每件东西上都挂着一块牌子，写着“现在有几个地方在用它”。Python 的办法是**数牌子上的数**（引用计数）：多一个地方用它，数字加一；有一个地方不用了，数字减一；减到 0，这件东西就可以收走。麻烦在于：要是两件东西互相写着“对方在用我”，各自的数字就永远减不到 0，它们会一直占着仓库——除非另外派一位巡查员，专门把这种“互相挂钩”的情况找出来。Rust 换了办法：**每件东西只有一个主人**（所有权）。主人不要了，东西连同归它管的一切，马上一起收走。不用数数，也不用巡查员。

Python 靠**引用计数**（reference counting）式的垃圾回收来管理内存，它有几个大家都知道的问题：循环引用、`__del__` 什么时候被调用说不准，还有内存碎片。这些问题，Rust 在编译期就消除了。

```python
# Python — circular reference that CPython's ref counter can't free
class Node:
    def __init__(self, value):
        self.value = value
        self.parent = None
        self.children = []

    def add_child(self, child):
        self.children.append(child)
        child.parent = self  # Circular reference!

# These two nodes reference each other — ref count never reaches 0.
# CPython's cycle detector will *eventually* clean them up,
# but you can't control when, and it adds GC pause overhead.
root = Node("root")
child = Node("child")
root.add_child(child)
```

这段 Python 代码定义了一个 `Node` 类（节点），造出了一个 CPython 的引用计数器释放不了的循环引用：`add_child` 把孩子加进列表的同时，也让孩子记下“父亲是谁”——注释里标出来的正是这一句：循环引用！于是两个节点互相引用，引用计数永远到不了 0。CPython 的循环检测器*最终*会清理掉它们，但你控制不了是什么时候，而且这还会带来 GC 暂停的额外开销。

```rust
// Rust —— 所有权的设计，从一开始就不让循环引用出现
struct Node {
    value: String,
    children: Vec<Node>,  // 孩子是被父亲“拥有”的 —— 不可能绕成一个环
}

impl Node {
    fn new(value: &str) -> Self {
        Node {
            value: value.to_string(),
            children: Vec::new(),
        }
    }

    fn add_child(&mut self, child: Node) {
        self.children.push(child);  // 所有权在这里交接
    }
}

fn main() {
    let mut root = Node::new("root");
    let child = Node::new("child");
    root.add_child(child);
    // root 被丢弃（drop）时，所有孩子也跟着一起被丢弃。
    // 收走的时机是确定的，零开销，没有 GC。
}
```

> **关键洞察**：在 Rust 里，孩子并不保存一份“指回父亲”的引用。如果你真的需要交叉引用（比如图这种结构），就得用明明白白的机制，比如 `Rc<RefCell<T>>` 或者索引——这样一来，复杂的地方是看得见的，也是你有意加上去的。

> **📖 名词解释**
> - **内存（memory）**：程序运行时存放数据的地方。
> - **垃圾回收器（Garbage Collector，简称 GC）**：自动帮你收回“已经没人用的内存”的那段程序。
> - **引用计数（reference counting）**：给每样东西记着“现在有几个地方在用它”，减到 0 就回收。
> - **循环引用（circular reference）**：两个（或几个）东西互相记着对方，于是各自的计数永远到不了 0。
> - **CPython**：我们平时用的、最常见的那种 Python（用 C 语言写成的解释器）。
> - **循环检测器（cycle detector）**：CPython 垃圾回收器里专门找出“互相挂钩、计数减不到 0”的那堆东西并清理掉的部分。
> - **`__del__`**：Python 对象被回收时会自动调用的一个方法，有点像“临终遗言”。它什么时候被调用，由回收器决定。
> - **内存碎片（memory fragmentation）**：内存被切成许多不连续的小块：加起来也许够，却找不到一整块够大的地方。
> - **GC 暂停（GC pause）**：垃圾回收器干活的时候，程序得停下来等它。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。
> - **引用（reference）**：一张写着“东西在哪儿”的便条，顺着它能找到那样东西。
> - **图（graph）**：一种数据结构，由很多节点和连接节点的边组成；一个节点可以连向好几个节点，节点之间也可以互相连接。
> - **`Rc<RefCell<T>>`**：Rust 里让几个地方共同持有同一样东西、而且还能修改它的写法。`Rc` 是记着“现在有几人在用”的收纳盒，`RefCell` 是“允许修改盒子里东西”的收纳盒。
> - **索引（indices）**：不直接存“指向对方的东西”，而是存一个编号（比如“第几个”），要用时按编号去找。

***

## Python 常见的几个痛点，以及 Rust 怎么解决 {#common-python-pain-points-that-rust-addresses}

### 1. 运行时的类型错误

先打个比方。

> **💡 生活比喻**
> 函数像一个柜台窗口，窗口上贴着“只收整数编号”。Python 的做法是：贴归贴，谁来都照办；等发现递进来的是一张纸条、办不下去了，才报错——这时队伍里可能已经排了一长串人。Rust 的做法是：门口站着一位检查员，你还没进门，他先把你手里的东西挨个看一遍，类型不对就不让进。

Python 程序上线之后最常见的 bug：给函数传错了类型。**类型提示**（type hints）有帮助，可它不是强制执行的。

```python
# Python — type hints are suggestions, not rules
def process_user(user_id: int, name: str) -> dict:
    return {"id": user_id, "name": name.upper()}

# These all "work" at the call site — fail at runtime
process_user("not-a-number", 42)        # TypeError: int has no .upper()
process_user(None, "Alice")             # Silently stores None as id — bug hides until downstream code expects int

# Even with mypy, you can still bypass types:
data = json.loads('{"id": "oops"}')     # Always returns Any
process_user(data["id"], data["name"])  # mypy can't catch this
```

这段 Python 代码的意思是：类型提示只是建议，不是规矩。`process_user` 的类型提示说，`user_id` 要一个整数，`name` 要一个字符串，返回一个字典。可调用时类型传错，照样能“跑”——这些调用在调用处都“没问题”，问题要到运行时才冒出来。第一处调用把字符串 `"not-a-number"` 和整数 `42` 传了进去，运行时报 `TypeError`：整数没有 `.upper()` 这个操作。第二处调用传的是 `None` 和 `"Alice"`，程序不报错，只是悄悄把 `None` 存成了 id；这个 bug 一直藏着，直到后面的代码需要整数时才出事。即使用了 mypy，类型照样能被绕过去：`json.loads` 的返回值永远是 `Any`，所以最后一行那种调用，mypy 抓不住。

```rust
// Rust —— 程序还没运行，编译器就把上面这些错误全都抓住了
fn process_user(user_id: i64, name: &str) -> User {
    User {
        id: user_id,
        name: name.to_uppercase(),
    }
}

// process_user("not-a-number", 42);     // ❌ 编译错误：这里要的是 i64，给的却是 &str
// process_user(None, "Alice");           // ❌ 编译错误：这里要的是 i64，给的却是 Option
// 多传了参数，永远是编译错误。

// 反序列化 JSON 也是类型安全的：
#[derive(Deserialize)]
struct UserInput {
    id: i64,     // 在 JSON 里必须是数字
    name: String, // 在 JSON 里必须是字符串
}
let input: UserInput = serde_json::from_str(json_str)?; // 类型对不上，就返回 Err
process_user(input.id, &input.name); // ✅ 类型保证是对的
```

> **📖 名词解释**
> - **bug**：程序里的错误，会让程序算错或者崩溃。
> - **运行时类型错误（runtime type error）**：程序跑起来以后才发现“类型不对”的错误。
> - **类型提示（type hints）**：Python 里给参数和返回值标注类型的写法，比如 `user_id: int`。它只是写给人看的说明，Python 本身不会照着它拦你。
> - **mypy**：Python 的类型检查工具：它读你的类型提示，把可疑的地方警告给你听。但它只在检查时提醒，程序运行时不拦。
> - **`Any`**：mypy 眼里“什么类型都行”的类型。一个值一旦是 `Any`，mypy 就不再对它做检查。
> - **JSON**：一种很常见的、用文字表示数据的格式，网上传来传去的数据常用它。
> - **反序列化（deserialize）**：把 JSON 这样的文字“拆包还原”成程序里的数据结构。
> - **类型安全（type-safe）**：类型对不上就过不了关，不会让错的东西混进来。
> - **编译错误（compile error）**：编译器检查代码时发现的问题，程序还没跑起来就报给你。

### 2. `None`：十亿美元的错误（Python 版）

先打个比方。

> **💡 生活比喻**
> 自动售货机本该掉下来一罐饮料，可它有时只会吐出一个空盒子，而且盒子上没有任何记号。在 Python 的世界里，你要等到伸手去拉拉环的那一刻，才发现里面是空的。Rust 规定：凡是“可能给不出东西”的地方，交出来的必须是一个贴了标签的盒子，标签写明“有”还是“没有”；你不先看标签，就没法把里面的东西拿出来。

`None` 可以出现在任何“本该有一个值”的地方。Python 没有任何编译期的办法，能阻止 `AttributeError: 'NoneType' object has no attribute ...` 这样的错误。

```python
# Python — None sneaks in everywhere
def find_user(user_id: int) -> dict | None:
    users = {1: {"name": "Alice"}, 2: {"name": "Bob"}}
    return users.get(user_id)

user = find_user(999)         # Returns None
print(user["name"])           # 💥 TypeError: 'NoneType' object is not subscriptable

# Even with Optional type hint, nothing enforces the check:
from typing import Optional
def get_name(user_id: int) -> Optional[str]:
    return None

name: Optional[str] = get_name(1)
print(name.upper())          # 💥 AttributeError — mypy warns, runtime doesn't care
```

这段 Python 代码里，`None` 到处溜。`find_user` 的类型提示说，它返回一个字典或者 `None`；`find_user(999)` 查不到这个编号的用户，返回的就是 `None`，接着 `user["name"]` 就炸了，报 `TypeError`。就算标了 `Optional` 类型提示，也没有谁强制你先检查：`get_name` 明明声明了“可能返回 `None`”，可你直接写 `name.upper()`，照样是运行时才炸出 `AttributeError`——mypy 会警告，运行时根本不管。

```rust
// Rust —— 除非你明确处理了 None，否则它根本没有机会溜进来
fn find_user(user_id: i64) -> Option<User> {
    let users = HashMap::from([
        (1, User { name: "Alice".into() }),
        (2, User { name: "Bob".into() }),
    ]);
    users.get(&user_id).cloned()
}

let user = find_user(999);  // 返回的是 Option<User> 里 None 这一种情况
// println!("{}", user.name);  // ❌ 编译错误：Option<User> 里没有 `name` 这个字段

// 你必须处理 None 这种情况：
match find_user(999) {
    Some(user) => println!("{}", user.name),
    None => println!("User not found"),
}

// 或者用组合器（combinator）：
let name = find_user(999)
    .map(|u| u.name)
    .unwrap_or_else(|| "Unknown".to_string());
```

> **📖 名词解释**
> - **`None`**：Python 里表示“这里没有东西”的值。
> - **十亿美元的错误（Billion Dollar Mistake）**：英国计算机科学家 Tony Hoare（托尼·霍尔）给他当年发明的“空值引用”起的称呼，因为它让无数程序在运行时崩溃，造成了巨大的损失。
> - **`NoneType` / `AttributeError`**：`NoneType` 是 `None` 自己的类型；`AttributeError` 是你对一个没有这项属性的东西调用方法或取属性时，Python 报的错。`'NoneType' object has no attribute ...` 的意思是“`None` 这种东西没有这个属性”。
> - **不可下标（not subscriptable）**：不能用方括号 `[...]` 去取内容。`None` 不是列表也不是字典，所以 `user["name"]` 会出错。
> - **`Optional[str]`**：Python 的类型提示写法，意思是“要么是一个字符串，要么是 `None`”。
> - **`Option<T>`**：Rust 的“多选一”盒子：`Some` 里装着值，表示有；`None` 表示没有。想拿到里面的值，必须先处理“没有”的情况。
> - **变体（variant）**：枚举（“多选一”的盒子）里的一种情况。`Some` 和 `None` 就是 `Option` 的两个变体。
> - **`match`**：Rust 的“分情况处理”：把所有可能的情况一条一条列出来，漏了一种都通不过编译。
> - **组合器（combinator）**：`Option` 自带的小工具。`.map(...)` 是“有就变换一下，没有就还是没有”；`.unwrap_or_else(...)` 是“有就用它，没有就用你给的备用值”。

### 3. GIL：Python 并发的天花板

先打个比方。

> **💡 生活比喻**
> 把线程想成工人。你叫来 4 个工人，本以为 4 个人能一起算账。可公司有条规矩：全公司只有**一把算账钥匙**，谁想动手算，谁就得先拿到它。结果 4 个工人只能轮流干活，总速度和 1 个人差不多。这条规矩就是 GIL。Rust 没有这条规矩：叫来 4 个工人，就是 4 个人同时算。

Python 的**全局解释器锁**（Global Interpreter Lock，简称 GIL）意味着：多个线程没法并行地运行 Python 代码。`threading` 只对 **I/O 密集**（I/O-bound）的工作有用；CPU 密集的工作得用 `multiprocessing`（多进程，代价是要付出序列化的开销），或者写 C 扩展。

```python
# Python — threads DON'T speed up CPU work because of the GIL
import threading
import time

def cpu_work(n):
    total = 0
    for i in range(n):
        total += i * i
    return total

start = time.perf_counter()
threads = [threading.Thread(target=cpu_work, args=(10_000_000,)) for _ in range(4)]
for t in threads:
    t.start()
for t in threads:
    t.join()
elapsed = time.perf_counter() - start
print(f"4 threads: {elapsed:.2f}s")  # About the SAME as 1 thread! GIL prevents parallelism.

# multiprocessing "works" but serializes data between processes:
from multiprocessing import Pool
with Pool(4) as p:
    results = p.map(cpu_work, [10_000_000] * 4)  # ~4x faster, but pickle overhead
```

这段 Python 代码先开 4 个线程，每个线程都跑一遍 `cpu_work`（把 0 到 n-1 的平方加起来），然后等它们全部做完。注释说：因为 GIL 的存在，线程并不能让 CPU 工作变快——4 个线程花的时间和 1 个线程差不多！GIL 阻止了并行。改用 `multiprocessing`（多进程）确实“管用”，但进程之间的数据要先打包（序列化）才能传来传去：大约快 4 倍，可是有 pickle 的开销。

```rust
// Rust —— 真正的并行：没有 GIL，也没有序列化的开销
use std::thread;

fn cpu_work(n: u64) -> u64 {
    (0..n).map(|i| i * i).sum()
}

fn main() {
    let start = std::time::Instant::now();
    let handles: Vec<_> = (0..4)
        .map(|_| thread::spawn(|| cpu_work(3_000_000)))
        .collect();

    let results: Vec<u64> = handles.into_iter()
        .map(|h| h.join().unwrap())
        .collect();

    println!("4 threads: {:.2?}", start.elapsed());  // 比单个线程快大约 4 倍
}
```

> **用上 Rayon**（Rust 的并行迭代器库）以后，并行就更简单了：
> ```rust
> use rayon::prelude::*;
> let results: Vec<u64> = inputs.par_iter().map(|&n| cpu_work(n)).collect();  // par_iter：并行版本的迭代器
> ```

> **📖 名词解释**
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **并发 / 并行（concurrency / parallelism）**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **解释器（interpreter）**：一边读你的代码、一边照着执行的程序。平时说的 Python，就是 CPython 这个解释器。
> - **全局解释器锁（Global Interpreter Lock，GIL）**：CPython 里的一把锁：任何时刻只允许一个线程执行 Python 代码。
> - **锁（lock）**：一把只允许一个人拿的钥匙，拿到的人才能做某件事。
> - **`threading`**：Python 自带的线程工具。
> - **I/O 密集（I/O-bound）**：程序的大部分时间花在“等”上——等网络传数据、等硬盘读写。这种工作用线程是划算的，因为一个线程等着的时候，可以把钥匙让给别人。
> - **`multiprocessing`（多进程）**：Python 自带的工具，另外开几个独立的进程来干活，绕开 GIL。
> - **进程（process）**：一个正在运行的程序，有自己的内存，和别的进程互不打扰。
> - **序列化（serialization）**：把东西打包成文字或字节，方便保存和运输；拆包还原叫反序列化。进程之间传数据必须先打包，花在这上面的时间就是“序列化开销”。
> - **pickle**：Python 用来打包（序列化）数据的工具。
> - **C 扩展（C extension）**：用 C 语言写、给 Python 调用的模块。
> - **crate**：Rust 的一个“包”：一整个程序，或者一个库。
> - **Rayon**：Rust 的一个库（crate），提供并行迭代器：写法和普通迭代器差不多，活却会自动分给几个线程一起干。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **`thread::spawn` / `join`**：`spawn` 是“再叫一个工人来，让他自己去干”；`join` 是“等他干完，把结果收回来”。

### 4. 部署和分发的痛苦

先打个比方。

> **💡 生活比喻**
> 把 Python 程序搬到别的机器上运行，像搬一个鱼缸：鱼（你的程序）要搬，水、过滤器和加热棒（Python 本身和一堆依赖）也得一起搬，少一样鱼就活不了。Rust 程序像一台自带电池的闹钟：整个东西就是一个盒子，拷过去就能走。

Python 程序的**部署**（deployment）是出了名的难：虚拟环境（venv）、和系统自带的 Python 打架、`pip install` 装不上、C 扩展的 wheel 包，还有带着完整 Python 运行时的 Docker 镜像。

```python
# Python deployment checklist:
# 1. Which Python version? 3.9? 3.10? 3.11? 3.12?
# 2. Virtual environment: venv, conda, poetry, pipenv?
# 3. C extensions: need compiler? manylinux wheels?
# 4. System dependencies: libssl, libffi, etc.?
# 5. Docker: full python:3.12 image is 1.0 GB
# 6. Startup time: 200-500ms for import-heavy apps

# Docker image: ~1 GB
# FROM python:3.12-slim
# COPY requirements.txt .
# RUN pip install -r requirements.txt
# COPY . .
# CMD ["python", "app.py"]
```

这段 Python 代码是一份部署清单，每一条都是要操心的问题：用哪个 Python 版本（3.9？3.10？3.11？3.12？）；虚拟环境用哪种（venv、conda、poetry 还是 pipenv）；C 扩展要不要编译器、有没有 manylinux 的 wheel 包；系统依赖（libssl、libffi 等）装没装；Docker——完整的 python:3.12 镜像有 1.0 GB；启动时间——导入很多模块的应用要 200-500 毫秒。后半段是一个约 1 GB 的 Docker 镜像的写法：从 python:3.12-slim 出发，装上 requirements.txt 里列的依赖，最后运行 app.py。

```rust
// Rust 的部署：一个静态的可执行文件，不需要运行时
// cargo build --release → 得到一个可执行文件，大约 5-20 MB
// 把它拷到哪儿都能跑 —— 不用 Python，不用 venv，没有依赖

// Docker 镜像：大约 5 MB（基于 scratch 或 distroless）
// FROM scratch
// COPY target/release/my_app /my_app
// CMD ["/my_app"]

// 启动时间：<1ms
// 交叉编译：cargo build --target x86_64-unknown-linux-musl
```

> **📖 名词解释**
> - **部署（deployment）和分发（distribution）**：部署是把写好的程序放到服务器这类机器上，让它跑起来；分发是把程序交到用户手里，让他们装上就能用。
> - **虚拟环境（virtual environment，venv）**：给每个项目单独准备的一个“小房间”，里面放这个项目专用的 Python 和库，免得和别的项目互相干扰。conda、poetry、pipenv 是管理环境和依赖的几种工具。
> - **系统 Python（system Python）**：操作系统自带的 Python。
> - **`pip install`**：Python 用来安装第三方库的命令。
> - **C 扩展和 wheel 包**：C 扩展是用 C 语言写、给 Python 调用的模块；wheel 是 Python 的安装包格式，里面装的是编译好的库。编译 C 扩展需要电脑上有编译器。
> - **manylinux**：一种 wheel 包的标准：照它打出来的包，在大多数 Linux 系统上都能直接安装。
> - **系统依赖（system dependencies）**：程序要靠操作系统提供的东西。libssl 是负责加密通信的库，libffi 是让别的语言调用 C 函数的库。
> - **Docker 和镜像（image）**：Docker 是一种“把程序和它需要的一切装进一个箱子”的工具；装好的箱子叫镜像，拷到任何装了 Docker 的机器上都能原样运行。
> - **运行时（runtime）**：这里指 Python 解释器本身。Python 程序离开它就跑不起来；而 Rust 编译出的程序自己就是一个可执行文件。
> - **导入（import）**：在 Python 里把别的模块（别人写好的一包代码）拿进来用。导入很多模块，程序启动就慢。
> - **静态可执行文件（static binary）**：程序需要的东西全装进一个文件里，拷过去就能运行，不用另装别的库。
> - **`scratch` 和 distroless**：两种几乎空空如也的 Docker 基础镜像。`scratch` 里什么都没有，只放你的程序；distroless 只带最少的系统零件，不带命令行和包管理器。
> - **交叉编译（cross-compilation）**：在一台电脑上编译，做出来的程序却拿到另一种电脑或另一个系统上运行。`x86_64-unknown-linux-musl` 是一个“目标”的名字，指常见的 PC 和服务器上、用 musl 这套基础库的 Linux。

***

## 什么时候该选 Rust，而不是 Python {#when-to-choose-rust-over-python}

先打个比方。

> **💡 生活比喻**
> 选语言像选交通工具：去楼下的便利店，骑共享单车（Python）最省事；每天要跨城上班，坐高铁（Rust）虽然得先买票、过安检，跑起来却快得多。也可以两种都用：骑车到高铁站，再坐高铁走远路。

### 这些情况选 Rust：
- **性能是关键**：数据管道、实时处理、计算量很大的服务
- **正确性要紧**：金融系统、安全攸关的代码、协议的实现
- **想要部署简单**：一个可执行文件，没有运行时依赖
- **需要底层控制**：和硬件打交道、和操作系统集成、嵌入式系统
- **需要真正的并发**：CPU 密集的并行，不用为了绕开 GIL 另想办法
- **看重内存效率**：给吃内存的服务降低云费用
- **长期运行的服务**：在意延迟是否可以预料（没有 GC 暂停）

### 这些情况继续用 Python：
- **快速做原型**：探索性的数据分析、脚本、用一次就丢的小工具
- **机器学习 / 人工智能的工作流**：PyTorch、TensorFlow、scikit-learn 这个生态
- **胶水代码**：连接各个 API、做数据转换的脚本
- **看团队的专长**：学 Rust 要花的功夫，抵不上它能带来的好处的时候
- **抢占市场要紧**：开发速度比运行速度更重要的时候
- **交互式工作**：Jupyter 笔记本、靠 REPL 驱动的开发
- **写脚本**：自动化、系统管理任务、随手写的小工具

### 两种都用（用 PyO3 的混合做法）：
- **计算量大的代码用 Rust 写**：通过 PyO3/maturin 让 Python 来调用
- **业务逻辑和流程调度留在 Python 里**：顺手，出活快
- **逐步迁移**：找出热点，换成 Rust 扩展
- **两全其美**：Python 的生态 + Rust 的性能

> **📖 名词解释**
> - **数据管道（data pipeline）**：让数据像水一样流过一站一站的程序，每一站做一步处理。
> - **实时处理（real-time processing）**：数据一来就得马上处理，不能等。
> - **安全攸关的代码（safety-critical code）**：一出错就可能伤到人、造成事故的代码，比如控制医疗设备或汽车的程序。
> - **协议实现（protocol implementation）**：按电脑之间约定好的“说话规矩”（协议）写出来的程序。
> - **运行时依赖（runtime dependency）**：程序运行时必须先装在机器上的别的东西，比如 Python 本身。
> - **底层控制（low-level control）**：直接指挥硬件，精确决定每个细节。
> - **嵌入式系统（embedded system）**：藏在家电、汽车、传感器这类设备里的小电脑系统。
> - **延迟（latency）**：从提出请求到拿到结果，中间等的那段时间。“可以预料”是指每次都差不多，不会忽快忽慢。
> - **原型（prototype）**：为了快点试出想法能不能成，粗粗做出来的初版。
> - **机器学习 / 人工智能（ML/AI）**：让电脑从数据里学规律的方法。PyTorch、TensorFlow、scikit-learn 是 Python 里常用的几个这类库。
> - **胶水代码（glue code）**：自己不做复杂的计算，只负责把几个现成的程序或服务“粘”在一起。
> - **API**：一个程序提供给别的程序的“服务窗口”：照约定的格式去请求，它就返回结果。
> - **学习曲线（learning curve）**：学会一门新技术要花的功夫。
> - **上市时间（time to market）**：产品从开始做到能卖出去，要花多久。
> - **Jupyter 笔记本（Jupyter notebook）**：一种网页式的工具，能一段一段地运行代码、马上看到结果，做数据分析常用。
> - **REPL**：“输入一行、立刻执行一行”的交互方式：打一句代码，马上看到结果。
> - **PyO3 / maturin**：PyO3 是让 Rust 和 Python 互相调用的库；maturin 是把 Rust 代码打包成 Python 扩展模块的工具。
> - **热点（hotspot）**：程序里最花时间的地方。
> - **Rust 扩展（Rust extension）**：用 Rust 写、给 Python 调用的模块，和“C 扩展”是一类东西。

***

## 真实世界里的影响：公司为什么选 Rust

### Dropbox：存储基础设施
- **改之前**（Python）：CPU 占用高，同步引擎的内存开销大
- **改之后**（Rust）：性能提升 10 倍，内存减少 50%
- **结果**：基础设施成本省下了数百万

### Discord：语音 / 视频后端
- **改之前**（Python → Go）：GC 暂停造成音频掉线
- **改之后**（Rust）：性能稳定，延迟一直很低
- **结果**：用户体验更好，服务器成本更低

### Cloudflare：边缘 Worker
- **为什么选 Rust**：能编译成 WebAssembly，在边缘也有可以预料的性能
- **结果**：Worker 冷启动只要微秒级

### Pydantic V2
- **改之前**：纯 Python 做校验——数据量大时很慢
- **改之后**：Rust 写的核心（通过 PyO3）——校验快 **5–50 倍**
- **结果**：Python 接口没变，执行速度快了一大截

### 这对 Python 程序员意味着什么：
1. **技能互补**：Rust 和 Python 解决的是不同的问题
2. **PyO3 这座桥**：可以写 Rust 扩展，让 Python 来调用
3. **懂得性能**：弄明白 Python 为什么慢，以及怎样修好热点
4. **职业成长**：系统编程的本事越来越值钱
5. **云费用**：代码快 10 倍 = 基础设施花费明显降低

> **📖 名词解释**
> - **Dropbox**：一家做网络存储（网盘）和文件同步的公司。**同步引擎**（sync engine）就是负责让你的电脑和云端文件保持一致的那个程序。
> - **基础设施（infrastructure）**：支撑程序运行的那一堆东西：服务器、网络、存储等等。
> - **Discord**：一款语音、视频和文字聊天软件。
> - **Go**：Google 公司开发的另一种编程语言，也带垃圾回收器。
> - **后端（backend）**：用户看不到、在服务器上干活的那部分程序。
> - **音频掉线（audio drops）**：通话里的声音突然断掉一下。
> - **Cloudflare**：一家提供网络加速和边缘计算服务的公司。
> - **边缘（edge）**：离用户最近的那些机房里的服务器。把程序放到那儿运行，用户等的时间就短。
> - **Worker**：在 Cloudflare 的服务器上运行的小程序。
> - **WebAssembly（简称 Wasm）**：一种能在很多环境里运行的“通用机器码”格式，Rust 可以编译成它。
> - **冷启动（cold start）**：程序从完全没在运行，到能接待第一个请求，所花的时间。
> - **微秒（microsecond）**：百万分之一秒，1 毫秒 = 1000 微秒。
> - **Pydantic**：一个 Python 库，用来检查数据对不对（校验），比如“这个字段必须是整数”。
> - **有效载荷（payload）**：一次请求里真正要传送的数据。
> - **API**：程序提供给别人的“用法约定”。Pydantic V2 换了内部的实现，但 Python 这边的用法没变。

***

## 两种语言的设计理念对比

### Python 的理念
- **可读性很重要**：语法干净，“做一件事只有一种明显的做法”
- **自带电池**：庞大的标准库，适合快速做原型
- **鸭子类型**：“走起来像鸭子，叫起来也像鸭子，那它就是鸭子……”
- **开发者的速度**：优化的是“写代码的速度”，不是“运行的速度”
- **什么都是动态的**：运行时可以修改类，还有猴子补丁、元类

### Rust 的理念
- **性能不打折**：零成本抽象，没有运行时开销
- **正确性第一**：只要能编译通过，整类整类的 bug 就不可能发生
- **明写胜过暗猜**：没有藏在暗处的行为，没有隐式转换
- **所有权**：每种资源都恰好只有一个主人——内存、文件、套接字
- **无畏并发**：类型系统在编译期就能防止数据竞争

> **📖 名词解释**
> - **设计理念（philosophy）**：一种语言最看重的几条原则，它的各种设计都是从这几条来的。
> - **标准库（standard library）**：装好语言就自带的、现成的一包工具。
> - **自带电池（batteries included）**：Python 的一句口号，意思是“买遥控器就配好了电池”——装好 Python，常用的工具就已经在了。
> - **鸭子类型（duck typing）**：不看一个东西“叫什么名字”（属于哪个类），只看它“会做什么”：有需要的方法，就能拿来用。
> - **类（class）**：Python 里把数据和操作打成一个包的“图纸”，对象是照着它造出来的东西。
> - **猴子补丁（monkey-patching）**：程序运行时，给现成的类或模块偷偷加上、替换掉某个方法。
> - **元类（metaclass）**：“用来造类的类”，可以控制类是怎样被创建出来的。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。
> - **运行时开销（runtime overhead）**：程序运行时，为了管理内存、检查类型这类事额外花掉的时间和内存。
> - **隐式转换（implicit conversion）**：编译器不声不响地帮你把一种类型的值变成另一种类型。Rust 要求你明写出来。
> - **资源（resource）**：程序用到的内存、文件、套接字这类东西，用完要有人负责收。
> - **套接字（socket）**：一条网络连线的“插口”，程序靠它收发数据。
> - **无畏并发（fearless concurrency）**：Rust 的一句口号：放心写并发程序，编译器会在编译期帮你把数据竞争挡住。
> - **类型系统（type system）**：语言里关于“有哪些类型、它们怎样搭配”的一整套规矩，由编译器来执行。
> - **数据竞争（data race）**：两个线程同时去碰同一块数据，至少有一个在改，又没有先后顺序的保证，结果要看谁先谁后，可能出错。
> - **虚拟机（VM）**：解释器里真正执行代码的那部分。
> - **原生线程（native thread）**：直接用操作系统提供的线程。

```mermaid
graph LR
    subgraph PY["🐍 Python"]
        direction TB
        PY_CODE["你的代码"] --> PY_INTERP["解释器 —— CPython 虚拟机"]
        PY_INTERP --> PY_GC["垃圾回收器 —— 引用计数 + GC"]
        PY_GC --> PY_GIL["GIL —— 没有真正的并行"]
        PY_GIL --> PY_OS["操作系统 / 硬件"]
    end

    PY ~~~ RS
    subgraph RS["🦀 Rust"]
        direction TB
        RS_CODE["你的代码"] --> RS_NONE["没有运行时开销"]
        RS_NONE --> RS_OWN["所有权 —— 编译期，零成本"]
        RS_OWN --> RS_THR["原生线程 —— 真正的并行"]
        RS_THR --> RS_OS["操作系统 / 硬件"]
    end

    style PY_INTERP fill:#fff3e0,color:#000,stroke:#e65100
    style PY_GC fill:#fff3e0,color:#000,stroke:#e65100
    style PY_GIL fill:#ffcdd2,color:#000,stroke:#c62828
    style RS_NONE fill:#c8e6c9,color:#000,stroke:#2e7d32
    style RS_OWN fill:#c8e6c9,color:#000,stroke:#2e7d32
    style RS_THR fill:#c8e6c9,color:#000,stroke:#2e7d32
```

把图翻译成大白话：这张图从上往下，画的是“你的代码”要一层一层经过谁，才轮得到操作系统和硬件。左边是 Python：代码先交给解释器（CPython 虚拟机），往下要经过垃圾回收器（引用计数 + GC），再往下是 GIL——所以做不到真正的并行。右边是 Rust：代码不背运行时开销，靠所有权在编译期把关、零成本，往下直接是原生线程——真正的并行。

***

## 速查表：Rust 对比 Python

下表把前面讲的差别放在一起对照。表里有几个词是第一次出现，先解释一下：

> **📖 名词解释**
> - **动态类型 / 静态类型（dynamic / static typing）**：动态类型是程序运行的时候才检查类型；静态类型是编译的时候就把类型查清楚。
> - **可变 / 不可变（mutable / immutable）**：可变是“建好之后还能改”；不可变是“建好之后不许改”。
> - **控制流（control flow）**：程序按什么顺序往下走。Python 的异常会一下子“跳”到处理它的地方去；Rust 的 `Result` 要你明写下一步怎么走。
> - **`raise` / `try` / `except`**：Python 里抛出异常、捕获异常的写法。
> - **`Result<T, E>`**：Rust 里表示“一次操作要么成功（`Ok`）要么失败（`Err`）”的盒子。
> - **数量级（order of magnitude）**：相差十倍算差一个数量级；快好几个数量级，就是快几十倍、上百倍甚至更多。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **`Send` / `Sync`**：两个 trait。`Send` 表示这样东西可以交给别的线程；`Sync` 表示几个线程可以同时共用它。
> - **依赖（dependency）**：你的程序要用到的、别人写好的库。
> - **构建系统（build system）**：负责把代码变成能运行的程序的那套工具。setuptools、poetry、hatch 是 Python 里常见的几种，Cargo 是 Rust 的那一种。
> - **`pyproject.toml` / `Cargo.toml`**：分别是 Python 项目和 Rust 项目的配置文件，里面写着项目的信息和要哪些依赖。
> - **声明式配置（declarative config）**：你只写“要什么”，剩下的交给工具去办。

| **概念** | **Python** | **Rust** | **关键区别** |
|-------------|-----------|----------|-------------------|
| 类型 | 动态（`duck typing`） | 静态（编译期） | 错误在运行之前就被抓住 |
| 内存 | 垃圾回收（引用计数 + 循环 GC） | 所有权系统 | 零成本，清理的时机确定 |
| None/null | 到处都可能是 `None` | `Option<T>` | 编译期就保证 `None` 的安全 |
| 错误处理 | `raise`/`try`/`except` | `Result<T, E>` | 明明白白，没有藏起来的控制流 |
| 可变性 | 什么都能改 | 默认不可改 | 想改，要主动声明 |
| 速度 | 解释执行（大约慢 10–100 倍） | 编译执行（C/C++ 的速度） | 快好几个数量级 |
| 并发 | GIL 限制线程 | 没有 GIL，靠 `Send`/`Sync` trait | 默认就是真正的并行 |
| 依赖 | `pip install` / `poetry add` | `cargo add` | 自带依赖管理 |
| 构建系统 | setuptools/poetry/hatch | Cargo | 一个统一的工具 |
| 打包 | `pyproject.toml` | `Cargo.toml` | 类似的声明式配置 |
| REPL | `python` 交互式 | 没有 REPL（用测试 / `cargo run`） | 先编译再运行的工作方式 |
| 类型提示 | 可写可不写，没人强制 | 必须有，编译器强制 | 类型不是摆设 |

---

## 练习

<details>
<summary><strong>🏋️ 练习：检查一下你脑子里的模型</strong>（点击展开）</summary>

**挑战**：对下面每一段 Python 代码，猜一猜换成 Rust 会有什么不一样的要求。不用写代码——只要把那条“限制”用话说出来就行。

1. `x = [1, 2, 3]; y = x; x.append(4)` —— 在 Rust 里会发生什么？
2. `data = None; print(data.upper())` —— Rust 是怎么防止这种事的？
3. `import threading; shared = []; threading.Thread(target=shared.append, args=(1,)).start()` —— Rust 会要求你做什么？

<details>
<summary>🔑 参考答案</summary>

1. **所有权转移**（move）：`let y = x;` 会把 `x` 交出去——`x.push(4)` 是编译错误。你得写 `let y = x.clone();`，或者用 `let y = &x;` 来借用。
2. **没有空值**：`data` 不可能是 `None`，除非它的类型是 `Option<String>`。你必须用 `match`，或者用 `.unwrap()` / `if let`——不会再冒出莫名其妙的 `NoneType` 错误。
3. **`Send` 和 `Sync`**：编译器要求把 `shared` 包在 `Arc<Mutex<Vec<i32>>>` 里。忘了加锁 = 编译错误，而不是竞态（race condition）。

**关键要点**：Rust 把原本要到运行时才暴露的失败，挪前成了编译错误。你感觉到的那点“别扭”，其实是编译器在抓住真正的 bug。

> **📖 名词解释**
> - **借用（borrowing，`&`）**：向主人借来用一用：很多人可以同时只读借，但同一时刻只能有一个人可写借。`let y = &x;` 就是只读地借用 `x`。
> - **`.clone()`**：复制出一份新的，自己当它的主人。
> - **`.unwrap()`**：打开 `Option` 盒子：有就把值拿出来，没有程序就直接报错退出。
> - **`if let`**：“如果盒子里有东西，就……”的简写。
> - **空值（null）**：表示“这里没有值”的特殊值，Python 里叫 `None`。
> - **竞态（race condition）**：两件事同时发生，先后顺序说不准，结果可能出错。
> - **`Arc` / `Mutex`**：`Arc` 是几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯；`Mutex` 是一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **`Vec<i32>`**：一个能伸缩的列表（和 Python 的 `list` 对应），里面装的是 `i32`（32 位整数）。

</details>
</details>

***
