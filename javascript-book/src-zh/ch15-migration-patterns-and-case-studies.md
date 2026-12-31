## 迁移模式和案例研究

> **你将学到什么：** 类（class）、`extends` 和 Express 的中间件怎样换成 Rust 的写法；哪个 crate 顶替哪个 npm 包；以及怎样用 axum、clap 和普通的 Rust 重建三个小程序。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **迁移（migration）**：把一个用 JavaScript 写的程序改写成 Rust 的过程。**迁移模式**就是改写时常用的套路：看到 JavaScript 里的某一种写法，就知道该换成 Rust 里的哪一种。
> - **案例研究（case study）**：一个完整的小例子，从 JavaScript 版本一路看到 Rust 版本。这一章有三个。
> - **类（class）**：JavaScript 的一种写法，把几个相关的数据（比如购物车里的商品）和操作这些数据的函数装在一起。
> - **`extends`（继承，inheritance）**：让一个类直接拿来用另一个类已经写好的代码。子类“继承”父类。
> - **Express**：在 Node.js 上写服务器时常用的一个库。服务器就是一直运行着、等人来要东西、要了就给的那个程序。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。用 JavaScript 写服务器、写命令行工具，都靠它。
> - **TypeScript**：给 JavaScript 加上类型标注的一种写法（第 10 章讲过）。这一章的第二个例子用它来写。
> - **中间件（middleware）**：夹在“收到请求”和“正式处理”中间的一段代码，比如先检查对方有没有带对通行证。
> - **crate**：Rust 的“包”：别人写好、你可以直接拿来用的一个库，或者一整个程序。
> - **npm**：JavaScript 的包管理器，管着 JavaScript 的包。Rust 这边管 crate 的工具叫 Cargo。
> - **axum**：Rust 里写服务器用的一个 Web 框架（帮你搭好程序骨架、你只管往里填逻辑的代码），干的活和 Express 差不多。
> - **clap**：Rust 里读取命令行参数用的 crate，干的活和 commander（Node.js 上一个解析命令行参数的包）差不多。

这本书前面几乎每一章都是先看 JavaScript（有时是 TypeScript）怎么写，再看 Rust 怎么写。读到这里，Rust 的大部分你已经学过了，还差的是中间那座桥：手边是一个 TypeScript 文件，该换成 Rust 里的哪种写法？这一章的每一种模式都把两种写法并排摆出来，照着比一比，你就能给自己的代码找到答案。

先打个比方。

> **💡 生活比喻**
> 搬家的时候，东西还是那些东西，只是每样东西在新家里都有了新的位置：书从床头搬到了书架，锅从地上搬进了橱柜。老朋友第一次来，按老经验问“剪刀是不是在电视柜第二个抽屉”，那就找不到了，得记住新家的规矩。
>
> 对应到程序里：搬家就是把程序从 JavaScript 改写成 Rust。东西是数据和对数据的操作，它们本身没有变；变的是放的位置和叫的名字。JavaScript 里的 `class` 搬进 Rust，成了“结构体加 impl 块”；`extends` 搬过去，成了 trait。这一章就是那张“旧家放在哪儿、新家放在哪儿”的对照表。

### 类变成结构体和 impl 块

> **📖 名词解释**
> - **构造函数（constructor）**：写 `new Cart("Ada")` 时自动运行的那个函数，负责把一个新对象造出来、把数据填好。
> - **方法（method）**：写在类里面、用点号调用的函数，比如 `cart.add("apple")`。
> - **结构体（struct）**：Rust 里把几个数据打包在一起的写法（第 5 章讲过）。
> - **impl 块**：Rust 里专门放某个结构体的方法的一段代码。
> - **关联函数（associated function）**：写在 `impl` 块里、但第一个参数不是 `self` 的函数，用 `::` 调用，比如 `Cart::new`。它属于这个类型，不属于某一个具体的购物车（第 5 章讲过）。
> - **模块（module）**：Rust 里把代码分开放的一个个文件或段落。每个模块里的东西默认只有自己人能用（第 8 章讲过）。

类把数据和读写这些数据的方法打包在一起。Rust 把这两样拆开：数据放进 `struct`（结构体），方法放进 `impl` 块，构造函数变成一个关联函数。

```js
// JavaScript —— 一个类：带一个构造函数、一个私有字段和一个方法
class Cart {
  #items = [];                                // 私有（private）：只有这个类自己的方法能碰它
  constructor(user) { this.user = user; }
  add(item) {                                 // 返回加入之后一共有几件商品
    this.#items.push(item);
    return this.#items.length;
  }
}
const cart = new Cart("Ada");
console.log(cart.add("apple"), cart.add("bread"));   // 1 2（加完第一件是 1 件，加完第二件是 2 件）
```

上面这段 JavaScript 代码做的事：`class Cart` 定义了一个叫 `Cart`（购物车）的类。名字前面带 `#` 的 `#items` 是一个**私有字段**：类的外面碰不到它，只能靠类自己的方法去改。`constructor(user)` 是构造函数：`new Cart("Ada")` 造出一个新购物车，同时把 `"Ada"` 存进它的 `user` 属性（对象里的一项数据）。`add(item)` 把一件商品加进 `#items`，然后返回现在一共有几件。所以最后一行打印的是 `1 2`：加完 `"apple"` 是 1 件，加完 `"bread"` 是 2 件。

```rust
// Rust —— 数据放进结构体，方法放进 impl 块，构造函数变成 new()
struct Cart {
    user: String,
    items: Vec<String>,            // 私有：没写 `pub` 的字段，只能在它所在的模块里用
}

impl Cart {
    fn new(user: &str) -> Self {   // 构造函数：一个关联函数（第 5 章讲过）
        Cart { user: user.to_string(), items: Vec::new() }
    }

    fn add(&mut self, item: &str) -> usize {    // &mut self：这个方法要修改购物车
        self.items.push(item.to_string());
        self.items.len()
    }
}

fn main() {
    let mut cart = Cart::new("Ada");        // 写 `let mut`：购物车待会儿要被修改
    let first = cart.add("apple");
    let second = cart.add("bread");
    println!("{} {} {}", cart.user, first, second);   // Ada 1 2 —— 用户名，第一次加完是 1 件，第二次加完是 2 件
}
```

上面这段 Rust 代码做的事：先定义结构体 `Cart`，它有两个字段，`user` 和 `items`。`impl Cart { … }` 里放了两个函数。`new` 是构造函数：它接收一段借来的文字（`&str`），用 `to_string()` 做出一份 `String`，再配一个空的 `Vec`，拼成一个 `Cart` 交回来。`add` 是方法：它把商品加进 `items`，再返回 `items` 的长度。`main` 里造出购物车，调用两次 `add`，最后打印用户名和两次的返回值：`Ada 1 2`。

几处不同，值得你留意：

- `new Cart("Ada")` 变成了 `Cart::new("Ada")`。`new` 在 Rust 里不是关键字，只是大家给“造出一个值”的函数起的习惯名字。
- `this` 变成了 `self`。写 `&mut self`，方法才能修改购物车；写 `&self`，方法只能读。写错了编译器会拦下来，而 JavaScript 里没有这种检查。
- 变量要写 `let mut cart`，否则 `cart.add(…)` 编译不过：因为 `add` 要修改购物车，等于把它可变地借出去（第 7 章讲过）。
- 没写 `pub` 的字段是私有的：只能在它所在的模块里用。

### 继承变成 trait

> **📖 名词解释**
> - **抽象类（abstract class）**：只写了一部分、故意留几个方法空着的类。它自己不能直接 `new`，只能当父类，由子类把空着的方法补上。
> - **子类（subclass）**：用 `extends` 接在另一个类后面的那个类，比如 `class Rect extends Shape` 里的 `Rect`（矩形）。
> - **trait**：能力清单，上面列着“会做哪些事”。一个类型实现了某个 trait，就说明它会做清单上的事（第 10 章讲过）。
> - **默认方法（default method）**：trait 里自带函数体的方法。实现这个 trait 的类型不写也能直接用（第 10 章讲过）。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值。

`extends` 有两种用处：一是在几个类之间共用代码，二是让一个函数能接收任何一个子类。trait 两样都办得到：它的默认方法就是共用的代码，`impl Trait` 就是“任何子类都行”的参数。

```ts
// TypeScript —— 抽象类里放着共用的代码；每个子类把剩下的部分补上
abstract class Shape {
  abstract area(): number;                  // 抽象方法：每个子类都必须自己把它写出来
  describe(): string { return `a shape of area ${this.area()}`; }   // 只写一次，所有子类都能用
}
class Rect extends Shape {
  constructor(public width: number, public height: number) { super(); }   // super() 先运行父类 Shape 的构造函数
  area() { return this.width * this.height; }
}
console.log(new Rect(3, 4).describe());     // a shape of area 12（一个面积是 12 的形状）
```

上面这段 TypeScript 代码做的事：`abstract class Shape`（形状）是一个抽象类。`abstract area()` 只声明“要有 `area` 这个方法”，没有函数体，所以每个子类都得自己把它写出来。`describe()` 写了一次，里面调用 `this.area()`，所有子类都直接拿去用。`class Rect extends Shape` 定义子类 `Rect`：构造函数里写 `public width: number`，这是 TypeScript 的简写，意思是“接收一个参数，同时把它存成同名属性”。`super()` 先运行父类的构造函数，TypeScript 规定这一句不能省。`area()` 返回宽乘高。最后 `new Rect(3, 4).describe()`：面积是 12，所以打印 `a shape of area 12`（一个面积是 12 的形状）。

