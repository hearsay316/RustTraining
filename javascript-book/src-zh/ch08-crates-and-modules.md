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

### 进阶：模块、`pub`、`use` 和路径，用大白话再说一遍

这一章讲到这儿，出现了四个词：模块、`pub`、`use`、路径。每一个都讲过了。放到一起，容易糊成一片。这一节用大白话，把它们一个一个再说一遍。用的还是本章开头那个比方，不换新的。

> **💡 生活比喻**
> 把一个 crate 想成一家公司。公司里分成一个个部门，每个部门占一间办公室。`math` 是数学部，`models` 是数据部。部门里的工具和材料，默认只给自己人用。哪样东西要让别的部门也能用，就在这个部门的门口挂一块牌子，写上“对外开放”。每样东西都有一个地址，一层一层写出来，比如“商店部里面的价目部里面的 `receipt`”。地址太长，每次都说全称很麻烦。部门可以在自己桌上贴一张便条，写着：本部门说的 `add`，就是数学部的 `add`。
>
> 对应到程序里：公司是一个 crate。部门是模块，用 `mod` 建。门口的牌子是 `pub`。桌上的便条是 `use`。一样东西的地址是路径，用 `::` 一层一层写出来。

先认识几个词。这一节和后面的几节都要用：

> **📖 名词解释**（这一节的词）
> - **根部**：一个 crate 的最顶层，也就是 `main.rs` 最外面那一层。`main` 函数就在那里。前面“路径”那一节说过。
> - **嵌套**：部门里面再套部门，一层套一层。前面说过，这叫嵌套。
> - **私有和公开**：一样东西只有自己部门能用，叫私有。部门外面也能用，叫公开。
> - **`::`**：读作“里面的”。`math::add` 读作“`math` 里面的 `add`”。第 2 章讲过。
> - **地址**：就是路径。第 2 章说过，文件在电脑里有一个路径，比如 `target\debug\hello.exe`。这一章的路径说的不是文件在哪儿。它是一样东西在公司里的位置。两个都叫路径，因为都是一层一层写出来的地址。

**第一件事：`mod` 是建一个部门。**

`mod math { … }` 是建一个叫 `math` 的部门。花括号里的东西，都是这个部门的。前面“不写 `pub` 就只有自己人能用”那一节的例子里，`math` 部门有一个常量、两个函数。

部门还能套部门。前面“路径”那一节的例子里，`shop` 部门里面还有一个 `prices` 部门。`shop` 是大部门，`prices` 是它里面的小部门。

部门里的东西，默认只有自己人能用。这就是私有。自己人是谁？这个部门里的代码，还有它里面的小部门。外面的部门想用，得等第二件事。

**第二件事：`pub` 是在门口挂牌子。**

挂牌子，就是在一样东西的前面写 `pub`。意思是：它对外开放，部门外面也能用。`pub fn add` 是在 `add` 前面写了 `pub`。没写的，就是私有的。

`pub` 也能写在模块前面。`pub mod prices` 是在 `prices` 这个部门的前面写了 `pub`。写了，外面的部门才进得去。没写的部门，只有在它上面那个大部门里面的代码进得去。

**第三件事：路径是地址。**

要找一样东西，得说出它在哪。这个“在哪”就是路径。路径一层一层写，中间用 `::` 隔开。`math::add` 是“`math` 里面的 `add`”。`shop::prices::receipt` 是“`shop` 里面的 `prices` 里面的 `receipt`”。

地址从哪里开始写？有三种写法。还是拿这家公司打比方，想象给人指路。例子都用前面“路径”那一节见过的名字：

- `crate::` 是“从公司大门口写起”。`crate::STORE` 是“大门口进来，在最顶层找 `STORE`”。这句话写在哪个部门都行，指的都是同一个地方。
- `super::` 是“回上一层”。那个例子在 `prices` 里写了 `super::wrap`。意思是：从我这层回上一层，到 `shop`，找 `wrap`。得先知道说话的人站在哪一层。
- `self::` 是“本部门”。那个例子在根部写了一行 `use self::shop::prices;`。`self` 指这一行所在的部门，根部。写在别的部门，`self` 就是别的部门。

光看这几句还是抽象，看一段代码。情景：学校要开一张成绩单。JavaScript 这边，项目最外面那一层放着 `school.js`，里面是校名。它里面的 `science` 文件夹放着两个文件。`wrap.js` 里的小工具把文字包上方括号。`exams.js` 负责开成绩单。`science` 是“科学”，`exams` 是“考试”。先看 `exams.js` 怎么找到另外两个文件：

