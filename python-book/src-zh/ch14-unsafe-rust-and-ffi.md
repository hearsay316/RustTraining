## 什么时候该用 unsafe，为什么要用 {#when-and-why-to-use-unsafe}

> **你将学到什么：** `unsafe` 允许你做哪些事、它为什么存在；用 PyO3 给 Python 写扩展（对 Python 开发者来说，这是最吸引人的一个功能）；Rust 自带的测试框架和 pytest 的对比；用 mockall 做 mock；还有基准测试。
>
> **难度：** 🔴 高级

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **编译器（compiler）**：把你写的代码翻译成电脑能执行的指令的程序。翻译的时候，它会顺便检查代码有没有违反安全规矩。
> - **内存（memory）**：电脑里存放程序正在用的数据的地方。程序里的每个值，运行时都放在内存里的某个位置上。
> - **`unsafe`**：Rust 里一小块“拆掉安全护栏”的地方。平时由编译器替你把关；写上 `unsafe`，把关的人就换成你自己，出了问题自己负责。
> - **FFI（Foreign Function Interface，外部函数接口）**：让用不同语言写的代码互相调用的一套规矩。这一章说的 FFI，主要是 Rust 和 C 语言之间的互相调用。
> - **PyO3**：Rust 的一个 crate（包），专门用来在 Python 和 Rust 之间搭桥。
> - **pytest**：Python 的一个测试框架（testing framework），专门用来写测试、跑测试。
> - **mockall**：Rust 的一个 crate，用来做 mock 测试（mocking）：测试的时候用一个“替身”顶替真实的对象。
> - **基准测试（benchmarking）**：给程序计时的测试，看它跑得有多快。

先打个比方。

> **💡 生活比喻**
> 把一个 Rust 程序想成一座游乐场。园里每项设施都装着安全护栏，门口还有管理员一条一条地检查：安全带系好了没有、身高够不够。这就是平时的 Rust：编译器替你把关。
>
> 可是园里还留了一道**紧急出口**（escape hatch）。正常的大门办不到的事，才走这道门：管理员不检查你，但门外没有护栏，出了事只能自己负责。
>
> 对应到程序里：管理员和护栏，是编译器替你做的安全检查；紧急出口，就是 `unsafe`；出了事自己负责，意思是这几行代码对不对，编译器不再替你检查，要由你自己保证。

Rust 里的 `unsafe` 就是这样一道**紧急出口**（escape hatch）。它是在告诉编译器：“我要做一件你没法检查的事，但我保证它是对的。” Python 里没有和它对应的东西，因为 Python 从来不让你直接访问内存（也就是自己按位置去读写内存里的数据）。

下面这张图叫**流程图**（flowchart）。方框代表一类东西，箭头代表“谁调用谁”，整个图从上往下看。

```mermaid
flowchart TB
    subgraph Safe ["安全的 Rust（99% 的代码）"]
        S1["你的应用程序逻辑"]
        S2["pub fn safe_api(&self) -> Result"]
    end
    subgraph Unsafe ["unsafe 代码块（很小，经过仔细审查）"]
        U1["解引用裸指针"]
        U2["用 FFI 调用 C/Python"]
    end
    subgraph External ["外部（C / Python / 操作系统）"]
        E1["libc / PyO3 / 系统调用"]
    end
    S1 --> S2
    S2 --> U1
    S2 --> U2
    U1 --> E1
    U2 --> E1
    style Safe fill:#d4edda,stroke:#28a745
    style Unsafe fill:#fff3cd,stroke:#ffc107
    style External fill:#f8d7da,stroke:#dc3545
```

把图翻译成大白话：

- 第一个方框是“安全的 Rust（99% 的代码）”，也就是你平时写的那部分代码。里面有两样：你的应用程序逻辑，和一个对外公开的安全函数 `pub fn safe_api(&self) -> Result`。这个函数签名是在说：谁都可以调用它，它返回一个 `Result`（“成功或失败”的盒子）。
- 第二个方框是 `unsafe` 代码块。它很小，而且是被人仔细检查过的。里面只做两件事：解引用裸指针，用 FFI 调用 C 或 Python。
- 第三个方框是外部世界：C、Python 和操作系统（OS）。图里列了三样：`libc`、PyO3 和系统调用。
- 箭头是“谁调用谁”：应用程序逻辑调用安全函数；安全函数再去做那两件 `unsafe` 的事；这两件事最后都落到外部世界上。

> **📖 名词解释**
> - **API**：一个库（或一个程序）交给别人使用的那组“入口”，比如可以调用的函数。用它的人只管照着说明调用，不用管里面是怎么实现的。
> - **裸指针（raw pointer）**：一个直接记着“数据放在内存的哪个位置”的值。它不像普通的引用（`&`）那样自带安全保证，用它之前要自己确认位置是对的。
> - **解引用（dereference）**：按指针记的位置，把那里的数据取出来用。
> - **系统调用（system call）**：程序开口请操作系统帮忙做一件事，比如读写文件。
> - **操作系统（OS）**：管着整台电脑的大管家。
> - **libc**：C 语言的标准函数库，里面是 C 程序常用的一批现成函数。