```rust
// Rust —— 没有 `extends`：trait 里放着共用的代码，每个类型自己去实现它
trait Shape {
    fn area(&self) -> f64;                 // 没有函数体：每个实现 Shape 的类型都要自己写这个方法
    fn describe(&self) -> String {         // 一个默认方法，和上面的 describe() 一样只写一次
        format!("a shape of area {}", self.area())
    }
}

struct Rect {
    width: f64,
    height: f64,
}

impl Shape for Rect {
    fn area(&self) -> f64 {                // 把 trait 要求的那一项补上
        self.width * self.height
    }
}

fn main() {
    let rect = Rect { width: 3.0, height: 4.0 };
    println!("{}", rect.describe());       // a shape of area 12（一个面积是 12 的形状）
}
```

上面这段 Rust 代码做的事：`trait Shape` 是一张能力清单。`area` 没有函数体，谁想当 `Shape`，谁就得自己写；`describe` 有函数体，是默认方法。结构体 `Rect` 自己声明了 `width` 和 `height` 两个字段。`impl Shape for Rect` 把 `area` 补上。`main` 造一个 3 乘 4 的矩形，调用 `describe()`，打印的和 TypeScript 版一模一样：`a shape of area 12`。

对应关系，一条一条看：

- `abstract area()` 变成没有函数体的 trait 方法；`describe()` 变成**默认方法**（第 10 章讲过）；`class Rect extends Shape` 变成 `impl Shape for Rect`。
- 在 Rust 里，字段不会被继承：`Rect` 的两个字段是它自己声明的。所以当很多类型都需要同样的字段时，办法是把这些字段放进一个小结构体，再让每个类型都有一个“这个小结构体”的字段。这叫**组合**（composition）：不去继承，而是把东西装进来。
- 参数 `shape: Shape` 能接收任何子类，它变成 `shape: &impl Shape`。当具体是哪个类型要到运行时才能决定，或者一个列表里要装不同的形状时，改用 `Box<dyn Shape>`。

> **💡 生活比喻**
> 继承像“孩子直接拿来用父母的整套工具”：省事，但父母换了工具，孩子手里的也跟着变，而且自己没法挑。组合像“自己准备一个工具箱，需要什么就放进什么”：箱子里每件工具是独立的，想换就换。
>
> 对应到程序里：父母的整套工具是父类 `Shape` 和它的方法。Rust 里没有“继承一套工具”的写法：共用的代码放在 trait 的默认方法里，谁实现了这张能力清单，谁就能用。自己准备的工具箱，就是自己声明的结构体；把需要的东西（比如一个小结构体）作为字段装进去，这就是组合。

### 中间件变成套起来的函数

> **📖 名词解释**
> - **请求（request，简写 req）**：浏览器或别的程序发给服务器的一条消息，意思是“我要某个网址上的东西”。
> - **响应（response，简写 res）**：服务器发回去的内容。它开头带一个**状态码**（status code）：`200` 表示“成功”，`401` 表示“你没有带对身份证明”，`404` 表示“没找到”。
> - **路由（route）**：“哪个网址交给哪几个函数处理”的登记，比如 `/report` 这个网址。
> - **处理函数（handler）**：真正生成响应的那个函数。
> - **JSON**：一种用文字表示数据的通用格式。`{"revenue":42}` 的意思是“revenue（收入）是 42”。
> - **令牌（token）**：一串只有自己人知道的字符，作用像一张通行证。带着对的通行证，才让你看数据。
> - **箭头函数（arrow function）**：`(req, res, next) => { … }` 这种写法，就是省掉了 `function` 关键字的函数。

在 Express 里，中间件是一个 `(req, res, next)` 这样的函数，括号里的三个参数分别是请求（`req`）、响应（`res`）和一个函数 `next`。它可以修改请求，可以自己直接响应，也可以调用 `next()` 把请求交给下一个函数。一个路由就是一串这样的函数。同样的设计用普通的 Rust 也能写：处理函数是一个“从请求到响应”的函数，中间件是一个把处理函数包一层的函数。

> **💡 生活比喻**
> 办事大厅里，访客要先过门卫这一关。门卫查通行证：通行证不对，就在门口把人打发走，访客根本到不了窗口；通行证对，门卫一挥手“进去”，访客这才走到窗口，由办事员给出答复。大厅还可以设两道岗：第一道登记来访，第二道查通行证，都过了才到窗口。
>
> 对应到程序里：访客是请求（`Request`），他手里的通行证就是令牌（`token` 字段）；门卫是中间件 `require_token`，一挥手“进去”就是 `next()`；窗口里的办事员是处理函数 `report`。两道岗加一个窗口，排起来就是 `logger(require_token(report))`。

```js
// JavaScript —— Express 的中间件，夹在请求和处理函数之间（`app` 是一个 Express 应用）
const requireToken = (req, res, next) => {
  if (req.query.token !== "secret") {       // req.query.token：网址里 ?token=… 后面的值
    return res.status(401).json({ error: "missing token" });   // 在这里直接响应：不调用 next()
  }
  next();                                   // 把请求交给下一个处理函数
};
app.get("/report", requireToken, (req, res) => res.json({ revenue: 42 }));
```

上面这段 JavaScript 代码做的事：`requireToken`（“要求令牌”）是一个中间件。它看 `req.query.token`，也就是网址里 `?token=` 后面的值。这个值不等于 `"secret"`，它就调用 `res.status(401).json(…)`，直接回一份状态码为 401 的 JSON，写着 `missing token`（缺少令牌），后面的函数不用再跑了；等于 `"secret"`，它就调用 `next()` 放行。最后一行登记了一条路由：访问 `/report`（报告）时，先经过 `requireToken`，通过了才交给最后一个函数，由它回一份 `{"revenue":42}`。

```rust
// Rust —— 处理函数是一个“从请求到响应”的函数；中间件是一个把处理函数包一层的函数
struct Request {
    token: Option<String>,                 // 网址里 ?token=… 的值；没有就是 None
}

fn require_token(next: impl Fn(&Request) -> (u16, String)) -> impl Fn(&Request) -> (u16, String) {
    move |req| match req.token.as_deref() {          // as_deref：把 Option<String> 变成 Option<&str>
        Some("secret") => next(req),                 // 闭包要把 next 存下来带着走，所以要写 move
        _ => (401, String::from(r#"{"error":"missing token"}"#)),   // 在这里直接响应：不调用 next
    }
}

fn report(_: &Request) -> (u16, String) { (200, String::from(r#"{"revenue":42}"#)) }

fn main() {
    let app = require_token(report);         // 套好的一个处理函数：先检查，再出报告
    let ok = Request { token: Some(String::from("secret")) };
    let denied = Request { token: None };
    for request in [&ok, &denied] {
        let (status, body) = app(request);
        println!("{status} {body}");          // 200 {"revenue":42}，然后 401 {"error":"missing token"}
    }
}
```

上面这段 Rust 代码做的事：`Request` 结构体只有一个字段 `token`：有令牌就是 `Some(…)`，没有就是 `None`。`require_token` 是中间件：它接收里面那个处理函数 `next`，返回一个新函数（一个闭包）。新函数收到请求后看令牌：是 `"secret"` 就把请求原样交给 `next`，否则直接回 `(401, …)`。`report` 是真正的处理函数：它不看请求（所以参数写成 `_`），直接回 `(200, …)`。返回值是一个二元组：状态码和响应内容。`main` 里把两层套在一起得到 `app`，再造两个请求，一个带着对的令牌、一个不带，分别交给 `app`，于是先打印 `200 {"revenue":42}`，再打印 `401 {"error":"missing token"}`。

- 只有 `require_token` 没有自己先响应，请求才会走到 `report`，和 `app.get` 里排成一串的函数一样。
- 再加一个中间件，就是把同样的动作再做一次：`logger(require_token(report))`，`logger` 在最外面。
- 两个容易踩的坑。第一，这个闭包会被返回，要在函数结束以后继续存在，所以必须用 `move` 把 `next` 搬进闭包里（第 12 章讲过）。第二，`as_deref()` 把 `Option<String>` 变成 `Option<&str>`，这样才能直接和 `"secret"` 比较，而不用再复制一份字符串。

axum 把这种“包一层”的东西叫**层**（layer）：`Router::layer` 包住调用它之前加进路由器的每一条路由，`axum::middleware::from_fn` 把一个 `async fn` 变成一层。层来自 `tower` 这个 crate。

***

## JavaScript 到 Rust 的概念对照表

> **📖 名词解释**（这一节提到的几种 JavaScript 写法）
> - **依赖（dependency）**：一段代码要靠别人提供的东西，比如“现在几点”要靠一个时钟。
> - **构造函数注入**（constructor injection）：不在类里自己造依赖，而是造对象的时候从构造函数把依赖递进去。
> - **单例（singleton）**：整个程序里只有一个、大家共用的那个对象。**模块级**的意思是它写在文件的最外层，不属于任何函数。
> - **流式建造器**（fluent builder）：一行接一行地调用方法，一点点把一个对象搭出来。每个方法都返回“它自己”，所以能接着往下点。
> - **`EventEmitter`**：Node.js 里的一种“广播站”：别人先登记“发生了某件事就告诉我”，事情发生时它挨个通知。
> - **回调函数（callback）**：事先交给对方、让对方“到时候调用”的函数。
> - **通道（channel）**：快递传送带：一头送，一头收（第 13 章讲过）。
> - **`static`**：写在它后面的值，整个程序运行期间一直存在，而且只有一份。
> - **`OnceLock<T>`**：Rust 标准库里的一个“只能填一次”的格子。第一次往里放值，以后再问，它只会把已经放好的值给你。

