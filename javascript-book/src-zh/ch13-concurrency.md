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

### 进阶：线程到底是什么

先看这一章开头的一句名词解释。它说线程是“程序里一条独立干活的流水线，可以想成一个工人”。看不懂没关系。第 2 章讲过一点线程，这一节把它讲清楚。

第 2 章的名词表里，线程这一条的最后说：“一个进程也可以有好几个线程一起干。那是第 13 章的内容。”现在就是第 13 章。

先回忆第 2 章做过的事。你让 `hello` 睡过 30 秒。`main.rs` 里有一行 `std::thread::sleep(…)`。当时说过：`sleep` 是“睡”，让干活的那个线程睡一会儿。`hello` 只有一个线程。它一睡，整个进程就停下来等。

那次你还在任务管理器里见过两个 `hello.exe`。那是两间厨房，各开各的火。这一节讲的是一间厨房里面的事：厨房里到底有几个人在干活。

> **💡 生活比喻**
> 还记得第 2 章做饭的比喻吗？一间开着火的厨房，是一个进程。厨师照着一张印好的操作卡做菜，那张操作卡是程序 `hello.exe`。厨房里有操作台和冰箱，厨师的东西都放在那里。
>
> 第 2 章的 `hello`，厨房里只有一个厨师。叫他厨师 A。他从操作卡的第一步做起。做完一步，才做下一步。做到“睡 30 秒”那一步，他就停下来等。这时整间厨房什么也不做，因为厨房里只有他一个。
>
> 现在多雇一个厨师 B。两个人照的是同一张操作卡。谁做哪几步，是这样分的：卡上有一条主路，从第一步通到最后一步，厨师 A 照主路走。主路的半路上有一行：“叫一个厨师 B 来，把这张条子交给他”。条子上写着几步，那是厨师 B 的活，他一拿到就照着做。厨师 A 把条子交出去，就接着走自己的主路，不等他。一个在切菜，另一个在烧汤，同时干活，谁也不用等谁。一个停下来睡 30 秒，另一个照样干活。他们用的是同一间厨房。操作台是同一张，冰箱也是同一个。
>
> 对应到程序里：
> - 厨房里的厨师，是**线程**（thread）。他照着操作卡，一步一步往下做。一个进程里至少有一个线程。
> - 操作台和冰箱，是**内存**。同一个进程里的几个线程，用的是同一块内存。
> - 只有一个厨师时，他停下来等，是 `std::thread::sleep`。他一睡，整个进程都停。
> - 操作卡上的主路，是 `main` 函数。厨师 A 照它走，他叫主线程（main thread）。`main` 做完，厨房关火，进程结束。
> - 主路半路上那一行，是 `std::thread::spawn`。它开一个新线程，就是把厨师 B 叫来。那张条子，是写在它括号里的那一小段代码，交给厨师 B 照着做。

现在回头看名词解释里的那句话：“程序里一条独立干活的流水线，可以想成一个工人。”这句话里有两个比方，说的都是线程。“可以想成一个工人”，是其中一个：这一章开头把他比作工人，第 2 章比作厨师。工人和厨师说的是同一样东西。这一章说“几个工人同时干活”，就是一间厨房里站着好几个厨师。

“流水线”这个词平时说的是工厂里的：一件活拆成几道工序，传着做。旧文那句话只是借用这个词，说的是另一回事。每个线程都像一条自己独立往前走的线，从一段代码的第一行走到最后一行，不看别的线程。这句话你只要记住“独立干活”四个字：各干各的，不用停下来等别人。真要等，用这一章后面讲的 `join`。想不出“线”的样子，就想成厨师。

代码里你会看到两种写法：`std::thread::spawn` 和 `thread::spawn`。它们是同一个函数。区别在代码开头有没有写 `use std::thread;`。`use` 的意思是“请进来”。它把 std 里的 thread 请进来，后面就能直接写 `thread::spawn`。不用每次都写 `std::`。第 2 章讲 clap 时见过 `use`。没写 `use`，就得写全。

还有一件事要说明。任务管理器的“详细信息”页，一行是一个进程，它不列线程。所以你在那里看到的是一间间厨房，看不到厨房里有几个厨师。第 2 章的两个 `hello.exe`，是两间厨房。一间厨房里有几个厨师，得让厨师自己开口说话才看得到。本章后面的“进阶：亲眼看两个厨师同时干活”那一节，就带你这样看一次。

接下来先看 JavaScript 的做法。它的厨房里，平时只有一个厨师，手里拿着一张待办清单。Worker 也是线程，也是厨师。只是 JavaScript 不让他和主线程共用操作台。两边想传东西，得复制一份送过去。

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

### 进阶：亲眼看两个厨师同时干活

前面“进阶：线程到底是什么”里的两个厨师，只是打比方。这一节让你亲眼看到他们。用的还是第 2 章的 `hello` 项目。

**第一步：在 `hello` 文件夹里打开终端。**
- 用文件资源管理器打开第 2 章的 `hello` 文件夹。
- 在地址栏输入 `powershell`，按回车。终端就开在 `hello` 里了。
- 看提示符的最后。是 `hello`，就说明对了。
- 要是别的项目名，先输入 `cd ..`，回到上一级文件夹，再输入 `cd hello`。
- `hello` 文件夹找不到了？在你放项目的那个文件夹里打开终端，输入 `cargo new hello`，再 `cd hello` 进入它。下面的命令都在这个窗口里运行。

**第二步：切英文输入法，改 `main.rs`。**
- 先切到英文输入法。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
- 用编辑器打开 `hello` 项目里的 `src/main.rs`。用 VS Code 也行，用记事本也行。
- 把里面的内容整个换成下面这样。第一行注释可以不抄，第 3 行后面那句中文注释也可以不打。
- 换完按 Ctrl+S 保存。

