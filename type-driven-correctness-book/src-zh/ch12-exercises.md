# 练习 🟡

> **你将学到什么：** 动手实践，把“构造即正确”的几种写法用到贴近真实的硬件场景里——NVMe 管理命令、固件更新状态机、传感器处理流水线、PCIe 幻影类型、多协议健康检查，还有用会话类型规定的诊断协议。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（练习 1）、[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（练习 2）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（练习 3）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（练习 4）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（练习 5）

> **📖 名词解释**（开头这段话里的几个词）
> - **构造即正确（correct-by-construction）**：第 0 章讲过的思路——把规矩直接做进类型里，错的东西从一开始就造不出来，不用等事后再检查。这一章的每道练习，都是把它用到一件具体的事情上。
> - **流水线（pipeline）**：像工厂里的流水线。数据从一头进去，一站一站往下传，每一站只做一件事，最后从另一头出来结果。“传感器处理流水线”就是这样：原始读数 → 换算成温度 → 和门槛值比较 → 得出结论。
> - **幻影类型（phantom type）**：类型名字上带着一个标记，可这个标记不占地方、不存数据，只给编译器看。这是第 9 章的内容，练习 4 要用。
> - **健康检查（health check）**：给硬件做“体检”：读一读温度、状态这些指标，看它健不健康。“多协议”是说同时用好几种协议来查。协议（protocol）是两台设备之间约好的通信规矩。
> - **会话类型（session type）**：用类型来规定通信双方“说话的顺序”——先发什么、再收什么。顺序不对，就编译不过。

## 练习题

下面每道题都先说要求，参考答案折叠在后面。先自己动手写一写，写不出来再点开看。

### 练习 1：NVMe 管理命令（类型化的命令）

先打个比方。

> **💡 生活比喻**
> 第 2 章把类型化的命令比作自动售货机：看按钮，就知道会掉下来什么。这道题再加一条规矩。仓库里有一排储物柜，每格有编号；仓库的工人也各有编号。光看数字，“6 号柜”和“6 号员工”都是 6，单子上只写一个 6，谁也说不清指的是哪个。办法是给编号贴上标签：“柜子 6 号”“员工 6 号”。标签不一样，就拿不错。
>
> 对应到程序里：储物柜是 NVMe 硬盘上的**命名空间（namespace）**，也就是硬盘划出来的一块块可以单独读写的存储空间；“柜子编号”这个标签，就是要你写的新类型 `NamespaceId`。它里面装的还是一个 `u32`，可是别的 `u32` 数字想冒充它，编译器不答应。

给 NVMe 的管理命令（admin 命令）设计一个类型化的命令接口：

- `Identify` → `IdentifyResponse`（型号、序列号、固件版本）
- `GetLogPage` → `SmartLog`（温度、剩余备用空间、读取的数据量）
- `GetFeature` → 针对具体特性的回应

要求：
1. 命令的类型决定回应的类型
2. 不做运行时分发——只能用静态分发
3. 加一个 `NamespaceId` 新类型，防止把命名空间编号和别的 `u32` 混在一起

**提示：** 照着第 2 章 `IpmiCmd` trait 的模式来写，只是常量要换成 NVMe 自己的。

> **📖 名词解释**
> - **NVMe 管理命令（admin 命令）**：第 2 章学过。NVMe 是和固态硬盘说话的协议，管理命令是其中不读写数据、只做查询和设置的那一类。
> - **`Identify`**：问硬盘“你是谁”，拿回型号、序列号和固件版本号，装在 `IdentifyResponse` 里。
> - **`GetLogPage`（读取日志页）**：把硬盘记的某一页日志取回来。这道题取的是 **SMART 日志**（`SmartLog`），一页健康记录，里面有三样：温度（`temperature_kelvin`，单位是开尔文）；**剩余备用空间**（available spare，硬盘留了一些备用的存储单元，专门顶替坏掉的，这是还能用的那部分，用百分比表示）；**读取的数据量**（data units read，到目前为止一共读了多少数据）。
> - **`GetFeature`（查看特性）**：NVMe 里一项可以查看、可以设置的参数，叫一个**特性（feature）**。参考答案里查的那一项叫 **Arbitration（仲裁）**，它规定高、中、低三档优先级的命令各占多大的分量（weight）。
> - **提交队列（SQ，Submission Queue）和完成队列（CQ，Completion Queue）**：主机把要硬盘做的事写进提交队列，一条叫一个**提交队列条目（SQE，Submission Queue Entry）**；硬盘做完，把结果放进完成队列。好比一个投递箱和一个取件格。
> - **`/dev/nvme0`**：Linux 系统里第一块 NVMe 硬盘对应的“设备文件”。程序打开它，才能和这块硬盘说话。
> - **`Box<dyn …>` 和向下转型（downcasting）**：`Box` 是一个收纳盒；`Box<dyn …>` 是一个“什么命令都能装”的通用盒子，装进去以后就不知道具体是哪一种了。向下转型是等程序跑起来，再打开盒子问“你原来是哪一种”，把它变回具体的类型。这两种做法都要到运行时才知道类型，所以这道题不用它们。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 1）</summary>

```rust,ignore
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NamespaceId(pub u32);

#[derive(Debug, Clone, PartialEq)]
pub struct IdentifyResponse {
    pub model: String,
    pub serial: String,
    pub firmware_rev: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SmartLog {
    pub temperature_kelvin: u16,
    pub available_spare_pct: u8,
    pub data_units_read: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArbitrationFeature {
    pub high_priority_weight: u8,
    pub medium_priority_weight: u8,
    pub low_priority_weight: u8,
}

/// 核心模式：用关联类型把每种命令的回应类型钉死。
pub trait NvmeAdminCmd {
    type Response;
    fn opcode(&self) -> u8;
    fn nsid(&self) -> Option<NamespaceId>;
    fn parse_response(&self, raw: &[u8]) -> io::Result<Self::Response>;
}

pub struct Identify { pub nsid: NamespaceId }

impl NvmeAdminCmd for Identify {
    type Response = IdentifyResponse;
    fn opcode(&self) -> u8 { 0x06 }
    fn nsid(&self) -> Option<NamespaceId> { Some(self.nsid) }
    fn parse_response(&self, raw: &[u8]) -> io::Result<IdentifyResponse> {
        if raw.len() < 12 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "too short"));
        }
        Ok(IdentifyResponse {
            model: String::from_utf8_lossy(&raw[0..4]).trim().to_string(),
            serial: String::from_utf8_lossy(&raw[4..8]).trim().to_string(),
            firmware_rev: String::from_utf8_lossy(&raw[8..12]).trim().to_string(),
        })
    }
}

pub struct GetLogPage { pub log_id: u8 }

impl NvmeAdminCmd for GetLogPage {
    type Response = SmartLog;
    fn opcode(&self) -> u8 { 0x02 }
    fn nsid(&self) -> Option<NamespaceId> { None }
    fn parse_response(&self, raw: &[u8]) -> io::Result<SmartLog> {
        if raw.len() < 11 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "too short"));
        }
        Ok(SmartLog {
            temperature_kelvin: u16::from_le_bytes([raw[0], raw[1]]),
            available_spare_pct: raw[2],
            data_units_read: u64::from_le_bytes(raw[3..11].try_into().unwrap()),
        })
    }
}

pub struct GetFeature { pub feature_id: u8 }

impl NvmeAdminCmd for GetFeature {
    type Response = ArbitrationFeature;
    fn opcode(&self) -> u8 { 0x0A }
    fn nsid(&self) -> Option<NamespaceId> { None }
    fn parse_response(&self, raw: &[u8]) -> io::Result<ArbitrationFeature> {
        if raw.len() < 3 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "too short"));
        }
        Ok(ArbitrationFeature {
            high_priority_weight: raw[0],
            medium_priority_weight: raw[1],
            low_priority_weight: raw[2],
        })
    }
}

/// 静态分发——编译器为每一种命令类型各抄一份专用代码（单态化）。
pub struct NvmeController;

impl NvmeController {
    pub fn execute<C: NvmeAdminCmd>(&self, cmd: &C) -> io::Result<C::Response> {
        // 根据 cmd.opcode()/cmd.nsid() 拼出 SQE（提交队列条目），
        // 提交到 SQ（提交队列），等 CQ（完成队列）报告做完，然后：
        let raw = self.submit_and_read(cmd.opcode())?;
        cmd.parse_response(&raw)
    }

    fn submit_and_read(&self, _opcode: u8) -> io::Result<Vec<u8>> {
        // 真正的实现会去和 /dev/nvme0 这个设备文件打交道
        Ok(vec![0; 512])
    }
}
```

对照要求看答案：`NvmeAdminCmd` 和第 2 章的 `IpmiCmd` 是同一个形状，只是多了一个 `nsid()`。有的命令要说明“对哪个命名空间做”，比如 `Identify`，它的 `nsid()` 返回 `Some(self.nsid)`；有的命令和具体的命名空间无关，比如 `GetLogPage` 和 `GetFeature`，它们返回 `None`。`execute()` 只写了一份，却是泛型的：你交给它哪种命令，它就交回哪种回应。

**关键要点：**
- `NamespaceId(u32)` 让命名空间编号不会被当成随便哪个 `u32` 数值混着用。
- `NvmeAdminCmd::Response` 就是那张“类型索引表”——`execute()` 返回的正好是 `C::Response`。
- 完全是静态分发：没有 `Box<dyn …>`，也没有运行时的向下转型。

</details>

### 练习 2：固件更新状态机（类型状态）

先打个比方。

> **💡 生活比喻**
> 想一想手机更新系统：
>
> 1. 平时手机安安静静地待着（空闲）。
> 2. 你点了“更新”，新系统的文件一块一块地下载下来，进度条一点点往前走（上传中）。每下载一块，进度就记一笔。
> 3. 下载途中可以点“取消”，手机回到原样（空闲）。
> 4. 下载完，手机先检查这份文件：完整吗？是官方出的吗？和这台手机配得上吗（校验中）。检查没通过，或者你点了“取消”，就回到空闲。检查通过了，系统才发给你一张“校验通过”的凭证。
> 5. 接下来是安装（应用中）。安装程序只认那张凭证：凭证交出去，才开始装。这一步没有“取消”按钮，因为装到一半停下来，手机可能就开不了机了。
> 6. 装完自动重启（重启中）。重启好，显示新的版本号（完成）。
>
> 对应到程序里：下载一块文件是 `send_chunk`，进度条是 `bytes_sent`；“检查文件”是 `verify`；那张凭证是证明令牌 `VerifiedImage`；“交出凭证才能安装”是 `apply`，它会把凭证用掉；点“取消”是 `abort`。每一步的状态——空闲、上传中、校验中、应用中、重启中、完成——都是一个类型，这就是第 5 章讲的类型状态：你手里拿着哪种“单子”，就知道办到了哪一步。

给 BMC 的固件更新过程建一个模型，也就是它从开始到结束的整个生命周期：

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Uploading : begin_upload()
    Uploading --> Uploading : send_chunk(data)
    Uploading --> Verifying : finish_upload()
    Uploading --> Idle : abort()
    Verifying --> Applying : verify() ✅ + VerifiedImage token
    Verifying --> Idle : verify() ❌ or abort()
    Applying --> Rebooting : apply(token)
    Rebooting --> Complete : reboot_complete()
    Complete --> [*]

    note right of Applying : No abort() — irreversible
    note right of Verifying : VerifiedImage is a proof token
```

把图翻译成大白话。这是一张**状态图**，画的是能从哪个状态走到哪个状态。图里保留的是英文写法：`[*]` 是起点和终点；箭头的意思是“调用箭头上写的那个方法，就从左边的状态走到右边的状态”；`note` 开头的两行是贴在旁边的便签。

- **空闲（`Idle`）**：调用 `begin_upload()`（开始上传）→ 上传中。
- **上传中（`Uploading`）**：调用 `send_chunk(data)`（发一块数据），还在上传中；调用 `finish_upload()`（上传结束）→ 校验中；调用 `abort()`（中止）→ 回到空闲。
- **校验中（`Verifying`）**：`verify()` 通过（✅），同时拿到一张 `VerifiedImage` 令牌 → 应用中；`verify()` 没通过（❌），或者调用 `abort()` → 回到空闲。
- **应用中（`Applying`）**：`apply(token)`（凭令牌开始写入）→ 重启中。旁边的便签写着：没有 `abort()`——这一步不可逆。
- **重启中（`Rebooting`）**：`reboot_complete()`（重启完成）→ 完成。
- **完成（`Complete`）**：走到终点 `[*]`。另一张便签写着：`VerifiedImage` 是一张证明令牌。

要求：
1. 每个状态都是一个单独的类型
2. 只有在空闲状态（`Idle`）才能开始上传
3. 必须上传完，才能校验
4. 只有校验成功以后才能应用——应用时要收下一张 `VerifiedImage` 证明令牌
5. 应用以后，唯一能做的事是重启
6. 加一个 `abort()` 方法，上传中（`Uploading`）和校验中（`Verifying`）都能用（但应用中（`Applying`）不行——太晚了）

**提示：** 把类型状态（第 5 章）和能力令牌（第 4 章）结合起来用。

> **📖 名词解释**
> - **固件更新（firmware update）**：给设备换上新的固件。固件是设备内部自带的程序；BMC 是服务器主板上的一块小电脑（第 2 章讲过）。
> - **生命周期（lifecycle）**：一件事从开始到结束的整个过程。
> - **中止（abort）**：放弃这次更新，回到空闲状态。
> - **数据块（chunk）**：一整份固件镜像太大，要切成一小块一小块地传。
> - **刷写（flashing）**：把新固件真正写进设备的那一步，也就是“应用”。写到一半停下来，设备可能就坏了，所以这一步**不可逆（irreversible）**：一旦开始，就没有回头路。
> - **CRC、签名（signature）、兼容性（compatibility）**：校验时查的三样东西。CRC 是从整份数据算出来的一小段校验码，数据坏了一点，校验码就对不上；签名是发布者盖的“章”，证明这份固件是正规发布的、没被人改过；兼容性是问“这份固件配得上这台设备吗”。
> - **`bmc_addr`**：BMC 在网络上的地址，比如用法里的 `192.168.1.100`。要给它更新固件，得先按地址找到它。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 2）</summary>

```rust,ignore
// --- 状态类型 ---
// 设计上的选择：这里把状态直接存在字段里（`_state: S`），而不是用
// `PhantomData<S>`（第 5 章的做法）。这样一来，状态就能带着数据——
// 例如 `Uploading { bytes_sent: usize }` 会记录进度。状态只是单纯的标记
// （大小为零）时，用 `PhantomData`；状态要带着真正有用的运行时数据时，
// 就直接存在字段里。
pub struct Idle;
pub struct Uploading { bytes_sent: usize }  // 不是零大小类型——它带着进度数据
pub struct Verifying;
pub struct Applying;
pub struct Rebooting;
pub struct Complete;

/// 证明令牌：只能在校验函数 verify() 里面被造出来。
pub struct VerifiedImage { _private: () }

pub struct FwUpdate<S> {
    bmc_addr: String,
    _state: S,
}

impl FwUpdate<Idle> {
    pub fn new(bmc_addr: &str) -> Self {
        FwUpdate { bmc_addr: bmc_addr.to_string(), _state: Idle }
    }
    pub fn begin_upload(self) -> FwUpdate<Uploading> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Uploading { bytes_sent: 0 } }
    }
}

