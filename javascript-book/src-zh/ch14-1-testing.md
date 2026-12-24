## 测试

> **你将学到什么：** 怎样用 `#[test]`、`assert!`、`assert_eq!` 写测试，用 `cargo test` 运行它们；把测试放进 `#[cfg(test)] mod tests` 或者 `tests/` 文件夹；按名字筛选要运行的测试；测试“会不会 panic”；用 trait 代替 mock。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **测试（test）**：一小段专门的代码。它不参与程序的正常工作，只负责检查另一段代码的行为对不对，比如“调用 `add(2, 3)`，结果是不是 5”。
> - **测试框架（test framework）、测试运行器（test runner）**：替你把所有测试跑一遍，再报告“哪些通过、哪些失败”的程序。JavaScript 里常用的测试框架叫 Jest 和 Vitest；Rust 的测试运行器内建在 Cargo 里（Cargo 是 Rust 的管家工具），用 `cargo test` 启动。
> - **断言（assertion）**：测试里的一句“我断定这件事成立”，比如“结果必须等于 5”。断言不成立，测试就失败。Rust 用 `assert!`、`assert_eq!` 这样的宏来写断言。
> - **属性（attribute）**：写在 `#[…]` 里、贴在某个函数或者模块上方的记号，用来说明“这个东西有什么特别之处”。`#[test]` 的意思是“这是一个测试函数”。
> - **宏（macro）**：会写代码的代码。名字后面带 `!` 的都是宏，比如 `assert_eq!`、`format!`、`println!`。
> - **模块（module）**：把一组代码归在一起、起个名字。一个文件就是一个模块，文件里还可以用 `mod 名字 { … }` 再开小模块。`mod tests` 就是放测试的小模块。
> - **`#[cfg(test)]`**：一个属性，意思是“只在编译测试的时候才带上这段代码”。
> - **`tests/`**：项目里的一个文件夹，放“从外面检查整个库”的测试，这种测试叫集成测试。
> - **panic（崩溃）**：Rust 程序发现自己出了 bug 时的反应：打印一句消息和出错的位置，然后停下来。第 9 章讲过。
> - **mock（替身）**：测试时用来顶替真实零件的假零件。比如测试“发通知”的函数时，用一个假的“发信员”代替真的网络发送。
> - **trait（能力清单）**：规定“会做哪些事”的清单。一个类型会做清单上的事，就叫实现了这个 trait。第 10 章讲过。

用 JavaScript 写程序的人，在 Jest 或者 Vitest 里熟悉了这样一个节奏：写一个测试，运行它，读一读失败信息，改代码，再运行。Rust 保留了这个节奏，只是换了工具：运行测试的程序内建在 Cargo 里，断言是宏，一个测试就是一个做了标记的函数。

先打个比方。

> **💡 生活比喻**
> 工厂里，零件出厂前要过一遍质检员的手。质检员拿着一张检查清单，每一条都写着“必须是……”：长度必须是 5 厘米，通电以后灯必须是亮的。有一条不满足，零件就退回去重做。清单一旦写好，每一批零件都照着它检查一遍，不用谁凭记忆去核对。
>
> 对应到程序里：零件是你写的函数，比如 `add`；清单上每一条“必须是……”是断言；整张清单是一个测试；照着清单逐条检查的质检员，是测试运行器，也就是 `cargo test`。

### 第一个测试

先看 JavaScript 的写法。下面用的是 Jest 的写法：`test`、`expect`、`describe` 这三个函数，Jest 会直接提供给测试文件，不用导入。

```js
// JavaScript —— Jest：`test` 登记一个测试（`it` 是同一个函数），`expect` 负责检查，`describe` 把测试分组
import { add } from "./math.js";

describe("add", () => {
  test("adds two numbers", () => {
    console.log("checking add");            // Jest 和 Vitest 都会把它打印出来
    expect(add(2, 3)).toBe(5);
  });

  test.each([[0, 0, 0], [10, 32, 42]])("adds %i and %i to %i", (a, b, sum) => {
    expect(add(a, b)).toBe(sum);
  });
});
```

上面这段 JavaScript 代码做的事：第一行 `import { add } from "./math.js";` 从同一个文件夹里的文件 `math.js` 拿来一个叫 `add` 的函数。它就是被检查的“零件”，作用是把两个数相加。`describe("add", () => { … })` 开了一个组，组名叫 `"add"`，花括号里的测试都算这一组；`() => { … }` 是箭头函数，在这里表示“这个组里要做的事”。组里的第一个测试 `test("adds two numbers", () => { … })` 登记了一个测试，名字取自第一个参数，也就是字符串 `"adds two numbers"`；它要做的事写在第二个参数（又是一个箭头函数）里：先打印一句 `checking add`，再用 `expect(add(2, 3)).toBe(5)` 断言“`add(2, 3)` 的结果必须是 5”。第二个测试 `test.each(…)` 是“一张表、多行数据”的写法：方括号里是一个数组，数组的每一项是一行数据，`[0, 0, 0]` 和 `[10, 32, 42]` 各表示“两个输入和一个答案”；名字里的三个 `%i` 是占位符，会被这一行的三个数依次填上；后面的箭头函数拿到 `(a, b, sum)` 三个值，断言 `add(a, b)` 必须等于 `sum`。表里有几行，就有几个测试。

Rust 不用另外安装测试框架。同样的两个测试，写在被测试的函数旁边：

```rust
// Rust —— #[test] 标记一个测试函数；断言是宏
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;                  // 上面文件里的所有东西这里都能用：这里就是 add

    #[test]
    fn adds_two_numbers() {
        println!("checking add");  // 这行输出默认被藏起来，除非运行时加上 -- --nocapture
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_many_pairs() {         // 对应 test.each：拿一张表循环一遍
        let cases = [(0, 0, 0), (10, 32, 42), (-5, 5, 0)];
        for (a, b, sum) in cases {
            assert_eq!(add(a, b), sum, "add({a}, {b}) should be {sum}");
        }
    }
}

fn main() {
    println!("{}", add(2, 3));     // 5（运行后打印的结果）
}
```

