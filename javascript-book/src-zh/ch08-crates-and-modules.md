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

### 三种起点再用一次：每一步从哪里开始数

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **`./`**：“本文件夹”。`./frame.js` 就是“和现在这个文件在同一个文件夹里的 `frame.js`”。
> - **`../`**：“上一层文件夹”。`../school.js` 就是“上一级文件夹里的 `school.js`”。
> - **`ERR_MODULE_NOT_FOUND`**：Node 的一种报错，意思是“找不到你要 `import` 的那个文件”。

上一个例子里，三种起点各出现了一次，但都是一带而过。这一次换一个场景，把每一种各解决什么问题看清楚：`crate::` 不用数层数，`super::` 是回到上一层，`self::` 指“这一行所在的模块”，所以它在不同的位置，指的不是同一个模块。先看 JavaScript 是怎样在文件夹之间找文件的。

```js
// JavaScript —— science/exams.js：用相对路径找到别的文件
import { SCHOOL } from "../school.js";    // 上一层文件夹里的 school.js
import { frame } from "./frame.js";       // 同一个文件夹里的 frame.js

export function report(student, score) {
  return SCHOOL + " " + frame(student) + " " + (score + 5);
}

// JavaScript —— main.js（在根文件夹里）：从这边看，exams 在下一层
import * as exams from "./science/exams.js";
console.log(exams.report("Ada", 86.5));   // Sunrise Middle School 【Ada】 91.5
```

上面这段 JavaScript 代码做的事：前七行属于 `science` 文件夹里的 `exams.js`。开头的两行 `import`（拿进来用）是按“从 `exams.js` 出发该怎么走”写的：`../school.js` 先往上走一层，找到根文件夹里的 `school.js`，拿出校名 `SCHOOL`；`./frame.js` 在同一个文件夹里找到 `frame.js`，拿出 `frame`（它把一段文字用【】包起来）。然后定义并公开一个函数 `report`（开成绩单）：把校名、包好的学生名、加上 5 分以后的分数，用空格连成一串。最后两行属于根文件夹里的 `main.js`：`import * as exams` 把 `./science/exams.js` 整个拿进来，叫它 `exams`（这种写法前面见过），路径是往下走一层的 `./science/`。然后调用 `exams.report("Ada", 86.5)`，打印出 `Sunrise Middle School 【Ada】 91.5`。

`school.js` 和 `frame.js` 这两个文件没有单独列出来：`school.js` 只有一行，`export const SCHOOL = "Sunrise Middle School";`；`frame.js` 只有一个函数，把交给它的文字用【】包起来。

Rust 的 `use` 和路径里不写文件夹，写的是模块：根部、`science`、`science` 里面的 `exams`。

```rust
// Rust —— 同一件事用模块来做：根部、science、science::exams
const SCHOOL: &str = "Sunrise Middle School";    // 根部的私有常量：整棵树里都看得见

mod science {
    fn frame(text: &str) -> String {             // `science` 的私有辅助函数
        format!("【{text}】")
    }

    pub mod exams {                              // 模块前面也要写 pub，外面才进得来
        fn bonus(score: f64) -> f64 {            // `exams` 自己的私有辅助函数
            score + 5.0
        }

        pub fn report(student: &str, score: f64) -> String {
            // crate::SCHOOL  —— 从根部往下数，写在树的哪一层都一样
            // super::frame   —— 回到上一层（science）找 frame
            // self::bonus    —— 本模块（exams）里的 bonus
            format!("{} {} {}", crate::SCHOOL, super::frame(student), self::bonus(score))
        }
    }

    pub fn poster(student: &str, score: f64) -> String {
        use self::exams::report;                 // self:: 指“这一行所在的模块”，这里是 science
        report(student, score)
    }
}

fn main() {
    println!("{}", science::poster("Ada", 86.5));    // Sunrise Middle School 【Ada】 91.5
}
```

