---
title: 外设与引脚绑定
description: periph 声明、引脚绑定、能力检查与配置参数
---

# 外设与引脚绑定

<!-- capabilities:page-status -->

::: info 本页能力状态（由脚本实测生成）
下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，每一行都有对应的编译/构建断言，不是手写的。

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| 外设声明与引脚绑定（经板级包） | ✅ | ⛔ | 引脚名来自板级包，能力来自芯片包；这条同时验证了**路径依赖与传递依赖**解析 |
| 引脚能力不符：编译期报 E9010 | ✅ | ⛔ | 把 `Gpio.Output` 绑到只有输入能力的引脚（`board.btn1` = PA0）报 E9010，并附该引脚可用能力；注意 PA6 同时具备 Gpio.Output 与 Adc，绑上去是合法的 |
| 外设句柄作函数参数 | ✅ | ⛔ | `fn drive(dev: Gpio.Output, enabled: bool) { dev.set(enabled) }`：句柄可以穿过函数边界，**包括跨包** —— 于是「驱动包封装硬件」成立（此前硬件访问只能写在应用根模块）。句柄在运行期只是一个值（C 侧 `ZL_PERIPH_*` 枚举），传参零成本；种类信息跟着形参类型走，方法签名照旧从 `spec/stdlib.json` 查。边界没有被顺手放开：外设名当普通值用仍报 `E8002`（且拦在生成代码之前）；句柄也不能当整数用。**已知边界**：这条目前拦在 MIR，`zl check` 还看不到（`zl build` 会拦） |
| 外设事件 `on <句柄>.<事件>` | ✅ | ⛔ | 事件挂在周期任务里等待外设状态变化，可带参数（`max = 80` 行缓冲上限）与超时；事件名来自 spec/stdlib.json 的闭集，写错报 `E2001`。**真机档（thumbv7m）可构建** |
| `pub pin` 便捷赋值（`board.pa5 = true`） | ⛔ | ⛔ | 设计已定、实现未接通：把布尔赋给引脚能力类型会报类型不匹配 |
| 事件的种类（Gpio `edge` / AnalogIn `conversion` / Uart `rx_full`·`tx_empty`） | ✅ | ⛔ | 闭集来自 spec/stdlib.json，每种都能在宿主档与**真机档**构建 |
| 事件名写错：报 `E2001` | ✅ | ✅ | 不做静默忽略——写错的事件名不会「什么都不发生」 |
| 输入引脚：is_high()/is_low() 读**输入数据寄存器**，启动时也真的配成输入/上拉 | ✅ | ⛔ | 真 bug（docs/15 S28）：is_high/is_low 的 C 映射是 zl_gpio_last_write()（上次写入值），而 zl_pins_init() 只配置输出脚 —— 真机档 is_low() 恒真、is_high() 恒假，**输入脚还被配成推挽输出**（芯片自己在驱动它），按键类程序永远认为自己被按着。修法：①spec/stdlib.json 的方法表改成 zl_gpio_read({handle})（单一来源，重新生成 zl-spec）；②运行时加读钩子（zl_rt_set_gpio_read_hook，缺了运行期点名停机，**不退回上次写入值**）；③spec/stdlib.json 新增 pinRoles（种类路径 → 是不是输入 / 上下拉），cgen 按它生成 zl_gpio_init_input_pin(port, bit, ZL_PULL_*)；④三颗芯片包各自实现读与配（STM32 读 IDR、ESP32-C3 读 GPIO_IN、CH32V003 读 INDR）。**可执行断言**：gpio_input.rs 把固件装进仓库自带的 Thumb 解释器**真跑** —— 预置 GPIOA->IDR 为高/低各跑一次，断言 GPIOC->BSRR 的写值随之不同（修之前两次必然相同），并断言 GPIOA->CRL 的 PA0 是 0b1000（上/下拉输入）；另有 --emit-c 与宿主档点名报错两条。**Gpio.InputPullDown 今天语言层不可表达**（paths 里没有这个名字），如实登记而不是假装支持。**硅上未验证**。 |
| ESP32-C3 的 LEDC/PWM 驱动 | ✅ | ⛔ | 以前 C3 只有数字 GPIO 与 UART0，绑 `Pwm` 会在链接期报缺符号（点名，不静默）。现在有真寄存器驱动，事实来源逐条写在芯片包：**位号**来自厂商 SVD 的 `LEDC.TIMER%s_CONF`（`DUTY_RES [3:0]`、`CLK_DIV [21:4]` 18 位、`PARA_UP [25]`）与 `CH%s_CONF0`（`TIMER_SEL`/`SIG_OUT_EN`/`IDLE_LV`）—— 这几个是 SVD 里的 `<dim>` 数组寄存器，生成器平铺成 `TIMER0_CONF…`/`CH0_CONF0…`；**时钟源取值**（APB=1）与**分频是定点 8 位小数**来自 esp-idf `ledc_ll.h`；**引脚路由**用 `gpio_sig_map.h` 的 `LEDC_LS_SIG_OUT0_IDX = 45`（通道 n → 45+n）；**分频公式**逐字照 esp-idf `driver/ledc/ledc.c` 的 `ledc_calculate_divisor()`（分子要 64 位，RV32IMC 没有 64 位除法 ⇒ 用一份只用 M 扩展 `divu`+`mulhu` 的 64÷32 助手，避免拉 `__udivdi3`；第一版用了 32 位近似，被「与厂商式子逐位相等」的断言逼回精确实现）。**可执行断言**（`ledc_pwm.rs` 5 条 + `ledc_fields.rs` 1 条）：①**位号与 SVD 逐条比对**（芯片包的宏 vs 从厂商 SVD 解出的 offset/width，同名同源）；②分频与配置寄存器值在**宿主上真跑**并与 Rust 侧独立算出的厂商式子**逐位相等**；③`--emit-c` 断言 `zl_pwm_init_pin`/`zl_pwm_write_pin`/`zl_pwm_set` 与引脚描述符都在；④端到端五种产物 + ESP 镜像 + `e_machine = 243` + **未定义符号 0 个**；⑤未知引脚/超范围频率/运行期改频率都**点名停机**。**未做**：渐变（fade）、多定时器、输入捕获（没有用到，也没有来源要求）。**硅上未验证**。 |
| `bind` 的族校验：异族替身报 `E3001`（判据是 `zl_spec::also()`） | ✅ | ✅ | **修前的缺口**：`periph console: Uart(…)` ＋ `bind console = FakeI2c()` **直接通过** —— 之后 `console.write(…)` 按 I²C 的方法解析、生成 `zl_i2c_write(…)`：源码写着串口、产物却走 I²C 假总线（`bind` 是「静默生效」的构造，这类错最难查）。**修法**：HIR 在 `BindStmt` 处按 **`zl_spec::also()`**（替身 → 它声明替换的能力族，唯一来源）校验被绑定外设的**能力族**（`kind_of_path(..).family`，所以 `Gpio.Output` / `Gpio.Input` 同属 `Gpio` 族、`FakeGpio` 两个都能替），不匹配报 **`E3001`**（既有码，语义就是「类型不匹配」，不新增码）：`类型不匹配：期望 Uart，实际 FakeI2c（替换 I2c）` ＋ note 点名「`bind` 的右值必须是**替换该外设能力族**的替身：`console` 是 `Uart`（Uart 族）」。判据用**族**而不是种类路径：`FakeAnalog` 替换的是 `AnalogIn` 族（`Adc` 与 `AnalogIn` 同族），按路径比会误伤。**边界**：只校验右值是替身的 `bind`（右值不是替身时行为不变）；名字不是外设（`E2001`）或种类不认识（`E9208`）时不再叠加第二条错。**可执行断言**：`crates/zl/tests/periph_glue.rs` 的第 6 条 —— 反例原文（`Uart ← FakeI2c`、`Gpio.Output ← FakeAnalog` 各一条，断言 `E3001` ＋ **报错原文** ＋ note 里的两个族名）、正例（`Uart ← FakeUart`、`I2c ← FakeI2c` 仍通过且**真的跑** `zl test`）；能力矩阵这条的 `verify` 直接跑 `zl check` 断言 `E3001`。 |
| 开漏输出：`Gpio.OpenDrain` 与 `Gpio.Output(open_drain = true)`（真寄存器 CNF=01） | ✅ | ⛔ | 修前 **配置被接受但芯片驱动仍推挽**：`Gpio.Output(open_drain = true)` 在 `spec/stdlib.json` 里是合法配置，STM32F1 的 `zl_gpio_init_pin` 却只发 CNF=00（推挽），`[pin.*].caps` 里也没有 `Gpio.OpenDrain` ⇒ 1-Wire/DHT11/22 的电气形态是应用侧前提。现在：①芯片包新增 `zl_gpio_init_pin_od`，按 **RM0008 §9.1.4 Table 20** 配 CNF=01 + MODE=10（CRL/CRH 的 4 位 = `0x6`，推挽对照 `0x2`），宿主夹具逐位断言；②`chip.toml` 只给**有 `Gpio.Output` 的脚**加 `Gpio.OpenDrain`（PA0 这类纯输入/ADC 脚不加）；③语言层把 `open_drain` 沿绑定链（HIR `Export::Periph`/`pin_bindings`）传进 MIR，cgen 发 `zl_pin_od[]` 并在启动时按它分派；④没有该实现的芯片包（如 F401）在生成的 C 里 **`#error` 点名**，**不静默退回推挽**；⑤DS18B20 的位时序形参改成 `Gpio.OpenDrain`，真的走开漏；⑥**开漏脚可读**：`pinRoles[Gpio.OpenDrain].input = true`（开漏输出脚读 IDR 是 1-Wire/单总线的必需），cgen 的读钩子安装判据与函数定义统一，且开漏脚仍按 `zl_pin_od[]` 配成**输出**而不是高阻输入（S53；`gpio_open_drain.rs` 的 `open_drain_pin_gets_the_read_hook_but_stays_an_open_drain_output`）。 |
:::