上面这段 Rust 代码做的事：`fn add(a: i32, b: i32) -> i32 { a + b }` 是被检查的函数，把两个整数相加并返回结果。`#[cfg(test)]` 下面的 `mod tests { … }` 是一个模块，里面有两个测试函数，每个上面都顶着 `#[test]`。`adds_two_numbers` 先打印一句 `checking add`，再用 `assert_eq!(add(2, 3), 5)` 断言“左边等于右边”。`adds_many_pairs` 对应 JavaScript 的 `test.each`：`cases` 是一张有三行的小表，`for (a, b, sum) in cases` 把每一行拆成三个数，再逐行断言。最后的 `fn main` 是程序真正的入口，它调用了一次 `add`，打印出 5。

和 JavaScript 那段比一比：测试的名字不再是字符串，而是函数名；断言是带 `!` 的宏；测试和被测试的函数住在同一个文件里，只是被归进了 `tests` 模块。

- `#[test]` 是一个**属性**：写在 `#[…]` 里、贴在下面那个函数上的记号。测试运行器会调用每一个带这个属性的函数；`main` 不会去调用它们。
- `assert_eq!(a, b)` 就是 `expect(a).toBe(b)`；`assert!(condition)` 检查一个布尔值（`bool`，只有 `true` 和 `false` 两种），相当于 `expect(condition).toBe(true)`。两个宏的最后都可以跟一句消息，写法和 `format!` 一样：`assert!(x > 0, "x must be positive, got {}", x)`。这句消息只在失败时才显示，所以在 `adds_many_pairs` 里，它能告诉你该去看表的哪一行。
- `mod tests { … }` 干的是 `describe` 的活：它把测试归进一个**模块**，测试的名字就不会和文件里其他名字混在一起。报告里，一个测试显示为 `tests::adds_two_numbers`。

### 运行测试

`npm test` 运行的是 `package.json` 里名叫 `test` 的脚本（`package.json` 是 npm 项目的配置文件，里面可以存一些现成的命令，叫脚本），这个脚本会启动 Jest——或者 Vitest。Vitest 也有同样的 `test`、`expect` 和 `describe`，只是要从 `"vitest"` 这个包把它们导入进来。Cargo 不需要脚本。

```bash
$ npm test
$ cargo test
```

cargo 先打印几行构建信息，再打印一行以 `Running` 开头的文字，写着测试所在的那个文件，然后才是结果：

```text
running 2 tests
test tests::adds_many_pairs ... ok
test tests::adds_two_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

上面这段输出里，`running 2 tests` 的意思是“开始运行 2 个测试”；接下来每个测试占一行，`...` 后面的 `ok` 表示通过；最后一行是总结：2 个通过，0 个失败。

每个测试占一行，写着 `ok` 或者 `FAILED`。Rust 会同时在几个线程（thread，程序里一条独立干活的流水线）上运行测试，所以这几行的先后顺序每次可能不一样。`checking add` 没有显示出来：测试运行器会把测试打印的内容先收起来，只在测试失败时才展示——或者你加上 `--nocapture`（见下面）。断言失败时，报告会写出测试的名字、文件和行号，再把两个值分别显示为 `left:`（`assert_eq!` 的第一个参数，也就是代码实际算出来的结果——Jest 里叫 Received）和 `right:`（你期望的结果——Jest 里叫 Expected）。断言失败就是一次 **panic**（第 9 章讲过），所以测试停在这一行。

***

## 测试放在哪里

> **📖 名词解释**（这一节用到的词）
> - **单元测试（unit test）**：检查单个函数或者单个模块的测试，写在被检查的代码旁边。
> - **`pub`**：“公开”的标记。带 `pub` 的函数或者类型，别的文件、别的模块也能用；不带 `pub` 的，只有它所在的模块和这个模块里面的子模块能用。
> - **库（library）**：只提供函数和类型、自己不能单独运行的那部分代码，放在 `src/lib.rs` 里。程序放在 `src/main.rs` 里，可以去用这个库。
> - **集成测试（integration test）**：把几个函数、几个零件组装起来以后，从外面整体检查的测试。
> - **文档测试（documentation test）**：写在文档注释 `///` 里的示例代码。`cargo test` 也会把它们编译、运行一遍。

`tests` 模块放在被测试的那个文件的最底下。`#[cfg(test)]` 的意思是“只在编译测试的时候才编译这个模块”（第 12.1 章讲过），所以测试代码一行也不会进入你发给别人的程序。`use super::*;` 把外层文件里的所有东西都导入进来——`super` 指的是上一层模块，也就是父模块——而子模块可以用父模块里私有的东西（也就是没写 `pub` 的）。这就是为什么这些测试能调用 `add`，虽然 `add` 没有 `pub`。哪个文件里有值得测试的东西，就在哪个文件里放一个这样的模块；`cargo test` 会把它们全部找出来。

> **💡 生活比喻**
> 一台收音机是由很多零件装起来的。检查一个电容好不好，在零件车间的桌上就能单独测；检查“整台收音机能不能收到台”，得把它装配好以后，从外面按下开关、转动旋钮来试。
>
> 对应到程序里：单个零件是 `add` 这样的函数，在放零件的地方（文件底部的 `tests` 模块）测，这是单元测试；整台收音机是你的库；从外面按开关、转旋钮，是 `tests/` 文件夹里的集成测试，它只能像使用者那样调用带 `pub` 的东西。

