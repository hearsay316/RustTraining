## 没有 GIL：真正的并行 {#no-gil-true-parallelism}

> **你将学到什么：** 为什么 GIL 限制了 Python 的并发；Rust 的 `Send`/`Sync` 这两个 trait 怎样在编译期保证线程安全；
> `Arc<Mutex<T>>` 对比 Python 的 `threading.Lock`，通道对比 `queue.Queue`，还有 async/await 有什么区别。
>
> **难度：** 🔴 高级

**GIL**（Global Interpreter Lock，全局解释器锁）是 Python 在做“吃 CPU 的活”时最大的限制。Rust 没有 GIL：线程是真正并行地跑的，而且类型系统会在编译期就把数据竞争拦下来。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **GIL（全局解释器锁）**：Python 解释器（负责读懂并运行 Python 代码的那个程序）里的一把总锁。有了它，不管你开了几个线程，同一时刻都只有一个线程在执行 Python 代码。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。一个程序可以有好几个线程，也就是好几个工人。
> - **吃 CPU 的活（CPU-bound）**：时间主要花在计算上的任务。CPU 是电脑里真正负责计算的零件。
> - **并发 / 并行（concurrency / parallelism）**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **类型系统（type system）**：Rust 给每个值规定的“种类”和规矩，编译器靠检查它们来发现错误。
> - **数据竞争（data race）**：两个线程同时去动同一份数据，其中至少有一个在改，又没排好先后，结果就可能出错。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查；运行时是“真正开火炒菜”——程序正在跑。

先打个比方。

> **💡 生活比喻**
> 把 Python 程序想成一个车间。你可以雇 4 个工人（开 4 个线程），可车间里只有一台干计算用的机器，而且有条规矩：谁拿到那把唯一的钥匙，谁才能开机。4 个工人只能轮流用这台机器，你干的时候我等，我干的时候你等。所以碰上吃 CPU 的活，人多也快不了。
>
> Rust 的车间没有这条规矩：只要电脑有足够多的 CPU 核心，4 个工人就能真正同时干活。
>
> 对应到程序里：工人是线程，机器是 CPU 核心，那把唯一的钥匙就是 GIL。

```mermaid
gantt
    title CPU-bound Work: Python GIL vs Rust Threads
    dateFormat X
    axisFormat %s
    section Python (GIL)
        Thread 1 :a1, 0, 4
        Thread 2 :a2, 4, 8
        Thread 3 :a3, 8, 12
        Thread 4 :a4, 12, 16
    section Rust (no GIL)
        Thread 1 :b1, 0, 4
        Thread 2 :b2, 0, 4
        Thread 3 :b3, 0, 4
        Thread 4 :b4, 0, 4
```

把图翻译成大白话。上面这张图叫**甘特图**（gantt chart），用横条表示每件事从什么时候开始、到什么时候结束。图里的文字是英文，意思是：

- 标题“CPU-bound Work: Python GIL vs Rust Threads”：吃 CPU 的活，Python 的 GIL 对比 Rust 的线程。横轴是时间，单位是秒。
- 上面一组“Python (GIL)”：Thread 1（线程 1）从第 0 秒干到第 4 秒，Thread 2 从第 4 秒干到第 8 秒，Thread 3 从第 8 秒干到第 12 秒，Thread 4 从第 12 秒干到第 16 秒。4 个线程一个接一个排队干，一共用了 16 秒。
- 下面一组“Rust (no GIL)”：Thread 1、Thread 2、Thread 3、Thread 4 都从第 0 秒干到第 4 秒，是同时干的，一共只用了 4 秒。

> **关键洞察**：做吃 CPU 的活时，Python 的线程只能一个接一个地跑（GIL 让它们排成一条队）。Rust 的线程是真正同时跑的：4 个线程，速度大约快 4 倍。
>
> 📌 **学前要求**：读这一章之前，先确认你已经熟悉[第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md)。`Arc`、`Mutex` 和 move 闭包都建立在所有权的概念上。

### Python 的 GIL 问题

```python
# Python — threads don't help for CPU-bound work
import threading
import time

counter = 0

def increment(n):
    global counter
    for _ in range(n):
        counter += 1  # NOT thread-safe! But GIL "protects" simple operations

threads = [threading.Thread(target=increment, args=(1_000_000,)) for _ in range(4)]
start = time.perf_counter()
for t in threads:
    t.start()
for t in threads:
    t.join()
elapsed = time.perf_counter() - start

print(f"Counter: {counter}")    # Might not be 4,000,000!
print(f"Time: {elapsed:.2f}s")  # About the SAME as single-threaded (GIL)

# For true parallelism, Python requires multiprocessing:
from multiprocessing import Pool
with Pool(4) as pool:
    results = pool.map(cpu_work, data)  # Separate processes, pickle overhead
```