上面这段 Rust 代码做的事：根部的 `SCHOOL` 是私有常量。`science` 是一个模块，里面有一个私有函数 `frame`（把文字用【】包起来）和一个公开的子模块 `exams`。`exams` 里有一个私有函数 `bonus`（加上 5 分）和一个公开函数 `report`。`report` 的最后一行把三种起点用全了：`crate::SCHOOL` 从根部往下找校名；`super::frame(student)` 回到上一层模块 `science`，调用它的 `frame`；`self::bonus(score)` 用的是本模块 `exams` 自己的 `bonus`。`science` 里还有一个公开函数 `poster`，它先用 `use self::exams::report;` 把子模块的 `report` 拿进来，再调用。最后打印出 `Sunrise Middle School 【Ada】 91.5`。

把这棵树画出来，三种起点各自站在哪里就一目了然了：

```text
crate（根部）                   ← crate:: 从这里往下数：crate::SCHOOL
├── SCHOOL
└── science                     ← 从 exams 往上看一层是它：super::frame
    ├── frame()
    └── exams                   ← report 这个函数写在它里面：self::bonus
        └── bonus()
```

- `crate::` 像“从公司大门口写起”。JavaScript 默认没有对应的写法：`./` 和 `../` 都是相对“现在这个文件”说的，文件一搬家，里面的路径就得重新数层数。把上面的 `exams.js` 搬到根文件夹、`import` 却原样不动，`../school.js` 就会指到项目的上一层去，Node 报 `ERR_MODULE_NOT_FOUND`。用 `crate::` 写的路径没有这个问题：模块在树里搬到哪里，这句话都不用改。（Node 也能做到类似的事：在 `package.json` 的 `imports` 字段里给项目里的文件起一个固定的名字，比如 `#src/school.js`。这本书不展开。）
- `super::` 像 `../`，只不过数的是模块的层数，不是文件夹的层数。
- `self::` 指“这一行所在的模块”，所以同一个词在不同位置指的不是同一个模块：在 `report` 里它是 `exams`，在 `poster` 里它是 `science`。它可以省略，`bonus(score)`、`use exams::report;` 都能编译。写上它，是在提醒读代码的人：这个名字是本模块里的，不是哪个外部 crate 的。
- 模块自己也有可见性。`exams` 前面写了 `pub`，外面的人才进得去；不写的话，`report` 哪怕标了 `pub`，外面的人也用不了（本章的“常见错误”会看到这个报错）。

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

### 再导出：让使用者只认识一扇门

> **📖 名词解释**（这一节用到的 JavaScript 写法）
> - **`export * from "./math.js";`**：再导出的一种写法：把 `math.js` 公开的东西，在当前这个文件里原样再公开一次。`*` 表示“全部”。
> - **`export { wrap as bracket } from "./text.js";`**：再导出的另一种写法：只挑一个名字，顺手改个名。
> - **`SyntaxError`**：Node 的一种报错。这一节里出现它，是因为 `import` 要的名字，那个模块并没有公开。

前面 `src/lib.rs` 那段代码里有一句 `pub use crate::math::add;`，说它相当于入口文件里的 `export … from`。这句话值得单独讲清楚，因为真实的项目天天用它：功能分散在许多模块里，对外的只有一个“入口”；入口自己什么都不做，只把该公开的东西再公开一次。先看 JavaScript 怎么写。

```js
// JavaScript —— index.js：自己一行功能都不写，只把别处的东西再公开一次
export * from "./math.js";                    // math.js 里公开的东西，全部原样再导出
export { wrap as bracket } from "./text.js";  // 只再导出一个名字，顺便改名叫 bracket

// JavaScript —— main.js：使用者只认识 index.js
import { add, sub, bracket } from "./index.js";
console.log(add(2, 3), sub(5, 1), bracket("bread"));   // 5 4 [bread]
```

