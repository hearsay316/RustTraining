# 类型化的命令接口——请求决定回应 🟡

> **你将学到什么：** 命令 trait 上的关联类型（associated type）是怎样在编译期把“请求”和“回应”绑在一起的。有了这层绑定，IPMI、Redfish、NVMe 这几种协议里的三类 bug 就写不出来了：解析对不上、单位搞混、类型被悄悄转换。
>
> **另请参阅：** [第 1 章](ch01-the-philosophy-why-types-beat-tests.md)（讲背后的思想）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（量纲类型，也就是带单位的类型）、[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（经过校验的边界）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（综合运用）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **关联类型（associated type）**：清单上留的一个空，谁来照着做，谁就把它填上，填进去的是一个类型。这一章里这个空叫 `Response`，意思是“这条命令会返回什么类型”。
> - **编译期 / 运行时**：编译期是程序还没跑、编译器正在检查代码的时候，好比做菜前对着菜谱逐行核对；运行时是程序真正跑起来的时候，好比真正开火炒菜。
> - **协议（protocol）**：两台设备（或两段程序）之间约好的通信规矩。
> - **IPMI、Redfish、NVMe Admin、PLDM**：四种管理硬件的协议。IPMI 和 PLDM 用来管理服务器这类硬件；Redfish 也是管理服务器的，走的是网络，用的是网页地址加 JSON 数据的办法；NVMe 是和固态硬盘打交道的协议，NVMe Admin 是其中偏“管理”的那一类命令，比如问硬盘“你是什么型号”。
> - **BMC（Baseboard Management Controller，主板管理控制器）**：服务器主板上一块独立的小电脑。操作系统关了机它也在干活：量温度、看风扇、让你远程管理这台机器。IPMI 命令多半就是发给它的。

## 没有类型的泥潭

大多数硬件管理软件栈（stack，指一整套配合着干活的软件）——IPMI、Redfish、NVMe Admin、PLDM——刚起步时都是 `raw bytes in → raw bytes out`（原始字节进，原始字节出）。这样一来，就会冒出一类 bug，测试只能查出其中一部分：

先打个比方。

> **💡 生活比喻**
> 想象一台没有说明书的测量仪，屏幕上只显示一个数字，量的是什么全看你按了哪个键。按“身高”，它显示 170；按“体重”，它显示 60。数字长得一模一样，要不要再乘一乘、除一除，也全凭你记得自己按的是哪个键。一旦记错，你就会拿“身高 170”去和“体重 60”比大小，还觉得挺有道理。
>
> 对应到程序里：这台测量仪是 `raw_command`；你按的键是传给它的两个号码 `net_fn` 和 `cmd`；屏幕上的数字是它交回来的一串字节 `Vec<u8>`；那个荒唐的比较，就是下面代码里的 bug。

```rust,ignore
use std::io;

struct BmcRaw { /* ipmitool 的句柄（handle）：拿着它才能指挥 ipmitool 这个工具 */ }

impl BmcRaw {
    fn raw_command(&self, net_fn: u8, cmd: u8, data: &[u8]) -> io::Result<Vec<u8>> {
        // ……在这里去调用外部工具 ipmitool……
        Ok(vec![0x00, 0x19, 0x00]) // 假数据，占位用（stub）
    }
}

fn diagnose_thermal(bmc: &BmcRaw) -> io::Result<()> {
    let raw = bmc.raw_command(0x04, 0x2D, &[0x20])?;
    let cpu_temp = raw[0] as f64;        // 🤞 字节 0 就是读数吗？

    let raw = bmc.raw_command(0x04, 0x2D, &[0x30])?;
    let fan_rpm = raw[0] as u32;         // 🐛 风扇转速其实占 2 个字节，小端序（LE）

    let raw = bmc.raw_command(0x04, 0x2D, &[0x40])?;
    let voltage = raw[0] as f64;         // 🐛 还要除以 1000

    if cpu_temp > fan_rpm as f64 {       // 🐛 拿温度（°C）去和转速（RPM）比大小
        println!("uh oh");
    }

    log_temp(voltage);                   // 🐛 把电压（伏特）当成温度传了进去
    Ok(())
}

fn log_temp(t: f64) { println!("Temp: {t}°C"); }
```

看代码时请留意 `raw[0] as f64` 这种写法。它是一次**强制类型转换（cast）**：把第一个字节的值直接变成一个带小数的数字。编译器照做不误，不会问你“这个数是温度、转速，还是电压”。开头说的“类型被悄悄转换”，指的就是它。

| 编号 | bug | 什么时候被发现的 |
|---|---|------------|
| 1 | 风扇转速按 1 个字节解析，其实要 2 个字节 | 生产环境里，凌晨 3 点 |
| 2 | 电压没有换算刻度（没除以 1000） | 每一个电源（PSU）都被报成电压过高 |
| 3 | 拿温度（°C）去和转速（RPM）比大小 | 也许永远发现不了 |
| 4 | 把电压值传给了记录温度的函数 | 6 个月以后，有人在翻看历史数据 |

**根源：** 所有数据走的都是同一条路：`Vec<u8>` → `f64` → 祈祷。

> **📖 名词解释**
> - **字节（byte）**：电脑存放和传递数据的小格子，每格装一个 0 到 255 之间的整数。`u8` 就是“一格字节”的类型，`Vec<u8>` 就是“一串字节”。
> - **十六进制**：`0x` 开头的数是十六进制写法（逢十六进一），比如 `0x19` 就是十进制的 25。
> - **传感器（sensor）**：硬件上负责测量的小元件，比如量温度、量风扇转速、量电压。它量出来的数叫读数（reading）。
> - **RPM**：每分钟转多少圈，衡量风扇转速的单位。
> - **PSU（power supply unit，电源）**：机箱里负责给各个部件供电的那块电源。
> - **生产环境（production）**：程序正式上线、真实用户正在用的环境。
> - **句柄（handle）**：程序里的一张“凭条”，拿着它就能找到并操作某个东西。
> - **`ipmitool`**：一个现成的命令行工具，专门用来向支持 IPMI 的设备发命令。

## 类型化的命令模式

> **💡 生活比喻**
> 把每种读数各装进一个贴了标签的盒子。“摄氏度”盒子里只放温度，“转速”盒子里只放转速。想拿两个盒子里的数做比较，得先把标签对上；标签对不上，这一步就做不成。
>
> 对应到程序里：贴了标签的盒子就是接下来要建的新类型（newtype），比如 `Celsius` 和 `Rpm`；“这一步做不成”，就是编译器报错。

### 第 1 步——给每种量各建一个新类型（newtype）

```rust,ignore
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rpm(pub u32);  // 选 u32：IPMI 传感器的原始读数（整数，单位是 RPM）

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f64);
```

这几行只做了一件事：给四种量各起一个新类型。拿 `pub struct Celsius(pub f64);` 来读：`Celsius` 是一个结构体，里面只装一个 `f64`；括号里的 `pub` 表示这个值是公开的，外面能直接读到。`Rpm`、`Volts`、`Watts` 也一样，只是里面装的类型不同。

> **📖 名词解释**
> - **结构体（struct）**：把一个或几个值打包在一起，起个名字，做成一种新类型。
> - **新类型（newtype）**：把一个现成的类型装进一个新的结构体，再起一个贴切的新名字。从这以后，“摄氏度”和“转速”就是两种不同的类型，不能混着用：不能互相比大小，也不能把一个交给非要另一个不可的函数。
> - **内部类型（inner type）**：新类型里面装着的那个类型。`Rpm(u32)` 的内部类型就是 `u32`。
> - **`#[derive(...)]`**：让编译器自动替这个结构体实现几种现成功能的标记。`Debug` 表示“能打印出来看”；`Clone` 和 `Copy` 表示“能复制”；`PartialEq` 表示“能用 `==` 判断是否相等”；`PartialOrd` 表示“能比大小”。
> - **`f64` 和 `u32`**：Rust 自带的两种数字类型。`f64` 能装带小数的数；`u32` 只装 0 和正整数。

> **关于 `Rpm(u32)` 和 `Rpm(f64)` 的说明：** 在这一章里，内部类型是 `u32`，因为 IPMI 传感器的读数是整数。在第 6 章（量纲分析，Dimensional Analysis）里，`Rpm` 用的是 `f64`，为的是支持算术运算（求平均、按比例换算）。两种写法都成立——不管内部类型是什么，新类型都能防止不同单位搞混。

### 第 2 步——命令 trait（按类型分派）

> **💡 生活比喻**
> 想一台自动售货机，每个按钮旁边都印着商品的图片。按 A1，掉下来的一定是矿泉水；按 B3，掉下来的一定是薯片。你不用拆开机器去猜：看按钮，就知道会得到什么。
>
> 对应到程序里：按钮是一条命令，也就是一个结构体，比如 `ReadTemp`；按钮旁印的图片是它的关联类型 `Response`，比如 `Celsius`；按下按钮是调用 `execute()`；掉下来的商品是 `execute()` 交回来的值。

关键是关联类型 `Response`——它把每个命令结构体和它的返回类型绑在一起。每个实现这个 trait 的结构体，都要把 `Response` 钉在一个具体的领域类型上（比如 `Celsius`），所以 `execute()` 返回的永远正好是那个对的类型：

```rust,ignore
pub trait IpmiCmd {
    /// “类型索引”——它决定 execute() 返回什么类型。
    type Response;

    fn net_fn(&self) -> u8;
    fn cmd_byte(&self) -> u8;
    fn payload(&self) -> Vec<u8>;

    /// 解析都封装在这里——每条命令都清楚自己的字节是怎么排的。
    fn parse_response(&self, raw: &[u8]) -> io::Result<Self::Response>;
}
```

> **📖 名词解释**
> - **分派（dispatch）**：程序决定“这一次到底执行哪段代码”。“按类型分派（type-indexed dispatch）”是说：拿命令的类型当查目录用的索引，是什么样的命令，就对应什么样的回应。
> - **`impl ... for ...`**：“给某个类型实现某个 trait”的那段代码，清单上的事都在这里一件件做出来。
> - **方法（method）**：写在 trait 清单里或类型里的函数，比如 `net_fn()`。
> - **封装（encapsulation）**：把一件事的细节收进一个地方，外面只管调用，不用知道细节。
> - **`Self`**：在 trait 里写 `Self`，指的就是“正在实现这个 trait 的那个类型”。所以 `Self::Response` 就是它在 `Response` 这个空里填上的类型。
> - **`net_fn`、`cmd_byte`、`payload`**：发一条 IPMI 命令要带的三样东西：功能号、命令号、要发送的数据。前两个告诉 BMC“我要做哪件事”，`payload` 是附带的数据。

### 第 3 步——每条命令一个结构体

```rust,ignore
pub struct ReadTemp { pub sensor_id: u8 }
impl IpmiCmd for ReadTemp {
    type Response = Celsius;
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.sensor_id] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Celsius> {
        if raw.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty response"));
        }
        // 说明：第 1 章那个不用类型的例子里写的是 `raw[0] as i8 as f64`（带符号），
        // 因为那个函数只是在演示通用的解析写法，手头没有 SDR 的说明信息（元数据）。
        // 这里用不带符号的写法（`as f64`），是因为 IPMI 规范 §35.5 里的
        // SDR 线性化公式，会把不带符号的原始读数换算成校准后的数值。
        // 在正式产品里，要套用完整的 SDR 公式：
        // result = (M × raw + B) × 10^(R_exp)。
        Ok(Celsius(raw[0] as f64))  // 不带符号的原始字节，按 SDR 公式换算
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
            return Err(io::Error::new(io::ErrorKind::InvalidData,
                format!("fan speed needs 2 bytes, got {}", raw.len())));
        }
        Ok(Rpm(u16::from_le_bytes([raw[0], raw[1]]) as u32))
    }
}

pub struct ReadVoltage { pub rail: u8 }
impl IpmiCmd for ReadVoltage {
    type Response = Volts;
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.rail] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Volts> {
        if raw.len() < 2 {
            return Err(io::Error::new(io::ErrorKind::InvalidData,
                format!("voltage needs 2 bytes, got {}", raw.len())));
        }
        Ok(Volts(u16::from_le_bytes([raw[0], raw[1]]) as f64 / 1000.0))
    }
}
```

> **📖 名词解释**
> - **`io::Result<T>`**：标准库里表示“一次操作成功了还是失败了”的类型。成功时里面是 `Ok`，装着结果；失败时里面是 `Err`，装着错误。
> - **`?`**：跟在函数调用后面的运算符。结果是 `Ok`，就把里面的值取出来继续往下走；结果是 `Err`，就把这个错误交给上一层，自己不再往下执行。
> - **小端序（little-endian，简称 LE）**：一个数占好几个字节时，哪个字节在前、哪个在后，得有约定。小端序是“小的那一半在前”：字节 `0x00` 和 `0x19` 按小端序拼起来是 `0x1900`，也就是十进制的 6400。`u16::from_le_bytes` 就是“按小端序把两个字节拼成一个 16 位的整数”。
> - **`io::ErrorKind`**：一个枚举（enum，“多选一”的盒子），每一种情况代表一种出错的原因。代码里用到的 `InvalidData`（数据无效）和 `NotFound`（没找到）是其中的两种。
> - **SDR（Sensor Data Record，传感器数据记录）**：IPMI 里给每个传感器准备的“说明书”，上面记着这个传感器量的是什么、读数要怎么换算。
> - **线性化（linearization）**：按 SDR 里的公式，把传感器交来的原始读数换算成校准后的数值。
> - **电源轨（rail）**：主板上一条独立的供电线路，比如“12 伏那一路”。`ReadVoltage` 里的 `rail` 就是它的编号。

### 第 4 步——执行器（一个 `dyn` 都不用，靠单态化）

```rust,ignore
pub struct BmcConnection { pub timeout_secs: u32 }

impl BmcConnection {
    pub fn execute<C: IpmiCmd>(&self, cmd: &C) -> io::Result<C::Response> {
        let raw = self.raw_send(cmd.net_fn(), cmd.cmd_byte(), &cmd.payload())?;
        cmd.parse_response(&raw)
    }

    fn raw_send(&self, _nf: u8, _cmd: u8, _data: &[u8]) -> io::Result<Vec<u8>> {
        Ok(vec![0x19, 0x00]) // 假数据，占位用（stub）
    }
}
```

> **💡 生活比喻**
> `execute` 只写了一份，却对所有命令都管用，靠的是泛型。把它想成一张印着空格的表格：“把____命令发给 BMC，拿回____类型的回应”。你用 `ReadTemp` 时，编译器照着空格填一份专用表格；用 `ReadFanSpeed` 时，再填一份。每份表格里填的都是具体类型，所以“拿回的是什么类型”在编译的时候就已经一清二楚。
>
> 对应到程序里：带空格的表格是泛型函数 `execute<C: IpmiCmd>`；空格是类型参数 `C`；“照着空格填一份专用表格”，就是单态化。

> **📖 名词解释**
> - **执行器（executor）**：真正把命令发出去、再把回应交回来的那段代码。这里是 `execute()`。
> - **泛型（generics）**：带“空格”的代码模板，用的时候把具体类型填进去。
> - **trait 约束（trait bound）**：写在空格旁的条件。`C: IpmiCmd` 的意思是“填进 `C` 的类型必须实现了 `IpmiCmd`”。
> - **`C::Response`**：填进 `C` 的那个类型在 `Response` 这个空里填的类型。填进来的是 `ReadTemp`，它就是 `Celsius`。
> - **单态化（monomorphisation）**：编译的时候，编译器为每一种填进来的具体类型各抄一份专用代码。
> - **`dyn`**：另一种写法的标记，叫 trait 对象：不填具体类型，等程序跑起来再查“这是哪种命令、该调用谁”。这一步一个 `dyn` 都没用。

### 第 5 步——四个 bug 全都变成编译错误

```rust,ignore
fn diagnose_thermal_typed(bmc: &BmcConnection) -> io::Result<()> {
    let cpu_temp: Celsius = bmc.execute(&ReadTemp { sensor_id: 0x20 })?;
    let fan_rpm:  Rpm     = bmc.execute(&ReadFanSpeed { fan_id: 0x30 })?;
    let voltage:  Volts   = bmc.execute(&ReadVoltage { rail: 0x40 })?;

    // Bug #1 —— 不可能再犯：解析代码只写在 ReadFanSpeed::parse_response 里
    // Bug #2 —— 不可能再犯：单位换算只写在 ReadVoltage::parse_response 里

    // Bug #3 —— 编译错误：
    // if cpu_temp > fan_rpm { }
    //    ^^^^^^^^   ^^^^^^^ Celsius 对 Rpm → 编译器报“mismatched types”（类型不匹配）❌

    // Bug #4 —— 编译错误：
    // log_temperature(voltage);
    //                 ^^^^^^^ 这里是 Volts，可函数要的是 Celsius ❌

    if cpu_temp > Celsius(85.0) { println!("CPU overheating: {:?}", cpu_temp); }
    if fan_rpm < Rpm(4000)      { println!("Fan too slow: {:?}", fan_rpm); }

    Ok(())
}

fn log_temperature(t: Celsius) { println!("Temp: {:?}", t); }
fn log_voltage(v: Volts)       { println!("Voltage: {:?}", v); }
```

回头对照前面那张表：第 3、4 号 bug 现在编译器会直接拦下。第 1、2 号 bug 更彻底，连写错的机会都没有了——调用的人手里只有 `Celsius`、`Rpm`、`Volts` 这样的值，根本碰不到原始字节。

要和一个固定的数比较，也得先说清这个数是什么单位：`Celsius(85.0)` 是“85 摄氏度”，`Rpm(4000)` 是“每分钟 4000 转”。

## IPMI：读传感器，绝不会搞混

要新增一种传感器，只需要写一个结构体，再加一个 impl——解析代码不会散落到各处：

```rust,ignore
pub struct ReadPowerDraw { pub domain: u8 }
impl IpmiCmd for ReadPowerDraw {
    type Response = Watts;
    fn net_fn(&self) -> u8 { 0x04 }
    fn cmd_byte(&self) -> u8 { 0x2D }
    fn payload(&self) -> Vec<u8> { vec![self.domain] }
    fn parse_response(&self, raw: &[u8]) -> io::Result<Watts> {
        if raw.len() < 2 {
            return Err(io::Error::new(io::ErrorKind::InvalidData,
                format!("power draw needs 2 bytes, got {}", raw.len())));
        }
        Ok(Watts(u16::from_le_bytes([raw[0], raw[1]]) as f64))
    }
}

// 每一处写 bmc.execute(&ReadPowerDraw { domain: 0 }) 的调用，
// 都会自动拿回 Watts——别处一行解析代码都不用写
```

### 每条命令单独测试

“单独测试”的意思是：不接真的硬件，也不经过 `BmcConnection`，只给命令喂一串准备好的字节，看它解析出来的值对不对。下面三个测试分别检查：温度按 1 个字节解析；转速按 2 个字节、小端序解析；电压把毫伏换算成伏特。

> **💡 生活比喻**
> 想练习“去银行办业务时该怎么填单、怎么核对回执”，不用真跑一趟银行。请一位同学扮成柜员，事先跟他约好：“我递 20 号单子，你就把这张回执给我。”这样练的是自己这一边的流程，不受真银行排队、下班的影响。
>
> 对应到程序里：扮柜员的同学是 `StubBmc`；约好的回执是 `responses` 这张表里事先准备好的字节；你递的单子是 `ReadTemp { sensor_id: 0x20 }` 这样的命令。

> **📖 名词解释**
> - **替身（stub）**：测试时用来顶替真东西的假实现。`StubBmc` 是假的 BMC：你问它某个编号，它就把你事先准备好的那串字节交出来。
> - **`#[cfg(test)]`**：写在代码上的标记，意思是“下面这一段只在跑测试时才编译”。
> - **`HashMap`**：一张查找表，给一个键（key），查出对应的值。`responses: HashMap<u8, Vec<u8>>` 的意思是：键是一个字节（命令数据的第一个字节），值是一串字节（准备好的回应）。
> - **`.unwrap()`**：结果是 `Ok`，就把里面的值取出来；结果是 `Err`，就让测试当场失败。
> - **`assert_eq!(a, b)` 和 `assert!(条件)`**：断言。前一个要求两个值相等，后一个要求括号里的条件成立；不满足，测试就失败。
> - **`v.0`**：取 `Volts(...)` 里装着的那个 `f64`。`.0` 的意思是“第 0 个字段”，也就是这个结构体里唯一的那一个。

```rust,ignore
#[cfg(test)]
mod tests {
    use super::*;

    struct StubBmc {
        responses: std::collections::HashMap<u8, Vec<u8>>,
    }

    impl StubBmc {
        fn execute<C: IpmiCmd>(&self, cmd: &C) -> io::Result<C::Response> {
            let key = cmd.payload()[0];
            let raw = self.responses.get(&key)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no stub"))?;
            cmd.parse_response(raw)
        }
    }

    #[test]
    fn read_temp_parses_raw_byte() {
        let bmc = StubBmc {
            responses: [(0x20, vec![0x19])].into(), // 十进制的 25 = 0x19
        };
        let temp = bmc.execute(&ReadTemp { sensor_id: 0x20 }).unwrap();
        assert_eq!(temp, Celsius(25.0));
    }

    #[test]
    fn read_fan_parses_two_byte_le() {
        let bmc = StubBmc {
            responses: [(0x30, vec![0x00, 0x19])].into(), // 0x1900 = 6400
        };
        let rpm = bmc.execute(&ReadFanSpeed { fan_id: 0x30 }).unwrap();
        assert_eq!(rpm, Rpm(6400));
    }

    #[test]
    fn read_voltage_scales_millivolts() {
        let bmc = StubBmc {
            responses: [(0x40, vec![0xE8, 0x2E])].into(), // 0x2EE8 = 12008 毫伏（mV）
        };
        let v = bmc.execute(&ReadVoltage { rail: 0x40 }).unwrap();
        assert!((v.0 - 12.008).abs() < 0.001);
    }
}
```

## Redfish：照着 schema（格式说明书）定类型的 REST 端点

先打个比方。

> **💡 生活比喻**
> Redfish 像一家按国家标准印体检表的医院：表上有哪些栏目、每一栏填数字还是填文字，标准都事先定好了。那张空白表格的样式，就是 schema。你照着栏目做一个登记册，收到的数据就能一格对一格地抄进去，不会抄错行。
>
> 对应到程序里：登记册是 `ThermalResponse` 这样的 struct；替你把收到的数据一格一格填进登记册的办事员，叫 serde。

Redfish 和类型化命令模式更是天生一对——它的每一个端点，返回的数据都有一份 DMTF 组织制定的 JSON schema 规定格式：

```rust,ignore
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ThermalResponse {
    #[serde(rename = "Temperatures")]
    pub temperatures: Vec<RedfishTemp>,
    #[serde(rename = "Fans")]
    pub fans: Vec<RedfishFan>,
}

#[derive(Debug, Deserialize)]
pub struct RedfishTemp {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadingCelsius")]
    pub reading: f64,
    #[serde(rename = "UpperThresholdCritical")]
    pub critical_hi: Option<f64>,
    #[serde(rename = "Status")]
    pub status: RedfishHealth,
}

#[derive(Debug, Deserialize)]
pub struct RedfishFan {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Reading")]
    pub rpm: u32,
    #[serde(rename = "Status")]
    pub status: RedfishHealth,
}

#[derive(Debug, Deserialize)]
pub struct PowerResponse {
    #[serde(rename = "Voltages")]
    pub voltages: Vec<RedfishVoltage>,
    #[serde(rename = "PowerSupplies")]
    pub psus: Vec<RedfishPsu>,
}

#[derive(Debug, Deserialize)]
pub struct RedfishVoltage {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "ReadingVolts")]
    pub reading: f64,
    #[serde(rename = "Status")]
    pub status: RedfishHealth,
}

#[derive(Debug, Deserialize)]
pub struct RedfishPsu {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "PowerOutputWatts")]
    pub output_watts: Option<f64>,
    #[serde(rename = "Status")]
    pub status: RedfishHealth,
}

#[derive(Debug, Deserialize)]
pub struct ProcessorResponse {
    #[serde(rename = "Model")]
    pub model: String,
    #[serde(rename = "TotalCores")]
    pub cores: u32,
    #[serde(rename = "Status")]
    pub status: RedfishHealth,
}

#[derive(Debug, Deserialize)]
pub struct RedfishHealth {
    #[serde(rename = "State")]
    pub state: String,
    #[serde(rename = "Health")]
    pub health: Option<String>,
}

/// 类型化的 Redfish 端点——每一个端点都知道自己的响应类型。
pub trait RedfishEndpoint {
    type Response: serde::de::DeserializeOwned;
    fn method(&self) -> &'static str;
    fn path(&self) -> String;
}

pub struct GetThermal { pub chassis_id: String }
impl RedfishEndpoint for GetThermal {
    type Response = ThermalResponse;
    fn method(&self) -> &'static str { "GET" }
    fn path(&self) -> String {
        format!("/redfish/v1/Chassis/{}/Thermal", self.chassis_id)
    }
}

pub struct GetPower { pub chassis_id: String }
impl RedfishEndpoint for GetPower {
    type Response = PowerResponse;
    fn method(&self) -> &'static str { "GET" }
    fn path(&self) -> String {
        format!("/redfish/v1/Chassis/{}/Power", self.chassis_id)
    }
}

pub struct GetProcessor { pub system_id: String, pub proc_id: String }
impl RedfishEndpoint for GetProcessor {
    type Response = ProcessorResponse;
    fn method(&self) -> &'static str { "GET" }
    fn path(&self) -> String {
        format!("/redfish/v1/Systems/{}/Processors/{}", self.system_id, self.proc_id)
    }
}

pub struct RedfishClient {
    pub base_url: String,
    pub auth_token: String,
}

impl RedfishClient {
    pub fn execute<E: RedfishEndpoint>(&self, endpoint: &E) -> io::Result<E::Response> {
        let url = format!("{}{}", self.base_url, endpoint.path());
        let json_bytes = self.http_request(endpoint.method(), &url)?;
        serde_json::from_slice(&json_bytes)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    fn http_request(&self, _method: &str, _url: &str) -> io::Result<Vec<u8>> {
        Ok(vec![]) // 占位的假实现（stub）——真正的实现会用 reqwest 或 hyper 这两个网络库
    }
}

// 用法——类型齐全，代码自己就能说明自己
fn redfish_pre_flight(client: &RedfishClient) -> io::Result<()> {
    let thermal: ThermalResponse = client.execute(&GetThermal {
        chassis_id: "1".into(),
    })?;
    let power: PowerResponse = client.execute(&GetPower {
        chassis_id: "1".into(),
    })?;

    // ❌ 编译错误——不能把 PowerResponse 交给一个检查温度的函数：
    // check_thermals(&power);  → 编译器报错："expected ThermalResponse, found PowerResponse"
    //   （意思是：要的是 ThermalResponse，你给的却是 PowerResponse）

    for temp in &thermal.temperatures {
        if let Some(crit) = temp.critical_hi {
            if temp.reading > crit {
                println!("CRITICAL: {} at {}°C (threshold: {}°C)",
                    temp.name, temp.reading, crit);
            }
        }
    }
    Ok(())
}
```

和前半章一样，这里先定义“请求”的类型（`GetThermal`、`GetPower`、`GetProcessor`），再让每个请求用关联类型 `Response` 说出自己的响应类型。`RedfishEndpoint` 和 `IpmiCmd` 是同一个形状，只是 IPMI 命令报的是两个编号（`net_fn()` 和 `cmd_byte()`），Redfish 端点报的是请求方式 `method()` 和地址 `path()`。

不一样的地方在解析：手写的 `parse_response` 不见了，这一步交给了 serde。你只要把响应写成一个 struct，再用 `#[serde(rename = "...")]` 标出“这个字段对应 JSON 里的哪个名字”，`execute` 里那句 `serde_json::from_slice` 就会替你把活干完。下面几样是新东西：

- `#[derive(Debug, Deserialize)]`：让编译器自动生成“拆包”的代码。拆包（反序列化，Deserialize）就是把 JSON 文字还原成 struct。
- `#[serde(rename = "Temperatures")]`：Rust 里字段名习惯小写开头（`temperatures`），JSON 里的名字却大写开头（`"Temperatures"`）。这一行是在告诉 serde：这两个名字说的是同一栏。
- `Option<f64>`：盒子里可能有，也可能没有。比如 `critical_hi`，有的传感器没有“严重上限”这一栏，它就是 `None`。
- `type Response: serde::de::DeserializeOwned;`：给关联类型加了一个条件——`Response` 必须是 serde 能从 JSON 文字还原出来的类型（`Owned` 是说还原出来的数据归它自己所有，不向输入的文字借用）。不然 `execute` 里就没法拆包。
- `.map_err(|e| ...)`：万一拆包失败，把 serde 给的错误改包成 `io::Error` 再往外交，这样函数照样只返回一种错误类型。

> **📖 名词解释**
> - **Redfish**：一种管理服务器硬件的协议。它不自己拼字节，而是像浏览器访问网页那样发网络请求（HTTP），数据用 JSON 写。
> - **DMTF（Distributed Management Task Force）**：一个制定行业标准的组织，Redfish 标准就是它定的。
> - **JSON**：一种用文字写数据的格式，像一张填好的表：每一项有名字、有值。
> - **schema（模式）**：规定“数据长什么样”的说明书：有哪些栏目，每一栏是什么类型。
> - **REST / 端点（endpoint）**：Redfish 这类网络接口的叫法。端点就是服务器上一个固定的地址，你向它要某一种数据。`GET` 是 HTTP 请求的一种，意思是“我只是来读数据的”。
> - **serde**：一个专门“打包”和“拆包”的 crate。打包叫序列化（Serialize），拆包叫反序列化（Deserialize）。`serde_json` 是它处理 JSON 的那一部分。
> - **`#[derive(...)]`**：让编译器替你自动写出某种代码的指令。
> - **stub（桩）**：先占个位的假实现。它不真的干活，只让代码能编译通过。
> - **`"1".into()`**：把一段文字 `"1"` 变成 `String` 类型。
> - **`if let Some(crit) = ...`**：盒子里有东西就取出来，叫它 `crit`，再做花括号里的事；盒子是空的就跳过。

## NVMe 管理命令：Identify 不会返回日志页

先打个比方。

> **💡 生活比喻**
> 仓库管理员只认单子上的编号：06 号是“查货物清单”，02 号是“查健康记录”。不管你递的是哪种单子，他办完以后一律递给你同一个空盒子，里面装着 4 KB 的纸。纸上每一行写的是什么，他不管，全靠你自己记得“这次我是来查货物清单的，要按清单的格式读”。要是你记错了，拿健康记录的格式去读一张货物清单，读出来的每个数都是错的，而你自己一点也察觉不到。
>
> 对应到程序里：单子上的编号是操作码（opcode）；那个 4 KB 的盒子是完成缓冲区（completion buffer）；“按哪种格式读”，就是把哪一种 struct 盖在这段字节上（overlay）。

NVMe 的管理命令（admin 命令）也是同样的形状。控制器（controller）靠操作码区分不同的命令；可是用 C 语言写的时候，调用的人必须自己记住该把哪一种 struct 盖在那块 4 KB 的完成缓冲区上。换成类型化命令模式，这件事想弄错都弄错不了：

```rust,ignore
use std::io;

/// NVMe 管理命令的 trait——和 IpmiCmd 是同一个形状。
pub trait NvmeAdminCmd {
    type Response;
    fn opcode(&self) -> u8;
    fn parse_completion(&self, data: &[u8]) -> io::Result<Self::Response>;
}

// ── Identify（查设备信息，操作码 0x06）──

#[derive(Debug, Clone)]
pub struct IdentifyResponse {
    pub model_number: String,   // 第 24–63 字节
    pub serial_number: String,  // 第 4–23 字节
    pub firmware_rev: String,   // 第 64–71 字节
    pub total_capacity_gb: u64,
}

pub struct Identify {
    pub nsid: u32, // 0 代表控制器本身，大于 0 代表某个命名空间（namespace）
}

impl NvmeAdminCmd for Identify {
    type Response = IdentifyResponse;
    fn opcode(&self) -> u8 { 0x06 }
    fn parse_completion(&self, data: &[u8]) -> io::Result<IdentifyResponse> {
        if data.len() < 4096 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "short identify"));
        }
        Ok(IdentifyResponse {
            serial_number: String::from_utf8_lossy(&data[4..24]).trim().to_string(),
            model_number: String::from_utf8_lossy(&data[24..64]).trim().to_string(),
            firmware_rev: String::from_utf8_lossy(&data[64..72]).trim().to_string(),
            total_capacity_gb: u64::from_le_bytes(
                data[280..288].try_into().unwrap()
            ) / (1024 * 1024 * 1024),
        })
    }
}

// ── Get Log Page（读日志页，操作码 0x02）──

#[derive(Debug, Clone)]
pub struct SmartLog {
    pub critical_warning: u8,
    pub temperature_kelvin: u16,
    pub available_spare_pct: u8,
    pub data_units_read: u128,
}

pub struct GetLogPage {
    pub log_id: u8, // 0x02 代表 SMART/Health（健康状态日志页）
}

impl NvmeAdminCmd for GetLogPage {
    type Response = SmartLog;
    fn opcode(&self) -> u8 { 0x02 }
    fn parse_completion(&self, data: &[u8]) -> io::Result<SmartLog> {
        if data.len() < 512 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "short log page"));
        }
        Ok(SmartLog {
            critical_warning: data[0],
            temperature_kelvin: u16::from_le_bytes([data[1], data[2]]),
            available_spare_pct: data[3],
            data_units_read: u128::from_le_bytes(data[32..48].try_into().unwrap()),
        })
    }
}

// ── 执行器 ──

pub struct NvmeController { /* fd、BAR 等 */ }

impl NvmeController {
    pub fn admin_cmd<C: NvmeAdminCmd>(&self, cmd: &C) -> io::Result<C::Response> {
        let raw = self.submit_and_wait(cmd.opcode())?;
        cmd.parse_completion(&raw)
    }

    fn submit_and_wait(&self, _opcode: u8) -> io::Result<Vec<u8>> {
        Ok(vec![0u8; 4096]) // 占位的假实现（stub）——真正的实现会先敲“门铃”（doorbell）通知控制器有新命令，再等完成队列（CQ）里出现这一条
    }
}

// ── 用法 ──

fn nvme_health_check(ctrl: &NvmeController) -> io::Result<()> {
    let id: IdentifyResponse = ctrl.admin_cmd(&Identify { nsid: 0 })?;
    let smart: SmartLog = ctrl.admin_cmd(&GetLogPage { log_id: 0x02 })?;

    // ❌ 编译错误——Identify 返回的是 IdentifyResponse，不是 SmartLog：
    // let smart: SmartLog = ctrl.admin_cmd(&Identify { nsid: 0 })?;

    println!("{} (FW {}): {}°C, {}% spare",
        id.model_number, id.firmware_rev,
        smart.temperature_kelvin.saturating_sub(273),
        smart.available_spare_pct);

    Ok(())
}
```

和前半章的 `IpmiCmd` 比，`NvmeAdminCmd` 只是换了名字：`opcode()` 相当于 `cmd_byte()`，都是“我是哪条命令”的编号；`parse_completion()` 相当于 `parse_response()`，都是“怎么把原始字节读成有意义的数据”。“字节怎么摆”这件事，只写在每条命令自己的 `parse_completion` 里。所以调用 `admin_cmd` 的人，写明要什么类型，拿到的就是什么类型；要是写错了类型，编译器直接拒绝。

> **📖 名词解释**
> - **NVMe**：和固态硬盘（SSD）说话的一套协议。NVMe Admin 命令是其中的“管理类”命令，不读写文件数据，只做查询设备信息、查看健康状态这类事。
> - **控制器（controller）**：硬盘里负责接收命令、安排执行、报告结果的管理部件。
> - **操作码（opcode）**：一个编号，告诉控制器“我要做哪件事”。每条命令一个号。
> - **完成缓冲区（completion buffer）**：控制器把命令做完以后，存放结果的那块内存。NVMe 这里固定是 4 KB。
> - **overlay（覆盖）**：把一种 struct 的字段布局“盖”在一段原始字节上，按位置读出各个字段。盖错了 struct，读出来的全是错位的数据。
> - **Identify**：NVMe 的一条管理命令，用来查询“你是谁”：型号、序列号、固件版本、容量这些。
> - **Get Log Page（读取日志页）**：NVMe 的一条管理命令，把设备记录的某一“页”日志取回来。`0x02` 号日志页是 SMART/Health，记的是健康状态和温度。
> - **命名空间（namespace，`nsid`）**：NVMe 硬盘划出来的一块块可以单独读写的存储空间。`nsid` 是它的编号。
> - **小端序（little-endian）**：多字节的数，低位字节排在前面。`from_le_bytes` 就是按这个规矩把几个字节拼回一个数。
> - **开尔文（Kelvin）**：一种温度单位，数值比摄氏度大 273 左右。代码里减去 273，粗略换算成摄氏度。
> - **固件（firmware，缩写 FW）**：设备内部自带的程序。代码里的 `firmware_rev` 是固件的版本号。
> - **fd / BAR**：两种和 NVMe 设备打交道的“门路”。fd 是文件描述符，也就是打开设备后拿到的编号；BAR 是设备寄存器映射到内存里的地址。
> - **门铃（doorbell）/ 完成队列（CQ，Completion Queue）**：门铃是主机告诉控制器“有新命令了”的信号；完成队列是控制器报告“哪条命令做完了”的排队处。

三个协议连起来看，是一条**循序渐进的路线**（graduated arc，像一级一级上台阶）。第 7 章讲“经过校验的边界”时，用的也是这一招。表里的“幕”（beat）是讲故事的用语，意思是“第几幕”：

| 幕 | 协议 | 复杂程度 | 它新加了什么 |
|:----:|----------|-----------|--------------|
| 1 | IPMI | 简单：传感器编号 → 读数 | 核心模式：`trait + associated type` |
| 2 | Redfish | REST：端点 → 带类型的 JSON | 接入 serde，按 schema 定型的响应 |
| 3 | NVMe | 二进制：操作码 → 4 KB 的 struct 覆盖 | 原始缓冲区解析，多种 struct 的完成数据 |

一句话读表：三幕的 trait 形状一点没变，变的是“响应怎么解析”——一幕比一幕多一层。

## 扩展：用宏做一套写“命令脚本”的小语言

先打个比方。

> **💡 生活比喻**
> 你每次去银行办三件事，都得分别填三张单子，一张不能少，很麻烦。于是银行印了一种“三合一套票”：你只要在最上面写下“我是谁”和“要办的三件事”，套票就自动替你生成三张完整的单子。
>
> 对应到程序里：套票是宏 `diag_script!`；最上面写的三件事，是 `ReadTemp`、`ReadFanSpeed`、`ReadVoltage` 三条命令；自动生成的三张单子，是三次 `bmc.execute(...)` 调用。

DSL 是 domain-specific language 的缩写，中文叫“领域专用语言”：为某一件事专门设计的一套小写法。这里的小语言只有一种句式：`diag_script!(连接; 命令一, 命令二, 命令三)`。写一行，就等于把三条命令挨个执行了一遍：

```rust,ignore
/// 依次执行一串类型化的 IPMI 命令，把结果装进一个元组返回。
macro_rules! diag_script {
    ($bmc:expr; $($cmd:expr),+ $(,)?) => {{
        ( $( $bmc.execute(&$cmd)?, )+ )
    }};
}

fn full_pre_flight(bmc: &BmcConnection) -> io::Result<()> {
    let (temp, rpm, volts) = diag_script!(bmc;
        ReadTemp     { sensor_id: 0x20 },
        ReadFanSpeed { fan_id:    0x30 },
        ReadVoltage  { rail:      0x40 },
    );
    // 类型：(Celsius, Rpm, Volts)——完全由编译器推断出来；把两条命令对调位置 = 编译错误
    assert!(temp  < Celsius(95.0), "CPU too hot");
    assert!(rpm   > Rpm(3000),     "Fan too slow");
    assert!(volts > Volts(11.4),   "12V rail sagging");
    Ok(())
}
```

宏（macro）是“会写代码的代码”，像印章：编译之前替你盖出一模一样的一段代码。要读懂这个定义，只需要认得三个记号：

- `$bmc:expr`：一个空，名字叫 `bmc`，要填一个表达式（expr，也就是一个能算出值的式子）。
- `$($cmd:expr),+`：一个或多个表达式，用逗号隔开，每一个都叫 `cmd`。外面的 `$( )` 表示“这一段可以重复”。
- `$(,)?`：最后一个命令后面多写一个逗号也行。

`=>` 左边是“空长什么样”，右边是“盖出来的模板”。右边的 `$( $bmc.execute(&$cmd)?, )+` 的意思是：每个 `cmd` 盖一份 `$bmc.execute(&$cmd)?`，再用括号包成一个元组（tuple，把几个值按顺序捆成一捆）。拿下面的用法来说，盖出来的就是 `(bmc.execute(&ReadTemp { sensor_id: 0x20 })?, bmc.execute(&ReadFanSpeed { fan_id: 0x30 })?, bmc.execute(&ReadVoltage { rail: 0x40 })?)`。

盖出来的三次调用，走的仍然是前半章那条泛型的 `bmc.execute`，所以 `temp`、`rpm`、`volts` 的类型不用你写，编译器自己推断（inferred）出来，分别是 `Celsius`、`Rpm`、`Volts`。三条 `assert!`（断言）的意思是：CPU 温度低于 95°C，风扇转速高于 3000，电压高于 11.4 V。哪一条不成立，程序就带着那句话报错退出（panic）：`"CPU too hot"`（CPU 太热）、`"Fan too slow"`（风扇太慢）、`"12V rail sagging"`（12 V 这一路的电压往下掉）。

> **📖 名词解释**
> - **宏（macro）**：会写代码的代码，像印章：编译之前替你盖出一模一样的一段代码。`macro_rules!` 是 Rust 里定义宏的一种写法。
> - **DSL（domain-specific language，领域专用语言）**：为某一件事专门设计的一套小语言。这里就是“分号前面写连接，后面依次写命令”这一种句式。
> - **表达式（expr）**：能算出一个值的式子，比如一个数字、一个变量、一次函数调用。
> - **元组（tuple）**：把几个值按顺序捆成一捆，类型可以各不相同。
> - **类型推断（inference）**：你不写类型，编译器自己推算出来。
> - **断言（assert）**：`assert!(条件, "话")` 的意思是：条件成立就继续；不成立就带着那句话报错退出（panic）。

## 扩展：用枚举分发处理运行时才定的脚本

先打个比方。

> **💡 生活比喻**
> 前半章的办法像照着事先印好的套餐菜单点单：每一套的做法，厨房都在你点单之前单独写好了一页，点哪套就照哪页做。可是，如果客人拿来的是一张现场写的单子呢？单子上可能是四道菜里的任意一道，而且要到开门营业那一刻才看得见，菜单就没办法事先印。办法是：准备一个“通用单子夹”，夹子里每张单子都贴着标签，写明“这是四道菜里的哪一道”。厨师拿到一张，先看标签，再照对应那道菜的做法做。
>
> 对应到程序里：现场写的单子，是程序运行时才从 JSON 配置里读出来的命令；通用单子夹，是枚举 `AnyCmd`；“看标签”，是 `match`；每道菜各自的做法，还是前半章那条类型化的 `bmc.execute`。

什么时候会这样？当命令是程序运行的时候才从 JSON 配置文件里读出来的时候：

```rust,ignore
pub enum AnyReading {
    Temp(Celsius),
    Rpm(Rpm),
    Volt(Volts),
    Watt(Watts),
}

pub enum AnyCmd {
    Temp(ReadTemp),
    Fan(ReadFanSpeed),
    Voltage(ReadVoltage),
    Power(ReadPowerDraw),
}

impl AnyCmd {
    pub fn execute(&self, bmc: &BmcConnection) -> io::Result<AnyReading> {
        match self {
            AnyCmd::Temp(c)    => Ok(AnyReading::Temp(bmc.execute(c)?)),
            AnyCmd::Fan(c)     => Ok(AnyReading::Rpm(bmc.execute(c)?)),
            AnyCmd::Voltage(c) => Ok(AnyReading::Volt(bmc.execute(c)?)),
            AnyCmd::Power(c)   => Ok(AnyReading::Watt(bmc.execute(c)?)),
        }
    }
}

fn run_dynamic_script(bmc: &BmcConnection, script: &[AnyCmd]) -> io::Result<Vec<AnyReading>> {
    script.iter().map(|cmd| cmd.execute(bmc)).collect()
}
```

为什么要多包一层枚举？因为前半章的 `bmc.execute<C: IpmiCmd>` 是泛型加单态化：命令的类型要在编译期就定下来，编译器才能为每一种命令各抄一份专用代码。可配置文件里会写哪几条命令，要到程序跑起来、读了文件才知道。这时需要一个“什么命令都能装”的类型，这就是 `AnyCmd`：它有四个变体（variant，枚举里的每一种情况），每个变体里装着一条原来的类型化命令。

`AnyCmd::execute` 里的 `match self` 就是“看标签”：看到 `Temp(c)`，就知道盒子里装的是 `ReadTemp`，于是调用 `bmc.execute(c)?`，得到一个 `Celsius`，再把它装进 `AnyReading::Temp` 里交回去。四个分支各走各的，一一对应。

`AnyReading` 是“读数”这一边的“多选一”盒子：一次读数只能是温度、转速、电压、功率四种之一。`run_dynamic_script` 接收一串 `AnyCmd`，用迭代器（一条传送带，每次吐出一个元素）把每条命令送进 `execute`，再把结果用 `.collect()` 收进一个 `Vec<AnyReading>`。

这里的“静态”和“动态”是这样分的：

- **静态分发（static dispatch）**：编译的时候就知道是哪一种命令、该调用哪份代码，编译器直接生成“直接调用”的指令。前半章的单态化就是这一种。
- **动态分发（dynamic dispatch）**：要到程序运行的时候，才看盒子里装的是哪一种，再决定走哪条路。
- **枚举分发（enum dispatch）**：用 `match` 在运行时挑分支。但挑中以后，每个分支里面装的命令类型是确定的，调用的仍然是静态分发的 `bmc.execute`。所以它把两头连了起来：外面是动态的，里面不丢类型安全。

> **📖 名词解释**
> - **JSON 配置（config）**：一份写着“要执行哪些命令”的 JSON 文件。程序启动后读它，所以内容要到运行时才知道。
> - **变体（variant）**：枚举里的每一种情况。`AnyCmd::Temp` 是一个变体，里面装着一条 `ReadTemp`。
> - **`match`（模式匹配）**：看盒子里是哪一种情况，就走对应的那一条路。
> - **分发（dispatch）**：决定“这次调用到底该执行哪份代码”。
> - **虚表（vtable）**：一张“该调用哪个函数”的地址表。用 `dyn Trait` 做动态分发时要靠它：每调用一次，都得先查表找到函数地址，多一道手续。
> - **迭代器（iterator）/ `.collect()`**：迭代器是一条传送带，每次吐出一个元素；`.collect()` 把送出来的东西一个个收进一个容器，这里是 `Vec`。

## 这个模式的一大家子

这个模式适用于**每一种**硬件管理协议：

| 协议 | 请求类型 | 响应类型 |
|----------|-------------|---------------|
| IPMI 传感器读数 | `ReadTemp` | `Celsius` |
| Redfish REST | `GetThermal` | `ThermalResponse` |
| NVMe Admin | `Identify` | `IdentifyResponse` |
| PLDM | `GetFwParams` | `FwParamsResponse` |
| MCTP | `GetEid` | `EidResponse` |
| PCIe 配置空间 | `ReadCapability` | `CapabilityHeader` |
| SMBIOS/DMI | `ReadType17` | `MemoryDeviceInfo` |

请求的类型**决定**了响应的类型——不管在哪儿，把关的都是编译器。

> **📖 名词解释**
> - **PLDM（Platform Level Data Model）**：一个管理硬件的协议，监控传感器、更新固件这些事都能用它。它常和下面这个 MCTP 搭配使用。
> - **MCTP（Management Component Transport Protocol）**：机器内部各个部件之间运送管理消息的协议。EID（Endpoint ID）是每个端点的编号，`GetEid` 就是去问“你的编号是多少”。
> - **PCIe 配置空间（Config Space）**：显卡、网卡这类设备插到主板上以后，对外公开的一小块“登记栏”，软件靠它查看和设置设备。
> - **SMBIOS/DMI**：主板固件留下的一张硬件清单表，按类型编号，每类一种。Type 17 是内存条（内存设备）的信息。

## 类型化命令的流程

```mermaid
flowchart LR
    subgraph "编译期"
        RT["ReadTemp"] -->|"type Response = Celsius"| C[Celsius]
        RF["ReadFanSpeed"] -->|"type Response = Rpm"| R[Rpm]
        RV["ReadVoltage"] -->|"type Response = Volts"| V[Volts]
    end
    subgraph "运行时"
        E["bmc.execute(&cmd)"] -->|"单态化"| P["cmd.parse_response(raw)"]
    end
    style RT fill:#e1f5fe,color:#000
    style RF fill:#e1f5fe,color:#000
    style RV fill:#e1f5fe,color:#000
    style C fill:#c8e6c9,color:#000
    style R fill:#c8e6c9,color:#000
    style V fill:#c8e6c9,color:#000
    style E fill:#fff3e0,color:#000
    style P fill:#fff3e0,color:#000
```

读图的方法：

- 图分两框。一框是编译期（程序还没跑，编译器在检查菜谱），一框是运行时（程序真正开火跑了）。
- 编译期那一框：三条命令各自连到自己的结果类型。连线上的 `type Response = Celsius` 这些，就是 `impl` 里写的那一行关联类型。它把“命令”和“结果类型”绑在一起，这一步在程序运行之前就由编译器定了下来。
- 运行时那一框：程序跑起来以后，`bmc.execute(&cmd)` 去调用 `cmd.parse_response(raw)`，把原始字节解析成结果。连线上的“单态化”是在提醒：这个 `execute` 不是运行时现查的，编译器早就替每一种命令各抄了一份专用代码。

## 练习：PLDM 类型化命令

为两条 PLDM 命令设计一个 `PldmCmd` trait（和 `IpmiCmd` 是同一个形状）：
- `GetFwParams`（读取固件参数）→ `FwParamsResponse { active_version: String, pending_version: Option<String> }`（正在用的版本，加上可能没有的、等着启用的版本）
- `QueryDeviceIds`（查询设备 ID）→ `DeviceIdResponse { descriptors: Vec<Descriptor> }`（一串描述符）

要求：用静态分发；`parse_response` 返回 `io::Result<Self::Response>`。

> **📖 名词解释**
> - **`GetFwParams`（读取固件参数）**：Fw 是固件（firmware），Params 是参数。返回的 `active_version` 是现在正在用的固件版本；`pending_version` 是已经准备好、但还没启用的版本——它可能没有，所以类型是 `Option<String>`。
> - **`QueryDeviceIds`（查询设备 ID）**：返回一串描述符（Descriptor）。每个描述符带着一个类型编号 `descriptor_type` 和一段数据 `data`。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案</summary>

```rust,ignore
use std::io;

pub trait PldmCmd {
    type Response;
    fn pldm_type(&self) -> u8;
    fn command_code(&self) -> u8;
    fn parse_response(&self, raw: &[u8]) -> io::Result<Self::Response>;
}

#[derive(Debug, Clone)]
pub struct FwParamsResponse {
    pub active_version: String,
    pub pending_version: Option<String>,
}

pub struct GetFwParams;
impl PldmCmd for GetFwParams {
    type Response = FwParamsResponse;
    fn pldm_type(&self) -> u8 { 0x05 } // 固件更新（Firmware Update）这一类
    fn command_code(&self) -> u8 { 0x02 }
    fn parse_response(&self, raw: &[u8]) -> io::Result<FwParamsResponse> {
        // 简化版——真正的实现要按 PLDM 固件更新规范解码各个字段
        if raw.len() < 4 {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "too short"));
        }
        Ok(FwParamsResponse {
            active_version: String::from_utf8_lossy(&raw[..4]).to_string(),
            pending_version: None,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Descriptor { pub descriptor_type: u16, pub data: Vec<u8> }

#[derive(Debug, Clone)]
pub struct DeviceIdResponse { pub descriptors: Vec<Descriptor> }

pub struct QueryDeviceIds;
impl PldmCmd for QueryDeviceIds {
    type Response = DeviceIdResponse;
    fn pldm_type(&self) -> u8 { 0x05 }
    fn command_code(&self) -> u8 { 0x04 }
    fn parse_response(&self, raw: &[u8]) -> io::Result<DeviceIdResponse> {
        Ok(DeviceIdResponse { descriptors: vec![] }) // 占位的假实现（stub）
    }
}
```

答案里的 `pldm_type()` 和 `command_code()` 相当于 `IpmiCmd` 的 `net_fn()` 和 `cmd_byte()`：前者说明这条命令属于 PLDM 的哪一类（`0x05` 是固件更新这一类），后者是这一类里的命令编号（`0x02`、`0x04`）。这个简化版里，`active_version` 直接拿前 4 个字节当文字用，`pending_version` 一律填 `None`；真实实现要按规范一项一项解码。

</details>

## 关键要点

1. **关联类型 = 编译期的契约**——命令 trait 上的 `type Response`，把每一个请求锁定到恰好一种响应类型。
2. **解析被封装起来了**——“字节怎么摆”的知识住在 `parse_response` 里，不会散落在各个调用者手里。
3. **零成本的分发**——泛型的 `execute<C: IpmiCmd>` 经过单态化，变成直接调用，没有虚表（vtable）。
4. **一个模式，多种协议**——IPMI、Redfish、NVMe、PLDM、MCTP 都符合同一个 `trait Cmd { type Response; }` 形状。
5. **枚举分发把静态和动态连起来**——把类型化的命令装进枚举，就能写由运行时数据驱动的脚本，而每一条分支里面都不丢类型安全。
6. **循序渐进的复杂度能加固直觉**——IPMI（传感器编号 → 读数）、Redfish（端点 → JSON schema）和 NVMe（操作码 → 4 KB 的 struct 覆盖）用的都是同一种 trait 形状，但每一幕都多加一层解析的复杂度。

---
