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

Rust 的变体不是字符串，而是 `Status` 这种类型的一个值，所以 `Status` 不能直接和字符串比较：`status == "inactive"` 是编译错误。`#[derive(Debug, PartialEq)]` 让编译器替你写好两段代码：`Debug` 让 `{:?}` 能打印出变体的名字（第 5 章讲过），`PartialEq` 提供 `==`。把允许的值列成清单，在 TypeScript 里还有第三种写法，叫 `as const`（意思是“把对象里的每个值都看成写死的字面量，而不是随便一个字符串”）：写了 `const Statuses = { Active: "active", … } as const` 以后，`(typeof Statuses)[keyof typeof Statuses]` 这个写法（意思是“`Statuses` 这个对象里所有值的类型”）就成了同一个联合类型，而且你可以写 `Statuses.Active`，不用写那个字符串。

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

### 给枚举写方法

> **📖 名词解释**（这一节的新面孔）
> - **`||`**：JavaScript 的“或者”。两边只要有一边成立，结果就是 `true`。
> - **`console.log(a, b)`**：括号里放两样东西时，用逗号隔开；打印出来时中间隔一个空格。
> - **方法（method）**：写在 `impl` 块里、属于某个类型的函数，用点号调用，比如 `status.describe()`。第 4 章给结构体写过。枚举一样可以有方法。
> - **`&self`**：方法的第一个参数，意思是“我只读这个值”。它就是点号前面那个值，调用时不用你传。
> - **`Self`**：在 `impl` 块里，`Self` 就是这个类型自己的简写。`impl OrderStatus { … }` 里写 `Self::Paid`，等于写 `OrderStatus::Paid`。
> - **`for _ in 0..4`**：重复 4 次。用不到“现在是第几次”，所以计数器写成 `_`。

前面两节都是把枚举交给一个独立的函数去处理。再往真实的项目里走一步：一个订单有它的状态，每种状态下各有一堆规矩，比如能不能取消、下一步是什么。JavaScript 里的状态是一个字符串，于是这些规矩只能散落在各个函数里，每个函数自己认一遍这些字符串：

```js
// JavaScript —— 状态是一个字符串；“这个状态下能做什么”散落在各个函数的一连串 if 里
const order = { id: 7, status: "pending" };

function describe(order) {
  if (order.status === "pending") return "waiting for payment";
  if (order.status === "paid") return "paid, not shipped yet";
  if (order.status === "shipped") return "on its way";
  return "unknown status";
}

function canCancel(order) {
  return order.status === "pending" || order.status === "paid";
}

console.log(describe(order), canCancel(order));   // waiting for payment true
order.status = "payed";                            // 拼错了：没有任何提醒
console.log(describe(order), canCancel(order));   // unknown status false
```

上面这段 JavaScript 代码做的事：`order`（订单）是一个对象，它的 `status` 是字符串 `"pending"`（等待付款）。函数 `describe` 用一串 `if` 逐个比较 `order.status`：等于 `"pending"` 就返回“等待付款”；等于 `"paid"`（已付款）就返回“已付款，还没发货”；等于 `"shipped"`（已发货）就返回“在路上”；都不是，就返回“不认识的状态”。函数 `canCancel`（能不能取消）里的 `||` 读作“或者”：状态是 `"pending"`，或者状态是 `"paid"`，它就交回 `true`。第一次打印时状态是 `"pending"`，所以打印出 `waiting for payment` 和 `true`。接着把状态改成 `"payed"`——少了一个 `i`，拼错了——可 JavaScript 照收不误：`describe` 认不出它，落到了最后那句“不认识的状态”；`canCancel` 也跟着变成了 `false`。从头到尾没有人提醒你写错了。

Rust 的做法是把“每种状态下该做什么”写成枚举自己的方法。第 4 章说过，方法像装在电器上的按钮：按钮装在哪台电器上，按下去动的就是那台电器。枚举也一样可以装按钮：

