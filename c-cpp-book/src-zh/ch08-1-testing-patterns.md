## 写给 C++ 程序员的测试写法

> **你将学到什么：** Rust 自带的测试框架——`#[test]`、`#[should_panic]`、返回 `Result` 的测试、准备测试数据的 builder（建造者）写法、基于 trait 的 mock（替身）、用 `proptest` 做基于性质的测试（property testing）、用 `insta` 做快照测试（snapshot testing），以及集成测试怎么组织。不用任何配置就能测试，可以取代 Google Test + CMake。

先打个比方。

> **💡 生活比喻**
> 写完数学作业，你会对着答案一题一题地核对。测试（test）就是写给程序的“核对答案”：你先写一小段程序，让代码算一遍，再和“本来应该得到的结果”比一比，一样就通过，不一样就报错。以后每改一次代码，就把所有测试重跑一遍，哪里改坏了马上能发现。
>
> 对应到程序里：一道题的核对是一个测试；`cargo test` 这条命令负责把全部测试一口气跑完。

C++ 写测试，通常要靠外部的框架（framework），比如 Google Test、Catch2、Boost.Test，还要把它们和构建流程复杂地接在一起。Rust 的测试框架是**语言和工具链自带的**——不用加依赖，不用和 CMake 对接，也不用配置测试运行器（test runner）。

> **📖 名词解释**
> - **测试（test）**：一段专门用来检查别的代码写得对不对的小程序。
> - **框架（framework）**：别人写好的一整套工具骨架，你把自己的东西填进去就能用。Google Test、Catch2、Boost.Test 都是 C++ 里常用的测试框架。它们不是 C++ 自带的，要另外安装、接线。
> - **构建（build）和 CMake**：构建是把源代码变成能运行的程序的过程；CMake 是 C++ 项目常用的一款构建工具，负责安排这个过程。
> - **依赖（dependency）**：你的项目要用到的、别人写好的代码包。
> - **工具链（toolchain）**：和一门编程语言配套的一整套工具，比如编译器（把人写的代码翻译成电脑能执行的程序）和 `Cargo`（Rust 的管家工具，帮你下载依赖、编译、跑测试）。
> - **测试运行器（test runner）**：负责把测试一个个跑起来、再汇报哪些通过哪些失败的程序。在 Rust 里，`cargo test` 会自动准备好这一套，不用你配置。

### `#[test]` 之外：其他几个测试属性

先打个比方。

> **💡 生活比喻**
> 属性像贴在储物箱上的标签。箱子里的东西（函数的代码）没有变，变的是标签，而标签决定了这个箱子会被怎么处理：
>
> - `#[test]`：“这是一项要跑的测试。”
> - `#[should_panic]`：“里面的代码会出事。出了事，才算合格。”
> - `#[ignore]`：“先别跑它，太花时间。”
> - `#[cfg(test)]`：贴在一整柜箱子上的标签：“只在跑测试的时候才打开这个柜子。”平时正式编译时，柜子里的东西根本不会编进去。
>
> 照着标签办事的仓库管理员，就是编译器。

回到技术本身。`#[test]` 是最基本的一个。它是一种**属性（attribute）**：写在 `#[...]` 里、贴在代码上方的标签，用来告诉编译器一些额外的话。`#[test]` 的意思是“这个函数是一个测试”。除了它，还有下面这几个属性。

