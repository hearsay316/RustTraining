## Rust 和 C# 里的测试对比 {#testing-in-rust-vs-c}

> **你将学到什么：** Rust 自带的 `#[test]` 和 xUnit 比起来各是什么样；用 `rstest` 写参数化测试（它相当于 C# 的 `[Theory]`）；用 `proptest` 做属性测试；用 `mockall` 做模拟对象（mocking）；还有异步测试的写法。
>
> **难度：** 🟡 中级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **测试（test）**：一段专门用来检查别的代码写得对不对的小程序。
> - **xUnit**：C# 里很常用的一套测试库。
> - **参数化测试（parameterized test）**：同一套检查，换好几组数据各跑一遍。
> - **属性测试（property testing）**：不挑具体的数据，而是让工具自动编出大量输入，替你反复检查“不管输入是什么，某条规矩都成立”。
> - **模拟对象（mock）**：测试时顶替真东西上场的假对象。做这件事叫 mocking（做模拟）。
> - **异步测试（async test）**：被检查的代码要“等”（比如等网络回答），测试自己也得会等。

先打个比方。

> **💡 生活比喻**
> 写完数学作业，你会对着答案一题一题地核对：算出来的和答案一样，这题就算过；不一样，就圈出来重做。测试就是写给程序的“核对答案”：你写一小段程序，让被检查的代码算一遍，再和“本来应该得到的结果”比一比，一样就通过，不一样就报错。以后每改一次代码，就把所有测试重跑一遍，哪里改坏了马上能发现。
>
> 对应到程序里：一道题的核对是一个测试函数；“本来应该得到的结果”写在断言（assertion）里；C# 靠 xUnit 这个外部的测试库来做这件事，Rust 则把测试功能直接做进了语言和工具里。下面一项一项对比。

### 单元测试

先打个比方。

> **💡 生活比喻**
> 工厂做质检，不会只看整机能不能转，还会把零件一个个拿出来单独量：这颗螺丝的粗细对不对，那根轴的长短对不对。一次只查一个零件，哪个零件不合格，马上就知道是哪一个。
>
> 对应到程序里：零件是一个个函数（这里是加法函数 `add`）；每道零件检查工序是一个**单元测试**（unit test），也就是只检查一小块代码的测试。下面先看 C# 的写法，再看 Rust 的写法。

```csharp
// C# —— 用 xUnit 写的单元测试
using Xunit;

public class CalculatorTests
{
    [Fact]
    public void Add_ReturnsSum()
    {
        var calc = new Calculator();
        Assert.Equal(5, calc.Add(2, 3));
    }

    [Theory]
    [InlineData(1, 2, 3)]
    [InlineData(0, 0, 0)]
    [InlineData(-1, 1, 0)]
    public void Add_Theory(int a, int b, int expected)
    {
        Assert.Equal(expected, new Calculator().Add(a, b));
    }
}
```

这是 C# 用 xUnit 写的两个测试，都放在 `CalculatorTests` 这个类里。xUnit 是一个外部的测试库，用之前要先加进项目里。

> **📖 名词解释**
> - **`[Fact]`**：贴在 C# 方法上方的一个标签，意思是“这是一个测试，直接跑一遍”。Fact 是“事实”的意思。
> - **断言（assertion）**：一句“我断定……”的话，是测试里判断对不对的标准。`Assert.Equal(5, calc.Add(2, 3))` 断定：调用 `Add(2, 3)` 算出来的值，和前一个值 5 相等。相等，测试通过；不相等，测试失败。
> - **`[Theory]`**：也是贴在方法上方的标签，意思是“这是一个可以换数据来跑的测试”。它下面每一行 `[InlineData(...)]` 是一组数据，依次填进方法的三个参数 `a`、`b`、`expected`。写了几行，这个测试就跑几遍。这种测试叫参数化测试，下一节细讲。

Rust 这边不需要另装测试库。下面是 Rust 的写法。

```rust
// Rust —— 自带的测试功能，不需要外部框架
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]  // 只有在跑 cargo test 时才会被编译
mod tests {
    use super::*;  // 把上一层模块里的东西拿进来用

    #[test]
    fn add_returns_sum() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn add_negative_numbers() {
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    #[should_panic(expected = "overflow")]
    fn add_overflow_panics() {
        let _ = add(i32::MAX, 1); // 在调试模式（debug）下会 panic
    }
}
```

要点逐个看：

