---
title: 芯片包
description: STM32F103C8T6 芯片包的结构、引脚能力、寄存器映射与中断表
---

# 芯片包

芯片包回答"这颗芯片有什么"：引脚、能力、寄存器、中断、内存、驱动实现。
**它是纯数据，不含业务逻辑**，因此可以按芯片复用。

本仓库的参考实现：`packages/chip/st/stm32f103c8t6/`。

## 目录结构

```
packages/chip/st/stm32f103c8t6/
├── chip.toml        【生成 + 手写段】芯片数据（内存、主频上限、引脚能力表）
├── registers.h      【生成】外设结构体、基址、RCC 时钟使能位、端口编号
├── interrupts.h     【生成】中断名 → 向量号、向量表规模
├── SOURCE           【生成】SVD 文件名、来源、许可证
├── drivers.h        【手写】引脚描述符、驱动函数原型
├── registers.c      【手写】驱动实现（初始化序列、单次写、超时保护）
└── vendor/
    └── STM32F103xx.svd   SVD 输入（生成物的唯一来源）
```

::: tip 生成 vs 手写的界限
SVD 描述的是**寄存器映射**，不含封装引脚与驱动行为。
所以 `zl svd` 只产出"映射"（`registers.h` / `interrupts.h` / `chip.toml` 的芯片段），
引脚表与驱动实现保持手写，生成器**不会覆盖**它们。
:::

## `chip.toml`

```toml
[chip]
name = "st/stm32f103c8t6"
target = "thumbv7m-none-eabi"
cpu = "cortex-m3"
flash_origin = 0x08000000
flash_len = 65536
ram_origin = 0x20000000
ram_len = 20480
has_thumb2 = true
has_hw_divide = true
has_fpu = false
has_bitband = true
cpu_hz = 72000000          # 手写：SVD 不含主频
max_sysclk_hz = 72000000   # 手写：时钟校验用

[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output", "Gpio.Input", "Gpio.InputPullUp", "Gpio.Exti"]
```

| 字段 | 来源 | 说明 |
| --- | --- | --- |
| `target` / `cpu` / `flash_*` / `ram_*` / `has_*` | 生成（SVD） | 目标三元组、内存布局、能力位 |
| `cpu_hz` / `max_sysclk_hz` | 手写 | 主频与上限；板级包声明实际值，超限报 `E9104` |
| `[pin.*]` | 手写 | 引脚能力表（SVD 不含封装引脚） |
| `backend`（可选） | 手写 | 该芯片推荐的默认后端 |

## 引脚能力

| 能力 | 含义 |
| --- | --- |
| `Gpio.Output` / `Gpio.Input` / `Gpio.InputPullUp` / `Gpio.OpenDrain` | 数字 IO |
| `Gpio.Exti` | 可作外部中断源 |
| `Adc` | 模拟输入通道 |
| `Pwm` | 定时器输出通道 |
| `Uart.Tx` / `Uart.Rx` | 串口 |
| `I2c.Sda` / `I2c.Scl`、`Spi.*` | 其它总线（能力位已预留） |

绑定检查：能力不符 → `E9010`（附该引脚可用能力）；同引脚重复绑定 → `E9011`。

## 寄存器映射（生成）

```c
/* packages/chip/st/stm32f103c8t6/registers.h（片段，勿手改） */
typedef struct {
  volatile uint32_t CRL, CRH, IDR, ODR,
                    BSRR, BRR, LCKR;
} zl_gpioa_t;
#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_RCC_APB2EN_IOPA (1u << 2)
```

| 特性 | 说明 |
| --- | --- |
| 结构体布局 | 寄存器按偏移升序；中间空隙补 `RESERVED<n>`，与真实寄存器一致 |
| `derivedFrom` | `GPIOB`/`GPIOC` 复用 `GPIOA` 的布局（同结构体、不同基址） |
| 位域 | `RCC.APB2ENR` 的字段生成 `ZL_RCC_APB2EN_*` 宏 |
| 位宽 | 目前只支持 32 位寄存器（其它位宽在生成时报错，不静默） |

## 中断

`interrupts.h` 给出中断名与向量号：

```c
#define ZL_IRQ_EXTI0 6
#define ZL_IRQ_TIM2 28
#define ZL_IRQ_MAX 28
#define ZL_VECTOR_COUNT 45
```

启动文件的向量表**用这些宏落位**：

```c
__attribute__((section(".isr_vector"), used)) const void *const
    __Vectors[ZL_VECTOR_COUNT] = {
        [0] = (const void *)&_estack,
        [1] = Reset_Handler,
        [2 ... ZL_VECTOR_COUNT - 1] = Default_Handler,   /* 兜底 */
        [15] = SysTick_Handler,
        [16 + ZL_IRQ_EXTI0] = EXTI0_IRQHandler,
        [16 + ZL_IRQ_TIM2] = TIM2_IRQHandler,
};
```

因此**"向量表与芯片手册不一致"这类错误不存在**：中断号只有 SVD 一个来源。
回归测试会逐槽核对处理函数地址。

## 驱动实现（手写）

`registers.c` 负责"怎么操作寄存器"：初始化序列、单次置位/清位、超时保护。

| 约定 | 说明 |
| --- | --- |
| 输出用**单次置位/清位**（BSRR/BRR） | 不做 read-modify-write，天然消除中断竞争 |
| 每句柄记录 `zl_kind_flags[]` | 初始化只碰自己用到的引脚，不会误配别人的引脚 |
| 时钟等待带超时 | HSE/PLL 起振失败进入 `zl_panic`，不静默继续 |
| 只用 32 位算术 | 真机档是 `-nostdlib`，64 位除法会引入未定义的 `__aeabi_*` |

## 接入新芯片并贡献给社区

zhul 已内置 **21 个官方芯片包** 与 **1,483 个社区芯片包**（覆盖 ST、NXP、Nordic、TI、Renesas、Infineon、Silicon Labs、Espressif、WCH、GigaDevice、ArteryTek 等 16 家厂商），同时 **Nordic nRF52/53、NXP i.MX RT、Renesas RA、TI MSPM0/MSP430、STM8、PIC、RL78、ESP32 (LX6) 及 RISC-V 原生后端** 均在持续推进中。完整进展见 [架构与能力矩阵](/reference/capabilities)。欢迎开发者认领并提交 PR：

| 方式 | 适用 | 做法 |
| --- | --- | --- |
| 官方有 SVD | **推荐** | `zl svd 官方.svd --name <厂商>/<型号> -o packages/chip` 自动生成寄存器与中断表，再补齐 `[pin.*]` 引脚能力与驱动 |
| 没有 SVD | 8 位/小芯片 | 使用 `zl pkg init <厂商>/<型号> --kind chip` 生成合规骨架后手写寄存器与驱动 |

提交前运行校验并附上最小可编译示例即可提 PR：

```console
$ zl pkg check packages/chip/<厂商>/<型号>
$ zl svd vendor/<芯片>.svd --name <厂商>/<型号> -o packages/chip --check
```

## 相关

- [由 SVD 生成芯片包](/packages/svd)
- [板级包](/packages/board)
