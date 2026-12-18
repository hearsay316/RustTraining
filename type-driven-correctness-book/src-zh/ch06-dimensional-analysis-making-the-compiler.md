# 量纲分析 —— 让编译器替你检查单位 🟢

> **你将学到什么：** 新类型包装（newtype）和 `uom` 这个 crate 是怎样把编译器变成一台“单位检查机”的。靠它，就能挡住那一类曾经毁掉一艘价值 3.28 亿美元（$328M）的航天器的 bug。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（带类型的命令会用到这些类型）、[第 7 章](ch07-validated-boundaries-parse-dont-validate.md)（经过校验的边界）、[第 10 章](ch10-putting-it-all-together-a-complete-diagn.md)（把前面学到的整合到一起）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **单位（unit）**：数字后面跟着的那个“名字”，比如米、秒、摄氏度、伏特。光看数字“25”什么也说明不了：是 25 摄氏度，还是 25 伏特？全靠单位。
> - **量纲分析（dimensional analysis）**：物理课上的一条规矩 —— 带单位的数，只有单位合适才能相加、相比较。3 米 + 5 米 = 8 米，可以；3 米 + 5 秒，讲不通。这一章要做的，就是把这条规矩交给编译器，让它替你把关。
> - **编译器（compiler）**：把你写的代码翻译成电脑能执行的指令的程序。翻译之前，它会先把代码从头到尾检查一遍，这一步叫**编译期**（可以想成做饭前先看菜谱）；程序真正跑起来的时候叫**运行时**（真正开火炒菜）。
> - **`f64`**：Rust 里用来装小数（带小数点的数）的类型。
> - **新类型包装（newtype）**：给一个现成的类型套上一个新名字，让它变成一个新类型。比如给 `f64` 套上一层，叫它 `Celsius`。
> - **crate**：Rust 里的一个“包”（一整个程序或一个库）。别人写好的代码，也常常打包成 crate 让你下载来用。
> - **bug**：程序里的错误。

## 火星气候探测器

1999 年，美国航空航天局（NASA）的火星气候探测器（Mars Climate Orbiter）损毁了。原因是：一个团队发来的推力数据，用的是**磅力秒**（pound-force seconds，磅是英美常用的单位）；而导航团队以为收到的是**牛顿秒**（newton-seconds）。结果探测器冲进火星大气层时，高度只有 57 千米（km），而不是原定的 226 千米，于是解体了。损失：3.276 亿美元（$327.6 million）。

> **💡 生活比喻**
> 你跟朋友说：“我体重 100。”你想的是 100 斤，朋友听成了 100 公斤。两个人嘴里的数字都是“100”，谁也没觉得哪里不对，可意思差了一倍。
>
> 对应到程序里：那个“100”就是计算机里存的数值；“斤”和“公斤”就是单位。探测器出事，正是因为两个团队用了不同的单位，而计算机看到的只是一个光秃秃的数字。

根本原因是：**两个数值都是 `double` 类型**。编译器分不出它们。`double` 是 C 语言（另一种编程语言）里表示小数的类型，它只管装数字，不管单位。

同一类 bug，就潜伏在每一份跟物理量打交道的**硬件诊断程序**里：

```c
// C 语言 —— 全都是 double，没有任何单位检查
double read_temperature(int sensor_id);   // 摄氏度（Celsius）？华氏度（Fahrenheit）？开尔文（Kelvin）？
double read_voltage(int channel);          // 伏特（Volts）？毫伏（Millivolts）？
double read_fan_speed(int fan_id);         // 转每分钟（RPM）？弧度每秒？

// 缺陷：拿摄氏度和华氏度做比较
if (read_temperature(0) > read_temperature(1)) { ... }  // 单位可能不一样！
```

## 用新类型包装表示物理量

