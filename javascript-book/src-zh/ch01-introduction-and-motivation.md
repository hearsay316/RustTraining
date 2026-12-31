## 引言与动机

> **你将学到什么：** Rust 的快和安全是从哪里来的（提前编译好、没有垃圾回收、类型由编译器检查）；`Option<T>`、`Result<T, E>` 和 `&mut` 怎样帮你消灭那些在 JavaScript 里常见的错误；什么时候选 Rust，什么时候选 JavaScript，什么时候两个一起用；还有，你每天在用的哪些工具，其实已经是 Rust 写的了。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **动机（motivation）**：为什么要做一件事的理由。这一章讲的是“为什么要学 Rust”。
> - **Rust**：一门编程语言，也就是一套和计算机“说话”的规则。它的特点是跑得快，而且不容易出错。
> - **JavaScript**：另一门编程语言。网页上的按钮、菜单和动画几乎都是它写的；配上 Node.js，它也能在电脑上直接运行。本书拿它来和 Rust 对比。
> - **Node.js**：一个用来运行 JavaScript 程序的软件，下面有时简称 Node。
> - **编译（compile）**：程序运行之前，先把代码整篇翻译成计算机能直接执行的指令。做这件事的程序叫**编译器**（compiler）。Rust 的编译器很严格：代码有问题，它就不放行。
> - **运行时（run time）**：程序正在跑的那段时间。本书说“运行时的错误”，指的是程序跑到一半才冒出来的错误。
> - **垃圾回收（garbage collection）**：JavaScript 自动回收“没人再用的值”所占内存的办法。负责这件事的部分叫垃圾回收器。
> - **内存（memory）**：程序运行时存放数据的地方，可以想成一排带编号的储物格。
> - **值（value）**：程序里存放的一样数据，比如一个数字、一段文字。
> - **类型（type）**：一个值“属于哪一类”的标签，比如“数字”“一段文字”。有了标签，程序就知道这个值能怎么用。
> - **函数（function）**：取了名字、可以反复执行的一段代码。
> - **对象（object）**：把几个值打包在一起的东西。
> - **`Option<T>`**：Rust 里表示“可能有值，也可能没有”的类型。
> - **`Result<T, E>`**：Rust 里表示“一件事要么成功、要么失败”的类型。
> - **`&mut`**：Rust 里的一个写法，意思是“把东西借出去用，并且允许对方修改”。

你如果写过 JavaScript，就见过它出错的几种样子：一个值其实是 `undefined`（这里没有值）；一个 Promise（“以后才会有结果”的凭证）失败了，却没有任何代码在等它处理；一个对象被某个函数悄悄改掉了。没写过 JavaScript 也没关系：这一章遇到的每个词，都会在它出现的地方解释清楚。这一章不讲语法（语法从第 2 章开始讲），它只回答两个问题：Rust 做事有哪些不一样？它和你手里的 JavaScript 是什么关系？

先打个比方。这个比方整章都会用到。

> **💡 生活比喻**
> 做饭之前先把菜谱从头看一遍，是**编译期**：程序还没跑，编译器在检查你的代码。真正开火炒菜，是**运行时**：程序正在跑。JavaScript 像一个边看菜谱边做菜的厨师：菜谱写错了，也是做到那一步才发现。Rust 像先把菜谱检查一遍，确认每一步都写得通，再开始做菜。
>
> 对应到程序里：菜谱是你的代码；检查菜谱的是编译器；开火炒菜是程序运行。

### 这本书是怎么安排的

这本书分成四个部分。

- **第一部分**（第 1 到 12 章）讲 Rust 语言本身。每个知识点都先写 JavaScript（或 TypeScript）的写法，再写 Rust 的写法。
- **第二部分**（第 13、14 章）讲线程、`async`/`await` 和 Promise 的对比、`unsafe` 代码、WebAssembly，以及测试。
- **第三部分**（第 15、16 章）讲怎样一步一步把一个 JavaScript 项目换成 Rust，以及该用哪些 crate（Rust 的包）。
- **最后的综合大项目**（第 17 章）带你做一个短链接服务的 API。

读代码时请记住两个记号。❌ 标在一行出错的代码上：这一行几乎总是被注释掉了（前面加了 `//`，计算机不会执行它），注释会告诉你它错在哪里。✅ 标在正确的写法上，它总是紧跟在一个错误写法的后面。

> **📖 名词解释**（上一段提到的词，现在只要混个眼熟）
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法。你可以给变量（给一个值起的名字）和函数写上类型，让一个检查程序在运行之前帮你查一遍。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。第 13 章会讲几个工人怎样一起干活。
> - **Promise**：JavaScript 里“以后才会有结果”的凭证。你发起一件要等的事，JavaScript 先给你一张凭证，事办完了再凭它取结果。
> - **`async` / `await`**：JavaScript 里处理“要等的事”的两个关键字（语言里留给自己用、有固定意思的词）。`async` 用来标记一个“中间可以停下来等”的函数，`await` 的意思是“在这儿等它的结果”。
> - **`unsafe` 代码**：拆掉安全护栏的一小块地方。在那里编译器不再替你把关，出了问题你自己负责（第 14 章）。
> - **WebAssembly**：一种给编译好的程序用的格式，浏览器和 Node.js 都能运行它。下面有一节专门讲。
> - **测试（testing）**：专门写一些代码，用来检查别的代码做得对不对。
> - **crate**：Rust 的“包”（package），也就是一份写好的、可以拿来用的代码。
> - **API**：一个程序提供给别的程序使用的“办事窗口”。比如第 17 章要做的短链接服务，别的程序就是通过它的 API 请它把长网址变短。

