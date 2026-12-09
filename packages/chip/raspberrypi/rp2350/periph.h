/* periph.h —— RP2350 的 **I2C / SPI / ADC** 寄存器映射与引脚功能表（**手写**，本批新增）
 *
 * 为什么单独一份、而不并进 `registers.h`：`registers.h` 是
 * `tools/gen-rp-registers.py` 从入库 pico-sdk 原文**机械生成**的（顶上一行就写着"勿手改"），
 * 它只覆盖 GPIO / 计时器那几组。本文件是**手写事实**，所以每个常量后面都写着它出自
 * **入库原文的哪一份、哪一行**（`vendor/pico-sdk/hardware/regs/` 下那几份），以及
 * 数据手册的**章节号/页码**。两类事实分开、各自可复核：
 *
 *   · 寄存器偏移/位号  ⇒ 入库 pico-sdk 原文（逐行标注 `文件 L行号`，可用
 *     `crates/zl/tests/hal_rp.rs` 的「宏 ↔ 原文 `#define`」断言逐条复核）；
 *   · 引脚功能/时钟/语义 ⇒ Raspberry Pi 官方数据手册（章节号 + PDF 页码 + 表号）。
 *
 * 入库原文（**逐包各一份**，SHA-256/URL/ref 见本包 `SOURCE` §2.1）：
 *   vendor/pico-sdk/hardware/regs/i2c.h        DW_apb_i2c 寄存器表（v2.01）
 *   vendor/pico-sdk/hardware/regs/spi.h        PL022 (SSP) 寄存器表
 *   vendor/pico-sdk/hardware/regs/adc.h        ADC 寄存器表
 *   vendor/pico-sdk/hardware/regs/resets.h     外设复位位
 *   vendor/pico-sdk/hardware/regs/addressmap.h 外设基址
 *   vendor/pico-sdk/hardware/structs/io_bank0.h FUNCSEL 的取值（`gpio_function_rp2350` 枚举）
 *
 * 数据手册：`https://datasheets.raspberrypi.com/rp2040/rp2350-datasheet.pdf`
 * （SHA-256 `a638d6780da919162660691bfa02c6dcf7c2a0b6e9f18e2d7519c80b664a2e39`，整份 PDF）。
 * 下面写 `手册 §x.y（p.N）` 的地方，p.N 是**PDF 页码**（与页脚印刷页码差 1）——两者都写。
 */
#ifndef ZL_RP_PERIPH_H
#define ZL_RP_PERIPH_H

#include <stdint.h>

#include "registers.h" /* zl_reg32（本文件的宏要用到它；registers.h 有 include guard */

/* ── 寄存器读写入口（**夹具的唯一替换点**，与 `espressif/esp32c3` 的
 * `ZL_C3_RD32`/`ZL_C3_WR32` 同一做法）─────────────────────────────────────────
 *
 * `registers.h` 提供了 `ZL_RP_REG32(addr)`（可读可写的 lvalue 宏），本批新增的代码
 * 一律走下面这两个更明确的入口：
 *   · `ZL_RP_RD32(addr)` —— 一次 32 位读；
 *   · `ZL_RP_WR32(addr, …)` —— 一次 32 位写（**可变参**：值表达式里带逗号也不会被
 *     预处理器当成多个实参）。
 * 为什么要分开：宿主夹具（`crates/zl/tests/fixtures/hal_rp_fake.c`）要把**读**和**写**
 * 分别接到设备模型上（I2C 命令表、SPI 移位、ADC 启动、计时器计数都要"读/写那一点"上反应）。
 * 真机档它们就是**一次 volatile 访存**、零开销（见 `registers.h` 的 `zl_reg32` 定义）。
 *
 * 同一地址写成 `(addr)` 两次是刻意的：`rd32` 只做一次读，`wr32` 只做一次写 ——
 * 谁要是把 `wr32` 写成 `read-modify-write`，`&= ~mask` 那几处就会多出一次读，
 * 夹具里能立刻看出来。 */
#define ZL_RP_RD32(addr) (*(const zl_reg32 *)(uintptr_t)(addr))
#define ZL_RP_WR32(addr, ...) (*(zl_reg32 *)(uintptr_t)(addr) = (__VA_ARGS__))