```rust
// Rust —— 状态是一个枚举；和它有关的规矩都写在 impl 块里，和枚举放在一块儿
#[derive(Debug)]
enum OrderStatus {
    Pending,
    Paid,
    Shipped,
}

impl OrderStatus {
    fn describe(&self) -> &'static str {       // &self：只是读这个值
        match self {
            Self::Pending => "waiting for payment",
            Self::Paid => "paid, not shipped yet",
            Self::Shipped => "on its way",
        }
    }

    fn can_cancel(&self) -> bool {
        match self {
            Self::Pending | Self::Paid => true,
            Self::Shipped => false,
        }
    }

    fn advance(&self) -> Self {                // 交出“下一步”的状态
        match self {
            Self::Pending => Self::Paid,
            Self::Paid => Self::Shipped,
            Self::Shipped => Self::Shipped,    // 已经寄出了，就不再变
        }
    }
}

fn main() {
    let mut status = OrderStatus::Pending;     // 只可能是这三种之一，没有拼错的机会
    for _ in 0..4 {                            // 重复 4 次；用不到次数，所以计数器写 _
        println!("{:?}: {} (can cancel: {})", status, status.describe(), status.can_cancel());
        // 第一行是 Pending: waiting for payment (can cancel: true)，后面三行依次换成 Paid、Shipped、Shipped
        status = status.advance();
    }
}
```

上面这段 Rust 代码做的事：`impl OrderStatus { … }` 是一个 `impl` 块，里面是给枚举写的三个方法。`describe` 用 `match self` 分情况：`self` 就是点号前面那个状态，`Self::Pending` 就是 `OrderStatus::Pending`。`can_cancel` 里，`Self::Pending | Self::Paid => true` 的意思是“这两种状态都交回 `true`”。`advance`（往前走一步）交出的是一个**新的** `OrderStatus`，所以返回类型写的是 `Self`：等待付款的下一步是已付款，已付款的下一步是已发货，已发货就不再变了。`main` 从 `Pending` 开始，重复四轮：每轮打印状态、说明和“能不能取消”，再用 `status = status.advance()` 换成下一步的状态。四行输出依次是 `Pending: waiting for payment (can cancel: true)`、`Paid: paid, not shipped yet (can cancel: true)`、`Shipped: on its way (can cancel: false)`，最后一行还是 `Shipped: on its way (can cancel: false)`。

对照一下。JavaScript 那段把状态当成文字，规矩散落在各个函数里；这里三个方法都只认三个变体，拼错的名字（比如 `Self::Payed`）根本写不出来——编译器会像本章开头那样报 `E0599`。还有一个好处，第 6.1 章会仔细讲：以后加一个新变体，比如 `Cancelled`（已取消），这三个 `match` 会各报一个 `E0004`，提醒你把新状态的规矩补上；而 JavaScript 那几串 `if` 不会提醒任何人。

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

分支是从上到下挨个试的；第一个模式对得上、而且**守卫**（模式后面那个 `if`）也为真的分支被选中。在 `n if n < 0` 里，模式其实只是一个名字 `n`：它对得上任何值，并把这个值绑定给 `n`，这个分支只有在条件成立时才运行。`i32` 的值多得列不完，所以那里需要 `_`；换成枚举，把 `_` 去掉，编译器照样会检查你是不是把每种情况都写全了。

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

`Point { x: 0, y }` 读作：一个 `Point`，它的 `x` 是 `0`，`y` 字段则绑定到变量 `y`。像 `(_, 0)` 这样的元组模式，是对每个位置各用一个模式。

### 绑定和守卫的更多例子

> **📖 名词解释**（这一节的新面孔）
> - **`.length`**：JavaScript 里查“有多长”的写法。`"hi".length` 是 2，因为 `"hi"` 有两个字符。
> - **`for…of`**：`for (const message of messages) { … }` 把数组里的元素一个一个拿出来，每拿一个就跑一圈花括号里的代码。
> - **`u64`**：Rust 的一种整数类型，只能装 0 和正整数，上限很大。文件大小不会是负数，所以用它。
> - **`String::new()`**：造出一个空的 `String`。`is_empty()` 回答“它是不是空的”，`len()` 给出它的长度（它数的是字节，第 3 章讲过；`"hi"` 这样的英文字母一个占一个字节，所以下面数出来的正好是字符数）。
> - **数字里的下划线**：`1_000_000` 就是 1000000。下划线只是让人好读，不影响数值。
> - **`*size`**：`message` 是借来的，所以绑定出来的 `size` 不是数本身，而是一个指向那个数的引用；`size` 前面加 `*`，表示“引用背后的那个数”，和第 5 章的 `*count` 是同一个用法。第 7 章细讲。

