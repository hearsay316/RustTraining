## 并发

> **你将学到什么：** Rust 的线程和 JavaScript 的事件循环、Web Worker 有什么不同；怎样用 `thread::spawn` 开一个线程并拿回它的结果；怎样用 `Arc` 和 `Mutex` 让几个线程共用一个值；怎样用通道（channel）传消息；`Send` 和 `Sync` 是什么意思。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **并发 / 并行（concurrency / parallelism）**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。几个线程可以同时干活，而且看的是同一块内存。
> - **主线程（main thread）**：跑你写的那份代码的线程。JavaScript 只给你这一个线程。
> - **事件循环（event loop）**：JavaScript 的调度员。你的代码排成一队，它一件一件地拿出来执行，同一时刻永远只有一件在做。
> - **Worker（在浏览器里叫 Web Worker）**：浏览器或 Node 里在后台另起一个线程干活的小程序。它和主线程之间只能靠发消息交流，发过去的数据是复制的一份。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。`|| { … }` 这种写法就是闭包。
> - **`move` 闭包**：把外面用到的变量正式转给闭包，让闭包自己拥有它们。
> - **数据竞争（data race）**：两个线程同一时刻碰同一块内存，至少一个在写，中间又没有排队——结果谁都说不准。
> - **线程安全（thread-safe）**：几个线程同时用它，也不会出乱子。
> - **`Mutex<T>`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **`Arc<T>`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。线程安全版的 `Rc`。
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **`thread::spawn`**：再叫一个工人来，让他自己去干。它开一个新线程，把一段代码交给这个线程。
> - **`Send` / `Sync`**：两个用来标记“线程安全”的 trait（能力清单，第 10 章讲过）。`Send` 说“这个类型的值可以交给别的线程”；`Sync` 说“几个线程可以同时共用它”。

JavaScript 给你一个线程跑你的代码，其余的都藏在事件循环后面。Rust 给你的，是操作系统直接提供的线程，然后做了一件很少有主流语言做的事：如果程序里两个线程有可能同时弄坏同一个值，它就拒绝编译。

先打个比方。

> **💡 生活比喻**
> JavaScript 像一个工人加一个待办清单。所有任务都写在清单上，工人一件一件地做；做到要“等”的事（等网络回数据、等计时器到点），就在旁边做个记号，先去做下一件。所以工人的手里永远只有一件事，绝不会乱。
>
> Rust（以及大多数语言）像可以雇好几个工人，同时干活。好处是快，坏处是：两个工人同时往同一张表格里写，表格就乱了。Rust 的办法是派一个特别较真的监工（编译器）：开工之前先检查每个人的计划，只要有哪怕一点可能同时写同一格，就不让开工。
>
> 对应到程序里：工人是一个线程，JavaScript 只有一个工人，Rust 可以雇好几个；待办清单上的一件件事是任务（点击处理、计时器、Promise），把事情一件一件交给工人的调度员是事件循环。一个工人在几件事之间来回切换，是并发；几个工人真正同时干，是并行。那张谁都能写的表格，是几个线程共用的内存（同一个值），两个人同时写同一格就是数据竞争；较真的监工是编译器，“开工之前”就是编译期（第 1 章说过：做饭前先看菜谱，这时程序还没跑）。

### JavaScript 的做法：一个线程，很多任务

你的脚本做的每一件事——点击处理（有人点了页面上某个东西时要跑的代码）、计时器、Promise（“以后才会有结果”的凭证）——都在一个线程上跑，一次一件。你的两段代码从来不会在同一时刻运行，所以不可能出现“我改到一半，你插进来改”的情况。真正的并行来自 Worker：它们在另外的线程里运行，只能靠发消息和主线程交流。消息里的数据是复制的一份，所以两边从来不共用内存。

```js
// JavaScript —— Worker 在另一个线程里干活，收到的是数据的副本
// main.js
const worker = new Worker("worker.js");
worker.postMessage([1, 2, 3, 4]);
worker.onmessage = (event) => console.log(event.data);     // 10

// worker.js
onmessage = (event) => {
  postMessage(event.data.reduce((sum, n) => sum + n, 0));
};
```

上面这段 JavaScript 代码做的事：它分成两个文件。`main.js` 建了一个 Worker，用 `postMessage` 把数组 `[1, 2, 3, 4]` 发给它，并且约定：收到回信时，把回信的内容打印出来。`worker.js` 是 Worker 里的代码：收到消息后，用 `reduce`（把数组里的数一个一个累加起来）求出总和，再 `postMessage` 发回去。所以最后打印的是 `10`。

### Rust 的做法：真正的线程

