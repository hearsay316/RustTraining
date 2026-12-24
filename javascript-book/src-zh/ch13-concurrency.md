## 并发

> **你将学到什么：** Rust 的线程和 JavaScript 的事件循环、Web Worker 有什么不同；怎样用 `thread::spawn` 开一个线程并拿回它的结果；怎样用 `Arc` 和 `Mutex` 让几个线程共用一个值；怎样用通道（channel）传消息；`Send` 和 `Sync` 是什么意思。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **并发 / 并行（concurrency / parallelism）**：并发是一个工人在几件事之间来回切换，看起来像同时做；并行是几个工人真正同时干。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。几个线程可以同时干活，而且看的是同一块内存。
> - **主线程（main thread）**：跑你写的那份代码的线程。JavaScript 默认只有这一个线程，想再要一个，得用下面说的 Worker。
> - **事件循环（event loop）**：JavaScript 的调度员。你的代码排成一队，它一件一件地拿出来执行，同一时刻永远只有一件在做。
> - **Worker（在浏览器里叫 Web Worker）**：浏览器或 Node 里在后台另起一个线程干活的小程序。它和主线程之间只能靠发消息交流，发过去的数据默认是复制的一份。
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

你的脚本做的每一件事——点击处理（有人点了页面上某个东西时要跑的代码）、计时器、Promise（“以后才会有结果”的凭证）——都在一个线程上跑，一次一件。你的两段代码从来不会在同一时刻运行，所以不可能出现“我改到一半，你插进来改”的情况。真正的并行来自 Worker：它们在另外的线程里运行，只能靠发消息和主线程交流。消息里的数据默认是复制的一份，所以两边并不共用内存。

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

Rust 程序可以自己开一个线程。线程是同时运行的：机器的 CPU（计算机里负责计算的部件，第 1 章说过）有几个核（CPU 里可以独立干活的部分），它们就可以真的分别跑在几个核上；而且它们看到的是同一块内存。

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
    // ❌ error[E0373]: closure may outlive the current function, but it borrows `numbers`, which is owned by the current function（闭包可能比当前函数活得久，它却借用了属于当前函数的 `numbers`）
    let handle = thread::spawn(move || println!("{:?}", numbers));   // 这个线程现在拥有这个 Vec
    handle.join().unwrap();
    // println!("{:?}", numbers);     // ❌ error[E0382]: borrow of moved value: `numbers`（打印要借它，可它已经被移走了）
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

### scope 里的线程也能改局部变量

上面的例子只让线程“看一眼”借来的变量。让它改也行：借出去的时候写成 `&mut`（可变引用，第 7 章讲过）。编译器照样检查借用的规则：同一段数据，同一时刻只能借给一个线程去改。

> **💡 生活比喻**
> 你有一本练习册，想请两个同学各帮你写一半答案。练习册还是你的，只是借出去一会儿。较真的监工提了一个条件：前一半借给甲，后一半借给乙，两半不许重叠；两个人都写完还回来之前，你自己一个字也不能动。
>
> 对应到程序里：练习册是主线程的数组 `numbers`；两个同学是 `scope` 里开的两个线程；把练习册切成不重叠的两半是 `split_at_mut(4)`；“借出去写”是 `&mut`；监工等两个人都还回来，才把练习册交还给你，这就是 `thread::scope` 结束时先等所有线程结束。

```rust
// Rust —— 在 scope 里，两个线程分头改同一个数组的两半，什么都没复制
use std::thread;

fn double_all(slot: &mut [i32]) {
    for value in slot.iter_mut() {
        *value *= 2;
    }
}

fn main() {
    let mut numbers = [1, 2, 3, 4, 5, 6, 7, 8];
    let (first_half, second_half) = numbers.split_at_mut(4);   // 切成互不重叠的两段，分别借出去改
    thread::scope(|scope| {
        scope.spawn(|| double_all(first_half));
        scope.spawn(|| double_all(second_half));
        // scope.spawn(|| double_all(&mut numbers));   // ❌ error[E0499]: cannot borrow `numbers` as mutable more than once at a time
    });                                                        // 两个线程都结束了，借用也到此为止
    println!("{numbers:?}");                                   // [2, 4, 6, 8, 10, 12, 14, 16]
}
```

上面这段 Rust 代码做的事：`[1, 2, 3, 4, 5, 6, 7, 8]` 是 8 个数组成的数组。`split_at_mut(4)` 从下标 4 处把它切成前后两段，交回两个可变引用。两个线程各拿一段，用 `double_all` 把自己那一段里的每个数乘 2：`iter_mut()` 是第 12 章讲过的“一个一个借出来改”，`*value *= 2` 是“把引用背后的那个数乘 2”。`thread::scope` 结束时两个线程都已经干完，所以打印出来的是翻倍以后的数组。

被注释掉的那一行，是想再开一个线程把整个数组借去改。不行：`first_half` 和 `second_half` 这两个可变引用还活着，下面要交给线程用，编译器不肯再借出第三个。编译器报的是 `E0499`，就是第 7 章那条“同一时刻只能有一个人可写借”的规则。这正是编译器排除数据竞争的办法：一段数据在同一时刻只交给一个线程去改。