impl FwUpdate<Uploading> {
    pub fn send_chunk(mut self, chunk: &[u8]) -> Self {
        self._state.bytes_sent += chunk.len();
        self
    }
    pub fn finish_upload(self) -> FwUpdate<Verifying> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Verifying }
    }
    /// 上传过程中可以中止（abort）——回到空闲状态。
    pub fn abort(self) -> FwUpdate<Idle> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Idle }
    }
}

impl FwUpdate<Verifying> {
    /// 校验成功时，返回下一个状态，外加一张 VerifiedImage 证明令牌。
    pub fn verify(self) -> Result<(FwUpdate<Applying>, VerifiedImage), FwUpdate<Idle>> {
        // 真正的实现会检查 CRC 校验码、数字签名和兼容性
        let token = VerifiedImage { _private: () };
        Ok((
            FwUpdate { bmc_addr: self.bmc_addr, _state: Applying },
            token,
        ))
    }
    /// 校验过程中可以中止。
    pub fn abort(self) -> FwUpdate<Idle> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Idle }
    }
}

impl FwUpdate<Applying> {
    /// 会用掉 VerifiedImage 证明令牌——没有校验过就不能应用。
    /// 注意：这里故意没有 abort() 方法——一旦开始刷写，中途停下来就太危险了。
    pub fn apply(self, _proof: VerifiedImage) -> FwUpdate<Rebooting> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Rebooting }
    }
}