Rust 程序可以自己开一个线程。线程是同时运行的：机器的 CPU（计算机里负责计算的部件，第 1 章说过）有几个核（CPU 里可以独立干活的部分），它们就真的分别跑在几个核上；而且它们看到的是同一块内存。

```rust
// Rust —— 开一个线程，并等它结束
use std::thread;

fn main() {
    let handle = thread::spawn(|| {
        println!("hello from the new thread");
    });
    println!("hello from the main thread");
    handle.join().unwrap();      // 在这里等，直到那个线程干完
}
```

上面这段 Rust 代码做的事：`thread::spawn` 收下一个闭包（`|| { … }` 这一小段代码），把它放到一个新线程里去跑，同时交回一个 `JoinHandle`。这类“拿着它才能对某个东西下指令”的值叫句柄（handle）：拿着这个句柄，你才能等那个线程结束、向它要结果。`handle.join()` 的意思是“等那个线程结束”，有点像 Promise 的 `await`，最后交还闭包返回的值。把程序多跑几次，两句话的先后顺序可能会变——这就是并行运行的样子。

### `move` 闭包：把数据交给线程

新线程有可能在启动它的那个函数都返回了以后还在跑。所以它不能借用一个局部变量——等线程去用的时候，那个变量可能已经没了。

```rust
// Rust —— 线程必须拥有它用到的东西
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    // let handle = thread::spawn(|| println!("{:?}", numbers));
    // ❌ error[E0373]: closure may outlive the current function, but it borrows `numbers`（闭包可能比当前函数活得久，它却借用了 `numbers`）
    let handle = thread::spawn(move || println!("{:?}", numbers));   // 这个线程现在拥有这个 Vec
    handle.join().unwrap();
    // println!("{:?}", numbers);     // ❌ error[E0382]: use of moved value: `numbers`（用了已经被移走的值 `numbers`）
}
```

`move` 把 `numbers` 的所有权转进了闭包。什么都没有复制；主线程只是把这个值交出去，之后自己就不能再碰它。这就是为什么在 Rust 里把数据交给线程是安全的，又不用像 `postMessage` 那样复制一份。

如果你确实想让线程借用一个局部变量，就明确说“所有线程都必须在函数继续往下之前结束”，用 `thread::scope`：

```rust
// Rust —— 在一个作用域（scope，也就是一对花括号包住的范围）里，线程可以借用局部变量
use std::thread;

fn main() {
    let numbers = vec![1, 2, 3];
    thread::scope(|scope| {
        scope.spawn(|| println!("borrowed: {numbers:?}"));
    });                              // scope 会先等它开的线程都结束，自己才返回
    println!("{numbers:?}");         // borrowed: [1, 2, 3]，然后是 [1, 2, 3]
}
```

`thread::scope` 保证里面开的线程在 `scope` 结束之前全部结束，所以借用局部变量是安全的——到了 `println!` 那一行，线程已经不在了。

### 拿回结果

线程算出来的东西，通过它的 `JoinHandle` 交回来。

```rust
// Rust —— 十个线程，十个结果
use std::thread;

fn main() {
    let handles: Vec<_> = (1..=10)
        .map(|n| thread::spawn(move || n * n))
        .collect();
    let mut total = 0;
    for handle in handles {
        total += handle.join().unwrap();
    }
    println!("{total}");        // 385
}
```

每个线程算一个数的平方。`join()` 返回的是一个 `Result`：如果那个线程中途 panic（崩溃，第 9 章讲过）了，它就是 `Err`，所以出了问题你会知道，而不是悄悄少了一个结果。十个平方加起来是 385。

***

## 在几个线程之间共用一个值

现在到了最有意思的情况：几个线程改同一个值。

### `Arc` 和 `Mutex`

如果你想像第 7.1 章那样，拿 `Rc<RefCell<i32>>` 给几个线程共用，编译器会拦住你：`` `Rc<RefCell<i32>>` cannot be sent between threads safely``（`Rc<RefCell<i32>>` 不能安全地在线程之间传递）。`Rc` 和 `RefCell` 是给一个线程用的，不是线程安全的。它们在线程安全这件事上的对应物是 `Arc` 和 `Mutex`，套路一模一样：

```rust
// Rust —— 十个线程给同一个计数器加一
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);      // 同一个计数器又多了一个主人
        handles.push(thread::spawn(move || {
            let mut value = counter.lock().unwrap();   // 等着拿钥匙
            *value += 1;
        }));                                            // `value` 在这里被丢弃：锁被放开
    }

    for handle in handles {
        handle.join().unwrap();
    }
    let result = *counter.lock().unwrap();
    println!("Result: {result}");       // Result: 10
}
```

