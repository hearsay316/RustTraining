## 最佳实践

> **你将学到什么：** 怎样用类型来设计，让错误的值根本写不出来（`enum`、`Option`、`Result`）；怎样选一套错误处理的策略（`unwrap`、`thiserror`、`anyhow`）；哪些 JavaScript 习惯该改掉；编译器拒绝你的代码时该怎么办（`rustc --explain E0382`、给每一步起名字、缩小借用的范围）。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **最佳实践（best practices）**：前人踩过坑以后总结出来的好做法。照着做，能少走弯路。
> - **类型（type）**：一个值属于哪一类的说明，比如“这是一个数字”“这是一段文字”。第 3 章讲过 Rust 的基本类型。
> - **枚举（enum）**：“多选一”的盒子：一个值只能是列出的其中一种情况，第 6 章讲过。
> - **`Option`**：盒子里可能有也可能没有（`Some` / `None`）。
> - **`Result`**：一次操作的成功或失败（`Ok` / `Err`）。
> - **`unwrap()`**：打开一个 `Option` 或 `Result` 的写法。里面是 `None` 或 `Err`，程序就直接停下来。
> - **`panic!`**：Rust 发现程序有 bug（程序员自己的疏忽）时的喊停办法：打印一句消息，然后结束程序。
> - **thiserror 和 anyhow**：Rust 社区写好的两个 crate（包），都用来处理错误。thiserror 帮你写出自己的错误类型，anyhow 给你一个什么错误都装得下的类型。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。它的名字叫 `rustc`。
> - **报错码（error code）**：编译器拒绝你的代码时给出的编号，比如 `E0382`。`rustc --explain E0382` 这条命令的意思是“请编译器解释一下 `E0382` 是怎么回事”。
> - **借用（borrow）**：不动所有权，只是向主人借来用一用。用完要还，东西还是主人的。第 7 章讲过。

前面的章节教你的是一个个零件，这一章讲的是怎样把它们装起来：动手之前先想什么，错误怎样处理，哪些习惯要扔掉，编译器说“不行”的时候该怎么办。

***

## 用 Rust 的方式思考：让类型来干活

在 JavaScript 里，一个值要等程序运行起来以后才见分晓，几乎可以是任何东西，所以代码得自己检查：`if (!user)`（“要是没有 `user`”），`if (typeof x === "number")`（“要是 `x` 是数字”）。TypeScript（给 JavaScript 加上类型标注的一种写法，会提前检查类型）会在程序运行之前加上检查，但只检查你写了类型的地方，而且一个 `any`（TypeScript 里意思是“什么都行”的一种类型）就能把检查关掉。Rust 让你把这些检查搬进类型里。

### 只可能有这几种情况

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **对象（object）**：把几样相关的数据打包在一起的东西，比如一个用户有名字、有状态。
> - **字段（field）**：对象里的一项，写作 `名字: 值`。
> - **布尔值（boolean）**：只有 `true`（是）和 `false`（否）两个值的类型。
> - **`const`**：用来声明一个之后不能再改的名字。名字本身不能再指向别处，但它指着的那个对象还是可以改的，比如给其中一项换个值。
> - **`&&`**：读作“而且”。两边都是 `true`，结果才是 `true`。
> - **`console.log(…)`**：把括号里的东西打印出来，相当于 Rust 的 `println!`。
> - **变体（variant）**：枚举里列出的一种情况，比如 `Status` 的 `Active`。

在 JavaScript 里，一个对象用几个松散的字段来描述自己的状态，没有任何东西阻止其中两个互相矛盾。要等程序跑起来，你才会发现。

```js
// JavaScript —— 三个各自为政的字段，其中有一种组合根本不该存在
const user = { name: "Ada", isActive: true, isBanned: false };
user.isBanned = true;                          // 一个被封禁、却仍然处于激活状态的用户
console.log(user.isActive && user.isBanned);   // true —— 一个本该不可能出现的状态，却没有任何东西拦住它
```

上面这段 JavaScript 代码做的事：`const user = { … }` 造了一个对象，里面有三项：名字 `name` 是 `"Ada"`，`isActive`（“是否激活”）是 `true`，`isBanned`（“是否被封禁”）是 `false`。第二行 `user.isBanned = true` 把“是否被封禁”改成了“是”，可“是否激活”还是“是”。最后一行的 `&&` 读作“而且”：两边都是 `true`，结果才是 `true`。这里两边都是 `true`，所以打印出 `true`：一个被封禁却仍然激活的用户，程序里没有任何东西拦住它。

```rust
// Rust —— 枚举恰好只有三个变体，所以写不出第四种状态
enum Status { Active, Inactive, Banned }

struct User {
    name: String,
    status: Status,       // 一个字段，代替两个可能互相矛盾的布尔值
}

fn can_log_in(user: &User) -> bool {
    match user.status {
        Status::Active => true,
        Status::Inactive | Status::Banned => false,
    }
}

fn main() {
    let user = User { name: String::from("Ada"), status: Status::Banned };
    println!("{}: can log in = {}", user.name, can_log_in(&user));   // Ada: can log in = false（打印出来的结果）
    // let other = Status::Paused;   // ❌ error[E0599]: no variant, associated function, or constant named `Paused` found for enum `Status`（在枚举 `Status` 里找不到叫 `Paused` 的变体、函数或常量）
}
```

上面这段 Rust 代码做的事：`enum Status { … }` 定义了一个枚举，里面恰好有三种情况（变体）：`Active`（激活）、`Inactive`（未激活）、`Banned`（封禁）。`struct User` 只有名字和状态两个字段，原来那两个各自为政的布尔值，换成了一个 `status`。`can_log_in` 函数用 `match` 按状态来判断：只有 `Active` 才返回 `true`。`main` 里造了一个被封禁的用户 `Ada`，所以打印出 `Ada: can log in = false`。最后那个被注释掉的 `Status::Paused` 是想再造出第四种状态“暂停”，枚举里没有它，编译器直接拒绝，报 `E0599`。自己运行这一段时，编译器还会给一条警告：``variants `Active` and `Inactive` are never constructed``（`Active` 和 `Inactive` 这两个变体从来没有被造出来过）。因为这个小程序里只造了被封禁的 `Ada`。它不是错误：真实的项目里会造出各种状态的用户，这条警告也就没了。

> **💡 生活比喻**
> 一台电风扇的旋钮只能指向“关”“低风”“高风”三档之一。旋钮转到“低风”，就不可能同时是“高风”，也不用再写一张纸条去检查“会不会两个档同时开着”。相反，要是换成几个各自独立的开关，就可能出现“低风和高风同时按下”这种根本不该有的组合。
>
> 对应到程序里：旋钮是字段 `status`，它的类型是枚举 `Status`；三个档位是三个变体；各自独立的开关是 JavaScript 里那两个各自为政的布尔值（`isActive` 和 `isBanned`）；“不用再写的检查”，是你在 JavaScript 里本来要写的那句 `if`（比如“要是激活，而且没被封禁”），有了旋钮它就用不着了。

这个做法有一个名字，叫**让不合法的状态根本表示不出来**（making invalid states unrepresentable）：“既激活又封禁”不是一个任何人能造出来的值，所以你本来要写的那句检查不需要了，测试也不会漏掉它。而且 `can_log_in` 必须处理每一个变体：漏掉一个，程序就编译不过。`Option<T>` 和 `Result<T, E>` 是同一个思路，分别对付“可能没有东西”和“这件事失败了”。所以写函数时先写签名（signature，也就是函数的名字、参数和返回类型），再问一句：调用的人能不能传一个没有意义的值进来？能的话，就改类型，直到答案是“不能”：该用枚举的地方别用 `String`；该用 `struct UserId(u32)` 的地方别直接用 `u32`（`struct UserId(u32)` 是一个只装着一个 `u32` 的小结构体，这样“用户编号”和普通数字就成了两种不同的类型，谁也冒充不了谁）。

### 每种状态只带自己要的数据

`Status` 的三个变体都只是一个名字。更多的时候，每种状态还带着自己的数据：包裹在运输中，就得有运单号；已签收，就得有签收人。在 JavaScript 里，最省事的写法是把所有字段都放进同一个对象，不管现在是什么状态。

```js
// JavaScript —— 一条记录带着所有字段，不管现在是什么状态
const parcel = { state: "moving", tracking: null, signedBy: null };   // 运输中，却没有运单号
function describe(parcel) {
  if (parcel.state === "waiting") return "not shipped yet";
  if (parcel.state === "moving") return "on its way: " + parcel.tracking;
  return "signed by " + parcel.signedBy;
}
console.log(describe(parcel));   // on its way: null —— 程序没出错，却把一句错话交了出去
```