更大的测试——好几个函数一起工作的测试——在 `tests` 文件夹里有自己的文件。每个文件是一个单独的程序，从外面来用你的代码：它开头写 `use shop::add;`（`shop` 是这个库的名字，这里不写 `super`），里面是不用包进模块的 `#[test]` 函数，只能调用带 `pub` 的东西，而且需要有一个库（第 8 章讲过）：

```text
shop/
├── Cargo.toml
├── src/
│   ├── lib.rs          ← the code, with a #[cfg(test)] mod tests at the bottom
│   └── main.rs         ← the program, which uses the library
└── tests/
    └── api.rs          ← integration tests, in their own files
```

图里箭头后面的英文说的是：`lib.rs` 放代码本身，最底下有一个 `#[cfg(test)] mod tests`；`main.rs` 放程序，程序使用这个库；`api.rs` 放集成测试，它们有自己的文件。

`cargo test` 会为库的单元测试打印一段 `running … tests`，为程序的单元测试再打印一段，为 `tests/` 里的每个文件各打印一段，最后一段是**文档测试**：库的 `///` 注释里的代码块也会被编译并运行，所以你写在文档里的示例不会悄悄失效。

### 集成测试长什么样

光看规矩还不够，现在动手做一遍。运行 `cargo new shop --lib` 新建一个项目（`--lib` 的意思是“建一个库，而不是一个能运行的程序”）。`Cargo.toml` 里 `name = "shop"` 这一行不要改，它就是这个库的名字。把 `src/lib.rs` 的内容换成下面这样：

```rust,ignore
// Rust —— src/lib.rs：库本身。带 pub 的函数，外面的代码才用得到
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// 把数量和单价算成总价。
pub fn total(count: i32, price: i32) -> i32 {
    count * price
}
```

上面这段 Rust 代码做的事：这是库本身，只有两个带 `pub` 的函数，外面的代码都能用。`total` 上面那行 `///` 是文档注释（第 3 章讲过），是写给用这个库的人看的说明。

再新建文件夹 `tests`，在里面新建文件 `api.rs`：

```rust,ignore
// Rust —— tests/api.rs：集成测试，像使用者一样从外面调用这个库
use shop::add;                     // shop 是库的名字；这里不写 super

#[test]
fn adds_two_numbers_from_outside() {
    assert_eq!(add(2, 3), 5);
}

#[test]
fn totals_a_line_item() {
    assert_eq!(shop::total(3, 40), 120);    // 没有 use 导入的函数，就写出全名
}
```

上面这段 Rust 代码做的事：开头一行 `use shop::add;` 从名叫 `shop` 的库里拿来 `add`。站在库的外面，只能用库的名字去拿，没有 `super` 可写。下面是两个测试，和单元测试长得一模一样，只是没有包进模块。第二个测试没有 `use` 导入 `total`，就直接写出全名 `shop::total`。

这两段代码分属两个文件，要放进同一个项目才编译得过，所以没法直接放进 Rust Playground 运行。在项目里运行 `cargo test`，中间有这么一段（括号里原本是一长串文件路径，这里用 `…` 代替；路径按 macOS 和 Linux 上的样子写，Windows 上是 `tests\api.rs`）：

```text
     Running tests/api.rs (…)

running 2 tests
test adds_two_numbers_from_outside ... ok
test totals_a_line_item ... ok
```

它前面还有库自己的单元测试那一段（`Running unittests src/lib.rs`），后面还有文档测试那一段（`Doc-tests shop`）：`lib.rs` 里这两样都没写，所以各是 `running 0 tests`。中间这一段才是刚写的两个集成测试。它们的名字前面没有 `tests::`，因为没有包在模块里；也不需要 `#[cfg(test)]`，因为 `tests/` 里的文件本来就不是程序的一部分，只有 `cargo test` 才会编译它们。文档测试现在也是 0 个；要是你在 `///` 文档注释里放一段示例代码，它就会被当成一个测试，出现在最后一段里。

***

## 挑选和配置测试

> **📖 名词解释**（这一节用到的词）
> - **参数（argument）**：写在命令后面的附加内容，用来说明“这次要怎么做”。`cargo test pairs` 里的 `pairs` 就是参数。
> - **筛选器（filter）**：一段文字。只有完整名字里包含它的测试才会运行。

跟在 `--` 后面的东西会交给测试程序本身，而不是交给 Cargo——`npm test -- --watch` 传递参数的方式和这完全一样。

```bash
$ cargo test pairs                    # only the tests whose full name contains "pairs"
$ cargo test adds_two -- --nocapture  # also show what a passing test prints
```

这个代码块里，井号 `#` 后面的英文是注释：第一行的意思是“只运行完整名字里含有 `pairs` 的测试”，第二行的意思是“同时把通过的测试打印的内容也显示出来”。

第一条命令把一段文字当作**筛选器**：只有完整名字里含有这段文字的测试才运行，其他的测试被计入 `filtered out`（已过滤掉）。第二条命令还会把通过的测试打印的内容显示出来：`checking add`。

中间那个 `--` 不能省。要是写成 `cargo test --nocapture`，Cargo 会以为 `--nocapture` 是给自己的参数，报错 `unexpected argument '--nocapture' found`；报错里还有一句提示，教你写成 `-- --nocapture`。

Jest 里有 `expect(() => greet("")).toThrow("name must not be empty")`：只有函数抛出（throw）了一个异常，测试才算通过。`#[should_panic]` 在 Rust 里说的是同一件事——一个属性可以改变“什么算通过”。

> **💡 生活比喻**
> 有的零件本身就是一只报警器：一发现次品，它就必须报警。要检查这样的零件，质检员得故意送一个次品进去，看它报不报警。报了警，这只报警器才算合格。
>
> 对应到程序里：报警器是被测试的函数 `greet`；故意送进去的次品是空字符串 `""`；报警是 panic；“必须报警”这条要求，就是 `#[should_panic]`。

先看 Jest 的写法：

