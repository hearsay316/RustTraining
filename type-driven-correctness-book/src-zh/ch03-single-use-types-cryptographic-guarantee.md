# 只能用一次的类型——靠所有权保证加密安全 🟡

> **你将学到什么：** Rust 的移动语义（move semantics）怎样起到一个“线性类型系统（linear type system）”的作用：重复使用 nonce、把密钥协商做两遍、不小心把熔丝重复烧写，这些错误在编译期就根本写不出来。
>
> **另请参阅：** [第 1 章](ch01-the-philosophy-why-types-beat-tests.md)（背后的思想），[第 4 章](ch04-capability-tokens-zero-cost-proof-of-aut.md)（能力令牌），[第 5 章](ch05-protocol-state-machines-type-state-for-r.md)（类型状态），[第 14 章](ch14-testing-type-level-guarantees.md)（测试“编译失败”）

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **所有权（ownership）**：在 Rust 里，每个值都有唯一的主人。主人把值交出去以后，自己就不能再用它了。
> - **移动（move）和移动语义（move semantics）**：移动，是把一个值交出去的动作。交出去以后，值归了别人，原来的主人不能再碰它。移动语义，就是 Rust 关于“值怎样交出去、交出去以后谁还能用”的一整套规矩。
> - **线性类型系统（linear type system）**：一套很严的类型规矩：每个值恰好只能用一次——不能复印，也不能用完再用。这一章要讲的，就是 Rust 的所有权系统怎样起到这个作用。
> - **编译期 / 运行时**：编译期是“做饭前看菜谱”——程序还没跑，编译器正在检查你的代码；运行时是“真正开火炒菜”——程序正在跑。
> - **nonce**：加密时和密钥搭配着用的一个数。要求每条消息都换一个新的，绝不重复。这个名字常被解释成 number used once（只用一次的数）。
> - **密钥协商（key agreement）**：两台机器各出一份材料，各自算出一模一样的秘密，而这个秘密本身从来没有在网上传过。
> - **熔丝（fuse）**：芯片里只能写一次的存储位。写上去，就改不回来了。

## 重复使用 nonce 的灾难

先打个比方。

> **💡 生活比喻**
> 一张纸条上写着不想让人看见的话。想把它藏起来，可以拿一张印满随机花纹的透明胶片往纸上一盖：字被花纹一搅，谁也认不出来。
>
> 这种办法有一条铁规矩：**同一张胶片只能盖一张纸。** 要是拿同一张胶片盖了两张纸，再把这两张“盖好的纸”叠在一起对着光看，两边的花纹一模一样，正好互相抵消，剩下的是两张原稿叠在一起的样子。两张原稿写了什么，差不多就能猜出来了。
>
> 对应到程序里：原稿是**明文**，盖好的纸是**密文**，透明胶片是加密时加上去的那串乱码。这串乱码由两样东西一起决定：**密钥**（你手上的钥匙，长期不变）和 **nonce**（每条消息都要换的新编号）。密钥不变，nonce 又重复了，两张纸就等于用了同一张胶片。

在**认证加密**（authenticated encryption，常见的有 AES-GCM 和 ChaCha20-Poly1305 两种）里，拿同一个 nonce 配同一把密钥用两次，后果是**灾难性的**——它会泄露两段明文的异或（XOR），而且往往连认证密钥本身也会泄露。这可不是纸上谈兵的担心：

- **2016 年**：TLS 里的 AES-GCM 遭到了 Forbidden Attack——nonce 重复使用，让攻击者得以还原出明文
- **2020 年**：人们发现好几个物联网（IoT）设备的固件更新系统，因为随机数生成器（RNG）质量差，在重复使用 nonce

在 C/C++ 里，nonce 只不过是一个 `uint8_t[12]`。没有什么东西拦着你把它用上两次。

```c
// C——没有什么东西拦着你重复使用 nonce
uint8_t nonce[12];
generate_nonce(nonce);
encrypt(key, nonce, msg1, out1);   // ✅ 第一次使用
encrypt(key, nonce, msg2, out2);   // 🐛 灾难性的后果：同一个 nonce
```

C 编译器不会拦这两行：第二行又拿同一个 nonce 去加密另一条消息，它一声不吭。Rust 想在编译期就拦下这种错误，靠的是“移动”。

