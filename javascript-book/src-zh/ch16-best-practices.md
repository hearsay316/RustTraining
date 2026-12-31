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

在 JavaScript 里，一个值要等程序运行起来以后才见分晓，几乎可以是任何东西，所以代码得自己检查：`if (!user)`（“要是没有 `user`”），`if (typeof x === "number")`（“要是 `x` 是数字”）。TypeScript（给 JavaScript 加上类型标注的一种写法，会提前检查类型）会在程序运行之前加上检查，但只检查你写了类型的地方，而且一个 `any` 就能把检查关掉。Rust 让你把这些检查搬进类型里。

### 只可能有这几种情况

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **对象（object）**：把几样相关的数据打包在一起的东西，比如一个用户有名字、有状态。
> - **字段（field）**：对象里的一项，写作 `名字: 值`。
> - **布尔值（boolean）**：只有 `true`（是）和 `false`（否）两个值的类型。
> - **`const`**：用来声明一个之后不能再改的名字。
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

上面这段 Rust 代码做的事：`enum Status { … }` 定义了一个枚举，里面恰好有三种情况（变体）：`Active`（激活）、`Inactive`（未激活）、`Banned`（封禁）。`struct User` 只有名字和状态两个字段，原来那两个各自为政的布尔值，换成了一个 `status`。`can_log_in` 函数用 `match` 按状态来判断：只有 `Active` 才返回 `true`。`main` 里造了一个被封禁的用户 `Ada`，所以打印出 `Ada: can log in = false`。最后那个被注释掉的 `Status::Paused` 是想再造出第四种状态“暂停”，枚举里没有它，编译器直接拒绝，报 `E0599`。

> **💡 生活比喻**
> 一台电风扇的旋钮只能指向“关”“低风”“高风”三档之一。旋钮转到“低风”，就不可能同时是“高风”，也不用再写一张纸条去检查“会不会两个档同时开着”。相反，要是换成几个各自独立的开关，就可能出现“低风和高风同时按下”这种根本不该有的组合。
>
> 对应到程序里：旋钮是字段 `status`，它的类型是枚举 `Status`；三个档位是三个变体；各自独立的开关是 JavaScript 里那两个各自为政的布尔值（`isActive` 和 `isBanned`）；“不用再写的检查”，是你在 JavaScript 里本来要写的那句 `if`（比如“要是激活，而且没被封禁”），有了旋钮它就用不着了。

这个做法有一个名字，叫**让不合法的状态根本表示不出来**（making invalid states unrepresentable）：“既激活又封禁”不是一个任何人能造出来的值，所以你本来要写的那句检查不需要了，测试也不会漏掉它。而且 `can_log_in` 必须处理每一个变体：漏掉一个，程序就编译不过。`Option<T>` 和 `Result<T, E>` 是同一个思路，分别对付“可能没有东西”和“这件事失败了”。所以写函数时先写签名（signature，也就是函数的名字、参数和返回类型），再问一句：调用的人能不能传一个没有意义的值进来？能的话，就改类型，直到答案是“不能”：该用枚举的地方别用 `String`；该用 `struct UserId(u32)` 的地方别直接用 `u32`（`struct UserId(u32)` 是一个只装着一个 `u32` 的小结构体，这样“用户编号”和普通数字就成了两种不同的类型，谁也冒充不了谁）。

### 进阶：每种状态只带自己要的数据

`Status` 的三个变体都只是一个名字。更多的时候，每种状态还带着自己的数据。一个包裹在运输中，就得有运单号。已签收，就得有签收人。在 JavaScript 里，最省事的写法是把所有字段都放进同一个对象，不管现在是什么状态。

```js
// JavaScript —— 一条记录带着所有字段，不管现在是什么状态
const parcel = { state: "moving", tracking: null, signedBy: null };
function describe(parcel) {
  if (parcel.state === "waiting") return "not shipped yet";
  if (parcel.state === "moving") return "on its way: " + parcel.tracking;
  return "signed by " + parcel.signedBy;
}
console.log(describe(parcel));   // on its way: null
```

上面这段 JavaScript 代码做的事：`parcel`（包裹）有三个字段。`state`（状态）是 `"moving"`（运输中）。`tracking`（运单号）和 `signedBy`（签收人）都是 `null`，表示“这里没有值”（第 6 章讲过）。`describe`（描述）按状态拼一句话，分三种。`===` 是 JavaScript 的严格相等，相当于 Rust 的 `==`。第一种，状态是等待，交回 `not shipped yet`（还没寄出）。第二种，状态是运输中，交回 `on its way:`（在路上），后面用 `+` 接上运单号。第三种：前两种都不是，就当作已签收。交回 `signed by`（由谁签收），后面接上签收人的名字。

这个包裹是第二种。可它的运单号是 `null`，接上去就成了 `null` 这四个字母。于是打印 `on its way: null`。程序没报错，却把一句错话交了出去。

它和本章开头那个“既激活又封禁”的用户是同一种毛病。几个字段各管各的，凑出了一个不该有的组合。

Rust 的办法：让每种变体只带自己需要的数据。想亲手试：下面三段合起来是一个程序。先把 `hello` 项目（第 2 章建的）里 `src/main.rs` 的内容全删掉，再把三段贴进去，中间各空一行。不删原来的内容，文件里就有两个 `main`，编译不过。然后运行 `cargo run`。

```rust
// Rust —— 每个变体只带这种状态需要的数据，要的字段不写就造不出来
enum Parcel {
    Waiting,                             // 还没寄出：什么都不用带
    Moving { tracking: String },         // 运输中：必须带运单号
    Delivered { signed_by: String },     // 已签收：必须带签收人的名字
}
```

上面这段 Rust 代码做的事：`Waiting`（还没寄出）什么都不带。`Moving { tracking: String }`（运输中）必须带一个运单号。`Delivered { signed_by: String }`（已签收）必须带签收人的名字。变体里带数据的写法，第 6 章讲过。

```rust,ignore
// Rust —— match 分情况，每种情况只能用到自己带的数据
fn describe(parcel: &Parcel) -> String {
    match parcel {
        Parcel::Waiting => String::from("not shipped yet"),
        Parcel::Moving { tracking } => format!("on its way: {tracking}"),
        Parcel::Delivered { signed_by } => format!("signed by {signed_by}"),
    }
}
```

上面这段 Rust 代码做的事：`match` 按变体分三种情况。`Parcel::Moving` 读作“`Parcel` 里面的 `Moving`”。`Parcel::Moving { tracking }` 对上变体的同时，把里面的运单号交给变量 `tracking`。引号里带花括号的 `{tracking}`，是把变量 `tracking` 的值直接填进这句话里。`Waiting` 那一支用不到任何数据。`Delivered` 那一支只能拿到签收人，拿不到运单号。

