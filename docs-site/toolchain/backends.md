---
title: 代码生成后端（clang / zl）
description: 两个后端的原理、覆盖范围、验证方式与选择建议
---

# 代码生成后端（clang / zl）

zhul可以走两条完全不同的代码生成路线，用配置或命令行切换：

| | `clang`（默认） | `zl`（自研） |
| --- | --- | --- |
| 做什么 | 生成 C → C 编译器 → 链接器 | 直接编码 Thumb-2 → 自造 ELF |
| 外部依赖 | `cc`/`clang`/`arm-none-eabi-gcc` + 链接器 | **无** |
| 产物 | `.c`、`.o`、`.elf`、`.bin` | `.elf`、`.bin` |
| 可人工审阅的中间产物 | 有：C 源码 | 无（但可反汇编） |
| 语言覆盖 | 全部 | 见下表 |

## 怎么选

```toml
# zl.toml
[build]
backend = "zl"     # 或 "clang"
```

```console
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl
$ zl build --target thumbv7m-none-eabi --backend clang src/main.zl
```

优先级：`--backend` > `zl.toml [build] backend` > `chip.toml [chip] backend` > `clang`。
未知后端报 `E8003`；`zl` 后端**不支持宿主档**（本机架构跑不了 ARM 码）。

## `clang` 后端

```
MIR ──► C 源码（zl-cgen）──► C 编译器 ──► 目标文件 ──► 链接器 ──► ELF/BIN
```

- 生成的是**受限子集**的 C：状态是 `static struct`、外设访问走芯片包驱动函数、
  溢出语义用显式辅助而不是依赖编译器开关；
- 生成物可以 `--emit-c` 留下来人工审阅（评审、教学、定位问题时很好用）；
- 真机档还会做：编译芯片包驱动、注入时钟宏、链接、ELF 校验、资源报告。

## 自研后端 `zl-arm` 的覆盖范围

<!-- capabilities:backends-zl:start -->

自研后端（zl-arm）的覆盖范围

每行都有编译断言：标 ✅ 的必须真的能构建出 ELF+BIN，标 ⛔ 的必须报出那个错误码。

### 已覆盖（✅ 已执行验证）

