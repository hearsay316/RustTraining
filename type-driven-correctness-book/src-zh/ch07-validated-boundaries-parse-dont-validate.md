# 经过校验的边界——解析，而不是验证 🟡

> **你将学到什么：** 怎样在系统边界（system boundary）上把数据**恰好校验一次**，把“它是合法的”这个证明装进一个专门的类型里，从此再也不重新检查——并把这个办法用到三样东西上：IPMI FRU 记录（平铺的字节）、Redfish JSON（有结构的文档）、IPMI SEL 记录（带嵌套分派的多态二进制数据），最后还有一个从头到尾、完整走一遍的演示（end-to-end walkthrough）。
>
> **另请参阅：** [第 2 章](ch02-typed-command-interfaces-request-determi.md)（类型化的命令）、[第 6 章](ch06-dimensional-analysis-making-the-compiler.md)（量纲类型，也就是带单位的类型）、[第 11 章](ch11-fourteen-tricks-from-the-trenches.md)（第 2 招——密封 trait，第 3 招——`#[non_exhaustive]`，第 5 招——`FromStr`）、[第 14 章](ch14-testing-type-level-guarantees.md)（`proptest`）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **边界（boundary）**：程序里“外面的数据进来”的那条分界线。数据从网络、硬盘或者别的程序来到你的程序，都得跨过它。可以把它想成大门口。
> - **校验 / 验证（validate）**：检查一份数据合不合法，比如“长度够不够”“格式对不对”。
> - **解析（parse）**：把原始数据读懂，变成程序里能直接用的东西。它和“校验”差在哪里，下面会细讲。
> - **类型（type）**：给每个值贴的“种类标签”，说明它是什么、能怎么用。
> - **平铺的（flat）**：数据的排法是固定的。第几个字节是什么，一开始就定死了，不用看前面的内容再决定。
> - **多态（polymorphic）**：这里说的是“同样一串字节，后面的字节是什么意思，要看前面的字节”。
> - **分派（dispatch）**：按前面的内容，决定后面的内容该怎么读。嵌套分派（nested dispatch）就是这样的判断一层套一层。
> - **IPMI**：服务器上一套专门用来监控和管理硬件的标准接口。这本书常用它举例。这一章会碰到它里面的两样东西。一个是 **FRU**（Field Replaceable Unit，现场可更换单元）记录：一份“部件登记信息”，记着机箱、主板、整台产品的厂商、序列号等情况。另一个是 **SEL（System Event Log，系统事件日志）**：记硬件事件的流水账，比如“内存出了一次错”，里面每一条叫一条 SEL 记录。
> - **Redfish 和 JSON**：Redfish 是另一套管理服务器的标准，走网络，用网页那样的方式交换数据。JSON 是一种通用的文字格式，把数据写成“名字：值”的组合，可以一层套一层。Redfish 传来的数据就是 JSON。

## 问题所在：“霰弹枪式”校验

先打个比方。

> **💡 生活比喻**
> 想一座不设大门的游乐园。游客随便就走进去了，于是每个游乐项目门口都得站一个检票员，各自把游客的票查一遍：票是不是真的？是不是今天的？全园几十个项目，同样的检查就做几十遍。更麻烦的是，每个检票员查的项目还不完全一样，总有一两个会漏查一项。
>
> 对应到程序里：游乐园是你的程序，项目门口的检票员是一个个函数，查票就是校验（validation）。游客手上那张票，从进门到玩完，始终是原来的样子，谁也不能只看一眼就放心。

在常见的代码里，校验散落在各处。每个收到数据的函数，都会“以防万一”（just in case）再把数据检查一遍：

```c
// C 语言——校验散落在整个代码库的各个角落
int process_fru_data(uint8_t *data, int len) {
    if (data == NULL) return -1;          // 检查：data 不是空指针
    if (len < 8) return -1;              // 检查：长度不小于最小值
    if (data[0] != 0x01) return -1;      // 检查：格式版本号
    if (checksum(data, len) != 0) return -1; // 检查：校验和

    // ……还有 10 个函数，把同样的检查再重复一遍……
}
```

这种写法叫“霰弹枪式校验”（shotgun validation）：检查像霰弹枪打出去的弹丸一样，撒得满地都是。它有两个毛病：

1. **重复（redundancy）**——同样的检查出现在几十个地方。
2. **不完整（incompleteness）**——哪个函数里漏了一项检查，哪里就有一个 bug。

> **📖 名词解释**
> - **`uint8_t`**：C 语言里“一个字节那么大的非负整数”（0 到 255），相当于 Rust 里的 `u8`。
> - **指针（pointer）**：一块指路牌，记着某份数据放在内存的哪个位置。`uint8_t *data` 就是一个指针，指向一串字节的开头。`data[0]` 是这串字节的第一个，`data[2]` 是第三个，编号从 0 数起。
> - **`NULL`**：空指针，也就是“哪儿都不指”的指针。`data == NULL` 是在问“这个指针是不是空的”。
> - **`return -1`**：C 语言里常见的报错办法：不返回结果，只返回 -1，表示“出错了”。
> - **格式版本（format version）**：数据是按第几版格式写的。这份 FRU 数据要求它是 `0x01`。
> - **校验和（checksum）**：按约定好的算法，用一串字节算出来的一个“核对用”的数。收到数据的一方重新算一遍，对得上，就说明数据没有损坏。

## 解析，而不是验证

先打个比方。

> **💡 生活比喻**
> 再看一家设了大门的游乐园。票只在大门查一次。查过了，工作人员就在你手腕上戴一个手环。园子里每个项目的工作人员只看手环：有，就放行。没有人会把你的票再要过去，重查一遍日期。手环只有一个地方能发，就是大门，而且只发给查过票的人。所以“手上有手环”这件事本身，就等于“票已经查过了”。
>
> 对应到程序里：大门是边界；门口查票，是在边界上校验一次；手环是一个专门的类型，也就是下面要写的 `ValidFru`；园里的各个项目，是程序里其他的函数，它们只认 `ValidFru`，不再自己检查。

“验证”和“解析”差在哪里？验证只是看一眼，回答“合法”或者“不合法”。数据还是原来那一串，查过这件事没有人记得住，所以下一个拿到它的函数只好再查一遍。解析多走一步：检查通过，就把原始数据变成一个**新类型**的值，比如 `ValidFru`。这种类型只有通过检查才造得出来。于是，手里拿着 `ValidFru` 的人不用问，就知道它一定是合法的。

这就是“构造即正确”（correct-by-construction）的做法：**在边界上校验一次，然后把“它是合法的”这个证明装在类型里带着走**。

```rust,ignore
/// 从线路上收到的原始字节——还没有校验过。
#[derive(Debug)]
pub struct RawFruData(Vec<u8>);
```

`pub struct RawFruData(Vec<u8>);` 这一行定义的是一个 **newtype（新类型）**：把一串字节 `Vec<u8>` 装进一个新类型里，起名叫 `RawFruData`，当成一种全新的东西来用。名字里的 Raw 是“生的、没加工的”。它装的是刚从线路上收到的原始字节，**还没有校验过**，所以谁都不能相信它里面的内容。

> **📖 名词解释**
> - **newtype（新类型）**：把一个现成的类型装进一个新定义的类型里，再起一个贴切的新名字，当成全新的种类来用。`RawFruData(Vec<u8>)` 就是把“一串字节”包了起来，起了个名字叫 `RawFruData`。
> - **`Vec<u8>`**：一串字节，长度可以随便多长。`u8` 是“一个字节那么大的非负整数”（0 到 255）。
> - **线路（wire）**：数据进来的“通路”，比如网线、网络连接。“从线路上收到”（from the wire）就是“刚从外面传进来”。
> - **`pub`**：公开（public）。别的代码可以用它。
> - **`#[derive(Debug)]`**：让编译器自动给这个类型添上“能打印出来看”的功能的标记。

### 实际案例：IPMI FRU 数据

下面这段代码就是那道“大门”。它分成三块：

- `ValidFru`：校验过的类型，也就是“手环”。
- `FruError`：一张“出错原因清单”。大门查票时发现哪一样不合格，就报哪一种错。
- `TryFrom`：大门本身。所有检查都写在它里面；全部通过，才发“手环”。

```rust,ignore
# #[derive(Debug)]
# pub struct RawFruData(Vec<u8>);

/// 经过校验的 IPMI FRU 数据。它只能通过 TryFrom 创建，
/// 而 TryFrom 会检查所有必须成立的规矩（不变量）。
/// 只要你手上有一个 ValidFru，
/// 就能保证它里面的数据全是对的。
#[derive(Debug)]
pub struct ValidFru {
    format_version: u8,
    internal_area_offset: u8,
    chassis_area_offset: u8,
    board_area_offset: u8,
    product_area_offset: u8,
    data: Vec<u8>,
}

#[derive(Debug)]
pub enum FruError {
    TooShort { actual: usize, minimum: usize },
    BadFormatVersion(u8),
    ChecksumMismatch { expected: u8, actual: u8 },
    InvalidAreaOffset { area: &'static str, offset: u8 },
}

impl std::fmt::Display for FruError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort { actual, minimum } =>
                write!(f, "FRU data too short: {actual} bytes (minimum {minimum})"),
            Self::BadFormatVersion(v) =>
                write!(f, "unsupported FRU format version: {v}"),
            Self::ChecksumMismatch { expected, actual } =>
                write!(f, "checksum mismatch: expected 0x{expected:02X}, got 0x{actual:02X}"),
            Self::InvalidAreaOffset { area, offset } =>
                write!(f, "invalid {area} area offset: {offset}"),
        }
    }
}

impl TryFrom<RawFruData> for ValidFru {
    type Error = FruError;

    fn try_from(raw: RawFruData) -> Result<Self, FruError> {
        let data = raw.0;

        // 第 1 步：检查长度
        if data.len() < 8 {
            return Err(FruError::TooShort {
                actual: data.len(),
                minimum: 8,
            });
        }

        // 第 2 步：格式版本号
        if data[0] != 0x01 {
            return Err(FruError::BadFormatVersion(data[0]));
        }

        // 第 3 步：校验和（头部是最前面的 8 个字节，校验和在 7 号字节，编号从 0 数起）
        let checksum: u8 = data[..8].iter().fold(0u8, |acc, &b| acc.wrapping_add(b));
        if checksum != 0 {
            return Err(FruError::ChecksumMismatch {
                expected: 0,
                actual: checksum,
            });
        }

        // 第 4 步：各个区的偏移量必须落在数据的范围之内
        for (name, idx) in [
            ("internal", 1), ("chassis", 2),
            ("board", 3), ("product", 4),
        ] {
            let offset = data[idx];
            if offset != 0 && (offset as usize * 8) >= data.len() {
                return Err(FruError::InvalidAreaOffset {
                    area: name,
                    offset,
                });
            }
        }

        // 所有检查都通过了——构造出经过校验的类型
        Ok(ValidFru {
            format_version: data[0],
            internal_area_offset: data[1],
            chassis_area_offset: data[2],
            board_area_offset: data[3],
            product_area_offset: data[4],
            data,
        })
    }
}

impl ValidFru {
    /// 用不着再校验——类型本身就保证了数据是对的。
    pub fn board_area(&self) -> Option<&[u8]> {
        if self.board_area_offset == 0 {
            return None;
        }
        let start = self.board_area_offset as usize * 8;
        Some(&self.data[start..])  // 安全——解析的时候已经检查过有没有越界
    }

    pub fn product_area(&self) -> Option<&[u8]> {
        if self.product_area_offset == 0 {
            return None;
        }
        let start = self.product_area_offset as usize * 8;
        Some(&self.data[start..])
    }

    pub fn format_version(&self) -> u8 {
        self.format_version
    }
}
```

> **📖 名词解释**
> - **`TryFrom`**：标准库里的一份能力清单（trait），意思是“可以试着从另一种类型的值转过来，而且可能转不过去”。`try_from` 是清单上规定的方法：转成了，交回 `Ok`，里面装着新类型的值；没转成，交回 `Err`，里面装着出错原因。
> - **不变量（invariant）**：一条要求永远成立的规矩。对 `ValidFru` 来说，就是 `try_from` 里检查的那几条：长度够、格式版本对、校验和对、各个区的偏移量没越界。
> - **私有（private）**：`ValidFru` 的字段都没有写 `pub`，只有定义它的那个模块内部能用，外面的代码碰不到。所以外人没法绕过 `try_from`，自己造一个假的 `ValidFru`。注释里说“只能通过 TryFrom 创建”，道理就在这里。
> - **枚举（enum）和变体（variant）**：枚举是“多选一”的盒子，变体是盒子里的一种情况。`FruError` 有四种变体：`TooShort`（太短）、`BadFormatVersion`（格式版本不对）、`ChecksumMismatch`（校验和对不上）、`InvalidAreaOffset`（某个区的偏移量不合法）。
> - **带数据的变体**：变体还能顺带装几个值。`BadFormatVersion(u8)` 装着它读到的那一个字节；`ChecksumMismatch { expected: u8, actual: u8 }` 装着“应该是多少”和“实际是多少”。
> - **区（area）和偏移量（offset）**：FRU 数据分成好几个区：内部区（internal）、机箱区（chassis）、主板区（board）、产品区（product）。偏移量记的是“这个区从哪里开始”。IPMI 规定偏移量以 8 个字节为一格来数，所以代码里把它乘以 8，才得到这个区从第几个字节开始。
> - **`Display`**：标准库里的一份能力清单，规定“这种值变成给人看的文字时，长什么样”。`write!(f, ...)` 是往那段文字里写内容。
> - **`usize`**：一种不带负号的整数类型，常用来表示长度和位置。
> - **`wrapping_add`**：“回绕加法”：加到 255 再加 1，就绕回 0。校验和就是用它把头部 8 个字节加起来，结果必须是 0。

任何一个函数，只要它的参数是 `&ValidFru`，它就**知道**这份数据是完好的（well-formed）。用不着再检查：

```rust,ignore
# pub struct ValidFru { board_area_offset: u8, data: Vec<u8> }
# impl ValidFru {
#     pub fn board_area(&self) -> Option<&[u8]> { None }
# }

/// 这个函数根本不用校验 FRU 数据。
/// 类型签名保证了：传进来的数据已经是合法的。
fn extract_board_serial(fru: &ValidFru) -> Option<String> {
    let board = fru.board_area()?;
    // ……从 board 区里解析出序列号……
    // 用不着检查越界——ValidFru 保证偏移量都在范围内
    Some("ABC123".to_string()) // 占位用的假数据（stub）
}

fn extract_board_manufacturer(fru: &ValidFru) -> Option<String> {
    let board = fru.board_area()?;
    // 还是不用校验——同样的保证
    Some("Acme Corp".to_string()) // 占位用的假数据（stub）
}
```

看这两个函数，`extract_board_serial`（提取主板序列号）和 `extract_board_manufacturer`（提取主板厂商）的第一行：参数写的是 `fru: &ValidFru`。在 Rust 里，参数的类型就是一道门禁。想调用这两个函数，你就得交出一个 `ValidFru`；而要得到 `ValidFru`，只有 `TryFrom` 这一条路。所以函数里面的代码可以放心地直接用，不用再查长度、查偏移量。

