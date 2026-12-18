# 8. 函数式对比命令式：优雅何时胜出（何时又不胜出）

> **难度：** 🟡 中级 | **时间：** 2–3 小时 | **先要学会：**[第 7 章 — 闭包](ch07-closures-and-higher-order-functions.md)

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **命令式（imperative）**：写代码的一种风格。一步一步交代“怎么做”：先做这个，再做那个，用 `if`、`for` 指挥程序往哪走。
> - **函数式（functional）**：另一种风格。只说“要什么”，把要做的事串成一条链，交给现成的小工具去办。
> - **组合子（combinator）**：上面说的“小工具”，第 7 章见过，比如 `map`、`filter`。它们能一个接一个串起来用。

先打个比方。

> **💡 生活比喻：后厨里的两种干活方式**
> - **函数式像流水线**：食材放上传送带，洗、切、炒、装盘，一站接一站。每一站只管把交到手上的东西加工一下。想加一站、撤一站、调换顺序，都不用把整个后厨重新安排一遍。这对应“用管道转换数据”。
> - **命令式像厨师盯着锅**：先热油，看一眼油温，下菜，尝一口，淡了就加盐，够了就关火。下一步做什么，看他当时看到的情况。他一边做，一边记着“做到哪一步了”，还顺手改变了厨房的样子：灶台热了，盐少了。“现在的情况”叫**状态（state）**；“顺手改了外面的东西”叫**副作用（side effect）**，比如打印、写文件、发警报。这对应“管理带副作用的状态转换”。
>
> 真实的后厨两样都有。

回到 Rust。**函数式**和**命令式**这两种风格，在 Rust 里地位是真正对等的：谁也不是二等公民。Haskell 和 C 是另外两种编程语言：Haskell 强制你用函数式，C 默认用命令式。Rust 让你自己选。但选得对不对，要看你想表达什么。这一章要练的，就是你做选择时的判断力。

**核心原则：** 当你在*用管道转换数据*（把一份数据一步步加工成另一份）时，函数式风格最拿手。当你在*管理带副作用的状态转换*（程序一边干活，一边把“现在的情况”改成新的情况，还会顺手影响外面）时，命令式风格最拿手。大多数真实代码两种都有。技巧就在于：知道这条界线画在哪里。

---

## 8.1 你还不知道自己想要的组合子

先打个比方，看看组合子能替你省掉哪些事。

> **💡 生活比喻：点单只说一句话**
> 你在快餐店对店员说：“给我一杯可乐，加两块冰；要是没有可乐，就来一杯雪碧。”说完就行了。店员自己去看：有可乐，就拿出来加冰；真没有可乐，他才会去拿雪碧。有可乐的时候，他不会白白多拿一瓶雪碧。
>
> 对应到程序里：吧台上的可乐是一个 `Option` 盒子，有就是 `Some`，没有就是 `None`。“加两块冰”是组合子 `map`：盒子里有东西就加工一下，空盒子原样放着。“没有可乐就上雪碧”是组合子 `unwrap_or_else`：只在盒子空着时才去拿备用值。不到需要就不动手，这就叫**惰性（lazy）**。换成 `if let`，就相当于你自己绕进吧台，打开冰箱看一眼再决定。结果一样，但每一步都得你亲手写。

很多写 Rust 的人，会这样写：

```rust
// === 命令式风格：用 if let 亲手拆开 Option 盒子看一眼。读得懂，但啰嗦 ===
let value = if let Some(x) = maybe_config() {  // maybe_config() -> Option<Config>（可能有、也可能没有的盒子）
    x                                          // → 盒子里有东西（Some）：把里面的值 x 拿出来
} else {
    default_config()                           // → 盒子是空的（None）：改用备用方案
};
process(value);
```

其实，他们可以只写一行：

```rust
// → 签名：unwrap_or_else<F>(self, f: F) -> T where F: FnOnce() -> T
//   意思是：f 是一个闭包，不收参数，交回一个 T
//   只有盒子是空的（None）时才会去调用 f —— 这叫惰性：用不上就不算，免得白白算一遍默认值
process(maybe_config().unwrap_or_else(default_config));
//                ^^^^^^^^^^^^^^ maybe_config() -> Option<Config>（可能有、也可能没有的盒子）
//                                unwrap_or_else 收下的，是一个会交回 Config 的闭包
```

再看一个很常见的写法：

```rust
let display_name = if let Some(name) = user.nickname() {
    name.to_uppercase()
} else {
    "ANONYMOUS".to_string()
};
```

其实可以这样写：

```rust
// === 先用 map 加工，再用 unwrap_or_else 兜底：两个组合子串起来处理 Option ===
let display_name = user.nickname()           // -> Option<&str>（装着一段文字的盒子，也可能是空的）
    .map(|n| n.to_uppercase())               // → 签名：Option::map<F,U>(self, f) -> Option<U>
                                              //   Some(x) => Some(f(x))：有东西就加工，再装回盒子
                                              //   None => None：空盒子不加工，照样是空的
    .unwrap_or_else(|| "ANONYMOUS".to_string()); // → 盒子是空的（None）时，才去算默认值（惰性）
```

函数式版本不只是更短。它直接告诉你*发生了什么*：先加工，再取默认值。你不用自己去追程序会走哪条路（这叫控制流）。`if let` 版本呢？你得把两个分支都读完，才能弄清楚：原来两条路最后通到同一个地方。

> **📖 名词解释**
> - **`if let`**：只盯一种情况的写法。盒子有东西（`Some(x)`）就把 `x` 拿出来，走花括号里的路；不然走 `else`。它是 `match` 的简写。
> - **签名（signature）**：对一个函数的说明：它收什么、交回什么。`->` 读作“交回”。
> - **`FnOnce`**：闭包的能力清单（trait）里要求最松的一张：只保证能调用一次。
> - **控制流（control flow）**：程序实际走的那条路：先执行哪一行，在哪里分岔。

### Option 组合子家族

脑子里可以装这样一幅图：`Option<T>` 是一个很小的集合，里面要么正好有一个元素，要么是空的。（`T` 是个空格，填的是里面那个元素的类型。）这样一来，`Option` 上的每个组合子，都对应着一种集合操作。

读表之前，先认清表里几个占位的名字：`opt` 是那个 `Option` 盒子；`f`、`default_fn` 是你交给组合子的闭包；`pred` 是一个判断，回答 `true` 或 `false`，这种判断叫**谓词（predicate）**；`default` 是现成的备用值；`fallback` 和 `other` 是备用的、或者另一个盒子。

| 你写的…… | 它替代的…… | 它表达的意思 |
|---|---|---|
| `opt.unwrap_or(default)` | `if let Some(x) = opt { x } else { default }` | 有就用它，没有就用备用值 |
| `opt.unwrap_or_else(\|\| expensive())` | `if let Some(x) = opt { x } else { expensive() }` | 同上，但备用值只在真要用时才去算（惰性） |
| `opt.map(f)` | `match opt { Some(x) => Some(f(x)), None => None }` | 把里面的值加工一下；盒子空着就照样空着 |
| `opt.and_then(f)` | `match opt { Some(x) => f(x), None => None }` | 把几步可能没有结果的事串成一条链（flatmap） |
| `opt.filter(\|x\| pred(x))` | `match opt { Some(x) if pred(&x) => Some(x), _ => None }` | 检查通过才留下，没通过就变成空盒子 |
| `opt.zip(other)` | `if let (Some(a), Some(b)) = (opt, other) { Some((a,b)) } else { None }` | 两个都有才配成一对：要么都有，要么都没有 |
| `opt.or(fallback)` | `if opt.is_some() { opt } else { fallback }` | 用第一个有的：这个盒子有东西就用它，没有就用备用盒子 |
| `opt.or_else(\|\| try_another())` | `if opt.is_some() { opt } else { try_another() }` | 按顺序试备选方案：这个有就用它，没有才去试下一个 |
| `opt.map_or(default, f)` | `if let Some(x) = opt { f(x) } else { default }` | 有就加工，没有就用默认值——一行写完 |
| `opt.map_or_else(default_fn, f)` | `if let Some(x) = opt { f(x) } else { default_fn() }` | 同上，只是默认值也是现算的 |
| `opt?` | `match opt { Some(x) => x, None => return None }` | 有就取出里面的值；没有就让当前这个函数直接交回 `None` |

