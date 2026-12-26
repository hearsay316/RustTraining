## 穷尽匹配与空值安全

> **你将学到什么：** 为什么漏掉一个变体的 `match` 编译不过（`E0004`），而加上一个 `_` 分支，这项检查就被关掉了；`Option<T>` 怎样代替 `null` 和 `undefined`；组合方法 `and_then`、`filter`、`map_or`、`zip` 和 `unwrap_or`；还有在一个返回 `Option` 的函数里，`?` 怎样替你返回 `None`。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **穷尽匹配（exhaustive matching）**：写 `match` 的时候，把一个枚举的每一种情况都写出来，一种也不漏。Rust 的编译器会替你核对，漏了就不让编译。
> - **空值安全（null safety）**：不会因为“这里其实没有值”而读到一半程序就崩掉。Rust 里没有 `null`，“可能没有值”这件事直接写在类型里。
> - **枚举（enum）**：“多选一”的盒子：一个值只能是列出来的几种情况中的一种。每一种情况叫一个变体（variant），比如 `Active`、`Banned`。
> - **`match` 和分支（arm）**：`match` 是 Rust 的“分情况”语句。里面每一行“情况 => 结果”叫一个分支。
> - **`_`**：一个万能写法，意思是“其他所有情况都算到这儿”。
> - **`Option<T>`**：一个盒子里可能有也可能没有东西。有东西时写作 `Some(值)`，没有时写作 `None`。
> - **`null` / `undefined`**：JavaScript 里表示“这里没有值”的两个特殊值。
> - **组合方法（combinator）**：`Option` 自带的一串小工具，比如 `map`、`and_then`、`filter`，可以一个接一个串起来用。
> - **`?`**：写在 `Option` 后面的一个符号。盒子是空的，它就替你让函数立刻返回 `None`。
> - **编译器（compiler）**：把你写的代码翻译成计算机能执行的指令的程序。Rust 的编译器很严格，翻译之前会先检查代码有没有违反规则。

第 6 章介绍了枚举、`match` 和 `Option`。这一章把它们给你的好处看仔细一点：一个不许你漏掉任何情况的编译器，以及一门没有 `null` 的语言——所以 `Cannot read properties of undefined` 根本没机会出现。这是 JavaScript 里一句很有名的报错，意思是“想从 `undefined` 里读东西”；后面会讲它为什么在 Rust 里发生不了。

> **💡 生活比喻**
> 老师手里有一张名单，上面写着班上 4 个人的名字。你负责点名：念到一个名字，就说出他今天的状态。念完 3 个你就想下课，老师不让——名单上还有一个人没念到。4 个人都念完了，老师才放你走。以后名单上添了新人，老师会把每一个点过名的人都叫回来，一个一个补上。
>
> 对应到程序里：名单是枚举，名单上的每个名字是一个变体；点名时说的每一句话是一个 `match` 分支；那个不许你下课的老师，是编译器。

### `match` 必须把每一种情况都写全

> **📖 名词解释**（这一节用到的 TypeScript 写法）
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。你可以给变量和函数标上类型，再由一个检查程序在运行之前帮你查有没有用错。
> - **`const` 和函数**：`const` 用来声明变量，相当于 Rust 的 `let`。`function label(status: Status): string { … }` 定义一个函数：收一个 `Status` 类型的参数，返回一个字符串（`string`）。
> - **联合类型（union type）**：TypeScript 里“只能是这几种值之一”的写法，比如 `"active" | "inactive" | "banned"`。它很像 Rust 的枚举。
> - **`switch`、`case`、`default`**：`switch` 是 JavaScript 的“分情况”语句，相当于 Rust 的 `match`。它拿一个值从上到下和每个 `case` 后面的值比，相等就执行那一段；`default` 是“都不相等时走这里”的兜底分支，相当于 Rust 的 `_`。
> - **`tsc`**：TypeScript 的编译器，也就是那个检查程序的名字。
> - **`never`**：TypeScript 里一种“不可能装任何值”的类型。
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西，用 `&` 表示。第 7 章细讲。

假设你的软件产品新加了一种用户状态（status）。在 TypeScript 里，`switch` 可以检查自己是不是把每种值都处理到了，但前提是你亲手加上 `never` 这个小技巧：

