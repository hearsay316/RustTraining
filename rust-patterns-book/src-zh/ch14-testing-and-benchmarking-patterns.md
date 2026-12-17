# 14. 测试与基准测试模式 🟢

> **你将学到：**
> - Rust 自带的三个测试层级：单元测试、集成测试和文档测试，各自写在哪里、管什么
> - 用 `proptest` 做基于属性的测试，帮你找出边界情况
> - 用 `criterion` 做可靠的性能基准测试
> - 不用笨重的框架，也能做“模拟”（mocking）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **测试（test）**：你专门写的一段小程序，用来自动检查“别的代码做得对不对”。比如算 5 的阶乘，结果必须等于 120，不是就算失败。
> - **`cargo test`**：一条命令。Cargo 是 Rust 的管家工具（帮你下载依赖、编译、跑测试）。这条命令让它把你写的测试全找出来，一个一个跑完，再报告哪些通过、哪些没通过。
> - **边界情况**：最“靠边”的那些输入，比如空列表、0、特别大的数。它们最容易让代码出岔子，也最容易被忘掉。
> - **基准测试（benchmark）**：给代码计时，看它跑一次要多久。它不管对错，只量快慢。
> - **模拟（mocking）**：测试时用“假零件”顶替真的时钟、真的网络，让测试又快又稳。

## 单元测试、集成测试、文档测试

先打个比方。

> **💡 生活比喻**
> 一家玩具厂，出厂前有三道检查。
>
> - **查零件**：工人每做完一个零件，当场拿在手里量一量。零件就在他手上，想翻到背面看、想拆开看，都可以。
> - **整机试用**：玩具全装好了，质检员站在顾客的角度，只按说明书上写的按钮来试，不拆机壳。
> - **核对说明书**：把说明书上的操作示例照着做一遍，确认说明书写的和玩具实际做的对得上。
>
> 对应到程序里：零件是一个模块内部的函数（比如下面算阶乘的 `factorial`），质检员是“从外面使用这个 crate 的人”，说明书是写在代码旁边的文档注释。

Rust 内置了三个测试层级，正好对应这三道检查：

- **单元测试（unit test）**：和被测代码放在同一个文件里，检查模块内部逻辑。因为“住在一起”，它连不对外公开的私有部分也能直接拿来测。
- **集成测试（integration test）**：单独放在 `tests/` 目录里，只能用 crate 对外公开的部分。crate 是一个“包”，可以是一整个程序，也可以是一个库。集成测试查的是“对使用者答应过的事”有没有做到，而不是内部怎么实现。
- **文档测试（doc test）**：写在文档注释里的示例代码，会被当成测试真的跑一遍，保证文档里的例子不是骗人的。

先看第一道检查，查零件：