> **这套写法**：安全的 API 包着一小块 `unsafe`。调用的人永远看不到 `unsafe`。Python 的 `ctypes` 没有这样一条边界——每一次 FFI 调用，其实都是 unsafe 的，只是没有标出来。
>
> 📌 **另请参阅**：[第 13 章 — 并发](ch13-concurrency.md) 讲的是 `Send`/`Sync` 这两个 trait。它们是 `unsafe` 的自动 trait（auto-trait），编译器靠它们来检查线程安全。

> **💡 生活比喻**
> 有的药粉很苦，还刺激喉咙，直接吃很难受。药厂把它装进胶囊壳里：病人只看到一粒光滑的胶囊，吞下去就行，从头到尾碰不到药粉。药粉本身没有变，只是被壳包住了。
>
> 对应到程序里：药粉是那一小块 `unsafe`；胶囊壳是安全的 API；吞胶囊的病人，是调用这些 API 的人。调用的人只跟安全的外壳打交道，看不到里面的 `unsafe`。Python 的 `ctypes` 没有这层壳，等于把药粉直接递到你手上：每一次调用都得自己当心。

> **📖 名词解释**
> - **`ctypes`**：Python 自带的一个模块，用它可以直接调用 C 语言写的函数。
> - **trait（能力清单）**：规定“会做哪些事”的一张清单。一个类型把清单上的事都做到了，就叫“实现了这个 trait”。
> - **自动 trait（auto-trait）**：不用自己动手写“实现”的 trait。只要类型里的各个部分都符合要求，编译器就自动认定它实现了这个 trait。
> - **`Send` / `Sync`**：两个和线程有关的 trait。`Send` 的意思是“可以安全地交给别的线程”；`Sync` 的意思是“可以安全地让几个线程同时共用”。
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。
> - **线程安全（thread safety）**：几个线程同时用同一份数据时，也不会出乱子。

### unsafe 允许你做什么

`unsafe` 到底“解锁”了什么？答案是一共五件事，全是安全的 Rust 不让做的。下面的代码先列出这五件事，再用一个例子演示其中的一件：调用 C 函数。

```rust
// unsafe 让你能做五件事，这些都是安全的 Rust 不允许的：
// 1. 解引用裸指针
// 2. 调用 unsafe 的函数/方法
// 3. 访问可变的 static 变量
// 4. 实现 unsafe trait
// 5. 访问 union 的字段

// 例子：调用一个 C 函数
extern "C" {
    fn abs(input: i32) -> i32;
}

fn main() {
    // SAFETY（安全性说明）: abs() 是 C 标准库里行为有明确定义的函数。
    let result = unsafe { abs(-42) };  // 安全的 Rust 没法检查 C 代码
    println!("{result}");               // 42
}
```

这五件事分别是什么意思？

- **解引用裸指针**：按裸指针记的位置去取数据。裸指针不保证那个位置上真有有效的数据，所以只能放在 `unsafe` 里做，由你负责确认。
- **调用 unsafe 的函数或方法**：有些函数前面也标着 `unsafe`，意思是“调用我之前，有几件事你得自己保证”。
- **访问可变的 static 变量**：`static` 变量在程序运行的整个期间都存在，程序的很多地方都能看到它。如果它还是可变的（能被修改），别的地方可能正在同时改它，所以读写它要放进 `unsafe`。
- **实现 unsafe trait**：有的 trait 自己就标着 `unsafe`，意思是“照着这张清单来实现的人，得自己守住几条规矩”。实现这样的 trait，要写在 `unsafe` 里。
- **访问 union 的字段**：`union`（联合体）是一种特殊的类型，它的几个字段共用同一块内存，同一时刻只有一个字段是有效的。读它的字段时，编译器不知道现在哪一个有效，所以要 `unsafe`。

再看例子。`extern "C" { ... }` 是在向 Rust 说明：“`abs` 这个函数不是用 Rust 写的，它按 C 语言的规矩来，定义在别的地方（这里就是 C 的标准库）。” `abs` 用来求一个整数的绝对值。调用它的那一行写成了 `unsafe { abs(-42) }`：这是 C 语言的代码，安全的 Rust 没法检查它，所以必须放进 `unsafe` 块里。程序运行后打印出 `42`。

还有一个小细节：进入 `unsafe` 之前，代码先用一行以 `SAFETY:` 开头的注释，说明“为什么这里不会出事”。这是 Rust 里常见的写法，后面练习的参考答案里还会见到它。

