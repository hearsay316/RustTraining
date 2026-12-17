## 练习

这一章是动手练习：题目告诉你“要做什么”，你照着要求把程序写出来。每道题下面都折叠着一份 🔑 解答。建议你先自己试着写，写不出来，或者写完了想对照一下，再点开看。

题目里会反复用到下面几个词，先认一认（看不懂没关系，每道题里还会细讲）：

> **📖 名词解释**
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器（替你检查代码的那个程序）在逐行检查；运行时是“真正开火炒菜”——程序正在跑。
> - **类型（type）**：给数据贴的“种类标签”。标签对不上，编译器就不让通过。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **所有权**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。

### 练习 1：类型安全状态机 ★★（约 30 分钟）

题目的要求：用**类型状态（type-state）模式**搭一个交通灯状态机。灯只能按 `Red → Green → Yellow → Red` 的顺序变，别的顺序根本写不出来——写了就编译不过。

先打个比方。

> **💡 生活比喻**
> 一张门票只能按固定路线换。你手里是“红灯站”的票，换票窗口只提供一种换法：交回它，领一张“绿灯站”的票。拿着“绿灯站”的票，只能换“黄灯站”的；拿着“黄灯站”的票，才能换回“红灯站”的。想拿红灯票直接换黄灯票？根本没有这个窗口。而且换票时旧票要交回去，所以同一张票谁也换不了两次。
>
> 对应到程序里：三种票是 `Red`、`Green`、`Yellow` 三个类型；交通灯 `TrafficLight<State>` 的尖括号里填着哪一种，它现在就是哪一站的“票”；“换票窗口”是只挂在某一种状态上的方法，比如 `go` 只对红灯开放。

> **📖 名词解释**
> - **状态机（state machine）**：一本“进度记录册”，记着现在做到哪一步。这里的交通灯只会处在红、绿、黄三种情况中的一种，而且只能按固定顺序变。
> - **类型状态（type-state）模式**：把“现在处在哪一步”记在类型上。每一步只配该做的几个方法，不该做的操作连编译都过不了。
> - **单元结构体（unit struct）**：一个字段都没有的结构体，比如 `struct Red;`。它不存数据，只当一个标签用。
> - **`PhantomData`**：一张不占地方的标签（零大小：一个字节都不占）。它只告诉编译器“我和尖括号里那个类型有关系”，自己什么都不存。
> - **`impl` 块**：给某个类型配方法的一段代码。

<details>
<summary>🔑 解答</summary>

看代码时带着两个问题：怎样让“红灯”只能变成“绿灯”？怎样让变过一次的灯没法再变一次？

```rust
// → std::marker::PhantomData<T>：一种“零大小”的标记类型（零大小 = 一个字节都不占）。
//   把它放进泛型结构体里，只是为了告诉编译器“我和类型参数 T 有关系”，
//   并不会真的存一个 T。
use std::marker::PhantomData;

// → Red / Green / Yellow 是三个“单元结构体”（一个字段都没有的结构体），也是零大小的。
//   它们自己什么都不装，只当类型状态的“标签”（typestate）用。
struct Red;
struct Green;
struct Yellow;

// → TrafficLight<State>：State 是一个空格，用的时候把 Red、Green、Yellow 中的一个填进去。
//   这个结构体里没有存“现在是哪种灯”的数据。处在哪个状态，只记在类型上，
//   而类型是编译期（程序还没跑、编译器在检查的时候）就查好的东西。
struct TrafficLight<State> {
    _state: PhantomData<State>,
}

// → impl TrafficLight<Red>：只给 Red 这一种状态配了 new 和 go 两个方法。
//   编译器靠这一点把关：只有红灯才调得了 go。
impl TrafficLight<Red> {
    fn new() -> Self {
        println!("🔴 Red — STOP");
        TrafficLight { _state: PhantomData }
    }

    // → go(self) -> TrafficLight<Green>：参数写的是 self，意思是把调用它的那个灯整个拿走
    //   （所有权转移了），再交回一个新状态的灯。旧的红灯已经被拿走，没法再变一次，
    //   所以不会重复转换。
    fn go(self) -> TrafficLight<Green> {
        println!("🟢 Green — GO");
        TrafficLight { _state: PhantomData }
    }
}

// → 绿灯只会一件事：caution（变黄灯）
impl TrafficLight<Green> {
    fn caution(self) -> TrafficLight<Yellow> {
        println!("🟡 Yellow — CAUTION");
        TrafficLight { _state: PhantomData }
    }
}

// → 黄灯只会一件事：stop（变红灯）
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
    let light = light.stop();        // 红灯

    // light.caution(); // ❌ 编译错误：红灯（Red）上没有 `caution` 这个方法
    // TrafficLight::new().stop(); // ❌ 编译错误：红灯（Red）上没有 `stop` 这个方法
}
```

**关键要点**：不按顺序换灯（非法转换）是编译错误，而不是运行时 panic（程序跑到一半报错停下）。也就是说，这种错误在你按下“运行”之前，就已经被编译器拦住了。

</details>

---

### 练习 2：带 PhantomData 的计量单位 ★★（约 30 分钟）

在第 4 章的**计量单位（unit-of-measure）模式**上再加几样东西：
- 支持三种单位：`Meters`（米）、`Seconds`（秒）、`Kilograms`（千克）
- 相同单位的数才能相加
- 乘法：`Meters * Meters = SquareMeters`（米 × 米 = 平方米）
- 除法：`Meters / Seconds = MetersPerSecond`（米 ÷ 秒 = 米每秒）

先打个比方。

> **💡 生活比喻**
> 记账时有个规矩：每个数字后面都写清单位。3 米加 5 米，是 8 米；可要是有人写“3 米加 5 秒”，你一眼就知道不对——单位不同的数，加在一起没有意义。米除以秒，得到的新单位是米每秒，这笔账倒是算得通的。
>
> 对应到程序里：数字是 `f64`（能存小数的类型）；写在数字“后面”的单位，是 `Meters`、`Seconds` 这些不占地方的标签类型。查单位的不是你自己，是编译器——它在编译期（看菜谱的阶段）就把单位对不上的算式拦下来了。

> **📖 名词解释**
> - **运算符重载（operator overloading）**：让自己写的类型也能用 `+`、`*`、`/` 这些符号。做法是实现 `std::ops` 里的 `Add`、`Mul`、`Div` 这些 trait（能力清单）。
> - **关联类型（associated type）**：trait 里留的一个空格，用来写明“结果是什么类型”，代码里叫 `type Output`。
> - **`#[derive]`（自动派生）**：让编译器自动替你写出某些常见能力的代码。`Debug` 让你能用 `{:?}` 打印，`Clone` 给你 `.clone()`，`Copy` 让值被复制一份，而不是被搬走。

<details>
<summary>🔑 解答</summary>

看代码时带着两个问题：怎样让“米加秒”编译不过？米乘米、米除以秒，新单位是谁算出来的？

```rust
use std::marker::PhantomData;
// → std::ops 里放着管运算符的 trait（能力清单）。给自己的类型实现它们，
//   你的类型就能用 +、*、/ 这些符号（这叫“运算符重载”）。
//   Add 对应 +，Mul 对应 *，Div 对应 /。每份清单上都有一个空格 Output，
//   用来写明“算出来的结果是哪种类型”。
use std::ops::{Add, Mul, Div};

// → 下面这些都是单位标签：单元结构体（没有字段），零大小，代表物理上的单位。
#[derive(Clone, Copy)]
struct Meters;
#[derive(Clone, Copy)]
struct Seconds;
#[derive(Clone, Copy)]
struct Kilograms;
#[derive(Clone, Copy)]
struct SquareMeters;
#[derive(Clone, Copy)]
struct MetersPerSecond;

#[derive(Debug, Clone, Copy)]
// → Qty<U>：一个“带着单位标签”的数。U 是空格，把单位标签填进去。
//   PhantomData<U> 只在编译期带着单位这条信息，程序跑起来不占任何地方。
//   编译器一看两边的单位标签是不是同一种，就能拦住单位对不上的运算。
struct Qty<U> {
    value: f64,
    _unit: PhantomData<U>,
}

// → impl<U> Qty<U>：不管单位是哪一种，都用这一个 new 来造数。
impl<U> Qty<U> {
    fn new(v: f64) -> Self { Qty { value: v, _unit: PhantomData } }
}

// → impl<U> Add for Qty<U>：给“同一种单位”实现 + 号。
//   type Output = Qty<U>：相同的单位相加，结果还是这种单位（由类型保证）。
//   单位不同的两个 Qty，U 就不是同一种类型，所以没法相加。
impl<U> Add for Qty<U> {
    type Output = Qty<U>;
    fn add(self, rhs: Self) -> Self::Output { Qty::new(self.value + rhs.value) }
}

// → impl Mul<Qty<Meters>> for Qty<Meters>：只给“米 × 米”这一种组合实现 * 号。
//   Output = Qty<SquareMeters>：米 × 米 = 平方米，换单位这件事在类型上就完成了。
impl Mul<Qty<Meters>> for Qty<Meters> {
    type Output = Qty<SquareMeters>;
    fn mul(self, rhs: Qty<Meters>) -> Qty<SquareMeters> {
        Qty::new(self.value * rhs.value)
    }
}

impl Div<Qty<Seconds>> for Qty<Meters> {
    // → 米 / 秒 = 米每秒。结果的单位是编译器在编译期按类型推出来的。
    type Output = Qty<MetersPerSecond>;
    fn div(self, rhs: Qty<Seconds>) -> Qty<MetersPerSecond> {
        Qty::new(self.value / rhs.value)
    }
}

fn main() {
    // → Qty::<Meters>::new(...)：后面的 ::<Meters> 叫 turbofish（长得像小鱼），
    //   用来明明白白地写出“把哪种单位填进空格 U”。
    let width = Qty::<Meters>::new(5.0);
    let height = Qty::<Meters>::new(3.0);
    let area = width * height; // 结果是 Qty<SquareMeters>
    println!("Area: {:.1} m²", area.value);

    let dist = Qty::<Meters>::new(100.0);
    let time = Qty::<Seconds>::new(9.58);
    let speed = dist / time;
    println!("Speed: {:.2} m/s", speed.value);

    let sum = width + height; // 单位相同，可以相加 ✅
    println!("Sum: {:.1} m", sum.value);

    // let bad = width + time; // ❌ 编译错误：Meters 和 Seconds 不能相加
}
```