> **📖 名词解释**
> - **认证加密（authenticated encryption）**：一种加密办法，一次做两件事：把内容变成别人看不懂的乱码（加密）；再附一个“防伪封条”，内容被人改过就能发现（认证）。AES-GCM 和 ChaCha20-Poly1305 是两种最常见的认证加密标准。
> - **明文 / 密文（plaintext / ciphertext）**：明文是没加密的原文；密文是加密之后得到的乱码。
> - **异或（XOR）**：一种按位计算的方法。两个位不一样，结果是 1；一样，结果是 0。同一个数连着异或两次，会变回原样。所以用同一段乱码加密出来的两段密文一异或，乱码就抵消了，剩下的是两段明文的异或。
> - **认证密钥（authentication key）**：认证加密里负责生成“防伪封条”的那把密钥。
> - **TLS**：让网络通信保密的一套规矩（协议）。浏览器打开 `https://` 网站时用的就是它。
> - **Forbidden Attack**：一种针对 AES-GCM 的攻击方法的名字，专钻“nonce 重复使用”的空子。
> - **物联网（IoT，Internet of Things）**：能连上网的各种小设备，比如智能摄像头、智能音箱。
> - **固件（firmware）**：设备出厂时写在里面的程序。固件更新系统，是负责给设备换上新固件的那部分程序。
> - **随机数生成器（RNG，random number generator）**：负责产生“毫无规律”的数字的部件。它质量差，生出来的数就可能重复，nonce 也跟着重复。
> - **C/C++**：另外两种编程语言。
> - **`uint8_t[12]`**：C 语言里“12 个字节排成一排”的写法。`uint8_t` 就是一个字节，能装 0 到 255 的整数。

## 移动语义：Rust 自带的“线性类型”

先打个比方。

> **💡 生活比喻**
> 游乐园的闸机口，检票员会把票撕掉。你把票递过去，这张票就归检票员了：他一撕，票就作废，你手里再也没有它，同一张票进不了第二次。想让朋友也进来？只能去售票处再买一张新的。
>
> 对应到程序里：门票是 `Nonce` 这样的值；把票递给检票员，是**移动（move）**；票被撕掉，是值被**用掉（consume）**；“不能把票复印一份带进去”，是说它没有实现 `Clone` 和 `Copy`。

Rust 的所有权系统，实际上就是一个**线性类型系统**——一个值恰好只能用一次（被移动一次），除非它实现了 `Copy`。`ring` 这个 crate 就利用了这一点：

```rust,ignore
// ring::aead::Nonce 是这样的：
// - 没有 Clone
// - 没有 Copy
// - 用的时候按值交出去，也就是被用掉
pub struct Nonce(/* 私有字段 */);

impl Nonce {
    pub fn try_assume_unique_for_key(value: &[u8]) -> Result<Self, Unspecified> {
        // ...
    }
    // 没有 Clone，也没有 Copy——只能用一次
}
```

`Nonce` 的样子只有两个要点。第一，它没有 `Clone`，也没有 `Copy`：你复印不了它。第二，用它的时候，要把它整个交出去。所以当你把一个 `Nonce` 传给 `seal_in_place()` 时，**它被移动了**：

```rust,ignore
// 伪代码，照着 ring 的 API 形状写的
fn seal_in_place(
    key: &SealingKey,
    nonce: Nonce,       // ← 被移动进来，不是借用
    data: &mut Vec<u8>,
) -> Result<(), Error> {
    // ... 原地加密 data ...
    // nonce 被用掉了——不能再用第二次
    Ok(())
}
```

注意参数写的是 `nonce: Nonce`，不是 `&Nonce`。没有 `&`，就不是借来看一眼，而是把 nonce 本身交进了函数。函数结束时它就被用掉了，没法再用第二次。

试着再用它一次：

```rust,ignore
fn bad_encrypt(key: &SealingKey, data1: &mut Vec<u8>, data2: &mut Vec<u8>) {
    // 这里的 .unwrap() 是安全的——12 个字节的数组一定是一个合法的 nonce。
    let nonce = Nonce::try_assume_unique_for_key(&[0u8; 12]).unwrap();
    seal_in_place(key, nonce, data1).unwrap();  // ✅ nonce 在这里被移走
    // seal_in_place(key, nonce, data2).unwrap();
    //                    ^^^^^ 错误：use of moved value（使用了被移走的值）❌
}
```

编译器能**证明**每个 nonce 恰好只用了一次。不需要任何测试。