```ts
// TypeScript —— 只有亲手加上 `never` 这个小技巧，switch 才会自己检查有没有写全
type Status = "active" | "inactive" | "banned";
function label(status: Status): string {
  switch (status) {
    case "active": return "Active";
    case "inactive": return "Inactive";
    case "banned": return "Banned";
    default: {
      const exhaustive: never = status;   // ✅ 每个值都有对应的 case 时，这一行没问题
      return exhaustive;                  // 往类型里加上 "suspended"，tsc 就会拒绝这一行
    }
  }
}
```

上面这段 TypeScript 代码做的事：`type Status = …` 定义了一个类型 `Status`，一个 `Status` 只能是 `"active"`（正常）、`"inactive"`（不活跃）、`"banned"`（被封禁）这三个字符串中的一个。函数 `label` 收到一个状态，返回一句说明文字：`switch` 发现值是 `"active"` 就返回 `"Active"`，以此类推。技巧藏在最后的 `default` 分支里：`const exhaustive: never = status;` 声明了一个变量 `exhaustive`，类型是 `never`，然后把 `status` 赋给它。如果每种值前面都有 `case` 接住了，能走到 `default` 的 `status` 已经不可能是任何值，所以这一行合法。

可一旦有人在类型里加上 `"suspended"`（被停用），却没加对应的 `case`，`"suspended"` 就能一路走到 `default`，而它装不进 `never`——`tsc` 会停在那一行，报 `error TS2322: Type '"suspended"' is not assignable to type 'never'`（意思是：`"suspended"` 这种值不能赋给 `never` 类型的变量）。Rust 不需要任何技巧：

```rust,ignore
// Rust —— ❌ 这段编译不过：枚举里有 Suspended，match 里却没有
enum Status {
    Active,
    Inactive,
    Banned,
    Suspended,
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            Status::Inactive => "Inactive",
            Status::Banned => "Banned",
        }
    }
}
```

```text
error[E0004]: non-exhaustive patterns: `&Status::Suspended` not covered
11 |         match self {
   |               ^^^^ pattern `&Status::Suspended` not covered
```

上面这段 Rust 代码做的事：定义了枚举 `Status`，有 4 个变体，又给它写了一个方法 `label`，里面用 `match` 按状态返回说明文字。可是 `match` 里只写了 3 个分支，`Suspended` 没人管。

报错不用整段读完，只看指着的记号。第一行的 `error[E0004]` 是错误码，`non-exhaustive patterns` 意思是“模式没写全”，后面直接点了名：`Status::Suspended` 没被覆盖（not covered）。下面的 `^^^^` 指着出问题的位置：第 11 行的那个 `match`。

编译器拒绝把程序编译出来，而且直接点名你忘掉的那个变体。（报错里变体名前面那个 `&`，是因为这个方法是通过 `&self`，也就是一个引用，来读状态的；引用是第 7 章的内容。）修法只需要补一个分支。另外注意，`match` 是一个表达式：被选中的那个分支的值，就是这个方法的返回值。

```rust
// Rust —— 每个分支都会和枚举的每一种情况对照检查
enum Status {
    Active,
    Inactive,
    Banned,
    Suspended,
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            Status::Inactive => "Inactive",
            Status::Banned => "Banned",
            Status::Suspended => "Suspended",   // 刚才缺的就是这个分支
        }
    }
}
```

上面这段 Rust 代码做的事：补上 `Status::Suspended => "Suspended"` 这一个分支以后，4 种情况都有了归宿，编译器满意，程序能编译了。

在 TypeScript 里，这项检查之所以存在，只是因为有人特意把 `default` 分支写成了那样：写成普通的 `default: return "Unknown";` 也能通过检查，新状态就悄悄变成了 `Unknown`。在纯 JavaScript 里，根本没有这项检查。而在 Rust 里，整个程序中每一处针对 `Status` 的 `match` 都会被检查，不只是你记得去改的那一处，所以新加一个变体，每个必须修改的地方各报一个编译错误。最好把枚举的行为放进 `label` 这样的方法里。来自程序之外的数据（比如 JSON）要等到被解析成枚举以后，才享有这份保证：用 serde（第 15.1 章会讲的一个库，专门在 JSON 这类文字和程序里的值之间来回转换）的话，遇到不认识的名字，读取的时候就会失败。

### `_`：一个会把检查关掉的“万能分支”

