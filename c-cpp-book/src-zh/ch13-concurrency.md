# Rust 的并发 {#rust-concurrency}

> **你将学到什么：** Rust 的并发模型——线程、`Send`/`Sync` 标记 trait、`Mutex<T>`、`Arc<T>`、通道，还有编译器怎样在编译期就防止数据竞争。你没有用到的线程安全，不会带来任何运行时开销。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **并发（concurrency）**：一个程序里同时推进好几件事。并发是一个工人在几件事之间来回切换，看起来像同时做；并行（parallelism）是几个工人真正同时干。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。程序一开始只有一个工人，叫主线程（main thread）。这一章讲的，就是怎样再多叫几个工人来一起干。
> - **数据竞争（data race）**：两个或更多的线程同时碰同一份数据，其中至少有一个在改，又没有加锁保护。谁先谁后说不准，数据可能被改坏。这是这一章要防的头号麻烦。
> - **标记 trait（marker trait）**：trait 是能力清单，规定“会做哪些事”。标记 trait 是清单上一件事都不列的那一种。它只是给类型贴一个标签，告诉编译器“这种类型可以怎样用”。
> - **`Arc<T>` 和 `Mutex<T>`**（第 7.2 节讲过）：`Arc` 是几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Mutex` 是一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **编译期和运行时（compile time / runtime）**：编译期是“做饭前看菜谱”，程序还没跑，编译器在检查代码；运行时是“真正开火炒菜”，程序正在跑。所谓运行时开销（runtime overhead），就是程序跑起来以后，为某个功能多花的时间和力气。

先打个比方。

> **💡 生活比喻**
> 把一个程序想成一间车间，线程就是车间里的工人。几个工人合用一块白板，白板上写着大家都要用的数据。要是两个工人同时往白板上写，或者一个在写、另一个在抄，抄下来的东西就可能一半新一半旧。这就是数据竞争。
>
> 在 C++ 里，负责开工前检查计划的人（编译器）不拦这种事，计划照样通过，等真的干起来才可能出乱子。在 Rust 里，这个人会在开工前把计划查一遍：几个工人要共用的数据，要么只许看、不许改；要改，就必须先拿到钥匙，锁上门再改。检查不过，就不许开工。
>
> 对应到程序里：工人是线程；白板是几个线程共用的数据；检查计划的人是编译器；“开工前检查”，就是编译期；钥匙和锁，是 `Mutex` 这样的工具；检查时用到的两条规矩，叫 `Send` 和 `Sync`，这一章最后一节细讲。

- Rust 自带对并发的支持，和 C++ 里的 `std::thread` 差不多
    - 关键区别：Rust 靠 `Send` 和 `Sync` 两个标记 trait，**在编译期就防止数据竞争**
    - 在 C++ 里，不加互斥锁就让几个线程共用一个 `std::vector`，这是未定义行为（UB），可是编译照样通过。在 Rust 里，这样的代码编译不过。
    - Rust 的 `Mutex<T>` 包住的是**数据本身**，不只是“访问”这一步——不先加锁，你根本读不到那份数据
- `thread::spawn()` 可以用来新建一个单独的线程，让它并行地执行闭包 `||`

> **📖 名词解释**
> - **`std::thread`**：C++ 标准库里用来开线程的工具。
> - **`std::vector`**：C++ 标准库里能自动变长的数组。
> - **互斥锁（mutex）**：`Mutex` 那种“一次只让一个人进”的锁。
> - **未定义行为（UB，undefined behavior）**：C 和 C++ 的语言规定没有说这时程序该怎么办。接下来会发生什么都没有保证：可能看着没事，可能出错，也可能更糟。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，第 12 章讲过。代码里的 `||` 是它放参数的位置，这里一个参数也没有，所以是空的；后面大括号里的，就是它要做的事。
> - **`thread::spawn`**：spawn 的原意是“派生”，这里就是新开一个线程，把闭包交给这个线程去执行。

```rust
use std::thread;
use std::time::Duration;
fn main() {
    let handle = thread::spawn(|| {
        for i in 0..10 {
            println!("Count in thread: {i}!");
            thread::sleep(Duration::from_millis(5));
        }
    });

    for i in 0..5 {
        println!("Main thread: {i}");
        thread::sleep(Duration::from_millis(5));
    }

    handle.join().unwrap(); // handle.join() 保证新开的那个线程先结束
}
```

这段程序里有两个工人在同时干活。主线程数 0 到 4，每数一个数睡 5 毫秒；新开的线程数 0 到 9，也是每数一个数睡 5 毫秒。所以两边的输出会穿插在一起，谁先谁后，每次运行都可能不一样。

`thread::spawn` 的返回值存在 `handle` 里，它是一个**句柄**（handle），可以想成一张取货单：拿着它，主线程就能等那个线程干完，这就是 `handle.join()`。这一步不能省：主线程一跑完，整个程序就结束了，新线程哪怕还没数完，也会跟着停下。有了 `handle.join()`，主线程会先等新线程做完，再往下走。

> **📖 名词解释**
> - **句柄（handle）**：新线程的“取货单”。`join()` 的意思是“等这个线程干完，我再往下走”。
> - **`Duration` 和 `thread::sleep`**：`Duration::from_millis(5)` 是 5 毫秒这么长的一段时间；`thread::sleep(...)` 让当前这个线程睡这么久，什么都不做。

# Rust 的并发

先打个比方。

> **💡 生活比喻**
> 第 7 章讲过借用的规矩：便签不能比东西活得久。你叫来一个工人，递给他一张便签，上面写着“数据在 `a` 那儿”。可这个工人什么时候干完，谁也说不准。万一你已经把 `a` 扔了，他才拿着便签去找，找到的就是个空位。所以 Rust 不许你随手把一张借来的便签，交给一个来去自由的工人。
>
> 换个办法：请一位值班班长，工人由他来叫。他会守在门口，等这批工人都收工了，自己才离开。这样一来就能保证：这些工人一定在 `a` 还活着的时候干完。
>
> 对应到程序里：工人是线程；便签是对 `a` 的借用（`&a`）；值班班长是 `thread::scope`；由他叫来的工人，是 `scope.spawn` 开出来的线程。

- 遇到必须从环境里借用变量的时候，可以用 ```thread::scope()```。之所以行得通，是因为 ```thread::scope``` 会一直等到里面的线程都返回，自己才结束
- 试着不用 ```thread::scope``` 来运行这个练习，看看会出现什么问题

> **📖 名词解释**
> - **环境（environment）**：闭包外面、它所在的那段代码里能看到的变量。“从环境里借用”，就是让闭包借用周围这些变量。
> - **借用（borrow）**：向主人借来用一用。`&a` 是只读借用：只能看，不能改，东西还是人家的。

```rust
use std::thread;
fn main() {
  let a = [0, 1, 2];
  thread::scope(|scope| {
      scope.spawn(|| {
          for x in &a {
            println!("{x}");
          }
      });
  });
}
```
----
# Rust 的并发

先打个比方。

> **💡 生活比喻**
> 上一节的办法是给工人一张便签（借用）。这一节的办法是把东西本身交给工人（`move`）。要是这样东西是可以复印的，也就是 `Copy` 类型，交出去的其实是一份复印件：你手里的原件还在，你照样可以在原件上涂改；工人手里的复印件不受影响。
>
> 对应到程序里：可以复印的东西，是 `[i32; 3]` 这样的 `Copy` 类型；复印件，是 `move` 时复制进闭包的那一份；原件，是外面的变量 `a`。

- 也可以用 ```move``` 把所有权转交给线程。对于 `Copy` 类型（比如 `[i32; 3]`），`move` 关键字会把数据复制一份放进闭包，原来那份还能接着用

> **📖 名词解释**
> - **`move` 闭包**：`move` 写在闭包的开头，意思是“把用到的变量一起带走”，也就是把变量的所有权转交给闭包。
> - **`Copy` 类型**：能原样照抄一份的类型，比如整数，还有全是整数组成的数组 `[i32; 3]`（3 个 `i32` 的数组）。第 7 章讲过：对这种类型，“转交所有权”其实就是复制一份，原来那份还能用。

```rust
use std::thread;
fn main() {
  let mut a = [0, 1, 2];
  let handle = thread::spawn(move || {
      for x in a {
        println!("{x}");
      }
  });
  a[0] = 42;    // 不影响交给线程的那份副本
  handle.join().unwrap();
}
```

线程打印出来的是 0、1、2。因为它拿到的是 `move` 时复制的那一份，和外面的 `a` 已经是两回事。主线程后来把 `a[0]` 改成 42，改的是自己手里那份，线程看不见。换了不是 `Copy` 的类型，`move` 就是真的把东西搬走，原来的变量之后就不能再用了。

# Rust 的并发

先打个比方。

> **💡 生活比喻**
> 几个工人合用一本手册，谁都不能在上面写字，只能看。手册上挂一块计数牌，记着“现在有几人在用”。每多一个人要看，就在牌子上加 1；每个人用完，就减 1。最后一个人走的时候负责关灯：手册不要了，地方腾出来。
>
> 这块牌子还有个好处：几个工人同时加 1，也不会数乱。
>
> 对应到程序里：手册是共用的数据；工人是线程；计数牌是引用计数；加 1 是 `Arc::clone()`；最后一个人关灯，是最后一个 `Arc` 被丢弃时数据被释放；“同时加 1 也不数乱”，就是 `Arc` 名字里的“原子”（Atomic）。

- ```Arc<T>``` 可以用来在多个线程之间共享*只读*引用
    - ```Arc``` 是 Atomic Reference Counted 的缩写，意思是“原子引用计数”。引用计数不到 0，这份数据就不会被释放
    - ```Arc::clone()``` 只是把引用计数加 1，并不会复制数据本身

> **📖 名词解释**
> - **引用计数（reference count）**：给一份数据记一个数：“现在有几人在用”。数减到 0，数据就可以释放了。
> - **原子的（atomic）**：几个线程同时改这个数，也能保证不数乱。
> - **只读引用**：借来看看、不能改的引用。所以这里的每个线程都只能看数组，不能改它。

```rust
use std::sync::Arc;
use std::thread;
fn main() {
    let a = Arc::new([0, 1, 2]);
    let mut handles = Vec::new();
    for i in 0..2 {
        let arc = Arc::clone(&a);
        handles.push(thread::spawn(move || {
            println!("Thread: {i} {arc:?}");
        }));
    }
    handles.into_iter().for_each(|h| h.join().unwrap());
}
```

`Arc::new([0, 1, 2])` 把数组放进一个 `Arc` 里。循环两次，每次用 `Arc::clone(&a)` 得到一个新的 `Arc`，它和 `a` 指着同一份数据，然后把它交给新开的线程。每个线程打印自己的编号和数组。最后一行 `handles.into_iter().for_each(|h| h.join().unwrap())` 的意思是：把手里的句柄挨个拿出来，每个都 `join` 一遍，也就是等两个线程都做完。

# Rust 的并发

先打个比方。

> **💡 生活比喻**
> 还是那本共用的手册，不过这一回大家要往上写字。于是把它放进一个带锁的盒子。谁想写，得先拿到钥匙，打开盒子；写完把盒子关上、钥匙还回去，下一个人才能进来写。钥匙只有一把，所以同一时刻只有一个人在写，不会你一笔我一笔涂得乱七八糟。
>
> Rust 还多了一层照顾：你从盒子那儿走开时，不用自己记着还钥匙，它会替你把钥匙挂回原处。
>
> 对应到程序里：共用的手册是 `Arc` 里的数据；带锁的盒子是 `Mutex`；拿钥匙是 `.lock()`；你手里攥着的那把钥匙，是 `MutexGuard`；“走开时自动还钥匙”，是 `MutexGuard` 离开作用域时自动释放锁。

- ```Arc<T>``` 可以和 ```Mutex<T>``` 搭配起来，用来提供可变引用。
    - ```Mutex``` 守着被保护的数据，保证只有拿着锁的那个线程才能访问它。
    - `MutexGuard` 离开作用域时会自动释放（这叫 RAII）。注意：`std::mem::forget` 仍然可能让一个守卫泄漏出去——所以“不可能忘记解锁”这个说法，比“不可能泄漏”更准确。

> **📖 名词解释**
> - **`MutexGuard`（互斥锁守卫）**：你拿着钥匙待在房间里时，手里的那把钥匙。它在，锁就归你；它被丢掉，锁就自动还回去。
> - **作用域（scope）**：一个变量还“活着”的那段代码范围，通常就是它所在的那对大括号 `{ }` 里面。“离开作用域”就是走到了这个范围的尽头。
> - **RAII**：第 7 章讲过（Resource Acquisition Is Initialization，资源获取即初始化）：对象销毁的时候，自动把它管着的东西还回去。这里是把锁还回去。
> - **`std::mem::forget`**：一个很少用到的函数，意思是“故意把这个值弄丢，永远不替它做清理”。用它就能让守卫永远不被丢掉，锁也就永远不还。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..5 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
            // MutexGuard 在这里被丢弃——锁自动释放
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Final count: {}", *counter.lock().unwrap());
    // 输出：Final count: 5
}
```

