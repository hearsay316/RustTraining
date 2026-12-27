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

## 进阶：错误也是一个值，`?` 只是替你“原样往回交”

这一章开头讲了三样东西：`Result`、`panic!`、`?`。每一样都带着一长段解释。这一节用最简单的话，把它们串起来。一共三件事：错误也是一个值；`?` 在做什么；什么时候返回 `Err`，什么时候才 panic。

> **📖 名词解释**（这一节的词）
> - **值**：一段代码最后算出来的那个东西，比如 `7` 或者 `"Ada"`。值能存进变量，能打印，能交给别的函数。第 4 章讲过。
> - **`Result<T, E>`**：一个“多选一”的盒子。要么是 `Ok(值)`，表示成功，里面装着结果。要么是 `Err(错误)`，表示失败，里面装着错误。尖括号里的 `T` 是“成功时值的类型”，`E` 是“错误是什么类型”。比如 `Result<u16, String>`：成功时是一个 `u16`，失败时是一段 `String`。本章开头讲过。
> - **错误类型**：`Err` 里面装的那一种东西的类型。本章的例子大多用 `String`，也就是一句说明。`parse` 失败时交回的错误，类型叫 `ParseIntError`。
> - **调用**：运行一个函数。`parse_port("http")` 就是在调用 `parse_port`。调用的人，就是写着这一行代码的那个函数。
> - **`{:?}`**：打印的一种写法，打出的是给程序员看的模样。文字外面有引号，前面还带着 `Ok` 或者 `Err` 这些字。

### 错误也是一个值

先看本章开头打过的比方。

> **💡 生活比喻**
> 一家小餐馆里，服务员把订单递给后厨。订单是交进去的那张纸，上面写着要哪道菜。后厨交回来的是另一样东西，不是订单。菜做成了，递回来的是那道菜，上面贴着“做好了”。菜做不了，后厨不喊。他们把原因写在一张单子上，写着“没做成，原因是……”，把这张单子递回去。
>
> 对应到程序里：后厨是可能失败的函数，比如 `parse_port`。订单是交进去的参数。递回来的东西是 `Result`，它只有两种。做好的那道菜是 `Ok(值)`。写着原因的单子是 `Err(错误)`。

“错误也是一个值”，要分两步看。

第一步，什么是值。第 4 章说过，一段代码最后算出来的那个东西，叫值。`7` 是一个值。`"Ada"` 是一个值。值能存进变量，能打印，能交给别的函数。

第二步，错误为什么也是值。先看 JavaScript 的做法：

```js
// JavaScript —— throw 以后，后面的代码不再运行
function parsePort(text) {
  const port = Number(text);
  if (!Number.isInteger(port)) throw new Error(`not a port: ${text}`);
  return port;
}
console.log(parsePort("8080"));   // 8080
console.log(parsePort("http"));   // 这里 throw：程序从这一行断开
console.log("the end");           // 不会打印
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行到第 6 行是 `parsePort`，本章开头那一个的简化版。`port` 是“端口”。
- 第 3 行用 `Number(text)` 把 `text`（文字）变成数字。变不成，得到的是 `NaN`，本章开头讲过。
- 第 4 行问一句“它不是整数吗？”。开头的 `!` 读作“非”。答案是“不是整数”，就执行 `throw`，把一个错误抛出去。
- 第 7 行传入 `"8080"`，成功，打印 `8080`。
- 第 8 行传入 `"http"`，变不成数字，`throw` 执行了。程序从这一行直接跳出去。
- 第 9 行想打印 `the end`（结束）。可它根本没轮到。

JavaScript 里，错误是“抛”出去的。`throw` 一执行，程序就从那一行跳走，跳到最近的 `catch` 那里。没人接住，程序就报错停下。所以第 9 行永远不会运行。

Rust 不抛。函数出了错，照样交回来一个东西。这个东西就是 `Err(…)`：

```rust
// Rust —— Err 和 Ok 一样，都是普普通通的值
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse::<u16>().map_err(|error| format!("not a port: {error}"))
}