### 什么时候该用 unsafe

那么，什么时候才该走这道“紧急出口”？下面的注释给了答案，还专门说了 Python 开发者会在哪里遇到 `unsafe`。

```rust
// 1. FFI —— 调用 C 语言的库（最常见的理由）
// 2. 对性能要求极高的内层循环（很少见）
// 3. 借用检查器表达不了的数据结构（很少见）

// 作为 Python 开发者，你主要会在这些地方遇到 unsafe：
// - PyO3 的内部实现（Python 和 Rust 之间的桥）
// - C 语言库的绑定
// - 底层的系统调用

// 经验法则：如果你写的是应用程序代码（而不是库代码），
// 那你几乎从来都不需要 unsafe。如果你觉得自己需要，先去 Rust 社区问一问——
// 通常都有安全的替代办法。
```

几个词解释一下：

- **借用检查器（borrow checker）**：编译器里专门检查借用规矩的那部分。“借用检查器表达不了的数据结构”，是指在它的规矩之下写不出来的数据结构。比如后面的练习里，要把一段数据切成互不重叠的两半、同时交出去修改，这种写法它就表达不了。
- **绑定（binding）**：为了在 Rust 里能用某个 C 语言库而专门写的一层代码，它替你去调用 C 函数。
- **应用程序代码和库代码**：应用程序代码是你写的那个程序本身；库代码是写给别的程序使用的工具包。

***

## PyO3：用 Rust 给 Python 写扩展 {#pyo3-rust-extensions-for-python}

先打个比方。

> **💡 生活比喻**
> 一个只会说中文的人和一个只会说英语的人要谈生意，中间得站一位翻译：两边各说各的话，由翻译负责传达，还要把各自的说法转换成对方听得懂的意思。
>
> 对应到程序里：说中文的和说英语的，是 Python 和 Rust；翻译，就是 PyO3。Python 那边的对象（数字、列表……）和 Rust 这边的类型，进出这座桥时都由它负责转换。

PyO3 是 Python 和 Rust 之间的桥。它让你用 Rust 写函数和类，并且能从 Python 里调用它们——拿来替换 Python 里跑得慢的**热点**（hotspot）最合适不过了。热点，就是程序里花费时间最多的那一小段代码。

> **📖 名词解释**
> - **扩展（extension）**：用别的语言（这里是 Rust）写好、编译成的一个模块。Python 可以像用自带模块一样，用 `import` 把它拿进来用。
> - **maturin**：一个构建工具，专门用来编译“用 Rust 写的 Python 扩展”。

### 用 Rust 创建一个 Python 扩展

第一步是准备工具和项目。

```bash
# Setup
pip install maturin    # Build tool for Rust Python extensions
maturin init           # Creates project structure

# Project structure:
# my_extension/
# ├── Cargo.toml
# ├── pyproject.toml
# └── src/
#     └── lib.rs
```

`pip install maturin`：安装 maturin，它是给“Rust 写的 Python 扩展”用的构建工具。`maturin init`：初始化项目，生成项目的目录结构。`my_extension/` 文件夹里有 `Cargo.toml` 和 `pyproject.toml`（Python 那边的项目配置文件），还有一个 `src/` 文件夹，里面放着 `lib.rs`。

```toml
# Cargo.toml
[package]
name = "my_extension"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"]    # Shared library for Python

[dependencies]
pyo3 = { version = "0.22", features = ["extension-module"] }
```

这是 `Cargo.toml` 的内容。和 PyO3 有关的是两处：`crate-type = ["cdylib"]`，意思是把这个 crate 编译成共享库（shared library），也就是给 Python 用的那种库文件；`pyo3 = { version = "0.22", features = ["extension-module"] }`，意思是引入 PyO3，版本用 `0.22`，并且打开它的 `extension-module` 这项功能。

接下来是 `src/lib.rs`。代码里有很多 `#[...]` 形式的标记，它们叫**属性**（attribute），可以想成贴在函数或结构体上的标签：PyO3 靠这些标签认出“哪些东西要交给 Python”。