“带数据的变体”一节里，一个变体对应一个分支，取出来的数据直接拿去算。可同样是“文件消息”，空文件、大文件、普通文件要说的话并不一样。回到这一大节开头那台分拣机：同一个变体可以占好几个格子，格子上的标签一格写得比一格细，有的旁边还贴着便条（守卫）。先看 JavaScript 怎样描述聊天软件里的一条消息：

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

const messages = [
  { kind: "text", body: "hi" },
  { kind: "text", body: "" },
  { kind: "file", name: "notes.txt", size: 0 },
  { kind: "file", name: "movie.mp4", size: 7000000 },
  { kind: "file", name: "photo.jpg", size: 240000 },
];
for (const message of messages) console.log(describe(message));
```

上面这段 JavaScript 代码做的事：`messages` 是一个数组，里面是五条消息，每条是一个对象，靠 `kind` 字段区分是文字还是文件。函数 `describe` 先看 `message.kind` 是不是 `"text"`（文字）：是的话，正文为空（`message.body.length === 0`）就返回“一条空文字”，否则用模板字符串返回正文有几个字符。能走到后面的一定是文件消息（`kind` 是 `"file"`）：大小 `size` 是 0，返回“空文件”；大小超过 1000000（一百万字节），返回“大文件”；其余的返回文件名和大小。这些 `if` 从上往下判断，所以“空文件”“大文件”两条必须写在最后那句兜底的前面。循环把五条消息各交给 `describe` 一次，依次打印出五行结果。

Rust 用一个 `match` 做完：

```rust
// Rust —— 绑定和守卫一起用：先把变体里的数据取出来，再对它加条件
enum Message {
    Text(String),                         // 文字消息：只有正文
    File { name: String, size: u64 },     // 文件消息：文件名和大小（字节）
}

fn describe(message: &Message) -> String {
    match message {
        Message::Text(body) if body.is_empty() => String::from("an empty text"),
        Message::Text(body) => format!("a text of {} characters", body.len()),
        Message::File { name, size: 0 } => format!("{name}: an empty file"),
        Message::File { name, size } if *size > 1_000_000 => format!("{name}: a big file"),
        Message::File { name, size } => format!("{name}: {size} bytes"),
    }
}

