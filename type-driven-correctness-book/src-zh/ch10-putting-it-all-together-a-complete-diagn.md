# 综合运用——一个完整的诊断平台 🟡

> **你将学到什么：** 七个核心模式（第 2 章到第 9 章）怎样组合成一个完整的诊断工作流——身份认证、会话、类型化的命令、审计令牌、带单位的结果、经过校验的数据、带幻影类型的寄存器——而且总的运行时开销为零。
>
> **另请参阅：** 每一个讲核心模式的章节（第 2 章到第 9 章）、[第 14 章](ch14-testing-type-level-guarantees.md)（测试这些保证的方法）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **组合（compose）**：把小块拼成大块。小块各自靠得住，拼出来的大块也就靠得住。这一章要把前面学过的七个小块，拼成一个完整的程序。
> - **工作流（workflow）**：一件大事从头到尾的一整套步骤。
> - **健康检查（health check）**：给服务器做一次“体检”：读一读温度、风扇转速和部件信息，汇总成一份报告，看它状态正不正常。
> - **审计令牌（audit token）**：用来换一条审计日志的凭证。审计日志是系统自动记下的流水账：“谁，在什么时候，做了什么”。第 3 章讲过，这种令牌只能用一次。
> - **运行时开销（runtime overhead）**：为了做检查、带着证明，程序跑起来时多花的时间和空间。“为零”就是一点不多花。

## 目标

这一章把第 2 章到第 9 章里的**七个模式**，合进同一个贴近真实的诊断工作流。我们来搭一个服务器健康检查，它会做下面这些事：

1. **做身份认证**（能力令牌——第 4 章）
2. **打开一个 IPMI 会话**（类型状态——第 5 章）
3. **发送类型化的命令**（类型化的命令——第 2 章）
4. **用只能用一次的令牌**写审计日志（一次性类型——第 3 章）
5. **返回带单位的结果**（量纲分析——第 6 章）
6. **校验 FRU 数据**（经过校验的边界——第 7 章）
7. **读取带类型的寄存器**（幻影类型——第 9 章）

先打个比方。

> **💡 生活比喻**
> 把这一章想成学校组织的一次体检。体检不是一个动作，而是一串环节：先核实身份，再建体检表，然后一项一项地量，最后写总结。每个环节都由前几章学过的一种把关办法来站岗：入口处的通行证（能力令牌），从“空白”换成“已建档”的体检表（类型状态），印着“这张单子换回来的是哪种结果”的化验单（类型化的命令），每人只有一个、不能重复用的登记号（只能用一次的审计令牌），带着单位的结果（量纲类型），在门口核对过才贴上“已核对”标签的资料（经过校验的边界），还有事先标好了宽度的登记格：标的是 16 位，读出来的一定是 16 位的数（幻影类型）。
>
> 对应到程序里：这趟体检就是下面代码最后一段的 `full_diagnostic()`。它从第 1 步做到第 9 步，每一步都靠一种或几种模式把关。

下面这段代码很长，但结构很简单：它按七个模式分成七段，每段的开头有一行用长横线围起来的分隔注释，写着“模式 1”“模式 2”……最后一段是 `full_diagnostic()`，它把前面七段拼起来，走完一次完整的诊断，步骤编号从 1 到 9。

> **📖 名词解释**
> - **桩（stub）**：临时拿来顶替真东西的假实现。代码注释里写着桩的地方，意思是“这里是假的，只是占个位”。这段例子并没有真的去连服务器，也没有真的去读寄存器，只是交回事先写好的假数据。
> - **关联常量（associated constant）**：写在 trait 清单里的一个固定不变的值，比如注释里提到的 `const NETFN: u8`。它和关联类型一样，也是清单上留的一个空，只是填进去的是一个常量，而不是一个类型。
> - **传输错误（transport error）**：数据在“运输”路上出的错，比如网络断了、对方没有回应。
> - **`map_err`**：把一种错误改成另一种，再往外交。这里把各种各样的错误都变成一段文字（`String`），好让 `full_diagnostic()` 统一用 `?` 把错误传出去。