***

## 为什么值得学 Rust

> **📖 名词解释**（这一节用到的词）
> - **JavaScript 引擎**：真正负责运行 JavaScript 代码的程序。Node.js 用的是 V8，Chrome 这类浏览器里也是它。
> - **机器码**：计算机芯片能直接执行的指令。编译，就是把人写的代码翻译成机器码。
> - **即时编译（just-in-time compilation，JIT）**：一边运行程序，一边把代码翻译成机器码。
> - **预热（warm-up）**：程序刚开始运行时，常用的代码还没翻译成机器码，要先跑一会儿才达到正常速度。
> - **CPU 密集型 / I/O 密集型**：CPU 是计算机里负责计算的部件。一个程序的时间主要花在计算上，叫 CPU 密集型；主要花在等外面的数据上（读数据库、等网络），叫 I/O 密集型。I/O 是“输入 / 输出”的缩写。
> - **内存安全（memory safety）**：程序不会去碰不该碰的内存，比如一块已经释放、可能已经被别的东西占用的内存。
> - **所有权（ownership）**：Rust 里每个值都有唯一的主人。主人走了，这个值占的内存就被释放（第 7 章）。
> - **模块（module）**：一段可以单独拿来用的代码。
> - **前端（front end）**：用户在浏览器里看到、点到的界面部分。
> - **DOM**：浏览器为网页做的一棵“对象树”，页面上的每个按钮、每段文字都是树上的一个对象。

### 性能可以预期

Node.js 把你写好的文件交给 V8。V8 一拿到文件就开始运行，一边运行，一边把那些用得最多的函数翻译成机器码。这就是即时编译（JIT）。

这带来两件事。第一，Node.js 程序需要时间预热：刚开始跑的那一段，代码还没翻译成机器码，速度要慢一些。第二，V8 里有一个垃圾回收器，专门回收没人再用的对象占的内存。它时不时出来工作一轮；有一部分工作在做的时候，程序得停下来等。

Rust 是提前编译的：`cargo build` 在程序运行之前，就把整个程序翻译成机器码。没有预热这回事，也没有垃圾回收器；一个值占的内存，在它的主人消失的那一刻就被释放（第 7 章）。

> **💡 生活比喻**
> 开一场国际会议，请同声传译：发言人一边讲，译员一边翻，讲到后面常用的句子越翻越顺。这就像 JavaScript 的即时编译和预热。会议开到一半，有人推着小车进来收废纸，大家得稍等一下，这就像垃圾回收。Rust 的做法是开会前就把整份讲稿翻译好、印成册子，人手一本，开会时直接照着念；而且每样东西上都写着主人的名字，主人离场时自己带走，用不着谁来收。
>
> 对应到程序里：讲稿是你的代码；同声传译员是 V8；印好的册子是机器码；收废纸的小车是垃圾回收器；写了名字的东西是有主人的值，“主人离场时自己带走”就是所有权释放内存。

要是你的程序大部分时间在做计算，比如处理图片、算数字、解析文件，这叫 CPU 密集型的工作，Rust 通常比 Node.js 快：有的场景快很多，有的只快一点。要是程序大部分时间在等数据库或者等网络，这叫 I/O 密集型的工作，两者的差距往往不大，因为两边都在干等着。

到底差多少，请你自己动手测，别只信别人的话。测的时候要用发布构建（`cargo run --release`，第 2 章会讲）。发布构建是给用户用的版本；开发时默认生成的是调试构建（debug build），它为了方便找问题加了很多检查，慢得多，拿它来比不公平。

### 没有垃圾回收，也能保证内存安全

JavaScript 在内存上是安全的：只要还有东西用得到某个对象，垃圾回收器就不会把它收走。Rust 不靠垃圾回收器，也一样安全：在安全的 Rust 里，凡是会读一块已经释放的内存、或者把同一块内存释放两次的程序，编译器根本不让你把它编译出来（`unsafe` 代码可以打破这些规则，第 14 章会讲）。代价是：你得告诉编译器，每个值归谁所有（第 7 章）。这部分是 Rust 里学起来最花时间的。

### 类型是真正管用的

TypeScript 会检查你的类型：你运行一个叫 `tsc` 的检查程序，它把代码查一遍。可是查完之后，它会把类型全部删掉，交出来的还是普通的 JavaScript 代码。从那一刻起，就再没有任何东西在运行时检查一个值是不是对的类型了。

普通的 JavaScript 也有类型：`string`（文字）、`number`（数字）、`boolean`（真或假）、`object`（对象），还有几个别的。但类型是贴在值上的，不是贴在变量上的。程序运行、走到那一行时，引擎才发现类型不对；然后它要么悄悄把值转换一下，要么报错。

Rust 的类型在运行时也“不在”了，但那是另一回事：编译器早就检查过它们了，而且它们已经决定了程序长什么样。一个值的类型，决定了它占多少个字节（byte，计算机计量存储空间用的单位）、它有哪些方法（挂在值上面、用点号调用的函数），以及编译器为它生成什么代码。这一切在程序运行之前就定好了，只做一次；而不是像 JavaScript 那样，运行的时候一遍又一遍地现查。

> **💡 生活比喻**
> JavaScript 的值像没贴标签的收纳盒：里面装的是什么，打开才知道。TypeScript 像打包时给每个盒子贴上了标签，可是发货之前又把标签全撕了，到了地方照样只能打开看。Rust 像按标签定做盒子：标签决定了盒子有多大、能装什么，出厂之前就逐个检查过了。
>
> 对应到程序里：盒子是值；标签是类型；撕标签的是 `tsc`，它检查完就把类型删掉；出厂前的检查员是 Rust 编译器。