**构造函数注入**（把依赖从构造函数递进去）在 Rust 里变成两样东西之一。一种是一个带约束的类型参数，比如 `struct Greeter<C: Clock>`，读作“`Greeter` 可以配任何一种会报时的类型 `C`”；另一种是一个 trait 对象 `Box<dyn Clock>`，具体是哪一种时钟，等到运行时再定（第 10 章讲过）。**模块级的单例**变成一个类型是 `OnceLock<T>` 的 `static`：它的 `get_or_init` 第一次被调用时把值填进去，而且每次调用都返回这个值的引用。**流式建造器**还是一个建造器结构体：它的每个方法都把建造器自己（`self`）整个拿走，改完再交回来（返回类型 `Self`），所以能一行接一行地接着调用。**`EventEmitter`** 在 Rust 里没有对应的写法：改用回调函数 `impl Fn(&Event)`，或者 `mpsc::channel`（第 13 章讲过）。

| JavaScript / TypeScript | Rust | 讲解的地方 |
|---|---|---|
| 带构造函数和方法的 `class` | `struct` + `impl` 块，加一个 `new()` 函数 | 本章，以及 [第 5 章 — 数据结构和集合](ch05-data-structures-and-collections.md) |
| `extends`、`interface`（接口） | 一个 `trait`，共用的代码写成默认方法 | 本章，以及 [第 10 章 — trait 和泛型](ch10-traits-and-generics.md) |
| 带数据的联合类型，比如可辨识联合（discriminated union） | 一个各个变体都带着数据的 `enum` | [第 6 章 — 枚举与模式匹配](ch06-enums-and-pattern-matching.md) |
| `Promise<T>`、`async`/`await` | 返回 `Result<T, E>` 的 `async fn`，还有 `.await` | [第 13.1 章 — 异步编程：Promise 与 Future](ch13-1-promises-vs-futures.md) |
| `JSON.parse`、`JSON.stringify` | `serde_json::from_str`、`serde_json::to_string` | [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| `fetch` | `reqwest` | [第 15.1 章 — JS 开发者必备的 crate](ch15-1-essential-crates-for-javascript-developers.md) |
| Express：路由和中间件 | axum：`Router`、处理函数、来自 `tower` 的层 | 本章，以及 [第 17 章 — 综合大项目：做一个短链接服务](ch17-capstone-project.md) |
| npm | cargo | [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) |

## 进阶：迁移不是一句一句照着翻

上面那张对照表，一行是一样东西：旧家放在哪儿，新家放在哪儿。可是照着表把每一样都搬过去，程序还是常常编译不过。因为旧家的东西搬过来了，放的规矩也跟着换了。有些事在 JavaScript 里靠习惯就行，到了 Rust 得按规矩写。这一节讲四个这样的习惯。每个都先看 JavaScript 怎么写，再看 Rust 怎么写。

> **💡 生活比喻**
> 本章开头的比喻里，旧家书堆在床头、锅放在地上，怎么顺手怎么来。新家规定书放书架、锅放橱柜。老朋友按老经验来问剪刀在哪儿，就找不到了。位置之外，新家的规矩还有好几条。旧家每样东西是什么，用的人心里有数就行，不用写出来。新家规定每样东西要贴上标签，写明它是什么。旧家抽屉空着就空着，不用贴什么。新家规定空抽屉要贴一张“空”的标签。旧家出了事，喊一声就行。新家规定出了事要留一张字条，写清楚出了什么事。旧家的东西谁想摆就谁摆。新家规定东西归谁管，搬进去之前就得说好。
>
> 对应到程序里：贴标签写明是什么，是 Rust 里写类型。“空”的标签，是 `Option`。喊一声，是 JavaScript 里的 `throw`（第 9 章讲过）。字条，是 `Result`。东西归谁管，是所有权。老朋友按旧习惯来，就是照着 JavaScript 一句一句翻。

> **📖 名词解释**（这一节的词）
> - **类型（type）**：一个值是数字、文字还是别的。写明了，就是它的类型。第 3 章讲过。
> - **`Option<T>`**：一个盒子，可能有、也可能没有东西。有时是 `Some(值)`，没有时是 `None`。第 6 章讲过。
> - **`Result<T, E>`**：一次可能失败的操作的结果。成功是 `Ok(结果)`，失败是 `Err(说明)`。第 9 章讲过。
> - **`?`**：写在一句的末尾。看到 `Err` 就原样往回交，看到 `Ok` 就把里面的值拿出来。第 9 章讲过。
> - **所有权（ownership）**：每个值有一个主人。主人可以把值借给别人用，也可以整个交出去。第 7 章讲过。

这一节有四段 Rust 代码。想亲手试，照这五步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 找到 `hello` 项目（第 2 章建的）。在终端里输入 `cd hello`，进入它。提示符的最后是 `hello`，就说明对了。找不到 `hello` 了，就在放项目的那个文件夹里运行 `cargo new hello`，再 `cd hello`。
3. 在编辑器里点“文件 → 打开文件夹”，选 `hello`。再点开 `src` 里的 `main.rs`。
4. 把里面的内容全删掉，换成这一节的四段代码里的一段。
5. 在 `hello` 文件夹里的终端运行 `cargo run`，看结果。看完再换下一段。

### 习惯一：不写类型 → 先写清类型

JavaScript 的函数不写类型。传进来的东西是什么，要到运行的时候才知道。加号还有一个脾气：两边有一边是文字，它就不加了，改成把两边接起来。

```js
// JavaScript —— 不写类型：传文字进来也不报错
function add(a, b) {
  return a + b;
}
console.log(add(1, 2));        // 3
console.log(add(1, "2"));      // 12 —— 不是 3。加号把 1 和 "2" 接成了一段文字 "12"
```

上面这段 JavaScript 代码做的事：`add`（相加）把两个东西相加。传两个数字，打印 `3`。第二个传成文字 `"2"`，加号就变成了拼接。打印出来的是文字 `"12"`。没有人提醒你传错了。

Rust 的函数要把每个参数的类型、返回值的类型都写出来：

```rust
// Rust —— 参数和返回值都写上类型；传文字进来，编译不过
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    println!("{}", add(1, 2));             // 3
    // println!("{}", add(1, "2"));        // ❌ error[E0308]: mismatched types（类型对不上）
}
```

上面这段 Rust 代码做的事：第 2 行读作“`add` 收两个 `i32` 整数，交出一个 `i32`”。`->` 后面是返回值的类型。花括号里的 `a + b` 就是交出去的值（第 4 章讲过）。`main` 里调用 `add(1, 2)`，打印 `3`。倒数第二行被注释掉了：它传的是文字 `"2"`，类型对不上，编译不过。想亲眼看，取消那一行的注释，就是把行首的 `//` 删掉。然后运行一次，看完把 `//` 加回去。

- **必须写类型的地方**：函数的参数、函数的返回值、结构体的字段。
- **可以不写的地方**：`let` 的后面。编译器看你给的值，自己定出类型。这叫类型推断（第 3 章讲过）。

在 JavaScript 里，传错东西要等那一行运行了才出事，而且悄悄算出一个错的数。在 Rust 里，它在编译这一步就被拦下了。

### 习惯二：到处用 null → 用 Option，先分清有没有

JavaScript 里，“没有”就是 `null` 或 `undefined`。它像别的值一样到处传。用的人忘了检查，它就悄悄参与计算。

```js
// JavaScript —— 找不到就给 null；用的人忘了检查，就算出一个错的数
function findPrice(name) {
  if (name === "apple") return 4;
  return null;                         // 没有这件商品
}
console.log(findPrice("apple") + 1);   // 5
console.log(findPrice("pear") + 1);    // 1 —— null 被当成 0，没人提醒
```

上面这段 JavaScript 代码做的事：`findPrice`（查价格）查一样商品的价格。查到就交出数字，查不到就交出 `null`。调用的人直接加 1。苹果有价格，得 `5`。梨没有价格，`null + 1` 得 `1`。程序没报错，数却是错的。

Rust 没有 `null`。“可能有、也可能没有”写进类型里，叫 `Option`（第 6 章讲过）。它是一个盒子：有东西是 `Some(值)`，没有是 `None`。

```rust
// Rust —— 返回类型写 Option<i32>：可能有，也可能没有。用之前必须先分两种情况
fn find_price(name: &str) -> Option<i32> {
    if name == "apple" { Some(4) } else { None }
}

fn main() {
    match find_price("pear") {
        Some(price) => println!("costs {}", price + 1),   // 有：把里面的数拿出来用
        None => println!("no such item"),                 // 没有：照你事先想好的办法办
    }
}
```

上面这段 Rust 代码做的事：`find_price` 的返回类型是 `Option<i32>`。意思是“可能有、也可能没有一个 `i32`”。花括号里的 `if` 分两种情况：查到算出 `Some(4)`，查不到算出 `None`。两边各算出一个值，整个 `if` 就是函数交回的值，不用写 `return`（第 4 章讲过）。

`main` 里用 `match` 分两种情况（第 6 章讲过）。是 `Some(price)`，就把盒子里的数交给 `price`，打印 `costs`（花费）和价格加 1。是 `None`，就打印 `no such item`（没有这件商品）。这次查的是梨，所以打印 `no such item`。

想跳过“分情况”，直接写 `find_price("pear") + 1`？编译器不放行。它要等你说清楚“没有的时候怎么办”。另一条路是给个默认值：`find_price("pear").unwrap_or(0)`。盒子空着就用 0，相当于 JavaScript 的 `?? 0`（第 6 章讲过）。

### 习惯三：出了错就 throw → 交回 Result，用 ? 往上传

JavaScript 的做法是 `throw`：一出错就把一个错误抛出去，这一行下面的代码不跑了。调用的人得记得用 `try … catch` 接住。可是从函数的名字上，看不出它会不会抛。

```js
// JavaScript —— 出错就 throw：从函数名字上看不出来，调用的人得记得 try … catch
function triple(text) {
  const count = Number(text);
  if (Number.isNaN(count)) throw new Error("not a number");   // 抛出错误，下面不跑了
  return count * 3;
}
try {
  console.log(triple("x"));             // 想用结果，得先包在 try 里
} catch (e) {
  console.log("failed: " + e.message);  // failed: not a number
}
```

上面这段 JavaScript 代码做的事：`triple`（乘三）想把一段文字变成数字，再乘 3。文字是 `"x"`，变成的不是数字，它就 `throw` 一个错误。`try` 里那句打印没有机会运行。程序跳进 `catch`，打印 `failed: not a number`（失败：不是数字）。

Rust 的做法是 `Result`（第 9 章讲过）。可能失败的函数，交回的要么是 `Ok(结果)`，要么是 `Err(说明)`。会不会失败，写在返回类型里，一眼就能看见。

```rust
// Rust —— 可能失败就交回 Result；调用的人用 ? 把 Err 原样往上传
fn triple(text: &str) -> Result<i32, String> {
    let count = text.parse::<i32>().map_err(|_| String::from("not a number"))?;
    Ok(count * 3)
}

fn main() {
    println!("{:?}", triple("4"));     // Ok(12)
    println!("{:?}", triple("x"));     // Err("not a number")
}
```

上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 第 2 行，返回类型 `Result<i32, String>` 读作“要么是一个 `i32`，要么是一段文字”。
- 第 3 行有三层，从里往外看。里层是 `text.parse::<i32>()`：把文字变成 `i32`。`::<i32>` 说明要变成哪一种数字（第 2 章讲过）。它交回的是一个 `Result`。
- 中层是 `.map_err(|_| String::from("not a number"))`。`parse` 失败时的说明，是编译器自己的一种类型，不是文字。可第 2 行说好了，失败时交回一段文字（`String`）。所以要用 `map_err` 把那份说明换成一句话（第 9 章讲过）。括号里的 `|_|` 是一个闭包。它不看原来的说明，只交出 `String::from("not a number")`。
- 外层是行尾的 `?`：看到 `Err` 就原样往回交，函数到此为止。看到 `Ok`，就把里面的数交给 `count`。
- 第 4 行，`Ok(count * 3)`：算出结果，装进 `Ok` 交回去。这就是函数交出的值（第 4 章讲过）。
- 第 8、9 行，`{:?}` 把整个盒子打印出来（第 3 章讲过）。传 `"4"` 打印 `Ok(12)`，传 `"x"` 打印 `Err("not a number")`。

`throw` 和 `Result` 最大的不同：会不会出错，写在函数的返回类型里。调用 `triple` 的人一看见 `Result`，就知道得处理两种情况。办法有三种。用 `match` 分两种情况。自己也交回 `Result`，在后面加 `?` 往上传（第 9 章讲过）。或者像上面的 `main` 那样，只是看看结果，用 `{:?}` 直接打印。

### 习惯四：对象想怎么改就怎么改 → 先想清楚数据归谁

JavaScript 里，对象拿到手就能改。两个变量指向同一个对象，改一个，两个都变。

```js
// JavaScript —— 对象拿到手就能改；两个名字指向同一个对象，改一个，两个都变
const cart = { items: ["apple"] };
const view = cart;                     // 没有复制：view 和 cart 是同一个对象
view.items.push("bread");              // 往 view 里加一件
console.log(cart.items.length, view.items.length);   // 2 2 —— cart 也跟着变了
```

上面这段 JavaScript 代码做的事：`cart`（购物车）是一个对象，里面有一件 `"apple"`。`view` 只是给同一个对象又起了一个名字。往 `view` 里加一件 `"bread"`，`cart` 也多了一件。两个名字打印出来的都是 `2`。

Rust 的每个值都有主人（第 7 章讲过）。想让别的变量或函数用它，先选一样：借去看，借去改，或者整个交出去。

```rust
// Rust —— 一个数据归谁，先说清楚：交出去就直接给，借去看写 &，借去改写 &mut
fn main() {
    let mut cart = vec![String::from("apple")];
    push_bread(&mut cart);                  // 借去改：改完，cart 还归 main
    let view = &cart;                       // 借去看：只读
    println!("{}", view.len());             // 2
    let taken = cart;                       // 交出去：从此它归 taken，cart 这个名字不能再用了
    println!("{}", taken.len());            // 2
}
fn push_bread(cart: &mut Vec<String>) { cart.push(String::from("bread")); }
```

上面这段 Rust 代码做的事，逐行说明。行号把第一行注释算进去：

- 第 3 行，`let mut cart` 用 `vec![…]` 造一个列表（第 5 章讲过），里面一件 `"apple"`。写了 `mut`，它才能被改（第 3 章讲过）。
- 第 4 行，`push_bread(&mut cart)`：把 `cart` 可变地借给函数去改。`&mut` 的意思是“借去改”。改完以后，`cart` 还归 `main`。
- 第 5 行，`let view = &cart`：`&` 的意思是“借去看”。`view` 能读 `cart`，不能改它。第 6 行打印 `view` 看到的件数，是 `2`。
- 第 7 行，`let taken = cart`：没有 `&`，是把整个值交出去。从此这个列表归 `taken`（拿走它的那个），`cart` 这个名字不能再用了。第 8 行打印 `taken` 的件数，也是 `2`。
- 第 5 行借出去的 `view`，怎么第 7 行就能把 `cart` 送人？因为 `view` 最后一次用是第 6 行。借出来的东西，用到最后一回就不算借着了（第 7 章讲过这个规矩）。第 7 行没有人借着 `cart`，才能交出去。
- 第 10 行，`push_bread` 收的是 `&mut Vec<String>`，所以它能往里面加东西。

想亲眼看“交出去以后再用 `cart`”会怎样：在第 8 行后面加一行 `println!("{}", cart.len());`，再运行一次。编译器报 `E0382`（第 7 章讲过），`borrow of moved value`，意思是“用了已经交出去的值”。看完把那一行删掉。

本章开头那个 `Cart` 类也是这个道理。`add` 的第一个参数写 `&mut self`，就是“借去改”。调用前写 `let mut cart`，就是先说好“它会被改”。

### 四个习惯，一张表

| JavaScript 里的习惯 | Rust 里的规矩 | 一句话记住 |
|---|---|---|
| 函数不写类型 | 参数、返回值、字段都写类型 | 传错东西，编译时就拦下 |
| 到处用 `null` | `Option`：`Some(值)` 或 `None` | 用之前先分清有没有 |
| 出错就 `throw` | 交回 `Result`，用 `?` 往上传 | 会不会失败，写在返回类型里 |
| 对象想怎么改就怎么改 | 先想清楚数据归谁 | 借去看写 `&`，借去改写 `&mut`，交出去就直接给 |

回到搬家的比方。对照表告诉你东西放在哪儿。这张表告诉你新家的规矩。两样都记住了，翻出来的代码才能一次比一次少撞墙。

***

## 案例研究

### 案例 1：Express 的路由，改写成 axum 的处理函数

> **📖 名词解释**
> - **GET**：请求的一种，意思是“我要读这个东西”。
> - **路径参数（path parameter）**：网址里会变的那一段，比如 `/users/1` 和 `/users/99` 里的 `1` 和 `99`。
> - **路由器（router）**：管着“哪条路径交给哪个处理函数”的那张表。
> - **提取器（extractor）**：写在 axum 处理函数参数位置上的东西。每一项都说明“我要请求里的哪一样东西”，axum 会替你取出来。
> - **状态（state）**：交给路由器保管的一份数据；处理函数要用的时候，由路由器递进来。
> - **`Arc`**：几个人共用一件东西的写法，上面记着“现在有几人在用”（第 7.1 章讲过）。可以把它想成东西上的把手：谁要用，就各自拿一个把手；多一个把手，东西本身不会被复制。
> - **`Serialize`**：serde 这个 crate 里的一张能力清单：会做“把自己打包成文字或字节”这件事（序列化），比如打包成 JSON。

一条典型的“读数据”的路由：`GET /users/:id` 用 JSON 回一个用户；找不到，就回 404 和一条错误信息。

> **💡 生活比喻**
> 到窗口办事，有两种风格。Express 的处理函数像“递给你一整只档案袋（`req`），要什么自己翻，翻完把结果写进另一只袋子（`res`）”。axum 的处理函数像“在申请表上打勾：我要证件号，我要共享资料”，工作人员（axum）看一眼，提前把这几样递到你手上。你勾的东西不对，比如证件号那一栏不是数字，工作人员当场就拒收，你的窗口根本不开。
>
> 对应到程序里：申请表上打的勾就是提取器。`Path(id): Path<u32>` 是“我要路径里的 `id`”，`State(users)` 是“我要那份共享资料”；资料是 `with_state` 提前交进去的；“当场拒收”就是 axum 自己回的 400。

```js
// JavaScript —— 一个 Express 路由：要么回 JSON，要么回 404
import express from "express";
const users = new Map([[1, { id: 1, name: "Ada" }]]);
const app = express();
app.get("/users/:id", (req, res) => {
  const id = Number(req.params.id);          // 路径参数拿到手是字符串："1"，不是数字 1
  const user = users.get(id);
  if (!user) {
    return res.status(404).json({ error: `user ${id} not found` });
  }
  res.json(user);                            // 把这个对象作为 JSON 发出去，状态码是 200
});
app.listen(3000);
```

上面这段 JavaScript 代码做的事：`users` 是一张字典（`Map`）：编号 1 对应一个用户对象 `{ id: 1, name: "Ada" }`。`app.get("/users/:id", …)` 登记路由，`:id` 表示“这一段写什么都可以”。处理函数里，先从 `req.params.id` 取出这一段：拿到的是字符串 `"1"`，所以用 `Number(…)` 转成数字；再用这个数字去字典里找用户。找不到（`users.get` 返回 `undefined`），就回 404 和一条错误 JSON；找得到，就用 `res.json(user)` 把这个用户对象作为 JSON 发回去。最后一行 `app.listen(3000)` 让服务器守在 3000 号端口上，开始等请求。

```rust
// Rust —— 用 axum 写的同一条路由（用到的 crate：axum、tokio、serde、serde_json）：一个路由器、一个处理函数、一份数据
use axum::{extract::{Path, State}, http::StatusCode, response::Json, routing::get, Router};
use serde::Serialize;
use std::{collections::HashMap, sync::Arc};

#[derive(Clone, Serialize)]
struct User {
    id: u32,
    name: String,
}

async fn get_user(
    Path(id): Path<u32>,                               // 相当于 req.params.id，而且已经是数字
    State(users): State<Arc<HashMap<u32, User>>>,      // 那份数据，由路由器递进来
) -> Result<Json<User>, (StatusCode, Json<serde_json::Value>)> {
    match users.get(&id) {
        Some(user) => Ok(Json(user.clone())),          // 相当于 res.json(user)；Json 拥有它要发出去的数据
        None => Err((StatusCode::NOT_FOUND, Json(serde_json::json!({ "error": format!("user {id} not found") })))),
    }
}

#[tokio::main]
async fn main() {
    let ada = User { id: 1, name: String::from("Ada") };
    let router = Router::new()
        .route("/users/{id}", get(get_user))           // axum 0.8 把路径参数写成 {id}
        .with_state(Arc::new(HashMap::from([(1, ada)])));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, router).await.unwrap();
}
```

上面这段 Rust 代码做的事：`User` 是结构体，`#[derive(Clone, Serialize)]` 让它能被复制、能被打包成 JSON。`get_user` 是处理函数：参数里的 `Path(id): Path<u32>` 取出路径里的 `id`，`State(users)` 取出那张字典（一个 `HashMap`）。它返回一个 `Result`：找到了，是 `Ok(Json(…))`，把用户打包成 JSON；没找到，是 `Err(…)`，里面是状态码 404（`StatusCode::NOT_FOUND`）和一段 JSON，`serde_json::json!` 这个宏负责拼出这段 JSON。`main` 里造出一个路由器（`Router`），登记一条路由 `/users/{id}`，再用 `with_state` 把字典交给它。然后打开 3000 号端口，`axum::serve` 开始不停地响应请求。

- **路由**：`app.get("/users/:id", …)` 变成 `Router::new().route("/users/{id}", get(get_user))`。一条路由一行，`get`、`post`、`delete` 说明这是哪一种请求。
- **处理函数**：Express 的处理函数收到 `req` 和 `res`，要什么自己从中取；axum 的处理函数把要用的东西声明成**提取器**。`Path(id): Path<u32>` 就是路径里的 `{id}` 那一段，而且已经解析成了数字。请求 `/users/abc` 会得到 400，处理函数根本不会运行；Express 不做这种检查，上面那个路由对 `/users/abc` 回的是 404，内容是 `user NaN not found`。`req.query` 对应的是 `Query<T>`。`State(users)` 是交给 `with_state` 的那个值的一份副本：它是一个 `Arc`，所以复制的是一个把手，不是整张字典。像 `get_user` 这样直接写在文件最外层的函数，够不着 `main` 里的局部变量，所以数据要装在状态里递进来。
- **响应**：`res.json(user)` 变成 `Ok(Json(user.clone()))`；`res.status(404).json({…})` 变成一个 `Err`，里面装着状态码和 JSON。`/users/1` 回 `{"id":1,"name":"Ada"}`；`/users/99` 回 404，内容是 `{"error":"user 99 not found"}`。`app.listen(3000)` 变成两步：`TcpListener::bind` 打开端口，`axum::serve` 响应请求，直到你停掉程序。这两个都是 `async`，所以 `main` 头上要写 `#[tokio::main]`（第 13.1 章讲过）。

### 案例 2：用 commander 写的工具，改用 clap

> **📖 名词解释**
> - **子命令（subcommand）**：命令行工具里跟在工具名后面的那个词，它决定这次要做什么。比如 `celsius`（转成摄氏度）和 `fahrenheit`（转成华氏度）。
> - **变体（variant）**：枚举里的一种情况。`Command` 这个枚举有两个变体：`Celsius` 和 `Fahrenheit`。
> - **派生宏（derive macro）**：在类型前面写 `#[derive(…)]`，编译器就替你写出一段代码（第 12.1 章讲过）。第 10 章的 `#[derive(Debug, Clone, PartialEq)]` 是同一个机制。

一个小工具，用来换算温度：`convert celsius 212` 打印 `100`。用 commander 的时候，每个子命令都是对 `program` 的一次调用，配一个函数；用 clap 的时候，子命令是一个枚举的各个变体。

```js
// JavaScript —— 用 commander 写的换算工具：一个子命令对应一次调用
import { Command } from "commander";
const program = new Command();
program.command("celsius <f>").action((f) => console.log(((Number(f) - 32) * 5) / 9));
program.command("fahrenheit <c>").action((c) => console.log((Number(c) * 9) / 5 + 32));
program.parse();
```

上面这段 JavaScript 代码做的事：`new Command()` 造出一个叫 `program` 的命令行程序对象。`program.command("celsius <f>")` 登记一个子命令 `celsius`；尖括号里的 `<f>` 表示“后面必须跟一个值”。`.action(…)` 给出这个子命令要做的事：`(f) => console.log(…)` 是一个箭头函数，收到的 `f` 是字符串 `"212"`，先用 `Number(f)` 转成数字，再按“华氏度减 32，乘 5，除以 9”算出摄氏度，打印出来。第二个 `program.command(…)` 是同样的套路，反过来把摄氏度算成华氏度。最后 `program.parse()` 让程序去读真正的命令行参数（`process.argv`），认出是哪个子命令，再调用对应的函数。

```rust
// Rust —— 用 clap 写的同一个工具：一个结构体描述整个程序，一个枚举描述它的子命令
use clap::{Parser, Subcommand};

#[derive(Parser)]
struct Args {
    #[command(subcommand)]               // 必须选一个子命令
    command: Command,
}

#[derive(Subcommand)]                    // 每个变体就是一个子命令
enum Command {
    Celsius { fahrenheit: f64 },         // 对应命令 celsius <FAHRENHEIT>
    Fahrenheit { celsius: f64 },         // 对应命令 fahrenheit <CELSIUS>
}

fn main() {
    let result = match Args::parse().command {        // Args::parse() 读取命令行
        Command::Celsius { fahrenheit } => (fahrenheit - 32.0) * 5.0 / 9.0,
        Command::Fahrenheit { celsius } => celsius * 9.0 / 5.0 + 32.0,
    };
    println!("{result}");
}
```

上面这段 Rust 代码做的事：`Args` 是一个结构体，`#[derive(Parser)]` 让 clap 知道“它描述整个程序的参数”。它只有一个字段 `command`，上面标着 `#[command(subcommand)]`，意思是“这里装的是一个子命令”。`Command` 是一个枚举，`#[derive(Subcommand)]` 让每个变体各成为一个子命令：`Celsius { fahrenheit: f64 }` 对应子命令 `celsius`，带一个必须是数字的值；`Fahrenheit { celsius: f64 }` 同理。`main` 里，`Args::parse()` 读取命令行并填好 `Args`，`match` 看是哪个变体，算出结果再打印。

- commander 是一个调用接一个调用地串出来的：`program.command("celsius <f>")`。clap 则从类型里推出同样的信息：`#[derive(Parser)]` 描述整个程序，`#[command(subcommand)]` 标出“这个字段装的是子命令”，`#[derive(Subcommand)]` 让枚举的每个变体各成为一个子命令。
- commander 递给你的是字符串 `"212"`，把它转成数字是你自己的活，得靠 `Number(f)`。所以 `convert celsius abc` 不会报错，照样打印 `NaN`（“不是数字”）。clap 这边，字段类型写成 `f64`，clap 就替你把文字变成数字；遇到 `abc`，它直接拒绝，打印自己的报错：`error: invalid value 'abc' for '<FAHRENHEIT>': invalid float literal`。
- `program.parse()` 读 `process.argv`；`Args::parse()` 读命令行。参数不对的时候（比如少了一个必须有的值），两者都打印一条错误信息，然后结束程序；两者也都支持用 `--help` 打印帮助文字。

### 案例 3：逐个像素处理的图片循环

> **📖 名词解释**
> - **画布（canvas）**：网页上一块可以用代码在上面画图的区域。
> - **像素（pixel）**：图片上的一个小方格。一张图片就是很多像素排成一行一行。
> - **`ImageData`**：浏览器交出来的“一整张图的像素”。
> - **字节（byte）**：电脑里的一种小格子，这里每个格子能存 0 到 255 的整数。
> - **`Uint8ClampedArray`**：JavaScript 里专门装字节的数组。每个格子只能放 0 到 255 的整数；放进去的数超出范围，会被“夹”回范围里；带小数的，会被四舍五入。
> - **灰度（grayscale）**：只有深浅、没有颜色。做法是把红、绿、蓝三个值换成它们的平均值。
> - **溢出（overflow）**：一个数超出了它的类型能装下的范围，比如两个 `u8` 相加超过了 255。
> - **调试构建（debug build）**：`cargo run` 默认做出来的程序版本。它带着额外的检查，发现整数溢出就让程序停下来（panic）。

最后一个程序不涉及框架，它的核心是一个循环。浏览器里的画布把它的像素交给你：一个 `ImageData`，它的 `data` 是一个 `Uint8ClampedArray`，每个像素占四个字节：红、绿、蓝，还有透明度（alpha）。

> **💡 生活比喻**
> 把这一长条字节想成电影院的座位：一排接一排，每个座位固定占四个小格子（红、绿、蓝、透明度）。要找“第 `y` 排第 `x` 座”的格子，得先数过前面 `y` 整排，再数过这一排前面的 `x` 个座位，最后乘以 4，因为每个座位有四个格子。
>
> 对应到程序里：影厅是 `pixels`（或者 `data`）这一长条字节；排号是 `y`，座号是 `x`；一个像素的序号是 `y * width + x`，乘 4 以后就是它的红色字节的下标 `i`。

```js
// JavaScript —— 对画布（一个 ImageData）的像素逐个处理的循环：每个像素四个字节
function grayscale(image) {
  const data = image.data;                  // 排列顺序是 r, g, b, a, r, g, b, a, …，一行接一行
  for (let y = 0; y < image.height; y++) {
    for (let x = 0; x < image.width; x++) {
      const i = (y * image.width + x) * 4;  // 像素 (x, y) 的“红色字节”的下标
      const average = (data[i] + data[i + 1] + data[i + 2]) / 3;
      data[i] = data[i + 1] = data[i + 2] = average;   // 下标 i + 3 的透明度字节不动
    }
  }
}
```

上面这段 JavaScript 代码做的事：函数 `grayscale(image)` 收一张图。两层 `for` 循环一行一行（`y` 是行号）、一列一列（`x` 是列号）地走过每个像素。像素像一条长队一样挨个存着，所以像素 `(x, y)` 的红色字节在下标 `(y * image.width + x) * 4`。接着把它的红、绿、蓝三个字节加起来除以 3，得到平均值 `average`，再把三个字节都改成这个值：红绿蓝一样，看上去就是灰色。第四个字节是透明度，不动。

```rust
// Rust —— 同一个循环，跑在一长条字节上：每个像素四个字节，一行接一行
fn grayscale(pixels: &mut [u8], width: usize, height: usize) {   // &mut：原地修改，什么都不复制
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;                    // 像素 (x, y) 的“红色字节”的下标
            let red = u16::from(pixels[i]);                 // 先加宽成 u16：三个 u8 加起来可能超过 255
            let green = u16::from(pixels[i + 1]);
            let blue = u16::from(pixels[i + 2]);
            let average = ((red + green + blue) / 3) as u8;
            pixels[i] = average;
            pixels[i + 1] = average;
            pixels[i + 2] = average;                        // 下标 i + 3 的透明度字节不动
        }
    }
}

fn main() {
    let mut pixels = vec![255, 0, 0, 255, 0, 200, 100, 255];   // 两个像素：一个纯红，一个绿蓝混合
    grayscale(&mut pixels, 2, 1);
    println!("{:?}", pixels);               // [85, 85, 85, 255, 100, 100, 100, 255]
}
```

上面这段 Rust 代码做的事：`grayscale` 收三样东西：`pixels`，一长条可以修改的字节（`&mut [u8]`）；还有宽和高。循环和下标的算法和 JavaScript 版一模一样。不同的是：每个字节先用 `u16::from` 加宽成更大的数，三个数加起来除以 3，再用 `as u8` 变回一个字节。`main` 里准备了两个像素：`255, 0, 0, 255` 是纯红（不透明），平均值是 85；`0, 200, 100, 255` 是绿和蓝的混合，平均值是 100。所以打印 `[85, 85, 85, 255, 100, 100, 100, 255]`。

- 两种语言里下标的算法一模一样：`(y * width + x) * 4` 找到像素 `(x, y)` 的红色字节，因为像素是一行接一行存的，每个占四个字节。
- `data[i] + data[i + 1] + data[i + 2]` 加的是 JavaScript 的数字，三个 255 相加也不在话下。在 Rust 里这些字节是 `u8`，最大只能装到 255：如果直接按 `u8` 相加，三个数加起来一旦超过 255 就溢出，调试构建里程序会当场停下（panic）（第 3 章讲过）。所以先用 `u16::from` 把每个字节加宽，算完再用 `as u8` 变回一个字节。JavaScript 做的是小数除法，所以 `average` 可能带小数；存进 `Uint8ClampedArray` 时它会被四舍五入，正好卡在两个整数中间的，取偶数那一个。Rust 对整数用 `/`，直接把小数部分砍掉。比如红、绿、蓝加起来是 254，平均值约是 84.67：JavaScript 存进去的是 85，Rust 得到的是 84。
- 每个 `pixels[i]` 在运行时都会检查下标，下标不对就会 panic（第 5 章讲过）；这个循环算不出错的下标。用不到 `x` 和 `y` 的时候，可以把两层循环去掉：`pixels.chunks_exact_mut(4)` 每次借出四个字节，也就是一个像素。这样连下标都没有了，也就没有下标可以算错。别想当然地认为会变快：用 `cargo run --release` 在你自己的图片上量一量。要让这样的循环在网页里运行，可以把它编译成 WebAssembly，再从 JavaScript 里调用它（第 14 章讲过）。

## 进阶：照着 JavaScript 直译，最常撞的三个错

前面“迁移不是一句一句照着翻”那一节讲的是四个习惯。这一节换个角度看同一件事。真照着 JavaScript 的写法一句一句翻过来，最先撞上的是哪三堵墙？下面三个，几乎人人都会撞一次。看报错还是只看三处（第 2 章讲过）：`error:` 那一行是结论，`-->` 那一行是地点。第三处是代码下面的箭头，它指出位置。

下面三段是写错的代码，看它错在哪就行。想亲眼看报错，照这五步做：

1. 把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
2. 找到 `hello` 项目（第 2 章建的）。在终端里输入 `cd hello`，进入它。找不到 `hello` 了，就在放项目的那个文件夹里运行 `cargo new hello`，再 `cd hello`。
3. 在编辑器里点“文件 → 打开文件夹”，选 `hello`。再点开 `src` 里的 `main.rs`，把里面的内容全删掉，换成下面第一段代码。
4. 在 `hello` 文件夹里的终端运行 `cargo run`，看报错。
5. 看完把它换下来，再换下一段。

代码里的中文注释都可以不打。第一行注释自己占一行，不打的话，报错里的行号各减 1。写在行末的注释不打，行号不变。下面说“代码第 N 行”，是把第一行注释算作第 1 行数的。“报错第 N 行”，是从 `error:` 那一行数起的。报错里的路径，书上是 `src/main.rs`。你的电脑是 Windows，显示的是 `src\main.rs`。斜杠反着，意思一样。

### 错误一：把 null 的习惯带进来，把 Option 当成数字用

JavaScript 里，一个可能“没有”的值拿到手就直接用。查不到时它是 `null`，照样能加 1。翻成 Rust 的人觉得 `price`（价格）是个数字，就把类型写成了 `i32`：

```rust,ignore
// Rust —— ❌ 照 JavaScript 的习惯：先拿到 price，再当数字用
fn find_price(name: &str) -> Option<i32> {
    if name == "apple" { Some(4) } else { None }
}

fn main() {
    let price: i32 = find_price("pear");     // 想当数字用
    println!("{}", price + 1);               // 想打印 1
}
```

编译器报的错，只留重要的几行：

```text
error[E0308]: mismatched types
 --> src/main.rs:7:22
  |
7 |     let price: i32 = find_price("pear");
  |                ---   ^^^^^^^^^^^^^^^^^^ expected `i32`, found `Option<i32>`
  |
  = note: expected type `i32`
             found enum `Option<i32>`
```

按三处来看：

- **结论**（报错第 1 行）：`E0308`，`mismatched types`，类型对不上。
- **地点**（报错第 2 行）：代码第 7 行、第 22 个字符，空格也算。第 7 行就是 `let price: i32 = …` 那一行。第 22 个字符正是 `find_price` 的开头。
- **箭头**（报错第 4、5 行）：出错的那一行被原样摘出来。`---` 指着 `i32`，说“这是你要的”。`^^^^` 指着 `find_price("pear")`，说“这是你给的”。右边一句是 `expected i32, found Option<i32>`：要的是 `i32`，给的是 `Option<i32>`。

报错第 7、8 行是 `note`（备注），把同一件事又说了一遍。要的类型是 `i32`，给的是 `Option<i32>` 这个枚举。再往下的几行帮助现在不用看。

为什么错：`find_price` 查不到时交回 `None`，查到时交回 `Some(4)`。它交回来的永远是一个盒子，不是盒子里的数字。写 `let price: i32` 等于说“这里放一个整数”。可交来的是一个盒子，对不上。JavaScript 的 `price` 查不到时是 `null`，照样能加 1。Rust 不许。

不写 `: i32` 的话，错会挪到下一行的 `price + 1`，编号变成 `E0369`（第 6 章见过）。两处说的是同一件事：`Option` 不是数字。

怎样改：先分清有没有，再当数字用。

```rust
// Rust —— ✅ 先分清有没有，再当数字用
fn find_price(name: &str) -> Option<i32> {
    if name == "apple" { Some(4) } else { None }
}

fn main() {
    match find_price("pear") {
        Some(price) => println!("costs {}", price + 1),   // 有：拿出里面的数来用
        None => println!("no such item"),                 // 没有：照你事先想好的办法办
    }
    println!("{}", find_price("pear").unwrap_or(0) + 1);  // 1 —— 只想给个默认值，就写 unwrap_or
}
```

上面这段 Rust 代码做的事：`match` 把盒子打开，分两种情况（第 6 章讲过）。是 `Some(price)`，就把里面的数交给 `price`，打印 `costs`（花费）和价格加 1。是 `None`，就打印 `no such item`（没有这件商品）。这次查的是梨，所以先打印 `no such item`。

最后一行是另一种办法。`unwrap_or(0)` 的意思是“盒子里有数就用它，空着就用 0”，相当于 JavaScript 的 `?? 0`。`0 + 1` 得 `1`，所以最后打印 `1`。两种办法都行。`unwrap_or` 是你事先决定“没有就当 0”。`match` 是两种情况各办各的事。

### 错误二：在循环里攒出来的结果，想用闭包交出去

JavaScript 里有一个常见写法。函数里攒一个结果，再交出一个箭头函数，让外面的人随时来读它。被交出的函数记得 `total`，`total` 就一直活着。

```js
// JavaScript —— 函数交出一个箭头函数，它记得 total
function makeReport() {
  let total = 0;
  for (const n of [1, 2, 3]) total += n;
  return () => total;           // 交出的函数记得 total，total 一直活着
}
const report = makeReport();
console.log(report());          // 6
```

上面这段 JavaScript 代码做的事：`makeReport` 是“造一个汇报函数”。它先把 1、2、3 加进 `total`。`total` 就是“合计”。然后交出一个箭头函数 `() => total`。这个函数记得 `total`。`report()` 调用它，打印 `6`。

照着 `return () => total` 这一句直译，Rust 写成 `|| total`：

```rust,ignore
// Rust —— ❌ total 是在循环里一点点攒出来的；交出去的闭包却只是借用了它
fn make_report() -> impl Fn() -> i32 {
    let mut total = 0;
    for n in [1, 2, 3] {
        total += n;
    }
    || total
}
fn main() {
    let report = make_report();
    println!("{}", report());     // 想打印 6
}
```

先看懂这段代码。第 2 行的 `-> impl Fn() -> i32` 的意思是“交回一个闭包”。这个闭包不收参数，交出一个 `i32`（第 12 章讲过）。两个 `->`：第一个说函数交回什么，第二个说那个闭包交回什么。第 3 到 6 行是循环。`total += n` 把每个数加进 `total`（第 4 章讲过）。第 7 行的 `|| total` 就是交出去的闭包。

编译器报的错，只留重要的几行，中间省了几行：

```text
error[E0373]: closure may outlive the current function, but it borrows `total`, which is owned by the current function
 --> src/main.rs:7:5
  |
7 |     || total
  |     ^^ ----- `total` is borrowed here
  |     |
  |     may outlive borrowed value `total`
help: to force the closure to take ownership of `total` (and any other referenced variables), use the `move` keyword
```

按三处来看：

- **结论**（报错第 1 行）：`E0373`。闭包可能比当前这个函数活得久，可它只是借用了 `total`，而 `total` 归当前这个函数所有。`closure` 是闭包，`outlive` 是“活得比……久”，`borrows` 是“借用”，`owned by` 是“归……所有”。
- **地点**（报错第 2 行）：代码第 7 行、第 5 个字符，空格也算。正是 `|| total` 开头的那两条竖线，也就是这个闭包。
- **箭头**（报错第 4 到 7 行）：`^^` 指着 `||`。`-----` 指着 `total`，旁边说“`total` 是在这里被借用的”。报错第 6 行那根竖线不是边框。它从 `^^` 底下画下来，连到报错第 7 行那句话。那句话是 `may outlive borrowed value total`，“可能比借来的值活得更久”，说的是这个闭包。

报错最后一行是 `help`（帮助），把办法直接说了。意思是：想让闭包把 `total` 变成自己的（还有它用到的别的变量），用 `move` 这个关键字。

为什么错：`total` 是在 `make_report` 里造出来、在循环里攒出来的。函数一结束，它就没了。可闭包被交出去，还要继续活着，还要读 `total`。借来的东西不能跟着闭包出函数（第 12 章讲过）。JavaScript 没有这个规矩：闭包记得 `total`，`total` 就一直活着。

怎样改：闭包前面加上 `move`。`total` 就归闭包自己所有，跟着闭包一起离开函数。

```rust
// Rust —— ✅ 加上 move：total 归闭包所有，跟着闭包一起离开函数
fn make_report() -> impl Fn() -> i32 {
    let mut total = 0;
    for n in [1, 2, 3] {
        total += n;
    }
    move || total
}
fn main() {
    let report = make_report();
    println!("{}", report());     // 6
}
```

上面这段 Rust 代码做的事：只改了一处，第 7 行多了 `move`。`move` 让闭包把用到的 `total` 变成自己的（第 12 章讲过）。函数结束，`total` 跟着闭包活着。`report()` 调用它，交出 `6`。

再说一句“迁移不是照着翻”。交出闭包只是 JavaScript 里一种顺手的写法。这个例子更直接的办法是：循环攒完，直接把 `total` 交出去。先想清楚数据归谁，常常连闭包都不用交。

### 错误三：用 == 比较两个结构体

JavaScript 里，两个对象用 `===` 比的是“是不是同一个对象”。`===` 是 JavaScript 的“相等”写法，相当于 Rust 的 `==`。只要不是同一个，内容一模一样，结果也是 `false`（第 10 章讲过）。所以在 JavaScript 里要比内容，得一个字段一个字段地比。Rust 更进一步：你自己写的结构体，连 `==` 都不让写。要比内容，得先给它贴一张清单。很多人不知道这一条，顺手写 `a == b`：

```rust,ignore
// Rust —— ❌ 用 == 比较两个结构体
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 1, y: 2 };
    println!("{}", a == b);      // 想打印 true
}
```

编译器报的错，只留重要的几行。中间省了几行：接着给 `a`、`b` 标类型 `Point` 的两行，和指着第 2 行 `struct Point` 的几行。

```text
error[E0369]: binary operation `==` cannot be applied to type `Point`
  --> src/main.rs:10:22
   |
10 |     println!("{}", a == b);
   |                    - ^^ - Point
note: an implementation of `PartialEq` might be missing for `Point`
help: consider annotating `Point` with `#[derive(PartialEq)]`
```

按三处来看：

- **结论**（报错第 1 行）：`E0369`。`==` 这个运算不能用在 `Point` 这种类型上。`binary operation` 是“二元运算”，两边各放一个值的运算。
- **地点**（报错第 2 行）：代码第 10 行、第 22 个字符。第 10 行是 `println!` 那一行。第 22 个字符正是 `==` 的开头。
- **箭头**（报错第 4、5 行）：`-` 指着 `a`，`^^` 指着 `==`，`-` 指着 `b`。旁边的 `Point` 说的是 `a` 和 `b` 的类型。

报错第 6、7 行是一条 `note`（备注）、一条 `help`（帮助），把办法都说了。第 6 行的意思是：`Point` 可能缺了一个 `PartialEq` 的实现。第 7 行的意思是：考虑给 `Point` 标上 `#[derive(PartialEq)]`。

为什么错：`==` 不会自己知道怎么比两个结构体。要比，`Point` 得先会做一件事：比里面的内容，`x` 对 `x`，`y` 对 `y`，都一样才相等。这件事是一张能力清单，叫 `PartialEq`（第 10 章讲过）。你的结构体没实现它，`==` 就用不了。

怎样改：在 `struct Point` 上面加一行 `#[derive(PartialEq)]`。`derive` 的意思是“编译器替你写”（案例 2 的名词表里叫派生宏）。你一标，它就替你把“一个字段一个字段地比”的代码写出来。

```rust
// Rust —— ✅ 写上 #[derive(PartialEq)]：编译器替你把 == 的判断写出来
#[derive(PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = Point { x: 1, y: 2 };
    println!("{} {}", a == b, a == Point { x: 1, y: 3 });   // true false
}
```

上面这段 Rust 代码做的事：第 2 行是 `#[derive(PartialEq)]`。有了它，`Point` 就能比内容了：`x` 和 `x` 比，`y` 和 `y` 比，都相等才相等。`a` 和 `b` 两个字段都一样，`a == b` 是 `true`。`Point { x: 1, y: 3 }` 的 `y` 不一样，得 `false`。所以打印 `true false`。

这和 JavaScript 正好反过来。JavaScript 里两个不同的对象用 `===` 比，永远是 `false`，哪怕内容一模一样。

三个错，三个根：把 `Option` 当数字，把借来的东西带出函数，拿没学过比较的类型去比。每一个都是 JavaScript 的习惯在 Rust 里撞了墙。撞了不怕：先看报错的三处，再回到“迁移不是一句一句照着翻”那一节的表里找规矩。

---

## 练习

<details>
<summary><strong>🏋️ 练习：第三种形状</strong>（点击展开）</summary>

**挑战**：给这一章的形状再添一个 `Square`（正方形）：一个结构体，有一个字段 `side: f64`，实现 `Shape`。要求边长为 3 的正方形调用 `describe()` 时打印 `a shape of area 9`（一个面积是 9 的形状）。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 第三个类型加入了这个 trait；describe 仍然只写一次
trait Shape {
    fn area(&self) -> f64;

    fn describe(&self) -> String {
        format!("a shape of area {}", self.area())
    }
}

struct Square {
    side: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        self.side * self.side
    }
}

