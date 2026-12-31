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

### 进阶：再多几个组合方法：`or`、`is_some_and` 和 `unwrap_or_else`

前面 `adult_age` 那条链只有三步。真实的查找常常更长。举个例子：先看用户自己设了一项设置没有。没设，再用程序自带的默认值。找到了，还要把文字变成数字。变出来以后，还得检查它合不合法。这一节给链条添三个新工具，先打个比方。

> **📖 名词解释**（这一节的新工具）
> - **`or`**：左边的盒子有值，就用左边的。左边是 `None`，才改用右边给的盒子。读作“或者”。
> - **`Result`**：另一种“两选一”的盒子。成功写作 `Ok(值)`，失败写作 `Err(原因)`。前面讲组合方法那一节的名词表提过它，第 9 章细讲。
> - **`.ok()`**：把一个 `Result` 变成 `Option` 的方法。成功（`Ok`）变成 `Some`，失败（`Err`）变成 `None`。失败的原因被丢掉。
> - **`is_some_and`**：问一句“盒子有值，而且里面的值满足条件吗？”答案只会是 `true` 或 `false`。
> - **`unwrap_or_else`**：和 `unwrap_or` 一样给出默认值。区别是默认值由一个闭包现算，而且只在盒子是 `None` 时才算。`else` 读作“否则”。
> - **`u32`**：比 `u8` 大得多的整数类型，同样只能装 0 和正整数。

> **💡 生活比喻**
> 放学回家，你发现忘了带钥匙。先摸自己的口袋，没有。再翻书包，也没有。最后才去敲邻居家的门，问他们那儿有没有留一把备用钥匙。注意顺序：口袋里要是摸到了钥匙，哪怕它是一把早就开不了门的旧钥匙，你也不会再去翻书包。你已经“找到了”，只是它不管用。
>
> 现实里，发现钥匙不管用，你多半会回头再翻书包。程序不会这样。`or` 只看左边的盒子空不空，空了才换右边的。
>
> 对应到程序里：
> - 口袋是你自己改过的设置，程序里叫 `mine`（我的）。
> - 书包是程序自带的默认值，程序里叫 `defaults`（默认值）。
> - 先摸口袋、再翻书包，就是 `or`：左边空了才用右边。
> - 摸到的钥匙打不开门，是查到了设置，它却不能用。变不成数字的，`and_then` 把它变成 `None`。不是正数的，`filter` 把它变成 `None`。
> - 口袋、书包都没钥匙，或者钥匙打不开门，最后都是去敲邻居家的门。这对应 `unwrap_or_else`：盒子是 `None`，才去现算一个默认值。不管是没找到，还是被上一步变成了 `None`，都算。

先看 JavaScript 的写法。两段接起来是一个程序。

```js
// JavaScript —— 先找到设置项，再把它变成数字：每一步都要判断“有没有”
const mine = { port: "8080", retries: "abc" };                     // 用户自己设的
const defaults = { port: "3000", retries: "3", timeout: "60" };    // 程序自带的默认值

function numberSetting(name) {
  const text = mine[name] ?? defaults[name];       // 用户没设，就用默认值
  if (text === undefined) return undefined;        // 两处都没有
  const number = Number(text);                     // 把文字变成数字；变不成就是 NaN
  if (Number.isInteger(number) && number > 0) return number;   // 是正整数才算找到
  return undefined;                                // 不是数字，或者不是正数
}
```

上面这段 JavaScript 代码做的事：`mine` 是用户自己设的设置。`defaults` 是程序自带的默认值。两边都是对象。`mine[name]` 是按名字取 `mine` 里的字段。`name` 是 `"port"` 时，它就相当于 `mine.port`。函数 `numberSetting`（查设置里的数字）分三步：

- 第一步，找文字。`mine[name] ?? defaults[name]` 先看用户设了没有。`??` 前面讲过，左边是 `null` 或 `undefined` 才用右边。两处都没有，就返回 `undefined`。
- 第二步，把文字变成数字。`Number(text)` 变不出来时，得到的是 `NaN`。它的意思是“不是一个数”，第 1 章讲过。
- 第三步，检查。`Number.isInteger(number)` 问“是整数吗”。`&&` 读作“并且”。两个都成立，才把这个数交回去。不然就返回 `undefined`。

```js
// JavaScript —— 用一用 numberSetting，再看“右边什么时候才算”
for (const name of ["port", "retries", "timeout", "host"]) {
  console.log(name, numberSetting(name));          // port 8080，retries undefined，timeout 60，host undefined
}
const port = numberSetting("port");
console.log(port !== undefined && port > 1024);   // true —— 有值，而且条件也成立
function defaultPort() {
  console.log("computing the default");            // 被调用时先打印这一句
  return 3000;
}
console.log(port ?? defaultPort());                // 8080 —— port 有值，右边根本没运行
console.log(numberSetting("host") ?? defaultPort());   // computing the default，然后是 3000
```

上面这段 JavaScript 代码做的事：`for (const name of […])` 把方括号里的四个名字一个一个拿出来。每拿一个，就把花括号里的代码跑一遍。`console.log(name, numberSetting(name))` 一次打印两样东西，中间隔一个空格。四次的结果：

- `port`（端口，程序通过网络和别的程序联系时用的数字编号）：用户设了 `"8080"`，得到 `8080`。
- `retries`（重试次数）：用户设了 `"abc"`，它不是数字，得到 `undefined`。默认值没派上用场，因为用户确实设了这一项。
- `timeout`（超时）：用户没设，用默认值 `"60"`，得到 `60`。
- `host`（主机）：两处都没有，得到 `undefined`。