> **💡 生活比喻**
> 厨房里有两罐白色的粉末：一罐是糖，一罐是盐。光看粉末分不出来，全靠罐子上的标签。给每罐贴上标签，帮厨照着菜谱拿“糖”的时候，就不会错手抓成盐。
>
> 对应到程序里：粉末就是 `f64` 数字；罐子上的标签就是类型名，比如 `Celsius`（摄氏度）、`Volts`（伏特）；照着菜谱检查、拿错了就拦住你的帮厨，就是编译器。新类型包装做的事，就是把数字装进一个贴了标签的罐子。

最简单的“一写出来就是对的”的办法：**给每种单位套上它自己的类型**。

```rust,ignore
use std::fmt;

/// 温度，单位是摄氏度。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

/// 温度，单位是华氏度。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Fahrenheit(pub f64);

/// 电压，单位是伏特。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

/// 电压，单位是毫伏。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Millivolts(pub f64);

/// 风扇转速，单位是转每分钟（RPM）。
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Rpm(pub f64);

// 单位换算必须明明白白地写出来：
impl From<Celsius> for Fahrenheit {
    fn from(c: Celsius) -> Self {
        Fahrenheit(c.0 * 9.0 / 5.0 + 32.0)
    }
}

impl From<Fahrenheit> for Celsius {
    fn from(f: Fahrenheit) -> Self {
        Celsius((f.0 - 32.0) * 5.0 / 9.0)
    }
}

impl From<Volts> for Millivolts {
    fn from(v: Volts) -> Self {
        Millivolts(v.0 * 1000.0)
    }
}

impl From<Millivolts> for Volts {
    fn from(mv: Millivolts) -> Self {
        Volts(mv.0 / 1000.0)
    }
}

impl fmt::Display for Celsius {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°C", self.0)
    }
}

impl fmt::Display for Rpm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.0} RPM", self.0)
    }
}
```

`pub struct Celsius(pub f64);` 这一行就是在“贴标签”：定义一个叫 `Celsius` 的新类型，里面只装着一个 `f64`。`Fahrenheit`（华氏度）、`Volts`（伏特）、`Millivolts`（毫伏）、`Rpm`（转每分钟，RPM 是“每分钟转多少圈”的英文缩写）都是同样的做法。中间几段 `impl From<...>` 是单位换算的规则：摄氏度和华氏度怎样互化，伏特和毫伏怎样互化。最后两段 `impl fmt::Display` 规定了打印出来的样子，比如温度会打印成 `25.0°C` 这样（保留一位小数），转速会打印成 `3000 RPM` 这样（不带小数）。

> **📖 名词解释**
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。代码里的 `impl ... for ...` 就是把某张清单落实到某个类型上。
> - **`#[derive(...)]`**：请编译器自动替这个类型实现括号里列出的那几张清单。
> - **`PartialEq` / `PartialOrd`**：两张清单。有了 `PartialEq`，两个值能用 `==` 判断“相不相等”；有了 `PartialOrd`，能用 `>`、`<` 比较“谁大谁小”。本章后面的阈值检查，靠的就是 `PartialOrd`。
> - **`Debug`**：让这个值能用 `{:?}` 的写法打印出来，主要是给写程序的人看的。
> - **`Clone` / `Copy`**：允许复制这个值。`Copy` 的意思是：复制它就是照抄一个数字，非常轻便。
> - **`From` trait**：告诉编译器“怎样从另一种类型换算过来”。有了它，单位换算就必须明明白白写出来，不能悄悄混用。
> - **`Display` trait**：规定这个值打印成文字给人看的时候长什么样。

现在，单位对不上时，编译器就能抓住了：

```rust,ignore
# #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
# pub struct Celsius(pub f64);
# #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
# pub struct Volts(pub f64);

fn check_thermal_limit(temp: Celsius, limit: Celsius) -> bool {
    temp > limit  // ✅ 单位相同 —— 能编译通过
}

// fn bad_comparison(temp: Celsius, voltage: Volts) -> bool {
//     temp > voltage  // ❌ 报错：类型不匹配 —— Celsius 对 Volts
// }
```