- 被测的代码是 `pub fn add(a: i32, b: i32) -> i32 { a + b }`：一个加法函数，收下两个 `i32` 整数，交回它们的和。
- 测试写在一个名叫 `tests` 的**模块**（module）里。模块是把一组代码装在一起的小盒子。模块上方的 `#[cfg(test)]` 是一个属性（attribute，写在 `#[]` 里、贴在代码上方的标签），意思是**条件编译**（conditional compilation）：只有在跑 `cargo test` 时，这个模块才会被编译进去。
- `use super::*;` 的意思是“把上一层（也就是外面被测的代码）里的东西全部拿进来用”，所以测试里可以直接写 `add(...)`。
- `#[test]` 贴在哪个函数上，哪个函数就是一个测试。`assert_eq!(add(2, 3), 5);` 断定 `add(2, 3)` 的结果是 5：是，就通过；不是，测试就失败，并打印出两个值有什么不同。第二个测试 `add_negative_numbers` 查的是负数：`add(-1, 1)` 应该是 0。
- `#[should_panic(expected = "overflow")]` 把意思反过来了：这个测试要求函数**必须出错**。`i32::MAX` 是 `i32` 能装下的最大的整数，它再加 1 就“装不下”了，这叫溢出（overflow）。在调试模式（debug mode，开发和测试时用的编译方式；跑 `cargo test` 时默认就是这种模式）下，这种溢出会让程序 panic（出错崩溃），崩溃信息里带着 overflow 这个词，和括号里要求的一样，所以这个测试反而通过。前面的 `let _ =` 的意思是“算出来的结果不要了”。

### 参数化测试（就像 C# 的 `[Theory]`）

先打个比方。

> **💡 生活比喻**
> 数学老师想确认一种题型学生会不会做，不会只出同一道题，而是把题目里的数字换上好几组：“3 + 5”“7 + 0”“0 + 0”，每组题的解法一模一样。老师只需要写一遍“怎样判断做对了”，要代进去的数字列在一张表上，由别人一组一组代进去各做一遍。
>
> 对应到程序里：“怎样判断做对了”是下面这个测试函数，只写一次；那张数字表是代码里的 `#[case(...)]` 行；替你一组一组代进去各跑一遍的，是 `rstest` 这个 crate（包）。

```rust
// 参数化测试要用 rstest 这个 crate
use rstest::rstest;

#[rstest]
#[case(1, 2, 3)]
#[case(0, 0, 0)]
#[case(-1, 1, 0)]
fn test_add(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
    assert_eq!(add(a, b), expected);
}

// 夹具（fixture）—— 就像测试里事先做准备的方法
#[rstest]
fn test_with_fixture(#[values(1, 2, 3)] x: i32) {
    assert!(x > 0);
}
```

`rstest` 不是 Rust 自带的，是一个要另外加进依赖里的 crate（包）。加好以后，写法和 C# 的 `[Theory]` 很像：

- `#[rstest]` 贴在函数上，说明这是一个参数化测试。它下面的三行 `#[case(1, 2, 3)]`、`#[case(0, 0, 0)]`、`#[case(-1, 1, 0)]` 是三组数据，相当于 C# 的三行 `[InlineData(...)]`。
- 函数的三个参数 `a`、`b`、`expected` 都带着 `#[case]`。每一组数据按顺序填进这三个参数，测试就跑一遍。所以这个测试一共跑三遍：`add(1, 2)` 是不是 3，`add(0, 0)` 是不是 0，`add(-1, 1)` 是不是 0。
- 第二个测试 `test_with_fixture` 用的是 `#[values(1, 2, 3)]`：参数 `x` 会依次取 1、2、3 这三个值，每取一个值，测试就跑一遍，一共三遍，每一遍都断言 `x > 0`。代码注释把它叫作夹具（fixture）——为了跑测试而提前准备好的一套东西（这里是提前准备好的几个数值），相当于 C# 测试类里事先准备数据的方法。

### 断言的对比

下面这张表，左边是 C#（用 xUnit）的断言写法，中间是 Rust 里对应的写法，右边是说明。断言（assertion）就是一句“我断定……”的话，是测试里判断对不对的标准。

| C#（xUnit） | Rust | 说明 |
|-------------|------|-------|
| `Assert.Equal(expected, actual)` | `assert_eq!(expected, actual)` | 失败时会打印出两边的差异（diff） |
| `Assert.NotEqual(a, b)` | `assert_ne!(a, b)` | |
| `Assert.True(condition)` | `assert!(condition)` | |
| `Assert.Contains("sub", str)` | `assert!(str.contains("sub"))` | |
| `Assert.Throws<T>(() => ...)` | `#[should_panic]` | 或者用 `std::panic::catch_unwind` |
| `Assert.Null(obj)` | `assert!(option.is_none())` | Rust 没有 null——改用 `Option` |