```rust
// src/lib.rs —— 可以从 Python 调用的 Rust 函数
use pyo3::prelude::*;

/// 一个用 Rust 写的、算得很快的斐波那契函数。
#[pyfunction]
fn fibonacci(n: u64) -> u64 {
    let (mut a, mut b) = (0u64, 1u64);
    for _ in 0..n {
        let temp = b;
        b = a.wrapping_add(b);
        a = temp;
    }
    a
}

/// 找出不超过 n 的所有质数（埃拉托斯特尼筛法）。
#[pyfunction]
fn primes_up_to(n: usize) -> Vec<usize> {
    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    if n > 0 { is_prime[1] = false; }
    for i in 2..=((n as f64).sqrt() as usize) {
        if is_prime[i] {
            for j in (i * i..=n).step_by(i) {
                is_prime[j] = false;
            }
        }
    }
    (2..=n).filter(|&i| is_prime[i]).collect()
}

/// 一个可以在 Python 里使用的 Rust 类。
#[pyclass]
struct Counter {
    value: i64,
}

#[pymethods]
impl Counter {
    #[new]
    fn new(start: i64) -> Self {
        Counter { value: start }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn get_value(&self) -> i64 {
        self.value
    }

    fn __repr__(&self) -> String {
        format!("Counter(value={})", self.value)
    }
}

/// Python 模块的定义。
#[pymodule]
fn my_extension(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(fibonacci, m)?)?;
    m.add_function(wrap_pyfunction!(primes_up_to, m)?)?;
    m.add_class::<Counter>()?;
    Ok(())
}
```

这段代码里值得注意的地方：

- `#[pyfunction]` 贴在函数上：这个函数要交给 Python 调用。例子里有 `fibonacci` 和 `primes_up_to` 两个。
- `#[pyclass]` 贴在结构体上：这个结构体在 Python 里是一个类。例子里的 `Counter` 就是。
- `#[pymethods]` 贴在一个 `impl` 块上：块里的方法，Python 都能调用。其中 `#[new]` 标记的方法在 Python 里创建对象时被调用，`__repr__` 决定打印这个对象时显示什么。
- 最后那个带 `#[pymodule]` 标签的函数，定义了 Python 里的模块。它用 `add_function` 把两个函数登记进去，用 `add_class` 把 `Counter` 类登记进去。

### 在 Python 里使用

扩展写好了，回到 Python 这边用它。

```bash
# Build and install:
maturin develop --release   # Builds and installs into current venv
```

`maturin develop --release` 负责编译扩展，并把它安装进当前的虚拟环境（venv）。虚拟环境是一个独立的 Python 环境，装在里面的东西不会影响电脑上的其他 Python 项目。`--release` 的意思是按优化过的正式版本来编译。

```python
# Python — use the Rust extension like any Python module
import my_extension

# Call Rust function
result = my_extension.fibonacci(50)
print(result)  # 12586269025 — computed in microseconds

# Use Rust class
counter = my_extension.Counter(0)
counter.increment()
counter.increment()
print(counter.get_value())  # 2
print(counter)              # Counter(value=2)

# Performance comparison:
import time

# Python version
def py_primes(n):
    sieve = [True] * (n + 1)
    for i in range(2, int(n**0.5) + 1):
        if sieve[i]:
            for j in range(i*i, n+1, i):
                sieve[j] = False
    return [i for i in range(2, n+1) if sieve[i]]

start = time.perf_counter()
py_result = py_primes(10_000_000)
py_time = time.perf_counter() - start

start = time.perf_counter()
rs_result = my_extension.primes_up_to(10_000_000)
rs_time = time.perf_counter() - start

print(f"Python: {py_time:.3f}s")    # ~3.5s
print(f"Rust:   {rs_time:.3f}s")    # ~0.05s — 70x faster!
print(f"Same results: {py_result == rs_result}")  # True
```

这段 Python 代码做了三件事：

1. 调用 Rust 函数：`my_extension.fibonacci(50)` 算出 `12586269025`，只用了几微秒。
2. 使用 Rust 类：先创建一个 `Counter`，调用两次 `increment()`，`get_value()` 得到 `2`；直接打印它，显示 `Counter(value=2)`。
3. 比较性能：先用 Python 写了一个同样是找质数的函数 `py_primes`，然后让 Python 版和 Rust 版（`my_extension.primes_up_to`）各自在 `10_000_000` 以内找一遍质数，并且计时。Python 版大约 3.5 秒，Rust 版大约 0.05 秒，快了 70 倍；最后还确认了两边算出的结果完全一样（打印出 `True`）。

### PyO3 速查表

左列是 Python 里的概念，中列是 PyO3 对应的属性（标签），右列是说明。

| Python 里的概念 | PyO3 的属性 | 说明 |
|---------------|----------------|-------|
| 函数 | `#[pyfunction]` | 提供给 Python 调用 |
| 类 | `#[pyclass]` | Python 能看见的类 |
| 方法 | `#[pymethods]` | 加在 pyclass 上的方法 |
| `__init__` | `#[new]` | 构造函数（创建对象时调用的方法） |
| `__repr__` | `fn __repr__()` | 字符串表示 |
| `__str__` | `fn __str__()` | 显示用的字符串 |
| `__len__` | `fn __len__()` | 长度 |
| `__getitem__` | `fn __getitem__()` | 按下标取元素 |
| 属性（property） | `#[getter]` / `#[setter]` | 读写对象的属性 |
| 静态方法 | `#[staticmethod]` | 不带 self |
| 类方法 | `#[classmethod]` | 带 cls 参数 |

