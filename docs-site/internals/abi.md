---
title: 目标与 ABI
description: 目标三元组、ABI、内存布局与调用约定。
---

<!-- 本页由 spec/abi-and-targets.md 同步复制，请改原文件 -->

> zhul（Zhul）产品 · 规范（规范性文本） · 版本 0.3 · 2026-10-12 · 状态：草案（可评审）
>
> 布局规则：[`type-system.md`](/reference/type-system)§5 ｜ 运行时：`../docs/06-编译器后端与运行时.md`§2
> ｜ 目标与芯片事实：`../docs/07-包与构建系统.md`§4

---

## 1. 目标矩阵

| 目标三元组 | CPU | 状态 | 备注 |
| --- | --- | --- | --- |
| `thumbv6m-none-eabi` | Cortex-M0 / M0+ | 支持（指令集包 `zhul/cortex-m0` / `cortex-m0plus`）| 无 Thumb-2、无硬件除法、**无 FPU**（浮点程序报 `E9312`）；`/`、`%` 走**运行时自带**的软除法，端到端可用（§1.3）|
| `thumbv8m.base-none-eabi` | Cortex-M23 | 支持（`zhul/cortex-m23`）| **无 FPU**；**有**硬件除法（Armv8-M Baseline 的 DIV 是必备项 —— 实测 clang 直接发 `udiv`，包里的 `hw_divide` 曾写错，已按实测纠正）；`u64`/`i64` 的 `/`、`%` 走自带软除法 |
| `thumbv7m-none-eabi` | Cortex-M3 | 支持（`zhul/cortex-m3`，首个目标 STM32F103C8）| 有 Thumb-2 与硬件除法，**无 FPU** |
| `thumbv7em-none-eabi` | Cortex-M4 | 支持（`zhul/cortex-m4`）| 同上：软浮点 ABI，浮点程序同样报 `E9312` |
| `thumbv7em-none-eabihf` | Cortex-M4F | 支持（`zhul/cortex-m4f`）| **单精度 FPU（`fpv4-sp-d16`）+ 硬浮点 ABI：浮点端到端可用** |
| `host`（`x86_64` / `aarch64`） | 宿主 | P1 起支持 | 仅业务逻辑与测试；外设必须绑定模型或替身 |
| 仿真（Renode / QEMU） | 同上 | P2 起 | 产物仍是 `thumbv7m` ELF，由引擎执行 |
| zhul-simulation（独立仿真运行时） | 同上 | 契约已冻结 | 输入为 `app.elf` / `app.bin` / `app.hex` 三者之一；ELF 可带符号表供回显函数名；**执行引擎归zhul-simulation**，zhul只产出镜像与元数据 |
| 其他 Cortex-M 型号 | — | 支持 | 换指令集包（`kind = "target"`）或写一个；芯片包只声明 `[chip] target` |
| RISC-V | — | **支持（clang 后端）** | 指令集以包的形式接入（`zhul/rv32imc` / `rv32ec`）；启动文件、trap 入口、链接脚本按**架构**选（`spec/packages.md` §4.3），五种产物齐；自研 `zl` 后端仍只发 Thumb-2。**硅上未验证** |
| FPGA | — | 不在当前范围 | 独立硬件语义与后端 |

### 1.2 浮点规则（与 `spec/packages.md` §4.2 同源）

**只有硬浮点目标（指令集包声明了 `fpu`）才允许程序里出现浮点。**

| 目标 | 浮点程序 | 为什么 |
| --- | --- | --- |
| `zhul/cortex-m4f`（有 FPU）| ✅ 编译为 FPU 指令（实测 `vldr` / `vmov.f32` / `vadd.f32` / `vstr`）| 硬浮点 ABI，不需要软浮点运行时 |
| `zhul/cortex-m0` / `m0plus` / `m3` / `m4` | ⛔ 报 `E9312`（点名目标与替代做法）| 无 FPU 就得链一层软浮点（`__aeabi_f*`）：那是第三种依赖，体积与性能代价都不小 |