> **📖 名词解释**
> - **断言（assertion）**：一句“我断定……”的话，是判断对不对的标准。`assert_eq!(a, b)` 断定 a 和 b 相等，不相等测试就失败；`assert!(x)` 断定 x 是 `true`。名字末尾带 `!` 的这种写法叫**宏**（macro）：会写代码的代码，像印章，编译之前替你盖出一模一样的一段代码。
> - **panic（崩溃）**：程序发现自己出了处理不了的错，停下来并报告一条错误信息。比如去拿一个列表里不存在的位置，就会 panic。
> - **模块（module）**：把一组代码装在一起的小盒子。这里把所有测试装进一个叫 `tests` 的模块；`use super::*;` 的意思是“把上一层（也就是被测的正式代码）的东西都拿进来用”。
> - **`Result<(), E>`**：`Result` 表示一次操作的成功（`Ok`）或失败（`Err`）。括号里的 `()` 表示“成功时什么都不带”，`E` 表示“失败时带的是哪一种错误”。
> - **`?` 运算符**：遇到失败就把错误原样交出去，不再往下走。在返回 `Result` 的测试里，交出去的错误会让这个测试失败。
> - **`unwrap()`**：把 `Result` 里成功的值拿出来；如果碰到的是失败，就 panic。

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_pass() {
        assert_eq!(2 + 2, 4);
    }

    // 预期会 panic —— 相当于 GTest 的 EXPECT_DEATH
    #[test]
    #[should_panic]
    fn out_of_bounds_panics() {
        let v = vec![1, 2, 3];
        let _ = v[10]; // 会 panic —— 所以测试通过
    }

    // 预期会 panic，并且崩溃信息里要包含指定的那段文字
    #[test]
    #[should_panic(expected = "index out of bounds")]
    fn specific_panic_message() {
        let v = vec![1, 2, 3];
        let _ = v[10];
    }

    // 返回 Result<(), E> 的测试 —— 用 ? 代替 unwrap()
    #[test]
    fn test_with_result() -> Result<(), String> {
        let value: u32 = "42".parse().map_err(|e| format!("{e}"))?;
        assert_eq!(value, 42);
        Ok(())
    }

    // 默认先不跑慢的测试 —— 用 `cargo test -- --ignored` 来跑
    #[test]
    #[ignore]
    fn slow_integration_test() {
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
}
```

注意第二个和第三个测试里的 `v[10]`：`v` 里只有 3 个元素（下标 0、1、2），却去拿下标 10，这本来是会出事的代码。可是贴上 `#[should_panic]` 之后，意思就反过来了一半：代码 panic 了，测试才算通过。第三个测试更严格，要求崩溃信息里包含 `"index out of bounds"` 这段文字。

跑测试常用的命令有下面几条。`#` 后面是说明每条命令做什么的英文注释，中文意思写在代码块后面。

```bash
cargo test                          # Run all non-ignored tests
cargo test -- --ignored             # Run only ignored tests
cargo test -- --include-ignored     # Run ALL tests including ignored
cargo test test_name                # Run tests matching a name pattern
cargo test -- --nocapture           # Show println! output during tests
cargo test -- --test-threads=1      # Run tests serially (for shared state)
```

注释的中文意思：

- `cargo test`：跑所有没被忽略的测试。
- `cargo test -- --ignored`：只跑被忽略的测试。
- `cargo test -- --include-ignored`：所有测试都跑，包括被忽略的。
- `cargo test test_name`：只跑名字和 `test_name` 这个样式对得上的测试。
- `cargo test -- --nocapture`：测试运行时，把 `println!` 打印出来的内容显示出来。
- `cargo test -- --test-threads=1`：一个接一个地跑测试（测试之间共用数据时需要这样）。

再补充两点，方便看懂这些命令。命令里的 `--` 是分隔符：它后面的选项不是交给 `cargo` 的，而是交给测试程序本身的。另外，平时 `cargo test` 会同时跑多个测试，并且把测试里打印的内容先收起来不显示，所以才需要最后那两条选项。

### 测试小帮手：用 builder 写法准备测试数据

先打个比方。

> **💡 生活比喻**
> 饭店里几乎每道菜都要用的配菜，不会让厨师每次从头洗、从头切，而是由备菜师傅提前按常规的份量装成几盘标准的半成品。厨师拿来就能下锅，想调整再自己加一点。
>
> 对应到程序里：备菜师傅是 builder 函数；那几盘半成品是 `sample_events()` 给出的一组测试数据；厨师是一个个测试。