和 `move` 相比，这种写法不用把数据交给线程，一次都不用复制，干完以后数据还在主线程手里。代价是主线程得停在 `scope` 的结尾，等所有线程都结束。JavaScript 里没有对应的写法：主线程的普通变量没法借给 Worker 用，想给 Worker 一般是复制一份发过去。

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

### 线程出了错：怎样汇总结果

上面的线程每次都算对了。真正的活儿却会出错：线程可能算出一个“失败”，也可能半路崩溃。主线程怎样才能两样都知道？先看 JavaScript 里常见的约定。

```js
// JavaScript —— 每个 Worker 在回信里写明“成功”还是“失败”
// main.js
for (const n of [9, -4, 16]) {
  const worker = new Worker("worker.js");
  worker.onmessage = (event) => {
    const result = event.data;          // { ok: true, value: … } 或 { ok: false, error: … }
    if (result.ok) {
      console.log(`${n} 的平方根是 ${result.value}`);
    } else {
      console.log(`${n} 算不了：${result.error}`);
    }
  };
  worker.postMessage(n);
}

// worker.js
onmessage = (event) => {
  const n = event.data;
  if (n < 0) {
    postMessage({ ok: false, error: "负数没有平方根" });
  } else {
    postMessage({ ok: true, value: Math.sqrt(n) });
  }
};
```

上面这段 JavaScript 代码做的事：`for (const n of [9, -4, 16])` 的意思是“从列表里依次取出 9、-4、16，每取一个就做一轮花括号里的事”。每一轮开一个新的 Worker，把数 `n` 发给它，再约定收到回信时打印什么。

回信是一个对象（object，把几个值打包在一起的东西）。`worker.js` 里写着规矩：`n` 是负数，就回一封 `ok` 为 `false` 的信，`error` 里存着原因；不然就用 `Math.sqrt(n)` 求平方根，回一封 `ok` 为 `true` 的信，`value` 里存着答案。主线程收到回信先看 `ok`：是 `true`，就打印 `result.value`；是 `false`，就打印 `result.error`。反引号里的 `${n}` 是模板字符串（第 2 章讲过），会被换成 `n` 的值。所以最后会打印三行：`9 的平方根是 3`、`-4 算不了：负数没有平方根`、`16 的平方根是 4`。三个 Worker 谁先算完说不准，这三行的先后顺序每次可能不同。

注意，没有任何东西强迫你检查 `ok`。忘了写 `if (result.ok)` 的代码照常运行，等到读 `result.value` 时才发现它是 `undefined`（这里没有值）。

Rust 里对应的东西你已经见过：`Result`（第 9 章）。让闭包返回一个 `Result`，`join()` 会把它原样交回来。

```rust
// Rust —— 线程交回的是 Result，主线程把成功和失败分开收好
use std::thread;

fn square_root(n: f64) -> Result<f64, String> {
    if n < 0.0 {
        Err(format!("负数 {n} 没有平方根"))
    } else {
        Ok(n.sqrt())
    }
}

fn main() {
    let numbers = [9.0, -4.0, 16.0];
    let handles: Vec<_> = numbers
        .iter()
        .map(|&n| thread::spawn(move || square_root(n)))
        .collect();

    let mut roots = Vec::new();
    let mut errors = Vec::new();
    for handle in handles {
        match handle.join().expect("线程崩溃了") {
            Ok(root) => roots.push(root),
            Err(message) => errors.push(message),
        }
    }
    println!("{roots:?}");       // [3.0, 4.0]
    println!("{errors:?}");      // ["负数 -4 没有平方根"]
}
```

上面这段 Rust 代码做的事：`square_root` 遇到负数就返回 `Err`，里面是一句说明；别的数返回 `Ok`，里面是平方根。三个线程各算一个数，主线程按开线程的顺序逐个 `join()`，用 `match` 把成功和失败分开，收进两个 `Vec`。所以打印的是 `[3.0, 4.0]` 和 `["负数 -4 没有平方根"]`。

两个细节值得留意。第一，漏写了 `Err` 那个分支，`match` 就不穷尽，编译器会拦住你（第 6.1 章讲过）；JavaScript 里没人替你做这个检查。第二，线程谁先算完并不固定，但 `handles` 是按开线程的顺序排的，逐个 `join()` 得到的结果也就按这个顺序排好，不会乱。

> **💡 生活比喻**
> 你请几个同学分头去问老师同一道题的不同部分。每个回来的人都要交一张条子：要么写着答案，要么写着“没问到，因为……”。还有一个同学半路摔了一跤，根本没回来。这你不用猜：点名的时候就能发现。
>
> 对应到程序里：同学是线程；写着答案或“没问到”的条子，是闭包返回的 `Result`；“点名”是 `join()`，它自己交回来的也是一个 `Result`；“没回来”是线程崩溃，这时 `join()` 交回的是 `Err`。

回到代码：`join()` 交回来的，是 `Result` 套着 `Result`。外面一层回答“这个线程崩溃了没有”，里面一层回答“它算出来的结果对不对”。`match` 前面的 `.expect("线程崩溃了")` 先拆开了外面那一层。那线程真的崩溃了会怎样？

