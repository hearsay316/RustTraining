## Rust 的闭包 {#rust-closures}

> **你将学到什么：** 闭包就是匿名函数；三个和捕获有关的 trait（`Fn`、`FnMut`、`FnOnce`）；`move` 闭包；还有 Rust 的闭包和 C++ 的 lambda 比起来怎么样——捕获方式由编译器自动分析，不用你手写 `[&]`/`[=]` 这样的说明。

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。它不用取名字，所以也叫**匿名函数**（anonymous function）。
> - **环境（environment）**：闭包外面、和它写在同一层的那些变量。说闭包“捕获它的环境”，就是把它用到的那些变量带在身上。
> - **捕获（capture）**：闭包用到了外面的变量，就把这个变量记住，以后调用时照样能用。
> - **lambda**：C++ 里当场写出来的小函数，不用取名字。开头的方括号里写“要捕获什么、怎么捕获”。
> - **C++ 的三种捕获写法**：`[=]` 是按值捕获，把用到的变量各复制一份带走；`[&]` 是按引用捕获，只记住“去哪里找这个变量”；`[this]` 是把当前对象的 `this` 指针带进去。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **`Fn`、`FnMut`、`FnOnce`**：三张专门给“能像函数一样调用的东西”用的能力清单，分别对应三种用法：`Fn` 是只读地用捕获来的变量，可以反复调用；`FnMut` 是会改捕获来的变量，也可以反复调用；`FnOnce` 是把捕获来的变量用掉，只能调用一次。
> - **借用检查器（borrow checker）**：编译器里专门盯着“借东西的规矩”的检查员，没守规矩它就报错。
> - **悬垂（dangling）**：还指着一个早就没了的东西。**悬垂的捕获**就是闭包带着一条“去哪里找某个变量”的线索，可那个变量已经不在了。

先打个比方。

> **💡 生活比喻**
> 老师写了一张卡片交给同学：“来一个分数，就加上 1。”卡片上只有做法，没有名字，这就是一个匿名函数。
>
> 换个任务：“给分数加上 n 分。”只写做法不够了，还得把 n 是多少也抄在卡片上，不然同学以后照着做时不知道该加几。把外面的数字抄在卡片上带走，这就是捕获。
>
> C++ 的 lambda 要写卡片的人自己在方括号里交代怎么带，全靠手写，容易出错。Rust 的闭包不用你交代：你用到了什么，编译器自己分析，再给它归到 `Fn`、`FnMut`、`FnOnce` 三张清单中的一张。
>
> 对应到程序里：卡片是闭包；卡片上的做法是 `|x| x + 1` 这样的写法；抄在卡片上的数字是被捕获的变量；检查卡片的老师，是编译器里的借用检查器。

- 闭包是匿名函数，它能捕获自己周围的环境
    - C++ 里对应的东西：lambda（比如 `[&](int x) { return x + 1; }`）
    - 最关键的区别：Rust 的闭包有**三个**和捕获有关的 trait（`Fn`、`FnMut`、`FnOnce`），由编译器自动挑选
    - C++ 的捕获方式（`[=]`、`[&]`、`[this]`）全靠手写，容易出错（`[&]` 会造成悬垂捕获！）
    - Rust 的借用检查器在编译期就能防止悬垂的捕获
- 看到符号 `||`，就能认出闭包。参数写在两根竖线 `||` 中间，类型可以用类型推断
- 闭包经常和迭代器（下一个话题）配合使用
```rust
fn add_one(x: u32) -> u32 {
    x + 1
}
fn main() {
    let add_one_v1 = |x : u32| {x + 1}; // 明确写出类型
    let add_one_v2 = |x| {x + 1};   // 类型从调用它的地方推断出来
    let add_one_v3 = |x| x+1;   // 只有一行的函数可以这样写
    println!("{} {} {} {}", add_one(42), add_one_v1(42), add_one_v2(42), add_one_v3(42) );
}
```

这段代码先写了一个普通函数 `add_one`，又在 `main` 里写了三个闭包，四个做的事一模一样。前两个闭包带着花括号 `{ }`，最后一个 `|x| x+1` 只有一行，花括号可以省掉。最后一句打印四个结果，中间用空格隔开：四次都是 42 加 1，所以输出是 `43 43 43 43`。

