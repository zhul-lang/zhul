---
layout: home

hero:
  name: "zhul"
  text: "面向裸机 MCU 的现代嵌入式语言"
  tagline: "编译速度比 clang 快 3.3×–3.5×，引脚与硬件能力编译期检查，零外部工具链直接产出固件"
  image:
    src: /logo.svg
    alt: zhul logo
  actions:
    - theme: brand
      text: 快速开始
      link: /guide/getting-started
    - theme: alt
      text: 为什么比 clang 快
      link: /toolchain/performance
    - theme: alt
      text: 语言参考
      link: /language/

features:
  - title: 比 clang 快 3.3×–3.5× 的自研原生后端
    details: "底层采用单进程 Rust 直出机器码架构（MIR → 目标机器码 → ELF/BIN/HEX），跳过 C 转译、LLVM 与外部链接器。实测基准内核仅需 141 ms，零外部依赖。"
  - title: 引脚与外设能力编译期检查
    details: "periph led: Gpio.Output on board.led1 —— 引脚名来自板级包，能力来自芯片包。接错引脚或引脚冲突在编译期报错（E9010 / E9011），不留到上电排查。"
  - title: 显式溢出语义
    details: "a + b、a +% b、a +| b、a +? b 分别明确表达「检查 / 环绕 / 饱和 / 强制检查」，算术行为写在代码里，不依赖编译器开关。"
  - title: 内建状态机与周期调度
    details: "穷尽 match 保证状态机不漏分支；every 100ms / after 1s / interrupt / critical 直接内置为语言原语，结构一目了然。"
  - title: 无硬件即可宿主仿真
    details: "zl build --run 直接在本机运行逻辑并打印状态与 GPIO 轨迹，先验证业务与状态机，再一键构建烧录到真机。"
  - title: 一套语言覆盖 5 大 MCU 指令集
    details: "统一支持 ARM Cortex-M、RISC-V、Xtensa、AVR 与 8051；内置 21 个官方芯片包、14 个板级包及 1,483 个社区芯片包（16 家主流厂商），欢迎通过 SVD 贡献更多芯片包。"
---

## 为什么选择 zhul 原生编译器

传统嵌入式工具链往往需要将代码转为 C，再拉起 `clang` / `gcc` 与外部链接器进行多进程编译。
zhul 在底层实现了**新一代单进程 Rust 原生编译架构**：前端直接将中间表示（MIR）编码为目标架构机器码（ARMv7-M Thumb-2、AVR、8051、ESP32-S3 Xtensa LX7），并在进程内直接组装自包含的 ELF / BIN / Intel HEX 固件。

在同一基准内核（`examples/bench-kernel/main.zl`，Apple Silicon 实测 5 轮中位数）上的端到端构建对比：

| 指标 | `zl` 自研原生后端 (`--backend zl`) | `clang` 后端 (Debug 冷构建) | `clang` 后端 (Release 冷构建) |
| --- | --- | --- | --- |
| **端到端编译耗时** | **141.4 ms** | 460.4 ms | 492.8 ms |
| **相对速度** | **基准（3.3×–3.5× 更快）** | 慢 3.3× | 慢 3.5× |
| **外部工具链依赖** | **无（单二进制零依赖）** | 需要 C 编译器 + 链接器 | 需要 C 编译器 + 链接器 |
| **固件产物大小** | **710 B** | 710 B | 710 B |

> 需要完整外设驱动与生态兼容时，仍可一键切换 `--backend clang`；追求极速编译与零外部依赖时，使用 `--backend zl`。详见 [编译性能与底层架构](/toolchain/performance) 与 [自研后端 vs clang](/toolchain/backends)。

## 一分钟看代码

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
$ zl build --run src/main.zl                                        # 宿主仿真：直接运行并查看状态与 GPIO 轨迹
$ zl build --target thumbv7m-none-eabi src/main.zl                  # 真机构建：产出 ELF/BIN 与 Flash/RAM 报告
$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl     # 自研原生后端：零外部工具链直出机器码
```

## 快速导航

| 我想…… | 查看文档 |
| --- | --- |
| 五分钟跑通第一个程序 | [安装与快速上手](/guide/getting-started) |
| 了解为什么 zhul 编译更快 | [编译性能与底层架构](/toolchain/performance) |
| 查语法、类型、关键字与运算符 | [语言总览](/language/) ｜ [关键字速查](/language/keywords) ｜ [运算符速查](/language/operators) |
| 看可直接运行的示例代码 | [示例导览](/guide/examples) |
| 使用 GPIO / ADC / PWM / UART | [外设与引脚绑定](/language/peripherals) ｜ [外设类型与方法](/stdlib/peripherals) |
| 为新芯片生成芯片包 / 参与社区适配 | [由 SVD 生成芯片包](/packages/svd) ｜ [芯片包指南](/packages/chip) |
| 查询报错信息 | [错误码速查](/reference/diagnostics) ｜ `zl explain <码>` |