### FFI 的安全写法

先打个比方。

> **💡 生活比喻**
> 两个国家之间有一道边境。一个人在自己国内闹事，本国的警察按本国的办法处理，没什么大问题。可他要是闹着闹着冲过了边境，跑到对方的地盘上，对方的警察完全不知道该拿他怎么办，就全乱套了。所以边境上要设一道网兜：闹事的人在过境之前先被拦下来，改按约定递一张“出错了”的字条过去。
>
> 对应到程序里：闹事的人是 Rust 的 panic；边境是 FFI 边界；“全乱套”是未定义行为；网兜是 `catch_unwind`；那张字条是返回给对方的错误码。

> **📖 名词解释**
> - **panic**：程序遇到处理不了的错误时，当场停下来报错。
> - **展开（unwind）**：panic 发生以后，程序一层一层地从正在执行的函数里退出来，这个过程叫展开。
> - **未定义行为（undefined behavior）**：程序做了语言规矩不允许的事。这时编译器不做任何保证：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **FFI 边界（boundary）**：Rust 代码和 C 或 Python 代码之间的分界线。函数调用一旦跨过这条线，就从一种语言的“地盘”进了另一种语言的“地盘”。
> - **调用约定（calling convention）**：调用函数时双方约好的一套规矩：参数怎么传递、结果怎么返回、用完以后谁来收拾。
> - **内存布局（layout）**：一个结构体的各个字段在内存里怎样排列：谁在前、谁在后、中间留多少空位。

把 Rust 交给 Python 使用时（通过 PyO3，或者直接用 C 语言的 FFI），下面这几条规矩能帮你避开最常见的 bug：

1. **绝不让 panic 越过 FFI 边界**——Rust 的 panic 一路展开，冲进 Python（或 C）那边，是**未定义行为**。对带 `#[pyfunction]` 标记的函数，PyO3 会自动处理好这件事；但直接的 `extern "C"` 函数需要你自己动手加上保护：

    ```rust
    #[no_mangle]
    pub extern "C" fn raw_ffi_function() -> i32 {
        match std::panic::catch_unwind(|| {
            // 真正要做的逻辑
            42
        }) {
            Ok(result) => result,
            Err(_) => -1,  // 返回一个错误码，而不是让 panic 冲进 C/Python
        }
    }
    ```

2. **`#[repr(C)]` 用于共享的结构体**——如果 Python 或 C 那边会直接读取结构体的字段，你**必须**用 `#[repr(C)]`，来保证内存布局和 C 兼容。如果你传过去的是不透明指针（opaque pointer；PyO3 对 `#[pyclass]` 就是这么做的），就不需要它。

3. **`extern "C"`**——直接的 FFI 函数必须带上它，这样调用约定才能和 C/Python 那边期望的一致。PyO3 的 `#[pyfunction]` 替你把这件事处理好了。

> **PyO3 的好处**：上面这些安全问题，PyO3 替你把大部分都包好了——拦截 panic、类型转换、管理 GIL。除非有特别的理由，否则优先用 PyO3，不要用直接的 FFI。

> **📖 名词解释**
> - **不透明指针（opaque pointer）**：一个只负责“指向某处”的指针。拿到它的人不知道、也不需要知道那里面具体是什么，只要原样传回去就行。
> - **`#[repr(C)]`**：写在结构体上，告诉编译器“这个结构体的字段，按 C 语言的规矩排列”。
> - **GIL（Global Interpreter Lock，全局解释器锁）**：Python 里的一把全局锁，同一时刻只让一个线程执行 Python 代码。Rust 和 Python 打交道时，有些操作得先拿到这把锁才能做。

第 1 条里的代码是这样起作用的：`#[no_mangle]` 让编译器不要改动函数的名字，这样 C 和 Python 才能按名字找到它。`catch_unwind` 像一道网兜：真正要做的逻辑被放进一个闭包，交给它看管。逻辑正常做完，它返回 `Ok(result)`，函数就把结果原样返回；要是里面 panic 了，它把这次 panic 接住，返回 `Err`，函数于是返回错误码 `-1`，而不是让 panic 冲进 C/Python 那边。

第 2 条的道理是：只有当对方要自己动手读字段时，排法一致才有意义。如果对方只拿到一个不透明指针、并不去看里面的内容（PyO3 对 `#[pyclass]` 的类就是这样），那字段怎么排都和它无关，也就用不着 `#[repr(C)]`。

***


<!-- ch14a: Testing -->
## 单元测试和 pytest 的对比 {#unit-tests-vs-pytest}

从这里开始讲测试。先认识两个词：**单元测试**（unit test）是检查程序里一小块（比如一个函数）做得对不对的小检查；**测试框架**（testing framework）是帮你写测试、跑测试、报告哪些通过哪些没通过的工具。

