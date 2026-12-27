## 枚举与模式匹配

> **你将学到什么：** 怎样定义一个变体里带着数据的 Rust `enum`（它对应 TypeScript 里的可辨识联合）；怎样用 `match` 和模式把这些数据取出来（`|`、`if` 守卫、范围、`_`、解构、`if let`、`let else`）；还有 `Option<T>` 怎样代替 `null` 和 `undefined`。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **枚举（enum）**：“多选一”的盒子：一个值只能是列出来的几种情况当中的一种。列出来的每一种情况叫一个**变体**（variant）。
> - **模式（pattern）和模式匹配（pattern matching）**：模式是一个用来比对的“形状”。模式匹配就是拿一个值去和几个模式从上往下挨个比，看它长成哪一种样子，再决定做什么。
> - **`match` 和分支（arm）**：`match` 是 Rust 的“分情况”语句，相当于 JavaScript 的 `switch`。里面每一行“模式 => 结果”叫一个分支。
> - **绑定（bind）**：模式对上的时候，把值里的某一块交给一个变量，后面就能用这个名字指代它。
> - **守卫（guard）**：写在模式后面的一个 `if` 条件。模式对上了还不够，条件也得成立，这个分支才被选中。
> - **范围（range）**：像 `4..=9` 这样“从几到几”的写法，可以当作模式用。
> - **`_`**：对得上任何值的模式，相当于 `switch` 的 `default`。
> - **解构（destructuring）**：把一个打包好的值（比如对象或结构体）拆开，把里面的几块分别交给几个变量。
> - **`if let` 和 `let else`**：`match` 的两种简写。`if let` 只在“是这一种情况”时运行一段代码；`let else` 在“不是这一种情况”时运行 `else` 块。这一章会讲。
> - **`Option<T>`**：一个盒子里可能有、也可能没有东西。有东西时写作 `Some(值)`，没有时写作 `None`。
> - **`null` / `undefined`**：JavaScript 里表示“这里没有值”的两个特殊值。
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。你可以给变量和函数标上类型，再由一个检查程序在运行之前帮你查有没有用错。
> - **可辨识联合（discriminated union）**：TypeScript 的一种写法：把几种字段不同的对象列成“多选一”，靠一个公共字段（比如 `kind`）看出是哪一种。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。

在 JavaScript 里，你会用一个字符串表示账号的状态，用一个带 `kind` 字段的对象表示形状，用 `null` 或 `undefined` 表示“没有值”——漏掉一种情况时，没有任何东西会提醒你。Rust 用同一个功能包办这三件事：**枚举**，一种把允许的值固定列出来的类型，列表里的每一项叫**变体**。这一章讲怎样定义枚举、怎样用 `match` 读它，以及 `Option<T>` 怎样代替 `null` 和 `undefined`。

> **💡 生活比喻**
> 游乐园的门票只有三种：成人票、学生票、儿童票。每一张票都恰好是其中的一种，不会又是成人票又是学生票；也没有人能自己手画一张票混进去，因为检票口只认印好的这三种。JavaScript 用字符串表示状态，就像在一张白纸上手写票的种类：想写什么写什么，拼错了也没人发现。Rust 的枚举像预先印好的票：票的种类固定地列在枚举里，写错一个名字，编译器根本不认。
>
> 对应到程序里：票的种类是变体；那张手写的白纸，是 JavaScript 里的字符串；印好的三种票，是枚举 `Status` 的三个变体；只认这三种票的检票口，是编译器。

### 简单枚举：一组固定的值

> **📖 名词解释**（这一节用到的 JavaScript 和 TypeScript 写法）
> - **JavaScript**：在浏览器和 Node（一个在电脑上直接运行 JavaScript 的程序）里运行的一种编程语言，这本书拿它来和 Rust 对比。
> - **对象（object）**：JavaScript 里把几个值打包在一起的东西，写起来像 `{ name: "Ada", status: "active" }`。里面的每一项叫一个字段（field）：前面是名字，后面是它的值。
> - **`const`**：用来声明变量，相当于 Rust 的 `let`。`const user = …` 的意思是“造一个叫 `user` 的变量”。
> - **字符串（string）**：一段文字，写在一对引号里，比如 `"active"`。
> - **字面量（literal）**：直接写在代码里的值本身，比如 `"active"` 或 `3`。
> - **`console.log(…)`**：把括号里的东西打印出来，相当于 Rust 的 `println!`。
> - **`===`**：JavaScript 的“严格相等”比较，两边一样得 `true`，不一样得 `false`。
> - **`return`**：函数用它把结果交出去，`return` 后面的代码不再运行。
> - **`type` 和联合类型（union type）**：TypeScript 用 `type 名字 = …` 给一类值起名。`"active" | "inactive" | "banned"` 里的 `|` 读作“或者”，意思是“只能是这三个字符串之一”。像这样由几个字面量组成的联合，叫字面量联合（literal union）。
> - **TypeScript 的函数**：`function label(status: Status): string { … }` 定义一个函数：收一个 `Status` 类型的参数，返回一个字符串（`string`）。
> - **`switch`、`case`、`default`**：`switch` 是 JavaScript 的“分情况”语句，相当于 Rust 的 `match`。它拿一个值从上到下和每个 `case` 后面的值比，相等就执行那一段；`default` 是“都不相等时走这里”的兜底分支，相当于 Rust 的 `_`。
> - **`never`**：TypeScript 里一种“不可能装任何值”的类型。

先看 JavaScript 的做法：用一个字符串当状态。

```js
// JavaScript —— 状态是一个字符串，什么字符串都行
const user = { name: "Ada", status: "active" };
user.status = "actve";                     // 拼错了：没有任何提醒
console.log(user.status === "active");     // false —— 哪里都不报错
```

上面这段 JavaScript 代码做的事：先造了一个对象 `user`，它有两个字段：`name` 是 `"Ada"`，`status`（状态）是 `"active"`（正常）。接着的 `user.status = "actve"` 把 `status` 改成了 `"actve"`——少了一个 `i`，拼错了，可 JavaScript 一点意见都没有，照收不误。（`const` 只保证 `user` 这个变量一直指着同一个对象，不保证对象里面的字段不变，所以这一行改得动。）最后一行比较 `user.status` 是不是还等于 `"active"`，打印出 `false`。从头到尾没有报错，错误就这样悄悄留在了程序里。

TypeScript 可以把允许的值列出来：

```ts
// TypeScript —— 联合类型只允许这三个字符串
type Status = "active" | "inactive" | "banned";

function label(status: Status): string {
  switch (status) {
    case "active": return "Account is active";
    case "inactive":
    case "banned": return "Account is closed";
    default: {
      const check: never = status;    // `never` 小技巧：上面漏掉了某个值，这里就报错
      return check;
    }
  }
}

// label("actve");                    // ❌ error TS2345: Argument of type '"actve"' is not assignable to parameter of type 'Status'（"actve" 这种值不能传给 Status 类型的参数）
```

上面这段 TypeScript 代码做的事：`type Status = …` 定义了一个类型 `Status`，一个 `Status` 只能是 `"active"`（正常）、`"inactive"`（不活跃）、`"banned"`（被封禁）这三个字符串中的一个。函数 `label` 收到一个状态，用 `switch` 分情况返回一句说明：`"active"` 返回“账号正常”；`case "inactive":` 后面什么都没写，程序直接往下掉到 `case "banned":`，所以另外两种都返回“账号已关闭”。技巧藏在最后的 `default` 分支里：`const check: never = status;` 声明了一个变量 `check`，把它的类型标成 `never`，然后把 `status` 赋给它。如果每种值前面都有 `case` 接住了，能走到 `default` 的 `status` 已经不可能是任何值，这一行就合法；可要是有人往类型里加了新状态，却忘了写 `case`，新状态就会一路走到这里，而它装不进 `never`——检查程序立刻报错。最后那行被注释掉的调用 `label("actve")` 也通不过：`"actve"` 不在允许的三个值里。

Rust 不需要任何技巧，它把“允许的值”直接做成了类型：

```rust
// Rust —— 枚举是一种类型，它把自己的允许值列出来，一行一个变体
#[derive(Debug, PartialEq)]
enum Status {
    Active,
    Inactive,
    Banned,
}

fn label(status: &Status) -> &'static str {   // &'static str：像 "Account is active" 这样的字符串字面量的类型
    match status {
        Status::Active => "Account is active",
        // ❌ 没有下面这个分支的话：error[E0004]: non-exhaustive patterns: `&Status::Inactive` and `&Status::Banned` not covered（模式没写全：Inactive 和 Banned 两种情况没人管）
        Status::Inactive | Status::Banned => "Account is closed",   // ✅ | ：这个变体，或者那个变体
    }
}

fn main() {
    // let status = Status::Actve;                // ❌ error[E0599]: no variant, associated function, or constant named `Actve` found for enum `Status`（枚举 Status 里没有叫 Actve 的东西）
    for status in [Status::Active, Status::Inactive, Status::Banned] {   // :: 的意思是“枚举里的某个变体”
        println!("{:?} -> {} ({})", status, label(&status), status == Status::Active);   // == 需要 PartialEq
        // Active -> Account is active (true), Inactive -> Account is closed (false), Banned -> Account is closed (false)
        // println!("{}", status);                       // ❌ error[E0277]: `Status` doesn't implement `std::fmt::Display`（Status 没有 Display，不能用 {} 打印）
    }
}
```

