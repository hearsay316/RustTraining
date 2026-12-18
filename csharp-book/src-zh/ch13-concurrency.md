## 线程安全：靠约定，还是靠类型系统保证 {#thread-safety-convention-vs-type-system-guarantees}

> **你将学到什么：** Rust 怎样在编译期就守住线程安全，而 C# 靠的是大家自觉守约定；`Arc<Mutex<T>>` 和 `lock` 有什么不同；通道（channel）和 `ConcurrentQueue` 有什么不同；`Send`/`Sync` 这两个 trait 是怎么回事；什么是作用域线程（scoped threads）；以及它和 async/await 怎么衔接。
>
> **难度：** 🔴 高级

> **深入剖析**：想了解正式项目里常用的异步写法（流处理、优雅关闭、连接池、取消安全），可以看配套的[《异步 Rust 培训》](../async-book/)（Async Rust Training）指南。
>
> **先修内容**：[所有权和借用](ch07-ownership-and-borrowing.md)，以及[智能指针](ch07-3-smart-pointers-beyond-single-ownership.md)（那一章里有一张“选 `Rc` 还是选 `Arc`”的判断流程图）。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。程序一开始只有一个工人，叫主线程（main thread）。这一章讲的，就是怎样再多叫几个工人一起干，还不把事情搞砸。
> - **线程安全（thread safety）**：好几个工人同时干活，也不会把同一份数据弄乱。
> - **数据竞争（data race）**：两个线程同时去碰同一块数据，至少有一个在改，又没有先后顺序的保证，结果要看谁先谁后，可能出错。
> - **竞态（race condition）**：两件事的先后顺序说不准，结果可能出错。它的范围比数据竞争宽：比如“检查的时候还在，用的时候已经没了”，这也算竞态。
> - **共享状态（shared state）**：几个线程都要用的同一份数据。
> - **约定（convention）**：大家说好的规矩。它只管提醒，不强制：守不守，全看每个人自己。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **作用域（scope）**：一段代码的范围，通常就是一对花括号包住的地方。出了这段范围，里面声明的变量就没了。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。
> - **类型系统（type system）**：一门语言里关于“有哪些类型、它们怎么相处”的全部规矩，加上替你检查这些规矩的机制。Rust 的所有权、借用、生命周期，都是靠它写进编译器的。
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **流处理（stream processing）**：数据像水流一样，一批一批不停地涌来，程序来一批处理一批。
> - **优雅关闭（graceful shutdown）**：程序要停下来的时候，不把做到一半的事硬扔下，而是先做完或者收好尾，再退出。
> - **连接池（connection pool）**：把已经建好的连接（比如程序和数据库之间的连接）放在一个“池子”里，反复使用，省得每次都重新建。
> - **取消安全（cancellation safety）**：一件异步的事做到一半被叫停，不会留下做了一半的乱摊子（比如数据只改了一半）。

先打个比方。

> **💡 生活比喻**
> 把一间车间想成一个程序。车间里有好几个工人（线程），共用着一块白板，上面记着大家都要用的数据。
>
> C# 的办法，是在白板旁边贴一张守则：“这上面的数不能几个人同时改。要改，先去领那支唯一的写字笔，改完马上还回去。”守则管用，可它终究只是“请大家自觉”。有人没看见守则，有人赶时间忘了，有人用了一块新白板，却不知道它也得先领笔才能改。开工之前，没有人来检查这些。等白板被写乱了（也就是程序跑起来出了错），才发现有人没守规矩。
>
> Rust 的办法，是在车间门口安排一位检查员。每个工人开工之前，要先把“我打算怎么用白板”的安排交给他看：谁只是看，谁要改，写字笔在谁手里。安排里有一丁点漏洞，他就不让开工。他检查的时候，活儿还没开始干，问题在开工前就被拦下了。
>
> 对应到程序里：工人是线程；白板是几个线程共用的数据；贴在白板旁的守则，是 C# 的“约定”；写字笔是锁；门口的检查员是编译器，他检查的时候程序还没跑，这一步叫编译期。

### C#：线程安全靠约定