> **📖 名词解释**
> - **`&ValidFru`**：名字前面的 `&` 表示“借来用一用”，叫借用。这个函数只是借一个 `ValidFru` 来读，不改它。
> - **类型签名（signature）**：函数最前面那一行，写着函数要收哪种东西、会还回哪种东西。它相当于贴在窗口上的告示牌。
> - **`Option`**：盒子里可能有、也可能没有。有，就是 `Some`，里面装着值；没有，就是 `None`。这里返回 `None` 的意思是“这份 FRU 数据里没有主板区”。
> - **`?`**：跟在一个可能失败的调用后面。结果是 `Some`，就把里面的值取出来接着往下做；是 `None`，就让当前函数也立刻返回 `None`。
> - **越界检查（bounds check）**：确认要取的位置没有超出数据的长度，免得读到不该读的地方。
> - **占位（stub）**：先放着顶替真实现的假代码。`Some("ABC123".to_string())` 只是随便给一个值，表示“这里以后会返回真的序列号”。

## 经过校验的 Redfish JSON

同样的套路也适用于 Redfish API 的回应。解析一次，把“合法性”装在类型里带着走：

```rust,ignore
use std::collections::HashMap;

/// 从 Redfish 的一个接口（endpoint）收到的原始 JSON 字符串。
pub struct RawRedfishResponse(pub String);

/// 一份经过校验的 Redfish 散热（Thermal）回应。
/// 所有必填的字段都保证存在，而且取值在合理范围内。
#[derive(Debug)]
pub struct ValidThermalResponse {
    pub temperatures: Vec<ValidTemperatureReading>,
    pub fans: Vec<ValidFanReading>,
}

#[derive(Debug)]
pub struct ValidTemperatureReading {
    pub name: String,
    pub reading_celsius: f64,     // 保证不是 NaN，而且在传感器的量程之内
    pub upper_critical: f64,
    pub status: HealthStatus,
}

#[derive(Debug)]
pub struct ValidFanReading {
    pub name: String,
    pub reading_rpm: u32,        // 保证大于 0（对确实装着的风扇而言）
    pub status: HealthStatus,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HealthStatus {
    Ok,
    Warning,
    Critical,
}

#[derive(Debug)]
pub enum RedfishValidationError {
    MissingField(&'static str),
    OutOfRange { field: &'static str, value: f64 },
    InvalidStatus(String),
}

impl std::fmt::Display for RedfishValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingField(name) => write!(f, "missing required field: {name}"),
            Self::OutOfRange { field, value } =>
                write!(f, "field {field} out of range: {value}"),
            Self::InvalidStatus(s) => write!(f, "invalid health status: {s}"),
        }
    }
}

// 校验过一次以后，下游的代码再也不重复检查：
fn check_thermal_health(thermal: &ValidThermalResponse) -> bool {
    // 用不着检查字段缺没缺、值是不是 NaN。
    // ValidThermalResponse 保证所有读数都是合理的。
    thermal.temperatures.iter().all(|t| {
        t.reading_celsius < t.upper_critical && t.status != HealthStatus::Critical
    }) && thermal.fans.iter().all(|f| {
        f.reading_rpm > 0 && f.status != HealthStatus::Critical
    })
}
```

这段代码还是“大门加手环”的结构：`RawRedfishResponse` 是大门外的生数据（一段 JSON 文字）；`ValidThermalResponse` 是手环，里面装着校验过的温度读数和风扇读数；`RedfishValidationError` 是出错原因清单。最后的 `check_thermal_health` 相当于园里的“项目”：它是校验之后的下游代码，直接拿读数做判断，不再检查一遍。

> **📖 名词解释**
> - **API**：一个程序对外开放的用法说明，别人可以调用哪些功能、该传哪些数据。
> - **回应（response）**：你发一个请求，对方回给你的那份数据。
> - **接口地址（endpoint）**：网络服务上一个具体的地址，访问它就能拿到某一种数据。
> - **散热（Thermal）**：Redfish 里管温度和风扇的那一类信息。
> - **读数（reading）**：传感器量出来的数。`reading_celsius` 是摄氏温度，`reading_rpm` 是风扇每分钟转多少圈。
> - **字段（field）**：结构体里的一项，比如 `name`、`reading_celsius`。
> - **NaN**：英文 Not a Number 的缩写，“不是一个数”。它是 `f64` 里一种特殊的值，表示“这里没有得到正常的数”。它和任何数比大小，结果都是“不成立”。
> - **`f64`、`u32`**：Rust 自带的两种数字类型。`f64` 能装带小数的数；`u32` 只装 0 和正整数。
> - **`#[derive(...)]`**：让编译器自动替这个类型实现几种现成功能的标记。`Debug` 表示“能打印出来看”；`Clone` 和 `Copy` 表示“能复制”；`PartialEq` 表示“能用 `==` 判断是否相等”。
> - **迭代器的 `.all(...)`**：对表里的每一项都问一句“括号里的条件成立吗”，全部成立才回答“是”。竖线里的 `|t|` 是一个小函数，叫闭包，`t` 就是正在被检查的那一项。
> - **下游（downstream）**：数据往后流，接下来用到它的那些代码。

## 多态数据的校验：IPMI SEL 记录

先打个比方。

> **💡 生活比喻**
> 你和朋友约好一套暗号：每条消息开头的字，决定后面的数字是什么意思。开头是“温”，后面的数字就是温度；开头是“转”，后面的数字就是风扇每分钟转多少圈。同样是“85”，你不能上来就读。得先看开头的字，才知道该按哪种意思去理解它。
>
> 对应到程序里：开头的字，是 SEL 记录里靠前的几个字节；后面的数字，是剩下的字节；“按哪种意思去读”，就是下面要讲的一层套一层的分派。

前面两个案例，校验的都是**平铺的**（flat）结构：一种是排法固定的字节（FRU），一种是事先知道格式（schema）的 JSON 文档（Redfish）。真实世界里的数据，常常是**多态的（polymorphic）**：后面的字节是什么意思，取决于前面的字节。IPMI 的系统事件日志（System Event Log，简称 SEL）记录，就是最典型的例子。

### 问题长什么样

每一条 SEL 记录都正好是 16 个字节。可是这些字节*是什么意思*，要沿着一串分派链（dispatch chain）一层层查下去才知道：

```
Byte 2: Record Type
  ├─ 0x02 → System Event
  │    Byte 10[6:4]: Event Type
  │      ├─ 0x01       → Threshold event (reading + threshold in data bytes 2-3)
  │      ├─ 0x02-0x0C  → Discrete event (bit in offset field)
  │      └─ 0x6F       → Sensor-specific (meaning depends on Sensor Type in byte 7)
  │           Byte 7: Sensor Type
  │             ├─ 0x01 → Temperature events
  │             ├─ 0x02 → Voltage events
  │             ├─ 0x04 → Fan events
  │             ├─ 0x07 → Processor events
  │             ├─ 0x0C → Memory events
  │             ├─ 0x08 → Power Supply events
  │             └─ ...  → (42 sensor types in IPMI 2.0 Table 42-3)
  ├─ 0xC0-0xDF → OEM Timestamped
  └─ 0xE0-0xFF → OEM Non-Timestamped
```

把这张图用大白话读一遍。图里的 `Byte 2`，就是下面代码里的 `data[2]`：字节从 0 开始编号，所以 `Byte 2` 其实是从头数的第 3 个字节。

1. 先看 `Byte 2`，它叫记录类型（Record Type）。
2. 它是 `0x02`：这是一条系统事件（System Event）。意思还没定，要接着看 `Byte 10` 的第 6 位到第 4 位，图里写成 `Byte 10[6:4]`。那是事件类型（Event Type）。
3. 事件类型是 `0x01`：阈值事件（Threshold event）。读数和阈值记在 2 号、3 号数据字节里。
4. 事件类型是 `0x02` 到 `0x0C`：离散事件（Discrete event）。具体是哪一件事，由偏移量字段（offset field）里的位来标出。
5. 事件类型是 `0x6F`：传感器专用事件（Sensor-specific）。它的意思取决于 `Byte 7` 里的传感器类型（Sensor Type），还要再往下查一层。
6. `Byte 7` 是传感器类型：`0x01` 是温度事件，`0x02` 是电压事件，`0x04` 是风扇事件，`0x07` 是处理器事件，`0x0C` 是内存事件，`0x08` 是电源事件，等等。IPMI 2.0 规范的表 42-3 里，一共有 42 种传感器类型。
7. 回到最外层。`Byte 2` 是 `0xC0` 到 `0xDF`：带时间戳的 OEM 记录（OEM Timestamped）。`Byte 2` 是 `0xE0` 到 `0xFF`：不带时间戳的 OEM 记录（OEM Non-Timestamped）。

在 C 语言里，这要写成 `switch` 里套 `switch`，再套 `switch`，一共三层。三层用的，都是同一个 `uint8_t *data` 指针。漏掉一层、看错了规范里的表格、或者取错了字节，这个 bug 都是悄无声息（silent）的。

```c
// C 语言——多态数据的解析难题
void process_sel_entry(uint8_t *data, int len) {
    if (data[2] == 0x02) {  // 系统事件（system event）
        uint8_t event_type = (data[10] >> 4) & 0x07;
        if (event_type == 0x01) {  // 阈值事件（threshold）
            uint8_t reading = data[11];   // 🐛 还是说，读数其实在 data[13]？
            uint8_t threshold = data[12]; // 🐛 规范说 12 号字节是触发值（trigger），不是阈值（threshold）
            printf("Temp: %d crossed %d\n", reading, threshold);
        } else if (event_type == 0x6F) {  // 传感器专用事件（sensor-specific）
            uint8_t sensor_type = data[7];
            if (sensor_type == 0x0C) {  // 内存
                // 🐛 忘了检查事件数据 1（event data 1）里的偏移位
                printf("Memory ECC error\n");
            }
            // 🐛 没有 else——另外 30 多种传感器类型被悄悄丢掉了
        }
    }
    // 🐛 OEM 记录类型被悄悄忽略
}
```

上面说的“悄无声息”，就是这个意思：代码里那五处 🐛 都不会报错。读错字节的，照常打印结果；漏掉的情况，直接跳过，一声不吭。

> **📖 名词解释**
> - **`switch`**：C 语言里“分情况选择”的写法。看一个值是多少，就跳到对应的那段代码去执行，和 Rust 的 `match` 类似。
> - **`else`**：`if` 的另一半。前面的情况都不符合时，才执行 `else` 后面的代码。
> - **规范（spec）**：把数据的格式、每个值的含义一条条写清楚的标准文档。软件按它来解读数据。
> - **十六进制和位（bit）**：`0x` 开头的数是十六进制写法（逢十六进一），比如 `0x0C` 就是十进制的 12。一个字节由 8 个位组成，每个位是 0 或 1。代码里的 `>> 4` 是“整体往右挪 4 位”，`& 0x07` 是“只留下最低的 3 位”。两句合起来，就是从 `Byte 10` 里取出第 6 位到第 4 位。
> - **阈值（threshold）和触发值（trigger）**：阈值是事先划好的一条线；触发值是事件发生那一刻传感器量到的读数。读数越过了阈值，就是一次阈值事件。
> - **离散事件（discrete event）**：不用“越过了哪条线”来描述的事件。它报告的是“发生了哪一件事”，具体是哪一件，由偏移量字段来指明。
> - **传感器专用事件（sensor-specific event）**：这类事件的意思随传感器的种类而变，所以要先查传感器类型，再查这种传感器对应的是哪件事。
> - **事件数据（event data）**：SEL 记录末尾专门放事件细节的 3 个字节，依次叫事件数据 1、2、3。其中一些位是偏移量字段，用来指明具体是哪一件事。
> - **OEM（Original Equipment Manufacturer，原始设备制造商）**：这里指设备厂商自己。`0xC0` 到 `0xFF` 这一段记录类型，留给厂商自己规定。
> - **时间戳（timestamp）**：记着“这件事发生在哪个时刻”的一个数。
> - **ECC（Error Correction Code，纠错码）**：内存用来发现并纠正数据错误的编码技术。代码里的“Memory ECC error”就是“内存出了一次 ECC 错误”。

### 第 1 步——解析外层框架

先打个比方。

> **💡 生活比喻**
> 快递分拣房。外面送来的包裹，分拣员第一眼先看面单上的“类型”一栏：是“系统事件”，是“带时间戳的 OEM 记录”，还是“不带时间戳的 OEM 记录”。看清了，就把包裹放进对应的格子，格子上贴好标签。后面的每个经手人都不用再拆开包裹、猜里面装的是什么，看标签就知道。这里的质检员还特别较真：三种格子你必须全都考虑到，漏掉一种，他就不放行。
>
> 对应到程序里：还没拆过的包裹是 `RawSelRecord`（原始记录）；面单上的“类型”是 16 个字节里的 `d[2]`，也就是记录类型（record type）；分拣员是 `TryFrom` 里最后那个 `match`；三种格子是 `ValidSelRecord` 的三个变体；较真的质检员是编译器。

第一个 `TryFrom` 按照**记录类型**来分派（dispatch）——也就是这个联合类型（union）最外面的一层：

```rust,ignore
/// 原始的 16 字节 SEL 记录，直接取自 `Get SEL Entry`（IPMI 命令 0x43）。
pub struct RawSelRecord(pub [u8; 16]);

/// 校验过的 SEL 记录——记录类型已经分派处理，所有字段都检查过了。
pub enum ValidSelRecord {
    SystemEvent(SystemEventRecord),
    OemTimestamped(OemTimestampedRecord),
    OemNonTimestamped(OemNonTimestampedRecord),
}

#[derive(Debug)]
pub struct OemTimestampedRecord {
    pub record_id: u16,
    pub timestamp: u32,
    pub manufacturer_id: [u8; 3],
    pub oem_data: [u8; 6],
}

#[derive(Debug)]
pub struct OemNonTimestampedRecord {
    pub record_id: u16,
    pub oem_data: [u8; 13],
}

#[derive(Debug)]
pub enum SelParseError {
    UnknownRecordType(u8),
    UnknownSensorType(u8),
    UnknownEventType(u8),
    InvalidEventData { reason: &'static str },
}

impl std::fmt::Display for SelParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownRecordType(t) => write!(f, "unknown record type: 0x{t:02X}"),
            Self::UnknownSensorType(t) => write!(f, "unknown sensor type: 0x{t:02X}"),
            Self::UnknownEventType(t) => write!(f, "unknown event type: 0x{t:02X}"),
            Self::InvalidEventData { reason } => write!(f, "invalid event data: {reason}"),
        }
    }
}

impl TryFrom<RawSelRecord> for ValidSelRecord {
    type Error = SelParseError;

    fn try_from(raw: RawSelRecord) -> Result<Self, SelParseError> {
        let d = &raw.0;
        let record_id = u16::from_le_bytes([d[0], d[1]]);

        match d[2] {
            0x02 => {
                let system = parse_system_event(record_id, d)?;
                Ok(ValidSelRecord::SystemEvent(system))
            }
            0xC0..=0xDF => {
                Ok(ValidSelRecord::OemTimestamped(OemTimestampedRecord {
                    record_id,
                    timestamp: u32::from_le_bytes([d[3], d[4], d[5], d[6]]),
                    manufacturer_id: [d[7], d[8], d[9]],
                    oem_data: [d[10], d[11], d[12], d[13], d[14], d[15]],
                }))
            }
            0xE0..=0xFF => {
                Ok(ValidSelRecord::OemNonTimestamped(OemNonTimestampedRecord {
                    record_id,
                    oem_data: [d[3], d[4], d[5], d[6], d[7], d[8], d[9],
                               d[10], d[11], d[12], d[13], d[14], d[15]],
                }))
            }
            other => Err(SelParseError::UnknownRecordType(other)),
        }
    }
}
```

