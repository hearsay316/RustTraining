# 实战演练——类型安全的 Redfish 服务端 🟡

> **你将学到什么：** 怎样把回应建造者的类型状态、来源可用性令牌、量纲序列化、健康状态汇总、schema 版本管理和类型化的动作分发组合起来，写出一个**不可能发出不符合 schema 的回应**的 Redfish 服务端——它正好是 [第 17 章](ch17-redfish-applied-walkthrough.md) 那次客户端实战演练的镜像。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（类型化的命令——这一章把它反过来，用在动作分发上）、[第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌——这里用它证明“数据来源可用”）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（量纲类型——这一章用在序列化这一侧）、[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（经过校验的边界——这一章把它反过来：“构造，而不是序列化”）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幻影类型——用来做 schema 版本管理）、[第 11 章](ch11-fourteen-tricks-from-the-trenches.md)（第 3 招——`#[non_exhaustive]`，第 4 招——builder 式的类型状态）、[第 17 章](ch17-redfish-applied-walkthrough.md)（客户端那一边）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **Redfish**：一种管理服务器硬件的网络协议（protocol，也就是通信双方约好的“说话规矩”）。它像浏览器访问网页那样，用网页地址加上一种叫 JSON 的数据格式，让管理员隔着网络查看和控制服务器。
> - **服务端 / 客户端（server / client）**：服务端是提供服务的程序，待在那儿等人来问；客户端是主动去问的程序。Redfish 服务端一般跑在服务器的 **BMC**（基板管理控制器）上——那是服务器主板上专门负责管理硬件的一块小芯片，哪怕操作系统关了，它也在工作。
> - **HTTP、请求、回应（request / response）**：HTTP 是浏览器和网站之间说话用的规矩。一方向另一方发出一个**请求**，意思是“我要这个地址上的东西”；另一方回一个**回应**（也叫“响应”），里面装着要的数据。这一章里，发请求的是 Redfish 客户端，给回应的是你要写的 Redfish 服务端。
> - **JSON**：一种用文字写数据的格式，像一张填好的表：每一项有名字、有值。
> - **schema**：规定“数据长什么样”的说明书：有哪些栏目，每一栏是什么类型，哪些栏目必须填。Redfish 的每一种数据都有一份 schema。“不符合 schema 的回应”，就是缺了栏目、或者栏目填错了的回应。
> - **镜像（mirror）**：镜子里那个左右相反的像。说两样东西“互为镜像”，是说它们一模一样，只是方向相反。
> - **回应建造者的类型状态（response builder type-state）**：用 builder（建造者，“先填表、后交表”的写法）加上类型状态（把“做到哪一步”写进类型里）来搭出回应。第 1 节讲的就是它。
> - **来源可用性令牌（source-availability token）**：一张“这个数据来源已经准备好了”的证明。令牌像门禁卡，程序手里带着它，才被允许做某件事（第 4 章的能力令牌）。
> - **量纲序列化（dimensional serialization）**：把数据打包发出去的时候，让带着单位的类型（量纲类型，第 6 章）继续管住单位。
> - **健康状态汇总（health rollup）**：把所有部件的健康状况合起来，取其中最差的一个，作为整体状况。
> - **schema 版本管理（schema versioning）**：schema 也分版本。用幻影类型（第 9 章）做“版本标记”，让编译器记得这份数据是哪个版本的 schema。
> - **类型化的动作分发（typed action dispatch）**：把“动作是哪一种”装进类型里，服务端照着类型，把客户端发来的动作请求交给对应的代码去处理。

## 镜像问题：把第 17 章的问题反过来问

先打个比方。

> **💡 生活比喻**
> 想一家很大的食堂。吃饭的顾客是客户端，后厨是服务端。顾客这边的危险是：端上来的菜已经坏了，他却看也不看就吃下去。后厨这边的危险是：做坏了一盘菜，还把它端了出去——而且所有顾客都默认后厨端出来的菜是能吃的。顾客吃错一盘菜，坏肚子的只有他一个；后厨做坏一锅菜，吃到它的每一个顾客都会遭殃。
>
> 对应到程序里：顾客是客户端，后厨是服务端；“看也不看就吃下去”，是相信了坏数据；“做坏了还端出去”，是发出了坏数据；那一锅菜，是服务端发给所有客户端的同一个回应。

第 17 章问的是：*“怎样正确地使用（consume）Redfish？”* 这一章问的是镜像的问题：*“怎样正确地提供（produce）Redfish？”*

在客户端这一侧，危险在于**相信**了坏数据。在服务端这一侧，危险在于**发出**了坏数据——而且整个机群里的每一个客户端，都相信你发出去的东西。

> **📖 名词解释**
> - **机群（fleet）**：一家公司（或者一个机房）管着的一大群服务器。

单是 `GET /redfish/v1/Systems/1` 这一个请求的回应，就得把好几个来源的数据合在一起：

```mermaid
flowchart LR
    subgraph Sources
        SMBIOS["SMBIOS<br/>Type 1、Type 17"]
        SDR["IPMI 传感器<br/>（SDR + 读数）"]
        SEL["IPMI SEL<br/>（严重事件）"]
        PCIe["PCIe 配置空间"]
        FW["固件<br/>版本表"]
        PWR["电源状态<br/>寄存器"]
    end

    subgraph Server["Redfish 服务端"]
        Handler["GET 请求的处理函数"]
        Builder["ComputerSystem<br/>建造者"]
    end

    SMBIOS -->|"名称、UUID、序列号"| Handler
    SDR -->|"温度、风扇"| Handler
    SEL -->|"健康状态升级"| Handler
    PCIe -->|"设备链接"| Handler
    FW -->|"BIOS 版本"| Handler
    PWR -->|"PowerState（电源状态）"| Handler
    Handler --> Builder
    Builder -->|".build()"| JSON["符合 schema 的<br/>JSON 回应"]

    style JSON fill:#c8e6c9,color:#000
    style Builder fill:#e1f5fe,color:#000
```

看图的方法：

- 这是一张流程图（flowchart），第一行的 `LR` 表示“从左往右画”。
- 左边的大框 `Sources` 是“数据来源”，里面的六个小框是六个来源。右边的大框是 Redfish 服务端，里面的两个小框，一个是处理 `GET` 请求的处理函数（`Handler`），一个是 `ComputerSystem` 的建造者（`Builder`）。
- 带字的箭头，写着“这个来源交出去的是什么数据”。从上往下依次是：SMBIOS 交出名称、UUID 和序列号；IPMI 传感器交出温度和风扇；IPMI SEL 交出“健康状态要升级”的消息；PCIe 配置空间交出设备链接；固件版本表交出 BIOS 版本；电源状态寄存器交出电源状态（`PowerState`）。
- 六路数据都汇到处理函数，处理函数再把东西交给建造者。建造者调用 `.build()`，产出一份符合 schema 的 JSON 回应。

> **📖 名词解释**
> - **`GET /redfish/v1/Systems/1`**：一次 HTTP 请求。`GET` 是 HTTP 请求的一种，意思是“我只是来读数据的”；`/redfish/v1/Systems/1` 是服务端上的一个地址，像网页地址一样，指明要的是 `Systems` 下面编号为 1 的那个系统。
> - **处理函数（handler）**：专门负责回应某个地址上请求的那段代码。服务端按地址把请求转给对应的处理函数，这件工作叫路由（routing）。
> - **`ComputerSystem`**：Redfish 里描述“一台电脑”的那一种资源，这里说的就是一台服务器整机。
> - **UUID、序列号（Serial）**：UUID 是一串几乎不可能重复的编号，像这台机器的身份证号；序列号是厂商给每台机器编的号。
> - **SMBIOS、Type 1、Type 17**：SMBIOS 是主板固件留下的一张硬件清单表，按类型编号，每类一种。Type 1 是“系统信息”这一类，厂商、产品名、UUID、序列号都在里面；Type 17 是内存设备。
> - **IPMI、SDR、SEL**：IPMI 是服务器上一套远程监控和管理硬件的标准接口。SDR（传感器数据记录）是传感器的登记卡，readings 是传感器的读数。SEL（系统事件日志）是硬件出事时记下的流水账，critical events 是其中的严重事件。
> - **PCIe 配置空间、寄存器**：PCIe 是把各种设备连到主板上的高速接口标准；配置空间是每块 PCIe 设备对外公开的一小块“登记栏”。寄存器是硬件上能读、能写的小格子；电源状态寄存器里记着这台机器现在的电源状态。
> - **固件、固件版本表、BIOS**：固件（firmware）是藏在硬件设备里的软件。图里的固件版本表（Firmware Version Table）记着各份固件的版本号。BIOS 是主板上的固件，开机时最先运行，负责把硬件认一遍，再交给操作系统。
> - **遥测（telemetry）**：设备报上来的测量数据，比如温度、风扇转速、耗电量。

再看一个比方。

> **💡 生活比喻**
> 把服务端想成前台的一位抄表员。有人来要一份“1 号系统的档案”，他就打开六个柜子（六个数据来源），把要的资料一格一格抄到一张大表上。表上哪些格子必须填，只记在他脑子里，表本身不会提醒他。抄完了，他只能**指望**一格都没漏。要是漏了一格，交出去的就是一张不合格的表。要是把“摄氏度”那一格抄成了没换算过的原始数字，拿到这张表的人都会照着错的数做事。
>
> 对应到程序里：抄表员是处理函数；六个柜子是六个子系统；那张大表是一棵 JSON 树；“一格一格抄”是调用 `json_object_set()`；“必须填的格子”是 schema 规定的必填字段。

用 C 语言来写，情况就是这样：这是一个 500 行的处理函数，它要去调用六个子系统，用 `json_object_set()` 手工搭出一棵 JSON 树，然后**指望**每个必填字段都填上了。漏了一个？这个回应就违反了 Redfish 的 schema。单位弄错了？所有客户端看到的都是错误的遥测数据。

```c
// C 语言——手工拼装的问题
json_t *get_computer_system(const char *id) {
    json_t *obj = json_object();
    json_object_set_new(obj, "@odata.type",
        json_string("#ComputerSystem.v1_13_0.ComputerSystem"));

    // 🐛 忘了设置 "Name"——schema 规定必须有它
    // 🐛 忘了设置 "UUID"——schema 规定必须有它

    smbios_type1_t *t1 = smbios_get_type1();
    if (t1) {
        json_object_set_new(obj, "Manufacturer",
            json_string(t1->manufacturer));
    }

    json_object_set_new(obj, "PowerState",
        json_string(get_power_state()));  // 至少这一项总是拿得到

    // 🐛 读数是 ADC 的原始计数，不是摄氏度——没有哪个类型能拦住这个错
    double cpu_temp = read_sensor(SENSOR_CPU_TEMP);
    // 这个数最后会被放进别处某个 Thermal 回应里……
    // 但没有任何东西在类型层面把它和“摄氏度”绑在一起

    // 🐛 健康状态是手工算出来的——忘了把电源（PSU）的状态算进去
    json_object_set_new(obj, "Status",
        build_status("Enabled", "OK")); // 本该是 "Critical"——电源正在出故障

    return obj; // 缺了 2 个必填字段，健康状态是错的，单位还是原始计数
}
```

一个处理函数里就有四个 bug（漏了 `Name`、漏了 `UUID`、温度的单位错了、健康状态算错了）。在客户端那一侧，每个 bug 只影响**一个**客户端。在服务端这一侧，每个 bug 影响的是**每一个**来查询这台 BMC 的客户端。

> **📖 名词解释**
> - **必填字段（required field）**：schema 规定必须有的栏目。
> - **子系统（subsystem）**：BMC 里各管一摊的零件，比如管 SMBIOS 表的、管传感器的。
> - **JSON 树**：JSON 数据可以一层套一层，像一棵倒过来的树：最上面是整个对象，往下是各个字段，有的字段自己又是一个小对象。代码里的 `json_object()` 造出一个空对象，`json_string(...)` 造出一段文字，`json_object_set_new(...)` 把一个字段放进对象。正文说的 `json_object_set()`，指的就是这类函数。
> - **`@odata.type`**：Redfish 回应里的一栏，写明“这是哪一种资源、哪个版本”。`#ComputerSystem.v1_13_0.ComputerSystem` 的意思就是：资源种类是 `ComputerSystem`，schema 版本是 1.13.0。
> - **ADC（模数转换器）**：把电压的高低变成一个整数的零件。传感器先把温度变成电压，ADC 再把电压变成“原始计数”（raw counts），也就是一个还没换算成摄氏度的整数。
> - **PSU（power supply unit，电源）**：机箱里负责给各个部件供电的部件。
> - **Thermal**：Redfish 里的另一种资源，装的是温度方面的数据。

---

## 第 1 节——回应建造者的类型状态：“构造，而不是序列化”（把第 7 章反过来用）

先打个比方。

> **💡 生活比喻**
> 学校收一张报名表，表上有四个必填栏：姓名、学号、班级、照片。交表窗口只收一种表：四栏都填好，而且每一栏旁边都贴着“已填”标签。这种表有个奇怪的性质：它不是一张普通的纸。你每填好一栏，手里的表就换成另一张，新的那张多一个“已填”标签。你要是只填了三栏就去找交表窗口，是找不到的——那个窗口只对着贴齐了四个标签的表开放。漏填的人不是“交了被退回”，而是连“交”这个动作都做不了。表上另外还有几栏选填栏，比如联系电话，什么时候填都行，不影响交表。
>
> 对应到程序里：报名表是建造者 `ComputerSystemBuilder`；四个必填栏是名称（`Name`）、`UUID`、电源状态（`PowerState`）和状态（`Status`）；“已填”标签是类型 `HasField`，“还没填”是类型 `MissingField`；每填一栏换一张表，是每调用一个设置方法，建造者的类型就变一次；交表窗口是 `.build()`；选填栏是可选字段。

第 7 章教的是“解析，而不是验证”：对进来的数据只校验一次，然后把“校验过”这个证明装在类型里带着走。服务端这一侧的镜像是“**构造，而不是序列化**”：要发出去的回应，是通过一个建造者搭出来的；这个建造者设了一道闸门，只有所有必填字段都到位，`.build()` 才放行。

> **📖 名词解释**
> - **建造者（builder）**：一种“先填表、后交表”的写法。先造一个半成品，再一项一项地设置，最后一步才造出真正要用的东西。
> - **类型状态（type-state）**：把“现在做到哪一步”写进类型里，于是不该做的操作连写都写不出来（第 5 章和第 11 章第 4 招讲过）。
> - **序列化（serialize）**：把东西打包成文字或字节，方便保存和运输（第 2 章叫“打包”）。这里是把 Rust 里的结构体变成要发出去的 JSON 文字。
> - **进来的 / 出去的（inbound / outbound）**：进来的数据是客户端发给服务端的；出去的数据是服务端发给客户端的。
> - **类型参数（type parameter）**：泛型模板里的“空格”，用的时候把具体类型填进去。`ComputerSystemBuilder<Name, Uuid, PowerState, Status>` 尖括号里的四个就是类型参数，这里它们被当作四个“标签位”来用。
> - **`PhantomData`**：做幻影类型用的小工具（第 9 章讲过）：它本身一个字节都不存，只让编译器“看”到类型参数。
> - **`serde_json::json!`、`serde_json::Value`、`serde_json::to_value`**：`json!` 是一个宏（会写代码的代码），让你照着 JSON 的样子直接写出一个 JSON 值；`Value` 是“任意一个 JSON 值”的类型；`to_value(...)` 把一个结构体打包成这样的值。
> - **`#[serde(rename = "...")]`**：第 2 章讲过，它告诉 serde 这个 Rust 字段在 JSON 里叫什么名字。`skip_serializing_if = "Option::is_none"` 的意思是：这个字段是 `None` 时，干脆不写进 JSON。
> - **`.unwrap()` 和 `.expect("...")`**：盒子里有东西就取出来；是 `None` 就让程序崩溃。`.expect` 只是崩溃时多说一句你写的话。`?` 则是出了错就把错误交给调用者去处理。
> - **`.into()`**：把一个值转换成需要的那种类型。`"PowerEdge R750".into()` 就是把这段文字转成 `String`。
> - **代码里的几个枚举**：`PowerStateValue` 是电源状态：开机（`On`）、关机（`Off`）、正在开机（`PoweringOn`）、正在关机（`PoweringOff`）。`StatusState` 是资源当前的状态：已启用（`Enabled`）、已禁用（`Disabled`）、不在位（`Absent`）、待机离线（`StandbyOffline`）、正在启动（`Starting`）。`HealthValue` 是健康等级：正常（`OK`）、警告（`Warning`）、严重（`Critical`）。`ResourceStatus` 把它们合在一起，组成回应里的 `Status` 一栏，里面有三栏：`State`、`Health` 和 `HealthRollup`（汇总健康）。

下面这段代码很长，但结构很简单，每一段的开头都有一行用横线围起来的分隔注释。先定义两个标签类型（`HasField` 和 `MissingField`）和建造者本身；然后是构造函数 `new()`，它给出的建造者，四个必填项全是 `MissingField`；接着是四个必填字段的设置方法，每一个只把一个类型参数从 `MissingField` 换成 `HasField`；再往后是可选字段的设置方法，什么状态下都能调用；最后是 `.build()`，它只存在于四个位置都是 `HasField` 的建造者上。代码末尾用注释写了两个调用的例子：一个能编译，一个编译报错。

```rust,ignore
use std::marker::PhantomData;

// ──── 在类型层面跟踪字段 ────

pub struct HasField;
pub struct MissingField;

// ──── 回应建造者 ────

/// 用来搭建 ComputerSystem 这种 Redfish 资源的建造者。
/// 类型参数记录着哪些必填（REQUIRED）字段已经提供了。
/// 可选字段不需要在类型层面跟踪。
pub struct ComputerSystemBuilder<Name, Uuid, PowerState, Status> {
    // 必填字段——在类型层面跟踪
    name: Option<String>,
    uuid: Option<String>,
    power_state: Option<PowerStateValue>,
    status: Option<ResourceStatus>,
    // 可选字段——不跟踪（随时都能设置）
    manufacturer: Option<String>,
    model: Option<String>,
    serial_number: Option<String>,
    bios_version: Option<String>,
    processor_summary: Option<ProcessorSummary>,
    memory_summary: Option<MemorySummary>,
    _markers: PhantomData<(Name, Uuid, PowerState, Status)>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub enum PowerStateValue { On, Off, PoweringOn, PoweringOff }

#[derive(Debug, Clone, serde::Serialize)]
pub struct ResourceStatus {
    #[serde(rename = "State")]
    pub state: StatusState,
    #[serde(rename = "Health")]
    pub health: HealthValue,
    #[serde(rename = "HealthRollup", skip_serializing_if = "Option::is_none")]
    pub health_rollup: Option<HealthValue>,
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
pub enum StatusState { Enabled, Disabled, Absent, StandbyOffline, Starting }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub enum HealthValue { OK, Warning, Critical }

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProcessorSummary {
    #[serde(rename = "Count")]
    pub count: u32,
    #[serde(rename = "Status")]
    pub status: ResourceStatus,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MemorySummary {
    #[serde(rename = "TotalSystemMemoryGiB")]
    pub total_gib: f64,
    #[serde(rename = "Status")]
    pub status: ResourceStatus,
}

// ──── 构造函数：所有字段一开始都是 MissingField ────

impl ComputerSystemBuilder<MissingField, MissingField, MissingField, MissingField> {
    pub fn new() -> Self {
        ComputerSystemBuilder {
            name: None, uuid: None, power_state: None, status: None,
            manufacturer: None, model: None, serial_number: None,
            bios_version: None, processor_summary: None, memory_summary: None,
            _markers: PhantomData,
        }
    }
}

// ──── 必填字段的设置方法——每一个只改动一个类型参数 ────

impl<U, P, S> ComputerSystemBuilder<MissingField, U, P, S> {
    pub fn name(self, name: String) -> ComputerSystemBuilder<HasField, U, P, S> {
        ComputerSystemBuilder {
            name: Some(name), uuid: self.uuid,
            power_state: self.power_state, status: self.status,
            manufacturer: self.manufacturer, model: self.model,
            serial_number: self.serial_number, bios_version: self.bios_version,
            processor_summary: self.processor_summary,
            memory_summary: self.memory_summary, _markers: PhantomData,
        }
    }
}

impl<N, P, S> ComputerSystemBuilder<N, MissingField, P, S> {
    pub fn uuid(self, uuid: String) -> ComputerSystemBuilder<N, HasField, P, S> {
        ComputerSystemBuilder {
            name: self.name, uuid: Some(uuid),
            power_state: self.power_state, status: self.status,
            manufacturer: self.manufacturer, model: self.model,
            serial_number: self.serial_number, bios_version: self.bios_version,
            processor_summary: self.processor_summary,
            memory_summary: self.memory_summary, _markers: PhantomData,
        }
    }
}

impl<N, U, S> ComputerSystemBuilder<N, U, MissingField, S> {
    pub fn power_state(self, ps: PowerStateValue)
        -> ComputerSystemBuilder<N, U, HasField, S>
    {
        ComputerSystemBuilder {
            name: self.name, uuid: self.uuid,
            power_state: Some(ps), status: self.status,
            manufacturer: self.manufacturer, model: self.model,
            serial_number: self.serial_number, bios_version: self.bios_version,
            processor_summary: self.processor_summary,
            memory_summary: self.memory_summary, _markers: PhantomData,
        }
    }
}

impl<N, U, P> ComputerSystemBuilder<N, U, P, MissingField> {
    pub fn status(self, status: ResourceStatus)
        -> ComputerSystemBuilder<N, U, P, HasField>
    {
        ComputerSystemBuilder {
            name: self.name, uuid: self.uuid,
            power_state: self.power_state, status: Some(status),
            manufacturer: self.manufacturer, model: self.model,
            serial_number: self.serial_number, bios_version: self.bios_version,
            processor_summary: self.processor_summary,
            memory_summary: self.memory_summary, _markers: PhantomData,
        }
    }
}

// ──── 可选字段的设置方法——在任何状态下都能调用 ────

impl<N, U, P, S> ComputerSystemBuilder<N, U, P, S> {
    pub fn manufacturer(mut self, m: String) -> Self {
        self.manufacturer = Some(m); self
    }
    pub fn model(mut self, m: String) -> Self {
        self.model = Some(m); self
    }
    pub fn serial_number(mut self, s: String) -> Self {
        self.serial_number = Some(s); self
    }
    pub fn bios_version(mut self, v: String) -> Self {
        self.bios_version = Some(v); self
    }
    pub fn processor_summary(mut self, ps: ProcessorSummary) -> Self {
        self.processor_summary = Some(ps); self
    }
    pub fn memory_summary(mut self, ms: MemorySummary) -> Self {
        self.memory_summary = Some(ms); self
    }
}

// ──── 只有当所有必填字段都是 HasField 时，.build() 才存在 ────

impl ComputerSystemBuilder<HasField, HasField, HasField, HasField> {
    pub fn build(self, id: &str) -> serde_json::Value {
        let mut obj = serde_json::json!({
            "@odata.id": format!("/redfish/v1/Systems/{id}"),
            "@odata.type": "#ComputerSystem.v1_13_0.ComputerSystem",
            "Id": id,
            // 类型状态保证这几个都是 Some——在这里用 .unwrap() 是安全的。
            // 在正式项目里，更推荐 .expect("guaranteed by type state")。
            "Name": self.name.unwrap(),
            "UUID": self.uuid.unwrap(),
            "PowerState": self.power_state.unwrap(),
            "Status": self.status.unwrap(),
        });

        // 可选字段——有才会写进去
        if let Some(m) = self.manufacturer {
            obj["Manufacturer"] = serde_json::json!(m);
        }
        if let Some(m) = self.model {
            obj["Model"] = serde_json::json!(m);
        }
        if let Some(s) = self.serial_number {
            obj["SerialNumber"] = serde_json::json!(s);
        }
        if let Some(v) = self.bios_version {
            obj["BiosVersion"] = serde_json::json!(v);
        }
        // 注意：为了写得简短，这里对 to_value() 用了 .unwrap()。
        // 正式项目的代码应该用 `?` 把序列化错误传出去。
        if let Some(ps) = self.processor_summary {
            obj["ProcessorSummary"] = serde_json::to_value(ps).unwrap();
        }
        if let Some(ms) = self.memory_summary {
            obj["MemorySummary"] = serde_json::to_value(ms).unwrap();
        }

        obj
    }
}

//
// ── 编译器强制要求“填完整” ──
//
// ✅ 所有必填字段都设置了——.build() 可以调用：
// ComputerSystemBuilder::new()
//     .name("PowerEdge R750".into())
//     .uuid("4c4c4544-...".into())
//     .power_state(PowerStateValue::On)
//     .status(ResourceStatus { ... })
//     .manufacturer("Dell".into())        // 可选字段——写上也行
//     .build("1")
//
// ❌ 漏了 "Name"——编译报错：
// ComputerSystemBuilder::new()
//     .uuid("4c4c4544-...".into())
//     .power_state(PowerStateValue::On)
//     .status(ResourceStatus { ... })
//     .build("1")
//   ERROR: method `build` not found for
//   `ComputerSystemBuilder<MissingField, HasField, HasField, HasField>`
```

**消灭掉的 bug 类型：** 不符合 schema 的回应。处理函数根本没有办法在缺少任何一个必填字段的情况下，把一个 `ComputerSystem` 序列化出去。编译器的报错信息甚至会告诉你缺的是*哪一个*字段——它就写在类型参数里：`Name` 那个位置上是 `MissingField`。

代码末尾的注释里，以 `ERROR:` 开头的那两行是编译器的原话，意思是：在 `ComputerSystemBuilder<MissingField, HasField, HasField, HasField>` 这个类型上找不到 `build` 方法。

为什么这样就不会漏填？关键在于每个方法写在了哪个 `impl` 块里。以 `.name()` 为例，它写在 `impl<U, P, S> ComputerSystemBuilder<MissingField, U, P, S>` 里，意思是：只有 `Name` 位置还是 `MissingField` 的建造者，才调得到 `.name()`；它交回来的建造者，`Name` 位置已经换成了 `HasField`。而 `.build()` 只写在 `impl ComputerSystemBuilder<HasField, HasField, HasField, HasField>` 里。所以编译器要做的检查很简单：你想调用 `.build()`，它就看一眼你手上的建造者类型，四个位置是不是都是 `HasField`。不是，就拒绝编译。

---

## 第 2 节——来源可用性令牌（第 4 章的能力令牌，这次换个新用法）

先打个比方。

> **💡 生活比喻**
> 一个办事大厅里有好几个资料窗口：一个管硬件清单，一个管传感器读数，一个管事件日志。每天早上，各个窗口要先把自家的资料整理好，才在窗口上挂出一张盖章的回执：“本窗口资料已备好，核对无误。”
>
> 回执不是想有就有的。窗口没整理好，就不发；而且只有这个窗口自己能发，别人仿造不出来。所以各个窗口的回执是**各自独立**的：硬件清单窗口备好了，不代表传感器窗口也备好了。
>
> 填表员的规矩是：**想用哪个窗口的资料，就得先出示那个窗口的回执。** 拿不出回执，那个窗口的资料就不许用。可表上这几栏又不能空着，怎么办？走另一条路：在栏里填上事先定好的安全写法，比如“未知”。
>
> 对应到程序里：窗口是一个个子系统，也就是一个个数据来源；早上整理资料，是初始化；回执是证明令牌（proof token），比如 `SmbiosReady`；出示回执才许用，是“往建造者里填数据的函数，参数里必须带上令牌”；填“未知”的那条路，叫兜底（fallback）。

第 4 章和第 17 章里，能力令牌证明的是**授权（authorization）**——“允许调用的人做这件事”。在服务端这一侧，同一套模式证明的是**可用性（availability）**——“这个数据来源已经成功地初始化了”。

BMC 要查询的每一个子系统，都可能失败，而且是各失败各的、互不相干。SMBIOS 表可能是损坏的。传感器子系统可能还在初始化。PCIe 总线扫描可能已经超时。把每一种情况都做成一个证明令牌：

> **📖 名词解释**
> - **授权 / 可用性（authorization / availability）**：授权管的是“有没有资格做”，可用性管的是“东西在不在、能不能用”。两件事看着不一样，用的却是同一种工具：一张拿在手里的令牌。
> - **证明令牌（proof token）**：一张“某件事确实做成了”的证明。它和第 4 章的能力令牌是同一种东西：一个什么都不装的小类型（零大小类型）。只有做成那件事的代码才造得出它，所以手里有它，就说明那件事做成了。
> - **初始化（initialize）**：子系统开始干活之前的准备：把表读进来，把设备认一遍。准备好了，才谈得上用它。
> - **损坏（corrupt）**：数据坏了，读出来的内容是错的。
> - **超时（time out）**：等得太久，不想再等了，只好放弃。PCIe 总线扫描，就是把接在 PCIe 总线上的设备一个一个找出来；这件事也可能等来等去等不到结果。

下面这段代码从上往下分三段。第一段是四个证明令牌：`SmbiosReady`、`SensorsReady`、`PcieReady`、`SelReady`，每个都只带一个 `_private` 字段。第二段在分隔注释“数据来源的初始化”下面，是三种真正要用的数据：SMBIOS 表、传感器缓存、SEL 摘要。第三段是三个初始化函数，每一个交回来的都是**一对东西**：一张令牌，加上一份数据。

> **📖 名词解释**
> - **`_private: ()`**：第 4 章讲过的写法。`()` 是“什么都不装”的类型，所以令牌在运行时占 0 个字节；字段没标 `pub`，是私有的，所以模块外面的人造不出这个令牌。
> - **`SmbiosTables`**：从 SMBIOS 表里读出来的四样东西：产品名（`product_name`）、厂商（`manufacturer`）、序列号（`serial_number`）和 UUID。
> - **`SensorCache`（传感器缓存）**：缓存（cache）是把读到的数据先存一份、留着备用的地方。这里存着 CPU 温度（`cpu_temp`）、进风口温度（`inlet_temp`）、各个风扇的读数（`fan_readings`：风扇名 + 转速），还有各个电源的功率（`psu_power`：电源名 + 瓦特数）。
> - **`Celsius`、`Rpm`、`Watts`**：第 6 章的量纲类型，也就是给数字贴上单位标签的新类型包装（newtype）：摄氏度、转每分（RPM）、瓦特。类型不同，就不能互相顶替。
> - **`TypedSelSummary`**：第 7 章搭出来的 SEL 摘要：一共多少条记录（`total_entries`），再加上七个子系统各自的健康等级（`HealthValue`，第 1 节讲过：`OK`、`Warning`、`Critical`）。
> - **`Option<(SmbiosReady, SmbiosTables)>`**：一个盒子，里面要么装着一对东西——令牌和数据，要么什么都没有（`None`）。圆括号把几个值捆成一份的写法，叫元组（tuple）。三个初始化函数交回来的都是这种“令牌 + 数据”的对。
> - **入口点（entry point）**：SMBIOS 表在内存里的“目录入口”。先找到它，才能顺着找到后面一张张的表。
> - **SDR 仓库（SDR repository）**：存放传感器登记卡（第 1 节讲过 SDR）的地方。“初始化 SDR 仓库”，就是把这些登记卡准备好。
> - **`Some(...)` / `None`**：盒子“有”和“没有”两种情况。这一段示例代码里，三个初始化函数都直接交回 `Some`，里面的数据是写死的示例值；注释里写了正式产品里真正该做的事，以及什么时候该交回 `None`。

```rust,ignore
/// 证明 SMBIOS 表已经成功地解析过。
/// 只有 SMBIOS 的初始化函数才造得出它。
pub struct SmbiosReady {
    _private: (),
}

/// 证明 IPMI 传感器子系统能应答。
pub struct SensorsReady {
    _private: (),
}

/// 证明 PCIe 总线扫描已经完成。
pub struct PcieReady {
    _private: (),
}

/// 证明 SEL 已经成功地读过。
pub struct SelReady {
    _private: (),
}

// ──── 数据来源的初始化 ────

pub struct SmbiosTables {
    pub product_name: String,
    pub manufacturer: String,
    pub serial_number: String,
    pub uuid: String,
}

pub struct SensorCache {
    pub cpu_temp: Celsius,
    pub inlet_temp: Celsius,
    pub fan_readings: Vec<(String, Rpm)>,
    pub psu_power: Vec<(String, Watts)>,
}

/// 内容丰富的 SEL 摘要 —— 每个子系统各自的健康状态，由带类型的事件推导出来。
/// 由第 7 章 SEL 那一节的使用方流水线搭出来。
/// 用带类型的精细程度，替掉了有损的 `has_critical_events: bool`。
pub struct TypedSelSummary {
    pub total_entries: u32,
    pub processor_health: HealthValue,
    pub memory_health: HealthValue,
    pub power_health: HealthValue,
    pub thermal_health: HealthValue,
    pub fan_health: HealthValue,
    pub storage_health: HealthValue,
    pub security_health: HealthValue,
}

pub fn init_smbios() -> Option<(SmbiosReady, SmbiosTables)> {
    // 读取 SMBIOS 入口点，解析各个表……
    // 表不存在或者已经损坏时，返回 None
    Some((
        SmbiosReady { _private: () },
        SmbiosTables {
            product_name: "PowerEdge R750".into(),
            manufacturer: "Dell Inc.".into(),
            serial_number: "SVC1234567".into(),
            uuid: "4c4c4544-004d-5610-804c-b2c04f435031".into(),
        },
    ))
}

pub fn init_sensors() -> Option<(SensorsReady, SensorCache)> {
    // 初始化 SDR 仓库，读出所有传感器……
    // IPMI 子系统没有应答时，返回 None
    Some((
        SensorsReady { _private: () },
        SensorCache {
            cpu_temp: Celsius(68.0),
            inlet_temp: Celsius(24.0),
            fan_readings: vec![
                ("Fan1".into(), Rpm(8400)),
                ("Fan2".into(), Rpm(8200)),
            ],
            psu_power: vec![
                ("PSU1".into(), Watts(285.0)),
                ("PSU2".into(), Watts(290.0)),
            ],
        },
    ))
}

pub fn init_sel() -> Option<(SelReady, TypedSelSummary)> {
    // 正式产品里要做的：读出 SEL 条目，用第 7 章的 TryFrom 解析，
    // 用 classify_event_health() 分类，用 summarize_sel() 汇总。
    Some((
        SelReady { _private: () },
        TypedSelSummary {
            total_entries: 42,
            processor_health: HealthValue::OK,
            memory_health: HealthValue::OK,
            power_health: HealthValue::OK,
            thermal_health: HealthValue::OK,
            fan_health: HealthValue::OK,
            storage_health: HealthValue::OK,
            security_health: HealthValue::OK,
        },
    ))
}
```

现在，凡是“从某个数据来源往建造者的字段里填数据”的函数，都**必须带上对应的证明令牌**：

下面是两个函数，一正一备。不用逐行看代码，只看它们开头的签名就分得清：第一个函数收三个参数——建造者、证明、数据；第二个函数只收一个——建造者。

```rust,ignore
/// 填上来自 SMBIOS 的几个字段。要求出示“SMBIOS 可用”的证明。
fn populate_from_smbios<P, S>(
    builder: ComputerSystemBuilder<MissingField, MissingField, P, S>,
    _proof: &SmbiosReady,
    tables: &SmbiosTables,
) -> ComputerSystemBuilder<HasField, HasField, P, S> {
    builder
        .name(tables.product_name.clone())
        .uuid(tables.uuid.clone())
        .manufacturer(tables.manufacturer.clone())
        .serial_number(tables.serial_number.clone())
}

/// SMBIOS 不可用时的兜底办法 —— 用安全的默认值
/// 把必填字段填上。
fn populate_smbios_fallback<P, S>(
    builder: ComputerSystemBuilder<MissingField, MissingField, P, S>,
) -> ComputerSystemBuilder<HasField, HasField, P, S> {
    builder
        .name("Unknown System".into())
        .uuid("00000000-0000-0000-0000-000000000000".into())
}
```

> **📖 名词解释**
> - **签名（signature）**：函数开头那几行，写明函数叫什么、要收哪些参数、每个参数是什么类型、交回来的是什么类型。
> - **`_proof: &SmbiosReady`**：那个“必须出示的回执”。`&` 表示只是借看一下，用完就还；名字前面的下划线表示：函数用不着令牌里的任何东西，只是要你出示它。
> - **类型参数 `P` 和 `S`**：第 1 节讲过，建造者尖括号里有四个类型参数，被当作四个“标签位”，顺序是 `Name`、`Uuid`、`PowerState`、`Status`。这两个函数不碰后两个位置，所以用 `P`、`S` 两个字母代表“原来是什么，交回去还是什么”；它们只把前两个位置从 `MissingField` 换成 `HasField`。
> - **兜底（fallback）**：正路走不通时备用的那条路。`populate_smbios_fallback` 就是兜底函数：拿不到 SMBIOS 数据时，由它来填 `Name` 和 `UUID`。
> - **默认值（default value）**：没有真实数据时，事先定好填上去的值。这里的两个默认值是 `"Unknown System"`（未知系统）和一串全是 0 的 UUID。“安全”的意思是：看的人一眼就知道这不是真实数据，而必填字段也没有空着。

处理函数按照“手头有哪些令牌可用”来决定走哪一条路：

`build_computer_system` 用 `match` 把情况分成两种：SMBIOS 那一对东西在（`Some`），或者不在（`None`）。函数开头先调用 `.power_state()` 和 `.status()`，把第 1 节讲过的另外两个必填项填上，这时建造者后两个标签位已经是 `HasField`；还差的前两个（`Name` 和 `UUID`），交给 `match` 里的两条路去填。

```rust,ignore
fn build_computer_system(
    smbios: &Option<(SmbiosReady, SmbiosTables)>,
    power_state: PowerStateValue,
    health: ResourceStatus,
) -> serde_json::Value {
    let builder = ComputerSystemBuilder::new()
        .power_state(power_state)
        .status(health);

    let builder = match smbios {
        Some((proof, tables)) => populate_from_smbios(builder, proof, tables),
        None => populate_smbios_fallback(builder),
    };

    // 两条路都会让 Name 和 UUID 两个位置变成 HasField。
    // 不管走哪条路，都能调用 .build()。
    builder.build("1")
}
```

> **📖 名词解释**
> - **`match` 与穷尽（exhaustive）**：`match` 是“分情况处理”的写法。Rust 规定，`match` 必须把每一种情况都写到，一种都不能漏，这叫穷尽。`Option` 只有 `Some`（有）和 `None`（没有）两种情况，所以这里的 `match` 必须把两条路都写出来。
> - **`Some((proof, tables))`**：把盒子里那一对东西借过来用：令牌叫 `proof`，数据叫 `tables`。这两个名字，只在这一支里有效。

**消灭掉的 bug 类型：** 去调用一个初始化失败的子系统。SMBIOS 要是没解析成功，你手里就不会有 `SmbiosReady` 令牌——编译器逼着你走兜底那条路。再也没有那种“可能忘了写”的运行时判断 `if (smbios != NULL)` 了。

为什么说编译器逼得了你？靠的是 `match` 的两条规矩。第一条，两支必须都写（穷尽）。第二条，每一支交出来的类型必须一样。`Some` 那一支调用了 `populate_from_smbios`，交出来的建造者前两个位置是 `HasField`。`None` 那一支得交出一模一样的类型，可它手里没有令牌，`populate_from_smbios` 调不了。剩下的路只有一条：调用兜底函数。谁要是把这一支空着不写，或者随手交出一个还带着 `MissingField` 的建造者，编译都过不了。

### 把来源令牌和能力混入结合起来（第 8 章）

再看一个比方。

> **💡 生活比喻**
> 还是第 8 章那间烘焙教室：每个操作台有自己的配料架，墙上备着几张“做法卡”。这里把贴在配料格上的标签换成三种数据：“这格是 SMBIOS 数据”“这格是传感器数据”“这格是 SEL 摘要”。
>
> 墙上多了两张做法卡，开头写着各自要的配料：
>
> - “填身份信息”卡：要 SMBIOS 数据。
> - “算健康状态汇总”卡：要传感器数据 + SEL 摘要。
>
> 规矩和第 8 章一样：**哪个操作台把一张做法卡要的配料凑齐了，这张卡就自动贴到那个操作台上**，不用再学，也不用再抄。配料差一样，卡就贴不上去。一个只摆着传感器数据的操作台，是想找也找不到“算健康状态汇总”那张卡的。
>
> 对应到程序里：操作台是具体的处理函数类型，比如 `FullPlatformHandler`；贴了标签的配料格是配料 trait（`HasSmbios`、`HasSensors`、`HasSel`）；做法卡是混入 trait（`IdentityMixin`、`HealthMixin`）；“凑齐了就自动贴上去”的规矩，是 blanket 实现。

服务端要提供的 Redfish 资源有好几种（`ComputerSystem`、`Chassis`、`Manager`、`Thermal`、`Power`）。这样一来，“从数据来源往建造者里填字段”的那段逻辑，就会在各个处理函数里重复出现。第 8 章的 **混入（mixin）** 模式能消掉这种重复。你只要声明一个处理函数手头有哪些数据来源，blanket 实现就会自动把填充数据的方法提供给它：

下面这段代码从上往下分四段。第一段是三张配料清单（三个 trait），每张只规定一个方法：把那一格数据借出去给别人用。第二段是两张做法卡（两个混入 trait），做法已经写在卡上；每张卡后面紧跟着一条 blanket 实现。第三段是一个具体的处理函数类型 `FullPlatformHandler`：它用三个字段存住三格数据，又给三张配料清单各写了一份实现，意思是“这三格我都有”。第四段是代码末尾的注释，写明了它自动得到什么，缺配料的操作台又得不到什么。

> **📖 名词解释**
> - **`ComputerSystem`、`Chassis`、`Manager`、`Thermal`、`Power`**：Redfish 里的五种资源，服务端各要有一个处理函数去回应。`ComputerSystem` 是整机（第 1 节讲过）；`Chassis` 是机箱；`Manager` 是管理者，也就是 BMC 这样的管理控制器；`Thermal` 是散热，装温度和风扇的数据；`Power` 是供电。
> - **这一节的“处理函数”**：前面说的处理函数，是一段负责回应请求的代码，比如 `build_computer_system`。这一节里它换了一种形态：一个结构体，比如 `FullPlatformHandler`。回应请求要用的数据，存在它的字段里；要用的方法，由混入自动送上门。
> - **配料 trait（ingredient trait）**：第 8 章的“配料格”。它只声明一件事：“我手头有什么”。这里的三个是 `HasSmbios`、`HasSensors`、`HasSel`，各自规定一个方法，把那一格数据借出去给人用。`-> &(SmbiosReady, SmbiosTables)` 是说：交回去的是“令牌 + 数据”那一对的借用。
> - **混入 trait（mixin trait）**：第 8 章的“做法卡”。卡上写着一整套现成的做法，只要配料齐了，就自动归你。这里的两张是 `IdentityMixin`（填身份信息：名称、UUID、厂商、序列号）和 `HealthMixin`（算健康状态汇总）。
> - **blanket 实现（blanket impl）**：第 8 章的“自动张贴规矩”：写一次实现，就提供给所有满足条件的类型。`impl<T: HasSmbios> IdentityMixin for T {}` 的意思是：凡是实现了 `HasSmbios` 的类型，统统实现 `IdentityMixin`。花括号里是空的，因为方法已经写在 trait 里了。
> - **约束（bound）**：trait 名字冒号后面写的“先得具备什么”。`HealthMixin: HasSensors + HasSel` 是说：想得到这张做法卡，传感器数据和 SEL 摘要两样都得有。
> - **`let (_, tables) = self.smbios();`**：把借来的那一对拆开。`_` 的意思是“这一格我不要”：令牌用不着，只留下数据 `tables`。
> - **`compute_system_health`**：把几个来源的健康状况合起来、算出汇总结果的那个函数，第 4 节才正式出场。`compute_health()` 做的事就是：取出传感器缓存和 SEL 摘要，给它们各自配上令牌，交给它去算。

```rust,ignore
/// ── 给数据来源用的配料 trait（第 8 章）──

pub trait HasSmbios {
    fn smbios(&self) -> &(SmbiosReady, SmbiosTables);
}

pub trait HasSensors {
    fn sensors(&self) -> &(SensorsReady, SensorCache);
}

pub trait HasSel {
    fn sel(&self) -> &(SelReady, TypedSelSummary);
}

/// ── 混入：凡是手头有 SMBIOS + 传感器的处理函数，都自动得到“填身份信息”的方法 ──

pub trait IdentityMixin: HasSmbios {
    fn populate_identity<P, S>(
        &self,
        builder: ComputerSystemBuilder<MissingField, MissingField, P, S>,
    ) -> ComputerSystemBuilder<HasField, HasField, P, S> {
        let (_, tables) = self.smbios();
        builder
            .name(tables.product_name.clone())
            .uuid(tables.uuid.clone())
            .manufacturer(tables.manufacturer.clone())
            .serial_number(tables.serial_number.clone())
    }
}

/// 凡是具备 SMBIOS 能力的类型，都自动实现它。
impl<T: HasSmbios> IdentityMixin for T {}

/// ── 混入：凡是手头有传感器 + SEL 的处理函数，都自动得到健康状态汇总 ──

pub trait HealthMixin: HasSensors + HasSel {
    fn compute_health(&self) -> ResourceStatus {
        let (_, cache) = self.sensors();
        let (_, sel_summary) = self.sel();
        compute_system_health(
            Some(&(SensorsReady { _private: () }, cache.clone())).as_ref(),
            Some(&(SelReady { _private: () }, sel_summary.clone())).as_ref(),
        )
    }
}

impl<T: HasSensors + HasSel> HealthMixin for T {}

/// ── 具体的处理函数类型，手上握着可用的数据来源 ──

struct FullPlatformHandler {
    smbios: (SmbiosReady, SmbiosTables),
    sensors: (SensorsReady, SensorCache),
    sel: (SelReady, TypedSelSummary),
}

impl HasSmbios  for FullPlatformHandler {
    fn smbios(&self) -> &(SmbiosReady, SmbiosTables) { &self.smbios }
}
impl HasSensors for FullPlatformHandler {
    fn sensors(&self) -> &(SensorsReady, SensorCache) { &self.sensors }
}
impl HasSel     for FullPlatformHandler {
    fn sel(&self) -> &(SelReady, TypedSelSummary) { &self.sel }
}

// FullPlatformHandler 自动得到了：
//   IdentityMixin::populate_identity()   （靠 HasSmbios）
//   HealthMixin::compute_health()        （靠 HasSensors + HasSel）
//
// 假如有一个 SensorsOnlyHandler，它实现了 HasSensors，但没有实现 HasSel，
// 那么它能得到 IdentityMixin（前提是它有 SMBIOS），但得不到 HealthMixin。
// 在它身上调用 .compute_health() → 编译报错。
```

这和第 8 章 `BaseBoardController` 的做法是照着同一个模子来的：配料 trait 声明你手头有什么，混入 trait 靠 blanket 实现提供行为，编译器按前提条件把每一个混入卡住。再添一个新的数据来源（比如 `HasNvme`），再添一个混入（比如 `StorageMixin: HasNvme + HasSel`），存储方面的健康状态汇总就会自动送到每一个两样都有的处理函数手上——不用你动手。

> **📖 名词解释**
> - **`HasNvme`、`StorageMixin`**：原文举的假想例子，上面的代码里并没有写它们。NVMe 是固态硬盘常用的一种接口。意思是：将来再添一格“NVMe 存储设备的数据”（`HasNvme`），再添一张做法卡 `StorageMixin`，那么凡是同时有这一格和 SEL 摘要的处理函数，就自动多出“存储设备的健康状态汇总”。

编译器是怎么“卡住”每张做法卡的？靠的是 trait 名字冒号后面的约束。`HealthMixin: HasSensors + HasSel` 的意思是：想得到这张卡，两样配料都得有。所以一个只贴了“传感器数据”标签的操作台，`compute_health()` 这个方法在它身上根本不存在。这不是运行的时候才报错，而是编译的时候就写不出来。

---

## 第 3 节——序列化边界上的量纲类型（第 6 章）

先打个比方。

> **💡 生活比喻**
> 一家快递店的寄件窗口。仓库里的货都装在罐子里，罐子上贴着标签：“摄氏度”“转每分”“瓦特”。出货单上有固定的格子，格子上印着字：“这一格只放摄氏度”。
>
> 装箱员的规矩只有一条：**格子上的字和罐子上的标签对不上，就不许放。** 谁要是想把一罐“8400 转每分”放进“温度”那一格，装箱员当场拦下，这张单子出不了门。
>
> 对应到程序里：罐子是带着单位的数值；罐子上的标签是量纲类型 `Celsius`、`Rpm`、`Watts`；出货单是要发给客户端的 JSON；格子是 JSON 里的字段，比如 `ReadingCelsius`；较真的装箱员是编译器。第 17 章讲的是收件那一头：拆箱的时候，别把“转每分”当成“摄氏度”读进去。这一节讲的是寄件这一头。

在客户端那一侧（第 17 章第 4 节），量纲类型防的是**读**的时候把 °C 当成 RPM。在服务端这一侧，它们防的是**写**的时候把 RPM 写进一个摄氏度的 JSON 字段。可以说，这一侧更危险——服务端写错一个值，会扩散（propagate）出去，每一个客户端都拿得到这个错值。

下面这段代码从上往下分三段。第一段是第 6 章的三个量纲类型，每个都加上了 `Serialize`。第二段在分隔注释下面，是三个结构体，对应 Redfish 回应里列表上的三项：温度、风扇、电源控制。每一行行尾的注释写着：这一格必须放哪一种单位。第三段是 `build_thermal_response`：它先要你出示 `SensorsReady` 令牌，再从传感器缓存里取数据，拼出一份 Thermal 回应。

> **📖 名词解释**
> - **序列化边界（serialization boundary）**：程序里带类型的值，在变成要发出去的 JSON 文字之前经过的那道门口。第 7 章讲过“解析的边界”，是数据进来的那道门；这里是数据出去的那道门，方向相反。
> - **`Serialize` 和 `#[derive(Serialize)]`**：serde 是帮 Rust 结构体和 JSON 互相转换的库（第 2 章讲过）。`Serialize` 是它的一张清单，意思是“我会把自己打包成 JSON”。`#[derive(...)]` 是请编译器自动替结构体把清单上的事写好，不用你手写。三个量纲类型都加上了它，所以它们能直接放进 Redfish 回应里。
> - **`Debug`、`Clone`、`Copy`、`PartialEq`、`PartialOrd`**：顺带请编译器实现的几张常用清单：能打印、能复制、复制起来很便宜、能判断相等、能比较大小。有了 `PartialOrd`，`cache.cpu_temp < Celsius(95.0)` 这样两个摄氏度值才能比大小。
> - **`#[serde(rename_all = "PascalCase")]`**：告诉 serde：这个结构体的每个字段，在 JSON 里都改用“帕斯卡式”的名字——每个单词的首字母大写，再连着写。于是 `reading_celsius` 在 JSON 里叫 `ReadingCelsius`，`member_id` 叫 `MemberId`。
> - **成员（member）**：Redfish 里列表中的每一项。`TemperatureMember`、`FanMember`、`PowerControlMember` 分别是温度、风扇、电源控制列表里的一项；`member_id` 是这一项在列表里的编号。
> - **阈值（threshold）**：划出来的一条界线，读数一到它，就该算出了问题。`upper_threshold_critical` 是“严重”这条线：读数高到它，健康等级就算 `Critical`（严重）。`upper_threshold_fatal` 是“致命”这条线。它们的类型是 `Option<Celsius>`，意思是线可以不设；不设就不写进 JSON（第 1 节讲过 `skip_serializing_if`）。
> - **`reading_units`、`power_consumed_watts`、`power_capacity_watts`**：`reading_units` 是一段文字，写明 `reading` 的单位，这里永远是 `"RPM"`。`power_consumed_watts` 是实际消耗的功率，必须填；`power_capacity_watts` 是电源总共能供多少功率，可以不填。
> - **`f64`、`u32`、`Vec<(String, Rpm)>`、`&'static str`**：`f64` 是带小数点的数，`u32` 是非负整数。`Vec<(String, Rpm)>` 是一个列表，每一项是“一段文字 + 一个转速”。`&'static str` 是一段在程序运行的整个期间一直存在的文字。
> - **`enumerate()`、`map(...)`、`collect()`**：连着用的三个列表处理步骤。`enumerate()` 给每一项编上号（0、1、2……）；`map(...)` 把每一项照着花括号里的写法变成一个 `FanMember`；`collect()` 把变出来的东西收进一个新列表 `Vec<FanMember>`。
> - **`@odata.type` 和 `#Thermal.v1_7_0.Thermal`**：第 1 节讲过 `@odata.type`，它写明资源的种类和 schema 版本。这里是 `Thermal` 资源，版本 1.7.0。JSON 里的 `Temperatures` 和 `Fans` 两栏，分别是温度列表和风扇列表。

```rust,ignore
use serde::Serialize;

// ──── 第 6 章的量纲类型，加上 Serialize ────

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize)]
pub struct Rpm(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Serialize)]
pub struct Watts(pub f64);

// ──── Redfish Thermal 回应里的各个成员 ────
// 字段的类型强制规定：哪一种单位该放进哪一个 JSON 属性里。

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct TemperatureMember {
    pub member_id: String,
    pub name: String,
    pub reading_celsius: Celsius,           // ← 必须是 Celsius
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_threshold_critical: Option<Celsius>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upper_threshold_fatal: Option<Celsius>,
    pub status: ResourceStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct FanMember {
    pub member_id: String,
    pub name: String,
    pub reading: Rpm,                       // ← 必须是 Rpm
    pub reading_units: &'static str,        // 永远是 "RPM"
    pub status: ResourceStatus,
}

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct PowerControlMember {
    pub member_id: String,
    pub name: String,
    pub power_consumed_watts: Watts,        // ← 必须是 Watts
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_capacity_watts: Option<Watts>,
    pub status: ResourceStatus,
}

// ──── 用传感器缓存搭出一份 Thermal 回应 ────

fn build_thermal_response(
    _proof: &SensorsReady,
    cache: &SensorCache,
) -> serde_json::Value {
    let temps = vec![
        TemperatureMember {
            member_id: "0".into(),
            name: "CPU Temp".into(),
            reading_celsius: cache.cpu_temp,     // Celsius → Celsius ✅
            upper_threshold_critical: Some(Celsius(95.0)),
            upper_threshold_fatal: Some(Celsius(105.0)),
            status: ResourceStatus {
                state: StatusState::Enabled,
                health: if cache.cpu_temp < Celsius(95.0) {
                    HealthValue::OK
                } else {
                    HealthValue::Critical
                },
                health_rollup: None,
            },
        },
        TemperatureMember {
            member_id: "1".into(),
            name: "Inlet Temp".into(),
            reading_celsius: cache.inlet_temp,   // Celsius → Celsius ✅
            upper_threshold_critical: Some(Celsius(42.0)),
            upper_threshold_fatal: None,
            status: ResourceStatus {
                state: StatusState::Enabled,
                health: HealthValue::OK,
                health_rollup: None,
            },
        },

        // ❌ 编译报错 —— 不能把 Rpm 放进一个 Celsius 字段：
        // TemperatureMember {
        //     reading_celsius: cache.fan_readings[0].1,  // Rpm ≠ Celsius
        //     ...
        // }
    ];

    let fans: Vec<FanMember> = cache.fan_readings.iter().enumerate().map(|(i, (name, rpm))| {
        FanMember {
            member_id: i.to_string(),
            name: name.clone(),
            reading: *rpm,                       // Rpm → Rpm ✅
            reading_units: "RPM",
            status: ResourceStatus {
                state: StatusState::Enabled,
                health: if *rpm > Rpm(1000) { HealthValue::OK } else { HealthValue::Critical },
                health_rollup: None,
            },
        }
    }).collect();

    serde_json::json!({
        "@odata.type": "#Thermal.v1_7_0.Thermal",
        "Temperatures": temps,
        "Fans": fans,
    })
}
```

**消灭掉的 bug 类型：** 序列化时的单位混淆。Redfish 的 schema 说，`ReadingCelsius` 的单位是 °C。Rust 的类型系统说，`reading_celsius` 必须是 `Celsius`。要是开发者不小心传了 `Rpm(8400)` 或者 `Watts(285.0)`，编译器会在这个值到达 JSON 之前就把它抓住。

真正把门的，是结构体定义里 `reading_celsius: Celsius` 这一行。函数里凡是给这个字段填值的地方，都要过编译器这一关：值的类型必须是 `Celsius`，差一点都不行。代码里被注释掉的那一段就是一个反例：`cache.fan_readings[0].1` 是第一个风扇的转速，类型是 `Rpm`，放进去就编译不过。

---

## 第 4 节——健康状态汇总：一次带类型的折叠

先打个比方。

> **💡 生活比喻**
> 俗话说，一只木桶能装多少水，由最短的那块木板决定。整台服务器“健不健康”，也是这么算的：只看最差的那个部件。只要有一个电源已经“严重”了，整台机器就不能报“正常”。
>
> 检查员量木板的办法是：从第一块量到最后一块，手里始终只记一个数——“到目前为止，最短的是多短”。量完最后一块，手里这个数就是答案。
>
> 对应到程序里：木桶是整个系统；一块块木板是各个子部件（sub-component，组成整体的零件）；“最短的那块”是最差的那个 `HealthValue`；“量一块、比一次、只记住最差的”，就是折叠（fold）。检查员手里只有一把尺子。程序里也一样：温度、转速、功率各有各的单位和界线，但都先判成同一个三档等级（正常、警告、严重），再放到一起比。

Redfish 的 `Status.Health` 是一个*汇总值*（rollup）——所有子部件里最差的那个健康状况。用 C 语言写，这通常是一串 `if` 检查，而这样的检查早晚会漏掉一个来源。有了带类型的枚举和 `Ord`，汇总就是只用一行代码的折叠——而且编译器保证每个来源都出了一份力：

> **📖 名词解释**
> - **`Status.Health`**：Redfish 回应里 `Status`（状态）这一项里的 `Health`（健康）字段，写的是整体健康状况。
> - **汇总（rollup）和折叠（fold）**：汇总是“把许多项合成一个总结果”；折叠是把一串值一项一项合起来、最后只剩一个值的做法。这里的做法是取其中最差的一个。
> - **`Ord`**：一张“能比较大小”的能力清单。`HealthValue` 在第 1 节里是按 `OK`、`Warning`、`Critical` 的顺序声明变体、又派生了（derive：用 `#[derive(...)]` 让编译器自动写好）`Ord` 的，所以能比大小：OK < Warning < Critical。“最大的”就是“最差的”。
> - **`&[HealthValue]`**：切片（slice），借来的一串值。`&` 表示只是借来读，不拿走。
> - **`.iter().copied().max().unwrap_or(...)`**：`iter()` 是迭代器（传送带，每次吐出一个元素）；`.copied()` 把传送带上的值复制一份；`.max()` 挑出最大的一个，列表是空的就给 `None`；`.unwrap_or(...)` 只在拿到 `None` 时改用括号里的值，这里是 `HealthValue::OK`。所以一个输入都没有时，汇总结果是 `OK`。
> - **`Option<&(SensorsReady, SensorCache)>`**：一个盒子，里面可能有、也可能没有东西。有东西时，装的是一个借用，指向一对值：一张第 2 节讲的可用性令牌 `SensorsReady`（证明传感器已经准备好），加上它的数据 `SensorCache`（传感器缓存）。把几个值捆成一对、一组，叫元组（tuple）。
> - **`if let Some((_proof, cache)) = sensors`**：盒子里有东西，就把它拆开，前一半叫 `_proof`，后一半叫 `cache`。名字开头的下划线意思是“我知道它在这儿，但用不着”。
> - **`let mut inputs = Vec::new();` 和 `.push()`**：`Vec` 是一个能装很多值的列表。`new()` 造一个空列表，`push` 往末尾添一项。`mut` 表示这个变量以后可以改；要往列表里添东西，就得带上它。
> - **`Celsius(95.0)`、`Rpm(500)`、`Watts(800.0)`**：第 3 节那几个带单位的类型（第 6 章的量纲类型）：摄氏度、转速（每分钟多少转）、功率（瓦特）。注释里说的“量纲比较”，就是拿 `Celsius` 和 `Celsius` 比、`Rpm` 和 `Rpm` 比：两边单位一样，才比得了。`cache.cpu_temp` 是 CPU 温度，`cache.fan_readings` 是各个风扇的读数，`cache.psu_power` 是各个电源的功率。
> - **`for (_name, rpm) in &cache.fan_readings`**：沿着传送带一对一对地取。每一对拆成 `_name`（风扇的名字，这里用不着）和 `rpm`（转速）。`*rpm` 里的 `*` 是把借来的那个位置里的值本身取出来，好和 `Rpm(500)` 比较。
> - **SEL 和 `TypedSelSummary`**：SEL（系统事件日志）是硬件出事时记下的流水账，第 7 章讲过。`TypedSelSummary` 是第 7 章的使用方流水线从 SEL 里算出来的摘要：处理器、内存、电源、散热、风扇、存储、安全这七个子系统，各有一个 `HealthValue`。
> - **`ResourceStatus { ... }`**：第 1 节的结构体，也就是回应里的 `Status` 一栏。`state: StatusState::Enabled` 是“这台资源当前已启用”。中间那行只写了 `health,`，是 Rust 的简写：变量名和字段名相同时写一次就行，意思就是 `health: health`。`health_rollup: Some(health)` 是把汇总值也填进 `HealthRollup` 一栏。

这段代码分两半。前半是 `rollup`，只有一行：从一串 `HealthValue` 里挑出最大的。后半是 `compute_system_health`：先造一个空列表 `inputs`，再分两路往里添东西。有传感器数据时，按温度、风扇、电源三条界线，各判出一个等级添进去；有 SEL 摘要时，把七个子系统的等级原样添进去。最后调用 `rollup`，把结果填进 `ResourceStatus`。

```rust,ignore
/// 把多个来源的健康状况汇总成一个值。
/// HealthValue 上的 Ord：OK < Warning < Critical。
/// 返回最差（最大）的那个值。
fn rollup(sources: &[HealthValue]) -> HealthValue {
    sources.iter().copied().max().unwrap_or(HealthValue::OK)
}

/// 根据所有子部件的健康状况，算出整个系统的健康状况。
/// 每一个数据来源都要用引用明确地传进来——调用者必须把它们全都交上。
fn compute_system_health(
    sensors: Option<&(SensorsReady, SensorCache)>,
    sel: Option<&(SelReady, TypedSelSummary)>,
) -> ResourceStatus {
    let mut inputs = Vec::new();

    // ── 当前的传感器读数 ──
    if let Some((_proof, cache)) = sensors {
        // 温度健康状况（量纲：拿 Celsius 和 Celsius 比较）
        if cache.cpu_temp > Celsius(95.0) {
            inputs.push(HealthValue::Critical);
        } else if cache.cpu_temp > Celsius(85.0) {
            inputs.push(HealthValue::Warning);
        } else {
            inputs.push(HealthValue::OK);
        }

        // 风扇健康状况（量纲：拿 Rpm 和 Rpm 比较）
        for (_name, rpm) in &cache.fan_readings {
            if *rpm < Rpm(500) {
                inputs.push(HealthValue::Critical);
            } else if *rpm < Rpm(1000) {
                inputs.push(HealthValue::Warning);
            } else {
                inputs.push(HealthValue::OK);
            }
        }

        // 电源健康状况（量纲：拿 Watts 和 Watts 比较）
        for (_name, watts) in &cache.psu_power {
            if *watts > Watts(800.0) {
                inputs.push(HealthValue::Critical);
            } else {
                inputs.push(HealthValue::OK);
            }
        }
    }

    // ── SEL 里各个子系统的健康状况（来自第 7 章的 TypedSelSummary）──
    // 每个子系统的健康状况，都是对每一种传感器类型、每一种事件变体
    // 做穷尽匹配算出来的。没有丢掉任何信息。
    if let Some((_proof, sel_summary)) = sel {
        inputs.push(sel_summary.processor_health);
        inputs.push(sel_summary.memory_health);
        inputs.push(sel_summary.power_health);
        inputs.push(sel_summary.thermal_health);
        inputs.push(sel_summary.fan_health);
        inputs.push(sel_summary.storage_health);
        inputs.push(sel_summary.security_health);
    }

    let health = rollup(&inputs);

    ResourceStatus {
        state: StatusState::Enabled,
        health,
        health_rollup: Some(health),
    }
}
```

**消灭掉的 bug 类型：** 健康状态汇总不完整。用 C 语言写，算健康状况时忘了把电源（PSU）的状态算进去，是一个一声不响的 bug——电源已经在出故障了，系统却报告“OK”。在这里，`compute_system_health` 把每一个数据来源的引用都明确地列为参数。SEL 这一份贡献不再是有损的 `bool`，而是七个子系统各自的 `HealthValue` 字段，它们是第 7 章的使用方流水线用穷尽匹配推导出来的。新添一种 SEL 传感器类型，分类器就被迫处理它；新添一个子系统字段，汇总就被迫把它算进去。

> **📖 名词解释**
> - **一声不响的 bug（silent bug）**：不报错，也不崩溃，程序照常运行，只是结果是错的。
> - **有损的（lossy）`bool`**：只交出一个“是 / 否”，细节全丢了。第 2 节代码的注释里说过，`TypedSelSummary` 取代的就是有损的 `has_critical_events: bool`：它只回答“有没有严重事件”，七个子系统各自的情况却分不清了。
> - **分类器（classifier）**：第 7 章使用方流水线里负责分类的那一步，也就是 `classify_event_health` 这样的函数：把一条事件归到某个子系统，定下它的紧急程度。
> - **穷尽匹配（exhaustive match）**：把每一种情况都写到的 `match`，一条不漏。漏掉一种，编译器就不放过你。

为什么说漏不掉？因为每个来源都在函数的参数里占了一个位置。调用的人必须把传感器和 SEL 两样都交上来；哪一样没有，也得明明白白地交一个 `None`。而每一项读数判出来的都是 `HealthValue`，列表里只装得下这一种类型，最后交给 `rollup` 的，就是全部来源里最差的那一个。

---

## 第 5 节——用幻影类型做 schema 版本管理（第 9 章）

先打个比方。

> **💡 生活比喻**
> 快餐店卖两种套餐：基础版和升级版。升级版在基础版之外多送两样：一份小食、一杯饮料。店里的规矩是：菜单上写了“升级版”，这两样就必须配齐；少给一样，来检查的人就判这份套餐不合格。
>
> 店员配餐的时候不盯着菜单看，只看手里的配餐单。升级版的单子上印着“小食”“饮料”两栏，照着单子配，就漏不了。基础版的单子上根本没有这两栏，拿着它，想配小食也配不出来。
>
> 对应到程序里：菜单上写“升级版”，是 BMC 对外声明（advertise）自己用的是 v1.13 的 schema；两份配餐单是 `ComputerSystemResponse<V1_13>` 和 `ComputerSystemResponse<V1_5>`；基础版的内容是 `base_json()`；小食和饮料是 `LastResetTime` 和 `BootProgress`；来检查的人是 Redfish Interop Validator。“拿着基础版的单子配不出小食”，是在 `ComputerSystemResponse<V1_5>` 上调用 `last_reset_time()` 会编译报错。

如果 BMC 对外声明的是 `ComputerSystem.v1_13_0`，回应就**必须**带上这个 schema 版本新引入的属性（`LastResetTime`、`BootProgress`）。声明的是 v1.13，却没有这些字段，在 Redfish Interop Validator 那里就是不合格。有了幻影版本标记，这就成了一份编译期的契约：

> **📖 名词解释**
> - **对外声明（advertise）**：BMC 在回应里写明“我用的是哪个版本的 schema”。它写在 `@odata.type` 这一栏里，比如 `#ComputerSystem.v1_13_0.ComputerSystem`。
> - **属性（property）**：JSON 对象里的一个字段。
> - **Redfish Interop Validator**：一个检查 Redfish 服务端的回应合不合规范的校验工具。名字里的 Interop 是 interoperability（互操作性）的缩写，指不同厂商的系统和设备能不能顺利配合。
> - **幻影类型、幻影版本标记**：第 9 章讲过。`V1_5`、`V1_13` 这两个类型一个字节都不存，只在编译期存在，专门用来把“这是哪个版本”贴到另一个类型上。`_version: PhantomData<V>` 就是那个占位的字段。
> - **编译期的契约**：契约是双方约好、谁都不能违反的规矩。“编译期的”是说：还处在做饭前看菜谱的阶段，程序并没有跑；谁违反了，编译器就不放行。
> - **`ComputerSystemResponse<V>`**：一个带空格的回应类型。这个空格叫类型参数（type parameter），也就是泛型模板里留的空，用的时候把具体类型填进去；这里的类型参数就是 `V`。尖括号里填什么，它就是什么类型：`ComputerSystemResponse<V1_13>` 和 `ComputerSystemResponse<V1_5>` 是两个不同的类型。
> - **`impl<V> ComputerSystemResponse<V>` 和 `impl ComputerSystemResponse<V1_13>`**：`impl` 块是“给类型挂方法”的地方。前一种写法里 `V` 是空格，意思是“不管哪个版本，都有这些方法”；后一种写法把 `V1_13` 填死了，意思是“这些方法只有 v1.13 的回应才有”。第 1 节里 `.build()` 只存在于四个 `HasField` 齐全的建造者上，用的是同一个手法。
> - **`LastResetTime(pub String)`**：新类型（newtype，第 6 章讲过）：给 `String` 套一个新名字，里面只包着一个值。`reset_time.0` 就是取出第 0 个（也是唯一一个）被包着的值。
> - **`obj["LastResetTime"] = ...`**：往 JSON 对象里放一个字段。`obj` 的类型是 `serde_json::Value`，“任意一个 JSON 值”；`json!(...)` 是照着 JSON 的样子直接写出一个值的宏（会写代码的代码）。
> - **`"2026-03-16T08:30:00Z"`**：一个时间点，按“年-月-日 T 时:分:秒 Z”的格式写：2026 年 3 月 16 日 8 点 30 分 0 秒。结尾的 `Z` 表示用的是世界标准时间（UTC）。`.to_string()` 把这段写死的文字复制成一个 `String`。旁边的 `"OSRunning"` 是上一次记下的开机状态：操作系统正在运行。
> - **RTC、启动时间戳寄存器**：RTC（实时时钟）是主板上一块一直在走的时钟，关了机靠小电池接着走。启动时间戳寄存器（boot timestamp register），按名字讲就是记着“启动时刻”的寄存器（硬件上能读的小格子）。

代码的最上面是两个版本标记和回应类型；`base_json()` 是所有版本共有的内容；再往下的两份“配餐单”（`impl ComputerSystemResponse<V1_13>` 和 `impl ComputerSystemResponse<V1_5>`）各有自己的 `to_json()`。

```rust,ignore
use std::marker::PhantomData;

// ──── schema 版本标记 ────

pub struct V1_5;
pub struct V1_13;

// ──── 知道自己是哪个版本的回应 ────

pub struct ComputerSystemResponse<V> {
    pub base: ComputerSystemBase,
    _version: PhantomData<V>,
}

pub struct ComputerSystemBase {
    pub id: String,
    pub name: String,
    pub uuid: String,
    pub power_state: PowerStateValue,
    pub status: ResourceStatus,
    pub manufacturer: Option<String>,
    pub serial_number: Option<String>,
    pub bios_version: Option<String>,
}

// 所有版本都能用的方法：
impl<V> ComputerSystemResponse<V> {
    pub fn base_json(&self) -> serde_json::Value {
        serde_json::json!({
            "Id": self.base.id,
            "Name": self.base.name,
            "UUID": self.base.uuid,
            "PowerState": self.base.power_state,
            "Status": self.base.status,
        })
    }
}

// ──── v1.13 才有的字段 ────

/// 系统上一次重置（reset）的日期和时间。
pub struct LastResetTime(pub String);

/// 开机进度信息。
pub struct BootProgress {
    pub last_state: String,
    pub last_state_time: String,
}

impl ComputerSystemResponse<V1_13> {
    /// LastResetTime —— 在 v1.13 及以后的版本里是必填（REQUIRED）的。
    /// 这个方法只存在于 V1_13 上。要是 BMC 对外声明的是 v1.13，
    /// 处理函数却没有调用它，这个字段就缺失了。
    pub fn last_reset_time(&self) -> LastResetTime {
        // 从 RTC（实时时钟）或者启动时间戳寄存器里读出来
        LastResetTime("2026-03-16T08:30:00Z".to_string())
    }

    /// BootProgress —— 在 v1.13 及以后的版本里是必填（REQUIRED）的。
    pub fn boot_progress(&self) -> BootProgress {
        BootProgress {
            last_state: "OSRunning".to_string(),
            last_state_time: "2026-03-16T08:32:00Z".to_string(),
        }
    }

    /// 搭出完整的 v1.13 JSON 回应，包括这个版本才有的字段。
    pub fn to_json(&self) -> serde_json::Value {
        let mut obj = self.base_json();
        obj["@odata.type"] =
            serde_json::json!("#ComputerSystem.v1_13_0.ComputerSystem");

        let reset_time = self.last_reset_time();
        obj["LastResetTime"] = serde_json::json!(reset_time.0);

        let boot = self.boot_progress();
        obj["BootProgress"] = serde_json::json!({
            "LastState": boot.last_state,
            "LastStateTime": boot.last_state_time,
        });

        obj
    }
}

impl ComputerSystemResponse<V1_5> {
    /// v1.5 的 JSON —— 没有 LastResetTime，也没有 BootProgress。
    pub fn to_json(&self) -> serde_json::Value {
        let mut obj = self.base_json();
        obj["@odata.type"] =
            serde_json::json!("#ComputerSystem.v1_5_0.ComputerSystem");
        obj
    }

    // last_reset_time() 在这里并不存在。
    // 调用它 → 编译报错：
    //   let resp: ComputerSystemResponse<V1_5> = ...;
    //   resp.last_reset_time();
    //   ❌ ERROR: method `last_reset_time` not found for
    //            `ComputerSystemResponse<V1_5>`
}
```

**消灭掉的 bug 类型：** schema 版本不匹配。如果 BMC 配置成对外声明 v1.13，就用 `ComputerSystemResponse<V1_13>`，编译器会保证每个 v1.13 要求的字段都被产出。要降级（downgrade，换成更低的版本）到 v1.5？把类型参数换掉就行——v1.13 的那些方法随之消失，也没有死字段（dead field，多余的、不该出现的字段）会漏进回应里。

代码末尾注释里以 `ERROR:` 开头的两行，是编译器的原话，意思是：在 `ComputerSystemResponse<V1_5>` 上找不到 `last_reset_time` 方法。

为什么换一个类型参数，方法就“消失”了？因为 `last_reset_time()`、`boot_progress()`，还有会写进 `LastResetTime` 和 `BootProgress` 的那个 `to_json()`，只写在 `impl ComputerSystemResponse<V1_13>` 里；`impl ComputerSystemResponse<V1_5>` 里只有一个简单的 `to_json()`。Rust 找方法，是按你手上值的类型去找的：值的类型是 `ComputerSystemResponse<V1_5>`，它就只到这个类型的 `impl` 块里找。找不到，就报错。

---

## 第 6 节——类型化的动作分发（把第 2 章反过来用）

先打个比方。

> **💡 生活比喻**
> 想一个快递分拣中心。四面八方来的包裹，先到分拣员手里。每条运输路线都有一张“收件标准”，写明：寄件单必须有哪些栏，每一栏只能填哪几个选项。分拣员做两件事：
>
> 1. 对单子。“处理方式”一栏填了标准上没有的选项，或者有一栏干脆空着——退件，根本不往路线那儿送。
> 2. 分发。单子对上了，才把它交到对应路线的装车组。每条路线只认自己那张标准的单子：东区的标准单，塞不进西区的装车组。
>
> 对应到程序里：包裹是客户端发来的 POST 请求正文（载荷）；分拣员是 `dispatch_action`；对单子是反序列化（serde 按 `Params` 把 JSON 拆包）；退件是 `RedfishError::InvalidPayload`；各条路线的装车组是各个动作的 `execute()`；“每条路线只认自己的标准单”，是每个动作只接受自己那一种 `Params` 类型。

第 2 章里，类型化命令的模式是在**客户端**这一侧，把 `Request → Response` 绑定在一起。到了**服务端**这一侧，同一个模式用来校验进来的动作载荷，再按类型安全地分发它们——方向正好反过来。

> **📖 名词解释**
> - **动作（action）、POST**：动作是请服务器做一件事的请求，比如重置这台系统。POST 是 HTTP 请求的一种，意思是“交上去，请对方处理”：客户端要服务器做某个动作，就发一个 POST，动作要用的数据放在请求正文里。第 17 章在客户端那一侧发过动作，这一节轮到服务端来收。
> - **分发（dispatch）**：把进来的请求按“它是哪一种”，交给对应的处理代码。
> - **载荷（payload）**：请求里真正带着送过来的数据。这里是 POST 请求的正文（body），也就是一段 JSON 文字。
> - **框架（framework）**：你只写每个动作自己的 `execute()`；收请求、拆包、调用这些杂活由另一部分现成的代码来干，这部分就叫框架。
> - **`RedfishAction` trait**：给所有 Redfish 动作定的能力清单，和第 2 章的 `IpmiCmd` trait 是同一个形状。它要求每个动作说清两件事，再做一件事：`Params` 是“我要求的 JSON 正文长什么样”；`Result` 是“执行完交回什么结果”；`execute()` 是“真正去做”。
> - **`type Params: serde::de::DeserializeOwned;`**：给关联类型加的条件：`Params` 必须是 serde 能从 JSON 文字还原出来的类型（第 2 章讲过）。`type Result: serde::Serialize;` 同理：`Result` 必须是能打包（序列化）的类型。
> - **`RedfishError`**：两种错误：`InvalidPayload`（载荷不合法）和 `ActionFailed`（动作执行失败）。括号里的 `String` 是用来说明原因的一段文字。
> - **`#[derive(Debug, Deserialize)]`**：让编译器自动给这个类型补上两种能力：`Debug`（能打印出来给人看）和 `Deserialize`（serde 能把 JSON 拆包还原成它）。
> - **`#[serde(rename_all = "PascalCase")]`**：告诉 serde：这个结构体的每个字段，在 JSON 里的名字都是“每个单词首字母大写”的写法（PascalCase）。所以 Rust 里的 `reset_type`，对应 JSON 里的 `ResetType`。
> - **`ResetType` 的七种取值**：枚举里的每一种情况叫变体（variant）。这里 `On` 是开机；`ForceOn` 是强制开机；`GracefulShutdown` 是正常关机（让操作系统自己收拾好再关）；`ForceOff` 是强制关机（直接断电）；`GracefulRestart` 是正常重启；`ForceRestart` 是强制重启；`PushPowerButton` 是模拟按一下机身上的电源按钮。
> - **`Manager.ResetToDefaults`**：另一个动作：让 Manager 恢复默认设置。Manager 是 Redfish 里描述管理控制器（也就是 BMC）的那一种资源。`ResetAll` 是全部恢复；`PreserveNetworkAndUsers` 是保留网络设置和用户；`PreserveNetwork` 是只保留网络设置。
> - **`type Result = ();`**：这两个动作执行完不交回任何东西。`()` 是“什么结果都不带”的类型。
> - **穷尽的 `match`**：`match params.reset_type` 是对“是哪一种重置方式”做多选一，每一种情况都写到了，一条不漏。
> - **ACPI**：操作系统和硬件之间商量“怎么开机、关机、省电”的一套标准规矩。
> - **代码里打印的英文**：`println!` 负责打印一行字，这个例子里只打印一句话，表示“这里该做这件事了”。前六句依次是：发起 ACPI 关机、强制断电、开机中、ACPI 重启、强制重启、模拟按下电源按钮。后三句是第二个动作的：恢复全部出厂设置、重置但保留网络设置和用户、重置但保留网络设置。

```rust,ignore
use serde::Deserialize;

// ──── 动作 trait（和第 2 章的 IpmiCmd trait 互为镜像）────

/// 一个 Redfish 动作：框架先把 POST 请求的正文拆包（反序列化）成 Params，
/// 再调用 execute()。要是 JSON 和 Params 对不上，拆包就失败——
/// execute() 绝不会拿着坏的输入被调用。
pub trait RedfishAction {
    /// 期望的 JSON 正文结构。
    type Params: serde::de::DeserializeOwned;
    /// 执行这个动作得到的结果。
    type Result: serde::Serialize;

    fn execute(&self, params: Self::Params) -> Result<Self::Result, RedfishError>;
}

#[derive(Debug)]
pub enum RedfishError {
    InvalidPayload(String),
    ActionFailed(String),
}

// ──── ComputerSystem.Reset ────

pub struct ComputerSystemReset;

#[derive(Debug, Deserialize)]
pub enum ResetType {
    On,
    ForceOff,
    GracefulShutdown,
    GracefulRestart,
    ForceRestart,
    ForceOn,
    PushPowerButton,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResetParams {
    pub reset_type: ResetType,
}

impl RedfishAction for ComputerSystemReset {
    type Params = ResetParams;
    type Result = ();

    fn execute(&self, params: ResetParams) -> Result<(), RedfishError> {
        match params.reset_type {
            ResetType::GracefulShutdown => {
                // 给主机发 ACPI 关机信号
                println!("Initiating ACPI shutdown");
                Ok(())
            }
            ResetType::ForceOff => {
                // 向主机发出断电信号
                println!("Forcing power off");
                Ok(())
            }
            ResetType::On | ResetType::ForceOn => {
                println!("Powering on");
                Ok(())
            }
            ResetType::GracefulRestart => {
                println!("ACPI restart");
                Ok(())
            }
            ResetType::ForceRestart => {
                println!("Forced restart");
                Ok(())
            }
            ResetType::PushPowerButton => {
                println!("Simulating power button press");
                Ok(())
            }
            // 穷尽匹配——漏了变体，编译器抓得出来
        }
    }
}

// ──── Manager.ResetToDefaults ────

pub struct ManagerResetToDefaults;

#[derive(Debug, Deserialize)]
pub enum ResetToDefaultsType {
    ResetAll,
    PreserveNetworkAndUsers,
    PreserveNetwork,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ResetToDefaultsParams {
    pub reset_to_defaults_type: ResetToDefaultsType,
}

impl RedfishAction for ManagerResetToDefaults {
    type Params = ResetToDefaultsParams;
    type Result = ();

    fn execute(&self, params: ResetToDefaultsParams) -> Result<(), RedfishError> {
        match params.reset_to_defaults_type {
            ResetToDefaultsType::ResetAll => {
                println!("Full factory reset");
                Ok(())
            }
            ResetToDefaultsType::PreserveNetworkAndUsers => {
                println!("Reset preserving network + users");
                Ok(())
            }
            ResetToDefaultsType::PreserveNetwork => {
                println!("Reset preserving network config");
                Ok(())
            }
        }
    }
}

// ──── 通用的动作分发器 ────

fn dispatch_action<A: RedfishAction>(
    action: &A,
    raw_body: &str,
) -> Result<A::Result, RedfishError> {
    // 反序列化会校验载荷的结构。
    // 要是 JSON 和 A::Params 对不上，这一步就失败，
    // execute() 永远不会被调用。
    let params: A::Params = serde_json::from_str(raw_body)
        .map_err(|e| RedfishError::InvalidPayload(e.to_string()))?;

    action.execute(params)
}

// ── 用法 ──

fn handle_reset_action(body: &str) -> Result<(), RedfishError> {
    // 类型安全：在 execute() 之前，serde 已经校验过 ResetParams
    dispatch_action(&ComputerSystemReset, body)?;
    Ok(())

    // 不合法的 JSON：{"ResetType": "Explode"}
    // → serde 报错："unknown variant `Explode`"（不认识 Explode 这个变体）
    // → execute() 永远不会被调用

    // 缺了字段：{}
    // → serde 报错："missing field `ResetType`"（缺了 ResetType 这个字段）
    // → execute() 永远不会被调用
}
```

**消灭掉的 bug 类型：**

- **不合法的动作载荷：** 在调用 `execute()` 之前，serde 就拒掉了不认识的枚举变体和缺失的字段。不用再手写一串 `if (body["ResetType"] == ...)`。
- **漏掉对某个变体的处理：** `match params.reset_type` 是穷尽的——新添一个 `ResetType` 变体，每个动作的处理函数都被迫跟着更新。
- **类型混淆（type confusion）：** `ComputerSystemReset` 要的是 `ResetParams`；`ManagerResetToDefaults` 要的是 `ResetToDefaultsParams`。trait 系统不让把这一个动作的参数交给那一个动作的处理函数。类型混淆就是“把一种类型的值当成另一种类型来用”。

> **📖 名词解释**
> - **`.map_err(...)` 和 `?`**：`serde_json::from_str(raw_body)` 拆包，成功给 `Ok`，失败给 `Err`。`.map_err(...)` 只在失败时起作用：把里面的错误换一种形式，这里是包成 `RedfishError::InvalidPayload(...)`，括号里是 serde 的错误变成的一段文字（`e.to_string()`）。后面的 `?` 一看到错误，就立刻把它交还给调用者。

为什么说这是把第 2 章反过来用？第 2 章是客户端发请求、收回应：类型保证“这条命令换回来的，是它说好的那种回应”。这里方向反过来，是服务端收请求、交出去执行。`dispatch_action` 是泛型函数（带空格的代码模板），空格 `A` 只允许填实现了 `RedfishAction` 的类型。你传进去的动作是 `ComputerSystemReset`，`A::Params` 就是 `ResetParams`，于是 `serde_json::from_str` 只会拆出 `ResetParams`，`execute` 也只收 `ResetParams`。

---

## 第 7 节 —— 把六节合在一起用：GET 处理函数

先打个比方。

> **💡 生活比喻**
> 把下面这段处理函数想成一位填表员。他要交出一份“这台服务器的档案卡”，而收表的窗口只认一种卡：必填栏全都填齐的。
>
> 1. 先跑一趟“体检处”，问清楚整台机器最差的一处有多糟。这就是健康状况（第 4 节）。
> 2. 拿一张空白卡，先把电源状态和健康状况填上（第 1 节）。
> 3. 名字和编号要从“硬件清单处”（SMBIOS）抄。想进去抄，得先出示一张“清单已经准备好”的回执；拿不出回执，就只能走另一条路：在这一栏填安全的默认值（第 2 节）。两条路走到底，名字和编号两栏一定都填上了。
> 4. 处器概况和 BIOS 版本是选填栏。处理器概况那一栏，手里有“传感器已经准备好”的回执才填（第 3 节）；BIOS 版本有值就填。
> 5. 最后把卡交进窗口（`.build()`）。
>
> 对应到程序里：档案卡是要发出去的回应，由 `ComputerSystemBuilder` 一栏一栏填出来；回执是 `SmbiosReady`、`SensorsReady` 这样的可用性令牌；收表的窗口是 `.build()` 方法——必填栏没填齐，这个方法根本不存在。

下面是完整的处理函数。它把第 1 节到第 6 节的手法合在一起用，拼出一份符合 schema 的回应：

```rust,ignore
/// 完整的 GET /redfish/v1/Systems/1 处理函数。
///
/// 每一个必填字段，都由建造者的类型状态强制要求。
/// 每一个数据来源，都要先出示可用性令牌才能访问。
/// 每一个数值的单位，都由量纲类型锁死。
/// 每一项健康输入，都汇进带类型的汇总。
fn handle_get_computer_system(
    smbios: &Option<(SmbiosReady, SmbiosTables)>,
    sensors: &Option<(SensorsReady, SensorCache)>,
    sel: &Option<(SelReady, TypedSelSummary)>,
    power_state: PowerStateValue,
    bios_version: Option<String>,
) -> serde_json::Value {
    // ── 1. 健康状态汇总（第 4 节）──
    // 把传感器和 SEL 里的健康状况折叠成一个带类型的状态
    let health = compute_system_health(
        sensors.as_ref(),
        sel.as_ref(),
    );

    // ── 2. 建造者的类型状态（第 1 节）──
    let builder = ComputerSystemBuilder::new()
        .power_state(power_state)
        .status(health);

    // ── 3. 来源可用性令牌（第 2 节）──
    let builder = match smbios {
        Some((proof, tables)) => {
            // SMBIOS 可用 —— 从硬件数据里填
            populate_from_smbios(builder, proof, tables)
        }
        None => {
            // SMBIOS 不可用 —— 填安全的默认值
            populate_smbios_fallback(builder)
        }
    };

    // ── 4. 可选的补充信息，来自传感器（第 3 节）──
    let builder = if let Some((_proof, cache)) = sensors {
        builder
            .processor_summary(ProcessorSummary {
                count: 2,
                status: ResourceStatus {
                    state: StatusState::Enabled,
                    health: if cache.cpu_temp < Celsius(95.0) {
                        HealthValue::OK
                    } else {
                        HealthValue::Critical
                    },
                    health_rollup: None,
                },
            })
    } else {
        builder
    };

    let builder = match bios_version {
        Some(v) => builder.bios_version(v),
        None => builder,
    };

    // ── 5. 构建（第 1 节）──
    // .build() 能用，是因为上面两条路（SMBIOS 在 / 不在）
    // 都让 Name 和 UUID 成了 HasField。这一点编译器已经核实过了。
    builder.build("1")
}

// ──── 服务端启动 ────

fn main() {
    // 初始化所有数据来源 —— 每一个都交回一张可用性令牌
    let smbios = init_smbios();
    let sensors = init_sensors();
    let sel = init_sel();

    // 模拟一次对处理函数的调用
    let response = handle_get_computer_system(
        &smbios,
        &sensors,
        &sel,
        PowerStateValue::On,
        Some("2.10.1".into()),
    );

    // 注意：这里用 .unwrap() 只是为了写得简短 —— 正式上线的产品里要好好处理错误。
    println!("{}", serde_json::to_string_pretty(&response).unwrap());
}
```

> **📖 名词解释**
> - **处理函数（handler）**：专门负责回应某一种请求的那段代码。`handle_get_computer_system` 负责的，就是回应 `GET /redfish/v1/Systems/1` 这个请求。
> - **符合 schema（schema-compliant）**：合乎“格式说明书”的要求。对这份回应来说，就是 schema 规定必填的字段一个都不缺。
> - **可用性令牌（availability token）**：一张“这个数据来源已经准备好了”的证明，正式名字叫来源可用性令牌（source-availability token），第 2 节讲过。
> - **`main` 函数**：整个程序的入口，程序一运行，先从这里开始。
> - **`serde_json::to_string_pretty`**：把回应打包（序列化）成一段 JSON 文字，而且排了版、带缩进，所以下面的输出一层一层都对齐。`println!` 负责把这段文字打印出来。
> - **`.unwrap()`**：硬把盒子打开拿值；里面要是没有（也就是出了错），程序当场停下（panic）。
> - **`Some("2.10.1".into())`**：一个装着 BIOS 版本号的盒子。`.into()` 的意思是把这段文字转换成需要的那种文字类型（`String`）。这个值会原样出现在输出里的 `BiosVersion` 一栏。

**预期输出：**

```json
{
  "@odata.id": "/redfish/v1/Systems/1",
  "@odata.type": "#ComputerSystem.v1_13_0.ComputerSystem",
  "Id": "1",
  "Name": "PowerEdge R750",
  "UUID": "4c4c4544-004d-5610-804c-b2c04f435031",
  "PowerState": "On",
  "Status": {
    "State": "Enabled",
    "Health": "OK",
    "HealthRollup": "OK"
  },
  "Manufacturer": "Dell Inc.",
  "SerialNumber": "SVC1234567",
  "BiosVersion": "2.10.1",
  "ProcessorSummary": {
    "Count": 2,
    "Status": {
      "State": "Enabled",
      "Health": "OK"
    }
  }
}
```

上面 `main` 打印出来的就是这一份 JSON，各栏的意思是：

- `@odata.id`：这份资源的网页地址，是 `/redfish/v1/Systems/1`。
- `@odata.type`：这份资源属于哪种类型、哪个版本，这里是 `ComputerSystem` 的 v1.13.0 版。
- `Id`、`Name`、`UUID`：编号是 `1`；名字是 `PowerEdge R750`；`UUID` 是这台机器的一个全球唯一的编号。
- `PowerState`：电源状态，`On` 就是开着机。
- `Status`：状态。`State` 是 `Enabled`（已启用）；`Health` 是 `OK`（健康）；`HealthRollup` 是 `OK`（汇总出来的整体健康状况也是健康）。
- `Manufacturer`、`SerialNumber`、`BiosVersion`：厂商、序列号、BIOS 版本。前两项来自第 2 节里模拟的 SMBIOS 数据，最后一项就是 `main` 传进去的那个 `2.10.1`。
- `ProcessorSummary`：处理器概况。`Count` 是 2，也就是有两个处理器；它自己的 `Status` 是 `Enabled` 加 `OK`。这里没有 `HealthRollup` 一项，因为处理函数给它填的是 `None`，而第 1 节的结构体上规定过：这一项是 `None` 就不写进 JSON。

健康状况之所以都是 `OK`，是因为第 2 节的模拟数据里，各项读数都没有越过第 4 节定的界线。

### 编译器证明了什么（服务端这一侧）

下面这张表把九类 bug 一个一个对上号：每一类是什么 bug，靠什么挡住，用的是第几节的模式。

| # | bug 类别 | 怎样防住它 | 用的模式（第几节） |
|---|---------|---------|---------|
| 1 | 回应里少了必填字段 | `.build()` 要求所有类型状态标记都是 `HasField` | 建造者的类型状态（第 1 节） |
| 2 | 去调用一个初始化失败的子系统 | 没有来源可用性令牌，就不能访问那个来源的数据 | 能力令牌（第 2 节） |
| 3 | 数据来源不可用时，没有兜底的办法 | `match` 的两条分支（有 / 没有）都必须交出 `HasField` | 类型状态 + 穷尽的 `match`（第 2 节） |
| 4 | JSON 字段里的单位写错 | `reading_celsius: Celsius` ≠ `Rpm` ≠ `Watts` | 量纲类型（第 3 节） |
| 5 | 健康状态汇总不完整 | `compute_system_health` 要求把每个来源都明确地传进来；SEL 那一份，由第 7 章的 `TypedSelSummary` 按子系统各给一个 `HealthValue` | 带类型的函数签名 + 穷尽匹配（第 4 节） |
| 6 | schema 版本对不上 | `ComputerSystemResponse<V1_13>` 有 `last_reset_time()`；`V1_5` 没有 | 幻影类型（第 5 节） |
| 7 | 不合法的动作载荷被接受 | `serde` 在 `execute()` 之前就拒掉不认识的字段和缺失的字段 | 带类型的动作分派（第 6 节） |
| 8 | 漏掉了对某个动作变体的处理 | `match params.reset_type` 是穷尽的 | 枚举的穷尽性（第 6 节） |
| 9 | 把这个动作的参数交给了那个处理函数 | `RedfishAction::Params` 是一个关联类型 | 类型化的命令反过来用（第 6 节） |

**运行时总开销：零。** 建造者上的标记、可用性令牌、幻影的版本类型、量纲新类型，编译以后全都消失。最后生成的 JSON，和手写的 C 版本一模一样——只是少了九类 bug。

> **📖 名词解释**
> - **编译以后消失（compile away）**：这些东西只在编译期（做饭前看菜谱）帮编译器把关；真正开火炒菜（运行时，程序跑起来）的时候，它们不占地方，也不让程序多做任何一件事。
> - **手写的（hand-rolled）**：不靠类型帮忙，一个字段一个字段亲手拼 JSON 的写法，比如本章开头那段 C 代码。

---

## 镜子：客户端和服务端的模式对照表

先打个比方。

> **💡 生活比喻**
> 同一家快递店，收件和寄件是两道方向相反的关口。
>
> - 收件：外面送来一个箱子，你不知道里面装的是什么。所以要拆开来验货，验过了，才当自己家的东西用。这是客户端在做的事：JSON 进来，解析成带类型的值。
> - 寄件：东西本来就是自己家里验收过的。你要做的是按清单打包，该放的一样都不能漏，然后封箱发出去。这是服务端在做的事：手里带类型的值，打包成 JSON 发出去。
>
> 对应到程序里：收件时的验货，是“解析，而不是验证”；寄件时按清单打包、不漏东西，是“构造，而不是序列化”。

第 17 章讲的是收件那一头，这一章讲的是寄件那一头。下面这张表把两边一左一右对着看：

| 关注点 | 客户端（第 17 章） | 服务端（本章） |
|---------|---------------|----------------------|
| **边界的方向** | 往里进：JSON → 带类型的值 | 往外出：带类型的值 → JSON |
| **核心原则** | “解析，而不是验证”（Parse, don't validate） | “构造，而不是序列化”（Construct, don't serialize） |
| **字段是否齐全** | `TryFrom` 检查必填字段都在 | 建造者的类型状态把 `.build()` 卡在“必填字段都填好了”上 |
| **单位安全** | 读的时候 `Celsius` ≠ `Rpm` | 写的时候 `Celsius` ≠ `Rpm` |
| **权限 / 可用性** | 能力令牌把住“能不能发这个请求” | 可用性令牌把住“能不能用这个数据来源” |
| **数据来源** | 单一来源（BMC） | 多个来源（SMBIOS、传感器、SEL、PCIe ...） |
| **schema 版本** | 幻影类型防止访问不支持的字段 | 幻影类型强制提供这个版本要求的字段 |
| **动作** | 客户端发带类型的动作 POST | 服务端通过 `RedfishAction` trait 校验并分派 |
| **健康状态** | 读 `Status.Health`，直接相信它 | 通过带类型的汇总算出 `Status.Health` |
| **错误的扩散** | 一次解析出错 → 一个客户端出错 | 一次序列化出错 → 每一个客户端都看到错误的数据 |

> **📖 名词解释**
> - **往里进 / 往外出（inbound / outbound）**：数据穿过边界（程序和外界打交道的门口）的两个方向。往里进，是外面的数据进来；往外出，是程序的数据发出去。
> - **`TryFrom`**：标准库里的一份能力清单，意思是“可以试着从另一种类型的值转过来，转不成会说明原因”。客户端靠它检查必填字段在不在。
> - **POST**：HTTP 请求的一种动作，意思是“交上去，请对方处理”。客户端要服务器做某个动作（比如重置），就发一个 POST。
> - **`Status.Health`**：Redfish 回应里 `Status`（状态）这一项里的 `Health`（健康）字段。
> - **扩散（propagate）**：一个错误影响开来的范围。客户端解析错一次，只连累它自己；服务端序列化错一次，所有来问的客户端都跟着拿到错的数据。

这两章合起来，是一个完整的故事。第 17 章说的是：*“我拿进来用的每一份回应，都经过类型检查。”* 这一章说的是：*“我发出去的每一份回应，都经过类型检查。”* 同样这几个模式，两个方向上都行得通——你站在线路（wire）的哪一头，类型系统既不知道，也不在乎。

## 关键要点

1. **“构造，而不是序列化”** 是“解析，而不是验证”在服务端的镜像——用建造者的类型状态，让 `.build()` 只有在所有必填字段都填好时才存在。
2. **来源可用性令牌证明“初始化已经做过”**——还是第 4 章那套能力令牌的模式，只是换个用途：证明某个数据来源已经准备好了。
3. **量纲类型同时保护生产方和使用方**——把 `Rpm` 填进 `ReadingCelsius` 字段，得到的是一个编译错误，而不是客户报上来的一个 bug。
4. **健康状态汇总是一次带类型的折叠**——`HealthValue` 上的 `Ord`，再加上把每个来源都明确地传进来，意味着“忘了把电源（PSU）的状态算进去”这种错，编译器抓得到。
5. **在类型层面给 schema 定版本**——幻影类型参数让“某个版本才有的字段”在编译的时候出现，或者消失。
6. **动作分派把第 2 章的模式反过来用**——`serde` 把载荷反序列化成一个带类型的 `Params` 结构体；再对枚举变体做穷尽匹配。这意味着：每添一个新的 `ResetType`，每个处理函数都被迫跟着更新。
7. **服务端的 bug 会扩散到每一个客户端**——正因为这样，在生产方这一侧做到编译期正确，比在使用方那一侧还要紧。

> **📖 名词解释**
> - **使用方（consumer）/ 生产方（producer）**：使用方是拿到数据去用的一方，这里是客户端；生产方是造出数据、发出去的一方，这里是服务端。
> - **折叠（fold）**：把一串值一项一项合起来，最后只剩一个值。这里的做法是取其中最差的一个。
> - **`Ord`**：一张“能比较大小”的能力清单。`HealthValue` 上比出来是 OK < Warning < Critical，所以“最大的”就是“最差的”。

---
