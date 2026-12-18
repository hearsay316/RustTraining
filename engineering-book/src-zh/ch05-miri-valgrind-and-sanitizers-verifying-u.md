# Miri、Valgrind 和 sanitizer：验证 unsafe 代码 🔴

> **你将学到什么：**
> - Miri 是一个解释 MIR 的**解释器**——它能查出什么（别名问题、未定义行为、内存泄漏），查不出什么（FFI、系统调用）
> - Valgrind 的几个工具：memcheck、Helgrind（查数据竞争）、Callgrind（性能分析）、Massif（堆内存）
> - LLVM 的 sanitizer：ASan、MSan、TSan、LSan，要配合 nightly 的 `-Zbuild-std`
> - 用 `cargo-fuzz` 找出让程序崩溃的输入，用 `loom` 做并发模型检查
> - 一棵帮你挑对验证工具的决策树
>
> **另请参阅：**[代码覆盖率](ch04-code-coverage-seeing-what-tests-miss.md)——覆盖率找出没测到的路径，Miri 验证已经测到的那些 · [`no_std` 与特性](ch09-no-std-and-feature-verification.md)——`no_std` 代码常常离不开 `unsafe`，而这些 `unsafe` 正是 Miri 能验证的 · [CI/CD 流水线](ch11-putting-it-all-together-a-production-cic.md)——流水线里的 Miri 任务

> **📖 名词解释**（看不懂没关系，后面还会细讲）
> - **解释器（interpreter）**：一种“边读边做”的程序。它不先把代码翻译成机器码，而是自己一步一步照着代码运行。
> - **MIR**：Rust 编译器在源代码和机器码之间做出的一种“半成品”，全称是 Mid-level Intermediate Representation（中层中间表示）。
> - **未定义行为（UB，undefined behavior）**：程序做了语言规矩不允许的事。这时编译器不做任何保证：可能崩溃，可能悄悄算错，也可能看起来一切正常。
> - **内存泄漏（memory leak）**：占着的内存一直没还回去。
> - **FFI**：让两种语言写的代码互相调用的一套规矩，这里是 Rust 和 C。
> - **系统调用（syscall）**：程序开口请操作系统帮忙做一件事，比如读文件。
> - **nightly**：Rust 的“每日开发版”，很多实验性的功能只在这里提供。

先打个比方。

> **💡 生活比喻**
> 游乐场的设施都有安全护栏，按规矩玩就不会出事。可有一小段设施，护栏被拆掉了（这就是 `unsafe`），牌子上写着“后果自负”。这时你会请一位安检员，把这一小段仔细查一遍。这一章讲的三类工具——Miri、Valgrind、sanitizer——就是三位各有专长的安检员。
>
> 对应到程序里：护栏是安全的 Rust 自带的保证；拆掉护栏的那一小段是 `unsafe` 代码；安检员是这一章的工具，专门检查你的 `unsafe` 代码有没有真的守住安全规矩。

安全的 Rust 代码在编译期（程序还没跑、编译器正在检查的阶段）就保证了两件事：不会乱用内存（内存安全），不会出现数据竞争。可你一旦写下 `unsafe`——不管是为了用 FFI 调用别的语言写的代码、亲手打造数据结构，还是为了提升性能——这些保证就成了**你**自己的责任。这一章讲的就是那些用来验证的工具：你的 `unsafe` 代码，到底有没有守住它声称要守的安全约定。

### Miri：一个给 unsafe Rust 用的解释器

先打个比方。

> **💡 生活比喻**
> 平时跑测试，像让司机自己开车跑一圈：没撞车就算通过，可小违章根本看不出来。Miri 像坐在副驾驶的教练：车慢慢开，你每打一次方向盘、每踩一脚油门，他都在旁边对照规则核对，有一点不对就立刻喊停。车开得慢了很多，但小违章一个也逃不掉。
>
> 对应到程序里：教练就是 Miri；“慢慢开”是它不把程序编译成机器码，而是一步一步执行你的程序；“核对每个动作”是它在每一个操作上都检查有没有未定义行为。