过了这道边界以后，每个使用方（consumer）都是对着这个枚举做 `match`。编译器会强制你把三种记录类型全都处理到——你不可能“忘记”OEM 记录。这就是比喻里那位较真的质检员：`match` 里少写一个变体，程序就编译不过。

> **📖 名词解释**
> - **SEL（System Event Log，系统事件日志）**：服务器主板记的一本“事件账”，温度过高、内存出错这类事都往里记一条。每条记录固定是 16 个字节。
> - **分派（dispatch）**：看一个值是多少，决定接下来走哪条路。这里看的是 `d[2]`，也就是 16 个字节里从 0 数起的第 2 个（第 3 个字节）。
> - **联合类型（union）/ 和类型（sum type）**：把几种不同的类型合在一起，每次只可能是其中一种。Rust 里它就是枚举（enum），也就是“多选一”的盒子。`ValidSelRecord` 就是一个联合：一条记录只可能是三种里的一种。
> - **使用方（consumer）**：拿到解析好的记录、拿它去做事的代码。
> - **OEM（Original Equipment Manufacturer，原始设备制造商）**：这里指服务器厂商。OEM 记录是厂商按自己的格式写的，所以代码只把它的数据原样保存（`oem_data`）。`OemTimestamped` 是“带时间戳的 OEM 记录”，`OemNonTimestamped` 是“不带时间戳的 OEM 记录”。
> - **`record_id`、时间戳（timestamp）**：`record_id` 是这条记录的编号；时间戳记的是这件事什么时候发生，用一个数字表示。
> - **`SelParseError`（解析错误）**：解析不下去时有四种情况：`UnknownRecordType`（不认识这个记录类型）、`UnknownSensorType`（不认识这个传感器类型）、`UnknownEventType`（不认识这个事件类型）、`InvalidEventData`（事件数据不合法，`reason` 里用一段文字说明原因）。
> - **`Display`**：标准库里的一份能力清单，规定“怎样把这个值写成给人看的文字”。`impl std::fmt::Display for SelParseError` 那一段，就是在教四种错误各自该打印成什么句子。`0x{t:02X}` 的意思是：以 `0x` 开头，后面把这个数写成两位的十六进制（字母大写），不够两位就在前面补 0。`Self` 指“正在实现的这个类型自己”，这里就是 `SelParseError`。
> - **`#[derive(Debug)]`、`pub`**：`#[derive(...)]` 让编译器自动给这个类型添上括号里列的能力，`Debug` 是“能用调试格式打印出来看”。`pub` 是 public（公开），表示外面的代码也能用它。
> - **`u16::from_le_bytes`（小端序）**：把几个字节拼成一个整数。`le` 是 little-endian（小端序）：排在前的字节是低位，排在后的字节是高位。`u16` 是占 2 个字节的非负整数，`u32` 占 4 个字节。
> - **`0xC0..=0xDF`、`other =>`**：`..=` 是“从……到……，两头都算”的区间写法。`other =>` 是兜底分支：前面的值都对不上，就走这里，`other` 里装着那个对不上的值。
> - **`?`**：跟在一个可能出错的表达式后面。结果是 `Ok`，就取出里面的值接着往下走；结果是 `Err`，就把这个错误原样返回给上一层。`parse_system_event` 是第 3 步要写的解析函数。

### 第 2 步——解析系统事件：传感器类型 → 带类型的事件

再打个比方。

> **💡 生活比喻**
> 图书馆的分类号。找一本书，分类号要一层一层地读：先看最前面，它决定这本书属于哪个大类；大类定了，后面的数字才有意义。同样是“01”，排在“文学”下面和排在“历史”下面，指的是完全不同的两本书。只看后面的数字、不看大类，一定会找错书。
>
> 对应到程序里：大类是传感器类型 `SensorType`；大类下面的编号是事件数据里的 `offset`；一层套一层的分类号，就是下面说的嵌套枚举。

里面这一层的分派，把事件数据的几个字节变成一个**和类型（sum type）**，按传感器类型来区分。C 语言里“`switch` 里再套 `switch`”的写法，到了这里就变成了**嵌套枚举（nested enum）**：

```rust,ignore
#[derive(Debug)]
pub struct SystemEventRecord {
    pub record_id: u16,
    pub timestamp: u32,
    pub generator: GeneratorId,
    pub sensor_type: SensorType,
    pub sensor_number: u8,
    pub event_direction: EventDirection,
    pub event: TypedEvent,      // ← 关键在这里：事件数据是带类型的
}

#[derive(Debug)]
pub enum GeneratorId {
    Software(u8),
    Ipmb { slave_addr: u8, channel: u8, lun: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventDirection { Assertion, Deassertion }

// ──── 传感器 / 事件类型的层级 ────

/// 传感器类型，来自 IPMI 表 42-3。标成“不穷尽”（non-exhaustive），
/// 是因为将来的 IPMI 修订版本和 OEM 范围还会增加新的变体（见第 11 章技巧 3）。
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SensorType {
    Temperature,    // 0x01
    Voltage,        // 0x02
    Current,        // 0x03
    Fan,            // 0x04
    PhysicalSecurity, // 0x05
    Processor,      // 0x07
    PowerSupply,    // 0x08
    Memory,         // 0x0C
    SystemEvent,    // 0x12
    Watchdog2,      // 0x23
}

/// 多态的载荷——每个变体带着自己那种类型的数据。
#[derive(Debug)]
pub enum TypedEvent {
    Threshold(ThresholdEvent),
    SensorSpecific(SensorSpecificEvent),
    Discrete { offset: u8, event_data: [u8; 3] },
}

/// 阈值事件带着两个值：触发时的读数，和被越过的阈值。
/// 两个都是原始的传感器数值（线性化之前的值），所以先用 u8 保存。
/// 经过 SDR 线性化以后，它们会变成带单位的类型（见第 6 章）。
#[derive(Debug)]
pub struct ThresholdEvent {
    pub crossing: ThresholdCrossing,
    pub trigger_reading: u8,
    pub threshold_value: u8,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThresholdCrossing {
    LowerNonCriticalLow,
    LowerNonCriticalHigh,
    LowerCriticalLow,
    LowerCriticalHigh,
    LowerNonRecoverableLow,
    LowerNonRecoverableHigh,
    UpperNonCriticalLow,
    UpperNonCriticalHigh,
    UpperCriticalLow,
    UpperCriticalHigh,
    UpperNonRecoverableLow,
    UpperNonRecoverableHigh,
}

/// 传感器专属事件——每种传感器类型有自己的一个变体，
/// 变体里是一个“穷尽”的枚举，列出了这种传感器定义的全部事件。
#[derive(Debug)]
pub enum SensorSpecificEvent {
    Temperature(TempEvent),
    Voltage(VoltageEvent),
    Fan(FanEvent),
    Processor(ProcessorEvent),
    PowerSupply(PowerSupplyEvent),
    Memory(MemoryEvent),
    PhysicalSecurity(PhysicalSecurityEvent),
    Watchdog(WatchdogEvent),
}

// ──── 每种传感器类型各自的事件枚举（来自 IPMI 表 42-3）────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MemoryEvent {
    CorrectableEcc,
    UncorrectableEcc,
    Parity,
    MemoryBoardScrubFailed,
    MemoryDeviceDisabled,
    CorrectableEccLogLimit,
    PresenceDetected,
    ConfigurationError,
    Spare,
    Throttled,
    CriticalOvertemperature,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PowerSupplyEvent {
    PresenceDetected,
    Failure,
    PredictiveFailure,
    InputLost,
    InputOutOfRange,
    InputLostOrOutOfRange,
    ConfigurationError,
    InactiveStandby,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TempEvent {
    UpperNonCritical,
    UpperCritical,
    UpperNonRecoverable,
    LowerNonCritical,
    LowerCritical,
    LowerNonRecoverable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VoltageEvent {
    UpperNonCritical,
    UpperCritical,
    UpperNonRecoverable,
    LowerNonCritical,
    LowerCritical,
    LowerNonRecoverable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FanEvent {
    UpperNonCritical,
    UpperCritical,
    UpperNonRecoverable,
    LowerNonCritical,
    LowerCritical,
    LowerNonRecoverable,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ProcessorEvent {
    Ierr,
    ThermalTrip,
    Frb1BistFailure,
    Frb2HangInPost,
    Frb3ProcessorStartupFailure,
    ConfigurationError,
    UncorrectableMachineCheck,
    PresenceDetected,
    Disabled,
    TerminatorPresenceDetected,
    Throttled,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PhysicalSecurityEvent {
    ChassisIntrusion,
    DriveIntrusion,
    IOCardAreaIntrusion,
    ProcessorAreaIntrusion,
    LanLeashedLost,
    UnauthorizedDocking,
    FanAreaIntrusion,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WatchdogEvent {
    BiosReset,
    OsReset,
    OsShutdown,
    OsPowerDown,
    OsPowerCycle,
    BiosNmi,
    Timer,
}
```

> **📖 名词解释**
> - **嵌套枚举（nested enum）**：枚举里面再装枚举，像盒子套盒子。这里一共套了四层：`ValidSelRecord::SystemEvent` 里装着 `SystemEventRecord`；它的 `event` 字段是 `TypedEvent`；`TypedEvent::SensorSpecific` 里装着 `SensorSpecificEvent`；后者的 `Memory` 变体里又装着 `MemoryEvent`。
> - **带数据的变体**：枚举的变体可以带东西。`Software(u8)` 用小括号装一个值；`Ipmb { slave_addr: u8, channel: u8, lun: u8 }` 像一个小结构体，每个值有自己的名字；`Assertion` 什么都不带。
> - **`SystemEventRecord`（系统事件记录）的字段**：`record_id` 是记录编号，`timestamp` 是时间戳，`generator` 是谁报上来的，`sensor_type` 是哪种传感器，`sensor_number` 是第几个传感器，`event_direction` 是事件方向，`event` 是事件本身。
> - **`GeneratorId`（生成者编号）**：`Software` 表示这条事件是软件报的；`Ipmb` 表示是 IPMB 总线上的一台硬件设备报的，`slave_addr`（地址）、`channel`（通道）、`lun` 是用来指认它的三个编号。IPMB 是 IPMI 里连接各个管理部件的一条总线。
> - **`EventDirection`（事件方向）**：`Assertion`（断言）表示“这件事发生了，现在成立”；`Deassertion`（撤销断言）表示“这件事不再成立了”。比如温度冲过上限是一次断言，降回正常是一次撤销。
> - **`SensorType`（传感器类型）**：温度（`Temperature`）、电压（`Voltage`）、电流（`Current`）、风扇（`Fan`）、机箱安全（`PhysicalSecurity`）、处理器（`Processor`）、电源（`PowerSupply`）、内存（`Memory`）、系统事件（`SystemEvent`）、看门狗（`Watchdog2`）。每个变体后面的注释是它在 IPMI 表 42-3（IPMI 规范里的一张表）里的编号。
> - **`#[derive(...)]` 里的另外几样**：`Clone` 是“能克隆出一份”；`Copy` 是“复制起来很便宜，赋值时就自动复制，原值还在”；`PartialEq` 是“能用 `==` 比较是否相等”。
> - **`#[non_exhaustive]`（不穷尽）**：标在枚举上，意思是“以后还会添新的变体”。这样一来，在这个包（crate）之外，别人对它写 `match` 时必须留一条“其余情况”的兜底分支。第 11 章第 3 个技巧会细讲。
> - **`TypedEvent`（带类型的事件）、载荷（payload）**：载荷就是“事件里装的数据”。说它多态（polymorphic），是因为同一串字节，前面的大类不同，含义就不同。它有三种：`Threshold`（阈值事件）、`SensorSpecific`（传感器专属事件）、`Discrete`（离散事件）。
> - **阈值事件 `Threshold`**：阈值（threshold）是事先划好的一条线，读数越过它，就算发生一次事件。`trigger_reading` 是触发事件时的读数，`threshold_value` 是被越过的那条线的值。两个都是原始读数，所以用 `u8`（占 1 个字节的非负整数，0 到 255）保存。
> - **`ThresholdCrossing`（越线情况）**：名字分三段读。`Lower` / `Upper`：越的是下限还是上限；`NonCritical` / `Critical` / `NonRecoverable`：严重程度——还不太严重、严重、无法恢复；结尾的 `Low` / `High`：读数是往下掉穿过了线，还是往上升穿过了线。
> - **离散事件 `Discrete` 和 `offset`**：离散事件（discrete event）不是“读数越线”，而是“某一件具体的事发生了”。`offset` 是这件事的编号。`event_data` 是原来的 3 个事件数据字节，原样保存。
> - **传感器专属事件 `SensorSpecific`**：也是“某一件具体的事”，但它是什么意思，要看传感器类型：同一个编号，内存传感器是一种意思，换一种传感器就是另一种意思。所以 `SensorSpecificEvent` 给每种传感器类型准备了一个变体，变体里装着这种传感器专属的事件枚举，也就是后面从 `MemoryEvent` 到 `WatchdogEvent` 的八个枚举。名字都是 IPMI 里的英文术语，例如 `MemoryEvent::CorrectableEcc` 是“可纠正的 ECC 错误”（ECC 是内存的一种纠错技术），`PowerSupplyEvent::Failure` 是“电源故障”，`PhysicalSecurityEvent::ChassisIntrusion` 是“机箱被打开过”。
> - **SDR 线性化（linearization）、带单位的类型（dimensional types）**：传感器直接交出来的常常是原始读数，要按 SDR 里记的换算方法算一遍，才是真正的温度、电压。这一步叫线性化。算完的值可以放进带单位的类型里，比如 `Celsius`（摄氏度），这是第 6 章讲过的内容。
> - **看门狗（watchdog）**：一个小计时器。软件必须按时来“报到”，很久不来，看门狗就认定系统卡死了，把机器重启。

### 第 3 步——解析器的接线：把各层解析函数连起来

第 1 步的 `TryFrom` 碰到 `0x02`（系统事件记录）时，调用了一个叫 `parse_system_event` 的函数，它的定义当时还没出现。这一步就把它补上，连同它请来帮忙的三个小函数。“接线”（wiring）说的就是这件事：把各个零件一根线一根线地连起来，让整台机器转起来。

还是上一段那个快递分拣房。这一回，我们走进它的里屋。