> **📖 名词解释**
> - **`Assert.Equal`、`Assert.NotEqual`、`Assert.True`、`Assert.Contains`**：分别断定“相等”“不相等”“条件成立”“包含某段文字”。
> - **`assert_eq!`、`assert_ne!`、`assert!`**：Rust 的三种断言。名字末尾带 `!` 的这种写法叫宏（macro）：会写代码的代码，像印章，编译之前替你盖出一模一样的一段代码。`assert_eq!(a, b)` 断定 a 和 b 相等；`assert_ne!(a, b)` 断定它们不相等（ne 是 not equal 的缩写）；其余的写成一个条件交给 `assert!(condition)`，比如 `assert!(str.contains("sub"))` 断定 str 里包含 `"sub"`。
> - **`Assert.Throws<T>(() => ...)`**：断定括号里那段代码会抛出 T 类型的异常（exception，C# 报错的一种办法：函数不返回结果，而是把错误“抛”出来）。Rust 没有这种异常，对应的做法是给测试贴上 `#[should_panic]`，要求它 panic（出错崩溃）；想自己接住这个崩溃、做更细的检查，可以用标准库里的 `std::panic::catch_unwind`。
> - **`Assert.Null(obj)`**：断定 obj 是 null（“什么都没有”）。Rust 里没有 null，表示“可能有、也可能没有”要用 `Option` 盒子：有是 `Some`，没有是 `None`。所以对应的断言是 `assert!(option.is_none())`，断定盒子里是空的。

### 测试怎样组织

下面是一个 crate 的文件夹结构图，画的是各种测试文件分别放在哪里。代码块里的 `#` 注释是英文，代码块不能改，中文意思写在图后面。

```text
my_crate/
├── src/
│   ├── lib.rs          # Unit tests in #[cfg(test)] mod tests { }
│   └── parser.rs       # Each module can have its own test module
├── tests/              # Integration tests (each file is a separate crate)
│   ├── parser_test.rs  # Tests the public API as an external consumer
│   └── api_test.rs
└── benches/            # Benchmarks (with criterion crate)
    └── my_benchmark.rs
```

注释的中文意思：

- `src/lib.rs`：单元测试写在 `#[cfg(test)] mod tests { }` 里面。
- `src/parser.rs`：每个模块都可以有自己的测试模块。
- `tests/`：集成测试（integration test）放在这里，每个文件都是一个单独的 crate。集成测试是把各部分拼在一起、从外面做的检查，本章最后一节细讲。
- `tests/parser_test.rs`：像一个外来的使用者那样，去测试公开的 API。公开 API（public API）就是你的库允许外人使用的那部分东西，也就是标了 `pub` 的函数、类型等。
- `tests/api_test.rs`：另一个集成测试文件。
- `benches/`：基准测试（benchmark，给代码计时，看它跑得有多快）放在这里，用的是 `criterion` 这个 crate；`my_benchmark.rs` 是基准测试文件。

```rust
// tests/parser_test.rs —— 集成测试
// 只能访问公开的 API（就像从程序集外面做测试一样）
use my_crate::parser;

#[test]
fn test_parse_valid_input() {
    let result = parser::parse("valid input");
    assert!(result.is_ok());
}
```

这是一个集成测试文件。第一行 `use my_crate::parser;` 只能把 `my_crate` 里公开的东西拿进来用。注释里说的程序集（assembly），是 C# 编译出来的一个文件（第 8 章讲过）；这个测试就像站在程序集外面、只能用公开的东西的人一样。测试调用 `parser::parse("valid input")` 去解析一段文字。`parse` 交回一个 `Result`（成功是 `Ok`，失败是 `Err`），`result.is_ok()` 是在问“成功了吗？”，断言的答案是“成功”。

### 异步测试

先打个比方。

> **💡 生活比喻**
> 老师收作业时，有个学生说：“我得去图书馆查一个数据才能写完。”老师不会站在他旁边干等，而是说：“好了叫我。”然后先去收别人的作业。
>
> 对应到程序里：这个学生是一件要“等结果”的事，这种做法叫**异步（async）**：发起之后不站在原地干等，等有结果了再回来处理。去图书馆查数据、等它做完，是代码里的 `.await`；负责招呼这些等待、到时候回来接着处理的服务台，叫**运行时（runtime）**，这里用的是 tokio。

```csharp
// C# —— 用 xUnit 写的异步测试
[Fact]
public async Task GetUser_ReturnsUser()
{
    var service = new UserService();
    var user = await service.GetUserAsync(1);
    Assert.Equal("Alice", user.Name);
}
```

```rust
// Rust —— 用 tokio 写的异步测试
#[tokio::test]
async fn get_user_returns_user() {
    let service = UserService::new();
    let user = service.get_user(1).await.unwrap();
    assert_eq!(user.name, "Alice");
}
```

两边做的是同一件事：向 `UserService` 要编号为 1 的用户，等它把用户交回来，再核对用户的名字是不是 Alice。