> **💡 生活比喻**
> 回到点名。这次你说：“念到第一个名字，剩下的都算到这儿。”老师一看名单上谁都有说法，就放你走了。可名单上后来添的那个新人，也被你随口归进了“剩下的”——他到底怎么样，你根本没看。
>
> 对应到程序里：“剩下的都算到这儿”就是 `_`；老师被糊弄过去，等于穷尽检查被关掉；那个新人就是后来加的 `Suspended` 变体，它悄悄掉进了当初只为 `Inactive` 写的分支。

`_` 就是 Rust 的 `default:` 分支：它匹配任何值。这样 `match` 就能编译了，而问题也正在这里——穷尽检查被关掉了：

```rust
// Rust —— 编译没问题，可 label 会给一个被停用（suspended）的用户返回 "Inactive"：结果是错的，却没有任何人告诉你
enum Status {
    Active,
    Inactive,
    Suspended,           // 后来加的
}

impl Status {
    fn label(&self) -> &str {
        match self {
            Status::Active => "Active",
            _ => "Inactive",          // 当初只为 Inactive 写的 —— Suspended 也会掉进这里
        }
    }
}
```

上面这段 Rust 代码做的事：枚举里后来加了 `Suspended`，可 `match` 只写了两个分支：`Active` 返回 `"Active"`，其余全部返回 `"Inactive"`。于是一个被停用的用户，拿到的说明是“不活跃”。程序能编译，结果是错的，没有任何人告诉你。

JavaScript 里同样的 `switch`，配上一个返回 `"Inactive"` 的 `default`，行为一模一样：新状态悄悄走了兜底分支，没有报错，也没有警告。当这个值真的什么都可能的时候，比如一个字符串或者一个数字（`match day { "sat" | "sun" => true, _ => false }` 的意思是：`day` 是 `"sat"` 或 `"sun"` 就得到 `true`，其余一律 `false`），`_` 是合适的工具，因为你没法把每种情况都列出来。对你自己的枚举，最好把每个变体都列出来，不写 `_`：这样编译器会告诉你新变体必须在哪里处理。注意 `_` 不会把值绑定到变量上：如果这个分支需要用到值，就给它起个名字，比如 `other`。

### 没有 `null`，就没有“Cannot read properties of undefined”

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **对象（object）**：JavaScript 里把几个值打包在一起的东西，写起来像 `{ name: "Ada", email: null }`，里面的每一项叫一个字段。它有点像 Rust 的结构体实例，但没人保证某个字段一定在。
> - **`console.log(…)`**：把括号里的东西打印出来，相当于 Rust 的 `println!`。
> - **可选链（optional chaining）`?.`**：写在 `.` 前面的问号，意思是“如果前面是 `null` 或 `undefined`，就别往下读了，整个式子直接得到 `undefined`”。
> - **`||`**：JavaScript 的“左边没有就用右边”运算符。它判断“没有”的标准很宽：`0`、`""`、`false` 这类假值（falsy）都算没有。
> - **`??`**：另一个“左边没有就用右边”的运算符，但它只认 `null` 和 `undefined` 这两种“没有”。

> **💡 生活比喻**
> 想象两种盒子。JavaScript 的盒子从外面看不出里面有没有东西，你伸手就去拿；盒子恰好是空的，手就扑了个空——程序在这一行报错停下。Rust 的盒子上贴着标签：“一定有东西”，或者“可能有，也可能没有”（`Option`）。碰到贴着后一种标签的盒子，规矩是先打开看一眼：里面有东西（`Some`）就拿，是空的（`None`）就做你事先说好的另一件事。不打开看，谁也不许直接伸手。
>
> 对应到程序里：盒子是值；标签是类型（`Option<String>` 的意思是“可能有、也可能没有 `String`”）；“打开看一眼”就是 `match`、`unwrap_or` 这些处理 `None` 的写法；“不许直接伸手”是编译器执行的规矩。

在 JavaScript 里，缺的值可能在任何地方冒出来，而两个兜底运算符对什么叫“缺”的理解还不一样：