对照比方：记账的规矩，就是那几行 `impl`。“米加秒”之所以编译不过，是因为加号两边根本不是同一种类型。

</details>

---

### 练习 3：基于通道的工作池 ★★★（约 45 分钟）

用通道（channel）搭一个**工作池（worker pool）**——一组等着领活干的工人。要求做到：
- 分发器（dispatcher，派活的那个人）通过通道把 `Job` 结构体（一项任务）发出去
- N 个工作线程从通道里取任务来做，做完把结果发回来（N 是几，由你自己定）
- 使用 `crossbeam-channel`（一个第三方通道库，也就是一个 crate，“包”）；要是 crossbeam 用不了，就改用 `std::sync::mpsc`（Rust 自带的通道）

先打个比方。

> **💡 生活比喻**
> 餐厅后厨。领班把订单一张张放到一个大家都能看到的订单架上；几位厨师谁有空，谁就来撕一张订单回去做，做完把菜放到出餐口。订单架上挂着一把锁：撕订单时先开锁，撕完马上锁上，然后才回自己的灶台慢慢做菜——没有人会端着整个订单架去做菜。
>
> 对应到程序里：领班是分发器，厨师是工作线程，上了锁的订单架是大家共用的任务通道，出餐口是结果通道。

> **📖 名词解释**
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **`mpsc`**：多个生产者、一个消费者的通道。往传送带上放东西的一方叫生产者，站在另一头取的一方叫消费者。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`Mutex`**：一间一次只能进一个人的房间：进去拿钥匙（加锁），出来把钥匙还回去（解锁）。
> - **阻塞（block）**：站在原地死等，一直等到有结果为止。

<details>
<summary>🔑 解答</summary>

这份解答用的是 `std::sync::mpsc`。看代码时带着两个问题：好几个工人怎样共用同一个接收端？活干完以后，工人怎样知道“可以收工了”？

```rust
// → std::sync::mpsc：Rust 自带的通道，“多生产者、单消费者”。
//   生产者是往通道里送东西的一方，消费者是站在另一头取的一方。
//   Sender（发送端）可以 clone 出好几份（所以有好几个发送端）；
//   Receiver（接收端）只有一份（所以只有一个接收端）。
//   send 是“送”，recv 是“取”，工人（线程）之间靠它们传话。
use std::sync::mpsc;
use std::thread;

struct Job {
    id: u64,
    data: String,
}

struct JobResult {
    job_id: u64,
    output: String,
    worker_id: usize,
}

fn worker_pool(jobs: Vec<Job>, num_workers: usize) -> Vec<JobResult> {
    // → mpsc::channel()：造一条通道，交回一对东西：(Sender, Receiver)，装在“元组”里。
    //   job 通道：分发器 → 工作线程；result 通道：工作线程 → 收集器。
    let (job_tx, job_rx) = mpsc::channel::<Job>();
    let (result_tx, result_rx) = mpsc::channel::<JobResult>();

    // 把接收端包进 Arc<Mutex> 里，好让几个工作线程共用它
    // → Arc<Mutex<Receiver>>：mpsc 的 Receiver 不能 clone。想让几个工人共用，
    //   就用 Arc（几个人共用一件东西）加 Mutex（一次只让一个人用），
    //   来凑出“好几个消费者”的效果。
    let job_rx = std::sync::Arc::new(std::sync::Mutex::new(job_rx));

    // 叫来几个工人（派生工作线程）
    let mut handles = Vec::new();
    for worker_id in 0..num_workers {
        // → clone Arc：让“有几人在用”的数字加一，大家共用的还是同一个 Receiver；
        //   clone Sender：再做一个发送端的副本。
        let job_rx = job_rx.clone();
        let result_tx = result_tx.clone();
        // → thread::spawn(move || ...)：新开一条操作系统（OS）线程，让它去跑后面的闭包；
        //   move 表示把闭包用到的变量的所有权一起搬进去。
        handles.push(thread::spawn(move || {
            loop {
                // 加锁 → 取任务 → 解锁：拿着锁的那段代码（临界区）很短
                // → 关键技巧：用一对花括号 { } 限定“拿着锁”的时间。
                //   拿着锁等任务（recv() 卡住）会把其他工人全都卡住，
                //   所以只在取任务的时候拿着锁，取到就走；recv() 是在拿着锁的时候做的。
                let job = {
                    let rx = job_rx.lock().unwrap();
                    rx.recv() // 停在这里等，直到取到任务，或者通道关闭
                };
                match job {
                    Ok(job) => {
                        let output = format!("processed '{}' by worker {worker_id}", job.data);
                        // → Sender::send：把值送进通道。它返回一个 Result：
                        //   接收端全都 drop（被扔掉）了，就返回 Err。
                        result_tx.send(JobResult {
                            job_id: job.id,
                            output,
                            worker_id,
                        }).unwrap();
                    }
                    Err(_) => break, // 通道关闭了 — 收工
                }
            }
        }));
    }
    // → drop(result_tx)：扔掉收集端手里的那份发送端副本。等所有工作线程手里的发送端
    //   也都 drop 了，result_rx 那边的循环才会结束（通道关闭了）。
    drop(result_tx); // 扔掉我们这份，这样工作线程结束后，结果通道就会关闭

    // 分发任务
    let num_jobs = jobs.len();
    for job in jobs {
        job_tx.send(job).unwrap();
    }
    // → drop(job_tx)：关上任务通道。工作线程的 recv() 收到 Err 以后，就退出循环。
    drop(job_tx); // 关闭任务通道 — 工作线程把手头的活干完后收工

    // 收集结果
    let mut results = Vec::new();
    // → for result in result_rx：Receiver 也能当迭代器用（一条传送带，每次吐出一件）。
    //   等到通道关闭（所有 Sender 都 drop 了）、传送带上也空了，循环才结束。
    for result in result_rx {
        results.push(result);
    }
    assert_eq!(results.len(), num_jobs);

    // → JoinHandle::join()：站在这里等线程干完活，返回 Result（线程 panic 了就是 Err）。
    for h in handles { h.join().unwrap(); }
    results
}

fn main() {
    // → (0..20).map(...).collect()：用迭代器造出任务列表。
    let jobs: Vec<Job> = (0..20).map(|i| Job {
        id: i,
        data: format!("task-{i}"),
    }).collect();

    let results = worker_pool(jobs, 4);
    for r in &results {
        println!("[worker {}] job {}: {}", r.worker_id, r.job_id, r.output);
    }
}
```

> **📖 名词解释**
> - **`Sender` / `Receiver`**：通道的发送端和接收端。
> - **临界区（critical section）**：一次只许一个线程进去的那段代码。
> - **引用计数**：`Arc` 上记着的那个“现在有几人在用”的数。
> - **`JoinHandle`**：`thread::spawn` 交回的一张凭证，拿它可以等这个工人（线程）干完活。

对照比方：上了锁的订单架，就是 `Arc<Mutex<Receiver>>` 包着的那个接收端；花括号里“加锁、取任务”的那一小段，就是“开锁、撕订单、马上锁上”。

</details>

---

### 练习 4：高阶组合器管道 ★★（约 25 分钟）

题目的要求：创建一个 `Pipeline` 结构体，把一个个转换像接水管一样一节一节接起来。它要支持两个方法：`.pipe(f)` 用来接上一节（添加一个转换），`.execute(input)` 用来放水（把输入值放进去，流完整条链）。

先打个比方。

> **💡 生活比喻**
> 工厂流水线。一件原料从第一站进去，每一站都对它加工一下，再传给下一站，最后出来的是成品。想多一道工序，就再接一节。
>
> 对应到程序里：流水线是 `Pipeline`；每一站是一道工序，也就是一个闭包（可以存起来、以后再调用的小函数）；`.pipe(f)` 是接上一站；`.execute(input)` 是把原料放进去，让它从头到尾走一遍。

> **📖 名词解释**
> - **转换（transform）**：把一个值变成另一个值的加工步骤。这题里每个转换都是“进来一个 T，出去一个 T”，类型不变。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **高阶函数（higher-order function）**：把函数（闭包）当东西传来传去的函数——当参数收进来，或者存起来以后再调用。
> - **组合器（combinator）**：专门用来“把函数拼起来”的函数。`.pipe(f)` 接下一个转换、把它接到管道上，就是一个组合器。

<details>
<summary>🔑 解答</summary>

看代码时带着两个问题：几个类型各不相同的闭包，怎样才能装进同一个列表？`.pipe()` 为什么每次都把 `Pipeline` 交回来？

```rust
struct Pipeline<T> {
    // → Vec<Box<dyn Fn(T) -> T>>：一个列表，装着一串“类型被抹掉了”的闭包。
    //   dyn Fn 是 trait 对象（调用时动态分发：用到的时候再查它到底是谁），
    //   Box 把它放到堆（仓库）上。
    //   Fn 表示这种闭包对外面的变量只做“只读借用”，可以反复调用。
    transforms: Vec<Box<dyn Fn(T) -> T>>,
}

// → T: 'static 约束：要求 T 里面不带着“活不到程序结束”的引用，
//   因为 Box<dyn Fn> 默认要求 'static，闭包得能想活多久就活多久。
impl<T: 'static> Pipeline<T> {
    fn new() -> Self {
        Pipeline { transforms: Vec::new() }
    }

    // → pipe(mut self, ...) -> Self：把 self 拿走，再交回来，这样才能一句接一句地链式调用（builder 风格）。
    //   impl Fn(T)->T + 'static：接受任意满足约束的闭包。
    fn pipe(mut self, f: impl Fn(T) -> T + 'static) -> Self {
        // → Box::new(f)：把闭包装进 Box，变成 trait 对象，这样大家类型统一了，才能存进同一个 Vec。
        self.transforms.push(Box::new(f));
        self
    }

    fn execute(self, input: T) -> T {
        // → into_iter().fold(init, f)：fold 把每个转换依次用一遍，
        //   上一步的输出当作下一步的输入，这样一节一节就串成了管道。
        //   into_iter 把 Vec 整个拿走，好取得里面闭包的所有权。
        self.transforms.into_iter().fold(input, |val, f| f(val))
    }
}

fn main() {
    // → 链式调用：每一步 pipe 都交回 Pipeline，最后 execute 才真正开跑。
    let result = Pipeline::new()
        .pipe(|s: String| s.trim().to_string())
        .pipe(|s| s.to_uppercase())
        .pipe(|s| format!(">>> {s} <<<"))
        .execute("  hello world  ".to_string());

    println!("{result}"); // >>> HELLO WORLD <<<

    // 数值管道：
    let result = Pipeline::new()
        .pipe(|x: i32| x * 2)
        .pipe(|x| x + 10)
        .pipe(|x| x * x)
        .execute(5);

    println!("{result}"); // (5*2 + 10)^2 = 400
}
```

