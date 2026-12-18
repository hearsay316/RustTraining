## Rust 的闭包 {#rust-closures}

> **你将学到什么：** 懂得所有权的闭包捕获（`Fn`/`FnMut`/`FnOnce`）和 C# 的 lambda 对比；
> 用 Rust 迭代器代替 LINQ，而且是零成本的；惰性求值和急切求值的对比；
> 还有用 `rayon` 做并行遍历。
>
> **难度：** 🟡 中级

Rust 的闭包和 C# 的 lambda 表达式、委托很像，只是有一点不同：它捕获外面的变量时，懂得所有权的规矩。

先打个比方。

> **💡 生活比喻**
> 把闭包想成一张写着“要做的事”的便利贴。你可以把它夹在本子里存着，以后再照着做（存起来，以后再调用）；也可以把它交给别人，请别人照着做（当作参数传给函数）。
>
> 便利贴上要做的事，常常要用到外面的东西。按“怎样用外面的东西”，可以分成三种：
>
> 1. 只用眼睛看。比如“照着墙上的课程表，报一遍今天有什么课”。看多少遍都行，课程表不会变。
> 2. 要动手改。比如“在计分板上给我们班加一分”。每做一次，计分板就变一次。
> 3. 要把东西拿走。比如“把讲台上这份作业交给老师”。作业只有一份，交出去就没有了，所以只能做一次。
>
> 对应到程序里：便利贴是闭包；照着做是调用闭包；三种用法就是三种闭包类型，分别叫 `Fn`（只用眼睛看）、`FnMut`（要动手改）、`FnOnce`（只能做一次）。下面会一一用到。

> **📖 名词解释**
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。代码里 `|x| x * 2` 这样的写法就是闭包，两条竖线之间是传给它的参数。
> - **捕获（capture）**：闭包“记住外面的变量”，专业一点的说法叫捕获。闭包用到了外面的哪个变量，就叫捕获了哪个变量。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move，移动）以后，自己就不能再用它了（第 7 章讲过）。
> - **lambda 表达式和委托（delegate）**：C# 里可以当值传来传去的一小段代码。`x => x * 2` 是 lambda 表达式：箭头左边是收进来的参数，右边是给出的结果。委托是“某一类小函数”的类型名：`Func<int, int>` 是“收一个 `int`、回答一个 `int`”的委托，`Action<string>` 是“收一个 `string`、什么也不回答”的委托。

### C# 的 lambda 表达式和委托

```csharp
// C# —— lambda 按引用捕获
Func<int, int> doubler = x => x * 2;
Action<string> printer = msg => Console.WriteLine(msg);

// 闭包捕获外面的变量
int multiplier = 3;
Func<int, int> multiply = x => x * multiplier;
Console.WriteLine(multiply(5)); // 15

// LINQ 大量使用 lambda
var evens = numbers.Where(n => n % 2 == 0).ToList();
```

先认识两种写法。`doubler` 是“把数翻倍”的小函数：给它一个 `x`，它回答 `x * 2`。`printer` 是“打印一句话”的小函数：给它一段文字 `msg`，它就把这段文字打印出来。

中间几行是这一段的重点。`multiplier` 是在外面定义的一个变量，值是 3；`multiply` 这个 lambda 用到了它，这就叫捕获。注释说 C# 是“按引用捕获”：lambda 记住的是 `multiplier` 这个变量本身，不是复制一份，所以外面以后改了它，lambda 里看到的也跟着变。`multiply(5)` 把 5 交给这个 lambda，算的是 5 × `multiplier`，也就是 5 × 3，所以打印出 15。

最后两行是 LINQ 的例子。`Where` 收到的 `n => n % 2 == 0` 也是一个 lambda，意思是“给我一个数 `n`，我回答它除以 2 的余数是不是 0”。LINQ 的每一步，都靠这种小函数来说明“这一步要做什么”。

### Rust 的闭包

```rust
// Rust 的闭包 —— 懂得所有权
let doubler = |x: i32| x * 2;
let printer = |msg: &str| println!("{}", msg);

// 按引用捕获（只是读、不改动时，默认就是这样）
let multiplier = 3;
let multiply = |x: i32| x * multiplier; // 借用 multiplier
println!("{}", multiply(5)); // 15
println!("{}", multiplier); // 仍然可以用

// 用 move 捕获（整个拿走）
let data = vec![1, 2, 3];
let owns_data = move || {
    println!("{:?}", data); // data 被移进了闭包
};
owns_data();
// println!("{:?}", data); // 错误：data 已经被移走了

// 把闭包用在迭代器上
let numbers = vec![1, 2, 3, 4, 5];
let evens: Vec<&i32> = numbers.iter().filter(|&&n| n % 2 == 0).collect();
```

