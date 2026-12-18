# 测试类型层面的保证 🟡

> **你将学到什么：** 怎样测试“不合法的代码*编译不过*”（用 `trybuild`），怎样对经过校验的边界做模糊测试（用 `proptest`），怎样验证 RAII 的不变量，以及怎样用 `cargo-show-asm` 证明零成本抽象。
>
> **另请参阅：** [第 3 章](ch03-single-use-types-cryptographic-guarantee.md)（nonce 的“编译失败”测试），[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（用 `proptest` 测试边界），[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（会话的 RAII）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **编译失败测试（compile-fail test）**：一种“反着来”的测试。它检查的不是“程序能跑，结果对”，而是“这段不合法的代码，编译器真的拒绝了”。做这种测试的工具叫 `trybuild`。
> - **基于属性的测试（property-based testing）**：不一个个手写例子，而是写一条“对任何输入都应该成立”的规律，再让工具生成大量随机输入去检验。`proptest` 就是做这件事的工具。
> - **模糊测试（fuzzing）**：给程序喂大量乱七八糟的随机输入，看它会不会出错。
> - **RAII**：一种“东西用完自动归还”的办法，靠的是值被丢弃时自动运行的 `drop()` 方法。
> - **零成本抽象（zero-cost abstraction）**：写起来更方便的语法，编译出来的程序和不用它一样快。**汇编（assembly）**：比 Rust 更接近 CPU 指令的一种低级代码，`cargo-show-asm` 这个工具能把它显示出来。

## 测试类型层面的保证

“构造即正确”的各种模式，把 bug 从运行时挪到了编译期。可是，你怎样**测试**“不合法的代码真的编译不过”呢？又怎样确保经过校验的边界在模糊测试之下照样靠得住呢？这一章讲的，就是那些和类型层面的正确性配合着用的测试工具。

先打个比方。

> **💡 生活比喻**
> 家里换了一把新锁。装好以后，光试“自己的钥匙能打开”还不够，还得反过来试：拿一把不相干的钥匙去捅一捅，确认门**打不开**。要是随手一把钥匙就能拧开，这把锁等于没装。而且这种“试锁”不能只做一次——以后每换一次锁芯、每修一次门，都得重新试一遍。
>
> 对应到程序里：锁是这本书前面讲的各种类型写法；“错钥匙打不开门”，就是“不合法的代码编译不过”；“拿错钥匙去试”，就是这一章要写的测试：故意写一段不合法的代码，看编译器是不是真的把它拦下来了。“每修一次门都重新试”，就是每次改完代码（重构），都把这些测试再跑一遍。

> **📖 名词解释**
> - **重构（refactor）**：整理代码的内部写法，让它更清楚、更好改，但对外表现不变。
> - **不变量（invariant）**：一条“任何时候都必须成立”的规矩。

### 用 `trybuild` 做“编译失败”测试

先打个比方。

> **💡 生活比喻**
> 大楼的门卫，职责是拦住没带证件的人。怎么知道他真在认真拦？派一个故意不带证件的人去闯一闯。门卫拦下了，还会说一句“请出示证件”。你把这句话记在小本子上。以后每次检查，都让这个人再闯一次：门卫要是放行了，检查不合格；门卫要是换了说法，也得翻开本子对一对，看看到底是哪里变了。
>
> 对应到程序里：门卫是编译器；去闯门的人，是一段故意写得不合法的代码；小本子，是一个扩展名叫 `.stderr` 的文件，里面存着编译器报错的原文；派人去闯门、再拿本子比对的检查员，就是 `trybuild`。

[`trybuild`](https://crates.io/crates/trybuild) 这个 crate 让你可以断言：某段代码**应该编译不过**。想在一次又一次重构之后仍然守住类型层面的不变量，这一点必不可少——要是有人不小心给你那个只能用一次的 `Nonce` 加上了 `Clone`，“编译失败”测试就会把它揪出来。

**设置：**

```toml
# Cargo.toml
[dev-dependencies]
trybuild = "1"
```

这三行写在 `Cargo.toml` 里：`[dev-dependencies]` 这一节列出的是只在编译和运行测试时才用得着的依赖；`trybuild = "1"` 的意思是“`trybuild` 用 1 版”。

**测试文件（`tests/compile_fail.rs`）：**

```rust,ignore
#[test]
fn type_safety_tests() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
}
```

这个测试只做一件事。`trybuild::TestCases::new()` 造出一个“检查员”，存在变量 `t` 里；`t.compile_fail(...)` 告诉它：引号里列出的文件，每一个都应该**编译不过**。注意 `tests/ui/*.rs` 不是一个文件的名字，而是一个匹配模式：`tests/ui/` 文件夹里所有以 `.rs` 结尾的文件，全都要检查。

**测试用例：重复使用 nonce 必须编译不过（`tests/ui/nonce_reuse.rs`）：**

```rust,ignore
// 文件 tests/ui/nonce_reuse.rs 的内容
use my_crate::Nonce;

fn main() {
    let nonce = Nonce::new();
    encrypt(nonce);
    encrypt(nonce); // 这里应该编译失败：use of moved value（使用了被移走的值）
}

fn encrypt(_n: Nonce) {}
```

这段代码故意犯了第 3 章讲过的那个错误：`nonce` 已经交给了第一个 `encrypt`，又被交了一次。正常程序里你绝不会这么写，可这里要的就是它编译不过。

**预期的报错（`tests/ui/nonce_reuse.stderr`）：**

```text
error[E0382]: use of moved value: `nonce`
 --> tests/ui/nonce_reuse.rs:6:13
  |
4 |     let nonce = Nonce::new();
  |         ----- move occurs because `nonce` has type `Nonce`, which does not implement the `Copy` trait
5 |     encrypt(nonce);
  |             ----- value moved here
6 |     encrypt(nonce); // should fail: use of moved value
  |             ^^^^^ value used here after move
```

这个 `text` 代码块里是编译器的报错原文，按规矩原样保留，这里用大白话转述一遍：

- 第一行 `error[E0382]` 是错误编号，后面那句 use of moved value 的意思是“使用了被移走的值”，出问题的值叫 `nonce`。
- `--> tests/ui/nonce_reuse.rs:6:13` 说的是位置：这个文件的第 6 行、第 13 列。
- 下面几行是在“指认现场”。`-----` 和 `^^^^^` 都是画出来的下划线，指向出问题的那个 `nonce`。`move occurs because` 那一句解释了为什么叫“移走”：`nonce` 的类型 `Nonce` 没有实现 `Copy` 这个 trait，所以交出去以后，不会自动给你留一份复印件。`value moved here` 指着第 5 行，意思是“值就是在这里被移走的”。最后的 `value used here after move` 指着第 6 行，意思是“移走以后，你又在这里用了它”。

为什么要把报错存成一个文件？因为 `trybuild` 每次运行时，会真的去编译 `tests/ui/` 里的每一个文件，再拿编译器实际报的错和 `.stderr` 文件里的内容逐字比对。编译失败了，而且报错一模一样，测试才算通过。第一次运行时这个文件还不存在，`trybuild` 会把编译器的实际报错显示出来，你核对没问题，就把它存下来，当作以后的“标准答案”。文件名里的 `.stderr` 是“标准错误输出”（standard error）的缩写，编译器的报错就是从这里打印出来的。

> **📖 名词解释**
> - **`Copy` 和 `Clone`**：两张“能复印”的能力清单（trait）。`Nonce` 两样都没有，所以交出去一次就没了。
> - **断言（assert）**：测试里的一句“必须成立”。成立，测试通过；不成立，测试失败。
> - **`.stderr` 文件**：存着编译器报错原文的文件，是 `trybuild` 用来比对的“标准答案”。这种“把输出存下来、以后逐字比对”的做法，也叫快照（snapshot）。
> - **`my_crate`**：书里用来代表“你自己的那个 crate”的占位名字。

**按章节列出的更多“编译失败”测试用例：**

| 模式（所在章节） | 测试要断言的事 | 文件 |
|-------------------|---------------|------|
| 只能用一次的 nonce（第 3 章） | 同一个 nonce 不能用两次 | `nonce_reuse.rs` |
| 能力令牌（第 4 章） | 没有令牌，就不能调用 `admin_op()` | `missing_token.rs` |
| 类型状态（第 5 章） | 不能在 `Session<Idle>` 上调用 `send_command()` | `wrong_state.rs` |
| 量纲分析（第 6 章） | 不能把 `Celsius + Rpm` 加起来 | `unit_mismatch.rs` |
| 封闭 trait（第 11 章技巧 2） | 外部的 crate 不能实现封闭 trait | `unseal_attempt.rs` |
| `#[non_exhaustive]`（第 11 章技巧 3） | 外部的 `match` 不写通配分支，就编译失败 | `missing_wildcard.rs` |

> **📖 名词解释**
> - **能力令牌、类型状态、量纲分析**：分别是第 4、5、6 章的主题。`Session<Idle>` 是还没激活的空闲会话；`Celsius` 是摄氏度，`Rpm` 是每分钟转数，单位不同的数不能相加。
> - **封闭 trait（sealed trait）和 `#[non_exhaustive]`**：分别是第 11 章的技巧 2 和技巧 3。封闭 trait 是一张不许外人（定义它的那个 crate 以外的代码）照着做的能力清单；`#[non_exhaustive]` 标在枚举上，外部的 crate 对它写 `match` 时，必须留一条通配分支。
> - **通配分支（wildcard arm）**：`match` 里用 `_ =>` 写的那条兜底分支，意思是“剩下所有情况都走这里”。
> - **文件名**：最后一列的文件名，意思都写在名字里，比如 `missing_token.rs` 是“缺了令牌”，`wrong_state.rs` 是“状态不对”。它们都放在 `tests/ui/` 文件夹里。

**接入 CI（持续集成）：**

```yaml
# .github/workflows/ci.yml
- name: Run compile-fail tests
  run: cargo test --test compile_fail
```

这是 CI 配置文件 `.github/workflows/ci.yml` 里的一步（`yaml` 是一种写配置文件的格式，代码块里的英文保持原样）。这一步的名字叫 Run compile-fail tests（运行“编译失败”测试），执行的命令是 `cargo test --test compile_fail`，意思是“只跑 `tests/compile_fail.rs` 这个测试文件”。把它写进 CI 以后，每次有人提交代码，机器都会自动确认一遍：那些不该编译通过的代码，是不是真的编译不过。

> **📖 名词解释**
> - **CI（持续集成，Continuous Integration）**：每次交了新代码，就让机器自动编译、跑测试。
> - **`.github/workflows/`**：代码托管平台 GitHub 上存放自动化流程配置的文件夹。

### 用基于属性的测试检验经过校验的边界

先打个比方。

> **💡 生活比喻**
> 游乐园大门的检票员，就是第 7 章说的那道“边界”。你想知道他到底靠不靠得住。亲手做三张假票去试，只能说明这三张他认得出来。换个办法：搬来一台“出题机”，随机印出成千上万张票——缺角的、字迹模糊的、干脆是一张白纸的，什么花样都有，一张一张递给检票员。你只盯着两条规矩：**凡是放行的票，进园以后不能出乱子；同一张票查两遍，两次的结论必须一样。** 这就是基于属性的测试：你不一张一张手写例子，只写出那几条“对任何输入都要成立”的规矩（每条规矩叫一个属性，property），剩下的交给机器。
>
> 对应到程序里：出题机是 `proptest`；随机印出来的票，是随机生成的一串字节；检票员是第 7 章的 `ValidFru::try_from`；那两条规矩，就是下面代码注释里写的两条属性。

经过校验的边界（第 7 章）只解析一次数据，把不合法的输入拒之门外。可是，你怎么知道你的校验真的拦住了**所有**不合法的输入呢？用 [`proptest`](https://crates.io/crates/proptest) 来做基于属性的测试：它生成成千上万个随机输入，去冲击这道边界：

```toml
# Cargo.toml
[dev-dependencies]
proptest = "1"
```

```rust,ignore
use proptest::prelude::*;

/// 来自第 7 章：ValidFru 包着一份符合规范的 FRU 数据。
/// 这些测试用的是第 7 章完整的 ValidFru，
/// 带有 board_area()、product_area() 和 format_version() 这几个方法。
/// 注意：第 7 章定义的是 TryFrom<RawFruData>，所以要先把原始字节包起来。

proptest! {
    /// 任何一串字节，只要通过了校验，用起来就必须不会 panic。
    #[test]
    fn valid_fru_never_panics(data in proptest::collection::vec(any::<u8>(), 0..1024)) {
        if let Ok(fru) = ValidFru::try_from(RawFruData(data)) {
            // 对一份校验过的 FRU 来说，这几步绝不能 panic
            // （这几个方法来自第 7 章的 ValidFru 实现）：
            let _ = fru.format_version();
            let _ = fru.board_area();
            let _ = fru.product_area();
        }
    }

    /// 往返：重新解析一遍之后，format_version 保持不变。
    #[test]
    fn fru_round_trip(data in valid_fru_strategy()) {
        let raw = RawFruData(data.clone());
        let fru = ValidFru::try_from(raw).unwrap();
        let version = fru.format_version();
        // 把同样的字节再解析一遍——版本号必须一模一样
        let reparsed = ValidFru::try_from(RawFruData(data)).unwrap();
        prop_assert_eq!(version, reparsed.format_version());
    }
}

/// 自定义策略：生成满足 FRU 规范头部的字节向量。
/// 头部的格式和第 7 章 `TryFrom<RawFruData>` 的校验一致：
///   - 第 0 个字节：版本号 = 0x01
///   - 第 1 到 6 个字节：各个区的偏移量（×8 = 实际的字节偏移量）
///   - 第 7 个字节：校验和（第 0 到 7 个字节的和除以 256 余 0）
/// 正文是随机的，不过长度足够，各个偏移量都不会越界。
fn valid_fru_strategy() -> impl Strategy<Value = Vec<u8>> {
    let header = vec![0x01, 0x00, 0x01, 0x02, 0x00, 0x00, 0x00];
    proptest::collection::vec(any::<u8>(), 64..256)
        .prop_map(move |body| {
            let mut fru = header.clone();
            let sum: u8 = fru.iter().fold(0u8, |a, &b| a.wrapping_add(b));
            fru.push(0u8.wrapping_sub(sum));
            fru.extend_from_slice(&body);
            fru
        })
}
```

读这段代码，抓住三点就够了。

1. `proptest! { ... }` 是 `proptest` 提供的一个宏。你在里面照平时的写法写 `#[test]` 函数，宏负责把它改成“跑很多遍，每一遍换一份随机输入”。
2. 括号里 `data in ...` 那一段，是在告诉 `proptest` 随机数据长什么样。第一个测试要的是“任意一串字节，长度在 0 到 1024 之间”。第二个测试要的是 `valid_fru_strategy()` 造出来的数据：头部合乎 FRU 规范的一串字节。
3. 两个测试的写法不一样，是有原因的。第一个测试里随便生成的字节，多半通不过校验，所以写成 `if let Ok(fru)`：通过了才继续，没通过就什么都不做。第二个测试用的策略保证头部合格，校验一定能通过，所以可以直接 `.unwrap()`。

> **📖 名词解释**
> - **属性（property）**：一条“对任何输入都应该成立”的规矩。这里的第一条是“通过了校验的 FRU，用起来不会 panic”；第二条是“同一份数据解析两遍，版本号不变”。
> - **策略（strategy）**：`proptest` 里“怎样生成随机数据”的一份说明。`any::<u8>()` 生成任意一个字节；`proptest::collection::vec(…, 0..1024)` 把许多字节拼成一串，长度在 0 到 1024 之间；`64..256` 同理，是 64 到 256 个字节。
> - **`prop_assert_eq!`**：`proptest` 版的“断言两个值相等”。不相等时，它会把那份出问题的输入报出来。
> - **往返（round-trip）**：把数据解析一遍，再用同样的原始数据解析一遍，看两次的结果是不是一样。

**“构造即正确”代码的测试金字塔：**

```text
┌───────────────────────────────────┐
│    Compile-Fail Tests (trybuild)  │ ← "Invalid code must not compile"
├───────────────────────────────────┤
│  Property Tests (proptest/quickcheck) │ ← "Valid inputs never panic"
├───────────────────────────────────┤
│    Unit Tests (#[test])           │ ← "Specific inputs produce expected outputs"
├───────────────────────────────────┤
│    Type System (patterns ch02–13) │ ← "Entire classes of bugs can't exist"
└───────────────────────────────────┘
```

这个 `text` 代码块是一张图，原文保持原样。每一层右边引号里的话，说的是这一层要做的事。从下往上一层一层看：

- 最底层是类型系统（第 2 到 13 章的各种模式）：一整类一整类的 bug 根本不存在。
- 往上一层是单元测试（`#[test]`）：指定的输入，要给出预期的输出。
- 再往上是属性测试（`proptest` 和 `quickcheck`，后者是另一个做属性测试的 crate）：合法的输入永远不会 panic。
- 最顶层是“编译失败”测试（`trybuild`）：不合法的代码必须编译不过。

> **📖 名词解释**
> - **测试金字塔（testing pyramid）**：把测试画成一座金字塔：越靠下的层越基础，上面每一层都建在下面各层之上。
> - **单元测试（unit test）**：你事先写好的几段检查代码，针对指定的例子跑一遍，看结果对不对。

### 验证 RAII

先打个比方。

> **💡 生活比喻**
> 班级借了一间教室，钥匙由班长保管，规矩是：最后离开教室的人，要把钥匙还到传达室。不管是正常放学走人，还是半路被老师叫走，钥匙都不能忘了还。怎么检查大家有没有做到？传达室准备了一本登记簿：钥匙一还回来，就在上面打一个勾。检查的办法很简单：先翻到新的一页，再故意用各种方式离开，最后看这一页上有没有勾。
>
> 对应到程序里：班长手里的钥匙，是一个“用完必须收拾”的值，就是代码里的 `_session`；还钥匙，是 `drop()` 方法里做的事；传达室的登记簿，是代码里叫 `DROPPED` 的那个开关；翻到新的一页，是把 `DROPPED` 设成 `false`；打勾，是在 `drop()` 里把 `DROPPED` 设成 `true`；最后看有没有勾，是测试末尾的 `assert!`。

RAII（第 11 章技巧 12）保证清理一定会做。要测试这一点，就去验证 `Drop` 的实现真的被触发了：

```rust,ignore
use std::sync::atomic::{AtomicBool, Ordering};

// 注意：这几个测试用的是全局的 AtomicBool，所以它们不能同时（并行）运行。
// 可以给测试加上 `#[serial_test::serial]`，或者运行时写
// `cargo test -- --test-threads=1`。另一种办法是每个测试各用一个
// `Arc<AtomicBool>`，通过闭包传进去，这样就完全用不着全局变量了。
static DROPPED: AtomicBool = AtomicBool::new(false);

struct TestSession;
impl Drop for TestSession {
    fn drop(&mut self) {
        DROPPED.store(true, Ordering::SeqCst);
    }
}

#[test]
fn session_drops_on_early_return() {
    DROPPED.store(false, Ordering::SeqCst);
    let result: Result<(), &str> = (|| {
        let _session = TestSession;
        Err("simulated failure")?;
        Ok(())
    })();
    assert!(result.is_err());
    assert!(DROPPED.load(Ordering::SeqCst), "Drop must fire on early return");
}

#[test]
fn session_drops_on_panic() {
    DROPPED.store(false, Ordering::SeqCst);
    let result = std::panic::catch_unwind(|| {
        let _session = TestSession;
        panic!("simulated panic");
    });
    assert!(result.is_err());
    assert!(DROPPED.load(Ordering::SeqCst), "Drop must fire on panic");
}
```

两个测试模仿了两种“半路离开”的方式。第一个 `session_drops_on_early_return`（提前返回时会丢弃会话）：小函数里用 `?` 带着一个错误提前离开，错误就是那段文字“模拟的失败”。第二个 `session_drops_on_panic`（panic 时会丢弃会话）：小函数里直接 `panic!`（“模拟的 panic”），外面用 `std::panic::catch_unwind` 把这次 panic 接住，所以测试本身不会垮掉。两个测试最后查的是同一件事：结果确实是出错的，而且 `DROPPED` 已经变成了 `true`，也就是说，离开的时候 `drop()` 照样运行了。

为什么提前离开和 panic 都拦不住 `drop()`？平时，一个值走到它所在的那层大括号外面，Rust 就自动把它丢弃，运行 `drop()`。panic 发生时，程序一层一层往回退（这叫栈展开），每退出一层，也会把那一层的值丢弃。所以不管怎么离开，`_session` 的 `drop()` 都躲不掉。

代码开头的注释提醒了一件事：这两个测试不能同时跑。为什么？`DROPPED` 只有一个，是大家共用的。要是两个测试同时跑，一个刚把它拨到 `false`，另一个的 `drop()` 又把它拨到 `true`，谁也说不清这个 `true` 是谁留下的。

> **📖 名词解释**
> - **RAII（Resource Acquisition Is Initialization，资源获取即初始化）**：名字很绕口，意思很简单：把一件用完要收拾的东西交给一个变量保管；变量被丢弃的时候，Rust 自动替你收拾。第 11 章技巧 12 讲的就是它。
> - **`Drop` 和 `drop()`**：`Drop` 是一张能力清单（trait），上面只有一个方法 `drop()`。一个类型实现了它，这个类型的值被丢弃（drop，也就是再没有人拿着、被 Rust 清理掉）时，`drop()` 就会自动运行。
> - **全局变量（`static`）**：`static DROPPED ...` 定义的是一个整个程序只有一份、程序运行期间一直存在的变量。
> - **`AtomicBool`（原子布尔值）**：一个只有“真”“假”两挡的开关，特点是几个线程（程序里独立干活的流水线，可以想成几个工人）同时去拨它也不会乱。`DROPPED.store(true, ...)` 是把它拨成 `true`；`DROPPED.load(...)` 是看一眼它现在是真还是假。
> - **`Ordering::SeqCst`**：读写 `AtomicBool` 时必须带上的一个说明，规定“大家看到的操作先后顺序完全一致”。它是几种选择里最严格的一种，照着写就行。
> - **闭包（closure）**：一个可以存起来、以后再调用的小函数。`(|| { ... })()` 是造出一个闭包，并马上调用它一次。
> - **`catch_unwind`**：接住一次 panic，把它变成一个可以检查的结果，不让整个测试程序跟着停下来。
> - **栈展开（unwinding）**：panic 发生时，程序一层一层往回退，顺手把每一层的值都丢弃掉。
> - **`assert!`**：断言。括号里的条件不成立，测试就失败；逗号后面引号里的那句英文，是失败时才打印的话，意思是“提前返回时 Drop 必须触发”和“panic 时 Drop 必须触发”。

### 用到你自己的代码库

下面是一份按优先级排好的计划：给工作区里的各个 crate 加上类型层面的测试。

| crate | 测试类型 | 测什么 |
|-------|-----------|-------------|
| `protocol_lib` | “编译失败”测试 | `Session<Idle>` 不能调用 `send_command()` |
| `protocol_lib` | 属性测试 | 任何一串字节交给 `TryFrom`：要么成功，要么返回 `Err`（不会 panic） |
| `thermal_diag` | “编译失败”测试 | 没有 `HasSpi` 混入，就造不出 `FanReading` |
| `accel_diag` | 属性测试 | GPU 传感器的解析：随机字节 → 要么通过校验，要么被拒绝 |
| `config_loader` | 属性测试 | 随机字符串交给 `DiagLevel` 的 `FromStr`：永远不会 panic |
| `pci_topology` | “编译失败”测试 | `Register<Width16>` 不能传到要求 `Width32` 的地方 |
| `event_handler` | “编译失败”测试 | 审计令牌不能克隆 |
| `diag_framework` | “编译失败”测试 | `DerBuilder<Missing, _>` 不能调用 `finish()` |

> **📖 名词解释**
> - **工作区（workspace）**：一个大项目里装着好几个包（crate），放在同一块地方一起管理。表里第一列就是这本书示例项目里几个 crate 的名字。
> - **混入（mixin）和 `HasSpi`**：第 8 章的内容。混入是把一份现成的功能“拌”进自己的类型里；`HasSpi` 是其中的一张配料清单，意思是“我有 SPI 总线”。`FanReading` 是“风扇读数”的类型。
> - **`FromStr` 和 `DiagLevel`**：第 11 章技巧 5 的内容。`FromStr` 是一张能力清单，意思是“能从一段文字转过来”；`DiagLevel` 是诊断级别。
> - **`Register<Width16>` 和 `Width32`**：第 9 章的内容。前者是一个 16 位宽的寄存器句柄，后者表示 32 位宽。宽度不同，就是不同的类型，不能互换。
> - **审计令牌（audit token）**：第 10 章的内容。一张只能用一次的凭证，靠它保证同一条审计记录不会记两遍。
> - **`DerBuilder<Missing, _>`**：第 11 章技巧 4 的“类型状态 builder”。`DerBuilder` 后面的尖括号里有两格，记着“必填项填了没有”：`Missing` 是“还没填”，`_` 表示“另一格是什么都行”。还缺着必填项时，`finish()` 这个方法根本不存在。

### 零成本抽象：用汇编来证明

先打个比方。

> **💡 生活比喻**
> 两份一模一样的礼物，一份直接装进盒子；另一份先套上一个贴着“易碎”标签的小袋，再装进盒子。拆开盒子数一数、称一称，两份应该分毫不差：标签袋只在打包和运送的路上起作用，不该让礼物变重，也不该多占地方。
>
> 对应到程序里：礼物是原来的数，比如一个 `u32`；标签袋是 newtype 和幻影类型，它们只在编译期帮编译器把关；“拆开盒子看”，就是查看编译出来的汇编。

一个常见的担心是：“newtype 和幻影类型会不会增加运行时开销？”答案是**不会**——它们编译出来的汇编，和直接用原始类型一模一样。下面是验证的办法：

**设置：**

```bash
cargo install cargo-show-asm
```

这条命令会安装 `cargo-show-asm` 这个工具。装好以后，Cargo 就多了一个子命令 `cargo asm`，专门用来看某个函数编译出来的汇编。

**例子：newtype 对比直接的 `u32`：**

```rust,ignore
// 文件 src/lib.rs
#[derive(Clone, Copy)]
pub struct Rpm(pub u32);

#[derive(Clone, Copy)]
pub struct Celsius(pub f64);

// newtype 的加法
#[inline(never)]
pub fn add_rpm(a: Rpm, b: Rpm) -> Rpm {
    Rpm(a.0 + b.0)
}

// 直接用原始类型的加法（用来对比）
#[inline(never)]
pub fn add_raw(a: u32, b: u32) -> u32 {
    a + b
}
```

两个函数上面都写着 `#[inline(never)]`，这是有原因的。编译器嫌调用小函数麻烦，常常把小函数的代码直接“抄”到调用它的地方，这叫内联（inline）。一旦抄进去，函数本身就不见了，没法单独看它的汇编。`#[inline(never)]` 是在告诉编译器：“这个函数别抄进去，让它原样留着。”这样两个函数才能一对一地比较。

**运行：**

```bash
cargo asm my_crate::add_rpm
cargo asm my_crate::add_raw
```

**结果——两边的汇编一模一样：**

```asm
; add_rpm (newtype)           ; add_raw (raw u32)
my_crate::add_rpm:            my_crate::add_raw:
  lea eax, [rdi + rsi]         lea eax, [rdi + rsi]
  ret                          ret
```

这个 `asm` 代码块把两段汇编并排放在一起：左边一列是 `add_rpm`（newtype 版本），右边一列是 `add_raw`（直接用 `u32` 的版本）。每行开头的 `;` 在汇编里表示“后面是注释”。看中间那两行，左右两边的指令一个字都不差：

- `lea eax, [rdi + rsi]`：一条加法指令。两个输入的数，分别放在 CPU 内部叫 `rdi` 和 `rsi` 的小格子（寄存器）里；这条指令把它们加起来，结果放进叫 `eax` 的格子。
- `ret`：返回，把结果交出去。

`Rpm` 这层包装，在编译期就被完完全全擦掉了。`PhantomData<S>`（0 个字节）、ZST 令牌（0 个字节），还有这本书里用到的所有其他类型层面的标记，也都是这样。

**验证你自己的类型：**

```bash
# Show assembly for a specific function
cargo asm --lib ipmi_lib::session::execute

# Show that PhantomData adds zero bytes
cargo asm --lib --rust ipmi_lib::session::IpmiSession
```

这个 `bash` 代码块里的英文注释保持原样，两句的意思分别是“显示某个具体函数的汇编”和“显示 PhantomData 一个字节都没多加”。两条命令里，`--lib` 的意思是只看库本身的代码，不看测试和示例。第一条显示 `ipmi_lib::session::execute` 这个函数的汇编。第二条多加了 `--rust`，它会把 Rust 源码和对应的汇编交错着显示出来，这样就能看到：`PhantomData` 一个字节也没有多占。

> **📖 名词解释**
> - **运行时开销（runtime overhead）**：因为多包了一层、多了一道手续，程序跑起来变慢或者多占内存。
> - **原始类型（raw types）**：没有包裹过的普通类型，比如光秃秃的 `u32`、`f64`。
> - **子命令**：Cargo 的一个“附加功能”，写成 `cargo 某个词`。`cargo asm` 就是 `cargo-show-asm` 添上的子命令。
> - **`Rpm(a.0 + b.0)`**：`a.0` 是“`a` 里包着的那个 `u32`”。这句是说：把两个数取出来相加，再包回一个 `Rpm`。

> **关键要点：** 这本书里的每一种模式都是**零运行时成本**。
> 活儿全由类型系统来干，而且在编译过程中被完完全全擦掉。
> 你得到的是 Haskell 那样的安全，和 C 那样的性能。

> **📖 名词解释**
> - **Haskell**：另一种编程语言，以类型系统严格著称。**C**：另一种出现得更早的编程语言，以运行速度快著称。

## 关键要点

1. **`trybuild` 测试的是“不合法的代码编译不过”**——想在一次又一次重构之后守住类型层面的不变量，它必不可少。
2. **`proptest` 对校验边界做模糊测试**——它生成成千上万个随机输入，去冲击各个 `TryFrom` 实现。
3. **RAII 验证测试的是 `Drop` 确实运行了**——用 `Arc` 计数器或者模拟标志，就能证明清理确实发生过。
4. **`cargo-show-asm` 证明“零成本”**——幻影类型、ZST 和 newtype 编译出来的汇编，和原始的 C 代码一样。
5. **给每一种“不可能出现”的状态都加上“编译失败”测试**——要是有人不小心给一个只能用一次的类型派生了 `Clone`，测试就会把它揪出来。

> **📖 名词解释**
> - **`Arc` 计数器**：`Arc` 是几个人共用一件东西时用的“收纳盒”，上面记着“现在有几人在用”。盯着这个数，就能知道清理有没有发生。
> - **模拟标志（mock flag）**：一个只用来做检查的“假”开关，比如代码里的 `DROPPED`。

---

*《Rust 类型驱动的正确性》全书完*