### WebAssembly：让 Rust 跑在浏览器和 Node 里

WebAssembly（简称 Wasm）是一种二进制格式，也就是给机器读的格式，专门用来装编译好的程序，浏览器和 Node.js 都能运行它。它不绑定哪一门语言，很多语言都能编译成 WebAssembly，而 Rust 是其中工具做得最好的语言之一。

所以 Rust 可以运行在你的网页运行的地方。网页应用里有一块特别慢，比如缩放一张图片，或者解析一大段文字：你可以把这一块写成一个 Rust 模块，编译成 WebAssembly，再让 JavaScript 像调用函数一样调用它。

WebAssembly 有一件事做不到：它碰不到网页本身。网页在浏览器里是一棵 DOM 树，这棵树只能通过 JavaScript 去碰，所以界面部分还是得用 JavaScript 写。第 14 章会带你做一个这样的模块。

***

## JavaScript 的痛点，以及 Rust 怎么解决

> **📖 名词解释**（读下面的代码要用的词）
> - **bug**：程序里的错误。
> - **变量（variable）**：取了名字的一个值，比如 `cart`。
> - **参数（parameter）**：函数接收的输入。
> - **返回值**：函数做完事交出来的结果。
> - **属性（property）**：对象里的一项。
> - **数组（array）**：把几个值按顺序排成一列。
> - **字符串（string）**：一段文字。
> - **JSON**：一种用文字表示数据的通用格式，服务器发给网页的数据经常用它。
> - **`console.log`**：JavaScript 里往屏幕上打印一行字的办法。
> - **`println!`**：Rust 里做同一件事的办法。
> - **`match`**：Rust 里把一个值的所有情况列出来、每种情况写清楚怎么处理的写法。
> - **`Option` / `Result`**：两个“多选一”的盒子。`Option` 要么是 `Some`（里面有值），要么是 `None`（没有值）；`Result` 要么是 `Ok`（成功，里面有结果），要么是 `Err`（失败，里面有错误）。

下面是六种你很可能遇到过的 bug。每一种都先看 JavaScript 怎么写，再看 Rust 怎么写。

### 运行时的类型错误

JavaScript 的函数，你传什么进来它都收。类型传错了，往往连错都不报：值被悄悄转换了，错的结果就一路往下传。TypeScript 在你写代码的时候就能抓住这种错误。可是从外面来的数据就不一样了：`JSON.parse`（把一段 JSON 文字变成对象）的结果，还有对 `fetch`（向服务器要求数据）拿到的结果调用 `.json()` 得到的数据，在你亲手检查之前，类型都是 `any`。`any` 的意思是“什么都行”，等于没有检查。

```js
// JavaScript —— 传进来的是什么类型，函数就收什么类型
function total(cart) {
  let sum = 0;
  for (const item of cart) sum += item.price;
  return sum;
}
console.log(total([{ price: 10 }, { price: "2" }]));   // "102" —— 不报错，但答案是错的
```

上面这段 JavaScript 代码做的事：函数 `total` 收到一个购物车清单 `cart`，把每件商品的价格 `price` 加进 `sum`，最后把 `sum` 作为结果返回。调用它时传进去两件商品：一件的价格是数字 `10`，另一件的价格是带引号的 `"2"`，也就是一段文字，不是数字。`sum += item.price` 这一行把文字 `"2"` 接在了数字 `10` 的后面，于是得到文字 `"102"`。没有报任何错，但答案是错的。

> **💡 生活比喻**
> JavaScript 的函数像一个什么都肯收的收银员：你递过去一张写着“2”的纸条，他不会说不行，照样把它和 10 元摆在一起，最后告诉你一共“102”。Rust 的函数像一张印好的表格，每一格都标明了“这里只能填数字”：你在格子里写了字，表格交上去之前就会被退回来。
>
> 对应到程序里：收银员和表格都是函数；格子上写的“只能填数字”是类型 `f64`；把表格退回来的是编译器。

```rust
// Rust —— 这个错误在编译时就被挡住了；从外面来的数据，在解析（拆包）成值的那一刻就会被检查
#[derive(serde::Deserialize)]
struct Item { price: f64 }

fn main() {
    // let item = Item { price: "2" };
    // ❌ error[E0308]: mismatched types（类型不匹配；报错里写着 expected `f64`, found `&str`：这里要的是 f64，你给的是一段文字）
    let cart: Result<Vec<Item>, _> = serde_json::from_str(r#"[{"price": 10}, {"price": "2"}]"#);
    match cart {
        Ok(items) => println!("{}", items[0].price),
        Err(error) => println!("{error}"),      // 打印：invalid type: string "2", expected f64 …（“2”是文字，不是 f64）
    }
}
```

上面这段 Rust 代码做的事：`struct Item { price: f64 }` 定义了一个结构体 `Item`。结构体（struct）是 Rust 里把几项数据打包在一起的东西，对应 JavaScript 的对象。`Item` 只有一项 `price`：对象里的一项叫属性，结构体里的一项叫字段。`price` 的类型是 `f64`，也就是带小数的数字。它是 TypeScript 里 `interface Item { price: number }` 的对应物。接口（interface）是 TypeScript 里“规定一个值必须长成什么样”的写法：这个类型的值只能有这一个字段，不能多也不能少。被注释掉的那一行想造一件价格是文字的商品，编译器会报错 `E0308`：类型不匹配，这里要的是 `f64`，你给的是一段文字（`&str`）。