### Result 组合子家族

同样的办法也适用于 `Result<T, E>`（装着“成功 `Ok`”或“失败 `Err`”的盒子）。表里 `res` 是一个 `Result`，`e` 是里面的错误：

| 你写的…… | 它替代的…… | 它表达的意思 |
|---|---|---|
| `res.map(f)` | `match res { Ok(x) => Ok(f(x)), Err(e) => Err(e) }` | 只加工成功那条路上的值，失败原样带过去 |
| `res.map_err(f)` | `match res { Ok(x) => Ok(x), Err(e) => Err(f(e)) }` | 只加工错误，成功原样带过去 |
| `res.and_then(f)` | `match res { Ok(x) => f(x), Err(e) => Err(e) }` | 把几步可能失败的事串成一条链 |
| `res.unwrap_or_else(\|e\| default(e))` | `match res { Ok(x) => x, Err(e) => default(e) }` | 失败了也不慌：用备用办法补一个值 |
| `res.ok()` | `match res { Ok(x) => Some(x), Err(_) => None }` | 错了我也不关心：成功变成 `Some`，失败变成 `None` |
| `res?` | `match res { Ok(x) => x, Err(e) => return Err(e.into()) }` | 失败了就让当前这个函数直接交回错误 |

### 什么时候 `if let` 反而更好

下面这几种情况，组合子会输：

- **你需要在 `Some` 分支里写好几条语句。** 一个装了 5 行代码的 `map` 闭包，比一个 5 行的 `if let` 还糟。
- **控制流本身就是重点。** 比如 `if let Some(connection) = pool.try_get() { /* use it */ } else { /* log, retry, alert */ }`：从 `pool` 里拿到了连接，就用它；没拿到，就记日志、重试、发警报。这两条是真正不同的两条路，不是“加工一下”，也不是“取个默认值”。
- **主要内容是副作用。** 如果两条路都要做 I/O，而且各自处理错误的办法还不一样，用组合子写，就会把“这两条路其实很不一样”这件重要的事盖住。

**经验法则：** 如果 `else` 那条路交回的东西，和 `Some` 那条路交回的是*同一种类型*，而且两边都只是短短的表达式，就用组合子。如果两边做的根本是两码事，就用 `if let` 或 `match`。

> **📖 名词解释**
> - **I/O**：输入和输出。程序和外面世界打交道的动作，比如读写文件、收发网络数据、打印、发警报。
> - **语句（statement）**：让程序“做一件事”的代码，比如 `warnings.push(x)`。它不交回一个值。
> - **表达式（expression）**：能算出一个值的一段代码，比如 `a + 1`，或者 `name.to_uppercase()`。

---

## 8.2 布尔组合子：`.then()` 和 `.then_some()`

再看一个模式，它比你想象的更常见。“布尔”（bool）是一种类型，它的值只有 `true`（真）和 `false`（假）两种。先打个比方。

> **💡 生活比喻：会员才有的小礼物**
> 商店柜台上摆着一摞现成的小贴纸。店员查一下：你是会员，就递给你一张；不是，就什么都不给。贴纸早就印好了，不管你是不是会员，它都在柜台上摆着。这像 `then_some`。
>
> 换一家店：小礼物上要印你的积分。店员先确认你是会员，才打开电脑去查积分，再印给你；不是会员，电脑都不开。这像 `then`，这就是惰性。
>
> 对应到程序里：你是不是会员，是布尔值 `is_admin`；柜台上现成的贴纸，是 `"ADMIN"` 这个值；查积分，是闭包 `|| compute_admin_permissions()`；拿到手是 `Some(...)`，两手空空是 `None`。

用命令式，是用 `if` 亲手造盒子：

```rust
// === 命令式：用 if 亲手造出一个 Option 盒子 ===
let label = if is_admin {
    Some("ADMIN")    // → 交回的类型是 Option<&str>：一个装着文字的盒子
} else {
    None
};
```

从 Rust 1.62 版起，你可以这样写：

```rust
// → 签名：bool::then_some<T>(self, t: T) -> Option<T>
//   布尔值是 true 就交出 Some(t)，是 false 就交出 None
//   注意：t 是现成的值，不管 true 还是 false，它都已经准备好了（不是惰性）
let label = is_admin.then_some("ADMIN");
```

如果那个值要现算，就用 `then`：

```rust
// → 签名：bool::then<T, F>(self, f: F) -> Option<T> where F: FnOnce() -> T
//   布尔值是 true 就交出 Some(f())：调用闭包 f，把结果装进盒子；是 false 就交出 None
//   f 只在 true 时才被调用 —— 闭包是惰性求值的，false 时不会白白计算
let permissions = is_admin.then(|| compute_admin_permissions());
```

把它和迭代器（传送带）串在一起用，最见威力：

```rust
// 命令式：先建一个空列表，再一条一条往里放
let mut tags = Vec::new();
if user.is_admin { tags.push("admin"); }
if user.is_verified { tags.push("verified"); }
if user.score > 100 { tags.push("power-user"); }

// === 函数式：先用 then_some 造出一排盒子（条件成立是 Some，不成立是 None），再摊平、收集 ===
let tags: Vec<&str> = [
    user.is_admin.then_some("admin"),         // → 类型是 Option<&str>：条件为 false 时这里是 None
    user.is_verified.then_some("verified"),
    (user.score > 100).then_some("power-user"),
]
.into_iter()                                  // → 把数组变成迭代器（传送带），每个元素是一个 Option<&str>
.flatten()                                    // → Iterator::flatten：自动跳过 None，把 Some(v) 拆开只留 v
.collect();                                   // → 把迭代器上的东西收进一个 Vec<&str>
```

函数式版本让模式变得明确：*从一堆“有条件的东西”里建出一个列表*。命令式版本呢？你得把每个 `if` 都读一遍，才能确认它们都在做同一件事：往列表里放一个标签。

> **📖 名词解释**
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **展平（flatten）**：把“装在盒子里的一排东西”拆开：空盒子（`None`）直接扔掉，有东西的盒子（`Some(v)`）只留下里面的 `v`。

---

## 8.3 迭代器链对比循环：怎么选

第 7 章讲了迭代器*怎么*用（机制）。这一节讲的是*该不该*用，帮你练出判断力。先打个比方。

> **💡 生活比喻：洗菜传送带，还是厨师盯着锅**
> 回到开头那个后厨。
> - **要把一大筐土豆变成一盘盘薯条**（把一堆东西变成另一堆东西），用传送带：挑、洗、切、炸，一站接一站。每一站都能单独看懂，想撤掉“去皮”这一站也容易。这对应迭代器链。
> - **要一边炒一边尝，淡了加盐，糊了马上关火**（看情况办事，中途可能停下），还是厨师盯着锅最顺手。这对应 `for` 循环。
>
> 对应到程序里：传送带是迭代器；一站是链上的一步，比如 `filter`、`map`；“淡了加盐”是循环里被改动的可变变量；“糊了马上关火”是 `break`（立刻跳出循环）。