- C# 这边，测试方法标着 `async`，返回类型是 `Task`（代表一件将来才会做完的事）。`await service.GetUserAsync(1)` 的意思是：发起“取 1 号用户”这件事，等它做完再往下走。测试方法本身也一件要等的事，xUnit 会等它做完，再判定测试通不通过。
- Rust 这边，把 `#[test]` 换成了 `#[tokio::test]`。它的意思是：这仍然是一个测试，但函数是 `async` 的；tokio 会先为这个测试把运行时准备好，测试里的 `.await` 才有用武之地。`service.get_user(1).await` 等到用户交回来；`.unwrap()` 把结果盒子打开：成功就取出里面的用户，失败就 panic。

### 用 mockall 做模拟对象

先打个比方。

> **💡 生活比喻**
> 拍电影时，危险的镜头不会真让明星去冒险，而是请替身演员穿上同一套戏服、照着同一份剧本把动作演完。导演在乎的只是“剧本上的动作有人演到了”，不在乎站在镜头前的是谁。
>
> 对应到程序里：剧本是 trait `UserRepo`（trait 是“能力清单”，这里规定的事是“按编号找用户”）；明星是真的“用户仓库”，比如真的去数据库里查；替身是 `MockUserRepo`，它按你事先教好的台词回答；导演是被测的 `UserService`，它只照剧本要人办事，所以真身和替身都能上场。

```rust
use mockall::automock;

#[automock]                         // 自动生成 MockUserRepo 结构体
trait UserRepo {
    fn find_by_id(&self, id: u32) -> Option<User>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_returns_user_from_repo() {
        let mut mock = MockUserRepo::new();
        mock.expect_find_by_id()
            .with(mockall::predicate::eq(1))
            .returning(|_| Some(User { name: "Alice".into() }));

        let service = UserService::new(mock);
        let user = service.get_user(1).unwrap();
        assert_eq!(user.name, "Alice");
    }
}
```

模拟对象（mock）是测试时顶替真东西上场的假对象：它不去碰真的数据库、网络或文件，只按你事先安排好的内容回答。`mockall` 就是 Rust 里做这件事的 crate。上面的 Rust 代码这样做：

- `#[automock]` 贴在 trait `UserRepo` 上，`mockall` 就自动生成一个叫 `MockUserRepo` 的替身结构体（名字就是把 trait 名前面加上 Mock）。
- 测试里，`MockUserRepo::new()` 造出一个替身，然后教台词：`mock.expect_find_by_id()` 说“待会儿会有人来调用 `find_by_id`”；`.with(mockall::predicate::eq(1))` 说“传进来的编号是 1”；`.returning(|_| Some(User { name: "Alice".into() }))` 说“到时候就回答：有一个用户，名字叫 Alice”。`.returning(...)` 括号里是一个闭包（closure，可以存起来、以后再调用的小函数），`|_|` 表示“不关心传进来的参数”。
- 接着正式上场：`UserService::new(mock)` 造出一个用这个替身的 `UserService`，调用 `service.get_user(1)`，断言拿到的用户名字是 Alice。整个过程没有碰任何真的仓库。

下面是 C# 用 Moq 写的等价代码。Moq 是 C# 里做模拟对象的库。

```csharp
// C# —— 用 Moq 写的等价代码
var mock = new Mock<IUserRepo>();
mock.Setup(r => r.FindById(1)).Returns(new User { Name = "Alice" });
var service = new UserService(mock.Object);
Assert.Equal("Alice", service.GetUser(1).Name);
```

`new Mock<IUserRepo>()` 造出一个替身；`mock.Setup(r => r.FindById(1)).Returns(new User { Name = "Alice" })` 教台词：“有人调用 `FindById(1)`，就回答一个名叫 Alice 的用户”；`mock.Object` 是这个替身本身。把它交给 `UserService`，然后核对 `service.GetUser(1).Name` 是不是 Alice。

<details>
<summary><strong>🏋️ 练习：写一套全面的测试</strong>（点击展开）</summary>

**挑战**：给出下面这个函数，请写出测试，覆盖这几类输入：正常情况（happy path，指一切按最普通、最顺利的方式进行的输入）、空输入、带数字的字符串，还有 Unicode（一套给世界上各种文字的字符统一编号的标准，`é` 这样的字母也在里面）。

```rust
pub fn title_case(input: &str) -> String {
    input.split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str().to_lowercase()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
```

这个 `title_case` 函数接收一段文字，把每个单词的首字母变成大写、其余字母变成小写，再用一个空格把单词连起来。

