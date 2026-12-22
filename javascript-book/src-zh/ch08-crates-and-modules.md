## crate 和模块

> **你将学到什么：** `mod`、`pub` 和 `use` 是怎样代替 `export` 和 `import` 的；怎样把一个模块搬进它自己的文件（写 `mod math;`，代码放进 `src/math.rs` 或 `src/math/mod.rs`）；路径 `crate::`、`super::` 和 `self::` 各是什么意思；`pub(crate)` 是怎样把一个辅助函数留在 crate 里面的；crate 和包（package）各是什么；Cargo 的工作区（workspace）和 npm 的 monorepo 比起来怎么样。
>
> **难度：** 🟢 入门

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **模块（module）**：把一段相关的代码圈在一起的一块。圈里的东西默认只有圈内自己能用。Rust 用 `mod` 来定义模块。
> - **`pub`**：写在模块里某个东西的前面，意思是“它对外开放，模块外面也能用”。
> - **`pub(crate)`**：夹在私有和公开之间的一档：只在这个 crate 里能用，出了这个 crate 就不行。
> - **`use`**：给一个很长的名字起个短名，以后在这个模块里写短名就行。
> - **`export` 和 `import`**：JavaScript 里和 `pub`、`use` 对应的两个写法。`export` 是“公开出去”，`import` 是“拿进来用”。
> - **crate**：一个“包”——一整个程序，或者一个库。你自己写的程序是一个 crate，你用到的每个库也各是一个 crate。它平时也被叫作“包”，和 npm 里的包（package）是对应的东西。
> - **包（package）**：发布出去的那个文件夹，里面有一份说明清单（Cargo 的包里是 `Cargo.toml`，npm 的包里是 `package.json`），以及一个或几个 crate。麻烦在于，中文里 crate 和 package 都被叫作“包”，可它们不是一回事。这一章为了分清，crate 一律写英文，“包”只指 package。
> - **npm**：JavaScript 世界里管理包的工具，地位相当于 Rust 的 Cargo。
> - **Cargo**：Rust 的管家工具，帮你下载依赖、编译、跑测试。
> - **路径（path）**：一样东西的“地址”，一层一层写出来，比如 `crate::math::add`。从哪里开始写，有 `crate::`、`super::`、`self::` 三种起点。
> - **辅助函数（helper）**：给模块内部打下手的小函数，不打算让外面的人调用。
> - **工作区（workspace）**：把几个包放在一起管理的办法。
> - **monorepo**：把许多个包放在同一个代码仓库里的做法。

到这本书的这里为止，每个程序都装在一个文件里。真正的项目不是这样：你会把代码拆到几个文件里，把不该让别的文件碰的部分藏起来，还会把其中一部分拿到别的程序里去用。JavaScript 靠 ES 模块和 npm 的包来做这些事；Rust 靠的是**模块**、**crate** 和**包**：模块负责把代码归成一堆、该藏的藏起来；crate 是编译器一口气编译出来的东西；包是你发布出去的东西。

> **💡 生活比喻**
> 把一个程序想成一家公司。公司里分成一个个部门，每个部门占一间办公室：`math` 是“数学部”，`models` 是“数据部”。每个部门都有自己的工具和材料，平时只给自己人用；哪项服务要让别的部门也能用，就在门口挂一块牌子，写上“对外开放”。别的部门想用这项服务，可以写全称（“请数学部办一下 `add`”），也可以在自己桌上贴一张便条：“本部门说的 `add`，指的就是数学部的 `add`”。
>
> 对应到程序里：公司是一个 crate；部门是模块（用 `mod` 定义）；门口的牌子是 `pub`；桌上的便条是 `use`；写全称就是写路径，比如 `math::add`。

## 模块：`mod`、`pub` 和 `use`

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **ES 模块（ES modules）**：JavaScript 把代码分到几个文件里的办法。在这套办法里，一个文件就是一个模块。
> - **函数（function）**：一段可以反复调用的代码，能接收输入、交回结果。`function add(a, b) { … }` 定义一个叫 `add` 的函数，`a` 和 `b` 是交给它的两个输入。
> - **`const`**：定义一个之后不能再改的变量（variable）。`const FACTOR = 10;` 定义了一个叫 `FACTOR` 的变量，值是 10。
> - **`console.log(…)`**：把括号里的东西打印出来，相当于 Rust 的 `println!`。
> - **注释（comment）**：`//` 后面的文字，是写给人看的说明，程序不执行它。