> **📖 名词解释**
> - **builder 模式（builder pattern，建造者模式）**：把“怎样造出一份需要的数据”单独写成函数或类型，用的时候只管要，不必每次手写一长串字段。
> - **测试夹具（test fixture）**：为了跑测试而提前准备好的一套固定东西，比如现成的数据或环境。
> - **`Default` trait**：一张能力清单，上面只有一件事：“给出这种类型最普通的那一个默认值”。比如整数的默认值是 0，字符串的默认值是空串。想要默认值，就写 `Default::default()`。

在 C++ 里，你会用 Google Test 的测试夹具，写法是 `class MyTest : public ::testing::Test`。在 Rust 里，改用 builder 函数，或者用 `Default` trait：

```rust
#[cfg(test)]
mod tests {
    use super::*;

    // builder 函数 —— 造出一份测试数据，没交代的地方用合理的默认值
    fn make_gpu_event(severity: Severity, fault_code: u32) -> DiagEvent {
        DiagEvent {
            source: "accel_diag".to_string(),
            severity,
            message: format!("Test event FC:{fault_code}"),
            fault_code,
        }
    }

    // 可以反复使用的测试夹具 —— 一组提前造好的事件
    fn sample_events() -> Vec<DiagEvent> {
        vec![
            make_gpu_event(Severity::Critical, 67956),
            make_gpu_event(Severity::Warning, 32709),
            make_gpu_event(Severity::Info, 10001),
        ]
    }

    #[test]
    fn filter_critical_events() {
        let events = sample_events();
        let critical: Vec<_> = events.iter()
            .filter(|e| e.severity == Severity::Critical)
            .collect();
        assert_eq!(critical.len(), 1);
        assert_eq!(critical[0].fault_code, 67956);
    }
}
```

例子里用到的 `DiagEvent` 是这本书里“一条硬件诊断事件”的类型，`Severity` 是事件的严重程度，有 `Info`（提示）、`Warning`（警告）、`Critical`（严重）三种。

测试 `filter_critical_events` 这样用它们：先要来三条样例事件，用 `.filter(...)` 只留下严重程度是 `Critical` 的，再断言两件事：留下的正好 1 条，而且它的故障码（fault code）是 67956。

### 用 trait 做 mock（替身）

先打个比方。

> **💡 生活比喻**
> 拍电影时，危险的镜头不会真让明星去冒险，而是请替身演员穿上同一套戏服、照着同一份剧本把动作演完。导演在乎的只是“剧本上的动作有人演到”，并不在乎站在镜头前的是谁。
>
> 对应到程序里：剧本是 trait `SensorReader`（一张能力清单：规定“会读温度”）；明星是 `HwSensorReader`（真的去读硬件）；替身是 `MockSensorReader`（照着你事先填好的表报数）；导演是被测函数 `check_overtemp`，它只照剧本办事，所以真身和替身都能上场。

> **📖 名词解释**
> - **mock（替身）**：测试时用来顶替真实对象的假对象。它不去碰真的硬件、网络或文件，只按你事先安排好的内容回答，所以结果可以预料。
> - **Google Mock**：和 Google Test 配套的 C++ mock 框架。
> - **虚函数重写（virtual override）**：C++ 里让子类替换掉父类某个函数做法的机制。“手写”就是不靠框架，自己写一个子类把函数换掉。
> - **依赖（这里指的东西）**：你的代码干活时靠的别的东西。这里是“读温度传感器”这件事。
> - **实现（implementation）**：照着能力清单真正把事做出来的具体类型和代码。同一个 trait 可以有好几个实现，就像同一份剧本可以有好几个人演。
> - **`&impl SensorReader`**：参数名前面写 `&`，表示只是借来用一用、不改它；类型的位置写 `impl SensorReader`，是“带空格的代码模板”（泛型）：任何实现了 `SensorReader` 的类型都能填进来。
> - **`HashMap`**：一本电话簿：拿键（key）去查，就得到对应的值（value）。`temperatures` 这本簿子里，键是传感器编号，值是温度读数。