```rust,ignore
// Rust —— 造三个包裹，依次打印
fn main() {
    let parcels = [
        Parcel::Waiting,
        Parcel::Moving { tracking: String::from("SF123") },
        Parcel::Delivered { signed_by: String::from("Ada") },
    ];
    for parcel in &parcels {
        println!("{}", describe(parcel));
    }
    // let broken = Parcel::Moving { };   // ❌ error[E0063]: missing field `tracking`（少了字段 tracking）
}
```

上面这段 Rust 代码做的事：`let parcels = [ … ];` 用方括号直接写出一个数组（第 3 章讲过）。数组长度固定，这里正好三个包裹。`vec!` 造的是能变长的 `Vec`（第 5 章讲过），这里用不着。方括号里造了三个包裹。`Waiting` 后面什么都不用写。`Moving` 后面的花括号里写着运单号。

这里的 `Parcel::Moving { tracking: String::from("SF123") }` 和上面 `describe` 里的 `Parcel::Moving { tracking }` 长得像，意思正相反。这里花括号里是 `名字: 值`，是装进去，造一个新包裹。那里花括号里只有一个名字，是拆开，把里面的运单号取出来用。

循环把每个包裹交给 `describe`，依次打印 `not shipped yet`、`on its way: SF123`、`signed by Ada`。最后那行被注释掉的 `Parcel::Moving { }` 想造一个没有运单号的运输中包裹。编译器拒绝，报 `E0063`，说少了字段 `tracking`。想亲眼看，取消那一行的注释，就是把行首的 `//` 删掉，运行一次，看完把 `//` 加回去。

这里省掉的，是你本来要写的那种检查：“要是正在运输，运单号在不在？”数据挪进了变体，这个问题就不存在了。反过来，要是把这条记录写成一个结构体：一个 `state` 字段，再加两个 `Option<String>` 字段。毛病就回来了。`Some` 照样能出现在不该出现的状态旁边。

### 先是对手，后来是帮手

> **📖 名词解释**（这一节的新面孔）
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。它多了一步编译检查，能在程序运行之前发现很多错误。
> - **`any`**：TypeScript 里的一种类型，意思是“什么都行”。把一个值标成 `any`，编译器就不再检查它。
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

第 9 章讲的是具体机制：`Result<T, E>`、`?`、`panic!`。策略只有一句话：**预料之中的失败是值，bug 才用 panic。** 用户、文件或网络能造成的任何问题，比如少了一项设置、文字不是数字、服务器宕机，都以 `Err` 的形式交回来。panic 留给那种本该不可能出现的状态；`unwrap()` 和 `expect("…")` 都是换了伪装的 panic。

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

### 库用 thiserror，程序用 anyhow

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **类（class）和 `extends`**：JavaScript 里把数据和函数打包在一起的一种写法。`class MissingFieldError extends Error {}` 定义了一个新类，它接在 `Error`（JavaScript 自带的错误类）后面，所以也是一种错误。
> - **`throw`**：抛出一个错误。代码执行到这儿就跳出去，跳到专门接它的地方。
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

上面这段 JavaScript 代码做的事：第一行定义了一个自己的错误类 `MissingFieldError`。函数 `readNumber(config, field)` 想从配置对象 `config` 里读出一项 `field` 的数字：先用 `in` 检查有没有这一项，前面的 `!` 读作“非”，所以“没有这一项”时执行 `throw new MissingFieldError(...)`，抛出一个错误，消息是 `the field port is missing`（“port 这一项缺失”）；有这一项，就用 `Number(…)` 把它变成数字。接下来 `try { readNumber({}, "port"); }` 用一个空对象 `{}` 去调用它，自然没有 `port` 这一项，于是错误被抛出，跳进 `catch`，括号里的 `error` 就是接住的那个错误。`error instanceof MissingFieldError` 问“这是 `MissingFieldError` 造出来的吗？”，是，所以打印出 `true`，后面跟着错误消息 `error.message`。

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

运行它，先打印 `port 8080`，接着打印 `Error: reading the configuration`、一行 `Caused by:`（起因）和 `the field timeout is not a number`，最后以退出码 1 结束（退出码是程序结束时交给系统的一个数字，0 表示一切正常，别的数字表示出了问题）。库把“可能出什么错”说得清清楚楚：调用的人用 `match` 分别处理各个变体，这正是 JavaScript 版本里 `instanceof` 的活，只不过编译器不肯放过漏掉变体的 `match`。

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
// Rust —— 只读取的函数接收一个引用；什么都没有复制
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

上面这段 Rust 代码做的事：`receipt` 函数的参数是 `&[String]`，一个切片（slice，“一串值”的借来的视图，第 7 章讲过）的引用，意思是“把清单借给我看一眼”。它用 `join(", ")` 把各项用逗号连成一句话交回来，什么都没复制。`main` 里被注释掉的那一行先 `clone()` 复制整张清单，再传进去。它能编译，但白白复制了一遍。没注释的那一行直接写 `&cart`：把清单借出去，`cart` 还是你的，所以之后还能打印 `cart.len()`，结果是 2。

> **💡 生活比喻**
> 同桌想看你字典里的一个词。他不需要把整本字典复印一遍（那要花纸、花时间，还多出一本很快就没用的副本），只要说一句“借我看一下”。当然，如果他想在书上做自己的标记，那就得复印一份自己的。
>
> 对应到程序里：字典是 `cart`；“借我看一下”是传引用 `&cart`；复印是 `clone()`；想在书上做自己的标记，是函数必须自己留一份副本的情况。

先不写 `clone()` 去调用。编译器要是回答 `error[E0382]`（一个值被移走以后又用了它），它其实是在问：这个函数必须把值留下来吗？如果函数只是读，就把参数改成引用。如果它必须留下，就把值传进去，让它移动过去。只有当调用的人以后还需要这个值，**而且**函数也需要自己的一份副本时，才轮到 `clone()`。

### 能用 `&str` 的地方却用了 `String`

在 JavaScript 里，字符串就只是字符串；在 Rust 里，它有一个主人。规则很短。只读取的函数接收 `&str`；手里有 `String` 的调用者写 `&text` 就能把它借出去。拼出新文字的函数返回 `String`；必须保存文字的结构体（struct，把几样数据打包在一起的写法，第 5 章讲过）自己拥有一个 `String`；固定不变的文字是 `&'static str` 字面量。`fn shout(text: String)` 能编译，但它逼着每一个调用者交出一整个 `String`；clippy（Rust 自带的代码检查工具，下一小节细讲）的 `ptr_arg` 检查会警告那些用 `&str` 或 `&[T]` 就足够的 `&String` 和 `&Vec` 参数。

### 用下标写循环，不理会 clippy