`#[derive(serde::Deserialize)]` 这一行，是让 `serde` 这个 crate 自动生成一段代码，负责把 JSON 文字拆包成 `Item`。`serde_json::from_str` 读的那段 JSON 里，第二件商品的价格又是文字 `"2"`。它不会硬造出一个 `Item` 来，而是返回一个 `Result`：成功时是 `Ok`，里面装着商品清单；失败时是 `Err`，里面装着错误信息。这次拿到的是 `Err`，所以最后打印出来的是错误信息：`"2"` 是文字，不是 `f64`。

请注意一个容易误会的地方：JSON 是程序运行时才读到的，编译器没法提前知道它长什么样。所以对从外面来的数据，Rust 的办法不是“编译时挡住”，而是把“可能失败”写在 `serde_json::from_str` 的返回类型里，逼你处理。

（`r#"…"#` 是 Rust 的一种字符串写法，里面的双引号不用加反斜杠。`serde` 在第 15.1 章细讲。）

### `null` 和 `undefined`

在 JavaScript 里，对象的任何属性都可能是缺的。缺了也没人发现，直到有什么代码真的要用它。

```js
// JavaScript —— find() 找不到时返回 undefined
const users = [{ id: 1, name: "Ada" }];
const user = users.find((candidate) => candidate.id === 2);
console.log(users[0].name);   // "Ada"
// console.log(user.name);    // ❌ TypeError: Cannot read properties of undefined (reading 'name')（不能读 undefined 的属性 name：程序跑到这里就崩了）
```

上面这段 JavaScript 代码做的事：先建了一个用户清单 `users`，里面只有一个用户：编号 `1`，名字 `Ada`。`users.find(...)` 的意思是“在清单里找出第一个编号等于 `2` 的用户”。清单里没有编号 2 的人，所以 `find` 找不到，返回 `undefined`，也就是“这里没有值”。`console.log(users[0].name)` 打印第一个用户的名字，所以打印出 `Ada`。可如果放开被注释掉的那一行，去读 `user.name`，程序就会在运行时崩溃，报出 `TypeError`（类型错误）：不能读 `undefined` 的属性。

```rust
// Rust —— “没有值”也是类型的一部分：Option<T> 要么是 Some(值)，要么是 None
fn name_of(id: u32) -> Option<String> {
    match id {
        1 => Some(String::from("Ada")),
        _ => None,
    }
}

fn main() {
    match name_of(1) {
        Some(name) => println!("hello {name}"),     // 打印：hello Ada
        None => println!("no such user"),
    }
    // println!("{}", name_of(2).to_uppercase());
    // ❌ error[E0599]: no method named `to_uppercase` found for enum `Option<T>` in the current scope（Option 上没有这个方法；这里的类型是 Option<String>）
}
```

上面这段 Rust 代码做的事：函数 `name_of` 收一个编号，返回一个 `Option<String>`。`Option` 是 Rust 的一种枚举（enum），也就是一个“多选一”的盒子：要么是 `Some`，里面装着一个值；要么是 `None`，什么都没有。`Option<T>` 里的 `T` 是个占位符，用的时候换成真正的类型，所以 `Option<String>` 的意思是“要么有一个字符串，要么没有”。编号是 1，`name_of` 就返回 `Some("Ada")`；别的编号，就返回 `None`。

`main` 里的 `match` 把两种情况都列了出来：有名字就打印 `hello Ada`，没有就打印 `no such user`。被注释掉的那一行，想在 `name_of(2)` 的结果上直接调用 `to_uppercase()`（把字母变成大写）。编译器报错 `E0599`：在 `Option` 上找不到这个方法。因为 `to_uppercase` 是盒子里那个 `String` 的方法，你得先说清楚“盒子是空的（`None`）时怎么办”，才拿得到里面的 `String`。

> **💡 生活比喻**
> JavaScript 里，你去开一个盒子找东西，可能打开才发现里面是空的（`undefined`），而你伸手去拿的那一下已经出事了。Rust 的盒子上贴着“可能有、也可能没有”的标记：拿东西之前，你必须先看标记，是空的该怎么办，得先说好。
>
> 对应到程序里：盒子是 `Option`；标记上的“有”是 `Some`，“没有”是 `None`；“先看标记再拿”就是 `match`。

`Option<T>` 只可能是两种情况之一：`Some`（里面有个值）或者 `None`。`to_uppercase` 是里面那个 `String` 的方法，不先决定 `None` 的时候怎么办，你就调用不了它；`match` 是把这件事说明白的办法里最直接的一种。Rust 里根本没有 `undefined`，也没有 `null`，所以 `Cannot read properties of undefined` 这种错误在 Rust 里不可能发生。TypeScript 打开严格模式（strict mode，一组更严格的检查）以后，也会逼你先检查 `find()` 的结果；但它没法知道服务器发来的 JSON 里是不是少了一个字段。第 6 章专门讲 `Option`；JSON 里缺的字段会变成一个 `None`（第 15.1 章会讲）。

### 暗中转换类型

在 JavaScript 里，一个操作需要别的类型时，JavaScript 会自己悄悄把值转换过去。规则是一贯的，但结果常常让人意外。

```js
// JavaScript —— ==、+ 和各种算术运算符，都会先把两边的值转换一下
console.log(1 == "1");          // true
console.log(1 + "1");           // "11"
console.log("5" - 1);           // 4
console.log(Number("abc"));     // NaN —— “not a number”（不是数），它是 number 类型的一个值
console.log(NaN == NaN);        // false
```