> **📖 名词解释**
> - **trait 对象（`dyn Fn`）**：给闭包套上的一个统一“外壳”。闭包和闭包的类型各不相同，本来没法放进同一个列表；套上这层“我会做 `Fn` 清单上的事”的外壳以后，外面看到的就是同一种类型。
> - **动态分发（dynamic dispatch）**：编译时先不定，等程序跑起来、调用的时候再查“外壳里面到底是哪一个闭包”。
> - **类型擦除（type erasure）**：套上外壳以后，外面只看得出“它是一个 `Fn`”，看不出它原来是哪一种闭包。
> - **装箱（boxing）**：用 `Box` 把东西放到堆（仓库）上。
> - **`'static`**：一个“能活到程序结束”的标记。说闭包满足 `'static`，意思是它没有借用那些活不到最后的局部数据。

**附加**：这道题的管道里，每一站进出的都是同一种类型。要是想让一条通用的管道在站点之间改变类型，就得换一种设计——每个 `.pipe()` 都交回一个新的 `Pipeline`，它的输出类型和原来不一样（这需要更高明的泛型管道功夫）。

</details>

---

### 练习 5：用 thiserror 设计错误层级 ★★（约 30 分钟）

题目：为一个处理文件的程序设计一套错误类型层级。这个程序可能在三个时候出错：读文件时（I/O）、解析文件内容时（JSON 和 CSV 两种格式）、检查数据时（校验）。要求用 `thiserror` 来设计，并演示 `?` 传播，也就是演示怎样用 `?` 把错误一层层往上报。

先打个比方。

> **💡 生活比喻**
> 把这个程序想成一位帮老师整理作业的同学。他做事分三步：先从柜子里把作业本拿出来（读文件）；再把本子上的内容看懂（解析）；最后检查内容合不合要求（校验）。
>
> 哪一步出了问题，他都不自己处理，而是填一张“出错单”往上交。出错单的格式是统一的，上面有几个勾选框：拿不到本子、JSON 看不懂、CSV 出了错、内容不合要求。收到单子的人只要看勾的是哪一格，就知道是哪一类问题。
>
> 对应到程序里：出错单是错误类型 `AppError`，它是一个枚举（“多选一”的盒子）；勾选框是它的几种情况（变体）；“一出错就填单上交”，就是 `?` 运算符做的事。

> **📖 名词解释**
> - **错误层级**：把一个程序里各种各样的错误，归进同一个错误类型里，一种错误算一种情况。
> - **`thiserror`**：一个 crate（包），专门帮你写错误类型。你只要写一个枚举、标上几行说明，剩下的实现它替你写好。
> - **`?` 运算符**：写在一个可能出错的操作后面。操作成功了，就取出结果接着往下走；失败了，就把错误交给外层函数，自己提前从当前函数返回。
> - **传播**：错误不在出事的地方处理，而是一层一层往上报。
> - **I/O**：输入 / 输出，也就是读文件、写文件这类和外界打交道的操作。
> - **解析（parse）**：把一段文字按格式读懂，变成程序里能用的数据。
> - **JSON / CSV**：两种常见的文字格式。JSON 常用来存配置；CSV 是用逗号分开的一行行表格数据。
> - **校验（validation）**：检查数据合不合要求。
> - **枚举（enum）与变体（variant）**：枚举是“多选一”的盒子，变体是盒子里的一种情况。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：出错单上有哪几种情况？哪些情况能靠 `#[from]` 自动换过来，哪些要自己动手造？

```rust,ignore
// → thiserror::Error：一个派生宏（会写代码的代码，像印章）。在枚举上盖一下，
//   它就替你写好两份实现：std::error::Error（标准库给“错误”定的能力清单）
//   和 Display（把自己变成一行文字，给人看）。
//   #[error("...")] 规定这种情况显示成什么文字。文字里可以写 {字段名} 或 {0} 这样的占位，
//   把变体里装的数据填进去。
use thiserror::Error;

#[derive(Error, Debug)]
// → AppError：这个程序的“出错单”。它是枚举（“多选一”的盒子），下面四种情况只会出现其中一种。
pub enum AppError {
    // → #[error("I/O error: {0}")]：显示时把 {0} 换成这个变体里第 0 个数据。
    //   Io(...) 这种括号里直接放数据、不起名字的变体，叫元组变体，里面的数据按位置编号，从 0 开始。
    #[error("I/O error: {0}")]
    // → #[from]：让派生宏自动写好 From<io::Error> for AppError
    //   （意思是 io::Error 能转换成 AppError）。有了它，? 就能把 io::Error 换成 AppError::Io。
    Io(#[from] std::io::Error),

    #[error("JSON parse error: {0}")]
    // → Json：同样的写法。#[from] 让 serde_json::Error（解析 JSON 时出的错）能自动换成 AppError::Json。
    Json(#[from] serde_json::Error),

    // → Csv { line: usize, message: String }：给数据起了名字的变体，叫命名字段变体。
    //   {line}、{message} 按字段名把数据填进显示的文字里。
    #[error("CSV error at line {line}: {message}")]
    Csv { line: usize, message: String },

    // → Validation 也是命名字段变体：记下是哪个字段（field）、因为什么原因（reason）没通过校验。
    #[error("validation error: {field} — {reason}")]
    Validation { field: String, reason: String },
}

// → read_file：读文件这一步。返回类型是 Result<String, AppError>：成功时是一段文字，失败时是一张本程序的出错单。
fn read_file(path: &str) -> Result<String, AppError> {
    // → ? 的做法：结果是 Ok，就取出里面的值接着走；结果是 Err，就靠 #[from] 准备好的转换
    //   把 io::Error 换成 AppError::Io，然后立刻带着它从本函数返回。
    Ok(std::fs::read_to_string(path)?) // 出错时：io::Error 通过 #[from] 换成 AppError::Io
}

// → parse_json：解析 JSON 这一步。serde_json::from_str 把一段 JSON 文字读成程序能用的数据。
fn parse_json(content: &str) -> Result<serde_json::Value, AppError> {
    Ok(serde_json::from_str(content)?) // 同理：serde_json::Error 换成 AppError::Json
}

// → validate_name：校验这一步。要检查的是数据里名叫 "name" 的那一项。
fn validate_name(value: &serde_json::Value) -> Result<String, AppError> {
    // → 校验规则一：必须有一项叫 "name"，而且它必须是一段文字（字符串）。
    // → serde_json::Value::get：按名字去找那一项，返回 Option<&Value>：找到是 Some，没找到是 None。
    // → and_then：接着上一步往下做。上一步是 None，结果就还是 None；是 Some，就把里面的值交给后面的小函数处理。
    // → as_str：看这个值是不是文字。是，就给出 Some(这段文字)；不是，就给出 None。
    let name = value.get("name")
        .and_then(|v| v.as_str())
        // → ok_or_else：把 Option 换成 Result。有值就是 Ok(值)；是 None，就运行括号里的闭包，
        //   现造一个错误放进 Err。这里造的是一条校验错误："name" 必须是字符串。
        //   其中的 .into()：把文字 "name" 转成 String。
        .ok_or_else(|| AppError::Validation {
            field: "name".into(),
            reason: "must be a non-null string".into(),
        })?;

    // → 校验规则二：name 不能是空字符串。这一条没有现成的错误可以换，所以要自己动手造一个 Validation 错误返回。
    if name.is_empty() {
        return Err(AppError::Validation {
            field: "name".into(),
            reason: "must not be empty".into(),
        });
    }

    // → name 是借来的文字（&str）。to_string() 给它复制一份，变成归本函数所有的 String，才能装进 Ok 返回。
    Ok(name.to_string())
}

// → process_file：用 ? 把三个可能失败的步骤串起来——读文件、解析 JSON、校验。
//   哪一步出了错，错误都换成同一种类型 AppError 再往上报。
fn process_file(path: &str) -> Result<String, AppError> {
    let content = read_file(path)?;
    let json = parse_json(&content)?;
    let name = validate_name(&json)?;
    Ok(name)
}

fn main() {
    // → match：把 Result 这个“成功或失败”的盒子打开，成功、失败两种情况都明明白白写出来怎么处理。
    //   eprintln! 和 println! 类似，但它把文字打印到“错误输出”，专门用来显示报错信息。
    match process_file("config.json") {
        Ok(name) => println!("Name: {name}"),
        Err(e) => eprintln!("Error: {e}"),
    }
}
```

> **📖 名词解释**
> - **派生宏（derive macro）**：宏是“会写代码的代码”，像印章，编译之前替你盖出一段代码。派生宏是你在类型上写一行 `#[derive(...)]`，它就替你写好某些实现。
> - **`Display`**：一张能力清单（trait），上面只有一件事：把自己变成一行文字，给人看。
> - **`Error`**：标准库给“错误”定的能力清单。
> - **`From` / `#[from]`**：`From` 是一张能力清单，上面只有一件事：把别的类型转换成自己。`#[from]` 是让派生宏替你写好这个转换的标注。
> - **元组变体（tuple variant）**：括号里直接放数据、不起名字的变体，里面的数据按位置编号，从 0 开始。
> - **命名字段变体**：括号里的数据都起了名字的变体。
> - **`Option`**：盒子里可能有、也可能没有：有就是 `Some`，没有就是 `None`。
> - **闭包**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。
> - **`eprintln!`**：和 `println!` 类似，但把文字打印到“错误输出”，专门用来显示报错信息。