上面这段 JavaScript 代码做的事：对象 `parcel`（包裹）有三个字段：`state`（状态）是 `"moving"`（运输中），`tracking`（运单号）和 `signedBy`（签收人）都是 `null`（JavaScript 里表示“这里没有值”的特殊值，第 6 章讲过）。函数 `describe`（描述）按状态拼一句话。它先问 `parcel.state === "waiting"`（`===` 是严格相等，两边完全一样才成立）成不成立：成立，说明包裹在等待揽收，交回 `not shipped yet`（还没发出）；不成立，再问状态是不是 `"moving"`（运输中），是就交回 `on its way:`（在路上），后面用 `+` 接上运单号；两种都不是，就一律当作已签收，交回签收人的名字。这个包裹正在运输中，却没有运单号。`+` 会把它接上的东西变成文字，`null` 变成的文字就是 `null` 这四个字母，于是打印出 `on its way: null`。程序没有报错，却把一句错话交了出去。它和开头那个“既激活又封禁”的用户是同一种毛病：几个字段各管各的，凑出了一个不该存在的组合。

```rust
// Rust —— 每个变体只带这种状态需要的数据，要的字段不写就造不出来
enum Parcel {
    Waiting,                             // 等待揽收：什么都不用带
    Moving { tracking: String },         // 运输中：必须带运单号
    Delivered { signed_by: String },     // 已签收：必须带签收人的名字
}

fn describe(parcel: &Parcel) -> String {
    match parcel {
        Parcel::Waiting => String::from("not shipped yet"),
        Parcel::Moving { tracking } => format!("on its way: {tracking}"),
        Parcel::Delivered { signed_by } => format!("signed by {signed_by}"),
    }
}

fn main() {
    let parcels = [
        Parcel::Waiting,
        Parcel::Moving { tracking: String::from("SF123") },
        Parcel::Delivered { signed_by: String::from("Ada") },
    ];
    for parcel in &parcels {
        println!("{}", describe(parcel));   // not shipped yet，然后是 on its way: SF123，最后是 signed by Ada（打印出来的结果）
    }
    // let broken = Parcel::Moving { };   // ❌ error[E0063]: missing field `tracking`（少了字段 `tracking`）
}
```

上面这段 Rust 代码做的事：枚举 `Parcel` 的三个变体各带各的数据：`Waiting`（等待揽收）什么都不带；`Moving { tracking: String }`（运输中）必须带一个运单号；`Delivered { signed_by: String }`（已签收）必须带签收人的名字。`describe` 用 `match` 分情况，`Parcel::Moving { tracking }` 在对上变体的同时，把里面的运单号交给变量 `tracking`（带数据的变体，第 6 章讲过）。`main` 造了三个包裹，依次打印 `not shipped yet`、`on its way: SF123`、`signed by Ada`。最后那个被注释掉的 `Parcel::Moving { }` 想造一个没有运单号的运输中包裹：编译器报 `E0063`，说少了字段 `tracking`。

这里省掉的，是你本来要写的那种检查：“要是正在运输，运单号在不在？”数据挪进了变体，这个问题就不存在了。反过来，要是你把这条记录写成一个结构体：一个 `state` 字段，再加两个 `Option<String>` 字段——毛病就回来了：`Some` 照样能出现在不该出现的状态旁边。“再说三条”里说的“伪装的枚举”，指的就是这种结构体。

### 先是对手，后来是帮手

> **📖 名词解释**（这一节的新面孔）
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。它多了一步编译检查，能在程序运行之前发现很多错误。
> - **esbuild 和 Babel**：JavaScript 世界里两个常见的工具，负责把新写法的代码转成浏览器能运行的 JavaScript。它们只做转换，不检查类型。

刚开始，你写的东西大多会被编译器打回来。把它看成两个阶段。头一个阶段，它是你的**对手**：你把一条规则写进类型，编译器就把所有违反这条规则的地方列出来，这份清单就是你要干的活。后一个阶段，它是你的**帮手**：以后每一次编译，这条规则都会被重新检查一遍。给 `Status` 加一个变体，每一个忘了处理它的 `match` 都会编译不过，还带着文件名和行号（[第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md)）；改一个字段的名字，每一处用到它的地方都变成报错，直到你改完。在 JavaScript 里，你只能自己搜索，然后祈祷没漏掉。TypeScript 也会给你一份类似的清单，但它的检查是另一个工具，只负责报告：JavaScript 照样能跑，esbuild 和 Babel 这类工具还会直接把类型删掉，根本不检查。在 Rust 里，做检查的就是编译器本身。

> **💡 生活比喻**
> 老师批改作文时，手里有一份固定的评分标准。第一篇交上去，老师把所有不合标准的地方用红笔一条条列出来，这份清单就是你接下来要改的。等你全改完，以后每写一篇，老师都按同一份标准再批一遍，一条都不会漏。
>
> 对应到程序里：评分标准是你写进类型里的规则；红笔列出的清单是编译器的报错，带着文件名和行号；“每写一篇都再批一遍”，是每一次编译都会重新检查。JavaScript 没有这位老师，只能自己一句一句找。

***

## 一套错误处理策略

> **📖 名词解释**（这一节的新面孔）
> - **策略（strategy）**：事先定下来的大方向。这一节的大方向只有一句话。
> - **字面量（literal）**：直接写在代码里的值，比如 `"8080"` 或 `10`。
> - **参数（argument）**：启动程序或调用函数时交给它的值。
> - **默认值（default）**：没有给出值时自动使用的那个值。
> - **命令行工具（command-line tool）**：在终端里靠打字来运行的程序。
> - **crate（包）**：Rust 的库或程序打包以后的单位，相当于 JavaScript 的包（package）。`clap` 是一个专门处理命令行参数的 crate，第 2 章讲过。

第 9 章讲的是具体机制：`Result<T, E>`、`?`、`panic!`。策略只有一句话：**预料之中的失败是值，bug 才用 panic。** 用户、文件或网络能造成的任何问题，比如少了一项设置、文字不是数字、服务器出了故障，都以 `Err` 的形式交回来。panic 留给那种本该不可能出现的状态；`unwrap()` 和 `expect("…")` 都是换了伪装的 panic。

### 什么时候 `unwrap` 是可以接受的

`unwrap()` 的意思是：“如果这里面是 `None` 或者 `Err`，说明程序写错了，那就停下。”在测试里这话是对的，因为 panic 会让测试失败；对你刚刚亲手敲进去的字面量，这话也是对的；对你在上面几行已经证明过的规则，还是对的。对任何来自程序外面的东西，这话就是错的。

```rust
// Rust —— 失败意味着“程序写错了”而不是“输入不对”的地方，用 unwrap 没问题
fn main() {
    let port: u16 = "8080".parse().unwrap();              // ✅ 一个字面量：它要是失败了，说明程序写错了
    let arg = std::env::args().nth(1);
    // let arg = arg.unwrap();                            // ❌ 不带参数就启动：程序会 panic
    let arg = arg.unwrap_or_else(|| String::from("guest"));   // ✅ 这是预料之中的情况：给出一个真正的答案
    println!("{port} {arg}");                             // 8080 guest（打印出来的结果）
}
```

上面这段 Rust 代码做的事：`"8080".parse().unwrap()` 把文字 `"8080"` 变成一个 `u16`（一种整数类型）。这段文字就写在这儿，变不成数字只可能是程序写错了，所以用 `unwrap()` 没问题。接着 `std::env::args().nth(1)` 取启动程序时给的第一个参数；用户没给，它就是 `None`。被注释掉的那一行直接 `unwrap()`，程序不带参数一启动就停下。换成 `unwrap_or_else`：有参数就用参数，没有就用后面那个小函数算出来的默认值 `"guest"`（客人）。所以不带参数运行时打印出 `8080 guest`。

> **💡 生活比喻**
> 快递柜里有一个包裹。如果这是你自己刚刚亲手放进去的，你知道里面是什么，可以不看直接取走。如果是别人寄来的，你不拆开看一眼，就不能断言里面是什么：它可能是个空盒子。
>
> 对应到程序里：你亲手放进去的包裹，是代码里写死的字面量（比如 `"8080"`），或者你在上面几行已经确认过的事；别人寄来的包裹，是来自程序外面的输入（用户给的参数、文件、网络）；拆开看一眼再决定，是返回 `Result` 或给一个默认值；不拆就断言里面是什么，是 `unwrap()`；空盒子就是 `None` 或 `Err`。