这段 Python 代码开了 4 个线程，让每个线程都把同一个全局变量 `counter` 加 1,000,000 次，最后打印出 `counter` 的值和花掉的时间。代码里的英文注释说的是：

- 第一行：在 Python 里，开线程对吃 CPU 的活没有帮助。
- `counter += 1` 的旁边：这样写**不是**线程安全的！只不过是 GIL“保护”了这种简单的操作。
- 两行 `print` 的旁边：结果可能不是 4,000,000！花掉的时间和单个线程差不多（因为有 GIL）。
- 最后三行：想要真正的并行，Python 必须改用 `multiprocessing`（多进程）。每个工人是一个独立的进程，参数要先用 pickle 打包再送过去，这就多出一笔开销。

也就是说，4 个线程一起干，花的时间却和 1 个线程差不多：工人再多，也得轮流用那台机器。

> **📖 名词解释**
> - **`threading.Thread(...)`、`t.start()`、`t.join()`**：叫一个工人来、让他开始干活、站在这儿等他干完。
> - **`time.perf_counter()`**：一个很准的计时器。开始和结束各读一次，相减就是花掉的时间。
> - **进程（process）**：一个正在运行的程序。它有自己的一套内存，和别的进程不共用；一个进程里可以有多个线程。**多进程（`multiprocessing`）**：不开线程，而是另外复制出几个独立的进程去干活。
> - **pickle**：Python 的一种**序列化**工具。序列化就是把东西打包成文字或字节，方便保存和运输；拆包还原叫反序列化。进程之间不共用内存，所以要把参数打包送过去。

### Rust：真正的并行，编译期就保证安全

```rust
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicI64::new(0));

    let handles: Vec<_> = (0..4).map(|_| {
        let counter = Arc::clone(&counter);
        thread::spawn(move || {
            for _ in 0..1_000_000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        })
    }).collect();

    for h in handles {
        h.join().unwrap();
    }

    println!("Counter: {}", counter.load(Ordering::Relaxed)); // 永远是 4,000,000
    // 在所有的 CPU 核心上同时跑 —— 真正的并行，没有 GIL
}
```

Rust 这一版做的是同一件事：4 个线程，每个把计数器加 1,000,000 次。不同的是，每次加 1 都是一个**原子操作**，所以最后的结果永远是 4,000,000；而且 4 个线程是在所有的 CPU 核心上同时跑的，没有 GIL 来添乱。

> **📖 名词解释**
> - **原子操作（atomic operation）**：一步到位、中间不让别的线程插队的操作。`AtomicI64` 就是能这样操作的 64 位整数；`counter.fetch_add(1, Ordering::Relaxed)` 是“原子地加上 1”，`counter.load(Ordering::Relaxed)` 是“读出现在的值”。`Ordering::Relaxed` 是对顺序的要求，这一章后面会简单说一下。
> - **`Arc`**：几个人共用一件东西的收纳盒，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Arc::new(AtomicI64::new(0))` 是造出一个值为 0 的原子整数，放进 `Arc` 里；`Arc::clone(&counter)` 只是多记一个“有人在用”，不复制东西本身。这样 4 个线程拿到的才是同一个计数器。
> - **`thread::spawn(move || { ... })`**：再叫一个工人来，让他自己去干。括号里是一个**闭包**：可以存起来、以后再调用的小函数。`move` 表示让它把用到的变量（这里是 `counter`）一起带走。`spawn` 会交回来一张“工牌”。
> - **`(0..4).map(|_| { ... }).collect()`**：对 0、1、2、3 各做一次后面那个闭包，把交回来的 4 张工牌收进一个 `Vec`。
> - **`h.join().unwrap()`**：站在这儿等这个工人干完。
> - **`1_000_000`**：数字中间的下划线只是为了好读，它就是一百万。

***

## 线程安全：由类型系统来保证 {#thread-safety-type-system-guarantees}

先打个比方。

> **💡 生活比喻**
> 几个工人共用一本登记簿。要是两个人同时在同一页上写，字就会叠在一起，谁写的都看不清。办法是给放登记簿的小屋上一把锁：谁想写，谁先拿钥匙进屋，写完出来再把钥匙还回去。这样同一时刻只有一个人在改登记簿。
>
> 麻烦在于，“进屋之前要先拿钥匙”这条规矩由谁来守。在 Python 里，它只记在程序员的脑子里，忘了也没人提醒。在 Rust 里，是车间的检查员（编译器）在守：不拿钥匙，根本进不了那间屋。
>
> 对应到程序里：登记簿是几个线程共用的数据，小屋和钥匙是锁（`threading.Lock()` 或 `Mutex`）。

### Python：到运行时才报错

```python
# Python — data races caught at runtime (or not at all)
import threading

shared_list = []

def append_items(items):
    for item in items:
        shared_list.append(item)  # "Thread-safe" due to GIL for append
        # But complex operations are NOT safe:
        # if item not in shared_list:
        #     shared_list.append(item)  # RACE CONDITION!

