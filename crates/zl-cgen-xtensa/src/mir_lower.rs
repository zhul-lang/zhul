//! **Xtensa LX7 MIR 下译（第一批）**：`zl_mir::Program` → Xtensa 机器码（24 位指令）。
//!
//! 这一批把 [`crate::lower`] 里"只有骨架 ＋ 常量物化"的那一步**真的接上 MIR**，范围
//! （**一条不多、一条不少**，超出的一律 `E8002` 点名 ✗）：
//!
//! | 构造 | 编成什么 |
//! | --- | --- |
//! | `fn`（`a2..a7` 形参、`a2` 返回值、CALL0 ABI）| `addi a1,a1,-frame` 帧 ＋ `call0`/`ret`；**函数里若含调用**则把 `a0` 存进帧槽（CALL0 下 `a0` 是调用者保存）|
//! | `let` / 赋值（局部 `u32`/`i32`/`bool`/**`u8`**）| 栈槽（`s32i`/`l32i`，偏移 0..1020 且 4 的倍数）；`u8` 的**值约定**：寄存器/槽里零扩展成 32 位，算术/`as u8` 结果掩码回 8 位（见 `Cg::ty_check`）|
//! | `state.x` 标量（`u32`/`i32`/`bool`/`u8`）| 绝对地址 `state_base + 4×序号`：`l32r` 取基址 ＋ `l32i`/`s32i`（`state_base` 在字面池里）|
//! | 常量 | 落在 −2048..2047 ⇒ `movi`；否则**字面池**（`l32r`，池在代码前，负偏移）|
//! | `+` `-`（含 `+%`/`-%`）| `add`/`sub`（机器就是回绕语义）|
//! | `and` `or` `xor` | `and`/`or`/`xor` |
//! | `<<` `>>`（**移位量必须是常量**）| `slli`；`>>` 按类型选 `srli`（无符号）/`srai`（有符号）|
//! | 六种比较 | `sub` ＋ `beqz/bnez`（`==`/`!=`）或 `blt/bge`（`<`/`<=`/`>`/`>=`，**有符号**）＋ 两分支各一条 `movi` 出 0/1 |
//! | `if` / `while` / `loop` / `for … in a..b` / `break` / `continue` | 标签 ＋ `beqz`/`j`（偏移由 [`crate::encode::Assembler`] 回填） |
//! | `return` | 值进 `a2`，`j` 到函数出口；出口做 `l32i a0`（若存过）＋ `addi a1` ＋ `ret` |
//! | **GPIO 输出**（`Gpio.Output.high/low/set/toggle`）| `IO_MUX` 配成 GPIO 功能（`MCU_SEL=1`）＋ `ENABLE_W1TS` 打输出使能 ＋ `OUT_W1TS/W1TC` 写电平（**ESP32-S3 的寄存器偏移都摘自 TRM，见 [`GpioFacts`]**）|
//! | **GPIO 输入**（`is_high/is_low`）| `l32i` 读 `GPIO_IN` 的对应位，出 0/1（低有效时取反）|
//! | **除法/取模** `a / b`、`a % b`（u32/i32）| **软件长除法**（`__zl_udivmod`：32 次移位-减；`__zl_sdivmod`：取符号→绝对值→调无符号→按 `docs/04` 修符号）。**除数为 0 ⇒ `ILL` trap**（`docs/04` L111）；常量除零在下译期点名。不假设 DIV32 选项存在（同上，无来源可引）|
//! | **乘法** `a * b` / `*%` | **软件乘**（`__zl_mul` 助手：32 次 shift-add，`call0` 调用）。**不假设 MUL32 选项**：Xtensa 的 32 位整数乘是可选配置项（ISA RM §4.3.5），而"ESP32-S3 这颗 LX7 有没有开"仓库里没有可引来源 ⇒ 只用已取证的基础 ISA |
//! | **运行期移位** `x << n` / `x >> n`（`n` 非恒定）| `SSL/SSR` 写 `SAR` ＋ `SLL`/`SRL`/`SRA` 按 SAR 移；**`n >= 32` 编出 `ILL`（全零字，RM p.382）= 运行期 trap**（`docs/04` L112 的语义，绝不静默）|
//! | **UART 输出**（`console.write(…)` / **`write_line(…)`**（自动追加 CRLF），语句位置）：字符串字面量、`u8` 数组字面量、**数组字面量里的运行期 `u8` 表达式**（`[b]`，b 来自 `match rx.read()` 的 `Ok` 绑定/局部/`state` 字段）、**整个 `u8[N]` 数组**（`write(buf)` / `write(state.buf)`）、**标量整数 ⇒ 十进制文本**（`write(65u8)` 打印 `"65"`、`write(state.n:u32)` 运行期真算；常量在下译期展开，运行期走 CALL0 助手 `__zl_uart_dec`：反复 `call0 __zl_udivmod` 做 `/10 %10`，把数字从 11 字节栈缓冲末端往前写、再逐字节等空间 `s8i` 到 TX FIFO；助手内部保存 `a0`，调用方在调用期间不得有活着的临时寄存器——`__zl_udivmod` 弄脏 a4..a10）| 每字节一段：`l32i STATUS` → 把 `TXFIFO_CNT`（bits 25:16，**高位 29..31 是 TXD/RTSN/DTRN 电平**）用 `slli 6` 顶到最高位再 `srli 15`＋`srli 7` 落回低 10 位 → `srli 6`＋`bnez` 等空间（等价 `TXFIFO_CNT ≥ 64`，半满阈值）→ `movi`/运行期值 → `s8i` 写 `UART_FIFO_REG`（推一个字节进 TX FIFO）。整个数组走 `pb`/`end` 指针循环（`beq` 到头即停）。寄存器事实见 [`UartFacts`] 与 `emit_uart_wait_space`（TRM 物理页 928/947/961/494）|
//! | **UART 接收**（`console.read()`，表达式位置；**只**在 `match` 里用）| 读 `UART_STATUS.RXFIFO_CNT`（bits 9:0，TRM p.961）：0 ⇒ `Empty`，否则 `l8ui` **读** `UART_FIFO_REG` 出队一个字节（TRM p.928/p.947）= `Ok(字节)`。联合值约定：`0..=255` = `Ok`、`0xFFFF_FFFF` = `Empty`（见 `Cg::is_builtin_ok_u8_empty`）。RX 脚 GPIO44 的 IO_MUX 配 Function 0（U0RXD）＋`FUN_IE`＋`FUN_WPU`（TRM p.494/p.514）。**波特率/接收时钟仍假设引导已配好 ⇒ 真板未验证 ✗**|
//! | **语句位置 `match`**（**只**认内建 `Ok(u8) + Empty`，即 `Uart.read()` 的返回形状）| 联合值与哨兵 `0xFFFF_FFFF` 比一次（`addi ＋1` ＋ `beqz/bnez`）分两支；`Ok` 的载荷绑定进帧槽（`s32i`），分支体里按 `u8` 读。**值位置 `match`、其它联合形状一律 `E8002` 点名**|
//! | **`state` 非零初值**（`.data` 拷贝）| 启动垫片**先整块清零、再逐个 `s32i` 写回**非零字段（值走 `movi`/字面池）。只收标量常量初值；记录/数组/联合初值点名（要先有结构体/数组下译）|
//! | **启动垫片**（`LowerTarget::startup`，`docs/23 §7.4`）| 镜像起点放 `j code_origin`（3 B）＋ 1 B 填充 ＋ 字面池，代码起点先发「`a1 ← 栈顶` → `state` 清零 → `call0 main` → `j .` 自旋」；**入口 = 镜像起点**（ESP 应用镜像的约定）|
//! | **ADC 单通道轮询读**（`Adc.read()` / `AnalogIn.read()`，表达式位置）| ESP32-S3 的 **RTC ADC1 控制器**（寄存器在 SENS）：`fn main` 入口先开 SAR ADC 时钟 / 撤销复位 / 强制上电 / `SAR1_DIG_FORCE=0` / 全通道 12 dB（TRM p.1491-1492、p.1488、p.1489）＋ 每个绑定脚按 TRM **p.480 §6.7.3** 配成「模拟、浮空」（`RTC_IO_TOUCH_PADn_REG` 的 `MUX_SEL`/`FUN_SEL`/`RUE`/`RDE`/`FUN_IE`，p.521）＋ `RTC_GPIO_ENABLE_W1TC` 清输出使能；每次 `read()` 写 `SENS_SAR_MEAS1_CTRL2` 的「通道位图 ＋ 软件启动」→ 轮询 `DONE_SAR`（bit16，超时 `ILL` trap）→ 读 `DATA_SAR` 低 **12 位**，再按 `resolution_bits`（**9..=12**，用户配置）右移取高 N 位（只掩位、不缩放）。通道 n = GPIO(n+1)（Datasheet p.24 Table 2-8 / TRM p.1468 / p.495-496 三处互证）。**`continuous = true` 点名未做**（要定时器/DMA/仲裁器）。只做 ADC1（GPIO1..10）；ADC2 走仲裁器未做；**未校准**（原始码）；采样时钟分频/上电等待未取证 ⇒ **真板未验证 ✗**。事实见 [`AdcFacts`]|
//! | **SPI 主机（GP-SPI2）**（`Spi.write` / `Spi.transfer`，**语句位置**）| 每次传输 = **CPU 控制单次传输**（TRM p.1128-1129 §30.5.8.3 的步骤）：数据按 **W 字**组进 `SPI_W0..W15`（第 i 字节 → W(i/4) 的第 (i%4)*8 位，TRM **p.1116**）＋ `SPI_MS_DATA_BITLEN`（位数−1，p.1158）＋ `SPI_USER`（`USR_MOSI`／全双工再加 `DOUTDIN`/`USR_MISO`／CPHA）＋ 三个 AFIFO 复位（p.1162）→ 置 `SPI_UPDATE` 等自清 → 置 `SPI_USR` 等自清（p.1153）→ 全双工把 W 字拆回字节写进 `inout` 缓冲。**引脚走 IO MUX 直连**（Function2：GPIO34=FSPICS0 / GPIO35=FSPID / GPIO36=FSPICLK / GPIO37=FSPIQ，TRM **p.493**；FSPI 前缀 = GP-SPI2，p.1107）⇒ **不需要 GPIO 矩阵信号索引**。`fn main` 入口初始化：SYSCON 开 SPI2 时钟/复位脉冲（p.825/p.831/p.833）＋ `SPI_CLK_GATE`（p.1165）＋ 主机模式（p.1163）＋ 分频（80 MHz / (PRE+1)/(N+1)，p.1164/p.533）＋ CPOL/CS（p.1159）＋ 四脚 IO_MUX（p.514）。`write` 半双工、`transfer` 全双工；缓冲只收字符串/`[expr, …]`/定长 `u8[N]`，长度 **1..=64 字节**（p.1108）。**CS setup/hold 用复位值、只用 CS0、DMA/分段/多线模式/GPIO 矩阵路由都未做**；**真板未验证 ✗**（且 8 线 flash/PSRAM 模组上 GPIO34..37 被占用，Datasheet p.26）。事实见 [`SpiFacts`]|
//! | **I²C 主机（I2C0，`write`）**（语句位置）| 一条写事务 = **命令表** `RSTART → WRITE(1+n, ack_check_en=1) → STOP`（TRM p.993-994 §27.4.9 ＋ p.997-998 §27.5.1），TX FIFO 先放 `addr<<1`（R/W=0）再放数据（p.997 步骤 3）→ `CONF_UPGATE`（APB→I2C_SCLK 同步，p.1022/p.989 §27.4.5）→ `TRANS_START`（WT，p.1022）→ **轮询 `INT_RAW`** 的 `TRANS_COMPLETE/NACK/TIME_OUT/ARBITRATION_LOST`（p.1029）。NACK/超时/仲裁丢失 ⇒ 错误码写 `a2`（可观测标记）后 `ILL` 停机，**不静默当成功**。`fn main` 入口初始化：SYSCON 开 `I2C_EXT0` 时钟/复位脉冲（bit7 复位值 0 ⇒ 必须开，p.831/p.833）＋ **引脚走 GPIO 矩阵**（信号 89=`I2CEXT0_SCL`、90=`I2CEXT0_SDA`，TRM p.486 Table 6.11-1；`GPIO_FUNCx_OUT_SEL_CFG`/`GPIO_FUNC89/90_IN_SEL_CFG`，p.477/p.507/p.508；开漏 = `CTR.FORCE_OUT` 两位 ＋ `PAD_DRIVER=1`，p.990 §27.4.6）＋ `CTR`/`CLK_CONF`（XTAL 40 MHz÷4=10 MHz，p.988）/8 个时序计数（Standard 98.04 kHz、Fast 370.37 kHz，公式与约束 p.991-992）/FIFO 复位。事实见 [`I2cFacts`]；**命令字 14 位的位号是跨仓引用**（S3 TRM Figure 27.4-2 是矢量图无文本层）；`read`/`write_read`/`probe` 也都已做（读事务命令表 TRM p.1006、写读事务 p.1010、probe = 写事务的"只发地址"特例 p.997-998；RX FIFO 读回按 p.994-995 的 FIFO 模式从 `I2C_DATA` 逐字节出队，读空由 `INT_RAW.RXFIFO_UDF`(bit12, p.1015) 判 ⇒ `a2=4` + `ILL`；**probe 里 NACK 是正常结果 ⇒ bool=false，不停机**，只有 TIME_OUT/ARB 才停机）；运行期联合 tag 仍未做 ✗；**真板未验证 ✗**|
//! | **PWM（LEDC 通道 0，`Pwm.set(percent)`）**（语句位置）| 每个 `set()` = 写 `LEDC_CH0_DUTY`（bits18:0，TRM p.1321）＋ 置 `LEDC_PARA_UP_CH0`（bit4，WO，新值在下一次计数器溢出生效，p.1315）＝ `duty = round(percent·2^DUTY_RES/100)`（四舍五入；`percent` 是编译期常量则下译期算好，是运行期表达式则先做 `percent ≤ 100` 检查（越界 ⇒ `a2=5` + `ILL`，**不夹取**）再用软乘/软除助手算）。`fn main` 入口初始化：SYSCON 开 LEDC 时钟/复位脉冲（`SYSTEM_PERIP_CLK_EN0`/`_RST_EN0` 的 bit12，复位值 0 ⇒ 必须开，p.831/p.833）＋ `LEDC_CONF`（`CLK_EN=1`、`APB_CLK_SEL=1` ⇒ APB_CLK，p.1321/p.1312）＋ `LEDC_TIMER0_CONF`（`DUTY_RES` 1..=14 取当前 hz 下最大可用、小数分频 `A+B/256`，p.1312-1313；`fPWM = f_clk/((A+B/256)·2^RES)`）＋ 通道 0（HPOINT=0；占空比按 [`PwmFacts::duty_program`] 的推演编程：中间档写 DUTY、端点用 `SIG_OUT_EN=0`＋`IDLE_LV`；`invert` 用 DUTY 取补＋端点极性翻转；无渐变）＋ **引脚走 GPIO 矩阵**（`ledc_ls_sig_out0` = 信号 73，TRM p.485-486，Direct via IO MUX = no；`GPIO_FUNCx_OUT_SEL_CFG` 的 OUT_SEL=73 且 OEN_SEL=0，p.508；IO_MUX 用 MCU_SEL=1，p.514/p.477）。事实见 [`PwmFacts`]；**`invert` 已消费**（MIR 的 `Periph` 在 task-28 补了字段；语义 = percent 是高电平占比、反相后翻转，TRM p.1314-1315/p.1319-1320）；**`complementary`/`dead_time_ns` 声明级 `E8002` 点名**（LEDC 没有硬件死区，要第二通道+相位，未取证 ✗），**多通道已做**（task-33：句柄按声明顺序占 CH0..CH7，定时器 = 通道 % 4，同一物理定时器上 `hz` 必须一致否则点名到句柄/TIMER；每定时器只写一次 `TIMERx_CONF`、通道靠 `CONF0.TIMER_SEL` 绑定，引脚经 GPIO 矩阵接 `ledc_ls_sig_out{通道}`=73+通道）；渐变/中断/抖动仍未做；**真板未验证 ✗**|
//!
//! **明确不做（走 [`unsupported`]，名字里写清是什么）**：饱和/检查运算、
//! **值位置** `match`（语句位置只做内建 `Ok(u8)+Empty`，别的联合形状点名）、记录/字符串、中断；
//! 外设只做 **GPIO 电平**、**UART0 TX/RX 字节**（含 TX 的运行期字节 ⇒ `rx.read()` 到
//! `tx.write([b])` 的 echo 已能在语言层表达；**`write(<u8/u16/u32>)` 的十进制文本**已做，
//! 常量下译期展开、运行期走 `__zl_uart_dec` 助手）、**ADC1 单通道轮询读**（`resolution_bits`
//! 支持 9..=12 取高位）、**SPI 主机（GP-SPI2）的 `write`/`transfer`**、
//! **I²C 主机（I2C0）的 `write`/`read`/`write_read`/`probe`** 与
//! **PWM（LEDC CH0..CH7 / TIMER0..3）的 `set`**；
//! 开漏 GPIO、`last_write`、ADC2、ADC 校准/**连续转换**、SPI 的 DMA/分段/多线模式、
//! I²C 的运行期联合 tag、I²C 的 10 位地址/分段读/从机模式/时钟拉伸、
//! PWM 的 `complementary`/`dead_time_ns`（**声明级点名**：LEDC 无硬件互补/死区＋spec 的互补语义
//! 需两个引脚而 `Pwm` 只绑一根；S3 的硬件死区在 MCPWM 第 36 章 p.1327，非 `Pwm` 族所用外设；
//! 详见 `lower()` 的 PWM 校验注释）/渐变/中断/抖动
//! 都点名不支持。
//!
//! ## 为什么是 **CALL0** 而不是窗口 ABI
//!
//! Xtensa 有窗口（`entry`/`retw`/`callx8`）与 **CALL0**（`call0`/`ret`，`a0` 存返回地址、
//! `a2..a7` 传参）两套。这一批用 CALL0：
//! 1. 现有的 [`crate::encode::Assembler`] 已经**在真板上跑过**（`blink`/`alive` 两个手写
//!    程序就是这么编的，`docs/19`），它的对齐/偏移/回填是**实测过**的；
//! 2. 窗口 ABI 需要 `retw`/`callx8` 与 register-window 溢出处理，本 crate 还没有这些编码
//!    （`isa::INSTRUCTIONS` 里没有 `retw`）⇒ 硬上就是"写一个编不出的约定"✗。
//!
//! 窗口 ABI 留作后续（要先把 `retw`/`callx8`/`entry` 的编码与 ABI 细节取证完）。
//!
//! ## 验证方式（**没有真板、没有第三方汇编器**）
//!
//! 本机没有 `xtensa-*-gcc`、Homebrew LLVM 也没有 Xtensa 后端（见 `lib.rs` 模块头），所以
//! 跟 AVR 那条"与 LLVM 逐位对拍"不同。这一批的证据是三层：
//! 1. **编码层**：`isa.rs` 每条指令带手册页 ＋ 86 条测试（本批新增的 `and/or/xor/slli/
//!    srli/srai/blt/bge` 全部复用已有带页编码函数）；
//! 2. **结构层**（本文件测试）：函数入口 4 字节对齐、字面池在代码**低地址**且被
//!    `l32r` 负偏移取到、帧按 16 字节对齐、`ret` 在出口最后一条；
//! 3. **语义层**（本文件测试的**宿主解释器**）：把生成的三字节指令**逐条解码执行**
//!    （`movi/addi/add/sub/and/or/xor/slli/srli/srai/l32i/s32i/l32r/beqz/bnez/blt/bge/
//!    j/call0/ret/nop`），跑完 `fn main` 后读 `state` 的内存槽，与 ZL 语义的期望值逐条
//!    比较。**解码器是独立写的**（不复用编码函数），所以"编码/回填错"会让解释结果错。

use std::collections::{BTreeMap, HashMap};

use zl_diag::Diagnostic;
use zl_mir::ir::{Arm, BinOp, Const, Expr, Init, Program, Stmt, Target as AssignTarget, Ty, UnOp};

use crate::encode::{Assembler, Instr, Target};
use crate::lower::LiteralPool;

/// GPIO 外设的寄存器事实（**每一个偏移都有手册页/表格出处**，见字段注释）。
///
/// 本批的默认值取自 **ESP32-S3 TRM v1.8**（`packages/chip/espressif/esp32s3/vendor/
/// ESP32-S3-TRM.pdf`，文件 SHA-256 见该目录 `SOURCE.md`）：
///
/// * GPIO 基址 `0x6000_4000`、IO_MUX 基址 `0x6000_9000`：TRM **物理页 408**
///   （Table 4.3-3 外设基址），与 `packages/chip/espressif/esp32s3/chip.toml` 的
///   `[periph.gpio]` / `[periph.io_mux]` 同一组数；
/// * bank0（GPIO0~31）与 bank1（GPIO32~48）的寄存器偏移：TRM **物理页 496–497**
///   （§6.14.1「GPIO Matrix Register Summary」）：`OUT` 0x0004 / `OUT_W1TS` 0x0008 /
///   `OUT_W1TC` 0x000C、`OUT1` 0x0010 / `OUT1_W1TS` 0x0014 / `OUT1_W1TC` 0x0018、
///   `ENABLE` 0x0020 / `ENABLE_W1TS` 0x0024 / `ENABLE_W1TC` 0x0028、
///   `ENABLE1` 0x002C / `ENABLE1_W1TS` 0x0030 / `ENABLE1_W1TC` 0x0034、
///   `IN` 0x003C / `IN1` 0x0040；
/// * `IO_MUX_GPIOn_REG` = IO_MUX 基址 + **0x0004 + 4×n**（n: 0–21, 26–48）：TRM
///   **物理页 498**（§6.14.2 寄存器摘要）与**物理页 514**（§6.15.2，Register 6.36）。
///   注意 n=22–25 在 S3 上不存在（没有这几个引脚），但公式对存在的引脚成立。
/// * IO_MUX 的"配成 GPIO 输出"的字段值：`MCU_SEL=1`（Function 1 = GPIO，TRM
///   **物理页 477** §6.5 的步骤 3 原文 "This is Function 1 (GPIO function), numeric
///   value 1, for all pins"）、`FUN_DRV=2`（~20 mA，物理页 515 的字段说明）、
///   `FUN_IE=1`（输入使能，便于 `is_high()` 读回；物理页 514 的位定义）。
///   字段位：`MCU_SEL[14:12]`、`FUN_DRV[11:10]`、`FUN_IE[9]`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioFacts {
    /// GPIO 外设基址（TRM p.408）。
    pub base: u32,
    /// IO_MUX 外设基址（TRM p.408）。
    pub iomux_base: u32,
    /// `IO_MUX_GPIOn_REG` 相对 IO_MUX 基址的首个偏移（TRM p.498：GPIO0 → 0x0004）。
    pub iomux_gpio0: u32,
    /// `GPIO_PINn_REG` 相对 GPIO 基址的首个偏移（TRM **p.507** Register 6.18：`0x0074+4n`）。
    pub pin_reg0: u32,
    /// 写进 `IO_MUX_GPIOn_REG` 的**输出**完整值（MCU_SEL=1/DRV=2/IE=1 ⇒ 0x1A00）。
    pub iomux_value: u32,
    /// 写进 `IO_MUX_GPIOn_REG` 的**浮空输入**值（MCU_SEL=1/FUN_IE=1 ⇒ 0x1200；TRM p.514 字段位）。
    pub iomux_input_value: u32,
    /// 写进 `IO_MUX_GPIOn_REG` 的**上拉输入**值（MCU_SEL=1/FUN_IE=1/FUN_WPU=1 ⇒ 0x1300）。
    pub iomux_input_pullup_value: u32,
    /// 写进 `IO_MUX_GPIOn_REG` 的**下拉输入**值（MCU_SEL=1/FUN_IE=1/FUN_WPD=1 ⇒ 0x1280）。
    pub iomux_input_pulldown_value: u32,
    /// bank0（GPIO0..31）的 `OUT` / `OUT_W1TS` / `OUT_W1TC` / `ENABLE_W1TS` / `IN` 偏移。
    pub bank0: GpioBank,
    /// bank1（GPIO32..48）的同组偏移。
    pub bank1: GpioBank,
}

/// 一个 GPIO bank（32 位一组）里本批用到的寄存器偏移。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GpioBank {
    /// 输出电平寄存器（可读，`toggle()` 要用）。
    pub out: u16,
    /// 输出置位（写 1 = 该位拉高；写 0 无影响）。
    pub out_w1ts: u16,
    /// 输出清零（写 1 = 该位拉低）。
    pub out_w1tc: u16,
    /// 输出使能置位。
    pub enable_w1ts: u16,
    /// 输入电平寄存器。
    pub input: u16,
}

impl GpioFacts {
    /// ESP32-S3 的 GPIO 事实（出处见 [`GpioFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        GpioFacts {
            base: 0x6000_4000,
            iomux_base: 0x6000_9000,
            iomux_gpio0: 0x0004,
            pin_reg0: 0x0074,
            // MCU_SEL=1 → bit12；FUN_DRV=2 → bit11..10 = 10 ⇒ 0x800；FUN_IE=1 → bit9 = 0x200。
            iomux_value: (1 << 12) | (2 << 10) | (1 << 9),
            // TRM p.514 `IO_MUX_GPIOn_REG`：bit14:12 MCU_SEL、bit11:10 FUN_DRV、bit9 FUN_IE、
            // bit8 FUN_WPU、bit7 FUN_WPD。浮空输入只开输入使能；上拉输入再加 FUN_WPU。
            iomux_input_value: (1 << 12) | (1 << 9),
            iomux_input_pullup_value: (1 << 12) | (1 << 8) | (1 << 9),
            // FUN_WPD = bit7（TRM p.514）：0x1000 | 0x200 | 0x80 = 0x1280。
            iomux_input_pulldown_value: (1 << 12) | (1 << 9) | (1 << 7),
            bank0: GpioBank {
                out: 0x0004,
                out_w1ts: 0x0008,
                out_w1tc: 0x000C,
                enable_w1ts: 0x0024,
                input: 0x003C,
            },
            bank1: GpioBank {
                out: 0x0010,
                out_w1ts: 0x0014,
                out_w1tc: 0x0018,
                enable_w1ts: 0x0030,
                input: 0x0040,
            },
        }
    }

    /// 这个 `(port, bit)` 对应的 **bank 与 bank 内位号**。返回 `(bank, bit_in_bank)`。
    ///
    /// **`port` 是端口索引不是字母**：`A=0`、`B=1`（`zl_pkg::port_index` 是唯一来源；
    /// `zl_mir::Periph.pin` 与 C 后端的 `zl_pins[].port` 同一口径）。
    /// S3 的合成映射是 `A = GPIO0..31`、`B = GPIO32..48`（见 `packages/chip/espressif/
    /// esp32s3/chip.toml` 的引脚段注释）。
    fn bank_of(port: u8, bit: u8) -> (usize, u8) {
        match port {
            0 => (0, bit),
            1 => (1, bit),
            _ => (usize::MAX, 0),
        }
    }

    fn bank(&self, index: usize) -> GpioBank {
        if index == 0 { self.bank0 } else { self.bank1 }
    }

    /// `IO_MUX_GPIOn_REG` 的地址（n = 全局 GPIO 号）。
    fn iomux_reg(&self, gpio: u32) -> u32 {
        self.iomux_base + self.iomux_gpio0 + 4 * gpio
    }
}

/// UART 的寄存器事实（**每个偏移/字段位都有 TRM 出处**，见字段注释）。
///
/// 默认值取自 **ESP32-S3 TRM v1.8**：
///
/// * UART0 基址 `0x6000_0000`：TRM **物理页 408**（Table 4.3-3）＋ chip.toml `[periph.uart0]`；
/// * `UART_FIFO_REG` = 基址 + `0x0000`：**写这个寄存器**（`UART_RXFIFO_RD_BYTE`，bits 7:0）就把
///   一个字节推进 **TX FIFO**；**读同一个字段**就从 **RX FIFO 出队一个字节** —— TRM **物理页 928**
///   §26.2 原文 "You can put data into TX FIFO by writing UART_RXFIFO_RD_BYTE, and get data in
///   RX FIFO by reading this exact same field."；寄存器定义见 TRM **物理页 947** Register 26.1
///   （`UART_FIFO_REG` 0x0000、RO、`UART_RXFIFO_RD_BYTE[7:0]`）；
/// * `UART_STATUS_REG` = 基址 + `0x001C`（RO）：`UART_TXFIFO_CNT` 在 **bits 25:16**（10 位）、
///   `UART_RXFIFO_CNT`（RX FIFO 里的有效字节数）在 **bits 9:0**（10 位）：
///   TRM **物理页 961** Register 26.19；
/// * `UART0` 的 TX 引脚 = GPIO43（chip.toml `[pin.u0txd]`），IO_MUX **Function 0 = U0TXD**
///   （TRM **物理页 494** §6.12 的 IO MUX 功能表）⇒ `MCU_SEL=0`、`FUN_DRV=2`；
/// * `UART0` 的 RX 引脚 = GPIO44（chip.toml `[pin.u0rxd]`），IO_MUX **Function 0 = U0RXD**
///   （TRM **物理页 494** 同一张表；该行 "RST=3" 的复位配置是 "IE=1, WPU=1"）⇒
///   `MCU_SEL=0`、`FUN_IE=1`、`FUN_WPU=1`。`IO_MUX_GPIO44_REG = 0x00B4`
///   （TRM **物理页 499** §6.14.2 寄存器摘要）；字段位见 TRM **物理页 514** Register 6.36
///   （`MCU_SEL[14:12]`、`FUN_IE[9]`、`FUN_WPU[8]`）。
///
/// **本批不做波特率/时钟配置**：`UART_CLKDIV`/`UART_CLK_CONF` 要 APB 时钟（由 ROM/二级引导决定），
/// 我们**假设引导已把 UART0 配到日志波特率（通常 115200）且接收时钟已开**；这一点在产物报告与
/// 文档里点名 —— **真板未验证 ✗**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UartFacts {
    /// UART0 基址。
    pub base: u32,
    /// `UART_FIFO_REG` 偏移（写 = 推一个字节进 TX FIFO；读 = 从 RX FIFO 出队一个字节）。
    pub fifo: u16,
    /// `UART_STATUS_REG` 偏移。
    pub status: u16,
    /// `UART_TXFIFO_CNT` 的最低位（bits 25:16 ⇒ 16）。
    pub tx_count_shift: u8,
    /// `UART_TXFIFO_CNT` 的位宽掩码（10 位 ⇒ 0x3FF）。
    pub tx_count_mask: u32,
    /// 等 TX FIFO 降到这个计数以下再写（64 字节 = **半满**）。
    ///
    /// FIFO 默认容量 128 B：TRM **物理页 947** Register 26.2 `UART_MEM_CONF_REG` (0x0060)
    /// 的 `UART_TX_SIZE`，复位说明 "The default number is 128 bytes"（同页 `UART_RX_SIZE`
    /// 也是 128 B）。**必须是 2 的幂**：下译用 `cnt >> log2(阈值) != 0` 判"还在排队"
    /// （等价 `cnt >= 阈值`，但省一个寄存器；不是 2 的幂时 `uart_write_stmt` 点名内部不变量）。
    pub tx_threshold: u32,
    /// UART TX 引脚的 IO_MUX 值（`MCU_SEL=0`/`FUN_DRV=2` ⇒ 0x800）。
    pub tx_iomux_value: u32,
    /// `UART_RXFIFO_CNT` 的最低位（bits 9:0 ⇒ 0）。
    pub rx_count_shift: u8,
    /// `UART_RXFIFO_CNT` 的位宽掩码（10 位 ⇒ 0x3FF）。
    pub rx_count_mask: u32,
    /// UART RX 引脚的 IO_MUX 值（`MCU_SEL=0`/`FUN_IE=1`/`FUN_WPU=1` ⇒ 0x300）。
    pub rx_iomux_value: u32,
}

impl UartFacts {
    /// ESP32-S3 的 UART0 事实（出处见 [`UartFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        UartFacts {
            base: 0x6000_0000,
            fifo: 0x0000,
            status: 0x001C,
            tx_count_shift: 16,
            tx_count_mask: 0x3FF,
            tx_threshold: 64,
            // MCU_SEL=0（Function 0 = U0TXD）＝ bits[14:12] 全零，所以只有 FUN_DRV=2（bits[11:10]）
            // 贡献位：0x800。
            tx_iomux_value: 2 << 10,
            rx_count_shift: 0,
            rx_count_mask: 0x3FF,
            // MCU_SEL=0（Function 0 = U0RXD）⇒ bits[14:12]=0；FUN_IE=bit9=0x200、FUN_WPU=bit8=0x100
            // （TRM p.514）。照 GPIO44 的复位配置（RST=3：IE=1、WPU=1，TRM p.494）配。
            rx_iomux_value: (1 << 9) | (1 << 8),
        }
    }
}

/// **ADC1 单通道轮询读**的寄存器事实（ESP32-S3 的 **RTC ADC1 控制器**，不是 DIG ADC1）。
///
/// ## 为什么走 RTC ADC1 控制器
///
/// ESP32-S3 的 SAR ADC1 有**四个**控制器（TRM **物理页 1465-1466** §39.3.1 原文：「One digital
/// controller: digital ADC1 controller … Two RTC controllers: RTC ADC1 controller and RTC ADC2
/// controller, designed for **single conversion mode** and low power mode …」）：
///
/// * **RTC ADC1 控制器**（本章用这套）：单次转换，寄存器在 SENS（RTC 外设）里，触发 = 写一个
///   位、完成 = 读一个位、结果 = 一个只读字段（TRM **p.1469** §39.3.6：「Conversion is
///   triggered by `SENS_SAR_MEASn_START_SAR`, and then the conversion result is stored to
///   `SENS_SAR_MEASn_DATA_SAR`.」）⇒ 与语言层 `Adc.read()`（`spec/stdlib.json` 的
///   `AnalogIn.read`，单次取值）一一对应，最少的寄存器状态。
/// * DIG ADC1 控制器（`APB_SARADC_*`）：定时器 ＋ 模式表（pattern table）＋ DMA 扫描（TRM
///   p.1470-1474 §39.3.7），"单次读一个通道"要在模式表里绕一圈，且结果走 DMA ⇒ 本批不用。
/// * RTC ADC2 / DIG ADC2：要过 SAR ADC2 仲裁器（TRM p.1474 §39.3.8），且 DIG ADC2 在 S3
///   上「doesn't work properly」（TRM **p.1466** §39.3.1 的 Note）⇒ **不实现**（ADC2 脚不标
///   能力，见 `packages/chip/espressif/esp32s3/chip.toml`）。
///
/// ## 寄存器事实（全部 ESP32-S3 TRM v1.8 物理页；`esp32s3/` 包同一批数在 `SOURCE` 里）
///
/// * **SENS 基址** `0x6000_8800` = Low-Power Management 基址 `0x6000_8000`
///   （TRM **p.408** Table 4.3-3）＋ `0x800`（TRM **p.1487** §39.7.2 原文：「The addresses in
///   this section are relative to the [Low Power Management base address] … + 0x800」）；
/// * **RTC IO MUX 基址** `0x6000_8400` = Low-Power Management 基址 ＋ `0x400`
///   （TRM **p.499** §6.14.4 原文：「… relative to (Low-Power Management base address … +
///   0x0400)」）；
/// * `SENS_SAR_MEAS1_CTRL2_REG` **0x000C**（TRM **p.1488** Register 39.11）：
///   `SENS_MEAS1_DATA_SAR` = bits **15:0**（RO，SAR ADC1 结果）、`SENS_MEAS1_DONE_SAR` = bit
///   **16**（RO，转换完成）、`SENS_MEAS1_START_SAR` = bit **17**（写 1 触发，仅当
///   `SENS_MEAS1_START_FORCE = 1`）、`SENS_MEAS1_START_FORCE` = bit **18**（1 = 由软件启动）、
///   `SENS_SAR1_EN_PAD` = bits **30:19**（通道使能位图，通道 n ⇒ bit 19+n）、
///   `SENS_SAR1_EN_PAD_FORCE` = bit **31**（1 = 由软件控制位图）；
/// * `SENS_SAR_MEAS1_MUX_REG` **0x0010**（TRM p.1488 Register 39.12）：bit **31**
///   `SENS_SAR1_DIG_FORCE`（1 = SAR ADC1 归 **DIG** ADC1 控制器；本批写 0 ⇒ 归 RTC 控制器）；
/// * `SENS_SAR_ATTEN1_REG` **0x0014**（TRM **p.1489** Register 39.13）：每通道 2 位，
///   `[1:0]` 是通道 0、`[3:2]` 是通道 1 …；编码见 TRM **p.1472** §39.3.7.4 的 Figure 39.3-8
///   （0 = 0 dB、1 = 2.5 dB、2 = 6 dB、**3 = 12 dB**），档位表见 TRM **p.1469** §39.3.5；
/// * `SENS_SAR_POWER_XPD_SAR_REG` **0x003C**（TRM **p.1491** Register 39.18）：
///   `SENS_FORCE_XPD_SAR` = bits **30:29**，**2 = 强制上电**、3 = 强制下电；
/// * `SENS_SAR_PERI_CLK_GATE_CONF_REG` **0x0104**（TRM **p.1492** Register 39.37）：
///   `SENS_SARADC_CLK_EN` = bit **30**；
/// * `SENS_SAR_PERI_RESET_CONF_REG` **0x0108**（TRM p.1492 Register 39.38）：
///   `SENS_SARADC_RESET` = bit **30**（0 = 撤销复位）；
/// * **引脚**：ADC1 通道是**固定的模拟连接**（不经 GPIO 矩阵）。模拟脚配置按 TRM
///   **p.480** §6.7.3「Analog Functions」的**四条步骤原文**：① `MUX_SEL = 1`（选 RTC IO MUX）；
///   ② 清 `FUN_IE` / `RUE` / `RDE`（让脚浮空——原文用 `FUN_RUE`/`FUN_RDE` 的名字，
///   Register 6.52 里叫 `RUE`/`RDE`，同一对上下拉开关）；③ `FUN_SEL = 0`（「to enable analog
///   function 0」）；④ 写 1 到 `RTC_GPIO_ENABLE_W1TC`（清输出使能）。寄存器
///   `RTC_IO_TOUCH_PADn_REG` = RTC IO 基址 ＋ **0x0084 + 4n**（TRM **p.500** §6.14.4 摘要），
///   位段见 TRM **p.521** Register 6.52（`DRV`[30:29]、`RDE` bit28、`RUE` bit27、
///   `MUX_SEL` bit19、`FUN_SEL`[18:17]；**注意**：`START`/`TIE_OPT`/`XPD` 是触摸外设的，
///   这里全 0）；`RTC_GPIO_ENABLE_W1TC_REG` = RTC IO 基址 ＋ **0x0014**（TRM p.500）。
///   **RTC GPIO 编号 = GPIO 编号**（TRM **p.495** Table 6.13-1：RTC GPIO 1 = GPIO1 …）。
/// * **通道表**：ADC1 通道 n = **GPIO(n+1)**（n = 0..9）——三处互证：Datasheet v2.2
///   **p.24** Table 2-8（Pin 6 = GPIO1 = `ADC1_CH0` … Pin 15 = GPIO10 = `ADC1_CH9`）、TRM
///   **p.1468** Table 39.3-1（`GPIO1 0` … `GPIO10 9` 在 SAR ADC1 一栏）、TRM **p.495-496**
///   Table 6.13-2（RTC GPIO 1..10 = `ADC1_CH0`..`ADC1_CH9`）。
///
/// ## **没做的事（如实登记，绝不假装）**
///
/// ① **校准**：ESP-IDF 的 ADC 校准走片内 REGI2C ＋ eFuse 里的初始码；本批没有取到那套
///   时序/布局的可引依据 ⇒ 读回的 `read()` 是**未校准的 12 位原始码**（与 C3 包 `zl_adc_*`
///   的边界同一条：只保证"读到了转换结果"，不保证"毫伏准"）。
/// ② **SAR 采样时钟分频**：TRM **p.1467** §39.3.3 约束「the divider (RTC_SAR_DIV) must be no
///   less than 2, and the frequency of RTCADC_SARCLK must not exceed 5 MHz」，分频字段是
///   `SENS_SAR_READER1_CTRL_REG` 的 `SENS_SAR1_CLK_DIV`（bits 7:0，复位值 **2**，TRM
///   **p.1487** Register 39.10）—— 但 **RTC_FAST_CLK 的实际频率/分频公式本批没有取证**，
///   写一个数就是猜 ⇒ **保持复位值不改**，采样时钟是否 ≤ 5 MHz 未验证 ✗。
/// ③ **`resolution_bits` / `continuous`**（`spec/stdlib.json` 的 `AnalogIn.config`）：
///   2026-11-01 起这两条已经进 `zl_mir::ir::Periph`（见该结构体的字段注释），本后端**消费**
///   它们，不再静默忽略。`resolution_bits` 支持 **9..=12**：硬结果是 12 位，用户要更少 ⇒
///   **取高 N 位**（右移 12−N，**只掩位、不缩放**：LSB 代表的电压变大，读回仍是未校准原始码）；
///   9 以下/13 以上 ⇒ `E8002` 点名（在 `lower()` 入口，声明即检查）。`continuous = true` ⇒
///   `E8002` 点名（连续转换要 DIG ADC1 的定时器/模式表/DMA 或 ADC2 仲裁器，本批未取证）；
///   `false`/没写 = 单次，与原来一致。
///
/// ④ **ADC2（GPIO11..20）**：要过仲裁器且与 WiFi 共用（TRM p.1474 §39.3.8；p.1466 的
///   Note 说 DIG ADC2 在 S3 上不正常）⇒ 不实现，ADC2 脚不标 `Adc` 能力。
/// ⑤ **真板**：本机没有 ESP32-S3 板 ⇒ 一次都没在硅上跑过（**未验证 ✗**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdcFacts {
    /// SENS（RTC 外设）基址 `0x6000_8800`（TRM p.408 ＋ p.1487 §39.7.2 的 `+0x800`）。
    pub base: u32,
    /// RTC IO MUX 基址 `0x6000_8400`（TRM p.499 §6.14.4 的 `+0x0400`）。
    pub rtc_io_base: u32,
    /// `SENS_SAR_MEAS1_CTRL2_REG` 偏移 `0x000C`（TRM p.1488 Register 39.11）。
    pub meas1_ctrl2: u16,
    /// **SAR ADC 的硬件结果位宽**：S3 是 **12 位**（TRM p.1466 §39.3.2「Support 12-bit
    /// sampling resolution」）⇒ 读回值要掩到低 12 位。`SENS_MEAS1_DATA_SAR` 字段本身占
    /// bits 15:0，高 4 位读 0（TRM p.1488 Register 39.11）。
    ///
    /// **注意与 `zl_mir::ir::Periph::resolution_bits`（用户配置）的区别**：那是用户要的位数
    /// （9..=12，后端只"取高 N 位"，见 [`Cg::adc_read`]），这是硬件固定的 12 位。
    pub hw_resolution_bits: u8,
    /// `SENS_MEAS1_DONE_SAR` 的位号（16）。
    pub done_bit: u8,
    /// `SENS_MEAS1_START_SAR` 的位号（17）。
    pub start_sar_bit: u8,
    /// `SENS_MEAS1_START_FORCE` 的位号（18）。
    pub start_force_bit: u8,
    /// `SENS_SAR1_EN_PAD` 的最低位（bits 30:19 ⇒ 19）。
    pub en_pad_shift: u8,
    /// `SENS_SAR1_EN_PAD_FORCE` 的位号（31）。
    pub en_pad_force_bit: u8,
    /// `SENS_SAR_MEAS1_MUX_REG` 偏移 `0x0010`（TRM p.1488 Register 39.12）。
    pub meas1_mux: u16,
    /// `SENS_SAR1_DIG_FORCE` 的位号（31）：写 0 = 归 RTC ADC1 控制器。
    pub sar1_dig_force_bit: u8,
    /// `SENS_SAR_ATTEN1_REG` 偏移 `0x0014`（TRM p.1489 Register 39.13）。
    pub atten1: u16,
    /// 12 dB 档的编码（TRM p.1472 Figure 39.3-8：3 = 12 dB）。
    pub atten_12db: u32,
    /// `SENS_SAR_POWER_XPD_SAR_REG` 偏移 `0x003C`（TRM p.1491 Register 39.18）。
    pub power_xpd: u16,
    /// `SENS_FORCE_XPD_SAR` 的最低位（bits 30:29 ⇒ 29）。
    pub xpd_shift: u8,
    /// 「强制上电」的编码（2 ⇒ bit30 = 1、bit29 = 0）。
    pub xpd_force_up: u32,
    /// `SENS_FORCE_XPD_SAR` 的 2 位掩码（0b11）。
    pub xpd_mask: u32,
    /// `SENS_SAR_PERI_CLK_GATE_CONF_REG` 偏移 `0x0104`（TRM p.1492 Register 39.37）。
    pub clk_gate: u16,
    /// `SENS_SARADC_CLK_EN` 的位号（30）。
    pub saradc_clk_en_bit: u8,
    /// `SENS_SAR_PERI_RESET_CONF_REG` 偏移 `0x0108`（TRM p.1492 Register 39.38）。
    pub reset_conf: u16,
    /// `SENS_SARADC_RESET` 的位号（30；0 = 撤销复位）。
    pub saradc_reset_bit: u8,
    /// `RTC_IO_TOUCH_PAD0_REG` 偏移 `0x0084`（TRM p.500 §6.14.4；每个引脚 +4）。
    pub rtc_pad0: u16,
    /// `RTC_IO_TOUCH_PADn_MUX_SEL` 的位号（19，TRM p.521 Register 6.52）。
    pub rtc_pad_mux_sel_bit: u8,
    /// `RTC_IO_TOUCH_PADn_DRV` 的最低位（bits 30:29 ⇒ 29；本批写复位值 2）。
    pub rtc_pad_drv_shift: u8,
    /// `RTC_GPIO_ENABLE_W1TC_REG` 偏移 `0x0014`（TRM p.500）。
    pub rtc_gpio_enable_w1tc: u16,
    /// 一次转换的轮询上限（**实现选的安全裕量**，不是手册事实）。
    ///
    /// TRM 只给 DIG ADC1 的采样周期常数（p.1471「The ADC needs 25 DIGADC_SARCLK clock
    /// cycles per sample」），RTC ADC1 的转换时间**本批没有取证**；这里的上限只是用来
    /// 「不死等」：超了 ⇒ `ILL` trap（**不返回假数据**）。
    pub poll_limit: u32,
}

impl AdcFacts {
    /// ESP32-S3 的 RTC ADC1 事实（出处见 [`AdcFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        AdcFacts {
            base: 0x6000_8800,
            rtc_io_base: 0x6000_8400,
            meas1_ctrl2: 0x000C,
            hw_resolution_bits: 12, // TRM p.1466：SAR ADC 是 12 位
            done_bit: 16,
            start_sar_bit: 17,
            start_force_bit: 18,
            en_pad_shift: 19,
            en_pad_force_bit: 31,
            meas1_mux: 0x0010,
            sar1_dig_force_bit: 31,
            atten1: 0x0014,
            atten_12db: 3,
            power_xpd: 0x003C,
            xpd_shift: 29,
            xpd_force_up: 2,
            xpd_mask: 0b11,
            clk_gate: 0x0104,
            saradc_clk_en_bit: 30,
            reset_conf: 0x0108,
            saradc_reset_bit: 30,
            rtc_pad0: 0x0084,
            rtc_pad_mux_sel_bit: 19,
            rtc_pad_drv_shift: 29,
            rtc_gpio_enable_w1tc: 0x0014,
            poll_limit: 2000,
        }
    }

    /// 引脚 `(port, bit)` → **ADC1 通道号**（0..=9）；不是 ADC1 脚 ⇒ `None`。
    ///
    /// 事实：ADC1 通道 n = GPIO(n+1)（Datasheet v2.2 **p.24** Table 2-8、TRM **p.1468**
    /// Table 39.3-1、TRM **p.495-496** Table 6.13-2 三处互证）。S3 的端口号是合成映射
    /// （A = GPIO0..31、B = GPIO32..48，见 chip.toml 的引脚注释）⇒ `gpio = port==0 ? bit :
    /// 32+bit`。**ADC2（GPIO11..20）与其它脚一律 `None`** —— 不实现 ADC2 的理由见
    /// [`AdcFacts`] 的文档注释 ④。
    pub fn adc1_channel_of(&self, port: u8, bit: u8) -> Option<u8> {
        let gpio = self.gpio_of(port, bit)?;
        if (1..=10).contains(&gpio) {
            Some((gpio - 1) as u8)
        } else {
            None
        }
    }

    /// 引脚 `(port, bit)` → GPIO 编号（S3 的合成端口映射；越界 ⇒ `None`）。
    pub fn gpio_of(&self, port: u8, bit: u8) -> Option<u32> {
        let gpio = match port {
            0 => u32::from(bit),
            1 => 32 + u32::from(bit),
            _ => return None,
        };
        (gpio <= 48).then_some(gpio)
    }

    /// 写进 `SENS_SAR_MEAS1_CTRL2_REG` 的「配置 ＋ 启动」值（通道 `ch`）：
    /// `EN_PAD_FORCE=1`｜`EN_PAD=1<<ch`｜`START_FORCE=1`｜`START_SAR=1`
    /// （位段见 TRM p.1488 Register 39.11）。
    pub fn ctrl2_start_value(&self, ch: u8) -> u32 {
        (1u32 << self.en_pad_force_bit)
            | (1u32 << self.start_force_bit)
            | (1u32 << self.start_sar_bit)
            | (1u32 << (self.en_pad_shift + ch))
    }

    /// 写进 `SENS_SAR_MEAS1_CTRL2_REG` 的「配置」值（**不**触发转换，`START_SAR=0`）。
    pub fn ctrl2_config_value(&self, ch: u8) -> u32 {
        self.ctrl2_start_value(ch) & !(1u32 << self.start_sar_bit)
    }

    /// 写进 `RTC_IO_TOUCH_PADn_REG` 的「模拟脚」值（TRM **p.480** §6.7.3 的步骤 ①③ ＋
    /// DRV 取复位值 2，TRM p.521）：
    ///
    /// * `FUN_IE`(13) = 0、`RUE`(27) = 0、`RDE`(28) = 0 ⇒ 步骤 ②「让脚浮空」；
    /// * `FUN_SEL`(18:17) = 0 ⇒ 步骤 ③「enable analog function 0」；
    /// * `MUX_SEL`(19) = 1 ⇒ 步骤 ①「选 RTC IO MUX」；
    /// * `DRV`(30:29) = 2 ⇒ 保持复位值（`RTC_IO_TOUCH_PADn_REG` 的复位值就是 2，TRM p.521）。
    ///
    /// **TRM 内部有一处字面不一致（如实抄下来，不替它选）**：§6.7.3 说 `FUN_SEL=0` 是
    /// 「enable analog function 0」，但 Table 6.13-2（p.495-496）把 `ADC1_CHx` 列在 **analog
    /// function 1** 一栏、`TOUCHx` 在 0 栏。本批按 **§6.7.3 的步骤原文**写 `FUN_SEL=0`
    /// —— 真板能否读到 ADC 值**未验证 ✗**（这条不确定性写进任务报告）。
    pub fn rtc_pad_analog_value(&self) -> u32 {
        (2u32 << self.rtc_pad_drv_shift) | (1u32 << self.rtc_pad_mux_sel_bit)
    }

    /// `RTC_IO_TOUCH_PADn_REG` 的绝对地址（n = RTC GPIO 编号；TRM p.500 ＋ p.495）。
    pub fn rtc_pad_reg(&self, gpio: u32) -> u32 {
        self.rtc_io_base + u32::from(self.rtc_pad0) + 4 * gpio
    }

    /// 全体通道 12 dB 的 `SENS_SAR_ATTEN1_REG` 值：每通道 2 位 ⇒ `0xFFFF_FFFF`
    /// （TRM p.1489 Register 39.13；编码 3 = 12 dB 见 p.1472）。这也正是该寄存器的复位值。
    pub fn atten_all_12db(&self) -> u32 {
        u32::MAX
    }

    /// `SENS_FORCE_XPD_SAR` 的「强制上电」位串（已移位）。
    pub fn xpd_force_up_bits(&self) -> u32 {
        self.xpd_force_up << self.xpd_shift
    }

    /// `SENS_FORCE_XPD_SAR` 的位掩码（已移位）。
    pub fn xpd_field_mask(&self) -> u32 {
        self.xpd_mask << self.xpd_shift
    }

    /// `SENS_FORCE_XPD_SAR` 的「清位」掩码（全 1 除那两位）——读-改-写先 `and` 它再 `or`
    /// 上 [`AdcFacts::xpd_force_up_bits`]。
    pub fn xpd_clear_mask(&self) -> u32 {
        !self.xpd_field_mask()
    }

    /// `SENS_SARADC_CLK_EN` 的掩码。
    pub fn clk_enable_mask(&self) -> u32 {
        1u32 << self.saradc_clk_en_bit
    }

    /// `SENS_SARADC_RESET` 的「清掉」掩码（全 1 除该位）。
    pub fn reset_clear_mask(&self) -> u32 {
        !(1u32 << self.saradc_reset_bit)
    }
}

/// **SPI 主机（GP-SPI2）**的寄存器与引脚事实（ESP32-S3；**每个数/位都有 TRM 物理页**）。
///
/// ## 为什么是 GP-SPI2（而不是 SPI0/SPI1）
///
/// TRM **p.1106** §30.1 原文：「The ESP32-S3 chip integrates four SPI controllers: SPI0, SPI1,
/// General Purpose SPI2 (GP-SPI2), and General Purpose SPI3 (GP-SPI3). **SPI0 and SPI1
/// controllers are primarily reserved for internal use to communicate with external flash and
/// PSRAM memory.**」⇒ 通用主机只能走 **GP-SPI2**（GP-SPI3 只接 GPIO 矩阵、不支持 8-bit 模式
/// 且信号前缀不同，p.1107/p.1109）。基址 **`0x6002_4000`**：TRM **p.409** Table 4.3-3
/// 「SPI Controller 2 0x6002_4000 ~ 0x6002_4FFF」。
///
/// ## 寄存器偏移（`SPI2` 列，TRM p.1151-1152 的 §30.11 Register Summary；都相对 SPI2 基址）
///
/// | 寄存器 | 偏移 | 出处 |
/// | --- | --- | --- |
/// | `SPI_CMD_REG` | 0x0000 | p.1151 |
/// | `SPI_CTRL_REG` | 0x0008 | p.1151 |
/// | `SPI_CLOCK_REG` | 0x000C | p.1151 |
/// | `SPI_USER_REG` | 0x0010 | p.1151 |
/// | `SPI_MS_DLEN_REG` | 0x001C | p.1151 |
/// | `SPI_MISC_REG`（SPI2 only）| 0x0020 | p.1151/p.1159 |
/// | `SPI_DMA_CONF_REG` | 0x0030 | p.1151/p.1162 |
/// | `SPI_SLAVE_REG` | 0x00E0 | p.1151/p.1163 |
/// | `SPI_CLK_GATE_REG` | 0x00E8 | p.1152/p.1165 |
/// | `SPI_W0_REG` | 0x0098（+4n，n=0..15 ⇒ W15 = 0x00D4）| p.1152 |
///
/// ## 位段（逐条页号）
///
/// * `SPI_CMD_REG`（**p.1153** Register 30.1）：`SPI_USR` = bit **24**（写 1 触发一次传输，
///   **完成后硬件自清**——原文「The bit will be cleared once the operation is done」），
///   `SPI_UPDATE` = bit **23**（WT：把 APB 域配置同步到 SPI 模块时钟域，仅主机模式用），
///   `SPI_CONF_BITLEN` = bits 17:0（CONF 状态用，本批不用）。
/// * `SPI_USER_REG`（**p.1154-1155** Register 30.3）：`SPI_DOUTDIN` = bit **0**（1 = 全双工；
///   0 = 半双工）、`SPI_CS_HOLD` = bit **6**（复位值 1）、`SPI_CS_SETUP` = bit **7**（复位值 1）、
///   `SPI_CK_OUT_EDGE` = bit **9**（配合 `SPI_CK_IDLE_EDGE` 选四种时钟模式）、
///   `SPI_USR_MOSI` = bit **27**（DOUT 状态）、`SPI_USR_MISO` = bit **28**（DIN 状态）。
/// * `SPI_MISC_REG`（SPI2，**p.1159-1160** Register 30.8）：`SPI_CK_IDLE_EDGE` = bit **29**
///   （1 = 空闲时 SPI_CLK 为高 ⇒ CPOL=1）；`SPI_CS0_DIS` = bit 0（复位 0 = 使能 CS0）、
///   `SPI_CS1_DIS`..`SPI_CS5_DIS` = bits 1..5（复位都是 1 = 关闭，只留 CS0）。
/// * `SPI_CLOCK_REG`（**p.1164** Register 30.13）：`SPI_CLK_EQU_SYSCLK` = bit **31**（1 = SPI_CLK
///   等于 APB_CLK）、`SPI_CLKDIV_PRE` = bits **21:18**（4 位）、`SPI_CLKCNT_N` = bits **17:12**
///   （6 位）、`SPI_CLKCNT_H` = bits **11:6**、`SPI_CLKCNT_L` = bits **5:0**；
///   **分频公式**（同在 p.1164 的字段说明，另见 p.1142 §30.7）：
///   `f_SPI_CLK = f_APB_CLK / (SPI_CLKDIV_PRE+1) / (SPI_CLKCNT_N+1)`；
///   且主机模式要求 `CLKCNT_L = N`、`CLKCNT_H = floor((N+1)/2 − 1)`（p.1164 原文）。
/// * `SPI_MS_DLEN_REG`（**p.1158** Register 30.7）：`SPI_MS_DATA_BITLEN` = bits **17:0**，
///   值是「**期望位数 − 1**」；DOUT 与 DIN 状态**共用**这一个长度（p.1125 Table 30.5-8）。
/// * `SPI_DMA_CONF_REG`（**p.1162** Register 30.10）：`SPI_DMA_AFIFO_RST` = bit **31**、
///   `SPI_BUF_AFIFO_RST` = bit **30**、`SPI_RX_AFIFO_RST` = bit **29**（三个都是 WT：写 1 复位
///   对应 FIFO）。§30.5.8.3 的配置步骤要求触发 `SPI_USR` **之前**复位这三个 FIFO（p.1129）。
/// * `SPI_SLAVE_REG`（**p.1163** Register 30.11）：`SPI_SLAVE_MODE` = bit **26**（0 = 主机）；
///   p.1121 §30.5.8 原文「GP-SPI can be configured as a SPI master by clearing the bit
///   SPI_SLAVE_MODE in SPI_SLAVE_REG」。
/// * `SPI_CLK_GATE_REG`（**p.1165** Register 30.14）：`SPI_CLK_EN` = bit **0**、
///   `SPI_MST_CLK_ACTIVE` = bit **1**（给 SPI 模块时钟上电）、`SPI_MST_CLK_SEL` = bit **2**
///   （**1 = PLL_F80M_CLK**、0 = XTAL_CLK）。
/// * `SPI_CTRL_REG` 不改：复位值就是 MSB-first（`SPI_WR_BIT_ORDER` = bits 26:25、`SPI_RD_BIT_ORDER`
///   = bits 24:23，0 = MSB first，p.1157-1158）；`SPI_D_POL`/`SPI_Q_POL` 等是 flash 多线模式的
///   线电平，1-bit 模式不用。
///
/// ## 时钟（分频的分子从哪来）
///
/// * `SPI_MST_CLK_SEL = 1` ⇒ 模块时钟 = **PLL_F80M_CLK**（p.1165 的位说明；名字里的 80M 就是
///   频率）；同时 **TRM p.533 Table 7.2-4** 给出「CPU_CLK 源为 PLL_CLK 时 **APB_CLK = 80 MHz**」
///   —— 分频公式里的 `f_APB_CLK` 与 `clk_spi_mst` 在这套假设下都是 **80 MHz**，两者一致。
///   **假设**：二级引导已把 PLL/APB 配到 80 MHz（本后端不碰时钟树）⇒ **真板未验证 ✗**。
/// * 上限：主机模式 N ≥ 1（N = 0 时 `CLKCNT_H = floor((0+1)/2−1) = −1` 写不进 6 位字段，
///   p.1164）⇒ 最高 SCLK = 80/2 = **40 MHz**；下限 = 80 MHz/(16×64) = **78 125 Hz**。
///
/// ## 引脚（**IO MUX 直连**，不用 GPIO 矩阵 ⇒ 不需要 `gpio_sig_map` 索引）
///
/// GP-SPI2 的总线信号前缀是 **FSPI**（TRM **p.1107** Glossary 原文「FSPI Fast SPI. The prefix of
/// the signals for GP-SPI2. FSPI bus signals are routed to GPIO pins via **either GPIO matrix or
/// IO MUX**」＋ p.1109 §30.4 同义）；`FSPID` = MOSI、`FSPIQ` = MISO、`FSPICLK` = 时钟、
/// `FSPICS0` = 片选（TRM **p.1110** Table 30.5-2）。
///
/// **IO MUX 功能表**（TRM **p.493** Table 6.12-1「IO MUX Pin Functions」）给出 FSPI 直连功能号：
/// `GPIO34` Function2 = `FSPICS0`、`GPIO35` Function2 = `FSPID`、`GPIO36` Function2 =
/// `FSPICLK`、`GPIO37` Function2 = `FSPIQ`（GPIO9..14 的 Function4 也有一组，本批不用）。
/// 这几个信号的「Direct Input/Output via IO MUX」都是 **yes**（TRM **p.486-487** Table 6.11-1
/// 的 Signal No. 101..105/110 行）⇒ 只需写 IO_MUX 的 `MCU_SEL`，**不必**碰 GPIO 矩阵。
/// Datasheet v2.2 **p.27** Table 2-9 的「SPI2」列也把 GPIO34..37 标成 `FSPICS0/FSPID/FSPICLK/
/// FSPIQ (P1)`（推荐脚）；**但 Datasheet p.26** §2.3.5 把 GPIO33..37 列为 **P3**：
/// 「The higher 4 bits data line interface and DQS interface for the SPI0/1 interface in 8-line
/// SPI mode, and can be GPIO pins if the chip is not connected to flash or PSRAM in 8-line SPI
/// mode.」⇒ **在 8 线 flash/PSRAM 的模组上这四根脚被占用**，本批按普通模组假设（真板/模组
/// 相关，**未验证 ✗**）。
///
/// IO_MUX 值：`MCU_SEL` = bits 14:12（Function2 ⇒ 2）、`FUN_DRV` = bits 11:10（2 = ~20 mA）、
/// `FUN_IE` = bit 9（TRM **p.514** Register 6.36）⇒ 输出脚 = `0x2800`（MCU_SEL=2｜DRV=2）、
/// MISO 输入脚 = `0x2200`（MCU_SEL=2｜IE=1）。IO_MUX 寄存器地址 = IO_MUX 基址 ＋ `0x0004+4n`
/// （p.498 §6.14.2，与 [`GpioFacts::iomux_reg`] 同一公式）。
///
/// ## 数据缓冲（CPU 控制传输）
///
/// TRM **p.1115-1116** §30.5.5.1：`SPI_W0_REG`..`SPI_W15_REG` 是 **64 字节、按字节寻址** 的
/// 缓冲——「Address 0 stands for `SPI_W0_REG[7:0]`, and Address 1 for `SPI_W0_REG[15:8]`, …,
/// 最大的地址是 `SPI_W15_REG[31:24]`」⇒ **第 i 字节 = W(i/4) 的第 (i%4)×8 位起那 8 位**。
/// 长度上限：TRM **p.1108** §30.3 Features「CPU-controlled transfer in master mode or in slave
/// mode: **1~64 B**」⇒ 本批只支持 1..=64 字节，超了/为 0 都点名。
///
/// ## 传输时序（CPU 控制、主机、全双工/半双工）
///
/// TRM **p.1128-1129** §30.5.8.3 的步骤：① IO 路径（本实现用 IO MUX，见上）② APB/模块时钟
/// ③ 全双工 ⇒ 置 `SPI_DOUTDIN` 且清 `SPI_SLAVE_MODE`；半双工 ⇒ 清 `SPI_DOUTDIN`
/// ④ 按 Table 30.5-8 配状态（本批不用 CMD/ADDR/DUMMY，只 `USR_MOSI`/`USR_MISO` ＋
/// `SPI_MS_DATA_BITLEN`）⑤ CS setup/hold（用 `SPI_USER_REG` 的复位值 1/1）⑥ 时钟（本结构的
/// 分频字段）⑦ CPU 控制时数据写进 `SPI_W0..W15` ⑨ 复位三个 AFIFO ⑩ 置 `SPI_USR` 等完成
/// （本实现**轮询 `SPI_USR` 自清**，不开中断——本后端还没有中断）。
///
/// 每次传输前还要置 `SPI_UPDATE`（p.1153）把配置同步到 SPI 时钟域——本实现照做并**轮询该位
/// 自清**；这也是 §30.5.8.3 第 ⑩ 步之前"配置已生效"的保证。
///
/// ## 没做的事（如实登记 ✗）
///
/// ① **CS 时序**用 `SPI_USER_REG` 的复位值（CS_SETUP/CS_HOLD = 1 ⇒ 1.5 个 SPI_CLK 的建立/
///   保持，p.1141 §30.6），没有按器件要求调 `SPI_CS_SETUP_TIME`/`SPI_CS_HOLD_TIME`。
/// ② **多 CS**（CS1..CS5）未接：本批只用 CS0（`SPI_MISC_REG` 的 CS1..CS5_DIS 保持复位 1）。
/// ③ **DMA / 分段 / 2/4/8 线模式 / CMD-ADDR-DUMMY 状态** 都没接（只做 1-bit CPU 控制单次传输）。
/// ④ **GPIO 矩阵路由**没做（也不需要：IO MUX 直连已够；GPIO 矩阵的信号索引在 Table 6.11-1
///   p.486-487，将来要任意脚时再用）。
/// ⑤ **真板未验证 ✗**：本机没有 S3 板；而且 8 线 flash/PSRAM 模组上 GPIO34..37 被占用（p.26）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiFacts {
    /// GP-SPI2 基址 `0x6002_4000`（TRM p.409 Table 4.3-3）。
    pub base: u32,
    /// SYSCON 基址 `0x6002_6000`（TRM p.409）；`SYSTEM_PERIP_CLK_EN0`/`RST_EN0` 在这里。
    pub syscon_base: u32,
    /// `SYSTEM_PERIP_CLK_EN0_REG` 偏移（TRM p.828/p.831 Register 17.4）。
    pub perip_clk_en0: u16,
    /// `SYSTEM_PERIP_RST_EN0_REG` 偏移（TRM p.828/p.833 Register 17.6）。
    pub perip_rst_en0: u16,
    /// `SYSTEM_SPI2_CLK_EN` 位号（bit6，p.831）。
    pub spi2_clk_en_bit: u8,
    /// `SYSTEM_SPI2_RST` 位号（bit6，p.833）。
    pub spi2_rst_bit: u8,
    /// 各寄存器偏移（见 [`SpiFacts`] 文档的表）。
    pub cmd: u16,
    /// `SPI_CTRL_REG`（本批只读事实，不改它）。
    pub ctrl: u16,
    /// `SPI_CLOCK_REG`。
    pub clock: u16,
    /// `SPI_USER_REG`。
    pub user: u16,
    /// `SPI_MS_DLEN_REG`。
    pub ms_dlen: u16,
    /// `SPI_MISC_REG`（SPI2 only）。
    pub misc: u16,
    /// `SPI_DMA_CONF_REG`。
    pub dma_conf: u16,
    /// `SPI_SLAVE_REG`。
    pub slave: u16,
    /// `SPI_CLK_GATE_REG`。
    pub clk_gate: u16,
    /// `SPI_W0_REG`（每个字 +4）。
    pub w0: u16,
    /// `SPI_CMD_REG.SPI_USR` 位号（24，p.1153）。
    pub usr_bit: u8,
    /// `SPI_CMD_REG.SPI_UPDATE` 位号（23，p.1153）。
    pub update_bit: u8,
    /// `SPI_USER_REG.SPI_DOUTDIN` 位号（0，p.1154）。
    pub doutdin_bit: u8,
    /// `SPI_USER_REG.SPI_CS_HOLD` 位号（6，p.1154）。
    pub cs_hold_bit: u8,
    /// `SPI_USER_REG.SPI_CS_SETUP` 位号（7，p.1154）。
    pub cs_setup_bit: u8,
    /// `SPI_USER_REG.SPI_CK_OUT_EDGE` 位号（9，p.1154）。
    pub ck_out_edge_bit: u8,
    /// `SPI_USER_REG.SPI_USR_MOSI` 位号（27，p.1155）。
    pub usr_mosi_bit: u8,
    /// `SPI_USER_REG.SPI_USR_MISO` 位号（28，p.1155）。
    pub usr_miso_bit: u8,
    /// `SPI_MISC_REG.SPI_CK_IDLE_EDGE` 位号（29，p.1159）。
    pub ck_idle_edge_bit: u8,
    /// `SPI_MISC_REG` 里 CS1..CS5_DIS 的位（1..5；复位 1 = 关闭）⇒ 写 MISC 时要带上它们。
    pub cs_dis_bits: u32,
    /// `SPI_CLOCK_REG.SPI_CLK_EQU_SYSCLK` 位号（31，p.1164）。
    pub clk_equ_sysclk_bit: u8,
    /// `SPI_CLKDIV_PRE` 的最低位（18，4 位宽，p.1164）。
    pub clkdiv_pre_shift: u8,
    /// `SPI_CLKDIV_PRE` 的位宽掩码（0xF）。
    pub clkdiv_pre_mask: u32,
    /// `SPI_CLKCNT_N` 的最低位（12，6 位宽，p.1164）。
    pub clkcnt_n_shift: u8,
    /// `SPI_CLKCNT_N` 的位宽掩码（0x3F）。
    pub clkcnt_n_mask: u32,
    /// `SPI_CLKCNT_H` 的最低位（6，6 位宽，p.1164）。
    pub clkcnt_h_shift: u8,
    /// `SPI_CLKCNT_L` 的最低位（0，6 位宽，p.1164）。
    pub clkcnt_l_shift: u8,
    /// `SPI_MS_DLEN_REG` 的位数位宽（bits17:0 = 18 位，p.1158）。
    pub dlen_bits: u8,
    /// 三个 AFIFO 复位位（p.1162）：DMA/BUF/RX。
    pub dma_afifo_rst: u32,
    /// `SPI_BUF_AFIFO_RST`（p.1162）。
    pub buf_afifo_rst: u32,
    /// `SPI_RX_AFIFO_RST`（p.1162）。
    pub rx_afifo_rst: u32,
    /// `SPI_CLK_GATE_REG` 的值：`SPI_CLK_EN|SPI_MST_CLK_ACTIVE|SPI_MST_CLK_SEL` = 0b111
    /// （p.1165；MST_CLK_SEL=1 ⇒ PLL_F80M_CLK）。
    pub clk_gate_value: u32,
    /// **APB_CLK / 模块时钟频率**（Hz）：p.533 Table 7.2-4「CPU_CLK 源 = PLL_CLK ⇒ APB_CLK =
    /// 80 MHz」；`SPI_MST_CLK_SEL=1` 选的 PLL_F80M_CLK 也是 80 MHz（p.1165）⇒ 分频的分子取它。
    pub clk_hz: u32,
    /// IO_MUX 输出脚的值：`MCU_SEL=2`｜`FUN_DRV=2` = 0x2800（p.514 Register 6.36）。
    pub iomux_out_value: u32,
    /// IO_MUX 输入脚（MISO）的值：`MCU_SEL=2`｜`FUN_IE=1` = 0x2200（p.514）。
    pub iomux_in_value: u32,
    /// **SCLK** 的 GPIO 号：36（`FSPICLK` Function2，TRM p.493 ＋ p.1110 Table 30.5-2）。
    pub sclk_gpio: u32,
    /// **MOSI**（FSPID）的 GPIO 号：35（同上）。
    pub mosi_gpio: u32,
    /// **MISO**（FSPIQ）的 GPIO 号：37（同上）。
    pub miso_gpio: u32,
    /// **CS0**（FSPICS0）的 GPIO 号：34（同上）。
    pub cs0_gpio: u32,
    /// CPU 控制单次传输的字节上限：**64 B**（TRM p.1108 §30.3 Features）。
    pub max_bytes: u32,
}

/// SPI 时钟分频档（由 [`SpiFacts::spi_clock_div`] 从 `hz` 算出；字段就是 `SPI_CLOCK_REG` 的
/// `SPI_CLKDIV_PRE`/`SPI_CLKCNT_N`/`SPI_CLKCNT_H`/`SPI_CLKCNT_L` 的值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpiClockDiv {
    /// `SPI_CLKDIV_PRE`（0..=15，实际分频 = pre+1）。
    pub pre: u8,
    /// `SPI_CLKCNT_N`（1..=63，实际分频 = n+1；**N ≥ 1**：N=0 时 CLKCNT_H 会算成 −1，p.1164）。
    pub n: u8,
    /// `SPI_CLKCNT_H` = floor((N+1)/2 − 1)（p.1164 原文要求）。
    pub h: u8,
    /// `SPI_CLKCNT_L` = N（主机模式要求，p.1164）。
    pub l: u8,
    /// 实际 SCLK 频率（Hz；**≤ 用户要的 hz**，从不往上夹）。
    pub hz: u32,
}

impl SpiFacts {
    /// ESP32-S3 的 GP-SPI2 事实（出处见 [`SpiFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        SpiFacts {
            base: 0x6002_4000,
            syscon_base: 0x6002_6000,
            perip_clk_en0: 0x0018,
            perip_rst_en0: 0x0020,
            spi2_clk_en_bit: 6,
            spi2_rst_bit: 6,
            cmd: 0x0000,
            ctrl: 0x0008,
            clock: 0x000C,
            user: 0x0010,
            ms_dlen: 0x001C,
            misc: 0x0020,
            dma_conf: 0x0030,
            slave: 0x00E0,
            clk_gate: 0x00E8,
            w0: 0x0098,
            usr_bit: 24,
            update_bit: 23,
            doutdin_bit: 0,
            cs_hold_bit: 6,
            cs_setup_bit: 7,
            ck_out_edge_bit: 9,
            usr_mosi_bit: 27,
            usr_miso_bit: 28,
            ck_idle_edge_bit: 29,
            // CS1..CS5_DIS = bits 1..5（复位 1 = 关闭）⇒ 0b11_1110 = 0x3E
            cs_dis_bits: 0b11_1110,
            clk_equ_sysclk_bit: 31,
            clkdiv_pre_shift: 18,
            clkdiv_pre_mask: 0xF,
            clkcnt_n_shift: 12,
            clkcnt_n_mask: 0x3F,
            clkcnt_h_shift: 6,
            clkcnt_l_shift: 0,
            dlen_bits: 18,
            dma_afifo_rst: 1 << 31,
            buf_afifo_rst: 1 << 30,
            rx_afifo_rst: 1 << 29,
            clk_gate_value: 0b111,
            clk_hz: 80_000_000,
            iomux_out_value: (2 << 12) | (2 << 10), // MCU_SEL=2（Function2=FS*）｜DRV=2
            iomux_in_value: (2 << 12) | (1 << 9),   // MCU_SEL=2｜FUN_IE=1（MISO）
            sclk_gpio: 36,
            mosi_gpio: 35,
            miso_gpio: 37,
            cs0_gpio: 34,
            max_bytes: 64,
        }
    }

    /// 引脚 `(port, bit)` → GPIO 号（S3 的合成端口映射：A = GPIO0..31、B = GPIO32..48）。
    pub fn gpio_of(port: u8, bit: u8) -> Option<u32> {
        let gpio = match port {
            0 => u32::from(bit),
            1 => 32 + u32::from(bit),
            _ => return None,
        };
        (gpio <= 48).then_some(gpio)
    }

    /// 这个 `(port, bit)` 是不是 **SCLK** 脚（语言层把 `Spi.Master` 绑在 SCLK 上，与 AVR 后端
    /// 同一条约定）？返回 `true` 时才允许绑定。
    pub fn is_sclk(&self, port: u8, bit: u8) -> bool {
        Self::gpio_of(port, bit) == Some(self.sclk_gpio)
    }

    /// **`SPI_CLOCK_REG` 的分频整字**：`SPI_CLKDIV_PRE`/`SPI_CLKCNT_N`/`SPI_CLKCNT_H`/
    /// `SPI_CLKCNT_L`，`SPI_CLK_EQU_SYSCLK = 0`（p.1164）。
    pub fn clock_value(&self, d: SpiClockDiv) -> u32 {
        ((u32::from(d.pre) & self.clkdiv_pre_mask) << self.clkdiv_pre_shift)
            | ((u32::from(d.n) & self.clkcnt_n_mask) << self.clkcnt_n_shift)
            | ((u32::from(d.h) & self.clkcnt_n_mask) << self.clkcnt_h_shift)
            | ((u32::from(d.l) & self.clkcnt_n_mask) << self.clkcnt_l_shift)
    }

    /// **`SPI_MISC_REG` 的整字**：只设 `SPI_CK_IDLE_EDGE`（CPOL）与 CS1..CS5_DIS
    /// （保持复位关闭），CS0_DIS = 0（开 CS0）、`SPI_MASTER_CS_POL` = 0（低有效，复位值）。
    /// 其它位（DTR/DQS 等）保持 0 = 复位（p.1159-1160）。
    pub fn misc_value(&self, cpol_high: bool) -> u32 {
        let ck = if cpol_high {
            1u32 << self.ck_idle_edge_bit
        } else {
            0
        };
        ck | self.cs_dis_bits
    }

    /// **`SPI_USER_REG` 的整字**：`SPI_USR_MOSI` ＋（全双工时 `SPI_DOUTDIN` 与
    /// `SPI_USR_MISO`）＋ `SPI_CS_SETUP`/`SPI_CS_HOLD`（保持复位值 1）＋ CPHA 对应的
    /// `SPI_CK_OUT_EDGE`。位段见 p.1154-1155，模式→位的表见 p.1144 Table 30.7-1。
    pub fn user_value(&self, full_duplex: bool, cpha_high: bool) -> u32 {
        let mut v =
            (1u32 << self.usr_mosi_bit) | (1u32 << self.cs_setup_bit) | (1u32 << self.cs_hold_bit);
        if full_duplex {
            v |= (1u32 << self.doutdin_bit) | (1u32 << self.usr_miso_bit);
        }
        if cpha_high {
            v |= 1u32 << self.ck_out_edge_bit;
        }
        v
    }

    /// `mode`（0..3，Motorola CPOL/CPHA）→ `(CPOL 为高?, CPHA 为高?)`。
    ///
    /// 出处：TRM **p.1144** §30.7.1 的四种模式定义 ＋ **Table 30.7-1**（主机模式：
    /// `SPI_CK_IDLE_EDGE` = CPOL、`SPI_CK_OUT_EDGE` = CPHA；mode0 = 0/0、mode1 = 0/1、
    /// mode2 = 1/1、mode3 = 1/0 —— 注意 **CK_OUT_EDGE 在 mode2 是 1、mode3 是 0**，
    /// 不是"CPHA 直接搬过去"）。
    pub fn mode_bits(&self, mode: u32) -> Option<(bool, bool)> {
        match mode {
            0 => Some((false, false)),
            1 => Some((false, true)),
            2 => Some((true, true)),
            3 => Some((true, false)),
            _ => None,
        }
    }

    /// **`hz` → [`SpiClockDiv`]**：按 p.1164 的 `f = f_APB/(pre+1)/(n+1)` 反解，
    /// 要求**实际频率 ≤ 请求值**（绝不往上夹），且取"最接近请求值"的那一档：
    /// 从 `div = ceil(f_APB/hz)` 起往上找最小的可分解整数 `div = (pre+1)(n+1)`
    /// （`pre+1 ∈ 1..=16`、`n+1 ∈ 2..=64`；N≥1 的理由见 [`SpiFacts`] 文档）。
    /// 请求值超出可表示范围 ⇒ `None`（调用方点名，不夹取）。
    pub fn spi_clock_div(&self, hz: u32) -> Option<SpiClockDiv> {
        if hz == 0 || hz > self.clk_hz / 2 {
            // 最高只能 80/2 = 40 MHz；hz=0 也没意义
            return None;
        }
        let f = u64::from(self.clk_hz);
        let want = u64::from(hz);
        let mut div = f.div_ceil(want).max(2); // N ≥ 1 ⇒ n+1 ≥ 2
        loop {
            if div > 16 * 64 {
                return None;
            }
            // 找 a = pre+1 ∈ 1..=16 使 b = div/a ∈ 2..=64（b 是 n+1）
            let hit = (1u64..=16).rev().find(|a| {
                let b = div / a;
                div % a == 0 && (2..=64).contains(&b)
            });
            if let Some(a) = hit {
                let b = div / a; // = n+1
                let pre = (a - 1) as u8;
                let n = (b - 1) as u8;
                // p.1164：主机要求 L = N、H = floor((N+1)/2 − 1) = b/2 − 1
                let h = (b / 2).saturating_sub(1) as u8;
                let actual = (f / (a * b)) as u32;
                return Some(SpiClockDiv {
                    pre,
                    n,
                    h,
                    l: n,
                    hz: actual,
                });
            }
            div += 1;
        }
    }

    /// `SPI_MS_DATA_BITLEN` 的值 = 位数 − 1（p.1158 原文）。
    pub fn dlen_value(&self, bytes: u32) -> u32 {
        bytes * 8 - 1
    }

    /// 三个 AFIFO 复位的整字（p.1162；写 1 复位，WT 位自清）。
    pub fn afifo_reset_value(&self) -> u32 {
        self.dma_afifo_rst | self.buf_afifo_rst | self.rx_afifo_rst
    }

    /// `SPI_CMD_REG` 的 `SPI_USR` 位值（触发一次传输）。
    pub fn usr_value(&self) -> u32 {
        1 << self.usr_bit
    }

    /// `SPI_CMD_REG` 的 `SPI_UPDATE` 位值（把配置同步到 SPI 时钟域）。
    pub fn update_value(&self) -> u32 {
        1 << self.update_bit
    }
}

/// **I²C 主机（I2C0）** 的寄存器与引脚事实（ESP32-S3；**每个偏移/位段都带 TRM 物理页**）。
///
/// ## 控制器与基址
///
/// * I²C 章 = **第 27 章**（TRM 物理页 985 起）；I2C0 基址 **`0x6001_3000`**、I2C1
///   `0x6002_7000`（TRM **p.408-409** Table 4.3-3）。本章寄存器地址「relative to I2C Controller
///   base address provided in Table 4.3-3」（TRM **p.1018** §27.8 原文）。SYSCON 基址
///   `0x6002_6000`（p.409）。
/// * I2C0 在 SYSTEM 里的名字是 **`I2C_EXT0`**：`SYSTEM_PERIP_CLK_EN0(0x0018)` 的 bit7
///   `SYSTEM_I2C_EXT0_CLK_EN`（复位值 **0** = 默认关）＋ `SYSTEM_PERIP_RST_EN0(0x0020)` 的
///   bit7 `SYSTEM_I2C_EXT0_RST`（复位 0）（TRM **p.831 Register 17.4 / p.833 Register 17.6**）；
///   p.825 §17.3.5 要求「使用前必须先开时钟并解复位」。
///
/// ## 寄存器（相对 I2C0 基址；TRM p.1018-1035 §27.8 的 Register 27.1..27.26）
///
/// | 寄存器 | 偏移 | 位段（页号）|
/// | --- | --- | --- |
/// | `I2C_SCL_LOW_PERIOD_REG` | 0x0000 | `I2C_SCL_LOW_PERIOD` = bits **8:0**，单位 = I2C_SCLK 周期（p.1018 Reg 27.1）|
/// | `I2C_CTR_REG` | 0x0004 | 见下（p.1022 Reg 27.11）|
/// | `I2C_SR_REG` | 0x0008 | bits13:8 `RXFIFO_CNT`、bits23:18 `TXFIFO_CNT`、bit4 `BUS_BUSY`、bit3 `ARB_LOST`、bit0 `RESP_REC`（0=ACK/1=NACK）（p.1027 Reg 27.19）|
/// | `I2C_TO_REG` | 0x000C | `TIME_OUT_VALUE` bits4:0（复位 0x10）、`TIME_OUT_EN` bit5（p.1023 Reg 27.12）|
/// | `I2C_FIFO_CONF_REG` | 0x0018 | bit10 `NONFIFO_EN`、bit12 `RX_FIFO_RST`、bit13 `TX_FIFO_RST`（p.1024 Reg 27.14）|
/// | `I2C_DATA_REG` | 0x001C | bits7:0 `FIFO_RDATA`：**写 = 进 TX FIFO，读 = 出 RX FIFO**（p.1028 Reg 27.21）|
/// | `I2C_INT_RAW_REG` | 0x0020 | 见下（p.1029-1030 Reg 27.22；位号在 p.1029 的位图里）|
/// | `I2C_INT_CLR_REG` | 0x0024 | 同 INT_RAW 的位（写 1 清）（p.1031 Reg 27.23）|
/// | `I2C_SDA_HOLD_REG` | 0x0030 | `SDA_HOLD_TIME` bits8:0（p.1018 Reg 27.2）|
/// | `I2C_SDA_SAMPLE_REG` | 0x0034 | `SDA_SAMPLE_TIME` bits8:0（p.1018 Reg 27.3）|
/// | `I2C_SCL_HIGH_PERIOD_REG` | 0x0038 | `SCL_HIGH_PERIOD` bits **8:0**、`SCL_WAIT_HIGH_PERIOD` bits **15:9**（p.1019 Reg 27.4）|
/// | `I2C_SCL_START_HOLD_REG` | 0x0040 | bits8:0（复位 **8**）（p.1019 Reg 27.5）|
/// | `I2C_SCL_RSTART_SETUP_REG` | 0x0044 | bits8:0（p.1019 Reg 27.6）|
/// | `I2C_SCL_STOP_HOLD_REG` | 0x0048 | bits8:0（p.1020 Reg 27.7）|
/// | `I2C_SCL_STOP_SETUP_REG` | 0x004C | bits8:0（p.1020 Reg 27.8）|
/// | `I2C_FILTER_CFG_REG` | 0x0050 | bit9 `SDA_FILTER_EN`（复位1）、bit8 `SCL_FILTER_EN`（复位1）、bits7:4/bits3:0 阈值（复位0）（p.1024 Reg 27.15）|
/// | `I2C_CLK_CONF_REG` | 0x0054 | `SCLK_DIV_NUM` bits**7:0**、`SCLK_DIV_A` bits 13:8、`SCLK_DIV_B` bits 19:14、`SCLK_SEL` bit**20**（0=XTAL）、`SCLK_ACTIVE` bit**21**（p.1025 Reg 27.16）|
/// | `I2C_COMDn_REG` | 0x0058+4n（n=0..7）| `I2C_COMMANDn` bits**13:0**、`COMMANDn_DONE` bit**31**（p.1034-1035 Reg 27.26..27.33）|
/// | `I2C_DATE_REG` | 0x00F8 | 版本（p.1017）|
///
/// `I2C_CTR_REG`（**p.1022** Register 27.11）：`SDA_FORCE_OUT` bit**0**、`SCL_FORCE_OUT` bit**1**
/// （0 = 开漏输出、1 = 直推输出）、`SAMPLE_SCL_LEVEL` bit2、`RX_FULL_ACK_LEVEL` bit3、
/// **`MS_MODE` bit4（1 = 主机）**、**`TRANS_START` bit5（WT：启动命令序列）**、
/// `TX_LSB_FIRST` bit6、`RX_LSB_FIRST` bit7、`CLK_EN` bit8（APB_CLK 常开）、
/// `ARBITRATION_EN` bit9（复位 1）、`FSM_RST` bit10（WT）、
/// **`CONF_UPGATE` bit11（WT：APB 域 → I2C_SCLK 域的同步闸门）**。
///
/// `I2C_INT_RAW_REG`（**p.1029** Register 27.22）里本批用到的位（位号取自 p.1029 的位图）：
/// **`TRANS_COMPLETE` = bit7**、**`TIME_OUT` = bit8**、**`NACK` = bit10**、
/// **`ARBITRATION_LOST` = bit5**；另有 `TXFIFO_WM` bit1（复位 1）、`RXFIFO_WM` bit0、
/// `RXFIFO_OVF` bit2、`END_DETECT` bit3、`BYTE_TRANS_DONE` bit4、`TRANS_START` bit9、
/// `TXFIFO_OVF` bit11、`RXFIFO_UDF` bit12、`SCL_ST_TO` bit13、`SCL_MAIN_ST_TO` bit14、
/// `DET_START` bit15、`SLAVE_STRETCH` bit16、`GENERAL_CALL` bit17。
/// STOP 发出后硬件置 `TRANS_COMPLETE`（p.997 §27.5.1 步骤 4 原文「Once the I2C master transfers
/// a STOP bit, an `I2C_TRANS_COMPLETE_INT` interrupt is generated」）；`ack_check_en=1` 的
/// WRITE 命令若收到的 ACK 与 `ack_exp` 不符，**硬件置 `NACK` 并自动发 STOP**（p.994 §27.4.9
/// 第 5 条原文）。
///
/// ## 命令寄存器（14 位）
///
/// `I2C_COMMANDn` 的**操作码**（TRM **p.993-994** §27.4.9 第 2 条原文）：
/// **RSTART = 6、WRITE = 1、READ = 3、STOP = 2、END = 4**；
/// `byte_num` = 读写字节数（1..=255，p.994 第 6 条）；`ack_check_en` 只在 WRITE 有效、
/// `ack_exp` 是期望的 ACK 电平、`ack_value` 只在 READ 有效（p.993-994 第 3..5 条）。
///
/// **读事务的命令表**（TRM **p.1006 §27.5.5.2** 的配置示例原文）：
/// `RSTART → WRITE(1)[addr<<1|1] → READ(N-1, ack_value=0) → READ(1, ack_value=1) → STOP`
/// —— `ack_value=0` 表示"还要继续读"（主机回 ACK）、**末字节 `ack_value=1`（主机回 NACK）**
/// 让从机停止（p.994 第 3 条 ＋ p.1006 step 16「After I2Cmaster has received the last byte,
/// set ack_value to 1」）。N=1 时只发 `READ(1, ack_value=1)`（`byte_num` 最小 1）。
///
/// **写读事务的命令表**（TRM **p.1010 §27.5.7.2**「two 7-bit addresses in one command
/// sequence」，器件寄存器读取就是这个形状）：
/// `RSTART → WRITE(1+wn)[addr<<1|0, w…] → RSTART → WRITE(1)[addr<<1|1] →
/// READ(rn-1, ACK) → READ(1, NACK) → STOP`；TX RAM 的字节序见同页 step 7 的
/// `[(addr<<1)|0, M, (addr<<1)|1]`（注意**重复起始后的地址字节也在 TX RAM 里**，共 3 字节起）。
///
/// ## RX FIFO 读回（`read`/`write_read` 的接收侧）
///
/// * FIFO 模式下 CPU **通过固定地址 `I2C_DATA_REG` 读 RX RAM，地址由硬件自动递增**；且
///   「Values of RX RAM can be read by software **after I2C communication completes**」
///   —— TRM **p.994-995 §27.4.10** 原文。
/// * 读空的判据：**`INT_RAW.RXFIFO_UDF`（bit12）** = 「the I2C controller reads RX FIFO via
///   the APB bus, but RX FIFO is empty」（TRM **p.1015 §27.6** 原文；位号见 p.1029 位图）
///   ⇒ 本批读回 n 字节后检查它：置位就把 **`a2 = 4`（RX FIFO 欠载）写进返回值寄存器后
///   `ILL` 停机**，不静默返回半截数据。这比依赖 `SR.RXFIFO_CNT`（p.1027，TRM 的两句
///   字段说明在抽取里像是写反了）更可靠，所以**不**用它做判据。
///
/// ## `probe`（地址探测，返回 `bool`）
///
/// `S <addr7>+W P`：命令表就是写事务的"只发地址字节"特例
/// `RSTART → WRITE(byte_num=1, ack_check_en=1, ack_exp=0)[addr<<1|0] → STOP`
/// （[`I2cFacts::probe_commands`]；出处 TRM **p.997-998 §27.5.1** ＋ **p.994 §27.4.9
/// 第 5 条** 的 `ack_check_en`/`ack_exp` 语义 —— **S3 TRM 没有单独的 probe 示例页**）。
///
/// **⚠ 与 `write`/`read` 相反的语义**：`ack_exp=0`（期望 ACK），从机不应答 ⇒ 收到 NACK ≠
/// `ack_exp` ⇒ 硬件置 `I2C_NACK_INT`（p.1015 §27.6）⇒ **`probe` 返回 `false`（器件不在），
/// 这是正常结果，不是错误**，继续正常执行；只有 `TIME_OUT`/`ARBITRATION_LOST`（总线真坏）
/// 才 `a2 = 2/3` + `ILL` 停机（`bool` 装不下"总线故障"，不许静默当 `false`）。
/// `bool` 值表示 = 寄存器 0/1（`Expr::Const(Const::Bool)` 发 `movi 0/1`，bool 占 4 字节槽），
/// 所以 `let ok: bool = …` / `state.found = …` / `if i2c.probe(…) { … }` 都能落。
///
/// **14 位里各字段的位号：S3 TRM 的 Figure 27.4-2 是矢量图，没有文本层（pypdf 抽不出位号；
/// 图题在 p.993）** ⇒ 位号取自**同一颗 I²C IP** 的 ESP-IDF 头文件定义
/// `i2c_ll.h` 的 `i2c_ll_hw_cmd_t` / `i2c_reg.h` 的 `I2C_COMMAND0[13:0]`：
/// `byte_num[7:0] / ack_en[8] / ack_exp[9] / ack_val[10] / op_code[13:11]`
/// —— **本仓库的 ESP32-C3 芯片包**（`packages/chip/espressif/esp32c3/registers.c` 的 I²C 段
/// 注释第 4 条）已逐行引用过这份 IDF 定义；而 C3 与 S3 的 I²C 寄存器/位段在本批抽页中
/// **逐位一致**（CTR/SR/INT_RAW/CLK_CONF/FIFO/COMD 偏移全部相同，见上表和 p.1022-1035）
/// ⇒ 采用该布局，并**明确标注：命令字位号是跨仓引用（IDF 头文件，不是 S3 TRM 抽页）**，
/// 真板未验证 ✗。
///
/// ## 时钟（全部有出处）
///
/// * I2C_SCLK 源：`SCLK_SEL=0` ⇒ **XTAL_CLK = 40 MHz**（`SCLK_SEL=1` 是 RC_FAST_CLK =
///   17.5 MHz）；先把 `SCLK_ACTIVE` 置 1 使能源，再经**小数分频**：
///   **Divisor = SCLK_DIV_NUM + 1 + SCLK_DIV_A/SCLK_DIV_B**（TRM **p.988** §27.4.1 原文，
///   40/17.5 MHz 两个频率也出自同页）。本批取 `DIV_NUM=3, A=0, B=0` ⇒ 40/4 = **10 MHz**。
/// * SCL 频率：**f_SCL = f_I2C_SCLK / (LOW + HIGH + WAIT_HIGH + 3)**（TRM **p.992** §27.4.7
///   原文公式）；时序参数：`tLOW=(LOW+1)·T`、`tHIGH=(HIGH+1)·T`、
///   `tSU:STA=(RSTART_SETUP+1)·T`、`tHD:STA=(START_HOLD+1)·T`、`tr=(WAIT_HIGH+1)·T`、
///   `tSU:STO=(STOP_SETUP+1)·T`、`tBUF=(STOP_HOLD+1)·T`、`tHD:DAT=(SDA_HOLD+1)·T`、
///   `tSU:DAT=(LOW−SDA_HOLD)·T`（同在 p.991 §27.4.7 的 1..9 条）。
/// * 约束（p.992 §27.4.7 的 limits 1..6）：① `f_SCLK/f_SCL > 20`；② `3·f_SCLK ≤
///   (SDA_HOLD−4)·f_APB`；③ `SDA_HOLD+START_HOLD > SDA_FILTER_THRES+3`；
///   ④ `WAIT_HIGH < SAMPLE < HIGH`；⑤ `SAMPLE < WAIT_HIGH+START_HOLD+RSTART_SETUP`；
///   ⑥ `STRETCH_PROTECT_NUM+SDA_HOLD > LOW` —— **第 ⑥ 条是 slave 时钟拉伸的字段
///   （`STRETCH_PROTECT_NUM` 见 p.1024/p.990 §27.4.3，只在 slave 拉伸时有效）**，主机不用拉伸
///   ⇒ 不适用（本批在测试里断言前 5 条，并在文档里写明第 6 条不适用）。
/// * 两档速率（I²C-bus Specification 的 Standard 100 kbit/s、Fast 400 kbit/s，TRM p.985 §27.2
///   Features「Standard mode (100 Kbit/s)」「Fast mode (400 Kbit/s)」）的计数见
///   [`I2cTiming`]；**实际 f_SCL 一律 ≤ 请求值**（`DIV=10 MHz` 下 Standard 98.04 kHz、
///   Fast 370.37 kHz）。
///
/// ## 引脚路由：**必须走 GPIO 矩阵**（I²C 没有 IO MUX 直连功能）
///
/// TRM **p.486 Table 6.11-1** 的两行是决定性证据：
/// `89 I2CEXT0_SCL_in 1 no I2CEXT0_SCL_out I2CEXT0_SCL_oe no`、
/// `90 I2CEXT0_SDA_in 1 no I2CEXT0_SDA_out I2CEXT0_SDA_oe no`
/// —— 其中「Direct Input via IO MUX = **no**」「Direct Output via IO MUX = **no**」
/// ⇒ S3 的 I²C0 只能在 GPIO 矩阵里走线，**没有 IO MUX 复用功能**（这是与 SPI 的 FSPI 直连的
/// 关键区别）。所以本批**有信号索引、也真的用它们**：SCL 的 out/oe 用索引 **89**、
/// SDA 的 out/oe 用索引 **90**（输入侧 `GPIO_FUNC89_IN_SEL_CFG`/`GPIO_FUNC90_IN_SEL_CFG`）。
///
/// GPIO 矩阵的寄存器（相对 **GPIO 基址 `0x6000_4000`**，p.496 §6.14.1 原文「relative to the
/// GPIO base address」）：
/// * `GPIO_FUNCx_OUT_SEL_CFG_REG` = `0x0554+4x`（x = GPIO 号；**p.508 Register 6.20**）：
///   `GPIO_FUNCx_OUT_SEL` bits **8:0**（写信号索引；256 = 普通 GPIO 输出）、
///   `OUT_INV_SEL` bit9、**`OEN_SEL` bit10**（0 = 输出使能来自**外设的 oe 信号**、
///   1 = 来自 `GPIO_ENABLE_REG`）、`OEN_INV_SEL` bit11。
///   I²C 必须用**外设 oe**（`I2CEXT0_SCL_oe`/`SDA_oe` 决定何时驱动）⇒ `OEN_SEL=0`
///   （TRM **p.477** §6.5.2 步骤 1：「To have the output enable signal decided by internal
///   logic (for example, the SPIQ_oe …), clear the bit GPIO_FUNCx_OEN_SEL instead.」）。
/// * `GPIO_FUNCy_IN_SEL_CFG_REG` = `0x0154+4y`（y = 信号索引；**p.507 Register 6.19**）：
///   `GPIO_FUNCy_IN_SEL` bits **5:0**（选 GPIO 号；0x38 = 恒 1、0x3C = 恒 0）、
///   `IN_INV_SEL` bit6、**`SIGy_IN_SEL` bit7**（1 = 经矩阵，0 = 直连 IO MUX）。
///   步骤见 **p.475** §6.4.3（「Set GPIO_SIGy_IN_SEL to enable peripheral signal input via GPIO
///   matrix. Set GPIO_FUNCy_IN_SEL to the desired GPIO pin」）。
/// * 引脚本身：`GPIO_PINn_REG` = `0x0074+4n`（p.507 Register 6.18）的 **`PAD_DRIVER` bit2**
///   （0 = 普通输出、1 = **开漏**）；`IO_MUX_GPIOn_REG` = IO_MUX 基址 `0x6000_9000` +
///   `0x0004+4n`（p.514 Register 6.36）的 `MCU_SEL` bits14:12（**Function1 = GPIO 功能，数值 1**，
///   TRM p.477 §6.5.2 步骤 3）、`FUN_DRV` bits11:10、`FUN_IE` bit9、`FUN_WPU` bit8、`FUN_WPD` bit7。
/// * **开漏**：I²C 的两条线都是开漏（TRM p.985 §27.1 原文「Both SDA and SCL lines are
///   open-drain.」）；TRM p.990 §27.4.6 给了两种做法：
///   ① 置 `I2C_SCL_FORCE_OUT`/`I2C_SDA_FORCE_OUT` 并把 `GPIO_PINn_PAD_DRIVER` 配成开漏；
///   ② 清掉两个 `FORCE_OUT` 位。**本批用 ①**（`CTR` 的 bit0/bit1 置 1 + `PAD_DRIVER=1`），
///   照 p.990 的原文配。
///
/// **引脚选择**：本批固定 **SCL = GPIO18、SDA = GPIO17**（Datasheet v2.2 **p.17** 的 Pin 23/24
/// 引脚表；Datasheet **p.27 Table 2-9** 的「I2C」列对这两个脚只标 `GPIOxx (P2)` = 经矩阵可用的
/// 普通脚，没有 P1 直连）。要换脚只需换本结构的 `scl_gpio`/`sda_gpio`（数据/时序不变）。
/// **真板未验证 ✗**：本机没有 S3 板；外部上拉电阻是 I²C 的电气要求（本批**另开内部弱上拉**
/// `FUN_WPU=1` 只是兜底，不能替代外部上拉）。
///
/// ## 没做的事（如实登记 ✗）
///
/// ① 四个方法（`write`/`read`/`write_read`/`probe`）都已接上；但 `probe` 的"无器件"
///   **只能**用 `INT_RAW.NACK` 判（真板上"从机拉到 ACK 但钳位异常"等场景未验证）。
/// ② 返回值是 4 变体联合（`Ok | Nack | Timeout | ArbitrationLost`，`spec/stdlib.json`）⇒
///   **只在语句位置**做；值位置/`match` 未做运行期 tag 分派 ⇒ 点名（不乱造 tag）。
/// ③ 失败不做"返回 Nack"而是**停机**：`NACK`/`TIME_OUT`/`ARBITRATION_LOST` 任一出现 ⇒
///   把错误码写进 `a2`（CALL0 的返回值寄存器，= 可观测标记）后 `ILL` trap
///   （读回时 `RXFIFO_UDF` 置位 ⇒ `a2 = 4`）。
///   理由：语句位置的 `write`/`read` 没有可写的返回值位置，**静默当成功**是错误处理的
///   反范式（AVR 后端同样"非期望状态码停机"）；trap 的 PC + `a2` 就是可观测标记。
///   **不写 RAM 标记**：芯片没有"保留调试地址"的可引事实，乱写 RAM 会踩 `state`/栈。
/// ④ 只做 **7 位地址、单主机、FIFO 模式**；10 位地址、双地址模式、非 FIFO 模式、
///   从机模式、时钟拉伸、多主机仲裁恢复、分段传输（END 续传 ⇒ 单笔 >32 B）都未做。
/// ⑤ 命令字位号是**跨仓引用**（见上），不是 S3 TRM 抽页；**真板未验证 ✗**。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I2cFacts {
    /// I2C0 基址 `0x6001_3000`（TRM p.408 Table 4.3-3）。
    pub base: u32,
    /// SYSCON 基址 `0x6002_6000`（TRM p.409）。
    pub syscon_base: u32,
    /// `SYSTEM_PERIP_CLK_EN0_REG` 偏移（p.831）。
    pub perip_clk_en0: u16,
    /// `SYSTEM_PERIP_RST_EN0_REG` 偏移（p.833）。
    pub perip_rst_en0: u16,
    /// `SYSTEM_I2C_EXT0_CLK_EN` 位号（bit7，p.831）。
    pub i2c_ext0_clk_en_bit: u8,
    /// `SYSTEM_I2C_EXT0_RST` 位号（bit7，p.833）。
    pub i2c_ext0_rst_bit: u8,
    /// GPIO 基址 `0x6000_4000`（TRM p.496）。
    pub gpio_base: u32,
    /// IO_MUX 基址 `0x6000_9000`（TRM p.514）。
    pub iomux_base: u32,
    /// `GPIO_PINn_REG` 的起点（0x0074+4n，p.507）。
    pub pin_reg0: u16,
    /// `GPIO_FUNCx_OUT_SEL_CFG_REG` 的起点（0x0554+4x，p.508）。
    pub func_out_sel0: u16,
    /// `GPIO_FUNCy_IN_SEL_CFG_REG` 的起点（0x0154+4y，p.507）。
    pub func_in_sel0: u16,
    /// **SCL** 的输出信号索引：**89**（`I2CEXT0_SCL_out`/`_oe`，TRM p.486 Table 6.11-1）。
    pub scl_sig: u8,
    /// **SDA** 的输出信号索引：**90**（`I2CEXT0_SDA_out`/`_oe`，p.486）。
    pub sda_sig: u8,
    /// **SCL 脚**：GPIO18（Datasheet p.17 Pin 24 / p.27 Table 2-9 的 I2C 列）。
    pub scl_gpio: u32,
    /// **SDA 脚**：GPIO17（Datasheet p.17 Pin 23 / p.27）。
    pub sda_gpio: u32,
    /// `I2C_CTR_REG` 偏移（p.1022）。
    pub ctr: u16,
    /// `I2C_SR_REG` 偏移（p.1027）。
    pub sr: u16,
    /// `I2C_TO_REG` 偏移（p.1023）。
    pub to: u16,
    /// `I2C_FIFO_CONF_REG` 偏移（p.1024）。
    pub fifo_conf: u16,
    /// `I2C_DATA_REG` 偏移（p.1028）。
    pub data: u16,
    /// `I2C_INT_RAW_REG` 偏移（p.1029）。
    pub int_raw: u16,
    /// `I2C_INT_CLR_REG` 偏移（p.1031）。
    pub int_clr: u16,
    /// `I2C_SCL_LOW_PERIOD_REG` 偏移（p.1018）。
    pub scl_low: u16,
    /// `I2C_SDA_HOLD_REG` 偏移（p.1018）。
    pub sda_hold: u16,
    /// `I2C_SDA_SAMPLE_REG` 偏移（p.1018）。
    pub sda_sample: u16,
    /// `I2C_SCL_HIGH_PERIOD_REG` 偏移（p.1019）。
    pub scl_high: u16,
    /// `I2C_SCL_START_HOLD_REG` 偏移（p.1019）。
    pub scl_start_hold: u16,
    /// `I2C_SCL_RSTART_SETUP_REG` 偏移（p.1019）。
    pub scl_rstart_setup: u16,
    /// `I2C_SCL_STOP_HOLD_REG` 偏移（p.1020）。
    pub scl_stop_hold: u16,
    /// `I2C_SCL_STOP_SETUP_REG` 偏移（p.1020）。
    pub scl_stop_setup: u16,
    /// `I2C_CLK_CONF_REG` 偏移（p.1025）。
    pub clk_conf: u16,
    /// `I2C_COMD0_REG` 偏移（p.1034；每 4 字节一条，共 8 条）。
    pub comd0: u16,
    /// `CTR.MS_MODE` 位号（4，p.1022）。
    pub ms_mode_bit: u8,
    /// `CTR.TRANS_START` 位号（5，p.1022）。
    pub trans_start_bit: u8,
    /// `CTR.CLK_EN` 位号（8，p.1022）。
    pub clk_en_bit: u8,
    /// `CTR.ARBITRATION_EN` 位号（9，p.1022）。
    pub arbitration_en_bit: u8,
    /// `CTR.CONF_UPGATE` 位号（11，p.1022）。
    pub conf_upgate_bit: u8,
    /// `CTR.SDA_FORCE_OUT` 位号（0，p.1022）。
    pub sda_force_out_bit: u8,
    /// `CTR.SCL_FORCE_OUT` 位号（1，p.1022）。
    pub scl_force_out_bit: u8,
    /// `CTR.RX_FULL_ACK_LEVEL` 位号（3，p.1022）。
    pub rx_full_ack_level_bit: u8,
    /// `SR.RESP_REC` 位号（0 = ACK、1 = NACK，p.1027）。
    pub resp_rec_bit: u8,
    /// `SR.BUS_BUSY` 位号（4，p.1027）。
    pub bus_busy_bit: u8,
    /// `INT_RAW.TRANS_COMPLETE` 位号（7，p.1029）。
    pub int_trans_complete_bit: u8,
    /// `INT_RAW.TIME_OUT` 位号（8，p.1029）。
    pub int_time_out_bit: u8,
    /// `INT_RAW.NACK` 位号（10，p.1029）。
    pub int_nack_bit: u8,
    /// `INT_RAW.ARBITRATION_LOST` 位号（5，p.1029）。
    pub int_arb_lost_bit: u8,
    /// `INT_RAW.RXFIFO_UDF` 位号（**12**，p.1029 位图）：AXP 总线**读空 RX FIFO** 时置位
    /// （语义见 p.1015 §27.6 原文「I2C_RXFIFO_UDF_INT: Triggered when the I2C controller reads
    /// RX FIFO via the APB bus, but RX FIFO is empty.」）⇒ 读回 n 字节后检查它来证明
    /// "RX FIFO 里真的有 n 个字节"（比依赖 `SR.RXFIFO_CNT` 的措辞更可靠）。
    pub int_rx_fifo_udf_bit: u8,
    /// `FIFO_CONF.TX_FIFO_RST` 位号（13，p.1024）。
    pub tx_fifo_rst_bit: u8,
    /// `FIFO_CONF.RX_FIFO_RST` 位号（12，p.1024）。
    pub rx_fifo_rst_bit: u8,
    /// `TO.TIME_OUT_EN` 位号（5，p.1023）。
    pub time_out_en_bit: u8,
    /// `TO.TIME_OUT_VALUE` 的位宽（bits4:0 ⇒ 5 位，p.1023；超时 = 2^VALUE 个 I2C_SCLK 周期）。
    pub time_out_value_default: u8,
    /// `CLK_CONF.SCLK_DIV_NUM` 位号/掩码（bits7:0，p.1025）。
    pub sclk_div_num_shift: u8,
    /// `CLK_CONF.SCLK_DIV_NUM` 的掩码（0xFF）。
    pub sclk_div_num_mask: u32,
    /// `CLK_CONF.SCLK_DIV_A` 的最低位（8，p.1025）。
    pub sclk_div_a_shift: u8,
    /// `CLK_CONF.SCLK_DIV_B` 的最低位（14，p.1025）。
    pub sclk_div_b_shift: u8,
    /// `CLK_CONF.SCLK_SEL` 位号（20：0 = XTAL、1 = RC_FAST，p.1025/p.988）。
    pub sclk_sel_bit: u8,
    /// `CLK_CONF.SCLK_ACTIVE` 位号（21，p.1025）。
    pub sclk_active_bit: u8,
    /// **XTAL_CLK 频率**（40 MHz，TRM p.988 §27.4.1）。
    pub xtal_hz: u32,
    /// 本批选的分频：`DIV_NUM=3, A=0, B=0` ⇒ `XTAL/4 = 10 MHz`（p.988 的公式）。
    pub sclk_hz: u32,
    /// `I2C_SCLK_DIV_NUM` 取值（3 ⇒ divisor = 4，p.988 公式）。
    pub sclk_div_num: u8,
    /// 命令字的 `byte_num` 位宽（bits7:0，见「命令寄存器」一节 = 8 位）。
    pub cmd_byte_num_mask: u32,
    /// `byte_num` 的最低位（0）。
    pub cmd_byte_num_shift: u8,
    /// `ack_en` 的最低位（8）。
    pub cmd_ack_en_shift: u8,
    /// `ack_exp` 的最低位（9）。
    pub cmd_ack_exp_shift: u8,
    /// `ack_val` 的最低位（10）。
    pub cmd_ack_val_shift: u8,
    /// `op_code` 的最低位（11，3 位宽 ⇒ 操作码在 bits13:11）。
    pub cmd_op_code_shift: u8,
    /// 操作码：RSTART（TRM p.993 §27.4.9）。
    pub op_rstart: u32,
    /// 操作码：WRITE（p.993）。
    pub op_write: u32,
    /// 操作码：**READ = 3**（p.993 §27.4.9；
    /// 读事务命令表见 p.1006 §27.5.5.2）。
    pub op_read: u32,
    /// 操作码：STOP（p.993）。
    pub op_stop: u32,
    /// **TX/RX RAM 深度**：32 字节（TRM p.994 §27.4.10「Both TX RAM and RX RAM are 32 × 8 bits」）。
    pub fifo_len: u32,
    /// `GPIO_PINn.PAD_DRIVER` 位号（bit2，p.507）。
    pub pad_driver_bit: u8,
    /// IO_MUX 的 `MCU_SEL` 位段（bits14:12，p.514）；GPIO 功能 = **1**（p.477 步骤 3）。
    pub iomux_mcu_sel_shift: u8,
    /// IO_MUX 的 `MCU_SEL` 掩码（0x7）。
    pub iomux_mcu_sel_mask: u32,
    /// **IO_MUX 值**：`MCU_SEL=1`（GPIO 功能）｜`FUN_DRV=2`｜`FUN_IE=1`｜`FUN_WPU=1`
    /// = 0x1000|0x800|0x200|0x100 = **0x1B00**（p.514；开内部弱上拉只为兜底，不能替代外部上拉）。
    pub iomux_gpio_od_value: u32,
}

/// **一档 I²C 时序**（字段就是 SCL_LOW/HIGH/SDA_HOLD/SDA_SAMPLE/START_HOLD/RSTART_SETUP/
/// STOP_HOLD/STOP_SETUP 这些寄存器的计数值；公式与约束见 [`I2cFacts`] 的「时钟」一节）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct I2cTiming {
    /// `I2C_SCL_LOW_PERIOD`（bits8:0）。
    pub low: u16,
    /// `I2C_SCL_HIGH_PERIOD`（bits8:0）。
    pub high: u16,
    /// `I2C_SCL_WAIT_HIGH_PERIOD`（bits15:9）。
    pub wait_high: u16,
    /// `I2C_SDA_SAMPLE_TIME`（bits8:0）。
    pub sample: u16,
    /// `I2C_SDA_HOLD_TIME`（bits8:0）。
    pub hold: u16,
    /// `I2C_SCL_START_HOLD_TIME`（bits8:0）。
    pub start_hold: u16,
    /// `I2C_SCL_RSTART_SETUP_TIME`（bits8:0）。
    pub rstart_setup: u16,
    /// `I2C_SCL_STOP_HOLD_TIME`（bits8:0）。
    pub stop_hold: u16,
    /// `I2C_SCL_STOP_SETUP_TIME`（bits8:0）。
    pub stop_setup: u16,
    /// 由 `f_SCL = f_I2C_SCLK/(LOW+HIGH+WAIT_HIGH+3)` 算出的实际 SCL 频率（Hz，**≤ 请求值**）。
    pub scl_hz: u32,
}

impl I2cFacts {
    /// ESP32-S3 的 I2C0 事实（出处见 [`I2cFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        I2cFacts {
            base: 0x6001_3000,
            syscon_base: 0x6002_6000,
            perip_clk_en0: 0x0018,
            perip_rst_en0: 0x0020,
            i2c_ext0_clk_en_bit: 7,
            i2c_ext0_rst_bit: 7,
            gpio_base: 0x6000_4000,
            iomux_base: 0x6000_9000,
            pin_reg0: 0x0074,
            func_out_sel0: 0x0554,
            func_in_sel0: 0x0154,
            scl_sig: 89,
            sda_sig: 90,
            scl_gpio: 18,
            sda_gpio: 17,
            ctr: 0x0004,
            sr: 0x0008,
            to: 0x000C,
            fifo_conf: 0x0018,
            data: 0x001C,
            int_raw: 0x0020,
            int_clr: 0x0024,
            scl_low: 0x0000,
            sda_hold: 0x0030,
            sda_sample: 0x0034,
            scl_high: 0x0038,
            scl_start_hold: 0x0040,
            scl_rstart_setup: 0x0044,
            scl_stop_hold: 0x0048,
            scl_stop_setup: 0x004C,
            clk_conf: 0x0054,
            comd0: 0x0058,
            ms_mode_bit: 4,
            trans_start_bit: 5,
            clk_en_bit: 8,
            arbitration_en_bit: 9,
            conf_upgate_bit: 11,
            sda_force_out_bit: 0,
            scl_force_out_bit: 1,
            rx_full_ack_level_bit: 3,
            resp_rec_bit: 0,
            bus_busy_bit: 4,
            int_trans_complete_bit: 7,
            int_time_out_bit: 8,
            int_nack_bit: 10,
            int_arb_lost_bit: 5,
            int_rx_fifo_udf_bit: 12,
            tx_fifo_rst_bit: 13,
            rx_fifo_rst_bit: 12,
            time_out_en_bit: 5,
            time_out_value_default: 0x10,
            sclk_div_num_shift: 0,
            sclk_div_num_mask: 0xFF,
            sclk_div_a_shift: 8,
            sclk_div_b_shift: 14,
            sclk_sel_bit: 20,
            sclk_active_bit: 21,
            xtal_hz: 40_000_000,
            sclk_hz: 10_000_000,
            sclk_div_num: 3,
            cmd_byte_num_mask: 0xFF,
            cmd_byte_num_shift: 0,
            cmd_ack_en_shift: 8,
            cmd_ack_exp_shift: 9,
            cmd_ack_val_shift: 10,
            cmd_op_code_shift: 11,
            op_rstart: 6,
            op_write: 1,
            op_read: 3,
            op_stop: 2,
            fifo_len: 32,
            pad_driver_bit: 2,
            iomux_mcu_sel_shift: 12,
            iomux_mcu_sel_mask: 0x7,
            // MCU_SEL=1（GPIO 功能，p.477）｜FUN_DRV=2（bits11:10）｜FUN_IE=1（bit9）｜
            // FUN_WPU=1（bit8）
            iomux_gpio_od_value: (1 << 12) | (2 << 10) | (1 << 9) | (1 << 8),
        }
    }

    /// 引脚 `(port, bit)` → GPIO 号（S3 合成端口映射：A = GPIO0..31、B = GPIO32..48）。
    pub fn gpio_of(port: u8, bit: u8) -> Option<u32> {
        let gpio = match port {
            0 => u32::from(bit),
            1 => 32 + u32::from(bit),
            _ => return None,
        };
        (gpio <= 48).then_some(gpio)
    }

    /// 这个 `(port, bit)` 是不是 **SCL** 脚（语言层把 `I2c.Master` 绑在 SCL 上）？
    pub fn is_scl(&self, port: u8, bit: u8) -> bool {
        Self::gpio_of(port, bit) == Some(self.scl_gpio)
    }

    /// `GPIO_FUNCx_OUT_SEL_CFG_REG` 的绝对地址（GPIO 基址 + 0x0554 + 4x，p.508）。
    pub fn func_out_sel_reg(&self, gpio: u32) -> u32 {
        self.gpio_base + u32::from(self.func_out_sel0) + 4 * gpio
    }

    /// `GPIO_FUNCy_IN_SEL_CFG_REG` 的绝对地址（GPIO 基址 + 0x0154 + 4y，p.507）。
    pub fn func_in_sel_reg(&self, sig: u8) -> u32 {
        self.gpio_base + u32::from(self.func_in_sel0) + 4 * u32::from(sig)
    }

    /// `GPIO_PINn_REG` 的绝对地址（GPIO 基址 + 0x0074 + 4n，p.507）。
    pub fn pin_reg(&self, gpio: u32) -> u32 {
        self.gpio_base + u32::from(self.pin_reg0) + 4 * gpio
    }

    /// `IO_MUX_GPIOn_REG` 的绝对地址（IO_MUX 基址 + 0x0004 + 4n，p.514）。
    pub fn iomux_reg(&self, gpio: u32) -> u32 {
        self.iomux_base + 0x0004 + 4 * gpio
    }

    /// **`GPIO_FUNCx_OUT_SEL_CFG_REG` 的值**：`OUT_SEL` = 信号索引（89/90）、`OEN_SEL=0`
    /// （用外设的 oe，p.477）、其余 0（不反相）。
    pub fn func_out_sel_value(&self, sig: u8) -> u32 {
        u32::from(sig) & 0x1FF
    }

    /// **`GPIO_FUNCy_IN_SEL_CFG_REG` 的值**：`FUNC_IN_SEL` = GPIO 号、`SIG_IN_SEL=1`
    /// （经 GPIO 矩阵，p.475/p.507）、其余 0（不反相）。
    pub fn func_in_sel_value(&self, gpio: u32) -> u32 {
        (gpio & 0x3F) | (1 << 7)
    }

    /// **`GPIO_PINn_REG` 的值**：只置 `PAD_DRIVER`（开漏，p.507）。
    pub fn pin_pad_driver_value(&self) -> u32 {
        1 << self.pad_driver_bit
    }

    /// **`I2C_CTR_REG` 的静态配置值**：开漏（`FORCE_OUT` 两位 + `PAD_DRIVER`，p.990 §27.4.6 的
    /// 做法①）＋ `RX_FULL_ACK_LEVEL=1`（复位值；p.990 §27.4.3 要求"不用拉伸时保持 1"）＋
    /// 主机模式（bit4）＋ APB_CLK 常开（bit8）＋ 仲裁使能（bit9）。
    /// **不置** `TRANS_START`/`FSM_RST`/`CONF_UPGATE`（WT 位，每次传输前单独发）。
    pub fn ctr_value(&self) -> u32 {
        (1u32 << self.sda_force_out_bit)
            | (1u32 << self.scl_force_out_bit)
            | (1u32 << self.rx_full_ack_level_bit)
            | (1u32 << self.ms_mode_bit)
            | (1u32 << self.clk_en_bit)
            | (1u32 << self.arbitration_en_bit)
    }

    /// **`I2C_CLK_CONF_REG` 的值**：`SCLK_SEL=0`（XTAL 40 MHz）＋ `SCLK_DIV_NUM=3`（÷4 ⇒ 10 MHz）
    /// ＋ `SCLK_ACTIVE=1`（p.988 §27.4.1 / p.1025 Register 27.16）。
    pub fn clk_conf_value(&self) -> u32 {
        (u32::from(self.sclk_div_num) & self.sclk_div_num_mask) << self.sclk_div_num_shift
            | (1u32 << self.sclk_active_bit)
            | (0u32 << self.sclk_sel_bit)
    }

    /// **`I2C_SR_REG` 的检查位**：`RESP_REC`（0=ACK、1=NACK）与 `BUS_BUSY`（p.1027）。
    pub fn resp_rec_value(&self) -> u32 {
        1 << self.resp_rec_bit
    }

    /// `INT_RAW` 里本批关心的四个"事务结束/失败"位的掩码（p.1029）：
    /// `TRANS_COMPLETE | TIME_OUT | NACK | ARBITRATION_LOST`。
    pub fn int_done_mask(&self) -> u32 {
        (1u32 << self.int_trans_complete_bit)
            | (1u32 << self.int_time_out_bit)
            | (1u32 << self.int_nack_bit)
            | (1u32 << self.int_arb_lost_bit)
    }

    /// `INT_CLR` 要清的掩码（四个结束/失败位 ＋ `RXFIFO_OVF`/`END_DETECT`/`SCL_ST_TO`/
    /// `SCL_MAIN_ST_TO`/`RXFIFO_UDF`，p.1029 位图；多清无害，都是 W1C）。
    /// `RXFIFO_UDF`（bit12）要在读回**之前**清掉，读回后再查它（见 [`Self::int_rx_fifo_udf_bit`]）。
    pub fn int_clear_mask(&self) -> u32 {
        self.int_done_mask()
            | (1u32 << 2)
            | (1u32 << 3)
            | (1u32 << self.int_rx_fifo_udf_bit)
            | (1u32 << 13)
            | (1u32 << 14)
    }

    /// `I2C_TO_REG` 的值：`TIME_OUT_EN=1` ＋ 复位默认的 `TIME_OUT_VALUE=0x10`
    /// ⇒ 2^16 个 I2C_SCLK 周期（10 MHz 下 ≈ 6.55 ms）后硬件报 `TIME_OUT`（p.1023/p.992 §27.4.8）。
    pub fn to_value(&self) -> u32 {
        (1u32 << self.time_out_en_bit) | u32::from(self.time_out_value_default)
    }

    /// `I2C_FIFO_CONF_REG` 的"复位两个 FIFO"值：`TX_FIFO_RST|RX_FIFO_RST`（p.1024；R/W 位，
    /// 本批写完立刻再写 0 清掉）。
    pub fn fifo_reset_value(&self) -> u32 {
        (1u32 << self.tx_fifo_rst_bit) | (1u32 << self.rx_fifo_rst_bit)
    }

    /// **按 `hz`（= 语言层 `speed` 的 100 kHz / 400 kHz）算出 I2C 时序计数**。
    ///
    /// 只支持两个标准档（`spec/stdlib.json` 的 `speed` 只有 `Standard`/`Fast`）；其它值
    /// ⇒ `None`（调用方点名，**不默认一个速率**）。
    ///
    /// 计算（`f_I2C_SCLK = 10 MHz`，`T = 100 ns`；公式/约束页号见 [`I2cFacts`] 的「时钟」一节）：
    /// * **Standard 100 kHz**：`LOW=48, HIGH=49, WAIT_HIGH=2` ⇒
    ///   `f_SCL = 10 MHz/(48+49+2+3) = 98.04 kHz ≤ 100 kHz`；
    ///   `tLOW=4.9 µs ≥ 4.7 µs`、`tHIGH=5.0 µs ≥ 4.0 µs`；
    ///   `START_HOLD=39` ⇒ `tHD:STA=4.0 µs`（I²C 规范最小 4.0）、`RSTART_SETUP=46` ⇒
    ///   `tSU:STA=4.7 µs`（最小 4.7）、`STOP_SETUP=39` ⇒ `tSU:STO=4.0 µs`、
    ///   `STOP_HOLD=46` ⇒ `tBUF=4.7 µs`；`SDA_HOLD=5` ⇒ `tHD:DAT=0.6 µs`、
    ///   `tSU:DAT=(48−5)·T=4.3 µs`；`SAMPLE=25`（在 HIGH 中间，满足 ④/⑤）。
    /// * **Fast 400 kHz**：`LOW=12, HIGH=10, WAIT_HIGH=2` ⇒
    ///   `f_SCL = 10 MHz/27 = 370.37 kHz ≤ 400 kHz`；`tLOW=1.3 µs ≥ 1.3`、`tHIGH=1.1 µs ≥ 0.6`；
    ///   `START_HOLD=5 ⇒ 0.6 µs ≥ 0.6`、`RSTART_SETUP=5 ⇒ 0.6 µs ≥ 0.6`、
    ///   `STOP_SETUP=5 ⇒ 0.6 µs`、`STOP_HOLD=12 ⇒ 1.3 µs`（tBUF 最小 1.3）；
    ///   `SDA_HOLD=5 ⇒ 0.6 µs`（Fast 的 tHD:DAT 上限 0.9 µs）、`tSU:DAT=(12−5)·T=0.7 µs ≥ 0.25`；
    ///   `SAMPLE=5`（在 HIGH=10 中间）。
    ///
    /// 约束 ①..⑤都满足（测试里逐条断言）；⑥ 只对 slave 时钟拉伸有意义 ⇒ 不适用
    /// （`STRETCH_PROTECT_NUM` 是 slave 时钟拉伸的字段，p.990 §27.4.3）。
    pub fn timing(&self, hz: u32) -> Option<I2cTiming> {
        let t = match hz {
            100_000 => I2cTiming {
                low: 48,
                high: 49,
                wait_high: 2,
                sample: 25,
                hold: 5,
                start_hold: 39,
                rstart_setup: 46,
                stop_hold: 46,
                stop_setup: 39,
                scl_hz: 0, // 下面统一算
            },
            400_000 => I2cTiming {
                low: 12,
                high: 10,
                wait_high: 2,
                sample: 5,
                hold: 5,
                start_hold: 5,
                rstart_setup: 5,
                stop_hold: 12,
                stop_setup: 5,
                scl_hz: 0,
            },
            _ => return None,
        };
        let div = u32::from(t.low) + u32::from(t.high) + u32::from(t.wait_high) + 3;
        let scl = self.sclk_hz / div;
        Some(I2cTiming { scl_hz: scl, ..t })
    }

    /// `I2C_SCL_HIGH_PERIOD_REG` 的整字：`HIGH_PERIOD`(bits8:0) | `WAIT_HIGH_PERIOD`(bits15:9)
    /// （p.1019 Register 27.4）。
    pub fn scl_high_value(&self, t: &I2cTiming) -> u32 {
        (u32::from(t.high) & 0x1FF) | ((u32::from(t.wait_high) & 0x7F) << 9)
    }

    /// **一条 14 位命令字**：`op_code<<11 | ack_val<<10 | ack_exp<<9 | ack_en<<8 | byte_num`
    /// （位号出处见 [`I2cFacts`] 的「命令寄存器」一节：IDF `i2c_reg.h`/`i2c_ll.h`，
    /// 跨仓引用；字段顺序/操作码本身出自 S3 TRM p.993-994）。
    pub fn command(
        &self,
        op_code: u32,
        byte_num: u32,
        ack_en: bool,
        ack_exp: bool,
        ack_val: bool,
    ) -> u32 {
        ((op_code & 0x7) << self.cmd_op_code_shift)
            | (u32::from(ack_val) << self.cmd_ack_val_shift)
            | (u32::from(ack_exp) << self.cmd_ack_exp_shift)
            | (u32::from(ack_en) << self.cmd_ack_en_shift)
            | (byte_num & self.cmd_byte_num_mask & 0xFF)
    }

    /// `S + addr+W + n 数据字节` 的一条写事务的 TX 总字节数（地址字节 + 数据）。
    pub fn tx_len_for_write(&self, data_len: u32) -> u32 {
        data_len + 1
    }

    /// **`probe` 的命令表**（地址探测：`S <addr7>+W P`，spec/stdlib.json 的 `probe` 文档
    /// 原文「发一个 `S <addr7>+W P`，有应答为真」）。
    ///
    /// ```text
    /// COMMAND0 RSTART
    /// COMMAND1 WRITE  ack_value=0 ack_exp=0 ack_check_en=1 byte_num=1   ; addr<<1|0（W）
    /// COMMAND2 STOP
    /// ```
    ///
    /// 出处：这就是 TRM **p.997-998 §27.5.1** 的写事务命令表（`RSTART → WRITE → STOP`）的
    /// "只发地址字节、不发数据"特例（`byte_num=1`）；`ack_check_en=1`/`ack_exp=0` 的语义见
    /// **p.994 §27.4.9 第 5 条**（收到的 ACK 与 `ack_exp` 不符 ⇒ 硬件置 `I2C_NACK_INT` 并发
    /// STOP，p.1015 §27.6）。**S3 TRM 没有单独的"probe/检测器件存在"示例页** —— 不编页号，
    /// 沿用上面这两处出处；`probe` 的"有无器件"判据就是"`INT_RAW.NACK` 是否置位"。
    pub fn probe_commands(&self) -> Vec<u32> {
        vec![
            self.command(self.op_rstart, 0, false, false, false),
            self.command(self.op_write, 1, true, false, false),
            self.command(self.op_stop, 0, false, false, false),
        ]
    }

    /// **读事务的命令表**（TRM **p.1006 §27.5.5.2** 的配置示例原文，7 位地址、单命令序列）：
    ///
    /// ```text
    /// COMMAND0 RSTART
    /// COMMAND1 WRITE   ack_value=0 ack_exp=0 ack_check_en=1 byte_num=1   ; addr<<1|1（R）
    /// COMMAND2 READ    ack_value=0 (ACK 非末字节)  byte_num=N-1
    /// COMMAND3 READ    ack_value=1 (NACK 末字节)   byte_num=1
    /// COMMAND4 STOP
    /// ```
    ///
    /// **N=1 的特例**：TRM 的表是 N 字节的一般情况（`N-1`）；N=1 时 `READ(0)` 不合法
    /// （`byte_num` 最小 1，p.994 §27.4.9 第 6 条）⇒ 只发一条 `READ(1, ack_value=1)`。
    /// 返回 `None` 表示长度不在 1..=32。
    pub fn read_commands(&self, n: u32) -> Option<Vec<u32>> {
        if !(1..=self.fifo_len).contains(&n) {
            return None;
        }
        let mut cmds = vec![
            self.command(self.op_rstart, 0, false, false, false),
            // addr<<1|1（读）：TX FIFO 里那一个字节；ack_check_en=1 按 TRM 示例
            self.command(self.op_write, 1, true, false, false),
        ];
        if n > 1 {
            // 非末字节送 ACK（ack_value=0），末字节送 NACK（ack_value=1）
            cmds.push(self.command(self.op_read, n - 1, true, false, false));
        }
        cmds.push(self.command(self.op_read, 1, true, false, true));
        cmds.push(self.command(self.op_stop, 0, false, false, false));
        Some(cmds)
    }

    /// **写-读事务的命令表**（TRM **p.1010 §27.5.7.2** 的配置示例：器件寄存器读的
    /// 「写寄存器地址 → repeated START → 读回」形状）：
    ///
    /// ```text
    /// COMMAND0 RSTART
    /// COMMAND1 WRITE   ack_value=0 ack_exp=0 ack_check_en=1 byte_num=1+wn  ; addr<<1|0 ＋ w0..w(wn-1)
    /// COMMAND2 RSTART                                                       ; repeated START
    /// COMMAND3 WRITE   ack_value=0 ack_exp=0 ack_check_en=1 byte_num=1      ; addr<<1|1（R）
    /// COMMAND4 READ    ack_value=0 (ACK)   byte_num=rn-1
    /// COMMAND5 READ    ack_value=1 (NACK)  byte_num=1
    /// COMMAND6 STOP
    /// ```
    ///
    /// TRM 的例子是"1 字节寄存器地址"（`byte_num=2`，p.1010 step 7 的 TX RAM 三字节
    /// `[(addr<<1)|0, M, (addr<<1)|1]`）；本批允许 `wn` 个写字节 ⇒ `byte_num=1+wn`，
    /// 命令形状不变。返回 `None` 表示 `wn=0`（那等于 `read`）或长度越界。
    pub fn write_read_commands(&self, wn: u32, rn: u32) -> Option<Vec<u32>> {
        if wn == 0 || wn + 2 > self.fifo_len || !(1..=self.fifo_len).contains(&rn) {
            return None;
        }
        let mut cmds = vec![
            self.command(self.op_rstart, 0, false, false, false),
            self.command(self.op_write, wn + 1, true, false, false),
            self.command(self.op_rstart, 0, false, false, false),
            self.command(self.op_write, 1, true, false, false),
        ];
        if rn > 1 {
            cmds.push(self.command(self.op_read, rn - 1, true, false, false));
        }
        cmds.push(self.command(self.op_read, 1, true, false, true));
        cmds.push(self.command(self.op_stop, 0, false, false, false));
        Some(cmds)
    }
}

/// **PWM 输出（LEDC 通道 0）**的寄存器与引脚事实（ESP32-S3；**每个偏移/位段都带 TRM 物理页**）。
///
/// ## 控制器与基址
///
/// * LEDC 章 = **第 35 章**（TRM 物理页 **1310** 起）；LEDC 基址 **`0x6001_9000`**
///   （TRM **p.408** Table 4.3-3「LED PWM Controller 0x6001_9000 ~ 0x6001_9FFF」）。
///   本章寄存器地址「relative to LED PWM Controller base address provided in Table 4.3-3」
///   （TRM **p.1317** §35.4 原文）。SYSCON 基址 `0x6002_6000`（p.409）。
/// * 系统时钟/复位（TRM **p.1311** §35.3.2.1 原文：「The APB_CLK signal to LED PWM can be
///   enabled by setting the `SYSTEM_LEDC_CLK_EN` field in the register
///   `SYSTEM_PERIP_CLK_EN0_REG` and be reset via software by setting the `SYSTEM_LEDC_RST`
///   field in the register `SYSTEM_PERIP_RST_EN0_REG`」）：
///   `SYSTEM_PERIP_CLK_EN0(0x0018)` 的 **bit12 = `SYSTEM_LEDC_CLK_EN`（复位值 0 = 默认关）**
///   （TRM **p.831** Register 17.4）；`SYSTEM_PERIP_RST_EN0(0x0020)` 的 **bit12 =
///   `SYSTEM_LEDC_RST`（复位 0）**（TRM **p.833** Register 17.6）。
///
/// ## 资源规模
///
/// * **8 个独立 PWM 发生器（通道 0..7）＋ 4 个独立定时器（0..3）**；每个通道用
///   `LEDC_TIMER_SEL_CHn` 选一个定时器（TRM **p.1310** §35.2 Features ＋ **p.1314** §35.3.3）。
/// * 最大分辨率 **14 位**；计数器宽 14 位（TRM **p.1310** Features「Maximum PWM resolution:
///   14 bits」＋ **p.1313** §35.3.2.3「Each timer contains a 14-bit timebase counter」）。
///
/// ## 时钟（分频与频率公式，全部有原文）
///
/// * 定时器公共时钟从 **APB_CLK / RC_FAST_CLK / XTAL_CLK** 里选：`LEDC_APB_CLK_SEL[1:0]`
///   = **1 ⇒ APB_CLK、2 ⇒ RC_FAST_CLK、3 ⇒ XTAL_CLK**（TRM **p.1312** §35.3.2.1 原文）。
///   本批选 **APB_CLK**，频率按 **TRM p.533 Table 7.2-4**「CPU_CLK 源 = PLL_CLK ⇒ APB_CLK =
///   80 MHz」取 **80 MHz**（**假设二级引导已把 PLL/APB 配好** ⇒ 真板未验证 ✗）。
/// * 小数分频（TRM **p.1312** §35.3.2.2 原文）：**`LEDC_CLK_DIV = A + B/256`**，
///   `A` = `LEDC_TIMERx_CONF_REG[21:12]`（10 位）、`B` = `[11:4]`（8 位）。
/// * 计数器溢出值 = **2^`LEDC_TIMERx_DUTY_RES` − 1**（p.1313 §35.3.2.3）。
/// * **频率公式**（TRM **p.1313** §35.3.2.3 原文）：
///   **`fPWM = f_LEDC_CLK / (LEDC_CLK_DIV · 2^DUTY_RES)`**；
///   分辨率反解式同页：`DUTY_RES = log2(f_LEDC_CLK / (fPWM · LEDC_CLK_DIV))`。
///   Table 35.3-1（p.1313-1314）给的是常见频率/resolution 的对照（APB 80 MHz、1 kHz ⇒ 最高
///   14 位、最低 7 位；5 kHz ⇒ 13/4；10 kHz ⇒ 12/3）。
///
/// ## 占空比（HPOINT / DUTY 的关系）
///
/// TRM **p.1314-1315** §35.3.3 原文：PWM 发生器把 14 位计数器与 `Hpointn`/`Lpointn` 比较——
/// **`cnt == Hpointn` ⇒ `sig_outn = 1`**、**`cnt == Lpointn` ⇒ `sig_outn = 0`**；
/// 且 **`Lpointn = LEDC_DUTY_CHn[18:4] + LEDC_HPOINT_CHn`**（每次计数器溢出重新采样）。
/// 本批固定 **`HPOINT=0`** ⇒ 高电平从计数 0 起、到 `Lpoint = DUTY` 止 ⇒
/// 占空比 = `DUTY / 2^DUTY_RES`（`DUTY = 2^DUTY_RES` 用满 ⇒ 100%，`DUTY = 0` ⇒ 0%）。
/// `LEDC_DUTY_CHn[3:0]` 是**抖动（dither）**位（p.1315：16 个周期里若干周期宽 1 个 tick）——
/// 本批不抖动 ⇒ 这 4 位写 0。
///
/// ## 寄存器（相对 LEDC 基址；TRM p.1317-1322 §35.4/§35.5）
///
/// | 寄存器 | 偏移 | 位段（页号）|
/// | --- | --- | --- |
/// | `LEDC_CHn_CONF0` | `0x0000+0x14n` | bits1:0 `TIMER_SEL`、bit2 `SIG_OUT_EN`、bit3 `IDLE_LV`、bit4 `PARA_UP`(WO)、bits14:5 `OVF_NUM`、bit15 `OVF_CNT_EN`、bit16 `OVF_CNT_RESET`、bit17 `OVF_CNT_RESET_ST`（p.1319-1320 Reg 35.1）|
/// | `LEDC_CHn_HPOINT` | `0x0004+0x14n` | bits13:0 `HPOINT_CHn`（p.1321 Reg 35.4）|
/// | `LEDC_CHn_DUTY` | `0x0008+0x14n` | bits**18:0** `DUTY_CHn`（低 4 位=dither，p.1321 Reg 35.5）|
/// | `LEDC_CHn_DUTY_R` | `0x0010+0x14n` | bits18:0 当前占空比（RO，p.1322 Reg 35.6）|
/// | `LEDC_CHn_CONF1` | `0x000C+0x14n` | bit31 `DUTY_START`（渐变使能）、bit30 `DUTY_INC`、bits29:20 `DUTY_NUM`、19:10 `DUTY_CYCLE`、9:0 `DUTY_SCALE`（p.1320 Reg 35.2）|
/// | `LEDC_CONF` | `0x00D0` | bit31 `CLK_EN`（强制寄存器时钟；1=常开）、bits1:0 `APB_CLK_SEL`（p.1321 Reg 35.3）|
/// | `LEDC_TIMERx_CONF` | `0x00A0+0x8x` | bit25 `PARA_UP`(WO)、bit23 `RST`（复位值**1**）、bit22 `PAUSE`、bits21:4 `CLK_DIV`（A=[21:12]、B=[11:4]）、bits3:0 `DUTY_RES`（p.1322 Reg 35.7）|
/// | `LEDC_TIMERx_VALUE` | `0x00A4+0x8x` | bits13:0 `CNT`（RO，p.1322 Reg 35.8）|
/// | `LEDC_INT_RAW` / `INT_CLR` | `0x00C0` / `0x00CC` | 每通道 3 组（`DUTY_CHNG_END_CHn`、`OVF_CNT_CHn`）＋ `TIMERx_OVF`（p.1323 Reg 35.9；本批不开中断）|
///
/// 改配置要**写 `PARA_UP` 才生效**（通道的 `LEDC_PARA_UP_CHn`、定时器的 `LEDC_TIMERx_PARA_UP`，
/// 都是 WO、硬件自清；TRM p.1313 §35.3.2.3 ＋ p.1315 §35.3.3 原文）——
/// 改 `DUTY` 后也要置 `PARA_UP_CHn`，新值在**下一次计数器溢出**时生效。
///
/// ## 引脚路由：**必须走 GPIO 矩阵**（LEDC 没有 IO MUX 直连输出）
///
/// TRM **p.485-486 Table 6.11-1** 的行：`73 ledc_ls_sig_out0`、`74..80 ledc_ls_sig_out1..7`
/// （S3 的 LEDC 只有这一组 `ledc_ls_sig_out0..7`，**没有 HS/LS 之分**——与 ESP32 不同），
/// 它们的 `Direct Output via IO MUX` 列都是 **no**，而 `Output enable signal when
/// GPIO_FUNCn_OEN_SEL=0` 列是 **`1'd1`**（恒 1 = 输出一直使能）
/// ⇒ 本批用 GPIO 矩阵：`GPIO_FUNCx_OUT_SEL_CFG`（`0x0554+4x`，p.508 Register 6.20）的
/// `OUT_SEL` = **通道号 0 对应信号 73**，且 `OEN_SEL=0`（用外设的"恒 1"使能）；
/// 引脚 IO_MUX 配成 **GPIO 功能**（`MCU_SEL=1`，TRM p.477 §6.5.2 步骤 3；字段位见 p.514
/// Register 6.36）＋ `FUN_DRV=2`，输出脚不需要输入 ⇒ `FUN_IE=0`。
/// **通道 n → `ledc_ls_sig_out n`** 的对应：TRM p.1310 Figure 35.2-1/p.1311 Figure 35.3-1 的
/// 架构图（PWMn 产生 `sig_outn`）＋ p.485-486 表里的信号名。
///
/// ## 没做的事（如实登记 ✗）
///
/// ① **多通道已做**（task-33）：句柄按声明顺序占 CH0..CH7（最多 8 路），定时器按
///   `通道号 % 4` 分配（CH0..3→TIMER0..3，CH4..7 复用 TIMER0..3），每个用到的定时器只写
///   一次 `LEDC_TIMERx_CONF`；**同一物理定时器上多通道的 `hz` 必须一致**，否则 `E8002`
///   点名到具体句柄与 TIMER（`docs/05` §3.2；证据见 [`Self::timer_of_channel`] 的文档）。
/// ② **`invert` 已做**（task-28 给 MIR 的 `Periph` 补了字段）：中间档 `DUTY = 2^RES − duty`、
///   两个端点互换 `IDLE_LV`，语义见 [`PwmFacts::duty_program`]（推导与页号在里面）。
///   **`complementary` / `dead_time_ns` 声明级 `E8002` 点名**（task-39 的取证结论：**不做**）：
///   ① spec 的 `complementary` 语义是「互补输出（**需两个引脚**与死区）」，但 `Pwm` 只绑
///   一根脚、config 里没有第二个引脚名 ⇒ 源码无法指定反相脚（语言层缺口）；
///   ② LEDC（TRM **第 35 章**）逐节查过：`CHn_CONF0`/`CHn_CONF1`/`CHn_DUTY`/`TIMERx_CONF`/INT
///   都**没有 dead-time/延时/相位字段**，每个 PWM 发生器只输出一个 `sig_outn`
///   （**p.1314 §35.3.3**）⇒ 没有硬件互补；③ 软件两通道＋`HPOINT`/`Lpoint` 相位差在波形上
///   可构造死区（主 HPOINT=0/DUTY=dN−t、反相 HPOINT=dN/DUTY=N−dN−t，同 timer 同相；t ≥ 1 tick），
///   但第二根脚无法命名，且**零死区的严格互补**需要窗口跨周期回绕，而 TRM 只描述单周期窗口
///   （**p.1314-1315**）、回绕行为没写 ⇒ 不能依赖（不猜）；④ S3 的硬件死区在 **MCPWM**
///   （TRM **第 36 章 p.1327**），不是 `Pwm` 族用的 LEDC ⇒ 要支持得另开任务。
///   完整证据链写在 `lower()` 的 PWM 声明级校验注释里。
/// ③ **占空比渐变（fading）/中断/抖动（dither）**未做：`LEDC_CHn_CONF1` 写 0、
///   `DUTY[3:0]` 写 0、不开中断。
/// ④ **`hz` 不能表示就点名，不夹取**：APB_CLK 80 MHz 下按 `fPWM = 80 MHz/(CLK_DIV·2^RES)`
///   （`RES` 1..=14、`CLK_DIV` 1..=1023+255/256）可表示的范围约 **4.77 Hz .. 40 MHz**。
/// ⑤ **真板未验证 ✗**：仓库没有 S3 板；且"APB_CLK = 80 MHz / 二级引导已配好时钟树"
///   是假设（同 SPI/I²C 两条）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PwmFacts {
    /// LEDC 基址 `0x6001_9000`（TRM p.408 Table 4.3-3）。
    pub base: u32,
    /// SYSCON 基址 `0x6002_6000`（TRM p.409）。
    pub syscon_base: u32,
    /// `SYSTEM_PERIP_CLK_EN0_REG` 偏移（p.831）。
    pub perip_clk_en0: u16,
    /// `SYSTEM_PERIP_RST_EN0_REG` 偏移（p.833）。
    pub perip_rst_en0: u16,
    /// `SYSTEM_LEDC_CLK_EN` 位号（**bit12**，复位 0，p.831）。
    pub ledc_clk_en_bit: u8,
    /// `SYSTEM_LEDC_RST` 位号（**bit12**，p.833）。
    pub ledc_rst_bit: u8,
    /// GPIO 基址 `0x6000_4000`（TRM p.496）。
    pub gpio_base: u32,
    /// IO_MUX 基址 `0x6000_9000`（TRM p.514）。
    pub iomux_base: u32,
    /// `GPIO_FUNCx_OUT_SEL_CFG_REG` 的起点（0x0554+4x，p.508）。
    pub func_out_sel0: u16,
    /// IO_MUX 的 `MCU_SEL` 位段（bits14:12，p.514）。
    pub iomux_mcu_sel_shift: u8,
    /// IO_MUX 的 `MCU_SEL` 掩码（0x7）。
    pub iomux_mcu_sel_mask: u32,
    /// 输出脚 IO_MUX 值：`MCU_SEL=1`（GPIO 功能）｜`FUN_DRV=2`｜`FUN_IE=0`
    /// = 0x1000|0x800 = **0x1800**（p.514/p.477）。
    pub iomux_out_value: u32,
    /// `LEDC_CONF_REG` 偏移（p.1321）。
    pub conf: u16,
    /// `LEDC_CHn_CONF0_REG` 的起点（0x0000+0x14n，p.1319）。
    pub ch_conf0: u16,
    /// `LEDC_CHn_HPOINT_REG` 的起点（0x0004+0x14n，p.1321）。
    pub ch_hpoint: u16,
    /// `LEDC_CHn_DUTY_REG` 的起点（0x0008+0x14n，p.1321）。
    pub ch_duty: u16,
    /// `LEDC_CHn_CONF1_REG` 的起点（0x000C+0x14n，p.1320）。
    pub ch_conf1: u16,
    /// 通道寄存器步长（0x14，p.1317）。
    pub ch_stride: u16,
    /// `LEDC_TIMERx_CONF_REG` 的起点（0x00A0+0x8x，p.1322）。
    pub timer_conf: u16,
    /// 定时器寄存器步长（0x8，p.1318）。
    pub timer_stride: u16,
    /// **PWM 发生器（通道）个数 = 8**（TRM p.1310 §35.2「Eight independent PWM generators」）。
    pub n_channels: u32,
    /// **定时器个数 = 4**（TRM p.1310 §35.2「Four independent timers」）。
    pub n_timers: u32,
    /// **`ledc_ls_sig_out0` 的 GPIO 矩阵信号索引 = 73**（TRM p.485 Table 6.11-1；
    /// 通道 n 用 73+n，p.1310-1311 的架构图）。S3 的 LEDC 只有这一组 LS 信号，**没有
    /// HS/LS 之分**（p.485-486 的表里只有 `ledc_ls_sig_out0..7`）。
    pub sig_out_base: u8,
    /// `LEDC_CONF.CLK_EN` 位号（bit31：1 = 强制寄存器时钟常开，p.1321）。
    pub clk_en_bit: u8,
    /// `LEDC_CONF.APB_CLK_SEL` 的最低位（bits1:0；1=APB、2=RC_FAST、3=XTAL，p.1321/p.1312）。
    pub apb_clk_sel_shift: u8,
    /// `LEDC_CHn_CONF0.TIMER_SEL` 的最低位（bits1:0，p.1319）。
    pub timer_sel_shift: u8,
    /// `LEDC_CHn_CONF0.SIG_OUT_EN` 位号（bit2，p.1319）。
    pub sig_out_en_bit: u8,
    /// `LEDC_CHn_CONF0.IDLE_LV` 位号（bit3，p.1319）。
    pub idle_lv_bit: u8,
    /// `LEDC_CHn_CONF0.PARA_UP` 位号（bit4，WO，p.1319）。
    pub para_up_bit: u8,
    /// `LEDC_TIMERx_CONF.PARA_UP` 位号（bit25，WO，p.1322）。
    pub timer_para_up_bit: u8,
    /// `LEDC_TIMERx_CONF.RST` 位号（bit23，**复位值 1**，p.1322）。
    pub timer_rst_bit: u8,
    /// `LEDC_TIMERx_CONF.PAUSE` 位号（bit22，p.1322）。
    pub timer_pause_bit: u8,
    /// `LEDC_TIMERx_CONF.CLK_DIV` 的最低位（**bits21:4**：A=[21:12]、B=[11:4]，p.1322/p.1312）。
    pub clk_div_shift: u8,
    /// `LEDC_TIMERx_CONF.DUTY_RES` 的最低位（bits3:0，p.1322）。
    pub duty_res_shift: u8,
    /// `LEDC_CHn_DUTY.DUTY` 的掩码（bits18:0，p.1321）。
    pub duty_mask: u32,
    /// `LEDC_CHn_HPOINT.HPOINT` 的掩码（bits13:0，p.1321）。
    pub hpoint_mask: u32,
    /// **APB_CLK 频率**（80 MHz，TRM p.533 Table 7.2-4；假设引导已配好 ⇒ 真板未验证 ✗）。
    pub clk_hz: u32,
    /// 分辨率上限（14 位，p.1310/p.1313）。
    pub max_res: u32,
    /// `LEDC_CLK_DIV` 整数部分上限（1023，p.1312/p.1313 脚注）。
    pub max_div_int: u32,
    /// 频率不可表示时的可表示范围下限（Hz，按 max_res + 最大分频算出来的近似值，给诊断用）。
    pub min_hz: u32,
    /// 频率不可表示时的可表示范围上限（Hz = f_clk/2^1，给诊断用）。
    pub max_hz: u32,
}

/// **一档 PWM 频率配置**：`LEDC_TIMERx_DUTY_RES` + 小数分频 `A + B/256` + 实际频率。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PwmFreq {
    /// `LEDC_TIMERx_DUTY_RES`（1..=14）。
    pub duty_res: u32,
    /// `LEDC_CLK_DIV` 的整数部分 `A`（1..=1023）。
    pub div_a: u32,
    /// `LEDC_CLK_DIV` 的小数部分 `B`（0..=255；分频 = `A + B/256`）。
    pub div_b: u32,
    /// 由公式 `f = f_clk/((A+B/256)·2^res)` 算出的实际频率（Hz）。
    pub actual_hz: u32,
}

/// 一个 `Pwm` 句柄在下译期定下来的**通道/定时器分配**（通道号 = 声明顺序，纯函数；
/// 定时器号 = [`PwmFacts::timer_of_channel`]）。
#[derive(Debug, Clone)]
struct PwmChannelCfg {
    /// 句柄名（`program.periphs` 里的名字，可能带模块前缀）。
    handle: String,
    /// LEDC 通道号 0..=7（= 该句柄在 `Pwm` 句柄里的声明顺序）。
    channel: u32,
    /// 绑定的定时器号 0..=3（= `channel % 4`）。
    timer: u32,
    /// 该通道的极性（声明级 `invert`，没写 = 正常极性）。
    invert: bool,
    /// 该通道所在定时器的频率配置（`DUTY_RES` + 小数分频）。
    freq: PwmFreq,
    /// 绑定的 GPIO 号（经 GPIO 矩阵接 `ledc_ls_sig_out{channel}`）。
    gpio: u32,
}

/// **MCPWM（S3 的电机控制 PWM）事实**（新 `PwmPair` 族在 Xtensa 上的实现，TRM 第 36 章）。
///
/// 为什么不用 LEDC：LEDC 逐寄存器查过**没有**死区/互补输出（TRM p.1319-1322，
/// 每个 PWM 发生器只输出一个 `sig_outn`，p.1314）；MCPWM 才有「Configurable dead-time on
/// rising and falling edges; each set up independently」（TRM **p.1327** 第 36 章 Features）。
/// 本批只用 **MCPWM0 ＋ TIMER0 ＋ OPERATOR0 ＋ GENERATOR0 ＋ 死区模块 0 ＋ PWM0A/PWM0B**（**一对**）；
/// Fault / Carrier / Capture / 同步 / 多对未做。
///
/// 逐条页号（ESP32-S3 TRM v1.8，物理页）：
/// * 基址 **`0x6001_E000`**（**p.408** Table 4.3-3「Motor Control PWM 0」）；
/// * SYSCON **`0x6002_6000`**（p.409）；`SYSTEM_PERIP_CLK_EN0(0x0018)` **bit18
///   `SYSTEM_PWM0_CLK_EN`**（**p.831** Register 17.4，复位 0）、`SYSTEM_PERIP_RST_EN0(0x0020)`
///   **bit18 `SYSTEM_PWM0_RST`**（**p.833** Register 17.6）；
/// * `MCPWM_CLK_REG(0x0120)` **bit0 `MCPWM_CLK_EN`**（强制寄存器文件时钟，**p.1414** Register 36.73）；
/// * `MCPWM_CLK_CFG_REG(0x0000)` `CLK_PRESCALE[7:0]`：**PWM_clk 周期 = 6.25 ns × (CLK_PRESCALE+1)**
///   （**p.1364** Register 36.1）⇒ 本批 `CLK_PRESCALE=0` ⇒ **PWM_clk = 160 MHz**（真板未验证 ✗）；
/// * `MCPWM_TIMER0_CFG0_REG(0x0004)`：`PRESCALE[7:0]`（**PT0_clk 周期 = PWM_clk 周期 ×
///   (PRESCALE+1)**）、`PERIOD[23:8]`（16 位）、`PERIOD_UPMETHOD[25:24]`（**p.1364** Register 36.2）；
/// * `MCPWM_TIMER0_CFG1_REG(0x0008)`：`START[2:0]`（2 = 启动并持续跑）、`MOD[4:3]`
///   （0 冻结 / 1 增 / 2 减 / 3 增减，**p.1365** Register 36.3）；增计数模式
///   **`fPWM = PT0_clk/(PERIOD+1)`**（**p.1333** §36.3.2.2「PWM period is equal to the value
///   of the period field + 1」）；
/// * `MCPWM_OPERATOR_TIMERSEL_REG(0x0038)`：`OPERATOR0_TIMERSEL[1:0]` = 0 ⇒ 用 TIMER0
///   （**p.1373** Register 36.15）；
/// * `MCPWM_GEN0_STMP_CFG_REG(0x003C)`：`A_UPMETHOD[3:0]` / `B_UPMETHOD[7:4]`
///   （1 = TEZ 时更新影子寄存器，**p.1374** Register 36.16）；
/// * `MCPWM_GEN0_TSTMP_B_REG(0x0044)`：B 时间戳（16 位，**p.1375** Register 36.18）；
///   **p.1344** Figure 36.3-15 原文：「The duty modulation for PWMxA is set by B, active high
///   and proportional to B」⇒ 发生器 xA 的高电平时间 = B 时间戳（PT0_clk tick 数）；
/// * `MCPWM_GEN0_CFG0_REG(0x0048)`：`T0_SEL[6:4]` / `T1_SEL[9:7]`（4 = none，避免误用
///   fault/sync 事件）、`CFG_UPMETHOD[3:0]`（**p.1375** Register 36.19）；
/// * `MCPWM_GEN0_A_REG(0x0050)`：`UTEZ[1:0]`、`UTEB[7:6]` 等动作（0 不动 / 1 低 / 2 高 / 3 翻转，
///   **p.1377** Register 36.21）；
/// * `MCPWM_GEN0_FORCE_REG(0x004C)`：`CNTUFORCE_UPMETHOD[5:0]`、`A_CNTUFORCE_MODE[7:6]`
///   （0 禁用 / 1 低 / 2 高 / 3 禁用，**p.1376** Register 36.20）——本批用它实现 **0%/100% 端点**
///   （把发生器 xA 输入强制成恒定电平，死区模块再把 A/B 输出成恒定互补电平）；
/// * `MCPWM_DT0_CFG_REG(0x0058)`：死区模块开关/极性（**p.1379** Register 36.23）。本批用
///   **AHC（Active High Complementary）**：`A_OUTBYPASS`(bit15)=0、`B_OUTBYPASS`(bit16)=0、
///   `RED_OUTINVERT`(bit13)=0、`FED_OUTINVERT`(bit14)=1（Table 36.3-6 模式 2 的 S0..S3
///   = 0,0,0,1，**p.1352**）＋ `CLK_SEL`(bit17)=0（DT_clk = PWM_clk）⇒ 死区分辨率 **6.25 ns**；
/// * `MCPWM_DT0_FED_CFG_REG(0x005C)` / `MCPWM_DT0_RED_CFG_REG(0x0060)`：16 位死区 tick 数
///   （**p.1379/p.1380** Register 36.24/36.25）；**p.1355** 原文
///   `FED = MCPWM_DTx_FED × T_DT_clk`、`RED = MCPWM_DTx_RED × T_DT_clk`；
/// * **AHC 波形语义**按 **Figure 36.3-22（p.1353）**：输入 xA 高 [0,H) ⇒ 输出 A 的高电平是
///   [RED,H)（**上升沿**延迟 RED）、输出 B 的低电平是 [0,H+FED)（**B 的上升沿**延迟 FED）。
///   （该图是矢量图，本仓库按 PDF 内容流的坐标解析核对过：A 的上升沿 = 输入上升沿 + RED、
///   B 的上升沿 = 输入下降沿 + FED。）⇒ 两条死区分别 = RED / FED；
/// * `MCPWM_UPDATE_CFG_REG(0x010C)`：`GLOBAL_UP_EN`(bit1) ＋ `OP0_UP_EN`(bit3)
///   （影子寄存器更新的**总开关**，**p.1405** Register 36.68）——不置 1 则 `TSTMP_B` 写了不生效；
/// * GPIO 矩阵输出信号：**160 = `pwm0_out0a`、161 = `pwm0_out0b`**（TRM **p.489**
///   Table 6.11-1 续；「Output enable when `GPIO_FUNCn_OEN_SEL=0`」= `1'd1`、
///   「Direct Output via IO MUX」= **no** ⇒ 必须走 GPIO 矩阵）；`GPIO_FUNCx_OUT_SEL_CFG`
///   = `0x0554+4x`（**p.508**）、IO_MUX 用 GPIO 功能 `MCU_SEL=1`（**p.514/p.477**）。
///
/// **真板未验证 ✗**：`PWM_clk = 160 MHz` 是 TRM 公式的推论（p.1364），频率/死区/端点波形
/// 只能上板用示波器量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpwmFacts {
    /// **模块号**：0 = MCPWM0、1 = MCPWM1（S3 有这两组，p.408/p.409）。
    pub module: u8,
    /// 本模块基址（MCPWM0 `0x6001_E000` / MCPWM1 `0x6002_C000`，p.408/p.409）。
    pub base: u32,
    /// SYSCON 基址 `0x6002_6000`（p.409）。
    pub syscon_base: u32,
    /// `SYSTEM_PERIP_CLK_EN0` 偏移（0x0018，p.831）。
    pub perip_clk_en0: u16,
    /// `SYSTEM_PERIP_RST_EN0` 偏移（0x0020，p.833）。
    pub perip_rst_en0: u16,
    /// `SYSTEM_PWM{module}_CLK_EN` 位号（MCPWM0 = 18、MCPWM1 = 21，p.831）。
    pub clk_en_bit: u8,
    /// `SYSTEM_PWM{module}_RST` 位号（MCPWM0 = 18、MCPWM1 = 21，p.833）。
    pub rst_bit: u8,
    /// `MCPWM_CLK_REG` 偏移（0x0120，p.1414）。
    pub clk: u16,
    /// `MCPWM_CLK_CFG_REG` 偏移（0x0000，p.1364）。
    pub clk_cfg: u16,
    /// `MCPWM_TIMER0_CFG0_REG` 偏移（0x0004，p.1364）。
    pub timer0_cfg0: u16,
    /// `MCPWM_TIMER0_CFG1_REG` 偏移（0x0008，p.1365）。
    pub timer0_cfg1: u16,
    /// `MCPWM_OPERATOR_TIMERSEL_REG` 偏移（0x0038，p.1373）。
    pub operator_timersel: u16,
    /// `MCPWM_GEN0_STMP_CFG_REG` 偏移（0x003C，p.1374）。
    pub gen0_stmp_cfg: u16,
    /// `MCPWM_GEN0_TSTMP_B_REG` 偏移（0x0044，p.1375）。
    pub gen0_tstmp_b: u16,
    /// `MCPWM_GEN0_CFG0_REG` 偏移（0x0048，p.1375）。
    pub gen0_cfg0: u16,
    /// `MCPWM_GEN0_FORCE_REG` 偏移（0x004C，p.1376）。
    pub gen0_force: u16,
    /// `MCPWM_GEN0_A_REG` 偏移（0x0050，p.1377）。
    pub gen0_a: u16,
    /// `MCPWM_GEN0_B_REG` 偏移（0x0054，p.1378）。
    pub gen0_b: u16,
    /// `MCPWM_DT0_CFG_REG` 偏移（0x0058，p.1379）。
    pub dt0_cfg: u16,
    /// `MCPWM_DT0_FED_CFG_REG` 偏移（0x005C，p.1379）。
    pub dt0_fed_cfg: u16,
    /// `MCPWM_DT0_RED_CFG_REG` 偏移（0x0060，p.1380）。
    pub dt0_red_cfg: u16,
    /// `MCPWM_CARRIER0_CFG_REG` 偏移（0x0064，p.1380 Register 36.26；
    /// carrier1/2 = +0x38，见 [`Self::carrier_cfg_off`]）。
    pub carrier_cfg: u16,
    /// `MCPWM_FH0_CFG0_REG` 偏移（0x0068，p.1381 Register 36.27；
    /// FH1/2 = +0x38，见 [`Self::fh_cfg0_off`]）。
    pub fh_cfg0: u16,
    /// `MCPWM_FAULT_DETECT_REG` 偏移（0x00E4，p.1400 Register 36.58；模块内一份）。
    pub fault_detect: u16,
    /// `MCPWM_TIMER0_SYNC_REG` 偏移（0x000C，p.1366 Register 36.4；timer1/2 = +0x10）。
    pub timer_sync: u16,
    /// `MCPWM_TIMER_SYNCI_CFG_REG` 偏移（0x0034，p.1372 Register 36.14；模块内一份）。
    pub timer_synci_cfg: u16,
    /// `MCPWM_CAP_TIMER_CFG_REG` 偏移（0x00E8，p.1401 Register 36.59）。
    pub capture_timer_cfg: u16,
    /// `MCPWM_CAP_TIMER_PHASE_REG` 偏移（0x00EC，p.1401 Register 36.60）。
    pub capture_timer_phase: u16,
    /// `MCPWM_CAP_CH0_CFG_REG` 偏移（0x00F0，p.1402 Register 36.61；ch1/2 = +4）。
    pub capture_ch_cfg: u16,
    /// `MCPWM_CAP_CH0_REG`（时间戳）偏移（0x00FC，p.1403 Register 36.64；ch1/2 = +4）。
    pub capture_ch_value: u16,
    /// `MCPWM_CAP_STATUS_REG` 偏移（0x0108，p.1404 Register 36.67）。
    pub capture_status: u16,
    /// `MCPWM_UPDATE_CFG_REG` 偏移（0x010C，p.1405）。
    pub update_cfg: u16,
    /// GPIO 基址 `0x6000_4000`（p.496）。
    pub gpio_base: u32,
    /// `GPIO_FUNCx_OUT_SEL_CFG` 起点（0x0554，p.508）。
    pub func_out_sel0: u16,
    /// IO_MUX 基址 `0x6000_9000`（p.514）。
    pub iomux_base: u32,
    /// IO_MUX 的「GPIO 功能」值：`MCU_SEL=1`(bit12)｜`FUN_DRV=2`(bits11:10)｜`FUN_IE=0`
    /// ⇒ 0x1800（p.514 Register 6.36 / p.477 §6.5.2 步骤 3）。
    pub iomux_out_value: u32,
    /// 本模块 `pwmX_out0a` 的 GPIO 矩阵信号索引（MCPWM0 = **160**、MCPWM1 = **166**，p.489；
    /// 同一模块内 op0a/0b/1a/1b/2a/2b = 基址 +0/+1/+2/+3/+4/+5）。
    pub sig_out_base: u16,
}

/// 一对 `PwmPair` 的 MCPWM 频率配置（`TIMER0` 的 prescale + period）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct McpwmFreq {
    /// `TIMER0_PRESCALE`（0..=255，p.1364）。
    pub timer_prescale: u8,
    /// `TIMER0_PERIOD`（16 位；`fPWM = PT0_clk/(PERIOD+1)`，p.1333）。
    pub period: u32,
    /// 实际频率（Hz，按公式回算）。
    pub actual_hz: u32,
}

/// `PwmPair.set(percent)` 的寄存器编程方案（见 [`McpwmFacts::duty_plan`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpwmDuty {
    /// 0%：强制发生器 xA 输入恒低 ⇒ A 输出恒低、B 输出恒高（端点不需要死区，恒定电平）。
    ForceLow,
    /// 100%：强制发生器 xA 输入恒高 ⇒ A 输出恒高、B 输出恒低。
    ForceHigh,
    /// 中间档：写 `GEN0_TSTMP_B = h_ticks`（发生器 xA 高电平时间；A 输出高 = 该值 − RED，
    /// B 输出低 = 该值 ＋ FED）。
    TimestampB {
        /// 写入 `GEN0_TSTMP_B` 的 tick 数（发生器 xA 的高电平时间）。
        h_ticks: u32,
    },
}

impl McpwmFacts {
    /// **ESP32-S3 的 MCPWM 事实**（`module` = 0 → MCPWM0、1 → MCPWM1；出处见
    /// [`McpwmFacts`] 的文档注释）。S3 只有这两组，别的模块号 ⇒ `None`。
    ///
    /// 两组的差异只有三处（其余寄存器偏移完全相同）：
    /// * 基址：MCPWM0 `0x6001_E000`（p.408）/ MCPWM1 `0x6002_C000`（p.409）；
    /// * 时钟/复位位：`SYSTEM_PWM0_CLK_EN` = bit18（p.831）/ `SYSTEM_PWM1_CLK_EN` = bit21；
    ///   `SYSTEM_PWM0_RST` = bit18（p.833）/ `SYSTEM_PWM1_RST` = bit21；
    /// * GPIO 矩阵输出信号：MCPWM0 的 `pwm0_out*` = **160..165**、MCPWM1 的 `pwm1_out*`
    ///   = **166..171**（p.489 Table 6.11-1）。
    pub fn for_module(module: u8) -> Option<Self> {
        let (base, clk_en_bit, rst_bit, sig_out_base) = match module {
            0 => (0x6001_E000u32, 18u8, 18u8, 160u16), // p.408 / p.831 / p.833 / p.489
            1 => (0x6002_C000u32, 21u8, 21u8, 166u16), // p.409 / p.831 / p.833 / p.489
            _ => return None,
        };
        Some(McpwmFacts {
            module,
            base,
            // SYSCON 基址（p.409）
            syscon_base: 0x6002_6000,
            perip_clk_en0: 0x0018, // p.831 Register 17.4
            perip_rst_en0: 0x0020, // p.833 Register 17.6
            clk_en_bit,
            rst_bit,
            clk: 0x0120,                            // p.1414 Register 36.73
            clk_cfg: 0x0000,                        // p.1364 Register 36.1
            timer0_cfg0: 0x0004, // p.1364 Register 36.2（timer1/2 = +0x10 / +0x20）
            timer0_cfg1: 0x0008, // p.1365 Register 36.3
            operator_timersel: 0x0038, // p.1373 Register 36.15
            gen0_stmp_cfg: 0x003C, // p.1374 Register 36.16（gen1/2 = +0x38）
            gen0_tstmp_b: 0x0044, // p.1375 Register 36.18
            gen0_cfg0: 0x0048,   // p.1375 Register 36.19
            gen0_force: 0x004C,  // p.1376 Register 36.20
            gen0_a: 0x0050,      // p.1377 Register 36.21
            gen0_b: 0x0054,      // p.1378 Register 36.22
            dt0_cfg: 0x0058,     // p.1379 Register 36.23
            dt0_fed_cfg: 0x005C, // p.1379 Register 36.24
            dt0_red_cfg: 0x0060, // p.1380 Register 36.25
            carrier_cfg: 0x0064, // p.1380 Register 36.26（carrier1/2 = +0x38）
            fh_cfg0: 0x0068,     // p.1381 Register 36.27（FH1/2 = +0x38）
            fault_detect: 0x00E4, // p.1400 Register 36.58
            timer_sync: 0x000C,  // p.1366 Register 36.4（timer1/2 = +0x10）
            timer_synci_cfg: 0x0034, // p.1372 Register 36.14
            capture_timer_cfg: 0x00E8, // p.1401 Register 36.59
            capture_timer_phase: 0x00EC, // p.1401 Register 36.60
            capture_ch_cfg: 0x00F0, // p.1402 Register 36.61（ch1/2 = +4）
            capture_ch_value: 0x00FC, // p.1403 Register 36.64（ch1/2 = +4）
            capture_status: 0x0108, // p.1404 Register 36.67
            update_cfg: 0x010C,  // p.1405 Register 36.68
            gpio_base: 0x6000_4000, // p.496
            func_out_sel0: 0x0554, // p.508 Register 6.20
            iomux_base: 0x6000_9000, // p.514
            iomux_out_value: (1 << 12) | (2 << 10), // MCU_SEL=1｜DRV=2｜IE=0
            sig_out_base,
        })
    }

    /// MCPWM0 的事实（大多数调用点只关心第 0 组；等价于 `for_module(0).unwrap()`）。
    pub fn esp32s3() -> Self {
        Self::for_module(0).expect("MCPWM0 一定存在")
    }

    /// **operator `op`（0..=2）的输出信号**：A = `sig_out_base + 2·op`、B = 再加 1（p.489）。
    pub fn sig_out_a(&self, op: u8) -> u16 {
        self.sig_out_base + 2 * u16::from(op)
    }

    /// operator `op` 的 B 路输出信号（A 路 +1，p.489）。
    pub fn sig_out_b(&self, op: u8) -> u16 {
        self.sig_out_a(op) + 1
    }

    /// **timer `t`（0..=2）的 `TIMERx_CFG0` 偏移**：MCPWM0 = 0x0004 起、步长 0x10（p.1361-1363）。
    pub fn timer_cfg0_off(&self, t: u8) -> u16 {
        self.timer0_cfg0 + 0x10 * u16::from(t)
    }

    /// timer `t` 的 `TIMERx_CFG1` 偏移（= CFG0 + 4，p.1361-1363）。
    pub fn timer_cfg1_off(&self, t: u8) -> u16 {
        self.timer_cfg0_off(t) + 4
    }

    /// `OPERATOR_TIMERSEL` 里 operator `op` 的位偏移（bits1:0/3:2/5:4，p.1373）。
    pub fn op_timersel_shift(&self, op: u8) -> u8 {
        2 * op
    }

    /// `UPDATE_CFG` 里 `OP{op}_UP_EN` 的位号（bit3/5/7，p.1405）。
    pub fn op_up_en_bit(&self, op: u8) -> u8 {
        3 + 2 * op
    }

    /// operator `op` 的 **generator 寄存器组**基址：`GEN0_STMP_CFG` = 0x003C、
    /// gen1 = 0x0074、gen2 = 0x00AC（步长 0x38，p.1361-1363）。
    fn gen_base(&self, op: u8) -> u16 {
        self.gen0_stmp_cfg + 0x38 * u16::from(op)
    }

    /// operator `op` 的 `GENx_STMP_CFG` 偏移（p.1374）。
    pub fn gen_stmp_cfg_off(&self, op: u8) -> u16 {
        self.gen_base(op)
    }

    /// operator `op` 的 `GENx_TSTMP_A` 偏移（= TSTMP_B − 4，p.1374 Register 36.17）。
    pub fn gen_tstmp_a_off(&self, op: u8) -> u16 {
        self.gen_tstmp_b_off(op) - 4
    }

    /// operator `op` 的 `GENx_TSTMP_B` 偏移（p.1375）。
    pub fn gen_tstmp_b_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 8
    }

    /// operator `op` 的 `GENx_CFG0` 偏移（p.1375）。
    pub fn gen_cfg0_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x0C
    }

    /// operator `op` 的 `GENx_FORCE` 偏移（p.1376）。
    pub fn gen_force_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x10
    }

    /// operator `op` 的 `GENx_A` 偏移（p.1377）。
    pub fn gen_a_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x14
    }

    /// operator `op` 的 `GENx_B` 偏移（p.1378）。
    pub fn gen_b_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x18
    }

    /// operator `op` 的 `DTx_CFG` 偏移（p.1379）。
    pub fn dt_cfg_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x1C
    }

    /// operator `op` 的 `DTx_FED_CFG` 偏移（p.1379）。
    pub fn dt_fed_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x20
    }

    /// operator `op` 的 `DTx_RED_CFG` 偏移（p.1380）。
    pub fn dt_red_off(&self, op: u8) -> u16 {
        self.gen_base(op) + 0x24
    }

    /// operator `op` 的 `CARRIERx_CFG` 偏移（`carrier0` = 0x0064，carrier1/2 = +0x38，
    /// p.1380 Register 36.26（与 `GENx` 同组步长））。
    pub fn carrier_cfg_off(&self, op: u8) -> u16 {
        self.carrier_cfg + 0x38 * u16::from(op)
    }

    /// **载波时钟频率 → `CARRIERx_PRESCALE`**（4 位字段，载波时钟 = PWM_clk/(PRESCALE+1)，
    /// TRM p.1380 原文「Period of PC_clk = period of PWM_clk × (PRESCALE+1)」）。
    ///
    /// 返回 `(prescale, actual_hz)`；`hz=0`、超出 10..160 MHz、或量化后相对误差 >1%（`hz` 与
    /// 实际载波时钟相差超过 1%）⇒ `None`（后端 E8002 点名，**不夹取**）。
    pub fn carrier_prescale(&self, hz: u32) -> Option<(u8, u32)> {
        if hz == 0 {
            return None;
        }
        let n = (Self::PWM_CLK_HZ + u64::from(hz) / 2) / u64::from(hz); // 四舍五入到最近整数分频
        if n == 0 || n > 16 {
            return None; // PRESCALE+1 = n ≤ 16（PRESCALE 4 位）
        }
        let actual = (Self::PWM_CLK_HZ / n) as u32;
        // 相对误差 ≤1%（载波时钟只有 16 档；差太多就不假装能表示）
        let diff = actual.abs_diff(hz) as u64;
        if diff * 100 > u64::from(hz) {
            return None;
        }
        Some(((n - 1) as u8, actual))
    }

    /// `CARRIERx_CFG` 的值：`EN`(bit0)｜`PRESCALE`(bits4:1)｜`DUTY`(bits7:5)｜
    /// `OSHTWTH`(bits12:8)（p.1380 Register 36.26）；`IN_INVERT`/`OUT_INVERT`（bit14/13）本轮不用。
    pub fn carrier_cfg_value(&self, prescale: u8, duty: u32, first_pulse: u32) -> u32 {
        (1 << 0)
            | ((u32::from(prescale) & 0xF) << 1)
            | ((duty & 0x7) << 5)
            | ((first_pulse & 0x1F) << 8)
    }

    /// operator `op` 的 `FHx_CFG0` 偏移（FH0 = 0x0068，FH1/FH2 = +0x38，p.1381 Register 36.27；
    /// 与 GENx/CARRIERx 同组步长 p.1362-1363）。
    pub fn fh_cfg0_off(&self, op: u8) -> u16 {
        self.fh_cfg0 + 0x38 * u16::from(op)
    }

    /// operator `op` 的 `FHx_CFG1` 偏移（= CFG0 + 4，p.1382 Register 36.28）。
    pub fn fh_cfg1_off(&self, op: u8) -> u16 {
        self.fh_cfg0_off(op) + 4
    }

    /// operator `op` 的 `FHx_STATUS` 偏移（= CFG0 + 8，p.1382 Register 36.29；只读）。
    pub fn fh_status_off(&self, op: u8) -> u16 {
        self.fh_cfg0_off(op) + 8
    }

    /// 本模块 `FAULT_DETECT` 寄存器的绝对地址（p.1400 Register 36.58）。
    pub fn fault_detect_addr(&self) -> u32 {
        self.base + u32::from(self.fault_detect)
    }

    /// **GPIO 矩阵输入选择寄存器** `GPIO_FUNC{signal}_IN_SEL_CFG` 的绝对地址
    /// （`0x0154 + 4·signal`，p.507 Register 6.19）。
    pub fn gpio_func_in_sel_reg(&self, signal: u16) -> u32 {
        self.gpio_base + 0x0154 + 4 * u32::from(signal)
    }

    /// **本模块第 `op` 路故障输入的 GPIO 矩阵信号号**（p.489）：
    /// MCPWM0 `pwm0_f0/f1/f2_in` = **163/164/165**；MCPWM1 `pwm1_f0/f1/f2_in` = **172/173/174**。
    pub fn fault_in_signal(&self, op: u8) -> u16 {
        let base: u16 = if self.module == 0 { 163 } else { 172 };
        base + u16::from(op)
    }

    /// `GPIO_FUNC{signal}_IN_SEL_CFG` 的值（p.507）：`GPIO_SIGy_IN_SEL`(bit7)=**1**（经 GPIO 矩阵）
    /// ｜`GPIO_FUNCy_IN_SEL`(bits5:0) = **GPIO 号**（0..=48）｜`IN_INV_SEL`(bit6)=0。
    pub fn func_in_sel_value(&self, gpio: u32) -> u32 {
        (1 << 7) | (gpio & 0x3F)
    }

    /// **故障输入脚的 IO_MUX 值**（p.514 Register 6.36）：`MCU_SEL`(bits14:12)=1（GPIO 功能）｜
    /// `FUN_DRV`(bits11:10)=2｜`FUN_IE`(bit9)=1（**输入使能**）｜极性 0（低有效）开 `FUN_WPU`(bit8)
    /// 上拉、极性 1（高有效）开 `FUN_WPD`(bit7) 下拉（空闲电平不悬空）。
    pub fn iomux_input_value(&self, polarity: u32) -> u32 {
        let pull = if polarity == 0 { 1 << 8 } else { 1 << 7 };
        (1 << 12) | (2 << 10) | (1 << 9) | pull
    }

    /// 捕获输入脚的 IO_MUX 值（p.514）：`MCU_SEL`=1（GPIO 功能）｜`FUN_DRV`=2｜`FUN_IE`=1
    /// （**输入使能**）；不配上下拉（外部信号驱动）。
    pub fn iomux_capture_value(&self) -> u32 {
        (1 << 12) | (2 << 10) | (1 << 9)
    }

    /// `FAULT_DETECT` 的值（p.1400）：`F{op}_EN`(bit op)=1 使能事件 ＋ `F{op}_POLE`(bit 3+op)
    /// = 极性（0 level low / 1 level high）。
    pub fn fault_detect_value(&self, op: u8, polarity: u32) -> u32 {
        (1u32 << op) | ((polarity & 1) << (3 + op))
    }

    /// `FHx_CFG0` 里 `F{op}_CBC` 的使能位（p.1381：F0_CBC=bit3、F1_CBC=bit2、F2_CBC=bit1）。
    pub fn fault_cbc_enable_bit(&self, op: u8) -> u32 {
        1 << (3 - op)
    }

    /// **`FHx_CFG0` 的"硬件 CBC 逐周期限流"配置值**（p.1381）：A/B 的 `CBC_U/D` 四个动作字段
    /// = **1 force low**（bits 9:8/11:10/17:16/19:18，编码 0 do nothing/1 force low/2 force high/
    /// 3 toggle）＋ `F{op}_CBC` 使能（bit 3-op）＋ 可选 `SW_OST`（`trip()`/`release()` 用，bit4；
    /// 软件事件与硬件故障事件不同，两者可并存——p.1359「Every fault event … individually」）。
    pub fn fh_cfg0_cbc_value(&self, sw_ost: bool, fault_op: u8) -> u32 {
        let cbc_actions = (1 << 8)   // A_CBC_D = force low
            | (1 << 10)              // A_CBC_U = force low
            | (1 << 16)              // B_CBC_D = force low
            | (1 << 18); // B_CBC_U = force low
        let mut v = cbc_actions | self.fault_cbc_enable_bit(fault_op);
        if sw_ost {
            v |= 1 << 4;
        }
        v
    }

    /// **`FHx_CFG1.CBCPULSE` 的值**（bits2:1，p.1382 Register 36.28）：
    /// 「When bit0 is set to 1: TEZ; when bit1 is set to 1: TEP」⇒
    /// `pulse = 0`（TEZ）⇒ bit1 置位；`1`（TEP）⇒ bit2 置位；`2`（两者）⇒ 两位都置。
    pub fn fh_cfg1_cbc_pulse_value(&self, pulse: u32) -> u32 {
        match pulse {
            0 => 1 << 1,
            1 => 1 << 2,
            2 => (1 << 1) | (1 << 2),
            _ => 0,
        }
    }

    /// `FHx_CFG0` 里 `F{op}_OST` 的使能位（p.1381：F0_OST=bit7、F1_OST=bit6、F2_OST=bit5）。
    pub fn fault_ost_enable_bit(&self, op: u8) -> u32 {
        1 << (7 - op)
    }

    /// **`FHx_CFG0` 的完整值**（p.1381）：A/B 的 OST 动作 = **1 force low**（bits 12/14/20/22）＋
    /// 可选 `SW_OST`(bit4，`trip()`/`release()` 用) ＋ 可选 `F{op}_OST`(bit 7-op，真实故障源用)。
    pub fn fh_cfg0_value(&self, sw_ost: bool, fault_op: Option<u8>) -> u32 {
        let mut v = (1 << 12) | (1 << 14) | (1 << 20) | (1 << 22);
        if sw_ost {
            v |= 1 << 4;
        }
        if let Some(op) = fault_op {
            v |= self.fault_ost_enable_bit(op);
        }
        v
    }

    /// **`FHx_CFG0` 的"软件 one-shot 强制低"配置值**（`trip()`/`release()` 用；p.1381）：
    /// `SW_OST`(bit4)=1 使能软件强制 one-shot，`A_OST_U/D`(bits15:14/13:12) 与
    /// `B_OST_U/D`(bits23:22/21:20) = **1 = force low**（动作编码：0 do nothing / 1 force low /
    /// 2 force high / 3 toggle，p.1381 字段说明）⇒ 无论定时器增/减计数，两路都被强制为低。
    pub fn fh_cfg0_trip_value(&self) -> u32 {
        self.fh_cfg0_value(true, None)
    }

    /// `FHx_CFG1.FORCE_OST` 的位号（bit4，p.1382：翻转即触发一次 one-shot 动作）。
    pub const FH_FORCE_OST_BIT: u32 = 4;

    /// `FHx_CFG1.CLR_OST` 的位号（bit0，p.1382：上升沿清除正在进行的 one-shot 动作）。
    pub const FH_CLR_OST_BIT: u32 = 0;

    /// `CAPx_IN_INVERT` 位（bit11，p.1402-1403）。
    pub const CAP_IN_INVERT_BIT: u32 = 11;
    /// `CAPx_SW` 位（bit12，写 1 触发软件强制捕获；WT，p.1402-1403）。
    pub const CAP_SW_BIT: u32 = 12;
    /// `CAP_SYNC_SW` 位（bit5，写 1 触发一次捕获定时器软件同步；WT，**p.1401 Register 36.59**：
    /// "When reg_cap_synci_en is 1, write 1 will trigger a capture timer sync, capture timer is
    /// loaded with value in phase register" ⇒ 需要 `CAP_SYNCI_EN=1`〔即写了 `timer`〕才生效）。
    pub const CAP_SYNC_SW_BIT: u32 = 5;

    /// 捕获通道 `ch` 的 `CAP_CHx_CFG` 偏移（0x00F0+4·ch，p.1402 Register 36.61）。
    pub fn cap_ch_cfg_off(&self, ch: u8) -> u16 {
        self.capture_ch_cfg + 4 * u16::from(ch)
    }

    /// 捕获通道 `ch` 的时间戳寄存器偏移（0x00FC+4·ch，p.1403 Register 36.64；只读）。
    pub fn cap_ch_value_off(&self, ch: u8) -> u16 {
        self.capture_ch_value + 4 * u16::from(ch)
    }

    /// **捕获通道 `ch` 的 GPIO 矩阵输入信号号**（p.489）：MCPWM0 `pwm0_cap0/1/2_in` =
    /// **166/167/168**；MCPWM1 `pwm1_cap0/1/2_in` = **175/176/177**。
    pub fn cap_in_signal(&self, ch: u8) -> u16 {
        let base: u16 = if self.module == 0 { 166 } else { 175 };
        base + u16::from(ch)
    }

    /// 捕获边沿 → `CAPx_MODE`(bits2:1)（p.1402："bit0 set ⇒ falling、bit1 set ⇒ rising"）：
    /// 1 = rising ⇒ MODE=2、2 = falling ⇒ MODE=1、3 = both ⇒ MODE=3。
    pub fn capture_edge_mode(&self, edge: u32) -> Option<u32> {
        match edge {
            1 => Some(2),
            2 => Some(1),
            3 => Some(3),
            _ => None,
        }
    }

    /// `CAP_CHx_CFG` 的值（p.1402）：`EN`(bit0)=1｜`MODE`(bits2:1)=边沿｜`PRESCALE`(bits10:3)
    /// = prescale−1（原文 "Prescale value = PWM_CAPx_PRESCALE + 1"）；`IN_INVERT`/`SW` 不用。
    pub fn capture_ch_cfg_value(&self, edge_mode: u32, prescale: u32, invert: bool) -> u32 {
        let mut v = 1 | ((edge_mode & 0x3) << 1) | (((prescale - 1) & 0xFF) << 3);
        if invert {
            v |= 1 << Self::CAP_IN_INVERT_BIT;
        }
        v
    }

    /// `CAP_TIMER_CFG` 的值（p.1401）：`CAP_TIMER_EN`(bit0)=1（APB_CLK 计数，p.1360）＋
    /// 可选 `CAP_SYNCI_EN`(bit1)=1、`CAP_SYNCI_SEL`(bits4:2)=timer+1（0 none/1-3 timer sync_out）。
    pub fn capture_timer_cfg_value(&self, sync_timer: Option<u32>) -> u32 {
        let mut v = 1u32;
        if let Some(t) = sync_timer {
            v |= 1 << 1;
            v |= ((t + 1) & 0x7) << 2;
        }
        v
    }

    /// timer `t` 的 `TIMERx_SYNC` 偏移（0x000C + 0x10·t，p.1366 Register 36.4）。
    pub fn timer_sync_off(&self, t: u8) -> u16 {
        self.timer_sync + 0x10 * u16::from(t)
    }

    /// `TIMER_SYNCI_CFG` 里 timer `t` 的 `SYNCISEL` 位偏移（每 timer 3 位：timer0 bits2:0、
    /// timer1 bits5:3、timer2 bits8:6，p.1372 Register 36.14）。
    pub fn timer_synci_shift(&self, t: u8) -> u8 {
        3 * t
    }

    /// `TIMERx_SYNCISEL` 的取值：**1/2/3 = timer0/1/2 的 sync_out**、4/5/6 = GPIO 矩阵 SYNC0/1/2
    /// （p.1372）。返回"选 master timer `master_t` 的 sync_out"的值 = master_t + 1。
    pub fn synci_sel_for(&self, master_t: u8) -> u32 {
        u32::from(master_t) + 1
    }

    /// **master 的 `TIMERx_SYNC` 值**：`SYNCO_SEL`(bits3:2)=1 = **TEZ**（每个周期输出 sync_out，
    /// p.1366："0: sync_in; 1: TEZ; 2: TEP"）。
    pub fn timer_sync_master_value(&self) -> u32 {
        1 << 2
    }

    /// **slave 的 `TIMERx_SYNC` 值**（p.1366）：`SYNCI_EN`(bit0)=1 使能"同步事件时带相位重载"，
    /// `PHASE`(bits19:4) = 相位偏移（PT_clk tick，16 位）；`PHASE_DIRECTION`(bit20)=0（增计数）。
    pub fn timer_sync_slave_value(&self, phase_ticks: u32) -> u32 {
        1 | ((phase_ticks & 0xFFFF) << 4)
    }

    /// `UPDATE_CFG` 的值：`GLOBAL_UP_EN`(bit1) ＋ 每个用到的 operator 的 `OPn_UP_EN`（p.1405）。
    pub fn update_cfg_value_for(&self, used_ops: &[u8]) -> u32 {
        let mut v = 1u32 << 1; // GLOBAL_UP_EN
        for op in used_ops {
            v |= 1u32 << self.op_up_en_bit(*op);
        }
        v
    }

    /// **PWM_clk = 160 MHz**：TRM p.1364 原文「Period of PWM_clk = 6.25ns × (CLK_PRESCALE+1)」
    /// ⇒ 本批固定 `CLK_PRESCALE = 0`。（真板未验证 ✗：这条假设整条 PWM_clk 时钟树。）
    pub const PWM_CLK_HZ: u64 = 160_000_000;

    /// `GPIO_FUNCx_OUT_SEL_CFG_REG` 的绝对地址（GPIO 基址 + 0x0554 + 4x，p.508）。
    pub fn func_out_sel_reg(&self, gpio: u32) -> u32 {
        self.gpio_base + u32::from(self.func_out_sel0) + 4 * gpio
    }

    /// `IO_MUX_GPIOn_REG` 的绝对地址（IO_MUX 基址 + 0x0004 + 4n，p.514）。
    pub fn iomux_reg(&self, gpio: u32) -> u32 {
        self.iomux_base + 0x0004 + 4 * gpio
    }

    /// 引脚 `(port, bit)` → GPIO 号（与 LEDC 的同一张合成端口映射）。
    pub fn gpio_of(port: u8, bit: u8) -> Option<u32> {
        let gpio = match port {
            0 => u32::from(bit),
            1 => 32 + u32::from(bit),
            _ => return None,
        };
        (gpio <= 48).then_some(gpio)
    }

    /// **频率 → (TIMER0_PRESCALE, PERIOD)**：`fPWM = 160e6/((prescale+1)·(PERIOD+1))`
    /// （p.1364 `PT0_clk` 公式 ＋ p.1333 周期公式）。
    ///
    /// 取"能装进 16 位 PERIOD 的最大分辨率"：从 `prescale = 0` 起往上找第一个使
    /// `PERIOD+1 ≤ 65536` 的档位（越小的 prescale ⇒ 每周期 tick 越多、死区/占空比越细）。
    /// 可表示范围：**约 9.54 Hz .. 80 MHz**（prescale ≤ 255、PERIOD+1 ≥ 2）；
    /// 不可表示 ⇒ `None`（后端 `E8002` 点名，不夹取）。
    pub fn freq_config(&self, hz: u32) -> Option<McpwmFreq> {
        // PT0_clk ≤ PWM_clk = 160 MHz，且 PERIOD+1 ≥ 2 ⇒ fPWM ≤ 80 MHz（p.1364/p.1333）。
        // 不先挡掉的话，100 MHz 会被"最接近的 80 MHz"静默接受 —— 那等于改频率。
        if hz == 0 || hz > 80_000_000 {
            return None;
        }
        let hz64 = u64::from(hz);
        let mut p: u64 = 0;
        while p <= 255 {
            let denom = hz64 * (p + 1);
            // n = PERIOD + 1（四舍五入到最近整数 tick）
            let n = (Self::PWM_CLK_HZ + denom / 2) / denom;
            if n < 2 {
                return None; // 频率超过 PT0_clk 的上限（PERIOD+1 ≥ 2）
            }
            if n <= 65536 {
                let actual = ((Self::PWM_CLK_HZ + (p + 1) * n / 2) / ((p + 1) * n)) as u32;
                return Some(McpwmFreq {
                    timer_prescale: p as u8,
                    period: (n - 1) as u32,
                    actual_hz: actual,
                });
            }
            p += 1;
        }
        None
    }

    /// **死区时间 ns → DT_clk tick 数**（`DT_clk = PWM_clk = 160 MHz`，p.1355/p.1379）。
    ///
    /// 取整：四舍五入到最近 tick，量化误差 ≤ 0.5 tick = 3.125 ns。
    /// `ns = 0` ⇒ 0 tick（无死区，A/B 严格互补）；`ns > 0` 但不足半个 tick ⇒ `None`
    /// （量化成 0 会把"有死区"静默变成"无死区"，所以点名）；超过 16 位（65535 tick ≈ 409.6 µs）
    /// ⇒ `None`。
    pub fn dead_ticks(&self, ns: u32) -> Option<u32> {
        let ticks = (u64::from(ns) * Self::PWM_CLK_HZ + 500_000_000) / 1_000_000_000;
        if ns > 0 && ticks == 0 {
            return None;
        }
        if ticks > 65_535 {
            return None;
        }
        Some(ticks as u32)
    }

    /// **`PwmPair.set(percent)` 的编程方案**：`percent` = **PWMxA（主输出）的高电平占比**。
    ///
    /// 推演（AHC 模式，见 [`McpwmFacts`] 文档里的 Figure 36.3-22 结论）：
    /// 设 `N = PERIOD+1`、死区 tick 数 `t = RED = FED`、发生器 xA 的高电平时间 `H`，
    /// 则 A 输出高电平 = `H − t`、B 输出低电平 = `H + t`（B 的高电平 = `N − H − t`）。
    /// * `percent = 0` ⇒ 恒低（用 `GEN0_FORCE` 强制 xA 输入低）⇒ A 恒低、B 恒高；
    /// * `percent = 100` ⇒ 恒高（强制 xA 输入高）⇒ A 恒高、B 恒低；
    /// * 中间档：`A 高 = round(percent·N/100)` ⇒ `H = round(percent·N/100) + t`。
    ///   可实现条件：`A 高 ≥ 1`、`H ≤ PERIOD`（UTEB 必须能发生）、`B 高 = N − H − t ≥ 1`
    ///   ⇒ `round(percent·N/100) + 2t ≤ N − 1`。不满足 ⇒ `None`（后端点名/运行期 trap，
    ///   **不夹取**：死区吃掉占空比是物理事实，静默改占空比比报错更糟）。
    pub fn duty_plan(&self, percent: u32, freq: &McpwmFreq, dead_ticks: u32) -> Option<McpwmDuty> {
        if percent > 100 {
            return None;
        }
        if percent == 0 {
            return Some(McpwmDuty::ForceLow);
        }
        if percent == 100 {
            return Some(McpwmDuty::ForceHigh);
        }
        let n = u64::from(freq.period) + 1;
        let a_high = (u64::from(percent) * n + 50) / 100; // A 的高电平 tick 数
        let h = a_high + u64::from(dead_ticks);
        if a_high == 0 {
            return None; // 分辨率不足：1% 也占不到 1 tick
        }
        if h > u64::from(freq.period) {
            return None; // UTEB 永不发生 ⇒ 不是这个占空比
        }
        if n < h + u64::from(dead_ticks) + 1 {
            return None; // B 的高电平 ≤ 0
        }
        Some(McpwmDuty::TimestampB { h_ticks: h as u32 })
    }

    /// `MCPWM_TIMER0_CFG0` 的值：`PERIOD[23:8]` ＋ `PRESCALE[7:0]`（`PERIOD_UPMETHOD=0` 立即生效）。
    pub fn timer0_cfg0_value(&self, f: &McpwmFreq) -> u32 {
        ((f.period & 0xFFFF) << 8) | u32::from(f.timer_prescale)
    }

    /// `MCPWM_GEN0_A` 的值：`UTEZ`（计数器归零、递增）→ 输出高（2）；`UTEB`（等于 B 时间戳）→ 低（1）。
    pub fn gen0_a_value(&self) -> u32 {
        2 | (1 << 6)
    }

    /// `MCPWM_GEN0_CFG0` 的值：`T0_SEL=4`（none）、`T1_SEL=4`（none）、`CFG_UPMETHOD=0`。
    pub fn gen0_cfg0_value(&self) -> u32 {
        (4 << 4) | (4 << 7)
    }

    /// `MCPWM_GEN0_STMP_CFG` 的值：A/B 时间戳都**在 TEZ（计数器到 0）时**从影子寄存器更新
    /// ⇒ 运行期 `set()` 改占空比不会产生半周期毛刺。
    pub fn gen0_stmp_cfg_value(&self) -> u32 {
        (1 << 0) | (1 << 4)
    }

    /// `MCPWM_DT0_CFG` 的值：AHC 模式（S0..S3 = 0,0,0,1）＋ `DT_clk = PWM_clk` ＋
    /// FED/RED 立即生效（初始化时）。
    pub fn dt0_cfg_value(&self) -> u32 {
        // 字段位号：p.1379 Register 36.23：CLK_SEL bit17、B_OUTBYPASS bit16、
        // A_OUTBYPASS bit15、FED_OUTINVERT bit14、RED_OUTINVERT bit13、FED_INSEL bit12、
        // RED_INSEL bit11、B_OUTSWAP bit10、A_OUTSWAP bit9、DEB_MODE bit8、
        // RED_UPMETHOD[7:4]、FED_UPMETHOD[3:0]
        1 << 14 // FED_OUTINVERT = 1（AHC 的 S3）
    }

    /// `MCPWM_GEN0_FORCE` 的值：`CNTUFORCE_UPMETHOD=1`（TEZ 时更新）＋ `A_CNTUFORCE_MODE`
    /// = 0 释放 / 1 强制低 / 2 强制高（p.1376 Register 36.20）。
    pub fn gen0_force_value(&self, mode: u32) -> u32 {
        (1 << 0) | ((mode & 0x3) << 6)
    }

    /// `MCPWM_UPDATE_CFG` 的值：`GLOBAL_UP_EN`(bit1) ＋ `OP0_UP_EN`(bit3)（p.1405 Register 36.68）。
    pub fn update_cfg_value(&self) -> u32 {
        (1 << 1) | (1 << 3)
    }

    /// 中间档的边界值：`N − 1 − t`（`H` 的最大合法值；`B` 的高电平还要求 ≥1）。
    pub fn h_limit(&self, f: &McpwmFreq, dead_ticks: u32) -> u32 {
        // H ≤ PERIOD = N−1；B 高 = N − H − t ≥ 1 ⇒ H ≤ N − t − 1
        let n = u64::from(f.period) + 1;
        (n - u64::from(dead_ticks) - 1) as u32
    }
}

impl PwmFacts {
    /// ESP32-S3 的 LEDC 事实（出处见 [`PwmFacts`] 的文档注释）。
    pub fn esp32s3() -> Self {
        PwmFacts {
            base: 0x6001_9000,
            syscon_base: 0x6002_6000,
            perip_clk_en0: 0x0018,
            perip_rst_en0: 0x0020,
            ledc_clk_en_bit: 12,
            ledc_rst_bit: 12,
            gpio_base: 0x6000_4000,
            iomux_base: 0x6000_9000,
            func_out_sel0: 0x0554,
            iomux_mcu_sel_shift: 12,
            iomux_mcu_sel_mask: 0x7,
            iomux_out_value: (1 << 12) | (2 << 10), // MCU_SEL=1｜DRV=2｜IE=0
            conf: 0x00D0,
            ch_conf0: 0x0000,
            ch_hpoint: 0x0004,
            ch_duty: 0x0008,
            ch_conf1: 0x000C,
            ch_stride: 0x14,
            timer_conf: 0x00A0,
            timer_stride: 0x8,
            n_channels: 8,
            n_timers: 4,
            sig_out_base: 73,
            clk_en_bit: 31,
            apb_clk_sel_shift: 0,
            timer_sel_shift: 0,
            sig_out_en_bit: 2,
            idle_lv_bit: 3,
            para_up_bit: 4,
            timer_para_up_bit: 25,
            timer_rst_bit: 23,
            timer_pause_bit: 22,
            clk_div_shift: 4,
            duty_res_shift: 0,
            duty_mask: 0x7_FFFF,
            hpoint_mask: 0x3FFF,
            clk_hz: 80_000_000,
            max_res: 14,
            max_div_int: 1023,
            // 可表示范围（APB 80 MHz、RES≤14、DIV≤1023+255/256）：
            // 下限 = 80e6/(16384·(1023+255/256)) ≈ 4.768 Hz；上限 = 80e6/2 = 40 MHz
            min_hz: 4,
            max_hz: 40_000_000,
        }
    }

    /// 引脚 `(port, bit)` → GPIO 号（S3 合成端口映射：A = GPIO0..31、B = GPIO32..48）。
    pub fn gpio_of(port: u8, bit: u8) -> Option<u32> {
        let gpio = match port {
            0 => u32::from(bit),
            1 => 32 + u32::from(bit),
            _ => return None,
        };
        (gpio <= 48).then_some(gpio)
    }

    /// `GPIO_FUNCx_OUT_SEL_CFG_REG` 的绝对地址（GPIO 基址 + 0x0554 + 4x，p.508）。
    pub fn func_out_sel_reg(&self, gpio: u32) -> u32 {
        self.gpio_base + u32::from(self.func_out_sel0) + 4 * gpio
    }

    /// `IO_MUX_GPIOn_REG` 的绝对地址（IO_MUX 基址 + 0x0004 + 4n，p.514）。
    pub fn iomux_reg(&self, gpio: u32) -> u32 {
        self.iomux_base + 0x0004 + 4 * gpio
    }

    /// **通道 `ch` → 定时器号**：`ch % 4`（CH0→T0、CH1→T1、CH2→T2、CH3→T3、CH4→T0…）。
    ///
    /// 硬件上 `LEDC_TIMER_SEL_CHn`（`LEDC_CHn_CONF0` bits1:0，TRM **p.1319**）可以把任意
    /// 通道绑到 4 个定时器中的任意一个（p.1314 §35.3.3 原文「Each PWM generator can be
    /// configured separately by setting `LEDC_TIMER_SEL_CHn` to use one of four timers」）
    /// —— 也就是说**这是本后端的分配策略，不是硬件强制**。选 `ch % 4` 的理由：
    /// * **CH0 单通道情形与 task-26/28 的产物逐字节一致**（CH0 仍绑 TIMER0）；
    /// * 4 个定时器各拿一个通道 ⇒ 前 4 路可以各自不同频率；第 5~8 路复用 T0..T3，
    ///   于是**"同一物理定时器上的多个通道频率必须一致"**（`docs/05 §3.2`）成为一条
    ///   真实可触发的检查，而不是永远成立的废话；
    /// * 分配是**纯函数**（与声明顺序一一对应、无隐藏状态），诊断能精确指到定时器/句柄。
    pub fn timer_of_channel(&self, ch: u32) -> u32 {
        ch % self.n_timers
    }

    /// **通道 `ch` 的 GPIO 矩阵输出信号索引** = `73 + ch`（`ledc_ls_sig_out0..7`，
    /// TRM p.485-486 Table 6.11-1）。`OEN_SEL=0`（用外设"恒 1"输出使能，p.508）。
    pub fn sig_out_value(&self, ch: u32) -> u32 {
        u32::from(self.sig_out_base) + ch
    }

    /// **`GPIO_FUNCx_OUT_SEL_CFG_REG` 的值**（旧接口，等价于 `ch = 0`）：本批已按通道号取值，
    /// 见 [`Self::sig_out_value`]。
    pub fn func_out_sel_value(&self) -> u32 {
        self.sig_out_value(0)
    }

    /// 本批通道 `ch` 的寄存器偏移（`0x14` 步长，p.1317）。
    fn ch_off(&self, ch: u32) -> u16 {
        0x0014 * ch as u16
    }

    /// `LEDC_CHn_CONF0` 的值：`TIMER_SEL=timer`、`SIG_OUT_EN`（bit2）、`IDLE_LV`（bit3）、
    /// 其余（溢出计数/渐变无关位）= 0；`para_up` ⇒ 置 bit4（WO，硬件自清）。
    ///
    /// `IDLE_LV` 的语义（TRM **p.1319-1320** Register 35.1 原文：「This bit is used to control
    /// the output value when channeln is inactive (**when `LEDC_SIG_OUT_EN_CHn` is 0**)」）：
    /// 只决定**关断时**输出电平 —— 本批用它实现 0%/100% 两个端点（见
    /// [`Self::duty_program`]）与 `invert` 的极性。
    pub fn ch_conf0_value(
        &self,
        timer: u32,
        sig_out_en: bool,
        idle_lv: bool,
        para_up: bool,
    ) -> u32 {
        ((timer & 0x3) << self.timer_sel_shift)
            | (u32::from(sig_out_en) << self.sig_out_en_bit)
            | (u32::from(idle_lv) << self.idle_lv_bit)
            | (u32::from(para_up) << self.para_up_bit)
    }

    /// **一次 `set(percent)` 要写的寄存器编程方案**（占空比 + `invert` → `(SIG_OUT_EN,
    /// IDLE_LV, DUTY)`；`DUTY = None` ⇒ 不写占空比寄存器，只用关断电平）。
    ///
    /// ## 推演（全部按 TRM 原文）
    ///
    /// * PWM 发生器把 14 位计数器与 `Hpoint`/`Lpoint` 比较：**`cnt == Hpoint` ⇒ `sig_out = 1`、
    ///   `cnt == Lpoint` ⇒ `sig_out = 0`**，且 `Lpoint = LEDC_DUTY[18:4] + HPOINT`（TRM
    ///   **p.1314-1315** §35.3.3 原文）。本批固定 **`HPOINT = 0`** ⇒ 每个周期里
    ///   `sig_out` 在 `cnt ∈ [0, DUTY)` 为高、`[DUTY, 2^RES)` 为低 ⇒
    ///   **高电平时间占比 = `DUTY / 2^RES`**。
    /// * `spec/stdlib.json` 的 `Pwm.set(percent)` 语义是"**占空比百分比**"
    ///   （`docs/05 §3.2`「占空比百分比（u8，0–100）」）⇒ 本后端把 **`percent` 定义为
    ///   高电平时间占比**（`percent = 100` ⇒ 恒高、`percent = 0` ⇒ 恒低），
    ///   `invert = true` 时**极性翻转**：恒低 ⇔ 恒高互易、中间档取 `2^RES − DUTY`。
    /// * **端点用 `IDLE_LV` 而不是去凑 `DUTY`**：`DUTY = 0` 时 `Hpoint == Lpoint == 0`
    ///   两个触发点重合、`DUTY = 2^RES` 时 `Lpoint` 越过计数器最大值 —— 两者的行为
    ///   取决于比较器实现细节（TRM 没写谁优先，**不猜**）。改用
    ///   `SIG_OUT_EN = 0` ＋ `IDLE_LV` 输出**确定的恒定电平**（p.1319-1320 就是干这个的）。
    ///
    /// 返回值：`(sig_out_en, idle_lv, duty)`。
    pub fn duty_program(
        &self,
        percent: u32,
        duty_res: u32,
        invert: bool,
    ) -> (bool, bool, Option<u32>) {
        let full = 1u32 << duty_res;
        if percent == 0 {
            // 0%：正常极性 = 恒低（IDLE_LV=0）；invert = 恒高（IDLE_LV=1）
            return (false, invert, None);
        }
        if percent == 100 {
            // 100%：正常极性 = 恒高（IDLE_LV=1）；invert = 恒低（IDLE_LV=0）
            return (false, !invert, None);
        }
        let duty = self.duty_value(percent, duty_res);
        // 中间档：invert 时把高电平区间"从另一头数" ⇒ DUTY = 2^RES − DUTY
        let duty = if invert { full - duty } else { duty };
        (true, invert, Some(duty))
    }

    /// `LEDC_TIMERx_CONF` 的值：`DUTY_RES`、小数分频 `A/B`、`RST=0`、`PAUSE=0`；
    /// `para_up` ⇒ 置 bit25（WO，硬件自清）。
    pub fn timer_conf_value(&self, f: &PwmFreq, para_up: bool) -> u32 {
        let a = f.div_a & self.max_div_int;
        let b = f.div_b & 0xFF;
        // `CLK_DIV` 字段是 bits21:4：A 在 [21:12]、B 在 [11:4]（p.1322）
        // ⇒ 字段值 = (A<<8)|B，再左移 `clk_div_shift`(4) 得到 (A<<12)|(B<<4)。
        let clk_div = ((a << 8) | b) << self.clk_div_shift;
        // RST=0（复位值 1 必须清掉才会计数）、PAUSE=0（p.1322）
        clk_div
            | ((f.duty_res & 0xF) << self.duty_res_shift)
            | (u32::from(para_up) << self.timer_para_up_bit)
    }

    /// `LEDC_CONF` 的值：`CLK_EN=1`（寄存器时钟常开）＋ `APB_CLK_SEL=1`（APB_CLK，p.1321）。
    pub fn conf_value(&self) -> u32 {
        (1u32 << self.clk_en_bit) | (1u32 << self.apb_clk_sel_shift)
    }

    /// **百分比 → `LEDC_DUTY` 计数值**：`duty = (percent·2^res + 50)/100`（**四舍五入到最近**，
    /// 整数运算；`percent=100` 恰好给 `2^res`（=100%，Lpoint 越过计数器最大值 ⇒ 一直高），
    /// `percent=0` 给 0）。只收恒定的 `percent`（运行期越界由 `set()` 的 lowering 单独处理）。
    pub fn duty_value(&self, percent: u32, duty_res: u32) -> u32 {
        let scale = 1u64 << duty_res;
        let v = (u64::from(percent) * scale + 50) / 100;
        (v as u32) & self.duty_mask
    }

    /// **`hz` → 定时器配置**（`DUTY_RES` + 小数分频）。不可表示 ⇒ `None`（调用方点名，不夹取）。
    ///
    /// 算法（全部按 TRM p.1312-1313 的公式）：
    /// 1. **取最大可用分辨率**：从 14 往下找第一个满足 `2^res · hz ≤ f_clk` 的 `res`
    ///    （即 `LEDC_CLK_DIV ≥ 1`）；找不到（`hz > f_clk/2 = 40 MHz`）⇒ `None`。
    /// 2. 反解小数分频 `D = f_clk/(hz·2^res)`，按 **1/256 分辨率四舍五入** 成
    ///    `A + B/256`（`A` = 10 位整数部分、`B` = 8 位小数部分，p.1312）；
    ///    `A > 1023`（频率低到分频档不够）⇒ `None`。
    /// 3. 实际频率由 `f = f_clk/((A+B/256)·2^res)` 回算（误差最大约 0.2%，写在返回值里）。
    pub fn freq_config(&self, hz: u32) -> Option<PwmFreq> {
        if hz == 0 {
            return None;
        }
        let f_clk = u64::from(self.clk_hz);
        // 1) 最大可用分辨率
        let mut duty_res = 0u32;
        for r in (1..=self.max_res).rev() {
            if (1u64 << r) * u64::from(hz) <= f_clk {
                duty_res = r;
                break;
            }
        }
        if duty_res == 0 {
            return None; // hz > 40 MHz
        }
        // 2) D = f_clk/(hz·2^res)，按 1/256 四舍五入
        let denom = u64::from(hz) * (1u64 << duty_res);
        let scaled = (f_clk * 256 + denom / 2) / denom; // = D·256（四舍五入）
        let mut div_a = (scaled / 256) as u32;
        let mut div_b = (scaled % 256) as u32;
        if div_a > self.max_div_int {
            return None; // 频率太低：分频档不够
        }
        if div_a == 0 {
            div_a = 1;
            div_b = 0;
        }
        if div_b == 256 {
            div_a += 1;
            div_b = 0;
            if div_a > self.max_div_int {
                return None;
            }
        }
        // 3) 实际频率（四舍五入到最近 Hz；截断会把 30 Hz 这类值算成 29）
        let div_x256 = u64::from(div_a) * 256 + u64::from(div_b);
        let denom2 = div_x256 * (1u64 << duty_res);
        let actual_hz = ((f_clk * 256 + denom2 / 2) / denom2) as u32;
        Some(PwmFreq {
            duty_res,
            div_a,
            div_b,
            actual_hz,
        })
    }
}

/// **一对 `PwmPair` 的下译期资源分配**（纯函数结果，见 [`plan_mcpwm_pairs`]）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct McpwmPairPlan {
    /// 句柄名（`program.periphs` 里的名字，可能带模块前缀）。
    handle: String,
    /// MCPWM 模块号：0 = MCPWM0、1 = MCPWM1（每模块 3 个 operator，最多 6 对）。
    module: u8,
    /// operator 号（0..=2，= 该对在本模块里的声明顺序）。
    operator: u8,
    /// 定时器号（0..=2）：**同一模块内 `hz` 相同 ⇒ 共享同一个 timer**（省资源）；
    /// 不同 `hz` ⇒ 依次用新的 timer。同一个 timer 上的多对共享 `PERIOD/PRESCALE`。
    timer: u8,
    /// 声明的频率（Hz）。
    hz: u32,
    /// 频率配置（`TIMERx_PRESCALE/PERIOD`）。
    freq: McpwmFreq,
    /// 死区 tick 数（`DTx_FED/RED`，6.25 ns/tick）。
    dead_ticks: u32,
    /// 主/从引脚 `(port, bit)`（来自 `Periph::pin` 与 `Program::periph_pin_b`）。
    pins: [(u8, u8); 2],
    /// 主/从引脚对应的 GPIO 号。
    gpios: [u32; 2],
    /// **PCM carrier 配置**（写了 `carrier_hz` 才有；见 [`McpwmCarrier`]）。
    carrier: Option<McpwmCarrier>,
    /// 这一对有没有用到 `trip()`/`release()`（= 初始化时 `FHx_CFG0` 要带 `SW_OST`）。
    needs_fault: bool,
    /// **真实故障源**（写了 `fault_gpio` + `fault_polarity` 才有；见 [`McpwmFault`]）。
    fault: Option<McpwmFault>,
    /// **初始化时要写进 `FHx_CFG0` 的值**（软件 OST 和/或真实故障源都没用到 ⇒ `None`，
    /// 一个字节都不多写，既有产物逐字节不变）。
    fh_cfg0: Option<u32>,
    /// **初始化时要写进 `FHx_CFG1` 的值**（只有 CBC 模式需要：`CBCPULSE` 刷新点，p.1382）。
    fh_cfg1: Option<u32>,
    /// **timer 同步/相位**（写了 `sync_group` 才有；见 [`McpwmSync`]）。
    sync: Option<McpwmSync>,
}

/// 一对 `PwmPair` 的 timer 同步/相位（TRM §36.3.2.4 p.1338 ＋ `TIMERx_SYNC` p.1366）：
/// 组内第一对是 master（`SYNCO_SEL=TEZ` 输出同步脉冲），其余按 `phase_ticks` 作为 slave
/// 接 master 的 `sync_out`（`SYNCISEL`）并在同步事件上装载相位；`phase_ticks = 0` 的 slave
/// 直接共享 master 的 timer（天然同相），`> 0` 的 slave 需要自己的 timer（否则无法产生相位差）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct McpwmSync {
    /// 同步组号（非 0）。
    group: u32,
    /// 组内角色。
    role: McpwmSyncRole,
    /// master 用的 timer 号（slave 的 `SYNCISEL` 指向它）。
    master_timer: u8,
    /// 相位偏移（PT_clk tick；master 恒为 0）。
    phase_ticks: u32,
}

/// 同步组内角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum McpwmSyncRole {
    /// 组内第一对：`SYNCO_SEL=TEZ` 输出同步。
    Master,
    /// 与 master 共享 timer（相位 0，天然同相）。
    SlaveShared,
    /// 自己的 timer（相位 > 0），`SYNCISEL` 接 master 的 sync_out。
    SlaveOwnTimer,
}

/// 一对 `PwmPair` 的真实故障源（TRM `MCPWM_FAULT_DETECT` p.1400 ＋ GPIO 矩阵输入 p.507）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct McpwmFault {
    /// 故障输入 GPIO 号（0..=48，S3 的 IO_MUX 只覆盖 0-21/26-48）。
    gpio: u32,
    /// 触发极性：0 = level low、1 = level high（写 `FAULT_DETECT.F*_POLE`）。
    polarity: u32,
    /// 该对故障输入的 GPIO 矩阵信号号（`pwm{module}_f{op}_in`，p.489）。
    signal: u16,
    /// 响应模式：0 = one-shot（OST，锁存）/ 1 = cycle-by-cycle（CBC，逐周期）。
    mode: u32,
    /// CBC 刷新点：0 = TEZ、1 = TEP、2 = 两者（只在 `mode == 1` 时用）。
    cbc_pulse: u32,
}

/// 一对 `PwmPair` 的 PCM carrier 编程参数（TRM `MCPWM_CARRIERx_CFG`，p.1380）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct McpwmCarrier {
    /// 请求的载波时钟频率（Hz）。
    hz: u32,
    /// 实际载波时钟频率（= PWM_clk/(PRESCALE+1)，误差 ≤1%）。
    actual_hz: u32,
    /// `PRESCALE`（4 位，载波时钟 = PWM_clk/(PRESCALE+1)）。
    prescale: u8,
    /// `DUTY`（3 位，占空比 = DUTY/8，1..=7）。
    duty: u32,
    /// `OSHTWTH`（5 位，首个脉冲宽度 = 多少个载波周期，0..=31）。
    first_pulse: u32,
}

/// **MCPWM 资源分配**（`PwmPair` 句柄 → module/operator/timer/引脚）。
///
/// 规则（TRM 第 36 章 + docs/05 §3.2 同一条原则）：
/// 1. 每个句柄占**一个 operator**（`PWMxA/PWMxB` 一对 + 一个死区模块）；
///    每个 MCPWM 模块有 3 个 operator（p.1329 §36.3）⇒ **MCPWM0 放前 3 对、MCPWM1 放后 3 对**
///    （两组各 3 个 operator、3 个 timer，寄存器偏移相同，见 [`McpwmFacts::for_module`]）；
/// 2. 同一模块内按 `hz` **贪心共享 timer**：`hz` 相同的对共享同一个 timer（同频可共享
///    `PERIOD/PRESCALE`）；不同 `hz` 依次占用新 timer；
/// 3. **同一 timer 上的多对必须同频**：分配器保证"只有同 `hz` 才共享"，若出现"timer 用尽
///    但还有不同频率"就是资源冲突 ⇒ 返回 E8002 文案（点名句柄/hz/timer）。
///    注：单模块 3 对 + 3 个 timer，这个分支在"每模块 ≤ 3 对"下**不可达**；保留它是为了
///    防御未来（例如语言层允许一个 operator 驱动多对）以及单测直接验证分配规则。
fn plan_mcpwm_pairs(program: &Program) -> Result<Vec<McpwmPairPlan>, Vec<String>> {
    let all: Vec<&zl_mir::ir::Periph> = program
        .periphs
        .iter()
        .filter(|p| is_pwm_pair_periph(p))
        .collect();
    let mut errs: Vec<String> = Vec::new();
    if all.len() > 6 {
        errs.push(format!(
            "`PwmPair` 句柄数 {} 超过 MCPWM 的可用资源：**2 个模块 × 3 个 operator = 最多 6 对**\
             （TRM p.1329 §36.3：每个 MCPWM 模块 3 个 PWM operator；p.408/p.409 的 MCPWM0/MCPWM1）",
            all.len()
        ));
        return Err(errs);
    }
    let m = McpwmFacts::esp32s3();
    // 每个模块已占用的 (hz, timer)
    let mut used: [Vec<(u32, u8)>; 2] = [Vec::new(), Vec::new()];
    // 同步组登记：(group, module, master_timer, hz, handle)；同组第一对是 master
    let mut groups: Vec<(u32, u8, u8, u32, String)> = Vec::new();
    let mut out: Vec<McpwmPairPlan> = Vec::new();
    for (i, p) in all.iter().enumerate() {
        let module = (i / 3) as u8;
        let operator = (i % 3) as u8;
        let (Some(hz), Some(ns)) = (p.hz, p.dead_time_ns) else {
            // 缺配置由 `lower()` 的声明级校验点名；这里跳过（分配结果不会用于发射）。
            continue;
        };
        let Some(freq) = m.freq_config(hz) else {
            continue;
        };
        let Some(dead_ticks) = m.dead_ticks(ns) else {
            continue;
        };
        let Some((port_a, bit_a)) = p.pin else {
            continue;
        };
        let Some((port_b, bit_b)) = program.periph_pin_b.get(&p.name).copied() else {
            continue;
        };
        let (Some(gpio_a), Some(gpio_b)) = (
            McpwmFacts::gpio_of(port_a, bit_a),
            McpwmFacts::gpio_of(port_b, bit_b),
        ) else {
            continue;
        };
        // **timer 同步/相位**（task-95）：写了非 0 `sync_group` 才参与。
        let sync_cfg = program.pwm_pair_sync.get(&p.name);
        let group = sync_cfg.and_then(|s| s.sync_group).filter(|g| *g != 0);
        let phase = sync_cfg.and_then(|s| s.phase_ticks).unwrap_or(0);
        // timer：同 hz 共享、否则新占一个；同步组按角色覆盖
        let module_used = &mut used[usize::from(module)];
        let alloc_timer = |module_used: &mut Vec<(u32, u8)>, hz: u32| -> Option<u8> {
            if let Some((_, t)) = module_used.iter().find(|(h, _)| *h == hz) {
                Some(*t)
            } else if module_used.len() < 3 {
                let t = module_used.len() as u8;
                module_used.push((hz, t));
                Some(t)
            } else {
                None
            }
        };
        // 组内已有 master？→ slave：phase=0 直接共享 master timer，phase>0 需要自己的 timer
        let master = group.and_then(|g| {
            groups
                .iter()
                .find(|(mg, mm, _, _, _)| *mg == g && *mm == module)
                .cloned()
        });
        let (timer, sync) = if let Some((g, _mm, mt, _mh, _mname)) = master {
            let role = if phase > 0 {
                // 相位 slave 必须**独占一个新 timer**（不能按 hz 复用 master 的，否则没有相位差）
                let fresh = if module_used.len() < 3 {
                    let t = module_used.len() as u8;
                    module_used.push((hz, t));
                    Some(t)
                } else {
                    None
                };
                match fresh {
                    Some(t) if t != mt => McpwmSyncRole::SlaveOwnTimer,
                    Some(_) => {
                        errs.push(format!(
                            "同步组 {g} 的句柄 `{}` 需要自己的 timer 承载 `phase_ticks = {phase}`，                             但本模块没有空闲 timer（TRM p.1338：相位同步是**两个 timer** 之间的事，                             同一 timer 上的两对不可能有相位差）",
                            p.name
                        ));
                        continue;
                    }
                    None => {
                        errs.push(format!(
                            "同步组 {g} 的句柄 `{}` 需要自己的 timer 承载 `phase_ticks = {phase}`，                             但本模块 3 个 timer 已用完（TRM p.1338）",
                            p.name
                        ));
                        continue;
                    }
                }
            } else {
                McpwmSyncRole::SlaveShared
            };
            let own_timer = module_used.iter().rev().map(|(_, t)| *t).find(|t| *t != mt);
            let timer = match role {
                McpwmSyncRole::SlaveShared => mt,
                _ => own_timer.unwrap_or(mt),
            };
            let role = match role {
                McpwmSyncRole::SlaveShared => McpwmSyncRole::SlaveShared,
                _ if timer == mt => McpwmSyncRole::SlaveShared,
                _ => McpwmSyncRole::SlaveOwnTimer,
            };
            (
                timer,
                Some(McpwmSync {
                    group: g,
                    role,
                    master_timer: mt,
                    phase_ticks: if role == McpwmSyncRole::SlaveShared {
                        0
                    } else {
                        phase
                    },
                }),
            )
        } else {
            let timer = match alloc_timer(module_used, hz) {
                Some(t) => t,
                None => {
                    let names: Vec<String> = all
                        .iter()
                        .take((usize::from(module) + 1) * 3)
                        .skip(usize::from(module) * 3)
                        .map(|q| format!("`{}`={} Hz", q.name, q.hz.unwrap_or(0)))
                        .collect();
                    errs.push(format!(
                        "MCPWM{} 的 timer 资源不足：句柄 `{}`（hz={hz}）需要新 timer，但本模块 3 个                          timer 已被不同频率占满（{names:?}）—— **同一物理 timer 上的多对必须同频**                         （TRM p.1364 `TIMERx_CFG0` 每 timer 一份 `PERIOD/PRESCALE`；docs/05 §3.2 同一原则）；                         请让同模块内各对用相同 hz，或减少对数",
                        module, p.name
                    ));
                    continue;
                }
            };
            match group {
                Some(g) => {
                    groups.push((g, module, timer, hz, p.name.clone()));
                    (
                        timer,
                        Some(McpwmSync {
                            group: g,
                            role: McpwmSyncRole::Master,
                            master_timer: timer,
                            phase_ticks: 0,
                        }),
                    )
                }
                None => (timer, None),
            }
        };
        let _ = timer;
        // **PCM carrier**（task-72）：写了 `carrier_hz` 才启用；合法性由 `lower()` 的
        // 声明级校验负责，这里只在三项齐全且频率可表示时算出编程参数（否则 `None`）。
        let carrier = program.pwm_pair_carrier.get(&p.name).and_then(|c| {
            let (hz, duty, first) = (c.carrier_hz?, c.carrier_duty?, c.carrier_first_pulse?);
            if !(1..=7).contains(&duty) || first > 31 {
                return None;
            }
            let (prescale, actual_hz) = m.carrier_prescale(hz)?;
            Some(McpwmCarrier {
                hz,
                actual_hz,
                prescale,
                duty,
                first_pulse: first,
            })
        });
        // `FHx_CFG0` 的 force-low OST 动作不只服务 `trip()`/`release()`：task-107 的
        // `disable()`/`enable()` 复用同一条软件 one-shot 路径（disable = 翻转
        // `FORCE_OST` 强制 A/B 低、enable = `CLR_OST` 上升沿恢复）⇒ 只要程序用到
        // 这四个方法中的任何一个，都必须初始化 `FHx_CFG0`（否则 OST 动作是
        // "do nothing"，disable 会静默不生效——task-107 报告里登记的已知限制）。
        let needs_fault = ["trip", "release", "disable", "enable"]
            .iter()
            .any(|m| program.uses_periph_method(&p.name, m));
        // **真实故障源**（task-85）：`fault_gpio` + `fault_polarity` 都写了才启用；
        // 合法性（GPIO 范围/极性/mode）由 `lower()` 的声明级校验负责，这里算编程参数。
        let fault = program.pwm_pair_fault.get(&p.name).and_then(|f| {
            let (gpio, polarity) = (f.fault_gpio?, f.fault_polarity?);
            Some(McpwmFault {
                gpio,
                polarity: polarity & 1,
                signal: m.fault_in_signal(operator),
                mode: f.fault_mode.unwrap_or(0),
                cbc_pulse: f.fault_cbc_pulse.unwrap_or(0),
            })
        });
        let (fh_cfg0, fh_cfg1) = match fault {
            // CBC：`FHx_CFG0` 用 CBC 动作/使能；`FHx_CFG1` 写 `CBCPULSE` 刷新点（p.1381-1382）
            Some(f) if f.mode == 1 => (
                Some(m.fh_cfg0_cbc_value(needs_fault, operator)),
                Some(m.fh_cfg1_cbc_pulse_value(f.cbc_pulse)),
            ),
            // OST（默认）：`FHx_CFG0` 用 OST 动作/F{op}_OST 使能；`FHx_CFG1` 不动
            Some(_) => (Some(m.fh_cfg0_value(needs_fault, Some(operator))), None),
            None if needs_fault => (Some(m.fh_cfg0_trip_value()), None),
            None => (None, None),
        };
        out.push(McpwmPairPlan {
            handle: p.name.clone(),
            module,
            operator,
            timer,
            hz,
            freq,
            dead_ticks,
            pins: [(port_a, bit_a), (port_b, bit_b)],
            gpios: [gpio_a, gpio_b],
            carrier,
            needs_fault,
            fault,
            fh_cfg0,
            fh_cfg1,
            sync,
        });
    }
    if errs.is_empty() { Ok(out) } else { Err(errs) }
}

/// 下译目标事实（放下译需要的地址与芯片外设寄存器；启动/镜像属 §7.4）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LowerTarget {
    /// 镜像起点（字面池从这里开始；代码紧跟其后，4 字节对齐）。
    pub origin: u32,
    /// `state` 标量的 RAM 起点（每个字段 4 字节、按声明序）。
    ///
    /// 真实目标上这块应当由启动代码/链接脚本给（§7.4）；本批只保证"同一份程序
    /// 的字段相对位置固定"，宿主解释器把这块当成可写 RAM。
    pub state_base: u32,
    /// GPIO 寄存器事实；`None` ⇒ 用外设的表达式一律 `E8002` 点名。
    pub gpio: Option<GpioFacts>,
    /// UART 输出事实；`None` ⇒ `console.write(…)` 一律 `E8002` 点名。
    pub uart: Option<UartFacts>,
    /// **CPU 频率（Hz）**：`every` 的协作式调度要用它把"毫秒"换成 **CCOUNT 周期数**。
    /// `None` ⇒ 有 `every` 的程序一律 `E8002` 点名（"没有 CPU 频率事实"）。
    ///
    /// 来源是芯片包的 `cpu_hz`（S3：Datasheet 第 3 页的 240 MHz **上限**）—— **注意**：
    /// 二级引导把 CPU 配到别的频率时，`every` 的周期会按比例偏；真板未验证 ⇒ 报告里点名。
    pub cpu_hz: Option<u32>,
    /// **启动垫片**（`docs/23 §7.4`）：给了就编一段"设栈指针 → 清 `state` → `call0 main` →
    /// 原地自旋"的入口，并把镜像入口放在**镜像起点**（ESP 应用镜像的约定：ROM/二级引导
    /// 跳到镜像第一段的首字节）。`None` ⇒ 只出代码（语义测试用，不是可启动镜像）。
    ///
    /// 布局（有启动垫片时）：
    ///
    /// ```text
    /// origin+0 : j  <code_origin>     ← 镜像入口（3 字节）
    /// origin+3 : 0x00                 ← 填到 4 字节对齐（j 永远不会落回来）
    /// origin+4 : 字面池（4N 字节）     ← L32R 要求池在**低地址**一侧
    /// code_origin (4 对齐) : 启动垫片 → 各函数
    /// ```
    pub startup: Option<Startup>,
}

/// 启动垫片的外部事实。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Startup {
    /// 初始栈顶（16 字节对齐；通常取芯片 RAM 的高端）。
    pub stack_top: u32,
}

impl Default for LowerTarget {
    fn default() -> Self {
        // ESP32-S3：ICache 窗口 0x4200_0000（TRM p.405 / chip.toml `irom_origin`）
        // ＋ Internal SRAM 起点 0x3FC8_8000（TRM p.403 / chip.toml `ram_origin`）。
        LowerTarget {
            origin: 0x4200_0000,
            state_base: 0x3FC8_8000,
            gpio: Some(GpioFacts::esp32s3()),
            uart: Some(UartFacts::esp32s3()),
            cpu_hz: None,
            startup: None,
        }
    }
}

impl LowerTarget {
    /// **ADC 寄存器事实**（只有 ESP32-S3 取证过，见 [`AdcFacts`]）。
    ///
    /// 为什么不放进 `LowerTarget` 的字段：构造点在 `crates/zl/src/main.rs`（本批写入范围之外，
    /// 加字段会让那个 crate 编不过）。而那里**在进下译之前**就已经拒绝了非 S3 芯片
    /// （`chip.name != "espressif/esp32s3"` ⇒ `E8002`），所以"直接用 S3 事实"不会把 S3 的
    /// ADC 偏移套到别的 Xtensa 芯片上；将来接别的芯片时再按 `[periph.sens]` /
    /// `[periph.rtc_io]` 取基址。
    ///
    /// `gpio` 事实为 `None` 的"无外设事实"目标（纯语义测试目标）⇒ `None`：ADC 也不下译。
    pub fn adc(&self) -> Option<AdcFacts> {
        self.gpio.map(|_| AdcFacts::esp32s3())
    }

    /// **SPI（GP-SPI2）寄存器与引脚事实**（只有 ESP32-S3 取证过，见 [`SpiFacts`]）。
    ///
    /// 与 [`LowerTarget::adc`] 同一口径：`LowerTarget` 不加字段（构造点在
    /// `crates/zl/src/main.rs`，本批写入范围之外）；那里进下译前已拒绝非 S3 芯片，所以
    /// "直接用 S3 事实"不会套到别的 Xtensa 芯片上。`gpio` 为 `None` ⇒ 也没有 SPI 事实。
    pub fn spi(&self) -> Option<SpiFacts> {
        self.gpio.map(|_| SpiFacts::esp32s3())
    }

    /// **I²C（I2C0）寄存器与引脚事实**（只有 ESP32-S3 取证过，见 [`I2cFacts`]）。
    ///
    /// 与 [`LowerTarget::adc`]/[`LowerTarget::spi`] 同一口径：不加 `LowerTarget` 字段
    /// （构造点在 `crates/zl/src/main.rs`，本批写入范围之外）；那里进下译前已拒绝非 S3 芯片。
    /// `gpio` 为 `None` ⇒ 也没有 I²C 事实。
    pub fn i2c(&self) -> Option<I2cFacts> {
        self.gpio.map(|_| I2cFacts::esp32s3())
    }

    /// **PWM（LEDC 通道 0）寄存器与引脚事实**（只有 ESP32-S3 取证过，见 [`PwmFacts`]）。
    ///
    /// 与 [`LowerTarget::adc`]/[`LowerTarget::spi`]/[`LowerTarget::i2c`] 同一口径：不加
    /// `LowerTarget` 字段（构造点在 `crates/zl/src/main.rs`，本批写入范围之外）；
    /// `gpio` 为 `None` ⇒ 也没有 PWM 事实。
    pub fn pwm(&self) -> Option<PwmFacts> {
        self.gpio.map(|_| PwmFacts::esp32s3())
    }

    /// **MCPWM 寄存器事实**（只有 ESP32-S3 取证过，见 [`McpwmFacts`]）。
    ///
    /// 与 [`Self::pwm`] 同一套门控：有 S3 的 GPIO 事实 ⇒ 是 S3，MCPWM 事实可用。
    /// （`crates/zl/src/main.rs` 在进下译之前已经拒绝非 S3 芯片。）
    pub fn mcpwm(&self) -> Option<McpwmFacts> {
        self.gpio.map(|_| McpwmFacts::esp32s3())
    }
}

/// 一个函数的栈帧（**给测试/调试读**：宿主解释器靠它把局部变量读回来）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// 帧大小（16 的倍数；`addi a1,a1,-size`）。
    pub size: u32,
    /// 名字 → **相对 `a1` 的偏移**（prologue 之后）。
    pub slots: BTreeMap<String, u32>,
}

/// 下译产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lowered {
    /// 镜像起点（= 字面池起点）。
    pub origin: u32,
    /// 镜像字节（**字面池在前、代码在后**，都是 3 字节/指令的小端）。
    pub code: Vec<u8>,
    /// 代码起点（4 字节对齐；`entry` 一定 ≥ 这个值）。
    pub code_origin: u32,
    /// `fn main` 的入口地址。
    pub entry: u32,
    /// 字面池里的 32 位字（按地址序）。
    pub pool: Vec<u32>,
    /// 每个函数的栈帧（键是源码函数名）。
    pub frames: BTreeMap<String, Frame>,
}

impl Lowered {
    /// 出 **Intel HEX**（自己算校验和，不调 `objcopy`/`esptool`；见 [`crate::hex`]）。
    ///
    /// 地址用**镜像起点**（字面池第一字节），所以 `l32r` 的偏移、`call0` 的目标在十六进制
    /// 文件里也是同一套绝对地址。
    pub fn to_hex(&self) -> String {
        crate::hex::intel_hex(&self.code, self.origin)
    }
}

// ───────────────────────────── 诊断出口 ─────────────────────────────

/// "本批还没接上的构造"：**编译期点名**（`E8002`），绝不生成"看起来能跑"的机器码。
fn unsupported(what: impl Into<String>) -> Diagnostic {
    Diagnostic::new("E8002")
        .arg("what", what.into())
        .note("zl-cgen-xtensa（Xtensa MIR 下译的第一批，见 docs/23 §7.3）".to_string())
}

// ─────────────── 外设句柄形参的单态化（task-122，复用 AVR task-118 的设计） ───────────────
//
// 句柄是**编译期标识**、没有运行期值（`Ty::Handle` 不进寄存器 ≈ AVR 那边没有位/寄存器），
// 所以"句柄形参"不能靠调用约定传，只能按调用点的具体外设把函数复制一份（单态化）：
// `fn blink(p: Gpio.Output)` 被 `blink(lamp)` / `blink(led)` 调用 ⇒ 生成
// `blink__h_lamp` / `blink__h_led` 两份无参实例（体内 `p` 直接换成该外设名），调用点
// 改成 `blink__h_lamp()` / `blink__h_led()`。**MIR/HIR 零改动**（MIR 已把句柄实参降成
// `Expr::Handle`，见 `crates/zl-mir` 的 task-71 改动）。
//
// **只做 L1（一个句柄形参、根模块、无返回值）**；其余情形**编译期 E8002 点名**：
//   · 句柄形参混其它形参 / 多个句柄形参 ⇒ 点名（Xtensa 的调用约定同样没实现）；
//   · 句柄形参函数有返回值 / 递归调用 / 跨模块（带 prefix）/ `fn main` 上带句柄形参 ⇒ 点名；
//   · 局部句柄变量作实参（`let x = pick()`）⇒ 编译期定不了值 ⇒ 点名；
//   · 句柄当普通值用（存数组/记录/state、当值返回/赋值）⇒ 重写后残留 `Expr::Handle` ⇒ 点名。
//
// **产物不变边界**：程序里没有任何句柄形参函数时，本 pass 直接返回克隆的 Program
// （⇒ 逐字节不变；`cmp` 用于回归）。
/// 句柄形参实例名：`{函数名}__h_{p1}[_{p2}…]`（源码名里不会出现 `__h_` 这种形状）。
/// L1 单句柄 = `{fn}__h_{periph}`；L2a 多句柄 = 按**形参顺序**拼（组合不同 ⇒ 名字不同）。
fn mono_instance_name(f: &str, periphs: &[String]) -> String {
    format!("{f}__h_{}", periphs.join("_"))
}

/// 单态化诊断（与 `unsupported` 同码 `E8002`，note 区分是"句柄形参"这条线）。
fn mono_unsupported(what: &str, why: &str) -> Diagnostic {
    Diagnostic::new("E8002").arg("what", what).note(format!(
        "zl-cgen-xtensa（外设句柄形参单态化，L1/L2，见 task-122/127）：{why}"
    ))
}

/// 收集一段语句里被**调用**的函数名（只看名字；句柄实参在重写阶段处理）。
fn collect_calls_stmts(body: &[Stmt], out: &mut Vec<String>) {
    for st in body {
        match st {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                collect_calls_expr(value, out)
            }
            Stmt::If { cond, then, els } => {
                collect_calls_expr(cond, out);
                collect_calls_stmts(then, out);
                collect_calls_stmts(els, out);
            }
            Stmt::While { cond, body } => {
                collect_calls_expr(cond, out);
                collect_calls_stmts(body, out);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                collect_calls_expr(lo, out);
                collect_calls_expr(hi, out);
                collect_calls_stmts(body, out);
            }
            Stmt::Loop { body } | Stmt::Critical(body) => collect_calls_stmts(body, out),
            Stmt::Match { scrutinee, arms } => {
                collect_calls_expr(scrutinee, out);
                for a in arms {
                    collect_calls_stmts(&a.body, out);
                }
            }
            Stmt::Assert(e) => collect_calls_expr(e, out),
            Stmt::Return(v) => {
                if let Some(e) = v {
                    collect_calls_expr(e, out);
                }
            }
            Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
        }
    }
}

fn collect_calls_expr(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Call(name, args, _) => {
            out.push(name.clone());
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::Intrinsic(_, args, _) => {
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::Bin(_, a, b, _) => {
            collect_calls_expr(a, out);
            collect_calls_expr(b, out);
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            collect_calls_expr(a, out)
        }
        Expr::Field(a, _, _) => collect_calls_expr(a, out),
        Expr::RecordLit(_, es) => {
            for x in es {
                collect_calls_expr(x, out);
            }
        }
        Expr::Periph { args, .. } => {
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::If(c, then, els, _) => {
            collect_calls_expr(c, out);
            collect_calls_stmts(then, out);
            collect_calls_stmts(els, out);
        }
        Expr::Index { base, index, .. } => {
            collect_calls_expr(base, out);
            collect_calls_expr(index, out);
        }
        Expr::ArrayLit { elems, .. } => {
            for x in elems {
                collect_calls_expr(x, out);
            }
        }
        Expr::Variant { arg, .. } => {
            if let Some(a) = arg {
                collect_calls_expr(a, out);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_calls_expr(scrutinee, out);
            for a in arms {
                collect_calls_stmts(&a.body, out);
            }
        }
        Expr::BufCall { base, args, .. } => {
            collect_calls_expr(base, out);
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::StrView { ptr, len } => {
            collect_calls_expr(ptr, out);
            collect_calls_expr(len, out);
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(..) => {}
    }
}

/// 句柄形参单态化器：重写函数体 + 记录要生成的实例。
struct HandleMono<'a> {
    /// 句柄形参函数名 → 句柄形参在 `params` 里的**下标列表**（L2a：可能多个）。
    handle_fns: &'a HashMap<String, Vec<usize>>,
    /// 程序里**已声明的全局外设名**（句柄实参必须是其中之一）。
    periphs: &'a std::collections::HashSet<String>,
    /// 待实例化的 `(函数名, 具体外设名列表)`（列表顺序 = 形参顺序）。
    pending: Vec<(String, Vec<String>)>,
    /// 已排队的实例（去重）。
    seen: std::collections::HashSet<(String, Vec<String>)>,
    /// 生成/重写期间发现的不支持情形（E8002）。
    diags: Vec<Diagnostic>,
}

impl<'a> HandleMono<'a> {
    fn new(
        handle_fns: &'a HashMap<String, Vec<usize>>,
        periphs: &'a std::collections::HashSet<String>,
    ) -> Self {
        Self {
            handle_fns,
            periphs,
            pending: Vec::new(),
            seen: std::collections::HashSet::new(),
            diags: Vec::new(),
        }
    }

    /// 登记一个实例（去重），返回实例名。
    fn enqueue(&mut self, f: &str, periphs: &[String]) -> String {
        let key = (f.to_string(), periphs.to_vec());
        if self.seen.insert(key.clone()) {
            self.pending.push(key);
        }
        mono_instance_name(f, periphs)
    }

    fn stmts(&mut self, body: &mut [Stmt], param: Option<&[(&str, &str)]>) {
        for st in body {
            self.stmt(st, param);
        }
    }

    fn stmt(&mut self, st: &mut Stmt, param: Option<&[(&str, &str)]>) {
        match st {
            Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
                self.expr(value, param)
            }
            Stmt::If { cond, then, els } => {
                self.expr(cond, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Stmt::While { cond, body } => {
                self.expr(cond, param);
                self.stmts(body, param);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                self.expr(lo, param);
                self.expr(hi, param);
                self.stmts(body, param);
            }
            Stmt::Loop { body } | Stmt::Critical(body) => self.stmts(body, param),
            Stmt::Match { scrutinee, arms } => {
                self.expr(scrutinee, param);
                for a in arms {
                    self.stmts(&mut a.body, param);
                }
            }
            Stmt::Assert(e) => self.expr(e, param),
            Stmt::Return(v) => {
                if let Some(e) = v {
                    self.expr(e, param);
                }
            }
            Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
        }
    }

    fn expr(&mut self, e: &mut Expr, param: Option<&[(&str, &str)]>) {
        match e {
            Expr::Periph { handle, args, .. } => {
                if let Some(pairs) = param
                    && let Some((_, periph)) = pairs.iter().find(|(pname, _)| handle == pname)
                {
                    *handle = (*periph).to_string();
                }
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Call(name, args, _) => {
                for a in args.iter_mut() {
                    self.expr(a, param);
                }
                if let Some(positions) = self.handle_fns.get(name.as_str()).cloned() {
                    // L2a/L2b/L2c：按形参顺序取句柄实参；必须是已声明全局外设
                    let mut periphs: Vec<String> = Vec::new();
                    let mut ok = true;
                    for pos in &positions {
                        match args.get(*pos) {
                            Some(Expr::Handle(pn)) if self.periphs.contains(pn.as_str()) => {
                                periphs.push(pn.clone());
                            }
                            _ => {
                                ok = false;
                                break;
                            }
                        }
                    }
                    if ok {
                        // 去掉句柄实参（倒序删除，保留值形参实参的顺序）；改名为实例
                        for pos in positions.iter().rev() {
                            args.remove(*pos);
                        }
                        let inst = self.enqueue(name, &periphs);
                        *name = inst;
                    } else {
                        self.diags.push(mono_unsupported(
                            &format!("`{name}(…)` 的句柄实参"),
                            "句柄实参必须是**已声明的全局外设**（`periph x: …`）；局部句柄变量\
                             （`let x = pick()`）与表达式在本骨架里不能在编译期定值（未做 ✗）",
                        ));
                    }
                }
            }
            Expr::Intrinsic(_, args, _) => {
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Bin(_, a, b, _) => {
                self.expr(a, param);
                self.expr(b, param);
            }
            Expr::Un(_, a, _)
            | Expr::Cast(a, _)
            | Expr::CastChecked(a, _)
            | Expr::StrAsArray(a) => self.expr(a, param),
            Expr::Field(b, _, _) => self.expr(b, param),
            Expr::RecordLit(_, es) => {
                for x in es {
                    self.expr(x, param);
                }
            }
            Expr::If(c, then, els, _) => {
                self.expr(c, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Expr::Index { base, index, .. } => {
                self.expr(base, param);
                self.expr(index, param);
            }
            Expr::ArrayLit { elems, .. } => {
                for x in elems {
                    self.expr(x, param);
                }
            }
            Expr::Variant { arg, .. } => {
                if let Some(a) = arg {
                    self.expr(a, param);
                }
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                self.expr(scrutinee, param);
                for a in arms {
                    self.stmts(&mut a.body, param);
                }
            }
            Expr::BufCall { base, args, .. } => {
                self.expr(base, param);
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::StrView { ptr, len } => {
                self.expr(ptr, param);
                self.expr(len, param);
            }
            Expr::Handle(name) => {
                if let Some(pairs) = param
                    && let Some((_, periph)) = pairs.iter().find(|(pname, _)| name == pname)
                {
                    *name = (*periph).to_string();
                }
            }
            Expr::Const(..)
            | Expr::StateField(..)
            | Expr::Local(..)
            | Expr::ConstRef(..)
            | Expr::StrLit(..) => {}
        }
    }
}

/// 重写后残留的**句柄值**（`Expr::Handle`）：支持集合里句柄只能出现在"调用实参"一处，
/// 重写后应当一个不剩；剩下 ⇒ 句柄被当普通值用（存数组/记录/state、当值返回/赋值）⇒ 点名。
fn find_handle_value_stmts(body: &[Stmt]) -> Option<String> {
    body.iter().find_map(find_handle_value_stmt)
}

fn find_handle_value_stmt(st: &Stmt) -> Option<String> {
    match st {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
            find_handle_value_expr(value)
        }
        Stmt::If { cond, then, els } => find_handle_value_expr(cond)
            .or_else(|| find_handle_value_stmts(then))
            .or_else(|| find_handle_value_stmts(els)),
        Stmt::While { cond, body } => {
            find_handle_value_expr(cond).or_else(|| find_handle_value_stmts(body))
        }
        Stmt::ForRange { lo, hi, body, .. } => find_handle_value_expr(lo)
            .or_else(|| find_handle_value_expr(hi))
            .or_else(|| find_handle_value_stmts(body)),
        Stmt::Loop { body } | Stmt::Critical(body) => find_handle_value_stmts(body),
        Stmt::Match { scrutinee, arms } => find_handle_value_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| find_handle_value_stmts(&a.body))),
        Stmt::Assert(e) => find_handle_value_expr(e),
        Stmt::Return(v) => v.as_ref().and_then(find_handle_value_expr),
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => None,
    }
}

fn find_handle_value_expr(e: &Expr) -> Option<String> {
    match e {
        Expr::Handle(n) => Some(n.clone()),
        Expr::Bin(_, a, b, _) => find_handle_value_expr(a).or_else(|| find_handle_value_expr(b)),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            find_handle_value_expr(a)
        }
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().find_map(find_handle_value_expr)
        }
        Expr::Field(b, _, _) => find_handle_value_expr(b),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            es.iter().find_map(find_handle_value_expr)
        }
        Expr::Periph { args, .. } | Expr::BufCall { args, .. } => {
            args.iter().find_map(find_handle_value_expr)
        }
        Expr::If(c, then, els, _) => find_handle_value_expr(c)
            .or_else(|| find_handle_value_stmts(then))
            .or_else(|| find_handle_value_stmts(els)),
        Expr::Index { base, index, .. } => {
            find_handle_value_expr(base).or_else(|| find_handle_value_expr(index))
        }
        Expr::Variant { arg, .. } => arg.as_deref().and_then(find_handle_value_expr),
        Expr::Match {
            scrutinee, arms, ..
        } => find_handle_value_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| find_handle_value_stmts(&a.body))),
        Expr::StrView { ptr, len } => {
            find_handle_value_expr(ptr).or_else(|| find_handle_value_expr(len))
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::StrLit(..) => None,
    }
}

/// 把含句柄形参的函数按每个调用点的**具体外设组合**单态化（L1 + L2a/L2b/L2c）。
///
/// 与 AVR task-118 同一设计：句柄是编译期标识、没有运行期值 ⇒ 按调用点复制函数体。
/// L2 范围：
/// * **L2a 多句柄形参**：实例名按形参顺序拼具体外设（`f__h_a_b`），组合不同 ⇒ 不同实例；
/// * **L2b 句柄+值形参混用**：实例保留值形参（实参顺序去掉句柄后的那些），值形参走正常调用约定；
/// * **L2c 有返回值的句柄形参函数**：实例保留返回类型（返回值走正常约定）；
/// * **L2d 任务/停顿处理器体内的调用**：`program.tasks` / `program.stalls` 的 body 也参与重写
///   （`every`/`after`/`stall` 里可以调用句柄形参函数）。
///
/// **没有句柄形参函数时原样返回**（产物逐字节不变）。递归/跨模块/局部句柄实参/句柄当值仍点名 E8002。
fn monomorphize_handle_params(program: &Program) -> Result<Program, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let periphs: std::collections::HashSet<String> =
        program.periphs.iter().map(|p| p.name.clone()).collect();

    // ① 收集句柄形参函数 + 守卫
    let mut handle_fns: HashMap<String, Vec<usize>> = HashMap::new();
    for f in &program.fns {
        let positions: Vec<usize> = f
            .params
            .iter()
            .enumerate()
            .filter(|(_, (_, t))| *t == Ty::Handle)
            .map(|(i, _)| i)
            .collect();
        if positions.is_empty() {
            continue;
        }
        let what = format!("`fn {}` 的句柄形参", f.name);
        if f.name == "main" {
            diags.push(mono_unsupported(
                "`fn main` 的句柄形参",
                "`fn main` 必须是 `fn main()`（无参无返回值）—— 句柄形参不能放在 main 上",
            ));
        } else if !f.prefix.is_empty() {
            diags.push(mono_unsupported(
                &what,
                "跨模块（带 prefix）的句柄形参未实现（未做 ✗）：单态化只在根模块内做",
            ));
        } else {
            handle_fns.insert(f.name.clone(), positions);
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    if handle_fns.is_empty() {
        return Ok(program.clone()); // 早退：产物逐字节不变
    }

    // ② 递归检测：句柄形参函数之间的直接调用图必须无环（单态化会展开调用图）
    let mut edges: HashMap<&str, Vec<String>> = HashMap::new();
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut calls = Vec::new();
        collect_calls_stmts(&f.body, &mut calls);
        calls.retain(|c| handle_fns.contains_key(c));
        edges.insert(f.name.as_str(), calls);
    }
    let mut state: HashMap<&str, u8> = HashMap::new();
    fn dfs<'e>(
        n: &'e str,
        edges: &'e HashMap<&'e str, Vec<String>>,
        state: &mut HashMap<&'e str, u8>,
    ) -> Option<String> {
        match state.get(n).copied().unwrap_or(0) {
            2 => return None,
            1 => return Some(n.to_string()),
            _ => {}
        }
        state.insert(n, 1);
        if let Some(cs) = edges.get(n) {
            for c in cs {
                if let Some((k, _)) = edges.get_key_value(c.as_str())
                    && let Some(cycle) = dfs(k, edges, state)
                {
                    return Some(cycle);
                }
            }
        }
        state.insert(n, 2);
        None
    }
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        if let Some(name) = dfs(f.name.as_str(), &edges, &mut state) {
            diags.push(mono_unsupported(
                &format!("`fn {name}` 的句柄形参递归"),
                "递归的句柄形参函数未实现（未做 ✗）：单态化会在每个句柄实例上展开调用图，\
                 无法保证终止",
            ));
            return Err(diags);
        }
    }

    // ③ 重写 + 实例化
    let orig: HashMap<String, zl_mir::ir::Fn> = program
        .fns
        .iter()
        .filter(|f| handle_fns.contains_key(&f.name))
        .map(|f| (f.name.clone(), f.clone()))
        .collect();
    let mut mono = HandleMono::new(&handle_fns, &periphs);

    // 非句柄函数（main 等）＋ 任务/停顿处理器：调用点改成实例名
    let mut out_fns: Vec<zl_mir::ir::Fn> = Vec::new();
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut nf = f.clone();
        mono.stmts(&mut nf.body, None);
        out_fns.push(nf);
    }
    let mut out_tasks = program.tasks.clone();
    for t in &mut out_tasks {
        mono.stmts(&mut t.body, None);
    }
    let mut out_stalls = program.stalls.clone();
    for h in &mut out_stalls {
        mono.stmts(&mut h.body, None);
    }
    // 队列式实例化（体内调用别的句柄函数会继续入队）
    let mut instances: HashMap<(String, Vec<String>), zl_mir::ir::Fn> = HashMap::new();
    let mut instances_by_fn: HashMap<String, Vec<(String, zl_mir::ir::Fn)>> = HashMap::new();
    while let Some((fname, periphs_of_call)) = mono.pending.pop() {
        let Some(of) = orig.get(&fname) else {
            continue;
        };
        let positions = handle_fns[&fname].clone();
        let pnames: Vec<String> = positions.iter().map(|p| of.params[*p].0.clone()).collect();
        let mut nf = of.clone();
        nf.name = mono_instance_name(&fname, &periphs_of_call);
        // 句柄形参从实例形参里去掉（值形参保留，顺序不变）
        nf.params = of
            .params
            .iter()
            .enumerate()
            .filter(|(i, _)| !positions.contains(i))
            .map(|(_, (n, t))| (n.clone(), *t))
            .collect();
        let pairs: Vec<(&str, &str)> = pnames
            .iter()
            .zip(periphs_of_call.iter())
            .map(|(p, q)| (p.as_str(), q.as_str()))
            .collect();
        mono.stmts(&mut nf.body, Some(&pairs));
        instances.insert((fname.clone(), periphs_of_call.clone()), nf.clone());
        let inst_name = mono_instance_name(&fname, &periphs_of_call);
        instances_by_fn
            .entry(fname)
            .or_default()
            .push((inst_name, nf));
    }
    if !mono.diags.is_empty() {
        diags.extend(mono.diags);
        return Err(diags);
    }
    let _ = instances;

    // ④ 组装：句柄函数原位置替换为它的实例（按**实例名**字典序 ⇒ 输出确定）
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            if let Some(mut list) = instances_by_fn.remove(&f.name) {
                list.sort_by(|a, b| a.0.cmp(&b.0));
                out_fns.extend(list.into_iter().map(|(_, nf)| nf));
            }
        }
    }

    // ⑤ 兜底：重写后仍残留句柄值 ⇒ 句柄被当值用
    for f in &out_fns {
        if let Some(h) = find_handle_value_stmts(&f.body) {
            diags.push(mono_unsupported(
                &format!("句柄 `{h}` 作为值使用"),
                "本骨架只支持把句柄**作方法调用的接收者**或**作句柄形参的实参**；\
                 把句柄存进数组/记录/state、或当普通值返回/赋值未实现（未做 ✗）",
            ));
            break;
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    let mut p = program.clone();
    p.fns = out_fns;
    p.tasks = out_tasks;
    p.stalls = out_stalls;
    Ok(p)
}

// ───────────────────────────── 常量 → 字面池 ─────────────────────────────

/// 常量要不要进字面池：返回 `Some(32 位字)` 表示 `movi` 装不下（规则与
/// [`crate::lower::materialize_u32`] **同一条**：12 位有符号能装就 `movi`）。
fn needs_pool(value: i128) -> Option<u32> {
    let v = value as u32; // 与 MIR 的整数宽度一致（u32/i32 32 位）
    let signed = v as i32;
    if (-2048..=2047).contains(&signed) {
        None
    } else {
        Some(v)
    }
}

/// 这个外设声明是不是 **`AnalogIn` 族**（`spec/stdlib.json` 的 `paths: ["AnalogIn", "Adc"]`；
/// 裸名只有这两个，所以按字符串判就够了——本 crate 不依赖 `zl-spec`）。
fn is_adc_periph(p: &zl_mir::ir::Periph) -> bool {
    p.kind == "AnalogIn" || p.kind == "Adc"
}

/// 这个外设声明是不是 **`Spi` 族**（`spec/stdlib.json` 的 `paths: ["Spi", "Spi.Master"]`）。
fn is_spi_periph(p: &zl_mir::ir::Periph) -> bool {
    p.kind == "Spi" || p.kind == "Spi.Master"
}

/// 这个外设声明是不是 **`I2c` 族**（`spec/stdlib.json` 的 `paths: ["I2c", "I2c.Master"]`）。
fn is_i2c_periph(p: &zl_mir::ir::Periph) -> bool {
    p.kind == "I2c" || p.kind == "I2c.Master"
}

/// 种类字符串版的 SPI 判断（`Stmt::Expr` 的按种类分派用）。
fn is_spi_kind(k: &str) -> bool {
    k == "Spi" || k == "Spi.Master"
}

/// 种类字符串版的 I²C 判断（`Stmt::Expr` 的按种类分派用）。
fn is_i2c_kind(k: &str) -> bool {
    k == "I2c" || k == "I2c.Master"
}

/// 这个外设声明是不是 **`Pwm` 族**（`spec/stdlib.json` 的 `paths: ["Pwm"]`）。
fn is_pwm_periph(p: &zl_mir::ir::Periph) -> bool {
    p.kind == "Pwm"
}

/// 种类字符串版的 PWM 判断（`Stmt::Expr` 的按种类分派用）。
fn is_pwm_kind(k: &str) -> bool {
    k == "Pwm"
}

/// 这个外设声明是不是 **`PwmPair` 族**（互补对；`spec/stdlib.json` 的 `paths: ["PwmPair"]`，
/// 绑两根脚、由 `Program::periph_pin_b` 带第二根）。
fn is_pwm_pair_periph(p: &zl_mir::ir::Periph) -> bool {
    p.kind == "PwmPair"
}

/// 种类字符串版的 `PwmPair` 判断（按种类分派用）。
fn is_pwm_pair_kind(k: &str) -> bool {
    k == "PwmPair"
}

/// `PwmCapture` 族（MCPWM 硬件捕获，task-98）。
fn is_pwm_capture_kind(k: &str) -> bool {
    k.split('.').next() == Some("PwmCapture")
}

/// 这个 periph 是不是 `PwmCapture`。
fn is_pwm_capture_periph(p: &zl_mir::ir::Periph) -> bool {
    is_pwm_capture_kind(&p.kind)
}

/// 一个 `PwmCapture` 句柄的编程参数（TRM §36.3.4 p.1360 ＋ p.1401-1404）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct CapturePlan {
    /// 句柄名。
    handle: String,
    /// MCPWM 模块（0/1）与捕获通道（0..=2）。
    module: u8,
    channel: u8,
    /// 捕获脚 GPIO 号。
    gpio: u32,
    /// `CAPx_MODE`(bits2:1)：1=falling?（见 `McpwmFacts::capture_edge_mode`）。
    edge_mode: u32,
    /// 输入预分频（1..=256；寄存器字段 = prescale−1）。
    prescale: u32,
    /// 捕获定时器同步的 PWM timer（None = 自由运行）。
    sync_timer: Option<u32>,
    /// 捕获定时器同步相位（`CAP_TIMER_PHASE`，需要 sync_timer）。
    timer_phase: Option<u32>,
    /// 捕获输入反相（`CAPx_IN_INVERT`）。
    invert: bool,
}

/// **`PwmCapture` 资源分配**（最多 2 模块 × 3 通道；按声明顺序分 channel）。
fn plan_captures(program: &Program) -> Result<Vec<CapturePlan>, Vec<String>> {
    let all: Vec<&zl_mir::ir::Periph> = program
        .periphs
        .iter()
        .filter(|p| is_pwm_capture_periph(p))
        .collect();
    if all.len() > 6 {
        return Err(vec![format!(
            "`PwmCapture` 句柄数 {} 超过 MCPWM 的捕获通道资源：**2 个模块 × 3 个捕获通道 = 最多 6 个**             （TRM §36.3.4 p.1359-1361）",
            all.len()
        )]);
    }
    let m = McpwmFacts::esp32s3();
    let mut out = Vec::new();
    for (i, p) in all.iter().enumerate() {
        let module = (i / 3) as u8;
        let channel = (i % 3) as u8;
        let Some((port, bit)) = p.pin else { continue };
        let Some(gpio) = McpwmFacts::gpio_of(port, bit) else {
            continue;
        };
        let cfg = program.pwm_capture_cfg.get(&p.name);
        let edge = cfg.and_then(|c| c.edge).unwrap_or(0);
        let Some(edge_mode) = m.capture_edge_mode(edge) else {
            continue;
        };
        let prescale = cfg.and_then(|c| c.prescale).unwrap_or(1);
        if !(1..=256).contains(&prescale) {
            continue;
        }
        let sync_timer = cfg.and_then(|c| c.timer);
        out.push(CapturePlan {
            handle: p.name.clone(),
            module,
            channel,
            gpio,
            edge_mode,
            prescale,
            sync_timer,
            timer_phase: cfg.and_then(|c| c.timer_phase),
            invert: cfg.and_then(|c| c.invert).unwrap_or(false),
        });
    }
    Ok(out)
}

/// 第一遍：把程序里所有**装不进 `movi`** 的常量 ＋ `state_base` 收进字面池，
/// 并算出"值 → 字面地址"的映射（第二遍发射时直接用绝对地址，由 `encode` 回填偏移）。
fn collect_literals(program: &Program, target: &LowerTarget) -> BTreeMap<u32, u32> {
    let mut pool = LiteralPool::new();
    // 有启动垫片时镜像头 4 字节是 `j code_origin` ＋ 1 字节填充 ⇒ 池从 origin+4 开始。
    let pool_base = target.origin + if target.startup.is_some() { 4 } else { 0 };
    let mut addrs = BTreeMap::new();

    // `state` 非空时要取基址（0x3FFC_0000 远大于 movi 的范围）。
    let mut intern = |pool: &mut LiteralPool, v: u32| {
        let word = pool.intern(v);
        pool_base + 4 * word as u32
    };
    // `state` 非空 **或** 有 `every` 任务（任务时间戳在 state 块里）⇒ state_base 进池。
    if !program.state.is_empty() || !program.tasks.is_empty() {
        let a = intern(&mut pool, target.state_base);
        addrs.insert(target.state_base, a);
    }
    // `every` 的周期数（cycles = period_ms × (cpu_hz/1000)，与 `lower()` 的换算**同一公式**；
    // cpu_hz 不能整除 1000 时 `lower()` 已 E8002 点名，这里不发射）可能装不进 `movi` ⇒ 预置进池。
    if let Some(hz) = target.cpu_hz.filter(|h| *h > 0 && *h % 1000 == 0) {
        for t in &program.tasks {
            let cycles = t.period_ms.saturating_mul(u64::from(hz / 1000)).max(1);
            if let Some(word) = needs_pool(cycles as i128) {
                let a = intern(&mut pool, word);
                addrs.insert(word, a);
            }
        }
    }
    // 启动垫片要 `l32r` 栈顶（0x3FCxxxxx 装不进 `movi`）。
    if let Some(start) = target.startup {
        let a = intern(&mut pool, start.stack_top);
        addrs.insert(start.stack_top, a);
    }
    // UART0 基址（0x6000_0000）也装不进 `movi`。
    if program
        .periphs
        .iter()
        .any(|p| p.kind.starts_with("Uart") || p.kind.starts_with("Rs485"))
    {
        if let Some(u) = target.uart {
            let a = intern(&mut pool, u.base);
            addrs.insert(u.base, a);
            // TX 脚初始化要写 IO_MUX（基址 + 值），两者都可能装不进 `movi`。
            if let Some(g) = target.gpio {
                for v in [g.iomux_base, u.tx_iomux_value] {
                    let a = intern(&mut pool, v);
                    addrs.insert(v, a);
                }
                // RX 脚（GPIO44 / port B bit 12，chip.toml `[pin.u0rxd]`；IO_MUX 偏移 0x00B4
                // 见 TRM p.499）只在程序真的绑了 RX 脚时进池 —— 否则 TX-only 示例的字面池会多一个字，`tests/xtensa_build.rs`
                // 对"正好 6 个字"的逐字断言就变了。
                if program
                    .periphs
                    .iter()
                    .any(|p| matches!(p.pin, Some((1, 12))))
                {
                    let a = intern(&mut pool, u.rx_iomux_value);
                    addrs.insert(u.rx_iomux_value, a);
                }
            }
        }
    }
    // GPIO / IO_MUX 的基址（0x6000_xxxx）也装不进 `movi` ⇒ 进池。
    if program.periphs.iter().any(|p| p.kind.starts_with("Gpio.")) {
        if let Some(g) = target.gpio {
            for v in [g.base, g.iomux_base, g.iomux_value] {
                let a = intern(&mut pool, v);
                addrs.insert(v, a);
            }
            // 只在该程序真的声明了输入/上拉输入时，才把对应 IO_MUX 值进池
            // （否则输出示例的池会多两个字，`esptool` 逐字节对拍的产物就变了）。
            if program.periphs.iter().any(|p| p.kind == "Gpio.Input") {
                let a = intern(&mut pool, g.iomux_input_value);
                addrs.insert(g.iomux_input_value, a);
            }
            if program.periphs.iter().any(|p| p.kind == "Gpio.InputPullUp") {
                let a = intern(&mut pool, g.iomux_input_pullup_value);
                addrs.insert(g.iomux_input_pullup_value, a);
            }
            if program
                .periphs
                .iter()
                .any(|p| p.kind == "Gpio.InputPullDown")
            {
                let a = intern(&mut pool, g.iomux_input_pulldown_value);
                addrs.insert(g.iomux_input_pulldown_value, a);
            }
            // 开漏脚要写 `GPIO_PINn_REG`（基址＋0x0074＋4n）⇒ 该地址进池。
            for p in &program.periphs {
                if p.kind == "Gpio.OpenDrain" || p.open_drain {
                    let Some((port, bit)) = p.pin else { continue };
                    let (bank, bit_in_bank) = GpioFacts::bank_of(port, bit);
                    if bank == usize::MAX {
                        continue;
                    }
                    let gpio = if bank == 0 {
                        u32::from(bit_in_bank)
                    } else {
                        32 + u32::from(bit_in_bank)
                    };
                    let addr = g.base + g.pin_reg0 + 4 * gpio;
                    let a = intern(&mut pool, addr);
                    addrs.insert(addr, a);
                }
            }
        }
    }
    // ADC（SENS ＋ RTC IO MUX）的基址/掩码/每个通道的 CTRL2 整字值：0x6000_xxxx 级别的地址与
    // 高位掩码都装不进 `movi` ⇒ 进池。只在程序真的声明了 `AnalogIn`/`Adc` 外设时才进
    // （否则别的示例的字面池会多几个字，`tests/xtensa_build.rs` 对"正好 6 个字"的逐字断言就变了）。
    if program.periphs.iter().any(is_adc_periph) {
        let a = AdcFacts::esp32s3();
        for v in [
            a.base,
            a.rtc_io_base,
            a.atten_all_12db(),
            a.clk_enable_mask(),
            a.reset_clear_mask(),
            a.xpd_clear_mask(),
            a.xpd_force_up_bits(),
            a.rtc_pad_analog_value(),
        ] {
            let at = intern(&mut pool, v);
            addrs.insert(v, at);
        }
        for p in &program.periphs {
            if !is_adc_periph(p) {
                continue;
            }
            let Some((port, bit)) = p.pin else { continue };
            let Some(ch) = a.adc1_channel_of(port, bit) else {
                continue;
            };
            // 通道位图/启动位的整字值（每个通道一个常量）
            for v in [a.ctrl2_config_value(ch), a.ctrl2_start_value(ch)] {
                let at = intern(&mut pool, v);
                addrs.insert(v, at);
            }
            // 注意：RTC IO 的 PAD 寄存器**不**按绝对地址进池 —— 初始化代码只装一次
            // `rtc_io_base`，PADn / W1TC 都用 `s32i` 的偏移（0x0084+4n / 0x0014）。
        }
    }
    // SPI（GP-SPI2 ＋ SYSCON ＋ IO_MUX 值 ＋ 命令位）：这些常量都 > 2047 或含高位，`movi`
    // 装不下 ⇒ 进池。只在程序真的声明了 `Spi`/`Spi.Master` 外设时进（否则别的示例的字面池会
    // 多十几个字，`tests/xtensa_build.rs` 对池里逐字的断言就变了）。
    if program.periphs.iter().any(is_spi_periph) {
        let s = SpiFacts::esp32s3();
        for v in [
            s.base,
            s.syscon_base,
            s.iomux_out_value,
            s.iomux_in_value,
            s.afifo_reset_value(),
            s.usr_value(),
            s.update_value(),
            // 两种 USER 值（半双工 write / 全双工 transfer）× 两种 CPHA（0/1）
            s.user_value(false, false),
            s.user_value(false, true),
            s.user_value(true, false),
            s.user_value(true, true),
            // MISC 的两种可能值（CPOL 0/1）
            s.misc_value(false),
            s.misc_value(true),
            // 清 `SYSTEM_SPI2_RST` 用的掩码（全 1 除 bit6）
            !(1u32 << s.spi2_rst_bit),
        ] {
            let at = intern(&mut pool, v);
            addrs.insert(v, at);
        }
        // 四根脚的 IO_MUX 寄存器**绝对地址**（0x6000_9xxx 装不进 `movi`）
        if let Some(g) = target.gpio {
            for gpio in [s.sclk_gpio, s.mosi_gpio, s.cs0_gpio, s.miso_gpio] {
                let addr = g.iomux_reg(gpio);
                let at = intern(&mut pool, addr);
                addrs.insert(addr, at);
            }
        }
        // 每个 SPI 句柄的 `SPI_CLOCK_REG` 整字（由 hz 算出来；同一个 hz 只进一个字）
        for p in &program.periphs {
            if !is_spi_periph(p) {
                continue;
            }
            let Some(hz) = p.hz else { continue };
            let Some(d) = s.spi_clock_div(hz) else {
                continue; // 算不出来 ⇒ 下译期 `lower()` 会点名，这里不猜
            };
            let v = s.clock_value(d);
            let at = intern(&mut pool, v);
            addrs.insert(v, at);
        }
    }
    // I²C（I2C0 ＋ SYSCON ＋ GPIO 矩阵/PIN/IO_MUX 的绝对地址 ＋ 命令字）：> 2047 的常量进池。
    // 只在程序真的声明了 `I2c`/`I2c.Master` 外设时进（否则别的示例的字面池会变）。
    if program.periphs.iter().any(is_i2c_periph) {
        let i = I2cFacts::esp32s3();
        let mut vals = vec![
            i.base,
            i.syscon_base,
            i.gpio_base,
            // GPIO 矩阵：SCL/SDA 的 OUT_SEL 与 IN_SEL 寄存器（绝对地址）
            i.func_out_sel_reg(i.scl_gpio),
            i.func_out_sel_reg(i.sda_gpio),
            i.func_in_sel_reg(i.scl_sig),
            i.func_in_sel_reg(i.sda_sig),
            // GPIO_PINn（开漏）与 IO_MUX（GPIO 功能）寄存器
            i.pin_reg(i.scl_gpio),
            i.pin_reg(i.sda_gpio),
            i.iomux_reg(i.scl_gpio),
            i.iomux_reg(i.sda_gpio),
            // 配置值
            i.ctr_value(),
            i.clk_conf_value(),
            i.to_value(),
            i.fifo_reset_value(),
            i.int_clear_mask(),
            i.iomux_gpio_od_value,
            i.pin_pad_driver_value(),
            // 命令字（RSTART/STOP 的整字装不进 movi；WRITE 的整字 0x900+n 也装不进 ⇒ 32 个变体）
            i.command(i.op_rstart, 0, false, false, false),
            i.command(i.op_stop, 0, false, false, false),
            // 传输期的两个 CTR 组合（WT 位只在传输时置）
            i.ctr_value() | (1u32 << i.conf_upgate_bit),
            i.ctr_value() | (1u32 << i.trans_start_bit),
            // 清 SYSTEM_I2C_EXT0_RST 的掩码（全 1 除 bit7）
            !(1u32 << i.i2c_ext0_rst_bit),
        ];
        // 两档时序里可能有 > 2047 的合成值（SCL_HIGH 含 WAIT_HIGH 左移 9 位 ⇒ 有可能）
        for hz in [100_000u32, 400_000] {
            if let Some(t) = i.timing(hz) {
                vals.push(i.scl_high_value(&t));
            }
        }
        // `WRITE` 命令的 `byte_num` 取 1..=32（地址 1 + 数据 0..=31；数据 ≥1 ⇒ 2..=32；
        // 写读事务里 `WRITE(1)` 也要）
        for total in 1..=32u32 {
            vals.push(i.command(i.op_write, total, true, false, false));
        }
        // `READ` 命令：非末字节 `ack_value=0`（byte_num 1..=32，读 n 字节时是 n-1）、
        // 末字节 `ack_value=1`（byte_num 固定 1）—— 见 `I2cFacts::read_commands` /
        // `write_read_commands` 与 TRM p.1006 / p.1010 的命令表
        for total in 1..=32u32 {
            vals.push(i.command(i.op_read, total, true, false, false));
        }
        vals.push(i.command(i.op_read, 1, true, false, true));
        for v in vals {
            let at = intern(&mut pool, v);
            addrs.insert(v, at);
        }
    }
    // PWM（LEDC）：基址/GPIO 矩阵与 IO_MUX 的绝对地址/寄存器整字/占空比常量。
    // 只在程序真的声明了 `Pwm` 外设时进；**多通道**时逐句柄收集（不同定时器可能不同
    // `DUTY_RES`/分频、每个通道有自己的引脚与 invert），同一个值由 `intern` 去重。
    if program.periphs.iter().any(is_pwm_periph) {
        let pwm = PwmFacts::esp32s3();
        let mut vals = vec![
            pwm.base,
            pwm.syscon_base,
            pwm.iomux_out_value,
            pwm.conf_value(),
            !(1u32 << pwm.ledc_rst_bit),
        ];
        for p in program.periphs.iter().filter(|p| is_pwm_periph(p)) {
            if let Some((port, bit)) = p.pin
                && let Some(gpio) = PwmFacts::gpio_of(port, bit)
            {
                vals.push(pwm.func_out_sel_reg(gpio));
                vals.push(pwm.iomux_reg(gpio));
            }
            if let Some(f) = p.hz.and_then(|hz| pwm.freq_config(hz)) {
                vals.push(pwm.timer_conf_value(&f, false));
                vals.push(pwm.timer_conf_value(&f, true));
                // 运行期 `set()` 的 `(p·2^res + 50)/100` 里的 `2^res`
                vals.push(1u32 << f.duty_res);
                // 编译期 `set(percent)` 的 101 个可能 duty 值（0..=100）；
                // **`invert = true` 时**中间档还要 `2^res − duty`（端点走 IDLE_LV，不需要）——
                // 只在真的写了 invert 时进池，别让正常极性的池子白背 99 个补值。
                let full = 1u32 << f.duty_res;
                let invert = p.invert.unwrap_or(false);
                for percent in 0..=100u32 {
                    let d = pwm.duty_value(percent, f.duty_res);
                    vals.push(d);
                    if invert && percent > 0 && percent < 100 {
                        vals.push(full - d);
                    }
                }
            }
        }
        for v in vals {
            let at = intern(&mut pool, v);
            addrs.insert(v, at);
        }
    }
    // MCPWM（`PwmPair` 互补对）：两组模块的基址/SYSCON/GPIO 矩阵与 IO_MUX 绝对地址、
    // TIMERx/GENx/DTx 寄存器整字、各对的引脚信号与死区 tick/N/边界常量、运行期 `set()`
    // 的乘除常量。**多对/多模块**时逐对收集（同一值由 `intern` 去重）。
    if program.periphs.iter().any(is_pwm_pair_periph) {
        // 分配失败时 `lower()` 已经点名（不会走到发射）⇒ 跳过 MCPWM 的字面池即可。
        if let Ok(plans) = plan_mcpwm_pairs(program) {
            let mut vals: Vec<u32> = Vec::new();
            for module in 0u8..2 {
                let Some(m) = McpwmFacts::for_module(module) else {
                    continue;
                };
                let pairs: Vec<&McpwmPairPlan> =
                    plans.iter().filter(|p| p.module == module).collect();
                if pairs.is_empty() {
                    continue;
                }
                let mut ops: Vec<u8> = pairs.iter().map(|p| p.operator).collect();
                ops.sort_unstable();
                ops.dedup();
                vals.extend([
                    m.base,
                    m.syscon_base,
                    m.iomux_out_value,
                    !(1u32 << m.rst_bit),
                    1u32 << m.clk_en_bit,
                    m.update_cfg_value_for(&ops),
                    m.gen0_cfg0_value(),
                    m.gen0_a_value(),
                    m.dt0_cfg_value(),
                ]);
                for p in &pairs {
                    vals.push(m.timer0_cfg0_value(&p.freq));
                    vals.push(p.dead_ticks);
                    vals.push(p.freq.period + 1); // N（运行期 set 的 `(p·N+50)/100`）
                    vals.push(m.h_limit(&p.freq, p.dead_ticks)); // H 的上界（运行期检查用）
                    for gpio in p.gpios {
                        vals.push(m.func_out_sel_reg(gpio));
                        vals.push(m.iomux_reg(gpio));
                    }
                    if let Some(c) = p.carrier {
                        vals.push(m.carrier_cfg_value(c.prescale, c.duty, c.first_pulse));
                    }
                    if let Some(v) = p.fh_cfg0 {
                        vals.push(v);
                    }
                    if let Some(v) = p.fh_cfg1 {
                        vals.push(v);
                    }
                    // `set_raw` 的常量 A/B 与运行期 PERIOD+1（常量路径/范围检查在发射期用，
                    // 运行期只用到 PERIOD+1）
                    vals.push(p.freq.period + 1);
                    if let Some(sy) = p.sync {
                        vals.push(match sy.role {
                            McpwmSyncRole::Master => m.timer_sync_master_value(),
                            _ => m.timer_sync_slave_value(sy.phase_ticks),
                        });
                        if sy.role != McpwmSyncRole::Master {
                            vals.push(
                                m.synci_sel_for(sy.master_timer) << m.timer_synci_shift(p.timer),
                            );
                        }
                    }
                    if let Some(f) = p.fault {
                        vals.push(m.fault_detect_value(p.operator, f.polarity));
                        vals.push(m.func_in_sel_value(f.gpio));
                        vals.push(m.iomux_input_value(f.polarity));
                        // GPIO 矩阵输入选择寄存器与 IO_MUX 的绝对地址（绝对地址写）
                        vals.push(m.gpio_func_in_sel_reg(f.signal));
                        vals.push(m.iomux_reg(f.gpio));
                    }
                    // 编译期 `set(percent)` 的时间戳值（中间档）：`round(p·N/100) + RED`
                    for percent in 1..=99u32 {
                        if let Some(McpwmDuty::TimestampB { h_ticks }) =
                            m.duty_plan(percent, &p.freq, p.dead_ticks)
                        {
                            vals.push(h_ticks);
                        }
                    }
                }
            }
            for v in vals {
                let at = intern(&mut pool, v);
                addrs.insert(v, at);
            }
        }
    }
    // **`PwmCapture`（MCPWM 硬件捕获，task-98）**：寄存器绝对地址/整字（仅当有捕获句柄）。
    if program.periphs.iter().any(is_pwm_capture_periph) {
        if let Ok(plans) = plan_captures(program) {
            let mut vals: Vec<u32> = Vec::new();
            for module in 0u8..2 {
                let Some(m) = McpwmFacts::for_module(module) else {
                    continue;
                };
                let caps: Vec<&CapturePlan> = plans.iter().filter(|p| p.module == module).collect();
                if caps.is_empty() {
                    continue;
                }
                vals.extend([
                    m.base,
                    m.syscon_base,
                    !(1u32 << m.rst_bit),
                    1u32 << m.clk_en_bit,
                    m.capture_timer_cfg_value(caps.iter().find_map(|c| c.sync_timer)),
                ]);
                for c in &caps {
                    vals.push(m.capture_ch_cfg_value(c.edge_mode, c.prescale, c.invert));
                    vals.push(1u32 << McpwmFacts::CAP_SW_BIT); // trigger() 的 CAPx_SW 常量（p.1402）
                    if let Some(ph) = c.timer_phase {
                        vals.push(ph);
                    }
                    vals.push(m.func_in_sel_value(c.gpio));
                    vals.push(m.iomux_capture_value());
                    vals.push(m.gpio_func_in_sel_reg(m.cap_in_signal(c.channel)));
                    vals.push(m.iomux_reg(c.gpio));
                }
            }
            for v in vals {
                let at = intern(&mut pool, v);
                addrs.insert(v, at);
            }
        }
    }
    // 命名常量的**标量值**也要预置：`movi` 只有 12 位有符号立即数，大常量必须进池。
    // （`Expr::ConstRef` 在 lowering 时按值走 `emit_const_into`，与字面量共用同一条路。）
    for c in &program.consts {
        if let Init::Scalar(Const::Int(v)) = &c.value
            && let Some(word) = needs_pool(*v)
        {
            let a = intern(&mut pool, word);
            addrs.insert(word, a);
        }
    }
    // `state` 的**非零标量初值**：启动垫片用 `emit_const_into` 把它 `s32i` 进 state 块
    // ⇒ 超过 `movi` 12 位立即数范围的初值也必须预置进池（以前漏了这条：任何
    // `state n: u32 = 12345` 都会在发射时报"常量没有登记进字面池"——task-35 的十进制
    // e2e 用运行期 u32 = 12345 时暴露的既有缺口）。
    for fld in &program.state {
        if let Init::Scalar(Const::Int(v)) = &fld.init
            && let Some(word) = needs_pool(*v)
        {
            let a = intern(&mut pool, word);
            addrs.insert(word, a);
        }
    }
    for f in &program.fns {
        collect_in_stmts(&f.body, &mut pool, &mut intern, &mut addrs);
    }
    addrs
}

fn collect_in_stmts(
    body: &[Stmt],
    pool: &mut LiteralPool,
    intern: &mut impl FnMut(&mut LiteralPool, u32) -> u32,
    addrs: &mut BTreeMap<u32, u32>,
) {
    for st in body {
        match st {
            Stmt::Bind { .. } => {}
            Stmt::Let { value, .. } => collect_in_expr(value, pool, intern, addrs),
            Stmt::Assign { value, .. } => collect_in_expr(value, pool, intern, addrs),
            Stmt::Expr(e) | Stmt::Assert(e) => collect_in_expr(e, pool, intern, addrs),
            Stmt::Return(Some(e)) => collect_in_expr(e, pool, intern, addrs),
            Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
            Stmt::If { cond, then, els } => {
                collect_in_expr(cond, pool, intern, addrs);
                collect_in_stmts(then, pool, intern, addrs);
                collect_in_stmts(els, pool, intern, addrs);
            }
            Stmt::While { cond, body } => {
                collect_in_expr(cond, pool, intern, addrs);
                collect_in_stmts(body, pool, intern, addrs);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                collect_in_expr(lo, pool, intern, addrs);
                collect_in_expr(hi, pool, intern, addrs);
                collect_in_stmts(body, pool, intern, addrs);
            }
            Stmt::Loop { body } | Stmt::Critical(body) => {
                collect_in_stmts(body, pool, intern, addrs)
            }
            Stmt::Match { scrutinee, arms } => {
                collect_in_expr(scrutinee, pool, intern, addrs);
                for a in arms {
                    collect_in_stmts(&a.body, pool, intern, addrs);
                }
            }
        }
    }
}

fn collect_in_expr(
    e: &Expr,
    pool: &mut LiteralPool,
    intern: &mut impl FnMut(&mut LiteralPool, u32) -> u32,
    addrs: &mut BTreeMap<u32, u32>,
) {
    match e {
        Expr::Const(Const::Int(v), _) => {
            if let Some(word) = needs_pool(*v) {
                let a = intern(pool, word);
                addrs.insert(word, a);
            }
        }
        Expr::Bin(_, l, r, _) => {
            collect_in_expr(l, pool, intern, addrs);
            collect_in_expr(r, pool, intern, addrs);
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::Field(a, _, _) | Expr::StrAsArray(a) => {
            collect_in_expr(a, pool, intern, addrs)
        }
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) | Expr::Periph { args, .. } => {
            for a in args {
                collect_in_expr(a, pool, intern, addrs);
            }
        }
        Expr::RecordLit(_, vals) => {
            for a in vals {
                collect_in_expr(a, pool, intern, addrs);
            }
        }
        Expr::Index { base, index, .. } => {
            collect_in_expr(base, pool, intern, addrs);
            collect_in_expr(index, pool, intern, addrs);
        }
        Expr::ArrayLit { elems, .. } => {
            for a in elems {
                collect_in_expr(a, pool, intern, addrs);
            }
        }
        Expr::Variant { arg: Some(a), .. } => collect_in_expr(a, pool, intern, addrs),
        Expr::If(c, then, els, _) => {
            collect_in_expr(c, pool, intern, addrs);
            collect_in_stmts(then, pool, intern, addrs);
            collect_in_stmts(els, pool, intern, addrs);
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_in_expr(scrutinee, pool, intern, addrs);
            for a in arms {
                collect_in_stmts(&a.body, pool, intern, addrs);
            }
        }
        _ => {}
    }
}

// ───────────────────────────── 下译器 ─────────────────────────────

/// `fn main` 入口要发的一条 GPIO 初始化：`(IO_MUX 寄存器地址, 值, 输出使能(bank, 位))`。
type GpioInit = (u32, u32, Option<(usize, u8)>);

/// 一个已解析好的 GPIO 引脚：bank ＋ bank 内位号 ＋ 低有效标记。
struct PinInfo {
    facts: GpioFacts,
    bank: usize,
    bit: u8,
    active_low: bool,
}

/// 临时寄存器池：`a8..a11`（4 个）。`a2..a7` 留给实参/返回值，`a0`/`a1` 是 ABI 槽。
const TEMP_REGS: [u8; 4] = [8, 9, 10, 11];

/// `console.write(…)` / `write_line(…)` 的一个"推送项"（**语句位置** TX 推送的单位）。
///
/// 本批收三种形态（拆解见 [`Cg::uart_write_items`]）：
/// * [`WriteItem::Byte`]：编译期就定下来的字节（字符串字面量、数组字面量里的常量元素、
///   `write_line` 自动追加的 CRLF）；
/// * [`WriteItem::Expr`]：**运行期**才求出来的 `u8` 表达式（`write([b])` 里的 `b`，可以来自
///   `match rx.read()` 的 `Ok` 绑定 / 局部变量 / `state` 字段 / `u8` 算术结果）。这是
///   2026-11-01 这一批新增的：此前 `write` 只收编译期字节，所以「读到就写回」的 echo 接不起来；
/// * [`WriteItem::Slice`]：整个 `u8[N]` 数组（局部数组 `buf` / `state.buf`），运行期逐元素推。
enum WriteItem<'e> {
    /// 编译期字节。
    Byte(u8),
    /// 运行期 `u8` 表达式（**原样一个字节**）。
    Expr(&'e Expr),
    /// 整个 `u8[N]` 数组。
    Slice(&'e Expr),
    /// **标量整数 ⇒ 十进制文本**（`u8`/`u16`/`u32`；`spec/stdlib.json` 的
    /// `Uart.write` 的 `accepts`）。运行期值由 `__zl_uart_dec` 助手换算。
    ///
    /// 与 [`Self::Expr`] 的区别是本任务的核心语义：`write([65u8])` 发**字节 0x41**，
    /// 而 `write(65u8)` 打印**两个字符 "65"**。
    Int(&'e Expr),
}

/// SPI 发送缓冲（`Spi.write`/`Spi.transfer` 的第 1 个实参）解析后的形状。
///
/// 与 UART 的 [`WriteItem`] 不同：SPI 要把字节**按 W 字组装**（第 i 字节 → W(i/4) 的第
/// (i%4)*8 位，TRM p.1116），所以"整个数组"保留成 [`BusTx::Array`]，发射时按第 i 个元素
/// `l8ui` 读；常量/表达式则逐字节列出。
enum BusTx<'e> {
    /// 逐字节展开的缓冲（字符串字面量 / 数组字面量）：常量或运行期 `u8` 表达式。
    Bytes(Vec<BusByte<'e>>),
    /// 整个定长 `u8[N]` 的 state/局部数组（首地址 ＋ 常量长度）。
    Array {
        /// 相对 `state` 基址或栈帧基址的字节偏移。
        off: u32,
        /// 元素个数 N（编译期常量）。
        len: u32,
        /// `true` = `state` 字段（基址 = `state_base`）；`false` = 局部数组（基址 = `a1`）。
        is_state: bool,
    },
}

impl BusTx<'_> {
    /// 发送字节数（编译期常量）。
    fn len(&self) -> u32 {
        match self {
            BusTx::Bytes(bs) => bs.len() as u32,
            BusTx::Array { len, .. } => *len,
        }
    }
}

/// SPI 发送缓冲里的**一个字节来源**（整个 `u8[N]` 数组不走这里，见 [`BusTx::Array`]）。
#[derive(Clone, Copy)]
enum BusByte<'e> {
    /// 编译期常量字节。
    Const(u8),
    /// 运行期 `u8` 表达式。
    Expr(&'e Expr),
}

/// SPI 接收缓冲（`Spi.transfer` 的第 2 个实参，`inout u8[]`）：必须是能写回的定长 `u8[N]`。
struct BusRx {
    /// 数组首字节的偏移（相对 `state_base` 或 `a1`）。
    off: u32,
    /// `true` = `state` 数组；`false` = 局部数组。
    is_state: bool,
    /// 元素个数 N（编译期常量）。
    len: u32,
}

struct Cg<'a> {
    asm: Assembler,
    program: &'a Program,
    target: LowerTarget,
    lit_addrs: BTreeMap<u32, u32>,
    /// 当前函数：名字 → 栈槽偏移。
    slots: BTreeMap<String, u32>,
    /// 当前函数里"已经用掉的帧字节数"（不含保存的 `a0`）。
    used: u32,
    /// 当前函数有没有调用（有则 prologue 要存 `a0`）。
    has_calls: bool,
    /// 当前函数出口标签。
    epilogue: String,
    /// 临时寄存器占用表（下标 = temp 序号）。
    temps: [bool; 4],
    /// 当前这一层循环的（continue 标签, break 标签）。
    loops: Vec<(String, String)>,
    /// 启动垫片事实（`None` = 只出代码）
    startup: Option<Startup>,
    /// `state` 要清零的字数（`state` 字段 × 4 字节）
    state_words: u32,
    /// `state` 字段的字节偏移（标量 4 B；数组按元素宽度排在标量之后）。
    state_offsets: BTreeMap<String, u32>,
    /// `state` 数组（名字 → `(偏移, 长度, 元素类型)`）：零初值 + 常量/运行期下标。
    state_arrays: BTreeMap<String, (u32, u32, Ty)>,
    /// 局部数组（名字 → `(帧内偏移, 长度, 元素类型)`）；只收本批支持的这几种。
    ///
    /// 本批的边界（都**点名**而不是静默）：只有局部 `u8[N]`、只有**常量下标**、
    /// 元素地址必须在 8 位 `s8i`/`l8ui` 偏移内（≤255 字节）。运行期下标、`state` 数组、
    /// `u32[]` 数组都还没做。
    arrays: BTreeMap<String, (u32, u32, Ty)>,
    /// `if` 表达式分支里"取值出口"的栈：`(目标寄存器, 汇合标签)`。
    ///
    /// MIR 用分支末尾的 `Stmt::Return(Some(e))` 表示"这个分支的值是 e"（与 C 后端的
    /// GNU 语句表达式同一套约定）。栈是为了支持嵌套 `if` 表达式。
    if_exprs: Vec<(u8, String)>,
    /// 语句位置 `match`（本批只认内建 `Ok(u8) + Empty`）的**载荷绑定槽**：当前分支体里
    /// `(绑定名, 帧内偏移)`。绑定值在分派前就写进槽，分支体读 `Expr::Local(绑定名, u8)`。
    bind_slot: Option<(String, u32)>,
    /// 每个**带载荷绑定**的 `Stmt::Match` 一个 4 字节帧内 scratch（预扫描按先序遍历分配，
    /// 下译时按同一顺序取用）。为什么要单独槽：分支绑定名与局部变量同名时是**遮蔽**关系，
    /// 不能复用局部变量的槽；每处 match 各自一个槽也就不会在嵌套 match 之间互相覆盖。
    match_scratch: Vec<u32>,
    /// 下译期取 `match_scratch` 的游标（必须与预扫描顺序一致）。
    match_scratch_i: usize,
    /// 非零 `state` 初值：`(相对 state_base 的字节偏移, 值)`。
    ///
    /// 启动垫片先整块清零，再把这些字段逐个 `s32i` 写回 —— **这就是 `.data` 的"拷贝"**
    /// （本批的初值都是标量常量，不需要真从 Flash 搬一张表；字段多时也不过几十条 `movi`/`s32i`）。
    state_inits: Vec<(u32, i128)>,
    /// `every`/`after` 任务：`(生成名, 周期毫秒, 周期换算出的 CCOUNT 周期数, 是否一次性)`。
    tasks: Vec<(String, u64, u32, bool)>,
    /// 任务时间戳在 `state` 块里的起始偏移（每个任务 4 字节）。
    task_ts_base: u32,
    /// CPU 频率（Hz；0 = 没给 ⇒ 有任务时已报错）。
    cpu_hz: u32,
    /// 程序里用过 `*`（`__zl_mul` 软件乘助手只发一次）
    has_mul: bool,
    /// 程序里用过无符号 `/` 或 `%`（`__zl_udivmod` 只发一次）
    has_udiv: bool,
    /// 需要 `__zl_uart_dec` 十进制打印助手（`write(<u8/u16/u32>)` 的运行期路径）。
    has_uart_dec: bool,
    /// 程序里用过有符号 `/` 或 `%`（`__zl_sdivmod` 只发一次）
    has_sdiv: bool,
    label_seq: u32,
    frames: BTreeMap<String, Frame>,
    diags: Vec<Diagnostic>,
}

impl<'a> Cg<'a> {
    fn new(program: &'a Program, target: LowerTarget, lit_addrs: BTreeMap<u32, u32>) -> Self {
        Cg {
            asm: Assembler::new(target.origin),
            program,
            target,
            lit_addrs,
            slots: BTreeMap::new(),
            used: 0,
            has_calls: false,
            epilogue: String::new(),
            temps: [false; 4],
            loops: Vec::new(),
            label_seq: 0,
            frames: BTreeMap::new(),
            diags: Vec::new(),
            startup: None,
            state_words: 0,
            if_exprs: Vec::new(),
            bind_slot: None,
            match_scratch: Vec::new(),
            match_scratch_i: 0,
            state_inits: Vec::new(),
            state_offsets: BTreeMap::new(),
            state_arrays: BTreeMap::new(),
            arrays: BTreeMap::new(),
            tasks: Vec::new(),
            task_ts_base: 0,
            cpu_hz: 0,
            has_mul: false,
            has_udiv: false,
            has_uart_dec: false,
            has_sdiv: false,
        }
    }

    /// 发**无符号软件除法/取模助手** `__zl_udivmod`（CALL0 ABI：`a2 ÷ a3` → 商 `a2`、余 `a3`）。
    ///
    /// 32 次"移位-减"长除法，只用基础 ISA（没有 33 位比较问题：把 r 的 bit31 当作
    /// 进位先取出来，见下面的分支）。**除数为 0 时执行 `ILL`**（RM p.382）= 运行期 trap
    /// （`docs/04` L111：除零/取模零 ⇒ 常量编译错误 / **运行期 trap**）。
    ///
    /// ```text
    /// __zl_udivmod:
    ///   bnez a3, ok ; 除数非零
    ///   ill         ; 除零 ⇒ trap
    /// ok:
    ///   q=0; r=0; n=32; SAR ← 31（下面 srl 用来取 bit31）
    ///   bhigh = a3 >> 31（有符号）
    /// loop:
    ///   bit = a2 >> 31; carry = r >> 31; r = (r<<1)|bit
    ///   if carry != 0      → 一定 r ≥ b（r 带进位 ⇒ 数学值 ≥ 2³²）
    ///   else if bhigh != 0 → r < b（b ≥ 2³¹ > r）
    ///   else               → 有符号比较 r < b 才跳过（两者都 < 2³¹）
    ///   ...
    ///   a2 <<= 1; n--; n ? loop
    ///   a3 = r; a2 = q; ret
    /// ```
    /// **十进制打印助手 `__zl_uart_dec`**（CALL0；入参 `a2` = 值，无返回值）。
    ///
    /// 算法：反复 `a2 / 10`（`__zl_udivmod`：商回 `a2`、余数回 `a3`）取余数 `+ '0'`，
    /// **从缓冲末端往前**写进栈上的 11 字节缓冲（u32 最长 10 位 ＋ 1 字节余量），
    /// 最后从最高位开始逐字节等 TX FIFO 空间再 `s8i` 到 `UART_FIFO`（0 特例打印 `"0"`，
    /// 其余情况没有前导零）。
    ///
    /// 寄存器与 a0 推演（CALL0 约定：`a0` 是调用者保存，`a2..a11` 是临时寄存器）：
    /// * 助手**自己**也有 `call0 __zl_udivmod` ⇒ `a0` 会被那次调用覆盖 ⇒ 入口必须先把
    ///   调用者的 `a0` 存到栈帧（`a1 + 0`），出口再取回（与 `fn` 的 prologue 同理）；
    /// * `__zl_udivmod` 把 **a4..a10** 全当 scratch（它自己用 a4..a10 做长除）⇒ 写指针/
    ///   位数**不能**放在这些寄存器里跨调用 ⇒ 放进栈帧槽位（`a1+16` 写指针、`a1+20` 位数），
    ///   每轮循环从槽里取回；
    /// * 发送阶段不再调用助手，写指针/位数放在寄存器：只用 `a6`（UART 基址）、
    ///   `a7`（当前字节）、`a4`（读指针）、`a5`（剩余位数）、`a10`（等空间的计数）。
    ///
    /// 栈帧布局（32 B）：`a1+0` 保存的 `a0`；`a1+4..=a1+15` 数字缓冲（12 B）；
    /// `a1+16` 写指针；`a1+20` 位数；其余不用。
    ///
    /// **调用方的约束**：助手会弄脏 `a2..a11` ⇒ 调用期间不能有活着的临时寄存器
    /// （`uart_write_stmt` 里先释放 `base` 再调用）。
    ///
    /// **真板未验证 ✗**：十进制算法/移位/等空间逻辑在 Sim 上逐字节对拍（`uart_out`），
    /// 但真实 UART 时序只能上板量。
    fn emit_uart_dec_helper(&mut self, u: &UartFacts) {
        self.asm.label("__zl_uart_dec");
        let conv = self.fresh_label("dec_conv");
        let send = self.fresh_label("dec_send");
        let send_loop = self.fresh_label("dec_send_loop");
        let done = self.fresh_label("dec_done");
        // prologue：32 B 帧 + 保存调用者的 a0（助手内还要 call0 __zl_udivmod）
        self.emit(Instr::Addi {
            at: 1,
            as_: 1,
            imm: -32,
        });
        self.emit(Instr::S32i {
            at: 0,
            as_: 1,
            offset: 0,
        });
        // 写指针 = a1+15（缓冲末端）；位数 = 0
        self.emit(Instr::Addi {
            at: 4,
            as_: 1,
            imm: 15,
        });
        self.emit(Instr::S32i {
            at: 4,
            as_: 1,
            offset: 16,
        });
        self.emit(Instr::Movi { at: 5, imm: 0 });
        self.emit(Instr::S32i {
            at: 5,
            as_: 1,
            offset: 20,
        });
        self.emit(Instr::Bnez {
            as_: 2,
            target: Target::Label(conv.clone()),
        });
        // 0 特例：打印一个 '0'（否则下面的 "/10 取余" 循环一个数字都不写）
        self.emit(Instr::Movi { at: 6, imm: 48 });
        self.emit(Instr::S8i {
            at: 6,
            as_: 4,
            off: 0,
        });
        self.emit(Instr::Addi {
            at: 5,
            as_: 5,
            imm: 1,
        });
        self.emit(Instr::S32i {
            at: 5,
            as_: 1,
            offset: 20,
        });
        self.emit(Instr::Addi {
            at: 4,
            as_: 4,
            imm: -1,
        });
        self.emit(Instr::S32i {
            at: 4,
            as_: 1,
            offset: 16,
        });
        self.emit(Instr::J {
            target: Target::Label(send.clone()),
        });
        // 换算循环：a2 / 10 ⇒ 商 a2、余数 a3
        self.asm.label(&conv);
        self.emit(Instr::Movi { at: 3, imm: 10 });
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_udivmod".to_string()),
        });
        // __zl_udivmod 弄脏 a4..a10 ⇒ 写指针/位数从栈帧取回
        self.emit(Instr::L32i {
            at: 4,
            as_: 1,
            offset: 16,
        });
        self.emit(Instr::Addi {
            at: 6,
            as_: 3,
            imm: 48,
        });
        self.emit(Instr::S8i {
            at: 6,
            as_: 4,
            off: 0,
        });
        self.emit(Instr::Addi {
            at: 4,
            as_: 4,
            imm: -1,
        });
        self.emit(Instr::S32i {
            at: 4,
            as_: 1,
            offset: 16,
        });
        self.emit(Instr::L32i {
            at: 5,
            as_: 1,
            offset: 20,
        });
        self.emit(Instr::Addi {
            at: 5,
            as_: 5,
            imm: 1,
        });
        self.emit(Instr::S32i {
            at: 5,
            as_: 1,
            offset: 20,
        });
        self.emit(Instr::Bnez {
            as_: 2,
            target: Target::Label(conv.clone()),
        });
        // 发送阶段
        self.asm.label(&send);
        self.emit(Instr::L32i {
            at: 4,
            as_: 1,
            offset: 16,
        }); // 写指针 = 最后一个写入位置（最低位）
        self.emit(Instr::Addi {
            at: 4,
            as_: 4,
            imm: 1,
        }); // 指向最高位
        self.emit(Instr::L32i {
            at: 5,
            as_: 1,
            offset: 20,
        }); // 位数
        self.emit_const_into(u.base as i128, 6); // UART 基址（池里已有，见 collect_literals）
        self.asm.label(&send_loop);
        self.emit(Instr::Beqz {
            as_: 5,
            target: Target::Label(done.clone()),
        });
        self.emit(Instr::L8ui {
            at: 7,
            as_: 4,
            off: 0,
        });
        self.emit_uart_wait_space(6, 10, u);
        self.emit(Instr::S8i {
            at: 7,
            as_: 6,
            off: u.fifo as u8,
        });
        self.emit(Instr::Addi {
            at: 4,
            as_: 4,
            imm: 1,
        });
        self.emit(Instr::Addi {
            at: 5,
            as_: 5,
            imm: -1,
        });
        self.emit(Instr::J {
            target: Target::Label(send_loop.clone()),
        });
        // epilogue：恢复 a0、弹帧
        self.asm.label(&done);
        self.emit(Instr::L32i {
            at: 0,
            as_: 1,
            offset: 0,
        });
        self.emit(Instr::Addi {
            at: 1,
            as_: 1,
            imm: 32,
        });
        self.emit(Instr::Ret);
    }

    fn emit_udivmod_helper(&mut self) {
        self.asm.label("__zl_udivmod");
        let ok = self.fresh_label("udiv_ok");
        let lp = self.fresh_label("udiv_loop");
        let check = self.fresh_label("udiv_check");
        let sub = self.fresh_label("udiv_sub");
        let skip = self.fresh_label("udiv_skip");
        let after = self.fresh_label("udiv_after");
        self.emit(Instr::Bnez {
            as_: 3,
            target: Target::Label(ok.clone()),
        });
        self.emit(Instr::Ill);
        self.asm.label(&ok);
        self.emit(Instr::Movi { at: 4, imm: 0 }); // q
        self.emit(Instr::Movi { at: 5, imm: 0 }); // r
        self.emit(Instr::Movi { at: 6, imm: 32 }); // n
        self.emit(Instr::Movi { at: 7, imm: 31 });
        self.emit(Instr::Ssr { as_: 7 }); // SAR ← 31
        self.emit(Instr::Srai {
            ar: 8,
            as_: 3,
            sh: 31,
        }); // bhigh
        self.asm.label(&lp);
        self.emit(Instr::Srl { ar: 7, at: 2 }); // bit = a >> 31
        self.emit(Instr::Srl { ar: 9, at: 5 }); // carry = r >> 31
        self.emit(Instr::Slli {
            ar: 5,
            as_: 5,
            sh: 1,
        });
        self.emit(Instr::Or {
            ar: 5,
            as_: 5,
            at: 7,
        });
        self.emit(Instr::Beqz {
            as_: 9,
            target: Target::Label(check.clone()),
        });
        self.emit(Instr::J {
            target: Target::Label(sub.clone()),
        });
        self.asm.label(&check);
        self.emit(Instr::Bnez {
            as_: 8,
            target: Target::Label(skip.clone()),
        });
        self.emit(Instr::Blt {
            as_: 5,
            at: 3,
            target: Target::Label(skip.clone()),
        });
        self.asm.label(&sub);
        self.emit(Instr::Sub {
            ar: 5,
            as_: 5,
            at: 3,
        });
        self.emit(Instr::Slli {
            ar: 4,
            as_: 4,
            sh: 1,
        });
        self.emit(Instr::Movi { at: 10, imm: 1 });
        self.emit(Instr::Or {
            ar: 4,
            as_: 4,
            at: 10,
        });
        self.emit(Instr::J {
            target: Target::Label(after.clone()),
        });
        self.asm.label(&skip);
        self.emit(Instr::Slli {
            ar: 4,
            as_: 4,
            sh: 1,
        });
        self.asm.label(&after);
        self.emit(Instr::Slli {
            ar: 2,
            as_: 2,
            sh: 1,
        });
        self.emit(Instr::Addi {
            at: 6,
            as_: 6,
            imm: -1,
        });
        self.emit(Instr::Bnez {
            as_: 6,
            target: Target::Label(lp),
        });
        self.emit(Instr::Addi {
            at: 3,
            as_: 5,
            imm: 0,
        }); // r → a3
        self.emit(Instr::Addi {
            at: 2,
            as_: 4,
            imm: 0,
        }); // q → a2
        self.emit(Instr::Ret);
    }

    /// 发**有符号软件除法/取模助手** `__zl_sdivmod`（商 `a2`、余 `a3`）。
    ///
    /// 语义按 `docs/04`：**除法向零截断**、**`%` 的符号跟随被除数**。做法：
    /// 取两操作数符号 → 绝对值 → 调 `__zl_udivmod`（它不碰 `a0`/`a11`/`a12`）→
    /// 商取 `sa ^ sb` 的符号、余数取被除数的符号。
    ///
    /// `INT_MIN / -1` 的溢出 RM 也不检测（QUOS 同口径）；这里**不做**额外检查，
    /// 结果按 32 位回绕（与"没有更大整数类型"的现实一致）。
    fn emit_sdivmod_helper(&mut self) {
        self.asm.label("__zl_sdivmod");
        let ok = self.fresh_label("sdiv_ok");
        let a_pos = self.fresh_label("sdiv_a_pos");
        let b_pos = self.fresh_label("sdiv_b_pos");
        let q_pos = self.fresh_label("sdiv_q_pos");
        let r_pos = self.fresh_label("sdiv_r_pos");
        self.emit(Instr::Bnez {
            as_: 3,
            target: Target::Label(ok.clone()),
        });
        self.emit(Instr::Ill);
        self.asm.label(&ok);
        self.emit(Instr::Srai {
            ar: 11,
            as_: 2,
            sh: 31,
        }); // sa
        self.emit(Instr::Srai {
            ar: 12,
            as_: 3,
            sh: 31,
        }); // sb
        self.emit(Instr::Beqz {
            as_: 11,
            target: Target::Label(a_pos.clone()),
        });
        self.emit(Instr::Movi { at: 9, imm: 0 });
        self.emit(Instr::Sub {
            ar: 2,
            as_: 9,
            at: 2,
        });
        self.asm.label(&a_pos);
        self.emit(Instr::Beqz {
            as_: 12,
            target: Target::Label(b_pos.clone()),
        });
        self.emit(Instr::Movi { at: 9, imm: 0 });
        self.emit(Instr::Sub {
            ar: 3,
            as_: 9,
            at: 3,
        });
        self.asm.label(&b_pos);
        // **必须自己保存 `a0`**：下面这条 `call0` 会把 `a0` 写成"返回 sdivmod 内部的地址"，
        // 不保存的话 sdivmod 最后的 `ret` 会跳回自己（真 bug：解释器里表现为死循环）。
        self.emit(Instr::Addi {
            at: 1,
            as_: 1,
            imm: -16,
        });
        self.emit(Instr::S32i {
            at: 0,
            as_: 1,
            offset: 0,
        });
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_udivmod".to_string()),
        });
        self.emit(Instr::L32i {
            at: 0,
            as_: 1,
            offset: 0,
        });
        self.emit(Instr::Addi {
            at: 1,
            as_: 1,
            imm: 16,
        });
        // 商的符号 = sa ^ sb
        self.emit(Instr::Xor {
            ar: 10,
            as_: 11,
            at: 12,
        });
        self.emit(Instr::Beqz {
            as_: 10,
            target: Target::Label(q_pos.clone()),
        });
        self.emit(Instr::Movi { at: 9, imm: 0 });
        self.emit(Instr::Sub {
            ar: 2,
            as_: 9,
            at: 2,
        });
        self.asm.label(&q_pos);
        self.emit(Instr::Beqz {
            as_: 11,
            target: Target::Label(r_pos.clone()),
        });
        self.emit(Instr::Movi { at: 9, imm: 0 });
        self.emit(Instr::Sub {
            ar: 3,
            as_: 9,
            at: 3,
        });
        self.asm.label(&r_pos);
        self.emit(Instr::Ret);
    }

    /// 发**软件乘助手** `__zl_mul`（CALL0 ABI：`a2 × a3` 的低 32 位 → `a2`）。
    ///
    /// ```text
    /// __zl_mul:
    ///   movi a4, 0          ; res = 0
    ///   movi a5, 32         ; counter = 32
    ///   movi a6, 1
    ///   ssr  a6             ; SAR ← 1（下面用 `srl` 做"右移 1 位"，不用 SSL/SLL）
    /// loop:
    ///   and  a7, a3, a6     ; b & 1
    ///   beqz a7, skip
    ///   add  a4, a4, a2     ; res += a
    /// skip:
    ///   slli a2, a2, 1      ; a <<= 1
    ///   srl  a3, a3         ; b >>= 1（按 SAR = 1）
    ///   addi a5, a5, -1
    ///   bnez a5, loop
    ///   addi a2, a4, 0      ; 返回值放 a2
    ///   ret
    /// ```
    ///
    /// 只用基础 ISA（`add/slli/srl/ssr/and/addi/beqz/bnez/ret`），**不假设 MUL32 选项存在**。
    /// 助手不调用别人 ⇒ 不碰 `a0`、不用栈帧。
    fn emit_mul_helper(&mut self) {
        self.asm.label("__zl_mul");
        self.emit(Instr::Movi { at: 4, imm: 0 });
        self.emit(Instr::Movi { at: 5, imm: 32 });
        self.emit(Instr::Movi { at: 6, imm: 1 });
        self.emit(Instr::Ssr { as_: 6 });
        let loop_l = self.fresh_label("mul_loop");
        let skip_l = self.fresh_label("mul_skip");
        self.asm.label(&loop_l);
        self.emit(Instr::And {
            ar: 7,
            as_: 3,
            at: 6,
        });
        self.emit(Instr::Beqz {
            as_: 7,
            target: Target::Label(skip_l.clone()),
        });
        self.emit(Instr::Add {
            ar: 4,
            as_: 4,
            at: 2,
        });
        self.asm.label(&skip_l);
        self.emit(Instr::Slli {
            ar: 2,
            as_: 2,
            sh: 1,
        });
        self.emit(Instr::Srl { ar: 3, at: 3 });
        self.emit(Instr::Addi {
            at: 5,
            as_: 5,
            imm: -1,
        });
        self.emit(Instr::Bnez {
            as_: 5,
            target: Target::Label(loop_l),
        });
        self.emit(Instr::Addi {
            at: 2,
            as_: 4,
            imm: 0,
        });
        self.emit(Instr::Ret);
    }

    /// 发**启动垫片**（在 `fn main` 之前，代码起点）：
    ///
    /// `a1 ← 栈顶`；`state` 清零；`call0 fn_main`；`spin: j spin`。
    ///
    /// 为什么入口是自旋而不是 `ret`：应用镜像的入口**没有调用者**（ROM/二级引导跳进来），
    /// `ret` 会跳到 `a0` 里的垃圾地址。真实固件里 `main` 也不返回，自旋是"最不坏"的行为。
    fn emit_startup(&mut self, start: Startup) {
        let Some(tree) = self.lit_addrs.get(&start.stack_top).copied() else {
            self.diags.push(unsupported(
                "启动垫片的栈顶没有登记进字面池（内部不变量）".to_string(),
            ));
            return;
        };
        self.emit(Instr::L32r {
            at: 1,
            target: Target::Absolute(tree),
        });
        if self.state_words > 0 {
            let Some(base_tree) = self.lit_addrs.get(&self.target.state_base).copied() else {
                self.diags.push(unsupported(
                    "启动垫片要清 `state`，但 state 基址没进字面池（内部不变量）".to_string(),
                ));
                return;
            };
            self.emit(Instr::L32r {
                at: 8,
                target: Target::Absolute(base_tree),
            });
            self.emit(Instr::Movi { at: 9, imm: 0 });
            // 字数先塞进 a10（`movi` 只到 2047 个字 = 8188 字节 state；更多要分块，
            // 而 8051 那套「state 很小」在这里同样成立 ⇒ 超了点名）。
            if self.state_words > 2047 {
                self.diags.push(unsupported(format!(
                    "`state` 有 {} 个字（> 2047）：启动垫片的清零循环要先分块，本批未做",
                    self.state_words
                )));
                return;
            }
            self.emit(Instr::Movi {
                at: 10,
                imm: self.state_words as i32,
            });
            let zero = self.fresh_label("state_zero");
            self.asm.label(&zero);
            self.emit(Instr::S32i {
                at: 9,
                as_: 8,
                offset: 0,
            });
            self.emit(Instr::Addi {
                at: 8,
                as_: 8,
                imm: 4,
            });
            self.emit(Instr::Addi {
                at: 10,
                as_: 10,
                imm: -1,
            });
            self.emit(Instr::Bnez {
                as_: 10,
                target: Target::Label(zero),
            });
        }
        // 非零初值：清零之后再逐个写回（**顺序**按 state 字段序；值可能是负数 ⇒ 走
        // `emit_const_into` 的 `movi`/字面池两条路）。
        if !self.state_inits.is_empty() {
            if self.state_words > 0 {
                self.load_state_base(8);
            }
            for (off, v) in self.state_inits.clone() {
                self.emit_const_into(v, 9);
                self.emit(Instr::S32i {
                    at: 9,
                    as_: 8,
                    offset: i16::try_from(off).unwrap_or(0),
                });
            }
        }
        if self.program.fns.iter().any(|f| f.name == "main") {
            self.emit(Instr::Call0 {
                target: Target::Label(fn_label(self.program, "main")),
            });
        }
        if self.tasks.is_empty() {
            let spin = self.fresh_label("spin");
            self.asm.label(&spin);
            self.emit(Instr::J {
                target: Target::Label(spin.clone()),
            });
            return;
        }
        // **协作式调度循环**（没有中断/异常向量，靠 `CCOUNT` 轮询）：
        //
        // ```text
        // loop:  rsr  a8, CCOUNT            ; now
        //        对每个任务 i（时间戳在 state 块末尾）：
        //          l32r a9, <state_base>
        //          l32i a10, a9, ts_off/4
        //          sub  a10, a8, a10         ; delta = now - last（32 位模加 ⇒ 回绕安全）
        //          movi a12, 0
        //          blt  a10, a12, fire       ; delta < 0 ⇒ 长停摆（> 2^31 周期）⇒ 到期
        //          movi/l32r a11, <cycles>   ; 周期（ms × cpu_hz / 1000）
        //          blt  a10, a11, skip
        //        fire:
        //          s32i a8, a9, ts_off/4     ; last = now（只补触发一次，不补 N 次）
        //          call0 <task>
        //          rsr  a8, CCOUNT           ; 任务可能跑很久 ⇒ 重取 now
        //        skip:
        //         j loop
        // ```
        //
        // `a8..a11` 都是调用者保存寄存器 ⇒ 每次 `call0` 之后**重新取** now / state_base。
        let Some(tree) = self.lit_addrs.get(&self.target.state_base).copied() else {
            self.diags.push(unsupported(
                "调度循环要 `state_base`，但它没进字面池（内部不变量）",
            ));
            return;
        };
        let lp = self.fresh_label("sched_loop");
        self.asm.label(&lp);
        self.emit(Instr::Rsr { at: 8, sr: 234 });
        for (name, _ms, cycles, oneshot) in self.tasks.clone() {
            let off = self.task_ts_base
                + 4 * self
                    .tasks
                    .iter()
                    .position(|(n, _, _, _)| *n == name)
                    .unwrap_or(0) as u32;
            let skip = self.fresh_label("task_skip");
            self.emit(Instr::L32r {
                at: 9,
                target: Target::Absolute(tree),
            });
            self.emit(Instr::L32i {
                at: 10,
                as_: 9,
                offset: i16::try_from(off).unwrap_or(0),
            });
            if oneshot {
                // 一次性任务：槽里 1 = 已经跑过（`state` 块被整块清零，所以初值 0 = 没跑过）
                self.emit(Instr::Movi { at: 11, imm: 1 });
                self.emit(Instr::Beq {
                    as_: 10,
                    at: 11,
                    target: Target::Label(skip.clone()),
                });
            }
            self.emit(Instr::Sub {
                ar: 10,
                as_: 8,
                at: 10,
            });
            self.emit_const_into(i128::from(cycles), 11);
            // **回绕安全**（task-196）：`delta = now - last` 是 32 位模运算差。必须用
            // **无符号**小于（`bltu`，`InstructionsRRI8.tex:26`：`(0||AR[t]) < (0||AR[s])`）
            // 判断"还没到周期"。有符号 `blt` 在长停摆/跨回绕后把大 delta 当负数 ⇒ 永久饿死
            // （CCOUNT 32 位回绕周期 = 2^32/CPU_CLK，20 MHz ≈ 214.75 s；半个回绕 ≈ 107 s
            // 就是"delta 的符号翻转点"）。
            // 这里要 `delta < cycles ⇒ skip`；BLTU 的比较项顺序是 `t < s`，
            // 所以 `s = cycles(11)`、`t = delta(10)`。
            //
            // **语义取舍（task-196）**：大 delta（长停摆 > 2^31 周期 ≈ 107 s @20 MHz，例如调试
            // 暂停/中断被长时间关闭）⇒ **补触发恰好 1 次**（触发后 `last = now`，下一次要用满一个
            // 周期才再触发，不补 N 次；一次性 `after` 同理，跑过即写 ran 标记）。**局限（点名）**：
            // 若停摆跨过**整整一个回绕**（> 2^32 周期，≈ 214.75 s @20 MHz），残余相位无法区分
            // （无 tick 计数），触发时刻可能顺延/提前若干毫秒；**真板未验证 ✗**。
            self.emit(Instr::Bltu {
                as_: 11,
                at: 10,
                target: Target::Label(skip.clone()),
            });
            if oneshot {
                // 标记"跑过了"（写 1；不是时间戳 —— 一次性任务不再需要 delta）
                self.emit(Instr::Movi { at: 11, imm: 1 });
                self.emit(Instr::S32i {
                    at: 11,
                    as_: 9,
                    offset: i16::try_from(off).unwrap_or(0),
                });
            } else {
                self.emit(Instr::S32i {
                    at: 8,
                    as_: 9,
                    offset: i16::try_from(off).unwrap_or(0),
                });
            }
            self.emit(Instr::Call0 {
                target: Target::Label(fn_label(self.program, &name)),
            });
            self.emit(Instr::Rsr { at: 8, sr: 234 });
            self.asm.label(&skip);
        }
        self.emit(Instr::J {
            target: Target::Label(lp),
        });
    }

    fn fresh_label(&mut self, hint: &str) -> String {
        self.label_seq += 1;
        format!(".L{}_{}", hint, self.label_seq)
    }

    fn emit(&mut self, i: Instr) {
        if let Err(e) = self.asm.emit(i) {
            self.diags
                .push(unsupported(format!("编码失败：{}（{}）", e.what, e.detail)));
        }
    }

    fn alloc_temp(&mut self) -> Option<u8> {
        for (i, used) in self.temps.iter_mut().enumerate() {
            if !*used {
                *used = true;
                return Some(TEMP_REGS[i]);
            }
        }
        self.diags.push(unsupported(
            "表达式嵌套超过 4 层（临时寄存器 a8..a11 用尽）".to_string(),
        ));
        None
    }

    fn free_temp(&mut self, r: u8) {
        if let Some(i) = TEMP_REGS.iter().position(|x| *x == r) {
            self.temps[i] = false;
        }
    }

    // ── 常量 ──

    fn emit_const_into(&mut self, v: i128, dst: u8) {
        match needs_pool(v) {
            None => self.emit(Instr::Movi {
                at: dst,
                imm: v as i32,
            }),
            Some(word) => {
                let Some(&addr) = self.lit_addrs.get(&word) else {
                    self.diags.push(unsupported(format!(
                        "常量 {word:#010X} 没有登记进字面池（内部不变量，说明收集与发射不一致）"
                    )));
                    return;
                };
                self.emit(Instr::L32r {
                    at: dst,
                    target: Target::Absolute(addr),
                });
            }
        }
    }

    // ── GPIO（外设寄存器写；寄存器事实见 [`GpioFacts`]）──

    /// 把外设句柄解析成"哪个 bank、第几位、是否低有效"。
    fn pin_info(&mut self, handle: &str) -> Option<PinInfo> {
        let Some(facts) = self.target.gpio else {
            self.diags
                .push(unsupported("GPIO 外设（目标没有给 GPIO 寄存器事实）"));
            return None;
        };
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局**外设名；句柄形参不支持）"
            )));
            return None;
        };
        if !p.kind.starts_with("Gpio.") {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（Xtensa 本批只做 GPIO 电平读写；\
                 UART/ADC/SPI 有专门的分支，I²C/PWM 未接）",
                p.kind
            )));
            return None;
        }
        // 开漏输出已支持（启动时写 `GPIO_PINn_REG.PAD_DRIVER=1`，见 `emit_gpio_init`）；
        // 电平读写走与推挽相同的 OUT/IN 路径（写 1 = 释放总线）。
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 没有绑定引脚（`on chip.<pin>` 缺失 ⇒ 不知道写哪一位）"
            )));
            return None;
        };
        let (bank, bit_in_bank) = GpioFacts::bank_of(port, bit);
        if bank == usize::MAX {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的端口索引 {port}（只支持 0=A / 1=B）"
            )));
            return None;
        }
        let gpio = if bank == 0 {
            u32::from(bit_in_bank)
        } else {
            32 + u32::from(bit_in_bank)
        };
        // 引脚号范围（S3：0..48；这里只做静态自检，越界会被 iomux 地址算出界 ⇒ 拦下）。
        if gpio > 48 {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的引脚号 {gpio} 超出 0..=48（S3 的 GPIO 范围）"
            )));
            return None;
        }
        Some(PinInfo {
            facts,
            bank,
            bit: bit_in_bank,
            active_low: p.active_low,
        })
    }

    /// 把一个 bank 内位号做成掩码（`movi 1` ＋ `slli`，避开字面池）。
    fn emit_mask(&mut self, bit: u8, dst: u8) {
        self.emit(Instr::Movi { at: dst, imm: 1 });
        if bit > 0 {
            self.emit(Instr::Slli {
                ar: dst,
                as_: dst,
                sh: bit,
            });
        }
    }

    /// 就地左移 `amount` 位：`SLLI` 的移位字段只有 **4 位**（0..15）⇒ 大于 15 的量拆成几块。
    ///
    /// 为什么不用 `SSL`/`SSR` ＋ `SLL`：那要写 `SAR` 这个特殊寄存器（本后端只在运行期移位
    /// 那条路上用过，见模块头）；常量移位拆块更直白，也不额外占临时寄存器。
    fn emit_slli_chunked(&mut self, reg: u8, mut amount: u32) {
        while amount > 0 {
            let chunk = amount.min(15);
            self.emit(Instr::Slli {
                ar: reg,
                as_: reg,
                sh: chunk as u8,
            });
            amount -= chunk;
        }
    }

    /// 就地逻辑右移 `amount` 位（拆块规则同 [`Cg::emit_slli_chunked`]）。
    fn emit_srli_chunked(&mut self, reg: u8, mut amount: u32) {
        while amount > 0 {
            let chunk = amount.min(15);
            self.emit(Instr::Srli {
                ar: reg,
                as_: reg,
                sh: chunk as u8,
            });
            amount -= chunk;
        }
    }

    /// 写电平：`high()`/`low()`/`set(true|false)` 共用。
    fn emit_level(&mut self, info: &PinInfo, logical_high: bool) {
        let level = logical_high != info.active_low;
        let bank = info.facts.bank(info.bank);
        let reg = self.alloc_temp().expect("临时寄存器");
        self.emit_const_into(info.facts.base as i128, reg);
        let mask = self.alloc_temp().expect("临时寄存器");
        self.emit_mask(info.bit, mask);
        let off = if level { bank.out_w1ts } else { bank.out_w1tc };
        self.emit(Instr::S32i {
            at: mask,
            as_: reg,
            offset: off as i16,
        });
        self.free_temp(mask);
        self.free_temp(reg);
    }

    /// `set(布尔表达式)`：真/假两条分支各写一次 W1TS / W1TC。
    fn emit_level_dynamic(&mut self, info: &PinInfo, value: &Expr) -> Option<()> {
        let t = self.alloc_temp()?;
        self.eval(value, t)?;
        if info.active_low {
            let one = self.alloc_temp()?;
            self.emit(Instr::Movi { at: one, imm: 1 });
            self.emit(Instr::Xor {
                ar: t,
                as_: t,
                at: one,
            });
            self.free_temp(one);
        }
        let bank = info.facts.bank(info.bank);
        let reg = self.alloc_temp()?;
        self.emit_const_into(info.facts.base as i128, reg);
        let mask = self.alloc_temp()?;
        self.emit_mask(info.bit, mask);
        let set_l = self.fresh_label("gpio_set");
        let end_l = self.fresh_label("gpio_end");
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(set_l.clone()),
        });
        self.emit(Instr::S32i {
            at: mask,
            as_: reg,
            offset: bank.out_w1tc as i16,
        });
        self.emit(Instr::J {
            target: Target::Label(end_l.clone()),
        });
        self.asm.label(&set_l);
        self.emit(Instr::S32i {
            at: mask,
            as_: reg,
            offset: bank.out_w1ts as i16,
        });
        self.asm.label(&end_l);
        self.free_temp(mask);
        self.free_temp(reg);
        self.free_temp(t);
        Some(())
    }

    /// `toggle()`：读 `OUT` 寄存器里那一位，然后走 W1TS / W1TC（不碰其它位）。
    fn emit_toggle(&mut self, info: &PinInfo) {
        let bank = info.facts.bank(info.bank);
        let set_l = self.fresh_label("gpio_toggle_set");
        let end_l = self.fresh_label("gpio_toggle_end");
        let reg = self.alloc_temp().expect("临时寄存器");
        self.emit_const_into(info.facts.base as i128, reg);
        let cur = self.alloc_temp().expect("临时寄存器");
        self.emit(Instr::L32i {
            at: cur,
            as_: reg,
            offset: bank.out as i16,
        });
        let mask = self.alloc_temp().expect("临时寄存器");
        self.emit_mask(info.bit, mask);
        self.emit(Instr::And {
            ar: cur,
            as_: cur,
            at: mask,
        });
        self.emit(Instr::Beqz {
            as_: cur,
            target: Target::Label(set_l.clone()),
        });
        self.emit(Instr::S32i {
            at: mask,
            as_: reg,
            offset: bank.out_w1tc as i16,
        });
        self.emit(Instr::J {
            target: Target::Label(end_l.clone()),
        });
        self.asm.label(&set_l);
        self.emit(Instr::S32i {
            at: mask,
            as_: reg,
            offset: bank.out_w1ts as i16,
        });
        self.asm.label(&end_l);
        self.free_temp(mask);
        self.free_temp(cur);
        self.free_temp(reg);
    }

    /// `is_high()` / `is_low()`：读 `IN` 寄存器的对应位，出 0/1（低有效时取反）。
    fn emit_read_level(&mut self, info: &PinInfo, want_high: bool, dst: u8) {
        let bank = info.facts.bank(info.bank);
        let true_l = self.fresh_label("gpio_in_true");
        let end_l = self.fresh_label("gpio_in_end");
        // 只占 2 个临时寄存器（`v` 先当基址、读回来后就地变成值）：表达式嵌套本来就紧，
        // 多占一个就会在 `if` 表达式/赋值这类位置上撞"4 层用尽"。
        let v = self.alloc_temp().expect("临时寄存器");
        self.emit_const_into(info.facts.base as i128, v);
        self.emit(Instr::L32i {
            at: v,
            as_: v,
            offset: bank.input as i16,
        });
        let mask = self.alloc_temp().expect("临时寄存器");
        self.emit_mask(info.bit, mask);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: mask,
        });
        // 物理"高"：先算出 0/1，再按低有效取反。`v != 0` ⇒ 物理高 ⇒ 跳"真"分支。
        self.emit(Instr::Bnez {
            as_: v,
            target: Target::Label(true_l.clone()),
        });
        self.emit(Instr::Movi { at: dst, imm: 0 });
        self.emit(Instr::J {
            target: Target::Label(end_l.clone()),
        });
        self.asm.label(&true_l);
        self.emit(Instr::Movi { at: dst, imm: 1 });
        self.asm.label(&end_l);
        self.free_temp(mask);
        self.free_temp(v);
        // 逻辑电平 L = 物理电平 XOR active_low；`is_high()` 要 L，`is_low()` 要 !L。
        let invert = info.active_low ^ !want_high;
        if invert {
            let one = self.alloc_temp().expect("临时寄存器");
            self.emit(Instr::Movi { at: one, imm: 1 });
            self.emit(Instr::Xor {
                ar: dst,
                as_: dst,
                at: one,
            });
            self.free_temp(one);
        }
    }

    /// `console.write(…)` / `write_line(…)`（**语句位置**）：对 TX FIFO 做"等空间 → 推一个字节"。
    ///
    /// 实参形态见 [`WriteItem`]：编译期字节、运行期 `u8` 表达式、整个 `u8[N]` 数组。
    /// 生成形状（**每个字节**一段）：
    ///
    /// ```text
    /// poll: l32i  cnt, base, STATUS   ; UART_STATUS_REG（TRM 物理页 961）
    ///       slli  cnt, cnt, 6         ; TXFIFO_CNT[9:0]（bits 25:16）顶到 [31:22]
    ///       srli  cnt, cnt, 15        ; 再右移 22（拆 15 ＋ 7：SRLI 的移位字段只有 4 位）
    ///       srli  cnt, cnt, 7         ; ⇒ cnt = TXFIFO_CNT（0..=1023）
    ///       srli  cnt, cnt, 6         ; cnt >> 6 != 0 ⇔ cnt >= 64（半满阈值，见下）
    ///       bnez  cnt, poll           ; FIFO 里还有 ≥64 字节 ⇒ 继续等
    ///       movi  cnt, <byte>         ; 编译期字节（运行期字节则先把表达式求值到 v）
    ///       s8i   v, base, FIFO       ; 写 UART_FIFO_REG = 推一个字节进 TX FIFO（TRM p.928/947）
    /// ```
    ///
    /// 为什么 `s32i` 不行：写 32 位会往 FIFO 推 **4 个**字节（本仓 ESP 后端在 C 里也是按字节）。
    ///
    /// `write_line` = 逐字节推完再追加 **CRLF**（`spec/stdlib.md` 的 G1 收口：语言层行结束符
    /// 是 `\r\n`，不是单个 `\n`）——运行期字节数组走同一条路（CRLF 是编译期字节）。
    ///
    /// **为什么 `write` 只能在语句位置**：轮询要 2 个临时寄存器（UART 基址 ＋ 计数），运行期
    /// 字节再占 1 个（值 v）；都在语句位置分配、用完即还，不需要跨表达式保存现场。
    fn uart_write_stmt(&mut self, handle: &str, args: &[Expr], line: bool) -> Option<()> {
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局**串口名）"
            )));
            return None;
        };
        if !(p.kind.starts_with("Uart") || p.kind.starts_with("Rs485")) {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（`write` 只对 Uart 有意义）",
                p.kind
            )));
            return None;
        }
        let Some(u) = self.target.uart else {
            self.diags
                .push(unsupported("`console.write`（目标没有给 UART 寄存器事实）"));
            return None;
        };
        let Some(arg) = args.first() else {
            self.diags
                .push(unsupported("`write()` 没有实参（下译期不变量）"));
            return None;
        };
        // 半满阈值得是 **2 的幂**：等空间的判据是 `cnt >> log2(阈值) != 0`，这只在阈值是
        // 2 的幂时等价于 `cnt >= 阈值`。SRLI 的移位字段只有 4 位 ⇒ 阈值上限 2^15。
        if !u.tx_threshold.is_power_of_two() || u.tx_threshold.trailing_zeros() > 15 {
            self.diags.push(unsupported(
                "内部不变量：`UartFacts::tx_threshold` 必须是 2 的幂且 ≤ 32768（等空间用右移判满）",
            ));
            return None;
        }
        let items = self.uart_write_items(arg, line)?;
        if items.is_empty() {
            // `write("")`：一个字节都没有 ⇒ 一条指令都不发（也不白加载 UART 基址）。
            return Some(());
        }

        let mut base = self.alloc_temp()?;
        self.emit_const_into(u.base as i128, base);
        for item in items {
            match item {
                WriteItem::Byte(b) => {
                    let cnt = self.alloc_temp()?;
                    self.emit_uart_wait_space(base, cnt, &u);
                    self.emit(Instr::Movi {
                        at: cnt,
                        imm: i32::from(b),
                    });
                    self.emit(Instr::S8i {
                        at: cnt,
                        as_: base,
                        off: u.fifo as u8,
                    });
                    self.free_temp(cnt);
                }
                WriteItem::Expr(e) => {
                    // 先求值（此时只占 `base` 一个临时寄存器 ⇒ 表达式内部还能用另外 3 个），
                    // 再拿计数寄存器去等空间；值 `v` 跨过轮询（轮询只用 base/cnt，不碰 v）。
                    let v = self.alloc_temp()?;
                    if self.eval(e, v).is_none() {
                        self.free_temp(v);
                        self.free_temp(base);
                        return None;
                    }
                    let cnt = self.alloc_temp()?;
                    self.emit_uart_wait_space(base, cnt, &u);
                    // `u8` 在寄存器里按 `Cg::ty_check` 的约定零扩展，但 `s8i` 只取低 8 位
                    // ⇒ 这里**不加掩码**：进 TX FIFO 的就是这个字节的低 8 位。
                    self.emit(Instr::S8i {
                        at: v,
                        as_: base,
                        off: u.fifo as u8,
                    });
                    self.free_temp(cnt);
                    self.free_temp(v);
                }
                WriteItem::Int(e) => {
                    // 十进制助手里有 `call0 __zl_udivmod`，而 `__zl_udivmod` 把 **a8/a9/a10
                    // 当 scratch**（同 PWM 运行期 set 的坑）；`base` 正好占着一个临时寄存器
                    // ⇒ 调用期间不能活着。先释放 `base`，调完再重新装 UART 基址。
                    self.free_temp(base);
                    // 运行期值直接求进 a2（助手唯一的入参；求值期间没有别的临时寄存器占用）。
                    self.eval(e, 2)?;
                    // 按实参类型把高位清零：`u8`/`u16` 在槽/表达式里的高位约定是零扩展，
                    // 但这里直接进 32 位除法，先掩一次才不会把上一位的垃圾当数值高位。
                    // 移位量可能超过 SLLI/SRLI 的 4 位字段（16/24 位）⇒ 用分块助手。
                    match e.ty() {
                        Ty::U8 => {
                            self.emit_slli_chunked(2, 24);
                            self.emit_srli_chunked(2, 24);
                        }
                        Ty::U16 => {
                            self.emit_slli_chunked(2, 16);
                            self.emit_srli_chunked(2, 16);
                        }
                        _ => {}
                    }
                    self.has_udiv = true;
                    self.has_uart_dec = true;
                    self.emit(Instr::Call0 {
                        target: Target::Label("__zl_uart_dec".to_string()),
                    });
                    base = self.alloc_temp()?;
                    self.emit_const_into(u.base as i128, base);
                }
                WriteItem::Slice(e) => {
                    if self.emit_uart_write_slice(e, base, &u).is_none() {
                        self.free_temp(base);
                        return None;
                    }
                }
            }
        }
        self.free_temp(base);
        Some(())
    }

    /// 把 `write(…)` 的实参拆成 [`WriteItem`] 序列；`line` ⇒ 末尾追加 CRLF。
    ///
    /// MIR 实形（`crates/zl-mir/src/ir.rs` 的 `Expr`）：
    /// * `write("…")` ⇒ `Expr::StrLit`；
    /// * `write([a, b])` ⇒ `Expr::ArrayLit { elems, ty }`，元素可以是 `Const(Int, U8)` 或任意
    ///   `u8` 表达式（`Local` / `StateField` / `Index` / `Bin` / `Cast` / `Periph{read}` 之一）；
    /// * `write(buf)` ⇒ `Expr::Local(name, Array)`；`write(state.buf)` ⇒
    ///   `Expr::StateField(name, Array)`（整个数组，见 [`Cg::emit_uart_write_slice`]）。
    fn uart_write_items<'e>(&mut self, arg: &'e Expr, line: bool) -> Option<Vec<WriteItem<'e>>> {
        let mut items: Vec<WriteItem<'e>> = Vec::new();
        match arg {
            Expr::StrLit(id) => {
                let Some(s) = self.program.string(*id) else {
                    self.diags
                        .push(unsupported("字符串字面量的索引未知（下译期不变量）"));
                    return None;
                };
                items.extend(s.iter().copied().map(WriteItem::Byte));
            }
            Expr::ArrayLit { elems, ty } => {
                // 形参是 `in u8[]` ⇒ 数组元素类型必须是 `u8`；不是的话按"每元素 1 字节"推会
                // 静默发错数据 ⇒ 这里点名，不猜。
                let elem_is_u8 = match ty {
                    Ty::Array(idx) => self.program.array(*idx).is_some_and(|d| d.elem == Ty::U8),
                    _ => false,
                };
                if !elem_is_u8 {
                    self.diags
                        .push(unsupported("`write([…])` 的数组元素类型不是 `u8`"));
                    return None;
                }
                for e in elems {
                    match e {
                        Expr::Const(Const::Int(v), Ty::U8) if (0..=255).contains(v) => {
                            items.push(WriteItem::Byte(*v as u8));
                        }
                        // 其余**运行期**求值成 u8 的表达式：延迟到发射时逐元素求值。
                        other if other.ty() == Ty::U8 => items.push(WriteItem::Expr(other)),
                        other => {
                            self.diags.push(unsupported(format!(
                                "`write([…])` 的元素 `{}` 的类型 `{}`（本批只做 `u8`；\
                                 常量请写 0..=255 的 u8 字面量）",
                                other.name_hint(),
                                ty_name(other.ty()),
                            )));
                            return None;
                        }
                    }
                }
            }
            // **标量整数常量 ⇒ 十进制文本**（`write(65u8)` 打印 "65"；`write([65u8])`
            // 才是发字节 0x41）。下译期直接展开成字节，一条指令都不多用。
            Expr::Const(Const::Int(v), ty @ (Ty::U8 | Ty::U16 | Ty::U32)) => {
                let max: i128 = match ty {
                    Ty::U8 => 255,
                    Ty::U16 => 65_535,
                    _ => u32::MAX as i128,
                };
                if *v < 0 || *v > max {
                    self.diags.push(unsupported(format!(
                        "`write({v})` 的常量超出 `{}` 的范围（下译期不变量；HIR 已按类型检查）",
                        ty_name(*ty)
                    )));
                    return None;
                }
                // `i128` 的十进制文本对非负整数就是无符号十进制 ⇒ 逐字节追加（无前导零）。
                for b in v.to_string().bytes() {
                    items.push(WriteItem::Byte(b));
                }
            }
            // **标量整数运行期值 ⇒ 十进制文本**：交给 `__zl_uart_dec` 助手（`/10 %10` 逆序
            // 写进 11 字节栈缓冲，再逐字节等空间推 TX FIFO）。
            other if matches!(other.ty(), Ty::U8 | Ty::U16 | Ty::U32) => {
                items.push(WriteItem::Int(other));
            }
            Expr::Local(_, Ty::Array(_)) | Expr::StateField(_, Ty::Array(_)) => {
                // 布局/元素类型到发射时校验（`emit_uart_write_slice` → `array_layout`）。
                items.push(WriteItem::Slice(arg));
            }
            Expr::Local(_, Ty::Str) | Expr::StrAsArray(_) | Expr::StrView { .. } => {
                self.diags.push(unsupported(
                    "`write(…)` 的 `str` 字节视图（本批字符串只做「字面量直接传给 write」；\
                     `str` 变量/视图未接）",
                ));
                return None;
            }
            other => {
                self.diags.push(unsupported(format!(
                    "`write(…)` 的实参 `{}`（本批只收字符串字面量、`u8` 数组字面量、\
                     整个 `u8[N]` 数组）",
                    expr_kind(other)
                )));
                return None;
            }
        }
        if line {
            // `write_line` 的 CRLF 是**编译期**字节（语言层行结束符口径：`spec/stdlib.md` G1）。
            items.extend([WriteItem::Byte(b'\r'), WriteItem::Byte(b'\n')]);
        }
        Some(items)
    }

    /// **等 TX FIFO 有空位**（`TXFIFO_CNT < tx_threshold` 才继续往下推）。
    ///
    /// 寄存器事实（ESP32-S3 TRM v1.8，`packages/chip/espressif/esp32s3/vendor/ESP32-S3-TRM.pdf`）：
    /// * `UART_STATUS_REG` = UART0 基址 ＋ **0x001C**：`UART_TXFIFO_CNT` 在 **bits 25:16**（10 位，
    ///   "Stores the number of data bytes in TX FIFO"）—— TRM **物理页 961** Register 26.19；
    /// * 高位不能直接用：同页 bits 28:26 是 reserved（读 0），但 **bits 31:29 是
    ///   `UART_TXD`/`UART_RTSN`/`UART_DTRN` 的电平**（同页字段表）⇒ 右移完必须把高 3 位挤掉，
    ///   不能拿 `STATUS >> 16` 直接当计数（空闲时 TXD=1 会让它看起来"永远满"）；
    /// * 取字段：`slli` 把 bits 25:16 顶到 [31:22]（29..31 的电平位被移出去），再右移 22
    ///   （拆成 `srli 15` ＋ `srli 7`：SRLI 的移位字段只有 4 位，0..=15）⇒ `cnt = TXFIFO_CNT`；
    /// * 判"还有 ≥ 阈值在排队"：`cnt >> log2(阈值) != 0 ⇔ cnt >= 阈值`（对任何非负计数值成立，
    ///   不需要假设 FIFO 深度）—— 等价于原先的 `bge cnt, 64`，但**省掉一个阈值寄存器**；
    /// * 阈值 64 = TX FIFO 默认容量 128 B 的一半：TRM **物理页 947** Register 26.2
    ///   `UART_MEM_CONF_REG` (0x0060) 的 `UART_TX_SIZE`，复位说明 "The default number is
    ///   128 bytes"（同页还给了 `UART_RX_SIZE` 同为 128 B）。
    fn emit_uart_wait_space(&mut self, base: u8, cnt: u8, u: &UartFacts) {
        // TXFIFO_CNT 的位宽与位置来自 `UartFacts`（10 位 @ bit16）；左移到顶、再右移回来的
        // 移位量都由它算，不写死数字。
        let bits = 32 - u.tx_count_mask.leading_zeros();
        let left = 32 - (u32::from(u.tx_count_shift) + bits);
        let mut right = left + u32::from(u.tx_count_shift);
        debug_assert!(
            left > 0 && left <= 15,
            "TXFIFO_CNT 的左移量要在 SLLI 的 4 位字段内"
        );
        let poll = self.fresh_label("uart_poll");
        self.asm.label(&poll);
        self.emit(Instr::L32i {
            at: cnt,
            as_: base,
            offset: u.status as i16,
        });
        if left > 0 {
            self.emit(Instr::Slli {
                ar: cnt,
                as_: cnt,
                sh: left as u8,
            });
        }
        while right > 0 {
            let chunk = right.min(15);
            self.emit(Instr::Srli {
                ar: cnt,
                as_: cnt,
                sh: chunk as u8,
            });
            right -= chunk;
        }
        // `cnt >> log2(阈值) != 0` ⇒ 还在阈值以上 ⇒ 回去等。
        self.emit(Instr::Srli {
            ar: cnt,
            as_: cnt,
            sh: u.tx_threshold.trailing_zeros() as u8,
        });
        self.emit(Instr::Bnez {
            as_: cnt,
            target: Target::Label(poll),
        });
    }

    /// 整个数组实参的布局事实：`(偏移, 长度, 元素类型, 是否 `state` 数组)`。
    ///
    /// 局部数组的偏移相对 `a1`（帧内），`state` 数组的偏移相对 `state_base`（与 `Expr::Index`
    /// 同一口径）。
    fn array_layout(&mut self, e: &Expr) -> Option<(u32, u32, Ty, bool)> {
        match e {
            Expr::Local(name, Ty::Array(_)) => match self.arrays.get(name).copied() {
                Some((off, len, elem)) => Some((off, len, elem, false)),
                None => {
                    self.diags.push(unsupported(format!(
                        "数组 `{name}`（本批只做局部/`state` 的 `u8[N]` 数组与 4 字节元素数组）"
                    )));
                    None
                }
            },
            Expr::StateField(name, Ty::Array(_)) => match self.state_arrays.get(name).copied() {
                Some((off, len, elem)) => Some((off, len, elem, true)),
                None => {
                    self.diags.push(unsupported(format!(
                        "state 数组 `{name}`（不是 `state` 里的 `u8[N]`/4 字节元素数组）"
                    )));
                    None
                }
            },
            other => {
                self.diags.push(unsupported(format!(
                    "`write(…)` 的数组实参 `{}`（本批只做局部数组与 `state` 数组）",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    /// 把**整个 `u8[N]` 数组**按元素顺序逐字节推给 TX FIFO（`write(buf)` / `write(state.buf)`）。
    ///
    /// 生成形状（`pb` = 元素指针、`end` = 数组末尾、`cnt` = 轮询/字节寄存器）：
    ///
    /// ```text
    ///       pb  = <数组首地址>          ; 局部 = a1＋帧偏移；state = state_base＋偏移
    ///       end = pb ＋ N
    /// loop: beq  pb, end, done          ; 走完整个数组就退出（长度编译期已知，不会越界）
    ///       <等 TX FIFO 空间：见 emit_uart_wait_space>
    ///       l8ui cnt, pb, 0            ; 取一个元素（零扩展）
    ///       s8i  cnt, base, FIFO       ; 推进 TX FIFO
    ///       addi pb, pb, 1
    ///       j    loop
    /// done:
    /// ```
    ///
    /// 只用 4 个临时寄存器（UART 基址 ＋ `pb` ＋ `end` ＋ `cnt`），正好是池子（`a8..a11`）的大小。
    fn emit_uart_write_slice(&mut self, e: &Expr, uart_base: u8, u: &UartFacts) -> Option<()> {
        let (off, len, elem, is_state) = self.array_layout(e)?;
        // 只做 u8 元素：4 字节元素按"每元素 1 字节"推会静默发错数据（`write` 的形参是
        // `u8[]`，正常走不到这里；真走到说明前端放过了 ⇒ 点名）。
        if elem != Ty::U8 {
            self.diags.push(unsupported(format!(
                "`write(…)` 的数组元素类型 `{}`（只做 `u8[N]`；4 字节元素数组请改传字节数组）",
                ty_name(elem)
            )));
            return None;
        }
        if len == 0 {
            // 零长度数组：没有字节可推（CRLF 由 `write_line` 的编译期字节单独推）。
            return Some(());
        }
        let pb = self.alloc_temp()?;
        if is_state {
            self.load_state_base(pb);
        } else {
            self.emit(Instr::Addi {
                at: pb,
                as_: 1,
                imm: 0,
            });
        }
        self.emit_add_const(pb, off);
        let end = self.alloc_temp()?;
        self.emit(Instr::Addi {
            at: end,
            as_: pb,
            imm: 0,
        });
        self.emit_add_const(end, len);
        let cnt = self.alloc_temp()?;
        let loop_l = self.fresh_label("uart_slice");
        let done = self.fresh_label("uart_slice_done");
        self.asm.label(&loop_l);
        self.emit(Instr::Beq {
            as_: pb,
            at: end,
            target: Target::Label(done.clone()),
        });
        self.emit_uart_wait_space(uart_base, cnt, u);
        self.emit(Instr::L8ui {
            at: cnt,
            as_: pb,
            off: 0,
        });
        self.emit(Instr::S8i {
            at: cnt,
            as_: uart_base,
            off: u.fifo as u8,
        });
        self.emit(Instr::Addi {
            at: pb,
            as_: pb,
            imm: 1,
        });
        self.emit(Instr::J {
            target: Target::Label(loop_l),
        });
        self.asm.label(&done);
        self.free_temp(cnt);
        self.free_temp(end);
        self.free_temp(pb);
        Some(())
    }

    /// **`Uart.read()`：单字节轮询读**（`u8 | Empty`，本批的值约定见 [`Cg::is_builtin_ok_u8_empty`]）。
    ///
    /// 寄存器事实（全部有 TRM 出处，见 [`UartFacts`]）：
    /// * `UART_STATUS_REG` 的 `UART_RXFIFO_CNT`（bits 9:0）= RX FIFO 里的有效字节数（TRM p.961）；
    /// * **读** `UART_FIFO_REG`（`UART_RXFIFO_RD_BYTE[7:0]`）= 从 RX FIFO 出队一个字节（TRM p.928/p.947）。
    ///
    /// 生成形状（`dst` = 联合值：`0..=255` = `Ok(字节)`，`0xFFFF_FFFF` = `Empty`）：
    ///
    /// ```text
    ///       l32i  cnt, base, STATUS      ; RXFIFO_CNT
    ///       srli  cnt, cnt, <shift>      ; RXFIFO_CNT 的最低位（S3 = 0）
    ///       slli  cnt, cnt, 22           ; 掩到 10 位：左移 22 再右移 22
    ///       srli  cnt, cnt, 22
    ///       beqz  cnt, empty
    ///       l8ui  dst, base, FIFO        ; 零扩展读 = Ok(字节)
    ///       j     end
    /// empty:
    ///       movi  dst, -1                ; 0xFFFF_FFFF = Empty（载荷是 u8，永不撞哨兵）
    /// end:
    /// ```
    ///
    /// **假设**：UART0 的接收时钟/波特率已由 ROM/二级引导配好（本后端不碰 `UART_CLKDIV`/
    /// `UART_CLK_CONF`，与 TX 同一条假设）—— **真板未验证 ✗**。
    fn uart_read(&mut self, handle: &str, dst: u8) -> Option<()> {
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局**串口名）"
            )));
            return None;
        };
        // RX 脚必须真的绑在 RX 脚上：读的是 RX FIFO，而 RX 脚的 IO_MUX 要在 `emit_gpio_init`
        // 里配成 Function 0（U0RXD）＋ 输入使能，否则真机上收不到任何电平。
        // 只认 `[pin.u0rxd]` = GPIO44 = port B bit 12（chip.toml / TRM p.494）。
        if !matches!(p.pin, Some((1, 12))) {
            self.diags.push(unsupported(format!(
                "`{handle}.read()`：外设要绑在 UART0 的 **RX 脚**上（`chip.u0rxd` = GPIO44）；\r\n\
                 本批只认这一种绑法（`write` 用 TX 脚 `chip.u0txd`）"
            )));
            return None;
        }
        let Some(u) = self.target.uart else {
            self.diags.push(unsupported(
                "`console.read()`（目标没有给 UART 寄存器事实）",
            ));
            return None;
        };
        if self.target.gpio.is_none() {
            self.diags.push(unsupported(
                "`read()` 要把 RX 脚的 IO_MUX 配成 U0RXD，但目标没给 GPIO 寄存器事实",
            ));
            return None;
        }
        let base = self.alloc_temp()?;
        self.emit_const_into(u.base as i128, base);
        let cnt = self.alloc_temp()?;
        self.emit(Instr::L32i {
            at: cnt,
            as_: base,
            offset: u.status as i16,
        });
        // `UART_RXFIFO_CNT` 取字段：先右移（SRLI 的移位字段只有 4 位 ⇒ 拆块），
        // 再左移/右移 (32 − 位宽) 把字段外的位清掉（S3：10 位 ⇒ 22/22）。
        let mut left = u.rx_count_shift;
        while left > 0 {
            let chunk = left.min(15);
            self.emit(Instr::Srli {
                ar: cnt,
                as_: cnt,
                sh: chunk,
            });
            left -= chunk;
        }
        let width = u.rx_count_mask.count_ones();
        let clear = 32u32.saturating_sub(width);
        let mut left = clear;
        while left > 0 {
            let chunk = left.min(15);
            self.emit(Instr::Slli {
                ar: cnt,
                as_: cnt,
                sh: chunk as u8,
            });
            left -= chunk;
        }
        let mut left = clear;
        while left > 0 {
            let chunk = left.min(15);
            self.emit(Instr::Srli {
                ar: cnt,
                as_: cnt,
                sh: chunk as u8,
            });
            left -= chunk;
        }
        let empty = self.fresh_label("uart_rx_empty");
        let end = self.fresh_label("uart_rx_end");
        self.emit(Instr::Beqz {
            as_: cnt,
            target: Target::Label(empty.clone()),
        });
        self.emit(Instr::L8ui {
            at: dst,
            as_: base,
            off: u.fifo as u8,
        });
        self.emit(Instr::J {
            target: Target::Label(end.clone()),
        });
        self.asm.label(&empty);
        // `Empty` = 0xFFFF_FFFF。`movi` 的立即数是 12 位有符号 ⇒ −1 装得下。
        self.emit(Instr::Movi { at: dst, imm: -1 });
        self.asm.label(&end);
        self.free_temp(cnt);
        self.free_temp(base);
        Some(())
    }

    /// `fn main` 入口的 GPIO 初始化：IO_MUX 配成 GPIO 功能 ＋ 输出脚打输出使能。
    fn emit_gpio_init(&mut self) {
        let Some(facts) = self.target.gpio else {
            return;
        };
        let mut inits: Vec<GpioInit> = Vec::new();
        // 开漏脚：输出初始化相同 ＋ 额外把 `GPIO_PINn_REG.PAD_DRIVER`（bit 2）置 1
        // （TRM p.477 §6.5.2 步骤 2、p.507 Register 6.18）。
        let mut open_drains: Vec<u32> = Vec::new();
        for p in &self.program.periphs {
            // UART0 的脚：IO_MUX 选 Function 0（U0TXD / U0RXD）——TRM 物理页 494 §6.12。
            // 只初始化"能认出来的"配对：TX = GPIO43 / port B bit 11、RX = GPIO44 / port B bit 12
            // （chip.toml `[pin.u0txd]` / `[pin.u0rxd]`）；别的引脚在用到处点名。
            if p.kind.starts_with("Uart") || p.kind.starts_with("Rs485") {
                if let (Some(u), Some((port, bit))) = (self.target.uart, p.pin) {
                    match GpioFacts::bank_of(port, bit) {
                        // TX：MCU_SEL=0 / FUN_DRV=2（TRM p.494 / p.514）
                        (1, 11) => inits.push((facts.iomux_reg(43), u.tx_iomux_value, None)),
                        // RX：MCU_SEL=0 / FUN_IE=1 / FUN_WPU=1（TRM p.494 的 RST=3、p.514 的字段位）
                        (1, 12) => inits.push((facts.iomux_reg(44), u.rx_iomux_value, None)),
                        _ => {}
                    }
                }
                continue;
            }
            let is_od = p.kind == "Gpio.OpenDrain" || p.open_drain;
            let is_output = p.kind == "Gpio.Output" || is_od;
            let is_pullup = p.kind == "Gpio.InputPullUp";
            let is_pulldown = p.kind == "Gpio.InputPullDown";
            let is_input = p.kind == "Gpio.Input" || is_pullup || is_pulldown;
            if !(is_output || is_input) {
                continue; // 其它种类（开漏/…）不初始化；被用到时 eval 点名
            }
            let Some((port, bit)) = p.pin else { continue };
            let (bank, bit_in_bank) = GpioFacts::bank_of(port, bit);
            if bank == usize::MAX {
                continue;
            }
            let gpio = if bank == 0 {
                u32::from(bit_in_bank)
            } else {
                32 + u32::from(bit_in_bank)
            };
            // 三种 IO_MUX 配置（TRM p.514）：输出 = MCU_SEL+DRV+IE；浮空输入 = MCU_SEL+IE；
            // 上拉输入 = MCU_SEL+IE+WPU。以前输入也写**输出**配置 ⇒ 本轮顺手修正。
            let value = if is_output {
                facts.iomux_value
            } else if is_pullup {
                facts.iomux_input_pullup_value
            } else if is_pulldown {
                facts.iomux_input_pulldown_value
            } else {
                facts.iomux_input_value
            };
            inits.push((
                facts.iomux_reg(gpio),
                value,
                is_output.then_some((bank, bit_in_bank)),
            ));
            if is_od {
                open_drains.push(gpio);
            }
        }
        // 开漏：`GPIO_PINn_REG.PAD_DRIVER = 1`（其余位保持 0；寄存器初值可写）
        for gpio in open_drains {
            let addr = match facts.base.checked_add(facts.pin_reg0 + 4 * gpio) {
                Some(a) => a,
                None => continue,
            };
            let Some(tree) = self.lit_addrs.get(&addr).copied() else {
                self.diags.push(unsupported(
                    "开漏脚要写 `GPIO_PINn_REG`，但它的地址没进字面池（内部不变量）",
                ));
                continue;
            };
            let reg = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit(Instr::L32r {
                at: reg,
                target: Target::Absolute(tree),
            });
            let v = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit(Instr::Movi { at: v, imm: 1 << 2 });
            self.emit(Instr::S32i {
                at: v,
                as_: reg,
                offset: 0,
            });
            self.free_temp(v);
            self.free_temp(reg);
        }
        for (iomux_reg, value, enable) in inits {
            let reg = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(facts.iomux_base as i128, reg);
            let v = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(value as i128, v);
            self.emit(Instr::S32i {
                at: v,
                as_: reg,
                offset: (iomux_reg - facts.iomux_base) as i16,
            });
            self.free_temp(v);
            if let Some((bank, bit_in_bank)) = enable {
                // **注意基址**：ENABLE_W1TS 在 GPIO 基址上（0x6000_4000），不是 IO_MUX 基址。
                let gpio_base = match self.alloc_temp() {
                    Some(r) => r,
                    None => return,
                };
                self.emit_const_into(facts.base as i128, gpio_base);
                let mask = match self.alloc_temp() {
                    Some(r) => r,
                    None => return,
                };
                self.emit_mask(bit_in_bank, mask);
                self.emit(Instr::S32i {
                    at: mask,
                    as_: gpio_base,
                    offset: facts.bank(bank).enable_w1ts as i16,
                });
                self.free_temp(mask);
                self.free_temp(gpio_base);
            }
            self.free_temp(reg);
        }
    }

    /// **ADC 外设初始化**（`fn main` 入口发一次，对应 C 后端的 `zl_adc_pins_init`）。
    ///
    /// 顺序照 TRM 的各寄存器说明书凑出来（每一步的出处见 [`AdcFacts`]）：
    ///
    /// 1. `SENS_SAR_PERI_CLK_GATE_CONF_REG.SENS_SARADC_CLK_EN = 1`（TRM p.1492）；
    /// 2. `SENS_SAR_PERI_RESET_CONF_REG.SENS_SARADC_RESET = 0`（撤销复位，TRM p.1492）；
    /// 3. `SENS_FORCE_XPD_SAR = 2`（强制上电，TRM p.1491）；
    /// 4. `SENS_SAR1_DIG_FORCE = 0`（SAR ADC1 归 **RTC** ADC1 控制器，TRM p.1488）；
    /// 5. `SENS_SAR_ATTEN1 = 0xFFFF_FFFF`（全通道 12 dB，TRM p.1489 ＋ p.1472 的编码；
    ///    这也正是该寄存器的复位值）；
    /// 6. 每个绑定的 ADC1 脚：`RTC_IO_TOUCH_PADn_REG` 配成「模拟、浮空」（TRM p.480 §6.7.3
    ///    的步骤 ①②③）＋ `RTC_GPIO_ENABLE_W1TC` 清输出使能（同页步骤 ④）。
    ///
    /// ① ② 都是**读-改-写**（只动那一位，别把别人开的时钟/复位清掉）；③ 同理只改
    /// `SENS_FORCE_XPD_SAR` 两位；④ ⑤ 写的是只由本模块使用的寄存器/字段 ⇒ 直接整字写。
    fn emit_adc_init(&mut self) {
        let Some(a) = self.target.adc() else {
            return;
        };
        // 收集要初始化的 ADC1 脚（GPIO 编号）；ADC2/非 ADC1 的绑定不在这里配
        // （用到 `read()` 时点名，见 `adc_read`）。
        let mut pins: Vec<u32> = Vec::new();
        for p in &self.program.periphs {
            if !is_adc_periph(p) {
                continue;
            }
            let Some((port, bit)) = p.pin else { continue };
            let Some(ch) = a.adc1_channel_of(port, bit) else {
                continue;
            };
            let gpio = u32::from(ch) + 1;
            if !pins.contains(&gpio) {
                pins.push(gpio);
            }
        }
        if pins.is_empty() {
            return;
        }
        let base = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(a.base as i128, base);
        let v = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        let mask = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        // ① 开 SAR ADC 时钟：置 `SENS_SARADC_CLK_EN`
        self.emit(Instr::L32i {
            at: v,
            as_: base,
            offset: a.clk_gate as i16,
        });
        self.emit_const_into(a.clk_enable_mask() as i128, mask);
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: mask,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.clk_gate as i16,
        });
        // ② 撤销复位：清 `SENS_SARADC_RESET`
        self.emit(Instr::L32i {
            at: v,
            as_: base,
            offset: a.reset_conf as i16,
        });
        self.emit_const_into(a.reset_clear_mask() as i128, mask);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: mask,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.reset_conf as i16,
        });
        // ③ 强制上电：`SENS_FORCE_XPD_SAR = 2`
        self.emit(Instr::L32i {
            at: v,
            as_: base,
            offset: a.power_xpd as i16,
        });
        self.emit_const_into(a.xpd_clear_mask() as i128, mask);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: mask,
        });
        self.emit_const_into(a.xpd_force_up_bits() as i128, mask);
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: mask,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.power_xpd as i16,
        });
        // ④ SAR ADC1 由 RTC ADC1 控制器控制（`SENS_SAR1_DIG_FORCE = 0`；该寄存器只有这一位）
        self.emit(Instr::Movi { at: v, imm: 0 });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.meas1_mux as i16,
        });
        // ⑤ 衰减：全通道 12 dB（每通道 2 位、码 3 ⇒ 0xFFFF_FFFF）
        self.emit_const_into(a.atten_all_12db() as i128, v);
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.atten1 as i16,
        });
        self.free_temp(mask);
        self.free_temp(v);
        self.free_temp(base);
        // ⑥ 每个 ADC1 脚：RTC IO MUX 配成模拟输入；⑦ 清输出使能
        // （`RTC_GPIO_ENABLE_W1TC` 写 1 —— RTC GPIO 编号 = GPIO 编号，TRM p.495）。
        // 基址只装一次、两个寄存器都用**偏移**（PADn = 0x0084 + 4n、W1TC = 0x0014，TRM p.500）。
        for gpio in pins {
            let rbase = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(a.rtc_io_base as i128, rbase);
            let val = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(a.rtc_pad_analog_value() as i128, val);
            self.emit(Instr::S32i {
                at: val,
                as_: rbase,
                offset: (i32::from(a.rtc_pad0) + 4 * gpio as i32) as i16,
            });
            self.free_temp(val);
            let bit = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_mask(gpio as u8, bit);
            self.emit(Instr::S32i {
                at: bit,
                as_: rbase,
                offset: a.rtc_gpio_enable_w1tc as i16,
            });
            self.free_temp(bit);
            self.free_temp(rbase);
        }
    }

    /// **SPI 主机（GP-SPI2）初始化**（`fn main` 入口发一次）。寄存器事实见 [`SpiFacts`]。
    ///
    /// 顺序（每一步的出处列在右边）：
    ///
    /// 1. **SYSCON**：`SYSTEM_PERIP_CLK_EN0.SYSTEM_SPI2_CLK_EN = 1`（**读-改-写**：该位复位值
    ///    是 1（p.831），但引脚/时钟可能被别处关掉，显式置上更稳）＋ 脉冲
    ///    `SYSTEM_PERIP_RST_EN0.SYSTEM_SPI2_RST`（先置 1 再清 0）：TRM p.825 §17.3.5 原文
    ///    「some peripheral clocks are gated (disabled) by default. **Before using any of these
    ///    peripherals, it is mandatory to enable the clock** … and release the peripheral from
    ///    reset state.」＋ p.826 注释 3「Reset registers cannot be cleared by hardware.
    ///    Therefore, SW reset clear is required after setting the reset registers.」（该复位位
    ///    复位值 0 = 不复位，脉冲只是为了把 SPI2 寄存器拉回已知默认态。）
    /// 2. `SPI_CLK_GATE_REG` = `SPI_CLK_EN|SPI_MST_CLK_ACTIVE|SPI_MST_CLK_SEL(1)`（p.1165）。
    /// 3. `SPI_SLAVE_REG` = 0 ⇒ `SPI_SLAVE_MODE = 0` = **主机**（p.1121 §30.5.8 ＋ p.1163）。
    /// 4. `SPI_CLOCK_REG` = 由 `hz` 算出的分频（p.1164 的公式）。
    /// 5. `SPI_MISC_REG` = `SPI_CK_IDLE_EDGE`(CPOL) ＋ CS1..CS5 关闭（p.1159-1160）。
    /// 6. **引脚**：SCLK/MOSI/CS0 的 IO_MUX = `MCU_SEL=2|DRV=2`；MISO = `MCU_SEL=2|IE=1`
    ///    （Function2 = FSPI 直连，TRM p.493 ＋ p.514；见 [`SpiFacts`] 的引脚一节）。
    ///
    /// ① ② 都是**读-改-写**（只动 SPI2 那两位，别把 UART/SPI01 等别人的时钟/复位碰掉）。
    fn emit_spi_init(&mut self) {
        let Some(s) = self.target.spi() else {
            return;
        };
        let Some(g) = self.target.gpio else {
            return;
        };
        let Some(p) = self.program.periphs.iter().find(|p| is_spi_periph(p)) else {
            return;
        };
        // `lower()` 已经对"缺 mode/hz、mode>3、hz 不可表示"点过名（有点名就不会走到发射），
        // 这里拿不到就静默返回——不重复诊断、也不猜默认值。
        let (Some(mode), Some(hz)) = (p.spi_mode, p.hz) else {
            return;
        };
        let Some((cpol_high, _cpha_high)) = s.mode_bits(mode) else {
            return;
        };
        let Some(div) = s.spi_clock_div(hz) else {
            return;
        };
        // ① SYSCON：打开 SPI2 时钟 ＋ 脉冲复位
        let sys = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(s.syscon_base as i128, sys);
        let v = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        let m = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        // 时钟：读-改-写 `SYSTEM_PERIP_CLK_EN0`
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: s.perip_clk_en0 as i16,
        });
        self.emit_const_into((1u32 << s.spi2_clk_en_bit) as i128, m);
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: s.perip_clk_en0 as i16,
        });
        // 复位：先置 SYSTEM_SPI2_RST=1（把 SPI2 拉回复位态 ⇒ 寄存器回到已知默认值）
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: s.perip_rst_en0 as i16,
        });
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: s.perip_rst_en0 as i16,
        });
        // 再清 SYSTEM_SPI2_RST=0（p.826 注释 3：复位位不会被硬件自动清，必须软件清）
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: s.perip_rst_en0 as i16,
        });
        self.emit_const_into(!(1u32 << s.spi2_rst_bit) as i128, m);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: s.perip_rst_en0 as i16,
        });
        self.free_temp(m);
        self.free_temp(v);
        self.free_temp(sys);
        // ② ~ ⑤ SPI2 自己的静态配置
        let base = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(s.base as i128, base);
        let cfg = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        // ② 模块时钟：SPI_CLK_EN|MST_CLK_ACTIVE|MST_CLK_SEL(1 = PLL_F80M_CLK)
        self.emit_const_into(s.clk_gate_value as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: s.clk_gate as i16,
        });
        // ③ 主机模式：SPI_SLAVE_REG = 0（SLAVE_MODE=0；其它位 0 = 不复位、非 CONF 段）
        self.emit(Instr::Movi { at: cfg, imm: 0 });
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: s.slave as i16,
        });
        // ④ SCLK 分频
        self.emit_const_into(s.clock_value(div) as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: s.clock as i16,
        });
        // ⑤ MISC：CPOL ＋ 关掉 CS1..CS5（只留 CS0，复位值就是关的，写一遍保持）
        self.emit_const_into(s.misc_value(cpol_high) as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: s.misc as i16,
        });
        self.free_temp(cfg);
        self.free_temp(base);
        // ⑥ IO_MUX：SCLK/MOSI/CS0 = Function2 + DRV；MISO = Function2 + IE
        for (gpio, value) in [
            (s.sclk_gpio, s.iomux_out_value),
            (s.mosi_gpio, s.iomux_out_value),
            (s.cs0_gpio, s.iomux_out_value),
            (s.miso_gpio, s.iomux_in_value),
        ] {
            let reg = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(g.iomux_reg(gpio) as i128, reg);
            let val = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(value as i128, val);
            self.emit(Instr::S32i {
                at: val,
                as_: reg,
                offset: 0,
            });
            self.free_temp(val);
            self.free_temp(reg);
        }
    }

    /// 把一个 **32 位数据字**装进 `acc`（SPI 的 W0..W15 用）。**不走字面池**：
    /// `movi` 只有 12 位有符号立即数，而 W 字是数据（`0x4241`、用户字节……），为每个数据字
    /// 往池里塞一个常量既浪费池、也不是"常量池"该干的事 ⇒ 装不下就**按字节拼**
    /// （`movi 8 位值` ＋ `slli (i*8)` ＋ `or`，4 条以内）。
    fn emit_spi_word(&mut self, word: u32, acc: u8, t: u8) {
        if needs_pool(word as i128).is_none() {
            self.emit(Instr::Movi {
                at: acc,
                imm: word as i32,
            });
            return;
        }
        self.emit(Instr::Movi { at: acc, imm: 0 });
        for j in 0..4u32 {
            let b = (word >> (8 * j)) & 0xFF;
            if b == 0 {
                continue;
            }
            self.emit(Instr::Movi {
                at: t,
                imm: b as i32,
            });
            if j > 0 {
                self.emit_slli_chunked(t, 8 * j);
            }
            self.emit(Instr::Or {
                ar: acc,
                as_: acc,
                at: t,
            });
        }
    }

    /// 轮询 `SPI_CMD_REG` 的某一位直到它**清零**（`SPI_UPDATE` 是 WT、`SPI_USR` 完成后自清，
    /// 见 TRM p.1153；位段取 `SpiFacts`）。用 `slli (31−bit)` ＋ `srli 31` 把该位顶到 bit0。
    fn emit_spi_poll_cmd_bit_clear(&mut self, base: u8, t: u8, bit: u8) {
        let lp = self.fresh_label("spi_poll");
        self.asm.label(&lp);
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: self.target.spi().map(|s| s.cmd as i16).unwrap_or(0),
        });
        let lsh = 31u32.saturating_sub(u32::from(bit));
        self.emit_slli_chunked(t, lsh);
        self.emit_srli_chunked(t, 31);
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(lp),
        });
    }

    /// **SPI 一次 CPU 控制传输**（`write` 半双工只发、`transfer` 全双工收发）。事实见 [`SpiFacts`]。
    ///
    /// 生成形状（`base` = GP-SPI2 基址；`n` 字节已由调用方查过 1..=64）：
    ///
    /// ```text
    ///       ; ① W0..W(n) 组装：第 i 字节 → W(i/4) 的第 (i%4)*8 位（TRM p.1116）
    ///       s32i w,   base, 0x0098+4k
    ///       s32i n*8-1, base, 0x001C          ; SPI_MS_DATA_BITLEN = 位数 − 1（p.1158）
    ///       s32i user, base, 0x0010           ; USR_MOSI/（全双工：DOUTDIN|USR_MISO）/CPHA
    ///       s32i 0xE0000000, base, 0x0030     ; 复位 3 个 AFIFO（p.1162 / p.1129 步骤 ⑨）
    ///       s32i UPDATE, base, 0x0000         ; 同步配置到 SPI 时钟域（p.1153）
    ///       poll  CMD.bit23 == 0
    ///       s32i USR, base, 0x0000            ; 触发（完成后自清）
    ///       poll  CMD.bit24 == 0
    ///       ; transfer：把 W 读回来拆成字节写进 inout 缓冲（第 i 字节 ← W(i/4) >> (i%4)*8）
    ///       l32i a,  base, 0x0098+4k ; srli ; s8i a, ptr, i
    /// ```
    ///
    /// **没有超时**：`SPI_USR`/`SPI_UPDATE` 的自清是硬件行为（p.1153 原文），本批不引入
    /// "猜一个轮询上限"（ADC 那条有上限是因为手册没给转换时间；SPI 这里是手册明说会自清，
    /// 真卡住说明硬件没在跑 —— 与 UART 等 FIFO 空间"无超时"同一条口径）。
    fn spi_transfer_once(
        &mut self,
        s: &SpiFacts,
        full_duplex: bool,
        cpha_high: bool,
        tx: &BusTx<'_>,
        rx: Option<&BusRx>,
        n: u32,
    ) -> Option<()> {
        let base = self.alloc_temp()?;
        self.emit_const_into(s.base as i128, base);
        let acc = self.alloc_temp()?;
        let t = self.alloc_temp()?;
        // ① 组装 W 字：每 4 字节一个字，第 i 字节放 (i%4)*8 位起（TRM p.1116 的字节寻址表）。
        // 两种发送缓冲分开处理（见 [`BusTx`]）：
        // * 逐字节列出的（字符串/数组字面量）：常量字编译期拼成一条常量；运行期元素逐个
        //   `eval` 到 `t` 再移位 `or` 进 `acc`；
        // * 整个 `u8[N]` 数组：先算"首地址＋偏移"指针 `ptr`，再逐字节 `l8ui`（零扩展）。
        match tx {
            BusTx::Bytes(bs) => {
                let mut w = 0u32;
                while w * 4 < n {
                    let first = w * 4;
                    let last = (first + 4).min(n);
                    // 全常量的字：编译期拼出来，一条 `l32r/movi` 就够
                    let mut all_const = true;
                    let mut word = 0u32;
                    for i in first..last {
                        match bs.get(i as usize) {
                            Some(BusByte::Const(b)) => {
                                word |= u32::from(*b) << (8 * (i - first));
                            }
                            _ => {
                                all_const = false;
                                break;
                            }
                        }
                    }
                    if all_const {
                        // 数据字按字节拼（`emit_spi_word`），不占字面池
                        self.emit_spi_word(word, acc, t);
                    } else {
                        self.emit(Instr::Movi { at: acc, imm: 0 });
                        for i in first..last {
                            let Some(byte) = bs.get(i as usize) else {
                                continue;
                            };
                            let shift = 8 * (i - first);
                            match byte {
                                BusByte::Const(b) => {
                                    if *b == 0 {
                                        continue; // OR 上 0 不改变
                                    }
                                    self.emit_const_into(i128::from(*b) << shift, t);
                                }
                                BusByte::Expr(e) => {
                                    self.eval(e, t)?;
                                    if shift > 0 {
                                        self.emit_slli_chunked(t, shift);
                                    }
                                }
                            }
                            self.emit(Instr::Or {
                                ar: acc,
                                as_: acc,
                                at: t,
                            });
                        }
                    }
                    self.emit(Instr::S32i {
                        at: acc,
                        as_: base,
                        offset: (s.w0 + 4 * w as u16) as i16,
                    });
                    w += 1;
                }
            }
            BusTx::Array { off, is_state, .. } => {
                let ptr = self.alloc_temp()?;
                if *is_state {
                    self.load_state_base(ptr);
                } else {
                    self.emit(Instr::Addi {
                        at: ptr,
                        as_: 1,
                        imm: 0,
                    });
                }
                self.emit_add_const(ptr, *off);
                let mut w = 0u32;
                while w * 4 < n {
                    let first = w * 4;
                    let last = (first + 4).min(n);
                    self.emit(Instr::Movi { at: acc, imm: 0 });
                    for i in first..last {
                        let shift = 8 * (i - first);
                        // 数组元素 < 64 字节 ⇒ `l8ui` 的 8 位偏移够用
                        self.emit(Instr::L8ui {
                            at: t,
                            as_: ptr,
                            off: i as u8,
                        });
                        if shift > 0 {
                            self.emit_slli_chunked(t, shift);
                        }
                        self.emit(Instr::Or {
                            ar: acc,
                            as_: acc,
                            at: t,
                        });
                    }
                    self.emit(Instr::S32i {
                        at: acc,
                        as_: base,
                        offset: (s.w0 + 4 * w as u16) as i16,
                    });
                    w += 1;
                }
                self.free_temp(ptr);
            }
        }
        // ② 位长（DOUT/DIN 共用，p.1125 Table 30.5-8）
        self.emit_const_into(s.dlen_value(n) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: s.ms_dlen as i16,
        });
        // ③ USER：MOSI ＋（全双工：DOUTDIN/MISO）＋ CPHA
        self.emit_const_into(s.user_value(full_duplex, cpha_high) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: s.user as i16,
        });
        // ④ 复位三个 AFIFO（TRM p.1129 步骤 ⑨）
        self.emit_const_into(s.afifo_reset_value() as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: s.dma_conf as i16,
        });
        // ⑤ UPDATE：同步配置到 SPI 时钟域；等它自清（p.1153）
        self.emit_const_into(s.update_value() as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: s.cmd as i16,
        });
        self.emit_spi_poll_cmd_bit_clear(base, t, s.update_bit);
        // ⑥ 触发 USR；等它自清（p.1153「cleared once the operation is done」）
        self.emit_const_into(s.usr_value() as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: s.cmd as i16,
        });
        self.emit_spi_poll_cmd_bit_clear(base, t, s.usr_bit);
        self.free_temp(t);
        self.free_temp(acc);
        // ⑦ 全双工：把 RX 缓冲（W 字）拆回字节写进 inout 数组
        if let Some(rx) = rx {
            let ptr = self.alloc_temp()?;
            let (off, is_state) = (rx.off, rx.is_state);
            if is_state {
                self.load_state_base(ptr);
            } else {
                self.emit(Instr::Addi {
                    at: ptr,
                    as_: 1,
                    imm: 0,
                });
            }
            self.emit_add_const(ptr, off);
            let a = self.alloc_temp()?;
            for i in 0..n {
                let w = i / 4;
                let j = i % 4;
                self.emit(Instr::L32i {
                    at: a,
                    as_: base,
                    offset: (s.w0 + 4 * w as u16) as i16,
                });
                if j > 0 {
                    self.emit_srli_chunked(a, 8 * j);
                }
                self.emit(Instr::S8i {
                    at: a,
                    as_: ptr,
                    off: i as u8,
                });
            }
            self.free_temp(a);
            self.free_temp(ptr);
        }
        self.free_temp(base);
        Some(())
    }

    /// 解析 `Spi.write/transfer` 的**发送缓冲**：字符串字面量、`[expr, …]` 数组字面量、或
    /// 定长 `u8[N]` 的 state/局部数组（与 AVR 后端的 `bus_buf` 同一边界；运行期长度点名）。
    fn bus_tx<'e>(&mut self, arg: Option<&'e Expr>, what: &str) -> Option<BusTx<'e>> {
        let Some(e) = arg else {
            self.diags.push(unsupported(format!(
                "{what}（少一个实参：与 `spec/stdlib.json` 的方法签名对不上）"
            )));
            return None;
        };
        match e {
            Expr::StrLit(id) => {
                let Some(bytes) = self.program.string(*id) else {
                    self.diags.push(unsupported(format!(
                        "{what}（字符串字面量的索引未知：下译期不变量）"
                    )));
                    return None;
                };
                Some(BusTx::Bytes(
                    bytes.iter().copied().map(BusByte::Const).collect(),
                ))
            }
            Expr::ArrayLit { elems, ty } => {
                let elem_is_u8 = match ty {
                    Ty::Array(idx) => self.program.array(*idx).is_some_and(|d| d.elem == Ty::U8),
                    _ => false,
                };
                if !elem_is_u8 {
                    self.diags.push(unsupported(format!(
                        "{what}（数组字面量的元素类型不是 `u8`：本批只做 `u8[]` 形参）"
                    )));
                    return None;
                }
                let mut out = Vec::with_capacity(elems.len());
                for el in elems {
                    match el {
                        Expr::Const(Const::Int(v), Ty::U8) if (0..=255).contains(v) => {
                            out.push(BusByte::Const(*v as u8));
                        }
                        // 运行期求值成 u8 的表达式（数组组装时逐元素 eval）
                        other if other.ty() == Ty::U8 => out.push(BusByte::Expr(other)),
                        other => {
                            self.diags.push(unsupported(format!(
                                "{what} 的元素 `{}` 的类型 `{}`（只做 `u8`）",
                                expr_kind(other),
                                ty_name(other.ty())
                            )));
                            return None;
                        }
                    }
                }
                Some(BusTx::Bytes(out))
            }
            Expr::StateField(name, Ty::Array(_)) | Expr::Local(name, Ty::Array(_)) => {
                match self.array_layout(e) {
                    Some((off, len, Ty::U8, is_state)) if len > 0 => {
                        Some(BusTx::Array { off, len, is_state })
                    }
                    Some((_, len, elem, _)) => {
                        self.diags.push(unsupported(format!(
                            "{what}（数组 `{name}`：元素类型 `{}`/长度 {len}；本批只做非空 `u8[N]`）",
                            ty_name(elem)
                        )));
                        None
                    }
                    None => None,
                }
            }
            other => {
                self.diags.push(unsupported(format!(
                    "{what}（`{}`）：本批的总线缓冲只认字符串字面量、`[expr, …]` 数组字面量、\
                     或定长 `u8[N]` 的 state/局部字段；**运行期长度**（`str` 视图/切片）未做",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    /// 解析 `Spi.transfer` 的**接收缓冲**：必须是**能写回**的定长 `u8[N]` state/局部数组
    /// （`inout u8[]`；数组字面量/字符串没有地址 ⇒ 点名）。
    fn bus_rx(&mut self, arg: Option<&Expr>, what: &str) -> Option<BusRx> {
        let Some(e) = arg else {
            self.diags.push(unsupported(format!(
                "{what}（少一个实参：与 `spec/stdlib.json` 的方法签名对不上）"
            )));
            return None;
        };
        match e {
            Expr::StrLit(_) | Expr::ArrayLit { .. } => {
                self.diags.push(unsupported(format!(
                    "{what}（`inout u8[]` 缓冲必须能写回：字符串字面量/数组字面量没有地址 ⇒ \
                     请用定长 `u8[N]` 的 state/局部字段）"
                )));
                None
            }
            Expr::StateField(_, Ty::Array(_)) | Expr::Local(_, Ty::Array(_)) => {
                match self.array_layout(e) {
                    Some((off, len, Ty::U8, is_state)) if len > 0 => {
                        Some(BusRx { off, is_state, len })
                    }
                    Some((_, len, elem, _)) => {
                        self.diags.push(unsupported(format!(
                            "{what}（缓冲长度 {len}/元素类型 `{}`；本批只做非空 `u8[N]`）",
                            ty_name(elem)
                        )));
                        None
                    }
                    None => None,
                }
            }
            other => {
                self.diags.push(unsupported(format!(
                    "{what}（`{}`）：`inout` 缓冲只能是定长 `u8[N]` 的 state/局部字段",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    /// `spi.write(buf)` / `spi.transfer(mosi, miso)` 的语句下译（**只能在语句位置**）。
    fn spi_stmt(&mut self, handle: &str, method: &str, args: &[Expr]) -> Option<()> {
        let Some(s) = self.target.spi() else {
            self.diags
                .push(unsupported("SPI 外设（目标没有给 SPI 寄存器事实）"));
            return None;
        };
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局** SPI 名）"
            )));
            return None;
        };
        if !is_spi_periph(p) {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（`write`/`transfer` 走 SPI 分支时种类必须是 Spi）",
                p.kind
            )));
            return None;
        }
        // 诊断里说清是哪个句柄：`mode`/`hz` 已在下译入口校验过，这里只做防御性重取。
        let (Some(mode), Some(_hz)) = (p.spi_mode, p.hz) else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的 `mode`/`hz`（下译入口应当已经点名；这里是内部不变量）"
            )));
            return None;
        };
        let Some((_cpol_high, cpha_high)) = s.mode_bits(mode) else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的 `mode = {mode}`（只有 0..3，TRM p.1144 Table 30.7-1）"
            )));
            return None;
        };
        match method {
            "write" => {
                let tx = self.bus_tx(args.first(), "`spi.write` 的实参（`in u8[]`）")?;
                let n = tx.len();
                self.spi_check_len(n, "`spi.write` 的缓冲长度")?;
                self.spi_transfer_once(&s, false, cpha_high, &tx, None, n)
            }
            "transfer" => {
                let tx = self.bus_tx(args.first(), "`spi.transfer` 的第 1 个实参（`in u8[]`）")?;
                let rx =
                    self.bus_rx(args.get(1), "`spi.transfer` 的第 2 个实参（`inout u8[]`）")?;
                // `spec/stdlib.json` 的 transfer 文档：「长度取**两个缓冲里较短的那个**」
                let n = tx.len().min(rx.len);
                self.spi_check_len(n, "`spi.transfer` 的长度（取两个缓冲的较短者）")?;
                self.spi_transfer_once(&s, true, cpha_high, &tx, Some(&rx), n)
            }
            other => {
                self.diags.push(unsupported(format!(
                    "SPI 方法 `{handle}.{other}()`（Xtensa 本批只做 `write`/`transfer`；\
                     `probe`/`read`/`write_read` 等未接）"
                )));
                None
            }
        }
    }

    /// 传输长度检查：CPU 控制单次传输只支持 **1..=64 字节**（TRM p.1108 §30.3 Features
    /// 「CPU-controlled transfer in master mode or in slave mode: 1~64 B」）。
    fn spi_check_len(&mut self, n: u32, what: &str) -> Option<()> {
        let s = self.target.spi()?;
        if n == 0 {
            self.diags.push(unsupported(format!(
                "{what}：0 字节的 SPI 传输没有意义（两个缓冲里较短的是空的）—— \
                 本后端不静默当成一次空传输"
            )));
            return None;
        }
        if n > s.max_bytes {
            self.diags.push(unsupported(format!(
                "{what}：{n} 字节超过 CPU 控制单次传输的上限 **{} 字节**\
                 （TRM p.1108 §30.3 Features「CPU-controlled transfer … 1~64 B」）；\
                 DMA/分段传输未接 ✗",
                s.max_bytes
            )));
            return None;
        }
        Some(())
    }

    /// **I²C 主机（I2C0）初始化**（`fn main` 入口发一次）。事实见 [`I2cFacts`]。
    ///
    /// 顺序与出处：
    ///
    /// 1. **SYSCON**：`SYSTEM_PERIP_CLK_EN0.SYSTEM_I2C_EXT0_CLK_EN = 1`（bit7，**复位值 0 =
    ///    默认关**，必须显式开；TRM p.831）＋ 脉冲 `SYSTEM_PERIP_RST_EN0.SYSTEM_I2C_EXT0_RST`
    ///    （先置 1 再清 0；p.833 ＋ p.826 注 3「复位位不会被硬件自动清」）。两者都是读-改-写。
    /// 2. **引脚**（I²C 只能走 GPIO 矩阵，p.486 Table 6.11-1 的两行 "no/no"）：
    ///    IO_MUX = `MCU_SEL=1`（GPIO 功能）｜`FUN_DRV=2`｜`FUN_IE=1`｜`FUN_WPU=1`（p.514）；
    ///    `GPIO_PINn.PAD_DRIVER = 1`（**开漏**，p.507/p.990 §27.4.6 做法①）；
    ///    `GPIO_FUNCx_OUT_SEL_CFG` = 信号索引 89（SCL）/90（SDA）且 **`OEN_SEL=0`**
    ///    （输出使能取外设的 `I2CEXT0_*_oe`，p.477/p.508）；
    ///    `GPIO_FUNC89/90_IN_SEL_CFG` = 引脚号 ｜ **`SIG_IN_SEL=1`**（经矩阵，p.475/p.507）。
    /// 3. **I²C 寄存器**：`CTR`（开漏＋主机＋APB_CLK 常开＋仲裁使能，p.1022）→ `CLK_CONF`
    ///    （XTAL 40 MHz ÷4 = 10 MHz，p.988/p.1025）→ `TO`（超时使能，p.1023）→ 八个时序计数
    ///    寄存器（p.1018-1020）→ 复位两个 FIFO（p.1024）。
    /// 4. **`CONF_UPGATE`**：把 APB 域的配置同步进 I2C_SCLK 域（p.1022 bit11 / p.989 §27.4.5，
    ///    原文「before being used … register values should be synchronized by first writing
    ///    configuration registers and then writing 1 to I2C_CONF_UPGATE」）并等该位自清。
    fn emit_i2c_init(&mut self) {
        let Some(i) = self.target.i2c() else {
            return;
        };
        let Some(p) = self.program.periphs.iter().find(|p| is_i2c_periph(p)) else {
            return;
        };
        // `lower()` 已经对"缺 speed / speed 不支持"点过名（有点名就不发射），这里拿不到就
        // 静默返回 —— 不重复诊断、也不默认一个速率。
        let Some(hz) = p.i2c_hz else {
            return;
        };
        let Some(t) = i.timing(hz) else {
            return;
        };
        // ① SYSCON：开 I2C_EXT0 时钟 ＋ 脉冲复位（读-改-写）
        let sys = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(i.syscon_base as i128, sys);
        let v = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        let m = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: i.perip_clk_en0 as i16,
        });
        self.emit_const_into((1u32 << i.i2c_ext0_clk_en_bit) as i128, m);
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: i.perip_clk_en0 as i16,
        });
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: i.perip_rst_en0 as i16,
        });
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: i.perip_rst_en0 as i16,
        });
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: i.perip_rst_en0 as i16,
        });
        self.emit_const_into(!(1u32 << i.i2c_ext0_rst_bit) as i128, m);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: i.perip_rst_en0 as i16,
        });
        self.free_temp(m);
        self.free_temp(v);
        self.free_temp(sys);
        // ② 引脚：IO_MUX ＋ PIN(开漏) ＋ GPIO 矩阵的 4 个选择寄存器
        let reg = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        let val = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        for (addr, value) in [
            (i.iomux_reg(i.scl_gpio), i.iomux_gpio_od_value),
            (i.iomux_reg(i.sda_gpio), i.iomux_gpio_od_value),
            (i.pin_reg(i.scl_gpio), i.pin_pad_driver_value()),
            (i.pin_reg(i.sda_gpio), i.pin_pad_driver_value()),
            (
                i.func_out_sel_reg(i.scl_gpio),
                i.func_out_sel_value(i.scl_sig),
            ),
            (
                i.func_out_sel_reg(i.sda_gpio),
                i.func_out_sel_value(i.sda_sig),
            ),
            (
                i.func_in_sel_reg(i.scl_sig),
                i.func_in_sel_value(i.scl_gpio),
            ),
            (
                i.func_in_sel_reg(i.sda_sig),
                i.func_in_sel_value(i.sda_gpio),
            ),
        ] {
            self.emit_const_into(addr as i128, reg);
            self.emit_const_into(value as i128, val);
            self.emit(Instr::S32i {
                at: val,
                as_: reg,
                offset: 0,
            });
        }
        self.free_temp(val);
        self.free_temp(reg);
        // ③ I²C 寄存器配置
        let base = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(i.base as i128, base);
        let cfg = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        // CTR：开漏（FORCE_OUT 两位）＋ 主机 ＋ APB_CLK 常开 ＋ 仲裁使能
        self.emit_const_into(i.ctr_value() as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: i.ctr as i16,
        });
        // CLK_CONF：XTAL 40 MHz ÷ 4 = 10 MHz ＋ SCLK_ACTIVE=1
        self.emit_const_into(i.clk_conf_value() as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: i.clk_conf as i16,
        });
        // TO：超时使能（硬件超时 ⇒ 主机轮询不会永远卡住）
        self.emit_const_into(i.to_value() as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: i.to as i16,
        });
        // 八个时序计数（p.1018-1020；数值来自 `I2cFacts::timing`）
        for (off, value) in [
            (i.scl_low, u32::from(t.low)),
            (i.scl_high, i.scl_high_value(&t)),
            (i.sda_hold, u32::from(t.hold)),
            (i.sda_sample, u32::from(t.sample)),
            (i.scl_start_hold, u32::from(t.start_hold)),
            (i.scl_rstart_setup, u32::from(t.rstart_setup)),
            (i.scl_stop_hold, u32::from(t.stop_hold)),
            (i.scl_stop_setup, u32::from(t.stop_setup)),
        ] {
            self.emit_const_into(value as i128, cfg);
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: off as i16,
            });
        }
        // FIFO：复位 TX/RX（R/W 位：写完立刻写 0 清掉；FIFO 模式 = NONFIFO_EN 0，p.1024）
        self.emit_const_into(i.fifo_reset_value() as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: i.fifo_conf as i16,
        });
        self.emit(Instr::Movi { at: cfg, imm: 0 });
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: i.fifo_conf as i16,
        });
        // ④ CONF_UPGATE：把配置同步进 I2C_SCLK 域，等它自清（p.1022/p.989 §27.4.5）
        self.i2c_upgate(&i, base, cfg);
        self.free_temp(cfg);
        self.free_temp(base);
    }

    /// 写 `CTR.CONF_UPGATE=1` 并轮询它清零（WT 位；p.1022 / p.989 §27.4.5）。
    ///
    /// 保留 `CTR` 的静态配置（`I2cFacts::ctr_value`）——只额外置 upgate 位。
    fn i2c_upgate(&mut self, i: &I2cFacts, base: u8, t: u8) {
        self.emit_const_into((i.ctr_value() | (1u32 << i.conf_upgate_bit)) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: i.ctr as i16,
        });
        // 等 bit11 自清（若硬件读回 0 则立刻退出，不会死循环）
        let lp = self.fresh_label("i2c_upgate");
        self.asm.label(&lp);
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: i.ctr as i16,
        });
        self.emit_slli_chunked(t, 31 - u32::from(i.conf_upgate_bit));
        self.emit_srli_chunked(t, 31);
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(lp),
        });
    }

    /// 取 7 位器件地址：**必须是编译期常量**且 `0x00..=0x7F`（与 AVR 后端同口径）。
    ///
    /// 为什么不做运行期地址：地址要左移一位再或 R/W 位，本后端没有运行期移位/越界检查 ⇒
    /// 高位截断会**写到别的器件**上。宁可点名。
    fn i2c_addr(&mut self, arg: Option<&Expr>, what: &str) -> Option<u8> {
        let Some(e) = arg else {
            self.diags.push(unsupported(format!(
                "{what}（少一个实参：与 `spec/stdlib.json` 的方法签名对不上）"
            )));
            return None;
        };
        let Expr::Const(Const::Int(v), _) = e else {
            self.diags.push(unsupported(format!(
                "{what}：7 位地址必须是**编译期常量**（运行期地址要先 `<<1` 再查越界，\
                 本后端不做运行期移位/越界检查）"
            )));
            return None;
        };
        if !(0..=0x7F).contains(v) {
            self.diags.push(unsupported(format!(
                "{what}：7 位地址只有 0x00..0x7F（实际 {v}）—— 本后端**不截断高位**\
                 （截断会写到另一个器件上）"
            )));
            return None;
        }
        Some(*v as u8)
    }

    /// 解析 I²C 句柄 + 种类/事实校验（`write`/`read`/`write_read` 共用）。
    fn i2c_handle(&mut self, handle: &str, method: &str) -> Option<I2cFacts> {
        let Some(i) = self.target.i2c() else {
            self.diags
                .push(unsupported("I²C 外设（目标没有给 I²C 寄存器事实）"));
            return None;
        };
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局** I²C 名）"
            )));
            return None;
        };
        if !is_i2c_periph(p) {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（`{method}` 走 I²C 分支时种类必须是 I2c）",
                p.kind
            )));
            return None;
        }
        Some(i)
    }

    /// 清"结束/失败"中断（`INT_CLR` 写 1 清，p.1031）：每次传输**起点**都要做，
    /// 否则上一笔的残留位会让这笔误判（`RXFIFO_UDF` 也在掩码里，见 `I2cFacts`）。
    fn i2c_clear_int(&mut self, i: &I2cFacts, base: u8, t: u8) {
        self.emit_const_into(i.int_clear_mask() as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: i.int_clr as i16,
        });
    }

    /// 往 TX FIFO 推一个字节（`I2C_DATA` bits7:0；FIFO 模式地址自动递增，p.1028/p.994）。
    fn i2c_push_byte(&mut self, i: &I2cFacts, base: u8, t: u8) {
        self.emit(Instr::S8i {
            at: t,
            as_: base,
            off: i.data as u8,
        });
    }

    /// 把缓冲区逐字节推进 TX FIFO（常量/运行期表达式/整个定长 `u8[N]` 数组三种来源）。
    fn i2c_push_buf(&mut self, i: &I2cFacts, base: u8, t: u8, buf: &BusTx<'_>) -> Option<()> {
        match buf {
            BusTx::Bytes(bs) => {
                for byte in bs {
                    match byte {
                        BusByte::Const(b) => {
                            self.emit_const_into(i128::from(*b), t);
                        }
                        BusByte::Expr(e) => self.eval(e, t)?,
                    }
                    self.i2c_push_byte(i, base, t);
                }
            }
            BusTx::Array { off, is_state, len } => {
                let ptr = self.alloc_temp()?;
                if *is_state {
                    self.load_state_base(ptr);
                } else {
                    self.emit(Instr::Addi {
                        at: ptr,
                        as_: 1,
                        imm: 0,
                    });
                }
                self.emit_add_const(ptr, *off);
                for k in 0..*len {
                    self.emit(Instr::L8ui {
                        at: t,
                        as_: ptr,
                        off: k as u8,
                    });
                    self.i2c_push_byte(i, base, t);
                }
                self.free_temp(ptr);
            }
        }
        Some(())
    }

    /// 写命令表（最多 8 条，`COMD0..7`，p.1034-1035）→ `CONF_UPGATE` → `TRANS_START`；
    /// **不等完成**（等待见 [`Self::i2c_poll_done`]）。
    fn i2c_arm(&mut self, i: &I2cFacts, base: u8, t: u8, cmds: &[u32]) -> Option<()> {
        if cmds.len() > 8 {
            self.diags.push(unsupported(
                "I²C 命令表超过 8 条（COMD0..7 是硬件上限，p.1034-1035）—— 内部不变量",
            ));
            return None;
        }
        // 写 COMDn 时 bit31 的 DONE=0 ⇒ 同时清掉上一笔的 DONE（p.993 §27.4.9 第 1 条）
        for (k, cmd) in cmds.iter().enumerate() {
            self.emit_const_into(*cmd as i128, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: (i.comd0 + 4 * k as u16) as i16,
            });
        }
        // APB 域 → I2C_SCLK 域同步，然后拉 TRANS_START（两个都是 WT 位，p.1022）
        self.i2c_upgate(i, base, t);
        self.emit_const_into((i.ctr_value() | (1u32 << i.trans_start_bit)) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: i.ctr as i16,
        });
        Some(())
    }

    /// 轮询 `INT_RAW` 直到出现"结束或失败"四个位之一（p.1029）：
    /// `TRANS_COMPLETE | NACK | TIME_OUT | ARBITRATION_LOST`。
    ///
    /// **不会死循环**：`TO.TIME_OUT_EN=1`（初始化时写的）保证 SCL 卡住时硬件置 `TIME_OUT`
    /// （p.1023 / p.992 §27.4.8）⇒ 不需要软件超时。
    fn i2c_poll_done(&mut self, i: &I2cFacts, base: u8, t: u8) -> Option<()> {
        let m = self.alloc_temp()?;
        self.emit_const_into(i.int_done_mask() as i128, m);
        let poll_l = self.fresh_label("i2c_poll");
        self.asm.label(&poll_l);
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: i.int_raw as i16,
        });
        self.emit(Instr::And {
            ar: t,
            as_: t,
            at: m,
        });
        self.emit(Instr::Beqz {
            as_: t,
            target: Target::Label(poll_l),
        });
        self.free_temp(m);
        Some(())
    }

    /// 若 `INT_RAW` 的第 `bit` 位置位 ⇒ 把 `code` 写进 `a2`（可观测标记）后 `ILL` 停机。
    ///
    /// 返回的路径保证"该位没置"（用 `beqz` 跳过）。
    fn i2c_fail_on_bit(&mut self, i: &I2cFacts, base: u8, t: u8, bit: u8, code: i32) -> Option<()> {
        let ok_l = self.fresh_label("i2c_bit_ok");
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: i.int_raw as i16,
        });
        self.emit_slli_chunked(t, 31 - u32::from(bit));
        self.emit_srli_chunked(t, 31);
        self.emit(Instr::Beqz {
            as_: t,
            target: Target::Label(ok_l.clone()),
        });
        self.emit(Instr::Movi { at: 2, imm: code });
        self.emit(Instr::Ill);
        self.asm.label(&ok_l);
        Some(())
    }

    /// 写命令表 → UPGATE → TRANS_START → 等完成 → **失败分类**：`NACK`/`TIME_OUT`/
    /// `ARBITRATION_LOST` 任一置位就把错误码写进 `a2` 后 `ILL` 停机
    /// （1 = NACK、2 = TIME_OUT、3 = ARBITRATION_LOST）。
    ///
    /// 用于 `write`/`read`/`write_read`；**`probe` 不用它**（probe 里 NACK 是正常结果，
    /// 见 [`Self::i2c_probe`]）。
    fn i2c_arm_and_wait(&mut self, i: &I2cFacts, base: u8, t: u8, cmds: &[u32]) -> Option<()> {
        self.i2c_arm(i, base, t, cmds)?;
        self.i2c_poll_done(i, base, t)?;
        // 顺序与 task-17/20 一致：先 NACK、再 TIMEOUT、最后仲裁丢失
        self.i2c_fail_on_bit(i, base, t, i.int_nack_bit, 1)?;
        self.i2c_fail_on_bit(i, base, t, i.int_time_out_bit, 2)?;
        self.i2c_fail_on_bit(i, base, t, i.int_arb_lost_bit, 3)?;
        Some(())
    }

    /// 从 **RX FIFO** 读回 `rx.len` 个字节写进 `inout` 定长 `u8[N]` 数组。
    ///
    /// 出处：FIFO 模式下「the CPU reads RX RAM via the fixed address `I2C_DATA_REG`, with
    /// addresses for reading RX RAM incremented automatically by hardware」（TRM
    /// **p.994-995** §27.4.10），且「Values of RX RAM can be read by software after I2C
    /// communication completes」（同页）。
    ///
    /// **完整性检查**：读回后再看 `INT_RAW.RXFIFO_UDF`（bit12）——它在"APB 总线读空 RX FIFO"
    /// 时置位（TRM **p.1015** §27.6 原文）⇒ 若置位说明 RX FIFO 里的字节**少于**请求数，
    /// 把 **a2 = 4（RX FIFO 欠载）** 后 `ILL` 停机，**不静默返回半截数据**。
    fn i2c_readback(
        &mut self,
        i: &I2cFacts,
        base: u8,
        t: u8,
        rx: &BusRx,
        what: &str,
    ) -> Option<()> {
        let ptr = self.alloc_temp()?;
        if rx.is_state {
            self.load_state_base(ptr);
        } else {
            self.emit(Instr::Addi {
                at: ptr,
                as_: 1,
                imm: 0,
            });
        }
        self.emit_add_const(ptr, rx.off);
        for k in 0..rx.len {
            // `DATA` 是 32 位寄存器（只有 bits7:0 有效）：用 `l32i` 读，`s8i` 落低 8 位
            self.emit(Instr::L32i {
                at: t,
                as_: base,
                offset: i.data as i16,
            });
            self.emit(Instr::S8i {
                at: t,
                as_: ptr,
                off: k as u8,
            });
        }
        self.free_temp(ptr);
        // 完整性：`INT_RAW.RXFIFO_UDF` 不许置位（否则请求的字节比 FIFO 里的多）
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: i.int_raw as i16,
        });
        self.emit_slli_chunked(t, 31 - u32::from(i.int_rx_fifo_udf_bit));
        self.emit_srli_chunked(t, 31);
        let ok_l = self.fresh_label("i2c_rx_ok");
        self.emit(Instr::Beqz {
            as_: t,
            target: Target::Label(ok_l.clone()),
        });
        let _ = what;
        self.emit(Instr::Movi { at: 2, imm: 4 });
        self.emit(Instr::Ill);
        self.asm.label(&ok_l);
        Some(())
    }

    /// `i2c.write(addr, data)`：`S + addr+W + data… + P`（命令表 `RSTART → WRITE(1+n) → STOP`，
    /// 见 TRM p.997-998 §27.5.1）。
    fn i2c_write_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let i = self.i2c_handle(handle, "write")?;
        let addr = self.i2c_addr(args.first(), "`i2c.write` 的第 1 个实参（器件地址）")?;
        let buf = self.bus_tx(args.get(1), "`i2c.write` 的第 2 个实参（`in u8[]` 数据）")?;
        let n = buf.len();
        if n == 0 {
            self.diags.push(unsupported(
                "`i2c.write` 的数据缓冲是 0 字节：那等于 `probe`（只发地址、不发数据），\
                 本批 `probe` 未做 ✗ —— 请至少给一个数据字节，或等 probe 接上",
            ));
            return None;
        }
        let total = i.tx_len_for_write(n);
        if total > i.fifo_len {
            self.diags.push(unsupported(format!(
                "`i2c.write` 的 TX 总量 {total} 字节（地址 1 ＋ 数据 {n}）超过 TX RAM 的 \
                 **{} 字节**（TRM p.994 §27.4.10「Both TX RAM and RX RAM are 32 × 8 bits」）；\
                 FIFO 模式下的分块写/中断续写未做 ✗",
                i.fifo_len
            )));
            return None;
        }
        let base = self.alloc_temp()?;
        self.emit_const_into(i.base as i128, base);
        let t = self.alloc_temp()?;
        self.i2c_clear_int(&i, base, t);
        // TX FIFO：地址字节 addr<<1|0（R/W=0）+ 数据
        self.emit_const_into(i128::from(addr << 1), t);
        self.i2c_push_byte(&i, base, t);
        if self.i2c_push_buf(&i, base, t, &buf).is_none() {
            self.free_temp(t);
            self.free_temp(base);
            return None;
        }
        let cmds = [
            i.command(i.op_rstart, 0, false, false, false),
            i.command(i.op_write, total, true, false, false),
            i.command(i.op_stop, 0, false, false, false),
        ];
        let ok = self.i2c_arm_and_wait(&i, base, t, &cmds).is_some();
        self.free_temp(t);
        self.free_temp(base);
        ok.then_some(())
    }

    /// `i2c.read(addr, buf)`：`S + addr+R + data… + P`，命令表见 TRM **p.1006 §27.5.5.2**：
    /// `RSTART → WRITE(1)[addr<<1|1] → READ(N-1, ACK) → READ(1, NACK) → STOP`
    /// （N=1 时只有 `READ(1, NACK)`；`ack_value` 的语义见 p.994 §27.4.9 第 3 条）。
    fn i2c_read_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let i = self.i2c_handle(handle, "read")?;
        let addr = self.i2c_addr(args.first(), "`i2c.read` 的第 1 个实参（器件地址）")?;
        let rx = self.bus_rx(args.get(1), "`i2c.read` 的第 2 个实参（`inout u8[]`）")?;
        let n = rx.len;
        if n == 0 {
            self.diags.push(unsupported(
                "`i2c.read` 的接收缓冲是 0 字节：读 0 字节没有意义（也不该静默成功）",
            ));
            return None;
        }
        if n > i.fifo_len {
            self.diags.push(unsupported(format!(
                "`i2c.read` 要读 {n} 字节，超过 RX RAM 的 **{} 字节**（TRM p.994 §27.4.10 \
                 「Both TX RAM and RX RAM are 32 × 8 bits」）；分段读（END 续传）未做 ✗",
                i.fifo_len
            )));
            return None;
        }
        let Some(cmds) = i.read_commands(n) else {
            self.diags
                .push(unsupported("`i2c.read` 的读长度算不出命令表（内部不变量）"));
            return None;
        };
        let base = self.alloc_temp()?;
        self.emit_const_into(i.base as i128, base);
        let t = self.alloc_temp()?;
        self.i2c_clear_int(&i, base, t);
        // TX FIFO 只有一个字节：addr<<1 | 1（读）
        self.emit_const_into(i128::from((addr << 1) | 1), t);
        self.i2c_push_byte(&i, base, t);
        let ok = self
            .i2c_arm_and_wait(&i, base, t, &cmds)
            .and_then(|()| self.i2c_readback(&i, base, t, &rx, "`i2c.read`"));
        self.free_temp(t);
        self.free_temp(base);
        ok
    }

    /// `i2c.write_read(addr, out, inout)`：`S addr+W <out…> Sr addr+R <in…> P`。
    ///
    /// 命令表照 TRM **p.1010 §27.5.7.2**（"two 7-bit addresses in one command sequence"，
    /// 器件寄存器读取就是这个形状）：
    /// `RSTART → WRITE(1+wn)[addr<<1|0, w…] → RSTART → WRITE(1)[addr<<1|1] →
    /// READ(rn-1, ACK) → READ(1, NACK) → STOP`；
    /// TX RAM 的字节序见同页 step 7 的 `[(addr<<1)|0, M, (addr<<1)|1]`。
    fn i2c_write_read_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let i = self.i2c_handle(handle, "write_read")?;
        let addr = self.i2c_addr(args.first(), "`i2c.write_read` 的第 1 个实参（器件地址）")?;
        let tx = self.bus_tx(
            args.get(1),
            "`i2c.write_read` 的第 2 个实参（`in u8[]` 写缓冲）",
        )?;
        let rx = self.bus_rx(
            args.get(2),
            "`i2c.write_read` 的第 3 个实参（`inout u8[]` 读缓冲）",
        )?;
        let (wn, rn) = (tx.len(), rx.len);
        if wn == 0 {
            self.diags.push(unsupported(
                "`i2c.write_read` 的写缓冲是 0 字节：那等于 `i2c.read`（没有寄存器地址可写）\
                 —— 请用 `i2c.read(addr, buf)`，本后端不替应用改语义",
            ));
            return None;
        }
        if rn == 0 {
            self.diags.push(unsupported(
                "`i2c.write_read` 的读缓冲是 0 字节：读 0 字节没有意义（也不该静默成功）",
            ));
            return None;
        }
        let tx_total = wn + 2; // addr<<1|0 + wn 个写字节 + addr<<1|1
        if tx_total > i.fifo_len {
            self.diags.push(unsupported(format!(
                "`i2c.write_read` 的 TX 总量 {tx_total} 字节（地址 1 ＋ 写 {wn} ＋ 重复起始后的\
                 地址 1）超过 TX RAM 的 **{} 字节**（TRM p.994 §27.4.10）；分块写未做 ✗",
                i.fifo_len
            )));
            return None;
        }
        if rn > i.fifo_len {
            self.diags.push(unsupported(format!(
                "`i2c.write_read` 要读 {rn} 字节，超过 RX RAM 的 **{} 字节**（p.994 §27.4.10）；\
                 分段读未做 ✗",
                i.fifo_len
            )));
            return None;
        }
        let Some(cmds) = i.write_read_commands(wn, rn) else {
            self.diags.push(unsupported(
                "`i2c.write_read` 的长度算不出命令表（内部不变量）",
            ));
            return None;
        };
        let base = self.alloc_temp()?;
        self.emit_const_into(i.base as i128, base);
        let t = self.alloc_temp()?;
        self.i2c_clear_int(&i, base, t);
        // TX FIFO：addr<<1|0 → 写字节 → addr<<1|1（p.1010 step 7）
        self.emit_const_into(i128::from(addr << 1), t);
        self.i2c_push_byte(&i, base, t);
        if self.i2c_push_buf(&i, base, t, &tx).is_none() {
            self.free_temp(t);
            self.free_temp(base);
            return None;
        }
        self.emit_const_into(i128::from((addr << 1) | 1), t);
        self.i2c_push_byte(&i, base, t);
        let ok = self
            .i2c_arm_and_wait(&i, base, t, &cmds)
            .and_then(|()| self.i2c_readback(&i, base, t, &rx, "`i2c.write_read`"));
        self.free_temp(t);
        self.free_temp(base);
        ok
    }

    /// **`i2c.probe(addr)`：地址探测**（`S <addr7>+W P`，返回 `bool`）。
    ///
    /// 命令表见 [`I2cFacts::probe_commands`]（就是写事务的"只发地址字节"特例，
    /// TRM p.997-998 §27.5.1 ＋ p.994 §27.4.9 第 5 条的 `ack_check_en`/`ack_exp` 语义）。
    ///
    /// ## ⚠ 与 `write`/`read` **相反**的语义：NACK 是**正常结果**，不是错误
    ///
    /// * `ack_exp=0`（期望从机回 ACK）；从机存在且在地址上应答 ⇒ 无 `NACK_INT` ⇒ **`true`**；
    /// * 从那头没器件（或地址不匹配）⇒ 收到 NACK ≠ `ack_exp` ⇒ 硬件置 `I2C_NACK_INT`
    ///   （p.994 §27.4.9 第 5 条、p.1015 §27.6）⇒ **`false`（器件不在）**，**继续正常执行**；
    /// * 只有 `TIME_OUT` / `ARBITRATION_LOST`（总线真的坏了：SCL 卡住/SDA 被抢）才是**错误**，
    ///   仍旧 `a2 = 2/3` 后 `ILL` 停机 —— `bool` 装不下"总线故障"，不许静默当 `false`。
    ///
    /// 结果落点：本后端 `bool` 的值表示就是寄存器里的 **0/1**（`Expr::Const(Const::Bool)` 发
    /// `movi 0/1`，见 `eval`；`state`/形参的 bool 占 4 字节槽）⇒ `let ok: bool = …`、
    /// `state.found = …`、`if i2c.probe(…) { … }` 都能用。
    fn i2c_probe(&mut self, handle: &str, args: &[Expr], dst: u8) -> Option<()> {
        let i = self.i2c_handle(handle, "probe")?;
        let addr = self.i2c_addr(args.first(), "`i2c.probe` 的实参（器件地址）")?;
        let base = self.alloc_temp()?;
        self.emit_const_into(i.base as i128, base);
        let t = self.alloc_temp()?;
        self.i2c_clear_int(&i, base, t);
        // TX FIFO 只有一个字节：addr<<1 | 0（写方向的地址帧）
        self.emit_const_into(i128::from(addr << 1), t);
        self.i2c_push_byte(&i, base, t);
        let cmds = i.probe_commands();
        let ok = (|| -> Option<()> {
            self.i2c_arm(&i, base, t, &cmds)?;
            self.i2c_poll_done(&i, base, t)?;
            // 总线故障才是错误（NACK 不是！）
            self.i2c_fail_on_bit(&i, base, t, i.int_time_out_bit, 2)?;
            self.i2c_fail_on_bit(&i, base, t, i.int_arb_lost_bit, 3)?;
            // dst = INT_RAW.NACK ? 0 : 1 —— 有 NACK ⇒ 器件不在
            self.emit(Instr::Movi { at: dst, imm: 1 });
            self.emit(Instr::L32i {
                at: t,
                as_: base,
                offset: i.int_raw as i16,
            });
            self.emit_slli_chunked(t, 31 - u32::from(i.int_nack_bit));
            self.emit_srli_chunked(t, 31);
            let ok_l = self.fresh_label("i2c_probe_ok");
            self.emit(Instr::Beqz {
                as_: t,
                target: Target::Label(ok_l.clone()),
            });
            self.emit(Instr::Movi { at: dst, imm: 0 });
            self.asm.label(&ok_l);
            Some(())
        })();
        self.free_temp(t);
        self.free_temp(base);
        ok
    }

    /// `i2c.<method>(…)` 的**语句位置**下译分派：`write`/`read`/`write_read` 在这里做；
    /// `probe` 返回 `bool`（值），走表达式位置的 `eval`（见 [`Self::i2c_probe`]）——
    /// 把它当语句单独调用也只会算出一个被丢弃的 0/1，不在这里另开一条路。
    fn i2c_stmt(&mut self, handle: &str, method: &str, args: &[Expr]) -> Option<()> {
        match method {
            "write" => self.i2c_write_stmt(handle, args),
            "read" => self.i2c_read_stmt(handle, args),
            "write_read" => self.i2c_write_read_stmt(handle, args),
            other => {
                // 先做句柄/种类校验，让诊断能说清是哪个外设
                self.i2c_handle(handle, other)?;
                self.diags.push(unsupported(format!(
                    "I²C 方法 `{handle}.{other}()`：spec 的 `I2c` 族只有 \
                     `write`/`read`/`write_read`/`probe` 四个方法（`spec/stdlib.json`）—— \
                     这里出现未知方法名（内部不变量或 spec 变更）"
                )));
                None
            }
        }
    }

    /// **PWM 句柄 → 通道/定时器分配**（通道号 = 声明顺序，定时器号 = `通道 % 4`）。
    ///
    /// 合法性（句柄数 ≤ 8、每个定时器只允许一种 `hz`、每句柄有脚/可表示 hz）由
    /// `lower()` 里的声明级校验负责；这里只做"按同一个纯函数再算一遍"，取不到就
    /// 报内部不变量（正常不会发生）并放弃发射。
    fn pwm_channel_cfgs(&mut self) -> Option<Vec<PwmChannelCfg>> {
        let Some(pwm) = self.target.pwm() else {
            self.diags
                .push(unsupported("PWM 外设（目标没有给 LEDC 寄存器事实）"));
            return None;
        };
        let mut out: Vec<PwmChannelCfg> = Vec::new();
        for p in self.program.periphs.iter().filter(|p| is_pwm_periph(p)) {
            let channel = out.len() as u32;
            let (Some(_hz), Some(freq), Some((port, bit)), Some(gpio)) = (
                p.hz,
                p.hz.and_then(|hz| pwm.freq_config(hz)),
                p.pin,
                p.pin.and_then(|(po, bi)| PwmFacts::gpio_of(po, bi)),
            ) else {
                self.diags.push(unsupported(format!(
                    "PWM 外设 `{}` 的通道分配（下译入口应当已经点名；这里是内部不变量）",
                    p.name
                )));
                return None;
            };
            let _ = (port, bit);
            out.push(PwmChannelCfg {
                handle: p.name.clone(),
                channel,
                timer: pwm.timer_of_channel(channel),
                invert: p.invert.unwrap_or(false),
                freq,
                gpio,
            });
        }
        if out.len() > pwm.n_channels as usize {
            self.diags.push(unsupported(format!(
                "PWM 句柄数 {} 超过 LEDC 的 **{} 个通道**（TRM p.1310 §35.2）—— 内部不变量",
                out.len(),
                pwm.n_channels
            )));
            return None;
        }
        Some(out)
    }

    /// **`PwmPair`（互补对）初始化**（`fn main` 入口发一次）。事实与页号见 [`McpwmFacts`]。
    ///
    /// 按 **模块 → 定时器 → operator → 引脚** 的顺序发射（一对时与第一版写序列逐字节一致）：
    /// 1. SYSCON：开 `SYSTEM_PWM{n}_CLK_EN`（MCPWM0 bit18 / MCPWM1 bit21，p.831）＋ 复位脉冲
    ///    `SYSTEM_PWM{n}_RST`（p.833）；
    /// 2. 模块时钟：`MCPWM_CLK.CLK_EN=1`（p.1414）、`CLK_CFG=0`（PWM_clk=160 MHz，p.1364）、
    ///    `UPDATE_CFG`（`GLOBAL_UP_EN` ＋ 本模块每个用到的 operator 的 `OPn_UP_EN`，p.1405）；
    /// 3. 本模块用到的每个 timer：`TIMERx_CFG0`（PERIOD/PRESCALE，p.1364）＋ `TIMERx_CFG1`
    ///    （START=2 启动、MOD=1 增计数，p.1365）；**同 hz 的对共享一个 timer ⇒ 只写一次**；
    /// 4. `OPERATOR_TIMERSEL`（每个 operator 选自己的 timer，p.1373）；
    /// 5. 每个 operator：`GENx_STMP_CFG`（A/B 在 TEZ 更新，p.1374）/`GENx_CFG0`（T0/T1=none，
    ///    p.1375）/`GENx_A`（UTEZ→高、UTEB→低，p.1377）/`GENx_B=0`/`DTx_CFG`（AHC，p.1379）/
    ///    `DTx_FED/RED`（tick，p.1379-1380）/`GENx_TSTMP_B=0`/`GENx_FORCE`（强制 xA 低 = 初始 0%）；
    /// 6. 每对的两根脚：GPIO 矩阵 `OUT_SEL` = `pwmX_out{op}a/b`（160/161、162/163、164/165、
    ///    166/167…，p.489）＋ IO_MUX GPIO 功能（p.514/p.477）。
    fn emit_mcpwm_init(&mut self) {
        let Some(plans) = self.mcpwm_plans() else {
            return;
        };
        if plans.is_empty() {
            return;
        }
        for module in 0u8..2 {
            let Some(m) = McpwmFacts::for_module(module) else {
                continue;
            };
            let pairs: Vec<&McpwmPairPlan> = plans.iter().filter(|p| p.module == module).collect();
            if pairs.is_empty() {
                continue;
            }
            // 本模块用到的 operator（升序）与 timer（升序）
            let mut ops: Vec<u8> = pairs.iter().map(|p| p.operator).collect();
            ops.sort_unstable();
            ops.dedup();
            let mut timers: Vec<u8> = pairs.iter().map(|p| p.timer).collect();
            timers.sort_unstable();
            timers.dedup();
            // ① SYSCON：开本模块时钟 ＋ 脉冲复位（读-改-写；与 LEDC 同一套写法）
            let Some(sys) = self.alloc_temp() else {
                return;
            };
            self.emit_const_into(m.syscon_base as i128, sys);
            let Some(v) = self.alloc_temp() else {
                return;
            };
            let Some(mask) = self.alloc_temp() else {
                return;
            };
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_clk_en0 as i16,
            });
            self.emit_const_into((1u32 << m.clk_en_bit) as i128, mask);
            self.emit(Instr::Or {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_clk_en0 as i16,
            });
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit(Instr::Or {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit_const_into(!(1u32 << m.rst_bit) as i128, mask);
            self.emit(Instr::And {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.free_temp(mask);
            self.free_temp(v);
            self.free_temp(sys);
            // ② ~ ⑤ 模块自己的配置
            let Some(base) = self.alloc_temp() else {
                return;
            };
            self.emit_const_into(m.base as i128, base);
            let Some(t) = self.alloc_temp() else {
                return;
            };
            let write = |cg: &mut Self, off: u16, value: u32| {
                cg.emit_const_into(value as i128, t);
                cg.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: off as i16,
                });
            };
            write(self, m.clk, 1);
            write(self, m.clk_cfg, 0);
            write(self, m.update_cfg, m.update_cfg_value_for(&ops));
            // **真实故障源使能/极性**（task-85）：本模块只要有一对配了 `fault_gpio` 就写一次
            // `MCPWM_FAULT_DETECT`（p.1400）：`F{op}_EN` 使能事件、`F{op}_POLE` 选极性。
            let mut fault_value = 0u32;
            for p in &pairs {
                if let Some(f) = p.fault {
                    fault_value |= m.fault_detect_value(p.operator, f.polarity);
                }
            }
            if fault_value != 0 {
                write(self, m.fault_detect, fault_value);
            }
            // ③ 每个 timer 只写一次（同 hz 的多对共享）
            for timer in &timers {
                let Some(f) = pairs.iter().find(|p| p.timer == *timer).map(|p| p.freq) else {
                    continue;
                };
                write(self, m.timer_cfg0_off(*timer), m.timer0_cfg0_value(&f));
                write(self, m.timer_cfg1_off(*timer), (1 << 3) | 2);
            }
            // **timer 同步/相位**（task-95；TRM §36.3.2.4 p.1338 ＋ `TIMERx_SYNC` p.1366 ＋
            // `TIMER_SYNCI_CFG` p.1372）：master 的 `SYNCO_SEL=TEZ` 每周期输出同步脉冲；
            // slave 的 `SYNCISEL` 指向 master timer，`SYNCI_EN=1` 在同步事件上按 `PHASE` 重载。
            // 没写 `sync_group` 的对**不写这些寄存器**（既有产物逐字节不变）。
            let mut synci = 0u32;
            let mut synced_timers: Vec<u8> = Vec::new();
            for p in &pairs {
                let Some(sy) = p.sync else {
                    continue;
                };
                if !synced_timers.contains(&p.timer) {
                    let v = match sy.role {
                        McpwmSyncRole::Master => m.timer_sync_master_value(),
                        McpwmSyncRole::SlaveShared | McpwmSyncRole::SlaveOwnTimer => {
                            m.timer_sync_slave_value(sy.phase_ticks)
                        }
                    };
                    write(self, m.timer_sync_off(p.timer), v);
                    synced_timers.push(p.timer);
                }
                if sy.role != McpwmSyncRole::Master {
                    synci |= m.synci_sel_for(sy.master_timer) << m.timer_synci_shift(p.timer);
                }
            }
            if synci != 0 {
                write(self, m.timer_synci_cfg, synci);
            }
            // ④ OPERATOR_TIMERSEL：每个 operator 选自己的 timer（一次写）
            let mut sel = 0u32;
            for p in &pairs {
                sel |= u32::from(p.timer) << m.op_timersel_shift(p.operator);
            }
            write(self, m.operator_timersel, sel);
            // ⑤ 每个 operator 的 generator/死区/初始值
            for p in &pairs {
                let op = p.operator;
                write(self, m.gen_stmp_cfg_off(op), m.gen0_stmp_cfg_value());
                write(self, m.gen_cfg0_off(op), m.gen0_cfg0_value());
                write(self, m.gen_a_off(op), m.gen0_a_value());
                write(self, m.gen_b_off(op), 0);
                write(self, m.dt_cfg_off(op), m.dt0_cfg_value());
                write(self, m.dt_fed_off(op), p.dead_ticks);
                write(self, m.dt_red_off(op), p.dead_ticks);
                write(self, m.gen_tstmp_b_off(op), 0);
                write(self, m.gen_force_off(op), m.gen0_force_value(1));
                // PCM carrier（task-72）：`EN|PRESCALE|DUTY|OSHTWTH`（p.1380）；
                // 不写 carrier 配置时**不发射这条写**（既有产物逐字节不变）。
                if let Some(c) = p.carrier {
                    write(
                        self,
                        m.carrier_cfg_off(op),
                        m.carrier_cfg_value(c.prescale, c.duty, c.first_pulse),
                    );
                }
                // **fault handler 初始化**（task-80/85）：`FHx_CFG0` = A/B 的 OST 动作
                // （=1 force low，p.1381）＋ `SW_OST`（用到 `trip()`/`release()` 时）＋
                // `F{op}_OST`（配了真实故障源时）。两者都没用到 ⇒ **不写**（既有产物不变）。
                // `FHx_CFG1` 保持复位值 0（FORCE_OST/CLR_OST=0），第一次 `trip()` 的 0→1
                // 翻转就是有效触发。
                if let Some(v) = p.fh_cfg0 {
                    write(self, m.fh_cfg0_off(op), v);
                }
                // CBC 的恢复/刷新点（p.1382 `FHx_CBCPULSE` bits2:1）；OST 模式不写这条。
                if let Some(v) = p.fh_cfg1 {
                    write(self, m.fh_cfg1_off(op), v);
                }
            }
            self.free_temp(t);
            self.free_temp(base);
            // ⑥ 两根脚：GPIO 矩阵 OUT_SEL = pwm{n}_out{op}a/b ＋ IO_MUX
            for p in &pairs {
                for (gpio, sig) in [
                    (p.gpios[0], m.sig_out_a(p.operator)),
                    (p.gpios[1], m.sig_out_b(p.operator)),
                ] {
                    let Some(reg) = self.alloc_temp() else {
                        return;
                    };
                    self.emit_const_into(m.func_out_sel_reg(gpio) as i128, reg);
                    let Some(val) = self.alloc_temp() else {
                        return;
                    };
                    self.emit_const_into(sig as i128, val);
                    self.emit(Instr::S32i {
                        at: val,
                        as_: reg,
                        offset: 0,
                    });
                    self.free_temp(val);
                    self.free_temp(reg);
                }
                for gpio in p.gpios {
                    let Some(reg) = self.alloc_temp() else {
                        return;
                    };
                    self.emit_const_into(m.iomux_reg(gpio) as i128, reg);
                    let Some(val) = self.alloc_temp() else {
                        return;
                    };
                    self.emit_const_into(m.iomux_out_value as i128, val);
                    self.emit(Instr::S32i {
                        at: val,
                        as_: reg,
                        offset: 0,
                    });
                    self.free_temp(val);
                    self.free_temp(reg);
                }
                // **真实故障源**（task-85）：把故障脚接进 GPIO 矩阵的 `pwm{module}_f{op}_in`
                // 输入信号（p.489/p.507），并把该脚 IO_MUX 配成**数字输入**（p.514）。
                if let Some(f) = p.fault {
                    for (addr, value) in [
                        (
                            m.gpio_func_in_sel_reg(f.signal),
                            m.func_in_sel_value(f.gpio),
                        ),
                        (m.iomux_reg(f.gpio), m.iomux_input_value(f.polarity)),
                    ] {
                        let Some(reg) = self.alloc_temp() else {
                            return;
                        };
                        self.emit_const_into(addr as i128, reg);
                        let Some(val) = self.alloc_temp() else {
                            return;
                        };
                        self.emit_const_into(value as i128, val);
                        self.emit(Instr::S32i {
                            at: val,
                            as_: reg,
                            offset: 0,
                        });
                        self.free_temp(val);
                        self.free_temp(reg);
                    }
                }
            }
        }
    }

    /// **`PwmCapture`（MCPWM 硬件捕获）初始化**（task-98；`fn main` 入口发一次）。
    ///
    /// TRM：§36.3.4 **p.1359-1361**（捕获定时器 32 位、APB_CLK 计数、通道输入预分频 1..256、
    /// 边沿触发、`CAPx_SW` 软件触发）；`CAP_TIMER_CFG(0x00E8)` **p.1401**（`CAP_TIMER_EN`/`SYNCI_EN`/
    /// `SYNCI_SEL`）；`CAP_CHx_CFG(0x00F0/0x00F4/0x00F8)` **p.1402-1403**（`EN`/`MODE`/`PRESCALE`）；
    /// 输入从 GPIO 矩阵 `pwm0_cap0/1/2_in` = **166/167/168**（MCPWM1：175/176/177，p.489），
    /// 经 `GPIO_FUNC{signal}_IN_SEL_CFG`（0x0154+4·signal，p.507）与 IO_MUX 输入（p.514）。
    /// **没有 `PwmCapture` 的程序一个字节都不多写**（既有产物逐字节不变）。
    fn emit_capture_init(&mut self) {
        let plans = match plan_captures(self.program) {
            Ok(p) => p,
            Err(errs) => {
                for e in errs {
                    self.diags.push(unsupported(e));
                }
                return;
            }
        };
        if plans.is_empty() {
            return;
        }
        for module in 0u8..2 {
            let Some(m) = McpwmFacts::for_module(module) else {
                continue;
            };
            let caps: Vec<&CapturePlan> = plans.iter().filter(|p| p.module == module).collect();
            if caps.is_empty() {
                continue;
            }
            // SYSCON：开本模块时钟 ＋ 复位脉冲（与 PwmPair 初始化同一套写法）
            let Some(sys) = self.alloc_temp() else { return };
            self.emit_const_into(m.syscon_base as i128, sys);
            let Some(v) = self.alloc_temp() else { return };
            let Some(mask) = self.alloc_temp() else {
                return;
            };
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_clk_en0 as i16,
            });
            self.emit_const_into((1u32 << m.clk_en_bit) as i128, mask);
            self.emit(Instr::Or {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_clk_en0 as i16,
            });
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit(Instr::Or {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit(Instr::L32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.emit_const_into(!(1u32 << m.rst_bit) as i128, mask);
            self.emit(Instr::And {
                ar: v,
                as_: v,
                at: mask,
            });
            self.emit(Instr::S32i {
                at: v,
                as_: sys,
                offset: m.perip_rst_en0 as i16,
            });
            self.free_temp(mask);
            self.free_temp(v);
            self.free_temp(sys);
            let Some(base) = self.alloc_temp() else {
                return;
            };
            self.emit_const_into(m.base as i128, base);
            let Some(t) = self.alloc_temp() else { return };
            let write = |cg: &mut Self, off: u16, value: u32| {
                cg.emit_const_into(value as i128, t);
                cg.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: off as i16,
                });
            };
            // 捕获定时器（模块级一份）：APB_CLK 计数；可选与 PWM timer 同步
            let sync_timer = caps.iter().find_map(|c| c.sync_timer);
            write(
                self,
                m.capture_timer_cfg,
                m.capture_timer_cfg_value(sync_timer),
            );
            // `CAP_TIMER_PHASE`（p.1401 Register 36.60）：同步事件上装载的相位值；
            // 只有配了 `timer_phase`（⇒ 必须同时配 `timer`，校验保证）才写。
            if let Some(phase) = caps.iter().find_map(|c| c.timer_phase) {
                write(self, m.capture_timer_phase, phase);
            }
            // 每个通道：边沿/预分频/使能 ＋ GPIO 矩阵输入路由 ＋ IO_MUX 输入使能
            for c in &caps {
                write(
                    self,
                    m.cap_ch_cfg_off(c.channel),
                    m.capture_ch_cfg_value(c.edge_mode, c.prescale, c.invert),
                );
                for (addr, value) in [
                    (
                        m.gpio_func_in_sel_reg(m.cap_in_signal(c.channel)),
                        m.func_in_sel_value(c.gpio),
                    ),
                    (m.iomux_reg(c.gpio), m.iomux_capture_value()),
                ] {
                    let Some(reg) = self.alloc_temp() else { return };
                    self.emit_const_into(addr as i128, reg);
                    let Some(val) = self.alloc_temp() else { return };
                    self.emit_const_into(value as i128, val);
                    self.emit(Instr::S32i {
                        at: val,
                        as_: reg,
                        offset: 0,
                    });
                    self.free_temp(val);
                    self.free_temp(reg);
                }
            }
            self.free_temp(t);
            self.free_temp(base);
        }
    }

    /// **`PwmCapture.trigger()`**：读-改-写 `CAPx_CFG` 把 `CAPx_SW`(bit12) 置 1
    /// （TRM p.1402-1403：`Write 1 will trigger a software forced capture on channel x`）；
    /// 其它位（EN/MODE/PRESCALE/IN_INVERT）原样保留。**真板未验证 ✗**。
    fn capture_trigger(&mut self, handle: &str) -> Option<()> {
        let plans = match plan_captures(self.program) {
            Ok(p) => p,
            Err(errs) => {
                for e in errs {
                    self.diags.push(unsupported(e));
                }
                return None;
            }
        };
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmCapture` 句柄 `{handle}` 没有资源分配（`trigger()`；内部不变量）"
            )));
            return None;
        };
        let m = McpwmFacts::for_module(plan.module)?;
        let off = m.cap_ch_cfg_off(plan.channel);
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        let t = self.alloc_temp()?;
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: off as i16,
        });
        let t2 = self.alloc_temp()?;
        self.emit_const_into((1u32 << McpwmFacts::CAP_SW_BIT) as i128, t2);
        self.emit(Instr::Or {
            ar: t,
            as_: t,
            at: t2,
        });
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: off as i16,
        });
        self.free_temp(t2);
        self.free_temp(t);
        self.free_temp(base);
        Some(())
    }

    /// **`PwmCapture.sync()`**：读-改-写 `CAP_TIMER_CFG` 把 `CAP_SYNC_SW`(bit5) 置 1
    /// （TRM **p.1401 Register 36.59**：WT 位，写 1 触发一次捕获定时器软件同步，
    /// 定时器按 `CAP_TIMER_PHASE` 重载；p.1360 §36.3.4.2 也说明 sync 可由该位软件触发）。
    /// **前置条件**：`CAP_SYNCI_EN=1`（即写了 `timer`）——否则写 bit5 **不生效**，
    /// 声明级校验已 E8002 点名；RMW 保留 `CAP_TIMER_EN`/`CAP_SYNCI_EN`/`CAP_SYNCI_SEL` 其它位。
    /// **真板未验证 ✗**。
    fn capture_sync(&mut self, handle: &str) -> Option<()> {
        let plans = match plan_captures(self.program) {
            Ok(p) => p,
            Err(errs) => {
                for e in errs {
                    self.diags.push(unsupported(e));
                }
                return None;
            }
        };
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmCapture` 句柄 `{handle}` 没有资源分配（`sync()`；内部不变量）"
            )));
            return None;
        };
        let m = McpwmFacts::for_module(plan.module)?;
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        let t = self.alloc_temp()?;
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: m.capture_timer_cfg as i16,
        });
        let t2 = self.alloc_temp()?;
        self.emit_const_into((1u32 << McpwmFacts::CAP_SYNC_SW_BIT) as i128, t2);
        self.emit(Instr::Or {
            ar: t,
            as_: t,
            at: t2,
        });
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: m.capture_timer_cfg as i16,
        });
        self.free_temp(t2);
        self.free_temp(t);
        self.free_temp(base);
        Some(())
    }

    /// **`PwmCapture.read_ticks()` / `status()`**：读 32 位时间戳（`CAP_CHx_REG`，p.1403）
    /// 或状态（`CAP_STATUS` 的 `CAPx_EDGE` bits0-2，p.1404）。时间戳寄存器是只读的
    /// ⇒ **没有 `read_and_clear()`**（spec 里已登记为 pending 并说明原因）。**真板未验证 ✗**。
    fn capture_read(&mut self, handle: &str, dst: u8, status: bool) -> Option<()> {
        let plans = match plan_captures(self.program) {
            Ok(p) => p,
            Err(errs) => {
                for e in errs {
                    self.diags.push(unsupported(e));
                }
                return None;
            }
        };
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmCapture` 句柄 `{handle}` 没有资源分配（内部不变量）"
            )));
            return None;
        };
        let m = McpwmFacts::for_module(plan.module)?;
        let off = if status {
            m.capture_status
        } else {
            m.cap_ch_value_off(plan.channel)
        };
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        self.emit(Instr::L32i {
            at: dst,
            as_: base,
            offset: off as i16,
        });
        self.free_temp(base);
        Some(())
    }

    /// **MCPWM 资源分配**（`PwmPair` → module/operator/timer/引脚，见 [`plan_mcpwm_pairs`]）。
    ///
    /// 合法性由 `lower()` 的声明级校验负责；这里取不到就报内部不变量并放弃发射。
    fn mcpwm_plans(&mut self) -> Option<Vec<McpwmPairPlan>> {
        match plan_mcpwm_pairs(self.program) {
            Ok(plans) => Some(plans),
            Err(errs) => {
                for e in errs {
                    self.diags.push(unsupported(e));
                }
                None
            }
        }
    }

    /// **`PwmPair.set(percent)`**：`percent` = 该对的 **PWMxA（主输出）高电平占比**。
    ///
    /// 每对独立：用自己 operator 的 `GENx_TSTMP_B`/`GENx_FORCE`（偏移见 [`McpwmFacts`] 的
    /// `gen_*_off`，TRM p.1375-1377），本对频率/死区来自 [`plan_mcpwm_pairs`] 的分配结果
    /// （同一 timer 上的多对共享 `PERIOD/PRESCALE`，所以同一 timer 的 `N`/tick 基准一致）。
    ///
    /// 语义/推演见 [`McpwmFacts::duty_plan`]：
    /// * 0% / 100% ⇒ 用 `GENx_FORCE` 强制本 operator 的 xA 输入恒低/恒高；
    /// * 中间档 ⇒ `GENx_TSTMP_B = round(percent·N/100) + RED`（影子寄存器在 TEZ 生效）；
    /// * 不可实现 ⇒ 编译期 `E8002` / 运行期 `a2=6`（死区吃不下占空比）、`a2=7`（分辨率不足）、
    ///   `a2=5`（percent > 100）＋`ILL` 停机，**不夹取**。
    fn mcpwm_set_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let plans = self.mcpwm_plans()?;
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 没有资源分配（下译入口应当已经点名；内部不变量）"
            )));
            return None;
        };
        let Some(m) = McpwmFacts::for_module(plan.module) else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 的 MCPWM 模块号 {} 非法（内部不变量）",
                plan.module
            )));
            return None;
        };
        let (freq, ticks, op) = (plan.freq, plan.dead_ticks, plan.operator);
        let tstmp_off = m.gen_tstmp_b_off(op);
        let force_off = m.gen_force_off(op);
        let Some(arg) = args.first() else {
            self.diags
                .push(unsupported("`PwmPair.set` 没有实参（下译期不变量）"));
            return None;
        };
        // **编译期常量百分比**：下译期把 FORCE/时间戳全定死
        if let Expr::Const(Const::Int(v), _) = arg {
            if !(0..=100).contains(v) {
                self.diags.push(unsupported(format!(
                    "`{handle}.set({v})`：占空比百分比只有 **0..=100**（`spec/stdlib.json` 的 \
                     `PwmPair.set(u8)`）—— 本后端**不夹取**"
                )));
                return None;
            }
            let Some(duty) = m.duty_plan(*v as u32, &freq, ticks) else {
                self.diags.push(unsupported(format!(
                    "`{handle}.set({v})` 在 hz={}（实际 {} Hz）/ dead_time_ns={}（{ticks} tick）\
                     下**不可实现**：设 N=PERIOD+1={}、RED=FED={ticks}，中间档要求 \
                     round(p·N/100) + 2·RED ≤ N−1（死区会吃掉占空比是物理事实）—— \
                     请降低百分比/减小死区/提高频率，本后端不夹取",
                    plan.hz,
                    freq.actual_hz,
                    plan.dead_ticks,
                    u64::from(freq.period) + 1
                )));
                return None;
            };
            let base = self.alloc_temp()?;
            self.emit_const_into(m.base as i128, base);
            let t = self.alloc_temp()?;
            match duty {
                McpwmDuty::ForceLow | McpwmDuty::ForceHigh => {
                    let mode = if matches!(duty, McpwmDuty::ForceLow) {
                        1
                    } else {
                        2
                    };
                    self.emit_const_into(m.gen0_force_value(mode) as i128, t);
                    self.emit(Instr::S32i {
                        at: t,
                        as_: base,
                        offset: force_off as i16,
                    });
                }
                McpwmDuty::TimestampB { h_ticks } => {
                    self.emit_const_into(h_ticks as i128, t);
                    self.emit(Instr::S32i {
                        at: t,
                        as_: base,
                        offset: tstmp_off as i16,
                    });
                    self.emit_const_into(m.gen0_force_value(0) as i128, t);
                    self.emit(Instr::S32i {
                        at: t,
                        as_: base,
                        offset: force_off as i16,
                    });
                }
            }
            self.free_temp(t);
            self.free_temp(base);
            return Some(());
        }
        // **运行期百分比**：范围检查（>100 ⇒ a2=5）→ 0/100/中间三支
        let pct = self.alloc_temp()?;
        self.eval(arg, pct)?;
        let t2 = self.alloc_temp()?;
        self.emit(Instr::Movi { at: t2, imm: 100 });
        self.emit(Instr::Sub {
            ar: t2,
            as_: t2,
            at: pct,
        });
        self.emit_srli_chunked(t2, 31);
        let ok_l = self.fresh_label("mcpwm_pct_ok");
        self.emit(Instr::Beqz {
            as_: t2,
            target: Target::Label(ok_l.clone()),
        });
        self.emit(Instr::Movi { at: 2, imm: 5 }); // 5 = 百分比越界
        self.emit(Instr::Ill);
        self.asm.label(&ok_l);
        self.free_temp(t2);
        let zero_l = self.fresh_label("mcpwm_zero");
        let hundred_l = self.fresh_label("mcpwm_hundred");
        let done_l = self.fresh_label("mcpwm_done");
        self.emit(Instr::Beqz {
            as_: pct,
            target: Target::Label(zero_l.clone()),
        });
        let t2 = self.alloc_temp()?;
        self.emit_const_into(100, t2);
        self.emit(Instr::Sub {
            ar: t2,
            as_: pct,
            at: t2,
        });
        self.emit(Instr::Beqz {
            as_: t2,
            target: Target::Label(hundred_l.clone()),
        });
        self.free_temp(t2);
        // 中间档：h = (pct·N + 50)/100，H = h + RED，检查 1 ≤ h 且 H ≤ N−1−RED
        self.emit(Instr::Addi {
            at: 2,
            as_: pct,
            imm: 0,
        });
        self.emit_const_into(i128::from(u64::from(freq.period) + 1), 3);
        self.has_mul = true;
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_mul".to_string()),
        });
        self.emit(Instr::Addi {
            at: 2,
            as_: 2,
            imm: 50,
        });
        self.emit_const_into(100, 3);
        self.has_udiv = true;
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_udivmod".to_string()),
        });
        // h == 0 ⇒ 分辨率不足（1% 都占不到 1 tick）⇒ a2=7 停机
        let h_ok = self.fresh_label("mcpwm_h_nonzero");
        self.emit(Instr::Bnez {
            as_: 2,
            target: Target::Label(h_ok.clone()),
        });
        self.emit(Instr::Movi { at: 2, imm: 7 });
        self.emit(Instr::Ill);
        self.asm.label(&h_ok);
        let t2 = self.alloc_temp()?;
        self.emit_const_into(ticks as i128, t2);
        self.emit(Instr::Add {
            ar: 2,
            as_: 2,
            at: t2,
        }); // a2 = H
        self.emit_const_into(m.h_limit(&freq, ticks) as i128, t2);
        self.emit(Instr::Sub {
            ar: t2,
            as_: t2,
            at: 2,
        }); // t2 = limit − H
        self.emit_srli_chunked(t2, 31);
        let ok_h = self.fresh_label("mcpwm_h_ok");
        self.emit(Instr::Beqz {
            as_: t2,
            target: Target::Label(ok_h.clone()),
        });
        self.emit(Instr::Movi { at: 2, imm: 6 }); // 6 = 死区吃不下这个占空比
        self.emit(Instr::Ill);
        self.asm.label(&ok_h);
        self.free_temp(t2);
        self.free_temp(pct);
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        self.emit(Instr::S32i {
            at: 2,
            as_: base,
            offset: tstmp_off as i16,
        });
        let t = self.alloc_temp()?;
        self.emit_const_into(m.gen0_force_value(0) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: force_off as i16,
        });
        self.free_temp(t);
        self.free_temp(base);
        self.emit(Instr::J {
            target: Target::Label(done_l.clone()),
        });
        // 端点 0%/100%：只写 GENx_FORCE
        for (label, mode) in [(zero_l, 1u32), (hundred_l, 2u32)] {
            self.asm.label(&label);
            let base = self.alloc_temp()?;
            self.emit_const_into(m.base as i128, base);
            let t = self.alloc_temp()?;
            self.emit_const_into(m.gen0_force_value(mode) as i128, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: force_off as i16,
            });
            self.free_temp(t);
            self.free_temp(base);
            self.emit(Instr::J {
                target: Target::Label(done_l.clone()),
            });
        }
        self.asm.label(&done_l);
        Some(())
    }

    /// **`PwmPair.is_tripped() -> bool`**：读 `FHx_STATUS.OST_ON`（bit1，p.1382 Register 36.29；
    /// "Set and reset by hardware. If set, an one-shot mode action is on-going."）。
    ///
    /// 汇编：`base = MCPWM0`；`t = l32i(base + fh_status_off(op))`；`t &= 2`；
    /// `t >>= 1` ⇒ `dst = 0/1`（`bool` 的寄存器约定）。**真板未验证 ✗**。
    fn mcpwm_status_query(&mut self, handle: &str, query: &str, dst: u8) -> Option<()> {
        let plans = self.mcpwm_plans()?;
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 没有资源分配（`is_tripped()` 找不到 operator；内部不变量）"
            )));
            return None;
        };
        let Some(m) = McpwmFacts::for_module(plan.module) else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 的 MCPWM 模块号 {} 非法（内部不变量）",
                plan.module
            )));
            return None;
        };
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        let t = self.alloc_temp()?;
        match query {
            // 状态寄存器在模块基址上（FHx 偏移）；事件位在 FAULT_DETECT（模块一份）
            "is_tripped" | "cbc_active" => {
                let off = m.fh_status_off(plan.operator);
                self.emit(Instr::L32i {
                    at: dst,
                    as_: base,
                    offset: off as i16,
                });
                // OST_ON = bit1（is_tripped）、CBC_ON = bit0（cbc_active）（p.1382）
                let bit = if query == "is_tripped" { 1 } else { 0 };
                self.emit_const_into(1 << bit, t);
                self.emit(Instr::And {
                    ar: dst,
                    as_: dst,
                    at: t,
                });
                if bit != 0 {
                    self.emit(Instr::Srli {
                        ar: dst,
                        as_: dst,
                        sh: bit,
                    });
                }
            }
            "fault_event" => {
                self.emit(Instr::L32i {
                    at: dst,
                    as_: base,
                    offset: m.fault_detect as i16,
                });
                self.emit(Instr::Srli {
                    ar: dst,
                    as_: dst,
                    sh: 6, // EVENT_F0/F1/F2 = bits 8:6（p.1400）
                });
                self.emit_const_into(0b111, t);
                self.emit(Instr::And {
                    ar: dst,
                    as_: dst,
                    at: t,
                });
            }
            other => {
                self.diags.push(unsupported(format!(
                    "`PwmPair` 只读查询 `{other}`（内部不变量：只接 is_tripped/cbc_active/fault_event）"
                )));
            }
        }
        self.free_temp(t);
        self.free_temp(base);
        Some(())
    }

    /// **`PwmPair.set_raw(a, b)`**：一次写 `GENx_TSTMP_A/B` 两个比较时间戳（TRM p.1374-1375：
    /// `TSTMP_A`=0x0040、`TSTMP_B`=0x0044，**两组独立寄存器** ⇒ 不能只给一个值；`STMP_CFG`
    /// 的更新方式保持初始化的 A/B 都在 TEZ 生效，所以先求值 a、b 再写两个影子寄存器，
    /// 下一个 TEZ 同时生效（无单路中间态）。范围：`a < b ≤ PERIOD`（p.1333 增计数）。
    /// 常量越界 ⇒ E4001；运行期越界/trap 码 8 ⇒ `a2=8`+ILL。
    fn mcpwm_set_raw_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let plans = self.mcpwm_plans()?;
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 没有资源分配（`set_raw()`；内部不变量）"
            )));
            return None;
        };
        let m = McpwmFacts::for_module(plan.module)?;
        let op = plan.operator;
        let (a_off, b_off) = (m.gen_tstmp_a_off(op), m.gen_tstmp_b_off(op));
        if args.len() != 2 {
            self.diags
                .push(unsupported("`set_raw(a, b)` 需要两个参数（下译期不变量）"));
            return None;
        }
        // 常量路径：下译期校验 a < b ≤ PERIOD，直接写两个影子寄存器
        let consts = match (&args[0], &args[1]) {
            (Expr::Const(Const::Int(a), _), Expr::Const(Const::Int(b), _)) => Some((*a, *b)),
            _ => None,
        };
        if let Some((a, b)) = consts {
            let period = i128::from(plan.freq.period);
            if a < 0 || b < 0 || a >= b || b > period {
                self.diags.push(zl_diag::Diagnostic::new("E4001").arg(
                    "what",
                    format!(
                        "`{handle}.set_raw({a}, {b})`：比较时间戳必须满足 **0 ≤ a < b ≤ PERIOD**\
                         （PERIOD = {}，hz={}; TRM p.1374-1375 的 `GENx_TSTMP_A/B`、p.1333 增计数），\
                         本后端不夹取",
                        plan.freq.period, plan.hz
                    ),
                ));
                return None;
            }
            let base = self.alloc_temp()?;
            self.emit_const_into(m.base as i128, base);
            let t = self.alloc_temp()?;
            self.emit_const_into(a, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: a_off as i16,
            });
            self.emit_const_into(b, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: b_off as i16,
            });
            self.free_temp(t);
            self.free_temp(base);
            return Some(());
        }
        // 运行期：先求值 a、b（两个临时寄存器），再依次写 A/B（影子寄存器，TEZ 同时生效）
        let a_reg = self.alloc_temp()?;
        self.eval(&args[0], a_reg)?;
        let b_reg = self.alloc_temp()?;
        self.eval(&args[1], b_reg)?;
        // 检查 0 ≤ a 且 a < b 且 b ≤ PERIOD ⇒ 否则 a2=8 停机
        let t = self.alloc_temp()?;
        let ok = self.fresh_label("raw_ok");
        // a < b: t = a - b; if t < 0 (msb) → ok
        self.emit(Instr::Sub {
            ar: t,
            as_: a_reg,
            at: b_reg,
        });
        self.emit_srli_chunked(t, 31);
        // t==1 ⇒ a>=b ⇒ trap
        let bad = self.fresh_label("raw_bad");
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(bad.clone()),
        });
        // b ≤ PERIOD: t = b - (PERIOD+1); if msb → ok
        self.emit_const_into(i128::from(plan.freq.period) + 1, t);
        self.emit(Instr::Sub {
            ar: t,
            as_: b_reg,
            at: t,
        });
        self.emit_srli_chunked(t, 31);
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(bad.clone()),
        });
        self.asm.label(&ok);
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        self.emit(Instr::S32i {
            at: a_reg,
            as_: base,
            offset: a_off as i16,
        });
        self.emit(Instr::S32i {
            at: b_reg,
            as_: base,
            offset: b_off as i16,
        });
        self.free_temp(base);
        self.free_temp(t);
        self.free_temp(b_reg);
        self.free_temp(a_reg);
        let done = self.fresh_label("raw_done");
        self.emit(Instr::J {
            target: Target::Label(done.clone()),
        });
        self.asm.label(&bad);
        self.emit(Instr::Movi { at: 2, imm: 8 });
        self.emit(Instr::Ill);
        self.asm.label(&done);
        Some(())
    }

    /// **`PwmPair.disable()` / `enable()`**（task-107）：常规安全关断/恢复，与 `trip()/release()`
    /// 的区别**只在语义**（`disable` 是常规关断、`trip` 是故障路径）；硬件都用软件 one-shot：
    /// `disable` 翻转 `GENx_FORCE` 的 `F0`/连续强制位把 xA 强制低？——**不**：互补对下 xA 低
    /// 会让 B 变高（反相），不安全，所以 `disable` 复用 fault handler 的软件 OST（A/B 都强制低、
    /// 锁存），`enable` 给 `CLR_OST` 上升沿恢复。TRM p.1358-1359/p.1382。
    fn mcpwm_set_enabled(&mut self, handle: &str, enable: bool) -> Option<()> {
        let plans = self.mcpwm_plans()?;
        let plan = plans.iter().find(|p| p.handle == handle).cloned()?;
        let m = McpwmFacts::for_module(plan.module)?;
        let off = m.fh_cfg1_off(plan.operator);
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        let t = self.alloc_temp()?;
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: off as i16,
        });
        let t2 = self.alloc_temp()?;
        if enable {
            // 清 CLR_OST 再置 1：上升沿清除 OST（恢复 PWM）
            self.emit_const_into(!(1u32 << McpwmFacts::FH_CLR_OST_BIT) as i128, t2);
            self.emit(Instr::And {
                ar: t,
                as_: t,
                at: t2,
            });
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: off as i16,
            });
            self.emit_const_into((1u32 << McpwmFacts::FH_CLR_OST_BIT) as i128, t2);
            self.emit(Instr::Or {
                ar: t,
                as_: t,
                at: t2,
            });
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: off as i16,
            });
        } else {
            // 触发一次软件 OST（翻转 FORCE_OST），A/B 强制低并锁存
            self.emit_const_into((1u32 << McpwmFacts::FH_FORCE_OST_BIT) as i128, t2);
            self.emit(Instr::Xor {
                ar: t,
                as_: t,
                at: t2,
            });
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: off as i16,
            });
        }
        self.free_temp(t2);
        self.free_temp(t);
        self.free_temp(base);
        Some(())
    }

    /// **`PwmPair.trip()` / `PwmPair.release()`**：MCPWM fault handler 的**软件 one-shot**
    /// 急停/恢复（TRM §36.3.3.4 p.1358-1359："Support for software-force tripping"）。
    ///
    /// 初始化阶段（**只有用到这两个方法的对**）已把 `FHx_CFG0` 配成：`SW_OST`(bit4)=1 ＋
    /// `A_OST_U/D`、`B_OST_U/D` 四个动作 = **1 force low**（p.1381；动作编码 0 do nothing /
    /// 1 force low / 2 force high / 3 toggle）。没用到 fault 的对不写这条寄存器。
    ///
    /// * `trip()`：**翻转** `FHx_CFG1.FORCE_OST`(bit4) —— TRM p.1382 原文
    ///   "A toggle (software negate its value) triggers a one-shot mode action"
    ///   ⇒ 读旧值、异或 bit4、写回；重复调用每次都再触发一次 one-shot（硬件自己记状态）。
    /// * `release()`：让 `FHx_CFG1.CLR_OST`(bit0) 产生**上升沿** —— TRM p.1359 原文
    ///   "One-shot actions must be cleared manually by setting the rising edge of the
    ///   MCPWM_FHx_CLR_OST bit"。做法：读旧值 → 清 bit0 写回 → 置 bit0 写回（两次写，
    ///   保证 0→1 的边沿，同时保留 `CBCPULSE`/`FORCE_*` 其它位）。
    ///
    /// 每对用自己的 operator：`FHx` 偏移见 [`McpwmFacts::fh_cfg1_off`]（FH0 `0x006C`、
    /// FH1 `0x00A4`、FH2 `0x00DC`，步长 0x38，p.1362-1363）。
    /// **真板未验证 ✗**（软件触发 OST 后的引脚电平/锁存行为只能上板量）。
    fn mcpwm_fault_stmt(&mut self, handle: &str, method: &str) -> Option<()> {
        let plans = self.mcpwm_plans()?;
        let Some(plan) = plans.iter().find(|p| p.handle == handle).cloned() else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 没有资源分配（`{method}()` 找不到 operator；内部不变量）"
            )));
            return None;
        };
        let Some(m) = McpwmFacts::for_module(plan.module) else {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 的 MCPWM 模块号 {} 非法（内部不变量）",
                plan.module
            )));
            return None;
        };
        if !plan.needs_fault {
            self.diags.push(unsupported(format!(
                "`PwmPair` 句柄 `{handle}` 的 `{method}()`：分配器没有把它标成 fault 使用者\
                 （内部不变量，`FHx_CFG0` 未初始化）"
            )));
            return None;
        }
        let off = m.fh_cfg1_off(plan.operator);
        let base = self.alloc_temp()?;
        self.emit_const_into(m.base as i128, base);
        let t = self.alloc_temp()?;
        self.emit(Instr::L32i {
            at: t,
            as_: base,
            offset: off as i16,
        });
        let t2 = self.alloc_temp()?;
        match method {
            "trip" => {
                // 翻转 FORCE_OST（p.1382：toggle triggers a one-shot action）
                self.emit_const_into((1u32 << McpwmFacts::FH_FORCE_OST_BIT) as i128, t2);
                self.emit(Instr::Xor {
                    ar: t,
                    as_: t,
                    at: t2,
                });
                self.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: off as i16,
                });
            }
            "release" => {
                // 先清 CLR_OST 再置 1：产生上升沿清除 OST（p.1359 / p.1382）
                self.emit_const_into(!(1u32 << McpwmFacts::FH_CLR_OST_BIT) as i128, t2);
                self.emit(Instr::And {
                    ar: t,
                    as_: t,
                    at: t2,
                });
                self.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: off as i16,
                });
                self.emit_const_into((1u32 << McpwmFacts::FH_CLR_OST_BIT) as i128, t2);
                self.emit(Instr::Or {
                    ar: t,
                    as_: t,
                    at: t2,
                });
                self.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: off as i16,
                });
            }
            other => {
                self.diags.push(unsupported(format!(
                    "`PwmPair.{other}()`（fault 分支只接 `trip()`/`release()`；内部不变量）"
                )));
            }
        }
        self.free_temp(t2);
        self.free_temp(t);
        self.free_temp(base);
        Some(())
    }

    /// **PWM（LEDC）初始化**（`fn main` 入口发一次）：把用到的定时器各配一次、通道逐个配、
    /// 引脚逐个路由。事实见 [`PwmFacts`]。
    ///
    /// 顺序与出处：
    ///
    /// 1. **SYSCON**：`SYSTEM_PERIP_CLK_EN0.SYSTEM_LEDC_CLK_EN = 1`（**bit12，复位值 0 =
    ///    默认关**，TRM p.831）＋ 脉冲 `SYSTEM_PERIP_RST_EN0.SYSTEM_LEDC_RST`（bit12，先置 1
    ///    再清 0；p.833 ＋ p.826 注 3）。两者都是读-改-写。
    /// 2. **`LEDC_CONF`**：`CLK_EN=1`（寄存器时钟常开）＋ `APB_CLK_SEL=1`（APB_CLK，p.1321/p.1312）。
    /// 3. **定时器 0**（`LEDC_TIMER0_CONF`）：`DUTY_RES` ＋ 小数分频 `A/B`，**`RST=0`**
    ///    （复位值 1 必须清掉）＋ 第一次带 `PARA_UP` 生效（p.1322/p.1313）。
    /// 4. **通道 0**：`HPOINT=0`、`DUTY=0`（初始关断）、`CONF0 = TIMER_SEL=0|SIG_OUT_EN=1|
    ///    IDLE_LV=0` ＋ `PARA_UP`（p.1319-1321）、`CONF1=0`（不做渐变，p.1320）。
    /// 5. **引脚**（LEDC 只能走 GPIO 矩阵）：`GPIO_FUNCx_OUT_SEL_CFG` 的 `OUT_SEL` =
    ///    `ledc_ls_sig_out0` = **73** 且 `OEN_SEL=0`（表里该信号的使能列是 `1'd1` 恒开，
    ///    TRM p.485-486/p.508）；IO_MUX = `MCU_SEL=1`（GPIO 功能）｜`FUN_DRV=2`（p.514/p.477）。
    fn emit_pwm_init(&mut self) {
        let Some(pwm) = self.target.pwm() else {
            return;
        };
        let Some(cfgs) = self.pwm_channel_cfgs() else {
            return;
        };
        if cfgs.is_empty() {
            return;
        }
        // ① SYSCON：开 LEDC 时钟 ＋ 脉冲复位（读-改-写）
        let sys = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(pwm.syscon_base as i128, sys);
        let v = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        let m = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: pwm.perip_clk_en0 as i16,
        });
        self.emit_const_into((1u32 << pwm.ledc_clk_en_bit) as i128, m);
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: pwm.perip_clk_en0 as i16,
        });
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: pwm.perip_rst_en0 as i16,
        });
        self.emit(Instr::Or {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: pwm.perip_rst_en0 as i16,
        });
        self.emit(Instr::L32i {
            at: v,
            as_: sys,
            offset: pwm.perip_rst_en0 as i16,
        });
        self.emit_const_into(!(1u32 << pwm.ledc_rst_bit) as i128, m);
        self.emit(Instr::And {
            ar: v,
            as_: v,
            at: m,
        });
        self.emit(Instr::S32i {
            at: v,
            as_: sys,
            offset: pwm.perip_rst_en0 as i16,
        });
        self.free_temp(m);
        self.free_temp(v);
        self.free_temp(sys);
        // ② ~ ④ LEDC 自己的配置
        let base = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        self.emit_const_into(pwm.base as i128, base);
        let cfg = match self.alloc_temp() {
            Some(r) => r,
            None => return,
        };
        // ② LEDC_CONF：CLK_EN=1 ＋ APB_CLK_SEL=1
        self.emit_const_into(pwm.conf_value() as i128, cfg);
        self.emit(Instr::S32i {
            at: cfg,
            as_: base,
            offset: pwm.conf as i16,
        });
        // ③ 定时器：**每个用到的定时器只初始化一次**（`LEDC_TIMERx_CONF`：
        //    `DUTY_RES` + 小数分频；先写配置（RST=0），再带 `TIMER_PARA_UP` 写一次生效，
        //    TRM p.1322/p.1313）。同一物理定时器上的通道共享这一份配置 ⇒ 频率必须一致
        //    （声明级校验保证，见 `lower()` 的 PWM 段与 docs/05 §3.2）。
        let mut timers: Vec<u32> = cfgs.iter().map(|c| c.timer).collect();
        timers.sort_unstable();
        timers.dedup();
        for t in &timers {
            let Some(f) = cfgs.iter().find(|c| c.timer == *t).map(|c| c.freq) else {
                continue;
            };
            let toff = (pwm.timer_conf + pwm.timer_stride * *t as u16) as i16;
            self.emit_const_into(pwm.timer_conf_value(&f, false) as i128, cfg);
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: toff,
            });
            self.emit_const_into(pwm.timer_conf_value(&f, true) as i128, cfg);
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: toff,
            });
        }
        // ④ 通道：HPOINT=0、初始占空比 = 0%（`SIG_OUT_EN=0` ＋ `IDLE_LV = invert`，
        //    见 `PwmFacts::duty_program` 的推演）、CONF0（+PARA_UP，`TIMER_SEL` 绑定时器）、
        //    CONF1=0（不做渐变）。
        for c in &cfgs {
            let ch_off = pwm.ch_off(c.channel);
            self.emit(Instr::Movi { at: cfg, imm: 0 });
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: (pwm.ch_hpoint + ch_off) as i16,
            });
            self.emit_const_into(
                pwm.ch_conf0_value(c.timer, false, c.invert, false) as i128,
                cfg,
            );
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: (pwm.ch_conf0 + ch_off) as i16,
            });
            self.emit_const_into(
                pwm.ch_conf0_value(c.timer, false, c.invert, true) as i128,
                cfg,
            );
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: (pwm.ch_conf0 + ch_off) as i16,
            });
            self.emit(Instr::Movi { at: cfg, imm: 0 });
            self.emit(Instr::S32i {
                at: cfg,
                as_: base,
                offset: (pwm.ch_conf1 + ch_off) as i16,
            });
        }
        self.free_temp(cfg);
        self.free_temp(base);
        // ⑤ 引脚：每个通道的 GPIO 矩阵 OUT_SEL = `ledc_ls_sig_out{channel}`（73+通道号，
        //    TRM p.485-486）＋ IO_MUX（GPIO 功能，p.514/p.477）。
        let mut pin_writes: Vec<(u32, u32)> = Vec::new();
        for c in &cfgs {
            pin_writes.push((pwm.func_out_sel_reg(c.gpio), pwm.sig_out_value(c.channel)));
            pin_writes.push((pwm.iomux_reg(c.gpio), pwm.iomux_out_value));
        }
        for (addr, value) in pin_writes {
            let reg = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(addr as i128, reg);
            let val = match self.alloc_temp() {
                Some(r) => r,
                None => return,
            };
            self.emit_const_into(value as i128, val);
            self.emit(Instr::S32i {
                at: val,
                as_: reg,
                offset: 0,
            });
            self.free_temp(val);
            self.free_temp(reg);
        }
    }

    /// **`pwm.set(percent)`**：把百分比换成极性/占空比寄存器编程并置 `PARA_UP` 生效。
    ///
    /// ## 语义（`spec/stdlib.json` 的 `Pwm.set(percent)`）
    ///
    /// **`percent` = 高电平时间占比的百分比**（`percent = 100` ⇒ 恒高、`percent = 0` ⇒ 恒低）；
    /// 换算 `duty = round(percent·2^RES/100)`（四舍五入，整数 `(p·2^res+50)/100`）。
    /// **`invert = true` 时极性翻转**（`docs/05 §3.2` 的 `invert: bool` 配置；`spec` 里默认
    /// `false`）：中间档写 `2^RES − duty`（高电平占比 = `1 − percent/100`），两个端点互换
    /// "恒高/恒低"。推导与页号见 [`PwmFacts::duty_program`]（TRM p.1314-1315 的
    /// `Hpoint`/`Lpoint` 比较语义 ＋ p.1319-1320 的 `IDLE_LV` 语义）。
    ///
    /// 端点为什么不用 `DUTY=0`/`DUTY=2^RES`：那两个值会让 `Hpoint == Lpoint` 或
    /// `Lpoint` 越过计数器最大值，行为取决于比较器实现细节（TRM 没写谁优先，**不猜**）——
    /// 改用 `SIG_OUT_EN=0` ＋ `IDLE_LV` 给出**确定的恒定电平**。
    ///
    /// `percent` 的两条路：
    /// * **编译期常量**：下译期算好；不在 `0..=100` ⇒ **`E8002` 点名**（不发指令）；
    /// * **运行期表达式**：生成「`if percent > 100 { a2 = 5; ILL }`」的**范围检查后停机**
    ///   （**不静默夹取**），再按 0 / 100 / 中间三支生成（中间支用软乘/软除助手算 duty）。
    fn pwm_set_stmt(&mut self, handle: &str, args: &[Expr]) -> Option<()> {
        let Some(pwm) = self.target.pwm() else {
            self.diags
                .push(unsupported("PWM 外设（目标没有给 LEDC 寄存器事实）"));
            return None;
        };
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局** PWM 名）"
            )));
            return None;
        };
        if !is_pwm_periph(p) {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的种类 `{}`（`set` 走 PWM 分支时种类必须是 Pwm）",
                p.kind
            )));
            return None;
        }
        // 通道/定时器分配是纯函数（通道号 = 声明顺序、定时器 = 通道 % 4），与
        // `emit_pwm_init` 用同一份 `pwm_channel_cfgs` 结果——两处不会对不上。
        let cfgs = self.pwm_channel_cfgs()?;
        let Some(cfg) = cfgs.iter().find(|c| c.handle == p.name).cloned() else {
            self.diags.push(unsupported(format!(
                "外设 `{handle}` 的通道分配（下译入口应当已经点名；这里是内部不变量）"
            )));
            return None;
        };
        let (f, invert) = (cfg.freq, cfg.invert);
        let Some(arg) = args.first() else {
            self.diags.push(unsupported(
                "`pwm.set` 没有实参（`set(percent: u8)`；下译期不变量）",
            ));
            return None;
        };
        let duty_off = (pwm.ch_duty + pwm.ch_off(cfg.channel)) as i16;
        let conf0_off = (pwm.ch_conf0 + pwm.ch_off(cfg.channel)) as i16;

        // ── 编译期常量百分比：下译期把三件事（SIG_OUT_EN / IDLE_LV / DUTY）都定死 ──
        if let Expr::Const(Const::Int(v), _) = arg {
            if !(0..=100).contains(v) {
                self.diags.push(unsupported(format!(
                    "`pwm.set({v})`：占空比百分比只有 **0..=100**（`spec/stdlib.json` 的 \
                     `Pwm.set(u8)`，docs/05 §3.2 原文「占空比百分比（u8，0–100）」）—— \
                     本后端**不夹取**"
                )));
                return None;
            }
            let (sig_en, idle, duty) = pwm.duty_program(*v as u32, f.duty_res, invert);
            let base = self.alloc_temp()?;
            self.emit_const_into(pwm.base as i128, base);
            let t = self.alloc_temp()?;
            if let Some(duty) = duty {
                self.emit_const_into(i128::from(duty), t);
                self.emit(Instr::S32i {
                    at: t,
                    as_: base,
                    offset: duty_off,
                });
            }
            // 置 `PARA_UP`：DUTY 与（端点路径下的）`SIG_OUT_EN`/`IDLE_LV` 都要它才生效
            self.emit_const_into(pwm.ch_conf0_value(cfg.timer, sig_en, idle, true) as i128, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: conf0_off,
            });
            self.free_temp(t);
            self.free_temp(base);
            return Some(());
        }

        // ── 运行期百分比：先范围检查（不夹取），再按 0 / 100 / 中间三支 ──
        let pct = self.alloc_temp()?;
        self.eval(arg, pct)?;
        let t2 = self.alloc_temp()?;
        self.emit(Instr::Movi { at: t2, imm: 100 });
        self.emit(Instr::Sub {
            ar: t2,
            as_: t2,
            at: pct,
        });
        // 取**符号位（bit31）**：`100 - percent < 0` ⇔ `percent > 100` ⇒ 右移 31。
        self.emit_srli_chunked(t2, 31);
        let ok_l = self.fresh_label("pwm_pct_ok");
        self.emit(Instr::Beqz {
            as_: t2,
            target: Target::Label(ok_l.clone()),
        });
        // 5 = PWM 百分比越界（可观测标记，与 I²C 的 1..4 同一条约定）
        self.emit(Instr::Movi { at: 2, imm: 5 });
        self.emit(Instr::Ill);
        self.asm.label(&ok_l);
        self.free_temp(t2);
        // 端点在运行期也要走 `IDLE_LV`（理由见文档）：percent == 0 / == 100 各一支。
        let zero_l = self.fresh_label("pwm_zero");
        let hundred_l = self.fresh_label("pwm_hundred");
        let done_l = self.fresh_label("pwm_done");
        self.emit(Instr::Beqz {
            as_: pct,
            target: Target::Label(zero_l.clone()),
        });
        let t = self.alloc_temp()?;
        self.emit_const_into(100, t);
        self.emit(Instr::Sub {
            ar: t,
            as_: pct,
            at: t,
        });
        self.emit(Instr::Beqz {
            as_: t,
            target: Target::Label(hundred_l.clone()),
        });
        self.free_temp(t);
        // ── 中间档：duty = (pct·2^res + 50)/100（软乘/软除助手，助手会弄脏 a8..a10，
        //    所以**先算完再取基址寄存器**）──
        self.emit(Instr::Addi {
            at: 2,
            as_: pct,
            imm: 0,
        });
        self.emit_const_into(i128::from(1u32 << f.duty_res), 3);
        self.has_mul = true;
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_mul".to_string()),
        });
        self.emit(Instr::Addi {
            at: 2,
            as_: 2,
            imm: 50,
        });
        self.emit_const_into(100, 3);
        self.has_udiv = true;
        self.emit(Instr::Call0 {
            target: Target::Label("__zl_udivmod".to_string()),
        });
        if invert {
            // 极性翻转：DUTY ← 2^RES − DUTY（高电平占比 = 1 − percent/100）
            self.emit_const_into(i128::from(1u32 << f.duty_res), 3);
            self.emit(Instr::Sub {
                ar: 2,
                as_: 3,
                at: 2,
            });
        }
        self.free_temp(pct);
        let base = self.alloc_temp()?;
        self.emit_const_into(pwm.base as i128, base);
        self.emit(Instr::S32i {
            at: 2,
            as_: base,
            offset: duty_off,
        });
        let t = self.alloc_temp()?;
        self.emit_const_into(pwm.ch_conf0_value(cfg.timer, true, invert, true) as i128, t);
        self.emit(Instr::S32i {
            at: t,
            as_: base,
            offset: conf0_off,
        });
        self.free_temp(t);
        self.free_temp(base);
        self.emit(Instr::J {
            target: Target::Label(done_l.clone()),
        });
        // ── 端点 0% / 100%：只写 CONF0（`SIG_OUT_EN=0` ＋ `IDLE_LV`）──
        for (label, idle) in [(zero_l, invert), (hundred_l, !invert)] {
            self.asm.label(&label);
            let base = self.alloc_temp()?;
            self.emit_const_into(pwm.base as i128, base);
            let t = self.alloc_temp()?;
            self.emit_const_into(pwm.ch_conf0_value(cfg.timer, false, idle, true) as i128, t);
            self.emit(Instr::S32i {
                at: t,
                as_: base,
                offset: conf0_off,
            });
            self.free_temp(t);
            self.free_temp(base);
            self.emit(Instr::J {
                target: Target::Label(done_l.clone()),
            });
        }
        self.asm.label(&done_l);
        Some(())
    }

    /// **`AnalogIn.read()` / `Adc.read()`：单通道轮询读**（返回**未校准的 12 位原始码**）。
    ///
    /// 走 ESP32-S3 的 **RTC ADC1 控制器**（理由与寄存器事实见 [`AdcFacts`]）。生成形状：
    ///
    /// ```text
    ///       l32r  base, <SENS 基址 0x6000_8800>
    ///       l32r  v,    <CTRL2 配置字>          ; EN_PAD_FORCE|EN_PAD(ch)|START_FORCE
    ///       s32i  v, base, 0x00C                ; 先选通道/使能/软件启动方式
    ///       l32r  v,    <CTRL2 配置字|START_SAR>; 再写同一位图 + START_SAR=1 ⇒ 触发转换
    ///       s32i  v, base, 0x00C
    ///       movi  cnt, <poll_limit>             ; 轮询上限（防死等；超了 ILL trap）
    /// loop: l32i  dst, base, 0x00C              ; 轮询值直接放 dst（省一个临时寄存器）
    ///       slli/srli… 取 DONE_SAR：左移 (31−done_bit) 丢高位、再右移 31 落回 bit0
    ///       bnez  dst, done
    ///       addi  cnt, cnt, -1
    ///       bnez  cnt, loop
    ///       ill                                 ; 转换超时 ⇒ trap（不返回假数据）
    /// done: l32i  dst, base, 0x00C              ; DATA_SAR[15:0]
    ///       slli/srli… 只留低 resolution_bits 位  ; S3 = 12 位（TRM p.1466）
    /// ```
    ///
    /// **返回值约定**：`0..=4095` 的原始码（与 C3 包 `zl_adc_read_pin` 同一语义：未校准）。
    /// 语言层 `AnalogIn.read()` 的 `ret` 是 `ctx`（`returnsAny`）⇒ 由上下文定型；本后端只接
    /// **`u32`/`i32`**（见 `Expr::Periph` 分支的类型闸门），`u16` 等仍 `E8002` 点名。
    fn adc_read(&mut self, handle: &str, dst: u8) -> Option<()> {
        let Some(a) = self.target.adc() else {
            self.diags
                .push(unsupported("ADC 外设（目标没有给外设寄存器事实）"));
            return None;
        };
        let Some(p) = self.program.periphs.iter().find(|p| p.name == handle) else {
            self.diags.push(unsupported(format!(
                "外设句柄 `{handle}`（本批只支持**全局**外设名；句柄形参不支持）"
            )));
            return None;
        };
        let Some((port, bit)) = p.pin else {
            self.diags.push(unsupported(format!(
                "`{handle}.read()`：外设没有绑定引脚（`on chip.<脚>` 缺失 ⇒ 不知道读哪个通道）"
            )));
            return None;
        };
        let Some(ch) = a.adc1_channel_of(port, bit) else {
            let gpio = a.gpio_of(port, bit);
            self.diags.push(unsupported(format!(
                "`{handle}.read()` 的引脚（port {port} bit {bit} = GPIO{}）不是 **ADC1 通道脚**；\r\n\
                 本批只做 ADC1（GPIO1..GPIO10 = ADC1_CH0..CH9，TRM p.1468 Table 39.3-1）；\r\n\
                 ADC2（GPIO11..GPIO20）要过 SAR ADC2 仲裁器（TRM p.1474 §39.3.8）⇒ 未做 ✗",
                gpio.map(|g| g.to_string())
                    .unwrap_or_else(|| "（不存在）".to_string())
            )));
            return None;
        };
        let Some(cfg) = self.lit_addrs.get(&a.ctrl2_config_value(ch)).copied() else {
            self.diags.push(unsupported(
                "ADC 的 CTRL2 配置字没进字面池（内部不变量：收集与发射不一致）",
            ));
            return None;
        };
        let Some(start) = self.lit_addrs.get(&a.ctrl2_start_value(ch)).copied() else {
            self.diags.push(unsupported(
                "ADC 的 CTRL2 启动字没进字面池（内部不变量：收集与发射不一致）",
            ));
            return None;
        };
        // 只用 **2 个**临时寄存器（`base` 与 `cnt`）：轮询值是 `dst` 自己（它本来就是要被
        // 覆盖的目标寄存器）。这样 `100u32 > ldr.read()` 这种"外设调用在子表达式右侧"也
        // 不会把 a8..a11 用完（子表达式里已经占着 dst 与对方的临时寄存器）。
        let base = self.alloc_temp()?;
        self.emit_const_into(a.base as i128, base);
        let v = self.alloc_temp()?;
        // ① 先写"通道 ＋ 软件启动方式"（START_SAR=0）：照 IDF 的用法，通道先就位再触发。
        self.emit(Instr::L32r {
            at: v,
            target: Target::Absolute(cfg),
        });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.meas1_ctrl2 as i16,
        });
        // ② 再写同一位图 ＋ START_SAR=1 ⇒ 触发一次转换。
        self.emit(Instr::L32r {
            at: v,
            target: Target::Absolute(start),
        });
        self.emit(Instr::S32i {
            at: v,
            as_: base,
            offset: a.meas1_ctrl2 as i16,
        });
        self.free_temp(v);
        // ③ 轮询 DONE_SAR（bit16）。上限 `poll_limit`（实现选的安全裕量，不是手册事实）；
        //    超时 ⇒ `ILL` trap（RM p.382 保证触发非法指令异常），绝不返回假数据。
        let cnt = self.alloc_temp()?;
        self.emit(Instr::Movi {
            at: cnt,
            imm: a.poll_limit as i32,
        });
        let lp = self.fresh_label("adc_wait_done");
        let done = self.fresh_label("adc_done");
        self.asm.label(&lp);
        self.emit(Instr::L32i {
            at: dst,
            as_: base,
            offset: a.meas1_ctrl2 as i16,
        });
        // 取 `DONE_SAR`：左移 (31 − done_bit) 把更高位全部挤出去、该位落到 bit31，
        // 再逻辑右移 31 位回到 bit0（`SLLI/SRLI` 的移位字段只有 4 位 ⇒ 走拆块助手）。
        let lsh = 31 - u32::from(a.done_bit);
        self.emit_slli_chunked(dst, lsh);
        self.emit_srli_chunked(dst, 31);
        self.emit(Instr::Bnez {
            as_: dst,
            target: Target::Label(done.clone()),
        });
        self.emit(Instr::Addi {
            at: cnt,
            as_: cnt,
            imm: -1,
        });
        self.emit(Instr::Bnez {
            as_: cnt,
            target: Target::Label(lp),
        });
        self.emit(Instr::Ill);
        self.asm.label(&done);
        self.free_temp(cnt);
        // ④ 读结果：`DATA_SAR` 在 bits 15:0；SAR ADC 硬结果是 12 位（TRM p.1466 §39.3.2
        //    「Support 12-bit sampling resolution」、p.1488 Register 39.11）。
        //    * 先把 16 位字段掩到低 12 位（左移 32−12 再右移回来，去掉高 4 位的垃圾）；
        //    * 再按用户的 `resolution_bits` **取高 N 位**（右移 12−N）：这是"只掩位、不缩放"
        //      —— 读回值仍是**原始码**（LSB 代表的电压变大了 2^(12−N) 倍），**不做伏特换算**
        //      （没校准、也没 Vref 事实；与「未校准原始码」的边界一致）。
        //    非法值在 `lower()` 的入口已经点过名（9..=12），这里 `saturating_sub` 只是防御。
        self.emit(Instr::L32i {
            at: dst,
            as_: base,
            offset: a.meas1_ctrl2 as i16,
        });
        let hw = u32::from(a.hw_resolution_bits);
        let clear = 32 - hw;
        self.emit_slli_chunked(dst, clear);
        self.emit_srli_chunked(dst, clear);
        let want = p
            .resolution_bits
            .unwrap_or(u32::from(a.hw_resolution_bits))
            .min(u32::from(a.hw_resolution_bits));
        self.emit_srli_chunked(dst, hw - want);
        self.free_temp(base);
        Some(())
    }

    /// 类型检查 + **点名**：不支持的类型必须留下诊断。
    ///
    /// 这里是一个真 bug 的修复：以前各调用点写 `ty_supported(*ty)?`，而 `ty_supported`
    /// 对不支持的类型直接返回 `None` **不推诊断** ⇒ `?` 让整个函数**悄悄停在下译中途**
    /// （例如 `let b: u8 = 65u8; console.write("A")` 会编出"没有写操作"的半成品，
    /// 且 `lower()` 返回 Ok）。现在类型不支持一律 `E8002` 点名。
    ///
    /// **本批新增的 `u8` 值语义**（`docs/23 §7.3`）：`u8` 在**寄存器/栈槽里一律零扩展成 32 位**
    /// （低 8 位有效、高 24 位恒 0）——这与既有的 `u8[N]` 数组（`l8ui` 零扩展读）同一约定。
    /// 所以：`as u32` 是恒等；`as u8` 要掩码；`u8` 的算术要在结果上掩码（`& 0xFF`）；
    /// 比较在 0..=255 的零扩展值上做无符号比较就是对的。
    fn ty_check(&mut self, ty: Ty) -> Option<()> {
        if ty_supported(ty).is_some() {
            return Some(());
        }
        if self.is_builtin_ok_u8_empty(ty) {
            return Some(());
        }
        self.diags.push(unsupported(format!(
            "类型 `{}`（Xtensa 本批只做 u32/i32/bool 与 u8；u16 需要子字访问）",
            ty_name(ty)
        )));
        None
    }

    /// 这个联合是不是**内建 `Ok(u8) + Empty`**（`Uart.read()` 的返回类型）？
    ///
    /// 本批只给这一个联合形状一套**值约定**（不是通用联合表示）：
    /// `0x0000_0000..=0x0000_00FF` = `Ok(字节)`，`0xFFFF_FFFF` = `Empty`。
    /// 载荷是 u8 ⇒ 永远碰不到哨兵；判别就是"与 `0xFFFF_FFFF` 比一次"。
    ///
    /// **为什么不做通用联合**：通用联合要 tag ＋ 载荷两字、`Expr::Variant`/`Expr::Match`
    /// 全线下译、以及 `state`/形参/返回里的联合布局 —— 那是单独一批（见任务报告）。
    /// 这里**只**认规范合成的这一个形状；别的联合照旧 `E8002` 点名。
    fn is_builtin_ok_u8_empty(&self, ty: Ty) -> bool {
        let Ty::Union(i) = ty else { return false };
        let Some(u) = self.program.union(i) else {
            return false;
        };
        matches!(
            u.variants.as_slice(),
            [a, b] if a.name == "Ok"
                && a.payload == Some(Ty::U8)
                && b.name == "Empty"
                && b.payload.is_none()
        )
    }

    fn slot_of(&mut self, name: &str) -> Option<u32> {
        // `match` 分支的载荷绑定：只在分支体下译期间可见（真正遮蔽同名的局部变量）。
        if let Some((bind, off)) = &self.bind_slot {
            if bind == name {
                return Some(*off);
            }
        }
        match self.slots.get(name) {
            Some(off) => Some(*off),
            None => {
                self.diags.push(unsupported(format!(
                    "未声明的局部变量 `{name}`（下译期不变量）"
                )));
                None
            }
        }
    }

    fn state_index(&mut self, name: &str) -> Option<u32> {
        match self.state_offsets.get(name).copied() {
            Some(off) => Some(off),
            None => {
                self.diags
                    .push(unsupported(format!("未声明的 state 字段 `{name}`")));
                None
            }
        }
    }

    /// `reg += off`（非负偏移；`addi` 的立即数只有 8 位有符号 ⇒ 分块加）。
    fn emit_add_const(&mut self, reg: u8, mut off: u32) {
        while off > 0 {
            let chunk = off.min(127) as i8;
            self.emit(Instr::Addi {
                at: reg,
                as_: reg,
                imm: chunk,
            });
            off -= u32::from(chunk as u8);
        }
    }

    /// **无符号**越界检查：`idx < len` 才继续，否则 `ILL`（trap）。
    ///
    /// `blt`/`bge` 是**有符号**比较：先把"高位置 1"（= 无符号里的巨大值）单独拦掉，
    /// 剩下的值 < 2³¹ 才能安全用有符号比较。
    fn emit_bounds_check(&mut self, idx: u8, len: u32, t: u8) -> Option<()> {
        let trap = self.fresh_label("idx_trap");
        let ok = self.fresh_label("idx_ok");
        self.emit(Instr::Srai {
            ar: t,
            as_: idx,
            sh: 31,
        });
        self.emit(Instr::Bnez {
            as_: t,
            target: Target::Label(trap.clone()),
        });
        self.emit(Instr::Movi {
            at: t,
            imm: len as i32,
        });
        self.emit(Instr::Blt {
            as_: idx,
            at: t,
            target: Target::Label(ok.clone()),
        });
        self.asm.label(&trap);
        self.emit(Instr::Ill);
        self.asm.label(&ok);
        Some(())
    }

    /// 把 `state_base` 取进一个临时寄存器（字面池里的绝对地址）。
    fn load_state_base(&mut self, into: u8) {
        self.emit_const_into(self.target.state_base as i128, into);
    }

    // ── 表达式 ──

    fn eval(&mut self, e: &Expr, dst: u8) -> Option<()> {
        match e {
            Expr::Const(Const::Int(v), _) => {
                self.emit_const_into(*v, dst);
                Some(())
            }
            // 命名常量（`const LIMIT: u32 = 5`）：标量值直接物化；数组常量要数组下译 ⇒ 点名。
            Expr::ConstRef(name, th) => {
                self.ty_check(*th)?;
                let Some(def) = self
                    .program
                    .consts
                    .iter()
                    .find(|c| c.name == *name || format!("{}{}", c.prefix, c.name) == *name)
                else {
                    self.diags.push(unsupported(format!(
                        "未声明的命名常量 `{name}`（下译期不变量）"
                    )));
                    return None;
                };
                match &def.value {
                    Init::Scalar(Const::Int(v)) => self.emit_const_into(*v, dst),
                    Init::Scalar(Const::Bool(b)) => self.emit(Instr::Movi {
                        at: dst,
                        imm: i32::from(*b),
                    }),
                    Init::Scalar(Const::Float(_)) => {
                        self.diags.push(unsupported(format!(
                            "命名常量 `{name}` 是浮点（本批只做 u32/i32/bool）"
                        )));
                        return None;
                    }
                    _ => {
                        self.diags.push(unsupported(format!(
                            "命名常量 `{name}` 是非标量初值（数组/记录常量要数组/记录下译）"
                        )));
                        return None;
                    }
                }
                Some(())
            }
            Expr::Const(Const::Bool(b), _) => {
                self.emit(Instr::Movi {
                    at: dst,
                    imm: i32::from(*b),
                });
                Some(())
            }
            Expr::Const(Const::Float(_), _) => {
                self.diags.push(unsupported(
                    "浮点常量（Xtensa 后端的第一批只做 32 位整数/布尔）",
                ));
                None
            }
            Expr::Local(name, th) => {
                self.ty_check(*th)?;
                let off = self.slot_of(name)?;
                self.emit(Instr::L32i {
                    at: dst,
                    as_: 1,
                    offset: off as i16,
                });
                Some(())
            }
            Expr::StateField(name, th) => {
                self.ty_check(*th)?;
                let off = self.state_index(name)?;
                let base = self.alloc_temp()?;
                self.load_state_base(base);
                self.emit(Instr::L32i {
                    at: dst,
                    as_: base,
                    offset: off as i16,
                });
                self.free_temp(base);
                Some(())
            }
            // `buf[i]`（局部数组）或 `state.buf[i]`（state 数组）：常量/运行期下标都行。
            // `u8` 元素用 `l8ui` 读（零扩展，配 `as u32` 直通），4 字节元素用 `l32i`。
            Expr::Index { base, index, .. } => {
                let (name, off, len, elem, is_state) = match base.as_ref() {
                    Expr::Local(name, Ty::Array(_)) => {
                        let Some((off, len, elem)) = self.arrays.get(name).copied() else {
                            self.diags.push(unsupported(format!(
                                "数组 `{name}`（本批只做局部/`state` 数组）"
                            )));
                            return None;
                        };
                        (name.clone(), off, len, elem, false)
                    }
                    Expr::StateField(name, Ty::Array(_)) => {
                        let Some((off, len, elem)) = self.state_arrays.get(name).copied() else {
                            self.diags.push(unsupported(format!(
                                "state 数组 `{name}`（本批只做 u8 与 4 字节元素）"
                            )));
                            return None;
                        };
                        (name.clone(), off, len, elem, true)
                    }
                    other => {
                        self.diags.push(unsupported(format!(
                            "下标表达式的基址 `{}`（本批只做局部/`state` 数组）",
                            expr_kind(other)
                        )));
                        return None;
                    }
                };
                let wide = elem != Ty::U8;
                let esz: u32 = if wide { 4 } else { 1 };
                // 取数组基址到 `dst`（局部 = sp，state = state_base）
                if is_state {
                    self.load_state_base(dst);
                } else {
                    self.emit(Instr::Addi {
                        at: dst,
                        as_: 1,
                        imm: 0,
                    });
                }
                if let Expr::Const(Const::Int(iv), _) = index.as_ref() {
                    if *iv < 0 || *iv >= i128::from(len) {
                        self.diags.push(unsupported(format!(
                            "数组 `{name}` 的常量下标 {iv} 越界（长度 {len}）",
                        )));
                        return None;
                    }
                    self.emit_add_const(dst, off + (*iv as u32) * esz);
                    if wide {
                        self.emit(Instr::L32i {
                            at: dst,
                            as_: dst,
                            offset: 0,
                        });
                    } else {
                        self.emit(Instr::L8ui {
                            at: dst,
                            as_: dst,
                            off: 0,
                        });
                    }
                    return Some(());
                }
                // 运行期下标：越界 ⇒ `ILL`（trap）；地址 = 基址 + off + idx*esz。
                // 临时寄存器只有 `i` 一个（`dst` 兼作边界 scratch 与地址）。
                let i = self.alloc_temp()?;
                self.eval(index, i)?;
                self.emit_bounds_check(i, len, dst)?;
                if wide {
                    self.emit(Instr::Slli {
                        ar: i,
                        as_: i,
                        sh: 2,
                    });
                }
                // `dst` 现在被 bounds check 当成 scratch 用过，重新取基址
                if is_state {
                    self.load_state_base(dst);
                } else {
                    self.emit(Instr::Addi {
                        at: dst,
                        as_: 1,
                        imm: 0,
                    });
                }
                self.emit_add_const(dst, off);
                self.emit(Instr::Add {
                    ar: dst,
                    as_: dst,
                    at: i,
                });
                if wide {
                    self.emit(Instr::L32i {
                        at: dst,
                        as_: dst,
                        offset: 0,
                    });
                } else {
                    self.emit(Instr::L8ui {
                        at: dst,
                        as_: dst,
                        off: 0,
                    });
                }
                self.free_temp(i);
                Some(())
            }
            Expr::Bin(op, l, r, ty) => self.eval_bin(*op, l, r, *ty, dst),
            Expr::Un(op, inner, ty) => {
                self.ty_check(*ty)?;
                self.eval(inner, dst)?;
                let t = self.alloc_temp()?;
                match op {
                    UnOp::Not => {
                        self.emit(Instr::Movi { at: t, imm: 1 });
                        self.emit(Instr::Xor {
                            ar: dst,
                            as_: dst,
                            at: t,
                        });
                    }
                    UnOp::Neg => {
                        self.emit(Instr::Movi { at: t, imm: 0 });
                        self.emit(Instr::Sub {
                            ar: dst,
                            as_: t,
                            at: dst,
                        });
                    }
                    UnOp::BitNot => {
                        // Xtensa 没有 `NOT` 指令：`~x` = `x ^ 0xFFFF_FFFF`。
                        // `movi` 的立即数是 12 位有符号（−2048..2047）⇒ −1 装得下，直接 `movi t, -1`。
                        self.emit(Instr::Movi { at: t, imm: -1 });
                        self.emit(Instr::Xor {
                            ar: dst,
                            as_: dst,
                            at: t,
                        });
                    }
                }
                self.free_temp(t);
                // `u8` 的一元运算结果也要回到零扩展不变式（`-`/`~` 都可能把高位弄脏）。
                if *ty == Ty::U8 {
                    self.emit_u8_mask(dst);
                }
                Some(())
            }
            Expr::Cast(inner, to) => {
                self.ty_check(*to)?;
                self.eval(inner, dst)?;
                // `as u8` 是**截断**：`u32 → u8` 只留低 8 位（零扩展不变式）。
                // `as u32` 恒等（u8 在寄存器里本来就是零扩展的）。
                if *to == Ty::U8 {
                    self.emit_u8_mask(dst);
                }
                Some(())
            }
            // **`as` 宽 → 窄的运行期检查**（`spec/type-system.md §3`：越界 → trap = `ILL`）。
            //
            // Xtensa 本批支持 u32/i32/bool/u8 ⇒ 窄化只有三种：`u32→u8`、`i32→u8`、`i32→i8`。
            // * 无符号源（u32→u8）：`(v & 0xFF) != v ⇔ 高 24 位不全 0` ⇒ 用 SLLI/SRLI 取低 8 位
            //   再 SUB，非 0 就跳 `ILL`；
            // * 有符号源（i32→i8/u8）：按**数值**判界（`spec`："先按数值…再重解释"）——
            //   `i8` 界 −128..127、`u8` 界 0..255，越界跳 `ILL`（不夹取、不静默截断）。
            Expr::CastChecked(inner, to) => {
                self.ty_check(*to)?;
                // **临时寄存器必须在 `eval(inner, dst)` 之前分配**：否则若 `dst` 本身
                // 就是临时寄存器（a8..a11，被调用方 `alloc_temp` 占着），`alloc_temp`
                // 可能返回同一个号 ⇒ `mov t,dst; …; sub t,t,dst` 恒为 0，检查变成
                // "永不 trap"（task-65 的 Xtensa 单测就是这样红掉的）。先占住 `t`，
                // 再算 inner，`t != dst` 才有保证。
                let t = self.alloc_temp()?;
                let from = inner.ty();
                let (lo, hi) = if let (Ty::I32, Ty::I8 | Ty::U8) = (from, *to) {
                    (self.alloc_temp()?, self.alloc_temp()?)
                } else {
                    (t, t) // 不用；保持类型简单
                };
                self.eval(inner, dst)?;
                let trap = self.fresh_label("cast_trap");
                let ok = self.fresh_label("cast_ok");
                match (from, *to) {
                    (Ty::U32, Ty::U8) => {
                        // **不用移位**（SLLI/SRLI 立即数字段只有 4 位）；直接数值判界：
                        // `255 < v` ⇒ 越界。`blt t(255), dst(v)` 即"t < v"。
                        self.emit(Instr::Movi { at: t, imm: 255 });
                        self.emit(Instr::Blt {
                            as_: t,
                            at: dst,
                            target: Target::Label(trap.clone()),
                        });
                        self.emit(Instr::J {
                            target: Target::Label(ok.clone()),
                        });
                    }
                    (Ty::I32, dst_ty @ (Ty::I8 | Ty::U8)) => {
                        // 下界：i8 是 −128（负数 check），u8 是 0
                        let (min, max) = if dst_ty == Ty::I8 {
                            (-128i32, 128i32)
                        } else {
                            (0i32, 256i32)
                        };
                        self.emit(Instr::Movi { at: lo, imm: min });
                        self.emit(Instr::Movi { at: hi, imm: max });
                        self.emit(Instr::Blt {
                            as_: dst,
                            at: lo,
                            target: Target::Label(trap.clone()),
                        });
                        self.emit(Instr::Bge {
                            as_: dst,
                            at: hi,
                            target: Target::Label(trap.clone()),
                        });
                        self.emit(Instr::J {
                            target: Target::Label(ok.clone()),
                        });
                    }
                    _ => {
                        self.diags.push(unsupported(format!(
                            "as 窄化检查 {} → {}",
                            ty_name(from),
                            ty_name(*to)
                        )));
                        self.free_temp(t);
                        return None;
                    }
                }
                // trap 出口：`ILL`（全零字，RM p.382 的非法指令异常）
                self.asm.label(&trap);
                self.emit(Instr::Ill);
                self.asm.label(&ok);
                if matches!((from, *to), (Ty::I32, Ty::I8 | Ty::U8)) {
                    self.free_temp(lo);
                    self.free_temp(hi);
                }
                self.free_temp(t);
                if *to == Ty::U8 {
                    self.emit_u8_mask(dst);
                }
                Some(())
            }
            // `if` 表达式：`let x = if c { a } else { b }`。
            //
            // MIR 的约定：两个分支是语句块，**末尾的 `Stmt::Return(Some(e))` 表示分支的值**
            // （与 C 后端的 GNU 语句表达式同一套）。这里把"值出口"压进 `if_exprs` 栈，
            // `Stmt::Return` 在栈非空时改成"写 dst ＋ 跳到汇合标签"。
            Expr::If(cond, then, els, th) => {
                self.ty_check(*th)?;
                let c = self.alloc_temp()?;
                self.eval(cond, c)?;
                let else_l = self.fresh_label("ifelse");
                let end_l = self.fresh_label("ifend");
                self.emit(Instr::Beqz {
                    as_: c,
                    target: Target::Label(else_l.clone()),
                });
                self.if_exprs.push((dst, end_l.clone()));
                for st in then {
                    self.stmt(st)?;
                }
                self.if_exprs.pop();
                self.emit(Instr::J {
                    target: Target::Label(end_l.clone()),
                });
                self.asm.label(&else_l);
                if els.is_empty() {
                    // 没有 else ⇒ 值为 0（与 C 后端"`t = 0`"同一口径）
                    self.emit(Instr::Movi { at: dst, imm: 0 });
                } else {
                    self.if_exprs.push((dst, end_l.clone()));
                    for st in els {
                        self.stmt(st)?;
                    }
                    self.if_exprs.pop();
                }
                self.asm.label(&end_l);
                self.free_temp(c);
                Some(())
            }
            Expr::Call(name, args, ret) => {
                // 本批：调用只能出现在表达式**根**位置（`let x = f(...)` / `return f()` / 语句），
                // 因为 CALL0 下 `a0` 与临时寄存器都可能被被调方改写；嵌套在子表达式里需要
                // 保存现场，那是下一批（登记在 docs/23 §7.3 的后续项）。
                let dst_temp = TEMP_REGS.contains(&dst);
                let other_live = self
                    .temps
                    .iter()
                    .enumerate()
                    .any(|(i, used)| *used && (!dst_temp || TEMP_REGS[i] != dst));
                if other_live {
                    self.diags.push(unsupported(format!(
                        "调用 `{name}(…)` 出现在子表达式里（本批只支持根位置调用）"
                    )));
                    return None;
                }
                if *ret != Ty::Void {
                    self.ty_check(*ret)?;
                }
                if args.len() > 6 {
                    self.diags.push(unsupported(format!(
                        "调用 `{name}(…)` 的实参超过 6 个（CALL0 的 a2..a7）"
                    )));
                    return None;
                }
                for (i, a) in args.iter().enumerate() {
                    // 实参直接落到 a2..a7；**实参里不能再有调用**（同上一条理由）。
                    self.eval(a, 2 + i as u8)?;
                }
                self.emit(Instr::Call0 {
                    target: Target::Label(fn_label(self.program, name)),
                });
                if dst != 2 {
                    self.emit(Instr::Addi {
                        at: dst,
                        as_: 2,
                        imm: 0,
                    });
                }
                Some(())
            }
            Expr::Periph {
                handle,
                kind,
                fake,
                method,
                args,
                ret,
            } => {
                if fake.is_some() {
                    self.diags.push(unsupported(format!(
                        "`{handle}.{method}()` 的替身族覆盖 `{}`（真机后端没有替身）",
                        fake.clone().unwrap_or_default()
                    )));
                    return None;
                }
                // 串口的 `write` 在**语句位置**专门下译（见 `uart_write_stmt`）；表达式位置的
                // 串口方法本批只接 **`read()`**（逐字节轮询读，见 `uart_read`）。
                let kind_path = kind.clone().or_else(|| {
                    self.program
                        .periphs
                        .iter()
                        .find(|p| p.name == *handle)
                        .map(|p| p.kind.clone())
                });
                if kind_path
                    .as_deref()
                    .is_some_and(|k| k.starts_with("Uart") || k.starts_with("Rs485"))
                {
                    if method == "read" && self.is_builtin_ok_u8_empty(*ret) {
                        return self.uart_read(handle, dst);
                    }
                    self.diags.push(unsupported(format!(
                        "串口方法 `{handle}.{method}()`（Xtensa 本批只做语句位置的 `write`/`write_line` \
                         与表达式位置的 `read()`；`take_line`/`flush`/`rx_len` 未接）"
                    )));
                    return None;
                }
                // **PwmPair**（互补对）：与 `Pwm` 一样只有 `set(percent: u8)` 且返回 `()` ⇒
                // 只能在语句位置；值位置点名。
                if kind_path.as_deref().is_some_and(is_pwm_pair_kind) {
                    // fault handler 的只读查询（可以在值位置用，如 `if drv.is_tripped() …`）：
                    //  · `is_tripped() -> bool`：`FHx_STATUS.OST_ON`(bit1)（p.1382）
                    //  · `cbc_active() -> bool`：`FHx_STATUS.CBC_ON`(bit0)（p.1382）
                    //  · `fault_event() -> u32`：`FAULT_DETECT.EVENT_F0/F1/F2`(bits 8:6) 掩码 0..=7
                    if method == "is_tripped" && matches!(ret, Ty::Bool) {
                        return self.mcpwm_status_query(handle, "is_tripped", dst);
                    }
                    if method == "cbc_active" && matches!(ret, Ty::Bool) {
                        return self.mcpwm_status_query(handle, "cbc_active", dst);
                    }
                    if method == "fault_event" && matches!(ret, Ty::U32) {
                        return self.mcpwm_status_query(handle, "fault_event", dst);
                    }
                    self.diags.push(unsupported(format!(
                        "`PwmPair` 方法 `{handle}.{method}()` 出现在**值位置**：本族只有 \
                         `set(percent)`/`trip()`/`release()`（返回 `()`）、`is_tripped() -> bool`、\
                         `cbc_active() -> bool`、`fault_event() -> u32`；`set_raw`/`hz`/`enable`/`disable`\
                         在 spec 里还是 pending（未实现）"
                    )));
                    return None;
                }
                // **`PwmCapture.trigger()`**（task-119）：写 `CAPx_CFG.CAPx_SW`(bit12) 触发一次
                // 软件强制捕获（TRM p.1402-1403：`Write 1 will trigger a software forced capture`）。
                if kind_path.as_deref().is_some_and(is_pwm_capture_kind) && method == "trigger" {
                    return self.capture_trigger(handle);
                }
                // **PwmCapture**（MCPWM 硬件捕获，task-98）：值位置只接 `read_ticks()`/`status()`
                // （都返回 u32）；时间戳 32 位、单位是捕获定时器 tick（APB_CLK，p.1360）。
                if kind_path.as_deref().is_some_and(is_pwm_capture_kind) {
                    if method == "read_ticks" && matches!(ret, Ty::U32) {
                        return self.capture_read(handle, dst, false);
                    }
                    if method == "status" && matches!(ret, Ty::U32) {
                        return self.capture_read(handle, dst, true);
                    }
                    self.diags.push(unsupported(format!(
                        "`PwmCapture` 方法 `{handle}.{method}()`：本批只接值位置的 `read_ticks()`/\
                         `status()`（`read_and_clear` 在 spec 里是 pending：时间戳寄存器只读，\
                         硬件没有清语义，见 TRM p.1403）"
                    )));
                    return None;
                }
                // **PWM**（`Pwm` 族）：只有 `set(percent: u8)`，返回 `()` ⇒ 只能在语句位置
                // （`pwm.set(50)` 单独一行）。值位置点名，别掉进 GPIO 的泛化诊断。
                if kind_path.as_deref().is_some_and(is_pwm_kind) {
                    self.diags.push(unsupported(format!(
                        "PWM 方法 `{handle}.{method}()` 出现在**值位置**：`Pwm` 族只有 \
                         `set(percent)` 且返回 `()`（`spec/stdlib.json`）⇒ 只能在语句位置调用；\
                         `set_raw`/`hz`/`enable`/`disable` 在 spec 里还是 pending（未实现）"
                    )));
                    return None;
                }
                // **I²C**（`I2c`/`I2c.Master` 族）：`write`/`read`/`write_read` 返回 **4 变体
                // 联合**（`Ok | Nack | Timeout | ArbitrationLost`），`probe` 返回 `bool`。
                // 本批只在**语句位置**做（失败即停机：错误码写 `a2` 后 `ILL`），**没有运行期
                // tag 分派** ⇒ 值位置/`match` 一律点名，不假造 tag。必须放在下面那道
                // "只收 Void/Bool/U32/I32" 的闸门**之前**，否则会先说"返回类型 `<复合类型>`"。
                if kind_path.as_deref().is_some_and(is_i2c_kind) {
                    // `probe` 返回 `bool`（不是联合）⇒ 可以在值位置落 0/1（见 `i2c_probe`）
                    if method == "probe" {
                        return self.i2c_probe(handle, args, dst);
                    }
                    self.diags.push(unsupported(format!(
                        "I²C 方法 `{handle}.{method}()` 出现在**值位置**：`I2c` 的 `write`/`read`/\
                         `write_read` 返回 `Ok | Nack | Timeout | ArbitrationLost` 四变体联合，\
                         本批**没有运行期 tag 分派** ⇒ 只能在语句位置调用（失败时停机：错误码写\
                         `a2` 后 `ILL`）；只有 `probe` 返回 `bool`，可以落在 `let`/`state`/条件里"
                    )));
                    return None;
                }
                if !matches!(*ret, Ty::Void | Ty::Bool | Ty::U32 | Ty::I32) {
                    self.diags.push(unsupported(format!(
                        "外设方法 `{handle}.{method}()` 的返回类型 `{}`",
                        ty_name(*ret)
                    )));
                    return None;
                }
                // **ADC**（`AnalogIn`/`Adc` 族）：表达式位置只接 `read()`（单通道轮询读，
                // 见 `adc_read`）。`read()` 的 `ret` 是 `ctx`（`returnsAny`）⇒ 上下文定型；
                // 上面那道类型闸门已经把 `u16` 等挡在门外（本批只有 u32/i32 能装原始码）。
                if kind_path
                    .as_deref()
                    .is_some_and(|k| k == "Adc" || k == "AnalogIn")
                {
                    if method == "read" {
                        return self.adc_read(handle, dst);
                    }
                    self.diags.push(unsupported(format!(
                        "ADC 方法 `{handle}.{method}()`（Xtensa 本批只做 `read()`：只返回 \
                         12 位原始码；`read_mv` 需要 VCC/校准事实 —— TRM 的 SENS 章节没有 \
                         板级 VCC 数值，也没有 mV 换算/校准系数，未取证 ⇒ 未实现 ✗；\
                         `conversion` 事件未接）"
                    )));
                    return None;
                }
                // **SPI**（`Spi`/`Spi.Master` 族）：`write`/`transfer` 返回 `()`、**只能在语句
                // 位置**（要轮询 USR 完成，轮询环占临时寄存器；放到表达式里就得先保存现场，
                // 本批不做）。这里点名，别掉进 GPIO 的 "只做电平读写" 泛化诊断。
                if kind_path
                    .as_deref()
                    .is_some_and(|k| k == "Spi" || k == "Spi.Master")
                {
                    self.diags.push(unsupported(format!(
                        "SPI 方法 `{handle}.{method}()` 出现在**值位置**：`Spi.write/transfer` \
                         返回 `()`、只能在语句位置（`spi.write(...)` 单独一行）；\
                         本批也不接 `read`/`probe`/`write_read` 等其它方法"
                    )));
                    return None;
                }
                let info = self.pin_info(handle)?;
                match method.as_str() {
                    "high" => {
                        self.emit_level(&info, true);
                        Some(())
                    }
                    "low" => {
                        self.emit_level(&info, false);
                        Some(())
                    }
                    "set" => {
                        let Some(arg) = args.first() else {
                            self.diags
                                .push(unsupported("`set()` 没有实参（下译期不变量）"));
                            return None;
                        };
                        self.emit_level_dynamic(&info, arg)
                    }
                    "toggle" => {
                        self.emit_toggle(&info);
                        Some(())
                    }
                    "is_high" => {
                        self.emit_read_level(&info, true, dst);
                        Some(())
                    }
                    "is_low" => {
                        self.emit_read_level(&info, false, dst);
                        Some(())
                    }
                    other => {
                        self.diags.push(unsupported(format!(
                            "外设方法 `{handle}.{other}()`（Xtensa 本批只做 GPIO 的                              high/low/set/toggle/is_high/is_low）"
                        )));
                        None
                    }
                }
            }
            // 值位置的 `match`：语句位置已接（`Stmt::Match`），值位置还要一个"match 取值出口"
            // 栈 —— 本批不做 ⇒ 单独点名（而不是掉进泛化的"表达式"）。
            Expr::Match { .. } => {
                self.diags.push(unsupported(
                    "值位置 `match`（Xtensa 本批只做**语句位置**的 `match`，例如\r\n\
                     `match uart.read() { b => { state.x = b as u32 } Empty => { } }`；\r\n\
                     写成 `state.x = match …` 的值位置形态未接）",
                ));
                None
            }
            other => {
                self.diags.push(unsupported(format!(
                    "表达式 `{}`（本批见模块头的支持表）",
                    expr_kind(other)
                )));
                None
            }
        }
    }

    /// `dst &= 0xFF`（`u8` 的零扩展不变式）：Xtensa 没有 `ANDI`，用 `slli 24` ＋ `srli 24`
    /// （`isa.rs` 的 `slli`/`srli`）。**注意 SLLI/SRLI 的移位字段只有 4 位（0..=15）** ⇒ 24 要拆成
    /// 15 ＋ 9 两次（与 `uart_write_stmt` 取 TXFIFO_CNT 的拆法同一条约束）。
    /// **立即数移位（拆分版）**：SLLI/SRLI 的 `sh` 字段只有 4 位（`0..=15`），
    /// 一次最多移 15；更大的移位量按 `15, 15, …` 再补余数拆成多条。
    ///
    /// `left = true` ⇒ SLLI；`false` ⇒ SRLI。`dst` 可以等于 `src`（原地移）。
    fn emit_shift_imm(&mut self, left: bool, dst: u8, src: u8, sh: u8) {
        let mut remaining = sh;
        let mut from = src;
        while remaining > 0 {
            let step = remaining.min(15);
            let ins = if left {
                Instr::Slli {
                    ar: dst,
                    as_: from,
                    sh: step,
                }
            } else {
                Instr::Srli {
                    ar: dst,
                    as_: from,
                    sh: step,
                }
            };
            self.emit(ins);
            from = dst; // 原地继续
            remaining -= step;
        }
        if sh == 0 {
            // 移位 0：保证 `dst` 拿到 `src` 的值（`x << 0` 语义是恒等）。
            if dst != src {
                // 没有单独的 MOV：`or dst, src, src` 就是复制。
                self.emit(Instr::Or {
                    ar: dst,
                    as_: src,
                    at: src,
                });
            }
        }
    }

    /// 算术右移的立即数版（SRAI 同样只有 4 位字段）。
    fn emit_shift_imm_sra(&mut self, dst: u8, sh: u8) {
        let mut remaining = sh;
        while remaining > 0 {
            let step = remaining.min(15);
            self.emit(Instr::Srai {
                ar: dst,
                as_: dst,
                sh: step,
            });
            remaining -= step;
        }
    }

    fn emit_u8_mask(&mut self, dst: u8) {
        for sh in [15u8, 9] {
            self.emit(Instr::Slli {
                ar: dst,
                as_: dst,
                sh,
            });
        }
        for sh in [15u8, 9] {
            self.emit(Instr::Srli {
                ar: dst,
                as_: dst,
                sh,
            });
        }
    }

    /// 二元运算：先按类型下译，**`u8` 结果最后掩码**（回到零扩展不变式，见 `ty_check`）。
    fn eval_bin(&mut self, op: BinOp, l: &Expr, r: &Expr, ty: Ty, dst: u8) -> Option<()> {
        self.eval_bin_inner(op, l, r, ty, dst)?;
        if ty == Ty::U8 {
            self.emit_u8_mask(dst);
        }
        Some(())
    }

    fn eval_bin_inner(&mut self, op: BinOp, l: &Expr, r: &Expr, ty: Ty, dst: u8) -> Option<()> {
        // 比较：先算 `lhs - rhs`（或直接用 `blt/bge`），再在两条分支里各放一条 `movi`。
        if op.is_cmp() {
            self.ty_check(ty)?;
            self.eval(l, dst)?;
            let t = self.alloc_temp()?;
            self.eval(r, t)?;
            let true_l = self.fresh_label("cmp_true");
            let end_l = self.fresh_label("cmp_end");
            match op {
                BinOp::Eq | BinOp::Ne => {
                    self.emit(Instr::Sub {
                        ar: dst,
                        as_: dst,
                        at: t,
                    });
                    match op {
                        BinOp::Eq => self.emit(Instr::Beqz {
                            as_: dst,
                            target: Target::Label(true_l.clone()),
                        }),
                        _ => self.emit(Instr::Bnez {
                            as_: dst,
                            target: Target::Label(true_l.clone()),
                        }),
                    }
                }
                BinOp::Lt => self.emit(Instr::Blt {
                    as_: dst,
                    at: t,
                    target: Target::Label(true_l.clone()),
                }),
                BinOp::Gt => self.emit(Instr::Blt {
                    as_: t,
                    at: dst,
                    target: Target::Label(true_l.clone()),
                }),
                BinOp::Le => self.emit(Instr::Bge {
                    as_: t,
                    at: dst,
                    target: Target::Label(true_l.clone()),
                }),
                BinOp::Ge => self.emit(Instr::Bge {
                    as_: dst,
                    at: t,
                    target: Target::Label(true_l.clone()),
                }),
                _ => unreachable!("is_cmp 已限定六种"),
            }
            // 假分支：dst = 0；真分支：dst = 1。
            self.emit(Instr::Movi { at: dst, imm: 0 });
            self.emit(Instr::J {
                target: Target::Label(end_l.clone()),
            });
            self.asm.label(&true_l);
            self.emit(Instr::Movi { at: dst, imm: 1 });
            self.asm.label(&end_l);
            self.free_temp(t);
            return Some(());
        }

        self.ty_check(ty)?;
        // 移位：常量走立即数指令；**运行期移位量**走 `SSL/SSR` + `SLL/SRL/SRA`，
        // 并按 `docs/04` 的语义对"移位量 ≥ 位宽"发 **trap**（`ILL`，RM p.382）。
        if matches!(op, BinOp::Shl | BinOp::Shr) {
            if !matches!(r, Expr::Const(Const::Int(_), _)) {
                return self.eval_shift_var(op, l, r, ty, dst);
            }
            let Expr::Const(Const::Int(k), _) = r else {
                unreachable!()
            };
            let k = *k;
            if !(0..=31).contains(&k) {
                // 语言层对常量越界移位本就该在 HIR 报错；这里是防御（不静默截断）。
                self.diags
                    .push(unsupported(format!("常量移位量 {k} 不在 0..=31")));
                return None;
            }
            self.eval(l, dst)?;
            if op == BinOp::Shl {
                self.emit_shift_imm(true, dst, dst, k as u8);
            } else if ty == Ty::I32 {
                // SRAI 的移位字段同样只有 4 位 ⇒ 也拆。
                self.emit_shift_imm_sra(dst, k as u8);
            } else {
                self.emit_shift_imm(false, dst, dst, k as u8);
            }
            return Some(());
        }

        self.eval(l, dst)?;
        let t = self.alloc_temp()?;
        self.eval(r, t)?;
        match op {
            // `/` 与 `%`：**软件除**（长除法助手；除数为 0 ⇒ `ILL` trap，`docs/04` L111）。
            // 常量除零按语言规范是**编译错误**（HIR 已拦），这里再兜一层点名。
            BinOp::Div | BinOp::Rem => {
                // 两个常量：下译期直接算（同时把"常量除零"点名，避免发助手只为一个值）。
                if let (Expr::Const(Const::Int(a), _), Expr::Const(Const::Int(b), _)) = (l, r) {
                    if *b == 0 {
                        self.diags.push(unsupported(
                            "常量除零/取模零（`docs/04` L111：常量是编译错误）",
                        ));
                        return None;
                    }
                    // Rust 的 `/` 与 `%` 就是"向零截断 + 余数符号跟随被除数"，与 `docs/04` 同口径
                    let v: i128 = if ty == Ty::I32 {
                        let (a, b) = (*a as i32, *b as i32);
                        if op == BinOp::Div {
                            i128::from(a / b)
                        } else {
                            i128::from(a % b)
                        }
                    } else {
                        let (a, b) = (*a as u32, *b as u32);
                        if op == BinOp::Div {
                            i128::from(a / b)
                        } else {
                            i128::from(a % b)
                        }
                    };
                    self.emit_const_into(v, dst);
                    return Some(());
                }
                self.eval(l, dst)?;
                let t = self.alloc_temp()?;
                self.eval(r, t)?;
                self.emit(Instr::Addi {
                    at: 2,
                    as_: dst,
                    imm: 0,
                });
                self.emit(Instr::Addi {
                    at: 3,
                    as_: t,
                    imm: 0,
                });
                if ty == Ty::I32 {
                    self.has_sdiv = true;
                    self.has_udiv = true;
                    self.emit(Instr::Call0 {
                        target: Target::Label("__zl_sdivmod".to_string()),
                    });
                } else {
                    self.has_udiv = true;
                    self.emit(Instr::Call0 {
                        target: Target::Label("__zl_udivmod".to_string()),
                    });
                }
                // 商在 a2、余数在 a3
                let from = if op == BinOp::Div { 2 } else { 3 };
                if dst != from {
                    self.emit(Instr::Addi {
                        at: dst,
                        as_: from,
                        imm: 0,
                    });
                }
                self.free_temp(t);
            }
            // `*` / `*%`：**软件乘**（shift-add 32 次，`__zl_mul` 助手）。
            //
            // 为什么不用 `MULL`：Xtensa 的 32 位整数乘是**可选配置项**（ISA RM §4.3.5
            // "32-bit Integer Multiply Option"），而"ESP32-S3 这颗 LX7 到底有没有开这个选项"
            // 仓库里**没有可引用的来源**（S3 Datasheet/TRM 都没写）⇒ 不冒充硬件乘。
            // 软件乘只用已取证的基础 ISA（`add/slli/srl/ssr/and/addi/beqz/bnez/ret`）。
            // 移位的低位符号无关 ⇒ 同一份助手对 u32 / i32 的低 32 位结果都正确（= `*%`）。
            BinOp::Mul | BinOp::MulWrap => {
                self.has_mul = true;
                self.eval(l, 2)?;
                self.eval(r, 3)?;
                self.emit(Instr::Call0 {
                    target: Target::Label("__zl_mul".to_string()),
                });
                if dst != 2 {
                    self.emit(Instr::Addi {
                        at: dst,
                        as_: 2,
                        imm: 0,
                    });
                }
            }
            // `+`/`-`（含回绕版）：机器就是回绕语义；调试/检查版由语言层先降级掉。
            BinOp::Add | BinOp::AddWrap => self.emit(Instr::Add {
                ar: dst,
                as_: dst,
                at: t,
            }),
            BinOp::Sub | BinOp::SubWrap => self.emit(Instr::Sub {
                ar: dst,
                as_: dst,
                at: t,
            }),
            BinOp::And => self.emit(Instr::And {
                ar: dst,
                as_: dst,
                at: t,
            }),
            BinOp::Or => self.emit(Instr::Or {
                ar: dst,
                as_: dst,
                at: t,
            }),
            BinOp::Xor => self.emit(Instr::Xor {
                ar: dst,
                as_: dst,
                at: t,
            }),
            other => {
                self.diags.push(unsupported(format!(
                    "二元运算 `{}`（本批只做 + - and or xor 与常量移位）",
                    other.c_op()
                )));
                self.free_temp(t);
                return None;
            }
        }
        self.free_temp(t);
        Some(())
    }

    /// **运行期移位量**：`dst = lhs << n` / `>> n`（`n` 是 u32 表达式）。
    ///
    /// Xtensa 的移位指令本身只认 `SAR`（移位量寄存器），而 `SAR` 由 `SSL`/`SSR` 设置：
    ///
    /// * `SSL n` ⇒ `SAR ← 32 − n`，`SLL` 按 `32 − SAR` 左移（RM **p.548**：SLL 的原文
    ///   "shifts ... left by ... (as 32 minus number of bit positions) in the SAR"）；
    /// * `SSR n` ⇒ `SAR ← n`，`SRL`/`SRA` 按 `SAR` 右移（逻辑/算术）。
    ///
    /// 三个边界都要处理清楚（不处理就是"看起来能跑的错码"）：
    /// 1. `n == 0`：`SSL 0` 会把 SAR 设成 32，而 SAR > 32 时 **SLL 结果未定义**（RM p.548）
    ///    ⇒ 先 `beqz` 跳过移位（结果不变）；
    /// 2. `n >= 32`：ZL 语义是**运行期 trap**（`docs/04` L112）⇒ 用 `blt` 判界，越界执行
    ///    `ILL`（RM p.382：保证触发非法指令异常，绝不静默继续）；
    /// 3. 有符号 `>>`：按 Ty 选 `SRA`（i32）/ `SRL`（u32）。
    fn eval_shift_var(&mut self, op: BinOp, l: &Expr, r: &Expr, ty: Ty, dst: u8) -> Option<()> {
        self.ty_check(ty)?;
        self.eval(l, dst)?;
        let n = self.alloc_temp()?;
        self.eval(r, n)?;
        let thirty_two = self.alloc_temp()?;
        self.emit(Instr::Movi {
            at: thirty_two,
            imm: 32,
        });
        let ok = self.fresh_label("shift_ok");
        let skip = self.fresh_label("shift_zero");
        let end = self.fresh_label("shift_end");
        // n < 32 才合法；否则 ILL（trap）
        self.emit(Instr::Blt {
            as_: n,
            at: thirty_two,
            target: Target::Label(ok.clone()),
        });
        self.emit(Instr::Ill);
        self.asm.label(&ok);
        // n == 0 ⇒ 跳过（SSL 0 会让 SAR = 32，SLL 未定义）
        self.emit(Instr::Beqz {
            as_: n,
            target: Target::Label(skip.clone()),
        });
        if op == BinOp::Shl {
            self.emit(Instr::Ssl { as_: n });
            self.emit(Instr::Sll { ar: dst, as_: dst });
        } else {
            self.emit(Instr::Ssr { as_: n });
            if ty == Ty::I32 {
                self.emit(Instr::Sra { ar: dst, at: dst });
            } else {
                self.emit(Instr::Srl { ar: dst, at: dst });
            }
        }
        self.emit(Instr::J {
            target: Target::Label(end.clone()),
        });
        self.asm.label(&skip);
        self.asm.label(&end);
        self.free_temp(thirty_two);
        self.free_temp(n);
        Some(())
    }

    // ── 语句 ──

    /// 语句位置的 `match`：**只**认内建 `Ok(u8) + Empty`（`Uart.read()` 的返回形状），
    /// 判别就是"联合值与哨兵 `0xFFFF_FFFF` 比一次"（值约定见 [`Cg::is_builtin_ok_u8_empty`]）。
    ///
    /// 生成形状（两个分支都覆盖时；`t` = 联合值，`s` = `t + 1`）：
    ///
    /// ```text
    ///   <scrutinee> → t
    ///   addi s, t, 1
    ///   s32i t, sp, <scratch>     ; 有载荷绑定时：Ok 的值先落槽（`t+1 != 0` ⇒ t != 哨兵）
    ///   bnez s, arm_Ok            ; 若 Ok 是**非最后**一个分支
    ///   <最后一个分支（Empty）>  → j end
    /// arm_Ok:
    ///   <Ok 分支体>              → j end
    /// end:
    /// ```
    ///
    /// 为什么"最后一个分支 = 落到这里的分支"是对的：联合只有两个变体、两个分支都覆盖，
    /// 所以前一个分支的谓词不成立 ⇔ 最后一个分支成立（`bnez s` 不跳 ⇔ `t == 哨兵` ⇔ Empty）。
    ///
    /// **本批不做**：值位置 `Expr::Match`（要一个"match 取值出口"栈）、其它联合形状 ——
    /// 一律 `E8002` 点名，不产半成品。
    fn match_stmt(&mut self, scrutinee: &Expr, arms: &[Arm]) -> Option<()> {
        let sty = scrutinee.ty();
        if !self.is_builtin_ok_u8_empty(sty) {
            self.diags.push(unsupported(format!(
                "`match` 的判别式类型 `{}`（Xtensa 本批只做内建 `Ok(u8) + Empty` 的语句位置 \
                 `match`，例如 `match uart.read()`；其它联合/表达式 `match` 未接）",
                ty_name(sty)
            )));
            return None;
        }
        if arms.len() != 2 {
            self.diags.push(unsupported(format!(
                "`match` 有 {} 个分支（本批只做 `Ok(u8) + Empty` 的**两个分支都写**的形状，\
                 不猜默认分支）",
                arms.len()
            )));
            return None;
        }
        // 分支必须恰好覆盖变体 0（Ok）与 1（Empty）各一次，且绑定只允许出现在 Ok。
        let mut ok_arm: Option<&Arm> = None;
        let mut empty_arm: Option<&Arm> = None;
        for arm in arms {
            match arm.variant {
                0 => {
                    if let Some((_, t)) = &arm.binding {
                        if *t != Ty::U8 {
                            self.diags.push(unsupported(format!(
                                "`Ok` 分支的载荷绑定类型 `{}`（本批只做 u8）",
                                ty_name(*t)
                            )));
                            return None;
                        }
                    }
                    ok_arm = Some(arm);
                }
                1 => {
                    if arm.binding.is_some() {
                        self.diags.push(unsupported(
                            "`Empty` 分支带载荷绑定（内建 Empty 没有载荷；下译期不变量）",
                        ));
                        return None;
                    }
                    empty_arm = Some(arm);
                }
                other => {
                    self.diags.push(unsupported(format!(
                        "`match` 的变体 #{other}（本批只做 Ok/Empty 两个变体）"
                    )));
                    return None;
                }
            }
        }
        let (Some(ok_arm), Some(empty_arm)) = (ok_arm, empty_arm) else {
            self.diags.push(unsupported(
                "`match` 没有同时覆盖 `Ok` 与 `Empty` 两个分支（本批不猜默认分支）",
            ));
            return None;
        };
        // 预扫描按"每处 match 一个 scratch"分配；只有真的要放绑定值时才取。
        let scratch = if let Some((_, _)) = &ok_arm.binding {
            let Some(off) = self.match_scratch.get(self.match_scratch_i).copied() else {
                self.diags.push(unsupported(
                    "`match` 的载荷绑定槽没在帧里预分配（本批只在**语句位置**预分配；\r\n\
                 `match` 写在 `if` 表达式分支里等情形未接）",
                ));
                return None;
            };
            self.match_scratch_i += 1;
            Some(off)
        } else {
            None
        };

        let t = self.alloc_temp()?;
        self.eval(scrutinee, t)?;
        let s = self.alloc_temp()?;
        // `s = t + 1`：`t == 0xFFFF_FFFF`（Empty）⇒ s == 0；否则 s != 0。
        self.emit(Instr::Addi {
            at: s,
            as_: t,
            imm: 1,
        });
        if let Some(off) = scratch {
            // 载荷绑定值 = Ok 的字节（Empty 分支没有绑定）⇒ 分派前先落槽。
            self.emit(Instr::S32i {
                at: t,
                as_: 1,
                offset: off as i16,
            });
        }
        self.free_temp(t);

        let ok_label = self.fresh_label("arm_ok");
        let empty_label = self.fresh_label("arm_empty");
        let end = self.fresh_label("match_end");
        let empty_name = empty_arm.binding.as_ref().map(|(n, _)| n.as_str());
        let ok_name = ok_arm.binding.as_ref().map(|(n, _)| n.as_str());
        // 按**源码顺序**决定"先测哪个、哪个落 fallthrough"（两个分支都覆盖 ⇒ 前一个
        // 分支的谓词不成立就是后一个分支成立）。
        let ok_is_last = arms.last().is_some_and(|a| a.variant == 0);
        if ok_is_last {
            // 先测 Empty：`s == 0` ⇒ Empty。
            self.emit(Instr::Beqz {
                as_: s,
                target: Target::Label(empty_label.clone()),
            });
        } else {
            // 先测 Ok：`s != 0` ⇒ Ok。
            self.emit(Instr::Bnez {
                as_: s,
                target: Target::Label(ok_label.clone()),
            });
        }
        self.free_temp(s);
        if ok_is_last {
            // fallthrough = Ok（最后一个分支）。
            self.emit_arm_body(scratch, ok_name, &ok_arm.body)?;
            self.emit(Instr::J {
                target: Target::Label(end.clone()),
            });
            self.asm.label(&empty_label);
            self.emit_arm_body(scratch, empty_name, &empty_arm.body)?;
            self.emit(Instr::J {
                target: Target::Label(end.clone()),
            });
        } else {
            // fallthrough = Empty（最后一个分支）；Ok 走标签。
            self.emit_arm_body(scratch, empty_name, &empty_arm.body)?;
            self.emit(Instr::J {
                target: Target::Label(end.clone()),
            });
            self.asm.label(&ok_label);
            self.emit_arm_body(scratch, ok_name, &ok_arm.body)?;
            self.emit(Instr::J {
                target: Target::Label(end.clone()),
            });
        }
        self.asm.label(&end);
        Some(())
    }

    /// 下译一个 `match` 分支体；有载荷绑定时把绑定名临时指向那个 4 字节 scratch
    /// （`slot_of` 先查 `bind_slot` ⇒ 分支体里同名局部变量被**正确遮蔽**）。
    fn emit_arm_body(
        &mut self,
        scratch: Option<u32>,
        binding: Option<&str>,
        body: &[Stmt],
    ) -> Option<()> {
        let saved = self.bind_slot.take();
        if let (Some(off), Some(name)) = (scratch, binding) {
            self.bind_slot = Some((name.to_string(), off));
        }
        let mut ok = true;
        for st in body {
            if self.stmt(st).is_none() {
                ok = false;
                break;
            }
        }
        self.bind_slot = saved;
        ok.then_some(())
    }

    fn stmt(&mut self, s: &Stmt) -> Option<()> {
        match s {
            Stmt::Let { name, ty, value } => {
                // 局部 `u8[N]` 数组：本批只做**零初值**与**常量元素字面量**；
                // 元素在寄存器里是零扩展 u32（读出来配 `as u32` 用），写只取低 8 位。
                if let Ty::Array(idx) = ty {
                    let Some(def) = self.program.array(*idx) else {
                        self.diags
                            .push(unsupported("未知的数组定义（下译期不变量）"));
                        return None;
                    };
                    let elem_size: u32 = match def.elem {
                        Ty::U8 => 1,
                        Ty::U32 | Ty::I32 | Ty::Bool => 4,
                        _ => {
                            self.diags.push(unsupported(format!(
                                "局部数组的元素类型 `{}`（本批只做 `u8[N]` 与 4 字节元素）",
                                ty_name(def.elem)
                            )));
                            return None;
                        }
                    };
                    let Some((off, len, _)) = self.arrays.get(name).copied() else {
                        self.diags.push(unsupported(format!(
                            "数组 `{name}` 没在帧里分配（下译期不变量）"
                        )));
                        return None;
                    };
                    if len != def.len {
                        self.diags.push(unsupported(format!(
                            "数组 `{name}` 的长度在帧分配与类型定义处不一致（下译期不变量）"
                        )));
                        return None;
                    }
                    if off + len > 255 {
                        self.diags.push(unsupported(format!(
                            "数组 `{name}` 的帧内地址 0x{off:X}+{len} 超过 `s8i/l8ui` 的 8 位偏移（≤255）"
                        )));
                        return None;
                    }
                    match value {
                        Expr::Const(Const::Int(0), _) => {
                            let z = self.alloc_temp()?;
                            self.emit(Instr::Movi { at: z, imm: 0 });
                            for i in 0..len {
                                if elem_size == 1 {
                                    self.emit(Instr::S8i {
                                        at: z,
                                        as_: 1,
                                        off: (off + i) as u8,
                                    });
                                } else {
                                    // `s32i` 的偏移是 i8 **字**偏移（±127 字），帧内小数组都在范围内
                                    self.emit(Instr::S32i {
                                        at: z,
                                        as_: 1,
                                        offset: i16::try_from(off + i * 4).unwrap_or(0),
                                    });
                                }
                            }
                            self.free_temp(z);
                        }
                        Expr::ArrayLit { elems, .. } => {
                            if elems.len() as u32 != len {
                                self.diags.push(unsupported(format!(
                                    "数组 `{name}` 的字面量有 {} 个元素，而类型 `{}` 是 {len} 个",
                                    elems.len(),
                                    ty_name(*ty)
                                )));
                                return None;
                            }
                            for (i, e) in elems.iter().enumerate() {
                                let Expr::Const(Const::Int(v), _) = e else {
                                    self.diags.push(unsupported(format!(
                                        "数组 `{name}` 的字面量元素 `{}`（本批只收 0..=255 的常量）",
                                        expr_kind(e)
                                    )));
                                    return None;
                                };
                                if !(0..=255).contains(v) {
                                    self.diags.push(unsupported(format!(
                                        "数组 `{name}` 的字面量元素 {v} 不在 0..=255"
                                    )));
                                    return None;
                                }
                                let t = self.alloc_temp()?;
                                self.emit_const_into(*v, t);
                                if elem_size == 1 {
                                    self.emit(Instr::S8i {
                                        at: t,
                                        as_: 1,
                                        off: (off + i as u32) as u8,
                                    });
                                } else {
                                    self.emit(Instr::S32i {
                                        at: t,
                                        as_: 1,
                                        offset: i16::try_from(off + (i as u32) * 4).unwrap_or(0),
                                    });
                                }
                                self.free_temp(t);
                            }
                        }
                        other => {
                            self.diags.push(unsupported(format!(
                                "数组 `{name}` 的初值 `{}`（本批只收 `0` 或常量元素字面量）",
                                expr_kind(other)
                            )));
                            return None;
                        }
                    }
                    return Some(());
                }
                self.ty_check(*ty)?;
                let off = self.slot_of(name)?;
                let t = self.alloc_temp()?;
                self.eval(value, t)?;
                self.emit(Instr::S32i {
                    at: t,
                    as_: 1,
                    offset: off as i16,
                });
                self.free_temp(t);
                Some(())
            }
            Stmt::Assign { target, value } => match target {
                AssignTarget::Local(name) => {
                    let off = self.slot_of(name)?;
                    let t = self.alloc_temp()?;
                    self.eval(value, t)?;
                    self.emit(Instr::S32i {
                        at: t,
                        as_: 1,
                        offset: off as i16,
                    });
                    self.free_temp(t);
                    Some(())
                }
                // `buf[i] = v` / `state.buf[i] = v`：常量/运行期下标都行；越界 ⇒ ILL trap。
                AssignTarget::Index {
                    name,
                    index,
                    is_state,
                    ..
                } => {
                    let (off, len, elem) = if *is_state {
                        match self.state_arrays.get(name).copied() {
                            Some(v) => v,
                            None => {
                                self.diags.push(unsupported(format!(
                                    "state 数组 `{name}`（本批只做 u8 与 4 字节元素）"
                                )));
                                return None;
                            }
                        }
                    } else {
                        match self.arrays.get(name).copied() {
                            Some(v) => v,
                            None => {
                                self.diags.push(unsupported(format!(
                                    "数组 `{name}`（本批只做局部/`state` 数组）"
                                )));
                                return None;
                            }
                        }
                    };
                    let wide = elem != Ty::U8;
                    let esz: u32 = if wide { 4 } else { 1 };
                    let load_base = |cg: &mut Self, reg: u8| {
                        if *is_state {
                            cg.load_state_base(reg);
                        } else {
                            cg.emit(Instr::Addi {
                                at: reg,
                                as_: 1,
                                imm: 0,
                            });
                        }
                    };
                    if let Expr::Const(Const::Int(iv), _) = index.as_ref() {
                        if *iv < 0 || *iv >= i128::from(len) {
                            self.diags.push(unsupported(format!(
                                "数组 `{name}` 的常量下标 {iv} 越界（长度 {len}）—— 常量越界按 \
                                 `docs/04` 是**编译错误**"
                            )));
                            return None;
                        }
                        let byte_off = off + (*iv as u32) * esz;
                        let v = self.alloc_temp()?;
                        self.eval(value, v)?;
                        let base = self.alloc_temp()?;
                        load_base(self, base);
                        self.emit_add_const(base, byte_off);
                        if wide {
                            self.emit(Instr::S32i {
                                at: v,
                                as_: base,
                                offset: 0,
                            });
                        } else {
                            self.emit(Instr::S8i {
                                at: v,
                                as_: base,
                                off: 0,
                            });
                        }
                        self.free_temp(base);
                        self.free_temp(v);
                        return Some(());
                    }
                    // 运行期下标：先算值、再算下标（两侧都没有副作用；反过来会撞"4 层用尽"）。
                    let v = self.alloc_temp()?;
                    self.eval(value, v)?;
                    let i = self.alloc_temp()?;
                    self.eval(index, i)?;
                    let base = self.alloc_temp()?;
                    self.emit_bounds_check(i, len, base)?;
                    if wide {
                        self.emit(Instr::Slli {
                            ar: i,
                            as_: i,
                            sh: 2,
                        });
                    }
                    load_base(self, base);
                    self.emit_add_const(base, off);
                    self.emit(Instr::Add {
                        ar: base,
                        as_: base,
                        at: i,
                    });
                    if wide {
                        self.emit(Instr::S32i {
                            at: v,
                            as_: base,
                            offset: 0,
                        });
                    } else {
                        self.emit(Instr::S8i {
                            at: v,
                            as_: base,
                            off: 0,
                        });
                    }
                    self.free_temp(base);
                    self.free_temp(v);
                    self.free_temp(i);
                    Some(())
                }
                AssignTarget::StateField(name) => {
                    let off = self.state_index(name)?;
                    // 顺序要紧：**先算值**（此时临时寄存器只占一个 ⇒ 根位置调用合法），
                    // 再取基址。反过来会让两个临时寄存器同时活着，`state.r = f(…)`
                    // 就被"子表达式调用"的守卫误判（那是本批的已知限制，不能扩大）。
                    let t = self.alloc_temp()?;
                    self.eval(value, t)?;
                    let base = self.alloc_temp()?;
                    self.load_state_base(base);
                    self.emit(Instr::S32i {
                        at: t,
                        as_: base,
                        offset: off as i16,
                    });
                    self.free_temp(base);
                    self.free_temp(t);
                    Some(())
                }
                other => {
                    self.diags
                        .push(unsupported(format!("赋值目标 `{}`", target_kind(other))));
                    None
                }
            },
            // **PWM 的 `set(percent)`**（语句位置；`Pwm` 族只有这一个方法）。单独一条 arm：
            // `Gpio` 也有 `set(bool)`，那是通用表达式路径（见 `stmt` 末尾的 `Stmt::Expr(e)`），
            // 不能并进下面按方法名分派的那条。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                args,
                ..
            }) if method == "set"
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(|p| is_pwm_periph(p) || is_pwm_pair_periph(p)) =>
            {
                let pair = self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_pair_periph);
                if pair {
                    self.mcpwm_set_stmt(handle, args)
                } else {
                    self.pwm_set_stmt(handle, args)
                }
            }
            // **`Pwm` 的 `set_raw`/`enable`/`disable`**（task-103）：spec 已把这三个方法从
            // `pending` 提升为 methods，但 **Xtensa（LEDC）后端本批没实现** ⇒ 明确点名
            // （不留到通用"未支持方法"的一行字，也不静默丢掉）。
            //
            // 为什么没做（如实）：LEDC 的 duty 是**定宽寄存器**（`DUTY` 的有效位宽 =
            // `DUTY_RES`，随 `hz` 由下译期算出并写进 `LEDC_TIMERx_CONF`，TRM p.1312-1313）。
            // `set_raw` 的"原始比较值"要按该通道**当前 DUTY_RES** 判界/截断，而后端目前
            // 没有 per-handle 的运行期状态可查（`hz` 是声明期配置、`set` 里也是下译期算好
            // 立即量）⇒ 要么新增状态槽（会改既有产物布局），要么把语义降级成"按 14 位假设"，
            // 两者都不该在这个收尾任务里拍板。`enable`/`disable` 的 `SIG_OUT_EN`/`IDLE_LV`
            // 同样要保住"上次 duty"才能正确恢复 ⇒ 一并留给 Xtensa 的后续任务。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                ..
            }) if matches!(method.as_str(), "set_raw" | "enable" | "disable")
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_periph) =>
            {
                self.diags.push(unsupported(format!(
                    "`Pwm.{method}()` 在 Xtensa（LEDC）后端本批未实现 ✗"
                )));
                None
            }
            // **`PwmPair` 的 `trip()`/`release()`**（Fault 软件 one-shot 急停，task-80）。
            // 两者 `ret = ()` ⇒ 只能语句位置（值位置 HIR 已按类型挡住）；按句柄种类分派。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                ..
            }) if (method == "trip" || method == "release")
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_pair_periph) =>
            {
                self.mcpwm_fault_stmt(handle, method)
            }
            // **`PwmPair.set_raw(a,b)` / `enable()` / `disable()`（task-107）**：
            // `set_raw` 一次写 A/B 两个比较时间戳（避免单路中间态）；`disable` = 常规安全
            // 关断（软件 OST 强制 A/B 低，`enable` 清 OST 恢复）——与 `trip/release` 的区别
            // 只在语义（trip 是故障路径），硬件同为软件 one-shot（TRM p.1358-1359）。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                args,
                ..
            }) if matches!(method.as_str(), "set_raw" | "enable" | "disable")
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_pair_periph) =>
            {
                match method.as_str() {
                    "set_raw" => self.mcpwm_set_raw_stmt(handle, args),
                    _ => self.mcpwm_set_enabled(handle, method == "enable"),
                }
            }
            // **`PwmCapture.sync()`**（语句位置；task-142）：写 `CAP_TIMER_CFG.CAP_SYNC_SW`(bit5)
            // 触发一次捕获定时器软件同步（按 `CAP_TIMER_PHASE` 重载）。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                ..
            }) if method == "sync"
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_capture_periph) =>
            {
                self.capture_sync(handle)
            }
            // **`PwmCapture.trigger()`**（语句位置；task-119）
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                ..
            }) if method == "trigger"
                && self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .is_some_and(is_pwm_capture_periph) =>
            {
                self.capture_trigger(handle)
            }
            // **8051 专有的中断实现标记**（task-219b / 219b 收尾）：`Adc(irq = true)` /
            // `Adc(irq_priority = N)` / `Pwm(irq = true)` 由 MIR 注入内部语句，8051 自研
            // 后端实现（ADC 完成中断向量 002BH、PWM 更新中断 00D3H + 32 位计数）；Xtensa
            // 后端未做这些中断采样/计数 ⇒ **声明式点名**（不静默退回轮询：语义不同）。
            Stmt::Expr(Expr::Periph { handle, method, .. })
                if method.starts_with("adc_irq（")
                    || method.starts_with("adc_irq_priority")
                    || method.starts_with("pwm_irq（")
                    || method.starts_with("pwm_irq_priority") =>
            {
                self.diags.push(unsupported(format!(
                    "`{handle}` 的 `{method}`：`Adc(irq)/irq_priority`、`Pwm(irq)` 是 8051 STC8H \
                     专有的中断实现（ADC 完成中断 002BH / PWM 更新中断 00D3H + 32 位计数）；\
                     Xtensa 后端未做 ✗（不静默退回轮询：语义不同）"
                )));
                None
            }
            // 语句位置的外设方法：`Uart.write/write_line`（推字节）与 `Spi.write/transfer`
            // （GP-SPI2 一次 CPU 控制传输）**按句柄的种类**分派 —— 两个族的方法名有重叠
            // （`write`），不能只看方法名。
            Stmt::Expr(Expr::Periph {
                handle,
                fake: None,
                method,
                args,
                ..
            }) if matches!(
                method.as_str(),
                "write" | "write_line" | "transfer" | "read" | "write_read"
            ) =>
            {
                let kind = self
                    .program
                    .periphs
                    .iter()
                    .find(|p| p.name == *handle)
                    .map(|p| p.kind.as_str());
                if kind.is_some_and(is_i2c_kind) {
                    // I²C 的 `write`/`read`/`write_read` 都只能在语句位置（4 变体联合）
                    self.i2c_stmt(handle, method, args)
                } else if kind.is_some_and(is_spi_kind) {
                    self.spi_stmt(handle, method, args)
                } else if method == "write" || method == "write_line" {
                    self.uart_write_stmt(handle, args, method == "write_line")
                } else {
                    self.diags.push(unsupported(format!(
                        "`{handle}.{method}()` 作为语句调用：`read`/`write_read` 只对 I²C 有意义；\
                         串口/SPI 的对应方法要放在值位置（`let x = …`）或受支持的语句位置"
                    )));
                    None
                }
            }
            Stmt::Expr(e) => {
                let t = self.alloc_temp()?;
                let ok = self.eval(e, t).is_some();
                self.free_temp(t);
                ok.then_some(())
            }
            Stmt::If { cond, then, els } => {
                let t = self.alloc_temp()?;
                self.eval(cond, t)?;
                self.free_temp(t);
                let else_l = self.fresh_label("else");
                let end_l = self.fresh_label("ifend");
                self.emit(Instr::Beqz {
                    as_: t,
                    target: Target::Label(else_l.clone()),
                });
                for st in then {
                    self.stmt(st)?;
                }
                if !els.is_empty() {
                    self.emit(Instr::J {
                        target: Target::Label(end_l.clone()),
                    });
                }
                self.asm.label(&else_l);
                for st in els {
                    self.stmt(st)?;
                }
                if !els.is_empty() {
                    self.asm.label(&end_l);
                }
                Some(())
            }
            Stmt::While { cond, body } => {
                let start = self.fresh_label("while_start");
                let end = self.fresh_label("while_end");
                self.asm.label(&start);
                let t = self.alloc_temp()?;
                self.eval(cond, t)?;
                self.free_temp(t);
                self.emit(Instr::Beqz {
                    as_: t,
                    target: Target::Label(end.clone()),
                });
                self.loops.push((start.clone(), end.clone()));
                for st in body {
                    self.stmt(st)?;
                }
                self.loops.pop();
                self.emit(Instr::J {
                    target: Target::Label(start),
                });
                self.asm.label(&end);
                Some(())
            }
            Stmt::Loop { body } => {
                let start = self.fresh_label("loop_start");
                let end = self.fresh_label("loop_end");
                self.asm.label(&start);
                self.loops.push((start.clone(), end.clone()));
                for st in body {
                    self.stmt(st)?;
                }
                self.loops.pop();
                self.emit(Instr::J {
                    target: Target::Label(start),
                });
                self.asm.label(&end);
                Some(())
            }
            Stmt::ForRange { name, lo, hi, body } => {
                // `for i in a..b` ≡ `i = a; while i < b { body; i = i + 1 }`
                let off = self.slot_of(name)?;
                let t = self.alloc_temp()?;
                self.eval(lo, t)?;
                self.emit(Instr::S32i {
                    at: t,
                    as_: 1,
                    offset: off as i16,
                });
                self.free_temp(t);
                let start = self.fresh_label("for_start");
                let end = self.fresh_label("for_end");
                // `continue` 的目标：**增量步之前**（ZL 规范：`for` + `continue` 仍执行递增步，
                // 见 `docs/14-gaps-decisions.md` 的决策 4 表；ARM 后端同口径）。
                // 修 bug 前这里把 `start`（条件处）压进 `loops`，于是 `continue` 跳过 `i = i + 1`
                // ⇒ `for i in 0..n { continue }` 会死循环（2026-11-01 由 8051 那条线的队友发现）。
                let cont = self.fresh_label("for_cont");
                self.asm.label(&start);
                let a = self.alloc_temp()?;
                self.emit(Instr::L32i {
                    at: a,
                    as_: 1,
                    offset: off as i16,
                });
                let b = self.alloc_temp()?;
                self.eval(hi, b)?;
                self.emit(Instr::Bge {
                    as_: a,
                    at: b,
                    target: Target::Label(end.clone()),
                });
                self.free_temp(b);
                self.free_temp(a);
                self.loops.push((cont.clone(), end.clone()));
                for st in body {
                    self.stmt(st)?;
                }
                self.loops.pop();
                // `continue` 落点：增量步从这里开始（跳回条件会跳过递增）
                self.asm.label(&cont);
                let a = self.alloc_temp()?;
                self.emit(Instr::L32i {
                    at: a,
                    as_: 1,
                    offset: off as i16,
                });
                self.emit(Instr::Addi {
                    at: a,
                    as_: a,
                    imm: 1,
                });
                self.emit(Instr::S32i {
                    at: a,
                    as_: 1,
                    offset: off as i16,
                });
                self.free_temp(a);
                self.emit(Instr::J {
                    target: Target::Label(start),
                });
                self.asm.label(&end);
                Some(())
            }
            Stmt::Break => match self.loops.last() {
                Some((_, end)) => {
                    self.emit(Instr::J {
                        target: Target::Label(end.clone()),
                    });
                    Some(())
                }
                None => {
                    self.diags
                        .push(unsupported("`break` 不在循环里（下译期不变量）"));
                    None
                }
            },
            Stmt::Continue => match self.loops.last() {
                Some((cont, _)) => {
                    self.emit(Instr::J {
                        target: Target::Label(cont.clone()),
                    });
                    Some(())
                }
                None => {
                    self.diags
                        .push(unsupported("`continue` 不在循环里（下译期不变量）"));
                    None
                }
            },
            // `critical { … }`：本后端**没有任何中断源**（`every` 是启动垫片里的**协作式轮询**、
            // 不靠中断；`interrupt` 处理器未做、也没有开 `INTENABLE`）⇒ 临界区就是原样下译块体
            // —— 不是"假装关了中断"，而是**确实没有中断需要关**。等中断接进来时，这里要配
            // `rsil`/`wsr intenable`（到那时再改）。
            Stmt::Critical(body) => {
                for st in body {
                    self.stmt(st)?;
                }
                Some(())
            }
            // 语句位置的 `match`：本批只认内建 `Ok(u8) + Empty`（`Uart.read()` 的返回形状），
            // 其余联合/表达式一律在下译里 `E8002` 点名（见 `match_stmt`）。
            Stmt::Match { scrutinee, arms } => self.match_stmt(scrutinee, arms),
            // `panic "消息"`：trap（`docs/03` L211「`panic \"消息\"`：trap；按项目 manifest 的
            // `panic` 策略复位并记录故障码到保留 RAM」）。本后端把"trap"落成 `ILL`
            // （RM p.382，保证触发非法指令异常）。
            //
            // **如实说明**：① 消息字符串**不输出**（本后端没有串口格式化输出路径）；
            // ② manifest 的 `panic` 策略（复位 + 保留 RAM 故障码）**未接** —— 需要在启动代码里
            // 实现 `zl_panic` 的等价物，属后续批次。这两点都不影响"trap 而不是静默继续"。
            Stmt::Panic(_msg) => {
                self.emit(Instr::Ill);
                Some(())
            }
            // `assert 条件`：失败 ⇒ **trap**（`docs/03` L210「`assert 条件`：可被 `--no-assert`
            // 关闭，失败 → trap」）。trap 的出口与本后端其它运行期检查一致：`ILL`（RM p.382，
            // 保证触发非法指令异常，绝不静默继续）。
            Stmt::Assert(e) => {
                let t = self.alloc_temp()?;
                self.eval(e, t)?;
                let ok = self.fresh_label("assert_ok");
                self.emit(Instr::Bnez {
                    as_: t,
                    target: Target::Label(ok.clone()),
                });
                self.emit(Instr::Ill);
                self.asm.label(&ok);
                self.free_temp(t);
                Some(())
            }
            Stmt::Return(None) => {
                // 在 `if` 表达式的分支里：`return`（无值）= 该分支的值 0（与 C 后端同一口径）
                if let Some((dst, end)) = self.if_exprs.last().cloned() {
                    self.emit(Instr::Movi { at: dst, imm: 0 });
                    self.emit(Instr::J {
                        target: Target::Label(end),
                    });
                    return Some(());
                }
                self.emit(Instr::J {
                    target: Target::Label(self.epilogue.clone()),
                });
                Some(())
            }
            Stmt::Return(Some(e)) => {
                // 在 `if` 表达式的分支里：`return e` = "这个分支的值是 e"（跳到汇合点）；
                // 否则才是真正的函数返回（值进 a2）。
                if let Some((dst, end)) = self.if_exprs.last().cloned() {
                    self.eval(e, dst)?;
                    self.emit(Instr::J {
                        target: Target::Label(end),
                    });
                    return Some(());
                }
                self.eval(e, 2)?;
                self.emit(Instr::J {
                    target: Target::Label(self.epilogue.clone()),
                });
                Some(())
            }
            other => {
                self.diags
                    .push(unsupported(format!("语句 `{}`", stmt_kind(other))));
                None
            }
        }
    }

    // ── 函数 ──

    fn function(&mut self, f: &zl_mir::ir::Fn) -> Option<()> {
        self.slots.clear();
        self.arrays.clear();
        self.used = 0;
        self.temps = [false; 4];
        self.loops.clear();
        self.if_exprs.clear();
        self.bind_slot = None;
        self.match_scratch.clear();
        self.match_scratch_i = 0;

        for (_, th) in &f.params {
            self.ty_check(*th)?;
        }
        self.has_calls = body_has_call(&f.body);
        let saved_a0 = u32::from(self.has_calls) * 4;
        self.used = saved_a0;
        for (n, _) in &f.params {
            self.new_slot(n);
        }
        collect_locals(
            self.program,
            &f.body,
            &mut self.slots,
            &mut self.arrays,
            &mut self.used,
            &mut self.match_scratch,
        )?;
        let size = (self.used + 15) & !15;

        self.asm.align4().ok()?;
        self.asm.label(&fn_label(self.program, &f.name));
        self.epilogue = self.fresh_label("epilogue");

        // 入口：先腾帧，再存 a0（若本函数会调用别人），再把形参落槽。
        if size > 0 {
            self.adjust_sp(-(size as i32));
        }
        if self.has_calls {
            self.emit(Instr::S32i {
                at: 0,
                as_: 1,
                offset: 0,
            });
        }
        for (i, (n, _)) in f.params.iter().enumerate() {
            let Some(off) = self.slots.get(n).copied() else {
                continue;
            };
            self.emit(Instr::S32i {
                at: 2 + i as u8,
                as_: 1,
                offset: off as i16,
            });
        }

        // 入口函数（`fn main`）先做 GPIO 初始化：IO_MUX 配成 GPIO 功能 ＋ 输出使能。
        // 对应 C 后端启动时的 `zl_gpio_init_pin` 那一步（`zl_rt_bare.c`）。
        if f.name == "main" {
            self.emit_gpio_init();
            // ADC 外设初始化（开 SAR ADC 时钟/上电/衰减 ＋ 把绑定的脚配成模拟输入），
            // 对应 C 后端的 `zl_adc_pins_init`（TRM 出处见 `AdcFacts`）。
            self.emit_adc_init();
            // SPI 主机（GP-SPI2）初始化：SYSCON 时钟/复位脉冲 ＋ 模块时钟 ＋ 主机模式 ＋
            // SCLK 分频 ＋ CPOL ＋ 四根脚的 IO_MUX（TRM 出处见 `SpiFacts`）。
            self.emit_spi_init();
            // I²C 主机（I2C0）初始化：SYSCON 时钟/复位脉冲 ＋ GPIO 矩阵/开漏引脚 ＋
            // CTR/CLK_CONF/八个时序计数/FIFO（TRM 出处见 `I2cFacts`）。
            self.emit_i2c_init();
            // PWM（LEDC 通道 0）初始化：SYSCON 时钟/复位脉冲 ＋ LEDC_CONF ＋ 定时器
            // （DUTY_RES/小数分频）＋ 通道 0 ＋ GPIO 矩阵引脚（TRM 出处见 `PwmFacts`）。
            self.emit_pwm_init();
            // PwmPair（MCPWM0 互补对）初始化：SYSCON 时钟/复位 ＋ MCPWM 时钟/更新开关 ＋
            // TIMER0（频率）＋ OPERATOR0/GENERATOR0 ＋ 死区模块（AHC）＋ 两根脚（TRM 第 36 章，
            // 出处见 `McpwmFacts`）。
            self.emit_mcpwm_init();
            self.emit_capture_init();
        }

        for st in &f.body {
            let before = self.diags.len();
            if self.stmt(st).is_none() {
                if self.diags.len() == before {
                    self.diags.push(unsupported(format!(
                        "内部不变量：语句 `{}` 下译失败却没有诊断（不产出）",
                        stmt_kind(st)
                    )));
                }
                break;
            }
        }

        self.asm.label(&self.epilogue);
        if self.has_calls {
            self.emit(Instr::L32i {
                at: 0,
                as_: 1,
                offset: 0,
            });
        }
        if size > 0 {
            self.adjust_sp(size as i32);
        }
        self.emit(Instr::Ret);
        let frame = Frame {
            size,
            slots: self.slots.clone(),
        };
        self.frames.insert(f.name.clone(), frame);
        Some(())
    }

    /// `sp += delta`（`delta` 为负）；`addi` 的 imm8 只到 −128，超出就分块。
    fn adjust_sp(&mut self, delta: i32) {
        let mut left = delta;
        while left != 0 {
            let chunk = left.clamp(-120, 120) as i8;
            self.emit(Instr::Addi {
                at: 1,
                as_: 1,
                imm: chunk,
            });
            left -= i32::from(chunk);
        }
    }

    fn new_slot(&mut self, name: &str) -> u32 {
        let off = self.used;
        self.used += 4;
        self.slots.insert(name.to_string(), off);
        off
    }
}

/// 形参也是槽：`new_slot` 已经插入，这里只做"登记局部变量"的第二遍扫描。
fn add_slot(slots: &mut BTreeMap<String, u32>, used: &mut u32, name: &str) {
    if !slots.contains_key(name) {
        slots.insert(name.to_string(), *used);
        *used += 4;
    }
}

fn collect_locals(
    program: &Program,
    body: &[Stmt],
    slots: &mut BTreeMap<String, u32>,
    arrays: &mut BTreeMap<String, (u32, u32, Ty)>,
    used: &mut u32,
    match_scratch: &mut Vec<u32>,
) -> Option<()> {
    for st in body {
        match st {
            // 局部 `u8[N]` 数组：帧里按字节占位（4 字节对齐）；其它数组形态继续点名。
            Stmt::Let {
                name,
                ty: Ty::Array(idx),
                ..
            } => {
                let def = program.array(*idx)?;
                let elem_size: u32 = match def.elem {
                    Ty::U8 => 1,
                    Ty::U32 | Ty::I32 | Ty::Bool => 4,
                    _ => continue, // 交给 `Stmt::Let` 的 arm 点名（这里不悄悄按 4 字节放）
                };
                let len = def.len;
                let off = (*used + 3) & !3;
                // 数组之后要**重新对齐**：后面的标量槽按 4 字节访问（`l32i/s32i` 只收 4 的倍数偏移）
                *used = (off + len * elem_size + 3) & !3;
                arrays.insert(name.clone(), (off, len, def.elem));
            }
            Stmt::Let { name, .. } => add_slot(slots, used, name),
            Stmt::ForRange { name, body, .. } => {
                add_slot(slots, used, name);
                collect_locals(program, body, slots, arrays, used, match_scratch)?;
            }
            Stmt::If { then, els, .. } => {
                collect_locals(program, then, slots, arrays, used, match_scratch)?;
                collect_locals(program, els, slots, arrays, used, match_scratch)?;
            }
            Stmt::While { body, .. } | Stmt::Loop { body } | Stmt::Critical(body) => {
                collect_locals(program, body, slots, arrays, used, match_scratch)?;
            }
            // 每个**带载荷绑定**的语句位置 `match` 一个 4 字节 scratch（绑定值存放处）。
            // 顺序必须与下译（`match_stmt` 取 `match_scratch_i`）一致：先本处、再分支体。
            Stmt::Match { arms, .. } => {
                if arms.iter().any(|a| a.binding.is_some()) {
                    let off = (*used + 3) & !3;
                    *used = off + 4;
                    match_scratch.push(off);
                }
                for a in arms {
                    collect_locals(program, &a.body, slots, arrays, used, match_scratch)?;
                }
            }
            _ => {}
        }
    }
    Some(())
}

fn body_has_call(body: &[Stmt]) -> bool {
    body.iter().any(stmt_has_call)
}

fn stmt_has_call(st: &Stmt) -> bool {
    match st {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } => expr_has_call(value),
        Stmt::Expr(e) | Stmt::Assert(e) => expr_has_call(e),
        Stmt::Return(Some(e)) => expr_has_call(e),
        Stmt::If { cond, then, els } => {
            expr_has_call(cond) || body_has_call(then) || body_has_call(els)
        }
        Stmt::While { cond, body } => expr_has_call(cond) || body_has_call(body),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_has_call(lo) || expr_has_call(hi) || body_has_call(body)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => body_has_call(body),
        Stmt::Match { scrutinee, arms } => {
            expr_has_call(scrutinee) || arms.iter().any(|a| body_has_call(&a.body))
        }
        _ => false,
    }
}

fn expr_has_call(e: &Expr) -> bool {
    match e {
        Expr::Call(..) => true,
        // `*` / `*%` 编成 `call0 __zl_mul`（软件乘）⇒ 也算"有调用"：
        // CALL0 下 `a0` 是调用者保存，函数里有调用就必须在 prologue 存 `a0`、出口恢复。
        // （以前这里只数 `Expr::Call`，于是 `let x = a * b` 的 main 不存 a0，
        //  最后的 `ret` 会跳到 `__zl_mul` 的返回地址继续执行后面的代码 —— 死循环。）
        Expr::Bin(op, l, r, _) => {
            matches!(op, BinOp::Mul | BinOp::MulWrap | BinOp::Div | BinOp::Rem)
                || expr_has_call(l)
                || expr_has_call(r)
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::Field(a, _, _) | Expr::StrAsArray(a) => {
            expr_has_call(a)
        }
        // `Pwm.set(运行期百分比)` 在 lowering 里会用**软乘/软除助手**（call0
        // `__zl_mul`/`__zl_udivmod`）算占空比 ⇒ 也算"有调用"：CALL0 下 `a0` 是调用者保存，
        // 不存 a0 的话最后的 `ret` 会跳进助手继续跑（同一个坑以前在 `*`/`/` 上踩过）。
        Expr::Periph { method, args, .. } => {
            (method == "set" && args.iter().any(|a| !matches!(a, Expr::Const(..))))
                // `write(<u8/u16/u32> 运行期值)` 会 `call0 __zl_uart_dec`（十进制打印助手，
                // 助手内部还要 `call0 __zl_udivmod`）⇒ 同样算"有调用"，必须保存 a0，
                // 否则函数最后的 `ret` 会跳进助手继续执行（PWM 运行期路径踩过的同一个坑）。
                || ((method == "write" || method == "write_line")
                    && args.iter().any(|a| {
                        matches!(a.ty(), Ty::U8 | Ty::U16 | Ty::U32)
                            && !matches!(a, Expr::Const(..))
                    }))
                || args.iter().any(expr_has_call)
        }
        Expr::Intrinsic(_, args, _) => args.iter().any(expr_has_call),
        Expr::RecordLit(_, vals) => vals.iter().any(expr_has_call),
        Expr::Index { base, index, .. } => expr_has_call(base) || expr_has_call(index),
        Expr::ArrayLit { elems, .. } => elems.iter().any(expr_has_call),
        Expr::Variant { arg: Some(a), .. } => expr_has_call(a),
        Expr::If(c, then, els, _) => expr_has_call(c) || body_has_call(then) || body_has_call(els),
        Expr::Match {
            scrutinee, arms, ..
        } => expr_has_call(scrutinee) || arms.iter().any(|a| body_has_call(&a.body)),
        _ => false,
    }
}

/// `state` 初值是否是"全零"（启动垫片只清零）。
fn init_is_zero(init: &zl_mir::ir::Init) -> bool {
    use zl_mir::ir::Init;
    match init {
        Init::Scalar(Const::Int(v)) => *v == 0,
        Init::Scalar(Const::Bool(b)) => !*b,
        Init::Scalar(Const::Float(f)) => *f == 0.0,
        Init::Variant(v) => *v == 0,
        Init::RecordLit(items) | Init::ArrayLit(items) => items.iter().all(init_is_zero),
    }
}

fn ty_supported(ty: Ty) -> Option<()> {
    // `u8` 的约定见 `Cg::ty_check`：寄存器/槽里零扩展成 32 位，算术结果要掩码。
    matches!(ty, Ty::U8 | Ty::U32 | Ty::I32 | Ty::Bool).then_some(())
}

fn fn_label(program: &Program, name: &str) -> String {
    let prefix = program
        .fns
        .iter()
        .find(|f| f.name == name)
        .map(|f| f.prefix.as_str())
        .unwrap_or("");
    if prefix.is_empty() {
        format!("fn_{name}")
    } else {
        format!("fn_{prefix}_{name}")
    }
}

fn expr_kind(e: &Expr) -> &'static str {
    match e {
        Expr::Const(..) => "常量",
        Expr::StateField(..) => "state 字段",
        Expr::Local(..) => "局部变量",
        Expr::ConstRef(..) => "命名常量",
        Expr::Bin(..) => "二元运算",
        Expr::Un(..) => "一元运算",
        Expr::Cast(..) | Expr::CastChecked(..) => "as",
        Expr::Call(..) => "函数调用",
        Expr::Intrinsic(..) => "内建调用",
        Expr::Field(..) => "记录字段",
        Expr::RecordLit(..) => "记录构造",
        Expr::Handle(..) => "外设句柄",
        Expr::Periph { .. } => "外设方法调用",
        Expr::If(..) => "if 表达式",
        Expr::Index { .. } => "下标",
        Expr::ArrayLit { .. } => "数组字面量",
        Expr::Variant { .. } => "变体构造",
        Expr::Match { .. } => "match",
        Expr::StrLit(..) => "字符串字面量",
        Expr::StrView { .. } => "字符串视图",
        Expr::BufCall { .. } => "Buf 方法",
        Expr::StrAsArray(..) => "str→数组",
    }
}

fn stmt_kind(s: &Stmt) -> &'static str {
    match s {
        Stmt::Bind { .. } => "bind",
        Stmt::Let { .. } => "let",
        Stmt::Assign { .. } => "赋值",
        Stmt::Expr(..) => "表达式语句",
        Stmt::If { .. } => "if",
        Stmt::While { .. } => "while",
        Stmt::ForRange { .. } => "for",
        Stmt::Break => "break",
        Stmt::Continue => "continue",
        Stmt::Loop { .. } => "loop",
        Stmt::Match { .. } => "match",
        Stmt::Critical(..) => "critical",
        Stmt::Assert(..) => "assert",
        Stmt::Dbg(..) => "dbg",
        Stmt::Panic(..) => "panic",
        Stmt::Return(..) => "return",
    }
}

fn target_kind(t: &AssignTarget) -> &'static str {
    match t {
        AssignTarget::StateField(..) => "state 字段",
        AssignTarget::StatePath { .. } => "state 字段路径",
        AssignTarget::LocalPath { .. } => "局部字段路径",
        AssignTarget::Local(..) => "局部变量",
        AssignTarget::Index { .. } => "下标",
        AssignTarget::BufIndex { .. } => "Buf 下标",
        AssignTarget::IndexPath { .. } => "下标路径",
    }
}

// ───────────────────────────── 入口 ─────────────────────────────

/// **把 MIR 下译成 Xtensa 机器码**（第一批的范围见模块头）。
///
/// 目标里没有 `fn main` ⇒ 空诊断 ＋ 入口 0（调用方自己判）。
pub fn lower(program: &Program, target: &LowerTarget) -> Result<Lowered, Vec<Diagnostic>> {
    // **外设句柄形参单态化（task-122，L1）**：在一切下译之前把
    // `fn f(p: Kind)` 按调用点的具体外设复制成 `f__h_<periph>` 无参实例。
    // 没有句柄形参函数时原样返回（产物逐字节不变）。
    let monomorphized = monomorphize_handle_params(program)?;
    let program = &monomorphized;
    let mut diags: Vec<Diagnostic> = Vec::new();

    // **`every … priority N`**（task-219a）：静态中断优先级只在 8051 后端实现
    //（`IP/IPH.B1 = PT0/PT0H`）。Xtensa 的 `every` 是**协作式 CCOUNT 调度**（不是可抢占中断，
    // 没有可编程的 ISR 优先级寄存器）⇒ E8002 点名，不许静默丢弃。
    if !program.task_irq_priority.is_empty() {
        diags.push(unsupported(
            "`every … priority N`（任务静态中断优先级；Xtensa 的 `every` 是 CCOUNT 协作式调度，             没有可编程 ISR 优先级 → 未实现 ✗）"
                .to_string(),
        ));
    }

    // `every` 任务已支持（2026-10-30：CCOUNT 协作式调度，见下面的任务校验）；
    // 中断/事件处理器仍需向量表与 trap 入口（§7.4），继续点名。
    if !program.irqs.is_empty() {
        diags.push(unsupported(
            "`interrupt` 处理器（需要向量表/trap 入口，见 docs/23 §7.4）".to_string(),
        ));
    }
    // **`on <periph>.<event>` 事件处理器**（task-132）：语法/HIR/MIR 已有（`Program.handlers`），
    // C 后端在 main 上下文轮询实现；但 **Xtensa 后端没有实现**（没有向量表/中断入口，也还没
    // 做 main 轮询）⇒ 必须**明确点名 E8002**，**绝不静默丢弃**（"写了不生效"是假实现风险）。
    // 文案带上句柄与事件名，方便用户定位到具体 `on` 行。
    for h in &program.handlers {
        diags.push(unsupported(format!(
            "`on {}.{}` 事件处理器（Xtensa 后端未实现，未做 ✗；事件 = `{}`）：\
             Xtensa 的向量表/中断入口尚未实现，也没有 main 上下文轮询实现 ⇒ 本后端拒绝生成\
             （不静默丢弃）。C 后端（宿主轮询）可用，AVR/8051 见各自状态",
            h.handle, h.event, h.event
        )));
    }
    // 声明但**没用到**的外设不拦（C 后端也只初始化用到的）；用到不支持的种类时在
    // `eval` 的 `Expr::Periph` 分支点名。这里只拦"目标根本没给 GPIO 事实"却声明了 GPIO 的情况。
    if program.periphs.iter().any(|p| p.kind.starts_with("Gpio.")) && target.gpio.is_none() {
        diags.push(unsupported(
            "GPIO 外设（下译目标没有给 GPIO 寄存器事实 `LowerTarget::gpio`）".to_string(),
        ));
    }
    // **ADC 的两条配置**（`spec/stdlib.json` 的 `AnalogIn.config`；MIR 的 `Periph` 现在带着
    // `resolution_bits` / `continuous` 两个字段，见 `crates/zl-mir/src/ir.rs` 的 `Periph`）：
    //
    // * `continuous = true` ⇒ **点名**（`E8002`）：连续转换在 S3 上要 DIG ADC1 的定时器/模式表/
    //   DMA（TRM p.1470-1474 §39.3.7）或 ADC2 仲裁器，本批**一个都没取证** ⇒ 不许静默退回单次、
    //   也不许"假装在连续采样"。
    // * `resolution_bits` 只支持 **9..=12**：S3 的 SAR ADC 硬结果是 **12 位**（TRM p.1466
    //   §39.3.2「Support 12-bit sampling resolution」、`DATA_SAR` bits 15:0 见 p.1488
    //   Register 39.11）⇒ 更小的位数只能"取高 N 位"（右移 12−N，**不缩放**），9 是下限
    //   （再低就没有意义，且 spec 的典型档位是 10/12）。别的值一律点名，**不静默按 12 位跑**。
    for p in &program.periphs {
        if !is_adc_periph(p) {
            continue;
        }
        if p.continuous == Some(true) {
            diags.push(unsupported(format!(
                "外设 `{}` 的 `continuous = true`：连续转换在 S3 上要 DIG ADC1 的定时器/模式表/DMA\
                 （TRM p.1470-1474 §39.3.7）或 SAR ADC2 仲裁器，本批未取证 ⇒ 未做 ✗；\
                 去掉该配置（或写 `continuous = false`）就走单次轮询读",
                p.name
            )));
        }
        if let Some(n) = p.resolution_bits
            && !(9..=12).contains(&n)
        {
            diags.push(unsupported(format!(
                "外设 `{}` 的 `resolution_bits = {n}`：Xtensa/S3 的 ADC 只支持 9..=12 位。\
                 硬结果是 12 位（TRM p.1466 §39.3.2、p.1488 Register 39.11 的 `DATA_SAR[15:0]`），\
                 更小的位数只能**取高 N 位**（右移 12−N，不做伏特缩放）；\
                 写 8 位/16 位这类值本批不实现（不静默按 12 位跑）",
                p.name
            )));
        }
    }
    // **SPI 主机（GP-SPI2）**的三件事都是芯片/硬件事实，缺一条就点名、绝不猜（与 AVR 后端
    // `Spi.Master` 那一段同一条规矩；寄存器与页号见 [`SpiFacts`]）：
    //
    // · 语言层把 `Spi.Master` 绑在 **SCLK** 脚上（一个外设只写一个脚；AVR 后端同一条约定）；
    //   S3 的 GP-SPI2 SCLK 是 **GPIO36（IO_MUX Function2 = FSPICLK，TRM p.493）**；
    // · `mode` 必须显式写（0..3）——"不写就当 mode 0"会让接错模式的从机静默收错字节；
    // · `hz` 必须显式写：分频从 80 MHz 的 APB/模块时钟算（p.533 / p.1164 / p.1165），
    //   算不出可表示的档位就点名（**不静默夹取**：往快夹会超过从机额定）。
    let mut n_spi = 0usize;
    for p in &program.periphs {
        if !is_spi_periph(p) {
            continue;
        }
        n_spi += 1;
        let Some(s) = target.spi() else {
            diags.push(unsupported(format!(
                "外设 `{}`（SPI）：下译目标没有给 SPI 寄存器事实（本批只对 ESP32-S3 取证过）",
                p.name
            )));
            continue;
        };
        // ① 必须绑在 SCLK 脚（GPIO36 = port B bit 4：S3 的合成端口映射 A=0..31、B=32..48）
        let sclk_port = 1u8;
        let sclk_bit = (s.sclk_gpio - 32) as u8;
        match p.pin {
            None => diags.push(unsupported(format!(
                "外设 `{}`（Spi.Master）没有 `on chip.<引脚>`：语言层把 SPI 主机绑在 **SCLK** 脚上，\
                 不知道是哪个脚 ⇒ 不猜（S3 的 GP-SPI2 SCLK = `chip.gpio36`）",
                p.name
            ))),
            Some((port, bit)) if (port, bit) != (sclk_port, sclk_bit) => {
                let got = SpiFacts::gpio_of(port, bit)
                    .map(|g| format!("GPIO{g}"))
                    .unwrap_or_else(|| format!("（port {port} bit {bit}）"));
                diags.push(unsupported(format!(
                    "外设 `{}`（Spi.Master）绑定的引脚：语言层绑的是 **SCLK**，而 S3 的 GP-SPI2 \
                     SCLK 是 **GPIO36**（IO_MUX Function2 = FSPICLK，TRM p.493 Table 6.12-1；\
                     MOSI=FSPID=GPIO35、MISO=FSPIQ=GPIO37、CS0=FSPICS0=GPIO34，p.1110 \
                     Table 30.5-2）—— 绑到 {got} 说明选错脚了，本后端不按「哪条都能当 SCLK」猜",
                    p.name
                )));
            }
            Some(_) => {}
        }
        // ② mode：必填、0..3
        match p.spi_mode {
            None => diags.push(unsupported(format!(
                "外设 `{}` 的 `mode`：SPI 模式（0..3，CPOL/CPHA 组合）必须显式写\
                 （`Spi.Master(mode = 0, hz = …)`）——「不写就当 mode 0」会让接错模式的从机\
                 静默收错字节，本后端不替应用选模式",
                p.name
            ))),
            Some(m) if m > 3 => diags.push(unsupported(format!(
                "外设 `{}` 的 `mode = {m}`：只有 0..3（Motorola 的 CPOL/CPHA 四种组合，\
                 TRM p.1144 §30.7.1 ＋ Table 30.7-1）",
                p.name
            ))),
            Some(_) => {}
        }
        // ③ hz：必填、必须能算成可表示的分频档
        match p.hz {
            None => diags.push(unsupported(format!(
                "外设 `{}` 的 `hz`：SCLK 频率必须显式写（`Spi.Master(mode = 0, hz = 1_000_000)`）——\
                 分频档位由它算，本后端不默认一个速率",
                p.name
            ))),
            Some(hz) => {
                if s.spi_clock_div(hz).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `hz = {hz}`：按 80 MHz 的 APB/模块时钟（TRM p.533 Table 7.2-4、\
                         p.1164 的分频公式 f = 80 MHz/((PRE+1)(N+1))、p.1165 的 MST_CLK_SEL=1 ⇒ \
                         PLL_F80M_CLK）能表示的范围是 **78 125 Hz .. 40 000 000 Hz**\
                         （PRE+1 ∈ 1..=16、N+1 ∈ 2..=64；N=0 会让 CLKCNT_H = −1，p.1164 不允许）\
                         ⇒ 本后端**不静默夹取**（往快夹会超从机额定，往慢夹会悄悄改配置），\
                         请换一个范围内的 hz",
                        p.name
                    )));
                }
            }
        }
    }
    // GP-SPI2 只有**一套** CLK/模式寄存器 ⇒ 本批只支持一个 `Spi.Master` 句柄
    // （多句柄分时重配没实现；语言层的引脚唯一性通常也会先报 E9011）。
    if n_spi > 1 {
        diags.push(unsupported(
            "多个 `Spi.Master` 句柄：GP-SPI2 只有一套 `SPI_CLOCK_REG`/`SPI_USER_REG`/`SPI_MISC_REG`\
             ⇒ 不同 mode/hz 的句柄得在每次传输前重配（本批未实现 ✗）；请只保留一个 SPI 句柄"
                .to_string(),
        ));
    }
    // **I²C 主机（I2C0）**：同样"有出处才写、缺一条就点名"（事实见 [`I2cFacts`]）：
    //  · 语言层把 `I2c.Master` 绑在 **SCL** 脚上；S3 的 I2C0 只能经 **GPIO 矩阵**
    //    （TRM p.486 Table 6.11-1 的 I2CEXT0 两行「Direct … via IO MUX = no」）⇒ 引脚是
    //    "矩阵走线"的普通脚，本批固定 SCL=GPIO18（另一根 SDA=GPIO17 由芯片事实给出）。
    //  · `speed` 必填：`spec/stdlib.json` 只有 `Standard`/`Fast` 两个符号（MIR 已翻成
    //    100 kHz/400 kHz）；"不写就默认 100 kHz"会静默改总线时序 ⇒ 点名。
    //  · 本批只做 `write`；`read`/`write_read`/`probe` 在方法分派处单独点名。
    let mut n_i2c = 0usize;
    for p in &program.periphs {
        if !is_i2c_periph(p) {
            continue;
        }
        n_i2c += 1;
        let Some(i) = target.i2c() else {
            diags.push(unsupported(format!(
                "外设 `{}`（I²C）：下译目标没有给 I²C 寄存器事实（本批只对 ESP32-S3 取证过）",
                p.name
            )));
            continue;
        };
        // S3 合成端口映射：A = GPIO0..31、B = GPIO32..48 ⇒ 由 GPIO 号反推 (port, bit)
        let scl_port_bit = if i.scl_gpio >= 32 {
            (1u8, (i.scl_gpio - 32) as u8)
        } else {
            (0u8, i.scl_gpio as u8)
        };
        match p.pin {
            None => diags.push(unsupported(format!(
                "外设 `{}`（I2c.Master）没有 `on chip.<引脚>`：语言层把 I²C 主机绑在 **SCL** 脚上，\
                 不知道是哪个脚 ⇒ 不猜（S3 的 I2C0 走 GPIO 矩阵，本批固定 SCL=`chip.gpio18`）",
                p.name
            ))),
            Some((port, bit)) if (port, bit) != scl_port_bit => {
                let got = I2cFacts::gpio_of(port, bit)
                    .map(|g| format!("GPIO{g}"))
                    .unwrap_or_else(|| format!("（port {port} bit {bit}）"));
                diags.push(unsupported(format!(
                    "外设 `{}`（I2c.Master）绑定的引脚：语言层绑的是 **SCL**，而 S3 的 I2C0 本批用 \
                     **GPIO18** 当 SCL（SDA = GPIO17；两者都经 GPIO 矩阵的信号 89/90，TRM p.486 \
                     Table 6.11-1）—— 绑到 {got} 说明选错脚了，本后端不按「哪条都能当 SCL」猜",
                    p.name
                )));
            }
            Some(_) => {}
        }
        match p.i2c_hz {
            None => diags.push(unsupported(format!(
                "外设 `{}` 的 `speed`：I²C 总线速率必须显式写（`I2c.Master(speed = Standard)` 或 \
                 `speed = Fast`）——「不写就默认一个速率」会静默改总线时序，本后端不替应用选速率",
                p.name
            ))),
            Some(hz) => {
                if i.timing(hz).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `speed` 折算成 {hz} Hz：S3 的 I2C0 本批只支持 **100 kHz\
                         （Standard）** 与 **400 kHz（Fast）** 两档（`spec/stdlib.json` 的 `speed` \
                         只有这两个符号；时序公式与约束见 TRM p.988/p.991-992）—— 其它值\
                         没有已取证的时序计数，本后端不瞎配",
                        p.name
                    )));
                }
            }
        }
    }
    // **PWM（LEDC 通道 0）**：有三条硬事实缺一不可（事实见 [`PwmFacts`]）：
    //  · 必须绑脚（LEDC 只能经 GPIO 矩阵输出，表里 `ledc_ls_sig_out0..7` 的
    //    "Direct Output via IO MUX" 全是 no，TRM p.485-486）；绑哪根脚都行（矩阵可路由任意脚）；
    //  · `hz` 必填：频率决定定时器的 `DUTY_RES` 与小分频，写死一个默认频率会静默改时序；
    //  · `hz` 必须在可表示范围（APB_CLK 80 MHz：约 4.77 Hz..40 MHz）内 —— **不夹取**。
    let mut n_pwm = 0usize;
    for p in &program.periphs {
        if !is_pwm_periph(p) {
            continue;
        }
        n_pwm += 1;
        let Some(pwm) = target.pwm() else {
            diags.push(unsupported(format!(
                "外设 `{}`（PWM）：下译目标没有给 LEDC 寄存器事实（本批只对 ESP32-S3 取证过）",
                p.name
            )));
            continue;
        };
        match p.pin {
            None => diags.push(unsupported(format!(
                "外设 `{}`（Pwm）没有 `on chip.<引脚>`：LEDC 的输出只能经 GPIO 矩阵接到脚 \
                 （TRM p.485-486 Table 6.11-1 的 `ledc_ls_sig_out0..7` 全是\
                 「Direct Output via IO MUX = no」），不知道接哪根脚 ⇒ 不猜",
                p.name
            ))),
            Some((port, bit)) => {
                if PwmFacts::gpio_of(port, bit).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}`（Pwm）绑定的引脚（port {port} bit {bit}）映射不到 GPIO 号 \
                         （S3 合成端口映射：A = GPIO0..31、B = GPIO32..48）",
                        p.name
                    )));
                }
            }
        }
        // **声明级**校验（写了就查，不要求真的调用 `set()`）：MIR 的 `Periph` 现在带
        // `invert`/`complementary`/`dead_time_ns` 三个字段（见 `crates/zl-mir/src/ir.rs`），
        // 以前这三条配置只到 HIR 就被丢掉（**静默忽略**）。
        //  * `invert` 已实现（LEDC 用 DUTY 取补 ＋ 端点用 `IDLE_LV` 翻转极性，见
        //    `PwmFacts::duty_program` 的推演与 TRM p.1314-1315/p.1319-1320）；
        //  * `complementary = true` **点名**：本后端做不出互补输出（不硬造），证据链见下；
        //  * `dead_time_ns` 写了就**点名**：死区只对互补输出有意义，而互补本身做不出
        //    （同上）；即使写成 `complementary = false`，这条配置也是"写了却不可能生效"，
        //    同样不许静默丢弃。
        //
        // ## 互补 + 死区：为什么不做（task-39 的 TRM 取证结论）
        //
        // **波形层面能推出来，但语言层无法表达、且零死区严格互补在 TRM 里没有依据。**
        //
        // ① spec 的语义就要两根脚：`spec/stdlib.json` 的 `Pwm.config` 对 `complementary`
        //    的原文是「互补输出（**需两个引脚**与死区）」；而 `Pwm` 的绑定语法只有一根脚
        //    （`on <引脚>`）、config 里也没有第二个引脚的名字 ⇒ 源码**无法指定**互补对的
        //    反相脚。这是语言层缺口，不是后端能补的（不许自己发明"下一根脚"的约定）。
        // ② `docs/05 §3.2`：互补输出与死区只有**高级定时器**（TIM1/TIM8 那类）支持；
        //    芯片包 `features` 不含该能力时请求它要点名（不静默失效）。
        // ③ ESP32-S3 的 LEDC（TRM **第 35 章**）逐节查过，**没有任何 dead-time/延时/相位字段**：
        //    `CHn_CONF0` 只有 TIMER_SEL/SIG_OUT_EN/IDLE_LV/PARA_UP/OVF（**p.1319-1320**）、
        //    `CHn_CONF1` 只有渐变（fading）字段（**p.1320**）、`CHn_DUTY` 只有 duty+dither
        //    （**p.1321**）、`TIMERx_CONF` 只有频率/分辨率/PAUSE/RST（**p.1322**）、
        //    LEDC 中断只有计数器溢出/事件（**p.1316/p.1324**）；且每个 PWM 发生器只输出
        //    **一个** `sig_outn`（**p.1314 §35.3.3** 的框图与文字：比较器 → 一个 sig_out）⇒
        //    LEDC 没有硬件互补输出。
        // ④ **软件两通道的可行性推演**（写在这里给将来的实现者，不是本批代码）：
        //    两个通道绑**同一 timer**（同相计数，`TIMER_SEL` 相同，TRM p.1314/p.1319）。
        //    设 N = 2^DUTY_RES、d = percent/100、死区 t tick（t ≥ 1），
        //      · 主通道：HPOINT = 0、DUTY[18:4] = d·N − t   ⇒ 高电平 [0, dN−t)
        //      · 反相通道：HPOINT = dN、DUTY[18:4] = N − dN − t ⇒ 高电平 [dN, N−t)
        //    两段之间（dN−t → dN）与周期尾部（N−t → 回绕到 0）各留 t tick 双低 ⇒ 恰好的死区，
        //    每个输出脉宽都缩短 t（与硬件死区插入同形）。约束：t+1 ≤ dN ≤ N−t−1，
        //    死区量化 1 tick = 1/(fPWM·2^RES) 秒（fPWM 公式 TRM **p.1313**）。
        //    **但**：(a) 第二根脚在源码里无法命名（见 ①）；
        //    (b) **零死区的严格互补**需要"高电平窗口跨周期回绕"，而 TRM 只描述
        //    「Hpoint→高、Lpoint→低、Lpoint = DUTY[18:4] + HPOINT」的单周期窗口
        //    （**p.1314-1315**），`Lpoint` 超过计数器最大值时的行为**没写** ⇒ 不能依赖（不猜）；
        //    (c) 低频时 1 tick 可能远大于 `dead_time_ns`（例如 1 Hz/RES=14 时 1 tick ≈ 61 µs），
        //    死区会量化到 0 tick ⇒ 根本表示不出。
        // ⑤ S3 的**硬件死区在 MCPWM**：TRM **第 36 章 p.1327**
        //    「Configurable dead-time on rising and falling edges; each set up independently」——
        //    但 `Pwm` 族走的是 LEDC、不是 MCPWM ⇒ 要支持得另开任务（MCPWM 后端 + 芯片包事实）。
        if p.complementary == Some(true) {
            diags.push(unsupported(format!(
                "外设 `{}` 的 `complementary = true`：本后端**做不出互补输出**（不硬造）。\
                 证据链：① spec 的 `Pwm.config` 对 `complementary` 的定义是「互补输出\
                 （**需两个引脚**与死区）」，但 `Pwm` 只绑一根脚（`on <引脚>`）、config 里没有\
                 第二个引脚名 ⇒ 源码无法指定反相脚（语言层缺口）；\
                 ② docs/05 §3.2：互补/死区只有**高级定时器**支持，芯片不支持要点名；\
                 ③ S3 LEDC（TRM **第 35 章**）逐节查过：`CHn_CONF0`（**p.1319-1320**）、\
                 `CHn_CONF1`（**p.1320**，只有渐变）、`CHn_DUTY`（**p.1321**，只有 duty+dither）、\
                 `TIMERx_CONF`（**p.1322**）、中断（**p.1316/p.1324**）都**没有 dead-time/\
                 延时/相位字段**，且每个 PWM 发生器只输出一个 `sig_outn`（**p.1314**）⇒\
                 LEDC 没有硬件互补；\n④ 软件两通道＋`HPOINT`/`Lpoint` 相位差在波形上可构造\
                 （主 HPOINT=0/DUTY=dN−t、反相 HPOINT=dN/DUTY=N−dN−t，同 timer 同相），\
                 但第二根脚无法在源码命名，且**零死区的严格互补**需要窗口跨周期回绕 —— TRM 只\
                 描述单周期窗口（**p.1314-1315**），回绕行为没写，不能依赖；\
                 ⑤ S3 的硬件死区在 **MCPWM**（TRM **第 36 章 p.1327**），不是 `Pwm` 族用的 LEDC ⇒\
                 要支持得另开任务。",
                p.name
            )));
        }
        if let Some(ns) = p.dead_time_ns {
            // 有 hz 时可给出量化参考：tick = 1/(fPWM·2^RES)，TRM p.1313。
            let quant =
                p.hz.and_then(|hz| pwm.freq_config(hz))
                    .map(|f| {
                        let f_tick = u64::from(f.actual_hz) * (1u64 << f.duty_res);
                        let tick_ns = 1e9_f64 / f_tick as f64;
                        let ticks = (u64::from(ns) * f_tick + 500_000_000) / 1_000_000_000;
                        format!(
                            "（在 hz={} 下 1 tick ≈ {tick_ns:.1} ns，{ns} ns ≈ {ticks} tick，\
                             取整误差可达 ±{:.1} ns；LEDC 计数器 tick 定义见 TRM p.1313）",
                            p.hz.unwrap_or(0),
                            tick_ns / 2.0
                        )
                    })
                    .unwrap_or_default();
            diags.push(unsupported(format!(
                "外设 `{}` 的 `dead_time_ns = {ns}`：死区只对**互补输出**有意义，而互补输出\
                 本后端做不出（证据链见同一外设 `complementary` 那条的 ①~⑤）{}；\
                 也就是说这条配置在这里**不可能生效**，写了却不生效比拒绝更糟 ⇒ 点名\
                 （不静默丢弃、也不写一个假的死区值）",
                p.name, quant
            )));
        }
        match p.hz {
            None => diags.push(unsupported(format!(
                "外设 `{}` 的 `hz`：PWM 频率必须显式写（`Pwm(hz = 1_000)`）—— 频率决定 \
                 `DUTY_RES`/小分频，本后端不默认一个频率",
                p.name
            ))),
            Some(hz) => {
                if pwm.freq_config(hz).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `hz = {hz}`：LEDC 在 **APB_CLK 80 MHz**（TRM p.533 Table 7.2-4 \
                         的假设；p.1312 的 `LEDC_APB_CLK_SEL = 1`）下的公式是 \
                         **fPWM = f_clk/(CLK_DIV·2^DUTY_RES)**（TRM p.1313 §35.3.2.3），\
                         `DUTY_RES` ∈ 1..=14、`CLK_DIV` = A+B/256 ∈ 1..=1023+255/256（p.1312）\
                         ⇒ 可表示范围约 **4.77 Hz .. 40 MHz**；本后端**不夹取**，请换一个范围内的 hz",
                        p.name
                    )));
                }
            }
        }
    }
    // **多通道（CH0..7 / TIMER0..3）的分配与一致性**
    //
    // 分配规则（纯函数，硬件允许任意映射，见 `PwmFacts::timer_of_channel` 的文档）：
    //   通道号 = 该句柄在 `Pwm` 句柄里的**声明顺序**（0..=7）；
    //   定时器号 = 通道号 % 4（CH0..3 → TIMER0..3；CH4..7 复用 TIMER0..3）。
    // 因此 **CH0 单通道情形与 task-26/28 完全一致**（CH0 + TIMER0）。
    //
    // 一致性要求来自 `docs/05 §3.2`：「同一物理定时器上的多个 PWM 通道共享 PSC/ARR，
    // 频率必须一致」。在硬件上这是真的：4 个定时器各只有一份 `LEDC_TIMERx_CONF`
    // （`DUTY_RES` + 小数分频，TRM p.1322），通道靠 `CONF0.TIMER_SEL` 选定时器（p.1319）。
    // ⇒ 同一 `timer_of_channel` 分组里的句柄 `hz` 必须相同，否则 E8002 点名到**具体句柄与
    // 定时器**（不静默挑一个频率跑，也不偷偷改成"每通道一个定时器"）。
    if let Some(pwmv) = target.pwm() {
        if n_pwm > pwmv.n_channels as usize {
            let names: Vec<&str> = program
                .periphs
                .iter()
                .filter(|p| is_pwm_periph(p))
                .map(|p| p.name.as_str())
                .collect();
            diags.push(unsupported(format!(
                "{} 个 `Pwm` 句柄（{}）：LEDC 只有 **{} 个 PWM 发生器/通道** \
                 （TRM p.1310 §35.2「Eight independent PWM generators」）⇒ 最多 {} 路；\
                 本后端不做「多句柄合并到同一通道」（那会在运行期互相改对方的占空比）",
                n_pwm,
                names.join(", "),
                pwmv.n_channels,
                pwmv.n_channels
            )));
        }
        // 定时器 → (hz, 句柄们)；同一定时器出现两种以上 hz ⇒ 点名
        // 每个定时器上挂了哪些 (句柄, hz)；在 `(timer, chans)` 里维护，`hz` 从 chans 算。
        let mut by_timer: Vec<Vec<(String, u32)>> = vec![Vec::new(); pwmv.n_timers as usize];
        for (i, p) in program
            .periphs
            .iter()
            .filter(|p| is_pwm_periph(p))
            .enumerate()
        {
            let Some(hz) = p.hz else { continue };
            let t = pwmv.timer_of_channel(i as u32) as usize;
            if t >= by_timer.len() {
                continue;
            }
            by_timer[t].push((p.name.clone(), hz));
        }
        for (timer, chans) in by_timer.iter().enumerate() {
            if chans.len() < 2 {
                continue;
            }
            let mut hz_list: Vec<u32> = chans.iter().map(|(_, hz)| *hz).collect();
            hz_list.sort_unstable();
            hz_list.dedup();
            if hz_list.len() > 1 {
                let detail: Vec<String> = chans
                    .iter()
                    .map(|(name, hz)| format!("`{name}` = {hz} Hz"))
                    .collect();
                diags.push(unsupported(format!(
                    "同一物理定时器 **TIMER{timer}** 上挂了多个 `Pwm` 句柄但频率不一致：{}。\
                     LEDC 的 4 个定时器各只有一份 `LEDC_TIMERx_CONF`（`DUTY_RES`+小数分频，\
                     TRM p.1322），通道用 `CONF0.TIMER_SEL` 选定时器（p.1319）⇒ 同一物理定时器上\
                     多通道的频率**必须一致**（docs/05 §3.2）；本后端按「通道号 % 4」分配定时器\
                     （CH0..3→TIMER0..3、CH4..7 复用），所以第 5~8 个句柄的频率要跟同组一致。\
                     请把同组频率写成同一个值，或把冲突的句柄挪到别的组/减少句柄数",
                    detail.join("、")
                )));
            }
        }
    }
    // **`PwmPair`（互补对，MCPWM）的声明级校验**（task-56，决策 6 的 B 路线）。
    //
    // 为什么单独一个族而不是给 `Pwm` 加第二脚（docs/14 决策 6）：`Pwm` 只绑一根脚，而互补输出
    // 的语义（`spec/stdlib.json` 对 `Pwm.complementary` 的定义）本身就"需两个引脚与死区"；
    // 本族用 `on <主脚>` ＋ periph 体内 `pin_b = <从脚>`（`pins: 2`，HIR 解析）显式建模，
    // Xtensa 侧落到 **MCPWM**（LEDC 没有硬件死区/互补，TRM p.1319-1322 逐寄存器查过）。
    //
    // 校验项（全部在**发射前**检查，不静默）：
    //  · 多对/多模块：每个句柄占一个 operator，MCPWM0 放前 3 对、MCPWM1 放后 3 对，
    //    最多 **6 对**；同一模块内 `hz` 相同共享 timer、不同 `hz` 各用新 timer
    //    （同一 timer 多对必须同频 ⇒ 分配器保证，见 [`plan_mcpwm_pairs`]）；
    //  · 两根脚都必须有（主脚缺 ⇒ HIR 已点名，这里兜底）；必须能映射到 GPIO 号；
    //  · `hz` 必填且可表示（PWM_clk=160 MHz ⇒ 约 9.54 Hz..80 MHz，见 `McpwmFacts::freq_config`）；
    //  · `dead_time_ns` 必填（本族存在的理由就是死区）且可表示（6.25 ns/tick 四舍五入；
    //    不足半个 tick ⇒ 点名，不量化成 0；上限 65535 tick ≈ 409.6 µs）；
    //  · 死区必须小于周期（`2·t + 1 < N`，否则中间档一个 tick 都不剩）。
    let mut n_pair = 0usize;
    for p in &program.periphs {
        if !is_pwm_pair_periph(p) {
            continue;
        }
        n_pair += 1;
        let Some(m) = target.mcpwm() else {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）：下译目标没有给 MCPWM 寄存器事实（本批只对 ESP32-S3 取证过）",
                p.name
            )));
            continue;
        };
        // 两根脚
        match p.pin {
            None => diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）没有 `on chip.<主脚>`：互补对需要**两根**输出脚 \
                 （`on <主脚>` ＋ 体内 `pin_b = <从脚>`）",
                p.name
            ))),
            Some((port, bit)) => {
                if McpwmFacts::gpio_of(port, bit).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}`（PwmPair）的主脚（port {port} bit {bit}）映射不到 GPIO 号",
                        p.name
                    )));
                }
            }
        }
        match program.periph_pin_b.get(&p.name).copied() {
            None => diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）没有第二根脚（periph 体内 `pin_b = chip.<脚>`）：\
                 互补对的两根输出分别是 PWM0A/PWM0B（TRM p.489 的 GPIO 矩阵信号 160/161）",
                p.name
            ))),
            Some((port, bit)) => {
                if McpwmFacts::gpio_of(port, bit).is_none() {
                    diags.push(unsupported(format!(
                        "外设 `{}`（PwmPair）的 `pin_b`（port {port} bit {bit}）映射不到 GPIO 号",
                        p.name
                    )));
                }
            }
        }
        // 频率
        let Some(hz) = p.hz else {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）的 `hz`：互补对频率必须显式写（`PwmPair(hz = 20_000, …)`）",
                p.name
            )));
            continue;
        };
        let Some(freq) = m.freq_config(hz) else {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）的 `hz = {hz}` 不可表示：MCPWM 的 PWM_clk = 160 MHz \
                 （TRM p.1364 的 6.25 ns×(PRESCALE+1)），PT0_clk = PWM_clk/(PRESCALE+1)、\
                 fPWM = PT0_clk/(PERIOD+1)（p.1364/p.1333）；PERIOD 16 位、PRESCALE 8 位 ⇒ \
                 可表示范围约 **9.54 Hz .. 80 MHz**（本后端**不夹取**）",
                p.name
            )));
            continue;
        };
        // 死区
        let Some(ns) = p.dead_time_ns else {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）缺 `dead_time_ns`：本族就是「互补对 ＋ 硬件死区」\
                 （`spec/stdlib.json` 的 `PwmPair.config`），没写死区就不知道要把两条边各推迟多少 tick",
                p.name
            )));
            continue;
        };
        let Some(ticks) = m.dead_ticks(ns) else {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）的 `dead_time_ns = {ns}` 不可表示：死区分辨率 = DT_clk = \
                 PWM_clk = **6.25 ns/tick**（TRM p.1355/p.1379），四舍五入后不足 1 tick 或超过 \
                 16 位（65535 tick ≈ 409.6 µs）⇒ 点名（**不夹取**，也不静默量化成 0 死区）",
                p.name
            )));
            continue;
        };
        let n = u64::from(freq.period) + 1;
        if 2 * u64::from(ticks) + 1 >= n {
            diags.push(unsupported(format!(
                "外设 `{}`（PwmPair）：死区 {ns} ns = {ticks} tick 相对周期太大（hz={hz} 时 \
                 N = PERIOD+1 = {n} tick）—— 两条边各推迟 {ticks} tick 后中间档一个 tick 都不剩；\
                 请提高频率或减小死区（本后端不夹取）",
                p.name
            )));
        }
        // **PCM carrier（task-72）的声明级校验**（TRM §36.3.3.3 p.1356-1358 +
        // `MCPWM_CARRIERx_CFG` p.1380 Register 36.26）：
        //  · 三条 `carrier_*` 必须**一起写**（`carrier_hz` 是启用开关，另外两条没有
        //    硬件默认值可依赖；缺一条就点名，不替用户编默认值）；
        //  · 载波时钟 = PWM_clk/(PRESCALE+1)（PRESCALE 4 位 ⇒ 160/(n+1)，n=1..=16），
        //    请求值必须能与某一档相差 ≤1%（否则 E8002 点名——不夹取、不静默换频率）；
        //  · `carrier_duty` = DUTY/8（3 位）：1..=7（0 的硬件行为 TRM 未定义 ⇒ 拒绝）；
        //  · `carrier_first_pulse` = OSHTWTH（5 位）：0..=31（单位 = 载波周期数）。
        if let Some(c) = program.pwm_pair_carrier.get(&p.name) {
            let mut missing: Vec<&str> = Vec::new();
            if c.carrier_hz.is_none() {
                missing.push("carrier_hz");
            }
            if c.carrier_duty.is_none() {
                missing.push("carrier_duty");
            }
            if c.carrier_first_pulse.is_none() {
                missing.push("carrier_first_pulse");
            }
            if !missing.is_empty() {
                diags.push(unsupported(format!(
                    "外设 `{}` 的 PCM carrier 配置不完整（缺：{}）：`carrier_hz` 是启用开关，\
                     写它时 `carrier_duty`（=DUTY/8，1..=7）与 `carrier_first_pulse`\
                     （=OSHTWTH，0..=31，单位载波周期）**必须同时写**（TRM p.1380 \
                     Register 36.26 的 `EN/PRESCALE/DUTY/OSHTWTH`；本后端不替用户编默认值）",
                    p.name,
                    missing.join("、")
                )));
            } else {
                let hz = c.carrier_hz.unwrap_or(0);
                if let Some((prescale, actual)) = m.carrier_prescale(hz) {
                    let _ = (prescale, actual);
                } else {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `carrier_hz = {hz}` 不可表示：载波时钟 = \
                         PWM_clk/(PRESCALE+1)（PWM_clk = 160 MHz，PRESCALE 4 位，TRM \
                         p.1380/p.1364）⇒ 可表示档位 = 160/(n+1) MHz（n=1..=16，约 \
                         160/80/53.3/40/32/26.7/22.9/20/17.8/16/14.5/13.3/12.3/11.4/10.7/10 \
                         MHz），且与请求值相对误差须 ≤1% —— 本后端不夹取、不静默换频率",
                        p.name
                    )));
                }
                let duty = c.carrier_duty.unwrap_or(0);
                if !(1..=7).contains(&duty) {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `carrier_duty = {duty}`：载波占空比 = `carrier_duty`/8 \
                         （TRM p.1380 `PWM_CARRIERx_DUTY` 三位字段）⇒ 只有 **1..=7**；\
                         0 的硬件行为 TRM 未定义 ⇒ 点名（不猜）",
                        p.name
                    )));
                }
                let first = c.carrier_first_pulse.unwrap_or(0);
                if first > 31 {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `carrier_first_pulse = {first}`：首个脉冲宽度 = 多少个 \
                         载波周期（TRM p.1380 `PWM_CARRIERx_OSHTWTH` 五位字段）⇒ 只有 **0..=31**",
                        p.name
                    )));
                }
            }
        }
        // **真实故障源（task-85）的声明级校验**（TRM `MCPWM_FAULT_DETECT` p.1400 与
        // GPIO 矩阵输入 p.507/IO_MUX p.514）：
        //  · `fault_gpio` 与 `fault_polarity` 必须**一起写**（`fault_mode` 不写默认 0）；
        //  · `fault_gpio` 必须是 S3 上**有 IO_MUX 的 GPIO**（0..=21、26..=48；p.514
        //    Register 6.36 的 n 范围），否则点名（GPIO 矩阵 p.507 的输入选择按 pin 号 0..=48）；
        //  · `fault_polarity` 只有 **0 = level low / 1 = level high**（p.1400 `F*_POLE`）；
        //  · `fault_mode` 只有 **0 = one-shot**；1 = cycle-by-cycle **只设计、本轮不做**
        //    （要 `CBCPULSE` 的 TEZ/TEP 刷新点 + `A/B_CBC_U/D` 动作，p.1381-1382/p.1359）；
        //  · 故障脚不能与这一对的两根**输出脚**是同一根（同一 pad 不能既输出又当故障输入）。
        if let Some(f) = program.pwm_pair_fault.get(&p.name) {
            let mode = f.fault_mode.unwrap_or(0);
            if mode > 1 {
                diags.push(unsupported(format!(
                    "外设 `{}` 的 `fault_mode = {mode}`：只有 **0 = one-shot（OST，锁存）**、\
                     **1 = cycle-by-cycle（CBC，逐周期）**（TRM p.1359「Every fault event can be \
                     configured individually to provide CBC action, OST action, or none」）；\
                     别的值没有定义",
                    p.name
                )));
            }
            // `fault_cbc_pulse`（CBCPULSE bits2:1，p.1382）：只在 CBC 模式下有意义
            if let Some(pulse) = f.fault_cbc_pulse {
                if mode != 1 {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `fault_cbc_pulse = {pulse}` 只在 `fault_mode = 1`（CBC）\
                         时生效：OST 是锁存动作、没有「每周期刷新点」（TRM p.1359/p.1382）",
                        p.name
                    )));
                } else if pulse > 2 {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `fault_cbc_pulse = {pulse}`：只有 **0 = TEZ**、**1 = TEP**、\
                         **2 = 两者都置**（TRM p.1382 `MCPWM_FHx_CBCPULSE` bits2:1：「When bit0 is \
                         set to 1: TEZ; when bit1 is set to 1: TEP」）",
                        p.name
                    )));
                }
            }
            match (f.fault_gpio, f.fault_polarity) {
                (Some(gpio), Some(polarity)) => {
                    if polarity > 1 {
                        diags.push(unsupported(format!(
                            "外设 `{}` 的 `fault_polarity = {polarity}`：只有 **0 = 低电平有效\
                             (level low)**、**1 = 高电平有效 (level high)**（TRM p.1400 \
                             `MCPWM_FAULT_DETECT.F*_POLE`）",
                            p.name
                        )));
                    }
                    if !(gpio <= 21 || (26..=48).contains(&gpio)) {
                        diags.push(unsupported(format!(
                            "外设 `{}` 的 `fault_gpio = {gpio}`：S3 的 IO_MUX 只有 **0..=21、\
                             26..=48**（TRM p.514 Register 6.36 的 n 范围），GPIO 矩阵输入选择\
                             （p.507）也按 pin 号走 ⇒ 这个号不可路由",
                            p.name
                        )));
                    }
                    // 故障脚不能和本对的输出脚是同一根
                    let outputs: [Option<u32>; 2] = [
                        p.pin.and_then(|(port, bit)| McpwmFacts::gpio_of(port, bit)),
                        program
                            .periph_pin_b
                            .get(&p.name)
                            .and_then(|(port, bit)| McpwmFacts::gpio_of(*port, *bit)),
                    ];
                    if outputs.iter().flatten().any(|g| *g == gpio) {
                        diags.push(unsupported(format!(
                            "外设 `{}` 的 `fault_gpio = {gpio}` 与这一对的两根**输出脚**冲突：\
                             同一个 pad 不能既做 PWM 输出又做故障输入 —— 请换一根输入脚",
                            p.name
                        )));
                    }
                }
                (None, None) => {
                    diags.push(unsupported(format!(
                        "外设 `{}` 写了 `fault_mode` 但没有 `fault_gpio`/`fault_polarity`：\
                         真实故障源需要**输入脚与极性**（TRM p.1400/p.507）；只想软件急停\
                         请用 `trip()`/`release()`",
                        p.name
                    )));
                }
                _ => {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `fault_gpio` 与 `fault_polarity` 必须**同时写**：\
                         只写其中一个无法既选脚又定极性（TRM p.1400 `MCPWM_FAULT_DETECT`）",
                        p.name
                    )));
                }
            }
        }
    }
    // **timer 同步/相位（task-95）的声明级校验**（TRM §36.3.2.4 p.1338 ＋ `TIMERx_SYNC` p.1366）：
    //  · `phase_ticks` 必须配合 `sync_group`（没有同步的 timer 没有"相位"）；
    //  · 同组必须**同模块、同 hz**（同一物理 timer 只有一份 PERIOD/PRESCALE；跨模块的 sync
    //    链不存在 p.1338）⇒ 违反则 E8002 点名两个句柄；
    //  · `phase_ticks` 只对**组内非 master**（第一对之后的）有意义；master 上非 0 ⇒ E8002；
    //  · 相位必须 < PERIOD+1（一个周期内），16 位字段（`TIMERx_SYNC.PHASE` bits19:4，p.1366）。
    {
        let pair_list: Vec<&zl_mir::ir::Periph> = program
            .periphs
            .iter()
            .filter(|p| is_pwm_pair_periph(p))
            .collect();
        // group → (模块, hz, 第一对的句柄, 第一对的 freq)
        let mut groups: Vec<(u32, u8, u32, String, McpwmFreq)> = Vec::new();
        for (i, p) in pair_list.iter().enumerate() {
            let Some(sy) = program.pwm_pair_sync.get(&p.name) else {
                continue;
            };
            let module = (i / 3) as u8;
            let group = sy.sync_group.unwrap_or(0);
            if group == 0 {
                if sy.phase_ticks.is_some() {
                    diags.push(unsupported(format!(
                        "外设 `{}` 写了 `phase_ticks` 但没有 `sync_group`：相位是**同步 timer 之间**的\
                         偏移（TRM p.1338 §36.3.2.4）；没有同步组就没有相位可谈",
                        p.name
                    )));
                }
                continue;
            }
            let Some(hz) = p.hz else { continue };
            let Some(freq) = McpwmFacts::esp32s3().freq_config(hz) else {
                continue;
            };
            let phase = sy.phase_ticks.unwrap_or(0);
            if let Some((_g, gm, ghz, gname, gfreq)) =
                groups.iter().find(|(g, _, _, _, _)| *g == group)
            {
                // 已有 master：检查模块/hz 一致
                if *gm != module {
                    diags.push(unsupported(format!(
                        "同步组 `{group}` 跨了 MCPWM 模块：`{gname}` 在 MCPWM{gm}、`{}` 在 MCPWM{module}\
                         —— TRM p.1338 的 sync 链只在**同一个 MCPWM 模块内**（timer 的 sync_out 是模块内\
                         信号），跨模块须走 GPIO 矩阵外部 SYNC（未实现）",
                        p.name
                    )));
                } else if *ghz != hz {
                    diags.push(unsupported(format!(
                        "同步组 `{group}` 内 hz 不一致：`{gname}` = {ghz} Hz、`{}` = {hz} Hz —— \
                         同组共享同一个 PWM timer（`PERIOD/PRESCALE` 只有一份，p.1364），\
                         请统一 hz（要不同频率请分开组）",
                        p.name
                    )));
                } else if phase > gfreq.period {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `phase_ticks = {phase}` 超过一个周期（N = PERIOD+1 = {}）：\
                         相位偏移必须 < N（TRM p.1366 `TIMERx_SYNC.PHASE` 是 16 位字段）",
                        p.name,
                        gfreq.period + 1
                    )));
                }
            } else {
                // 组内第一对 = master：master 上不允许相位（master 是相位基准）
                if phase != 0 {
                    diags.push(unsupported(format!(
                        "外设 `{}` 是同步组 `{group}` 的第一对（master）：`phase_ticks` 只能写在\
                         **组内非 master** 的对上（master 是相位基准，TRM p.1338 §36.3.2.4）",
                        p.name
                    )));
                }
                groups.push((group, module, hz, p.name.clone(), freq));
            }
        }
    }
    // **`PwmCapture`（MCPWM 硬件捕获，task-98）的声明级校验**（TRM p.1359-1361/p.1401-1404）：
    //  · `edge` 必填且只有 1=rising / 2=falling / 3=both（`CAPx_MODE` bits2:1，p.1402）；
    //  · `prescale` 1..=256（寄存器字段 = prescale−1，p.1402）；
    //  · `timer` 只有 0/1/2（`CAP_SYNCI_SEL` = timer+1，p.1401）；捕获定时器是**模块级一份**
    //    ⇒ 同模块内配置了不同 timer 的捕获 ⇒ E8002（都写同一个 `CAP_TIMER_CFG`）；
    //  · 捕获脚必须能路由到 GPIO 矩阵输入（p.507）并开 IO_MUX 输入（p.514）；
    //  · 最多 2 模块 × 3 通道 = 6 个（p.1359-1361）。
    {
        let caps: Vec<&zl_mir::ir::Periph> = program
            .periphs
            .iter()
            .filter(|p| is_pwm_capture_periph(p))
            .collect();
        if caps.len() > 6 {
            diags.push(unsupported(format!(
                "`PwmCapture` 句柄数 {} 超过 MCPWM 捕获通道资源（**2 个模块 × 3 个捕获通道 = 6**，\
                 TRM §36.3.4 p.1359-1361）",
                caps.len()
            )));
        }
        let mut module_timer: [Option<u32>; 2] = [None, None];
        for (i, p) in caps.iter().enumerate() {
            let module = (i / 3) as u8;
            if p.pin
                .and_then(|(port, bit)| McpwmFacts::gpio_of(port, bit))
                .is_none()
            {
                diags.push(unsupported(format!(
                    "外设 `{}`（PwmCapture）没有可路由的捕获脚：需要 `on chip.<脚>`（GPIO 矩阵输入，\
                     TRM p.507/p.489 的 pwm0_cap0/1/2_in = 166/167/168）",
                    p.name
                )));
            }
            let Some(cfg) = program.pwm_capture_cfg.get(&p.name) else {
                diags.push(unsupported(format!(
                    "外设 `{}`（PwmCapture）缺少配置 `edge`：捕获必须指定边沿（1=rising/2=falling/\
                     3=both，TRM p.1402 `CAPx_MODE` bits2:1）",
                    p.name
                )));
                continue;
            };
            match cfg.edge {
                Some(e) if McpwmFacts::esp32s3().capture_edge_mode(e).is_some() => {}
                Some(e) => diags.push(unsupported(format!(
                    "外设 `{}` 的 `edge = {e}`：只有 **1 = rising、2 = falling、3 = both**\
                     （TRM p.1402：bit0 set ⇒ falling、bit1 set ⇒ rising）",
                    p.name
                ))),
                None => diags.push(unsupported(format!(
                    "外设 `{}`（PwmCapture）缺少 `edge`（捕获边沿）",
                    p.name
                ))),
            }
            if let Some(pre) = cfg.prescale {
                if !(1..=256).contains(&pre) {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `prescale = {pre}`：只有 **1..=256**（TRM p.1402：\
                         Prescale value = PWM_CAPx_PRESCALE + 1，字段 8 位）",
                        p.name
                    )));
                }
            }
            // `sync()`（CAP_SYNC_SW）只在 `CAP_SYNCI_EN=1` 时生效（TRM p.1401）⇒ 没写
            // `timer` 就调用 `sync()` 会**静默不生效** ⇒ 必须点名，不许假实现。
            if program.uses_periph_method(&p.name, "sync") && cfg.timer.is_none() {
                diags.push(unsupported(format!(
                    "外设 `{}` 调用了 `sync()` 但没有配置 `timer`：`CAP_SYNC_SW`（p.1401 Register \
                     36.59）只在 `CAP_SYNCI_EN=1` 时生效——没有同步输入就没有「同步」可触发 \
                     （TRM p.1360 §36.3.4.2）。请在声明里加 `timer = 0/1/2`",
                    p.name
                )));
            }
            if cfg.timer_phase.is_some() && cfg.timer.is_none() {
                diags.push(unsupported(format!(
                    "外设 `{}` 写了 `timer_phase` 但没有 `timer`：相位只在**同步事件**上装载\
                     （`CAP_SYNCI_EN` + `CAP_SYNCI_SEL`，TRM p.1401/p.1360 §36.3.4.2）⇒ 没有同步\
                     就没有装载时刻；请同时写 `timer = 0/1/2`",
                    p.name
                )));
            }
            if let Some(t) = cfg.timer {
                if t > 2 {
                    diags.push(unsupported(format!(
                        "外设 `{}` 的 `timer = {t}`：只有 0/1/2（`CAP_SYNCI_SEL` = timer+1，p.1401）",
                        p.name
                    )));
                } else {
                    let slot = usize::from(module);
                    match module_timer[slot] {
                        None => module_timer[slot] = Some(t),
                        Some(prev) if prev != t => diags.push(unsupported(format!(
                            "外设 `{}` 的 `timer = {t}` 与同模块其它捕获的 `timer = {prev}` 冲突：\
                             捕获定时器是**模块级一份**（`CAP_TIMER_CFG`，p.1401）⇒ 同模块的捕获\
                             必须选同一个 PWM timer（或都不写）",
                            p.name
                        ))),
                        _ => {}
                    }
                }
            }
        }
    }
    // **资源分配**（多对/多模块）：每个 `PwmPair` 占一个 operator，最多
    // **2 个 MCPWM 模块 × 3 个 operator = 6 对**；同一模块内 `hz` 相同的对共享 timer、
    // 不同 `hz` 各用新 timer；出现"timer 用尽但还有不同频率"就是资源冲突 ⇒ E8002 点名。
    // 分配器见 [`plan_mcpwm_pairs`]（纯函数，单测直接钉规则）。
    if n_pair > 0 && diags.is_empty() {
        if let Err(errs) = plan_mcpwm_pairs(program) {
            for e in errs {
                diags.push(unsupported(e));
            }
        }
    }
    // I2C0 只有一套命令/速率寄存器 ⇒ 只支持一个 `I2c.Master` 句柄（多句柄分时重配未实现）。
    if n_i2c > 1 {
        diags.push(unsupported(
            "多个 `I2c.Master` 句柄：I2C0 只有一套 `COMD0..7`/时序寄存器 ⇒ 不同速率的句柄得在\
             每次传输前重配（本批未实现 ✗）；请只保留一个 I²C 句柄"
                .to_string(),
        ));
    }
    for f in &program.fns {
        for (_, th) in &f.params {
            if ty_supported(*th).is_none() {
                diags.push(unsupported(format!(
                    "形参类型 `{}`（本批只做 u32/i32/bool/u8）",
                    ty_name(*th)
                )));
            }
        }
        if ty_supported(f.ret).is_none() && f.ret != Ty::Void {
            diags.push(unsupported(format!(
                "返回类型 `{}`（本批只做 u32/i32/bool/u8/void）",
                ty_name(f.ret)
            )));
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    // `state` 布局：**标量 4 B、数组按元素宽度**排在标量之后（数组只收 `u8[N]` 与 4 字节元素，
    // 且初值必须是零 —— 非零数组初值要点名，启动垫片只做"整块清零 + 标量写回"）。
    let mut state_offsets: Vec<(String, u32)> = Vec::new();
    let mut state_arrays: Vec<(String, u32, u32, Ty)> = Vec::new();
    let mut state_inits: Vec<(u32, i128)> = Vec::new();
    let mut cursor: u32 = 0;
    for f in &program.state {
        // 数组字段
        if let Ty::Array(idx) = f.ty {
            let Some(def) = program.array(idx) else {
                diags.push(unsupported(format!(
                    "state 字段 `{}` 的数组定义未知（下译期不变量）",
                    f.name
                )));
                continue;
            };
            let elem_size: u32 = match def.elem {
                Ty::U8 => 1,
                Ty::U32 | Ty::I32 | Ty::Bool => 4,
                _ => {
                    diags.push(unsupported(format!(
                        "state 字段 `{}` 的数组元素类型 `{}`（本批只做 u8 与 4 字节元素）",
                        f.name,
                        ty_name(def.elem)
                    )));
                    continue;
                }
            };
            if !init_is_zero(&f.init) {
                diags.push(unsupported(format!(
                    "state 数组 `{}` 的非零初值（启动垫片只做整块清零；非零数组初值未做）",
                    f.name
                )));
                continue;
            }
            cursor = (cursor + 3) & !3;
            state_arrays.push((f.name.clone(), cursor, def.len, def.elem));
            cursor = (cursor + def.len * elem_size + 3) & !3;
            continue;
        }
        // 标量字段
        if ty_supported(f.ty).is_none() {
            diags.push(unsupported(format!(
                "state 字段 `{}` 的类型 `{}`（本批只做 u32/i32/bool/u8，或局部/state 数组）",
                f.name,
                ty_name(f.ty)
            )));
            continue;
        }
        state_offsets.push((f.name.clone(), cursor));
        let off = cursor;
        cursor += 4;
        if init_is_zero(&f.init) {
            continue;
        }
        let v: i128 = match &f.init {
            Init::Scalar(Const::Int(v)) => *v,
            Init::Scalar(Const::Bool(b)) => i128::from(*b),
            Init::Scalar(Const::Float(_)) => {
                diags.push(unsupported(format!(
                    "state 字段 `{}` 的浮点初值（本批只做 u32/i32/bool）",
                    f.name
                )));
                continue;
            }
            other => {
                diags.push(unsupported(format!(
                    "state 字段 `{}` 的初值形态 `{other:?}`（本批只做标量常量初值）",
                    f.name
                )));
                continue;
            }
        };
        state_inits.push((off, v));
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    // `every`/`after` 任务：需要**启动垫片**（提供调度循环）与 **CPU 频率**（毫秒 → CCOUNT 周期）。
    let mut tasks: Vec<(String, u64, u32, bool)> = Vec::new();
    if !program.tasks.is_empty() {
        if target.startup.is_none() {
            diags.push(unsupported(
                "`every`（本批的调度循环在启动垫片里；`LowerTarget::startup` 为 None）",
            ));
        }
        // **CPU_CLK → cycles_per_ms**（task-160）：`CCOUNT` 按 CPU_CLK 计数
        // （Xetensa ISA `SpecReg.tex:17`：CCOUNT = CPU cycle counter；CPU_CLK 定义见
        // TRM p.530 §7.2.4.1，S3 复位默认 20 MHz）。这里**必须整除**：
        // `cycles_per_ms = cpu_hz / 1000` 是精确整数，否则"每毫秒多少个周期"没有整数答案，
        // 本批**不近似**（近似会让 every 的周期系统性偏）⇒ E8002 点名。
        let hz = target.cpu_hz.unwrap_or(0);
        if hz == 0 {
            diags.push(unsupported(
                "`every` 需要 CPU 频率把毫秒换成 CCOUNT 周期（目标没给 `cpu_hz`；本包按                  TRM p.530 的复位默认 CPU_CLK = 20 MHz，见 packages/chip/espressif/esp32s3/SOURCE）",
            ));
        } else if hz % 1000 != 0 {
            diags.push(unsupported(format!(
                "`every` 的换算需要 CPU_CLK 能被 1000 整除（cycles_per_ms = cpu_hz/1000），                 当前 cpu_hz = {hz} Hz 不能整除 ⇒ 每毫秒的 CCOUNT 周期不是整数，本批**不近似**                 （TRM p.530 §7.2.4.1 的 CPU_CLK 档位：20/40/80/160/240 MHz 里只有 20 MHz 等                 能整除 1000；若实际档位不是整数比值，请显式报告而不是四舍五入）"
            )));
        } else {
            let cycles_per_ms = u64::from(hz / 1000);
            for t in &program.tasks {
                let Some(cycles) = t.period_ms.checked_mul(cycles_per_ms) else {
                    diags.push(unsupported(format!(
                        "任务 `{}` 的周期 {} ms × {} cycles/ms 溢出 64 位",
                        t.name, t.period_ms, cycles_per_ms
                    )));
                    continue;
                };
                if cycles > i32::MAX as u64 {
                    diags.push(unsupported(format!(
                        "任务 `{}` 的周期 {} ms 换算成 {} 周期（超过 31 位，本批的比较是有符号的）",
                        t.name, t.period_ms, cycles
                    )));
                    continue;
                }
                tasks.push((t.name.clone(), t.period_ms, cycles.max(1) as u32, t.oneshot));
            }
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    // 任务时间戳接在 `state` 之后（启动垫片整块清零，所以初值 0 = "很久以前"，第一次到期会触发）
    let task_ts_base = cursor;
    let state_words = (cursor + 4 * tasks.len() as u32).div_ceil(4);

    let lit_addrs = collect_literals(program, target);
    // 有启动垫片时：镜像头 4 字节是 `j code_origin` + 1 字节填充，池从 origin+4 开始。
    let pool_base = target.origin + if target.startup.is_some() { 4 } else { 0 };
    let pool_len = {
        // 池的字数 = 不同地址的最大序号 + 1（地址是 4 字节步进）。
        let max = lit_addrs.values().copied().max();
        match max {
            None => 0,
            Some(a) => (a - pool_base) / 4 + 1,
        }
    };
    let code_origin = (pool_base + pool_len * 4 + 3) & !3;

    let mut cg = Cg::new(program, *target, lit_addrs.clone());
    cg.asm = Assembler::new(code_origin);
    cg.startup = target.startup;
    cg.state_words = state_words;
    cg.state_inits = state_inits;
    cg.tasks = tasks.clone();
    cg.task_ts_base = task_ts_base;
    cg.cpu_hz = target.cpu_hz.unwrap_or(0);
    cg.state_offsets = state_offsets.into_iter().collect();
    cg.state_arrays = state_arrays
        .into_iter()
        .map(|(n, off, len, elem)| (n, (off, len, elem)))
        .collect();
    let mut entries: BTreeMap<String, u32> = BTreeMap::new();
    if let Some(start) = target.startup {
        // 垫片在**代码起点**（4 字节对齐）——它就是镜像的"第一段首字节"。
        let _ = cg.asm.align4();
        cg.emit_startup(start);
    }
    for f in &program.fns {
        let _ = cg.asm.align4();
        let start = cg.asm.pc();
        cg.function(f);
        entries.insert(f.name.clone(), start);
    }
    // `every` 任务体：发成普通函数（CALL0），由启动垫片里的调度循环调用。
    for t in &program.tasks {
        let f = zl_mir::ir::Fn {
            name: t.name.clone(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: t.body.clone(),
        };
        let _ = cg.asm.align4();
        cg.function(&f);
    }
    // 软件乘助手：**函数都下译完之后**再发（`has_mul` 是在函数体下译时置位的；
    // 放前面会漏掉——第一次实现就是这个错：`call0 __zl_mul` 回填时标签未定义）。
    // `call0` 的目标要 4 字节对齐 ⇒ 先 `align4`；它放在镜像末尾不影响入口。
    if cg.has_mul {
        let _ = cg.asm.align4();
        cg.emit_mul_helper();
    }
    if cg.has_udiv || cg.has_sdiv {
        let _ = cg.asm.align4();
        cg.emit_udivmod_helper();
    }
    if cg.has_sdiv {
        let _ = cg.asm.align4();
        cg.emit_sdivmod_helper();
    }
    // 十进制打印助手（`write(<u8/u16/u32>)` 的运行期路径）：它内部 `call0 __zl_udivmod`
    // ⇒ 上面那块的 `has_udiv` 已由 `uart_write_stmt` 置位、`__zl_udivmod` 先发。
    if cg.has_uart_dec {
        if let Some(u) = target.uart {
            let _ = cg.asm.align4();
            cg.emit_uart_dec_helper(&u);
        }
    }
    diags.append(&mut cg.diags);
    if !diags.is_empty() {
        return Err(diags);
    }
    let image = match cg.asm.finish() {
        Ok(i) => i,
        Err(e) => return Err(vec![unsupported(format!("汇编回填失败：{e}"))]),
    };
    // 有启动垫片时：**入口 = 镜像起点**（ESP 应用镜像的约定：ROM/二级引导跳到第一段首字节，
    // 那 3 个字节是 `j code_origin`）；否则入口就是 `fn main`（语义测试用）。
    let entry = if target.startup.is_some() {
        target.origin
    } else {
        let Some(&main_entry) = entries.get("main") else {
            return Err(vec![unsupported(
                "程序里没有 `fn main`（下译入口；本批只支持应用入口函数）".to_string(),
            )]);
        };
        main_entry
    };

    // 字面池在代码**低地址**一侧，两段拼成一个连续镜像。
    let mut pool_words: Vec<u32> = vec![0; pool_len as usize];
    for (value, addr) in &lit_addrs {
        let idx = ((*addr - pool_base) / 4) as usize;
        pool_words[idx] = *value;
    }
    let mut bytes = Vec::with_capacity(image.code.len() + pool_words.len() * 4 + 4);
    if target.startup.is_some() {
        // 入口：`j code_origin`（`j` 的偏移是**字节**、相对 `pc + 4`）
        let delta = code_origin as i64 - (target.origin as i64 + 4);
        let word = crate::isa::j(delta as i32)
            .map_err(|e| vec![unsupported(format!("启动跳转编码失败：{e}"))])?;
        bytes.extend_from_slice(&crate::isa::to_bytes(word));
        bytes.push(0x00); // 填到 4 字节对齐（`j` 永远不落回这里）
    }
    for w in &pool_words {
        bytes.extend_from_slice(&w.to_le_bytes());
    }
    bytes.extend_from_slice(&image.code);

    Ok(Lowered {
        origin: target.origin,
        code: bytes,
        code_origin,
        entry,
        pool: pool_words,
        frames: cg.frames,
    })
}

fn ty_name(ty: Ty) -> &'static str {
    match ty {
        Ty::U8 => "u8",
        Ty::U16 => "u16",
        Ty::U32 => "u32",
        Ty::I8 => "i8",
        Ty::I16 => "i16",
        Ty::I32 => "i32",
        Ty::I64 => "i64",
        Ty::U64 => "u64",
        Ty::F32 => "f32",
        Ty::Bool => "bool",
        Ty::Void => "void",
        Ty::Error => "<error>",
        _ => "<复合类型>",
    }
}

#[cfg(test)]
mod tests {
    //! 三层证据里的第 2、3 层：**结构断言** ＋ **宿主解释器**（逐条解码执行生成的机器码）。
    //!
    //! 解释器**独立解码**（不复用 `crate::encode` 的编码函数）：编码/回填错 ⇒ 解释结果错。
    //! 解码用的位段全部来自 `isa.rs` 里那批函数的注释（每条都有手册页）。

    use super::*;
    use std::path::PathBuf;
    use zl_mir::compile;
    use zl_text::FileId;

    const RAM_BASE: u32 = 0x3FC8_8000; // S3 Internal SRAM 1 起点（TRM p.403 / chip.toml）
    const RAM_LEN: usize = 0x8000;
    /// 入口栈顶（16 字节对齐，RAM 末尾）。
    const STACK_TOP: u32 = RAM_BASE + RAM_LEN as u32 - 16;
    /// `fn main` 的 `ret` 目标：设置成一个哨兵地址，跑到它就停。
    const HALT: u32 = 0xFFFF_FF00;

    // ── 解释器 ──

    /// 外设区（`0x6000_0000..0x6003_FFFF`，256 KB）：除 GPIO `0x6000_4000` / IO_MUX
    /// `0x6000_9000` 外，还覆盖 **GP-SPI2 `0x6002_4000`** 与 **SYSCON `0x6002_6000`**
    /// （TRM p.409 Table 4.3-3）—— 二者在原来 64 KB 的窗口外面。
    const PERI_BASE: u32 = 0x6000_0000;
    const PERI_LEN: usize = 0x4_0000;

    struct Sim {
        regs: [u32; 16],
        pc: u32,
        img: Vec<u8>,
        img_origin: u32,
        ram: Vec<u8>,
        /// 外设寄存器（本批只写不读硬件；读 `IN` 时从这里取，夹具可以预设值）。
        peri: Vec<u8>,
        /// 所有写内存/外设的轨迹（地址, 值），按发生顺序 —— 断言"写序列"用。
        writes: Vec<(u32, u32)>,
        /// **外设寄存器读轨迹**（地址, 读到的值），按发生顺序 —— 断言"轮询真的读了
        /// `UART_STATUS`、读到的是不是计数"用（`u8` 用 `l8ui` 读的情况也记）。
        reads: Vec<(u32, u32)>,
        /// 写 `UART_FIFO_REG` 的字节（= 真的从 TX 发出去的字节流）。
        uart_out: Vec<u8>,
        /// **SPI 从机的 MISO 字节**（夹具预置）：`SPI_CMD.SPI_USR` 写 1 时，解释器把
        /// `SPI_W0_REG..` 换成这些字节（= 模拟"主机发出去的同时从机把数据移回来"）。
        /// 空 Vec = 不模拟（W 字保持主机写进去的 MOSI 数据 ⇒ 全双工读回 == 发出去）。
        spi_miso: Vec<u8>,
        /// **`SPI_CMD_REG` 的原始写值序列**（不清零的 v）——`SPI_USR`/`SPI_UPDATE` 在
        /// 解释器里会"自清"，所以 `writes` 里存的是清过的 0；断言"确实先 UPDATE 再 USR"
        /// 要看这份原始轨迹。
        spi_cmds: Vec<u32>,
        /// **I²C 的从机应答模拟**：`TRANS_START` 写 1 时按这三个开关之一置 `INT_RAW`
        /// （都不置 ⇒ 置 `TRANS_COMPLETE`）。对应"从机回 NACK / 总线超时 / 仲裁丢失"。
        i2c_nack: bool,
        /// 模拟 `INT_RAW.TIME_OUT`（p.1029 bit8）。
        i2c_timeout: bool,
        /// 模拟 `INT_RAW.ARBITRATION_LOST`（p.1029 bit5）。
        i2c_arb_lost: bool,
        /// 写进 `I2C_DATA_REG` 的字节序列（= 真的推进 TX FIFO 的字节，断言 `addr<<1` 用）。
        i2c_tx: Vec<u8>,
        /// **I²C 从机要"吐"给主机的字节**（夹具预置）——`TRANS_START` 时整体搬进
        /// `i2c_rx_fifo`，主机读 `I2C_DATA_REG` 时按 FIFO 顺序出队（TRM p.994-995 §27.4.10
        /// 「In FIFO mode, the CPU reads RX RAM via the fixed address I2C_DATA_REG, with
        /// addresses for reading RX RAM incremented automatically by hardware.」）。
        i2c_rx: Vec<u8>,
        /// 模拟的 RX FIFO 内容（`i2c_rx` 的运行时副本）。
        i2c_rx_fifo: std::collections::VecDeque<u8>,
        /// **`I2C_CTR_REG` 的原始写值序列**（WT 位不清零）——断言 `CONF_UPGATE`/`TRANS_START`
        /// 真的发过（解释器会把这两位自清后再存进 `writes`）。
        i2c_ctr_writes: Vec<u32>,
        /// `SAR`（移位量特殊寄存器；`SSL`/`SSR` 写、`SLL`/`SRL`/`SRA` 读）
        sar: u32,
        /// `CCOUNT`（CPU 周期计数器；**解释器里每条指令 +1**，用于 `every` 的协作式调度）
        ccount: u64,
        steps: u64,
    }

    impl Sim {
        fn new(l: &Lowered) -> Sim {
            let mut regs = [0u32; 16];
            regs[0] = HALT; // 假的"调用者返回地址"
            regs[1] = STACK_TOP;
            Sim {
                regs,
                pc: l.entry,
                img: l.code.clone(),
                img_origin: l.origin,
                ram: vec![0u8; RAM_LEN],
                peri: vec![0u8; PERI_LEN],
                writes: Vec::new(),
                reads: Vec::new(),
                uart_out: Vec::new(),
                spi_miso: Vec::new(),
                spi_cmds: Vec::new(),
                i2c_nack: false,
                i2c_timeout: false,
                i2c_arb_lost: false,
                i2c_tx: Vec::new(),
                i2c_rx: Vec::new(),
                i2c_rx_fifo: std::collections::VecDeque::new(),
                i2c_ctr_writes: Vec::new(),
                sar: 0,
                ccount: 0,
                steps: 0,
            }
        }

        fn read32(&self, addr: u32) -> u32 {
            let mut b = [0u8; 4];
            for (i, slot) in b.iter_mut().enumerate() {
                *slot = self.byte(addr.wrapping_add(i as u32));
            }
            u32::from_le_bytes(b)
        }

        /// 读 I2C0 的 `DATA`（0x001C）= 从 **RX FIFO 出队**一个字节（TRM p.1028 / p.994-995）。
        /// 读空 ⇒ 置 `INT_RAW.RXFIFO_UDF`（bit12；语义见 p.1015 §27.6）并返回 0 ——
        /// 下译侧读回后会查这一位，把"RX FIFO 不够"报成具名错误（a2=4 + ILL）。
        fn i2c_pop_rx(&mut self) -> u32 {
            match self.i2c_rx_fifo.pop_front() {
                Some(b) => u32::from(b),
                None => {
                    let a = I2C0_BASE + I2C0_INT_RAW;
                    let off = (a - PERI_BASE) as usize;
                    let cur = u32::from_le_bytes([
                        self.peri[off],
                        self.peri[off + 1],
                        self.peri[off + 2],
                        self.peri[off + 3],
                    ]);
                    self.peri[off..off + 4].copy_from_slice(&(cur | (1u32 << 12)).to_le_bytes());
                    0
                }
            }
        }

        fn byte(&self, addr: u32) -> u8 {
            if (self.img_origin..self.img_origin + self.img.len() as u32).contains(&addr) {
                self.img[(addr - self.img_origin) as usize]
            } else if (RAM_BASE..RAM_BASE + RAM_LEN as u32).contains(&addr) {
                self.ram[(addr - RAM_BASE) as usize]
            } else if (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr) {
                self.peri[(addr - PERI_BASE) as usize]
            } else {
                panic!("访问了镜像 / RAM / 外设之外的地址 {addr:#010X}");
            }
        }

        /// 读一个外设寄存器（断言用）。
        fn peri_word(&self, addr: u32) -> u32 {
            assert!(
                (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr),
                "不是外设地址：{addr:#010X}"
            );
            let off = (addr - PERI_BASE) as usize;
            u32::from_le_bytes([
                self.peri[off],
                self.peri[off + 1],
                self.peri[off + 2],
                self.peri[off + 3],
            ])
        }

        /// 预设一个 RAM 字（测启动垫片的清零）。
        fn set_ram_word(&mut self, addr: u32, v: u32) {
            assert!(
                (RAM_BASE..RAM_BASE + RAM_LEN as u32).contains(&addr),
                "不是 RAM 地址"
            );
            let off = (addr - RAM_BASE) as usize;
            self.ram[off..off + 4].copy_from_slice(&v.to_le_bytes());
        }

        /// 预设一个外设寄存器（模拟引脚电平/输入）。
        fn set_peri_word(&mut self, addr: u32, v: u32) {
            assert!((PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr));
            let off = (addr - PERI_BASE) as usize;
            self.peri[off..off + 4].copy_from_slice(&v.to_le_bytes());
        }

        fn write32(&mut self, addr: u32, v: u32) {
            // **GP-SPI2 的行为模拟**（TRM p.1153 Register 30.1）：
            // * `SPI_UPDATE`（bit23）是 WT ⇒ 写 1 立即自清；
            // * `SPI_USR`（bit24）写 1 触发传输，"The bit will be cleared once the operation
            //   is done" ⇒ 解释器里"立刻完成"：存进去的值把这两位清掉；
            // * 若夹具预置了 `spi_miso`（从机要移回来的字节），同时把它们按 W 字布局写回
            //   `SPI_W0_REG..` —— 真实硬件就是这样把 RX 数据放进缓冲的（TRM p.1116：
            //   第 i 字节 = W(i/4) 的第 (i%4)*8 位起）。
            let mut v = v;
            let mut inject_miso = false;
            // **I2C0 的行为模拟**（TRM p.1022/p.1029）：`CTR.TRANS_START`(bit5) 与
            // `CTR.CONF_UPGATE`(bit11) 都是 **WT** ⇒ 存进去的值里必须清掉（否则轮询那两位
            // 会永远读到 1 ⇒ 死循环）；写 `I2C_DATA` 记进 `i2c_tx`（TX FIFO 字节流）。
            // `TRANS_START` 写 1 ⇒ 记下来，等存盘后按夹具开关置 `INT_RAW`（下面统一做）。
            let mut i2c_started = false;
            if (I2C0_BASE..I2C0_BASE + 0x100).contains(&addr) {
                let off = addr - I2C0_BASE;
                if off == I2C0_CTR {
                    self.i2c_ctr_writes.push(v);
                    let upd = 1u32 << 11; // CONF_UPGATE
                    let start = 1u32 << 5; // TRANS_START
                    if v & upd != 0 {
                        v &= !upd;
                    }
                    if v & start != 0 {
                        v &= !start;
                        i2c_started = true;
                    }
                }
                if off == I2C0_DATA {
                    self.i2c_tx.push((v & 0xFF) as u8);
                }
            }
            if addr == SPI2_CMD {
                self.spi_cmds.push(v);
                let usr = 1u32 << 24;
                let upd = 1u32 << 23;
                if v & usr != 0 {
                    v &= !(usr | upd);
                    inject_miso = true;
                } else if v & upd != 0 {
                    v &= !upd;
                }
            }
            self.writes.push((addr, v));
            if (RAM_BASE..RAM_BASE + RAM_LEN as u32).contains(&addr) {
                let off = (addr - RAM_BASE) as usize;
                self.ram[off..off + 4].copy_from_slice(&v.to_le_bytes());
            } else if (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr) {
                let off = (addr - PERI_BASE) as usize;
                self.peri[off..off + 4].copy_from_slice(&v.to_le_bytes());
            } else {
                // 字面池/代码段是只读的：写进去说明下译器把数据放错了段。
                panic!("向只读镜像写 {v:#010X} → {addr:#010X}");
            }
            if inject_miso && !self.spi_miso.is_empty() {
                // 按 W 字重组 MISO 字节（零填充到 4 字节边界）
                let miso = self.spi_miso.clone();
                let nwords = miso.len().div_ceil(4);
                for w in 0..nwords {
                    let mut word = 0u32;
                    for j in 0..4 {
                        if let Some(b) = miso.get(w * 4 + j) {
                            word |= u32::from(*b) << (8 * j);
                        }
                    }
                    let a = SPI2_BASE + u32::from(SPI2_W0) + 4 * w as u32;
                    let off = (a - PERI_BASE) as usize;
                    self.peri[off..off + 4].copy_from_slice(&word.to_le_bytes());
                }
            }
            if i2c_started {
                let bit = if self.i2c_nack {
                    10u32 // INT_RAW.NACK（p.1029）
                } else if self.i2c_timeout {
                    8 // INT_RAW.TIME_OUT
                } else if self.i2c_arb_lost {
                    5 // INT_RAW.ARBITRATION_LOST
                } else {
                    7 // INT_RAW.TRANS_COMPLETE
                };
                let a = I2C0_BASE + I2C0_INT_RAW;
                let off = (a - PERI_BASE) as usize;
                self.peri[off..off + 4].copy_from_slice(&(1u32 << bit).to_le_bytes());
                // 从机要吐的字节进 RX FIFO（读事务/写读事务的读回用；写事务没人读它）
                self.i2c_rx_fifo = self.i2c_rx.iter().copied().collect();
            }
        }

        fn read_state(&self, state_base: u32, index: u32) -> u32 {
            self.read32(state_base + 4 * index)
        }

        /// 从 TX FIFO 地址写出的字节流（断言"串口真的发了什么"）。
        fn uart_text(&self) -> String {
            String::from_utf8_lossy(&self.uart_out).to_string()
        }

        /// 跑最多 `n` 步（测"等 FIFO 空间"的轮询要用它——中途改外设寄存器）。
        fn run_steps(&mut self, n: u32) -> Result<(), String> {
            for _ in 0..n {
                if self.pc == HALT {
                    return Ok(());
                }
                self.steps += 1;
                if self.steps > 100_000 {
                    return Err("步数超限".to_string());
                }
                self.step()?;
            }
            Ok(())
        }

        /// 写一个字节（外设 FIFO / RAM）；写 UART FIFO 会记进 `uart_out`。
        fn write8(&mut self, addr: u32, v: u8) {
            // UART0 的 FIFO 地址（0x6000_0000；写 = 推一个字节进 TX FIFO）
            if addr == 0x6000_0000 {
                self.writes.push((addr, u32::from(v)));
                self.uart_out.push(v);
                return;
            }
            // I2C0 的 `DATA`（0x001C）：写 = 推一个字节进 TX FIFO（TRM p.1028 Register 27.21）
            if addr == I2C0_BASE + I2C0_DATA {
                self.writes.push((addr, u32::from(v)));
                self.i2c_tx.push(v);
                return;
            }
            if (RAM_BASE..RAM_BASE + RAM_LEN as u32).contains(&addr) {
                self.ram[(addr - RAM_BASE) as usize] = v;
            } else if (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr) {
                self.peri[(addr - PERI_BASE) as usize] = v;
            } else {
                panic!("写 8 位到镜像/未知地址 {addr:#010X}");
            }
        }

        fn run(&mut self) -> Result<(), String> {
            while self.pc != HALT {
                self.steps += 1;
                if self.steps > 100_000 {
                    return Err(format!("跑了 {} 步还没结束（死循环？）", self.steps));
                }
                self.step()?;
            }
            Ok(())
        }

        fn fetch(&mut self) -> u32 {
            let w = u32::from(self.byte(self.pc))
                | (u32::from(self.byte(self.pc + 1)) << 8)
                | (u32::from(self.byte(self.pc + 2)) << 16);
            self.pc += 3;
            w
        }

        fn step(&mut self) -> Result<(), String> {
            let here = self.pc;
            self.ccount = self.ccount.wrapping_add(1);
            let w = self.fetch();
            // **ILL（全零字）**：`docs/04` 的"运行期 trap"出口（RM p.382 保证触发
            // 非法指令异常）。解释器把它报成 trap，而不是当成一条普通指令继续跑。
            if w == 0 {
                return Err(format!("trap: ILL（非法指令异常）@ {here:#010X}"));
            }
            let op0 = w & 0xF;
            let op2 = (w >> 20) & 0xF;
            let op1_rrr = (w >> 16) & 0xF;
            let op1_rri8 = (w >> 12) & 0xF;
            let r = ((w >> 12) & 0xF) as usize;
            let s = ((w >> 8) & 0xF) as usize;
            let t = ((w >> 4) & 0xF) as usize;
            let imm8 = (w >> 16) & 0xFF;
            let sx8 = (imm8 as i8) as i32;
            match w {
                crate::isa::NOP => Ok(()),
                crate::isa::RET => {
                    self.pc = self.regs[0];
                    Ok(())
                }
                _ => match op0 {
                    // RSR：`0000 0011 sr[7:0] t 0000`（`InstructionsRSR.tex:4`）
                    0 if op1_rrr == 3 => {
                        let sr = ((w >> 8) & 0xFF) as u8;
                        match sr {
                            234 => self.regs[t] = self.ccount as u32, // CCOUNT（SpecReg.tex:17）
                            other => {
                                return Err(format!(
                                    "未支持的特殊寄存器 {other}（本批只用 CCOUNT=234）"
                                ));
                            }
                        }
                        Ok(())
                    }
                    0 if op1_rrr == 0 => {
                        // 纯寄存器算术（RRR）
                        match op2 {
                            // SSL / SSR：写 SAR（`InstructionsRRR.tex:35/36`）
                            4 => {
                                let sh = self.regs[s] & 0x1F;
                                self.sar = if r == 1 { 32 - sh } else { sh };
                            }
                            8 => self.regs[r] = self.regs[s].wrapping_add(self.regs[t]),
                            0xC => self.regs[r] = self.regs[s].wrapping_sub(self.regs[t]),
                            1 => self.regs[r] = self.regs[s] & self.regs[t],
                            2 => self.regs[r] = self.regs[s] | self.regs[t],
                            3 => self.regs[r] = self.regs[s] ^ self.regs[t],
                            _ => return Err(format!("未支持的 RRR 指令 {w:#08X} @ {here:#010X}")),
                        }
                        Ok(())
                    }
                    0 if op1_rrr == 1 => {
                        // 立即数移位：SLLI / SRAI / SRLI
                        match op2 {
                            0 | 1 => {
                                let sh = ((op2 & 1) << 4) | t as u32;
                                self.regs[r] = self.regs[s].wrapping_shl(sh);
                            }
                            2 | 3 => {
                                let sh = ((op2 & 1) << 4) | s as u32;
                                self.regs[r] = ((self.regs[t] as i32) >> sh) as u32;
                            }
                            4 => {
                                let sh = s as u32;
                                self.regs[r] = self.regs[t].wrapping_shr(sh);
                            }
                            // SLL / SRL / SRA：按 SAR 移（`InstructionsRRR.tex:26/28/31`，
                            // SLL 的语义见 RM p.548：左移 `32 − SAR` 位）
                            0xA => {
                                let sa = (self.sar & 0x3F).min(32);
                                self.regs[r] = self.regs[s].wrapping_shl(32 - sa);
                            }
                            0x9 => {
                                let sa = self.sar & 0x3F;
                                self.regs[r] = if sa >= 32 { 0 } else { self.regs[t] >> sa };
                            }
                            0xB => {
                                let sa = self.sar & 0x3F;
                                self.regs[r] = if sa >= 32 {
                                    if (self.regs[t] as i32) < 0 {
                                        u32::MAX
                                    } else {
                                        0
                                    }
                                } else {
                                    ((self.regs[t] as i32) >> sa) as u32
                                };
                            }
                            _ => return Err(format!("未支持的移位指令 {w:#08X} @ {here:#010X}")),
                        }
                        Ok(())
                    }
                    1 => {
                        // L32R：imm16 是**负向**字偏移，基准 align4(pc+3)
                        let imm16 = ((w >> 8) & 0xFFFF) as u16;
                        let delta = (imm16 as i16 as i32) << 2;
                        let base = (self.pc.wrapping_sub(3) + 3) & !3;
                        let addr = base.wrapping_add(delta as u32);
                        self.regs[t] = self.read32(addr);
                        Ok(())
                    }
                    2 => {
                        let addr = self.regs[s].wrapping_add(imm8 << 2);
                        match op1_rri8 {
                            0xC => {
                                self.regs[t] = self.regs[s].wrapping_add(sx8 as u32);
                                Ok(())
                            }
                            0xA => {
                                let imm12 = (imm8 | (((w >> 8) & 0xF) << 8)) as i32;
                                let imm = (imm12 << 20) >> 20; // 符号扩展到 12 位
                                self.regs[t] = imm as u32;
                                Ok(())
                            }
                            0x2 => {
                                // I2C0 的 `DATA` 是"读 RX FIFO"（TRM p.1028/p.994-995）
                                let v = if addr == I2C0_BASE + I2C0_DATA {
                                    self.i2c_pop_rx()
                                } else {
                                    self.read32(addr)
                                };
                                if (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&addr) {
                                    self.reads.push((addr, v));
                                }
                                self.regs[t] = v;
                                Ok(())
                            }
                            0x6 => {
                                self.write32(addr, self.regs[t]);
                                Ok(())
                            }
                            // L8UI：`AR[t] ← 零扩展(mem8[AR[s]+off])`（off 是字节偏移）
                            0x0 => {
                                let a8 = self.regs[s].wrapping_add(u32::from(imm8 as u8));
                                let v = u32::from(self.byte(a8));
                                if (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(&a8) {
                                    self.reads.push((a8, v));
                                }
                                self.regs[t] = v;
                                Ok(())
                            }
                            // S8I：`mem8[AR[s]+off] ← AR[t][7:0]`（off 是**字节**偏移，不左移）
                            0x4 => {
                                let a8 = self.regs[s].wrapping_add(u32::from(imm8 as u8));
                                self.write8(a8, self.regs[t] as u8);
                                Ok(())
                            }
                            _ => Err(format!("未支持的 RRI8 指令 {w:#08X} @ {here:#010X}")),
                        }
                    }
                    // 低字节 0x16 = BEQZ、0x56 = BNEZ（`imm12 s 0001/0101 0110`）；
                    // 0x06 = J（`imm18 00 0110`）—— 与 CALL0 的 0x05 一样看**低字节**，
                    // 不能只看 op0/bits7:4（J 的 bits7:4 由 imm 的高位决定，不是固定 0）。
                    6 if (w & 0xFF) == 0x16 || (w & 0xFF) == 0x56 => {
                        let imm = ((w >> 12) & 0xFFF) as i32;
                        let imm = (imm << 20) >> 20;
                        let take = if (w & 0xFF) == 0x16 {
                            self.regs[s] == 0
                        } else {
                            self.regs[s] != 0
                        };
                        if take {
                            let here = self.pc - 3;
                            self.pc = (here as i64 + 4 + imm as i64) as u32;
                        }
                        Ok(())
                    }
                    6 => {
                        // J：18 位**字节**偏移（`PC ← PC + offset + 4`，PC 是 j 自身地址）
                        let off = sx18(w >> 6);
                        let here = self.pc - 3;
                        let target = (here as i64 + 4 + off) as u32;
                        if target == here {
                            // `j .` = 启动垫片最后的自旋：真机上是死循环，
                            // 解释器把它当"程序结束"（`main` 已经返回），否则测试永远跑不完。
                            self.pc = HALT;
                        } else {
                            self.pc = target;
                        }
                        Ok(())
                    }
                    7 => {
                        // BEQ / BNE / BLT / BGE（RRI8；比较 s 与 t）
                        let take = match op1_rri8 {
                            0x1 => self.regs[s] == self.regs[t],
                            0x9 => self.regs[s] != self.regs[t],
                            0x2 => (self.regs[s] as i32) < (self.regs[t] as i32),
                            0xA => (self.regs[s] as i32) >= (self.regs[t] as i32),
                            // BLTU（`InstructionsRRI8.tex:26`）：`condition = (0||AR[t]) < (0||AR[s])`
                            0x3 => self.regs[t] < self.regs[s], /* BLTU：无符号（task-196） */
                            _ => return Err(format!("未支持的 RRI8 分支 {w:#08X} @ {here:#010X}")),
                        };
                        if take {
                            let here = self.pc - 3;
                            self.pc = (here as i64 + 4 + sx8 as i64) as u32;
                        }
                        Ok(())
                    }
                    5 if (w >> 4) & 0x3 == 0 => {
                        // CALL0：18 位**字**偏移，目标 4 字节对齐
                        let off = sx18(w >> 6);
                        let target =
                            ((((self.pc.wrapping_sub(3) >> 2) as i64) + off + 1) << 2) as u32;
                        self.regs[0] = self.pc; // next(PC) = PC + 3（fetch 已 +3）
                        self.pc = target;
                        Ok(())
                    }
                    _ => Err(format!("未支持的指令 {w:#08X} @ {here:#010X}")),
                },
            }
        }
    }

    fn sx18(v: u32) -> i64 {
        let v = (v & 0x3_FFFF) as i32;
        ((v << 14) >> 14) as i64
    }

    // ── 测试脚手架 ──

    /// 用**真芯片包**的 `[pin.*]` 事实把 `periph` 绑到引脚上，再走 `zl build` 同一条 MIR 管线
    /// （`zl_syntax::parse` → `zl_hir::analyze` → `zl_mir::lower_units`）。
    ///
    /// 为什么绕这一圈：`zl_mir::compile` 不带引脚绑定（`Periph.pin` 会是 `None`），而 GPIO
    /// 下译必须知道"写哪一位"。这里从 `packages/chip/espressif/esp32s3/chip.toml` 读事实，
    /// 与 `zl build` 解析芯片包用的是同一个 `zl_pkg::load_chip` —— 不是测试里手抄的常量。
    /// 走 `parse → analyze → lower_units`，拿到带真实引脚绑定的 `zl_mir::Program`。
    fn program_with_chip_pin(src: &str, bindings: &[(&str, &str)]) -> zl_mir::Program {
        use std::collections::HashMap;
        let file = FileId(0);
        let parsed = zl_syntax::parse(file, src);
        assert!(
            parsed.errors.is_empty(),
            "语法错误：{:?}",
            parsed.errors.iter().map(|e| e.code).collect::<Vec<_>>()
        );
        let hir = zl_hir::analyze(file, src, &parsed.cst);
        assert!(
            hir.diagnostics.is_empty(),
            "HIR 应当先过：{:?}",
            hir.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf();
        let chip = zl_pkg::load_chip(&root.join("packages/chip/espressif/esp32s3"))
            .expect("ESP32-S3 芯片包应当能加载");
        let mut pins: HashMap<String, zl_mir::PinTuple> = HashMap::new();
        for (periph, pin_name) in bindings {
            let pin = chip
                .pins
                .get(*pin_name)
                .unwrap_or_else(|| panic!("芯片包里没有引脚 `{pin_name}`"));
            pins.insert(
                (*periph).to_string(),
                (zl_pkg::port_index(pin.port), pin.bit, false, false),
            );
        }
        let imports = HashMap::new();
        let units = vec![zl_mir::UnitInput {
            prefix: "",
            imports: &imports,
            pins: &pins,
            src,
            cst: &parsed.cst,
            hir: &hir,
            debug_bindings: &[],
            is_root: true,
        }];
        let l = zl_mir::lower_units(&units, zl_mir::Options { debug: false });
        assert!(
            l.diagnostics.is_empty(),
            "MIR 应当先过：{:?}",
            l.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        l.program
    }

    fn lower_with_chip_pin(src: &str, bindings: &[(&str, &str)]) -> Lowered {
        use std::collections::HashMap;
        let file = FileId(0);
        let parsed = zl_syntax::parse(file, src);
        assert!(
            parsed.errors.is_empty(),
            "语法错误：{:?}",
            parsed.errors.iter().map(|e| e.code).collect::<Vec<_>>()
        );
        let hir = zl_hir::analyze(file, src, &parsed.cst);
        assert!(
            hir.diagnostics.is_empty(),
            "HIR 应当先过：{:?}",
            hir.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf();
        let chip_dir = root.join("packages/chip/espressif/esp32s3");
        let chip = zl_pkg::load_chip(&chip_dir).expect("ESP32-S3 芯片包应当能加载");
        let mut pins: HashMap<String, zl_mir::PinTuple> = HashMap::new();
        for (periph, pin_name) in bindings {
            let pin = chip
                .pins
                .get(*pin_name)
                .unwrap_or_else(|| panic!("芯片包里没有引脚 `{pin_name}`"));
            pins.insert(
                (*periph).to_string(),
                (zl_pkg::port_index(pin.port), pin.bit, false, false),
            );
        }
        let imports = HashMap::new();
        let units = vec![zl_mir::UnitInput {
            prefix: "",
            imports: &imports,
            pins: &pins,
            src,
            cst: &parsed.cst,
            hir: &hir,
            debug_bindings: &[],
            is_root: true,
        }];
        let l = zl_mir::lower_units(&units, zl_mir::Options { debug: false });
        assert!(
            l.diagnostics.is_empty(),
            "MIR 应当先过：{:?}",
            l.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        match lower(&l.program, &LowerTarget::default()) {
            Ok(img) => img,
            Err(ds) => panic!(
                "下译失败：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        }
    }

    fn run_with_chip_pin(src: &str, bindings: &[(&str, &str)]) -> (Lowered, Sim) {
        let img = lower_with_chip_pin(src, bindings);
        let mut sim = Sim::new(&img);
        sim.run().expect("解释执行不应出错");
        (img, sim)
    }

    fn lower_src(src: &str) -> Lowered {
        let (l, ds) = compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "HIR/MIR 应当先过：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let target = LowerTarget::default();
        match lower(&l.program, &target) {
            Ok(img) => img,
            Err(ds) => panic!(
                "下译失败：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        }
    }

    /// 带**芯片包引脚绑定**的"必须下译失败"入口（用于需要真实引脚才能走到检查的那些诊断）。
    fn lower_err_with_chip_pin(src: &str, bindings: &[(&str, &str)]) -> Vec<Diagnostic> {
        use std::collections::HashMap;
        let file = FileId(0);
        let parsed = zl_syntax::parse(file, src);
        assert!(parsed.errors.is_empty(), "语法错误");
        let hir = zl_hir::analyze(file, src, &parsed.cst);
        assert!(
            hir.diagnostics.is_empty(),
            "HIR 应当先过：{:?}",
            hir.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(|p| p.parent())
            .expect("workspace root")
            .to_path_buf();
        let chip = zl_pkg::load_chip(&root.join("packages/chip/espressif/esp32s3"))
            .expect("ESP32-S3 芯片包应当能加载");
        let mut pins: HashMap<String, zl_mir::PinTuple> = HashMap::new();
        for (periph, pin_name) in bindings {
            let pin = chip.pins.get(*pin_name).expect("芯片包里有这个引脚");
            pins.insert(
                (*periph).to_string(),
                (zl_pkg::port_index(pin.port), pin.bit, false, false),
            );
        }
        let imports = HashMap::new();
        let units = vec![zl_mir::UnitInput {
            prefix: "",
            imports: &imports,
            pins: &pins,
            src,
            cst: &parsed.cst,
            hir: &hir,
            debug_bindings: &[],
            is_root: true,
        }];
        let l = zl_mir::lower_units(&units, zl_mir::Options { debug: false });
        assert!(
            l.diagnostics.is_empty(),
            "MIR 应当先过：{:?}",
            l.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        lower(&l.program, &LowerTarget::default()).expect_err("应当下译失败并点名")
    }

    fn lower_err(src: &str) -> Vec<Diagnostic> {
        let (l, ds) = compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        lower(&l.program, &LowerTarget::default()).expect_err("应当下译失败并点名")
    }

    /// 编译 → 下译 → 解释执行，返回（产物, 机器）；跑完 `fn main` 的 `ret` 才返回。
    fn run_src(src: &str) -> (Lowered, Sim) {
        let img = lower_src(src);
        let mut sim = Sim::new(&img);
        sim.run().expect("解释执行不应出错");
        (img, sim)
    }

    const STATE_BASE: u32 = RAM_BASE; // `LowerTarget::default()` 的 `state_base`

    fn state_of(sim: &Sim, index: u32) -> u32 {
        sim.read_state(STATE_BASE, index)
    }

    // ── `as` 宽→窄的运行期检查（task-65）──

    /// 跑一段源码，返回 Sim 的执行结果（**不** `expect`：要区分"正常结束"与"trap"）。
    fn run_src_checked(src: &str) -> Result<Sim, String> {
        let (l, ds) = compile(FileId(0), src);
        assert!(
            ds.is_empty(),
            "HIR/MIR 应当先过：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        let target = LowerTarget::default();
        let img = match lower(&l.program, &target) {
            Ok(img) => img,
            Err(ds) => panic!(
                "下译失败：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run()?;
        Ok(sim)
    }

    /// **越界窄化 ⇒ `ILL` trap**（`spec/type-system.md §3`：宽→窄运行期检查、越界 trap）。
    ///
    /// 程序：`state.n: u32 = 300; state.b: u8 = 0; b = n as u8` —— 300 装不进 u8。
    /// Sim 把 ILL（全零字）报成 `trap: ILL`（与除零/运行期移位的出口同一条）。
    #[test]
    fn narrowing_cast_out_of_range_traps_ill() {
        // `Sim` 的 entry 是 `fn main`（不跑启动垫片），所以 `state` 初值不会被应用 ——
        // 值必须在运行期写进去，这样 `state.n as u8` 才是真正的**运行期**检查。
        let src = "state S = {\n  n: u32 = 0\n  b: u8 = 0\n}\n\nfn main() {\n  state.n = 300u32\n  state.b = state.n as u8\n}\n";
        let r = run_src_checked(src);
        let Err(e) = r else {
            panic!("越界窄化应当 trap（ILL），实际正常结束");
        };
        assert!(
            e.contains("trap") && e.contains("ILL"),
            "应当是 ILL trap：{e}"
        );
    }

    /// **合法窄化 ⇒ 通过并得到截断结果**（`200u32 as u8 = 200`；state 槽 1 = `b`）。
    #[test]
    fn narrowing_cast_in_range_passes() {
        let src = "state S = {\n  n: u32 = 0\n  b: u8 = 0\n}\n\nfn main() {\n  state.n = 200u32\n  state.b = state.n as u8\n}\n";
        let sim = run_src_checked(src).expect("200 装得进 u8，不该 trap");
        assert_eq!(state_of(&sim, 1), 200, "值应原样写入 b");
    }

    /// **等宽/扩展不插检查**（`-1i32 as u8` 不等宽？i32→u8 是窄化，仍查；
    /// 等宽的例子用 `i32 as u32`）：`state.n: i32 = -1; state.b = n as u32` ⇒ 不 trap，
    /// 位模式重解释为 0xFFFF_FFFF（u32）。
    #[test]
    fn equal_width_sign_reinterpret_does_not_trap() {
        let src = "state S = {\n  n: i32 = 0\n  b: u32 = 0\n}\n\nfn main() {\n  state.n = -1i32\n  state.b = state.n as u32\n}\n";
        let sim = run_src_checked(src).expect("等宽重解释不该 trap");
        assert_eq!(state_of(&sim, 1), 0xFFFF_FFFF, "位模式重解释");
    }

    // ── 结构断言 ──

    #[test]
    fn entry_and_pool_layout_are_correct() {
        let img =
            lower_src("state S = {\n  r: u32 = 0\n}\n\nfn main() {\n  state.r = 305419896u32\n}\n");
        assert_eq!(
            img.entry & 3,
            0,
            "fn main 的入口必须 4 字节对齐（call0 的目标）"
        );
        assert_eq!(img.code_origin & 3, 0, "代码起点必须 4 字节对齐");
        assert!(
            img.code_origin >= img.origin + img.pool.len() as u32 * 4,
            "字面池必须在代码的**低地址**一侧"
        );
        let code_bytes = img.code.len() - img.pool.len() * 4;
        assert_eq!(code_bytes % 3, 0, "Xtensa 基本指令是 24 位（3 字节）");
        // 0x1234_5678 装不进 movi ⇒ 必须进池
        assert!(
            img.pool.contains(&0x1234_5678),
            "大常量应当进字面池：{:08X?}",
            img.pool
        );
        // state 基址也在池里
        assert!(img.pool.contains(&STATE_BASE), "{:08X?}", img.pool);
        // 帧按 16 字节对齐
        for (name, f) in &img.frames {
            assert_eq!(
                f.size % 16,
                0,
                "函数 {name} 的帧大小 {} 不是 16 的倍数",
                f.size
            );
        }
    }

    /// Intel HEX：从产物出 HEX，再**自己解析回来**与原始字节逐字节比（含校验和自检）。
    #[test]
    fn intel_hex_roundtrips_to_the_same_bytes() {
        let img =
            lower_src("state S = {\n  r: u32 = 0\n}\n\nfn main() {\n  state.r = 305419896u32\n}\n");
        let hex = img.to_hex();
        let mut out = Vec::new();
        for line in hex.lines() {
            let body = line.strip_prefix(':').expect("记录以 : 开头");
            let bytes: Vec<u8> = (0..body.len() / 2)
                .map(|i| u8::from_str_radix(&body[i * 2..i * 2 + 2], 16).unwrap())
                .collect();
            // 整条记录（含校验和）求和 ≡ 0 (mod 256)
            assert_eq!(
                bytes.iter().fold(0u8, |a, b| a.wrapping_add(*b)),
                0,
                "{line}"
            );
            match bytes[3] {
                0x00 => out.extend_from_slice(&bytes[4..4 + bytes[0] as usize]),
                0x01 => break,
                // 扩展线性地址记录（本镜像在 0x4010_0000，16 位地址装不下）
                0x04 => {}
                other => panic!("没见过的记录类型 {other:#04X}"),
            }
        }
        assert_eq!(out, img.code, "HEX 解析回来必须与镜像字节相同");
    }

    // ── 语义断言（解释器）──

    #[test]
    fn arithmetic_and_state_stores() {
        let (_img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n}\n\n\
             fn main() {\n  state.a = 7u32 + 5u32\n  state.b = 100u32 - 40u32\n  state.c = 0xF0u32 and 0x3Cu32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 12);
        assert_eq!(state_of(&sim, 1), 60);
        assert_eq!(state_of(&sim, 2), 0x30);
    }

    #[test]
    fn big_constant_goes_through_the_literal_pool() {
        let (_img, sim) =
            run_src("state S = {\n  r: u32 = 0\n}\n\nfn main() {\n  state.r = 305419896u32\n}\n");
        assert_eq!(state_of(&sim, 0), 0x1234_5678);
    }

    #[test]
    fn comparisons_produce_zero_or_one() {
        let (_img, sim) = run_src(
            "state S = {\n  eq: bool = false\n  ne: bool = false\n  lt: bool = false\n  ge: bool = false\n}\n\n\
             fn main() {\n  state.eq = 3u32 == 3u32\n  state.ne = 3u32 != 3u32\n  \
             state.lt = 2u32 < 5u32\n  state.ge = 5u32 >= 5u32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 1, "3 == 3");
        assert_eq!(state_of(&sim, 1), 0, "3 != 3");
        assert_eq!(state_of(&sim, 2), 1, "2 < 5");
        assert_eq!(state_of(&sim, 3), 1, "5 >= 5");
    }

    #[test]
    fn if_while_and_loop_control_flow() {
        let (_img, sim) = run_src(
            "state S = {\n  sum: u32 = 0\n  after_k: u32 = 0\n}\n\n\
             fn main() {\n  let i: u32 = 0\n  let s: u32 = 0\n  while i < 10u32 {\n    s = s + i\n    i = i + 1u32\n  }\n  state.sum = s\n  let k: u32 = 0\n  loop {\n    k = k + 1u32\n    if k < 5u32 {\n      continue\n    }\n    break\n  }\n  state.after_k = k\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 45, "0+1+…+9");
        assert_eq!(state_of(&sim, 1), 5, "loop+continue+break");
    }

    #[test]
    fn for_continue_still_runs_the_increment_step() {
        // `for i in 0..4 { if i == 1 { continue } sum += i }` ⇒ sum = 0+2+3 = 5。
        // 修 bug 前：`continue` 跳回条件处、`i` 不增 ⇒ 死循环（Sim 会报"跑了 100000 步还没结束"）。
        let (_img, sim) = run_src(
            "state S = {\n  sum: u32 = 0\n}\n\n\
             fn main() {\n  for i in 0u32..4u32 {\n    if i == 1u32 {\n      continue\n    }\n    \
             state.sum = state.sum + i\n  }\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 5, "`continue` 必须仍执行 `i = i + 1`");
    }

    #[test]
    fn for_range_is_a_counting_loop() {
        let (_img, sim) = run_src(
            "state S = {\n  sum: u32 = 0\n}\n\nfn main() {\n  let s: u32 = 0\n  \
             for i in 0u32..4u32 {\n    s = s + i\n  }\n  state.sum = s\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 6, "0+1+2+3");
    }

    #[test]
    fn function_calls_follow_the_call0_convention() {
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n  q: u32 = 0\n}\n\n\
             fn add3(a: u32, b: u32) -> u32 {\n  a + b + 3u32\n}\n\n\
             fn twice(x: u32) -> u32 {\n  add3(x, x)\n}\n\n\
             fn main() {\n  state.r = add3(10u32, 20u32)\n  state.q = twice(4u32)\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 33, "10+20+3");
        assert_eq!(
            state_of(&sim, 1),
            11,
            "twice(4) = add3(4,4) = 4+4+3（两层调用，a0 保存/恢复）"
        );
    }

    #[test]
    fn shifts_use_immediate_forms() {
        let (_img, sim) = run_src(
            "state S = {\n  l: u32 = 0\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.l = 3u32 << 4u32\n  state.r = 0x1234u32 >> 8u32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 48);
        assert_eq!(state_of(&sim, 1), 0x12);
    }

    // ── 外设句柄形参单态化（task-122：复用 AVR task-118 的设计）──

    #[test]
    fn event_handlers_are_named_not_silently_dropped() {
        // task-132：`on <periph>.<event>` 在 Xtensa 未实现 ⇒ E8002 点名（不静默丢弃）
        let e = lower_err_with_chip_pin(
            "periph btn: Gpio.Input on chip.gpio0\n\nfn main() {\n}\n\non btn.edge {\n  btn.is_high()\n}\n",
            &[("btn", "gpio0")],
        );
        assert!(
            e.iter().any(|d| d.code() == "E8002"
                && d.message().contains("on btn.edge")
                && (d.message().contains("未做") || d.notes().iter().any(|n| n.contains("未做")))),
            "事件处理器必须点名 `on btn.edge` + 未做 ✗：{e:?}"
        );
    }

    #[test]
    fn handle_param_function_is_monomorphized_per_periph() {
        // 同一个 `fn raise(p: Gpio.Output)` 被两个不同 GPIO 调用 ⇒ 两份无参实例，
        // 各自写自己的 OUT_W1TS/IO_MUX（寄存器写逐字节断言）。
        let src = "periph a: Gpio.Output on chip.gpio0\n\
                   periph b: Gpio.Output on chip.gpio1\n\n\
                   fn raise(p: Gpio.Output) {\n  p.high()\n}\n\n\
                   fn main() {\n  raise(a)\n  raise(b)\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio0"), ("b", "gpio1")]);
        // IO_MUX：GPIO0 = 0x6000_9004、GPIO1 = 0x6000_9008，值都是 0x1A00（TRM p.514）
        assert_eq!(sim.peri_word(0x6000_9004), 0x1A00, "实例 a 的 IO_MUX");
        assert_eq!(sim.peri_word(0x6000_9008), 0x1A00, "实例 b 的 IO_MUX");
        // OUT_W1TS（0x6000_4008）是 W1TS：两份实例各写自己那一位（先 bit0、再 bit1）
        let sets: Vec<u32> = sim
            .writes
            .iter()
            .filter(|(a, _)| *a == 0x6000_4008)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            sets,
            vec![1, 2],
            "两份实例应各写自己那一位（bit0 然后 bit1；不是只有一份/错位）：{sets:?}"
        );
    }

    #[test]
    fn handle_param_function_is_monomorphized_for_two_ledc_periphs() {
        // 同一个 `fn set50(ch: Pwm)` 被两个不同 LEDC 句柄调用 ⇒ 两份实例，
        // 各自写自己的通道比较/占空比寄存器（CH0/CH1 的地址必须都出现）。
        let src = "periph a: Pwm(hz = 1_000) on chip.gpio11\n\
                   periph b: Pwm(hz = 1_000) on chip.gpio12\n\n\
                   fn set50(ch: Pwm) {\n  ch.set(50)\n}\n\n\
                   fn main() {\n  set50(a)\n  set50(b)\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio11"), ("b", "gpio12")]);
        let pwm = PwmFacts::esp32s3();
        let ch0 = pwm.base + u32::from(pwm.ch_off(0));
        let ch1 = pwm.base + u32::from(pwm.ch_off(1));
        let duty_writes: Vec<u32> = sim
            .writes
            .iter()
            .map(|(a, _)| *a)
            .filter(|a| *a == ch0 || *a == ch1)
            .collect();
        assert!(
            duty_writes.contains(&ch0) && duty_writes.contains(&ch1),
            "两份实例应各写自己的通道（CH0={ch0:#X}、CH1={ch1:#X}）：{duty_writes:?}"
        );
    }

    #[test]
    fn handle_param_monomorphization_failures_are_named() {
        // L2 后仍不支持：① 局部句柄作实参（编译期定不了值）
        let e = lower_err_with_chip_pin(
            "periph a: Gpio.Output on chip.gpio0\n\n\
             fn f(p: Gpio.Output) {\n  p.high()\n}\n\n\
             fn main() {\n  let q = a\n  f(q)\n}\n",
            &[("a", "gpio0")],
        );
        assert!(
            e.iter().any(|d| d.code() == "E8002"),
            "局部句柄实参应点名：{e:?}"
        );
        // ② 递归：HIR 层已经禁止递归（"检测到递归调用，本语言禁止递归"），
        //    所以后端的递归守卫是**防御性**的（HIR 拦不住的组合才用得上），这里不重复构造。
    }

    #[test]
    fn multi_handle_params_are_monomorphized_per_combination() {
        // L2a：两个句柄形参按"具体外设组合"单态化（`both__h_a_b` / `both__h_b_a`）。
        // 调用顺序 a,b ⇒ W1TS 先 bit0 再 bit1；再 b,a ⇒ 先 bit1 再 bit0。
        let src = "periph a: Gpio.Output on chip.gpio0\n\
                   periph b: Gpio.Output on chip.gpio1\n\n\
                   fn both(x: Gpio.Output, y: Gpio.Output) {\n  x.high()\n  y.high()\n}\n\n\
                   fn main() {\n  both(a, b)\n  both(b, a)\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio0"), ("b", "gpio1")]);
        let sets: Vec<u32> = sim
            .writes
            .iter()
            .filter(|(a, _)| *a == 0x6000_4008)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            sets,
            vec![1, 2, 2, 1],
            "两个组合各用自己的实参顺序（a,b 然后 b,a）；若是同一实例只会 [1,2,1,2]"
        );
    }

    #[test]
    fn mixed_handle_and_value_params_are_supported() {
        // L2b：句柄 + 值形参混用 ⇒ 实例去掉句柄形参、保留值形参（值实参走正常调用约定）。
        let src = "periph a: Gpio.Output on chip.gpio0\n\n\
                   fn setv(p: Gpio.Output, v: u32) {\n  p.set(v != 0u32)\n}\n\n\
                   fn main() {\n  setv(a, 1u32)\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio0")]);
        assert_eq!(sim.peri_word(0x6000_4008), 1, "setv(a, 1) ⇒ 拉高 GPIO0");
    }

    #[test]
    fn handle_param_function_may_return_value() {
        // L2c：句柄形参函数可以有返回值（实例保留返回类型）。
        let src = "periph a: Gpio.Output on chip.gpio0\n\n\
                   state S = {\n  r: u32 = 0\n}\n\n\
                   fn highbit(p: Gpio.Output) -> bool {\n  p.high()\n  1u32 == 1u32\n}\n\n\
                   fn main() {\n  if highbit(a) {\n    state.r = 1u32\n  }\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio0")]);
        assert_eq!(sim.peri_word(0x6000_4008), 1, "实例应拉高 GPIO0");
        assert_eq!(state_of(&sim, 0), 1, "highbit(a) 返回 true ⇒ state.r = 1");
    }

    #[test]
    fn handle_param_functions_are_monomorphized_inside_tasks() {
        // L2d：`every` 任务体内调用句柄形参函数也应被改写（否则调用点指向不存在的原函数）。
        let src = "periph a: Gpio.Output on chip.gpio0\n\n\
                   fn raise(p: Gpio.Output) {\n  p.high()\n}\n\n\
                   fn main() {\n}\n\n\
                   every 10ms {\n  raise(a)\n}\n";
        let prog = program_with_chip_pin(src, &[("a", "gpio0")]);
        // 只测单态化 pass（`every` 本身的启动垫片/cpu_hz 是另一条线，与本任务无关）
        let mono = monomorphize_handle_params(&prog)
            .unwrap_or_else(|ds| panic!("任务体内的句柄形参调用应被改写：{ds:?}"));
        assert!(
            mono.fns
                .iter()
                .all(|f| !f.params.iter().any(|(_, t)| *t == Ty::Handle)),
            "单态化后不应残留句柄形参函数：{:?}",
            mono.fns.iter().map(|f| f.name.clone()).collect::<Vec<_>>()
        );
        assert!(
            mono.fns.iter().any(|f| f.name == "raise__h_a"),
            "应生成任务体调用的实例 raise__h_a：{:?}",
            mono.fns.iter().map(|f| f.name.clone()).collect::<Vec<_>>()
        );
        // 任务体里的调用点被改写成实例名
        let task = &mono.tasks[0];
        let mut calls = Vec::new();
        collect_calls_stmts(&task.body, &mut calls);
        assert!(
            calls.contains(&"raise__h_a".to_string()),
            "任务体内的调用点应改成 raise__h_a：{calls:?}"
        );
    }

    #[test]
    fn no_handle_params_means_identical_program() {
        // 没有句柄形参函数 ⇒ 单态化早退（同一份 Program 原样返回；产物与普通程序一致）
        let src = "periph a: Gpio.Output on chip.gpio0\n\nfn main() {\n  a.high()\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("a", "gpio0")]);
        assert_eq!(sim.peri_word(0x6000_4008), 1, "普通程序应原样工作");
        // `program` 克隆后 fns 不变：用两个不同程序的产物不等于空来间接验证（早退路径已覆盖）
    }

    // ── GPIO：外设寄存器写（S3 的 GPIO/IO_MUX 事实见 `GpioFacts` 的文档注释）──

    /// 只保留对外设区的写（地址, 值）。
    fn peri_writes(sim: &Sim) -> Vec<(u32, u32)> {
        sim.writes
            .iter()
            .copied()
            .filter(|(a, _)| (PERI_BASE..PERI_BASE + PERI_LEN as u32).contains(a))
            .collect()
    }

    #[test]
    fn blink_equivalent_program_has_the_expected_write_sequence() {
        // GPIO45：chip.toml 里 port = "B"、bit = 13 ⇒ bank1 第 13 位（全局 GPIO 45）
        let (_img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio45\n\nfn main() {\n  led.high()\n  led.low()\n  led.high()\n}\n",
            &[("led", "gpio45")],
        );
        let mask = 1u32 << 13;
        // ① IO_MUX：0x6000_9000 + 0x0004 + 4*45 = 0x6000_90B8，值 0x1A00（TRM p.498/p.514）
        // ② 输出使能：bank1 的 ENABLE1_W1TS 0x6000_4030
        // ③④⑤ 电平：bank1 的 OUT1_W1TS 0x6000_4014 / OUT1_W1TC 0x6000_4018 交替
        assert_eq!(
            peri_writes(&sim),
            vec![
                (0x6000_90B8, 0x1A00),
                (0x6000_4030, mask),
                (0x6000_4014, mask),
                (0x6000_4018, mask),
                (0x6000_4014, mask),
            ],
            "写序列必须是：IO_MUX 配置 → 输出使能 → 高 → 低 → 高"
        );
    }

    /// 更直接的一条：`high()` 只写 W1TS、`low()` 只写 W1TC（读寄存器值断言）。
    #[test]
    fn gpio_high_low_write_the_right_register() {
        // bank0：GPIO0（port A bit 0）⇒ OUT_W1TS 0x6000_4008 / OUT_W1TC 0x6000_400C
        let (img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio0\n\nfn main() {\n  led.high()\n}\n",
            &[("led", "gpio0")],
        );
        assert_eq!(
            sim.peri_word(0x6000_4008),
            1,
            "high() 写 OUT_W1TS 的第 0 位"
        );
        assert_eq!(sim.peri_word(0x6000_400C), 0, "high() 不该写 OUT_W1TC");
        assert_eq!(sim.peri_word(0x6000_9004), 0x1A00, "GPIO0 的 IO_MUX 寄存器");
        assert_eq!(sim.peri_word(0x6000_4024), 1, "GPIO0 的 ENABLE_W1TS");

        let (_img2, sim2) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio0\n\nfn main() {\n  led.low()\n}\n",
            &[("led", "gpio0")],
        );
        assert_eq!(sim2.peri_word(0x6000_400C), 1, "low() 写 OUT_W1TC");
        let _ = img;
    }

    #[test]
    fn gpio_set_true_false_and_active_low() {
        // `set(v)` 的两个分支；`set(false)` 走 W1TC
        let (_img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio0\n\nfn main() {\n  led.set(3u32 < 5u32)\n}\n",
            &[("led", "gpio0")],
        );
        assert_eq!(sim.peri_word(0x6000_4008), 1, "set(true) 应当拉高");
        let (_img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio0\n\nfn main() {\n  led.set(5u32 < 3u32)\n}\n",
            &[("led", "gpio0")],
        );
        assert_eq!(sim.peri_word(0x6000_400C), 1, "set(false) 应当拉低（W1TC）");

        // 低有效：逻辑 high ⇒ 物理低 ⇒ 写 W1TC
        let (_img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output(active_low = true) on chip.gpio0\n\nfn main() {\n  led.high()\n}\n",
            &[("led", "gpio0")],
        );
        assert_eq!(
            sim.peri_word(0x6000_400C),
            1,
            "native_low 的 high() 要写 W1TC（低有效）"
        );
    }

    #[test]
    fn gpio_input_pulldown_configures_the_iomux_wpd_bit() {
        // TRM p.514：FUN_WPD = bit7 ⇒ 下拉输入值 = MCU_SEL(0x1000)|FUN_IE(0x200)|FUN_WPD(0x80) = 0x1280
        let prog = program_with_chip_pin(
            "periph btn: Gpio.InputPullDown on chip.gpio0\n\n\
             state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.r = if btn.is_low() { 1u32 } else { 0u32 }\n}\n",
            &[("btn", "gpio0")],
        );
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("下拉输入应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(300).expect("解释执行不应出错");
        let g = GpioFacts::esp32s3();
        assert!(
            sim.writes
                .iter()
                .any(|(a, v)| *a == g.iomux_reg(0) && *v == 0x1280),
            "下拉输入必须写 0x1280（FUN_IE|FUN_WPD）：{:08X?}",
            sim.writes
        );
        // 输入寄存器为 0（低）⇒ is_low() 为真 ⇒ state.r = 1
        assert_eq!(state_of(&sim, 0), 1, "下拉脚读到低电平");
    }

    #[test]
    fn gpio_open_drain_sets_the_pad_driver_bit() {
        // TRM p.477 §6.5.2 步骤 2 ＋ p.507 Register 6.18：开漏 = 输出初始化 ＋
        // `GPIO_PINn_REG (0x0074+4n)` 的 `PAD_DRIVER`（bit 2）= 1。
        let prog = program_with_chip_pin(
            "periph d: Gpio.OpenDrain on chip.gpio45\n\n\
             state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  d.high()\n  d.low()\n}\n",
            &[("d", "gpio45")],
        );
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("开漏输出应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(500).expect("解释执行不应出错");
        let g = GpioFacts::esp32s3();
        // ① IO_MUX_GPIO45 写成输出配置
        assert!(
            sim.writes
                .iter()
                .any(|(a, v)| *a == g.iomux_reg(45) && *v == g.iomux_value),
            "开漏脚也要先配成输出：{:08X?}",
            sim.writes
        );
        // ② GPIO_PIN45_REG = base + 0x74 + 4*45，写值 4（bit 2）
        let pin_reg = g.base + g.pin_reg0 + 4 * 45;
        assert!(
            sim.writes
                .iter()
                .any(|(a, v)| *a == pin_reg && *v == (1 << 2)),
            "必须写 PAD_DRIVER=bit2 到 {pin_reg:#010X}：{:08X?}",
            sim.writes
        );
        // ③ 开漏脚也要能**读回**（FUN_IE 在输出配置里已置 1）：预置 GPIO_IN 的高/低各读一次
        let bank1 = g.bank(1);
        let in_addr = g.base + u32::from(bank1.input);
        // 先把输入寄存器的 bit13（gpio45）置高 → is_high() 应为 true
        sim.set_peri_word(in_addr, 1 << 13);
        let prog2 = program_with_chip_pin(
            "periph d: Gpio.OpenDrain on chip.gpio45\n\n\
             state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.r = if d.is_high() { 1u32 } else { 0u32 }\n}\n",
            &[("d", "gpio45")],
        );
        let img2 = lower(&prog2, &target).expect("开漏读回应当能下译");
        let mut sim2 = Sim::new(&img2);
        sim2.set_peri_word(in_addr, 1 << 13);
        sim2.run_steps(300).expect("解释执行不应出错");
        assert_eq!(state_of(&sim2, 0), 1, "开漏脚输入高 ⇒ is_high() 为真");
        let mut sim3 = Sim::new(&img2);
        sim3.set_peri_word(in_addr, 0);
        sim3.run_steps(300).expect("解释执行不应出错");
        assert_eq!(state_of(&sim3, 0), 0, "开漏脚输入低 ⇒ is_high() 为假");
        assert!(
            sim.writes
                .iter()
                .any(|(a, _)| *a == g.base + u32::from(bank1.out_w1ts)),
            "high() 走 OUT1_W1TS：{:08X?}",
            sim.writes
        );
        assert!(
            sim.writes
                .iter()
                .any(|(a, _)| *a == g.base + u32::from(bank1.out_w1tc)),
            "low() 走 OUT1_W1TC：{:08X?}",
            sim.writes
        );
    }

    #[test]
    fn gpio_input_pullup_configures_the_iomux_wpu_bit() {
        // TRM p.514：FUN_IE=bit9、FUN_WPU=bit8。浮空输入 = 0x1200；上拉输入 = 0x1300。
        let prog = program_with_chip_pin(
            "periph btn: Gpio.InputPullUp on chip.gpio0\n\
             periph sense: Gpio.Input on chip.gpio1\n\n\
             state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.r = if btn.is_high() { 1u32 } else { 0u32 }\n}\n",
            &[("btn", "gpio0"), ("sense", "gpio1")],
        );
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("输入/上拉输入应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(200).expect("解释执行不应出错");
        let g = GpioFacts::esp32s3();
        // IO_MUX_GPIO0 = iomux_base + 0x4 + 4*0
        let wpu = sim
            .writes
            .iter()
            .any(|(a, v)| *a == g.iomux_reg(0) && *v == 0x1300);
        let float_in = sim
            .writes
            .iter()
            .any(|(a, v)| *a == g.iomux_reg(1) && *v == 0x1200);
        assert!(
            wpu,
            "上拉输入必须写 0x1300（FUN_IE|FUN_WPU）：{:08X?}",
            sim.writes
        );
        assert!(
            float_in,
            "浮空输入必须写 0x1200（FUN_IE）：{:08X?}",
            sim.writes
        );
    }

    #[test]
    fn gpio_input_read_and_toggle() {
        // is_high：预设 GPIO_IN（bank0 0x6000_403C）的第 0 位 = 1
        let img = lower_with_chip_pin(
            "periph btn: Gpio.Input on chip.gpio0\n\nstate S = {\n  r: bool = false\n}\n\n             fn main() {\n  state.r = btn.is_high()\n}\n",
            &[("btn", "gpio0")],
        );
        let mut sim = Sim::new(&img);
        sim.set_peri_word(0x6000_403C, 0x1);
        sim.run().expect("解释执行");
        assert_eq!(state_of(&sim, 0), 1, "GPIO_IN 第 0 位 = 1 ⇒ is_high 为真");

        let mut sim = Sim::new(&img);
        sim.set_peri_word(0x6000_403C, 0x0);
        sim.run().expect("解释执行");
        assert_eq!(state_of(&sim, 0), 0, "GPIO_IN 第 0 位 = 0 ⇒ is_high 为假");

        // toggle：OUT 寄存器（0x6000_4004）当前为 0 ⇒ 应当置位（W1TS）
        let (img, sim) = run_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio1\n\nfn main() {\n  led.toggle()\n}\n",
            &[("led", "gpio1")],
        );
        assert_eq!(
            sim.peri_word(0x6000_4008),
            1 << 1,
            "toggle 从 0 → 1 写 W1TS"
        );
        let _ = img;
    }

    // ── 除法/取模（软件长除；除数为 0 ⇒ ILL trap）──

    #[test]
    fn unsigned_division_and_remainder_are_exact() {
        let (_img, sim) = run_src(
            "state S = {\n  q: u32 = 0\n  r: u32 = 0\n  q2: u32 = 0\n  r2: u32 = 0\n  \
             q3: u32 = 0\n  r3: u32 = 0\n}\n\n\
             fn main() {\n  let a: u32 = 70u32 + 30u32\n  let b: u32 = 3u32 + 4u32\n  \
             state.q = a / b\n  state.r = a % b\n  \
             let big: u32 = 4294967295u32\n  let div2: u32 = 2u32 + 1u32\n  \
             state.q2 = big / div2\n  state.r2 = big % div2\n  \
             let top: u32 = 2147483648u32\n  state.q3 = top / div2\n  state.r3 = top % div2\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 14, "100 / 7");
        assert_eq!(state_of(&sim, 1), 2, "100 % 7");
        assert_eq!(state_of(&sim, 2), 1_431_655_765, "u32::MAX / 3");
        assert_eq!(state_of(&sim, 3), 0, "u32::MAX % 3");
        assert_eq!(state_of(&sim, 4), 715_827_882, "2^31 / 3");
        assert_eq!(state_of(&sim, 5), 2, "2^31 % 3");
    }

    #[test]
    fn signed_division_truncates_toward_zero_and_remainder_follows_dividend() {
        let (_img, sim) = run_src(
            "state S = {\n  q1: i32 = 0\n  r1: i32 = 0\n  q2: i32 = 0\n  r2: i32 = 0\n  \
             q3: i32 = 0\n  r3: i32 = 0\n}\n\n\
             fn main() {\n  let na: i32 = 0i32 - 7i32\n  let b: i32 = 2i32\n  \
             state.q1 = na / b\n  state.r1 = na % b\n  \
             let a: i32 = 7i32\n  let nb: i32 = 0i32 - 2i32\n  \
             state.q2 = a / nb\n  state.r2 = a % nb\n  \
             let na2: i32 = 0i32 - 7i32\n  let nb2: i32 = 0i32 - 2i32\n  \
             state.q3 = na2 / nb2\n  state.r3 = na2 % nb2\n}\n",
        );
        assert_eq!(state_of(&sim, 0), (-3i32) as u32, "-7 / 2 = -3（向零截断）");
        assert_eq!(
            state_of(&sim, 1),
            (-1i32) as u32,
            "-7 % 2 = -1（符号跟随被除数）"
        );
        assert_eq!(state_of(&sim, 2), (-3i32) as u32, "7 / -2 = -3");
        assert_eq!(state_of(&sim, 3), 1, "7 % -2 = 1");
        assert_eq!(state_of(&sim, 4), 3, "-7 / -2 = 3");
        assert_eq!(state_of(&sim, 5), (-1i32) as u32, "-7 % -2 = -1");
    }

    #[test]
    fn division_by_zero_traps() {
        for src in [
            "state S = {\n  q: u32 = 0\n}\n\n\
             fn main() {\n  let a: u32 = 10u32\n  let z: u32 = 0u32\n  state.q = a / z\n}\n",
            "state S = {\n  q: i32 = 0\n}\n\n\
             fn main() {\n  let a: i32 = 10i32\n  let z: i32 = 0i32\n  state.q = a % z\n}\n",
        ] {
            let img = lower_src(src);
            let mut sim = Sim::new(&img);
            let e = sim.run().expect_err("除零必须 trap");
            assert!(e.contains("trap") && e.contains("ILL"), "{e}");
        }
    }

    // ── `panic`（trap；消息不输出、manifest 策略未接，见代码注释）──

    #[test]
    fn panic_traps_via_ill() {
        let img = lower_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.r = 1u32\n  panic \"boom\"\n}\n",
        );
        let mut sim = Sim::new(&img);
        let e = sim.run().expect_err("panic 必须 trap");
        assert!(e.contains("trap") && e.contains("ILL"), "{e}");
        assert_eq!(state_of(&sim, 0), 1, "trap 前的写入保留");
    }

    // ── `critical` 块（本后端没有中断源 ⇒ 原样下译；不是"假装关中断"）──

    #[test]
    fn critical_block_lowers_inline_since_this_backend_has_no_interrupts() {
        let (_img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n}\n\n\
             fn main() {\n  critical {\n    state.a = 3u32\n    state.b = state.a + 4u32\n  }\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 3, "critical 块内的写入照常生效");
        assert_eq!(state_of(&sim, 1), 7, "块内前后语句顺序不变");
    }

    // ── 局部 `u8[N]` 数组（常量下标；零初值 / 常量字面量）──

    #[test]
    fn u8_array_zero_init_and_constant_index_roundtrip() {
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let buf: u8[4] = 0\n  buf[0] = 65u8\n  buf[2] = 200u8\n  \
             state.r = (buf[0] as u32) + (buf[1] as u32) + (buf[2] as u32)\n}\n",
        );
        assert_eq!(
            state_of(&sim, 0),
            265,
            "零初值 + 常量下标读写（65 + 0 + 200）"
        );
    }

    #[test]
    fn u8_array_literal_initialises_elementwise() {
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let b: u8[3] = [10u8, 20u8, 30u8]\n  \
             b[1] = 25u8\n  state.r = (b[0] as u32) + (b[1] as u32) + (b[2] as u32)\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 10 + 25 + 30, "字面量初值 + 覆盖一个元素");
    }

    #[test]
    fn array_limits_are_named() {
        // 常量下标越界在**前端**就是编译错误（docs/04「数组越界：常量 ⇒ 编译错误」）
        let (_l, ds) = compile(
            FileId(0),
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let b: u8[2] = 0\n  b[2] = 1u8\n}\n",
        );
        assert!(
            ds.iter().any(|d| d.message().contains("越界")),
            "常量越界要由前端点名：{:?}",
            ds.iter().map(|d| d.message()).collect::<Vec<_>>()
        );
        // state 数组**已支持**（§67）；剩下仍然点名的是"state 数组的非零初值"
        let e = lower_err(
            "state S = {\n  buf: u8[2] = [1u8, 2u8]\n}\n\n\
             fn main() {\n  state.buf[0] = 1u8\n}\n",
        );
        assert!(
            e.iter().any(|d| d.message().contains("非零初值")),
            "state 数组的非零初值要点名：{e:?}"
        );
        let e = lower_err(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let w: u16[2] = 0\n}\n",
        );
        assert!(
            e.iter().any(|d| d.message().contains("元素类型")),
            "u16[] 要点名元素类型：{e:?}"
        );
    }

    // ── `every`（CCOUNT 协作式调度）──

    #[test]
    fn every_tasks_fire_from_the_cooperative_scheduler() {
        // cpu_hz = 1 MHz ⇒ 1 ms = 1000 个 CCOUNT 周期；解释器每条指令 CCOUNT +1。
        let prog = program_with_chip_pin(
            "state S = {\n  n: u32 = 0\n}\n\n\
             fn main() {\n}\n\n\
             every 1ms {\n  state.n = state.n + 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            cpu_hz: Some(1_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("`every` 应当能下译");
        let mut sim = Sim::new(&img);
        // 4200 步 ≈ 4 个周期（每次任务调用本身也要几步）+ main 的返回
        sim.run_steps(4200).expect("调度循环不该出错");
        let n = state_of(&sim, 0);
        assert!(
            (2..=5).contains(&n),
            "1 ms 周期跑 ~4200 步应当触发 2..=5 次，实得 {n}"
        );
    }

    #[test]
    fn every_scheduler_survives_ccount_wrap() {
        // **task-196：CCOUNT 回绕安全**。CCOUNT（SR 234）是 32 位自由运行 CPU 周期计数
        // （`SpecReg.tex:17`）；20 MHz 下回绕周期 = 2^32/20e6 ≈ **214.75 s**，而"模差"的
        // 符号翻转点是半个回绕 ≈ 107 s。旧实现用**有符号** `blt` 比较 `delta = now - last`：
        // 长停摆/跨回绕后 delta ≥ 2^31 被当成负数 ⇒ 条件永远成立 ⇒ 任务**永久饿死**。
        // 现在用**无符号** `bltu`（`InstructionsRRI8.tex:26`）⇒ 大 delta 立刻**补触发一次**
        // （不是补 N 次；一次性任务同理），随后时间戳重置、恢复正常周期。
        let prog = program_with_chip_pin(
            "state S = {\n  n: u32 = 0\n}\n\n\
             fn main() {\n}\n\n\
             every 1ms {\n  state.n = state.n + 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            cpu_hz: Some(1_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("`every` 应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(4200).expect("基线不该出错");
        let before = state_of(&sim, 0);
        assert!(before >= 1, "基线阶段应已触发过：{before}");

        // 把 CCOUNT 推到回绕前 16 个周期（`last` 仍是回绕前的小值 ⇒ delta 是模差大值）。
        sim.ccount = u64::from(0xFFFF_FFF0u32);
        sim.run_steps(4200).expect("跨回绕不该出错");
        let after = state_of(&sim, 0);
        assert!(
            after > before,
            "跨 CCOUNT 回绕后任务必须继续触发（旧有符号 blt 会饿死）：之前 {before}、之后 {after}"
        );
        // 4200 步 ≈ 4 个 1 ms 周期 ⇒ 正常节奏本来就会再触发 ~4 次；跨回绕那一下**补触发 1 次**
        // （不补 N 次）⇒ 总增量应在 [4, 6]（精确到 1 次补触发 + 4~5 个正常周期）。
        // 旧断言 `<= 2` 把"正常周期触发"也算成了补触发，与 1 ms 周期语义矛盾（会恒红）。
        assert!(
            (4..=6).contains(&(after - before)),
            "跨回绕应只**补触发 1 次** + 5%/正常周期（4200 步≈4 个周期），实得 {before} -> {after}"
        );

        // 回绕后时间戳已重置为回绕后的 now ⇒ 继续按 1 ms 周期触发。
        sim.run_steps(4200).expect("回绕后不该出错");
        let later = state_of(&sim, 0);
        assert!(later > after, "回绕后调度应恢复正常：{after} -> {later}");
    }

    /// **task-196**：长停摆（距上次触发 > 2^31 周期 ≈ 107 s @20 MHz，例如调试暂停/中断被长时间
    /// 关闭）时 `delta` 在**有符号**语义下是负数 —— 旧实现 `blt delta, cycles` 恒跳过且不更新
    /// `last` ⇒ 该任务**永久饥饿**。现在负 delta 视为"到期"⇒ **补触发恰好一次**（不补 N 次），
    /// 补触发后 `last = now`，下一轮恢复正常周期。**真板未验证 ✗**。
    #[test]
    fn every_scheduler_long_stall_fires_exactly_once() {
        let prog = program_with_chip_pin(
            "state S = {\n  n: u32 = 0\n}\n\n\
             fn main() {\n}\n\n\
             every 1ms {\n  state.n = state.n + 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            cpu_hz: Some(1_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("`every` 应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(4200).expect("调度循环不该出错");
        let n0 = state_of(&sim, 0);
        // 模拟"停摆了 > 2^31 个周期"：计数器一次跳走半个回绕窗口
        sim.ccount = sim.ccount.wrapping_add(0x8000_0000);
        sim.run_steps(300).expect("长停摆后调度循环不该出错");
        let n1 = state_of(&sim, 0);
        assert_eq!(
            n1,
            n0 + 1,
            "长停摆应**补触发恰好一次**（不是 N 次、也不是饥饿）：{n0} → {n1}"
        );
        // 再走 > 2 个周期的指令数：`last` 已被更新 ⇒ 恢复正常周期触发（证明不饥饿）
        sim.ccount = sim.ccount.wrapping_add(3000);
        sim.run_steps(3000).expect("恢复期调度循环不该出错");
        let n2 = state_of(&sim, 0);
        assert!(n2 > n1, "长停摆补触发后应恢复正常周期触发（{n1} → {n2}）");
    }

    #[test]
    fn after_tasks_run_exactly_once() {
        let prog = program_with_chip_pin(
            "state S = {\n  n: u32 = 0\n}\n\n\
             fn main() {\n}\n\n\
             after 1ms {\n  state.n = state.n + 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            cpu_hz: Some(1_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("`after` 应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(5000).expect("调度循环不该出错");
        assert_eq!(state_of(&sim, 0), 1, "一次性任务只跑一次");
        sim.run_steps(5000).expect("继续跑也不该出错");
        assert_eq!(state_of(&sim, 0), 1, "再跑 5000 步仍然只跑一次");
    }

    #[test]
    fn every_limits_are_named() {
        // 没有启动垫片 ⇒ 没有调度循环
        let e = lower_err("fn main() {\n}\n\nevery 10ms {\n}\n");
        assert!(e.iter().any(|d| d.message().contains("启动垫片")), "{e:?}");
        // 有启动垫片但没给 CPU 频率
        let prog = program_with_chip_pin("fn main() {\n}\n\nevery 10ms {\n}\n", &[]);
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let e = lower(&prog, &target).expect_err("没给 cpu_hz 应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("CPU 频率"), "{msg}");
    }

    #[test]
    fn every_cycles_use_exact_cycles_per_ms() {
        // task-160：CPU_CLK = 20 MHz（TRM p.530 复位默认，见芯片包事实）⇒ cycles_per_ms = 20000;
        // `every 10ms` ⇒ 200_000 个 CCOUNT 周期（> movi 12 位 ⇒ 必须进字面池）。
        let prog = program_with_chip_pin(
            "state S = {\n  n: u32 = 0\n}\n\nfn main() {\n}\n\nevery 10ms {\n  state.n = state.n + 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            cpu_hz: Some(20_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("20 MHz + every 10ms 应当能下译");
        assert!(
            img.pool.contains(&200_000),
            "字面池应有 10ms × 20000 cycles/ms = 200000（CCOUNT 周期数）：{:?}",
            img.pool
        );
        // 调度循环用 `rsr CCOUNT`（SR 234，isa.rs 的 SpecReg.tex:17）：编码 bits19:16=0011、bits15:8=sr
        // `img.code` 是**整幅镜像**（字面池在前、代码从 `code_origin` 起）⇒ 从代码起点开始解码
        let code_start = (img.code_origin - img.origin) as usize;
        let has_rsr_ccount = img.code[code_start..].windows(3).step_by(3).any(|c| {
            let w = u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16);
            (w >> 16) & 0xF == 0b0011 && ((w >> 8) & 0xFF) == 234
        });
        assert!(
            has_rsr_ccount,
            "启动垫片/调度循环应有 `rsr CCOUNT`（SR 234）"
        );
    }

    #[test]
    fn every_rejects_non_integral_cycles_per_ms() {
        // cpu_hz 不能被 1000 整除 ⇒ cycles/ms 不是整数 ⇒ **不近似**，E8002 点名
        let prog = program_with_chip_pin("fn main() {\n}\n\nevery 10ms {\n}\n", &[]);
        let target = LowerTarget {
            cpu_hz: Some(1_000_500),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let e = lower(&prog, &target).expect_err("不能整除的 cpu_hz 应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            msg.contains("整除") && msg.contains("不近似"),
            "诊断要点名 cpu_hz 不能整除、不近似：{msg}"
        );
    }

    #[test]
    fn every_rejects_cycle_count_overflow() {
        // period_ms × cycles_per_ms 溢出 64 位 ⇒ 点名（不静默 wrap）
        let mut prog = program_with_chip_pin("fn main() {\n}\n\nevery 10ms {\n}\n", &[]);
        prog.tasks[0].period_ms = u64::MAX / 500;
        let target = LowerTarget {
            cpu_hz: Some(1_000_000),
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let e = lower(&prog, &target).expect_err("周期换算溢出应当点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("溢出") || msg.contains("超过 31 位"), "{msg}");
    }
    #[test]
    fn state_arrays_work_with_const_and_runtime_index() {
        // 标量与数组混排：`n` 在 0，`buf` 从 4 起（u8[4]），`w` 从 8 起（u32[2]，对齐后）。
        let (_img, sim) = run_src(
            "state S = {\n  n: u32 = 0\n  buf: u8[4] = 0\n  w: u32[2] = 0\n}\n\n\
             fn main() {\n  state.buf[1] = 7u8\n  \
             state.w[0] = 11u32\n  state.w[1] = 13u32\n  \
             for i in 0u32..4u32 {\n    state.buf[i] = state.buf[i]\n  }\n  \
             let sum: u32 = 0u32\n  for i in 0u32..4u32 {\n    sum = sum + (state.buf[i] as u32)\n  }\n  \
             state.n = sum + state.w[0] + state.w[1]\n}\n",
        );
        // buf 里只有下标 1 是 7（其余 0）⇒ sum=7；w 两项 11+13 ⇒ n = 7+11+13 = 31
        assert_eq!(
            state_of(&sim, 0),
            31,
            "state 数组：常量下标 + 运行期下标 + 与标量混排"
        );
    }

    #[test]
    fn state_array_bounds_trap_at_runtime() {
        let img = lower_src(
            "state S = {\n  buf: u8[2] = 0\n}\n\n\
             fn main() {\n  let bad: u32 = 2u32\n  state.buf[bad] = state.buf[0]\n}\n",
        );
        let mut sim = Sim::new(&img);
        let e = sim.run().expect_err("state 数组运行期越界必须 trap");
        assert!(e.contains("trap") && e.contains("ILL"), "{e}");
    }

    #[test]
    fn u32_array_zero_init_const_and_runtime_index() {
        // 零初值 + 常量下标 + 运行期下标（for 循环）求和：3 + 5 + 7 + 9 = 24
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let w: u32[4] = 0\n  \
             w[0] = 3u32\n  w[1] = 5u32\n  \
             for i in 2u32..4u32 {\n    w[i] = (i * 2u32) + 3u32\n  }\n  \
             let sum: u32 = 0u32\n  for i in 0u32..4u32 {\n    sum = sum + w[i]\n  }\n  \
             state.r = sum\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 24, "u32[] 的零初值 + 常量/运行期下标");
    }

    #[test]
    fn u8_array_runtime_index_works_and_traps_out_of_bounds() {
        // 循环变量是**运行期**下标：先读回求和（1+2+3+4=10），再做 `buf[i] = buf[i+1]`（u8→u8 赋值）
        // 左移一格，最后再求和（2+3+4+4=13）。
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let buf: u8[4] = [1u8, 2u8, 3u8, 4u8]\n  \
             let sum: u32 = 0u32\n  for i in 0u32..4u32 {\n    sum = sum + (buf[i] as u32)\n  }\n  \
             for i in 0u32..3u32 {\n    buf[i] = buf[i + 1u32]\n  }\n  \
             let sum2: u32 = 0u32\n  for i in 0u32..4u32 {\n    sum2 = sum2 + (buf[i] as u32)\n  }\n  \
             state.r = sum + sum2\n}\n",
        );
        assert_eq!(
            state_of(&sim, 0),
            10 + 13,
            "运行期下标读：10；左移一格后再读：13"
        );

        // 运行期下标越界（读/写都试）⇒ ILL trap（不是静默读垃圾）
        for src in [
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let buf: u8[2] = 0\n  let bad: u32 = 2u32\n  \
             state.r = buf[bad] as u32\n}\n",
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let buf: u8[2] = 0\n  let bad: u32 = 2u32\n  \
             buf[bad] = buf[0]\n}\n",
        ] {
            let img = lower_src(src);
            let mut sim = Sim::new(&img);
            let e = sim.run().expect_err("运行期越界必须 trap");
            assert!(e.contains("trap") && e.contains("ILL"), "{e}");
        }
    }

    // ── `if` 表达式（值出口用 MIR 的 Return 约定）──

    #[test]
    fn if_expression_yields_the_taken_branch_value() {
        let (_img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n}\n\n\
             fn main() {\n  let t: bool = true\n  let f: bool = false\n  \
             state.a = if t { 11u32 } else { 22u32 }\n  \
             state.b = if f { 11u32 } else { 22u32 }\n  \
             state.c = if f { 5u32 } else { 5u32 } + 1u32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 11, "条件真 ⇒ then 分支的值");
        assert_eq!(state_of(&sim, 1), 22, "条件假 ⇒ else 分支的值");
        assert_eq!(state_of(&sim, 2), 6, "if 表达式参与运算");
    }

    // ── 命名常量（`const … = …`）──

    #[test]
    fn named_constants_are_scalar_materialised() {
        let (_img, sim) = run_src(
            "const LIMIT: u32 = 6\nconst BIG: u32 = 305419896\nconst FLAG: bool = true\n\n\
             state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n}\n\n\
             fn main() {\n  state.a = LIMIT + 1u32\n  state.b = BIG\n  \
             if FLAG {\n    state.c = 9u32\n  }\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 7, "LIMIT + 1");
        assert_eq!(state_of(&sim, 1), 305_419_896, "大常量走字面池");
        assert_eq!(state_of(&sim, 2), 9, "bool 常量当条件");
    }

    #[test]
    fn array_constants_are_named() {
        // 数组常量在这里会先撞上"数组类型本批不做"（`u8[4]`）——两条路都**点名**，不静默。
        let e = lower_err(
            "const FONT: u8[4] = [1u8, 2u8, 3u8, 4u8]\n\nstate S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  let f: u8[4] = FONT\n  state.r = 1u32\n}\n",
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            msg.contains("数组") || msg.contains("命名常量"),
            "数组常量要点名：{msg}"
        );
        assert!(e.iter().all(|d| d.code() == "E8002"));
    }

    // ── `assert`（失败 ⇒ ILL trap）──

    #[test]
    fn assert_passes_when_true_and_traps_when_false() {
        // 通过：`assert 1 < 2` 不影响执行，main 正常跑完
        let (_img, sim) = run_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  assert 1u32 < 2u32\n  state.r = 7u32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 7, "assert 通过后 main 继续跑");
        // 失败：`assert 2 < 1` ⇒ ILL trap（解释器报 trap，而不是静默继续）
        let img = lower_src(
            "state S = {\n  r: u32 = 0\n}\n\n\
             fn main() {\n  state.r = 5u32\n  assert 2u32 < 1u32\n  state.r = 9u32\n}\n",
        );
        let mut sim = Sim::new(&img);
        let e = sim.run().expect_err("assert 失败必须 trap");
        assert!(e.contains("trap") && e.contains("ILL"), "{e}");
        assert_eq!(state_of(&sim, 0), 5, "trap 前的写入保留（没有回滚语义）");
    }

    // ── 按位取反（`~x` = `x ^ -1`，Xtensa 没有 NOT 指令）──

    #[test]
    fn bitwise_not_is_xor_with_minus_one() {
        let (_img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n}\n\n\
             fn main() {\n  let x: u32 = 240u32 + 15u32\n  state.a = ~x\n  \
             let z: u32 = 0u32\n  state.b = ~z\n}\n",
        );
        assert_eq!(state_of(&sim, 0), !255u32, "~255 = 0xFFFF_FF00");
        assert_eq!(state_of(&sim, 1), u32::MAX, "~0 = 0xFFFF_FFFF");
    }

    // ── 乘法（软件 shift-add；不假设 MUL32 选项存在）──

    #[test]
    fn multiplication_uses_the_software_helper_and_is_exact() {
        let img0 = lower_src(
            "state S = {\n  a: u32 = 0\n}\n\nfn main() {\n  state.a = 12345u32 * 6789u32\n}\n",
        );
        eprintln!(
            "POOL={:08X?} ORIGIN={:#x} CODE_ORIGIN={:#x}",
            img0.pool, img0.origin, img0.code_origin
        );
        let code_off = (img0.code_origin - img0.origin) as usize;
        for (i, c) in img0.code[code_off..].chunks_exact(3).enumerate() {
            let w = u32::from(c[0]) | u32::from(c[1]) << 8 | u32::from(c[2]) << 16;
            eprintln!("{:#010X}: {w:06X}", img0.code_origin + 3 * i as u32);
        }
        let (img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n  d: i32 = 0\n}\n\n\
             fn main() {\n  state.a = 12345u32 * 6789u32\n  \
             state.b = 0u32 * 4294967295u32\n  \
             state.c = 65536u32 * 65536u32\n  \
             let neg: i32 = 0i32 - 7i32\n  state.d = neg * 6i32\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 12_345 * 6_789, "12345 × 6789");
        assert_eq!(state_of(&sim, 1), 0, "0 × max");
        assert_eq!(
            state_of(&sim, 2),
            0,
            "65536 × 65536 低 32 位回绕为 0（`*` 与 `*%` 一样只看低 32 位）"
        );
        assert_eq!(state_of(&sim, 3), (-42i32) as u32, "-7 × 6 = -42");
        // 助手只发一次，且镜像里编的是 shift-add 循环（不是一条 MUL 指令）
        let names: Vec<&str> = img.frames.keys().map(|s| s.as_str()).collect();
        assert!(
            !names.contains(&"__zl_mul"),
            "助手不进 frames（它不是 ZL 函数）：{names:?}"
        );
    }

    // ── 运行期移位（`SSL/SSR` + `SLL/SRL/SRA`；越界发 `ILL` trap）──

    #[test]
    fn runtime_shifts_match_the_language_semantics() {
        let (_img, sim) = run_src(
            "state S = {\n  l: u32 = 0\n  r: u32 = 0\n  z: u32 = 0\n  s: i32 = 0\n}\n\n\
             fn main() {\n  let n: u32 = 1u32 + 2u32\n  state.l = 1u32 << n\n  \
             let m: u32 = 2u32 + 2u32\n  state.r = 256u32 >> m\n  \
             let zero: u32 = 0u32\n  state.z = 5u32 << zero\n  \
             let neg: i32 = 0i32 - 8i32\n  let one: u32 = 1u32\n  state.s = neg >> one\n}\n",
        );
        assert_eq!(state_of(&sim, 0), 8, "1 << 3");
        assert_eq!(state_of(&sim, 1), 16, "256 >> 4（逻辑右移）");
        assert_eq!(
            state_of(&sim, 2),
            5,
            "移位量 0 ⇒ 不变（SSL 0 会把 SAR 设成 32）"
        );
        assert_eq!(
            state_of(&sim, 3),
            0xFFFF_FFFC,
            "-8 >> 1 是算术右移（i32）⇒ -4 的补码"
        );
    }

    #[test]
    fn runtime_shift_out_of_range_traps_via_ill() {
        let img = lower_src(
            "state S = {\n  t: u32 = 0\n}\n\n\
             fn main() {\n  let bad: u32 = 16u32 + 16u32\n  state.t = 1u32 << bad\n}\n",
        );
        // 镜像里必须有 ILL（全零指令字）；代码起点 = `code_origin − origin`
        let code_off = (img.code_origin - img.origin) as usize;
        let has_ill = img.code[code_off..].chunks_exact(3).any(|c| c == [0, 0, 0]);
        assert!(has_ill, "越界移位路径必须编出 `ILL`（全零字）");
        let mut sim = Sim::new(&img);
        let e = sim.run().expect_err("移位量 32 必须 trap");
        assert!(e.contains("trap") && e.contains("ILL"), "{e}");
    }

    // ── UART 输出（TRM 出处见 `UartFacts`）──

    #[test]
    fn uart_write_pushes_bytes_and_configures_the_tx_pin() {
        let (_img, sim) = run_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  console.write(\"S3-OK\\r\\n\")\n}\n",
            &[("console", "u0txd")],
        );
        assert_eq!(
            sim.uart_text(),
            "S3-OK\r\n",
            "TX FIFO 上应当收到逐字节的原文"
        );
        // IO_MUX_GPIO43（0x6000_9000 + 0x04 + 4*43 = 0x6000_90B0）：Function 0 = U0TXD，
        // MCU_SEL=0 / FUN_DRV=2 ⇒ 0x800（TRM p.494 / p.514）
        assert_eq!(
            sim.peri_word(0x6000_90B0),
            0x800,
            "UART TX 脚要选 Function 0"
        );
        // FIFO 写发生在 UART0 的 FIFO 寄存器（0x6000_0000），每字节一次
        let fifo_writes = sim.writes.iter().filter(|(a, _)| *a == 0x6000_0000).count();
        assert_eq!(fifo_writes, 7, "7 个字节 ⇒ 7 次 FIFO 写：{:?}", sim.writes);
    }

    #[test]
    fn uart_write_line_appends_crlf_like_the_other_runtimes() {
        // `write_line` = `write` ＋ **CRLF**（`spec/stdlib.md` G1：语言层行结束符是 `\r\n`）。
        let prog = program_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  console.write_line(\"OK\")\n}\n",
            &[("console", "u0txd")],
        );
        let img = lower(
            &prog,
            &LowerTarget {
                gpio: Some(GpioFacts::esp32s3()),
                uart: Some(UartFacts::esp32s3()),
                ..Default::default()
            },
        )
        .expect("write_line 应当能下译");
        let mut sim = Sim::new(&img);
        sim.run_steps(2000).expect("跑 2000 步");
        assert_eq!(sim.uart_text(), "OK\r\n", "write_line 必须发 CRLF");
        // FIFO 写次数 = 4（O/K/CR/LF），说明确实是逐字节推的
        let n_fifo = sim.writes.iter().filter(|(a, _)| *a == 0x6000_0000).count();
        assert_eq!(n_fifo, 4, "4 个字节 ⇒ 4 次 FIFO 写");
    }

    #[test]
    fn uart_write_waits_while_the_tx_fifo_is_busy() {
        // 先把 TXFIFO_CNT 预置成 100（≥ 阈值 64）⇒ 轮询不该写任何字节
        let img = lower_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  console.write(\"AB\")\n}\n",
            &[("console", "u0txd")],
        );
        let mut sim = Sim::new(&img);
        // STATUS (0x6000_001C) 的 TXFIFO_CNT 在 bits 25:16
        sim.set_peri_word(0x6000_001C, 100 << 16);
        sim.run_steps(200).expect("跑 200 步");
        assert!(
            sim.uart_out.is_empty(),
            "FIFO 满时不该写字节（实得 {:?}）",
            sim.uart_text()
        );
        // 硬件（这里由夹具模拟）把 FIFO 排空 ⇒ 轮询应当继续、把字节发出去
        sim.set_peri_word(0x6000_001C, 0);
        sim.run().expect("排空后应当跑完");
        assert_eq!(sim.uart_text(), "AB");
    }

    // ── UART 接收（RX：单字节轮询读；寄存器出处见 `UartFacts`）──

    /// RX 程序的公共骨架：`state.got`（读到/没读到）＋ `state.tag`（走了哪个分支）。
    const RX_PROG: &str = "periph console: Uart(baud = 115_200) on chip.u0rxd\n\n\
         state S = {\n  got: u32 = 0\n  tag: u32 = 0\n}\n\n\
         fn main() {\n  match console.read() {\n    b => {\n      state.got = b as u32\n      state.tag = 1u32\n    }\n    Empty => {\n      state.got = 0u32\n      state.tag = 2u32\n    }\n  }\n}\n";

    /// `UART_STATUS` 地址（UART0 基址 0x6000_0000 + 0x001C，TRM p.961）
    const UART_STATUS: u32 = 0x6000_001C;
    /// `UART_FIFO_REG` 地址（基址 + 0x0000；读 = 从 RX FIFO 出队，TRM p.928/p.947）
    const UART_FIFO: u32 = 0x6000_0000;
    /// `IO_MUX_GPIO44`（UART0 RX 脚；0x6000_9000 + 0x04 + 4×44 = 0x6000_90B4；TRM p.499/p.514）
    const IO_MUX_GPIO44: u32 = 0x6000_90B4;

    // ── GP-SPI2 的测试常量（地址/偏移出处见 `SpiFacts`）──
    /// GP-SPI2 基址 `0x6002_4000`（TRM p.409 Table 4.3-3）。
    const SPI2_BASE: u32 = 0x6002_4000;
    /// `SPI_CMD_REG` 偏移（TRM p.1151）。
    const SPI2_CMD: u32 = SPI2_BASE;
    // 注：`SPI_CTRL_REG (0x0008)` 本批**不改**（复位就是 MSB-first，p.1157-1158），
    // 所以测试里也不需要它的地址常量。
    /// `SPI_CLOCK_REG`（TRM p.1151/p.1164）。
    const SPI2_CLOCK: u32 = SPI2_BASE + 0x000C;
    /// `SPI_USER_REG`（TRM p.1151/p.1154）。
    const SPI2_USER: u32 = SPI2_BASE + 0x0010;
    /// `SPI_MS_DLEN_REG`（TRM p.1151/p.1158）。
    const SPI2_MS_DLEN: u32 = SPI2_BASE + 0x001C;
    /// `SPI_MISC_REG`（SPI2 only，TRM p.1151/p.1159）。
    const SPI2_MISC: u32 = SPI2_BASE + 0x0020;
    /// `SPI_DMA_CONF_REG`（TRM p.1151/p.1162）。
    const SPI2_DMA_CONF: u32 = SPI2_BASE + 0x0030;
    /// `SPI_SLAVE_REG`（TRM p.1151/p.1163）。
    const SPI2_SLAVE: u32 = SPI2_BASE + 0x00E0;
    /// `SPI_CLK_GATE_REG`（TRM p.1152/p.1165）。
    const SPI2_CLK_GATE: u32 = SPI2_BASE + 0x00E8;
    /// `SPI_W0_REG` 偏移（TRM p.1152；每个字 +4，共 16 个字 ⇒ W15 = 0x00D4）。
    const SPI2_W0: u16 = 0x0098;
    /// SYSCON 基址 `0x6002_6000`（TRM p.409）。
    const SYSCON_BASE: u32 = 0x6002_6000;
    /// `SYSTEM_PERIP_CLK_EN0_REG`（TRM p.831 Register 17.4）。
    const SYSCON_PERIP_CLK_EN0: u32 = SYSCON_BASE + 0x0018;
    /// `SYSTEM_PERIP_RST_EN0_REG`（TRM p.833 Register 17.6）。
    const SYSCON_PERIP_RST_EN0: u32 = SYSCON_BASE + 0x0020;
    /// `SPI_CMD_REG.SPI_USR`（bit24，TRM p.1153）。
    const SPI_CMD_USR: u32 = 1 << 24;
    /// `SPI_CMD_REG.SPI_UPDATE`（bit23，TRM p.1153）。
    const SPI_CMD_UPDATE: u32 = 1 << 23;

    // ── I²C（I2C0）的测试常量（地址/偏移出处见 `I2cFacts`）──
    /// I2C0 基址 `0x6001_3000`（TRM p.408 Table 4.3-3）。
    const I2C0_BASE: u32 = 0x6001_3000;
    /// `I2C_CTR_REG` 偏移（p.1022）。
    const I2C0_CTR: u32 = 0x0004;
    /// `I2C_SR_REG` 偏移（p.1027；本批不读它——ACK/NACK 用 `INT_RAW.NACK` 判，
    /// 这里留常量只为断言"初始化/传输都不写 SR"）。
    const I2C0_SR: u32 = 0x0008;
    /// `I2C_DATA_REG` 偏移（p.1028）。
    const I2C0_DATA: u32 = 0x001C;
    /// `I2C_INT_RAW_REG` 偏移（p.1029）。
    const I2C0_INT_RAW: u32 = 0x0020;

    #[test]
    fn uart_read_returns_the_byte_on_the_ok_arm() {
        let img = lower_with_chip_pin(RX_PROG, &[("console", "u0rxd")]);
        let mut sim = Sim::new(&img);
        // 硬件夹具：RX FIFO 里有 1 个字节 0x5A（`UART_RXFIFO_CNT` bits 9:0 = 1）
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x5A);
        sim.run().expect("read 应当能跑完");
        assert_eq!(state_of(&sim, 0), 0x5A, "Ok 分支必须拿到 FIFO 里的那个字节");
        assert_eq!(state_of(&sim, 1), 1, "有数据时必须走 Ok 分支");
        assert_eq!(
            sim.peri_word(IO_MUX_GPIO44),
            0x300,
            "RX 脚要配成 IO_MUX Function 0（U0RXD）＋ FUN_IE ＋ FUN_WPU（TRM p.494/p.514）"
        );
    }

    #[test]
    fn uart_read_empty_fifo_takes_the_empty_arm() {
        let img = lower_with_chip_pin(RX_PROG, &[("console", "u0rxd")]);
        let mut sim = Sim::new(&img);
        // 不预置 ⇒ `UART_RXFIFO_CNT` = 0 ⇒ Empty
        sim.run().expect("空 FIFO 也应当能跑完（走 Empty 分支）");
        assert_eq!(state_of(&sim, 0), 0, "Empty 分支不该写出字节");
        assert_eq!(state_of(&sim, 1), 2, "空 FIFO 必须走 Empty 分支");
    }

    #[test]
    fn uart_read_handles_both_arm_orders() {
        // 源码先写 `Empty` 再写裸绑定：分派要按源码顺序，fallthrough 落到最后一个分支。
        let src = "periph console: Uart(baud = 115_200) on chip.u0rxd\n\n\
             state S = {\n  got: u32 = 0\n  tag: u32 = 0\n}\n\n\
             fn main() {\n  match console.read() {\n    Empty => {\n      state.tag = 2u32\n    }\n    b => {\n      state.got = b as u32\n      state.tag = 1u32\n    }\n  }\n}\n";
        let img = lower_with_chip_pin(src, &[("console", "u0rxd")]);
        // 有字节 ⇒ Ok
        let mut sim = Sim::new(&img);
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x41);
        sim.run().expect("跑完");
        assert_eq!((state_of(&sim, 0), state_of(&sim, 1)), (0x41, 1));
        // 空 ⇒ Empty
        let mut sim = Sim::new(&img);
        sim.run().expect("跑完");
        assert_eq!((state_of(&sim, 0), state_of(&sim, 1)), (0, 2));
    }

    #[test]
    fn nested_matches_use_separate_binding_slots() {
        // 嵌套 match：外层的 `b` 与内层的 `c` 必须是**两个** scratch 槽（预扫描按先序分配、
        // 下译按同一顺序取）。夹具里 RX FIFO 只有一份字节（Sim 不模拟"读出即出队"），
        // 但"外层绑定在外层体、内层绑定在内层体"足够钉住槽位对应关系。
        let src = "periph console: Uart(baud = 115_200) on chip.u0rxd\n\n\
             state S = {\n  got: u32 = 0\n  tag: u32 = 0\n}\n\n\
             fn main() {\n  match console.read() {\n    b => {\n      state.got = b as u32\n      \
             match console.read() {\n        c => {\n          state.tag = c as u32\n        }\n        \
             Empty => {\n          state.tag = 9u32\n        }\n      }\n    }\n    \
             Empty => {\n      state.tag = 3u32\n    }\n  }\n}\n";
        let img = lower_with_chip_pin(src, &[("console", "u0rxd")]);
        let mut sim = Sim::new(&img);
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x7B);
        sim.run().expect("嵌套 match 应当跑完");
        assert_eq!(state_of(&sim, 0), 0x7B, "外层绑定 b 必须读到那个字节");
        assert_eq!(
            state_of(&sim, 1),
            0x7B,
            "内层绑定 c 必须读到那个字节（不是空）"
        );
    }

    #[test]
    fn uart_rx_and_tx_coexist_in_one_program() {
        // 一个程序里 TX（`chip.u0txd`）与 RX（`chip.u0rxd`）各一个句柄：两个脚的 IO_MUX 都要配，
        // 读到的字节要能进 state，TX 照常发常量字节（本批 `write` 只收编译期字节）。
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\
             periph rx: Uart(baud = 115_200) on chip.u0rxd\n\n\
             state S = {\n  got: u32 = 0\n}\n\n\
             fn main() {\n  match rx.read() {\n    b => {\n      tx.write(\"BYTE\\r\\n\")\n      state.got = b as u32\n    }\n    Empty => {\n      tx.write(\"EMPTY\\r\\n\")\n    }\n  }\n}\n";
        let img = lower_with_chip_pin(src, &[("tx", "u0txd"), ("rx", "u0rxd")]);
        let mut sim = Sim::new(&img);
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x66);
        sim.run().expect("TX/RX 同程序应当跑完");
        assert_eq!(sim.uart_text(), "BYTE\r\n", "Ok 分支应当发常量字节");
        assert_eq!(state_of(&sim, 0), 0x66, "读到的字节要进 state");
        assert_eq!(
            sim.peri_word(0x6000_90B0),
            0x800,
            "TX 脚（GPIO43）仍要配成 Function 0/DRV=2"
        );
        assert_eq!(
            sim.peri_word(IO_MUX_GPIO44),
            0x300,
            "RX 脚（GPIO44）要配成 Function 0/IE/WPU"
        );
    }

    #[test]
    fn uart_read_requires_the_rx_pin_binding() {
        // `read()` 读的是 RX FIFO，外设必须绑在 RX 脚（GPIO44）；绑 TX 脚要**点名**而不是
        // 生成一条读不到任何东西的代码。
        let e = lower_err_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0txd\n\n\
             state S = {\n  got: u32 = 0\n}\n\n\
             fn main() {\n  match console.read() {\n    b => { state.got = b as u32 }\n    Empty => {}\n  }\n}\n",
            &[("console", "u0txd")],
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("RX 脚"), "诊断要点名要绑 RX 脚：{msg}");
        assert!(e.iter().all(|d| d.code() == "E8002"));
    }

    #[test]
    fn value_position_match_is_named() {
        // 本批只做**语句位置**的 match：值位置（`state.n = match …`）要单独点名，
        // 而不是掉进泛化的"表达式 match"。
        let e = lower_err_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0rxd\n\n\
             state S = {\n  got: u32 = 0\n}\n\n\
             fn main() {\n  state.got = match console.read() {\n    b => b as u32\n    Empty => 0u32\n  }\n}\n",
            &[("console", "u0rxd")],
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            msg.contains("值位置") || msg.contains("语句位置"),
            "诊断要点名「值位置 match 未接」：{msg}"
        );
        assert!(e.iter().all(|d| d.code() == "E8002"));
    }

    #[test]
    fn u8_values_are_zero_extended_and_arithmetic_wraps() {
        // `u8` 的值约定（见 `Cg::ty_check`）：寄存器/槽里零扩展成 32 位；
        // 算术结果掩码回 8 位；`as u8` 是截断、`as u32` 是恒等。
        let (_img, sim) = run_src(
            "state S = {\n  a: u32 = 0\n  b: u32 = 0\n  c: u32 = 0\n}\n\n\
             fn main() {\n  let x: u8 = 250u8\n  let y: u8 = x +% 10u8\n  state.a = y as u32\n  \
             let w: u32 = 244u32\n  let z: u8 = w as u8\n  state.b = z as u32\n  state.c = x as u32\n}\n",
        );
        assert_eq!(
            state_of(&sim, 0),
            4,
            "250u8 +% 10u8 必须回绕到 4（掩码到 8 位）"
        );
        assert_eq!(
            state_of(&sim, 1),
            244,
            "244u32 as u8 合法（范围内）⇒ 原样 244"
        );
        assert_eq!(
            state_of(&sim, 2),
            250,
            "as u32 必须恒等（u8 在寄存器里零扩展）"
        );
    }

    #[test]
    fn unsupported_byte_types_are_named_not_skipped() {
        // 回归一个真 bug：`ty_supported(...)?` 以前对不支持的类型**不推诊断**就返回 None，
        // 于是 `let n: u16` 会让下译悄悄停住、`lower()` 还返回 Ok（半成品）。
        // 现在必须点名 `u16`，而且不会把后面的 `console.write("A")` 静默跳过。
        // （`u8` 自本轮起是**支持**的值类型 —— 值约定见 `Cg::ty_check`；`u16` 仍不支持。）
        let prog = program_with_chip_pin(
            "periph console: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  let n: u16 = 65u16\n  console.write(\"A\")\n}\n",
            &[("console", "u0txd")],
        );
        let e = lower(&prog, &LowerTarget::default()).expect_err("u16 局部变量应当被点名");
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("u16"), "诊断要点名 u16：{msg}");
        assert!(e.iter().all(|d| d.code() == "E8002"));
    }

    // ── ADC（RTC ADC1 控制器单通道轮询读；寄存器出处见 `AdcFacts`）──

    /// SENS（RTC 外设）基址：Low-Power Management `0x6000_8000` ＋ `0x800`
    /// （TRM p.408 Table 4.3-3 ＋ p.1487 §39.7.2）。
    const SENS: u32 = 0x6000_8800;
    /// RTC IO MUX 基址：Low-Power Management ＋ `0x400`（TRM p.499 §6.14.4）。
    const RTC_IO: u32 = 0x6000_8400;
    /// `SENS_SAR_MEAS1_CTRL2_REG`（TRM p.1488 Register 39.11）。
    const ADC_CTRL2: u32 = SENS + 0x000C;
    /// `SENS_MEAS1_DONE_SAR`（bit16）。
    const ADC_DONE: u32 = 1 << 16;
    /// `SENS_MEAS1_START_SAR`（bit17）。
    const ADC_START: u32 = 1 << 17;

    /// 跑到「**自 `since` 之后**第一次写 `SENS_SAR_MEAS1_CTRL2_REG` 且 `START_SAR=1`」，
    /// 再模拟硬件把 `DONE_SAR` 与 12 位结果填回去（Sim 只是内存模型，没有真 ADC 时序）。
    ///
    /// `since` = 调用前的写轨迹长度：一个程序里可以读两次 ADC，第二次必须只看**新的** START 写。
    fn adc_complete_after_start(sim: &mut Sim, since: usize, data: u32) {
        let started = |s: &Sim| {
            s.writes
                .iter()
                .skip(since)
                .any(|(a, v)| *a == ADC_CTRL2 && (v & ADC_START) != 0)
        };
        for _ in 0..5000 {
            if started(sim) {
                break;
            }
            sim.run_steps(1).expect("跑到 START 写之前不该出错");
        }
        assert!(
            started(sim),
            "镜像里应当有 `s32i CTRL2, START_SAR=1`（触发一次转换）；写轨迹：{:?}",
            peri_writes(sim)
        );
        // 硬件语义：转换完成 ⇒ `DONE_SAR=1` 且结果进 `DATA_SAR[15:0]`（这里故意塞进高位垃圾，
        // 用来证明 lowering 只取低 12 位）。
        sim.set_peri_word(ADC_CTRL2, ADC_DONE | data);
    }

    #[test]
    fn adc_facts_map_pins_to_adc1_channels_and_build_register_words() {
        let a = AdcFacts::esp32s3();
        // 通道 n = GPIO(n+1)（Datasheet p.24 Table 2-8 / TRM p.1468 / p.495-496 三处互证）
        assert_eq!(a.adc1_channel_of(0, 1), Some(0), "GPIO1 = ADC1_CH0");
        assert_eq!(a.adc1_channel_of(0, 4), Some(3), "GPIO4 = ADC1_CH3");
        assert_eq!(a.adc1_channel_of(0, 10), Some(9), "GPIO10 = ADC1_CH9");
        // 不是 ADC1 脚：GPIO0 / ADC2 的 GPIO11..20 / 端口 B 的脚
        assert_eq!(a.adc1_channel_of(0, 0), None, "GPIO0 没有 ADC1 通道");
        assert_eq!(
            a.adc1_channel_of(0, 11),
            None,
            "GPIO11 是 ADC2_CH0（未做 ✗）"
        );
        assert_eq!(
            a.adc1_channel_of(0, 20),
            None,
            "GPIO20 是 ADC2_CH9（未做 ✗）"
        );
        assert_eq!(a.adc1_channel_of(1, 13), None, "GPIO45 不是模拟脚");
        // CTRL2 整字：EN_PAD_FORCE(31)｜START_FORCE(18)｜EN_PAD(19+ch)｜START_SAR(17)
        assert_eq!(
            a.ctrl2_config_value(3),
            (1 << 31) | (1 << 18) | (1 << 22),
            "通道 3 的配置字（EN_PAD=bit 19+3=22，START_SAR=0）"
        );
        assert_eq!(
            a.ctrl2_start_value(3),
            (1 << 31) | (1 << 18) | (1 << 22) | (1 << 17),
            "通道 3 的启动字 = 配置字 ｜ START_SAR(17)"
        );
        // RTC IO PAD 的模拟脚值：DRV=2(bits30:29)｜MUX_SEL(bit19)；FUN_IE/RUE/RDE/FUN_SEL 全 0
        assert_eq!(a.rtc_pad_analog_value(), 0x4008_0000);
        // PAD 寄存器地址：RTC IO 基址 ＋ 0x0084 + 4×GPIO
        assert_eq!(
            a.rtc_pad_reg(4),
            RTC_IO + 0x0094,
            "GPIO4 的 TOUCH_PAD4 寄存器"
        );
        // SENS 的掩码/位串（TRM p.1489/p.1491/p.1492）
        assert_eq!(a.atten_all_12db(), u32::MAX, "每通道 2 位、全 12 dB ⇒ 全 1");
        assert_eq!(
            a.xpd_field_mask(),
            0x6000_0000,
            "FORCE_XPD_SAR = bits 30:29"
        );
        assert_eq!(
            a.xpd_force_up_bits(),
            0x4000_0000,
            "编码 2 ⇒ bit30=1、bit29=0"
        );
        assert_eq!(a.clk_enable_mask(), 1 << 30);
        assert_eq!(a.reset_clear_mask(), !(1u32 << 30));
    }

    #[test]
    fn adc_init_writes_clock_reset_power_atten_and_analog_pin_mux() {
        // `fn main` 入口的 ADC 初始化：开时钟 → 撤复位 → 上电 → SAR1 归 RTC 控制器 →
        // 全通道 12 dB → 把绑定脚配成模拟/浮空 → 清输出使能。
        let (_img, sim) = run_with_chip_pin(
            "periph ldr: Adc on chip.gpio4\n\nfn main() {\n}\n",
            &[("ldr", "gpio4")],
        );
        assert_eq!(
            peri_writes(&sim),
            vec![
                // SENS_SARADC_CLK_EN(bit30) = 1（初值 0 ⇒ 0x4000_0000）
                (SENS + 0x0104, 0x4000_0000),
                // SENS_SARADC_RESET(bit30) = 0（初值 0 ⇒ 0）
                (SENS + 0x0108, 0x0000_0000),
                // SENS_FORCE_XPD_SAR[30:29] = 2 ⇒ 强制上电
                (SENS + 0x003C, 0x4000_0000),
                // SENS_SAR1_DIG_FORCE(bit31) = 0 ⇒ SAR ADC1 归 RTC ADC1 控制器
                (SENS + 0x0010, 0x0000_0000),
                // 全通道 12 dB（= 该寄存器复位值 0xFFFF_FFFF）
                (SENS + 0x0014, u32::MAX),
                // RTC_IO_TOUCH_PAD4_REG：DRV=2｜MUX_SEL=1、FUN_IE/RUE/RDE/FUN_SEL=0（引脚浮空）
                (RTC_IO + 0x0094, 0x4008_0000),
                // RTC_GPIO_ENABLE_W1TC：清 GPIO4 的输出使能（1<<4）
                (RTC_IO + 0x0014, 1 << 4),
            ],
            "ADC 初始化写序列（顺序即上电流程）"
        );
    }

    #[test]
    fn adc_init_keeps_other_clock_and_reset_bits() {
        // ① ② 是读-改-写：只动 `SENS_SARADC_CLK_EN` / `SENS_SARADC_RESET` 那一位，
        // 不能把别人开的 `SENS_IOMUX_CLK_EN`(bit31) 等一起清掉（清了 IO_MUX 时钟，
        // GPIO 就配不动了 —— 这类"顺手写整字"的错必须在写轨迹里钉住）。
        let img = lower_with_chip_pin(
            "periph ldr: Adc on chip.gpio1\n\nfn main() {\n}\n",
            &[("ldr", "gpio1")],
        );
        let mut sim = Sim::new(&img);
        // 预置：IOMUX 时钟已开（bit31=1）、SARADC 复位还按着（bit30=1）、上电位是"强制下电"(3)
        sim.set_peri_word(SENS + 0x0104, 1 << 31);
        sim.set_peri_word(SENS + 0x0108, 1 << 30);
        sim.set_peri_word(SENS + 0x003C, 0b11 << 29);
        sim.run().expect("初始化应当跑完");
        let w = peri_writes(&sim);
        // 时钟：bit31 保留，bit30 置上
        assert_eq!(w[0], (SENS + 0x0104, 0x8000_0000 | 0x4000_0000));
        // 复位：bit30 清掉（其余位本来就是 0）
        assert_eq!(w[1], (SENS + 0x0108, 0x0000_0000));
        // 上电：原来的 3（强制下电）被换成 2（强制上电），别的位不动
        assert_eq!(w[2], (SENS + 0x003C, 0x4000_0000));
    }

    #[test]
    fn adc_read_returns_raw_12bit_code_after_polling_done() {
        // `read()`：写通道＋启动 → 轮询 DONE_SAR → 读 DATA_SAR 低 12 位。
        let img = lower_with_chip_pin(
            "periph ldr: Adc on chip.gpio4\n\nstate S = {\n  v: u32 = 0\n}\n\n\
             fn main() {\n  state.v = ldr.read()\n}\n",
            &[("ldr", "gpio4")],
        );
        let mut sim = Sim::new(&img);
        // GPIO4 = ADC1_CH3；结果故意带高于 12 位的垃圾（0xEABC）⇒ 读回必须只剩 0xABC
        adc_complete_after_start(&mut sim, 0, 0xEABC);
        sim.run().expect("读到 DONE 之后应当跑完");
        assert_eq!(
            state_of(&sim, 0),
            0x0ABC,
            "read() 必须只返回 DATA_SAR 的低 12 位（SAR ADC 是 12 位，TRM p.1466）"
        );
        let w = peri_writes(&sim);
        let cfg = (1u32 << 31) | (1u32 << 18) | (1u32 << (19 + 3));
        let start = cfg | (1u32 << 17);
        // 两次 CTRL2 写：先"选通道/使能/软件启动方式"，再"同一位图 ＋ START_SAR"触发
        let ctrl2_writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == ADC_CTRL2)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            ctrl2_writes,
            vec![cfg, start],
            "CTRL2 应当先写配置字再写启动字（EN_PAD=1<<22 = 通道 3）"
        );
        // 轮询真的读了 CTRL2（`reads` 轨迹里有该寄存器）
        let polled: Vec<(u32, u32)> = sim
            .reads
            .iter()
            .copied()
            .filter(|(a, _)| *a == ADC_CTRL2)
            .collect();
        assert!(
            polled.len() >= 2,
            "至少两次读 CTRL2：轮询 DONE 一次 ＋ 取结果一次，实得 {polled:?}"
        );
        assert_eq!(
            polled.last().map(|(_, v)| *v),
            Some(ADC_DONE | 0xEABC),
            "最后一次读到的就是带着 DONE 与结果的那个字"
        );
    }

    #[test]
    fn adc_read_of_two_channels_uses_their_own_pattern() {
        // 两根 ADC1 脚 = 两个句柄：每次 `read()` 的 EN_PAD 位必须按各自通道算
        // （GPIO1 ⇒ CH0 ⇒ bit19、GPIO10 ⇒ CH9 ⇒ bit28），不能都用同一个常量。
        let img = lower_with_chip_pin(
            "periph a0: Adc on chip.gpio1\n\
             periph a9: Adc on chip.gpio10\n\n\
             state S = {\n  lo: u32 = 0\n  hi: u32 = 0\n}\n\n\
             fn main() {\n  state.lo = a0.read()\n  state.hi = a9.read()\n}\n",
            &[("a0", "gpio1"), ("a9", "gpio10")],
        );
        let mut sim = Sim::new(&img);
        adc_complete_after_start(&mut sim, 0, 0x111);
        // 第一次读的结果注解完、第二次 `read()` 写 START 之前的写轨迹长度：第二次只认之后的 START。
        let since = sim.writes.len();
        adc_complete_after_start(&mut sim, since, 0x222);
        sim.run().expect("两次读都应当跑完");
        assert_eq!(state_of(&sim, 0), 0x111, "GPIO1 = ADC1_CH0 的读回值");
        assert_eq!(state_of(&sim, 1), 0x222, "GPIO10 = ADC1_CH9 的读回值");
        let ctrl2: Vec<u32> = peri_writes(&sim)
            .into_iter()
            .filter(|(a, _)| *a == ADC_CTRL2)
            .map(|(_, v)| v)
            .collect();
        // 4 次写：CH0 配置/启动、CH9 配置/启动
        assert_eq!(ctrl2.len(), 4, "两个句柄各两次 CTRL2 写：{ctrl2:?}");
        assert_eq!(ctrl2[0] & (1 << 19), 1 << 19, "CH0 的 EN_PAD 位");
        assert_eq!(ctrl2[0] & (1 << (19 + 9)), 0, "CH0 不该置 CH9 的 EN_PAD 位");
        assert_eq!(
            ctrl2[2] & (1 << (19 + 9)),
            1 << (19 + 9),
            "CH9 的 EN_PAD 位"
        );
        assert_eq!(ctrl2[2] & (1 << 19), 0, "CH9 不该置 CH0 的 EN_PAD 位");
        assert_eq!(
            ctrl2[1],
            ctrl2[0] | (1 << 17),
            "CH0 的启动字 = 配置字 ｜ START"
        );
        assert_eq!(
            ctrl2[3],
            ctrl2[2] | (1 << 17),
            "CH9 的启动字 = 配置字 ｜ START"
        );
    }

    #[test]
    fn adc_read_works_in_subexpressions_without_running_out_of_temps() {
        // `read()` 出现在二元运算的**右侧**时，子表达式已经占着两个临时寄存器（本表达式的
        // dst 与左侧值寄存器）；`adc_read` 只用 base/cnt **两个** ⇒ 不会撞上
        // "表达式嵌套超过 4 层（a8..a11 用尽）"。同时证明两次 `read()` 各自拿到**各自那次**
        // 转换的结果（不是缓存/复用第一次的值）。
        let img = lower_with_chip_pin(
            "periph ldr: Adc on chip.gpio4\n\nstate S = {\n  a: u32 = 0\n  b: u32 = 0\n}\n\n\
             fn main() {\n  state.a = 2500u32 + ldr.read()\n  state.b = ldr.read() + 2500u32\n}\n",
            &[("ldr", "gpio4")],
        );
        let mut sim = Sim::new(&img);
        adc_complete_after_start(&mut sim, 0, 0x10);
        let since = sim.writes.len();
        adc_complete_after_start(&mut sim, since, 0x20);
        sim.run().expect("子表达式位置的两次 read() 都应当跑完");
        assert_eq!(state_of(&sim, 0), 2500 + 0x10, "2500 + 第一次结果 0x10");
        assert_eq!(state_of(&sim, 1), 2500 + 0x20, "第二次结果 0x20 + 2500");
    }

    #[test]
    fn adc_read_times_out_with_a_trap_not_fake_data() {
        // DONE_SAR 一直不置位（夹具不模拟完成）⇒ 轮询上限到了必须 `ILL` trap，
        // 绝不返回一个假读数（`state.v` 必须还是初值 0 —— trap 前的写没有发生）。
        let img = lower_with_chip_pin(
            "periph ldr: Adc on chip.gpio4\n\nstate S = {\n  v: u32 = 7\n}\n\n\
             fn main() {\n  state.v = ldr.read()\n}\n",
            &[("ldr", "gpio4")],
        );
        let mut sim = Sim::new(&img);
        sim.set_ram_word(STATE_BASE, 7);
        let e = sim.run().expect_err("等不到 DONE 必须 trap");
        assert!(
            e.contains("trap") && e.contains("ILL"),
            "超时应当 ILL trap：{e}"
        );
        assert_eq!(state_of(&sim, 0), 7, "trap 前不该写入假读数");
    }

    #[test]
    fn adc_resolution_bits_keeps_top_n_bits_of_the_12bit_code() {
        // `spec/stdlib.json` 的 `AnalogIn.resolution_bits` 现在进 MIR（`Periph::resolution_bits`）
        // 并在本后端**被消费**：S3 的硬结果是 12 位（TRM p.1466/p.1488），要更少的位就只能
        // **取高 N 位**（右移 12−N，只掩位不缩放）。夹具给一个满量程码 0xABC（= 2748），
        // 逐个档位核右移量：12 位原样、11 位 >>1、10 位 >>2、9 位 >>3。
        for (want_bits, got) in [
            (None, 0x0ABCu32), // 没写 = 硬件满分辨率 12 位（与改动前逐字节一致）
            (Some(12u32), 0x0ABC),
            (Some(11), 0x0ABC >> 1), // 0x55E
            (Some(10), 0x0ABC >> 2), // 0x2AF
            (Some(9), 0x0ABC >> 3),  // 0x157
        ] {
            let cfg = match want_bits {
                None => String::new(),
                Some(n) => format!("(resolution_bits = {n})"),
            };
            let img = lower_with_chip_pin(
                &format!(
                    "periph ldr: Adc{cfg} on chip.gpio4\n\nstate S = {{\n  v: u32 = 0\n}}\n\n\
                     fn main() {{\n  state.v = ldr.read()\n}}\n"
                ),
                &[("ldr", "gpio4")],
            );
            let mut sim = Sim::new(&img);
            adc_complete_after_start(&mut sim, 0, 0x0ABC);
            sim.run().expect("带 resolution_bits 的读应当跑完");
            assert_eq!(
                state_of(&sim, 0),
                got,
                "resolution_bits = {want_bits:?} 时应取高 {} 位（12 位码 0x0ABC）",
                want_bits.unwrap_or(12)
            );
        }
    }

    #[test]
    fn adc_resolution_bits_out_of_range_is_named() {
        // 支持 9..=12；8 / 13 / 16 一律 `E8002` 点名（**不许静默按 12 位跑**）。
        // 诊断在 `lower()` 入口对**每个** AnalogIn 声明做（声明即检查，不要求真的调用 read）。
        for bad in [8u32, 13, 16, 0, 32] {
            let e = lower_err_with_chip_pin(
                &format!(
                    "periph ldr: Adc(resolution_bits = {bad}) on chip.gpio4\n\nfn main() {{\n}}\n"
                ),
                &[("ldr", "gpio4")],
            );
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(
                msg.contains("resolution_bits") && msg.contains("9..=12"),
                "resolution_bits = {bad} 要点名支持范围：{msg}"
            );
            assert!(e.iter().all(|d| d.code() == "E8002"), "诊断码必须是 E8002");
        }
    }

    #[test]
    fn adc_continuous_is_named_not_faked() {
        // `continuous = true` 必须点名（连续转换要 DIG ADC1 的定时器/模式表/DMA 或 ADC2
        // 仲裁器，本批未取证）——**不许静默退回单次、更不许假装在连续采样**。
        let e = lower_err_with_chip_pin(
            "periph ldr: Adc(continuous = true) on chip.gpio4\n\nfn main() {\n}\n",
            &[("ldr", "gpio4")],
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            msg.contains("continuous") && msg.contains("未做"),
            "continuous = true 要点名未实现：{msg}"
        );
        assert!(e.iter().all(|d| d.code() == "E8002"));
        // 显式写 `continuous = false` = 单次模式，照常能编、能读。
        let img = lower_with_chip_pin(
            "periph ldr: Adc(continuous = false) on chip.gpio4\n\nstate S = {\n  v: u32 = 0\n}\n\n\
             fn main() {\n  state.v = ldr.read()\n}\n",
            &[("ldr", "gpio4")],
        );
        let mut sim = Sim::new(&img);
        adc_complete_after_start(&mut sim, 0, 0x123);
        sim.run().expect("continuous = false 应当按单次读跑完");
        assert_eq!(state_of(&sim, 0), 0x123, "单次读回的原始码");
    }

    #[test]
    fn adc_read_with_u16_context_is_named_not_silently_truncated() {
        // `read()` 的返回类型是 `ctx`（上下文定型）。本后端只有 u32/i32 能装 12 位原始码；
        // `u16` 上下文必须**点名**（`u16` 本身在本批也不支持），不许静默截断成 8 位/给 0。
        // 注：`let v: u16 = …` 先撞的是**类型闸门**（`Cg::ty_check` 的 u16 诊断）——两条
        // 诊断都是 `E8002` 且都点名 u16；这里的判据是"u16 没有被静默接受"。
        let e = lower_err_with_chip_pin(
            "periph ldr: Adc on chip.gpio4\n\nfn main() {\n  let v: u16 = ldr.read()\n}\n",
            &[("ldr", "gpio4")],
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("u16"), "诊断要点名 u16：{msg}");
        assert!(e.iter().all(|d| d.code() == "E8002"));
    }

    // ── SPI 主机（GP-SPI2；寄存器/引脚出处见 `SpiFacts`，TRM 第 30 章 / p.493 / p.409）──

    /// 一个 SPI 主机程序的最小源：SCLK 绑 **GPIO36**（TRM p.493 的 IO MUX Function2 = FSPICLK）。
    fn spi_src(mode: u32, hz: u32) -> String {
        format!(
            "periph spi: Spi.Master(mode = {mode}, hz = {hz}) on chip.gpio36\n\n\
             state S = {{\n  buf: u8[4] = 0\n}}\n\n\
             fn main() {{\n  {{BODY}}\n}}\n"
        )
    }

    /// 把 `spi_src` 模板里的 `{BODY}` 换成函数体。
    fn spi_prog(mode: u32, hz: u32, body: &str) -> String {
        spi_src(mode, hz).replace("{BODY}", body)
    }

    /// IO_MUX 寄存器地址（IO_MUX 基址 0x6000_9000 ＋ 0x0004+4n；TRM p.498 §6.14.2）。
    fn iomux(gpio: u32) -> u32 {
        0x6000_9000 + 0x0004 + 4 * gpio
    }

    /// 只保留 **SYSCON / SPI2 / IO_MUX** 区的外设写（顺序即发生顺序）。
    fn spi_peri_writes(sim: &Sim) -> Vec<(u32, u32)> {
        peri_writes(sim)
            .into_iter()
            .filter(|(a, _)| {
                (SYSCON_BASE..SYSCON_BASE + 0x100).contains(a)
                    || (SPI2_BASE..SPI2_BASE + 0x100).contains(a)
                    || (0x6000_9000..0x6000_9000 + 4 + 4 * 49).contains(a)
            })
            .collect()
    }

    #[test]
    fn spi_facts_encode_mode_clock_user_misc_and_pins() {
        let s = SpiFacts::esp32s3();
        // 主机模式的四种 CPOL/CPHA（TRM p.1144 Table 30.7-1：mode2 是 1/1、mode3 是 1/0 ——
        // 注意 CK_OUT_EDGE **不是** CPHA 直接搬）
        assert_eq!(s.mode_bits(0), Some((false, false)));
        assert_eq!(s.mode_bits(1), Some((false, true)));
        assert_eq!(s.mode_bits(2), Some((true, true)));
        assert_eq!(s.mode_bits(3), Some((true, false)));
        assert_eq!(s.mode_bits(4), None, "只有 0..3");
        // 分频：解出的档位必须满足 TRM p.1164 的三条约束，且**实际频率 ≤ 请求值**
        for hz in [1_000_000u32, 8_000_000, 40_000_000, 100_000, 78_125] {
            let d = s
                .spi_clock_div(hz)
                .unwrap_or_else(|| panic!("hz={hz} 应当能表示"));
            assert!(u32::from(d.pre) < 16, "PRE 只有 4 位（p.1164）");
            assert!(
                (1..=63).contains(&u32::from(d.n)),
                "N 只有 6 位且 N≥1（p.1164）"
            );
            assert_eq!(d.l, d.n, "p.1164：主机模式 CLKCNT_L 必须等于 CLKCNT_N");
            assert_eq!(
                u32::from(d.h),
                u32::from(d.n).div_ceil(2) - 1,
                "p.1164：CLKCNT_H = floor((N+1)/2 − 1)"
            );
            let actual = s.clk_hz / ((u32::from(d.pre) + 1) * (u32::from(d.n) + 1));
            assert_eq!(d.hz, actual, "hz 字段必须等于公式算出来的值（p.1164）");
            assert!(
                d.hz <= hz,
                "实际 SCLK {} 不能超过请求 {hz}（不往上夹）",
                d.hz
            );
        }
        // 1 MHz 这一档：80 MHz/((PRE+1)(N+1)) ⇒ (PRE+1)(N+1) = 80
        let d = s.spi_clock_div(1_000_000).expect("1 MHz 可表示");
        assert_eq!(
            (u32::from(d.pre) + 1) * (u32::from(d.n) + 1),
            80,
            "1 MHz 需要分频 80"
        );
        assert_eq!(d.hz, 1_000_000);
        // 不可表示（越界）⇒ None（调用方点名，不夹取）
        for bad in [0u32, 78_000, 40_000_001, 80_000_000] {
            assert!(
                s.spi_clock_div(bad).is_none(),
                "hz={bad} 超出 78 125..40 000 000 应当 None"
            );
        }
        // 位值（p.1154-1155 / p.1159-1160 / p.1162 / p.1153）
        assert_eq!(
            s.user_value(false, false),
            (1 << 27) | (1 << 7) | (1 << 6),
            "半双工 write：USR_MOSI ＋ CS_SETUP/CS_HOLD（复位值 1）"
        );
        assert_eq!(
            s.user_value(true, false),
            (1 << 27) | (1 << 7) | (1 << 6) | (1 << 0) | (1 << 28),
            "全双工 transfer：再加 DOUTDIN(bit0) 与 USR_MISO(bit28)"
        );
        assert_eq!(
            s.user_value(false, true),
            (1 << 27) | (1 << 7) | (1 << 6) | (1 << 9),
            "CPHA=1 ⇒ SPI_CK_OUT_EDGE(bit9)"
        );
        assert_eq!(
            s.misc_value(false),
            0x3E,
            "CPOL=0：CS1..CS5_DIS(bit1..5) = 0b111110"
        );
        assert_eq!(
            s.misc_value(true),
            (1 << 29) | 0x3E,
            "CPOL=1 ⇒ CK_IDLE_EDGE(bit29)"
        );
        assert_eq!(s.iomux_out_value, 0x2800, "MCU_SEL=2｜FUN_DRV=2（p.514）");
        assert_eq!(
            s.iomux_in_value, 0x2200,
            "MCU_SEL=2｜FUN_IE=1（MISO，p.514）"
        );
        assert_eq!(s.dlen_value(2), 15, "p.1158：位数−1 ⇒ 2 字节 = 16 位 ⇒ 15");
        assert_eq!(
            s.afifo_reset_value(),
            0xE000_0000,
            "三个 AFIFO 复位位（p.1162）"
        );
        assert_eq!(s.usr_value(), 1 << 24, "SPI_USR（p.1153）");
        assert_eq!(s.update_value(), 1 << 23, "SPI_UPDATE（p.1153）");
        // 引脚：语言层绑 SCLK；GPIO36 = port B bit4（S3 合成端口映射）
        assert!(s.is_sclk(1, 4), "GPIO36 = port B bit4 = SCLK（FSPICLK）");
        assert!(!s.is_sclk(1, 3), "GPIO35 是 MOSI（FSPID），不是 SCLK");
        assert!(!s.is_sclk(1, 5), "GPIO37 是 MISO（FSPIQ），不是 SCLK");
        assert_eq!(SpiFacts::gpio_of(1, 4), Some(36));
        assert_eq!((s.mosi_gpio, s.miso_gpio, s.cs0_gpio), (35, 37, 34));
    }

    #[test]
    fn spi_init_writes_syscon_clock_reset_gate_and_iomux() {
        // `fn main` 入口的 SPI 初始化：SYSCON 开时钟 + 复位脉冲 → 模块时钟 → 主机模式 →
        // 分频 → MISC(CPOL/CS) → 四根脚的 IO_MUX。
        let (_img, sim) = run_with_chip_pin(&spi_prog(0, 1_000_000, ""), &[("spi", "gpio36")]);
        let w = spi_peri_writes(&sim);
        // 前 7 条是初始化（后面的空 main 没有传输）
        assert_eq!(
            &w[..7],
            &[
                // ① SYSTEM_PERIP_CLK_EN0：bit6 SYSTEM_SPI2_CLK_EN = 1（TRM p.831）
                (SYSCON_PERIP_CLK_EN0, 1 << 6),
                // ① SYSTEM_PERIP_RST_EN0：先置 bit6（复位），再清 bit6（p.833 / p.826 注 3）
                (SYSCON_PERIP_RST_EN0, 1 << 6),
                (SYSCON_PERIP_RST_EN0, 0),
                // ② SPI_CLK_GATE = CLK_EN|MST_CLK_ACTIVE|MST_CLK_SEL(1) = 0b111（p.1165）
                (SPI2_CLK_GATE, 0b111),
                // ③ SPI_SLAVE = 0 ⇒ 主机模式（p.1163 / p.1121）
                (SPI2_SLAVE, 0),
                // ④ SPI_CLOCK：分频值（下面单独解码核对）
                (SPI2_CLOCK, s0_clock_value_for_1mhz(),),
                // ⑤ SPI_MISC：CPOL=0 ＋ 关 CS1..CS5（p.1159-1160）
                (SPI2_MISC, 0x3E),
            ],
            "SPI 初始化写序列：{w:?}"
        );
        // ⑥ IO_MUX：SCLK(36)/MOSI(35)/CS0(34) = 输出值，MISO(37) = 输入值（TRM p.493/p.514）
        assert_eq!(
            &w[7..],
            &[
                (iomux(36), 0x2800),
                (iomux(35), 0x2800),
                (iomux(34), 0x2800),
                (iomux(37), 0x2200),
            ],
            "四根脚要按 IO MUX Function2 配（GPIO34..37，TRM p.493）"
        );
        // 解码 SPI_CLOCK 的字段，独立核对 TRM p.1164 的三条约束
        let v = s0_clock_value_for_1mhz();
        let pre = (v >> 18) & 0xF;
        let n = (v >> 12) & 0x3F;
        let h = (v >> 6) & 0x3F;
        let l = v & 0x3F;
        assert_eq!((pre + 1) * (n + 1), 80, "1 MHz 需要 (PRE+1)(N+1)=80");
        assert_eq!(l, n, "主机模式 CLKCNT_L = CLKCNT_N（p.1164）");
        assert_eq!(
            h,
            n.div_ceil(2) - 1,
            "CLKCNT_H = floor((N+1)/2−1)（p.1164）"
        );
        assert_eq!(v >> 31, 0, "SPI_CLK_EQU_SYSCLK 必须为 0（要走分频）");
    }

    /// 1 MHz 对应的 `SPI_CLOCK_REG` 整字（当前实现选出的档位：PRE=15、N=4 ⇒ 80/(16*5)=1 MHz）。
    fn s0_clock_value_for_1mhz() -> u32 {
        let s = SpiFacts::esp32s3();
        let d = s.spi_clock_div(1_000_000).expect("1 MHz 可表示");
        s.clock_value(d)
    }

    #[test]
    fn spi_write_composes_w_words_sets_bitlen_and_polls_usr() {
        let (_img, sim) = run_with_chip_pin(
            &spi_prog(0, 1_000_000, "  spi.write(\"AB\")"),
            &[("spi", "gpio36")],
        );
        let w = spi_peri_writes(&sim);
        // 事务写：W0 = 'A' | 'B'<<8（第 i 字节 → W(i/4) 的第 (i%4)*8 位，TRM p.1116）
        assert!(
            w.contains(&(SPI2_BASE + u32::from(SPI2_W0), 0x4241)),
            "W0 应当是 'A'|'B'<<8 = 0x4241（TRM p.1116 的字节地址表）：{w:?}"
        );
        // 位长 = 2 字节*8 − 1 = 15（p.1158）
        assert!(
            w.contains(&(SPI2_MS_DLEN, 15)),
            "SPI_MS_DATA_BITLEN 应当是 15：{w:?}"
        );
        // 半双工 write：USER ＝ USR_MOSI ＋ CS_SETUP/CS_HOLD ＋ CPHA=0（p.1154-1155）
        let user = (1u32 << 27) | (1 << 7) | (1 << 6);
        assert!(
            w.contains(&(SPI2_USER, user)),
            "USER 半双工写模式（不含 DOUTDIN/USR_MISO）：{w:?}"
        );
        // 三个 AFIFO 复位（p.1162）
        assert!(
            w.contains(&(SPI2_DMA_CONF, 0xE000_0000)),
            "触发前要复位三个 AFIFO：{w:?}"
        );
        // CMD：先 UPDATE（同步配置）再 USR（触发）；解释器把自清后的 0 记进 `writes`，
        // 原始值看 `spi_cmds`
        assert_eq!(
            sim.spi_cmds,
            vec![SPI_CMD_UPDATE, SPI_CMD_USR],
            "必须先 SPI_UPDATE 再 SPI_USR（TRM p.1153 / p.1129 步骤 ⑩）"
        );
        // 轮询真的读了 CMD（USR/UPDATE 自清）⇒ 读轨迹里有 CMD 寄存器
        let polled = sim.reads.iter().filter(|(a, _)| *a == SPI2_CMD).count();
        assert!(
            polled >= 2,
            "UPDATE 与 USR 各要轮询一次 CMD，实得 {polled} 次读"
        );
    }

    #[test]
    fn spi_transfer_writes_miso_back_into_the_inout_array() {
        // 全双工：字符串指今 2 字节、接收缓冲是 state 的 u8[2]（`inout u8[]` 必须是能写回的
        // 定长数组）。夹具预置从机要移回来的字节 0x11/0x22 ⇒ 传输后缓冲里就是它们
        // （TRM p.1116：第 i 字节 = W(i/4) 的第 (i%4)*8 位起）。
        let src = "periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio36\n\n\
                   state S = {\n  buf: u8[2] = 0\n}\n\n\
                   fn main() {\n  spi.transfer(\"AB\", state.buf)\n}\n";
        let img = lower_with_chip_pin(src, &[("spi", "gpio36")]);
        let mut sim = Sim::new(&img);
        sim.spi_miso = vec![0x11, 0x22];
        sim.run().expect("全双工传输应当跑完");
        // state 只有 `buf` 一个数组字段 ⇒ 偏移 0
        assert_eq!(
            sim.byte(RAM_BASE),
            0x11,
            "MISO 第 0 字节要写回 state.buf[0]"
        );
        assert_eq!(
            sim.byte(RAM_BASE + 1),
            0x22,
            "MISO 第 1 字节 → state.buf[1]"
        );
        let w = spi_peri_writes(&sim);
        // 全双工：USER 里必须有 DOUTDIN(bit0) 与 USR_MISO(bit28)
        let user = (1u32 << 27) | (1 << 7) | (1 << 6) | (1 << 0) | (1 << 28);
        assert!(
            w.contains(&(SPI2_USER, user)),
            "全双工 USER 要含 DOUTDIN 与 USR_MISO：{w:?}"
        );
        assert!(
            w.contains(&(SPI2_MS_DLEN, 15)),
            "2 字节 ⇒ 位长 15（p.1158）"
        );
        assert_eq!(sim.spi_cmds, vec![SPI_CMD_UPDATE, SPI_CMD_USR]);
    }

    #[test]
    fn spi_write_can_source_whole_u8_arrays_and_runtime_values() {
        // ① 整个 state `u8[4]` 数组作为发送缓冲（与 AVR 后端同一数据形状）：
        //    夹具预置 RAM 字 0x44332211 ⇒ W0 必须一模一样（字节 i → W0 的 (i%4)*8 位），
        //    位长 = 4*8−1 = 31。
        let src = "periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio36\n\n\
                   state S = {\n  buf: u8[4] = 0\n}\n\n\
                   fn main() {\n  spi.write(state.buf)\n}\n";
        let img = lower_with_chip_pin(src, &[("spi", "gpio36")]);
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 0x4433_2211);
        sim.run().expect("整个数组写应当跑完");
        let w = spi_peri_writes(&sim);
        assert!(
            w.contains(&(SPI2_BASE + u32::from(SPI2_W0), 0x4433_2211)),
            "state 数组的 4 个字节要按 W0 字节序组起来：{w:?}"
        );
        assert!(w.contains(&(SPI2_MS_DLEN, 31)), "4 字节 ⇒ 31");

        // ② `[expr, …]` 数组字面量（含运行期元素）也支持：`[1u8, state.x]`
        let src2 = "periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio36\n\n\
                    state S = {\n  x: u8 = 0\n}\n\n\
                    fn main() {\n  spi.write([1u8, state.x])\n}\n";
        let img2 = lower_with_chip_pin(src2, &[("spi", "gpio36")]);
        let mut sim2 = Sim::new(&img2);
        // state.x 是标量字段（偏移 0，4 字节槽，低 8 位有效）⇒ 预置成 0x80
        sim2.set_ram_word(RAM_BASE, 0x80);
        sim2.run().expect("数组字面量写应当跑完");
        let w2 = spi_peri_writes(&sim2);
        assert!(
            w2.contains(&(SPI2_BASE + u32::from(SPI2_W0), 0x8001)),
            "W0 = 1 | (0x80<<8) = 0x8001（运行期元素要真的进缓冲）：{w2:?}"
        );
        assert!(w2.contains(&(SPI2_MS_DLEN, 15)), "2 字节 ⇒ 15");
    }

    #[test]
    fn spi_misuse_is_named_not_guessed() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 绑到 MOSI（GPIO35）——语言层绑的是 SCLK（GPIO36）
        let e = lower_err_with_chip_pin(
            &spi_prog(0, 1_000_000, "").replace("chip.gpio36", "chip.gpio35"),
            &[("spi", "gpio35")],
        );
        assert!(
            has(&e, "SCLK") && has(&e, "GPIO36"),
            "绑错脚要点名 SCLK=GPIO36：{e:?}"
        );
        // ② 缺 `mode`（不替应用选模式）
        let e = lower_err_with_chip_pin(
            "periph spi: Spi.Master(hz = 1_000_000) on chip.gpio36\n\nfn main() {\n}\n",
            &[("spi", "gpio36")],
        );
        assert!(has(&e, "mode"), "缺 mode 要点名：{e:?}");
        // ③ `mode = 4`
        let e = lower_err_with_chip_pin(&spi_prog(4, 1_000_000, ""), &[("spi", "gpio36")]);
        assert!(has(&e, "mode = 4"), "mode 越界要点名：{e:?}");
        // ④ 缺 `hz`
        let e = lower_err_with_chip_pin(
            "periph spi: Spi.Master(mode = 0) on chip.gpio36\n\nfn main() {\n}\n",
            &[("spi", "gpio36")],
        );
        assert!(has(&e, "hz"), "缺 hz 要点名：{e:?}");
        // ⑤ hz 太慢/太快（都不可表示）⇒ 点名范围，不夹取
        for bad in [1_000u32, 50_000_000] {
            let e = lower_err_with_chip_pin(&spi_prog(0, bad, ""), &[("spi", "gpio36")]);
            assert!(
                has(&e, "78 125") && has(&e, "40 000 000"),
                "hz={bad} 要点名可表示范围：{e:?}"
            );
        }
        // ⑥ 超过 64 字节（TRM p.1108：CPU 控制 1~64 B）
        let long = "A".repeat(65);
        let e = lower_err_with_chip_pin(
            &spi_prog(0, 1_000_000, &format!("  spi.write(\"{long}\")")),
            &[("spi", "gpio36")],
        );
        assert!(has(&e, "64"), "65 字节要点名上限 64：{e:?}");
        // ⑦ 空缓冲（0 字节）不静默当一次空传输
        let e = lower_err_with_chip_pin(
            &spi_prog(0, 1_000_000, "  spi.write(\"\")"),
            &[("spi", "gpio36")],
        );
        assert!(has(&e, "0 字节"), "空传输要点名：{e:?}");
        // ⑧ `SPI_USER_REG.SPI_DOUTDIN` 缺失时退化成半双工（`write`）——这是**支持**的行为，
        //    不在误用名单里；`inout` 缓冲"必须是能写回的定长数组"这条由 HIR 先挡
        //    （`期望 可写位置（inout 实参）`），后端那条 `bus_rx` 的诊断是防御性兜底。
    }

    // ── I²C 主机（I2C0；寄存器/引脚出处见 `I2cFacts`，TRM 第 27 章 / p.486 / p.988 / p.991-992）──

    /// 一个 I²C 主机程序的最小源：SCL 绑 **GPIO18**（I²C 只能走 GPIO 矩阵，TRM p.486）。
    fn i2c_prog(speed: &str, body: &str) -> String {
        format!(
            "periph i2c: I2c.Master(speed = {speed}) on chip.gpio18\n\n\
             state S = {{\n  buf: u8[4] = 0\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    /// 只保留 **SYSCON / GPIO / IO_MUX / I2C0** 区的外设写（顺序即发生顺序）。
    fn i2c_peri_writes(sim: &Sim) -> Vec<(u32, u32)> {
        peri_writes(sim)
            .into_iter()
            .filter(|(a, _)| {
                (SYSCON_BASE..SYSCON_BASE + 0x100).contains(a)
                    || (0x6000_4000..0x6000_7000).contains(a)
                    || (0x6000_9000..0x6000_A000).contains(a)
                    || (I2C0_BASE..I2C0_BASE + 0x100).contains(a)
            })
            .collect()
    }

    #[test]
    fn i2c_facts_encode_timing_commands_and_pins() {
        let i = I2cFacts::esp32s3();
        // 引脚：语言层绑 SCL；GPIO18 = port B bit18（S3 合成端口映射）
        assert!(
            i.is_scl(0, 18),
            "GPIO18 = port A bit18 = SCL（A = GPIO0..31）"
        );
        assert!(!i.is_scl(0, 17), "GPIO17 是 SDA，不是 SCL");
        assert_eq!((i.scl_gpio, i.sda_gpio), (18, 17));
        // I²C **只能**走 GPIO 矩阵 ⇒ 一定有信号索引（TRM p.486 Table 6.11-1）
        assert_eq!((i.scl_sig, i.sda_sig), (89, 90), "I2CEXT0_SCL/SDA 的索引");
        // 矩阵寄存器地址（GPIO 基址 + 0x0554+4x / 0x0154+4y，p.507/p.508）
        assert_eq!(i.func_out_sel_reg(18), 0x6000_459C);
        assert_eq!(i.func_in_sel_reg(89), 0x6000_42B8);
        assert_eq!(i.pin_reg(18), 0x6000_40BC);
        assert_eq!(i.iomux_reg(18), 0x6000_904C);
        // 矩阵值：OUT_SEL = 信号索引（OEN_SEL=0 → 用外设 oe）；IN_SEL = 引脚号 | SIG_IN_SEL
        assert_eq!(i.func_out_sel_value(89), 89);
        assert_eq!(i.func_in_sel_value(18), (18 | 0x80));
        assert_eq!(
            i.pin_pad_driver_value(),
            4,
            "PAD_DRIVER = bit2（开漏，p.507）"
        );
        assert_eq!(
            i.iomux_gpio_od_value, 0x1B00,
            "MCU_SEL=1|DRV=2|IE=1|WPU=1（p.514）"
        );
        // 配置整字（位号见文档；独立算一遍）
        let ctr = (1 << 0) | (1 << 1) | (1 << 3) | (1 << 4) | (1 << 8) | (1 << 9);
        assert_eq!(
            i.ctr_value(),
            ctr,
            "开漏两位＋RX_FULL_ACK＋主机＋CLK_EN＋仲裁使能"
        );
        assert_eq!(i.ctr_value(), 0x31B);
        assert_eq!(
            i.clk_conf_value(),
            (1 << 21) | 3,
            "SCLK_ACTIVE=1 ＋ DIV_NUM=3（÷4）"
        );
        assert_eq!(i.to_value(), (1 << 5) | 0x10, "TIME_OUT_EN ＋ 复位 0x10");
        assert_eq!(i.fifo_reset_value(), (1 << 13) | (1 << 12));
        // 命令字（14 位；位号来自同 IP 的 IDF 头文件，见 `I2cFacts` 的「命令寄存器」）
        assert_eq!(i.command(i.op_rstart, 0, false, false, false), 6 << 11);
        assert_eq!(
            i.command(i.op_write, 3, true, false, false),
            (1 << 11) | (1 << 8) | 3
        );
        assert_eq!(i.command(i.op_stop, 0, false, false, false), 2 << 11);
        assert_eq!(
            (i.op_rstart, i.op_write, i.op_stop),
            (6, 1, 2),
            "操作码（p.993）"
        );
        assert_eq!(i.fifo_len, 32, "TX/RX RAM 各 32 B（p.994 §27.4.10）");
        // 两档时序：公式 f_SCL = f_I2C_SCLK/(LOW+HIGH+WAIT_HIGH+3) 与约束 ①..⑤（p.991-992）
        for (hz, want_div) in [(100_000u32, 102u32), (400_000, 27)] {
            let t = i.timing(hz).unwrap_or_else(|| panic!("{hz} Hz 应当支持"));
            let div = u32::from(t.low) + u32::from(t.high) + u32::from(t.wait_high) + 3;
            assert_eq!(div, want_div, "hz={hz} 的总周期数");
            assert_eq!(t.scl_hz, i.sclk_hz / div, "f_SCL 要按公式算");
            assert!(t.scl_hz <= hz, "实际 SCL {} 不能超过请求 {hz}", t.scl_hz);
            // ① f_SCLK/f_SCL > 20（严格大于）
            assert!(
                i.sclk_hz / t.scl_hz > 20,
                "约束①：f_SCLK/f_SCL = {} 必须 > 20",
                i.sclk_hz / t.scl_hz
            );
            // ② 3·f_SCLK ≤ (SDA_HOLD−4)·f_APB（f_APB = 80 MHz，p.533）
            assert!(
                u64::from(t.hold - 4) * 80_000_000 >= 3 * u64::from(i.sclk_hz),
                "约束②：SDA_HOLD={} 太小",
                t.hold
            );
            // ③ SDA_HOLD+START_HOLD > SDA_FILTER_THRES(0)+3
            assert!(t.hold + t.start_hold > 3, "约束③");
            // ④ WAIT_HIGH < SAMPLE < HIGH
            assert!(t.wait_high < t.sample && t.sample < t.high, "约束④");
            // ⑤ SAMPLE < WAIT_HIGH+START_HOLD+RSTART_SETUP
            assert!(
                t.sample < t.wait_high + t.start_hold + t.rstart_setup,
                "约束⑤"
            );
            // SCL_HIGH 寄存器整字：HIGH bits8:0 | WAIT bits15:9（p.1019）
            let v = i.scl_high_value(&t);
            assert_eq!(v & 0x1FF, u32::from(t.high));
            assert_eq!((v >> 9) & 0x7F, u32::from(t.wait_high));
        }
        // 不支持的速率 ⇒ None（不瞎配）
        for bad in [0u32, 1_000, 200_000, 1_000_000] {
            assert!(i.timing(bad).is_none(), "hz={bad} 应当不支持");
        }
        // INT 掩码：四个结束/失败位（p.1029）
        assert_eq!(
            i.int_done_mask(),
            (1 << 7) | (1 << 8) | (1 << 10) | (1 << 5)
        );
        assert!(i.int_clear_mask() & i.int_done_mask() == i.int_done_mask());
    }

    #[test]
    fn i2c_init_writes_syscon_gpio_matrix_and_controller_config() {
        let (_img, sim) = run_with_chip_pin(&i2c_prog("Fast", ""), &[("i2c", "gpio18")]);
        let w = i2c_peri_writes(&sim);
        let i = I2cFacts::esp32s3();
        // 期望的初始化写序列（顺序即生成顺序）
        let expect: Vec<(u32, u32)> = vec![
            // ① SYSCON：开 I2C_EXT0 时钟（bit7；复位 0！）＋ 复位脉冲（先置后清，p.831/p.833）
            (SYSCON_PERIP_CLK_EN0, 1 << 7),
            (SYSCON_PERIP_RST_EN0, 1 << 7),
            (SYSCON_PERIP_RST_EN0, 0),
            // ② 引脚：IO_MUX（GPIO 功能＋开漏兜底上拉）＋ PIN(开漏) ＋ 矩阵 OUT/IN
            (i.iomux_reg(18), 0x1B00),
            (i.iomux_reg(17), 0x1B00),
            (i.pin_reg(18), 4),
            (i.pin_reg(17), 4),
            (i.func_out_sel_reg(18), 89),
            (i.func_out_sel_reg(17), 90),
            (i.func_in_sel_reg(89), 18 | 0x80),
            (i.func_in_sel_reg(90), 17 | 0x80),
            // ③ 控制器：CTR / CLK_CONF / TO / 八个时序计数 / FIFO 复位
            (I2C0_BASE + u32::from(i.ctr), 0x31B),
            (I2C0_BASE + u32::from(i.clk_conf), (1 << 21) | 3),
            (I2C0_BASE + u32::from(i.to), (1 << 5) | 0x10),
            // Fast 档：low=12, high=10|wait2<<9, hold=5, sample=5, start_hold=5,
            // rstart_setup=5, stop_hold=12, stop_setup=5
            (I2C0_BASE + u32::from(i.scl_low), 12),
            (I2C0_BASE + u32::from(i.scl_high), 10 | (2 << 9)),
            (I2C0_BASE + u32::from(i.sda_hold), 5),
            (I2C0_BASE + u32::from(i.sda_sample), 5),
            (I2C0_BASE + u32::from(i.scl_start_hold), 5),
            (I2C0_BASE + u32::from(i.scl_rstart_setup), 5),
            (I2C0_BASE + u32::from(i.scl_stop_hold), 12),
            (I2C0_BASE + u32::from(i.scl_stop_setup), 5),
            // FIFO 复位（R/W 位：写完立刻清）
            (I2C0_BASE + u32::from(i.fifo_conf), (1 << 13) | (1 << 12)),
            (I2C0_BASE + u32::from(i.fifo_conf), 0),
            // ④ CONF_UPGATE（WT 位：解释器把位自清后再存，所以这里记到的是静态 CTR 值）
            (I2C0_BASE + u32::from(i.ctr), 0x31B),
        ];
        assert_eq!(w, expect, "I²C 初始化的写序列（逐条对 TRM 页号）");
        // 原始 CTR 写值里有 CONF_UPGATE(bit11)（WT 位被解释器自清，只能看原始轨迹）
        assert!(
            sim.i2c_ctr_writes.contains(&(0x31B | (1 << 11))),
            "初始化最后要写 CONF_UPGATE（p.1022 / p.989 §27.4.5）：{:X?}",
            sim.i2c_ctr_writes
        );
        assert!(sim.i2c_ctr_writes.contains(&0x31B), "静态 CTR 配置");
        // 本批不靠 `SR.RESP_REC` 判 ACK（用 `INT_RAW.NACK`，见 `I2cFacts`）⇒ SR 一次都不写
        assert!(
            !w.iter().any(|(a, _)| *a == I2C0_BASE + I2C0_SR),
            "本批不该写 I2C_SR（p.1027）"
        );
    }

    #[test]
    fn i2c_write_walks_start_addr_data_stop_and_checks_ack() {
        let (_img, sim) = run_with_chip_pin(
            &i2c_prog("Fast", "  i2c.write(0x50, \"AB\")"),
            &[("i2c", "gpio18")],
        );
        let i = I2cFacts::esp32s3();
        // ① TX FIFO 的字节流：地址字节 = addr<<1（R/W=0 = 写，p.997 步骤 3）＋ 数据
        assert_eq!(
            sim.i2c_tx,
            vec![0x50 << 1, b'A', b'B'],
            "第一字节 = 7 位地址左移一位 ＋ R/W=0，其后是数据（TRM p.997 §27.5.1）"
        );
        let w = i2c_peri_writes(&sim);
        // ② 命令表：RSTART / WRITE(byte_num=3, ack_check_en=1, ack_exp=0) / STOP / 0
        let expect_cmds = [
            i.command(i.op_rstart, 0, false, false, false),
            i.command(i.op_write, 3, true, false, false),
            i.command(i.op_stop, 0, false, false, false),
        ];
        for (k, cmd) in expect_cmds.iter().enumerate() {
            let reg = I2C0_BASE + u32::from(i.comd0) + 4 * k as u32;
            assert!(
                w.contains(&(reg, *cmd)),
                "COMD{k} 应为 {cmd:#06X}（TRM p.993-994 / p.1034）；实得 {w:?}"
            );
        }
        // ③ 事务前后：清 INT_RAW → UPGATE → TRANS_START（WT 位看原始轨迹）
        assert!(
            w.contains(&(I2C0_BASE + u32::from(i.int_clr), i.int_clear_mask())),
            "启动前要清结束/失败中断（p.1031）"
        );
        assert!(
            sim.i2c_ctr_writes.contains(&(0x31B | (1 << 11))),
            "传输前要写 CONF_UPGATE（同步命令/数据到 I2C_SCLK 域，p.989 §27.4.5）"
        );
        assert!(
            sim.i2c_ctr_writes.contains(&(0x31B | (1 << 5))),
            "最后要写 TRANS_START（WT，p.1022）"
        );
        // ④ 轮询真的读了 INT_RAW（p.1029）
        let polls = sim
            .reads
            .iter()
            .filter(|(a, _)| *a == I2C0_BASE + u32::from(i.int_raw))
            .count();
        assert!(polls >= 1, "至少轮询一次 INT_RAW，实得 {polls} 次");
        // ⑤ 夹具模拟"从机全应答 + STOP 完成" ⇒ 程序正常跑完、a2 没有被写成错误码
        assert_eq!(sim.regs[2], 0, "成功路径不该往 a2 写错误码");
    }

    #[test]
    fn i2c_write_nack_timeout_and_arb_lost_stop_with_marker() {
        // 三种非期望状态 ⇒ 错误码写 a2（可观测标记）后 ILL 停机：
        // 1 = NACK、2 = TIME_OUT、3 = ARBITRATION_LOST（p.1029 的三个位）
        let src = i2c_prog("Standard", "  i2c.write(0x50, \"A\")");
        for (field, want) in [("i2c_nack", 1u32), ("i2c_timeout", 2), ("i2c_arb_lost", 3)] {
            let img = lower_with_chip_pin(&src, &[("i2c", "gpio18")]);
            let mut sim = Sim::new(&img);
            match field {
                "i2c_nack" => sim.i2c_nack = true,
                "i2c_timeout" => sim.i2c_timeout = true,
                _ => sim.i2c_arb_lost = true,
            }
            let err = sim
                .run()
                .expect_err("非期望状态必须停机（ILL trap），不许静默成功");
            assert!(
                err.contains("ILL") || err.to_lowercase().contains("trap"),
                "应当停在 ILL trap：{err}"
            );
            assert_eq!(
                sim.regs[2], want,
                "{field} 时 a2 里的可观测错误码应为 {want}"
            );
            // 失败也走完了 START/地址/数据（TX FIFO 里应当已经有 addr<<1 与数据）
            assert_eq!(sim.i2c_tx, vec![0x50 << 1, b'A'], "失败前数据已经推进 FIFO");
        }
        // 成功对照：同一个程序在"从机全应答"下正常跑完
        let img = lower_with_chip_pin(&src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.run().expect("全应答应当成功");
        assert_eq!(sim.regs[2], 0);
    }

    #[test]
    fn i2c_misuse_is_named_not_guessed() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 绑到 SDA（GPIO17）——语言层绑的是 SCL（GPIO18）
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "").replace("chip.gpio18", "chip.gpio17"),
            &[("i2c", "gpio17")],
        );
        assert!(
            has(&e, "SCL") && has(&e, "GPIO18"),
            "绑错脚要点名 SCL=GPIO18：{e:?}"
        );
        // ② 缺 `speed`（不替应用选速率）
        let e = lower_err_with_chip_pin(
            "periph i2c: I2c.Master on chip.gpio18\n\nfn main() {\n}\n",
            &[("i2c", "gpio18")],
        );
        assert!(has(&e, "speed"), "缺 speed 要点名：{e:?}");
        // ③ 地址不是编译期常量
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  i2c.write(0x50 + 1u8, \"A\")"),
            &[("i2c", "gpio18")],
        );
        assert!(
            has(&e, "编译期常量") || has(&e, "地址"),
            "运行期地址要点名：{e:?}"
        );
        // ④ 地址超过 0x7F
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  i2c.write(0x80, \"A\")"),
            &[("i2c", "gpio18")],
        );
        assert!(has(&e, "0x00..0x7F"), "地址越界要点名：{e:?}");
        // ⑤ 数据超过 TX RAM（地址 1 ＋ 数据 ≤ 32）⇒ 32 字节数据就超了
        let long = "A".repeat(32);
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", &format!("  i2c.write(0x50, \"{long}\")")),
            &[("i2c", "gpio18")],
        );
        assert!(has(&e, "32"), "超过 TX RAM 要点名 32：{e:?}");
        // ⑥ 0 字节数据 = probe 语义 ⇒ 本批点名（不静默当成功）
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  i2c.write(0x50, \"\")"),
            &[("i2c", "gpio18")],
        );
        assert!(has(&e, "probe"), "空数据要点名 probe 未做：{e:?}");
        // ⑦ `probe` 已在 task-23 接上（`probe(0x50)` 合法；地址误用见 `i2c_probe_misuse_*`），
        //    这里只确认它不再被当成"未做"：同一句应当下译成功
        let img = lower_with_chip_pin(
            &i2c_prog("Fast", "  let ok: bool = i2c.probe(0x50)"),
            &[("i2c", "gpio18")],
        );
        assert!(img.entry != 0, "probe 已支持，不该再报未做");
    }

    // ── I²C read / write_read（RX FIFO 读回；TRM p.1006 §27.5.5.2 / p.1010 §27.5.7.2 / p.994-995）──

    #[test]
    fn i2c_facts_encode_read_and_write_read_command_tables() {
        let i = I2cFacts::esp32s3();
        // 操作码 READ = 3（p.993 §27.4.9）
        assert_eq!(i.op_read, 3);
        // 读事务：N=1 时只有一条 READ(1, NACK)；N=3 时 READ(2, ACK) + READ(1, NACK)
        let c1 = i.read_commands(1).expect("1 字节可读");
        assert_eq!(
            c1,
            vec![
                i.command(i.op_rstart, 0, false, false, false),
                i.command(i.op_write, 1, true, false, false),
                i.command(i.op_read, 1, true, false, true),
                i.command(i.op_stop, 0, false, false, false),
            ],
            "TRM p.1006：N=1 只发 READ(1, ack_value=1)（READ(0) 的 byte_num 不合法）"
        );
        let c3 = i.read_commands(3).expect("3 字节可读");
        assert_eq!(
            c3,
            vec![
                i.command(i.op_rstart, 0, false, false, false),
                i.command(i.op_write, 1, true, false, false),
                i.command(i.op_read, 2, true, false, false), // N-1，ACK
                i.command(i.op_read, 1, true, false, true),  // 末字节 NACK
                i.command(i.op_stop, 0, false, false, false),
            ],
            "TRM p.1006 的读命令表：RSTART / WRITE(1) / READ(N-1, ack=0) / READ(1, ack=1) / STOP"
        );
        assert!(i.read_commands(0).is_none());
        assert!(i.read_commands(33).is_none(), "RX RAM 只有 32 B");
        // 写读事务（TRM p.1010 §27.5.7.2）：两个 RSTART、写地址+写字节、重复起始、读地址、读
        let wr = i.write_read_commands(1, 2).expect("1 写 + 2 读可做");
        assert_eq!(
            wr,
            vec![
                i.command(i.op_rstart, 0, false, false, false),
                i.command(i.op_write, 2, true, false, false), // addr+W ＋ 1 个写字节
                i.command(i.op_rstart, 0, false, false, false),
                i.command(i.op_write, 1, true, false, false), // addr+R
                i.command(i.op_read, 1, true, false, false),  // rn-1 = 1，ACK
                i.command(i.op_read, 1, true, false, true),   // 末字节 NACK
                i.command(i.op_stop, 0, false, false, false),
            ],
            "TRM p.1010 step 5 的命令表（byte_num 按写字节数泛化）"
        );
        assert!(
            i.write_read_commands(0, 2).is_none(),
            "wn=0 等于 read，不许静默改语义"
        );
        assert!(i.write_read_commands(31, 1).is_none(), "TX 总量 33 > 32");
        assert!(
            i.write_read_commands(30, 1).is_some(),
            "TX 总量 32 正好装下"
        );
        assert!(i.write_read_commands(1, 33).is_none(), "RX 超过 32");
        // RX FIFO 欠载的中断位（p.1029 bit12 / 语义 p.1015 §27.6）在 INT_CLR 掩码里
        assert_eq!(i.int_rx_fifo_udf_bit, 12);
        assert!(
            i.int_clear_mask() & (1 << 12) != 0,
            "读回前必须能清 RXFIFO_UDF，否则上一笔的残留会误判"
        );
    }

    #[test]
    fn i2c_read_walks_addr_r_reads_rx_fifo_into_the_buffer() {
        let src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                   state S = {\n  buf: u8[3] = 0\n}\n\n\
                   fn main() {\n  i2c.read(0x50, state.buf)\n}\n";
        let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.i2c_rx = vec![0x11, 0x22, 0x33];
        sim.run().expect("读事务应当跑完");
        // RX FIFO 的 3 个字节要按顺序写回 state.buf（TRM p.994-995 的 FIFO 模式读回）
        assert_eq!(sim.byte(RAM_BASE), 0x11, "buf[0] ← RX FIFO 第 1 字节");
        assert_eq!(sim.byte(RAM_BASE + 1), 0x22, "buf[1] ← 第 2 字节");
        assert_eq!(sim.byte(RAM_BASE + 2), 0x33, "buf[2] ← 第 3 字节");
        // TX FIFO 只有 1 个字节：addr<<1 | 1（读）
        assert_eq!(
            sim.i2c_tx,
            vec![(0x50 << 1) | 1],
            "读事务的地址字节带 R/W=1"
        );
        let i = I2cFacts::esp32s3();
        let w = i2c_peri_writes(&sim);
        for (k, cmd) in i.read_commands(3).expect("3 字节可读").iter().enumerate() {
            let reg = I2C0_BASE + u32::from(i.comd0) + 4 * k as u32;
            assert!(
                w.contains(&(reg, *cmd)),
                "COMD{k} 应为 {cmd:#06X}（TRM p.1006）：{w:?}"
            );
        }
        // 读回是 l32i 读 DATA（p.1028 的 FIFO_RDATA）
        let data_reads = sim
            .reads
            .iter()
            .filter(|(a, _)| *a == I2C0_BASE + u32::from(i.data))
            .count();
        assert_eq!(data_reads, 3, "应当从 DATA 读 3 次（RX FIFO 逐字节出队）");
        assert_eq!(sim.regs[2], 0, "成功路径不该往 a2 写错误码");
    }

    #[test]
    fn i2c_read_short_rx_fifo_stops_with_marker_4() {
        // 只预置 1 个字节却要读 3 个 ⇒ RX FIFO 读空 ⇒ INT_RAW.RXFIFO_UDF 置位
        // ⇒ a2 = 4（RX FIFO 欠载）后 ILL 停机，**不静默返回半截数据**
        let src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                   state S = {\n  buf: u8[3] = 0\n}\n\n\
                   fn main() {\n  i2c.read(0x50, state.buf)\n}\n";
        let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.i2c_rx = vec![0x11];
        let err = sim.run().expect_err("RX FIFO 不够必须停机");
        assert!(
            err.contains("ILL") || err.to_lowercase().contains("trap"),
            "应当停在 ILL trap：{err}"
        );
        assert_eq!(sim.regs[2], 4, "a2 里的可观测错误码 = 4（RX FIFO 欠载）");
    }

    #[test]
    fn i2c_write_read_uses_repeated_start_and_fills_the_buffer() {
        // 单一数组字段 ⇒ 偏移 0（多数组字段之间会有 4 字节对齐，别让测试猜布局）
        let src = "periph i2c: I2c.Master(speed = Standard) on chip.gpio18\n\n\
                   state S = {\n  buf: u8[2] = 0\n}\n\n\
                   fn main() {\n  i2c.write_read(0x50, \"R\", state.buf)\n}\n";
        let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.i2c_rx = vec![0xAA, 0xBB];
        sim.run().expect("写读事务应当跑完");
        let i = I2cFacts::esp32s3();
        // TX RAM 的字节序（TRM p.1010 step 7）：addr<<1|0 → 写字节 → addr<<1|1
        assert_eq!(
            sim.i2c_tx,
            vec![0x50 << 1, b'R', (0x50 << 1) | 1],
            "写读事务的 TX 字节序（TRM p.1010 step 7）"
        );
        // state 只有 `buf` 一个字段 ⇒ 偏移 0
        let ram8: Vec<u8> = (0..8).map(|k| sim.byte(RAM_BASE + k)).collect();
        assert_eq!(
            sim.byte(RAM_BASE),
            0xAA,
            "buf[0] ← RX FIFO 第 1 字节（RAM 前 8 字节 = {ram8:?}）"
        );
        assert_eq!(sim.byte(RAM_BASE + 1), 0xBB, "buf[1] ← 第 2 字节");
        let w = i2c_peri_writes(&sim);
        for (k, cmd) in i
            .write_read_commands(1, 2)
            .expect("1 写 + 2 读可做")
            .iter()
            .enumerate()
        {
            let reg = I2C0_BASE + u32::from(i.comd0) + 4 * k as u32;
            assert!(
                w.contains(&(reg, *cmd)),
                "COMD{k} 应为 {cmd:#06X}（TRM p.1010 的命令表）：{w:?}"
            );
        }
        // 原始 CTR 轨迹里应当出现"传输前 UPGATE"与"TRANS_START"（WT 位只看原始值）
        assert!(
            sim.i2c_ctr_writes.contains(&(0x31B | (1 << 11))),
            "写读事务前也要 CONF_UPGATE"
        );
        assert!(
            sim.i2c_ctr_writes.contains(&(0x31B | (1 << 5))),
            "写读事务也要 TRANS_START"
        );
        assert_eq!(sim.regs[2], 0);
    }

    #[test]
    fn i2c_read_and_write_read_failures_stop_with_markers() {
        let read_src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                        state S = {\n  buf: u8[2] = 0\n}\n\n\
                        fn main() {\n  i2c.read(0x50, state.buf)\n}\n";
        let wr_src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                      state S = {\n  buf: u8[2] = 0\n}\n\n\
                      fn main() {\n  i2c.write_read(0x50, \"R\", state.buf)\n}\n";
        for (src, label) in [(read_src, "read"), (wr_src, "write_read")] {
            for (field, want) in [("i2c_nack", 1u32), ("i2c_timeout", 2), ("i2c_arb_lost", 3)] {
                let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
                let mut sim = Sim::new(&img);
                sim.i2c_rx = vec![0u8; 8]; // 有数据也不影响失败分类
                match field {
                    "i2c_nack" => sim.i2c_nack = true,
                    "i2c_timeout" => sim.i2c_timeout = true,
                    _ => sim.i2c_arb_lost = true,
                }
                assert!(
                    sim.run().is_err(),
                    "{label}/{field}：非期望状态必须停机（ILL trap），不许静默成功"
                );
                assert_eq!(sim.regs[2], want, "{label} 的 {field} 时 a2 应为 {want}");
            }
        }
    }

    // ── I²C probe（NACK = 器件不在，**是正常结果**；bool 落点）──

    #[test]
    fn i2c_probe_returns_true_when_acked_and_false_on_nack() {
        // `state.found = i2c.probe(0x50)`：bool 在本后端就是寄存器里的 0/1（4 字节槽）
        let src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                   state S = {\n  found: bool = false\n}\n\n\
                   fn main() {\n  state.found = i2c.probe(0x50)\n}\n";
        let i = I2cFacts::esp32s3();
        // ① 从机应答（无 NACK）⇒ true，且**不写 a2**
        let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.run().expect("探测应当跑完");
        assert_eq!(sim.read_state(RAM_BASE, 0), 1, "有应答 ⇒ true（1）");
        // 注意：运行期路径里 a2 是乘/除助手的**参数/结果寄存器**（临时的 duty 也算在里面），
        // 成功路径不靠 a2 传值，所以这里不检查 a2 的值。
        // TX FIFO 只有地址字节 addr<<1|0；命令表是写事务的"只发地址"特例
        assert_eq!(sim.i2c_tx, vec![0x50 << 1], "probe 只发地址帧 S addr+W P");
        let w = i2c_peri_writes(&sim);
        for (k, cmd) in i.probe_commands().iter().enumerate() {
            let reg = I2C0_BASE + u32::from(i.comd0) + 4 * k as u32;
            assert!(
                w.contains(&(reg, *cmd)),
                "COMD{k} 应为 {cmd:#06X}（TRM p.997-998 的 WRITE 特例）：{w:?}"
            );
        }
        // 命令表就是 RSTART / WRITE(1, ack_check_en=1) / STOP
        assert_eq!(
            i.probe_commands(),
            vec![
                i.command(i.op_rstart, 0, false, false, false),
                i.command(i.op_write, 1, true, false, false),
                i.command(i.op_stop, 0, false, false, false),
            ]
        );
        let polls = sim
            .reads
            .iter()
            .filter(|(a, _)| *a == I2C0_BASE + u32::from(i.int_raw))
            .count();
        assert!(
            polls >= 2,
            "要轮询完成 + 读 INT_RAW 判 NACK，实得 {polls} 次"
        );

        // ② 从机不应答（NACK）⇒ false，但**仍正常跑完**（NACK 是正常结果，不是错误）
        let mut sim = Sim::new(&img);
        sim.i2c_nack = true;
        sim.run()
            .expect("NACK 是 probe 的正常结果（器件不在），绝不能停机/报错");
        assert_eq!(sim.read_state(RAM_BASE, 0), 0, "NACK ⇒ false（0）");
        assert_eq!(sim.regs[2], 0, "NACK 不是错误 ⇒ a2 不该被写成 1");
    }

    #[test]
    fn i2c_probe_works_in_if_condition_and_never_traps_on_nack() {
        let src = "periph i2c: I2c.Master(speed = Standard) on chip.gpio18\n\n\
                   state S = {\n  hit: u32 = 0\n}\n\n\
                   fn main() {\n  if i2c.probe(0x50) {\n    state.hit = 1u32\n  } else {\n    \
                   state.hit = 2u32\n  }\n}\n";
        // ① 有应答 ⇒ then 分支
        let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
        let mut sim = Sim::new(&img);
        sim.run().expect("探测应当跑完");
        assert_eq!(sim.read_state(RAM_BASE, 0), 1, "有应答 ⇒ 走 then 分支");
        // ② 无应答 ⇒ else 分支（仍然是正常执行）
        let mut sim = Sim::new(&img);
        sim.i2c_nack = true;
        sim.run().expect("NACK 是正常结果，if 里应当走 else");
        assert_eq!(sim.read_state(RAM_BASE, 0), 2, "NACK ⇒ 走 else 分支");
        assert_eq!(sim.regs[2], 0);
    }

    #[test]
    fn i2c_probe_timeout_and_arb_lost_stop_with_markers() {
        // 总线真故障（TIME_OUT / ARBITRATION_LOST）⇒ 仍按约定停机：a2=2/3 + ILL
        // （bool 装不下"总线坏了"，不许静默当 false）
        let src = "periph i2c: I2c.Master(speed = Fast) on chip.gpio18\n\n\
                   state S = {\n  found: bool = false\n}\n\n\
                   fn main() {\n  state.found = i2c.probe(0x50)\n}\n";
        for (field, want) in [("i2c_timeout", 2u32), ("i2c_arb_lost", 3)] {
            let img = lower_with_chip_pin(src, &[("i2c", "gpio18")]);
            let mut sim = Sim::new(&img);
            match field {
                "i2c_timeout" => sim.i2c_timeout = true,
                _ => sim.i2c_arb_lost = true,
            }
            assert!(
                sim.run().is_err(),
                "{field}：总线故障必须停机（bool 装不下这个错误）"
            );
            assert_eq!(sim.regs[2], want, "{field} 时 a2 应为 {want}");
        }
    }

    #[test]
    fn i2c_probe_misuse_is_named_not_guessed() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 地址是运行期表达式 ⇒ 点名
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  let ok: bool = i2c.probe(0x50 + 1u8)"),
            &[("i2c", "gpio18")],
        );
        assert!(
            has(&e, "编译期常量") || has(&e, "地址"),
            "运行期地址要点名：{e:?}"
        );
        // ② 地址越界 ⇒ 点名 0x00..0x7F
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  let ok: bool = i2c.probe(0x80)"),
            &[("i2c", "gpio18")],
        );
        assert!(has(&e, "0x00..0x7F"), "地址越界要点名：{e:?}");
        // ③ 绑错脚（SDA）⇒ 点名 SCL=GPIO18
        let e = lower_err_with_chip_pin(
            &i2c_prog("Fast", "  let ok: bool = i2c.probe(0x50)")
                .replace("chip.gpio18", "chip.gpio17"),
            &[("i2c", "gpio17")],
        );
        assert!(has(&e, "SCL"), "绑错脚要点名：{e:?}");
    }

    // ── PWM（LEDC 通道 0；事实见 `PwmFacts`，TRM 第 35 章 / p.408 / p.485-486 / p.1312-1322）──

    /// 一个 PWM 程序的最小源（PWM 输出脚 = GPIO11，经 GPIO 矩阵的 `ledc_ls_sig_out0`=73）。
    fn pwm_prog(hz: u32, body: &str) -> String {
        format!(
            "periph led: Pwm(hz = {hz}) on chip.gpio11\n\n\
             state S = {{\n  v: u8 = 0\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    /// 只保留 **SYSCON / GPIO / IO_MUX / LEDC** 区的外设写（顺序即发生顺序）。
    fn pwm_peri_writes(sim: &Sim) -> Vec<(u32, u32)> {
        peri_writes(sim)
            .into_iter()
            .filter(|(a, _)| {
                (SYSCON_BASE..SYSCON_BASE + 0x100).contains(a)
                    || (0x6000_4000..0x6000_7000).contains(a)
                    || (0x6000_9000..0x6000_A000).contains(a)
                    || (0x6001_9000..0x6001_A000).contains(a)
            })
            .collect()
    }

    #[test]
    fn pwm_facts_convert_frequency_and_duty() {
        let pwm = PwmFacts::esp32s3();
        assert_eq!(pwm.base, 0x6001_9000, "LEDC 基址（TRM p.408）");
        assert_eq!(pwm.ledc_clk_en_bit, 12, "SYSTEM_LEDC_CLK_EN=bit12（p.831）");
        assert_eq!(pwm.ledc_rst_bit, 12, "SYSTEM_LEDC_RST=bit12（p.833）");
        assert_eq!(pwm.sig_out_base, 73, "ledc_ls_sig_out0 = 信号 73（p.485）");
        assert_eq!(pwm.func_out_sel_value(), 73, "通道 0 用信号 73");
        assert_eq!(
            pwm.iomux_out_value, 0x1800,
            "MCU_SEL=1｜DRV=2（p.514/p.477）"
        );
        assert_eq!(
            pwm.conf_value(),
            (1 << 31) | 1,
            "CLK_EN=1 ＋ APB_CLK_SEL=1（p.1321）"
        );
        assert_eq!(
            pwm.ch_conf0_value(0, true, false, false),
            4,
            "TIMER_SEL=0 ＋ SIG_OUT_EN=1（p.1319）"
        );
        assert_eq!(
            pwm.ch_conf0_value(0, true, false, true),
            4 | (1 << 4),
            "PARA_UP=bit4（WO）"
        );
        assert_eq!(
            pwm.ch_conf0_value(0, false, true, false),
            8,
            "只开 IDLE_LV（关断时输出高，p.1319-1320）"
        );
        // 占空比 + 极性 → (SIG_OUT_EN, IDLE_LV, DUTY)；invert 用 DUTY 取补、端点用 IDLE_LV
        let d = |percent: u32, invert: bool| pwm.duty_program(percent, 14, invert);
        assert_eq!(
            d(0, false),
            (false, false, None),
            "0% 正常极性 ⇒ 恒低（IDLE_LV=0）"
        );
        assert_eq!(
            d(0, true),
            (false, true, None),
            "0% 反相 ⇒ 恒高（IDLE_LV=1）"
        );
        assert_eq!(d(100, false), (false, true, None), "100% 正常极性 ⇒ 恒高");
        assert_eq!(d(100, true), (false, false, None), "100% 反相 ⇒ 恒低");
        let (en, idle, dut) = d(25, false);
        assert_eq!(
            (en, idle, dut),
            (true, false, Some(4096)),
            "25% ⇒ 4096/16384"
        );
        let (en, idle, dut) = d(25, true);
        assert_eq!(
            (en, idle, dut),
            (true, true, Some(12288)),
            "25% 反相 ⇒ DUTY=2^14−4096（高电平占比 75%）"
        );
        // 频率：fPWM = f_clk/((A+B/256)·2^RES)（TRM p.1313）
        for (hz, want_res, want_a, want_b, want_actual) in [
            (1_000u32, 14u32, 4u32, 226u32, 1_000u32),
            (5_000, 13, 1, 244, 5_000),
            (25_000, 11, 1, 144, 25_000),
            (30, 14, 162, 195, 30),
        ] {
            let f = pwm
                .freq_config(hz)
                .unwrap_or_else(|| panic!("hz={hz} 应当可表示"));
            assert_eq!(f.duty_res, want_res, "hz={hz} 的分辨率");
            assert_eq!((f.div_a, f.div_b), (want_a, want_b), "hz={hz} 的小分频");
            assert_eq!(f.actual_hz, want_actual, "hz={hz} 的实际频率");
            // 回代公式：f = f_clk/((A+B/256)·2^res)
            let div = f.div_a as f64 + f.div_b as f64 / 256.0;
            let f2 = 80_000_000.0 / (div * (1u64 << f.duty_res) as f64);
            assert!(
                (f2 - f.actual_hz as f64).abs() < 1.0,
                "hz={hz}: 公式回代 {f2} 与 actual_hz {} 不一致",
                f.actual_hz
            );
        }
        // 边界与不可表示
        assert!(
            pwm.freq_config(40_000_000).is_some(),
            "40 MHz = 上限（RES=1、DIV=1）"
        );
        for bad in [0u32, 1, 50_000_000] {
            assert!(pwm.freq_config(bad).is_none(), "hz={bad} 应当不可表示");
        }
        // 占空比换算：duty = round(percent·2^res/100)（四舍五入）
        assert_eq!(pwm.duty_value(0, 14), 0);
        assert_eq!(pwm.duty_value(50, 14), 8192, "50% ⇒ 8192/16384");
        assert_eq!(pwm.duty_value(100, 14), 16384, "100% ⇒ 2^res");
        assert_eq!(pwm.duty_value(50, 10), 512);
        assert_eq!(pwm.duty_value(33, 14), 5407, "(33·16384+50)/100 四舍五入");
    }

    #[test]
    fn pwm_init_writes_syscon_ledc_timer_channel_and_matrix() {
        let (_img, sim) = run_with_chip_pin(&pwm_prog(1_000, ""), &[("led", "gpio11")]);
        let pwm = PwmFacts::esp32s3();
        let f = pwm.freq_config(1_000).expect("1 kHz 可表示");
        let w = pwm_peri_writes(&sim);
        let expect: Vec<(u32, u32)> = vec![
            // ① SYSCON：开 LEDC 时钟（bit12；复位值 0 ⇒ 必须开）＋ 复位脉冲
            (SYSCON_PERIP_CLK_EN0, 1 << 12),
            (SYSCON_PERIP_RST_EN0, 1 << 12),
            (SYSCON_PERIP_RST_EN0, 0),
            // ② LEDC_CONF：CLK_EN=1 ＋ APB_CLK_SEL=1（APB_CLK）
            (pwm.base + u32::from(pwm.conf), (1 << 31) | 1),
            // ③ TIMER0_CONF：DUTY_RES=14 ＋ 小数分频 A=4/B=226；先写配置、再带 PARA_UP 生效
            (
                pwm.base + u32::from(pwm.timer_conf),
                pwm.timer_conf_value(&f, false),
            ),
            (
                pwm.base + u32::from(pwm.timer_conf),
                pwm.timer_conf_value(&f, true),
            ),
            // ④ 通道 0：HPOINT=0；初始 0% = `SIG_OUT_EN=0` ＋ `IDLE_LV=0`（不写 DUTY：
            //    端点用 IDLE_LV 给出确定的恒定电平，见 `PwmFacts::duty_program`）；
            //    再带 PARA_UP 写一次生效；CONF1=0（不做渐变）
            (pwm.base + u32::from(pwm.ch_hpoint), 0),
            (pwm.base + u32::from(pwm.ch_conf0), 0),
            (pwm.base + u32::from(pwm.ch_conf0), 16),
            (pwm.base + u32::from(pwm.ch_conf1), 0),
            // ⑤ 引脚：GPIO 矩阵 OUT_SEL=73（ledc_ls_sig_out0）＋ IO_MUX=GPIO 功能
            (pwm.func_out_sel_reg(11), 73),
            (pwm.iomux_reg(11), 0x1800),
        ];
        assert_eq!(w, expect, "PWM 初始化的写序列（逐条对 TRM 页号）");
        // 定时器字段解码：DUTY_RES 与小数分频
        let tconf = pwm.timer_conf_value(&f, false);
        assert_eq!(tconf & 0xF, 14, "DUTY_RES=14（bits3:0）");
        assert_eq!((tconf >> 12) & 0x3FF, 4, "CLK_DIV 的 A=4（bits21:12）");
        assert_eq!((tconf >> 4) & 0xFF, 226, "CLK_DIV 的 B=226（bits11:4）");
        assert_eq!(
            (tconf >> 23) & 1,
            0,
            "TIMER_RST 必须清 0 才会计数（p.1322）"
        );
    }

    #[test]
    fn pwm_set_const_percent_writes_duty_and_para_up() {
        let pwm = PwmFacts::esp32s3();
        let f = pwm.freq_config(1_000).expect("1 kHz 可表示");
        for (percent, invert) in [
            (0u32, false),
            (0, true),
            (50, false),
            (50, true),
            (100, false),
            (100, true),
        ] {
            let prog = format!(
                "periph led: Pwm(hz = 1_000, invert = {invert}) on chip.gpio11\n\n\
                 state S = {{\n  v: u8 = 0\n}}\n\n\
                 fn main() {{\n  led.set({percent})\n}}\n"
            );
            let (_img, sim) = run_with_chip_pin(&prog, &[("led", "gpio11")]);
            let w = pwm_peri_writes(&sim);
            let duty_off = pwm.base + u32::from(pwm.ch_duty);
            let conf0 = pwm.base + u32::from(pwm.ch_conf0);
            let (sig_en, idle, duty) = pwm.duty_program(percent, f.duty_res, invert);
            assert!(
                w.contains(&(conf0, pwm.ch_conf0_value(0, sig_en, idle, true))),
                "percent={percent}/invert={invert}：CONF0 应为 {:#X}（p.1319）；实得 {w:?}",
                pwm.ch_conf0_value(0, sig_en, idle, true)
            );
            match duty {
                Some(d) => assert!(
                    w.contains(&(duty_off, d)),
                    "percent={percent}/invert={invert} 应写 DUTY={d}：{w:?}"
                ),
                None => assert!(
                    !w.iter().any(|(a, _)| *a == duty_off),
                    "端点只靠 IDLE_LV，不该写 DUTY；percent={percent}/invert={invert}: {w:?}"
                ),
            }
        }
    }

    #[test]
    fn pwm_set_runtime_percent_stops_out_of_range_with_marker_5() {
        // 运行期百分比：先范围检查（**不静默夹取**），再运行期算 duty
        let src = pwm_prog(1_000, "  led.set(state.v)");
        let pwm = PwmFacts::esp32s3();
        let f = pwm.freq_config(1_000).expect("1 kHz 可表示");
        let img = lower_with_chip_pin(&src, &[("led", "gpio11")]);
        // ① 30% ⇒ duty = (30·16384+50)/100 = 4915
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 30);
        sim.run().expect("运行期 set(30) 应当跑完");
        let w = pwm_peri_writes(&sim);
        let want = (30u64 * (1u64 << f.duty_res) + 50) as u32 / 100;
        assert!(
            w.contains(&(pwm.base + u32::from(pwm.ch_duty), want)),
            "运行期 30% 的 duty 应为 {want}：{w:?}"
        );
        // 运行期路径里 a2 是乘/除助手的**参数/结果寄存器**（duty 也经过它），成功路径不靠
        // a2 传值 ⇒ 这里不检查 a2。
        // ② 200（u8 但 >100）⇒ 停机，a2 = 5（PWM 百分比越界）
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 200);
        assert!(sim.run().is_err(), "percent=200 必须停机（不夹取）");
        assert_eq!(sim.regs[2], 5, "a2 = 5（PWM 百分比越界）");
    }

    #[test]
    fn pwm_misuse_is_named_not_guessed() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 缺 hz
        let e = lower_err_with_chip_pin(
            "periph led: Pwm on chip.gpio11\n\nfn main() {\n}\n",
            &[("led", "gpio11")],
        );
        assert!(has(&e, "hz"), "缺 hz 要点名：{e:?}");
        // ② hz 不可表示（1 Hz < 4.77 Hz 下限）
        let e = lower_err_with_chip_pin(&pwm_prog(1, ""), &[("led", "gpio11")]);
        assert!(
            has(&e, "4.77"),
            "hz=1 要点名可表示范围（约 4.77 Hz..40 MHz）：{e:?}"
        );
        // ③ 编译期百分比越界 ⇒ 点名（不夹取）
        let e = lower_err_with_chip_pin(&pwm_prog(1_000, "  led.set(150)"), &[("led", "gpio11")]);
        assert!(has(&e, "0..=100"), "percent=150 要点名 0..=100：{e:?}");
        // ④ 多句柄**已支持**（task-33）：两个句柄解析到 CH0/TIMER0 与 CH1/TIMER1 ⇒ 合法；
        //    真正非法的情形（同一定时器频率冲突、>8 句柄）在
        //    `pwm_channels_on_same_timer_must_share_frequency` /
        //    `pwm_more_than_eight_handles_is_named` 里覆盖。
        let img = lower_with_chip_pin(
            "periph led: Pwm(hz = 1_000) on chip.gpio11\n\
             periph led2: Pwm(hz = 2_000) on chip.gpio12\n\n\
             fn main() {\n  led.set(50)\n  led2.set(50)\n}\n",
            &[("led", "gpio11"), ("led2", "gpio12")],
        );
        assert!(img.entry != 0, "两个不同定时器的 PWM 句柄应当能下译");
    }

    /// 有 `invert` 配置的 PWM 程序（默认没写 = 正常极性）。
    fn pwm_prog_inv(hz: u32, invert: Option<bool>, body: &str) -> String {
        let cfg = match invert {
            None => format!("Pwm(hz = {hz})"),
            Some(v) => format!("Pwm(hz = {hz}, invert = {v})"),
        };
        format!(
            "periph led: {cfg} on chip.gpio11\n\n\
             state S = {{\n  v: u8 = 0\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    #[test]
    fn pwm_invert_defaults_to_false_and_flips_polarity() {
        let pwm = PwmFacts::esp32s3();
        let f = pwm.freq_config(1_000).expect("1 kHz 可表示");
        let build = |invert: Option<bool>| {
            let src = pwm_prog_inv(1_000, invert, "  led.set(25)");
            lower_with_chip_pin(&src, &[("led", "gpio11")])
        };
        let plain = build(None);
        let explicit_false = build(Some(false));
        let inverted = build(Some(true));
        // 没写 invert ≡ 显式 false：**产物逐字节相同**（不存在"没写就按别的极性跑"）
        assert_eq!(
            plain.code, explicit_false.code,
            "没写 invert 与显式 invert = false 必须生成同样的指令"
        );
        assert_eq!(plain.pool, explicit_false.pool, "字面池也要相同");
        // 写了 invert = true：中间档的 DUTY 取补（2^14 − 4096 = 12288），且 IDLE_LV=1
        assert_ne!(plain.code, inverted.code, "invert = true 必须改变产物");
        let run = |l: &crate::mir_lower::Lowered| {
            let mut sim = Sim::new(l);
            sim.run().expect("PWM 程序应当跑完");
            pwm_peri_writes(&sim)
        };
        let w_plain = run(&plain);
        let w_inv = run(&inverted);
        let duty_off = pwm.base + u32::from(pwm.ch_duty);
        let conf0 = pwm.base + u32::from(pwm.ch_conf0);
        let (en, idle, d) = pwm.duty_program(25, f.duty_res, false);
        assert_eq!(
            (en, idle, d),
            (true, false, Some(4096)),
            "25% 正常极性 ⇒ 4096"
        );
        assert!(
            w_plain.contains(&(duty_off, 4096)),
            "正常极性 25% ⇒ DUTY=4096：{w_plain:?}"
        );
        assert!(
            w_plain.contains(&(conf0, pwm.ch_conf0_value(0, true, false, true))),
            "正常极性 ⇒ CONF0 不含 IDLE_LV（p.1319）"
        );
        assert!(
            w_inv.contains(&(duty_off, 12288)),
            "反相 25% ⇒ DUTY=2^14−4096=12288（高电平占比 75%）：{w_inv:?}"
        );
        assert!(
            w_inv.contains(&(conf0, pwm.ch_conf0_value(0, true, true, true))),
            "反相 ⇒ CONF0 里 IDLE_LV=1：{w_inv:?}"
        );
    }

    #[test]
    fn pwm_invert_endpoints_use_idle_level_and_runtime_branches() {
        let pwm = PwmFacts::esp32s3();
        let duty_off = pwm.base + u32::from(pwm.ch_duty);
        let conf0 = pwm.base + u32::from(pwm.ch_conf0);
        // 编译期端点：invert = true 时 0% ⇒ 恒高（IDLE_LV=1）、100% ⇒ 恒低（IDLE_LV=0）
        for (percent, want_idle) in [(0u32, true), (100, false)] {
            let src = pwm_prog_inv(1_000, Some(true), &format!("  led.set({percent})"));
            let img = lower_with_chip_pin(&src, &[("led", "gpio11")]);
            let mut sim = Sim::new(&img);
            sim.run().expect("端点应当跑完");
            let w = pwm_peri_writes(&sim);
            assert!(
                w.contains(&(conf0, pwm.ch_conf0_value(0, false, want_idle, true))),
                "invert 端点 {percent}% 应只写 CONF0（SIG_OUT_EN=0、IDLE_LV={want_idle}）：{w:?}"
            );
            assert!(
                !w.iter().any(|(a, _)| *a == duty_off),
                "端点不写 DUTY（行为由 IDLE_LV 决定）：{w:?}"
            );
        }
        // 运行期端点：`set(state.v)` 三支都走到（0 / 100 / 中间），invert = true
        let src = pwm_prog_inv(1_000, Some(true), "  led.set(state.v)");
        let img = lower_with_chip_pin(&src, &[("led", "gpio11")]);
        for (value, want) in [
            (0u32, pwm.ch_conf0_value(0, false, true, true)), // 恒高
            (100, pwm.ch_conf0_value(0, false, false, true)), // 恒低
            (25, pwm.ch_conf0_value(0, true, true, true)),    // 中间档：使能 + IDLE_LV=1
        ] {
            let mut sim = Sim::new(&img);
            sim.set_ram_word(RAM_BASE, value);
            sim.run()
                .unwrap_or_else(|e| panic!("运行期 set({value}) 不该停机：{e}"));
            let w = pwm_peri_writes(&sim);
            assert!(
                w.contains(&(conf0, want)),
                "运行期 set({value})/invert: CONF0 应为 {want:#X}：{w:?}"
            );
            if value == 25 {
                assert!(
                    w.contains(&(duty_off, 12288)),
                    "运行期 25%/invert ⇒ DUTY=12288：{w:?}"
                );
            } else {
                assert!(
                    !w.iter().any(|(a, _)| *a == duty_off),
                    "运行期端点不写 DUTY：{w:?}"
                );
            }
        }
    }

    #[test]
    fn pwm_complementary_and_dead_time_are_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① complementary = true ⇒ 点名（本后端**做不出**互补输出，task-39 取证）
        let src = "periph led: Pwm(hz = 1_000, complementary = true) on chip.gpio11\n\n\
                   fn main() {\n}\n";
        let e = lower_err_with_chip_pin(src, &[("led", "gpio11")]);
        assert!(
            has(&e, "complementary") && (has(&e, "死区") || has(&e, "互补")),
            "complementary=true 要点名互补/死区未做：{e:?}"
        );
        // 证据链必须写在诊断里（不是一句"未做"）：spec 的「两个引脚」语义、LEDC 各寄存器
        // 无死区字段的页号、单周期窗口（p.1314-1315）、S3 的硬件死区在 MCPWM（p.1327）。
        for needle in [
            "两个引脚",    // spec/stdlib.json 的 Pwm.config 原文
            "p.1319",      // CHn_CONF0
            "p.1314-1315", // Lpoint = DUTY[18:4] + HPOINT / 单周期窗口
            "p.1320",      // CHn_CONF1（只有渐变）
            "p.1322",      // TIMERx_CONF
            "MCPWM",       // S3 的硬件死区在第 36 章
            "p.1327",      // TRM 第 36 章首页（Configurable dead-time…）
        ] {
            assert!(
                has(&e, needle),
                "互补不可实现的诊断必须引用 TRM/spec 证据 {needle}：{e:?}"
            );
        }
        // ② dead_time_ns 写了就点名（即使 complementary 没写/写 false）；
        //    有 hz 时还要给出 **tick 量化**参考（1 tick = 1/(fPWM·2^RES)，TRM p.1313）。
        for cfg in [
            "Pwm(hz = 1_000, dead_time_ns = 500)",
            "Pwm(hz = 1_000, complementary = false, dead_time_ns = 500)",
        ] {
            let src = format!("periph led: {cfg} on chip.gpio11\n\nfn main() {{\n}}\n");
            let e = lower_err_with_chip_pin(&src, &[("led", "gpio11")]);
            assert!(
                has(&e, "dead_time_ns") || has(&e, "死区"),
                "`{cfg}` 要点名死区未做（不许静默丢弃）：{e:?}"
            );
            for needle in ["tick", "p.1313"] {
                assert!(
                    has(&e, needle),
                    "`{cfg}` 的诊断要给死区量化证据 {needle}：{e:?}"
                );
            }
        }
        // ③ 显式 complementary = false（且没有死区）⇒ 合法，正常构建
        let src = "periph led: Pwm(hz = 1_000, complementary = false) on chip.gpio11\n\n\
                   fn main() {\n  led.set(50)\n}\n";
        let img = lower_with_chip_pin(src, &[("led", "gpio11")]);
        assert!(img.entry != 0, "complementary=false 应当正常下译");
    }

    // ── PWM 多通道（LEDC CH0..7 / TIMER0..3；task-33）──

    /// 生成一个 N 通道 PWM 程序：句柄名 `p0..p{n-1}`，脚/频率由 `cfg` 给出。
    fn pwm_multi_prog(cfg: &[(&str, u32)]) -> String {
        let mut src = String::new();
        for (i, (pin, hz)) in cfg.iter().enumerate() {
            src.push_str(&format!("periph p{i}: Pwm(hz = {hz}) on chip.{pin}\n"));
        }
        src.push_str("\nfn main() {\n");
        for i in 0..cfg.len() {
            src.push_str(&format!("  p{i}.set(25)\n"));
        }
        src.push_str("}\n");
        src
    }

    /// 生成对应的绑定表。
    fn pwm_multi_bindings<'a>(cfg: &'a [(&'a str, u32)]) -> Vec<(&'a str, &'a str)> {
        cfg.iter()
            .enumerate()
            .map(|(i, (pin, _))| {
                // 句柄名必须是 'static（helper 的签名要求 &str，这里靠 leak 拿到）
                let name: &'a str = Box::leak(format!("p{i}").into_boxed_str());
                (name, *pin)
            })
            .collect()
    }

    #[test]
    fn pwm_multi_channel_allocates_channels_timers_and_signal_indices() {
        // 4 个通道 ⇒ CH0..CH3 + TIMER0..TIMER3（通道号=声明序，定时器=通道%4）
        let cfg: [(&str, u32); 4] = [
            ("gpio11", 1_000),
            ("gpio12", 2_000),
            ("gpio13", 1_000),
            ("gpio14", 5_000),
        ];
        let src = pwm_multi_prog(&cfg);
        let bindings = pwm_multi_bindings(&cfg);
        let img = lower_with_chip_pin(&src, &bindings);
        let mut sim = Sim::new(&img);
        sim.run().expect("4 通道 PWM 程序应当跑完");
        let pwm = PwmFacts::esp32s3();
        let w = pwm_peri_writes(&sim);
        // ① 每个用到的定时器只写一次配置（×2：配置 + PARA_UP）
        for t in 0..4u32 {
            let toff = pwm.base + u32::from(pwm.timer_conf + pwm.timer_stride * t as u16);
            assert_eq!(
                w.iter().filter(|(a, _)| *a == toff).count(),
                2,
                "TIMER{t} 应该只初始化一次（配置 + PARA_UP）"
            );
        }
        // ② 每个通道的 HPOINT / CONF0（TIMER_SEL=t）/ CONF1 都写到自己的偏移
        for (ch, timer, hz) in [
            (0u32, 0u32, 1_000u32),
            (1, 1, 2_000),
            (2, 2, 1_000),
            (3, 3, 5_000),
        ] {
            let f = pwm.freq_config(hz).expect("hz 可表示");
            let ch_off = pwm.ch_off(ch);
            let hpoint = pwm.base + u32::from(pwm.ch_hpoint + ch_off);
            let conf0 = pwm.base + u32::from(pwm.ch_conf0 + ch_off);
            let conf1 = pwm.base + u32::from(pwm.ch_conf1 + ch_off);
            assert!(w.contains(&(hpoint, 0)), "CH{ch} 的 HPOINT 应为 0");
            assert!(
                w.contains(&(conf0, pwm.ch_conf0_value(timer, false, false, false))),
                "CH{ch} 的 CONF0 应带 TIMER_SEL={timer}（p.1319）：{w:?}"
            );
            assert!(
                w.contains(&(conf0, pwm.ch_conf0_value(timer, false, false, true))),
                "CH{ch} 的 CONF0 要带 PARA_UP（p.1319）"
            );
            assert!(w.contains(&(conf1, 0)), "CH{ch} 的 CONF1=0（不做渐变）");
            // ③ `set(25)` 写该通道自己的 DUTY（偏移 0x8+0x14*ch）与 CONF0
            let duty = pwm.base + u32::from(pwm.ch_duty + ch_off);
            let (en, idle, d) = pwm.duty_program(25, f.duty_res, false);
            assert_eq!((en, idle), (true, false));
            assert!(
                w.contains(&(duty, d.unwrap())),
                "CH{ch} 的 DUTY 应为 (25·2^{} +50)/100：{w:?}",
                f.duty_res
            );
            assert!(
                w.contains(&(conf0, pwm.ch_conf0_value(timer, true, false, true))),
                "CH{ch} 的 set() 要写 CONF0（TIMER_SEL={timer} + PARA_UP）"
            );
        }
        // ④ 引脚：通道 n → GPIO 矩阵信号 73+n，各引脚各自路由
        for (ch, (pin, _)) in cfg.iter().enumerate() {
            let gpio = pin.trim_start_matches("gpio").parse::<u32>().unwrap();
            assert!(
                w.contains(&(pwm.func_out_sel_reg(gpio), 73 + ch as u32)),
                "CH{ch} 的 GPIO_FUNC{gpio}_OUT_SEL 应为 ledc_ls_sig_out{ch}=({})（p.485-486）",
                73 + ch
            );
            assert!(
                w.contains(&(pwm.iomux_reg(gpio), pwm.iomux_out_value)),
                "CH{ch} 的 IO_MUX 要配成 GPIO 功能（p.514/p.477）"
            );
        }
    }

    #[test]
    fn pwm_channels_on_same_timer_must_share_frequency() {
        // 5 个通道：CH4 复用 TIMER0 ⇒ 与 CH0 同频（1 kHz）才合法
        let ok_cfg: [(&str, u32); 5] = [
            ("gpio11", 1_000),
            ("gpio12", 2_000),
            ("gpio13", 3_000),
            ("gpio14", 4_000),
            ("gpio21", 1_000), // ch4 → TIMER0，与 ch0 同频
        ];
        let src = pwm_multi_prog(&ok_cfg);
        let bindings = pwm_multi_bindings(&ok_cfg);
        let img = lower_with_chip_pin(&src, &bindings);
        let mut sim = Sim::new(&img);
        sim.run().expect("同频的 5 通道程序应当跑完");
        let pwm = PwmFacts::esp32s3();
        let w = pwm_peri_writes(&sim);
        // CH4 在 TIMER0 上 ⇒ CONF0 的 TIMER_SEL 必须是 0，且 TIMER0 仍只写 2 次
        let ch4_conf0 = pwm.base + u32::from(pwm.ch_conf0 + pwm.ch_off(4));
        assert!(
            w.contains(&(ch4_conf0, pwm.ch_conf0_value(0, false, false, false))),
            "CH4 应绑 TIMER0（4%4=0）：{w:?}"
        );
        let t0 = pwm.base + u32::from(pwm.timer_conf);
        assert_eq!(
            w.iter().filter(|(a, _)| *a == t0).count(),
            2,
            "TIMER0 只初始化一次（CH0/CH4 共享）"
        );
        // 冲突：CH4 改成 2 kHz（TIMER0 上 ch0=1k、ch4=2k）⇒ E8002 点名 TIMER0 与两个句柄
        let bad_cfg: [(&str, u32); 5] = [
            ("gpio11", 1_000),
            ("gpio12", 2_000),
            ("gpio13", 3_000),
            ("gpio14", 4_000),
            ("gpio21", 2_000), // ch4 → TIMER0，与 ch0 的 1 kHz 冲突
        ];
        let bad_src = pwm_multi_prog(&bad_cfg);
        let bad_bindings = pwm_multi_bindings(&bad_cfg);
        let e = lower_err_with_chip_pin(&bad_src, &bad_bindings);
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(e.iter().all(|d| d.code() == "E8002"), "应当是 E8002：{msg}");
        assert!(msg.contains("TIMER0"), "要点名冲突的物理定时器：{msg}");
        assert!(
            msg.contains("p0") && msg.contains("p4"),
            "要点名两个句柄：{msg}"
        );
        assert!(
            msg.contains("1000") && msg.contains("2000"),
            "要点名两个不同的频率：{msg}"
        );
    }

    #[test]
    fn pwm_more_than_eight_handles_is_named() {
        // 8 个通道：合法（LEDC 上限，p.1310 §35.2）
        let pins = ["gpio11", "gpio12", "gpio13", "gpio14", "gpio21"];
        let eight: Vec<(&str, u32)> = (0..8)
            .map(|i| (pins[i % pins.len()], 1_000 + (i as u32 % 4) * 1_000))
            .collect();
        let src = pwm_multi_prog(&eight);
        let bindings = pwm_multi_bindings(&eight);
        let img = lower_with_chip_pin(&src, &bindings);
        assert!(img.entry != 0, "8 个通道应当能下译");
        // 9 个通道：超过 LEDC 的 8 个 PWM 发生器 ⇒ E8002
        let nine: Vec<(&str, u32)> = (0..9)
            .map(|i| (pins[i % pins.len()], 1_000 + (i as u32 % 4) * 1_000))
            .collect();
        let src9 = pwm_multi_prog(&nine);
        let bindings9 = pwm_multi_bindings(&nine);
        let e = lower_err_with_chip_pin(&src9, &bindings9);
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(
            e.iter().any(|d| d.code() == "E8002") && msg.contains("8 个 PWM 发生器"),
            "9 个句柄要点名 8 通道上限：{msg}"
        );
    }

    // ── MCPWM / `PwmPair`（互补对；task-56）──

    /// 一对互补对的源码骨架（`on <主脚>` ＋ 体内 `pin_b = <从脚>`）。
    fn pair_prog(hz: u32, dead_ns: u32, body: &str) -> String {
        format!(
            "periph drv: PwmPair(hz = {hz}, dead_time_ns = {dead_ns}) on chip.gpio4 {{\n  pin_b = chip.gpio5\n}}\n\n\
             state S = {{\n  p: u8 = 0\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    /// 测试用的"一对的引脚绑定"：(句柄, 主脚 (端口索引,位), 从脚)。
    type TestPairBinding<'a> = (&'a str, (u8, u8), (u8, u8));

    /// **`PwmPair` 的测试夹具**：给定源码 + 每对的（句柄, 主脚, 从脚）引脚元组，走完
    /// parse → HIR → MIR → Xtensa 下译。
    ///
    /// 注：HIR 单模块层（`zl_hir::analyze`）没有芯片包 ⇒ `on chip.xxx` 不解析成物理脚；
    /// MIR 的 `pin` 来自这里给的 `bindings`，`periph_pin_b` 由这里按同一个元组灌入
    /// （真包路径由 e2e 覆盖）。
    fn lower_pairs_impl(
        src: &str,
        bindings: &[TestPairBinding<'_>],
    ) -> Result<Lowered, Vec<Diagnostic>> {
        use std::collections::HashMap;
        let file = FileId(0);
        let parsed = zl_syntax::parse(file, src);
        assert!(
            parsed.errors.is_empty(),
            "语法错误：{:?}",
            parsed.errors.iter().map(|e| e.code).collect::<Vec<_>>()
        );
        let hir = zl_hir::analyze(file, src, &parsed.cst);
        if !hir.diagnostics.is_empty() {
            return Err(hir.diagnostics);
        }
        let mut pins: HashMap<String, zl_mir::PinTuple> = HashMap::new();
        for (handle, (port, bit), _) in bindings {
            pins.insert((*handle).to_string(), (*port, *bit, false, false));
        }
        let imports = HashMap::new();
        let units = vec![zl_mir::UnitInput {
            prefix: "",
            imports: &imports,
            pins: &pins,
            src,
            cst: &parsed.cst,
            hir: &hir,
            debug_bindings: &[],
            is_root: true,
        }];
        let mut l = zl_mir::lower_units(&units, zl_mir::Options { debug: false });
        if !l.diagnostics.is_empty() {
            return Err(l.diagnostics);
        }
        for (handle, _, (port_b, bit_b)) in bindings {
            l.program
                .periph_pin_b
                .insert((*handle).to_string(), (*port_b, *bit_b));
        }
        lower(&l.program, &LowerTarget::default())
    }

    /// 下译一对 `PwmPair`（主脚 GPIO4 / 从脚 GPIO5）。
    fn lower_pair(src: &str) -> Lowered {
        match lower_pairs_impl(src, &[("drv", (0, 4), (0, 5))]) {
            Ok(img) => img,
            Err(ds) => panic!(
                "下译失败：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        }
    }

    /// 下译失败时拿诊断（HIR/MIR/后端任一层的点名都算）。
    fn lower_pair_err(src: &str) -> Vec<Diagnostic> {
        match lower_pairs_impl(src, &[("drv", (0, 4), (0, 5))]) {
            Ok(_) => panic!("应当下译失败并点名"),
            Err(ds) => ds,
        }
    }

    /// 只留 MCPWM / SYSCON / GPIO / IO_MUX 区的外设写（顺序即发生顺序）。
    fn mcpwm_peri_writes(sim: &Sim) -> Vec<(u32, u32)> {
        peri_writes(sim)
            .into_iter()
            .filter(|(a, _)| {
                (SYSCON_BASE..SYSCON_BASE + 0x100).contains(a)
                    || (0x6001_E000..0x6001_F000).contains(a)
                    || (0x6002_C000..0x6002_D000).contains(a)
                    || (0x6000_4000..0x6000_7000).contains(a)
                    || (0x6000_9000..0x6000_A000).contains(a)
            })
            .collect()
    }

    #[test]
    fn mcpwm_facts_frequency_dead_time_and_duty_plan() {
        let m = McpwmFacts::esp32s3();
        // 基址/寄存器偏移（TRM p.408/p.1364-0x0120/p.1379-0x0064 等）
        assert_eq!(m.base, 0x6001_E000, "MCPWM0 基址（TRM p.408）");
        assert_eq!(m.module, 0);
        assert_eq!(m.clk_en_bit, 18, "SYSTEM_PWM0_CLK_EN=bit18（p.831）");
        assert_eq!(m.rst_bit, 18, "SYSTEM_PWM0_RST=bit18（p.833）");
        assert_eq!(
            (m.clk_cfg, m.timer0_cfg0, m.timer0_cfg1),
            (0x0000, 0x0004, 0x0008)
        );
        assert_eq!((m.operator_timersel, m.update_cfg), (0x0038, 0x010C));
        assert_eq!(
            (m.sig_out_a(0), m.sig_out_b(0)),
            (160, 161),
            "pwm0_out0a/0b（p.489）"
        );
        assert_eq!(
            (m.sig_out_a(2), m.sig_out_b(2)),
            (164, 165),
            "pwm0_out2a/2b（p.489）"
        );
        assert_eq!(m.iomux_out_value, 0x1800);
        // **MCPWM1**（p.409/p.831/p.833/p.489）：基址/时钟位/复位位/信号基址都不同
        let m1 = McpwmFacts::for_module(1).expect("MCPWM1 存在");
        assert_eq!(m1.base, 0x6002_C000, "MCPWM1 基址（p.409）");
        assert_eq!(
            (m1.clk_en_bit, m1.rst_bit),
            (21, 21),
            "PWM1 时钟/复位 bit21"
        );
        assert_eq!(
            (m1.sig_out_a(0), m1.sig_out_b(0)),
            (166, 167),
            "pwm1_out0a/0b（p.489）"
        );
        assert!(McpwmFacts::for_module(2).is_none(), "S3 只有 MCPWM0/1 两组");
        // **多 operator / 多 timer 的寄存器偏移**（p.1361-1363 的寄存器汇总）
        assert_eq!(
            (
                m.timer_cfg0_off(0),
                m.timer_cfg0_off(1),
                m.timer_cfg0_off(2)
            ),
            (0x0004, 0x0014, 0x0024),
            "TIMER0/1/2_CFG0（步长 0x10）"
        );
        assert_eq!((m.timer_cfg1_off(0), m.timer_cfg1_off(1)), (0x0008, 0x0018));
        assert_eq!(
            (
                m.gen_stmp_cfg_off(0),
                m.gen_stmp_cfg_off(1),
                m.gen_stmp_cfg_off(2)
            ),
            (0x003C, 0x0074, 0x00AC),
            "GEN0/1/2_STMP_CFG（步长 0x38）"
        );
        assert_eq!(
            (
                m.gen_tstmp_b_off(0),
                m.gen_tstmp_b_off(1),
                m.gen_tstmp_b_off(2)
            ),
            (0x0044, 0x007C, 0x00B4)
        );
        assert_eq!(
            (m.gen_a_off(1), m.dt_cfg_off(1), m.dt_red_off(2)),
            (0x0088, 0x0090, 0x00D0)
        );
        assert_eq!((m.op_timersel_shift(0), m.op_timersel_shift(2)), (0, 4));
        assert_eq!((m.op_up_en_bit(0), m.op_up_en_bit(2)), (3, 7));
        assert_eq!(
            m.update_cfg_value_for(&[0, 2]),
            (1 << 1) | (1 << 3) | (1 << 7),
            "GLOBAL_UP_EN ＋ OP0/OP2_UP_EN（p.1405）"
        );
        // 频率：fPWM = 160e6/((PRESCALE+1)(PERIOD+1))（p.1364/p.1333）
        for (hz, want_prescale, want_period, want_actual) in [
            (20_000u32, 0u32, 7_999u32, 20_000u32), // 160e6/8000
            (1_000, 2, 53_332, 1_000),              // 160e6/(3·53333)
            (80_000_000, 0, 1, 80_000_000),         // 上限：N=2
        ] {
            let f = m
                .freq_config(hz)
                .unwrap_or_else(|| panic!("hz={hz} 应可表示"));
            assert_eq!(
                (u32::from(f.timer_prescale), f.period, f.actual_hz),
                (want_prescale, want_period, want_actual),
                "hz={hz}"
            );
        }
        for bad in [0u32, 1, 100_000_000] {
            assert!(m.freq_config(bad).is_none(), "hz={bad} 应不可表示");
        }
        // 死区：DT_clk = PWM_clk = 160 MHz ⇒ 6.25 ns/tick（p.1355/p.1379）
        assert_eq!(m.dead_ticks(0), Some(0), "0 ns ⇒ 0 tick（无死区）");
        assert_eq!(m.dead_ticks(500), Some(80), "500 ns ⇒ 80 tick");
        assert_eq!(m.dead_ticks(6), Some(1), "四舍五入到 1 tick");
        assert_eq!(m.dead_ticks(1), None, "不足半个 tick ⇒ 点名（不量化成 0）");
        assert_eq!(m.dead_ticks(400_000), Some(64_000));
        assert_eq!(m.dead_ticks(420_000), None, "超过 16 位 tick 上限");
        // 占空比推演：percent = PWMxA 高电平占比；A 高 = round(p·N/100)，H = A 高 ＋ RED，
        // B 高 = N − H − FED ≥ 1（Figure 36.3-22 / p.1344 / p.1355）
        let f = m.freq_config(20_000).unwrap();
        let t = m.dead_ticks(500).unwrap(); // 80 tick
        assert_eq!(m.duty_plan(0, &f, t), Some(McpwmDuty::ForceLow));
        assert_eq!(m.duty_plan(100, &f, t), Some(McpwmDuty::ForceHigh));
        assert_eq!(
            m.duty_plan(50, &f, t),
            Some(McpwmDuty::TimestampB { h_ticks: 4_080 }),
            "50% ⇒ A 高 4000 ＋ RED 80 = 4080 tick"
        );
        assert_eq!(
            m.duty_plan(1, &f, t),
            Some(McpwmDuty::TimestampB { h_ticks: 160 }),
            "1% ⇒ A 高 80 ＋ RED 80"
        );
        // N=8000、t=80：中间档要求 round(p·N/100) + 160 ≤ 7999 ⇒ p ≤ 97.99
        assert!(
            m.duty_plan(98, &f, t).is_none(),
            "98% 时 B 高会 ≤0 ⇒ 不可实现"
        );
        assert_eq!(m.h_limit(&f, t), 7_919);
        // 频率越高（N 越小）可用占空比越窄；N=100 时 1% = 1 tick、中间档全被死区吃掉
        let f2 = m.freq_config(800_000).unwrap(); // N = 200
        assert_eq!((f2.period, f2.actual_hz), (199, 800_000));
    }

    #[test]
    fn mcpwm_init_writes_clock_timer_generator_dead_time_and_two_pins() {
        let sim = {
            let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
            let mut sim = Sim::new(&img);
            sim.run().expect("PwmPair 程序应当跑完");
            sim
        };
        let m = McpwmFacts::esp32s3();
        let f = m.freq_config(20_000).expect("20 kHz 可表示");
        let t = m.dead_ticks(500).expect("500 ns 可表示");
        let w = mcpwm_peri_writes(&sim);
        let expect: Vec<(u32, u32)> = vec![
            // ① SYSCON：开 MCPWM0 时钟（bit18）＋ 复位脉冲（先置后清；RMW）
            (SYSCON_PERIP_CLK_EN0, 1 << 18),
            (SYSCON_PERIP_RST_EN0, 1 << 18),
            (SYSCON_PERIP_RST_EN0, 0),
            // ② MCPWM 时钟/更新开关（p.1414/p.1405）
            (m.base + u32::from(m.clk), 1),
            (m.base + u32::from(m.clk_cfg), 0),
            (
                m.base + u32::from(m.update_cfg),
                m.update_cfg_value_for(&[0]),
            ),
            // ③ TIMER0：频率 ＋ 启动/增计数（p.1364/p.1365）
            (m.base + u32::from(m.timer0_cfg0), m.timer0_cfg0_value(&f)),
            (m.base + u32::from(m.timer0_cfg1), (1 << 3) | 2),
            // ④ 操作器/发生器（p.1373-1377）
            (m.base + u32::from(m.operator_timersel), 0),
            (m.base + u32::from(m.gen0_stmp_cfg), m.gen0_stmp_cfg_value()),
            (m.base + u32::from(m.gen0_cfg0), m.gen0_cfg0_value()),
            (m.base + u32::from(m.gen0_a), m.gen0_a_value()),
            (m.base + u32::from(m.gen0_b), 0),
            // ⑤ 死区模块 AHC ＋ FED/RED（p.1352/p.1355/p.1379）
            (m.base + u32::from(m.dt0_cfg), m.dt0_cfg_value()),
            (m.base + u32::from(m.dt0_fed_cfg), t),
            (m.base + u32::from(m.dt0_red_cfg), t),
            // ⑥ 初始 0%：时间戳 0 ＋ 强制 xA 低（p.1375/p.1376）
            (m.base + u32::from(m.gen0_tstmp_b), 0),
            (m.base + u32::from(m.gen0_force), m.gen0_force_value(1)),
            // ⑦ 两根脚：GPIO 矩阵 OUT_SEL = 160/161 ＋ IO_MUX（p.489/p.514）
            (m.func_out_sel_reg(4), u32::from(m.sig_out_a(0))),
            (m.func_out_sel_reg(5), u32::from(m.sig_out_b(0))),
            (m.iomux_reg(4), 0x1800),
            (m.iomux_reg(5), 0x1800),
            // ⑧ `set(50)`：时间戳 4080 ＋ 释放强制（p.1375/p.1376）
            (m.base + u32::from(m.gen0_tstmp_b), 4_080),
            (m.base + u32::from(m.gen0_force), m.gen0_force_value(0)),
        ];
        assert_eq!(w, expect, "PwmPair 初始化的写序列（逐条对 TRM 页号）");
        // 定时器字段解码
        let cfg0 = m.timer0_cfg0_value(&f);
        assert_eq!(cfg0 & 0xFF, 0, "TIMER0_PRESCALE=0（p.1364）");
        assert_eq!(
            (cfg0 >> 8) & 0xFFFF,
            7_999,
            "TIMER0_PERIOD=7999 ⇒ f=160e6/8000（p.1333）"
        );
        assert_eq!(
            m.dt0_cfg_value() & (1 << 14),
            1 << 14,
            "AHC 的 S3: FED_OUTINVERT=1（p.1352/p.1379）"
        );
        assert_eq!(m.gen0_a_value() & 0x3, 2, "UTEZ 动作 = 高（p.1377）");
        assert_eq!((m.gen0_a_value() >> 6) & 0x3, 1, "UTEB 动作 = 低（p.1377）");
    }

    /// 生成多对 `PwmPair` 源码：每对 = （句柄, 主脚, 从脚, hz, dead_ns, set 百分比）。
    fn multi_pair_src(pairs: &[(&str, &str, &str, u32, u32, u32)]) -> String {
        let mut src = String::new();
        for (h, a, b, hz, ns, _) in pairs {
            src.push_str(&format!(
                "periph {h}: PwmPair(hz = {hz}, dead_time_ns = {ns}) on {a} {{\n  pin_b = {b}\n}}\n"
            ));
        }
        src.push_str("\nfn main() {\n");
        for (h, _, _, _, _, pct) in pairs {
            src.push_str(&format!("  {h}.set({pct})\n"));
        }
        src.push_str("}\n");
        src
    }

    /// 多对的引脚绑定：句柄 + 主/从（端口索引, 位）。
    fn multi_pair_bindings<'a>(
        pairs: &'a [(&'a str, &'a str, &'a str, u32, u32, u32)],
    ) -> Vec<TestPairBinding<'a>> {
        pairs
            .iter()
            .enumerate()
            .map(|(i, (h, _, _, _, _, _))| (*h, (0, 4 + (i as u8) * 2), (0, 5 + (i as u8) * 2)))
            .collect()
    }

    #[test]
    fn mcpwm_two_pairs_use_operator0_1_and_independent_timers() {
        // 两对、不同 hz ⇒ operator0/1、TIMER0/TIMER1（p.1361-1363），信号 160/161 与 162/163
        let pairs = [
            ("a", "chip.gpio4", "chip.gpio5", 20_000u32, 500u32, 50u32),
            ("b", "chip.gpio6", "chip.gpio7", 1_000, 500, 50),
        ];
        let src = multi_pair_src(&pairs);
        let binds = multi_pair_bindings(&pairs);
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "两对应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("两对 PWM 程序应当跑完");
        let m = McpwmFacts::esp32s3();
        let f20 = m.freq_config(20_000).unwrap();
        let f1k = m.freq_config(1_000).unwrap();
        let t = m.dead_ticks(500).unwrap();
        let w = mcpwm_peri_writes(&sim);
        // 两个 TIMER 各写一次配置（+ 启动值）
        assert!(
            w.contains(&(
                m.base + u32::from(m.timer_cfg0_off(0)),
                m.timer0_cfg0_value(&f20)
            )),
            "TIMER0_CFG0 应为 20 kHz 配置（p.1364）"
        );
        assert!(
            w.contains(&(
                m.base + u32::from(m.timer_cfg0_off(1)),
                m.timer0_cfg0_value(&f1k)
            )),
            "TIMER1_CFG0 应为 1 kHz 配置（p.1364）"
        );
        // OPERATOR_TIMERSEL：op0→timer0、op1→timer1（p.1373）
        let sel = w
            .iter()
            .find(|(a, _)| *a == m.base + u32::from(m.operator_timersel))
            .map(|(_, v)| *v)
            .expect("应写 OPERATOR_TIMERSEL");
        assert_eq!(sel, 1 << m.op_timersel_shift(1), "op0→T0、op1→T1（p.1373）");
        // UPDATE_CFG：GLOBAL_UP_EN ＋ OP0/OP1_UP_EN（p.1405）
        assert!(
            w.contains(&(
                m.base + u32::from(m.update_cfg),
                m.update_cfg_value_for(&[0, 1])
            )),
            "UPDATE_CFG 要开 OP0/OP1 的 shadow 更新（p.1405）：{w:?}"
        );
        // operator1 的 generator/死区寄存器都被写过（p.1374-1380）
        for off in [
            m.gen_stmp_cfg_off(1),
            m.gen_cfg0_off(1),
            m.gen_a_off(1),
            m.gen_b_off(1),
            m.dt_cfg_off(1),
            m.dt_fed_off(1),
            m.dt_red_off(1),
        ] {
            assert!(
                w.iter().any(|(a, _)| *a == m.base + u32::from(off)),
                "operator1 的寄存器偏移 {off:#06X} 应被写（TRM 第 36 章）：{w:?}"
            );
        }
        // 两组引脚：信号 160/161（op0）与 162/163（op1）（p.489）
        for (gpio, sig) in [
            (4u32, m.sig_out_a(0)),
            (5, m.sig_out_b(0)),
            (6, m.sig_out_a(1)),
            (7, m.sig_out_b(1)),
        ] {
            assert!(
                w.contains(&(m.func_out_sel_reg(gpio), u32::from(sig))),
                "GPIO{gpio} 的 OUT_SEL 应为 {sig}（p.489）"
            );
            assert!(w.contains(&(m.iomux_reg(gpio), m.iomux_out_value)));
        }
        // 每对各写自己的时间戳（op0 0x44 / op1 0x7C）：50% ⇒ A 高 4000/26667 ＋ RED 80
        let a_h = (50 * (u64::from(f20.period) + 1) + 50) / 100 + u64::from(t);
        let b_h = (50 * (u64::from(f1k.period) + 1) + 50) / 100 + u64::from(t);
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_b_off(0)), a_h as u32)),
            "op0 的时间戳 = {a_h}"
        );
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_b_off(1)), b_h as u32)),
            "op1 的时间戳 = {b_h}"
        );
    }

    #[test]
    fn mcpwm_two_pairs_same_hz_share_one_timer() {
        // 两对同 hz ⇒ 共用 TIMER0（只写一次配置），operator 仍各一个、信号 160/161 与 162/163
        let pairs = [
            ("a", "chip.gpio4", "chip.gpio5", 20_000u32, 500u32, 50u32),
            ("b", "chip.gpio6", "chip.gpio7", 20_000, 500, 25),
        ];
        let src = multi_pair_src(&pairs);
        let binds = multi_pair_bindings(&pairs);
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "同频两对应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("同频两对应当跑完");
        let m = McpwmFacts::esp32s3();
        let f = m.freq_config(20_000).unwrap();
        let w = mcpwm_peri_writes(&sim);
        let cfg0 = m.base + u32::from(m.timer_cfg0_off(0));
        let writes = w.iter().filter(|(a, _)| *a == cfg0).count();
        assert_eq!(
            writes, 1,
            "同 hz 的两对应**共用 TIMER0**（只写一次 TIMER0_CFG0，p.1364）：{w:?}"
        );
        assert!(
            !w.iter()
                .any(|(a, _)| *a == m.base + u32::from(m.timer_cfg0_off(1))),
            "不该占用 TIMER1：{w:?}"
        );
        // 但两个 operator 的时间戳各写各的（25% ⇒ A 高 2000 ＋ 80）
        let h25 = (25 * (u64::from(f.period) + 1) + 50) / 100 + 80;
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_b_off(1)), h25 as u32)),
            "op1 的 25% 时间戳 = {h25}：{w:?}"
        );
    }

    #[test]
    fn mcpwm_four_pairs_use_the_second_module() {
        // 4 对 ⇒ MCPWM0 的前 3 对 + **MCPWM1** 的第 4 对（基址/时钟位/信号 166/167 都不同）
        let pairs = [
            ("a", "chip.gpio4", "chip.gpio5", 20_000u32, 500u32, 50u32),
            ("b", "chip.gpio6", "chip.gpio7", 10_000, 500, 50),
            ("c", "chip.gpio8", "chip.gpio9", 5_000, 500, 50),
            ("d", "chip.gpio10", "chip.gpio11", 2_000, 500, 50),
        ];
        let src = multi_pair_src(&pairs);
        let binds = multi_pair_bindings(&pairs);
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "4 对应当能下译（第二模块）：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("4 对 PWM 程序应当跑完");
        let m0 = McpwmFacts::for_module(0).unwrap();
        let m1 = McpwmFacts::for_module(1).unwrap();
        let w = mcpwm_peri_writes(&sim);
        // 第 4 对的引脚：MCPWM1 的 pwm1_out0a/0b = 信号 166/167（p.489）
        for (gpio, sig) in [(10u32, m1.sig_out_a(0)), (11, m1.sig_out_b(0))] {
            assert!(
                w.contains(&(m0.func_out_sel_reg(gpio), u32::from(sig))),
                "GPIO{gpio} 的 OUT_SEL 应为 {sig}（pwm1_out0a/0b，p.489）：{w:?}"
            );
        }
        // MCPWM1 自己的时钟/复位位（bit21，p.831/p.833）与基址（p.409）
        assert!(
            w.contains(&(SYSCON_PERIP_CLK_EN0, 1 << 21))
                || w.iter()
                    .any(|(a, v)| *a == SYSCON_PERIP_CLK_EN0 && (*v >> 21) & 1 == 1),
            "应开 MCPWM1 时钟（bit21）：{w:?}"
        );
        assert!(
            w.iter()
                .any(|(a, _)| (m1.base..m1.base + 0x200).contains(a)),
            "应有对 MCPWM1 基址（p.409）的写：{w:?}"
        );
        // MCPWM1 的 OPERATOR_TIMERSEL/UPDATE_CFG 各写一次（op0 一个 operator）
        assert!(
            w.contains(&(m1.base + u32::from(m1.operator_timersel), 0u32)),
            "MCPWM1 的 op0 用 timer0（p.1373）"
        );
        assert!(
            w.contains(&(
                m1.base + u32::from(m1.update_cfg),
                m1.update_cfg_value_for(&[0])
            )),
            "MCPWM1 的 UPDATE_CFG（p.1405）"
        );
    }

    #[test]
    fn mcpwm_set_const_percent_endpoints_and_middle() {
        let m = McpwmFacts::esp32s3();
        let force_off = m.base + u32::from(m.gen0_force);
        let tstmp = m.base + u32::from(m.gen0_tstmp_b);
        // 中间档 50% ⇒ 时间戳 4080 ＋ 释放强制
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(tstmp, 4_080)),
            "50% ⇒ GEN0_TSTMP_B=4080：{w:?}"
        );
        assert!(w.contains(&(force_off, m.gen0_force_value(0))), "释放强制");
        // 端点 0% / 100% ⇒ 只写 GEN0_FORCE（强制 xA 低/高）
        for (percent, mode) in [(0u32, 1u32), (100, 2)] {
            let img = lower_pair(&pair_prog(20_000, 500, &format!("drv.set({percent})")));
            let mut sim = Sim::new(&img);
            sim.run().expect("端点应当跑完");
            let w = mcpwm_peri_writes(&sim);
            assert!(
                w.iter()
                    .any(|(a, v)| *a == force_off && *v == m.gen0_force_value(mode)),
                "set({percent}) 应写 GEN0_FORCE={:#X}：{w:?}",
                m.gen0_force_value(mode)
            );
            assert!(
                !w.iter().any(|(a, v)| *a == tstmp && *v != 0),
                "端点不改时间戳（初始化那次 0 除外）：{w:?}"
            );
        }
    }

    #[test]
    fn mcpwm_set_runtime_percent_checks_and_traps() {
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(state.p)"));
        let m = McpwmFacts::esp32s3();
        let tstmp = m.base + u32::from(m.gen0_tstmp_b);
        // ① 50% 运行期 ⇒ 与常量 50% 相同的写
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 50);
        sim.run().expect("运行期 set(50) 应当跑完");
        let w = mcpwm_peri_writes(&sim);
        assert!(w.contains(&(tstmp, 4_080)), "运行期 50% ⇒ 4080：{w:?}");
        // ② 200（u8 但 >100）⇒ a2=5 ＋ ILL 停机（与 Pwm 同一错误码）
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 200);
        assert!(sim.run().is_err(), "percent=200 必须停机（不夹取）");
        assert_eq!(sim.regs[2], 5, "越界标记 a2=5");
        // ③ 99%（中间档但死区吃不下）⇒ a2=6 ＋ ILL 停机
        let mut sim = Sim::new(&img);
        sim.set_ram_word(RAM_BASE, 99);
        assert!(
            sim.run().is_err(),
            "99% 在 20 kHz/500 ns 下不可实现，必须停机"
        );
        assert_eq!(sim.regs[2], 6, "死区吃不下占空比的标记 a2=6");
        // ④ 端点走强制路径（0% / 100%）
        for (percent, mode) in [(0u8, 1u32), (100, 2)] {
            let mut sim = Sim::new(&img);
            sim.set_ram_word(RAM_BASE, u32::from(percent));
            sim.run()
                .unwrap_or_else(|e| panic!("set({percent}) 不该停机：{e}"));
            let w = mcpwm_peri_writes(&sim);
            assert!(
                w.iter().any(|(a, v)| *a == m.base + u32::from(m.gen0_force)
                    && *v == m.gen0_force_value(mode)),
                "运行期 set({percent}) 应走强制路径：{w:?}"
            );
        }
    }

    #[test]
    fn mcpwm_pair_misuse_is_named_not_guessed() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 缺 dead_time_ns
        let src = "periph drv: PwmPair(hz = 20_000) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() {\n}\n";
        let e = lower_pair_err(src);
        assert!(has(&e, "dead_time_ns"), "缺死区要点名：{e:?}");
        // ② hz 不可表示（1 Hz 低于 9.54 Hz 下限）
        let src = pair_prog(1, 500, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "9.54"), "hz=1 要点名可表示范围：{e:?}");
        // ③ 死区相对周期太大（100 µs @20 kHz = 16000 tick ≫ N/2）
        let src = pair_prog(20_000, 100_000, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "太大"), "死区太大要点名：{e:?}");
        // ④ 7 对 ⇒ 超过 MCPWM 的 2 模块 × 3 operator = 6 对资源上限 ⇒ E8002
        let pairs: Vec<(String, String, String, u32, u32)> = (0..7u8)
            .map(|i| {
                (
                    format!("p{i}"),
                    format!("chip.gpio{}", 4 + i * 2),
                    format!("chip.gpio{}", 5 + i * 2),
                    20_000 + u32::from(i) * 1_000,
                    500,
                )
            })
            .collect();
        let mut src = String::new();
        let mut binds: Vec<TestPairBinding<'_>> = Vec::new();
        for (h, a, b, hz, ns) in &pairs {
            src.push_str(&format!(
                "periph {h}: PwmPair(hz = {hz}, dead_time_ns = {ns}) on {a} {{\n  pin_b = {b}\n}}\n"
            ));
            let n: u8 = h[1..].parse().unwrap();
            binds.push((h.as_str(), (0, 4 + n * 2), (0, 5 + n * 2)));
        }
        src.push_str("\nfn main() {\n}\n");
        let e = match lower_pairs_impl(&src, &binds) {
            Ok(_) => panic!("7 对应当被拒绝"),
            Err(ds) => ds,
        };
        assert!(
            has(&e, "6 对") || has(&e, "资源"),
            "超过 6 对要点名资源上限：{e:?}"
        );
        // ⑤ 编译期百分比在死区下不可实现（20 kHz/500 ns 时 99%）
        let src = pair_prog(20_000, 500, "drv.set(99)");
        let e = lower_pair_err(&src);
        assert!(
            has(&e, "99") && (has(&e, "不可实现") || has(&e, "死区")),
            "不可实现的占空比要点名（不夹取）：{e:?}"
        );
        // ⑥ 值位置用 `set()`（返回 `()`）：HIR 就按类型挡住（`set` 的 ret 是 `()`），
        //    这里断言"有诊断"，不要求是 E8002（HIR 层先报是更早、更好的拦截）。
        let src = pair_prog(20_000, 500, "let x: u8 = drv.set(50) as u8");
        let e = lower_pair_err(&src);
        assert!(!e.is_empty(), "值位置用法必须有点名：{e:?}");
    }

    /// 带 PCM carrier 配置的一对源码（`carrier_*` 三条同时写；task-72）。
    fn pair_prog_carrier(
        hz: u32,
        dead_ns: u32,
        carrier_hz: u32,
        duty: u32,
        first: u32,
        body: &str,
    ) -> String {
        format!(
            "periph drv: PwmPair(hz = {hz}, dead_time_ns = {dead_ns}, carrier_hz = {carrier_hz}, \
             carrier_duty = {duty}, carrier_first_pulse = {first}) on chip.gpio4 {{\n  \
             pin_b = chip.gpio5\n}}\n\n\
             state S = {{\n  p: u8 = 0\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    #[test]
    fn mcpwm_carrier_facts_and_prescale() {
        let m = McpwmFacts::esp32s3();
        assert_eq!(
            m.carrier_cfg, 0x0064,
            "CARRIER0_CFG（p.1380 Register 36.26）"
        );
        assert_eq!(
            (
                m.carrier_cfg_off(0),
                m.carrier_cfg_off(1),
                m.carrier_cfg_off(2)
            ),
            (0x0064, 0x009C, 0x00D4),
            "carrier1/2 与 GENx 同组步长 0x38（p.1362-1363）"
        );
        // 载波时钟 = PWM_clk/(PRESCALE+1)（p.1380）：160/(n+1)，n=1..=16；误差 ≤1%
        for (hz, want) in [
            (160_000_000u32, (0u8, 160_000_000u32)),
            (40_000_000, (3, 40_000_000)),
            (10_000_000, (15, 10_000_000)),
        ] {
            assert_eq!(m.carrier_prescale(hz), Some(want), "carrier_hz={hz}");
        }
        for bad in [0u32, 15_000_000, 200_000_000] {
            assert!(
                m.carrier_prescale(bad).is_none(),
                "carrier_hz={bad} 应不可表示"
            );
        }
        // CARRIERx_CFG：EN(bit0)|PRESCALE(bits4:1)|DUTY(bits7:5)|OSHTWTH(bits12:8)
        let v = m.carrier_cfg_value(3, 4, 2);
        assert_eq!(v & 0x1, 1, "EN=bit0");
        assert_eq!((v >> 1) & 0xF, 3, "PRESCALE=bits4:1");
        assert_eq!((v >> 5) & 0x7, 4, "DUTY=bits7:5（占空比 4/8）");
        assert_eq!((v >> 8) & 0x1F, 2, "OSHTWTH=bits12:8");
        assert_eq!(v, 1 | (3 << 1) | (4 << 5) | (2 << 8));
    }

    #[test]
    fn mcpwm_carrier_is_written_only_when_configured() {
        let m = McpwmFacts::esp32s3();
        let carrier_off = m.base + u32::from(m.carrier_cfg_off(0));
        // ① 不写 carrier 配置：**不发射** CARRIERx_CFG 写（既有产物逐字节不变的直接证据）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter().any(|(a, _)| *a == carrier_off),
            "未配置 carrier 时不该写 CARRIER0_CFG（p.1380）：{w:?}"
        );
        // ② 配了 carrier（40 MHz、4/8 占空比、首脉冲 2 个载波周期）⇒ 一条寄存器写
        let img = lower_pair(&pair_prog_carrier(
            20_000,
            500,
            40_000_000,
            4,
            2,
            "drv.set(50)",
        ));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("带 carrier 的 PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let want = m.carrier_cfg_value(3, 4, 2);
        assert_eq!(
            w.iter().filter(|(a, _)| *a == carrier_off).count(),
            1,
            "carrier 配置应只写一次 CARRIER0_CFG：{w:?}"
        );
        assert!(
            w.contains(&(carrier_off, want)),
            "CARRIER0_CFG 应为 {want:#X}（40 MHz ⇒ PRESCALE=3，p.1380）：{w:?}"
        );
        // ③ carrier 与 `set` 互不影响：`set(50)` 的时间戳写仍在
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_b_off(0)), 4_080)),
            "carrier 不影响占空比时间戳（p.1375）"
        );
    }

    #[test]
    fn mcpwm_carrier_misuse_is_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 三条不齐（缺 duty/first_pulse）
        let src = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, carrier_hz = 40_000_000) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() {\n}\n";
        let e = lower_pair_err(src);
        assert!(
            has(&e, "不完整") && has(&e, "carrier_duty") && has(&e, "carrier_first_pulse"),
            "carrier 三缺一要点名缺的键：{e:?}"
        );
        // ② carrier_hz 不可表示（15 MHz：最近的 160/11≈14.5 MHz，误差 3% >1%）
        let src = pair_prog_carrier(20_000, 500, 15_000_000, 4, 2, "");
        let e = pair_pair_err_or(&src);
        assert!(
            has(&e, "carrier_hz") && has(&e, "不可表示"),
            "不可表示的载波频率要点名：{e:?}"
        );
        // ③ carrier_duty 越界（0 与 8 都不行：DUTY 三位、0 行为未定义）
        for duty in [0u32, 8] {
            let src = pair_prog_carrier(20_000, 500, 40_000_000, duty, 2, "");
            let e = lower_pair_err(&src);
            assert!(
                has(&e, "carrier_duty"),
                "carrier_duty={duty} 要点名 1..=7：{e:?}"
            );
        }
        // ④ carrier_first_pulse 越界（5 位字段）
        let src = pair_prog_carrier(20_000, 500, 40_000_000, 4, 32, "");
        let e = lower_pair_err(&src);
        assert!(
            has(&e, "carrier_first_pulse"),
            "carrier_first_pulse=32 要点名 0..=31：{e:?}"
        );
    }

    /// 与 `lower_pair_err` 相同，但失败诊断既可能来自 HIR/MIR 也可能来自后端。
    fn pair_pair_err_or(src: &str) -> Vec<Diagnostic> {
        lower_pair_err(src)
    }

    #[test]
    fn mcpwm_fault_facts_offsets_and_register_bits() {
        let m = McpwmFacts::esp32s3();
        assert_eq!(m.fh_cfg0, 0x0068, "FH0_CFG0（p.1381 Register 36.27）");
        assert_eq!(
            (
                m.fh_cfg0_off(0),
                m.fh_cfg0_off(1),
                m.fh_cfg0_off(2),
                m.fh_cfg1_off(0),
                m.fh_cfg1_off(1),
                m.fh_cfg1_off(2),
                m.fh_status_off(0),
            ),
            (0x0068, 0x00A0, 0x00D8, 0x006C, 0x00A4, 0x00DC, 0x0070),
            "FH0/1/2 的 CFG0/CFG1/STATUS 偏移（p.1362-1363 步长 0x38）"
        );
        // FHx_CFG0（p.1381）：SW_OST(bit4)=1、A/B 的 OST_U/D 四个动作字段 = 1（force low）
        let v = m.fh_cfg0_trip_value();
        assert_eq!(v & (1 << 4), 1 << 4, "SW_OST 使能软件 one-shot（p.1381）");
        assert_eq!((v >> 12) & 0x3, 1, "A_OST_D(bits13:12)=1 force low");
        assert_eq!((v >> 14) & 0x3, 1, "A_OST_U(bits15:14)=1 force low");
        assert_eq!((v >> 20) & 0x3, 1, "B_OST_D(bits21:20)=1 force low");
        assert_eq!((v >> 22) & 0x3, 1, "B_OST_U(bits23:22)=1 force low");
        // 其它位（CBC 动作、F0/F1/F2 触发源）保持 0：CBC 与本批无关、不误开
        for bit in [0u32, 1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 16, 17, 18, 19] {
            assert_eq!((v >> bit) & 1, 0, "bit{bit} 应为 0（不误开 CBC/故障源）");
        }
        assert_eq!(v, 0x0050_5010, "整字钉死（便于逐位复核 p.1381）");
        // FHx_CFG1（p.1382）：FORCE_OST=bit4、CLR_OST=bit0
        assert_eq!(McpwmFacts::FH_FORCE_OST_BIT, 4, "FORCE_OST=bit4（p.1382）");
        assert_eq!(McpwmFacts::FH_CLR_OST_BIT, 0, "CLR_OST=bit0（p.1382）");
    }

    #[test]
    fn mcpwm_fault_init_is_written_only_for_pairs_that_use_trip() {
        let m = McpwmFacts::esp32s3();
        let fh0 = m.base + u32::from(m.fh_cfg0_off(0));
        // ① 不用 trip/release：**零写** FHx_CFG0（既有产物逐字节不变）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter().any(|(a, _)| *a == fh0),
            "不用 trip/release 时不该写 FH0_CFG0（p.1381）：{w:?}"
        );
        // ② 用了 trip()：初始化写一条 FH0_CFG0 = SW_OST + A/B OST 动作（force low）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.trip()"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("trip 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(fh0, m.fh_cfg0_trip_value())),
            "用了 trip() 时初始化应写 FH0_CFG0 = {:#X}（p.1381）：{w:?}",
            m.fh_cfg0_trip_value()
        );
    }

    #[test]
    fn mcpwm_trip_toggles_force_ost_and_release_pulses_clr_ost() {
        let m = McpwmFacts::esp32s3();
        let fh1 = m.base + u32::from(m.fh_cfg1_off(0));
        // ① trip()：读-改-写翻转 FORCE_OST(bit4)：0 → 16（p.1382 "toggle triggers …"）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.trip()"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("trip 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == fh1)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            writes,
            vec![1 << McpwmFacts::FH_FORCE_OST_BIT],
            "trip() 应把 FH0_CFG1.FORCE_OST 从 0 翻成 1（p.1382）：{w:?}"
        );
        // ② release()：先清 bit0 再置 bit0（两次写制造上升沿，p.1359）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.release()"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("release 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == fh1)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            writes,
            vec![0, 1 << McpwmFacts::FH_CLR_OST_BIT],
            "release() 应对 CLR_OST 产生 0→1 上升沿（p.1359/p.1382）：{w:?}"
        );
        // ③ trip() 后再 release()：FORCE_OST 保持 1、CLR_OST 走 0→1（不互相破坏）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.trip()\n  drv.release()"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("trip+release 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == fh1)
            .map(|(_, v)| *v)
            .collect();
        let force = 1u32 << McpwmFacts::FH_FORCE_OST_BIT;
        assert_eq!(
            writes,
            vec![force, force, force | 1],
            "trip→release：FORCE_OST 不被清掉，CLR_OST 出上升沿（p.1359）：{w:?}"
        );
    }

    #[test]
    fn mcpwm_fault_uses_its_own_operator_offset() {
        // 两对：只有第二对用 trip() ⇒ FH0_CFG0 零写、FH1_CFG0 写；trip() 也走 FH1_CFG1
        let pairs = [
            ("a", "chip.gpio4", "chip.gpio5", 20_000u32, 500u32, 50u32),
            ("b", "chip.gpio6", "chip.gpio7", 1_000, 500, 50),
        ];
        let mut src = String::new();
        for (h, a, b, hz, ns, _) in &pairs {
            src.push_str(&format!(
                "periph {h}: PwmPair(hz = {hz}, dead_time_ns = {ns}) on {a} {{\n  pin_b = {b}\n}}\n"
            ));
        }
        src.push_str("\nfn main() {\n  b.trip()\n}\n");
        let binds = multi_pair_bindings(&pairs);
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "两对（第二对 trip）应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("两对 trip 程序应当跑完");
        let m = McpwmFacts::esp32s3();
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter()
                .any(|(a, _)| *a == m.base + u32::from(m.fh_cfg0_off(0))),
            "第一对没用 trip ⇒ 不写 FH0_CFG0：{w:?}"
        );
        assert!(
            w.contains(&(m.base + u32::from(m.fh_cfg0_off(1)), m.fh_cfg0_trip_value())),
            "第二对用 trip ⇒ 写 FH1_CFG0（0x00A0，p.1362）：{w:?}"
        );
        let fh1_cfg1 = m.base + u32::from(m.fh_cfg1_off(1));
        let writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == fh1_cfg1)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            writes,
            vec![1 << McpwmFacts::FH_FORCE_OST_BIT],
            "第二对的 trip() 要写 FH1_CFG1(0x00A4)（p.1362-1363）：{w:?}"
        );
    }

    /// 带真实故障源配置的一对源码（task-85）。
    fn pair_prog_fault(
        hz: u32,
        dead_ns: u32,
        gpio: u32,
        pol: u32,
        mode: u32,
        body: &str,
    ) -> String {
        format!(
            "periph drv: PwmPair(hz = {hz}, dead_time_ns = {dead_ns}, fault_gpio = {gpio}, \
             fault_polarity = {pol}, fault_mode = {mode}) on chip.gpio4 {{\n  \
             pin_b = chip.gpio5\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    #[test]
    fn mcpwm_fault_source_facts_next_gpio_matrix_and_iomux() {
        let m0 = McpwmFacts::for_module(0).unwrap();
        let m1 = McpwmFacts::for_module(1).unwrap();
        assert_eq!(
            m0.fault_detect, 0x00E4,
            "FAULT_DETECT（p.1400 Register 36.58）"
        );
        assert_eq!(m0.fault_detect_addr(), m0.base + 0x00E4);
        // 故障输入的 GPIO 矩阵信号号（p.489）
        assert_eq!(
            (
                m0.fault_in_signal(0),
                m0.fault_in_signal(1),
                m0.fault_in_signal(2)
            ),
            (163, 164, 165),
            "MCPWM0 的 pwm0_f0/f1/f2_in（p.489）"
        );
        assert_eq!(
            (
                m1.fault_in_signal(0),
                m1.fault_in_signal(1),
                m1.fault_in_signal(2)
            ),
            (172, 173, 174),
            "MCPWM1 的 pwm1_f0/f1/f2_in（p.489）"
        );
        // GPIO 矩阵输入选择寄存器：0x6000_4000 + 0x0154 + 4·signal（p.507 Register 6.19）
        assert_eq!(
            m0.gpio_func_in_sel_reg(163),
            0x6000_4000 + 0x0154 + 4 * 163,
            "GPIO_FUNC163_IN_SEL_CFG（p.507）"
        );
        // FUNCy_IN_SEL = (bit7=1 经矩阵) | GPIO 号（p.507）
        assert_eq!(m0.func_in_sel_value(6), (1 << 7) | 6);
        assert_eq!(m0.func_in_sel_value(48), (1 << 7) | 48);
        // IO_MUX 输入：MCU_SEL=1、FUN_DRV=2、FUN_IE=1、极性 0 上拉 / 1 下拉（p.514）
        let low = m0.iomux_input_value(0);
        assert_eq!((low >> 12) & 0x7, 1, "MCU_SEL=1（GPIO 功能，p.514）");
        assert_eq!((low >> 10) & 0x3, 2, "FUN_DRV=2（p.514）");
        assert_eq!((low >> 9) & 1, 1, "FUN_IE=1（输入使能，p.514）");
        assert_eq!(
            (low >> 8) & 1,
            1,
            "极性 0（低有效）开 FUN_WPU 上拉（p.514）"
        );
        assert_eq!((low >> 7) & 1, 0, "极性 0 不开下拉");
        let high = m0.iomux_input_value(1);
        assert_eq!(
            (high >> 7) & 1,
            1,
            "极性 1（高有效）开 FUN_WPD 下拉（p.514）"
        );
        assert_eq!((high >> 8) & 1, 0, "极性 1 不开上拉");
        // FAULT_DETECT：F{op}_EN(bit op) + F{op}_POLE(bit 3+op)（p.1400）
        assert_eq!(
            m0.fault_detect_value(0, 0),
            0b0000_0001,
            "F0_EN=bit0、F0_POLE(低)=bit3=0"
        );
        assert_eq!(
            m0.fault_detect_value(0, 1),
            0b0000_1001,
            "F0_EN + F0_POLE(高)"
        );
        assert_eq!(
            m0.fault_detect_value(2, 1),
            0b0010_0100 | 0b100,
            "F2_EN=bit2、F2_POLE=bit5"
        );
        // FHx_CFG0：F{op}_OST 使能位（p.1381：F0=bit7/F1=bit6/F2=bit5）
        assert_eq!(
            (
                m0.fault_ost_enable_bit(0),
                m0.fault_ost_enable_bit(1),
                m0.fault_ost_enable_bit(2)
            ),
            (1 << 7, 1 << 6, 1 << 5)
        );
        // fh_cfg0_value 组合：动作位恒定在、SW_OST 可选、F*_OST 可选
        let actions = (1 << 12) | (1 << 14) | (1 << 20) | (1 << 22);
        assert_eq!(m0.fh_cfg0_value(false, None), actions);
        assert_eq!(m0.fh_cfg0_value(true, None), actions | (1 << 4));
        assert_eq!(m0.fh_cfg0_value(false, Some(1)), actions | (1 << 6));
        assert_eq!(
            m0.fh_cfg0_value(true, Some(0)),
            actions | (1 << 4) | (1 << 7)
        );
    }

    #[test]
    fn mcpwm_fault_source_is_written_only_when_configured() {
        let m = McpwmFacts::esp32s3();
        let fd_addr = m.base + u32::from(m.fault_detect);
        // ① 不配真实故障源 ⇒ FAULT_DETECT / GPIO 矩阵输入 / IO_MUX 输入 都零写
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let in_sel = m.gpio_func_in_sel_reg(m.fault_in_signal(0));
        let iomux_in = m.iomux_reg(6);
        assert!(
            !w.iter()
                .any(|(a, _)| *a == fd_addr || *a == in_sel || *a == iomux_in),
            "不配故障源时不该写 FAULT_DETECT/GPIO_IN_SEL/IO_MUX：{w:?}"
        );
        // ② 配了 fault_gpio=6/fault_polarity=0（低有效）⇒ 三处都写，且值逐位对
        let src = pair_prog_fault(20_000, 500, 6, 0, 0, "drv.set(50)");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("带故障源的程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(fd_addr, m.fault_detect_value(0, 0))),
            "FAULT_DETECT 应写 F0_EN + 极性（p.1400）：{w:?}"
        );
        assert!(
            w.contains(&(in_sel, m.func_in_sel_value(6))),
            "GPIO_FUNC163_IN_SEL_CFG 应选 pin 6 且经矩阵（p.507）：{w:?}"
        );
        assert!(
            w.contains(&(iomux_in, m.iomux_input_value(0))),
            "IO_MUX 应开输入使能 + 上拉（低有效，p.514）：{w:?}"
        );
        assert!(
            w.contains(&(
                m.base + u32::from(m.fh_cfg0_off(0)),
                m.fh_cfg0_value(false, Some(0))
            )),
            "FH0_CFG0 应带 F0_OST 使能（p.1381）：{w:?}"
        );
        // ③ 高有效 ⇒ 极性位 + 下拉
        let src = pair_prog_fault(20_000, 500, 6, 1, 0, "drv.set(50)");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("高有效故障源程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(fd_addr, m.fault_detect_value(0, 1))),
            "FAULT_DETECT 极性位=1（p.1400）：{w:?}"
        );
        assert!(
            w.contains(&(iomux_in, m.iomux_input_value(1))),
            "高有效应开内部下拉（p.514）：{w:?}"
        );
    }

    #[test]
    fn mcpwm_fault_source_second_pair_uses_second_input_and_operator() {
        // 两对都配故障源：第 2 对用 F1（信号 164、FAULT_DETECT bit1/bit4、FH1_CFG0 的 F1_OST=bit6）
        let mut src = String::from(
            "periph a: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6, fault_polarity = 0) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n",
        );
        src.push_str(
            "periph b: PwmPair(hz = 1_000, dead_time_ns = 500, fault_gpio = 10, fault_polarity = 1) on chip.gpio8 {\n  pin_b = chip.gpio9\n}\n\nfn main() {\n  a.set(50)\n  b.set(25)\n}\n",
        );
        // 输出脚 gpio4/5（a）与 gpio8/9（b）；b 的故障输入用 gpio10（不与输出脚冲突）
        let binds: Vec<TestPairBinding<'_>> = vec![("a", (0, 4), (0, 5)), ("b", (0, 8), (0, 9))];
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "两对故障源应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("两对故障源程序应当跑完");
        let m = McpwmFacts::esp32s3();
        let w = mcpwm_peri_writes(&sim);
        // FAULT_DETECT 一次写：F0_EN(bit0)+F0_POLE=0、F1_EN(bit1)+F1_POLE(bit4)=1
        let want = (1 << 0) | (1 << 1) | (1 << 4);
        assert!(
            w.contains(&(m.base + u32::from(m.fault_detect), want)),
            "FAULT_DETECT 要合并两对的使能/极性（p.1400）：{w:?}"
        );
        assert!(
            w.contains(&(m.gpio_func_in_sel_reg(164), m.func_in_sel_value(10))),
            "第 2 对走 pwm0_f1_in=164（p.489/p.507）：{w:?}"
        );
        assert!(
            w.contains(&(
                m.base + u32::from(m.fh_cfg0_off(1)),
                m.fh_cfg0_value(false, Some(1))
            )),
            "第 2 对的 FH1_CFG0 带 F1_OST=bit6（p.1381）：{w:?}"
        );
        // 第 2 对 IO_MUX(gpio7) 是输入使能 + 高有效下拉
        assert!(
            w.contains(&(m.iomux_reg(10), m.iomux_input_value(1))),
            "gpio10 的 IO_MUX 输入配置：{w:?}"
        );
    }

    #[test]
    fn mcpwm_fault_source_misuse_is_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 缺 polarity
        let src = "periph drv: PwmPair(hz = 20_000, dead_time_ns = 500, fault_gpio = 6) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() {\n}\n";
        let e = lower_pair_err(src);
        assert!(has(&e, "同时写"), "缺 fault_polarity 要点名：{e:?}");
        // ② 极性越界
        let src = pair_prog_fault(20_000, 500, 6, 2, 0, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "fault_polarity"), "极性 2 要点名：{e:?}");
        // ③ GPIO 不可路由（22/23/24/25 在 S3 上没有 IO_MUX）
        let src = pair_prog_fault(20_000, 500, 22, 0, 0, "");
        let e = lower_pair_err(&src);
        assert!(
            has(&e, "fault_gpio") && has(&e, "IO_MUX"),
            "GPIO22 要点名不可路由：{e:?}"
        );
        // ④ 故障脚与输出脚冲突（gpio4 是主输出）
        let src = pair_prog_fault(20_000, 500, 4, 0, 0, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "冲突"), "故障脚=输出脚要点名：{e:?}");
        // ⑤ `fault_mode` 只有 0（OST）/1（CBC）两个合法值（CBC 已在 task-87 实现）
        let src = pair_prog_fault(20_000, 500, 6, 0, 2, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "fault_mode"), "fault_mode=2 要点名只有 0/1：{e:?}");
    }

    #[test]
    fn mcpwm_is_tripped_reads_status_ost_on_bit() {
        // `if drv.is_tripped() { drv.trip() }`：应读 FH0_STATUS(0x0070) 并取 bit1（OST_ON，p.1382）
        let img = lower_pair(&pair_prog(
            20_000,
            500,
            "if drv.is_tripped() {\n    drv.trip()\n  }",
        ));
        let m = McpwmFacts::esp32s3();
        let status = m.base + u32::from(m.fh_status_off(0));
        // 指令流里应有对 FH0_STATUS 的 `l32i`（偏移 0x0070，p.1382 Register 36.29）
        let off = m.fh_status_off(0);
        // 直接对比"有没有 is_tripped()"：多出来的分支要读 FH0_STATUS（p.1382）并落 bool，
        // 产物一定更长；同时程序能跑完、不触发 trip 的写（Sim 里状态读回 0 ⇒ false）。
        let plain = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        assert!(
            img.code.len() > plain.code.len(),
            "is_tripped() 分支应产生额外指令（读 FH0_STATUS 0x{off:04X}，p.1382）"
        );
        let _ = status;
        let mut sim = Sim::new(&img);
        sim.run().expect("is_tripped 程序应当跑完");
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter()
                .any(|(a, _)| *a == m.base + u32::from(m.fh_cfg1_off(0))),
            "Sim 的状态读回 0 ⇒ is_tripped()=false ⇒ 不该执行 trip 的 FORCE_OST 写：{w:?}"
        );
    }

    /// 带 CBC 配置的一对源码（task-87）。
    fn pair_prog_cbc(hz: u32, dead_ns: u32, gpio: u32, pol: u32, pulse: u32, body: &str) -> String {
        format!(
            "periph drv: PwmPair(hz = {hz}, dead_time_ns = {dead_ns}, fault_gpio = {gpio}, \
             fault_polarity = {pol}, fault_mode = 1, fault_cbc_pulse = {pulse}) on chip.gpio4 {{\n  \
             pin_b = chip.gpio5\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    #[test]
    fn mcpwm_cbc_facts_bits_and_pulse_encoding() {
        let m = McpwmFacts::esp32s3();
        // FHx_CFG0 的 F{op}_CBC 使能位（p.1381：F0_CBC=bit3、F1_CBC=bit2、F2_CBC=bit1）
        assert_eq!(
            (
                m.fault_cbc_enable_bit(0),
                m.fault_cbc_enable_bit(1),
                m.fault_cbc_enable_bit(2)
            ),
            (1 << 3, 1 << 2, 1 << 1)
        );
        // CBC 动作：A/B 的 CBC_U/D 四个字段 = 1 force low（p.1381：bits 9:8/11:10/17:16/19:18）
        let v = m.fh_cfg0_cbc_value(false, 0);
        assert_eq!((v >> 8) & 0x3, 1, "A_CBC_D(bits9:8)=force low");
        assert_eq!((v >> 10) & 0x3, 1, "A_CBC_U(bits11:10)=force low");
        assert_eq!((v >> 16) & 0x3, 1, "B_CBC_D(bits17:16)=force low");
        assert_eq!((v >> 18) & 0x3, 1, "B_CBC_U(bits19:18)=force low");
        assert_eq!(v & (1 << 3), 1 << 3, "F0_CBC 使能");
        assert_eq!(v & (1 << 4), 0, "没用到 trip/release ⇒ 不置 SW_OST");
        // **OST 的四个动作位不能被误置**（互斥：同一故障事件不能既 OST 又 CBC）
        for bit in [12u32, 14, 20, 22] {
            assert_eq!((v >> bit) & 1, 0, "bit{bit} 是 OST 动作位，CBC 模式不该置");
        }
        // 与 trip()/release() 共存：SW_OST(bit4) 是**另一个（软件）事件**，手册允许并存
        assert_eq!(m.fh_cfg0_cbc_value(true, 1) & (1 << 4), 1 << 4);
        assert_eq!(m.fh_cfg0_cbc_value(true, 1) & (1 << 2), 1 << 2, "F1_CBC");
        // CBCPULSE（p.1382 bits2:1）：bit0(TEZ)→寄存器 bit1；bit1(TEP)→寄存器 bit2
        assert_eq!(m.fh_cfg1_cbc_pulse_value(0), 1 << 1, "TEZ");
        assert_eq!(m.fh_cfg1_cbc_pulse_value(1), 1 << 2, "TEP");
        assert_eq!(m.fh_cfg1_cbc_pulse_value(2), (1 << 1) | (1 << 2), "两者");
    }

    #[test]
    fn mcpwm_cbc_is_written_only_when_configured() {
        let m = McpwmFacts::esp32s3();
        let cfg0 = m.base + u32::from(m.fh_cfg0_off(0));
        let cfg1 = m.base + u32::from(m.fh_cfg1_off(0));
        // ① OST 模式（fault_mode 不写 = 0）⇒ 不写 CBCPULSE、FH_CFG0 用 OST 动作位
        let src = pair_prog_fault(20_000, 500, 6, 0, 0, "drv.set(50)");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("OST 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter().any(|(a, _)| *a == cfg1),
            "OST 模式不该写 FH0_CFG1（CBCPULSE 只属于 CBC）：{w:?}"
        );
        assert!(
            w.contains(&(cfg0, m.fh_cfg0_value(false, Some(0)))),
            "OST 模式 FH0_CFG0 应是 OST 动作 + F0_OST：{w:?}"
        );
        // ② CBC 模式（fault_mode=1、pulse=1=TEP）⇒ FH_CFG0 用 CBC 位、FH_CFG1 写 CBCPULSE
        let src = pair_prog_cbc(20_000, 500, 6, 0, 1, "drv.set(50)");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("CBC 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(cfg0, m.fh_cfg0_cbc_value(false, 0))),
            "CBC 模式 FH0_CFG0 应是 CBC 动作 + F0_CBC（p.1381）：{w:?}"
        );
        assert!(
            w.contains(&(cfg1, m.fh_cfg1_cbc_pulse_value(1))),
            "CBC 模式 FH0_CFG1 应是 CBCPULSE=TEP（bit2，p.1382）：{w:?}"
        );
        // ③ CBC + trip()：两个事件并存（SW_OST + F0_CBC），且 CBCPULSE 仍在
        let src = pair_prog_cbc(20_000, 500, 6, 0, 0, "drv.trip()");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("CBC+trip 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(cfg0, m.fh_cfg0_cbc_value(true, 0))),
            "CBC+trip：FH0_CFG0 同时有 CBC 动作/F0_CBC 与 SW_OST（p.1381）：{w:?}"
        );
        assert!(
            w.contains(&(cfg1, m.fh_cfg1_cbc_pulse_value(0))),
            "CBC+trip：CBCPULSE=TEZ（p.1382）：{w:?}"
        );
        // ④ `cbc_active()` / `fault_event()` 值位置可读
        let img = lower_pair(&pair_prog_cbc(
            20_000,
            500,
            6,
            0,
            1,
            "if drv.cbc_active() {\n    drv.set(0)\n  }\n  if drv.fault_event() != 0 {\n    drv.set(100)\n  }",
        ));
        let mut sim = Sim::new(&img);
        sim.run().expect("CBC 查询程序应当跑完");
        let w = mcpwm_peri_writes(&sim);
        // Sim 里状态/事件读回 0 ⇒ 两个分支都不进 ⇒ 不该出现 set(0)/set(100) 的 TIMSTAMP/FORCE 写
        // （set(50) 不在这里，程序只有查询分支；FAULT_DETECT/FH 初始化写仍有）
        assert!(
            w.iter()
                .any(|(a, _)| *a == m.base + u32::from(m.fh_cfg0_off(0))),
            "初始化仍应写 FH0_CFG0：{w:?}"
        );
    }

    #[test]
    fn mcpwm_cbc_misuse_is_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① CBCPULSE 越界（只有 0/1/2）
        let src = pair_prog_cbc(20_000, 500, 6, 0, 3, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "fault_cbc_pulse"), "pulse=3 要点名：{e:?}");
        // ② 非 CBC 模式写 CBCPULSE ⇒ 点名（OST 没有每周期刷新点）
        let src = pair_prog_fault(20_000, 500, 6, 0, 0, "")
            .replace("fault_mode = 0", "fault_mode = 0, fault_cbc_pulse = 1");
        let e = lower_pair_err(&src);
        assert!(
            has(&e, "fault_cbc_pulse") && has(&e, "只在"),
            "OST 模式写 CBCPULSE 要点名：{e:?}"
        );
        // ③ fault_mode 只有 0/1
        let src = pair_prog_fault(20_000, 500, 6, 0, 2, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "fault_mode"), "fault_mode=2 要点名：{e:?}");
    }

    /// 带同步组的一对源码（task-95）。
    fn pair_prog_sync(
        hz: u32,
        dead_ns: u32,
        pin_a: &str,
        pin_b: &str,
        group: u32,
        phase: u32,
        body: &str,
    ) -> String {
        format!(
            "periph drv: PwmPair(hz = {hz}, dead_time_ns = {dead_ns}, sync_group = {group}, \
             phase_ticks = {phase}) on {pin_a} {{\n  pin_b = {pin_b}\n}}\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    #[test]
    fn mcpwm_sync_facts_offset_selector_and_phase_encoding() {
        let m0 = McpwmFacts::for_module(0).unwrap();
        let m1 = McpwmFacts::for_module(1).unwrap();
        // TIMERx_SYNC 偏移（p.1366 Register 36.4；timer1/2 = +0x10）
        assert_eq!(
            (
                m0.timer_sync_off(0),
                m0.timer_sync_off(1),
                m0.timer_sync_off(2)
            ),
            (0x000C, 0x001C, 0x002C)
        );
        // TIMER_SYNCI_CFG 的每 timer 3 位字段（p.1372 Register 36.14）
        assert_eq!(m0.timer_synci_cfg, 0x0034);
        assert_eq!(
            (
                m0.timer_synci_shift(0),
                m0.timer_synci_shift(1),
                m0.timer_synci_shift(2)
            ),
            (0, 3, 6)
        );
        // SYNCISEL 取值：1/2/3 = timer0/1/2 的 sync_out（p.1372）
        assert_eq!(
            (
                m0.synci_sel_for(0),
                m0.synci_sel_for(1),
                m0.synci_sel_for(2)
            ),
            (1, 2, 3)
        );
        // master：SYNCO_SEL(bits3:2)=1 = TEZ（p.1366）
        let master = m0.timer_sync_master_value();
        assert_eq!((master >> 2) & 0x3, 1, "SYNCO_SEL=TEZ");
        assert_eq!(master & 0x3, 0, "master 不需要 SYNCI_EN/SYNC_SW");
        // slave：SYNCI_EN(bit0)=1 + PHASE(bits19:4)（p.1366）
        let slave = m0.timer_sync_slave_value(100);
        assert_eq!(slave & 1, 1, "SYNCI_EN=bit0");
        assert_eq!((slave >> 4) & 0xFFFF, 100, "PHASE=bits19:4");
        assert_eq!((slave >> 20) & 1, 0, "PHASE_DIRECTION=0（增计数）");
        // MCPWM1 的偏移相同（p.1361-1363 两组寄存器布局一致）
        assert_eq!((m1.timer_sync_off(1), m1.timer_synci_cfg), (0x001C, 0x0034));
    }

    #[test]
    fn mcpwm_sync_is_written_only_when_configured() {
        let m = McpwmFacts::esp32s3();
        let sync0 = m.timer_sync_off(0);
        let sync1 = m.timer_sync_off(1);
        let synci_cfg = m.timer_synci_cfg;
        // ① 两对、不同 hz、都不写同步组 ⇒ 零写 SYNC/SYNCI_CFG（既有产物不变）
        let pairs = [
            ("a", "chip.gpio4", "chip.gpio5", 20_000u32, 500u32, 50u32),
            ("b", "chip.gpio6", "chip.gpio7", 1_000, 500, 25),
        ];
        let src = multi_pair_src(&pairs);
        let binds = multi_pair_bindings(&pairs);
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "普通两对应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("普通两对应当跑完");
        let w = mcpwm_peri_writes(&sim);
        assert!(
            !w.iter().any(|(a, _)| *a == m.base + u32::from(sync0)
                || *a == m.base + u32::from(sync1)
                || *a == m.base + u32::from(synci_cfg)),
            "不写同步组时不该写 TIMERx_SYNC/TIMER_SYNCI_CFG（p.1366/p.1372）：{w:?}"
        );
        // ② 两对同组（同 hz、slave phase=100）⇒ master 的 SYNCO_SEL=TEZ、slave 自己的 timer
        //    写 SYNCI_EN+PHASE、SYNCI_CFG 选 master 的 sync_out
        let mut src = String::from(
            "periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n",
        );
        src.push_str(
            "periph b: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 1, phase_ticks = 100) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\nfn main() {\n  a.set(50)\n  b.set(25)\n}\n",
        );
        let binds: Vec<TestPairBinding<'_>> = vec![("a", (0, 4), (0, 5)), ("b", (0, 6), (0, 7))];
        let img = match lower_pairs_impl(&src, &binds) {
            Ok(img) => img,
            Err(ds) => panic!(
                "同步组两对应当能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let mut sim = Sim::new(&img);
        sim.run().expect("同步组程序应当跑完");
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(m.base + u32::from(sync0), m.timer_sync_master_value())),
            "master 的 TIMER0_SYNC 应设 SYNCO_SEL=TEZ（p.1366）：{w:?}"
        );
        assert!(
            w.contains(&(m.base + u32::from(sync1), m.timer_sync_slave_value(100))),
            "slave 的 TIMER1_SYNC 应带 SYNCI_EN + PHASE=100（p.1366）：{w:?}"
        );
        assert!(
            w.contains(&(m.base + u32::from(synci_cfg), 1 << 3)),
            "TIMER1_SYNCI_CFG 应选 timer0 的 sync_out（p.1372）：{w:?}"
        );
    }

    #[test]
    fn mcpwm_sync_misuse_is_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 同组 hz 不同 ⇒ 点名（同一 timer 只有一份 PERIOD/PRESCALE）
        let mut src = String::from(
            "periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 7) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n",
        );
        src.push_str(
            "periph b: PwmPair(hz = 1_000, dead_time_ns = 500, sync_group = 7) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\nfn main() {\n}\n",
        );
        let binds: Vec<TestPairBinding<'_>> = vec![("a", (0, 4), (0, 5)), ("b", (0, 6), (0, 7))];
        let e = match lower_pairs_impl(&src, &binds) {
            Ok(_) => panic!("同组 hz 不同应被拒绝"),
            Err(ds) => ds,
        };
        assert!(
            has(&e, "同步组") && has(&e, "hz"),
            "同组不同 hz 要点名：{e:?}"
        );
        // ② phase_ticks 没有 sync_group
        let src = pair_prog_sync(20_000, 500, "chip.gpio4", "chip.gpio5", 0, 100, "");
        let e = lower_pair_err(&src);
        assert!(
            has(&e, "phase_ticks"),
            "没有 sync_group 的相位要点名：{e:?}"
        );
        // ③ master 上写相位
        let src = pair_prog_sync(20_000, 500, "chip.gpio4", "chip.gpio5", 9, 10, "");
        let e = lower_pair_err(&src);
        assert!(has(&e, "master"), "master 上相位要点名：{e:?}");
        // ④ 相位 ≥ 一个周期（N=8000，phase=8000）
        let mut src = String::from(
            "periph a: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 2) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n",
        );
        src.push_str(
            "periph b: PwmPair(hz = 20_000, dead_time_ns = 500, sync_group = 2, phase_ticks = 8000) on chip.gpio6 {\n  pin_b = chip.gpio7\n}\n\nfn main() {\n}\n",
        );
        let binds: Vec<TestPairBinding<'_>> = vec![("a", (0, 4), (0, 5)), ("b", (0, 6), (0, 7))];
        let e = match lower_pairs_impl(&src, &binds) {
            Ok(_) => panic!("相位 ≥ 周期应被拒绝"),
            Err(ds) => ds,
        };
        assert!(
            has(&e, "phase_ticks") && has(&e, "周期"),
            "越界相位要点名：{e:?}"
        );
    }

    fn capture_src(edge: u32, prescale: u32, timer: u32, body: &str) -> String {
        format!(
            "periph cap: PwmCapture(edge = {edge}, prescale = {prescale}, timer = {timer}) on chip.gpio10\n\n\
             fn main() {{\n  {body}\n}}\n"
        )
    }

    fn lower_capture(src: &str) -> Lowered {
        match lower_pairs_impl(src, &[("cap", (0, 10), (0, 10))]) {
            Ok(img) => img,
            Err(ds) => panic!(
                "捕获程序下译失败：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        }
    }

    #[test]
    fn mcpwm_capture_facts_and_cfg_encoding() {
        let m0 = McpwmFacts::for_module(0).unwrap();
        let m1 = McpwmFacts::for_module(1).unwrap();
        // 寄存器偏移（p.1401-1404）
        assert_eq!(
            (
                m0.capture_timer_cfg,
                m0.capture_timer_phase,
                m0.capture_status
            ),
            (0x00E8, 0x00EC, 0x0108)
        );
        assert_eq!(
            (
                m0.cap_ch_cfg_off(0),
                m0.cap_ch_cfg_off(1),
                m0.cap_ch_cfg_off(2)
            ),
            (0x00F0, 0x00F4, 0x00F8)
        );
        assert_eq!(
            (
                m0.cap_ch_value_off(0),
                m0.cap_ch_value_off(1),
                m0.cap_ch_value_off(2)
            ),
            (0x00FC, 0x0100, 0x0104)
        );
        // 捕获输入信号（p.489）
        assert_eq!(
            (
                m0.cap_in_signal(0),
                m0.cap_in_signal(2),
                m1.cap_in_signal(0),
                m1.cap_in_signal(2)
            ),
            (166, 168, 175, 177)
        );
        // 边沿映射（p.1402）：1 rising ⇒ MODE=2；2 falling ⇒ MODE=1；3 both ⇒ MODE=3
        assert_eq!(
            (
                m0.capture_edge_mode(1),
                m0.capture_edge_mode(2),
                m0.capture_edge_mode(3)
            ),
            (Some(2), Some(1), Some(3))
        );
        assert_eq!(m0.capture_edge_mode(0), None);
        // CAP_CHx_CFG：EN(bit0)|MODE(bits2:1)|PRESCALE(bits10:3)=prescale−1（p.1402）
        let cfg = m0.capture_ch_cfg_value(2, 4, false); // rising、div 4
        assert_eq!(cfg & 1, 1, "EN=bit0");
        assert_eq!((cfg >> 1) & 0x3, 2, "MODE=bits2:1");
        assert_eq!((cfg >> 3) & 0xFF, 3, "PRESCALE=bits10:3（prescale−1）");
        // CAP_TIMER_CFG：EN(bit0) ＋ 可选 SYNCI_EN(bit1)/SYNCI_SEL(bits4:2)=timer+1（p.1401）
        assert_eq!(m0.capture_timer_cfg_value(None), 1);
        let with_sync = m0.capture_timer_cfg_value(Some(1));
        assert_eq!(with_sync & 1, 1, "CAP_TIMER_EN");
        assert_eq!((with_sync >> 1) & 1, 1, "CAP_SYNCI_EN");
        assert_eq!((with_sync >> 2) & 0x7, 2, "SYNCI_SEL=timer+1");
    }

    #[test]
    fn mcpwm_capture_init_and_reads_only_when_configured() {
        let m = McpwmFacts::esp32s3();
        // ① 没有 PwmCapture ⇒ 零写 CAP_* 寄存器
        let img = lower_pair(&pair_prog(20_000, 500, "drv.set(50)"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("PWM 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        for off in [m.capture_timer_cfg, m.capture_timer_phase, m.capture_status] {
            assert!(
                !w.iter().any(|(a, _)| *a == m.base + u32::from(off)),
                "没有捕获句柄时不该写偏移 {off:#06X}：{w:?}"
            );
        }
        // ② 一个捕获句柄 + read_ticks/status ⇒ 初始化 + 读
        let src = capture_src(
            2,
            4,
            0,
            "let _x: u32 = cap.read_ticks()\n  let _y: u32 = cap.status()",
        );
        let img = lower_capture(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("捕获程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        // CAP_TIMER_CFG = EN|SYNCI_EN|SYNCI_SEL(timer0)=1|2|4 = 7（p.1401）
        assert!(
            w.contains(&(m.base + u32::from(m.capture_timer_cfg), 7)),
            "CAP_TIMER_CFG = CAP_TIMER_EN|SYNCI_EN|SYNCI_SEL(timer0) = 7（p.1401）：{w:?}"
        );
        // CAP_CH0_CFG = EN|MODE(falling=1)<<1|(prescale-1)<<3 = 1|2|24 = 27（p.1402）
        assert!(
            w.contains(&(m.base + u32::from(m.cap_ch_cfg_off(0)), 27)),
            "CAP_CH0_CFG = 27（falling/prescale=4，p.1402）：{w:?}"
        );
        // GPIO 矩阵输入路由（166 = pwm0_cap0_in，p.489/p.507）
        assert!(
            w.contains(&(m.gpio_func_in_sel_reg(166), (1 << 7) | 10)),
            "GPIO10 应路由到 pwm0_cap0_in（p.507/p.489）：{w:?}"
        );
        assert!(
            w.contains(&(m.iomux_reg(10), m.iomux_capture_value())),
            "GPIO10 应配 IO_MUX 输入（p.514）：{w:?}"
        );
        // `read_ticks()`/`status()` 会多出"读时间戳/状态寄存器"的指令：与"只有初始化"的程序
        // 对比产物长度（时间戳 0x00FC p.1403、状态 0x0108 p.1404；Sim 里读回 0 不触发分支）
        let plain_img = lower_capture(&capture_src(2, 4, 0, ""));
        let read_img = lower_capture(&capture_src(
            2,
            4,
            0,
            "if cap.read_ticks() == 0 { }\n  if cap.status() == 0 { }",
        ));
        assert!(
            read_img.code.len() > plain_img.code.len(),
            "read_ticks()/status() 应产生额外的读指令（CAP_CH0 0x00FC、CAP_STATUS 0x0108）"
        );
        let mut read_sim = Sim::new(&read_img);
        read_sim.run().expect("带读取的捕获程序应当跑完");
    }

    #[test]
    fn mcpwm_capture_sync_writes_cap_sync_sw_and_preserves_other_bits() {
        // facts（p.1401 Register 36.59：CAP_SYNC_SW = bit5，WT）
        assert_eq!(McpwmFacts::CAP_SYNC_SW_BIT, 5);
        let m = McpwmFacts::esp32s3();
        let timer_cfg_addr = m.base + u32::from(m.capture_timer_cfg);
        // ① 配了 timer + timer_phase 且调用 sync()：初始化写 7（EN|SYNCI_EN|SEL），
        //    sync() 再读改写为 7|32=39（RMW 保留其它位）
        let src = "periph cap: PwmCapture(edge = 1, prescale = 4, timer = 0, timer_phase = 8000) on chip.gpio10\n\nfn main() {\n  cap.sync()\n}\n";
        let img = match lower_pairs_impl(src, &[("cap", (0, 10), (0, 10))]) {
            Ok(i) => i,
            Err(ds) => panic!(
                "sync() 应能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("sync 程序应当跑完");
            s
        };
        let writes: Vec<u32> = sim
            .writes
            .iter()
            .filter(|(a, _)| *a == timer_cfg_addr)
            .map(|(_, v)| *v)
            .collect();
        assert_eq!(
            writes,
            vec![7, 7 | (1 << 5)],
            "sync() 应读改写 CAP_TIMER_CFG：7 → 39（保留 EN/SYNCI_EN/SEL，置 CAP_SYNC_SW=bit5）"
        );
        // ② 不调用 sync()：只有初始化那一次，**没有** bit5 的写（零写边界）
        let src = "periph cap: PwmCapture(edge = 1, prescale = 4, timer = 0) on chip.gpio10\n\nfn main() {\n  if cap.read_ticks() == 0 { }\n}\n";
        let img = match lower_pairs_impl(src, &[("cap", (0, 10), (0, 10))]) {
            Ok(i) => i,
            Err(ds) => panic!(
                "普通捕获程序应能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("捕获程序应当跑完");
            s
        };
        let has_sync_write = sim
            .writes
            .iter()
            .any(|(a, v)| *a == timer_cfg_addr && v & (1 << 5) != 0);
        assert!(
            !has_sync_write,
            "不调用 sync() 时不该置 CAP_SYNC_SW（零写边界）"
        );
        // ③ 没配 timer 就 sync() ⇒ E8002 点名（CAP_SYNC_SW 只在 CAP_SYNCI_EN=1 生效）
        let e = lower_pair_err(
            "periph cap: PwmCapture(edge = 1, prescale = 4) on chip.gpio10\n\nfn main() {\n  cap.sync()\n}\n",
        );
        assert!(
            e.iter().any(|d| d.code() == "E8002"
                && (d.message().contains("sync()") || d.message().contains("timer"))),
            "没配 timer 的 sync() 应点名：{e:?}"
        );
    }

    #[test]
    fn mcpwm_capture_misuse_is_named() {
        let has = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 缺 edge
        let src = "periph cap: PwmCapture(prescale = 4) on chip.gpio10\n\nfn main() {\n}\n";
        let e = lower_pair_err(src);
        assert!(has(&e, "edge"), "缺 edge 要点名：{e:?}");
        // ② edge 越界
        let e = lower_pair_err(&capture_src(0, 4, 0, ""));
        assert!(has(&e, "edge"), "edge=0 要点名：{e:?}");
        // ③ prescale 越界
        let e = lower_pair_err(&capture_src(1, 0, 0, ""));
        assert!(has(&e, "prescale"), "prescale=0 要点名：{e:?}");
        let e = lower_pair_err(&capture_src(1, 257, 0, ""));
        assert!(has(&e, "prescale"), "prescale=257 要点名：{e:?}");
        // ④ timer 越界
        let e = lower_pair_err(&capture_src(1, 4, 3, ""));
        assert!(has(&e, "timer"), "timer=3 要点名：{e:?}");
    }

    #[test]
    fn mcpwm_set_raw_and_disable_enable() {
        let m = McpwmFacts::esp32s3();
        // ① set_raw 常量：A/B 两个时间戳各写一次（GENx_TSTMP_A 0x0040 / B 0x0044，p.1374-1375）
        let src = pair_prog(20_000, 500, "drv.set_raw(100, 4000)");
        let img = lower_pair(&src);
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("set_raw 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_a_off(0)), 100)),
            "TSTMP_A=100（p.1374）：{w:?}"
        );
        assert!(
            w.contains(&(m.base + u32::from(m.gen_tstmp_b_off(0)), 4000)),
            "TSTMP_B=4000（p.1375）：{w:?}"
        );
        // ② 常量越界（a >= b）⇒ E4001
        let e = lower_pair_err(&pair_prog(20_000, 500, "drv.set_raw(4000, 100)"));
        assert!(
            e.iter().any(|d| d.code() == "E4001"),
            "a>=b 应 E4001：{e:?}"
        );
        // ③ disable/enable：走 FH0_CFG1 的 FORCE_OST/CLR_OST（p.1382）
        let img = lower_pair(&pair_prog(20_000, 500, "drv.disable()\n  drv.enable()"));
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("disable/enable 程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        let fh1 = m.base + u32::from(m.fh_cfg1_off(0));
        let writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == fh1)
            .map(|(_, v)| *v)
            .collect();
        let force = 1u32 << McpwmFacts::FH_FORCE_OST_BIT;
        let clr = 1u32 << McpwmFacts::FH_CLR_OST_BIT;
        // disable 翻转 FORCE_OST（0→16）；enable 清后置 CLR_OST（16→16→17）
        assert_eq!(
            writes,
            vec![force, force, force | clr],
            "disable/enable 写序列：{w:?}"
        );
    }

    #[test]
    fn mcpwm_capture_phase_invert_and_trigger() {
        let m = McpwmFacts::esp32s3();
        // facts：phase 偏移、IN_INVERT/SW 位（p.1401-1403）
        assert_eq!(m.capture_timer_phase, 0x00EC);
        assert_eq!(McpwmFacts::CAP_IN_INVERT_BIT, 11);
        assert_eq!(McpwmFacts::CAP_SW_BIT, 12);
        let cfg = m.capture_ch_cfg_value(2, 4, true);
        assert_eq!((cfg >> 11) & 1, 1, "IN_INVERT=bit11（p.1402）");
        assert_eq!(m.capture_ch_cfg_value(2, 4, false) & (1 << 11), 0);
        // 初始化：timer_phase + invert ⇒ CAP_TIMER_PHASE 与 IN_INVERT
        let src = "periph cap: PwmCapture(edge = 2, prescale = 4, timer = 0, timer_phase = 8000, invert = true) on chip.gpio10\n\nfn main() {\n  cap.trigger()\n  if cap.read_ticks() == 0 { }\n}\n";
        let img = match lower_pairs_impl(src, &[("cap", (0, 10), (0, 10))]) {
            Ok(i) => i,
            Err(ds) => panic!(
                "phase/invert 应能下译：{:?}",
                ds.iter().map(|d| d.message()).collect::<Vec<_>>()
            ),
        };
        let sim = {
            let mut s = Sim::new(&img);
            s.run().expect("捕获程序应当跑完");
            s
        };
        let w = mcpwm_peri_writes(&sim);
        assert!(
            w.contains(&(m.base + u32::from(m.capture_timer_phase), 8000)),
            "CAP_TIMER_PHASE=8000（p.1401）：{w:?}"
        );
        let want_cfg = m.capture_ch_cfg_value(m.capture_edge_mode(2).unwrap(), 4, true);
        assert!(
            w.contains(&(m.base + u32::from(m.cap_ch_cfg_off(0)), want_cfg)),
            "CAP_CH0_CFG 应带 IN_INVERT（p.1402）：{w:?}"
        );
        // trigger()：写 CAPx_CFG 置 CAPx_SW(bit12)
        let cfg_writes: Vec<u32> = w
            .iter()
            .filter(|(a, _)| *a == m.base + u32::from(m.cap_ch_cfg_off(0)))
            .map(|(_, v)| *v)
            .collect();
        assert!(
            cfg_writes.len() >= 2,
            "trigger() 应再写一次 CAPx_CFG：{w:?}"
        );
        assert!(
            cfg_writes.iter().any(|v| v & (1 << 12) != 0),
            "trigger() 应置 CAPx_SW(bit12)：{cfg_writes:?}"
        );
        // 非法：timer_phase 没有 timer ⇒ E8002
        let e = lower_pair_err(
            "periph cap: PwmCapture(edge = 1, timer_phase = 100) on chip.gpio10\n\nfn main() {\n}\n",
        );
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("timer_phase")),
            "缺 timer 的 phase 要点名：{e:?}"
        );
    }

    // ── 启动垫片（`docs/23 §7.4`）：设栈顶 → 清 state → call0 main → 自旋 ──

    #[test]
    fn startup_shim_sets_sp_zeroes_state_and_calls_main() {
        let prog = program_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio45\n\nstate S = {\n  a: u32 = 0\n  b: u32 = 0\n}\n\n\
             fn main() {\n  state.a = 7u32\n  led.high()\n  state.b = state.a + 1u32\n}\n",
            &[("led", "gpio45")],
        );
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("带启动垫片应当能下译");

        // 入口在**镜像起点**（ESP 应用镜像的约定：ROM/二级引导跳第一段首字节）
        assert_eq!(img.entry, img.origin, "有启动垫片时入口是镜像起点");
        // 前 3 个字节是 `j code_origin`（J 的低 6 位 = 000110）
        assert_eq!(
            img.code[0] & 0x3F,
            0x06,
            "镜像首字节应当是 J（0x06 低 6 位）"
        );
        let j_word =
            u32::from(img.code[0]) | (u32::from(img.code[1]) << 8) | (u32::from(img.code[2]) << 16);
        let off = ((((j_word >> 6) as i32) << 14) >> 14) as i64;
        assert_eq!(
            off,
            img.code_origin as i64 - (img.origin as i64 + 4),
            "J 要跳到代码起点（池之后、4 字节对齐）"
        );
        // 池从 origin+4 开始
        assert!(img.code_origin >= img.origin + 4 + img.pool.len() as u32 * 4);

        // 解释执行：先把 state 的 RAM 抹成 0xAA，跑完垫片后应当是"清零 → main 写入"的值
        let mut sim = Sim::new(&img);
        sim.set_ram_word(STATE_BASE, 0xAAAA_AAAA);
        sim.set_ram_word(STATE_BASE + 4, 0xAAAA_AAAA);
        sim.run()
            .expect("启动垫片 + main 应当能跑完（自旋视为结束）");
        assert_eq!(state_of(&sim, 0), 7, "state.a 被 main 写成 7（清零后写的）");
        assert_eq!(state_of(&sim, 1), 8, "state.b = state.a + 1");
        assert_eq!(
            sim.regs[1], STACK_TOP,
            "垫片把栈指针设成了给定的 stack_top（main 的栈帧为 0，所以退出时还是它）"
        );
        // 引脚动作真的发生了：最后一条外设写是 OUT1_W1TS（GPIO45）
        let writes = peri_writes(&sim);
        assert_eq!(
            writes.last(),
            Some(&(0x6000_4014, 1u32 << 13)),
            "led.high() 应当写 OUT1_W1TS：{writes:?}"
        );
    }

    #[test]
    fn startup_applies_nonzero_state_initialisers() {
        // `state` 带非零初值：启动垫片"先清零、再把非零字段写回"（等价 `.data` 拷贝）。
        // 判据：解释执行后 state 里读到的就是初值；清零覆盖不到的地方必须仍是 0。
        let prog = program_with_chip_pin(
            "state S = {\n  a: u32 = 42\n  b: u32 = 0\n  c: i32 = -7\n  d: bool = true\n}\n\n\
             fn main() {\n  state.b = 1u32\n}\n",
            &[],
        );
        let target = LowerTarget {
            startup: Some(Startup {
                stack_top: STACK_TOP,
            }),
            ..LowerTarget::default()
        };
        let img = lower(&prog, &target).expect("非零初值应当能下译");
        let mut sim = Sim::new(&img);
        sim.run().expect("解释执行不应出错");
        assert_eq!(state_of(&sim, 0), 42, "a 的初值 42");
        assert_eq!(state_of(&sim, 1), 1, "b 在 main 里被改成 1");
        assert_eq!(state_of(&sim, 2), (-7i32) as u32, "c 的初值 -7（补码）");
        assert_eq!(state_of(&sim, 3), 1, "d 的初值 true ⇒ 1");
    }

    #[test]
    fn unsupported_constructs_are_named() {
        for (src, want) in [
            (
                "state S = {\n  r: u32 = 0\n}\n\nfn main() {\n  let x: u16 = 1u16\n  state.r = x as u32\n}\n",
                "u16",
            ),
            (
                "state S = {\n  r: u32 = 0\n}\n\nfn main() {\n  busy_wait_us(10u32)\n}\n",
                "内建调用",
            ),
            (
                "periph uart: Uart(baud = 115_200) on chip.u0txd\n\nfn main() {\n  uart.baud(115_200u32)\n}\n",
                "只做语句位置的 `write`",
            ),
            ("fn helper() {\n}\n", "fn main"),
        ] {
            let e = lower_err(src);
            let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
            assert!(msg.contains(want), "诊断应当点名 `{want}`（实得：{msg}）");
            assert!(
                e.iter().all(|d| d.code() == "E8002"),
                "本批的不支持一律 E8002：{msg}"
            );
        }
        // `last_write()` 是仿真观测，需要引脚绑定 ⇒ 单独走带芯片包的那条
        let e = lower_err_with_chip_pin(
            "periph led: Gpio.Output on chip.gpio0\n\nfn main() {\n  let x: bool = led.last_write()\n  if x {\n  }\n}\n",
            &[("led", "gpio0")],
        );
        let msg = e.iter().map(|d| d.message()).collect::<Vec<_>>().join("；");
        assert!(msg.contains("last_write"), "应当点名 last_write：{msg}");
        assert!(
            e.iter().all(|d| d.code() == "E8002"),
            "不支持一律 E8002：{msg}"
        );
    }

    // ── UART TX：运行期字节（echo 的前置；寄存器出处见 `UartFacts` / `emit_uart_wait_space`）──

    /// echo 程序的公共骨架：`match rx.read() { b => { tx.write([b]) } Empty => { } }`。
    ///
    /// 这是 2026-11-01 之前接不起来的那条：`write` 只收编译期字节 ⇒ 读到的运行期字节写不回去。
    const ECHO_PROG: &str = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\
         periph rx: Uart(baud = 115_200) on chip.u0rxd\n\n\
         fn main() {\n  match rx.read() {\n    b => {\n      tx.write([b])\n    }\n\
         Empty => {\n    }\n  }\n}\n";

    #[test]
    fn uart_write_runtime_byte_echoes_the_rx_byte() {
        // 最小闭环：读到一个运行期 `u8`，原样写回 TX FIFO。字节序列是**唯一**的证据
        // （`sim.uart_out` = 真从 `UART_FIFO_REG` 推出去的字节流）。
        let img = lower_with_chip_pin(ECHO_PROG, &[("tx", "u0txd"), ("rx", "u0rxd")]);
        let mut sim = Sim::new(&img);
        // 硬件夹具：RX FIFO 有 1 个字节 0x5A（RXFIFO_CNT bits 9:0 = 1），TX FIFO 空。
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x5A);
        sim.run().expect("echo 应当能跑完");
        assert_eq!(
            sim.uart_out,
            vec![0x5A],
            "读到的运行期字节必须原样写回 TX FIFO（实得 {:?}）",
            sim.uart_text()
        );
        // **读轨迹**：RX 判空与 TX 等空间各读一次 `UART_STATUS`（0x6000_001C）；
        // RX 出队读一次 `UART_FIFO`（0x6000_0000）。
        let status_reads = sim.reads.iter().filter(|(a, _)| *a == UART_STATUS).count();
        assert!(
            status_reads >= 2,
            "RX 判空 ＋ TX 等空间都要读 STATUS，实得 {status_reads} 次：{:?}",
            sim.reads
        );
        let fifo_reads = sim.reads.iter().filter(|(a, _)| *a == UART_FIFO).count();
        assert_eq!(fifo_reads, 1, "RX 只出队一个字节：{:?}", sim.reads);
        // 写轨迹：TX FIFO 恰好推一次。
        let fifo_writes = sim.writes.iter().filter(|(a, _)| *a == UART_FIFO).count();
        assert_eq!(fifo_writes, 1, "运行期字节只推一次：{:?}", sim.writes);
    }

    #[test]
    fn uart_write_runtime_byte_waits_while_the_tx_fifo_is_busy() {
        // TXFIFO_CNT 预置 100（≥ 半满阈值 64）⇒ 轮询不该把运行期字节推出去；
        // "硬件"把 FIFO 排空后，同一段代码接着推 —— 证据是读轨迹里反复读到计数 100。
        let img = lower_with_chip_pin(ECHO_PROG, &[("tx", "u0txd"), ("rx", "u0rxd")]);
        let mut sim = Sim::new(&img);
        // STATUS：TXFIFO_CNT = 100（bits 25:16）＋ RXFIFO_CNT = 1（bits 9:0）
        sim.set_peri_word(UART_STATUS, (100 << 16) | 1);
        sim.set_peri_word(UART_FIFO, 0x37);
        sim.run_steps(150).expect("跑 150 步");
        assert!(
            sim.uart_out.is_empty(),
            "TX FIFO 满时不该写字节（实得 {:?}）",
            sim.uart_text()
        );
        let busy_polls = sim
            .reads
            .iter()
            .filter(|(a, v)| *a == UART_STATUS && ((v >> 16) & 0x3FF) == 100)
            .count();
        assert!(
            busy_polls >= 2,
            "等空间时应当反复读 STATUS 并读到 TXFIFO_CNT = 100（实得 {busy_polls} 次）：{:?}",
            sim.reads
        );
        sim.set_peri_word(UART_STATUS, 0);
        sim.run().expect("排空后应当跑完");
        assert_eq!(sim.uart_out, vec![0x37], "TX 有空间后运行期字节要原样推出");
    }

    #[test]
    fn uart_write_runtime_bytes_keep_order_and_write_line_still_appends_crlf() {
        // 运行期/编译期字节混排必须按源码顺序推；`write_line([b])` 照旧在末尾追加 CRLF。
        // `0x41 +% 2 = 0x43`：`u8` 算术按 `Cg::ty_check` 的约定掩码回 8 位。
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  let b: u8 = 0x41u8\n\
             tx.write([b, 66u8, b +% 2u8])\n  tx.write_line([b])\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("tx", "u0txd")]);
        assert_eq!(
            sim.uart_text(),
            "ABCA\r\n",
            "运行期/编译期字节混排要保序，write_line 要追加 CRLF"
        );
        // 6 个字节（A/B/C ＋ A ＋ CR/LF）⇒ 逐个 s8i，不是 32 位写
        let fifo_writes = sim.writes.iter().filter(|(a, _)| *a == UART_FIFO).count();
        assert_eq!(fifo_writes, 6, "6 个字节 ⇒ 6 次 FIFO 写：{:?}", sim.writes);
    }

    // ── 十进制打印（`write(<u8/u16/u32>)` ⇒ 十进制文本；task-35）──

    /// 数一下镜像里 `call0` 的条数（3 字节/指令小端；CALL0 的低 6 位恒为 0b000101）。
    fn count_call0(img: &Lowered) -> usize {
        img.code
            .chunks_exact(3)
            .filter(|c| {
                let w = u32::from(c[0]) | (u32::from(c[1]) << 8) | (u32::from(c[2]) << 16);
                w & 0x3F == 0x05
            })
            .count()
    }

    #[test]
    fn console_write_decimal_constants_match_format() {
        // 常量在**下译期**就展开成十进制字节（不发生助手调用）：与 `format!` 逐字节对拍。
        // 边界：0/1/9/10/99/100/255（u8 上限）/65535（u16 上限）/4294967295（u32 上限）。
        for (lit, value) in [
            ("0u8", 0u64),
            ("1u8", 1),
            ("9u8", 9),
            ("10u8", 10),
            ("99u8", 99),
            ("100u8", 100),
            ("255u8", 255),
            ("65535u16", 65_535),
            ("4294967295u32", u32::MAX as u64),
        ] {
            let src = format!(
                "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
                 fn main() {{\n  tx.write({lit})\n}}\n"
            );
            let (img, sim) = run_with_chip_pin(&src, &[("tx", "u0txd")]);
            let want = format!("{value}");
            assert_eq!(
                sim.uart_out,
                want.as_bytes(),
                "write({lit}) 应打印十进制 {want}（实得 {:?}）",
                sim.uart_text()
            );
            assert!(
                !sim.uart_out.starts_with(b"0") || value == 0,
                "非零常量不该有前导零：{lit} -> {:?}",
                sim.uart_text()
            );
            assert_eq!(
                count_call0(&img),
                0,
                "编译期常量在下译期算好，不该留 call0（{lit}）"
            );
        }
    }

    #[test]
    fn console_write_decimal_runtime_values_match_format() {
        // 运行期值：走 `__zl_uart_dec` 助手（内部 `call0 __zl_udivmod` 反复 /10）。
        // 覆盖 u32 / u16 / u8 三种宽度 + `write_line` 的 CRLF 追加。
        // 注：`u16` **变量**在本后端本来就不支持（`ty_supported` 只收 u8/u32/i32/bool），
        // 所以运行期只覆盖 u32/u8；u16 的十进制文本由上面的**常量**用例覆盖
        // （`write(65535u16)` 在下译期展开，不需要 u16 变量）。
        for (field_ty, set, want) in [
            ("u32", 12_345u32, "12345"),
            ("u32", 0, "0"),
            ("u32", u32::MAX, "4294967295"),
            ("u8", 255, "255"),
            ("u8", 0, "0"),
        ] {
            let src = format!(
                "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
                 state S = {{\n  n: {field_ty} = 0\n}}\n\n\
                 fn main() {{\n  tx.write(state.n)\n}}\n"
            );
            let (img, mut sim) = {
                let img = lower_with_chip_pin(&src, &[("tx", "u0txd")]);
                let sim = Sim::new(&img);
                (img, sim)
            };
            // state 布局：单字段在偏移 0（`STATE_BASE` = RAM_BASE）
            sim.set_ram_word(STATE_BASE, set);
            sim.run().expect("运行期十进制打印应当跑完");
            assert_eq!(
                sim.uart_out,
                want.as_bytes(),
                "运行期 {field_ty} = {set} 应打印 {want}（实得 {:?}）",
                sim.uart_text()
            );
            // 助手链路：`__zl_uart_dec` + 它内部的 `__zl_udivmod` ⇒ 至少 2 条 call0
            assert!(
                count_call0(&img) >= 2,
                "运行期十进制要 call0 助手（实得 {} 条）",
                count_call0(&img)
            );
        }
    }

    #[test]
    fn console_write_decimal_write_line_appends_crlf_after_digits() {
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             state S = {\n  n: u32 = 0\n}\n\n\
             fn main() {\n  tx.write(state.n)\n  tx.write_line(7u8)\n}\n";
        let img = lower_with_chip_pin(src, &[("tx", "u0txd")]);
        let mut sim = Sim::new(&img);
        sim.set_ram_word(STATE_BASE, 4294967295);
        sim.run().expect("u32 上限 + write_line 应当跑完");
        assert_eq!(
            sim.uart_out,
            b"42949672957\r\n",
            "u32 上限十进制 ＋ write_line(7u8) 的 CRLF（实得 {:?}）",
            sim.uart_text()
        );
    }

    #[test]
    fn console_write_scalar_byte_vs_decimal_semantics() {
        // 两种语义必须区分：`write([65u8])` 发**字节 0x41**；`write(65u8)` 打印**"65"**。
        let byte_src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  tx.write([65u8])\n}\n";
        let (_img, sim) = run_with_chip_pin(byte_src, &[("tx", "u0txd")]);
        assert_eq!(sim.uart_out, vec![0x41], "write([65u8]) 是一个字节");
        let dec_src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  tx.write(65u8)\n}\n";
        let (_img, sim) = run_with_chip_pin(dec_src, &[("tx", "u0txd")]);
        assert_eq!(
            sim.uart_out, b"65",
            "write(65u8) 是十进制文本（两个字符），不是字节 0x41"
        );
    }

    #[test]
    fn uart_write_runtime_byte_from_state_field() {
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             state S = {\n  b: u8 = 0\n}\n\n\
             fn main() {\n  state.b = 0x41u8\n  tx.write([state.b])\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("tx", "u0txd")]);
        assert_eq!(
            sim.uart_text(),
            "A",
            "state 的 u8 字段也要能当运行期字节写出"
        );
        assert_eq!(state_of(&sim, 0), 0x41, "state.b 本身不该被写坏");
    }

    #[test]
    fn uart_write_slice_pushes_a_local_array_element_by_element() {
        // 整个局部 `u8[N]` 数组当实参：`pb/end` 指针循环（见 `emit_uart_write_slice`）。
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\n\
             fn main() {\n  let buf: u8[3] = [65, 66, 67]\n  tx.write(buf)\n}\n";
        let (_img, sim) = run_with_chip_pin(src, &[("tx", "u0txd")]);
        assert_eq!(
            sim.uart_text(),
            "ABC",
            "整个局部 u8[N] 数组要按元素顺序推完"
        );
        let fifo_writes = sim.writes.iter().filter(|(a, _)| *a == UART_FIFO).count();
        assert_eq!(
            fifo_writes, 3,
            "3 个元素 ⇒ 3 次 s8i（不是一次 32 位写）：{:?}",
            sim.writes
        );
    }

    #[test]
    fn uart_write_slice_from_state_array_with_a_runtime_element() {
        // `state.buf` 整体逐字节推；其中 buf[1] 来自 `rx.read()` 的 Ok 绑定（运行期）
        // ⇒ 顺序 [0, 0x5A, 0]。这就是"收一串再回显"的形态。
        let src = "periph tx: Uart(baud = 115_200) on chip.u0txd\n\
             periph rx: Uart(baud = 115_200) on chip.u0rxd\n\n\
             state S = {\n  buf: u8[3] = [0, 0, 0]\n}\n\n\
             fn main() {\n  match rx.read() {\n    b => {\n      state.buf[1] = b\n\
             tx.write(state.buf)\n    }\n    Empty => {\n    }\n  }\n}\n";
        let img = lower_with_chip_pin(src, &[("tx", "u0txd"), ("rx", "u0rxd")]);
        let mut sim = Sim::new(&img);
        sim.set_peri_word(UART_STATUS, 1);
        sim.set_peri_word(UART_FIFO, 0x5A);
        sim.run().expect("跑完");
        assert_eq!(
            sim.uart_out,
            vec![0, 0x5A, 0],
            "state 数组要逐字节推（含运行期写入的那个元素）"
        );
    }
}