```rust,ignore
use std::marker::PhantomData;
use std::io;
// ──── 模式 1：量纲类型（第 6 章） ────

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rpm(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

// ──── 模式 2：类型化的命令（第 2 章） ────

/// trait 的形状和第 2 章的一样，为了保持一致，这里用的是方法，
/// 不是关联常量。如果一个值对每一种类型来说确实是固定不变的，
/// 那么用关联常量（`const NETFN: u8`）也是同样有效的写法。
pub trait IpmiCmd {
    type Response;
    fn net_fn(&self) -> u8;
    fn cmd_byte(&self) -> u8;
    fn payload(&self) -> Vec<u8>;
    fn parse_response(&self, raw: &[u8]) -> io::Result<Self::Response>;
}

pub struct ReadTemp { pub sensor_id: u8 }
impl IpmiCmd for ReadTemp {
    type Response = Celsius;   // ← 这里是量纲类型！
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.sensor_id] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Celsius> {
        if raw.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty"));
        }
        Ok(Celsius(raw[0] as f64))
    }
}

pub struct ReadFanSpeed { pub fan_id: u8 }
impl IpmiCmd for ReadFanSpeed {
    type Response = Rpm;
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.fan_id] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Rpm> {
        if raw.len() < 2 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "need 2 bytes"));
        }
        Ok(Rpm(u16::from_le_bytes([raw[0], raw[1]]) as f64))
    }
}

// ──── 模式 3：能力令牌（第 4 章） ────

pub struct AdminToken { _private: () }

pub fn authenticate(user: &str, pass: &str) -> Result<AdminToken, &'static str> {
    if user == "admin" && pass == "secret" {
        Ok(AdminToken { _private: () })
    } else {
        Err("authentication failed")
    }
}

// ──── 模式 4：类型状态的会话（第 5 章） ────

pub struct Idle;
pub struct Active;

pub struct Session<State> {
    host: String,
    _state: PhantomData<State>,
}

impl Session<Idle> {
    pub fn connect(host: &str) -> Self {
        Session { host: host.to_string(), _state: PhantomData }
    }

    pub fn activate(
        self,
        _admin: &AdminToken,  // ← 需要出示能力令牌
    ) -> Result<Session<Active>, String> {
        println!("Session activated on {}", self.host);
        Ok(Session { host: self.host, _state: PhantomData })
    }
}

impl Session<Active> {
    /// 执行一条类型化的命令 —— 只有 Active 状态的会话才能用。
    /// 返回 io::Result，是为了把传输错误往上传（和第 2 章保持一致）。
    pub fn execute<C: IpmiCmd>(&mut self, cmd: &C) -> io::Result<C::Response> {
        let raw_response = self.raw_send(cmd.net_fn(), cmd.cmd_byte(), &cmd.payload())?;
        cmd.parse_response(&raw_response)
    }

    fn raw_send(&self, _nf: u8, _cmd: u8, _data: &[u8]) -> io::Result<Vec<u8>> {
        Ok(vec![42, 0x1E]) // 桩（stub）：假装这是 IPMI 的原始回应
    }

    pub fn close(self) { println!("Session closed"); }
}

// ──── 模式 5：只能用一次的审计令牌（第 3 章） ────

/// 每一次诊断运行都领到一个独一无二的审计令牌。
/// 它不能 Clone，也不能 Copy —— 这样就保证每一条审计记录都是独一无二的。
pub struct AuditToken {
    run_id: u64,
}

impl AuditToken {
    pub fn issue(run_id: u64) -> Self {
        AuditToken { run_id }
    }

    /// 把令牌用掉，换来写一条审计日志。
    pub fn log(self, message: &str) {
        println!("[AUDIT run_id={}] {}", self.run_id, message);
        // 令牌已经被用掉了 —— 同一个 run_id 不可能记两次
    }
}

// ──── 模式 6：经过校验的边界（第 7 章） ────
// 这是从第 7 章完整的 ValidFru 简化来的 —— 只保留这个综合例子
// 用得着的字段。完整的 TryFrom<RawFruData> 版本，请看第 7 章。

pub struct ValidFru {
    pub board_serial: String,
    pub product_name: String,
}

impl ValidFru {
    pub fn parse(raw: &[u8]) -> Result<Self, &'static str> {
        if raw.len() < 8 { return Err("FRU too short"); }
        if raw[0] != 0x01 { return Err("bad FRU version"); }
        Ok(ValidFru {
            board_serial: "SN12345".to_string(),  // 桩（stub）
            product_name: "ServerX".to_string(),
        })
    }
}

// ──── 模式 7：带幻影类型的寄存器（第 9 章） ────

pub struct Width16;
pub struct Reg<W> { offset: u16, _w: PhantomData<W> }

impl Reg<Width16> {
    pub fn read(&self) -> u16 { 0x8086 } // 桩（stub）
}

pub struct PcieDev {
    pub vendor_id: Reg<Width16>,
    pub device_id: Reg<Width16>,
}

impl PcieDev {
    pub fn new() -> Self {
        PcieDev {
            vendor_id: Reg { offset: 0x00, _w: PhantomData },
            device_id: Reg { offset: 0x02, _w: PhantomData },
        }
    }
}

// ──── 组合起来的工作流 ────

fn full_diagnostic() -> Result<(), String> {
    // 1. 认证 → 拿到能力令牌
    let admin = authenticate("admin", "secret")
        .map_err(|e| e.to_string())?;

    // 2. 连接并激活会话（类型状态：Idle → Active）
    let session = Session::connect("192.168.1.100");
    let mut session = session.activate(&admin)?;  // 需要 AdminToken

    // 3. 发送类型化的命令（回应的类型和命令对得上）
    let temp: Celsius = session.execute(&ReadTemp { sensor_id: 0 })
        .map_err(|e| e.to_string())?;
    let fan: Rpm = session.execute(&ReadFanSpeed { fan_id: 1 })
        .map_err(|e| e.to_string())?;

    // 类型对不上会被拦下来：
    // let wrong: Volts = session.execute(&ReadTemp { sensor_id: 0 })?;
    //  ❌ 报错：expected Celsius, found Volts（应该是 Celsius，却拿到 Volts）

    // 4. 读取带幻影类型的 PCIe 寄存器
    let pcie = PcieDev::new();
    let vid: u16 = pcie.vendor_id.read();  // 保证是 u16

    // 5. 在边界上校验 FRU 数据
    let raw_fru = vec![0x01, 0x00, 0x00, 0x01, 0x01, 0x00, 0x00, 0xFD];
    let fru = ValidFru::parse(&raw_fru)
        .map_err(|e| e.to_string())?;

    // 6. 发一张只能用一次的审计令牌
    let audit = AuditToken::issue(1001);

    // 7. 生成报告（所有数据都带着类型，也都校验过）
    let report = format!(
        "Server: {} (SN: {}), VID: 0x{:04X}, CPU: {:?}, Fan: {:?}",
        fru.product_name, fru.board_serial, vid, temp, fan,
    );

    // 8. 把审计令牌用掉 —— 不可能记两次
    audit.log(&report);
    // audit.log("oops");  // ❌ use of moved value（使用了被移走的值）

    // 9. 关闭会话（类型状态：Active → 被丢弃）
    session.close();

    Ok(())
}
```