# Using Lock for safety:
lock = threading.Lock()
def safe_append(items):
    for item in items:
        with lock:
            if item not in shared_list:
                shared_list.append(item)
# Forgetting the lock? No compiler warning. Bug discovered in production.
```

这段 Python 代码想说明的是：Python 里的数据竞争，要等到程序运行的时候才被发现——或者根本发现不了。代码里的英文注释说的是：

- `shared_list.append(item)` 的旁边：因为 GIL 的关系，单独一次追加算是“线程安全”的。
- 可是复杂的操作就不安全了。比如“先看 `item` 在不在列表里，不在才追加”：这是两步，两步中间可能被别的线程插队。注释里大写的 RACE CONDITION 就是“竞态”。
- 想要安全，就得用锁：先 `lock = threading.Lock()`，再把这两步放进 `with lock:` 里。`with lock:` 的意思是“拿钥匙进来，出去的时候把钥匙还回去”。
- 最后一行：忘了加锁会怎样？不会有任何编译警告。bug 要等到程序上线以后才被发现。

> **📖 名词解释**
> - **竞态（race condition）**：两件事同时发生，先后顺序说不准，结果可能出错。
> - **线程安全（thread-safe）**：几个线程同时用它，也不会出问题。
> - **生产环境（production）**：正式上线、真实用户正在用的环境。“上线以后才发现”就是说，写代码和测试的时候都没发现，等真实用户用上了才暴露出来。

### Rust：编译时就报错

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // 试着不加保护，就让几个线程共用一个 Vec：
    // let shared = vec![];
    // thread::spawn(move || shared.push(1));
    // ❌ 编译错误：不加保护的话，Vec 就不是 Send/Sync 的

    // 用上 Mutex（Rust 里对应 threading.Lock 的东西）：
    let shared = Arc::new(Mutex::new(Vec::new()));

    let handles: Vec<_> = (0..4).map(|i| {
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            let mut data = shared.lock().unwrap(); // 想访问里面的数据，必须先加锁
            data.push(i);
            // `data` 离开作用域时，锁会自动释放
            // 没有“忘记解锁”这回事 —— RAII 保证了这一点
        })
    }).collect();

    for h in handles {
        h.join().unwrap();
    }

    println!("{:?}", shared.lock().unwrap()); // [0, 1, 2, 3]（顺序可能不一样）
}
```

把最要紧的两点挑出来说：

- 不加锁，就碰不到里面的数据。`shared.lock().unwrap()` 是“拿钥匙进屋”，交回来的 `data` 就是“你正在屋里”的凭证；不经过这一步，就没有办法碰到 `Vec`。注释里被注掉的那三行，是想“不加保护就让几个线程共用一个 `Vec`”，按注释所说，那样会编译报错。
- 你不用写“解锁”。`data` 离开作用域（也就是出了定义它的那对花括号，不能再用了），锁自动解开。注释里说的 RAII 就是这条规矩的名字。

> **📖 名词解释**
> - **作用域（scope）**：一对花括号 `{ }` 里面的范围。出了右花括号，里面定义的变量就不能再用了。
> - **RAII**：Rust 的一条规矩，名字是“资源的获取就是初始化”的英文缩写。意思是：把一份资源（这里是锁）交给一个值看管，这个值一消失，资源就自动收拾好。所以不存在“忘记解锁”这回事。
> - **`Arc::clone(&shared)`、`thread::spawn(move || { ... })`、`h.join().unwrap()`**：和上一段代码里的意思一样：多记一个“有人在用”、再叫一个工人来干活、等他干完。
> - **`println!("{:?}", ...)`**：把一个值按调试格式打印出来，像 `[0, 1, 2, 3]` 这样。4 个线程谁先拿到钥匙说不准，所以它们推进去的 0、1、2、3 顺序可能不一样。

### Send 和 Sync 两个 trait

```rust
// Rust 用两个标记 trait 来强制保证线程安全：

// Send ——“这种类型的值可以转交给另一个线程”
// 大多数类型都是 Send 的。Rc<T> 不是（要跨线程，请改用 Arc<T>）。

// Sync ——“这种类型的值可以让多个线程同时引用”
// 大多数类型都是 Sync 的。Cell<T>/RefCell<T> 不是（请改用 Mutex<T>）。

// 编译器会自动检查这两条：
// thread::spawn(move || { ... })
//   ↑ 闭包带走的东西必须是 Send 的
//   ↑ 共享引用必须是 Sync 的
//   ↑ 不满足 → 编译错误

// Python 没有对应的东西，线程安全的 bug 要等到运行时才被发现。
// Rust 在编译期就把它们拦下来。这就是“无畏并发”（fearless concurrency）。
```

先打个比方。

