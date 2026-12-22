## 错误处理

> **你将学到什么：** `throw`、`try`/`catch` 和被拒绝的 Promise 怎样对应到 `Result<T, E>` 和 `panic!`；怎样用 `match`、`?`，以及 `unwrap_or_else` 这样的方法来处理一个 `Result`；怎样用 `thiserror`（给库用）和 `anyhow`（给程序用）写出错误类型。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **错误处理（error handling）**：程序出了岔子时该怎么办。比如用户输入的不是数字、要读的文件不存在、网络连不上。
> - **错误类型（error type）**：用来表示“出了什么错”的那一种值。Rust 的函数（function）失败时，交回来的就是一个这种类型的值。
> - **异常（exception）**：JavaScript 报告错误的办法。代码遇到问题，就抛出一个错误对象（object），程序从那一行跳出去，跳到专门接它的地方。
> - **抛出（throw）**：把一个错误交出去的动作，好比喊一声“出错了！”，然后停下手里的事。
> - **`try` / `catch` / `finally`**：JavaScript 处理异常的三个关键字。`try` 里放着可能出事的代码；`catch` 接住抛出来的错误；`finally` 里的事无论如何都会做。
> - **`instanceof`**：问一句“这个东西是某个类造出来的吗？”，答案是 `true` 或 `false`。
> - **Promise**：JavaScript 里“以后才会有结果的事”的凭证。事情没办成，这个 Promise 就叫“被拒绝”。
> - **`Result`**：一次操作的成功或失败。成功写作 `Ok(值)`，失败写作 `Err(错误)`。它是一个枚举（enum），也就是“多选一”的盒子。
> - **`panic!`**：Rust 发现程序有 bug（程序员自己的疏忽）时的喊停办法：打印一句消息，然后结束程序。
> - **`?`**：写在可能失败的调用后面的符号。成功时，它把值交给你；失败时，它让函数立刻返回错误。
> - **`match`**：按“是哪一种情况”来分支的写法，第 6 章讲过。
> - **thiserror 和 anyhow**：Rust 社区写好的两个 crate（包），都用来处理错误。thiserror 帮你写出自己的错误类型，anyhow 给你一个什么错误都装得下的类型。
> - **库（library）和程序（application）**：库是写给别的代码调用的一批代码；程序是真正跑起来的那一个，比如一个命令行工具。

JavaScript 程序里错误天天都有，所以 JavaScript 准备了一套处理错误的办法：在可能出事的代码外面套上 `try`/`catch`，给 Promise 接上 `.catch()`（提前交代好“被拒绝的时候该怎么办”），再用 `instanceof` 分清“这是哪一种错误”。Rust 解决同样的问题，用的是另一件工具：**错误也是一种值**。一个可能失败的函数，会把失败当作结果交回来，而且函数的类型里就写明了这一点。

先打个比方。

> **💡 生活比喻**
> 一家小餐馆里，服务员把订单递给后厨。后厨发现一道菜做不了，有两种办法告诉前厅。第一种是喊：听见的人放下手里的事去处理；要是这一声一直传到店长那里都没人接，就只能算作一次事故。第二种是写在单子上：不管做没做成，都把单子原样递回去，上面写着“做好了”，或者“没做成，原因是……”。
>
> 对应到程序里：喊，就是 JavaScript 的 `throw`（抛出异常）；听见喊声去处理的，是 `catch`；店长是最外层，错误传到那里还没人接，程序就把它当成没处理的错误报出来。单子就是 Rust 的 `Result`：`Ok(值)` 表示“做好了”，`Err(错误)` 表示“没做成，原因是……”。函数把单子交回去，调用它的人低头一看就知道结果。

### JavaScript 的做法：抛出异常

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **`const`**：用来声明一个之后不能再改的名字，比如 `const port = …` 让 `port` 指向后面算出来的那个值。
> - **`console.log(…)`**：把括号里的东西打印出来，相当于 Rust 的 `println!`。括号里放好几样东西时，它们之间隔一个空格。
> - **模板字符串（template literal）**：用反引号包起来的一段文字，`${…}` 的位置会被变量的值填上。
> - **`Number(…)` 和 `NaN`**：`Number(text)` 把一段文字变成数字；变不出来时，得到的是 `NaN`，意思是“这不是一个数字”。
> - **`!` 和 `||`**：`!` 读作“非”，`!a` 的意思是“a 不成立”；`||` 读作“或者”。
> - **`Error` 和 `RangeError`**：JavaScript 自带的两个类（class）。`Error` 是所有错误对象的“老祖宗”，`new Error("消息")` 造出一个带消息的错误对象；`RangeError` 是它的一种，专管“数值超出了范围”。
> - **端口（port）**：程序通过网络和别的程序联系时用到的一个数字编号。

```js
// JavaScript —— 函数用 throw（抛出异常）来报告失败
function parsePort(text) {
  const port = Number(text);
  if (!Number.isInteger(port) || port < 0 || port > 65535) {
    throw new RangeError(`not a port: ${text}`);
  }
  return port;
}

try {
  console.log(parsePort("8080"));              // 8080 —— 打印出来的结果
  parsePort("http");                           // 这里会 throw：try 里剩下的代码被跳过
} catch (error) {
  if (error instanceof RangeError) {
    console.log("handled:", error.message);    // handled: not a port: http —— 打印出来的结果
  } else {
    throw error;                               // 不归我管：原样往上抛
  }
} finally {
  console.log("always runs");                  // always runs —— 打印出来的结果
}
```

