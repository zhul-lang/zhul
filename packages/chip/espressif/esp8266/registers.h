/* ESP8266EX（Xtensa LX106）的寄存器地址。
 *
 * **本批只登记有出处的地址**；没有出处的（中断向量、部分 SPI 寄存器）写成
 * `TODO(出处)`，不填默认值。
 *
 * 来源缩写（每一条都在 `chip.toml` 的 `[xtensa.reg]` 与 `SOURCE` §4 里带页码/行号）：
 *   TRM     ESP8266 Technical Reference v1.7，Appendix 1/3/4（PDF p.107/109/110）
 *   SOC     ESP8266 RTOS SDK `components/esp8266/include/esp8266/eagle_soc.h`
 *   UART    ESP8266 RTOS SDK `components/esp8266/include/esp8266/uart_register.h`
 *   TIMER   ESP8266 RTOS SDK `components/esp8266/include/esp8266/timer_register.h`
 *   ESPTOOL esptool v4.8.1 `targets/esp8266.py`
 *
 * 这些宏**不参与本批构建**（本批没有 C 后端；Xtensa 也不走 C）。它们是第二阶段
 * `zl-cgen-xtensa` 下译者要用的"芯片事实"的 C 形式，便于与 `chip.toml` 对照。
 */
#ifndef ZL_ESP8266_REGISTERS_H
#define ZL_ESP8266_REGISTERS_H

/* ── 存储窗口 ───────────────────────────────────────────────────────────── */
#define ZL_ESP8266_DRAM_BASE   0x3FFE8000u  /* SOC eagle_soc.h:213 */
#define ZL_ESP8266_DRAM_SIZE   0x00018000u  /* SOC eagle_soc.h:214（96 KiB） */
#define ZL_ESP8266_IRAM_BASE   0x40100000u  /* SOC eagle_soc.h:216 */
#define ZL_ESP8266_IRAM_SIZE   0x00008000u  /* Kconfig:113-116（SOC_IRAM_SIZE 缺省 0x8000） */
#define ZL_ESP8266_FLASH_BASE  0x40200000u  /* SOC eagle_soc.h:219；esptool loader.py:280 */
#define ZL_ESP8266_FLASH_SIZE  0x00100000u  /* SOC eagle_soc.h:220（1 MiB 映射窗） */
#define ZL_ESP8266_ROM_BASE    0x40000000u  /* SOC eagle_soc.h:228 */
#define ZL_ESP8266_ROM_SIZE    0x00010000u  /* SOC eagle_soc.h:229（64 KiB） */

/* ── GPIO（TRM Appendix 1，PDF p.107） ──────────────────────────────────── */
#define ZL_GPIO_BASE           0x60000300u  /* TRM PDF p.107：GPIO Base Address */
#define ZL_GPIO_OUT            (ZL_GPIO_BASE + 0x00u)
#define ZL_GPIO_OUT_W1TS       (ZL_GPIO_BASE + 0x04u)
#define ZL_GPIO_OUT_W1TC       (ZL_GPIO_BASE + 0x08u)
#define ZL_GPIO_ENABLE         (ZL_GPIO_BASE + 0x0Cu)
#define ZL_GPIO_ENABLE_W1TS    (ZL_GPIO_BASE + 0x10u)
#define ZL_GPIO_ENABLE_W1TC    (ZL_GPIO_BASE + 0x14u)
#define ZL_GPIO_IN             (ZL_GPIO_BASE + 0x18u)
#define ZL_GPIO_STATUS         (ZL_GPIO_BASE + 0x1Cu)
#define ZL_GPIO_STATUS_W1TS    (ZL_GPIO_BASE + 0x20u)
#define ZL_GPIO_STATUS_W1TC    (ZL_GPIO_BASE + 0x24u)

/* ── UART0（TRM Appendix 3，PDF p.109；基址 UART uart_register.h:24） ───── */
#define ZL_UART0_BASE          0x60000000u  /* UART uart_register.h:24 */
#define ZL_UART0_FIFO          (ZL_UART0_BASE + 0x00u)
#define ZL_UART0_INT_RAW       (ZL_UART0_BASE + 0x04u)
#define ZL_UART0_INT_ST        (ZL_UART0_BASE + 0x08u)
#define ZL_UART0_INT_ENA       (ZL_UART0_BASE + 0x0Cu)
#define ZL_UART0_INT_CLR       (ZL_UART0_BASE + 0x10u)
#define ZL_UART0_CLKDIV        (ZL_UART0_BASE + 0x14u)  /* esptool esp8266.py:31 同值 */
#define ZL_UART0_AUTOBAUD      (ZL_UART0_BASE + 0x18u)
#define ZL_UART0_STATUS        (ZL_UART0_BASE + 0x1Cu)
#define ZL_UART0_CONF0         (ZL_UART0_BASE + 0x20u)
#define ZL_UART0_CONF1         (ZL_UART0_BASE + 0x24u)

/* ── Timer / FRC（TRM Appendix 4，PDF p.110；基址 TIMER timer_register.h:27） */
#define ZL_TIMER_BASE          0x60000600u  /* TIMER timer_register.h:27 */
#define ZL_TIMER_FRC1_LOAD     (ZL_TIMER_BASE + 0x00u)
#define ZL_TIMER_FRC1_COUNT    (ZL_TIMER_BASE + 0x04u)
#define ZL_TIMER_FRC1_CTRL     (ZL_TIMER_BASE + 0x08u)
#define ZL_TIMER_FRC1_INT      (ZL_TIMER_BASE + 0x0Cu)
#define ZL_TIMER_FRC2_LOAD     (ZL_TIMER_BASE + 0x20u)
#define ZL_TIMER_FRC2_COUNT    (ZL_TIMER_BASE + 0x24u)
#define ZL_TIMER_FRC2_CTRL     (ZL_TIMER_BASE + 0x28u)
#define ZL_TIMER_FRC2_INT      (ZL_TIMER_BASE + 0x2Cu)
#define ZL_TIMER_FRC2_ALARM    (ZL_TIMER_BASE + 0x30u)

/* ── SPI（TRM Appendix 2，PDF p.108；基址 ESPTOOL esp8266.py:23） ────────── */
#define ZL_SPI_BASE            0x60000200u  /* ESPTOOL targets/esp8266.py:23 */
#define ZL_SPI_W0              (ZL_SPI_BASE + 0x40u)  /* ESPTOOL SPI_W0_OFFS */

/* ── DPORT（SOC eagle_soc.h:114） ───────────────────────────────────────── */
#define ZL_DPORT_BASE          0x3FF00000u

/* TODO(出处)：中断/异常向量表（LX106 的 VECBASE 是特殊寄存器，TRM 没有可直接引用的
 * 向量表；第二阶段从 Xtensa ISA 文档的 VECBASE 一节取，再写到这里）。 */
/* TODO(出处)：GPIO_PIN0..GPIO_PIN15 的驱动/中断配置位（TRM PDF p.107 有表，但第二阶段
 * 用到时再逐条抄，避免现在写错一个位）。 */

#endif /* ZL_ESP8266_REGISTERS_H */