Rust 这边，小函数换了一种写法：参数写在两条竖线之间，比如 `|x: i32| x * 2`，竖线后面直接跟着要做的事。

重点还是捕获。前一半和 C# 一样是借用：闭包只是“借来看”外面的 `multiplier`，用完东西还在主人手里，所以后面那一行照样能打印 `multiplier`。注释里说的 borrows 就是“借用”。

后一半换成了 `move`：闭包把 `data` 整个拿走，自己当了新主人。原主人手里空了，所以那行被注释掉的 `println!` 会报错。这是最容易踩的坑：写了 `move`，后面又想用原来的变量。

最后一行是闭包和迭代器搭配的样子。`filter`（筛选）交给闭包的是“指向元素的引用”，所以这里写成 `|&&n|`：两层 `&` 是把引用拆开，取出里面的数 `n`。先记住它读作“给我一个数 `n`”就行。

### 三种闭包类型：`Fn`、`FnMut` 和 `FnOnce`

```rust
// Fn —— 只读借用捕获到的值
fn apply_fn(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

// FnMut —— 可变借用捕获到的值
fn apply_fn_mut(mut f: impl FnMut(i32), values: &[i32]) {
    for &v in values {
        f(v);
    }
}

// FnOnce —— 把捕获到的值整个拿走
fn apply_fn_once(f: impl FnOnce() -> Vec<i32>) -> Vec<i32> {
    f() // 只能调用一次
}

fn main() {
    // Fn 的例子
    let multiplier = 3;
    let result = apply_fn(|x| x * multiplier, 5);
    
    // FnMut 的例子
    let mut sum = 0;
    apply_fn_mut(|x| sum += x, &[1, 2, 3, 4, 5]);
    println!("Sum: {}", sum); // 15
    
    // FnOnce 的例子
    let data = vec![1, 2, 3];
    let result = apply_fn_once(move || data); // 把 data 移走
}
```

三个函数对应便利贴的三种用法。先看参数的写法：`impl Fn(i32) -> i32` 读作“这里要一个闭包，它收一个 `i32`，回答一个 `i32`”。`impl` 的意思是：不管传进来的闭包具体是哪一种，只要它做得到 `Fn` 这张能力清单上的事，就行。`Fn`、`FnMut`、`FnOnce` 其实是三个 trait（能力清单）。

- `Fn`：只用眼睛看。闭包只读外面的变量，不改，所以可以反复调用。`apply_fn(|x| x * multiplier, 5)` 里，闭包读了 `multiplier`，算出 5 × 3 = 15。
- `FnMut`：要动手改。闭包每被调用一次，就把外面的 `sum` 加上一个数。参数前面多了一个 `mut`，意思是“调用它的时候，允许它改自己记着的东西”。1、2、3、4、5 轮流加进去，最后打印 `Sum: 15`。
- `FnOnce`：把东西拿走。闭包 `move || data` 把 `data` 整个交了出来。东西只有一份，交出去就没有了，所以只能调用一次，注释里也写着“只能调用一次”。

为什么要分成三种？因为闭包用外面的变量，只有这三种用法：借来看、借来改、整个拿走。这正是第 7 章讲的所有权规矩。把用法写进类型里，编译器就能照着这些规矩替你把关。

***

## LINQ 和 Rust 迭代器的对比 {#linq-vs-rust-iterators}

先打个比方。

> **💡 生活比喻**
> 一条食堂流水线。食材（数据）放在传送带上，一路经过几个工位：筛选工位把不要的拿走，加工工位把每一样切好，装盘工位把成品装进盘子。
>
> C# 的 LINQ 和 Rust 的迭代器，都是这条流水线。`Where` 和 `filter` 是筛选工位，`Select` 和 `map` 是加工工位，`ToList()` 和 `collect()` 是装盘。把好几步用点号串成一长条，叫**迭代器链**（iterator chain），也就是传送带上这一台接一台的机器。
>
> 不同的地方在“什么时候开工”。Rust 的流水线是惰性的：机器装好了，没人按启动键就不动。直到最后 `collect()` 开口要东西，传送带才转起来，每个元素一口气走完全部工位。C# 这边常常更“急切”一些：一步刚写完，就接一个 `ToList()`，马上把整批结果算出来、装成一大盘；下一步再从盘子里倒出来接着做，于是多出好些中间的盘子。