### 用 pytest 做 Python 测试

先看 Python 这边。

```python
# test_calculator.py
import pytest
from calculator import add, divide

def test_add():
    assert add(2, 3) == 5

def test_add_negative():
    assert add(-1, 1) == 0

def test_divide():
    assert divide(10, 2) == 5.0

def test_divide_by_zero():
    with pytest.raises(ZeroDivisionError):
        divide(1, 0)

# Parameterized tests
@pytest.mark.parametrize("a,b,expected", [
    (1, 2, 3),
    (0, 0, 0),
    (-1, -1, -2),
    (100, 200, 300),
])
def test_add_parametrized(a, b, expected):
    assert add(a, b) == expected

# Fixtures
@pytest.fixture
def sample_data():
    return [1, 2, 3, 4, 5]

def test_sum(sample_data):
    assert sum(sample_data) == 15
```

这个文件叫 `test_calculator.py`。它从 `calculator` 模块里拿来两个要测试的函数：`add` 和 `divide`。它演示了 pytest 的四种用法：

- **普通测试**：一个以 `test_` 开头的函数就是一个测试。里面用 `assert`（断言）写下“应该成立”的条件，比如 `add(2, 3) == 5`。条件不成立，测试就失败。
- **检查“应该报错”**：`test_divide_by_zero` 用 `pytest.raises(ZeroDivisionError)` 框住 `divide(1, 0)`，意思是“除以零应该抛出 `ZeroDivisionError` 这个错误，不然测试不通过”。
- **参数化测试（parameterized test）**：`@pytest.mark.parametrize(...)` 下面列了四组数据，pytest 会把每一组依次填进 `test_add_parametrized(a, b, expected)`，同一份测试跑四遍。
- **fixture（夹具）**：用 `@pytest.fixture` 标记一个准备数据的函数 `sample_data`，它交出一份列表 `[1, 2, 3, 4, 5]`。测试函数只要把 `sample_data` 写成参数，pytest 就会自动把数据送进来。`test_sum` 检查这份列表的总和是 `15`。

```bash
# Running tests
pytest                      # Run all tests
pytest test_calculator.py   # Run one file
pytest -k "test_add"        # Run matching tests
pytest -v                   # Verbose output
pytest --tb=short           # Short tracebacks
```

五条命令依次是：跑全部测试；只跑 `test_calculator.py` 这一个文件；用 `-k "test_add"` 只跑名字里带有 `test_add` 的测试；用 `-v` 输出更详细的信息；用 `--tb=short` 让出错时的调用记录（traceback）变短。

### Rust 自带的测试功能

Rust 不用另外安装测试工具，它自己就带了一套。

```rust
// src/calculator.rs —— 测试就写在同一个文件里！
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Division by zero".to_string())
    } else {
        Ok(a / b)
    }
}

// 测试放在一个标了 #[cfg(test)] 的模块里——只有运行 `cargo test` 时才会编译它
#[cfg(test)]
mod tests {
    use super::*;  // 把上层模块里的所有东西都导入进来

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_add_negative() {
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
    }

    #[test]
    fn test_divide_by_zero() {
        assert!(divide(1.0, 0.0).is_err());
    }

    // 测试“某件事会 panic”（就像 pytest.raises）
    #[test]
    #[should_panic(expected = "out of bounds")]
    fn test_out_of_bounds() {
        let v = vec![1, 2, 3];
        let _ = v[99];  // 会 panic
    }
}
```

和 pytest 相比，有几点不同：

- 测试和被测试的代码写在同一个文件里。测试放在一个标了 `#[cfg(test)]` 的模块里，只有运行 `cargo test` 时才会编译它，平时编译程序不会带上这些测试。
- 每个测试是一个标了 `#[test]` 的函数。判断用 `assert_eq!`（检查相等）和 `assert!`（检查条件为真）。名字带感叹号，说明它们是宏（macro）。
- 检查“应该 panic”用 `#[should_panic]`。括号里的 `expected = "out of bounds"` 进一步要求：panic 的信息里要包含 “out of bounds” 这几个词。它对应 pytest 的 `pytest.raises`。

```bash
# Running tests
cargo test                         # Run all tests
cargo test test_add                # Run matching tests
cargo test -- --nocapture          # Show println! output
cargo test -p my_crate             # Test one crate in workspace
cargo test -- --test-threads=1     # Sequential (for tests with side effects)
```

五条命令依次是：跑全部测试；只跑名字里带有 `test_add` 的测试；加上 `-- --nocapture`，让测试里 `println!` 打印的内容也显示出来（默认是不显示的）；用 `-p my_crate` 只测试工作区（workspace）里的某一个 crate；加上 `-- --test-threads=1`，让测试一个接一个地跑，而不是同时跑（测试有副作用、会互相影响的时候用）。

