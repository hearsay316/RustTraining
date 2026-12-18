## 条件语句（if / else） {#conditional-statements}

> **你将学到什么：** 写 `if`/`else` 时不用小括号（但要用花括号）；`loop`/`while`/`for` 三种循环，以及它们和 Python 的迭代模型有什么不同；
> 表达式代码块（每样东西都能给出一个值）；还有必须写明返回类型的函数签名。
>
> **难度：** 🟢 入门

这一章讲的是**控制流程**（control flow）：程序运行时，哪一步先做、哪一步跳过、哪一步重复做，都由它决定。Python 里你已经用 `if`、`for`、`while` 做过这些事。这一章就看它们在 Rust 里怎么写，再看 `match` 匹配，最后看函数的写法有什么不同。

> **📖 名词解释**
> - **控制流程（control flow）**：程序往下走的“路线”。最常见的三种情况是：“满足条件才做”是条件；“重复做”是循环；“对号入座，选一种情况做”是 `match` 匹配。
> - **条件语句（conditional statement）**：先判断一个条件成不成立，再决定走哪一步的代码，也就是 `if`/`else`。
> - **循环（loop）**：一段会重复执行的代码。
> - **`match` 匹配（pattern matching）**：把一个值和几种“样子”逐个对比，对上哪一种，就做哪一种。这一章后面会细讲。

> **💡 生活比喻**
> 程序像一张菜谱，平时从上往下一步一步做。控制流程就是菜谱里的吩咐：“汤太咸就加点水”是条件；“不停搅拌，直到变稠”是循环；“素食的客人上青菜，吃肉的客人上红烧肉，其他客人上米饭”是 `match` 匹配。Rust 和 Python 都有这些吩咐，只是写法不同。

### if / else 的写法

先看 Python 里熟悉的写法。

```python
# Python
if temperature > 100:
    print("Too hot!")
elif temperature < 0:
    print("Too cold!")
else:
    print("Just right")

# Ternary
status = "hot" if temperature > 100 else "ok"
```

这段 Python 代码先按温度 `temperature` 分三种情况，各打印一句话。最后那行是 Python 的三元表达式：温度高于 100 时 `status` 是 `"hot"`，否则是 `"ok"`。

Rust 里对应的写法是这样的：

```rust
// Rust —— 必须用花括号，不用冒号；写 `else if`，不是 `elif`
if temperature > 100 {
    println!("Too hot!");
} else if temperature < 0 {
    println!("Too cold!");
} else {
    println!("Just right");
}

// if 是一个表达式 —— 会给出一个值（有点像 Python 的三元表达式，但更强大）
let status = if temperature > 100 { "hot" } else { "ok" };
```

两段代码做的事一样，写法上有四处不同：

- 条件外面不用写小括号，这一点和 Python 相同。
- 条件后面不写冒号，改用一对花括号 `{ }` 括住要执行的代码。
- “否则如果”写成 `else if`，不是 Python 的 `elif`。
- 最后一段 Rust 代码把 `if` 放到了等号右边：`let status = if temperature > 100 { "hot" } else { "ok" };`，意思是“先算出 `if` 的结果，再把这个结果存进 `status`”。在 Rust 里，`if` 是一个表达式，会算出一个值，所以可以这样写。Python 里只有三元表达式能做到这一点，普通的 `if`/`else` 不行。

> **💡 生活比喻**
> “`if` 是表达式”是什么意思？把表达式想成一台榨汁机：放进去东西，它就递出一杯果汁，你可以拿杯子去接，这个杯子就是变量 `status`。Python 的普通 `if`/`else` 只是一台替你干活的机器，不往外递东西，所以没法用杯子去接，只能让它自己在里面把杯子装满（`result = "yes"`）。

> **📖 名词解释**
> - **表达式（expression）**：会算出一个值的一段代码。比如 `1 + 2` 算出 `3`；`if temperature > 100 { "hot" } else { "ok" }` 算出 `"hot"` 或者 `"ok"`。
> - **语句（statement）**：只是“做一件事”的代码，不交出任何值。Python 的 `if`/`else` 是语句，所以不能把它放到等号右边。
> - **三元表达式（ternary expression）**：Python 把“如果……否则……”压成一行、直接给出一个值的写法：`x if 条件 else y`。
> - **花括号（braces）**：就是 `{ }`。Rust 用一对花括号括住“属于同一段”的代码，作用相当于 Python 里的缩进。