```js
// JavaScript —— science/exams.js：../ 回上一层文件夹，./ 留在本文件夹
import { SCHOOL } from "../school.js";    // 上一层文件夹里的 school.js
import { wrap } from "./wrap.js";         // 同一个文件夹里的 wrap.js

export function report(student, score) {
  return SCHOOL + " " + wrap(student) + " " + (score + 5);
}

// main.js：它就在项目的最外面一层
import * as exams from "./science/exams.js";
console.log(exams.report("Ada", 86.5));   // Sunrise Middle School [Ada] 91.5
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行从 `../school.js` 拿进校名 `SCHOOL`。`../` 的意思是“回上一层文件夹”。`exams.js` 在 `science` 文件夹里。回上一层就是项目最外面那一层，`school.js` 在那里。
- 第 3 行从 `./wrap.js` 拿进 `wrap`。`./` 的意思是“留在本文件夹”。`wrap.js` 和 `exams.js` 并排，都在 `science` 文件夹里。
- 第 5 行到第 7 行定义并公开 `report`（开成绩单）。它把三样东西用空格连起来：校名、包好的学生名、加了 5 分的分数。`student` 是“学生”，`score` 是“分数”。
- 第 9 行到第 11 行属于另一个文件 `main.js`。第 9 行是注释。它就在项目最外面那一层。第 10 行往里走一层，把 `./science/exams.js` 整个拿进来，叫它 `exams`。这种写法前面“`use`：导入名字”那一节讲过。第 11 行调用 `exams.report`，打印出 `Sunrise Middle School [Ada] 91.5`。校名里，`Sunrise` 是“日出”，`Middle School` 是“中学”。`Ada` 是学生名。
- `school.js` 和 `wrap.js` 这两个文件很小，不单独列出来了。`school.js` 只放着校名。`wrap.js` 只放着 `wrap` 这一个函数。

Rust 这边没有文件夹，换成模块，一样一样对应。项目最外面那一层，对应根部。`science` 文件夹，对应 `science` 模块。文件夹里的两个文件，对应这个模块里的两个函数：

```rust
// Rust —— 同一件事用模块来做：super::、self::、crate::
const SCHOOL: &str = "Sunrise Middle School";       // 在根部，像 school.js
mod science {                                        // 像 science 文件夹
    fn wrap(text: &str) -> String { format!("[{text}]") }
    pub fn report(student: &str, score: f64) -> String {
        format!("{} {} {}", super::SCHOOL, self::wrap(student), score + 5.0)
    }
}
fn main() {
    println!("{}", crate::science::report("Ada", 86.5));   // Sunrise Middle School [Ada] 91.5
}
```

上面这段 Rust 代码做的事，逐行看。行号的数法一样，第一行注释算第 1 行。

- 第 2 行定义校名 `SCHOOL`。它写在 `main.rs` 的最外面一层，所以它在根部。它没有 `pub`，是私有的。私有的东西，它所在的部门和里面所有部门都看得见。所以 `science` 照样能用它。
- 第 3 行到第 8 行建了一个 `science` 部门。它对应 `science` 文件夹。
- 第 4 行是 `science` 里的小函数 `wrap`，对应 `wrap.js`。它没有挂牌。
- 第 5 行到第 7 行是 `report`，对应 `exams.js` 里的 `report`。它挂了牌。第 6 行是它的内容，下面单独说。
- 第 9 行到第 11 行是 `main`。它在根部，对应 `main.js`。它从大门口写起，找到 `report`，调用它。
- 第 4 行和第 6 行末尾没有分号。交出值的函数，最后一行不加分号。那一行算出的值，就是函数交出去的东西，第 4 章讲过。`main` 什么都不交，所以第 10 行照常写分号。

现在逐行对照，三行对三行：

- JavaScript 的 `../school.js`，对第 6 行的 `super::SCHOOL`。都是回上一层去找。`exams.js` 回上一层，是项目最外面那一层。`report` 回上一层，是根部。校名就在那里。
- JavaScript 的 `./wrap.js`，对第 6 行的 `self::wrap(student)`。都是留在本层找。`wrap.js` 和 `exams.js` 并排。`wrap` 和 `report` 在同一个部门里。
- `main.js` 写的 `./science/exams.js`，对第 10 行的 `crate::science::report`。`main.js` 站在项目最外面。它写的地址，就是“从最外面数起”的地址。`crate::` 的意思正是这个：站在根部时会写的地址。区别在于，JavaScript 里只有真的站在最外面的 `main.js` 能这么写。别的文件想找 `report`，得自己数要回几层。Rust 里不管站在哪个部门，写 `crate::science::report` 都行。

把这段程序的模块画成一张图，叫模块树。一层套一层的部门，谁在谁里面，看图就知道。图里的 `├──` 和 `└──` 只是画线用的记号，表示“这一层里有什么”：

```text
crate（根部）                     ← crate:: 从这里往下写
├── SCHOOL                       ← 从 science 往上看一层：super::SCHOOL
├── science                      ← report 写在它里面
│   ├── wrap()                   ← science 自己的，没有挂牌：self::wrap
│   └── report()                 ← 挂牌了，外面能调用
└── main()                       ← main 在根部，它写 crate::science::report
```

对照一下。JavaScript 用 `../` 和 `./` 回上一层、留在本层。Rust 用 `super::` 和 `self::` 做同样的事。Rust 还多一种：`crate::` 从根部写起。这种写法 JavaScript 默认没有。它也有类似的办法，要在包的设置里另外配置，这本书不讲。

一段代码搬了家，它写的地址怎么办？JavaScript 的地址都是从“现在这个文件”出发数的。文件一搬家，里面的地址就得重新数。Rust 这边，代码搬到了别的模块里，`crate::` 开头的地址不用改。`super::`、`self::` 开头的，要看它现在站在哪一层，可能要改。

想亲眼看这段程序，把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。屏幕上是 `Sunrise Middle School [Ada] 91.5`。

**第四件事：`use` 是在桌上贴便条。**

地址太长，每次都写全称很麻烦。`use` 给一个地址起个短名。`use crate::math::add;` 的意思是这样：在本部门的桌上贴一张便条。便条上写着“本部门说的 `add`，就是 `math` 部门的 `add`”。以后写 `add(2, 3)` 就行。

便条有三条规矩：

- 便条只贴在本部门。别的部门要用自己的便条。哪怕那个部门就在本部门里面，也得自己贴一张。前面“`use`：导入名字”那一节说过。
- 便条不开门。没挂牌的东西，贴了便条也用不了。`use crate::math::FACTOR;` 照样报错。那一节也说过。
- 便条上只有短名，没有东西。现实里，把地址抄到便条上，便条就多了一张纸。电脑里，`use` 什么都不复制。东西还在原来的部门，只是在这里多了一个短名。

`use` 这一行，程序跑起来的时候什么都不做。它只是让编译器记住这个短名。程序一开始跑，是从 `main` 的第一行开始的。

**最后说 crate：公司有两种。**

本章开头的名词表里说过：crate 是一整个程序，或者一个库。公司是 crate。公司有两种：

- 一种自己能运行。它带着一个 `main` 函数，编译出来的就是一个程序，比如 `hello.exe`。你的 `hello` 项目就是这种 crate。`cargo run` 跑的就是它。
- 一种自己不运行，是写给别的程序用的。这种叫库。第 5 章用过的 `std` 就是一个库。它是 Rust 自带的。你的程序去用它，它自己不运行。

不管哪一种，里面都一样：部门套部门，门口挂牌子，桌上贴便条。这两种 crate 的名字，后面“crate 和 npm 包”那一节会起。

这一节讲的是“是什么”。想亲眼看“找不到东西”是什么样子，这一章后面的“进阶：这一章常见的三个错误”带你读三个报错。每一个都和这一节的四件事对得上。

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

### 进阶：这一章常见的三个错误

模块这一部分，卡住人的几乎总是这三个报错。三个都编译不过。

看报错的办法第 2 章说过，只看三处：`error:` 那一行是结论；`-->` 那一行是地点；代码下面的箭头指出是哪个位置。这一章的报错还会多出以 `note:` 和 `help:` 开头的行。`note` 是“备注”，`help` 是“帮助”。它们是编译器补充的话，下面碰到时一句一句翻译。下面说的“报错第几行”，是从 `error:` 那一行开始数的。

下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次 `cargo run`。命令在 `hello` 文件夹里打。看完把它换下来，再换下一段。第一行中文注释可以不打。不打的话，报错里的行号各减 1。

**错误一：东西是私有的（E0603）。**

这一段的两个模块，是从前面“路径”那一节的例子简化来的。常量 `STORE` 和函数 `wrap` 都拿掉了，`receipt` 也少了一个参数。那一节里 `prices` 前面有 `pub`。这一段把它去掉了：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：receipt 挂了牌，它所在的 prices 没挂牌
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

`receipt` 是“开一张小票”，`item` 是“一件商品”，`bread` 是“面包”。编译器报的错比较长，只留最重要的几行：

```text
error[E0603]: module `prices` is private
  --> src/main.rs:11:26
   |