上面这段 Rust 代码做的事：`enum Status { … }` 定义了枚举 `Status`，它有三个变体：`Active`、`Inactive`、`Banned`。写法 `Status::Active` 的意思是“`Status` 枚举里的 `Active` 变体”。函数 `label` 用 `match` 分情况：值是 `Status::Active` 就返回 `"Account is active"`；`Status::Inactive | Status::Banned` 里的 `|` 读作“或者”，所以另外两种都返回 `"Account is closed"`。`main` 里用一个 `for` 循环把三个变体各试一遍，每轮打印三样东西：用 `{:?}` 打印出变体的名字、`label` 给的说明、以及“它是不是 `Status::Active`”。三行输出依次是 `Active -> Account is active (true)`、`Inactive -> Account is closed (false)`、`Banned -> Account is closed (false)`。被注释掉的两行是故意写错的：拼错变体的名字 `Status::Actve`，编译器报 `E0599`；用 `{}` 打印 `Status`，报 `E0277`，因为 `Status` 没有实现 `Display`（用 `{}` 打印需要它）。另有一条注释提前告诉你：要是删掉第二个分支，编译器会报 `E0004`。

Rust 的变体不是字符串，而是 `Status` 这种类型的一个值，所以 `Status` 根本没办法和字符串比较：`status == "inactive"` 是编译错误。`#[derive(Debug, PartialEq)]` 让编译器替你写好两段代码：`Debug` 让 `{:?}` 能打印出变体的名字（第 5 章讲过），`PartialEq` 提供 `==`。写这份清单还有第三种办法，回到 TypeScript 里，叫 `as const`（意思是“把对象里的每个值都看成写死的字面量，而不是随便一个字符串”）：写了 `const Statuses = { Active: "active", … } as const` 以后，`(typeof Statuses)[keyof typeof Statuses]` 这个写法（意思是“`Statuses` 这个对象里所有值的类型”）就成了同一个联合类型，而且你可以写 `Statuses.Active`，不用写那个字符串。

`match` 就是 Rust 的 `switch`。每一行“模式 => 值”叫一个**分支**，有三点和 `switch` 不一样：

- 只运行一个分支，所以没有 `break`，也不会“掉进”下一个情况里。
- 每个变体都要有一个分支，编译器会检查：去掉第二个分支，程序就编译不过（错误 `E0004`，*non-exhaustive patterns*，意思是“模式没写全”）。TypeScript 要靠 `default` 分支里的 `never` 小技巧才能得到同样的保证；在 Rust 里这是自带的。
- `_` 是 `match` 的 `default`：它对得上任何值，同时它也把“漏掉变体”的检查关掉了。

### 进阶：枚举就是一张“只能是这几种当中的一种”的清单

上一节的词很多：类型、变体、`match`、分支。这一节只说清楚两件事。枚举到底是什么。`match` 为什么非得把每种情况都写到。

先认一个词。本章开头把枚举叫“多选一”的盒子。那只是借用“盒子”这个词。从这一节起，“盒子”只指 `Option`。说到枚举，一律说“清单”。

> **📖 名词解释**（这一节的词）
> - **类型（type）**：一个值“是哪一种东西”的标记。第 3 章的 `i32`、`f64`、`bool` 都是类型。枚举是一种你自己造的类型。
> - **编译不过**：编译器查出了错，不肯把源代码做成程序。程序根本跑不起来。
> - **`E0004`**：一类错误的编号，意思是“`match` 没把每种情况都写到”。不用背，看到认得就行。

**枚举是什么。** 上一节定义的枚举 `Status`，挤到一行里写是这样：`enum Status { Active, Inactive, Banned }`。它的意思是：造一个类型，叫 `Status`。这种类型的值，只能是花括号里列的三个当中的一个。不是这三个当中的一个，不行。同时是两个，也不行。一个 `Status` 的值，永远恰好是三种之一。列出来的每一个，叫一个变体。

JavaScript 没有这张清单。它拿一个字符串当票，想写什么都行。上一节开头那个 `"actve"`，少了一个 `i`，谁也没发现。

**`match` 是对着清单一条一条问。** `match status { … }` 读作：“拿着 `status` 这个值，从上往下，和每个分支比一比。”第一个对得上的分支被选中，后面的不再看。为什么非得把每种情况都写到？看下面这个比喻。

> **💡 生活比喻**
> 还记得本章开头的游乐园吗？园里只卖三种票：成人票、学生票、儿童票，都是事先印好的。进门的地方修通道，一种票走一条通道。修了三条，三种游客各有各的路。要是只修了两条，拿第三种票的人走到跟前，就没路可走了。所以游客进门前，检票口要查两样。第一样：他手里的票，是不是印好的那三种之一。第二样：票有几种，通道就得有几条。有一样不对，就不放他进去。
>
> 对应到程序里：票的种类是变体。通道是 `match` 的分支，一条通道收一种变体。检票口是编译器。“不放进去”是编译不过。

JavaScript 的 `switch` 没有检票口。少写一个 `case`，程序照样跑。轮到那一种情况时，它悄悄交回一个“没有值”：

```js
// JavaScript —— switch 少写了一个 case：没人提醒，结果悄悄变成 undefined
function label(status) {
  switch (status) {
    case "active": return "Account is active";
    case "inactive": return "Account is closed";
  }
}
console.log(label("banned"));   // undefined —— 漏了 banned，可是一点声音都没有
```

上面这段 JavaScript 代码做的事：函数 `label`（说明）收一个状态。`"active"`（正常）交回“账号正常”。`"inactive"`（不活跃）交回“账号已关闭”。别的状态没有写 `case`，函数什么也没交回。所以 `label("banned")` 打印出 `undefined`。`undefined` 是 JavaScript 里“这里没有值”的意思。没有报错，没有提醒。

Rust 把同样的漏写写成这样。这段是写错的代码，看它错在哪就行。想亲眼看报错，照下面三步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 用编辑器打开 `hello` 项目里的 `src/main.rs`。它在 `hello` 文件夹里面的 `src` 文件夹里。把文件里的内容全删掉，换成下面这段。
3. 在 `hello` 文件夹里的终端运行 `cargo run`。

代码里的中文注释都可以不打。第一行注释自己占一行，不打的话，报错里的行号各减 1。

```rust,ignore
// Rust —— ❌ match 少了一个分支：Banned 这种情况没人管
enum Status { Active, Inactive, Banned }
fn label(status: &Status) -> &'static str {
    match status {
        Status::Active => "Account is active",
        Status::Inactive => "Account is closed",
    }
}
fn main() {
    println!("{}", label(&Status::Banned));
}
```

这段代码想做的事，和上面那段 JavaScript 一样。`&Status` 的意思是把一个 `Status` 借给函数看一看，不交出去。第 7 章细讲。编译器报的错，先看开头几行：

```text
error[E0004]: non-exhaustive patterns: `&Status::Banned` not covered
 --> src/main.rs:4:11
  |
4 |     match status {
  |           ^^^^^^ pattern `&Status::Banned` not covered
```

三样东西，先用大白话认一遍。下面的行号把第一行注释算进去。你没打那行注释的话，行号各减 1，直接找写出来的那一行代码就行。

- **结论**（第一行）：`E0004`，模式没写全。`non-exhaustive` 是“没写全”，`not covered` 是“没人管”。它还点了名：漏掉的是 `Banned`。名字前面有一个 `&`。它表示编译器是隔着引用在看这个值，第 7 章会讲，先不用管。
- **地点**（第二行）：第 4 行、第 11 个字符。数的时候，空格也算。第 4 行就是 `match status {` 那一行。
- **箭头**（最后两行）：出错的那一行代码被原样摘出来。箭头 `^^^^^^` 指着 `status`。意思是：拿这个值来比，有一种情况没接住。

看完报错，把 `src/main.rs` 换回原来那一行 `println!("Hello, world!");`，再往下读。怎样把一段报错从头读下来，本章后面“这一章常见的三个错误”一节会带你练。

为什么编译器查得出来？因为清单就写在 `enum Status { … }` 里。一共三种，它数得清。`match` 里只修了两条通道，收了两种，第三种没地方去。第 4 章说过，字符串的可能写法数不清，所以对字符串做 `match` 要用 `_` 收尾。枚举数得清，就不用写 `_`。让编译器替你数。

改法就在上一节那段代码里：第二个分支写的是 `Status::Inactive | Status::Banned`。`|` 读作“或者”。对应到比喻里，这是让两种票并排走同一条通道。三种票就都有地方去了。

两个提醒：

- 写了 `_` 分支，这项检查就关掉了。对应到比喻里，`_` 是一条什么票都收的通道。哪种票都能进去，检票口就不再数通道够不够了。
- 以后往清单里加第四种 `Deleted`（已删除），每一处没写 `_` 的 `match` 都会报 `E0004`。它一个个提醒你：通道还没修。第 6.1 章细讲这件事。

**回头再看那句话。** 本章开头有一句：“漏掉一种情况时，没有任何东西会提醒你。”这说的是 JavaScript。在 Rust 里，提醒你的是编译器。程序还没跑，它就把漏掉的那种点出名来。这就是枚举最大的好处。

### 带数据的变体

> **📖 名词解释**（这一节的新面孔）
> - **结构体（struct）**：Rust 里把几个值打包在一起的东西，相当于 JavaScript 的对象。第 5 章讲过。
> - **`f64`**：Rust 里带小数点的数（比如 `2.0`），和 JavaScript 的 `number` 是同一种。
> - **圆周率 π 和乘方**：JavaScript 里圆周率写作 `Math.PI`，Rust 里写作 `std::f64::consts::PI`。`**` 是 JavaScript 的乘方运算符，`radius ** 2` 就是半径的平方。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西，用 `&` 表示。`&Shape` 读作“一个指向 `Shape` 的引用”。第 7 章细讲。

光是名字的清单，联合类型就够用了。TypeScript 里更进一步的做法叫**可辨识联合**：几种字段不同的对象，靠一个字段（比如 `kind`）来区分。

```ts
// TypeScript —— 可辨识联合：靠 `kind` 字段区分是哪一种形状
type Shape =
  | { kind: "circle"; radius: number }
  | { kind: "rect"; width: number; height: number };

function area(shape: Shape): number {
  switch (shape.kind) {
    case "circle": return Math.PI * shape.radius ** 2;
    case "rect": return shape.width * shape.height;
  }
}
```