```rust
// === 单元测试：和被测的代码放在同一个文件里 ===
// 单元测试查的是模块“里面”的逻辑对不对。
// 因为住在一起，它连模块里不对外公开的私有部分也能直接拿来测（靠下面的 use super::*）。
pub fn factorial(n: u64) -> u64 {
    // → Iterator::product：把范围里的数一个接一个乘起来，得到总的乘积。
    //   签名（函数的“样子”：括号里是给它什么，-> 后面是它交回什么）：
    //   fn product<Self>(self) -> Self::Item where Self: Iterator + Sized
    //   (1..=n) 是 RangeInclusive<u64>，也就是“从 1 到 n、两头都算”的整数范围；
    //   它每次吐出来的数是 u64，所以乘积也是 u64。
    //   范围里一个数都没有时（比如 1..=0），product 返回 1。这是定好的规矩：
    //   “什么都没乘”的结果算作 1，任何数乘 1 都不变（这个 1 的学名叫乘法单位元）。
    (1..=n).product()
}

// → #[cfg(test)]：一个“条件编译”的标注。意思是：只有跑 `cargo test` 的时候，
//   才把下面这个 tests 模块编译进去；平时正常编译程序时直接跳过它，
//   所以它不会让做出来的程序变大哪怕一点点。
#[cfg(test)]
mod tests {
    // → use super::*：把上一层模块（也就是被测的那个模块）里的东西全都拿进来，
    //   公开的、不公开的都包括。这样测试函数才能直接调用 factorial 这样的内部函数。
    use super::*;

    // → #[test]：一个“属性宏”（写给编译器看的标注），把一个普通函数标记成“这是一个测试”。
    //   cargo test 会自己找出所有带 #[test] 的函数，把它们一个一个运行。
    //   这种函数要么什么都不返回（也就是返回 ()），要么返回 Result。
    #[test]
    fn test_factorial_zero() {
        // (1..=0).product() 返回 1 —— 范围里没有数，按规定结果是 1（乘法单位元）
        // → assert_eq!(left, right)：断言“左边和右边相等”。
        //   怎么算“相等”，由 PartialEq 这张能力清单规定。
        //   不相等时程序就 panic，并把两边的值都打印出来
        //   （所以这种值得能被打印，也就是实现 Debug）。这是最常用的断言宏。
        assert_eq!(factorial(0), 1);
    }

    #[test]
    fn test_factorial_five() {
        assert_eq!(factorial(5), 120);
    }

    #[test]
    // → #[cfg(debug_assertions)]：只有 debug 构建（dev profile，平时开发时用的那一种）才会带上这个测试。
    //   debug_assertions 是一个配置开关，默认在“不做优化”的构建里是打开的。
    #[cfg(debug_assertions)] // 只有 debug 模式才做溢出检查
    // → #[should_panic(expected = "...")]：一个属性（标注），意思是“这个测试必须 panic 才算通过”，
    //   而且 panic 时报出来的消息里要包含 "overflow" 这个词。要是它没 panic，测试反而算失败。
    #[should_panic(expected = "overflow")]
    fn test_factorial_overflow() {
        // ⚠️ 这个测试只有在 debug 模式（开着溢出检查）下才会通过。
        // 在 release 模式（`cargo test --release`）下，u64 的运算算到头会“悄悄回绕”
        // （像里程表转到头，又从 0 开始），不会 panic。
        // 想在 release 模式下也有保护，可以改用 `checked_mul`，或者在 profile 里设置 `overflow-checks = true`。
        factorial(100); // 这里应该因为溢出而 panic
    }

    #[test]
    // → 测试函数也可以返回 Result<(), E>，这样在测试里就能用 ? 运算符了。
    //   返回 Err 时测试算失败；返回 Ok(()) 时算通过。Box<dyn Error> 是个“什么错误都能装”的盒子。
    fn test_with_result() -> Result<(), Box<dyn std::error::Error>> {
        // 测试可以返回 Result —— 这样里面就能用 ? 了！
        // → str::parse::<F>()：把一段文字转成想要的类型 F（要求 F 会 FromStr，也就是“知道怎么从文字变成自己”），
        //   成功就返回 Ok(F)，失败就返回 Err(F::Err)，合起来就是 Result<F, F::Err>。这里 F 是 u64。
        let value: u64 = "42".parse()?;
        assert_eq!(value, 42);
        Ok(())
    }
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **模块（module）**：用 `mod 名字 { ... }` 围出来的一块代码，可以想成文件里的一个小房间。`super` 的意思是“外面那一间”，所以 `use super::*` 就是把外面房间里的东西全拿进来。
> - **属性（attribute）**：以 `#` 开头、写在代码上方的标注，是给编译器看的说明，比如 `#[test]` 的意思是“这是一个测试”。其中能替你多生成一些代码的，叫**属性宏**。宏（macro）是会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。
> - **panic**：程序发现事情不对劲，当场报错停下，并打印一条消息说明出了什么错。
> - **断言（assert）**：一句“我断定……”。断定不成立，测试就失败。
> - **`PartialEq` 与 `Debug`**：两张能力清单。trait 就是能力清单：规定“会做哪些事”，一个类型实现了某个 trait，就说明它会做清单上的事。`PartialEq` 规定两个值怎么算相等；`Debug` 规定怎么把一个值打印出来给人看。
> - **`Result` 与 `?`**：`Result` 表示一次操作的成功或失败：成功是 `Ok`，失败是 `Err`。`?` 写在一个可能失败的调用后面：成功了就把值取出来接着往下走，失败了就把错误原样交出去。所以测试函数返回 `Result` 时，中间哪一步失败，测试就直接算失败，连错误信息也一起留下。
> - **debug 构建 / release 构建**：同一个程序可以做成两种版本。debug 版是平时写代码、跑测试用的，编译快，还自带一些检查，比如“数字算到头就报错”，这叫**溢出检查**。release 版是准备发布时用的，跑得快，但这些检查默认关着。每一种版本的编译设置，在 Cargo 里叫一个 **profile**。

对照比喻：`factorial` 就是那个“零件”。单元测试和它住在同一个文件里，所以能直接拿来测，连不对外公开的函数也不在话下。

这段代码最要当心的是那个带 ⚠️ 的测试。它头上多了一个 `#[cfg(debug_assertions)]`，意思是：只有在 debug 模式下才带上这个测试。为什么要加？因为在 release 模式下，u64 算到头只会悄悄回绕、不会 panic，这时候再要求它“必须 panic”，测试就会失败。所以要记住：**在 debug 下会 panic 的运算，换到 release 下，可能一声不响地给出一个错的数。**

第二道检查是“整机试用”。集成测试不在零件车间里，它单独放在项目的 `tests/` 目录下，把自己当成一个从外面来的使用者：

