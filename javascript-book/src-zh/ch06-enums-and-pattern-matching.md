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

***