上面这段 JavaScript 代码做的事：第一行，`1 == "1"` 拿数字 1 和文字 `"1"` 比较。`==` 只比“值像不像”，它先把文字 `"1"` 转成数字 1，所以结果是 `true`（真）。第二行，`1 + "1"`：加号一遇到文字，就改成“拼接”，把两边接在一起，得到文字 `"11"`。第三行，`"5" - 1`：减号只会做算术，它把文字 `"5"` 转成数字 5，算出 `4`。第四行，`Number("abc")` 想把文字 `"abc"` 变成数字，可它根本不是数字，结果是 `NaN`。`NaN` 是 `number` 类型里的一个特殊值，意思是“这不是一个数”。第五行最有名：`NaN == NaN` 是 `false`，连 NaN 都不等于它自己。

```rust
// Rust —— 转换要自己明明白白地写出来；可能失败的转换，返回的是 Result
fn main() {
    let a = 1;
    let b = "1";
    // println!("{}", a == b);
    // ❌ error[E0277]: can't compare `{integer}` with `&str`（不能拿整数和一段文字比较）
    println!("{}", a.to_string() + b);              // "11"
    // println!("{}", b - a);
    // ❌ error[E0369]: cannot subtract `{integer}` from `&str`（不能从一段文字里减去一个整数）
    let n: i32 = "5".parse().expect("a number");
    println!("{}", n - 1);                          // 4
    println!("{}", "abc".parse::<i32>().is_err());  // true —— 得到的是 Err，不是 NaN
}
```

上面这段 Rust 代码做的事：`a` 是数字 1，`b` 是文字 `"1"`。想直接写 `a == b`，编译器报错 `E0277`：不能拿整数和文字比较。想写 `b - a`，编译器报错 `E0369`：不能从文字里减去整数。想要什么转换，必须自己写出来：`a.to_string()` 明明白白地把数字变成文字，再和 `b` 拼接，得到文字 `"11"`。

Rust 不会替你转换：`1 == "1"` 和 `"5" - 1` 都编译不过。要把文字变成数字，得调用 `parse`。而 `"abc"` 这种文字变不成数字，所以 `parse` 返回的也是 `Result`：要么是 `Ok(5)`，要么是 `Err`。最后一行的 `is_err()` 是在问“它是一个 `Err` 吗”，答案是 `true`：这里得到的是 `Err`，不是 `NaN`。Rust 的整数永远不可能是 NaN。Rust 的 `f64` 和 JavaScript 的 `number` 是同一种小数类型（浮点数），所以 NaN 在那里也是存在的（第 3 章会讲）。`expect` 的意思是：是 `Ok` 就把里面的值交出来，是 `Err` 就让程序停下来报错。第 9 章会讲更好的处理办法。

### 错误跨过了异步的边界

> **📖 名词解释**（这一节的词）
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。
> - **兑现（resolve）/ 拒绝（reject）**：一张 Promise 的两种结局。事办成了叫兑现，办砸了叫拒绝。
> - **控制台（console）**：浏览器或 Node.js 里专门用来显示程序打印内容的地方。
> - **签名（signature）**：函数的第一行，写着函数叫什么、收什么、返回什么。

先说清楚 Promise 和 `async` 函数是怎么配合的。一个 `async` 函数不会在你调用它的地方报错：它交给你的是一张 Promise，结果（成功或者失败）以后都通过这张 Promise 告诉你。如果它失败了，这张 Promise 就是被拒绝的；而如果没有任何代码等着处理这张 Promise，这个错误就没人管了。

```js
// JavaScript —— async 函数把错误变成一个被拒绝（rejected）的 Promise，try/catch 抓不到它
async function loadUser(id) {
  if (id !== 1) throw new Error(`user ${id} not found`);
  return { id, name: "Ada" };
}
try {
  // loadUser(2);           // ❌ 没有 await 也没有 catch：这个 try/catch 永远看不到那个被拒绝的 Promise
  console.log("still running");
} catch (error) {
  console.log("never reached");
}
```

上面这段 JavaScript 代码做的事：`loadUser` 是一个 `async` 函数。传进来的编号不是 1，它就 `throw`（抛出错误并从这里停下）；编号是 1，它就返回一个用户对象。`try { … } catch (error) { … }` 的意思是：“大括号里的代码要是报错，就跳到 `catch` 里去处理。”

关键在注释掉的那一行。如果把它放开，调用 `loadUser(2)`，错误并不会跳进 `catch`：`loadUser` 是 `async` 函数，它的错误被包进了一张被拒绝的 Promise 里。`try { … } catch (error) { … }` 只管大括号里当场报出来的错，管不到一张 Promise 的失败。要管它，得写 `await`（在这儿等它的结果，失败时就在这一行报错），或者给 Promise 加上 `.catch(…)`（专门处理失败的办法）。这里两样都没有，所以这张被拒绝的 Promise 没有任何人管，程序照常往下走，打印 `still running`。

```rust
// Rust —— 函数的签名（第一行）就写明了它可能失败
fn load_user(id: u32) -> Result<String, String> {
    if id != 1 {
        return Err(format!("user {id} not found"));
    }
    Ok(String::from("Ada"))
}

fn main() {
    match load_user(2) {
        Ok(name) => println!("hello {name}"),
        Err(message) => println!("error: {message}"),   // 打印：error: user 2 not found
    }
}
```

上面这段 Rust 代码做的事：`load_user` 的签名写着返回值是 `Result<String, String>`：成功时里面是一个字符串，失败时里面是一段错误信息。编号不是 1，它返回 `Err`，里面装着 `user 2 not found`；编号是 1，它返回 `Ok`，里面装着 `Ada`。`main` 用 `match` 把两种情况都写了出来。这次拿到的是 `Err`，所以打印 `error: user 2 not found`。