/* ══ 一、外设基址（addressmap.h）════════════════════════════════════════════
 *
 * `I2C0_BASE/ I2C1_BASE / SPI0_BASE / SPI1_BASE / ADC_BASE` 逐个来自
 * vendor/pico-sdk/hardware/regs/addressmap.h：SPI0 L59、SPI1 L60、I2C0 L61、I2C1 L62、ADC L63。
 * 与数据手册 §12.4.7（p.971）的寄存器表一致：`The ADC registers start at a base address of 0x400a0000`。 */
#define ZL_RP_SPI0_BASE 0x40080000u  /* addressmap.h L59 */
#define ZL_RP_SPI1_BASE 0x40088000u  /* addressmap.h L60 */
#define ZL_RP_I2C0_BASE 0x40090000u  /* addressmap.h L61 */
#define ZL_RP_I2C1_BASE 0x40098000u  /* addressmap.h L62 */
#define ZL_RP_ADC_BASE 0x400A0000u   /* addressmap.h L63；手册 §12.4.7（p.971）也逐字写了这一句 */

/* 复位别名（写 1 到 SET 别名的某位 = 置位；写 1 到 CLR 别名 = 清位）：
 * addressmap.h L20-21 的 `REG_ALIAS_SET_BITS (_u(0x2) << _u(12))` /
 * `REG_ALIAS_CLR_BITS (_u(0x3) << _u(12))`。`registers.h` 里已有 CLR（GPIO 用），
 * 这里补 SET —— 本批的复位序列要**先置位再清位**（pico-sdk i2c_reset/i2c_unreset 同款）。 */
#define ZL_RP_RESETS_RESET_SET (ZL_RP_RESETS_BASE + 0x2000u + ZL_RP_RESETS_RESET) /* addressmap.h L20 */

/* 外设复位位（resets.h，逐行标注；位=1 表示"保持复位"） */
#define ZL_RP_RESETS_I2C0_BITS 0x00000010u /* resets.h L191 */
#define ZL_RP_RESETS_I2C1_BITS 0x00000020u /* resets.h L184 */
#define ZL_RP_RESETS_SPI0_BITS 0x00040000u /* resets.h L93 */
#define ZL_RP_RESETS_SPI1_BITS 0x00080000u /* resets.h L86 */
#define ZL_RP_RESETS_ADC_BITS 0x00000001u  /* resets.h L219 */

/* ══ 二、引脚功能选择（FUNCSEL）的值 ══════════════════════════════════════
 *
 * `IO_BANK0.GPIOx_CTRL.FUNCSEL`（`registers.h` 里的 `ZL_RP_GPIO_CTRL_FUNCSEL_*`）取什么值
 * 接哪个外设 —— 出处是 pico-sdk 的枚举 `gpio_function_rp2350`：
 *   vendor/pico-sdk/hardware/structs/io_bank0.h L32 `GPIO_FUNC_SPI = 1`
 *                                             L34 `GPIO_FUNC_I2C = 3`
 * （`GPIO_FUNC_SIO = 5` 在 L36，`registers.h` 的 `ZL_RP_GPIO_FUNC_SIO` 已用它。）
 * 数据手册 §9.11.2（外设寄存器 `IO_BANK0` 的 `FUNCSEL` 字段）同口径：1 = SPI、3 = I2C。 */
#define ZL_RP_GPIO_FUNC_SPI 1u /* structs/io_bank0.h L32 */
#define ZL_RP_GPIO_FUNC_I2C 3u /* structs/io_bank0.h L34 */

/* ══ 三、I2C（DW_apb_i2c v2.01）寄存器 ══════════════════════════════════════
 *
 * 偏移逐条来自 vendor/pico-sdk/hardware/regs/i2c.h（行号写在各行后面）。
 * 语义（哪些位能写、写 1 清、FIFO 深度、SCL 计数单位）来自数据手册 §12.2
 * （I2C，p.892 起）：§12.2 逐字"All clocks in the I2C controller are connected to clk_sys,
 * including ic_clk"⇒ 所有计数的单位是 **clk_sys 周期**。 */