> **📖 名词解释**
> - **`ring`**：Rust 里一个专门做加密的 crate（包）。上面的 `Nonce` 就出自它。
> - **`Copy` 和 `Clone`**：两张“能力清单”（trait）。实现了 `Copy` 的类型，交出去的时候编译器会自动复印一份，原件还留在你手里，所以想用几次就用几次，整数就是这样。实现了 `Clone` 的类型，可以主动喊一声 `.clone()`，复印出一份新的。`Nonce` 两样都没有：既不会自动复印，也不能主动复印，交出去一次就没了。
> - **按值（by value）**：把东西本身交给函数，而不是借给它看一眼。`nonce: Nonce` 是按值；换成 `&Nonce`，就只是借用。
> - **借用（borrow）**：向主人借来用一用，用完东西还是主人的。名字前面的 `&` 表示借用；`&mut` 表示借来还能改。
> - **`seal` / `open`**：`ring` 库给“加密”和“解密”起的名字。seal 是封起来，也就是加密；open 是拆开来，也就是解密。
> - **伪代码（pseudocode）**：不是真正能运行的完整代码，只是用来展示大致的形状。
> - **API**：一个库对外开放的用法说明——别人可以调用哪些函数、要传哪些类型。
> - **原地加密（in place）**：直接在原来的数据上改，不另外复制一份。`data: &mut Vec<u8>` 就是“借来还能改的一串字节”。
> - **`Result`、`Ok`、`Err`**：一次操作的结果。成功写成 `Ok(值)`，失败写成 `Err(原因)`。
> - **`Unspecified`**：`ring` 库的出错类型。它的意思只是“出了点问题”，故意不说具体是什么问题。
> - **`.unwrap()`**：打开 `Result` 看一眼。是 `Ok`，就取出里面的值接着用；是 `Err`，就让程序停下来报错。
> - **`&[0u8; 12]`**：12 个全是 0 的字节排成一排。前面的 `&` 表示把它借出去。

## 案例分析：`ring` 库的 `Nonce`

先打个比方。

> **💡 生活比喻**
> 银行窗口旁的取号机。每来一位客人，柜员按一下，机器就吐出一个新号。号不会和之前的重复，因为机器是一张一张往上数的。可要是有人把这台机器原样复印一台，放到隔壁窗口，两台机器各数各的，同一个号就会被叫到两遍。
>
> 对应到程序里：取号机是 `NonceSequence`；按一下、吐一个号，是 `advance()`；用吐出来的号办业务的柜员，是 `SealingKey`；“取号机不能复印”，是说 `NonceSequence` 没有实现 `Clone`。

`ring` 这个 crate 还更进一步。它有一个叫 `NonceSequence` 的 trait，专门负责**生成** nonce，而且它同样没法复制（clone）：

```rust,ignore
/// 一串互不相同的 nonce。
/// 没有 Clone——一旦和一把密钥绑定，就不能再复制一份。
pub trait NonceSequence {
    fn advance(&mut self) -> Result<Nonce, Unspecified>;
}

/// SealingKey 里包着一个 NonceSequence——每调用一次 seal() 就自动往前走一步。
pub struct SealingKey<N: NonceSequence> {
    key: UnboundKey,   // 在构造的时候就被用掉了
    nonce_seq: N,
}

impl<N: NonceSequence> SealingKey<N> {
    pub fn new(key: UnboundKey, nonce_seq: N) -> Self {
        // UnboundKey 被移走了——不能既拿它加密（sealing）又拿它解密（opening）
        SealingKey { key, nonce_seq }
    }

    pub fn seal_in_place_append_tag(
        &mut self,       // &mut——独占访问
        aad: Aad<&[u8]>,
        in_out: &mut Vec<u8>,
    ) -> Result<(), Unspecified> {
        let nonce = self.nonce_seq.advance()?; // 自动生成一个独一无二的 nonce
        // ... 用 nonce 加密 ...
        Ok(())
    }
}
# pub struct UnboundKey;
# pub struct Aad<T>(T);
# pub struct Unspecified;
```

这条所有权的链条拦住了三件事：
1. **重复使用 nonce**——`Nonce` 没有实现 `Clone`，每调用一次就被用掉
2. **复制密钥**——`UnboundKey` 被移动进了 `SealingKey`，就没法再拿它去做一个 `OpeningKey`
3. **复制序列**——`NonceSequence` 没有实现 `Clone`，所以不会有两把密钥共用同一个计数器

**这三件事都不需要运行时检查。** 编译器把三条全都拦住了。