5 个线程，每个线程把计数器加 1，所以最后打印的是 5。`counter.lock().unwrap()` 是拿钥匙：它给出的 `num` 就是一个 `MutexGuard`，要通过它才能改里面的数（`*num += 1`）。到了闭包的末尾，`num` 离开作用域被丢掉，钥匙自动还回去，下一个线程才能进去。

# Rust 的并发：读写锁 RwLock

先打个比方。

> **💡 生活比喻**
> `Mutex` 像一间一次只能进一个人的房间，不管你是进去看还是进去改，都得排队。`RwLock` 像一间阅览室：随便多少人，都可以同时进去看书（读）；可要在墙上改字（写），就得等屋里一个人都没有，而且只能进去一个人改。
>
> 对应到程序里：看书的人是读者线程，改字的人是写者线程；阅览室是 `RwLock<T>` 保护的数据；进阅览室看书是 `.read()`，进去改字是 `.write()`。

- `RwLock<T>` 允许**多个读者同时读**，或者**一个写者独占地写**——这就是 C++ 里读写锁的写法（`std::shared_mutex`）
    - 读的次数远远多于写的时候，用 `RwLock`（例如配置信息、缓存）
    - 读写次数差不多，或者临界区很短的时候，用 `Mutex`

> **📖 名词解释**
> - **读者和写者（reader / writer）**：只读数据的线程叫读者，要修改数据的线程叫写者。
> - **独占（exclusive）**：只有它一个，别人都不能进。
> - **临界区（critical section）**：同一时刻只允许一个线程进去的那段代码。
> - **配置（configuration）**：程序运行时读取的一些设置，启动以后很少改动。
> - **缓存（cache）**：把算过或者读过的结果先存起来，下次直接拿去用，省得再算一遍。
> - **`std::shared_mutex`**：C++ 标准库里的读写锁。