在 C++ 里做 mock，要用 Google Mock 这样的框架，或者手写虚函数重写。在 Rust 里，做法是：给这个依赖定义一个 trait，测试时把实现换掉：

```rust
// 正式代码里的 trait
trait SensorReader {
    fn read_temperature(&self, sensor_id: u32) -> Result<f64, String>;
}

// 正式代码里的实现
struct HwSensorReader;
impl SensorReader for HwSensorReader {
    fn read_temperature(&self, sensor_id: u32) -> Result<f64, String> {
        // 真正去读硬件……
        Ok(72.5)
    }
}

// 测试用的 mock —— 返回事先安排好的、可以预期的值
#[cfg(test)]
struct MockSensorReader {
    temperatures: std::collections::HashMap<u32, f64>,
}

#[cfg(test)]
impl SensorReader for MockSensorReader {
    fn read_temperature(&self, sensor_id: u32) -> Result<f64, String> {
        self.temperatures.get(&sensor_id)
            .copied()
            .ok_or_else(|| format!("Unknown sensor {sensor_id}"))
    }
}

// 被测的函数 —— 对“读数的人”是泛型的，谁来读都行
fn check_overtemp(reader: &impl SensorReader, ids: &[u32], threshold: f64) -> Vec<u32> {
    ids.iter()
        .filter(|&&id| reader.read_temperature(id).unwrap_or(0.0) > threshold)
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_overtemp_sensors() {
        let mut mock = MockSensorReader { temperatures: Default::default() };
        mock.temperatures.insert(0, 72.5);
        mock.temperatures.insert(1, 91.0);  // 超过阈值
        mock.temperatures.insert(2, 65.0);

        let hot = check_overtemp(&mock, &[0, 1, 2], 80.0);
        assert_eq!(hot, vec![1]);
    }
}
```

测试 `detect_overtemp_sensors` 这样用替身：往替身的“电话簿”里填三个读数——0 号 72.5、1 号 91.0、2 号 65.0——然后以 80.0 为门槛调用 `check_overtemp`。超过门槛的只有 1 号，所以断言结果是 `vec![1]`。整个过程没有碰任何真实硬件。

还有两处容易看漏的地方。`.ok_or_else(...)`：替身查不到这个编号时，不瞎编一个数，而是返回一条失败（`Err`）。`check_overtemp` 里的 `.unwrap_or(0.0)`：读数失败时，就把温度当作 0.0。这里的 `Default::default()` 造出来的，是一本空白的“电话簿”（空的 `HashMap`）。

### 测试里怎么用临时文件和临时文件夹

先打个比方。

> **💡 生活比喻**
> 做演算时，你会拿一张草稿纸：随手写，写完就撕掉，绝不会把草稿留在要交的作业本上。
>
> 对应到程序里：草稿纸是临时文件；在纸上写字是 `writeln!(file, ...)`；“写完就撕掉”是文件在用完时自己把自己删掉，不用你动手。

> **📖 名词解释**
> - **`tempfile`**：一个专门管临时文件、临时文件夹的 crate（包）。它造出来的临时文件在用完之后会自己删掉自己。
> - **`[dev-dependencies]`**：`Cargo.toml` 里的一栏，放只在开发和测试时才用得到的依赖；正式发布的程序用不到它们。
> - **`NamedTempFile`**：`tempfile` 提供的一种“有名字的临时文件”。测试可以往里写内容，也可以把它的路径（文件放在哪儿的地址）告诉别的函数去读。
> - **`Box<dyn std::error::Error>`**：一种“不管什么错误都装得下”的错误盒子。测试返回它，是为了让 `?` 能接住各种类型的错误。
> - **JSON**：一种用大括号、引号来写数据的文本格式，形如 `{"sku": "ServerNode"}`。