### 不写 `pub` 就只有自己人能用

在 ES 模块里，一个 JavaScript 文件就是一个模块：直接写在文件最外层的东西，默认只有这个文件自己能用；要等到 `export` 把它公开，别的文件才能通过 `import` 拿到它。

```js
// JavaScript —— math.js：不写 export，外面就看不见
const FACTOR = 10;                  // 私有：只有这个文件能用它

export function add(a, b) {         // `export` 让这个函数对来 import 它的文件可见
  return a + b;
}

export function timesTen(a) {
  return a * FACTOR;
}
```

上面这段 JavaScript 代码做的事：这是一个叫 `math.js` 的文件。第一行定义了一个变量 `FACTOR`，值是 10；它前面没有 `export`，所以是私有的（private），只有这个文件自己能用。接下来定义了两个函数：`add` 把两个数相加，`timesTen` 把一个数乘以 `FACTOR`。这两个函数前面都写了 `export`，所以别的文件可以 `import` 它们。

```rust
// Rust —— 写在文件里面的模块：默认私有，写 `pub` 才公开
mod math {
    const FACTOR: i32 = 10;               // 私有：只有 `math` 里面的代码能用它

    /// 把两个数相加。
    pub fn add(a: i32, b: i32) -> i32 {   // `pub` 让这个函数在 `math` 外面也看得见
        a + b
    }

    pub fn times_ten(a: i32) -> i32 {
        a * FACTOR
    }
}

fn main() {
    println!("{}", math::add(2, 3));      // 5 —— 模块名是路径的一部分
    println!("{}", math::times_ten(2));   // 20
    // println!("{}", math::FACTOR);      // ❌ error[E0603]: constant `FACTOR` is private（常量 FACTOR 是私有的）
}
```

上面这段 Rust 代码做的事：`mod math { … }` 定义了一个叫 `math` 的模块，花括号里的东西都属于它：一个常量 `FACTOR`（值是 10），两个函数 `add` 和 `times_ten`。`FACTOR` 前面没有 `pub`，是私有的；两个函数前面写了 `pub`，所以外面能调用。`main` 在模块外面，所以调用时要写 `math::add(2, 3)`，中间的两个冒号 `::` 干的是 JavaScript 里 `math.add` 中那个点的活。程序打印出 5 和 20。最后一行想直接用 `math::FACTOR`，可它是私有的，编译器会报错 E0603，所以这一行只能注释掉。

在 Rust 里，模块不一定对应一个文件：你写 `mod name { … }`，花括号括住的就是这个模块的全部内容。把上面的代码放进 `src/main.rs`，运行 `cargo run`，会打印 `5` 和 `20`。和 JavaScript 相比，有两点不一样：

- 什么东西都不用 import。`main` 在模块外面，所以它写的是路径 `math::add`；`::` 干的是 `math.add` 里那个点的活。
- “私有”是跟着模块走的，不是跟着文件走的：`main` 和 `math` 在同一个文件里，`FACTOR` 对 `main` 来说照样看不见。

`///` 开头的那一行是**文档注释**（documentation comment），是写给使用者看的说明。它的作用相当于 JavaScript 里的 JSDoc 注释（写法是 `/** … */`）。把鼠标停在函数上，编辑器会把它显示出来；运行 `cargo doc --open`，Cargo 会把所有文档注释变成一个文档网站，就像 JavaScript 世界里的 typedoc 工具给 TypeScript（给 JavaScript 加上类型标注的一种写法）项目做的那样。（`//!` 开头的注释是给整个模块写说明的。）