回头对照比方：`AppError` 是出错单，`Io`、`Json`、`Csv`、`Validation` 是四个勾选框。`#[from]` 像提前登记好的换单规则：下层交来的是别家格式的单子（`io::Error`、`serde_json::Error`），一见到就自动换成我们这种单子的对应一格。校验错误没有现成的单子可换，所以 `validate_name` 里是自己动手造了一个 `Validation` 再返回。

有一处要留意：参考答案只定义了 `Csv` 这一种情况，没有写解析 CSV 的函数，所以后面的代码里不会出现它。

</details>

---

### 练习 6：带关联类型的泛型 Trait ★★★（约 40 分钟）

题目：设计一个 `Repository<T>` trait（能力清单），里面带有关联的 `Error` 和 `Id` 类型。然后写一个把数据存在内存里的版本来实现它，并演示编译期类型安全。

先打个比方。

> **💡 生活比喻**
> 想一个寄存处。不管是学校门口的小寄存柜，还是车站的大件寄存中心，柜台对顾客的服务规矩都一样：存入一件东西，领一张号牌；凭号牌取回东西；不要了就凭号牌注销。顾客不用关心柜台后面是柜子还是仓库。
>
> 这份服务规矩，就是 `Repository` trait。每一家寄存处来挂牌营业时，都要交一张登记表，把三个空格填上：寄存的是什么东西、号牌用什么样式、出了问题时用什么格式的告示。
>
> 对应到程序里：一家具体的寄存处，是一个类型（参考答案里是 `InMemoryUserRepo`）；登记表，就是代码里 `impl Repository for ...` 那一段；表上的三个空格，就是关联类型 `Item`、`Id`、`Error`。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **泛型（generic）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **关联类型（associated type）**：写在 trait 里的空格，写法是 `type 名字;`。哪个类型来实现这份清单，就由它来填。
> - **内存存储**：数据只放在程序运行时的内存里，不写进文件。程序一关，数据就没了。
> - **编译期类型安全**：编译期是程序还没跑、编译器在检查的时候。类型安全是说：类型对不上的代码，编译器直接拦下，不让它变成能运行的程序。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：三个空格是在哪里填上的？泛型函数 `create_and_fetch` 为什么对任何一种 `Repository` 都能用？

```rust
use std::collections::HashMap;

// → Repository 这份能力清单上留了三个空格（关联类型，associated types）：
//     Item：存的是什么东西；Id：编号用什么类型；Error：出错时用什么类型表示错误。
//   空格要等某个类型来实现这份清单时才填上。
//   空格写在清单上，所以一个类型只能为这个 trait 提供一种实现。
//   （尖括号里的泛型参数不一样：同一个类型可以往里填不同的答案，提供多种实现。）
trait Repository {
    type Item;
    type Id;
    type Error;

    // → 方法签名里的 Self::Item、Self::Id、Self::Error，指的就是“实现时填进去的那几个类型”。
    //   get 的返回类型是 Result<Option<&Self::Item>, Self::Error>，从里往外读：
    //   Option 表示“可能找不到这个东西”；
    //   & 表示只是借来看一看，不用复制一份（clone）；
    //   最外面是 Result：查询也可能出错，错误类型就是填进去的 Error。
    //   insert：存入一件东西，成功时返回它的编号；delete：按编号删除，返回的 bool 表示有没有删掉东西。
    fn get(&self, id: &Self::Id) -> Result<Option<&Self::Item>, Self::Error>;
    fn insert(&mut self, item: Self::Item) -> Result<Self::Id, Self::Error>;
    fn delete(&mut self, id: &Self::Id) -> Result<bool, Self::Error>;
}

// → 要存的东西：一个用户，有名字和邮箱。
// #[derive(Debug, Clone)]：让 User 能用 {:?} 打印出来（Debug），也能复制一份（Clone）。
#[derive(Debug, Clone)]
struct User {
    name: String,
    email: String,
}

// → 一个把用户存在内存里的“寄存处”。它靠一本登记簿（HashMap）来记：每行是“编号 → 用户”。
struct InMemoryUserRepo {
    // → HashMap<u64, User>：键值存储。键是 u64 类型的编号，值是 User。
    data: HashMap<u64, User>,
    // → next_id：下一个新用户该用的编号。每存进一个用户，它就加 1。
    next_id: u64,
}

impl InMemoryUserRepo {
    // → new()：造一个空的寄存处。登记簿是空的，第一个编号从 1 开始。
    fn new() -> Self {
        InMemoryUserRepo { data: HashMap::new(), next_id: 1 }
    }
}

// → 下面这段是“交登记表”：InMemoryUserRepo 来实现 Repository，并把三个空格填上。
//   错误类型填的是 Infallible，因为只存在内存里的操作不会失败。
// → std::convert::Infallible：一种永远不会发生的错误类型（它是一个空枚举）。
//   写上它，等于声明“这个实现的操作绝不会失败”，所以 Result<_, Infallible> 实际上总是 Ok。
impl Repository for InMemoryUserRepo {
    // → 三个空格的答案：存的是 User，编号用 u64，错误类型是 Infallible。
    type Item = User;
    type Id = u64;
    type Error = std::convert::Infallible;

    // → HashMap::get：按键查找。找到就返回 Some（里面是值的引用 &V），没找到返回 None。
    //   这里直接把它包进 Ok 交回去。
    fn get(&self, id: &u64) -> Result<Option<&User>, Self::Error> {
        Ok(self.data.get(id))
    }

    fn insert(&mut self, item: User) -> Result<u64, Self::Error> {
        // → 先领一个编号，再把 next_id 加 1，留给下一个新用户。
        let id = self.next_id;
        self.next_id += 1;
        // → HashMap::insert：存入一对“键、值”。如果这个键原来就有值，会返回旧值 Option<V>；
        //   这段代码没有使用这个返回值。
        self.data.insert(id, item);
        Ok(id)
    }

    fn delete(&mut self, id: &u64) -> Result<bool, Self::Error> {
        // → HashMap::remove：按键删除，并把删掉的旧值交回来：Option<V>。
        //   is_some() 把它变成 true 或 false：true 表示确实删除了某一项，false 表示本来就没有这个键。
        Ok(self.data.remove(id).is_some())
    }
}

// → 泛型函数：对任何一种 Repository 都能用。
//   <R: Repository>：R 是一个空格，填进来的必须是实现了 Repository 的类型。
//   函数里用 R::Item、R::Id 这样的写法，指“R 实现时填进去的那两个类型”。
fn create_and_fetch<R: Repository>(repo: &mut R, item: R::Item) -> Result<(), R::Error>
// → where 子句：在尖括号里的要求之外，再加两条要求：R::Item 和 R::Id 都要满足 Debug。
//   因为下面要用 {:?} 打印它们，而只有满足 Debug 的类型才能这样打印。
where
    R::Item: std::fmt::Debug,
    R::Id: std::fmt::Debug,
{
    // → 先存进去，拿到编号。insert 可能出错，所以加 ?：出了错就把错误原样报给调用者。
    let id = repo.insert(item)?;
    println!("Inserted with id: {id:?}");
    // → 再按编号取回来看一眼，证明刚才存的东西确实找得到。
    let retrieved = repo.get(&id)?;
    println!("Retrieved: {retrieved:?}");
    // → 返回类型里的 () 表示“成功时不带任何值，只是告诉你成了”。
    Ok(())
}

fn main() {
    let mut repo = InMemoryUserRepo::new();
    // → &mut repo：把 repo 可变地借给函数（函数要往里存东西，所以必须是可变借用）。
    //   "Alice".into()：把文字 &str 转成 String。
    create_and_fetch(&mut repo, User {
        name: "Alice".into(),
        email: "alice@example.com".into(),
    }).unwrap();
    // → unwrap()：Result 是 Ok 就继续；是 Err 就让程序停下报错（panic）。
    //   这里的错误类型是 Infallible，不会出现 Err。
}
```

> **📖 名词解释**
> - **`HashMap`**：标准库里的“登记簿”。每一行是“键 → 值”：给一个键（key），就能查到对应的值（value）。
> - **`u64`**：一种整数类型，不带负号，能表示很大的数。
> - **`#[derive(Debug, Clone)]`**：给类型盖上两个印章。`Debug` 让它能用 `{:?}` 的写法打印出来给人看；`Clone` 让它能复制一份。
> - **`Infallible`**：一种永远不会发生的错误类型。它是一个空枚举：一种情况都列不出来，所以根本造不出它的值。
> - **`where` 子句**：写在函数签名后面的“补充要求”。
> - **`usize`**：一种不带负号的整数类型，常用来表示长度和下标。
> - **panic**：程序碰到不该发生的事，直接停下来，并打印错误信息。

注意一个小地方：题目里写的是 `Repository<T>`，而参考答案的 trait 名字后面没有尖括号，“存的是什么类型”改由关联类型 `Item` 来说明。

编译期类型安全体现在哪里？`create_and_fetch` 的参数 `item` 的类型是 `R::Item`，意思是“这种仓库存的那种东西”。你要是存进去一个不属于这种仓库的东西，编译器在程序运行之前就会拦下。同样，`insert` 交回来的编号是 `R::Id`，拿它去调用 `get` 正好合适，因为 `get` 要的就是这种类型的编号。这些检查都在编译期完成，不用等到程序跑起来。

</details>

---

### 练习 7：Unsafe 的安全封装（第 11 章）★★★（约 45 分钟）

题目：编写一个 `FixedVec<T, const N: usize>`，也就是一个容量固定、分配在栈上的向量。向量（`Vec`）是一个能装很多个东西的列表，平时可以随时变长；这里要做的版本，格子的数目是定死的。

先打个比方。

> **💡 生活比喻**
> 一个正好有 N 个格子的收纳盒，格子从前往后排成一排，旁边挂一块计数牌。计数牌写着几，就表示前几个格子已经放了东西。计数牌后面的格子没人确认过，绝对不能伸手去掏。
>
> 用盒子的人只会碰到三个按钮：放一个进去、取出最后一个、看一眼已经放好的那些。伸进盒子里的危险动作全都包在按钮里面，由按钮保证每次只碰确认过的格子。
>
> 对应到程序里：收纳盒是 `FixedVec`；计数牌是 `len` 字段；“没人确认过的格子”是还没初始化的 `MaybeUninit<T>`；危险动作是 `unsafe`；按钮是对外公开的安全方法。这就是标题里说的“安全封装”：里面危险，外面安全。