> **📖 名词解释**（下面代码里会用到）
> - **`lock`**：C# 的加锁写法。`lock (lockObject) { ... }` 的意思是：花括号里的代码，同一时刻只允许一个线程执行，别人得在外面等。就像“拿到写字笔的人才能改白板”。
> - **并发集合（`ConcurrentBag`、`ConcurrentDictionary`）**：C# 自带的一类集合，里面已经替你加好了保护，几个线程同时用也不会弄乱数据。代价是能做的操作有限。
> - **`ConcurrentQueue`**：并发集合里的一种，是一个队列（排成一排，一头进、一头出）。本章拿它和 Rust 的通道作对比。
> - **`volatile`**：给变量贴的一个标签，意思是“这个值会有好几个线程同时改，每次都去读最新的值”。它只保证读到的值是新的，管不了“先检查、后使用”之间的空当，所以注释说还是可能出现竞态。
> - **线程本地存储（thread-local storage，`ThreadLocal`）**：给每个线程各发一套自己的东西，谁也不跟谁借，自然不会撞车；缺点是要自己管理。
> - **事件（event）**：C# 里的一张“登记名单”，上面记着“这件事发生时，要通知哪些方法”。`DataReceived(data)` 就是照着名单挨个通知。一个方法也没登记时，它是 `null`（什么都没有）。这些被登记的方法，C# 里叫委托（delegate）。

```csharp
// C# 的集合默认不是线程安全的
public class UserService
{
    private readonly List<string> items = new();
    private readonly Dictionary<int, User> cache = new();

    // 这样写可能出现数据竞争：
    public void AddItem(string item)
    {
        items.Add(item);  // 不是线程安全的！
    }

    // 必须自己动手加锁：
    private readonly object lockObject = new();

    public void SafeAddItem(string item)
    {
        lock (lockObject)
        {
            items.Add(item);  // 安全了，但运行时多了一笔开销
        }
        // 可是在别的地方，很容易忘记加锁
    }

    // 并发集合能帮上忙，但用处有限：
    private readonly ConcurrentBag<string> safeItems = new();
    
    public void ConcurrentAdd(string item)
    {
        safeItems.Add(item);  // 线程安全，但能做的操作有限
    }

    // 管理复杂的共享状态
    private readonly ConcurrentDictionary<int, User> threadSafeCache = new();
    private volatile bool isShutdown = false;
    
    public async Task ProcessUser(int userId)
    {
        if (isShutdown) return;  // 可能出现竞态！
        
        var user = await GetUser(userId);
        threadSafeCache.TryAdd(userId, user);  // 得靠自己记住哪些集合是线程安全的
    }

    // 线程本地存储需要小心管理
    private static readonly ThreadLocal<Random> threadLocalRandom = 
        new ThreadLocal<Random>(() => new Random());
        
    public int GetRandomNumber()
    {
        return threadLocalRandom.Value.Next();  // 安全，但全靠自己管理
    }
}

// 事件处理里潜藏着竞态
public class EventProcessor
{
    public event Action<string> DataReceived;
    private readonly List<string> eventLog = new();
    
    public void OnDataReceived(string data)
    {
        // 竞态：在“检查它是不是 null”和“调用它”之间，它可能变成 null
        if (DataReceived != null)
        {
            DataReceived(data);
        }
        // 现代 C#（6 及以后）用 DataReceived?.Invoke(data); 这种写法，缓解了“空值竞态”
        // 但底下那套“事件加委托”的模型，仍然可能让下面这个列表出现竞态
        
        // 另一处竞态：列表不是线程安全的
        eventLog.Add($"Processed: {data}");
    }
}
```

这段代码里没有哪一行语法是错的，毛病出在别处：样样都要靠你自己记着。要记得加锁，要记得哪些集合是线程安全的，线程本地存储也要自己管理。漏掉任何一处，编译器都不会提醒你，等程序跑起来出了事才知道。

### Rust：线程安全由类型系统保证

Rust 这段代码干的也是同一类活儿，可把关的人换了：不再靠程序员的记性，而是靠类型。先用几个比方认识代码里的新面孔。

> **💡 生活比喻**
> 还是那间车间，这一回规矩省心多了。
>
> **`Mutex`** 是一间一次只能进一个人的房间：进去要拿钥匙（加锁），出来把钥匙还回去（解锁）。在 Rust 里，“出来还钥匙”不用你记着：你一走出房间（变量离开作用域），钥匙自动还回去。
>
> **`RwLock`** 像一间阅览室：随便多少人，都可以同时进去看书（读）；可要在墙上改字（写），就得等屋里一个人都没有，而且只能进去一个人改。“多人同时读”和“一人独占写”这两条规矩，是自动执行的。
>
> **通道（channel）** 像一条快递传送带：一头送，一头收。想告诉另一个工人什么，不用两个人挤到同一块白板前面，把东西放上传送带就行。这叫消息传递，用不着共享状态。
>
> **`Arc`** 像几个人共用的一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
>
> 对应到程序里：房间是 `Mutex<T>`；阅览室是 `RwLock<T>`，进去看书是 `.read()`，进去改字是 `.write()`；传送带是通道；记着“几人在用”的共用东西是 `Arc`。