<!-- capabilities:page-status:end -->


## 核心思想：外设是"能力对象"，引脚是包里的数据

```zl
import "zhul/bluepill" as board

periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun:  AnalogIn on board.ldr1
periph console: Uart(baud = 115_200) on board.usart1
periph btn:  Gpio.InputPullUp on board.btn1

state S = {
  lux:  u16 = 0
  note: u8[8] = 0
}

fn dark(lux: u16) -> bool {
  lux < 100u16
}

every 100ms {
  state.lux = sun.read()          // 先落到状态，后续判定是纯函数
  led.set(dark(state.lux))
  lamp.set(50u8)
  state.note[0] = 116u8           // 't'
  console.write_line(state.note)  // Uart 收发的是 u8[]，不是字符串
}
```

一行 `periph` 说了三件事：

| 部分 | 含义 | 谁负责 |
| --- | --- | --- |
| `led` | 句柄名（业务代码里用它） | 你 |
| `Gpio.Output(…)` | **能力类型**与配置参数 | 标准库（见[外设类型与方法](/stdlib/peripherals)） |
| `on board.led1` | **接在哪**（引脚来自板级包） | 板级包 |

因此换板子时，业务代码里的 `led.set(…)` 一个字都不用改——
改的是板级包里 `led1` 对应哪个引脚。