```rust
// Rust —— 一个线程崩溃了，join() 会告诉你；别的线程和主线程照常运行
use std::thread;

fn main() {
    let careful = thread::spawn(|| 6 * 7);
    let clumsy = thread::spawn(|| {
        panic!("这条流水线出了事故");        // 这个线程在这里停下
    });

    println!("小心的线程算出 {}", careful.join().expect("它不会崩溃"));   // 小心的线程算出 42
    println!("冒失的线程崩溃了吗？{}", clumsy.join().is_err());           // 冒失的线程崩溃了吗？true
}
```

第 9 章说过 panic 会结束程序。更准确地说：结束的只是发生 panic 的那个线程。在主线程里 panic，整个程序就停了；在 `thread::spawn` 开的线程里 panic，别的线程照常运行，出错的消息通过 `join()` 传回来。

上面这段 Rust 代码做的事：`clumsy` 这个线程一启动就 `panic!`，所以它的 `join()` 交回 `Err`，`is_err()`（第 1 章见过，问的是“它是一个 `Err` 吗”）打印出 `true`；`careful` 这个线程不受影响，照常算出 `42`。运行时你还会在屏幕上看到一段以 `thread '<unnamed>'` 开头、写着 `panicked` 的文字：那是 Rust 替崩溃的线程报告的情况，不是又出了新的错。

浏览器里的 JavaScript 也一样：Worker 里的代码直接 `throw` 又没人接住时，主线程不会跟着停下，只是这个 Worker 对象上会触发一个 `error` 事件。事先写 `worker.onerror = (event) => …`，就能接住它。在 Node 里，这个 `error` 事件必须有人接：没给 Worker 写处理函数，主线程就会跟着崩溃。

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

**互斥锁**（mutex，mutual exclusion）就是围着一个值的一把锁。`counter.lock()` 等到锁空出来（上一个人出来了），返回一个用起来像 `&mut i32` 的守卫。同一时刻只有一个线程能拿着守卫，所以同一时刻只有一个线程能改这个数。守卫被丢弃的那一刻，锁就放开了。存进变量的守卫（像这里的 `value`）会一直活到它所在的那对花括号结束；没存进变量的，这条语句一做完就被丢弃。没有一个需要你去记着调用的 `unlock()`，所以也不可能忘记解锁。

`lock()` 返回 `Result`，是因为有**中毒**（poisoning）这回事：如果一个线程拿着锁的时候 panic 了，里面的值可能改到一半，之后每一次 `lock()` 都会返回 `Err`，告诉你“这把锁中毒了”。示例里的 `unwrap()` 等于说“中毒了？那我也 panic”，这在示例里可以接受；在真正的程序里，你得决定是恢复还是重启。

### JavaScript 里怎样共用一个会变的数

上面刚讲了一个计数器，十个线程一起加一。JavaScript 里想做同一件事，靠的是 `SharedArrayBuffer`：一块几个线程都能直接读写的内存。速查表里那一行“`SharedArrayBuffer`——全靠自己小心”，说的就是它。

> **📖 名词解释**（这一节的词）
> - **共享内存（shared memory）**：几个线程都能直接读写的同一块内存，不用发消息，也不复制。
> - **`SharedArrayBuffer`**：JavaScript 里的一块共享内存。发给 Worker 的不是副本，两边看的是同一块。
> - **`Int32Array`**：把一块内存当成“一排装整数的格子”来看的办法。
> - **原子操作（atomic operation）**：一步到位、中间插不进别人的操作，比如“给这个格子加一”。JavaScript 里做原子操作的工具叫 `Atomics`；Rust 里能这样操作的值叫原子类型。

> **💡 生活比喻**
> 教室墙上挂着一个计分牌，谁都可以去改。要是“加一分”得分两步做——先看一眼现在是 15，再把它改成 16——两个人同时看一眼，都看到 15，都改成 16，就白白少记了一分。换一个带旋钮的计数器：咔哒转一下就加一，转的这一下中间插不进别人，谁都不会记漏。
>
> 对应到程序里：墙上的计分牌是 `SharedArrayBuffer` 里的那个格子；“先看一眼、再改”是 `counter[0] += 1`；带旋钮的计数器是原子操作，JavaScript 里是 `Atomics.add(…)`，Rust 里是 `fetch_add(…)`。

```js
// JavaScript —— 十个 Worker 给同一个计数器加一：要自己用 Atomics 保证不互相覆盖
// main.js
const shared = new SharedArrayBuffer(4);          // 一块 4 个字节的共享内存
const counter = new Int32Array(shared);           // 把它当成一个装整数的格子来看
let finished = 0;
for (let i = 0; i < 10; i++) {
  const worker = new Worker("worker.js");
  worker.onmessage = () => {
    finished += 1;                                // 回信都由主线程一件一件处理，这里不会乱
    if (finished === 10) {
      console.log(Atomics.load(counter, 0));      // 10 —— 十个 Worker 都加过了
    }
  };
  worker.postMessage(shared);                     // 发过去的是同一块内存，不是副本
}

// worker.js
onmessage = (event) => {
  const counter = new Int32Array(event.data);
  // counter[0] += 1;                            // ❌ 换成这一行就不安全：它是“读出来、加一、写回去”三步
  Atomics.add(counter, 0, 1);                     // “加一”一步完成，中间插不进别人
  postMessage("done");
};
```