```rust
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let config = Arc::new(RwLock::new(String::from("v1.0")));
    let mut handles = Vec::new();

    // 开 5 个读者——它们可以同时运行
    for i in 0..5 {
        let config = Arc::clone(&config);
        handles.push(thread::spawn(move || {
            let val = config.read().unwrap();  // 多个读者同时读，没问题
            println!("Reader {i}: {val}");
        }));
    }

    // 一个写者——它要等所有读者读完才能动手
    {
        let config = Arc::clone(&config);
        handles.push(thread::spawn(move || {
            let mut val = config.write().unwrap();  // 独占访问
            *val = String::from("v2.0");
            println!("Writer: updated to {val}");
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

程序先用 `RwLock` 包住一个字符串 `"v1.0"`，这就是那份配置。接着开了 5 个读者线程，每个都用 `config.read()` 拿到读的资格，打印自己读到的内容。读的资格可以同时发出去，所以 5 个读者能一起读。然后是一个写者线程，它用 `config.write()` 要独占的资格，把内容改成 `"v2.0"`。写者必须等所有读者都读完，才能动手。

# Rust 的并发：Mutex 中毒

先打个比方。

> **💡 生活比喻**
> 一间厨房只有一把钥匙。一位厨师进去炒菜，炒到一半突然病倒了（线程崩溃，也就是 panic）。人被抬了出去，钥匙也还了回来，可锅里是半成品，谁也不知道做成了什么样。Rust 的做法，是在门上挂一块牌子：“这间出过事，里面的东西可能不完整。”这就是中毒（poisoned）。下一个人来拿钥匙时，不会直接把钥匙递给他，而是先让他看这块牌子。他要是确定东西还能用，可以说“我知道了，照样进去”。
>
> 对应到程序里：厨师是线程；锅里的菜是锁保护的数据；病倒是 panic；门上的牌子，是锁的“中毒”状态；来拿钥匙，是 `.lock()`；先让他看牌子，是返回 `Err(PoisonError)`；说“照样进去”，是 `.into_inner()`。

- 如果一个线程在拿着 `Mutex` 或 `RwLock` 的锁时**崩溃**（panic）了，这把锁就**中毒**（poisoned）了
    - 之后再调用 `.lock()`，得到的是 `Err(PoisonError)`——因为数据可能处在不一致的状态
    - 要是你确信数据还是完好的，可以用 `.into_inner()` 把它取回来
    - C++ 里没有对应的东西——`std::mutex` 没有“中毒”这个概念；一个线程崩溃了，锁就一直被它占着

> **📖 名词解释**
> - **panic**：Rust 程序报错并停下的一种方式。程序跑到出事的地方，打印一条错误信息，当前这个线程就停下了。
> - **不一致的状态（inconsistent state）**：数据改到一半停下来了，已经不像原来那样完整、对得上了。
> - **`std::mutex`**：C++ 标准库里的互斥锁。

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let data = Arc::new(Mutex::new(vec![1, 2, 3]));

    let data2 = Arc::clone(&data);
    let handle = thread::spawn(move || {
        let mut guard = data2.lock().unwrap();
        guard.push(4);
        panic!("oops!");  // 这把锁现在中毒了
    });

    let _ = handle.join();  // 线程 panic 了

    // 之后再来加锁，得到的是 Err(PoisonError)
    match data.lock() {
        Ok(guard) => println!("Data: {guard:?}"),
        Err(poisoned) => {
            println!("Lock was poisoned! Recovering...");
            let guard = poisoned.into_inner();  // 不管怎样，照样访问数据
            println!("Recovered data: {guard:?}");  // [1, 2, 3, 4]——panic 之前 push 已经成功了
        }
    }
}
```