<details>
<summary>🔑 参考答案</summary>

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn happy_path() {
        assert_eq!(title_case("hello world"), "Hello World");
    }

    #[test]
    fn empty_input() {
        assert_eq!(title_case(""), "");
    }

    #[test]
    fn single_word() {
        assert_eq!(title_case("rust"), "Rust");
    }

    #[test]
    fn already_title_case() {
        assert_eq!(title_case("Hello World"), "Hello World");
    }

    #[test]
    fn all_caps() {
        assert_eq!(title_case("HELLO WORLD"), "Hello World");
    }

    #[test]
    fn extra_whitespace() {
        // split_whitespace 能处理好连续多个空格
        assert_eq!(title_case("  hello   world  "), "Hello World");
    }

    #[test]
    fn unicode() {
        assert_eq!(title_case("café résumé"), "Café Résumé");
    }

    #[test]
    fn numeric_words() {
        assert_eq!(title_case("hello 42 world"), "Hello 42 World");
    }
}
```

参考答案写了 8 个测试。题目要求的四类都在里面：`happy_path` 是正常情况（`"hello world"` 应该变成 `"Hello World"`）；`empty_input` 是空输入；`numeric_words` 是带数字的字符串（`"hello 42 world"` 应该变成 `"Hello 42 World"`）；`unicode` 是 Unicode（`"café résumé"` 应该变成 `"Café Résumé"`）。另外还多测了几种容易出错的情况：只有一个词、本来就已经是首字母大写的、全是 大写的，以及单词之间夹着多个空格的。

**关键要点**：Rust 自带的测试框架能满足大部分单元测试的需要。参数化测试用 `rstest`，模拟对象用 `mockall`——用不着像 xUnit 那样一整套庞大的测试框架。

</details>
</details>


<!-- ch14a.1: Property Testing with proptest -->
## 属性测试：大规模地证明代码是对的 {#property-testing-proving-correctness-at-scale}

先打个比方。

> **💡 生活比喻**
> 想确认同学真的懂“任何数乘 0 都等于 0”，只考他三个固定的数是不够的。更好的办法是请一台“出题机”随便报数让他算：0、1、负数、特别大的数……一旦他算错，出题机还会把那道错题一点一点变简单，直到找到最短的一道、也一样会算错的题，让人一眼看出问题出在哪。
>
> 对应到程序里：那条永远该成立的规矩是**属性**（property）；出题机是 `proptest` 这样的测试框架，它负责随机编出输入；把错题变简单，叫缩小（shrinking）。

用过 **FsCheck** 的 C# 开发者会一眼认出这种测试：它叫**属性测试**（property-based testing）。你不用一个一个地写具体的测试用例，而是描述一条*属性*——一条必须对**所有可能的输入**都成立的规矩；然后由框架（framework，别人写好的一整套工具）生成成千上万个随机的输入，想方设法找出能让这条规矩不成立的输入。FsCheck 是 C# 里做属性测试的库；Rust 这边对应的是 `proptest`。

### 为什么属性测试很重要

下面两边测的是同一件事：一个列表翻转两次，应该变回原样。先看 C# 手写的单元测试，再看 `proptest` 的做法。

```csharp
// C# —— 手写的单元测试只检查几个具体的情况
[Fact]
public void Reverse_Twice_Returns_Original()
{
    var list = new List<int> { 1, 2, 3 };
    list.Reverse();
    list.Reverse();
    Assert.Equal(new[] { 1, 2, 3 }, list);
}
// 可是空列表呢？只有一个元素的列表呢？10,000 个元素的列表呢？带负数的列表呢？
// 那你就得手写几十个测试用例。
```

C# 这个测试只查了一种情况：列表里是 1、2、3。翻转两次以后，它还是 1、2、3。可是注释里的问题就来了：空列表、只有一个元素的列表、10,000 个元素的列表、带负数的列表呢？每多查一种情况，就得再手写一个测试。

```rust
// Rust —— proptest 会自动生成成千上万个输入
use proptest::prelude::*;

fn reverse<T: Clone>(v: &[T]) -> Vec<T> {
    v.iter().rev().cloned().collect()
}

proptest! {
    #[test]
    fn reverse_twice_is_identity(ref v in prop::collection::vec(any::<i32>(), 0..1000)) {
        let reversed_twice = reverse(&reverse(v));
        prop_assert_eq!(v, &reversed_twice);
    }
    // proptest 会用几百个随机的 Vec<i32> 值来跑这个测试：
    // 比如 []、[0]、[i32::MIN, i32::MAX]、[42; 999]，还有各种随机的序列……
    // 如果测试失败了，它还会把输入“缩小”（SHRINK）到能让测试失败的最小的那一个！
}
```

Rust 这边只写了一个测试，随机数据全交给 `proptest`：

- `use proptest::prelude::*;`：把 `proptest` 预先准备好的一包常用东西都拿进来用。
- `reverse` 是被测的函数：收下一个列表，交回一个翻转顺序后的新列表。它是泛型函数（带“空格”的代码模板），`T: Clone` 的意思是“填进来的类型要会复制自己”。
- `proptest! { ... }` 是 `proptest` 提供的宏，里面的 `#[test]` 函数就是属性测试。
- 括号里的 `ref v in prop::collection::vec(any::<i32>(), 0..1000)` 是出题规则：`v` 是一个随机生成的 `Vec<i32>` 列表，长度在 0 到 999 之间，里面每个数都是随机的 `i32`。
- 测试正文断定：`v` 翻转两次以后，和原来一模一样。`prop_assert_eq!` 是 `proptest` 版的“断定相等”。