上面这段 JavaScript 代码做的事：`new SharedArrayBuffer(4)` 要了一块 4 个字节的共享内存，`new Int32Array(shared)` 把它当成一个装整数的格子来看，这个格子就是 `counter[0]`。接下来的 `for` 循环重复十次：每重复一次开一个 Worker，把这块内存发给它。发过去的是同一块内存，不是副本。

`worker.js` 里，每个 Worker 用 `Atomics.add(counter, 0, 1)` 给 0 号格子加一，再回一句 `done`。主线程收到一句 `done`，就让 `finished` 加一，记下已经回来几个；凑够十个，才用 `Atomics.load(counter, 0)` 读出格子里的数，所以打印 `10`。注释掉的那一行是没有“旋钮”的写法：用它代替 `Atomics.add`，十个 Worker 同时去改，两个 Worker 可能读到同一个旧数字、写回同一个新数字，结果可能是 9，甚至更小。不过这种碰撞要刚好撞上才会发生：只加十次的话，你自己运行几次，很可能每次都打印 10，要多运行很多次才碰得到一次。

这里的 `finished += 1` 不用担心：处理回信的代码都在主线程上，一次只跑一件。在浏览器里，页面还要满足一些安全条件（跨源隔离，cross-origin isolation）才允许使用 `SharedArrayBuffer`。

Rust 里也能这样共用一个数，而且不用全靠自己小心：编译器只让你用能安全地跨线程读写的东西去碰它。

```rust
// Rust —— 一个数字要几个线程一起加：用原子类型，不用拿钥匙
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));      // usize：用来数数的一种整数
    let handles: Vec<_> = (0..10)
        .map(|_| {
            let counter = Arc::clone(&counter);
            thread::spawn(move || {
                counter.fetch_add(1, Ordering::Relaxed);   // “加一”一步完成，中间插不进别人
            })
        })
        .collect();

    for handle in handles {
        handle.join().unwrap();
    }
    println!("{}", counter.load(Ordering::Relaxed));   // 10
}
```

上面这段 Rust 代码做的事：`AtomicUsize` 是一个“带旋钮的计数器”，里面装着一个 `usize`（用来数数的整数）。它被放进 `Arc`，十个线程各调用一次 `fetch_add(1, …)`，也就是“咔哒转一下”。全部结束以后，主线程用 `load(…)` 读出现在的值，是 `10`。`Ordering::Relaxed` 是这次操作的保证范围：只保证这一下加一不和别人撞车，不额外保证别的读写谁先谁后。这里要的正是这一点，所以够用；别的取值是什么意思，用到时再去查 `std::sync::atomic` 的文档。

什么时候用它，什么时候用 `Mutex`？要改的只是一个简单的数，或者一次只需要一步操作，原子类型就够了，还省了拿钥匙、还钥匙这道手续。要做好几步、中间不许别人插手，比如“先看余额够不够，再扣钱”，就得进 `Mutex` 的房间。

### 拿着钥匙的时候，别去等别人

编译器能保证同一时刻只有一个人拿着钥匙。它管不到的是另一件事：拿着钥匙的人停下来等别人，而被等的那个人正在等钥匙。

> **📖 名词解释**（这一节的词）
> - **死锁（deadlock）**：两个（或更多）线程你等我、我等你，谁也等不到。程序就一直卡在那里，不报错，也不结束。

> **💡 生活比喻**
> 你攥着房间里唯一的那把钥匙，站在走廊里，等工人从房间里出来。可工人根本没进过房间：他就站在你旁边，等你把钥匙给他。你们俩谁也不动，谁也走不了。
>
> 对应到程序里：攥着钥匙的是主线程手里的守卫 `key`；等工人出来是 `handle.join()`；等钥匙的工人，是卡在 `lock()` 上的那个线程。

下面这段代码能编译，但一运行就会永远卡住。所以它只是一个让你读的例子，标了 `rust,ignore`，不会被运行。别把它拷出去跑。

```rust,ignore
// Rust —— ❌ 这段程序能编译，但会永远卡住
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let key = counter.lock().unwrap();            // 主线程：先拿了钥匙，一直攥着

    let worker_counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *worker_counter.lock().unwrap() += 1;     // 工人：在门口等钥匙，永远等不到
    });
    handle.join().unwrap();                       // 主线程：攥着钥匙等工人干完，永远等不到
    println!("{}", key);                          // 永远到不了这一行
}
```

错在哪里：守卫 `key` 一直活到 `main` 的结尾，钥匙始终在主线程手里；主线程却又停下来等工人，而工人卡在 `lock()` 上等钥匙。两边都在等对方先动。

规矩只有一条：手里有钥匙的时候，不要去等别人，也不要去调用可能自己 `lock()` 的代码。想不卡住，有两种办法。一是像前面计数器的例子那样，先 `join()`，等所有线程都结束了再进房间。二是把要拿着钥匙做的那几行放进一对自己的花括号，守卫一到右花括号就被丢弃，钥匙也就还回去了。还有，同一个人也不能进两次：手里已经有钥匙了还去 `lock()`，这第二次 `lock()` 就等不到结果了，线程会卡住，或者 panic。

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

### 大块数据：复制一份，还是交出原件

这一章开头说过，Worker 收到的数据是“复制的一份”。那是默认情况。可要是数据很大，比如一段几分钟的录音，每发一次就复制一次，很浪费。JavaScript 为此准备了**移交**：把原件送过去，自己不再留。