> **📖 名词解释**
> - **`NonceSequence`（nonce 序列）**：一张能力清单（trait），上面只规定了一件事：要会 `advance()`——“往前走一步，交出一个新的 nonce”。
> - **`UnboundKey`、`SealingKey`、`OpeningKey`**：`ring` 里三种和密钥有关的类型。`UnboundKey` 是“还没绑定”的密钥：刚从原始密钥造出来，还没配上 nonce 规则。把它和一个 `NonceSequence` 放在一起，才做成 `SealingKey`，也就是用来加密的密钥。`OpeningKey` 是和它对应、用来解密的密钥。
> - **泛型写法 `SealingKey<N: NonceSequence>`**：带“空格”的代码模板。`N` 是空格；冒号后面是对填进来的类型的要求——它必须实现 `NonceSequence`。
> - **`&mut self`（独占访问，exclusive access）**：可写借用。借来不但能用，还能改；而且同一时刻只能有这一个借用，别人碰不了。
> - **`Aad`（additional authenticated data，额外认证数据）**：不加密、但要防篡改的那部分数据。比如消息的“收件人”可以不保密，但不能让人偷改，就可以放在这里。
> - **`?`（问号运算符）**：写在可能失败的调用后面。成功了，就取出结果接着往下走；失败了，就把错误原样往回传，函数到此结束。
> - **`()`**：一种“什么结果都不带”的类型。`Result<(), Unspecified>` 的意思是：成功时不返回任何东西，只告诉你“成了”。

## 案例分析：只用一次的密钥协商

先打个比方。

> **💡 生活比喻**
> 两个人想定一个只有他俩知道的暗号，可说话时旁边一直有人偷听。怎么办？调颜料。
>
> 两人当众约定一种公开的颜色，比如黄色。然后各自偷偷选一种只有自己知道的秘密颜色，调进黄色里。接着，两人把调好的颜料**公开交换**，偷听的人也拿得到。最后，各自把自己的秘密颜色加进对方调好的颜料里。两人手里的颜料变成了同一种颜色，而偷听的人手里只有两罐“黄加秘密”的混合物，很难倒推出秘密颜色是什么。
>
> “临时（ephemeral）”说的是：那两种秘密颜色只在这一轮对话里用，用完就倒掉，下一轮换新的。要是图省事，同一罐秘密颜色用上一整年，它一旦被人看见，这一年的暗号就全暴露了。
>
> 对应到程序里：秘密颜色是**临时私钥**；公开交换的颜料是各自的**公钥**；最后调出的同一种颜色，是**共享秘密**；“用完就倒掉”，是私钥被移动进函数、用完就被丢弃。

临时的 Diffie-Hellman 密钥必须**恰好只用一次**（“临时（ephemeral）”这个词就是这个意思）。`ring` 库强制了这一点：

```rust,ignore
/// 一把临时（ephemeral）私钥。没有 Clone，也没有 Copy。
/// 会被 agree_ephemeral() 用掉。
pub struct EphemeralPrivateKey { /* ... */ }

/// 算出共享秘密——会把私钥用掉。
pub fn agree_ephemeral(
    my_private_key: EphemeralPrivateKey,  // ← 被移动进来
    peer_public_key: &UnparsedPublicKey,
    error_value: Unspecified,
    kdf: impl FnOnce(&[u8]) -> Result<SharedSecret, Unspecified>,
) -> Result<SharedSecret, Unspecified> {
    // ... DH 计算 ...
    // my_private_key 被用掉了——永远不能再用了
    # kdf(&[])
}
# pub struct UnparsedPublicKey;
# pub struct SharedSecret;
# pub struct Unspecified;
```

调用完 `agree_ephemeral()` 之后，这把私钥**在内存里已经不存在了**（它被丢弃（drop）了）。换成一个 C++ 程序员，就得自己记着调用 `memset(key, 0, len)` 把密钥擦成 0，还得指望编译器不要把这一步优化掉。在 Rust 里，这把密钥就是直接没了。