注释里问的那些情况，现在不用一个个手写：列表是空的、只有一个元素、带负数、特别长，都可能被随机抽到，一次就都查了。注释里列的 `[]`、`[0]`、`[i32::MIN, i32::MAX]`、`[42; 999]` 就是可能抽到的例子：空列表、只有一个 0 的列表、装着 `i32` 最小值和最大值的列表、999 个 42 组成的列表。

最要紧的是最后一条注释说的缩小（shrinking）：万一某一次测试失败了，`proptest` 会试着把出错的输入一点一点变小（列表变短、数字变小），每变一次就再跑一次，直到找到一个再怎么简化也还是会失败的最小的输入，最后报告给你。

### 开始使用 proptest

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1.4"
```

要做的只有一件事：在 `Cargo.toml` 里加上这段。`[dev-dependencies]` 这一栏放的是开发依赖（第 8 章讲过），只在编译测试、示例和基准测试时才用得到。`proptest = "1.4"` 的意思是：要用 `1.4` 系列的 `proptest`。

### C# 开发者常用的几种写法

下面的代码一口气展示了属性测试的四种常见写法，每一种上面都有一行带编号的注释。

```rust
use proptest::prelude::*;

// 1. 往返属性：序列化 → 反序列化 = 和原来一模一样
// （就像测试 JsonSerializer.Serialize → Deserialize 一样）
proptest! {
    #[test]
    fn json_roundtrip(name in "[a-zA-Z]{1,50}", age in 0u32..150) {
        let user = User { name: name.clone(), age };
        let json = serde_json::to_string(&user).unwrap();
        let parsed: User = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(user, parsed);
    }
}

// 2. 不变性质：输出永远满足某个条件
proptest! {
    #[test]
    fn sort_output_is_sorted(ref v in prop::collection::vec(any::<i32>(), 0..500)) {
        let mut sorted = v.clone();
        sorted.sort();
        // 每一对相邻的元素都必须是有序的
        for window in sorted.windows(2) {
            prop_assert!(window[0] <= window[1]);
        }
    }
}

// 3. 参照属性（oracle）：比较两个实现
proptest! {
    #[test]
    fn fast_path_matches_slow_path(input in "[0-9a-f]{1,100}") {
        let result_fast = parse_hex_fast(&input);
        let result_slow = parse_hex_slow(&input);
        prop_assert_eq!(result_fast, result_slow);
    }
}

// 4. 自定义策略：生成特定领域专用的测试数据
fn valid_email() -> impl Strategy<Value = String> {
    ("[a-z]{1,20}", "[a-z]{1,10}", prop::sample::select(vec!["com", "org", "io"]))
        .prop_map(|(user, domain, tld)| format!("{}@{}.{}", user, domain, tld))
}