对来自外面的输入，有三种老老实实对待失败的办法：返回一个 `Result`，让调用的人决定；用 `unwrap_or`、`unwrap_or_else` 或 `unwrap_or_default` 给一个默认值；或者，在一个小小的命令行工具里，带着一句告诉用户该怎么做的提示结束程序（`expect("usage: …")` 就能做到这一点，`clap` 做得更像样，第 2 章讲过）。凡是 `unwrap()` 没问题的地方，`expect("…")` 更好：它的消息说明了你凭什么相信这次调用是安全的。

### 失败是一个值，不是一个坏掉的正常值

三种办法有一个共同点：失败先得是一个你看得见的东西。在这一点上，JavaScript 会绊你一跤。

```js
// JavaScript —— 读不出数字时不报错，给一个 NaN；它会在后面的计算里一路传下去
function readAge(text) {
  return Number(text);         // Number("soon") 不是错误，而是 NaN：“不是数”
}
const age = readAge("soon");
console.log(age, age + 1, age > 0);   // NaN NaN false —— 没有任何地方停下来
```

上面这段 JavaScript 代码做的事：函数 `readAge`（读年龄）想把一段文字变成数字，用的是 JavaScript 自带的函数 `Number(…)`（把括号里的东西变成数字，比如把文字 `"12"` 变成数字 `12`，第 11 章用过）。文字是 `"soon"`，变不成数字，可 `Number("soon")` 既不报错，也不停下，而是交回 `NaN`（Not a Number，“不是数”，第 3 章讲过）。接下来 `age + 1` 还是 `NaN`，`age > 0` 是 `false`。一个坏掉的值就这样在后面的计算里一路传下去，没有任何地方停下来。`try` / `catch` 也帮不上忙（第 9 章讲过）：根本没有错误被抛出来，也就没有东西可接。

```rust
// Rust —— 失败是一个值（Err）：不处理它，就拿不到里面的数字
fn read_age(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(age) if age <= 120 => Ok(age),               // 守卫：还得是一个说得通的年龄
        Ok(_) => Err(format!("{text} is not a possible age")),
        Err(_) => Err(format!("{text} is not a number")),
    }
}

fn main() {
    let age = read_age("soon");                         // 一个 Result：里面还没有“数字”
    // println!("{}", age + 1);                         // ❌ error[E0369]: cannot add `{integer}` to `Result<u8, String>`（不能给一个 Result 加上 1）
    println!("{:?}", age);                              // Err("soon is not a number")（打印出来的结果）
    println!("{}", read_age("soon").unwrap_or(18));     // 18 —— 第二种办法：给一个默认值
    println!("{}", read_age("12").unwrap_or(18));       // 12 —— 成功时，默认值用不上
}
```

上面这段 Rust 代码做的事：`read_age` 返回 `Result<u8, String>`，会不会失败，一眼就写在签名里。这是第一种办法：把失败交回去，让调用的人决定。它先用 `parse::<u8>()` 把文字变成数字，变不成就交回 `Err`；守卫 `if age <= 120` 再添一条规则：就算解析出来了，还得是一个说得通的年龄。`main` 里，`read_age("soon")` 交回的是整个 `Result`，被注释掉的那一行想直接给它加 1，编译器报 `E0369`：不能给一个 `Result` 加上 1。调用的人得先选一条路。`println!("{:?}", age)` 把整个结果打印出来：`Err("soon is not a number")`。`read_age("soon").unwrap_or(18)` 是第二种办法，给一个默认值，所以打印 `18`；成功时默认值用不上，`read_age("12")` 交出 `12`。

这正是那句策略的意思：**预料之中的失败是值**。用户打进来的文字不是数字，这件事你早就料到了，所以它是一个普普通通的值 `Err(…)`，和 `Ok(12)` 一样可以被查看、被交回去、被换成默认值。它不是 `NaN` 那样混在正常值里的坏值，也不是一次崩溃。第三种办法是结束程序，并留下一句说明；写法之一是让 `main` 也返回 `Result`：`Err` 一路交到它手里，它就打印一句 `Error: …`，以退出码 1 结束（退出码是程序结束时交给系统的一个数字，0 表示一切正常，别的数字表示出了问题）。下一小节的程序就是这么写的。

### 库用 thiserror，程序用 anyhow

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **类（class）和 `extends`**：JavaScript 里把数据和函数打包在一起的一种写法。`class MissingFieldError extends Error {}` 定义了一个新类，它接在 `Error`（JavaScript 自带的错误类）后面，所以也是一种错误。
> - **`throw`**：抛出异常。代码执行到这儿就跳出去，跳到专门接它的地方。
> - **`try` / `catch`**：`try` 里放着可能出事的代码；`catch` 接住抛出来的错误。
> - **`instanceof`**：问一句“这个东西是某个类造出来的吗？”，答案是 `true` 或 `false`。
> - **`in`**：`field in config` 问的是“对象 `config` 里有没有 `field` 这一项”。
> - **模板字符串（template literal）**：用反引号包起来的一段文字，`${…}` 的位置会被变量的值填上。
> - **上下文（context）**：出错时你正在做什么，比如“正在读配置”。anyhow 的 `.context("…")` 把这句话添到错误上。

先问：这段代码是谁调用的？库是给别人调用的代码，它返回自己的错误类型，这样调用的人可以对某一种失败作出反应，其余的继续往上交。程序是只有 `main` 调用的代码，它上面已经没有人能作出反应了：一个什么都装得下的错误类型就够用了。

```js
// JavaScript —— 一个包抛出它自己的错误类；程序在最外层把它接住
class MissingFieldError extends Error {}
function readNumber(config, field) {
  if (!(field in config)) throw new MissingFieldError(`the field ${field} is missing`);
  return Number(config[field]);
}
try {
  readNumber({}, "port");
} catch (error) {
  console.log(error instanceof MissingFieldError, error.message);   // true the field port is missing（打印出来的结果）
}
```

上面这段 JavaScript 代码做的事：第一行定义了一个自己的错误类 `MissingFieldError`。函数 `readNumber(config, field)` 想从配置对象 `config` 里读出一项 `field` 的数字：先用 `in` 检查有没有这一项，前面的 `!` 读作“非”，所以“没有这一项”时执行 `throw new MissingFieldError(...)`，抛出一个异常，消息是 `the field port is missing`（“port 这一项缺失”）；有这一项，就用 `Number(…)` 把它变成数字。接下来 `try { readNumber({}, "port"); }` 用一个空对象 `{}` 去调用它，自然没有 `port` 这一项，于是错误被抛出，跳进 `catch`，括号里的 `error` 就是接住的那个错误。`error instanceof MissingFieldError` 问“这是 `MissingFieldError` 造出来的吗？”，是，所以打印出 `true`，后面跟着错误消息 `error.message`。

```rust
// Rust —— 库返回它自己的错误类型；程序添上一句说明，再把它打印出来
use anyhow::Context;
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {                                   // 库这一半：每一种失败的方式对应一个变体
    #[error("the field {0} is missing")]
    Missing(&'static str),
    #[error("the field {0} is not a number")]
    NotANumber(&'static str),
}

fn read_number(config: &HashMap<&str, String>, field: &'static str) -> Result<u16, ConfigError> {
    let text = config.get(field).ok_or(ConfigError::Missing(field))?;
    text.parse().map_err(|_| ConfigError::NotANumber(field))
}

fn main() -> anyhow::Result<()> {                    // 程序这一半：用 anyhow::Result，再加上下文说明
    let config = HashMap::from([("port", String::from("8080")), ("timeout", String::from("soon"))]);
    println!("port {}", read_number(&config, "port").context("reading the configuration")?);
    println!("timeout {}", read_number(&config, "timeout").context("reading the configuration")?);
    Ok(())
}
```

上面这段 Rust 代码做的事：`enum ConfigError` 是库这一半。`#[derive(Error)]` 是 thiserror 提供的写法，它把 `ConfigError` 做成一个正式的错误类型；每一种失败的方式对应一个变体，`Missing`（这一项缺失）和 `NotANumber`（这一项不是数字），`#[error("…")]` 给每个变体配了一句消息。函数 `read_number` 返回 `Result<u16, ConfigError>`：`config.get(field)` 找不到这一项时，`ok_or(...)` 把 `None` 换成 `Missing` 错误，`?` 立刻把它交回去；找到了但 `parse()` 失败，`map_err` 把错误换成 `NotANumber`。`main` 是程序这一半：它返回 `anyhow::Result<()>`，调用 `read_number` 时接上 `.context("reading the configuration")`（“正在读配置”）。配置里 `port` 是 `"8080"`，读得出来；`timeout` 是 `"soon"`，变不成数字。