上面这段 JavaScript 代码做的事：前两行属于一个叫 `index.js` 的文件。第一行把 `math.js` 公开的东西（这里是 `add` 和 `sub`）原样再公开一次。第二行只挑了 `text.js` 的 `wrap` 一个名字，并且改名叫 `bracket` 再公开。后两行属于 `main.js`：它只从 `./index.js` 这一个文件 `import`，根本不认识 `math.js` 和 `text.js`，却能用上三个函数，打印出 `5 4 [bread]`。

```rust
// Rust —— `pub use`：在自己的位置上，把别处的东西再公开一次
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
    pub fn sub(a: i32, b: i32) -> i32 { a - b }
}

pub mod api {
    mod text {                                   // 藏在 `api` 里面，没有 pub：外面看不见它
        pub fn wrap(text: &str) -> String { format!("[{text}]") }
    }

    pub use crate::math::*;                      // 相当于 export * from "./math.js"
    pub use self::text::wrap as bracket;         // 相当于 export { wrap as bracket } from "./text.js"
}

fn main() {
    println!("{} {} {}", api::add(2, 3), api::sub(5, 1), api::bracket("bread"));   // 5 4 [bread]
    // println!("{}", api::text::wrap("bread")); // ❌ error[E0603]: module `text` is private（text 模块是私有的）
}
```

上面这段 Rust 代码做的事：`math` 模块里有两个公开函数。`api` 模块里一个函数都不写：`text` 是藏在它里面的一个小模块，前面没有 `pub`，所以 `api` 外面的人看不见它。接下来两行是 `pub use`：`pub use crate::math::*;` 把 `math` 里公开的东西全部再导出；`pub use self::text::wrap as bracket;` 只把 `text` 的 `wrap` 再导出，改名叫 `bracket`。`main` 只写 `api::…`，打印出 `5 4 [bread]`。最后一行想绕过 `bracket`、直接去用 `api::text::wrap`，可 `text` 是私有的，编译器会报 E0603，所以只能注释掉。

> **💡 生活比喻**
> 公司大门口有个前台。来访者不知道、也不必知道公司里有哪些部门：要办“加法”，跟前台说一声，前台把他转给数学部；要“打包”，前台转给包装部。哪天公司内部改组，包装部并进了别的部门，来访者要说的那几句话一个字都不用变，变的只是前台手里的转接表。
>
> 对应到程序里：来访者是 `main.js`（Rust 里就是 `main`）；前台是 `index.js`（Rust 里是 `api` 模块）；前台“转给谁”是再导出，也就是 `export … from` 和 `pub use`；数学部和包装部是 `math` 和 `text`。

两边有几条一样的规矩：

- 只能再导出公开的东西。`text.js` 里没写 `export` 的函数，`index.js` 再怎么写也转不出去：运行 `main.js`，Node 会报一个 `SyntaxError`，说找不到名叫 `wrap` 的导出。Rust 这边，`pub use` 一个私有函数时，编译器会报 E0603（`is private`，这个函数是私有的）。
- 名字撞了，那个名字就谁也用不了。两个 `export *` 的文件里都有 `add` 时，`index.js` 里就没有 `add` 这个导出了：`import { add }` 会报错，不重名的名字照常能用。Rust 一模一样：两行通配的 `pub use` 都带来一个 `add` 时，编译器先给出一个警告（ambiguous glob re-exports，通配再导出有歧义）；等谁真的去写 `api::add`，再报 E0659（`is ambiguous`，有歧义）。
- `pub use` 里的 `pub` 不能漏。漏了它，这一行就只是一句普通的 `use`：短名只在自己模块里有效，别人写 `api::add` 照样得到 E0603。

***

## 工作区和 monorepo

> **📖 名词解释**（这一节的新面孔）
> - **代码仓库（repository）**：存放一个项目全部文件的地方；很多人一起做一个项目时，大家共用这一个仓库。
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