> **📖 名词解释**
> - **Diffie-Hellman（DH）**：上面“调颜料”办法的数学版。两边各有一个只有自己知道的私钥，公开交换公钥，最后各自算出同一个数——共享秘密。
> - **私钥 / 公钥（private key / public key）**：成对出现的两把钥匙。私钥自己藏着，谁也不给；公钥可以公开给对方。
> - **共享秘密（shared secret）**：协商到最后，两边手里一模一样、别人不知道的那串数，拿它当加密用的密钥。
> - **`UnparsedPublicKey`**：还没解析过的公钥，刚拿到手，还没检查过格式。
> - **KDF（key derivation function，密钥派生函数）**：把协商出来的原始材料再加工一遍，变成真正能用的密钥。代码里的参数 `kdf` 就是这一步。
> - **闭包（closure）和 `FnOnce`**：闭包是一个可以存起来、以后再调用的小函数。`FnOnce` 是闭包的一张能力清单，意思是“它只能调用一次”，名字里的 Once 就是“一次”。
> - **内存（memory）**：电脑里临时存放程序数据的地方。
> - **丢弃（drop）**：一个值再没有人拿着的时候，Rust 自动把它清理掉，这叫丢弃。
> - **`memset(key, 0, len)`**：C/C++ 里的一个函数。它把从 `key` 开始的 `len` 个字节全部改成 0，相当于把写满字的白板擦干净。
> - **优化（optimise）**：编译器为了让程序跑得更快，会删掉它认为“没用”的步骤。它要是觉得“这块内存反正以后没人读”，就可能把擦白板那一步删掉。

## 硬件上的用法：只能烧写一次的熔丝

先打个比方。

> **💡 生活比喻**
> 在石碑上刻字。下刀之前必须想清楚刻什么，因为刻上去就改不了。
>
> 所以聪明的做法是分两步。先将要刻的内容填在一张申请单上，检查无误，再把单子交给刻字的师傅。师傅收下单子，随手就把它撕掉：同一张单子，绝不可能拿来刻两遍。
>
> 对应到程序里：申请单是 `FusePayload`；填单、检查的过程是 `FusePayloadBuilder`；刻字的师傅是 `FuseController`，他动手的那一步是 `program()`；“收下单子就撕掉”，是 `program()` 按值收下 `FusePayload`，把它用掉。

服务器平台上有**一次性可编程（OTP，one-time programmable）熔丝**，用来存安全密钥、主板序列号和功能开关位。烧写熔丝是不可逆的——用不同的数据写两次，主板就变成了一块“砖”。这件事和移动语义简直是绝配：

```rust,ignore
use std::io;

/// 一份要写进熔丝的数据（payload）。没有 Clone，也没有 Copy。
/// 烧写熔丝的时候被用掉。
pub struct FusePayload {
    address: u32,
    data: Vec<u8>,
    // 构造方法是私有的——只能通过带校验的 builder 来创建
}

/// 一张“凭证”：证明烧写器现在处在正确的状态。
pub struct FuseController {
    /* 硬件句柄 */
}

impl FuseController {
    /// 烧写一个熔丝——会把 payload 用掉，防止重复烧写。
    pub fn program(
        &mut self,
        payload: FusePayload,  // ← 被移动进来——不能用两次
    ) -> io::Result<()> {
        // ... 写进 OTP 硬件 ...
        // payload 被用掉了——想拿同一个 payload 再烧写一次，
        // 是编译错误
        Ok(())
    }
}

/// 带校验的 builder（建造者）——创建 FusePayload 的唯一途径。
pub struct FusePayloadBuilder {
    address: Option<u32>,
    data: Option<Vec<u8>>,
}

impl FusePayloadBuilder {
    pub fn new() -> Self {
        FusePayloadBuilder { address: None, data: None }
    }

    pub fn address(mut self, addr: u32) -> Self {
        self.address = Some(addr);
        self
    }

    pub fn data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(data);
        self
    }

    pub fn build(self) -> Result<FusePayload, &'static str> {
        let address = self.address.ok_or("address required")?;
        let data = self.data.ok_or("data required")?;
        if data.len() > 32 { return Err("fuse data too long"); }
        Ok(FusePayload { address, data })
    }
}

// 用法：
fn program_board_serial(ctrl: &mut FuseController) -> io::Result<()> {
    let payload = FusePayloadBuilder::new()
        .address(0x100)
        .data(b"SN12345678".to_vec())
        .build()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;

    ctrl.program(payload)?;      // ✅ payload 被用掉了

    // ctrl.program(payload);    // ❌ 错误：use of moved value（使用了被移走的值）
    //              ^^^^^^^ 值在移动之后又被使用了

    Ok(())
}
```

