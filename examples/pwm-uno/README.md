# `examples/pwm-uno` —— Arduino UNO PWM 呼吸灯（**真板未验证 ✗**）

PB1（**OC1A**）上输出 **1 kHz** PWM，`every 20ms` 里占空比 ±5% 从 0 走到 100 再回到 0（呼吸灯）。

## 构建

```sh
cargo run -p zl -- build --release --target zhul/avr examples/pwm-uno/main.zl
```

产物：`target/zl-build/avr-release-pwm-uno-main/`（**870 B / 435 条指令**，含 `app.hex`/`app.bin`/`app.lst`
与 STK500 烧写计划）。

## 它用到的能力（都有出处）

| 能力 | 说明 / 出处 |
| --- | --- |
| `Pwm(hz = 1_000) on chip.pb1` | Timer1 **Fast PWM，WGM13:0 = 14（TOP=ICR1）**（Table 15-5 **p.109**）；PB1 = OC1A（**p.3**）；`fPWM = F_CPU/(N·(1+TOP))`（**§15.9.3 p.102**）⇒ TOP=15999、N=1 |
| 初始化写序 | `TCCR1B=0` → `TCCR1A=0x02` → `ICR1=TOP`（**高字节先**，§15.3 p.91-93）→ `DDRB.PB1=1`/`PORTB.PB1=0` → `TCCR1B=0x18\|CS` |
| `lamp.set(percent)` 运行期 | `OCR1A = round(p·(TOP+1)/100) − 1`（非反相：BOTTOM 置位/比较清零，**§15.9.3 p.101**）；**AVR 无硬件除法 ⇒ 用后端软件长除真算** |
| `set(0)` / `set(100)` 端点 | **COM 位断开 + PB1 直接给低/高电平**（`OCR=0` 撞拍、`OCR=TOP` 是特例，Table 15-3 注 1 **p.108**）|
| `every 20ms` | **Timer0** 溢出中断；与 Timer1 PWM 是两个定时器，互不冲突 |
| `p > 100` | 后端生成 `RJMP .` 自旋停机（AVR 无 trap 设施的**近似**，不夹取）|

## 真板怎么验（**尚未做 ✗**）

1. 烧写（STK500 探针）：

   ```sh
   zl probe flash ../../target/zl-build/avr-release-pwm-uno-main/app.hex \
     --probe zhul/avr-stk500 --port /dev/cu.usbserial-XXXX
   ```

2. **PB1 接 LED + 限流电阻**（或示波器/逻辑分析仪）：应看到 1 kHz 的 PWM，占空比以约
   20 ms/5% 的速度上下"呼吸"；用示波器量：**周期 1 ms**、占空比随呼吸变化、
   `set(0)` 时应为恒定低、`set(100)` 恒定高（端点不是"100% 但偶尔抖动"）。
3. 边界：验证 0%/100% 的直流电平、呼吸的最高/最低点是否真的到达 100/0。

**未验证 ✗**：本机没有 UNO 板与示波器；证据 = 构建产物 + `crates/zl-cgen-avr/tests/semantics.rs` 的
**寄存器级真跑**（25% ⇒ `TCCR1A=0x82`/`TCCR1B=0x19`/`ICR1=15999`/`OCR1A=3999`；运行期 40% ⇒ OCR=6399；
端点 0/100/101 与反相通道）——**`zl-avr-sim` 未建模 Timer1 计数/OC 输出，因此没有波形时序真跑**。