impl FwUpdate<Rebooting> {
    pub fn wait_for_reboot(self) -> FwUpdate<Complete> {
        FwUpdate { bmc_addr: self.bmc_addr, _state: Complete }
    }
}

impl FwUpdate<Complete> {
    pub fn version(&self) -> &str { "2.1.0" }
}

// 用法：
// let fw = FwUpdate::new("192.168.1.100")
//     .begin_upload()
//     .send_chunk(b"image_data")
//     .finish_upload();
// let (fw, proof) = fw.verify().map_err(|_| "verify failed")?;
// let fw = fw.apply(proof).wait_for_reboot();
// println!("New version: {}", fw.version());
```

对照要求看答案：六个状态是六个类型。每个 `impl FwUpdate<...>` 块里，只写这个状态才有的方法。所以 `abort()` 只出现在 `FwUpdate<Uploading>` 和 `FwUpdate<Verifying>` 两个块里；`FwUpdate<Applying>` 那个块里根本没有它。`verify()` 的返回类型是 `Result<(FwUpdate<Applying>, VerifiedImage), FwUpdate<Idle>>`：成功时交回两样东西——下一个状态和一张证明令牌；失败时交回的是回到空闲状态的 `FwUpdate<Idle>`。

最后那段“用法”整个写在注释里，一步一步是：新建一次更新 → 开始上传 → 发一块数据 → 结束上传 → 校验（没通过，就带着 `verify failed` 这句话报错返回）→ 交出凭证去应用 → 等重启 → 打印新版本号。

**关键要点：**
- `abort()` 只存在于 `FwUpdate<Uploading>` 和 `FwUpdate<Verifying>` 上——在 `FwUpdate<Applying>` 上调用它，是一个**编译错误**，而不是运行时才做的检查。
- `VerifiedImage` 有一个私有字段，所以只有 `verify()` 能造出它。
- `apply()` 会把证明令牌用掉——你没法跳过校验。

</details>

### 练习 3：传感器读数处理流水线（量纲分析）

先打个比方。

> **💡 生活比喻**
> 第 6 章把带单位的数比作贴了标签的罐子。乘法也有自己的规矩。买本子的时候，“每本 5 元”乘“3 本”，得到的一定是“15 元”：单价乘数量，得出的是总价。两个带单位的东西相乘，结果带什么单位，是由这两样东西定好的，只可能有一种结果——你不会算出“15 本”，也不会算出“15 元每本”。
>
> 对应到程序里：“每本 5 元”是 `Volts`（伏特），“3 本”是 `Amperes`（安培），“15 元”是 `Watts`（瓦特）。这就是题目里的 P = V × I：功率 = 电压 × 电流。

搭一条完整的传感器处理流水线：

1. 定义新类型：`RawAdc`、`Celsius`、`Fahrenheit`、`Volts`、`Millivolts`、`Watts`
2. 实现 `From<Celsius> for Fahrenheit`，反过来也要实现
3. 写出 `impl Mul<Volts, Output=Watts> for Amperes`（P = V × I，功率 = 电压 × 电流）
4. 搭一个 `Threshold<T>` 泛型检查器
5. 写一条流水线：ADC → 校准（calibration）→ 阈值检查 → 结果

下面这些事，编译器都应该拒绝：拿 `Celsius` 和 `Volts` 比较、把 `Watts` 和 `Rpm` 相加、在要 `Volts` 的地方传 `Millivolts`。

> **📖 名词解释**
> - **`RawAdc`**：ADC 的原始读数。ADC（模数转换器）是第 6 章讲过的零件：把电压的高低变成一个整数读数。这个数只是“第几格”，还不是温度。
> - **`Amperes`（安培）**：电流的单位。伏特（`Volts`）是电压的单位，瓦特（`Watts`）是功率的单位，功率 = 电压 × 电流。
> - **`Mul` trait**：规定“`*` 号用在这个类型上该怎么算”的能力清单。`impl Mul<Amperes> for Volts` 的意思是“伏特乘安培”，里面的 `type Output = Watts` 把结果的单位定成瓦特。像这样两种不同单位的量相乘、得到第三种单位，叫**跨单位乘法（cross-unit multiplication）**。
> - **ΔT（温度差）**：Δ 是一个希腊字母，数学和物理里用它表示“相差多少”，ΔT 就是“温度差”。第 6 章提过：两个温度直接相加，在物理上讲不通；真要算，得另外定义一个“温度差”类型。
> - **隐式转换（implicit coercion）**：不用你写换算，编译器悄悄把一种类型当成另一种类型来用。新类型不做这种事：毫伏不能直接当伏特用，必须明明白白地转换。
> - **泛型检查器 `Threshold<T>`**：第 6 章讲过的阈值检查。空格 `T` 里填哪种单位，它就只检查哪种单位的读数。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 3）</summary>

```rust,ignore
use std::ops::{Add, Sub, Mul};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct RawAdc(pub u16);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fahrenheit(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Millivolts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amperes(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f64);

// --- 安全的转换 ---
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self { Fahrenheit(c.0 * 9.0 / 5.0 + 32.0) }
}
impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self { Celsius((f.0 - 32.0) * 5.0 / 9.0) }
}
impl From<Millivolts> for Volts {
    fn from(mv: Millivolts) -> Self { Volts(mv.0 / 1000.0) }
}
impl From<Volts> for Millivolts {
    fn from(v: Volts) -> Self { Millivolts(v.0 * 1000.0) }
}