### 几个重要的区别

下面这段代码讲的是条件里能放什么。在 Python 里，空的、零、`None` 都可以直接放进条件，被当成假；在 Rust 里，条件只能是 `bool`。

```rust
// 1. 条件必须是一个 bool —— 没有真值 / 假值那一套
let x = 42;
// if x { }          // ❌ 报错：需要 bool，却发现是整数（expected bool, found integer）
if x != 0 { }        // ✅ 必须把比较明明白白写出来

// 在 Python 里，下面这些都被当成“假”：
// if []:      → False    （空列表）
// if "":      → False    （空字符串）
// if 0:       → False    （零）
// if None:    → False

// 在 Rust 里，条件里只能放 bool：
let items: Vec<i32> = vec![];
// if items { }           // ❌ 报错
if !items.is_empty() { }  // ✅ 明明白白地检查

let name = "";
// if name { }             // ❌ 报错
if !name.is_empty() { }    // ✅ 明明白白地检查
```

要点是：判断一个数是不是 0，不能写 `if x { }`，要写比较 `if x != 0 { }`；判断一个列表或者字符串是不是空的也一样，不能直接写 `if items { }`，要调用 `.is_empty()`（问一句“是空的吗”），再在前面加 `!`（读作“不是”）。

> **📖 名词解释**
> - **bool（布尔类型）**：只有两个值的类型：`true`（真）和 `false`（假）。Python 里写成首字母大写的 `True`/`False`，Rust 里全小写。
> - **真值 / 假值（truthy / falsy）**：Python 的规矩。条件里不只 `True`/`False` 能用，别的值也会被当成真或者假：空列表 `[]`、空字符串 `""`、`0`、`None` 都算假，其余的值都算真。注释里列的四个例子都是“算假”的。Rust 没有这套规矩。
> - **显式比较（explicit comparison）**：把要比较的关系明明白白写出来，比如 `x != 0`、`!items.is_empty()`。Rust 的条件里必须这样写。
> - **`Vec`**：Rust 里长度可以变的列表，`Vec<i32>` 就是“一列 `i32` 整数”。`vec![]` 造出一个空列表。
> - **`!`**：读作“不是”。`!items.is_empty()` 就是“`items` 不是空的”。

> **💡 生活比喻**
> Python 的条件像一位宽松的考官：交白卷（空的）、得 0 分，都算不及格（假），其余的都算及格（真）。Rust 的考官只收一种答卷：必须明明白白写着 `true` 或者 `false`。别的答卷一律退回，让你改成明确的比较。

***

## 循环与遍历 {#loops-and-iteration}

循环让一段代码重复执行。Python 的 `for ... in ...` 每次从一串东西里取出一个元素来处理，这件事叫**迭代**（iteration），也叫遍历。Rust 里同样有 `for` 和 `while`，另外还有一个 `loop`。

> **💡 生活比喻**
> **迭代器**（iterator）像工厂里的一条传送带：一次送来一个元素，你处理完一个，它再送下一个，直到送完为止。`for` 循环就是站在传送带旁边接东西的人。Python 和 Rust 都有这条传送带，只是“怎么启动它”的说法不太一样。

> **📖 名词解释**
> - **迭代 / 遍历（iteration）**：把一串元素从头到尾一个一个取出来，每个都处理一遍。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。第 12 章会细讲。
> - **范围（range）**：一串连续的数字，比如“从 0 到 4”。Python 写 `range(5)`，Rust 写 `0..5`。

### for 循环

先看 Python 里四种常见的写法。

```python
# Python
for i in range(5):
    print(i)

for item in ["a", "b", "c"]:
    print(item)

for i, item in enumerate(["a", "b", "c"]):
    print(f"{i}: {item}")

for key, value in {"x": 1, "y": 2}.items():
    print(f"{key} = {value}")
```