[Miri](https://github.com/rust-lang/miri) 是 Rust 的 MIR（Mid-level Intermediate Representation，中层中间表示）的**解释器**。它不把程序编译成机器码，而是一步一步地**执行**你的程序，并且在每一个操作上都做彻底的检查，看有没有未定义行为。

```bash
# Install Miri (nightly-only component)
rustup +nightly component add miri

# Run your test suite under Miri
cargo +nightly miri test

# Run a specific binary under Miri
cargo +nightly miri run

# Run a specific test
cargo +nightly miri test -- test_name
```

四条命令依次是：安装 Miri（它只是 nightly 版才有的组件）；在 Miri 里跑你的全部测试；在 Miri 里运行某个程序；在 Miri 里只跑某一个测试（把 `test_name` 换成测试的名字）。

**Miri 是怎么工作的：**

```text
Source → rustc → MIR → Miri interprets MIR
                        │
                        ├─ Tracks every pointer's provenance
                        ├─ Validates every memory access
                        ├─ Checks alignment at every deref
                        ├─ Detects use-after-free
                        ├─ Detects data races (with threads)
                        └─ Enforces Stacked Borrows / Tree Borrows rules
```

这张图从左往右读：源代码（Source）交给 Rust 编译器 `rustc`，变成 MIR，再由 Miri 一步一步解释执行。下面列的是 Miri 运行时一直在做的事：

- 追踪每个指针的**来历（provenance）**：它是从哪块内存、经过什么运算得来的。
- 检查每一次内存访问。
- 每次解引用，都检查对齐。
- 发现“释放后使用”（use-after-free）：内存已经还回去了，还去读它。
- 发现**数据竞争（data race）**：两个线程同时改同一个地方，谁先谁后说不准，结果就乱了。
- 执行 Stacked Borrows 或者 Tree Borrows 的规则。

> **📖 名词解释**
> - **解引用（deref）**：顺着指针或引用，去读或写它指着的那块内存。
> - **对齐（alignment）**：有些类型的值必须放在“某个数的倍数”的地址上，像车必须停进宽度固定的车位线里。
> - **Stacked Borrows / Tree Borrows**：两套更细致的“借用规矩”，用来判断引用和裸指针的用法算不算违规。Miri 默认按 Stacked Borrows 检查。

### Miri 能查出什么（查不出什么）

**Miri 能查出的问题：**（第三列问的是：不用任何工具、直接运行程序时，这种错误会不会让程序自己崩溃。）

| 问题类别 | 例子 | 运行时会崩溃吗？ |
|----------|---------|------------------------|
| 越界访问 | `ptr.add(100).read()`，读到了分配好的内存之外 | 有时会（取决于内存页的排布） |
| 释放后使用 | 通过裸指针去读一个已经被丢弃（drop）的 `Box` | 有时会（取决于分配器） |
| 重复释放 | 调用 `drop_in_place`（真正执行“丢弃”的底层函数）两次 | 通常会 |
| 没对齐的访问 | 在奇数地址上执行 `(ptr as *const u32).read()` | 在有些 CPU 架构上会 |
| 无效的值 | `transmute::<u8, bool>(2)` | 不崩溃，但结果悄悄出错 |
| 悬垂引用 | `ptr` 指的内存已经释放，还去执行 `&*ptr` | 不会（数据被悄悄弄坏） |
| 数据竞争 | 两个线程，其中一个在写，又没有任何同步 | 时有时无，很难复现 |
| 违反 Stacked Borrows | 让多个 `&mut` 引用互为别名（同时指向同一个值） | 不会（数据被悄悄弄坏） |

**Miri 查不出的问题：**

| Miri 查不出的问题 | 原因 |
|-----------------|------|
| 逻辑错误 | Miri 查的是内存安全，不是程序算得对不对 |
| 并发中的死锁 | Miri 查的是数据竞争，不查活锁 |
| 性能问题 | 解释执行比原生运行慢 10-100 倍 |
| 和操作系统、硬件的交互 | Miri 模拟不了系统调用，也模拟不了设备的输入输出（I/O） |
| 所有 FFI 调用 | 它解释不了 C 代码（只认 Rust 的 MIR） |
| 走遍所有执行路径 | 它只检查你的测试真正跑到的那几条路径 |

回到教练的比喻：他只管训练场里的事，真要开车上路（调用操作系统）或者换一辆别的厂子造的车（C 语言代码），他就管不着了。

> **📖 名词解释**
> - **原生运行（native）**：不加任何检查，直接运行编译好的机器码，也就是平时程序运行的样子。
> - **内存页（page）**：操作系统管理内存时用的一格一格的小单位。越界读到的地址，落在能访问的格子里就不崩溃，落在不许访问的格子里就崩溃，所以说“有时会”。
> - **分配器（allocator）**：程序要地方放数据时，负责“划一块地方给它”的管理员。
> - **架构（architecture）**：CPU 的“款式”。不同款式的 CPU，规矩不完全一样。
> - **`transmute`**：强行把一个值当成另一种类型来读，不做任何检查。`bool` 在内存里只能是 0 或 1，所以 2 是“无效的值”。
> - **悬垂引用（dangling reference）**：还指着某个东西的引用，可那个东西已经被扔掉了。
> - **别名（aliasing）**：同一个内存位置，同时被不止一个引用或指针指着。
> - **死锁（deadlock）**：你等我、我等你，谁也动不了。**活锁（livelock）**：大家都在动，却一直互相让路，事情谁也做不成。

**一个具体的例子：抓住那种实际上“能跑”的不健全代码：**

“不健全（unsound）”是说：代码可能做出未定义行为，哪怕它眼下看起来跑得好好的。打个比方：你在仓库里记下了一个东西的货架号（指针），后来仓库把这一片重新整理，东西可能搬了家（内存重新分配），你手里的纸条就作废了。

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn test_miri_catches_ub() {
        // 这段代码在 release（发布）构建里“能跑”，但它是未定义行为
        let mut v = vec![1, 2, 3];
        let ptr = v.as_ptr();

        // push 可能触发重新分配内存，让 ptr 失效
        v.push(4);

        // ❌ 未定义行为：重新分配之后，ptr 可能已经悬垂
        // 就算分配器碰巧没有搬动这块内存，
        // Miri 也会抓住这个错误。
        // let _val = unsafe { *ptr };
        // 报错：Miri 会报告——
        //   "pointer to alloc1234 was dereferenced after this
        //    allocation got freed"
        //   （意思是：指向编号 alloc1234 的那块内存的指针，在内存被释放之后还被读取了）
        
        // ✅ 正确做法：改完以后，重新取一个指针
        let ptr = v.as_ptr();
        let val = unsafe { *ptr };
        assert_eq!(val, 1);
    }
}
```

为什么“能跑”还是错的？`v.push(4)` 可能让 `Vec` 换一块更大的内存，旧内存被释放，`ptr` 就成了悬垂指针。读一块已经释放的内存，有时什么问题都看不出来，有时会崩溃（就是表里说的“有时会”）。不管哪一种，它都是未定义行为，Miri 一跑就报错。✅ 的做法是：改完以后，重新取一次指针。

### 在一个真实的 crate 上运行 Miri

**在一个带 `unsafe` 的 crate（包）上使用 Miri 的实际流程：**

```bash
# Step 1: Run all tests under Miri
cargo +nightly miri test 2>&1 | tee miri_output.txt

# Step 2: If Miri reports errors, isolate them
cargo +nightly miri test -- failing_test_name

# Step 3: Use Miri's backtrace for diagnosis
MIRIFLAGS="-Zmiri-backtrace=full" cargo +nightly miri test

# Step 4: Choose a borrow model
# Stacked Borrows (default, stricter):
cargo +nightly miri test

# Tree Borrows (experimental, more permissive):
MIRIFLAGS="-Zmiri-tree-borrows" cargo +nightly miri test
```

这四步是：

1. 在 Miri 里跑全部测试，同时把输出存进 `miri_output.txt` 文件（`2>&1 | tee` 的意思：连同错误信息一起显示在屏幕上，并且存进文件）。
2. Miri 报了错的话，只跑那个出错的测试，把它单独拎出来看。
3. 打开完整的**调用栈回溯**（backtrace）来帮忙诊断。它列出的是“程序沿着哪几层函数调用，走到了出错的地方”。
4. 选一套**借用模型（borrow model）**，也就是一套判断借用合不合规的规则。默认的 Stacked Borrows 更严格；实验性的 Tree Borrows 更宽松。

**几种常见场景下要用的 Miri 选项：**

```bash
# Disable isolation (allow file system access, env vars)
MIRIFLAGS="-Zmiri-disable-isolation" cargo +nightly miri test

# Memory leak detection is ON by default in Miri.
# To suppress leak errors (e.g., for intentional leaks):
# MIRIFLAGS="-Zmiri-ignore-leaks" cargo +nightly miri test

# Seed the RNG for reproducible results with randomized tests
MIRIFLAGS="-Zmiri-seed=42" cargo +nightly miri test

# Enable strict provenance checking
MIRIFLAGS="-Zmiri-strict-provenance" cargo +nightly miri test

# Multiple flags
MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-backtrace=full -Zmiri-strict-provenance" \
    cargo +nightly miri test
```

这些选项都是通过**环境变量** `MIRIFLAGS` 传给 Miri 的：

- `-Zmiri-disable-isolation`：关掉隔离（isolation）。Miri 默认把程序关在一间“隔离房”里，不让它真的读写文件、读环境变量；加上这个选项才放行。
- 内存泄漏检查在 Miri 里默认是**开着**的。要是你是故意泄漏、不想让它报错，可以加上 `-Zmiri-ignore-leaks`。
- `-Zmiri-seed=42`：给随机数发生器定一个种子，这样带随机性的测试也能每次得到同样的结果。
- `-Zmiri-strict-provenance`：打开严格的来历（provenance）检查。
- 最后一个例子把几个选项一起用，中间用空格隔开。

**在 CI 里运行 Miri：**

```yaml
# .github/workflows/miri.yml
name: Miri
on: [push, pull_request]

