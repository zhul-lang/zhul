---
title: 语言是什么样子的
description: 用一段完整程序建立整体印象，并对照 C 看差异
---

# 语言是什么样子的

## 一段完整程序

这是一个能跑的真实示例（[`examples/street-light`](/guide/examples#street-light) 的简化版）：
读光照、按阈值决定亮灭、用 PWM 输出亮度。

```zl
import "zhul/bluepill" as board

// ① 类型：联合（枚举）+ 记录
type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

// ② 外设：声明"是什么"与"接哪里"，引脚由板级包给出
periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun:  AnalogIn on board.ldr1

// ③ 状态：跨调度周期保留的数据（裸机上就是静态 RAM）
state S = {
  phase:  Phase = Red
  lux:    u16 = 0
  bright: u8 = 0
}

// ④ 函数：纯逻辑与判定
fn decide(lux: u16) -> Phase {
  if lux < 100 {
    Red
  } else if lux < 500 {
  Yellow
  } else {
    Green
  }
}

// ⑤ 周期任务：调度与副作用
every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  state.bright = if state.phase == Green { 100u8 } else { 0u8 }
  led.set(state.phase == Green)
  lamp.set(state.bright)
}
```

这段代码里有几个"和 C 不一样"的地方，值得先记住：

| 现象 | 说明 |
| --- | --- |
| `type Phase = Red \| Green \| Yellow` | 联合类型（枚举），`match` 必须**穷尽**，漏分支是编译错误 |
| `periph … on board.led1` | 外设与引脚的绑定写在声明处；引脚名来自板级包，**接错是编译期错误** |
| `state S = { … }` | 状态是显式声明的单例，裸机上静态分配；没有隐式全局变量 |
| `every 100ms { … }` | 调度是语言的一部分，不是运行时库的选择 |
| `match … { Lux(v) => v }` | 带载荷变体的模式匹配与绑定 |
| `state.bright = if … { 100 } else { 0 }` | `if` 是**表达式**，有值 |
| `decide(lux)` 返回 `Phase` | 返回值是联合，调用方 `match` 处理所有情况 |

## 与 C 的对照

| 你熟悉的写法 | zhul写法 | 为什么 |
| --- | --- | --- |
| `#define LED_PIN 13` + `HAL_GPIO_WritePin(...)` | `periph led: Gpio.Output on board.led1` + `led.set(true)` | 引脚是**包**里的数据，不是散落的宏 |
| `volatile uint16_t lux;` | `state S = { lux: u16 = 0 }` | 状态集中声明，可静态分析布局 |
| `switch (phase) { case … }` | `match state.phase { … }` | 穷尽性由编译器保证 |
| `if (a > b) x = a; else x = b;` | `let x: u16 = if a > b { a } else { b }` | `if` 有值，少写临时变量 |
| `while (1) { … }` | `every 100ms { … }` | 调度意图显式化 |
| `ISR(TIM2_vect) { … }` | `interrupt TIM2 priority 2 { … }` | 中断必须**点名事件**（`EXTI0`/`TIM2`…），优先级是声明的一部分 |
| `uint8_t buf[16];` | `state S = { buf: u8[16] = 0 }` | 数组是类型的一部分，带越界检查 |
| `(uint32_t)w` | `w as u32` | 显式转换，没有隐式提升 |
| `(a + b)`（可能溢出） | `a +? b` / `a +% b` / `a +\| b` | 溢出行为**必须显式选择** |

::: tip 这张表只讲"怎么写"，不讲"现在能不能用"
每个写法的**真实状态**（含未实现的子能力）见本节后面的
[语言的边界](#语言的边界当前实现状态)，那里是从 `spec/capabilities.json` 生成的，
每行都有编译断言。
:::

## 设计取向（为什么长这样）

1. **引脚与芯片事实属于包，不属于业务代码**。业务代码里出现的 `board.led1`
   是一个**名字**；换板子改包，逻辑不动。
2. **能静态发现的问题不留给运行期**。引脚能力不符（`E9010`）、引脚冲突（`E9011`）、
   `match` 漏分支（`E3007`）、溢出（调试档）、越界（编译期常量下标）——都在构建期拦。
3. **不确定性要显式**。溢出有四档写法；时间用 `Duration` 字面量（`100ms`）；
   并发用 `interrupt` / `critical` 表达，而不是靠注释约定。
4. **未实现的东西要报错，不要静默**。后端不支持某构造时报 `E8002` 并**点名缺什么**，
   绝不生成"看起来对"的错码。

## 语言的边界（当前实现状态）

<!-- capabilities:language-index:start -->

语言的边界（逐条，由脚本实测）

这张表**从 spec/capabilities.json 生成**：每一行的状态都由 tools/check-capability-matrix.py 真的编译或构建断言过（`zl check` / `zl build --backend {clang,zl}`）。粗粒度的 ✅ 会掩盖未实现的子能力，所以这里拆到子能力粒度——「记录 ✅」会写成「记录 ✅ / 记录字段默认值 ⛔ E3001 / 记录数组 ⛔ E8002」。

### 类型与字面量

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [标量类型与显式宽度转换](/language/types#标量) | ✅ | ✅ | u8/u16/u32/u64/i8/i16/i32/i64/bool/f32/Duration；没有隐式提升，宽度变化必须 `as` |
| [数组常量下标越界：编译期报错](/language/types#数组) | ✅ | ✅ | 常量下标在编译期检查（E4002）；动态下标在运行期检查（越界进入故障处理） |
| [数组字面量初值（`= [1u16, 2u16]`）](/language/state#初值) | ✅ | ✅ | `buf: u16[3] = [1u16, 2u16, 3u16]`。两个后端都支持：自研后端按**元素步长**（对齐后的元素大小）逐个写进 RAM 镜像的 `.data`。步长只算一处、初值与下标寻址共用，免得两边各算一次而漂移 |
| [记录：构造式、字段读写、按值传参返回](/language/types#记录) | ✅ | ✅ | 只有构造式 `Point(x = 1i16)`，没有记录字面量；名义类型，按值传递 |
| [记录字段默认值（`{ x: i16 = 5 }`）](/language/types#记录) | ✅ | ✅ | `type P = { x: i16 = 5 }` 之后 `P()` 能构造、省略的字段取默认值。两个后端都支持：**初值**与**运行期赋值**（`state.p = P(x = 3)`）都走同一条补齐逻辑（MIR 用 HIR 求好的常量把省略字段填满）。自研后端里记录没有「寄存器里的值」，落点就是内存 —— 构造一个记录 = 往那块内存的字段位置写（嵌套记录递归下去）。默认值必须是编译期字面量常量，否则 `E3021`；缺了没有默认值的字段仍然是 `E3001` |
| [记录数组（`P[2]` 作为状态字段）](/language/types#记录) | ✅ | ✅ | `ps: P[2] = [P(x = 1u16, y = 2u16), P(x = 3u16, y = 4u16)]`：记录数组作状态字段。两个后端都支持**声明、初值、按下标字段读、用 `for` 遍历**（自研后端靠递归的元素步长与递归初值发射；C 后端天然是结构体数组）。**已知边界**：元素字段的**赋值**（`state.ps[i].x = …`）还没实现，会明确报 `E8002` —— 早先它会**静默丢掉下标**（自研后端无效果、C 端生成未声明的 `v_x`），现在宁可报错也不写错地方 |
| [嵌套记录的初值、读写](/language/types#记录) | ✅ | ✅ | 记录的字段本身可以是记录（`Outer(first, inner: Inner, last)`）：初值**逐层递归写**，字段偏移按**递归大小**算。自研后端原先有两处错：初值只写第一层标量（嵌套部分被静默丢成 0）；记录大小按标量估（嵌套记录一律当 8 字节），于是偏移算错、状态槽还比内容短。嵌套字段访问（`state.o.inner.b`）也一并支持 |
| [记录作局部变量（从参数/字段复制）](/language/types#记录) | ✅ | ✅ | 记录是不可变绑定可整体复制的值类型 |
| [记录作函数返回值](/language/types#记录) | ✅ | ✅ | 按值返回记录（调用方在栈上构造） |
| [数组作函数返回值](/language/types#数组) | — | — | 还没有数组返回的 ABI；后端点名缺什么（曾经生成不存在的 `zl_array` 类型，报的是 C 编译错误）。**ABI 已定**（用户授权我确认）：值语义、返回即拷贝、sret 由调用方栈上临时量承载 —— 无堆、可重入、ISR 安全、零配置；零拷贝需求走 inout 输出形参。见 spec/abi-and-targets.md §2 |
| [数组作函数参数（**只读**引用）](/language/types#数组) | ✅ | ✅ | 决策 1 路线 A 的第一步：数组形参传的是调用方那份数组的引用（零拷贝；C 里退化成指针，自研后端把地址装进实参寄存器、被调方从槽里取指针再索引），被调方**只读**。只读是关键：写不了就没有别名写冲突，于是不需要完整的借用检查。实测三种调用都能用（传 state 数组字段、传局部数组、传字面量），两个后端都算得出正确值。写数组形参报 `E8002`；要写就用 `inout`（可写引用，见下一条：写回对调用方可见，但同一数组不能在一条调用里既作 inout 又被别处访问）。自研后端另有一条边界：数组**字面量**作实参还没有临时落脚点，会明确报错并提示先 `let` 成局部数组 |
| [无载荷联合 + 穷尽 match](/language/state#状态机-联合-穷尽-match) | ✅ | ✅ | 状态机的主力写法；声明序即判别值 |
| [带载荷联合：构造与绑定分支](/language/types#联合-枚举) | ✅ | ✅ | `Reading = Lux(u16) \| NoData`：构造 `state.r = Lux(7u16)` 与绑定分支 `Lux(v) => v`。两个后端都支持。布局是 `{ u32 tag; payload }` —— 构造 = 判别值写 @0、载荷写 @4；匹配到带载荷的变体时把载荷读进绑定名（分支体里当普通局部用）。带载荷的变体若当**普通值**用（例如作实参）会明确报错，不静默丢载荷 |
| [match 漏分支：报 E3007](/language/statements#match) | ✅ | ✅ | 穷尽性由编译器保证——新增状态时所有漏掉的地方都会报错 |
| [指针 / 引用类型](/language/types) | ⛔ | ⛔ | 设计上不提供：没有指针语法（词法层面的语法错误） |

### 表达式与运算

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [`if` 是表达式（有值）](/language/expressions#if-是表达式) | ✅ | ✅ | 两分支类型必须一致；可直接赋给变量或作为返回值 |
| [溢出四档：`+` / `+%` / `+\|` / `+?`](/language/operators#溢出四档是怎么选的) | ✅ | ✅ | 语义不依赖编译开关；`-` 与 `*` 同样四档 |
| [位运算与移位](/language/expressions#算术与位运算) | ✅ | ✅ | `and` / `or` / `xor` 按操作数类型分派：bool 走逻辑，整数走逐位；有符号右移是算术右移 |
| [内建函数：min / max / clamp / abs / now](/stdlib/) | ✅ | ✅ | 内联到类型化运行时辅助；`abs` 返回同宽度无符号类型 |
| [`clamp` 下界大于上界：编译期报 E3004](/stdlib/) | ✅ | ✅ | 不是运行期静默取反 |
| [整除与取余（`/` `%`）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | ✅ | 两个后端都支持，**语义一致**：除法向零截断；**除零/模零按规范 trap**（宿主档 `zl_panic("除零")`，自研后端跳到陷阱）；有符号的 `INT_MIN / -1` 按 ARM `SDIV` 回绕，C 侧显式算出同一结果以避免 C 的 UB。自研后端走硬件除法 `UDIV`/`SDIV`，取余用 `MLS`（`a - (a/b)*b`） |

### 语句与控制流

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [`while` 条件循环](/language/statements#while) | ✅ | ✅ | 循环体里的赋值目标是状态字段或局部变量 |
| [`loop` 无条件循环](/language/statements#loop) | ✅ | ✅ | 没有 break / return，因此是永不退出的循环，只能放在不返回的函数/任务末尾 |
| [受限 `for`（`for i in 起点..终点`，整数半开区间）](/language/statements) | ✅ | ✅ | 只支持整数**半开**区间 [起点, 终点)；MIR 里脱糖成 `while`，所以两个后端自动都支持。`for` / `in` 是**上下文关键字**（只有 `for IDENT in` 这个形状才当语句，别处仍可作标识符），保留字总数因此仍是 29（规范要求「新增必须替换而不是追加」）。循环变量是普通局部：体里可以改它（与 C 的 for 一致），但不能在体里重新声明（`E2002`） |
| [`break` / `continue`](/language/statements) | ✅ | ✅ | 两个后端都支持。`for` + `continue` 的语义要特别对待：**递增步必须照跑** —— 所以 `for` 没有脱糖成 `while`（`while` 没有递增的概念，`continue` 跳到循环顶会跳过递增 → 死循环）；C 后端直接用 C 的 `for`，自研后端用显式标签把 `continue` 指向递增步。`break` / `continue` 是**上下文关键字**（保留字仍是 29）。循环外写它们报 `E2001` |
| [`assert`（调试档断言）](/language/statements#断言与故障) | ✅ | ✅ | 两个后端都支持：宿主档 `ZL_ASSERT`（失败即 panic、非零退出），自研后端走 `eval_cond` + 条件分支跳陷阱（所以比较表达式也能用） |
| [`panic "消息"`（显式停机）](/language/statements#断言与故障) | ✅ | ◐ | 宿主档 `zl_panic("…")` 打消息并非零退出；自研后端**跳陷阱但不输出消息**（它没有运行时串口）——消息仍在编译产物里 |
| [`test "…" { }` 块的**运行**（`zl test`）](/language/index) | ✅ | ⛔ | `test "…" { }` 块的运行：宿主档（clang 路径）已可用；自研 zl 后端跑不了那条路，因为它连 `assert` 都还不支持。**归属**：这是zhul的语言级测试层（单元测试），与zhul-simulation的镜像级端到端用例是两套语法、各自闭环 |

### 状态

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [state 单例：字段读写与初值](/language/state) | ✅ | ✅ | 只能在根模块声明；初值必须是编译期常量；真机档布局到 RAM |
| [`state` 单例：第二个声明报 E2002](/language/state) | ✅ | ✅ | 整个程序只能有一个 `state`（名字不同也不行）；字段必须合并进去 |
| [访问未声明的 `state`：报 E2001（并说明）](/language/state) | ✅ | ✅ | 以前完全不报，一路漏到后端变成「C 编译失败：zl_state 未声明」 |
| [`state` 字段名写错：报 E2001 并列出可用字段](/language/state) | ✅ | ✅ | 字段清单来自 `state` 声明，避免用户来回猜 |

### 外设与并发

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [外设声明与引脚绑定（经板级包）](/language/peripherals) | ✅ | ⛔ | 引脚名来自板级包，能力来自芯片包；这条同时验证了**路径依赖与传递依赖**解析 |
| [引脚能力不符：编译期报 E9010](/language/peripherals#能力检查在编译期完成) | ✅ | ⛔ | 把 `Gpio.Output` 绑到只有输入能力的引脚（`board.btn1` = PA0）报 E9010，并附该引脚可用能力；注意 PA6 同时具备 Gpio.Output 与 Adc，绑上去是合法的 |
| [外设配置参数拼错：报 E9210](/stdlib/peripherals#配置参数) | ✅ | ⛔ | 参数全集见标准库参考；取值非法报 E9211 |
| [外设事件 `on <句柄>.<事件>`](/language/peripherals#事件-on-是顶层声明) | ✅ | ⛔ | 事件挂在周期任务里等待外设状态变化，可带参数（`max = 80` 行缓冲上限）与超时；事件名来自 spec/stdlib.json 的闭集，写错报 `E2001`。**真机档（thumbv7m）可构建** |
| [外设句柄作函数参数](/language/peripherals#外设在两个后端上的差异) | ✅ | ⛔ | `fn drive(dev: Gpio.Output, enabled: bool) { dev.set(enabled) }`：句柄可以穿过函数边界，**包括跨包** —— 于是「驱动包封装硬件」成立（此前硬件访问只能写在应用根模块）。句柄在运行期只是一个值（C 侧 `ZL_PERIPH_*` 枚举），传参零成本；种类信息跟着形参类型走，方法签名照旧从 `spec/stdlib.json` 查。边界没有被顺手放开：外设名当普通值用仍报 `E8002`（且拦在生成代码之前）；句柄也不能当整数用。**已知边界**：这条目前拦在 MIR，`zl check` 还看不到（`zl build` 会拦） |
| [`pub pin` 便捷赋值（`board.pa5 = true`）](/language/peripherals#pub-pin-引脚能力导出-当前状态) | ⛔ | ⛔ | 设计已定、实现未接通：把布尔赋给引脚能力类型会报类型不匹配 |
| [并发：every / after / interrupt / critical](/language/concurrency) | ✅ | ✅ | 调度是语言的一部分，两个后端都支持：`critical`（临界区，自研后端用 MRS/CPSID/MSR PRIMASK 保存-关闭-恢复），`every` / `after`（自研后端自带 SysTick 节拍与 main 上下文调度），`interrupt`（自研后端按芯片包的中断表装向量并在 NVIC 使能）。clang 后端另有宿主档的 `--irq` 注入用于测试 |

### 模块与函数

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [模块：依赖包导入 `import "厂商/包"`](/language/functions-modules#import-的四种写法) | ✅ | ✅ | 路径依赖与传递依赖已实现（板卡依赖芯片，应用只写板卡） |
| [模块：包内模块导入 `import "util"`](/language/functions-modules#import-的四种写法) | ✅ | ✅ | 包内模块也能被导入并复用（示例见 examples/multi-file） |
| [`pub` 可见性（非 pub 跨包引用报 E2003）](/language/functions-modules#pub-可见性) | ✅ | ✅ | 未导出的名字在别的包里不可见，错误在编译期给出 |
| [递归调用被禁止（E7001）](/language/functions-modules) | ✅ | ✅ | 裸机没有栈溢出保护，语言层面禁止递归 |

### 在自研后端（zl）上的差异

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| [zl 后端：函数间调用（含嵌套）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | — | ✅ | 一个表达式里的多个函数调用必须**算得对**（不只是编得过）。这条曾经是漏洞：只断言「能构建」，于是一个静默错码躲了很久——`a(1u16) +% b(2u16)` 得到 10 而不是 6，根因是**解释器把 `ADDS r1, r0, #0`（imm3 形式）误判成寄存器形式**，而代码生成恰好拿这条指令当「寄存器移动」用。现在改成执行断言（比对解释器 r0）。 |
| [zl 后端：state 字段与 `.data` 初值](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | — | ✅ | 字段按声明序布局到 RAM，初值进 .data；**数组字段的初值只能写 `= 0`**（字面量列表报 E8002）；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算） |
| [zl 后端：数组下标（运行期越界检查）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | — | ✅ | 动态下标带运行期边界检查，越界进入陷阱而不是读脏内存；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算）。下标基底现在支持三种：state 数组字段、**记录里的数组字段**（`state.w.buf[i]`）、以及**数组形参**（从槽里取指针再索引） |
| [zl 后端：记录字段读写](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | — | ✅ | 字段偏移按声明序、4 字节对齐；**执行断言**：由零参 `bench()` 入口跑一遍解释器并比对 r0（期望值独立手算） |
| [zl 后端：示例可端到端构建出 ELF + BIN（含向量表与 Reset_Handler）](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | — | ✅ | `examples/native-backend` 走 `--backend zl` 构建真机档 |
| [外设访问在 zl 后端：明确报 E8002](/toolchain/backends#自研后端-zl-arm-的覆盖范围) | ✅ | ⛔ | zl 后端当前只覆盖纯计算 + 状态；不静默生成错码，而是点名缺什么 |
| [自研后端的周期任务：`every` / `after` + SysTick 节拍](/language/concurrency) | ✅ | ✅ | 自研后端自己装 SysTick：`SYST_RVR = sysclk/1000 - 1`、`SYST_CVR = 0`、`SYST_CSR = 7`，中断只把节拍加一，真正的活留给 main 上下文的 `zl_tick_body`（语义与 C 后端逐字对齐：`every` 用 `now % period == 0`，`after` 用一次性标志 + `now >= delay`）。系统时钟来自板级包 `zl.toml` 的 `[clock]`，**只有该包被 import 进源码时才会被登记**；没有时钟又用了任务 → 明确报错（不静默按错的频率走） |
| [自研后端的外设中断：`interrupt NAME priority N`](/language/concurrency) | ✅ | ✅ | 向量号从**芯片包的 `interrupts.h`** 读（由 `zl svd` 从 SVD 生成，C 后端与自研后端同一份事实），向量表下标 = 16 + 向量号，`zl_init` 负责在 NVIC 里使能并按高 4 位写优先级；中断体就是普通函数（异常返回由硬件的 EXC_RETURN 完成）。芯片包**必须在源码里被 import**，它的构建事实才会被登记；名字查不到就点名报错，不猜向量号 |
| [`inout` 可写引用形参（决策 1 路线 A 第二步）](/language/types#数组) | ✅ | ✅ | `fn fill(inout a: u16[3])`：可写引用。受限之处在于它**只能作形参** —— 不能保存、不能返回（语法上就没有别的写法），所以路线 A 只需要补**别名规则**这一条：同一次调用里，被写成 `inout` 的数组不能被别的实参（含另一个 inout）同时访问，否则报 `E8002` 并指名是哪个数组。写回对调用方可见（两个后端实测都是 9）；`inout` 用在非数组上报 `E3001`。只读形参（不带 `inout`）仍然不能写 |
| [外设句柄作函数参数](/language/peripherals#外设在两个后端上的差异) | ✅ | ⛔ | `fn drive(dev: Gpio.Output, enabled: bool) { dev.set(enabled) }`：句柄可以穿过函数边界，**包括跨包** —— 于是「驱动包封装硬件」成立（此前硬件访问只能写在应用根模块）。句柄在运行期只是一个值（C 侧 `ZL_PERIPH_*` 枚举），传参零成本；种类信息跟着形参类型走，方法签名照旧从 `spec/stdlib.json` 查。边界没有被顺手放开：外设名当普通值用仍报 `E8002`（且拦在生成代码之前）；句柄也不能当整数用。**已知边界**：这条目前拦在 MIR，`zl check` 还看不到（`zl build` 会拦） |
| [记录数组（`P[2]` 作为状态字段）](/language/types#记录) | ✅ | ✅ | `ps: P[2] = [P(x = 1u16, y = 2u16), P(x = 3u16, y = 4u16)]`：记录数组作状态字段。两个后端都支持**声明、初值、按下标字段读、用 `for` 遍历**（自研后端靠递归的元素步长与递归初值发射；C 后端天然是结构体数组）。**已知边界**：元素字段的**赋值**（`state.ps[i].x = …`）还没实现，会明确报 `E8002` —— 早先它会**静默丢掉下标**（自研后端无效果、C 端生成未声明的 `v_x`），现在宁可报错也不写错地方 |

<!-- capabilities:language-index:end -->

::: tip 为什么这张表这么长
粗粒度的"支持"标记会掩盖未实现的子能力：写下「记录可用」时，记录字段默认值、记录数组、
嵌套记录初值其实都不可用。所以这张表拆到**子能力粒度**，而且每一行的状态都由
`tools/check-capability-matrix.py` 真的编译/构建断言过——改文档改不动它。
完整清单（含工具链与包）见 [能力矩阵](/reference/capabilities)。
:::

## 下一步

- [词法与关键字](/language/lexical) —— 语言的最小构成单位
- [类型系统](/language/types) —— 数据结构怎么表达
- [状态与状态机](/language/state) —— 嵌入式程序的主干
- [关键字速查](/language/keywords) / [运算符速查](/language/operators)

## 相关

- [语法与类型系统（设计）](/design/03-语法与类型系统)
- [语义规范（设计）](/design/04-语义规范)