这四段依次是：按 `range(5)` 数 0 到 4；把列表里的元素一个一个取出来；用 `enumerate()` 同时拿到序号和元素；用 `.items()` 遍历字典里的键和值。

Rust 里一一对应的写法：

```rust
// Rust
for i in 0..5 {                           // range(5) → 0..5
    println!("{}", i);
}

for item in ["a", "b", "c"] {             // 直接遍历
    println!("{}", item);
}

for (i, item) in ["a", "b", "c"].iter().enumerate() {  // enumerate()
    println!("{}: {}", i, item);
}

// 遍历 HashMap
use std::collections::HashMap;
let map = HashMap::from([("x", 1), ("y", 2)]);
for (key, value) in &map {                // & 表示借用这个 map
    println!("{} = {}", key, value);
}
```

对照着看，有四点：

- `0..5` 是一个范围，相当于 `range(5)`：表示 0、1、2、3、4，不包括 5。
- 数组可以直接放进 `for`，不用先调用别的方法：`for item in ["a", "b", "c"]`。
- 想同时拿到“第几个”和“是什么”，写 `.iter().enumerate()`，相当于 `enumerate()`。
- 遍历 `HashMap` 时写 `for (key, value) in &map`，前面那个 `&` 表示借用。

> **📖 名词解释**
> - **`HashMap`**：Rust 自带的“字典”，存的是一对一对的**键**（key）和**值**（value），和 Python 的 `dict` 是一个意思。它要先用 `use std::collections::HashMap;` 拿进来才能用，这一行相当于 Python 的 `import`。
> - **借用（borrow，写作 `&`）**：向主人借来用一用。`&map` 的意思是“我只是借来看看，不把 `map` 拿走”。第 7 章细讲。
> - **`.iter()`**：让一串元素交出它的传送带（迭代器），好让 `for` 一个一个地接。
> - **`.enumerate()`**：给送出来的每个元素编上号，从 0 开始。所以每次取到的是“序号”和“元素”成对的一组。

### 范围（range）的写法

下面把 Python 的 `range` 和 Rust 的范围写法逐个对照：

```rust
Python:              Rust:               Notes:
range(5)             0..5                Half-open (excludes end)
range(1, 10)         1..10               Half-open
range(1, 11)         1..=10              Inclusive (includes end)
range(0, 10, 2)      (0..10).step_by(2)  Step (method, not syntax)
```

这个代码块其实是一张对照表，三栏依次是 Python 的写法、Rust 的写法、备注。因为它放在代码块里，英文原样保留，这里用中文说一遍：

- `range(5)` 对应 `0..5`：**半开**（half-open），包括起点，不包括终点，也就是 0、1、2、3、4。
- `range(1, 10)` 对应 `1..10`：同样是半开，从 1 到 9。
- `range(1, 11)` 对应 `1..=10`：多写一个等号，表示**两端都包括**（inclusive），从 1 到 10，10 也在里面。
- `range(0, 10, 2)` 对应 `(0..10).step_by(2)`：每隔 2 取一个数，也就是 0、2、4、6、8。注意在 Rust 里，“步长”（step）是一个方法 `.step_by(2)`，不是范围语法的一部分。

### while 循环

```python
# Python
count = 0
while count < 5:
    print(count)
    count += 1

# Infinite loop
while True:
    data = get_input()
    if data == "quit":
        break
```

Python 的写法：`count` 从 0 数到 4；注释里标着“无限循环”的那一段用 `while True:` 一直转下去，直到读到的输入是 `"quit"` 才 `break`。

```rust
// Rust
let mut count = 0;
while count < 5 {
    println!("{}", count);
    count += 1;
}

// 无限循环 —— 用 `loop`，不要写 `while true`
loop {
    let data = get_input();
    if data == "quit" {
        break;
    }
}

// loop 还能给出一个值！（这是 Rust 独有的）
let result = loop {
    let input = get_input();
    if let Ok(num) = input.parse::<i32>() {
        break num;  // 带着一个值的 `break` —— 对循环来说就像 return
    }
    println!("Not a number, try again");
};
```

三段代码的意思：