工作线程先拿到锁，往数组后面添了一个 4，然后 `panic!("oops!")` 崩溃了——这时它还拿着锁，于是锁中毒了。`let _ = handle.join();` 是等这个线程结束，并且故意不要它返回的结果（结果里写着“这个线程崩溃了”，`let _ =` 的意思是“这个结果我不要了”）。接下来主线程调用 `data.lock()`，拿到的不是锁，而是 `Err`，于是走进 `Err(poisoned)` 那一支：先用 `into_inner()` 把数据取出来，再打印。打印出来是 `[1, 2, 3, 4]`，说明崩溃之前，那个 4 已经添进去了。

# Rust 的并发：原子类型 Atomics

先打个比方。

> **💡 生活比喻**
> 火车站入口的检票闸机，每过一个人就转一格，里面的计数加 1。两个人不能同时挤进同一格，所以数不会乱。`Mutex` 更像一本挂在墙上的登记簿：要先取下本子和笔，写一笔，再挂回去，一来一回更费事。只是数个数的话，闸机又快又省事。
>
> 对应到程序里：闸机是原子类型；每转一格，是 `fetch_add(1, ...)` 这样一步到位的操作；登记簿，是 `Mutex`。

- 对于简单的计数器和标志位，`std::sync::atomic` 里的类型能省掉 `Mutex` 的开销
    - 有 `AtomicBool`、`AtomicI32`、`AtomicU64`、`AtomicUsize` 等等
    - 相当于 C++ 的 `std::atomic<T>`——内存顺序的模型也一样（`Relaxed`、`Acquire`、`Release`、`SeqCst`）