上面这段 JavaScript 代码做的事：`function parsePort(text) { … }` 定义了一个函数，它想把一段文字变成一个端口号。`Number(text)` 先把文字变成数字；变不成，得到的就是 `NaN`。接下来的 `if (…)` 检查这个数：它不是整数，或者小于 0，或者大于 65535（端口号的上限），就执行 `throw new RangeError(…)`，造一个错误并抛出去。

`try { … }` 里放着可能出事的代码。第一行调用 `parsePort("8080")`，成功，打印出 `8080`。第二行传入 `"http"`，变不成数字，函数抛出错误，于是 `try` 里剩下的代码全部跳过，程序直接跳进 `catch`，括号里的 `error` 就是接住的那个错误。`error instanceof RangeError` 问的是“它是 `RangeError` 这一类的吗？”如果答案是“是”，就打印 `handled:` 和错误里的消息 `error.message`；如果“不是”，说明这个错误不归这里管，`throw error` 把它原样再抛出去。最后的 `finally { … }` 无论如何都会执行，所以 `always runs` 一定会打印出来。

```rust
// Rust —— 可能失败的函数返回 Result；接错误的活由 match 来干
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(_) => Err(format!("not a port: {text}")),    // 像 throw，但是是“返回”出去的
    }
}

fn main() {
    for text in ["8080", "http"] {
        match parse_port(text) {
            Ok(port) => println!("listening on {port}"),     // listening on 8080 —— 打印出来的结果
            Err(message) => println!("problem: {message}"),  // problem: not a port: http —— 打印出来的结果
        }
    }
    // match parse_port("http") { Ok(port) => println!("listening on {port}") }
    // ❌ error[E0004]: non-exhaustive patterns: `Err(_)` not covered（match 没列全：Err 这种情况没处理）
}
```

上面这段 Rust 代码做的事：`parse_port` 的返回类型是 `Result<u16, String>`。`text.parse::<u16>()` 试着把文字变成一个 `u16`（`::<u16>` 是在说明“要变成哪一种类型”；`u16` 是一种只能装 0 到 65535 之间整数的类型），它交回来的也是一个 `Result`。`match` 按结果是哪一种来分支：成功了，把数字原样交回去（`Ok(port)`）；失败了，用 `format!` 拼出一句消息，装在 `Err` 里交回去。注意这里没有喊，也没有跳走，只是返回了一个值。`main` 里的 `for` 循环对两段文字各调用一次，再用一次 `match` 分别处理成功和失败。

代码末尾那个被注释掉的 `match` 故意只写了 `Ok` 这一种情况。编译器（compiler，把你写的代码翻译成计算机能执行的指令的程序）不肯：报 `E0004`（non-exhaustive patterns，意思是“情况没列全”），并且指出 `Err(_)` not covered，也就是“`Err` 这种情况没有处理”。

`Result` 是一个枚举（enum，“多选一”的盒子，第 6 章讲过），有两个变体（variant，也就是两种可选的情况）：`Ok(value)` 表示成功，`Err(error)` 表示失败。返回类型 `-> Result<u16, String>` 读作“要么是一个 `u16`，要么是一个说明哪里出错的 `String`”。第二个类型（错误类型）可以随便换：一个 `String`、一个结构体（struct）、一个枚举都行。由此带来三件事：

- **看一眼签名就知道。** `parse_port` 可能失败，它的签名（signature，也就是函数的名字、参数和返回类型）里写得明明白白。在 JavaScript 里，一个会 `throw` 的函数和别的函数长得一模一样；TypeScript（给 JavaScript 加上类型标注的一种写法，会提前检查类型）也没法列出“一个函数可能抛出哪些错误”。
- **漏掉一种情况，编译不通过。** 少写了处理 `Err` 的那个分支，程序根本编译不出来。JavaScript 的 `catch` 则要靠你自己动手判断：哪些错误在这里处理，哪些继续往上抛。
- **没有 `finally`。** 值离开作用域（scope，也就是包着它的那对花括号）时会自己收拾自己（靠的是 `Drop` 这个 trait，也就是能力清单，第 7 章讲过），所以不会因为忘了写关闭语句，就让一个文件或者一个网络连接一直开着。

### 异步代码里的错误

> **📖 名词解释**（这一节的新面孔）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。比如向一个网站要一个文件，要过一会儿才有回音，这中间程序可以先做别的。
> - **`async` 和 `await`**：`async` 用来标记一个“可以中途停下来等”的函数；`await` 写在一个 Promise 前面，意思是“站在这里等它的结果”。
> - **被拒绝（rejected）**：一个 Promise 所代表的事情没办成。它和 `throw` 是两种不同的失败。
> - **箭头函数（arrow function）**：JavaScript 定义函数的一种写法：`(参数) => 要做的事`。
> - **回调函数（callback）**：事先交出去、让对方“到时候调用”的函数。`.catch(回调函数)` 就是在交代“被拒绝时调用它”。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。浏览器（browser）是打开网页用的软件，也能运行 JavaScript。
> - **退出码（exit code）**：程序结束时交给系统的一个数字，0 表示一切正常，别的数字表示出了问题。