### C# 的 LINQ（语言集成查询）

```csharp
// C# LINQ —— 声明式的数据处理
var numbers = new[] { 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 };

var result = numbers
    .Where(n => n % 2 == 0)           // 筛出偶数
    .Select(n => n * n)               // 每个数平方
    .Where(n => n > 10)               // 只留大于 10 的
    .OrderByDescending(n => n)        // 从大到小排序
    .Take(3)                          // 取前 3 个
    .ToList();                        // 装成实实在在的列表

// LINQ 处理复杂的对象
var users = GetUsers();
var activeAdults = users
    .Where(u => u.IsActive && u.Age >= 18)
    .GroupBy(u => u.Department)
    .Select(g => new {
        Department = g.Key,
        Count = g.Count(),
        AverageAge = g.Average(u => u.Age)
    })
    .OrderBy(x => x.Department)
    .ToList();

// 异步 LINQ（要靠额外的库）
var results = await users
    .ToAsyncEnumerable()
    .WhereAwait(async u => await IsActiveAsync(u.Id))
    .SelectAwait(async u => await EnrichUserAsync(u))
    .ToListAsync();
```

这是一条 LINQ 流水线，从上往下读，注释写的就是每一步做的事。`numbers` 是 1 到 10 这十个数。走完这条链，结果是 `[100, 64, 36]`：偶数是 2、4、6、8、10，平方以后是 4、16、36、64、100；去掉不大于 10 的，剩下 16、36、64、100；从大到小排好，取前 3 个。

中间一段是“LINQ 处理复杂的对象”：从一批用户里挑出活跃的成年人（`u.IsActive && u.Age >= 18`），按部门分组，每组算出部门名、人数和平均年龄，最后按部门名排序，收成列表。

最后一段是异步的 LINQ，要靠额外的库才能用。`await` 是 C# 异步写法的记号：遇到它，程序不站在原地干等这件事办完，而是先去干别的，等有结果了再回来接着往下走（第 13 章细讲）。这里筛选和改造这两步传进去的 lambda 自己也带着 `async` 和 `await`，也就是说，这两步也要“等一等”才给得出结果。

> **📖 名词解释**
> - **LINQ**（Language Integrated Query，语言集成查询）：C# 自带的一套处理数据的办法，`Where`（筛选）、`Select`（改造）、`OrderBy`（排序）这些方法都算在内。
> - **声明式（declarative）**：只说清楚“我要什么样的结果”，不一步一步写“怎么循环、怎么存中间结果”。注释里的“声明式的数据处理”说的就是这个。
> - **求值（evaluation）**：真正把结果算出来。**惰性求值**（lazy evaluation）是不催不动，等到有人要结果才动手算；**急切求值**（eager evaluation）是一写完就立刻全算好。
> - **异步（async）和 `await`**：发起一件事之后，不站在原地干等，等它有结果了再回来处理。

### Rust 的迭代器

```rust
// Rust 迭代器 —— 惰性，零成本抽象
let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

let result: Vec<i32> = numbers
    .iter()
    .filter(|&&n| n % 2 == 0)        // 筛出偶数
    .map(|&n| n * n)                 // 每个数平方
    .filter(|&n| n > 10)             // 只留大于 10 的
    .collect::<Vec<_>>()             // 收进一个 Vec
    .into_iter()
    .rev()                           // 把顺序倒过来
    .take(3)                         // 取前 3 个
    .collect();                      // 装成实实在在的列表

// 复杂一些的迭代器链
use std::collections::HashMap;

#[derive(Debug, Clone)]
struct User {
    name: String,
    age: u32,
    department: String,
    is_active: bool,
}

fn process_users(users: Vec<User>) -> HashMap<String, (usize, f64)> {
    users
        .into_iter()
        .filter(|u| u.is_active && u.age >= 18)
        .fold(HashMap::new(), |mut acc, user| {
            let entry = acc.entry(user.department.clone()).or_insert((0, 0.0));
            entry.0 += 1;  // 人数
            entry.1 += user.age as f64;  // 年龄的和
            acc
        })
        .into_iter()
        .map(|(dept, (count, sum))| (dept, (count, sum / count as f64)))  // 平均值
        .collect()
}

// 用 rayon 做并行处理
use rayon::prelude::*;

fn parallel_processing(numbers: Vec<i32>) -> Vec<i32> {
    numbers
        .par_iter()                  // 并行迭代器
        .filter(|&&n| n % 2 == 0)
        .map(|&n| expensive_computation(n))
        .collect()
}

fn expensive_computation(n: i32) -> i32 {
    // 模拟很费时的计算
    (0..1000).fold(n, |acc, _| acc + 1)
}
```