上面这份根目录的 `Cargo.toml` 只有一张 `[workspace]` 表：`members` 列出两个成员所在的文件夹。`resolver` 指定 Cargo 用哪一版依赖解析规则（解析依赖，就是算出每个依赖用哪个版本、开哪些功能）。这一行不写的话 Cargo 会给出警告，因为这份文件里没有 `[package]`，也就没有 `edition`（版次，也就是 Rust 每隔几年更新一次的一套语言规则）可供它判断。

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

这里的 `edition` 写的是 `2021`，一个旧一点的版次，这个例子照样能运行。你自己用 `cargo new` 新建 `app` 和 `utils` 时，Cargo 替你填的是当前的默认版次（`2024`），不用改回去：根目录那份清单照抄就行。

从根目录运行，`cargo build` 和 `cargo test` 一次对所有成员生效；`-p` 用来挑出一个包，比如 `cargo run -p app`——相当于 npm 里的 `--workspace=app`。所有成员共用一个 `Cargo.lock` 和一个 `target/` 文件夹，所以依赖只编译一次，不是每个成员各编译一次。

### 常见错误

把模块搬进文件的那一步，几乎人人都会被下面两种报错拦住一次。

**错误一：写了 `mod math;`，文件却不在编译器要它待的地方。**

```rust,ignore
// Rust —— ❌ src/main.rs：声明了模块 math，可是 src/math.rs 不存在
mod math;

fn main() {
    println!("{}", math::add(2, 3));
}
```

```text
error[E0583]: file not found for module `math`
 --> src/main.rs:2:1
  |
2 | mod math;
  | ^^^^^^^^^
  |
  = help: to create the module `math`, create file "src/math.rs" or "src/math/mod.rs"
  = note: if there is a `mod math` elsewhere in the crate already, import it with `use crate::...` instead
```

不用读完整段话，只看 `help:` 那一行：编译器直接说出了它要的文件，`src/math.rs` 或者 `src/math/mod.rs`。为什么错：`mod math;` 是一句声明，只说“有一个叫 `math` 的模块”，自己不带内容；内容要到文件里去拿，文件不在它该在的位置，这句话就没法兑现。怎样改：照着 `help` 说的，把文件建在那里，或者把已有的文件搬过去：

```rust,ignore
// src/math.rs —— 只放模块里的东西，不用再套一层 `mod math { … }`
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

上面这个代码块是两个文件里的后一个，前一个就是那段 `src/main.rs`。两个文件要放在一起才编译得过，所以它单独编译不过。和文件位置有关的，还有两件事要记住：

- `mod x;` 写在不同的文件里，编译器要的路径也跟着变。比如 `src/shop.rs` 里写 `mod prices;`，它要的就是 `src/shop/prices.rs`（或者 `src/shop/prices/mod.rs`）。把 `prices.rs` 放在 `src/` 下面，同样报 E0583，`help` 里写的仍然是正确的位置。
- 反过来，文件建好了，却忘了写 `mod math;`：这个文件根本不会被编译，你改它，程序没有任何变化。要是别处用到了 `math::add`，编译器会报 E0433（`cannot find module or crate`，找不到这个模块或 crate），而且会直接提示你补上 `mod math;`。

**错误二：函数写了 `pub`，它所在的模块却忘了写。**

```rust,ignore
// Rust —— ❌ 这段代码编译不过：`prices` 前面少了 pub
mod shop {
    mod prices {
        pub fn receipt(item: &str) -> String {
            format!("{item}: 5.40")
        }
    }
}

fn main() {
    println!("{}", shop::prices::receipt("bread"));
}
```

```text
error[E0603]: module `prices` is private
  --> src/main.rs:11:26
   |
11 |     println!("{}", shop::prices::receipt("bread"));
   |                          ^^^^^^  ------- function `receipt` is not publicly re-exported
   |                          |
   |                          private module
   |