```js
// JavaScript —— toThrow：括号里的箭头函数必须抛出异常，异常的消息里还要有那段文字
function greet(name) {
  if (name === "") {
    throw new Error("name must not be empty");
  }
  return `Hello, ${name}!`;
}

test("refuses an empty name", () => {
  expect(() => greet("")).toThrow("name must not be empty");
});
```

上面这段 JavaScript 代码做的事：`greet` 收到一个名字，用 `name === ""` 判断它是不是空字符串（`===` 叫严格相等）。是空的，就用 `throw new Error(…)` 抛出一个异常，消息是 `name must not be empty`（名字不能为空）；不是空的，就返回一句 `Hello, 名字!`。测试 `refuses an empty name` 里，`expect(() => greet(""))` 没有直接调用 `greet`，而是把“调用 `greet("")` 这件事”包成一个箭头函数交给 `expect`，先不执行；后面的 `.toThrow("name must not be empty")` 才去执行这个箭头函数，并且断言“它必须抛出异常，消息里还要含有 `name must not be empty`”。函数要是不抛出异常，测试就失败。

Rust 没有把这个动作拆成两步，而是换成一条属性：

```rust
// Rust —— #[should_panic] 标记一个测试：只有函数 panic 了，它才算通过
#[allow(dead_code)]             // 只有测试会调用 greet；这样 cargo build 就不会警告 never used（从未使用）
fn greet(name: &str) -> String {
    if name.is_empty() {
        panic!("name must not be empty");
    }
    format!("Hello, {}!", name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "name must not be empty")]
    fn refuses_an_empty_name() {
        greet("");
    }
}

fn main() {}    // 在真正的程序里，greet 是从这里被调用的
```

上面这段 Rust 代码做的事：`greet` 收到一个名字。名字是空的（`name.is_empty()`），它就 `panic!`，喊出 `name must not be empty`（名字不能为空）；否则用 `format!("Hello, {}!", name)` 拼出一句问候并返回。测试 `refuses_an_empty_name` 顶着两个属性：`#[test]` 和 `#[should_panic(expected = "name must not be empty")]`。它只做一件事：用空字符串调用 `greet("")`。函数 panic 了，而且消息里含有那句英文，所以这个测试通过。

`expected = "…"` 要求 panic 的消息里包含这段文字；不写它的话，任何 panic 都能让测试通过。`#[allow(dead_code)]` 只是关掉一条警告：测试会调用 `greet`，`main` 却不会，所以单独运行 `cargo build` 时，编译器会报告“这个函数从未使用”。要像 `test.skip(…)` 那样让一个测试暂时不运行，就在它上面加上 `#[ignore]`：测试照常编译，但不运行。

反过来的情况也要知道：函数该 panic 却没有 panic，测试同样算失败。把上面 `greet` 里 `panic!` 那一行删掉再运行 `cargo test`，报告里写着 `note: test did not panic as expected`（测试没有像期望的那样 panic）。Jest 那边一样：函数没有抛出异常，Jest 就报 `Received function did not throw`。还有一种失败：函数 panic 了，可 `expected` 里那段文字和消息对不上，哪怕只差一个字母。这时报告里是 `panic did not contain expected string`，下面两行分别写着 `panic message:`（实际的消息）和 `expected substring:`（你写的那段文字），一眼就能看出差在哪里。

***

## 用 trait 代替 mock

> **📖 名词解释**（这一节用到的词）
> - **依赖（dependency）**：你的代码要用到的别的代码，可以是别人写的包，也可以是自己项目里的另一个文件。
> - **trait 对象（`dyn Trait`）**：一个“只知道它会做清单上的事、不知道它具体是哪个类型”的值。`&dyn Sender` 就是指向这种值的一个引用（借用）。第 10 章讲过。

Jest 用 `jest.fn()` 或 `jest.mock("./sender.js")` 把一个依赖换成 mock（替身）；Vitest 有 `vi.fn()` 和 `vi.mock()`。Rust 没有内建的办法把一个模块换掉。换一种做法：代码先说明自己需要什么，把它写成一个 **trait**，测试再给出这个 trait 的一个自己的实现。

> **💡 生活比喻**
> 拍电影时，危险的动作用替身演员来完成。导演不关心穿戏服的人是谁，只要求他会做这个角色该做的事：会骑马、会摔倒。正式拍摄时主演上场；排练时换成替身，照样能把“这一场怎么拍”检查一遍。
>
> 对应到程序里：导演是函数 `notify`；“这个角色该做的事”是 trait `Sender`（能力清单）；主演是真正发消息的那个 `Sender` 实现；替身演员是测试里的 `FakeSender`。`notify` 只认能力清单，不认具体是谁，所以替身能上场。

```js
// JavaScript —— jest.fn() 顶替真正的发信员；调用完以后再检查它收到了什么
function notify(sender, name) {
  return sender.send(`Hello, ${name}`);
}

test("notifies the user", () => {
  const send = jest.fn(() => "ok");
  expect(notify({ send }, "Ada")).toBe("ok");
  expect(send).toHaveBeenCalledWith("Hello, Ada");
});
```

上面这段 JavaScript 代码做的事：`notify(sender, name)` 是被测试的函数。它没有自己去找到发信员，而是由调用者把 `sender` 传进来；它调用 `sender.send(…)`，消息是用模板字符串拼出来的——`` `Hello, ${name}` `` 里的 `${name}` 会被 `name` 的值填上——`send` 返回什么，`notify` 就返回什么。测试里，`jest.fn(() => "ok")` 造了一个假函数 `send`：不管谁调用它，它都回答 `"ok"`，同时把每一次调用记下来。`notify({ send }, "Ada")` 把两样东西传进去：一个带 `send` 方法的对象（`{ send }` 是 `{ send: send }` 的简写）和名字 `"Ada"`。接着是两条断言：`notify` 的返回值必须是 `"ok"`；假函数 `send` 收到的那次调用，参数必须是 `"Hello, Ada"`。