**为什么不"偷偷链一层软浮点"**：不声不响地多一个运行时依赖，与"运行时自己写"的现状冲突；
而放任不管，用户会拿到链接期的 `undefined symbol: __aeabi_fcmpgt` —— 那是本项目最反对的
"报错离真因很远"。所以宁可在编译前说清：**换硬浮点目标，或改用整数/定点**。

**工具链要求**：`arm-none-eabi-gcc` ≥ 10.3（汇编器 / 链接器 / 库），由芯片包声明。

### 1.3 整数除法规则（与 `spec/packages.md` §4.2 同源）

`/` 与 `%` 在目标**没有硬件除法**（`hw_divide = false`）时要靠一层软除法例程。
真机档是 `-nostdlib`，所以判定写成"目标事实 + 程序事实（**宽度也算事实**）"（唯一来源：
`crates/zl-rt/src/lib.rs` 的 `SoftDivPlan::of`，`RuntimeFiles::of` 是它的薄包装）：

| 目标事实 | 程序事实 | 结果 |
| --- | --- | --- |
| 有硬件除法（M3/M4/M4F/M23/RV32IMC…）| 只有 8/16/32 位 `/`、`%`，或没有 | 正常编译（除法指令）；**软除法实现照样编进构建**（64 位 `/`、`%` 只有它提供，见下一行）|
| 任意 | 有 **64 位** `/`、`%` | 64 位在任何 Cortex-M / RV32 上都没有硬件指令 ⇒ 走**运行时自带**的软除法（`zl_udiv64_chk`/`zl_sdiv64_chk` 等，实现在 `zl_rt_softdiv.c`）。架构没有软除法实现（`soft_div = false`）⇒ **编译期点名** `E9313` |
| 没有硬件除法，**该目标有软除法运行时** | 有 32 位 `/`、`%` | 把**运行时自带**的软除法编进真机档（`crates/zl-rt/runtime/zl_rt_softdiv.c`：`__udivsi3`/`__umodsi3`/`__divsi3`/`__modsi3`；Arm 用 AEABI 名）。Arm 与 RISC-V 两档都已接入（`rv32ec` 与 M0/M0+ 实测端到端）|
| 没有硬件除法，**该目标没有软除法运行时**（`soft_div = false`）| 有 32 位 `/`、`%` | **编译期点名** `E9313`（换带硬件除法的目标 / 用 `not`、移位等替代 / 给这个架构接上软除法运行时）—— 不许只留链接期的 `undefined symbol` |
| — | 没有 `/` 或 `%` | 没有硬件除法时仍带软除法（**不按程序取舍**：运行时的 C 自己就有一处除法 —— `zl_systick_init` 的 `ZL_CLOCK_SYSCLK_HZ / hz`；进不进镜像由 `--gc-sections` 决定）|

**与浮点规则的区别**：软浮点（`__aeabi_f*`）是**外来的**第三种依赖，所以不做（见 §1.2）；
软除法是**运行时自己写**的一段（移位-减法，不依赖 libgcc/compiler-rt），属于"自带运行时"。

**历史（如实登记，已收口）**：① Arm 的 M0/M0+ 一度"产不出任何固件"（运行时的节拍除法
在 `-nostdlib` 下拉 `__aeabi_uidiv` 而运行时没带软除法）—— 2026-10-15 收口；
② ZL 的 cgen 一度把 `u64` 的 `/`、`%` **静默截断成 32 位**（生成
`zl_udiv_chk((u32)a, (u32)b)`，算错却不报）—— 2026-10-16 收口：四个宽度各有入口，
真值对账在宿主与 Thumb 解释器两侧都有断言。

## 1.1 产物契约（供zhul-simulation等执行环境装载）