后面几行讲另一件事。`!==` 是 `===` 的反面，读作“不等于”。`port !== undefined && port > 1024` 读作“`port` 有值，并且大于 1024”。`port` 是 `8080`，所以打印 `true`。`defaultPort`（默认端口）是一个函数。被调用时，它先打印一句 `computing the default`（算一下默认值），再交出 `3000`。`port ?? defaultPort()` 里 `port` 有值，右边根本没运行，只打印 `8080`。到了 `numberSetting("host") ?? defaultPort()`，左边是 `undefined`，右边才运行。于是先打印 `computing the default`，再打印 `3000`。Rust 把同样的步骤写成一条链。想亲手试，就把这一章后面的 Rust 例子换进 `hello` 项目的 `src/main.rs`。然后在 `hello` 文件夹里运行 `cargo run`。换之前先切英文输入法。

```rust
// Rust —— 同一条链：or 找备用的，and_then 做转换，filter 做检查
use std::collections::HashMap;
fn main() {
    let mine = HashMap::from([("port", "8080"), ("retries", "abc")]);              // 用户自己设的
    let defaults = HashMap::from([("port", "3000"), ("retries", "3"), ("timeout", "60")]);   // 程序自带的默认值
    for name in ["port", "retries", "timeout", "host"] {
        let setting = mine.get(name).or(defaults.get(name))       // 先查用户设的；没设才用默认值
            .and_then(|text| text.parse::<u32>().ok())            // 文字变成了数字，或者变成 None
            .filter(|&number| number > 0);                        // 只留下正数
        println!("{} {:?}", name, setting);                       // port Some(8080)，retries None，timeout Some(60)，host None
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号把第一行注释算在里面。为了省地方，`use` 和 `main` 之间没空行：

- 第 2 行用 `use` 请来 `HashMap`。第 4、5 行造两张表。`HashMap::from([…])` 用一串“键, 值”对子直接造表，第 5 章用过。它和前面先 `new` 再 `insert` 是一回事。
- 第 6 行的 `for` 把四个名字一个一个交给 `name`。
- 第 7 行是第一步，找文字。`mine.get(name)` 先查用户设的。`.or(defaults.get(name))` 在左边是 `None` 时，才换成右边的盒子。
- 第 8 行是第二步，把文字变成数字。`parse` 变不成时交回的是 `Err`。`.ok()` 把 `Err` 变成 `None`，把 `Ok` 变成 `Some`。所以 `"abc"` 到这里就成了 `None`。
- 第 9 行是第三步，检查。`.filter(…)` 只留下正数。`|&number|` 的写法前面见过：把引用指着的数取出来，叫它 `number`。
- 第 10 行打印名字和结果。有的编辑器会把第 7 行的类型显示成 `Option<&&str>`，带着两个 `&`。别害怕。表里存的本来就是借来的文字 `&str`，`get` 又把它借出去一次。这是固定写法，照着抄就行。

和 JavaScript 那段一一对应。运行 `cargo run`，打印 `port Some(8080)`、`retries None`、`timeout Some(60)`、`host None`。`retries` 那一行要留意。用户确实设了它，只是设成了 `"abc"`。所以 `or` 没有去看默认值，第 8 行又把它变成了 `None`。这就是比喻里“摸到了旧钥匙，就不翻书包”。再看另外两个工具，JavaScript 那段的后几行，Rust 这样写：

```rust
// Rust —— 两种给默认值的写法：unwrap_or 先算，unwrap_or_else 后算
fn default_port() -> u32 {
    println!("computing the default");   // 被调用时先打印这一句
    3000
}
fn main() {
    let port: Option<u32> = Some(8080);   // 当作是刚查到的 port
    println!("{}", port.is_some_and(|number| number > 1024));   // true —— 有值，而且条件也成立
    println!("{}", port.unwrap_or(default_port()));             // computing the default，然后是 8080
    println!("{}", port.unwrap_or_else(|| default_port()));     // 8080 —— 是 Some，闭包根本没运行
}
```

上面这段 Rust 代码做的事：`default_port` 是一个函数。被调用时，它先打印一句，再交出 `3000`。第 4 行只有一个 `3000`，没写分号。这是第 4 章讲的“代码能算出一个值”：算出的值就是交回去的。`main` 里的 `port` 本该是刚查到的 `port`。这里为了看清后面几行，直接写成 `Some(8080)`。逐行看：

- 第 8 行 `port.is_some_and(|number| number > 1024)` 问一句：“`port` 里有值，并且大于 1024 吗？”有，所以打印 `true`。盒子是 `None` 时，它不运行闭包，直接答 `false`。注意闭包里没有 `&`：`filter` 交给闭包的是引用，`is_some_and` 交给闭包的是数本身。写成了 `|&number|`，编译器会提示 `consider removing & from the pattern`（考虑把 `&` 去掉）。
- 第 9 行 `unwrap_or(default_port())`。括号里的 `default_port()` 带着括号，所以它先被调用。屏幕上先出现 `computing the default`。然后程序才发现 `port` 里有值，默认值用不上，打印 `8080`。默认值白算了一遍。
- 第 10 行 `unwrap_or_else(|| default_port())`。括号里交的是一个闭包 `|| default_port()`。两条竖线中间什么都没有，意思是这个闭包不用交参数。它只在盒子是 `None` 时才运行。`port` 是 `Some`，所以这一行只打印 `8080`。`unwrap_or_else` 对应比喻里去敲邻居家的门。这一行 `port` 有值，所以没敲。

把第 7 行的 `Some(8080)` 改成 `None`，再运行一次。第 8 行变成 `false`。第 9、10 两行都是先打印 `computing the default`，再打印 `3000`。第 10 行这时才像 JavaScript 里 `numberSetting("host") ?? defaultPort()` 那一行。这里有四件事要记住：

- **`and_then` 和 `map` 的区别，看闭包交回什么。** `map` 的闭包交回一个普通的值。`and_then` 的闭包交回的本身就是一个 `Option`。它直接取代外面那一层，不会变成盒子套盒子。一步“可能没有结果”的转换，比如 `parse`，就用 `and_then`。别忘了 `.ok()`。`parse` 交回的是 `Result`，`.ok()` 才把它变成 `Option`。
- **`or` 和 `??` 一样，左边没有才用右边。** 它和前面讲的 `unwrap_or` 都像 `??`，区别在右边。`or` 的右边是一个盒子，`unwrap_or` 的右边是一个普通的值。JavaScript 的 `??` 两边都可能是空，所以更像 `or`。而且左边有值就一定用左边的。哪怕那个值接着就被 `filter` 否掉了，也不会回头去用右边的。`retries` 那一行就是这样。
- **`is_some_and` 只回答 `true` 或 `false`。** 盒子是 `None` 时直接得 `false`，闭包不会运行。
- **JavaScript 的 `??` 用到右边时才算右边。** Rust 的 `unwrap_or` 和 `or` 是先把括号里的东西算出来再说。默认值算起来很费事的时候，改用 `unwrap_or_else` 或者 `or_else`。它们收一个闭包，只在 `None` 时才运行。

### 进阶：没有，也是一种错误：`ok_or` 和 `zip`

前面处理 `None` 的办法有两种。一种是给它配一个默认值，比如 `unwrap_or`、`map_or`。另一种是把 `None` 接着往外交，比如 `?` 和 `and_then`。可有些值缺不得。缺了的时候，不该悄悄换一个顶上。也不该只交回一个 `None`。应该让调用的人知道：“这里出了问题，缺的是什么。”先打个比方。

> **📖 名词解释**（这一节的新面孔）
> - **`Result<T, E>`**：装着“一次操作的结果”的盒子，只有两种情况。成功写作 `Ok(值)`，失败写作 `Err(错误)`。`T` 是成功值的类型，`E` 是错误的类型。它也是一个枚举，第 9 章会细讲。
> - **`ok_or`**：把 `Option` 变成 `Result` 的方法。`Some(值)` 变成 `Ok(值)`，`None` 变成 `Err(你给的理由)`。
> - **`throw`、`new Error(…)`、`try` / `catch`**：JavaScript 报告和接住出错的写法，第 1 章见过。`throw new Error("一句话")` 是抛出一个带着这句话的错误，函数在那一行当场停下。`try` 里放着可能出错的代码，出了错就跳进 `catch`。

> **💡 生活比喻**
> 你问图书馆管理员有没有某一本书。管理员耸耸肩说“没有”。你知道了就行，不算什么事故。可要是这是老师布置作业必读的那一本，“没有”就得换一种说法。管理员给你开一张正式的说明单，写明“这本书馆里没有”。你拿着它去跟老师交代。
>
> 对应到程序里：耸肩是 `None`，意思是“没有，不算事故”。说明单是 `Err`。单子上写的话，就是你交给 `ok_or` 的理由。`ok_or` 做的事，是在盒子空着的时候，把耸肩换成一张说明单。

```js
// JavaScript —— 缺了必需的值：throw 一个带着说明的错误
const sizes = { width: 3, height: 4 };
const partial = { width: 3 };                           // 缺了 height