读 `full_diagnostic()` 的时候，请留意一件事：每一步交回来的东西，正好是下一步要用的东西。第 1 步领到的 `admin`，第 2 步交给 `activate()`，换回一个已激活的会话；有了这个会话，第 3 步才能发命令——发的是 `ReadTemp`，拿回来的就一定是 `Celsius`。接着读寄存器拿到 `vid`，解析 FRU 数据拿到 `fru`；第 7 步把这些结果拼成一份报告；第 6 步领到的审计令牌 `audit`，在第 8 步被用掉，换来一条审计日志；最后关闭会话。代码里还有两处被注释掉的错误示范，都标着 ❌：一处想把温度当成 `Volts` 来接，类型对不上；另一处想把同一个审计令牌再用一次，可它已经被移走了。这两处都编译不过。

> **📖 名词解释**
> - **厂商编号 / 设备编号（vendor ID / device ID）**：每个 PCIe 设备自带两个号码：前者说明“是哪家厂做的”，后者说明“是这个厂的哪个型号”。代码里的 `vendor_id` 和 `device_id` 是两个 16 位宽的寄存器，`vid` 就是从 `vendor_id` 读出来的厂商编号。
> - **`run_id`**：一次诊断运行的编号，这里是 `1001`。用它写出的审计日志，会带上这个编号。