运行它，先打印 `port 8080`，接着打印 `Error: reading the configuration`、一行 `Caused by:`（起因）和 `the field timeout is not a number`，最后以退出码 1 结束。库把“可能出什么错”说得清清楚楚：调用的人用 `match` 分别处理各个变体，这正是 JavaScript 版本里 `instanceof` 的活，只不过编译器不肯放过漏掉变体的 `match`。

程序说的是“当时在做什么”：`.context("…")` 给错误包上一层说明，又不丢掉它的起因。千万不要从库里返回 `anyhow::Result`：那等于逼着每一个调用的人都用上 anyhow 这个 crate，还拿走了他们可以用来 `match` 的各个变体（[第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md)）。

> **💡 生活比喻**
> 商场的退货柜台给顾客开单据，单据上分门别类地印着“尺码不合”“质量问题”“发错货”，顾客看一眼种类就知道下一步该怎么办。柜台后面是商场自己的记事本，什么都往一本上记，只给自己看，没有人要按种类区分它。
>
> 对应到程序里：柜台是库，单据是它用 thiserror 写的错误类型 `ConfigError`，顾客是调用它的代码，可以按变体作出不同的反应；记事本是程序自己用的 `anyhow::Error`，只记一句“当时在做什么”（`.context("…")`）和原因。

***

## 该改掉的 JavaScript 习惯

有七个习惯会跟着你从 JavaScript 来到 Rust，而且其中大多数在 Rust 里不出一声就能编译通过，所以很难注意到它们。

### 到处 `clone()`

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **数组（array）**：一列按顺序排好的值，比如 `["apple", "bread"]`。
> - **`.push(…)`**：往数组末尾加一项。
> - **`.length`**：数组里有几项。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西。在 JavaScript 里，把一个数组交给另一个变量，交的就是这张指路牌。
> - **`clone()`**：在 Rust 里复制出一份独立的副本。

```js
// JavaScript —— 给数组再起一个名字，什么也不会复制
const cart = ["apple", "bread"];
const receipt = cart;          // 同一个数组的第二个名字
receipt.push("milk");
console.log(cart.length);      // 3 —— `cart` 也变了
```

上面这段 JavaScript 代码做的事：`const cart = ["apple", "bread"]` 造了一个购物车数组，里面有两件商品。`const receipt = cart` 没有复制数组，只是复制了指向它的引用，相当于给同一列东西再起一个名字。所以往 `receipt` 末尾加进一个 `"milk"` 以后，用 `cart` 这个名字去看，长度也是 3。

```rust
// Rust —— 只读取的函数接收一个引用；清单本身没有复制
fn receipt(cart: &[String]) -> String {
    cart.join(", ")
}

fn main() {
    let cart = vec![String::from("apple"), String::from("bread")];
    // let text = receipt(&cart.clone());      // 能编译 —— 却把整张清单白白复制了一遍
    let text = receipt(&cart);                 // ✅ 把清单借出去；`cart` 还是你的
    println!("{text} | {} items", cart.len());  // apple, bread | 2 items（打印出来的结果）
}
```

上面这段 Rust 代码做的事：`receipt` 函数的参数是 `&[String]`，一个切片（slice，“一串值”的借来的视图，第 7 章讲过）的引用，意思是“把清单借给我看一眼”。它用 `join(", ")` 把各项用逗号连成一句新话交回来，清单本身没有复制。`main` 里被注释掉的那一行先 `clone()` 复制整张清单，再传进去。它能编译，但白白复制了一遍。没注释的那一行直接写 `&cart`：把清单借出去，`cart` 还是你的，所以之后还能打印 `cart.len()`，结果是 2。

> **💡 生活比喻**
> 同桌想看你字典里的一个词。他不需要把整本字典复印一遍（那要花纸、花时间，还多出一本很快就没用的副本），只要说一句“借我看一下”。当然，如果他想在书上做自己的标记，那就得复印一份自己的。
>
> 对应到程序里：字典是 `cart`；“借我看一下”是传引用 `&cart`；复印是 `clone()`；想在书上做自己的标记，是函数必须自己留一份副本的情况。

先不写 `clone()` 去调用。编译器要是回答 `error[E0382]`（一个值被移走以后又用了它），它其实是在问：这个函数必须把值留下来吗？如果函数只是读，就把参数改成引用。如果它必须留下，就把值传进去，让它移动过去。只有当调用的人以后还需要这个值，**而且**函数也需要自己的一份副本时，才轮到 `clone()`。

### 能用 `&str` 的地方却用了 `String`

在 JavaScript 里，字符串就只是字符串；在 Rust 里，它有一个主人。规则很短。只读取的函数接收 `&str`；手里有 `String` 的调用者写 `&text` 就能把它借出去。拼出新文字的函数返回 `String`；必须保存文字的结构体（struct，把几样数据打包在一起的写法，第 5 章讲过）自己拥有一个 `String`；固定不变的文字是 `&'static str` 字面量。`fn shout(text: String)` 能编译，但它逼着每一个调用者交出一整个 `String`；Clippy（Rust 自带的代码检查工具，下一小节细讲）的 `ptr_arg` 检查会警告那些用 `&str` 或 `&[T]` 就足够的 `&String` 和 `&Vec` 参数。

### 用下标写循环，不理会 Clippy

> **📖 名词解释**（这一节的新面孔）
> - **Clippy**：Rust 自带的代码检查工具（linter）。它专挑写得不地道的代码，提出警告，但程序照样能编译、能运行。
> - **切片（slice）**：“一串值”的一个借来的视图，写作 `&[T]`（`T` 是任意一种类型）。第 7 章讲过。
> - **下标（index）**：元素在数组里的编号，从 0 开始。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。第 12 章讲。
> - **`tsc`**：TypeScript 的编译器，负责报告类型错误。
> - **CI（持续集成）**：每次把代码交上去，服务器就自动编译、测试的那套流程。
> - **git**：记录代码改动历史的工具。用 `cargo new` 新建的项目默认就是一个 git 仓库；“提交”（commit）是把当前的改动记进历史。

`cargo build`（让 Cargo 这个管家工具把程序编译出来）接受下面这个程序，它也能运行。Clippy 对标出的四行各有一条意见；第二个函数是去掉这四行毛病以后的同一个东西。

```rust
// Rust —— 第一个函数能编译、能运行；clippy 对标出的四行各有意见
fn total(cart: &Vec<u32>, active: bool) -> u32 {     // 这里用 `&Vec`，其实一个切片就够了
    let mut total = 0;
    for i in 0..cart.len() {                         // 循环变量 `i` 只是拿来给 `cart` 当下标
        if cart[i] < 50 {
            total += cart[i];
        }
    }
    if active == true {                              // `active` 本身就是这个意思
        return total;
    }
    return 0;                                        // 多余的 `return`
}

fn total_clean(cart: &[u32], active: bool) -> u32 {   // ✅ 用切片，用迭代器链，不写 `return`
    let sum: u32 = cart.iter().copied().filter(|price| *price < 50).sum();
    if active { sum } else { 0 }
}

fn main() {
    let cart = vec![30, 45, 120];
    println!("{} {}", total(&cart, true), total_clean(&cart, false));    // 75 0（打印出来的结果）
}
```

上面这段 Rust 代码做的事：第一个 `total` 函数用 `for i in 0..cart.len()` 一个下标一个下标地走过价格（`0..cart.len()` 是从 0 到“长度减 1”的一串下标），把小于 50 的加起来；`active` 为真就返回合计，否则返回 0。`main` 里调用它时 `active` 是 `true`，30 和 45 小于 50，所以打印出 `75`。`total_clean` 做的是同一件事：参数换成切片，一条迭代器链代替循环（`filter` 只留下小于 50 的价格，`sum` 求和），最后一个 `if` 表达式代替 `return`；调用时 `active` 是 `false`，所以打印出 `0`。

Clippy 的四条警告，开头的一句分别是：*the loop variable `i` is only used to index `cart`*（循环变量 `i` 只是拿来给 `cart` 当下标）、*equality checks against true are unnecessary*（和 `true` 比较是多余的）、*unneeded `return` statement*（不需要 `return` 语句），以及 *writing `&Vec` instead of `&[_]` involves a new object where a slice will do*（写成 `&Vec` 而不是 `&[_]`，多出一个对象，其实一个切片就够了）。Clippy 的措辞随版本略有不同，报哪几条、谁先谁后也可能不一样：以你自己屏幕上的输出为准。用下标写循环本身就是一个习惯：迭代器链里的 `map` 和 `filter`，和 JavaScript 数组上的 `map`、`filter` 是同一个思路，而且没有可能越界的下标（[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md)）。