fn main() {
    let messages = [
        Message::Text(String::from("hi")),
        Message::Text(String::new()),                             // 一个空字符串
        Message::File { name: String::from("notes.txt"), size: 0 },
        Message::File { name: String::from("movie.mp4"), size: 7_000_000 },
        Message::File { name: String::from("photo.jpg"), size: 240_000 },
    ];
    for message in &messages {
        println!("{}", describe(message));    // a text of 2 characters, an empty text, notes.txt: an empty file, …
    }
}
```

上面这段 Rust 代码做的事：枚举 `Message`（消息）有两种变体：`Text(String)` 装正文；`File { name, size }` 像一个小结构体，装文件名和大小。`describe` 的 `match` 有五个分支，变体却只有两个——同一个变体可以写好几个分支，靠守卫和更细的模式区分：

- `Message::Text(body) if body.is_empty()`：先把正文绑定给 `body`，再看守卫：正文是空的，才走这一支。
- `Message::Text(body)`：没有守卫，其余的文字消息都走这里。
- `Message::File { name, size: 0 }`：模式里不只能写变量名，还能写一个具体的值。`size: 0` 的意思是“`size` 字段必须是 0”，同时 `name` 照常绑定成变量。
- `Message::File { name, size } if *size > 1_000_000`：取出大小，再用守卫筛出大文件。
- `Message::File { name, size }`：没有任何条件，接住剩下的文件消息。

还要注意，JavaScript 那段开头得先看 `kind` 是不是 `"text"`；Rust 这段不用，因为 `Message::Text(…)` 这个模式本身只对得上文字消息。

`main` 造了和 JavaScript 那段一样的五条消息，用 `for message in &messages` 一条一条借给 `describe`。五行输出和 JavaScript 那段一模一样：`a text of 2 characters`、`an empty text`、`notes.txt: an empty file`、`movie.mp4: a big file`、`photo.jpg: 240000 bytes`。

三件事值得记住。第一，分支从上往下试，所以带条件的分支要写在兜底分支的前面。把最后的 `Message::File { name, size }` 挪到三个文件分支的最前面，后面两支就永远轮不到，编译器会给出“不可达的模式”（unreachable pattern）的警告，后面每一支各一条。第二，守卫要跟在一个模式后面，不能自己单独成一个分支：写成 `if size > 1_000_000 => …` 编译不过，得先有一个模式把 `size` 绑定出来。第三，守卫里写的是 `*size`，模式里却直接写 `size: 0`，这不是写错了：模式是自己拿去和值比对的，用不着把数取出来；守卫是一句普通的表达式，绑定出来的 `size` 在里面只是一个引用，要和整数比大小，就得先写 `*size`。漏了 `*`，编译器报 `E0308`，意思是你拿一个引用去和整数比大小了；它还会提示你把 `*` 补上。

***

## Option：代替 null 和 undefined

> **📖 名词解释**（这一节的新面孔）
> - **`HashMap`**：Rust 的“字典”：给一个键（key），查出对应的值。第 5 章讲过。
> - **`NaN`**：JavaScript 里“不是一个数”（Not a Number）的特殊值，比如 `undefined + 1` 的结果。
> - **`toFixed(2)`**：JavaScript 里把一个数字整理成保留两位小数的字符串的方法。
> - **`TypeError`**：JavaScript 在运行时发现“类型对不上”时抛出的异常（exception，程序报告出错时交出来的一个值），比如想从 `undefined` 里读东西。程序会当场停下。
> - **可选链（optional chaining）`?.`**：写在 `.` 前面的问号，意思是“如果前面是 `null` 或 `undefined`，就别往下读了，整个式子直接得到 `undefined`”。
> - **`??`**：JavaScript 的“左边没有就用右边”运算符，只认 `null` 和 `undefined` 这两种“没有”。
> - **`continue`**：循环里的一个开关，意思是“这一圈到此为止，直接去下一圈”（第 4 章讲过）。
> - **崩溃（panic）**：程序运行到某一行时自己停下来，报告“出事了”，后面的代码都不再执行。
> - **标准库**：Rust 自带的那一批工具，`Option` 和 `HashMap` 都在里面。
> - **函数签名（signature）**：函数的第一行，写着函数的名字、收什么样的参数、返回什么类型。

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

`map` 对应 `?.`，`unwrap_or` 对应 `??`；表里列了其余的。`map` 里的 `|p| p * 2` 是一个闭包（closure）——一个没有名字的小函数，相当于 JavaScript 的箭头函数 `(p) => p * 2`（第 12 章讲）。JavaScript 的默认参数（调用函数时没给这个参数，就用写好的默认值）到了 Rust 里变成一个 `Option` 参数：`fn greet(name: Option<&str>)`，里面写 `name.unwrap_or("world")`；调用者想表示“没给”，就传 `None`。`if let` 和 `let else` 对任何模式都管用，比如 `if let Shape::Circle(radius) = shape`；`let else` 的 `else` 块不能接着跑进后面的代码，所以它必须 `return`、`break`、`continue` 或者 panic。`get()` 把找到的值借出来，返回 `Option<&i32>`；`.copied()` 把那个数复制一份，得到 `Option<i32>`。`unwrap()` 把值交给你，否则就 panic；练习和书里的小例子用它没关系，真正交给别人用的程序里要少用（第 6.1 章会讲）。

### 常见错误

这一章的代码不难读，却有两个错几乎人人都会犯一次。报错很长也不用怕：先读第一句，再看 `-->` 指着的第几行。

**错误一：模式里只写了变体的名字，忘了写枚举的名字。**

写 JavaScript 的 `switch` 时，`case` 后面直接写值就行。于是很多人照着这个习惯写 `match`：

```rust,ignore
// Rust —— ❌ 模式里只写了变体的名字，忘了写枚举的名字
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus) -> &'static str {
    match status {
        Pending => "waiting for payment",
        Shipped => "on its way",
    }
}

fn main() {
    println!("{}", describe(&OrderStatus::Shipped));
}
```

```text
error[E0170]: pattern binding `Pending` is named the same as one of the variants of the type `OrderStatus`
 --> src/main.rs:9:9
  |
9 |         Pending => "waiting for payment",
  |         ^^^^^^^ help: to match on the variant, qualify the path: `OrderStatus::Pending`
  |
  = note: `#[deny(bindings_with_variant_name)]` on by default