**要求**（函数签名原样列出，后面是大白话解释）：

- `push(&mut self, value: T) -> Result<(), T>`：放一个值进去。盒子已经满了，就返回 `Err(value)`，把你给的东西原样还给你
- `pop(&mut self) -> Option<T>`：返回并移除最后一个元素。有元素就是 `Some`，一个都没有就是 `None`
- `as_slice(&self) -> &[T]`：把已经初始化的元素借给你用（只是借，不是拿走）
- 所有公共方法必须是安全的；所有 `unsafe` 必须用 `SAFETY:` 注释封装，也就是在 `unsafe` 旁边写上 `SAFETY:` 注释，说明为什么这里是安全的
- `Drop` 必须清理已经初始化的元素

**提示**：使用 `MaybeUninit<T>` 和 `[const { MaybeUninit::uninit() }; N]`。

> **📖 名词解释**
> - **容量**：最多能装几个。
> - **栈 / 栈分配**：栈是程序手边的“文具盒”，拿取快、空间小、用完即收。栈分配是说，格子直接放在这个文具盒里，而不是去“仓库”（堆）里另外申请地方。
> - **泛型参数 `T` 和常量泛型 `N`**：`<T, const N: usize>` 里有两个空格。`T` 填“装什么类型”；`N` 填“有几个格子”。`const` 说明 `N` 是一个编译时就定下来的数。
> - **初始化（initialize）**：在格子里真正放进去一个值。没初始化的格子里是什么，谁也说不准，不能当作一个值来用。
> - **`MaybeUninit<T>`**：标准库里的一种格子，专门表示“里面的 `T` 可能还没放进去”。它把位置占好，但不假装里面已经有东西。
> - **`unsafe`**：拆掉安全护栏的一小块地方。编译器不再替你把关，出了问题你自己负责。
> - **`Drop`**：一张能力清单，上面的事是“被扔掉之前，做最后的收拾”。一个值被扔掉（drop）时，它的 `drop` 方法会被自动调用。

<details>
<summary>🔑 参考答案</summary>

看代码时盯住一条规矩：`len` 永远等于“前 `len` 个格子都放了东西，后面的都没放”。每一条 `SAFETY:` 注释的理由，都从这条规矩来。

```rust
// → std::mem::MaybeUninit<T>：一块“可能还没初始化”的内存，可以想成一个“可能还是空的”格子。
//   它是做安全封装最基础的材料：先把位置占好，但不在里面造出 T；
//   什么时候真正把值放进去（初始化），由使用它的一方来保证；
//   确认放好以后，再用 assume_init 一类的方法把值取出来。
use std::mem::MaybeUninit;

// → <T, const N: usize>：两个空格。T 是泛型类型参数（装什么类型）；
//   N 是 const 泛型，也就是编译期就定死的常数（有几个格子）。
//   N 决定数组有多大。这个向量像本例这样当普通变量用时，格子就在栈上，而且容量固定。
pub struct FixedVec<T, const N: usize> {
    // → [MaybeUninit<T>; N]：长度为 N 的数组，也就是 N 个排成一排的格子，每个格子都可能还没初始化。
    data: [MaybeUninit<T>; N],
    // → len：计数牌。前 len 个格子已经放了东西；下标 len 和它后面的格子都还没放。
    len: usize,
}

impl<T, const N: usize> FixedVec<T, N> {
    pub fn new() -> Self {
        FixedVec {
            // → [const { MaybeUninit::uninit() }; N]：内联 const 表达式（写在方括号里的 const { ... }），
            //   用它来初始化这个数组，让每个元素都是一个未初始化的 MaybeUninit。
            //   数组本身是造好了的；说“未初始化”，指的是每个格子里还没有放真正的 T。
            data: [const { MaybeUninit::uninit() }; N],
            len: 0,
        }
    }

    // → push 返回 Result<(), T>：放成功了是 Ok(())；盒子已经满了，就把值原样还回去（Err(value)），不丢弃。
    pub fn push(&mut self, value: T) -> Result<(), T> {
        // 已经放满了：把 value 原样交还
        if self.len >= N { return Err(value); }
        // SAFETY: 执行下面这行时 len < N，所以 data[len] 没有超出数组的范围。
        // → MaybeUninit::new(value)：把 value 装进一个已经初始化的 MaybeUninit。
        self.data[self.len] = MaybeUninit::new(value);
        // → 放好以后，计数牌加 1。
        self.len += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<T> {
        // 一个都没有：交回 None
        if self.len == 0 { return None; }
        // → 先把计数牌减 1。减完以后，len 正好指着最后一个有东西的格子。
        self.len -= 1;
        // SAFETY: data[len] 已经初始化（因为减 1 之前 len > 0，也就是原来至少有一个有东西的格子）。
        // → unsafe { assume_init_read() }：把格子里的值读出来，并且把它**移动**走（值归调用者了）。
        //   它不会把格子里的旧内存清空；保证以后不再访问这个格子，是调用者的责任。返回的类型是 T。
        Some(unsafe { self.data[self.len].assume_init_read() })
    }

    pub fn as_slice(&self) -> &[T] {
        // SAFETY: 两件事保证了安全。第一，data[0..len] 都已经初始化；
        //   第二，MaybeUninit<T> 和 T 有相同的内存布局，所以能当作 T 来读。
        // → std::slice::from_raw_parts：用一个裸指针加一个长度，造出一个切片。
        //   as_ptr 取出数组第一个格子的地址；as *const T 把指针换成“指向 T”的类型。
        //   这一步是 unsafe：编译器不替你检查，必须由你保证指针有效，而且那块内存已经初始化。
        unsafe { std::slice::from_raw_parts(self.data.as_ptr() as *const T, self.len) }
    }

    // → len()：返回现在有几个元素；is_empty()：一个元素都没有时返回 true。
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
}

// → 给 FixedVec 实现 Drop 这张能力清单：FixedVec 被扔掉时，下面的 drop 方法会自动运行。
impl<T, const N: usize> Drop for FixedVec<T, N> {
    fn drop(&mut self) {
        // SAFETY: data[0..len] 都已经初始化，所以要一个一个地 drop（收拾）。
        // → 在 Drop 里必须把已经初始化的元素 drop 掉，否则会内存泄漏。
        //   assume_init_drop：在原地析构这个已经初始化的值，不把它移动出来。
        for i in 0..self.len {
            unsafe { self.data[i].assume_init_drop(); }
        }
    }
}

fn main() {
    // → FixedVec::<String, 4>：后面的 ::<> 俗称 turbofish，用来填上两个空格：T=String, N=4。
    let mut v = FixedVec::<String, 4>::new();
    // → "hello".into()：把文字 &str 转成 String。unwrap()：Result 是 Ok 就继续；
    //   这里格子还没满，push 一定成功。
    v.push("hello".into()).unwrap();
    v.push("world".into()).unwrap();
    // → assert_eq!：检查两边相等，不相等程序就停下报错（panic）。as_slice() 借出的是已经放好的两个元素。
    assert_eq!(v.as_slice(), &["hello", "world"]);
    // → pop() 取出最后一个："world"
    assert_eq!(v.pop(), Some("world".into()));
    // → 现在只剩 1 个元素
    assert_eq!(v.len(), 1);
    // 函数结束时 v 被扔掉，Drop 自动运行，清理剩下的 "hello"
}
```

> **📖 名词解释**
> - **裸指针（raw pointer）**：一个内存地址。它和借用（`&`）有点像，但编译器不替它做安全检查。
> - **切片（slice）**：借用来的一段连续的元素。
> - **内存布局（memory layout）**：一个类型的数据在内存里是怎样摆放的。
> - **析构**：一个值被扔掉之前要做的最后收拾。注释里说的“drop 一个值”，就是这件事。
> - **内存泄漏（memory leak）**：该释放的内存一直没有释放，白白占着。
> - **turbofish**：`::<>` 这种写法，中间空着，看起来像一条小鱼。它用来直接填上泛型的空格。
> - **`assert_eq!`**：检查两边相等的宏。不相等时，程序直接停下报错（panic）。
> - **`unwrap()`**：把 `Result` 打开：是 `Ok` 就取出里面的值，是 `Err` 就 panic。

三处 `unsafe` 靠的是同一条规矩：`len` 永远等于“前 `len` 个格子都放了东西，后面的都没放”。容易踩的坑在 `pop`：`assume_init_read()` 把值搬走以后，格子里的旧内容还在，只是不能再用了。保证以后不再读它，是调用者的责任。所以这道题把危险动作都包在方法里面，外面的人只能通过方法来碰格子。

</details>

---

### 练习 8：声明式宏 — `map!`（第 12 章）★（约 15 分钟）

题目：编写一个 `map!` 宏，用一对对“键、值”直接造出一个 `HashMap`，用法和 `vec![]` 类似。`vec![]` 是 Rust 自带的一个宏：把几个元素写在方括号里，它就替你造出一个列表（`Vec`）。这道题要做的 `map!` 宏和它很像，只是造出来的是 `HashMap`。

先打个比方。

> **💡 生活比喻**
> 宏是会写代码的代码，像印章。你写一句 `map! { ... }`，在编译之前，编译器就拿着这枚印章，把它盖成一段真正的代码。`map!` 这枚印章上还留着空格：你写了几对“键 => 值”，它就照着盖出几行“往登记簿里放一条”的代码。
>
> 印章上还刻着两条“对号入座”的规则。括号里什么都没写，走第一条，盖出“一本空登记簿”；写了若干对“键 => 值”，走第二条，一对盖一行。
>
> 对应到程序里：登记簿是 `HashMap`；两条规则，是 `macro_rules!` 里的两条模板；模板上的空格，是 `$key` 和 `$val`。

先看想要的效果：

```rust
// → 想要的效果：map! 宏能像 vec! 一样，直接用一对对“键 => 值”造出一个 HashMap。
let m = map! {
    "host" => "localhost",
    "port" => "8080",
};
// → HashMap::get(&k)：按键查值。查到了是 Some（里面是值的引用 &V），没有这个键就是 None。
assert_eq!(m.get("host"), Some(&"localhost"));
// → HashMap::len：返回一共有多少对“键、值”。
assert_eq!(m.len(), 2);
```