### `use`：导入名字

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **`import { add } from "./math.js";`**：从文件 `./math.js` 把 `add` 拿进来。`./` 表示“本文件夹里的”；花括号里可以一次写好几个名字，用逗号隔开。
> - **`as`**：“改个名字叫”的意思。`timesTen as tenfold` 表示拿进来以后，在这个文件里它叫 `tenfold`。
> - **`import * as math from "./math.js";`**：把整个模块当成一个东西拿进来，叫它 `math`；以后用 `math.add` 这样的写法使用里面的函数。
> - **`export default`**：JavaScript 的一种写法，给模块指定一个“默认导出”的东西，导入它时名字可以随便起。Rust 里没有这个写法。
> - **外部 crate**：不是你现在写的这个 crate，比如 Rust 自带的标准库 `std`，或者你下载来的别人写好的库。
> - **Node.js**：在浏览器之外运行 JavaScript 的程序。
> - **`package.json`**：一个 JavaScript 项目的说明清单，写着项目叫什么、用到了哪些包。其中 `"type": "module"` 的意思是“这个项目里的 `.js` 文件都按 ES 模块的规矩来读”。

`use` 给一个路径绑一个短名，和 `import` 做的事一样，花样也一样：可以一次写一串名字，可以改个名字，也可以把整个模块当成一个东西拿进来。

```js
// JavaScript —— main.js：一次导入一串名字、改个名，以及把整个模块当成一个对象
import { add, timesTen as tenfold } from "./math.js";
import * as math from "./math.js";

console.log(add(2, 3));            // 5
console.log(tenfold(2));           // 20
console.log(math.add(2, 3));       // 5
```

上面这段 JavaScript 代码做的事：这是一个叫 `main.js` 的文件。第一行从 `./math.js` 拿进两个函数：`add` 还叫 `add`，`timesTen` 改名叫 `tenfold`。第二行把 `./math.js` 整个模块拿进来，叫它 `math`。然后三次打印：直接调用 `add(2, 3)` 得到 5；用新名字调用 `tenfold(2)` 得到 20；通过 `math.add(2, 3)` 再调用一次 `add`，还是得到 5。

```rust
// Rust —— `use` 给一个路径绑一个短名；代码本身留在原地
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }       // 上面那个模块，去掉了 FACTOR
    pub fn times_ten(a: i32) -> i32 { a * 10 }
}

use crate::math::{add, times_ten as tenfold};   // 一串名字，其中一个改了名 —— 和上面那个 import 一样

fn main() {
    println!("{} {} {}", add(2, 3), tenfold(2), math::add(2, 3));   // 5 20 5
}
```

上面这段 Rust 代码做的事：`mod math { … }` 还是那个模块，只是去掉了私有的 `FACTOR`。`use crate::math::{add, times_ten as tenfold};` 这一行从 crate 的根部找起，进到 `math` 模块，拿出两个函数：`add` 还叫 `add`，`times_ten` 在这个文件里改名叫 `tenfold`。所以 `main` 里三种写法都能用：`add(2, 3)`、`tenfold(2)`，或者写全路径 `math::add(2, 3)`，打印出 `5 20 5`。

`import * as math` 在这里没有单独对应的一行：`math` 这个名字本来就已经能用了，因为这个模块就是在这个文件里声明的。另外，`./math.js` 后面的 `.js` 不能省——Node 不会替你去试 `.js`（上层的某个文件夹里要是有个 `package.json` 写着 `"type": "module"`，Node 就把 `.js` 文件当成 ES 模块来读）。

`use` 只是个简称：它什么都不复制，也打不开本来就锁着的东西——`use crate::math::FACTOR;` 会报同一个 E0603。`use` 起的名字，只在写这一行的那个模块里有效；别的模块，哪怕是嵌在它里面的子模块，也得自己写一行 `use`，或者写全路径。外部 crate 的名字是路径的第一段（比如 `use std::collections::HashMap;`，第 5 章讲过），而 `crate::` 永远指*现在这个* crate。Rust 里没有 `export default`：一个名字就是它路径的最后一段，除非你用 `as` 改了名。

### 路径：`crate::`、`super::` 和 `self::`

模块可以一层套一层（这叫嵌套），这时路径从哪里开始写就有讲究了。每一种起点都对应一个关键字：