fn main() {
    let square = Square { side: 3.0 };
    println!("{}", square.describe());    // a shape of area 9（一个面积是 9 的形状）
}
```

**关键要点**：一个新的类型只要实现了这个 trait，就和别的类型站到了一起；其他地方什么都不用改。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把一段算总价的 JavaScript 翻成 Rust</strong>（点击展开）</summary>

**挑战**：下面这段 JavaScript 带着两个老习惯：没有就是 `null`，不是数字就 `throw`。把它翻成 Rust。查单价的函数交回 `Option`，算总价的函数交回 `Result`，两种失败都要有自己的着落。

```js
// JavaScript —— 查单价，没有就给 null；数量不是数字就 throw
function priceOf(name) {
  if (name === "apple") return 4;
  return null;                      // 没有这件商品
}
function total(name, countText) {
  const count = Number(countText);
  if (Number.isNaN(count)) throw new Error("not a number");
  return priceOf(name) * count;     // 没有这件商品时，null * count 得 0
}
console.log(total("pear", "3"));    // 0 —— 悄悄算出一个错的数，没人提醒
console.log(total("apple", "3"));   // 12
```

上面这段 JavaScript 代码做的事：`priceOf`（查单价）查一样商品一件多少钱。`total`（总价）把数量的文字变成数字，再乘上单价。商品是梨时 `priceOf` 交回 `null`，`null * 3` 得 `0`，没人提醒。数量是 `"x"` 时它 `throw`。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new shop` 创建项目，再 `cd shop` 进入它。下面的命令都在这个窗口里运行。
2. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
3. 在编辑器里点“文件 → 打开文件夹”，选 `shop`。再点开 `src` 里的 `main.rs`，把里面的内容全删掉，换成下面的骨架。
4. 骨架里 `price_of` 是现成的。`total` 里有两处 `/*  */` 是留给你的空位。把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。中文注释可以不打。