> **💡 生活比喻**
> 车间里的东西能不能给工人用，要看两件事。第一，**能不能转交**：一把普通的螺丝刀，甲工人用完了整把递给乙工人，没问题。第二，**能不能摆到公共台面上共用**：一本只许翻看的操作手册摊在台子上，几个工人同时翻，没问题；可要是一本谁都会往上涂改的草稿本，几个人同时翻、同时改，看到的就乱了。
>
> 更要紧的是，贴“可转交”“可共用”这两种标签的，不是工人自己，而是车间的检查员（编译器）。东西要交给别的工人之前，他先看标签；没有标签，不放行。
>
> 对应到程序里：工人是线程；“转交”是 `Send`；“摆到公共台面上共用”是 `Sync`；那本会乱的草稿本，就是 `Cell<T>`、`RefCell<T>`，所以它们要锁进 `Mutex` 的房间里才能共用。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **标记 trait（marker trait）**：清单上一项要求都没列，只是给类型贴一个标签：“我属于这一类”。`Send` 和 `Sync` 都是标记 trait。
> - **`Send`**：一张“可以转交”的标签。意思是：这种类型的值，可以放心地交给另一个线程。
> - **`Sync`**：一张“可以共用”的标签。意思是：这种类型的值，可以让多个线程同时拿着它的引用去用。
> - **捕获（capture）**：闭包把它外面用到的变量带在身上。注释里说的“闭包带走的东西”，就是闭包捕获的那些变量。`thread::spawn` 会检查：闭包带走的东西必须是 `Send` 的，它用到的共享引用必须是 `Sync` 的；不满足就编译报错。
> - **`Rc<T>`、`Arc<T>`**：都是“几个人共用一件东西”的收纳盒。`Rc` 记“现在有几人在用”的办法不是线程安全的，所以不能交给别的线程；`Arc` 是线程安全的版本，跨线程要用它。
> - **`Cell<T>`、`RefCell<T>`**：里面的内容可以偷偷改的盒子。几个线程同时改就乱了，所以它们不是 `Sync` 的。想让几个线程共用，要在外面套一层 `Mutex<T>`。
> - **无畏并发（fearless concurrency）**：Rust 社区的一个说法。意思是：编译器替你把线程安全的错误都查过了，你可以放心大胆地写并发程序。

### 并发工具对照表

| Python | Rust | 用途 |
|--------|------|---------|
| `threading.Lock()` | `Mutex<T>` | 互斥 |
| `threading.RLock()` | `Mutex<T>`（不可重入） | 可重入的锁（用法不一样） |
| `threading.RWLock`（Python 里没有） | `RwLock<T>` | 多个读者，或者一个写者 |
| `threading.Event()` | `Condvar` | 条件变量 |
| `queue.Queue()` | `mpsc::channel()` | 线程安全的通道 |
| `multiprocessing.Pool` | `rayon::ThreadPool` | 线程池 |
| `concurrent.futures` | `rayon` / `tokio::spawn` | 按任务并行 |
| `threading.local()` | `thread_local!` | 线程局部存储 |
| 没有对应的东西 | `Atomic*` 类型 | 不用锁的计数器和标志 |

> **📖 名词解释**（上面这张表里的词）
> - **互斥（mutual exclusion）**：一把锁只让一个线程进去，别人都得在外面等。`threading.Lock()` 和 `Mutex<T>` 做的都是这件事。
> - **可重入的锁（reentrant lock）**：同一个线程拿着钥匙的时候，还能再进这间屋一次，不会被自己锁在门外。Python 的 `threading.RLock()` 可以这样；Rust 的 `Mutex<T>` 不行（所以表里写“不可重入”），代码得换个写法。
> - **`RwLock<T>`（读写锁）**：一间分“只看”和“要改”两种进法的房间。只是来看的人可以一起进；要改的人必须单独进。所以是“多个读者，或者一个写者”。Python 的 `threading` 里没有这种锁。
> - **条件变量（condition variable）**：让线程等“某件事发生”的工具：线程可以在这儿等，直到别的线程发信号叫醒它。表里把 Python 的 `threading.Event()` 和 Rust 的 `Condvar` 配成一对。
> - **线程池（thread pool）**：一群事先叫好、等着接活的线程（工人），活来了就分给他们做。
> - **按任务并行（task-based parallelism）**：把活拆成一个个小任务交出去，由背后的工人去跑，你不用自己管每一个线程。
> - **线程局部存储（thread-local storage）**：每个线程自己的一格小柜子，各存各的，互相看不见。
> - **原子类型（`Atomic*`）**：不用上锁就能让多个线程安全读写的数，适合做计数器和标志，省下了拿钥匙、还钥匙的功夫。

### Mutex 中毒

要是一个线程在拿着 `Mutex` 的锁时**崩溃**（panic）了，这把锁就会*中毒*（poisoned）。Python 里没有对应的东西：一个线程要是拿着 `threading.Lock()` 的时候崩了，这把锁就一直卡着。

先打个比方。