### 测试速查表

左列是 pytest 的写法，中列是 Rust 里对应的写法，右列是说明。

| pytest | Rust | 说明 |
|--------|------|-------|
| `assert x == y` | `assert_eq!(x, y)` | 检查相等 |
| `assert x != y` | `assert_ne!(x, y)` | 检查不相等 |
| `assert condition` | `assert!(condition)` | 检查一个真或假的条件 |
| `assert condition, "msg"` | `assert!(condition, "msg")` | 带一条提示信息 |
| `pytest.raises(E)` | `#[should_panic]` | 期望发生 panic |
| `@pytest.fixture` | 在测试里准备数据，或者写一个辅助函数 | 没有内置的 fixture |
| `@pytest.mark.parametrize` | `rstest` crate | 参数化测试 |
| conftest.py | `tests/common/mod.rs` | 共用的测试辅助代码 |
| `pytest.skip()` | `#[ignore]` | 跳过一个测试 |
| `tmp_path` 夹具 | `tempfile` crate | 临时目录 |

表里的 `rstest` 和 `tempfile` 都是 crate 的名字，要先把它们加进 `Cargo.toml` 才能用。

***

## 用 rstest 做参数化测试

`rstest` 是 Rust 的一个 crate，它补上了 Rust 自带测试里没有的两样东西：参数化测试和 fixture。可以把参数化测试想成同一道题换几组数字各做一遍，把 fixture 想成考试前监考老师替你准备好的草稿纸：你只管用，不用自己带。

```rust
// 在 Cargo.toml 里写：rstest = "0.23"

use rstest::rstest;

// 就像 pytest 里的 @pytest.mark.parametrize
#[rstest]
#[case(1, 2, 3)]
#[case(0, 0, 0)]
#[case(-1, -1, -2)]
#[case(100, 200, 300)]
fn test_add(#[case] a: i32, #[case] b: i32, #[case] expected: i32) {
    assert_eq!(add(a, b), expected);
}

// 就像 pytest 里的 @pytest.fixture
use rstest::fixture;

#[fixture]
fn sample_data() -> Vec<i32> {
    vec![1, 2, 3, 4, 5]
}

#[rstest]
fn test_sum(sample_data: Vec<i32>) {
    assert_eq!(sample_data.iter().sum::<i32>(), 15);
}
```

上面一半对应 `@pytest.mark.parametrize`：每写一行 `#[case(...)]`，`test_add` 就用这一组数据跑一遍，四行就是四遍。下面一半对应 `@pytest.fixture`：标了 `#[fixture]` 的 `sample_data` 函数负责准备数据，测试函数把 `sample_data` 写成参数，数据就会自动送进来。

***

## 用 mockall 做 mock 测试

测试的时候，被测试的代码常常要用到真实的东西，比如真的数据库。可它可能很慢，也可能还没准备好。这时就该“替身”上场了。

先打个比方。

> **💡 生活比喻**
> 话剧排练的时候，主角不在，由替补演员站在他的位置上对台词。导演照样能检查别人该在什么时候说什么、做什么。等正式演出，才换成主角本人。
>
> 对应到程序里：主角是真的数据库，替补演员是 mock（模拟对象）。测试的时候先跟替补约好：“有人来查 1 号用户时，你就回答 Alice。”然后看被测试的代码有没有照约定来调用它。

> **📖 名词解释**
> - **mock（模拟对象，也就是“替身”）**：测试时用来顶替真实对象的假对象。你可以事先告诉它该怎么回答，事后还能检查它是怎么被调用的。这种做法叫 mock 测试（mocking）。

先看 Python 的写法，用的是 Python 标准库里的 `unittest.mock`。

```python
# Python — mocking with unittest.mock
from unittest.mock import Mock, patch

def test_fetch_user():
    mock_db = Mock()
    mock_db.get_user.return_value = {"name": "Alice"}

    result = fetch_user_name(mock_db, 1)
    assert result == "Alice"
    mock_db.get_user.assert_called_once_with(1)
```

这段代码先造出一个假数据库 `mock_db`，告诉它：“调用 `get_user` 就返回 `{"name": "Alice"}`。” 然后把它交给 `fetch_user_name`，检查结果是 `"Alice"`；最后用 `assert_called_once_with(1)` 确认：`get_user` 正好被调用了一次，传进去的参数是 `1`。

```rust
// Rust —— 用 mockall crate 做 mock
// 在 Cargo.toml 里写：mockall = "0.13"

use mockall::{automock, predicate::*};

#[automock]                          // 自动生成 MockDatabase
trait Database {
    fn get_user(&self, id: i64) -> Option<User>;
}

fn fetch_user_name(db: &dyn Database, id: i64) -> Option<String> {
    db.get_user(id).map(|u| u.name)
}

#[test]
fn test_fetch_user() {
    let mut mock = MockDatabase::new();
    mock.expect_get_user()
        .with(eq(1))                   // 相当于 Python 的 assert_called_with(1)
        .times(1)                      // 相当于 assert_called_once
        .returning(|_| Some(User { name: "Alice".into() }));

    let result = fetch_user_name(&mock, 1);
    assert_eq!(result, Some("Alice".to_string()));
}
```