#define ZL_RP_I2C_IC_CON 0x00000000u           /* i2c.h L100 */
#define ZL_RP_I2C_IC_TAR 0x00000004u           /* i2c.h L302 */
#define ZL_RP_I2C_IC_DATA_CMD 0x00000010u      /* i2c.h L398 */
#define ZL_RP_I2C_IC_FS_SCL_HCNT 0x0000001Cu   /* i2c.h L590 */
#define ZL_RP_I2C_IC_FS_SCL_LCNT 0x00000020u   /* i2c.h L622 */
#define ZL_RP_I2C_IC_INTR_MASK 0x00000030u     /* i2c.h L866 */
#define ZL_RP_I2C_IC_RAW_INTR_STAT 0x00000034u /* i2c.h L1069 */
#define ZL_RP_I2C_IC_RX_TL 0x00000038u         /* i2c.h L1355 */
#define ZL_RP_I2C_IC_TX_TL 0x0000003Cu         /* i2c.h L1378 */
#define ZL_RP_I2C_IC_CLR_INTR 0x00000040u      /* i2c.h L1401 */
#define ZL_RP_I2C_IC_CLR_TX_ABRT 0x00000054u   /* i2c.h L1489 */
#define ZL_RP_I2C_IC_CLR_STOP_DET 0x00000060u  /* i2c.h L1549 */
#define ZL_RP_I2C_IC_CLR_START_DET 0x00000064u /* i2c.h L1566 */
#define ZL_RP_I2C_IC_ENABLE 0x0000006Cu        /* i2c.h L1600 */
#define ZL_RP_I2C_IC_STATUS 0x00000070u        /* i2c.h L1696 */
#define ZL_RP_I2C_IC_TXFLR 0x00000074u         /* i2c.h L1817 */
#define ZL_RP_I2C_IC_RXFLR 0x00000078u         /* i2c.h L1840 */
#define ZL_RP_I2C_IC_SDA_HOLD 0x0000007Cu      /* i2c.h L1878 */
#define ZL_RP_I2C_IC_TX_ABRT_SOURCE 0x00000080u /* i2c.h L1920 */
#define ZL_RP_I2C_IC_DMA_CR 0x00000088u        /* i2c.h L2310 */
#define ZL_RP_I2C_IC_FS_SPKLEN 0x000000A0u     /* i2c.h L2566 */

/* IC_CON 的位（i2c.h） */
#define ZL_RP_I2C_CON_MASTER_MODE_LSB 0u    /* i2c.h L284 */
#define ZL_RP_I2C_CON_SPEED_LSB 1u          /* i2c.h L268 */
#define ZL_RP_I2C_CON_SPEED_FAST 0x2u       /* i2c.h L271（`I2C_IC_CON_SPEED_VALUE_FAST`）*/
#define ZL_RP_I2C_CON_RESTART_EN_LSB 5u     /* i2c.h L206 */
#define ZL_RP_I2C_CON_SLAVE_DISABLE_LSB 6u  /* i2c.h L180 */
#define ZL_RP_I2C_CON_TX_EMPTY_CTRL_LSB 8u  /* i2c.h L139 */

/* IC_DATA_CMD 的位（i2c.h）：DAT[7:0] / CMD[8]（1 = 读）/ STOP[9] / RESTART[10] */
#define ZL_RP_I2C_DATA_CMD_DAT_BITS 0x000000FFu /* i2c.h L522 */
#define ZL_RP_I2C_DATA_CMD_CMD_LSB 8u           /* i2c.h L508 */
#define ZL_RP_I2C_DATA_CMD_STOP_LSB 9u          /* i2c.h L477 */
#define ZL_RP_I2C_DATA_CMD_RESTART_LSB 10u      /* i2c.h L453 */

/* IC_ENABLE / IC_STATUS 的位（i2c.h） */
#define ZL_RP_I2C_ENABLE_ENABLE_LSB 0u  /* i2c.h L1679 */
#define ZL_RP_I2C_STATUS_ACTIVITY_LSB 0u    /* i2c.h L1804 */
#define ZL_RP_I2C_STATUS_TFNF_LSB 1u        /* i2c.h L1792 */
#define ZL_RP_I2C_STATUS_TFE_LSB 2u         /* i2c.h L1777 */
#define ZL_RP_I2C_STATUS_RFNE_LSB 3u        /* i2c.h L1761 */
#define ZL_RP_I2C_STATUS_MST_ACTIVITY_LSB 5u /* i2c.h L1730 */

/* IC_RAW_INTR_STAT 的位（i2c.h）：本包只轮询两个"事件"位 */
#define ZL_RP_I2C_RAW_START_DET_LSB 10u /* i2c.h L1125 */
#define ZL_RP_I2C_RAW_STOP_DET_LSB 9u   /* i2c.h L1154 */
#define ZL_RP_I2C_RAW_RX_OVER_LSB 1u    /* i2c.h L1330 */