```rust
// Rust —— 一个进程，两个线程：厨师 A 睡觉的时候，厨师 B 还在干活
fn main() {
    std::thread::spawn(|| {                              // 再叫一个厨师 B 进厨房
        println!("cook B: working");
        std::thread::sleep(std::time::Duration::from_secs(1));
        println!("cook B: done");
    });
    println!("cook A: sleeping 30 seconds");
    std::thread::sleep(std::time::Duration::from_secs(30));
    println!("cook A: awake");
}
```

逐行说明。行号把第一行注释算在里面。你没抄第一行的话，行号各减 1。

- 第 2 行到第 11 行是 `main` 函数。厨师 A 照着它走，他是主线程。可这几行不全是他的活，下面分开说。
- 第 3 行开头是 `std::thread::spawn(`。`spawn` 的意思是“另开一个线程”，好比再雇一个厨师。`::` 读作“里面的”。std 里面的 thread 里面，有一个叫 `spawn` 的函数。
- 第 3 行到第 7 行是同一句，要连起来看。`spawn` 的括号里包着一个 `|| { … }`，这种写法叫闭包。花括号里的三步在第 4 行到第 6 行，那是交给厨师 B 的指示。
- 第 4 行打印 `cook B: working`，意思是“厨师 B 在干活”。第 5 行睡 1 秒。`from_secs(1)` 就是“1 秒那么长”，和第 2 章的 `from_secs(30)` 是同一个函数。第 6 行再打印 `cook B: done`，意思是“做完了”。
- 厨师 A 走到第 3 行，只是叫来厨师 B，把指示交给他。
- 第 7 行的 `});` 有三个符号。`}` 关上包着指示的花括号，`)` 关上 `spawn` 的括号，`;` 结束这一句。到这里，厨师 A 才走完这一整句。
- 第 8 行到第 10 行，厨师 A 接着干自己的活。第 8 行打印 `cook A: sleeping 30 seconds`，意思是“睡 30 秒”。第 9 行睡 30 秒。第 10 行睡醒了，打印 `cook A: awake`。
- 第 11 行，`main` 做完了。厨房关火，进程结束。

**第三步：先打开任务管理器。** 按 Ctrl+Shift+Esc。点“详细信息”这一页。Windows 11 里它在左边一栏。进去以后，点一下“名称”列的标题。看最上面一行，它的名字是不是 a 开头的。不是的话，再点一下“名称”。先让这个窗口开着一会儿用。

**第四步：运行。** 回到终端，输入 `cargo run`，按回车。等编译完，屏幕上会出现下面四行。

```text
cook A: sleeping 30 seconds
cook B: working
cook B: done
cook A: awake
```

前两行几乎同时出现，谁先谁后每次可能不一样。第三行大约 1 秒后出现。第四行要等大约 30 秒。等不及的话，在终端里按 Ctrl+C：程序马上停下，回到提示符。屏幕上可能多出几行字，不用管。

**第五步：看任务管理器，再回终端。** 趁厨师 A 还在睡，点任务栏上任务管理器的图标，切过去。找到 `hello.exe`，在 h 开头那一段。它只有一行。旁边还会多出一个 `cargo.exe`：那是 cargo 管家，它在等你的程序结束，不用管。任务管理器只看得到厨房，看不到厨师，所以 `hello.exe` 是一行。厨师有两个，是从终端那四行看出来的：厨师 A 还在睡，厨师 B 已经把活干完了。再切回终端，等第四行出来，程序自己结束。

从这几步能看出两件事。

- **一个进程里可以有好几个线程。** 厨师 A 睡着的那 30 秒，厨师 B 照样把活干完了。
- **两个线程在同一个进程里。** 任务管理器里只有一个 `hello.exe`。第 2 章只有一个厨师，他一睡，整个进程都停。多了一个厨师，厨房就还在干活。

还有两件这次看不到。一件是：`main` 一结束，没干完的线程会一起停下。后面练习里那道“厨师没干完，厨房就关火了”，会让你亲眼看到。另一件是：只有 `main` 结束才关火，别的函数结束了，它开的线程照样跑。下一节开头说的就是这个。

试完把它改回去。`main` 里面只留原来那一行 `println!("Hello, world!");`。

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

### 进阶（选读）：让线程借着数组去改

读不懂可以先跳过，不影响后面的章节。

前面讲 `thread::scope` 的时候，线程只是“看一眼”借来的 `numbers`。让它借着去改也行。第 7 章讲过可变引用（`&mut`）：借出去是为了改。这里也用它。编译器照样检查借用的规则：同一段数据，同一时刻只能借给一个线程去改。

> **💡 生活比喻**
> 这一节换个比方。你有一本练习册，想请两个同学各帮你写一半答案。练习册还是你的，只是借出去一会儿。较真的监工提了一个条件：前一半借给甲，后一半借给乙，两半不许重叠。两个人都写完还给你之前，你自己一个字也不能动。
>
> 对应到程序里：练习册是主线程的数组 `numbers`。两个同学是 `thread::scope` 里开的两个线程。把练习册切成不重叠的两半，是 `split_at_mut`。监工是编译器。两个人都还回来，你才能再动它，这就是 `scope` 结束时先等所有线程干完。

想亲手试，把 `hello` 项目里的 `src/main.rs` 换成下面这样。在 `hello` 文件夹里运行 `cargo run`。它自己会结束。

```rust
fn multiply(slot: &mut [i32], by: i32) {
    for value in slot.iter_mut() { *value *= by; }
}
fn main() {
    let mut numbers = [1, 2, 3, 4, 5, 6, 7, 8];
    let (first, second) = numbers.split_at_mut(4);
    std::thread::scope(|scope| {
        scope.spawn(|| multiply(first, 2));
        scope.spawn(|| multiply(second, 10));
    });
    println!("{numbers:?}");    // [2, 4, 6, 8, 50, 60, 70, 80]
}
```