> **📖 名词解释**（这一节的词）
> - **`ArrayBuffer`**：JavaScript 里一块原始的内存，只有大小，没有别的结构。
> - **可转移对象（transferable object）**：可以移交、不必复制的东西，比如 `ArrayBuffer`。
> - **`byteLength`**：`ArrayBuffer` 身上的一个数，写着这块内存有多少个字节。

```js
// JavaScript —— postMessage 默认复制一份；写进“移交清单”的就是原件
// main.js
const buffer = new ArrayBuffer(1024);          // 一块 1024 字节的空内存
console.log(buffer.byteLength);                // 1024 —— byteLength：这块内存有几个字节

const worker = new Worker("worker.js");
worker.postMessage(buffer);                    // 默认：复制一份发过去，主线程自己的还在
console.log(buffer.byteLength);                // 1024

worker.postMessage(buffer, [buffer]);          // 第二个参数 [buffer] 是“移交清单”：把原件送过去
console.log(buffer.byteLength);                // 0 —— 原件不归主线程了，手里只剩一个空壳
```

上面这段 JavaScript 代码做的事：`new ArrayBuffer(1024)` 要了一块 1024 个字节的空内存，交给变量 `buffer`（字节是计量数据大小的单位，第 3 章讲过）。第一次 `postMessage(buffer)` 没有第二个参数，所以是复制一份发出去，主线程的 `buffer` 还是有 1024 个字节。

第二次多写了一个 `[buffer]`，意思是“把 `buffer` 本身移交过去”。发完以后，主线程手里的 `buffer` 剩下一个空壳，`byteLength` 变成了 `0`。

Rust 的通道送走的就是原件，不用写清单：

```rust
// Rust —— 通道送走的就是原件：不复制，送走以后发送的一方就不能再用它
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();

    let data = vec![7u8; 1024];                    // 1024 个字节，每个都是 7
    println!("发送的一方：{} 个字节", data.len());   // 发送的一方：1024 个字节

    let handle = thread::spawn(move || {
        let received: Vec<u8> = rx.recv().unwrap();   // recv：取下一个包裹，没有就站着等
        println!("接收的一方：{} 个字节", received.len());   // 接收的一方：1024 个字节
    });
    tx.send(data).unwrap();                        // 所有权跟着包裹一起走了，没有复制
    // println!("{}", data.len());                 // ❌ error[E0382]: borrow of moved value: `data`
    handle.join().unwrap();
}
```

上面这段 Rust 代码做的事：主线程建了一条通道，把接收端 `rx` 交给一个新线程，自己留着发送端 `tx`。方向和前面的例子相反：主线程送，新线程收。`rx.recv()` 是“取下一个包裹”。它和 `for received in rx` 不同：只取一个；传送带上有就拿，没有就站着等，等到所有发送端都被丢弃了还没等到，才返回 `Err`。`vec![7u8; 1024]` 是 1024 个字节组成的 `Vec`，每个都是 7。主线程用 `tx.send(data)` 把它送进通道以后，`data` 就不归主线程了，再想打印 `data.len()` 就报 `E0382`。

两边做的是同一件事：不复制，把原件交给对方，自己从此不能再用。区别在于，JavaScript 里你得记得写移交清单，忘了就悄悄多复制一次；Rust 里默认就是移交，想留一份副本，得像第 7 章那样明明白白地写 `data.clone()`。整数这样会自动复制的 `Copy` 类型是例外（第 7 章讲过）：它们本来就小，交出去时顺手复印一份，发送的一方手里还有自己那份。

***

## `Send` 和 `Sync`

编译器怎么知道 `Arc` 可以带进线程，`Rc` 就不行？靠两个标记 trait。trait 就是能力清单（第 10 章讲过）；标记 trait 是其中特殊的一种，清单上没有方法，只是打了个“标记”：

- **`Send`**：这个类型的值可以移动到另一个线程去。
- **`Sync`**：这个类型的值可以通过引用在几个线程之间共用（几个线程可以同时拿着它的 `&T`）。

这两个 trait 不用你自己实现。编译器根据一个类型的组成部分替你判断：一个结构体的所有字段都是 `Send`，它自己就是 `Send`。`Rc` 两个都不是，因为它的计数从两个线程同时改不安全。`RefCell` 是 `Send` 但不是 `Sync`，因为它的借用规则是按线程各查各的。`Arc<T>` 两个都是，前提是 `T` 也是。`thread::spawn` 只是要求闭包和它用到的东西满足 `Send + 'static`——`'static` 是第 7.2 章讲过的约束，意思是“里面没有借来的、寿命更短的东西”，也就是前面说的“线程必须拥有它用到的东西”；你在 `Rc` 那里看到的就是 `Send` 这一半没达到。

一次**数据竞争**，是指两个线程同一时刻碰到同一块内存，至少有一个在写，中间又没有任何排队措施。安全的 Rust（也就是不写 `unsafe` 的普通代码）在编译时就把它排除了：从几个线程去碰共用内存，唯一的路都要经过 `Mutex`、原子类型（改它的时候自带“排队”，几个线程同时读写也不会乱的简单值）或者其他让访问排队的工具。

### 开多少个线程？