> **💡 生活比喻**
> 一个工人拿着钥匙进了那间一次只能进一个人的房间，活干到一半，突然晕倒了。钥匙会被还到钥匙钩上，后面的人不会被关在门外；可是门上亮起了一盏警示灯：“上一个进来的人出了事，里面的东西可能改到了一半。”下一个来拿钥匙的人，看到的是亮着的警示灯，而不是一间完好的屋子。他可以转身走开，也可以说“我知道出过事，还是要进去看看”，然后进去。
>
> 对应到程序里：晕倒是 panic；警示灯就是“中毒”；看到警示灯，是 `lock()` 交回来一个 `Err`；坚持进去看看，是 `into_inner()`。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

let data = Arc::new(Mutex::new(vec![1, 2, 3]));
let data2 = Arc::clone(&data);

let _ = thread::spawn(move || {
    let mut guard = data2.lock().unwrap();
    guard.push(4);
    panic!("oops!");  // 这把锁现在中毒了
}).join();

// 之后再想加锁，拿回来的是 Err（里面装着一个 PoisonError）
match data.lock() {
    Ok(guard) => println!("Data: {guard:?}"),
    Err(poisoned) => {
        println!("Lock was poisoned! Recovering...");
        let guard = poisoned.into_inner();
        println!("Recovered: {guard:?}");  // [1, 2, 3, 4]
    }
}
```

这段代码做了什么：开一个线程，让它拿到锁、往里面推一个 4，然后 `panic!("oops!")` 当场崩溃。它是拿着锁崩的，所以这把锁中毒了。之后再用 `data.lock()`，拿到的不再是 `Ok`，而是 `Err`，里面装着一个 `PoisonError`。代码用 `match` 分两种情况：没中毒，就打印数据；中毒了，就打印一句“锁中毒了！正在恢复……”，再用 `poisoned.into_inner()` 把看守数据的守卫取出来，照样读到数据 `[1, 2, 3, 4]`。4 已经在里面了，因为崩溃发生在它推进去之后。

> **📖 名词解释**
> - **panic（崩溃）**：程序遇到处理不了的错误时的“紧急刹车”，会打印一条报错信息。在这里，只有那个新开的线程崩了，主线程还在接着跑。
> - **`let _ = thread::spawn(...).join();`**：等那个线程结束，但不理会它的结果（它崩了，`join` 交回来的本来就是一个表示失败的 `Err`）。
> - **`match`**：按情况分支。`Ok(guard)` 是没中毒，`Err(poisoned)` 是中毒了，`poisoned` 里装着 `PoisonError`。
> - **守卫（guard）**：`lock()` 成功后交回来的值，相当于“你正在屋里”的凭证。拿着它，就能访问里面的数据；它一消失，钥匙自动还回去。
> - **`into_inner()`**：把 `PoisonError` 里看守数据的那个守卫取出来，意思是“我知道里面可能出过事，还是要进去看”。

### 原子操作的顺序（简单说一下）

原子操作都带一个 `Ordering` 参数，它管的是“内存可见性”要保证到什么程度：

| Ordering | 什么时候用 |
|----------|-------------|
| `Relaxed` | 简单的计数器，先后顺序不要紧 |
| `Acquire`/`Release` | 生产者—消费者：写的人用 `Release`，读的人用 `Acquire` |
| `SeqCst` | 拿不准的时候用它：最严格的顺序，也最直观 |

Python 的 `threading` 模块把这些细节都藏在 GIL 后面，你碰不到。在 Rust 里，要你自己明确地选：先用 `SeqCst`，直到性能分析表明你需要更宽松的，再换。

> **📖 名词解释**
> - **内存可见性（memory visibility）**：一个线程改了内存里的东西，别的线程什么时候能看到这次改动。`Ordering` 规定的就是这方面的保证有多强。
> - **`Relaxed`（宽松）**：只保证这一次操作本身是完整的一步，别的先后顺序一概不管。适合简单的计数器。
> - **`Release` / `Acquire`（释放 / 获取）**：配成一对用。写的人用 `Release`，读的人用 `Acquire`，读的人就能看到写的人在这之前做好的改动。适合生产者—消费者。
> - **`SeqCst`（顺序一致）**：最严格的一种：所有线程看到的先后顺序都一样。也最直观，所以拿不准就用它。
> - **生产者—消费者（producer-consumer）**：一方负责生产（写入）数据，另一方负责消费（读取）数据。
> - **性能分析（profiling）**：测量程序的各个部分各花了多少时间，找出慢在哪里。

***

## async/await 对比 {#asyncawait-comparison}

Python 和 Rust 都有 `async`/`await` 语法，可它们在底下的工作方式很不一样。

先打个比方。

> **💡 生活比喻**
> 餐厅的服务台同时招呼好几个订单。第一份订单送进后厨以后，服务台不会站在后厨门口干等，而是转身去接下一单；哪一份好了，再回去端。这就是异步：发起一件事之后不站在原地干等，等它有结果了再回来处理。
>
> 可要是有一单让服务台的人当场算一道很难的数学题（吃 CPU 的活），他就被钉在那张桌子前，别的订单谁也顾不上了。
>
> 对应到程序里：服务台是**事件循环**（event loop），它在各个任务之间来回切换、推进它们；订单是任务；被钉在桌子前，就是“堵住了事件循环”。

### Python 的 async/await

```python
# Python — asyncio for concurrent I/O
import asyncio
import aiohttp