`async` 函数，或者任何一个返回 Promise 的函数，都不会向调用它的人 `throw`。它返回的是一个 Promise；出了错，这个 Promise 就**被拒绝**了（rejected）。被拒绝的 Promise 遵循另一套规则，这是第二种失败。

> **💡 生活比喻**
> 你问同学一道题。当面问，他不会，会立刻当场告诉你“不会”，你马上就知道了。发短信问就不同：你把问题发出去，转头去做别的事，答案晚一点才回来。要是回复的是“不会”，而你既没有站在那儿等回复，也没有交代“他回‘不会’的话告诉我”，这条回复就没人理会了。
>
> 对应到程序里：当面问、当场听到“不会”，是普通函数的 `throw`，调用的人立刻就知道；发短信是调用一个返回 Promise 的函数；晚一点才回来的那句“不会”，就是这个 Promise 被拒绝；`await` 是“站在那儿等回复”，这样它一到，旁边的 `try`/`catch` 就能接住；`.catch(…)` 是事先交代好“被拒绝的话就调用这个函数”；两样都没做，就是一次未处理的拒绝。

```js
// JavaScript —— 被拒绝的 Promise：.catch() 能接住它；try/catch 得配合 await
function loadSetting(name) {
  return Promise.reject(new Error(`unknown setting: ${name}`));
}

loadSetting("theme").catch((error) => console.log("caught:", error.message));   // caught: unknown setting: theme —— 打印出来的结果

async function main() {
  try {
    const value = await loadSetting("theme");     // await 在这一行把“被拒绝”变成一次 throw
    console.log("value:", value);
  } catch (error) {
    console.log("caught:", error.message);        // caught: unknown setting: theme —— 打印出来的结果
  }
}

main();

// loadSetting("theme");   // ❌ 没有 .catch，也没有 await：一次未处理的拒绝
```

上面这段 JavaScript 代码做的事：`loadSetting` 是一个普通函数，它不 `throw`，而是返回 `Promise.reject(…)`。这是一张一创建就已经被拒绝的凭证，里面装着一个错误，消息是 `unknown setting: theme`（`${name}` 的位置填上了传进来的 `"theme"`）。

接下来两处用不同的办法处理它。第一处在调用后面接了 `.catch((error) => …)`：括号里是一个箭头函数，意思是“要是这张凭证被拒绝了，就调用它”，于是打印出 `caught: unknown setting: theme`。第二处是 `async function main()`：`async` 标记这个函数中途可以停下来等。`await loadSetting("theme")` 的意思是“站在这里等结果”。等来的却是被拒绝，`await` 就在这一行把它变成一次 `throw`，被外面的 `try`/`catch` 接住，于是又打印出同样一句话。函数定义好以后，`main();` 这一行才真正去调用它。最后一行被注释掉了：这次调用既没接 `.catch()`，也没有 `await`，被拒绝的凭证没有任何人处理。

把最后一行的注释去掉再运行，Node.js 会打印 `Error: unknown setting: theme`，然后以退出码 1 结束程序。这叫作一次未处理的拒绝（unhandled rejection）；在浏览器里没这么严重，只是往控制台（console，浏览器里显示程序打印内容的地方）记一条日志。这个错误很容易犯：`loadSetting` 看上去和别的函数没什么两样，而只有 `await` 才能让它的拒绝落到 `try`/`catch` 够得着的地方。

Rust 没有第二种失败。不管是普通代码还是异步代码（第 13.1 章讲 Rust 的异步），一次失败的调用交给你的都是一个 `Err`：一个普普通通的值，没有任何东西被抛出来。

### panic! 是给 bug 准备的

> **📖 名词解释**（这一节的新面孔）
> - **bug**：程序员自己写错的地方。
> - **panic（崩溃）**：Rust 程序发现自己出了 bug 时的反应：打印一句消息和出错的位置，然后结束。
> - **`unwrap()` 和 `expect("消息")`**：把 `Ok`（或者 `Some`）里的值硬取出来的两个方法。碰到 `Err`（或者 `None`），它们就让程序 panic。
> - **测试（test）**：专门用来检查代码有没有写对的小程序，第 14.1 章讲。
> - **字面量（literal）**：直接写在代码里的值，比如数字 3000 或者文字 `"8080"`。

JavaScript 把所有问题都交给异常：用户输入错了，和程序员自己写错了，用的都是同一种 `throw`。Rust 把这两种分开：**预料之中的失败，返回一个 `Result`；bug 才 panic。**

> **💡 生活比喻**
> 快递站收到一个地址写错的包裹。这不算事故：贴一张“地址有误”的退回单，照规矩退回去就行。可要是站里的价目表本身印错了，收银员按它算不出正确的运费，这就不是某一个包裹的问题，而是店里的规矩坏了：只能停下收银，把经理叫来。
>
> 对应到程序里：写错的地址是用户给出的输入，退回单是 `Err`；印错的价目表是程序里的 bug，“停下收银、叫经理”就是 panic。