**要求**：

- 支持尾随逗号：最后一对后面多写一个逗号，照样能用
- 支持空调用 `map!{}`：一对都不写，造出一个空的 `HashMap`
- 对任何实现了 `Into<K>` 和 `Into<V>` 的类型都能工作，以达到最大灵活性。意思是：只要一种类型能变成键的类型 `K`，或者能变成值的类型 `V`，这个宏都能接受

> **📖 名词解释**
> - **`HashMap`**：标准库里的“登记簿”。每一行是“键 → 值”：给一个键（key），就能查到对应的值（value）。
> - **宏（macro）/ 声明式宏**：宏是会写代码的代码。用 `macro_rules!` 定义的宏，叫声明式宏。
> - **尾随逗号**：列表最后一项后面再写的一个逗号。
> - **`Into`**：一张能力清单，上面只有一件事：把自己变成另一种类型。一个类型“实现了 `Into<K>`”，就是说它能变成 `K`。

<details>
<summary>🔑 参考答案</summary>

看代码时带着两个问题：你写的一对对“键 => 值”，被盖成了什么代码？空着什么都不写的 `map!{}`，为什么也能用？

```rust
// → macro_rules!：用来定义“声明式宏”。做法是：把调用宏时写的样子，和一条条模板逐一比对（模式匹配），
//   选中对得上的那一条，再照着它盖出真正的代码（展开）。
//   它比 fn（函数）本事大：能在编译期生成重复的代码，还能接受个数不固定的参数。
macro_rules! map {
    // 空的情况
    // → () => {...}：花括号里什么都没写时，对上这条；盖出来的代码就是“新建一个空的 HashMap”。
    () => {
        std::collections::HashMap::new()
    };
    // 一个或多个 key => value 对（尾随逗号可选）
    // → $( ... ),+ 是“重复”的写法：括号里的样子要出现一次或多次（,+），中间用逗号隔开。
    //   $key、$val 是元变量：像模板上的空格，分别接住一对里的“键”和“值”。
    //   （:expr 的意思是：这个空格里要填的是一个表达式，也就是能算出一个值的写法。）
    //   $(,)? 表示“末尾可以再带一个逗号，带不带都行”，也就是可选的尾随逗号。
    ( $( $key:expr => $val:expr ),+ $(,)? ) => {{
        let mut m = std::collections::HashMap::new();
        // → $( ... )+：按匹配到的 key/val 对，一对盖出一行 insert 语句。
        $( m.insert($key, $val); )+
        m
    }};
}

fn main() {
    // 基本用法：
    // → 注意最后一对后面多了一个逗号（尾随逗号），照样能用。
    let config = map! {
        "host" => "localhost",
        "port" => "8080",
        "timeout" => "30",
    };
    // → len() 是 3：一共放进了 3 对。
    assert_eq!(config.len(), 3);
    // → HashMap 实现了 Index 这张能力清单，所以能用 m[k] 这种下标写法按键取值
    //   （键不存在时程序会 panic，也就是直接停下报错）。
    assert_eq!(config["host"], "localhost");

    // 空 map：
    // → 前面的类型标注说明：这本登记簿的键和值都是 String。右边一对都没写，用的是“空的情况”那条模板。
    let empty: std::collections::HashMap<String, String> = map!();
    // → assert!：括号里的条件成立就继续，不成立就 panic。is_empty() 为 true，说明登记簿是空的。
    assert!(empty.is_empty());

    // 不同类型：
    // → 键和值不必是文字：这里键、值都是整数。
    let scores = map! {
        1 => 100,
        2 => 200,
    };
    // → 下标里写 &1（整数 1 的引用）：HashMap 的下标用法，要用引用去查。
    assert_eq!(scores[&1], 100);
}
```

> **📖 名词解释**
> - **模式匹配**：把写出来的内容和一个一个“样子”比对，看对得上哪一个。
> - **展开（expand）**：宏被盖成真正代码的过程。
> - **元变量**：模板上的空格，写法是 `$名字`，用来接住调用宏时写的内容。
> - **表达式（expression）**：能算出一个值的写法，比如一个数字、一段用引号括起来的文字。
> - **`Index`**：一张能力清单，上面的事是“能用方括号下标取值”。
> - **`String`**：Rust 里最常用的一种文字类型，文字归它所有，可以变长。
> - **panic**：程序碰到不该发生的事，直接停下来，并打印错误信息。
> - **`assert_eq!` / `assert!`**：两个用来检查的宏。`assert_eq!` 检查两边相等，`assert!` 检查括号里的条件成立；不满足时程序直接停下报错（panic）。

`map!` 的两条规则是这样分工的：括号里是空的，对上第一条；写了键值对，对上第二条。第二条规则里，`$( ... ),+` 负责接住一对对“键 => 值”，`$( ... )+` 负责一对盖出一行 `insert`。容易踩的坑是下标写法 `m[k]`：键不存在时，它不会给你 `None`，而是直接 panic。不确定键在不在时，用 `get`，它会用 `None` 告诉你“没有”。

</details>

---

### 练习 9：自定义 serde 反序列化——自己写“拆包”的规矩（第 10 章）★★★（约 45 分钟）

先自己读题、想一想，再展开看解答。题目是这样的：

- 设计一个把 `Duration` 包起来的类型。`Duration` 是 Rust 自带的、表示“一段时间”的类型。
- 自己写 serde 的反序列化器，让它能把人一眼就看得懂的文字，比如 `"30s"`、`"5m"`、`"2h"`（30 秒、5 分钟、2 小时），还原成这个类型的值。
- 这个结构体还要能反着做：序列化回同样写法的文字。

题目里有不认识的词，先查一下小词典：

> **📖 名词解释**
> - **序列化 / 反序列化（serialize / deserialize）**：把东西打包成文字或字节，方便保存和运输；拆包还原。下面把它们简叫“打包”和“拆包”。
> - **serde**：Rust 里专门管打包、拆包的工具，是一个 crate（“包”）。
> - **序列化器 / 反序列化器（`Serializer` / `Deserializer`）**：serde 里真正动手打包、拆包的角色，它们知道目标格式长什么样。这一题的规矩要你自己定。
> - **JSON**：一种很常见的记数据的文字格式，用“名字: 值”一对一对地写，比如 `{ "timeout": "30s" }`。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。serde 有两张清单：`Serialize`（会打包）和 `Deserialize`（会拆包）。
> - **`Display`**：另一张能力清单，上面只有一件事：把自己变成一行文字，给人看。
> - **派生宏（derive macro）**：宏是“会写代码的代码”，像印章，编译之前替你盖出一段代码。派生宏是你在类型上写一行 `#[derive(...)]`，它就替你写好某些实现。

<details>
<summary>🔑 解答</summary>