function area(shape) {
  if (shape.width === undefined) throw new Error("width is missing");    // 缺了就抛出错误，函数在这一行停下
  if (shape.height === undefined) throw new Error("height is missing");
  return shape.width * shape.height;
}
```

这一段和下一段接起来是一个程序。先看 JavaScript 怎样报告“缺了东西”。上面这段 JavaScript 代码做的事：`sizes`（尺寸）和 `partial`（缺了一项的）是两个对象。它们本该各记着一个长方形的宽 `width` 和高 `height`。`partial` 缺了高。函数 `area`（面积）先检查宽：`shape.width === undefined`，读作“`shape` 的 `width` 是 `undefined`”。成立就执行 `throw new Error("width is missing")`，意思是“缺了宽度”。函数在那一行当场停下，后面的代码一行也不运行。

```js
// JavaScript —— 用 try / catch 接住错误
console.log(area(sizes));        // 12
try {
  area(partial);                 // 这里会 throw：area 当场停下，try 里剩下的代码被跳过
} catch (error) {
  console.log("problem: " + error.message);   // problem: height is missing
}
```

上面这段 JavaScript 代码做的事：调用 `area(sizes)` 时什么都不缺，打印 `12`。调用 `area(partial)` 时缺了高，函数在第二个 `if` 那里停下。因为这个调用写在 `try` 里，程序跳进了 `catch`。括号里的 `error` 就是接住的错误，`error.message` 是里面的那句话。于是打印 `problem: height is missing`，意思是“出问题了：缺了高度”。要是不写 `try` / `catch`，错误没人接住，程序就报错停下。Rust 不用 `throw` 传这种错。它把“缺了值”变成一个普通的值，交回给调用的人。这个值就是 `Result`。只缺一样东西的时候，用 `ok_or`：

```rust
// Rust —— 只缺一样东西时：用 ok_or 把 None 变成带着说明的 Err
use std::collections::HashMap;

fn width_of(material: &HashMap<&str, i32>) -> Result<i32, String> {
    material.get("width").copied().ok_or(String::from("width is missing"))   // Option<i32> → Result<i32, String>
}