**零运行时开销** —— 新类型包装编译之后就是一个光秃秃的 `f64` 数值，和没包过一模一样。这层包装只在类型层面上存在，程序跑起来时不多花任何时间。

> **💡 生活比喻**
> 罐子上的标签，只在“照着菜谱备料”（编译期）的时候用来检查。真到开火炒菜（运行时）的时候，你倒进锅里的还是同样的糖，标签不会让炒菜多花一秒钟。

## 用宏批量生成物理量的新类型包装

手写新类型包装，写多了就很重复。用一个**宏**（macro）可以把这些样板代码（每次都得重复写的、几乎一模一样的代码）省掉：

> **💡 生活比喻**
> 宏是“会写代码的代码”，像一枚印章。你先刻好一枚印章（下面代码里的 `macro_rules! quantity`），以后每盖一下（比如 `quantity!(Celsius, "°C");`），就印出一整套一模一样的东西：一个新类型，再加上它的显示方法、加法和减法。

```rust,ignore
/// 给一种物理量生成一个新类型包装。
macro_rules! quantity {
    ($Name:ident, $unit:expr) => {
        #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
        pub struct $Name(pub f64);

        impl $Name {
            pub fn new(value: f64) -> Self { $Name(value) }
            pub fn value(self) -> f64 { self.0 }
        }

        impl std::fmt::Display for $Name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "{:.2} {}", self.0, $unit)
            }
        }

        impl std::ops::Add for $Name {
            type Output = Self;
            fn add(self, rhs: Self) -> Self { $Name(self.0 + rhs.0) }
        }

        impl std::ops::Sub for $Name {
            type Output = Self;
            fn sub(self, rhs: Self) -> Self { $Name(self.0 - rhs.0) }
        }
    };
}

// 用法：
quantity!(Celsius, "°C");
quantity!(Fahrenheit, "°F");
quantity!(Volts, "V");
quantity!(Millivolts, "mV");
quantity!(Rpm, "RPM");
quantity!(Watts, "W");
quantity!(Amperes, "A");
quantity!(Pascals, "Pa");
quantity!(Hertz, "Hz");
quantity!(Bytes, "B");
```

每写一行，就“盖”出一个完整的类型，自带 `Display`（打印成文字）、`Add`（加法）、`Sub`（减法）和比较运算符。**全部都是零运行时开销。**

这里的 `Add`、`Sub` 是两张能力清单，规定“`+` 号和 `-` 号用在这个类型上该怎么算”。让自己定义的类型也能用 `+`、`-` 这些符号，这种做法叫**运算符重载（operator overloading）**。

> **物理上的提醒：** 这个宏会给*所有*物理量都生成 `Add`，包括 `Celsius`。可是，把两个绝对温度相加（`25°C + 30°C = 55°C`）在物理上没有意义 —— 温度之差要另外用一个 `TemperatureDelta`（温度差）类型来表示。后面要讲的 `uom` crate 在这一点上处理得是对的。如果你写的只是简单的传感器诊断程序，只做比较和显示，那么可以不给温度类型加 `Add`/`Sub`，只给那些相加有意义的物理量（瓦特、伏特、字节）保留它们。如果你需要做“温度差”的运算，就再定义一个 `CelsiusDelta(f64)` 新类型包装，并写上 `impl Add<CelsiusDelta> for Celsius`。

为什么说温度相加讲不通？温度说的是“有多热”，把两个“有多热”加在一起，得不到任何有意义的东西；真正有意义的是“相差多少度”。所以这个宏方便归方便，用在温度上时要留个心眼。

## 实际例子：传感器处理流程