// --- 同一种单位的类型之间做算术 ---
// 注意：把两个绝对温度相加（25°C + 30°C），在物理上
// 是说不通的——更严谨的做法，见第 6 章对 ΔT（温度差）新类型的讨论。
// 这里为了练习，先从简。
impl Add for Celsius {
    type Output = Celsius;
    fn add(self, rhs: Self) -> Celsius { Celsius(self.0 + rhs.0) }
}
impl Sub for Celsius {
    type Output = Celsius;
    fn sub(self, rhs: Self) -> Celsius { Celsius(self.0 - rhs.0) }
}

// P = V × I（跨单位的乘法）
impl Mul<Amperes> for Volts {
    type Output = Watts;
    fn mul(self, rhs: Amperes) -> Watts { Watts(self.0 * rhs.0) }
}

// --- 泛型阈值检查器 ---
// 练习 3 扩展了第 6 章的 Threshold：改用泛型的 ThresholdResult<T>，
// 让结果里装着触发它的那个读数——它是在第 6 章那个更简单的
// ThresholdResult { Normal, Warning, Critical } 枚举上改进出来的。
pub enum ThresholdResult<T> {
    Normal(T),
    Warning(T),
    Critical(T),
}

pub struct Threshold<T> {
    pub warning: T,
    pub critical: T,
}

// 泛型实现——任何支持 PartialOrd 的单位类型都能用。
impl<T: PartialOrd + Copy> Threshold<T> {
    pub fn check(&self, reading: T) -> ThresholdResult<T> {
        if reading >= self.critical {
            ThresholdResult::Critical(reading)
        } else if reading >= self.warning {
            ThresholdResult::Warning(reading)
        } else {
            ThresholdResult::Normal(reading)
        }
    }
}
// 现在 `Threshold<Rpm>`、`Threshold<Volts>` 等等都能自动用了。

// --- 流水线：ADC → 校准 → 阈值检查 → 结果 ---
pub struct CalibrationParams {
    pub scale: f64,  // 每 1 °C 对应多少个 ADC 计数
    pub offset: f64, // ADC 读数为 0 时对应的 °C
}

pub fn calibrate(raw: RawAdc, params: &CalibrationParams) -> Celsius {
    Celsius(raw.0 as f64 / params.scale + params.offset)
}

pub fn sensor_pipeline(
    raw: RawAdc,
    params: &CalibrationParams,
    threshold: &Threshold<Celsius>,
) -> ThresholdResult<Celsius> {
    let temp = calibrate(raw, params);
    threshold.check(temp)
}

// 编译期安全——下面这几行根本编译不过：
// let _ = Celsius(25.0) + Volts(12.0);   // 编译错误：类型不匹配（mismatched types）
// let _: Millivolts = Volts(1.0);         // 编译错误：不会隐式转换
// let _ = Watts(100.0) + Rpm(3000);       // 编译错误：类型不匹配（mismatched types）
```

对照要求看答案：和第 6 章比，这里的 `ThresholdResult<T>` 多带了一样东西——触发它的那个读数。`check` 先比“严重”这条线，再比“警告”这条线：越过了哪条线，就报哪一级，读数也一起装在结果里交回来。最下面三行注释，是三个编译不过的例子。

**关键要点：**
- 每一种物理单位都是一个单独的类型——不会不小心混用。
- `Mul<Amperes> for Volts` 得到的是 `Watts`，把 P = V × I 这条公式写进了类型系统。
- 相关的单位之间，用显式的 `From` 转换（mV ↔ V，°C ↔ °F）。
- `Threshold<Celsius>` 只接受 `Celsius`——不可能不小心拿转速 RPM 来做阈值检查。

</details>

### 练习 4：遍历 PCIe 的 capability 链表（幻影类型 + 经过校验的边界）

先打个比方。

> **💡 生活比喻**
> 第 7 章把经过校验的边界比作游乐园的大门：门口查一次票，发一只手环，园里各个项目只认手环。第 9 章把幻影类型比作贴在箱子上的标签：标签不占地方，检查员只认标签。这道题把两样合起来用。
>
> 想一条走廊，两边是一间间小铺，每间门口都钉着两块小牌：一块写着“这是哪种店”，另一块写着“下一家在几号门”。走廊入口的告示牌上，写着第一家在几号门。巡检员从第一家开始，照着“下一家”的牌子一间一间走过去，直到牌子写着“到头了”为止。这样一间间走过去，就叫**遍历**一张链表。
>
> 可是门牌可能写错，店里的货也可能缺斤短两。所以巡检员每到一间，先把这家原样记在一张草稿单上（`RawCapability`，还没经过校验），再拿给质检员（`TryFrom`）检查：门牌写的是“电源管理”，货也够数，才发一张盖了章的正式单子，上面贴着“电源管理”的标签（`ValidCapability<PowerMgmt>`）。读数用的工具只认标签：电源管理的读法 `pm_control()`，只认贴着“电源管理”标签的正式单子；拿一张贴着“MSI”标签的单子来，它根本不收。
>
> 对应到程序里：小铺是配置空间里的一项 capability；两块小牌是它开头的两个字节——编号和“下一项在哪里”；巡检员是 `CapabilityWalker`；质检员是 `TryFrom`；正式单子上贴的标签，是幻影类型参数 `Kind`。

> **📖 名词解释**
> - **capability（能力）**：PCIe 设备的一项“附加功能”，比如用某种方式发中断、管理电源。每项功能在设备的配置空间里占一小块，开头的两个字节分别是它的编号（capability ID）和“下一项在哪里”。
> - **PCIe 配置空间（config space）**：每个 PCIe 设备自带的一小块标准格式的“登记栏”。电脑启动时，系统去读它，弄清楚“这是什么设备、要怎么用”。
> - **链表（linked list）**：一串小块，每一块都记着“下一块在哪里”。想找下一块，照着这个指引走就行，不需要把所有块挨着排在一起。
> - **遍历（walk）**：沿着链表从第一块开始，一块一块走到最后。
> - **MSI、MSI-X**：PCIe 设备“发中断”的两种办法。中断，就是设备告诉 CPU“我有事了，快来处理”。MSI-X 是 MSI 的升级版。
> - **电源管理（Power Management）**：让设备闲着的时候省电的功能。
> - **寄存器布局（register layout）**：一块数据里各个寄存器怎么排：哪个字节放什么、各占多宽。
> - **幻影类型、`PhantomData`**：第 9 章讲的“贴标签”的办法。`ValidCapability<Kind>` 尖括号里的 `Kind` 就是标签；`Msi`、`MsiX`、`PciExpress`、`PowerMgmt` 是四种互不相同的标记类型（marker type）——不带任何数据、大小为 0 的类型，只起“贴标签”的作用。
> - **`TryFrom`**：第 7 章用过的 trait，意思是“可以试着从另一种类型的值转过来，而且可能转不过去”。转成了，交回 `Ok`；没转成，交回 `Err`。
> - **迭代器（iterator）**：一条传送带，每次吐出一个元素，直到没有为止。
> - **访问方法（accessor）**：从已经校验过的数据里读出某一个数的方法，比如 `pm_control()`。

请给 PCIe 的 capability 链表建模：

1. `RawCapability`——从配置空间里读出来、还没经过校验的字节
2. `ValidCapability`——已经解析并校验过的（通过 `TryFrom`）
3. 每一种 capability（MSI、MSI-X、PCI Express、电源管理）都有一套自己的寄存器布局，用幻影类型来区分
4. 遍历这张链表，返回一个迭代器，里面是一个个 `ValidCapability` 值

**提示：** 把经过校验的边界（第 7 章）和幻影类型（第 9 章）结合起来用。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 4）</summary>

```rust,ignore
use std::marker::PhantomData;