11 |     println!("{}", shop::prices::receipt("bread"));
   |                          ^^^^^^  ------- function `receipt` is not publicly re-exported
   |                          |
   |                          private module
note: the module `prices` is defined here
```

再往下的几行省略了。它们指着第 3 行的 `mod prices {`，说这个模块定义在那里。按三处来看：

- **结论**（报错第一行）：`module prices is private`，`prices` 这个模块是私有的。E0603 是这种错的编号。前面 `math::FACTOR` 报的也是它。
- **地点**（报错第二行）：`src/main.rs:11:26`，第 11 行、第 26 个字符。数的时候，空格也算。正是 `prices` 这个词。
- **箭头**：这次有两种记号。`^^^^^^` 指着 `prices`，旁边写着 `private module`（私有模块）。`-------` 指着 `receipt`，旁边那句 `not publicly re-exported` 先不用管。

- **为什么错**：`receipt` 挂了牌，可它所在的 `prices` 没挂牌。地址 `shop::prices::receipt` 要经过两站：`shop` 和 `prices`。`shop` 没挂牌，可是 `main` 和 `shop` 都在根部，是同一个部门。自己人进自己部门，不用挂牌。`prices` 在 `shop` 里面，对 `main` 来说是别的部门。它没挂牌，`main` 就进不去。门都进不去，里面的 `receipt` 挂没挂牌都没用了。
- **怎么改**：给 `prices` 也挂牌。把第 3 行改成 `pub mod prices {`。

规律是一句话：一条地址上经过的部门，要让写这条地址的地方进得去。是自己的部门，不用写 `pub`。是别的部门，前面就要写 `pub`。改好以后是这样：

```rust
// Rust —— ✅ 模块和函数都挂牌，地址上每一站都进得去
mod shop {
    pub mod prices {                      // 补上 pub
        pub fn receipt(item: &str) -> String {
            format!("{item}: 5.40")
        }
    }
}

fn main() {
    println!("{}", shop::prices::receipt("bread"));   // bread: 5.40
}
```

上面这段 Rust 代码做的事：`shop` 部门里的 `prices` 部门挂了牌，它里面的 `receipt` 也挂着牌。`receipt` 把商品名和价格连成一句话。`main` 写全称调用它，打印出 `bread: 5.40`。下一个错误从这段改出来。

**错误二：地址的第一段找不到（E0433）。**

地址太长，想用短名，可是便条忘了贴。这一段从刚才改好的那段改来：`main` 里写的是短名 `prices::receipt`，上面却没有 `use`：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：main 写了 prices::receipt，却没有 use
mod shop {
    pub mod prices {
        pub fn receipt(item: &str) -> String { format!("{item}: 5.40") }
    }
}

fn main() {
    println!("{}", prices::receipt("bread"));
}
```

编译器报的错，只留重要的几行。中间省略了两行：

```text
error[E0433]: cannot find module or crate `prices` in this scope
 --> src/main.rs:9:20
  |
9 |     println!("{}", prices::receipt("bread"));
  |                    ^^^^^^ use of unresolved module or unlinked crate `prices`
help: consider importing this module
  |
2 + use crate::shop::prices;
```

省略的两行里，有一句编译器的猜测：你是不是想用一个叫 `prices` 的 crate。不是，不用管它。按三处来看：

- **结论**（报错第一行）：`cannot find module or crate`，找不到这个模块或者 crate。找不到的名字是 `prices`。E0433 是这种错的编号。
- **地点**（报错第二行）：`src/main.rs:9:20`，第 9 行、第 20 个字符。正是 `prices` 这个词的开头。
- **箭头**：`^^^^^^` 指着 `prices`。后面那句 `unresolved module or unlinked crate` 的意思是“没找到的模块，或者没接上的 crate”。两个说法一个意思：编译器不认识 `prices` 这个名字。

报错里有一行以 `help:` 开头。它说“可以考虑把这个模块导入进来”。英文是 consider importing this module。它下面隔了一行，是 `2 + use crate::shop::prices;`。开头的 `2 +` 是说“在第 2 行加上这一句”。

- **为什么错**：`prices` 住在 `shop` 里面。`main` 在根部，手里没有叫 `prices` 的便条。编译器从根部找起，找不到一个叫 `prices` 的部门。根部的部门只有 `shop` 一个。
- **怎么改**：照 `help` 说的，在文件最上面加上 `use crate::shop::prices;`。`help` 说的第 2 行，就是第一行注释的下面。写在 `mod shop { … }` 的后面也行，两种位置效果一样。再运行，打印出 `bread: 5.40`。

不贴便条也行。直接在 `main` 里写全称 `shop::prices::receipt("bread")`，就是错误一改好的那段。两种写法找到的是同一样东西。地址的第一段写错，报的也是 E0433。比如把 `prices::receipt` 写成了 `price::receipt`，少了一个 `s`。编译器同样说找不到，名字换成 `price`。

**错误三：两张便条上写了同一个名字（E0659）。**

先认识一个新写法。`use crate::math::*;` 最后的 `*` 读作“全部”。这行便条的意思是：`math` 部门里挂了牌的东西，每一样都在便条上有一个短名。它省事，可是容易撞名。这一段里，两个部门都有一个叫 `add` 的函数。两张便条都写了“全部”：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：两张便条上都有 add
mod math { pub fn add(a: i32, b: i32) -> i32 { a + b } }        // 两个数相加
mod cart { pub fn add(count: i32) -> i32 { count + 1 } }         // 购物车里多放一件，返回新的件数

use crate::math::*;          // 便条：math 里公开的东西，全都有短名
use crate::cart::*;          // 便条：cart 里公开的东西，也全都有短名

fn main() {
    println!("{}", add(2, 3));                        // 哪个 add？
}
```

`math` 是“数学”，`cart` 是“购物车”，`count` 是“件数”。两个模块各写在一行里，是为了省地方。花括号里的写法和前面见过的模块一样。编译器报的错，只留前几行：

```text
error[E0659]: `add` is ambiguous
 --> src/main.rs:9:20
  |
9 |     println!("{}", add(2, 3));
  |                    ^^^ ambiguous name
note: `add` could refer to the function imported here
 --> src/main.rs:5:5
5 | use crate::math::*;
```

后面的行省略了。它们说的是这个 `add` 的另一个来历：它也可能是第 6 行的 `use crate::cart::*;` 带进来的。屏幕上还会多一段以 `warning:` 开头的提醒，说 `cart` 那张便条没用上。先不用管它。按三处来看：

- **结论**（报错第一行）：`add is ambiguous`。`ambiguous` 是“有歧义，说不清是哪个”。编译器不知道你指的是哪个 `add`。E0659 是这种错的编号。
- **地点**（报错第二行）：`src/main.rs:9:20`，第 9 行、第 20 个字符。正是 `add` 这个词。
- **箭头**：`^^^` 指着 `add`，旁边写着 `ambiguous name`（说不清的名字）。

报错里有一行以 `note:` 开头。它说“可能是指在这里导入的那个函数”。英文是 could refer to the function imported here。它下面的两行指着第 5 行的便条。

- **为什么错**：两张便条上都写着 `add`。一张说 `add` 是 `math` 的，另一张说 `add` 是 `cart` 的。编译器不替你挑。
- **怎么改**：便条别写“全部”，只写要用的那几个名字。撞名的那一个，用 `as` 改个名字。`as` 前面“`use`：导入名字”那一节讲过。

改好以后：

```rust
// Rust —— ✅ 便条只写要用的名字；撞名的那个改个名字
mod math { pub fn add(a: i32, b: i32) -> i32 { a + b } }        // 两个数相加
mod cart { pub fn add(count: i32) -> i32 { count + 1 } }         // 购物车里多放一件，返回新的件数

use crate::math::add;                    // 便条：add 指 math 里的
use crate::cart::add as add_to_cart;     // 便条：add_to_cart 指 cart 里的 add

fn main() {
    println!("{} {}", add(2, 3), add_to_cart(4));     // 5 5
}
```

上面这段 Rust 代码做的事：第 5 行的便条写明 `add` 是 `math` 里的。第 6 行的便条给 `cart` 里的 `add` 起了个新名字 `add_to_cart`（加进购物车）。第 9 行打印 `5 5`。第一个 5 是 2 加 3，第二个 5 是 4 件再加 1 件。

三个都对得上前面“进阶：模块、`pub`、`use` 和路径”那一节：错误一是 `pub` 的事，门没挂牌。错误二是 `use` 和路径的事，便条没贴。错误三也是 `use` 的事，便条上的名字撞了。三个都试完，把 `src/main.rs` 换回原来那段 `Hello, world!`。

### 进阶（选读）：写了 `mod math;`，却找不到文件

读不懂可以先跳过。

前面“把模块搬进它自己的文件”那一节说过：`mod math;` 没有花括号。模块的内容放到 `src/math.rs` 里去。要是光写了 `mod math;`，文件却没建，编译器会报错。这一节带你读这个报错：

```rust,ignore
// Rust —— ❌ src/main.rs：声明了模块 math，可是 src/math.rs 不存在
mod math;

fn main() {
    println!("{}", math::add(2, 3));
}
```

想亲眼看，把这段换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行一次 `cargo run`。你的 `hello` 里没有 `src/math.rs`，所以会看到：

```text
error[E0583]: file not found for module `math`
 --> src/main.rs:2:1
  |
2 | mod math;
  | ^^^^^^^^^
  |
  = help: to create the module `math`, create file "src\math.rs" or "src\math\mod.rs"
```

`file not found` 是“找不到文件”。E0583 是这种错的编号，前面的三个错误里没有它。这次最有用的是 `= help:` 那一行。翻译过来是：要建模块 `math`，请建文件 `src\math.rs`，或者 `src\math\mod.rs`。编译器直接说出了文件该放在哪，照着建就行。

`help` 里的路径用的是反斜杠 `\`。Windows 的路径就是这样分的。macOS 和 Linux 是另外两种操作系统，它们的路径用斜杠 `/`。两种写法是同一个意思，第 2 章讲过。书里的文字统一写 `/`，只有照抄屏幕上的报错时才保留 `\`。

还有两件相关的事：

- 文件建了，位置不对，报的也是 E0583。比如 `src/shop.rs` 里写了 `mod prices;`，文件却放在 `src/prices.rs`。`= help:` 那一行会写着正确的位置：`src/shop/prices.rs`。
- 反过来，文件建好了，却忘了写 `mod math;`。这个文件根本不会被编译，你改它，程序没有任何变化。要是别处用到了 `math::add`，报的是错误二的 E0433。这时 `help:` 里会直接叫你写上 `mod math`。这个提示只在文件已经存在、只是忘了写 `mod` 的时候才出现。

还有一种情况，文件明明“建了”，却还是报 E0583。这时文件名其实是 `math.rs.txt`。Windows 默认藏着后面的 `.txt`。这时在文件资源管理器顶上点“查看”，选“显示”，勾上“文件扩展名”。真名露出来以后，把 `.txt` 去掉。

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

### 进阶（选读）：再导出：让外面的人只认识前台

读不懂可以先跳过。

前面“crate 和 npm 包”那一节的 `src/lib.rs` 里，有一句 `pub use crate::math::add;`。那一节说它是一次再导出。这一节把再导出讲清楚。还是那家公司的比方。这一回看大门口的前台。

> **💡 生活比喻**
> 一家公司，来访者只认识前台。要办“加法”，跟前台说一声，前台转给数学部。要“包装”，前台转给包装部。包装部在几楼、叫什么名字，来访者不用知道。哪天公司改组，包装部并进了别的部门，来访者要说的那几句话一个字不用变。变的只是前台门口贴的便条。
>
> 对应到程序里：来访者是 `main`；前台是 `api` 模块；数学部是 `math` 模块；包装部是 `text` 模块；前台门口的便条是 `pub use`。

`api` 是“对外的接口”的英文缩写，这里只是一个模块的名字。`text` 是“文字”。包装部做的事很简单：给文字加上方括号。

`use` 是在桌上贴便条，前面说过。`pub use` 是便条前面多了一个 `pub`：这张便条挂在门口。外面的人路过门口，也能照着便条找到东西。所以叫再导出。东西不是前台做的。前台只是在自己的门口，把别人的东西再公开一次。

先看 JavaScript 怎么做。`index.js` 是入口文件，自己一行功能都不写：

```js
// JavaScript —— index.js：自己不写功能，只把别处的东西再公开一次
export * from "./math.js";                    // math.js 里公开的东西，全部原样再公开
export { wrap as bracket } from "./text.js";  // 只再公开 wrap 一个，顺便改名叫 bracket

// main.js：使用者只认识 index.js
import { add, bracket } from "./index.js";
console.log(add(2, 3), bracket("bread"));     // 5 [bread]
```

上面这段 JavaScript 代码做的事，逐行看。行号把第一行注释算进去。

- 第 2 行把 `math.js` 里公开的东西，在 `index.js` 里原样再公开一次。`*` 读作“全部”。
- 第 3 行只挑了 `text.js` 的 `wrap` 一个，并且改名叫 `bracket` 再公开。`bracket` 是“方括号”。
- 第 6 行和第 7 行属于另一个文件 `main.js`。它只从 `./index.js` 拿东西。它不认识 `math.js` 和 `text.js`，却用上了两个函数。打印出 `5 [bread]`。

`math.js` 里有一个 `add`，把两个数相加。`text.js` 里有一个 `wrap`，把文字用方括号包起来。Rust 这边，前台是一个模块：

```rust
// Rust —— `pub use`：在自己的位置上，把别处的东西再公开一次
mod math {
    pub fn add(a: i32, b: i32) -> i32 { a + b }
}
pub mod api {
    mod text {                                   // 藏在 api 里面，没有 pub：外面看不见它
        pub fn wrap(text: &str) -> String { format!("[{text}]") }
    }
    pub use crate::math::*;                      // math 里公开的东西，全部再导出
    pub use self::text::wrap as bracket;         // 只再导出 wrap，改名叫 bracket
}
fn main() { println!("{} {}", api::add(2, 3), api::bracket("bread")); }   // 5 [bread]
```

上面这段 Rust 代码做的事，逐行看。行号的数法一样，第一行注释算第 1 行。

- 第 2 行到第 4 行是数学部 `math`。里面只有一个挂了牌的 `add`。第 5 行到第 11 行是前台 `api`，前面写了 `pub`，挂着牌。
- 第 6 行到第 8 行是包装部 `text`。它藏在 `api` 里面，没有挂牌。所以 `api` 外面的人看不见它。
- 第 9 行是前台门口的第一张便条，`pub use crate::math::*;`。`math` 里挂了牌的东西，全部在 `api` 的门口再公开一次。`*` 读作“全部”，前面错误三里讲过。
- 第 10 行是第二张便条，`pub use self::text::wrap as bracket;`。只转接 `text` 的 `wrap`，并且在门口改名叫 `bracket`。`self::` 是“本部门”，这里就是 `api`。
- 第 12 行是 `main`。它只写前台的名字：`api::add`、`api::bracket`。打印出 `5 [bread]`。

想亲眼看，把上面这段换进 `hello` 项目的 `src/main.rs`，在 `hello` 文件夹里运行一次 `cargo run`。屏幕上是 `5 [bread]`。

说实话，这个例子里 `main` 和 `math` 都在根部，是同一个部门。`main` 直接写 `math::add(2, 3)` 也能编译。这里只让它写 `api::…`，是为了练习把要公开的东西收拢到一处。真要直接写，也行。

想绕过前台，直接去找包装部？把第 12 行换成 `println!("{}", api::text::wrap("bread"));`，编译不过。`text` 没挂牌，报的是错误一那个 E0603，说 `text` 模块是私有的。前台让你只用 `bracket` 这个名字，你就只能用这个名字。

再导出有几条规矩。先说 JavaScript 和 Rust 都一样的两条：

- 只能再导出挂牌的东西。没挂牌的，便条上写不出它的短名。前面说“便条不开门”，就是这个意思。
- 名字撞了，那个名字就谁也用不了。两张写着“全部”的便条都带来一个 `add` 时，和错误三一样，报 E0659。

Rust 还有一条自己的：

- `pub use` 里的 `pub` 不能漏。漏了，它就只是一张普通便条，贴在自己桌上。外面的人写 `api::add`，报的是 E0603。

有了前台，`text` 放在 `api` 里面的哪里、叫什么，外面的人都不用管。哪天 `text` 改组了，只改前台门口那两张便条。`main` 一个字不用动。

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

### 进阶：例子里写的 `2021`，和你项目里的 `2024`

前面 `app` 这个包的 `Cargo.toml` 里，写着 `edition = "2021"`。`edition` 是版次，前面解释过：Rust 每隔几年更新的一套语言规则。这个例子用 `2021` 照样能运行。你自己用 `cargo new` 新建项目时，Cargo 替你填的是当前的版次，`2024`。打开 `hello` 项目的 `Cargo.toml`，多半能看到这一行。照着例子自己建 `app` 和 `utils` 时，里面是 `2024` 也不用改回 `2021`。根目录那份 `Cargo.toml` 照书里抄就行。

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
<summary><strong>🏋️ 练习：把代码分进三层部门</strong>（点击展开）</summary>

**挑战**：一个游戏要给玩家作介绍。它需要三样东西：一个游戏名、一个装饰文字的函数、一个作介绍的函数。把它们分到三层去：根部、`game`、`game` 里面的 `player`。骨架已经摆好了三层的样子，留了三处空位。填完以后，程序要打印出一句介绍。

1. 先看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，第 2 章讲过。如果提示符的最后是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new maze` 创建项目，再 `cd maze` 进入它。下面的命令都在这个窗口里运行。
2. 让编辑器也打开新项目。编辑器这时还停在 `hello` 上。用 VS Code：点最上面菜单里的“文件”，选“打开文件夹”。找到刚建的 `maze` 文件夹，点“选择文件夹”。左边文件列表里出现 `src` 和 `Cargo.toml`，就对了。用别的编辑器：找“打开文件夹”这一项，打开 `maze` 文件夹。不知道 `maze` 在哪：它建在你运行 `cargo new maze` 的那个文件夹里。
3. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
4. 把 `maze` 项目的 `src/main.rs` 整个换成下面的骨架。中文注释可以不打。把三处 `/*  */` 换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位：整个删掉，把代码写在那里。刚贴进去时，编辑器会在好几行上画红线。用记事本的话，要运行 `cargo run` 才会报错。这都是正常的，空位填上就好了。骨架把 `main` 写在了最下面，还写成了一行。`fn main() { println!(…); }` 是把三行并成一行，意思不变。

```rust,ignore
const TITLE: &str = "Maze Runner";                 // 游戏名，留在根部
/*  */                                             // (1) 建一个模块 game
    fn decorate(text: &str) -> String { format!("<<{text}>>") }
    /*  */                                         // (2) 在 game 里面再建一个模块 player
        const MAX_HEALTH: u32 = 100;               // 最大血量
        pub fn intro(name: &str) -> String {
            /*  */                                 // (3) 一句 format!，后面跟三个地址
        }
    }
}
fn main() { println!("{}", game::player::intro("Ada")); }   // Maze Runner: Ada (100 HP) <<ready>>
```

5. 先认识几个名字。`maze` 是“迷宫”，`game` 是“游戏”，`TITLE` 是游戏名，`Maze Runner` 是“迷宫奔跑者”。`decorate` 是“装饰”，它把一段文字用 `<<` 和 `>>` 包起来。`intro` 是“介绍”，`player` 是“玩家”，`Ada` 是玩家名。`MAX_HEALTH` 是“最大血量”，`HP` 是游戏里“血量”的缩写。`ready` 是“准备好了”。
6. 提示，分三处：
   - **(1)** 给代码。写 `mod game {`。它的 `}` 是骨架倒数第 2 行那一个，前面没有缩进的那一个。
   - **(2)** 想一想再写。`main` 在 `game` 的外面，它要到 `player` 里找 `intro`。前面错误一里，`prices` 前面少了什么，`main` 就进不去？把那个词写在这一行的 `mod player {` 前面，中间空一格。
   - **(3)** 给代码。先写 `format!("{}: {name} ({} HP) {}", …)`，引号里那部分照着抄。引号后面跟着三个地址：`crate::TITLE`、`self::MAX_HEALTH`、`super::decorate("ready")`。它们的顺序不能换。前面三个 `{}` 是按先后顺序，一个对一个地取后面的值。`{name}` 不用跟值。花括号里直接写了名字，编译器自己去找叫 `name` 的参数。这一行末尾不加分号。它算出的那句话要交给外面，这是第 4 章“代码能算出一个值”的写法。三个地址为什么这么写：`TITLE` 在根部，所以从大门口写起。`MAX_HEALTH` 和 `intro` 都在 `player` 里，所以写“本部门”。`decorate` 在上一层 `game` 里，所以回上一层。
7. 运行 `cargo run`。应该打印 `Maze Runner: Ada (100 HP) <<ready>>`。
8. 做错了会看到什么。(2) 少了该写的东西，报的是错误一的 E0603。它说 `player` 模块是私有的。(3) 的地址写错了，报错的编号本章没讲过。看它的 `error:` 那一行，意思是“在哪个模块里找不到哪个名字”。
9. 再想一想：(3) 里的 `crate::TITLE` 改成 `super::TITLE`，行不行？先猜，再试。

<details>
<summary>🔑 参考答案</summary>

```rust
// Rust —— 根部、game、game::player 三层
const TITLE: &str = "Maze Runner";                 // 游戏名，留在根部
mod game {                                         // game 和 main 都在根部
    fn decorate(text: &str) -> String { format!("<<{text}>>") }
    pub mod player {                               // main 在 game 外面，所以要挂牌
        const MAX_HEALTH: u32 = 100;               // 最大血量
        pub fn intro(name: &str) -> String {
            format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
        }
    }
}
fn main() { println!("{}", game::player::intro("Ada")); }   // Maze Runner: Ada (100 HP) <<ready>>
```

`game` 前面没有 `pub`，`player` 前面有。因为 `main` 在根部，和 `game` 是同一个部门。`player` 在 `game` 里面，对 `main` 来说是别的部门，所以要挂牌。`decorate` 和 `MAX_HEALTH` 不挂牌，是因为用它们的人都在自己部门里面。

再想一想：不行。`super::` 只回一层，回到 `game`。`TITLE` 在根部，还要再上一层。编译器报的错本章没讲过，意思是“上一层里找不到 `TITLE`”。

**关键要点**：`mod` 建部门，部门能套部门。地址有三种写法：`crate::` 从大门口写起，`super::` 回一层，`self::` 本部门。别的部门要进得来，模块前面就要有 `pub`。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：把两层部门搬进两个文件</strong>（点击展开）</summary>

**挑战**：上一题的程序全写在 `src/main.rs` 里。这一题把 `game` 搬进它自己的文件，再把 `player` 搬进 `game` 自己的文件。一共三个文件。打印出来的内容还是不能变。

文件放在哪，分两种情况。写在 `src/main.rs` 里的模块，文件是 `src/x.rs`。写在 `src/a.rs` 里的模块，文件是 `src/a/x.rs`。对到这一题：

- `main.rs` 里写 `mod game;`。`game` 的文件是 `src/game.rs`，和 `main.rs` 并排。
- `game.rs` 里写 `mod player;`。`player` 的文件是 `src/game/player.rs`。注意不是 `src/player.rs`。

1. 还是在 `maze` 项目里做。编辑器还开着 `maze` 的话，不用动。看终端的提示符，最后是 `maze` 就对了。不是的话，先输入 `cd maze`。终端关过重开，就不知道自己在哪了。这时用文件资源管理器打开 `maze` 文件夹，在地址栏输入 `powershell`，按回车。终端就开在 `maze` 里了。第 2 章讲过这个办法。
2. 新建文件 `src/game.rs`：
   - 用 VS Code：左边没有文件列表，先点左边栏最上面的“资源管理器”图标。右键 `src` 文件夹，选“新建文件”（New File）。打 `game.rs`，按回车。`src` 的下面多出一个空文件。
   - 用别的编辑器：找“新建文件”这一项。文件名写 `game.rs`，放进 `maze` 文件夹里面的 `src` 文件夹。
   - 建错了地方：在文件列表里把它拖回 `src` 文件夹。拖不动就删掉重建。
3. 新建文件夹 `src/game`，再在它里面新建文件 `player.rs`：
   - 用 VS Code：右键 `src` 文件夹，选“新建文件夹”（New Folder）。打 `game`，按回车。列表里多出一个空文件夹。再右键 `game` 文件夹，选“新建文件”。打 `player.rs`，按回车。
   - 用别的编辑器：找“新建文件夹”这一项，建 `game` 文件夹。再照上一步，在这个文件夹里新建 `player.rs`。
4. 把三个文件改成下面的样子。三个代码框，一个框是一个文件，框里第一行注释写着文件名。中文注释可以不打。把三处 `/*  */` 换成真正的代码。和上一题对照：上一题 `mod game {` 和它那个 `}` 之间的东西，整个搬进了 `game.rs`。`main.rs` 里只留下一句 `mod game;`，原来的右花括号换成了分号。`player` 也一样。

第一个文件，`src/main.rs`：

```rust,ignore
// src/main.rs —— 只留下游戏名、一句 mod game; 和 main
const TITLE: &str = "Maze Runner";

/*  */                              // (1) 声明模块 game：它的内容在文件 src/game.rs 里

fn main() {
    println!("{}", game::player::intro("Ada"));
}
```

第二个文件，`src/game.rs`：

```rust,ignore
// src/game.rs —— 只放 game 里面的东西，不再写 mod game { } 这层外壳
fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

/*  */                              // (2) 声明模块 player：它的内容在文件 src/game/player.rs 里
```

第三个文件，`src/game/player.rs`：

```rust,ignore
// src/game/player.rs —— 只放 player 里面的东西；里面的地址一个都不用改
const MAX_HEALTH: u32 = 100;

pub fn intro(name: &str) -> String {
    /*  */                          // (3) 和上一题的 (3) 一模一样
}
```

5. 提示，分三处：
   - **(1)** 给代码。写 `mod game;`。结尾是分号，没有花括号。内容不在 `main.rs` 里，在 `game.rs` 里。
   - **(2)** 想一想再写。上一题的 (2) 里，`player` 前面要有什么，`main` 才进得去。再对照这一题的 (1)：一个住在别的文件里的模块，声明时结尾要换成什么。
   - **(3)** 不给代码。上一题 (3) 的那一行，原样抄过来。搬进文件只是换了住处，地址一个都不用改。
6. 三个文件都保存。运行 `cargo run`。应该打印 `Maze Runner: Ada (100 HP) <<ready>>`。
7. 做错了会看到什么：
   - 报 E0583，`file not found for module`。说明文件没建，或者位置不对。看 `= help:` 那一行，编译器写着正确的位置。前面“进阶（选读）：写了 `mod math;`，却找不到文件”那一节讲过它。
   - 文件名其实是 `game.rs.txt`。Windows 默认藏着后面的 `.txt`。在文件资源管理器顶上点“查看”，选“显示”，勾上“文件扩展名”。真名就露出来了，把 `.txt` 去掉。
   - 改了 `game.rs`，程序一点变化都没有。检查 `main.rs` 里有没有 `mod game;`。没有这句，那个文件根本不会被编译。
8. 再想一想：把 `player.rs` 移到 `src` 文件夹里，和 `game.rs` 并排，行不行？试一试，看 `help:` 怎么说。

<details>
<summary>🔑 参考答案</summary>

三个文件如下。一个框是一个文件，框里第一行注释写着文件名：
```rust,ignore
// src/main.rs
const TITLE: &str = "Maze Runner";

mod game;                     // 内容在 src/game.rs

fn main() {
    println!("{}", game::player::intro("Ada"));
}
```

```rust,ignore
// src/game.rs —— 没有 mod game { } 这层外壳
fn decorate(text: &str) -> String {
    format!("<<{text}>>")
}

pub mod player;               // 内容在 src/game/player.rs；main 在外面，所以要挂牌
```

```rust,ignore
// src/game/player.rs —— 地址一个都不用改
const MAX_HEALTH: u32 = 100;

pub fn intro(name: &str) -> String {
    format!("{}: {name} ({} HP) {}", crate::TITLE, self::MAX_HEALTH, super::decorate("ready"))
}
```

再想一想：不行。编译器报 E0583，`= help:` 叫你把文件放到 `src\game\player.rs`。macOS 和 Linux 的屏幕上写成 `src/game/player.rs`。

**关键要点**：`mod x;` 是一句声明，内容在另一个文件里。写在 `src/main.rs` 里，文件是 `src/x.rs`。写在 `src/a.rs` 里，文件是 `src/a/x.rs`。搬进文件只是换了住处。地址和挂牌都不变。要改的只有两句声明：`mod game;` 和 `pub mod player;`。

</details>
</details>

***