`Result<T, E>` 要么是 `Ok`（里面有一个值），要么是 `Err`（里面有一个错误），而且它明明白白写在签名里。调用者要是拿到 `Result` 却不理它，编译器会给出警告。前面那段 JavaScript 代码，在浏览器里只是往控制台打一条错误信息；在 Node.js 里，程序会直接退出。Rust 的 `async` 函数也遵守同样的规则：失败写在返回的类型里，藏不住（第 13 章会讲）。

> **💡 生活比喻**
> 你在快餐店点了一份饭，店员先递给你一张取餐凭证，这就是 Promise。饭做好了，凭证兑现；卖完了，凭证作废，这就是被拒绝。如果你把凭证往口袋里一塞，既没站在取餐口等（`await`），也没交代店员“卖完了就告诉我一声”（`.catch(…)`），那这张作废的凭证就没人管了。
>
> 对应到程序里：取餐凭证是 Promise；点餐是调用 `loadUser`；“卖完了”是被拒绝的 Promise。Rust 的做法更像店员当场把“成功”或“失败”写在单子上交到你手里，你没法装作没看见：这张单子就是 `Result`。

### 共享的可变状态

> **📖 名词解释**（这一节的词）
> - **引用（reference）**：一张“指路牌”，上面写着“东西在那里”，它本身不是东西。
> - **借用（borrow）**：不动所有权，只是向主人借来用一用。写成 `&` 的是只读借：只能看，不能改。写成 `&mut` 的是可写借：可以改。
> - **`Vec`**：Rust 里可以增减的数组。

在 JavaScript 里，`const` 只保证这个变量不能再指向别的东西；它指向的那个对象，这里是数组，任何收到它的函数都照样能改。

```js
// JavaScript —— 收到对象的函数，可以随手改它
const cart = ["bread", "apple"];
function process(items) {
  items.sort();                // 调用者并没有要求排序，但数组被改了
}
process(cart);
console.log(cart);             // ["apple", "bread"] —— 在调用者背后被改掉了
```

上面这段 JavaScript 代码做的事：`cart` 是一个购物车数组，里面有 `"bread"` 和 `"apple"` 两件商品。函数 `process` 收到这个数组以后，调用了 `items.sort()`。`sort()` 是数组自带的排序方法，它会就地把数组排好序，不另做一份副本。`process(cart)` 调用完，再打印 `cart`，顺序变成了 `["apple", "bread"]`。调用 `process` 的人只是想“处理”一下购物车，根本没让它排序，购物车却在背后被改了。

> **💡 生活比喻**
> 你有一本笔记本，同学想借。JavaScript 的做法是：谁拿到手都能翻、能改，你不知道谁在上面写了什么。Rust 的做法是：借的时候就得说清楚，是“只是看看”（`&`），还是“要在上面写字”（`&mut`）。只说“看看”的人动了笔，当场就会被拦下来。
>
> 对应到程序里：笔记本是数组 `cart`；来借的同学是函数 `process` 和 `count`；`&` 是“只是看看”，`&mut` 是“要写字”；当场拦下来的是编译器。

```rust
// Rust —— 函数要改传进来的东西，只能通过 &mut，而调用者那边也必须写上 &mut
fn process(items: &mut Vec<String>) -> usize {
    items.sort();                  // 允许：参数是 &mut
    items.len()
}

fn count(items: &[String]) -> usize {
    // items.sort();
    // ❌ error[E0596]: cannot borrow `*items` as mutable, as it is behind a `&` reference（它只是一个只读的引用，不能当成可变的来用）
    items.len()
}

fn main() {
    let mut cart = vec![String::from("bread"), String::from("apple")];
    println!("{} {}", process(&mut cart), count(&cart));   // 2 2 —— `&mut` 在说：这次调用可能会改 `cart`
}
```

上面这段 Rust 代码做的事：`process` 的参数写的是 `&mut Vec<String>`，意思是“把一个 `Vec` 借进来，而且允许修改”，所以里面调用 `items.sort()` 是允许的。`count` 的参数写的是 `&[String]`，只有一个 `&`，意思是“只借来读一读”；它里面要是调用 `items.sort()`，编译器就报错 `E0596`：它只是一个只读的引用，不能当成可变的来用。`main` 里先调用 `process(&mut cart)`，再调用 `count(&cart)`。两个函数都返回数组的长度，所以打印 `2 2`。

注意 `&mut` 出现了两次：一次在函数的参数里，一次在调用的时候。两处都写上 `&mut`，函数才能改它借来的数据。所以凡是可能改动参数的调用，都很容易找到。没有 `mut` 的变量不能再赋值，也不能被改，这就是为什么 `main` 里的 `cart` 要写成 `let mut cart`。同一条规则还有更大的用处：它不许两段代码同时改同一个值（第 7 章和第 13 章会讲）。

### 沉重的依赖

> **📖 名词解释**（这一节的词）
> - **依赖（dependency）**：你的代码用到的、别人写好的包。
> - **npm**：JavaScript 这边的包管理器，负责下载和管理包。
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、运行、测试。
> - **构建（build）**：把源代码变成可执行文件的过程。**可执行文件**是电脑能直接运行的程序文件。
> - **框架（framework）**：帮你搭好程序骨架的代码，你只要往里面填自己的逻辑。
> - **服务器（server）**：一直在运行、等着回应别人请求的程序。**端口（port）**：同一台电脑上，不同程序各自守的“门牌号”。

一个 Node.js 应用要随身带着它的依赖。`npm install` 会把你的代码用到的每个包，连同这些包自己又用到的包，统统下载到 `node_modules` 文件夹里；程序每次启动，都要从这个文件夹里把它们读进来。Rust 项目也有依赖，但 Cargo 在构建的时候就把它们编译进了你的程序：`cargo build --release` 跑完，得到的是一个可执行文件，启动时不需要再去任何包文件夹里读东西。这并不会让依赖清单变短，它只是让跑起来的程序不再依赖这份清单：那些包已经编进程序里了。