- 第一段和 Python 一样，只要 `count < 5` 就一直重复。
- 第二段是无限循环。Python 写 `while True:`，Rust 请你写 `loop { ... }`，不要写 `while true`。
- 第三段是 Rust 独有的本事：`loop` 也能给出一个值。`break num;` 不只是跳出循环，还把 `num` 交给外面，存进 `result`。这个循环的意思是：一直读输入，直到读到的东西能变成整数为止；变不成就打印 `Not a number, try again`，再来一次。

> **📖 名词解释**
> - **无限循环（infinite loop）**：没有写“什么时候停”的循环，只能靠 `break` 跳出来。
> - **`loop`**：Rust 的关键字，用来写“一直转下去，直到 `break` 才停”的循环，相当于 Python 的 `while True:`。
> - **`break`**：立刻跳出所在的循环。`break num;` 是带着一个值跳出去，这个值就是整个 `loop` 的结果。注释说它“对循环来说就像 `return`”：`return` 是函数交出值的办法，`break 值` 是循环交出值的办法。
> - **`input.parse::<i32>()`**：试着把一段文字变成 `i32` 整数。`"42"` 能变成 `42`，`"abc"` 就变不成。
> - **`Result` 和 `Ok` / `Err`**：一次操作的成功或者失败。成功了给 `Ok(结果)`，失败了给 `Err(错误)`。`parse` 变不成整数的时候，给的就是 `Err`。
> - **`if let Ok(num) = ...`**：`if let` 先看等号右边是不是自己要的那种情况，是的话就把里面的东西取出来。这一行的意思是：“如果转变成功，就把成功结果里的数字取出来，叫它 `num`，再做花括号里的事。”第 6 章细讲。

### 列表推导式 vs 迭代器链

Python 里可以用**列表推导式**一行写出“一边遍历一边加工”：

```python
# Python — list comprehensions
squares = [x ** 2 for x in range(10)]
evens = [x for x in range(20) if x % 2 == 0]
pairs = [(x, y) for x in range(3) for y in range(3)]
```

Rust 里没有推导式，对应的是**迭代器链**：把几个步骤用点号串起来，让元素一个接一个地流过去。

```rust
// Rust —— 迭代器链（.map、.filter、.collect）
let squares: Vec<i32> = (0..10).map(|x| x * x).collect();
let evens: Vec<i32> = (0..20).filter(|x| x % 2 == 0).collect();
let pairs: Vec<(i32, i32)> = (0..3)
    .flat_map(|x| (0..3).map(move |y| (x, y)))
    .collect();

// 这些链是“惰性”的 —— 调用 .collect() 之前，什么都不执行
// Python 的推导式是“急切”的（立刻执行）
// 处理大量数据时，Rust 的迭代器可以更高效
```

> **💡 生活比喻**
> Python 的列表推导式像把一整箱货一次全搬下来：`[x ** 2 for x in range(10)]` 这一行一执行，10 个结果立刻全部算好，装进一个新列表。
>
> Rust 的迭代器链像一条接了一条的传送带：`.map(...)`、`.filter(...)` 只是在“装机器”，装的时候什么都不动；直到最后调用 `.collect()`，等于按下启动开关，传送带才转起来，元素一个一个流过每台机器，最后落进一个盒子（比如 `Vec`）。这就是注释里说的**惰性**（lazy）：不催不动。

> **📖 名词解释**
> - **列表推导式（list comprehension）**：Python 里用一对方括号写完“遍历、加工、收集”三件事的写法，例如 `[x ** 2 for x in range(10)]`。
> - **迭代器链（iterator chain）**：把几个小步骤用点号串起来，让元素依次流过它们，比如 `.map(...).filter(...).collect()`。
> - **`.map(...)`**：给每个元素做一次加工。例子里写的是 `|x| x * x`，把每个数变成它的平方。
> - **`.filter(...)`**：只留下符合条件的元素。例子里写的是 `|x| x % 2 == 0`，留下偶数。
> - **`.flat_map(...)`**：对每个元素先做出一小串结果，再把这些小串首尾相接，连成一大串。例子里用它造出所有的 `(x, y)` 组合。
> - **`.collect()`**：把传送带送来的元素收进一个容器。收成什么类型，由等号左边写的 `Vec<i32>` 这样的标注决定。
> - **闭包（closure）**：写在两根竖线之间的那个小函数，比如 `|x| x * x`。它是一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。例子里 `move` 的意思是“让它把用到的变量一起带走”。
> - **惰性 / 急切（lazy / eager）**：惰性是“不催不动”，到 `.collect()` 才真正开始算；急切是“写完立刻全算好”。注释里说，Python 的推导式就是急切的。

