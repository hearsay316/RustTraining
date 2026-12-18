# 能力混入（mixin）—— 编译期就把硬件依赖查清楚 🟡

> **你将学到什么：** “配料 trait”（ingredient trait，也就是各种总线提供的能力）怎样和混入 trait（mixin trait）、blanket 实现（blanket impl）配合起来，把诊断代码里的复制粘贴消灭掉，同时保证每一项硬件依赖都在编译期得到满足。
>
> **另请参阅：** [第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌）、[第 9 章](ch09-phantom-types-for-resource-tracking.md)（幻影类型）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（综合运用）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **混入（mixin）**：把一份现成的功能“拌”进自己的类型里：类型只要具备需要的基础能力，就自动多出这一整份功能。这一章拌进去的是各种诊断功能，所以叫能力混入（capability mixin）。
> - **配料 trait（ingredient trait）**：拌进去的那些基础能力清单。它只负责声明一件事：“我有哪种硬件”，比如“我有 SPI 总线”。
> - **blanket 实现（blanket impl）**：写一次实现，就提供给所有满足条件的类型，不用一个一个写。
> - **总线（bus）**：电脑里数据走的公共通道，芯片靠着它和外设说话。
> - **诊断（diagnostic）**：给硬件“看病”、查出哪里有问题的操作，比如读风扇转速、看温度有没有超标。
> - **硬件依赖（hardware dependency）**：要做成一件事，必须先有的硬件。比如读风扇转速，非得有 SPI 总线不可。
> - **编译期 / 运行时**：做饭前看菜谱（编译期：程序还没跑，编译器在检查）和真正开火炒菜（运行时：程序正在跑）。

## 问题出在哪：诊断代码到处复制粘贴

服务器平台的各个子系统（subsystem，服务器里各管一摊的部件）做诊断时，套路是共通的。风扇诊断、温度监控、上电时序（power sequencing，按规定的先后顺序给各个部件通电）走的流程都很像，只是它们操作的是不同的硬件总线。不做抽象（abstraction，也就是不把相同的部分抽出来写成一份共用的代码），你得到的就是复制粘贴：

```c
// C —— 各个子系统里重复的逻辑
int run_fan_diag(spi_bus_t *spi, i2c_bus_t *i2c) {
    // …… 50 行：通过 SPI 读传感器 ……
    // …… 30 行：检查 I2C 寄存器 ……
    // …… 20 行：比较阈值（和 CPU 诊断里的一样）……
}

int run_cpu_temp_diag(i2c_bus_t *i2c, gpio_t *gpio) {
    // …… 30 行：检查 I2C 寄存器（和风扇诊断里的一样）……
    // …… 15 行：检查 GPIO 报警 ……
    // …… 20 行：比较阈值（和风扇诊断里的一样）……
}
```

代码里的省略号，代表“这里省略了长长的几行”。两个函数里，“检查 I2C 寄存器”的 30 行和“比较阈值”的 20 行是一模一样的。

比较阈值的逻辑一模一样，可你没法把它抽出来共用，因为各个函数用的总线类型不一样。

先打个比方。

> **💡 生活比喻**
> 一间烘焙教室，每个操作台都有自己的配料架。教室里有两条规矩：
>
> 1. 操作台只管在配料格上贴标签：“这格是鸡蛋”“这格是面粉”“这格是牛奶”。贴标签的人什么点心都不用会做。
> 2. 墙上备着几张“做法卡”。每张卡写着一整套做法，开头列着它要的配料，比如“戚风蛋糕：鸡蛋 + 面粉”“蛋挞：鸡蛋 + 牛奶”。规矩是：**哪个操作台上同时摆着一张做法卡要的全部配料，这张做法卡就自动贴到那个操作台上**，不用再学，也不用再抄。
>
> 对应到程序里：操作台是一个具体的类型（比如后面要出场的 `BaseBoardController`）；贴了标签的配料格是**配料 trait**（`HasSpi`、`HasI2c`……）；自动贴上来的做法卡是**混入 trait**（`FanDiagMixin`、`TempMonitorMixin`……）；那条“对所有操作台都管用”的自动张贴规矩，就是 **blanket 实现**。更要紧的是，这一切在开火之前（编译期）就定好了：操作台上缺一样配料，对应的那张做法卡就不会贴上去，你连“照着它做”都做不到。

用上能力混入以后，每一种硬件总线都是一个**配料 trait（ingredient trait）**；只要需要的配料都在，诊断行为就会自动送上门。

## 配料 trait：声明有哪些硬件能力

先看“配料架”是怎么贴标签的。每一种总线或者外设（peripheral，接在主芯片外面的设备，比如各种传感器、控制器芯片），都是某个 trait 上的一个**关联类型（associated type）**——清单上留的一个空，谁来照着做，谁就把它填上。一个诊断控制器（controller）只要声明自己有哪些总线：

```rust,ignore
/// SPI 总线能力。
pub trait HasSpi {
    type Spi: SpiBus;
    fn spi(&self) -> &Self::Spi;
}

/// I2C 总线能力。
pub trait HasI2c {
    type I2c: I2cBus;
    fn i2c(&self) -> &Self::I2c;
}

/// GPIO 引脚访问能力。
pub trait HasGpio {
    type Gpio: GpioController;
    fn gpio(&self) -> &Self::Gpio;
}

/// IPMI 访问能力。
pub trait HasIpmi {
    type Ipmi: IpmiClient;
    fn ipmi(&self) -> &Self::Ipmi;
}

// 几种总线的 trait 定义：
pub trait SpiBus {
    fn transfer(&self, data: &[u8]) -> Vec<u8>;
}

pub trait I2cBus {
    fn read_register(&self, addr: u8, reg: u8) -> u8;
    fn write_register(&self, addr: u8, reg: u8, value: u8);
}

pub trait GpioController {
    fn read_pin(&self, pin: u32) -> bool;
    fn set_pin(&self, pin: u32, value: bool);
}

pub trait IpmiClient {
    fn send_raw(&self, netfn: u8, cmd: u8, data: &[u8]) -> Vec<u8>;
}
```

开头四张清单（`HasSpi`、`HasI2c`、`HasGpio`、`HasIpmi`）就是配料架上的四个配料格，意思是“我有 SPI”“我有 I2C”……后面四张（`SpiBus`、`I2cBus`、`GpioController`、`IpmiClient`）说的是每种总线自己会做哪些事。

> **📖 名词解释**
> - **配料清单（`HasSpi`、`HasI2c`、`HasGpio`、`HasIpmi`）**：每张清单只写两样东西。`type Spi: SpiBus;` 是说：“我留了一个叫 `Spi` 的空，填进去的必须是一个会做 `SpiBus` 清单上那些事的类型。”`fn spi(&self) -> &Self::Spi;` 是说：“要用 SPI，就来我这里借。”`Self` 指正在实现这张清单的类型自己，`Self::Spi` 就是它的 `Spi` 空里填的那种类型。另外三张的写法一模一样，只是换成了 `I2c`、`Gpio`、`Ipmi`。
> - **总线清单（`SpiBus`、`I2cBus`、`GpioController`、`IpmiClient`）**：说的是每种总线自己会做哪些事。`SpiBus` 只有一件事：`transfer`，发出去一串字节，收回来一串字节。`I2cBus` 有两件事：`read_register`（读出某个寄存器的值）和 `write_register`（往某个寄存器写一个值）。`GpioController` 也有两件事：`read_pin`（读一根引脚）和 `set_pin`（设置一根引脚）。`IpmiClient` 只有一件事：`send_raw`（发一条原始的 IPMI 命令）。
> - **寄存器（register）**：硬件设备里带编号的小格子，每个格子存一个数。I2C 总线上的每个设备都有一个地址，所以代码里有 `addr`（设备地址）、`reg`（寄存器编号）、`value`（要写进去的值）。
> - **SPI、I2C**：芯片和外设说话常用的两种总线。SPI 全称 Serial Peripheral Interface（串行外设接口），I2C 全称 Inter-Integrated Circuit。
> - **GPIO（General-Purpose Input/Output，通用输入输出）**：芯片上一根根由程序控制的引脚（pin）。程序可以读一根引脚现在是高还是低（代码里用 `true` / `false` 表示），也可以把它设置成高或低。
> - **IPMI**：一种远程“管家”接口，全称 Intelligent Platform Management Interface（智能平台管理接口）。管理员隔着网络，用它指挥一台服务器：开机、关机、查看温度，都算。`send_raw` 的三个参数里，`netfn`（net function）说明一条命令属于哪一大类，`cmd` 是这一大类里的第几条命令，`data` 是随命令一起发出去的几个字节。
> - **`pub`、`u8`、`u32`、`bool`、`Vec<u8>`**：`pub` 是 public（公开），外面的代码也能用。`u8` 是占 1 个字节的非负整数（0 到 255），`u32` 占 4 个字节。`bool` 只有 `true`（是）和 `false`（否）两种值。`Vec<u8>` 是一串字节排成的列表。
> - **开头的 `&`**：借用，借来用一用，不拿走。`&self` 是把“我自己”借给这个方法用；`&[u8]` 是借来的一串字节；`&Self::Spi` 是把那条总线借出去。

## 混入 trait：诊断行为自动送上门

再看“做法卡”。一个混入 trait 会把一套行为**自动**提供给任何具备所需能力的类型：

```rust,ignore
# pub trait SpiBus { fn transfer(&self, data: &[u8]) -> Vec<u8>; }
# pub trait I2cBus {
#     fn read_register(&self, addr: u8, reg: u8) -> u8;
#     fn write_register(&self, addr: u8, reg: u8, value: u8);
# }
# pub trait GpioController { fn read_pin(&self, pin: u32) -> bool; }
# pub trait IpmiClient { fn send_raw(&self, netfn: u8, cmd: u8, data: &[u8]) -> Vec<u8>; }
# pub trait HasSpi { type Spi: SpiBus; fn spi(&self) -> &Self::Spi; }
# pub trait HasI2c { type I2c: I2cBus; fn i2c(&self) -> &Self::I2c; }
# pub trait HasGpio { type Gpio: GpioController; fn gpio(&self) -> &Self::Gpio; }
# pub trait HasIpmi { type Ipmi: IpmiClient; fn ipmi(&self) -> &Self::Ipmi; }

/// 风扇诊断混入 —— 对任何同时有 SPI + I2C 的类型自动实现。
pub trait FanDiagMixin: HasSpi + HasI2c {
    fn read_fan_speed(&self, fan_id: u8) -> u32 {
        // 通过 SPI 读转速计
        let cmd = [0x80 | fan_id, 0x00];
        let response = self.spi().transfer(&cmd);
        u32::from_be_bytes([0, 0, response[0], response[1]])
    }

    fn set_fan_pwm(&self, fan_id: u8, duty_percent: u8) {
        // 通过 I2C 控制器设置 PWM
        self.i2c().write_register(0x2E, fan_id, duty_percent);
    }

    fn run_fan_diagnostic(&self) -> bool {
        // 完整诊断：读出所有风扇的转速，检查阈值
        for fan_id in 0..6 {
            let speed = self.read_fan_speed(fan_id);
            if speed < 1000 || speed > 20000 {
                println!("Fan {fan_id}: FAIL ({speed} RPM)");
                return false;
            }
        }
        true
    }
}

// blanket 实现 —— 任何同时有 SPI + I2C 的类型，都白得 FanDiagMixin
impl<T: HasSpi + HasI2c> FanDiagMixin for T {}

/// 温度监控混入 —— 需要 I2C + GPIO。
pub trait TempMonitorMixin: HasI2c + HasGpio {
    fn read_temperature(&self, sensor_addr: u8) -> f64 {
        let raw = self.i2c().read_register(sensor_addr, 0x00);
        raw as f64 * 0.5  // 每个 LSB 相当于 0.5°C
    }

    fn check_thermal_alert(&self, alert_pin: u32) -> bool {
        self.gpio().read_pin(alert_pin)
    }

    fn run_thermal_diagnostic(&self) -> bool {
        for addr in [0x48, 0x49, 0x4A] {
            let temp = self.read_temperature(addr);
            if temp > 95.0 {
                println!("Sensor 0x{addr:02X}: CRITICAL ({temp}°C)");
                return false;
            }
            if self.check_thermal_alert(addr as u32) {
                println!("Sensor 0x{addr:02X}: ALERT pin asserted");
                return false;
            }
        }
        true
    }
}

impl<T: HasI2c + HasGpio> TempMonitorMixin for T {}

/// 上电时序混入 —— 需要 I2C + IPMI。
pub trait PowerSeqMixin: HasI2c + HasIpmi {
    fn read_voltage_rail(&self, rail: u8) -> f64 {
        let raw = self.i2c().read_register(0x40, rail);
        raw as f64 * 0.01  // 每个 LSB 相当于 10mV
    }

    fn check_power_good(&self) -> bool {
        let resp = self.ipmi().send_raw(0x04, 0x2D, &[0x01]);
        !resp.is_empty() && resp[0] == 0x00
    }
}

impl<T: HasI2c + HasIpmi> PowerSeqMixin for T {}
```

代码开头那些以 `#` 开头的行，书上不显示，但编译时算数：它们把前面定义过的几张清单又“悄悄”声明了一遍，好让这一段代码能单独看懂。

这段代码里有三张“做法卡”：`FanDiagMixin`（风扇诊断）要 SPI + I2C，`TempMonitorMixin`（温度监控）要 I2C + GPIO，`PowerSeqMixin`（上电时序）要 I2C + IPMI。每张卡下面都跟着一条 blanket 实现，负责把这张卡发给所有配料齐全的类型。

> **📖 名词解释**
> - **默认方法（default method）**：一般的 trait 只列“要做哪些事”，做法留给每个类型自己写。默认方法不一样：清单里连做法（函数体，也就是花括号里的代码）都替你写好了。谁实现了这个 trait，谁就直接有这个方法，一行都不用再写。这里的 `read_fan_speed`、`set_fan_pwm`、`run_fan_diagnostic` 等等，全都是默认方法。
> - **trait 名字后面的要求（`FanDiagMixin: HasSpi + HasI2c`）**：冒号的意思是“想实现 `FanDiagMixin`，先得有 `HasSpi` 和 `HasI2c` 这两张清单”，加号表示两样都要。这种“先得具备什么”的条件叫**约束（bound）**。有了这条约束，`FanDiagMixin` 的方法里才能放心地调用 `self.spi()` 和 `self.i2c()`：规矩保证了这两个方法一定存在。
> - **泛型约束（`impl<T: HasSpi + HasI2c> FanDiagMixin for T {}`）**：`impl ... for ...` 是“给某个类型实现某个 trait”的写法。尖括号里的 `T` 是泛型参数，也就是代码模板里留的空格；`T: HasSpi + HasI2c` 是填这个空格的条件：`T` 可以是任何类型，只要它同时有 `HasSpi` 和 `HasI2c` 这两张清单。所以这一行等于宣布：“所有同时具备 `HasSpi` 和 `HasI2c` 的类型，统统实现 `FanDiagMixin`。”花括号里是空的，因为方法已经作为默认方法写在 trait 里了。像这样“一条 `impl` 覆盖一大片类型”的写法，就是 **blanket 实现**。
> - **`0x80 | fan_id`**：以 `0x` 开头的数是十六进制数。竖线 `|` 是按位或，这里把 `0x80` 和风扇编号 `fan_id` 合成一个字节的命令。
> - **`u32::from_be_bytes([0, 0, response[0], response[1]])`**：把 4 个字节拼成一个 `u32` 整数。`be` 是 big-endian（大端序），排在前面的字节是高位，所以结果的大小由回答的前两个字节 `response[0]`、`response[1]` 决定。
> - **转速计（tachometer）、RPM**：转速计是风扇里测转速的元件。RPM 是 revolutions per minute，每分钟转多少圈。
> - **PWM（pulse-width modulation，脉冲宽度调制）**：让电流飞快地一通一断，靠“通电时间占多少比例”来调节风扇转速，这个比例叫占空比。`duty_percent` 就是它，用百分比表示。
> - **阈值（threshold）、LSB**：阈值是事先划好的一条线，读数越过它就算有问题。LSB 是 least significant bit（最低有效位）。注释里的“每个 LSB 对应 0.5°C”是说：原始读数每增加 1，温度就增加 0.5 摄氏度，所以代码里乘以 0.5。同样，“每个 LSB 对应 10mV”是说原始读数每增加 1，电压就增加 10 毫伏，所以乘以 0.01。
> - **`raw as f64`**：把整数 `raw` 转换成带小数点的数 `f64`。
> - **`println!`、`0x{addr:02X}`**：`println!` 打印一行字，花括号里的 `fan_id`、`speed`、`temp` 会被换成当时的值。`0x{addr:02X}` 把地址写成两位的十六进制数（字母大写），不够两位就在前面补 0。
> - **电压轨（voltage rail）**：主板上的一路供电线路，每一路有自己的规定电压。
> - **`check_power_good`**：通过 IPMI 发一条命令，再看回答。`!resp.is_empty() && resp[0] == 0x00` 读作“回答不是空的（`!` 表示否定），**而且**（`&&`）第一个字节是 `0x00`”。按 IPMI 的规矩，回答里的第一个字节是完成码（completion code），`0x00` 表示命令成功完成；这里就拿它当“电源正常”的信号。

三张做法卡上各写了什么，用大白话说一遍：

- **风扇诊断**：`read_fan_speed` 通过 SPI 读出某个风扇的转速；`set_fan_pwm` 通过 I2C 设置风扇的 PWM 占空比；`run_fan_diagnostic` 把 0 到 5 号风扇挨个读一遍，转速低于 1000 RPM 或者高于 20000 RPM 就打印一行 FAIL（不合格），回答 `false`，全部合格才回答 `true`。
- **温度监控**：`read_temperature` 读出一个传感器的原始读数，乘 0.5 换算成摄氏度；`check_thermal_alert` 读一根报警引脚；`run_thermal_diagnostic` 挨个检查地址为 `0x48`、`0x49`、`0x4A` 的三个传感器，温度超过 95.0 摄氏度就打印 CRITICAL（危急），报警引脚被触发就打印 ALERT（报警），这两种情况都回答 `false`，三个传感器都没事才回答 `true`。
- **上电时序**：`read_voltage_rail` 读出某一路电压轨的原始读数，乘 0.01 换算成伏特；`check_power_good` 通过 IPMI 发一条命令，回答不为空、而且第一个字节是 `0x00` 时，回答 `true`，表示电源正常。

## 具体的控制器 —— 自由搭配

一个具体的诊断控制器只要声明自己有哪些能力，所有条件对得上的混入 trait 就会**自动继承**过来：

```rust,ignore
# pub trait SpiBus { fn transfer(&self, data: &[u8]) -> Vec<u8>; }
# pub trait I2cBus {
#     fn read_register(&self, addr: u8, reg: u8) -> u8;
#     fn write_register(&self, addr: u8, reg: u8, value: u8);
# }
# pub trait GpioController {
#     fn read_pin(&self, pin: u32) -> bool;
#     fn set_pin(&self, pin: u32, value: bool);
# }
# pub trait IpmiClient { fn send_raw(&self, netfn: u8, cmd: u8, data: &[u8]) -> Vec<u8>; }
# pub trait HasSpi { type Spi: SpiBus; fn spi(&self) -> &Self::Spi; }
# pub trait HasI2c { type I2c: I2cBus; fn i2c(&self) -> &Self::I2c; }
# pub trait HasGpio { type Gpio: GpioController; fn gpio(&self) -> &Self::Gpio; }
# pub trait HasIpmi { type Ipmi: IpmiClient; fn ipmi(&self) -> &Self::Ipmi; }
# pub trait FanDiagMixin: HasSpi + HasI2c {}
# impl<T: HasSpi + HasI2c> FanDiagMixin for T {}
# pub trait TempMonitorMixin: HasI2c + HasGpio {}
# impl<T: HasI2c + HasGpio> TempMonitorMixin for T {}
# pub trait PowerSeqMixin: HasI2c + HasIpmi {}
# impl<T: HasI2c + HasIpmi> PowerSeqMixin for T {}

// 几种总线的具体实现（为了说明问题而写的桩）
pub struct LinuxSpi { bus: u8 }
impl SpiBus for LinuxSpi {
    fn transfer(&self, data: &[u8]) -> Vec<u8> { vec![0; data.len()] }
}

pub struct LinuxI2c { bus: u8 }
impl I2cBus for LinuxI2c {
    fn read_register(&self, _addr: u8, _reg: u8) -> u8 { 42 }
    fn write_register(&self, _addr: u8, _reg: u8, _value: u8) {}
}

pub struct LinuxGpio;
impl GpioController for LinuxGpio {
    fn read_pin(&self, _pin: u32) -> bool { false }
    fn set_pin(&self, _pin: u32, _value: bool) {}
}

pub struct IpmiToolClient;
impl IpmiClient for IpmiToolClient {
    fn send_raw(&self, _netfn: u8, _cmd: u8, _data: &[u8]) -> Vec<u8> { vec![0x00] }
}

/// BaseBoardController 有全部总线 → 所以拿到全部混入。
pub struct BaseBoardController {
    spi: LinuxSpi,
    i2c: LinuxI2c,
    gpio: LinuxGpio,
    ipmi: IpmiToolClient,
}

impl HasSpi for BaseBoardController {
    type Spi = LinuxSpi;
    fn spi(&self) -> &LinuxSpi { &self.spi }
}

impl HasI2c for BaseBoardController {
    type I2c = LinuxI2c;
    fn i2c(&self) -> &LinuxI2c { &self.i2c }
}

impl HasGpio for BaseBoardController {
    type Gpio = LinuxGpio;
    fn gpio(&self) -> &LinuxGpio { &self.gpio }
}

impl HasIpmi for BaseBoardController {
    type Ipmi = IpmiToolClient;
    fn ipmi(&self) -> &IpmiToolClient { &self.ipmi }
}

// BaseBoardController 现在自动拥有：
// - FanDiagMixin    （因为它 HasSpi + HasI2c）
// - TempMonitorMixin （因为它 HasI2c + HasGpio）
// - PowerSeqMixin   （因为它 HasI2c + HasIpmi）
// 不需要手写任何实现 —— blanket 实现全包了。
```

> **📖 名词解释**
> - **桩（stub）**：临时拿来占位的假实现。`LinuxSpi`、`LinuxI2c`、`LinuxGpio`、`IpmiToolClient` 这四个结构体都是桩：名字说明了它们代表哪种总线，方法里却没有真的和硬件打交道。比如 `LinuxSpi` 的 `transfer` 只交回一串 0，长度和发出去的数据一样（`vec![0; data.len()]`）；`LinuxI2c` 的 `read_register` 永远交回 42；`LinuxGpio` 的 `read_pin` 永远交回 `false`。
> - **结构体（struct）和字段**：结构体是自己定义的一种类型，里面装着几个有名字的数据，每一个叫一个字段。`BaseBoardController` 有四个字段：`spi`、`i2c`、`gpio`、`ipmi`，装的正是四条总线的桩。名字里的 BaseBoard 指服务器的主板，也就是机箱里最大的那块电路板。
> - **`impl HasSpi for BaseBoardController { ... }`**：这就是在“贴标签”。`type Spi = LinuxSpi;` 把 `Spi` 这个空填成 `LinuxSpi`；`fn spi(&self) -> &LinuxSpi { &self.spi }` 是说：“要用 SPI，就把我的 `spi` 字段借给你。”
> - **名字前面的下划线（`_addr`、`_pin`、`_data`）**：表示“这个参数在这里用不着”，写上只是为了和清单的形状对得上。

这段代码分三步。第一步，造出四种总线的桩。第二步，`BaseBoardController` 这个结构体把四个桩装进自己的四个字段，于是它的“配料架”上 SPI、I2C、GPIO、IPMI 四格全满。第三步，四个 `impl` 块挨个贴标签：`impl HasSpi for BaseBoardController` 是在说“我有 SPI，要用就来拿”，另外三个块说的是 I2C、GPIO、IPMI。标签贴完，一行诊断代码都没写，三张做法卡就全到了。

## “构造即正确”：这套写法为什么可靠

混入这种写法之所以**构造即正确**（correct-by-construction），原因有四条：

1. **没有 SPI，就调用不了 `read_fan_speed()`** —— 这个方法只存在于同时实现 `HasSpi + HasI2c` 的类型上
2. **你不可能忘掉一种总线** —— 要是你把 `HasSpi` 从 `BaseBoardController` 上拿掉，`FanDiagMixin` 的方法在编译期就全消失了
3. **mock 测试是自动的** —— 把 `LinuxSpi` 换成 `MockSpi`，所有混入逻辑配上这个 mock 照样能用
4. **新平台只要声明能力** —— 一块只有 I2C 的 GPU 子卡，能拿到 `TempMonitorMixin`（前提是它还有 GPIO），但拿不到 `FanDiagMixin`（因为没有 SPI）

> **📖 名词解释**
> - **构造即正确（correct-by-construction）**：一样东西只要按规矩拼出来了，它就一定是对的，不用事后再检查一遍；拼错的根本拼不出来。
> - **mock（假替身）**：测试时拿来顶替真实硬件的假实现。它只模仿真东西的外表（有哪些方法），并不真的去动硬件。`MockSpi` 就是“假的 SPI”。
> - **GPU 子卡（daughter card）**：插在主板上的扩展电路板。GPU 是 Graphics Processing Unit（图形处理器），也就是常说的显卡芯片。

> **💡 生活比喻**
> 还是那间烘焙教室：
>
> 1. 配料架上没有鸡蛋的操作台，根本看不到“戚风蛋糕”这张做法卡，想照着做也无从做起。
> 2. 谁把鸡蛋那一格撤掉，“戚风蛋糕”这张卡当场就被揭走；他的菜单上凡是写了“做戚风蛋糕”的地方，立刻全露馅。
> 3. 练习时把真鸡蛋换成模型鸡蛋，做法卡上的步骤一个字都不用改。
> 4. 新开一个操作台，只要摆配料、贴标签，够得着条件的做法卡自己就来了。
>
> 对应到程序里，这四条就是上面的四个要点。“当场揭走卡”“菜单全露馅”，都是编译器在编译期做的事，不用等到开火（运行时）才发现。

### 什么时候该用能力混入

| 场景 | 要用混入吗？ |
|----------|:------:|
| 好几个子系统都要用到的诊断行为 | ✅ 要 —— 防止复制粘贴 |
| 带多种总线的硬件控制器 | ✅ 要 —— 声明能力，行为自动到手 |
| 针对某个平台的测试工具 | ✅ 要 —— 测试时把能力换成 mock |
| 只有一种总线的简单外设 | ⚠️ 多出来的功夫可能不值得 |
| 纯业务逻辑（不碰硬件） | ❌ 用更简单的写法就够了 |

第一行说的“好几个子系统都要用到”，原文叫 cross-cutting（横切的）：一件事横跨好几个子系统，哪一块都躲不开。“针对某个平台的测试工具”原文叫 test harness（测试夹具）。“业务逻辑”是程序里处理正事的规则，比如算账、下单，和硬件没关系。

## 混入 trait 的结构图

这张图叫**流程图**（flowchart），画的是配料 trait、混入 trait、具体类型这三层之间的关系。图里的方框名保留代码里的英文名，读法如下：

- `flowchart TD`：`TD` 是 top-down（从上往下）。
- `subgraph "…" … end` 是一个分组框，框里的东西算同一类。三个框从上到下是“配料 trait”“混入 trait（blanket 实现）”“具体类型”。
- `SPI["HasSpi"]` 是一个方框：`SPI` 是方框的编号，给画图工具看的；引号里的 `HasSpi` 才是方框上显示的名字。
- `SPI & I2C -->|"两样都要有"| FAN`：一根带字的箭头。`&` 表示“两个一起”，所以它是从 `HasSpi` 和 `HasI2c` 指向 `FanDiagMixin`，箭头上的字说明：这两样配料缺一不可。
- `I2C & GPIO -->|"两样都要有"| TEMP`：同样的读法，`TempMonitorMixin` 需要 `HasI2c` 和 `HasGpio`。
- `BBC -->|"实现了 HasSpi + HasI2c + HasGpio"| FAN & TEMP`：`BaseBoardController` 实现了这三个配料 trait，于是同时连到 `FanDiagMixin` 和 `TempMonitorMixin`，也就是这两个混入它都拿到了。
- `style` 开头的行只管给方框填颜色，不影响意思。

```mermaid
flowchart TD
    subgraph "配料 trait"
        SPI["HasSpi"]
        I2C["HasI2c"]
        GPIO["HasGpio"]
    end
    subgraph "混入 trait（blanket 实现）"
        FAN["FanDiagMixin"]
        TEMP["TempMonitorMixin"]
    end
    SPI & I2C -->|"两样都要有"| FAN
    I2C & GPIO -->|"两样都要有"| TEMP
    subgraph "具体类型"
        BBC["BaseBoardController"]
    end
    BBC -->|"实现了 HasSpi + HasI2c + HasGpio"| FAN & TEMP
    style SPI fill:#e1f5fe,color:#000
    style I2C fill:#e1f5fe,color:#000
    style GPIO fill:#e1f5fe,color:#000
    style FAN fill:#c8e6c9,color:#000
    style TEMP fill:#c8e6c9,color:#000
    style BBC fill:#fff3e0,color:#000
```

把图翻译成大白话：上层的 `HasSpi` 和 `HasI2c` 一起指向 `FanDiagMixin`，说明风扇诊断缺了这两样中的任何一样都不行；`HasI2c` 和 `HasGpio` 一起指向 `TempMonitorMixin`，道理相同。最下层的 `BaseBoardController` 实现了 `HasSpi`、`HasI2c`、`HasGpio`，所以它同时连到了这两个混入。图里只画了三个配料 trait 和两个混入 trait，`HasIpmi` 和 `PowerSeqMixin` 没有画进去。

## 练习：网络诊断混入

请给网络诊断设计一套混入系统：
- 配料 trait：`HasEthernet`、`HasIpmi`
- 混入 trait：`LinkHealthMixin`（要求有 `HasEthernet`），带上方法 `check_link_status(&self)`
- 混入 trait：`RemoteDiagMixin`（要求有 `HasEthernet + HasIpmi`），带上方法 `remote_health_check(&self)`
- 具体类型：`NicController`，上面两个配料 trait 它都要实现。

> **📖 名词解释**
> - **以太网（Ethernet）、NIC**：以太网是最常见的有线局域网技术。NIC 是 Network Interface Card（网卡），电脑靠它接网线；`NicController` 就是“网卡控制器”。
> - **链路（link）**：两台设备之间接通的那条线路。通了叫 UP，断了叫 DOWN。
> - **ping**：发一个小小的“在吗？”过去，看对方回不回应。`ipmi_ping` 就是通过 IPMI 问一句“在吗”。
> - **HEALTHY / DEGRADED**：健康 / 降级。“降级”是说还能用，但不是全部正常。
> - **`&'static str`**：一段文字（字符串切片）。`'static` 是生命周期标记，表示这段文字在程序运行的整个期间都在。

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust,ignore
pub trait HasEthernet {
    fn eth_link_up(&self) -> bool;
}

pub trait HasIpmi {
    fn ipmi_ping(&self) -> bool;
}

pub trait LinkHealthMixin: HasEthernet {
    fn check_link_status(&self) -> &'static str {
        if self.eth_link_up() { "link: UP" } else { "link: DOWN" }
    }
}
impl<T: HasEthernet> LinkHealthMixin for T {}