- `crate::`——当前 crate 的根部（root，也就是最顶层）：`main.rs` 或 `lib.rs` 的最上面一层。
- `super::`——上一级模块，就像文件路径里的 `../`。
- `self::`——你现在所在的这个模块；写它是为了让一行 `use` 的意思更明确。

> **💡 生活比喻**
> 给人指路，可以说“从公司大门口进来，先到数学部，再找 `add`”，也可以说“回上一层楼，找对面那间办公室”。前一种说法不管说话的人在哪儿都管用；后一种说法，得先知道说话的人自己站在哪一层，才明白“上一层”指的是哪里。
>
> 对应到程序里：“从公司大门口写起”是 `crate::`（当前 crate 的根部）；“回上一层”是 `super::`（上一级模块）；“本部门”是 `self::`（你现在所在的模块）。

```rust
// Rust —— 从 `shop::prices` 模块里往外看，路径的三种起点
const STORE: &str = "Fresh Market";        // 私有，但根部以下的所有模块都看得见它

mod shop {
    fn wrap(text: &str) -> String {        // `shop` 的私有辅助函数
        format!("[{text}]")
    }

    pub mod prices {
        pub fn receipt(item: &str, price: f64) -> String {
            format!("{}: {} {:.2}", crate::STORE, super::wrap(item), price * 1.2)
        }
    }
}

use self::shop::prices;                    // `self` = 这一行所在的模块；在这里写 `crate::` 效果一样

fn main() {
    println!("{}", prices::receipt("bread", 4.5));    // Fresh Market: [bread] 5.40
}
```

上面这段 Rust 代码做的事：最上面定义了一个常量 `STORE`（店名 `Fresh Market`），它是私有的。`shop` 是一个模块，里面有一个私有函数 `wrap`（把一段文字用方括号包起来），还有一个公开的子模块 `prices`（价目）。`prices` 里的 `receipt` 函数开一张小票：用 `crate::STORE` 取店名（从根部找起），用 `super::wrap(item)` 调上一级模块的 `wrap`（把商品名包上方括号），再把价格乘以 1.2。`use self::shop::prices;` 把 `prices` 拿到根部来用，`self` 指“这一行所在的模块”，也就是根部。打印出来是 `Fresh Market: [bread] 5.40`。

`wrap` 和 `STORE` 都是私有的，`prices` 却两个都能用：一个私有的东西，在它所在的模块里看得见，**在嵌套于这个模块里的每一个模块里也都看得见**；反方向就不行了，外面的模块看不见里面模块的私有东西。另外，不以这三个关键字开头的路径，是从当前模块算起的（或者写的是外部 crate 的名字），所以养成写 `crate::` 的习惯更稳妥。

### `pub` 用在结构体、字段和枚举上

> **📖 名词解释**（这一节的新面孔）
> - **结构体（struct）和字段（field）**：结构体是把几个值打包在一起的一种类型，里面的每个值叫一个字段，比如 `User` 的 `id`、`name` 和 `token`。第 5 章讲过。
> - **方法（method）**：写在 `impl` 块里、跟着某个结构体走的函数。第 5 章讲过。
> - **枚举（enum）和变体（variant）**：“多选一”的盒子，每一种情况叫一个变体。第 6 章讲过。
> - **TypeScript 的 `private` 和 JavaScript 的 `#` 字段**：两种“这个成员只能在类（class）内部访问”的写法。

`pub` 写在结构体前面，公开的只是它的*名字*。字段默认还是私有的，每个字段要各自写上 `pub` 才公开；方法也一样——这一点像 TypeScript 里标了 `private` 的类成员，或者 JavaScript 类里的 `#` 字段。