像对待 `tsc` 报的错一样对待 Clippy 的警告：先把它们改掉再往下走。`cargo clippy --fix` 只会应用那些不需要你动脑修改的建议（在这个例子上是 `== true` 和最后那个 `return`），其余的留给你。因为它要改你的文件，除非这个 crate 放在一个干净的 git 工作副本里（改动都已提交），否则它拒绝运行。所以先提交，或者加上 `--allow-dirty`；项目根本不在 git 仓库里的话，换成 `--allow-no-vcs`。很多项目在 CI 里运行 `cargo clippy -- -D warnings`，这样一条警告就会让构建失败（[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md)）。

> **💡 生活比喻**
> 作文交上去，门卫只管它是不是按时交了；语文老师却会圈出“啰嗦”“重复”“不规范”的句子。有些错别字老师直接帮你改掉，有些病句只能圈出来，让你自己重写。班规还可以定成“只要有一个圈，就不算交作业”。
>
> 对应到程序里：门卫是 `cargo build`，只管程序能不能编译、能不能运行；语文老师是 Clippy 的警告；老师直接帮你改掉的错别字，是 `cargo clippy --fix` 应用的那些建议；圈出来让你自己改的，是它留下的其余建议；“有一个圈就不算交作业”，是 CI 里的 `cargo clippy -- -D warnings`。

### 再说三条

> **📖 名词解释**（这一段的新面孔）
> - **借用检查器（borrow checker）**：编译器里专门检查借用规则的那一部分：同一时刻，要么很多人只读地借，要么恰好一个人借去写。第 7 章讲过这两条规则。
> - **`Rc` 和 `RefCell`**：两个智能指针（带额外管理功能的收纳盒）。`Rc` 让几个人共用一件东西；`RefCell` 把借用规则的检查从编译时挪到程序运行的时候。第 7.1 章讲过。
> - **字段和方法**：结构体里的每一项叫字段；写在 `impl` 里的函数叫方法。第 5 章讲过。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。第 10 章讲过。
> - **基类（base class）**：被 `extends` 继承的那个类，也就是“父类”。

- **和借用检查器对着干。** 出现借用错误时，不要只是加 `clone()`、`Rc` 或 `RefCell` 直到错误消失：`RefCell` 把同样的检查挪到运行时，违反了就 panic，而造成问题的那个设计原封不动。编译器问的是“谁可以改这个值，可以改多久”；后面“给每一步起名字，再缩短借用”那一小节，讲的就是回答这个问题的几种走法。
- **一个巨型结构体。** 那个装着整个应用的类，会变成一个有三十个字段、三十个方法的结构体。按概念拆开，每个概念一个小小的 `struct` 和 `impl`，让函数只拿它需要的那一部分（一个 `&Address`），而不是整个（`&Customer`）。那些只在某些状态下才重要的 `Option` 字段，其实是一个伪装的枚举；回头看第一节。
- **照搬类的继承。** Rust 没有 `extends`。一个 `Admin` 拥有一个 `User`（`struct Admin { user: User }`）；当好几个类型必须经过同一个函数时，trait 干的就是基类干过的事（[第 10 章 — trait 和泛型](ch10-traits-and-generics.md)）；[第 15 章 — 迁移模式和案例研究](ch15-migration-patterns-and-case-studies.md) 演示了怎样把一个带 `extends` 的类改写成 trait。

> **💡 生活比喻**
> 第一条像图书馆里的规矩：一本名录借给别人看的时候，你不能同时把其中一页撕下来换掉。与其想办法偷偷换——门口不拦你，进了屋有人盯着，你一动手就把你请出去——或者干脆整本复印一份，不如想清楚：他到底要看多久？能不能只把他要看的那一页抄给他？第二条像一个把所有科目的书、文具和水杯全塞进去的大书包：找一块橡皮要翻半天；换成按科目分的小袋子，做数学作业只拿数学那一袋。第三条像“管理员”的身份：管理员不是另一种人，只是一个普通用户多别了一张管理员证；谁能进机房，看的不是“你是谁家的孩子”，而是你那张“会操作电脑”的证件上打了勾没有。
>
> 对应到程序里：名录是被借用的值，撕页换页是想同时借去写，整本复印是 `clone()`，`RefCell` 是把“进门前的检查”挪到屋里，由一个人现场盯着，违规就喊停（程序 panic）；大书包是装着整个应用的巨型结构体，小袋子是按概念拆开的小 `struct`，只拿一袋是让函数接收 `&Address` 这样的一部分，而不是整个 `&Customer`；那个普通用户是 `User`，多别的那张管理员证是套在外面的 `struct Admin { user: User }`；“会操作电脑”的证件是 trait（能力清单），`extends` 那种“看出身”的办法，在 Rust 里换成了“看能力”。

***

## 编译器说“不行”的时候

> **📖 名词解释**（这一节的新面孔）
> - **报错（error message）**：编译器拒绝你的代码时打印出来的那段话，里面有报错码、出问题的位置，常常还有一句建议。
> - **修复（fix）**：把报错指出的地方改对。
> - **`HashMap`**：Rust 的“字典”，也就是按键查值的表：给一个键，查一个值，像 JavaScript 里用名字当键的对象。第 5 章讲过。

只要你还在写 Rust，编译器每天都会拒绝你的代码好几次；每一次拒绝，都是一个到不了用户手里的 bug。要紧的是，你多快能从报错走到修复。

### 先看报错码

> **📖 名词解释**（这一小节用到的 JavaScript 写法）
> - **给对象加一项**：写 `scores.linus = 30`，对象 `scores` 里就多了一项 `linus`。
> - **读出对象的某一项**：写 `scores.ada`，得到的是 `ada` 这一项的值。

```js
// JavaScript —— 先从对象里读出一个值，再往对象里加东西，这再平常不过
const scores = { ada: 10, grace: 20 };
const ada = scores.ada;
scores.linus = 30;
console.log(ada);            // 10
```

上面这段 JavaScript 代码做的事：对象 `scores` 里有两项，`ada` 是 10，`grace` 是 20。`const ada = scores.ada` 把 `ada` 这一项的值 10 存进一个新变量。然后往对象里加了一项 `linus`，值是 30。最后打印变量 `ada`，还是 10。先读出一个值、再往对象里加东西，在 JavaScript 里再平常不过。

```rust
// Rust —— 把标了 ❌ 的三行打开，程序就编译不过了
use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::from([("ada", 10), ("grace", 20)]);
    // let ada = scores.get("ada").unwrap();          // ❌ 得到一个 &i32：这是对 `scores` 的一次借用
    // scores.insert("linus", 30);                   // ❌ error[E0502]: cannot borrow `scores` as mutable（不能把 `scores` 借来写）
    // println!("{ada}");                            // ❌ …because it is also borrowed as immutable（……因为它已经被借去读了）
    let ada = scores.get("ada").copied().unwrap();   // ✅ 得到一个 i32：这次借用到这一行就结束了
    scores.insert("linus", 30);
    println!("{ada} {}", scores.len());              // 10 3（打印出来的结果）
}
```

上面这段 Rust 代码做的事：`scores.get("ada")` 找到的值是借来的，`unwrap()` 之后 `ada` 的类型是 `&i32`，它还牵着 `scores`（一个借用）。被注释掉的三行如果打开：手里还握着这个借用，就去 `insert`（往集合里加一项），等于想把 `scores` 借来写，编译器不肯。打开以后的报错是这样的（每一行后面的注释没有抄）：

```text
error[E0502]: cannot borrow `scores` as mutable because it is also borrowed as immutable
 --> src/main.rs:7:5
  |
6 |     let ada = scores.get("ada").unwrap();
  |               ------ immutable borrow occurs here
7 |     scores.insert("linus", 30);
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
8 |     println!("{ada}");
  |                --- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
```

报错不用整段读完，只看指着的记号。第一行是标题：开头的 `error[E0502]` 是报错码，后面的 `cannot borrow … as mutable because it is also borrowed as immutable` 是说“不能把 `scores` 借来写，因为它已经被借去读了”。下一行 `--> src/main.rs:7:5` 的箭头指出出事的位置：第 7 行第 5 列（把上面整个代码块连同第一行注释贴进 `src/main.rs`，行号正好对得上）。这一章的路径都按 macOS 和 Linux 上的样子写；Windows 上印出来的是 `src\main.rs`，只是斜杠的方向不同。`------` 指向第一次借用的地方，`^^^^` 指向和它冲突的那次借用，`---` 指向后来又一次用到借用的地方。