## 能力检查在编译期完成

芯片包的引脚表声明每个引脚**能做什么**：

```toml
# packages/chip/st/stm32f103c8t6/chip.toml
[pin.pc13]
port = "C"
bit = 13
caps = ["Gpio.Output", "Gpio.Input", "Gpio.InputPullUp", "Gpio.Exti"]

[pin.pa0]
port = "A"
bit = 0
caps = ["Gpio.Input", "Gpio.InputPullUp", "Adc", "Gpio.Exti"]
```

| 情况 | 结果 |
| --- | --- |
| 把 `Gpio.Output` 绑到只支持输入的引脚 | **编译期** `E9010`（并说明该引脚支持什么） |
| 同一引脚被两个外设占用 | **编译期** `E9011` |
| 引脚不存在 | 编译期 `E2001` |

```zl
// ✗ 故意写错：pa0 不具备 Gpio.Output 能力
periph wrong: Gpio.Output on board.btn1
```

::: info 为什么不做运行期检查
引脚接错在运行期表现为"灯不亮/读到随机值"，非常难查。
把它变成构建期错误，代价只是一张引脚表（芯片包可以生成，见 [由 SVD 生成芯片包](/packages/svd)）。
:::

## 配置参数

声明时用小括号给具名参数；参数名拼错报 `E9210`，取值非法报 `E9211`：

```zl
import "zhul/bluepill" as board

// 板载 LED 是低电平点亮 → active_low
periph led: Gpio.Output(active_low = true, speed_mhz = 2) on board.led1

// PWM 频率与互补输出
periph pwm: Pwm(hz = 1000, invert = false) on board.pwm1

// ADC 分辨率与连续转换
periph knob: AnalogIn on board.ldr1

// 串口参数
periph console: Uart(baud = 115_200, data_bits = 8, parity = None, stop = One, flow = None) on board.usart1
```