> **💡 生活比喻**
> 包裹要放进“系统事件”那个格子，还得先过里屋几位分拣员的手。每位分拣员手里有一本编号对照表：一位查“传感器类型”的编号，一位查“越线情况”的编号，还有一位按传感器的种类，翻它那一本“专属事件表”。查到了，就在登记单的对应栏里写上明确的名字。表上查不到的编号，他们不瞎填，而是在退件单上写明原因，把包裹退回去。
>
> 对应到程序里：里屋的分拣员是下面这几个 `parse_` 开头的函数；登记单是 `SystemEventRecord`，上面每一栏都是带类型的枚举；编号对照表是 IPMI 规范定下的那些编号（第 2 步提过的表 42-3）；退件单是 `SelParseError`。

```rust,ignore
fn parse_system_event(record_id: u16, d: &[u8]) -> Result<SystemEventRecord, SelParseError> {
    let timestamp = u32::from_le_bytes([d[3], d[4], d[5], d[6]]);

    let generator = if d[7] & 0x01 == 0 {
        GeneratorId::Ipmb {
            slave_addr: d[7] & 0xFE,
            channel: (d[8] >> 4) & 0x0F,
            lun: d[8] & 0x03,
        }
    } else {
        GeneratorId::Software(d[7])
    };

    let sensor_type = parse_sensor_type(d[10])?;
    let sensor_number = d[11];
    let event_direction = if d[12] & 0x80 != 0 {
        EventDirection::Deassertion
    } else {
        EventDirection::Assertion
    };

    let event_type_code = d[12] & 0x7F;
    let event_data = [d[13], d[14], d[15]];

    let event = match event_type_code {
        0x01 => {
            // 阈值事件——事件数据的第 2 个字节是触发时的读数，第 3 个字节是阈值
            let offset = event_data[0] & 0x0F;
            TypedEvent::Threshold(ThresholdEvent {
                crossing: parse_threshold_crossing(offset)?,
                trigger_reading: event_data[1],
                threshold_value: event_data[2],
            })
        }
        0x6F => {
            // 传感器专属事件——按传感器类型分派
            let offset = event_data[0] & 0x0F;
            let specific = parse_sensor_specific(&sensor_type, offset)?;
            TypedEvent::SensorSpecific(specific)
        }
        0x02..=0x0C => {
            // 通用的离散事件
            TypedEvent::Discrete { offset: event_data[0] & 0x0F, event_data }
        }
        other => return Err(SelParseError::UnknownEventType(other)),
    };

    Ok(SystemEventRecord {
        record_id,
        timestamp,
        generator,
        sensor_type,
        sensor_number,
        event_direction,
        event,
    })
}

fn parse_sensor_type(code: u8) -> Result<SensorType, SelParseError> {
    match code {
        0x01 => Ok(SensorType::Temperature),
        0x02 => Ok(SensorType::Voltage),
        0x03 => Ok(SensorType::Current),
        0x04 => Ok(SensorType::Fan),
        0x05 => Ok(SensorType::PhysicalSecurity),
        0x07 => Ok(SensorType::Processor),
        0x08 => Ok(SensorType::PowerSupply),
        0x0C => Ok(SensorType::Memory),
        0x12 => Ok(SensorType::SystemEvent),
        0x23 => Ok(SensorType::Watchdog2),
        other => Err(SelParseError::UnknownSensorType(other)),
    }
}

fn parse_threshold_crossing(offset: u8) -> Result<ThresholdCrossing, SelParseError> {
    match offset {
        0x00 => Ok(ThresholdCrossing::LowerNonCriticalLow),
        0x01 => Ok(ThresholdCrossing::LowerNonCriticalHigh),
        0x02 => Ok(ThresholdCrossing::LowerCriticalLow),
        0x03 => Ok(ThresholdCrossing::LowerCriticalHigh),
        0x04 => Ok(ThresholdCrossing::LowerNonRecoverableLow),
        0x05 => Ok(ThresholdCrossing::LowerNonRecoverableHigh),
        0x06 => Ok(ThresholdCrossing::UpperNonCriticalLow),
        0x07 => Ok(ThresholdCrossing::UpperNonCriticalHigh),
        0x08 => Ok(ThresholdCrossing::UpperCriticalLow),
        0x09 => Ok(ThresholdCrossing::UpperCriticalHigh),
        0x0A => Ok(ThresholdCrossing::UpperNonRecoverableLow),
        0x0B => Ok(ThresholdCrossing::UpperNonRecoverableHigh),
        _ => Err(SelParseError::InvalidEventData {
            reason: "threshold offset out of range",
        }),
    }
}

fn parse_sensor_specific(
    sensor_type: &SensorType,
    offset: u8,
) -> Result<SensorSpecificEvent, SelParseError> {
    match sensor_type {
        SensorType::Memory => {
            let ev = match offset {
                0x00 => MemoryEvent::CorrectableEcc,
                0x01 => MemoryEvent::UncorrectableEcc,
                0x02 => MemoryEvent::Parity,
                0x03 => MemoryEvent::MemoryBoardScrubFailed,
                0x04 => MemoryEvent::MemoryDeviceDisabled,
                0x05 => MemoryEvent::CorrectableEccLogLimit,
                0x06 => MemoryEvent::PresenceDetected,
                0x07 => MemoryEvent::ConfigurationError,
                0x08 => MemoryEvent::Spare,
                0x09 => MemoryEvent::Throttled,
                0x0A => MemoryEvent::CriticalOvertemperature,
                _ => return Err(SelParseError::InvalidEventData {
                    reason: "unknown memory event offset",
                }),
            };
            Ok(SensorSpecificEvent::Memory(ev))
        }
        SensorType::PowerSupply => {
            let ev = match offset {
                0x00 => PowerSupplyEvent::PresenceDetected,
                0x01 => PowerSupplyEvent::Failure,
                0x02 => PowerSupplyEvent::PredictiveFailure,
                0x03 => PowerSupplyEvent::InputLost,
                0x04 => PowerSupplyEvent::InputOutOfRange,
                0x05 => PowerSupplyEvent::InputLostOrOutOfRange,
                0x06 => PowerSupplyEvent::ConfigurationError,
                0x07 => PowerSupplyEvent::InactiveStandby,
                _ => return Err(SelParseError::InvalidEventData {
                    reason: "unknown power supply event offset",
                }),
            };
            Ok(SensorSpecificEvent::PowerSupply(ev))
        }
        SensorType::Processor => {
            let ev = match offset {
                0x00 => ProcessorEvent::Ierr,
                0x01 => ProcessorEvent::ThermalTrip,
                0x02 => ProcessorEvent::Frb1BistFailure,
                0x03 => ProcessorEvent::Frb2HangInPost,
                0x04 => ProcessorEvent::Frb3ProcessorStartupFailure,
                0x05 => ProcessorEvent::ConfigurationError,
                0x06 => ProcessorEvent::UncorrectableMachineCheck,
                0x07 => ProcessorEvent::PresenceDetected,
                0x08 => ProcessorEvent::Disabled,
                0x09 => ProcessorEvent::TerminatorPresenceDetected,
                0x0A => ProcessorEvent::Throttled,
                _ => return Err(SelParseError::InvalidEventData {
                    reason: "unknown processor event offset",
                }),
            };
            Ok(SensorSpecificEvent::Processor(ev))
        }
        // 剩下的几种写法和上面一样：温度、电压、风扇等传感器依此类推。
        // 每种传感器类型都把自己的 offset 编号对应到一个专门的枚举。
        _ => Err(SelParseError::InvalidEventData {
            reason: "sensor-specific dispatch not implemented for this sensor type",
        }),
    }
}
```

这段代码里，三个小函数是同一种写法：拿编号去查表，查到了就装进带类型的枚举；查不到就返回错误。不认识的传感器类型、不认识的事件类型，原样的编号会装在错误里（比如 `UnknownSensorType(other)`）一起退回去；事件数据对不上，则在 `reason` 里用一段文字写明原因。那几段英文是程序运行时真正要打印出来的内容，所以保持原样。

> **📖 名词解释**
> - **解析器（parser）、接线（wiring）**：解析器是把原始字节翻译成带类型的值的那段代码；接线是把各个零件连起来。`parse_system_event` 负责整条系统事件记录，其中三件事分给了三个小函数：`parse_sensor_type` 查传感器类型，`parse_threshold_crossing` 查越线情况，`parse_sensor_specific` 查传感器专属事件。
> - **`0x` 开头的数、`&`、`>>`**：`0x01`、`0xFE` 这样的是十六进制数（逢 16 进一位）。`&` 是按位与：两个数同一位上都是 1，结果那一位才是 1，所以常用来“只留想要的几位”，例如 `d[7] & 0x01` 只留最低的那一位，`& 0x0F` 只留低 4 位。`>> 4` 是右移 4 位：把高 4 位挪到低 4 位上，好单独看它们。
> - **生成者怎么判断**：`d[7] & 0x01 == 0`，也就是生成者编号的最低位是 0，就按 IPMB 设备处理，记下从地址（`slave_addr`）、通道（`channel`）和 `lun`（逻辑单元号）；最低位是 1，就按软件处理，记下软件的编号。
> - **事件类型 `event_type_code`、事件数据 `event_data`**：事件类型说这是哪一大类事件（阈值、离散、传感器专属），事件数据是记录最后的 3 个字节。事件数据第 1 个字节的低 4 位叫 `offset`，是“具体是哪一件事”的编号，第 2 步讲过。

### 第 4 步——使用带类型的 SEL 记录

解析完以后，下游（downstream）的代码——也就是拿到解析结果接着干活的那部分——就对着嵌套枚举做模式匹配（pattern matching）：看盒子里装的是哪一种情况，再走对应的那条路。编译器会强制你把每种情况都处理到，这叫穷尽（exhaustive）：不会有哪种情况一声不响地漏过去（fallthrough），也不会忘掉哪一种传感器类型。

先打个比方。

> **💡 生活比喻**
> 包裹贴好标签、进了格子，后面的经手人就再也不拆包裹了。一位负责拉警报，桌上钉着一本《告警规定》：哪种标签要拉，哪种不用。规定只有一条硬要求：每一种标签都得写明“拉”还是“不拉”，不许留空白。较真的质检员会拿着标签清单逐条核对，少一条就不放行。另一位负责写说明，他给每种标签都准备了一句固定的话，不会写出“不明包裹”这种含糊的话。
>
> 对应到程序里：拉警报的人是 `should_alert`，《告警规定》是函数里那几条 `matches!`；写说明的人是 `describe`；质检员还是编译器，手里拿的是穷尽的 `match`。

```rust,ignore
/// 判断一条 SEL 事件要不要触发硬件告警。
/// 编译器保证每个变体都被处理到。
fn should_alert(record: &ValidSelRecord) -> bool {
    match record {
        ValidSelRecord::SystemEvent(sys) => match &sys.event {
            TypedEvent::Threshold(t) => {
                // 只要是“严重”或“无法恢复”级别的越线 → 告警
                matches!(t.crossing,
                    ThresholdCrossing::UpperCriticalLow
                    | ThresholdCrossing::UpperCriticalHigh
                    | ThresholdCrossing::LowerCriticalLow
                    | ThresholdCrossing::LowerCriticalHigh
                    | ThresholdCrossing::UpperNonRecoverableLow
                    | ThresholdCrossing::UpperNonRecoverableHigh
                    | ThresholdCrossing::LowerNonRecoverableLow
                    | ThresholdCrossing::LowerNonRecoverableHigh
                )
            }
            TypedEvent::SensorSpecific(ss) => match ss {
                SensorSpecificEvent::Memory(m) => matches!(m,
                    MemoryEvent::UncorrectableEcc
                    | MemoryEvent::Parity
                    | MemoryEvent::CriticalOvertemperature
                ),
                SensorSpecificEvent::PowerSupply(p) => matches!(p,
                    PowerSupplyEvent::Failure
                    | PowerSupplyEvent::InputLost
                ),
                SensorSpecificEvent::Processor(p) => matches!(p,
                    ProcessorEvent::Ierr
                    | ProcessorEvent::ThermalTrip
                    | ProcessorEvent::UncorrectableMachineCheck
                ),
                // 要是以后的版本里新增了一种传感器类型的变体呢？
                // ❌ 编译错误：模式没有覆盖全（non-exhaustive patterns）
                _ => false,
            },
            TypedEvent::Discrete { .. } => false,
        },
        // 按这条告警规定，OEM 记录不告警
        ValidSelRecord::OemTimestamped(_) => false,
        ValidSelRecord::OemNonTimestamped(_) => false,
    }
}

/// 生成一段给人看的描述。
/// 每个分支都给出一条具体的消息——没有“未知事件”这种兜底说法。
fn describe(record: &ValidSelRecord) -> String {
    match record {
        ValidSelRecord::SystemEvent(sys) => {
            let sensor = format!("{:?} sensor #{}", sys.sensor_type, sys.sensor_number);
            let dir = match sys.event_direction {
                EventDirection::Assertion => "asserted",
                EventDirection::Deassertion => "deasserted",
            };
            match &sys.event {
                TypedEvent::Threshold(t) => {
                    format!("{sensor}: {:?} {dir} (reading: 0x{:02X}, threshold: 0x{:02X})",
                        t.crossing, t.trigger_reading, t.threshold_value)
                }
                TypedEvent::SensorSpecific(ss) => {
                    format!("{sensor}: {ss:?} {dir}")
                }
                TypedEvent::Discrete { offset, .. } => {
                    format!("{sensor}: discrete offset {offset:#x} {dir}")
                }
            }
        }
        ValidSelRecord::OemTimestamped(oem) =>
            format!("OEM record 0x{:04X} (mfr {:02X}{:02X}{:02X})",
                oem.record_id,
                oem.manufacturer_id[0], oem.manufacturer_id[1], oem.manufacturer_id[2]),
        ValidSelRecord::OemNonTimestamped(oem) =>
            format!("OEM non-ts record 0x{:04X}", oem.record_id),
    }
}
```

`describe` 里，三种记录、三种事件各有一句具体的话，没有“未知事件”这种兜底说法。`should_alert` 里，传感器专属事件只点名了内存、电源、处理器三种，其余几种走 `_ => false`，一律不告警。

> **📖 名词解释**
> - **穷尽的模式匹配（exhaustive pattern matching）**：`match` 把盒子里可能有的每一种情况都写了一条分支，一条不漏。编译器会检查这一点：少写一种，就编译不过。这就是前面说的“不会有哪种情况一声不响地漏过去”。
> - **`matches!(值, 模式)`**：一个小工具（宏），问一句“这个值符不符合后面的模式？”符合回答 `true`，不符合回答 `false`。竖线 `|` 是“或者”，所以 `should_alert` 里最长的那条 `matches!` 的意思是：越线情况是这八种里的任何一种，就回答 `true`。
> - **`_ => false`**：`_` 是“剩下所有情况”的通配符。`SensorSpecificEvent` 一共有八个变体（见第 2 步的代码），这里只点名了 `Memory`、`PowerSupply`、`Processor` 三个，其余几种都走这条分支，回答 `false`。上面两行注释说的是另一面：只要 `match` 没覆盖所有变体——比如以后又添了一种传感器类型的变体，而你没写全——编译器就会报错 non-exhaustive patterns（模式没有覆盖全），不让它悄悄溜过去。
> - **告警规定（policy）**：事先定好的规矩，写明哪些事件要告警。`should_alert` 里的那几条 `matches!` 就是这条规定：八种“严重”或“无法恢复”的越线、三种内存事件、两种电源事件、三种处理器事件要告警；OEM 记录不告警。
> - **`format!` 里占位置的记号**：`{}` 用 Display 格式填值（给人看的写法）；`{:?}` 用 Debug 格式（给程序员调试看的写法，会打出变体的名字，比如 `Memory(CorrectableEcc)`）；`{sensor}` 是把变量 `sensor` 的值填在这里。`0x{:02X}` 是十六进制、字母大写、至少两位、不够就在前面补 0；`0x{:04X}` 是至少四位；`{:#x}` 是自动带上 `0x` 前缀的小写十六进制。