```

第一行是错误码 `E0170` 和一句话，意思是：有一个叫 `Pending` 的**绑定**（binding），名字和 `OrderStatus` 的某个变体一样。往下，`--> src/main.rs:9:9` 告诉你出错的位置在第 9 行，那里的一排 `^^^^^^^` 正指着 `Pending`。原来模式里单独写一个名字，意思不是“等于这个名字”，而是“把值交给这个名字”——本章讲守卫时说过，`n if n < 0` 里的 `n` 对得上任何值。所以第一个分支其实是“什么值都收，把收到的值交给一个叫 `Pending` 的新变量”。这样的程序要是跑起来，每一回都会走进这一支，`Shipped` 那一支永远轮不到。好在现在的编译器把它当成错误，根本不让你编译：上面只摘了第一条，编译器对第 10 行的 `Shipped` 也报了同样的错，后面还跟着几条警告，现在都不用管。这条检查也不是从来就这么严：从 Rust 1.68（2023 年 3 月发布）起它才是错误，更早的版本只给警告，程序照样能编译、能跑。编译器猜到了你的心思，直接告诉你该写全 `OrderStatus::Pending`。

改法就是给每个变体带上枚举的名字：

```rust
// Rust —— ✅ 变体的名字前面带上枚举的名字
#[derive(Debug)]
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus) -> &'static str {
    match status {
        OrderStatus::Pending => "waiting for payment",
        OrderStatus::Shipped => "on its way",
    }
}

fn main() {
    for status in [OrderStatus::Pending, OrderStatus::Shipped] {
        println!("{:?} -> {}", status, describe(&status));   // Pending -> waiting for payment，然后是 Shipped -> on its way
    }
}
```

**错误二：两个分支给出的类型不一样。**

`match` 整体只有一个值，所以每个分支给出的值得是同一种类型。最容易踩坑的地方是文字：一个分支要用 `format!` 拼句子，另一个分支只需要一句现成的话。

```rust,ignore
// Rust —— ❌ 一个分支给出 String，另一个分支给出 &str
enum OrderStatus {
    Pending,
    Shipped,
}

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

```text
error[E0308]: `match` arms have incompatible types
  --> src/main.rs:10:33
   |
 8 |     match status {
   |     ------------ `match` arms have incompatible types
 9 |         OrderStatus::Pending => format!("waiting for {total} yuan"),
   |                                 ----------------------------------- this is found to be of type `String`
10 |         OrderStatus::Shipped => "on its way",
   |                                 ^^^^^^^^^^^^ expected `String`, found `&str`
   |
help: try using a conversion method
   |
10 |         OrderStatus::Shipped => "on its way".to_string(),
   |                                             ++++++++++++
```

第一行说的是 `match` 的几个分支类型对不上（incompatible types）。再看两条线：第 9 行下面那一长条 `-` 告诉你，这一支给出的是 `String`；第 10 行下面的一排 `^` 告诉你，出问题的是这一支——它给出的是 `&str`（一段借来的文字），而函数声明了要返回 `String`。编译器连改法都替你写好了：给那句现成的话加上 `.to_string()`，把它也变成一个 `String`。

```rust
// Rust —— ✅ 两个分支都给出 String
enum OrderStatus {
    Pending,
    Shipped,
}

fn describe(status: &OrderStatus, total: u32) -> String {
    match status {
        OrderStatus::Pending => format!("waiting for {total} yuan"),
        OrderStatus::Shipped => "on its way".to_string(),    // 把字面量变成 String
    }
}

fn main() {
    for status in [OrderStatus::Pending, OrderStatus::Shipped] {
        println!("{}", describe(&status, 25));   // waiting for 25 yuan，然后是 on its way
    }
}
```

反过来也一样：想两个分支都写句现成的话，就把返回类型改成 `&'static str`，一个 `String` 都不要造。

### 深入一点：盒子外面还套着一层盒子——`Option` 里再装 `Option`

> **💡 生活比喻**
> 一排带编号的储物柜。你问管理员：“3 号柜里是什么？”答案有三种：根本没有 3 号柜；有 3 号柜，但里面是空的；3 号柜里放着一张纸条。前两种都等于“没拿到纸条”，可它们不是一回事：一种是“这里没有柜子”，另一种是“柜子明明在，只是里面什么也没放”。
>
> 对应到程序里：储物柜是一张 `HashMap` 表，柜子的编号是键；外层的 `Option` 回答“有没有这个键”，内层的 `Option` 回答“这个键的值有没有东西”。两层都拆开，才能拿到最后那张纸条。

