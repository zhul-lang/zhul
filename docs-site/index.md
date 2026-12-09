---
layout: home

hero:
  name: "zhul Zhul"
  text: "面向裸机目标的嵌入式语言与工具链"
  tagline: "引脚与芯片事实属于包，业务逻辑只写意图 —— 能静态发现的问题，不留到上电之后"
  actions:
    - theme: brand
      text: 安装与第一个程序
      link: /guide/getting-started
    - theme: alt
      text: 语言参考
      link: /language/
    - theme: alt
      text: 示例导览
      link: /guide/examples

features:
  - title: 引脚与能力进包
    details: "periph led: Gpio.Output on board.led1 —— 引脚名来自板级包，能力来自芯片包。接错引脚、抢占同一引脚都是编译期错误（E9010 / E9011）。"
  - title: 溢出必须显式选档
    details: "a + b、a +% b、a +| b、a +? b 四种写法分别表示「调试期检查 / 环绕 / 饱和 / 总是检查」，语义不依赖编译开关。"
  - title: 状态机由类型保证
    details: "联合 + 穷尽 match：新增一个状态时，所有漏掉分支的地方都会报 E3007，不会漏。"
  - title: 调度是语言的一部分
    details: "every 100ms / after 1s / interrupt EXTI0 priority 2 / critical { } —— 并发结构显式可见，而不是约定。"
  - title: 芯片包由 SVD 生成
    details: "寄存器映射与中断向量号从 SVD 生成（zl svd），向量表逐槽可核对；手写的只有引脚表与驱动行为。"
  - title: 两个代码生成后端
    details: "clang 后端生成 C 交 C 编译器；自研 zl 后端直接产 Thumb-2 机器码与 ELF，零外部工具，并用内置解释器验证语义。"
  - title: 真机档静态验证
    details: "构建后给出 Flash / RAM 静态 / 栈上界 / 合计的资源报告，并核对段布局、符号与向量表。"
  - title: 文档与实现同源
    details: "关键字、运算符、文法、标准库、错误码、CLI 全部由 spec 与源码生成，文档里的代码块会被真的编译一遍。"
---

## 两个后端怎么选（支持度 + 性能）

<!-- capabilities:home-compare:start -->

同一份内核（`examples/bench-kernel/main.zl`，只用两个后端都覆盖的构造）横向对比：

| | `clang` 后端 | `zl` 自研后端 |
| --- | --- | --- |
| 怎么做 | 生成 C → C 编译器 → 链接器 | 直接编码 Thumb-2 → 自造 ELF |
| 外部依赖 | C 编译器 + 链接器 | **无** |
| 同一内核构建耗时 | 1.918 s | **2.461 s** |
| 同一内核产物 | 710 B（Flash，含 C 运行时） | **710 B（bin）** |
| 执行验证 | 由硬件/仿真器验证 | 内置 Thumb 解释器逐条验证 |

就这份内核的**执行**：内置 Thumb 解释器执行：结果 **47574**（6061 条指令），与**独立模型**（u16 赋值截断语义）算出的 47574 一致。
（clang 侧不在宿主跑同一内核的原因：语言禁止事件处理器里出现无界循环（`E9207`），
而内核的函数都是不定长循环 —— 这是有意设计；因此"两边算得一样"由不依赖任何后端的独立模型核对。）


**支持度**（两个后端**都表了态**的 101 条能力；逐条见[能力矩阵](/reference/capabilities)）：

| | 数量 | 说明 |
| --- | --- | --- |
| 两个后端都支持 | **49** | 整数、位运算、控制流、函数调用、状态字段、数组下标、记录字段、无载荷联合等 |
| 只有 `clang` 支持 | **48** | 外设访问、事件、周期任务与中断、带载荷联合、除法、浮点、记录构造与转换等 |
| 只有 `zl` 支持 | **0** | 目前没有「只有它支持」的能力——它的价值是**零外部工具**与产物小 |
| 两者都不支持 | **4** | 见[能力缺口与决策清单](/design/14-gaps-decisions) |

一句话：**要功能就用 `clang`，要"不依赖任何外部工具链、产物又小"就用 `zl`**
（它当前覆盖纯计算与状态；碰到不支持的构造会明确报 `E8002` 并点名缺什么，不会静默生成错码）。

<!-- capabilities:home-compare:end -->

## 一分钟看语言

```zl
import "zhul/bluepill" as board

type Phase = Idle | Heating | Cooling

periph led:  Gpio.Output(active_low = true) on board.led1
periph lamp: Pwm(hz = 1000) on board.pwm1
periph sun:  AnalogIn on board.ldr1

state S = {
  phase:  Phase = Idle
  lux:    u16 = 0
  bright: u8 = 0
}

fn dark(lux: u16) -> bool {
  lux < 100u16
}

fn advance(lux: u16, p: Phase) -> Phase {
  match p {
    Idle => if dark(lux) { Heating } else { Idle }
    Heating => if lux >= 500u16 { Cooling } else { Heating }
    Cooling => if dark(lux) { Idle } else { Cooling }
  }
}

every 100ms {
  state.lux = sun.read()
  state.phase = advance(state.lux, state.phase)
  state.bright = if dark(state.lux) { 100u8 } else { 0u8 }
  led.set(dark(state.lux))
  lamp.set(state.bright)
}
```

```console
$ zl build --run src/main.zl                                  # 宿主档：直接跑，看状态与 GPIO 轨迹
$ zl build --target thumbv7m-none-eabi src/main.zl            # 真机档：产出 ELF/BIN + 资源报告
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl   # 自研后端：不经 C 编译器
```

## 从哪里开始

| 我想…… | 看这里 |
| --- | --- |
| 五分钟跑起来 | [安装与第一个程序](/guide/getting-started) |
| 查语法 / 关键字 / 运算符 | [语言参考](/language/) ｜ [关键字速查](/language/keywords) ｜ [运算符速查](/language/operators) |
| 看完整例子（含真实输出） | [示例导览](/guide/examples) |
| 点灯、ADC、PWM、串口怎么写 | [外设与引脚绑定](/language/peripherals) ｜ [外设类型与方法](/stdlib/peripherals) |
| 换个芯片 / 接官方 SVD | [由 SVD 生成芯片包](/packages/svd) |
| 报错了 | [错误码全表](/reference/diagnostics) ｜ `zl explain <码>` |
| 理解实现 | [编译流水线](/internals/pipeline) ｜ [设计文档](/design/) |
