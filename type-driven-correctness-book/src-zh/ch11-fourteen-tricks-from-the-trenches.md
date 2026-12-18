# 来自一线的十四个技巧 🟡

> **你将学到什么：** 十四个比较小的“构造即正确”技巧——从消灭哨兵值、封闭 trait，到会话类型、`Pin`、RAII 和 `#[must_use]`。每一个都能消灭一整类特定的 bug，而花的力气几乎为零。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（封闭 trait 是在第 2 章的基础上往下讲的）、[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（类型状态 builder 是在第 5 章的基础上往下讲的）、[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（`FromStr` 是在第 7 章的基础上往下讲的）

> **📖 名词解释**（看不懂没关系，这一章后面都会细讲）
> - **构造即正确（correct-by-construction）**：第 1 章讲过的思路——把规矩直接做进类型里，错的东西从一开始就造不出来，不用等事后再检查。
> - **哨兵值（sentinel）**：拿一个特殊的数来表示“没有”或“无效”，比如用 255 表示“传感器不存在”。
> - **封闭 trait（sealed trait）**：一张不许外人照着做的能力清单（trait）。外人能用它，但只有定义它的那个包（crate）里的类型才能实现它。
> - **会话类型（session type）**：用类型来规定通信双方“说话的顺序”——先发什么、再收什么。顺序不对，就编译不过。
> - **`Pin`**：把东西钉在原地，不许它搬家。
> - **RAII**：全称 Resource Acquisition Is Initialization（资源获取即初始化）。可以理解成“谁拿到，谁保管”：一件东西（比如打开的文件）交给一个变量保管，变量不在了，东西就自动归还。
> - **`#[must_use]`**：贴在类型或函数上的一张标注，意思是“它给出的值必须被用掉；要是没人用，编译器就发警告”。

## 来自一线的十四个技巧

第 2 章到第 9 章的八个核心模式，讲的是“构造即正确”的几门主要技术。这一章收集的是十四个**比较小、但很值钱的技巧**。它们在正式项目的 Rust 代码里反复出现——每一个都能消灭一类特定的 bug，而且不用花力气，或者几乎不用花力气。

### 技巧 1 —— 在边界处把哨兵值换成 `Option`

硬件协议里到处都是哨兵值：IPMI 用 `0xFF` 表示“传感器不存在”，PCI 用 `0xFFFF` 表示“没有设备”，SMBIOS 用 `0x00` 表示“未知”。要是你把这些哨兵值当成普通整数，一路带进程序里，那么每一处用到它的代码都得记着先检查这个“魔法数字”。只要有一处比较忘了检查，你就会得到一个凭空冒出来的 255 °C 读数，或者一次不该发生的厂商编号匹配。

> **📖 名词解释**
> - **IPMI、PCI、SMBIOS**：三种和硬件打交道的标准。IPMI 是远程管理服务器的接口（第 2 章讲过）；PCI 是把设备连到电脑上的一种总线标准，PCIe 的前辈；SMBIOS 是主板固件留下的一张硬件清单表。
> - **`0xFF`、`0xFFFF`、`0x00`**：`0x` 开头的是十六进制写法。`0xFF` 等于 255，`0xFFFF` 等于 65535，`0x00` 就是 0。所以“255 °C 读数”，其实就是 `0xFF` 被当成了温度。
> - **`u8`、`u16`**：两种整数类型。`u8` 占一个字节，能装 0 到 255；`u16` 占两个字节，能装 0 到 65535。
> - **厂商编号（vendor ID）**：设备自己报出来的一个编号，说明它是哪一家厂商做的，电脑靠它来认设备。
> - **边界（boundary）**：程序和外界打交道的门口。**解析边界**是外面的数据进来的那扇门，**序列化边界**是把数据打包送出去的那扇门。
> - **解析（parse）**：把进来的原始数据按规矩检查一遍，转成程序里能用的值。**序列化（serialize）**：把东西打包成文字或字节，方便保存和运输。
> - **`Option`**：盒子里可能有、也可能没有。`Some(值)` 是有，`None` 是没有。

先打个比方。

> **💡 生活比喻**
> 一家医院的老体温计量不到体温时，只会报出 999。要是写着 999 的纸条原样传遍全院，每个经手的护士都得记着“999 不是体温”。只要有一个护士忘了，病历上就会多出一位体温 999 度的病人。稳妥的做法是：纸条一进门，前台就把 999 改写成“未测量”，登进院内统一用的表格。全院只认“未测量”这三个字，谁也没法把它当成体温。只有要给外面的老设备发报告时，才把“未测量”改回 999。
>
> 对应到程序里：写着 999 的纸条是硬件协议里的哨兵值；前台进门时的改写，是在解析边界把哨兵值换成 `Option`（`None` 就是“未测量”）；往外发报告时改回 999，是在序列化边界换回哨兵值；忘了“999 不是体温”的护士，就是那处忘了检查的比较。

**规矩：** 在最开始的解析边界，就把哨兵值换成 `Option`；只有到了序列化边界，才把它*换回*哨兵值。

#### 别这样做（出自 `pcie_tree/src/lspci.rs`）

```rust,ignore
// 哨兵值被一路带在程序内部——每一处比较都必须记得先查它
let mut current_vendor_id: u16 = 0xFFFF;
let mut current_device_id: u16 = 0xFFFF;

// ……到了后面，解析悄悄失败了……
current_vendor_id = u16::from_str_radix(hex, 16)
    .unwrap_or(0xFFFF);  // 哨兵值把错误藏了起来
```

代码里的 `u16::from_str_radix(hex, 16)` 是把一段十六进制文字转成 `u16`；`.unwrap_or(0xFFFF)` 是说“转不成，就用 `0xFFFF`”。

每一个收到 `current_vendor_id` 的函数，都得知道 `0xFFFF` 是个特殊值。要是有人写下 `if vendor_id == target_id`，却没有先检查 `0xFFFF`，那么一旦要找的目标编号碰巧也是从坏输入里解析出来、也得到了 `0xFFFF`，一个根本不存在的设备就会悄悄地“匹配成功”。

#### 正确的做法（出自 `nic_sel/src/events.rs`）

```rust,ignore
pub struct ThermalEvent {
    pub record_id: u16,
    pub temperature: Option<u8>,  // 传感器报 0xFF 时就是 None
}

impl ThermalEvent {
    pub fn from_raw(record_id: u16, raw_temp: u8) -> Self {
        ThermalEvent {
            record_id,
            temperature: if raw_temp != 0xFF {
                Some(raw_temp)
            } else {
                None
            },
        }
    }
}
```

现在每一处用到它的代码都*必须*处理 `None` 这种情况——编译器逼着它这么做：

```rust,ignore
// 安全——编译器保证我们处理了“没有温度读数”的情况
fn is_overtemp(temp: Option<u8>, threshold: u8) -> bool {
    temp.map_or(false, |t| t > threshold)
}

// 忘了处理 None？那是编译错误：
// fn bad_check(temp: Option<u8>, threshold: u8) -> bool {
//     temp > threshold  // 错误：不能拿 Option<u8> 和 u8 比较
// }
```

`map_or(false, |t| t > threshold)` 的意思是：盒子里有温度，就拿它和阈值比；盒子是空的（`None`），直接回答 `false`。**阈值**（threshold）就是一条用来比较的界线。

#### 在真实项目里的效果

`inventory/src/events.rs` 里，GPU 温度告警用的是同一个模式：
```rust,ignore
temperature: if data[1] != 0xFF {
    Some(data[1] as i8)
} else {
    None
},
```

给 `pcie_tree/src/lspci.rs` 做这项重构（refactor，改代码的写法，但不改它该做的事）并不难：把 `current_vendor_id: u16` 改成 `current_vendor_id: Option<u16>`，把 `0xFFFF` 换成 `None`，然后让编译器把每一处需要修改的地方都找出来。

| 改之前 | 改之后 |
|--------|-------|
| `let mut vendor_id: u16 = 0xFFFF` | `let mut vendor_id: Option<u16> = None` |
| `.unwrap_or(0xFFFF)` | `.ok()`（它本来就返回 `Option`） |
| `if vendor_id != 0xFFFF { ... }` | `if let Some(vid) = vendor_id { ... }` |
| 序列化时：直接用 `vendor_id` | `vendor_id.unwrap_or(0xFFFF)` |

> **📖 名词解释**
> - **`.unwrap_or(默认值)`**：成功（或有值）就取出那个值，失败（或没有）就用你给的默认值。表里最后一行的 `vendor_id.unwrap_or(0xFFFF)`，就是在序列化时把 `None` 换回哨兵值。
> - **`.ok()`**：把 `Result` 换成 `Option`：成功变成 `Some`，失败变成 `None`，错误信息不要了，只剩下“有”或“没有”。
> - **`if let Some(vid) = vendor_id`**：先看盒子里有没有东西。有，就把它取出来、叫它 `vid`，再执行花括号里的代码；没有，就跳过。

***

### 技巧 2 —— 封闭 trait

第 2 章介绍过 `IpmiCmd`，它用一个关联类型把每条命令和它的响应绑在了一起。可是这里有个漏洞：要是*任何*代码都能实现 `IpmiCmd`，就有人可以写一个 `MaliciousCmd`，让它的 `parse_response` 返回错误的类型，或者干脆 panic（程序跑到一半直接停下来报错）。整个系统的类型安全，都建立在“每一个实现都是正确的”这个前提上。

先打个比方。

> **💡 生活比喻**
> 一家连锁店对外贴出告示：“想开分店，照这张单子办就行。”单子上列着分店要做的事，看起来谁都能照着做。可单子最后还有一条：分店负责人必须持有“总部培训证”，而这张证只在总部内部发，外人不发给。于是，谁都可以来店里买东西，但只有总部自己培训过的人能开分店。
>
> 对应到程序里：这张单子是公开的 trait `IpmiCmd`；“必须有总部培训证”这一条，是它要求的父 trait `Sealed`；“证只在内部发”，是因为 `Sealed` 放在一个不对外公开的模块里；来店里买东西，是外部代码调用 `execute()`；开分店，是实现这个 trait。

**封闭 trait** 就是用来堵住这个漏洞的。思路很简单：让这个 trait 要求一个*私有的*父 trait（supertrait），而这个父 trait 只有你自己的 crate 能实现。

```rust,ignore
// — 私有模块：不从这个 crate 对外导出 —
mod private {
    pub trait Sealed {}
}

// — 公开的 trait：要求先实现 Sealed，而外人没法实现它 —
pub trait IpmiCmd: private::Sealed {
    type Response;
    fn net_fn(&self) -> u8;
    fn cmd_byte(&self) -> u8;
    fn payload(&self) -> Vec<u8>;
    fn parse_response(&self, raw: &[u8]) -> io::Result<Self::Response>;
}
```

在你自己的 crate 里，为每一个经过批准的命令类型实现 `Sealed`：

```rust,ignore
pub struct ReadTemp { pub sensor_id: u8 }
impl private::Sealed for ReadTemp {}

impl IpmiCmd for ReadTemp {
    type Response = Celsius;
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.sensor_id] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Celsius> {
        if raw.is_empty() { return Err(io::Error::new(io::ErrorKind::InvalidData, "empty")); }
        Ok(Celsius(raw[0] as f64))
    }
}
```

外部代码看得见 `IpmiCmd`，也能调用 `execute()`，却没法实现它：

```rust,ignore
// 在另一个 crate 里：
struct EvilCmd;
// impl private::Sealed for EvilCmd {}  // 错误：模块 `private` 是私有的
// impl IpmiCmd for EvilCmd { ... }     // 错误：`Sealed` 这个要求没有满足
```

> **📖 名词解释**
> - **父 trait（supertrait）**：trait 的“前置要求”。写 `pub trait IpmiCmd: private::Sealed`，意思是“想实现 `IpmiCmd`，得先实现 `Sealed`”，就像领驾照之前必须先通过体检。
> - **模块（module）和私有（private）**：模块是代码的一个个“房间”。这里 `mod private { ... }` 没有标 `pub`，是个私有模块：这个 crate 之外的代码进不去，也就用不了里面的 `Sealed`。
> - **导出（export）**：把一个 crate 里的东西公开出去，让别的 crate 能用。没导出的，外人碰不到。
> - **不变量（invariant）**：一条“任何时候都必须成立”的规矩。
> - **能力标记（capability marker）**：只是用来给类型“盖章”、说明它有某种资格的 trait，不对实现的方式做任何规定。`HasIpmi` 就属于这一类。
> - **DER 记录**：这本书里的诊断程序要交出去的一种记录。它的各项内容，在技巧 4 的代码里看得到：标记（marker）、故障代码（fault_code）、助记符（mnemonic）等。

#### 什么时候该封闭

| 该封闭的情况…… | 不该封闭的情况…… |
|-----------|-----------------|
| 安全性取决于实现是否正确（`IpmiCmd`、`DiagModule`） | 应该让用户来扩展系统（自定义的报告格式化器） |
| 关联类型必须满足不变量 | 这个 trait 只是一个简单的能力标记（`HasIpmi`） |
| 这个 trait 该有哪些实现，由你说了算 | 支持第三方插件是设计目标之一 |

#### 真实项目里的候选

- `IpmiCmd`：解析写错了，可能把带类型的响应弄坏
- `DiagModule`：框架假定 `run()` 返回的一定是合法的 DER 记录
- `SelEventFilter`：过滤器写坏了，可能把关键的 SEL 事件吞掉

> **📖 名词解释**
> - **插件（plugin）**：别人写好、可以插进你的系统里用的一小块程序。**第三方**指的是你和你的团队之外的人。
> - **SEL**：系统事件日志（System Event Log），服务器记硬件事件（比如“内存出了一次错”）的流水账。SEL 事件就是记在这本流水账里的一条条事件。

***

### 技巧 3 —— 用 `#[non_exhaustive]` 应对还会变的枚举

`inventory/src/types.rs` 里的 `SkuVariant`，现在有五个变体：

```rust,ignore
pub enum SkuVariant {
    S1001, S2001, S2002, S2003, S3001,
}
```

等下一代产品上市、你添上 `S4001` 的时候，任何对着 `SkuVariant` 做 `match`、却没有写通配分支的外部代码，都会**悄无声息地编译失败**——而这正是我们想要的效果。可是内部的代码呢？没有 `#[non_exhaustive]` 的话，你在*同一个 crate* 里写的 `match` 不带通配分支也能编译通过；等添上新变体，你自己的构建就坏了。

给枚举标上 `#[non_exhaustive]`，就能强制**外部 crate**里对着它做 `match` 的代码写上通配分支。而在定义它的那个 crate 内部，`#[non_exhaustive]` 不起作用——你照样可以写穷尽的 `match`。

**为什么有用：** 当你从一个库 crate（或者工作区里一个大家共用的子 crate）发布 `SkuVariant` 时，下游代码就被迫处理“将来才会出现的、还不认识的变体”。等下一代你添上 `S4001`，下游代码本来就能编译——它们早就写好了通配分支。

先打个比方。

> **💡 生活比喻**
> 教务处发了一张社团名单（篮球社、合唱团……），上面盖着一个章：“以后还会加新社团”。各个班拿到的是复印件，排值班表时就必须多留一格“其他社团”，免得新社团来了没人管。教务处自己手里是原稿，不受这个章约束：它可以照着名单一个一个安排。而且名单上一添新社团，它自己那张一一对应的安排表马上就得跟着改——这正是它想要的提醒。
>
> 对应到程序里：名单是枚举 `SkuVariant`；那个章是 `#[non_exhaustive]`；各班的复印件，是别的 crate 眼里的这个枚举，它们必须留一格“其他”，也就是 `match` 里的通配分支；教务处的原稿，是定义这个枚举的 crate，在那里可以不写通配分支，而且一添新变体，编译器马上会在它的 `match` 那里报错。

> **📖 名词解释**
> - **`#[non_exhaustive]`（不穷尽）**：标在枚举上，意思是“以后还会添新的变体”。这样一来，在这个包（crate）之外，别人对它写 `match` 时必须留一条“其余情况”的兜底分支。
> - **分支（arm）和通配分支（wildcard arm）**：`match` 里的每一条叫一个分支。用 `_ =>` 写的那条叫通配分支，意思是“剩下所有情况都走这里”。
> - **穷尽的 `match`（exhaustive match）**：把枚举的每一种变体都单独写出一条分支，一条不漏。Rust 的 `match` 必须是穷尽的，否则编译不过。
> - **构建（build）**：把代码编译成程序的那一步。
> - **工作区（workspace）**：一个大项目里装着好几个包（crate），它们放在同一块地方一起管理。
> - **二进制 crate（binary crate）**：能直接运行的那个程序；和它相对的是库 crate，是给别人当工具包用的。
> - **SKU**：全称 Stock Keeping Unit，可以理解成“产品型号”。`S1001`、`S4001` 这些就是型号编号。

```rust,ignore
// 在 gpu_sel 这个 crate 里（它就是定义该枚举的 crate）：
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkuVariant {
    S1001,
    S2001,
    S2002,
    S2003,
    S3001,
    // 下一代 SKU 出厂时，就在这里添上它。
    // 外部的使用方早就写好了通配分支——对他们来说一点也不会坏。
}

// 在 gpu_sel 自己内部——允许写穷尽的 match（不需要通配分支）：
fn diag_path_internal(sku: SkuVariant) -> &'static str {
    match sku {
        SkuVariant::S1001 => "legacy_gen1",
        SkuVariant::S2001 => "gen2_accel_diag",
        SkuVariant::S2002 => "gen2_alt_diag",
        SkuVariant::S2003 => "gen2_alt_hf_diag",
        SkuVariant::S3001 => "gen3_accel_diag",
        // 在定义它的 crate 内部，不需要通配分支。
        // 在这里添上 S4001，会让这个 match 编译报错，
        // 而这正是你想要的——它逼着你更新这里。
    }
}
```

```rust,ignore
// 在二进制 crate 里（一个依赖 inventory 的下游 crate）：
fn diag_path_external(sku: inventory::SkuVariant) -> &'static str {
    match sku {
        inventory::SkuVariant::S1001 => "legacy_gen1",
        inventory::SkuVariant::S2001 => "gen2_accel_diag",
        inventory::SkuVariant::S2002 => "gen2_alt_diag",
        inventory::SkuVariant::S2003 => "gen2_alt_hf_diag",
        inventory::SkuVariant::S3001 => "gen3_accel_diag",
        _ => "generic_diag",  // 对外部 crate 来说，#[non_exhaustive] 要求必须写这一行
    }
}
```

> **工作区小贴士：** 要是你所有的代码都在同一个 crate 里，`#[non_exhaustive]` 帮不上忙——它只管 crate 和 crate 之间的边界。在这个项目的大工作区里，把会变化的枚举放进一个大家共用的 crate（`core_lib` 或 `inventory`），这个属性就能保护工作区里其他 crate 的使用方。

#### 候选

| 枚举 | 模块 | 原因 |
|------|--------|-----|
| `SkuVariant` | `inventory`、`net_inventory` | 每一代都有新的 SKU |
| `SensorType` | `protocol_lib` | IPMI 规范把 0xC0–0xFF 留给了 OEM |
| `CompletionCode` | `protocol_lib` | 自己做 BMC 的厂商会添新的码 |
| `Component` | `event_handler` | 硬件会出现新的类别（最近刚加了 NewSoC） |

> **📖 名词解释**
> - **OEM（Original Equipment Manufacturer，原始设备制造商）**：这里指服务器厂商。**规范**（spec）指的是 IPMI 的官方标准文档。
> - **完成码（completion code）**：IPMI 每条回应里带着的一个字节，说明这条命令办得怎么样、成没成功。
> - **SoC（片上系统）**：把 CPU 和其他好几个部件做进同一块芯片里的东西。NewSoC 是最近新添的一种硬件类别。

***

### 技巧 4 —— 类型状态 builder

第 5 章讲过怎样把类型状态用在*协议*上（会话的生命周期、链路训练）。同样的思路也能用在 *builder* 上——让 builder 这种结构体的 `build()` / `finish()`，只有在所有必填字段都填好以后才能调用。

> **📖 名词解释**
> - **builder（建造者）**：一种“先填表、后交表”的写法。先造一个半成品，再一项一项地设置，最后一步才造出真正要用的东西。
> - **字段（field）**：结构体里的一项数据。**必填字段**是必须设置的，**可选字段**是可以不填的。
> - **流式（fluent）**：把方法一个接一个串起来调用的写法，像 `new(...)` 后面接 `.mnemonic(...)`，再接 `.finish()`。
> - **类型状态（type-state）**：第 5 章讲过——把“现在处在哪一步”写进类型里，于是不该做的操作连写都写不出来。
> - **DER 记录**：技巧 2 的名词解释里说过，是诊断程序要交出去的一种记录。

先打个比方。

> **💡 生活比喻**
> 这像一张必须填完整才能办的手续：办事窗口只收填完整的表。最稳妥的办法，不是让办事员一张张翻着检查，而是在表本身上下功夫——必填项没填完时，这张表上压根没有“提交”按钮；每填完一项，表就换成另一种样式；两项都填完，才出现带“提交”按钮的那一种表。
>
> 对应到程序里：这张表是 `DerBuilder`；必填项是 `mnemonic` 和 `fault_class`；“还没填”和“已填”，分别用类型 `Missing` 和 `Set` 表示，记在表的类型上；“提交”按钮是 `finish()`，它只写在 `DerBuilder<Set<String>, Set<String>>` 上。所以必填项没填完，`finish()` 这个方法根本不存在。

#### 流式 builder 的问题

`diag_framework/src/der.rs` 里的 `DerBuilder`，现在长这样（已简化）：

```rust,ignore
// 现在的流式 builder——finish() 随时都能调用
pub struct DerBuilder {
    der: Der,
}

impl DerBuilder {
    pub fn new(marker: &str, fault_code: u32) -> Self { ... }
    pub fn mnemonic(mut self, m: &str) -> Self { ... }
    pub fn fault_class(mut self, fc: &str) -> Self { ... }
    pub fn finish(self) -> Der { self.der }  // ← 随时都能调用！
}
```

这样写编译不会报错，可是会造出一条残缺的 DER 记录：

```rust,ignore
let bad = DerBuilder::new("CSI_ERR", 62691)
    .finish();  // 糟了——没有 mnemonic，也没有 fault_class
```

#### 类型状态 builder：两个字段都填好，才有 `finish()`

```rust,ignore
pub struct Missing;
pub struct Set<T>(T);

pub struct DerBuilder<Mnemonic, FaultClass> {
    marker: String,
    fault_code: u32,
    mnemonic: Mnemonic,
    fault_class: FaultClass,
    description: Option<String>,
}

// 构造函数：一开始，两个必填字段都是 Missing（还没填）
impl DerBuilder<Missing, Missing> {
    pub fn new(marker: &str, fault_code: u32) -> Self {
        DerBuilder {
            marker: marker.to_string(),
            fault_code,
            mnemonic: Missing,
            fault_class: Missing,
            description: None,
        }
    }
}

// 设置 mnemonic（不管 fault_class 处在什么状态都能用）
impl<FC> DerBuilder<Missing, FC> {
    pub fn mnemonic(self, m: &str) -> DerBuilder<Set<String>, FC> {
        DerBuilder {
            marker: self.marker, fault_code: self.fault_code,
            mnemonic: Set(m.to_string()),
            fault_class: self.fault_class,
            description: self.description,
        }
    }
}

// 设置 fault_class（不管 mnemonic 处在什么状态都能用）
impl<MN> DerBuilder<MN, Missing> {
    pub fn fault_class(self, fc: &str) -> DerBuilder<MN, Set<String>> {
        DerBuilder {
            marker: self.marker, fault_code: self.fault_code,
            mnemonic: self.mnemonic,
            fault_class: Set(fc.to_string()),
            description: self.description,
        }
    }
}

// 可选字段——在任何状态下都能用
impl<MN, FC> DerBuilder<MN, FC> {
    pub fn description(mut self, desc: &str) -> Self {
        self.description = Some(desc.to_string());
        self
    }
}

/// 完整造好的 DER 记录。
pub struct Der {
    pub marker: String,
    pub fault_code: u32,
    pub mnemonic: String,
    pub fault_class: String,
    pub description: Option<String>,
}

// 只有两个必填字段都是 Set 时，才有 finish()
impl DerBuilder<Set<String>, Set<String>> {
    pub fn finish(self) -> Der {
        Der {
            marker: self.marker,
            fault_code: self.fault_code,
            mnemonic: self.mnemonic.0,
            fault_class: self.fault_class.0,
            description: self.description,
        }
    }
}
```

现在，那个有问题的调用变成了编译错误：

```rust,ignore
// ✅ 能编译——两个必填字段都设置了（顺序随便）
let der = DerBuilder::new("CSI_ERR", 62691)
    .fault_class("GPU Module")   // 先后顺序无所谓
    .mnemonic("ACCEL_CARD_ER691")
    .description("Thermal throttle")
    .finish();

// ❌ 编译错误——DerBuilder<Set<String>, Missing> 上没有 finish() 这个方法
let bad = DerBuilder::new("CSI_ERR", 62691)
    .mnemonic("ACCEL_CARD_ER691")
    .finish();  // 错误：找不到 `finish` 这个方法
```

> **📖 名词解释**
> - **`Missing` 和 `Set<T>`**：两种用来“记录填没填”的类型。`Missing` 什么数据都不装；`Set<T>` 是只装一样东西的结构体，里面那样东西叫 `.0`，所以代码里有 `self.mnemonic.0`。它们不是为了在运行时干活，而是为了让编译器分辨“这一项填了没有”。
> - **泛型参数 `Mnemonic`、`FaultClass`**：`DerBuilder<Mnemonic, FaultClass>` 是一张带两个空格的模板，两个空格里各填一个类型（`Missing` 或 `Set<String>`）。填法不同，就是不同的类型：只有两个空格都是 `Set<String>` 的那一种，才有 `finish()`。

#### 什么时候该用类型状态 builder

| 该用的情况…… | 不用麻烦的情况…… |
|-----------|-------------------|
| 漏填一个字段会造成悄无声息的 bug（DER 缺了 mnemonic） | 所有字段都有合理的默认值 |
| 这个 builder 是公开 API 的一部分 | 这个 builder 只是测试用的脚手架 |
| 必填字段超过 2–3 个 | 只有一个必填字段（直接在 `new()` 里接收它就行） |

> **📖 名词解释**
> - **默认值（default）**：你不填的时候，程序自己替你填上的值。
> - **公开 API**：API 是别人使用你的代码时的入口（有哪些类型、哪些方法可以调用）。公开的，就是对外开放的那部分。
> - **脚手架（scaffolding）**：盖房子时临时支起来的架子。这里指只在测试里临时用一用的辅助代码。

***

### 技巧 5 —— 把 `FromStr` 当作校验边界

先打个比方。

> **💡 生活比喻**
> 第 7 章把“在边界上解析”比作游乐园的大门：票只在门口查一次，查过了就发手环，园里的项目只认手环。现在设想游客会从不同的门进来：坐大巴的走北门，坐地铁的走东门。两个门面对的客人不一样，做的却是同一件事——查票、发手环，而且只在这里查。
>
> 对应到程序里：游乐园是你的程序；北门是第 7 章的 `TryFrom<&[u8]>`，它查的是**二进制数据**，也就是一串字节；东门是这一条技巧要讲的 `FromStr`，它查的是**字符串**，也就是一段文字；手环是下面代码里的 `DiagLevel`，一种“查过票才拿得到”的值。

第 7 章讲过怎样用 `TryFrom<&[u8]>` 处理二进制数据（FRU 记录、SEL 记录）。换成**字符串**输入——配置文件、命令行参数、JSON 字段——对应的边界就是 `FromStr`。

> **📖 名词解释**
> - **`FromStr`**：标准库里的一份能力清单（trait），意思是“我会把一段文字变成自己这种类型的值，而且可能变不成”。它规定了一个方法 `from_str`：文字看懂了，交回 `Ok`，里面装着新值；看不懂，交回 `Err`，里面装着出错原因。`TryFrom<&[u8]>` 管的是一串字节，`FromStr` 管的是一段文字。
> - **`.parse()` 和 `str::parse()`**：`parse` 就是“解析”。对一段文字用 `.parse()`，Rust 会去找目标类型的 `FromStr` 实现，替你调用 `from_str`。所以给一个类型实现了 `FromStr`，就可以直接对文字用 `.parse()`。
> - **配置文件、命令行参数、JSON 字段**：配置文件（config file）是程序启动时读的“设置单”；命令行参数是用户敲命令时跟在后面的那几个词（CLI 就是命令行界面，command-line interface）；JSON 字段是 JSON 格式的数据里的一项。

#### 问题出在哪

```rust,ignore
// C++ 写法 / 没有校验的 Rust 写法：一声不响地落到一个默认值上
fn route_diag(level: &str) -> DiagMode {
    if level == "quick" { ... }
    else if level == "standard" { ... }
    else { QuickMode }  // 配置里打错字了？  ¯\_(ツ)_/¯
}
```

配置文件里要是写了 `"diag_level": "extendedd"`（打错了字），程序会一声不响地用上 `QuickMode`。道理在代码里：这段文字既不是 `"quick"`，也不是 `"standard"`，两个条件都对不上，就掉进了最后的 `else`。

> **📖 名词解释**
> - **`route_diag`、`DiagMode`**：示例里的函数和类型。`DiagMode` 是“诊断模式”；`route_diag` 按照 `level`（档位）这段文字，决定用哪一种诊断模式。
> - **`&str`**：借来用的一段文字，不拿走。
> - **`{ ... }`**：函数的正文先用省略号代替，意思是“这里还有代码，先不细看”。
> - **默认值（default）**：别的条件都对不上时，兜底用的那个值。这里 `else` 后面的 `QuickMode` 就是它。

#### 正确的写法（出自 `config_loader/src/diag.rs`）

```rust,ignore
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagLevel {
    Quick,
    Standard,
    Extended,
    Stress,
}

impl FromStr for DiagLevel {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "quick"    | "1" => Ok(DiagLevel::Quick),
            "standard" | "2" => Ok(DiagLevel::Standard),
            "extended" | "3" => Ok(DiagLevel::Extended),
            "stress"   | "4" => Ok(DiagLevel::Stress),
            other => Err(format!("unknown diag level: '{other}'")),
        }
    }
}
```

这段代码就是字符串的“东门”。`DiagLevel` 是一个“多选一”的盒子，只有 `Quick`、`Standard`、`Extended`、`Stress` 四种情况。`from_str` 负责把一段文字变成其中一种：`"quick"`、`"standard"`、`"extended"`、`"stress"` 这四个词各认一个档位，数字 `"1"` 到 `"4"` 也一样；别的写法一律交回 `Err`，并用一段文字说明是哪个词不认识。

现在，打错字会立刻被发现：

```rust,ignore
let level: DiagLevel = "extendedd".parse()?;
// Err("unknown diag level: 'extendedd'") —— 意思是“不认识的诊断级别：'extendedd'”
```

`"extendedd".parse()` 没法把这段文字变成 `DiagLevel`，所以 `.parse()` 给出的是 `Err`；行尾的 `?` 再把这个错误原样交给上一层。

> **📖 名词解释**
> - **`DiagLevel` 的四个档位**：`Quick`（快速）、`Standard`（标准）、`Extended`（扩展）、`Stress`（压力）。每个档位除了名字，还认一个数字：`"1"`、`"2"`、`"3"`、`"4"`。
> - **`s.to_lowercase().as_str()`**：先把文字全部变成小写，再交回去比较。所以写成 `"Quick"`、`"QUICK"` 也都认。
> - **`match` 和分支（match arm）**：`match` 是“分情况选择”的写法：看一个值是多少，就跳到对应的那一支去执行。每一支叫一个分支。代码里 `"quick" | "1" => Ok(DiagLevel::Quick)` 是一个分支：文字是 `"quick"` 或者 `"1"`（中间的竖线表示“或者”），就交回 `Quick`。
> - **`other => Err(...)`**：兜底分支。前面的都对不上，就走这里，`other` 里装着那个对不上的词。`format!` 把它拼进一段文字，当作出错原因。

#### 三个好处

1. **快速失败（fail-fast）：** 坏的输入在解析这道边界上就被拦住，而不是钻到诊断逻辑三层深的地方才出事。
2. **别名写得明明白白：** `"MEM"`、`"DIMM"`、`"MEMORY"` 都对应到 `Component::Memory`——是哪些写法对应哪个值，`match` 的各个分支本身就是说明。
3. **`.parse()` 用起来顺手：** 因为 `FromStr` 和 `str::parse()` 是连在一起的，你可以写出干净的一行代码：`let level: DiagLevel = config["level"].parse()?;`

> **📖 名词解释**
> - **快速失败（fail-fast）**：一发现输入有问题就立刻报错，不让错误悄悄往程序深处传。
> - **别名（alias）**：同一个值的另一种写法、另一个名字。拿内存这一项来说，写 `"MEM"`、`"DIMM"`、`"MEMORY"` 都算。
> - **顺手（ergonomic）**：用起来省事，不用绕弯子。
> - **`config["level"]`**：从配置 `config` 里取出名字叫 `"level"` 的那一项。

#### 真实代码库里的用法

这个项目里已经有 8 个 `FromStr` 的实现：

| 类型 | 所在模块 | 值得一提的别名 |
|------|--------|----------------|
| `DiagLevel` | `config_loader` | `"1"` = Quick（快速），`"4"` = Stress（压力） |
| `Component` | `event_handler` | `"MEM"` / `"DIMM"` = Memory（内存），`"SSD"` / `"NVME"` = Disk（硬盘） |
| `SkuVariant` | `net_inventory` | `"Accel-X1"` = S2001，`"Accel-M1"` = S2002，`"Accel-Z1"` = S3001 |
| `SkuVariant` | `inventory` | 同样的别名（另一个模块，同样的写法） |
| `FaultStatus` | `config_loader` | 故障生命周期的各个状态 |
| `DiagAction` | `config_loader` | 补救动作的种类 |
| `ActionType` | `config_loader` | 动作的分类 |
| `DiagMode` | `cluster_diag` | 多节点测试模式 |

> **📖 名词解释**
> - **模块（module）**：一个项目的代码按主题分开放，每一份是一个模块。表里第二列写的是：这个类型住在哪里。
> - **表里的几个类型**：`Component` 是“部件”（内存、硬盘这类）；`SkuVariant` 是产品型号（SKU）的变体；`FaultStatus` 是“故障状态”；`DiagAction` 是“诊断动作”；`ActionType` 是“动作类型”；`DiagMode` 是“诊断模式”。
> - **生命周期（lifecycle）**：一件事从开始到结束的整个过程。
> - **多节点（multi-node）**：同时涉及好几台机器（节点）。`cluster_diag` 就是“集群诊断”。

和 `TryFrom` 对比一下：

| | `TryFrom<&[u8]>` | `FromStr` |
|---|---|---|
| 输入 | 原始字节（二进制协议） | 字符串（配置、命令行、JSON） |
| 典型来源 | IPMI、PCIe 配置空间、FRU | JSON 字段、环境变量、用户输入 |
| 讲的章节 | 第 7 章 | 第 11 章 |
| 两者都用 | `Result`——强迫调用者处理不合法的输入 |

> **📖 名词解释**
> - **原始字节（raw bytes）**：直接从设备或线路上收到的一串字节，还没按格式读懂。
> - **PCIe 配置空间（config space）**：PCIe 设备自带的一小块“登记栏”。电脑从这里读设备的信息，也往这里写设置。
> - **环境变量（environment variable）**：操作系统替程序备着的一块“告示板”，程序启动时可以去读上面的设置。

***

### 技巧 6 —— 用常量泛型在编译期校验大小

先打个比方。

> **💡 生活比喻**
> 工厂用同一张图纸生产收纳箱。图纸上“箱子多大”是一个空格：填 256 的，是一种箱子；填 4096 的，是另一种箱子。两种箱子的标签不一样，算两种不同的产品。货架也认标签：只收“4096 号箱子”的货架，你搬一个 256 号的过去，管理员一看标签就拦下来。
>
> 对应到程序里：图纸是 `RegisterBank<const N: usize>`，一个带常量泛型的类型；填进空格的数是 `N`；填好的两种箱子是 `RegisterBank<256>` 和 `RegisterBank<4096>`，它们是两种不同的类型；货架是函数的参数（比如 `&PcieExtConfigSpace`）；看到标签不对就拦人的管理员，是编译器。

硬件缓冲区、寄存器组或者协议帧的大小，常常是固定不变的。这时候，常量泛型（const generics）可以让编译器来把关：

> **📖 名词解释**
> - **常量泛型（const generics）**：泛型是带“空格”的代码模板。普通泛型的空格里填的是类型；常量泛型的空格里填的是一个确定的数。写法是 `const N: usize`：`N` 是空格的名字，`usize` 是一种不带负号的整数类型，常用来表示长度和大小。
> - **寄存器（register）和寄存器组（register bank）**：寄存器是硬件上存数的小格子；寄存器组是一排这样的格子。
> - **编译期和运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查代码），和真正开火炒菜（运行时：程序正在跑）。
> - **`[u8; N]`**：一个数组，固定装着 N 个字节。`N` 是多少，它就有多长。
> - **偏移量（offset）**：从开头数起，隔了几个字节。
> - **类型别名（type alias）**：给一个已有的类型另起一个名字。写了 `type PciConfigSpace = RegisterBank<256>;` 之后，`PciConfigSpace` 和 `RegisterBank<256>` 是同一种类型，只是名字不同。
> - **`^^^^^^^^^^`**：注释里的一排小箭头，指着上一行代码里出错的位置。

```rust,ignore
/// 一个大小固定的寄存器组。大小是类型的一部分。
/// `RegisterBank<256>` 和 `RegisterBank<4096>` 是两种不同的类型。
pub struct RegisterBank<const N: usize> {
    data: [u8; N],
}

impl<const N: usize> RegisterBank<N> {
    /// 按给定的偏移量读一个寄存器。
    /// 编译期：N 已经知道，所以数组的大小是固定的。
    /// 运行时：只检查偏移量。
    pub fn read(&self, offset: usize) -> Option<u8> {
        self.data.get(offset).copied()
    }
}

// PCIe 传统配置空间（conventional config space）：256 字节
type PciConfigSpace = RegisterBank<256>;

// PCIe 扩展配置空间（extended config space）：4096 字节
type PcieExtConfigSpace = RegisterBank<4096>;

// 这两种是不同的类型 —— 不可能一不小心把一种当成另一种传进去：
fn read_extended_cap(config: &PcieExtConfigSpace, offset: usize) -> Option<u8> {
    config.read(offset)
}
// read_extended_cap(&pci_config, 0x100);
//                   ^^^^^^^^^^^ 这里应该给 RegisterBank<4096>，找到的却是 RegisterBank<256> ❌
```

代码末尾那行被注释掉的调用 `read_extended_cap(&pci_config, 0x100);`，是想把 256 字节的配置空间传给一个只收 4096 字节的函数。小箭头下面写着编译器的话：这里应该给 `RegisterBank<4096>`，找到的却是 `RegisterBank<256>`。传错了类型，程序还没跑，就被拦下了。

**用常量泛型做编译期断言：**

```rust,ignore
/// NVMe 管理命令（admin commands）要用 4096 字节的缓冲区。在编译期强制检查。
pub struct NvmeBuffer<const N: usize> {
    data: Box<[u8; N]>,
}

impl<const N: usize> NvmeBuffer<N> {
    pub fn new() -> Self {
        // 运行时断言：只允许 512 或 4096
        assert!(N == 4096 || N == 512, "NVMe buffers must be 512 or 4096 bytes");
        NvmeBuffer { data: Box::new([0u8; N]) }
    }
}
// NvmeBuffer::<1024>::new();  // 用这种写法，要到运行时才会 panic
// 想真正做到编译期就拦住，请看技巧 9（常量断言）。
```

注意代码里说的小区别。标题讲的是“编译期断言”，可 `assert!` 那一行是等程序跑起来才检查的：所以拿 `N` = 1024 去调用 `new()`，要等到运行时才 panic。想让它变成真正的编译期检查，得用技巧 9 的常量断言。

> **📖 名词解释**
> - **断言（assertion）**：`assert!(条件, "说明文字")` 要求括号里的条件成立。不成立，程序就当场出错停下，这叫 **panic**，并把说明文字报出来。代码里的条件是：`N` 等于 4096，或者等于 512。
> - **`NvmeBuffer::<1024>::new()`**：造一个 `N` = 1024 的缓冲区。1024 不在允许的范围里。
> - **`Box<[u8; N]>`**：放在堆上的一个字节数组。堆是仓库，空间大，但要登记、找起来慢一点。

> **什么时候该用：** 大小固定的协议缓冲区（NVMe、PCIe 配置空间）、DMA 描述符、硬件 FIFO 的深度。只要大小是硬件定下的常数、运行时永远不该变，都可以用。

> **📖 名词解释**
> - **缓冲区（buffer）**：一块临时存放数据的“等候区”。协议缓冲区，是按协议的规矩准备好的一块这样的地方。
> - **DMA 描述符（descriptor）**：一张小记录，写着“数据在内存的哪里、有多长”。DMA 是直接内存访问：让设备不经过 CPU，直接读写内存。
> - **硬件 FIFO**：硬件里一条先进先出的排队通道（FIFO 是 First In, First Out 的缩写）。深度是它最多能排下几个。

***

### 技巧 7 —— 给 `unsafe` 套上安全的外壳

先打个比方。

> **💡 生活比喻**
> 学校实验室里有一柜子危险试剂。做实验的人都要用它，可不能人人都打开柜子自己倒。于是定了规矩：危险试剂只放在一间屋里，由一位受过训练的管理员负责；其他人一律填单子，从窗口递进去。管理员照操作规程操作，再把结果从窗口递出来。窗外的人不管怎样填单子，都伤不到自己。
>
> 对应到程序里：危险试剂是 `unsafe` 操作；那间屋子和它的窗口，就是下面要写的 `MmioRegion`；进屋之前要签一份责任书，那是 `unsafe fn new()`——签的人（也就是调用的人）要保证三件事：指针有效、映射一直在、没有别人同时用着这块地方；从窗口递单子，是调用 `read_u32`、`write_u32` 这些安全的方法；操作规程的记录，是 `// SAFETY:` 注释；来检查的安全员，是审计代码的人。

这个项目现在一个 `unsafe` 块都没有。可是，等你给 `accel-mgmt`/`accel-query` 加上 MMIO 寄存器访问、DMA 或者 FFI，就少不了 `unsafe`。“构造即正确”的做法是：**把每一个 `unsafe` 块都包进一个安全的抽象里**，这样不安全的部分就被关在一处，而且可以审计。

> **📖 名词解释**
> - **`unsafe`**：拆掉安全护栏的一小块地方。写在这里面的代码，编译器不再替你把关，出了问题由你自己负责。
> - **安全抽象（safe abstraction）**：也叫“安全的外壳”（safe wrapper）。把危险的部分包进一个类型里，外面只露出安全的用法。调用的人用不着写 `unsafe`，也没法让它出错。
> - **MMIO（Memory-Mapped I/O，内存映射输入输出）**：把硬件寄存器“安排”到内存的地址上。往这些地址写数，就是给设备下命令；读这些地址，就是查设备的状态。
> - **DMA、FFI（Foreign Function Interface，外部函数接口）**：DMA 是直接内存访问，让设备不经过 CPU 直接读写内存。FFI 是 Rust 调用别的语言（通常是 C 语言）写好的函数的办法。
> - **裸指针（raw pointer）`*mut u8`**：一块指路牌，记着某个位置。它和普通引用不同：编译器不替你检查它指的地方是否有效，所以使用它必须写 `unsafe`。
> - **映射（mapping）**：把设备的寄存器和内存地址“对上号”。映射一旦取消，这些地址就不再指向设备。
> - **别名（alias）**：这里说的是“别的代码也拿着指向同一块地方的指针”。两处同时动同一块地方，结果就说不准。
> - **不变量（invariant）**：一条要求永远成立的规矩。`# Safety`（安全要求）一节列的，就是调用的人必须保证的几条。

```rust,ignore
/// 映射到 MMIO 的寄存器区域。只要这份映射还在，这个指针就一直有效。
/// 所有 unsafe 都关在这个模块里 —— 调用的人用的都是安全的方法。
pub struct MmioRegion {
    base: *mut u8,
    len: usize,
}

impl MmioRegion {
    /// # 安全要求（Safety）
    /// - `base` 必须是一个有效的指针，指向一块映射到 MMIO 的区域
    /// - 只要这个结构体还在，这块区域就必须一直保持着映射
    /// - 别的代码不得持有这块区域的别名
    pub unsafe fn new(base: *mut u8, len: usize) -> Self {
        MmioRegion { base, len }
    }

    /// 安全的读 —— 有越界检查，不会越界访问 MMIO。
    pub fn read_u32(&self, offset: usize) -> Option<u32> {
        if offset + 4 > self.len { return None; }
        // SAFETY: 偏移量在上面已经做过越界检查；base 按照 new() 的约定是有效的
        Some(unsafe {
            core::ptr::read_volatile(self.base.add(offset) as *const u32)
        })
    }

    /// 安全的写 —— 有越界检查，不会越界访问 MMIO。
    pub fn write_u32(&self, offset: usize, value: u32) -> bool {
        if offset + 4 > self.len { return false; }
        // SAFETY: 偏移量在上面已经做过越界检查；base 按照 new() 的约定是有效的
        unsafe {
            core::ptr::write_volatile(self.base.add(offset) as *mut u32, value);
        }
        true
    }
}
```

`read_u32` 和 `write_u32` 就是那两扇窗口。它们开头的那句 `if offset + 4 > self.len` 是越界检查：要读写的 4 个字节，必须全落在区域以内。出了范围，直接交回 `None` 或 `false`，根本不去碰硬件。检查通过以后，才轮到 `unsafe` 块里那一次真正的读写。

> **📖 名词解释**
> - **越界检查（bounds check）**：先确认要碰的位置没有超出范围，再去碰。
> - **`read_volatile` / `write_volatile`**：“不省略、不挪动”的读和写。普通的读写可能被编译器优化掉，或者调换先后顺序；可对硬件寄存器来说，每一次读写都有作用，所以要用这两种。
> - **`self.base.add(offset) as *const u32`**：从起点 `base` 往后数 `offset` 个字节，再把那里看成放着一个 `u32`（4 个字节的整数）的位置。
> - **`// SAFETY:`**：写在每个 `unsafe` 块前面的说明：这一块为什么是安全的。上面两处写的是同一个理由：偏移量已经检查过了，`base` 按照 `new()` 的约定是有效的。

**和幻影类型（第 9 章）合起来用，做出带类型的 MMIO：**

```rust,ignore
use std::marker::PhantomData;

pub struct ReadOnly;
pub struct ReadWrite;

pub struct TypedMmio<Perm> {
    region: MmioRegion,
    _perm: PhantomData<Perm>,
}

impl TypedMmio<ReadOnly> {
    pub fn read_u32(&self, offset: usize) -> Option<u32> {
        self.region.read_u32(offset)
    }
    // 没有写的方法 —— 想往 ReadOnly 区域里写，就是编译错误
}

impl TypedMmio<ReadWrite> {
    pub fn read_u32(&self, offset: usize) -> Option<u32> {
        self.region.read_u32(offset)
    }
    pub fn write_u32(&self, offset: usize, value: u32) -> bool {
        self.region.write_u32(offset, value)
    }
}
```

两个 `impl` 块里写的方法不一样：`impl TypedMmio<ReadOnly>` 里只有读的；`impl TypedMmio<ReadWrite>` 里读的、写的都有。所以你手里拿的是 `TypedMmio<ReadOnly>` 时想调用 `write_u32`，编译器会告诉你：没有这个方法。

> **📖 名词解释**
> - **幻影类型（phantom type）和 `PhantomData<Perm>`**：第 9 章讲过。`PhantomData` 一个字节都不存，只给编译器“看”。这里它记着“这块区域是只读的，还是可读写的”。`Perm` 是“权限”（permission）的缩写。
> - **标记类型（marker type）`ReadOnly`、`ReadWrite`**：不带任何数据、大小为 0 的类型，只起贴标签的作用。
> - **`TypedMmio<Perm>`**：泛型是带“空格”的代码模板。把 `ReadOnly` 填进空格，得到 `TypedMmio<ReadOnly>`；填 `ReadWrite`，得到 `TypedMmio<ReadWrite>`。它们是两种不同的类型，各有各的方法。

> **给 `unsafe` 写外壳的几条准则：**
>
> | 规则 | 为什么 |
> |------|-----|
> | 只有一个 `unsafe fn new()`，并且把它 `# Safety` 里的几条不变量写成文档 | 调用的人只担一次责任 |
> | 其余的方法全是安全的 | 调用的人没法触发 UB |
> | 每个 `unsafe` 块都写 `# SAFETY:` 注释 | 审计的人只看这一处就能核对 |
> | 把外壳放进一个模块，加上 `#[deny(unsafe_op_in_unsafe_fn)]` | 就算在 `unsafe fn` 里面，每一个危险操作也要单独写 `unsafe` |
> | 在外壳上运行 `cargo +nightly miri test` | 验证它符合内存模型 |

> **📖 名词解释**
> - **UB（undefined behavior，未定义行为）**：程序做了语言规矩不允许的事。这时编译器不做任何保证：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **审计（audit）**：由别人一处一处地核对代码合不合规。
> - **`#[deny(unsafe_op_in_unsafe_fn)]`**：一条给编译器的指令，意思是“这件事一旦发现，就当错误处理”。它查的事是：在 `unsafe fn` 里面，每一个危险操作也要单独用 `unsafe` 标出来。
> - **`cargo +nightly miri test`**：用 nightly（Rust 每天发布的试验版）工具链里的 Miri 来跑测试。Miri 是一个专门检查 Rust 程序的解释器，它一步一步“推演”程序的动作，专门抓违反内存规矩的地方。
> - **内存模型（memory model）**：Rust 给“内存怎样使用才算合规”定下的规矩。

---

### ✅ 检查站：技巧 1–7

到现在，你手里已经有七个日常用得上的技巧。下面是一张简明的记分卡：

| 技巧 | 消灭的是哪一类 bug | 采用它要花的功夫 |
|:-----:|----------------------|:---------------:|
| 1 | 哨兵值（0xFF）引起的混淆 | 低 —— 在边界上写一个 `match` |
| 2 | 未经许可的 trait 实现 | 低 —— 加一个 `Sealed` 父 trait |
| 3 | 枚举变大以后，使用方代码被弄坏 | 低 —— 一行属性 |
| 4 | 构造器漏填字段 | 中 —— 多加几个类型参数 |
| 5 | 字符串类型的配置里打错字 | 低 —— `impl FromStr` |
| 6 | 缓冲区大小写错 | 低 —— 一个常量泛型参数 |
| 7 | `unsafe` 散落在代码库各处 | 中 —— 一个外壳模块 |

技巧 8–14 **更进阶一些**——它们会碰到异步（async）、常量求值（const evaluation）、会话类型（session types）、`Pin` 和 `Drop`。需要的话，可以在这儿歇一歇；上面这些技巧已经是“价值高、花力气少”的收获，明天就能用上。

> **📖 名词解释**
> - **哨兵值（sentinel）**：拿一个特殊的数（比如 `0xFF`）表示“没有”或“无效”。技巧 1 把它换成了 `Option`。
> - **父 trait（supertrait）**：“想实现我，得先做到的另一张能力清单”。技巧 2 让公开的 trait 以一个私有的 `Sealed` 为父 trait：外人实现不了 `Sealed`，也就实现不了你的 trait。
> - **属性（attribute）**：写在方括号和井号里的标记，给编译器看。技巧 3 用的 `#[non_exhaustive]` 就只占一行。
> - **类型参数（type parameter）**：泛型空格里要填的“类型”。技巧 4 的构造器（builder）用额外的类型参数记着“必填项填了没有”。
> - **会话类型、`Pin`、`Drop`**：都是后面技巧要讲的东西。会话类型（session types）是用类型来规定通信双方“说话的顺序”；`Pin` 是把东西钉在原地、不许搬家；`Drop` 是一个值被丢掉时自动执行的清理步骤。
> - **代码库（codebase）**：一个项目的全部代码。

***

### 技巧 8 —— 异步的类型状态机

先打个比方。

> **💡 生活比喻**
> 洗衣店。你把一袋脏衣服交给店里，店里给你一张取衣小票。衣服洗好之前，这袋衣服在店里，不在你手上：你没法一边等着，一边把同一袋衣服再送去另一家店。洗好以后，你取回的是一袋干净衣服——它和原来那袋已经不是同一种状态了。要是店里洗坏了，就得把衣服还给你，让你能拿去别处重洗；要是店里没记下这是谁的衣服，这袋衣服就永远拿不回来了。
>
> 对应到程序里：脏衣服是 `AsyncSession<Idle>`，还没登录的会话；交给店里是 `authenticate(self, ...)`，它的第一个参数是 `self`，把会话整个交了出去；等衣服洗好是 `.await`；干净衣服是 `AsyncSession<Active>`，已经登录的会话；“洗坏了能拿回去”，是出错时把上一个状态的会话跟着错误一起交回来。

硬件驱动用上 `async` 以后（比如和 BMC 的异步通信、异步的 NVMe 输入输出），类型状态照样管用——不过在 `.await` 点的前后，所有权要特别小心：

> **📖 名词解释**
> - **异步（async）**：发起一件事之后不站在原地干等，等它有结果了再回来处理。写成 `async fn` 的函数是异步函数，调用它得到的是一个 **Future**：一张“将来才会有结果的事”的票。
> - **`.await`**：写在 Future 后面，意思是“在这儿等它出结果”。等的这段时间里，这个 Future 用到的值都归它保管。
> - **所有权（ownership）**：每个值都有唯一的主人；主人把它交出去（move）以后，自己就不能再用了。`authenticate(self, ...)` 里的 `self` 没有带 `&`，就是把会话整个交出去。
> - **类型状态（type-state）**：第 5 章讲过的写法：把“现在做到第几步”直接写进类型里，每一步是一种类型。`Idle`（空闲）、`Authenticating`（正在登录）、`Active`（活跃）就是这里的三个状态。
> - **凭据（credentials）**：登录用的用户名和密码。
> - **I/O（输入输出）**：读写外面的东西，比如读写网络、读写硬盘。这类事常常要等，所以适合用异步。

```rust,ignore
use std::marker::PhantomData;

pub struct Idle;
pub struct Authenticating;
pub struct Active;

pub struct AsyncSession<S> {
    host: String,
    _state: PhantomData<S>,
}

impl AsyncSession<Idle> {
    pub fn new(host: &str) -> Self {
        AsyncSession { host: host.to_string(), _state: PhantomData }
    }

    /// 状态切换：Idle → Authenticating → Active。
    /// 跨过 .await 的整段时间里，会话都被用掉了（移动进了 future 里面）。
    pub async fn authenticate(self, user: &str, pass: &str)
        -> Result<AsyncSession<Active>, String>
    {
        // 第 1 阶段：发送凭据（用掉 Idle 状态的会话）
        let pending: AsyncSession<Authenticating> = AsyncSession {
            host: self.host,
            _state: PhantomData,
        };

        // 模拟异步的 BMC 认证
        // tokio::time::sleep(Duration::from_secs(1)).await;

        // 第 2 阶段：返回 Active 状态的会话
        Ok(AsyncSession {
            host: pending.host,
            _state: PhantomData,
        })
    }
}

impl AsyncSession<Active> {
    pub async fn send_command(&mut self, cmd: &[u8]) -> Vec<u8> {
        // 这里做异步 I/O ……
        vec![0x00]
    }
}

// 用法：
// let session = AsyncSession::new("192.168.1.100");
// let mut session = session.authenticate("admin", "pass").await?;
// let resp = session.send_command(&[0x04, 0x2D]).await;
```

`authenticate` 拿的是 `self`，所以调用它的那一行会把 `Idle` 状态的会话整个交出去；`.await` 结束以后，交回来的已经是 `Active` 状态的新会话。中间的 `Authenticating` 状态，只在等的这一段时间里存在。

**异步类型状态的几条关键规矩：**

| 规则 | 为什么 |
|------|-----|
| 切换状态的方法拿的是 `self`（按值），不是 `&mut self` | 所有权的转移在 `.await` 前后也照样行得通 |
| 遇到可以恢复的错误，返回 `Result<NextState, (Error, PrevState)>` | 调用的人可以从上一个状态重新再来 |
| 不要把状态拆开，分给几个 future | 一个 future 拥有一个会话 |
| 如果用了 `tokio::spawn`，就加上 `Send + 'static` 约束 | 会话必须能在线程之间搬家 |

> **📖 名词解释**
> - **按值（by value）拿 `self`**：把会话本身整个交出去。`&mut self` 则是把它借出去用，会话还留在调用的人手里。
> - **`Result<NextState, (Error, PrevState)>`**：成功时装的是下一个状态；失败时装的是一个**元组（tuple）**，也就是把几个值按顺序捆在一起——这里是“一个错误”加“上一个状态”。`NextState`、`PrevState` 是占位的名字，意思是“下一个状态”和“上一个状态”。
> - **可以恢复的错误（recoverable error）**：出了错还能回头重试的那种。
> - **`tokio::spawn`**：把一个异步任务交给 `tokio`（一个异步运行库，负责跑异步任务）放到后台去跑，它可能被安排到另一个线程上。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **`Send + 'static`**：`Send` 表示“这种值可以交给别的线程”；`'static` 是生命周期标记，表示“它不借用短命的临时东西”。加上这两个约束，是因为会话要能在线程之间搬家。

> **注意：** 如果出错时你需要拿回*上一个*状态（好重试），就返回 `Result<AsyncSession<Active>, (Error, AsyncSession<Idle>)>`，让调用的人重新拿回所有权。不这样做的话，一次失败的 `.await` 会把会话永久丢掉。

***

### 技巧 9 —— 用常量断言实现“细化类型”

先打个比方。

> **💡 生活比喻**
> 食堂的菜谱上有条硬规定：“辣椒只能用 1 号到 254 号。”某道菜要用几号辣椒，不是客人现点的，而是直接印在菜谱上的。那么管理员翻菜谱的时候就能查出来：“这道菜怎么写着 0 号？不合格，重写。”根本不用等到开火炒菜，更不用等客人吃出问题。
>
> 对应到程序里：菜谱是代码；“翻菜谱”是编译期（程序还没跑，编译器在检查）；印在菜谱上的“几号辣椒”，是一个常量（`const`）；管理员查编号，就是**常量断言（const assertion）**——在编译期检查一个常量满不满足条件，不满足就编译不过。

当一个数字方面的限制是**编译期就不变的规矩**（compile-time invariant，不是运行时才拿到的数据）时，就用 `const` 求值（const evaluation）来强制它。这和技巧 6 不一样：技巧 6 提供的是类型层面对“大小”的区分；而这里是**在编译期直接拒绝不合法的值**：

> **📖 名词解释**
> - **细化类型（refinement type）**：在一个已有的类型上，再附加一条“必须满足”的条件，比如“一个 `u8`，而且必须在 1 到 254 之间”。Rust 没有内置这种类型，这个技巧用“常量泛型 + 常量断言”做到类似的效果。
> - **编译期不变量（compile-time invariant）**：一条在编译期就已经定下来、始终成立的规矩。
> - **`const` 求值（const evaluation）**：让编译器在编译的时候，就把一段代码先算一遍。`const fn` 是允许这样提前计算的函数；用 `const` 定义的常量，也是编译期就算好的。
> - **常量断言（const assertion）**：在 `const fn` 里写 `assert!(条件, "话")`。条件成立就继续；不成立就带着那句话报错。因为它在编译期执行，所以不合法的值在编译时就暴露出来了。
> - **`<const N: u8>`**：常量泛型参数（技巧 6 讲过）。尖括号里的 `N` 不是一个类型，而是一个固定的数，它成了类型名的一部分：`SdrSensorId<3>` 和 `SdrSensorId<4>` 是两种不同的类型。
> - **`u8`、`f64`**：`u8` 是占 1 个字节的非负整数，能表示 0 到 255；`f64` 是带小数点的数。
> - **`0x01..=0xFE`**：`0x` 开头的是十六进制数；`..=` 是“从……到……，两头都算”。所以这是从 1 到 254。
> - **IPMI、SDR、BMC**：IPMI 是管理员远程指挥服务器的一套接口，BMC（Baseboard Management Controller，主板管理控制器）是服务器主板上听它指挥的管理芯片（第 5 章讲过）。SDR（Sensor Data Record，传感器数据记录）是 BMC 里记着各个传感器信息的一张表，表里每个传感器有一个编号。`0xFF` 是保留下来的编号，不分给任何传感器。
> - **`pub const VALIDATED: () = Self::validate();`**：定义一个和类型绑定的常量（关联常量）。它的类型是 `()`，什么数据都不带；它的作用只是：只要有人用到它，`validate()` 就会被执行一遍。
> - **`SdrSensorId::<N>::VALIDATED`、`read_sensor_const::<0x20>()`**：`::<...>` 是在给常量泛型参数填值，读作“用 `N` 这个值填好空格以后的 `SdrSensorId`”。

```rust,ignore
/// 一个传感器编号，必须落在 IPMI SDR 规定的范围（0x01..=0xFE）之内。
/// 只要 `N` 是常量，这条限制在编译期就会检查。
pub struct SdrSensorId<const N: u8>;

impl<const N: u8> SdrSensorId<N> {
    /// 编译期校验：如果 N 超出范围，编译的时候就会报错停下（panic）。
    pub const fn validate() {
        assert!(N >= 0x01, "Sensor ID must be >= 0x01");
        assert!(N <= 0xFE, "Sensor ID must be <= 0xFE (0xFF is reserved)");
    }

    pub const VALIDATED: () = Self::validate();

    pub const fn value() -> u8 { N }
}

// 用法：
fn read_sensor_const<const N: u8>() -> f64 {
    let _ = SdrSensorId::<N>::VALIDATED;  // 编译期检查
    // 读取 N 号传感器……
    42.0
}

// read_sensor_const::<0x20>();   // ✅ 能编译 —— 0x20 是合法的
// read_sensor_const::<0x00>();   // ❌ 编译错误 —— "Sensor ID must be >= 0x01"
// read_sensor_const::<0xFF>();   // ❌ 编译错误 —— 0xFF 是保留编号
```

这段代码的意思是：`SdrSensorId<N>` 表示“编号为 `N` 的传感器”。`validate()` 里有两句断言，分别要求 `N` 大于等于 `0x01`、小于等于 `0xFE`。`read_sensor_const` 一开头那句 `let _ = SdrSensorId::<N>::VALIDATED;` 没有别的用处，就是为了触发这次编译期检查。于是，填 `0x20` 能编译；填 `0x00` 或 `0xFF`，编译时报的就是断言里写的那句话。

**更简单的写法 —— 有上限的风扇编号：**

```rust,ignore
pub struct BoundedFanId<const N: u8>;

impl<const N: u8> BoundedFanId<N> {
    pub const VALIDATED: () = assert!(N < 8, "Server has at most 8 fans (0..7)");

    pub const fn id() -> u8 {
        let _ = Self::VALIDATED;
        N
    }
}

// BoundedFanId::<3>::id();   // ✅ 能编译
// BoundedFanId::<10>::id();  // ❌ 编译错误
```

这里连 `validate()` 都省了：`VALIDATED` 常量直接就是一句断言，要求 `N` 小于 8（服务器最多有 8 个风扇，编号 0 到 7）。`id()` 一被调用，就会读到这个常量，检查也就发生了：`BoundedFanId::<3>::id()` 能编译，`BoundedFanId::<10>::id()` 则编译出错。

> **什么时候用：** 编号由硬件规定、固定不变（传感器编号、风扇槽位、PCIe 插槽编号），而且在编译期就已经知道。如果值来自运行时的数据（配置文件、用户输入），就改用 `TryFrom` / `FromStr`（第 7 章、技巧 5）。

***

### 技巧 10 —— 用会话类型管好通道上的通信

先打个比方。

> **💡 生活比喻**
> 政务大厅的办事流程是：“先取号，再办业务，最后到评价机上打分。”你手里的票会一步一步地换：取号机吐出来的是“排队票”；你把排队票交给窗口，办完事窗口收走它，换给你一张“办结票”；只有拿着办结票，才能去评价机上打分。你要是拿着排队票直接跑到评价机前，会发现机器上根本没有能刷这张票的口——这一步在流程里不存在，所以你不可能把顺序做错。
>
> 对应到程序里：把票从一个人手里传到另一个人手里的，是**通道（channel）**；票上写的“现在该办哪一步”，就是**会话类型（session type）**；票一步一步地换，是每调用一个方法，就交回来一个**新类型**的通道端点；“机器上没有能刷它的口”，就是那个方法在当前类型上根本不存在，编译不过。

当两个组件（component）通过**通道**来回传消息时（比如诊断流程的“总调度”和干活的工作线程之间），**会话类型**能把双方约定的**协议**（protocol）写进类型系统里：

> **📖 名词解释**
> - **通道（channel）**：快递传送带：一头送，一头收。两个线程之间靠它传递消息。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **协议（protocol）**：双方约好的一套“说话规矩”：先说什么、后说什么（第 5 章讲过）。
> - **会话类型（session types）**：用类型来规定通信双方“说话的顺序”——先发什么、再收什么。每走一步，类型就换一次，所以顺序不对，就编译不过。
> - **端点（endpoint）**：通道的一头。拿在你手里的那一头，叫端点。
> - **`SendRequest`、`RecvResponse`、`Done`**：三个不带任何数据的标记类型（第 5 章讲过），分别代表协议的三个状态：“该发请求”“该收响应”“完成了”。
> - **`PhantomData<S>`**：标准库里的零大小类型（第 9 章讲过）。`Chan<S>` 并没有真的存一个 `S`，放一个 `PhantomData<S>`，只是为了让类型名上的 `S` 被用到。
> - **`send(self, ...)` 里的 `self`**：前面没有 `&`，也没有 `&mut`，是按值把端点本身收进来。也就是说，旧端点被它用掉了，调用完手里只剩返回的那个新端点。
> - **`(DiagResponse, Chan<Done>)`**：元组（tuple），把两样东西打包在一起：响应，和处在 `Done` 状态的新端点。
> - **`mpsc`**：标准库里现成的通道实现，名字是 multi-producer, single-consumer（多个发送者，一个接收者）的缩写。`Sender` 是发送端，`Receiver` 是接收端。
> - **`.into()`**：按需要自动转换类型。这里是把一段文字 `"gpu_stress"` 转成 `String`。

```rust,ignore
use std::marker::PhantomData;

// 协议：客户端发请求，服务端回响应，然后就结束了。
pub struct SendRequest;
pub struct RecvResponse;
pub struct Done;

/// 一个带类型的通道端点。`S` 是协议当前所处的状态。
pub struct Chan<S> {
    // 真实的代码里：这里包着一对 mpsc::Sender/Receiver（发送端和接收端）
    _state: PhantomData<S>,
}

impl Chan<SendRequest> {
    /// 发送一个请求 —— 切换到 RecvResponse（等待接收响应）状态。
    pub fn send(self, request: DiagRequest) -> Chan<RecvResponse> {
        // ……通过通道发送……
        Chan { _state: PhantomData }
    }
}

impl Chan<RecvResponse> {
    /// 接收一个响应 —— 切换到 Done（完成）状态。
    pub fn recv(self) -> (DiagResponse, Chan<Done>) {
        // ……从通道接收……
        (DiagResponse { passed: true }, Chan { _state: PhantomData })
    }
}

impl Chan<Done> {
    /// 关闭通道 —— 只有协议走完了，才做得到。
    pub fn close(self) { /* 在这里把它丢掉 */ }
}

pub struct DiagRequest { pub test_name: String }
pub struct DiagResponse { pub passed: bool }

// 必须按顺序走完协议：
fn orchestrator(chan: Chan<SendRequest>) {
    let chan = chan.send(DiagRequest { test_name: "gpu_stress".into() });
    let (response, chan) = chan.recv();
    chan.close();
    println!("Result: {}", if response.passed { "PASS" } else { "FAIL" });
}

// 还没发送，就不能先接收：
// fn wrong_order(chan: Chan<SendRequest>) {
//     chan.recv();  // ❌ Chan<SendRequest> 上没有 `recv` 这个方法
// }
```

注意三个 `impl` 块：`send` 只写在 `impl Chan<SendRequest>` 里，`recv` 只写在 `impl Chan<RecvResponse>` 里，`close` 只写在 `impl Chan<Done>` 里。所以“还没发请求就想收响应”的那个 `wrong_order`，编译器会直接告诉你：`Chan<SendRequest>` 上没有 `recv` 这个方法。

> **什么时候用：** 线程之间的诊断协议、发给 BMC 的命令序列，以及任何“顺序很重要”的请求—响应模式。要是协议很复杂、要来回传很多条消息，可以考虑 [`session-types`](https://crates.io/crates/session-types) 或者 [`rumpsteak`](https://crates.io/crates/rumpsteak) 这两个 crate。

***

### 技巧 11 —— 用 `Pin` 对付“自己引用自己”的状态机

先打个比方。

> **💡 生活比喻**
> 你在自己家里贴了一张便签：“备用钥匙放在幸福路 12 号三楼靠窗的柜子里。”便签上写的，正好是**自己这栋房子**的地址。房子不动，便签一直有效。可要是整栋房子被原样搬到了另一条街，门牌地址变了，便签指的地方就不再是你的家了。
>
> 解决办法很直接：把房子钉死在地上，不许搬。对应到程序里：房子是一个结构体；便签是结构体里的一个指针，它指向结构体自己的数据——这就是“自引用”；整栋房子被搬走，是值在内存里**搬家（move）**；钉死房子，就是 `Pin`：**把东西钉在原地，不许它搬家**。

有些类型状态机需要在内部存一个指向自己数据的引用（比如一个解析器，它要记下“现在读到自己缓冲区里的哪个位置了”）。Rust 平时禁止这样做，因为结构体一旦被移走，它内部的指针就失效了。`Pin<T>` 解决了这个问题，它保证这个值**不会被移动**：

> **📖 名词解释**
> - **解析器（parser）、缓冲区（buffer）**：解析器是把一串数据按规矩一步一步读懂的程序；缓冲区是临时存放数据的一块地方。
> - **自引用（self-referential）**：结构体里的一个字段，指向这个结构体自己内部的数据。
> - **`*const u8`（裸指针，raw pointer）**：一个内存地址，通过它只能读。它和引用不一样：编译器不替你保证它指的东西还在不在。
> - **`std::ptr::null()`、`is_null()`**：前者是“哪儿也不指”的空指针；后者用来问一句“你是空指针吗”。
> - **`Unpin` 和 `PhantomPinned`**：`Unpin` 是编译器自动给大多数普通类型（比如 `u8`、`Vec<u8>`）贴上的一个标记，意思是“不必真把它钉住，挪动也没关系”。在结构体里放一个 `PhantomPinned`（标准库里的零大小标记类型），就等于说“我这个类型不行，请把我钉住”。
> - **`Box::pin(x)` 和 `Pin<Box<T>>`**：`Box::pin` 把值放进堆（仓库）里，同时把它钉在那儿，交给你一个钉住的智能指针。
> - **`self: Pin<&mut Self>`**：`Pin<&mut Self>` 是“钉住的可写借用”：东西钉在原地不许动，但可以改里面的内容。把 `self` 写成这个样子，这个方法就只能通过钉住的引用来调用。
> - **`unsafe` 块和 `SAFETY:` 注释**：`unsafe` 是拆掉安全护栏的一小块地方：编译器不再替你把关，出了问题你自己负责。旁边以 `SAFETY:` 开头的注释，就是在说明“为什么这里可以放心”。
> - **`Pin::as_mut` 和 `Pin::get_unchecked_mut`**：前者把 `Pin<Box<T>>` 借成 `Pin<&mut T>`；后者是 `unsafe` 函数，从钉住的引用里取出普通的 `&mut T`。危险在于：手里有了普通的 `&mut T`，就可能把值挪走，里面的指针跟着失效。
> - **`as_ptr()`**：取得 `Vec` 里第一个字节的地址。
> - **占位（stub）**：先放着顶替真实现的假代码。

```rust,ignore
use std::pin::Pin;
use std::marker::PhantomPinned;

/// 一个流式解析器，里面存着一个指向它自己缓冲区的引用。
/// 一旦被钉住，它就不能再搬家 —— 内部的那个引用也就一直有效。
pub struct StreamParser {
    buffer: Vec<u8>,
    /// 指向 `buffer` 内部。只有被钉住的时候才有效。
    cursor: *const u8,
    _pin: PhantomPinned,  // 主动退出 Unpin —— 防止一不小心被解除钉住
}

impl StreamParser {
    pub fn new(data: Vec<u8>) -> Pin<Box<Self>> {
        let parser = StreamParser {
            buffer: data,
            cursor: std::ptr::null(),
            _pin: PhantomPinned,
        };
        let mut boxed = Box::pin(parser);

        // 让 cursor 指向被钉住的缓冲区
        let cursor = boxed.buffer.as_ptr();
        // SAFETY: 我们独占着这个解析器，而且它已经被钉住了
        unsafe {
            let mut_ref = Pin::as_mut(&mut boxed);
            Pin::get_unchecked_mut(mut_ref).cursor = cursor;
        }

        boxed
    }

    /// 读出下一个字节 —— 只能通过 Pin<&mut Self> 来调用。
    pub fn next_byte(self: Pin<&mut Self>) -> Option<u8> {
        // 解析器不可能搬家，所以 cursor 一直有效
        if self.cursor.is_null() { return None; }
        // ……让 cursor 在缓冲区里往前走……
        Some(42) // 占位的假实现（stub）
    }
}

// 用法：
// let mut parser = StreamParser::new(vec![0x01, 0x02, 0x03]);
// let byte = parser.as_mut().next_byte();
```

为什么 `new()` 里那段 `unsafe` 可以放心？注释给了两条理由：一是这个解析器刚建好，除了 `boxed` 没有别人拿着它（独占访问）；二是它已经被钉住了。而且这时候 `cursor` 还是空指针，结构体里没有任何指针指着缓冲区，所以把它设成缓冲区的地址，不会弄坏什么。`next_byte` 就完全是安全的函数了：只要它被调用，解析器就一定已经被钉住。

**关键洞察：** `Pin` 是解决“自引用结构体”问题的“构造即正确”方案。没有它，你就得写 `unsafe`，还得自己动手跟踪生命周期。有了它，编译器会阻止搬家，“内部指针始终有效”这条规矩也就一直成立。

| 这些时候用 `Pin`…… | 这些时候不用 `Pin`…… |
|-----------------|----------------------|
| 状态机内部存着指向自己别的字段的引用 | 所有字段各自独立拥有自己的数据 |
| 异步 Future 要跨过 `.await` 借用数据 | 用不着自引用 |
| DMA 描述符在内存里不能换位置 | 数据可以随便搬家 |
| 带内部游标的硬件环形缓冲区 | 用简单的“按下标遍历”就够了 |

> **📖 名词解释**
> - **字段（field）、各自独立拥有（independently owned）**：字段是结构体里的每一项。“各自独立拥有”是说每个字段的数据都由它自己管，谁也不指着谁。
> - **DMA 和 DMA 描述符（descriptor）**：DMA（直接内存访问）是让设备不经过 CPU、直接读写内存的办法（第 9 章讲过）。描述符是内存里的一小段说明，告诉设备“数据在哪儿、有多少”。里面写的是地址，所以它不能在内存里挪位置。
> - **环形缓冲区（ring buffer）、游标（cursor）**：环形缓冲区是首尾相接的一圈存储格，读着读着会绕回开头。游标是“现在读到哪儿了”的记号。游标存的是一个地址，而不是“第几个格子”，所以缓冲区一搬家，游标就错了。
> - **按下标遍历（index-based iteration）**：记“第几个”，不记地址的遍历办法。这样的数据随便搬家都没关系，用不着 `Pin`。
> - **跨过 `.await` 借用（borrow across `.await`）**：`async` 函数在 `.await` 那里暂停时，手里还借着别的东西。编译器为 `async` 函数生成的 Future，内部也可能是这种“自己引用自己”的状态机。

***

### 技巧 12 —— 把 RAII / `Drop` 当作正确性的保证

先打个比方。

> **💡 生活比喻**
> 宿舍楼的大门上装了一个闭门器：你推开门进去，人一走，门自己“哐”地关上。关门这件事不靠任何人的记性，它和“开门”绑在一起，想忘也忘不掉。要是门上没有闭门器，只在门口贴一张“离开请随手关门”，那就总有人会忘。
>
> 对应到程序里：推开门，是取得一项资源（比如打开一次会话）；人走了，是变量用完了、要消失了；闭门器是 `Drop`：值消失的那一刻，编译器自动替你调用它；门口的贴纸，是 C 语言里的做法——靠人记得自己去调用“关闭”函数。

Rust 的 `Drop` trait 是一种“构造即正确”的机制：清理代码**不可能被忘掉**，因为编译器会自动把它插进去。对那些必须恰好释放一次的硬件资源来说，这一点格外有价值。

> **📖 名词解释**
> - **RAII**：全称 Resource Acquisition Is Initialization（资源获取即初始化）。名字很绕，意思很简单：把“释放资源”这件事，交给一个负责看管资源的值，值消失时自动释放。Rust 里靠的就是 `Drop`。
> - **`Drop` trait 和 `drop()` 方法**：一张能力清单，上面只有一件事：`drop(&mut self)`。一个类型实现了它，这个类型的值消失之前，编译器就会自动调用 `drop()`。
> - **句柄（handle）**：拿着它才能操作一项资源的凭证。代码里的 `handle: u32`，就是这次会话的编号。
> - **`io::Result<T>`**：标准库给的 `Result` 写法，成功时里面是 `Ok(T)`，失败时是 `Err(错误)`。
> - **`eprintln!`**：和 `println!` 类似，只不过把文字打到“标准错误”（stderr）这个输出通道上，一般用来打印提示和调试信息。
> - **泄漏（leak）、会话名额（session slot）**：资源用完了却没释放，一直被占着，就叫泄漏。BMC 同时只允许开有限个会话，每个会话占一个名额；忘了关，名额就回不来。
> - **panic**：程序带着一句报错信息当场停下。

```rust,ignore
use std::io;

/// 一次 IPMI 会话，用完以后必须关闭。
/// 即使程序 panic，或者用 `?` 提前返回，这里的 `Drop` 实现也保证会做清理。
pub struct IpmiSession {
    handle: u32,
}

impl IpmiSession {
    pub fn open(host: &str) -> io::Result<Self> {
        // ……协商建立 IPMI 会话……
        Ok(IpmiSession { handle: 42 })
    }

    pub fn send_raw(&self, _data: &[u8]) -> io::Result<Vec<u8>> {
        Ok(vec![0x00])
    }
}

impl Drop for IpmiSession {
    fn drop(&mut self) {
        // 关闭会话（Close Session）的命令：一定会执行，panic 或者提前返回也不例外。
        // 在 C 语言里，忘了调用 CloseSession()，BMC 上的一个会话名额就被泄漏了。
        let _ = self.send_raw(&[0x06, 0x3C]);
        eprintln!("[RAII] session {} closed", self.handle);
    }
}
// 用法：
fn diagnose(host: &str) -> io::Result<()> {
    let session = IpmiSession::open(host)?;
    session.send_raw(&[0x04, 0x2D, 0x20])?;
    // 不需要显式地关闭 —— Drop 会在这里自动运行
    Ok(())
    // 就算 send_raw 返回 Err(...)，会话也照样会被关闭。
}
```

**RAII 消除掉的那种 C/C++ 出错方式：**

```text
C:     session = ipmi_open(host);
       ipmi_send(session, data);
       if (error) return -1;        // 🐛 leaked session — forgot close()
       ipmi_close(session);

Rust:  let session = IpmiSession::open(host)?;
       session.send_raw(data)?;     // ✅ Drop runs on ? return
       // Drop always runs — leak is impossible
```

这段对照的意思是：

- C 语言那一段：打开会话，发送数据；出了错就直接 `return -1`，忘了先关闭会话——于是一个会话被泄漏了（`leaked session — forgot close()`）。
- Rust 那一段：用 `?` 提前返回的时候，`Drop` 照样运行（`Drop runs on ? return`）；`Drop` 一定会运行，泄漏根本不可能发生。

**把 RAII 和类型状态（第 5 章）结合起来，按顺序清理：**

你不能只针对泛型参数的某一种取值，单独写一份 `Drop` 实现（Rust 会报 E0366 号错误）。换个办法：**每个状态各用一个单独的包装类型（wrapper type）**：

> **📖 名词解释**
> - **泛型参数（generic parameter）**：类型名字后面尖括号里的那些“空格”，比如 `GpuContext<S>` 里的 `S`。把空格填上具体的类型，得到一个具体类型，这一步叫**实例化（instantiation）**。
> - **E0366**：Rust 编译器的一个错误编号。意思就是正文说的那条：不能只针对泛型参数的某一种取值，单独写一份 `Drop` 实现。
> - **包装类型（wrapper type）**：把原来的东西再包一层的类型。这里的 `LockedGpu` 只存一个 `device_id`，但它有自己的 `Drop`。
> - **GPU 时钟（clocks）**：GPU 的工作节拍。跑分（benchmark）之前把它锁住，分数才稳定。

```rust,ignore
use std::marker::PhantomData;

pub struct Open;
pub struct Locked;

pub struct GpuContext<S> {
    device_id: u32,
    _state: PhantomData<S>,
}

impl GpuContext<Open> {
    pub fn lock_clocks(self) -> LockedGpu {
        // ……锁住 GPU 的时钟频率，好让跑分稳定……
        LockedGpu { device_id: self.device_id }
    }
}

/// “已锁定”这个状态单独用一个类型 —— 它有自己的 Drop。
/// 我们不能写 `impl Drop for GpuContext<Locked>`（E0366），
/// 所以改用一个单独的包装类型，由它拥有被锁住的资源。
pub struct LockedGpu {
    device_id: u32,
}

impl LockedGpu {
    pub fn run_benchmark(&self) -> f64 {
        // ……在锁定的时钟频率下跑分……
        42.0
    }
}

impl Drop for LockedGpu {
    fn drop(&mut self) {
        // 被丢弃时解锁时钟 —— 只有“已锁定”的那个包装类型会触发它。
        eprintln!("[RAII] GPU {} clocks unlocked", self.device_id);
    }
}

// GpuContext<Open> 没有特别的 Drop —— 它没有时钟需要解锁。
// LockedGpu 被丢弃时总会解锁，panic 或者提前返回也不例外。
```

> **为什么不能写 `impl Drop for GpuContext<Locked>`？** Rust 要求泛型类型的 `Drop` 实现，必须对它的**所有**实例化都生效。想要“每个状态有自己的清理方式”，可以从下面三种做法里挑一种：
>
> | 做法 | 好处 | 代价 |
> |----------|------|------|
> | 单独的包装类型（上面的做法） | 干净，零成本 | 多一个类型名 |
> | 通用的 `Drop` + 运行时检查 `TypeId` | 只有一种类型 | 要求 `'static`，有运行时开销 |
> | 用 `enum` 表示状态，在 `Drop` 里做穷尽的 `match` | 只有一个泛型类型 | 运行时分派，类型安全性弱一些 |

上面代码用的是表里的第一种做法。

> **📖 名词解释**
> - **`TypeId`**：标准库给每一种类型发的“身份证号”。程序运行的时候，可以用它查“手里的值到底是哪一种类型”。
> - **`'static`**：生命周期标记，意思是“在程序运行的整个期间都在”。
> - **运行时开销、运行时分派（runtime dispatch）**：前者是程序跑起来时多花的时间；后者是说“该执行哪段代码”要到程序跑起来才决定。前面章节讲的静态分发（单态化），是编译时就定下来。
> - **零成本（zero-cost）**：写起来更方便，编译出来的代码却和亲手写的一样快，不多花性能。

> **什么时候用：** BMC 会话、GPU 时钟锁、DMA 缓冲区映射、文件句柄、互斥锁守卫（mutex guard），以及任何“必须有一个释放步骤”的资源。要是你发现自己在写 `fn close(&mut self)` 或者 `fn cleanup()`，那它几乎肯定应该改成 `Drop`。

***

### 技巧 13 —— 用有层级的错误类型保证正确性

先打个比方。

> **💡 生活比喻**
> 快递站收到问题件，有两种记法。一种是只在包裹上贴一张纸条，写一句“出了点问题”——下一个经手的人只能靠猜：是地址写错了，还是收件人不在家？另一种是把问题件分进带标签的格子：“地址错误”“联系不上收件人”“包装破损”。分拣规则要求，每一格都得有对应的处理办法，少一格都不行；将来新添一格“超出配送范围”，所有没写这一格怎么处理的规则单，都会被检查员挑出来，逼你补上。
>
> 对应到程序里：那句“出了点问题”，是把错误做成一段文字（`String`）；带标签的格子，是错误枚举的变体（variant）；“每一格都得有处理办法”，是穷尽的 `match`；检查员，是编译器。

设计得好的错误类型，能防止错误被一声不响地吞掉（swallow），并且保证调用的人对每一种出错方式（failure mode）都做了恰当的处理。用 `thiserror` 写出结构化的错误，是一种“构造即正确”的写法：编译器会强制你做穷尽的匹配。

> **📖 名词解释**
> - **`thiserror`**：一个 crate，名字是 this + error（“这种错误”）。你用标注写清楚“有哪些错误、每种错误带什么数据、显示成什么文字”，剩下的样板代码它替你写好。
> - **`anyhow`**：另一个 crate，名字是 any + how（“不管怎样”）。它只表达“出错了”，不细分是哪种错，适合写应用程序时用。
> - **`Cargo.toml`、`[dependencies]`**：`Cargo.toml` 是 Cargo 的配置文件，`[dependencies]` 这一段列出项目要用到的依赖（别的 crate）。下面这段的意思是：加上 `thiserror`，版本 1；注释里的两行说，如果要做应用程序层面的错误处理（可选），再加上 `anyhow`，版本 1。

```toml
# Cargo.toml
[dependencies]
thiserror = "1"
# For application-level error handling (optional):
# anyhow = "1"
```

> **📖 名词解释**
> - **错误层级（error hierarchy）**：错误也分层。上层的大错误（`DiagError`，诊断错误）里面，可以装着下层的小错误（`IpmiError`，IPMI 错误）。
> - **`#[derive(Debug, Error)]`**：`Debug` 让编译器自动给这个枚举添上“能打印出来看”的能力；`Error` 是 `thiserror` 提供的派生宏，它替你写好“当一个正式的错误类型”需要的代码。
> - **`#[error("……")]`**：写在变体上，说明这种错误显示成什么文字。代码里的英文原样保留，意思依次是：
>     - `IPMI communication failed: {0}`：IPMI 通信失败，冒号后面是具体原因。
>     - `sensor {sensor_id:#04x} reading out of range: {value}`：编号为 `{sensor_id}` 的传感器读数超出范围，读数是 `{value}`。
>     - `GPU {gpu_id} not responding`：编号为 `{gpu_id}` 的 GPU 没有响应。
>     - `configuration invalid: {0}`：配置不合法，冒号后面是原因。
>     - `session authentication failed`：会话的身份验证失败。
>     - `command {net_fn:#04x}/{cmd:#04x} timed out`：命令超时，`{net_fn}` 和 `{cmd}` 是这条命令的两个编号。
>     - `completion code {0:#04x}`：完成码是 `{0}`。
> - **`{0}`、`{sensor_id}`、`{:#04x}`**：`{0}` 是“把装进来的第 0 个东西填在这里”；`{sensor_id}` 是“把变体里 `sensor_id` 字段的值填在这里”；`{:#04x}` 是显示格式：十六进制，前面带 `0x`，不够 4 位就在前面补 0。
> - **变体的三种样子**：`AuthFailed` 什么都不带；`Config(String)` 用小括号装一个值；`SensorRange { sensor_id: u8, value: f64 }` 像一个小结构体，每个值有名字。
> - **`#[from]`**：写在 `Ipmi(#[from] IpmiError)` 里，意思是“替我自动写好从 `IpmiError` 到 `DiagError` 的转换”。配合 `?` 使用：`?` 碰到一个装着 `IpmiError` 的 `Err`，就自动把它包成 `DiagError::Ipmi`。
> - **身份验证（authentication）、超时（timeout）、完成码（completion code）**：身份验证是证明“我是谁”；超时是等了太久没有回音；完成码是 IPMI 每条命令的回答里带的一个字节，用来说明这条命令执行得怎么样。
> - **`net_fn`、`cmd`**：IPMI 命令的两个编号（网络功能码和命令码），第 2 章用过。

```rust,ignore
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DiagError {
    #[error("IPMI communication failed: {0}")]
    Ipmi(#[from] IpmiError),

    #[error("sensor {sensor_id:#04x} reading out of range: {value}")]
    SensorRange { sensor_id: u8, value: f64 },

    #[error("GPU {gpu_id} not responding")]
    GpuTimeout { gpu_id: u32 },

    #[error("configuration invalid: {0}")]
    Config(String),
}

#[derive(Debug, Error)]
pub enum IpmiError {
    #[error("session authentication failed")]
    AuthFailed,

    #[error("command {net_fn:#04x}/{cmd:#04x} timed out")]
    Timeout { net_fn: u8, cmd: u8 },

    #[error("completion code {0:#04x}")]
    CompletionCode(u8),
}

// 调用的人必须处理每一个变体 —— 不许一声不响地吞掉：
fn run_thermal_check() -> Result<(), DiagError> {
    // 如果这里返回的是 IpmiError，它会被自动转换成 DiagError::Ipmi，
    // 靠的就是 #[from] 这个属性。
    let temp = read_cpu_temp()?;
    if temp > 105.0 {
        return Err(DiagError::SensorRange {
            sensor_id: 0x20,
            value: temp,
        });
    }
    Ok(())
}

# fn read_cpu_temp() -> Result<f64, DiagError> { Ok(42.0) }
```

**为什么说这是“构造即正确”的：**

| 没有结构化的错误 | 用 `thiserror` 枚举 |
|--------------------------|----------------------|
| `fn op() -> Result<T, String>`（错误只是一段文字） | `fn op() -> Result<T, DiagError>`（错误是枚举） |
| 调用的人只拿到一段看不出细节的文字 | 调用的人可以针对具体的变体做 `match` |
| 分不清是身份验证失败，还是超时 | `DiagError::Ipmi(IpmiError::AuthFailed)` 和 `Timeout` 一眼可辨 |
| 记一条日志，错误就被吞掉了 | `match` 强制每一种情况都处理到 |
| 新增一个错误变体 → 没人注意到 | 新增变体 → 编译器警告你还有没匹配的分支 |

**`anyhow` 和 `thiserror` 怎么选：**

| 这些时候用 `thiserror`…… | 这些时候用 `anyhow`…… |
|-----------------------|-------------------|
| 在写一个库（library）crate | 在写一个可执行程序（binary）或命令行工具（CLI） |
| 调用的人需要针对错误的变体做 `match` | 调用的人只需要记下日志，然后退出 |
| 错误类型是公开 API 的一部分 | 只是在内部传递错误 |
| `protocol_lib`、`accel_diag`、`thermal_diag` | 主程序 `diag_tool` |

> **📖 名词解释**
> - **库 crate 和二进制 crate**：库（library）crate 是写来给别人用的包；二进制（binary）crate 是能直接运行的那个程序。
> - **CLI**：Command-Line Interface，命令行界面——在黑窗口里敲命令的那种程序。
> - **API**：Application Programming Interface，应用程序接口：一个库公开给使用者的那一套函数、类型和规矩。“公开 API”就是“写出来给外人用的部分”。
> - **工作区（workspace）**：把好几个 crate 放在一个项目里一起管理，这一整个项目叫工作区。
> - **`protocol_lib`、`accel_diag`、`thermal_diag`、`diag_tool`**：书里这个诊断项目的几个 crate，前三个是库，最后一个 `diag_tool` 是主程序。

> **什么时候用：** 工作区里的每一个 crate，都应该用 `thiserror` 定义自己的错误枚举。最上层的二进制 crate 可以用 `anyhow` 把它们汇总起来。这样一来，使用库的人得到了编译期的错误处理保证，同时写主程序也照样省事。

***

### 技巧 14 —— 用 `#[must_use]` 强制“必须用掉”

先打个比方。

> **💡 生活比喻**
> 体检中心把化验单发下去以后，有的人随手一放，根本不看结果——万一张上写着“指标异常”，就这样被漏掉了。后来中心在每一张化验单上盖了一个红章：“必须查看”。到最后收单子的时候，凡是盖了章却没人翻开的，工作人员都会提醒一句：“这张还没人看。”提醒归提醒，你要是确实打算不看，也可以当面说一声“这张我有意不看”，工作人员就不再念叨了。
>
> 对应到程序里：化验单是函数返回的值；盖红章是 `#[must_use]`；工作人员的提醒，是编译器的**警告（warning）**；“当面说一声我有意不看”，是写成 `let _ = foo()`，用下划线明确告诉编译器“我知道，这是故意的”。

`#[must_use]` 属性能把“返回值被丢在一边没人理”的情况，变成编译器的警告。这是一个轻量的“构造即正确”工具，能和这本书里的每一种写法搭配使用：

> **📖 名词解释**
> - **属性（attribute）**：写在代码里、给编译器看的附加说明，用 `#[...]` 包起来。
> - **`#[must_use]`**：贴在类型或函数上的标注，意思是“这个值必须被用上”。要是有人造出了这个值却把它丢在一边，编译器就发一条警告。等号后面引号里的话，就是警告里显示的那一句。
> - **警告和错误的区别**：警告是“提醒你一下，程序照样能编译”；错误是“编译不过”。所以 `#[must_use]` 只是提醒，不是硬性拦住。
> - **`_private: ()`**：一个名叫 `_private` 的字段，类型是 `()`，什么数据都不装。`CalibrationToken` 是第 3 章讲过的零大小类型，名字前面的下划线表示“我收下了，但用不着读它”。
> - **以 `#` 开头的行**：代码里那几行以 `#` 开头的（`#   unimplemented!()`、`# pub struct Session;` 等），是为了让这段代码完整而放在这里的辅助定义，在书页上显示时会被隐藏。`unimplemented!()` 的意思是“这里还没写”，程序一运行到这里就会报错停下（panic）。

```rust,ignore
/// 一张校准令牌，必须被用掉 —— 一声不响地把它丢掉就是 bug。
#[must_use = "calibration token must be passed to calibrate(), not dropped"]
pub struct CalibrationToken {
    _private: (),
}

/// 一份诊断结果，必须被查看 —— 对失败不闻不问就是 bug。
#[must_use = "diagnostic result must be inspected for failures"]
pub struct DiagResult {
    pub passed: bool,
    pub details: String,
}

/// 返回重要值的函数也应该加上这个标注：
#[must_use = "the authenticated session must be used or explicitly closed"]
pub fn authenticate(user: &str, pass: &str) -> Result<Session, AuthError> {
    // ...
#   unimplemented!()
}
#
# pub struct Session;
# pub struct AuthError;
```

上面引号里的三句话，意思依次是：“校准令牌必须交给 `calibrate()`，不能直接丢掉”；“诊断结果必须查看有没有失败”；“通过身份验证的会话必须被用上，或者被明确地关闭”。

**编译器会告诉你的话：**

```text
warning: unused `CalibrationToken` that must be used
  --> src/main.rs:5:5
   |
5  |     CalibrationToken { _private: () };
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: calibration token must be passed to calibrate(), not dropped
```

这段警告的意思是：有一个 `CalibrationToken` 类型的值没有使用，而它是“必须被使用”的（`unused ... that must be used`）。位置在 `src/main.rs` 的第 5 行第 5 列，也就是下面标着 `^^^^` 的那一行。最后 `= note:` 后面重复的，就是你在 `#[must_use = "..."]` 里写的那句话。

**给下面这些写法加上 `#[must_use]`：**

| 写法 | 给什么加标注 | 为什么 |
|---------|-----------------|-----|
| 一次性类型（第 3 章） | `CalibrationToken`、`FusePayload` | 没用就丢掉 = 逻辑 bug |
| 能力令牌（第 4 章） | `AdminToken` | 做了身份验证，却把令牌丢在一边 |
| 类型状态里的状态切换 | `authenticate()`、`activate()` 的返回类型 | 会话建好了，却从来没用过 |
| 结果 | `DiagResult`、`SensorReading` | 失败被一声不响地吞掉 |
| RAII 句柄（技巧 12） | `IpmiSession`、`LockedGpu` | 打开了资源，却不去用 |

> **经验法则：** 如果一个值“没被用就被丢掉”**一定是** bug，就加上 `#[must_use]`。如果这种情况有时候是故意的（比如一个 `Vec`），就不要加。下划线开头的写法（`let _ = foo()`）是明确地承认“我知道”，并且让这条警告闭嘴——只要丢掉确实是故意的，这样写就没问题。

## 关键要点

1. **在边界上把哨兵值换成 `Option`** —— 解析的时候，就把那些有特殊含义的“魔法数值”换成 `Option`；编译器会强制调用的人处理 `None`。
2. **密封 trait（sealed trait）堵住了“实现”上的漏洞** —— 用一个私有的父 trait（supertrait），做到只有你自己的 crate 才能实现这个 trait。
3. **`#[non_exhaustive]` 和 `#[must_use]` 是只需一行、价值很高的标注** —— 把它们加到会不断变化的枚举上，以及“必须被用掉”的令牌上。
4. **类型状态的建造者能强制必填字段** —— 只有当所有必填的类型参数都是 `Set` 时，`finish()` 才存在。
5. **每个技巧针对的是某一类具体的 bug** —— 可以一个一个慢慢用起来；哪个技巧都不需要你把整个架构推倒重写。

---