```rust
// --- 集成测试：放在 tests/ 目录里 ---
// tests/integration_test.rs
// 这些测试**只能**使用 crate 对外公开的部分（公共 API）
// → 集成测试会被当成一个独立的 crate 来编译，所以只能 import 被测 crate 里标了 pub 的东西。
//   它验证的是对外契约（对外答应使用者的事），而不是内部的实现细节。

use my_crate::factorial;

#[test]
fn test_factorial_from_outside() {
    assert_eq!(factorial(10), 3_628_800);
}
```

对照比喻：质检员不拆机壳。`use my_crate::factorial;` 就是“照着说明书按按钮”：写上 crate 的名字，从外面把公开的函数拿来用。模块里没公开的东西，这里连提都提不到。

第三道检查是“核对说明书”。Rust 里，写在函数上方的 `///` 叫**文档注释**：它既是给读代码的人看的说明，里面写的示例代码还会被当成测试、真的运行一遍：

```rust
// --- 文档测试：写在文档注释里 ---
// → 文档注释 /// 里写的是 Markdown。写在它里面的 ```rust 代码块，
//   会被 rustdoc（Rust 自带的做文档的工具）抽出来、编译，再当成测试运行
//   （跑 cargo test 时会自动带上文档测试）。
/// 计算 `n` 的阶乘。
///
/// # Examples（示例）
///
/// ```
/// use my_crate::factorial;
/// assert_eq!(factorial(5), 120);
/// ```
///
/// # Panics（什么时候会 panic）
///
/// 如果结果超出了 `u64` 能装下的范围，就会 panic。
///
/// ```should_panic
/// my_crate::factorial(100);
/// ```
pub fn factorial(n: u64) -> u64 {
    (1..=n).product()
}
// 这些文档测试由 `cargo test` 负责编译和运行 —— 有了它们，文档里的示例就始终和代码保持一致。
// → 代码块上标的 ```should_panic，意思是这个示例**必须** panic 才算通过。
//   它用来演示那些会触发 panic 的边界情况。
```

> **📖 名词解释**（上面代码里出现的词）
> - **文档注释（doc comment）**：以 `///` 开头、写在函数上方的说明，用来说明“这个函数是干什么的、怎么用”。
> - **Markdown**：一种写文档的写法：用 `#` 表示标题，用三个反引号围出代码块。文档注释里写的就是 Markdown。
> - **rustdoc**：Rust 自带的做文档的工具。它把文档注释收在一起，做成能直接看的网页；文档注释里的代码块，也会被它抽出来编译、运行。

文档测试最大的好处是：示例和代码住在同一个地方。代码一改，示例要是跟不上（编译不过，或者结果变了），测试马上就失败，不用靠人记得去核对。还有一点别看漏：标着 `should_panic` 的那个代码块，意思和前面单元测试里的 `#[should_panic]` 一样——**必须 panic 才算通过**。要是它顺顺当当地算出了结果，测试反而失败。

### 测试夹具与初始化（准备工作只写一次）

很多测试开跑之前，都得先把“台子”摆好：建一个空数据库、填几条测试数据、开一个临时文件夹。先打个比方。

> **💡 生活比喻**
> 餐厅开餐前要备菜：洗好、切好、分装摆盘。要是每道菜开工前，厨师都自己从头备一遍，又慢又重复。聪明的后厨会让备菜师傅统一备好，谁要用，端走就是。
>
> 用完还得收拾。好的后厨不靠厨师“记得洗碗”，而是有条规定：谁离开灶台，灶台上的东西就自动有人收走，不用谁惦记。
>
> 对应到程序里：备菜是测试前的准备工作，行话叫**测试夹具**（test fixture）；“离开灶台就自动有人收拾”的那条规定，是 Rust 的 `Drop`。

两个办法都在下面这段代码里：准备工作写成一个辅助函数，谁要用就调用一下；清理工作交给 `Drop`，让 Rust 自动去做。