上面这段 Rust 代码做的事，逐行看：

- 第 1 行到第 3 行，是一个小函数 `multiply`（乘）。它收两样东西：`slot`（一段位置）是借来的那一段数，`by` 是要乘的数。`&mut` 说的是借出去是为了改。类型里的方括号没写长度：这种东西叫切片，长度不定，所以不写。
- 第 2 行，`slot.iter_mut()` 把这一段里的数一个一个借出来改，第 12 章讲过。每借出一个，叫它 `value`（值）。`*value *= by` 里有两种星号。最前面的 `*` 是“拿出借来的那个数”。`*=` 是“乘完了再放回去”。所以这一行的意思是：把这个数乘上 `by`，放回原来的位置。
- 第 5 行是一个数组，8 个数。方括号里直接写数字，没有写 `vec!`，这就是数组。数组是定长的，长短不能变。`Vec` 是可以变长的。这里长短不用变，所以用数组。`mut` 说的是里面的数可以变。
- 第 6 行，`split_at_mut(4)` 把数组切成两段：前 4 个数一段，后 4 个数一段。左边括号里写了两个名字，是让它们接住右边交回来的两段：`first` 接前一段，`second` 接后一段。两段互不重叠。名字里的 `mut` 说的是：借出去是为了改。
- 第 7 行，`std::thread::scope` 就是前面讲的 `thread::scope`，这里把名字写全了。括号里的 `|scope|` 是把 `scope` 这个东西接进来的写法，第 12 章讲闭包时见过这种竖线。`scope` 是谁给的？是 `thread::scope` 把它交给你的。
- 第 8、9 行开两个线程，写的是 `scope.spawn`，不是 `thread::spawn`。`scope` 知道它开出去的线程什么时候都干完，所以敢把东西借给它们。`thread::spawn` 开的线程什么时候干完没人知道，所以只能把东西交给它们，这就是前面的 `move` 闭包。
- 第 10 行，scope 结束。它先等两个线程都干完，才往下走。第 11 行打印：前 4 个数乘了 2，后 4 个数乘了 10。数组一次都没有复制。

这样写，主线程不用把数据交给线程，一次都不用复制。干完以后，数据还在主线程手里。代价是主线程得停在 scope 的结尾，等所有线程都结束。JavaScript 里没有这样的写法。主线程的普通变量没法借给 Worker 用，想给 Worker 一般是复制一份发过去。

想再开一个线程，把整个数组借去改？在第 9 行下面加一行 `scope.spawn(|| multiply(&mut numbers, 2));`，再运行 `cargo run`。`&mut` 写在变量前面，是“把 `numbers` 借出去、允许改”的写法，和类型里写的 `&mut [i32]` 是一回事。编译器会报 `E0499`。意思是：`numbers` 已经借出去两份，不能再借一份和它们重叠的。`first` 和 `second` 已经把整个数组借走了，编译器不肯再借第三次。这次报错里的地点和箭头有点绕，先不用管。这就是第 7 章那条规则：同一段数据，同一时刻只能借给一个人去改。这也正是编译器排除数据竞争的办法。看完把加的那一行删掉，再往下做。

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

## 进阶：线程算错了怎么办

前面“拿回结果”那一节的线程，每次都算对了。真正的活儿却会出错。线程可能算出一个“失败”，也可能半路崩溃。主线程怎样才能两样都知道？先看 JavaScript 里常见的办法。

```js
// JavaScript —— 每个 Worker 在回信里写明“成功”还是“失败”
// worker.js
onmessage = (event) => {
  const n = event.data;
  if (n < 0) postMessage({ ok: false, error: "no root for " + n });
  else postMessage({ ok: true, value: Math.sqrt(n) });
};

// main.js
const worker = new Worker("worker.js");
worker.onmessage = (event) => console.log(event.data.ok ? event.data.value : event.data.error);
worker.postMessage(-4);
```

这是一道算平方根的题。`Math` 是 JavaScript 的数学工具。`Math.sqrt(n)` 算出 `n` 的平方根；`sqrt` 是 square root 的缩写，`root` 是“根”。可是负数没有平方根。所以 `worker.js` 立了个规矩：回信是一张小卡片。算得出来，`ok`（成功）写 `true`，答案放在 `value`（答案）里。算不出来，`ok` 写 `false`，原因放在 `error`（错误）里。写的是 `no root for -4`，意思是“-4 没有平方根”。这张卡片叫对象（object）：把几个值打包在一起，每个值有个名字。

`main.js` 收到回信，先看 `ok`。代码里那个 `? :` 是一种简写：问号前面是条件，成立就取问号后面的，不成立就取冒号后面的。所以 `ok` 是 `true` 就打印 `value`，是 `false` 就打印 `error`。没有人强迫你先看 `ok`。忘了写这个判断的代码照常运行。等到去读 `value`，才发现里面什么都没有。

Rust 里对应的东西，你在第 9 章见过：`Result`。把 `hello` 项目里的 `src/main.rs` 换成下面这样，在 `hello` 文件夹里运行 `cargo run`：

```rust
// Rust —— 线程交回的是 Result

fn main() {
    let handle = std::thread::spawn(|| {
        let n: f64 = -4.0;
        if n < 0.0 { Err(format!("no root for {n}")) } else { Ok(n.sqrt()) }
    });
    match handle.join().unwrap() {
        Ok(root) => println!("root: {root}"),
        Err(message) => println!("failed: {message}"),    // failed: no root for -4
    }
}
```

`Result` 要么是 `Ok`，里面装着结果；要么是 `Err`，里面装着出错的原因。上面这段 Rust 代码做的事，逐行看：