开头这一条迭代器链，和上面 C# 的第一条链做的是同一件事，结果也是 `[100, 64, 36]`。写法上有两处不同：

- C# 用 `OrderByDescending` 从大到小排序；Rust 这里是先收进一个 `Vec`，再用 `.rev()` 把顺序倒过来。因为 Rust 标准库的迭代器没有排序的方法（后面的对照表里还有这一条）。倒过来之所以就是从大到小，是因为筛出来的平方数本来就是从小到大排着的。
- 最后一个 `.collect()` 对应 C# 的 `ToList()`：装盘。前面几步都只是“装机器”，到这里才真正开工。

注释里说，Rust 的迭代器是“惰性、零成本抽象”。**零成本抽象**（zero-cost abstraction）的意思是：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。

接下来的 `process_users` 对应 C# 的“LINQ 处理复杂的对象”：只留下活跃的成年人（`u.is_active && u.age >= 18`），按部门分组，算出每个部门的人数和平均年龄。它交回的是一个 `HashMap<String, (usize, f64)>`：键是部门名，值是一对数，人数和平均年龄。

分组用的是 `.fold(HashMap::new(), |mut acc, user| { ... })`。`fold` 是“一边走一边攒”：手里先拿一个空的 `HashMap`，传送带每送来一个用户，闭包就把这个用户并进手里攒着的那份（它叫 `acc`），走完以后交出攒好的结果。闭包里做了三件事：

- `acc.entry(user.department.clone()).or_insert((0, 0.0))`：按部门在这份 `HashMap` 里找一格；这一格还不存在，就先放一对 `(0, 0.0)` 进去，意思是“0 个人，年龄的和是 0.0”。
- `entry.0 += 1`：这一格里的第 1 个数加 1，也就是人数加 1。
- `entry.1 += user.age as f64`：第 2 个数加上这位用户的年龄。`as f64` 是把整数换成小数。

最后那一步 `.map(...)` 把每一格的“年龄的和”除以“人数”，得到平均年龄。

最后是并行处理的例子。`rayon` 是一个第三方的 crate（包，也就是一个库），要先用 Cargo 把它加进项目才能用。写法和普通的迭代器几乎一样，只是把 `.iter()` 换成了 `.par_iter()`：传送带变成了几个工人一起干，数据分给几条流水线同时处理，最后的 `.collect()` 再把结果收齐。`expensive_computation`（“很费时的计算”）只是用来冒充重活：它把 `n` 加了 1000 次 1，结果就是 `n + 1000`。

下面这张图把两边的特点画在了一起。看图的方法：上面的大方框是 C# LINQ 的特点，中间的大方框是 Rust 迭代器的特点，下面是性能对比；每个小方框是一条特点；箭头读作“它有这一条”。方框开头的 `[ERROR]` 表示这一条是短处，`[OK]` 表示是长处，没有标记的只是说明。底色偏红的方框是短处，底色偏绿的是长处。

```mermaid
graph TD
    subgraph "C# LINQ 的特点"
        CS_LINQ["LINQ 表达式"]
        CS_EAGER["常常是急切求值<br/>（ToList()、ToArray()）"]
        CS_REFLECTION["[ERROR] 有一些运行时的反射<br/>表达式树"]
        CS_ALLOCATIONS["[ERROR] 会产生中间集合<br/>给垃圾回收添压力"]
        CS_ASYNC["[OK] 支持异步<br/>（要靠额外的库）"]
        CS_SQL["[OK] 能和 LINQ to SQL、EF 集成"]
        
        CS_LINQ --> CS_EAGER
        CS_LINQ --> CS_REFLECTION
        CS_LINQ --> CS_ALLOCATIONS
        CS_LINQ --> CS_ASYNC
        CS_LINQ --> CS_SQL
    end
    
    subgraph "Rust 迭代器的特点"
        RUST_ITER["迭代器链"]
        RUST_LAZY["[OK] 惰性求值<br/>不到 .collect() 就不干活"]
        RUST_ZERO["[OK] 零成本抽象<br/>编译出来的就是最优的循环"]
        RUST_NO_ALLOC["[OK] 没有中间的内存分配<br/>在栈上处理"]
        RUST_PARALLEL["[OK] 轻松并行<br/>（rayon crate）"]
        RUST_FUNCTIONAL["[OK] 函数式编程<br/>默认不可变"]
        
        RUST_ITER --> RUST_LAZY
        RUST_ITER --> RUST_ZERO
        RUST_ITER --> RUST_NO_ALLOC
        RUST_ITER --> RUST_PARALLEL
        RUST_ITER --> RUST_FUNCTIONAL
    end
    
    subgraph "性能对比"
        CS_PERF["C# LINQ 的性能<br/>[ERROR] 分配内存的开销<br/>[ERROR] 虚调用<br/>[OK] 对大多数情况来说已经够好了"]
        RUST_PERF["Rust 迭代器的性能<br/>[OK] 和手工优化的一样快<br/>[OK] 没有内存分配<br/>[OK] 编译期优化"]
    end
    
    style CS_REFLECTION fill:#ffcdd2,color:#000
    style CS_ALLOCATIONS fill:#fff3e0,color:#000
    style RUST_ZERO fill:#c8e6c9,color:#000
    style RUST_LAZY fill:#c8e6c9,color:#000
    style RUST_NO_ALLOC fill:#c8e6c9,color:#000
    style CS_PERF fill:#fff3e0,color:#000
    style RUST_PERF fill:#c8e6c9,color:#000
```