jobs:
  miri:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@nightly
        with:
          components: miri

      - name: Run Miri
        run: cargo miri test --workspace
        env:
          MIRIFLAGS: "-Zmiri-backtrace=full"
          # Leak checking is on by default.
          # Skip tests that use system calls Miri can't handle
          # (file I/O, networking, etc.)
```

这是一个 CI 配置文件，路径是 `.github/workflows/miri.yml`。它的意思是：每次有人推送代码（push）或者提交合并请求（pull request）时，在一台最新版 Ubuntu 系统的机器上：

- 取出代码，装好 nightly 版的 Rust，并带上 `miri` 组件；
- 运行 `cargo miri test --workspace`，也就是对整个工作区（workspace，里面放着全部 crate）跑 Miri；
- 同时把 `MIRIFLAGS` 设成 `-Zmiri-backtrace=full`，打开完整的调用栈回溯。

文件末尾的注释是提醒：泄漏检查默认开着；那些用到了 Miri 处理不了的系统调用的测试（读写文件、联网等），要跳过。

> **📖 名词解释**
> - **CI（持续集成）**：每次你提交代码，服务器就自动帮你编译、跑测试的一套流程。
> - **环境变量（environment variable）**：操作系统替程序记着的一张“便签”，上面写着一些设置，程序运行时可以去读。
> - **合并请求（pull request）**：请别人把你改好的代码合并进主仓库的请求。

> **性能提示**：Miri 比原生运行慢 10-100 倍。一套原生运行只要 5 秒的测试，在 Miri 里可能要跑 5 分钟。所以在 CI 里，只让 Miri 跑一小部分：只跑那些带 `unsafe` 代码的 crate。

### Valgrind 和它在 Rust 里的用法

先打个比方。

> **💡 生活比喻**
> Miri 那位教练只教自家驾校的车（只认 Rust 代码）。Valgrind 像一台“外接的检测仪”：不管车是哪个厂子造的（用哪种语言写的），装上就能用。它不管车是怎么造的，只盯着开起来的车：每一次刹车、每一次转向都要经过它核对，不对就当场报警。
>
> 对应到程序里：检测仪是 Valgrind；“造好的车”是已经编译好的程序（机器码）；它核对的是程序运行时的每一次内存读写。

[Valgrind](https://valgrind.org/) 是 C/C++ 世界里经典的内存检查工具。它对编译好的 Rust 程序同样管用：它在机器码这个层面上检查内存错误。

```bash
# Install Valgrind
sudo apt install valgrind  # Debian/Ubuntu
sudo dnf install valgrind  # Fedora

# Build with debug info (Valgrind needs symbols)
cargo build --tests
# or for release with debug info:
# cargo build --release
# [profile.release]
# debug = true

# Run a specific test binary under Valgrind
valgrind --tool=memcheck \
    --leak-check=full \
    --show-leak-kinds=all \
    --track-origins=yes \
    ./target/debug/deps/my_crate-abc123 --test-threads=1

# Run the main binary
valgrind --tool=memcheck \
    --leak-check=full \
    --error-exitcode=1 \
    ./target/debug/diag_tool --run-diagnostics
```

先用 `apt`（Debian/Ubuntu 上的）或 `dnf`（Fedora 上的）安装 Valgrind（`sudo` 表示以管理员身份运行）。接着带着调试信息编译（`cargo build --tests`）：Valgrind 需要**符号**，也就是“哪个地址对应哪个函数、哪一行代码”的对照表，才报得出有用的位置。注释里给了另一种做法：让发布版（release）也带上调试信息，只要在 `Cargo.toml` 里写上 `[profile.release]` 和 `debug = true`。最后两条 `valgrind` 命令，分别运行一个测试程序和主程序。跟在后面的选项里，`--leak-check=full` 是把泄漏查到底，`--show-leak-kinds=all` 是列出所有种类的泄漏，`--track-origins=yes` 是追踪没初始化的值是从哪儿来的，`--test-threads=1` 是让测试一个接一个地跑，`--error-exitcode=1` 是发现错误时让程序带着一个表示“出错”的数字结束，这样 CI 就能发现。

**memcheck 之外，Valgrind 还带着这些工具：**

| 工具 | 命令 | 能查出什么 |
|------|---------|-----------------|
| **Memcheck** | `--tool=memcheck` | 内存泄漏、释放后使用、缓冲区越界 |
| **Helgrind** | `--tool=helgrind` | 数据竞争和加锁顺序违规 |
| **DRD** | `--tool=drd` | 数据竞争（用的是另一种检测算法） |
| **Callgrind** | `--tool=callgrind` | CPU 指令的性能分析（细到每条调用路径） |
| **Massif** | `--tool=massif` | 堆内存使用量随时间的变化 |
| **Cachegrind** | `--tool=cachegrind` | 缓存未命中分析 |

> **📖 名词解释**
> - **缓冲区越界（buffer overflow）**：读写超出了分配好的那一块内存的范围。
> - **加锁顺序违规**：两个线程用相反的顺序去拿同样的几把锁（一个先拿 A 再拿 B，另一个先拿 B 再拿 A），很容易造成死锁。
> - **堆（heap）**：放数据的仓库，空间大，但要登记、找起来慢一点。
> - **性能分析（profiling）**：量一量程序把时间和 CPU 指令都花在了哪里。
> - **缓存（cache）**：CPU 手边的小抽屉，放着马上要用的数据。要用的东西不在里面，就叫“未命中（miss）”。

**用 Callgrind 做指令级别的性能分析：**

```bash
# Record instruction counts (more stable than wall-clock time)
valgrind --tool=callgrind \
    --callgrind-out-file=callgrind.out \
    ./target/release/diag_tool --run-diagnostics