### 完整走一遍：从头到尾处理 SEL 记录

下面是一条完整的流程——从线路上送来的原始字节，一路走到“要不要告警”的决定——中间每一步带类型的交接（typed handoff）都写了出来。

再把这个比方走完整。

> **💡 生活比喻**
> 一整车包裹到了。每个包裹都先过分拣房：分得出去的，贴好标签才往里送；分不出去的，在门口的本子上记一笔，退回去，不往里送。进了门的包裹，先由写说明的人给它配一句话，再由拉警报的人对照《告警规定》决定拉不拉。从头到尾，大家手里传的都是贴好标签的包裹，没有人再去碰那些散装的字节。
>
> 对应到程序里：整车包裹是 `raw_entries`，每一件是 16 个字节的 `[u8; 16]`；分拣房是 `ValidSelRecord::try_from`；门口的本子是 `eprintln!` 打出来的那行出错信息；写说明的人是 `describe`，拉警报的人是 `should_alert`。

```rust,ignore
/// 处理从 BMC 拿来的所有 SEL 条目，生成带类型的告警。
fn process_sel_log(raw_entries: &[[u8; 16]]) -> Vec<String> {
    let mut alerts = Vec::new();

    for (i, raw_bytes) in raw_entries.iter().enumerate() {
        // ─── 边界：原始字节 → 校验过的记录 ───
        let raw = RawSelRecord(*raw_bytes);
        let record = match ValidSelRecord::try_from(raw) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("SEL entry {i}: parse error: {e}");
                continue;
            }
        };

        // ─── 从这里开始，一切都是带类型的 ───

        // 1. 描述这个事件（穷尽的 match——每个变体都覆盖到了）
        let description = describe(&record);
        println!("SEL[{i}]: {description}");

        // 2. 对照告警规定（穷尽的 match——编译器证明了没有遗漏）
        if should_alert(&record) {
            alerts.push(description);
        }

        // 3. 从阈值事件里提取带单位的读数
        if let ValidSelRecord::SystemEvent(sys) = &record {
            if let TypedEvent::Threshold(t) = &sys.event {
                // 编译器知道 t.trigger_reading 是阈值事件里的读数，
                // 而不是一个随便的字节。经过 SDR 线性化以后（第 6 章），这一行会变成：
                //   let temp: Celsius = linearize(t.trigger_reading, &sdr);
                // 到那时，Celsius 就不能拿来和 Rpm 比较了。
                println!(
                    "  → raw reading: 0x{:02X}, raw threshold: 0x{:02X}",
                    t.trigger_reading, t.threshold_value
                );
            }
        }
    }

    alerts
}

fn main() {
    // 例子：两条 SEL 条目（数据是为了演示编出来的）
    let sel_data: Vec<[u8; 16]> = vec![
        // 条目 1：系统事件，3 号内存传感器，传感器专属事件，
        //          offset 0x00 = CorrectableEcc（可纠正的 ECC 错误），断言
        [
            0x01, 0x00,       // 记录编号：1
            0x02,             // 记录类型：系统事件
            0x00, 0x00, 0x00, 0x00, // 时间戳（stub，占位用的假值）
            0x20,             // 生成者：IPMB 设备，从地址 0x20
            0x00,             // 通道 / lun
            0x04,             // 事件消息的版本号（rev）
            0x0C,             // 传感器类型：内存（0x0C）
            0x03,             // 传感器编号：3
            0x6F,             // 事件方向：断言；事件类型：传感器专属事件
            0x00,             // 事件数据 1：offset 0x00 = CorrectableEcc
            0x00, 0x00,       // 事件数据 2、3
        ],
        // 条目 2：系统事件，1 号温度传感器，阈值事件，
        //          offset 0x09 = UpperCriticalHigh（升穿严重上限），读数=95，阈值=90
        [
            0x02, 0x00,       // 记录编号：2
            0x02,             // 记录类型：系统事件
            0x00, 0x00, 0x00, 0x00, // 时间戳（stub，占位用的假值）
            0x20,             // 生成者
            0x00,             // 通道 / lun
            0x04,             // 事件消息的版本号（rev）
            0x01,             // 传感器类型：温度（0x01）
            0x01,             // 传感器编号：1
            0x01,             // 事件方向：断言；事件类型：阈值事件（0x01）
            0x09,             // 事件数据 1：offset 0x09 = UpperCriticalHigh
            0x5F,             // 事件数据 2：触发时的读数（原始值 95）
            0x5A,             // 事件数据 3：阈值的数值（原始值 90）
        ],
    ];

    let alerts = process_sel_log(&sel_data);
    println!("\n=== ALERTS ({}) ===", alerts.len());
    for alert in &alerts {
        println!("  🚨 {alert}");
    }
}
```

> **📖 名词解释**
> - **BMC（Baseboard Management Controller，主板管理控制器）**：服务器主板上一块独立的小电脑，操作系统关了机它也在干活。温度、风扇这些硬件状况归它盯着，SEL 就记在它那里；程序用 IPMI 向它要数据。
> - **端到端（end-to-end）、带类型的交接（typed handoff）**：端到端是说从最开始的原始字节到最后的告警决定，整条路一口气走完。带类型的交接是说，一步把东西交给下一步时，交出去的是带类型的值（比如 `ValidSelRecord`），不是一串谁都能随意解释的字节，接手的人不用再检查。
> - **`&[[u8; 16]]`、`Vec<String>`**：`[u8; 16]` 是固定 16 个字节的一组；外面再套一对方括号，是“很多组这样的字节”，前面的 `&` 表示借来只读。`Vec<String>` 是一串文字，可以一条一条往上加。
> - **`.iter().enumerate()`**：迭代器是一条传送带，每次吐出一个元素。`enumerate()` 再给每个元素配一个从 0 开始的序号，所以 `(i, raw_bytes)` 里，`i` 是第几条，`raw_bytes` 是这一条的 16 个字节。
> - **`continue`**：这一圈不往下走了，直接回到 `for` 的开头，去处理下一条。
> - **`println!` 和 `eprintln!`**：都是打印。`println!` 打印到正常的输出；`eprintln!` 打印到错误输出，也就是程序专门用来报告出错的另一条通道。
> - **`if let`**：只关心一种情况时的简化写法。盒子里的东西正好是写的那种，就取出里面的值，做花括号里的事；不是，就跳过。
> - **`0x5F` 就是 95**：同一个数的两种写法。十六进制的 `0x5F` 是十进制的 95，`0x5A` 是 90。所以注释里写“读数 = 95，阈值 = 90”，输出里却是 `0x5F`、`0x5A`。

**预期的输出：**

```text
SEL[0]: Memory sensor #3: Memory(CorrectableEcc) asserted
SEL[1]: Temperature sensor #1: UpperCriticalHigh asserted (reading: 0x5F, threshold: 0x5A)
  → raw reading: 0x5F, raw threshold: 0x5A

=== ALERTS (1) ===
  🚨 Temperature sensor #1: UpperCriticalHigh asserted (reading: 0x5F, threshold: 0x5A)
```

输出是程序打印出来的英文，意思是这样：

- `SEL[0]` 那一行：第 0 条，3 号内存传感器，发生了“可纠正的 ECC 错误”；`asserted`（断言）是说“这件事现在成立”。
- `SEL[1]` 那一行：第 1 条，1 号温度传感器，读数升穿“严重上限”，同样是断言；原始读数 `0x5F`，原始阈值 `0x5A`。下一行开头带箭头（`→`）的，是这条阈值事件的原始读数和原始阈值。
- `ALERTS (1)`：一共 1 条告警，最后一行带警报符号的就是它。

提一句：代码注释里的“条目 1”“条目 2”是从 1 数起的；输出里的 `SEL[0]`、`SEL[1]` 用的是 `enumerate()` 给的序号，从 0 数起。它们说的是同样两条记录。

条目 0（可纠正的 ECC 错误）只被记下来，不告警。条目 1（温度冲过严重上限）会触发告警。这两个决定都是靠穷尽的模式匹配保证的——编译器证明了每一种传感器类型、每一种越线情况都被处理到了。

### 从解析好的事件到 Redfish 健康状态：使用方流水线

> **📖 名词解释**
> - **使用方（consumer）**：在边界上把原始数据解析成合法类型的代码，是一方；拿到解析结果、拿去干活的代码，是另一方，叫“使用方”。这一段讲的就是使用方：它拿到解析好的 SEL 记录以后，接着做什么。
> - **流水线（pipeline）**：一串首尾相接的处理步骤。数据从第一站进去，每过一站被加工一次，最后一站出来的就是成品。
> - **交接（handoff）**：前一段程序把结果交给后一段程序的那一下。交接时交过去的是什么类型，后面就只能按什么类型用。
> - **子系统（subsystem）**：服务器里按功能分开的一块块，比如处理器、内存、电源、散热、风扇、存储、安全。后面代码里的 `SubsystemHealth` 枚举，列的就是这几块。
> - **健康汇总（health rollup）**：Redfish 对外报告健康状态的办法。把各个部件的健康状态合在一起，取其中最差的那一个，当作整体的健康状态（第 18 章细讲）。
> - **有损（lossy）**：东西交出去的时候丢了一部分信息，而且以后再也找不回来。

先打个比方。

> **💡 生活比喻**
> 学校要告诉家长，孩子这学期学得怎么样。最省事的办法是只发一张纸条：“有科目不及格吗？没有。”家长看完只知道“没事”。可哪一科学得好、哪一科是踩着及格线过的、哪一科正在下滑，纸条上一概没有。
>
> 对应到程序里：学校是处理 SEL 记录的代码，家长是 Redfish 服务器。“有科目不及格吗”就是那个有损的 `bool`；一张分科的成绩单，就是这一段要搭出来的东西：每个子系统各写一个健康状态值。

上面那个从头到尾的完整示例（walkthrough），最后交出去的是告警。可是在真实的 BMC 里，解析好的 SEL 记录还会继续往前流，汇入 Redfish 的健康汇总（见[第 18 章](ch18-redfish-server-walkthrough.md)）。而眼下这一步交接，交出去的是一个有损的 `bool`：

```rust,ignore
// ❌ 有损 —— 把每个子系统各自的细节全扔掉了
pub struct SelSummary {
    pub has_critical_events: bool,
    pub total_entries: u32,
}
```

类型系统刚刚交给我们的东西，这下全丢了：出问题的是哪个子系统，严重到什么程度，读数是不是带着有单位的数据。下面我们动手，把整条流水线搭出来。

#### 第 1 步 —— SDR 线性化：从原始字节到带单位的类型（第 6 章）

> **💡 生活比喻**
> 传感器报上来的原始读数，像一张只写着“95”的纸条：是 95 摄氏度，还是别的什么？光看数字看不出来。SDR 就像贴在这个传感器上的一张换算卡片，上面写着几个固定的数：每格算多少，起步先加多少，最后再乘 10 的几次方。照着卡片一算，“95”才变成带着单位的“95 摄氏度”。
>
> 对应到程序里：纸条上的数字是原始字节 `raw`；换算卡片是 `SdrLinearization`；卡片上那几个固定的数是 `m`、`b`、`r_exp`、`b_exp`；照着卡片计算是 `linearize()`。算完贴上单位，得到的就是 `LinearizedReading` —— 一个“多选一”的盒子，里面装的是 `Celsius` 这样带单位的新类型（newtype，第 6 章讲过）。

阈值类的 SEL 事件，在事件数据的第 2、3 两个字节里，带着传感器的原始读数。该怎样换算，写在 IPMI 的 SDR（Sensor Data Record，传感器数据记录）里：它提供线性化公式。线性化以后，原始字节就变成了带单位的类型：

> **📖 名词解释**
> - **线性化（linearization）**：照 SDR 里的公式，把传感器交来的原始读数换算成真正的物理量。SDR 是 IPMI 里给每个传感器准备的“说明书”，上面记着这个传感器量的是什么、读数要怎么换算。
> - **系数（coefficient）**：公式里事先定好的数。这里 `m` 是乘数，乘在原始读数上；`b` 是偏移量，是加上去的那个数；`r_exp` 和 `b_exp` 是指数，说明要乘 10 的几次方（10 的 -2 次方就是 0.01）。指数可能是负数，所以这两个字段用的是带负号的整数类型 `i8`。
> - **`i16`、`i8`**：可以带负号的整数类型，分别占 2 个字节和 1 个字节。
> - **`Celsius`、`Volts`、`Rpm`、`Amps`、`Watts`**：五种带单位的新类型（做法是第 6 章讲过的新类型包装），依次是摄氏度、伏特、转每分钟、安培（电流的单位）、瓦特（功率的单位）。
> - **`LinearizedReading`**：一个枚举（“多选一”的盒子），里面装的是线性化以后的读数。装的是哪一种，由传感器的类型决定：温度传感器给出的只能是 `Celsius`，编译器会盯着这一点。

```rust,ignore
/// 单个传感器的 SDR 线性化系数。
/// 完整的公式见 IPMI 规范第 36.3 节。
pub struct SdrLinearization {
    pub sensor_type: SensorType,
    pub m: i16,        // 乘数
    pub b: i16,        // 偏移量
    pub r_exp: i8,     // 结果的指数（10 的几次方）
    pub b_exp: i8,     // B 的指数
}

/// 一个线性化以后的传感器读数，带着它的单位。
/// 返回哪一种，取决于传感器的类型 —— 温度传感器
/// 必须产出 Celsius 而不是 Rpm，这一点由编译器强制。
#[derive(Debug, Clone)]
pub enum LinearizedReading {
    Temperature(Celsius),
    Voltage(Volts),
    Fan(Rpm),
    Current(Amps),
    Power(Watts),
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
pub struct Amps(pub f64);

impl SdrLinearization {
    /// 套用 IPMI 的线性化公式：
    ///   y = (M × raw + B × 10^B_exp) × 10^R_exp
    /// 按传感器的类型，返回带单位的类型。
    pub fn linearize(&self, raw: u8) -> LinearizedReading {
        let y = (self.m as f64 * raw as f64
                + self.b as f64 * 10_f64.powi(self.b_exp as i32))
                * 10_f64.powi(self.r_exp as i32);

        match self.sensor_type {
            SensorType::Temperature => LinearizedReading::Temperature(Celsius(y)),
            SensorType::Voltage     => LinearizedReading::Voltage(Volts(y)),
            SensorType::Fan         => LinearizedReading::Fan(Rpm(y as u32)),
            SensorType::Current     => LinearizedReading::Current(Amps(y)),
            SensorType::PowerSupply => LinearizedReading::Power(Watts(y)),
            // 其他传感器类型 —— 需要时再往外扩
            _ => LinearizedReading::Temperature(Celsius(y)),
        }
    }
}
```

