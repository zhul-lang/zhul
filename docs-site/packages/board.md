---
title: 板级包
description: 板子的接线事实（时钟树、引脚绑定）与换板流程
---

# 板级包

板级包回答"这块板子怎么接的"：晶振多少、目标主频多少、板载 LED 在哪个引脚、
按键是上拉还是下拉。**业务代码只引用板级包导出的名字**，因此换板子不碰业务逻辑。

本仓库的参考实现：`packages/board/zhul/bluepill/`。

## 目录结构

```
packages/board/zhul/bluepill/
├── zl.toml          # 依赖芯片包 + [clock] 时钟树声明
└── src/
    └── lib.zl       # pub periph / pub pin 导出
```

## 时钟树写在板级包

```toml
# packages/board/zhul/bluepill/zl.toml
[package]
name = "zhul/bluepill"
version = "0.1.0"

[dependencies]
"st/stm32f103c8t6" = { path = "../../../chip/st/stm32f103c8t6" }

[clock]
hse_hz    = 8_000_000     # 板载晶振
sysclk_hz = 72_000_000    # 目标主频（HSE × 9）
```

`zl build` 会据此**计算并校验**，然后把参数交给代码生成：

| 检查 | 结果 |
| --- | --- |
| `sysclk_hz > chip.max_sysclk_hz` | `E9104`（附芯片上限） |
| PLL 倍频是否可达（整数、范围内） | 不可达报错，并给出可选倍频 |
| Flash 等待周期 | 按主频自动推导（≤24MHz→0、≤48MHz→1、否则 2） |
| 时钟初始化代码是否真的生成 | 构建期检查 `.text.zl_clock_init > 32 字节`（防止宏没注入导致空实现） |

::: tip 为什么要检查"时钟初始化非空"
早期版本把时钟宏只注入了 `main.c`，其它编译单元里 `#ifdef` 把整段初始化编成了空，
结果是"编译通过、跑起来主频不对"——这类 bug 极难查。
现在构建期会检查该函数确实有实体代码。
:::

## 引脚绑定导出

```zl
// packages/board/zhul/bluepill/src/lib.zl
import "st/stm32f103c8t6" as chip

// `pub periph` 暴露**已绑定的实例**：业务代码直接用
pub periph led1: Gpio.Output(active_low = true) on chip.pc13   // 板载 LED：阴极接引脚
pub periph led2: Gpio.Output      on chip.pb12
pub periph led3: Gpio.Output      on chip.pb13
pub periph led4: Gpio.Output      on chip.pb0
pub periph btn1: Gpio.InputPullUp on chip.pa0
pub periph pwm1: Pwm              on chip.pa1
pub periph ldr1: Adc              on chip.pa6
pub periph usart1: Uart           on chip.pa9

// `pub pin` 显式导出引脚能力（便捷赋值：当前实现尚未接通，见下）
pub pin    pa5 = Gpio.Output
```

| 导出 | 业务代码怎么用 |
| --- | --- |
| `pub periph led1: Gpio.Output on chip.pc13` | `periph led: Gpio.Output on board.led1` |
| `pub pin pa5 = Gpio.Output` | 设计上允许 `board.pa5 = true`；**当前实现报错**（见 [外设与引脚绑定](/language/peripherals#pub-pin-引脚能力导出-当前状态)） |

注意板级包里的绑定目标是**芯片包**（`on chip.pc13`），
业务代码里的绑定目标是**板级包**（`on board.led1`）——两层各自只知道自己那一层。

## 业务代码怎么用

```zl
import "zhul/bluepill" as board

// 板载 LED 是低电平点亮 → 这里必须写 active_low = true
periph led: Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun: AnalogIn on board.ldr1

state S = { lux: u16 = 0 }

every 100ms {
  state.lux = sun.read()
  led.set(state.lux < 100u16)
  lamp.set(50u8)
}
```

::: warning 极性属于板级事实，不要靠"取反"绕过
板载 LED 阴极接引脚（低电平点亮）是**板的接线**，所以写 `active_low = true`，
而不是在业务代码里到处写 `led.set(not want)`。
后者一旦换板子就会全部反相——这正是把极性放进板级包的收益。
:::

## 换板子要改什么

| 改动 | 位置 |
| --- | --- |
| 换晶振 / 目标主频 | 板级包 `zl.toml` 的 `[clock]` |
| 换引脚（LED 从 PC13 改到 PB0） | 板级包 `src/lib.zl` 的绑定行 |
| 换 LED 极性 | 板级包绑定行里的 `active_low = true` |
| 换芯片型号 | 板级包依赖 + 芯片包 |
| **业务逻辑** | **不用改** |

## 新增一块板

1. 复制 `packages/board/<命名空间>/<板名>/`；
2. 改 `zl.toml` 的依赖（指向对应芯片包）与 `[clock]`；
3. 按原理图改写 `src/lib.zl` 里的 `pub periph … on chip.<引脚>`；
4. 用 `zl check` 验证：引脚能力不符（`E9010`）与重复绑定（`E9011`）会立刻报出来。

## 相关

- [芯片包](/packages/chip)
- [外设与引脚绑定](/language/peripherals)
- [硬件产出与电气检查（设计）](/design/13-硬件产出与电气检查)