什么时候会碰到两层盒子？表里的值本身就是 `Option` 的时候。比如一张设置表：有的设置填了数字，有的被用户明确设成了“不要”。先看 JavaScript 里的样子：

```js
// JavaScript —— “没有这个键”和“这个键的值是 null”是两件事，可 ?? 把它们当成一件
const settings = { retries: null };        // retries 这个键在，值是 null：用户明确写了“不要重试”
console.log(settings.retries);            // null
console.log(settings.timeout);            // undefined —— 根本没有 timeout 这个键
console.log(settings.retries ?? 5);       // 5 —— 两种“没有”被 ?? 混成了一种
console.log(settings.timeout ?? 5);       // 5
console.log("retries" in settings, "timeout" in settings);   // true false —— 想分清，得另外问一句“有没有这个键”
```

上面这段 JavaScript 代码做的事：`settings`（设置）是一个对象，只有一个字段 `retries`（重试次数），值是 `null`：用户明确写了“不要重试”。`settings.retries` 读出来是 `null`；`settings.timeout`（超时时间）这个键根本不存在，读出来是 `undefined`。两种“没有”本来是两件事，可 `??` 不区分它们，一律都换成了 5。最后一行的 `in` 是在问“这个键在不在对象里”：`retries` 在，`timeout` 不在。想分清这两种情况，就得每次都多问这一句。

Rust 里，把值的类型写成 `Option<i32>`，“两件事”就从类型上分开了：

```rust
// Rust —— 值本身是 Option：get() 给出的是 Option<&Option<i32>>，外面又套了一层
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("retries", None);         // 有这个键，值是“没有”
    settings.insert("timeout", Some(30));
    for key in ["retries", "timeout", "port"] {
        match settings.get(key) {             // 外层的 Some 表示“有这个键”
            Some(Some(value)) => println!("{key} = {value}"),      // 键在，值也在
            Some(None) => println!("{key} is set to nothing"),      // 键在，值是“没有”
            None => println!("{key} is not in the table"),          // 根本没有这个键
        }
    }
}
```

上面这段 Rust 代码做的事：`settings` 是一个 `HashMap`，键是 `&str`（所以可以直接写 `"retries"` 这样的文字），值是 `Option<i32>`。表里放了两项：`retries` 的值是 `None`，`timeout` 的值是 `Some(30)`。`settings.get(key)` 自己交回的是一个 `Option`：键不在就是 `None`，键在就是 `Some(值)`。可“值”本身又是一个 `Option`，所以它交回来的类型是 `Option<&Option<i32>>`：外面一层表示“有没有这个键”，里面一层表示“值有没有东西”。`match` 用套着的模式把三种情况分开：`Some(Some(value))` 是“键在，值也在”，`Some(None)` 是“键在，值是空的”，`None` 是“根本没有这个键”。循环把 `"retries"`、`"timeout"`、`"port"` 三个键各查一次，依次打印 `retries is set to nothing`、`timeout = 30`、`port is not in the table`。

这里最容易犯的错是只拆开一层：

```rust
// Rust —— 只拆开一层，拿到的还不是那个数
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("timeout", Some(30));
    if let Some(value) = settings.get("timeout") {     // 外层的 Some：有 timeout 这个键
        // let doubled = value * 2;                    // ❌ error[E0369]: cannot multiply `&Option<i32>` by `{integer}`（value 还是一个 Option，不是数）
        if let Some(value) = value {                   // 再拆一层
            println!("timeout = {value}");             // timeout = 30
        }
    }
}
```

`if let Some(value) = …` 只拆开了外面一层。走进花括号，只能说明 `timeout` 这个键存在；`value` 的类型还是 `&Option<i32>`，里面还包着一层 `Option`，并不是一个 `i32`，所以拿它去乘 2 会报 `E0369`。再写一句 `if let Some(value) = value` 拆开里面一层，才能拿到那个数。两层也可以一次拆完：`if let Some(Some(value)) = settings.get("timeout")`，效果一样。

如果你并不在乎“没有这个键”和“值是空的”有什么区别，就用不着把两层盒子分开处理。`flatten()`（压平）把两层盒子压成一层，作用相当于 JavaScript 的 `??`：