```rust
// Rust —— `pub struct` 公开的是名字，不是字段
mod models {
    pub struct User {
        pub id: u32,                        // 公开：谁都能读它、改它
        pub name: String,
        token: String,                      // 私有：只有 `models` 里面的代码能碰它
    }

    impl User {
        pub fn new(id: u32, name: &str) -> User {    // 得到一个 User 的唯一公开办法
            User { id, name: name.to_string(), token: String::from("hidden") }
        }
        pub fn has_token(&self) -> bool { !self.token.is_empty() }   // 读 `token`：在 `models` 里面没问题
    }
}

fn main() {
    let user = models::User::new(1, "Ada");
    println!("{} {} {}", user.id, user.name, user.has_token());    // 1 Ada true
    // println!("{}", user.token);                   // ❌ error[E0616]: field `token` of struct `User` is private（token 字段是私有的）
    // let other = models::User { id: 2, ..user };   // ❌ error[E0451]: field `token` of struct `User` is private（有私有字段，不能自己拼出一个 User）
}
```

上面这段 Rust 代码做的事：`models` 模块里有一个结构体 `User`，三个字段里 `id` 和 `name` 是公开的，`token`（令牌）是私有的。`impl User { … }` 里是它的两个公开方法：`User::new(1, "Ada")` 造出一个 `User`，`token` 在里面被设成 `"hidden"`；`has_token()` 问一句“它有没有令牌”。`main` 里造了一个用户，打印出 `1 Ada true`。最后两行被注释掉了：在 `models` 外面读 `user.token` 会报 E0616；想自己拼一个 `User`（哪怕只是照着 `user` 改一个字段）也会报 E0451，因为 `token` 是私有的，外面给不了它。

在 `models` 外面，`User` 只能用 `User::new` 来造，它的 `token` 既读不到，也改不了。枚举就简单多了：`pub enum` 让每一个变体都公开，没办法只藏起其中一个变体。

### 受限的可见性：`pub(crate)`

一个东西能被谁看见、被谁用，叫它的**可见性**（visibility）。私有和公开是两档，`pub(crate)` 是夹在中间的一档：“在这个 crate 里到处都可见，出了这个 crate 就不行”——用来放那种几个模块都要用、但外人不该调用的辅助函数。（`pub(super)` 是同样的办法，范围换成上一级模块以及它里面的所有东西。）在一个文件内部，JavaScript 没有和它对应的东西。最接近的工具是 `package.json` 里的 `exports` 字段：它把没列出来的文件对别的包藏起来。

```rust
// Rust —— `pub(crate)`：给整个 crate 用的辅助函数，不给外面的世界
mod text {
    pub(crate) fn slugify(title: &str) -> String {    // 这个 crate 里的每个模块都可以调用它
        title.to_lowercase().replace(' ', "-")
    }
}

mod posts {
    use crate::text::slugify;                         // 要是 `slugify` 是私有的：❌ error[E0603]: function `slugify` is private

    pub fn slug(title: &str) -> String {
        slugify(title)
    }
}

fn main() {
    println!("{}", posts::slug("Rust For Everyone"));    // rust-for-everyone
}
```

上面这段 Rust 代码做的事：`text` 模块里的 `slugify` 把一个标题变成网址里那种写法：全部改成小写，再把空格换成 `-`。它标着 `pub(crate)`，所以同一个 crate 里的 `posts` 模块可以用 `use crate::text::slugify;` 把它拿进来，自己的 `slug` 函数直接调用它。打印出 `rust-for-everyone`。要是 `slugify` 前面什么都没写，它就是私有的，那一行 `use` 会报 E0603。

### 把模块搬进它自己的文件

内联模块（inline module，就是前面那种直接写在文件里的模块）用来装十来行代码还可以。代码再多，就给它一个自己的文件，原处只留一句声明——也就是 `mod math;` 这样的一行，它只说“有这么一个模块”，不写内容；文件放在哪里，按下面的规矩来。下一个代码块展示的是两个文件，所以它自己编译不过。