/* IC_TX_ABRT_SOURCE 的位（i2c.h）：传输为什么被中止 */
#define ZL_RP_I2C_ABRT_7B_ADDR_NOACK_LSB 0u /* i2c.h L2259 */
#define ZL_RP_I2C_ABRT_TXDATA_NOACK_LSB 3u  /* i2c.h L2206 */
#define ZL_RP_I2C_ABRT_MASTER_DIS_LSB 11u   /* i2c.h L2049 */
#define ZL_RP_I2C_ABRT_ARB_LOST_LSB 12u     /* i2c.h L2031（`ARB_LOST`）*/

/* IC_FS_SPKLEN 的复位值（i2c.h L2568 `I2C_IC_FS_SPKLEN_RESET _u(0x00000007)`）——
 * 本包按 pico-sdk `i2c_set_baudrate()` 的口径**显式重算**它（见 drivers.h 的
 * `zl_rp_i2c_counts`），不从复位值继承。 */
#define ZL_RP_I2C_FS_SPKLEN_RESET 0x07u /* i2c.h L2568 */

/* DMA_CR 的两位（i2c.h L2322/L2335）：pico-sdk 无条件置位（"harmless if DMA isn't listening"）*/
#define ZL_RP_I2C_DMA_CR_TDMAE_LSB 1u /* i2c.h L2322 */
#define ZL_RP_I2C_DMA_CR_RDMAE_LSB 0u /* i2c.h L2335 */

/* FIFO 深度（**手册 §4.3.1 Features（p.440）**：「16-element transmit buffer」「16-element
 * receive buffer」）⇒ 读命令最多预装 15 个未取回的结果，否则 16 深 RX FIFO 会溢出
 * （溢出置 `RAW_INTR_STAT.RX_OVER`，本包映射成具名 `overrun`）。 */
#define ZL_RP_I2C_FIFO_DEPTH 16u /* 手册 §4.3.1（p.440） */

/* ══ 四、SPI（PL022 / SSP）寄存器 ══════════════════════════════════════════
 *
 * 偏移逐条来自 vendor/pico-sdk/hardware/regs/spi.h。语义来自数据手册 §12.3（SPI，p.943 起）
 * 与 PL022 的寄存器名（同一章 §4.4.6 的寄存器表）。 */
#define ZL_RP_SPI_SSPCR0 0x00000000u  /* spi.h L18 */
#define ZL_RP_SPI_SSPCR1 0x00000004u  /* spi.h L77 */
#define ZL_RP_SPI_SSPDR 0x00000008u   /* spi.h L129 */
#define ZL_RP_SPI_SSPSR 0x0000000Cu   /* spi.h L147 */
#define ZL_RP_SPI_SSPCPSR 0x00000010u /* spi.h L199 */
#define ZL_RP_SPI_SSPDMACR 0x00000024u /* spi.h L368 */

/* SSPCR0：DSS（数据位宽）/ FRF（帧格式）/ SPO（CPOL）/ SPH（CPHA）/ SCR（后分频） */
#define ZL_RP_SPI_CR0_DSS_LSB 0u   /* spi.h L72 */
#define ZL_RP_SPI_CR0_DSS_8BIT 7u  /* spi.h L63-68 逐字：`0111 8-bit data` */
#define ZL_RP_SPI_CR0_FRF_LSB 4u   /* spi.h L59 */
#define ZL_RP_SPI_CR0_SPO_LSB 6u   /* spi.h L49 */
#define ZL_RP_SPI_CR0_SPH_LSB 7u   /* spi.h L40 */
#define ZL_RP_SPI_CR0_SCR_LSB 8u   /* spi.h L31 */
#define ZL_RP_SPI_CR0_SCR_BITS 0x0000FF00u /* spi.h L29 */

/* SSPCR1：SSE（使能）/ MS（1 = 主机）/ SOD（从机输出禁止）/ LBM（回环） */
#define ZL_RP_SPI_CR1_LBM_LSB 0u /* spi.h L124 */
#define ZL_RP_SPI_CR1_SSE_LSB 1u /* spi.h L114 */
#define ZL_RP_SPI_CR1_MS_LSB 2u  /* spi.h L105 */
#define ZL_RP_SPI_CR1_SOD_LSB 3u /* spi.h L95 */

/* SSPSR：TFE（发送 FIFO 空）/ TNF（发送 FIFO 不满）/ RNE（接收 FIFO 非空）/
 * RFF（接收 FIFO 满）/ BSY（移位器忙） */
#define ZL_RP_SPI_SR_TFE_LSB 0u /* spi.h L194 */
#define ZL_RP_SPI_SR_TNF_LSB 1u /* spi.h L185 */
#define ZL_RP_SPI_SR_RNE_LSB 2u /* spi.h L176 */
#define ZL_RP_SPI_SR_RFF_LSB 3u /* spi.h L167 */
#define ZL_RP_SPI_SR_BSY_LSB 4u /* spi.h L158 */