# Visualize with KCachegrind
kcachegrind callgrind.out
# or the text-based alternative:
callgrind_annotate callgrind.out | head -100
```

第一条命令记录程序执行了多少条 CPU 指令，结果写进 `callgrind.out` 文件。指令数比“墙上时钟的时间”（实际过去了多少时间）更稳定，不受机器忙不忙的影响。第二条用 KCachegrind（一个图形界面的工具）把结果画出来；注释里给了替代办法：用纯文字的 `callgrind_annotate`，再用 `head -100` 只看前 100 行。

**Miri 对比 Valgrind：什么时候用哪个：**

| 方面 | Miri | Valgrind |
|--------|------|----------|
| 查不查 Rust 特有的未定义行为 | ✅ 查（Stacked/Tree Borrows） | ❌ 不懂 Rust 的规矩 |
| 查不查 C 语言的 FFI 代码 | ❌ 解释不了 C | ✅ 检查所有机器码 |
| 要不要 nightly | ✅ 要 | ❌ 不要 |
| 速度 | 慢 10-100 倍 | 慢 10-50 倍 |
| 支持的平台 | 任何平台（它解释的是 MIR） | Linux、macOS（要运行原生代码） |
| 数据竞争检测 | ✅ 有 | ✅ 有（Helgrind/DRD） |
| 泄漏检测 | ✅ 有 | ✅ 有（更彻底） |
| 误报 | 非常少见 | 偶尔会有（尤其是和分配器有关时） |

> **📖 名词解释**
> - **误报（false positive）**：工具说有问题，其实代码没问题。

**两个一起用：**

- 纯 Rust 的 `unsafe` 代码（Stacked Borrows、指针来历这些问题）交给 **Miri**。
- FFI 用得多的代码，以及整个程序的泄漏分析，交给 **Valgrind**。

### AddressSanitizer、MemorySanitizer、ThreadSanitizer：三个 sanitizer

先打个比方。

> **💡 生活比喻**
> Valgrind 是“外接的检测仪”，东西造好了再套上去测。sanitizer 更像出厂时就装进电器的漏电保护开关：生产（编译）的时候就把开关装进线路，之后电器一通电（程序一运行），开关就跟着工作，一漏电立刻跳闸报警。开关是线路自带的一部分，所以比外接的检测仪快得多。
>
> 对应到程序里：漏电保护开关是 sanitizer 在编译时加进程序的检查代码；“一通电就工作”是说这些检查在程序运行时执行；不同型号的开关盯着不同的毛病，这就是几个 sanitizer 的分工。

LLVM 的 sanitizer 是编译期做的一类**插桩**（instrumentation）处理：往你的程序里插入一些检查代码，等程序运行的时候再执行这些检查。它们比 Valgrind 快（开销是 2-5 倍，Valgrind 是 10-50 倍），而且擅长抓的 bug 类型也不一样。

> **📖 名词解释**
> - **LLVM**：Rust 编译器背后负责生成机器码的那套工具。
> - **开销（overhead）**：因为加了检查，程序多花的时间和多占的内存。
> - **栈溢出（stack overflow）**：手边的文具盒（栈）装满了还硬往里塞，比如函数一层套一层，调用得太深。
> - **读取没初始化的内存（uninitialized read）**：一块内存还没存过任何值，就去读它。

```bash
# Required: install Rust source for rebuilding std with sanitizer instrumentation
rustup component add rust-src --toolchain nightly
# AddressSanitizer (ASan) — buffer overflows, use-after-free, stack overflows
RUSTFLAGS="-Zsanitizer=address" \
    cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu

# MemorySanitizer (MSan) — uninitialized memory reads
RUSTFLAGS="-Zsanitizer=memory" \
    cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu

# ThreadSanitizer (TSan) — data races
RUSTFLAGS="-Zsanitizer=thread" \
    cargo +nightly test -Zbuild-std --target x86_64-unknown-linux-gnu

# LeakSanitizer (LSan) — memory leaks (included in ASan by default)
RUSTFLAGS="-Zsanitizer=leak" \
    cargo +nightly test --target x86_64-unknown-linux-gnu
```

先装上 Rust 的源代码（`rust-src` 组件），这是带着 sanitizer 的检查重新编译标准库时要用的。接着是四个 sanitizer，各管一类问题：ASan（AddressSanitizer）管缓冲区越界、释放后使用、栈溢出；MSan（MemorySanitizer）管读取没初始化的内存；TSan（ThreadSanitizer）管数据竞争；LSan（LeakSanitizer）管内存泄漏（它默认已经包含在 ASan 里）。注意最后一条命令没有 `-Zbuild-std`。

> **注意**：ASan、MSan 和 TSan 都必须加上 `-Zbuild-std`，带着 sanitizer 的检查代码把标准库重新编译一遍。LSan 不用。

**几个 sanitizer 的对比：**

| sanitizer | 开销 | 能抓住什么 | 要 nightly 吗？ | 要 `-Zbuild-std` 吗？ |
|-----------|----------|---------|----------|----------------|
| **ASan** | 内存 2 倍，CPU 2 倍 | 缓冲区越界、释放后使用、栈溢出 | 要 | 要 |
| **MSan** | 内存 3 倍，CPU 3 倍 | 读取没初始化的内存 | 要 | 要 |
| **TSan** | 内存 5-10 倍，CPU 5 倍 | 数据竞争 | 要 | 要 |
| **LSan** | 很小 | 内存泄漏 | 要 | 不要 |

**一个实际的例子：用 TSan 抓住数据竞争：**

先说这段代码想做什么：4 个线程（4 个工人）各自给同一个计数器加 1000 次，结果本该是 4000。可是它们谁也不排队、谁也不打招呼（没有任何同步），这就是数据竞争。

```rust
use std::sync::Arc;
use std::thread;

fn racy_counter() -> u64 {
    // ❌ 未定义行为：多个线程没有同步，就同时改同一个共享数据
    let data = Arc::new(std::cell::UnsafeCell::new(0u64));
    let mut handles = vec![];

    for _ in 0..4 {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // SAFETY（安全说明）：这里其实不健全——这是数据竞争！
                unsafe {
                    *data.get() += 1;
                }
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // 这个值本该是 4000，但因为数据竞争，它可能是任何数
    unsafe { *data.get() }
}

// Miri 和 TSan 都能抓住这个问题：
// Miri:  "Data race detected between (1) write and (2) write"
//        （意思是：检测到数据竞争，(1) 这一次写和 (2) 那一次写撞上了）
// TSan:  "WARNING: ThreadSanitizer: data race"
//        （意思是：警告：ThreadSanitizer 发现了数据竞争）
//
// 修法：改用 AtomicU64 或者 Mutex<u64>
```

为什么会出错？`+= 1` 看着是一步，其实是“读出来、加 1、写回去”三步。两个工人同时做这三步，就可能把对方刚写回去的数盖掉，所以最后的结果可能是任何数。

> **📖 名词解释**
> - **线程（thread）**：程序里一条独立干活的流水线，可以想成一个工人。`thread::spawn` 是“再叫一个工人来，让他自己去干”；`join` 是“等这个工人干完再往下走”。
> - **`Arc`**：几个人共用一件东西，上面记着“现在有几人在用”，最后一个走的人负责关灯。
> - **`UnsafeCell`**：一个“可以偷偷改”的盒子。Rust 默认“大家一起只读的时候，没人会改里面的数据”，这个盒子专门用来打破这条默认，所以用它时出了数据竞争，编译器拦不住。
> - **`AtomicU64`**：一个“原子”的 64 位计数器。“原子”是说“加 1”这样的操作一步到位，中间不会被别的线程插队。
> - **`Mutex<u64>`**：把计数器放进一间一次只能进一个人的房间，谁要改，谁先拿到钥匙。

### 相关工具：模糊测试与并发验证

除了 Miri、Valgrind 和 sanitizer（ASan、TSan 这些检查工具），这一节再介绍两个相关工具：`cargo-fuzz` 负责模糊测试，`loom` 负责并发验证。

> **💡 生活比喻**
> 模糊测试，好比请来一只猴子坐在键盘前乱敲，把敲出来的东西一股脑塞给你的程序。绝大多数输入都是乱码，程序看都不看就扔了；可只要有一份“歪打正着”的输入让它当场崩溃，你就抓到了一个 bug。“覆盖引导”是说这只猴子并不瞎敲：它一边敲一边留意程序里哪些地方还没被走到过，然后专门朝那些地方多敲几遍——好比老师发现你有一章没复习，就专出那一章的题。
>
> 对应到程序里：猴子是模糊测试工具；敲出来的东西是随机输入；“没复习的那一章”是程序里还没被测试走到的地方。

> **📖 名词解释**
> - **模糊测试（fuzzing）**：让工具自动生成大量随机输入，不停喂给程序，看它会不会 panic 或崩溃（也就是半路异常退出）。
> - **覆盖引导（coverage-guided）**：模糊测试工具会盯着“覆盖率”（测试走过了代码的多少），专挑能走到新地方的输入继续试。
> - **解析器 / 解码器（parser / decoder）**：负责“读懂”输入的代码，把一段文字或一串字节按规矩拆成程序能用的数据。它们最怕乱七八糟的输入，所以是模糊测试的重点对象。

**`cargo-fuzz`——覆盖引导的模糊测试**（能找出解析器、解码器里的崩溃）：

```bash
# Install
cargo install cargo-fuzz

# Initialize a fuzz target
cargo fuzz init
cargo fuzz add parse_gpu_csv
```

三条命令依次是：安装 `cargo-fuzz`；初始化模糊测试（`cargo fuzz init`）；添加一个叫 `parse_gpu_csv` 的模糊测试目标（`cargo fuzz add parse_gpu_csv`）。**模糊测试目标（fuzz target）**，就是你指定的那个“拿这个函数来乱试”的入口。

```rust
// fuzz/fuzz_targets/parse_gpu_csv.rs
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(s) = std::str::from_utf8(data) {
        // 模糊测试工具会生成几百万份输入，专门找 panic 和崩溃。
        let _ = diag_tool::parse_gpu_csv(s);
    }
});
```

这个文件就是模糊测试目标。`#![no_main]` 表示不写普通的 `main` 函数，程序由模糊测试工具负责启动。`fuzz_target!(|data: &[u8]| { ... })` 的意思是：“每一份随机输入（一串字节 `data`）都交给我”。里面先试着把这串字节当成 UTF-8 文字；转成功了（`Ok(s)`），就把这段文字交给 `diag_tool::parse_gpu_csv` 去解析。结果不要了（`let _ =`），只看它会不会 panic 或崩溃。