```rust
// Rust —— 碰到 bug 就 panic：程序停在这一行
fn main() {
    let names = vec!["Ada", "Grace"];
    println!("{}", names[0]);                     // Ada —— 打印出来的结果
    // println!("{}", names[5]);                  // ❌ panics: index out of bounds: the len is 2 but the index is 5（下标越界：长度是 2，下标却是 5）
    // panic!("this should never happen");        // ❌ 用这句话让程序停下
    // let port: u16 = "http".parse().unwrap();   // ❌ panics: called `Result::unwrap()` on an `Err` value（对一个 Err 用了 unwrap()）
}
```

上面这段 Rust 代码做的事：`vec![…]` 建了一个只有两项的列表 `names`，`names[0]` 取出第一项，打印出 `Ada`。下面三行都注释掉了，因为去掉注释程序就会 panic。取 `names[5]` 时列表里根本没有第六项，Rust 不会像 JavaScript 那样悄悄给你一个 `undefined`，而是停下来报告“下标越界”。`panic!(…)` 是你亲手让程序停下，括号里是留给自己的话。`unwrap()` 是从一个 `Result` 里硬取出成功值，可 `"http"` 变不成数字，拿到的是 `Err`，于是它 panic。

panic 做的事是：打印一句消息和它发生的位置（一行 `… panicked at …`，后面跟着文件名和行号），然后结束程序。普通的代码接不住它，因为 bug 不是调用的人能修补的东西。只要调用的人有可能处理这个失败，比如文件不存在、文字不是数字、服务器连不上，就返回一个 `Result`；把 panic 留给那些“根本不该发生”的状态。

`unwrap()` 和 `expect("message")`（对 `Option` 也一样）会把 `Ok`（或者 `Some`）里的值交给你，碰到 `Err`（或者 `None`）就 panic；后一种会带上你写的那句话。凡是 panic 可以接受的地方，它们就可以接受：在测试里，panic 只是让这一条测试不通过（第 14.1 章讲测试）；在示例代码和试验用的小原型里；在你比编译器知道得更多的时候，比如那个值是你刚敲进去的字面量，或者在上一行已经检查过；还有就是失败本身就说明有 bug 的时候。凡是来自用户、文件或者网络的东西，都不可以用它们。优先用 `expect`，因为它带的那句话说明了“为什么这里本该是安全的”。

***

## `?` 运算符

> **📖 名词解释**（这一节的新面孔）
> - **函数签名（signature）**：一个函数的名字、参数和返回类型，也就是 `fn parse_ports(a: &str, b: &str) -> Result<(u16, u16), String>` 这样的一行。
> - **`return`**：让函数立刻结束，并把后面的值交回去。Rust 里写在函数最后一行的值也会自动被交回去，所以前面一直没写 `return`。

在 JavaScript 里，把错误往上交是自动的：假如有一个函数 `parsePorts`，它只是调用了两次 `parsePort`，一个字都没提错误，可 `parsePort` 抛出的每一个错误都会自己穿过它继续往上跑。

> **💡 生活比喻**
> 公司里一份申请要经过好几个科室盖章。每个科室收到材料，先看一眼上一家的回执：回执上写着“通过”，就接着办自己的部分；写着“不通过”，就不必再办了，把这张回执原样往上一级退回去。
>
> 对应到程序里：科室是一个个函数，回执是 `Result`；“看一眼，不通过就原样退回”就是 `?`。JavaScript 里没有“看一眼”这个动作：错误像一声喊，自己穿过一个个科室往上跑。在 Rust 里，每一处可能失败的地方都明明白白写着一个 `?`。

```rust
// Rust —— 每一处可能失败的调用都带着一个 ?
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(_) => Err(format!("not a port: {text}")),
    }
}

fn parse_ports(a: &str, b: &str) -> Result<(u16, u16), String> {
    // let a = match parse_port(a) {          // 不用 ? 的话，每一处调用都得写这一段
    //     Ok(port) => port,
    //     Err(message) => return Err(message),
    // };
    let a = parse_port(a)?;       // 是 Ok：拿到的就是那个 u16 —— 是 Err：立刻 return Err(message)
    let b = parse_port(b)?;
    Ok((a, b))
}

fn main() {
    println!("{:?}", parse_ports("80", "443"));       // Ok((80, 443)) —— 打印出来的结果
    println!("{:?}", parse_ports("8080", "http"));    // Err("not a port: http") —— 打印出来的结果
}
```

上面这段 Rust 代码做的事：`parse_ports` 要调用两次 `parse_port`。被注释掉的那四行是不用 `?` 的写法：每一次调用都得用 `match` 看一眼结果，失败了就写一句 `return Err(message)`。换成 `?` 以后，两行就够：成功时，`parse_port(a)?` 的值就是那个 `u16`；失败时，函数在原地返回 `Err`。返回类型里的 `(u16, u16)` 是“一对端口号”。`main` 用 `{:?}` 打印结果（这种格式打出的是给程序员看的模样）：第一次调用两处都成功，得到 `Ok((80, 443))`；第二次调用在第二处失败了，得到 `Err("not a port: http")`。

`expression?` 只有两种结果。`expression` 是 `Ok(value)` 时，整个 `expression?` 的值就是 `value`，函数接着往下走。它是 `Err(error)` 时，函数就在这一行返回 `Err(error)`，后面的代码一行也不运行。它和 `throw` 的区别在于你看得见它：除了 panic，`parse_ports` 只可能在两个地方失败，这两个地方都带着 `?`。