proptest! {
    #[test]
    fn email_parsing_accepts_valid_emails(email in valid_email()) {
        let result = Email::new(&email);
        prop_assert!(result.is_ok(), "Failed to parse: {}", email);
    }
}
```

> **📖 名词解释**
> - **策略（strategy）**：就是上面说的“出题规则”，它规定随机输入长什么样。
> - **正则表达式（regular expression）**：一种描述“文字长什么样”的写法。`"[a-zA-Z]{1,50}"` 的意思是 1 到 50 个英文字母；`"[0-9a-f]{1,100}"` 的意思是 1 到 100 个字符，每个都是 0 到 9 的数字或者 a 到 f 的字母（这种写法表示的是十六进制的文字，十六进制是逢 16 进一的记数法，用 0 到 9 和 a 到 f 这 16 个字符）。
> - **序列化和反序列化**：把程序里的数据打包成文字，叫序列化；把文字拆包还原成数据，叫反序列化。JSON 是一种通用的用文字写数据的格式。
> - **`prop_assert_eq!` 和 `prop_assert!`**：`proptest` 版的断言。断言失败时，它们会把“这个输入不满足属性”报告给 `proptest`，`proptest` 才能接着把这个输入缩小。

四种写法逐个看：

1. **往返属性**：东西打包一次、再拆包一次，应该和原来一模一样。测试 `json_roundtrip` 的括号里是两条出题规则：`name in "[a-zA-Z]{1,50}"` 是 1 到 50 个英文字母，`age in 0u32..150` 是 0 到 149 之间的一个整数（不含 150）。测试拿它们造出一个 `User`，用 `serde_json::to_string` 序列化成 JSON 文字，再用 `serde_json::from_str` 反序列化回 `User`，最后断言得到的和原来相等。注释里说的 `JsonSerializer.Serialize → Deserialize`，就是 C# 里“存成 JSON、再读回来”的对应做法。
2. **不变性质**：不管输入是什么，输出一定满足某个条件。测试 `sort_output_is_sorted` 生成一个随机列表（长度在 0 到 499 之间），复制一份并排序，然后检查每一对相邻的元素：前一个不能大于后一个。`sorted.windows(2)` 的意思是“每次从列表里取出相邻的两个元素”。
3. **参照属性**：拿一个信得过的“标准答案”来对照，这个标准答案就叫 oracle（本意是“神谕”，这里指“裁判”）。`parse_hex_fast` 和 `parse_hex_slow` 是同一件工作的两种写法：一个快、一个慢。测试断定：随便给一段十六进制的文字（`"[0-9a-f]{1,100}"`），两个实现算出的结果都一样。
4. **自定义策略**：自己写出题规则，生成特定领域专用的数据。`valid_email()` 是一条自己写的策略，它把三条小规则拼起来：用户名是 1 到 20 个小写字母，域名是 1 到 10 个小写字母，最后一部分从 `"com"`、`"org"`、`"io"` 三个里随机挑一个（`prop::sample::select`）；再用 `.prop_map(...)` 把这三段拼成一个邮箱地址，比如 `ab@cd.org`。最后一个测试就用这条策略生成各种合法的邮箱，断言 `Email::new` 都能解析成功（`result.is_ok()`）；要是失败，错误信息会带上那个没解析成功的邮箱。

### proptest 和 FsCheck 的对比

下表是两种属性测试工具的逐项对比：中间是 C# 的 FsCheck，右边是 Rust 的 `proptest`。

| 功能 | C# 的 FsCheck | Rust 的 proptest |
|---------|-----------|---------------|
| 随机生成输入 | `Arb.Generate<T>()` | `any::<T>()` |
| 自定义生成器 | `Arb.Register<T>()` | `impl Strategy<Value = T>` |
| 失败时缩小输入 | 自动 | 自动 |
| 字符串的样式 | 要手写 | 写成 `"[regex]"` 这样的策略 |
| 生成集合 | `Gen.ListOf` | `prop::collection::vec(strategy, range)` |
| 把几个生成器组合起来 | `Gen.Select` | `.prop_map()`、`.prop_flat_map()` |
| 配置（跑多少个用例） | `Config.MaxTest` | 在 `proptest!` 块里面写 `#![proptest_config(ProptestConfig::with_cases(10000))]` |

> **📖 名词解释**
> - **生成器（generator）**：负责“编出随机输入”的那部分代码。`Arb.Generate<T>()` 和 `any::<T>()` 都是让工具随机生成一个 T 类型的值。
> - **自定义生成器**：教你自己的类型该怎么随机生成。FsCheck 里是登记一下（`Arb.Register<T>()`）；`proptest` 里是给自己的类型实现 `Strategy` 这个 trait（能力清单）。
> - **缩小（shrinking）**：测试失败时，工具自动把出错的输入一点一点变小，找出最小的还会出错的输入。两边都是自动的。
> - **`Gen.ListOf` 和 `prop::collection::vec(strategy, range)`**：生成一整串值。`proptest` 这边要说明两件事：每个元素按什么规则生成（strategy），以及这一串有多长（range，范围）。
> - **`Gen.Select`、`.prop_map()` 和 `.prop_flat_map()`**：把几个生成器拼起来，造出更复杂的数据。上面 `valid_email()` 里的 `.prop_map(...)` 就是一种。
> - **`Config.MaxTest` 和 `ProptestConfig::with_cases(10000)`**：规定每个属性测试要试多少个用例。表里写的是 10000 个。

### 什么时候用属性测试，什么时候用单元测试

| 该用**单元测试**的情况 | 该用 **proptest** 的情况 |
|------------------------|----------------------|
| 检查具体的边界情况 | 验证一条不变性质对所有输入都成立 |
| 检查错误信息和错误码 | 检查往返属性（解析 ↔ 格式化） |
| 集成测试、模拟对象测试 | 比较两个实现 |
| 行为取决于具体的数值 | “对所有 X，属性 P 都成立” |

> **📖 名词解释**
> - **边界情况（edge case）**：最极端、最容易漏掉的输入，比如空列表、只有一个元素的列表、0 或负数。
> - **不变性质（invariant）**：不管输入怎么变，永远成立的那条规矩。
> - **往返属性（解析 ↔ 格式化）**：把数据转成文字叫格式化，把文字转回数据叫解析；转过去再转回来，应该得到原来的数据。

---

## 集成测试：`tests/` 文件夹

先打个比方。