***

## 表达式代码块 {#expression-blocks}

在 Rust 里，每一样东西都是表达式（或者可以当成表达式）。这是和 Python 的一大不同：在 Python 里，`if`/`for` 是语句。

还记得前面那台榨汁机吗？这个不同带来的好处是：Rust 的 `if`、代码块、`match` 都会“递出果汁”，可以直接用变量去接。

先看 Python：

```python
# Python — if is a statement (except ternary)
if condition:
    result = "yes"
else:
    result = "no"

# Or ternary (limited to one expression):
result = "yes" if condition else "no"
```

Python 的 `if` 是语句（三元表达式除外），所以不能写 `result = if ...`，只能在两个分支里各给 `result` 赋一次值。或者用三元表达式，但注释提醒了：三元表达式里只能放一个表达式。

Rust 这样写：

```rust
// Rust —— if 是一个表达式（会给出一个值）
let result = if condition { "yes" } else { "no" };

// 代码块也是表达式 —— 最后一行（不带分号）就是返回值
let value = {
    let x = 5;
    let y = 10;
    x + y    // 不带分号 → 这就是整个代码块的值（15）
};

// match 也是表达式
let description = match temperature {
    t if t > 100 => "boiling",
    t if t > 50 => "hot",
    t if t > 20 => "warm",
    _ => "cold",
};
```

三段代码说明三件事：

- `if` 是表达式，会给出一个值，所以能直接写 `let result = if condition { "yes" } else { "no" };`。
- 花括号括起来的代码块也是表达式：块里最后一个表达式如果不带分号，它就是整个代码块的值。例子里 `x + y` 算出 15，这个 15 就是代码块的值，存进了 `value`。
- `match` 也是表达式。例子里它根据温度挑出一个描述词（`"boiling"`、`"hot"`、`"warm"`、`"cold"` 之一），存进 `description`。

> **📖 名词解释**
> - **代码块（block）**：用一对花括号 `{ }` 括起来的几行代码。
> - **`match`（模式匹配，pattern matching）**：把一个值和几种“样子”逐个对比，对上哪一种，就把哪一种箭头 `=>` 右边的值作为结果。它和 Python 3.10 以后的 `match` 很像，不过 Rust 会检查你是不是把所有情况都考虑到了（第 6 章细讲）。
> - **`t if t > 100 =>`**：一条带条件的分支，意思是“把这个值叫做 `t`，如果 `t > 100`，就对上这一条”。分支是从上往下依次对比的，所以条件最严格的要写在最前面。
> - **`_`（通配符，wildcard）**：能和任何值对上的“样子”，写在最后兜底，相当于 Python 里的 `case _:`。

下面的流程图说明了两者最核心的区别：Python 靠语句来控制流程，Rust 靠表达式。

```mermaid
flowchart LR
    subgraph Python ["Python —— 语句"]
        P1["if 条件:"] --> P2["result = 'yes'"]
        P1 --> P3["result = 'no'"]
        P2 --> P4["结果留到以后再用"]
        P3 --> P4
    end

    Python ~~~ Rust
    subgraph Rust ["Rust —— 表达式"]
        R1["let result = if 条件"] --> R2["{ 'yes' }"]
        R1 --> R3["{ 'no' }"]
        R2 --> R4["直接交出返回的值"]
        R3 --> R4
    end
    style Python fill:#ffeeba
    style Rust fill:#d4edda
```

把图翻译成大白话：左边是 Python，`if` 只能在两个分支里分别给 `result` 赋值，`if` 自己不交出值，所以图上写的是“结果留到以后再用”。右边是 Rust，`if` 直接交出值，`let result = ...` 一行就把结果接住了。