```rust
// Rust —— 两层压成一层：两种“没有”合成一种
use std::collections::HashMap;

fn main() {
    let mut settings: HashMap<&str, Option<i32>> = HashMap::new();
    settings.insert("timeout", Some(30));
    settings.insert("retries", None);
    for key in ["timeout", "retries", "port"] {
        println!("{} -> {:?}", key, settings.get(key).copied().flatten());   // timeout -> Some(30)，retries -> None，port -> None
    }
}
```

`copied()` 先把借来的值复制一份，得到 `Option<Option<i32>>`；`flatten()` 再把两层压成一层。代价你也看到了：`retries` 和 `port` 现在都是 `None`，看不出一个是“值是空的”、一个是“没有这个键”。只有你确实不在乎这个区别的时候，才这样做。要是这三种情况各有各的意思，就老老实实分开处理，或者更进一步，自己定义一个有三个变体的枚举（比如 `Missing`、`Unset`、`Value(i32)`），给每种情况起一个说得清的名字——第 16 章会把这种思路叫作“让不合法的状态根本表示不出来”。第 6.1 章讲 `map` 和 `and_then` 时，还会碰到另一种“盒子套盒子”：这里的两层是数据自带的，表里的值本来就是 `Option`；那里的两层是 `map` 替你套上去的。

### 速查表：Option 的方法

| 你想要的效果 | JavaScript | Rust |
|---|---|---|
| 只在有值的时候运行代码 | `if (x !== undefined) { … }` | `if let Some(x) = opt { … }` |
| 两种情况都处理 | `x === undefined ? … : …` | `match opt { Some(x) => …, None => … }` |
| 没有值就提前离开 | `if (x === undefined) return;` | `let Some(x) = opt else { return };` |
| 一个默认值 | `x ?? 0` | `opt.unwrap_or(0)`，或者用 `opt.unwrap_or_default()` 取这种类型自己的默认值 |
| 改变里面的值 | `x?.toString()` | `opt.map(\|x\| x.to_string())` |
| 取出值，取不到就崩溃 | 在 `undefined` 上写 `x.toString()` | `opt.unwrap()` —— 遇到 `None` 就 panic |

> 📌 **另请参阅：** [第 6.1 章 — 穷尽匹配与空值安全](ch06-1-exhaustive-matching-and-null-safety.md) 讲的是以后新增一个变体时，每一处 `match` 会怎么样，`_` 又怎样把这项检查关掉；以及 `Option` 工具箱里剩下的工具，比如 `and_then`、`filter` 和 `?`；[第 9 章 — 错误处理](ch09-error-handling.md) 介绍 `Result<T, E>`——另一种你每天都会用到的枚举。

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

**挑战**：写一个交通灯。它只有红、绿、黄三种灯，每变一次就走到下一步：红 → 绿 → 黄 → 红，一圈一圈循环。

1. 定义 `enum Light`，有三个变体 `Red`、`Green`、`Yellow`，前面加上 `#[derive(Debug)]`。
2. 给它写一个方法 `fn next(&self) -> Self`：红灯的下一步是绿灯，绿灯的下一步是黄灯，黄灯的下一步是红灯。
3. 再写一个方法 `fn can_go(&self) -> bool`：只有绿灯交回 `true`。把三个变体都列出来，不要用 `_`。
4. 在 `main` 里从一个红灯开始，重复六轮：每轮打印灯的颜色和 `can_go` 的结果，再用 `light = light.next()` 换成下一盏灯。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(&self) -> Self {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }

    fn can_go(&self) -> bool {
        match self {
            Light::Red | Light::Yellow => false,
            Light::Green => true,
        }
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..6 {
        println!("{:?} (can go: {})", light, light.can_go());   // Red (can go: false)，然后是 Green、Yellow，再从头来一遍
        light = light.next();
    }
}
```

输出的六行依次是 `Red (can go: false)`、`Green (can go: true)`、`Yellow (can go: false)`，然后这三行再重复一遍。如果偷懒把 `can_go` 的第一行写成 `_ => false`，程序现在也能编译、能跑，只多一条“不可达的模式”警告，说 `Light::Green` 那一支永远轮不到；可将来你加一个“闪烁的黄灯”变体时，`can_go` 这一处不会再有任何提醒：新变体会悄悄掉进 `_` 那一支。

**关键要点**：把“下一步是哪盏灯”写进枚举自己的方法里，`main` 就不用操心顺序，只管一遍一遍地调用 `next()`。返回类型写 `Self`，意思是“和调用它的那个值同一种类型”。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：石头剪刀布</strong>（点击展开）</summary>

**挑战**：写一个裁判函数，判断一局石头剪刀布谁赢了。

1. 定义 `enum Hand`，有三个变体 `Rock`（石头）、`Paper`（布）、`Scissors`（剪刀），前面加上 `#[derive(PartialEq)]`，等一下要用 `==` 比较两只手。
2. 写 `fn play(a: Hand, b: Hand) -> &'static str`：`a` 赢了交回 `"player 1 wins"`，`b` 赢了交回 `"player 2 wins"`，平局交回 `"draw"`。
3. `play` 里对 `(a, b)` 这一对值做一次 `match`，一共只写三个分支。第一个分支用 `|` 把“`a` 赢”的三种组合并在一起：石头对剪刀、布对石头、剪刀对布。第二个分支写成 `(x, y) if x == y`：把两只手绑定给 `x` 和 `y`，再用守卫判断是不是平局。第三个分支用 `_` 接住剩下的情况。
4. 在 `main` 里把石头对剪刀、布对石头、石头对石头、剪刀对石头这四局各打印一次。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(PartialEq)]
enum Hand {
    Rock,
    Paper,
    Scissors,
}