> **💡 生活比喻**
> 工厂里有两种检查。一种是工人检查自己做的零件，想量哪里就量哪里，连内部构造都能看；另一种是把整机装好，交给一位顾客照着说明书试用。他只能按外壳上的按钮，打不开机器看内部。顾客要是找不到自己想用的按钮，就说明这台机器“对外的脸”没设计好。
>
> 对应到程序里：工人是单元测试；顾客是集成测试：把各部分拼在一起，从外面检查它们合起来能不能正常工作；外壳上的按钮，是你的库的**公开 API**。

单元测试住在 `src/` 里面，带着 `#[cfg(test)]`。集成测试住在一个单独的 `tests/` 文件夹里，测的是你的 crate 的**公开 API**——就像 C# 的集成测试把项目当成一个外部的程序集来引用一样。

```
my_crate/
├── src/
│   ├── lib.rs          // public API
│   └── internal.rs     // private implementation
├── tests/
│   ├── smoke.rs        // each file is a separate test binary
│   ├── api_tests.rs
│   └── common/
│       └── mod.rs      // shared test helpers
└── Cargo.toml
```

这是一个 crate 的文件夹结构。代码块没有语言标记，一个字符都不能改，所以里面的 `//` 注释还是英文，这里用中文说一遍：

- `src/lib.rs`：公开的 API。
- `src/internal.rs`：私有的实现。
- `tests/smoke.rs`：每个文件都是一个单独的测试程序（test binary）。
- `tests/api_tests.rs`：另一个测试文件。
- `tests/common/mod.rs`：共用的测试辅助代码。

### 写集成测试

`tests/` 里的每一个文件都会被单独编译成一个 crate，这个 crate 依赖于你的库：

```rust
// tests/smoke.rs —— 只能访问 my_crate 里标了 pub 的东西
use my_crate::{process_order, Order, OrderResult};

#[test]
fn process_valid_order_returns_confirmation() {
    let order = Order::new("SKU-001", 3);
    let result = process_order(order);
    assert!(matches!(result, OrderResult::Confirmed { .. }));
}
```

第一行 `use my_crate::{process_order, Order, OrderResult};` 用大括号一次拿出三样公开的东西：一个函数、两个类型。测试里，`Order::new("SKU-001", 3)` 造出一张订单，带着 `"SKU-001"` 和数字 3 两条信息；`process_order(order)` 去处理它，交回一个 `OrderResult`。`matches!(result, OrderResult::Confirmed { .. })` 是在问：“result 是不是 `Confirmed`（已确认）这一种情况？”`{ .. }` 的意思是“里面还带着别的字段，但我们不关心”。断言的答案是“是”。

### 共用的测试辅助代码

把共用的准备代码放进 `tests/common/mod.rs`（不要写成 `tests/common.rs`，那样它会被当成一个单独的测试文件）：

```rust
// tests/common/mod.rs
use my_crate::Config;

pub fn test_config() -> Config {
    Config::builder()
        .database_url("sqlite::memory:")
        .build()
        .expect("test config must be valid")
}
```

这是 `tests/common/mod.rs`。`test_config()` 是一个辅助函数：它用建造者（builder，第 5 章讲过的建造者模式）造出一份测试用的配置，数据库地址是 `"sqlite::memory:"`，指的是一个只存在内存里、不写进文件的 SQLite 数据库。最后的 `.expect("test config must be valid")` 的意思是：配置造出来了，就把它取出来；造不出来，就 panic，并显示括号里的那句提示（“测试配置必须有效”）。

```rust
// tests/api_tests.rs
mod common;

use my_crate::App;

#[test]
fn app_starts_with_test_config() {
    let config = common::test_config();
    let app = App::new(config);
    assert!(app.is_healthy());
}
```

这是 `tests/api_tests.rs`。第一行 `mod common;` 的意思是“把 `common` 这个模块拿进来”，也就是把 `tests/common/mod.rs` 里的内容接上；有了这一行，才能调用 `common::test_config()`。测试拿到这份配置，用 `App::new(config)` 造出应用，再用 `app.is_healthy()` 断言应用的状态是健康的。

### 只跑某一类测试

```bash
cargo test                  # run all tests (unit + integration)
cargo test --lib            # unit tests only (like dotnet test --filter Category=Unit)
cargo test --test smoke     # run only tests/smoke.rs
cargo test --test api_tests # run only tests/api_tests.rs
```

`#` 后面是说明每条命令做什么的英文注释，代码块不能改，中文意思写在这里：

- `cargo test`：跑所有测试（单元测试 + 集成测试）。
- `cargo test --lib`：只跑单元测试（相当于 C# 的 `dotnet test --filter Category=Unit`）。
- `cargo test --test smoke`：只跑 `tests/smoke.rs`。
- `cargo test --test api_tests`：只跑 `tests/api_tests.rs`。

**和 C# 的关键区别**：集成测试文件只能访问你 crate 里 `pub` 的 API。私有（private）的函数是看不见的——这就逼着你通过公开的接口去做测试，而这一般来说是更好的测试设计。

***