C++ 的测试经常要用“跟平台有关”的临时文件夹（每个操作系统存放临时文件的位置和写法都不一样）。Rust 有 `tempfile`：

```rust
// Cargo.toml 的 [dev-dependencies] 一栏里要加上：
// tempfile = "3"

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn parse_config_from_file() -> Result<(), Box<dyn std::error::Error>> {
        // 新建一个临时文件，它被销毁（drop）时会自动删除
        let mut file = NamedTempFile::new()?;
        writeln!(file, r#"{{"sku": "ServerNode", "level": "Quick"}}"#)?;

        let config = load_config(file.path().to_str().unwrap())?;
        assert_eq!(config.sku, "ServerNode");
        Ok(())
        // file 到这里就被删除 —— 不需要写清理代码
    }
}
```

测试 `parse_config_from_file` 的做法是：先新建一个临时文件，往里写一小段 JSON 配置；再让 `load_config`（读配置文件的函数）照着文件的路径把它读进来；最后断言读到的 `sku` 是 `"ServerNode"`。

代码里的 `{{` 和 `}}` 不是写错了：`writeln!` 把大括号当成留出来的空位，想真的打印出一个大括号，就得写两个。

最省心的是最后那条注释说的事：不用写清理代码。临时文件在用完时会被“销毁”（drop），销毁的那一刻它就把自己删了，所以既不用写清理代码，也不会忘记清理。

### 用 `proptest` 做基于性质的测试

先打个比方。

> **💡 生活比喻**
> 想确认同学真的懂“任何数乘 0 都等于 0”，你不会只考他 3 个固定的数，而是请一台“出题机”不停地抛出各种各样的数让他算。一旦他答错，出题机还会把那道题一步一步变简单，直到找到最短的一道也会答错的题，让人一眼看出问题出在哪。
>
> 对应到程序里：那条永远该成立的规律是**性质**（property）；出题机是 `proptest`；把题变简单，就是“找出最小的失败例子”。

平常的测试，是你亲手挑几个具体的数据来查。基于性质的测试反过来：不写具体的测试用例，而是描述一条**性质**——对所有输入都应该成立的规律。`proptest` 会生成随机的输入，并找出最小的失败例子：

> **📖 名词解释**
> - **性质（property）**：对所有的输入都应该成立的一条规律。比如“一个数转成文字，再从文字转回数，得到的还是原来那个数”。
> - **`proptest`**：一个做基于性质的测试的 crate。`proptest! { ... }` 是它提供的宏，里面的 `#[test]` 函数就是基于性质的测试。
> - **`prop_assert_eq!` 和 `prop_assert!`**：`proptest` 版的断言。断言失败时，它们会把“这个输入不满足性质”报告出去，`proptest` 才能接着把这个输入缩小。
> - **`s in "[a-zA-Z0-9 ]{0,100}"`**：给 `s` 定的“出题规则”，这种写法叫正则表达式（regular expression）。这里是说：`s` 是一串字母、数字或空格，长度在 0 到 100 之间。
> - **`'\0'`**：空字符，一种编号为 0 的字符。

```rust
// Cargo.toml 的 [dev-dependencies] 一栏里要加上：
// proptest = "1"

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    fn parse_and_format(n: u32) -> String {
        format!("{n}")
    }

    proptest! {
        #[test]
        fn roundtrip_u32(n: u32) {
            let formatted = parse_and_format(n);
            let parsed: u32 = formatted.parse().unwrap();
            prop_assert_eq!(n, parsed);
        }

        #[test]
        fn string_contains_no_null(s in "[a-zA-Z0-9 ]{0,100}") {
            prop_assert!(!s.contains('\0'));
        }
    }
}
```

第一个测试 `roundtrip_u32` 查的是“来回一趟不变样”：把 `n` 转成文字，再把文字解析回数字，断言得到的还是 `n`。`n` 是多少并不由你决定，而是 `proptest` 随机给的。第二个测试 `string_contains_no_null` 按出题规则生成各种字符串 `s`，断言里面都不含空字符。