> **💡 生活比喻**
> 一张体检报告。第一行是结论和编号；下划线和箭头是报告里圈出来的位置，哪里先出了问题、后来哪里又受牵连；“建议”一栏是医生给的下一步。看不懂编号，还可以按编号去翻说明书。
>
> 对应到程序里：报告是编译器的报错；结论是第一行的 `error[E0502]: …`；圈出来的位置是带 `---` 和 `^^^` 的那几行；医生的建议是 `help:` 行；说明书是 `rustc --explain E0502` 打印出来的内容。

分三步读。**第一行**是标题和报错码。报错码是一本手册的索引：`rustc --explain E0502`（或者 `E0382`，另一个你天天会见的报错）会打印出规则本身、一个错误例子和几条出路；同样的内容也放在 https://doc.rust-lang.org/error_codes/error-index.html 这个网页上。`E0382` 是一个值被移走以后又用了它，`E0502` 是两个互相冲突的借用，`E0599` 是用了不存在的方法或变体，`E0308` 是两个对不上的类型。

**带 `---` 和 `^^^` 的几行**是位置：第一次借用、和它冲突的那次借用，以及让第一次借用一直活着的后来那次使用。**`help:` 行**（如果有）是编译器的建议，往往就是修法。

### 给每一步起名字，再缩短借用

> **💡 生活比喻**
> 解一道很长的算术题，如果全部挤在一行里算错了，很难说是哪一步出的问题。把每一步单独写一行，旁边标上“这是单价”“这是数量”，哪一步不对，一眼就能看出来。
>
> 对应到程序里：挤在一起的长算式是一个长表达式；单独写的一行是一个 `let`；写在旁边的“单价”“数量”是变量名；标注的单位是类型标注，比如 `: u16`。

一个长长的表达式很难跟它讲道理：编译器只能指向它中间的某一列。把它拆成几行 `let`，每一步就有了名字，有了自己的一行；只要你愿意，还能给它写上类型。

```rust
// Rust —— parse() 能变出好几种数字类型，所以得有地方说明要哪一种
use std::collections::HashMap;

fn main() {
    let config = HashMap::from([("port", "8080")]);
    // let port = config.get("port").unwrap().parse().unwrap();   // ❌ error[E0284]: type annotations needed（需要类型标注）
    let text = config.get("port").copied().unwrap();   // 这是一个 &str
    let port: u16 = text.parse().unwrap();             // ✅ 一行一步，每一步都有自己的类型
    println!("{}", port + 1);                          // 8081（打印出来的结果）
}
```

上面这段 Rust 代码做的事：被注释掉的那一行一口气做了三件事：从配置里取出 `"8080"`、`unwrap()`、再用 `parse()` 把文字变成数字，编译器不肯收它。拆开以后，`text` 这一行取出文字（类型是 `&str`），`port` 这一行单独写上 `: u16`，说明要变成哪一种数字，所以打印出 `8081`。

编译器标出的是链条中间的 `.parse()`，报错码是 `E0284`，意思是需要类型标注（type annotations）：它要一个类型。拆开以后，这个问题落在短短的一行上，答案就是标注 `: u16`，或者第 12 章讲过的 turbofish 写法 `text.parse::<u16>()`（turbofish 就是 `::<类型>` 这个写法，意思是“这里请用 `u16`”）。同样的拆法对借用错误也有帮助：一个类型是 `Option<&User>` 的 `let`，能看出是哪个变量一直握着借用；而一步只有在有了自己的一行以后，才能被挪到它该在的位置。

于是 `E0502` 的意思就是：某次借用活得比它需要的时间长。有四种走法几乎能解决所有情况。**让它早点结束**：用 `copied()`、`clone()` 或 `to_string()` 把那个小值复制出来，就像上面的 `ada`。**记下标，不记引用**：保存元素在集合里的位置，而不是指向它的引用。**返回自己拥有的数据**，也就是返回 `String`，而不是 `&str`，这样借用在 `return` 的那一刻就结束了。**先列一张单子**：先把要改的东西收集起来，再动手改集合，JavaScript 里的 `Object.keys` 就是这么干的（`Object.keys(对象)` 把一个对象的所有键收集成一个数组，拿到这张单子以后再去改对象）。都不合适的时候，用一对花括号 `{ … }` 围成一个块：在块里面声明的借用，到右花括号那儿全部结束。

> **💡 生活比喻**
> 你在图书馆借了一本很厚的名录，手指一直按在“张三”那一页上，管理员就没法把新的一页插进去重排。办法有四个：只把你需要的那几行抄在便条上，把书还回去；记住“第 57 页”，需要时再翻；抄下一整页带走；或者先把要改的页码都列在纸上，等还了书，再请管理员按单子去改。
>
> 对应到程序里：名录是被借用的集合（比如 `scores`）；按着的那一页是借用；抄几行，是用 `copied()`、`clone()` 或 `to_string()` 把小值复制出来；记页码，是用下标代替引用；抄一整页带走，是返回自己拥有的 `String`；先列单子再改，是 `Object.keys` 那种“先收集，再修改”；把书还回去的那一刻，就是借用结束的位置。

### 常见错误

这一章的内容里，有两个错几乎人人都会犯一次。

**忘了写 `?`。** 调用一个返回 `Result` 的函数以后，漏了那个 `?`：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：少了一个 ?
fn read_port() -> Result<u16, String> {
    Err(String::from("the port setting is missing"))      // 假装这是从配置文件里读出来的
}

fn main() -> Result<(), String> {
    let port = read_port();                               // 这一行少了一个 ?：port 是整个 Result，不是端口
    println!("listening on {port}");                      // 到这里编译器才发现
    Ok(())
}
```

上面这段 Rust 代码做的事：`read_port` 交回一个 `Result<u16, String>`，这里是 `Err`。`main` 里的那一行少了 `?`，所以 `port` 装的是整个 `Result`，不是端口。编译器没有在那一行停下来，而是到下一行才报错（把整个代码块连同第一行注释贴进 `src/main.rs`，行号正好对得上）：

```text
error[E0277]: `Result<u16, String>` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:28
  |
8 |     println!("listening on {port}");                      // 到这里编译器才发现
  |                            ^^^^^^ `Result<u16, String>` cannot be formatted with the default formatter
  |
  = help: the trait `std::fmt::Display` is not implemented for `Result<u16, String>`
  = note: in format strings you may be able to use `{:?}` (or `{:#?}` for pretty-print) instead
For more information about this error, try `rustc --explain E0277`.
```

整段话没有一个字提到 `?`。它说的是显示（Display，把一个值变成给人看的文字，第 3 章讲过）：`Result<u16, String>` 这种类型不支持这种格式，所以不能直接放进 `{}`。`note:` 让你换成 `{:?}`，换了确实能编译，可打印出来的是 `listening on Err("the port setting is missing")`，失败并没有被处理。看不出下一步该干什么时，回到第一行找类型：`Result<u16, String>`。你想要的是一个 `u16`，手里却是一个 `Result`，说明有一处该处理的结果没有处理。补上的是 `?`：

```rust
// Rust —— 补上 ? 以后，失败就按失败的样子结束
fn read_port() -> Result<u16, String> {
    Err(String::from("the port setting is missing"))
}

fn main() -> Result<(), String> {
    let port = read_port()?;                              // Err：main 立刻带着这个错误返回
    println!("listening on {port}");                      // 这一行走不到
    Ok(())
}
```

上面这段 Rust 代码做的事：`?` 发现是 `Err`，就让 `main` 立刻带着这个错误返回，`listening on …` 那一行走不到。Rust 替 `main` 把错误打印到标准错误（stderr，第 3 章讲过）：`Error: "the port setting is missing"`，然后以退出码 1 结束。这才是失败该有的样子：说了原因，也留下了痕迹。

**拿 `==` 比较枚举。** 状态以前是字符串，`status === "active"` 这样的比较在 JavaScript 里很平常。到了 Rust：

```rust,ignore
// Rust —— ❌ 这段代码编译不过
enum Status { Active, Banned }

fn can_log_in(status: Status) -> bool {
    status == Status::Active        // ❌ error[E0369]: binary operation `==` cannot be applied to type `Status`（`Status` 还不会用 == 比较）
}