图里有几个词还没讲过。

> **📖 名词解释**
> - **反射（reflection）**：程序在运行的时候，查看自己有哪些类、有哪些方法的能力。
> - **表达式树（expression tree）**：不是把代码直接拿去运行，而是把一段代码记成一棵“树”那样的数据，程序可以在运行时读它。
> - **中间集合（intermediate collection）**：流水线中途产生、用完就扔的集合。比如每一步都调用 `ToList()`，每一步都会新造一份列表。
> - **垃圾回收压力**：C# 有一位清洁员，叫垃圾回收器（garbage collector），隔一阵子来收拾没人用的东西。要收拾的中间集合越多，它的负担越重。
> - **LINQ to SQL 和 EF**：用 LINQ 的写法去查数据库的两个工具。EF 是 Entity Framework 的简称。
> - **分配（allocation）**：向内存申请一块地方来放数据。
> - **虚调用（virtual dispatch）**：调用方法之前，先要查一下“这个对象实际是哪一种类型、该叫哪个方法”，比直接调用多一道手续。
> - **编译期**：程序还没跑、编译器正在检查的时候，好比做饭前看菜谱。“编译期优化”就是在这时候，编译器把迭代器链改成又简单又快的循环。
> - **栈**：手边的文具盒，拿取快、空间小、用完即收。“在栈上处理”是说处理过程中的数据放在这里，不另外去仓库（堆）里申请地方。
> - **函数式编程（functional programming）**：一种写程序的思路，多用函数，尤其是可以存起来、传来传去的小函数（闭包）和迭代器，少靠来回修改变量。

***

<details>
<summary><strong>🏋️ 练习：把 LINQ 翻译成 Rust 迭代器</strong>（点击展开）</summary>

**挑战**：把下面这条 C# 的 LINQ 流水线，改写成地道的 Rust 迭代器写法。

```csharp
// C# —— 请翻译成 Rust
record Employee(string Name, string Dept, int Salary);

var result = employees
    .Where(e => e.Salary > 50_000)
    .GroupBy(e => e.Dept)
    .Select(g => new {
        Department = g.Key,
        Count = g.Count(),
        AvgSalary = g.Average(e => e.Salary)
    })
    .OrderByDescending(x => x.AvgSalary)
    .ToList();
```

先看懂题目。这条流水线一步一步是这样的：

- `record Employee(string Name, string Dept, int Salary);`：C# 的 `record`（记录类型）写法，一行就定义出一种数据：每个员工有姓名 `Name`、部门 `Dept`、工资 `Salary`。
- `Where(e => e.Salary > 50_000)`：只留下工资高于 `50_000` 的员工。`50_000` 里的下划线只是为了好认，它就是 50000。
- `GroupBy(e => e.Dept)`：按部门分组，每个部门一堆。
- `Select(g => new { ... })`：每一堆算出三样东西：部门名（`g.Key`）、人数（`g.Count()`）、平均工资（`g.Average(...)`）。
- `OrderByDescending(x => x.AvgSalary)`：按平均工资从高到低排好。
- `ToList()`：最后收成一张列表。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::collections::HashMap;

struct Employee { name: String, dept: String, salary: u32 }

#[derive(Debug)]
struct DeptStats { department: String, count: usize, avg_salary: f64 }