```bash
# Run the fuzzer (runs until interrupted or crash found)
cargo +nightly fuzz run parse_gpu_csv -- -max_total_time=300  # 5 minutes

# Minimize a crash
cargo +nightly fuzz tmin parse_gpu_csv artifacts/parse_gpu_csv/crash-...
```

接着运行模糊测试：`cargo +nightly fuzz run parse_gpu_csv -- -max_total_time=300`。它会一直跑到你手动打断，或者找到一次崩溃为止；`-max_total_time=300` 的意思是最多跑 300 秒，也就是 5 分钟。找到崩溃以后，用 `cargo +nightly fuzz tmin parse_gpu_csv artifacts/parse_gpu_csv/crash-...` 把那份让程序崩溃的输入“缩小”：去掉无关的部分，只留最短的一份，排查起来容易得多。

> **什么时候做模糊测试**：凡是解析“不可信”或“半可信”输入的函数，都值得做——比如传感器的输出、配置文件、网络传来的数据、JSON/CSV。Rust 里每一个主流的解析器 crate（`serde`、`regex`、`image`），都被模糊测试找出过真 bug。

**`loom`——并发模型检查器**（穷举测试原子操作的各种顺序）：

先打个比方。两个工人（线程）同时给同一个计数器加 1，谁先动手、谁后动手有好几种排法。**压力测试**是“多跑几遍，碰碰运气”；**模型检查器**像一个较真的班主任，把每一种排法都写在黑板上，按顺序各演一遍——只要有哪种排法会出错，就一定能抓到。`loom` 做的是后一种。

先在 `Cargo.toml` 里加上 loom。写在 `[dev-dependencies]` 下面，意思是“只在跑测试时才用它”：

```toml
[dev-dependencies]
loom = "0.7"
```

```rust
#[cfg(loom)]
mod tests {
    use loom::sync::atomic::{AtomicUsize, Ordering};
    use loom::thread;

    #[test]
    fn test_counter_is_atomic() {
        loom::model(|| {
            let counter = loom::sync::Arc::new(AtomicUsize::new(0));
            let c1 = counter.clone();
            let c2 = counter.clone();

            let t1 = thread::spawn(move || { c1.fetch_add(1, Ordering::SeqCst); });
            let t2 = thread::spawn(move || { c2.fetch_add(1, Ordering::SeqCst); });

            t1.join().unwrap();
            t2.join().unwrap();

            // loom 会把所有可能的线程交错顺序全都试一遍
            assert_eq!(counter.load(Ordering::SeqCst), 2);
        });
    }
}
```

这段测试很短：造一个大家共用的计数器 `counter`（初值 0），`counter.clone()` 再办一张“共用证”，让两个线程（`t1`、`t2`）各拿一张，各给它加 1；等两个线程都干完（`join()`），最后检查计数器是不是 2。把它放进 `loom::model(|| { ... })` 里，`loom` 就会把所有可能的线程交错顺序都试一遍。开头的 `#[cfg(loom)]` 表示：只有编译时设置了 `loom` 这个条件，这段测试才会被编译进去。

> **什么时候用 `loom`**：当你写了无锁（lock-free）的数据结构，或者自己做了同步原语的时候。`loom` 会穷尽所有线程交错顺序——它是模型检查器，不是压力测试。基于 `Mutex`/`RwLock` 的代码用不着它。

> **📖 名词解释**
> - **原子操作（atomic）**：Rust 保证它“一口气做完，中间不会被别的线程插进来改乱”的操作。`fetch_add` 是“加一个数，并返回加之前的旧值”，`load` 是“读出现在的值”。
> - **原子操作的顺序（atomic ordering）**：规定一次原子操作在别的线程眼里排在什么时候，管得松紧不一样。代码里的 `Ordering::SeqCst` 是最严格的一档：所有线程看到的先后顺序完全一致。
> - **线程交错（thread interleaving）**：几个线程同时干活时，“谁先走一步、谁后走一步”的所有可能排法。
> - **同步原语（synchronization primitives）**：用来协调多个线程先后顺序的工具，锁和原子操作都算。
> - **`Mutex` / `RwLock`**：`Mutex` 是一间一次只能进一个人的房间；`RwLock` 是读写锁，很多人可以同时读，但要写的时候只能一个人来。

### 什么时候用哪个工具

> **💡 生活比喻**
> 决策树像医院分诊台前的问路牌：先回答一个问题，按答案走一条路，再回答下一个，走到头就是该用的那个工具。

下面是“给 unsafe 代码做验证”的决策树，图后面用中文把每一步说一遍。

```text
Decision tree for unsafe verification:

Is the code pure Rust (no FFI)?
├─ Yes → Use Miri (catches Rust-specific UB, Stacked Borrows)
│        Also run ASan in CI for defense-in-depth
└─ No (calls C/C++ code via FFI)
   ├─ Memory safety concerns?
   │  └─ Yes → Use Valgrind memcheck AND ASan
   ├─ Concurrency concerns?
   │  └─ Yes → Use TSan (faster) or Helgrind (more thorough)
   └─ Memory leak concerns?
      └─ Yes → Use Valgrind --leak-check=full
```