// --- 各类 capability 用的幻影标记 ---
pub struct Msi;
pub struct MsiX;
pub struct PciExpress;
pub struct PowerMgmt;

// PCI 规范里规定的 capability 编号
const CAP_ID_PM:   u8 = 0x01;
const CAP_ID_MSI:  u8 = 0x05;
const CAP_ID_PCIE: u8 = 0x10;
const CAP_ID_MSIX: u8 = 0x11;

/// 没经过校验的字节——可能是垃圾数据。
#[derive(Debug)]
pub struct RawCapability {
    pub id: u8,
    pub next_ptr: u8,
    pub data: Vec<u8>,
}

/// 经过校验、并且打上了类型标签的 capability。
#[derive(Debug)]
pub struct ValidCapability<Kind> {
    id: u8,
    next_ptr: u8,
    data: Vec<u8>,
    _kind: PhantomData<Kind>,
}

// --- TryFrom：“解析，而不是验证”的边界 ---
impl TryFrom<RawCapability> for ValidCapability<PowerMgmt> {
    type Error = &'static str;
    fn try_from(raw: RawCapability) -> Result<Self, Self::Error> {
        if raw.id != CAP_ID_PM { return Err("not a PM capability"); }
        if raw.data.len() < 2 { return Err("PM data too short"); }
        Ok(ValidCapability {
            id: raw.id, next_ptr: raw.next_ptr,
            data: raw.data, _kind: PhantomData,
        })
    }
}

impl TryFrom<RawCapability> for ValidCapability<Msi> {
    type Error = &'static str;
    fn try_from(raw: RawCapability) -> Result<Self, Self::Error> {
        if raw.id != CAP_ID_MSI { return Err("not an MSI capability"); }
        if raw.data.len() < 6 { return Err("MSI data too short"); }
        Ok(ValidCapability {
            id: raw.id, next_ptr: raw.next_ptr,
            data: raw.data, _kind: PhantomData,
        })
    }
}

// （MsiX、PciExpress 的 TryFrom 实现与此类似——为简洁起见省略）

// --- 类型安全的访问方法：只在对应的那种 capability 上才有 ---
impl ValidCapability<PowerMgmt> {
    pub fn pm_control(&self) -> u16 {
        u16::from_le_bytes([self.data[0], self.data[1]])
    }
}

impl ValidCapability<Msi> {
    pub fn message_control(&self) -> u16 {
        u16::from_le_bytes([self.data[0], self.data[1]])
    }
    pub fn vectors_requested(&self) -> u32 {
        1 << ((self.message_control() >> 1) & 0x07)
    }
}

impl ValidCapability<MsiX> {
    pub fn table_size(&self) -> u16 {
        (u16::from_le_bytes([self.data[0], self.data[1]]) & 0x07FF) + 1
    }
}

// --- capability 遍历器：沿着链表一项一项走过去 ---
pub struct CapabilityWalker<'a> {
    config_space: &'a [u8],
    next_ptr: u8,
}

impl<'a> CapabilityWalker<'a> {
    pub fn new(config_space: &'a [u8]) -> Self {
        // capability 指针存放在 PCI 配置空间偏移 0x34 处
        let first_ptr = if config_space.len() > 0x34 {
            config_space[0x34]
        } else { 0 };
        CapabilityWalker { config_space, next_ptr: first_ptr }
    }
}

impl<'a> Iterator for CapabilityWalker<'a> {
    type Item = RawCapability;
    fn next(&mut self) -> Option<RawCapability> {
        if self.next_ptr == 0 { return None; }
        let off = self.next_ptr as usize;
        if off + 2 > self.config_space.len() { return None; }
        let id = self.config_space[off];
        let next = self.config_space[off + 1];
        let end = if next > 0 { next as usize } else {
            (off + 16).min(self.config_space.len())
        };
        let data = self.config_space[off + 2..end].to_vec();
        self.next_ptr = next;
        Some(RawCapability { id, next_ptr: next, data })
    }
}