`?` 只能用在返回 `Result`（或者 `Option`）的函数里，因为它得有东西可以返回。在一个什么都不返回的 `main` 里，编译器会拒绝，报错是 ``error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` …``（意思是：`?` 运算符只能用在返回 `Result` 或 `Option` 的函数里）。

### 错误类型对不上时：`map_err` 和 `Box<dyn Error>`

> **📖 名词解释**（这一节的新面孔）
> - **trait**：能力清单，规定“一个类型会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事。第 10 章会讲。
> - **`Error`**：Rust 标准库里的一个 trait，错误类型都实现它。
> - **`dyn Error`**：“任何实现了 `Error` 的类型”。`dyn` 是“动态的”意思。
> - **`Box`**：一个信封。什么大小的东西都能装进去，拿着信封的人不用知道里面装的是什么、有多大。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数，还能记住它外面用到的变量。写法是 `|error| …`，相当于 JavaScript 的箭头函数。第 12 章会讲。
> - **`map_err`**：`Result` 的一个方法，用一个闭包把 `Err` 里的错误改成另一种类型。

`?` 把错误接着往上交，所以函数返回的错误类型得装得下它：要么是同一种类型，要么是这种错误能自己变成的类型。装不下的时候，`map_err` 可以在半路上把错误换一种样子，就像接住一个错误，再带着更多的信息抛出一个新的；而 `Box<dyn Error>` 的意思是“某个错误，什么错误都行”，凡是实现了 `Error` 这个 trait 的类型，它都装得下。

> **💡 生活比喻**
> 各个科室有自己的表格。别的科室送来一张他们格式的单子，你有两种选择。一是把它重新誊写到你们的表格上，顺便在抬头写一句“这是办入职手续时收到的”。二是准备一个大信封，上面只写“单据”，什么格式的单子都往里一装。信封的好处是省事；坏处是收到信封的人不拆开看，就不知道里面是哪一种单子。
>
> 对应到程序里：科室的表格是你的函数返回的错误类型；誊写是 `map_err`，它用一个闭包把错误改成你要的类型；信封是 `Box<dyn Error>`：`Box` 是信封本身，`dyn Error` 的意思是“任何一种错误”。信封什么单子都装，对应的事实是：每一种错误类型都能自动变成 `Box<dyn Error>`。

```rust
// Rust —— 用 map_err 转换错误，或者用 Box<dyn Error> 接受任何错误
use std::error::Error;

fn port_setting(text: &str) -> Result<u16, String> {
    let port = text
        .parse::<u16>()
        .map_err(|error| format!("the port setting is invalid: {error}"))?;   // ParseIntError → String（把解析错误改成一段文字）
    Ok(port)
}

fn main() -> Result<(), Box<dyn Error>> {       // main 返回 Result，所以这里能用 ?
    println!("{:?}", port_setting("http"));      // Err("the port setting is invalid: invalid digit found in string") —— 打印出来的结果
    let port: u16 = "8080".parse()?;            // 任何实现了 Error 的错误，都会变成一个 Box<dyn Error>
    println!("{port}");                         // 8080 —— 打印出来的结果
    Ok(())
}
```

上面这段 Rust 代码做的事：`parse::<u16>()` 交回来的是 `Result<u16, ParseIntError>`，可 `port_setting` 要返回的错误类型是 `String`，对不上。`.map_err(|error| format!(…))` 把那个 `ParseIntError` 改写成一段文字，`?` 这才能把 `Err` 往外返回。`main` 就不同了：它的返回类型是 `Result<(), Box<dyn Error>>`，所以里面能写 `?`。要是解析失败，`?` 拿到的是一个 `ParseIntError`，而函数要的是 `Box<dyn Error>`，它会自动把错误装进去。

`map_err` 收一个闭包，把 `parse` 交回来的 `Result<u16, ParseIntError>` 变成 `?` 需要的 `Result<u16, String>`。`Error` 是一个 trait（能力清单，第 10 章会讲），它的作用相当于 TypeScript 里的接口（interface），错误类型都实现它；`dyn Error` 的意思是“任何实现了它的类型”；`Box` 是必需的，因为编译器不知道那个类型有多大。所以要把 `Box<dyn Error>` 当成一个词来读。每一种错误类型都能变成它，所以代码里最后那个 `?` 不需要 `map_err`。

返回 `Err` 的 `main` 会打印 `Error: …`，然后以退出码 1 结束。它的短处是：调用的人不容易分清自己拿到的到底是哪一种错误。写脚本没问题，写库就不行了。

***

## 用一个表达式处理 `Result`

> **📖 名词解释**（这一节的新面孔）
> - **`Option`**：盒子里可能有、也可能没有的那个值：有就是 `Some(值)`，没有就是 `None`。第 6 章讲过。
> - **`HashMap`**：Rust 的“字典”：给一个键（key），查出对应的值，第 5 章讲过。它的 `get` 找不到时交回 `None`。
> - **备用值（fallback）**：事情没办成时改用的那个值，比如端口读不出来，就先用 3000。
> - **表达式（expression）**：代码里能算出一个值的一段写法，比如 `host.ok_or("…")`。
> - **`ok_or`、`ok`、`unwrap_or`、`unwrap_or_else`**：`Result` 和 `Option` 自带的几个方法，下面一个一个讲。

`match` 并不是处理 `Result` 的唯一办法：它自带的一些方法能在一个表达式里把错误处理掉，有点像 Promise 的 `.then`（成功时调用）和 `.catch`（被拒绝时调用），它们也是接一个方法，说明“结果来了该怎么办”。`Option<T>`（第 6 章讲过）表示“值可能根本没有”，比如在 `HashMap` 里查一个不存在的键；`Result<T, E>` 表示“一次操作失败了，而且说得清为什么”。当一个函数必须把自己每一种失败的方式都交代清楚时，`ok_or` 能把一个 `None` 变成一个 `Err`：

> **💡 生活比喻**
> 你向仓库要一件货，回执上写着“没有这件货”。你有几种反应：不看原因，直接改用备用的那一件；或者先看一眼回执上写的原因，再决定拿什么代替；又或者你根本不关心原因，只在清单上记一笔“没拿到”。
>
> 对应到程序里：回执是 `Result`；直接用备用品是 `unwrap_or(备用值)`；看一眼原因再决定是 `unwrap_or_else(|错误| …)`；只记“没拿到”是 `ok()`，它把 `Err` 变成 `None`。`ok_or(错误)` 正好反过来：手里只有一句“没有”（`None`），可你必须说清楚为什么没有，于是它把这个“没有”变成一个带说明的 `Err`。

```rust
// Rust —— 在一个表达式里处理 Result 的几个方法
use std::collections::HashMap;