> **📖 名词解释**
> - **OTP 熔丝**：芯片里只能写一次的存储位，可以想成一排极小的保险丝：烧断了就永远断着。所以它适合存“一旦写下就不能再改”的东西。
> - **服务器平台（server platform）**：服务器用的那一整套主板和芯片。
> - **序列号（serial number）**：每块主板独一无二的编号，像人的身份证号。
> - **功能开关位（feature bits）**：几个用来记“这项功能开了没”的位。位（bit）是最小的存储单位，只能存 0 或 1。
> - **变砖（brick）**：硬件彻底坏掉，再也没法启动或使用，像一块板砖。
> - **payload（载荷）**：要真正写进硬件里的那份数据。`FusePayload` 里有两样：写到哪个地址（`address`），写什么内容（`data`）。
> - **句柄（handle）**：程序拿着的一张“凭条”，凭它才能指挥某个硬件或文件。
> - **builder（建造者）**：一种“先填表、后交表”的写法。`FusePayloadBuilder` 让你先一项一项地填：`address()` 填地址，`data()` 填数据；最后调用 `build()` 时逐项检查。没填地址，报错；没填数据，报错；数据超过 32 个字节，也报错。全都通过，才造出一个 `FusePayload`。
> - **`Option`、`Some`、`None`**：盒子里可能有，也可能没有。`Some(x)` 是有，里面装着 `x`；`None` 是没有。
> - **`ok_or`**：打开 `Option` 看一眼。有，就取出里面的值；没有，就用你给的原因返回一个 `Err`。
> - **`u32`**：32 位的非负整数。
> - **`0x100`**：十六进制写法的数，前面带 `0x`。换成平时的十进制是 256。
> - **`b"SN12345678"`**：前面带 `b` 的字符串，意思是“把这串文字当成一串字节”。`.to_vec()` 把它装进一个可以拿走的 `Vec<u8>` 里。
> - **`map_err`**：把一种错误改成另一种。这里把一句文字改成一个 `io::Error`，好让函数的返回类型对得上。

## 硬件上的用法：只用一次的校准令牌

先打个比方。

> **💡 生活比喻**
> 新买的电子秤，每次通电都要“校准”一次：放上一个标准砝码，让它记住“这么重就是一公斤”。而且每次通电只能校准一遍。
>
> 为了管住这件事，机器一通电就吐出一张**校准券**。要校准，必须把券塞进机器。券一塞进去就被吞掉，再也拿不出来，所以同一张券没法用两次。
>
> 可这个办法有个漏洞：你要是把券随手扔进垃圾桶，根本没去校准，机器也拦不住。券是没了，校准却没做。所以机器里还留了一块“已校准”的小牌子：读数之前先看一眼牌子，没校准过就报错。
>
> 对应到程序里：校准券是 `CalibrationToken`；通电时吐券，是 `power_on()`；把券塞进机器，是把令牌按值传给 `calibrate()`；小牌子是 `calibrated`，它是一个 `bool`（只有“真”和“假”两种值）；把券扔进垃圾桶，是 `drop(cal_token)`。

有些传感器需要一个校准步骤，而且每个上电周期必须**恰好做一次**。校准令牌就是用来强制这一点的：

```rust,ignore
/// 上电时发放一次。没有 Clone，也没有 Copy。
pub struct CalibrationToken {
    _private: (),
}

pub struct SensorController {
    calibrated: bool,
}

impl SensorController {
    /// 上电时调用一次——返回一个校准令牌。
    pub fn power_on() -> (Self, CalibrationToken) {
        (
            SensorController { calibrated: false },
            CalibrationToken { _private: () },
        )
    }

    /// 校准传感器——会把令牌用掉。
    pub fn calibrate(&mut self, _token: CalibrationToken) -> io::Result<()> {
        // ... 执行校准流程 ...
        self.calibrated = true;
        Ok(())
    }

    /// 读传感器——只有校准过以后才有意义。
    ///
    /// **局限：** 移动语义给出的保证是*不完整的*。调用的人可以不调用
    /// `calibrate()`，直接 `drop(cal_token)`——令牌会被销毁，但校准并没有执行。
    /// 加上 `#[must_use]` 标注（见下文）会得到一个警告，但不是硬性错误。
    ///
    /// 这里的运行时检查 `self.calibrated`，就是给这个缺口准备的**安全网**。
    /// 想要完全在编译期解决，请看第 5 章的类型状态（type-state）写法：
    /// 在那里，`send_command()` 只存在于 `IpmiSession<Active>` 上。
    pub fn read(&self) -> io::Result<f64> {
        if !self.calibrated {
            return Err(io::Error::new(io::ErrorKind::Other, "not calibrated"));
        }
        Ok(25.0) // 占位的假实现（stub）
    }
}