> **📖 名词解释**
> - **原子类型（atomic type）**：能“一步到位”地修改的变量：一个线程改它的那个动作，中间不会被别的线程插进来。名字后半截是它能放的类型：`AtomicBool` 放布尔值，`AtomicI32` 放 32 位整数，`AtomicU64` 放 64 位无符号整数，`AtomicUsize` 放 `usize`（一种无符号整数）。
> - **标志位（flag）**：一个只有“是”和“否”两种状态的小标记，用来告诉别的线程“某件事发生了”。
> - **`std::atomic<T>`**：C++ 标准库里的原子类型。
> - **内存顺序（memory ordering）**：一个线程改了东西以后，别的线程按什么顺序看到这些改动。`Relaxed`、`Acquire`、`Release`、`SeqCst` 是四种不同的规则。

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicU64::new(0));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Counter: {}", counter.load(Ordering::SeqCst));
    // 输出：Counter: 10000
}
```

10 个线程，每个线程把计数器加 1，加 1000 次，所以最后打印 10000。`counter.fetch_add(1, Ordering::Relaxed)` 就是“加上 1”；`counter.load(Ordering::SeqCst)` 是读出现在的值。

把这一章前面讲的几种工具放在一起比一比。表里的“原语”（primitive），意思是搭并发程序用的最基本的零件：

| 原语 | 什么时候用 | C++ 里对应的东西 |
|-----------|-------------|----------------|
| `Mutex<T>` | 一般的可变共享状态 | `std::mutex` + 手动把数据和锁关联起来 |
| `RwLock<T>` | 读得特别多的场景 | `std::shared_mutex` |
| `Atomic*` | 简单的计数器、标志位、无锁的写法 | `std::atomic<T>` |
| `Condvar` | 等某个条件成立 | `std::condition_variable` |

> **📖 名词解释**
> - **可变共享状态（mutable shared state）**：几个线程共用的、而且可以修改的数据。
> - **无锁（lock-free）**：不加锁，靠原子类型来保证不出错的写法。
> - **`std::condition_variable`**：C++ 标准库里的条件变量，下一节讲的 `Condvar` 就相当于它。

# Rust 的并发：条件变量 Condvar

先打个比方。

> **💡 生活比喻**
> 你到快递驿站取包裹。规矩是：要看记录，得先从管理员窗口借来登记本。你借来登记本一看，自己的包裹还没到，就把本子还回去，坐在旁边打盹。过了一会儿，负责入库的人也先借来登记本，写上“已到”，然后喊一声：“有人包裹到了！”你被喊醒，不急着去取，而是先再借来登记本看一眼：确实到了，才去取件。
>
> 为什么要再看一眼？因为你有时会自己醒过来，并没有人喊你。
>
> 对应到程序里：登记本是 `Mutex`；登记本上的“到了没”，是条件 `ready`；坐在旁边打盹，是 `cvar.wait(ready)`；喊一声，是 `cvar.notify_one()`；醒来再看一眼登记本，是循环里的重新检查。

- `Condvar`（condition variable，条件变量）能让一个线程**先睡着，直到另一个线程发信号**说：条件已经变了
    - 它总是和一把 `Mutex` 配对使用——套路是：加锁，检查条件；条件还没满足就等待；满足了再动手
    - 相当于 C++ 的 `std::condition_variable`，以及它的等待函数 `std::condition_variable::wait`
    - 还得应付**虚假唤醒**（spurious wakeup）——所以总是要在循环里再检查一遍条件（或者改用 `wait_while`/`wait_until`）

> **📖 名词解释**
> - **条件变量（condition variable）**：一个用来“叫醒睡着线程”的东西。线程可以靠它睡着，等别的线程发来信号再醒。
> - **发信号（signal）**：`notify_one()` 这样的“喊一声”，把正在等待的线程叫醒。
> - **虚假唤醒（spurious wakeup）**：没有人发信号，线程却自己醒了。所以醒来以后要再看一眼条件，不能直接动手。
> - **`wait_while` / `wait_until`**：标准库给的另外两种等法。`wait_while` 是“只要条件还不满足，就替你继续等下去”；`wait_until` 是“等到指定的时刻为止”。
> - **`std::condition_variable`**：C++ 标准库里的条件变量。

```rust
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let pair = Arc::new((Mutex::new(false), Condvar::new()));

    // 开一个工人线程，它会一直等信号
    let pair2 = Arc::clone(&pair);
    let worker = thread::spawn(move || {
        let (lock, cvar) = &*pair2;
        let mut ready = lock.lock().unwrap();
        // wait：睡着，直到被叫醒（会有虚假唤醒，所以总是在循环里再检查一遍）
        while !*ready {
            ready = cvar.wait(ready).unwrap();
        }
        println!("Worker: condition met, proceeding!");
    });

    // 主线程先干点活，然后给工人线程发信号
    thread::sleep(std::time::Duration::from_millis(100));
    {
        let (lock, cvar) = &*pair;
        let mut ready = lock.lock().unwrap();
        *ready = true;
        cvar.notify_one();  // 叫醒一个正在等待的线程（notify_all() 会叫醒所有等待的线程）
    }

    worker.join().unwrap();
}
```

`Mutex::new(false)` 里那个 `false`，就是“好了没”的牌子 `ready`。工人线程先加锁，拿到牌子。只要牌子还是 `false`，它就调用 `cvar.wait(ready)` 去睡：睡着的时候锁会松开，醒来以后再把锁拿回来。`wait` 结束时会把拿回来的锁交还给你，所以写成 `ready = cvar.wait(ready).unwrap()`。牌子变成 `true` 了，才跳出循环，打印一句话。

主线程先睡 100 毫秒，然后也去加锁，把牌子改成 `true`，再用 `cvar.notify_one()` 叫醒一个正在等待的线程。

> **什么时候用 `Condvar`，什么时候用通道：** 几个线程共用一份数据，还要等这份数据满足某个条件（比如“缓冲区不为空”），这时用 `Condvar`。几个线程只是要互相传递*消息*，这时用通道（`mpsc`）。一般来说，通道的思路更容易想明白。

> **📖 名词解释**
> - **缓冲区（buffer）**：暂时存放数据的一块地方，像排队时用的候客区。“缓冲区不为空”就是“里面有东西可以取了”。
> - **`mpsc`**：Rust 标准库里管通道的模块，名字是“多生产者，单消费者”的缩写，下一节细讲。

# Rust 的并发

先打个比方。

> **💡 生活比喻**
> 通道是一条快递传送带：一头有人放包裹，另一头有人取包裹。放包裹的和取包裹的不用见面，各干各的。这条传送带上，放包裹的可以有好几个人，取包裹的只能有一个。
>
> 对应到程序里：传送带是通道；放包裹的是 ```Sender```（发送端），取包裹的是 ```Receiver```（接收端）；放一个包裹是 ```send()```，取一个包裹是 ```recv()```。

- Rust 的通道（channel）可以用来在 ```Sender``` 和 ```Receiver``` 之间传递消息
    - 它用的是一种叫 ```mpsc``` 的模式，全称是 ```Multi-producer, Single-Consumer```，意思是“多生产者，单消费者”
    - ```send()``` 和 ```recv()``` 都可能把线程阻塞住

> **📖 名词解释**
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **生产者和消费者（producer / consumer）**：往传送带上放东西的，叫生产者；从传送带上取东西的，叫消费者。“多生产者，单消费者”是说：放东西的可以有好几个，取东西的只能有一个。
> - **阻塞（block）**：线程停在这一行，不往下走，等到事情有了结果才继续。
> - **`unwrap()`**：结果是 `Ok` 就把里面的值取出来用；结果是 `Err` 就让程序 panic。

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    
    tx.send(10).unwrap();
    tx.send(20).unwrap();
    
    println!("Received: {:?}", rx.recv());
    println!("Received: {:?}", rx.recv());

    let tx2 = tx.clone();
    tx2.send(30).unwrap();
    println!("Received: {:?}", rx.recv());
}
```