```rust,ignore
fn price_of(name: &str) -> Option<i32> {
    if name == "apple" { Some(4) } else { None }
}
fn total(name: &str, count_text: &str) -> Result<i32, String> {
    let count = count_text.parse::<i32>().map_err(|_| String::from("not a number"))?;
    // (1) 调用 price_of(name)。没有这件商品，就用 ok_or 把 None 变成说明是 "no such item" 的 Err，再用 ? 交回去
    let price = /*  */;
    /* (2) */        // 把 price 乘以 count，装进 Ok(…) 交回去。这一行不加分号
}
fn main() {
    println!("{:?} {:?} {:?}", total("apple", "3"), total("pear", "3"), total("apple", "x"));
}
```

先认识几样东西，一样一条：

- `count_text` 是“数量的文字”，比如 `"3"`。`price` 是“一件的价钱”。
- 骨架第 5 行是现成的。`parse` 把文字变成数字。变不成，就把说明换成一句话，`?` 把它原样往回交（第 9 章讲过）。
- `main` 那一行会调用三次 `total`。翻对了的话，依次打印 `Ok(12)`、`Err("no such item")`、`Err("not a number")`。`no such item` 是“没有这件商品”，`not a number` 是“不是数字”。

5. 提示，分两处：
   - **(1)** 这一格要写一整句，结尾是 `?`。分号已经在空位的外面，不用再打。想想第 9 章“用一个表达式处理 `Result`”那一节讲的 `ok_or`。它把 `None` 换成一个带说明的 `Err`。这里照着它写：先调用 `price_of(name)`，再用 `ok_or` 接上，说明是一段文字 `String::from("no such item")`。最后加 `?`。`?` 不造 `Err`，它只把 `Err` 原样往回交。这一行自己写，写完对照参考答案。
   - **(2)** 写 `Ok(price * count)`。`Ok(…)` 是把结果装进盒子交回去（第 9 章讲过）。这一行在函数的最后，不加分号。加了分号，函数就没有交回值了。编译器报 `E0308`，说“要的是 `Result`，找到的是 `()`”（第 4 章见过）。
