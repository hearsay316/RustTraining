## 测试

> **你将学到什么：** 怎样用 `#[test]`、`assert!`、`assert_eq!` 写测试，用 `cargo test` 运行它们；把测试放进 `#[cfg(test)] mod tests` 或者 `tests/` 文件夹；按名字筛选要运行的测试；测试“会不会 panic”；用 trait 代替 mock。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **测试（test）**：一小段专门的代码。它不参与程序的正常工作，只负责检查另一段代码的行为对不对，比如“调用 `add(2, 3)`，结果是不是 5”。
> - **测试框架（test framework）、测试运行器（test runner）**：替你把所有测试跑一遍，再报告“哪些通过、哪些失败”的程序。JavaScript 里常用的测试框架叫 Jest 和 Vitest；Rust 的测试运行器内建在 Cargo 里（Cargo 是 Rust 的管家工具），用 `cargo test` 启动。
> - **断言（assertion）**：测试里的一句“我断定这件事成立”，比如“结果必须等于 5”。断言不成立，测试就失败。Rust 用 `assert!`、`assert_eq!` 这样的宏来写断言。
> - **属性（attribute）**：写在 `#[…]` 里、贴在某个函数或者模块上方的标注，用来说明“这个东西有什么特别之处”。`#[test]` 的意思是“这是一个测试函数”。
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

上面这段 JavaScript 代码做的事：第一行 `import { add } from "./math.js";` 从同一个文件夹里的文件 `math.js` 拿来一个叫 `add` 的函数。它就是被检查的“零件”，作用是把两个数相加。`describe("add", () => { … })` 开了一个组，组名叫 `"add"`，花括号里的测试都算这一组；`() => { … }` 是箭头函数，在这里表示“这个组里要做的事”。组里的第一个测试 `test("adds two numbers", () => { … })` 登记了一个测试，名字取自第一个参数，也就是字符串 `"adds two numbers"`；它要做的事写在第二个参数（又是一个箭头函数）里：先打印一句 `checking add`，再用 `expect(add(2, 3)).toBe(5)` 断言“`add(2, 3)` 的结果必须是 5”。第二个测试 `test.each(…)` 是“一张表、多行数据”的写法：方括号里是一个列表，列表的每一项是一行数据，`[0, 0, 0]` 和 `[10, 32, 42]` 各表示“两个输入和一个答案”；名字里的三个 `%i` 是占位符，会被这一行的三个数依次填上；后面的箭头函数拿到 `(a, b, sum)` 三个值，断言 `add(a, b)` 必须等于 `sum`。表里有几行，就有几个测试。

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

- `#[test]` 是一个**属性**：写在 `#[…]` 里、贴在下面那个函数上的标记。测试运行器会调用每一个带这个标记的函数；`main` 不会去调用它们。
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

## 进阶：测试到底在干什么

前面两节讲了怎样写一个测试、怎样运行它。这一节用最简单的话，把“测试到底在干什么”说清楚。

### 一个测试，就是一句“我声称……”

回头看这一章开头的测试 `adds_two_numbers`。把它翻译成人话，是一句声称：

**我声称：`add(2, 3)` 算出来是 5。**

函数体里的 `assert_eq!(add(2, 3), 5);` 就是在检查这句话。`assert_eq!` 是一个宏，意思是“我断定这两个东西相等”。它做的事只有两种：

- 两边相等：它什么都不做，程序接着往下走。
- 两边不相等：它就 panic。第 9 章讲过，panic 是打印一句话，然后停下来。

所以一个测试函数只有两种结局：

- **通过**：从头到尾走完，中间没有 panic。
- **失败**：中途 panic 了，停在这一行。

报告里，“通过”写成 `ok`，“失败”写成 `FAILED`。这一章开头那段 JavaScript 里的 `expect(add(2, 3)).toBe(5)`，说的也是一句“我声称……”。

### `cargo test` 做的事

它把文件里每一个带 `#[test]` 的函数都调用一遍，一个也不落。有的测试是同时跑的，前面“运行测试”那一节说过。`adds_two_numbers` 跑完了，没有 panic，记一笔 `ok`。`adds_many_pairs` 也跑完了，也没有 panic，再记一笔 `ok`。最后把报告打印出来。这就是前面“运行测试”那一节看到的那几行。`main` 不调用测试函数，`cargo run` 也不跑测试。跑测试的只有 `cargo test`。

这一节往下把 `cargo test` 打印出来的那几行叫“报告”。报告是屏幕上的字。下面比方里的“检查清单”是另一样东西：一个清单就是一个测试。

还是用这一章开头的比方。零件是函数 `add`。一张检查清单是一个测试。清单上每一条“必须是……”是一条断言。质检员是 `cargo test`，他拿着清单一条一条对。全对上，这个零件盖“合格”，就是 `ok`。有一条对不上，就是 `FAILED`，零件退回去重做。