// 用法：
// for raw_cap in CapabilityWalker::new(&config_space) {
//     if let Ok(pm) = ValidCapability::<PowerMgmt>::try_from(raw_cap) {
//         println!("PM control: 0x{:04X}", pm.pm_control());
//     }
// }
```

对照要求看答案：`RawCapability` 是草稿单，三个字段都写着 `pub`，谁都能照着配置空间里的字节造一个，所以它可能是垃圾。`ValidCapability<Kind>` 是正式单子：四个字段都没有 `pub`，外面的代码造不出它，只能走 `TryFrom` 这条路；字段 `_kind: PhantomData<Kind>` 一个字节都不占，只告诉编译器这张单子贴的是哪种标签。两个 `TryFrom` 实现各查两件事——编号对不对，数据够不够长：电源管理要至少 2 个字节，MSI 要至少 6 个字节；查不过去，就交回一句说明原因的错误文字。

`CapabilityWalker` 是巡检员。`new()` 先看配置空间够不够长，够的话就把 `0x34` 号格子里的数当作第一家的位置。每调用一次 `next()`，它读出当前位置的编号和“下一家的位置”，把这家开头两个字节之后、下一家开头之前的字节收进 `data`（如果这是最后一家，就最多取到它开头往后 16 个字节），然后把位置挪到下一家。“下一家”写的是 0，它就回答 `None`，表示走完了。注意这里和题目第 4 条有点不一样：迭代器吐出来的是 `RawCapability`，校验这一步留给了调用方——“用法”那段注释里，调用方正是一个一个地用 `try_from` 来校验的。

**关键要点：**
- 从 `RawCapability` 变成 `ValidCapability<Kind>`，这一步就是“解析，而不是验证”的边界。
- `pm_control()` 只存在于 `ValidCapability<PowerMgmt>` 上——对一个 MSI capability 调用它，是编译错误。
- `CapabilityWalker` 这个迭代器吐出来的是原始的 capability；调用方用 `TryFrom` 校验自己关心的那几种。

</details>

### 练习 5：多协议健康检查（能力混入）

先打个比方。

> **💡 生活比喻**
> 第 8 章把配料 trait 和混入 trait 比作烘焙教室：操作台的配料架上贴着标签（“我有鸡蛋”“我有牛奶”），墙上备着做法卡，每张卡开头列着它要的配料；哪个操作台上配料齐全，哪张做法卡就自动贴到那个操作台上。
>
> 这道题给服务器做“体检”，体检分成三科：量体温、查硬盘、核对 BMC 的记录。每一科的检查，都要几样固定的“家伙什”：
>
> - 量体温这一科，要两样：IPMI（读温度）和 GPIO（看有没有报警）。
> - 查硬盘这一科，只要一样：能读硬盘 SMART 日志的 NVMe 命令行工具。
> - 核对 BMC 这一科，要两样：IPMI 和 Redfish。
>
> “家伙什”就是配料，每一科的检查就是一张做法卡。四样家伙什全备齐的操作台 `FullPlatformController`，三张做法卡都归它；只摆了 NVMe 工具的操作台 `StorageOnlyController`，只拿到“查硬盘”这一张。想让它量体温？不是“量不了”，而是它身上根本没有“量体温”这个方法。
>
> 对应到程序里：操作台是控制器类型；配料架上的标签是配料 trait（`HasIpmi`、`HasRedfish`、`HasNvmeCli`、`HasGpio`）；做法卡是混入 trait（`ThermalHealthMixin`、`StorageHealthMixin`、`BmcHealthMixin`）；“配料齐全就自动贴卡”的规矩是 blanket 实现。

> **📖 名词解释**
> - **多协议（multi-protocol）**：同时用好几种“和硬件说话的规矩”。这里是 IPMI、Redfish、NVMe 命令行和 GPIO 四种。协议（protocol）是双方约好的一套通信规矩。
> - **健康检查（health check）**：给硬件做“体检”：读一读温度、硬盘状况这些指标，看它健不健康。
> - **框架（framework）**：一套搭好的骨架。它规定有哪几个零件、零件之间怎样配合，具体内容由用的人往里填。
> - **配料 trait、混入 trait、blanket 实现**：都是第 8 章的内容，含义见上面的比喻。写 `ThermalHealthMixin: HasIpmi + HasGpio`，冒号后面的就是这张做法卡要的配料。
> - **IPMI、Redfish、NVMe 命令行（NVMe CLI）**：三种和硬件打交道的办法。IPMI 是一套远程监控和管理服务器的标准接口；Redfish 是另一套，做法像访问网页；NVMe 命令行是在命令行里跟 NVMe 固态硬盘打交道的工具，`/dev/nvme0` 是 Linux 系统里第一块 NVMe 硬盘对应的“设备文件”（练习 1 讲过）。
> - **GPIO**：芯片上一根根由程序控制的引脚（pin）。`gpio_read_alert` 是读一根引脚，看报警信号有没有响：响了是 `true`。
> - **SMART 日志、备用空间（spare）**：SMART 日志是硬盘自己记的一页健康记录（练习 1 讲过），里面有温度（单位是开尔文，数值比摄氏度大 273 左右）、还剩多少备用空间等。备用空间是硬盘留出来、专门顶替坏掉的存储单元的那部分；`spare_pct` 是它还剩百分之几。代码里的 343 开尔文，大约就是 70 摄氏度。
> - **交叉核对（cross-validate）**：同一件事，从两条不同的路各拿一份信息，互相对一对，看是不是一致。

请搭一个健康检查框架：

1. 定义配料 trait：`HasIpmi`、`HasRedfish`、`HasNvmeCli`、`HasGpio`
2. 创建混入 trait：
   - `ThermalHealthMixin`（要求有 `HasIpmi` + `HasGpio`）——读温度、检查告警
   - `StorageHealthMixin`（要求有 `HasNvmeCli`）——检查 SMART 数据
   - `BmcHealthMixin`（要求有 `HasIpmi` + `HasRedfish`）——交叉核对 BMC 的数据
3. 搭一个 `FullPlatformController`，让它实现所有的配料 trait
4. 搭一个 `StorageOnlyController`，让它只实现 `HasNvmeCli`
5. 验证 `StorageOnlyController` 拿到了 `StorageHealthMixin`，但**没有**另外两个

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 5）</summary>

```rust,ignore
// --- 配料 trait ---
pub trait HasIpmi {
    fn ipmi_read_sensor(&self, id: u8) -> f64;
}
pub trait HasRedfish {
    fn redfish_get(&self, path: &str) -> String;
}
pub trait HasNvmeCli {
    fn nvme_smart_log(&self, dev: &str) -> SmartData;
}
pub trait HasGpio {
    fn gpio_read_alert(&self, pin: u8) -> bool;
}

pub struct SmartData {
    pub temperature_kelvin: u16,
    pub spare_pct: u8,
}

// --- 带 blanket 实现的混入 trait ---
pub trait ThermalHealthMixin: HasIpmi + HasGpio {
    fn thermal_check(&self) -> ThermalStatus {
        let temp = self.ipmi_read_sensor(0x01);
        let alert = self.gpio_read_alert(12);
        ThermalStatus { temperature: temp, alert_active: alert }
    }
}
impl<T: HasIpmi + HasGpio> ThermalHealthMixin for T {}

pub trait StorageHealthMixin: HasNvmeCli {
    fn storage_check(&self) -> StorageStatus {
        let smart = self.nvme_smart_log("/dev/nvme0");
        StorageStatus {
            temperature_ok: smart.temperature_kelvin < 343, // 70 °C
            spare_ok: smart.spare_pct > 10,
        }
    }
}
impl<T: HasNvmeCli> StorageHealthMixin for T {}