```js
// JavaScript —— 程序启动时，依赖必须已经在 node_modules 文件夹里
import express from "express";
const app = express();
app.get("/", (request, response) => response.send("hello"));
app.listen(3000);
```

上面这段 JavaScript 代码做的事：第一行从 `express` 这个包里取出 `express`。Express 是 JavaScript 里很有名的服务器框架。`express()` 造出一个服务器应用 `app`。`app.get("/", …)` 登记了一条规则：有人在浏览器里打开首页 `/`，就把 `hello` 这句话回给他。`app.listen(3000)` 让服务器守在 3000 号端口上，等着别人来访问。运行它之前必须先 `npm install express`，否则程序一启动就找不到这个包。

```rust
// Rust —— 同样的服务器，用 axum（一个 Rust 写的 Web 框架）来实现，最后编译成一个可执行文件；这是第 15 章的预告
use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/", get(|| async { "hello" }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

上面这段 Rust 代码做的事：用 `axum`，一个 Rust 写的 Web 框架，搭了同一个服务器。`Router::new().route("/", get(…))` 登记了同样的规则：访问 `/`，就把 `hello` 作为回答。`TcpListener::bind("127.0.0.1:3000")` 让服务器守在 3000 号端口上；最后一行开始接待来访者，而且永不停止。里面的 `async`、`.await` 和 `#[tokio::main]` 是 Rust 处理“要等的事”的写法，第 13 章会讲。这段代码是第 15 章的预告：同一个服务器，只比 Express 那段长了几行。在浏览器里打开 http://localhost:3000，看到的就是 `hello`。

> **💡 生活比喻**
> Node.js 程序像一支每次去野餐都要带上整个储藏室的队伍：储藏室（`node_modules`）里放着所有食材，少拿一样就开不了饭，所以每次出门都得整个搬上车。Rust 程序像提前做好的便当：食材已经做进了饭盒里，带上一个盒子（可执行文件）就能走。
>
> 对应到程序里：食材是依赖；把食材做进便当的是 Cargo 的构建过程；便当是可执行文件。食材并没有变少，只是不用每次出门都搬一遍。

***

## 什么时候选 Rust，什么时候继续用 JavaScript

> **📖 名词解释**（这一节的词）
> - **运行时（runtime）**：负责运行某种语言的代码的那个程序。Node.js 和 Deno 都是 JavaScript 的运行时。它和前面说的“运行时（run time，程序正在跑的那段时间）”是两个意思，英文写法上只差一个空格。
> - **后端（back end）**：在服务器上运行、用户看不到的那部分程序。
> - **SDK**：某个服务提供方给出的现成工具包，让你的程序能方便地用它。
> - **命令行工具（command-line tool）**：靠敲命令来使用的程序。你敲一行命令，按回车，它就运行起来，把结果打印给你。
> - **脚本（script）**：写好了以后让电脑自动依次执行的一段代码。

### 这些情况选 Rust

- 你的应用里有一块主要是计算，Node.js 的速度不够用了：比如处理图片或音频、解析很大的文件、压缩、加密。
- 程序必须能立刻启动，而且电脑上不用先装别的运行时。命令行工具就是这样的。
- 正确比写得快更重要：比如一个要处理不可信输入（从外面来的、可能藏着坏内容的数据）的解析器，或者一个一崩溃就要赔钱的服务。
- 你需要让浏览器里的某个模块用 WebAssembly；或者一个服务必须占很少的内存：一个 Rust 进程（process，正在运行中的程序）里没有 JavaScript 引擎，也没有由垃圾回收管理的那片内存。请自己量一量。

### 这些情况继续用 JavaScript 或 TypeScript

- 要做的是用户界面：网页的 DOM 本来就是 JavaScript 的地盘，各种前端框架也是。
- 应用主要是在数据库和 API 之间搬运数据，而且 Node.js 的速度从来没成为过问题。
- 你需要一个 npm 包，而它没有 Rust 的对应物，比如某个服务的 SDK。
- 代码每天都在变，或者依赖一些动态的小把戏，比如 `Proxy`（给对象装一个“中间人”，别人对它的每一次操作都先经过它），或者对象的结构在程序运行时会变：试验性的原型、脚本、内部工具，都是这样。

### 两个一起用

常见的做法不是二选一，而是分工：必须快、或者绝不能出错的那个 WebAssembly 模块或者那个服务，用 Rust 写；界面和它周围的一切，用 JavaScript 写。后端可以继续用 Node.js，只把其中某一个服务换成 Rust。[第 15.2 章 — 逐步采用的策略](ch15-2-incremental-adoption-strategy.md) 讲的是怎样在一个已经有的项目里，一步一步把 Rust 加进来。

***

## 现实世界里的 Rust

> **📖 名词解释**（这一节的词）
> - **工具链（tool chain）**：开发时用到的一整套工具，比如编译器、打包工具、代码检查器。
> - **打包工具（bundler）**：把很多个代码文件合成一个（或几个）文件的工具。
> - **解析器（parser）**：把一段文字按规则读成结构的程序。
> - **代码检查器（linter）**：找出代码里可疑写法的工具。
> - **格式化工具（formatter）**：把代码的缩进、空格和换行排整齐的工具，不改代码的意思。
> - **JSX**：在 JavaScript 代码里直接写页面结构的一种写法。
> - **Next.js / Parcel**：两个 JavaScript 工具。Next.js 是做网页应用的框架，Parcel 是打包工具。

