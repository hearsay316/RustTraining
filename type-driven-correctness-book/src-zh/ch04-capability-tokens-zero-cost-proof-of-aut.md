# 能力令牌——零成本的权限证明 🟡

> **你将学到什么：** 零大小类型（zero-sized type，ZST）怎样充当编译期的证明令牌，强制执行权限等级、上电顺序和可以收回的权限——而且在运行时零开销。
>
> **另请参阅：** [第 3 章](ch03-single-use-types-cryptographic-guarantee.md)（一次性类型）、[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（类型状态）、[第 8 章](ch08-capability-mixins-compile-time-hardware-.md)（混入）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（综合运用）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **能力令牌（capability token）**：程序里的一种“通行证”。想调用某个函数，得先把这张通行证拿出来，证明你有这个权限。本章讲的就是它。
> - **权限（privilege）**：做某件事的资格。“管理员权限”是最高的一档。“特权操作”就是只有特定权限的人才能做的操作。
> - **零大小类型（zero-sized type，ZST）**：一种不占地方的类型。用它造出来的值，大小是 0 个字节。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器在检查。运行时是“真正开火炒菜”——程序正在跑。
> - **权限等级（privilege hierarchy）**：权限一层比一层高。高层的人能做低层的人能做的一切。
> - **上电顺序（power sequencing）**：机器开机时，各路电源依次接通的先后次序。“上电”就是通电。
> - **可以收回的权限（revocable authority）**：给出去以后，到了时候会自动作废的权限。
> - **一次性类型、类型状态、混入**：“另请参阅”里提到的三种技巧，分别在第 3 章、第 5 章、第 8 章讲。现在不用弄懂它们。

## 问题：谁有权做什么？

先打个比方。

> **💡 生活比喻**
> 把危险的操作想成实验楼里一间间上了锁的实验室。C 语言的办法，是在每间实验室门口各贴一张提醒条：“进门先查证件”。哪一间忘了贴，谁都能进去乱动仪器。这一章讲的办法不一样：门卫（编译器）在你动手之前，就要求你出示一张通行证。没有通行证，连门都进不去。
>
> 对应到这一章：实验室是那些危险的函数；通行证是**能力令牌**；门卫是编译器。它在编译期就把关——程序还没跑，没权限的人已经被拦下了。

在硬件诊断里，有些操作是**危险**的：

- 给 BMC 刷固件
- 重置 PCIe 链路
- 烧写 OTP 熔丝
- 打开高压测试模式

> **📖 名词解释**
> - **硬件诊断（hardware diagnostics）**：给电脑硬件“看病”，检查它有没有故障、工作得正不正常。
> - **服务器（server）**：一直开着、专门替别人干活的电脑，比如网站背后跑程序的那一台。
> - **BMC（Baseboard Management Controller，底板管理控制器）**：服务器主板上的一块小芯片。主机还没开机时，它就先替你管着电源、风扇、传感器这些“后勤”事务。
> - **固件（firmware）**：藏在硬件设备里的软件，设备一通电它就开始干活。“刷固件”就是给设备换上一版新的内置软件。
> - **PCIe 链路（link）**：电脑内部的一条高速连线。CPU 靠它和显卡、固态硬盘这类设备通话。“重置链路”就是让这条连线停下来，重新来一遍。
> - **链路训练（link training）**：PCIe 连线两头的设备互相“对暗号”、把连线调通的过程。训练好了（trained），这条链路才能正常传数据。
> - **OTP 熔丝（one-time programmable fuse，一次性可编程熔丝）**：芯片里一种只能写一次的小开关，写上就改不回来。
> - **高压测试模式（high-voltage test mode）**：芯片的一种特殊工作状态，用比平时高的电压来做测试。
> - **运行时检查（runtime check）**：等程序跑起来、走到那一行时，才去看条件满不满足。它发生在“真正开火炒菜”的阶段。

在 C/C++ 里，这些操作靠运行时检查来把关：

```c
// C —— 在程序运行时才检查有没有权限
int reset_pcie_link(bmc_handle_t bmc, int slot) {
    if (!bmc->is_admin) {        // 运行时检查
        return -EPERM;
    }
    if (!bmc->link_trained) {    // 又一处运行时检查
        return -EINVAL;
    }
    // ……做那件危险的事……
    return 0;
}
```

每一个做危险事情的函数，都得把这几项检查重复写一遍。只要漏写一处，你就埋下了一个**提权漏洞**（privilege escalation bug）。

> **📖 名词解释**
> - **提权漏洞（privilege escalation bug）**：一种安全漏洞。本来权限不够的人，却做了只有更高权限的人才能做的事。
> - **上面这段 C 代码**：`bmc` 是一个“把手”（handle）。抓着它，就能对那台 BMC 下命令。`bmc->is_admin`、`bmc->link_trained` 是它身上两个“是/否”标记。函数先查“是不是管理员”，再查“链路训练好没有”。两项都通过，才去做那件危险的事。`-EPERM`、`-EINVAL` 是两个错误代号：前者是“没权限”，后者是“参数不对”。

## 零大小类型：当“证明令牌”用

**能力令牌**（capability token）是一种零大小类型（ZST），用来证明“调用者有权做某个动作”。在运行时它占**零个字节**——它只存在于类型系统里：

> **💡 生活比喻**
> 实验楼的通行证不是自己画的，得去教务处办。`authenticate_admin()` 就是教务处：它查验过你的身份，才发给你一张管理员通行证。通行证上有一格是教务处的“暗记”，别人仿造不出来。
>
> 还有一点：这张通行证并不是一张真实的纸。门卫只在你进门之前查一次，查完它就不见了，你身上不用带任何东西。
>
> 对应到程序里：通行证是 `AdminToken`。别人仿造不出来，是因为它带一个私有字段 `_private`。“身上不用带任何东西”，就是运行时占零个字节。

> **📖 名词解释**
> - **类型系统（type system）**：Rust 给每个值规定的“身份制度”。每个值属于哪一种类型、能交给谁用，都由它说了算。编译器在编译期照着它检查。
> - **模块（module）和 `pub`**：Rust 的代码分成一个个模块，可以想成一间间办公室。标了 `pub`（public，公开）的东西，别的模块也能用。没标的是私有（private）的，只有本模块能用。
> - **构造函数私有化（private constructor）**：在 Rust 里，造出一个结构体的值，要写出它的每个字段，比如 `AdminToken { _private: () }`。字段 `_private` 没有标 `pub`，所以模块外面的人写不出这个式子。换句话说，造令牌的办法只握在你自己手里。这就叫“私有构造函数”。
> - **`()`**：一种“什么都不装”的类型。`_private: ()` 是说这个字段里没有任何内容，所以 `AdminToken` 的大小是 0 个字节。
> - **`Clone` 和 `Copy`**：两个表示“可以复制”的标记。一个类型实现了 `Copy`，编译器会悄悄替你复制它的值。实现了 `Clone`，你就可以明白地调用 `.clone()` 复制一份。两个都没实现，就没法复制，只能把那唯一的一个值明确地传过去。
> - **`&`（借用）**：向主人借来用一用。`_admin: &AdminToken` 的意思是：函数只是借看一下令牌，用完就还，令牌还是调用者的。
> - **`&mut self`**：对“调用这个方法的那个对象”的可写借用。方法可以改动它。
> - **凭据（credentials）**：用来证明身份的东西，比如密码。`&[u8]` 是“一串字节”。`b"secret"` 是把文字 `secret` 当成一串字节写出来。
> - **`Result` 和 `?`**：`Result` 表示一次操作的成功（`Ok`）或失败（`Err`）。后面的 `?` 的意思是：成功了就取出结果往下走，失败了就把错误原样交还给上一层。
> - **`PhantomData`**：标准库里的一个零大小类型。代码第一行把它引进来了，但这段代码后面并没有用到它。

```rust,ignore
use std::marker::PhantomData;

/// 证明调用者拥有管理员权限。
/// 零大小 —— 编译以后被完全优化掉。
/// 不能 Clone，也不能 Copy —— 必须把令牌本身明确地传过去。
pub struct AdminToken {
    _private: (),   // 防止在本模块之外造出这个令牌
}

/// 证明 PCIe 链路已经训练好、可以用了。
pub struct LinkTrainedToken {
    _private: (),
}

pub struct BmcController { /* ... */ }

impl BmcController {
    /// 以管理员身份通过验证 —— 返回一张能力令牌。
    /// 这是造出 AdminToken 的唯一途径。
    pub fn authenticate_admin(
        &mut self,
        credentials: &[u8],
    ) -> Result<AdminToken, &'static str> {
        // ……验证凭据……
        # let valid = true;
        if valid {
            Ok(AdminToken { _private: () })
        } else {
            Err("authentication failed")
        }
    }

    /// 训练 PCIe 链路 —— 返回“已经训练好”的证明。
    pub fn train_link(&mut self) -> Result<LinkTrainedToken, &'static str> {
        // ……进行链路训练……
        Ok(LinkTrainedToken { _private: () })
    }

    /// 重置一条 PCIe 链路 —— 必须同时拿出管理员证明和链路已训练的证明。
    /// 不需要运行时检查 —— 令牌本身就是证明。
    pub fn reset_pcie_link(
        &mut self,
        _admin: &AdminToken,         // 零成本的权限证明
        _trained: &LinkTrainedToken,  // 零成本的状态证明
        slot: u32,
    ) -> Result<(), &'static str> {
        println!("Resetting PCIe link on slot {slot}");
        Ok(())
    }
}
```

用法如下——类型系统会强制你按这个流程走：

```rust,ignore
fn maintenance_workflow(bmc: &mut BmcController) -> Result<(), &'static str> {
    // 第 1 步：验证身份 —— 拿到管理员证明
    let admin = bmc.authenticate_admin(b"secret")?;

    // 第 2 步：训练链路 —— 拿到“已训练”的证明
    let trained = bmc.train_link()?;

    // 第 3 步：重置 —— 编译器要求两张令牌都拿出来
    bmc.reset_pcie_link(&admin, &trained, 0)?;

    Ok(())
}

// 这段代码编译不过：
fn unprivileged_attempt(bmc: &mut BmcController) -> Result<(), &'static str> {
    let trained = bmc.train_link()?;
    // bmc.reset_pcie_link(???, &trained, 0)?;
    //                     ^^^ 没有 AdminToken —— 调用不了这个函数
    Ok(())
}
```

第二个函数为什么编译不过？它只训练了链路，手里只有 `trained`。`???` 那个位置本该放一张管理员令牌，可它哪里都拿不到：`AdminToken` 只能从 `authenticate_admin()` 领，而它没走这一步。所以类型检查这一关就过不了，危险的事根本轮不到它去做。

编译出来的程序里，`AdminToken` 和 `LinkTrainedToken` 都占**零个字节**。它们只在类型检查期间存在。函数签名 `fn reset_pcie_link(&mut self, _admin: &AdminToken, ...)` 是一项**证明义务（proof obligation）**——“你得拿得出一个 `AdminToken`，才有资格调用它”——而造出 `AdminToken` 的唯一途径，就是通过 `authenticate_admin()`。

> **📖 名词解释**
> - **函数签名（function signature）**：一个函数对外的声明。它规定了这个函数叫什么、要接收哪几样东西（参数）、各自是什么类型、交回来的是什么。
> - **证明义务（proof obligation）**：调用之前必须先履行的“举证责任”。写函数的人相当于在门口立了一块牌子：“想进来，先出示证明。”拿得出证明，调用才被允许。

## 用令牌管住上电顺序

服务器开机上电有严格的顺序：待机电源（standby）→ 辅助电源（auxiliary）→ 主电源（main）→ CPU。顺序反了，硬件可能损坏。能力令牌能强制按顺序来：

> **💡 生活比喻**
> 像闯关：实验楼里有四道门，每道门口都有门卫。走完第一道，门卫发给你一张“第一道已通过”的通行证。凭着它，才能进第二道。走完第二道，再发第二张……想直接冲进最后一道？你手里没有上一张通行证，门卫不放行。
>
> 对应到程序里：四道门是四个函数 `enable_standby()`、`enable_auxiliary()`、`enable_main()`、`power_cpu()`。通行证是四个状态令牌 `StandbyOn`、`AuxiliaryOn`、`MainOn`、`CpuPowered`。每一张都是“上一步已经做完”的证明。

> **📖 名词解释**
> - **待机电源 / 辅助电源 / 主电源（standby / auxiliary / main）**：服务器开机时依次接通的几档电。先是让机器“待命”的待机电源，再是辅助电源，然后是机器正式干活用的主电源，最后才给 CPU 通电。
> - **状态令牌（state token）**：证明“已经处在某个状态”的令牌。这里的四张，分别对应走到了第几步。
> - **前提条件（precondition）**：调用一个函数之前，必须先满足的条件。

```rust,ignore
/// 状态令牌 —— 每一张都证明“上一步已经做完”。
pub struct StandbyOn { _p: () }
pub struct AuxiliaryOn { _p: () }
pub struct MainOn { _p: () }
pub struct CpuPowered { _p: () }

pub struct PowerController { /* ... */ }

impl PowerController {
    /// 第 1 步：打开待机电源。没有前提条件。
    pub fn enable_standby(&mut self) -> Result<StandbyOn, &'static str> {
        println!("Standby power ON");
        Ok(StandbyOn { _p: () })
    }

    /// 第 2 步：打开辅助电源 —— 需要待机电源的证明。
    pub fn enable_auxiliary(
        &mut self,
        _standby: &StandbyOn,
    ) -> Result<AuxiliaryOn, &'static str> {
        println!("Auxiliary power ON");
        Ok(AuxiliaryOn { _p: () })
    }

    /// 第 3 步：打开主电源 —— 需要辅助电源的证明。
    pub fn enable_main(
        &mut self,
        _aux: &AuxiliaryOn,
    ) -> Result<MainOn, &'static str> {
        println!("Main power ON");
        Ok(MainOn { _p: () })
    }

    /// 第 4 步：给 CPU 通电 —— 需要主电源的证明。
    pub fn power_cpu(
        &mut self,
        _main: &MainOn,
    ) -> Result<CpuPowered, &'static str> {
        println!("CPU powered ON");
        Ok(CpuPowered { _p: () })
    }
}

fn power_on_sequence(ctrl: &mut PowerController) -> Result<CpuPowered, &'static str> {
    let standby = ctrl.enable_standby()?;
    let aux = ctrl.enable_auxiliary(&standby)?;
    let main = ctrl.enable_main(&aux)?;
    let cpu = ctrl.power_cpu(&main)?;
    Ok(cpu)
}

// 想跳过某一步：
// fn wrong_order(ctrl: &mut PowerController) {
//     ctrl.power_cpu(???);  // ❌ 不调用 enable_main()，就拿不到 MainOn
// }
```

最后的 `power_on_sequence` 把四步串成了一条线：每一步交回来的令牌，正好是下一步要的证明。`standby` 交给 `enable_auxiliary()`，`aux` 交给 `enable_main()`，`main` 再交给 `power_cpu()`。中间哪一步想跳过去，手里就会缺一张令牌，编译器不放行。

## 能力分等级：一级比一级大

真实的系统里，权限是**分等级**的：管理员能做普通用户能做的一切，还能多做些别的。这种等级关系，可以用 trait 的层级来建模：

> **💡 生活比喻**
> 实验楼的通行证分三级。一级通行证只能进大厅。二级通行证包含一级的全部范围，再加上实验室。三级通行证又包含二级的全部，再加上机房。门卫只问一句：“你的通行证够不够这个等级？”三级通行证自然哪道门都能进。
>
> 对应到程序里：三种通行证是三种令牌 `UserToken`、`OperatorToken`、`AdminCapToken`。“通行证的等级规定”是三张 trait 清单 `Authenticated`、`Operator`、`Admin`。门卫是编译器。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型实现了某个 trait，就说明它会做清单上的事。
> - **trait 层级（trait hierarchy）**：清单也能分上下级。写成 `pub trait Operator: Authenticated {}`，意思是“想算一张 `Operator` 清单，必须先满足 `Authenticated` 清单”。上级清单自动包含下级的要求。
> - **标记 trait（marker trait）**：花括号里空空如也、一项要求都没列的 trait。它像一枚只是盖章的标牌，唯一的作用是给类型贴上“我属于这一类”的标签。`Operator`、`Admin`，以及后面练习答案里的 `CanView`、`CanDiag`、`CanFlash`，都是标记 trait。
> - **`&impl Authenticated`**：意思是“随便什么类型都行，只要它实现了 `Authenticated` 这张清单”。`impl Trait` 是泛型的一种写法。泛型就是带“空格”的代码模板，调用时把具体类型填进去。
> - **传感器（sensor）**：硬件上负责测量温度、电压、转速之类的小元件。
> - **破坏性操作（destructive operation）**：会把原来的东西改掉、抹掉的操作。比如刷固件，会覆盖设备里原来的软件。

```rust,ignore
/// 基础能力 —— 凡是通过了身份验证的人都算。
pub trait Authenticated {
    fn token_id(&self) -> u64;
}

/// 操作员能读传感器，能做不具破坏性的诊断。
pub trait Operator: Authenticated {}

/// 管理员能做操作员能做的一切，再加上破坏性的操作。
pub trait Admin: Operator {}

// 具体的令牌：
pub struct UserToken { id: u64 }
pub struct OperatorToken { id: u64 }
pub struct AdminCapToken { id: u64 }

impl Authenticated for UserToken { fn token_id(&self) -> u64 { self.id } }
impl Authenticated for OperatorToken { fn token_id(&self) -> u64 { self.id } }
impl Operator for OperatorToken {}
impl Authenticated for AdminCapToken { fn token_id(&self) -> u64 { self.id } }
impl Operator for AdminCapToken {}
impl Admin for AdminCapToken {}

pub struct Bmc { /* ... */ }

impl Bmc {
    /// 凡是通过了身份验证的人，都能读传感器。
    pub fn read_sensor(&self, _who: &impl Authenticated, id: u32) -> f64 {
        42.0 // 占位用的假数据
    }

    /// 只有操作员和更高等级的人能跑诊断。
    pub fn run_diag(&mut self, _who: &impl Operator, test: &str) -> bool {
        true // 占位用的假数据
    }

    /// 只有管理员能刷固件。
    pub fn flash_firmware(&mut self, _who: &impl Admin, image: &[u8]) -> Result<(), &'static str> {
        Ok(()) // 占位用的假数据
    }
}
```

`AdminCapToken` 可以传给上面任何一个函数——`Authenticated`、`Operator`、`Admin` 这三张清单它都满足。`UserToken` 只能调用 `read_sensor()`。整个权限模型都由编译器来把关，而且**运行时零开销**。

看代码中间那六行 `impl ... for ...`：一张令牌实现了哪几张清单，是一张一张写明的。`UserToken` 只实现了 `Authenticated`。`OperatorToken` 多一张 `Operator`。`AdminCapToken` 三张都有。

## 有“有效期”的令牌：用生命周期来约束

有时候，一种能力应该有**作用范围**（scoped）——只在某一段生命周期里有效。Rust 的借用检查器（borrow checker）天生就能处理这件事：

> **💡 生活比喻**
> 通行证可以是“临时”的：只在某一次访问期间有效。这次访问结束时，它自动作废——不用谁专门来收回，也不用印一个“到期时刻”。想下次再来？重新申请一张。
>
> 对应到程序里：这一次访问是一次管理员会话 `AdminSession`。临时通行证是 `ScopedAdminToken`。通行证“跟着这一次访问走”，是因为它借用了这次会话（`&`）。盯着“借来的东西还在用时，主人不能把它扔掉”的，是借用检查器。

> **📖 名词解释**
> - **生命周期（lifetime，如 `'session`）**：给“借用关系能维持多久”做的标记。它保证借来的东西还在用时，不会被主人扔掉。`ScopedAdminToken<'session>` 里存着一个 `&'session AdminSession`，意思是：“这张令牌借用了一次会话，它的寿命不能超过这次会话。”
> - **借用检查器（borrow checker）**：编译器里专门管借用规矩的那一部分。它检查的正是前面那一条：东西还在被借用时，主人不能把它扔掉或送人。
> - **会话（session）**：从登录到退出的一次完整过程。
> - **`drop`**：把一个值提前扔掉（销毁）。
> - **过期检查（expiry check）**：程序运行时查一查“这张令牌是不是过期了”。有了生命周期，这种检查就用不着了。
> - **`'_`**：一个省略写法的生命周期标记，意思是“能借用多久，由编译器自己推断”。

```rust,ignore
/// 一次限定范围的管理员会话。令牌借用了这次会话，
/// 所以它的寿命不能比会话长。
pub struct AdminSession {
    _active: bool,
}

pub struct ScopedAdminToken<'session> {
    _session: &'session AdminSession,
}

impl AdminSession {
    pub fn begin(credentials: &[u8]) -> Result<Self, &'static str> {
        // ……验证身份……
        Ok(AdminSession { _active: true })
    }

    /// 创建一个限定范围的令牌 —— 它和会话活得一样长。
    pub fn token(&self) -> ScopedAdminToken<'_> {
        ScopedAdminToken { _session: self }
    }
}

fn scoped_example() -> Result<(), &'static str> {
    let session = AdminSession::begin(b"credentials")?;
    let token = session.token();

    // 在这个范围里使用令牌……
    // 会话被 drop（销毁）时，令牌就被借用检查器判定失效。
    // 不需要运行时的过期检查。

    // drop(session);
    // ❌ 报错：`session` 正被借用，不能把它移走
    //    （借用它的是 `token`，它里面存着 &session）
    //
    // 就算我们不 drop()，只是想在 session 离开作用范围之后
    // 继续用 `token` —— 还是同样的错误：生命周期不匹配。

    Ok(())
}
```

这就是“自动收回”：不需要任何运行时的过期检查，会话一结束，令牌就跟着失效。

### 什么时候该用能力令牌

| 场景 | 该用的写法 |
|----------|---------|
| 需要特权的硬件操作 | ZST 证明令牌（`AdminToken`） |
| 多步骤的先后顺序 | 一串状态令牌（`StandbyOn` → `AuxiliaryOn` → ……） |
| 基于角色的访问控制 | trait 层级（`Authenticated` → `Operator` → `Admin`） |
| 有时间限制的特权 | 受生命周期约束的令牌（`ScopedAdminToken<'a>`） |
| 跨模块的权限 | 令牌类型公开，构造函数私有 |

### 开销小结

| 项目 | 运行时开销 |
|------|:------:|
| 内存里的 ZST 令牌 | 0 字节 |
| 把令牌当参数传递 | 被 LLVM 优化掉 |
| trait 层级的分发 | 静态分发（单态化） |
| 生命周期的约束 | 只在编译期 |

**运行时总开销：零。** 整个权限模型只存在于类型系统里。

> **📖 名词解释**（上面两张表里的词）
> - **零成本（zero-cost）**：写法上多了一层东西（这里是令牌），可编译出来的程序和不用它的程序一样快、一样小。运行时不多花一点开销。
> - **基于角色的访问控制（RBAC，role-based access control）**：按“角色”来分权限的办法。同一种角色权限相同，高级角色包含低级角色的全部权限。表里的“trait 层级”就是照着它设计的。
> - **LLVM**：Rust 编译器背后的大帮手。`rustc` 把代码交给它，由它生成机器指令并做优化。“被 LLVM 优化掉”，是说这些参数里没有任何内容，优化时被整个拿掉了。
> - **静态分发（static dispatch）**：该调用哪一段代码，在编译时就定下来了。运行时不用再临时去找。
> - **单态化（monomorphisation）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。这里得到的结果就是静态分发。
> - **字节（byte）**：计算机里量大小的单位。“0 字节”就是一点空间都不占。

## 能力令牌的层级图

下面这张图叫**流程图**，画的是令牌怎样一级一级往下传、在哪一步会被拦下。看图的方法：

- 方框是一样东西：一次操作，或者一种令牌。
- 箭头是“接下来能做什么”，箭头上的字是条件或者结果。
- 实线是走得通的路。虚线是有人试着走、却走不通的路。

```mermaid
flowchart TD
    AUTH["authenticate(user, pass)"] -->|返回| AT["AdminToken"]
    AT -->|"&AdminToken"| FW["firmware_update()"]
    AT -->|"&AdminToken"| RST["reset_pcie_link()"]
    AT -->|降级| OP["OperatorToken"]
    OP -->|"&OperatorToken"| RD["read_sensors()"]
    OP -.->|"想调用 firmware_update"| ERR["❌ 编译错误"]
    style AUTH fill:#e1f5fe,color:#000
    style AT fill:#c8e6c9,color:#000
    style OP fill:#fff3e0,color:#000
    style FW fill:#e8f5e9,color:#000
    style RST fill:#e8f5e9,color:#000
    style RD fill:#fff3e0,color:#000
    style ERR fill:#ffcdd2,color:#000
```

把图翻译成大白话：

1. 用用户名和密码去验证（`authenticate(user, pass)`），通过后拿到 `AdminToken`。
2. 拿着 `&AdminToken`，可以调用 `firmware_update()` 和 `reset_pcie_link()`。
3. 管理员令牌可以“降级”成 `OperatorToken`。
4. 拿着 `&OperatorToken`，可以调用 `read_sensors()`。
5. 拿操作员令牌去试 `firmware_update()`：走不通，直接编译错误。

## 练习：三级诊断权限

请设计一套三级的能力系统：`ViewerToken`（观察者令牌）、`TechToken`（技术员令牌）、`EngineerToken`（工程师令牌）。
- 观察者（Viewer）能调用 `read_status()`
- 技术员（Tech）还能调用 `run_quick_diag()`
- 工程师（Engineer）还能调用 `flash_firmware()`
- 高等级的令牌能做低等级令牌能做的一切（用 trait 约束，或者令牌转换来实现）。

> **📖 名词解释**
> - **trait 约束（trait bound）**：对泛型提出的要求，比如“传进来的类型必须实现了 `CanDiag` 这张清单”。
> - **令牌转换（token conversion）**：把一张令牌换成另一张，比如把工程师令牌换成技术员令牌去用。

<details>
<summary>参考答案</summary>

```rust,ignore
// 令牌 —— 零大小，构造函数私有
pub struct ViewerToken { _private: () }
pub struct TechToken { _private: () }
pub struct EngineerToken { _private: () }

// 能力 trait —— 分等级的
pub trait CanView {}
pub trait CanDiag: CanView {}
pub trait CanFlash: CanDiag {}

impl CanView for ViewerToken {}
impl CanView for TechToken {}
impl CanView for EngineerToken {}
impl CanDiag for TechToken {}
impl CanDiag for EngineerToken {}
impl CanFlash for EngineerToken {}

pub fn read_status(_tok: &impl CanView) -> String {
    "status: OK".into()
}

pub fn run_quick_diag(_tok: &impl CanDiag) -> String {
    "diag: PASS".into()
}

pub fn flash_firmware(_tok: &impl CanFlash, _image: &[u8]) {
    // 只有工程师能走到这里
}
```

</details>

答案的思路：三种令牌都带一个私有字段 `_private`，所以模块外面的人造不出假令牌。三张清单串成一条链：`CanFlash` 包含 `CanDiag`，`CanDiag` 又包含 `CanView`。所以工程师令牌三个函数都能调用，技术员令牌能调用前两个，观察者令牌只能调用 `read_status()`。

## 关键要点

1. **ZST 令牌占零个字节**——它们只存在于类型系统里；LLVM 会把它们完全优化掉。
2. **构造函数私有 = 伪造不了**——只有你模块里的 `authenticate()` 才能造出令牌。
3. **trait 层级能表达权限等级**——`CanFlash: CanDiag: CanView` 和现实中的 RBAC 是一个样子。
4. **受生命周期约束的令牌会自动收回**——`ScopedAdminToken<'session>` 的寿命不可能超过那次会话。
5. **和类型状态（第 5 章）结合使用**，用来处理那些既要验证身份、又要按顺序操作的协议。

---