每个线程都要预留自己的栈（放局部变量的一块内存），操作系统在线程之间切换也要花功夫，所以“一个请求开一个线程”（比如网站每收到一次访问，就开一个线程去接待）撑不起特别多的小任务。少数几个长时间运行的活儿，用普通线程正合适。成千上万个又小、大部分时间在等的任务，用异步（async，第 13.1 章）：发起一件事之后不站在原地干等，等它有结果了再回来处理。对一大批数据做同样的计算，用 `rayon` 这样的线程池 crate 来管。线程池（thread pool）是一群随时待命、可以同时干活的工人；crate 是 Rust 的“包”，就相当于 npm 的包。`thread::available_parallelism()` 会告诉你系统实际能同时跑几个线程。

### 常见错误

这一章最容易撞上的两种报错，都出在“几个线程改同一个值”上。

**错误一：只套了 `Arc`，忘了 `Mutex`。**

```rust,ignore
// Rust —— ❌ 这段代码编译不过：只套了 Arc，忘了 Mutex
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(0);
    let counter_for_worker = Arc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker += 1;
    });
    handle.join().unwrap();
    println!("{counter}");
}
```

```text
error[E0594]: cannot assign to data in an `Arc`
  --> src/main.rs:10:9
   |
10 |         *counter_for_worker += 1;
   |         ^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign
   |
   = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i32>`
```

只看箭头：它指着 `*counter_for_worker += 1` 这一行，标题说“不能给 `Arc` 里的数据赋值”。下面的 `help` 那一行告诉了你原因：想通过 `*` 去改一个值，需要 `DerefMut` 这张能力清单，可 `Arc<i32>` 没有它。

为什么错：`Arc` 只做一件事——让几个线程同时拿着同一个值。它不负责谁能改这个值，更不负责排队。要是这种写法能编译，开两个线程同时加一，就成了数据竞争。怎样改：在里面再套一层 `Mutex`，改之前先 `lock()`。

```rust
// Rust —— ✅ 换成 Arc<Mutex<i32>>：Arc 管“大家共用”，Mutex 管“排队改”
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let counter_for_worker = Arc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker.lock().unwrap() += 1;      // 先拿钥匙，再加一；这条语句做完，钥匙就放回去了
    });
    handle.join().unwrap();
    println!("{}", counter.lock().unwrap());           // 1
}
```

**错误二：把 `Rc` 交给了线程。**

前面说过，拿 `Rc<RefCell<i32>>` 给几个线程共用，编译器会拦住你。下面是它当时说的话。

```rust,ignore
// Rust —— ❌ 这段代码编译不过：把 Rc 交给了线程
use std::cell::RefCell;
use std::rc::Rc;
use std::thread;

fn main() {
    let counter = Rc::new(RefCell::new(0));
    let counter_for_worker = Rc::clone(&counter);

    let handle = thread::spawn(move || {
        *counter_for_worker.borrow_mut() += 1;
    });
    handle.join().unwrap();
    println!("{}", counter.borrow());
}
```

```text
error[E0277]: `Rc<RefCell<i32>>` cannot be sent between threads safely
   --> src/main.rs:10:32
    |
 10 |       let handle = thread::spawn(move || {
    |                    ------------- ^------
    |                    |             |
    |  __________________|_____________within this `{closure@src/main.rs:10:32: 10:39}`
    | |                  |
    | |                  required by a bound introduced by this call
 11 | |         *counter_for_worker.borrow_mut() += 1;
 12 | |     });
    | |_____^ `Rc<RefCell<i32>>` cannot be sent between threads safely
    |
    = help: within `{closure@src/main.rs:10:32: 10:39}`, the trait `Send` is not implemented for `Rc<RefCell<i32>>`
note: required because `counter_for_worker` is used within this closure
   --> src/main.rs:11:10
    |
 11 |         *counter_for_worker.borrow_mut() += 1;
    |          ^^^^^^^^^^^^^^^^^^
note: required by a bound in `spawn`
   --> …/lib/rustlib/src/rust/library/std/src/thread/functions.rs:128:8
    |
125 | pub fn spawn<F, T>(f: F) -> JoinHandle<T>
...
128 |     F: Send + 'static,
    |        ^^^^ required by this bound in `spawn`
```

只看箭头：箭头指着 `thread::spawn` 这一行，标题已经说明了原因——`` `Rc<RefCell<i32>>` cannot be sent between threads safely``（`Rc<RefCell<i32>>` 不能安全地在线程之间传递）。`help` 那一行是同一个意思：`Rc<RefCell<i32>>` 没有实现 `Send` 这张清单。最后一段 `note` 指向的是 Rust 标准库自己的源文件，路径每台电脑都不一样，这里省略了开头；它是在提醒你，`spawn` 要求交给它的闭包满足 `Send + 'static`。

为什么错：`Rc` 数“现在有几人在用”的那个数字，几个线程同时去改就可能少算一次，所以编译器不许它离开原来的线程。怎样改：换成线程安全的那一对，也就是上面那段改好的代码——`Rc::clone` 换成 `Arc::clone`，`borrow_mut()` 换成 `lock()`。

### 深入一点：锁中毒了怎么办

前面留了一个尾巴：线程拿着钥匙的时候 panic，锁就“中毒”，之后每一次 `lock()` 都返回 `Err`。示例里的 `unwrap()` 等于说“中毒了？那我也 panic”。可真正的程序往往不能跟着崩溃，那该怎么办？