zhul只负责**源码 → 镜像**，执行与仿真归zhul-simulation（见 `zhul-simulation/docs/16-与zhul的关系与迁移影响.md`§2）。
装载方依赖的事实固定为：

| 项 | 约定 |
| --- | --- |
| 命名与位置 | `target/zl-build/thumbv7m-<variant>-<name>/` 下：`app.elf`、`app.bin`、`app.hex`、`app.sym`、`app.map`（同一次链接一并产出；缓存命中时也会补齐缺的那几个）|
| 三种格式 | `app.elf`（带符号表，调试器直接用）；`app.bin`（纯镜像，按加载地址烧写）；`app.hex`（Intel HEX，地址自带）|
| 加载地址 | 由**芯片内存事实**生成的链接脚本决定（见 `spec/packages.md` §4：「不要手改，改 chip.toml」）；本芯片 `0x0800_0000` |
| 向量表 | 位于 Flash 起始；首字为初始栈顶（= 该芯片 RAM 末尾，8 字节对齐），次字为复位入口（Thumb 地址，bit0 = 1）|
| 符号表 | ELF 内置；另给 `app.sym`（纯文本 `地址 类型 名字`，裸 BIN 场景给调试器回显函数名用）。未引用的符号会被 `--gc-sections` 回收，优化也可能把只调一次的函数内联掉（这是契约的一部分：**不要依赖某个具体符号必然存在**）|
| HEX 的地址 | 数据记录是 16 位偏移，高 16 位由**类型 04（扩展线性地址）**记录给出 —— Flash 起始 `0x08000000` 必然走它；校验和按标准取二进制补码 |

验收（zhul侧）：`cargo test -p zl --test artifact_contract`（3 条，含把 `app.hex` 读回来与 `app.bin` **逐字节**核对的往返断言）。

验收：`cargo test -p zl --test artifact_contract`（两条：向量表首字与 ELF 入口一致；符号表可用）。

## 2. 调用约定（AAPCS 子集）

| 项 | 规则 |
| --- | --- |
| 整数 / 指针参数 | 依次使用 `r0`–`r3`，其余压栈（从右向左） |
| 返回值 | `r0`；64 位值用 `r0:r1` |
| 被调方保存 | `r4`–`r11`、`sp`、`lr` |
| 调用方保存 | `r0`–`r3`、`r12`、`lr` |
| 栈对齐 | **8 字节**（公共接口边界强制） |
| 浮点 | 软浮点：参数按整数寄存器传递；`f32` 需 `--allow-float` |
| 中断处理程序 | 由编译器生成完整保存/恢复；不得假设任何寄存器可用 |
| **数组/记录返回值** | **值语义：返回即拷贝**。按 AAPCS 的 sret 约定，调用方在自己的栈帧上留一块临时量并把地址放进 `r0`（隐藏首参），被调用方写入其中。**不用堆、不用静态缓冲** → 可重入、ISR 安全、无需任何配置。要零拷贝时用 `inout` 输出形参（见 `spec/type-system.md`）|

## 3. 数据布局

- 记录、数组、联合的布局规则见 [`type-system.md`](/reference/type-system)§5（声明序、自然对齐、不重排、无 packed）。
- **位域仅用于 `periph` 寄存器映射**，不得出现在记录/联合中，也不进入函数 ABI。
  理由：位域读改写会引入不可见的 read-modify-write 竞争（`../docs/04-语义规范.md`§5）。
- `u64` / `i64` 对齐 8 字节，运算依赖库调用（§5）。
- 数组按元素自然对齐；`u8[N]` 无填充。

**跨 C 边界的兼容性要求**：与 `extern "C"` 交换的记录必须只使用本文件的布局规则，
且不得含位域；否则 ABI 不保证一致（编译器在检测到此类记录跨 C 边界时报错）。

## 4. 入口与启动