fn play(a: Hand, b: Hand) -> &'static str {
    match (a, b) {
        (Hand::Rock, Hand::Scissors) | (Hand::Paper, Hand::Rock) | (Hand::Scissors, Hand::Paper) => "player 1 wins",
        (x, y) if x == y => "draw",
        _ => "player 2 wins",
    }
}

fn main() {
    println!("{}", play(Hand::Rock, Hand::Scissors));    // player 1 wins
    println!("{}", play(Hand::Paper, Hand::Rock));       // player 1 wins
    println!("{}", play(Hand::Rock, Hand::Rock));        // draw
    println!("{}", play(Hand::Scissors, Hand::Rock));    // player 2 wins
}
```

**关键要点**：`match (a, b)` 先把两个值配成一个元组再去匹配，所以一个模式能同时看两只手；`|` 也能把几个元组模式并进同一个分支。守卫里的 `x == y` 用到了 `PartialEq`，所以第 1 步要派生它。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把文字变成枚举</strong>（点击展开）</summary>

**挑战**：程序外面的数据都是文字。假设你在写一个小游戏，玩家按下的方向键传进来的是 `"up"` 这样的文字。写一段代码把它变成枚举，再找出相反的方向。

1. 定义 `enum Direction`，有 `Up`、`Down`、`Left`、`Right` 四个变体，前面加上 `#[derive(Debug)]`。
2. 在 `impl Direction { … }` 里写一个关联函数 `fn from_text(text: &str) -> Option<Direction>`。它不带 `self`：`"up"`、`"down"`、`"left"`、`"right"` 各交回对应的变体，包在 `Some` 里；别的文字一律交回 `None`。用一个对 `text` 的 `match` 来写，最后一支是 `_`。
3. 再写一个方法 `fn opposite(&self) -> Direction`：上对下，下对上，左对右，右对左。
4. 在 `main` 里对 `"up"`、`"left"`、`"jump"` 三段文字各做一次：认识的方向，打印 `up: the opposite is Down`；不认识的，打印 `jump is not a direction`。用 `match` 处理 `from_text` 交回来的 `Option`。

<details>
<summary>🔑 参考答案</summary>

```rust
#[derive(Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn from_text(text: &str) -> Option<Direction> {    // 关联函数：不带 self，用 Direction::from_text(…) 调用
        match text {
            "up" => Some(Direction::Up),
            "down" => Some(Direction::Down),
            "left" => Some(Direction::Left),
            "right" => Some(Direction::Right),
            _ => None,                                 // 不认识的文字：交回 None
        }
    }

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

fn main() {
    for text in ["up", "left", "jump"] {
        match Direction::from_text(text) {
            Some(direction) => println!("{text}: the opposite is {:?}", direction.opposite()),   // up: the opposite is Down，然后是 left: the opposite is Right
            None => println!("{text} is not a direction"),                                       // jump is not a direction
        }
    }
}
```

**关键要点**：文字只在程序的最外层出现一次。`from_text` 把它变成枚举，或者用 `None` 说明“不认识”；程序里面从此只传来传去 `Direction`，不用在每个地方反复比较字符串。返回类型 `Option<Direction>` 在函数签名里就把“可能不认识”说清楚了。

</details>
</details>

***