> **💡 生活比喻**
> 一间一次只能进一个人的房间，里面放着一本账本。有人进去记账，记到一半突然晕倒，被送去了医院，没人知道他记到了哪一行。从那以后，门上多了一块牌子：“里面出过事故”。每个后来的人都要做选择：看到牌子扭头就走，自己的活儿也不干了；或者确认过账本没坏，进去接着记，走的时候顺手把牌子摘掉。
>
> 对应到程序里：账本是 `Mutex` 里面的值；晕倒的人是拿着守卫时 panic 的线程；牌子是“中毒”这个标记；扭头就走是 `lock().unwrap()`；接着记账是 `into_inner()`，它把钥匙从错误里取出来；摘掉牌子是 `clear_poison()`。

先弄清 `Err` 里装的是什么。`lock()` 出错时交回的 `Err` 里不是一句错误信息，而是一个 `PoisonError`，它手里还攥着那把钥匙。调用它的 `into_inner()`，就把钥匙取了回来，得到一个普普通通的守卫。

```rust
// Rust —— 一个线程拿着钥匙崩溃了，主线程不跟着崩溃，而是把值取出来
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let ledger = Arc::new(Mutex::new(vec![10, 20]));
    let for_worker = Arc::clone(&ledger);

    let handle = thread::spawn(move || {
        let mut page = for_worker.lock().unwrap();
        page.push(30);                    // 这个工人刚记了一笔……
        panic!("工人干到一半崩溃了");      // ……钥匙还在手里，这把锁被标成“中毒”
    });
    println!("那个工人崩溃了吗？{}", handle.join().is_err());       // 那个工人崩溃了吗？true
    println!("中毒了吗？{}", ledger.is_poisoned());                 // 中毒了吗？true

    let page = ledger.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("{:?}", *page);              // [10, 20, 30]
    ledger.clear_poison();                // 确认过值没问题：把“中毒”的牌子摘掉
    println!("中毒了吗？{}", ledger.is_poisoned());                 // 中毒了吗？false
}
```

上面这段 Rust 代码做的事：一个工人进房间，往账本 `ledger` 里写了一个数，然后拿着钥匙 panic 了。钥匙跟着守卫一起被放开，可锁被标成了“中毒”。主线程用 `is_poisoned()` 确认了这件事，然后用 `lock().unwrap_or_else(…)` 进房间：没中毒，就用正常拿到的守卫；中毒了，就从错误里用 `into_inner()` 把钥匙取出来。账本原样读了出来，是 `[10, 20, 30]`。最后 `clear_poison()` 把牌子摘掉，`is_poisoned()` 变回了 `false`。运行时屏幕上同样会多出那个崩溃工人的 panic 消息。

进房间之前要先问一句：值还能信吗？中毒只说明“有人改到一半出了事”，并没有说值一定坏了。这个例子里，`push(30)` 是一笔完整的修改，写完以后才崩溃，所以账本没问题。可要是崩溃发生在“从甲的账户扣钱、再给乙的账户加钱”这两步中间，值就是坏的：钱扣了，却没加进去。这时候不该 `into_inner()`，应该丢弃这个值，重新来过。

所以面对一把中毒的锁，你有三种选择：

- 跟着崩溃：`lock().unwrap()`。示例和小程序里可以接受；这个值坏了就没法往下做的时候，也只能这样。
- 恢复：`lock().unwrap_or_else(|poisoned| poisoned.into_inner())`，确认过值没坏再接着用，用完记得 `clear_poison()`。
- 重新来过：不碰里面的值，把这次工作整个作废，从头再做一遍。

拿不准值有没有坏的时候，最后一种最稳妥。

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
2. 把列表分成两半，一半交给一个线程，让每个线程算自己那一半的和。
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

**关键要点**：`thread::spawn` 开的线程不能借用这两半，所以每一半都用 `to_vec()` 变成一个自己拥有的 `Vec`（第 5 章讲过的可以随时增减的列表），再由一个线程用 `move` 拿走。结果通过 `join()` 交回来。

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

<details>
<summary><strong>🏋️ 练习：用通道做一条流水线</strong>（点击展开）</summary>

**挑战**：主线程把一列数交给一个工人线程翻倍，再把成品收回来。两边只靠通道传消息，不共用任何值。

1. 写 `fn double_all(numbers: Vec<i32>) -> Vec<i32>`。
2. 建两条通道：一条派活儿，一条送成品。工人线程用 `for number in job_rx` 收活儿，每收一个数就乘 2，用另一条通道发回去。
3. 主线程把数一个一个送进派活儿的那条通道，然后丢弃自己的发送端；再用 `for result in result_rx` 把成品收齐，按收到的顺序返回。`double_all((1..=5).collect())` 必须打印 `[2, 4, 6, 8, 10]`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 一条传送带派活儿，另一条把成品送回来
use std::sync::mpsc;
use std::thread;

