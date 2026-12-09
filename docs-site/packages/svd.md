---
title: 由 SVD 生成芯片包
description: zl svd 的用法、生成物、一致性回归，以及如何接入厂商 SVD
---

# 由 SVD 生成芯片包

手写寄存器映射是最容易出低级错误、又最难查的地方（偏移错一个字，读到的就是别的寄存器）。
zhul的做法：**寄存器映射与中断号由 SVD 生成，人只写引脚表与驱动行为**。

```console
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --license "ST SLA0044"
已生成 packages/chip/st/stm32f103c8t6/registers.h
已生成 packages/chip/st/stm32f103c8t6/interrupts.h
已生成 packages/chip/st/stm32f103c8t6/chip.toml
已生成 packages/chip/st/stm32f103c8t6/SOURCE
（9 个外设 / 2 条中断；引脚能力表与驱动实现是手写文件，不会被覆盖）
```

## 生成什么、不生成什么

| 文件 | 谁维护 | 内容 |
| --- | --- | --- |
| `registers.h` | **生成** | 外设结构体、基址、RCC 时钟使能位、端口编号 |
| `interrupts.h` | **生成** | 中断名 → 向量号、`ZL_IRQ_MAX`、`ZL_VECTOR_COUNT` |
| `chip.toml` | 生成 + 手写段保留 | 目标/CPU/内存/能力位由 SVD 得出；`[pin.*]`、`cpu_hz`、`max_sysclk_hz` 原样保留 |
| `SOURCE` | **生成** | SVD 文件名、来源、许可证 |
| `drivers.h`、`registers.c` | **手写** | 引脚描述符、驱动函数原型与实现 |

::: info 为什么引脚不在 SVD 里
SVD 描述**外设与寄存器**，不含"这颗封装有哪些引脚、哪个引脚能做什么"。
引脚能力来自数据手册，属于包作者的手写数据（也是"接错引脚是编译期错误"的基础）。
:::

## 生成器的几个实质细节

| 细节 | 做法 | 为什么 |
| --- | --- | --- |
| 偏移空隙 | 按偏移升序排字段，空隙补 `RESERVED<n>` | 结构体布局必须与真实寄存器一一对应 |
| `derivedFrom` | `GPIOB`/`GPIOC` 复用 `GPIOA` 的布局 | 同结构体、不同基址，避免复制粘贴出错 |
| 位域 → 宏 | `APB2ENR` 的 `IOPAEN` 字段 → `ZL_RCC_APB2EN_IOPA (1u << 2)` | 时钟使能位不用手抄 |
| 中断表 | `<interrupts>` → `ZL_IRQ_*` + 向量表规模 | 向量表落位只依赖这一个来源 |
| 不支持 | 非 32 位寄存器**报错**而不是猜 | 宁可失败，不要生成错的映射 |
| 确定性 | 同样输入必然产出同样字节 | `--check` 才有意义 |

## 一致性回归：`--check`

```console
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check
packages/chip/st/stm32f103c8t6：生成物与 SVD 一致
```

有人手改生成物：

```console
$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check
error[E9131]: registers.h 与 SVD 不一致（生成后手改过？）
error[E9131]: chip.toml 与 SVD 不一致（生成后手改过？）
```

许可证会从已有 `SOURCE` 读回，因此回归检查不必重复传 `--license`。
建议在 CI 里跑 `--check`（本仓库的门禁就是这么做的）。

## 接入厂商官方 SVD

1. 拿到官方 SVD（例如 ST 的 `STM32F103xx.svd`），放进 `packages/chip/<厂商>/<型号>/vendor/`；
2. 运行 `zl svd … -o packages/chip`（已存在的 `[pin.*]` 与手写段会保留）；
3. 检查 `git diff`：确认基址、中断号与手册一致；
4. 补齐**手写**部分：引脚能力表、`drivers.h` / `registers.c`；
5. 跑门禁：`zl svd … --check`、示例真机档构建、向量表逐槽核对。

::: warning 本仓库的 SVD 是"最小手写夹具"
`packages/chip/st/stm32f103c8t6/vendor/STM32F103xx.svd` 是**手写的最小寄存器子集**
（标签与结构与真实 SVD 一致，只保留本包用到的外设）。
接入真实芯片时把官方文件换进去重新生成即可——生成器不需要改动。
:::

## 生成的 C 长什么样

```c
/* registers.h（片段，勿手改） */
typedef struct {
  volatile uint32_t CRL, CRH, IDR, ODR,
                    BSRR, BRR, LCKR;
} zl_gpioa_t;

#define ZL_GPIOA ((zl_gpioa_t *)0x40010800u)
#define ZL_GPIOB ((zl_gpioa_t *)0x40010C00u)
#define ZL_RCC_APB2EN_IOPA (1u << 2)

typedef struct {
  volatile uint32_t CR1, CR2, SMCR, DIER,
                    SR, EGR, CCMR1, CCMR2,
                    CCER, CNT, PSC, ARR,
                    RESERVED1, CCR1, CCR2, CCR3,
                    CCR4;
} zl_tim2_t;
```

`RESERVED1` 就是 `ARR@0x2C` 与 `CCR1@0x34` 之间那个真实的空洞。

## 相关

- [芯片包](/packages/chip)
- [包、依赖与构建](/packages/)
- [包与构建系统（设计）§4](/design/07-包与构建系统)