### 用 `insta` 做快照测试

先打个比方。

> **💡 生活比喻**
> 装修好的房间拍一张照片存档。以后每次检查房间，就拿新拍的照片和存档的照片比：一模一样，说明没动过；不一样，就把两张照片摆在一起给人看，由人判断是“改好了”还是“改坏了”。
>
> 对应到程序里：房间是程序的输出（比如一段 JSON）；存档的照片是快照（snapshot）；拍新照片再比对，是每次跑测试时 `insta` 做的事；判断改好还是改坏，是 `cargo insta review` 让你做的事。

> **📖 名词解释**
> - **快照（snapshot）**：把某一次的输出原样存下来形成的文件，以后拿它当“标准照”来对照。
> - **`insta`**：一个做快照测试的 crate。`features = ["json"]` 的意思是打开它名为 json 的功能开关（feature），这样才能用 `assert_json_snapshot!`。
> - **`assert_json_snapshot!`**：把一个值转成 JSON，再和存好的快照比较。
> - **`cargo insta`**：和 `insta` 配套的命令行工具，需要另外安装。它帮你跑测试、审阅快照的变化。
> - **`DerEntry`**：这个例子里用到的一种数据类型，有三个字段：`fault_code`（故障码）、`component`（部件）、`message`（消息）。

有的测试会产生很复杂的输出（JSON、格式化好的字符串）。对这种测试，`insta` 会自动生成并管理参考快照：

```rust
// Cargo.toml 的 [dev-dependencies] 一栏里要加上：
// insta = { version = "1", features = ["json"] }

#[cfg(test)]
mod tests {
    use insta::assert_json_snapshot;

    #[test]
    fn der_entry_format() {
        let entry = DerEntry {
            fault_code: 67956,
            component: "GPU".to_string(),
            message: "ECC error detected".to_string(),
        };
        // 第一次运行：在 tests/snapshots/ 里生成一个快照文件
        // 之后的运行：和保存好的快照做比较
        assert_json_snapshot!(entry);
    }
}
```

这段代码的要点在最后两条注释：第一次运行时还没有快照，`insta` 就生成一份；以后每次运行，都拿新的输出和那份快照比。输出变了，测试就会失败，并留下新的结果等你审阅。所以快照有变化时，用下面两条命令。`#` 后面是英文注释，中文意思写在代码块后面。

```bash
cargo insta test              # Run tests and review new/changed snapshots
cargo insta review            # Interactive review of snapshot changes
```

- `cargo insta test`：跑测试，并查看新建的或变了的快照。
- `cargo insta review`：一条一条地审阅快照的变化，由你决定每一处接受还是拒绝。

### C++ 和 Rust 的测试对照表

下表左边是 C++（用 Google Test）的写法，中间是 Rust 里对应的写法，右边是说明。表里新出现的名字，在表后有解释。

| **C++（Google Test）** | **Rust** | **说明** |
|----------------------|---------|----------|
| `TEST(Suite, Name) { }` | `#[test] fn name() { }` | 不需要套件、类的层级 |
| `ASSERT_EQ(a, b)` | `assert_eq!(a, b)` | 内置的宏，不需要框架 |
| `ASSERT_NEAR(a, b, eps)` | `assert!((a - b).abs() < eps)` | 或者用 `approx` crate |
| `EXPECT_THROW(expr, type)` | `#[should_panic(expected = "...")]` | 想精细控制时，用 `catch_unwind` |
| `EXPECT_DEATH(expr, "msg")` | `#[should_panic(expected = "msg")]` | |
| `class Fixture : public ::testing::Test` | builder 函数 + `Default` | 不需要继承 |
| Google Mock 的 `MOCK_METHOD` | trait + 测试里写的实现 | 更直白，没有宏的魔法 |
| `INSTANTIATE_TEST_SUITE_P`（参数化） | `proptest!` 或者用宏生成的测试 | |
| `SetUp()` / `TearDown()` | 靠 RAII 和 `Drop` —— 清理自动完成 | 变量在测试结束时被销毁（drop） |
| 单独的测试程序 + CMake | `cargo test` —— 零配置 | |
| `ctest --output-on-failure` | `cargo test -- --nocapture` | |