> **分号规矩**：在 Rust 里，代码块里的最后一个表达式如果**不带分号**，它就是整个代码块的返回值。一旦加上分号，它就变成了一条语句（返回 `()`）。刚从 Python 转过来的程序员一开始常在这里出错 —— 这就像一个不用写出来的 `return`。

> **💡 生活比喻**
> 还是那台榨汁机。最后一行不带分号，出汁口是敞开的，果汁（值）往外递，外面的 `let value = ...` 能接住。一加上分号，就像把出汁口堵上了：机器照样转了一遍（事情还是做了），但什么也不递出来，只递出一个空杯子 `()`。`()` 是一种“什么结果都不带”的类型。

***

## 函数和类型签名 {#functions-and-type-signatures}

> **📖 名词解释**
> - **函数签名（function signature）**：函数开头那一行，写明函数叫什么、接收哪些参数（每个是什么类型）、返回什么类型。`->` 读作“返回”，后面跟返回值的类型。
> - **参数（parameter）**：调用函数时交给它的值。

### Python 的函数

```python
# Python — types optional, dynamic dispatch
def greet(name: str, greeting: str = "Hello") -> str:
    return f"{greeting}, {name}!"

# Default args, *args, **kwargs
def flexible(*args, **kwargs):
    pass

# First-class functions
def apply(f, x):
    return f(x)

result = apply(lambda x: x * 2, 5)  # 10
```

这段 Python 代码依次展示了四件事：类型标注可写可不写；参数可以有默认值（`greeting: str = "Hello"`）；`*args` 和 `**kwargs` 能接收任意多个参数；函数可以像值一样传给别的函数，`apply(lambda x: x * 2, 5)` 的结果是 10。第一行注释里说的“动态分派”（dynamic dispatch），意思是程序运行到那一步才决定实际调用的是哪一段代码。

### Rust 的函数

```rust
// Rust —— 函数签名里必须写类型，没有默认参数
fn greet(name: &str, greeting: &str) -> String {
    format!("{}, {}!", greeting, name)
}

// 没有默认参数 —— 改用建造者模式或 Option
fn greet_with_default(name: &str, greeting: Option<&str>) -> String {
    let greeting = greeting.unwrap_or("Hello");
    format!("{}, {}!", greeting, name)
}

// 没有 *args/**kwargs —— 改用切片或结构体
fn sum_all(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

// 一等函数和闭包
fn apply(f: fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

let result = apply(|x| x * 2, 5);  // 10
```

对照着看，有四点不同：

- Rust 的函数签名里必须写明类型，比如 `fn greet(name: &str, greeting: &str) -> String`。
- Rust 没有默认参数。想要“不传就用默认值”的效果，要把参数类型写成 `Option<&str>`，再在函数里用 `.unwrap_or("Hello")` 取值。
- Rust 没有 `*args` / `**kwargs`。想接收“任意多个值”，可以把参数写成切片 `&[i32]`（借来的一整段元素），或者把参数放进一个结构体里再传。
- Rust 一样有一等函数和闭包：`apply(|x| x * 2, 5)` 的结果同样是 10。

> **📖 名词解释**
> - **默认参数（default argument）**：调用时可以不传、由函数自己补上的参数。Python 有，Rust 没有。
> - **`Option`**：盒子里可能有东西，也可能没有：`Some(...)` 是有，`None` 是没有。Rust 用它来表示“这个参数可以不给”。
> - **`.unwrap_or("Hello")`**：盒子里有值就用那个值，是 `None` 就改用 `"Hello"`。
> - **建造者模式（builder pattern）**：注释里列的另一种代替默认参数的办法：像点菜一样一项一项地设置选项，最后一步才造出东西。
> - `*args` / `**kwargs`：Python 里“接收任意多个参数”的写法。
> - **切片（slice，写作 `&[i32]`）**：借来的一整段元素。`sum_all` 收下一段整数，用 `.iter().sum()` 把它们全加起来。
> - **结构体（struct）**：把几个相关的值打包在一起的自定义类型（第 2 章见过），有点像 Python 的 dataclass。
> - **一等函数（first-class function）**：函数和普通值一样，可以存进变量、当作参数传给别的函数。
> - **`fn(i32) -> i32`**：一种类型，意思是“接收一个 `i32`、返回一个 `i32` 的函数”（叫函数指针，function pointer）。写在参数的位置上，表示这个参数要传一个这样的函数。
> - **闭包（closure）**：`|x| x * 2` 这样不用取名的小函数，和 Python 的 `lambda x: x * 2` 很像。两根竖线中间写参数。