```rust
// Rust —— trait 是替换点；测试替它写一个假的实现
#[allow(dead_code)]             // 只有测试会用到 Sender 和 notify（原因和上面的 greet 一样）
trait Sender {
    fn send(&self, message: &str) -> String;
}

#[allow(dead_code)]
fn notify(sender: &dyn Sender, name: &str) -> String {
    sender.send(&format!("Hello, {}", name))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeSender;                                   // 不连网络，只给一个固定的回答

    impl Sender for FakeSender {
        fn send(&self, message: &str) -> String {
            assert_eq!(message, "Hello, Ada");           // 相当于 toHaveBeenCalledWith 的检查
            "ok".to_string()
        }
    }

    #[test]
    fn notifies_the_user() {
        assert_eq!(notify(&FakeSender, "Ada"), "ok");
    }
}

fn main() {}
```

上面这段 Rust 代码做的事：`trait Sender { … }` 是一张能力清单，上面只有一件事——`send`：收到一条消息，返回一个字符串。`notify` 的第一个参数是 `&dyn Sender`，它把消息拼好交给 `sender.send(…)`，再把返回的字符串交回去。测试模块里定义了 `FakeSender`（一个什么都不存的结构体），再用 `impl Sender for FakeSender` 告诉 Rust“替身也会做清单上的事”：它的 `send` 先用断言检查收到的消息必须是 `"Hello, Ada"`，然后回答 `"ok"`。测试 `notifies_the_user` 用这个替身调用 `notify`，断言结果是 `"ok"`。

`notify` 把 trait 当作参数接收，而不是自己去找到发信员——和 JavaScript 那个函数一样，是“把东西传进来”的设计。`&dyn Sender` 的意思是“一个引用，指向任何实现了 `Sender` 的类型”（第 10 章讲过）。`FakeSender` 只在测试时存在，因为它是在测试模块里声明的。一个要记住每一次调用的替身，得有一份可以修改的数据（比如记下每次收到的消息）；这样的数据要装在 `RefCell` 里（第 7.1 章讲过；`RefCell` 是一个能在别人共用时修改的收纳盒）；`mockall` 这个 crate 可以替你写这类替身。

### 会记账的替身

上面的 `FakeSender` 只会做一件固定的事：检查一条固定的消息，再回答 `"ok"`。Jest 的 `jest.fn()` 还会把每一次调用都记下来，等函数跑完再核对。想在一个测试里检查“一共发了几次、每次发了什么”，替身就得有这样一本账。先看 JavaScript 的写法：

```js
// JavaScript —— jest.fn() 记下每一次调用；函数跑完以后，测试再核对这份记录
function notifyAll(sender, names) {
  return names.map((name) => sender.send(`Hello, ${name}!`));
}

test("notifies every user", () => {
  const send = jest.fn(() => "ok");

  const replies = notifyAll({ send }, ["Ada", "Grace", "Linus"]);

  expect(replies).toEqual(["ok", "ok", "ok"]);
  expect(send).toHaveBeenCalledTimes(3);
  expect(send.mock.calls).toEqual([["Hello, Ada!"], ["Hello, Grace!"], ["Hello, Linus!"]]);
});
```

上面这段 JavaScript 代码做的事：`notifyAll(sender, names)` 要给名单里的每一个人发消息。`names.map((name) => …)` 把名单里的每个名字依次交给箭头函数，再把每次的结果按原来的顺序收成一个新的数组；箭头函数做的事是调用 `sender.send(…)`，所以 `notifyAll` 返回的是每一次的回答。测试里，`send` 是一个 `jest.fn(() => "ok")`：每次被调用都回答 `"ok"`，同时把这次调用记下来。调用 `notifyAll({ send }, ["Ada", "Grace", "Linus"])` 之后是三条断言（`toEqual` 的意思是“逐项相等”）：回答必须是三个 `"ok"`；`send` 必须被调用了 3 次（`toHaveBeenCalledTimes` 就是“被调用的次数”）；`send.mock.calls` 是那份记录，每次调用占一行，写的是那一次传进去的参数，所以三行依次是 `["Hello, Ada!"]`、`["Hello, Grace!"]`、`["Hello, Linus!"]`。

Rust 里没有 `jest.fn()`，这本账得由替身自己来记：

```rust
// Rust —— 同一个 trait 有两个实现：一个是真正干活的，一个是会记账的替身
trait Sender {
    fn send(&self, message: &str) -> String;
}

struct ConsoleSender;            // 主演：把消息打印到屏幕上，顶替“真的发出去”

impl Sender for ConsoleSender {
    fn send(&self, message: &str) -> String {
        println!("sent: {message}");
        "ok".to_string()
    }
}

fn notify_all(sender: &dyn Sender, names: &[&str]) -> Vec<String> {
    let mut replies = Vec::new();
    for name in names {
        replies.push(sender.send(&format!("Hello, {}!", name)));
    }
    replies
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;              // 只有测试用得到它，所以写在这里

    struct RecordingSender {
        sent: RefCell<Vec<String>>,      // 账本：记下每一次收到的消息
    }

    impl Sender for RecordingSender {
        fn send(&self, message: &str) -> String {
            self.sent.borrow_mut().push(message.to_string());   // 记一笔账
            "ok".to_string()
        }
    }

    #[test]
    fn notifies_every_user() {
        let sender = RecordingSender { sent: RefCell::new(vec![]) };
        let replies = notify_all(&sender, &["Ada", "Grace", "Linus"]);

        assert_eq!(replies, ["ok", "ok", "ok"]);            // 三条回答：send 被调用了三次
        assert_eq!(*sender.sent.borrow(), ["Hello, Ada!", "Hello, Grace!", "Hello, Linus!"]);
    }
}

fn main() {
    println!("{:?}", notify_all(&ConsoleSender, &["Ada"]));   // 先打印 sent: Hello, Ada!，再打印 ["ok"]
}
```