fn double_all(numbers: Vec<i32>) -> Vec<i32> {
    let (job_tx, job_rx) = mpsc::channel();          // 派活儿的通道
    let (result_tx, result_rx) = mpsc::channel();    // 送成品的通道

    thread::spawn(move || {
        for number in job_rx {                       // 活儿一件一件地来，没有就等
            result_tx.send(number * 2).unwrap();
        }
    });                        // 工人结束：它手里的 result_tx 被丢弃，不会再有成品了

    for number in numbers {
        job_tx.send(number).unwrap();
    }
    drop(job_tx);              // 活儿派完了：丢弃发送端，工人的 for 循环才会结束

    let mut doubled = Vec::new();
    for result in result_rx {  // 工人结束以后，这个循环自己停下
        doubled.push(result);
    }
    doubled
}

fn main() {
    let numbers = (1..=5).collect();
    println!("{:?}", double_all(numbers));     // [2, 4, 6, 8, 10]
}
```

**关键要点**：两条通道各只有一个发送端，所以成品送来的顺序，就是活儿派出去的顺序。主线程丢弃 `job_tx`，工人的循环才会结束；工人结束的时候丢弃 `result_tx`，主线程的循环才会结束。两头各丢弃一次发送端，程序才能走到头。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给共享计数器加上错误处理</strong>（点击展开）</summary>

**挑战**：一个计数器由几个线程共用，规矩是不能超过 100。坏了规矩的线程会崩溃。主线程不能跟着崩溃：要把崩溃报告出来，还要能读出计数器里当时的数字。

1. 写 `fn add_with_worker(counter: &Arc<Mutex<i32>>, amount: i32) -> Result<(), String>`。它开一个线程：拿到钥匙以后，如果计数器加上 `amount` 会超过 100，就 `panic!`（这时钥匙还在它手里）；不会超过，就加上。线程崩溃的时候，函数返回 `Err("有工人崩溃了")`，不要用 `unwrap()`。
2. 写 `fn read_counter(counter: &Mutex<i32>) -> i32`：读出计数器的值。锁中毒了也要读出来，不能让主线程崩溃。
3. 在 `main` 里先加 30，再加上 90，最后读出计数器：必须依次打印 `Ok(())`、`Err("有工人崩溃了")` 和 `30`。屏幕上还会多出一段那个崩溃线程的 panic 消息，这是意料之中的。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 工人崩溃了要报告出来；锁中毒了也要能读出里面的数
use std::sync::{Arc, Mutex};
use std::thread;

fn add_with_worker(counter: &Arc<Mutex<i32>>, amount: i32) -> Result<(), String> {
    let counter = Arc::clone(counter);
    let handle = thread::spawn(move || {
        let mut value = counter.lock().unwrap();
        if *value + amount > 100 {
            panic!("计数器不能超过 100");     // 崩溃的时候钥匙还在手里：这把锁会中毒
        }
        *value += amount;
    });
    handle.join().map_err(|_| String::from("有工人崩溃了"))     // 不用 unwrap()：把崩溃变成 Err
}

fn read_counter(counter: &Mutex<i32>) -> i32 {
    let value = counter.lock().unwrap_or_else(|poisoned| poisoned.into_inner());   // 中毒了也把钥匙取出来
    *value
}

fn main() {
    let counter = Arc::new(Mutex::new(0));
    println!("{:?}", add_with_worker(&counter, 30));     // Ok(())
    println!("{:?}", add_with_worker(&counter, 90));     // Err("有工人崩溃了")
    println!("{}", read_counter(&counter));              // 30
}
```

**关键要点**：`join()` 交回的 `Err`，意思是“这个线程崩溃了”。用 `map_err` 把它换成你自己的错误，主线程就不会跟着崩溃。线程拿着钥匙崩溃，锁会中毒；`lock()` 交回的 `Err` 里其实还装着钥匙，`into_inner()` 把它取出来，就能读里面的值。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：不复制，两个线程分头改数组</strong>（点击展开）</summary>

**挑战**：本章的第一个练习“两个线程求和”把数组分成了两半，为了交给线程，用 `to_vec()` 复制了两次。这次一次也不许复制：用 `thread::scope` 让线程直接借主线程的数组来改。

1. 写 `fn adjust_in_place(values: &mut [i32])`。
2. 用 `values.split_at_mut(values.len() / 2)` 把数组切成不重叠的两半，在 `thread::scope` 里开两个线程：前一半每个数加 1，后一半每个数加 10。
3. `adjust_in_place` 返回以后，`[1, 2, 3, 4]` 必须变成 `[2, 3, 13, 14]`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 线程直接借主线程的数组来改，一次都不复制
use std::thread;

fn bump(slot: &mut [i32], by: i32) {
    for value in slot.iter_mut() {
        *value += by;
    }
}

fn adjust_in_place(values: &mut [i32]) {
    let (left, right) = values.split_at_mut(values.len() / 2);   // 不重叠的两半
    thread::scope(|scope| {
        scope.spawn(|| bump(left, 1));
        scope.spawn(|| bump(right, 10));
    });                                                           // scope 结束时两个线程都已经干完
}

fn main() {
    let mut numbers = [1, 2, 3, 4];
    adjust_in_place(&mut numbers);
    println!("{numbers:?}");        // [2, 3, 13, 14]
}
```

**关键要点**：`thread::scope` 里开的线程可以借主线程的局部变量，包括借去改（`&mut`）。`split_at_mut` 切出来的两半不重叠，编译器才肯把它们同时借给两个线程。第一个练习里的那两次 `to_vec()`，这里一次都不需要。

</details>
</details>

***