fn main() {
    println!("{}", can_log_in(Status::Active));
}
```

为什么错：`Status` 是你自己定义的类型，它天生不会比较，想用 `==`，得先说清楚“两个 `Status` 怎样算相等”。报错最后的 `help:` 行就是改法：在 `enum Status` 的上面加一行 `#[derive(PartialEq)]`，编译器就替这个枚举写好了 `==`（第 6 章讲过）。再想一步：你为什么要比较？多数时候是想“按状态做不同的事”，那就该写 `match`，本章一开头的 `can_log_in` 就是改好的样子。`match` 还多一样好处：以后给 `Status` 加一个变体，它会编译不过，提醒你补上；`==` 不会。

### 深入一点

> **💡 生活比喻**
> 游乐园的入口只做一件事：量一次身高。够 140 厘米的戴上红手环，不够的戴上黄手环。里面每个项目的工作人员只看手环的颜色，没有人会再拿尺子量一遍。要是每个项目都自己量，速度慢不说，只要有一个项目忘了量，不够高的人就进去了。
>
> 对应到程序里：入口是程序里唯一接触原始数据的地方，比如接收用户输入的那一个函数；量身高是检查；手环是检查以后得到的类型 `Ticket`，红和黄是它的两个变体；只看手环的工作人员是其余那些函数，它们的参数就是这个类型，所以谁也不用再检查。

到这儿为止，例子都在说“造不出错的值”。再往深一步问：检查本身放在哪儿？在 JavaScript 里，检查没有一个固定的地方可放，常见的写法就是每个函数都自己再查一遍。

```js
// JavaScript —— 没人保证传进来的是“检查过的身高”，所以每个函数都自己再查一遍
function canRide(height) {
  if (typeof height !== "number") return false;      // 不放心：先确认这是不是数字
  return height >= 140;
}
function price(height) {
  if (typeof height !== "number" || height < 0) return null;   // 再查一遍：上一关查过的不算数
  return canRide(height) ? 50 : 20;
}
console.log(price("150"), price(-3), price(150));    // null null 50
```

上面这段 JavaScript 代码做的事：`canRide`（能不能坐）收一个身高 `height`。它不放心传进来的是什么，先用 `typeof height !== "number"` 查一遍（`typeof x` 问的是“`x` 是哪一种类型？”，`!==` 是严格相等的反面，所以这一句读作“`height` 不是数字”），不是数字就交回 `false`，否则看够不够 140。`price`（票价）也要用身高，可上一关查过的不算数，它只好再查一遍：“不是数字，或者小于 0”（`||` 读作“或者”）就交回 `null`（这里表示“没有票价”）；否则用三元运算符 `条件 ? 甲 : 乙` 按能不能坐选一个值，交回 50 或 20（第 4 章讲过）。三次调用交回 `null`、`null`、`50`：文字 `"150"` 和负数 `-3` 都被挡下了，靠的是两个函数里的两段检查。

```rust
// Rust —— 在门口检查一次，把结果装进一个类型；后面的函数只认这个类型
enum Ticket { Tall, Short }                  // 手环只有两种：造不出第三种

fn check(height: u32) -> Result<Ticket, String> {      // 门口：唯一要检查的地方
    if height > 250 {
        Err(format!("{height} cm is not a real height"))
    } else if height >= 140 {
        Ok(Ticket::Tall)
    } else {
        Ok(Ticket::Short)
    }
}

fn price(ticket: Ticket) -> u32 {            // 里面：收的是 Ticket，所以不用再检查身高
    match ticket {
        Ticket::Tall => 50,
        Ticket::Short => 20,
    }
}

fn main() {
    for height in [150, 120, 300] {
        match check(height) {
            Ok(ticket) => println!("{height} cm: {} yuan", price(ticket)),   // 150 cm: 50 yuan，然后是 120 cm: 20 yuan
            Err(message) => println!("{message}"),                           // 300 cm is not a real height
        }
    }
    // price(150);   // ❌ error[E0308]: mismatched types（传进来的是数字，不是手环）
}
```

上面这段 Rust 代码做的事：`check`（检票）是门口。它收一个原始的身高 `u32`，交回 `Result<Ticket, String>`：身高大于 250 厘米，交回一句 `300 cm is not a real height`（这不是真实的身高）；够 140，交回 `Ticket::Tall`（红手环）；不够，交回 `Ticket::Short`（黄手环）。`price` 是里面的项目：它的参数是 `Ticket`，不是数字，所以函数里一行检查都没有，只按变体定价。`main` 对 150、120、300 各试一次，依次打印 `150 cm: 50 yuan`、`120 cm: 20 yuan`、`300 cm is not a real height`。最后那个被注释掉的 `price(150)` 想跳过门口，直接把数字塞进去，编译器报 `E0308`：要的是 `Ticket`，来的是一个整数。

和 JavaScript 那段相比，检查从两处变成了一处，而且挪到了最前面。“是不是数字”“是不是负数”这两条干脆不见了：`check` 的参数是 `u32`，文字和负数根本传不进来，这是类型替你做的检查。类型管不了的规则（身高合不合理）才写在函数里，失败时交回 `Err`。这是一个可以照搬的做法：先问“原始数据从哪儿进来”，在那里写一个做检查的函数，检查全放在它里面，让它交回一个结果类型；后面的函数只收这个类型。前面例子里的 `Parcel` 和这里的 `Ticket` 都像一张“已经检查过”的凭证，拿着它，就不必再检查。要是这个类型包的是一个有规则的数字（编号要大于 0，分数要从 0 到 100），就照第 11 章的 `TryFrom` 来写，转换失败时交回 `Err`。

这个做法也有代价：多定义一个类型，多写一个函数。一段只跑一次的小脚本，为每样东西都定一个类型不划算。动手前先问一句：这个值出错以后，会不会传得很远、很难查？会，就给它一个类型；不会，直接用 `u32` 就好。

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 讲的是 `E0382` 和 `E0502` 背后的移动和借用；[第 9 章 — 错误处理](ch09-error-handling.md) 完整地讲 `Result`、`?` 和 panic；[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md) 有一张数组方法和它们对应的 Rust 写法的速查表。

---

## 练习

<details>
<summary><strong>🏋️ 练习：改写一份直译</strong>（点击展开）</summary>

**挑战**：有一段程序，是把 JavaScript 逐行翻译成 Rust 得来的。改写它。它能编译：`#[derive(Clone)] struct User { name: String, is_banned: bool }`；`fn label(user: User) -> String`，它开头是 `let user = user.clone();`，`is_banned` 为真时提前返回 `format!("{} is banned", user.name)`，否则返回 `format!("{} is active", user.name)`；`main` 打印 `label(user.clone())`。

1. 把那个布尔值换成 `enum Status { Active, Banned }`，给 `User` 一个 `status: Status`。
2. 让 `label` 接收 `&User`，用一个 `match` 来判断，并且去掉两处 `clone()` 调用和那个 `return`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 状态由枚举来装，函数只借用，什么都没有复制
enum Status { Active, Banned }

struct User {
    name: String,
    status: Status,
}

fn label(user: &User) -> String {
    match user.status {
        Status::Active => format!("{} is active", user.name),
        Status::Banned => format!("{} is banned", user.name),
    }
}

fn main() {
    let user = User { name: String::from("Ada"), status: Status::Active };
    println!("{}", label(&user));    // Ada is active（打印出来的结果）
}
```

上面这段 Rust 代码做的事：`User` 的状态不再是布尔值，而是枚举 `Status`。`label` 只借用 `&User`，用 `match` 按状态拼出一句话作为结果，没有 `clone()`，也没有 `return`；`main` 直接写 `label(&user)`。`Ada` 是 `Active`，所以打印出 `Ada is active`。

**关键要点**：状态由类型来装，函数只借用、不复制。一个本该用枚举的布尔值、`clone()`、一个按值传递的参数、一个提前的 `return`，四个习惯一次改掉。编译时可能多一条警告：``variant `Banned` is never constructed``（`Banned` 这个变体没有被造出来过）。这个练习里只造了激活的用户，所以会有这条提醒，不是错误。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用类型代替布尔参数</strong>（点击展开）</summary>

**挑战**：下面的程序用两个布尔值当参数。调用的时候，`ship("Wuhan", true, false)` 没人看得懂那个 `true` 是什么意思，两个参数写反了也不会有任何提示。把布尔值换成类型。

```rust
// Rust —— 能用，可是调用处的 true 和 false 没人看得懂
fn ship(city: &str, express: bool, insured: bool) -> String {
    let mut plan = String::from("ship to ");
    plan.push_str(city);
    if express {
        plan.push_str(" by express");
    } else {
        plan.push_str(" by truck");
    }
    if insured {
        plan.push_str(", insured");
    }
    plan
}