- 先问：**这段代码是纯 Rust 吗（没有 FFI）？**
  - **是** → 用 Miri。它能抓到 Rust 特有的未定义行为，以及违反 Stacked Borrows 规则的地方。为了纵深防御（defense-in-depth，多上几道保险），CI 里再跑一遍 ASan。
  - **不是（通过 FFI 调用了 C/C++ 代码）** → 接着往下问三个问题：
    - 担心**内存安全**？→ 是的话，Valgrind 的 memcheck **和** ASan 两个都用。
    - 担心**并发**？→ 是的话，用 TSan（更快），或者 Helgrind（更彻底）。
    - 担心**内存泄漏**？→ 是的话，用 Valgrind，并带上 `--leak-check=full`。

**推荐的 CI 矩阵**（在 CI 里同时开几个任务，各跑一个工具）：

```yaml
# Run all tools in parallel for fast feedback
jobs:
  miri:
    runs-on: ubuntu-latest
    steps:
      - uses: dtolnay/rust-toolchain@nightly
        with: { components: miri }
      - run: cargo miri test --workspace

  asan:
    runs-on: ubuntu-latest
    steps:
      - uses: dtolnay/rust-toolchain@nightly
      - run: |
          RUSTFLAGS="-Zsanitizer=address" \
          cargo test -Zbuild-std --target x86_64-unknown-linux-gnu

  valgrind:
    runs-on: ubuntu-latest
    steps:
      - run: sudo apt-get install -y valgrind
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo build --tests
      - run: |
          for test_bin in $(find target/debug/deps -maxdepth 1 -executable -type f ! -name '*.d'); do
            valgrind --error-exitcode=1 --leak-check=full "$test_bin" --test-threads=1
          done
```

这份配置同时开了三个任务（`miri`、`asan`、`valgrind`），谁也不等谁，所以能更快拿到结果：

- **`miri`**：装好 nightly 工具链（ nightly 版的一整套 Rust 编译工具）并带上 Miri 组件，然后运行 `cargo miri test --workspace`，给整个工作区跑 Miri 测试。工作区（workspace）就是放在一起管理的一组 crate。
- **`asan`**：装好 nightly 工具链，带着 `RUSTFLAGS="-Zsanitizer=address"`，用 `-Zbuild-std` 重新编译标准库并跑测试。
- **`valgrind`**：用 `apt-get` 装上 Valgrind，用稳定版工具链把测试都编译出来（`cargo build --tests`），再用一条 `for` 循环，把 `target/debug/deps` 里每一个测试程序都放进 Valgrind 跑一遍。`--error-exitcode=1` 表示发现错误就返回退出码 1，CI 就知道失败了；`--leak-check=full` 检查内存泄漏；`--test-threads=1` 让测试一个接一个地跑。

### 实际应用：一个 `unsafe` 都没有——以及什么时候会需要它

这个项目有 9 万多行（90K+）Rust 代码，里面**一个 `unsafe` 块都没有**。对一个系统级的诊断工具来说，这很了不起。它也证明了：下面这些事，只用安全的 Rust 就够了。

- 和 IPMI 通信（通过 `std::process::Command` 调用 `ipmitool`）
- 查询 GPU（通过 `std::process::Command` 调用 `accel-query`）
- 解析 PCIe 拓扑（纯粹靠解析 JSON 和文本）
- 管理 SEL 记录（纯粹的数据结构操作）
- 生成 DER 报告（JSON 序列化）

> **📖 名词解释**
> - **`std::process::Command`**：Rust 标准库里用来启动另一个程序的工具。被启动的那个程序叫**子进程（subprocess）**。
> - **IPMI / `ipmitool`**：IPMI 是服务器上的一套远程管理接口，能用它读传感器、看事件日志；`ipmitool` 是在命令行里使用它的工具。
> - **GPU / `accel-query`**：GPU 是显卡里负责计算的处理器；`accel-query` 是这个项目用来查询 GPU 信息的工具。
> - **PCIe 拓扑**：显卡、网卡这些高速设备在电脑里怎样连接、各插在哪条通道上的结构。
> - **SEL**：IPMI 里的系统事件日志（System Event Log），记录硬件上发生过的事件。
> - **序列化（serialization）**：把东西打包成文字或字节，方便保存和运输。

**项目什么时候会需要 `unsafe`？**

最可能引入 `unsafe` 的几种情况：

| 情况 | 为什么要 `unsafe` | 推荐的验证工具 |
|----------|-------------|-------------------------|
| 用 ioctl 直接和 IPMI 打交道 | 用 `libc::ioctl()`，不再绕道启动 `ipmitool` 子进程 | Miri + Valgrind |
| 直接查询 GPU 驱动 | 改用 accel-mgmt 的 FFI，不再解析 `accel-query` 的输出 | Valgrind（因为涉及 C 库） |
| 内存映射 PCIe 配置 | 用 `mmap` 直接读配置空间 | ASan + Valgrind |
| 无锁的 SEL 缓冲区 | 用 `AtomicPtr` 并发地收集事件 | Miri + TSan |
| 嵌入式 / `no_std` 版本 | 为了在裸机上运行，要直接操作裸指针 | Miri |

> **📖 名词解释**
> - **ioctl**：Linux 上直接给设备下命令的一种系统调用（system call，程序开口请操作系统帮忙做事）。
> - **accel-mgmt**：一个管理 GPU 的 C 库，Rust 要通过 FFI 才能调用它。
> - **内存映射（`mmap`）**：把设备的一块内容“摊开”成程序里的一块内存，直接读。配置空间（config space）是 PCIe 设备里存放自身信息的那块区域。
> - **`AtomicPtr`**：原子指针：几个线程可以同时通过它安全地读写指针本身。
> - **裸指针（raw pointer）**：不受借用规则保护的指针，解引用必须写在 `unsafe` 里。
> - **裸机（bare-metal）/ `no_std`**：裸机是没有操作系统的硬件；`no_std` 表示不用 Rust 标准库。

**准备工作**：在引入 `unsafe` 之前，先把验证工具加进 CI：

```toml
# Cargo.toml — add a feature flag for unsafe optimizations
[features]
default = []
direct-ipmi = []     # Enable direct ioctl IPMI instead of ipmitool subprocess
direct-accel-api = []     # Enable accel-mgmt FFI instead of accel-query parsing
```

这段 `Cargo.toml` 的意思是：给“用 `unsafe` 做的优化”各加一个**特性开关**（feature flag）。特性开关像墙上的电闸，默认全关着（`default = []`），编译时写上 `--features 名字` 才打开。`direct-ipmi` 打开后，改用 ioctl 直接做 IPMI，不再启动 `ipmitool` 子进程；`direct-accel-api` 打开后，改用 accel-mgmt 的 FFI，不再解析 `accel-query` 的输出。