上面这段 Rust 代码做的事：`ConsoleSender` 是主演，也就是真正干活的实现。它的 `send` 把消息打印到屏幕上，顶替“真的发出去”，然后回答 `"ok"`。`notify_all` 拿到一个 `&dyn Sender` 和一份名单，对每个名字调用一次 `sender.send(…)`，把每次的回答收进一个 `Vec` 再返回。它不知道、也不关心对面是主演还是替身。测试模块里，`RecordingSender` 是替身。它有一个字段 `sent`：一本账，是装在 `RefCell` 里的字符串列表。它的 `send` 先用 `borrow_mut()` 打开账本、记下这条消息，再回答 `"ok"`。测试 `notifies_every_user` 用一本空账造出替身，调用 `notify_all`，最后核对两件事：回答是三个 `"ok"`，相当于 `toHaveBeenCalledTimes(3)`；账本里的三条消息和名单对得上，相当于核对 `send.mock.calls`。

账本为什么要装在 `RefCell` 里？因为 trait 规定的 `send` 拿到的是 `&self`，一个只读的引用，照理不能改自己里面的东西。`RefCell` 就是为这种情况准备的：通过它的 `borrow_mut()` 可以修改里面的列表，借用规矩改到运行时（程序正在跑的时候）再检查。另一种写法是把 trait 里的方法改成 `fn send(&mut self, …)`，替身里就不需要 `RefCell` 了；代价是调用者手里必须有一个可变引用（`&mut`）。`mockall` 替你生成的替身做的也是同样的事：里面存着一份记录，每被调用一次就更新一次。

***

## 异步测试

> **📖 名词解释**（这一节用到的词）
> - **异步（async）**：发起一件事以后不站在原地干等，等它有结果了再回来处理。写成 `async fn` 的函数，要等它的结果时得写 `.await`。第 13.1 章讲过。
> - **运行时（runtime）**：负责推动异步任务往前走的“服务台”。Rust 的标准库不带，通常用 `tokio` 这个 crate。第 13.1 章讲过。
> - **`[dev-dependencies]`**：`Cargo.toml` 里的一栏，放只在开发和测试时才用到的 crate，对应 npm 的 `devDependencies`。第 8.1 章讲过。
> - **性质测试（property-based testing）**：不写死某几组输入，而是让程序随机生成很多输入去试；发现失败以后，再自动把输入缩小到能让它失败的最小一组。

一个 `async fn` 的测试方法也一样，只是属性换了：`#[tokio::test]` 给这个测试一个它自己的单线程运行时。要是整个项目只有测试才用得到 tokio，就把它写在 `[dev-dependencies]` 下面（第 8.1 章讲过），并带上 `features = ["macros", "rt-multi-thread"]`。

```rust
// Rust —— #[tokio::test] 让测试可以用 .await，就像 Jest 允许 test("…", async () => { … }) 那样
#[allow(dead_code)]             // 只有测试会调用它（原因和上面的 greet 一样）
async fn fetch_title() -> String {
    String::from("Rust for JavaScript Programmers")      // 用来顶替一次网络请求
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn title_is_loaded() {
        let title = fetch_title().await;
        assert!(title.starts_with("Rust"));
    }
}

fn main() {}    // 在真正的程序里，main 也是 async 的，由它调用 fetch_title
```

上面这段 Rust 代码做的事：`fetch_title` 是一个 `async fn`。这里它不去访问网络，直接返回一个固定的书名，用来顶替一次真正的网络请求。测试 `title_is_loaded` 也是 `async` 的，顶着的属性是 `#[tokio::test]`；它用 `fetch_title().await` 等到结果，再用 `assert!` 断言书名以 `Rust` 开头。

项目更大以后：`rstest` 这样的 crate 能让你重新做到“表里一行就是一个测试”；`proptest` 做的是性质测试，和 JavaScript 的 fast-check 一样——用随机的输入去试；发现了会失败的输入，就把它缩小到仍然会失败的最小的那一个。

### 常见错误

**错误一：测试函数上面忘了写 `#[test]`**

这是最容易犯的一个：测试写好了，`#[test]` 却漏了。下面这段程序能编译、能运行，`cargo test` 却一个测试也没跑。

```rust
// Rust —— ❌ 测试函数上面忘了写 #[test]
fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    // ❌ 下面这个函数少了 #[test]：它只是一个普通函数。改法：在它上面补一行 #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }
}

fn main() {
    println!("{}", add(2, 3));       // 5
}
```

把上面这段程序存成一个新项目的 `src/main.rs`，运行 `cargo test`：开头会多出一段**警告**（warning，编译器的提醒，不会让编译失败），后面写着 `running 0 tests`（中间省略了几行，用 `…` 表示）：

```text
warning: function `adds_two_numbers` is never used
  --> src/main.rs:11:8
   |
11 |     fn adds_two_numbers() {
   |        ^^^^^^^^^^^^^^^^
…
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

只看两处。`never used`（从未使用）说的是“没有任何人调用这个函数”：测试运行器不知道它是一个测试，`main` 也不会调用它。`running 0 tests` 说的是一个测试也没运行，而且总结那一行仍然是 `ok`，粗看还以为全通过了。在 `adds_two_numbers` 上面补一行 `#[test]` 就改好了，这时报告写的是 `running 1 test` 和 `test tests::adds_two_numbers ... ok`。

**错误二：在集成测试里调用私有的函数**