> **📖 名词解释**
> - **`Arc<Mutex<T>>`**：`Arc` 是“几个人共用一件东西，上面记着‘现在有几人在用’，最后一个走的人负责关灯”；`Mutex` 是“一间一次只能进一个人的房间”。合起来就是：这样东西大家共用，但同一时刻只能有一个人进房间里动它。`T` 是一个空格，用的时候填进具体的类型，比如填成 `Vec<String>`，就是“大家共用的一个字符串列表，放在一次只进一个人的房间里”。
> - **`RwLock<T>`**：读写锁。读可以很多人同时来，写只能一个人独占。
> - **通道和 `mpsc`**：`mpsc` 是“多个发送者、一个接收者”（multi-producer, single-consumer）的缩写：可以有好几个人往传送带上放东西，但只有一个人在另一头收。`sender.send(...)` 就是放上传送带。
> - **`tokio`**：Rust 的一个异步运行时（runtime），也就是“负责催单的服务台”：不停地推动异步任务往前走。本章代码里的异步任务和通道，用的都是它。
> - **`rayon`**：一个 crate（一个“包”），帮你把循环里的活儿拆给几个线程同时去做。
> - **`par_iter`**：并行迭代——让迭代器传送带上的元素，由几个工人同时处理。
> - **`tokio::spawn` 和 `tokio::join!`**：`tokio::spawn` 开出一个异步任务；`tokio::join!` 等列出来的几个任务都做完，再往下走。
> - **生产者 / 消费者（producer / consumer）**：生产者只管往传送带上放东西，消费者只管在另一头取。

```rust
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::collections::HashMap;
use tokio::sync::{mpsc, broadcast};

// Rust 在编译期就防住了数据竞争
pub struct UserService {
    items: Arc<Mutex<Vec<String>>>,
    cache: Arc<RwLock<HashMap<i32, User>>>,
}

impl UserService {
    pub fn new() -> Self {
        UserService {
            items: Arc::new(Mutex::new(Vec::new())),
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }
    
    pub fn add_item(&self, item: String) {
        let mut items = self.items.lock().unwrap();
        items.push(item);
        // `items` 离开作用域时，锁会自动释放
    }
    
    // 多个读者、单个写者——自动强制做到
    pub async fn get_user(&self, user_id: i32) -> Option<User> {
        let cache = self.cache.read().unwrap();
        cache.get(&user_id).cloned()
    }
    
    pub async fn cache_user(&self, user_id: i32, user: User) {
        let mut cache = self.cache.write().unwrap();
        cache.insert(user_id, user);
    }
    
    // 复制一份 Arc，好在多个线程之间共享
    pub fn process_in_background(&self) {
        let items = Arc::clone(&self.items);
        
        thread::spawn(move || {
            let items = items.lock().unwrap();
            for item in items.iter() {
                println!("Processing: {}", item);
            }
        });
    }
}

// 用通道来通信——用不着共享状态
pub struct MessageProcessor {
    sender: mpsc::UnboundedSender<String>,
}

impl MessageProcessor {
    pub fn new() -> (Self, mpsc::UnboundedReceiver<String>) {
        let (tx, rx) = mpsc::unbounded_channel();
        (MessageProcessor { sender: tx }, rx)
    }
    
    pub fn send_message(&self, message: String) -> Result<(), mpsc::error::SendError<String>> {
        self.sender.send(message)
    }
}

// 这段编译不过——Rust 不让你用不安全的方式共享可变数据：
fn impossible_data_race() {
    let mut items = vec![1, 2, 3];
    
    // 这段编译不过——不能把 `items` 移进多个闭包
    /*
    thread::spawn(move || {
        items.push(4);  // 错误：use of moved value（用了已经被移走的值）
    });
    
    thread::spawn(move || {
        items.push(5);  // 错误：use of moved value（用了已经被移走的值）  
    });
    */
}

// 安全的并发数据处理
use rayon::prelude::*;

fn parallel_processing() {
    let data = vec![1, 2, 3, 4, 5];
    
    // 并行迭代——保证线程安全
    let results: Vec<i32> = data
        .par_iter()
        .map(|&x| x * x)
        .collect();
        
    println!("{:?}", results);
}

// 用消息传递来做异步并发
async fn async_message_passing() {
    let (tx, mut rx) = mpsc::channel(100);
    
    // 生产者任务
    let producer = tokio::spawn(async move {
        for i in 0..10 {
            if tx.send(i).await.is_err() {
                break;
            }
        }
    });
    
    // 消费者任务  
    let consumer = tokio::spawn(async move {
        while let Some(value) = rx.recv().await {
            println!("Received: {}", value);
        }
    });
    
    // 等两个任务都做完
    let (producer_result, consumer_result) = tokio::join!(producer, consumer);
    producer_result.unwrap();
    consumer_result.unwrap();
}

#[derive(Clone)]
struct User {
    id: i32,
    name: String,
}
```