fn main() {
    println!("{}", ship("Wuhan", true, false));   // ship to Wuhan by express
    println!("{}", ship("Xi'an", false, true));   // ship to Xi'an by truck, insured
}
```

1. 定义两个枚举：`Speed`（运输方式），变体是 `Truck`（卡车）和 `Express`（快递）；`Cover`（保价与否），变体是 `Plain`（不保价）和 `Insured`（保价）。
2. 把 `ship` 的两个布尔参数换成这两个类型。函数里用 `match` 决定走哪句话，不要用 `==`。
3. 改写 `main` 里的两处调用，让打印结果和原来一模一样。
4. 给 `Speed` 再加一个变体 `Ship`（船运）。先不要动 `match`，编译一次，看报错指在哪里；然后补上 `by ship`，再打印一次船运的结果。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 用类型代替布尔参数：调用处读得出来，也写不反
enum Speed { Truck, Express, Ship }
enum Cover { Plain, Insured }

fn ship(city: &str, speed: Speed, cover: Cover) -> String {
    let how = match speed {
        Speed::Truck => "by truck",
        Speed::Express => "by express",
        Speed::Ship => "by ship",
    };
    match cover {
        Cover::Plain => format!("ship to {city} {how}"),
        Cover::Insured => format!("ship to {city} {how}, insured"),
    }
}

fn main() {
    println!("{}", ship("Wuhan", Speed::Express, Cover::Plain));     // ship to Wuhan by express
    println!("{}", ship("Xi'an", Speed::Truck, Cover::Insured));      // ship to Xi'an by truck, insured
    println!("{}", ship("Chongqing", Speed::Ship, Cover::Insured));   // ship to Chongqing by ship, insured
}
```

上面这段 Rust 代码做的事：`ship` 的参数变成了 `Speed` 和 `Cover`。第一个 `match` 把运输方式变成一句话，交给变量 `how`；第二个 `match` 按保不保价拼出完整的一句。调用处现在读得出来：`Speed::Express` 是快递，`Cover::Plain` 是不保价。前两行打印的和原来一模一样，第三行是新加的船运。

**关键要点**：一个布尔参数只写着 `true` 或 `false`，读的人得去翻函数的定义才知道它问的是什么；一个枚举参数把答案写在名字里。两个各自独立的布尔值，就换成两个枚举。第 4 步里编译器指给你的那一处，就是“先是对手，后来是帮手”：它替你记着每一种情况。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给解析分数的函数设计错误类型</strong>（点击展开）</summary>

**挑战**：写一个解析分数的函数 `fn parse_score(text: &str) -> Result<u8, ScoreError>`，再用一个自己的错误类型把两种失败分开。先运行 `cargo add thiserror`。

1. 用 thiserror 定义 `ScoreError`，两个变体：`NotANumber`，消息是 `not a number`；`TooLarge(u8)`，消息是 `{0} is more than 100`。
2. `parse_score` 把文字变成 `u8`：变不成数字，交回 `NotANumber`；变成了但大于 100，交回 `TooLarge`，带上那个数；其余交回 `Ok`。
3. `main` 返回 `Result<(), ScoreError>`。对 `"85"`、`"130"`、`"abc"` 各调用一次 `parse_score`：成功就打印 `score` 和分数；`TooLarge` 是唯一要处理的失败，打印一句提醒，然后按满分算，打印 `score 100`；别的失败用 `return Err(error)` 原样往上交。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 自己的错误类型：只处理一种失败，其余的往上交
use thiserror::Error;

#[derive(Debug, Error)]
enum ScoreError {
    #[error("not a number")]
    NotANumber,
    #[error("{0} is more than 100")]
    TooLarge(u8),
}

fn parse_score(text: &str) -> Result<u8, ScoreError> {
    match text.parse::<u8>() {
        Ok(score) if score <= 100 => Ok(score),          // 守卫：分数要从 0 到 100
        Ok(score) => Err(ScoreError::TooLarge(score)),
        Err(_) => Err(ScoreError::NotANumber),
    }
}

fn main() -> Result<(), ScoreError> {
    for text in ["85", "130", "abc"] {
        let score = match parse_score(text) {
            Ok(score) => score,                          // 成功：就用这个分数
            Err(ScoreError::TooLarge(value)) => {        // 只处理这一种：太大就当成满分
                println!("{value} is more than 100, using 100");
                100
            }
            Err(error) => return Err(error),             // 其余的失败：原样往上交
        };
        println!("score {score}");                       // 先打印 score 85，最后打印 score 100
    }
    Ok(())
}
```

上面这段 Rust 代码做的事：`#[derive(Debug, Error)]` 和两个 `#[error("…")]` 让 thiserror 替 `ScoreError` 写好两种失败的消息。`parse_score` 用一个带守卫的 `match` 分三种情况。`main` 里，`Ok(score) => score` 直接取出分数；`Err(ScoreError::TooLarge(value)) => { … }` 只接住这一种失败，打印一句提醒，再把 100 当作这个 `match` 的值交出来；最后一个分支 `Err(error) => return Err(error)` 把其余的失败原样往上交。所以依次打印 `score 85`、`130 is more than 100, using 100`、`score 100`，轮到 `"abc"` 时就带着错误离开了循环。

最后那行 `Error: NotANumber` 不是你打印的：`main` 交回 `Err` 时，Rust 替你把它打印到标准错误，用的是 `Debug` 格式（给程序员看的模样，第 3 章讲过），所以你看到的是变体的名字，而不是 `#[error("…")]` 里的那句话。程序以退出码 1 结束。

**关键要点**：错误类型把“可能怎么失败”列成变体，调用的人就能只处理自己管得了的那一种，其余的用 `return Err(error)` 往上交。没有一个失败被悄悄吞掉，这和 `try { … } catch {}` 那种空着的 `catch` 正好相反。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：修掉 Clippy 的三条警告</strong>（点击展开）</summary>

**挑战**：把下面的程序贴进一个新项目的 `src/main.rs`。`cargo run` 一切正常，打印 `12 not allowed`、`15 welcome`、`18 welcome` 三行；`cargo clippy` 却有三条意见：`comparison to empty slice`（和空字符串比较）、``this `if` statement can be collapsed``（两个 `if` 可以合成一个）、``useless use of `vec!` ``（这里用不着 `vec!`）。Clippy 的措辞随版本略有不同，你看到的句子可能和这里差几个字，条数也可能不一样：以你自己屏幕上的输出为准。把它们全部改掉，打印结果要保持不变。

```rust
// Rust —— 能编译、能运行；clippy 对它有三条意见
fn verdict(age: u8, name: &str, has_ticket: bool) -> String {
    let mut result = String::from("not allowed");
    if age >= 13 {
        if has_ticket {
            result = String::from("welcome");
        }
    }
    if name == "" {
        result = String::from("no name");
    }
    result
}

fn main() {
    let ages = vec![12, 15, 18];
    for age in ages.iter() {
        println!("{} {}", age, verdict(*age, "Ada", true));
    }
}
```

1. 运行 `cargo clippy`，对照每条警告给出的位置（文件名和行号）和 `help:`，找到对应的那一行。
2. 三处都照着改，直到 `cargo clippy` 一条警告也不再打印。
3. 再运行 `cargo run`，确认打印的还是原来那三行。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 三条意见都改掉了：打印结果和原来一模一样
fn verdict(age: u8, name: &str, has_ticket: bool) -> String {
    let mut result = String::from("not allowed");
    if age >= 13 && has_ticket {                            // 两个 if 合成一个
        result = String::from("welcome");
    }
    if name.is_empty() {                                    // 直接问“是不是空的”
        result = String::from("no name");
    }
    result
}

fn main() {
    let ages = [12, 15, 18];                                // 只是挨个读一遍：数组就够
    for age in ages.iter() {
        println!("{} {}", age, verdict(*age, "Ada", true));   // 12 not allowed，然后是 15 welcome，最后是 18 welcome（打印出来的结果）
    }
}
```

**关键要点**：Clippy 的警告不是错误，可它指出的每一处都在说“你写的比你需要的多”。照着位置和 `help:` 改，改完再跑一遍 `cargo clippy` 和 `cargo run`：前者确认一条警告也不剩，后者确认程序做的事没有变。

</details>
</details>

***