fn main() {
    let settings = HashMap::from([("port".to_string(), "8080".to_string())]);
    let host: Option<&String> = settings.get("host");              // None —— 键不存在，这不算失败
    println!("{:?}", host.ok_or("there is no host setting"));      // Err("there is no host setting") —— Option → Result
    println!("{:?}", "http".parse::<u16>().ok());                  // None —— Result → Option；错误被丢掉了
    println!("{}", "http".parse::<u16>().unwrap_or(3000));         // 3000 —— 一个备用值
    println!("{}", "http".parse::<u16>().unwrap_or_else(|error| {
        println!("why: {error}");                                  // why: invalid digit found in string —— 打印出来的结果
        3000
    }));                                                           // 3000 —— 根据错误算出来的
    println!("{}", "8080".parse::<u16>().unwrap_or(3000));         // 8080 —— Ok 里的值，原封不动
}
```

上面这段 Rust 代码做的事：`settings` 是一个小字典，只有 `port` 这一项。`settings.get("host")` 找不到 `host`，交回 `None`，这只是“没有”，还不算失败；接上 `.ok_or("there is no host setting")` 以后，它才变成一个带说明的 `Err`。另一个方向是 `.ok()`：解析 `"http"` 失败，`.ok()` 把这个 `Err` 变成 `None`，错误本身被丢掉了；要是解析成功，它就把 `Ok(v)` 变成 `Some(v)`。

其余几行是 `unwrap_or` 和 `unwrap_or_else` 的用法。`unwrap_or(3000)` 不看错误，直接用 3000；`unwrap_or_else(|error| { … })` 先把错误交给一个闭包，闭包可以看一眼错误，再算出要用的值；最后一次解析的是 `"8080"`，这回成功了，`unwrap_or` 原封不动交出 `Ok` 里的 8080。

这些方法会把调用它们的那个值用掉：它被移动了，第 7 章讲过。所以上面每一行都重新造了一个新的值（`Option` 或者 `Result`），再在它上面调用方法。

***

## 用 thiserror 写自己的错误类型

> **📖 名词解释**（这一节的新面孔）
> - **类（class）和继承**：类是一种东西的模板。`class MissingError extends Error {}` 定义一个叫 `MissingError` 的类；`extends Error` 的意思是“它是内置类 `Error` 的一种”，`Error` 的本事它都有。
> - **变体（variant）**：枚举里列出的每一种情况。
> - **`#[derive(…)]`（派生宏）**：写在类型上方的一个标注，意思是“请替我把这部分代码写出来”。它是一种宏（会写代码的代码），第 12.1 章会讲。
> - **`#[error("…")]` 和 `#[from]`**：thiserror 认识的两个标注。一个写错误消息；一个表示“别的类型的错误可以自动变成这个变体”。
> - **来源（source）**：一个错误背后的那个原始错误。
> - **`cargo add`**：Rust 的管家工具 Cargo 的一条命令，把一个 crate 加进你的项目，相当于 JavaScript 项目里的 `npm install`。

到目前为止，错误类型都是一个 `String`。这样能用，可是 `String` 分不出种类：调用的人想只处理其中一种失败、别的不管，就只能去读那段文字。JavaScript 项目用类（class）来解决这个问题，Rust 用枚举。想跟着敲代码，先运行 `cargo add thiserror`。

> **💡 生活比喻**
> 医院的分诊台只备了几种固定的单子，比如“挂号信息缺失”“证件号码不对”。每一种单子都提前印好了抬头，护士只需要在对应的那张上填一笔；别的科室送来的原始报告，就钉在这张单子后面。
>
> 对应到程序里：那几种固定的单子，是枚举 `ConfigError` 的变体（`Missing`、`NotANumber`）；印好的抬头是 `#[error("…")]` 写的消息；把原始报告钉到对应单子的后面，是 `#[from]` 让 `?` 替你做的事。JavaScript 的错误类（比如 `MissingError`）也是给错误分类，只是每一类要自己写一个类。