fn sensor_workflow() -> io::Result<()> {
    let (mut ctrl, cal_token) = SensorController::power_on();

    // cal_token 必须在某处被用掉——它不是 Copy，所以只是把它丢掉、
    // 却没有把它用掉，会产生一个警告（加了 #[must_use] 的话，就是错误）
    ctrl.calibrate(cal_token)?;

    // 现在可以读了：
    let temp = ctrl.read()?;
    println!("Temperature: {temp}°C");

    // 不能再校准一次了——令牌已经被用掉：
    // ctrl.calibrate(cal_token);  // ❌ use of moved value（使用了被移走的值）

    Ok(())
}
```

这个令牌有点特别：`CalibrationToken` 里只有一个字段 `_private`，类型是 `()`，什么数据都不装。也就是说，它一个字节的内存都不占。这种类型叫**零大小类型（zero-sized type）**。这张券的价值不在“写了什么”，而在“有没有”：编译器只关心“这张券还在不在你手里”。

> **📖 名词解释**
> - **传感器（sensor）和校准（calibration）**：传感器是主板上量温度、转速这些量的小元件（第 1 章讲过）。校准，是拿一个标准的东西比一比，把传感器的读数调准。
> - **上电周期（power cycle）**：从通电到断电的一整轮。“每个上电周期恰好一次”，就是“每开一次机，只做一次”。
> - **令牌（token）**：一张凭证。拿着它，才有资格做某件事。
> - **零大小类型（zero-sized type）**：一个字节都不占内存的类型，比如上面的 `CalibrationToken`。
> - **名字前面的下划线（`_token`、`_private`）**：表示“这个东西我收下了，但用不着读它的内容”。
> - **`bool`**：只有“真（`true`）”和“假（`false`）”两种值的类型。
> - **`#[must_use]`**：给类型贴的一张标注，意思是“这个类型的值造出来，就必须被用掉；要是没人用，编译器就发警告”。
> - **安全网（safety net）**：正办法管不到的地方，另设一道兜底的检查。这里指的是 `read()` 里那句 `if !self.calibrated`。
> - **类型状态（type-state）**：第 1 章提过的写法——把“东西现在处于哪个状态”写进类型里，不属于这个状态的操作压根不存在。第 5 章会细讲。

### 什么时候该用“只能用一次”的类型

下面这张表帮你判断：哪些东西适合做成“只能用一次”的类型。

| 场景 | 要用“只能用一次”（移动）的写法吗？ |
|----------|:------:|
| 加密用的 nonce | ✅ 永远要用——重复使用 nonce 是灾难 |
| 临时密钥（DH、ECDH） | ✅ 永远要用——重复使用会削弱前向保密 |
| OTP 熔丝烧写 | ✅ 永远要用——写两次会把硬件变砖 |
| 软件许可证的激活码 | ✅ 通常要用——防止重复激活 |
| 校准令牌 | ✅ 通常要用——保证每个会话只做一次 |
| 文件写入句柄 | ⚠️ 有时要——要看协议 |
| 数据库事务句柄 | ⚠️ 有时要——提交 / 回滚只能做一次 |
| 一般的数据缓冲区 | ❌ 这些需要反复使用——用 `&mut [u8]` |

> **📖 名词解释**
> - **ECDH（Elliptic Curve Diffie-Hellman）**：Diffie-Hellman 的一个变种，用的是另一套数学（椭圆曲线），效果一样：两边协商出一个共享秘密。
> - **前向保密（forward secrecy）**：以后就算有长期使用的密钥泄露了，以前那些通信内容也还是解不开。临时密钥每次都换新的，才做得到这一点；要是重复使用，一把泄露，就会连累用它协商过的所有通信。
> - **激活码（activation code）**：买软件时附带的码，输入它来证明“这份软件是正版”。同一个码只该激活一次。
> - **会话（session）**：一段有始有终的使用时间。在这一节里，一次会话就是一次上电周期。
> - **文件写入句柄**：句柄是程序拿着的“凭条”。文件写入句柄，就是“可以往某个文件里写数据”的凭条。
> - **数据库事务（transaction）**：数据库里“一组要么全部做成、要么全部不做”的操作。提交（commit）是“确认，就这么办”；回滚（rollback）是“不算，全部撤回”。这两个动作都只能做一次。
> - **数据缓冲区（buffer）**：一块临时存放数据的内存，常常要反复往里写、反复读。`&mut [u8]` 是“借来还能改的一串字节”。

## “只能用一次”的所有权流程

```mermaid
flowchart LR
    N["Nonce::new()"] -->|移动| E["encrypt(nonce, msg)"]
    E -->|用掉| X["❌ nonce 没了"]
    N -.->|"想再用一次"| ERR["编译错误：<br/>use of moved value"]
    style N fill:#e1f5fe,color:#000
    style E fill:#c8e6c9,color:#000
    style X fill:#ffcdd2,color:#000
    style ERR fill:#ffcdd2,color:#000
```