上面这段 TypeScript 代码做的事：类型 `Shape`（形状）是两种对象“二选一”：一种 `kind` 是 `"circle"`（圆），带一个 `radius`（半径）；另一种 `kind` 是 `"rect"`（长方形），带 `width`（宽）和 `height`（高）。函数 `area`（面积）先看 `shape.kind` 是哪一种：是圆，就用圆周率乘半径的平方；是长方形，就用宽乘高。这个 `switch` 里没有写 `default`：`kind` 只可能是这两个值之一，两个 `case` 已经把情况列全了。

Rust 把同样的东西写成一个枚举，每个变体带着自己的数据：

```rust
// Rust —— 每个变体带着自己的数据
enum Shape {
    Circle(f64),                          // 一个没有名字的字段：半径
    Rect { width: f64, height: f64 },     // 有名字的字段，像结构体一样
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
    }
}

fn main() {
    let shapes = [Shape::Circle(2.0), Shape::Rect { width: 3.0, height: 4.0 }];
    for shape in &shapes {
        println!("{:.2}", area(shape));   // 12.57，然后是 12.00
    }
}
```

上面这段 Rust 代码做的事：枚举 `Shape` 也有两种情况。`Circle(f64)` 是一个“带参数”的变体：造一个圆的时候，把半径直接写在括号里，比如 `Shape::Circle(2.0)`。`Rect { width: f64, height: f64 }` 的写法像一个小结构体：造长方形的时候写出字段名，比如 `Shape::Rect { width: 3.0, height: 4.0 }`。函数 `area` 用 `match` 分情况：是圆，`Shape::Circle(radius)` 把括号里的那个数交给变量 `radius`；是长方形，`Shape::Rect { width, height }` 把两个字段分别交给 `width` 和 `height`。`main` 造了一个圆（半径 2）和一个长方形（宽 3 高 4），各打印一次面积，保留两位小数：先打印 `12.57`，再打印 `12.00`。

`Shape` 仍然是一种类型，但每个变体恰好存着这种形状需要的数据。造一个值的办法是：点名一个变体，再把它的数据交给它。`Shape::Circle(2.0)` 看起来像一次函数调用，`Shape::Rect { width: 3.0, height: 4.0 }` 看起来像一个结构体实例。`match shape` 拿这个值从上到下和每个分支的**模式**比对，运行第一个对得上的分支。`Shape::Circle(radius)` 只对得上 `Circle`，并且把里面的那个数绑定给 `radius`——因为 `shape` 是一个 `&Shape`，交出来的其实是一个引用，类型是 `&f64`——所以 `=>` 后面的代码可以用它。`&Shape` 的意思是把形状“借”给 `area` 看一看，而不是把形状整个交出去；第 7 章解释引用。一个变体可以不带数据（`Status::Active`），可以带没有名字的数据（`Circle(f64)`），也可以带一堆有名字的字段（`Rect { … }`），同一个枚举里三种混着用也行。

### 进阶：把规矩装在枚举自己身上：给枚举写方法

上一节的 `area` 是一个独立的函数。“独立”是说它没写在任何 `impl` 块里。用它的时候，要把算面积的那个形状直接交给它。上一节 `main` 里的 `area(shape)`，就是把形状 `shape` 交给它。可真正写项目的时候，一个订单有它的状态。每种状态下各有一堆规矩：这是什么意思，下一步是什么。这些规矩该放在哪？先看 JavaScript 怎么做。

```js
// JavaScript —— 状态是一个字符串；“这是什么意思”散落在函数的一串 if 里
const order = { id: 7, status: "pending" };
function describe(order) {
  if (order.status === "pending") return "waiting for payment";
  if (order.status === "paid") return "paid, not shipped yet";
  if (order.status === "shipped") return "on its way";
  return "unknown status";
}
console.log(describe(order));       // waiting for payment
order.status = "payed";             // 拼错了：没有任何提醒
console.log(describe(order));       // unknown status —— 拼错以后，悄悄落到了“不认识”
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去，不打注释各减 1。

- 第 2 行造了一个对象 `order`（订单）。它有两个字段：`id`（编号）是 7，`status`（状态）是 `"pending"`（等待付款）。
- 第 3 行到第 8 行是函数 `describe`（描述）。它用一串 `if` 逐个比较 `order.status`。`===` 是 JavaScript 的比较写法，相当于 Rust 的 `==`。
- 等于 `"pending"`，交回“等待付款”。等于 `"paid"`（已付款），交回“已付款，还没发货”。等于 `"shipped"`（已发货），交回“在路上”。都不是，交回“不认识的状态”。
- 第 9 行的 `console.log(describe(order))` 打印 `waiting for payment`。
- 第 10 行把状态改成 `"payed"`。本该写 `"paid"`，结果拼成了另一个词。JavaScript 照收不误。
- 第 11 行的第二个 `console.log` 再打印。`describe` 认不出 `"payed"`，落到了最后那句“不认识的状态”。

Rust 的做法不一样。状态是一个枚举，和它有关的规矩写成枚举自己的方法。第 4 章说过，方法像装在电器上的按钮。按钮装在哪台电器上，按下去动的就是那台电器。枚举也一样能装按钮。先看 `describe` 这个按钮：

```rust
// Rust —— 状态是一个枚举；“这是什么意思”写成它自己的方法
#[derive(Debug)]
enum OrderStatus { Pending, Paid, Shipped }
impl OrderStatus {
    fn describe(&self) -> &'static str {
        match self {
            Self::Pending => "waiting for payment",
            Self::Paid => "paid, not shipped yet",
            Self::Shipped => "on its way",
        }
    }
}
```

上面这段 Rust 代码做的事，逐行看。这一段只是定义，还不能运行。下面第二段才带 `main`。行号同样把第一行注释算进去。

- 第 2 行、第 3 行定义枚举 `OrderStatus`。前面的 `#[derive(Debug)]` 让它能用 `{:?}` 打印，本章开头讲过。三个变体写在花括号里，用逗号隔开。一个变体写一行也行，都写在一行也行，意思一样。
- 第 4 行到第 12 行是 `impl` 块。给 `OrderStatus` 写的方法，都放在这里。第 4 章给结构体写过 `impl` 块。
- 第 5 行声明方法 `describe`。括号里的 `&self` 说“我只是读一读点号前面那个值”。`-> &'static str` 说它交回一段直接写在代码里的文字。
- 第 6 行的 `match self`：`self` 就是点号前面那个状态。拿它和下面三个分支比。
- 第 7 行到第 9 行，一个分支收一种变体。`Self::Pending` 就是 `OrderStatus::Pending`。`Self` 是“这个类型自己”的简写，第 5 章讲过。`::` 读作“里面的”。
- 第 10 行到第 12 行是三个收尾的花括号。先关 `match`，再关方法，最后关 `impl` 块。

再看一个方法 `advance`（往前走一步）。这一段带着 `main`。想亲手试，先把输入法切到英文。然后把它换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`：

```rust
// Rust —— “下一步是哪种状态”也是它自己的方法；main 一步一步往前走
#[derive(Debug)]
enum OrderStatus { Pending, Paid, Shipped }
impl OrderStatus {
    fn advance(&self) -> Self {
        match self { Self::Pending => Self::Paid, Self::Paid => Self::Shipped, Self::Shipped => Self::Shipped }
    }
}
fn main() {
    let mut status = OrderStatus::Pending;
    for _ in 0..4 { println!("{:?}", status); status = status.advance(); }
}
```

运行以后打印四行：`Pending`、`Paid`、`Shipped`、`Shipped`。上面这段 Rust 代码做的事，逐行看：

- 第 3 行又是那个枚举。每个代码框要能单独运行，所以再写一遍。第 5 行声明方法 `advance`。返回类型写的是 `Self`，意思是“交回的也是一个 `OrderStatus`”。
- 第 6 行是一整句 `match`，三个分支挤在一行里，用逗号隔开。一个分支写一行也行，意思一样。这里为了放进一个代码框，才挤成一行。读法：等待付款的下一步是已付款。已付款的下一步是已发货。已发货就不再变了。
- 第 10 行的 `let mut status = OrderStatus::Pending;` 从 `Pending` 出发。`status` 前面加了 `mut`，因为待会儿要把它换成下一步。
- 第 11 行是一句 `for` 循环，重复 4 次。`for _ in 0..4` 里的 `_` 是“用不到现在是第几次”，第 4 章讲过。花括号里做两件事：先打印现在的状态，再换成下一步。`status.advance()` 是问 `status`：“你的下一步是什么？”它交回一个新的 `OrderStatus`。`status = …` 把这个新值接住。

试完把它换回去：`main` 里只留原来那一行 `println!("Hello, world!");`。

对照一下。JavaScript 那段把状态当文字，规矩散在各处。拼错的 `"payed"` 没人管，订单悄悄变成“不认识”。Rust 这段，两个方法只认三个变体。`Self::Payed` 这种拼错的名字，你写得出来，可编译器不认。它会报 `E0599`。以后加一个新变体，比如 `Cancelled`（已取消），每个 `match` 都会报 `E0004`。它提醒你：新状态的规矩还没写。怎样读这条报错，本章后面“这一章常见的三个错误”的错误一会带你亲眼看。JavaScript 那一串 `if`，不会提醒任何人。

***

## 模式匹配

> **💡 生活比喻**
> 第 4 章把 `match` 比作一台分拣机。这里再看清一点它每个格子上的标签：有的标签写的是一个确切的号数（`0`），有的写着“1、2、3 号都收”（`1 | 2 | 3`），有的在标签旁边还贴了一张便条：“只收负数”（守卫 `if n < 0`），有的写着“4 到 9 号”（`4..=9`）。包裹从传送带上下来，挨个格子比对：标签对上了、便条上的条件也成立，包裹就被收进这个格子，后面的格子看都不看。最后一个格子没贴别的标签，只写着“其他全部放这儿”（`_`）。
>
> 对应到程序里：包裹是 `match` 后面那个值；格子上的标签是模式；便条是守卫；格子的排列顺序就是分支的书写顺序——从上到下，第一个对上的说了算。

### 值、范围和守卫

> **📖 名词解释**（这一节的新面孔）
> - **`i32`**：Rust 里最常用的一种整数类型，能装正数、负数和 0。第 3 章讲过。
> - **`&'static str`**：像 `"zero"` 这样直接写在代码里的字符串的类型。