> **📖 名词解释**（这一节的词）
> - **通过（pass）**：测试函数从头跑到尾，没有 panic。报告里写 `ok`。
> - **失败（fail）**：测试函数中途 panic 了。报告里写 `FAILED`。
> - **报告**：`cargo test` 打印出来的那几行。最后一行是总结，以 `test result:` 开头，写着几个通过、几个失败。

### 为什么要写测试：改了代码，马上知道有没有改坏

程序会一直改。今天你给 `add` 加一个功能，明天别人把它拿去改一改。改完以后，怎样知道它还和原来一样好用？没有测试，只能运行程序，用眼睛看打印出来的数对不对。有测试，只要运行一次 `cargo test`。哪一条对不上，报告里就写着哪个测试 `FAILED`。

亲眼看一次。在 `hello` 项目里做：

1. 看一眼终端的提示符。提示符是终端最后那一行以 `PS` 开头的内容，意思是“现在可以输入了”。它的最后要是 `hello`，不是的话先 `cd hello`。
2. 切英文输入法。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。把 `src/main.rs` 换成这一章开头那段带两个测试的 Rust 代码。中文注释可以不打。
3. 运行 `cargo test`。两个测试都是 `ok`。
4. 假装有人手一滑，把函数里的 `a + b` 改成了 `a - b`。只改这一处：

```rust
// Rust —— ⚠️ add 被改坏了：加号写成了减号
fn add(a: i32, b: i32) -> i32 {
    a - b
}
```

5. 再运行 `cargo test`。开头是这三行：

```text
running 2 tests
test tests::adds_many_pairs ... FAILED
test tests::adds_two_numbers ... FAILED
```

这两行的先后每次可能不一样，前面“运行测试”那一节说过。这三行后面还有一大段，每个失败的测试各占一段，写着它在哪一行停下、两边各是多少。那一段这里没画出来，怎么读在这一章后面“进阶：这一章常见的三个错误”的错误一。最后是总结那一行：`test result: FAILED. 0 passed; 2 failed; …`，后面省略了一截。`passed` 是“通过”，`failed` 是“失败”。两个测试都帮你把错抓出来了。

6. 把 `a - b` 改回 `a + b`，再运行一次。又是两行 `ok`。
7. 试完把 `src/main.rs` 改回原来的样子：

```rust
fn main() {
    println!("Hello, world!");
}
```

这是第 2 章 `cargo new` 刚建好 `hello` 时的样子。

一句话：**测试写好一次，以后每次改完代码，都让质检员再查一遍。**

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

***

## 进阶：这一章常见的三个错误

这一章的三个错，几乎人人都会遇到一次。第一个编译能过，测试失败。第二个编译不过。第三个最隐蔽：编译能过，`cargo test` 的总结也写着 `ok`，可你的测试一个都没跑。

下面三段都是写错的代码，看它错在哪就行。想亲眼看报错，就把它换进 `hello` 项目的 `src/main.rs`，运行一次，看完换回下一段。第一行中文注释可以不打，不打的话报错里的行号各减 1。三段都带一个 `main`，只打印一个数，或者什么都不做。它和测试没关系。带上它，这一段才是一个完整的程序。

### 错误一：`assert_eq!` 两边不相等，怎么读屏幕上那段话

测试失败时，`cargo test` 打印的东西不少，不用全读。下面这段代码编译没问题，测试却通不过。为了省地方，`add` 写在了一行里：

```rust
// Rust —— ❌ 测试失败：add 算出 5，期望却写成了 6
fn add(a: i32, b: i32) -> i32 { a + b }
fn main() { println!("{}", add(2, 3)); }   // 5
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 6);
    }
}
```

`add` 没有错，错在第 10 行的 `6`。运行 `cargo test`，中间有这么一段：