关于类型：`add_one_v1` 明明白白写了 `x : u32`。`add_one_v2` 和 `add_one_v3` 没写类型，靠的是**类型推断**（type inference，第 3 章讲过：你不写类型，编译器自己把它推出来）。编译器看到后面 `add_one_v2(42)` 传进去的是整数，就知道 `x` 该是什么类型。

# 练习：闭包和捕获 {#exercise-closures-and-capturing}

🟡 **中级**

> **📖 名词解释**
> - **作用域（scope）**：一个变量在哪些地方能被用到，一般就是它所在的那对 `{ }` 里面。“外层作用域”就是包着闭包的外面那一层。
> - **`String`**：一段可以改的文字（第 5 章讲过）。`push_str` 是往它后面接上一段文字。
> - **`move`**：写在闭包最前面，让闭包把它用到的变量一起带走（所有权也归它），而不是只是借用。
> - **`Vec<Box<dyn Fn(i32) -> i32>>`**：一个向量（`Vec`，能装很多个元素的列表），每个元素是一个 `Box`（装在仓库里的盒子），盒子里放着一个“收一个 `i32`、还回一个 `i32`”的闭包。`dyn` 的意思是：不点明闭包的具体类型，只说“它会做 `Fn` 这张清单上的事”。
> - **平方（square）**：一个数乘以它自己。