```js
// JavaScript —— 项目自己的错误类型就是一些类
class MissingError extends Error {}
try {
  throw new MissingError("the setting port is missing");
} catch (error) {
  console.log(error instanceof MissingError, error instanceof Error);   // true true —— 打印出来的结果
  console.log(error.message);                  // the setting port is missing —— 打印出来的结果
}
```

上面这段 JavaScript 代码做的事：`class MissingError extends Error {}` 定义了一个新的类 `MissingError`，它是 `Error` 的一种；后面的花括号是空的，表示什么都没加。`try` 里用 `new MissingError("the setting port is missing")` 造了一个这种类的错误（括号里是消息），把它抛出去。`catch` 接住它以后，第一行一次问了两件事：“它是 `MissingError` 类的吗？”“它是 `Error` 类的吗？”`console.log` 把两个答案一起打印，中间隔一个空格，所以是 `true true`。第二行打印错误的消息 `error.message`。

```rust
// Rust —— 自己的错误类型：一个枚举，每一种失败对应一个变体
use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, Error)]            // thiserror 替你写好 Error 的实现
enum ConfigError {
    #[error("the setting {0} is missing")]       // 错误消息；{0} 指第一个字段
    Missing(String),
    #[error("the port is not a number: {0}")]
    NotANumber(#[from] ParseIntError),           // #[from]：? 会把一个 ParseIntError 变成这个变体
}

fn parse_port(text: Option<&str>) -> Result<u16, ConfigError> {
    let text = text.ok_or(ConfigError::Missing("port".to_string()))?;   // None → Err(Missing(…))
    Ok(text.parse()?)          // Err(ParseIntError) → Err(NotANumber(…))，自动完成
}

fn main() {
    println!("{:?}", parse_port(Some("8080")));      // Ok(8080) —— 打印出来的结果
    println!("{:?}", parse_port(None));              // Err(Missing("port")) —— 打印出来的结果
    if let Err(error) = parse_port(Some("http")) {
        println!("{error}");           // the port is not a number: invalid digit found in string —— 打印出来的结果
    }
}
```

上面这段 Rust 代码做的事：枚举 `ConfigError` 有两个变体：`Missing` 带着一个设置项的名字，`NotANumber` 带着一个 `ParseIntError`。`parse_port` 收到的 `text` 是一个 `Option<&str>`：调用的人可能根本没给。`ok_or(…)` 把“没给”变成一个带说明的 `Err(Missing(…))`，`?` 把它返回。`text.parse()?` 里的 `?` 拿到一个 `ParseIntError`，发现函数要的是 `ConfigError`，就照着 `#[from]` 的标注把它装进 `NotANumber` 变体。最后一处用 `if let Err(error) = …`，只在失败时做事，打印的是那句消息。

`#[derive(Debug, Error)]` 让 thiserror 替你写三样东西：每个变体的消息、`Error` 这个 trait 的实现，以及（对带着 `#[from]` 的变体来说）一段“从里面那种类型变过来”的转换。只要拿到的错误和函数自己的错误类型不一样，`?` 就会用上这样的转换。所以 `text.parse()?` 不用写 `map_err`，就把一个 `ParseIntError` 变成了 `ConfigError::NotANumber`——每种错误类型写一次，而不是每处调用写一次——而且最初那个错误还留着，成了它的**来源**（source）。

想只处理其中一种变体、其余的照样往上交——相当于 JavaScript 里的 `if (e instanceof MissingError) { … } else { throw e; }`——就写一个 `match`，最后一个分支写 `Err(error) => return Err(error)`。

***

## 给程序用的 anyhow

> **📖 名词解释**（这一节的新面孔）
> - **anyhow**：一个管错误的 crate。它只有一种错误类型 `anyhow::Error`，什么错误都装得下。
> - **`.context("…")`**：anyhow 提供的方法。它给一个错误包上一层，添一句“当时在做什么”的说明，原来的错误仍然留着。
> - **`anyhow!("消息")` 和 `bail!("消息")`**：两个简写。前者用一句消息造一个错误；后者等于 `return Err(anyhow!("消息"))`。
> - **可执行文件（binary）**：编译好以后能直接运行的那个程序。

一个程序，也就是一个可执行文件，没有人会去 `match` 它的错误，所以 anyhow 这个 crate 给它一个什么错误都装得下的错误类型。用 `cargo add anyhow` 把它加进来。

> **💡 生活比喻**
> 对外营业的柜台，开出的单据只有固定的几种，顾客看一眼就知道该怎么办。你自己家里的记事本就没有这些规矩：出了什么事，写一句“快递没到，因为门牌号写错了”就够了——先写当时在做什么，后面附上原因。
>
> 对应到程序里：柜台是库，单据是它用 thiserror 写的错误枚举，顾客是调用它的代码；家里的记事本是程序自己用的 `anyhow::Error`，`.context("…")` 就是先写的那句“当时在做什么”，后面附的原因是最初的错误。没有人需要按种类区分它，所以它只被打印出来。