```rust
#[cfg(test)]
mod tests {
    use super::*;

    // 大家共用的准备工作 —— 把它写成一个辅助函数
    fn setup_database() -> TestDb {
        // ↓ TestDb 是假想的测试数据库。这三步是：建一个空的 → 把里面的表建好 → 填入测试用的数据
        let db = TestDb::new_in_memory();
        db.run_migrations();
        db.seed_test_data();
        db
    }

    #[test]
    fn test_user_creation() {
        // → 每个测试一开头调用 setup_database()，准备工作就交给上面那个函数了，
        //   不用在每个测试里把准备代码再抄一遍。
        let db = setup_database();
        // → Result::unwrap()：把 Result 盒子打开，取出成功的值；万一里面是失败（Err），就 panic。测试里常用这一招。
        let user = db.create_user("Alice", "alice@test.com").unwrap();
        assert_eq!(user.name, "Alice");
    }

    #[test]
    fn test_user_deletion() {
        let db = setup_database();
        db.create_user("Bob", "bob@test.com").unwrap();
        // → Option::is_some / Result::is_ok：回答一个是非题（true 或 false），正好交给 assert! 去断言。
        //   is_some 的意思是“盒子里确实有东西”，is_ok 的意思是“这次操作确实成功了”。
        assert!(db.delete_user("Bob").is_ok());
        assert!(db.get_user("Bob").is_none());
    }

    // 用 Drop 来做清理（这种做法叫 RAII）：
    struct TempDir {
        path: std::path::PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            // Cargo.toml: rand = "0.8"
            // → std::env::temp_dir()：系统的临时文件夹（具体是哪个文件夹，由操作系统决定）。
            //   PathBuf::join 把两段路径拼成一段；rand::random::<u32>() 生成一个随机数，免得名字撞车。
            let path = std::env::temp_dir().join(format!("test_{}", rand::random::<u32>()));
            // → std::fs::create_dir_all：把文件夹建出来，缺的上级文件夹也一并建好；结果用 io::Result<()> 表示。
            std::fs::create_dir_all(&path).unwrap();
            TempDir { path }
        }
    }

    // → impl Drop for T：给 TempDir 装上“到点自动打扫”的功能，这种东西有个学名，叫 RAII 守卫。
    //   TempDir 走到生命尽头（离开作用域）的那一刻，Rust 会自动调用下面的 drop(&mut self)，
    //   不用你亲手清理 —— 这是 Rust 管理资源的核心办法。
    impl Drop for TempDir {
        fn drop(&mut self) {
            // → std::fs::remove_dir_all：把整个文件夹连同里面的东西一起删掉；出错也不管（let _ = 的意思就是“把结果扔掉不看”）。
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn test_file_operations() {
        let dir = TempDir::new(); // 建一个临时文件夹
        std::fs::write(dir.path.join("test.txt"), "hello").unwrap();
        assert!(dir.path.join("test.txt").exists());
    } // dir 在这里被 drop → 临时文件夹被自动删掉
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **测试夹具（test fixture）**：为了能跑测试，事先把东西准备好、事后再收拾干净的一整套安排。
> - **数据库（database）**：专门存放和管理一大堆数据的地方，比如一个网站所有用户的名单。
> - **作用域（scope）**：一对花括号 `{ }` 围出来的范围。变量通常活到这对花括号的末尾为止。
> - **`Drop` 与 RAII**：给一个类型写好 `Drop`，Rust 就保证：它的值活到头（离开作用域）时，自动调用它的 `drop` 方法做清理。靠这个机制来管理资源的做法，学名叫 RAII。一句话：不用记得收拾，Rust 替你收拾。
> - **`unwrap()`**：把 `Result` 盒子打开，取出成功的值；万一里面是失败（`Err`），就 panic。测试里常用它，因为一出错马上就知道。
> - **`Option`**：一个盒子里可能有东西（`Some`），也可能没有（`None`）。`is_some()` 问“有吗”，`is_none()` 问“是没有吗”；`Result` 的 `is_ok()` 问“成功了吗”。

对照比喻：`setup_database()` 就是那位备菜师傅。两个测试开头各调用一次，各自拿到一份新建的数据库。`TempDir` 则是“离开灶台就自动有人收拾”的那条规定：看 `test_file_operations` 的最后一行，测试一结束，临时文件夹就被删掉，而测试里一行清理代码都没写。

### 基于属性的测试（proptest）

先打个比方。

> **💡 生活比喻**
> 老师想确认你真的懂“交换两个加数，和不变”。办法一：亲手出三道题——1 + 2、5 + 7、100 + 25——一道一道对答案。办法二：用一台出题机，随机出几百道题，题题都按同一条规律来判。
>
> 出题机还有个本事：一旦哪道题做错了，它会自己把这道题越改越简单——数字变小、题目变短——只要还是错，就接着改，最后交给你一道“最短的错题”，让你一眼看出问题在哪。
>
> 对应到程序里：出题机是 `proptest` 这个库；“出哪一类的题”的规则，叫**策略**（Strategy）；“题题都按它来判”的那条规律，叫**属性**（property）；“越改越简单”，叫**缩减**（shrinking）。

> **📖 名词解释**
> - **属性（property）**：一条对任何输入都该成立的规律，也叫**不变量**（invariant）。比如“反转两次，等于没反转”。注意：这里的“属性”是 property，和前面“属性宏”里的“属性”（attribute，标注）不是一回事。
> - **基于属性的测试（property-based testing）**：不挑具体的值，只描述一条规律，再让工具用大量随机输入去检查它。
> - **策略（Strategy）**：告诉 `proptest` 可以生成什么样的输入，比如“任意一个整数”“一个整数列表”。
> - **种子（seed）**：生成随机数时的起点。记下它，下次就能生成一模一样的“随机”输入。

普通的测试，是你自己挑几个值，一个一个试。基于属性的测试反过来：你不挑值，只说清楚“不管输入是什么，结果都得满足的规律”。这就是下面这句话的意思——与其测试几个特定的值，不如去测那些应该始终成立的*属性*：

```rust
// Cargo.toml: proptest = "1"
// → proptest：一个“基于属性的测试”工具库。它会随机生成大量输入，一个个去检查你说的那条“属性”
//   （也就是不变量：永远该成立的规矩）是不是始终成立；发现失败时，它会自动把出错的用例一步步简化，
//   缩到最小的、能重现问题的输入。
// → use proptest::prelude::*：把常用东西一次拿进来：策略（Strategy）、proptest! 宏、prop_assert! 等。
use proptest::prelude::*;

