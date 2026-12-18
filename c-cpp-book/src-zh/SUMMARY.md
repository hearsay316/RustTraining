# 目录

[简介](ch00-introduction.md)

---

# 第一部分：基础

- [引言与动机](ch01-introduction-and-motivation.md)
    - [为什么 C/C++ 开发者需要 Rust](ch01-1-why-c-cpp-developers-need-rust.md)
- [上手入门](ch02-getting-started.md)
- [内置类型](ch03-built-in-types.md)
- [控制流](ch04-control-flow.md)
- [数据结构](ch05-data-structures.md)
- [枚举与模式匹配](ch06-enums-and-pattern-matching.md)
- [所有权与借用](ch07-ownership-and-borrowing.md)
    - [深入探究：生命周期与借用](ch07-1-lifetimes-and-borrowing-deep-dive.md)
    - [智能指针与内部可变性](ch07-2-smart-pointers-and-interior-mutability.md)
- [crate 和模块](ch08-crates-and-modules.md)
    - [测试的常见写法](ch08-1-testing-patterns.md)
- [错误处理](ch09-error-handling.md)
    - [错误处理的最佳实践](ch09-1-error-handling-best-practices.md)
- [trait](ch10-traits.md)
    - [泛型](ch10-1-generics.md)
- [From 和 Into trait](ch11-from-and-into-traits.md)
- [闭包](ch12-closures.md)
    - [迭代器的强力工具](ch12-1-iterator-power-tools.md)
- [并发](ch13-concurrency.md)
- [不安全的 Rust 与 FFI](ch14-unsafe-rust-and-ffi.md)

---

# 第二部分：深入探究

- [no_std：不用标准库的 Rust](ch15-no_std-rust-without-the-standard-library.md)
    - [深入探究：嵌入式](ch15-1-embedded-deep-dive.md)
- [案例研究：真实的 C++ 转 Rust](ch16-case-studies.md)
    - [案例 3–5：生命周期、可组合性、trait 对象](ch16-cases-3-5-lifetime-borrowing.md)

---

# 第三部分：最佳实践与参考

- [最佳实践](ch17-best-practices.md)
    - [避免滥用 clone()](ch17-1-avoiding-excessive-clone.md)
    - [避免不做检查的下标访问](ch17-2-avoiding-unchecked-indexing.md)
    - [拆掉层层嵌套的赋值“金字塔”](ch17-3-collapsing-assignment-pyramids.md)
    - [日志与追踪：log 和 tracing 生态](ch17-4-logging-and-tracing-ecosystem.md)
- [深入探究：C++ 到 Rust 的语义差别](ch18-cpp-rust-semantic-deep-dives.md)
- [Rust 宏：从预处理器到元编程](ch19-macros.md)