> **📖 名词解释**
> - **硬件诊断程序（hardware diagnostic）**：专门给硬件做“体检”的程序，比如看温度是不是太高、电压对不对、风扇转得够不够快。
> - **传感器（sensor）**：测量物理量的零件，比如温度传感器。它没法直接说出“25 摄氏度”，只能输出一个跟物理量高低有关的电压。
> - **ADC（模数转换器，Analog-to-Digital Converter）**：把电压的高低变成一个整数读数的零件。12 位的 ADC，读数在 0 到 4095 之间。这个整数只是“第几格”，还不是摄氏度。
> - **校准（calibration）**：先弄清楚“ADC 每数一格，对应多少摄氏度”，再把换算规则记下来。代码里的 `offset`（偏移量）和 `scale`（比例）就是换算规则。
> - **阈值（threshold）**：门槛值。读数越过“警告”门槛，就报“警告”；越过“严重”门槛，就报“严重”。
> - **静态类型检查（static type checking）**：在编译期做的类型检查。程序还没跑，错误就已经被抓住了。

一个典型的诊断程序会做三件事：读出 ADC 的原始数值，把它们换算成物理单位，再和阈值做比较。用上了带单位的类型以后，每一步都要过类型检查这一关：

```rust,ignore
# macro_rules! quantity {
#     ($Name:ident, $unit:expr) => {
#         #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
#         pub struct $Name(pub f64);
#         impl $Name {
#             pub fn new(value: f64) -> Self { $Name(value) }
#             pub fn value(self) -> f64 { self.0 }
#         }
#         impl std::fmt::Display for $Name {
#             fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
#                 write!(f, "{:.2} {}", self.0, $unit)
#             }
#         }
#     };
# }
# quantity!(Celsius, "°C");
# quantity!(Volts, "V");
# quantity!(Rpm, "RPM");

/// ADC 的原始读数 —— 还不是物理量。
#[derive(Debug, Clone, Copy)]
pub struct AdcReading {
    pub channel: u8,
    pub raw: u16,   // 12 位 ADC 的读数（0–4095）
}

/// 校准系数：用来把 ADC 读数换算成物理单位。
pub struct TemperatureCalibration {
    pub offset: f64,
    pub scale: f64,   // ADC 每数一格，对应多少 °C
}

pub struct VoltageCalibration {
    pub reference_mv: f64,
    pub divider_ratio: f64,
}

impl TemperatureCalibration {
    /// 把 ADC 原始读数换算成摄氏度。返回类型保证了结果一定是 Celsius。
    pub fn convert(&self, adc: AdcReading) -> Celsius {
        Celsius::new(adc.raw as f64 * self.scale + self.offset)
    }
}

impl VoltageCalibration {
    /// 把 ADC 原始读数换算成伏特。返回类型保证了结果一定是 Volts。
    pub fn convert(&self, adc: AdcReading) -> Volts {
        Volts::new(adc.raw as f64 * self.reference_mv / 4096.0 / self.divider_ratio / 1000.0)
    }
}

/// 阈值检查 —— 只有单位一致时才编译得通过。
pub struct Threshold<T: PartialOrd> {
    pub warning: T,
    pub critical: T,
}

#[derive(Debug, PartialEq)]
pub enum ThresholdResult {
    Normal,
    Warning,
    Critical,
}

impl<T: PartialOrd> Threshold<T> {
    pub fn check(&self, value: &T) -> ThresholdResult {
        if *value >= self.critical {
            ThresholdResult::Critical
        } else if *value >= self.warning {
            ThresholdResult::Warning
        } else {
            ThresholdResult::Normal
        }
    }
}

fn sensor_pipeline_example() {
    let temp_cal = TemperatureCalibration { offset: -50.0, scale: 0.0625 };
    let temp_threshold = Threshold {
        warning: Celsius::new(85.0),
        critical: Celsius::new(100.0),
    };

    let adc = AdcReading { channel: 0, raw: 2048 };
    let temp: Celsius = temp_cal.convert(adc);

    let result = temp_threshold.check(&temp);
    println!("Temperature: {temp}, Status: {result:?}");

    // 下面这段编译不过 —— 不能拿一个 Celsius 读数去和 Volts 阈值比较：
    // let volt_threshold = Threshold {
    //     warning: Volts::new(11.4),
    //     critical: Volts::new(10.8),
    // };
    // volt_threshold.check(&temp);  // ❌ 报错：要的是 &Volts，给的是 &Celsius
}
```