```rust
// src/ipmi.rs —— 关在一道特性开关后面
#[cfg(feature = "direct-ipmi")]
mod direct {
    //! 通过 /dev/ipmi0 的 ioctl，直接访问 IPMI 设备。
    //!
    //! # 安全性
    //! 这个模块为了调用 ioctl 系统调用，用到了 `unsafe`。
    //! 验证工具：Miri（能用的地方）、Valgrind memcheck、ASan。

    use std::os::unix::io::RawFd;

    // …… unsafe 的 ioctl 实现 ……
}

#[cfg(not(feature = "direct-ipmi"))]
mod subprocess {
    //! 通过 ipmitool 子进程使用 IPMI（默认做法，完全安全）。
    // …… 现有的实现 ……
}
```

`#[cfg(feature = "direct-ipmi")]` 的意思是“只有打开 `direct-ipmi` 这个特性，才编译下面这个模块”；`#[cfg(not(feature = "direct-ipmi"))]` 正相反。所以默认编译的是完全安全的 `subprocess` 模块，带 `unsafe` 的代码根本不会进到程序里。

> **关键心得**：把 `unsafe` 关在[特性开关](ch09-no-std-and-feature-verification.md)后面，这样才能单独验证它。在 [CI](ch11-putting-it-all-together-a-production-cic.md) 里运行 `cargo +nightly miri test --features direct-ipmi`，就能持续验证这些 unsafe 路径，又不影响默认的安全构建。

### `cargo-careful`——在稳定版（stable）上多做几项未定义行为检查