```rust
// Rust —— anyhow：整个程序共用一种错误类型
use anyhow::{Context, Result};

fn parse_port(text: &str) -> Result<u16> {        // 这里的 Result<T> 指的是 Result<T, anyhow::Error>
    let port: u16 = text.parse().context("the port setting is not a number")?;
    Ok(port)
}

fn main() -> Result<()> {                         // 现在 main 里能用 ? 了：main 返回一个 Result
    let port = parse_port("8080")?;
    println!("{port}");                           // 8080 —— 打印出来的结果
    let port = parse_port("http")?;
    println!("{port}");
    Ok(())
}
```

上面这段 Rust 代码做的事：`use anyhow::{Context, Result};` 把 anyhow 自己的 `Result` 和 `Context` 这个 trait 拿进来。这里的 `Result<u16>` 是 `Result<u16, anyhow::Error>` 的简写。`text.parse()` 失败时交回一个 `ParseIntError`，`.context("the port setting is not a number")` 给它包上一层消息，`?` 再把它交给调用的人。`main` 也返回 `Result<()>`，所以里面能写 `?`：第二次调用失败，`?` 就让 `main` 带着这个错误返回。

这个程序先打印 `8080`，接着打印 `Error: the port setting is not a number`、一行 `Caused by:`（起因）和 `invalid digit found in string`，最后以退出码 1 结束。`anyhow::Error` 几乎装得下任何错误类型，只要它实现了 `Error`。所以在库返回的 `Result` 上直接写 `?` 就行，不用自己写转换：库的 `ConfigError` 会变成一个 `anyhow::Error`。`.context("…")` 给错误包上一层消息，说明你当时在做什么；原因留着，也会一起打印出来。`anyhow!("message")` 用一句消息造一个错误；`bail!("message")` 是 `return Err(anyhow!("message"))` 的简写。

**库**是写给别的代码调用的，它返回自己的错误类型，用 thiserror 写：调用的人可以 `match` 各个变体，你也没有把 anyhow 强加给他们。**程序**是 `main` 和只有它会调用的那些代码，用 anyhow：没有人去 `match` 它的错误，这些错误只会被打印出来。两者可以配合：用 anyhow 写的程序，调用用 thiserror 写的库，中间只写一个 `?`。

### 速查表：JavaScript 和 Rust 里的错误处理

| JavaScript | Rust |
|---|---|
| `throw new Error("message")` | `return Err(MyError::Variant(…))` |
| `try { … } catch (error) { … }` | `match result { Ok(value) => …, Err(error) => … }` |
| `throw` 自己穿过函数，一路往上跑 | 每一处可能失败的调用都写 `?` |
| `if (e instanceof MyError) { … } else { throw e; }` | `Err(MyError::Variant(…)) => …` 加上 `Err(e) => return Err(e)` |
| `catch { return fallback; }` | `.unwrap_or(fallback)`、`.unwrap_or_else(\|e\| …)` |
| `try { … } catch {}`：错误被丢掉 | `.ok()`，任何错误都变成 `None` |
| 被拒绝的 Promise、`.catch()`、未处理的拒绝 | 同一个 `Err`——异步代码没有第二种失败 |
| 自己写的错误类 | 库里用 thiserror 写的错误枚举；程序里用 anyhow |

> 📌 **另请参阅：** [第 9.1 章 — crate 级别的错误类型和 Result 别名](ch09-1-crate-level-error-types-and-result-alias.md) 讲的是怎样让一整个 crate 共用一种错误类型和一个 `Result` 别名；[第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) 讲 Rust 的异步编程。

---

## 练习

<details>
<summary><strong>🏋️ 练习：超时设置和自定义错误</strong>（点击展开）</summary>

**挑战**：写一个函数 `fn parse_timeout(text: &str) -> Result<u64, ConfigError>`，它把一段文字读成一个以秒为单位的超时时间；再写一个 `main`，对 `"soon"`、`"0"`、`"301"` 和 `"30"` 分别打印出结果。

1. `ConfigError` 是一个带 `#[derive(Debug, Error)]`（thiserror）的枚举，有两个变体：`NotANumber`，里面装一个带 `#[from]` 的 `ParseIntError`；还有 `OutOfRange { value: u64 }`。
2. 超时时间必须在 1 到 300 秒之间；解析时用 `?`，不要用 `map_err`。

<details>
<summary>🔑 参考答案</summary>

```rust
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("the timeout setting is not a number: {0}")]
    NotANumber(#[from] std::num::ParseIntError),
    #[error("the timeout {value} must be from 1 to 300 seconds")]
    OutOfRange { value: u64 },
}

fn parse_timeout(text: &str) -> Result<u64, ConfigError> {
    let value: u64 = text.parse()?;              // ParseIntError → NotANumber，靠的是 #[from]
    match value {
        1..=300 => Ok(value),
        _ => Err(ConfigError::OutOfRange { value }),
    }
}

fn main() {
    for text in ["soon", "0", "301", "30"] {
        match parse_timeout(text) {
            Ok(seconds) => println!("{text:?} -> {seconds} seconds"),
            Err(error) => println!("{text:?} -> {error}"),
        }
    }
}
```

**关键要点**：有了 `#[from]`，`?` 就能把库交回来的错误变成你自己的一个变体。这样一来，函数只用操心属于它自己的那些失败，而调用的人可以 `match` 各个变体。

</details>
</details>

***