> **📖 名词解释**（这一节的新面孔）
> - **clippy**：Rust 自带的代码检查工具（linter）。它专挑写得不地道的代码，提出警告，但程序照样能编译、能运行。
> - **切片（slice）**：“一串值”的一个借来的视图，写作 `&[T]`（`T` 是任意一种类型）。第 7 章讲过。
> - **下标（index）**：元素在数组里的编号，从 0 开始。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。第 12 章讲。
> - **`tsc`**：TypeScript 的编译器，负责报告类型错误。
> - **CI（持续集成）**：每次把代码交上去，服务器就自动编译、测试的那套流程。
> - **git**：记录代码改动历史的工具。用 `cargo new` 新建的项目默认就是一个 git 仓库；“提交”（commit）是把当前的改动记进历史。

`cargo build`（让 Cargo 这个管家工具把程序编译出来）接受下面这个程序，它也能运行。clippy 对标出的四行各有一条意见；第二个函数是去掉这四行毛病以后的同一个东西。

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

clippy 的四条警告是：*the loop variable `i` is only used to index `cart`*（循环变量 `i` 只是拿来给 `cart` 当下标）、*equality checks against true are unnecessary*（和 `true` 比较是多余的）、*unneeded `return` statement*（不需要 `return` 语句），以及 *writing `&Vec` instead of `&[_]` involves a new object where a slice will do*（写成 `&Vec` 而不是 `&[_]`，多出一个对象，其实一个切片就够了）。用下标写循环本身就是一个习惯：迭代器链用的是你在 JavaScript 数组上早就用惯的 `map` 和 `filter`，而且没有可能越界的下标（[第 12 章 — 闭包和迭代器](ch12-closures-and-iterators.md)）。

像对待 `tsc` 报的错一样对待 clippy 的警告：先把它们改掉再往下走。`cargo clippy --fix` 只会应用那些不需要你动脑修改的建议（这里是 `== true` 和最后那个 `return`），其余的留给你；因为它要改你的文件，除非这个包放在一个干净的 git 工作副本里（改动都已提交），否则它拒绝运行，所以先提交，或者加上 `--allow-dirty`。很多项目在 CI 里运行 `cargo clippy -- -D warnings`，这样一条警告就会让构建失败（[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md)）。

> **💡 生活比喻**
> 作文交上去，门卫只管它是不是按时交了；语文老师却会圈出“啰嗦”“重复”“不规范”的句子。有些错别字老师直接帮你改掉，有些病句只能圈出来，让你自己重写。班规还可以定成“只要有一个圈，就不算交作业”。
>
> 对应到程序里：门卫是 `cargo build`，只管程序能不能编译、能不能运行；语文老师是 clippy 的警告；老师直接帮你改掉的错别字，是 `cargo clippy --fix` 应用的那些建议；圈出来让你自己改的，是它留下的其余建议；“有一个圈就不算交作业”，是 CI 里的 `cargo clippy -- -D warnings`。

### 再说三条

> **📖 名词解释**（这一段的新面孔）
> - **借用检查器（borrow checker）**：编译器里专门检查借用规则的那一部分：同一时刻，要么很多人只读地借，要么恰好一个人借去写。第 7 章讲过这两条规则。
> - **`Rc` 和 `RefCell`**：两个智能指针（带额外管理功能的收纳盒）。`Rc` 让几个人共用一件东西；`RefCell` 把借用规则的检查从编译时挪到程序运行的时候。第 7.1 章讲过。
> - **字段和方法**：结构体里的每一项叫字段；写在 `impl` 里的函数叫方法。第 5 章讲过。
> - **trait（能力清单）**：规定“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。第 10 章讲过。
> - **基类（base class）**：被 `extends` 继承的那个类，也就是“父类”。

- **和借用检查器对着干。** 出现借用错误时，不要只是加 `clone()`、`Rc` 或 `RefCell` 直到错误消失：`RefCell` 把同样的检查挪到运行时，违反了就 panic，而造成问题的那个设计原封不动。编译器问的是“谁可以改这个值，可以改多久”；本章最后一节讲的就是回答这个问题的几种走法。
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

上面这段 Rust 代码做的事：`scores.get("ada")` 找到的值是借来的，`unwrap()` 之后 `ada` 的类型是 `&i32`，它还牵着 `scores`（一个借用）。被注释掉的三行如果打开：手里还握着这个借用，就去 `insert`（往集合里加一项），等于想把 `scores` 借来写，编译器不肯。打开以后的报错是这样的：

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