fn main() {
    let sizes = HashMap::from([("width", 3), ("height", 4)]);
    println!("{:?}", width_of(&sizes));             // Ok(3) —— 有宽度
    println!("{:?}", width_of(&HashMap::new()));    // Err("width is missing") —— 空表，没有宽度
}
```

上面这段 Rust 代码做的事：`width_of`（查出宽度）收一张表。表的键是文字，值是 `i32`。它的返回类型是 `Result<i32, String>`。读作“要么是一个 `i32`，要么是一段说明出了什么事的文字”。逐行看：

- 第 5 行 `material.get("width")` 查宽度，交回来的是 `Option<&i32>`。有宽度，就是指着那个数的引用。`.copied()` 把那个数复制一份，得到 `Option<i32>`。第 6 章讲过它。
- 第 5 行接着的 `.ok_or(…)` 是新东西。盒子里有值，它就把值装进 `Ok`。盒子是 `None`，它就交出 `Err(理由)`。理由就是你写在括号里的那句话。`width is missing` 是“缺了宽度”。
- 第 9 行造一张有宽度的表。第 10 行拿它调用 `width_of`，打印 `Ok(3)`：`ok_or` 原封不动地把 3 装进 `Ok`。
- 第 11 行拿一张空表调用它。`HashMap::new()` 造出来的表什么都没有。`get` 交回 `None`，`ok_or` 把它换成一张说明单，打印 `Err("width is missing")`。`{:?}` 把 `Ok` 和 `Err` 原样打印出来。
- 缺的不止一样时，要用 `zip` 把两个盒子配成一对。前面讲过它：两个都有值才是 `Some`。

```rust
// Rust —— 两样都缺不得：zip 配成一对，再交回 Ok 或 Err
fn area(width: Option<i32>, height: Option<i32>) -> Result<i32, String> {
    match width.zip(height) {
        Some((width, height)) => Ok(width * height),              // 两个都有：成功
        None => Err(String::from("width or height is missing")),  // 缺了任何一个：失败
    }
}