- 写一个闭包，让它捕获外层作用域里的一个 `String`，并往它后面追加文字（提示：用 `move`）
- 造一个装着闭包的向量：`Vec<Box<dyn Fn(i32) -> i32>>`，里面装着三个闭包，分别把输入加 1、乘以 2、平方。遍历这个向量，把每个闭包都用到数字 5 上

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
fn main() {
    // 第 1 部分：捕获一个 String，并往它后面追加文字的闭包
    let mut greeting = String::from("Hello");
    let mut append = |suffix: &str| {
        greeting.push_str(suffix);
    };
    append(", world");
    append("!");
    println!("{greeting}");  // "Hello, world!"

    // 第 2 部分：装着闭包的向量
    let operations: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),      // 加 1
        Box::new(|x| x * 2),      // 乘以 2
        Box::new(|x| x * x),      // 平方
    ];

    let input = 5;
    for (i, op) in operations.iter().enumerate() {
        println!("Operation {i} on {input}: {}", op(input));
    }
}
// 输出：
// Hello, world!
// Operation 0 on 5: 6
// Operation 1 on 5: 10
// Operation 2 on 5: 25
```

</details>

代码最后用注释列出了程序的输出，照原样留着英文。意思是：`Hello, world!`；`Operation 0 on 5: 6` 是“第 0 个操作作用在 5 上，结果是 6”；后面两行同理，乘以 2 得 10，平方得 25。

两处容易看漏的地方：

- 第 1 部分的提示说用 `move`，参考答案却没有用 `move`：闭包 `append` 是可写借用 `greeting`，所以 `greeting` 和 `append` 都标了 `mut`。这样 `greeting` 还留在 `main` 手里，调用完闭包以后，最后那句 `println!("{greeting}")` 才能把它打印出来。
- 第 2 部分里，每个闭包的类型都不一样，而一个 `Vec` 里的元素必须是同一种类型。所以要用 `Box::new(...)` 把闭包装进盒子，并且只说“它是会做 `Fn` 这张清单上事情的东西”，也就是 `dyn Fn(i32) -> i32`。`for (i, op) in operations.iter().enumerate()` 里，`i` 是编号（0、1、2），`op` 是取出来的闭包，`op(input)` 就是在调用它。

# Rust 的迭代器 {#rust-iterators}

先打个比方。

> **💡 生活比喻**
> 工厂里有一条**传送带**，产品一个接一个地从上面经过。你站在传送带旁边：
>
> - **筛选**：只让合格的产品继续往后走，不合格的拿走。
> - **转换**：每个产品经过你手里，都加一道加工。
> - **查找**：看到第一个合格的，就把它拿下来。
>
> 对应到程序里：传送带是迭代器；上面经过的产品是集合里的元素；站在旁边做判断、做加工的人，是闭包。

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **集合（collection）**：能装很多个元素的东西，比如数组、`Vec`。
> - **`.iter()`**：在一个集合上架起传送带的办法：元素一个一个送出来，而且只是借给你看，集合本身不被交出去。
> - **闭包的写法**：两根竖线 `||` 中间写参数，后面写要做的事。`|&x| *x >= 42` 读作“来一个指向数字的引用 `&x`，顺着引用取出数字 `*x`，判断它是不是大于等于 42”。`|x| println!("{x}")` 读作“来一个 `x`，把它打印出来”。
> - **`for_each`**：让传送带真的转起来，每送来一个元素，就对它做一次闭包里写的事。

- 迭代器是 Rust 最强大的功能之一。它让你能用很优雅的办法对集合做各种操作，包括筛选（```filter()```）、转换（```map()```）、边筛选边转换（```filter_map()```）、查找（```find()```）等等
- 在下面的例子里，```|&x| *x >= 42``` 是一个闭包，它做的是同一个比较，也就是 `if` 里那句 `*x >= 42`。```|x| println!("{x}")``` 是另一个闭包
```rust
fn main() {
    let a = [0, 1, 2, 3, 42, 43];
    for x in &a {
        if *x >= 42 {
            println!("{x}");
        }
    }
    // 和上面做的事一样
    a.iter().filter(|&x| *x >= 42).for_each(|x| println!("{x}"))
}
```

前一半是普通的 `for` 循环：`for x in &a` 一次取出数组里的一个元素，`*x >= 42` 成立就打印它。后一半是迭代器的写法：`.filter(...)` 只留下大于等于 42 的元素，`.for_each(...)` 把留下的每一个都打印出来。两种写法做的事一样，都只打印 `42` 和 `43`。

# Rust 的迭代器

先打个比方。

> **💡 生活比喻**
> 传送带装好了，负责筛选的人也站到了位置上，可是没人按启动键，传送带一格也不动，一个产品也不会被加工。`.filter(...)` 只是“布置工作”，后面的 `.for_each(...)` 才是“按下启动键”。
>
> 对应到程序里：布置工作是建一个迭代器；按启动键，是有人真的来向它要结果，比如 `for_each`、`collect`，或者 `for` 循环。

> **📖 名词解释**
> - **惰性（lazy）**：不催不动。没有人来要结果，就一步计算也不做。
> - **求值（evaluate）**：真正动手算出结果。
> - **`map`**：转换，给每个元素做一次加工。
> - **`find`**：查找，送出第一个符合条件的元素；找不到就给出 `None`。`Option` 是“可能有也可能没有”的盒子：`Some` 是有，`None` 是没有。
> - **`count`**：数一数一共有多少个元素。
> - **`{x:?}`**：按调试格式打印，`Some(42)` 这样的值能原样显示出来。
> - **警告（warning）**：编译器提醒“这里可能有问题”，程序照样能编译通过。

- 迭代器有一个关键特点：它们大多是```lazy```（惰性）的，也就是说，在被求值之前，它们什么都不做。比如，```a.iter().filter(|&x| *x >= 42);``` 这一句要是没有后面的 ```for_each```，就*什么都不会做*。Rust 编译器发现这种情况时，会给出一条明确的警告
```rust
fn main() {
    let a = [0, 1, 2, 3, 42, 43];
    // 给每个元素加 1，再打印出来
    let _ = a.iter().map(|x|x + 1).for_each(|x|println!("{x}"));
    let found = a.iter().find(|&x|*x == 42);
    println!("{found:?}");
    // 数一数有几个元素
    let count = a.iter().count();
    println!("{count}");
}
```

程序打印八行：前六行是 `1`、`2`、`3`、`4`、`43`、`44`，每个元素加了 1；然后是 `Some(42)`，表示找到了 42；最后是 `6`，数组里一共有 6 个元素。开头的 `let _ =` 的意思是“结果用不着，丢掉”。

# Rust 的迭代器

> **💡 生活比喻**
> 在传送带尽头放一个空箱子。传送带转起来，加工好的产品一件一件落进箱子里。装完以后，你就得到一个**新的**集合，原来的集合一点没变。
>
> 对应到程序里：放箱子是 `collect()`；得到的新集合是 `squared_a`。

> **📖 名词解释**
> - **`collect()`**：把传送带送出来的结果收进一个新的集合。
> - **`Vec<_>` 里的 `_`**：类型位置上的一个“空格”，相当于通配符。意思是“装进一个 `Vec`，具体是哪种类型，由编译器自己推断”。
> - **`to_string()`**：把一个值变成一段文字（`String`）。`(x*x).to_string()` 得到的是 `"1764"` 这样的文字，不是数字 1764。

- ```collect()``` 方法可以把结果收集到另一个单独的集合里
    - 在下面的例子里，```Vec<_>``` 中的 ```_``` 相当于一个通配符，代表 ```map``` 返回的类型。比如，我们甚至可以让 ```map``` 返回一个 ```String```
```rust
fn main() {
    let a = [0, 1, 2, 3, 42, 43];
    let squared_a : Vec<_> = a.iter().map(|x|x*x).collect();
    for x in &squared_a {
        println!("{x}");
    }
    let squared_a_strings : Vec<_> = a.iter().map(|x|(x*x).to_string()).collect();
    // 这些其实是“写成文字”的数
    for x in &squared_a_strings {
        println!("{x}");
    }
}
```

第一个 `for` 循环打印的是平方值：`0`、`1`、`4`、`9`、`1764`、`1849`。第二个 `for` 循环打印出来的内容看上去一样，但它们已经是文字，不是数字了。

# 练习：Rust 的迭代器 {#exercise-rust-iterators}

🟢 **入门**

> **📖 名词解释**
> - **奇数和偶数**：偶数能被 2 整除，也就是除以 2 的余数是 0（写成 `n % 2 == 0`，`%` 是求余数）；奇数除以 2 余 1。
> - **一趟（single pass）**：只从头到尾走一遍，就把事情全做完。
> - **`partition()`**：一个“分流器”。传送带每送来一个元素，就用闭包判断一次：符合条件的放进一个向量，不符合的放进另一个向量。
> - **`into_iter()`**：也是架起传送带，但送出来的是元素本身，不是借来的引用。

- 造一个整数数组，里面既有奇数又有偶数。遍历这个数组，把它拆成两个不同的向量，一个装偶数，一个装奇数
- 这件事能不能一趟就走完（提示：用 ```partition()```）？

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
fn main() {
    let numbers = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // 方法 1：手动遍历
    let mut evens = Vec::new();
    let mut odds = Vec::new();
    for n in numbers {
        if n % 2 == 0 {
            evens.push(n);
        } else {
            odds.push(n);
        }
    }
    println!("Evens: {evens:?}");
    println!("Odds:  {odds:?}");

    // 方法 2：用 partition() 一趟走完
    let (evens, odds): (Vec<i32>, Vec<i32>) = numbers
        .into_iter()
        .partition(|n| *n % 2 == 0);
    println!("Evens (partition): {evens:?}");
    println!("Odds  (partition): {odds:?}");
}
// 输出：
// Evens: [2, 4, 6, 8, 10]
// Odds:  [1, 3, 5, 7, 9]
// Evens (partition): [2, 4, 6, 8, 10]
// Odds  (partition): [1, 3, 5, 7, 9]
```