fn main() {
    let failed = parse_port("http");        // 一个装着错误的值
    println!("{:?}", failed);               // Err("not a port: invalid digit found in string")
    println!("the end");                    // the end —— 程序没有断
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法一样，第一行注释算第 1 行。

- 第 2 行到第 4 行定义 `parse_port`（解析端口）。它做的事和本章开头那一个相同，只是写法更短。
- 第 3 行就是函数交出来的值。它后面没有分号，第 4 章“代码能算出一个值”讲过这种写法。
- 第 3 行分两层。`text.parse::<u16>()` 试着把文字变成数字，交回来一个 `Result`。`.map_err(…)` 只在失败时起作用：把失败换成一句说明。这种写法前面“错误类型对不上时”那一节讲过。`.map_err` 的括号里是一段小函数。`parse` 交回的那个错误交给这段小函数时，在这里起名叫 `error`（错误）。
- 第 7 行调用 `parse_port("http")`。`"http"` 变不成数字，函数交回一个 `Err`。这个 `Err` 被存进了变量 `failed`（失败了）。
- 第 8 行用 `{:?}` 打印它。打出 `Err("not a port: invalid digit found in string")`。意思是“不是一个端口：文字里有变不成数字的字符”。
- 第 9 行照样打印 `the end`。程序没有断。

对照一下。JavaScript 那段，第 9 行永远不会运行。Rust 这段，第 9 行照样运行。因为 `parse_port` 没有跳走，它只是交回来一个值。错误就装在这个值里。在 Rust 里，你可以像拿着一个数字那样拿着一个错误。`failed` 是一个变量，里面装着一个错误，想什么时候看就什么时候看。JavaScript 不一样：只有 `catch` 的括号里才摸得到错误，出了 `catch` 它就没了。

### `?` 在做什么：出了错，就原样往回交

换一个比方。本章讲 `?` 的那一节打过它。

> **💡 生活比喻**
> 公司里一份申请要经过好几个科室盖章。每个科室收到材料，先看一眼上一家的回执。回执上写着“通过”，就接着办自己的部分。写着“不通过”，就不必再办了，把这张回执原样往上一级退回去。
>
> 对应到程序里：科室是一个个函数。回执是 `Result`。“看一眼，不通过就原样退回”，就是 `?`。

`?` 写在一个调用的后面，比如 `double(text)?`。它只做一件事：看一眼这个调用交回来的 `Result`。结果只有两种。

- 是 `Ok`：把里面的值拿出来，交给等号左边的变量。这一行没有等号，就交给后面的代码去用。函数接着往下走。
- 是 `Err`：这一层不干了。函数在这一行返回，把这个 `Err` 原样交给上一层。后面的代码一行也不跑。

看一段代码。`double` 是“翻倍”。

```rust
// Rust —— ? 碰到 Err：这一层不干了，后面的代码一行也不跑
fn double(text: &str) -> Result<u16, String> {
    let n = text.parse::<u16>().map_err(|error| format!("not a number: {error}"))?;
    println!("double goes on");        // 传入 "http" 时，这一行不会运行
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("20"));    // 先打印 double goes on，再打印 Ok(40)
    println!("{:?}", double("http"));  // 只打印 Err("not a number: invalid digit found in string")
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 2 行到第 6 行是 `double`。它要把一段文字变成数字，再乘 2。
- 第 3 行分两层。外面一层，`let n = …;` 把 `?` 算出来的值存进变量 `n`（数字）。里面一层，试着把文字变成数字，失败了就换成一句说明 `not a number: …`（不是数字）。
- 第 3 行末尾的 `?` 看一眼结果。是 `Ok`，`n` 就是那个数字，函数接着走。是 `Err`，`double` 就在这一行返回。
- 第 4 行是 `double` 自己的活：打印 `double goes on`（接着干）。
- 第 5 行的 `Ok(n * 2)` 是函数交出来的值。这一行不写分号，因为它的值要交给函数外面。第 4 章讲过。
- 第 9 行传入 `"20"`。第 3 行成功，第 4 行打印 `double goes on`，第 5 行交出 `Ok(40)`。
- 第 10 行传入 `"http"`。第 3 行的 `?` 看到 `Err`，`double` 在第 3 行就返回了。第 4 行没有打印，第 5 行也没有运行。

想亲眼看，把上面这段换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。屏幕上一共三行：`double goes on`、`Ok(40)`、`Err("not a number: invalid digit found in string")`。第一次调用打印了 `double goes on`。第二次没有。这就是“这一层不干了”。

为什么叫“原样”？要看是哪一个错误。`parse` 交回来的错误，第 3 行的 `.map_err(…)` 已经把它改成了一句说明。从那以后，`double` 没有再动它，也没有把它丢掉。第 3 行造出的那个 `Err`，被一个字没改地交给了 `main`。前面 `parse_ports` 那段代码也是这样。`parse_ports` 里没有 `.map_err`。它只有两行带着 `?`。出了错，就带着 `Err` 返回，后面的代码不跑。`main` 拿到的，还是 `parse_port` 交回来的那个错误。

用 `?` 有一个前提：它所在的函数，自己也得返回 `Result`。不然的话，`Err` 没有地方交。前面几章的 `main` 都是 `fn main() {`，没有说要交回什么。在里面写 `?`，编译器会拦住你。这一章后面的“进阶：这一章常见的三个错误”里，错误二就是它。

### `Err` 还是 panic：问一句话

换一个比方。本章讲 `panic!` 的那一节打过它。

> **💡 生活比喻**
> 快递站收到一个地址写错的包裹。这不算事故。贴一张“地址有误”的退回单，照规矩退回去就行。可要是站里的价目表本身印错了，收银员按它算不出正确的运费，这就不是某一个包裹的问题，而是店里的规矩坏了。只能停下收银，把经理叫来。
>
> 对应到程序里：地址写错的包裹，是用户给出的输入。退回单是 `Err`。印错的价目表，是程序里的 bug，也就是程序员自己写错的地方。停下收银、叫经理，是 panic。

什么时候返回 `Err`，什么时候才 panic？写代码时问一句话：**这个错，调用的人处理得了吗？**

- **处理得了：返回 `Err`。** 调用的人可以换个值，可以请用户重填，也可以等一会儿再试。用户把年龄填成 `"abc"`、要读的文件不存在、网络连不上，都是这种。这是预料之中的失败，天天会发生。
- **处理不了，因为程序自己写错了：才 panic。** 这种错，调用的人收到了也没办法，只能回去改代码。列表只有 2 项，却去取第 6 项，就是这种。它是 bug，Rust 自己就 panic 了，不用你动手。有时你会自己写一行 `panic!(…)`，本章前面见过。它也只用在这种地方：程序写对了，就永远不会走到这一行。走到了，说明代码写错了，调用的人同样没办法处理。

最后提醒 `unwrap()`。它碰到 `Err` 就 panic。所以本章前面说，来自用户、文件或者网络的东西，都不可以用它。那些错，调用的人本来处理得了，该返回 `Err`。该返回 `Err` 的时候用了 `unwrap()`，程序就崩了。屏幕上那段话怎么读，这一章后面的“进阶：这一章常见的三个错误”里，错误三带你读一遍。

***

## 进阶：失败了再试一次

知道了错误是一个值，能拿它做什么？做一件 JavaScript 里写着别扭的事：失败了再试一次。

先说情景。你在设置里填端口号。填错了，程序就告诉你为什么，等你再填一次。你填了三次。先是 `http`，不对。又是 `8o8o`，还是不对。第三次是 `8080`，对了。每填一次，程序就试一次：能变成数字就用它，不能就说一句为什么。下面的程序把这三份输入放进一个列表，用循环一次一次地试，就像你填了三次。先看 JavaScript 的做法：

```js
// JavaScript —— 失败了再试一次：每一次尝试都得包一层 try/catch
for (const text of ["http", "8o8o", "8080"]) {
  try {
    const port = Number(text);
    if (!Number.isInteger(port)) throw new Error("invalid digit");
    console.log(`using ${port}`);                    // using 8080
    break;
  } catch (error) {
    console.log(`${text} is not a number: ${error.message}`);
  }
}
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行把三份输入按顺序拿出来，每次一份，交给 `text`。
- 第 3 行到第 10 行是 `try`/`catch`。每一次尝试都得包在 `try` 里。因为 `throw` 一执行，程序就从这一行跳出去，外面得有人接住。
- 第 4 行用 `Number(text)` 把文字变成数字。变不成，得到的是 `NaN`，本章开头讲过。
- 第 5 行问一句“它不是整数吗？”。是，就 `throw` 一个错误，消息是 `invalid digit`（无效数字）。
- 第 6 行打印 `using`（使用）加上数字。前两次走不到这一行。
- 第 7 行 `break` 结束循环。成功了，不用再试。
- 第 8 行到第 10 行是 `catch`。它接住错误，打印一行说明，然后循环接着走。

所以它打印三行：`http is not a number: invalid digit`、`8o8o is not a number: invalid digit`、`using 8080`。前两行的意思是“不是数字：无效数字”。Rust 这边，不用 `try`，也不用另外写函数：

```rust
// Rust —— 失败了再试一次：错误是一个值，所以重试就是一个普通的循环
fn main() {
    for text in ["http", "8o8o", "8080"] {      // 用户改了三次的输入，按顺序试
        match text.parse::<u16>() {
            Ok(port) => {
                println!("using {port}");       // using 8080
                return;                         // 成功了：整个 main 到此结束
            }
            Err(error) => println!("{text} is not a number: {error}"),
        }
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法一样，第一行注释算第 1 行。

- 第 3 行和 JavaScript 一样，把三份输入按顺序拿出来。
- 第 4 行试着把文字变成数字，交回来一个 `Result`。这一行同时是 `match` 的开头。第 4 行到第 10 行整个是一个 `match`，分两种情况。
- 第 5 行到第 8 行是成功那一支。第 5 行把数字交给变量 `port`。第 6 行打印 `using` 加上数字。第 7 行 `return`，让整个 `main` 立刻结束，后面的输入不再试。
- 第 9 行是失败那一支。错误是一个值，交给变量 `error`。这一行只打印一句说明，然后循环接着走，试下一份。

想亲眼看，把上面这段换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。屏幕上是三行：`http is not a number: invalid digit found in string`、`8o8o is not a number: invalid digit found in string`、`using 8080`。其中 `invalid digit found in string` 的意思是“文字里有变不成数字的字符”。

对照一下。JavaScript 里，失败是“跳出去”的。所以每一次尝试都要用 `try`/`catch` 围起来，不围住就没人接。Rust 里，失败是一个值。所以重试就是一个普通的循环：用 `match` 看一眼，是 `Err` 就打印一行，接着试下一份。

三份都填错呢？循环走完，三行说明都打印了，可没有一行 `using`。程序到此结束，没有一个明确的结果。想让结果明确，就把这段循环写进一个函数，让它返回 `Result`。碰到了，交回 `Ok(数字)`。都错了，交回 `Err`，里面是一句说明。练习里有一道题，就是这样写的。

***

## 进阶：这一章常见的三个错误

这一章的报错和崩溃，多半出在三个地方。下面三个，几乎人人都会遇到一次。前两个，编译器在编译时就拦住你。第三个编译器不管，要等到运行的时候才露馅。看报错的方法第 2 章说过，只看三处。`error:` 开头的那一行是结论。`-->` 开头的那一行是地点，说出错在第几行。代码下面的箭头，指出在这一行的哪个位置。

下面三段都是写错的代码，看它错在哪就行。想亲手试一遍，每个错误照这四步做：

1. 把写错的那段换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。
2. 对照书上的说明，在屏幕上找到报错的关键几行。读一读为什么错、怎样改。
3. 把改对的那段换进去，再运行一次 `cargo run`，看结果和书上写的一样不一样。
4. 试完，换回 `hello` 原来那段：`main` 里只有一行 `println!("Hello, world!");`。然后换下一段写错的代码。

第一行中文注释可以不打。不打的话，报错里的行号各减 1。Windows 上，报错里的路径写成 `src\main.rs`，斜线是反的。下面统一写 `src/main.rs`。

### 错误一：`match` 的两个分支，交出来的不是同一种东西

```rust,ignore
// Rust —— ❌ 一个分支交出 Ok(port)，另一个交出 message 本身
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(message) => message,        // 少套了一层 Err
    }
}