pub trait RemoteDiagMixin: HasEthernet + HasIpmi {
    fn remote_health_check(&self) -> &'static str {
        if self.eth_link_up() && self.ipmi_ping() {
            "remote: HEALTHY"
        } else {
            "remote: DEGRADED"
        }
    }
}
impl<T: HasEthernet + HasIpmi> RemoteDiagMixin for T {}

pub struct NicController;
impl HasEthernet for NicController {
    fn eth_link_up(&self) -> bool { true }
}
impl HasIpmi for NicController {
    fn ipmi_ping(&self) -> bool { true }
}
// NicController 自动得到两个混入里的方法
```

</details>

答案里最要紧的是：`NicController` 实现了 `HasEthernet` 和 `HasIpmi`，两张做法卡要的配料都齐了，于是两条 blanket 实现把 `check_link_status()` 和 `remote_health_check()` 白送给了它——这两个混入方法，`NicController` 自己一行都没写。`check_link_status()` 只看网线通没通：通，回答 `"link: UP"`；不通，回答 `"link: DOWN"`。`remote_health_check()` 更严格：网线通，**而且** IPMI 那头也回应，才回答 `"remote: HEALTHY"`；缺一样，就是 `"remote: DEGRADED"`。

## 关键要点

1. **配料 trait 负责声明硬件能力** —— `HasSpi`、`HasI2c`、`HasGpio` 都是带关联类型的 trait。
2. **混入 trait 靠 blanket 实现提供行为** —— `impl<T: HasSpi + HasI2c> FanDiagMixin for T {}`。
3. **加一个新平台 = 把它的能力列出来** —— 所有条件对得上的混入方法，编译器都会提供。
4. **拿掉一种总线 = 所有用到它的地方都报编译错误** —— 你不可能忘记更新下游（downstream）的代码，也就是依赖你这份代码的那些代码。
5. **mock 测试是免费的** —— 把 `LinuxSpi` 换成 `MockSpi` 就行；所有混入逻辑原封不动，照样能用。

---
