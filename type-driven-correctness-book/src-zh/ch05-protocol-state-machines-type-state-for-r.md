# 协议状态机 —— 用“类型状态”管好真实硬件 🔴

> **你将学到什么：** “类型状态”这种写法，怎样把违反协议的操作（命令的顺序不对、关闭之后还接着用）变成编译错误；再把它用到两个真实例子上：IPMI 会话的生命周期，和 PCIe 链路训练。
>
> **另请参阅：** [第 1 章](ch01-the-philosophy-why-types-beat-tests.md)（第 2 级 —— 状态正确性）、[第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（令牌）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幽灵类型）、[第 11 章](ch11-fourteen-tricks-from-the-trenches.md)（第 4 招 —— 类型状态构造器，第 8 招 —— 异步的类型状态）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **协议（protocol）**：双方约好的一套“说话规矩”：先说什么、后说什么、什么不能说。**硬件协议（hardware protocol）** 就是两台设备之间约好的这种规矩。
> - **状态机（state machine）**：进度记录册：记着做到第几步、每一步的中间结果是什么。哪一步能接着哪一步走，是规定死的，不能乱跳。
> - **类型状态（type-state）**：把“现在做到第几步”直接写进类型里。每一步是一种类型，这一步能做的事，只写在属于这一步的类型上。于是步子一走错，程序还没跑，编译器（把代码翻译成程序、动手之前先检查代码的工具）就能发现。
> - **IPMI**：一种远程“管家”接口，全称 Intelligent Platform Management Interface（智能平台管理接口）。管理员隔着网络，用它指挥一台服务器：开机、关机、查看温度、更新固件，都算。
> - **PCIe**：电脑里连接主板和显卡、固态硬盘这类设备的高速通道，全称 PCI Express。
> - **链路训练（link training）**：PCIe 链路两头的设备在正式传数据之前做的“对暗号”：先确认对方在不在，再商量好怎么传。
> - **生命周期（lifecycle）**：一件事从开始到结束的整个过程。“IPMI 会话的生命周期”就是一次会话从建立到关闭的全程。

## 问题出在哪：违反协议的操作

先打个比方。

> **💡 生活比喻**
> 拼模型的时候，说明书写着：先装内部零件，再合上外壳，而且外壳一合上就粘死了。你要是一上来就把外壳粘死，里面的零件就再也装不进去了。说明书不会拦你，胶水也不会提醒你——可模型就这么坏了。
>
> 对应到程序里：说明书是**协议**；“现在做到哪一步”是**状态**；一步接一步、顺序规定得死死的，这就是**严格的状态机**。它像一本进度记录册，记着现在做到第几步。

硬件协议都有**严格的状态机**。一次 IPMI 会话（session）有这么几个状态：未认证（Unauthenticated）→ 已认证（Authenticated）→ 活跃（Active）→ 已关闭（Closed）。PCIe 链路训练要经过：Detect（检测）→ Polling（轮询）→ Configuration（配置）→ L0。在错误的状态里发命令，会把这次会话搞坏，或者让整条总线（bus）卡死。

**IPMI 会话的状态机：**

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Authenticated : authenticate(user, pass)
    Authenticated --> Active : activate_session()
    Active --> Active : send_command(cmd)
    Active --> Closed : close()
    Closed --> [*]

    note right of Active : send_command() only exists here
    note right of Idle : send_command() → compile error
```

这张图叫**状态图**（state diagram），画的是 IPMI 会话的状态机。图里的英文保留原样，读法如下：

- `[*]` 是起点，也是终点。`[*] --> Idle` 表示：一开始处在 `Idle`（空闲，还没登录），也就是前面说的“未认证”状态。
- `Idle --> Authenticated : authenticate(user, pass)` 读作“从 `Idle` 走到 `Authenticated`，走这一步靠的是 `authenticate(user, pass)`，也就是出示用户名和密码”。冒号后面写的，就是“做哪件事会走到下一步”。
- `Authenticated --> Active : activate_session()`：从 `Authenticated`（已认证）走到 `Active`（活跃），靠的是 `activate_session()`，也就是激活会话。
- `Active --> Active : send_command(cmd)`：在 `Active` 状态下发命令，走完还停在 `Active`，状态不变。
- `Active --> Closed : close()`：用 `close()` 关闭会话，进入 `Closed`（已关闭）。`Closed --> [*]` 表示流程到此结束。
- 右边贴着两张便签（note）。贴在 `Active` 旁边的那张说：`send_command()` 只在这里才有。贴在 `Idle` 旁边的那张说：在 `Idle` 里调用 `send_command()`，得到的是编译错误。

> **📖 名词解释**
> - **会话（session）**：双方从“开始打交道”到“结束”的一次完整来往。一次 IPMI 会话，就是管理员和服务器之间从登录到关闭的一整段过程。
> - **认证（authentication）**：证明“我是谁”，这里靠的是用户名和密码。
> - **激活（activate）**：让会话真正开始干活。按这套流程，激活以后才能发命令。
> - **总线（bus）**：电脑里数据走的公共通道。“让总线卡死”，就是这条通道上的来往全都停住了。

**PCIe 链路训练状态机（LTSSM）：**

```mermaid
stateDiagram-v2
    [*] --> Detect
    Detect --> Polling : receiver detected
    Polling --> Configuration : bit lock + symbol lock
    Configuration --> L0 : link number + lane assigned
    L0 --> L0 : send_tlp() / receive_tlp()
    L0 --> Recovery : error threshold
    Recovery --> L0 : retrained
    Recovery --> Detect : retraining failed

    note right of L0 : TLP transmit only in L0
```

还是同样的读法：

- `[*] --> Detect`：从 `Detect`（检测）开始。
- `Detect --> Polling : receiver detected`：检测到接收方，进入 `Polling`。
- `Polling --> Configuration : bit lock + symbol lock`：做到位锁定和符号锁定以后，进入 `Configuration`。
- `Configuration --> L0 : link number + lane assigned`：链路编号和通道都分配好了，进入 `L0`，也就是可以正常传数据的状态。
- `L0 --> L0 : send_tlp() / receive_tlp()`：在 `L0` 里收发 TLP，状态不变。
- `L0 --> Recovery : error threshold`：错误多到超过门槛，就进入 `Recovery`（恢复）。
- `Recovery --> L0 : retrained`：重新训练成功，回到 `L0`。
- `Recovery --> Detect : retraining failed`：重新训练失败，退回到 `Detect`，从头再来。
- 贴在 `L0` 右边的那张便签说：只有 `L0` 里才能发送 TLP。

> **📖 名词解释**
> - **LTSSM**：全称 Link Training and Status State Machine，链路训练与状态状态机，就是上面这张图：PCIe 链路从“发现对方”到“正常传数据”要走的整本进度记录册。
> - **接收方（receiver）**：链路那一头负责接收信号的设备。
> - **位锁定（bit lock）和符号锁定（symbol lock）**：接收方先跟上对方发信号的节拍，把一个个位（bit，一个 0 或一个 1）认清楚，这叫位锁定；再认出这些位是怎样一小组一小组分开的，这叫符号锁定。
> - **通道（lane）和链路编号（link number）**：通道是链路里并排传数据的一条条“小道”。这条链路用哪几条小道、编号是几，都要在 `Configuration` 这一步分配好。
> - **TLP（Transaction Layer Packet，事务层数据包）**：PCIe 链路上传数据用的“包裹”。`send_tlp()` 和 `receive_tlp()` 就是“发包裹”和“收包裹”。

先打个比方。

> **💡 生活比喻**
> 一间办公室里，每个来办事的人拿的都是同一种登记表，表上有一栏“现在办到第几步”。每项业务开始之前，工作人员都要先看一眼这一栏：“轮到这一步了吗？”没轮到，就不给办。
>
> 对应到程序里：登记表是结构体 `ipmi_session_t`；“现在办到第几步”那一栏是字段 `state`，它能填哪几种值，由枚举（enum）规定；工作人员“先看一眼”，就是**运行时检查**：等程序真正跑起来、走到那一句时才查。

在 C/C++ 里，状态是用一个枚举（enum）记着的，再靠运行时的检查来把关：

```c
typedef enum { IDLE, AUTHENTICATED, ACTIVE, CLOSED } session_state_t;

typedef struct {
    session_state_t state;
    uint32_t session_id;
    // ...
} ipmi_session_t;

int ipmi_send_command(ipmi_session_t *s, uint8_t cmd, uint8_t *data, int len) {
    if (s->state != ACTIVE) {        // 运行时检查 —— 很容易忘写
        return -EINVAL;
    }
    // ……发送命令……
    return 0;
}
```

> **📖 名词解释**
> - **枚举（enum）**：“多选一”的盒子：一个变量只能是列出来的其中一种情况。代码里的 `session_state_t` 只能是 `IDLE`、`AUTHENTICATED`、`ACTIVE`、`CLOSED` 四种之一。
> - **运行时检查（runtime check）**：等程序真正跑起来、跑到那一句时才做的检查。和它相对的是**编译期**：程序还没跑，编译器正在检查你的代码。
> - **`-EINVAL`**：Linux 系统里表示“参数不合法”的错误码。函数返回一个负数，意思是“没办成”。

这段代码的关口只有一处：`if (s->state != ACTIVE)`。注释里标着：它是运行时检查，很容易忘写。哪一处忘了写，在错误的状态里发命令就没人拦了。

## “类型状态”模式

还是这间办公室，换一种办法。

> **💡 生活比喻**
> 不靠工作人员盯着登记表，而是每办完一步，就换发一种新的单子：
>
> 1. 一进门，取号机给你一张“排队号”。
> 2. 登记窗口只收“排队号”：收走，换给你一张“受理单”。
> 3. 激活窗口只收“受理单”：收走，换给你一张“通行证”。
> 4. 办事窗口只认“通行证”：出示一下就行，通行证不会被收走，所以你可以一间一间反复去。
> 5. 注销窗口只收“通行证”：收走，换给你一张“回执”。拿着回执，哪个窗口都办不了事了。
>
> 你手里拿着哪种单子，就知道办到了哪一步。想跳过登记窗口直接去激活窗口？可你手里只有排队号，激活窗口要的是受理单——你压根儿递不出东西来。这不是窗口里的人把你拦下来，而是“排队号”根本没有“交给激活窗口”这个用途。还有，每交一张单子，旧单子就被收走了，你没法拿着它把同一步再办一遍。
>
> 对应到程序里：单子是**类型**，一种单子对应协议里的一个状态；“收走旧单、换出新单”是**切换状态的方法**，它把旧状态用掉，再给出一个新状态；“出示一下就行”是不收走单子的方法（借来看看，比如 `send_command`）；“窗口只收哪种单子”就是“方法只写在哪种类型上”，别的类型上根本没有这个方法。编译器呢，就像在你出门之前核对整份办事计划的人：计划里只要写了“拿着排队号去激活窗口”，他一眼就看出来，根本不让你出门（程序编译不过）。

用“类型状态”这种写法，协议里的每一个状态都是一个**单独的类型**。状态的切换（transition）是方法：这些方法把旧状态用掉，再给出一个新状态。编译器能拦住“在错误的状态里调用方法”，因为**那些方法在那个类型上根本就不存在**。

```rust,ignore
use std::marker::PhantomData;

// 各种状态 —— 大小为零的标记类型（marker type）
pub struct Idle;
## Case Study: IPMI Session Lifecycle

pub struct Authenticated;
pub struct Active;
pub struct Closed;

/// IPMI 会话，按它当前所处的状态来参数化（把状态填在尖括号里）。
/// 状态只存在于类型系统里（PhantomData 的大小为零，不占空间）。
pub struct IpmiSession<State> {
    transport: String,     // 例如 "192.168.1.100"
    session_id: Option<u32>,
    _state: PhantomData<State>,
}

// 状态切换：Idle → Authenticated
impl IpmiSession<Idle> {
    pub fn new(host: &str) -> Self {
        IpmiSession {
            transport: host.to_string(),
            session_id: None,
            _state: PhantomData,
        }
    }

    pub fn authenticate(
        self,              // ← 把 Idle 状态的会话交出去（用掉了，旧的就不能再用）
        user: &str,
        pass: &str,
    ) -> Result<IpmiSession<Authenticated>, String> {
        println!("Authenticating {user} on {}", self.transport);
        Ok(IpmiSession {
            transport: self.transport,
            session_id: Some(42),
            _state: PhantomData,
        })
    }
}

// 状态切换：Authenticated → Active
impl IpmiSession<Authenticated> {
    pub fn activate(self) -> Result<IpmiSession<Active>, String> {
        // 走过的类型状态切换路径保证了：这里的 session_id 一定是 Some。
        println!("Activating session {}", self.session_id.unwrap());
        Ok(IpmiSession {
            transport: self.transport,
            session_id: self.session_id,
            _state: PhantomData,
        })
    }
}

// 只有 Active 状态才能做的操作
impl IpmiSession<Active> {
    pub fn send_command(&mut self, netfn: u8, cmd: u8, data: &[u8]) -> Vec<u8> {
        // 在 Active 状态里，session_id 保证一定是 Some。
        println!("Sending cmd 0x{cmd:02X} on session {}", self.session_id.unwrap());
        vec![0x00] // 假的返回值（桩）：完成码为 OK
    }

    pub fn close(self) -> IpmiSession<Closed> {
        // 在 Active 状态里，session_id 保证一定是 Some。
        println!("Closing session {}", self.session_id.unwrap());
        IpmiSession {
            transport: self.transport,
            session_id: None,
            _state: PhantomData,
        }
    }
}

fn ipmi_workflow() -> Result<(), String> {
    let session = IpmiSession::new("192.168.1.100");

    // session.send_command(0x04, 0x2D, &[]);
    //  ^^^^^^ 错误：IpmiSession<Idle> 上没有 send_command 这个方法 ❌

    let session = session.authenticate("admin", "password")?;

    // session.send_command(0x04, 0x2D, &[]);
    //  ^^^^^^ 错误：IpmiSession<Authenticated> 上没有 send_command 这个方法 ❌

    let mut session = session.activate()?;

    // ✅ 现在 send_command 才存在：
    let response = session.send_command(0x04, 0x2D, &[1]);

    let _closed = session.close();

    // _closed.send_command(0x04, 0x2D, &[]);
    //  ^^^^^^ 错误：IpmiSession<Closed> 上没有 send_command 这个方法 ❌

    Ok(())
}
```

> **📖 名词解释**
> - **标记类型（marker type）和零大小类型（zero-sized type）**：不带任何数据、大小为 0 字节的类型，只起“贴标签”的作用。`Idle`、`Authenticated`、`Active`、`Closed` 就是四个标记类型。
> - **泛型和尖括号**：泛型是带“空格”的代码模板，用的时候把具体类型填进尖括号里。`IpmiSession<State>` 是模板；把 `Active` 填进去，得到 `IpmiSession<Active>`。它和 `IpmiSession<Idle>` 是两种不同的类型，不能互相顶替。
> - **`PhantomData<State>`**：`PhantomData` 是标准库里的零大小类型。结构体里并没有真的存一个 `State`，可尖括号里的 `State` 又必须被用到，所以放一个 `PhantomData<State>` 字段，算作“用到了”。所以说状态只存在于**类型系统**（type system，一门语言里“有哪些类型、它们怎么搭配”的整套规矩）里，运行时不占一点空间。
> - **`impl IpmiSession<Idle> { ... }`**：`impl` 块是“给某种类型写方法”的地方。写在这个块里的方法，只有 `IpmiSession<Idle>` 才有；别的状态的 `IpmiSession` 上没有这些方法。
> - **`self`（写在参数的第一个位置上）**：把“我自己”整个交出去。Rust 里每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。所以 `authenticate(self, ...)` 一调用，手里的 `Idle` 会话就用掉了，你手里只剩下它交回来的 `Authenticated` 会话。
> - **`&mut self`、`&str`、`&[u8]`**：开头带 `&` 的是借用，借来用一用，不拿走。`&str` 是借来的一段文字；`&[u8]` 是借来的一串字节（每个字节是 0 到 255 的整数）；`&mut self` 是把“我自己”借出去，并且允许对方改里面的内容。
> - **`Option<u32>`、`Some`、`None`、`unwrap()`**：`Option` 是“盒子里可能有、也可能没有”：有就是 `Some(值)`，没有就是 `None`。`unwrap()` 是打开盒子把值拿出来；要是里面是 `None`，程序会当场出错停下（panic）。
> - **`Result<..., String>`、`Ok`、`Err`、`?`**：`Result` 是“一次操作的成功或失败”：成功是 `Ok(值)`，失败是 `Err(错误)`，这里错误用一段文字（`String`）表示。函数调用后面的 `?` 表示：成功了就把值取出来接着往下走；失败了就把错误原样交给上一层。
> - **桩（stub）**：临时拿来占位的假实现。示例并没有真的和硬件通信，只是交回一个假结果：`0x00` 在 IPMI 的回答里是“完成码”（completion code），表示成功。`vec![0x00]` 就是“一个只装着 `0x00` 的列表”。

**全程没有任何运行时的状态检查。** 下面三条规矩都由编译器来把关：
- 先认证，才能激活
- 先激活，才能发命令
- 关闭以后，不能再发命令

回头看 `ipmi_workflow()`：开头、认证之后、关闭之后，各有一行被注释掉的 `send_command`，下面都标着 `^^^^^^` 和 ❌。那三处就是“拿着排队号、受理单或者回执去办事窗口”。注释里写着“错误”，因为那些状态上根本没有 `send_command` 这个方法——程序还没运行，编译器就把它拦下来了。

## PCIe 链路训练状态机

先打个比方。

> **💡 生活比喻**
> 两支离得很远的队伍要用对讲机联络。一上来就喊话，很容易听错，所以他们定了一套规矩：
>
> 1. 先按一下通话键，看对方有没有回应。
> 2. 对方回应了，双方把对讲机调到都听得清清楚楚为止。
> 3. 再商量好：几个人同时说话时，谁用哪个频道。
> 4. 都谈妥了，才开始正式传话。
> 5. 中途要是杂音多到受不了，就停下来重新对一遍：对好了，接着说；怎么都对不好，就回到第 1 步从头再来。
>
> 对应到程序里：两支队伍是 PCIe 链路两头的设备。第 1 步是 `Detect`；第 2 步是 `Polling`；第 3 步是 `Configuration`；第 4 步是 `L0`，也就是链路完全训练好、可以正常传数据的状态；第 5 步是 `Recovery`。“正式传话”就是收发 TLP。

PCIe 链路训练是一个分成多个阶段的协议，写在 PCIe 规范（specification）里。“类型状态”能拦住“链路还没准备好就发数据”：

```rust,ignore
use std::marker::PhantomData;

// PCIe LTSSM 的各个状态（简化版）
pub struct Detect;
pub struct Polling;
pub struct Configuration;
pub struct L0;         // 完全可以正常工作
pub struct Recovery;

pub struct PcieLink<State> {
    slot: u32,
    width: u8,          // 协商出来的宽度（x1、x4、x8、x16）
    speed: u8,          // Gen1=1, Gen2=2, Gen3=3, Gen4=4, Gen5=5
    _state: PhantomData<State>,
}

impl PcieLink<Detect> {
    pub fn new(slot: u32) -> Self {
        PcieLink {
            slot, width: 0, speed: 0,
            _state: PhantomData,
        }
    }

    pub fn detect_receiver(self) -> Result<PcieLink<Polling>, String> {
        println!("Slot {}: receiver detected", self.slot);
        Ok(PcieLink {
            slot: self.slot, width: 0, speed: 0,
            _state: PhantomData,
        })
    }
}

impl PcieLink<Polling> {
    pub fn poll_compliance(self) -> Result<PcieLink<Configuration>, String> {
        println!("Slot {}: polling complete, entering configuration", self.slot);
        Ok(PcieLink {
            slot: self.slot, width: 0, speed: 0,
            _state: PhantomData,
        })
    }
}

impl PcieLink<Configuration> {
    pub fn negotiate(self, width: u8, speed: u8) -> Result<PcieLink<L0>, String> {
        println!("Slot {}: negotiated x{width} Gen{speed}", self.slot);
        Ok(PcieLink {
            slot: self.slot, width, speed,
            _state: PhantomData,
        })
    }
}

impl PcieLink<L0> {
    /// 发送一个 TLP —— 只有链路完全训练好（L0）时才能做。
    pub fn send_tlp(&mut self, tlp: &[u8]) -> Vec<u8> {
        println!("Slot {}: sending {} byte TLP", self.slot, tlp.len());
        vec![0x00] // 假的返回值（桩）
    }

    /// 进入恢复流程 —— 回到 Recovery 状态。
    pub fn enter_recovery(self) -> PcieLink<Recovery> {
        PcieLink {
            slot: self.slot, width: self.width, speed: self.speed,
            _state: PhantomData,
        }
    }

    pub fn link_info(&self) -> String {
        format!("x{} Gen{}", self.width, self.speed)
    }
}

impl PcieLink<Recovery> {
    pub fn retrain(self, speed: u8) -> Result<PcieLink<L0>, String> {
        println!("Slot {}: retrained at Gen{speed}", self.slot);
        Ok(PcieLink {
            slot: self.slot, width: self.width, speed,
            _state: PhantomData,
        })
    }
}

fn pcie_workflow() -> Result<(), String> {
    let link = PcieLink::new(0);

    // link.send_tlp(&[0x01]);  // ❌ PcieLink<Detect> 上没有 send_tlp 这个方法

    let link = link.detect_receiver()?;
    let link = link.poll_compliance()?;
    let mut link = link.negotiate(16, 5)?; // x16 Gen5

    // ✅ 现在才能发 TLP 了：
    let _resp = link.send_tlp(&[0x00, 0x01, 0x02]);
    println!("Link: {}", link.link_info());

    // 进入恢复状态，再重新训练：
    let recovery = link.enter_recovery();
    let mut link = recovery.retrain(4)?;  // 降到 Gen4
    let _resp = link.send_tlp(&[0x03]);

    Ok(())
}
```

> **📖 名词解释**
> - **插槽（slot）**：主板上插设备的位置。`slot: u32` 记的是这条链路连着第几个插槽。
> - **宽度（width：x1、x4、x8、x16）**：链路用了几条通道并排传数据。通道越多，同时能传的数据越多。宽度要两头**协商**（negotiate）之后才定下来，所以注释里叫“协商出来的宽度”。
> - **速率（speed：Gen1 到 Gen5）**：PCIe 的第几代（Generation）。代数越高，传得越快。代码里用数字记：Gen1 = 1，Gen2 = 2，Gen3 = 3，Gen4 = 4，Gen5 = 5。
> - **降级（downgrade）**：换成更慢的一档。`retrain(4)` 是重新训练，并且降到 Gen4。

## 把“类型状态”和能力令牌合起来用

先打个比方。

> **💡 生活比喻**
> 游乐园里最刺激的那个项目，要同时满足两件事才让你玩：手里有当天的手环（说明你进了园），而且还有一张会员卡（说明你有资格玩）。两样缺一样，都进不了这个项目的入口。
>
> 对应到程序里：手环是“活跃的 IPMI 会话”，靠**类型状态**来证明；会员卡是**能力令牌（capability token）**。两样都写在函数的参数里，缺一样，调用的人连编译都过不了。

“类型状态”和能力令牌天生就能搭配着用。下面是一个诊断（diagnostic）操作的例子。要用它，必须同时满足两个条件：有一个活跃的 IPMI 会话，**而且**有管理员权限：

```rust,ignore
# use std::marker::PhantomData;
# pub struct Active;
# pub struct AdminToken { _p: () }
# pub struct IpmiSession<S> { _s: PhantomData<S> }
# impl IpmiSession<Active> {
#     pub fn send_command(&mut self, _nf: u8, _cmd: u8, _d: &[u8]) -> Vec<u8> { vec![] }
# }

/// 执行一次固件更新 —— 要求：
/// 1. 活跃的 IPMI 会话（靠类型状态）
/// 2. 管理员权限（靠能力令牌）
pub fn firmware_update(
    session: &mut IpmiSession<Active>,   // 证明会话是活跃的
    _admin: &AdminToken,                 // 证明调用者是管理员
    image: &[u8],
) -> Result<(), String> {
    // 不需要任何运行时检查 —— 函数签名本身就是检查
    session.send_command(0x2C, 0x01, image);
    Ok(())
}
```

> **📖 名词解释**
> - **能力令牌（capability token）**：一个当“凭证”用的类型。只有通过了检查，才拿得到它；调用函数时把它交上去，就证明你有这个权限。`AdminToken` 就是“管理员凭证”。第 4 章专门讲它。
> - **诊断（diagnostic）**：给硬件“看病”、查出哪里有问题的操作。
> - **固件（firmware）**：藏在硬件设备里、设备一通电就开始干活的软件。`firmware_update` 就是给设备更新这种软件。
> - **函数签名（signature）**：函数开头的那几行，写明函数叫什么、要收哪几个参数、各是什么类型、给出什么结果。
> - **`&mut IpmiSession<Active>`**：借来一个 `Active` 状态的会话，并且允许函数改它里面的内容。类型里写明了 `Active`：不是 `Active` 状态的会话，根本传不进这个函数。

调用这个函数的人，必须按顺序做完下面几步：
1. 创建一个会话（`Idle`）
2. 给它做认证（`Authenticated`）
3. 激活它（`Active`）
4. 拿到一个 `AdminToken`
5. 做完、而且只有做完前面这些，才能调用 `firmware_update()`

这些规矩全都在编译期由编译器把关，运行时的开销为零。

## 第 3 幕：固件更新 —— 多阶段的有限状态机，再加上组合

先打个比方。

> **💡 生活比喻**
> 给游戏机更新系统，得按一串固定的步骤走：
>
> 1. 平时它安安静静地待着（空闲）。
> 2. 只有家长账号才能点“开始更新”。点了以后，新的系统文件一点一点传到游戏机上（上传中）。
> 3. 上传途中随时可以点“取消”。取消以后游戏机回到原样，什么都没变，所以很安全。
> 4. 传完以后，游戏机先检查这份文件完不完整（校验中）。没通过，就当什么都没发生，回到空闲；通过了，就发给你一张**只能用一次的“安装券”**，意思是“这份文件我查过了，没问题”。
> 5. 要安装，必须交出这张安装券。券一交就被收走，所以同一份文件不可能装第二次（应用中）。
> 6. 装完还不能马上用，要等游戏机重启（等待重启）。重启以后，新系统才真正开始工作。
>
> 对应到程序里：家长账号是**能力令牌**（调用时出示一下就行，不会被收走）；只发一次、交出去就收不回来的安装券，是**一次性类型**给出的凭证；“空闲”“上传中”……每一步是一个**状态**；这台必须按步骤走的游戏机，就是一个**有限状态机**。下面代码里说的 upload（上传）、verify（校验）、apply（应用）、reboot（重启），就是上面的“传文件”“检查”“安装”“重启”。

固件更新的生命周期，状态比一次会话还多。它还把两样东西**组合**（composition）在了一起：能力令牌，**以及**一次性类型（single-use type，第 3 章讲的内容）。这是全书最复杂的一个类型状态例子——你要是读起来已经不觉得吃力，这个模式你就掌握了。

> **📖 名词解释**
> - **幕（beat）**：原文把这一章的三个例子叫 beat，这是讲故事的用语，这里译作“幕”，就像一出戏的第二幕、第三幕。IPMI 会话是第 1 幕，PCIe 链路训练是第 2 幕，固件更新是第 3 幕，一幕比一幕复杂。
> - **有限状态机（FSM）**：FSM 是 finite state machine 的缩写。它是一种状态机：状态只有有限的几种，每一步能接着走到哪一步，都是规定好的。这一章里的 IPMI 会话、PCIe 链路训练、固件更新，都是有限状态机。
> - **组合（composition）**：把两种或几种写法合在一起用。这一幕是把“类型状态”、“能力令牌”和“一次性类型”合在一起用。
> - **一次性类型（single-use type）**：第 3 章讲的一种类型。它的值只能靠走完规定的流程拿到；而且用过一次就没了，所以同一件事做不了第二遍。这一幕里的 `VerifiedImage`（意思是“已通过校验的镜像”）就是这样一个值：它只有在校验通过时才会被发出来。
> - **固件镜像（image）**：要装进设备的一整份新固件，存成一个文件。代码里的 `image` 指的就是它。
> - **摘要（digest）**：从整份镜像算出来的一小段字节，代码里是 32 个字节。它像这份文件的“指纹”：文件哪怕只变了一点，算出来的指纹就对不上。核对指纹，就能确认拿到的是不是同一份、完整的文件。
> - **管理员（admin）**：admin 是 administrator 的缩写。管理员权限是一种更高的权限，只有负责管理这台设备的人才有。

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Uploading : begin_upload(admin, image)
    Uploading --> Verifying : finish_upload()
    Uploading --> Idle : abort()
    Verifying --> Verified : verify_ok()
    Verifying --> Idle : verify_fail()
    Verified --> Applying : apply(single-use VerifiedImage token)
    Applying --> WaitingReboot : apply_complete()
    WaitingReboot --> [*] : reboot()

    note right of Verified : VerifiedImage token consumed by apply()
    note right of Uploading : abort() returns to Idle (safe)
```

这张状态图里的英文保留原样，读法如下：

- 每一行 `A --> B : 做的事` 的意思是“做了冒号后面那件事，就从 A 走到 B”。
- `[*] --> Idle`：从 `Idle`（空闲）开始。
- `Idle --> Uploading : begin_upload(admin, image)`：调用 `begin_upload(admin, image)` 开始上传，进入 `Uploading`（上传中）。括号里写着这一步要带的两样东西：`admin`（管理员的令牌）和 `image`（固件镜像）。
- `Uploading --> Verifying : finish_upload()`：调用 `finish_upload()`，上传结束，进入 `Verifying`（校验中）。
- `Uploading --> Idle : abort()`：调用 `abort()` 中止这次更新，退回到 `Idle`。
- `Verifying --> Verified : verify_ok()`：调用 `verify_ok()`，校验通过，进入 `Verified`（已通过校验）。
- `Verifying --> Idle : verify_fail()`：调用 `verify_fail()`，校验没通过，退回到 `Idle`。
- `Verified --> Applying : apply(single-use VerifiedImage token)`：调用 `apply(...)` 开始应用，进入 `Applying`（应用中）。括号里写着：这一步要交出一次性的 `VerifiedImage` 令牌。
- `Applying --> WaitingReboot : apply_complete()`：调用 `apply_complete()`，应用完成，进入 `WaitingReboot`（等待重启）。
- `WaitingReboot --> [*] : reboot()`：调用 `reboot()` 重启，流程到此结束。
- 右边贴着两张便签（note）。贴在 `Verified` 旁边的那张说：`VerifiedImage` 令牌会被 `apply()` 用掉。贴在 `Uploading` 旁边的那张说：`abort()` 会回到 `Idle`，这是安全的。

```rust,ignore
use std::marker::PhantomData;

// ── 各种状态 ──
pub struct Idle;
pub struct Uploading;
pub struct Verifying;
pub struct Verified;
pub struct Applying;
pub struct WaitingReboot;

// ── 一次性凭证：证明镜像已通过校验（第 3 章） ──
pub struct VerifiedImage {
    _private: (),
    pub digest: [u8; 32],
}

// ── 能力令牌：只有管理员才能发起（第 4 章） ──
pub struct FirmwareAdminToken { _private: () }

pub struct FwUpdate<S> {
    version: String,
    _state: PhantomData<S>,
}

impl FwUpdate<Idle> {
    pub fn new() -> Self {
        FwUpdate { version: String::new(), _state: PhantomData }
    }

    /// 开始上传 —— 需要管理员权限。
    pub fn begin_upload(
        self,
        _admin: &FirmwareAdminToken,
        version: &str,
    ) -> FwUpdate<Uploading> {
        println!("Uploading firmware v{version}...");
        FwUpdate { version: version.to_string(), _state: PhantomData }
    }
}

impl FwUpdate<Uploading> {
    pub fn finish_upload(self) -> FwUpdate<Verifying> {
        println!("Upload complete, verifying v{}...", self.version);
        FwUpdate { version: self.version, _state: PhantomData }
    }

    /// 中止会回到 Idle —— 上传过程中的任何时刻都可以安全地中止。
    pub fn abort(self) -> FwUpdate<Idle> {
        println!("Upload aborted.");
        FwUpdate { version: String::new(), _state: PhantomData }
    }
}

impl FwUpdate<Verifying> {
    /// 成功时，给出一个一次性的 VerifiedImage 令牌。
    pub fn verify_ok(self, digest: [u8; 32]) -> (FwUpdate<Verified>, VerifiedImage) {
        println!("Verification passed for v{}", self.version);
        (
            FwUpdate { version: self.version, _state: PhantomData },
            VerifiedImage { _private: (), digest },
        )
    }

    pub fn verify_fail(self) -> FwUpdate<Idle> {
        println!("Verification failed — returning to idle.");
        FwUpdate { version: String::new(), _state: PhantomData }
    }
}

impl FwUpdate<Verified> {
    /// apply 会把 VerifiedImage 令牌用掉（交出去就收不回来） —— 所以不可能应用两次。
    pub fn apply(self, proof: VerifiedImage) -> FwUpdate<Applying> {
        println!("Applying v{} (digest: {:02x?})", self.version, &proof.digest[..4]);
        // proof 已经被交出去了（move） —— 不能再用
        FwUpdate { version: self.version, _state: PhantomData }
    }
}

impl FwUpdate<Applying> {
    pub fn apply_complete(self) -> FwUpdate<WaitingReboot> {
        println!("Apply complete — waiting for reboot.");
        FwUpdate { version: self.version, _state: PhantomData }
    }
}

impl FwUpdate<WaitingReboot> {
    pub fn reboot(self) {
        println!("Rebooting into v{}...", self.version);
    }
}

// ── 用法 ──

fn firmware_workflow() {
    let fw = FwUpdate::new();

    // fw.finish_upload();  // ❌ FwUpdate<Idle> 上没有 finish_upload 这个方法

    let admin = FirmwareAdminToken { _private: () }; // 来自认证系统
    let fw = fw.begin_upload(&admin, "2.10.1");
    let fw = fw.finish_upload();

    let digest = [0xAB; 32]; // 在校验的时候算出来
    let (fw, token) = fw.verify_ok(digest);

    let fw = fw.apply(token);
    // fw.apply(token);  // ❌ 用了已经交出去的值（use of moved value）：`token`

    let fw = fw.apply_complete();
    fw.reboot();
}
```

回头看 `firmware_workflow()`：有两行被注释掉的代码，都标着 ❌。第一行是开头的 `fw.finish_upload()`：那时 `fw` 还是 `FwUpdate<Idle>`，上面根本没有 `finish_upload` 这个方法——还没开始上传，就想结束上传，程序还没运行，编译器就拦下来了。另一行是第二个 `fw.apply(token)`：`token` 已经在上一次 `apply` 里交出去了，交出去的东西就不能再用，所以这一行同样编译不过。就这样，同一份固件镜像不可能被应用两次。

> **📖 名词解释**
> - **`_private: ()`**：一个私有（private）字段，类型是 `()`，也就是“什么都不带”。私有字段只有和它写在同一个模块（可以理解成同一份代码文件）里的代码才碰得到，所以外面的代码没法自己造一个 `VerifiedImage` 或 `FirmwareAdminToken` 出来。这两种值只能从规定的流程里拿到：令牌来自认证系统（代码注释里的 auth system），`VerifiedImage` 来自校验通过的那一步 `verify_ok()`。
> - **`[u8; 32]` 和 `[0xAB; 32]`**：`[u8; 32]` 是“32 个字节排成一排”。`[0xAB; 32]` 是“32 个字节，每个都填成 `0xAB`”；`0x` 开头的数是十六进制写法。示例里摘要直接填成了这个固定值，注释说明了：它本来是在校验的时候算出来的。
> - **`(FwUpdate<Verified>, VerifiedImage)`**：用括号括起来、逗号隔开的写法叫元组（tuple），意思是“一次交回两样东西，按顺序排好”。所以 `let (fw, token) = fw.verify_ok(digest);` 是把交回来的两样分别接到 `fw` 和 `token` 里。
> - **`proof.digest[..4]` 和 `{:02x?}`**：`..4` 表示“只取开头 4 个字节”；`{:02x?}` 是打印格式，意思是“每个字节都写成两位十六进制数”。合起来，这一句只打印摘要的开头 4 个字节。

**三幕放在一起，说明了什么：**

| 幕 | 协议 | 状态数 | 组合了什么 |
|:----:|----------|:------:|-------------|
| 1 | IPMI 会话 | 4 | 纯粹的类型状态 |
| 2 | PCIe LTSSM | 5 | 类型状态 + 恢复分支 |
| 3 | 固件更新 | 6 | 类型状态 + 能力令牌（第 4 章）+ 一次性凭证（第 3 章） |

每一幕都比上一幕多一层复杂度。到了第 3 幕，由编译器把关的已经有三件事：状态的先后顺序、管理员权限，**以及**只能应用一次——三类 bug，在一个有限状态机里一起消灭了。

### 什么时候该用类型状态

类型状态不是什么时候都值得用。先打个比方。

> **💡 生活比喻**
> 办一件事要跑好几个窗口、每换一个窗口就得换发一种单子的，才值得专门设计一整套“换发单子”的制度。要是只是问一句话、答一句话，连窗口都不用换，专门做一套单子就是白费功夫。

下表左边是协议，右边回答的是同一个问题：值得用类型状态吗？

| 协议 | 值得用类型状态吗？ |
|----------|:------:|
| IPMI 会话生命周期 | ✅ 值得 —— 认证 → 激活 → 发命令 → 关闭 |
| PCIe 链路训练 | ✅ 值得 —— 检测 → 轮询 → 配置 → L0 |
| TLS 握手 | ✅ 值得 —— ClientHello → ServerHello → Finished |
| USB 枚举 | ✅ 值得 —— Attached → Powered → Default → Addressed → Configured |
| 简单的请求/响应 | ⚠️ 多半不值得 —— 只有 2 个状态 |
| 发完就不管的消息 | ❌ 不值得 —— 没有状态要记 |

> **📖 名词解释**
> - **TLS 握手（handshake）**：电脑和网站（或者另一台设备）开始加密通信之前，先互相“对暗号”的一串来往。`ClientHello` 是客户端（比如你的浏览器）先打招呼；`ServerHello` 是服务器回应；`Finished` 表示“对暗号”完成，接下来可以正式通信了。
> - **USB 枚举（enumeration）**：USB 设备插上电脑以后，电脑一步一步认出它、给它分配地址、把它配置好，这整个过程叫枚举。它要经过五个状态：`Attached`（刚接上）→ `Powered`（通上了电）→ `Default`（默认状态）→ `Addressed`（分到了地址）→ `Configured`（配置完成，可以正常使用了）。
> - **请求/响应（request/response）**：一问一答。一方发出请求，另一方给出响应，这一轮就结束了。
> - **发完就不管的消息（fire-and-forget message）**：消息发出去就完事，不等回音，也没有什么要记住的。所以表里说它“没有状态要记”。

## 练习：用类型状态给 USB 设备枚举建模

给一个 USB 设备建模。它必须依次经过这几个状态：`Attached` → `Powered` → `Default` → `Addressed` → `Configured`。每一次状态切换，都应该把前一个状态用掉，再给出下一个状态。`send_data()` 应该只在 `Configured` 状态里才有。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案</summary>

```rust,ignore
use std::marker::PhantomData;

pub struct Attached;
pub struct Powered;
pub struct Default;
pub struct Addressed;
pub struct Configured;

pub struct UsbDevice<State> {
    address: u8,
    _state: PhantomData<State>,
}

impl UsbDevice<Attached> {
    pub fn new() -> Self {
        UsbDevice { address: 0, _state: PhantomData }
    }
    pub fn power_on(self) -> UsbDevice<Powered> {
        UsbDevice { address: self.address, _state: PhantomData }
    }
}

impl UsbDevice<Powered> {
    pub fn reset(self) -> UsbDevice<Default> {
        UsbDevice { address: self.address, _state: PhantomData }
    }
}

impl UsbDevice<Default> {
    pub fn set_address(self, addr: u8) -> UsbDevice<Addressed> {
        UsbDevice { address: addr, _state: PhantomData }
    }
}

impl UsbDevice<Addressed> {
    pub fn configure(self) -> UsbDevice<Configured> {
        UsbDevice { address: self.address, _state: PhantomData }
    }
}

impl UsbDevice<Configured> {
    pub fn send_data(&self, _data: &[u8]) {
        // 只有在 Configured 状态里才有这个方法
    }
}
```

对照要求看答案：五个状态是五个标记类型。`power_on()`、`reset()`、`set_address()`、`configure()` 这四个切换状态的方法，第一个参数都是 `self`，也就是把旧状态用掉，再交回下一个状态的 `UsbDevice<...>`。`send_data()` 写的是 `&self`，只借来看看，不收走；而且它只写在 `impl UsbDevice<Configured>` 这一个块里，所以别的状态上找不到它。

</details>

## 关键要点

> **📖 名词解释**
> - **Redfish**：一种远程管理服务器的标准接口，和 IPMI 属于同一类用途。它的做法更像访问网页：发一个请求，收回来一份按固定格式（JSON）写好的数据。
> - **工作流（workflow）**：一件完整的事情从头到尾的整套步骤。
> - **构造器（builder）**：一种搭建东西的写法：先建一个“半成品”，再一个选项一个选项地设置，最后一步才做成成品。

1. **类型状态让“顺序不对的调用”根本做不到**——方法只在它有效的那个状态上才有。
2. **每一次状态切换都会把 `self` 用掉**——切换以后，你就没法再留着旧状态了。
3. **和能力令牌合起来用**——`firmware_update()` 要求 `Session<Active>` 和 `AdminToken` **两样都有**。
4. **三幕，复杂度一层层加上去**——IPMI（纯有限状态机）、PCIe LTSSM（带恢复分支）、固件更新（有限状态机 + 令牌 + 一次性凭证），说明这个模式能从最简单的情形，一直用到组合得很丰富的情形。
5. **别用过了头**——只有两个状态的请求/响应协议，不用类型状态更简单。
6. **这个模式还能用到完整的 Redfish 工作流上**——第 17 章把类型状态用在 Redfish 会话的生命周期上；第 18 章用“构造器的类型状态”（builder type-state）来构造响应。

---