> **📖 名词解释**
> - **测试套件（test suite）**：把一组测试归拢在一起的“大组”。Google Test 用 `TEST(Suite, Name)` 把测试归到各个套件里；Rust 的测试只是标了 `#[test]` 的普通函数，不需要先建套件和类的层级。
> - **`ASSERT_NEAR(a, b, eps)`**：断定 a 和 b 的差距不超过 eps，用来比较小数（浮点数）。Rust 里没有现成的这一条，就手写成 `assert!((a - b).abs() < eps)`：两数之差取绝对值，再和 eps 比较。
> - **`approx` crate**：一个专门用来“带着容差比较小数”的 crate，装上它就不用手写上面的式子。
> - **`EXPECT_THROW` 和异常（exception）**：异常是 C++ 报错的一种办法——函数不返回结果，而是把错误“抛”出来。`EXPECT_THROW(expr, type)` 断定 expr 会抛出指定类型的异常。Rust 里没有 C++ 这样的异常机制，最接近的写法是 `#[should_panic]`。
> - **`EXPECT_DEATH`**：断定 expr 会让整个程序异常退出，并输出匹配的消息。
> - **`catch_unwind`**：标准库里“接住 panic”的函数，能拿到 panic 带出来的信息，所以能做更精细的控制。
> - **继承（inheritance）**：C++ 里让一个类沿用另一个类的结构的办法，`class Fixture : public ::testing::Test` 就是在继承。Rust 用 builder 函数和 `Default` 就够了，不需要继承。
> - **`MOCK_METHOD`**：Google Mock 用的宏，靠它自动生成 mock 方法。Rust 里换成“写一个 trait，再在测试里写一个实现”，一眼看得清，没有宏在背后变戏法。
> - **`INSTANTIATE_TEST_SUITE_P`（参数化测试）**：同一套检查，换几组参数各跑一遍。Rust 里可以用 `proptest!`，或者用宏生成测试。
> - **`SetUp()` 和 `TearDown()`**：Google Test 夹具里的两个函数，每个测试之前、之后各自动运行一个。Rust 不需要它们，靠的是 RAII 和 `Drop`。
> - **RAII（Resource Acquisition Is Initialization，资源获取即初始化）**：C++ 的一种做法：把“清理”绑在对象身上，对象离开作用域（scope，也就是走出所在的那对大括号）时自动清理。Rust 里对应的是 `Drop`：一个值被销毁时自动运行清理代码，所以清理不会忘。
> - **`ctest`**：CMake 自带的测试运行器。`--output-on-failure` 的意思是“测试失败时，把它打印的内容显示出来”。

一句话看这张表：C++ 里要靠框架、宏和 CMake 拼出来的东西，Rust 大多用语言自带的属性、trait 和 `Drop` 就能做到。

----

### 集成测试：`tests/` 文件夹

先打个比方。

> **💡 生活比喻**
> 工厂里有两种检查。一种是工人检查自己做的零件，想量哪里就量哪里，连内部构造都能看；另一种是把整机装好，交给一位顾客照着说明书试用，他只能按外壳上的按钮，打不开机器看内部。顾客要是找不到自己想用的按钮，就说明这台机器“对外的脸”没设计好。
>
> 对应到程序里：工人是单元测试；顾客是集成测试；外壳上的按钮是你的库的公开 API。

> **📖 名词解释**
> - **单元测试（unit test）**：在代码内部，对一个个小零件（比如某个函数）做的检查。
> - **集成测试（integration test）**：从外面做的检查，把各部分拼在一起，看它们合起来能不能正常工作。
> - **crate 根目录（crate root）**：一个 crate 最上面的那层文件夹，也就是放着 `Cargo.toml` 的地方。
> - **公开 API（public API）**：你的库允许外面的人使用的那部分东西，也就是标了 `pub` 的函数、类型等。