fn main() {
    println!("{:?}", area(Some(3), Some(4)));   // Ok(12)
    println!("{:?}", area(Some(3), None));      // Err("width or height is missing")
}
```

上面这段 Rust 代码做的事：长方形的面积要宽和高相乘，缺哪个都算不出来。`area` 收两个盒子：可能的宽度，可能的高度。返回类型还是 `Result<i32, String>`。逐行看：

- 第 3 行 `width.zip(height)` 把两个盒子配成一对。两个都有，得到 `Some((width, height))`。缺任何一个，得到 `None`。
- 第 4 行 `match` 的第一个分支接住 `Some`。两个都有，就交出 `Ok(width * height)`，成功。
- 第 5 行接住 `None`。缺了任何一个，就交出 `Err(…)`，括号里是你写的说明。`width or height is missing` 是“缺了宽度或高度”。
- 第 9、10 行各调用一次。第一次打印 `Ok(12)`。第二次打印 `Err("width or height is missing")`。`Err` 只是一个值，`main` 接住它，程序照常结束，不会报错停下。

`match` 写在 `Result` 上，和写在 `Option` 上一样：两种情况都要写。真用的时候，两个盒子常常是两次查表的结果。想改成查表，不能只改 `match` 那一行，函数头和调用也得改。文件开头加上 `use std::collections::HashMap;`，和上一段一样。函数头换成 `fn area(material: &HashMap<&str, i32>) -> Result<i32, String> {`。第 3 行换成 `match material.get("width").copied().zip(material.get("height").copied()) {`。`main` 里先造表：`let sizes = HashMap::from([("width", 3), ("height", 4)]);`。调用时把两个盒子换成一张表：`area(&sizes)`。三件事要点出来：

- **`Option` 和 `Result` 的分工。** “没有”是正常情况之一，比如用户没填昵称，就用 `Option`。“没有”说明出了问题，而且要说清为什么，比如作业要用的书竟然没有，就用 `Result`。`ok_or` 是从前一种走到后一种的桥。
- **`Result` 也是枚举，`match` 它同样必须写全。** 只写 `Ok` 分支、不写 `Err` 分支，编译器一样报 `E0004`。本章前面的 `?` 也能写在 `Result` 后面，让它替你返回 `Err`。那部分留给第 9 章。
- **理由是先造出来的。** `ok_or(理由)` 和 `unwrap_or` 的默认值一样，哪怕盒子不空，理由也先造好了。理由要花工夫拼的时候，改用 `ok_or_else(闭包)`。它只在 `None` 时才运行闭包，和 `unwrap_or_else` 是一个道理。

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

***

## 进阶：这一章常见的两个错误

这一章的代码不难读，可是有两个错几乎人人都会遇到一次。错误一是该用 `and_then` 的地方用了 `map`。错误二是随手在 `main` 里写了一个 `?`。看报错还是只看三处。`error:` 那行是结论。`-->` 那行是地点。代码下面的箭头指出位置。

下面两段是写错的代码，看它错在哪就行。想亲眼看报错，照下面四步做。第一步，把输入法切到英文：按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。第二步，用编辑器打开 `hello` 项目里的 `src/main.rs`，把里面的内容全删掉，换成这一段代码。第三步，在 `hello` 文件夹里的终端运行 `cargo run`，看报错。第四步，看完把它换下来，再换下一段。代码里的中文注释都可以不打，`❌` 也不用打。第一行注释自己占一行，不打的话，报错里的行号各减 1。

### 错误一：该用 `and_then` 的地方，用了 `map`

`port_of`（查出端口）收一段可能没有的文字，要把它变成端口号。`parse` 可能失败，交回的是一个 `Result`。闭包里的 `.ok()` 把它变成 `Option`。可外面用的是 `map`：

```rust,ignore
// Rust —— ❌ 闭包交回的是一个 Option，外面又用 map 包了一层
fn port_of(text: Option<&str>) -> Option<u16> {
    text.map(|text| text.parse::<u16>().ok())   // 闭包交回 Option<u16>，结果成了两层
}

fn main() {
    println!("{:?}", port_of(Some("8080")));
}
```

上面这段 Rust 代码做的事：返回类型是 `Option<u16>`。`u16` 是比 `u8` 大一号的整数类型，只能装 0 到 65535 之间的整数。端口号正好在这个范围里，所以常常用它。第 3 行用了 `map`。闭包里 `text.parse::<u16>().ok()` 交回的是一个 `Option<u16>`。可它编译不过。报错很长，只留下要紧的几行：

```text
error[E0308]: mismatched types
 --> src/main.rs:3:5
  |
2 | fn port_of(text: Option<&str>) -> Option<u16> {
  |                                   ----------- expected `Option<u16>` because of return type
3 |     text.map(|text| text.parse::<u16>().ok())   // 闭包交回 Option<u16>，结果成了两层
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Option<u16>`, found `Option<Option<u16>>`
```

按三处来看。书里抄下来的这段报错，下面叫“引文”。说的“报错第 N 行”，是从引文第一行往下数的，第一行算第 1 行。

- **结论**（报错第 1 行）：`mismatched types` 是“类型对不上”。
- **地点**（报错第 2 行）：`src/main.rs:3:5`，第 3 行。Windows 上这个路径写成 `src\main.rs`，斜杠的方向相反。
- **箭头**：报错第 5 行的 `-----` 画在第 2 行的返回类型 `Option<u16>` 下面。旁边那句是说：要的是 `Option<u16>`，因为返回类型写的就是它。报错第 7 行的 `^^^^^` 画在第 3 行整句话下面。旁边那句最重要：`expected` 是“要的是”，`found` 是“找到的是”。

为什么错：函数说好交回“一个可能有、也可能没有的 `u16`”。实际交回的却是“一个可能有、也可能没有的、可能有、也可能没有的 `u16`”。盒子套了盒子。原因在 `map`。它只是把闭包交回的东西原样装回去，不会替你把两层压成一层。引文到此为止，屏幕上后面还有几行说明和帮助，先不用读。更直白的改法是把 `map` 换成 `and_then`，因为闭包交回的本来就是一个 `Option`：

```rust
// Rust —— ✅ 改用 and_then：用闭包交回的 Option，取代外面那一层
fn port_of(text: Option<&str>) -> Option<u16> {
    text.and_then(|text| text.parse::<u16>().ok())   // 只有一层了
}

fn main() {
    println!("{:?} {:?}", port_of(Some("8080")), port_of(Some("example.com")));   // Some(8080) None
    println!("{:?}", Some("8080").map(|text| text.parse::<u16>().ok()).flatten());   // Some(8080) —— map 后面接 flatten 也行
}
```

上面这段 Rust 代码做的事：和写错的那段比，第 3 行的 `map` 换成了 `and_then`。`and_then` 用闭包交回的那个 `Option`，取代外面那一层，所以结果只有一层。运行 `cargo run`，打印两行。第一行 `Some(8080) None`：`"8080"` 变成了端口号，`"example.com"` 变不成数字，是 `None`。第 8 行是另一种改法，给 `map` 的结果接一个 `.flatten()`。它把套着的两层盒子压成一层，所以第二行是 `Some(8080)`。

### 错误二：在 `main` 里随手写了一个 `?`

查表的时候图省事，直接在 `main` 里写了一个 `?`：

```rust,ignore
// Rust —— ❌ main 不返回 Option，? 没有地方可以返回 None
use std::collections::HashMap;

fn main() {
    let ages = HashMap::from([("ada", 36)]);
    let age = ages.get("ada")?;      // 想直接拿到值；可 main 不返回 Option
    println!("{age}");
}
```

上面这段 Rust 代码做的事：`ages` 是一张表，记着 `ada` 36 岁。第 6 行 `ages.get("ada")?` 想直接拿到值。前面说过，`?` 只在返回 `Option` 的函数里有效。`main` 什么都不返回，所以编译不过。报错如下：

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:6:30
  |
4 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
5 |     let ages = HashMap::from([("ada", 36)]);
6 |     let age = ages.get("ada")?;      // 想直接拿到值；可 main 不返回 Option
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

按三处来看，数法同错误一：

- **结论**（报错第 1 行）：`?` 只能用在返回 `Result` 或 `Option` 的函数里。括号里那一串说的是“或者别的也行的类型”，先不用管。
- **地点**（报错第 2 行）：`src/main.rs:6:30`，第 6 行，`?` 所在的位置。
- **箭头**：报错第 5 行的 `---------` 画在 `fn main()` 下面。旁边那句是说：这个函数得返回 `Result` 或 `Option`，才能用 `?`。报错第 8 行的 `^` 指着 `?`。旁边那句是说：不能在返回 `()` 的函数里用 `?`。`()` 读作“空”，意思是“没有返回值”。

为什么错：`?` 的本事是“让函数立刻返回”。可 `main` 没有结果可以交回去，它无处可返。这个编号 `E0277`，前面讲 `?` 时提过一次。

怎样改：两种改法任选一种。第一种，留在 `main` 里，当场处理 `None`。前面学过的 `match`、`if let`、`unwrap_or` 都可以：

```rust
// Rust —— ✅ 留在 main 里：用 match 把两种情况都写出来
use std::collections::HashMap;

fn main() {
    let ages = HashMap::from([("ada", 36)]);
    match ages.get("ada") {
        Some(age) => println!("Ada is {age}"),           // Ada is 36
        None => println!("Ada is not in the table"),
    }
}
```

上面这段 Rust 代码做的事：`match` 把两种情况都写了出来。运行 `cargo run`，打印 `Ada is 36`（艾达 36 岁）。表里没有 `ada` 的话，会打印 `Ada is not in the table`（艾达不在表里）。第二种改法：把用到 `?` 的代码挪进一个返回 `Option` 的函数，再在 `main` 里处理它交回的结果。前面讲 `?` 时的 `adult_age_with_q` 就是这么写的，那里 `main` 用 `{:?}` 打印它交回的那个 `Option`。两个都试完，把 `src/main.rs` 换回原来那一行 `println!("Hello, world!");`。

***

## 进阶（选读）：`?` 的真面目，以及 `None` 占多大地方

读不懂可以先跳过，这一节不影响后面做题。这一章用到现在，`?` 和 `Option` 都带着一点神秘。`?` 凭什么能让函数返回？`None` 到底是什么？这一节掀开盖子看一眼。

> **📖 名词解释**（这一节的词）
> - **速记（shorthand）**：用几个简单的符号代替一长串话的记法。整理的时候再展开成原话。
> - **`size_of`**：标准库里的一个工具，告诉你某种类型的值占几个字节。字节是计算机量内存用的单位，第 3 章说过。写成 `size_of::<类型>()`。

### `?` 展开以后是什么

> **💡 生活比喻**
> 记者采访时用速记。本子上只写几个简单的符号。整理稿件时，再把每个符号展开成一句完整的话。`?` 就是 Rust 里的一个速记符号。你写一个问号。编译器把它展开成一段完整的 `match`。里面明明白白写着“是 `None` 就返回”。
>
> 对应到程序里：速记符号是 `?`。整理好的原话是 `match` 加 `return None`。记者是编译器。

下面两段程序做的事一模一样。第二段只是把 `?` 做的事，自己亲手写了出来。

```rust
// Rust —— 写法一：用 ?
fn double_with_q(age: Option<u8>) -> Option<u8> {
    let age = age?;      // age 是 None：函数在这一行返回 None
    Some(age * 2)        // 随便做点事：把数翻倍
}

fn main() {
    println!("{:?} {:?}", double_with_q(Some(36)), double_with_q(None));   // Some(72) None
}
```

上面这段 Rust 代码做的事：`double_with_q` 是用 `?` 写的翻倍函数。它收一个可能有、也可能没有的年龄。第 3 行的 `age?` 是这样工作的。盒子是 `Some`，就把里面的数交给新的 `age`，接着往下走。新的 `age` 和参数同名，这是第 3 章讲的遮蔽。盒子是 `None`，函数在这一行立刻返回 `None`。第 4 行把数翻倍，装进 `Some` 交回去。运行 `cargo run`，打印 `Some(72) None`。

```rust
// Rust —— 写法二：不用 ?，把 ? 做的事自己写出来
fn double_with_match(age: Option<u8>) -> Option<u8> {
    let age = match age {
        Some(age) => age,        // Some：把盒子里的值交出来
        None => return None,     // None：函数在这一行返回 None
    };
    Some(age * 2)
}

fn main() {
    println!("{:?} {:?}", double_with_match(Some(36)), double_with_match(None));   // Some(72) None
}
```

上面这段 Rust 代码做的事：`double_with_match` 是用 `match` 写的翻倍函数，收同样的东西。第 3 行到第 6 行是一个 `match`，算出来的值交给 `age`。是 `Some(age)`，就把盒子里的数交出来。是 `None`，就写一句 `return None`，函数在这一行立刻返回。第 6 行末尾有分号，因为 `let age = match … { … };` 是一句写完的话。后面的第 7 行和上一段一模一样。运行 `cargo run`，打印的还是 `Some(72) None`。

所以 `?` 没有任何魔法，它就是一段 `match`。`Some(值)` 就把值交出来接着往下走。`None` 就写一句 `return None`。在 `Option` 后面写 `?`，就只能在返回 `Option` 的函数里用，原因也在这里。展开出来的那句 `return None`，要求函数的返回类型就是 `Option`。因为 `None` 只是 `Option` 的一个变体，别的类型装不下它。前面 `adult_age_with_q` 里有两个 `?`，展开就是两段这样的 `match`。

### `None` 占多大地方

再看 `None` 是什么。`Option` 其实就是一个普通的枚举。第 6 章抄过它的定义：`enum Option<T> { None, Some(T) }`。`None` 不是 JavaScript 的 `null` 那样到处都能出现的特殊值。它只能待在 `Option` 里。它是这个枚举的一个变体，和 `Status::Active` 是一回事。那么一个 `Option` 的值占多大地方？先打个比方。

> **💡 生活比喻**
> 一个班的学生证号码从 1 号编到 50 号。0 号空着没人用。点名册上想记“这个人没带学生证”，直接写 0 号就行。不用另外加一栏写“有没有”。可要是号码从 0 号开始编，每一个号码都属于一个真实的学生。“没带”就没有现成的号码可用。只能多加一栏。
>
> 对应到程序里：
> - 前面说过，引用像一张指路牌。牌上写着东西放在哪儿，这个位置叫地址。第 7 章会讲。
> - 学生证的号码，就是引用的地址。“0 号空着”对应引用永远指着真实存在的东西，地址永远不为 0。
> - 地址 0 专门留给“哪儿都不指”。所以装引用的盒子，比如 `Option<&i32>`，它的 `None` 直接借用“地址是 0”。不多占地方。
> - `i32` 的 4 个字节不管怎么填，都是一个合法的整数。这相当于号码从 0 号编起。所以 `Option<i32>` 要多占一点地方，另记一笔“有没有”。

用标准库的 `size_of` 量一量：

```rust
// Rust —— None 占多大地方：装引用的盒子，借用“地址 0”这个用不着的值来表示 None
use std::mem::size_of;

fn main() {
    println!("{}", size_of::<i32>());            // 4
    println!("{}", size_of::<Option<i32>>());    // 8 —— 多出来的地方用来记“有没有”
    println!("{}", size_of::<&i32>());           // 8
    println!("{}", size_of::<Option<&i32>>());   // 8 —— 和引用一样大，None 不占额外的地方
}
```

上面这段 Rust 代码做的事：第 2 行用 `use` 请来量尺寸的工具。`::` 读作“里面的”，第 2 章讲过。`std::mem::size_of` 就是 std 里面的 mem 里面的 size_of。`size_of::<i32>()` 读作“`i32` 这种类型的值占几个字节”。尖括号里写类型，和前面 `parse::<u32>()` 里一样。`parse` 是值后面的方法，所以前面有一个点。`size_of` 不属于哪个值，是 std 里的一个函数，所以前面没有点。在 64 位电脑上，打印的是 `4`、`8`、`8`、`8`。你的电脑多半也是 64 位的。逐行看：

- 第 5 行：`i32` 占 4 个字节。
- 第 6 行：`Option<i32>` 占 8 个。`i32` 的 4 个字节不管怎么填，都是一个合法的整数。没有一个空着的填法可以拿来表示 `None`，所以要多带一份记录。这就是比喻里“号码从 0 号编起”。
- 第 7 行：`&i32` 这种引用占 8 个。
- 第 8 行：`Option<&i32>` 也占 8 个，和引用一样大。`None` 不占额外的地方，这就是“0 号空着”。这是 Rust 明文保证的：`T` 是引用这类类型时，`Option<T>` 和 `T` 占的地方一样大。别的类型占多大，不用去记。

> 📌 **另请参阅：** [第 7 章 — 所有权与借用](ch07-ownership-and-borrowing.md) 解释了 `&self` 和 `&User` 里的 `&`；[第 9 章 — 错误处理](ch09-error-handling.md) 介绍了 `Result`。

***

## 进阶：两道练习

下面两道题都用这一章讲过的 `Option` 和 `Result`。两道题共用 `hello` 项目。先做准备。看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，意思是“现在可以输入了”。它的最后要是 `hello`。不是的话，先输入 `cd hello`。找不到 `hello` 在哪？用文件资源管理器打开它，在地址栏输入 `powershell`，按回车。第 2 章讲过。抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。然后用编辑器打开 `hello` 项目里的 `src/main.rs`，下面每道题都把它整个换掉。代码里的中文说明可以不打。第一行注释不打的话，下面说的行号各减 1。

<details>
<summary><strong>🏋️ 练习一：层层查找一个端口设置</strong>（点击展开）</summary>

**挑战**：一项设置可能记在两张表里。一张是用户自己改过的 `user`，一张是程序自带的 `defaults`。写一个函数 `port_setting`。它先查 `user`，查不到再查 `defaults`。找到的文字要变成一个端口号，类型是 `u16`，而且必须大于 0。两处都查不到，或者文字不合法，结果就是 `None`。再写一个函数 `port_or_default`。它调用 `port_setting`。结果是 `None`，就用 `8080`。`setting` 是“设置”，`port` 是“端口”，`default` 是“默认值”。

1. 把 `src/main.rs` 换成下面两段接起来的样子，中间空一行。把三处 `/* (1) */` 这样的空位换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位。把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。

```rust,ignore
// Rust —— 第一段：查设置的函数。两处空位要你填
use std::collections::HashMap;

fn port_setting(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> Option<u16> {
    user.get(name)                                   // 先查用户自己设的
        .or(/* (1) */)                               // 用户没设，就改查默认值 defaults
        .and_then(|text| text.parse::<u16>().ok())   // 把文字变成数字；变不成就是 None
        .filter(/* (2) */)                           // 只留下大于 0 的数
}
```

```rust,ignore
// Rust —— 第二段：给默认值的函数，再加 main。一处空位要你填
fn port_or_default(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> u16 {
    /* (3) */                                        // 调用 port_setting，是 None 就用 8080
}
fn main() {
    let user = HashMap::from([("port", "abc"), ("timeout", "30")]);
    let defaults = HashMap::from([("port", "8080"), ("timeout", "60"), ("retries", "3")]);
    for name in ["port", "timeout", "retries", "host"] {
        println!("{} {:?}", name, port_setting(&user, &defaults, name));
    }
    println!("host: {}", port_or_default(&user, &defaults, "host"));
}
```

2. 先看懂两段。`port_setting` 的返回类型是 `Option<u16>`：可能查到端口，也可能没有。第一段的空位有两处：第 6 行和第 8 行。第二段第 6、7 行造两张表。用户设了 `port` 为 `"abc"`，`timeout` 为 `"30"`。默认值有三项。第二段第 8 行的 `for` 把四个名字各查一次。第二段最后一行调用 `port_or_default`。它的空位在第二段第 3 行。
3. 提示，分三处：
   - **(1)** 给代码。写 `defaults.get(name)`。前面“再多几个组合方法”那一节的第一段 Rust 程序，第 7 行就是这么接的。
   - **(2)** 想一想再写。这里要填一个闭包，回答 `true` 或 `false`。想想前面那段程序的 `.filter(…)` 里是怎么写的：先把引用指着的数取出来，再比较。这里把名字换成 `port`，条件是大于 0。
   - **(3)** 给代码。写 `port_setting(user, defaults, name).unwrap_or(8080)`。空位后面没有分号。函数靠这一行交回值，交回去的那一行不加分号，第 4 章讲过。
4. 运行 `cargo run`。应该打印五行，依次是 `port None`、`timeout Some(30)`、`retries Some(3)`、`host None`、`host: 8080`。
5. 想一想：`port` 为什么是 `None`，而不是默认值 `8080`？
6. 做错了会看到什么。(3) 忘了接 `.unwrap_or(8080)`，只写了 `port_setting(user, defaults, name)`。编译器报 `error[E0308]: mismatched types`，前面“常见错误”的错误一见过它。箭头那行说的是：要的是 `u16`，找到的是 `Option<u16>`。函数说好交回一个 `u16`，交回来的却是一个盒子。把 `.unwrap_or(8080)` 接上，再运行。
7. 再想一想：把第二段第 6 行用户表里的 `"abc"` 换成 `"0"`。运行 `cargo run`，`port` 那一行是什么？看完换回来。

<details>
<summary>🔑 参考答案</summary>

(1) 填 `defaults.get(name)`。(2) 填 `|&port| port > 0`。(3) 填 `port_setting(user, defaults, name).unwrap_or(8080)`。第二段的 `main` 不用动。第一段填好是这样：

```rust
// Rust —— 参考答案：查设置的函数
use std::collections::HashMap;

fn port_setting(user: &HashMap<&str, &str>, defaults: &HashMap<&str, &str>, name: &str) -> Option<u16> {
    user.get(name)                                   // Option<&&str>
        .or(defaults.get(name))                      // 用户没设，就用默认值
        .and_then(|text| text.parse::<u16>().ok())   // 文字变成了数字，或者变成 None
        .filter(|&port| port > 0)                    // 0 不算端口号
}
```

第 5 步：用户确实设置了 `port`。`or` 看到左边有值，就不会去看默认值。接着 `"abc"` 变不成数字，整条链就成了 `None`。这里故意不退回到默认值。“用户填错了”和“用户没填”是两回事。悄悄换成默认值，用户会以为自己的设置生效了。第 7 步：还是 `port None`。`0` 能变成数字，可它不大于 0，被 `filter` 挡掉了。

**关键要点**：`or` 只看左边的盒子是不是空的，不管里面的值合不合法。一层层查找时，把“有没有”交给 `or`。把“合不合法”交给 `and_then` 和 `filter`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：缺了，就说清缺了哪一样</strong>（点击展开）</summary>

**挑战**：前面算面积的 `area` 只会说“缺了宽度或高度”。这一题把它改准：缺哪一项，就在说明里写缺了哪一项。两项都有，交回面积。

1. 还是在 `hello` 项目里做。把 `src/main.rs` 换成下面两段接起来的样子，中间空一行。把两处空位换成真正的代码。

```rust,ignore
// Rust —— 第一段：area 函数。两处空位要你填
fn area(width: Option<i32>, height: Option<i32>) -> Result<i32, String> {
    let width = match width.ok_or(String::from("width is missing")) {
        Ok(width) => width,
        Err(message) => return Err(message),     // 没有宽度：把说明原样交回去
    };
    let height = match height./* (1) */ {
        Ok(height) => height,
        Err(message) => /* (2) */,               // 没有高度
    };
    Ok(width * height)
}
```

```rust,ignore
// Rust —— 第二段：main
fn main() {
    println!("{:?}", area(Some(3), Some(4)));   // Ok(12)
    println!("{:?}", area(Some(3), None));      // Err("height is missing")
    println!("{:?}", area(None, Some(4)));      // Err("width is missing")
}
```

2. 先看懂第一段。它和前面的 `area` 不一样，不用 `zip` 了。宽度单独查一次，高度单独查一次。第 3 行到第 6 行是第一段 `match`。第 3 行 `width.ok_or(…)` 把可能的宽度变成一个 `Result`。有宽度就是 `Ok`，里面装着宽度。没有就是 `Err`，里面装着说明。`match` 的两个分支：是 `Ok(width)`，就把宽度交给新的 `width`，接着往下算。新的 `width` 和参数同名，是第 3 章讲的遮蔽。是 `Err(message)`，就把说明原样交回去：`return Err(message)`。函数在这一行停下。第 7 行到第 10 行是第二段 `match`，管高度。它和第一段长得一样，只是留了两处空位。
3. 提示，分两处：
   - **(1)** 给代码。写 `ok_or(String::from("height is missing"))`。和第 3 行括号里的写法一样，只把 `width` 换成 `height`。
   - **(2)** 想一想再写。没有高度该怎么办？看第 5 行，上一段 `match` 的 `Err` 分支是怎么写的。照着写。
4. 运行 `cargo run`。应该打印三行：`Ok(12)`、`Err("height is missing")`、`Err("width is missing")`。`width is missing` 是“缺了宽度”，`height is missing` 是“缺了高度”。
5. 做错了会看到什么。把第 9 行 `Err(message) => …` 整个删掉，再运行。编译器报 `error[E0004]`，这一章开头见过：分支没写全。它点的名是 `Err` 这一支没写。`Result` 也是枚举，`Ok` 和 `Err` 两支都要写。把它加回去，再运行。
6. 再想一想：把第 9 行的 `return` 去掉，只留 `Err(message)`。先猜能不能编译，再试。

<details>
<summary>🔑 参考答案</summary>

(1) 填 `ok_or(String::from("height is missing"))`。(2) 填 `return Err(message)`。第一段填好是这样，第二段的 `main` 不用动：

```rust
// Rust —— 参考答案：area 函数
fn area(width: Option<i32>, height: Option<i32>) -> Result<i32, String> {
    let width = match width.ok_or(String::from("width is missing")) {
        Ok(width) => width,
        Err(message) => return Err(message),     // 没有宽度：把说明原样交回去
    };
    let height = match height.ok_or(String::from("height is missing")) {
        Ok(height) => height,
        Err(message) => return Err(message),     // 没有高度
    };
    Ok(width * height)
}
```

第 6 步：不能编译。编译器报 `error[E0308]`，结论那行说 `match` 的两支类型不一样。`Ok` 那一支交回一个 `i32`。`Err` 那一支交回的却是一个 `Result`。`match` 要把其中一支的值交给 `height`，两支得是同一种类型。写上 `return`，函数就在那一行停下，不会把 `Result` 交给 `height`。

**关键要点**：`ok_or` 把“没有值”变成“带着说明的失败”。说明由你来写，所以缺了什么就能说出缺了什么。`Result` 的两种情况也要用 `match` 写全。漏掉 `Err`，同样报 `E0004`。

</details>
</details>

两道题都做完，把 `src/main.rs` 换回原来那一行 `println!("Hello, world!");`。这一章就到这里了。

***