```rust,ignore
// src/main.rs —— `mod math;` 没有花括号：编译器会去找 src/math.rs 或 src/math/mod.rs
mod math;

fn main() {
    println!("{}", math::add(2, 3));   // 5
}

// src/math.rs —— 只放模块里的东西；没有 `mod math { … }` 这层外壳
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

```text
src/
├── main.rs          ← holds `mod math;`
└── math.rs          ← the body of the module `math`
```

上面这张图是文件夹的样子：`src` 文件夹里有两个文件。`main.rs` 里写着 `mod math;`；`math.rs` 里是模块 `math` 的内容。图里的 `├──` 和 `└──` 是画树状图用的线，表示“这个文件夹里有什么”。

1. `mod x;` 写在 `src/main.rs` 或 `src/lib.rs` 里，会加载 `src/x.rs` 或 `src/x/mod.rs`。这两个文件指的是同一个模块；选一种写法，一直用下去。
2. `mod x;` 写在另一个模块里面，加载的是*那个模块下面*的文件：`src/shop.rs` 里写 `mod prices;`，指的是 `src/shop/prices.rs` 或 `src/shop/prices/mod.rs`。
3. 别的都不变；而且，没有任何 `mod` 声明过的文件，根本不会被编译。

***

## crate 和 npm 包

> **📖 名词解释**（这一节的新面孔）
> - **库 crate（library crate）**：写给别的 crate 用的代码。
> - **二进制 crate（binary crate）**：一个带 `fn main` 的程序，`cargo run` 跑的就是它。
> - **`Cargo.toml`**：一个 Cargo 包的说明清单，写着包的名字、版本，以及它依赖哪些 crate。第 2 章讲过。
> - **入口文件（entry file）**：使用一个包时，先被加载的那个文件。
> - **JSON**：一种用文字表示数据的格式。`package.json` 就是一个 JSON 文件。
> - **再导出（re-export）**：把别处定义的东西在自己的地盘上再公开一次，使用者就不用知道它原来放在哪里。
> - **连字符**：像 `my-app` 中间那个 `-` 这样的符号。

三个 Rust 的词，从里往外说：

- **模块**是 crate 里一块有名字的代码——你刚刚看到的都是它。
- **crate** 是编译器一口气编译的东西：一棵模块树。*库 crate* 是写给别的 crate 用的代码；*二进制 crate* 是一个带 `fn main` 的程序——到现在为止 `cargo run` 跑过的都是它。
- **包**是你发布出去、别人依赖的东西：一个文件夹，里面有一份 `Cargo.toml`，以及一个或几个 crate。

> **💡 生活比喻**
> 一家小厂做出一整台洗衣机。这台洗衣机就是一个 crate：它是一个完整的整体，要么自己能转起来（程序），要么是专门供给别人装进别的机器里用的一整套零件（库）。出厂时，它被装进一个贴了标签的纸箱，标签上写着名字和型号。一个纸箱里可以放一台，也可以放好几台。
>
> 对应到程序里：洗衣机是 crate；贴着标签的纸箱是包（package），标签就是 `Cargo.toml`；能自己转起来的是二进制 crate，给别人用的是库 crate。口语里洗衣机也常被叫作“包”，这一章里为了不混，只把纸箱叫“包”。

一个 npm 包是一个装着许多文件的文件夹，每个文件都是一个模块。它的入口文件——按惯例是 `index.js`——在 `package.json` 里写着名字，而且常常只做一件事：把别处的东西再导出一次，比如 `export { add } from "./src/math.js";`：

```json
{
  "name": "@acme/my-app",
  "version": "1.0.0",
  "main": "./index.js",
  "exports": { ".": "./index.js" }
}
```

上面这份 `package.json` 写着：这个包叫 `@acme/my-app`（npm 允许用 `@组织名/包名` 的形式起名），版本是 `1.0.0`；`main` 说入口是 `./index.js`；`exports` 也说入口是 `./index.js`。

`main` 写的是 `import … from "@acme/my-app"` 会加载的那个文件；`exports` 是做同一件事的新写法，两个都写了的时候，听 `exports` 的。

Cargo 的包则有固定的入口：最多**一个库 crate**（`src/lib.rs`），还有任意多个**二进制 crate**（`src/main.rs`，再加上 `src/bin/` 里的每个文件各一个）。`cargo new` 给你 `src/main.rs`，`cargo new --lib` 给你 `src/lib.rs`；有点规模的程序两样都有。下一个代码块展示的是两个 crate 的根部。它们要配合起来才能工作，所以这里没有编译。

```rust,ignore
// src/lib.rs —— 库 crate 的根部
pub mod math;                    // 文件 src/math.rs 变成模块 `my_app::math`
pub use crate::math::add;        // 一次再导出，就像上面那个入口文件：使用者写 `my_app::add`

