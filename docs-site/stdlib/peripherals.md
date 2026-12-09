<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 外设类型与方法

外设是**显式绑定到引脚**的能力对象：声明时写清楚「是什么」（`Gpio.Output`）和「接在哪里」（`on board.led1`），引脚由板级包提供。


```zl
import "zhul/bluepill" as board

periph led: Gpio.Output(active_low = true) on board.led1
periph knob: AnalogIn on board.ldr1
periph pwm: Pwm(hz = 1000) on board.pwm1
periph console: Uart(baud = 115_200) on board.usart1
```


## 类型一览

| 族 | 具体类型（`paths`） | 能力 |
| --- | --- | --- |
| **Gpio** | `Gpio`、`Gpio.Output`、`Gpio.Input`、`Gpio.InputPullUp`、`Gpio.InputPullDown`、`Gpio.OpenDrain`、`Gpio.Exti` | set、read |
| **Pwm** | `Pwm` | set_duty |
| **PwmPair** | `PwmPair` | set_duty |
| **PwmCapture** | `PwmCapture` | capture |
| **Timer** | `Timer`、`Timer.Capture` | capture |
| **AnalogIn** | `AnalogIn`、`Adc` | sample |
| **Uart** | `Uart` | write、rx_ring |
| **I2c** | `I2c`、`I2c.Master` | write、write_read、read、probe |
| **Spi** | `Spi`、`Spi.Master` | transfer、write |
| **Wifi** | `Wifi` | scan、join、ip、rssi、disconnect、ap_start、ap_stop、ap_ip、http_serve |
| **Bluetooth** | `Bluetooth` | ble_advertise、advertising、stop |
| **Ieee802154** | `Ieee802154` | tx_broadcast、channel |
| **Zigbee** | `Zigbee` | start_coordinator、role、pan_id、channel |
| **Thread** | `Thread` | start、role、rloc、channel |
| **Net** | `Net` | ping、tcp、dns |
| **Dbg** | `Dbg` |  |
| **Can** | `Can` | can_tx、can_rx |
| **FakeCan** | `FakeCan` |  |
| **FakeGpio** | `FakeGpio` |  |
| **FakeAnalog** | `FakeAnalog` |  |
| **FakeUart** | `FakeUart` |  |
| **FakeI2c** | `FakeI2c` |  |
| **FakeSpi** | `FakeSpi` |  |

## 配置参数

声明外设时用小括号具名参数给出。参数名拼错报 `E9210`，取值非法报 `E9211`。