fn department_stats(employees: &[Employee]) -> Vec<DeptStats> {
    let mut by_dept: HashMap<&str, Vec<u32>> = HashMap::new();
    for e in employees.iter().filter(|e| e.salary > 50_000) {
        by_dept.entry(&e.dept).or_default().push(e.salary);
    }

    let mut stats: Vec<DeptStats> = by_dept
        .into_iter()
        .map(|(dept, salaries)| {
            let count = salaries.len();
            let avg = salaries.iter().sum::<u32>() as f64 / count as f64;
            DeptStats { department: dept.to_string(), count, avg_salary: avg }
        })
        .collect();

    stats.sort_by(|a, b| b.avg_salary.partial_cmp(&a.avg_salary).unwrap());
    stats
}
```

答案没有照着 C# 的样子一步对一步地翻，而是分成三步：

- 先用 `for` 循环分好组。`employees.iter().filter(|e| e.salary > 50_000)` 只留下工资高于 50 000 的员工。`by_dept` 是一个 `HashMap`：键是部门名（`&str`，一段文字），值是这个部门所有人的工资列表（`Vec<u32>`）。`by_dept.entry(&e.dept).or_default().push(e.salary)` 读作：按部门找一格，这一格还不存在，就先放一个空列表进去（`or_default()`），再把这位员工的工资添到这格列表的末尾（`push`）。这正是下面第一条关键要点说的“`HashMap` 加 `for`”的写法。
- 再一组一组地算。`.map(|(dept, salaries)| { ... })` 对每个部门做一件事：数一数有几份工资（`salaries.len()`），把工资加起来（`sum::<u32>()`），再除以人数，得到平均工资。结果装进一个 `DeptStats`（部门统计）：部门名、人数、平均工资。
- 最后排序。`stats.sort_by(...)` 直接在原来的 `Vec` 上，按平均工资从高到低排好。比较小数（`f64`）要用 `partial_cmp`；把 `b` 写在前面，平均工资高的就排在前面。

为什么工资的和要先变成 `f64` 再除？因为平均工资多半除不尽，要用小数才装得下。

**关键要点**：
- Rust 的迭代器没有内置的 `group_by`——地道的写法是 `HashMap` 加上 `fold` 或 `for` 循环
- `itertools` 这个 crate（包）补上了 `.group_by()`，写起来更像 LINQ
- 迭代器链是零成本的——编译器会把它优化成简单的循环

</details>
</details>

***


<!-- ch12.0a: itertools — LINQ Power Tools -->
## itertools：补齐 LINQ 里缺的操作

Rust 标准库的迭代器已经提供了 `map`、`filter`、`fold`、`take` 和 `collect`。可是习惯了 `GroupBy`、`Zip`、`Chunk`、`SelectMany` 和 `Distinct` 的 C# 程序员，一眼就会发现少了东西。**`itertools`** 这个 crate（包）正好把它们补上。

```toml
# Cargo.toml
[dependencies]
itertools = "0.12"
```

上面这段要写进 `Cargo.toml`（Cargo 的配置文件）。第一行 `# Cargo.toml` 是注释，说明这就是 `Cargo.toml` 的内容；`[dependencies]` 是“依赖”一栏，列出项目要用到的别人写好的包；`itertools = "0.12"` 的意思是：用 0.12 版的 itertools。

### 并排对比：LINQ 和 itertools

```csharp
// C# —— GroupBy（分组）
var byDept = employees.GroupBy(e => e.Department)
    .Select(g => new { Dept = g.Key, Count = g.Count() });

// C# —— Chunk（分批）
var batches = items.Chunk(100);  // 得到一个接一个的数组（IEnumerable<T[]>）

// C# —— Distinct / DistinctBy（去重）
var unique = users.DistinctBy(u => u.Email);

// C# —— SelectMany（压平）
var allTags = posts.SelectMany(p => p.Tags);

// C# —— Zip（拉链式配对）
var pairs = names.Zip(scores, (n, s) => new { Name = n, Score = s });

// C# —— 滑动窗口
var windows = data.Zip(data.Skip(1), data.Skip(2))
    .Select(triple => (triple.First + triple.Second + triple.Third) / 3.0);
```