最值得看的是 `impossible_data_race` 这一小段。两个线程都想把 `items` 拿走，各改各的——这正是数据竞争的苗头。可 Rust 里一个值只有一个主人：`items` 被第一个闭包拿走（`move`）以后，就不归原来的主人了，再想交给第二个闭包，编译器直接报错。所以代码里用 `/* */` 把它整段注释掉了，还写明：这段编译不过。这样的隐患，根本活不到程序运行的那一刻。

代码里也有锁，可是锁不再靠你记：数据包在 `Mutex` 里，想动它就必须先拿钥匙（`.lock()`），不拿钥匙，编译器不让你碰；钥匙也会自动还回去。

下面这张图把两边的差别画在一起。

```mermaid
graph TD
    subgraph "C# 线程安全会碰到的难题"
        CS_MANUAL["手动同步"]
        CS_LOCKS["lock 语句"]
        CS_CONCURRENT["并发集合（ConcurrentCollections）"]
        CS_VOLATILE["volatile 字段"]
        CS_FORGET["😰 容易忘记加锁"]
        CS_DEADLOCK["💀 可能死锁"]
        CS_RACE["🏃 竞态"]
        CS_OVERHEAD["⚡ 运行时开销"]
        
        CS_MANUAL --> CS_LOCKS
        CS_MANUAL --> CS_CONCURRENT
        CS_MANUAL --> CS_VOLATILE
        CS_LOCKS --> CS_FORGET
        CS_LOCKS --> CS_DEADLOCK
        CS_FORGET --> CS_RACE
        CS_LOCKS --> CS_OVERHEAD
    end
    
    subgraph "Rust 类型系统的保证"
        RUST_OWNERSHIP["所有权系统"]
        RUST_BORROWING["借用检查器"]
        RUST_SEND["Send trait"]
        RUST_SYNC["Sync trait"]
        RUST_ARC["Arc<Mutex<T>>"]
        RUST_CHANNELS["消息传递"]
        RUST_SAFE["✅ 不可能出现数据竞争"]
        RUST_FAST["⚡ 零成本抽象"]
        
        RUST_OWNERSHIP --> RUST_BORROWING
        RUST_BORROWING --> RUST_SEND
        RUST_SEND --> RUST_SYNC
        RUST_SYNC --> RUST_ARC
        RUST_ARC --> RUST_CHANNELS
        RUST_CHANNELS --> RUST_SAFE
        RUST_SAFE --> RUST_FAST
    end
    
    style CS_FORGET fill:#ffcdd2,color:#000
    style CS_DEADLOCK fill:#ffcdd2,color:#000
    style CS_RACE fill:#ffcdd2,color:#000
    style RUST_SAFE fill:#c8e6c9,color:#000
    style RUST_FAST fill:#c8e6c9,color:#000
```

看图的方法：上面一块是 C# 线程安全会碰到的难题，下面一块是 Rust 类型系统给出的保证。箭头读作“由它引出”。上面一块从“手动同步”出发：可以靠 `lock` 语句、并发集合或者 `volatile` 字段；用 `lock` 语句会引出三件事——容易忘记加锁、可能死锁、运行时开销；忘了加锁，就会出现竞态。下面一块是一条线：从所有权系统开始，经借用检查器、`Send` trait、`Sync` trait、`Arc<Mutex<T>>`、消息传递，最后落到两个结果上。涂成浅红色的三个框，是 C# 这边要提防的三件事；涂成浅绿色的两个框，是 Rust 这边得到的两个结果。