```js
// JavaScript —— 缺的值要到程序运行的时候才冒出来；|| 和 ?? 对“缺”的理解不一样
const order = { id: 7 };                        // 根本没有 `user` 这个字段
const user = { name: "Ada", email: null };
console.log(user.email?.toUpperCase());         // undefined
console.log(order.user?.name);                  // undefined
// console.log(order.user.name);                // ❌ TypeError: Cannot read properties of undefined (reading 'name')（想从 undefined 里读 name，程序当场报错）
const count = 0;
console.log(count || 10);                       // 10 —— 0 是假值（falsy），真正的答案被扔掉了
console.log(count ?? 10);                       // 0 —— ?? 只替换 null 和 undefined
```

上面这段 JavaScript 代码做的事：`order` 是一个对象，只有一个字段 `id`，根本没有 `user` 字段；`user` 是另一个对象，有 `name`，而 `email` 被明确写成了 `null`（这里没有值）。`user.email?.toUpperCase()` 想把邮箱里的字母变成大写，可选链 `?.` 发现 `email` 是 `null`，没有往下读，结果是 `undefined`。`order.user?.name` 也一样：`order.user` 不存在，结果是 `undefined`。被注释掉的那一行没写 `?.`，直接读 `order.user.name`，程序就当场报 `TypeError`（类型错误）：想从 `undefined` 里读 `name`。最后三行：`count` 是 `0`；`count || 10` 得到 `10`，因为在 `||` 眼里 `0` 算“没有”，真正的答案 `0` 被扔掉了；`count ?? 10` 得到 `0`，因为 `??` 只替换 `null` 和 `undefined`。

可选链 `?.` 有帮助，但只帮得了你记得写它的那几行。TypeScript 的严格模式（strict mode，一组更严格的检查）会在运行之前把许多这样的读取标成错误，可是从 `JSON.parse` 或 `response.json()`（两个把文字或网络响应读成对象的函数）拿到的值，类型是 `any`（“随便什么都行”的类型），除非你给它一个更好的类型；而对 `any`，什么都不检查。Rust 既没有 `null` 也没有 `undefined`。一个可能缺席的值，类型是 `Option<T>`；在你说明 `None` 的时候该怎么办之前，编译器不肯把里面的 `T` 交给你：

```rust
// Rust —— 缺的值就是一个 None，而你没法穿过一个 None 去读东西
struct User {
    name: String,
    email: Option<String>,       // “可能没有邮箱”写在了类型里
}

fn main() {
    let ada = User { name: String::from("Ada"), email: Some(String::from("ada@example.com")) };
    let grace = User { name: String::from("Grace"), email: None };
    // println!("{}", ada.email.to_uppercase());     // ❌ error[E0599]: no method named `to_uppercase` found for enum `Option<T>`（Option<T> 上找不到 to_uppercase 这个方法）
    // println!("{}", grace.email.to_uppercase());   // ❌ 同样的报错：不管有没有邮箱，类型都是 Option<String>
    println!("{}: {}", ada.name, ada.email.unwrap_or(String::from("no email")));     // Ada: ada@example.com
    println!("{}: {}", grace.name, grace.email.unwrap_or(String::from("no email"))); // Grace: no email
}
```

上面这段 Rust 代码做的事：`User` 结构体的 `email` 字段类型是 `Option<String>`——“可能没有邮箱”写进了类型里。`ada` 有邮箱，用 `Some(...)` 装着；`grace` 没有，写作 `None`。被注释掉的两行 `println!` 想直接在邮箱上调用 `to_uppercase()`，编译器报 `E0599`：`Option<T>` 上没有这个方法——`ada` 那一行也一样，哪怕她明明有邮箱。最后两行用的是 `unwrap_or`：盒子里有值就取出值，是 `None` 就用你给的备用值 `"no email"`，所以打印出 `Ada: ada@example.com` 和 `Grace: no email`。

连 `ada.email` 都不能直接读，因为不管 Ada 有没有邮箱，它的类型都是 `Option<String>`。所以上面那个 `TypeError` 在 Rust 里没有对应物：没有任何一次读取会碰巧撞上缺的值。`unwrap_or` 就是 Rust 的 `??`：它只替换 `None`。Rust 里没有哪个运算符干的是 `||` 的事，因为 Rust 里没有假值：`Some(0)` 和 `Some("")` 都是货真价实的值，所以那种 bug 根本写不出来。

### 返回 `Option` 的函数里：组合方法和 `?`