- 第 4 行到第 7 行，开一个线程。第 5 行是要算的数。`f64` 是“带小数点的数”的类型名，第 3 章讲过。第 6 行：负数就交回 `Err`，里面是一句话。别的数交回 `Ok`，里面是平方根。
- 第 6 行没写 `return`，末尾也没分号，凭什么算交回？这是第 4 章讲的“代码能算出一个值”：它是这段代码的最后一行，算出的值就是交回去的。
- 第 8 行，`handle.join()` 等线程结束。它交回来的，是两层 `Result` 套在一起，像盒子套盒子。外面一层回答“这个线程崩溃了没有”。里面一层才是线程自己算的那个 `Result`。三种样子：
  1. 线程没崩，算出了一个数：假如 `n` 是 64，就是 `Ok(Ok(8.0))`
  2. 线程没崩，但算不出来：`Ok(Err("no root for -4"))`
  3. 线程崩了：`Err(…)`，里面装着崩溃的消息
- 第 8 行末尾的 `unwrap()` 拆开外面那一层。没崩，就把里面那层交给 `match`。崩了，`unwrap()` 就让主线程也崩溃。是 `unwrap()` 这一步让主线程崩的，不是那个线程的 `panic!`。不写 `unwrap()`，主线程就不会崩，下一小节就是这么做的。
- 第 8 行开头的 `match` 看里面那一层，是 `Ok` 还是 `Err`。
- 第 9 行，是 `Ok`：答案叫 `root`，打印它。
- 第 10 行，是 `Err`：原因叫 `message`（消息），打印它。`failed` 是“失败”。所以最后打印 `failed: no root for -4`。
- 还有一处和 JavaScript 不一样。`match` 里 `Ok` 和 `Err` 两样都得写，第 6.1 章讲过，少写一个分支编译器就不让。JavaScript 里没人替你检查 `ok`。

### 一个线程崩溃了，别的线程照常干活

第 9 章说过，`panic!` 会结束程序。这里要把两种情况分开。`panic!` 发生在主线程里，也就是写在 `main` 里，整个进程都停下。`panic!` 发生在 `thread::spawn` 开的别的线程里，只有那个线程停下，主线程照常往下走。出错的消息由 `join()` 交回来。把 `src/main.rs` 换成下面这样，运行 `cargo run`：

```rust
// Rust —— 一个线程崩溃了，别的线程和主线程照常运行
use std::thread;

fn main() {
    let careful = thread::spawn(|| 6 * 7);
    let clumsy = thread::spawn(|| panic!("the clumsy cook fell over"));
    println!("careful: {}", careful.join().unwrap());    // careful: 42
    println!("clumsy crashed? {}", clumsy.join().is_err());                  // clumsy crashed? true
}
```

逐行看：

- 第 5 行，开一个线程。`careful` 是“小心的”，他的活是算 6 乘 7。
- 第 6 行，再开一个线程。`clumsy` 是“冒失的”。他一开工就 `panic!`，那句话 `the clumsy cook fell over` 是“冒失的厨师摔倒了”，这就是出错的消息。
- 第 7 行，`careful.join()` 等小心的线程干完。后面的 `unwrap()` 拆开外面那层，拿出 `42`，打印出来。小心的线程不会崩，所以这里的 `unwrap()` 不会让主线程崩。
- 第 8 行，`clumsy.join()` 等冒失的线程。他崩溃了，所以交回的是 `Err`。`is_err()` 问的是“它是一个 `Err` 吗”。答案是 `true`。这里没有用 `unwrap()`，只问了一句，所以主线程不崩。

运行的时候，程序会打印 `careful: 42` 和 `clumsy crashed? true`。屏幕上还会多出一段文字，开头两行是这样：

```text
thread '<unnamed>' (8408) panicked at src\main.rs:6:35:
the clumsy cook fell over
```

`<unnamed>` 的意思是“没起名字的线程”。`(8408)` 是这个线程的编号，每次运行都不一样。这是 Rust 替摔倒的厨师说的话，不是又出了新的错。后面还有一行 `note:` 开头的提示，不用管。`6:35` 是第 6 行、第 35 个字符，正是 `panic!` 所在的位置。你没抄第一行注释的话，这里是 `5:35`。

JavaScript 那边也差不多。Worker 里出了错，主线程不会跟着停下，只是这个 Worker 自己停下。它会寄回一张写着“出错了”的卡片。得有人接住它，不然出错的原因就没人看到。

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

### 进阶（选读）：锁中毒了怎么办

读不懂可以先跳过，不影响后面的章节。

上一节讲 `Mutex` 的时候留了一个尾巴：线程拿着钥匙的时候 `panic!`，锁就“中毒”。之后每一次 `lock()` 都交回 `Err`。示例里的 `unwrap()` 等于说“中毒了？那我也崩溃”。可真正的程序往往不能跟着崩溃。那该怎么办？

> **💡 生活比喻**
> 一间一次只能进一个人的房间，里面放着一本账本，钥匙挂在门口的钩子上，只有一把。一个厨师拿着钥匙进去记账，记到一半突然摔倒了，被人抬了出去。摔倒的时候，他手里还攥着钥匙。有人替他把钥匙还回钩子上，同时在钩子上贴了一张条子：“出过事故，账本不知记到哪了”。下一个来拿钥匙的厨师会看到条子。他可以做选择：看到条子，自己也跟着停下不干了；或者揭掉条子，确认账本没坏，拿着钥匙进去接着记。
>
> 对应到程序里：账本是 `Mutex` 里面的值。摔倒的厨师是拿着钥匙崩溃的线程。贴了条子的钩子，是“中毒”的锁。看到条子，就是 `lock()` 交回 `Err`。跟着停下不干，是 `lock().unwrap()`：程序崩溃，屏幕上打印一大段报错，不是悄悄放弃。揭掉条子拿钥匙，是 `into_inner()`。