> **📖 名词解释**
> - **同步（synchronization）**：想办法协调几个线程的先后顺序，让它们别撞车，最常见的就是加锁。“手动同步”就是说，每一处都要你自己动手写。
> - **字段（field）**：类里面的一个变量。
> - **死锁（deadlock）**：两个人各拿着对方要的东西，又都在等对方先放手，结果谁也动不了。
> - **运行时开销（runtime overhead）**：程序跑起来以后，为了某个功能多花的时间和力气。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

***

<details>
<summary><strong>🏋️ 练习：线程安全的计数器</strong>（点击展开）</summary>

**挑战**：写一个线程安全的计数器，让 10 个线程能同时给它加 1。每个线程加 1000 次。最后的计数应该正好是 10,000。

先打个比方。

> **💡 生活比喻**
> 把计数器想成车间墙上的记分牌，10 个工人每人要给它加 1000 次。要是大家一拥而上，就会撞车：甲刚看清牌上写着 7，乙也看到 7，两人各自算出 8，先后写上去。加了两次，牌上却只多了 1。10 个人各加 1000 次，本该是 10,000，结果却可能少。
>
> 所以得定个规矩。参考答案里有两种：第一种是“一次只准一个人上前改牌”（`Mutex`）；第二种是换一块一步到位的牌子，“看一眼、加 1、写上去”连成一个动作，中间没人插得进来（原子类型）。
>
> 对应到程序里：记分牌是 `counter`；工人是 `thread::spawn` 开出来的线程；“一次只准一个人改牌”是 `Mutex`；“一步到位”是 `AtomicU64` 的 `fetch_add`。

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
                let mut count = counter.lock().unwrap();
                *count += 1;
            }
        }));
    }

    for h in handles { h.join().unwrap(); }
    assert_eq!(*counter.lock().unwrap(), 10_000);
    println!("Final count: {}", counter.lock().unwrap());
}
```

第一种做法：计数放进那间“一次只能进一个人”的房间（`Mutex`），再登记成“10 个线程共用”（`Arc`）。每个线程每加一次 1，都要先进屋拿钥匙（`lock()`），改完出来，钥匙自动还回去。`h.join()` 的意思是“等这个线程干完再往下走”，所以最后检查的时候，10 个线程都已经收工。

**或者用原子类型（更快，不用加锁）：**
```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicU64::new(0));
    let handles: Vec<_> = (0..10).map(|_| {
        let counter = Arc::clone(&counter);
        thread::spawn(move || {
            for _ in 0..1000 {
                counter.fetch_add(1, Ordering::Relaxed);
            }
        })
    }).collect();

    for h in handles { h.join().unwrap(); }
    assert_eq!(counter.load(Ordering::SeqCst), 10_000);
}
```

第二种做法把计数换成原子类型 `AtomicU64`。`fetch_add(1, ...)` 把“看一眼、加 1、写上去”连成一步，中间没有别的线程插得进来，所以用不着进房间拿钥匙。这就是上面说的“更快，不用加锁”。

**关键要点**：`Arc<Mutex<T>>` 是通用的写法。简单的计数器用 `AtomicU64`，能完全省掉加锁的开销。

> **📖 名词解释**
> - **原子类型（atomic type）**：能“一步到位”地修改的变量：一个线程改它的那个动作，中间不会被别的线程插进来。
> - **`AtomicU64`**：原子类型的一种，名字后半截 `U64` 说明它放的是 64 位无符号整数。代码里的 `0u64` 就是“值为 0 的 `u64`”。
> - **`fetch_add`**：原子类型的“加法”：把“读出原来的值、加上给定的数、写回去”连成一步。
> - **`Ordering`**（顺序）：原子操作的一个参数，规定这一次操作和别的读写之间要不要排队。`Relaxed`（放松）是最宽松的一档，只保证这一步“加 1”本身不被人插队；`SeqCst`（顺序一致）是最严格的一档。
> - **`Arc::clone(&counter)`**：只是多登记一个“我也要用”的人，不复制计数本身。所以 10 个线程拿到的是同一份计数。
> - **`.join()`**：等这个线程干完，再往下走。
> - **`unwrap()`**：从 `Result` 或 `Option` 盒子里取出里面的值。要是里面是错误（`Err`）或什么都没有（`None`），程序就报错停下（panic）。
> - **`assert_eq!`**：断言——检查两个值是不是相等，不相等程序就报错停下。

</details>
</details>

### Rust 为什么能防住数据竞争：Send 和 Sync

先打个比方。

> **💡 生活比喻**
> 车间里的每件工具，出厂时就贴好了标签。
>
> 贴着 `Send` 标签的，可以放心地从一个工人手里转交给另一个工人——交出去以后，原来那个人就不再用它了。贴着 `Sync` 标签的，可以放心地让几个工人同时合用，谁也不会把它弄坏。
>
> 平时你用不着自己贴标签：绝大多数工具出厂时就有了。可门口那位检查员（编译器）只认标签：你把一件没有 `Send` 标签的东西交给别的工人，他不让；你让几个工人合用一件没有 `Sync` 标签的东西，他也不让。他查的时候，活儿还没开始干。
>
> 对应到程序里：工具是某种类型的一个值；标签是 `Send` 和 `Sync` 这两个标记 trait；检查员是编译器，他检查的时候程序还没跑，这一步叫编译期。

Rust 用两个标记 trait（marker trait）来**在编译期**守住线程安全——C# 里没有对应的东西：

- `Send`：这种类型的值可以放心地**转交**给另一个线程（比如先移进一个闭包，再交给 `thread::spawn`）
- `Sync`：这种类型的值可以放心地让几个线程**共用**（通过 `&T`）

大多数类型自动就是 `Send + Sync`。几个有名的例外：

- `Rc<T>` Send 和 Sync **都不是**——编译器会拒绝让你把它传给 `thread::spawn`（请改用 `Arc<T>`）
- `Cell<T>` 和 `RefCell<T>` **不是** Sync——想要线程安全的内部可变性，请用 `Mutex<T>` 或 `RwLock<T>`
- 裸指针（`*const T`、`*mut T`）Send 和 Sync **都不是**

在 C# 里，`List<T>` 不是线程安全的，可编译器不会拦着你，你照样能把它交给几个线程共用。在 Rust 里，同样的错误是一个**编译错误**，而不是运行时的竞态。

> **📖 名词解释**
> - **标记 trait（marker trait）**：trait 是能力清单，规定“会做哪些事”。标记 trait 是清单上一件事都不列的那一种：它只是给类型贴一个标记，告诉编译器“这种类型可以怎样用”。
> - **`&T`**：对 `T` 的借用，也就是前面讲过的引用。`&T` 是只读借用：拿着它的人只能看，不能改。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。`thread::spawn` 接收的就是一个闭包。
> - **`Rc<T>` 和 `Arc<T>`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。`Arc` 可以想成“线程安全版的 `Rc`”：它记“几人在用”的办法，在几个线程之间也是安全的；`Rc` 的记账办法不是，所以不能交给别的线程。
> - **`Cell<T>` 和 `RefCell<T>`**：两种带内部可变性的盒子。内部可变性（interior mutability）是说：别人只是“借来看一看”，盒子里的内容却能被改。这两个盒子改内容时，没有防止撞车的保护，所以不能让几个线程共用。想在线程之间共用可以改的内容，要把它放进 `Mutex<T>`（一次只进一个人的房间）或 `RwLock<T>`（阅览室）。
> - **裸指针（raw pointer）**：`*const T` 是只能看的指针，`*mut T` 是能通过它改东西的指针。它们只记着“东西放在哪儿”，没有任何安全保证。
> - **编译错误（compile error）**：编译器检查代码时查出的错误。程序还没跑，就被拦下来了。

### 作用域线程：借用栈上的数据

先打个比方。

> **💡 生活比喻**
> 平时你再叫一个工人来帮忙（`thread::spawn`），他可能干得比你久：你这边的活儿都收工了，他还在忙。所以你不能把自己桌上的东西借给他——万一他回头来拿，你早就收拾走人了。想让他用，只能把东西干脆送给他（`move`），或者登记成“几个人共用”（`Arc`）。
>
> 换个办法：请一位值班班长（`thread::scope`）。由他临时叫来的工人，可以借用班长桌上的东西。因为有一条硬保证：班长要等他叫来的工人全都收工，自己才离开。东西还没收走，工人肯定都已经干完了。
>
> 对应到程序里：值班班长是 `thread::scope()`；他叫来的工人，是 `s.spawn` 开出来的线程；班长桌上的东西，是函数里的局部变量 `data`，它放在栈上。

> **📖 名词解释**
> - **栈（stack）**：手边的文具盒，拿取快、空间小、用完即收。函数里的局部变量一般放在这里，函数一结束就收走。它和堆（heap）相对：堆是仓库，空间大，但要登记、找起来慢一点。
> - **局部变量（local variable）**：函数里面声明的变量，只在那个函数里用。

`thread::scope()` 让开出来的线程可以借用局部变量——用不着 `Arc`：

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3, 4, 5];
    
    // 作用域线程可以借用 'data'——scope 会等所有线程都干完
    thread::scope(|s| {
        s.spawn(|| println!("Thread 1: {data:?}"));
        s.spawn(|| println!("Thread 2: sum = {}", data.iter().sum::<i32>()));
    });
    // 到这里 'data' 仍然有效——保证所有线程都已经结束
}
```