| 项 | 由谁生成 | 要求 |
| --- | --- | --- |
| 向量表 | `zl-rt` 按 `interrupt` 声明生成 | 未声明的向量指向 `Default_Handler` |
| `Reset_Handler` | 生成的启动文件 | 取栈顶 → 拷贝 `.data` → 清零 `.bss` → 调用 `clock_init()` → 调用 `main` |
| 时钟初始化 | `zl-rt` 按板级包的 `pub const clock` 生成 | 与芯片包的时钟约束一致；不符 → 错误 |
| 段布局 | 生成的链接脚本（用户可覆盖） | `board.toml`/manifest 的容量与实际链接结果一致 |
| 故障处理 | `Default_Handler` | 记录故障码到保留 RAM，按 `panic` 策略复位 |

栈上界由静态调用图 + 中断嵌套预留计算，超过 manifest 的 `stack` 即编译期错误。

## 5. 库依赖

| 需求 | 来源 | 说明 |
| --- | --- | --- |
| 32 位除法 / 取模 | 有硬件除法：指令；没有硬件除法：**运行时自带**（`zl_rt_softdiv.c`） | Arm（含 M0/M0+）与 RISC-V 两档都已接入（§1.3）|
| 64 位除法 / 取模 | **运行时自带**（同上；cgen 发 `zl_udiv64_chk` / `zl_urem64_chk` / `zl_sdiv64_chk` / `zl_srem64_chk`） | 任何 Cortex-M / RV32 都没有 64 位除法指令；`-nostdlib` 下若不带上这份实现就是链接期 `undefined symbol: __aeabi_uldivmod` |
| 64 位运算 | 加减乘与比较由编译器展开；`u64`/`i64` 的 `/`、`%` 见上一行 | `u64` / `i64` 的运算 |
| 软浮点 | `__aeabi_f*` | 显式启用浮点后（本仓库不做：无 FPU 目标直接报 `E9312`，见 §1.2）|
| 运行库 | `nano.specs` | 默认启用；**不链接 `malloc`**（链接期断言符号不存在） |
| 初始化钩子 | `__libc_init_array` | 由启动文件调用，保证静态构造顺序（如无则省略） |

## 6. C 互操作

```zl
extern "C" fn delay_ms(n: u32)
extern "C" fn vendor_init(in cfg: u8[16]) -> i32
```

- 签名**手写**（不解析 C 头文件）；头文件解析见 OQ-9。
- 参数与返回值遵循 §2；记录布局遵循 §3。
- 传入 C 的记录不得含位域、不得依赖名义类型的区分。

## 7. 符号与段命名

| 项 | 约定 |
| --- | --- |
| 用户入口 | `main`（由启动文件调用） |
| 中断处理程序 | `ISR_<VECTOR>`（如 `ISR_USART1`），由 `interrupt` 声明生成 |
| 默认处理程序 | `Default_Handler` |
| 代码 / 常量 | `.text` / `.rodata` |
| 已初始化 / 未初始化数据 | `.data` / `.bss` |
| 栈 | `.stack`（大小来自 manifest 的 `stack`） |
| 保留 RAM（故障码） | `.noinit.fault`（复位不清零） |

内部符号（`zl-` 前缀）不构成 ABI 承诺，可随版本变化。

## 8. ABI 一致性验证（必须纳入测试）

| 验证项 | 方法 |
| --- | --- |
| 记录布局与 C 一致 | 同一记录在zhul与 C 两侧各打印 `sizeof`/`offsetof`，断言相等 |
| 栈 8 字节对齐 | 在函数入口断言 `sp % 8 == 0` |
| 寄存器保存 | 汇编 golden 断言 `interrupt` 处理程序保存了被破坏的寄存器 |
| 向量表 | 生成的向量表符号与地址按声明顺序断言 |
| 无 `malloc` | 链接后断言符号不存在 |
| 调用约定 | 用 C 侧实现的 `extern "C"` 函数双向调用测试 |