把 `hello` 项目里的 `src/main.rs` 换成下面这样，在 `hello` 文件夹里运行 `cargo run`。它自己会结束。运行的时候，屏幕上会先出现一段以 `thread '<unnamed>'` 开头的报错。前面“一个线程崩溃了，别的线程照常干活”那一小节见过它。那是摔倒的厨师在说话。主线程不跟着崩溃，最后照样打印 `[10, 20, 30]`：

```rust
use std::{sync::{Arc, Mutex}, thread};
fn main() {
    let ledger = Arc::new(Mutex::new(vec![10, 20]));
    let for_cook = Arc::clone(&ledger);
    let _ = thread::spawn(move || {
        let mut key = for_cook.lock().unwrap();   // 厨师拿到钥匙
        key.push(30);                             // 拿着钥匙往账本里添一笔
        panic!("the cook fell over");             // 摔倒时钥匙还在手里：Rust 替他还了，并给锁贴上“出过事故”
    }).join();                                    // 厨师崩溃了，join 交回 Err，这里先不看
    let key = ledger.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("{:?}", *key);                       // [10, 20, 30]
}
```

`ledger` 是“账本”。上面这段 Rust 代码做的事，逐行看：

- 第 1 行，用 `use` 把 `Arc`、`Mutex` 和 `thread` 三样东西一次请来。花括号里套花括号是固定写法，照着抄就行。
- 第 3 行，造一个 `Mutex`，里面放一个向量（`Vec`）`[10, 20]`。这就是账本。外面套的 `Arc`，上一节讲 `Mutex` 时的那个计数器例子用过。第 4 行，给厨师复制一份“主人身份”，上一节也讲过。
- 第 5 行到第 9 行，开一个厨师线程，并且等他结束。前面的例子都是先 `let handle = …`，再 `handle.join()`。这里等完以后不用再理这个线程，所以连着写。
- 第 6 行，厨师拿到钥匙。`lock()` 交回来的 `key` 就是钥匙。`mut` 说的是“拿着它能改东西”，不加 `mut`，下一行编译器不让改。第 7 行，他往钥匙后面的账本里添了一笔：`30`。
- 第 8 行，厨师 `panic!` 摔倒了。摔倒时钥匙还在他手里。Rust 会替他把钥匙还回去，同时给这把锁贴上一张“出过事故”的条子。这就是“中毒”。
- 第 9 行，`})` 关上两样东西：`}` 关上交给厨师的那段代码，`)` 关上 `thread::spawn` 的括号。后面的 `.join()` 是等这个厨师结束。`join()` 会交回一个 `Result`，不接住它，编译器会提醒“有个结果没用上”。写 `let _ =` 是告诉编译器：我知道有结果，这次不看。
- 第 10 行，主线程去 `lock()`。钥匙是还了的，可钩子上贴着条子。所以交回来的不是干干净净的钥匙，而是带着条子的钥匙：`Err`。`unwrap_or_else(…)` 的意思是“没中毒就用正常拿到的钥匙；中毒了，就按括号里的办法办”。`or else` 是“否则”。括号里的 `into_inner()` 是揭掉条子，把里面的钥匙取出来。
- 第 11 行里 `*key` 的 `*` 是拿钥匙后面的账本。`lock()` 交回来的是钥匙，不是账本。要打印账本，就得有这个 `*`。所以打印 `[10, 20, 30]`。

进房间之前要先问一句：里面的值还能信吗？中毒只说明“有人改到一半出了事”，并没有说值一定坏了。这个例子里，`push(30)` 是一笔完整的修改。写完以后才崩溃，所以账本没问题。可要是崩溃发生在“从甲的账户扣钱、再给乙的账户加钱”这两步中间，值就是坏的。钱扣了，却没加进去。

所以面对一把中毒的锁，有三种选择：

- **跟着崩溃**：`lock().unwrap()`。看到条子就崩溃，屏幕上打印一大段报错。示例和小程序里可以接受。
- **恢复**：像上面那样用 `into_inner()` 揭掉条子拿钥匙。确认过账本没坏，再接着用。
- **重新来过**：不碰里面的值，把这次工作整个作废，从头再做一遍。拿不准值有没有坏的时候，这一种最稳妥。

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

## 进阶：大块数据：复制一份，还是交出原件

这一章一开头说过，Worker 收到的数据是“复制的一份”。那是默认情况。可要是数据很大，比如一段几分钟的录音，每发一次就复制一次，很浪费。JavaScript 为此准备了**移交**：把原件送过去，自己不再留。

```js
// JavaScript —— postMessage 默认复制一份；写进“移交清单”的就是原件
// main.js
const buffer = new ArrayBuffer(1024);     // 一块 1024 个字节的空内存
console.log(buffer.byteLength);           // 1024

const worker = new Worker("worker.js");
worker.postMessage(buffer);               // 默认：复制一份发过去，自己的还在
console.log(buffer.byteLength);           // 1024

worker.postMessage(buffer, [buffer]);     // 第二个参数是“移交清单”：把原件送过去
console.log(buffer.byteLength);           // 0
```

`ArrayBuffer` 是 JavaScript 里要来的一块空内存：只定了它有多大，里面还没放东西。`new ArrayBuffer(1024)` 要了一块 1024 个字节的，交给变量 `buffer`（缓冲区）。`byteLength` 是它身上的一个数，写着这块内存有多少个字节。字节是计量数据大小的单位，第 3 章讲过。

第一次 `postMessage(buffer)` 没有第二个参数：复制一份发过去，主线程自己的还在，所以还是 `1024`。第二次多写了一个 `[buffer]`。这个第二个参数叫移交清单，意思是“把 `buffer` 本身移交过去”。发完以后，主线程手里的 `buffer` 剩下一个空壳，`byteLength` 变成了 `0`。