JavaScript 的 `switch` 只会比较“相等不相等”。想按范围或者别的条件来分，只能另外写 `if`：

```js
// JavaScript —— switch 只会比“相等不相等”；范围和别的条件得靠 if
function category(n) {
  switch (n) {
    case 0: return "zero";
    case 1:
    case 2:
    case 3: return "small";
    default:
      if (n < 0) return "negative";
      return "many";
  }
}
console.log(category(2), category(-1), category(40));   // small negative many
```

上面这段 JavaScript 代码做的事：函数 `category`（类别）给一个数归类。`switch (n)` 拿 `n` 和每个 `case` 后面的数比：等于 `0`，返回 `"zero"`（零）；`case 1:` 和 `case 2:` 后面什么都没写，程序直接往下掉，所以 1、2、3 都返回 `"small"`（小）；剩下的走 `default`，里面再用一个普通的 `if` 判断：小于 0 返回 `"negative"`（负数），否则返回 `"many"`（多）。最后一行把三次调用的结果打印出来，中间用空格隔开：`small negative many`。

Rust 的 `match` 里，一个模式能表达的比“等于某个值”多得多：

```rust
// Rust —— 一个模式可以是一个值、几个值、一个范围，或者“什么都行”
fn category(n: i32) -> &'static str {
    match n {
        0 => "zero",                  // 一个字面量
        1 | 2 | 3 => "small",         // | ：这些值当中的任何一个
        n if n < 0 => "negative",     // 守卫：一个模式，再加一个条件
        4..=9 => "a few",             // 一个范围：从 4 到 9，包含 9
        _ => "many",                  // _ ：其他所有情况
    }
}

fn main() {
    for n in [2, -1, 7, 40] {
        println!("{} is {}", n, category(n));   // 2 is small, -1 is negative, 7 is a few, 40 is many
    }
}
```

上面这段 Rust 代码做的事：`category` 用一个 `match` 就写完了 JavaScript 那段要 `switch` 加 `if` 才能写完的事。五个分支从上到下挨个试：`n` 是 `0`，返回 `"zero"`；是 `1`、`2`、`3` 当中的一个（`1 | 2 | 3`），返回 `"small"`；`n if n < 0` 是一个带着条件的模式，负数返回 `"negative"`；`4..=9` 是一个范围，4 到 9 之间的数返回 `"a few"`（几个）；最后的 `_` 对得上剩下的所有数，返回 `"many"`。`main` 拿 2、-1、7、40 各试一次，依次打印 `2 is small`、`-1 is negative`、`7 is a few`、`40 is many`。

分支是从上到下挨个试的；第一个模式对得上、而且**守卫**（模式后面那个 `if`）也为真的分支被选中。在 `n if n < 0` 里，模式其实只是一个名字 `n`：它对得上任何值，并把这个值绑定给 `n`，这个分支只有在条件成立时才运行。`i32` 的值多得列不完，所以那里需要 `_`；换成枚举，把 `_` 去掉，编译器照样会检查清单。

### 模式里的结构体和元组

> **📖 名词解释**（这一节的新面孔）
> - **模板字符串（template literal）**：JavaScript 里用一对反引号包起来的字符串，`${…}` 里面可以放变量，运行时换成它的值。相当于 Rust 的 `format!`。
> - **`&&`**：读作“并且”，两边都为真时结果才是真。
> - **元组（tuple）**：把几个值按顺序打包成一组，比如 `(5, 5)`。第 5 章讲过。
> - **`format!`**：按你给的样式把几个值拼成一个新的 `String`，`{x}` 的位置会换成变量 `x` 的值。

在 JavaScript 里，把对象拆开（解构）和做条件判断是两步：

```js
// JavaScript —— 解构把对象里的值取出来；条件判断靠普通的 if
function describe(point) {
  const { x, y } = point;
  if (x === 0 && y === 0) return "at the origin";
  if (x === 0) return `on the y axis at ${y}`;
  return `at (${x}, ${y})`;
}
console.log(describe({ x: 0, y: 5 }));   // on the y axis at 5
```

上面这段 JavaScript 代码做的事：函数 `describe`（描述）收到一个点 `point`，它有 `x` 和 `y` 两个坐标。`const { x, y } = point;` 是解构：把 `point` 拆开，把它的 `x` 字段交给变量 `x`，把 `y` 字段交给变量 `y`。接下来是两个 `if`：两个坐标都是 0，说明这个点在原点，返回 `"at the origin"`；只有 `x` 是 0，说明它在 y 轴上，用模板字符串返回一句带着 `y` 坐标的话；其余情况返回一句带着两个坐标的话。最后一行把 `{ x: 0, y: 5 }` 这个点交进去，打印 `on the y axis at 5`。

Rust 用一个模式，一步就做完这两件事：

```rust
// Rust —— 一个模式能把结构体或元组拆开：有的部分用来比对，有的部分绑定成变量
struct Point {
    x: i32,
    y: i32,
}

fn describe(point: &Point) -> String {
    match point {
        Point { x: 0, y: 0 } => String::from("at the origin"),   // 两个字段都必须是 0
        Point { x: 0, y } => format!("on the y axis at {y}"),    // x 必须是 0；y 被绑定成变量
        Point { x, y } => format!("at ({x}, {y})"),              // 两个字段都被绑定成变量
    }
}

fn main() {
    for point in [Point { x: 0, y: 0 }, Point { x: 0, y: 5 }, Point { x: 3, y: 4 }] {
        println!("{}", describe(&point));   // at the origin, on the y axis at 5, at (3, 4)
    }
    let kind = match (5, 5) {               // 一个元组模式：每个位置一个模式
        (_, 0) => "on the x axis",
        (x, y) if x == y => "on the diagonal",
        _ => "somewhere else",
    };
    println!("{kind}");                     // on the diagonal
}
```

上面这段 Rust 代码做的事：`struct Point { x: i32, y: i32 }` 是一个结构体，有两个整数字段。函数 `describe` 用 `match` 一次做完 JavaScript 那段里解构和 `if` 两步：`Point { x: 0, y: 0 }` 要求 `x` 和 `y` 都是 `0`；`Point { x: 0, y }` 要求 `x` 是 `0`，同时把 `y` 字段交给变量 `y`；`Point { x, y }` 对得上剩下的所有点，把两个字段都交出去。`main` 造了三个点，依次打印 `at the origin`（在原点）、`on the y axis at 5`（在 y 轴上，y 是 5）、`at (3, 4)`。最后 `match (5, 5)` 是对一个元组做匹配：`(_, 0)` 要求第二个数是 `0`，`_` 表示“第一个数我不管”；`(x, y) if x == y` 是一个带着守卫的模式，两个数相等时返回 `"on the diagonal"`（在对角线上）；`(5, 5)` 的两个数相等，所以打印 `on the diagonal`。

`Point { x: 0, y }` 读作：一个 `Point`，它的 `x` 是 `0`，`y` 字段则绑定到变量 `y`。JavaScript 版本需要两步，先解构再 `if`；一个模式一步就做完了这两件事。像 `(_, 0)` 这样的元组模式，是对每个位置各用一个模式。

### 进阶（选读）：同一个变体，可以写好几个分支

读不懂可以先跳过，不影响后面的章节。

“值、范围和守卫”那一节里，一个分支收一个值或者几个值。可同样是“文件消息”，空文件、大文件、普通文件要说的话不一样。这一节看：一个变体怎样占好几个分支。回到本章那一台分拣机。同一个变体可以占好几个格子。排在前面的格子，标签写得细，只收一小类。越往后越粗，最后一个格子接住剩下的全部。有的格子旁边还贴着便条，便条就是守卫。

先看 JavaScript 怎样描述聊天软件里的一条消息：