// src/main.rs —— 二进制 crate 的根部，它是另一个 crate
use my_app::add;                 // 通过包的名字找到这个库，和用别的 crate 一样

fn main() {
    println!("{}", add(2, 3));   // 5
}
```

上面这段代码做的事：`src/lib.rs` 是库 crate 的根部。`pub mod math;` 把文件 `src/math.rs` 变成一个叫 `my_app::math` 的模块；`pub use crate::math::add;` 把 `math` 模块里的 `add` 再导出一次，于是外面的人可以直接写 `my_app::add`。`src/main.rs` 是二进制 crate 的根部，它是另一个 crate：`use my_app::add;` 通过包的名字找到这个库，打印出 `5`。

`pub use` 是一次**再导出**，相当于 Rust 版的 `export … from`：它绑定一个名字，并且在它所在的位置把这个名字公开出去。还有两个细节，几乎人人都会被绊一下。`main.rs` 和 `lib.rs` 是两个 crate，所以这个程序使用这个库时，和一个陌生人没区别：只能用 `pub` 的东西，而且要写 `use`，再加包的名字。还有，连字符会变成下划线——包 `my-app` 在路径里写成 `my_app`，因为 `my-app` 会被当成减法。

***

## 工作区和 monorepo

> **📖 名词解释**（这一节的新面孔）
> - **代码仓库（repository）**：存放一个项目全部文件的地方，许多人的项目一起合作时也用它。
> - **依赖（dependency）**：你的项目要用到的、别的包里的代码。
> - **链接**：不复制、不下载，直接指到本机上的那份文件。
> - **成员（member）**：工作区里的每一个包。
> - **锁文件（lock file）**：记录每个依赖的确切版本的文件。Cargo 的锁文件叫 `Cargo.lock`，npm 的叫 `package-lock.json`。
> - **路径依赖（path dependency）**：在依赖清单里直接写出另一个包在本机上的位置。
> - **`target/` 文件夹**：Cargo 的文件夹，放在项目里面，编译出来的东西都放在这里。

**monorepo** 是把许多个包放在同一个代码仓库里，让它们在本地就能互相使用。在 npm 里，这叫*工作区*：根目录的 `package.json` 用 `"workspaces"` 列出各个文件夹，于是对其中一个包的依赖（比如 `"utils": "*"`，`"*"` 的意思是“哪个版本都行”）会用链接的方式接上，而不是从网上下载。Cargo 的**工作区**是同一个思路：根目录一份 `Cargo.toml`，里面有一张 `[workspace]` 表——这里是没有自己的 `[package]` 的那种——成员则是普通的包，各有自己的 `Cargo.toml`。

> **💡 生活比喻**
> 几个人合租一套房子。每个人都有自己的房间和自己的物品清单（每个包自己的 `Cargo.toml`），门口贴着一张住户名单（根目录的 `Cargo.toml`），大家共用一个储藏室（`target/` 文件夹）和一张公共的购物小票（`Cargo.lock`，记着每样东西实际买的是哪个版本）。室友要借东西，直接敲隔壁的门，不用再上网买一份。
>
> 对应到程序里：合租的房子是工作区；住户名单是根目录 `Cargo.toml` 里的 `[workspace]` 表；每个室友是一个成员包；“敲隔壁的门”是路径依赖（`path = "../utils"`）；“上网买”是从网上下载别人的包。

```toml
[workspace]
members = ["crates/app", "crates/utils"]
resolver = "2"        # Cargo warns without it: no [package] here to read an edition from
```

上面这份根目录的 `Cargo.toml` 只有一张 `[workspace]` 表：`members` 列出两个成员所在的文件夹。`resolver` 指定 Cargo 用哪一版依赖解析规则（解析依赖，就是算出每个依赖用哪个版本、开哪些功能）。这一行不写的话 Cargo 会给出警告，因为这份文件里没有 `[package]`，也就没有 `edition`（版次，也就是 Rust 每隔几年更新一次的一套语言规则，比如后面 `app` 的 `2021`）可供它判断。

```text
shop/
├── Cargo.toml           ← the root: only the [workspace] table
├── Cargo.lock           ← one lock file for all members
└── crates/
    ├── app/             ← a package: Cargo.toml with [package], and src/main.rs
    └── utils/           ← a package: Cargo.toml with [package], and src/lib.rs