有了它，前面 SEL 完整示例里那个原始字节 `0x5F`（十进制的 95）就变成了 `Celsius(95.0)`。编译器不许你拿它去和 `Rpm` 或 `Watts` 比较。

#### 第 2 步 —— 按子系统给健康状态分类

> **💡 生活比喻**
> 小区物业的前台接报修电话。每接一个电话，前台要做两件事：第一，记到哪个本子上 —— 水管的、电路的、电梯的、门禁的；第二，标上有多急 —— 不急、尽快、紧急。前台手边有一本《登记手册》：哪种报修记到哪个本子、标成哪一档，一条条写得清清楚楚，不许有哪种报修在手册里找不到。
>
> 对应到程序里：报修电话是带类型的 SEL 事件；一个个本子是各个子系统，也就是 `SubsystemHealth` 的各个变体；三档紧急程度是 `HealthValue`；《登记手册》是 `classify_event_health` 这个函数；“手册里一条也不能少”靠的是穷尽的 `match`。

不再把所有事情压扁成 `has_critical_events: bool` 这一个值，而是给每一条解析好的 SEL 事件分类，把它放进“对应子系统的健康状态桶”里：

> **📖 名词解释**
> - **`HealthValue`**：健康状态值，只有三档：`OK`（正常）、`Warning`（警告）、`Critical`（严重）。
> - **`Ord`**：一张能力清单（trait），意思是“任何两个值都能比出大小”。第 6 章讲过的 `PartialOrd` 只要求“能比大小”；`Ord` 更严格：谁大谁小，不许有含糊的情况。有了它，`.max()`（取两个值里较大的那个）不用自己写，拿来就能用。`Eq` 也一样，是 `PartialEq` 的严格版：两个值相不相等，必须有明确的答案。
> - **为什么 `.max()` 取到的是“最差”的一档**：用 `#[derive(...)]` 请编译器给枚举自动生成 `Ord` 时，它按变体写的先后排大小，写在后面的更大。这里 `Critical` 写在最后，所以它最大，`.max()` 取到的就是最严重的那一档。
> - **穷尽的匹配（exhaustive matching）**：用 `match` 把所有可能的情况一条不漏地列出来。少列一条，编译器就报错，不让你编译通过。
> - **越线的名字怎么读**：`ThresholdCrossing` 里，`Upper` / `Lower` 是上限、下限；`NonCritical` / `Critical` / `NonRecoverable` 是三档：不严重、严重、无法恢复；结尾的 `High` / `Low` 说的是读数往上越过了阈值，还是往下越过了阈值。比如 `UpperCriticalHigh`，就是读数往上越过了“上限严重”那道阈值。
> - **事件的名字怎么读（挑几个）**：`CorrectableEcc` 是可纠正的 ECC 错误（ECC 是内存用的纠错码，这种错内存自己能修好），`UncorrectableEcc` 是修不好的那种；`Parity` 是奇偶校验出错；`Failure` 是故障；`PredictiveFailure` 是眼看快要坏了；`InputLost` 是输入断电；`InputOutOfRange` 是输入超出了正常范围；`ThermalTrip` 是热得受不了，处理器为了保护自己停下来；`Throttled` 是降速运行；`PresenceDetected` 是检测到这个部件在场；`ConfigurationError` 是配置错了。

```rust,ignore
/// 健康状态值：取最差的那一档 —— 有了 Ord，`.max()` 现成可用。
/// （完整的定义在第 18 章；这里为了 SEL 流水线再写一遍。）
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum HealthValue { OK, Warning, Critical }

/// 一条 SEL 事件给健康状态带来的影响，按子系统分类。
#[derive(Debug, Clone)]
pub enum SubsystemHealth {
    Processor(HealthValue),
    Memory(HealthValue),
    PowerSupply(HealthValue),
    Thermal(HealthValue),
    Fan(HealthValue),
    Storage(HealthValue),
    Security(HealthValue),
}

/// 给一条带类型的 SEL 事件分类，归到各子系统的健康状态里。
/// 穷尽的匹配保证每一种传感器类型都算上一份。
fn classify_event_health(record: &SystemEventRecord) -> SubsystemHealth {
    match &record.event {
        TypedEvent::Threshold(t) => {
            // 阈值事件的严重程度，取决于越过的是哪一档阈值
            let health = match t.crossing {
                // 不严重（Non-critical）→ 警告（Warning）
                ThresholdCrossing::UpperNonCriticalLow
                | ThresholdCrossing::UpperNonCriticalHigh
                | ThresholdCrossing::LowerNonCriticalLow
                | ThresholdCrossing::LowerNonCriticalHigh => HealthValue::Warning,

                // 严重（Critical）或无法恢复（Non-recoverable）→ 严重（Critical）
                ThresholdCrossing::UpperCriticalLow
                | ThresholdCrossing::UpperCriticalHigh
                | ThresholdCrossing::LowerCriticalLow
                | ThresholdCrossing::LowerCriticalHigh
                | ThresholdCrossing::UpperNonRecoverableLow
                | ThresholdCrossing::UpperNonRecoverableHigh
                | ThresholdCrossing::LowerNonRecoverableLow
                | ThresholdCrossing::LowerNonRecoverableHigh => HealthValue::Critical,
            };

            // 按传感器类型，归到对应的子系统
            match record.sensor_type {
                SensorType::Temperature => SubsystemHealth::Thermal(health),
                SensorType::Voltage     => SubsystemHealth::PowerSupply(health),
                SensorType::Current     => SubsystemHealth::PowerSupply(health),
                SensorType::Fan         => SubsystemHealth::Fan(health),
                SensorType::Processor   => SubsystemHealth::Processor(health),
                SensorType::PowerSupply => SubsystemHealth::PowerSupply(health),
                SensorType::Memory      => SubsystemHealth::Memory(health),
                _                       => SubsystemHealth::Thermal(health),
            }
        }

        TypedEvent::SensorSpecific(ss) => match ss {
            SensorSpecificEvent::Memory(m) => {
                let health = match m {
                    MemoryEvent::UncorrectableEcc
                    | MemoryEvent::Parity
                    | MemoryEvent::CriticalOvertemperature => HealthValue::Critical,

                    MemoryEvent::CorrectableEccLogLimit
                    | MemoryEvent::MemoryBoardScrubFailed
                    | MemoryEvent::Throttled => HealthValue::Warning,

                    MemoryEvent::CorrectableEcc
                    | MemoryEvent::PresenceDetected
                    | MemoryEvent::MemoryDeviceDisabled
                    | MemoryEvent::ConfigurationError
                    | MemoryEvent::Spare => HealthValue::OK,
                };
                SubsystemHealth::Memory(health)
            }

            SensorSpecificEvent::PowerSupply(p) => {
                let health = match p {
                    PowerSupplyEvent::Failure
                    | PowerSupplyEvent::InputLost => HealthValue::Critical,

                    PowerSupplyEvent::PredictiveFailure
                    | PowerSupplyEvent::InputOutOfRange
                    | PowerSupplyEvent::InputLostOrOutOfRange
                    | PowerSupplyEvent::ConfigurationError => HealthValue::Warning,

                    PowerSupplyEvent::PresenceDetected
                    | PowerSupplyEvent::InactiveStandby => HealthValue::OK,
                };
                SubsystemHealth::PowerSupply(health)
            }

            SensorSpecificEvent::Processor(p) => {
                let health = match p {
                    ProcessorEvent::Ierr
                    | ProcessorEvent::ThermalTrip
                    | ProcessorEvent::UncorrectableMachineCheck => HealthValue::Critical,

                    ProcessorEvent::Frb1BistFailure
                    | ProcessorEvent::Frb2HangInPost
                    | ProcessorEvent::Frb3ProcessorStartupFailure
                    | ProcessorEvent::ConfigurationError
                    | ProcessorEvent::Disabled => HealthValue::Warning,

                    ProcessorEvent::PresenceDetected
                    | ProcessorEvent::TerminatorPresenceDetected
                    | ProcessorEvent::Throttled => HealthValue::OK,
                };
                SubsystemHealth::Processor(health)
            }

            SensorSpecificEvent::PhysicalSecurity(_) =>
                SubsystemHealth::Security(HealthValue::Warning),

            SensorSpecificEvent::Watchdog(_) =>
                SubsystemHealth::Processor(HealthValue::Warning),

            // 温度、电压、风扇的传感器专属事件
            SensorSpecificEvent::Temperature(_) =>
                SubsystemHealth::Thermal(HealthValue::Warning),
            SensorSpecificEvent::Voltage(_) =>
                SubsystemHealth::PowerSupply(HealthValue::Warning),
            SensorSpecificEvent::Fan(_) =>
                SubsystemHealth::Fan(HealthValue::Warning),
        },

        TypedEvent::Discrete { .. } => {
            // 通用离散事件 —— 按传感器类型分类，记为 Warning
            match record.sensor_type {
                SensorType::Processor => SubsystemHealth::Processor(HealthValue::Warning),
                SensorType::Memory    => SubsystemHealth::Memory(HealthValue::Warning),
                _                     => SubsystemHealth::Thermal(HealthValue::OK),
            }
        }
    }
}
```

这里的 `match` 全都是穷尽的 —— 你往 `MemoryEvent` 里新加一个变体，编译器就会逼你决定它该算多严重。你往 `SensorSpecificEvent` 里新加一个变体，每一个使用方都必须给它分类。这就是前面解析部分搭起来的那棵“枚举树”（enum tree：`TypedEvent` 里装着 `SensorSpecificEvent`，它里面又装着 `MemoryEvent`……一层套一层，像树杈一样分下去）带来的回报。

#### 第 3 步 —— 归总成一份带类型的 SEL 摘要

把那个有损的 `bool` 换掉，改用一份结构化的摘要，把每个子系统各自的健康状态都留住：

> **💡 生活比喻**
> 还是用物业的比方。前台登记完，还要在公告栏贴一张总表：水管、电路、电梯、门禁……每一栏只写一个等级，就是这个本子里最急的那一单。每登记一单，就把总表上对应那一栏和这一单的等级比一比，留下更急的。
>
> 对应到程序里：公告栏的总表是 `TypedSelSummary`；“留下更急的”就是 `processor.max(*h)` 这样的调用。总表一开始每一栏都写着“不急”，对应代码开头把每个子系统的健康状态都设成 `HealthValue::OK`。

> **📖 名词解释**
> - **归总（aggregate）**：把很多条记录合起来，算出一份总的结果。
> - **`HashMap`**：一张查找表，给一个键，查出对应的值。代码里的 `sdr_table` 就是“传感器编号 → 这个传感器的换算卡片（`SdrLinearization`）”的查找表。
> - **`let … else`**：`let 模式 = 值 else { … };` 的意思是：值和模式对得上，就把里面的东西取出来接着用；对不上，就执行 `else` 花括号里的代码。代码里对不上时执行的是 `continue`，也就是“这一条跳过，去看下一条”。
> - **`*h`**：`h` 是借来的健康状态值，`*h` 是把它本身的值取出来。`processor.max(*h)` 的意思是：拿处理器这个子系统目前记下的健康状态，和这一条事件带来的健康状态比一比，留下较差的那个。

```rust,ignore
use std::collections::HashMap;

/// 信息丰富的 SEL 摘要 —— 各子系统的健康状态，都是从带类型的事件推出来的。
/// 交给 Redfish 服务器（第 18 章）去做健康汇总的，就是它。
#[derive(Debug, Clone)]
pub struct TypedSelSummary {
    pub total_entries: u32,
    pub processor_health: HealthValue,
    pub memory_health: HealthValue,
    pub power_health: HealthValue,
    pub thermal_health: HealthValue,
    pub fan_health: HealthValue,
    pub storage_health: HealthValue,
    pub security_health: HealthValue,
    /// 阈值事件带来的带单位的读数（线性化之后）。
    pub threshold_readings: Vec<LinearizedThresholdEvent>,
}

/// 一条阈值事件，附带线性化以后的读数。
#[derive(Debug, Clone)]
pub struct LinearizedThresholdEvent {
    pub sensor_type: SensorType,
    pub sensor_number: u8,
    pub crossing: ThresholdCrossing,
    pub trigger_reading: LinearizedReading,
    pub threshold_value: LinearizedReading,
}

/// 用解析好的 SEL 记录，拼出一份 TypedSelSummary。
/// 这就是使用方流水线：解析（上面第 0 步）→ 分类 → 归总。
pub fn summarize_sel(
    records: &[ValidSelRecord],
    sdr_table: &HashMap<u8, SdrLinearization>,
) -> TypedSelSummary {
    let mut processor = HealthValue::OK;
    let mut memory = HealthValue::OK;
    let mut power = HealthValue::OK;
    let mut thermal = HealthValue::OK;
    let mut fan = HealthValue::OK;
    let mut storage = HealthValue::OK;
    let mut security = HealthValue::OK;
    let mut threshold_readings = Vec::new();
    let mut count = 0u32;

    for record in records {
        count += 1;

        let ValidSelRecord::SystemEvent(sys) = record else {
            continue; // OEM 记录不影响健康状态
        };

        // ── 给事件分类 → 归到各子系统的健康状态 ──
        let health = classify_event_health(sys);
        match &health {
            SubsystemHealth::Processor(h) => processor = processor.max(*h),
            SubsystemHealth::Memory(h)    => memory = memory.max(*h),
            SubsystemHealth::PowerSupply(h) => power = power.max(*h),
            SubsystemHealth::Thermal(h)   => thermal = thermal.max(*h),
            SubsystemHealth::Fan(h)       => fan = fan.max(*h),
            SubsystemHealth::Storage(h)   => storage = storage.max(*h),
            SubsystemHealth::Security(h)  => security = security.max(*h),
        }

        // ── 如果找得到 SDR，就把阈值读数线性化 ──
        if let TypedEvent::Threshold(t) = &sys.event {
            if let Some(sdr) = sdr_table.get(&sys.sensor_number) {
                threshold_readings.push(LinearizedThresholdEvent {
                    sensor_type: sys.sensor_type,
                    sensor_number: sys.sensor_number,
                    crossing: t.crossing,
                    trigger_reading: sdr.linearize(t.trigger_reading),
                    threshold_value: sdr.linearize(t.threshold_value),
                });
            }
        }
    }

    TypedSelSummary {
        total_entries: count,
        processor_health: processor,
        memory_health: memory,
        power_health: power,
        thermal_health: thermal,
        fan_health: fan,
        storage_health: storage,
        security_health: security,
        threshold_readings,
    }
}
```

#### 第 4 步 —— 完整的流水线：从原始字节到 Redfish 健康状态

下面是完整的使用方流水线。从 SEL 原始字节，到可以直接交给 Redfish 的健康状态值，中间每一次带类型的交接都画在图里。

这是一张流程图（flowchart），从左往右看：每个方框是一站，框里写着这一站叫什么、交出来的是什么类型；箭头是数据流动的方向，箭头上的字是这一步交出去的东西。