单元测试住在代码旁边的 `#[cfg(test)]` 模块里，和你的代码放在一起。**集成测试**住在 crate 根目录下一个单独的 `tests/` 文件夹里，并且像一个外部使用者那样，只通过你的库的公开 API 来测试：

```
my_crate/
├── src/
│   └── lib.rs          # Your library code
├── tests/
│   ├── smoke.rs        # Each .rs file is a separate test binary
│   ├── regression.rs
│   └── common/
│       └── mod.rs      # Shared test helpers (NOT a test itself)
└── Cargo.toml
```

图里 `#` 后面的英文注释，中文意思是：`lib.rs` 是你的库代码；`tests/` 下面每个 `.rs` 文件（`smoke.rs`、`regression.rs`）各自被编译成一个单独的测试程序；`common/mod.rs` 放的是共用的测试辅助代码，它自己不算测试。

```rust
// tests/smoke.rs —— 像一个外部使用者那样测试你的 crate
use my_crate::DiagEngine;  // 只用得到公开的 API

#[test]
fn engine_starts_successfully() {
    let engine = DiagEngine::new("test_config.json");
    assert!(engine.is_ok());
}

#[test]
fn engine_rejects_invalid_config() {
    let engine = DiagEngine::new("nonexistent.json");
    assert!(engine.is_err());
}
```

`DiagEngine::new(...)` 返回的是 `Result`：`is_ok()` 是在问“成功了吗？”，`is_err()` 是在问“失败了吗？”。所以第一个测试断言引擎创建成功；第二个用一个不存在的文件名 `nonexistent.json`，断言创建失败。

```rust
// tests/common/mod.rs —— 共用的辅助代码，不会被编译成测试程序
pub fn setup_test_environment() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("config.json"), r#"{"log_level": "debug"}"#).unwrap();
    dir
}
```

```rust
// tests/regression.rs —— 可以使用共用的辅助代码
mod common;

#[test]
fn regression_issue_42() {
    let env = common::setup_test_environment();
    let engine = my_crate::DiagEngine::new(
        env.path().join("config.json").to_str().unwrap()
    );
    assert!(engine.is_ok());
}
```

`regression.rs` 开头写了一句 `mod common;`，意思是“把 `common` 这个模块拿进来”，所以它能用 `setup_test_environment()`；`smoke.rs` 没写这句，就不用共用的辅助代码。

**运行集成测试：**

```bash
cargo test                          # Runs unit AND integration tests
cargo test --test smoke             # Run only tests/smoke.rs
cargo test --test regression        # Run only tests/regression.rs
cargo test --lib                    # Run ONLY unit tests (skip integration)
```

注释的中文意思：

- `cargo test`：单元测试和集成测试一起跑。
- `cargo test --test smoke`：只跑 `tests/smoke.rs`。
- `cargo test --test regression`：只跑 `tests/regression.rs`。
- `cargo test --lib`：只跑单元测试，跳过集成测试。

> **📖 名词解释**
> - **私有（private）函数**：没有标 `pub`、只允许本模块内部使用的函数。
> - **`pub(crate)`**：只在这个 crate 内部公开，外面的人看不到。
> - **头文件（header）**：C++ 里专门写“对外提供了哪些函数和类”的文件。
> - **`friend`**：C++ 的一个关键字。被标成“朋友”的函数或类可以越过限制，读到类的私有成员。

> **和单元测试最关键的区别**：集成测试访问不到私有函数，也访问不到 `pub(crate)` 的东西。这就逼着你去验证：你的公开 API 是不是已经够用了——这是一个很有价值的设计信号。用 C++ 的话来说，这就像只对着公开的头文件做测试，没有任何 `friend` 访问权。

----