```rust,ignore
// → serde 的两张核心 trait（能力清单）：Serialize（会打包）和 Deserialize（会拆包）。
//   这两件事平时可以交给派生宏去写；自己手动实现，就能完全控制打包和拆包的每一步。
//   这里要定的规矩是：文字（比如 "30s"）和 Duration（一段时间）怎样互相转换。
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
// → HumanDuration(std::time::Duration)：把标准库的 Duration“套个壳”，做成一个新类型。
//   后面的打包、拆包规矩，都是写在这个新类型上的。
struct HumanDuration(std::time::Duration);

impl HumanDuration {
    // → from_str：自己写的“拆文字”规则。给它一段文字，它交回 Result<Self, String>：
    //   成功（Ok）时里面是一个 HumanDuration；失败（Err）时里面是一句说明原因的话。
    fn from_str(s: &str) -> Result<Self, String> {
        // → str::trim：去掉开头和结尾的空白字符（空格之类）。
        let s = s.trim();
        if s.is_empty() { return Err("empty duration string".into()); }

        // → str::find(|c: char| !c.is_ascii_digit())：从头往后找，报告第一个“不是数字”的字符在什么位置。
        //   split_at(idx)：在这个位置把文字切成两段，得到 (数字部分, 后缀部分)。比如 "30s" 切成 "30" 和 "s"。
        //   unwrap_or(s.len())：要是整段全是数字、没找到，就拿“文字的末尾”当切分点，这样后缀是空的。
        let (num_str, suffix) = s.split_at(
            s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len())
        );
        // → str::parse::<u64>：把数字部分变成真正的整数（u64 是一种只能装非负整数的类型）。
        //   map_err：万一解析失败，把原来的错误（ParseIntError）换成一句说清楚“哪个数字不对”的话。
        //   行尾的 ?：成功就取出数字往下走；失败就把那句错误直接交回去。
        let value: u64 = num_str.parse()
            .map_err(|_| format!("invalid number: {num_str}"))?;

        // → 看后缀是哪一种，决定用什么办法造出 Duration。
        //   Duration::from_secs / from_millis：用“多少秒”/“多少毫秒”造出一段时间。
        //   写成 "s" | "sec" 的意思是：后缀是 s 或者 sec，都走这一支。最后的 other 表示“别的情况”，直接报错。
        let duration = match suffix {
            "s" | "sec"  => std::time::Duration::from_secs(value),
            "m" | "min"  => std::time::Duration::from_secs(value * 60),
            "h" | "hr"   => std::time::Duration::from_secs(value * 3600),
            "ms"         => std::time::Duration::from_millis(value),
            other        => return Err(format!("unknown suffix: {other}")),
        };
        Ok(HumanDuration(duration))
    }
}

// → 实现 Display：规定怎样把 HumanDuration 写成一行给人看的文字。打包的时候会用到它。
impl fmt::Display for HumanDuration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // → self.0：壳里包着的那个 Duration（元组结构体的第 0 个字段）。
        //   Duration::as_secs / as_millis：问它“一共多少秒”/“一共多少毫秒”。不足的零头直接舍去（截断）。
        //   下面按顺序判断：不足 1 秒 → 写成多少毫秒；正好整小时 → 写成多少小时；
        //   正好整分钟 → 写成多少分钟；其余 → 写成多少秒。
        let secs = self.0.as_secs();
        if secs == 0 {
            write!(f, "{}ms", self.0.as_millis())
        } else if secs % 3600 == 0 {
            write!(f, "{}h", secs / 3600)
        } else if secs % 60 == 0 {
            write!(f, "{}m", secs / 60)
        } else {
            write!(f, "{}s", secs)
        }
    }
}

// → 手动实现 Serialize：规定怎样打包。这里的做法是：写成一个字符串。
impl Serialize for HumanDuration {
    // → S: Serializer 是泛型（带“空格”的代码模板，用的时候把具体类型填进去）：
    //   不管是哪一种打包员，这段代码都适用。
    //   S::Ok / S::Error 是 S 的关联类型（写在能力清单里、留给实现者填的“占位类型”）：
    //   打包成功时交回什么、出错时交回什么。
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // → Serializer::serialize_str：请打包员把这串文字当作“一个字符串”写出去。
        //   self.to_string() 用到了上面的 Display，先把值变成 "30s" 这样的文字。
        serializer.serialize_str(&self.to_string())
    }
}

// → 'de 生命周期：给“借来的东西能用多久”做的标记。拆包时读进来的数据可能只是借来的，
//   'de 说明这段借用最长能维持多久。
impl<'de> Deserialize<'de> for HumanDuration {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // → 分两步：先让 serde 把输入读成一个普通的 String（行尾的 ? 表示读失败就把错误交回去），
        //   再用上面自己写的 from_str 把这串文字拆开。
        let s = String::deserialize(deserializer)?;
        // → serde::de::Error::custom：from_str 失败时给的是一句文字；custom 把这句文字
        //   包装成 serde 认得的错误类型，好往外交。
        HumanDuration::from_str(&s).map_err(serde::de::Error::custom)
    }
}

// → #[derive(Deserialize, Serialize)]：派生宏自动为 Config 实现 serde 的这两张能力清单。
//   它挨个检查字段：字段的类型是 HumanDuration，已经有我们手写的实现，直接拿来用。
#[derive(Debug, Deserialize, Serialize)]
struct Config {
    timeout: HumanDuration,
    retry_interval: HumanDuration,
}

fn main() {
    // → 这一行是一段 JSON 文字：两个名字（timeout 和 retry_interval），各配一个值（"30s" 和 "5m"）。
    //   r#"..."# 是 Rust 写长文字的一种方式，里面可以直接放引号。
    let json = r#"{ "timeout": "30s", "retry_interval": "5m" }"#;
    // → serde_json：一个懂 JSON 格式的库（crate）。from_str 按 JSON 的写法把文字拆成 Config，
    //   拆到每个字段时，自动调用上面手写的 HumanDuration 的拆包规则。
    //   unwrap()：断定一定成功，不成功就报错停下。
    let config: Config = serde_json::from_str(json).unwrap();

    // → 断言：拆出来的确实是 30 秒和 300 秒（5 分钟）。config.timeout.0 就是壳里的那个 Duration。
    assert_eq!(config.timeout.0, std::time::Duration::from_secs(30));
    assert_eq!(config.retry_interval.0, std::time::Duration::from_secs(300));

    // 来回检查一遍（文字 → 数据 → 文字，看格式有没有变）：
    // → serde_json::to_string：反着做一遍，把 Config 打包成 JSON 文字。每个字段自动调用上面手写的打包规则。
    let serialized = serde_json::to_string(&config).unwrap();
    // → 断言：打包出来的文字里，确实带着 "30s" 和 "5m"，格式和原来一样。
    assert!(serialized.contains("30s"));
    assert!(serialized.contains("5m"));
    println!("Config: {serialized}");
}
```

> **💡 生活比喻**
> 把 `Config` 想成一件拼好的模型，要寄给朋友。快递只收文字，所以你得按约定把它写成文字（`"30s"`、`"5m"`）。这是**打包**，也就是序列化。朋友收到以后，照着约定把它还原回来。这是**拆包**，也就是反序列化。
>
> serde 是定规矩的公司，它发的两张单子就是两张能力清单：`Serialize` 管怎样打包，`Deserialize` 管怎样拆包。平时写一行 `#[derive(...)]`，等于用公司现成的通用模板。可这一题的写法是自定义的（`m` 表示分钟），模板不管用，两张单子都得自己填：怎样打包，看 `impl Serialize`；怎样拆包，看 `impl Deserialize`，它会把活儿交给 `from_str`。
>
> 真正照着单子读字、写字的是 `serde_json`（一个懂 JSON 格式的 crate）。`Config` 自己的单子仍然是模板自动填的，只是填到 `timeout` 这一格时，用的是你给 `HumanDuration` 手写的那两张。

看代码时，记住三点：

- **为什么要套一层壳**：原来的 `Duration` 是标准库的，不归我们管。套一层壳，做成自己的新类型 `HumanDuration`（这就是第 3 章讲过的 Newtype 模式），才能给它写自己的打包、拆包规矩。
- **拆包分成两步**：先让 serde 把输入读成一个普通的 `String`，再交给 `from_str` 去解析。这样你亲手写的部分只管“一串文字怎样变成一段时间”，不用操心 JSON 的细节。
- **判断的顺序有讲究**：`Display` 里先看是不是整小时，再看是不是整分钟。整小时一定也是整分钟，顺序反了，2 小时就会被写成 `120m`。

</details>

### 练习 10：带超时的并发抓取器（同时催三张小票，再定个闹钟）★★（约 25 分钟）

先自己试着写，卡住了再看提示，实在写不出来再展开解答。要写的是一个 async 函数 `fetch_all`（名字的意思是“全部抓取”），要求如下：

- 用 `tokio::spawn` 派生三个任务。派生，就是把任务交给运行时，让运行时负责催它。
- 每个任务里不真的上网，而是用 `tokio::time::sleep` 等一小会儿，假装在等网络回数据（模拟网络调用）。
- 用 `tokio::try_join!` 把三个任务接在一起，一起等。
- 再把整个 `try_join!` 包进 `tokio::time::timeout(Duration::from_secs(5), ...)` 里，也就是给整件事限定 5 秒。
- 函数返回 `Result<Vec<String>, ...>`：要么成功，拿到一串字符串（`Vec<String>`）；要么返回错误。只要有任何一个任务失败，或者 5 秒到了（截止时间过期），都算失败。

**学习目标**：学会用 `tokio::spawn`、`try_join!`、`timeout` 这三样工具；还要弄懂“跨任务边界的错误传播”——派出去的任务里出了错，怎样把这个错误传回到派它的函数里。

题目里有不认识的词，先查一下小词典：

> **📖 名词解释**
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **并发（concurrency）**：一个工人在几件事之间来回切换，看起来像同时做。这里的“并发抓取”就是三件事一起往前推，而不是做完一件再做下一件。
> - **`tokio`**：Rust 里用得最多的异步运行时。运行时（也叫执行器）是负责催单的服务台，不停地推动异步任务往前走。
> - **`tokio::spawn`（派生）**：把一个任务交给服务台，让它负责催这个任务。它会马上交回一张 `JoinHandle`，相当于“取结果凭证”。
> - **`tokio::time::sleep`**：异步地等一会儿。等的时候不占着工人，别人可以接着干活。
> - **`tokio::try_join!`**：同时催几张小票，等它们全部好了才往下走；但只要有一个报错，就立刻把这个错误交出去，不再等剩下的（这叫短路，short-circuit）。
> - **`tokio::time::timeout`（超时）**：给一件事定一个截止时间（deadline，一条“最晚等到这个时候”的时间线）。到了时间还没做完，就按“没赶上”处理。
> - **`Elapsed`**：“时间到了”这个错误。
> - **`Result`**：一次操作的成功（`Ok`）或失败（`Err`）。

<details>
<summary>提示</summary>

每个派生出去的任务，返回的都是 `Result<String, _>`：成功时是一个字符串，`_` 表示“失败时是什么类型，这里先不写明”。`try_join!` 负责把三个都拆开。记得把整个 `try_join!` 包在 `timeout()` 里。要是最后拿到的是 `Elapsed` 错误，就说明你等到截止时间了：5 秒过去，事情还没全部做完。

</details>

<details>
<summary>解答</summary>

```rust,ignore
// → tokio 里管时间的工具，这里拿出三样：sleep（异步地等一会儿）、timeout（给事情套上截止时间）、Duration（一段时间）。
use tokio::time::{sleep, timeout, Duration};

// → fake_fetch：假装去抓一份数据。name 是这份数据的名字，delay_ms 是要假装等多久（单位是毫秒）。
//   它返回 Result<String, String>；这里总是交回 Ok，里面是“名字: OK”这样一句话。
async fn fake_fetch(name: &'static str, delay_ms: u64) -> Result<String, String> {
    // → 先等 delay_ms 毫秒。这是异步的等待，等的时候不占着工人。
    sleep(Duration::from_millis(delay_ms)).await;
    // → format!：把文字拼成一句话。
    Ok(format!("{name}: OK"))
}

// → fetch_all：成功时交回一串字符串；失败时交回 Box<dyn std::error::Error>，
//   意思是“装在盒子里的随便哪一种错误”。
async fn fetch_all() -> Result<Vec<String>, Box<dyn std::error::Error>> {
    // → deadline：截止时间，5 秒。
    let deadline = Duration::from_secs(5);

    // → timeout(deadline, future)：给花括号里的事情套上 5 秒的期限。
    //   期限内做完，交回 Ok(结果)；超过期限，交回 Err(Elapsed)，
    //   而且花括号里那件事会被直接扔掉（drop），没做完的部分不再做了。
    let (a, b, c) = timeout(deadline, async {
        // → tokio::spawn：派生并发任务（把任务交给服务台），马上交回一个 JoinHandle（取结果凭证）。
        let h1 = tokio::spawn(fake_fetch("svc-a", 100));
        let h2 = tokio::spawn(fake_fetch("svc-b", 200));
        let h3 = tokio::spawn(fake_fetch("svc-c", 150));
        // → try_join!：同时等这三张凭证，三张都好了才往下走；
        //   任何一张报了错，就立刻不再等别的，把这个错误交出去（短路）。
        tokio::try_join!(h1, h2, h3)
    })
    // → 这里的结果套着两层 Result，所以连用两个 ?，一个 ? 拆一层：
    //   第一个 ? 管 timeout 那一层（出错就是 Elapsed，时间到了）；
    //   第二个 ? 管 try_join! 那一层（出错就是任务出了问题）。
    .await??;

    // → a?, b?, c?：拆开里面那层 Result。每个任务的结果裹着两层：
    //   外面一层是 JoinHandle（任务 panic 时是 Err），已经交给 try_join! 去拆了；
    //   里面一层是 fake_fetch 交回的 Result，在这里用 ? 拆开。
    Ok(vec![a?, b?, c?]) // 拆开里面那层 Result
}

// → #[tokio::main]：盖在 main 上的一枚“印章”（属性宏）。它替你启动 tokio 运行时，async main 才有人催。
#[tokio::main]
async fn main() {
    // → fetch_all().await 交回 Result。unwrap()：断定它一定成功，不成功就报错停下。
    let results = fetch_all().await.unwrap();
    // → 一行一行打印三份结果。
    for r in &results {
        println!("{r}");
    }
}
```