fn reverse(v: &[i32]) -> Vec<i32> {
    // → iter().rev().cloned().collect()：倒着走一遍（拿到的是借用），把数复制出来，最后收进一个 Vec。
    v.iter().rev().cloned().collect()
}

// → proptest! { ... }：一个宏，里面可以放好几个基于属性的测试函数。
//   每个测试用 "name(args in strategy)" 的写法，声明“这个参数的值由哪个策略生成”。
proptest! {
    #[test]
    // → prop::collection::vec(strategy, range)：生成一个长度随机（0..100）的 Vec，
    //   里面的每个数由 any::<i32>() 这个策略生成（任意的 i32，包括最大、最小这类边界值）。
    fn test_reverse_twice_is_identity(v in prop::collection::vec(any::<i32>(), 0..100)) {
        // 属性：反转两次，应该得到原来的向量
        assert_eq!(reverse(&reverse(&v)), v);
    }

    #[test]
    fn test_reverse_preserves_length(v in prop::collection::vec(any::<i32>(), 0..100)) {
        assert_eq!(reverse(&v).len(), v.len());
    }

    #[test]
    fn test_sort_is_idempotent(mut v in prop::collection::vec(any::<i32>(), 0..100)) {
        // → Vec::sort：原地排序（直接改自己，所以要可写借用 self，这就是参数前面写 mut 的原因）。
        v.sort();
        let sorted_once = v.clone();
        v.sort();
        assert_eq!(v, sorted_once); // 排序两次 = 排序一次（这叫“幂等”：做一遍和做几遍，结果一样）
    }

    #[test]
    // → Strategy::prop_filter：给策略生成的值加一道过滤条件，只留下 is_finite() 为真的 f64
    //   （也就是把 NaN、Infinity 这些“不是正常数”的值排除掉），括号里的描述文字用来说明过滤的原因。
    fn test_parse_roundtrip(x in any::<f64>().prop_filter("finite", |x| x.is_finite())) {
        // 属性：先格式化成文字，再解析回数字，应该得到原来的值
        let s = format!("{x}");
        // → prop_assert!：proptest 版的 assert!。失败时它会记下这次用的随机种子，
        //   有了种子，下次就能原样再生成一遍同样的输入，把问题复现出来。
        //   （f64::EPSILON 是一个极小的正数；两个小数的差比它还小，就当成相等。）
        let parsed: f64 = s.parse().unwrap();
        prop_assert!((x - parsed).abs() < f64::EPSILON);
    }
}
```

对照比喻：`v in prop::collection::vec(any::<i32>(), 0..100)` 是在说“这道题的输入长什么样”——一个长度在 0 到 99 之间的整数列表，`in` 后面跟着的就是出题规则（策略）；`assert_eq!` 那几行写的，则是判卷标准。

> **何时使用 proptest**：当你测的函数能接受的输入五花八门、多到数不清（输入空间很大），而你又希望确信“连自己都没想到的边界情况，它也能正常应付”的时候。proptest 会生成数百个随机输入；一旦发现失败，就把出错的用例缩减到最小的、能重现问题的那一组。

### 使用 criterion 进行基准测试

前面几种测试，查的都是“做得对不对”。基准测试查的是另一件事：跑得快不快。先打个比方。

> **💡 生活比喻**
> 体育课测 50 米，只跑一次就记成绩，很不靠谱：可能那阵子正好顶风，也可能你昨晚没睡好。靠谱的做法是多跑几轮，算出“正常水平大概落在哪个范围”；再和上一次的体测记录比一比，看看是真进步了，还是只是那天状态好。
>
> 对应到程序里：跑 50 米是你的代码跑一遍；“多跑几轮”是 criterion 自动做的多次采样；“水平落在哪个范围”叫**置信区间**；“上次的体测记录”是它保存下来的历史结果。电脑也有“顶风”的时候：后台别的程序正在抢资源，这一瞬间就偏慢。这种干扰叫**噪声**。criterion 用统计的办法处理这些数据，为的就是不让你被噪声骗了。

> **📖 名词解释**
> - **基准测试（benchmark）**：给代码计时，量出它跑一次大概要多久。
> - **采样（sample）**：测一次得到的一组数据。多采几组，结论才稳。
> - **置信区间**：按统计办法算出来的一个范围，意思是“真实的快慢，大概率落在这个范围里”。
> - **`Cargo.toml`**：项目的登记表，写明项目叫什么、要用到哪些别的包。`[dev-dependencies]` 这一栏登记的包，只在开发和测试时用得到。
> - **`cargo bench`**：让 Cargo 把基准测试跑起来（bench 是 benchmark 的简称）。
> - **HTML 报告**：一张用网页形式呈现的成绩单，用浏览器打开就能看。

```rust
// Cargo.toml:
// [dev-dependencies]
// criterion = { version = "0.5", features = ["html_reports"] }
//
// [[bench]]
// name = "my_benchmarks"
// harness = false   // → 关掉默认的入口（libtest，Rust 自带的测试工具），
//                   //   改用 criterion 自带的 main 入口。