> **📖 名词解释**（这一节的新面孔）
> - **`HashMap`**：Rust 的“字典”：给一个键（key），查出对应的值。第 5 章讲过；它的 `get` 返回的就是 `Option`，找到了是 `Some`，找不到是 `None`。
> - **`u8`**：一种小号的整数类型，只能装 0 和正整数。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。写法是 `|参数| 表达式`。
> - **谓词（predicate）**：一个只回答 `true` 或 `false` 的小函数，比如“年龄够 18 岁吗”。
> - **`flatMap`**：JavaScript 数组的方法：对每个元素调用一个会返回数组的函数，再把得到的结果摊平成一层。
> - **`Result`**：一次操作的成功或失败（`Ok` / `Err`），第 9 章的主角。

第 6 章演示了在 `Option` 上用 `match`、`if let`、`map` 和 `unwrap_or`。要是步骤有一串，可以把 `Option<T>` 想成一个“要么装着一个元素、要么什么都不装”的数组：`map` 对应 `map`，`and_then` 对应 `flatMap`，`filter` 对应 `filter`。

```js
// JavaScript —— 分三步查一个值，每一步都可能得到 undefined
const users = { ada: { age: 36 }, kid: { age: 9 }, grace: {} };   // grace 没有 age
function adultAge(key) {
  const user = users[key];
  if (user === undefined) return undefined;        // 没有这个用户
  if (user.age === undefined) return undefined;    // 没有年龄
  return user.age >= 18 ? user.age : undefined;    // 不是成年人
}
console.log(adultAge("ada"), adultAge("kid"), adultAge("grace"), adultAge("nobody"));   // 36 undefined undefined undefined
```

上面这段 JavaScript 代码做的事：`users` 是一个对象，里面有三个人：`ada` 36 岁，`kid` 9 岁，`grace` 没有年龄字段。函数 `adultAge` 分三步查：先用 `users[key]` 按名字找到这个人，找不到（`user === undefined`，`===` 的意思是“严格相等”）就返回 `undefined`；再看有没有年龄，没有也返回 `undefined`；最后一句 `条件 ? 甲 : 乙` 的意思是“条件成立取甲，否则取乙”，所以成年了就返回年龄，否则返回 `undefined`。四次查询的结果连起来是 `36 undefined undefined undefined`。

> **💡 生活比喻**
> 你照一份三步的菜谱做菜：拿锅、拿食材、开火，每一步都得用到上一步拿到的东西。JavaScript 那种写法，是每一步都亲手写一句“没拿到就收工”。`?` 像一个站在旁边的助手：每一步它都替你问一句“拿到了吗？”，没拿到就直接宣布“这道菜不做了”，带着“没做成”的结果回去。
>
> 对应到程序里：每一步是函数里的一行；“没拿到”是 `None`；“带着‘没做成’回去”是函数立刻返回 `None`。

```rust
// Rust —— 同一条链：先用 and_then 和 filter，再用 ?
use std::collections::HashMap;

struct User {
    age: Option<u8>,
}

fn adult_age(users: &HashMap<&str, User>, key: &str) -> Option<u8> {
    users.get(key)                      // Option<&User>：有这个 key 对应的用户吗？
        .and_then(|user| user.age)      // Option<u8>：闭包返回的是一个 Option，所以不会套成两层
        .filter(|&age| age >= 18)       // Option<u8>：条件成立才留下值
}

fn adult_age_with_q(users: &HashMap<&str, User>, key: &str) -> Option<u8> {
    let user = users.get(key)?;      // None：在这里直接让函数返回 None
    let age = user.age?;             // None：在这里直接让函数返回 None
    if age < 18 {
        return None;                 // 条件判断还是普通的 `if`
    }
    Some(age)
}

fn main() {
    let mut users = HashMap::new();
    users.insert("ada", User { age: Some(36) });
    users.insert("kid", User { age: Some(9) });
    users.insert("grace", User { age: None });
    println!("{:?}", adult_age(&users, "ada"));     // Some(36)
    println!("{:?}", adult_age(&users, "kid"));     // None —— 年龄是有的，但 filter 没让它通过
    println!("{:?}", adult_age(&users, "grace"));   // None —— 没有年龄，所以 filter 根本不会运行
    println!("{:?}", adult_age(&users, "nobody"));  // None —— 没有这个用户，所以 get() 后面的都不会运行
    for key in ["ada", "kid", "grace", "nobody"] {
        println!("{} {:?}", key, adult_age_with_q(&users, key));   // 先是 ada Some(36)，然后 kid、grace、nobody 都是 None
    }

    let count: Option<u32> = None;
    println!("{}", count.map_or("Empty".to_string(), |n| format!("Items: {n}")));   // Empty —— 一个默认值，加一个函数
    println!("{:?}", Some(10).zip(Some(20)));   // Some((10, 20)) —— zip 把两个值配成一对，两个都得有
    println!("{:?}", count.zip(Some(20)));      // None —— 缺了一个，整对就是 None
}
```