如果你用 Next.js 或者 Parcel，其实你已经跑了好几年的 Rust 程序，只是自己没发觉：JavaScript 的工具链里，有一部分就是 Rust 写的。

| 工具 | 它替你做什么 | 用什么写的 |
|---|---|---|
| Deno | 一个运行 JavaScript 和 TypeScript 的运行时（runtime） | Rust，核心是 V8 引擎 |
| SWC | 一个编译 JavaScript、TypeScript 和 JSX 的编译器 | Rust |
| Turbopack | Next.js 背后的打包工具 | Rust |
| Parcel | 一个给网页应用用的打包工具 | Rust |
| Oxc | JavaScript 的解析器、代码检查器、格式化工具等 | Rust |
| Biome | 一个给网页代码用的格式化工具和代码检查器 | Rust |

公司也在用。Cloudflare 是一家公司，它经营着 Cloudflare 网络，也提供 Workers 平台（在它的服务器上运行你的代码的服务）；它在自己的基础设施里就用 Rust。npm 是 npm 包注册表（registry）背后的公司。包注册表就是存放所有 npm 包的地方。npm 的授权服务是用 Rust 写的：这个服务负责判断，一个用户对一个包能做什么，比如能不能发布它。

***

## 语言哲学：一次对比

**JavaScript 的脾气是：能跑就跑，不轻易抱怨。** 缺了一个值，就给个 `undefined`，不报错；类型不对，就转一下；一个对象随时可以多出一个新的属性。你的代码到底是什么意思，引擎一边跑一边琢磨。这让 JavaScript 很容易上手，也特别灵活；代价是，意外都被推到了运行的时候。

**Rust 的脾气是：程序运行之前，先把一切定下来。** 编译器想知道每一个值的类型、每个值归谁所有；一个函数可能报告的每一种失败，它都要求写进返回类型里。你要付出的是：第一个能跑的版本要等更久，入门的坡更陡。你换回来的是：程序上线以后，行为不会因为数据和预想的不一样而变来变去。

Rust 并不能让 bug 消失：你的逻辑照样可能写错，程序照样可能因为 panic（程序遇到无法继续的错误时直接停下来）而中止。它也不是只能用来写操作系统：网页服务、命令行工具、WebAssembly 模块，都是再平常不过的 Rust 程序。

> **💡 生活比喻**
> 说走就走的旅行像 JavaScript：东西先塞进包里，路上缺什么、带错了什么，到了地方再想办法。出发前列好清单、订好票、检查过证件的旅行像 Rust：准备的时候多花工夫，路上就少出意外。当然，清单再仔细，你也可能订错日期，这就是自己的逻辑写错了。
>
> 对应到程序里：清单是类型和所有权；出发前的检查是编译器的工作；路上发现的意外是运行时的 bug；订错日期是你的逻辑错误，Rust 管不了。

***

## 速查表：Rust 和 JavaScript

| 主题 | JavaScript | Rust |
|---|---|---|
| 什么时候检查代码 | 运行的时候 | 由编译器在运行之前检查 |
| 内存 | 垃圾回收 | 按所有权的规则释放（第 7 章） |
| 表示“没有值” | `null`、`undefined` | `Option<T>`：`Some(value)` 或 `None` |
| 表示“失败” | `throw`、被拒绝的 Promise | `Result<T, E>`：`Ok(value)` 或 `Err(error)` |
| `1 == "1"` | `true` | 编译错误 |
| 修改传进来的参数 | 对象随时可以改 | 只能通过 `&mut` |
| 能在哪里运行 | 浏览器、Node、Deno | 一个原生（native，不用别的运行时帮忙）的可执行文件，或者编译成 WebAssembly 在浏览器和 Node 里运行 |

> 📌 **另请参阅：** [第 2 章 — 上手入门](ch02-getting-started.md) 讲怎样安装 Rust、写出第一个程序；[第 15.2 章 — 逐步采用的策略](ch15-2-incremental-adoption-strategy.md) 讲怎样把 Rust 加进一个已经在跑的项目。

---

## 练习

<details>
<summary><strong>🏋️ 练习：每种语言会怎么做？</strong>（点击展开）</summary>

**挑战**：下面每种情况，分别说出 JavaScript 在运行时会怎么做，Rust 在程序运行之前会怎么做。

1. 一个函数去读 `find()` 结果的 `.name`，而没有任何元素匹配。
2. 一个函数调用 `loadUser(2)`，既没有 `await` 也没有 `catch`，然后 Promise 被拒绝了。
3. 一个函数的参数是 `items: &[String]`，它在里面调用 `items.sort()`。

<details>
<summary>🔑 参考答案</summary>

1. **JavaScript** 抛出 `TypeError: Cannot read properties of undefined (reading 'name')`。**Rust** 拒绝编译：查找返回的是一个 `Option`，只有处理了 `None` 的情况，才拿得到里面的值。
2. **JavaScript** 照常往下跑；稍后 Node.js 报告一个未处理的拒绝（unhandled rejection）并退出，浏览器只是把错误打到控制台。**Rust** 没有藏起来的失败：函数返回一个 `Result`，不理它的话编译器会给出警告。
3. **JavaScript** 悄悄把调用者的数组排了序，没有任何人发现。**Rust** 拒绝编译：`&[String]` 只是把值借出去读，排序需要 `&mut`。

**关键要点**：这些情况，JavaScript 都要等到程序运行的时候才发现。Rust 在程序开始之前就拒绝了其中的大部分，剩下那些则以一个值（`Option`、`Result`）的形式交到你手里，让你没法忽略。

</details>
</details>

***