// benches/my_benchmarks.rs
// → criterion：一个在统计上很严谨的基准测试库。它会自动把你的代码跑很多遍（多次采样），
//   算出置信区间（“真实速度大概率落在哪个范围里”），还生成 HTML 报告，拿它和以前的结果对比，
//   免得你被偶然的快慢（噪声）骗了，做出误判。
use criterion::{criterion_group, criterion_main, Criterion, black_box};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 | 1 => n,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

// → 基准测试函数的写法固定是：fn(&mut Criterion)。criterion 会把一个管基准测试的“总管” c 传进来。
fn bench_fibonacci(c: &mut Criterion) {
    // → Criterion::bench_function(id, routine)：登记一项基准测试。
    //   id 是这项测试的名字，routine 是一个闭包，它会收到一个负责计时的助手 b（Bencher）。
    c.bench_function("fibonacci 20", |b| {
        // → Bencher::iter：把闭包里的代码反复跑很多遍，量出平均每次花多久。
        //   black_box：一个“看不见里面的黑箱子”。把结果交给它，编译器就猜不到这个结果会怎么用，
        //   也就不敢把这次计算当成“反正没用到”而删掉。这样量到的才是真实的计算开销。
        b.iter(|| fibonacci(black_box(20)))
    });

    // 对比不同的实现：
    // → Criterion::benchmark_group：建一个“测试小组”，小组里的几项会在报告里排在一起，方便横向比较。
    let mut group = c.benchmark_group("fibonacci_compare");
    for size in [10, 15, 20, 25] {
        // → group.bench_with_input(id, input, routine)：用不同的输入各跑一项基准。
        //   id 由 BenchmarkId::from_parameter 做出来（带着参数值的名字），
        //   这样每个 size 在报告里都是单独的一项。
        group.bench_with_input(
            criterion::BenchmarkId::from_parameter(size),
            &size,
            |b, &size| b.iter(|| fibonacci(black_box(size))),
        );
    }
    // → BenchmarkGroup::finish：宣布“这组测完了”，把结果写进报告。这一句必须调用。
    group.finish();
}

// → criterion_group!：一个宏，把几个 bench 函数打包成一个组函数。
criterion_group!(benches, bench_fibonacci);
// → criterion_main!：一个宏，替你生成程序的 main() 入口，运行给定的组。
criterion_main!(benches);