上面这段 Rust 代码做的事：`HashMap` 里存着同样三个人，年龄的类型是 `Option<u8>`。`adult_age` 把三步串成一条链：`users.get(key)` 找人，得到 `Option<&User>`；`and_then` 接着取年龄，闭包 `|user| user.age` 返回的本身就是一个 `Option`，所以不会套成两层；`filter` 只在条件成立时才留下值，`|&age| age >= 18` 里的 `&age` 意思是“传进来的是一个引用，把引用指着的那个数取出来，叫它 `age`”。打印出来的四个结果依次是 `Some(36)`、`None`、`None`、`None`。`adult_age_with_q` 用 `?` 写同样的逻辑，两个 `?` 各管一步。最后三行演示 `map_or`（盒子里有值，就把函数用在它身上；是 `None`，就用默认值 `"Empty"`）和 `zip`（把两个 `Option` 配成一对，两个都有值才是 `Some`）。

在 `None` 上什么都不会运行：`and_then` 和 `filter` 原样把它传下去，就像 JavaScript 里的 `?.`。区别在于，编译器逼你从一个 `Option` 开始（`HashMap::get` 返回的就是它，第 5 章），并且在最后处理它。`?` 替你写好了提前返回：如果 `Option` 是 `Some`，你拿到里面的值；如果是 `None`，函数立刻返回 `None`。它只在返回类型是 `Option` 的函数里有效——在什么都不返回的 `main` 里，像 `let value = saved?;` 这样的一行是编译错误（`E0277`）。当一个 `None` 就该结束函数时，用 `?`；当你想让一串步骤读起来像一个表达式时，用组合方法。在 `map_or` 里，默认值和函数的结果必须是同一种类型，所以要写 `"Empty".to_string()`。`ok_or` 把一个 `None` 变成一个错误值，也就是一个 `Result`；第 9 章讲那个类型和它上面的 `?`。

### 生产代码里不要写 `unwrap()`

> **📖 名词解释**
> - **崩溃（panic）**：程序运行到某一行时自己停下来，报告“出事了”，后面的代码都不再执行。
> - **生产代码（production code）**：真正交给用户用的程序。和它相对的是测试、练习和书里的小例子。

`unwrap()` 把值交给你，否则就崩溃：碰上 `None`，它就 panic。`expect("…")` 是同样的崩溃，只是带着你自己写的消息。两者在测试和小例子里都没问题；在生产代码里，它们和上面不带 `?.` 的 `order.user.name` 是同一场赌博。优先用 `match`、`if let`、`?` 或者组合方法。虽然名字里也有 `unwrap`，`unwrap_or`、`unwrap_or_default` 和 `unwrap_or_else` 从不 panic：它们改为返回一个默认值。

### 速查表：穷尽匹配与空值安全

| 情况 | JavaScript / TypeScript | Rust |
|---|---|---|
| 把每种情况都写全 | `switch`；只有加上 `never` 技巧才算完整 | `match`；由编译器检查（`E0004`） |
| 兜底分支 | `default: …` | `_ => …`（会把检查关掉） |
| 没有值就用备用的 | `a ?? fallback` | `opt.unwrap_or(fallback)` |
| 没有值就用备用的，但带着假值陷阱 | `a \|\| fallback` | 没有对应写法：没有假值 |
| 默认值加一个函数 | `a !== undefined ? f(a) : d` | `opt.map_or(d, f)` |
| 条件成立才保留 | `a !== undefined && f(a) ? a : undefined` | `opt.filter(f)` |
| 没有值就提前返回 | `if (a === undefined) return undefined;` | `let a = opt?;` |
| 没有值就崩溃 | 在 `undefined` 上写 `a.b` | `opt.unwrap()` |

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 解释了 `&self` 和 `&User` 里的 `&`；[第 9 章 — 错误处理](ch09-error-handling.md) 介绍了 `Result`。

***