上面这段 Rust 代码做的事：把数字 0 放进一间一次只能进一个人的房间（`Mutex::new(0)`），再把它变成十个线程共用的东西（`Arc::new(…)`）。然后开十个线程，每个线程用 `Arc::clone` 多拿一个主人的身份，进房间把数字加一。十个线程都结束以后，主线程再进房间读一次：`10`。

> **💡 生活比喻**
> `Mutex` 是一间一次只能进一个人的房间，里面放着那个值。想改值的人先在门口拿钥匙（`lock()`），进去改，出来的时候把钥匙放回去。钥匙只有一把，所以任何时刻最多只有一个人在里面，绝不会两个人同时改。
>
> 对应到程序里：房间是 `Mutex<i32>`；拿钥匙、进门是 `counter.lock()`；拿在手里的那把钥匙，是它返回的守卫（guard）`value`，它还在，就说明你还在里面；“出来放回钥匙”是守卫被丢弃。

**互斥锁**（mutex，mutual exclusion）就是围着一个值的一把锁。`counter.lock()` 等到锁空出来（上一个人出来了），返回一个用起来像 `&mut i32` 的守卫。同一时刻只有一个线程能拿着守卫，所以同一时刻只有一个线程能改这个数。守卫活到它所在的那对花括号结束为止，被丢弃的那一刻锁就放开了——没有一个需要你去记着调用的 `unlock()`，所以也不可能忘记解锁。

`lock()` 返回 `Result`，是因为有**中毒**（poisoning）这回事：如果一个线程拿着锁的时候 panic 了，里面的值可能改到一半，之后每一次 `lock()` 都会返回 `Err`，告诉你“这把锁中毒了”。示例里的 `unwrap()` 等于说“中毒了？那我也 panic”，这在示例里可以接受；在真正的程序里，你得决定是恢复还是重启。

### 通道：改成传消息

另一种合作的办法是根本不共用：把值从一个线程通过通道发给另一个线程，就像 `postMessage` 那样。

```rust
// Rust —— 一条从生产者线程通到主线程的通道
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        for i in 1..=3 {
            tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(100));
        }
    });                                          // `tx` 在这里被丢弃：不会再有消息了

    for received in rx {
        println!("got {received}");              // got 1、got 2、got 3 —— 每 0.1 秒一个
    }
}
```

上面这段 Rust 代码做的事：`mpsc::channel()` 造出一条通道，返回两头——`tx` 是发送端，`rx` 是接收端。一个新线程把 1、2、3 依次送进去，每送一个歇 0.1 秒；主线程用 `for` 循环从接收端一个一个拿出来打印。对应到快递传送带的比喻：传送带是通道；把包裹放上去是 `tx.send(…)`；站在另一头把包裹一个个取下来，是 `for received in rx` 这个循环。

`mpsc` 的全称是 multiple producer, single consumer，多个生产者、一个消费者：任何数量的线程都能往通道里发（把 `tx` 复制一份就多一个发送端；复制的是发送端，不是要发的数据），只有一个循环在收。有两个性质让通道不用锁也安全：

- 送进通道的值被**移动**给了接收方。发送方之后不能再用它，所以同一时刻还是只有一个主人。
- 对 `rx` 的 `for` 循环会在所有发送端都被丢弃之后自己结束：传送带那一头再没有人放包裹了，这一头把剩下的取完，就不用再等了。

每个线程都需要同一个值的时候，用 `Arc<Mutex<T>>` 共用；工作只朝一个方向流动的时候，用通道。

***

## `Send` 和 `Sync`

编译器怎么知道 `Arc` 可以带进线程，`Rc` 就不行？靠两个标记 trait。trait 就是能力清单（第 10 章讲过）；标记 trait 是其中特殊的一种，清单上没有方法，只是打了个“标记”：

- **`Send`**：这个类型的值可以搬到另一个线程去。
- **`Sync`**：这个类型的值可以通过引用在几个线程之间共用（几个线程可以同时拿着它的 `&T`）。

这两个 trait 不用你自己实现。编译器根据一个类型的组成部分替你判断：一个结构体的所有字段都是 `Send`，它自己就是 `Send`。`Rc` 两个都不是，因为它的计数从两个线程同时改不安全。`RefCell` 是 `Send` 但不是 `Sync`，因为它的借用规则是按线程各查各的。`Arc<T>` 两个都是，前提是 `T` 也是。`thread::spawn` 只是要求闭包和它用到的东西满足 `Send + 'static`——`'static` 是第 7.2 章讲过的约束，意思是“里面没有借来的、寿命更短的东西”，也就是前面说的“线程必须拥有它用到的东西”；你在 `Rc` 那里看到的就是这个要求没达到。