> **💡 生活比喻**
> 你在快餐店一口气点了三份吃的，三张小票一起交到服务台（三次 `tokio::spawn`）。后厨做每一份都要一点时间（`sleep`：分别等 100、200、150 毫秒）。你不想一直等下去，所以定了 5 秒的闹钟（`timeout`）。
>
> 结局只有三种：
>
> 1. 5 秒之内三份都好了：三份结果装成一袋交给你（一个装着三个字符串的 `Vec`）。
> 2. 中间有哪一份出了问题：立刻把错误告诉你，不再等其余的（`try_join!` 短路）。
> 3. 5 秒到了还没全好：闹钟响了，得到 `Err(Elapsed)`；你手里那张“等三份”的票当场作废（传给 `timeout` 的那个 future 被 drop）。
>
> 对应到程序里：服务台是 tokio 运行时（执行器）；三张小票是三个任务；“同时等三张”是 `try_join!`；闹钟是 `timeout`，闹铃的时间是 `deadline`；每张小票的取餐凭证是 `JoinHandle`。

三点说明：

- **为什么连用两个 `?`**：`.await` 的结果套着两层 `Result`。外层问“超时了没”，内层问“任务出错了没”。一个 `?` 拆一层。
- **错误是怎样传回来的**：`try_join!` 发现哪个任务报错，就把这个错误交出来；`?` 再把它一路送出 `fetch_all`。超时的 `Elapsed` 也走同一条路。不管是哪一种错误，最后都装进同一个盒子 `Box<dyn std::error::Error>`，所以函数只需要写一种返回类型。
- **别误会 drop**：被扔掉的只是传给 `timeout` 的那一块，也就是“等结果”这件事。三个任务是之前就派出去的，不在这块里，不会跟着被扔掉。

</details>

### 练习 11：用异步通道搭一条三级管道（Async 通道管道）★★★（约 40 分钟）

这一题要用 `tokio::sync::mpsc`（tokio 提供的异步通道）搭一条管道，上面有三个工位，一个接一个：**生产者 → 转换器 → 消费者**。

1. **生产者**：把整数 `1..=20`（从 1 到 20，两头都算）一件一件发到通道 A 上。通道 A 的容量是 4。
2. **转换器**：从通道 A 上取数，把每个数变成它的平方，再发到通道 B 上。
3. **消费者**：从通道 B 上取数，收进一个 `Vec<u64>`（一个装非负整数的列表），最后把它返回。

三个工位都要做成并发运行的 `tokio::spawn` 任务。通道要用**有界**的，为的是演示**背压（back-pressure）**。最后要断言：收结果的那个 vec 等于 `[1, 4, 9, ..., 400]`。

**学习目标**：学会 `mpsc::channel`、有界通道的背压（有界背压）、带 `move` 闭包的 `tokio::spawn`；还要弄懂怎样通过关闭通道来实现优雅关闭。

先自己试着写一写，再展开看解答。题目里有不认识的词，先查一下小词典：

> **📖 名词解释**
> - **通道（channel）**：快递传送带，一头送，一头收。
> - **`tokio::sync::mpsc`**：tokio 提供的异步通道。mpsc 是“多生产者、单消费者”的缩写：好几个人可以往传送带上放东西，但站在尽头取东西的只能有一个人。
> - **生产者 / 消费者**：往传送带上放东西的一方 / 站在尽头取东西的一方。
> - **有界通道 / 容量**：传送带上最多同时放几件东西，有个上限。这个上限叫容量。
> - **背压（back-pressure）**：传送带满了，放东西的一方就得停下来等，等对面取走一件才能再放。下游慢了，上游只能跟着慢。
> - **`move` 闭包**：闭包是一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。前面写上 `move`，意思是“外面的变量我整个拿走，不只是借来看看”。
> - **优雅关闭（graceful shutdown）**：不硬把任务掐掉，而是给它一个“活干完了”的信号，让它自己正常收工。

<details>
<summary>解答</summary>

```rust,ignore
// → tokio::sync::mpsc：异步的“多生产者、单消费者”通道（好几个人放，一个人取）。
//   它和 Rust 自带的 std::sync::mpsc 不一样：这里的 send（放）和 recv（取）都是异步的，要配 .await 用。
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // → mpsc::channel(容量)：造一条有界通道，最多攒 4 件。满了以后 send 会 await（停下来等空位），这就是背压。
    //   ::<u64> 说明这条通道上运的是 u64（一种整数类型）。
    //   它交回一对值 (Sender, Receiver)：发送端和接收端。
    //   接收端写成 mut rx_a，是因为 recv（取）会改动接收端，需要可写借用。
    //   容量有上限（这里是 4），就实现了“背压”：生产者不会无限地堆积数据。
    let (tx_a, mut rx_a) = mpsc::channel::<u64>(4); // 有界 — 背压
    let (tx_b, mut rx_b) = mpsc::channel::<u64>(4);

    // 生产者
    // → tokio::spawn + move：把 tx_a 整个搬进这个异步任务（所有权归任务），让任务自己拿着发送端。
    let producer = tokio::spawn(async move {
        for i in 1..=20u64 {
            // → Sender::send：异步发送。传送带满了，就 await 等空位——背压就在这里起作用。
            tx_a.send(i).await.unwrap();
        }
        // 走到这儿任务就结束了，tx_a 被丢弃 → 通道 A 关闭
        // → tx_a 被 drop 以后，下游的 rx_a.recv() 会拿到 None（“没有了”），
        //   转换器看到 None，就知道该退出了。
    });

    // 转换器
    let transformer = tokio::spawn(async move {
        // → while let Some(val) = rx_a.recv().await：一条一条地取，取到东西就继续循环。
        //   recv 交回 Option<T>（盒子里可能有，也可能没有）：
        //   有东西是 Some(东西)；所有 Sender 都被 drop 了（通道关闭），就是 None。
        while let Some(val) = rx_a.recv().await {
            // → 取到一个数，算出它的平方，发到通道 B。
            tx_b.send(val * val).await.unwrap();
        }
        // 走到这儿任务就结束了，tx_b 被丢弃 → 通道 B 关闭
    });

    // 消费者
    let consumer = tokio::spawn(async move {
        // → results：成品箱，一开始是空的。
        let mut results = Vec::new();
        // → 同样的办法：通道 B 关闭了（拿到 None），就不再取了。
        while let Some(val) = rx_b.recv().await {
            results.push(val);
        }
        // → 把装满的成品箱交回去，它是这个任务的返回值。
        results
    });

    // → JoinHandle::await：等任务做完。结果包在 Result 里：
    //   任务正常做完是 Ok（里面是任务的返回值），任务 panic 是 Err（JoinError）。
    producer.await.unwrap();
    transformer.await.unwrap();
    // → consumer 返回的那个 Vec，通过对 JoinHandle 用 .await 取回到 main（主任务）里。
    let results = consumer.await.unwrap();

    // → 先造一份“标准答案”：把 1 到 20 每个数平方，收进一个 Vec。
    //   再断言：消费者交回来的 results 和它一模一样。
    let expected: Vec<u64> = (1..=20).map(|x: u64| x * x).collect();
    assert_eq!(results, expected);
    println!("Pipeline complete: {results:?}");
}
```

> **💡 生活比喻**
> 把这条管道想成一条流水线，上面有三个工位，中间隔着两条传送带：通道 A 和通道 B。每条传送带一次最多放 4 件。
>
> - **生产工位**：把 1 号到 20 号的零件一件一件放上传送带 A。带子满了，这一道就只能停下等，等加工工位取走一件，才能再放。这就是背压。
> - **加工工位**：从 A 上取下一件，加工（算出编号的平方），放上传送带 B。B 满了，它也要等。
> - **收货工位**：从 B 上取下加工好的零件，放进成品箱。
>
> 下班的过程也很自然：生产工位放完 20 号零件就收工，它那一头的发送口跟着关掉（`tx_a` 被 drop）。加工工位把 A 上剩下的零件取完，再取，得到“没有了”（`None`），于是也收工，B 的发送口跟着关掉。收货工位同样取到 `None`，抱着成品箱交差。没有人去喊“停”，每个工位都是看到“没有了”才自己结束的。这就是靠关闭通道实现的优雅关闭。
>
> 对应到程序里：三个工位是三个 `tokio::spawn` 任务；传送带是 `mpsc::channel::<u64>(4)` 造出来的通道，4 就是传送带上最多放的件数；“停下等”是 `send().await`；“没有了”是 `recv()` 交回的 `None`；成品箱是消费者返回的 `Vec<u64>`。

三点说明：

- **`move` 在这里很关键**：派出去的任务要自己拿着发送端，不能只是向 `main` 借，所以必须写 `move`，不写编译不过。`tx_a` 搬进任务以后，`main` 就不能再用它了（所有权已经交出去）。正因如此，生产者任务一结束，最后一份 `tx_a` 也没了，通道 A 才会关闭。
- **背压发生在 `send().await`**：通道满了，`send` 就停下来等。下游慢了，上游只能跟着慢，数据不会越堆越多。
- **优雅关闭靠的是 `None`**：`recv()` 交回 `None`，就是“活干完了”的信号。没有人去硬掐任务，任务自己看到信号就退出。

</details>

***