报错不用整段读完，只看指着的记号。第一行是标题：开头的 `error[E0502]` 是报错码，后面的 `cannot borrow … as mutable because it is also borrowed as immutable` 是说“不能把 `scores` 借来写，因为它已经被借去读了”。下一行 `--> src/main.rs:7:5` 的箭头指出出事的位置：第 7 行第 5 列（把上面整个代码块连同第一行注释贴进 `src/main.rs`，行号正好对得上）。`------` 指向第一次借用的地方，`^^^^` 指向和它冲突的那次借用，`---` 指向后来又一次用到借用的地方。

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
    // let port = config.get("port").unwrap().parse().unwrap();   // ❌ error: type annotations needed（需要类型标注）
    let text = config.get("port").copied().unwrap();   // 这是一个 &str
    let port: u16 = text.parse().unwrap();             // ✅ 一行一步，每一步都有自己的类型
    println!("{}", port + 1);                          // 8081（打印出来的结果）
}
```

上面这段 Rust 代码做的事：被注释掉的那一行一口气做了三件事：从配置里取出 `"8080"`、`unwrap()`、再用 `parse()` 把文字变成数字。编译器在这一长串中间的 `.parse()` 下面画了线，说需要类型标注（type annotations）。拆开以后，`text` 这一行取出文字（类型是 `&str`），`port` 这一行单独写上 `: u16`，说明要变成哪一种数字，所以打印出 `8081`。

编译器标出链条中间的 `.parse()`，要一个类型。拆开以后，这个问题落在短短的一行上，答案就是标注 `: u16`，或者第 11 章用过的 turbofish 写法 `text.parse::<u16>()`（turbofish 就是 `::<类型>` 这个写法，意思是“这里请用 `u16`”）。同样的拆法对借用错误也有帮助：一个类型是 `Option<&User>` 的 `let`，能看出是哪个变量一直握着借用；而一步只有在有了自己的一行以后，才能被挪到它该在的位置。

于是 `E0502` 的意思就是：某次借用活得比它需要的时间长。有四种走法几乎能解决所有情况。**让它早点结束**：用 `copied()`、`clone()` 或 `to_string()` 把那个小值复制出来，就像上面的 `ada`。**记下标，不记引用**：保存元素在集合里的位置，而不是指向它的引用。**返回自己拥有的数据**，也就是返回 `String`，而不是 `&str`，这样借用在 `return` 的那一刻就结束了。**先列一张单子**：先把要改的东西收集起来，再动手改集合，JavaScript 里的 `Object.keys` 就是这么干的（`Object.keys(对象)` 把一个对象的所有键收集成一个数组，拿到这张单子以后再去改对象）。都不合适的时候，用一对花括号 `{ … }` 围成一个块：在块里面声明的借用，到右花括号那儿全部结束。

> **💡 生活比喻**
> 你在图书馆借了一本很厚的名录，手指一直按在“张三”那一页上，管理员就没法把新的一页插进去重排。办法有四个：只把你需要的那几行抄在便条上，把书还回去；记住“第 57 页”，需要时再翻；抄下一整页带走；或者先把要改的页码都列在纸上，等还了书，再请管理员按单子去改。
>
> 对应到程序里：名录是被借用的集合（比如 `scores`）；按着的那一页是借用；抄几行，是用 `copied()`、`clone()` 或 `to_string()` 把小值复制出来；记页码，是用下标代替引用；抄一整页带走，是返回自己拥有的 `String`；先列单子再改，是 `Object.keys` 那种“先收集，再修改”；把书还回去的那一刻，就是借用结束的位置。

***

## 进阶：好代码是什么样

这一章讲了四样东西：用类型来设计、错误怎样处理、哪些习惯要扔掉、报错怎样看。它们各自回答一个问题。合起来，其实是在回答一个更大的问题：好代码长什么样？

好代码的标准只有一条：**别人一眼能看懂。** 这个“别人”包括三个月后的你。到那时你早忘了当初怎么想的。你看自己写的代码，和看别人写的一样吃力。

具体是四条，一条一条说。

- **名字说清楚装的是什么。** `let a = 3;` 过三个月谁也不知道 `a` 是什么。写成 `let width = 3;` 就清楚了。`width` 是“宽”。
- **函数短，只做一件事。** 一个函数一屏能看完最好。长到要翻页，就拆成两个。拆出来的每个，名字都能用一句话说清。前面“给每一步起名字，再缩短借用”那一节把一个长算式拆成几行 `let`，是同一个道理。
- **不该出错的地方，让错写不出来。** 这是“只可能有这几种情况”那一节说的。可能的情形用 `enum`、`Option`、`Result` 列全了，不该有的组合就造不出来。
- **该出错的地方，交回 `Result`。** 这是“什么时候 `unwrap` 是可以接受的”那一节说的。用户打错字、文件不在、网络断了，这些都料得到。料得到的失败，交回 `Err`，不要 `unwrap()`。

这四条，光靠自己的眼睛查，容易漏。前两条工具帮不上。名字清不清楚、函数长不长，只有人看得出来。后两条主要靠编译器按类型把关，Rust 自带的两样工具只帮上一点边。两样工具都是让管家 cargo 运行一个程序，不用另装。第 2 章说过，Rust 的工具架上有 `rustfmt` 和 `clippy`。`cargo fmt` 运行的是 `rustfmt`，`cargo clippy` 运行的是 `clippy`。

> **📖 名词解释**（这一节的词）
> - **排版**：代码在文件里怎么摆。哪里换行、一行开头空几格（这叫缩进）、哪里空一格，都是排版。
> - **`cargo fmt`**：让管家 cargo 运行排版工具 rustfmt。它把项目里的源代码重新排一遍。`fmt` 是 format（排版）的缩写。
> - **警告（warning）**：一种提醒。它说“这里写得不好”，不说“这里错了”。有警告，程序照样能编译、能运行。
> - **`return`**：马上从函数里交回一个值。函数里它后面的代码不再执行。

> **💡 生活比喻**
> 作文写好了，你请字写得好的同桌帮你重新抄一遍。他一个字不改，只管每段开头空两格、标点各占一格、字和字留一样宽。抄完再交给语文老师。老师圈出啰嗦的句子，在旁边写上“删掉这个字”。
>
> 对应到程序里：你的原稿是源代码 `main.rs`。抄写的同桌是 `cargo fmt`，它只管排得整齐。语文老师还是 clippy，前面用它比喻过。老师写的“删掉这个字”，是 clippy 警告里 `help:` 后面的那几行。
>
> 和抄写不一样的地方：电脑不会另抄一份。`cargo fmt` 直接把 `main.rs` 改成排好的样子。

想亲手试这两样工具，照这六步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 打开一个终端，停在放 `hello` 的那个文件夹里。它是上一级文件夹，`hello` 在它里面。终端没开着，就用文件资源管理器打开这个上一级文件夹，在地址栏输入 `powershell`，按回车。这是第 2 章的办法，只是打开的是上一级文件夹。
3. 在终端里输入 `cd hello`，进入它。提示符的最后是 `hello`，就说明对了。
4. 在编辑器里点“文件 → 打开文件夹”，选 `hello`。再点开 `src` 里的 `main.rs`。
5. 把里面的内容全删掉，换成下一节开头那段代码，保存。
6. 在 `hello` 文件夹里的终端运行命令，看结果。每试完一段，再换下一段。

提示符的最后不是 `hello` 就运行，命令会说找不到 `Cargo.toml`，第 2 章见过这个报错。回到放 `hello` 的那个文件夹，重新 `cd hello`。

### 工具一：`cargo fmt`，自动排整齐

先看一段排得乱的代码。它能编译、能运行，只是难看。

```rust
// Rust —— 能编译、能运行，只是排得乱
fn area(width:u32,  height:u32) -> u32{
        width*height
}
fn main(){
    let width=3; let height = 4;
        println!( "area: {}", area( width,height ) );
}
```

上面这段 Rust 代码做的事：`area`（面积）收两个数，交出它们相乘的结果。两个数是 `width`（宽）和 `height`（高）。`main` 里宽是 3、高是 4。它调用 `area`，打印 `area: 12`。代码本身没有错，只是乱。乱在哪几行，从上往下看。行号把第一行注释算在内，编译器数的也是这个。

- 第 2 行：逗号后面，第一个不空格，第二个却空了两格。`u32` 和 `{` 之间也没空格。
- 第 3 行：`width*height` 前面空了八格，`*` 两边没有空格。
- 第 5 行：`fn main(){` 的 `)` 和 `{` 挨在一起。
- 第 6 行：挤着两句 `let`。`width=3` 的等号两边不空，`height = 4` 却空了。
- 第 7 行：`println!` 前面空了八格，括号里也多了空格。

读的人看着费劲。

把这段换进 `src/main.rs`，保存。保存这一步不能省。`cargo fmt` 读的是硬盘上的文件，没保存的内容它看不见。然后在 `hello` 文件夹里的终端运行：

```bash
$ cargo fmt
```

`$` 后面是你的命令。`$` 本身不用打，第 2 章说过。按回车，屏幕上什么也没多打。这是对的。`cargo fmt` 已经直接把 `main.rs` 改了。回到编辑器看，代码变成了这样：

```rust
// Rust —— 能编译、能运行，只是排得乱
fn area(width: u32, height: u32) -> u32 {
    width * height
}
fn main() {
    let width = 3;
    let height = 4;
    println!("area: {}", area(width, height));
}
```

上面这段 Rust 代码做的事和刚才一模一样，运行还是打印 `area: 12`。变的只是排版。和上面那五条一一对应：

- 第 2 行：逗号后面统一空一格。`u32` 和 `{` 之间空了一格。
- 第 3 行：前面的八格变成四格。`*` 两边各空一格。
- 第 5 行：`fn main(){` 变成 `fn main() {`。
- 原第 6 行：拆成第 6、7 两行，一句一行。等号两边统一空一格。
- 原第 7 行：前面的八格变成四格。括号里多出来的空格去掉了。

第一行注释还是原来那句。cargo fmt 只动空格、换行和缩进，不改任何一句话，也不动注释。再运行 `cargo run`，打印还是 `area: 12`。想再试一次，把排得乱的那段重新贴进去，保存，再运行一遍 `cargo fmt`。

### 工具二：`cargo clippy`，挑毛病

排版整齐了，再看代码本身写得地不地道。这是 clippy 的活。前面说过，`cargo build` 像门卫，只管程序能不能编译。clippy 像语文老师，专圈“啰嗦”“不规范”的句子。这一节带你亲眼看一次老师怎么圈。

把下面这段换进 `src/main.rs`，保存。

```rust
// Rust —— ⚠️ 函数最后一行写了 return，clippy 会提意见
fn price(age: u8) -> u32 {
    if age < 13 {
        return 20;
    }
    return 50;
}

fn main() {
    println!("{}", price(15));
}
```

上面这段 Rust 代码做的事：`price`（票价）按年龄定价。不到 13 岁，交回 20。否则交回 50。`main` 里查 15 岁的票价，打印 `50`。它能编译、能运行。`cargo build` 照样放行，只打几行 `Compiling`、`Finished`，不说你的代码有什么毛病。在 `hello` 文件夹里的终端运行：

```bash
$ cargo clippy
```

屏幕上先打一行 `Checking hello …`（正在检查）。接着是 clippy 的一条意见。其中的几行是这样的：

```text
warning: unneeded `return` statement
 --> src\main.rs:6:5
  |
6 |     return 50;
  |     ^^^^^^^^^
help: remove `return`
6 -     return 50;
6 +     50
```

这条意见，还是看三处。下面说“引文第 N 行”，指的是书里引的这八行。从 `warning:` 那一行数起，它是第 1 行。

- **结论**（引文第 1 行）：`warning` 是“警告”。`unneeded` 是“不需要的”。整句是说：这个 `return` 是多余的。原话是 ``warning: unneeded `return` statement``。
- **地点**（引文第 2 行）：`src\main.rs:6:5`。代码第 6 行、第 5 个字符。空格也算字符：这一行开头有 4 个空格，`return` 的 `r` 正好是第 5 个。代码的行号把第一行注释算在内。你没抄注释，就是第 5 行。Windows 上路径里的斜杠是 `\`。macOS 和 Linux 上写成 `src/main.rs`，只是斜杠的方向不同。
- **箭头**（引文第 4、5 行）：第 4 行是出事的那一行代码，原样摘出来。第 5 行一排 `^` 指着 `return 50;` 这几个字。

和编译器的报错一样，clippy 的意见常常也带一条**建议**。引文第 6 行 ``help: remove `return` ``，`help` 是“帮忙”。这句是说“把 `return` 去掉”。引文第 7、8 行是改法。`6 -` 开头的那一行是原来的写法。`6 +` 开头的那一行是改成的样子。照它说的，`return` 和末尾的分号 `;` 一起去掉，只剩 `50`。

书里省略了五行。你在屏幕上会多看到它们，三处：

- 箭头那一行下面，有一行只有 `|`，还有两行以 `=` 开头。`=` 开头的一个是网址，一条是给编译器看的说明，先不用管。
- `help:` 那行下面，还有一行只有 `|` 的。
- `6 +` 那行下面，还有一行只有 `|` 的。

所以从 `warning:` 往下数，`warning:` 算第 1 行。`help:` 在屏幕上是第 9 行，不是第 6 行。`6 +` 那行在屏幕上是第 12 行。再往下空一行，是一句总结，末尾是 `generated 1 warning`。意思是“hello 这个程序有 1 条警告”。它后面括号里还接着 ``run `cargo clippy --fix …` ``。那是一条命令，意思是“运行它，这一条不用你动手，自动改好”。现在不用管。再往下才是 `Finished`。

照着建议改。`return 20;` 那一行不用动。它在 `if` 里面，意思是“不到 13 岁就提前交回 20”，不多余。最后一行的 `return` 和分号 `;` 一起去掉，只留 `50`：

```rust
// Rust —— ✅ 最后一行直接写值，不写 return
fn price(age: u8) -> u32 {
    if age < 13 {
        return 20;
    }
    50
}

fn main() {
    println!("{}", price(15));
}
```

上面这段 Rust 代码做的事：最后一行直接写 `50`，不写 `return`。函数最后一行不加分号，它的值就是函数交回的值（第 4 章讲过）。再运行 `cargo clippy`，一条警告也没有了，只剩 `Checking`、`Finished`（检查完了）这两行。再运行 `cargo run`，还是打印 `50`。别只删 `return`、留下 `50;`。多了那个分号，函数就什么也没交回，编译不过，报 `E0308`（第 4 章见过）。

clippy 的意见是警告，不是报错。不理它，程序照样能编译、能运行。可是老师圈的句子，先改掉再往下走。前面说过这话。每条意见都带着地点和建议，照着改不费事。写完代码的顺序就是一句话：先 `cargo fmt` 排整齐，再 `cargo clippy` 看有没有意见，最后 `cargo run`。前两个谁先谁后都行。

***

## 进阶：这一章常见的三个错误

下面三个，几乎人人都会遇到一次。第一个编译器帮不了你。第二个要运行起来才看得到。第三个编译器会提醒，可提醒很容易被当成耳旁风。

这几段是写错的代码，看它错在哪就行。想亲眼看报错，先把 `hello` 项目里 `src/main.rs` 的内容全删掉。再把这段换进去，运行一次，看完换成下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。抄代码之前，把输入法切到英文。报错里的路径照 Windows 的屏幕抄，斜杠是 `\`。macOS 和 Linux 上是 `/`。

### 错误一：名字没说清装的是什么

先讲一个小故事。三个月前，你给班里的义卖会写了一个算账的程序。今天同学说：“一支笔的价钱改成 35，你再算一遍。”你打开 `main.rs`，看到的是这样：

```rust
// Rust —— ⚠️ 能编译、能运行，可是 x、y、z 装的是什么，得猜
fn main() {
    let x = 30;
    let y = 4;
    let z = x * y;
    println!("{}", z);   // 120
}
```

上面这段 Rust 代码做的事：`x` 乘 `y`，结果装进 `z`，打印 `120`。它没有错，运行得很好。可是 `x`、`y`、`z` 是什么？是价钱、数量、总价？还是别的？你想不起来。你只能把整个程序从头读一遍，猜哪一个是要改的。猜错了，就改错了地方。

这是编译器帮不上的忙。`x` 是个合法的名字，它不报错，也不警告。只有读代码的人吃力。读代码的人，常常就是三个月后的你。

改法很简单：名字里说出它装的是什么。

```rust
// Rust —— ✅ 名字说了装的是什么，一看就知道改哪一行
fn main() {
    let pen_price = 30;        // 一支笔的价钱
    let pen_count = 4;         // 笔有几支
    let total = pen_price * pen_count;
    println!("{total}");       // 120
}
```

上面这段 Rust 代码做的事和刚才一模一样，还是打印 `120`。可是同学一说“笔的价钱”，你一眼就找到 `pen_price` 那一行。`pen_price` 是“笔的价钱”，`pen_count` 是“笔的数量”，`total` 是“总价”。名字里有几个词，就用下划线 `_` 连起来，像 `pen_price`。这是 Rust 的习惯写法。

起名字，记住三条：

- 名字说出装的是什么，不说它排第几。`a`、`b`、`x` 只是序号。`tmp` 是 temporary（临时的）的缩写，等于没起名。
- 名字长一点没关系。`pen_price` 比 `pp` 强。
- 函数的名字说它做的事。`read_age` 一看就知道是“读年龄”。`fn f()` 就得点进去看。

### 错误二：该交回 `Result` 的地方用了 `unwrap()`

你写了一个问年龄的小程序。年龄是用户打进去的文字，程序从命令行参数读到它（第 2 章讲过）。有的用户会打错。下面的代码为了短，先把用户可能打的一个字写成例子 `"x"`。真正让用户打字，就把 `"x"` 换成从参数读来的文字。毛病一样。

```rust
// Rust —— ❌ 用户打进来一个不是数字的字，程序就直接崩溃
fn read_age(text: &str) -> u8 {
    text.parse::<u8>().unwrap()
}

fn main() {
    let age = read_age("x");
    println!("next year: {}", age + 1);
}
```

上面这段 Rust 代码做的事：`read_age`（读年龄）想把文字变成数字。`parse::<u8>()` 把文字变成 `u8` 数字，`::<u8>` 说明要变成哪一种数字（第 11 章讲过）。后面接的 `.unwrap()` 的意思是“变不成就崩溃”。这一整行是函数的最后一行，末尾不加分号，算出的值就是函数交回的值（第 4 章讲过）。`main` 里传进去的是 `"x"`。运行 `cargo run`，程序崩溃了。屏幕上先打几行 `Compiling`、`Finished`、`Running`（正在编译、编译完成、正在运行），空一行，接着是这几行：

```text
thread 'main' (…) panicked at src\main.rs:3:24:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

这是崩溃的报错，不是编译的报错。看三处，和编译报错的三处不太一样。下面说“引文第 N 行”，指的是书里引的这三行，从 `thread` 那一行数起。

- **地点**（引文第 1 行）：`panicked at src\main.rs:3:24:`。`panicked` 是“崩了”。Rust 把程序崩溃叫 panic，第 3 章说过。地点是代码第 3 行、第 24 个字符，正是 `unwrap` 的第一个字母。`thread 'main'` 是“名叫 `main` 的线程”，程序一开始就在跑的那一个。括号里的 `…` 是线程的编号，每次运行都不一样，书上用 `…` 代替。
- **原因**（引文第 2 行）：这句是说“对一个装着 `Err` 的 `Result` 调用了 `unwrap()`”。英文是 ``called `Result::unwrap()` on an `Err` value``。后面 `ParseIntError { kind: InvalidDigit }` 是失败的具体说明。`ParseIntError` 是“把文字变成整数的错误”。`InvalidDigit` 是“遇到了不是数字的字符”。
- **提示**（引文第 3 行）：`note:` 是“备注”。这句让你设置一个环境变量，来看更详细的崩溃经过。环境变量像贴在公告栏上的便条，第 2 章讲过。现在不用管。

再往下，cargo 还会打一行 `error: process didn't exit successfully … (exit code: 101)`。意思是“程序没有正常结束，退出码是 101”。Rust 程序崩溃时，退出码是 101。

为什么错：`unwrap()` 的意思是“这里失败了，就是程序写错了，停下”。可用户打错字，不是程序写错了，是预料之中的事。前面说过，亲手写的字面量用 `unwrap()` 没问题。那是因为你确定它对。`"x"` 在这里代表用户打的字，你事先不知道会是什么。前面也说过：来自程序外面的输入，不要 `unwrap()`。这个函数该交回 `Result`。

改法：`read_age` 交回 `Result`。变不成数字，就交回 `Err`，让调用的人决定怎么办：

```rust
// Rust —— ✅ 变不成数字，就把失败交给调用的人
fn read_age(text: &str) -> Result<u8, String> {
    match text.parse::<u8>() {
        Ok(age) => Ok(age),
        Err(_) => Err(String::from("not a number")),
    }
}
```

上面这段 Rust 代码做的事：签名里返回类型从 `u8` 换成了 `Result<u8, String>`。签名就是函数的第一行：名字、参数、交回的类型。`match` 分两种情况（第 9 章讲过）。变成功了，`Ok(age) => Ok(age)` 把数字原样装进 `Ok` 交回去。变失败了，`Err(_)` 对上任何一种失败。`_` 表示“不管原来的错误是什么”。交回一句说明 `not a number`（不是数字）。

`main` 跟着改。两段合成一个文件，中间空一行：

```rust,ignore
// Rust —— ✅ main 分两种情况处理
fn main() {
    match read_age("x") {
        Ok(age) => println!("next year: {}", age + 1),
        Err(message) => println!("could not read the age: {message}"),
    }
}
```

上面这段 Rust 代码做的事：`read_age("x")` 交回的是 `Err`。所以走 `Err(message)` 这一条，打印 `could not read the age: not a number`（读不出年龄：不是数字）。程序没有崩溃，正常结束。把 `"x"` 换成 `"12"`，走 `Ok(age)` 那一条，打印 `next year: 13`。`unwrap()` 不是不能用，前面说过它没问题的三种地方。只是来自外面的输入，一次都别用。

### 错误三：算好的东西忘了用，警告也不理

你算好了一个总价，想把它打印出来。运行以后，屏幕上打印的却是件数。再往上翻，还有一段提醒。在 JavaScript 里，同样的事没有人会提醒你：

```js
// JavaScript —— 算好了 total 没用上，没有任何提醒
const prices = [30, 45, 120];
const total = prices[0] + prices[1] + prices[2];
console.log(`${prices.length} items`);   // 3 items —— 没人提醒 total 没用上
```

上面这段 JavaScript 代码做的事：`prices`（价钱）是三样东西的价钱。中间那行把三样加起来，装进 `total`（总价）。最后一行打印的是件数 `3 items`。`total` 根本没出现在里面。程序不报错，也不提醒。

Rust 不一样。算好的东西没用上，它会提醒：

```rust
// Rust —— ⚠️ 算好了 total，却一次也没用
fn main() {
    let prices = [30, 45, 120];
    let total: u32 = prices.iter().sum();
    println!("{} items", prices.len());
}
```

上面这段 Rust 代码做的事和 JavaScript 那段一样。`prices` 是用方括号直接写出来的数组，长度固定（前面讲过）。`prices.iter().sum()` 把它们加起来，装进 `total`，类型是 `u32`（`iter` 和 `sum` 第 12 章讲过）。最后一行打印的是件数 `3 items`。`total` 根本没出现在里面。运行 `cargo run`，程序照样能编译、能运行。可屏幕上多了一段提醒，在 `3 items` 的上面：

```text
warning: unused variable: `total`
 --> src\main.rs:4:9
  |
4 |     let total: u32 = prices.iter().sum();
  |         ^^^^^ help: if this is intentional, prefix it with an underscore: `_total`
  |
  = note: `#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default
```

这条提醒，还是看三处。下面说“引文第 N 行”，指的是书里引的这七行，从 `warning:` 那一行数起。

- **结论**（引文第 1 行）：`warning` 后面是 ``unused variable: `total` ``。`unused` 是“没用过”。变量 `total` 造出来了，一次也没人用。
- **地点**（引文第 2 行）：`src\main.rs:4:9`。代码第 4 行、第 9 个字符，正是 `total` 的第一个字母。
- **箭头**（引文第 4、5 行）：第 4 行是那行代码，原样摘出来。第 5 行的 `^^^^` 指着 `total`。

建议这次没有另起一行，跟在箭头的后面，以 `help:` 开头。它让你把名字改成 `_total`。意思是“要是故意的，就在名字前面加一个下划线”。最后两行以 `|` 和 `=` 开头，是边框和一条说明，先不用管。

这条提醒其实来自编译器本身，不是 clippy。`cargo build` 也会打印它。`cargo clippy` 把编译器的提醒和它自己的意见一起列出来，所以平时只跑 `cargo clippy` 一个就够。

为什么错：不是代码第 4 行写错了，是代码第 5 行漏了它。你算了 `total`，打印的时候忘了用。编译器不知道你想要什么。它只能提醒“有个东西造出来没用”。这种提醒常常指向一个真正的漏洞。

改法：把 `total` 用上。

```rust
// Rust —— ✅ total 用上了，警告也就没了
fn main() {
    let prices = [30, 45, 120];
    let total: u32 = prices.iter().sum();
    println!("total: {total}");
}
```

上面这段 Rust 代码做的事：最后一行打印 `total: 195`。`total` 用上了，再运行 `cargo run`，那段提醒没了。有时你确实想先造一个值、留着以后用。那就照建议说的，名字前加 `_`，写成 `_total`。提醒就不再来了。

三条合起来。名字是给读代码的人看的，编译器管不了，得你自己上心。`unwrap()` 用在外面的输入上，程序会崩溃。警告不理，漏洞就留到了运行的时候。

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

**关键要点**：状态由类型来装，函数只借用、不复制。一个本该用枚举的布尔值、`clone()`、一个按值传递的参数、一个提前的 `return`，四个习惯一次改掉。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用类型代替两个布尔参数</strong>（点击展开）</summary>

**挑战**：一个寄包裹的程序，本来用两个布尔值当函数的参数。调用时写 `ship("Wuhan", true, false)`，没人看得懂哪个是快递、哪个是保价。改成枚举以后，调用处读得出来：`ship("Wuhan", Speed::Express, Cover::Plain)`。有人改了一半，缺的定义留给你补。补完再加一种运输方式。

1. 打开一个终端。没有终端开着，照第 2 章的办法开一个。用文件资源管理器打开放项目的那个文件夹。在地址栏输入 `powershell`，按回车。看提示符的最后。它要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new ship` 创建项目，再 `cd ship` 进入它。下面的命令都在这个窗口里运行。
2. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
3. 在编辑器里点“文件 → 打开文件夹”，选 `ship`。再点开 `src` 里的 `main.rs`，把里面的内容全删掉，换成下面的骨架。两段合成一个文件，中间空一行。

```rust,ignore
enum Speed { Truck, Express }
/* (1) */        // 定义枚举 Cover（保不保价）：两个变体 Plain（不保价）、Insured（保价）
fn ship(city: &str, speed: Speed, cover: Cover) -> String {
    let how = match speed {        // how 是“怎么运”
        Speed::Truck => "by truck",
        Speed::Express => "by express",
    };
    match cover {
        Cover::Plain => format!("ship to {city} {how}"),
        /* (2) */        // 保价：句子开头一样，最后多接 ", insured"
    }
}
```

```rust,ignore
fn main() {
    println!("{}", ship("Wuhan", Speed::Express, Cover::Plain));
    /* (3) */        // 打印 ship to Xi'an by truck, insured
}
```

4. 先认识几样东西，一样一条：
   - `ship` 是“寄”，`city` 是“城市”，`cover` 是“保不保价”，`how` 是“怎么运”。保价是寄快递时多付一点钱，丢了照价赔。`Speed` 是“运输方式”，`Truck` 是“卡车”，`Express` 是“快递”。
   - `Speed::Express` 读作“`Speed` 里面的 `Express`”（`::` 读作“里面的”，第 2 章讲过）。
   - `format!` 和 `println!` 是一家的。它不打印，而是拼出一段文字交回来（第 3 章讲过）。
   - `/* (1) */` 是一条注释。`/*` 和 `*/` 中间夹着的 `(1)` 是这一处的编号。骨架里有三处这样的注释，就是留给你的三个空位。
5. 提示，分三处：
   - **(1)** 照着上一行 `Speed` 的样子写：`enum Cover { Plain, Insured }`。
   - **(2)** 照着上面 `Cover::Plain` 那一行写。开头换成 `Cover::Insured =>`。`format!` 里的句子最后多接 `, insured`。这一行的末尾有逗号，别漏。这一行自己写，写完对照参考答案。
   - **(3)** 照着上面那一行写。三个参数依次换成城市 `"Xi'an"`、卡车、保价。它们在代码里长什么样，回头看看题目开头那句话。写法只放在参考答案里。
6. 把三处 `/* (…) */` 整个删掉，连 `(1)` 这样的编号一起，把代码写在原来的地方。中文注释可以不打。然后运行 `cargo run`。填对的话，依次打印 `ship to Wuhan by express`、`ship to Xi'an by truck, insured`。
7. 再往前一步：给 `Speed` 加一个变体 `Boat`（船运）。先别动下面的 `match`，直接运行 `cargo run`。编译器报 `E0004`（第 6 章见过），说 `match` 漏了 `Speed::Boat` 这一种情况。它在告诉你该补哪儿。补上 `Speed::Boat => "by boat",`，再在 `main` 里加一行调用，打印 `ship to Chongqing by boat, insured`。

<details>
<summary>🔑 参考答案</summary>

第 7 步以前的样子：

```rust
enum Speed { Truck, Express }
enum Cover { Plain, Insured }
fn ship(city: &str, speed: Speed, cover: Cover) -> String {
    let how = match speed {
        Speed::Truck => "by truck",
        Speed::Express => "by express",
    };
    match cover {
        Cover::Plain => format!("ship to {city} {how}"),
        Cover::Insured => format!("ship to {city} {how}, insured"),
    }
}
```

(1) 那里填 `enum Cover { Plain, Insured }`。(2) 那里填 `Cover::Insured => format!("ship to {city} {how}, insured"),`。(3) 那里填 `println!("{}", ship("Xi'an", Speed::Truck, Cover::Insured));`。

第 7 步的改法：最上面那行 `enum Speed` 改成 `enum Speed { Truck, Express, Boat }`。`match speed` 里补一行 `Speed::Boat => "by boat",`。`main` 里加一行 `println!("{}", ship("Chongqing", Speed::Boat, Cover::Insured));`。三个打印依次是 `ship to Wuhan by express`、`ship to Xi'an by truck, insured`、`ship to Chongqing by boat, insured`。

**关键要点**：一个布尔参数只写着 `true` 或 `false`，读的人得去翻函数的定义才知道它问的是什么。一个枚举参数把答案写在名字里。第 7 步里编译器指给你的那一处，就是“先是对手，后来是帮手”：它替你记着每一种情况。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：修掉 clippy 的三条意见</strong>（点击展开）</summary>

**挑战**：下面的程序能编译、能运行，`cargo run` 打印 `3 welcome not allowed`。`cargo clippy` 却有三条意见。把它们全部改掉，打印结果要保持不变。

1. 打开一个终端。没有终端开着，照练习一第 1 步的办法开一个。看提示符的最后。它要是某个项目的名字，比如 `ship`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new fix` 创建项目，再 `cd fix` 进入它。输入法保持在英文。
2. 在编辑器里点“文件 → 打开文件夹”，选 `fix`。再点开 `src` 里的 `main.rs`，把里面的内容全删掉，换成下面这段。`verdict` 是“判定”，`ticket` 是“有没有票”。打印的 `welcome` 是“欢迎进来”，`not allowed` 是“不许进”。这段没有第一行注释，行号从 `fn verdict` 算起。

```rust
fn verdict(age: u8, ticket: bool) -> String {
    if age >= 13 {
        if ticket == true {
            return String::from("welcome");
        }
    }
    String::from("not allowed")
}
fn main() {
    let ages = vec![12, 15, 18];
    println!("{} {} {}", ages.len(), verdict(15, true), verdict(12, true));
}
```

3. 运行 `cargo run`，确认打印 `3 welcome not allowed`。再运行 `cargo clippy`。它列出三条意见，一条一个 `warning:`。先找每条的 `-->` 那一行，看它指着第几行，再读那一条的 `help:`。
4. 三条意见，各有一句开头的话。一条一句：
   - 第一条：``this `if` statement can be collapsed``。意思是“两个 `if` 可以合成一个”。
   - 第二条：`equality checks against true are unnecessary`。意思是“和 `true` 比较是多余的”。
   - 第三条：``useless use of `vec!` ``。意思是“这里用不着 `vec!`”。

clippy 的措辞随版本略有不同，`help:` 后面给的改法也可能不同。比如第三条，有的版本让你换成 `&[12, 15, 18]`，前面多一个 `&`。两种都能用，以你屏幕上的为准。第二条长这样：

```text
warning: equality checks against true are unnecessary
 --> src\main.rs:3:12
  |
3 |         if ticket == true {
  |            ^^^^^^^^^^^^^^ help: try: `ticket`
```

5. 提示，分三处：
   - **第一条**：两个条件用 `&&` 连起来，读作“而且”（本章开头讲过）。合成一句 `if age >= 13 && ticket == true {`。里面那对花括号去掉一层。先只改这一处。
   - **第二条**：改完第一条再运行 `cargo clippy`，第二条的意见还在，只是行号变了。`help:` 后面已经把改法写出来了：``try: `ticket` ``。照着它改。这一处自己写，写完对照参考答案。
   - **第三条**：`help:` 也把改法写出来了。`vec![12, 15, 18]` 换成 `[12, 15, 18]`。方括号直接写出来的是一个数组，长度固定（前面讲过）。这里只是数一数有几样，用不着 `vec!`。
6. 改完再运行 `cargo clippy`，一条警告也不该剩。再运行 `cargo run`，还是那句话。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 答案：三条意见都改掉了
fn verdict(age: u8, ticket: bool) -> String {
    if age >= 13 && ticket {
        return String::from("welcome");
    }
    String::from("not allowed")
}
fn main() {
    let ages = [12, 15, 18];
    println!("{} {} {}", ages.len(), verdict(15, true), verdict(12, true));
}
```

第一条照提示合成 `if age >= 13 && ticket == true {` 以后，第二条的意见还在，指着这一行的 `== true`。把 `ticket == true` 换成 `ticket`，才是参考答案第 3 行的样子。第三条改完，`ages` 从 `vec!` 造的列表换成了一个数组。`ages.len()` 对数组和列表都能用，所以不用动。

**关键要点**：clippy 的意见不是错误，可它指出的每一处都在说“你写的比你需要的多”。先看 `-->` 找到行，再看 `help:` 找改法。改完再跑一遍 `cargo clippy` 和 `cargo run`。前者确认一条警告也不剩，后者确认程序做的事没有变。

</details>
</details>

***