一次**数据竞争**，是指两个线程同一时刻碰到同一块内存，至少有一个在写，中间又没有任何排队措施。安全的 Rust（也就是不写 `unsafe` 的普通代码）在编译时就把它排除了：从几个线程去碰共用内存，唯一的路都要经过 `Mutex`、原子类型（改它的时候自带“排队”，几个线程同时读写也不会乱的简单值）或者其他让访问排队的工具。

### 开多少个线程？

每个线程都要预留自己的栈（放局部变量的一块内存），操作系统在线程之间切换也要花功夫，所以“一个请求开一个线程”（比如网站每收到一次访问，就开一个线程去接待）撑不起特别多的小任务。少数几个长时间运行的活儿，用普通线程正合适。成千上万个又小、大部分时间在等的任务，用异步（async，第 13.1 章）：发起一件事之后不站在原地干等，等它有结果了再回来处理。对一大批数据做同样的计算，用 `rayon` 这样的线程池 crate 来管。线程池（thread pool）是一群随时待命、可以同时干活的工人；crate 是 Rust 的“包”，就相当于 npm 的包。`thread::available_parallelism()` 会告诉你系统实际能同时跑几个线程。

### 速查表

| JavaScript | Rust |
|---|---|
| 让代码并行运行 | Web Worker、`worker_threads` | `thread::spawn` |
| 等结果回来 | `onmessage`、Promise | `handle.join()` |
| 把数据交给线程 | 结构化克隆（浏览器复制数据的办法），复制一份 | `move`——所有权移动过去，不复制 |
| 共用一个会变的值 | `SharedArrayBuffer`——全靠自己小心 | `Arc<Mutex<T>>`，由编译器把关 |
| 发消息 | `postMessage` / `onmessage` | `mpsc::channel` |
| 让线程借用局部变量 | — | `thread::scope` |

> 📌 **另请参阅：** [第 7.1 章 — 共享的值：Rc、RefCell 和 Arc](ch07-1-shared-values-smart-pointers.md) 解释了 `Arc`，以及 `Rc` 为什么存在；[第 7.2 章 — 深入探究：生命周期](ch07-2-lifetimes-deep-dive.md) 解释了 `spawn` 要求的 `'static` 约束；[第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) 讲的是成千上万个等着结果的任务。

---

## 练习

<details>
<summary><strong>🏋️ 练习：两个线程求和</strong>（点击展开）</summary>

**挑战**：把一列数字分成两半，每一半在自己的线程里求和。

1. 写 `fn sum_in_parallel(numbers: Vec<i32>) -> i32`。
2. 把向量分成两半，一半交给一个线程，让每个线程算自己那一半的和。
3. 等两个线程都结束，返回总和。`sum_in_parallel((1..=100).collect())` 必须打印 `5050`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 每个线程拥有自己的一半
use std::thread;

fn sum_in_parallel(numbers: Vec<i32>) -> i32 {
    let mid = numbers.len() / 2;
    let (left, right) = numbers.split_at(mid);
    let left = left.to_vec();                  // 各复制一份自己拥有的，一个线程一份
    let right = right.to_vec();
    let handle_left = thread::spawn(move || left.iter().sum::<i32>());
    let handle_right = thread::spawn(move || right.iter().sum::<i32>());
    handle_left.join().unwrap() + handle_right.join().unwrap()
}

fn main() {
    let numbers = (1..=100).collect();
    println!("{}", sum_in_parallel(numbers));    // 5050
}
```

**关键要点**：线程不能借用这两半，所以每一半都用 `to_vec()` 变成一个自己拥有的向量（`Vec`，第 5 章讲过的可以增减的数组），再由一个线程用 `move` 拿走。结果通过 `join()` 交回来。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：两个生产者</strong>（点击展开）</summary>

**挑战**：开两个线程，往同一条通道里发消息。

1. 创建一条通道，原来的发送端留在 `main` 里。把它复制两份，一份交给一个线程。
2. 每个线程发三条消息，比如 `left 1`、`left 2`、`left 3` 和 `right 1`、……
3. 在主线程里，把每条消息都打印出来，直到两个发送端都没了。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 多个生产者，一个消费者
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let left_tx = tx.clone();
    let right_tx = tx.clone();

    thread::spawn(move || {
        for i in 1..=3 {
            left_tx.send(format!("left {i}")).unwrap();
        }
    });
    thread::spawn(move || {
        for i in 1..=3 {
            right_tx.send(format!("right {i}")).unwrap();
        }
    });
    drop(tx);                       // 主线程放弃自己手里的发送端

    for message in rx {
        println!("{message}");      // 六行，left 和 right 的先后不固定
    }
}
```

**关键要点**：`tx.clone()` 做出了第二个生产者。循环要等最后一个发送端被丢弃才结束，所以主线程必须用 `drop(tx)` 把自己手里的发送端也丢弃——否则程序会一直等下去。

</details>
</details>

***