参数全集（含默认值）见 [外设类型与方法 § 配置参数](/stdlib/peripherals#配置参数)。

::: warning 配置参数的后端支持面（2026-11-02）
参数在**语言层**都合法（`spec/stdlib.json` 校验名字/类型），但"后端支持与否"要按目标看：

- **Xtensa（ESP32-S3）**：`Pwm` 的 `hz`/`invert` 已实现；`Adc` 的 `resolution_bits` 接受 9..=12，
  `continuous` 声明级点名；`Pwm` 的 `complementary`/`dead_time_ns` 声明级点名（LEDC 无死区硬件，
  详见 `docs/23` §7.3）。
- **C 后端（clang 目标）**：`Adc` 的 `resolution_bits`/`continuous` 与 `Pwm` 的 `invert`/`complementary`/
  `dead_time_ns` **目前一律 `E8002` 点名**——芯片包与 `zl_adc_*`/`zl_pwm_*` 驱动里没有这些事实/接口，
  不允许"写了却被静默忽略"。默认值（不写）行为不变。
- **AVR/8051**：尚未接 ADC/PWM 配置（只支持已经实现的部分；其余 `E8002` 点名）。

写配置前先看目标后端的支持表（`docs/19` §8 有逐能力矩阵）。
:::

## `pub pin`：引脚能力导出（当前状态）

板级包除了导出**已绑定的实例**（`pub periph led1: Gpio.Output on chip.pc13`），
还可以导出**引脚能力**：

```zl
// packages/board/zhul/bluepill/src/lib.zl
pub periph led1: Gpio.Output(active_low = true) on chip.pc13   // ← 业务代码用这个
pub periph pwm1: Pwm on chip.pa1
pub pin    pa5 = Gpio.Output                                   // 导出引脚能力（见下）
```

业务代码引用板级包导出的**实例**（推荐用法，所有示例都这么写）：

```zl
import "zhul/bluepill" as board
import "./driver/scale.zl" as scale

periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1

state S = { lux: u16 = 0 }

every 100ms {
  led.set(scale.dark(state.lux))
  lamp.set(50u8)
}
```

::: info 串口方法收/发的是 `u8[]`，不是字符串
`Uart.write(in u8[])` / `write_line(in u8[])` / `take_line(inout u8[])` /
`take_frame(inout u8[])` 的参数都是**字节数组**（`u8[]`），不是 `str`。
传字符串会报 `E3001`。可用缓冲区写法见 [uart-line 示例](/guide/examples#uart-line)。
:::

::: warning `pub pin` 的"便捷赋值"尚未接通
设计上 `pub pin pa5 = Gpio.Output` 应允许应用侧写 `board.pa5 = true`
（**便捷赋值**，见 [包与构建系统（设计）§5](/design/07-包与构建系统)）。
当前实现里这两条路都会报错：

| 写法 | 现在的行为 |
| --- | --- |
| `periph cs: Gpio.Output on board.pa5` | `E9010 引脚能力不符：board.pa5 不能用作 periph 绑定` |
| `board.pa5 = true` | `E3001 类型不匹配：期望 Gpio.Output，实际 bool` |

**要暴露引脚给业务代码，请用 `pub periph`**（板级包里 `pub periph <名字>: <能力> on chip.<引脚>`），
它在两个后端与所有示例里都已验证可用。`pub pin` 的便捷赋值属于待实现能力。
:::

## 事件：`on` 是**顶层声明**

事件处理器不是写在 `every` 里的语句，而是一条顶层声明：

```zl
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Ev = {
  lines: u16 = 0
  toggles: u8 = 0
}

// 收到一整行时触发（main 上下文轮询，见语义规范 §8）
on console.rx_line(max = 80) {
  state.lines = state.lines +% 1
  state.toggles = state.toggles +% 1
  led.toggle()
}

every 500ms {
  led.set(false)
}
```

| 形式 | 说明 |
| --- | --- |
| `on <句柄>.<事件> { … }` | 事件到达时执行 |
| `on <句柄>.<事件>(max = 80) { … }` | 带参数（如行缓冲上限） |
| `on <句柄>.<事件>(timeout = 100ms) { … }` | 带超时 |
| `on stall(<句柄>.<事件>, 1s) { … }` | 失速看门狗（见 [stall-watchdog 示例](/guide/examples#stall-watchdog)） |

事件在**主上下文**轮询检查（不是中断上下文），因此不会与 `critical` 段竞争。

## 外设在两个后端上的差异

| 后端 | 外设支持 | 说明 |
| --- | --- | --- |
| `clang`（默认） | 可用 | 生成对芯片包驱动函数的调用 |
| `zl`（自研） | 不可用 | 报 `E8002`；只覆盖纯计算 + 状态（逐条见[能力矩阵](/reference/capabilities)） |

宿主档下外设是**有记录的替身**：`set` 会累计写入次数与翻转次数，
运行结束打印 `zl: gpio[n] writes=… transitions=… last=…`，因此逻辑可以在没有硬件时验证。

## 相关

- [外设类型与方法](/stdlib/peripherals)（生成，含全部参数与方法）
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
- [外设与协议（设计）](/design/05-外设与协议)