async def fetch_url(session, url):
    async with session.get(url) as resp:
        return await resp.text()

async def main():
    urls = ["https://example.com", "https://httpbin.org/get"]

    async with aiohttp.ClientSession() as session:
        tasks = [fetch_url(session, url) for url in urls]
        results = await asyncio.gather(*tasks)

    for url, result in zip(urls, results):
        print(f"{url}: {len(result)} bytes")

asyncio.run(main())

# Python async is single-threaded (still GIL)!
# It only helps with I/O-bound work (waiting for network/disk).
# CPU-bound work in async still blocks the event loop.
```

这段 Python 代码用 asyncio 同时去取两个网址：每个网址准备一个任务，用 `asyncio.gather` 等它们全部完成，再打印每个网址取回了多少字节。末尾三行英文注释的意思是：

- Python 的 async 是单线程的（GIL 还在）！
- 它只对“等输入输出的活”有帮助，也就是等网络、等硬盘这类事。
- 吃 CPU 的活放进 async 里，照样会堵住事件循环。

> **📖 名词解释**
> - **I/O（输入 / 输出）**：读写外面来的数据，比如读写网络、读写硬盘。**等输入输出的活（I/O-bound）**：时间主要花在“等”上的任务。
> - **asyncio**：Python 自带的异步工具包。`asyncio.run(main())` 就是让它开始转事件循环、运行 `main()`。
> - **aiohttp**：Python 里用来异步访问网页的库。`session.get(url)` 是向一个网址发出请求，`resp.text()` 是取回网页的文字。
> - **`await`**：等一件事有结果。`async def` 定义的是一个异步函数；调用它不会马上把事情做完，而是交回一件“待办的事”，要用 `await` 去等它完成。

### Rust 的 async/await

```rust
// Rust —— 用 tokio 做并发的 I/O（还能用上 CPU 并行！）
use reqwest;
use tokio;
use futures::future::join_all;  // 记得把 `futures` 加进 Cargo.toml

async fn fetch_url(url: &str) -> Result<String, reqwest::Error> {
    reqwest::get(url).await?.text().await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let urls = vec!["https://example.com", "https://httpbin.org/get"];

    let tasks: Vec<_> = urls.iter()
        .map(|url| tokio::spawn(fetch_url(url)))  // 没有 GIL 的限制
        .collect();                                 // 可以用上所有的 CPU 核心

    let results = futures::future::join_all(tasks).await;

    for (url, result) in urls.iter().zip(results) {
        match result {
            Ok(Ok(body)) => println!("{url}: {} bytes", body.len()),
            Ok(Err(e)) => println!("{url}: error {e}"),
            Err(e) => println!("{url}: task failed {e}"),
        }
    }

    Ok(())
}
```

Rust 这一版用 tokio 做同样的事，而且用 `tokio::spawn` 把每个网址交给一个单独的任务。注释里特意点出：这里没有 GIL 的限制，可以用上所有的 CPU 核心。

> **📖 名词解释**
> - **运行时（runtime）**：负责催单的服务台，不停地推动异步任务往前走。Python 的 asyncio 是自带的；Rust 的 tokio 不是自带的，是一个外部 crate。`#[tokio::main]` 这个标记的意思是“把这个 `main` 函数交给 tokio 来运行”。
> - **crate**：一个“包”（一整个程序或一个库）。`reqwest`、`tokio`、`futures` 都是 crate 的名字。
> - **`reqwest`**：Rust 里用来访问网页的库。`reqwest::get(url).await?.text().await` 是“发出请求，等它完成；再取回文字，等它完成”。中间的 `?` 的意思是：要是出错了，就把错误交回去，不往下走了。
> - **`tokio::spawn(...)`**：把一个任务交给 tokio，让它自己去跑，不用站在原地等。
> - **`futures::future::join_all(tasks).await`**：等这一批任务全部完成，把结果收在一起。
> - **`Result<(), Box<dyn std::error::Error>>`**：`main` 的结果：要么成功（什么都不带，就是 `()`），要么交回一个错误。`Box<dyn std::error::Error>` 的意思是“随便哪一种错误都装得下”。
> - **两层 `Ok` 和 `Err`**：外层说明任务本身顺不顺利，里层说明取网页这件事成没成功。所以有三种情况：都成功，就打印取回了多少字节；取网页出错，就打印错误；任务本身失败，也打印错误。

### 关键区别