### 什么时候迭代器赢

**数据管道**——把一个集合（一堆东西）经过一连串步骤，变成另一个集合：

```rust
// 命令式：8 行，2 个可变变量
let mut results = Vec::new();
for item in inventory {
    if item.category == Category::Server {
        if let Some(temp) = item.last_temperature() {
            if temp > 80.0 {
                results.push((item.id, temp));
            }
        }
    }
}

// === 函数式：6 行，0 个可变变量，一条管道 ===
// 要做的事：从库存（inventory）里挑出服务器，取出它最近的温度，只要高于 80.0 的，
// 最后收成一个个（编号, 温度）
let results: Vec<_> = inventory.iter()
    // → iter()：借用迭代器（传送带）。不拿走 inventory，只是借来看，交出的是每个元素的借用（&Item）
    //   filter<P>(self, predicate)：只留下让判断（谓词）成立的元素
    .filter(|item| item.category == Category::Server)
    // → filter_map<B,F>(self, f)：筛选和加工一起做，闭包交回一个 Option：
    //   None 丢弃、Some(v) 保留 v。比 .filter().map() 分两步更高效（只走一遍）
    .filter_map(|item| item.last_temperature().map(|t| (item.id, t)))
    // → 再筛一次：只留温度高于 80.0 的（*temp 是温度本身）
    .filter(|(_, temp)| *temp > 80.0)
    .collect();    // → collect<B>(self) -> B where B: FromIterator
                   //   收集成什么类型，由前面的类型标注 Vec<_> 决定
```

函数式版本赢在下面四点：

- 每一道筛选都能单独读懂。
- 没有 `mut`——数据只朝一个方向流。
- 管道上的每一站都可以加、减、调换顺序，不用重构。
- LLVM 会把迭代器适配器内联，最后得到的机器码和循环版本一样。

> **📖 名词解释**
> - **`mut`（可变）**：变量加了 `mut`，才允许被修改。
> - **迭代器适配器（iterator adapter）**：接在传送带后面的加工站，比如 `filter`、`map`。
> - **内联（inline）**：把要调用的代码直接展开写进来，省掉一次跳转。
> - **LLVM**：Rust 编译器背后负责优化代码、生成机器码的工具。**机器码**是 CPU 真正执行的指令。
> - **重构（refactor）**：功能不变，只把代码重新组织一遍。
> - **元组（tuple）**：把几个值捆成一组，比如 `(item.id, temp)`。

**聚合**——从一堆东西里算出一个值：

> **💡 生活比喻：收银机上的累加器**
> 收银员一件一件地扫商品。她不用记住每一件的价格，只盯着收银机上跳动的两个数：总额、件数。每扫一件，总额加上这件的价格，件数加一。扫完以后，那两个数就是答案。
>
> 对应到程序里：收银机上那两个数是**累加器**（这里是一个元组：总额和件数捆成一组）；一开始都是 0，这是 `fold` 的起步值；每扫一件做的事，是你交给 `fold` 的闭包。

```rust
// 命令式：用两个可变变量，一个记总功率，一个记台数
let mut total_power = 0.0;
let mut count = 0;
for server in fleet {
    total_power += server.power_draw();
    count += 1;
}
let avg = total_power / count as f64;

// === 函数式：用 fold 把迭代器（传送带）上的东西汇总成一个值 ===
let (total_power, count) = fleet.iter()
    .map(|s| s.power_draw())    // → 签名：Iterator::map<B,F>(self, f) -> Map<Self,F>
                                 //   对每个元素调用一次闭包，得到一条新的迭代器
    .fold((0.0, 0usize), |(sum, n), p| (sum + p, n + 1));
    // ↑ 签名：fold<B,F>(self, init, f) -> B。从左往右，把元素一个一个“折叠”进累加器
    //   起步值 init 是 (0.0, 0usize)：总功率 0，台数 0
    //   f: FnMut(B, Item) -> B：每来一个元素 p，就把累加器更新一次 —— sum 加上 p，n 加 1
    //   B 是累加器的类型（这里是一个元组）
let avg = total_power / count as f64;
```

如果你只是要求总和，还有更简单的写法：

```rust
// → 签名：Iterator::sum<S>(self) -> S where S: Sum<Item>
//   sum 是标准库（Rust 自带的工具箱）里现成的求和组合子，比亲手写 fold 更简洁
let total: f64 = fleet.iter().map(|s| s.power_draw()).sum();
```

> **📖 名词解释**
> - **`f64` / `usize`**：`f64` 是带小数的数；`usize` 是不带小数、也不带负号的整数，常用来表示“多少个”。`count as f64` 是把整数转成带小数的数，这样两边才能相除。
> - **`FnMut`**：闭包的能力清单之一：可以反复调用，而且允许改它记住的变量。

### 什么时候循环赢

**提前退出，而且中间的状态挺复杂：**

```rust
// 循环版：清楚、直接
let mut best_candidate = None;
for server in fleet {
    let score = evaluate(server);
    if score > threshold {
        if server.is_available() {
            best_candidate = Some(server);
            break; // 找到了——立即停止
        }
    }
}

// 函数式版本：乍一看很牵强（别扭）
let best_candidate = fleet.iter()
    .filter(|s| evaluate(s) > threshold)   // → filter<P>：只留下让判断成立的元素
    .find(|s| s.is_available());           // → 签名：find<P>(&mut self, predicate) -> Option<Self::Item>
                                            //   交回第一个让判断成立的元素；一找到就立刻停下（短路），不再往后走
```

等等——上面这个函数式版本，其实也挺清楚的。那就换一个它*真的*会输的例子：

**同时造出好几个结果：**

```rust
// 命令式：清楚。每个分支做的事都不一样
let mut warnings = Vec::new();
let mut errors = Vec::new();
let mut stats = Stats::default();

for event in log_stream {
    match event.severity {
        Severity::Warn => {
            warnings.push(event.clone());
            stats.warn_count += 1;
        }
        Severity::Error => {
            errors.push(event.clone());
            stats.error_count += 1;
            if event.is_critical() {
                alert_oncall(&event);
            }
        }
        _ => stats.other_count += 1,
    }
}

// 函数式版本：牵强、别扭，没人想读这样的代码
let (warnings, errors, stats) = log_stream.iter().fold(
    // → fold 用一个三元组（三个值捆成一组）做累加器：两个 Vec 和一个 Stats 同时更新
    (Vec::new(), Vec::new(), Stats::default()),
    |(mut w, mut e, mut s), event| {
        match event.severity {
            Severity::Warn => { w.push(event.clone()); s.warn_count += 1; }
            Severity::Error => {
                e.push(event.clone()); s.error_count += 1;
                if event.is_critical() { alert_oncall(event); }
            }
            _ => s.other_count += 1,
        }
        (w, e, s)   // → 每一步都必须交回更新后的累加器（这个元组）
    },
);
```

`fold` 版本*更长*，也*更难读*。而且它照样带着可变性：解构出来的累加器 `w`、`e`、`s`，还是得标上 `mut`。循环赢在：