```mermaid
flowchart LR
    RAW["原始的 [u8; 16]<br/>SEL 条目"]
    PARSE["TryFrom：<br/>ValidSelRecord<br/>（枚举树）"]
    CLASSIFY["classify_event_health<br/>（穷尽的 match）"]
    LINEARIZE["SDR 线性化<br/>原始字节 → Celsius/Rpm/Watts"]
    SUMMARY["TypedSelSummary<br/>（各子系统的健康状态<br/>+ 带单位的读数）"]
    REDFISH["第 18 章：健康汇总<br/>→ Status.Health JSON"]

    RAW -->|"第 7 章 §解析"| PARSE
    PARSE -->|"带类型的事件"| CLASSIFY
    PARSE -->|"阈值字节"| LINEARIZE
    CLASSIFY -->|"SubsystemHealth"| SUMMARY
    LINEARIZE -->|"LinearizedReading"| SUMMARY
    SUMMARY -->|"TypedSelSummary"| REDFISH

    style RAW fill:#fff3e0,color:#000
    style PARSE fill:#e1f5fe,color:#000
    style CLASSIFY fill:#f3e5f5,color:#000
    style LINEARIZE fill:#e8f5e9,color:#000
    style SUMMARY fill:#c8e6c9,color:#000
    style REDFISH fill:#bbdefb,color:#000
```

把图翻译成大白话：

1. 原始的 SEL 字节（每条 16 个）先在边界上解析：靠 `TryFrom` 得到 `ValidSelRecord`，也就是前面解析时搭起来的那棵枚举树。
2. 解析好的事件分两路走。一路交给 `classify_event_health` 去分类，得到各子系统的健康状态 `SubsystemHealth`。
3. 另一路是阈值事件里的字节：用 SDR 做线性化，变成带单位的读数 `LinearizedReading`。
4. 两路在 `TypedSelSummary` 这里汇合：里面是各子系统的健康状态，再加上带单位的读数。
5. 最后把 `TypedSelSummary` 交给第 18 章去做健康汇总，结果写进 JSON 的 `Status.Health`。

> **📖 名词解释**
> - **`.ok()` 和 `filter_map`**：`ValidSelRecord::try_from(...)` 的结果是一个 `Result`：成功是 `Ok`（里面装着记录），失败是 `Err`（里面装着错误）。`.ok()` 把它变成 `Option`：成功就留下记录，失败就变成 `None`（什么都没有）。`filter_map` 一边筛一边收：`None` 扔掉，把 `Some` 里的记录收进一个 `Vec`。所以在这一步，解析不过关的条目直接被丢掉，进不了后面的流程。
> - **OEM 记录**：服务器厂商自己定义格式的 SEL 记录（OEM 指设备厂商），不是标准的系统事件记录。在这段代码里，它们只算进总条数，不影响任何一个子系统的健康状态。

```rust,ignore
use std::collections::HashMap;

fn full_sel_pipeline() {
    // ── 来自 BMC 的 SEL 原始数据 ──
    let raw_entries: Vec<[u8; 16]> = vec![
        // 3 号传感器：内存的可纠正 ECC 错误
        [0x01,0x00, 0x02, 0x00,0x00,0x00,0x00,
         0x20,0x00, 0x04, 0x0C, 0x03, 0x6F, 0x00, 0x00,0x00],
        // 1 号传感器：温度越过上限严重档，读数=95，阈值=90
        [0x02,0x00, 0x02, 0x00,0x00,0x00,0x00,
         0x20,0x00, 0x04, 0x01, 0x01, 0x01, 0x09, 0x5F,0x5A],
        // 5 号传感器：电源（PSU）故障
        [0x03,0x00, 0x02, 0x00,0x00,0x00,0x00,
         0x20,0x00, 0x04, 0x08, 0x05, 0x6F, 0x01, 0x00,0x00],
    ];

    // ── 第 0 步：在边界上解析（第 7 章的 TryFrom）──
    let records: Vec<ValidSelRecord> = raw_entries.iter()
        .filter_map(|raw| ValidSelRecord::try_from(RawSelRecord(*raw)).ok())
        .collect();

    // ── 第 1 到 3 步：分类 + 线性化 + 归总 ──
    let mut sdr_table = HashMap::new();
    sdr_table.insert(1u8, SdrLinearization {
        sensor_type: SensorType::Temperature,
        m: 1, b: 0, r_exp: 0, b_exp: 0,  // 这个例子里是一比一换算，数值不变
    });

    let summary = summarize_sel(&records, &sdr_table);

    // ── 结果：结构化、带类型，可以直接交给 Redfish ──
    println!("SEL Summary:");
    println!("  Total entries: {}", summary.total_entries);
    println!("  Processor:  {:?}", summary.processor_health);  // OK
    println!("  Memory:     {:?}", summary.memory_health);      // OK（可纠正的错误 → OK）
    println!("  Power:      {:?}", summary.power_health);       // Critical（电源故障）
    println!("  Thermal:    {:?}", summary.thermal_health);     // Critical（越过上限严重档）
    println!("  Fan:        {:?}", summary.fan_health);         // OK
    println!("  Security:   {:?}", summary.security_health);    // OK

    // 从阈值事件里保留下来的带单位的读数：
    for r in &summary.threshold_readings {
        println!("  Threshold: sensor {:?} #{} — {:?} crossed {:?}",
            r.sensor_type, r.sensor_number,
            r.trigger_reading, r.crossing);
        // trigger_reading 是 LinearizedReading::Temperature(Celsius(95.0))
        // —— 不是原始字节，也不是不带类型的 f64
    }

    // ── 这份摘要直接交给第 18 章的健康汇总 ──
    // compute_system_health() 现在可以用各子系统各自的值，
    // 而不是单独一个 `has_critical_events: bool`
}
```

**预期输出：**

```text
SEL Summary:
  Total entries: 3
  Processor:  OK
  Memory:     OK
  Power:      Critical
  Thermal:    Critical
  Fan:        OK
  Security:   OK
  Threshold: sensor Temperature #1 — Temperature(Celsius(95.0)) crossed UpperCriticalHigh
```

#### 使用方流水线证明了什么

| 阶段 | 用到的写法 | 强制保证了什么 |
|-------|---------|-----------------|
| 解析（Parse） | 经过校验的边界（第 7 章） | 每一个使用方打交道的都是带类型的枚举，从来不是原始字节 |
| 分类（Classify） | 穷尽的匹配 | 每一种传感器类型、每一个事件变体，都对得上一个健康状态值 —— 一个也漏不掉 |
| 线性化（Linearize） | 量纲分析（第 6 章） | 原始字节 0x5F 变成 `Celsius(95.0)`，而不是 `f64` —— 不可能和 RPM 搞混 |
| 归总（Aggregate） | 带类型的折叠 | 各子系统的健康状态用的是 `HealthValue::max()` —— `Ord` 保证结果正确 |
| 交接（Handoff） | 结构化的摘要 | 第 18 章收到的是带着 7 个子系统健康状态值的 `TypedSelSummary`，而不是一个 `bool` |

> **📖 名词解释**
> - **带类型的折叠（typed fold）**：“折叠”是一种把一串值合成一个值的做法：手里先拿着一个“目前的结果”，每来一个新值就合并一次，走完整串，就得到最终结果。代码里 `processor = processor.max(*h)` 就是在折叠。“目前的结果”和每一个新值都是 `HealthValue` 类型，所以叫“带类型的”。

再对比一下不带类型的 C 语言流水线：

| 步骤 | C | Rust |
|------|---|------|
| 解析记录类型 | `switch`，有可能“漏下去” | 对枚举做 `match` —— 穷尽的 |
| 判断严重程度 | 手写一长串 `if`，漏掉了电源（PSU） | 穷尽的 `match` —— 少写一个变体就编译报错 |
| 把读数线性化 | `double` —— 没有单位 | `Celsius` / `Rpm` / `Watts` —— 各不相同的类型 |
| 汇总健康状态 | `bool has_critical` | 7 个带类型的子系统字段 |
| 交给 Redfish | 不带类型的 `json_object_set("Health", "OK")` | `TypedSelSummary` → 带类型的健康汇总（第 18 章） |

> **📖 名词解释**
> - **漏下去（fallthrough）**：C 语言的 `switch` 里，某个情况处理完如果忘了写 `break`，程序不会停，而是接着往下执行下一个情况的代码。这叫 fallthrough，是 C 里出了名容易出错的地方。
> - **`double`**：C 语言里表示带小数点的数的类型。它只有数字，没有单位。
> - **`json_object_set("Health", "OK")`**：C 代码里往 JSON 里填一项的写法：把 `Health` 这一栏填成一个写死的文字 `"OK"`。这个 `"OK"` 是怎么来的、对不对，编译器一概不过问。这就是“不带类型”。
> - **扁平（flat）和多种形态（polymorphic）**：扁平的数据，每个字节是什么意思是固定的；多种形态的数据，后面的字节是什么意思，要先看前面的字节才能决定。

Rust 这条流水线不只是挡住了更多 bug —— 它还**产出的结果更丰富**。C 的流水线每过一个阶段就丢一点信息：多种形态的记录，被压成扁平的；带单位的数，变成不带类型的数；各子系统各自的状态，变成一个 `bool`。Rust 的流水线把这些全都留了下来。因为有了类型系统，**留住结构，比扔掉结构还容易**。

### 编译器证明了什么

这一章前面的 C 语言代码里藏着好几个 bug。下面这张表把它们一个一个对上号：每个 bug 在 C 语言里是怎么出来的，到了 Rust 这边，又是靠什么挡住的。

| C 语言里的 bug | Rust 怎样防住它 |
|----------|---------------------|
| 忘了检查记录类型 | 对 `ValidSelRecord` 做 `match`——必须把三种变体都处理到 |
| 读触发值时用错了字节的下标 | 只解析一次，存进 `ThresholdEvent.trigger_reading`——使用方再也不碰原始字节 |
| 漏写了一种传感器类型的 `case` | 对 `SensorSpecificEvent` 的 `match` 是穷尽的——少写一个变体，编译器就报错 |
| OEM 记录被悄悄丢掉 | 枚举里有这个变体——必须处理它，或者用 `_ =>` 明明白白地写上“忽略” |
| 拿温度的阈值读数（°C）去和风扇的偏移量作比较 | 经过 SDR 线性化以后，`Celsius` ≠ `Rpm`（第 6 章） |
| 新增了一种传感器类型，却忘了写报警逻辑 | `#[non_exhaustive]` 加上穷尽的 `match` → 下游的 crate 里编译报错 |
| 同一段事件数据，在两条代码路径里解析得不一样 | 只有一道 `parse_system_event()` 边界——只有一个事实来源 |

> **📖 名词解释**
> - **`case`**：C 语言里 `switch` 的一个分支，相当于 Rust 里 `match` 的一条分支。
> - **`_ =>`**：`match` 里的一条兜底分支。`_` 的意思是“剩下的值，我不管它是多少”；写在 `=>` 后面的，就是这些情况要做的事。所以“用 `_ =>` 明确忽略”是说：你亲手写下“这一种我决定不处理”，而不是把它漏掉了。
> - **穷尽的 `match`（exhaustive match）**：把每一种情况都写到的 `match`。漏掉一种，编译器就不放过你。前面比喻里那位较真的质检员，说的就是它。
> - **下游的 crate（downstream crate）**：数据往后流，接下来用到它的那些代码所在的包（crate）。
> - **事实来源（source of truth）**：一条信息“以哪里为准”。只有一处负责解析事件数据，它是什么意思就只看这一处，不会出现两处说法打架。

### 三幕式的套路

先打个比方。

> **💡 生活比喻**
> 搬家时有三种箱子。第一种，一箱同样的瓶子，一瓶挨着一瓶排好，每个位置放什么都是一样的。第二种，一个分层的收纳盒，哪一层放什么，盒子外面印得清清楚楚，层里面还分成了小格子。第三种最麻烦：盒子里套着盒子，外面那个盒子的盖上写着“里面是哪一类”，打开以后，里面那个盒子的盖上又写着下一层是什么，得一层看一个标签，才能拆到底。
>
> 三种箱子，一种比一种难清点。可是搬家公司的规矩，从头到尾只有一条：进门时验收一次，贴上“已验收”的标签。之后不管谁来搬，都不再开箱重验。
>
> 对应到程序里：三种箱子是三个案例的输入——FRU（平铺的字节）、Redfish（有结构的 JSON）、SEL（多态的字节）；盒盖上的标签，是分派时看的那个字节；进门验收一次，是在边界上校验一次；“已验收”的标签，是经过校验的类型；不再开箱重验，是下游代码不再重复检查。

回头看这一章的三个案例，注意它们连起来是一条**循序渐进的路线**（graduated arc，像一级一级上台阶）：

| 案例 | 输入长什么样 | 解析有多复杂 | 关键技巧 |
|---|---|---|---|
| **FRU**（字节） | 平铺的，布局固定 | 一个 `TryFrom`，检查各个字段 | 经过校验的边界类型 |
| **Redfish**（JSON） | 有结构的，格式（schema）事先已知 | 一个 `TryFrom`，检查字段，还要检查嵌套 | 同一个技巧，换了一种传输途径 |
| **SEL**（多态的字节） | 嵌套的可区分联合类型 | 分派链：记录类型 → 事件类型 → 传感器类型 | 枚举树 + 穷尽的 `match` |

三个案例用的是同一条原则：**在边界上校验一次，把证明带在类型里，永远不重复检查。** SEL 这个案例说明：多态数据不管复杂到什么程度，这条原则都照样管用——类型系统处理嵌套的分派，就和处理平铺的字段校验一样自然。

> **📖 名词解释**
> - **三幕式（three-beat）**：讲故事的用语。一出戏分成几幕，一幕推进一层。这一章的三个案例就像三幕：一幕比一幕难，讲的是同一个道理。
> - **循序渐进的路线（graduated arc）**：一条一路向上的线：起点低，一步一步往上走，每一步都比上一步难一点。
> - **格式（schema）**：一份“数据长什么样”的说明书：有哪些栏目，每个栏目该填什么。
> - **传输途径（transport）**：数据经由什么途径、以什么形式送到你手里。FRU 数据是从 BMC 读来的一串字节；Redfish 数据是网络上传来的 JSON。
> - **可区分的联合类型（discriminated union）**：前面讲过的联合类型（几种情况合在一起，每次只是其中一种），再加上一个“标签”：先读标签，就知道剩下的部分该按哪一种情况来读。SEL 记录里，记录类型那个字节就是标签。
> - **枚举树（enum tree）**：枚举里面套着枚举，像一棵树一层一层分叉。SEL 这里就是这样：记录类型的枚举里面，装着事件类型的枚举，再里面又装着传感器专属事件的枚举。
> - **BMC（Baseboard Management Controller，主板管理控制器）**：服务器主板上一块独立的小电脑。操作系统关了机，它也在干活；IPMI 命令多半就是发给它的。

## 把经过校验的类型组合起来

先打个比方。