```text
thread 'tests::adds_two_numbers' (…) panicked at src/main.rs:10:9:
assertion `left == right` failed
  left: 5
 right: 6
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

按三处来看，还是结论、地点、箭头这三处。这段话里地点排在结论前面。下面说的“第一行”“第二行”，说的是书里引的这段话，从 `thread` 那一行数起：

- **结论**（第二行）：`assertion` 是“断言”，`failed` 是“没成立”。整句的意思是“左边等于右边”这条断言没成立。
- **地点**（第一行）：`panicked at` 的意思是“在哪里崩溃了”。后面是文件、第几行、第几个字符。代码第 10 行正是 `assert_eq!` 那一行。`tests::adds_two_numbers` 是这个测试的完整名字：模块名 `tests`，两个冒号，函数名。括号里的数字是线程的编号，每次运行都不一样，书上用 `…` 代替，不用管。
- **两边的值**（接下去两行）：它们相当于编译器报错里的箭头，指出对不上的东西。顺序和 `assert_eq!` 括号里一样。`left: 5` 是括号里第一个值 `add(2, 3)`，代码实际算出来的。`right: 6` 是第二个值，你写上去的期望。两行前面的空格差一个，是为了让冒号对齐，没有别的意思。

再问两个问题：

- **为什么错**：`add(2, 3)` 算出 5，期望却写了 6，两边不相等。读的办法是先看 `right` 是不是你想要的数。是，就是代码算错了，像前面“进阶：测试到底在干什么”里 `a - b` 那样。不是，就是期望写错了，像这里。
- **怎么改**：哪一边错就改哪一边。这里是期望写错了，把第 10 行的 `6` 改成 `5`。报告只告诉你两边不相等，不会告诉你哪一边错。

最后那行 `note:` 是一句附带的提示。`backtrace` 是“出错经过”。它说：想看更详细的出错经过，可以照它说的去设置一个环境变量。环境变量是操作系统替每个程序保管的一张“名字 = 值”的便条表，第 2 章讲过。现在不用管。这段的后面还列着失败测试的名字和总结那一行。最末 cargo 还会补一行 `error: test failed, to rerun pass …`，意思是“测试失败了”。说的是同一件事，不是新的错。

断言后面跟了一句消息的话，结论那一行的冒号后面就是那句话。前面 `adds_many_pairs` 里的断言带了消息 `add({a}, {b}) should be {sum}`，`should be` 是“应该是”。`add` 被改坏时，那一行末尾多出 `: add(10, 32) should be 42`。一眼就知道是表里哪一行出的事。

### 错误二：测试里用了 `?`，返回类型却没写成 `Result`

第 9 章讲过 `?`。它碰到 `Err`，就把这个 `Err` 交给“函数要交回去的那个 `Result`”。所以用它，函数的返回类型就得是 `Result`。测试函数也一样。下面这段编译不过。看它错在哪：

```rust,ignore
// Rust —— ❌ 这段代码编译不过：测试里用了 ?，返回类型却没写成 Result
fn main() {}
#[cfg(test)]
mod tests {
    #[test]
    fn parses_a_number() {
        let n: i32 = "42".parse()?;      // ❌ 用了 ?
        assert_eq!(n, 42);
    }
}
```

`parses_a_number` 是“解析一个数”，`parse` 是“解析”，`n` 是“数字”。`parse()` 第 2 章讲过，把文字变成数字，变不成就交回 `Err`。这段没有 `use super::*;`，因为外面没有要用到的东西。运行 `cargo test`，还没到运行那一步，编译就失败了。报错很长，只留最重要的几行：

```text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
  --> src/main.rs:7:34
   |
 6 |     fn parses_a_number() {
   |     -------------------- this function should return `Result` or `Option` to accept `?`
 7 |         let n: i32 = "42".parse()?;
   |                                  ^ cannot use the `?` operator in a function that returns `()`
```

按三处来看：

- **结论**（第一行）：`?` 运算符只能用在返回 `Result` 或者 `Option` 的函数里。`operator` 是“运算符”。括号里那一长串先不用管。编号 `E0277` 第 9 章见过，就是这条报错的编号。
- **地点**（第二行）：`src/main.rs:7:34`，代码第 7 行、第 34 个字符。正是那个 `?`。
- **箭头**：有两种记号。
  - 代码第 7 行下面的 `^` 指着 `?`。旁边那句 `returns ()` 里，`()` 是“没有值”，第 4 章讲过。意思是“不能在一个什么都不交回去的函数里用 `?`”。
  - 代码第 6 行下面的一排 `-` 指着函数名那一行。旁边那句是说“这个函数应该返回 `Result` 或 `Option`，才能接受 `?`”。

这段引文里，`-->` 和竖线 `|` 前面的空格，比错误三那段多一个。这不是抄错了。编译器排版时，看引文里最大的行号是几位数。错误三那段最大是 9。这里因为 `help` 里提到了第 10 行，就整体往右挪一格。你不抄第一行注释的话，行号各减 1，空格也少一个。

再问两个问题：

- **为什么错**：`?` 碰到 `Err` 要把它交出去。`parses_a_number` 的名字后面没有 `-> Result<…>`，它什么都不交回去。`Err` 没地方去。
- **怎么改**：给测试函数写上返回类型，末尾再补一行 `Ok(())`。错误类型是 `ParseIntError`，就是 `parse()` 失败时交回的那种，第 9 章讲过。它放在 `std::num` 里面。改完是这样：

```rust
// Rust —— ✅ 返回类型写成 Result，? 就有地方交 Err 了
fn main() {}
#[cfg(test)]
mod tests {
    #[test]
    fn parses_a_number() -> Result<(), std::num::ParseIntError> {
        let n: i32 = "42".parse()?;      // 现在能用 ? 了
        assert_eq!(n, 42);
        Ok(())                           // 成功：交回 Ok，里面没有值
    }
}
```

上面这段 Rust 代码做的事：第 6 行，测试函数现在交回一个 `Result<(), ParseIntError>`。`?` 碰到 `Err`，就把它交给这个返回值。第 9 行的 `Ok(())` 是“成功了，没有值要交”。第 9 章让 `main` 交回 `Result` 时，末尾也补过同样的一行。运行 `cargo test`，报告是 `test tests::parses_a_number ... ok`。

编译器其实也给了改法。上面引的报错后面还有一小段以 `help:` 开头的建议，只留带 `~` 的两行，其余省略了：

```text
help: consider adding return type
 6 ~     fn parses_a_number() -> Result<(), Box<dyn std::error::Error>> {
 …
 9 ~         Ok(())
```

`help` 是“帮助”，`consider adding return type` 是“考虑加上返回类型”。`~` 记号标着编译器建议改动的行。第一个 `~` 在第 6 行：给函数名后面补上返回类型。第二个 `~` 在第 9 行：新增一行 `Ok(())`。屏幕上第 10 行的 `}` 前面也有一个 `~`，那一行其实没变，不用管。

第一个 `~` 那一行的返回类型写的是 `Box<dyn std::error::Error>`。第 9 章写的是简写 `Box<dyn Error>`，前面用 `use std::error::Error;` 请进过 `Error`。两个是同一样东西：一个什么错误都装得下的信封。两种写法都行。这里错误只有一种，写 `ParseIntError` 更直接。

改完以后，`?` 碰到 `Err` 会怎样？把第 7 行的 `"42"` 改成 `"four"`，再运行 `cargo test`。`four` 变不成数字，`?` 就碰到 `Err` 了。这个测试算失败。报告里它是 `FAILED`，中间打印一行 `Error: ParseIntError { kind: InvalidDigit }`。`kind` 是“种类”，`InvalidDigit` 是“无效数字”，第 9 章见过。这行和第 9 章 `unwrap()` 崩溃时打印的是同一样东西。看完把 `"four"` 改回 `"42"`。

### 错误三：测试写了，却一个也没跑

这个错编译过得去，`cargo test` 的总结也写着 `ok`。可你的测试一个都没跑。编译器其实给了一条提醒，就是下面这段警告。它混在好几行英文里，很容易看漏。下面这段的 `adds_two_numbers` 上面，忘了写 `#[test]`：

```rust
// Rust —— ⚠️ 测试函数上面忘了写 #[test]
fn add(a: i32, b: i32) -> i32 {
    a + b
}
fn main() { println!("{}", add(2, 3)); }   // 5
#[cfg(test)]
mod tests {
    use super::*;
    fn adds_two_numbers() {         // ❌ 少了 #[test]：它只是一个普通函数
        assert_eq!(add(2, 3), 5);
    }
}
```

运行 `cargo test`，开头先多出一段以 `warning:` 开头的话。`warning` 是“警告”。它是提醒，不是报错，编译照样过得去：

```text
warning: function `adds_two_numbers` is never used
 --> src/main.rs:9:8
  |
9 |     fn adds_two_numbers() {
  |        ^^^^^^^^^^^^^^^^
```

再往下，报告是这样的：

```text
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

按三处来看，说的是那段警告：

- **结论**（第一行）：`never used` 是“从来没人用过”。没有人调用过这个函数。
- **地点**（第二行）：`src/main.rs:9:8`，代码第 9 行、第 8 个字符。正是函数名 `adds_two_numbers` 的开头。
- **箭头**：一排 `^` 指着函数名。

再问两个问题：

- **为什么错**：决定一个函数是不是测试的，只有 `#[test]` 这一行。少了它，`adds_two_numbers` 就是一个普通函数。测试运行器不知道它是一个测试，`main` 也不调用它。所以谁都没用过它，一个测试也没跑。更要小心的是总结那一行还写着 `ok`。粗粗一看，以为全通过了。所以看报告先数一数：`running` 后面的数，和你写的测试个数对得上吗？总结那一行后面的 `ignored`、`measured`、`filtered out` 现在不用管，都是 0。
- **怎么改**：在它上面补一行 `#[test]`。只要你没改文件，每次运行 `cargo test` 都会再打一遍那条警告。改完运行，报告是 `running 1 test` 和 `test tests::adds_two_numbers ... ok`，警告也没了。

再说两件和位置有关的事，省得你犯嘀咕：

- 测试函数写在 `#[cfg(test)] mod tests { }` 的里面还是外面，不要紧。只要 `#[test]` 在，`cargo test` 都找得到它。写在外面的，报告里名字前面没有 `tests::`。
- `#[test]` 要紧紧贴在函数的上面一行。写进函数里面，或者写在函数后面，编译器会直接报错，不会悄悄漏掉。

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

Jest 里有 `expect(() => greet("")).toThrow("name must not be empty")`：只有函数抛出（throw）了一个错误，测试才算通过。`#[should_panic]` 在 Rust 里说的是同一件事——一个属性可以改变“什么算通过”。

> **💡 生活比喻**
> 有的零件本身就是一只报警器：一发现次品，它就必须报警。要检查这样的零件，质检员得故意送一个次品进去，看它报不报警。报了警，这只报警器才算合格。
>
> 对应到程序里：报警器是被测试的函数 `greet`；故意送进去的次品是空字符串 `""`；报警是 panic；“必须报警”这条要求，就是 `#[should_panic]`。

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

***

## 进阶：给返回 `Result` 的函数写测试

上一节用 `#[should_panic]` 测了 `greet`：空名字一进去，它就 panic，测试才算通过。那种写法没有错，它教的是“函数会 panic 的时候怎么测”。这一节说另一件事。第 9 章定过一条规矩：预料之中的失败，交回 `Result`；bug 才 panic。用户把名字留空，是预料之中的事。按这条规矩，`greet` 更该交回 `Result`，而不是 panic。

函数换了做法，测试也跟着换：不用 `#[should_panic]`，直接检查它交回来的 `Result`。两种测试各自用在不同场合，本节最后有一张表。下面换一个更小的函数来看。它交回一个单词的第一个字母。

先看 JavaScript 的写法：

```js
// JavaScript —— 可以预见的失败：交回一个带 error 的对象，测试直接检查它
function firstLetter(word) {
  if (word === "") {
    return { error: "word must not be empty" };
  }
  return { value: word[0] };
}

test("rejects an empty word", () => {
  expect(firstLetter("")).toEqual({ error: "word must not be empty" });
});
```

上面这段 JavaScript 代码做的事：`firstLetter` 是“第一个字母”，`word` 是“单词”。`word === ""` 是判断单词是不是空的。`===` 是 JavaScript 里严格地“相等”，相当于 Rust 的 `==`。是空的，函数不抛异常，而是交回一个对象 `{ error: "…" }`。`error` 是“错误”，里面装着一句说明。`word must not be empty` 的意思是“单词不能为空”。不是空的，交回 `{ value: word[0] }`。`value` 是“值”，`word[0]` 是单词的第一个字母。测试只有一条断言。`toEqual` 是“逐项相等”：交回来的对象必须正好是 `{ error: "word must not be empty" }`。

Rust 里，这个“要么带着值、要么带着错误”的东西就是 `Result`。第 9 章讲过：

```rust
// Rust —— 可以预见的失败交回 Result
fn first_letter(word: &str) -> Result<char, String> {
    match word.chars().nth(0) {
        Some(letter) => Ok(letter),
        None => Err(String::from("word must not be empty")),
    }
}

fn main() {
    println!("{:?}", first_letter("rust"));   // Ok('r')
    println!("{:?}", first_letter(""));       // Err("word must not be empty")
}
```

上面这段 Rust 代码做的事：`chars().nth(0)` 是“从头数到第 0 个字符”，第 3 章讲过。它交回一个 `Option<char>`：有第一个字母就是 `Some(字母)`，没有就是 `None`。`match` 分两支。有，交回 `Ok(letter)`，`letter` 是“字母”。没有，交回 `Err(一句说明)`。`Result<char, String>` 的意思是：成功时装一个 `char`，失败时装一句 `String`。`main` 把两种结果各打印一次。`Ok('r')` 是“成功，里面是字母 r”。`'r'` 用单引号，是一个 `char`，第 3 章讲过。

现在写测试。`Result` 是一个普通的值，所以能直接放进 `assert_eq!`。在 `hello` 项目里做。先把前面那段（函数和 `main`）换进 `hello` 的 `src/main.rs`。再把下面这段接在 `main` 的后面。为了省地方，测试中间没空行，你想空一行也行：

```rust,ignore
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
```

两个测试各是一句声称。`finds_the_first_letter` 是“找到第一个字母”，`rejects_an_empty_word` 是“拒绝空单词”。第一句：“我声称 `first_letter("rust")` 交回来的是 `Ok('r')`。”第二句：“我声称空单词交回来的，是一个装着这句话的 `Err`。”运行 `cargo test`：

```text
running 2 tests
test tests::finds_the_first_letter ... ok
test tests::rejects_an_empty_word ... ok
```

哪一句不成立，报告里 `left` 是函数实际交回来的，`right` 是你写的期望。读法和这一章前面错误一的一样。

那什么时候才用 `#[should_panic]`？只用来测“程序出了毛病，必须崩溃”。比如规定“折扣只能是 0 到 100”，调用的人却传了 120。这不是用户会碰到的失败，是代码写错了。

这时在函数开头写一句 `assert!(rate <= 100, "rate must be between 0 and 100")`。`rate` 是“折扣”。`assert!` 你一直在测试里写。写在普通的函数里它也一样管用：条件不成立就 panic，并且带上你写的那句话。

测这样的函数，就用带 `expected` 的 `#[should_panic]`。练习一就是这样做的。两种场合的区别：

| | 预料之中的失败，比如名字留空 | 程序出了毛病，比如折扣传了 120 |
|---|---|---|
| 函数怎么办 | 交回 `Result` | 用 `assert!`，让它 panic |
| 测试怎么写 | 用 `assert_eq!` 检查 `Err` 里装的是什么 | 用 `#[should_panic(expected = "…")]` |

JavaScript 没有这条分界线。用户输入错了和程序员写错了都用 `throw`，所以 Jest 的 `toThrow` 两种都管。Rust 把它们分成了两种测试。

***

## 进阶（选读）：测试可能“因为错的原因”通过

读不懂可以先跳过。

`#[should_panic]` 不写 `expected`，任何 panic 都算通过。于是测试可能“因为错误的原因”通过。

下面这个函数和前面那一节的名字一样，也叫 `first_letter`，做法不一样。它交回的是 `char`，不是 `Result`。取不到字母，它不交回 `Err`，而是崩溃。作者的意思是：空单词必须拒绝，拒绝的办法就是崩溃。所以函数开头本该写一句 `assert!(word != "", "word must not be empty")`。`word != ""` 是“单词不是空的”。可是作者忘了写。碰巧的是，空单词一样会让它崩溃，因为一个字母都取不到，`unwrap()` 就 panic 了：

```rust
// Rust —— 这个测试会通过，但通过的原因是错的
fn first_letter(word: &str) -> char { word.chars().nth(0).unwrap() }   // 空单词时取不到字母，unwrap 就 panic
fn main() { println!("{}", first_letter("rust")); }   // r
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic]             // 没写 expected：任何 panic 都算通过
    fn empty_word_is_rejected() {
        first_letter("");
    }
}
```

上面这段 Rust 代码做的事：第 2 行的 `first_letter` 写在了一行里。它取出第一个字母交回去，交回去的类型是 `char`。`unwrap()` 第 6 章讲过：取得到就把值交给你，取不到就 panic。`empty_word_is_rejected` 是“空单词被拒绝”。`cargo test` 的报告是 `test tests::empty_word_is_rejected - should panic ... ok`。`- should panic` 是给这种测试做的记号。运行 `cargo test -- --nocapture` 再看一次，才看得到它为什么 panic：

```text
thread 'tests::empty_word_is_rejected' (…) panicked at src/main.rs:2:59:
called `Option::unwrap()` on a `None` value
```

第二行的意思是“对一个 `None` 用了 `unwrap()`”。真实的原因是“取不到东西，`unwrap()` 就崩溃了”。消息里一个字也没提到“空单词”。作者想要的原因是“单词是空的，所以拒绝”。可这个测试分不清这两种原因。它只听见“崩溃了”，就盖了合格章。以后要是有人把这个函数改好，让它遇到空单词时不再崩溃，这个测试反而会失败。而在改好之前，它一直在替一个有 bug 的函数作证。

还有两种失败也要认得。它们都是带 `expected` 的 `#[should_panic]` 测试才会碰到的：

- 函数该崩溃却没崩溃。报告里写着 `note: test did not panic as expected`，意思是“测试没有像期望的那样崩溃”。
- 崩溃了，可 `expected` 里那段文字和消息对不上，哪怕只差一个字母。报告里是下面三行：

```text
note: panic did not contain expected string
      panic message: "name must not be blank"
 expected substring: "name must not be empty"
```

`panic did not contain expected string` 是“崩溃的消息里没有那段期望的文字”。`panic message:` 后面是实际的消息。`expected substring:` 后面是你写的那段。一眼就能看出差在哪里：一个是 `blank`，一个是 `empty`。这两个词都是“空的”。

所以 `expected` 一定要写。更稳妥的做法是前面那一节说的：能预见的失败交回 `Result`，根本不用 `#[should_panic]`。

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

***

## 异步测试

> **📖 名词解释**（这一节用到的词）
> - **异步（async）**：发起一件事以后不站在原地干等，等它有结果了再回来处理。写成 `async fn` 的函数，要等它的结果时得写 `.await`。第 13.1 章讲过。
> - **运行时（runtime）**：负责推动异步任务往前走的“服务台”。Rust 的标准库不带，通常用 `tokio` 这个 crate。第 13.1 章讲过。
> - **`[dev-dependencies]`**：`Cargo.toml` 里的一栏，放只在开发和测试时才用到的 crate，对应 npm 的 `devDependencies`。第 8.1 章讲过。
> - **性质测试（property-based testing）**：不写死某几组输入，而是让程序随机生成很多输入去试；发现失败以后，再自动把输入缩小到能让它失败的最小一组。

一个 `async fn` 的测试方法也一样，只是属性换了：`#[tokio::test]` 给这个测试一个它自己的单线程运行时（`async` 和运行时是第 13.1 章讲过的）。要是整个项目只有测试才用得到 tokio，就把它写在 `[dev-dependencies]` 下面（第 8.1 章讲过），并带上 `features = ["macros", "rt-multi-thread"]`。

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

> 📌 **另请参阅：** [第 12.1 章 — 宏入门](ch12-1-macros-primer.md) 讲属性和 `#[cfg(test)]`；[第 10 章 — trait 和泛型](ch10-traits-and-generics.md) 更深入地讲 `dyn Trait`；[第 16.2 章 — Rust 工具生态](ch16-2-rust-tooling-ecosystem.md) 对比了这些工具。

***

## 进阶：两道练习

下面是练习一和练习二，用的都是这一章讲过的东西。两道题各建一个新项目。

<details>
<summary><strong>🏋️ 练习一：给一个函数补上测试</strong>（点击展开）</summary>

**挑战**：下面这个函数按百分比打折。它能用，可是还没有一个测试。把它抄进一个新项目，补上两个测试。最后再加一个用表的测试。

1. 看一眼终端的提示符。它的最后要是某个项目的名字，比如 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new discount` 创建项目，再 `cd discount` 进入它。下面的命令都在这个窗口里运行。
2. 抄代码之前，把输入法切到英文。按一下 Shift，或者点任务栏右下角的“中”，让它变成“英”。中文输入法打出来的括号、引号、分号，电脑不认。
3. 把 `src/main.rs` 换成下面三段接起来的样子，段和段中间空一行。第一段是现成的。第二段、第三段是骨架，把两处 `/* (1) */` 这样的空位换成真正的代码。`/*  */` 平时是注释的写法，这里当成留给你的空位。把 `/*`、`*/` 连同里面的字整个删掉，把代码写在那里。中文注释可以不打。

```rust
// Rust —— 第一段：题目给定，不用改
fn discounted(price: u32, rate: u32) -> u32 {
    assert!(rate <= 100, "rate must be between 0 and 100");   // 折扣超过 100：让它崩溃
    price * (100 - rate) / 100
}

fn main() {
    println!("{}", discounted(200, 25));   // 150
}
```

先认识几样东西，一样一条：

- `discounted` 是“打折”，`price` 是“原价”。
- `rate` 是“减掉的百分比”，写成 0 到 100 的数。平时说“打 25 折”是付原价的 25%。这里的 `rate` 不是那个意思。`rate` 是 25，就是每 100 元减 25 元。所以 200 元减掉 50 元，付 150 元。下面把这个 `rate` 叫“折扣”，记住它是减掉的那一部分。
- `u32` 是“只能装 0 和正数的整数”，第 3 章讲过。
- 第 4 行的 `price * (100 - rate) / 100`，是“原价乘以 100 减折扣，再除以 100”。`*` 是乘，`/` 是除。整数除法会把零头直接砍掉，第 3 章讲过。
- `rate must be between 0 and 100` 的意思是“折扣必须在 0 到 100 之间”。
- 第 3 行的 `assert!` 是前面“进阶：给返回 `Result` 的函数写测试”那一节说的那种用法。折扣超过 100 是调用的人写错了，让它崩溃。

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_the_discount() {
        /* (1) */        // discounted(200, 25) 的结果必须是 150
    }
```

第二段开了一个 `tests` 模块。`applies_the_discount` 是“打出折扣”。模块的花括号还没关，第三段接着它。第三段的 `refuses_a_rate_above_100` 是“拒绝超过 100 的折扣”，它顶上的 `#[should_panic(expected = "…")]` 已经写好了。最后的 `}` 把模块关上。

```rust,ignore
    #[test]
    #[should_panic(expected = "rate must be between 0 and 100")]
    fn refuses_a_rate_above_100() {
        /* (2) */        // 调用 discounted(200, 120)：它必须崩溃
    }
}
```

4. 提示，分两处：
   - **(1)** 写 `assert_eq!(discounted(200, 25), 150);`。和这一章开头的 `assert_eq!(add(2, 3), 5);` 是同一个样子。
   - **(2)** 想想这一章前面 `refuses_an_empty_name` 那个测试。它只做一件事：调用一次函数，不写 `assert_eq!`。这里照着做，调用一次 `discounted(200, 120)`。这一行自己写，写完再对照参考答案。
5. 运行 `cargo run`，应该打印 `150`。再运行 `cargo test`，两个测试都是 `ok`。第二个测试那一行多一个记号：`test tests::refuses_a_rate_above_100 - should panic ... ok`。
6. 再想一想：把第一段第 3 行的 `rate <= 100` 改成 `rate <= 1000`，运行 `cargo test`。哪个测试 `FAILED`？报告里有一行 `note: panic did not contain expected string`。它下面以 `panic message:` 开头的那一行写的是什么？看完改回来。
7. 再进一步：像这一章开头的 `adds_many_pairs` 那样，再加一个测试 `many_cases`。别忘了它顶上的 `#[test]`，刚在错误三学过。用一张表和一个 `for` 循环，一次检查三行数据。每行三个数依次是原价、折扣、折后价。自己编表之前，先选能整除的数，比如原价是 100 的倍数。除不尽的话，零头被砍掉，结果和你口算的对不上。断言后面跟一句消息，失败时打印出这一行的原价和折扣。写在模块里面、第一个测试的后面。

<details>
<summary>🔑 参考答案</summary>

(1) 那一行填 `assert_eq!(discounted(200, 25), 150);`。(2) 那一行填 `discounted(200, 120);`。

第 6 步：`refuses_a_rate_above_100` 失败了。第 3 行那句 `assert!` 虽然坏了，`1000` 以内它都放行，函数还是崩溃了。`100 - 120` 是负数，`u32` 装不下。一个数超出了类型能装的范围，这叫溢出，第 3 章讲过。平时 `cargo run`、`cargo test` 做出来的是调试构建，第 3 章讲过，调试构建里溢出会让程序停下来。可崩溃的消息换成了 `attempt to subtract with overflow`。`attempt` 是“尝试”，`subtract` 是“减”。`expected` 发现消息对不上，测试就失败了。这正是“进阶（选读）”那一节讲的道理。

第 7 步的 `many_cases` 是这样，放在 `applies_the_discount` 的后面。加上它，`cargo test` 报告 `running 3 tests`，三个都 `ok`：

```rust,ignore
    #[test]
    fn many_cases() {
        for (price, rate, result) in [(200, 0, 200), (100, 50, 50), (300, 10, 270)] {
            assert_eq!(discounted(price, rate), result, "price {price}, rate {rate}");
        }
    }
```

**关键要点**：`#[should_panic]` 一定要写 `expected`。函数因为别的原因崩溃时，测试才会报失败。一张表加一个 `for` 循环，能用一个测试检查很多组数据。

</details>
</details>

<details>
<summary><strong>🏋️ 练习二：给返回 `Result` 的函数写测试</strong>（点击展开）</summary>

**挑战**：写好了下面这个 `divide`（“相除”）。除数是 0 的时候，它不 panic，交回一个装着说明的 `Err`。给它补两个测试：一个查正常的情况，一个查除数是 0 的情况。

1. 看一眼提示符。它的最后要是某个项目的名字，比如 `discount` 或 `hello`，先输入 `cd ..`，回到上一级文件夹。然后用 `cargo new divide` 创建项目，再 `cd divide` 进入它。
2. 输入法保持在英文。把 `src/main.rs` 换成下面两段接起来的样子，中间空一行。第一段是现成的。第二段是骨架，把两处空位换成真正的代码。中文注释可以不打。

```rust
// Rust —— 第一段：题目给定，不用改
fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(a / b)
    }
}

fn main() {
    println!("{:?} {:?}", divide(10, 2), divide(1, 0));   // Ok(5) Err("cannot divide by zero")
}
```

`cannot divide by zero` 的意思是“不能除以 0”。`a / b` 是整数除法，第 3 章讲过：`10 / 2` 得 `5`，小数部分直接砍掉。`{:?}` 第 3 章讲过，它把 `Ok(5)` 整个打印出来。

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn divides_two_numbers() {
        /* (1) */        // divide(10, 2) 的结果必须是 Ok(5)
    }
    #[test]
    fn refuses_to_divide_by_zero() {
        /* (2) */        // divide(1, 0) 的结果必须是 Err(String::from("cannot divide by zero"))
    }
}
```

第二段是骨架。`divides_two_numbers` 是“两个数相除”，`refuses_to_divide_by_zero` 是“拒绝除以 0”。为了省地方，测试中间没空行，你想空一行也行。

3. 提示，分两处：
   - **(1)** 写 `assert_eq!(divide(10, 2), Ok(5));`。前面 `assert_eq!(first_letter("rust"), Ok('r'))` 是同一个样子。
   - **(2)** 想想前面 `rejects_an_empty_word` 那个测试的 `Err(…)` 那一边是怎么写的。这里照着写，`Err(` 里是 `String::from(一句说明)`，说明就是 `cannot divide by zero`。这一行自己写，写完对照参考答案。
4. 运行 `cargo run`，应该打印 `Ok(5) Err("cannot divide by zero")`。再运行 `cargo test`，两个测试都是 `ok`。
5. 再想一想：把 (1) 的 `Ok(5)` 改成 `Ok(6)`，运行 `cargo test`。报告里 `left:` 和 `right:` 各是什么？哪一边写错了？看完改回来。

<details>
<summary>🔑 参考答案</summary>

(1) 那一行填 `assert_eq!(divide(10, 2), Ok(5));`。(2) 那一行填 `assert_eq!(divide(1, 0), Err(String::from("cannot divide by zero")));`。

第 5 步：`left: Ok(5)` 是函数实际交回来的，`right: Ok(6)` 是你写的期望。函数没错，是期望写错了。这正是错误一说的：先看 `right` 对不对。

**关键要点**：交回 `Result` 的函数，测试直接用 `assert_eq!` 检查它。正常的情况对 `Ok(…)`，失败的情况对 `Err(…)`。不需要 `#[should_panic]`。

</details>
</details>

***