### 编译器证明了什么

下面这张表把八类 bug 一个一个对上号：每一类是什么 bug，靠什么挡住，用的是哪个模式。

| bug 类别 | 怎样防住它 | 用的模式 |
|-----------|-------------------|---------|
| 没通过认证就去访问 | `activate()` 要求拿出 `&AdminToken` | 能力令牌 |
| 会话状态不对时发命令 | 只有 `Session<Active>` 上才有 `execute()` | 类型状态 |
| 回应类型不对 | `ReadTemp::Response = Celsius`，由 trait 定死 | 类型化的命令 |
| 单位搞混（°C 和 RPM） | `Celsius` ≠ `Rpm` ≠ `Volts` | 量纲类型 |
| 寄存器宽度不匹配 | `Reg<Width16>` 返回 `u16` | 幻影类型 |
| 处理了没校验过的数据 | 必须先调用 `ValidFru::parse()` | 经过校验的边界 |
| 重复的审计记录 | `AuditToken` 在写日志时被用掉 | 一次性类型 |
| 上电顺序乱了 | 每一步都要拿出上一步给的令牌 | 能力令牌（第 4 章） |

> **📖 名词解释**
> - **bug 类别（bug class）**：一大类长得差不多的 bug。防住了一类，这一类里的每一个就都防住了。
> - **用掉（consume）**：把令牌本身交进函数。交出去以后它就没了，不能再用第二次。
> - **上电顺序（power sequencing）**：机器开机时，各路电源依次接通的先后次序。这是第 4 章讲过的例子：每一步交回来的令牌，正好是下一步要出示的证明，顺序想乱都乱不了。

**所有这些保证加在一起，总的运行时开销：零。**

每一项检查都在编译期完成。编译出来的汇编代码，和完全不带检查的手写 C 代码一模一样——只不过，**C 代码可能有 bug，而这一套不会有**。这里说的“不会有”，指的就是表里这八类 bug。

> **📖 名词解释**
> - **汇编（assembly）**：比 Rust 更接近 CPU 指令的一种低级代码，是编译器最后交出来的东西。“生成的汇编一模一样”，意思是两种写法编译出来的机器指令相同：这些保证没有让程序在运行时多做任何一件事。

## 关键要点

1. **七个模式能天衣无缝地组合在一起**——能力令牌、类型状态、类型化的命令、一次性类型、量纲类型、经过校验的边界和幻影类型，全都能一起干活。
2. **编译器证明了八类 bug 不可能发生**——见上面“编译器证明了什么”那张表。
3. **总的运行时开销为零**——生成的汇编代码和不带检查的 C 代码一模一样。
4. **每个模式单独用也有用**——你不必七个全用上，可以一个一个逐步采用。
5. **这个综合章节就是一份设计模板**——把它当作起点，去搭你自己的带类型的诊断工作流。
6. **从 IPMI 走到大规模的 Redfish**——第 17 章和第 18 章把这同样的七个模式（再加上第 8 章的能力混入）用到了一个完整的 Redfish 客户端和服务端上。这里的 IPMI 工作流是地基；那两章的实战演练会展示，这套组合怎样扩大规模，用到有多个数据源、受 schema 版本约束的生产系统上。

> **📖 名词解释**
> - **设计模板（design template）**：可以照着套用的样板。以后自己搭类似的程序，可以从这一章的代码出发来改。
> - **逐步采用（adopt incrementally）**：一次多用上一个，不必一步到位。
> - **能力混入（capability mixin）**：第 8 章讲的技巧：把一份现成的功能“拌”进自己的类型里，像往饭里拌配菜。
> - **实战演练（walkthrough）**：带着你从头到尾走一遍的示范。
> - **数据源（data source）**：数据从哪里来。一个大系统里，数据常常来自好几个不同的地方。
> - **schema 版本约束（schema-version constraints）**：schema 是“数据长什么样”的一份说明书。它有不同的版本，读写数据时得按版本的规定来。
> - **生产系统（production system）**：正式上线、真实用户正在用的系统。

---