| 族 | 参数 | 类型 | 默认值 | 说明 |
| --- | --- | --- | --- | --- |
| Gpio | `active_low` | `bool` | `false` | 低电平有效：板载 LED 这类「阴极接引脚」的接法，逻辑 true 写低电平 |
| Gpio | `open_drain` | `bool` | `false` | 开漏输出（外部上拉） |
| Gpio | `speed_mhz` | `u32` | — | 输出速度（MHz） |
| Gpio | `edge` | `u32` | — | 边沿极性（**只对 `Gpio.Exti` 有意义**）：1 = 上升沿、2 = 下降沿、3 = 任意逻辑变化（**缺省 = 3**，兼容旧写法「不写 edge」）。0 是低电平触发（电平语义，与 `on … .edge` 的「每条边沿一次」不同）⇒ 不支持、编译期点名；其它值同样点名。AVR 后端落地为 `EICRA.ISC01:0`（1→11、2→10、3→01；数据手册 §12.2.1 p.54 / Table 12-2 p.54）；C 后端是 main 轮询 `zl_gpio_poll_edge`（只支持任意边沿），`edge = 1/2` 声明级 `E8002` 点名（不静默忽略）。 |
| Pwm | `hz` | `u32` | — | PWM 频率（Hz）。**PWMA 是单定时器四通道**（共用 PSCR/ARR/CR1）⇒ 同一程序里的多个 `Pwm` 句柄（各占一个通道）必须**同频同 align**，否则 E8002；8051 已支持 PWMA 通道 1~4 的正输出（每通道独立占空比，task-256），C/AVR/Xtensa 未实现 ⇒ 点名 |
| Pwm | `align` | `u32` | `1` | 对齐模式：**1 = 边沿对齐（缺省，产物与旧版逐字节相同）**、**2 = 中央对齐模式 1（CMS=01）**、**3 = 中央对齐模式 2（CMS=10）**、**4 = 中央对齐模式 3（CMS=11）**；其它值 ⇒ E8002。三种中央对齐模式计数过程相同（0→ARR→0）、频率/占空比口径同（一周期 = 上+下 = 2×(ARR+1)=200 个计数是推导、证据等级 B；若硬件按 2×ARR 计则 ≈1% 偏差，真板未验证 ✗；ARR=99 ⇒ 占空比 CCR/(ARR+1)），差异只在输出比较中断标志 CCxIF 置位方向：模式 1 只在向下计数、模式 2 只在向上、模式 3 上/下均置位（§22.7.4 印刷 p.811-812）。8051 已实现；C/AVR/Xtensa 未实现 ⇒ 点名（MIR 为 align=2/3/4 合成带模式号的内部 center 初始化语句，其它后端按未知方法 E8002，不留 undefined symbol） |
| Pwm | `invert` | `bool` | `false` | 输出反相 |
| Pwm | `complementary` | `bool` | `false` | 互补输出（需两个引脚与死区） |
| Pwm | `dead_time_ns` | `u32` | — | 死区时间（ns） |
| Pwm | `irq` | `bool` | `false` | **PWM 更新事件中断（8051 已实现，task-219b 收尾）**：`true` 时打开 PWMA 更新中断（`PWMA_IER` 的 **UIE=B0**；`PWMA_IER=FEC4H`/`PWMA_SR1=FEC5H` 在 XFR 空间 ⇒ `MOVX @DPTR` + `EAXFR=1`；向量 **00D3H**、次序 26、§12.3 印刷 p.373）。ISR 保护 ACC/PSW/DPL/DPH → **写 0 清 `UIF`**（`PWMx_SR1.B0` 由软件清 0，§22.7.9 印刷 p.817；**不是写 1 清**）→ 32 位隐藏计数 +1 → `RETI`。计数器通过 **`irq_count() -> u32`** 读取（只支持 `let n = pwm.irq_count()` / `state.n = pwm.irq_count()` 两个根位置）。**只配静态使能、不建模中断时序/嵌套/排队**（Exec8051 无派发）；PWMB 中断（00DBH）未做 ⇒ 点名；真板未验证 ✗ |
| Pwm | `cc_irq` | `bool` | `false` | **PWMA 比较中断（8051 已实现，task-257）**：`true` 时按该 `Pwm` 句柄所在通道（引脚决定的 PWMA 通道 1~4）打开 **CCxIE**（`PWMA_IER` = FEC4H 的 Bx，x=通道号；XFR ⇒ `MOVX` + `EAXFR=1`，§3.1.2 印刷 p.96），合成比较中断 ISR：向量 **00D3H**（与更新中断共用，§12.3 印刷 p.372-373）、**清本通道 `CCxIF`**（`PWMA_SR1` = FEC5H 的 Bx，**由软件写 0 清**：读-改-写 `A & ~(1<<channel)`，其余位写 1 不受影响）、32 位计数 +1。**与 `irq = true` 互斥**（两者共用向量 00D3H 与同一个 32 位计数 ⇒ 同时开 E8002）；**单实例**（同一程序只能一个句柄开 `cc_irq`）；只做单路 `Pwm`（`PwmPair`/`PwmCapture` ⇒ E8002）。`irq_count()`/`irq_count_reset()` 在 `cc_irq = true` 时读的就是这个比较中断计数（同一计数器）。**只配静态使能，不建模中断时序/嵌套/排队**（Exec8051 无中断派发）；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| Pwm | `irq_priority` | `u32` | `0` | **PWM 更新中断的静态优先级** 0..=3（0 最低/3 最高；缺省 0 ⇒ 不生成任何优先级位、旧产物逐字节不变）。**只在 `irq = true` 时有意义**（没有中断就没有优先级；否则 E8002 点名）。8051 写 `IP2/IP2H` 的 **PPWMA/PPWMAH（B2）**（`IP2=B5H`/`IP2H=B6H`；§12.4.3 中断优先级寄存器 印刷 p.386，4 级编码 `IP2H.B2:IP2.B2`=0..3）。只改 B2，与 UART2 的 PS2/PS2H（B0）、SPI 的 PSPI/PSPIH（B1）、PWMB 的 PPWMB（B3）**不互踩**。**只配置静态位，不建模嵌套抢占/排队时序**（Exec8051 无中断派发）；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| PwmPair | `hz` | `u32` | — | 互补对的 PWM 频率（Hz） |
| PwmPair | `dead_time_ns` | `u32` | — | 死区时间（ns；两条边都用同一值） |
| PwmPair | `carrier_hz` | `u32` | — | PWM carrier 载波时钟频率（Hz）。载波时钟 = PWM_clk×(PRESCALE+1)（PWM_clk=160 MHz ⇒ 可表示 160 MHz/(n+1)，n=1..=16）；必须能与请求值相差 ≤1%（否则后端 E8002 点名，不夹取）。写了它才启用 carrier，且 `carrier_duty`/`carrier_first_pulse` 必须同时写 |
| PwmPair | `carrier_duty` | `u32` | — | 载波占空比 = `carrier_duty`/8（TRM `PWM_CARRIERx_DUTY` 3 位字段）⇒ 取值 1..=7；0 的硬件行为 TRM 未定义 ⇒ 后端 E8002 |
| PwmPair | `carrier_first_pulse` | `u32` | — | 载波开启后的第一个脉冲宽度，单位 = 载波周期数（TRM `PWM_CARRIERx_OSHTWTH` 5 位字段）⇒ 0..=31；0 表示不产生首脉冲（TRM 未明确定义 0，真板未验证 ✗） |
| PwmPair | `fault_gpio` | `u32` | — | **真实故障源**：驱动本对 fault 输入的 GPIO 号（0..=21 或 26..=48，S3 的 IO_MUX 只有这些 pin）。写它时 `fault_polarity` 必须同时写；后端把它路由到 `pwm{module}_f{operator}_in`（TRM p.489：163/164/165、172/173/174）并打开 IO_MUX 输入（p.514）与 `MCPWM_FAULT_DETECT` 的 `F*_EN`（p.1400） |
| PwmPair | `fault_polarity` | `u32` | — | 故障触发极性（映射 `MCPWM_FAULT_DETECT.F*_POLE`，p.1400）：**0 = 低电平有效（level low）**、**1 = 高电平有效（level high）**。低有效时后端把该脚开内部上拉、高有效时开内部下拉（p.514 的 `FUN_WPU/FUN_WPD`） |
| PwmPair | `fault_mode` | `u32` | — | 故障响应模式：**0 = one-shot（OST，锁存；已实现）**、**1 = cycle-by-cycle（CBC，逐周期限流；已实现）**。CBC 下 A/B 在故障期间被强制为安全电平（低），在由 `fault_cbc_pulse` 指定的刷新点（TEZ/TEP）自动恢复，**不锁存**；OST 与 CBC 在**同一个故障事件上互斥**（TRM p.1359「Every fault event can be configured individually to provide CBC action, OST action, or none」）——本族用这一个开关二选一 |
| PwmPair | `fault_cbc_pulse` | `u32` | — | CBC 恢复/刷新点（只在 `fault_mode = 1` 时生效；映射 `MCPWM_FHx_CBCPULSE` bits2:1，p.1382 Register 36.28：**0 = TEZ**（周期起点，默认）、**1 = TEP**（周期中点）、**2 = 两者都置**）。TRM p.1359：CBC 动作在 `D/UTEP` 或 `D/UTEZ` 事件被清除、恢复 PWM |
| PwmPair | `sync_group` | `u32` | — | **timer 同步组**：同一个非 0 `sync_group` 的所有 `PwmPair` 强制共用**同一个 PWM timer**（组内第一对是 master，其余是 slave；slave 由 master 的 TEZ 同步、按 `phase_ticks` 装载相位）。同组内 `hz` 必须相同（同一物理 timer 只有一份 `PERIOD/PRESCALE`，不同 ⇒ E8002 点名）；同组不能跨 MCPWM 模块（TRM p.1338 §36.3.2.4 的 sync 只在模块内链） |
| PwmPair | `phase_ticks` | `u32` | — | **相位偏移**（PT_clk tick，TRM `MCPWM_TIMERx_SYNC.PHASE` bits19:4，p.1366 Register 36.4）：只在 `sync_group` 的 slave 上生效；1 tick = PT_clk 周期 = PWM_clk/(PRESCALE+1) = (PRESCALE+1)×6.25 ns（p.1364/p.1338），换算：ns = phase_ticks × (PRESCALE+1) × 6.25、百分比 = phase_ticks/(PERIOD+1)；必须 < PERIOD（否则 E8002）。master 上写非 0 ⇒ E8002 |
| PwmPair | `irq` | `bool` | `false` | **PWM（互补对）更新事件中断（8051 已实现，task-219b 收尾）**：`PwmPair` 在 8051 是 PWMA 通道 1 的 PWM1P/PWM1N 互补输出 ⇒ 更新中断也就是 **PWMA 的更新中断**（向量 **00D3H**、使能 `PWMA_IER(FEC4H).B0=UIE`、状态 `PWMA_SR1(FEC5H).B0=UIF` 写 0 清；§12.3 印刷 p.373、§22.7.9 印刷 p.817）。`true` 时 ISR 保护 ACC/PSW/DPL/DPH → 写 0 清 UIF → 32 位计数 +1 → RETI；计数用 **`irq_count() -> u32`** 读（只支持 `let`/`state` 赋值两个根位置）。**本批只做单实例**：同一程序的 `Pwm` 与 `PwmPair` 不能都开 `irq`（共用同一条 PWMA 向量/计数器）⇒ E8002；**要求 PWM 实际启动**（`set()`/`enable()` 至少之一）否则中断天然不会发生（如实说明、不假造）；不建模中断时序/嵌套/排队（Exec8051 无派发）；真板未验证 ✗ |
| PwmPair | `irq_priority` | `u32` | `0` | **PWM（互补对）更新中断的静态优先级** 0..=3（0 最低/3 最高；缺省 0 ⇒ 不生成位）。8051 写 `IP2/IP2H` 的 **PPWMA/PPWMAH（B2）**（`IP2=B5H`/`IP2H=B6H`，§12.4.3 印刷 p.386；证据 B：手册位表排版断行，位号与既有 `PS2=B0` 交叉确认）；只改 B2，与 UART2 PS2(B0)、SPI PSPI(B1)、PWMB PPWMB(B3) 不互踩；**只在 `irq = true` 时有意义**（否则 E8002）；只配静态位、不建模嵌套抢占；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| PwmCapture | `edge` | `u32` | — | 捕获边沿（映射 `MCPWM_CAPx_CFG.MODE` bits2:1，TRM p.1402：「bit0 set ⇒ 下降沿、bit1 set ⇒ 上升沿」）⇒ 1 = rising、2 = falling、3 = both |
| PwmCapture | `prescale` | `u32` | — | 捕获输入预分频（1..=256；寄存器字段 `CAPx_PRESCALE` = prescale−1，TRM p.1402：「Prescale value = PWM_CAPx_PRESCALE + 1」） |
| PwmCapture | `timer` | `u32` | — | 可选：让捕获定时器与 PWM timer 同步相位（0/1/2；映射 `CAP_TIMER_CFG.CAP_SYNCI_SEL` = timer+1、`CAP_SYNCI_EN=1`，TRM p.1401/p.1360）。不写 = 捕获定时器自由运行（APB_CLK 计数）（也是 `sync()` 的前置条件：`CAP_SYNC_SW` 只在 `CAP_SYNCI_EN=1` 时生效，TRM p.1401 Register 36.59） |
| PwmCapture | `timer_phase` | `u32` | — | 捕获定时器在同步事件上装载的相位值（32 位；映射 `MCPWM_CAP_TIMER_PHASE(0x00EC)`，TRM p.1401 Register 36.60 / p.1360 §36.3.4.2）。**只在写了 `timer`（CAP_SYNCI_EN=1）时有意义**——没有同步事件就没有装载时刻 ⇒ 后端 E8002 |
| PwmCapture | `invert` | `bool` | — | 捕获输入反相（映射 `CAPx_IN_INVERT` bit11：`CAPx from GPIO matrix is inverted before prescale`，TRM p.1402-1403）。默认 false（不写 = 不反相） |
| AnalogIn | `resolution_bits` | `u32` | — | 分辨率（位） |
| AnalogIn | `continuous` | `bool` | `false` | 连续采样模式。**8051 已实现（软件续转）**：STC8H8K64U 的 `ADC_CONTR`/`ADCCFG` **没有连续/自由运行硬件位**（位表 印刷 p.678-680；`ADC_START` 完成自动清零、`ADC_FLAG` 软件清零、写 0 不停转换）⇒ 用手册 ISR 例的软件续转（清 FLAG → 读 RES/RESL → 再写 `ADC_START`，印刷 p.690-691）：初始化开电源+选通道并启动一次，之后每次 `read()` 等 FLAG/清 FLAG/读结果/**重写 `ADC_START` 续转**（一次只有一个转换在飞）；**无 stop()/后台采样**；`PWM` 实时触发 ADC（`ADC_EPWMT`）未做；连续模式下 `read_mv()` 未做 ⇒ E8002 点名；其它后端：C 已有驱动 continuous 语义、AVR/Xtensa 点名。 |
| AnalogIn | `trigger` | `enum` | `"None"` | ADC 触发源：**`None` = 软件启动（缺省，旧产物逐字节不变）**；**`Pwm` = PWMA 更新事件为 TRGO（`PWMA_CR2.MMSA[2:0]=010`，PWM 周期重复触发）**；**`PwmCen` = CEN 使能信号为 TRGO（MMSA=001，原文"其用于启动 ADC"；官方例 §22.8.17 印刷 p.876-877）**；**`PwmCompare` = 比较脉冲触发（MMSA=011；CC1IF 在 CNT==CCR1 时置位，§22.7.9 印刷 p.817；需先 `Pwm.set()` 写 CCR1）**；**`PwmOc1Ref` = OC1REF 为 TRGO（MMSA=100）**；`PwmOc2Ref`/`PwmOc3Ref`/`PwmOc4Ref`（MMSA=101/110/111）需要以 PWM 通道 2/3/4 的 OCxREF 作 TRGO：**通道 2/3/4 的输出已实现（task-256），但 TRGO 源仍未做 ✗（E8002）**。所有 `Pwm` 系列变体都要求：`ADC_CONTR.B4=ADC_EPWMT`（§19.1.1 印刷 p.678）、单个 PWMA 单通道 `Pwm`、单 ADC；`read_mv`/`continuous` 与触发互斥。**MMSA 表与"只有 PWMA 的 TRGO 能触发 ADC"见 §22.7.5 印刷 p.812-814**；**比较/OCxREF 触发只有手册位表、无官方范例**（该事实在 SOURCE/报告点名）。8051 已实现；C/AVR/Xtensa 未实现 ⇒ 点名 |
| AnalogIn | `irq` | `bool` | `false` | **中断采样模式（8051 已实现，task-219b）**：`true` 时 8051 打开 ADC 完成中断（`IE.B5=EADC`、向量 002BH），ISR 在每次转换完成时读 12 位结果写入隐藏槽、清 `ADC_FLAG`（`ANL ADC_CONTR,#0DFH`，手册 §19 印刷 p.678/§12.4.1 p.383）并重写 `ADC_START` 自动续转；`read()` 仍阻塞到有值（从隐藏槽取，语义不变），`read_mv()` 未做 ⇒ E8002。与 `continuous`/`trigger` 互斥（两种采样驱动方式）。其它后端点名。**真板未验证 ✗** |
| AnalogIn | `irq_priority` | `u32` | `0` | ADC 完成中断的静态优先级 0..=3（0 最低/3 最高；缺省 0 ⇒ 不生成任何优先级位、旧产物逐字节不变）。**只在 `irq = true` 时有意义**（没有中断就没有优先级；否则 E8002 点名）。8051 写 `IP/IPH` 的 **PADC/PADCH（B5）**（§12.4 表 印刷 p.375；4 级编码 `IPH.B5:IP.B5`=0..3）。**只配置静态位，不建模嵌套抢占/排队时序**（Exec8051 无中断派发；真板未验证 ✗）。其它后端未实现 ⇒ 点名。 |
| Uart | `baud` | `u32` | — | 波特率（模式 1 的**可变波特率**；模式 0/2 是固定波特率、不能写 baud） |
| Uart | `mode` | `u32` | `1` | UART 工作模式：**1 = 模式 1（8 位 UART、可变波特率，缺省；旧产物逐字节不变）**；**0 = 模式 0（同步移位寄存器：数据从 RxD 出入、TxD 输出同步移位脉冲，帧长 8 位、低位在先；**固定波特率 SYSclk/12**，`UART_M0x6=1` 时 SYSclk/2——本批固定 `UART_M0x6=0`）**；**2 = 模式 2（9 位 UART：1 起始 + 8 数据 + 1 可编程位 + 1 停止，共 11 位；**固定波特率 SYSclk/64**，SMOD=1 时 SYSclk/32——本批固定 SMOD=0）**；3（9 位 + 可变波特率）⇒ E8002 未做 ✗。模式 0/2 **不占用定时器**（固定波特率由系统时钟分频直接得到）⇒ **不能再写 `baud`**，也不能与 `baud_12t`/`baud_timer` 组合（MIR E8002 点名，不静默忽略）；**接收/发送中断可用**（task-255 起放开：ISR 与模式 1 同路径——只读写 `SBUF`、清 `RI`/`TI`，不依赖定时器；模式 0 的 `TI`/`RI` 在「第 8 位结束」置位，§16.3.1 印刷 p.551），`irq_priority` 只在真开了中断时才有意义。本批只做 **8051 UART1** 的模式 0/2（UART2/3/4 只有模式 0/1，未做 ✗）；其它后端未实现 ⇒ 点名。手册页：模式表 §16.3.1 印刷 p.551、模式 0 §16.3.5 p.552-553（UART_M0x6 位表 §16.2 p.550）、模式 2 §16.3.7 p.556、SCON 位表 §16.2 p.550、SMOD=PCON.7 §16.3.3 p.552；**⚠️ §16.8 没有模式 0/2 的官方例程**（16.8.2/16.8.3 标题里的「模式 0/2」指**定时器 1** 的模式）；真板未验证 ✗ |
| Uart | `data_bits` | `u32` | — | 数据位（7/8/9） |
| Uart | `parity` | `` | — | 校验位 |
| Uart | `stop` | `` | — | 停止位 |
| Uart | `flow` | `` | — | 流控 |
| Uart | `baud_timer` | `u32` | `2` | 波特率定时器：**2 = 共享 Timer2（缺省，旧程序产物逐字节不变）**；**3 = UART3 专用 Timer3**（`S3CON=50H`、`T3H/T3L`、`T4T3M` 的 T3R/T3x12）；**4 = UART4 专用 Timer4**（`S4CON=50H`、`T4H/T4L`、T4T3M 的 T4R/T4x12）。`3` 只允许 UART3 实例、`4` 只允许 UART4 实例（其它实例 ⇒ E8002）；非法值/同一实例两种方案 ⇒ E8002。8051 已实现；C/AVR/Xtensa 未实现 ⇒ 点名。公式（手册例 §16.8.6 p.587-590 / §16.8.8 p.595-598，1T）`baud = SYSclk/(4×(65536−reload))`；12T 模式未做 |
| Uart | `baud_12t` | `bool` | `false` | **波特率定时器速度：false = 1T（缺省，12 倍速；旧产物逐字节不变）、true = 12T（传统 8051 速度）**。8051 支持 **UART1~4**：UART1 走 Timer1 模式 2 的 12T 行（清 `AUXR.T1x12`=B6；`TH1/TL1 = 256 − 2^SMOD×SYSclk/(12×32×波特率)`，SMOD=1；§16.3.6 印刷 p.555，22 MB 副本 PDF 页 577；重装值四舍五入、误差 >2% ⇒ E8002，与 1T 同口径）；**UART2/3/4** 走 Timer2/T3/T4 的 12T 行（Timer2 清 `AUXR.T2x12`=B2、专用 T3/T4 清 `T4T3M.T3x12/T4x12`=B1/B5；`重装值 = 65536 − SYSclk/(12×4×波特率)`，要求整除；§16.4.3 p.560 / §16.5.3 p.563 / §16.6.3 p.566；位表 §14.2 p.453 / §14.5.1 p.465）。**共享 Timer2 的 UART2/3/4 必须同波特率且同速（1T/12T 混用 ⇒ E8002）**。其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| Uart | `rx_interrupt` | `bool` | `false` | UART1 接收中断：**false = 轮询（缺省，旧产物逐字节不变）**；**true = 生成真 ISR**（UART1 中断向量 `0023H`、`IE.ES`(B4)+`IE.EA`(B7) 使能；ISR 读 `SBUF` 进 32 B 环形缓冲、`ANL SCON,#0FEH` 清 RI、`RETI`；主循环 `read()` 从环取字节、不阻塞）。仅 UART1（UART2/3/4 中断未做 ✗）；与 `every`（Timer0）可共存（两中断都使能、各自清标志；优先级/嵌套未做 ✗）。页号：向量表 §12.3 印刷 p.372（UART1=0023H）、`IE=A8H` 的 ES=B4/EA=B7 §12.4.1 印刷 p.377、`SCON` 的 RI=B0/TI=B1 §16.2 p.550、RI 置位/软件清 §16.3.1 p.551 / §16.3.3 p.554、官方 UART1 中断例 §16.8.3 印刷 p.576-577。其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| Uart | `tx_interrupt` | `bool` | `false` | UART 发送完成中断：**false = 轮询等 TI（缺省，旧产物逐字节不变）**；**true = 真 ISR 处理发送完成**（与接收**共用同一中断向量**：UART1 0023H / UART2 0043H / UART3 008BH / UART4 0093H，请求位 RI||TI，§12.3 印刷 p.372；TI=SxCON.B1，§16.2 p.550 / §16.4.1 p.559；TI 在停止位开始发送时硬件置 1、必须软件清 0，§16.3.1 p.551；官方发送中断例 §16.8.3 p.576-577（TI 分支）/§16.8.4 p.580-583 等）。发送路径改为**非阻塞 32 B 环形发送队列**：写入先入队，若发送空闲立即把首字节写 `SxBUF`；ISR 清 TI 后从队列取下一字节写 `SxBUF`，队列空则停（置空闲）。队列满时**丢弃新字节、无丢失计数 ✗**（`tx_dropped()` 被用到时计数）。**十进制打印（task-241）**：`console.write(<u8/u16/u32>)` 与轮询模式同一套重复减法算法，把每位 ASCII **入发送队列**（满 ⇒ 丢新字节；空闲 ⇒ 首字节立即启动）；`write(65u8)` 与轮询模式同口径 = 十进制 `65`（原始字节用 `write([65u8])`）。`rx_interrupt` 与 `tx_interrupt` 可同开（一个 ISR 同时处理 RI/TI，先 TI 后 RI）。仅 UART1~4（同 task-206 口径）；其它后端未实现 ⇒ 点名；优先级/嵌套、DMA 未做 ✗；真板未验证 ✗ |
| Uart | `irq_priority` | `u32` | `0` | 中断静态优先级 0..=3（0 最低/3 最高；缺省 0 ⇒ 旧产物逐字节不变）。仅作用于该 UART 的接收/发送中断：UART1→IP/IPH 的 **PS/PSH（B4）**、UART2→IP2/IP2H 的 **PS2/PS2H（B0）**、UART3→IP3/IP3H 的 **PS3/PS3H（B0）**、UART4→IP3/IP3H 的 **PS4/PS4H（B1）**（§12.4 印刷 p.375；4 级编码 PXH:PX=0..3）。**只配置静态优先级位，不建模嵌套抢占/排队时序**（Exec8051 无中断派发；真板未验证 ✗）。其它后端未实现 ⇒ 点名；`every`/Timer0 优先级本批未做 ✗。 |
| I2c | `speed` | `` | — | 总线速率：Standard = 100 kHz、Fast = 400 kHz（I²C-bus Specification UM10204 的两个标准档） |
| I2c | `addr_bits` | `u32` | `7` | 从机地址位数：**7 = 标准 7 位（缺省，旧产物逐字节不变）**、**10 = 10 位地址**（主机侧手工两字节地址阶段：`START + 11110xx0 + 低 8 位`；读方向需**重复起始 SR** + `11110xx1`；地址实参用 u16；**STC8H 手册没有 10 位地址寄存器**，协议按 I²C 标准 NXP UM10204 §3.1.2；**多主机/仲裁/SCL 低超时检测本芯片硬件不支持**，见 stdlib.md）；其它值 ⇒ E8002。8051 已实现；C/AVR/Xtensa 未实现 ⇒ 点名 |
| Spi | `mode` | `u32` | — | SPI 模式 0..3（CPOL/CPHA 组合，Motorola 定义：0 = CPOL0/CPHA0、1 = CPOL0/CPHA1、2 = CPOL1/CPHA0、3 = CPOL1/CPHA1） |
| Spi | `hz` | `u32` | — | SCLK 频率（Hz）。**不是 PWM 频率**：`Pwm` 的 `hz` 与这个是两个不同的东西 |
| Can | `bitrate` | `u32` | — | CAN 总线速率（bit/s），经典 CAN 常用 125k/250k/500k/1M。**声明事实**：本轮无 C 端驱动，宿主档只用 FakeCan；真机档声明即 E8002（见 spec/stdlib.md §2.3） |

## 方法

| 族 | 方法 | 返回 | 说明 |
| --- | --- | --- | --- |
| Gpio | `set(bool)` | `()` |  |
| Gpio | `high()` | `()` |  |
| Gpio | `low()` | `()` |  |
| Gpio | `toggle()` | `()` |  |
| Gpio | `is_high()` | `bool` |  |
| Gpio | `is_low()` | `bool` |  |
| Gpio | `last_write()` | `bool` |  |
| Pwm | `set(u8)` | `()` | 按**百分比**（0–100）设占空比：`high = round(percent·(TOP+1)/100)`；端点 0%/100% 用 GPIO 电平避开 OCR 特例。越界常量 ⇒ E4001；运行期 >100 ⇒ trap |
| Pwm | `set_raw(u16)` | `()` | **直接写比较寄存器值**（跳过百分比换算；用于逐周期细粒度调占空/校准）。`raw` = 该定时器的比较寄存器值，有效范围 `0..=TOP`（AVR Timer0/Timer2 恒 TOP=0xFF；Timer1 TOP=ICR1）。**常量越界 ⇒ E4001 点名有效范围；运行期越界 ⇒ trap（不夹取、不截断）** |
| Pwm | `enable()` | `()` | **恢复 PWM 输出门控**（把比较器重新接到引脚；不改变比较值）。若从未 `set`/`set_raw` ⇒ 以 0% 输出（比较值 = 复位值 0） |
| Pwm | `disable()` | `()` | **关断 PWM 输出**：输出与引脚断开（定时器仍在跑、比较值保留），引脚回到 **GPIO 输出物理低电平**（与 `invert` 无关）；`enable()` 恢复 |
| Pwm | `hz(u32)` | `()` | **运行期改频**（尽量保持当前占空比）。8051：PWMA 边沿对齐、ARR 固定 99（100 级占空比），按 `f_pwm = SYSclk/((PSCR+1)*(ARR+1))` 重算 PSCR，写 PSCRH/PSCRL 影子寄存器（高字节先）+ `EGR.UG` 生效；要求 hz 能整除 `SYSclk/100`（否则常量 ⇒ E8002、运行期 ⇒ 停机 trap，**不四舍五入假装精确**），可达范围约 `[SYSclk/100/65536, SYSclk/100]`；中心对齐/死区/PWMB 未做。C/AVR/Xtensa：未实现 ⇒ E8002 点名（不猜） |
| Pwm | `irq_count()` | `u32` | 读取 PWM 更新中断的累计次数（u32，单调递增；由 ISR 维护的隐藏计数，**本方法不清零**；要「返回并清零」用 `irq_count_reset()`）。8051 已实现（需 `irq = true`，否则 E8002）；其它后端未实现 ⇒ 点名。真板未验证 ✗ |
| Pwm | `irq_count_reset()` | `u32` | **取走计数**（task-235）：返回当前 32 位更新中断累计次数，并立刻把计数清 0（返回的是「上次取走以来」的次数）。8051 已实现（需 `irq = true`，否则 E8002）：`CLR EA` 关中断 → 读 4 字节到目标 → 4 字节清零 → `SETB EA`（读+清不是原子的，关 EA 防 ISR 插入丢计数）；只支持 `let n = …` / `state.n = …` 两个根位置；其它后端未实现 ⇒ 点名。**真板未验证 ✗** |
| PwmPair | `set(u8)` | `()` |  |
| PwmPair | `trip()` | `()` |  |
| PwmPair | `release()` | `()` |  |
| PwmPair | `is_tripped()` | `bool` |  |
| PwmPair | `cbc_active()` | `bool` |  |
| PwmPair | `fault_event()` | `u32` |  |
| PwmPair | `set_raw(u32, u32)` | `()` |  |
| PwmPair | `enable()` | `()` | **8051 已实现（task-258）**：恢复互补对输出门控——`PWMA_ENO` 的 `ENO1P|ENO1N`（B0/B1 ⇒ 0x03，§22.7.2 印刷 p.809；`PWMA_ENO=FEB1H`）**读-改-写**置位（ENO 是多通道共享字节）；不改变比较值。Xtensa 的 MCPWM 口径见 `spec/stdlib.md`；其它后端未实现 ⇒ 点名 |
| PwmPair | `disable()` | `()` | **8051 已实现（task-258）**：关断互补对输出——`PWMA_ENO` 的 `ENO1P|ENO1N`（0x03）**读-改-写**清零（`A & 0xFC`），并把 **PWM1P/PWM1N 两脚拉物理低**（`CLR bit`，P1.0/P1.1 位地址 90H/91H）；与 `invert` 无关、比较值保留、定时器继续跑；`enable()` 恢复。Xtensa 的 MCPWM 口径见 `spec/stdlib.md`；其它后端未实现 ⇒ 点名 |
| PwmPair | `irq_count()` | `u32` | 读取 PWM（互补对）更新中断的累计次数（u32、单调递增、**本方法不清零**；要「返回并清零」用 `irq_count_reset()`）；8051 已实现（与 `Pwm.irq_count()` 共用 PWMA 计数器，要求 `irq = true`，否则 E8002）；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| PwmPair | `irq_count_reset()` | `u32` | **取走计数（返回并清零，task-237）**：返回当前累计次数并清零。8051 已实现（与 `Pwm.irq_count_reset()` 共用同一个 32 位计数 `__zl_pwm_irqs`、同一条 00D3H 向量 ⇒ 同一程序 `Pwm` 与 `PwmPair` 只能一个开 `irq`，否则 E8002 单实例）：`CLR EA` → 读 4 字节到目标 → 4 字节清零 → `SETB EA`（读+清不是原子的，关 EA 防 ISR 插入丢计数）；只支持 `let n = …` / `state.n = …` 两个根位置；其它后端未实现 ⇒ 点名。**真板未验证 ✗** |
| PwmCapture | `read_ticks()` | `u32` |  |
| PwmCapture | `status()` | `u32` |  |
| PwmCapture | `trigger()` | `()` |  |
| PwmCapture | `sync()` | `()` |  |
| Timer | `capture_edge(u32)` | `u32` |  |
| AnalogIn | `read()` | `ctx` |  |
| AnalogIn | `irq_count()` | `u32` | **只读中断计数（peek，task-237）**：返回当前累计的 ADC 完成中断次数，**不清零**（要「返回并清零」用 `irq_count_reset()`）。8051 已实现（需 `irq = true`，否则 E8002）：ADC ISR（002BH）每次转换完成把 32 位隐藏计数 +1（**lazy 插桩**——只有程序里用到 `irq_count()`/`irq_count_reset()` 才分配/维护计数，否则 ISR 字节逐字节不变）；读 4 字节**不是原子快照**（ISR 可能在字节之间插入 ⇒ 可能读到撕裂值；不会丢计数；要强一致用 `irq_count_reset()`，它关 EA）；只支持 `let n = …` / `state.n = …` 两个根位置；其它后端未实现 ⇒ 点名。**真板未验证 ✗** |
| AnalogIn | `irq_count_reset()` | `u32` | **取走 ADC 完成中断计数**（task-235）：返回自上次取走以来的中断次数并清零。8051 已实现（需 `irq = true`，否则 E8002）：ADC ISR（向量 002BH）每次转换完成把 32 位隐藏计数 +1（**lazy 插桩**——只有程序里用到本方法才分配/维护计数，否则 ISR 字节逐字节不变），本方法 `CLR EA` → 读 4 字节 → 4 字节清零 → `SETB EA`；只支持 `let n = …` / `state.n = …` 两个根位置；其它后端未实现 ⇒ 点名。**真板未验证 ✗** |
| AnalogIn | `read_mv()` | `u16` | 单次转换并换算成**毫伏**（`u16`，整数截断）。8051：用内部 1.19V BGV（ADC 通道 15）先反推 VCC 再换算（±1% 未校准、超出 u16 ⇒ 停机 trap，手册 §19 印刷 p.677/p.697）；**`Adc(irq = true)` 下已可用（task-260）**：初始化先做一次**轮询 BGV 校准**（存隐藏槽 `__zl_adc_bgv`），`read_mv()` 只用 ISR 存的 `__zl_adc_latest` 换算（`mV = raw×1190/bgv`）⇒ 运行期不切通道、不打断 ISR 续转；**`continuous = true` 下也已可用（task-261）**：同一份初始化校准（插在续转首次启动之前），`read_mv()` = 一次续转读数 + 同一换算；**`trigger = Pwm` 下也已可用（task-262）**：校准插在 `AdcInitEpwmt` 之前，`read_mv()` = 等一次 TRGO 触发的转换（不写 START）+ 同一换算；三者都**假定 VCC 运行期不变**（校准只做一次）；C 宿主：按**默认 3.3V/12 位**假值换算（`zl_rt.h` 注释写清不是真实 VCC）；C 真机/AVR/Xtensa：缺 VCC/BGV 校准事实 ⇒ `E8002` 点名（不猜）。 |
| Uart | `write(in u8[])` | `()` | **实参类型集合**（`accepts`）：`str` / `u8[]` / `u8` / `u16` / `u32`。前两者按**原始字节**发送；整数按**十进制 ASCII 文本**发送（无前导零，`0` 发 `"0"`；u8/u16/u32 各自按其值域，例如 `console.write(0u8)` 发 1 个字节 `0x30`、`console.write(1000u16)` 发 4 个字节 `"1000"`）。无后缀整数字面量按 `accepts` 里第一个整数类型（`u8`）定型 —— 与「整数没有默认类型」的规则不冲突。 |
| Uart | `write_line(in u8[])` | `()` | **实参类型集合**（`accepts`）：同 `write`（`str` / `u8[]` / u8/u16/u32 整数 → 十进制 ASCII）。行结束符规则**不变**：入队，尾部由运行时追加**行结束符 `\r\n`**（G1 已收口：以前两档运行时都只 write、不发 CRLF，按规范写的驱动在真机上发不出完整命令行）。 |
| Uart | `take_line(inout u8[])` | `u16 | Empty` |  |
| Uart | `take_frame(inout u8[])` | `u16 | Empty` |  |
| Uart | `read()` | `u8 | Empty` |  |
| Uart | `rx_len()` | `u16` |  |
| Uart | `rx_dropped()` | `u32` | **接收方向被丢掉的字节数**（行缓冲/环满、行还没被取走又来字节、没有接收方）。饱和计数（65535 为止），**不静默丢**：应用用它判断“有没有静默丢字节”。不是错误码，读它不清零。**两种模式口径不同（task-239）**：轮询 + 行缓冲 ⇒ 报**行缓冲**丢弃（行满 32 先交付再丢字节，饱和）；`rx_interrupt = true` ⇒ 报**接收环覆盖最旧未读字节**的次数（`u16` 不饱和，65535 后回绕）。**中断模式再叠加行缓冲（`take_line`）时，行满丢弃不进本计数**（本计数仍是环覆盖次数）——如实说明 ✗，要精确区分请只用一种接收方式。 |
| Uart | `tx_dropped()` | `u32` | **发送方向没交出去的字节数**（没有装驱动、发送队列满）。饱和计数、读它不清零。真机档的 `write` 是入队/阻塞直写，队满才会丢；宿主档没有发送队列 ⇒ 恒 0（如实标注，不是“假装支持”）。 |
| Uart | `flush(Duration)` | `Ok | Timeout` |  |
| Uart | `clear_errors()` | `()` |  |
| Uart | `baud(u32)` | `()` | **运行期改波特率**（UART1，常量实参）：**8051 已实现**——按 `baud_12t` 选公式写 `TH1/TL1`（Timer1 模式 2，SMOD=1）：**1T** `256 − round(SYSclk/(16×f))`、**12T** `256 − round(SYSclk/(192×f))`（手册 §16.3.6 印刷 p.555 的 Timer1 模式 2 两行）。**task-259 修 bug**：修前 12T 程序里 `baud()` 误用 1T 公式（写小 12 倍重装值 ⇒ 实际 ≈ f/12，静默错），本批改按 12T 行；**1T 产物逐字节不变**。重装值不在 1..=255 或误差 >2% ⇒ `E8002`（不静默）；运行期非常量实参未做 ✗（要 u32 除法）；`rx_interrupt`/`tx_interrupt` 模式下仍 `E8002` ✗；其它后端未实现 ⇒ 点名；真板未验证 ✗ |
| I2c | `write(u8, in u8[])` | `Ok | Nack | Timeout | ArbitrationLost` | 写事务：`S <addr7>+W <data…> P`。7 位地址；`Ok` = 每字节都被应答，`Nack` = 器件没应答，`Timeout` / `ArbitrationLost` 都是**具名错误**（不静默） 地址可以是 `u8`（7 位，缺省）或 `u16`（仅 `addr_bits = 10` 时；`config` 见配置表）。 |
| I2c | `write_read(u8, in u8[], inout u8[])` | `Ok | Nack | Timeout | ArbitrationLost` | 「写寄存器地址 → **重复起始** → 读回」：`S <addr7>+W <w…> Sr <addr7>+R <r…> P`。器件寄存器读取（AT24C02 一类 EEPROM、传感器寄存器）就靠它 地址可以是 `u8`（7 位，缺省）或 `u16`（仅 `addr_bits = 10` 时；`config` 见配置表）。 |
| I2c | `read(u8, inout u8[])` | `Ok | Nack | Timeout | ArbitrationLost` | 读事务：`S <addr7>+R <data…> P` 地址可以是 `u8`（7 位，缺省）或 `u16`（仅 `addr_bits = 10` 时；`config` 见配置表）。 |
| I2c | `probe(u8)` | `bool` | 地址探测：发一个 `S <addr7>+W P`，有应答为真（不计入数据字节，但**计入事务数**） 地址可以是 `u8`（7 位，缺省）或 `u16`（仅 `addr_bits = 10` 时；`config` 见配置表）。 |
| Spi | `transfer(in u8[], inout u8[])` | `()` | 全双工：长度取**两个缓冲里较短的那个**；MOSI 逐字节取 `in` 缓冲，MISO 逐字节写进 `inout` 缓冲 |
| Spi | `write(in u8[])` | `()` | 只发不收（MOSI 逐字节；MISO 丢弃） |
| Wifi | `scan(inout u8[], inout i16[], inout u32[], u32)` | `u32` | 阻塞扫描一次，**结果写进调用方的缓冲**：`out_ssids` 每 33 字节一格（32 字节 SSID + NUL，`limit` 之后的部分不动）、`out_rssis` 每格一个 dBm、`out_n[0]` = 本次写入的 AP 数（≤ `limit`；`out_n` 传 `u32[1]`）。返回**具名状态码**（0 = 成功，其余见 spec/stdlib.md §2.6）。SSID 是字节串而 ZL 没有字符串类型 ⇒ 串口上的 `ssid="…" rssi=… ch=…` 由芯片 HAL 打（格式化只能在 C 侧做）。**真板未验证**。 |
| Wifi | `join(in u8[], in u8[])` | `u32` | 关联一个 AP 并等 DHCP 拿到地址。凭据来源按优先级：① **构建期注入**（`zl build` 读环境变量 `ZL_WIFI_SSID` / `ZL_WIFI_PASS`，编成 `-DZL_WIFI_SSID="…"` / `-DZL_WIFI_PASS="…"` 传给 C）；② 实参（`ssid` / `pass` 的字节；首个字节为 0 = 空）。**构建期注入存在时实参被忽略** —— 写进源码的凭据不该盖掉环境变量。两者都没有 ⇒ 返回 `ZL_WIFI_ERR_NO_CRED(1)` 并在串口点名「未注入凭据」，**绝不内置默认凭据**。返回具名状态码。 |
| Wifi | `ip()` | `u32` | 当前 STA 的 IPv4 地址，**主机字节序四字节打包**：`a.b.c.d` = `(a<<24)\|(b<<16)\|(c<<8)\|d`；未拿到地址 ⇒ 0（0 不是合法主机地址，所以可以当「没有」）。 |
| Wifi | `rssi()` | `i32` | 已连接 AP 的 RSSI（dBm，负值）；未连接 ⇒ 0（**不编一个数**）。 |
| Wifi | `disconnect()` | `u32` | 断开当前关联。返回**具名状态码**（0 = 已断开）—— 这里没有用 `()`：错误一律具名、不静默。 |
| Wifi | `ap_start(in u8[], in u8[])` | `u32` | **开热点**（`WIFI_MODE_AP`，DHCP 服务器由 esp_netif 的默认 AP 配置提供 ⇒ 热点地址 `192.168.4.1`）。**幂等**：已经在跑就返回 0，不重启射频。凭据来源与 `join` 同一条：① **构建期注入**（`ZL_WIFI_SSID` / `ZL_WIFI_PASS`，注入优先）；② 实参（首个字节 0 = 空）。**密码为空 = 开放热点**（这是明确选择，不是降级失败）；1..7 字节的密码在 WPA2 下非法 ⇒ `ZL_WIFI_ERR_ARG`（**不**截断、**不**补零）。两处都没有 SSID ⇒ `ZL_WIFI_ERR_NO_CRED`。返回具名状态码（芯片包 `drivers.h`）。 |
| Wifi | `ap_stop()` | `u32` | 关掉热点（0 = 已关）。没起来过 ⇒ `ZL_WIFI_ERR_NOT_INIT`。 |
| Wifi | `ap_ip()` | `u32` | 热点自己的 IPv4，**四字节打包**（与 `ip()` 同一个口径；默认 `192.168.4.1` = `0xC0A80401`）；没起来 ⇒ 0。 |
| Wifi | `http_serve(in u8[], u32)` | `u32` | **阻塞**服务一个 HTTP 客户端：`accept` → 读请求行 → 回一页 HTML → 关连接（`listen(1)`、`Connection: close`）。`page` 是完整 HTML 文档的字节（示例用 `const` 的 `str` 字面量）；页面里**第一个** `%count%`（7 字节）会被替换成第二个实参的十进制 —— 这是页面里唯一的动态内容（ZL 没有字符串类型，拼 HTML 只能在 C 侧做）。路径语义：`GET /` 与 `GET /led` 回页面（`/led` **先切 GPIO4** 再回页面）、`GET /favicon.ico` 回 204、其它回 404、非 GET 回 405。返回**具名状态码**（0 = 服务完一次；`ZL_WIFI_ERR_HTTP` = socket/bind/listen/accept/recv/send 失败；`ZL_WIFI_ERR_PEER` = 客户端在发请求前断开；`ZL_WIFI_ERR_NOT_INIT` = 热点还没起来）—— **不是** HTTP 状态码。 |
| Bluetooth | `ble_advertise(in u8[])` | `u32` | 开一条 **BLE 可连接非定向广播**（`ADV_TYPE_IND`，三个信道全开、公共地址），广播数据里带 **Complete Local Name** = 实参的字节（名字上限 26 字节，见芯片包 `drivers.h` 的 `ZL_BT_NAME_MAX`：BLE 广播包 31 字节 − Flags AD 3 − 名字 AD 头 2）。**幂等**：已经在广播就返回 0，不重启射频。空名字 / 超长 ⇒ `ZL_BT_ERR_ARG`（**拒绝而不是截断** —— 截断会让「我设的名字」和「空口上的名字」悄悄不一样）。返回**具名状态码**（0 = 已开始广播）。**手机「蓝牙」列表里出现这个名字**是唯一能证明「真的在发射」的证据；串口那一行只证明「start_advertising 被接受」。 |
| Bluetooth | `advertising()` | `u32` | 广播是否开着：1 = 开（`start_advertising` 返回过 0），0 = 没开。**这是状态查询，不是发射证据** —— 空口上真的在发只有手机扫到才算。 |
| Bluetooth | `stop()` | `u32` | 停广播。返回**具名状态码**（0 = 已停或本来就没开；`ZL_BT_ERR_NOT_INIT` = 控制器还没初始化过）。 |
| Ieee802154 | `tx_broadcast(in u8[])` | `u32` | 发一帧 **802.15.4 数据帧**：2006 版、PAN ID 压缩、短地址，目标 = `0xFFFF` **广播**，PAN `0x1234`、源短地址 `0x1234`、信道 15（与 vendor sdkconfig 里 OpenThread 的那组值一致）。实参是 **MAC 载荷**字节（上限 116 字节 = 125 − MHR 9）；**长度/MHR/序号由芯片 HAL 组**，**FCS 由硬件算**。返回**具名状态码**（0 = 已发出并等到 **TX 完成中断**；`ZL_IEEE802154_ERR_TIMEOUT` = 1 s 内中断没来 —— 如实报，不假装发成功）。组帧的逐字节表见芯片包 `ieee802154.c` 文件头。 |
| Ieee802154 | `channel()` | `u32` | 当前 802.15.4 信道（11..26，默认 15）；射频还没开 ⇒ 0（不编一个数）。 |
| Zigbee | `start_coordinator()` | `u32` | **起来当协调器（ZC）**：初始化 ZBOSS → 注册端点（Basic + Identify）→ 起栈 → 发 BDB 建网请求。**幂等**（已经在跑就返回 0，不重启射频）。**立刻返回**：协议栈的心跳在自己的 FreeRTOS 任务里跑，本调用只等「栈起来了」这个有界标志（3 s）。返回**具名状态码**（0 = `ZL_ZIGBEE_OK`；`ZL_ZIGBEE_ERR_INIT` / `ERR_START` / `ERR_TIMEOUT` 见芯片包 `drivers.h`）。**注意**：返回 0 只说明**栈起来了**；「网形成了没有」看 `role()` / `pan_id()`（BDB 的 network formation 是异步的）。 |
| Zigbee | `role()` | `u32` | 当前 Zigbee 角色，**具名码**（芯片包 `drivers.h` 的 `ZL_ZIGBEE_ROLE_*`）：`0` = 没起栈、`1` = 协调器、`2` = 路由器、`3` = 终端设备、`4` = 其它/无。**0 不是协调器** —— 这样「没开始」与「已经从协调器起来」不会被同一个 0 混淆（ESP 自己的 `esp_zb_nwk_device_type_t` 里 0 就是 COORDINATOR，映射在芯片包里做）。 |
| Zigbee | `pan_id()` | `u32` | 形成网络后的 **PAN ID**（16 位）；还没形成 ⇒ 0（0 不是合法 PAN ID，所以能当「还没有网」）。值来自 `ESP_ZB_BDB_SIGNAL_FORMATION` 信号里对 `esp_zb_get_pan_id()` 的读取，**不是我们编的常数**。 |
| Zigbee | `channel()` | `u32` | 形成网络后的**信道**（11..26）；还没形成 ⇒ 0。建网时给了 11..26 全开的信道掩码（`ESP_ZB_TRANSCEIVER_ALL_CHANNELS_MASK`）⇒ 这个值是 BDB 能量扫描挑出来的，不是写死的。 |
| Thread | `start()` | `u32` | **起一个 Thread 网络并当 leader**：NVS → eventfd 的 VFS → `esp_openthread_init`（片内 802.15.4 射频 + 不接主机）→ `esp_openthread_auto_start`（数据集由协议栈自己生成：随机 PAN ID / 信道 / master key）→ 起一个 FreeRTOS 任务跑 `esp_openthread_launch_mainloop`。**幂等**（已经在跑就返回 0）。**立刻返回**：`esp_openthread_launch_mainloop()` 是「进去不回来」的那个，本调用只等「栈已起」这个有界标志（5 s）。返回**具名状态码**（0 = `ZL_THREAD_OK`；`ZL_THREAD_ERR_INIT` / `ERR_START` / `ERR_TIMEOUT` 见芯片包 `drivers.h`）。**返回 0 只说明栈起来了**：选主是异步的，「是不是 leader」看 `role()`。 |
| Thread | `role()` | `u32` | 当前 Thread 角色，**具名码**（芯片包 `drivers.h` 的 `ZL_THREAD_ROLE_*`）：`0` = 没起来、`1` = detached、`2` = child、`3` = router、`4` = **leader**。值来自 `otThreadGetDeviceRole()`（在 OpenThread 的 API 锁里读）。**0 不是 leader** —— 「没起来」与「起来并且当上 leader」不会被同一个 0 混起来。单节点（没有第二个节点）最终会自己当选 leader：那是 Thread 规范里「唯一的 FTD 自成一个分区」的行为，不需要对端。 |
| Thread | `rloc()` | `u32` | 本机的 **RLOC16**（16 位，`otThreadGetRloc16()`）；栈没起 ⇒ 0。**注意**：0 也可能是一个合法的 RLOC16（leader 的 router id 可以是 0）⇒ 判断「入网没有」看 `role()`，不要把这个 0 当「没有」。 |
| Thread | `channel()` | `u32` | 当前 802.15.4 信道（11..26，`otLinkGetChannel()`）；栈没起 ⇒ 0（0 不是合法信道，可以当「没有」）。这个值是 `esp_openthread_auto_start(NULL)` 让协议栈生成的网络实际用的那个，不是写死的常数。 |
| Dbg | `println()` | `()` | 多参数拼接，**无格式串**：实参可以是字符串字面量（原样打印）、bool（`true`/`false`）或任意宽度整数（按各自宽度转十进制）。一行以 `\r\n` 结束。实参的类型与宽度**在编译期定死**，运行期不解析任何格式串 ⇒ 无格式串漏洞。**发射由 cgen 专门完成**（`Stmt::Dbg` → 逐个实参调 `zl_dbg_str` / `zl_dbg_u64` / `zl_dbg_i64` / `zl_dbg_bool`，最后 `zl_dbg_end` 刷行）；模板只登记用到的运行时入口 |
| Dbg | `print_hex()` | `()` | 十六进制形式：实参必须**成对**（标签字符串 + 整数值，至少一对），按该整数类型的**宽度**定长输出（u8 → 2 位、u16 → 4 位、u32 → 8 位、u64 → 16 位，带 `0x` 前缀；带符号量按位模式打印）。行结束符同 `println` |
| Dbg | `dropped()` | `u32` | **被丢弃的输出计数**：写路径是**有界超时**（最多等有限轮），没有任何接收方时到点丢**整行**并计数，**绝不阻塞主循环**；行缓冲溢出（超过一行的上限）同样按整行丢弃 + 计数处理（不许静默截断） |
| Can | `send(u32, bool, bool, in u8[])` | `Ok | MailboxFull | BusError` | 发一帧：`id`（11/29 位由 ext 选）、`ext`、`rtr`、数据字节。`Ok`=已进发送邮箱；`MailboxFull`=邮箱满（不阻塞）；`BusError`=总线错误/ACK 缺失（**具名错误，不静默重试**）。数组实参与 `Uart.write([..])` 同形 |
| Can | `recv_ready()` | `bool` | 接收 FIFO 里有没有**完整帧**（先 ready 再取，避免半帧/阻塞） |
| Can | `recv_into(inout u8[])` | `u8` | 取一帧的数据字节到缓冲，返回 **dlc**（0 = 没有帧；调用前应查 `recv_ready()`）。id/ext/rtr 用下面的读取器取 |
| Can | `rx_id()` | `u32` | 最近取出的帧 id |
| Can | `rx_dlc()` | `u8` | 最近取出的帧 dlc（0..=8） |
| Can | `rx_flags()` | `u8` | 最近取出的帧标志：bit0=ext、bit1=rtr |
| Can | `recv()` | `CanFrame | Empty` | 取一帧：`Ok(CanFrame)`（FIFO 有帧）或 `Empty`（无帧，不阻塞）。`CanFrame` 是**内置记录**（`id/ext/rtr/len/data[8]`），由运行时构造、应用侧只读。**与 `recv_into/rx_*` 共用同一个接收 FIFO、混用会互相消费**（不会静默重复交付） |
| Can | `last_error()` | `u32` | **错误码快照**（新增 spec 定义，task-176）：返回**最近一次报错的位掩码**，0 = 无错；bit0 = 位错误（bit error）、bit1 = 格式错误（form error）、bit2 = ACK 错误（acknowledgement error）、bit3 = 总线关闭（bus-off）。位定义是**语言层稳定语义**，不是芯片寄存器位；宿主档由 FakeCan 注入（`inject_error(bits)` / `inject_busoff()`），与 `Can.error` 事件共用同一个快照（事件触发时 `last_error()` 可读到同一份）；**真机档**：C 端无芯片 CAN 驱动 ⇒ `Can` 声明级 `E8002` 点名（未做 ✗，真板未验证 ✗） |
| FakeCan | `sent()` | `u32` | 已发送帧数（含失败帧） |
| FakeCan | `sent_id(u32)` | `u32` | 第 i 帧（0 起）的 id；越界**点名停机** |
| FakeCan | `sent_dlc(u32)` | `u8` | 第 i 帧的 dlc |
| FakeCan | `sent_byte(u32, u32)` | `u8` | 第 i 帧的第 j 个数据字节；越界点名停机 |
| FakeCan | `bus_errors()` | `u32` | 被注入的总线错误次数（`error_after` 触发） |
| FakeCan | `inject_error(u32)` | `()` | **注入错误码快照**（FakeCan，task-176）：把 `Can.last_error()` 的快照**替换**为 `bits & 0xF`（0 = 清掉、恢复无错；bit0 位错误 / bit1 格式错误 / bit2 ACK 错误 / bit3 bus-off）。宿主假模型专用；真机档无 FakeCan（`Can` 声明级 E8002） |
| FakeCan | `inject_busoff()` | `()` | **注入 bus-off**（FakeCan，task-176）：把错误码快照置为 bit3（`0x8`，其余位清零），模拟控制器进入总线关闭；再次 `inject_error(0u32)` 可清回无错。宿主假模型专用；真板未验证 ✗ |
| FakeCan | `rx_script(in u8[])` | `()` | 追加接收脚本（扁平帧编码：每帧 `id_b3 id_b2 id_b1 id_b0 flags dlc data[dlc]`） |
| FakeCan | `error_after(u32)` | `()` | 第 n 次发送后注入 BusError（0 = 立即；只影响发送返回，不静默丢失） |
| FakeGpio | `writes()` | `u32` |  |
| FakeGpio | `transitions()` | `u32` |  |
| FakeGpio | `last()` | `bool` |  |
| FakeGpio | `onewire(in u8[])` | `()` |  |
| FakeGpio | `onewire_presence(u16, u16)` | `()` |  |
| FakeGpio | `onewire_wave(in u16[])` | `()` |  |
| FakeAnalog | `reads()` | `u32` |  |
| FakeUart | `bytes()` | `u32` |  |
| FakeUart | `frames()` | `u32` |  |
| FakeUart | `lines()` | `u32` |  |
| FakeUart | `flushes()` | `u32` |  |
| FakeUart | `served()` | `u32` |  |
| FakeUart | `feed(in u8[])` | `()` |  |
| FakeI2c | `transactions()` | `u32` |  |
| FakeI2c | `bytes()` | `u32` |  |
| FakeI2c | `served()` | `u32` |  |
| FakeI2c | `feed(in u8[])` | `()` |  |
| FakeI2c | `nak(u8)` | `()` |  |
| FakeSpi | `transactions()` | `u32` |  |
| FakeSpi | `mosi_bytes()` | `u32` |  |
| FakeSpi | `miso_bytes()` | `u32` |  |
| FakeSpi | `short()` | `u32` |  |
| FakeSpi | `feed(in u8[])` | `()` |  |

### 已声明、尚未实现

下面这些方法**在规范里已经定名**，但实现还没接上：调用它们会报 `E2001`，并附一句「已在 spec/stdlib.md 声明但尚未实现（随 … 落地）」。

| 族 | 方法 | 现状 |
| --- | --- | --- |
| Gpio | `edge_count()` | ⛔ 报 `E2001`（附未实现说明） |
| Gpio | `reset_count()` | ⛔ 报 `E2001`（附未实现说明） |
| PwmPair | `hz()` | ⛔ 报 `E2001`（附未实现说明） |
| PwmCapture | `read_and_clear()` | ⛔ 报 `E2001`（附未实现说明） |
| Uart | `rx_errors()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `ping()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `tcp_connect()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `tcp_send()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `tcp_recv()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `tcp_close()` | ⛔ 报 `E2001`（附未实现说明） |
| Net | `dns_resolve()` | ⛔ 报 `E2001`（附未实现说明） |
| Can | `set_filter()` | ⛔ 报 `E2001`（附未实现说明） |
| Can | `bitrate()` | ⛔ 报 `E2001`（附未实现说明） |

这样开发者不会在「试了才知道」上浪费时间。同名清单也进了[能力矩阵](/reference/capabilities)（由脚本实际编译断言）。


## 事件（`on <事件>`）

事件挂在周期任务里等待外设状态变化：


| 族 | 事件 | 说明 |
| --- | --- | --- |
| Gpio | `on edge` |  |
| AnalogIn | `on conversion` |  |
| Uart | `on rx_line` |  |
| Uart | `on rx_full` |  |
| Uart | `on rx_error` |  |
| Uart | `on tx_empty` |  |
| Uart | `on frame` |  |
| Can | `on frame` |  |
| Can | `on error` |  |

## 引脚能力与冲突

- 芯片包的引脚表声明**能力集合**（`Gpio.Output`、`Adc`、`Pwm`、`Uart.Tx` 等）。
- 把外设绑到能力不支持的引脚 → `E9010`；同一引脚被两个外设占用 → `E9011`。
- 因此「接错引脚」是**编译期**错误，不会留到上电才发作。


## 相关

- [外设与引脚绑定](/language/peripherals)
- [芯片包](/packages/chip) ｜ [板级包](/packages/board)
- [外设与协议（设计）](/design/05-外设与协议)