note: the module `prices` is defined here
  --> src/main.rs:3:5
   |
 3 |     mod prices {
   |     ^^^^^^^^^^
```

只看箭头：它指着路径里的 `prices`，下面一行写着 `private module`（私有模块）；再下面的 `note` 告诉你，这个模块定义在第 3 行。为什么错：`pub fn` 只是让 `receipt` 对 `prices` 外面的人可见。可外人得先走进 `prices`，才能见到 `receipt`，而 `prices` 这道门是关着的。一条路径上的每一段，都必须对写这条路径的地方开放。怎样改：给模块也写上 `pub`。

```rust
// Rust —— ✅ 模块和函数都公开，路径上每一道门都开着
mod shop {
    pub mod prices {                      // 补上 pub
        pub fn receipt(item: &str) -> String {
            format!("{item}: 5.40")
        }
    }
}

fn main() {
    println!("{}", shop::prices::receipt("bread"));    // bread: 5.40
}
```

### 深入一点：`import` 会先运行整个文件，`use` 什么也不运行

到这里的例子都是“一个文件用另一个文件”，方向只有一个。要是两个文件互相 `import`，会怎样？JavaScript 和 Rust 的答案完全不同，原因藏在一个很容易忽略的差别里：前面说 `use` 和 `import` 做的事一样，那只是“把名字拿进来”这一件；JavaScript 的 `import` 其实做了两件事，Rust 的 `use` 只做其中一件。

> **💡 生活比喻**
> 甲办法是这样：你找人事部要一份名单，人事部说“可以，不过按规定，我得先把今天的全部准备工作做完才能给你”；偏偏它的准备工作里有一项，是要找你拿一张表。两个人都在等对方先做完，谁也做不完。
>
> 乙办法是这样：公司在开门之前就印好了一本名录，每个部门提供哪些服务，上面写得清清楚楚。部门之间要互相帮忙，查名录就行，谁也不用等谁“准备完”。
>
> 对应到程序里：甲办法是 JavaScript 的 `import`，它要先把对方文件从头到尾运行一遍；乙办法是 Rust 的模块，编译器先读完整个 crate、登记好所有名字，`use` 和路径只是在查这张名录。

先说 `import` 多做的那件事。一个 JavaScript 文件最外层的代码（定义函数以外的那些，比如 `console.log`），会在“被别人 `import` 的那一刻”运行，而且只运行一次。

```js
// JavaScript —— main.js。a.js 的全部内容只有一句：console.log("a.js 运行了");
import "./a.js";            // 只运行 a.js，不从它那里拿任何东西
import "./a.js";            // 同一个文件 import 两次

console.log("main.js 运行了");
```

上面这段 JavaScript 代码做的事：`main.js` 的头两行都是 `import "./a.js"`。引号前面没有花括号，意思是“只运行这个文件，不从它那里拿东西”。接着打印一句 `main.js 运行了`。运行 `node main.js`，屏幕上是：

```text
a.js 运行了
main.js 运行了
```

`a.js 运行了` 只出现一次，而且排在 `main.js 运行了` 的前面。也就是说，`import` 不只是“把名字拿进来”：它先把那个文件从头到尾运行一遍（文件最外层的代码就在这时执行），而且不管 `import` 多少次，每个文件只运行一次，后来的人直接拿它交出来的结果。

现在让两个文件互相 `import`。

```js
// JavaScript —— b.js：它和 a.js 互相 import。a.js 一共三行，内容是：
//   import { greeting } from "./b.js";
//   export const PREFIX = "Hi, ";
//   console.log(greeting);
import { PREFIX } from "./a.js";

export const greeting = PREFIX + "Ada";   // ❌ 文件一被运行，这一行立刻要用 PREFIX
```

上面这段 JavaScript 代码做的事：`b.js` 从 `a.js` 拿进 `PREFIX`，然后在文件最外层定义并公开 `greeting`，它的值是 `PREFIX` 拼上 `"Ada"`。可 `a.js` 的第一行又要从 `b.js` 拿 `greeting`。运行 `a.js`，程序已经跑起来了才出错（运行时错误），Node 报的是：

```text
ReferenceError: Cannot access 'PREFIX' before initialization
```

过程是这样的：`a.js` 开始运行，第一行要 `import` `b.js`，于是它停在这里，先把 `b.js` 整个运行一遍；`b.js` 的最后一行立刻要用 `PREFIX`，可 `PREFIX` 要等 `a.js` 的第二行才定义，而 `a.js` 还停在第一行。把同样的关系写成 Rust，并且故意让 `a` 写在前面、用排在它后面的 `b`：

```rust
// Rust —— 两个模块互相引用：a 用 b 的函数，b 用 a 的常量
mod a {
    pub const PREFIX: &str = "Hi, ";

    pub fn run(name: &str) -> String {
        crate::b::greet(name)             // a 写在前面，照样能用写在后面的 b
    }
}

mod b {
    pub fn greet(name: &str) -> String {
        format!("{}{}", crate::a::PREFIX, name)
    }
}

fn main() {
    println!("{}", a::run("Ada"));        // Hi, Ada
}
```

上面这段 Rust 代码做的事：模块 `a` 里有一个公开常量 `PREFIX` 和一个公开函数 `run`，`run` 调用了模块 `b` 的 `greet`；而 `b` 的 `greet` 又反过来用了 `a` 的 `PREFIX`。把这两个模块的上下位置交换，结果一样，打印出 `Hi, Ada`。

原因在于模块里能放什么。Rust 的模块里只放**声明**：定义函数、定义常量、定义结构体。声明不“运行”，只是登记。编译器先把整个 crate 从头到尾读一遍，登记好所有模块和名字（这就是前面说的模块树），然后才去检查每个函数体里的路径。所以谁写在前面无所谓，互相引用也无所谓。程序跑起来以后，一行一行执行的只有 `main` 里的代码，以及 `main` 调用到的函数。

JavaScript 的文件里却可以放“马上就执行的命令”，而 `import` 会触发执行。所以两边各有一条习惯要记住：

- 写 JavaScript 时，互相 `import` 的文件，不要在最外层立刻使用对方的东西；把用法挪进函数里，等调用时再用。上面那个例子，把 `PREFIX + "Ada"` 挪进一个函数，就能正常运行。
- 写 Rust 时，没有“程序一开头就自动运行”的地方。想一开始就做一件事，把它写进 `main`，或者写成一个函数，由 `main` 去调用。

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

<details>
<summary><strong>🏋️ 练习：做一个“前台”模块</strong>（点击展开）</summary>

**挑战**：下面的程序里，`main` 直接调用两个模块。给它们做一个“前台”模块 `api`：`main` 只认识 `api`，别的模块都藏在后面，打印出来的内容不能变。

```rust
// Rust —— 起点：main 直接调用 weather 和 formatting
mod weather {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }
    pub fn to_celsius(fahrenheit: f64) -> f64 {
        (fahrenheit - 32.0) * 5.0 / 9.0
    }
}