```js
// JavaScript —— 先看 kind 是哪一种，再用 if 检查里面的数据；条件越具体的越要写在前面
function describe(message) {
  if (message.kind === "text") {
    if (message.body.length === 0) return "an empty text";
    return `a text of ${message.body.length} characters`;
  }
  if (message.size === 0) return `${message.name}: an empty file`;
  if (message.size > 1000000) return `${message.name}: a big file`;
  return `${message.name}: ${message.size} bytes`;
}
const message = { kind: "file", name: "notes.txt", size: 0 };
console.log(describe(message));     // notes.txt: an empty file
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去，不打注释各减 1。第 2 行到第 10 行是函数 `describe`（描述）。它收到一条消息 `message`。先看 `kind`（种类）是不是 `"text"`（文字）。是的话，正文 `body` 是空的，就交回“一条空文字”。不然就用模板字符串交回正文有几个字符。能走到第 7 行的，一定是文件消息。大小 `size` 是 0，交回“空文件”。大小超过 1000000，交回“大文件”。其余的，交回文件名 `name` 和大小。这些 `if` 从上往下判断。所以“空文件”“大文件”两条，必须写在最后那句兜底的前面。

最后两行造了一条文件消息：`kind` 是文件，文件名 `name` 是 `notes.txt`，大小 `size` 是 0。把它交给 `describe`，打印 `notes.txt: an empty file`。

Rust 用一个 `match` 做完：

```rust
// Rust —— 同一个变体可以占好几个分支：条件具体的排在前面
enum Message { Text(String), File { name: String, size: u64 } }
fn describe(message: &Message) -> String {
    match message {
        Message::Text(body) if body.is_empty() => String::from("an empty text"),
        Message::Text(body) => format!("a text of {} characters", body.len()),
        Message::File { name, size: 0 } => format!("{name}: an empty file"),
        Message::File { name, size } if *size > 1_000_000 => format!("{name}: a big file"),
        Message::File { name, size } => format!("{name}: {size} bytes"),
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号同样把第一行注释算进去。这一段只是定义，还不能运行。下面第二段是 `main`。

- 第 2 行定义枚举 `Message`（消息）。`Text(String)` 是文字消息，装着正文。`File { name, size }` 是文件消息，装着文件名和大小。`u64` 是一种整数，只装 0 和正数。文件大小不会是负数，所以用它。
- 第 3 行的 `describe` 收一个 `&Message`：借一条消息来看，不交出去。
- 第 4 行到第 10 行，`match` 有五个分支，变体却只有两个。下面一行一条说。
- 第 5 行：`Message::Text(body)` 先把正文交给变量 `body`。这就是绑定。`if body.is_empty()` 是守卫：正文是空的，才走这一支。`is_empty()` 回答“它是不是空的”。
- 第 6 行：没有守卫。其余的文字消息都走这里。`body.len()` 是正文的长度。它和第 5 行都写了 `Message::Text(body)`。这不是把 `body` 定义了两遍。每个分支里的 `body` 各管各的，出了这一分支就没有了。
- 第 7 行：模式里不只能写变量名，还能写一个具体的值。`size: 0` 的意思是“`size` 必须是 0”。`name` 照常交给变量 `name`。
- 第 8 行：先把 `name` 和 `size` 交出来，再用守卫筛出大文件。`1_000_000` 就是 1000000。下划线只是让人好读，第 3 章讲过。
- 第 9 行：没有任何条件，接住剩下的文件消息。

第 8 行的守卫写的是 `*size`，第 7 行的模式里却直接写 `size: 0`。这不是写错了。原因有两条：

- **模式里不用 `*`。** 模式是编译器拿去和值比对的。它自己去比 `size` 是不是 0，用不着先把数取出来。
- **守卫里要 `*`。** 守卫是一句普通的式子，要拿到数才能比大小。`describe` 是借着 `message` 来看的。所以模式交出来的 `size` 不是数本身，只是一个引用。它和第 5 章 `*count` 里的 `count` 是同一种东西。前面加 `*`，才是它背后的那个数。

漏了 `*`，编译器报 `E0308`，还会提示你把 `*` 补上。

想亲手试，先把输入法切到英文。然后把下面这段 `main` 接在上面那段后面。两段一起换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行 `cargo run`：

```rust,ignore
// Rust —— main：造五条消息，一条一条借给 describe
fn main() {
    let messages = [
        Message::Text(String::from("hi")),
        Message::Text(String::new()),
        Message::File { name: String::from("notes.txt"), size: 0 },
        Message::File { name: String::from("movie.mp4"), size: 7_000_000 },
        Message::File { name: String::from("photo.jpg"), size: 240_000 },
    ];
    for message in &messages { println!("{}", describe(message)); }
}
```

上面这段 Rust 代码做的事：下面说的行号按这一段自己数，第一行注释算第 1 行。第 3 行到第 9 行造了五条消息，放进数组 `messages`。`String::new()` 造出一个空的 `String`。第 10 行是一句 `for` 循环，把它们一条一条借给 `describe`。打印五行：`a text of 2 characters`、`an empty text`、`notes.txt: an empty file`、`movie.mp4: a big file`、`photo.jpg: 240000 bytes`。第三行和上面 JavaScript 那段打印的一样。

试完把它换回去：`main` 里只留原来那一行 `println!("Hello, world!");`。

三件事值得记住：

- 分支从上往下试，所以带条件的分支要写在兜底分支的前面。把第一段里第 9 行挪到第 7 行前面，后面两支就永远轮不到。编译器会给出一个“不可达的模式”（unreachable pattern）的警告。警告只是提醒，程序照样能编译、能运行。报错不一样：不改就运行不了。
- 守卫要跟在一个模式后面，不能自己单独成一个分支。先得有模式把 `size` 交出来，守卫里才有 `size` 可比。
- JavaScript 那段开头得先看 `kind` 是不是 `"text"`。Rust 这段不用。`Message::Text(…)` 这个模式本身，只对得上文字消息。

***

## Option：代替 null 和 undefined

> **📖 名词解释**（这一节的新面孔）
> - **`HashMap`**：Rust 的“字典”：给一个键（key），查出对应的值。第 5 章讲过。
> - **`NaN`**：JavaScript 里“不是一个数”（Not a Number）的特殊值，比如 `undefined + 1` 的结果。
> - **`toFixed(2)`**：JavaScript 里把一个数字整理成保留两位小数的字符串的方法。
> - **`TypeError`**：JavaScript 在运行时发现“类型对不上”时抛出的错误，比如想从 `undefined` 里读东西。程序会当场停下。
> - **可选链（optional chaining）`?.`**：写在 `.` 前面的问号，意思是“如果前面是 `null` 或 `undefined`，就别往下读了，整个式子直接得到 `undefined`”。
> - **`??`**：JavaScript 的“左边没有就用右边”运算符，只认 `null` 和 `undefined` 这两种“没有”。
> - **`for…of` 和 `continue`**：`for (const name of […])` 把数组里的元素一个一个拿出来，每拿一个就跑一圈花括号里的代码；`continue` 的意思是“这一圈到此为止，直接去下一圈”。
> - **崩溃（panic）**：程序运行到某一行时自己停下来，报告“出事了”，后面的代码都不再执行。
> - **标准库**：Rust 自带的那一批工具，`Option` 和 `HashMap` 都在里面。

在 JavaScript 里，任何变量都可能是 `null` 或 `undefined`，你要等到那一行运行的时候才发现。在 Rust 里，“没有值”是类型的一部分：枚举 `Option<T>` 有两个变体，`Some(value)` 和 `None`。`Option<T>` 里的 `T` 是一个占位符：写 `Option<i32>`，意思就是“可能有、也可能没有一个 `i32` 整数”。

> **💡 生活比喻**
> 两种盒子。JavaScript 的盒子从外面看不出里面有没有东西：你想用里面的东西，就只能直接伸手去拿；盒子恰好是空的，手就扑了个空，程序在这一行报错停下。Rust 的盒子外面贴着标签：一种写着“一定有东西”，另一种写着“可能有，也可能没有”（这就是 `Option`）。碰到贴着后一种标签的盒子，规矩是先打开看一眼：有东西（`Some`）就拿出来用，是空的（`None`）就做你事先想好的另一件事。不打开看，谁也不许直接伸手。
>
> 对应到程序里：盒子是值；标签是类型（`Option<i32>` 的意思是“可能有、也可能有一个 `i32` 整数”）；“打开看一眼”就是 `match`、`if let`、`unwrap_or` 这些处理 `None` 的写法；“不打开看，不许伸手”是由编译器执行的规矩。

先看 JavaScript 里“没有值”是什么样子：

```js
// JavaScript —— “没有值”就是 null 或 undefined：没人逼你检查，?. 会跳过，?? 给一个默认值
const stock = { apple: 3 };
const milk = stock.milk;              // undefined：没有这个键
console.log(milk + 1);                // NaN
// console.log(milk.toFixed(2));      // ❌ TypeError: Cannot read properties of undefined (reading 'toFixed')（想从 undefined 里读 toFixed，程序当场报错）
console.log(milk?.toFixed(2));        // undefined —— 调用被跳过了
console.log(milk ?? 0);               // 0 —— 给 null 和 undefined 准备的默认值
for (const name of ["apple", "milk", "bread"]) {
  const cost = stock[name];
  if (cost === undefined) continue;   // 提前结束这一圈循环
  console.log(`${name} costs ${cost}`);   // apple costs 3
}
```

上面这段 JavaScript 代码做的事：`stock`（库存）是一个对象，只有一个字段 `apple`，值是 `3`。`stock.milk` 想读它的 `milk` 字段，可根本没有这个字段，JavaScript 不报错，而是给出 `undefined`（这里没有值）。接下来几行展示了后果和两种补救：`milk + 1` 得到 `NaN`（“不是一个数”），错误就这样悄悄传了下去；被注释掉的那行想对 `milk` 调用 `toFixed(2)`，可 `undefined` 里没有这个方法，程序当场抛出 `TypeError`；写成 `milk?.toFixed(2)`，可选链 `?.` 发现前面是 `undefined`，整个调用被跳过，结果是 `undefined`；`milk ?? 0` 则把“没有值”换成默认值 `0`。最后的循环把 `"apple"`、`"milk"`、`"bread"` 三个名字各试一遍：用 `stock[name]` 按名字查价格，查不到（`cost === undefined`）就 `continue` 跳过这一圈，所以只打印出一行 `apple costs 3`。

Rust 把“没有值”做进了类型里，于是编译器逼你处理它：

```rust
// Rust —— “没有值”是类型的一部分：Option<T> 要么是 Some(value)，要么是 None
use std::collections::HashMap;

fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert(String::from("apple"), 3);
    stock.insert(String::from("bread"), 2);
    let milk = stock.get("milk").copied();      // None —— get() 什么也没找到（copied() 下面解释）
    let bread = stock.get("bread").copied();    // Some(2)
    // let sum = bread + 1;                     // ❌ error[E0369]: cannot add `{integer}` to `Option<i32>`（Option<i32> 不能和一个整数相加）
    println!("{:?} {:?}", bread.map(|p| p * 2), milk.map(|p| p * 2));   // Some(4) None —— map 改变 Some 里面的值
    println!("{} {}", milk.unwrap_or(0), milk.unwrap_or_default());    // 0 0 —— 一个是你选的默认值，一个是这种类型自己的默认值
    match milk {
        Some(price) => println!("milk costs {price}"),
        None => println!("there is no milk"),                           // 真正运行的是这一行
    }
    if let Some(price) = bread {
        println!("bread costs {price}");        // bread costs 2 —— 不需要 else 分支
    }
    for name in ["apple", "milk", "bread"] {
        let Some(price) = stock.get(name).copied() else {
            continue;                           // 模式对不上时运行
        };
        println!("{name} costs {price}");       // apple costs 3, bread costs 2
    }
}
```

上面这段 Rust 代码做的事：`stock` 是一个 `HashMap`，先放进两件商品：苹果 3，面包 2。`stock.get("milk")` 查牛奶，查不到，结果是 `None`；`stock.get("bread")` 查面包，结果是 `Some(2)`。接下来是处理 `Option` 的几种办法。`bread.map(|p| p * 2)`：`map` 只在盒子不空的时候，才运行你传给它的那个小函数，把面包的价格翻倍，得到 `Some(4)`；`milk` 是空的，`map` 什么都不做，还是 `None`。`milk.unwrap_or(0)` 在盒子是空的时候改用你给的 `0`；`unwrap_or_default()` 改用这种类型自己的默认值，整数 `i32` 的默认值也是 `0`，所以打印 `0 0`。接着用 `match` 处理牛奶的两种可能，牛奶是 `None`，所以打印 `there is no milk`。`if let Some(price) = bread` 是 `match` 的简写：只在是 `Some` 的时候运行花括号里的代码，于是打印 `bread costs 2`。最后的循环和 JavaScript 那段做同一件事，用的是 `let … else`：`stock.get(name).copied()` 如果是 `Some(price)`，就把价格交给 `price`，接着往下走；如果是 `None`，就跑进 `else` 块，`continue` 跳过这一圈。所以只打印 `apple costs 3` 和 `bread costs 2`。

`Option<i32>` 是一个枚举，和上面的枚举是一类东西；标准库对它的定义是 `enum Option<T> { None, Some(T) }`。编译器不许你把 `Option<i32>` 当成 `i32` 来用，所以你必须把数取出来——这也就意味着，你得说清楚“没有数的时候怎么办”。TypeScript 可以把“可能没有”标成 `number | undefined`；打开严格模式（strict mode，一组更严格的检查）以后，在你检查过之前，它也不肯把这种值当数字用。在 Rust 里这不是一个开关：根本没有 `null`。

`map` 对应 `?.`，`unwrap_or` 对应 `??`；表里列了其余的。`map` 里的 `|p| p * 2` 是一个闭包（closure）——一个没有名字的小函数，相当于 JavaScript 的箭头函数 `(p) => p * 2`（第 12 章讲）。JavaScript 的默认参数（调用函数时没给这个参数，就用写好的默认值）到了 Rust 里变成一个 `Option` 参数：`fn greet(name: Option<&str>)`，里面写 `name.unwrap_or("world")`；调用者想表示“没给”，就传 `None`。`if let` 和 `let else` 对任何模式都管用，比如 `if let Shape::Circle(radius) = shape`；`let else` 的 `else` 块不能接着跑进后面的代码，所以它必须 `return`、`break`、`continue` 或者 panic。`get()` 把找到的值借出来，返回 `Option<&i32>`；`.copied()` 把那个数复制一份，得到 `Option<i32>`。`unwrap()` 把值交给你，否则就 panic，所以别把它写进真正的程序里（第 6.1 章）。

### 速查表：Option 的方法

| 你想要的效果 | JavaScript | Rust |
|---|---|---|
| 只在有值的时候运行代码 | `if (x !== undefined) { … }` | `if let Some(x) = opt { … }` |
| 两种情况都处理 | `x === undefined ? … : …` | `match opt { Some(x) => …, None => … }` |
| 没有值就提前离开 | `if (x === undefined) return;` | `let Some(x) = opt else { return };` |
| 一个默认值 | `x ?? 0` | `opt.unwrap_or(0)`，或者用 `opt.unwrap_or_default()` 取这种类型自己的默认值 |
| 改变里面的值 | `x?.toString()` | `opt.map(\|x\| x.to_string())` |
| 取出值，取不到就崩溃 | 在 `undefined` 上写 `x.toString()` | `opt.unwrap()` —— 遇到 `None` 就 panic |

***

## 进阶：这一章常见的三个错误

这一章的代码不难读，可是有三个错几乎人人都会遇到一次。下面三段是写错的代码，看它错在哪就行。想亲眼看报错，照下面四步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
2. 用编辑器打开 `hello` 项目里的 `src/main.rs`，把里面的内容全删掉，换成这一段代码。
3. 在 `hello` 文件夹里的终端运行 `cargo run`，看报错。
4. 看完把它换下来，再换下一段。

代码里的中文注释都可以不打。`❌` 是提醒你这一行是错的，也不用打。第一行注释自己占一行，不打的话，报错里的行号各减 1。写在别的行末尾的注释不打，行号不变。下面说“第 N 行”，都是按书上的代码数的，第一行注释算一行。第 2 章讲过，看报错只看三处：`error:` 那一行、`-->` 那一行、代码下面的箭头。下面每个错误都用这三处来读。

### 错误一：往枚举里加了新变体，`match` 忘了补分支

本章开头的 `Status` 是账号的状态，有三种变体。现在账号多了“已取消”这种状态，清单上多了一个 `Cancelled`。可 `match` 忘了跟着改：

```rust,ignore
// Rust —— ❌ 枚举多了一个变体 Cancelled，match 没有跟着补分支
enum Status { Active, Inactive, Banned, Cancelled }
fn label(status: &Status) -> &'static str {
    match status {
        Status::Active => "Account is active",
        Status::Inactive | Status::Banned => "Account is closed",
    }
}
fn main() {
    println!("{}", label(&Status::Cancelled));
}
```

编译器报的错，只留重要的几行：

```text
error[E0004]: non-exhaustive patterns: `&Status::Cancelled` not covered
 --> src/main.rs:4:11
  |
4 |     match status {
  |           ^^^^^^ pattern `&Status::Cancelled` not covered
  |
note: `Status` defined here
 --> src/main.rs:2:6
```

按三处来看：

- **结论**（第一行）：`E0004`，`match` 没把每种情况写到。`non-exhaustive` 是“没写全”，`not covered` 是“没人管”。后面直接点了名：漏的是 `Status::Cancelled`。名字前面的 `&` 先不用管，前面已经说过。
- **地点**（第二行）：`src/main.rs:4:11`，第 4 行、第 11 个字符。数的时候，空格也算。第 4 行就是 `match status {` 那一行。第 11 个字符正是 `status` 的开头。
- **箭头**（报错第 4、5 行）：出错的那一行代码被原样摘出来，`^^^^^^` 指着 `status`。意思是：拿这个值来比，有一种情况没接住。

报错的最后两行，一行以 `note:` 开头，一行以 `-->` 开头。`note` 是“备注”。这两行是在说：`Status` 定义在第 2 行，就是 `enum Status { … }` 那一行。这带你回去看清单：清单上有四种，通道只收了三种。报错后面还有几行帮助，教你怎么补，现在不用看。

- **为什么错**：清单变长了，`match` 没跟着变。`Cancelled` 这种票走到跟前，没有通道可走。编译器在程序运行之前就发现了。
- **怎么改**：给 `Cancelled` 加一个分支。下面是改好的代码。`main` 也换成了一个 `for` 循环，把四种状态各试一次。为的是让你看到：四种都有分支了，一个都不漏。运行以后打印四行：

```rust
// Rust —— ✅ 新变体 Cancelled 有了自己的分支
enum Status { Active, Inactive, Banned, Cancelled }
fn label(status: &Status) -> &'static str {
    match status {
        Status::Active => "Account is active",
        Status::Inactive | Status::Banned => "Account is closed",
        Status::Cancelled => "Account is cancelled",
    }
}
fn main() {
    for status in [Status::Active, Status::Inactive, Status::Banned, Status::Cancelled] { println!("{}", label(&status)); }
}
```

上面这段 Rust 代码做的事：第 8 行是新加的分支，收 `Cancelled`，交回“账号已取消”。第 11 行是一句 `for` 循环，把四种状态各交给 `label` 一次。打印 `Account is active`、`Account is closed`、`Account is closed`、`Account is cancelled`。

写成 `_ => …` 也能编译通过，可是 `_` 会把这项检查关掉。这一点前面“进阶：枚举就是一张‘只能是这几种当中的一种’的清单”那一节说过。变体数得清的时候，一个一个写。

### 错误二：把 `Option` 盒子直接当里面的值用

还记得“两种盒子”的比喻吗？Rust 的盒子外面贴着标签。`Option` 的标签写着“可能有，也可能没有”。规矩是先打开看一眼。不打开就直接伸手，编译器不许。下面这段忘了打开。`double`（翻倍）是一个把价格加倍的函数。它最后一行的 `price * 2` 后面没有分号，这一行的值就是函数交回的结果，第 4 章讲过。`stock`（库存表）里只放了面包：

```rust,ignore
// Rust —— ❌ 函数要的是一个数字，交过去的却是一个盒子
use std::collections::HashMap;
fn double(price: i32) -> i32 {
    price * 2
}
fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert(String::from("bread"), 2);
    let bread = stock.get("bread").copied();   // Some(2)：这是一个 Option<i32> 盒子
    println!("{}", double(bread));             // ❌ 盒子没打开就交了出去
}
```

编译器报的错，只留重要的几行。下面的行号把第一行注释算进去，不打注释各减 1。书上第 10 行是两位数，所以报错里 `-->` 和竖线前面多一个空格。你没打第一行注释的话，行号是 9，就没有这个空格。两种都是对的：

```text
error[E0308]: mismatched types
  --> src/main.rs:10:27
   |
10 |     println!("{}", double(bread));
   |                    ------ ^^^^^ expected `i32`, found `Option<i32>`
   |                    |
   |                    arguments to this function are incorrect
```

按三处来看：

- **结论**（第一行）：`E0308`，类型对不上。`mismatched types` 就是“类型对不上”，第 3 章见过这个编号。报错第 4 行说得更具体：要的是 `i32`，给的是 `Option<i32>`。
- **地点**（第二行）：`src/main.rs:10:27`，第 10 行、第 27 个字符。第 10 行就是 `double(bread)` 那一行，第 27 个字符正是 `bread` 的开头。
- **箭头**（报错第 5 行和第 7 行）：`------` 画在 `double` 下面。第 7 行那句 `arguments to this function are incorrect`，意思是“交给这个函数的东西不对”。`^^^^^` 指着 `bread`：出事的就是它。

- **为什么错**：第 9 行的 `let bread = …` 查出来的 `bread`（面包）不是一个数。它是一个盒子，里面装着 2，类型是 `Option<i32>`。`double` 要的是一个 `i32` 数字。盒子和数字是两种类型，不能混着用。这就是比喻里说的“不打开看，不许伸手”。JavaScript 里 `undefined` 可以直接拿去加 1，传给别的函数。错了要到程序跑起来才发现。
- **怎么改**：先打开盒子。最快的办法是 `unwrap_or`，第 2 章的练习里用过。盒子里有数，就用那个数。没有，就用你给的 0。下面是改好的代码。`main` 里还多查了一样牛奶，为的是让你看到空盒子的情况。运行以后打印 `4 0`：

```rust
// Rust —— ✅ 先打开盒子再交出去：有数就用它，没有就用 0
use std::collections::HashMap;
fn double(price: i32) -> i32 {
    price * 2
}
fn main() {
    let mut stock: HashMap<String, i32> = HashMap::new();
    stock.insert(String::from("bread"), 2);
    let bread = stock.get("bread").copied();
    println!("{} {}", double(bread.unwrap_or(0)), double(stock.get("milk").copied().unwrap_or(0)));   // 4 0
}
```

上面这段 Rust 代码做的事：第 10 行的 `bread.unwrap_or(0)` 先把 `bread` 这个盒子打开。里面是 `Some(2)`，取出 2 交给 `double`，得到 4。同一行后半句现查牛奶。表里没有牛奶，查出来是 `None`，`unwrap_or(0)` 换成 0，得到 0。所以打印 `4 0`。另一种改法是用 `match` 把 `Some` 和 `None` 分开写，上面“Option”一节写过。

### 错误三：两个分支交回的类型不一样

第 4 章讲过，`if` 当值用的时候，各分支给出的值得是同一种类型。`match` 也一样。整个 `match` 只有一个值，所以每个分支交回的值得是同一种类型。最容易踩坑的地方是文字：一个分支要用 `format!` 拼句子，另一个分支只需要一句现成的话。下面这个函数收一个状态和一个总额 `total`，交回一句说明：

```rust,ignore
// Rust —— ❌ 一个分支交回 String，另一个分支交回 &str
enum OrderStatus { Pending, Shipped }
fn describe(status: &OrderStatus, total: u32) -> String {
    match status {
        OrderStatus::Pending => format!("waiting for {total} yuan"),
        OrderStatus::Shipped => "on its way",
    }
}
fn main() {
    println!("{}", describe(&OrderStatus::Shipped, 25));
}
```

这次的行号是一位数，`-->` 和竖线前面只有原来那一个空格。行号同样把第一行注释算进去。只留重要的几行，中间用 `…` 省略了两行：

```text
error[E0308]: `match` arms have incompatible types
 --> src/main.rs:6:33
  |
…
5 |         OrderStatus::Pending => format!("waiting for {total} yuan"),
  |                                 ----------------------------------- this is found to be of type `String`
6 |         OrderStatus::Shipped => "on its way",
  |                                 ^^^^^^^^^^^^ expected `String`, found `&str`
```

省略的那两行，只是把 `match status {` 那一行再摘一遍，说的和第一行是同一件事。按三处来看：

- **结论**（第一行）：`E0308`，`match` 的几个分支类型对不上。`incompatible types` 是“类型合不到一起”。
- **地点**（第二行）：`src/main.rs:6:33`，第 6 行、第 33 个字符。第 6 行就是 `"on its way"` 所在的分支，第 33 个字符正是这句英文的开头。
- **箭头**（后四行）：有两种记号。代码第 5 行下面的一长条 `-----`，是说“这一支交回的是 `String`”。代码第 6 行下面的一排 `^^^^`，是说“出事的是这一支”。后面那句 `expected String, found &str`：函数要的是 `String`，交回来的却是 `&str`。

- **为什么错**：第 5 行的 `format!` 拼出一段新的文字，类型是 `String`。第 6 行的 `"on its way"` 是直接写在代码里的一句现成的话，类型是 `&str`。报错里的 `&str` 是简写。本章别处写的 `&'static str` 是它的全名，多出来的 `'static` 第 7.2 章会讲。两种文字第 3 章讲过。函数声明的返回类型是 `String`，两支得一样。
- **怎么改**：给那句现成的话套上 `.to_string()`，把它也变成一个 `String`。`.to_string()` 第 3 章讲过。下面是改好的代码。`main` 多了一行，多试了一次 `Pending` 状态。为的是让你看到：两个分支现在都能运行：

```rust
// Rust —— ✅ 两个分支都交回 String
enum OrderStatus { Pending, Shipped }
fn describe(status: &OrderStatus, total: u32) -> String {
    match status {
        OrderStatus::Pending => format!("waiting for {total} yuan"),
        OrderStatus::Shipped => "on its way".to_string(),
    }
}
fn main() {
    println!("{}", describe(&OrderStatus::Pending, 25));   // waiting for 25 yuan
    println!("{}", describe(&OrderStatus::Shipped, 25));   // on its way
}
```

上面这段 Rust 代码做的事：第 6 行的 `"on its way".to_string()` 造出一个 `String`。它和第 5 行 `format!` 交回的是同一种类型。`main` 把两种状态各交给 `describe` 一次，打印 `waiting for 25 yuan`（等待 25 元付款）和 `on its way`。反过来也一样：想两个分支都写现成的话，就把返回类型改成 `&'static str`，一个 `String` 都不要造。

三段都试完，把 `hello` 项目的 `src/main.rs` 改回原来那一行 `println!("Hello, world!");`。

> 📌 **另请参阅：** [第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md) 讲的是以后新增一个变体时，每一处 `match` 会怎么样；怎样给枚举添加方法；以及 `Option` 工具箱里剩下的工具；[第 9 章 — 错误处理](ch09-error-handling.md) 介绍 `Result<T, E>`——另一种你每天都会用到的枚举。

---

## 练习

<details>
<summary><strong>🏋️ 练习：形状的面积</strong>（点击展开）</summary>

**挑战**：用一个枚举表示三种形状，并算出每一种的面积。

1. 定义 `enum Shape`，有三个变体：`Circle(f64)` 装半径，`Rect { width: f64, height: f64 }` 装两条边，`Square(f64)` 装边长。
2. 写 `fn area(shape: &Shape) -> f64`，用一个 `match`，每个变体一个分支。圆的面积是 π 乘半径的平方；`std::f64::consts::PI` 就是 π。
3. 每种变体各造一个值，把三个面积用两位小数打印出来。

<details>
<summary>🔑 参考答案</summary>

```rust
enum Shape {
    Circle(f64),
    Rect { width: f64, height: f64 },
    Square(f64),
}

fn area(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => std::f64::consts::PI * radius * radius,
        Shape::Rect { width, height } => width * height,
        Shape::Square(side) => side * side,
    }
}

fn main() {
    let shapes = [Shape::Circle(1.0), Shape::Rect { width: 3.0, height: 4.0 }, Shape::Square(5.0)];
    for shape in &shapes {
        println!("{:.2}", area(shape));   // 3.14, 12.00, 25.00
    }
}
```

**关键要点**：一个枚举装下了三种形状，每种恰好带着它需要的数据。`match` 把数据取出来——以后你加了第四个变体却忘了加分支，程序就编译不过了。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：一次安全的查找</strong>（点击展开）</summary>

**挑战**：一家商店把价格存在一个 `HashMap<String, i32>` 里。写一个查找函数，键不存在时也不会出事。

1. 写 `fn price_of(cart: &HashMap<String, i32>, item: &str) -> Option<i32>`，它返回 `Some(price)` 或者 `None`。记住 `get()` 返回的是 `Option<&i32>`。
2. 写 `fn show_price(cart: &HashMap<String, i32>, item: &str) -> String`：商品在表里时返回 `"apple costs 3"` 这样的句子，不在时返回 `"milk is not in the cart"`。用 `match`。
3. 在 `main` 里造一个有两件商品的表，对一个存在的商品和一个不存在的商品各调用一次 `show_price`。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::collections::HashMap;

fn price_of(cart: &HashMap<String, i32>, item: &str) -> Option<i32> {
    cart.get(item).copied()        // get() 给出 Option<&i32>；copied() 给出 Option<i32>
}

fn show_price(cart: &HashMap<String, i32>, item: &str) -> String {
    match price_of(cart, item) {
        Some(price) => format!("{item} costs {price}"),
        None => format!("{item} is not in the cart"),
    }
}

fn main() {
    let mut cart = HashMap::new();
    cart.insert(String::from("apple"), 3);
    cart.insert(String::from("bread"), 2);
    println!("{}", show_price(&cart, "apple"));   // apple costs 3
    println!("{}", show_price(&cart, "milk"));    // milk is not in the cart
}
```

**关键要点**：`Option` 把“没有这个键”变成一个普通的值，而且函数签名提前就把这件事告诉了调用者；`match` 让调用者必须把两种情况都处理好。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：交通灯</strong>（点击展开）</summary>

**挑战**：写一个交通灯。它只有红、绿、黄三种灯，用一个枚举 `Light`（灯）表示。写一个函数 `next`（下一步），交回“下一步是哪盏灯”。顺序是红 → 绿 → 黄 → 红，一圈一圈循环。

1. 先打开终端。打开开始菜单，输入 `PowerShell`，按回车，第 2 章讲过。
2. 看一眼提示符。提示符是终端最后那一行以 `PS` 开头的内容。如果它的最后是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。
3. 用 `cargo new light` 创建项目，再 `cd light` 进入它。进入以后，提示符的最后是 `light` 就对了。
4. 要是提示符的最后不是 `light`，这样找：`light` 文件夹就在你刚才运行 `cargo new light` 的那个文件夹里。提示符里 `PS` 后面写的，就是那个文件夹的路径。用文件资源管理器照着这个路径打开 `light` 文件夹，在地址栏输入 `powershell`，按回车。下面的命令都在这个窗口里运行。
5. 抄代码之前，先把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
6. 把 `src/main.rs` 换成下面的骨架。骨架里的中文注释可以不打。把三处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法。这里把它当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
#[derive(Debug)]
enum Light { Red, Green, Yellow }
fn next(light: &Light) -> Light {
    match light {
        /*  */   // (1) 红灯的下一步是绿灯
        /*  */   // (2) 绿灯的下一步是黄灯
        /*  */   // (3) 黄灯的下一步是红灯
    }
}
fn main() {
    for light in [Light::Red, Light::Green, Light::Yellow] { println!("{:?}", next(&light)); }
}
```

7. 先认识两样东西。`#[derive(Debug)]` 让灯能用 `{:?}` 打印出名字，本章开头讲过。最后一行是一句 `for` 循环，花括号里只有一句话，所以写在一行。它把三盏灯各交给 `next` 一次，打印出下一盏灯。
8. 提示。(1) 写 `Light::Red => Light::Green,`。箭头左边是“现在是哪盏灯”，右边是“下一步是哪盏灯”。(2) 照 (1) 的样子，把两边换成绿灯和黄灯。(3) 想想黄灯之后是哪盏灯？照着上面两行的样子自己写。别忘了行尾的逗号。
9. 运行 `cargo run`。应该打印三行：`Green`、`Yellow`、`Red`。
10. 再想一想：把 (3) 那一行删掉，再运行，会报哪个编号的错？

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
enum Light { Red, Green, Yellow }
fn next(light: &Light) -> Light {
    match light {
        Light::Red => Light::Green,
        Light::Green => Light::Yellow,
        Light::Yellow => Light::Red,
    }
}
fn main() {
    for light in [Light::Red, Light::Green, Light::Yellow] { println!("{:?}", next(&light)); }
}
```

第 10 步：删掉 (3) 那一行，编译器报 `E0004`。它点名 `Light::Yellow` 没人管。这就是编译器替你数清单。

**关键要点**：枚举把“可能是哪几种”列成清单。`match` 一个变体一个分支，少一个就编译不过。把“下一步是哪盏灯”写进一个函数，`main` 就不用操心顺序了。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把文字变成枚举</strong>（点击展开）</summary>

**挑战**：程序外面的数据都是文字。一个小游戏里，玩家按“上”“下”，传进来的是 `"up"`、`"down"` 这样的文字。写一个函数 `from_text`（从文字来），把文字变成枚举 `Direction`（方向）。认识的文字，装在 `Some` 里交回去。不认识的，交回 `None`。

1. 终端还开着就用它，没开就照上一题第 1 步打开。抄代码之前，确认输入法是英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
2. 看一眼提示符。如果它的最后是 `light`（或别的项目名），先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new direction` 创建项目，再 `cd direction` 进入它。进入以后，提示符的最后是 `direction` 就对了。
3. 要是不是，照上一题第 4 步的办法找：`direction` 文件夹在你刚才运行 `cargo new direction` 的那个文件夹里。用文件资源管理器打开它，在地址栏输入 `powershell`，按回车。
4. 把 `src/main.rs` 换成下面的骨架。骨架里的中文注释可以不打。把两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法。这里把它当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
#[derive(Debug)]
enum Direction { Up, Down }
fn from_text(text: &str) -> Option<Direction> {
    match text {
        /*  */   // (1) 文字 "up" 对应 Direction::Up，装进 Some 里交回去
        "down" => Some(Direction::Down),
        /*  */   // (2) 别的文字都不认识：交回一个空盒子
    }
}
fn main() {
    for text in ["up", "down", "jump"] { println!("{text}: {:?}", from_text(text)); }
}
```

5. 先认识返回类型 `Option<Direction>`。它的意思是“可能有一个 `Direction`，也可能没有”。交回的时候，有就写 `Some(值)`，没有就写 `None`。上面“Option”那一节讲过。
6. 提示。(1) 照着下面 `"down"` 那一行的样子写，两边都换成“上”。(2) 先想模式：什么样的模式能对上“别的所有文字”？本章“简单枚举”那一节末尾讲 `_` 的那一条说过。再想右边：空盒子写哪个词？本章开头的名词表里，介绍 `Option<T>` 的那一条说过。记得行尾的逗号。
7. 运行 `cargo run`。应该打印三行：`up: Some(Up)`、`down: Some(Down)`、`jump: None`。前两行是盒子，里面装着方向。最后一行是空盒子。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
enum Direction { Up, Down }
fn from_text(text: &str) -> Option<Direction> {
    match text {
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        _ => None,
    }
}
fn main() {
    for text in ["up", "down", "jump"] { println!("{text}: {:?}", from_text(text)); }
}
```

**关键要点**：文字只在最外面出现一次。`from_text` 把它变成枚举，或者用 `None` 说明“不认识”。以后的代码只传来传去 `Direction`，不用到处反复比较字符串。返回类型里的 `Option`，提前就说清了“可能不认识”。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：石头剪刀布</strong>（点击展开）</summary>

**挑战**：写一个裁判函数 `play`（玩一局），判断一局石头剪刀布谁赢了。`a`、`b` 是两只手。`a` 赢了，交回 `"player 1 wins"`（玩家 1 赢）。`b` 赢了，交回 `"player 2 wins"`（玩家 2 赢）。平局交回 `"draw"`（平局）。

1. 终端还开着就用它。先做下面三件事：
   - 确认输入法还是英文。不是的话，按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。
   - 看一眼提示符。如果它的最后是 `direction`（或别的项目名），先输入 `cd ..`，回到上一级文件夹。
   - 输入 `cargo new rps` 创建项目，再输入 `cd rps` 进入它。`rps` 是 rock-paper-scissors（石头剪刀布）的缩写。
2. 进入以后，提示符的最后是 `rps` 就对了。不是的话，照第一题第 4 步的办法找 `rps` 文件夹，在地址栏输入 `powershell`，按回车。下面的命令都在这个窗口里运行。
3. 把 `src/main.rs` 换成下面的骨架。骨架里的中文注释可以不打。把两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法。这里把它当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
#[derive(PartialEq)]
enum Hand { Rock, Paper, Scissors }
fn play(a: Hand, b: Hand) -> &'static str {
    match (a, b) {
        /*  */   // (1) 玩家 1 赢的三种组合，用 | 并成一个分支，交回 "player 1 wins"
        /*  */   // (2) 两只手一样是平局：先把两只手交给 x 和 y，再加守卫，交回 "draw"
        _ => "player 2 wins",
    }
}
fn main() {
    println!("{} {} {}", play(Hand::Paper, Hand::Rock), play(Hand::Rock, Hand::Rock), play(Hand::Scissors, Hand::Rock));
}
```

4. 先认识四样东西：
   - `Hand`（手）有三个变体：`Rock`（石头）、`Paper`（布）、`Scissors`（剪刀）。
   - `#[derive(PartialEq)]` 让两只手能用 `==` 比较，本章开头讲过。
   - `fn play(a: Hand, b: Hand)` 里没有 `&`，和前面的 `&Status`、`&Light` 不一样。那两个是借着用：函数只看一眼，值还留在原来的人手里。这道题是把两只手直接交给 `play`。`Hand` 里不装任何数据，很小，直接交也行。什么时候该借、什么时候直接交，第 7 章会讲。
   - `match (a, b)` 是把两只手配成一对再去匹配。这一对叫元组，第 5 章讲过。
5. 提示。(1) 玩家 1 赢的是三对：石头对剪刀、布对石头、剪刀对布。一对写成 `(Hand::Rock, Hand::Scissors)` 这样。用 `|` 把三对连进同一个分支。`|` 读作“或者”，写法回想本章“值、范围和守卫”那一节里的 `1 | 2 | 3 => "small"`。箭头右边交回 `"player 1 wins"`。(2) 写 `(x, y) if x == y => "draw",`。`(x, y)` 把两只手交给 `x` 和 `y`。`if x == y` 是守卫：两只手一样，才走这一支。
6. 骨架里最后一个分支是已经写好的 `_ => "player 2 wins",`。前面说过，变体数得清就不用写 `_`。这道题是两只手配成一对，一共 3 × 3 = 9 种组合。平局的 3 种、玩家 1 赢的 3 种都一条条写了。剩下的 3 种都是玩家 2 赢，写成一条 `_` 更省事。愿意的话，也可以把这 3 种一个一个写出来。
7. 最后一行把三局各打印一次。运行 `cargo run`。应该打印一行：`player 1 wins draw player 2 wins`。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(PartialEq)]
enum Hand { Rock, Paper, Scissors }
fn play(a: Hand, b: Hand) -> &'static str {
    match (a, b) {
        (Hand::Rock, Hand::Scissors) | (Hand::Paper, Hand::Rock) | (Hand::Scissors, Hand::Paper) => "player 1 wins",
        (x, y) if x == y => "draw",
        _ => "player 2 wins",
    }
}
fn main() {
    println!("{} {} {}", play(Hand::Paper, Hand::Rock), play(Hand::Rock, Hand::Rock), play(Hand::Scissors, Hand::Rock));
}
```

**关键要点**：`match (a, b)` 先把两个值配成一个元组再去匹配，所以一个模式能同时看两只手。`|` 也能把几个元组模式并进同一个分支。守卫里的 `x == y` 用到了 `PartialEq`，所以要派生它。

</details>
</details>

***