- 几个结果同时建（警告列表、错误列表、统计数据）。
- 中间还夹着副作用（发告警）。
- 每个分支里做的是一连串语句（动作），不是一个能算出值的表达式。

> **📖 名词解释**
> - **短路（short-circuit）**：一有答案就停下，不再往后走。
> - **解构（destructure）**：把捆在一起的东西当场拆开，比如从元组里直接拿出 `w`、`e`、`s`。

**带 I/O 的状态机：**

最后一种情况：程序一边和外面打交道（I/O），一边记着“做到哪一步了”。

```rust
// 一个读取 token 的解析器——循环本身就是算法
let mut state = ParseState::Start;
loop {
    // ↓ 向 lexer 要下一个 token；? 表示：出错了就把错误交回去，后面的不做了
    let token = lexer.next_token()?;
    state = match state {
        // 现在在“刚开始”这一步：看拿到的 token 是什么，决定下一步是什么
        ParseState::Start => match token {
            Token::Keyword(k) => ParseState::GotKeyword(k),
            Token::Eof => break,
            _ => return Err(ParseError::UnexpectedToken(token)),
        },
        ParseState::GotKeyword(k) => match token {
            Token::Ident(name) => ParseState::GotName(k, name),
            _ => return Err(ParseError::ExpectedIdentifier),
        },
        // ...还有更多状态，这里没列出来
    };
}
```

这个例子，没有任何函数式写法比它更清楚。带着 `match state` 的循环，就是状态机最自然的表达。

> **📖 名词解释**
> - **状态机（state machine）**：进度记录册：记着做到第几步、每一步的中间结果是什么。
> - **解析器（parser）**：按规则看出一段文字的结构的程序。**词法分析器**（lexer）是给它打头阵的：先把文字切成一个个 **token**（单词符号，比如一个关键字、一个名字）。
> - **标识符（identifier）**：代码里给东西起的名字。
> - **`Eof`**：end of file，输入读到头了。

### 决策流程图

这一节怎么选，可以画成一张图。从最上面的方框“你在做什么？”开始，顺着箭头往下看：

```mermaid
flowchart TB
    START{你在做什么？}

    START -->|"将集合转换为<br/>另一个集合"| PIPE[使用迭代器链]
    START -->|"从集合计算<br/>单个值"| AGG{有多复杂？}
    START -->|"一次遍历<br/>产生多个输出"| LOOP[使用 for 循环]
    START -->|"带 I/O 或副作用<br/>的状态机"| LOOP
    START -->|"单个 Option/Result<br/>转换 + 默认值"| COMB[使用组合子]

    AGG -->|"求和、计数、最小值、最大值"| BUILTIN["使用 .sum()、.count()、<br/>.min()、.max()"]
    AGG -->|"自定义累加"| FOLD{累加器有修改<br/>或副作用吗？}
    FOLD -->|"否"| FOLDF["使用 .fold()"]
    FOLD -->|"是"| LOOP

    style PIPE fill:#d4efdf,stroke:#27ae60,color:#000
    style COMB fill:#d4efdf,stroke:#27ae60,color:#000
    style BUILTIN fill:#d4efdf,stroke:#27ae60,color:#000
    style FOLDF fill:#d4efdf,stroke:#27ae60,color:#000
    style LOOP fill:#fef9e7,stroke:#f1c40f,color:#000
```

### 侧边栏：作用域化可变性——里面命令式，外面函数式

> **📖 名词解释**
> - **代码块（block）**：用一对花括号 `{ }` 围起来的一段代码。
> - **表达式（expression）**：会算出一个值的东西。在 Rust 里，代码块也算表达式：块里最后一行只要不加分号，它算出的值就是整个块的值。
> - **作用域（scope）**：一个名字管得到的那对花括号。出了这对花括号，这个名字就不能再用了。
> - **重分配（reallocation）**：`Vec` 发现地方不够用时，去堆（仓库）重新要一块更大的地方，再把旧的东西搬过去。

先打个比方。

> **💡 生活比喻：草稿和定稿**
> 写作文的时候，草稿纸上你可以随便涂改。一旦定稿交上去，交出去的那份就不能再动了，但它还“活着”：老师照样可以读它。
>
> 对应到程序里：草稿纸是花括号里面的那一小块（作用域）；可以随便涂改的草稿是 `buf`，它带着 `mut`；交上去的定稿是 `samples`。“定稿交出去”就是所有权转移（move）：这份数据从此归 `samples`。

回到技术本身。Rust 的代码块是表达式，所以你可以把“可以修改”这件事，只留在拼装数据的那一小块里；拼完了，把结果交给外面一个不可变的变量：

```rust
// === 作用域化可变性：花括号里面随便改，交出去的结果不许再改 ===
use rand::random;
// rand 是一个专门产生随机数的工具库，random() 每调用一次给一个随机数

let samples = {
    // ↓ buf 前面的 mut，只在这对花括号里面管用
    let mut buf = Vec::with_capacity(10);  // → Vec::with_capacity(n)：一开始就要好放 10 个元素的地方，省得后面不够用再搬家（重分配）
    while buf.len() < 10 {
        let reading: f64 = random();
        buf.push(reading);                 // → Vec::push：在末尾添一个元素
        if random::<u8>() % 3 == 0 { break; } // 随机决定要不要提前停下
    }
    buf                                    // → 最后一行没加分号：它就是整块代码算出的值，buf 从这里交出去，归 samples
};
// samples 再也不能改了——里面有 1 到 10 个元素
```

对照比喻：花括号里面是草稿区，`buf` 只在那里可以改。块一结束，草稿就定稿交了出去，从此 `samples` 是不可变的。想再往里面添东西？编译器（做饭前检查菜谱的那位）会拦下来，`samples.push(...)` 这样的写法通不过编译。

**为什么不用迭代器链？** 你可能会想这样写：

```rust
let samples: Vec<f64> = std::iter::from_fn(|| Some(random()))
    // → from_fn<T, F>(f: F) -> FromFn<F>：每要一个元素，就调用一次闭包现造一个，串成一条传送带
    .take(10)                                  // → take(n)：最多拿 n 个元素，拿够就停
    .take_while(|_| random::<u8>() % 3 != 0)   // → take_while<P>：条件（谓词）成立就一直往下拿；碰到第一个不成立的元素就停，那个元素也不要
    .collect();
```

看着挺顺，其实有个坑。`take_while` 碰到第一个不满足条件的元素时，会连那个元素一起扔掉。所以这条链交出来的元素个数可能是 0 到 10 个；而上面命令式的写法保证至少有 1 个。你确实可以用 `scan` 或者 `chain` 绕个弯子把坑填上，但绕完以后，反而不如命令式版本清楚。

**真正轮到作用域化可变性出场的场景：**

| 场景 | 迭代器为什么使不上劲 |
|---|---|
| **排序后冻结**（`sort_unstable()` + `dedup()`） | 这两个方法干完活，交回来的都是 `()`（什么也没有），后面没法接着往下点。（如果用得上 itertools 的话，它提供了能接着点的 `.sorted().dedup()`） |
| **有状态的终止**（要不要停，看的是和数据本身无关的别的条件） | `take_while` 会把卡在边界上的那个元素也扔掉 |
| **分好几步把结构体填满**（每个字段从不同的地方取数据） | 找不到一条自然的、一步到底的管道 |