```

上面这张图是文件夹的样子：最上面是根目录 `shop`，里面有 `Cargo.toml`（只有一张 `[workspace]` 表）和 `Cargo.lock`（所有成员共用的一个锁文件）。`crates` 文件夹里是两个包：`app` 有自己的 `Cargo.toml`（里面有 `[package]`）和 `src/main.rs`；`utils` 有自己的 `Cargo.toml`（里面也有 `[package]`）和 `src/lib.rs`。

一个成员要通过**路径依赖**来使用另一个成员，这是 Rust 版的 `"utils": "*"`：

```toml
# crates/app/Cargo.toml
[package]
name = "app"
version = "0.1.0"
edition = "2021"

[dependencies]
utils = { path = "../utils" }      # relative to this file; `use utils::…;` works from here on
```

上面是 `app` 这个包的 `Cargo.toml`：`[package]` 里写着名字、版本和 `edition`；`[dependencies]`（依赖）里写着要用 `utils`，位置是 `../utils`——这个路径是相对本文件来说的。写上这一行以后，`app` 里就能写 `use utils::…;` 了。

从根目录运行，`cargo build` 和 `cargo test` 一次对所有成员生效；`-p` 用来挑出一个包，比如 `cargo run -p app`——相当于 npm 里的 `--workspace=app`。所有成员共用一个 `Cargo.lock` 和一个 `target/` 文件夹，所以依赖只编译一次，不是每个成员各编译一次。

> 📌 **另请参阅：** [第 8.1 章 — 包管理：Cargo 和 npm](ch08-1-package-management-cargo-vs-npm.md) 讲依赖、版本和发布；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 有更多关于 `cargo doc` 的内容。

---

## 练习

<details>
<summary><strong>🏋️ 练习：把一个程序拆成模块</strong>（点击展开）</summary>

**挑战**：下面这个程序能跑，但所有东西都堆在一处。把它拆成两个模块，`models` 和 `utils`，打印出来的内容不能变。

```rust
// Rust —— 起点：一整块代码
struct WeatherReport {
    city: String,
    temp_celsius: f64,
}

fn report(weather: &WeatherReport) -> String {
    format!("{}: {:.1} °C", weather.city, weather.temp_celsius)
}

fn main() {
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    println!("{}", report(&weather));    // Oslo: 4.5 °C
}
```

1. `WeatherReport` 放进 `models`，`report` 放进 `utils`。别的模块需要用到的东西，都标上 `pub`。
2. `utils` 用 `use` 从 `models` 里导入它需要的东西；`main` 通过它自己的 `use` 来调用 `report`。
3. 先用内联模块（`mod models { … }`）写一遍。然后把每个模块搬进各自的文件（`src/models.rs`、`src/utils.rs`），`main.rs` 里只留下 `mod models;` 和 `mod utils;`——别的都不用改。

<details>
<summary>🔑 参考答案</summary>

```rust
mod models {
    pub struct WeatherReport {
        pub city: String,
        pub temp_celsius: f64,
    }
}

mod utils {
    use crate::models::WeatherReport;    // 一个模块用 use 拿进它需要的、定义在别的模块里的东西

    pub fn report(weather: &WeatherReport) -> String {
        format!("{}: {:.1} °C", weather.city, weather.temp_celsius)
    }
}

use crate::models::WeatherReport;        // `main` 需要的
use crate::utils::report;

fn main() {
    let weather = WeatherReport { city: String::from("Oslo"), temp_celsius: 4.5 };
    println!("{}", report(&weather));    // Oslo: 4.5 °C
}
```

**关键要点**：`mod` 搭出模块的树，`pub` 打开别的模块需要的东西，每个模块都写自己的 `use` 行。一个模块是直接写在文件里，还是放进单独的文件，路径和可见性都不会变。

</details>
</details>

***