### 返回值

```python
# Python — return is explicit, None is implicit
def divide(a, b):
    if b == 0:
        return None  # Or raise an exception
    return a / b
```

Python 的注释说了两点：`return` 要明写；不写 `return`，函数就默认返回 `None`。`divide` 在 `b` 是 0 的时候返回 `None`（注释说也可以改成抛出异常），否则返回 `a / b`。

```rust
// Rust —— 最后一个表达式就是返回值（不带分号）
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None              // 提前返回（也可以写成 `return None;`）
    } else {
        Some(a / b)       // 最后一个表达式 —— 隐式返回
    }
}
```

Rust 把“可能没有结果”写进了函数签名：返回类型是 `Option<f64>`，意思是“要么有一个 `f64` 小数，要么没有”。两个分支的值后面都没写分号，所以它们就是函数的返回值。想提前返回，也可以像注释说的那样明写 `return None;`。

> **📖 名词解释**
> - **显式返回 / 隐式返回（explicit / implicit return）**：显式返回是明写 `return`；隐式返回是不写 `return`，直接把最后一个表达式的值当作返回值。
> - **提前返回（early return）**：函数还没走到最后一句，就先 `return` 出去。

### 返回多个值

```python
# Python — return a tuple
def min_max(numbers):
    return min(numbers), max(numbers)

lo, hi = min_max([3, 1, 4, 1, 5])
```

Python 的办法是返回一个**元组**（tuple）：`min_max` 把最小值和最大值打包在一起返回，调用的时候用 `lo, hi = ...` 一次拆开。

```rust
// Rust —— 返回一个元组（思路完全一样！）
fn min_max(numbers: &[i32]) -> (i32, i32) {
    let min = *numbers.iter().min().unwrap();
    let max = *numbers.iter().max().unwrap();
    (min, max)
}

let (lo, hi) = min_max(&[3, 1, 4, 1, 5]);
```

Rust 的思路完全一样：返回类型写成 `(i32, i32)`，表示“两个 `i32` 打成的一包”；函数最后一行 `(min, max)` 不带分号，它就是返回值；调用时用 `let (lo, hi) = ...` 把两个值拆开。

> **📖 名词解释**
> - **元组（tuple）**：把几个值按顺序打包成的一包，比如 `(3, 1)`。Python 和 Rust 都有。
> - **解构（destructuring）**：把打包的值一次拆开，分别赋给几个变量，比如 `let (lo, hi) = min_max(...)`。
> - **`.min()` / `.max()`**：找出一列元素里最小、最大的那个。一列元素可能是空的，所以它们给出的是一个 `Option` 盒子；`.unwrap()` 把盒子打开，取出里面的值。`[3, 1, 4, 1, 5]` 里最小是 1、最大是 5，所以这里 `lo` 是 1，`hi` 是 5。
> - **`*`（解引用，dereference）**：`.iter().min()` 给出的是“指向那个数的一个借用”，前面的 `*` 的意思是“把借用的东西本身拿出来”。

### 方法：`self`、`&self` 和 `&mut self` 的区别

```rust
// 在 Python 里，`self` 永远是指向对象的一个可变引用。
// 在 Rust 里，由你来选：

impl MyStruct {
    fn new() -> Self { ... }                // 不写 self —— 相当于“静态方法” / classmethod
    fn read_only(&self) { ... }             // &self —— 只读借用（不能修改）
    fn modify(&mut self) { ... }            // &mut self —— 可变借用（可以修改）
    fn consume(self) { ... }                // self —— 拿走所有权（对象被转移走）
}

// 等价的 Python 写法：
// class MyStruct:
//     @classmethod
//     def new(cls): ...                    # 不需要实例
//     def read_only(self): ...             # 这三个在 Python 里全是一回事：
//     def modify(self): ...                # Python 的 self 永远可变
//     def consume(self): ...               # Python 从不“用掉”self
```