| 方面 | Python 的 asyncio | Rust 的 tokio |
|--------|---------------|------------|
| GIL | 仍然起作用 | 没有 GIL |
| CPU 并行 | ❌ 单线程 | ✅ 多线程 |
| 运行时 | 内置（asyncio） | 外部 crate（tokio） |
| 生态 | aiohttp、asyncpg 等 | reqwest、sqlx 等 |
| 性能 | 做 I/O 很好 | 做 I/O 和 CPU 都很出色 |
| 错误处理 | 异常 | `Result<T, E>` |
| 取消任务 | `task.cancel()` | 把 future 丢掉 |
| 函数“颜色”问题 | 同步和异步之间有一道分界 | 同样的问题也存在 |

> **📖 名词解释**（上面这张表里的词）
> - **生态**：围绕一个工具长出来的那一堆配套的库。表里列的 aiohttp 和 reqwest 是访问网页用的库，asyncpg 和 sqlx 是连数据库用的库。
> - **异常（exception）**：Python 报错的办法：出错时“抛出”一个异常，而不是交回一个值。Rust 用 `Result<T, E>`：一次操作的成功（`Ok`）或失败（`Err`）。
> - **取消任务**：Python 里调用 `task.cancel()` 来取消一个任务。Rust 里没有专门的取消函数：future 不再被需要、被丢掉（drop）的时候，它就停了。**Future** 是取餐小票：一张代表“将来才会有结果的事”的票。
> - **函数“颜色”问题（color problem）**：同步函数和异步函数像两种不同的颜色，不能随便混着调用——普通函数没法直接调用 async 函数。Python 和 Rust 都有这个问题。

### 用 rayon 轻松做到并行

```python
# Python — multiprocessing for CPU parallelism
from multiprocessing import Pool

def process_item(item):
    return heavy_computation(item)

with Pool(8) as pool:
    results = pool.map(process_item, items)
```

Python 这边用的是 `multiprocessing`：开 8 个进程来做 CPU 并行。Rust 这边有更省事的办法：

```rust
// Rust —— 用 rayon 毫不费力地做 CPU 并行（只改一行！）
use rayon::prelude::*;

// 顺序执行：
let results: Vec<_> = items.iter().map(|item| heavy_computation(item)).collect();

// 并行（把 .iter() 改成 .par_iter() —— 就这么简单！）：
let results: Vec<_> = items.par_iter().map(|item| heavy_computation(item)).collect();

// 不用 pickle，没有进程的开销，也不用序列化。
// rayon 会自动把活分给各个 CPU 核心。
```

先打个比方。

> **💡 生活比喻**
> 迭代器是一条传送带，每次吐出一个元素。平时是一个工人站在传送带旁边，来一件处理一件。`par_iter()` 好比多叫了几个工人一起站在旁边，来一件就分给空着的那一个，谁空谁接。活还是那些活，只是分给几个人同时干了。
>
> 对应到程序里：传送带是 `items`，工人是线程，“处理一件”是 `heavy_computation`；多叫几个工人，就是 rayon 自动把活分到各个 CPU 核心上。

用 rayon 的好处，就是注释里说的那三条：不用 pickle，没有进程的开销，也不用序列化。和顺序执行的写法比起来，只改了一个地方：把 `.iter()` 换成 `.par_iter()`。

---

## 💼 案例：并行处理图像的流水线

有一个做数据科学的团队，每天夜里都要处理 50,000 张卫星图像。他们的 Python 流水线用的是 `multiprocessing.Pool`：

```python
# Python — multiprocessing for CPU-bound image work
import multiprocessing
from PIL import Image
import numpy as np

def process_image(path: str) -> dict:
    img = np.array(Image.open(path))
    # CPU-intensive: histogram equalization, edge detection, classification
    histogram = np.histogram(img, bins=256)[0]
    edges = detect_edges(img)       # ~200ms per image
    label = classify(edges)          # ~100ms per image
    return {"path": path, "label": label, "edge_count": len(edges)}

# Problem: each subprocess copies the full Python interpreter
# Memory: 50MB per worker × 16 workers = 800MB overhead
# Startup: 2-3 seconds to fork and pickle arguments
with multiprocessing.Pool(16) as pool:
    results = pool.map(process_image, image_paths)  # ~4.5 hours for 50k images
```

这段 Python 代码让一个由 16 个进程组成的进程池分头处理图像，每处理完一张，就交回这张图的路径、标签和边缘的数量。代码里的英文注释说的是：

- 这些活很吃 CPU：直方图均衡化、边缘检测、分类。这是三种处理图像的计算步骤。
- 每张图找出边缘大约要 200 毫秒，分类大约要 100 毫秒。
- 问题来了：每个子进程都要复制一整份 Python 解释器。
- 内存：每个干活的进程 50MB，16 个进程，光开销就是 800MB。
- 启动：要花 2-3 秒来 fork（复制出子进程），再用 pickle 把参数打包。
- 5 万张图，大约要 4.5 小时。