| 能力 | zl 后端 | 说明 |
| --- | --- | --- |
| [zl 后端：函数间调用（含嵌套）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | 一个表达式里的多个函数调用必须**算得对**（不只是编得过）。这条曾经是漏洞：只断言「能构建」，于是一个静默错码躲了很久——`a(1u16) +% b(2u16)` 得到 10 而不是 6，根因是**解释器把 `ADDS r1, r0, #0`（imm3 形式）误判成寄存器形式**，而代码生成恰好拿这条指令当「寄存器移动」用。现在改成执行断言（比对解释器 r0）。 |
| [zl 后端：state 字段与 `.data` 初值](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | 字段按声明序布局到 RAM，初值进 .data；**数组字段的初值只能写 `= 0`**（字面量列表报 E8002）；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算） |
| [zl 后端：数组下标（运行期越界检查）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | 动态下标带运行期边界检查，越界进入陷阱而不是读脏内存；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算）。下标基底现在支持三种：state 数组字段、**记录里的数组字段**（`state.w.buf[i]`）、以及**数组形参**（从槽里取指针再索引） |
| [zl 后端：记录字段读写](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | 字段偏移按声明序、4 字节对齐；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算） |
| [zl 后端：示例可端到端构建出 ELF + BIN（含向量表与 Reset_Handler）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | `examples/native-backend` 走 `--backend zl` 构建真机档 |
| [`while` 条件循环](/language/statements#while) | ✅ | 循环体里的赋值目标是状态字段或局部变量 |
| [`loop` 无条件循环](/language/statements#loop) | ✅ | 没有 break / return，因此是永不退出的循环，只能放在不返回的函数/任务末尾 |
| [无载荷联合 + 穷尽 match](/language/state#状态机-联合-穷尽-match) | ✅ | 状态机的主力写法；声明序即判别值 |
| [外设事件 `on <句柄>.<事件>`](/language/peripherals#事件-on-是顶层声明) | ⛔ | 事件挂在周期任务里等待外设状态变化，可带参数（`max = 80` 行缓冲上限）与超时；事件名来自 spec/stdlib.json 的闭集，写错报 `E2001`。**真机档（thumbv7m）可构建** |
| [事件的种类（Gpio `edge` / AnalogIn `conversion` / Uart `rx_full`·`tx_empty`）](/language/peripherals#事件-on-是顶层声明) | ⛔ | 闭集来自 spec/stdlib.json，每种都能在宿主档与**真机档**构建 |
| [并发：every / after / interrupt / critical](/language/concurrency) | ✅ | 调度是语言的一部分，两个后端都支持：`critical`（临界区，自研后端用 MRS/CPSID/MSR PRIMASK 保存-关闭-恢复），`every` / `after`（自研后端自带 SysTick 节拍与 main 上下文调度），`interrupt`（自研后端按芯片包的中断表装向量并在 NVIC 使能）。clang 后端另有宿主档的 `--irq` 注入用于测试 |
| [停滞看门狗 `on stall(state.x, 5s)`](/language/concurrency) | ⛔ | 某个状态量在给定时间内没有「喂狗」就触发处理器（示例见 examples/stall-watchdog） |

### 尚未覆盖（⛔ 报 E8002，点名缺什么）

| 能力 | zl 后端 | 说明 |
| --- | --- | --- |
| [外设访问在 zl 后端：明确报 E8002](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ⛔ | zl 后端当前只覆盖纯计算 + 状态；不静默生成错码，而是点名缺什么 |
| [整除与取余（`/` `%`）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | 两个后端都支持，**语义一致**：除法向零截断；**除零/模零按规范 trap**（宿主档 `zl_panic("除零")`，自研后端跳到陷阱）；有符号的 `INT_MIN / -1` 按 ARM `SDIV` 回绕，C 侧显式算出同一结果以避免 C 的 UB。自研后端走硬件除法 `UDIV`/`SDIV`，取余用 `MLS`（`a - (a/b)*b`） |
| [带载荷联合：构造与绑定分支](/language/types#联合-枚举) | ✅ | `Reading = Lux(u16) \| NoData`：构造 `state.r = Lux(7u16)` 与绑定分支 `Lux(v) => v`。两个后端都支持。布局是 `{ u32 tag; payload }` —— 构造 = 判别值写 @0、载荷写 @4；匹配到带载荷的变体时把载荷读进绑定名（分支体里当普通局部用）。带载荷的变体若当**普通值**用（例如作实参）会明确报错，不静默丢载荷 |
| [数组作函数返回值](/language/types#数组) | — | 还没有数组返回的 ABI；后端点名缺什么（曾经生成不存在的 `zl_array` 类型，报的是 C 编译错误）。**ABI 已定**（用户授权我确认）：值语义、返回即拷贝、sret 由调用方栈上临时量承载 —— 无堆、可重入、ISR 安全、零配置；零拷贝需求走 inout 输出形参。见 spec/abi-and-targets.md §2 |

<!-- capabilities:backends-zl:end -->

## 自研后端的三层验证

自研后端最大的风险是"编译通过了但代码是错的"。所以它有三层验证：

### ① 指令编码以 clang 为黄金值

每条指令的编码都用 **clang 汇编同一指令得到的字节**做单测（逐字节比对）。
这条路抓出过真实错误：

| 曾经写错 | 后果 | 怎么发现的 |
| --- | --- | --- |
| 32 位指令按整字小端写出 | 半字顺序反了，等于另一条指令 | clang 字节对比 |
| `B`/`BL` 负偏移用"绝对值+符号位" | 所有向后跳转都是错的 | clang 字节对比 |
| `POP {pc}` 没清 Thumb 位 | 跳到奇数地址执行垃圾 | 解释器执行 |
| `PUSH {lr}` 漏了 | 非叶函数返回地址被覆盖 → 死循环 | 解释器执行 |

### ② 进程内极简 Thumb 解释器

开发机是 x86，跑不了 ARM 机器码。所以 `zl-arm` 自带一个**只实现本后端会生成的指令**的解释器
（`crates/zl-arm/src/sim.rs`），把生成的机器码真的执行一遍，再与手算结果对照：

```console
$ cargo test -p zl-arm
```

它抓出过的错误（都是"指令看起来没错、语义错了"的类型）：

| 错误 | 现象 |
| --- | --- |
| 条件分支跳过距离算错（`imm8=2` 应为 `1`） | 整个跳过循环体第一条指令，累加结果全错 |
| 表达式求值冲掉活动操作数 | `buf[0] + buf[1]` 求和结果错 |
| 用 `PUSH` 保护地址导致 SP 挪位 | 局部变量按 `[sp, #n]` 寻址，SP 一变全读错 |
| `MOVW/MOVT` 解码位域取错 | 状态字段地址完全不对 |
| 寄存器"移动"写成 `ADDS rd, r0, r0` | 变成乘 2 |

### ③ ELF 与向量表的静态核对

生成的 ELF 用 `objdump` / `nm` 与我们自己的 `zl-link` 双向核对：
段表、符号表、入口地址、向量表逐槽（`[1]`=Reset、`[15]`=SysTick、`[16+IRQ]`=各中断）。

## 产物示例

```console
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）
已生成 …/app.elf（… 字节）｜ …/app.bin（… 字节）
入口：0x08000040（Reset_Handler）
  .data              32 B
  .isr_vector        64 B
  .text             758 B
符号（16 个）：$d、$t、Reset_Handler、at、bigger、fill、mix、phase_code、quad、scaled、shift_x、sum3、sum_to、to_blue、twice、zl_main
```

符号里的 `$d` / `$t` 是 **ARM EABI 映射符号**（数据/Thumb 代码）：
没有它们，反汇编器会把 Thumb 字节当 ARM 指令读。

## 相关

- [编译器后端与运行时（设计）](/design/06-编译器后端与运行时)
- [自研后端示例](/examples/native-backend)
- [目标与 ABI](/internals/abi)