// 运行：cargo bench
// 结果放在 target/criterion/ 文件夹里，附带 HTML 报告
```

对照比喻：`bench_function("fibonacci 20", ...)` 是“测 50 米”这一项，名字里的 20 是这次用的输入；`benchmark_group("fibonacci_compare")` 是把输入为 10、15、20、25 的四项放进同一张成绩单，方便横向比较。

### 不用框架，也能做模拟（mock）

先打个比方。

> **💡 生活比喻**
> 学校做消防演习，不会真点一把火。警铃是假的，烟是假的，可同学们走的每一步都是真的。这样既安全，又便宜，想什么时候练就什么时候练，每次的结果还都一样。
>
> 对应到程序里：真火灾是“真的时钟”“真的网络”——它们慢、不稳定，测试时你也管不着（时间一直在走，网络说断就断）。演习用的假警铃，就是**模拟**出来的假零件：一个想拨到几点就拨到几点的假时钟，一个永远只回一句话的假网络。被检查的那段代码走的每一步，还是真的。

Rust 的 trait 系统提供了天然的依赖注入，不需要模拟框架。做法分三步，下面代码里也是这个顺序：

1. 把“会做哪些事”写成 trait。trait 是一张能力清单：规定“会做哪些事”，一个类型实现了某个 trait，就说明它会做清单上的事。比如“时钟要能报出现在的时间”。
2. 被检查的代码不写死用哪个具体类型，只要求“给我一个照着这份清单做出来的零件就行”。零件是从外面插进来的，这件事叫**依赖注入**：“依赖”是代码要用到的外部零件，“注入”是把零件从外面塞进去。
3. 测试时，照着清单做几个假零件塞进去。这种专门顶替真零件的假货，叫**测试替身**（test double）。

> **📖 名词解释**
> - **泛型**：带“空格”的代码模板，用的时候把具体类型填进去。下面的 `<C: Clock, H: HttpClient>` 就是两个空格，名字分别叫 C 和 H；空格后面跟着的要求（`: Clock`）是在说“填进来的类型，必须实现了这张清单”。
> - **模拟实现（mock）**：为了测试特意做出来的假实现，也就是上面说的假零件。
> - **HTTP 客户端**：替你去网上取东西的帮手。HTTP 是浏览器和网站在网上说话时遵守的规矩。
> - **抽象（abstraction）**：只说“要会做什么”，不说“具体怎么做”。trait 就是一种抽象。

```rust
// 先把“会做什么事”写成 trait
// → trait 定义的是一组方法的“合同”：只说有哪些方法、每个方法收什么交什么，不管具体怎么做。
//   真零件（正式使用时的实现）和假零件（测试替身）都照着这份合同来做，这样才能换来换去（这就是依赖注入）。
trait Clock {
    // → std::time::Instant：一个时间读数，只会往前走、不会倒退（单调递增）。适合用来量“过了多久”，
    //   不是墙上钟表显示的几点几分。
    fn now(&self) -> std::time::Instant;
}

trait HttpClient {
    fn get(&self, url: &str) -> Result<String, String>;
}

// 正式使用时的实现（真零件）
struct RealClock;
impl Clock for RealClock {
    fn now(&self) -> std::time::Instant { std::time::Instant::now() }
}

// 这个服务依赖的是“合同”（抽象），不是某个具体类型
// → 泛型参数 <C: Clock, H: HttpClient>：要求 C 必须实现了 Clock、H 必须实现了 HttpClient。
//   这样 CacheService 谁都能收：凡是照着这两份合同做出来的类型都行（假零件也包括在内）。
struct CacheService<C: Clock, H: HttpClient> {
    clock: C,
    client: H,
    ttl: std::time::Duration,
}

// → impl<C: Clock, H: HttpClient> CacheService<C, H>：
//   给所有满足要求的 C、H，统一实现 CacheService 的方法。
impl<C: Clock, H: HttpClient> CacheService<C, H> {
    fn fetch(&self, url: &str) -> Result<String, String> {
        // 这里用的是 self.clock 和 self.client —— 它们都是从外面插进来的，可以换成假的
        self.client.get(url)
    }
}

// 用假零件来测试 —— 什么框架都不用！
#[cfg(test)]
mod tests {
    use super::*;

    // 假时钟：不管什么时候问，都回答同一个事先定好的时间，这样测试结果每次都一样。
    struct MockClock {
        fixed_time: std::time::Instant,
    }
    impl Clock for MockClock {
        fn now(&self) -> std::time::Instant { self.fixed_time }
    }

    // 假的 HTTP 客户端：永远回答事先准备好的那句话，不真的去连网。
    struct MockHttpClient {
        response: String,
    }
    impl HttpClient for MockHttpClient {
        fn get(&self, _url: &str) -> Result<String, String> {
            Ok(self.response.clone())
        }
    }

    #[test]
    fn test_cache_service() {
        // → 把 MockClock 和 MockHttpClient 插进去，就能检查 CacheService 的逻辑，
        //   既不用真的时钟，也不用真的联网。
        let service = CacheService {
            clock: MockClock { fixed_time: std::time::Instant::now() },
            client: MockHttpClient { response: "cached data".into() },
            ttl: std::time::Duration::from_secs(300),
        };

        assert_eq!(service.fetch("http://example.com").unwrap(), "cached data");
    }
}
```

对照比喻：`Clock` 和 `HttpClient` 是演习要练的两张清单，`RealClock` 是真警铃，`MockClock` 和 `MockHttpClient` 是假警铃。`CacheService<C: Clock, H: HttpClient>` 不关心插进来的是真是假，只要照着清单做就行。所以演习（单元测试）时插假的，真用的时候插真的，中间那段代码一个字都不用改。

> **测试哲学**：集成测试里优先用真的零件（真实依赖），单元测试里用照着 trait 做的假零件。除非你的依赖图（谁依赖谁的关系网）已经很复杂，否则别急着请模拟框架——大多数情况，Rust 的 trait 加泛型就能自然对付。

> **关键要点——测试**
> - 文档测试（`///`）一样顶两用：既是文档，又是回归测试（专门防“以前修好的毛病又犯了”）——它们会被真的编译、真的运行
> - `proptest` 靠生成随机输入，帮你发现那些你永远不会亲手写出来的边界情况
> - `criterion` 提供统计上严谨的基准测试，还附带 HTML 报告
> - 做模拟，靠的是 trait 加泛型，再配上测试替身（test double），而不是模拟框架