`tests/` 里的文件在库的外面，只能用带 `pub` 的东西，这条规矩由编译器来守。接着前面的 `shop` 项目：假设 `lib.rs` 的末尾多了一个没写 `pub` 的函数 `normalize`（把名字首尾的空格去掉，再改成小写），它开头一行是 `fn normalize(name: &str) -> String {`。你在 `tests/` 里新建了文件 `private.rs`，第一行写 `use shop::normalize;`，想直接测它。`cargo test` 还没到运行那一步，编译就失败了（`E0603` 是错误码，就是编译错误旁边方括号里的编号，第 7 章见过 `E0382`）：

```text
error[E0603]: function `normalize` is private
  --> tests/private.rs:1:11
   |
 1 | use shop::normalize;
   |           ^^^^^^^^^ private function
   |
note: the function `normalize` is defined here
  --> src/lib.rs:…
```

这条错误上面还有一条 `never used` 警告（错误一讲过）：库里没有人调用 `normalize`，这条不用管。只看箭头。第一个箭头指着 `tests/private.rs` 里出问题的那一行，`private function` 说的就是原因：这个函数是私有的。`note:` 后面的箭头告诉你它定义在 `lib.rs` 的哪一行。怎样改，看你本来想做什么。这个函数本来就打算给外面用，就把它开头那一行改成 `pub fn normalize(name: &str) -> String {`，加上 `pub` 它就对库的外面开放了。它只是内部的辅助函数，就别加 `pub`，把测试挪进 `lib.rs` 底部的 `#[cfg(test)] mod tests`。那里是库的子模块，能用私有的东西（见前面的“测试放在哪里”一节）。

### 深入一点：不写 `expected` 的测试为什么危险

> **💡 生活比喻**
> 质检员检查报警器，清单上写着“送进次品，它必须报警”。可报警器响的原因不止一种：可能是真的发现了次品，也可能是它内部短路了。质检员只要听见响声就盖合格章的话，一只坏了的报警器也能混过检查。可靠的清单会多写一句：“响的必须是‘发现次品’的那一声。”
>
> 对应到程序里：报警器是被测试的函数；送进次品是测试里给出的错误输入；短路是程序里另一个 bug 引起的 panic；只写“必须报警”，是不带 `expected` 的 `#[should_panic]`；多写的那一句，就是 `expected = "…"`。

`#[should_panic]` 不写 `expected`，任何 panic 都算通过。于是测试可能“因为错误的原因”通过。下面这个函数 `first_letter` 本该拒绝空字符串，可是作者忘了写检查。碰巧的是，空字符串一样会让它崩溃，因为一个字母都取不到，`unwrap()` 就 panic 了：

```rust
// Rust —— 这个测试会通过，但通过的原因是错的
fn first_letter(word: &str) -> char {
    word.chars().nth(0).unwrap()     // 空字符串时什么都取不到，unwrap 就 panic
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic]             // 没写 expected：任何 panic 都算通过
    fn empty_word_is_rejected() {
        first_letter("");
    }
}

fn main() {}    // 这个块只演示测试；在真正的程序里，first_letter 是从这里被调用的
```

`cargo test` 的报告是 `test tests::empty_word_is_rejected - should panic ... ok`。加上 `-- --nocapture` 再运行一次，才看得到它为什么 panic：

```text
thread 'tests::empty_word_is_rejected' (…) panicked at src/main.rs:…
called `Option::unwrap()` on a `None` value
```

第一行括号里的，是运行这个测试的那条线程的编号，每次运行可能不同；`src/main.rs:` 后面是行号和列号，也就是第几行、第几个字符。这两处都用 `…` 代替了，认 `panicked at` 就行。

真实的原因是“取不到东西，`unwrap()` 就崩溃了”，消息里一个字也没提到“空字符串”。以后要是有人把这个函数改好，让它遇到空字符串时不再崩溃，这个测试反而会失败；而在改好之前，它一直在替一个有 bug 的函数作证。所以 `expected` 一定要写：消息对不上的 panic，不算数。

还有第二种情况。空字符串其实是“可以预见的失败”，调用的人完全可能传进来。第 9 章定过规矩：预料之中的失败，返回一个 `Result`；bug 才 panic。返回 `Result` 的函数不需要 `#[should_panic]`，测试直接检查 `Err` 里装的是什么：

```rust
// Rust —— 可以预见的失败返回 Result；测试直接检查 Err 里装的是什么
fn first_letter(word: &str) -> Result<char, String> {
    match word.chars().nth(0) {             // Option<char>：有第一个字母就是 Some(字母)，没有就是 None
        Some(letter) => Ok(letter),
        None => Err(String::from("word must not be empty")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_first_letter() {
        assert_eq!(first_letter("rust"), Ok('r'));
    }

    #[test]
    fn rejects_an_empty_word() {
        assert_eq!(first_letter(""), Err(String::from("word must not be empty")));
    }
}

fn main() {}    // 这个块只演示测试；在真正的程序里，调用 first_letter 的人会处理 Err
```

`Result<char, String>` 可以直接用 `assert_eq!` 比较：`Ok('r')` 表示“成功，值是 `r`”，`Err(String::from(…))` 表示“失败，消息是这一句”。两个测试各检查一种情况，失败时报告会把 `left:` 和 `right:` 并排列出来，和这一章开头的 `add` 一模一样。

那什么时候才该用 `#[should_panic]`？答案是：只用来测“这是 bug，必须崩溃”。比如一个函数规定“折扣只能是 0 到 100”，调用它的人却传了 120。这不是用户会遇到的失败，而是代码写错了。这时在函数开头写一句 `assert!(rate <= 100, "rate must be between 0 and 100")`。`assert!` 不只能写在测试里：写在普通的函数里，条件不成立时它同样 panic，并且带上你写的那句话。测它，就用带 `expected` 的 `#[should_panic]`（练习 1 就是这样做的）。JavaScript 没有这条分界线，用户输入错了和程序员写错了都用 `throw`，所以 Jest 的 `toThrow` 两种都管；Rust 把它们分成了两种测试。