> **💡 生活比喻**
> 学校组织体检。量身高、查视力、测听力，各由一位医生负责。每位医生量完，都在自己负责的那一栏签字。班主任拿到整张体检表，用不着把同学重新量一遍：每一栏都有医生签过字，整张表就可以放心用了。
>
> 对应到程序里：体检表上的每一栏，是结构体里的一个字段；签字的医生，是 `TryFrom`——每一栏各自校验过；签了字的那一栏，是 `ValidFru`、`ValidThermalResponse` 这样经过校验的类型；整张体检表，就是下面的 `ValidSystemSnapshot`；放心用它的班主任，是 `generate_health_report` 这样的函数。

经过校验的类型是可以**组合**的：一个结构体，只要它的每个字段都是经过校验的，这个结构体自己也就是经过校验的：

```rust,ignore
# #[derive(Debug)]
# pub struct ValidFru { format_version: u8 }
# #[derive(Debug)]
# pub struct ValidThermalResponse { }

/// 一份完全校验过的系统快照。
/// 每个字段都是各自校验过的；合起来的整体也是合法的。
#[derive(Debug)]
pub struct ValidSystemSnapshot {
    pub fru: ValidFru,
    pub thermal: ValidThermalResponse,
    // 每个字段都自带“我是合法的”这份保证。
    // 用不着再写一个“validate_snapshot()”函数。
}

/// ValidSystemSnapshot 是由校验过的零件组合而成的，
/// 所以任何收到它的函数，都可以信任里面的全部数据。
fn generate_health_report(snapshot: &ValidSystemSnapshot) {
    println!("FRU version: {}", snapshot.fru.format_version);
    // 用不着再校验——类型本身保证了一切
}
```

注意 `ValidSystemSnapshot` 里一个检查都没写。它只有两个字段，类型分别是 `ValidFru` 和 `ValidThermalResponse`，都是经过校验的类型。`ValidFru` 就是前面讲的那个“手环”：想拿到它，只有 `TryFrom` 这一条路。所以 `generate_health_report`（生成健康报告）一上来就直接读 `snapshot.fru.format_version`，打印 FRU 的格式版本号，不用先问一句“这份数据查过了吗”。

> **📖 名词解释**
> - **组合（compose）**：把小块拼成大块。小块各自靠得住，拼出来的大块也就靠得住。
> - **快照（snapshot）**：某一时刻拍下的一张“全景照片”。`ValidSystemSnapshot` 记的是某一时刻整个系统的状况，所以叫系统快照。
> - **`thermal`**：散热。`ValidThermalResponse` 是前面见过的、经过校验的 Redfish 散热回应。

### 最关键的一句话

> **在边界上校验。把证明带在类型里。永远不重复检查。**

这里的“证明”不是一张真的证书，它就是类型本身：手里拿着 `ValidFru`，就等于手上戴着“已经查过票”的手环。

这样一来，整整一类 bug 就没有了：“偏偏这一个函数里忘了校验”。只要一个函数收的参数是 `&ValidFru`，数据就是合法的。没有例外。

### 什么时候该用经过校验的边界类型

先打个比方。

> **💡 生活比喻**
> 想一想家里的规矩。快递员送来的包裹，拆之前你会先核对：面单对不对，数量够不够。可家人从自家柜子里拿东西，没有人每次都重新验一遍货——放进去的时候早就看过了。至于贴在冰箱上的便利贴，写清楚就行，字迹潦草一点也不要紧，漏写一行更不会出什么大事。
>
> 对应到程序里：快递包裹是从外面来的数据（硬件、网络、别的程序），要在边界上校验；自家柜子里的东西，是程序内部函数之间传来传去的值，类型已经把它们的模样限制住了；便利贴是日志消息，能记下来就好，不是安全攸关的东西。

| 数据从哪里来 | 要不要用经过校验的边界类型？ |
|------------|:------:|
| 从 BMC 读来的 IPMI FRU 数据 | ✅ 永远要用——二进制格式很复杂 |
| Redfish 的 JSON 回应 | ✅ 永远要用——必填的字段很多 |
| PCIe 配置空间 | ✅ 永远要用——寄存器的布局很严格 |
| SMBIOS 表 | ✅ 永远要用——格式分版本，还带校验和 |
| 用户提供的测试参数 | ✅ 永远要用——防止注入 |
| 程序内部的函数调用 | ❌ 通常不用——类型本身已经限制了 |
| 日志消息 | ❌ 不用——能记就记，不是安全攸关的东西 |

> **📖 名词解释**
> - **二进制格式（binary format）**：直接用一串字节排出来的数据格式，每个位置放什么都有规定，不像文字那样一眼能看懂。
> - **PCIe 配置空间（configuration space）**：每个 PCIe 设备自带的一小块标准格式的“登记栏”。电脑启动时，靠它来认识这台设备、给设备做设置。PCIe 是电脑里连接显卡、固态硬盘等设备的一种接口。
> - **寄存器（register）**：硬件上存数的小格子。说它的布局很严格，意思是第几个格子放什么，都是规定死的。
> - **SMBIOS 表**：主板固件留下的一张硬件清单表，按类型编号，每类一种，比如内存、处理器各是一类。表里的格式分版本，数据还带校验和。
> - **校验和（checksum）**：按约定好的算法，用一串字节算出来的一个“核对用”的数。收到的一方重新算一遍，对得上，就说明数据没有损坏。
> - **注入（injection）**：有人把带恶意的内容混进输入里，想让程序把它当成命令去执行。先校验、只接受规定样子的输入，就堵住了这条路。
> - **安全攸关（safety-critical）**：出了错会危及安全的地方。“能记就记”（best-effort）是说：尽量做到，没做到也不追究。

## 校验边界的流程

下面这张图叫**流程图**，画的是数据过边界的全过程。看图的方法：`flowchart LR` 表示从左往右画；方框是一样数据，菱形是一次判断；箭头是“接下来去哪儿”，箭头上的字是这一步做了什么；一个箭头后面用 `&` 连着三个方框，意思是它同时连向这三个函数。

```mermaid
flowchart LR
    RAW["原始字节 / JSON"] -->|"TryFrom / serde"| V{"合法吗？"}
    V -->|是| VT["ValidFru / ValidRedfish"]
    V -->|否| E["Err(ParseError)"]
    VT -->|"&ValidFru"| F1["fn process()（处理）"] & F2["fn report()（报告）"] & F3["fn store()（存储）"]
    style RAW fill:#fff3e0,color:#000
    style V fill:#e1f5fe,color:#000
    style VT fill:#c8e6c9,color:#000
    style E fill:#ffcdd2,color:#000
    style F1 fill:#e8f5e9,color:#000
    style F2 fill:#e8f5e9,color:#000
    style F3 fill:#e8f5e9,color:#000
```

把图翻译成大白话：

1. 最左边是还没检查过的原料：一串原始字节，或者一段 JSON。
2. 箭头上的 `TryFrom / serde` 是过边界的两种办法：这一章主要用的是 `TryFrom`；serde 是解析 JSON 的工具，关键要点第 6 条会讲到。
3. 菱形里的问题是“合法吗？”。合法，就继续往前，得到 `ValidFru` 或 `ValidRedfish` 这样经过校验的类型；不合法，就走到另一条路上，交回 `Err(ParseError)`，带着出错原因回头。
4. 手里有了经过校验的类型，后面的三个函数——处理、报告、存储——都以 `&ValidFru` 这样的形式接收它。它们只管干活，不再检查。

## 练习：给 SMBIOS 表设计经过校验的类型

SMBIOS 是主板固件留下的一张硬件清单表，里面的记录按类型编号。这次要管的是 Type 17 这一类，也就是内存设备（Memory Device）的记录。请给它设计一个 `ValidSmbiosType17` 类型：

- 原始输入是 `&[u8]`；最短 21 个字节，第 0 个字节必须是 0x11。
- 字段：`handle: u16`、`size_mb: u16`、`speed_mhz: u16`。
- 用 `TryFrom<&[u8]>` 来实现，好让所有下游函数都只接收 `&ValidSmbiosType17`。

> **📖 名词解释**
> - **SMBIOS（System Management BIOS）**：主板固件留下的一张硬件清单表，按类型编号，每类一种。表里的每一条叫一条记录，记录开头的那个字节就是它的类型号。
> - **Type 17、`0x11`**：内存设备这一类的类型号是 17。`0x11` 是 17 的十六进制写法。
> - **内存设备（Memory Device）、DIMM**：就是常说的内存条。DIMM 的全称是 Dual In-line Memory Module（双列直插式内存模块）。
> - **`&[u8]`**：一串字节的借用，只能读。`&` 表示“借来用一用”。
> - **`u16`**：占 2 个字节的非负整数，范围是 0 到 65535。
> - **`handle`、`size_mb`、`speed_mhz`**：三个字段分别是这条记录的编号（句柄）、内存条的容量（单位 MB）和速度（单位 MHz）。

先自己动手写一写，再展开看答案。

<details>
<summary>参考答案</summary>

```rust,ignore
#[derive(Debug)]
pub struct ValidSmbiosType17 {
    pub handle: u16,
    pub size_mb: u16,
    pub speed_mhz: u16,
}

impl TryFrom<&[u8]> for ValidSmbiosType17 {
    type Error = String;
    fn try_from(raw: &[u8]) -> Result<Self, Self::Error> {
        if raw.len() < 21 {
            return Err(format!("too short: {} < 21", raw.len()));
        }
        if raw[0] != 0x11 {
            return Err(format!("wrong type: 0x{:02X} != 0x11", raw[0]));
        }
        Ok(ValidSmbiosType17 {
            handle: u16::from_le_bytes([raw[1], raw[2]]),
            size_mb: u16::from_le_bytes([raw[12], raw[13]]),
            speed_mhz: u16::from_le_bytes([raw[19], raw[20]]),
        })
    }
}

// 下游函数直接接收经过校验的类型——不用再检查一遍
pub fn report_dimm(dimm: &ValidSmbiosType17) -> String {
    format!("DIMM handle 0x{:04X}: {}MB @ {}MHz",
        dimm.handle, dimm.size_mb, dimm.speed_mhz)
}
```

</details>

答案里的 `try_from` 只查两件事：长度够不够 21 个字节，第 0 个字节是不是 `0x11`。两件都过了，才造得出 `ValidSmbiosType17`。长度至少是 21，所以后面去读第 1 到第 20 个字节，都不会越界。`report_dimm`（报告一根内存条的情况）只接收 `&ValidSmbiosType17`，所以它一个检查也没写，直接把三个字段拼成一句话。

代码里有几句英文提示，意思分别是：`too short: {} < 21` 是“太短：实际长度小于 21”；`wrong type: 0x{:02X} != 0x11` 是“类型不对：读到的类型号不是 `0x11`”；最后一行是把内存条的编号、容量（MB）和速度（MHz）拼成一句话。

> **📖 名词解释**
> - **`impl TryFrom<&[u8]> for ValidSmbiosType17`**：这是在说“可以试着从一串字节转成 `ValidSmbiosType17`，而且可能转不过去”。`try_from` 是这份能力清单上规定的方法，检查都写在它里面。
> - **`type Error = String;`**：出错时交回的是一段文字，而不是专门定义的错误类型。
> - **`u16::from_le_bytes`（小端序，little-endian）**：把 2 个字节拼成一个 `u16`。小端序的规矩是：排在前的字节是低位，排在后的字节是高位。
> - **`format!`**：按给定的样子把几个值拼成一段文字。`{}` 的意思是“把值原样放在这里”；`{:02X}` 是“写成两位的十六进制，字母大写，不够两位就在前面补 0”；`{:04X}` 同理，只是要四位。

## 关键要点

1. **在边界上只解析一次** —— `TryFrom` 只对原始数据校验一次；下游的代码全都信任这个类型。
2. **消灭“霰弹枪式”校验** —— 只要一个函数的参数是 `&ValidFru`，数据就一定是合法的。没有例外。
3. **这个模式从平铺数据一直管用到多态数据** —— FRU（平铺的字节）、Redfish（有结构的 JSON）、SEL（嵌套的可区分联合类型）用的都是同一个技巧，只是复杂度一级比一级高。
4. **穷尽的 `match` 本身就是校验** —— 对 SEL 这样的多态数据，编译器对枚举做的穷尽检查，能挡住“忘了某一种传感器类型”这一类 bug，而且运行时一点开销都没有。
5. **使用方流水线保住了结构** —— 解析 → 分类 → 线性化 → 汇总，这一路走下来，每个子系统各自的健康状况和带单位的读数都原样保留；而 C 语言会有损地把它压缩成一个 `bool`。在类型系统里，保留信息比丢掉信息更容易。
6. **`serde` 天然就是一道边界** —— `#[derive(Deserialize)]` 配上 `#[serde(try_from)]`，就能在解析 JSON 的那一刻完成校验。
7. **把经过校验的类型组合起来** —— 一个 `ValidServerHealth` 可以要求由 `ValidFru` + `ValidThermal` + `ValidPower` 组成。
8. **和 `proptest` 搭配使用（第 14 章）** —— 对 `TryFrom` 这道边界做模糊测试，确保合法的输入没有一个被拒绝，不合法的输入也一个都混不进来。
9. **这些模式能拼成完整的 Redfish 工作流** —— 第 17 章在客户端这一侧用上了经过校验的边界（把 JSON 回应解析成带类型的结构体）；第 18 章则在服务端那一侧把同一个模式反过来用（builder 式的类型状态保证：序列化之前，每个必填字段都已经填好）。这里搭好的 SEL 使用方流水线，会直接接到第 18 章用 `TypedSelSummary` 做的健康状态汇总里。

> **📖 名词解释**
> - **工作流（workflow）**：一件大事从头到尾的一整套步骤。
> - **`serde`**：一个专门“打包”和“拆包”数据的 crate。拆包叫反序列化（Deserialize），打包叫序列化（serialize）。它读 JSON 的时候，会把文字变成带类型的结构体。
> - **`#[derive(Deserialize)]`**：让编译器自动给一个类型添上“能从 JSON 还原出来”的能力。
> - **`#[serde(try_from)]`**：写给 serde 的一条指示：先把 JSON 还原成一个中间类型，再交给 `TryFrom` 转成目标类型；转不过去（也就是校验不通过），这次解析就以错误告终。
> - **`proptest`**：一个做“基于属性的测试”的工具。你写出一条“不管输入是什么都应该成立的规律”，它自动生成大量输入去检验。模糊测试（fuzz）的思路也差不多：给程序喂大量乱七八糟的随机输入，看它会不会出错。
> - **客户端 / 服务端（client / server）**：服务端是提供服务的程序，待在那儿等人来问；客户端是主动去问的程序。
> - **builder（建造者）和类型状态（type-state）**：建造者是一种像填表一样的写法，必填项一项一项填进去，填齐了才造出最终的东西；类型状态是把“现在做到哪一步”写进类型里。两者合起来，效果就是上面说的：序列化之前，必填字段保证都已经填好。
> - **序列化（serialization）**：把程序里的数据打包成 JSON 这样的文字，好存起来或者传出去。
> - **健康状态汇总（health rollup）**：把所有部件的健康状况合起来，取其中最差的一个，作为整体状况。
> - **`ValidServerHealth`、`ValidPower`**：这里假设的两个新类型名，写法和 `ValidFru` 一样，意思是“经过校验的服务器健康状况”“经过校验的电源数据”。

---