**让人头疼的地方**：fork（复制出子进程）带来 800MB 的内存开销；参数和结果都要用 pickle 序列化；有 GIL 在，没法用线程；错误处理是一团黑（工人进程里出的异常很难调试）。

```rust
use rayon::prelude::*;
use image::GenericImageView;

struct ImageResult {
    path: String,
    label: String,
    edge_count: usize,
}

fn process_image(path: &str) -> Result<ImageResult, image::ImageError> {
    let img = image::open(path)?;
    // 这几个函数要看你的应用具体做什么（请按你的用途自己实现）
    let histogram = compute_histogram(&img);       // ~50ms（没有 numpy 的开销）
    let edges = detect_edges(&img);                // ~40ms（用 SIMD 优化过）
    let label = classify(&edges);                  // ~20ms
    Ok(ImageResult {
        path: path.to_string(),
        label,
        edge_count: edges.len(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths: Vec<String> = load_image_paths()?;

    // rayon 会自动用上所有的 CPU 核心 —— 不用 fork，不用 pickle，也没有 GIL
    let results: Vec<ImageResult> = paths
        .par_iter()                                // 并行迭代器
        .filter_map(|p| process_image(p).ok())     // 出错的那一张就跳过，不影响别的
        .collect();                                // 并行地收集起来

    println!("Processed {} images", results.len());
    Ok(())
}
// 50k 张图像大约 ~35 分钟（Python 里是 4.5 小时）
// 内存：总共 ~50MB（线程共用内存，不用 fork）
```

这段 Rust 代码用 rayon 把图像的路径分给各个线程去处理，出错的图像直接跳过，最后打印处理了多少张。注释里的数字是：直方图大约 50 毫秒（没有 numpy 的开销），边缘大约 40 毫秒（用 SIMD 优化过），分类大约 20 毫秒；5 万张图大约 35 分钟（Python 里是 4.5 小时）；内存总共大约 50MB，因为线程是共用内存的，不用 fork。

> **📖 名词解释**
> - **numpy**：Python 里做数值计算的库，处理图像时常用。
> - **SIMD**：一种让 CPU 一条指令同时处理好几个数的办法，算得更快。
> - **`.par_iter()`、`.filter_map(...).ok()`、`.collect()`**：并行地一个一个取路径；每取一个就试着处理，出错的返回 `Err`，`.ok()` 把它变成“没有”（跳过），成功的留下；最后把成功的收进一个 `Vec`。

**结果**：
| 指标 | Python（multiprocessing） | Rust（rayon） |
|--------|------------------------|--------------|
| 时间（50k 张图像） | ~4.5 小时 | ~35 分钟 |
| 内存开销 | 800MB（16 个工人进程） | ~50MB（共用） |
| 错误处理 | 难懂的 pickle 错误 | 每一步都是 `Result<T, E>` |
| 启动开销 | 2–3 秒（fork + pickle） | 没有（用的是线程） |

> **关键一课**：做吃 CPU 的并行任务时，Rust 的线程加 rayon 能取代 Python 的 `multiprocessing`，而且序列化开销为零、内存共用、安全由编译期来保证。

---

## 练习

<details>
<summary><strong>🏋️ 练习：线程安全的计数器</strong>（点击展开）</summary>

**挑战**：在 Python 里，你可能会用 `threading.Lock` 来保护一个共享的计数器。请把它改写成 Rust：开出 10 个线程，每个线程都给同一个共享的计数器加 1000 次 1。最后打印出计数器的值（应该是 10000）。请用 `Arc<Mutex<u64>>`。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0u64));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut num = counter.lock().unwrap();
                *num += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", *counter.lock().unwrap());
}
```

**关键要点**：`Arc<Mutex<T>>` 是 Rust 里对应 Python 的 `lock = threading.Lock()` 加一个共享变量的东西。可是你要是漏了 `Arc` 或者 `Mutex`，Rust *根本编译不过*。Python 则会痛痛快快地跑一个有竞态的程序，一声不响地给你错的答案。

> **📖 名词解释**（参考答案里的写法）
> - **`Arc::new(Mutex::new(0u64))`**：造一个值为 0 的 64 位无符号整数（`0u64`），锁进 `Mutex` 的房间里，再放进 `Arc` 的收纳盒，好让 10 个线程共用。
> - **`let mut num = counter.lock().unwrap();` 和 `*num += 1;`**：拿钥匙进屋，拿到凭证 `num`；`*num` 是凭证背后看守的那个数，把它加 1。加完一轮，`num` 就出了作用域，钥匙自动还回去，下一个线程才能进来。
> - **`handles.push(thread::spawn(...))`、`handle.join().unwrap()`**：每开一个线程，就把交回来的工牌收起来；最后挨个等这 10 个工人干完。

</details>
</details>

***