pub trait BmcHealthMixin: HasIpmi + HasRedfish {
    fn bmc_health(&self) -> BmcStatus {
        let ipmi_temp = self.ipmi_read_sensor(0x01);
        let rf_temp = self.redfish_get("/Thermal/Temperatures/0");
        BmcStatus { ipmi_temp, redfish_temp: rf_temp, consistent: true }
    }
}
impl<T: HasIpmi + HasRedfish> BmcHealthMixin for T {}

pub struct ThermalStatus { pub temperature: f64, pub alert_active: bool }
pub struct StorageStatus { pub temperature_ok: bool, pub spare_ok: bool }
pub struct BmcStatus { pub ipmi_temp: f64, pub redfish_temp: String, pub consistent: bool }

// --- 完整平台：配料全有 → 三个混入白送 ---
pub struct FullPlatformController;

impl HasIpmi for FullPlatformController {
    fn ipmi_read_sensor(&self, _id: u8) -> f64 { 42.0 }
}
impl HasRedfish for FullPlatformController {
    fn redfish_get(&self, _path: &str) -> String { "42.0".into() }
}
impl HasNvmeCli for FullPlatformController {
    fn nvme_smart_log(&self, _dev: &str) -> SmartData {
        SmartData { temperature_kelvin: 310, spare_pct: 95 }
    }
}
impl HasGpio for FullPlatformController {
    fn gpio_read_alert(&self, _pin: u8) -> bool { false }
}

// --- 只有存储：只有 HasNvmeCli → 只有 StorageHealthMixin ---
pub struct StorageOnlyController;

impl HasNvmeCli for StorageOnlyController {
    fn nvme_smart_log(&self, _dev: &str) -> SmartData {
        SmartData { temperature_kelvin: 315, spare_pct: 80 }
    }
}

// StorageOnlyController 自动得到 storage_check()。
// 在它上面调用 thermal_check() 或 bmc_health() 是编译错误（COMPILE ERROR）。
```

对照要求看答案：四个配料 trait 只提要求，各规定一个方法：比如实现了 `HasIpmi` 的类型必须会 `ipmi_read_sensor`，按编号读一个传感器，交回一个带小数点的数。三个混入 trait 冒号后面写的是它要的配料，花括号里是检查的做法；每个混入下面都跟着一条 blanket 实现，比如 `impl<T: HasIpmi + HasGpio> ThermalHealthMixin for T {}`，意思是“只要一个类型两样配料都有，这个混入就自动归它”。

于是四样配料齐全的 `FullPlatformController` 三个混入都拿到了；只有 `HasNvmeCli` 的 `StorageOnlyController` 只拿到 `StorageHealthMixin`。注意答案里的读数全是写死的假值：温度一律是 `42.0`，`consistent` 直接写成 `true`，硬盘状况也是固定的两个数。它只搭骨架，真正去读硬件、真正比对两份温度的逻辑，要你自己补。`storage_check` 的判断是：温度低于 343 开尔文算正常，备用空间高于 10% 算正常。

**关键要点：**
- blanket 实现 `impl<T: HasIpmi + HasGpio> ThermalHealthMixin for T {}`——任何同时实现了这两样配料的类型，都自动拿到这个混入。
- `StorageOnlyController` 只实现了 `HasNvmeCli`，所以编译器把 `StorageHealthMixin` 给它，却拒绝 `thermal_check()` 和 `bmc_health()`——一点运行时检查都不需要。
- 新加一个混入（比如 `NetworkHealthMixin: HasRedfish + HasGpio`）只要写一个 trait，再加一条 blanket 实现——已有的控制器只要条件够，就自动用上它。

</details>

### 练习 6：用会话类型规定的诊断协议（只能用一次的类型 + 类型状态）

先打个比方。

> **💡 生活比喻**
> 第 5 章把类型状态比作办事大厅：每办完一步，换发一种新的单子，你手里拿着哪种单子，就知道办到了哪一步。第 3 章把只能用一次的类型比作闸机口的票：递过去就撕掉，同一张票进不了第二次。这道题把两样合起来用。
>
> 这回来做“设备诊断”。单子有三种：准备单、进行中单、完成单。
>
> 1. 你先领一张**准备单**（`Setup`）。
> 2. 到窗口交出准备单，换一张**进行中单**（`Running`）。同时，窗口按你要做的检查项目，一项发一张**一次性券**。券不能复印。
> 3. 每做一项检查，就要交一张券。工作人员把券收走（第 3 章的闸机口），再把你手里的进行中单换成一张新的。想拿同一张券把同一项检查做两遍？券早就没了。
> 4. 券都交完以后，你交出进行中单，换一张**完成单**（`Complete`）。
> 5. 打印报告的窗口只认完成单。
>
> 对应到程序里：单子是 `DiagSession<...>` 尖括号里的状态类型；一次性券是 `TestToken`，它没有 `Clone` 和 `Copy`，所以不能复印，用一次就被移走；“收走旧单、换发新单”是 `start()`、`run_test()`、`finish()` 这三个方法，它们的第一个参数都是 `self`，会把旧会话用掉，再交回一个新会话；打印报告的窗口是 `report()`，它只写在 `DiagSession<Complete>` 上。

> **📖 名词解释**
> - **会话（session）**：一件事从开始到办完的一段完整过程。“诊断会话”就是：从准备好，到把各项测试跑完，再到出报告。
> - **会话类型（session type）**：用类型来规定通信双方“说话的顺序”——先发什么、再收什么。顺序不对，就编译不过。这道题把它用在一个诊断会话上：先准备、再跑测试、最后出报告，顺序同样由类型记住。
> - **诊断（diagnostics）**：给设备做检查，看它哪里不正常。
> - **测试用例（test case）**：一项要做的检查。用法里的 `vram`、`compute`、`thermal` 就是三项：显存、计算、温度；`"GPU stress"` 是这次诊断的名字，意思是“GPU 压力测试”。
> - **令牌（token）**：一张“允许做一件事”的凭证。`TestToken` 是只能用一次的测试令牌。
> - **移动（move）**：把一个值交出去。交出去以后，值归了别人，原来的主人不能再碰它。
> - **常量泛型（const generic）**：尖括号里除了能填类型，还能填一个具体的数。`DiagSession<Running, N>` 里的 `N` 就是一个数，可以在类型层面记住“还剩几张令牌”。
> - **`#[must_use]`**：贴在类型或函数上的一张标注，意思是“它给出的值必须被用掉；要是没人用，编译器就发警告”。`TestToken` 没有贴它，所以令牌没被用掉也不会有提示。
> - **`format!`**：一个宏（会写代码的代码，像印章）。`format!("{}: {}/{} passed", ...)` 里的三个 `{}` 是留的空，按顺序填进名字、通过数和总数。

请设计一个诊断会话，配上只能用一次的测试执行令牌：