mod formatting {
    pub fn money(amount: f64) -> String {
        format!("${amount:.2}")
    }
}

fn main() {
    println!("{}", weather::to_fahrenheit(100.0));   // 212
    println!("{}", weather::to_celsius(212.0));      // 100
    println!("{}", formatting::money(4.5));          // $4.50
}
```

1. 新写一个 `pub mod api { … }`，里面只放 `use` 行，一个函数都不写。
2. 用一行 `pub use` 把 `weather` 里公开的东西全部再导出（提示：通配符 `*`）。
3. 再用一行 `pub use` 只把 `formatting` 的 `money` 再导出，改名叫 `price`。
4. 把 `formatting` 整个搬进 `api` 里面（它本来就不需要 `pub`）。确认 `main` 里写 `api::formatting::money(4.5)` 会被拒绝，报的是 E0603。
5. `main` 里只写 `api::…`，打印出来的内容还是 `212`、`100` 和 `$4.50`。

<details>
<summary>🔑 参考答案</summary>

```rust
mod weather {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }
    pub fn to_celsius(fahrenheit: f64) -> f64 {
        (fahrenheit - 32.0) * 5.0 / 9.0
    }
}

pub mod api {
    mod formatting {                              // 藏在 api 里面：外面只能通过 price 用它
        pub fn money(amount: f64) -> String {
            format!("${amount:.2}")
        }
    }