这段代码和 C# 的 `Parallel.ForEach` 类似：调用它的代码会等所有活儿都干完，才往下走。不一样的是，Rust 的借用检查器会在编译期**证明**这里不会出现数据竞争。

> **📖 名词解释**
> - **`Parallel.ForEach`**：C# 的一个方法，让循环的各轮同时去做，而且全部做完才往下走。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的那位检查员。你没守规矩，它就报编译错误。

### 和 async/await 怎么衔接

写 C# 的人通常会用 `Task` 和 async/await，而不是直接用线程。Rust 这两种写法都有。下面这张表像一本对照词典：左边是你在 C# 里习惯用的工具，中间是 Rust 里对应的工具，最右边一栏说什么时候用。

| C# | Rust | 什么时候用 |
|----|------|-------------|
| `Thread` | `std::thread::spawn` | CPU 密集型的活儿：每个任务占一个操作系统线程 |
| `Task.Run` | `tokio::spawn` | 跑在异步运行时上的异步任务 |
| `async/await` | `async/await` | I/O 密集型的并发 |
| `lock` | `Mutex<T>` | 同步代码里的互斥 |
| `SemaphoreSlim` | `tokio::sync::Semaphore` | 异步代码里限制并发数量 |
| `Interlocked` | `std::sync::atomic` | 无锁的原子操作 |
| `CancellationToken` | `tokio_util::sync::CancellationToken` | 协作式取消 |