1. `DiagSession` 一开始处于 `Setup` 状态
2. 切换到 `Running` 状态——这时发出 `N` 张执行令牌（每个测试用例一张）
3. 每个 `TestToken` 在测试运行时被用掉——防止同一个测试跑两遍
4. 所有令牌都被用掉以后，切换到 `Complete` 状态
5. 生成一份报告（只有在 `Complete` 状态里才能做）

**进阶：** 用一个常量泛型 `N`，在类型层面跟踪还剩多少个测试。

进阶这一步，还是那张进行中单：在上面印一行“还剩 N 张券”。每交一张券，换来的新单子上印的是“还剩 N 减 1 张”。再把“换完成单”的窗口改成只收印着“还剩 0 张”的单子。这样一来，手里只要还攥着券，就换不到能打印报告的完成单。数一数还剩几张，这件事就从运行时挪到了类型里，编译器在编译期就能查。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案（练习 6）</summary>

```rust,ignore
// --- 各状态对应的类型 ---
pub struct Setup;
pub struct Running;
pub struct Complete;

/// 只能用一次的测试令牌。没有 Clone，没有 Copy——用一次就被消耗掉。
pub struct TestToken {
    test_name: String,
}

#[derive(Debug)]
pub struct TestResult {
    pub test_name: String,
    pub passed: bool,
}

pub struct DiagSession<S> {
    name: String,
    results: Vec<TestResult>,
    _state: S,
}

impl DiagSession<Setup> {
    pub fn new(name: &str) -> Self {
        DiagSession {
            name: name.to_string(),
            results: Vec::new(),
            _state: Setup,
        }
    }

    /// 切换到 Running 状态——每个测试用例发一张令牌。
    pub fn start(self, test_names: &[&str]) -> (DiagSession<Running>, Vec<TestToken>) {
        let tokens = test_names.iter()
            .map(|n| TestToken { test_name: n.to_string() })
            .collect();
        (
            DiagSession {
                name: self.name,
                results: Vec::new(),
                _state: Running,
            },
            tokens,
        )
    }
}

impl DiagSession<Running> {
    /// 用掉一张令牌，跑一个测试。靠“移动”来防止同一个测试跑两遍。
    pub fn run_test(mut self, token: TestToken) -> Self {
        let passed = true; // 真正的代码会在这里跑实际的诊断
        self.results.push(TestResult {
            test_name: token.test_name,
            passed,
        });
        self
    }

    /// 切换到 Complete 状态。
    ///
    /// **注意：** 这份答案**没有**强制要求所有令牌都必须被用掉——
    /// 手里还有没用掉的令牌时，照样可以调用 `finish()`。
    /// 那些令牌只是被直接丢掉（它们没有标 `#[must_use]`）。
    /// 想在编译期完全强制，请用下面“进阶”提示里说的
    /// 常量泛型版本：在那个版本里，`finish()` 只在
    /// `DiagSession<Running, 0>` 上才有。
    pub fn finish(self) -> DiagSession<Complete> {
        DiagSession {
            name: self.name,
            results: self.results,
            _state: Complete,
        }
    }
}

impl DiagSession<Complete> {
    /// 报告只在 Complete 状态里才有。
    pub fn report(&self) -> String {
        let total = self.results.len();
        let passed = self.results.iter().filter(|r| r.passed).count();
        format!("{}: {}/{} passed", self.name, passed, total)
    }
}

// 用法：
// let session = DiagSession::new("GPU stress");
// let (mut session, tokens) = session.start(&["vram", "compute", "thermal"]);
// for token in tokens {
//     session = session.run_test(token);
// }
// let session = session.finish();
// println!("{}", session.report());  // 打印出 "GPU stress: 3/3 passed"，意思是“GPU 压力测试：3 项里 3 项通过”
//
// // 下面这些编译不过：
// // session.run_test(used_token);  →  错误：use of moved value（使用了被移走的值）
// // running_session.report();      →  错误：DiagSession<Running> 上没有 `report` 这个方法
```

对照要求看答案：`DiagSession<S>` 把状态类型直接当作字段 `_state` 存着，和练习 2 的答案一样。`start()`、`run_test()`、`finish()` 的第一个参数都是 `self`，所以每调用一次，旧会话就被用掉，交回来的是带着新状态的会话（`run_test` 是记下一条结果以后，把会话再交回来）。`run_test(mut self, token: TestToken)` 连令牌也按值收下：令牌被移进函数里，用完就没了。所以“用法”最后那两行编译不过：`used_token` 已经被移走了；而 `DiagSession<Running>` 上根本没有 `report` 这个方法，测试跑到一半想出报告，找不到它。

还要留意答案里那段提示：这份答案**没有**保证“所有令牌都用完了”。手里还剩着令牌时，`finish()` 照样能调用，剩下的令牌只是被直接丢掉（它们没有标 `#[must_use]`，所以不会有任何提醒）。题目第 4 条要求的“全部用完以后才能结束”，这份基础答案是做不到的；要做到，得靠进阶版，也就是下面第 3 条要点说的常量泛型写法。

**关键要点：**
- `TestToken` 没有 `Clone`，也没有 `Copy`——通过 `run_test(token)` 用掉它，它就被移走了，所以同一个测试再跑一遍是编译错误。
- `report()` 只存在于 `DiagSession<Complete>` 上——测试进行到一半时调用它，根本不可能。
- **进阶**版本会用常量泛型写成 `DiagSession<Running, N>`：`run_test` 返回 `DiagSession<Running, {N-1}>`，而 `finish` 只在 `DiagSession<Running, 0>` 上才有——这样就保证了**全部**令牌都在结束之前被用掉。

</details>

## 关键要点

1. **拿真实的协议来练手**——NVMe、固件更新、传感器处理流水线、PCIe，都是这些模式在现实世界里的用武之地。
2. **每道练习都对应一章核心内容**——动手之前，先照着“另请参阅”把那个模式复习一遍。
3. **参考答案是折叠起来的**——每道题先自己试一试，再展开看答案。
4. **练习 5 把好几种模式合起来用**——多协议健康检查同时用上了类型化的命令、量纲类型和经过校验的边界。
5. **会话类型（练习 6）是最前沿的**——它们能强制保证跨通道的消息顺序，把类型状态扩展到了分布式系统。

> **📖 名词解释**
> - **另请参阅（cross-references）**：这一章开头“另请参阅”框里列的章节链接，写着每道题该回头看哪一章。
> - **类型化的命令、量纲类型（dimensional types）、经过校验的边界**：分别对应第 2 章、第 6 章、第 7 章的模式。量纲类型也就是“带单位的类型”。
> - **消息（message）**：程序的不同部分之间，或者不同的机器之间，互相传递的一小段信息。
> - **通道（channel）**：快递传送带：一头送，一头收。
> - **分布式系统（distributed system）**：一个程序拆在多台机器上，各管一部分，彼此靠网络传消息，合起来完成一件事。

---