/* SSPCPSR：CPSDVSR（**偶数** 2..254；手册 §4.4 的 `CPSDVSR` 字段说明）
 * SSPDMACR：本包**不碰**（不用 DMA；pico-sdk 无条件置两位，本包不置 —— 理由见 registers.c） */
#define ZL_RP_SPI_CPSR_CPSDVSR_LSB 0u    /* spi.h L210 */
#define ZL_RP_SPI_CPSR_CPSDVSR_BITS 0xFFu /* spi.h L208 */

/* SSPDR 的数据宽度：8 位模式只用低字节（spi.h L142 `DATA_LSB = 0`，
 * L140 `DATA_BITS = 0x0000ffff` —— PL022 的 DR 是 16 位宽，8 位模式下只用 [7:0]） */
#define ZL_RP_SPI_DR_DATA_LSB 0u /* spi.h L142 */

/* ══ 五、ADC 寄存器 ═══════════════════════════════════════════════════════
 *
 * 偏移逐条来自 vendor/pico-sdk/hardware/regs/adc.h。语义来自数据手册 §12.4（p.963 起）：
 * §12.4.3.1 单次转换（写 1 到 CS.START_ONCE、96 个 clk_adc 后 READY 抬起来、结果在 RESULT）、
 * §12.4.7 的寄存器表（p.971 逐字：`0x000 CS`、`0x004 RESULT`、`0x010 DIV`）。 */
#define ZL_RP_ADC_CS 0x00000000u     /* adc.h L19；手册 §12.4.7（p.971）*/
#define ZL_RP_ADC_RESULT 0x00000004u /* adc.h L114；手册 §12.4.7（p.971）*/
#define ZL_RP_ADC_DIV 0x00000010u    /* adc.h L235；手册 §12.4.7（p.971）*/

#define ZL_RP_ADC_CS_EN_LSB 0u         /* adc.h L109（手册 §12.4.7 的 CS 位表：bit0 EN）*/
#define ZL_RP_ADC_CS_TS_EN_LSB 1u      /* adc.h L100（bit1 TS_EN）*/
#define ZL_RP_ADC_CS_START_ONCE_LSB 2u /* adc.h L92（bit2 START_ONCE）*/
#define ZL_RP_ADC_CS_START_MANY_LSB 3u /* adc.h L83（bit3 START_MANY）*/
#define ZL_RP_ADC_CS_READY_LSB 8u      /* adc.h L74（bit8 READY）*/
#define ZL_RP_ADC_CS_ERR_LSB 9u        /* adc.h L64（bit9 ERR）*/
#define ZL_RP_ADC_CS_AINSEL_LSB 12u    /* adc.h L46（bits15:12 AINSEL —— **RP2350 是 4 位**，QFN-80 有 8 个外部通道）*/
#define ZL_RP_ADC_CS_AINSEL_BITS 0x0000F000u /* adc.h L44 */
/* RESULT 的位：bits 11:0（adc.h 的 `ADC_RESULT_RESULT_BITS` = 0x00000fff；
 * 手册 §4.9.6 的 RESULT 表逐字「11:0 Result of most recent ADC conversion」）*/
#define ZL_RP_ADC_RESULT_BITS 0x00000FFFu

/* 通道号（**手册 §12.4.3.1（p.967）**逐字：「On QFN-60, there are 4 external inputs, with an
 * AINSEL value of 0 -> 3 mapping to the ADC input on GPIO26 -> GPIO29. Set AINSEL to 4 to
 * select the internal temperature sensor.」）
 * ⇒ **本包只做 QFN-60（RP2350A）的那 4 个脚**：GPIO26..29 = AINSEL 0..3；温度传感器（4）
 * 不是引脚，本包不把它当引脚暴露；QFN-80（RP2350B）的 GPIO40..47 / AINSEL 0..7 / 温度 = 8
 * **没有**声明 —— 那是另一个封装的事实，见 SOURCE §4 的点名缺口。 */
#define ZL_RP_ADC_CH_BASE_GPIO 26u /* 手册 §12.4.3.1（p.967）*/
#define ZL_RP_ADC_CH_COUNT 4u      /* AINSEL 0..3（手册 §12.4 的 Features 也写 "Four inputs … GPIO[29:26]"）*/
#define ZL_RP_ADC_CH_TEMP 4u       /* 手册 §12.4.6（p.969）：温度传感器 = AINSEL 4（QFN-60）*/