```rust
use itertools::Itertools;

// Rust —— group_by（要求输入已经排好序）
let by_dept = employees.iter()
    .sorted_by_key(|e| &e.department)
    .group_by(|e| &e.department);
for (dept, group) in &by_dept {
    println!("{}: {} employees", dept, group.count());
}

// Rust —— chunks（分批）
let batches = items.iter().chunks(100);
for batch in &batches {
    process_batch(batch.collect::<Vec<_>>());
}

// Rust —— unique / unique_by（去重）
let unique: Vec<_> = users.iter().unique_by(|u| &u.email).collect();

// Rust —— flat_map（相当于 SelectMany —— 标准库自带！）
let all_tags: Vec<&str> = posts.iter().flat_map(|p| &p.tags).collect();

// Rust —— zip（标准库自带！）
let pairs: Vec<_> = names.iter().zip(scores.iter()).collect();

// Rust —— tuple_windows（滑动窗口）
let moving_avg: Vec<f64> = data.iter()
    .tuple_windows::<(_, _, _)>()
    .map(|(a, b, c)| (*a + *b + *c) as f64 / 3.0)
    .collect();
```

左边是 C#，右边是 Rust，一组一组对着看：

- 分组：C# 的 `GroupBy` 一步到位。itertools 的 `group_by` 只会把**挨在一起**的同类元素归成一组，所以前面要先 `.sorted_by_key(...)` 按部门排好序，不然同一个部门可能被拆成好几组。`for (dept, group) in &by_dept` 是一组一组地取出来，`group.count()` 数出这一组有几个。
- 分批：C# 的 `Chunk(100)` 和 itertools 的 `chunks(100)` 都是把数据每 100 个装成一批。注释说“得到一个接一个的数组”：每一批自己又是一条传送带，所以 Rust 这边先用 `batch.collect::<Vec<_>>()` 把一批收成一个 `Vec`，再交给 `process_batch`（示意用的函数名，代表“处理这一批”）。
- 去重：`DistinctBy(u => u.Email)` 和 `unique_by(|u| &u.email)` 都是在说“按邮箱来看，邮箱相同的只留一个”。
- 压平：`SelectMany(p => p.Tags)` 把每篇文章的标签倒出来，汇成一大串。Rust 的 `flat_map` 标准库自带，不用 itertools。
- 配对：`Zip` 像拉链一样，把两条链一对一地咬在一起：第一个名字配第一个分数，第二个配第二个。Rust 的 `zip` 也是标准库自带。
- 滑动窗口：想象一扇正好框住 3 个数的窗户，沿着数据一格一格往后滑，每滑一次就框住相邻的 3 个数，算出它们的平均值。C# 这边用 `Zip` 把错开一格、两格的三份数据拼在一起；itertools 有现成的 `tuple_windows`。

别忘了 Rust 代码的第一行 `use itertools::Itertools;`。itertools 的这些方法都挂在一张叫 `Itertools` 的能力清单（trait）上，写了这一行，才能在迭代器上用它们。

### itertools 速查表

| LINQ 方法 | itertools 里对应的写法 | 说明 |
|------------|---------------------|-------|
| `GroupBy(key)` | `.sorted_by_key().group_by()` | 要求输入已经排好序（LINQ 不用） |
| `Chunk(n)` | `.chunks(n)` | 返回“迭代器的迭代器” |
| `Distinct()` | `.unique()` | 要求元素实现 `Eq + Hash` |
| `DistinctBy(key)` | `.unique_by(key)` | |
| `SelectMany()` | `.flat_map()` | 标准库自带，不需要额外的 crate |
| `Zip()` | `.zip()` | 标准库自带 |
| `Aggregate()` | `.fold()` | 标准库自带 |
| `Any()` / `All()` | `.any()` / `.all()` | 标准库自带 |
| `First()` / `Last()` | `.next()` / `.last()` | 标准库自带 |
| `Skip(n)` / `Take(n)` | `.skip(n)` / `.take(n)` | 标准库自带 |
| `OrderBy()` | `.sorted()` / `.sorted_by()` | 要用 `itertools`（标准库里没有） |
| `ThenBy()` | `.sorted_by(\|a,b\| a.x.cmp(&b.x).then(a.y.cmp(&b.y)))` | 把 `Ordering::then` 串起来用 |
| `Intersect()` | 用 `HashSet` 求交集 | 没有直接的迭代器方法 |
| `Concat()` | `.chain()` | 标准库自带 |
| 滑动窗口 | `.tuple_windows()` | 固定大小的元组 |
| 笛卡尔积 | `.cartesian_product()` | `itertools` |
| 交错 | `.interleave()` | `itertools` |
| 排列 | `.permutations(k)` | `itertools` |

表里说的“标准库”，是英文 std（standard library）的中文名，指 Rust 自带的那一部分。“标准库自带”的几行，意思是 Rust 不用任何额外的包，就有对应的方法。还有几处要说明：