Rust 的通道送走的就是原件，不用写清单：

```rust
// Rust —— 通道送走的就是原件：不复制，送走以后发送的一方就不能再用它
fn main() {
    let (tx, rx) = std::sync::mpsc::channel();
    let handle = std::thread::spawn(move || {
        let received: Vec<u8> = rx.recv().unwrap();    // recv：取下一个包裹，没有就站着等
        println!("receiver: {} bytes", received.len());   // receiver: 1024 bytes
    });
    let data = vec![7u8; 1024];                       // 1024 个字节，每个都是 7
    tx.send(data).unwrap();                           // 原件跟着包裹走了，没有复制
    // println!("{}", data.len());                    // ❌ error[E0382]: borrow of moved value: `data`
    handle.join().unwrap();
}
```

想亲手试，把 `hello` 项目里的 `src/main.rs` 换成它，在 `hello` 文件夹里运行 `cargo run`。它自己会结束。上面这段 Rust 代码做的事，逐行看：

- 第 3 行，建一条通道。`tx` 是发送端，`rx` 是接收端。`std::sync::mpsc::channel()` 就是前面讲的 `mpsc::channel()`，这里把名字写全了：`std::sync::mpsc` 这一串是它的全名。
- 第 4 行到第 7 行，开一个线程，把接收端 `rx` 交给它。方向和前面的例子相反：主线程送，新线程收。`move` 只搬闭包里用到的变量：闭包里用到了 `rx`，没用到 `tx`，所以 `tx` 还留在主线程。
- 第 5 行，`rx.recv()` 是“取下一个包裹”。它和 `for received in rx` 不同：只取一个。传送带上有就拿，没有就站着等。收到的存在 `received`（收到的东西）里。
- 第 8 行，`vec![7u8; 1024]` 的意思是“1024 个 7 组成的向量”。`7u8` 是“数字 7，类型是 `u8`”，把类型贴在数字后面。中间的分号读作“重复”：这样的 7 重复 1024 次。`u8` 是一种整数，一个正好占一个字节。
- 第 9 行，`tx.send(data)` 把它送进通道。所有权跟着包裹一起走了，没有复制。所以新线程收到的是 `1024` 个字节。
- 第 10 行被注释掉了。送走以后再想打印 `data.len()`，编译器会报 `E0382`。把开头的 `//` 去掉，运行 `cargo run` 就能看到。它和前面 `move` 那一节是同一种错：`data` 已经不归主线程了。看完把 `//` 加回去。
- 第 11 行，`handle.join()` 等新线程收完、打印完。没有它，主线程可能先结束，那句 `receiver: …` 就打印不出来。

两边做的是同一件事：不复制，把原件交给对方，自己从此不能再用。区别在于，JavaScript 里你得记得写移交清单，忘了就悄悄多复制一次。Rust 里默认就是移交。想留一份副本，得像第 7 章那样明明白白地写 `data.clone()`。

有一个例外：整数这类小东西。它们是第 7 章讲过的 `Copy` 类型。送出去的时候，Rust 会自动复印一份，原件还在你手里。所以送走一个 `i32` 以后，原来的变量照样能用。`Vec`、`String` 这些不是 `Copy` 类型，送出去就是交原件。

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

## 进阶：这一章常见的三个错误

这一章的报错，多半出在“几个线程改同一个值”上。下面三个，几乎人人都会遇到一次。前两个编译器会告诉你，第三个编译器不管，要靠自己认出来。

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。看完把它换下来，再换下一段。第一行中文注释可以不打。不打的话，报错里的行号各减 1。前两段编译不过，程序根本不会运行。第三段能编译，可是会卡住，到那里再说怎么停。

### 错误一：只套了 `Arc`，忘了 `Mutex`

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

编译器报的错不长，全文是这样的：