[`cargo-careful`](https://github.com/RalfJung/cargo-careful) 会在“打开标准库额外检查”的状态下运行你的代码，抓出一些普通构建会放过的未定义行为。它不要求 nightly，也没有 Miri 那样慢 10-100 倍的问题：

```bash
# Install (requires nightly, but runs your code at near-native speed)
cargo install cargo-careful

# Run tests with extra UB checks (catches uninitialized memory, invalid values)
cargo +nightly careful test

# Run a binary with extra checks
cargo +nightly careful run -- --run-diagnostics
```

三条命令依次是：安装 `cargo-careful`（注释里说：安装需要 nightly，但运行你的代码时速度接近原生速度）；带着额外的未定义行为检查跑测试（`cargo +nightly careful test`，能抓到没初始化的内存和非法的值）；带着额外检查运行程序（`cargo +nightly careful run -- --run-diagnostics`）。

**普通构建抓不到、`cargo-careful` 却能抓到的问题：**

- 读取还没初始化的内存，比如 `MaybeUninit` 和 `zeroed()` 里的值
- 用 transmute 造出非法的 `bool`、`char` 或枚举值
- 没对齐的指针读写
- 用 `copy_nonoverlapping` 复制时，两块区域其实互相重叠

> **📖 名词解释**
> - **未初始化的内存（uninitialized memory）**：还没被写过值的内存。读它就像翻一张空白的答题卡，读到的内容毫无意义。
> - **`MaybeUninit` / `zeroed()`**：标准库里专门放“可能还没填过值”的类型；`zeroed()` 把一块内存全部填成 0。
> - **`transmute`**：硬把一个值当成另一种类型来用的操作。
> - **对齐（alignment）**：每种类型的值都要放在特定倍数的位置上，比如一个 4 字节的值通常要放在 4 的倍数处。放歪了就是没对齐。
> - **`copy_nonoverlapping`**：复制内存的函数，前提是源和目标两块区域不重叠。

**它在“验证阶梯”上的位置：**

验证阶梯像机场安检：检查越细，花的时间越多。下面这张图从左到右，开销从小到大，检查也越来越彻底：

```text
Least overhead                                          Most thorough
├─ cargo test ──► cargo careful test ──► Miri ──► ASan ──► Valgrind ─┤
│  (0× overhead)  (~1.5× overhead)   (10-100×)  (2×)     (10-50×)   │
│  Safe Rust only  Catches some UB    Pure-Rust  FFI+Rust FFI+Rust   │
```

- `cargo test`：不增加开销，只适合纯安全的 Rust 代码
- `cargo careful test`：开销约 1.5 倍，能抓到一部分未定义行为
- Miri：开销 10-100 倍，适合纯 Rust 代码
- ASan：开销 2 倍，适合 FFI 和 Rust 混在一起的代码
- Valgrind：开销 10-50 倍，也适合 FFI 和 Rust 混在一起的代码

> **建议**：把 `cargo +nightly careful test` 加进 CI，当作一道快速的安全检查。它运行起来接近原生速度（Miri 做不到这一点），还能抓到一些被安全 Rust 的抽象“遮住”的真 bug。
>
> “被抽象遮住”是说：那些有问题的 `unsafe` 代码被包在看起来很安全的函数后面，平时看不出有问题。

### Miri 和 sanitizer 的常见问题排查

下表左边是你看到的现象，中间是原因，右边是解决办法。

| 现象 | 原因 | 解决办法 |
|---------|-------|-----|
| `Miri does not support FFI` | Miri 是一个 Rust 解释器，它没法运行 C 代码 | FFI 代码改用 Valgrind 或 ASan |
| `error: unsupported operation: can't call foreign function` | Miri 碰到了 `extern "C"` 调用 | 在 FFI 边界上放一个假实现（mock），或者用 `#[cfg(miri)]` 把它挡在外面 |
| `Stacked Borrows violation` | 违反了别名规则——哪怕代码“跑得好好的” | Miri 是对的；改写代码，别让 `&mut` 和 `&` 同时指向同一个地方 |
| sanitizer 报 `DEADLYSIGNAL` | ASan 发现了缓冲区越界 | 检查数组下标、切片操作和指针运算 |
| `LeakSanitizer: detected memory leaks` | 用了 `Box::leak()`、`forget()`，或者少调用了 `drop()` | 故意泄漏的：用 `__lsan_disable()` 屏蔽报告；不是故意的：把泄漏修好 |
| Miri 跑得特别慢 | Miri 是解释执行，不编译成机器码——慢 10-100 倍 | 只在 `--lib` 的测试上跑，或者给慢的测试标上 `#[cfg_attr(miri, ignore)]` |
| 原子操作被 TSan 误报（false positive） | TSan 对 Rust 的原子顺序模型理解得还不完美 | 设置 `TSAN_OPTIONS=suppressions=tsan.supp`，写上具体的屏蔽规则 |

> **📖 名词解释**
> - **`extern "C"`**：写在函数声明上，表示“这个函数按 C 语言的规矩来调用”。
> - **mock（假实现）**：测试时用一个装样子的假版本，代替真的外部函数。
> - **`#[cfg(miri)]`**：一个开关条件，只在 Miri 下运行时才编译这段代码。
> - **`#[cfg_attr(miri, ignore)]`**：在 Miri 下运行时，给这个测试加上 `#[ignore]`（跳过不跑）。
> - **误报（false positive）**：检查工具报了错，其实代码没错。
> - **屏蔽规则（suppressions）**：告诉检查工具“这几条别报”的清单。

### 动手试试

> **📖 名词解释**
> - **别名违规（aliasing violation）**：同一个地方同时出现了两个 `&mut`（可写借用），或者 `&mut` 和 `&` 同时存在，违反了“同一时刻只能有一个人可写借”的规矩。
> - **`UnsafeCell`**：一个特殊的盒子。有了它，就算别人只是只读借用了它，你也能在 `unsafe` 里改它里面的值，出了问题由你自己负责。
> - **越界访问（out-of-bounds）**：读写数组范围以外的位置。

1. **让 Miri 抓到一次未定义行为**：写一个 `unsafe` 函数，让它对同一个 `i32` 造出两个 `&mut` 引用（别名违规）。运行 `cargo +nightly miri test`，观察 “Stacked Borrows” 报错。然后用 `UnsafeCell`，或者两块分开的内存，把它修好。

2. **用一个故意的 bug 跑 ASan**：写一个测试，在 `unsafe` 里越界访问数组。用 `RUSTFLAGS="-Zsanitizer=address"` 构建，观察 ASan 的报告。留意它是怎样准确指出出错的那一行的。

3. **测一测 Miri 的额外开销**：对同一套测试，分别给 `cargo test --lib` 和 `cargo +nightly miri test --lib` 计时。算出慢了多少倍。再据此决定：CI 里哪些测试要放在 Miri 下跑，哪些用 `#[cfg_attr(miri, ignore)]` 跳过。

### 安全验证决策树

下面这张流程图从最上面的方框开始看，顺着箭头走：

```mermaid
flowchart TD
    START["有 unsafe 代码吗？"] -->|没有| SAFE["安全的 Rust —— 不需要<br/>额外验证"]
    START -->|有| KIND{"是哪一种？"}
    
    KIND -->|"纯 Rust 的 unsafe"| MIRI["Miri<br/>MIR 解释器<br/>抓得到别名、未定义行为、内存泄漏"]
    KIND -->|"FFI / 调用 C 代码"| VALGRIND["Valgrind memcheck<br/>或 ASan"]
    KIND -->|"带并发的 unsafe"| CONC{"是无锁的吗？"}
    
    CONC -->|"原子操作 / 无锁"| LOOM["loom<br/>原子操作的模型检查器"]
    CONC -->|"Mutex / 共享状态"| TSAN["TSan 或<br/>Miri -Zmiri-check-number-validity"]
    
    MIRI --> CI_MIRI["CI：cargo +nightly miri test"]
    VALGRIND --> CI_VALGRIND["CI：valgrind --leak-check=full"]
    
    style SAFE fill:#91e5a3,color:#000
    style MIRI fill:#e3f2fd,color:#000
    style VALGRIND fill:#ffd43b,color:#000
    style LOOM fill:#ff6b6b,color:#000
    style TSAN fill:#ffd43b,color:#000
```

把图翻译成大白话：

- 先问：**有 `unsafe` 代码吗？** 没有 → 你写的是安全的 Rust，不需要额外验证。
- 有 → 再问是哪一种：
  - **纯 Rust 的 unsafe** → 用 Miri。它是 MIR 解释器，能抓到别名、未定义行为和内存泄漏。
  - **FFI，也就是和 C 代码互操作** → 用 Valgrind 的 memcheck，或者 ASan。
  - **带并发的 unsafe** → 再问一句：是无锁的吗？
    - 靠原子操作的无锁代码 → 用 `loom`，它是给原子操作用的模型检查器。
    - 用 `Mutex` 或共享状态的代码 → 用 TSan，或者打开 `-Zmiri-check-number-validity` 的 Miri。
- 最后一步：选了 Miri，就在 CI 里运行 `cargo +nightly miri test`；选了 Valgrind，就在 CI 里运行 `valgrind --leak-check=full`。

> **📖 名词解释**
> - **互操作（interop）**：两种语言写的代码互相调用。
> - **`-Zmiri-check-number-validity`**：Miri 的一个开关，让它多检查一类东西：数值是否合法。

### 🏋️ 练习

#### 🟡 练习 1：让 Miri 抓到一次未定义行为

写一个 `unsafe` 函数，让它对同一个 `i32` 造出两个 `&mut` 引用（别名违规）。运行 `cargo +nightly miri test`，观察 Stacked Borrows 报错。然后修好它。

先自己动手试一试，再展开看参考答案。

<details>
<summary>参考答案</summary>

```rust
#[cfg(test)]
mod tests {
    #[test]
    fn aliasing_ub() {
        let mut x: i32 = 42;
        let ptr = &mut x as *mut i32;
        unsafe {
            // 有 BUG：同一个位置有两个 &mut 引用
            let _a = &mut *ptr;
            let _b = &mut *ptr; // Miri 会报：Stacked Borrows violation（违反了栈式借用规则）！
        }
    }
}
```

这段有问题的代码先取得 `x` 的可写借用，再把它转成裸指针 `ptr`，然后通过 `ptr` 造出两个可写引用 `_a` 和 `_b`。它们指向同一个 `i32`，而且同时存在，违反了“同一时刻只能有一个人可写借”的规矩。

修法：改用两块分开的内存，或者用 `UnsafeCell`：

```rust
use std::cell::UnsafeCell;

#[test]
fn no_aliasing_ub() {
    let x = UnsafeCell::new(42);
    unsafe {
        let a = &mut *x.get();
        *a = 100;
    }
}
```

</details>

`UnsafeCell` 是 Rust 专门留的一个口子：通过它拿到的可写指针不会触发这条别名规则。当然，真正的安全还得由你在 `unsafe` 里自己保证。

#### 🔴 练习 2：用 ASan 发现越界访问

写一个测试，在 `unsafe` 里越界访问数组。在 nightly 上用 `RUSTFLAGS="-Zsanitizer=address"` 构建，观察 ASan 的报告。

先自己动手试一试，再展开看参考答案。

<details>
<summary>参考答案</summary>

```rust
#[test]
fn oob_access() {
    let arr = [1u8, 2, 3, 4, 5];
    let ptr = arr.as_ptr();
    unsafe {
        let _val = *ptr.add(10); // 越界访问！
    }
}
```

```bash
RUSTFLAGS="-Zsanitizer=address" cargo +nightly test -Zbuild-std \
  --target x86_64-unknown-linux-gnu -- oob_access
# ASan report: stack-buffer-overflow at <exact address>
```

数组一共只有 5 个元素，`ptr.add(10)` 已经指到数组外面很远的地方，再去读它就越界了。运行上面的命令，最后的 `-- oob_access` 表示只跑名字里带 `oob_access` 的测试。ASan 会给出报告：`stack-buffer-overflow`（栈上的缓冲区越界），并写明确切的地址。

</details>

### 关键要点

- **Miri** 是用来检查纯 Rust `unsafe` 代码的工具——别名违规、释放后使用、内存泄漏，这些编译能过、测试也能过的问题，它都能抓到
- **Valgrind** 是用来检查 FFI、和 C 代码互操作的工具——它直接检查最终编译出来的程序，不需要重新编译
- **sanitizer**（ASan、TSan、MSan）需要 nightly，但运行速度接近原生——很适合大型测试套件
- **`loom`** 是专门为验证无锁并发数据结构而设计的
- 每次推送（push）都在 CI 里跑 Miri；sanitizer 则安排成每天夜里定时跑一次，免得拖慢主流程

---