**说句实在话（诚实的校准）：** 大多数“搭一个集合”的任务，首选还是迭代器链，或者 [itertools](https://docs.rs/itertools)（一个第三方工具库，里面有很多现成的迭代器工具）。只有当搭建的逻辑里有分支、要提前退出，或者要做不适合串成一条管道的原地修改时，才用作用域化可变性。这种写法真正的价值，是让你看明白一件事：*一个变量“可以改”的范围，可以比它“活着”的范围小*。还拿比喻说：定稿交出去以后还要被读很久（活着），可是再也不能改了。这是 Rust 的一条基本原则，很多从 C++、C# 和 Python 转过来的开发者都会觉得意外。

---

## 8.4 `?` 运算符：函数式和命令式在这里碰头

> **📖 名词解释**
> - **`?` 运算符**：写在一个可能失败的表达式后面。结果是 `Ok(v)`（成功），就取出 `v` 往下走；结果是 `Err(e)`（失败），就立刻结束当前函数，把错误交回去。
> - **提前返回（early return）**：函数还没走到最后一行，就先 `return` 离开。
> - **传播（propagate）**：出了错自己不处理，把错误原样交给上一层。

`?` 运算符是 Rust 把两种风格捏到一起的最漂亮的一招。它本质上就是 `.and_then()` 加上提前返回。

先打个比方。

> **💡 生活比喻：办事大厅的三个窗口**
> 办一件事要过三个窗口：收材料、审核、盖章。
>
> - **`.and_then()` 的做法**：材料自动从一个窗口滑到下一个窗口，不用你拿着。任何一个窗口说“不合格”，材料就自动退回，后面的窗口都不用去了。
> - **`?` 的做法**：每过一个窗口，你把办到一半的材料装进一个贴了名字的文件夹，比如 `contents`、`table`、`valid`，再拿着它去下一个窗口。同样，只要有一个窗口说“不合格”，你当场拿着材料离开大厅，后面的窗口都不去。
>
> 对应到程序里：三个窗口是三步可能失败的操作；“材料滑到下一个窗口”是闭包链；“当场离开大厅”是提前返回；“不合格就退回”是自动传播错误。

```rust
// 用 and_then 串起来的链是这样...
fn load_config() -> Result<Config, Error> {
    read_file("config.toml")
        // → and_then<U,F>(self, op: F) -> Result<U, E>
        //   成功（Ok(x)）就把 x 交给下一步 op(x)，把可能失败的几步串起来；失败（Err(e)）就把错误原样传下去，后面几步都不做
        .and_then(|contents| parse_toml(&contents))
        .and_then(|table| validate_config(table))
        .and_then(|valid| Config::from_validated(valid))
}

// ...和下面这种写法完全等价
fn load_config() -> Result<Config, Error> {
    // → ? 运算符：拿到 Ok(v) 就取出 v 接着往下走；拿到 Err(e) 就立刻 return，
    //   交回去的是 From::from(e)（把错误换成本函数要交回的那种类型）
    //   效果和 and_then 一样，但可以提前返回，还能给每一步的半成品起名字（中间变量）
    let contents = read_file("config.toml")?;
    let table = parse_toml(&contents)?;
    let valid = validate_config(table)?;
    Config::from_validated(valid)
}
```

两种写法骨子里都是函数式的：出了错都会自动往回传，不用你一步一步写 `if` 去判断。区别在于，`?` 版本多给了你几个起了名字的中间变量。这在下面几种时候很有用：

- 过一会儿你还要再用一次 `contents`
- 你想给每一步加上 `.context("while parsing config")?`（出错时补一句“解析配置的时候出的错”，让错误信息好懂一些）
- 调试的时候，你想停下来看一看中间的值（**调试**，就是找出程序到底错在哪）

**反模式**（看起来行得通、其实会添麻烦的写法）：明明能用 `?`，却写一长串 `.and_then()`。如果链上每个闭包都长成 `|x| next_step(x)` 这样（拿到什么就原样交给下一步），那你其实是在重新发明 `?`，还把好读的程度弄丢了。

**也有 `.and_then()` 确实比 `?` 强的时候：**

```rust
// 在 Option 盒子里面做转换，不用提前返回
let port: Option<u16> = config.get("port")
    .and_then(|v| v.parse::<u16>().ok())
    // → and_then<U,F>：Option 版本。有东西（Some(x)）就把 x 交给 f 加工；没有（None）就还是 None
    //   v.parse::<u16>() -> Result<u16, ParseIntError>（成功是数字，失败是“解析出错”的错误）
    //   .ok() 把它换成 Option<u16>：成功变成 Some(数字)，失败变成 None
    .filter(|&p| p > 0 && p < 65535);
    // → Option::filter<P>(self, predicate) -> Option<T>
    //   里面的值满足条件就留着，不满足就变成 None
```

这里你没法用 `?`，因为根本没有可以返回的外层函数：你不是在把错误往外传，而是在现场一点一点搭出一个 `Option`。

---

## 8.5 构建集合：`collect()` 对比 push 循环

`collect()` 比大多数开发者以为的更能干。先打个比方：

> **💡 生活比喻：传送带尽头放什么箱子**
> 迭代器是一条传送带，元素一个一个送过来。`collect()` 就是传送带尽头收货的那个箱子。你放什么箱子，它就按什么方式装：
>
> - 放 `Vec`：按送来的顺序排成一列。
> - 放 `Result`：一边装一边验货。验到第一个坏的（`Err`），整箱直接退回，后面的不再验。
> - 放 `HashMap`：来的是一对一对的（键、值），按“键”上架，以后拿键来找值。
>
> 对应到程序里：能让 `collect()` 这样装进去的类型，都实现了一张叫 `FromIterator` 的能力清单，意思是“我能从传送带搭出自己”。

### 收集到 Result

```rust
// 命令式：把一串文字逐个解析成数字，碰到第一个错误就报错退出
let mut numbers = Vec::new();
for s in input_strings {
    // ↓ 解析失败时，把错误换成 Error::BadInput(...)，再用 ? 交回去
    let n: i64 = s.parse().map_err(|_| Error::BadInput(s.clone()))?;
    numbers.push(n);
}

// 函数式：把结果收集成一个 Result<Vec<_>, _>
let numbers: Vec<i64> = input_strings.iter()
    .map(|s| s.parse::<i64>().map_err(|_| Error::BadInput(s.clone())))
    // → map_err<F,E0>(self, op) -> Result<T, F>：只把错误换一种类型，成功的值原样不动
    .collect::<Result<_, _>>()?;
    // → collect 到 Result<Vec<_>, _>：Result 实现了 FromIterator（“能从传送带搭出自己”的能力清单），
    //   碰到第一个 Err 就停下（短路），和上面带 ? 的循环效果一样
```

> **📖 名词解释**
> - **`FromIterator`**：一张能力清单，意思是“给我一条传送带，我能用上面的元素搭出一个自己”。`Result` 和 `HashMap` 都实现了它。
> - **短路**：一旦能确定结果，就马上停下，不再往后看。

`collect::<Result<Vec<_>, _>>()` 这个技巧能用，靠的就是 `Result` 实现了 `FromIterator`。它碰到第一个 `Err` 就短路，效果和带 `?` 的循环一模一样。

### 收集到 HashMap

> **📖 名词解释**
> - **`HashMap`**：一张“拿键找值”的表。你给它一个键，它告诉你对应的值。
> - **元组（tuple）**：把几个值按顺序捆成的一组，比如一对（键, 值）。

```rust
// 命令式：先建一张空表，再一台一台往里放
let mut index = HashMap::new();
for server in fleet {
    index.insert(server.id.clone(), server);
}

// 函数式：每台服务器变成一对（键, 值），再一口气收集成表
let index: HashMap<_, _> = fleet.into_iter()
    .map(|s| (s.id.clone(), s))   // → 每个元素变成一对（键, 值）
    .collect();
    // → collect 到 HashMap：HashMap 实现了 FromIterator<(K,V)>（能从一串“键值对”搭出自己），
    //   写上类型标注 HashMap<_, _>，编译器就知道键和值各是什么类型
```

### 收集到 String

```rust
// 命令式：字段之间补逗号（第一个字段前面不补），再一个一个接到字符串后面
let mut csv = String::new();
for (i, field) in fields.iter().enumerate() {
    if i > 0 { csv.push(','); }
    csv.push_str(field);
}

// 函数式：一行，用逗号把所有字段连起来
let csv = fields.join(",");

// 或者，要做更复杂一点的格式（给每个字段加引号）：
let csv: String = fields.iter()
    .map(|f| format!("\"{f}\""))        // → 给每个字段两头加上引号
    .collect::<Vec<_>>()                 // → 先收集成 Vec<String>（要申请内存）
    .join(",");                          // → slice::join(separator)：用分隔符把它们连成一个 String
```

注意：最简单的 `fields.join(",")` 一行就够，连 `collect()` 都不用。

### 循环版本何时胜出

`collect()` 每次都要分配内存，造出一个全新的集合。如果你要的是*原地修改*，那循环既更清楚又更快：

> **📖 名词解释**
> - **分配（allocation）**：向堆（仓库）申请一块新的内存。
> - **原地修改（in place）**：就在原来那份上改，不另做一份。

```rust
// 原地修改（就在原来那份上改，不另做一份）——没有更合适的函数式写法
for server in &mut fleet {
    if server.needs_refresh() {
        server.refresh_telemetry()?;
    }
}
```

硬要写成函数式，得用 `.iter_mut().for_each(|s| { ... })`，可那不过是一个多了点语法的循环。

---

## 8.6 把模式匹配当函数分发来用

Rust 的 `match` 其实是个函数式的语法结构，可大多数开发者用的是命令式的思路。下面换成函数式的视角来看：

> **📖 名词解释**
> - **模式匹配（`match`）**：把一个值拆开看“是哪种情况”，每种情况对应一段处理代码。
> - **函数分发（dispatch）**：根据情况，把活派给对应的那段处理代码。
> - **定义域 / 值域**：数学课上讲函数时，所有允许的输入叫“定义域”，所有可能的输出叫“值域”。

### match 作为查找表

> **💡 生活比喻：价目表**
> 奶茶店的价目表，左边写品名，右边写价钱。来了一个品名，照表查出价钱就行，不用一个一个问“是不是珍珠奶茶？是不是柠檬茶？”。
>
> 对应到程序里：`if/else` 链就是一个一个问；`match` 是一张照着查的**查找表**，左边是状态码（输入），右边是提示文字（输出）。更好的是，编译器会检查你的价目表有没有把所有品名都写上。

```rust
// 命令式思路：“一个一个问：是这种吗？是那种吗？”
fn status_message(code: StatusCode) -> &'static str {
    if code == StatusCode::OK { "Success" }
    else if code == StatusCode::NOT_FOUND { "Not found" }
    else if code == StatusCode::INTERNAL { "Server error" }
    else { "Unknown" }
}

// 函数式思路：“照表查：输入（定义域）对应哪个输出（值域）”
fn status_message(code: StatusCode) -> &'static str {
    match code {
        StatusCode::OK => "Success",
        StatusCode::NOT_FOUND => "Not found",
        StatusCode::INTERNAL => "Server error",
        _ => "Unknown",
    }
}
```

`match` 版本不只是风格好看，编译器还会替你检查**穷尽性**——每种情况是不是都列全了。以后你给 `StatusCode` 添一个新的变体（枚举这个“多选一”的盒子里多了一种情况），每一个漏掉它的 `match` 都会变成编译错误，提醒你补上。而 `if/else` 链不会提醒：新情况会悄悄落进最后的默认分支，谁也不吭声。

### match + 解构作为管道

> **📖 名词解释**
> - **解构（destructuring）**：把盒子拆开，直接取出里面的零件，比如从一条命令里直接取出它的 `key`。
> - **递归（recursion）**：一个函数自己调用自己。

> **💡 生活比喻：分拣包裹**
> 快递站按包裹的种类分拣：信件走一个口，小包裹走一个口；大箱子则拆开来，里面的每一件再按同样的规则分一遍。每个口最后交出去的，都是同一种规格的回执。
>
> 对应到程序里：包裹的种类是 `Command` 的各个变体；拆包裹是解构；大箱子是 `Batch`，它里面的每一件再交给 `execute` 处理一遍，这就是递归。

```rust
// 执行命令——每个分支都把命令拆开（解构），再变成一个同类型的 Response
fn execute(cmd: Command) -> Result<Response, Error> {
    match cmd {
        // → db.get -> Result<Value, Error>，.map(Response::Value) 把成功的值包成 Response::Value
        Command::Get { key } => db.get(&key).map(Response::Value),
        Command::Set { key, value } => db.set(key, value).map(|_| Response::Ok),
        Command::Delete { key } => db.delete(&key).map(|_| Response::Ok),
        Command::Batch(cmds) => cmds.into_iter()
            .map(execute)                              // → 每条子命令再交给 execute 自己处理（递归）
            .collect::<Result<Vec<_>, _>>()            // → 收集成一个 Result：只要有一条出错，整体就是 Err
            .map(Response::Batch),                     // → 全部成功时，把这一串结果包成 Response::Batch
    }
}
```

每个分支都是一个表达式，算出来的都是同一种类型。这就是把模式匹配当函数分发来用：`match` 的一排分支，本质上就是一张函数表——拿枚举的变体当查表的钥匙，查到哪一行，就用哪一行的办法。

---

## 8.7 在自己定义的类型上链式调用方法

函数式风格不是标准库类型的专利。**构建器模式**和**流式 API**，说穿了就是换了身衣服的函数式编程：

> **📖 名词解释**
> - **构建器模式（builder pattern）**：先造一个“半成品”，再用一个接一个的方法往上面加要求，最后一步才交出成品。
> - **流式 API（fluent API）**：能把方法一个接一个点下去的 API，读起来像一句话。
> - **`self` / `Self`**：`self` 是“现在这个值自己”；`Self` 是“现在这个类型自己”。

> **💡 生活比喻：点奶茶**
> 你对店员说：“一杯奶茶，加珍珠，去冰，少糖，加奶盖。”每说一句，店员手上的那杯就按你的要求调整一下，还是“这一杯”。最后你说“下单”，才真正做出一杯奶茶。
>
> 对应到程序里：手里的“这一杯”是 `self`（那个半成品）；每句要求是一个方法，它收下这一杯、调整完再交回来（`Self`）；“下单”是 `build()`，交出最终的 `Query`。

```rust
// 这是一条搭在你自己定义的类型上的组合子链
// → 构建器模式：每个方法都收下 self（手里的半成品），改完再交回 Self，所以能一个接一个往下点
let query = QueryBuilder::new("servers")
    .filter("status", Eq, "active")     // → 每一步收下（或者借到）半成品，再交回同一个类型
    .filter("rack", In, &["A1", "A2", "B1"])
    .order_by("temperature", Desc)
    .limit(50)
    .build();                            // → 收尾方法：把 builder（半成品）用掉，交出最终的 Query
```

**关键的领悟：** 如果你的类型上有这样的方法——收下 `self`，交回 `Self`（或者换了一种类型的结果）——那你就已经造出了一个组合子。前面“函数式还是命令式”的那套判断，在这里照样管用：

> **📖 名词解释**
> - **纯转换 / 纯函数（pure function）**：只做计算的代码。给它什么，就算出什么，不读文件、不联网，也不改外面的东西。
> - **I/O**：输入 / 输出，也就是读文件、写文件这类和外界打交道的操作。
> - **副作用（side effect）**：除了算出结果，还让外面的世界变了样，比如通知了别人。

> **💡 生活比喻：在纸上算，和出门跑腿**
> 纯转换像在纸上算题：不碰外面的世界，给什么就算什么。I/O 像出门跑腿：可能扑空（失败），还会让外面的世界变了样。副作用也是让外面变了样的事。
>
> 一条链里只要混进了跑腿的活，读代码的人就分不清：哪几个调用可能失败，哪几个会改变外面的世界，真正的“算题”到底发生在哪一行。所以更好的做法是：跑腿的活放在两头，中间那一段只算题。

```rust
// 好：能一路点下去，因为每一步都只是简单地设置一项
let config = Config::default()
    // → Default::default()：交出一份每一项都是默认值的配置；with_* 收下 self、交回 Self（是组合子）
    .with_timeout(Duration::from_secs(30))
    .with_retries(3)
    .with_tls(true);
    // → Duration::from_secs(u64) -> Duration：造出一段时间，这里是 30 秒

// 坏：也能一路点下去，但这条链里混了太多不相干的活
let result = processor
    .load_data(path)?       // 读文件（I/O，和外界打交道）
    .validate()             // 只做转换（纯转换）
    .transform(rule_set)    // 只做转换（纯转换）
    .save_to_disk(output)?  // 存文件（I/O，和外界打交道）
    .notify_downstream()?;  // 通知别人（副作用）

// 更好：中间那段“只做转换”的管道留着，把 I/O 挪到两头
let data = load_data(path)?;
let processed = data.validate().transform(rule_set);
save_to_disk(output, &processed)?;
notify_downstream()?;
```

当一条链混进了纯转换和 I/O 时，它就靠不住了：读者没法分辨哪些调用可能失败、哪些有副作用，真正的数据转换又发生在哪里。

---

## 8.8 性能：两种写法其实一样

一个常见的误会：“函数式风格有那么多闭包，还要分配内存，肯定更慢。”

在 Rust 里，事实是：**迭代器链编译出来，和手写循环是同样的机器码。** LLVM 会把闭包调用内联，把迭代器适配器这些中间的结构体全部消掉，最后常常得到一模一样的汇编代码。这叫*零成本抽象*：它不是一句美好的口号，而是验证过的事实。

> **📖 名词解释**
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的代码和亲手写的高效代码一样快，不多花性能。
> - **LLVM**：Rust 编译器背后负责优化代码、生成机器码的工具。
> - **机器码（machine code）**：CPU 真正能直接执行的指令。
> - **汇编代码（assembly）**：机器码的“文字版”，一条对应一条指令，人勉强能读。
> - **内联（inline）**：把要调用的代码直接展开写进来，省掉一次跳转。
> - **release 构建**：打算正式发布时用的编译方式，编译器会努力做优化。

```rust
// === 零成本抽象：函数式链与命令式循环生成相同汇编 ===
// 下面两段，在 release 构建（正式发布用的编译方式，会做优化）里，生成的汇编代码是一样的：

// 函数式
let sum: i64 = (0..1000).filter(|n| n % 2 == 0).map(|n| n * n).sum();
// → filter/map 是惰性适配器（先不动手），sum 是消费适配器（走到这里才真正开始算）
//   LLVM 把闭包内联（直接展开写进来）之后，就和下面的循环等价

// 命令式
let mut sum: i64 = 0;
for n in 0..1000 {
    if n % 2 == 0 {
        sum += n * n;
    }
}
```

**唯一的例外：**`.collect()` 会分配内存。可以这么想：传送带尽头每放一次箱子，就得新买一个箱子。如果你写的是 `.map().collect().iter().map().collect()` 这样连着收两次，中间造出一个用完就扔的集合，那这笔买箱子的钱就得你出，而循环版本压根不用花。解决办法有两个：把适配器直接一个接一个串下去，把中间的 `collect` 去掉；或者，如果你因为别的原因确实需要那个中间集合，那就用循环。

---

## 8.9 品味测试：转换对照表

下面这张参考表，专治最常见的“我写了 6 行，其实 1 行就能搞定”：

| 命令式写法 | 函数式等价物 | 什么时候优先用函数式 |
|---|---|---|
| `if let Some(x) = opt { f(x) } else { default }` | `opt.map_or(default, f)` | 两边都是短短的表达式时 |
| `if let Some(x) = opt { Some(g(x)) } else { None }` | `opt.map(g)` | 总是——这正是 `map` 的用途 |
| `if condition { Some(x) } else { None }` | `condition.then_some(x)` | 总是 |
| `if condition { Some(compute()) } else { None }` | `condition.then(compute)` | 总是 |
| `match opt { Some(x) if pred(x) => Some(x), _ => None }` | `opt.filter(pred)` | 总是 |
| `for x in iter { if pred(x) { result.push(f(x)); } }` | `iter.filter(pred).map(f).collect()` | 当这条管道短到一屏就能看完时 |
| `if a.is_some() && b.is_some() { Some((a?, b?)) }` | `a.zip(b)` | 总是——`.zip()` 说的就是这个意思 |
| `match (a, b) { (Some(x), Some(y)) => x + y, _ => 0 }` | `a.zip(b).map(\|(x,y)\| x + y).unwrap_or(0)` | 看情况——取决于写出来有多复杂 |
| `iter.map(f).collect::<Vec<_>>()[0]` | `iter.map(f).next().unwrap()` | 不要为了一个元素就去分配一个 `Vec` |
| `let mut v = vec; v.sort(); v` | `{ let mut v = vec; v.sort(); v }` | Rust 标准库没有 `.sorted()`（用 itertools） |

---

## 8.10 反模式

> **📖 名词解释**
> - **反模式（anti-pattern）**：看起来行得通、其实会给自己和别人添麻烦的写法。这一节讲两种走极端的写法：函数式用过头，和用得不够。

### 过度函数化：一条 5 层深、没人看得懂的链

> **💡 生活比喻：一口气说太长的句子**
> “把那个放进箱子里再把箱子搬到车上再把车开到仓库再把箱子卸下来再……”，听的人听到一半就忘了开头。拆成几句，每一句给个名字，就好懂了。
>
> 对应到程序里：长句子是链；拆成几句、给个名字，就是用起了名字的中间变量把链断开。

```rust
// 这不是优雅。这是个谜题。
let result = data.iter()
    .filter_map(|x| x.metadata.as_ref())   // → filter_map：筛选和变换一起做
    .flat_map(|m| m.tags.iter())           // → flat_map<U,F>：把每个元素摊开，变成好几个
    .filter(|t| t.starts_with("env:"))
    .map(|t| t.strip_prefix("env:").unwrap()) // → str::strip_prefix(&self, p) -> Option<&str>：开头是 p 就把 p 去掉、交出剩下的，否则给 None
    .filter(|env| allowed_envs.contains(env))
    .map(|env| env.to_uppercase())
    .collect::<HashSet<_>>()               // → collect 成 HashSet（不许有重复元素的集合），顺便把重复的去掉
    .into_iter()
    .sorted()                              // → itertools 这个工具库加的扩展：收集起来原地排好序，还能接着往下点
    .collect::<Vec<_>>();
```

经验之谈：一条链超过大约 4 个适配器时，就用起了名字的中间变量把链断成几段，或者把其中一段抽出来，写成一个帮忙的小函数（辅助函数）：

```rust
let env_tags = data.iter()
    .filter_map(|x| x.metadata.as_ref())
    .flat_map(|m| m.tags.iter());

let allowed: Vec<_> = env_tags
    .filter_map(|t| t.strip_prefix("env:"))
    .filter(|env| allowed_envs.contains(env))
    .map(|env| env.to_uppercase())
    .sorted()
    .collect();
```

### 函数化不足：明明有现成的词，还用 C 风格的循环

反过来，函数式用得太少也是问题。学外语时，明明有一个词能表达的意思，你却用二十个词绕着解释，听着就累。下面这几段 C 风格的循环就是这样：Rust 其实有现成的词。

> **📖 名词解释**
> - **C 风格循环**：像 C 语言那样，自己管一个“找到没有”的标记变量、自己写 `break` 的老式写法。

```rust
// 这一大段，其实只是一个 .any()
let mut found = false;
for item in &list {
    if item.is_expired() {
        found = true;
        break;
    }
}

// 改成这样
// → Iterator::any<F>(&mut self, f) -> bool：只要有一个元素让条件成立，就返回 true（找到就停，不再往后看）
let found = list.iter().any(|item| item.is_expired());
```

```rust
// 这一大段，其实只是一个 .find()
let mut target = None;
for server in &fleet {
    if server.id == target_id {
        target = Some(server);
        break;
    }
}

// 改成这样
// → Iterator::find<P>(&mut self, predicate) -> Option<Self::Item>
//   交回第一个满足条件的元素的引用；找到就停，不再往后看
let target = fleet.iter().find(|s| s.id == target_id);
```

```rust
// 这一大段，其实只是一个 .all()
let mut all_healthy = true;
for server in &fleet {
    if !server.is_healthy() {
        all_healthy = false;
        break;
    }
}

// 改成这样
// → Iterator::all<F>(&mut self, f) -> bool：每个元素都满足条件才返回 true（一碰到不满足的就返回 false，不再往后看）
let all_healthy = fleet.iter().all(|s| s.is_healthy());
```

标准库提供这些方法是有原因的。把这些“词”学会，再看到那一大段循环，你一眼就能认出它其实是哪个词：**any** 是“有没有一个”，**all** 是“是不是全都”，**find** 是“找第一个”。

---

## 关键要点

> - **`Option` 和 `Result` 是单元素集合**（最多只装一个元素）。它们的组合子（`.map()`、`.and_then()`、`.unwrap_or_else()`、`.filter()`、`.zip()`）能替掉大多数 `if let` / `match` 的样板代码（每次都得照着抄一遍的固定写法）。
> - **用 `bool::then_some()`**——凡是 `if cond { Some(x) } else { None }` 这种写法，在所有情况下都可以换成它。
> - **数据管道里，迭代器链赢**——filter、map、collect 中间没有可变状态。编译出来和循环是同样的机器码。
> - **多输出的状态机里，循环赢**——当你要同时搭几个集合、在分支里做 I/O，或者管理状态切换的时候。
> - **`?` 运算符是两全其美**——既有函数式的自动传播错误，又有命令式的好读。
> - **链长到大约 4 个适配器就断开**——用起了名字的中间变量让它更好读。函数式用过头，和用得不够一样糟糕。
> - **把标准库的“词”学起来**——`.any()`、`.all()`、`.find()`、`.position()`、`.sum()`、`.min_by_key()`——每一个都能用一次“说清自己想干什么”的调用，替掉好几行循环。

> **另请参阅：**[第 7 章](ch07-closures-and-higher-order-functions.md) 讲闭包的内部机制和一层层的 `Fn` trait。[第 10 章](ch10-error-handling-patterns.md) 讲错误处理的组合子模式。[第 15 章](ch15-crate-architecture-and-api-design.md) 讲怎样设计流式 API。

---

### 练习：把命令式改写成函数式 ★★（约 30 分钟）

> **📖 名词解释**
> - **重构（refactor）**：程序做的事不变，只把写法改一改。
> - **累加器（accumulator）**：一边遍历一边更新的那个“累计值”，比如越加越大的 `total_power`。

下面这个函数是用命令式写的。请把它重构成函数式风格。改完以后，再找出函数式版本有一处*反而更差*的地方，并说明为什么。

```rust
fn summarize_fleet(fleet: &[Server]) -> FleetSummary {
    let mut healthy = Vec::new();
    let mut degraded = Vec::new();
    let mut failed = Vec::new();
    let mut total_power = 0.0;
    let mut max_temp = f64::NEG_INFINITY;

    for server in fleet {
        match server.health_status() {
            Health::Healthy => healthy.push(server.id.clone()),
            Health::Degraded(reason) => degraded.push((server.id.clone(), reason)),
            Health::Failed(err) => failed.push((server.id.clone(), err)),
        }
        total_power += server.power_draw();
        if server.max_temperature() > max_temp {
            max_temp = server.max_temperature();
        }
    }

    FleetSummary {
        healthy,
        degraded,
        failed,
        avg_power: total_power / fleet.len() as f64,
        max_temp,
    }
}
```

<details>
<summary>🔑 解答</summary>

`total_power` 和 `max_temp` 这两处，能干干净净地改写成函数式：

> **📖 名词解释**
> - **turbofish**：`::<...>` 这种写法的绰号。用它可以直接告诉编译器空格里该填什么类型，比如 `::<f64>` 就是“结果要 f64”。

```rust
fn summarize_fleet(fleet: &[Server]) -> FleetSummary {
    // → sum::<f64>()：必须用 turbofish（::<f64>）说明要求和成 f64 类型，否则编译器猜不出来
    let avg_power: f64 = fleet.iter().map(|s| s.power_draw()).sum::<f64>()
        / fleet.len() as f64;

    let max_temp = fleet.iter()
        .map(|s| s.max_temperature())
        .fold(f64::NEG_INFINITY, f64::max);
        // ↑ fold(init, f)：f64::max 是 fn(f64,f64)->f64，也就是“两个数里取大的”
        //   也可以写成 .fold(f64::NEG_INFINITY, |a, b| a.max(b))

    // 但把服务器分成三堆（三分区），用循环更好。
    // 函数式写法要么得把整队服务器过三遍，
    // 要么得用 fold，拖着一个装了三个可变累加器的别扭东西。
    let mut healthy = Vec::new();
    let mut degraded = Vec::new();
    let mut failed = Vec::new();

    for server in fleet {
        match server.health_status() {
            Health::Healthy => healthy.push(server.id.clone()),
            Health::Degraded(reason) => degraded.push((server.id.clone(), reason)),
            Health::Failed(err) => failed.push((server.id.clone(), err)),
        }
    }

    FleetSummary { healthy, degraded, failed, avg_power, max_temp }
}
```

**为什么把服务器分成三堆（三分区）这件事，循环更好：** 函数式版本要么得跑三遍 `.filter().collect()`（遍历次数变成 3 倍），要么得用 `.fold()`，拖着一个元组，里面塞三个 `mut Vec` 累加器——那不过是把循环用更难看的语法重写了一遍。命令式的循环只遍历一遍，更清楚、更高效，以后想加新东西也更容易。

</details>

***