6. 运行 `cargo run`，对照上面说的三样输出。
7. 再想一想：把 (1) 那一行最后的 `?` 删掉，再运行一次。编译器报什么？看完把 `?` 加回去。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 答案：price_of 交回 Option，total 交回 Result，? 把 Err 原样往上传
fn price_of(name: &str) -> Option<i32> {
    if name == "apple" { Some(4) } else { None }
}
fn total(name: &str, count_text: &str) -> Result<i32, String> {
    let count = count_text.parse::<i32>().map_err(|_| String::from("not a number"))?;
    let price = price_of(name).ok_or(String::from("no such item"))?;
    Ok(price * count)
}
fn main() {
    println!("{:?} {:?} {:?}", total("apple", "3"), total("pear", "3"), total("apple", "x"));   // Ok(12) Err("no such item") Err("not a number")
}
```

第 7 步：删掉 `?`，`price` 就成了一个 `Result`，不再是数字。下一行 `price * count` 编译不过，编号 `E0369`，意思是 `Result` 不能和整数相乘。`?` 的用处就在这。有它，`Err` 才会原样往回交，`Ok` 里的数才会交到 `price` 手上。

**关键要点**：`null` 翻成 `None`，`throw` 翻成 `Err`。`ok_or` 把“没有”变成带说明的 `Err`，`?` 把 `Err` 原样往回交。翻完以后，两种失败都有了着落，不会再悄悄算出 `0`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：三段直译的代码，各修一处</strong>（点击展开）</summary>

**挑战**：下面三个小程序都是照着 JavaScript 的习惯直译过来的，各有一处错。错的地方旁边留了一个 `/*  */` 空位，把对的写法填进去，让每段都能编译，打印出注释里写的结果。

1. 看一眼提示符。它的最后要是某个项目的名字，比如 `shop`，先输入 `cd ..`。然后用 `cargo new fix` 创建项目，再 `cd fix` 进入它。输入法保持在英文。
2. 在编辑器里点“文件 → 打开文件夹”，选 `fix`。再点开 `src` 里的 `main.rs`。
3. 下面三段各是一个完整的程序。每段有一处 `/*  */` 空位：把 `/*`、`*/` 连同中间的空格整个删掉，把代码写在原来的地方。`usize` 是数个数用的整数，`len()` 交回的就是它（第 3 章讲过）。中文注释可以不打。

第一段：把 `Option` 当数字用。`age_of` 是“查年龄”，`next year` 是“明年”。注释掉的那一行就是直译出来的错法。空位 (1) 填对的写法。

```rust,ignore
fn age_of(name: &str) -> Option<i32> {
    if name == "Ada" { Some(36) } else { None }
}
fn main() {
    // let age: i32 = age_of("Bob");        // ❌ age_of 交回的是 Option，不是数字
    let age = /*  */;                        // (1) 没有这个人的记录，就当 0 岁
    println!("next year: {}", age + 1);      // next year: 1
}
```

第二段：在循环里攒出一个列表，想用闭包交出去。`hits` 是“记下的那些数”，`count` 是“数一数”。`impl Fn() -> usize` 的意思是“交回一个闭包，它不收参数，交出一个 `usize`”（第 12 章讲过）。

```rust,ignore
fn make_counter() -> impl Fn() -> usize {
    let mut hits = Vec::new();
    for n in [10, 20, 30, 7] {
        if n > 8 { hits.push(n); }           // 比 8 大的记一笔
    }
    /*  */        // (2) 交出一个闭包：调用时交出 hits 里有几样东西。记得让它把 hits 带走。这一行不加分号
}
fn main() {
    let count = make_counter();
    println!("{}", count());     // 3
}
```

第三段：用 `==` 比较两个结构体。`Cart` 就是本章开头那个购物车，这里只留了 `user` 一项。

```rust,ignore
/*  */              // (3) 告诉编译器：Cart 可以用 == 比较
struct Cart {
    user: String,
}
fn main() {
    let a = Cart { user: String::from("Ada") };
    let b = Cart { user: String::from("Ada") };
    println!("{} {}", a == b, a == Cart { user: String::from("Grace") });   // true false
}
```

4. 提示，分三处：
   - **(1)** 写 `age_of("Bob").unwrap_or(0)`。分号已经在空位的外面，不用再打。`unwrap_or` 是“盒子里有就用，空着就用你给的值”（第 6 章讲过）。
   - **(2)** 想想前面“最常撞的三个错”的错误二，改的时候在 `||` 前面加了哪个词。闭包本身是 `|| hits.len()`。这一行在函数的最后，不加分号。加了分号，函数就没有交回闭包。编译器报 `E0277`，说“要的是一个 `Fn()` 闭包，找到的是 `()`”（第 10 章见过）。这一行自己写，写完对照参考答案。
   - **(3)** 写 `#[derive(PartialEq)]`。它要单独占一行，紧贴在 `struct Cart` 的上面。
5. 把 `src/main.rs` 换成第一段，填好空位，运行 `cargo run`，对照注释里的输出。再换第二段、第三段。三段都填对的话，依次打印 `next year: 1`、`3`、`true false`。

<details>
<summary>🔑 参考答案</summary>

(1) 那里填 `age_of("Bob").unwrap_or(0)`。(2) 那里填 `move || hits.len()`。(3) 那里填 `#[derive(PartialEq)]`。

第 (2) 段要是漏了 `move`，报的是 `E0373`，和错误二一模一样。第 (3) 段要是漏了 `#[derive(PartialEq)]`，报的是 `E0369`，和错误三一模一样。第 (1) 段的空位要是填错了，写成 `age_of("Bob")`，漏了后面的 `.unwrap_or(0)`，下一行的 `age + 1` 编译不过。报的也是 `E0369`，和错误一说的“不写 `: i32`”那种情况一样。

**关键要点**：三个错是同一个根：照着 JavaScript 的写法直接翻。改法也是这一章反复说的三样。先分清有没有。想清楚数据归谁。要比，就先声明会比。

</details>
</details>

***