> **另请参阅：**[第 13 章——宏](ch13-macros-code-that-writes-code.md) 讲怎么测试宏生成的代码。[第 15 章——API 设计](ch15-crate-architecture-and-api-design.md) 讲模块怎么布局，而这又怎样影响测试该怎么组织。

---

### 练习：用 proptest 做基于属性的测试 ★★（约 25 分钟）

自己写一个 `SortedVec<T: Ord>`。它是一种**包装类型**：里面其实就是一个普通的列表（`Vec`），只是对外多保证一条规矩——里面的数永远是从小到大排好的。这条“永远成立”的规矩，就是它要维护的**不变量**。名字里的 `T: Ord` 是要求：列表里的元素必须能比较大小。

用 `proptest` 验证下面三条属性：
1. 不管按什么顺序、插入多少个数，插完以后里面的 vec 始终是排好序的
2. 它的 `contains()`（问“某个数在不在里面”）给出的答案，要和标准库的 `Vec::contains()` 一致
3. 它的长度（里面一共有几个数）等于插入的次数

<details>
<summary>🔑 解答</summary>

```rust,ignore
#[derive(Debug)]
// → 新类型 SortedVec<T: Ord>：外面套一层，里面其实包着一个 Vec，并且时刻守着“始终有序”这条规矩（不变量）。
//   T: Ord 是要求：元素必须能两两比较大小、排出明确的先后（这叫全序），这是能用二分查找的前提。
struct SortedVec<T: Ord> {
    inner: Vec<T>,
}

impl<T: Ord> SortedVec<T> {
    fn new() -> Self { SortedVec { inner: Vec::new() } }

    // → insert 用二分查找找到该插在哪个位置，插进去以后依然有序（算上挪动元素，花的时间是 O(n)）。
    fn insert(&mut self, value: T) {
        // → slice::binary_search：在已经排好序的列表里做二分查找。
        //   它返回 Result<usize, usize>：Ok(pos) 表示找到了，位置是 pos；Err(pos) 表示没找到，pos 是它本来该待的位置。
        //   unwrap_or_else(|p| p) 的意思是：万一拿到的是 Err(pos)，就把 pos 原样拿出来当插入位置用。
        let pos = self.inner.binary_search(&value).unwrap_or_else(|p| p);
        // → Vec::insert(index, value)：把 value 插到 index 这个位置，后面的元素都往后挪一位。
        self.inner.insert(pos, value);
    }

    fn contains(&self, value: &T) -> bool {
        // → Result::is_ok：binary_search 找到了（返回 Ok）就是 true，没找到就是 false。
        self.inner.binary_search(value).is_ok()
    }

    fn len(&self) -> usize { self.inner.len() }
    fn as_slice(&self) -> &[T] { &self.inner }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #[test]
        // → 策略 -1000i32..1000：只生成 -1000 到 1000 之间的整数。把输入的范围缩小，出了问题更好复现。
        fn always_sorted(values in proptest::collection::vec(-1000i32..1000, 0..100)) {
            let mut sv = SortedVec::new();
            for v in &values {
                sv.insert(*v);
            }
            // → slice::windows(2)：把列表从头到尾“每两个相邻的数”组成一组，一组一组地交出来（像滑动的窗口），
            //   用来检查是不是每一组都满足 w[0] <= w[1]（前一个不大于后一个，叫单调不减）。
            for w in sv.as_slice().windows(2) {
                prop_assert!(w[0] <= w[1]);
            }
            prop_assert_eq!(sv.len(), values.len());
        }

        #[test]
        fn contains_matches_stdlib(values in proptest::collection::vec(0i32..50, 1..30)) {
            let mut sv = SortedVec::new();
            for v in &values {
                sv.insert(*v);
            }
            for v in &values {
                prop_assert!(sv.contains(v));
            }
            // → prop_assert!(!...)：断言某个数“不在”里面。9999 不在生成的数据范围（0 到 49）里，
            //   专门拿来当“肯定不在集合里”的对照值（哨兵值）。
            prop_assert!(!sv.contains(&9999));
        }
    }
}
```

> **📖 名词解释**（上面代码里出现的词）
> - **二分查找**：在排好序的列表里找东西的办法：每次先看正中间那个，比一下就知道要找的在左半边还是右半边，于是每次都能排除一半。
> - **哨兵值**：专门放在正常范围之外、用来做对照的值。
> - **全序**：任意两个元素都能比出谁先谁后，而且这个先后不会自相矛盾。
> - **O(n)**：形容花的时间：它和列表的长度成正比。

</details>

***