> **📖 名词解释**
> - **`Task` 和 `Task.Run`**：`Task` 是 C# 里代表“一件将来才会做完的事”的对象；`Task.Run` 把一件活儿交出去，让它在后台跑。
> - **CPU 密集型（CPU-bound）**：活儿主要靠算，CPU（电脑里负责计算的零件）得一直算个不停，比如给一大堆数排序。
> - **I/O 密集型（I/O-bound）**：活儿主要在等——等网络传来数据，等硬盘读写。I/O 是“输入 / 输出”（Input / Output）。
> - **操作系统线程**：由操作系统直接安排去跑的线程。上面 `std::thread::spawn` 开出来的就是这种。
> - **异步运行时（async runtime）**：负责催单的服务台：不停地推动异步任务往前走。`tokio` 就是一个异步运行时。它和“编译期 / 运行时”里说的“运行时”（程序正在跑的那段时间）不是一回事。
> - **互斥（mutual exclusion）**：同一时刻只让一个线程进去，别人都得等着。`lock` 和 `Mutex` 做的就是这件事。“同步代码”是指不加 `async` 的普通代码。
> - **`SemaphoreSlim` / `Semaphore`（信号量）**：一沓门票，一共只有固定的几张。想干活先领一张，干完还回去，所以同时干活的不会超过门票数。
> - **`Interlocked` / `std::sync::atomic`（原子操作）**：就是练习里用的那种“一步到位”的操作，不用加锁。
> - **`CancellationToken`（取消令牌）和协作式取消（cooperative cancellation）**：不是硬把任务掐断，而是举一块“请停下”的牌子（令牌）；任务自己留意这块牌子，看到以后在合适的时机自己收工。

> 下一章（[async/await 深入剖析](ch13-1-asyncawait-deep-dive.md)）会详细讲 Rust 的异步模型，包括它和 C# 那套基于 `Task` 的模型有什么不同。