    pub use crate::weather::*;                    // weather 里公开的东西，全部再导出
    pub use self::formatting::money as price;     // 只再导出一个名字，改名叫 price
}

fn main() {
    println!("{}", api::to_fahrenheit(100.0));    // 212
    println!("{}", api::to_celsius(212.0));       // 100
    println!("{}", api::price(4.5));              // $4.50
}
```

**关键要点**：`pub mod` 加 `pub use` 给使用者留出一扇门。门后面的模块随便挪动、改组，使用者写的 `api::…` 一个字都不用改。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把平铺的代码整理成三层模块</strong>（点击展开）</summary>

**挑战**：下面的程序把游戏名、一个装饰文字的函数和给玩家作介绍的函数都堆在根部，分不清谁是谁的。把它们整理成三层：根部、`game`、`game` 里面的 `player`。打印出来的内容不能变。

```rust
// Rust —— 起点：所有东西都在根部，分不清谁是谁的
const TITLE: &str = "Maze Runner";

fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

fn intro(name: &str) -> String {
    format!("{}: {name} (100 HP) {}", TITLE, decorate("ready"))
}

fn main() {
    println!("{}", intro("Ada"));    // Maze Runner: Ada (100 HP) <<ready>>
}
```

1. `TITLE` 留在根部，保持私有。新建模块 `game`，把 `decorate` 搬进去，也保持私有。
2. 在 `game` 里再建一个子模块 `player`，把 `intro` 搬进去，写成 `pub fn`。
3. 把 `intro` 里写死的 `100` 换成一个常量：在 `player` 里定义 `const MAX_HEALTH: u32 = 100;`，用 `self::MAX_HEALTH` 读它。
4. `intro` 里的 `TITLE` 改用 `crate::TITLE` 取，`decorate` 改用 `super::decorate` 调用。
5. `player` 写成 `pub mod`，`main` 才进得去：`main` 在 `game` 外面，而私有的东西只在它所在的模块和它里面的模块看得见。`game` 不用写 `pub`：它和 `main` 都在根部。`main` 调用 `game::player::intro("Ada")`。
6. 选做：把内联模块搬进文件。`game` 放进 `src/game.rs`，`player` 放进 `src/game/player.rs`，`main.rs` 里只留 `const TITLE`、`mod game;` 和 `fn main`。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 根部、game、game::player 三层
const TITLE: &str = "Maze Runner";              // 留在根部，保持私有

mod game {                                      // game 和 main 都在根部：不用写 pub，main 也进得来
    fn decorate(text: &str) -> String {         // game 的私有辅助函数
        format!("<<{text}>>")
    }

    pub mod player {                            // 这个 pub 不能省：main 在 game 外面
        const MAX_HEALTH: u32 = 100;            // player 自己的私有常量

        pub fn intro(name: &str) -> String {
            format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
        }
    }
}

fn main() {
    println!("{}", game::player::intro("Ada"));    // Maze Runner: Ada (100 HP) <<ready>>
}
```

第 6 步（选做）的答案是三个文件，所以放在 `rust,ignore` 代码块里，没有经过编译。放好以后运行 `cargo run`，输出和上面一样：