> 📌 **另请参阅：** [第 12.1 章 — 宏入门](ch12-1-macros-primer.md) 讲属性和 `#[cfg(test)]`；[第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 讲 trait 对象（`dyn Trait`）是什么、它和泛型各有什么代价；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 把 `cargo test` 这些工具和 JavaScript 里对应的工具逐个对比。

---

## 练习

<details>
<summary><strong>🏋️ 练习：给一个函数补上测试</strong>（点击展开）</summary>

**挑战**：下面这个函数按百分比打折。它能用，可是还没有一个测试。把它抄进一个新项目，在 `main` 的上面补一个 `#[cfg(test)] mod tests`。

```rust
fn discounted(price: u32, rate: u32) -> u32 {
    assert!(rate <= 100, "rate must be between 0 and 100");   // 折扣超过 100 是调用者写错了：让它崩溃
    price * (100 - rate) / 100
}

fn main() {
    println!("{}", discounted(200, 25));   // 150
}
```

1. 写一个测试 `applies_the_discount`：`discounted(200, 25)` 的结果必须是 150。
2. 写一个测试 `many_cases`：像这一章开头的 `adds_many_pairs` 那样，用一张表和一个 `for` 循环，一次检查三行数据 `(200, 0, 200)`、`(100, 50, 50)`、`(300, 10, 270)`。每行三个数依次是：原价、折扣百分比、折后价。
3. 第 2 条的断言后面要跟一句消息，失败时打印出这一行的原价和折扣。
4. 写一个测试 `refuses_a_rate_above_100`：调用 `discounted(200, 120)`，它必须 panic，而且消息里含有 `rate must be between 0 and 100`。
5. 运行 `cargo test`，确认三个测试都通过。再把函数里的 `rate <= 100` 改成 `rate <= 1000`，运行一次，读一读报告里 `panic message:` 和 `expected substring:` 这两行；看完改回来。

<details>
<summary>🔑 参考答案</summary>

```rust
fn discounted(price: u32, rate: u32) -> u32 {
    assert!(rate <= 100, "rate must be between 0 and 100");
    price * (100 - rate) / 100
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_the_discount() {
        assert_eq!(discounted(200, 25), 150);
    }

    #[test]
    fn many_cases() {
        let cases = [(200, 0, 200), (100, 50, 50), (300, 10, 270)];
        for (price, rate, result) in cases {
            assert_eq!(discounted(price, rate), result, "price {price}, rate {rate}");
        }
    }

    #[test]
    #[should_panic(expected = "rate must be between 0 and 100")]
    fn refuses_a_rate_above_100() {
        discounted(200, 120);
    }
}

fn main() {
    println!("{}", discounted(200, 25));   // 150
}
```

第 5 步会看到 `refuses_a_rate_above_100` 失败。检查虽然坏了，函数还是崩溃了：`100 - 120` 是负数，`u32` 装不下，调试构建（第 3 章讲过）遇到这种溢出就会 panic。可是崩溃的消息换成了 `attempt to subtract with overflow`，`expected` 发现消息对不上，测试就失败了。这正是“深入一点”讲的道理：不写 `expected`，这个测试会照样通过。

**关键要点**：一张表加一个 `for` 循环，能用一个测试检查很多组数据；`#[should_panic]` 一定要写 `expected`，否则函数因为别的原因崩溃时，测试也会通过。

</details>
</details>

<details>
<summary><strong>🏋️ 练习：用替身测试一句问候语</strong>（点击展开）</summary>

**挑战**：写一个函数 `greeting`，它按钟点返回一句问候：中午 12 点以前是 `Good morning`，之后是 `Good day`。它要是自己去问电脑“现在几点”，测试就没法决定时间了。所以要把“钟”写成一个 trait `Clock`，由调用者传进来，再用一个替身去测它。

1. 定义 trait `Clock`，只有一个方法：`fn hour(&self) -> u8;`（现在是几点，0 到 23）。
2. 写函数 `fn greeting(clock: &dyn Clock) -> String`：`clock.hour()` 小于 12 时返回 `String::from("Good morning")`，否则返回 `String::from("Good day")`。
3. 在测试模块里定义结构体 `FixedClock`，它只有一个字段 `hour: u8`。再写 `impl Clock for FixedClock`：`hour` 方法直接交出这个字段，不去看真实的时间。
4. 写两个测试：钟点是 9 时，`greeting(&FixedClock { hour: 9 })` 返回 `"Good morning"`；钟点是 15 时，返回 `"Good day"`。
5. 运行 `cargo test`，确认两个测试都通过。

<details>
<summary>🔑 参考答案</summary>

```rust
#[allow(dead_code)]             // 只有测试会用到 Clock 和 greeting；原因和本章的 greet 一样
trait Clock {
    fn hour(&self) -> u8;          // 现在是几点（0 到 23）
}

#[allow(dead_code)]
fn greeting(clock: &dyn Clock) -> String {
    if clock.hour() < 12 {
        String::from("Good morning")
    } else {
        String::from("Good day")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FixedClock {
        hour: u8,                   // 时间由测试说了算
    }

    impl Clock for FixedClock {
        fn hour(&self) -> u8 {
            self.hour               // 不去问真实的时间，直接交出字段里的数
        }
    }

    #[test]
    fn greets_in_the_morning() {
        assert_eq!(greeting(&FixedClock { hour: 9 }), "Good morning");
    }

    #[test]
    fn greets_later_in_the_day() {
        assert_eq!(greeting(&FixedClock { hour: 15 }), "Good day");
    }
}

fn main() {}    // 真正的程序会传入一个读取系统时间的 Clock；这个块只演示测试
```

**关键要点**：函数不自己去拿依赖，而是让调用者传进来；依赖写成 trait 以后，测试就可以传入一个自己说了算的实现。

</details>
</details>

***