```text
error[E0594]: cannot assign to data in an `Arc`
 --> src/main.rs:8:9
  |
8 |         *counter_for_worker += 1;
  |         ^^^^^^^^^^^^^^^^^^^^^^^^ cannot assign
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Arc<i32>`
```

按三处来看：

- **结论**（第一行）：不能给 `Arc` 里面的数据赋值。`assign` 是“赋值”。
- **地点**（第二行）：`src/main.rs:8:9`，第 8 行、第 9 个字符。第 8 行开头有 8 个空格，所以第 9 个字符正是那个 `*`。
- **箭头**（第五行）：指着 `*counter_for_worker += 1` 这一整句。后面那句 `cannot assign` 还是“不能赋值”。

最后一行 `help` 说了原因：想隔着指针去改一个值（`modify through a dereference`），得有 `DerefMut` 这张能力清单。它的意思是“允许隔着指针改东西”。`Arc<i32>` 没有它。

- **为什么错**：`Arc` 只做一件事，让几个线程同时拿着同一个值。它不管谁能改这个值，更不排队。这个例子只开了一个线程，看不出危险。要是再开一个线程，两个同时加一，就成了数据竞争。所以编译器从一开始就不让改。
- **怎么改**：在里面再套一层 `Mutex`。`Arc` 管“大家共用”，`Mutex` 管“排队改”。一共改四处：
  1. `use std::sync::Arc;` 换成 `use std::sync::{Arc, Mutex};`
  2. `Arc::new(0)` 换成 `Arc::new(Mutex::new(0))`
  3. 第 8 行换成 `*counter_for_worker.lock().unwrap() += 1;`
  4. 最后一行换成 `println!("{}", *counter.lock().unwrap());`。套了 `Mutex` 以后，得先拿钥匙才能读。
- **改完的结果**：运行 `cargo run`，打印 `1`。第 8 行拿了钥匙就用，没存进变量，所以这条语句一做完，钥匙就放回去了。要是像前面计数器例子那样，把钥匙存进一个变量，它就活到那对花括号结束。

### 错误二：把 `Rc` 交给了线程

前面说过，拿 `Rc<RefCell<i32>>` 给几个线程共用，编译器会拦住你。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：把 Rc 交给了线程
use std::{cell::RefCell, rc::Rc, thread};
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

这次的报错很长，有二十多行。只留最重要的几行，中间用 `...` 省略：

```text
error[E0277]: `Rc<RefCell<i32>>` cannot be sent between threads safely
   --> src/main.rs:6:32
    |
  6 |       let handle = thread::spawn(move || {
    |                    ------------- ^------
    |  __________________|_____________within this `{closure@src/main.rs:6:32: 6:39}`
...
    = help: within `{closure@src/main.rs:6:32: 6:39}`, the trait `Send` is not implemented for `Rc<RefCell<i32>>`
```

按三处来看：

- **结论**（第一行）：`Rc<RefCell<i32>>` 不能安全地在线程之间传递。`sent` 是“送”。
- **地点**（第二行）：第 6 行、第 32 个字符，正是 `move` 这个词。`move` 本身没写错。编译器只是在这里发现：交给新线程的东西里，有一个 `Rc`。
- **箭头**：`-------------` 指着 `thread::spawn`，`^------` 指着 `move ||`。中间那行带 `closure` 的英文先不用管。

最后一行 `help` 说了原因：`Rc<RefCell<i32>>` 没有 `Send` 这张能力清单。`Send` 的意思是“这个类型的值可以交给别的线程”。中间省略的那几行指向 Rust 标准库自己的源文件，路径每台电脑都不一样，不用看。

- **为什么错**：`Rc` 身上也记着“现在有几人在用”。可它数数的方式不安全。几个线程同时去改这个数，就可能少算一次。所以编译器不许 `Rc` 离开原来的线程。
- **怎么改**：换成线程安全的那一对，`Rc` 换成 `Arc`，`borrow_mut()` 换成 `lock()`。一共改五处：
  1. `use` 那一行换成 `use std::{sync::{Arc, Mutex}, thread};`。花括号里套花括号是固定写法，照着抄就行。
  2. `Rc::new(RefCell::new(0))` 换成 `Arc::new(Mutex::new(0))`
  3. `Rc::clone(&counter)` 换成 `Arc::clone(&counter)`
  4. 第 7 行换成 `*counter_for_worker.lock().unwrap() += 1;`
  5. 最后一行换成 `println!("{}", *counter.lock().unwrap());`
- **改完的结果**：运行 `cargo run`，打印 `1`。改完的程序，和错误一改完的差不多是同一个。

### 错误三：程序卡住了，也不报错

前两个错误，编译器都拦住了。这一个它拦不住：代码能编译，可一运行就永远卡住。这一段写错了。看它错在哪：

```rust,ignore
// Rust —— ❌ 这段代码能编译，可一运行就永远卡住
use std::{sync::{Arc, Mutex}, thread};
fn main() {
    let counter = Arc::new(Mutex::new(0));
    let key = counter.lock().unwrap();          // 主线程：拿了钥匙，一直攥着
    let worker_counter = Arc::clone(&counter);
    let handle = thread::spawn(move || {
        *worker_counter.lock().unwrap() += 1;   // 厨师：在门口等钥匙，永远等不到
    });
    handle.join().unwrap();                     // 主线程：攥着钥匙等厨师干完，永远等不到
    println!("{}", *key);                       // 想等厨师干完再打印，可永远到不了这一行
}
```

真想看看它卡住的样子，就把它换进 `src/main.rs`，运行 `cargo run`。

- cargo 会先打印三行英文：`Compiling`、`Finished`、`Running`，意思是“正在编译”“编译完成”“正在运行”。
- 然后屏幕上就不动了。这个程序自己一个字都没打印，光标一直闪。等它多久都没用。
- 在终端里按 Ctrl+C，程序马上停下，回到提示符。屏幕上可能多出几行字，不用管。

这叫**死锁**（deadlock）：两个线程你等我、我等你，谁也等不到。程序不报错，也不结束。

- **为什么错**：第 5 行主线程拿了钥匙，存进 `key`。`key` 要一直活到 `main` 的结尾，钥匙就一直在主线程手里。第 8 行，厨师在门口等钥匙。第 10 行，主线程攥着钥匙，又在等厨师干完。两边都在等对方先动。
- **怎么改**：把第 5 行挪到第 10 行的后面。主线程先 `join()`，等厨师干完，再拿钥匙、打印。改完运行，打印 `1`，程序自己结束。记住一条规矩：手里有钥匙的时候，不要去等别人。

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

<details>
<summary><strong>🏋️ 练习：用通道派活</strong>（点击展开）</summary>

**挑战**：主线程把一列数交给一个工人线程翻倍，再把成品收回来。两边只靠通道传消息，不共用任何值。

1. 在 `hello` 项目里做。提示符的最后要是 `hello`，不是的话先 `cd hello`。把 `src/main.rs` 换成下面的骨架。骨架里没有要打的中文注释，照着打就行。把第 3 行和第 10 行的两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。
2. 先看懂骨架：
   - 第 2 行，建了一条通道，派活儿用。`job_tx` 是发送端，`job_rx` 是接收端。
   - 第 3 行是一个空位。它要建的是另一条通道，送成品用。`done_tx` 是它的发送端，`done_rx` 是接收端。
   - 第 4 行到第 8 行，开工人线程。`std::thread::spawn` 括号里的 `move || { … }` 是交给工人的代码。`move` 的意思是：工人要用的 `job_rx` 和 `done_tx`，都交给他自己带着。
   - 第 5 行到第 7 行，工人每收一个数，就乘 2，用 `done_tx` 发回去。`.unwrap()` 的意思是“发送失败了就崩溃”。这里不会失败，照着写就行。
   - 第 9 行，主线程把 1 到 5 一个一个送进 `job_tx`，这是派活儿。第 11 行，主线程一件一件收成品，收到一个打印一个。

```rust,ignore
fn main() {
    let (job_tx, job_rx) = std::sync::mpsc::channel();
    let (done_tx, done_rx) = /*  */;
    std::thread::spawn(move || {
        for number in job_rx {
            done_tx.send(number * 2).unwrap();
        }
    });
    for number in 1..=5 { job_tx.send(number).unwrap(); }
    /*  */;
    for result in done_rx { println!("{result}"); }
}
```

3. 提示，分两处：
   - **(1)** 第 3 行的空位，要再建一条通道，送成品用。写法和第 2 行等号右边一样。
   - **(2)** 第 10 行的空位，后面已经有一个分号。空位里只写语句本身，不要再加分号。想一想：工人收完 5 个数以后，为什么不结束？前面“通道”那一节讲过：工人的 `for` 循环，要等所有发送端都丢了才结束。主线程手里还留着一样东西。第 7 章讲过一个把它丢掉的办法。这一行自己写，写完再对照下面的参考答案。
4. 运行 `cargo run`。应该打印 `2`、`4`、`6`、`8`、`10`，各占一行，然后程序自己结束。
5. 想一想：要是忘了写 (2)，会怎样？先猜，再试。程序打印完 `2` 到 `10` 以后，一直不动，也不结束。在终端里按 Ctrl+C，让它停下。原因是：主线程手里还留着 `job_tx`，工人以为还会有活儿来，一直等。工人不结束，手里的 `done_tx` 就不会丢。主线程的最后一个循环，也就一直等。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    let (job_tx, job_rx) = std::sync::mpsc::channel();    // 派活儿的通道
    let (done_tx, done_rx) = std::sync::mpsc::channel();  // 送成品的通道
    std::thread::spawn(move || {
        for number in job_rx {
            done_tx.send(number * 2).unwrap();
        }
    });
    for number in 1..=5 { job_tx.send(number).unwrap(); }
    drop(job_tx);                                         // 活儿派完了，工人的循环才会停
    for result in done_rx { println!("{result}"); }       // 2 4 6 8 10
}
```

**关键要点**：两条通道各只有一个发送端，所以成品送来的顺序，就是活儿派出去的顺序。主线程丢掉 `job_tx`，工人的循环才会结束。工人结束时丢掉 `done_tx`，主线程的循环才会结束。两头各丢一次发送端，程序才能走到头。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：厨师没干完，厨房就关火了</strong>（点击展开）</summary>

**挑战**：这一题不用想太多，动手看一眼就行。前面“亲眼看两个厨师同时干活”里，厨师 B 一秒钟就把活干完了，厨师 A 睡了 30 秒。这次反过来：厨师 B 要干 5 秒，厨师 A 只睡 3 秒。先猜一猜：程序结束的时候，厨师 B 打印了几行？

1. 还是在 `hello` 项目里做。把 `src/main.rs` 换成下面这样，运行 `cargo run`。程序 3 秒左右就结束，不用 Ctrl+C。第一行中文注释可以不打。不打的话，下面说的行号各减 1。

```rust
// Rust —— 厨师 B 要干 5 秒，厨师 A 只睡 3 秒
fn main() {
    std::thread::spawn(|| {
        for i in 1..=5 {
            println!("cook B: working ({i})");
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    });
    println!("cook A: sleeping 3 seconds");
    std::thread::sleep(std::time::Duration::from_secs(3));
    println!("cook A: awake");
}
```

2. 逐行看一遍。第 4 行到第 7 行是厨师 B 的活。`for i in 1..=5` 是“i 从 1 数到 5，每数一次做一轮”。每一轮：打印一行，睡 1 秒。五轮下来，他要干 5 秒。第 9 行到第 11 行，厨师 A 打印一句，睡 3 秒，睡醒再打印一句。第 12 行 `main` 结束，关火。
3. 看屏幕，数一数 `cook B: working` 开头的行有几行。多半是 3 行：`(1)`、`(2)`、`(3)`。也可能是 4 行，多出的那一行是 `cook B: working (4)`。每次不一样，这很正常。但一定不到 5 行。会多出这一行，是因为两个动作撞在了同一瞬间。厨师 A 睡醒，和厨师 B 打印第 4 行，都正好在第 3 秒末尾。谁先谁后每次不一样。厨师 A 先关火，就是 3 行。厨师 B 抢先打印了，就是 4 行。
4. 想一想：为什么没打印完，程序就结束了？
5. 改一改，让厨师 B 把 5 行都打印完。改两个地方。第 3 行的开头加上 `let handle = `。再把 `handle.join().unwrap();` 加在 `println!("cook A: awake");` 的上面。再运行 `cargo run`。这次厨师 B 的 5 行都齐了，最后才打印 `cook A: awake`。程序要等 5 秒左右才结束。

<details>
<summary>🔑 参考答案</summary>

厨师 B 没打印完，程序就结束了，是因为厨师 A 先做完了。`main` 一结束，进程就关火。还没干完的厨师 B，也跟着停下。改好以后，`handle` 是厨师 B 的句柄。`handle.join()` 的意思是“等厨师 B 干完再往下走”。所以 5 行都打印了，最后才打印 `cook A: awake`。

**关键要点**：`thread::spawn` 开的线程，不会让主线程等它。`main` 返回时，整个进程结束，没干完的线程也一起停下。想等一个线程干完，用 `handle.join()`。

</details>
</details>

***