```rust,ignore
// src/main.rs
const TITLE: &str = "Maze Runner";

mod game;                     // 文件 src/game.rs

fn main() {
    println!("{}", game::player::intro("Ada"));
}

// src/game.rs —— 没有 `mod game { … }` 这层外壳，直接写 game 里面的东西
fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

pub mod player;               // 文件 src/game/player.rs（不是 src/player.rs）

// src/game/player.rs —— player 里面的东西；里面的路径一个都不用改
const MAX_HEALTH: u32 = 100;

pub fn intro(name: &str) -> String {
    format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
}
```

**关键要点**：一段代码从内联模块搬进文件，只是换了住处：路径（`crate::`、`super::`、`self::`）和可见性都不变，要改的只有 `main.rs` 里多出来的一句 `mod game;`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：给模块写文档，并用 pub(crate) 共用辅助函数</strong>（点击展开）</summary>

**挑战**：下面的 `temperature` 模块一句说明都没有，它的辅助函数 `freezing_point` 别的模块也用不了。给它补上文档，再让同一个 crate 里的 `report` 模块能调用这个辅助函数。

```rust
// Rust —— 起点：没有文档；辅助函数是私有的，别的模块用不了
mod temperature {
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }

    pub fn is_freezing(celsius: f64) -> bool {
        celsius <= freezing_point()
    }

    fn freezing_point() -> f64 {     // 水结冰的温度，单位是摄氏度
        0.0
    }
}

fn main() {
    println!("{}", temperature::to_fahrenheit(100.0));    // 212
    println!("{}", temperature::is_freezing(-3.5));       // true
}
```

1. 在 `mod temperature {` 的下一行，用 `//!` 给整个模块写一句说明。
2. 给 `to_fahrenheit` 写一段 `///` 文档注释：一句话说明它做什么，后面空一行，再放一个示例块。示例块用三个反引号围起来，第一行的三个反引号后面写上 `text`，它就只是说明文字（不写 `text` 的话，在一个库 crate 里它会被 `cargo test` 当成测试来运行，第 16.2 章会讲）。给另外两个函数也各写一句 `///`。
3. 把 `freezing_point` 改成 `pub(crate)` 的：在 `fn` 前面写上 `pub(crate)`。
4. 新写一个模块 `report`，用 `use crate::temperature::freezing_point;` 拿到这个辅助函数，再提供一个公开函数 `line() -> String`，返回 `水在 0 °C 结冰` 这样的一行字。
5. `main` 多打印一样东西：`report::line()`。
6. 运行 `cargo doc --open`，在网页里找到 `temperature`，看看你写的说明和示例。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 带文档注释的模块；辅助函数用 pub(crate) 共用
mod temperature {
    // 下面这一行是 `//!`：给它所在的整个模块写说明
    //! 温度换算：摄氏度和华氏度之间的换算。

    // 下面几行是 `///`：给紧挨着它的那个函数写说明，还可以带一个示例块
    /// 把摄氏度换算成华氏度。
    ///
    /// ```text
    /// to_fahrenheit(100.0)  →  212
    /// ```
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 9.0 / 5.0 + 32.0
    }

    /// 判断这个摄氏温度是不是不高于冰点。
    pub fn is_freezing(celsius: f64) -> bool {
        celsius <= freezing_point()
    }

    /// 水结冰的温度，单位是摄氏度。
    pub(crate) fn freezing_point() -> f64 {
        0.0
    }
}

mod report {
    use crate::temperature::freezing_point;      // pub(crate)：同一个 crate 里的模块可以调用

    pub fn line() -> String {
        format!("水在 {} °C 结冰", freezing_point())
    }
}

fn main() {
    println!("{}", temperature::to_fahrenheit(100.0));    // 212
    println!("{}", temperature::is_freezing(-3.5));       // true
    println!("{}", report::line());                       // 水在 0 °C 结冰
}
```

**关键要点**：`///` 是给紧挨在它下面的那个东西写说明，`//!` 是给它所在的整个模块写说明。`pub(crate)` 让辅助函数在同一个 crate 里到处可用；出了这个 crate，别人仍然碰不到它。

</details>
</details>

***