这**一整条处理流程**都受静态类型检查把关：
- ADC 读数是原始计数（还不带单位）
- 校准这一步产出带类型的物理量（`Celsius`、`Volts`）
- 阈值对物理量的类型是泛型的
- 拿 `Celsius` 去和 `Volts` 比较，是**编译错误**

“泛型（generic）”的意思是：代码里留一个空格，用的时候把具体类型填进去。`Threshold<T>` 就是一张带空格的检查表：空格里填 `Celsius`，它就是一张摄氏度检查表；填 `Volts`，它就是一张电压检查表。你把一个 `Celsius` 读数递给一张 `Volts` 检查表，编译器不放行。

## `uom` 这个 crate

正式项目里，可以用 [`uom`](https://crates.io/crates/uom) 这个 crate。它提供一套完整的量纲分析系统：内置几百种单位，能自动换算，而且零运行时开销：

```rust,ignore
// Cargo.toml: uom = { version = "0.36", features = ["f64"] }
//
// use uom::si::f64::*;
// use uom::si::thermodynamic_temperature::degree_celsius;
// use uom::si::electric_potential::volt;
// use uom::si::power::watt;
//
// let temp = ThermodynamicTemperature::new::<degree_celsius>(85.0);
// let voltage = ElectricPotential::new::<volt>(12.0);
// let power = Power::new::<watt>(250.0);
//
// // temp + voltage;  // ❌ 编译报错 —— 不能把温度和电压相加
// // power > temp;    // ❌ 编译报错 —— 不能拿功率和温度做比较
```

上面这段代码整个写在注释里，只是给你看写法。第一行是要写进 `Cargo.toml` 的配置：引入 `uom` 这个依赖，版本是 `0.36`，并且打开 `f64` 这项功能。中间几行创建了三个带单位的量：85 摄氏度的温度、12 伏的电压、250 瓦的功率。

**导出单位**（derived unit）是由其他单位乘一乘、除一除得出来的单位，比如瓦特（Watts）= 伏特（Volts）× 安培（Amperes）。当你需要自动支持导出单位时，就用 `uom`；如果你只需要一些简单的物理量，用不着导出单位的四则运算，那么手写的新类型包装就够用了。

### 什么时候该用带单位的类型

| 场景 | 建议 |
|----------|---------------|
| 传感器读数（温度、电压、风扇） | ✅ 永远要用 —— 防止单位搞混 |
| 阈值比较 | ✅ 永远要用 —— 用泛型的 `Threshold<T>` |
| 几个子系统之间交换数据 | ✅ 永远要用 —— 在接口（API）边界上强制执行约定 |
| 内部计算（从头到尾都是同一种单位） | ⚠️ 可用可不用 —— 这种情况不容易出 bug |
| 转成文字 / 显示格式 | ❌ 不用带单位的类型 —— 在物理量类型上实现 `Display` 就行 |

表里的“接口（API）边界”，说的是一个模块对外开放的那几个入口（函数）。在入口处要求带单位的类型，别人传错了单位，编译器就会拦住。

## 传感器处理流程里的类型流向

这张图里，方框是一样东西，框里写的是它的名字和类型；箭头表示“变成什么”或“去做什么”。`raw: &[u8]` 是一串原始字节（一列 0 到 255 之间的整数），还没有任何单位。实线箭头是走得通的路，虚线箭头是走不通的路。

```mermaid
flowchart LR
    RAW["raw: &[u8]"] -->|解析| C["Celsius(f64)"]
    RAW -->|解析| R["Rpm(u32)"]
    RAW -->|解析| V["Volts(f64)"]
    C -->|阈值检查| TC["Threshold<Celsius>"]
    R -->|阈值检查| TR["Threshold<Rpm>"]
    C -.->|"C + R"| ERR["❌ 类型不匹配"]
    style RAW fill:#e1f5fe,color:#000
    style C fill:#c8e6c9,color:#000
    style R fill:#fff3e0,color:#000
    style V fill:#e8eaf6,color:#000
    style TC fill:#c8e6c9,color:#000
    style TR fill:#fff3e0,color:#000
    style ERR fill:#ffcdd2,color:#000
```

把图翻译成大白话：原始字节经过解析，变成带单位的类型（`Celsius`、`Rpm`、`Volts`）；每种带单位的类型再去过自己的阈值检查。拿 `Celsius` 去加 `Rpm`，是走不通的：编译器报“类型不匹配”。

## 练习：功率预算计算器

请创建 `Watts(f64)` 和 `Amperes(f64)` 两个新类型包装，并实现下面三件事：
- `Watts::from_vi(volts: Volts, amps: Amperes) -> Watts`：按 P = V × I（功率 = 电压 × 电流）算出功率
- 一个 `PowerBudget`（功率预算）：它记录总共已经用了多少瓦；如果再加一笔就会超过事先设定的上限，就拒绝这次相加
- 尝试 `Watts + Celsius` 时，应该得到一个编译错误

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust,ignore
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Watts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amperes(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Volts(pub f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Celsius(pub f64);

impl Watts {
    pub fn from_vi(volts: Volts, amps: Amperes) -> Self {
        Watts(volts.0 * amps.0)
    }
}

impl std::ops::Add for Watts {
    type Output = Watts;
    fn add(self, rhs: Watts) -> Watts {
        Watts(self.0 + rhs.0)
    }
}

pub struct PowerBudget {
    total: Watts,
    limit: Watts,
}

impl PowerBudget {
    pub fn new(limit: Watts) -> Self {
        PowerBudget { total: Watts(0.0), limit }
    }
    pub fn add(&mut self, w: Watts) -> Result<(), String> {
        let new_total = Watts(self.total.0 + w.0);
        if new_total > self.limit {
            return Err(format!("budget exceeded: {:?} > {:?}", new_total, self.limit));
        }
        self.total = new_total;
        Ok(())
    }
}

// ❌ 编译报错：Watts + Celsius →“类型不匹配”（mismatched types）
// let bad = Watts(100.0) + Celsius(50.0);
```

</details>

答案里最要紧的是 `impl std::ops::Add for Watts` 这一段：它只写了“`Watts` 加 `Watts`”该怎么算，从头到尾没有人写过“`Watts` 加 `Celsius`”该怎么办，所以 `Watts(100.0) + Celsius(50.0)` 编译不过。另外，`PowerBudget::add` 返回的是一个 `Result`：没超预算，就返回 `Ok(())`，表示成功；超了，就返回 `Err`，并带上一句说明。它拦下的是另一种错误：不是单位搞混，而是总数超过了上限。

## 关键要点

1. **新类型包装零成本地防止单位搞混** —— `Celsius` 和 `Rpm` 里面都是一个 `f64`，但编译器把它们当成两种不同的类型。
2. **火星气候探测器那种 bug 不可能再发生** —— 该用 `Newtons`（牛顿）的地方传了 `Pounds`（磅），会直接编译报错。
3. **`quantity!` 宏减少了样板代码** —— 给每种单位“盖”出显示（Display）、算术运算和阈值逻辑。
4. **`uom` crate 会处理导出单位** —— 需要自动得到 `Watts = Volts × Amperes` 时就用它。
5. **`Threshold` 对物理量的类型是泛型的** —— `Threshold<Celsius>` 不可能不小心拿去和 `Threshold<Rpm>` 作比较。

---