把图翻译成大白话：

- 最左边是 `Nonce::new()`：造出一个新的 nonce。
- 实线是正常流程：nonce 被移动（move）交给 `encrypt(nonce, msg)`；用掉（consumed）以后，它就没了。
- 虚线是“想再用一次”的尝试。它根本走不到加密那一步，直接撞上编译错误：`use of moved value`（使用了被移走的值）。

## 练习（点击展开）：只能用一次的固件签名令牌

设计一个 `SigningToken`（签名令牌），它只能用一次，用来给一份固件镜像签名：
- `SigningToken::issue(key_id: &str) -> SigningToken`（没有 Clone，也没有 Copy）
- `sign(token: SigningToken, image: &[u8]) -> SignedImage`（会把令牌用掉）
- 想签两次，应该是编译错误。

> **📖 名词解释**
> - **签名（sign）和数字签名**：作者用自己的私钥，对一份文件算出来的一串数据。别人拿作者的公钥一验证，就能确定“这份文件确实是这位作者给的，而且一个字都没被改过”。给固件签名，是为了让设备只认可信的固件。
> - **固件镜像（firmware image）**：一整份要写进设备里的固件文件。
> - **`key_id`（密钥编号）**：一把密钥的名字或编号。签名里带上它，验证的人就知道该用哪一把公钥来验。
> - **`SignedImage`（已签名的镜像）**：带着签名和密钥编号的固件镜像。
> - **`vec![0xDE, 0xAD]`**：用两个字节拼成的一个 `Vec<u8>`。`0xDE`、`0xAD` 都是十六进制写的一个字节；这里只是占个位，真实的签名要靠私钥算出来。

先自己动手写一写，再点开下面的参考答案。

<details>
<summary>参考答案</summary>

```rust,ignore
pub struct SigningToken {
    key_id: String,
    // 没有 Clone，没有 Copy
}

pub struct SignedImage {
    pub signature: Vec<u8>,
    pub key_id: String,
}

impl SigningToken {
    pub fn issue(key_id: &str) -> Self {
        SigningToken { key_id: key_id.to_string() }
    }
}

pub fn sign(token: SigningToken, _image: &[u8]) -> SignedImage {
    // 令牌通过移动被用掉——不能再用了
    SignedImage {
        signature: vec![0xDE, 0xAD],  // 占位的假实现（stub）
        key_id: token.key_id,
    }
}

// ✅ 能编译通过：
// let tok = SigningToken::issue("release-key");
// let signed = sign(tok, &firmware_bytes);
//
// ❌ 编译错误：
// let signed2 = sign(tok, &other_bytes);  // 错误：use of moved value（使用了被移走的值）
```

</details>

答案里最要紧的是 `sign` 的第一个参数：写的是 `token: SigningToken`，不是 `&SigningToken`。它按值收下令牌，令牌被移动进来，用完就没了。所以第二次调用 `sign(tok, ...)` 的时候，编译器发现 `tok` 已经被移走，直接报错。`issue()` 每调用一次，才发一张新令牌——想签第二份镜像，就得再领一张。

## 关键要点

1. **移动 = 线性使用**——一个没有 `Clone`、没有 `Copy` 的类型，恰好只能被用掉一次；这是编译器强制保证的。
2. **重复使用 nonce 是灾难**——Rust 的所有权系统从结构上杜绝了它，而不是靠程序员自觉守纪律。
3. **这个模式不限于加密**——OTP 熔丝、校准令牌、审计记录（audit entry）——凡是“最多只能发生一次”的事都适用。
4. **临时密钥顺带就换来了前向保密**——密钥协商算出的值被移动进派生出来的秘密里，然后就消失了。
5. **拿不准的时候，去掉 `Clone`**——以后随时可以再加回来；可要是从一个已经发布的 API 里把它去掉，那就是破坏性改动（breaking change）。

> **📖 名词解释**
> - **审计记录（audit entry）**：系统自动记下的流水账：“谁，在什么时候，做了什么”。它属于“最多只能发生一次”的事——同一件事不该被记两遍。
> - **破坏性改动（breaking change）**：一改，别人已经写好的代码就编译不过了。
> - **派生出来的秘密**：密钥协商得到的值，经过 KDF 加工以后得到的那个秘密（`SharedSecret`）。

---