Python 的 `self` 永远是指向对象的一个可变引用，所以 Python 不区分下面这四种写法；Rust 则让你选：

- 不写 `self`（例子里是 `fn new() -> Self`）：不需要先有实例，相当于 Python 的静态方法或者 `classmethod`。
- `&self`：只读借用。方法只能看，不能改对象。
- `&mut self`：可变借用。方法可以改对象。
- `self`：拿走所有权。对象被转移走了，原来拿着它的那个变量就不能再用它。

代码后半部分的注释给出了等价的 Python 写法，意思是：`new` 不需要实例；后面三个在 Python 里写法完全一样，因为 Python 的 `self` 永远可变，Python 也从不“用掉”`self`。

> **📖 名词解释**
> - **方法（method）**：写在 `impl` 块里、和某个类型绑定的函数（第 2 章见过 `impl`）。用点号调用，比如 `c.increment()`。
> - **`self`**：方法里代表“调用这个方法的那个对象”的名字，相当于 Python 的 `self`。区别是，Rust 允许在它前面加 `&`、`&mut`，或者什么都不加，含义各不相同。
> - **`Self`**：在 `impl` 块里代表“当前这个类型”。`fn new() -> Self` 就是“返回一个本类型的值”。
> - **静态方法（static method）**：不用先造一个对象就能调用的方法。Python 用 `@staticmethod` 或者 `@classmethod` 标出来；Rust 里，第一个参数不写 `self` 的函数就是这样。
> - **借用（borrow）**：向主人借来用一用。很多人可以同时只读借用（`&self`），但同一时刻只能有一个人可写借用（`&mut self`）。
> - **所有权（ownership）**：每个值都有唯一的主人。第一个参数写 `self`，表示方法把这个值的所有权接了过去；原来的主人把它交出去（这叫**转移**，move）以后，就不能再用它了。所有权是第 7 章的主题。
> - **`...`**：例子里函数体中间的 `...` 只是占位，表示“这里省略了代码”，并不是能直接运行的完整程序。

---

## 练习

<details>
<summary><strong>🏋️ 练习：用表达式写 FizzBuzz</strong>（点击展开）</summary>

**挑战**：用 Rust 基于表达式的 `match`，给 `1..=30` 写一个 FizzBuzz。每个数字应该打印 `"Fizz"`、`"Buzz"`、`"FizzBuzz"` 或者这个数字本身。用 `match (n % 3, n % 5)` 作为要匹配的表达式。

FizzBuzz 是一个数数小游戏：从 1 数到 30，遇到 3 的倍数改说 Fizz，遇到 5 的倍数改说 Buzz，既是 3 的倍数又是 5 的倍数就说 FizzBuzz，其余的数字照常报出来。

<details>
<summary>🔑 参考答案</summary>

```rust
fn main() {
    for n in 1..=30 {
        let result = match (n % 3, n % 5) {
            (0, 0) => String::from("FizzBuzz"),
            (0, _) => String::from("Fizz"),
            (_, 0) => String::from("Buzz"),
            _ => n.to_string(),
        };
        println!("{result}");
    }
}
```

把答案读一遍：`n % 3` 是 `n` 除以 3 的余数。`match (n % 3, n % 5)` 把两个余数放在一起对比：两个都是 0，说明既是 3 的倍数又是 5 的倍数，对上 `(0, 0)`；第一个是 0，对上 `(0, _)`，说 Fizz；第二个是 0，对上 `(_, 0)`，说 Buzz；其余情况对上 `_`，用 `n.to_string()` 把数字变成文字再打印。四个分支给出的必须是同一种类型（`String`），所以前三支写的是 `String::from(...)`。

**关键要点**：`match` 是一个会给出值的表达式，用不着写一长串 `if/elif/else`。`_` 通配符代替了 Python 里兜底的写法 `case _:`。

</details>
</details>

***