fn main() {
    println!("{:?}", parse_port("http"));
}
```

编译器报的错不长。下面只留最重要的几行，中间和结尾省略的几行先不用看：

```text
error[E0308]: `match` arms have incompatible types
 --> src/main.rs:5:25
3 | /     match text.parse::<u16>() {
4 | |         Ok(port) => Ok(port),
  | |                     -------- this is found to be of type `Result<u16, String>`
5 | |         Err(message) => message,        // 少套了一层 Err
  | |                         ^^^^^^^ expected `Result<u16, String>`, found `ParseIntError`
```

按三处来看：

- **结论**（第一行）：`match` arms have incompatible types。这句话的意思是“`match` 的几个分支，类型对不上”。`arms` 就是“分支”。`E0308` 是“类型对不上”这一大类错误的编号，前面几章见过。
- **地点**（第二行）：`src/main.rs:5:25`，第 5 行、第 25 个字符。第 5 行就是 `Err(message) => message,` 那一行。`message` 是“消息”。
- **箭头**（中间那两排记号）：第 4 行下面的 `--------` 说：第一个分支交出来的，是一个 `Result<u16, String>`。第 5 行下面的 `^^^^^^^` 说：第二个分支交出来的，编译器以为也是 `Result<u16, String>`，可实际找到的是 `ParseIntError`。

第 3 行行号后面有一个 `/`，下面几行行号后面各有一个 `|`。它们是编译器画的一条竖线。它在说：第 3 行到第 6 行是同一个 `match`，整个儿出的问题。看不懂可以不管它。

为什么错：第 4 章说过，整个 `match` 自己会算出一个值。被选中的那个分支交出来的东西，就是整个 `match` 的值。这个值再交给函数外面。函数说好了交回 `Result<u16, String>`。所以每个分支都得交出一个 `Result`。第一个分支照做了，交的是 `Ok(port)`。第二个分支交的是 `message`。它是 `parse` 失败时交回的错误本身，外面没有套 `Err`。

怎样改：给第二个分支套上 `Err`：

```rust
// Rust —— ✅ 两个分支都交出一个 Result
fn parse_port(text: &str) -> Result<u16, String> {
    match text.parse::<u16>() {
        Ok(port) => Ok(port),
        Err(error) => Err(format!("not a port: {error}")),
    }
}

fn main() {
    println!("{:?}", parse_port("8080"));   // Ok(8080)
    println!("{:?}", parse_port("http"));   // Err("not a port: invalid digit found in string")
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 4 行没变：成功时交出 `Ok(port)`。
- 第 5 行改成 `Err(error) => Err(format!("not a port: {error}"))`。`error` 是“错误”。`format!` 把它拼成一句说明。外面套上 `Err`，和第一个分支一样是一个 `Result`。这和本章开头那段代码写法相同。
- 第 10 行和第 11 行调用它。成功打印 `Ok(8080)`，失败打印 `Err("not a port: invalid digit found in string")`。

记住一句话，它有条件。`match` 整个儿是函数最后交出去的那个值时，每个分支才都要交出一个 `Result`。这时 `Ok` 那一支交 `Ok(…)`，`Err` 那一支交 `Err(…)`。别的情况不是这样。前面 `parse_ports` 里，`match` 的值交给了变量 `a`，成功那一支交的就是数字 `port`。本章开头 `main` 里那个 `match`，两支都只是打印一句话。

### 错误二：在 `main` 里用了 `?`，可 `main` 没写成返回 `Result`

```rust,ignore
// Rust —— ❌ main 什么都不返回，? 没有地方可以交回错误
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|error| format!("not a port: {error}"))
}

fn main() {
    let port = parse_port("8080")?;
    println!("listening on {port}");
}
```

这次的报错长一些。下面同样只留最重要的几行，中间和结尾省略的几行先不用看：

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:7:34
  |
6 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
7 |     let port = parse_port("8080")?;
  |                                  ^ cannot use the `?` operator in a function that returns `()`
```

按三处来看：

- **结论**（第一行）：意思是“`?` 运算符只能用在返回 `Result` 或者 `Option` 的函数里”。`operator` 是“运算符”。括号里那一长串先不用管。`E0277` 这一章前面见过，就是这条报错的编号。
- **地点**（第二行）：`src/main.rs:7:34`，第 7 行、第 34 个字符。正是那个 `?`。
- **箭头**（`-->` 下面五行里的记号）：第 6 行 `fn main() {` 下面的 `---------` 说的是一件事。要用 `?`，这个函数得返回 `Result` 或者 `Option`。第 7 行的 `^` 指着 `?`。它后面那句的意思是“不能在一个返回 `()` 的函数里用 `?` 运算符”。`()` 就是“没有值”，第 4 章讲过。

为什么错：`?` 的本事，是出错时替你 `return Err(…)`。可 `fn main() {` 没说要交回什么，这个 `Err` 没地方放。前面几章见到的 `main` 都是这样写的。所以第一次在自己写的程序里试 `?`，多半会先撞上这条报错。

怎样改：让 `main` 返回一个 `Result`，末尾补上 `Ok(())`。错误类型可以自己选，这里选这一章一直用的 `String`：

```rust
// Rust —— ✅ 让 main 返回 Result，? 就有地方交回错误了
fn parse_port(text: &str) -> Result<u16, String> {
    text.parse().map_err(|error| format!("not a port: {error}"))
}

fn main() -> Result<(), String> {
    let port = parse_port("8080")?;
    println!("listening on {port}");      // listening on 8080
    let port = parse_port("http")?;       // 这里失败：main 带着这个 Err 返回
    println!("listening on {port}");
    Ok(())
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 6 行是 `fn main() -> Result<(), String> {`。`main` 说好了：交回一个 `Result`。成功交回 `Ok`，失败交回 `Err`，错误类型是 `String`。括号里的 `()` 是“没有值”，第 4 章讲过。`main` 成功时不需要交什么值，所以写它。
- 第 7 行和第 8 行照旧。第一次调用成功，打印 `listening on 8080`（正在监听 8080 端口）。
- 第 9 行第二次调用失败。`?` 让 `main` 带着这个 `Err` 返回。第 10 行不会运行。
- 第 11 行是 `Ok(())`，分两层看。外面一层是 `Ok(`，意思是“成功了”。里面一层是 `()`，意思是“没有值”。合起来就是“成功了，但没有值要交”。这一行后面没有分号。它是 `main` 要交出去的值，所以不加分号。第 4 章讲过。前面几章的 `main` 不交什么东西，所以不用写这一行。

改完的结果：把这段换进去，运行 `cargo run`，先打印 `listening on 8080`。接着打印 `Error: "not a port: invalid digit found in string"`，程序以退出码 1 结束。`Error:` 后面带着引号，是 `{:?}` 那种给程序员看的写法。退出码在哪看？程序停下以后，cargo 会多打印一行红字，以 `error: process didn't exit successfully` 开头，结尾是 `(exit code: 1)`。退出码就在这一行里看。要是想让程序出了错也接着往下跑，就别用 `?`。像下面错误三的改法那样，用 `match` 自己处理。

### 错误三：对用户给出的东西用 `unwrap()`，程序崩了

```rust,ignore
// Rust —— ❌ 用户输入什么都可能，这里却硬把结果取出来
fn read_year(text: &str) -> u16 {
    text.parse().unwrap()
}

fn main() {
    println!("born in {}", read_year("2010"));
    println!("born in {}", read_year("twenty ten"));
}
```

这段代码能编译。`read_year` 是“读出年份”，`year` 就是“年份”。运行它，先打印 `born in 2010`（出生于 2010 年）。轮到第二次调用，程序崩溃。屏幕上接着出现的是：

```text
thread 'main' (32240) panicked at src/main.rs:3:18:
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

这三行怎么读，一行一行看：

- **第一行说地点。** `thread` 是“线程”，第 2 章讲过。`'main'` 是你的程序一开始就在跑的那一个。`panicked` 是“崩了”。后面是地点：`src/main.rs` 第 3 行、第 18 个字符。数一下，第 3 行的第 18 个字符正是 `unwrap` 的 `u`。`'main'` 后面括号里的数字，每次运行都不一样，不用管它。
- **第二行说原因，它是重点。** 它是 ``called `Result::unwrap()` on an `Err` value``。意思是“对一个 `Err` 用了 `unwrap()`”。冒号后面是那个错误的模样。`ParseIntError` 是 `parse` 失败时交回的错误类型。花括号里的 `kind` 是“种类”。`kind: InvalidDigit` 是这个错误自带的一项说明，记着它是哪一种错。`InvalidDigit` 就是“无效数字”：文字里有变不成数字的字符。
- **第三行是一条提示。** `note` 就是“提示”。它的意思是：设一个叫 `RUST_BACKTRACE` 的环境变量，程序就会把出错的经过一行一行打印出来。现在不用管它。

然后程序以退出码 101 结束。退出码在哪看？程序停下以后，cargo 会多打印一行红字，以 `error: process didn't exit successfully` 开头，结尾是 `(exit code: 101)`。前面错误二改完的程序，出了错以退出码 1 结束。那一行结尾就是 `(exit code: 1)`。崩溃是 101，两回事。

为什么错：`"twenty ten"` 变不成数字，`parse` 交回的是 `Err`。`unwrap()` 碰到 `Err` 就让程序崩溃。编译器不拦，因为 `unwrap()` 这个调用本身没写错。错的是拿它去处理用户给出的东西。前面“进阶：错误也是一个值”那一节说过：用户给出的东西出错，调用的人处理得了，该返回 `Err`。程序一崩，后面的事全停了。

怎样改：让函数把失败交回去，由调用的人决定怎么办：

```rust
// Rust —— ✅ 失败也是一个结果：交回去，让调用的人决定
fn read_year(text: &str) -> Result<u16, std::num::ParseIntError> {
    Ok(text.parse()?)       // 变不成数字：? 把 Err 原样交回去
}

fn main() {
    match read_year("twenty ten") {
        Ok(year) => println!("born in {year}"),
        Err(error) => println!("that is not a year: {error}"),   // that is not a year: invalid digit found in string
    }
}
```

上面这段 Rust 代码做的事，逐行看。行号一样把第一行注释算进去。

- 第 2 行，`read_year` 的返回类型改成了 `Result<u16, std::num::ParseIntError>`。`std::num` 读作“std 里面的 num”。`num` 是 number（数字）的缩写。`ParseIntError` 就放在那里。错误类型为什么不用 `String`？因为这一行是把 `parse` 的错误原样交回去，没有改它。
- 第 3 行是函数交出来的值，后面没有分号。这一行分两层。里面一层，`text.parse()?` 试着把文字变成数字。成功了，`?` 交出那个数字。失败了，`read_year` 在这一行返回，把 `Err` 原样交回去。外面一层，`Ok(…)` 把成功的数字装起来。
- 第 6 行到第 11 行，`main` 用 `match` 分两种情况。这次是 `main` 自己决定怎么办：成功打印 `born in …`，失败打印一句说明，程序不崩。

改完的结果：把这段换进去，运行 `cargo run`。它只打印一行 `that is not a year: invalid digit found in string`（这不是一个年份：文字里有变不成数字的字符）。把 `"twenty ten"` 换成 `"2010"` 再运行，打印 `born in 2010`。以后看到 `panicked at`，先找地点。再往下看原因那一行。对 `Err` 调用 `unwrap()` 引起的崩溃，原因是一句固定的话。就是 ``called `Result::unwrap()` on an `Err` value``。别的崩溃，原因各不相同。比如前面 `names[5]` 那次，说的是下标越界。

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

<details>
<summary><strong>🏋️ 练习：把“没有”变成带说明的错误</strong>（点击展开）</summary>

**挑战**：一张成绩表里存着几个同学的成绩。写一个查找函数：找得到，就交回成绩。找不到，就交回一句说明“谁没有成绩”，而不是一个光秃秃的 `None`。再在 `main` 里，对一个在表里的人和一个不在表里的人各调用一次。

1. 先看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，第 2 章讲过。它的最后要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。
2. 用 `cargo new score` 创建项目，再 `cd score` 进入它。进入以后，提示符的最后是 `score` 就对了。不是的话，用文件资源管理器打开 `score` 文件夹，在地址栏输入 `powershell`，按回车。终端就开在这个文件夹里。
3. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
4. 把 `src/main.rs` 换成下面两段，中间空一行。中文注释可以不打。
5. 第二段不用改。它是本章开头的老写法：用 `match` 分成功和失败两种情况。把第一段的 (1) (2) 两处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。

```rust,ignore
use std::collections::HashMap;

fn score_of(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, String> {
    let score = scores.get(name).copied()   // Option<u32>：找到是 Some(成绩)，找不到是 None
        .ok_or(/*  */)?;                     // (1) 没找到：造一句说明，形如 "there is no score for Alan"
    /*  */                                   // (2) 成功：把成绩装进 Ok 交回去
}
```

```rust,ignore
fn main() {
    let scores = HashMap::from([("Ada", 95), ("Grace", 88)]);
    for name in ["Ada", "Alan"] {
        match score_of(&scores, name) {
            Ok(score) => println!("{name} scored {score}"),      // Ada scored 95
            Err(message) => println!("{message}"),               // there is no score for Alan
        }
    }
}
```

6. 先认识几个名字。`scores` 是“成绩表”，`name` 是“名字”，`score_of` 是“查出谁的成绩”。`HashMap<&str, u32>` 是一张字典：键是一段文字，值是一个数，第 5 章讲过。第二段的 `HashMap::from([...])` 用括号里的几对值直接造一张表。
7. 第一段的第 4 行和第 5 行合起来是一句，分开看。`scores.get(name)` 按名字查表，交回 `Option<&u32>`：找到了是一个指向数字的引用。`.copied()` 把数字本身复制出来，得到 `Option<u32>`。第 6 章讲过。
8. 第 5 行的 `ok_or` 只在盒子是 `None` 时才起作用。它把 `None` 换成一个 `Err`，里面装着你交进去的东西。是 `Some` 它不动。前面“用一个表达式处理 `Result`”那一节讲过。紧跟的 `?` 看到 `Err`，就让 `score_of` 带着它返回。
9. 提示。(1) 写 `format!("there is no score for {name}")`。`format!` 第 3 章讲过，它把拼好的话当作一个 `String` 交给你。这句话的意思是“没有谁的成绩”。(2) 想想前面错误三的改法里，`read_year` 是怎么把一个数装进 `Ok` 交回去的。照着写，把 `score` 装进 `Ok`。这里不要再加 `?`。第 5 行末尾那个 `?` 已经把数字取出来了，到这一行 `score` 已经是一个 `u32`。这是函数的最后一行，末尾不要加分号。
10. 运行 `cargo run`，应该打印两行：`Ada scored 95`（Ada 得了 95 分）、`there is no score for Alan`（没有 Alan 的成绩）。
11. 再想一想：把第 5 行末尾的 `?` 去掉，会怎样？先猜，再试。

<details>
<summary>🔑 参考答案</summary>

```rust
use std::collections::HashMap;

fn score_of(scores: &HashMap<&str, u32>, name: &str) -> Result<u32, String> {
    let score = scores.get(name).copied()   // Option<u32>
        .ok_or(format!("there is no score for {name}"))?;   // None → Err(一句说明)
    Ok(score)                               // 成功：交回 Ok(成绩)
}
```

`main` 不用改，就是题目里第二段。

再想一想：去掉 `?` 以后，`score` 变成了一个 `Result<u32, String>`，不再是 `u32`。下一行想把它装进 `Ok`，类型对不上。编译器报 `E0308`，报错里有一句 ``expected `u32`, found `Result<u32, String>` ``。意思是“要的是 `u32`，找到的却是一个 `Result`”。

**关键要点**：`None` 只说“没有”，说不出为什么没有、缺的是谁。`ok_or` 在“没有”变成 `Err` 的那一步把说明写上。`?` 再把这个 `Err` 原样交回去，调用的人才看得到。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：失败了再试一次</strong>（点击展开）</summary>

**挑战**：向设置服务要一项设置，网络不好时它会失败。写一个“最多试几次”的函数：某一次成功了，就把值交回去。每失败一次打印一行说明，然后接着试。试完还不行，才交回 `Err`。

1. 看一眼提示符。它的最后要是某个项目的名字，比如 `score`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new retry` 创建项目，再 `cd retry` 进入它。
2. 进入以后，提示符的最后是 `retry` 就对了。不是的话，用文件资源管理器打开 `retry` 文件夹，在地址栏输入 `powershell`，按回车。终端就开在这个文件夹里。
3. 输入法保持在英文。把 `src/main.rs` 换成下面两段，中间空一行。
4. 第一段是题目给定的，不要改。它假装前两次调用总是失败。把第二段的两处 `/*  */` 换成真正的代码。

```rust,ignore
fn fetch_setting(name: &str, attempt: u32) -> Result<String, String> {
    if attempt < 3 {
        Err(String::from("the network is down"))   // 假装前两次总是失败
    } else {
        Ok(format!("{name} is ready"))
    }
}

fn main() {
    println!("{:?}", fetch_with_retry("port", 3));   // Ok("port is ready")
    println!("{:?}", fetch_with_retry("host", 2));   // Err("gave up on host after 2 tries")
}
```

```rust,ignore
fn fetch_with_retry(name: &str, tries: u32) -> Result<String, String> {
    for attempt in 1..=tries {
        match fetch_setting(name, attempt) {
            /*  */   // (1) 成功：带着 value 离开函数，交回 Ok(value)
            Err(error) => println!("attempt {attempt} for {name} failed: {error}"),
        }
    }
    /*  */   // (2) 每一次都失败了：交回 Err，里面是一句形如 "gave up on host after 2 tries" 的说明
}
```

5. 先认识几个名字。`fetch_setting` 是“取设置”，`name` 是设置的名字。题目里用了两个：`port`（端口）和 `host`（主机）。`value` 是“值”。前两次 `fetch_setting` 交回 `Err`，消息是 `the network is down`（网络断了）。第三次起交回 `Ok`，消息是 `… is ready`（……准备好了）。
6. `fetch_with_retry` 是“取不到就再试”，`tries` 是“最多试几次”。循环里的 `attempt` 是“现在是第几次尝试”。它俩只差几个字母，别看混。`1..=tries` 是“从 1 数到 `tries`，两头都算”。
7. 第二段的循环里，`match` 分两种情况。失败那一支题目已经写好：打印一行说明。`failed` 是“失败了”。成功那一支和循环走完以后的事，留给你写。
8. 提示。(1) 写 `Ok(value) => return Ok(value),`。`return` 让函数立刻结束，把 `Ok(value)` 交回去。它离开的是整个函数，不只是循环。循环里剩下的次数不再试。
9. (2) 想想前面错误一的改法里，`Err(format!("not a port: {error}"))` 是怎么把一句说明装进 `Err` 的。照着写，引号里是 `gave up on {name} after {tries} tries`。`gave up` 是“放弃了”。这是函数的最后一行，末尾不要加分号。
10. 运行 `cargo run`，应该打印六行：`attempt 1 for port failed: the network is down`、`attempt 2 for port failed: the network is down`、`Ok("port is ready")`、`attempt 1 for host failed: the network is down`、`attempt 2 for host failed: the network is down`、`Err("gave up on host after 2 tries")`。
11. 再想一想：循环走完以后，为什么还能交回 `Err`？

<details>
<summary>🔑 参考答案</summary>

```rust,ignore
fn fetch_with_retry(name: &str, tries: u32) -> Result<String, String> {
    for attempt in 1..=tries {
        match fetch_setting(name, attempt) {
            Ok(value) => return Ok(value),                    // 成功了：带着值离开函数
            Err(error) => println!("attempt {attempt} for {name} failed: {error}"),
        }
    }
    Err(format!("gave up on {name} after {tries} tries"))   // 每一次都失败了
}
```

第一段不用改，就是题目里那段。

再想一想：循环里每一次失败都只打印一行，没有 `return`。所以循环会一轮一轮走完。走完以后，函数接着往下走。最后一行就是它交回去的东西。这一行末尾没有分号，第 4 章“代码能算出一个值”讲过。

**关键要点**：失败是一个值，所以“重试”就是一个普通的循环。成功用 `return Ok(…)` 离开。失败记一笔再试。最后把“试过了还是不行”交回给调用的人。JavaScript 里，同样的事要用 `try`/`catch` 包住每一次调用。

</details>
</details>

***