`mpsc::channel()` 造出一条通道，交回来一对东西：`tx` 是发送端，`rx` 是接收端。接下来往里放 10、放 20，再取两次，取出来的顺序也是 10、20。然后 `tx.clone()` 复制出一个新的发送端 `tx2`，这样就有两个发送端了（多生产者）；再放一个 30，接收端还是同一个 `rx`（单消费者），取出来的就是 30。

# Rust 的并发

- 通道可以和线程结合起来用

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();
    for _ in 0..2 {
        let tx2 = tx.clone();
        thread::spawn(move || {
            let thread_id = thread::current().id();
            for i in 0..10 {
                tx2.send(format!("Message {i}")).unwrap();
                println!("{thread_id:?}: sent Message {i}");
            }
            println!("{thread_id:?}: done");
        });
    }

        // 丢掉最初的发送端，这样等所有克隆出来的发送端都被丢弃以后，rx.iter() 就会结束
    drop(tx);

    thread::sleep(Duration::from_millis(100));

    for msg in rx.iter() {
        println!("Main: got {msg}");
    }
}
```

这段程序开了 2 个线程，每个线程往通道里放 10 条消息，放完了打印一句“done”。每个线程还记下自己的编号 `thread_id`，打印出来，好让你分清哪条消息是谁放的。

`drop(tx)` 这一行有讲究。`rx.iter()` 是“一条一条地取，直到通道关闭”。通道什么时候关闭？等所有的发送端都被丢弃以后。两个线程手里各有一个复制出来的发送端，线程一结束它们就被丢弃了；可最初的 `tx` 还在主线程手里。所以要用 `drop(tx)` 把它也丢掉，这样等两个线程都做完，所有发送端就都没了，`rx.iter()` 取完 20 条消息以后会自动结束。不这么做，主线程就会一直等下去。

`thread::sleep(Duration::from_millis(100))` 是让主线程先睡 100 毫秒，给两个线程一点时间去放消息。

> **📖 名词解释**
> - **`tx.clone()`**：复制出一个新的发送端，和原来那个通向同一条通道。
> - **`drop(x)`**：手动把 `x` 丢掉。发送端被丢掉，意思就是“我这头再也不会放东西进来了”。
> - **`thread::current().id()`**：当前线程的编号。

## Rust 为什么能防止数据竞争：Send 和 Sync {#why-rust-prevents-data-races-send-and-sync}

先打个比方。

> **💡 生活比喻** *(Jon Gjengset)*：把值想成玩具。
> **`Send`** = 你可以**把自己的玩具送出去**，给另一个小孩（线程）——把所有权转交出去是安全的。
> **`Sync`** = 你可以**让别人和你一起玩这个玩具**——把引用共享出去是安全的。
> `Rc<T>` 的引用计数器很脆弱（不是原子的）；把它交出去，或者和别人共享，都会把这个计数弄乱，所以它既不是 `Send`，也不是 `Sync`。

- Rust 用两个标记 trait，在编译期强制保证线程安全：
    - `Send`：一个类型，要是能安全地**转交**给另一个线程，它就是 `Send`
    - `Sync`：一个类型，要是能安全地在线程之间**共享**（通过 `&T`），它就是 `Sync`
- 大多数类型自动就是 `Send + Sync`。几个有名的例外：
    - `Rc<T>` **既不是** Send，也不是 Sync（要跨线程，请换 `Arc<T>`）
    - `Cell<T>` 和 `RefCell<T>` **不是** Sync（请换 `Mutex<T>` 或 `RwLock<T>`）
    - 裸指针（`*const T`、`*mut T`）**既不是** Send，也不是 Sync
- 这就是编译器不让你跨线程使用 `Rc<T>` 的原因——它压根就没有实现 `Send`
- `Arc<Mutex<T>>` 是 `Rc<RefCell<T>>` 的线程安全版本

> **📖 名词解释**
> - **线程安全（thread safety）**：几个线程同时使用，也不会出事。
> - **`&T`**：对类型为 `T` 的值的只读引用：借来看看，不能改。`Sync` 管的就是“把这种只读引用交给多个线程一起用，安不安全”。
> - **`Rc<T>`**：第 7.2 节讲过的共享所有权工具，只能在单个线程里用。它的引用计数不是原子的：几个线程同时改，会数乱。
> - **`Cell<T>` 和 `RefCell<T>`**：第 7.2 节讲过的“内部可变性”工具：手里只有只读引用，也能改里面的值。它们只在单个线程里可靠，所以不能让多个线程共享。
> - **裸指针（raw pointer）**：没有任何管理的普通指针，在 C 里你用的指针就是这种。`*const T` 是只读的裸指针，`*mut T` 是可写的裸指针。

用大白话说这两条规矩。**`Send`** 管的是“东西能不能搬家”：一个值能不能从这一个线程交到另一个线程手里。**`Sync`** 管的是“东西能不能合用”：几个线程能不能同时拿着同一个值的只读引用。

“大多数类型自动就是 `Send + Sync`”，意思是你什么都不用做，它们天生就合格。只有少数类型不合格，比如 `Rc<T>`。所以你要是把 `Rc<T>` 交给另一个线程，编译器直接拦住，理由很简单：`Rc<T>` 根本没有实现 `Send`。

最后一句对照着记就行：单线程里用 `Rc<RefCell<T>>` 做到的事（几个人共用一份数据，还能改），到了多线程里，换成 `Arc<Mutex<T>>` 来做。

# 练习：多线程数单词 {#exercise-multi-threaded-word-count}

🔴 **挑战** —— 这个练习把线程、`Arc`、`Mutex` 和 `HashMap` 结合在一起

先自己动手试一试，再展开看答案。

- 给你一个 `Vec<String>`，里面装着一行行文字。每一行开一个线程，让它去数这一行里的单词
- 用 `Arc<Mutex<HashMap<String, usize>>>` 来收集结果
- 打印所有行加起来的单词总数
- **加分题**：试着改用通道（`mpsc`）来实现，不用共享状态

> **📖 名词解释**
> - **`HashMap`**：一张查找表。给它一个键（key），它帮你查出对应的值（value）。这里键是单词，值是这个单词出现了几次。
> - **`usize`**：一种无符号整数类型，常用来表示“有多少个”这样的数量。
> - **共享状态（shared state）**：几个线程共用的那份数据，比如这里的 `HashMap`。

<details><summary>参考答案（点击展开）</summary>

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let lines = vec![
        "the quick brown fox".to_string(),
        "jumps over the lazy dog".to_string(),
        "the fox is quick".to_string(),
    ];

    let word_counts: Arc<Mutex<HashMap<String, usize>>> =
        Arc::new(Mutex::new(HashMap::new()));

    let mut handles = vec![];
    for line in &lines {
        let line = line.clone();
        let counts = Arc::clone(&word_counts);
        handles.push(thread::spawn(move || {
            for word in line.split_whitespace() {
                let mut map = counts.lock().unwrap();
                *map.entry(word.to_lowercase()).or_insert(0) += 1;
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    let counts = word_counts.lock().unwrap();
    let total: usize = counts.values().sum();
    println!("Word frequencies: {counts:#?}");
    println!("Total words: {total}");
}
// 输出（顺序可能不同）：
// Word frequencies: {
//     "the": 3,
//     "quick": 2,
//     "brown": 1,
//     "fox": 2,
//     "jumps": 1,
//     "over": 1,
//     "lazy": 1,
//     "dog": 1,
//     "is": 1,
// }
// Total words: 13
```

程序把三行文字放进 `lines`，再准备一个共享的 `HashMap`：外面裹着 `Mutex`（一次只让一个线程进来改），再裹着 `Arc`（几个线程共用）。每一行开一个线程。线程把这一行按空白切成一个个单词（`split_whitespace()`），统一转成小写（`to_lowercase()`），然后锁上 `HashMap`，给这个单词的计数加 1：`entry(word).or_insert(0)` 的意思是“表里已经有这个单词，就拿出它的计数；还没有，就先放一个 0 进去”。

三个线程都做完以后，主线程锁上 `HashMap`，把所有的计数加起来（`counts.values().sum()`），就是单词总数。

代码最后用注释列出了程序的输出，照原样留着英文。翻成中文：the 出现 3 次，quick 2 次，brown 1 次，fox 2 次，jumps 1 次，over 1 次，lazy 1 次，dog 1 次，is 1 次；单词总数是 13。先后顺序每次运行都可能不一样，因为 `HashMap` 打印出来的排列顺序不是固定的。

</details>