Rust 这边用 mockall。`#[automock]` 让 mockall 自动为 `Database` 这张能力清单生成一个替身类型 `MockDatabase`。`fetch_user_name` 的第一个参数写成 `&dyn Database`，意思是“任何实现了 `Database` 的类型都行”，所以真数据库和替身都能传进去。测试里的三行设置分别是：`.with(eq(1))` 约定“会用参数 `1` 来调用”；`.times(1)` 约定“正好调用一次”；`.returning(...)` 约定“调用时交出用户 Alice”。这些约定都会被核对，哪一条没做到，测试就不通过。

---

## 练习

<details>
<summary><strong>🏋️ 练习：给 unsafe 包一层安全的外壳</strong>（点击展开）</summary>

**挑战**：写一个安全的函数 `split_at_mid`。它接收一个 `&mut [i32]`，返回两个可写切片 `(&mut [i32], &mut [i32])`，是在中间位置切开的左右两段。在函数内部，用 `unsafe` 加上裸指针来实现（模拟 `split_at_mut` 的做法）。然后把它包成一个安全的 API。

> **📖 名词解释**
> - **切片（slice）**：一段连续数据的“窗口”，记着从哪里开始、有多长。`&mut [i32]` 是一段可以修改的整数切片。
> - **可写借用（`&mut`）**：向主人借来用，而且可以改里面的内容。规矩是：同一时刻只能有一个人可写借用。
> - **`split_at_mut`**：Rust 标准库里的一个现成函数，作用就是把一段切片从指定位置切成两段可写切片。

先打个比方。

> **💡 生活比喻**
> 一排 6 个储物柜，从中间分成左右两半，左边交给小明、右边交给小红，两个人可以同时往自己的柜子里放东西，互不干扰。难处在于：管理员（借用检查器）只认一条规矩“一排柜子同一时刻只能交给一个人改”。他看不出左右两半其实不重叠，所以不肯放行。
>
> 对应到程序里：一排柜子是 `&mut [i32]`；左右两半，是返回的两个可写切片；管理员不肯放行，就是只用安全的 Rust 时，你没法亲手交出这样两份可写借用。所以函数内部要用 `unsafe` 自己动手切，并且自己保证两半不重叠。

<details>
<summary>🔑 参考答案</summary>

```rust
fn split_at_mid(slice: &mut [i32]) -> (&mut [i32], &mut [i32]) {
    let mid = slice.len() / 2;
    let ptr = slice.as_mut_ptr();
    let len = slice.len();

    assert!(mid <= len); // 进入 unsafe 之前先做安全检查

    // SAFETY（安全性说明）: mid <= len（上面已经断言过），而且 ptr 来自一个有效的 &mut 切片，
    // 所以切出来的两个子切片都没有越界，而且互不重叠。
    unsafe {
        (
            std::slice::from_raw_parts_mut(ptr, mid),
            std::slice::from_raw_parts_mut(ptr.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut data = vec![1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mid(&mut data);
    left[0] = 99;
    right[0] = 88;
    println!("left: {left:?}, right: {right:?}");
    // left: [99, 2, 3], right: [88, 5, 6]
}
```

答案是这样保证安全的：

- `mid = slice.len() / 2` 算出中间位置的下标。`as_mut_ptr()` 拿到切片第一个元素在内存里的位置。
- 进 `unsafe` 之前，先用 `assert!(mid <= len)` 检查一次。接着那两行 `SAFETY:` 注释写明了为什么安全：`mid` 不超过长度（刚刚断言过），而且 `ptr` 来自一个有效的 `&mut` 切片，所以切出来的两段都没有越界，互不重叠。
- `from_raw_parts_mut(ptr, mid)` 从起点做出长度为 `mid` 的左半段；`from_raw_parts_mut(ptr.add(mid), len - mid)` 从中间位置做出剩下的右半段。
- 在 `main` 里，数据是 `1` 到 `6` 六个数。左半段的第一个数改成 `99`，右半段的第一个数改成 `88`，互不影响。运行后打印：`left: [99, 2, 3], right: [88, 5, 6]`。

**关键要点**：`unsafe` 块很小，而且前面有 `assert!` 把守。公开的 API 完全是安全的——调用的人根本看不到 `unsafe`。这就是 Rust 的写法：内部用 unsafe，对外是安全的接口。Python 的 `ctypes` 给不了你这样的保证。

</details>
</details>

***