- “要求输入已经排好序”：原因就是上面分组那一条。LINQ 的 `GroupBy` 没有这个要求。
- “要求元素实现 `Eq + Hash`”：用 `unique()` 去重，元素要能比较是否相等（`Eq`），还要能算出一个“指纹”（`Hash`，哈希），这样才能很快查到“这个元素见过没有”。
- “返回‘迭代器的迭代器’”：`chunks(n)` 送出来的每一批，自己又是一条传送带。
- `ThenBy()` 那一行：C# 的 `ThenBy` 是“先按一个键排序，键相同的再按第二个键排”。Rust 这边把两次比较串起来：`.cmp()` 先比 `x`，再用 `.then(...)` 接上“分不出胜负时怎么比 `y`”。`Ordering::then` 就是这个“接着比”的方法。
- `Intersect()` 是求交集（两边都有的元素）。itertools 没有直接的办法，要先把数据放进 `HashSet`（集合，每个元素只放一份），再在两个集合之间求交集。
- 滑动窗口那一行的“固定大小的元组”：窗户框住几个数，就得写出几个元素的元组，比如前面代码里的 `(_, _, _)`。
- 笛卡尔积（Cartesian product）：从两组数据里各拿一个，列出所有可能的搭配。
- 交错（interleave）：两条传送带你出一个、我出一个，轮着来。
- 排列（permutations）：从一组元素里取出 k 个排成一排，列出所有排法。

### 真实例子：分析日志的流水线

程序运行的时候会不断写下日志（log），像一本流水账，记下什么时候发生了什么。`analyze_logs`（分析日志）对一批日志条目做了三件事。

```rust
use itertools::Itertools;
use std::collections::HashMap;

#[derive(Debug)]
struct LogEntry { level: String, module: String, message: String }

fn analyze_logs(entries: &[LogEntry]) {
    // 最吵闹的前 5 个模块（相当于 LINQ 的 GroupBy + OrderByDescending + Take）
    let noisy: Vec<_> = entries.iter()
        .into_group_map_by(|e| &e.module) // itertools：直接分组，装进 HashMap
        .into_iter()
        .sorted_by(|a, b| b.1.len().cmp(&a.1.len()))
        .take(5)
        .collect();

    for (module, entries) in &noisy {
        println!("{}: {} entries", module, entries.len());
    }

    // 每 100 条算一个窗口的出错率（滑动窗口）
    let error_rates: Vec<f64> = entries.iter()
        .map(|e| if e.level == "ERROR" { 1.0 } else { 0.0 })
        .collect::<Vec<_>>()
        .windows(100)  // 标准库里切片的方法
        .map(|w| w.iter().sum::<f64>() / 100.0)
        .collect();

    // 把连续重复的消息去重
    let deduped: Vec<_> = entries.iter().dedup_by(|a, b| a.message == b.message).collect();
    println!("Deduped {} → {} entries", entries.len(), deduped.len());
}
```

一条日志是 `LogEntry`，有三项：级别 `level`（这一条是哪一类，比如 `ERROR` 表示出错）、模块 `module`（程序的哪一部分写的）、消息 `message`（具体写了什么）。三件事分别是：

1. 找出最吵闹的 5 个模块。注释说，这相当于 LINQ 的 `GroupBy` + `OrderByDescending` + `Take`。`into_group_map_by` 是 itertools 的方法：按模块直接把日志分进一个 `HashMap`，一个模块一格。接着 `.sorted_by(|a, b| b.1.len().cmp(&a.1.len()))` 按每格里日志的条数从多到少排序（`.1` 是这一格里装的那一叠日志，`len()` 是数一数有几条），`.take(5)` 取前 5 个。
2. 算每 100 条日志的出错率。先把每条日志变成一个数：级别是 `ERROR` 就记 1.0，不是就记 0.0。`.windows(100)` 像一扇正好框住 100 条的窗户，沿着数据一格一格往后滑；每一窗里的数的和，就是这一窗里出错的条数，再除以 100.0 就是出错率。注释特别标出 `windows` 是“标准库里切片的方法”：它是切片上的方法，迭代器上没有，所以中间要先用 `.collect::<Vec<_>>()` 把这些 0 和 1 收成一个 `Vec`，才能调用它。
3. 把连续重复的消息去重。`dedup_by` 只比较相邻的两条：`a.message == b.message` 说明两条消息一模一样，就只留一条。最后一行打印的是“原来有多少条，去重以后有多少条”。

***