/* ADC 满量程除数：**2^12 = 4096**。
 * 出处（可复核）：手册 §12.4.6（p.971）的 Note 逐字给出一个例子 ——
 * 「If the ADC returns a value of 891 this would correspond to a temperature of 20.1°C …
 *   if the reference voltage is 1% lower than 3.3V」；把 891 按 `V = code × 3.3 / 4096`
 * 换算得 0.71796 V，代入同一页给的 `T = 27 - (V - 0.706)/0.001721` 得 20.05 ≈ 20.1 °C ✓；
 * 用 4095 会得 19.95 °C ✗。所以除数取 4096（12 位转换器的满量程码是 4095、但换算的
 * 分母是 4096 —— 与 §12.4.6 自己的例子一致）。**参考电压不是芯片事实**：
 * 手册 §12.4 的注写着「The maximum ADC input voltage is determined by the digital IO supply
 * voltage (IOVDD), not the ADC supply voltage (ADC_AVDD)」⇒ 换算必须由调用方传 vref_mV。 */
#define ZL_RP_ADC_FULL_SCALE 4096u

/* ══ 六、GPIO 功能表（**逐脚**，I2C/SPI 两列）══════════════════════════════
 *
 * 出处：**RP2350 数据手册 §1.2.3 Table 3「General Purpose Input/Output (GPIO) Bank 0
 * Functions」**，PDF p.12–13（页脚印刷页码 12–13），行 = GPIO0..GPIO29，
 * 列 = F1（SPI）/ F2（UART）/ F3（I2C，本包用这一列）/ F4（PWM）/ F5（SIO）…（RP2350 的 F0 是 HSTX）
 *
 * ⚠ 这张表**不能**用"相邻脚自动成立"去推：I2C 的 SDA 在**偶数**脚、SCL 在**奇数**脚
 * （GPIO0 = I2C0 SDA、GPIO1 = I2C0 SCL、GPIO2 = I2C1 SDA、GPIO3 = I2C1 SCL …），
 * 所以语言层"传 SCL ⇒ SDA = SCL+1"这条 **ESP32-C3 的约定在 RP 上不成立**
 * （SCL+1 会跨到**另一个** I2C 实例上，物理上不可能是同一条总线）。
 * 本包保留"语言层只写一个脚、且这个脚是 SCL"（这是 `zl_i2c_*_pin` 的签名语义），
 * 但把推导方向按**本芯片的功能表**改成 SDA = SCL−1，并**逐脚核对**；不成立的组合点名停机。
 * 逐条推导与反例见 `registers.c` 的 `zl_rp_i2c_pins` / `zl_rp_spi_pins` 与
 * `docs/17` 的 RP 一节。
 *
 * 编码（每项一个字节，逐脚照表抄，**不是**推导公式）：
 *   SPI 列：0 = 该脚 F1 不是 SPI；其余见下 enum（1..8）
 *   I2C 列：0 = I2C0 SDA、1 = I2C0 SCL、2 = I2C1 SDA、3 = I2C1 SCL
 *   （数据手册 Table 3 的 I2C 列只有这四种取值；GPIO30..47 只在 QFN-80 的 RP2350B 上存在，本包的引脚表只到 GPIO29。） */
enum {
  ZL_RP_SPI_FN_NONE = 0,
  ZL_RP_SPI_FN0_RX = 1,  /* SPI0 RX  = MISO */
  ZL_RP_SPI_FN0_CS = 2,  /* SPI0 CSn */
  ZL_RP_SPI_FN0_SCK = 3, /* SPI0 SCK */
  ZL_RP_SPI_FN0_TX = 4,  /* SPI0 TX  = MOSI */
  ZL_RP_SPI_FN1_RX = 5,  /* SPI1 RX  = MISO */
  ZL_RP_SPI_FN1_CS = 6,  /* SPI1 CSn */
  ZL_RP_SPI_FN1_SCK = 7, /* SPI1 SCK */
  ZL_RP_SPI_FN1_TX = 8   /* SPI1 TX  = MOSI */
};
enum {
  ZL_RP_I2C_FN0_SDA = 0,
  ZL_RP_I2C_FN0_SCL = 1,
  ZL_RP_I2C_FN1_SDA = 2,
  ZL_RP_I2C_FN1_SCL = 3
};

#endif /* ZL_RP_PERIPH_H */