</details>

参考答案用了两种方法。方法 1 是手动遍历：逐个判断，余数为 0 的放进 `evens`（偶数），否则放进 `odds`（奇数）。方法 2 是一趟走完：`numbers.into_iter()` 架起传送带，`.partition(|n| *n % 2 == 0)` 一边走一边分流，交出一对值 `(evens, odds)`。代码最后用注释列出了输出，照原样留着英文：`Evens` 是偶数，`Odds` 是奇数，带 `(partition)` 的两行是方法 2 的结果。两种方法的结果一样：偶数是 `[2, 4, 6, 8, 10]`，奇数是 `[1, 3, 5, 7, 9]`。

> **正式项目里的写法**：想看正式的 Rust 项目里真实的迭代器链（`.map().collect()`、`.filter().collect()`、`.find_map()`），请看[用闭包拆掉“赋值金字塔”](ch17-3-collapsing-assignment-pyramids.md#collapsing-assignment-pyramids-with-closures)。

### 迭代器的强力工具：用来代替 C++ 循环的那些方法

> **📖 名词解释**
> - **迭代器适配器（adapter）**：接在传送带上的一节“加工站”，比如 `.enumerate()`、`.zip()`。它接收一个迭代器，送出一个新的迭代器，所以能一节接一节地串起来；串起来的一串就叫**迭代器链**。
> - **`<algorithm>`**：C++ 标准库里放着现成算法的头文件，比如 `std::sort`、`std::accumulate`。
> - **C++20 ranges**：C++20 新增的一套写法，能对一串数据先筛选、再转换，然后串起来用，思路和 Rust 的迭代器链相近。
> - **正式项目（production）**：真正做出来、交给用户用的项目，不是练习。
> - **例子里用到的数据**：GPU 是显卡。`"0000:01:00.0"` 这样的字符串是 PCIe BDF，也就是一块显卡在电脑里的地址（PCIe 是连接显卡这类设备的接口）。`°C` 是摄氏度。

下面这些迭代器适配器在正式项目的 Rust 代码里用得*非常多*。C++ 有 `<algorithm>` 和 C++20 的 ranges，但 Rust 的迭代器链更容易组合在一起，也更常用。

#### `enumerate` —— 同时给出下标和值（代替 `for (int i = 0; ...)`）

```rust
let sensors = vec!["temp0", "temp1", "temp2"];
for (idx, name) in sensors.iter().enumerate() {
    println!("Sensor {idx}: {name}");
}
// Sensor 0: temp0
// Sensor 1: temp1
// Sensor 2: temp2
```

`enumerate()` 给每个元素配上一个下标（从 0 开始数），`for (idx, name) in ...` 一次把下标和元素一起取出来。代码后面用注释列出了输出，照原样留着英文，意思是：0 号传感器是 temp0，1 号是 temp1，2 号是 temp2。

C++ 里对应的写法：`for (size_t i = 0; i < sensors.size(); ++i) { auto& name = sensors[i]; ... }`

#### `zip` —— 把两个迭代器的元素配成对（代替用同一个下标遍历两个数组的循环）

```rust
let names = ["gpu0", "gpu1", "gpu2"];
let temps = [72.5, 68.0, 75.3];

let report: Vec<String> = names.iter()
    .zip(temps.iter())
    .map(|(name, temp)| format!("{name}: {temp}°C"))
    .collect();
println!("{report:?}");
// ["gpu0: 72.5°C", "gpu1: 68.0°C", "gpu2: 75.3°C"]

// 到较短的那一条用完就停 —— 不会越界
```

`names.iter().zip(temps.iter())` 把两条传送带并在一起：每转一格，送出一对（一个名字，一个温度）。`.map(...)` 把每一对写成一句话，`.collect()` 收进一个 `Vec<String>`。注释里的输出是 `["gpu0: 72.5°C", "gpu1: 68.0°C", "gpu2: 75.3°C"]`。两条传送带一样长时正好配完；要是一长一短，`zip` 走到短的那条用完就停，所以不会越界。

C++ 里对应的写法：`for (size_t i = 0; i < std::min(names.size(), temps.size()); ++i) { ... }`

#### `flat_map` —— 先 map，再把嵌套的集合摊平

```rust
// 每块 GPU 有多个 PCIe BDF；把所有 GPU 的 BDF 都收集到一起
let gpu_bdfs = vec![
    vec!["0000:01:00.0", "0000:02:00.0"],
    vec!["0000:41:00.0"],
    vec!["0000:81:00.0", "0000:82:00.0"],
];

let all_bdfs: Vec<&str> = gpu_bdfs.iter()
    .flat_map(|bdfs| bdfs.iter().copied())
    .collect();
println!("{all_bdfs:?}");
// ["0000:01:00.0", "0000:02:00.0", "0000:41:00.0", "0000:81:00.0", "0000:82:00.0"]
```

`gpu_bdfs` 是“向量套向量”：每个里层的向量，是一块 GPU 的所有 BDF。`flat_map(|bdfs| bdfs.iter().copied())` 对每个里层的向量做一次加工，再把结果摊平成一层，所以最后得到一个普通的 `Vec<&str>`，里面是全部 5 个 BDF（见注释里的输出）。

C++ 里对应的写法：嵌套的 `for` 循环，把元素一个一个 push 进同一个 vector。

#### `chain` —— 把两个迭代器首尾相接

```rust
let critical_gpus = vec!["gpu0", "gpu3"];
let warning_gpus = vec!["gpu1", "gpu5"];

// 处理所有被标记的 GPU，严重的排在前面
for gpu in critical_gpus.iter().chain(warning_gpus.iter()) {
    println!("Flagged: {gpu}");
}
```

`critical_gpus.iter().chain(warning_gpus.iter())` 像把两条传送带接成一条：先送完第一条上的元素，再送第二条上的。所以依次打印的是 gpu0、gpu3，然后才是 gpu1、gpu5。

#### `windows` 和 `chunks` —— 在切片上开滑动窗口和固定大小的窗口

```rust
let temps = [70, 72, 75, 73, 71, 68, 65];

// windows(3)：大小为 3 的滑动窗口 —— 用来发现趋势
let rising = temps.windows(3)
    .any(|w| w[0] < w[1] && w[1] < w[2]);
println!("Rising trend detected: {rising}"); // true（70 < 72 < 75）

// chunks(2)：固定大小的组 —— 两个一组地处理
for pair in temps.chunks(2) {
    println!("Pair: {pair:?}");
}
// Pair: [70, 72]
// Pair: [75, 73]
// Pair: [71, 68]
// Pair: [65]       ← 最后一块可以更小
```

这里说的**窗口**，是从数组里借来看的连续几个元素，它自己不存数据，也不改动原来的数组。`temps.windows(3)` 是滑动窗口：每次看相邻的 3 个数，窗口一格一格往后滑，得到 `[70, 72, 75]`、`[72, 75, 73]`……`.any(|w| ...)` 问的是“有没有哪一个窗口里的三个数一个比一个大”，第一个窗口就是（70 < 72 < 75），所以打印 `true`。`temps.chunks(2)` 是固定大小的分组：两个数一组，互不重叠，最后一组只剩下 `[65]`（注释里的 `←` 指的就是它）。`Pair:` 开头的四行是输出，照原样留着英文。

C++ 里对应的写法：自己用 `i` 和 `i+1`/`i+2` 这样的下标来算。

#### `fold` —— 累积成一个值（代替 `std::accumulate`）

```rust
let errors = vec![
    ("gpu0", 3u32),
    ("gpu1", 0),
    ("gpu2", 7),
    ("gpu3", 1),
];

// 一趟走完：数出错误总数，同时拼出摘要
let (total, summary) = errors.iter().fold(
    (0u32, String::new()),
    |(count, mut s), (name, errs)| {
        if *errs > 0 {
            s.push_str(&format!("{name}:{errs} "));
        }
        (count + errs, s)
    },
);
println!("Total errors: {total}, details: {summary}");
// Total errors: 11, details: gpu0:3 gpu2:7 gpu3:1
```

`fold` 像记账。一开始手里有一本空账，就是起始值 `(0u32, String::new())`：总数是 0，摘要是一段空文字。传送带每送来一条记录，就把账本更新一次：错误数大于 0 的，在摘要后面接上“名字:错误数”，同时把错误数加到总数里。走完以后，总数是 3 + 0 + 7 + 1 = 11，摘要是 `gpu0:3 gpu2:7 gpu3:1`，和注释里的输出一样。

#### `scan` —— 带状态的转换（累计总和、检测差值）

```rust
let readings = [100, 105, 103, 110, 108];

// 算出相邻两次读数之间的差
let deltas: Vec<i32> = readings.iter()
    .scan(None::<i32>, |prev, &val| {
        let delta = prev.map(|p| val - p);
        *prev = Some(val);
        Some(delta)
    })
    .flatten()  // 去掉开头那个 None
    .collect();
println!("Deltas: {deltas:?}"); // [5, -2, 7, -2]
```

`scan` 每走一步都会交出一个结果，而且手里一直记着一个**状态**。这里的“状态”是 `prev`，记着上一个读数：每来一个新读数 `val`，就算出它和上一个读数相差多少（`val - p`），再把 `prev` 更新成当前读数。第一个读数前面没有数，所以结果是 `None`；`.flatten()` 把这个 `None` 去掉。相邻两次读数的差依次是 105 − 100 = 5、103 − 105 = −2、110 − 103 = 7、108 − 110 = −2，也就是注释里的 `[5, -2, 7, -2]`。

#### 速查表：C++ 循环 → Rust 迭代器

左边一栏是 C++ 里常见的循环写法，中间是 Rust 迭代器里对应的办法，右边是例子。

| **C++ 的写法** | **Rust 迭代器** | **例子** |
|----------------|------------------|------------|
| `for (int i = 0; i < v.size(); i++)` | `.enumerate()` | `v.iter().enumerate()` |
| 用同一个下标同时遍历几个数组 | `.zip()` | `a.iter().zip(b.iter())` |
| 嵌套循环，得到一个摊平的结果 | `.flat_map()` | `vecs.iter().flat_map(\|v\| v.iter())` |
| 把两个容器接在一起 | `.chain()` | `a.iter().chain(b.iter())` |
| 滑动窗口 `v[i..i+n]` | `.windows(n)` | `v.windows(3)` |
| 按固定大小的分组来处理 | `.chunks(n)` | `v.chunks(4)` |
| `std::accumulate` 或手写的累加器 | `.fold()` | `.fold(init, \|acc, x\| ...)` |
| 累计总和 / 追踪差值 | `.scan()` | `.scan(state, \|s, x\| ...)` |
| `while (it != end && count < n) { ++it; ++count; }`（往后走，走到头或者走满 n 步就停） | `.take(n)` | `.iter().take(5)` |
| `while (it != end && !pred(*it)) { ++it; }`（只要条件还不成立，就一直往后走） | `.skip_while()` | `.skip_while(\|x\| x < &threshold)` |
| `std::any_of` | `.any()` | `.iter().any(\|x\| x > &limit)` |
| `std::all_of` | `.all()` | `.iter().all(\|x\| x.is_valid())` |
| `std::none_of` | `!.any()` | `!iter.any(\|x\| x.failed())` |
| `std::count_if` | `.filter().count()` | `.filter(\|x\| x > &0).count()` |
| `std::min_element` 和 `std::max_element` | `.min()` 和 `.max()` | `.iter().max()` → `Option<&T>` |
| `std::unique` | `.dedup()`（用在排好序的数据上） | `v.dedup()`（原地修改 Vec） |

> **📖 名词解释**（表里的几个名字）
> - **`std::accumulate`**：C++ `<algorithm>` 里的“累加”：从一个起始值开始，把每个元素合并进去，最后得到一个值。和它对应的是 `.fold()`。
> - **累加器（accumulator）**：累加时手里一直更新着的那个数，比如 `int acc = 0;` 里的 `acc`。“手写的累加器”就是自己用一个变量、一个循环来做累加。
> - **谓词（`pred`）**：一个给出 `true` 或 `false` 的判断。`.take(n)` 取前 n 个；`.skip_while()` 一直跳过，直到判断不成立为止。
> - **`std::any_of`、`std::all_of`、`std::none_of`**：C++ 里对一串元素做判断的三个算法：有没有一个满足、是不是全部满足、是不是全都不满足。Rust 里对应 `.any()` 和 `.all()`；“全都不满足”没有单独的方法，写成 `!.any()`（没有一个满足）。
> - **`std::count_if`**：数一数有多少个元素满足条件。Rust 里先 `.filter(...)`，再 `.count()`。
> - **`std::min_element`、`std::max_element`**：找最小、最大的元素。Rust 的 `.max()` 给出的是 `Option<&T>`：一个“可能有也可能没有”的盒子，里面装着一个指向最大元素的引用（`&T`）；集合是空的，就是 `None`。
> - **`std::unique` 和 `.dedup()`**：都用来去掉紧挨着的重复元素。表里特意写了“用在排好序的数据上”：先排序，重复的元素才会挨在一起，去重才干净。“原地修改 Vec”的意思是 `.dedup()` 直接在原来的 `Vec` 上删，不另造一个。

### 练习：迭代器链

> **📖 名词解释**
> - **`f64`**：带小数点的数（浮点数）。
> - **`Vec<(String, f64)>`**：一个向量，每个元素是“名字，温度”这样的一对值。
> - **降序（descending）**：从大到小排。
> - **`[ALARM]`**：英文“报警”。温度超过 80.0 的传感器，在报告里要标上它。
> - **`.sort_by()`**：按你给的比较大小的办法，给 `Vec` 排序。`partial_cmp` 是给带小数点的数比较大小的方法；`unwrap()` 把比较结果拿出来。
> - **`.1`**：一对值里的第 2 个（下标从 0 数，所以写成 `.1`），这里是温度。

假设有一组传感器数据，类型是 `Vec<(String, f64)>`（名字，温度）。请写出**一条迭代器链**，让它：
1. 筛出温度 > 80.0 的传感器
2. 按温度排序（降序）
3. 把每一个都写成 `"{name}: {temp}°C [ALARM]"` 这样的文字
4. 收集到一个 `Vec<String>` 里

提示：`.sort_by()` 前面要先用 `.collect()`，因为排序需要一个 `Vec`。

先自己动手写一写，再展开看答案。

<details><summary>参考答案（点击展开）</summary>

```rust
fn alarm_report(sensors: &[(String, f64)]) -> Vec<String> {
    let mut hot: Vec<_> = sensors.iter()
        .filter(|(_, temp)| *temp > 80.0)
        .collect();
    hot.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    hot.iter()
        .map(|(name, temp)| format!("{name}: {temp}°C [ALARM]"))
        .collect()
}

fn main() {
    let sensors = vec![
        ("gpu0".to_string(), 72.5),
        ("gpu1".to_string(), 85.3),
        ("gpu2".to_string(), 91.0),
        ("gpu3".to_string(), 78.0),
        ("gpu4".to_string(), 88.7),
    ];
    for line in alarm_report(&sensors) {
        println!("{line}");
    }
}
// 输出：
// gpu2: 91°C [ALARM]
// gpu4: 88.7°C [ALARM]
// gpu1: 85.3°C [ALARM]
```

</details>

函数 `alarm_report` 的做法和题目的四步一一对应。`.filter(...)` 筛出温度大于 80.0 的传感器（gpu1、gpu2、gpu4）；`.collect()` 先把它们收进一个 `Vec`，这样才能排序；`sort_by` 里比较的是 `b.1` 和 `a.1`，等于把顺序倒过来，所以温度高的排在前面；最后 `.map(...)` 拼出报告的文字，再 `.collect()` 成 `Vec<String>`。代码最后用注释列出了输出：依次是 gpu2、gpu4、gpu1，温度是 91°C、88.7°C、85.3°C，正好从高到低。

----

# Rust 的迭代器

先打个比方。

> **💡 生活比喻**
> 一台“报数机”，肚子里装着一串数。你每按一次按钮，它就报出下一个数。要做到这一点，它得记住两件事：报出来的是什么类型的东西（都是整数），以及“上次报到哪儿了”（比如记着前两个数是 1 和 2）。按按钮，就是调用 `next()`；“上次报到哪儿了”，就是状态。
>
> 对应到程序里：报数机是一个实现了 `Iterator` trait 的类型（例子里叫 `Fibonacci`）；事先声明“报出来的是什么类型”，是关联类型 `Item`；记住的“报到哪儿了”，存在 `Fibonacci` 这个结构体里。

> **📖 名词解释**
> - **自定义类型（user-defined type）**：你自己定义的类型，比如用 `struct` 造出来的结构体。
> - **结构体（struct）**：把几个相关的值装在一起的一种自定义类型。
> - **关联类型（associated type）**：能力清单上留给实现的人填的一个“类型空格”。`Iterator` 清单上的 `Item` 就是这个空格：填的是什么类型，迭代器吐出来的就是什么类型。
> - **状态（state）**：一件事做到一半时需要记住的东西，比如“前两个数是多少”。
> - **斐波那契数列（Fibonacci sequence）**：1、1、2、3、5、8……从第三个数起，每个数都是前两个数的和。

- ```Iterator``` trait 用来给用户自己定义的类型实现迭代（https://doc.rust-lang.org/std/iter/trait.IntoIterator.html）
    - 在例子里，我们给斐波那契数列实现一个迭代器。这个数列从 1、1、2……开始，后一个数是前两个数的和
    - ```Iterator``` 里的```associated type```（关联类型，也就是 ```type Item = u32;``` 这一句）规定了我们的迭代器输出什么类型（```u32```）
    - ```next()``` 方法里写的就是实现这个迭代器的逻辑。在这个例子中，需要记住的状态全都放在 ```Fibonacci``` 这个结构体里
    - 我们本可以实现另一个叫 ```IntoIterator``` 的 trait，用它的 ```into_iter()``` 方法来做更专门的迭代器
    - [▶ 到 Rust Playground 上试一试](https://play.rust-lang.org/)
