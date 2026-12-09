<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 示例导览

仓库里有 **80** 个可运行示例。每个示例都能在**宿主档**直接运行（观察状态与 GPIO 轨迹），也能构建到**真机档**（产出 ELF/BIN）。


## 索引

| 示例 | 关注点 | 宿主档输出 |
| --- | --- | --- |
| [`after-oneshot`](#after-oneshot) | after：一次性延时任务（相对启动时刻，非阻塞）。 | — |
| [`bench-kernel`](#bench-kernel) | 基准内核：只用**两个后端都覆盖**的构造。 | — |
| [`blink`](#blink) | 最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。 | — |
| [`blink-8051`](#blink-8051) | **STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。 | — |
| [`blink-apm32f103c8t6`](#blink-apm32f103c8t6) | APM32F103C8T6（Geehy，STM32F103C8T6 引脚/寄存器兼容）：板载 LED | — |
| [`blink-c3`](#blink-c3) | ESP32-C3（RISC-V 真机档）最小示例。 | — |
| [`blink-c6`](#blink-c6) | ESP32-C6（CH343 USB 串口版）真机示例：**两根 GPIO 交替闪灯** + UART0 每秒一行心跳。 | — |
| [`blink-devebox-g474`](#blink-devebox-g474) | DEV EBOX STM32G474RET6 核心板：点亮板载 LED D1（= PC13，用户真板确认 ✓） | — |
| [`blink-gd32f103c8t6`](#blink-gd32f103c8t6) | gigadevice/gd32f103c8t6 的最小真机档示例：一个 GPIO 输出 + 一路串口心跳。 | — |
| [`blink-gd32vf103cbt6`](#blink-gd32vf103cbt6) | gigadevice/gd32vf103cbt6 的最小真机档示例：把板载 RGB LED 的绿脚按输出用起来 | — |
| [`blink-s3`](#blink-s3) | **ESP32-S3（Xtensa LX7）自研后端的第一个 ZL 程序**：把 GPIO45 拉高 → 拉低 → 拉高。 | — |
| [`blink-stm32f401ccu6`](#blink-stm32f401ccu6) | st/stm32f401ccu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32f407vgt6`](#blink-stm32f407vgt6) | st/stm32f407vgt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32f411ceu6`](#blink-stm32f411ceu6) | st/stm32f411ceu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32g070rbt6`](#blink-stm32g070rbt6) | st/stm32g070rbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32g431cbt6`](#blink-stm32g431cbt6) | st/stm32g431cbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32g474ret6`](#blink-stm32g474ret6) | st/stm32g474ret6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-stm32h743vit6`](#blink-stm32h743vit6) | st/stm32h743vit6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。 | — |
| [`blink-supermini`](#blink-supermini) | ESP32-C3 **SuperMini** 的最小示例（真机档）。 | — |
| [`blink-uno`](#blink-uno) | Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。 | — |
| [`blink-v003`](#blink-v003) | CH32V003（RISC-V 真机档，青稞 V2A / RV32EC）最小示例。 | — |
| [`bme280-c3`](#bme280-c3) | ESP32-C3 上的 **BME280** 最小示例（真机档）。 | — |
| [`divmod`](#divmod) | CH32V003F4P6-EVT-R0（RISC-V 真机档，青稞 V2A / RV32EC）—— `/` 与 `%` 真的能用。 | — |
| [`echo-s3`](#echo-s3) | **ESP32-S3（Xtensa LX7）的 UART0 字节回环**：从 RX 读一个字节，再从 TX 原样写回。 | — |
| [`echo-uno`](#echo-uno) | **Arduino UNO（ATmega328P）串口字节回环**：复位后先打一行 `UNO-ECHO`（带 CRLF）， | — |
| [`gd32vf103-bringup`](#gd32vf103-bringup) | GD32VF103CBT6 真板 **P0 二分固件**：只用 GPIO 忙等翻转，**不用 `every`、不用 UART 驱动**。 | — |
| [`gd32vf103-gpio-sweep`](#gd32vf103-gpio-sweep) | GD32VF103CBT6（LQFP48）**GPIO 扫描固件**：把芯片包声明的 GPIO 逐个用起来， | — |
| [`gd32vf103-hello`](#gd32vf103-hello) | gigadevice/gd32vf103cbt6 的 **第一个能"听见"的固件**：USART0 TX（PA9）115200 8N1。 | — |
| [`gd32vf103-ladder`](#gd32vf103-ladder) | GD32VF103CBT6 真板 **P2 二分灯塔**（第二档）：芯片包里临时插了"里程碑脉冲 + 直接寄存器版 | — |
| [`i2c-s3`](#i2c-s3) | **ESP32-S3（Xtensa LX7）的 I²C 主机样本**：往地址 0x50（常见 24Cxx EEPROM）写「寄存器 0x00 = 0x5A」， | — |
| [`interrupt-counter`](#interrupt-counter) | 中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。 | — |
| [`native-backend`](#native-backend) | 自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。 | — |
| [`print-uno`](#print-uno) | **Arduino UNO 每秒打印递增计数**：复位后先打 `UNO-PRINT`（带 CRLF），之后每 1 s 在 Timer0 | — |
| [`pwm-c3`](#pwm-c3) | ESP32-C3 的 **LEDC/PWM** 最小示例（真机档）。 | — |
| [`pwm-pair-multi-s3`](#pwm-pair-multi-s3) | **ESP32-S3 多对互补 PWM 样本**：MCPWM 多对/多模块（task-60）。 | — |
| [`pwm-pair-s3`](#pwm-pair-s3) | **ESP32-S3 互补 PWM 样本**：MCPWM0 的一对输出（GPIO4 = PWMxA 主输出、GPIO5 = PWMxB 互补输出）， | — |
| [`pwm-s3`](#pwm-s3) | **ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100% | — |
| [`pwm-uno`](#pwm-uno) | **Arduino UNO PWM 呼吸灯**：Timer1 Fast PWM（WGM13:0 = 14，TOP = ICR1）在 **PB1（OC1A）** | — |
| [`record-point`](#record-point) | 记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。 | — |
| [`running-light`](#running-light) | 流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。 | — |
| [`servo-sweep`](#servo-sweep) | zhul/sg90 的最小示例（**真机档**）： | — |
| [`spi-s3`](#spi-s3) | **ESP32-S3（Xtensa LX7）的 SPI 主机样本**：往从机写一个字节（0x9F），再全双工收 3 字节， | — |
| [`stall-watchdog`](#stall-watchdog) | stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。 | — |
| [`street-light`](#street-light) | 路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。 | — |
| [`swd-master-gd32vf103`](#swd-master-gd32vf103) | GD32VF103CBT6 **纯 ZL 的 bit-bang SWD 主机**（`docs/23 §7.2` 的示例）。 | — |
| [`uart-echo`](#uart-echo) | Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。 | — |
| [`uart-event`](#uart-event) | 事件处理器：UART 收到一整行时触发（main 上下文轮询，docs/04 §8）。 | — |
| [`uart-line`](#uart-line) | UART 行缓冲：把一整行取进定长缓冲，再整段发回。 | — |
| [`wokwi-bluepill`](#wokwi-bluepill) | Wokwi（STM32F103C8 / Blue Pill）冒烟示例 —— 本仓库第一份**给真芯片行为**用的固件。 | — |
| [`ws2812-rgb`](#ws2812-rgb) | zhul/ws2812 的最小示例（**真机档**）： | — |
| [`ble-advertise-c6`](#ble-advertise-c6) | ESP32-C6 真机：**BLE 广播** —— 手机蓝牙列表里出现 `ZL-C6-BLE`。 | — |
| [`bme280-rp`](#bme280-rp) | BME280（RP2040 / Pico 1）—— 每 2 秒读一次芯片 ID 与三路原始值，并打印。 | — |
| [`bme280-v003`](#bme280-v003) | CH32V003（RISC-V / RV32EC）上的 **I²C + SPI 最小示例**（真机档）。 | — |
| [`bme280-weather`](#bme280-weather) | bosch/bme280 的最小示例：认器件 → 读标定（26 + 7 字节）→ 每 1s 读 8 字节并补偿。 | — |
| [`dbg-print`](#dbg-print) | zhul/dbg-print —— 目标侧调试打印（R13）示例 | — |
| [`dht11-at-wifi`](#dht11-at-wifi) | ════════════════════════════════════════════════════════════════════════════ | — |
| [`dht22-read`](#dht22-read) | examples/dht22-read —— aosong/dht 的最小示例（DHT22 / AM2302，接 PA1）。 | — |
| [`ds18b20-crc`](#ds18b20-crc) | maxim/ds18b20 的最小示例：**只有纯计算**（CRC 校验 + 温度解码）。 | — |
| [`ds3231-clock`](#ds3231-clock) | maxim/ds3231 的最小示例：每秒从 0x68 块读 7 字节时间，解码出时分秒。 | — |
| [`esp8266-at`](#esp8266-at) | examples/esp8266-at —— ESP8266EX（UART + AT 指令）驱动的**端到端宿主档**示例。 | — |
| [`gps-uart`](#gps-uart) | examples/gps-uart —— GNSS 模块（NEO-6M / ATGM336H）的 UART 用法示例。 | — |
| [`hc-sr04-read`](#hc-sr04-read) | examples/hc-sr04-read —— elecfreaks/hc_sr04 的最小示例（HC-SR04，TRIG=PA1，ECHO=PA6）。 | — |
| [`ieee802154-tx-c6`](#ieee802154-tx-c6) | ESP32-C6 真机：**IEEE 802.15.4 发一帧广播** —— Zigbee / Thread 的无线电底座。 | — |
| [`lora-sx1278`](#lora-sx1278) | examples/lora-sx1278 —— SX1278（安信可 Ra-01 / Ra-02）的 LoRa 用法示例。 | — |
| [`mpu6050-tilt`](#mpu6050-tilt) | invensense/mpu6050 的最小示例：认器件（WHO_AM_I = 0x68）→ 设量程 → 每 100ms 读一组原始值。 | — |
| [`multi-file`](#multi-file) | 多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。 | — |
| [`nfc-mfrc522`](#nfc-mfrc522) | examples/nfc-mfrc522 —— NXP MFRC522（常见 RC522 蓝板）+ MIFARE Classic 1K 卡的用法示例。 | — |
| [`pico-blink`](#pico-blink) | Pico 1 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。 | — |
| [`pico2-blink`](#pico2-blink) | Pico 2 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。 | — |
| [`rotary-encoder`](#rotary-encoder) | examples/rotary-encoder —— alps/rotary_encoder 的最小示例（EC11 类，A=PA0，B=PA1）。 | — |
| [`ssd1306-hello`](#ssd1306-hello) | solomon/ssd1306 的最小示例：上电初始化 → 清屏 → 写 "HELLO"（0x3C）。 | — |
| [`str-demo`](#str-demo) | examples/str-demo —— `str` / `Buf` 两个**语言内建类型**的用法与逐字节验收。 | — |
| [`test-board`](#test-board) | **板级外设 + 宿主测试**：生产代码可以直接驱动板级包导出的外设 | — |
| [`test-double`](#test-double) | zhul/test-double —— 语言级测试替身（`bind`）示例 | — |
| [`thread-c6`](#thread-c6) | ESP32-C6 真机：**Thread（OpenThread）单节点自成一网** —— 判据是串口上的 `role=leader`。 | — |
| [`two-packages`](#two-packages) | 应用包：导入本地依赖包，调用其 pub 函数与常量。 | — |
| [`w25q64-jedec`](#w25q64-jedec) | winbond/w25q64 的最小示例：SPI1（PA5/PA6/PA7）+ PB12 作片选，读 JEDEC ID，再等 BUSY 落。 | — |
| [`wifi-ap-c6`](#wifi-ap-c6) | ESP32-C6 真机：**手机连热点 → 浏览器看网页**（AP + 一条阻塞式 HTTP 应答）。 | — |
| [`wifi-scan`](#wifi-scan) | ESP32-C3 真机：**真的调 WiFi**（esp-idf 的 esp_wifi 栈）—— 扫一遍 AP，把 SSID/RSSI/信道 | — |
| [`zigbee-c6`](#zigbee-c6) | ESP32-C6 真机：**Zigbee 协调器（ZC）自建网络** —— 单板自成一网。 | — |

## 怎么跑

```console
$ zl build --run examples/blink/main.zl                      # 宿主档
$ zl build --target thumbv7m-none-eabi examples/blink/main.zl # 真机档
```


::: tip 预期输出
用 `python3 tools/gen-docs-site.py --with-output` 生成时，本页会附上每个示例**真实运行**的宿主档输出（需要先 `cargo build -p zl`）。
:::


## after-oneshot

after：一次性延时任务（相对启动时刻，非阻塞）。
跑法： zl build --run examples/after-oneshot/main.zy


源码：`examples/after-oneshot/main.zl`


```zl
// after：一次性延时任务（相对启动时刻，非阻塞）。
// 跑法： zl build --run examples/after-oneshot/main.zy
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Boot = {
  stage: u8 = 0
}

every 200ms {
  state.stage = state.stage +% 1
}

after 500ms {
  led.set(true)
}
```


## bench-kernel

基准内核：只用**两个后端都覆盖**的构造。

为什么要单独写一个：要比就得比同一个东西。外设、任务、中断、记录构造、
类型转换目前只有 clang 后端支持（见 /reference/capabilities），比不了。
这里限制在交集里：整数与位运算、局部变量、if/while/loop、函数调用、
状态标量字段、状态数组下标（含运行期越界检查）。
于是这几个数字可以横向对比：体积、构建耗时、执行步数（zl 侧由解释器数）。


源码：`examples/bench-kernel/main.zl`


```zl
// 基准内核：只用**两个后端都覆盖**的构造。
//
// 为什么要单独写一个：要比就得比同一个东西。外设、任务、中断、记录构造、
// 类型转换目前只有 clang 后端支持（见 /reference/capabilities），比不了。
// 这里限制在交集里：整数与位运算、局部变量、if/while/loop、函数调用、
// 状态标量字段、状态数组下标（含运行期越界检查）。
// 于是这几个数字可以横向对比：体积、构建耗时、执行步数（zl 侧由解释器数）。

state S = {
  buf: u16[16] = 0
  acc: u16 = 0
  x: u16 = 1
  y: u16 = 2
}

// 变量下标写数组 + 求和
fn fill_and_sum(n: u16) -> u16 {
  let i: u16 = 0
  while i < n {
    state.buf[i and 15u16] = i
    i = i +% 1
  }
  let j: u16 = 0
  let sum: u16 = 0
  while j < 16u16 {
    sum = sum +% state.buf[j]
    j = j +% 1
  }
  sum
}

// 函数调用链 + 状态字段读写（点逐步走动）
fn bump(d: u16) {
  state.x = state.x +% d
  state.y = state.y +% (d *% 2u16)
}

fn walk(n: u16) -> u16 {
  let i: u16 = 0
  let acc: u16 = 0
  while i < n {
    bump(3u16)
    acc = acc +% state.x +% state.y
    i = i +% 1
  }
  acc
}

// 位运算与移位混合
fn mix_bits(n: u16) -> u16 {
  let i: u16 = 0
  let v: u16 = 1u16
  let k: u16 = 0u16
  while i < n {
    v = (v << 1) xor (v >> 2) xor k
    k = k +% 3u16
    i = i +% 1
  }
  v
}

// `for` 区间循环 + 记录数组式的逐元素累加。
//
// 单独放一条是为了**看住循环变量的寄存器分配**：循环变量若落栈槽，
// 每轮要多两次访存（实测约 +3 条/轮）。`for` 在两个后端的交集里，可以横向比。
fn sum_for(n: u16) -> u16 {
  let acc: u16 = 0u16
  for i in 0u16..n {
    acc = acc +% (i *% 3u16)
  }
  acc
}

// 零参入口：`zl build --backend zl --stats` 会跑它并打印执行步数
fn bench() -> u16 {
  state.acc = fill_and_sum(64u16) +% walk(32u16) +% mix_bits(64u16) +% sum_for(64u16)
  state.acc
}
```


## blink

最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。
跑法： zl build --run examples/blink/main.zy


源码：`examples/blink/main.zl`


```zl
// 最小可运行示例（P1b 后端支持的子集）：读光照 → 决定是否点亮，并输出 PWM 亮度。
// 跑法： zl build --run examples/blink/main.zy
import "zhul/bluepill" as board

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

const DARK_LEVEL: u16 = 30

state Blink = {
  lux: u16 = 120
  bright: u8 = 0
  ticks: u32 = 0
}

fn dark(lux: u16) -> bool {
  lux <= DARK_LEVEL
}

every 100ms {
  state.lux = sun.read()
  state.bright = if dark(state.lux) { 100 } else { 0 }
  state.ticks = state.ticks +% 1
  led.set(dark(state.lux))
  lamp.set(state.bright)
}
```


## blink-8051

**STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。

以前 `zl build --target stc/mcs51` 只会收到一句"还没有 ZL→8051 的下译，请用
`cargo run -p zl-cgen-8051 --example blink8051`"；现在这条链是：

`.zl` → MIR → `zl_cgen_8051::lower`（8051 IR）→ 机器码 → **我们自己的 Intel HEX**
（`target/zl-build/mcs51-release-blink-8051-main/app.{hex,bin,lst}`）

一个外部工具都不调：本机没有 sdcc，LLVM 也完全没有 8051 后端。

这个程序：P3.4 每约「一圈空转」翻转一次（`toggle()` = 一条 `CPL bit`，`B2 B4`；
P3.4 的位地址 = 0xB0 + 4 = 0xB4，STC8H 手册 §10.1 位寻址区 p.834）。
**没有精确周期**：本批不支持 `every` 的软件分频（16 位重装上限 2.73 ms），所以用
软件空转做延时；而且工程里没有板级 `[clock]` ⇒ 连"空转一圈多久"都不该声称。
想要精确闪烁要等 8051 的 Timer0 分频下译（H3 的下一批）。

引脚：芯片包 `[pin.p3_4]`（`port = "3"` / `bit = 4`；`zl_pkg::port_index` 把数字端口
`"0".."5"` 映射成索引 0..5）。这块最小系统板的 P3.4 有没有 LED **未取证**（手册只给
引脚功能；板子原理图不在库里）⇒ **极性/是否点亮都未验证 ✗**。

**未验证 ✗**：本批只到"编译期 + 产物"。STC8H8K64U 的 USB-ISP 烧写链路在 2026-10-20
用**手写的** `blink8051` 验过 INIT/ERASE/WRITE（`zl-stc-usb`），但**这份由 ZL 源码
生成的产物一次都没烧过**，也没有读回能力。


源码：`examples/blink-8051/main.zl`


```zl
// **STC8H8K64U（8051）自研后端接进 `zl build` 的第一个 ZL 程序**（`docs/22` H3）。
//
// 以前 `zl build --target stc/mcs51` 只会收到一句"还没有 ZL→8051 的下译，请用
// `cargo run -p zl-cgen-8051 --example blink8051`"；现在这条链是：
//
//   `.zl` → MIR → `zl_cgen_8051::lower`（8051 IR）→ 机器码 → **我们自己的 Intel HEX**
//   （`target/zl-build/mcs51-release-blink-8051-main/app.{hex,bin,lst}`）
//
// 一个外部工具都不调：本机没有 sdcc，LLVM 也完全没有 8051 后端。
//
// 这个程序：P3.4 每约「一圈空转」翻转一次（`toggle()` = 一条 `CPL bit`，`B2 B4`；
// P3.4 的位地址 = 0xB0 + 4 = 0xB4，STC8H 手册 §10.1 位寻址区 p.834）。
// **没有精确周期**：本批不支持 `every` 的软件分频（16 位重装上限 2.73 ms），所以用
// 软件空转做延时；而且工程里没有板级 `[clock]` ⇒ 连"空转一圈多久"都不该声称。
// 想要精确闪烁要等 8051 的 Timer0 分频下译（H3 的下一批）。
//
// 引脚：芯片包 `[pin.p3_4]`（`port = "3"` / `bit = 4`；`zl_pkg::port_index` 把数字端口
// `"0".."5"` 映射成索引 0..5）。这块最小系统板的 P3.4 有没有 LED **未取证**（手册只给
// 引脚功能；板子原理图不在库里）⇒ **极性/是否点亮都未验证 ✗**。
//
// **未验证 ✗**：本批只到"编译期 + 产物"。STC8H8K64U 的 USB-ISP 烧写链路在 2026-10-20
// 用**手写的** `blink8051` 验过 INIT/ERASE/WRITE（`zl-stc-usb`），但**这份由 ZL 源码
// 生成的产物一次都没烧过**，也没有读回能力。
import "stc/stc8h8k64u" as chip

// P3.4：芯片包 `[pin.p3_4]`（port = "3"、bit = 4）。
periph led: Gpio.Output on chip.p3_4

fn main() {
  loop {
    led.toggle()
    // 软件空转（本批没有 `every` 分频/时基）：只要求"能编出来并真的在转"
    let i: u16 = 0
    while i < 20000u16 {
      i = i + 1u16
    }
  }
}
```


## blink-apm32f103c8t6

APM32F103C8T6（Geehy，STM32F103C8T6 引脚/寄存器兼容）：板载 LED
BluePill 类板子的用户 LED = PC13，低电平点亮 ⇒ 每秒翻转一次（亮 1s / 灭 1s）


源码：`examples/blink-apm32f103c8t6/main.zl`


```zl
// APM32F103C8T6（Geehy，STM32F103C8T6 引脚/寄存器兼容）：板载 LED
// BluePill 类板子的用户 LED = PC13，低电平点亮 ⇒ 每秒翻转一次（亮 1s / 灭 1s）
import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13

state Beat = { n: u32 = 1 }

every 500ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-c3

ESP32-C3（RISC-V 真机档）最小示例。

跑法：
zl build --release --target zhul/rv32imc \
--cc /opt/homebrew/opt/llvm/bin/clang examples/blink-c3/main.zl

走**板级包** `espressif/esp32c3_devkitm_1`（就像 Arm 那边走 `zhul/bluepill`）：
芯片引脚绑定与板级说明都在板级包里，示例只写业务逻辑。

板载 RGB LED（GPIO8）是 **WS2812 单总线器件**：本示例把它的数据线绑成普通
`Gpio.Output` 并跟着节拍翻转 —— 这样"引脚能力链 + GPIO 驱动"是真的被编进去、被调用；
但**不会得到可控的颜色**（WS2812 协议驱动未实现，见板级包 SOURCE）。


源码：`examples/blink-c3/main.zl`


```zl
// ESP32-C3（RISC-V 真机档）最小示例。
//
// 跑法：
//   zl build --release --target zhul/rv32imc \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-c3/main.zl
//
// 走**板级包** `espressif/esp32c3_devkitm_1`（就像 Arm 那边走 `zhul/bluepill`）：
// 芯片引脚绑定与板级说明都在板级包里，示例只写业务逻辑。
//
// 板载 RGB LED（GPIO8）是 **WS2812 单总线器件**：本示例把它的数据线绑成普通
// `Gpio.Output` 并跟着节拍翻转 —— 这样"引脚能力链 + GPIO 驱动"是真的被编进去、被调用；
// 但**不会得到可控的颜色**（WS2812 协议驱动未实现，见板级包 SOURCE）。
import "espressif/esp32c3_devkitm_1" as board

periph rgb: Gpio.Output on board.led1

state Beat = {
  // 一闪一闪的计数：每 100ms 一拍，由 SYSTIMER 的周期告警中断推进
  n: u32 = 1
  lit: bool = false
}

every 100ms {
  state.n = state.n +% 1
  state.lit = state.n % 2u32 == 0u32
  rgb.set(state.lit)
}
```


## blink-c6

ESP32-C6（CH343 USB 串口版）真机示例：**两根 GPIO 交替闪灯** + UART0 每秒一行心跳。

跑法：
target/release/zl build --release --target zhul/rv32imac \
--cc /opt/homebrew/opt/llvm/bin/clang examples/blink-c6/main.zl
target/release/zl flash examples/blink-c6/target/zl-build/<…>/app.espimage.bin \
--probe zhul/esp32c6-serial --port /dev/cu.usbmodem5CCD0033801

## 为什么是 GPIO4 / GPIO5

本机**没有**这块板的原理图，也没有厂商板级定义 ⇒ 按任务约定用"安全的排针脚"，
并且把"为什么安全"的来源写出来：
· **避开 GPIO12/GPIO13**：C6 的 USB-Serial/JTAG 在 D-/D+（esptool v4.8.1
`targets/esp32c6.py:227-233` 的 `check_spi_connection()` 原文：
"GPIO pins 12 and 13 are used by USB-Serial/JTAG"）；
· **避开 GPIO16/GPIO17**：本示例的控制台（`periph console`）在这两个脚上；
出厂 IDF v5.2 引导日志就是从这条 CH343 串口出来的（真板实测）；
· **避开 GPIO8**：这颗板的板载可寻址 LED 在 GPIO8 —— 出厂固件的日志
`I (301) gpio: GPIO[8]| …` 与 `example: Example configured to blink addressable
LED!` 是**真板实测**；而 WS2812 是单总线器件，普通电平翻转点不亮它（C3 同款结论）。
· GPIO4 / GPIO5 是普通排针脚，接两颗 LED（各串 330Ω 到 GND）即可看到交替闪烁。
**未核实**：C6 的 strapping 脚（GPIO8/9/15）在开源资料里的说法 —— 本机没有 TRM，
所以"4/5 不碰 strapping"这句**不作为事实**，只作为选脚理由的一部分；真要换脚，
改下面的 `on chip.gpio<X>` 即可（`chip.toml` 里 GPIO0..30 都标了 `Gpio.Output`）。

## 为什么不用 `every 500ms`

C6 的芯片包**没有节拍中断**：SYSTIMER 与中断矩阵的基址本机没有出处（没有 C6 的
`soc/systimer_reg.h`、`soc/interrupt_matrix_reg.h`，也没有 C6 的 SVD），所以
`zl_chip_tick_init` 只关看门狗、不启动定时器 ⇒ `zl_tick_ms` 不走，`every` 永远不会触发。
这里用 `loop` + `busy_wait_us`（下层是 ROM 的 `ets_delay_us`，rom.ld:31）把同样的
"交替闪灯"做出来 —— **阻塞延时**而不是周期任务。这是本示例与 C3 版最实质的差别，
不是风格差异（见芯片包 `drivers.h` 的说明）。


源码：`examples/blink-c6/main.zl`


```zl
// ESP32-C6（CH343 USB 串口版）真机示例：**两根 GPIO 交替闪灯** + UART0 每秒一行心跳。
//
// 跑法：
//   target/release/zl build --release --target zhul/rv32imac \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-c6/main.zl
//   target/release/zl flash examples/blink-c6/target/zl-build/<…>/app.espimage.bin \
//     --probe zhul/esp32c6-serial --port /dev/cu.usbmodem5CCD0033801
//
// ## 为什么是 GPIO4 / GPIO5
//
// 本机**没有**这块板的原理图，也没有厂商板级定义 ⇒ 按任务约定用"安全的排针脚"，
// 并且把"为什么安全"的来源写出来：
//   · **避开 GPIO12/GPIO13**：C6 的 USB-Serial/JTAG 在 D-/D+（esptool v4.8.1
//     `targets/esp32c6.py:227-233` 的 `check_spi_connection()` 原文：
//     "GPIO pins 12 and 13 are used by USB-Serial/JTAG"）；
//   · **避开 GPIO16/GPIO17**：本示例的控制台（`periph console`）在这两个脚上；
//     出厂 IDF v5.2 引导日志就是从这条 CH343 串口出来的（真板实测）；
//   · **避开 GPIO8**：这颗板的板载可寻址 LED 在 GPIO8 —— 出厂固件的日志
//     `I (301) gpio: GPIO[8]| …` 与 `example: Example configured to blink addressable
//     LED!` 是**真板实测**；而 WS2812 是单总线器件，普通电平翻转点不亮它（C3 同款结论）。
//   · GPIO4 / GPIO5 是普通排针脚，接两颗 LED（各串 330Ω 到 GND）即可看到交替闪烁。
//   **未核实**：C6 的 strapping 脚（GPIO8/9/15）在开源资料里的说法 —— 本机没有 TRM，
//   所以"4/5 不碰 strapping"这句**不作为事实**，只作为选脚理由的一部分；真要换脚，
//   改下面的 `on chip.gpio<X>` 即可（`chip.toml` 里 GPIO0..30 都标了 `Gpio.Output`）。
//
// ## 为什么不用 `every 500ms`
//
// C6 的芯片包**没有节拍中断**：SYSTIMER 与中断矩阵的基址本机没有出处（没有 C6 的
// `soc/systimer_reg.h`、`soc/interrupt_matrix_reg.h`，也没有 C6 的 SVD），所以
// `zl_chip_tick_init` 只关看门狗、不启动定时器 ⇒ `zl_tick_ms` 不走，`every` 永远不会触发。
// 这里用 `loop` + `busy_wait_us`（下层是 ROM 的 `ets_delay_us`，rom.ld:31）把同样的
// "交替闪灯"做出来 —— **阻塞延时**而不是周期任务。这是本示例与 C3 版最实质的差别，
// 不是风格差异（见芯片包 `drivers.h` 的说明）。
import "espressif/esp32c6" as chip

periph led_a: Gpio.Output on chip.gpio4
periph led_b: Gpio.Output on chip.gpio5
periph console: Uart(baud = 115_200) on chip.gpio16

state Beat = {
  // 500 ms 一拍；偶数拍 = A 亮，奇数拍 = B 亮
  n: u32 = 0
}

fn main() {
  // 第一行：CPU 在跑、ROM 控制台可用、GPIO 初始化没停机（它在真板上就是这 12 个字节）
  console.write("C6-BOOT-OK\r\n")
  state.n = 0
  loop {
    let even = state.n % 2u32 == 0u32
    led_a.set(even)
    led_b.set(state.n % 2u32 == 1u32)
    // 每两拍（= 1 s）一行心跳；`Uart.write` 只收 `u8[]`/`str`，所以这里只发固定串
    if even {
      console.write("C6-ALIVE\r\n")
    }
    busy_wait_us(500_000u32)
    state.n = state.n +% 1u32
  }
}
```


## blink-devebox-g474

DEV EBOX STM32G474RET6 核心板：点亮板载 LED D1（= PC13，用户真板确认 ✓）
跑法：zl build --release --target thumbv7em-none-eabihf \
--cc /opt/homebrew/opt/llvm/bin/clang examples/blink-devebox-g474/main.zl


源码：`examples/blink-devebox-g474/main.zl`


```zl
// DEV EBOX STM32G474RET6 核心板：点亮板载 LED D1（= PC13，用户真板确认 ✓）
// 跑法：zl build --release --target thumbv7em-none-eabihf \
//         --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-devebox-g474/main.zl
import "st/stm32g474ret6" as chip

// 板载 LED D1 接 PC13（板级事实见 packages/board/devebox/stm32g474ret6/SOURCE）
periph led: Gpio.Output on chip.pc13

state Beat = { n: u32 = 1 }

every 500ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-gd32f103c8t6

gigadevice/gd32f103c8t6 的最小真机档示例：一个 GPIO 输出 + 一路串口心跳。

为什么把串口也放进来（而不是只点灯）：这块板**手上没有**（本机既没有 GD32F103
也没有 ST-Link），"灯亮没亮"没人能看；串口这一路能把两件事分开 ——
ZL-BOOT-OK  ← `fn main` 的第一条语句：时钟/HXTAL/GPIO 复用/USART0 都配好了
TICK        ← `every 1s` 的心跳：SysTick 1ms 节拍 + 调度器都在跑（`state.n` 每秒 +1）
一行 `TICK` 都没有 ⇒ 先怀疑板级 `[clock]` 的 8MHz 晶振（芯片包在 HXTAL 不起振时
**点名停机**，文案是 `时钟：HXTAL 未起振（检查板级 [clock] 的 hse_hz 与板载晶振）`）。

跑法（Arm，本机 clang 自带 thumbv7m 后端）：
../../target/debug/zl build --target thumbv7m-none-eabi \
-o target/zl-build/app.elf main.zl

**PA5 不是"板载 LED"** —— 板载 LED 是板级包的事实，而这颗板没有原理图
（`packages/board/gigadevice/gd32f103c8t6_core/SOURCE` §5 一根 LED 脚都不写）。
这里只是把 PA5 当普通输出脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链。
PA9 = USART0_TX（数据手册 Table 2-8 印刷 p.43 的 `USART0_TX`），PA10 = RX 由驱动一起配。


源码：`examples/blink-gd32f103c8t6/main.zl`


```zl
// gigadevice/gd32f103c8t6 的最小真机档示例：一个 GPIO 输出 + 一路串口心跳。
//
// 为什么把串口也放进来（而不是只点灯）：这块板**手上没有**（本机既没有 GD32F103
// 也没有 ST-Link），"灯亮没亮"没人能看；串口这一路能把两件事分开 ——
//   ZL-BOOT-OK  ← `fn main` 的第一条语句：时钟/HXTAL/GPIO 复用/USART0 都配好了
//   TICK        ← `every 1s` 的心跳：SysTick 1ms 节拍 + 调度器都在跑（`state.n` 每秒 +1）
// 一行 `TICK` 都没有 ⇒ 先怀疑板级 `[clock]` 的 8MHz 晶振（芯片包在 HXTAL 不起振时
// **点名停机**，文案是 `时钟：HXTAL 未起振（检查板级 [clock] 的 hse_hz 与板载晶振）`）。
//
// 跑法（Arm，本机 clang 自带 thumbv7m 后端）：
//   ../../target/debug/zl build --target thumbv7m-none-eabi \
//     -o target/zl-build/app.elf main.zl
//
// **PA5 不是"板载 LED"** —— 板载 LED 是板级包的事实，而这颗板没有原理图
// （`packages/board/gigadevice/gd32f103c8t6_core/SOURCE` §5 一根 LED 脚都不写）。
// 这里只是把 PA5 当普通输出脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链。
// PA9 = USART0_TX（数据手册 Table 2-8 印刷 p.43 的 `USART0_TX`），PA10 = RX 由驱动一起配。
import "gigadevice/gd32f103c8t6_core" as board
import "gigadevice/gd32f103c8t6" as chip

periph led: Gpio.Output on chip.pa5
periph console: Uart(baud = 115_200) on chip.pa9

state Beat = {
  n: u32 = 0
}

fn main() {
  // 第一行：CPU 在跑、时钟初始化没停机、GPIO 复用与 USART0 的 8N1 都成功
  console.write("ZL-BOOT-OK\r\n")
}

every 1s {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32) // 每秒翻转一次 PA5（有示波器/万用表时能看出 0.5Hz）
  // 心跳：每秒一行（`Uart.write` 只收 `u8[]`/`str`；要打数字用 `Buf`，本示例不引它）
  console.write("TICK\r\n")
}
```


## blink-gd32vf103cbt6

gigadevice/gd32vf103cbt6 的最小真机档示例：把板载 RGB LED 的绿脚按输出用起来
（周期任务 + 引脚链路）。

跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/rv32imac --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-gd32vf103cbt6/main.zl

走**板级包** `sipeed/longan_nano`（就像 Arm 那边走 `zhul/bluepill`）：
• 板级 `[clock]`：板载 8MHz 晶振 → 目标主频 8MHz（HXTAL 直连）—— 这颗核的系统时基是
核内 SysTimer（`0xD1000000`），**计数频率 = 核心时钟 / 4**（厂商 `n200_timer.h` 的
`TIMER_FREQ`），没有板级 `[clock]` 就算不出重装值，`zl build` 会在**构建期**点名报错
（E9104）；芯片包用 `ZL_CHIP_REQUIRES_BOARD_CLOCK` 声明了这一点；
• 板级引脚名：绿灯在 **PA1**（板级包的事实，来源见它自己的 SOURCE）。
只 import 板级包：芯片包由它传递依赖进来（一次构建至多一个 chip 包 —— 见 E9132）。


源码：`examples/blink-gd32vf103cbt6/main.zl`


```zl
// gigadevice/gd32vf103cbt6 的最小真机档示例：把板载 RGB LED 的绿脚按输出用起来
//（周期任务 + 引脚链路）。
//
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/rv32imac --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-gd32vf103cbt6/main.zl
//
// 走**板级包** `sipeed/longan_nano`（就像 Arm 那边走 `zhul/bluepill`）：
//   • 板级 `[clock]`：板载 8MHz 晶振 → 目标主频 8MHz（HXTAL 直连）—— 这颗核的系统时基是
//     核内 SysTimer（`0xD1000000`），**计数频率 = 核心时钟 / 4**（厂商 `n200_timer.h` 的
//     `TIMER_FREQ`），没有板级 `[clock]` 就算不出重装值，`zl build` 会在**构建期**点名报错
//     （E9104）；芯片包用 `ZL_CHIP_REQUIRES_BOARD_CLOCK` 声明了这一点；
//   • 板级引脚名：绿灯在 **PA1**（板级包的事实，来源见它自己的 SOURCE）。
// 只 import 板级包：芯片包由它传递依赖进来（一次构建至多一个 chip 包 —— 见 E9132）。
import "sipeed/longan_nano" as board

periph led: Gpio.Output on board.led_g // 板载 RGB LED 的绿（高电平点亮）

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-s3

**ESP32-S3（Xtensa LX7）自研后端的第一个 ZL 程序**：把 GPIO45 拉高 → 拉低 → 拉高。

这不是"完整固件"（没有启动代码与 ESP 应用镜像头，见 `docs/23 §7.4`），而是
**下译链路的端到端样本**：`zl build --target espressif/xtensa-lx7` 会走
`zl-cgen-xtensa::mir_lower`（自研后端），产出：

· `target/zl-build/xtensa-release-blink-s3-main/app.hex` —— 自算 Intel HEX
· `app.bin` —— 同字节的扁平镜像
· `app.lst` —— 地址 + 24 位指令字的清单（便于逐条核对）

生成的东西（每一处都有出处）：

1. `fn main` 入口：`IO_MUX_GPIOn_REG` 写入 0x1A00
（`MCU_SEL=1` 选 GPIO 功能 / `FUN_DRV=2` ~20 mA / `FUN_IE=1` 允许读回；
ESP32-S3 TRM v1.8 §6.5 物理页 477 + Register 6.36 物理页 514–515）
2. `GPIO_ENABLE1_W1TS`（GPIO32~48 组）把第 13 位置 1 ⇒ GPIO45 输出使能（TRM p.496）
3. `led.high()` → `GPIO_OUT1_W1TS`；`led.low()` → `GPIO_OUT1_W1TC`（TRM p.496）

引脚：GPIO45 在芯片包 `[pin.gpio45]`（port = "B"、bit = 13，合成映射 B→32+n）；
板上它引到排针（DevKitC-1 的原理图还没入库 ⇒ 具体排针编号**未取证**）。

另外还会往 **UART0**（GPIO43，115200 8N1 —— 波特率由 ROM/二级引导配好，本后端不碰
`UART_CLKDIV`）打一行 `S3-OK\r\n`：这是自研 Xtensa 后端的第一个"能听见"的输出
（`UART_FIFO_REG` 写字节 ＋ 轮询 `UART_STATUS.TXFIFO_CNT`，出处见
`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `UartFacts`：TRM 物理页 928 / 961 / 494）。

**未验证 ✗**：本机没有 ESP32-S3 真板，也没有可烧的应用镜像头 ⇒ 这段一次都没在真板上跑过；
证据只有"产物 + 指令清单 + 宿主解释器对拍"（`crates/zl/tests/xtensa_build.rs` 与
`crates/zl-cgen-xtensa` 的 100 条测试）。


源码：`examples/blink-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）自研后端的第一个 ZL 程序**：把 GPIO45 拉高 → 拉低 → 拉高。
//
// 这不是"完整固件"（没有启动代码与 ESP 应用镜像头，见 `docs/23 §7.4`），而是
// **下译链路的端到端样本**：`zl build --target espressif/xtensa-lx7` 会走
// `zl-cgen-xtensa::mir_lower`（自研后端），产出：
//
//   · `target/zl-build/xtensa-release-blink-s3-main/app.hex` —— 自算 Intel HEX
//   · `app.bin` —— 同字节的扁平镜像
//   · `app.lst` —— 地址 + 24 位指令字的清单（便于逐条核对）
//
// 生成的东西（每一处都有出处）：
//
//   1. `fn main` 入口：`IO_MUX_GPIOn_REG` 写入 0x1A00
//      （`MCU_SEL=1` 选 GPIO 功能 / `FUN_DRV=2` ~20 mA / `FUN_IE=1` 允许读回；
//       ESP32-S3 TRM v1.8 §6.5 物理页 477 + Register 6.36 物理页 514–515）
//   2. `GPIO_ENABLE1_W1TS`（GPIO32~48 组）把第 13 位置 1 ⇒ GPIO45 输出使能（TRM p.496）
//   3. `led.high()` → `GPIO_OUT1_W1TS`；`led.low()` → `GPIO_OUT1_W1TC`（TRM p.496）
//
// 引脚：GPIO45 在芯片包 `[pin.gpio45]`（port = "B"、bit = 13，合成映射 B→32+n）；
// 板上它引到排针（DevKitC-1 的原理图还没入库 ⇒ 具体排针编号**未取证**）。
//
// 另外还会往 **UART0**（GPIO43，115200 8N1 —— 波特率由 ROM/二级引导配好，本后端不碰
// `UART_CLKDIV`）打一行 `S3-OK\r\n`：这是自研 Xtensa 后端的第一个"能听见"的输出
// （`UART_FIFO_REG` 写字节 ＋ 轮询 `UART_STATUS.TXFIFO_CNT`，出处见
// `crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `UartFacts`：TRM 物理页 928 / 961 / 494）。
//
// **未验证 ✗**：本机没有 ESP32-S3 真板，也没有可烧的应用镜像头 ⇒ 这段一次都没在真板上跑过；
// 证据只有"产物 + 指令清单 + 宿主解释器对拍"（`crates/zl/tests/xtensa_build.rs` 与
// `crates/zl-cgen-xtensa` 的 100 条测试）。
import "espressif/esp32s3" as chip

// GPIO45：芯片包 `[pin.gpio45]`（TRM p.496 的 GPIO0~48 表；B 组 = GPIO32~48）。
periph led: Gpio.Output on chip.gpio45

// UART0 的 TX 脚 = GPIO43（芯片包 `[pin.u0txd]`；IO_MUX Function 0 = U0TXD，TRM p.494）。
periph console: Uart(baud = 115_200) on chip.u0txd

fn main() {
  console.write("S3-OK\r\n")
  led.high()
  led.low()
  led.high()
}
```


## blink-stm32f401ccu6

st/stm32f401ccu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f401ccu6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f401ccu6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32f401ccu6/main.zl`


```zl
// st/stm32f401ccu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f401ccu6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f401ccu6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32f401ccu6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32f407vgt6

st/stm32f407vgt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f407vgt6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f407vgt6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32f407vgt6/main.zl`


```zl
// st/stm32f407vgt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f407vgt6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f407vgt6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32f407vgt6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32f411ceu6

st/stm32f411ceu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f411ceu6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f411ceu6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32f411ceu6/main.zl`


```zl
// st/stm32f411ceu6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32f411ceu6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32f411ceu6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32f411ceu6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32g070rbt6

st/stm32g070rbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m0plus examples/blink-stm32g070rbt6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m0plus --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g070rbt6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32g070rbt6/main.zl`


```zl
// st/stm32g070rbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m0plus examples/blink-stm32g070rbt6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m0plus --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g070rbt6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32g070rbt6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32g431cbt6

st/stm32g431cbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32g431cbt6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g431cbt6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32g431cbt6/main.zl`


```zl
// st/stm32g431cbt6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32g431cbt6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g431cbt6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32g431cbt6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32g474ret6

st/stm32g474ret6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32g474ret6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g474ret6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32g474ret6/main.zl`


```zl
// st/stm32g474ret6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m4f examples/blink-stm32g474ret6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m4f --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32g474ret6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32g474ret6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-stm32h743vit6

st/stm32h743vit6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。

跑法（Arm）：zl build --target zhul/cortex-m7 examples/blink-stm32h743vit6/main.zl
跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
zl build --target zhul/cortex-m7 --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32h743vit6/main.zl

注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。


源码：`examples/blink-stm32h743vit6/main.zl`


```zl
// st/stm32h743vit6 的最小真机档示例：把一颗普通 GPIO 引脚按输出用起来（周期任务 + 引脚链路）。
//
// 跑法（Arm）：zl build --target zhul/cortex-m7 examples/blink-stm32h743vit6/main.zl
// 跑法（RISC-V，本机需要带 riscv32 后端的 clang）：
//   zl build --target zhul/cortex-m7 --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-stm32h743vit6/main.zl
//
// 注意：**这颗引脚不是"板载 LED"** —— 板载 LED 是板级包的事实，不是芯片包的事实。
// 这里只是把 PA5 当输出引脚用，验证「[pin.*] 能力 → 引脚描述符 → GPIO 驱动」这条链真的编进去了。
import "st/stm32h743vit6" as chip

periph led: Gpio.Output on chip.pa5

state Beat = {
  n: u32 = 1
}

every 100ms {
  state.n = state.n +% 1
  led.set(state.n % 2u32 == 0u32)
}
```


## blink-supermini

ESP32-C3 **SuperMini** 的最小示例（真机档）。

跑法（RISC-V 需要带 riscv32 后端的 clang）：
zl build --release --target zhul/rv32imc \
--cc /opt/homebrew/opt/llvm/bin/clang examples/blink-supermini/main.zl

与 `blink-c3`（DevKitM-1）的区别在于**板级事实**：SuperMini 的板载 LED 是普通 LED
（GPIO8，**低电平点亮**），所以这里用 `active_low = true` 的 `Gpio.Output`；
DevKitM-1 的 GPIO8 是 WS2812 的数据线，不能这样点。两块板的差异写在各自包的 SOURCE 里。


源码：`examples/blink-supermini/main.zl`


```zl
// ESP32-C3 **SuperMini** 的最小示例（真机档）。
//
// 跑法（RISC-V 需要带 riscv32 后端的 clang）：
//   zl build --release --target zhul/rv32imc \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-supermini/main.zl
//
// 与 `blink-c3`（DevKitM-1）的区别在于**板级事实**：SuperMini 的板载 LED 是普通 LED
// （GPIO8，**低电平点亮**），所以这里用 `active_low = true` 的 `Gpio.Output`；
// DevKitM-1 的 GPIO8 是 WS2812 的数据线，不能这样点。两块板的差异写在各自包的 SOURCE 里。
import "espressif/esp32c3_supermini" as board

periph led: Gpio.Output(active_low = true) on board.led1

state Blink = {
  n: u32 = 0
  lit: bool = false
}

every 500ms {
  state.n = state.n +% 1
  state.lit = state.lit == false
  led.set(state.lit)
}
```


## blink-uno

Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。

为什么把两件事放在一起：一块 UNO 上"灯闪"只证明 GPIO 与定时器，"串口有字"只证明
USART 与波特率；两条都通，才说明**整台机器**通了（时钟真的在 16 MHz 跑、向量表/ISR
是对的、AVR 的机器码是这个后端发的、HEX 是它自己算的、烧写器是自己的 STK500）。

跑法（**不调 avr-gcc / avr-objcopy**：机器码与 Intel HEX 都由 zl-cgen-avr 出）：
zl build --target zhul/avr examples/blink-uno/main.zl          # 在仓库根跑
cd examples/blink-uno                                             # 烧写在这里跑：
zl probe flash ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
zl probe verify ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
（为什么烧写要在示例目录里跑：探针从**最近的 zl.toml** 的依赖里找芯片包，
`[boot.stk500]` 的页大小/波特率/签名都在那里 —— 在仓库根没有清单，就没有芯片事实。）

串口读回：115200 8N1（`screen /dev/cu.usbserial-1110 115200` 或任意串口工具）
预期：每 0.5 s 翻一次 D13，每秒一行 `UNO-ALIVE`。

引脚与事实的来源：
· **D13 = PB5**：Schematic Rev3 的 D13 网络 + ArduinoCore-avr `pins_arduino.h`
的 `LED_BUILTIN = 13`（见 packages/board/arduino/uno/zl.toml 的注释）；
· **PD1 = TXD、PD0 = RXD**：ATmega328P 数据手册 p.3 的引脚表（芯片包的 `[boot.stk500]`
里也是这两条）；板载 ATmega16U2 把它转成 USB 串口，所以一根 USB 线就够；
· **16 MHz**：板级包 `[clock] sysclk_hz`（板载 Y1 晶振）。


源码：`examples/blink-uno/main.zl`


```zl
// Arduino UNO（ATmega328P）最小可上板示例：**D13 每 0.5 s 翻转** + **USART0 每秒打印**。
//
// 为什么把两件事放在一起：一块 UNO 上"灯闪"只证明 GPIO 与定时器，"串口有字"只证明
// USART 与波特率；两条都通，才说明**整台机器**通了（时钟真的在 16 MHz 跑、向量表/ISR
// 是对的、AVR 的机器码是这个后端发的、HEX 是它自己算的、烧写器是自己的 STK500）。
//
// 跑法（**不调 avr-gcc / avr-objcopy**：机器码与 Intel HEX 都由 zl-cgen-avr 出）：
//   zl build --target zhul/avr examples/blink-uno/main.zl          # 在仓库根跑
//   cd examples/blink-uno                                             # 烧写在这里跑：
//   zl probe flash ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   zl probe verify ../../target/zl-build/avr-debug-blink-uno-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   （为什么烧写要在示例目录里跑：探针从**最近的 zl.toml** 的依赖里找芯片包，
//     `[boot.stk500]` 的页大小/波特率/签名都在那里 —— 在仓库根没有清单，就没有芯片事实。）
//
//   串口读回：115200 8N1（`screen /dev/cu.usbserial-1110 115200` 或任意串口工具）
//   预期：每 0.5 s 翻一次 D13，每秒一行 `UNO-ALIVE`。
//
// 引脚与事实的来源：
//   · **D13 = PB5**：Schematic Rev3 的 D13 网络 + ArduinoCore-avr `pins_arduino.h`
//     的 `LED_BUILTIN = 13`（见 packages/board/arduino/uno/zl.toml 的注释）；
//   · **PD1 = TXD、PD0 = RXD**：ATmega328P 数据手册 p.3 的引脚表（芯片包的 `[boot.stk500]`
//     里也是这两条）；板载 ATmega16U2 把它转成 USB 串口，所以一根 USB 线就够；
//   · **16 MHz**：板级包 `[clock] sysclk_hz`（板载 Y1 晶振）。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// D13 的 LED（板载，PB5）
periph led: Gpio.Output on chip.pb5
// USART0 的 TX（PD1）。RX（PD0）由芯片的 USART0 一起配，本示例只发不收。
periph console: Uart(baud = 115_200) on chip.pd1

// 两个不同周期共用一个 Timer0 溢出中断：
//   基准周期取能被 500 与 1000 整除的最大 d（= 10 ms），
//   500 ms = 50 次溢出、1 s = 100 次溢出，各带一个 SRAM 软件计数器。
every 500ms {
  led.toggle()
}

every 1s {
  console.write("UNO-ALIVE\r\n")
}
```


## blink-v003

CH32V003（RISC-V 真机档，青稞 V2A / RV32EC）最小示例。

跑法：
zl build --target zhul/rv32ec --cc /opt/homebrew/opt/llvm/bin/clang \
examples/blink-v003/main.zl

这条路要三样东西同时到位，缺一样都编不出产物：
① 板级包的 `[clock]`：这颗核的系统时基（STK）**以 HCLK 计数**，重装值只能由
板级声明的频率算出来（缺了构建期就点名报错 E9104）；
② 芯片包的 `zl_chip_clock_init`：按厂商 `SetSysClockTo_24MHz_HSE()` 把 HCLK 切到 HSE；
③ 芯片包的 GPIO 驱动：`led.set(...)` 落到 GPIOD 的 CFGLR/BSHR/BCR。

**注意**：这里用 `not` 翻转，不用 `% 2u32` —— RV32EC **没有 M 扩展**（没有硬件除法），
而运行时的取模检查 `zl_urem_chk` 会拉 `__umodsi3`；`-nostdlib` 下没有 libgcc，
于是链接期报 `undefined symbol: __umodsi3`。见 docs/15 的「RV32EC 无软除法」待办。


源码：`examples/blink-v003/main.zl`


```zl
// CH32V003（RISC-V 真机档，青稞 V2A / RV32EC）最小示例。
//
// 跑法：
//   zl build --target zhul/rv32ec --cc /opt/homebrew/opt/llvm/bin/clang \
//     examples/blink-v003/main.zl
//
// 这条路要三样东西同时到位，缺一样都编不出产物：
//   ① 板级包的 `[clock]`：这颗核的系统时基（STK）**以 HCLK 计数**，重装值只能由
//      板级声明的频率算出来（缺了构建期就点名报错 E9104）；
//   ② 芯片包的 `zl_chip_clock_init`：按厂商 `SetSysClockTo_24MHz_HSE()` 把 HCLK 切到 HSE；
//   ③ 芯片包的 GPIO 驱动：`led.set(...)` 落到 GPIOD 的 CFGLR/BSHR/BCR。
//
// **注意**：这里用 `not` 翻转，不用 `% 2u32` —— RV32EC **没有 M 扩展**（没有硬件除法），
// 而运行时的取模检查 `zl_urem_chk` 会拉 `__umodsi3`；`-nostdlib` 下没有 libgcc，
// 于是链接期报 `undefined symbol: __umodsi3`。见 docs/15 的「RV32EC 无软除法」待办。
import "wch/ch32v003f4p6_evt" as board

periph led: Gpio.Output on board.led1

state Blink = {
  // 初值非零：它会让 .data **非空**，于是"烧进 Flash 的镜像必须带初值"这条
  // 能被产物断言真的验证到（见 crates/zl/tests/riscv_bare.rs）。
  n: u32 = 1
  lit: bool = false
}

every 500ms {
  state.n = state.n +% 1u32
  state.lit = not state.lit
  led.set(state.lit)
}
```


## bme280-c3

ESP32-C3 上的 **BME280** 最小示例（真机档）。

跑法：
zl build --release --target zhul/rv32imc \
--cc /opt/homebrew/opt/llvm/bin/clang examples/bme280-c3/main.zl

驱动包 `bosch/bme280` **一行没改**就用在这里 —— 它只认 `I2c.Master` 句柄，
芯片侧的寄存器实现归 `espressif/esp32c3`（`zl_i2c_*_pin`）。

引脚（本包自己的**配对约定**，见芯片包 drivers.h 的「引脚约定」）：
传入的是 **SCL**，SDA = SCL + 1；所以 `on chip.gpio4` = SCL=IO4、SDA=IO5。
两个脚都要外部 **4.7kΩ 上拉**（400kHz 下内部上拉不够）。
IO4/IO5 在 DevKitM-1 的排针上（默认是 JTAG 的 MTMS/MTDI，不接调试器时是普通 GPIO）。
芯片包的 I²C 走 GPIO matrix（C3 的 I²C **没有** IO_MUX 复用脚），信号索引
`I2CEXT0_SCL/SDA_IN/OUT_IDX = 53/54`（来源：esp-idf gpio_sig_map.h）。


源码：`examples/bme280-c3/main.zl`


```zl
// ESP32-C3 上的 **BME280** 最小示例（真机档）。
//
// 跑法：
//   zl build --release --target zhul/rv32imc \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/bme280-c3/main.zl
//
// 驱动包 `bosch/bme280` **一行没改**就用在这里 —— 它只认 `I2c.Master` 句柄，
// 芯片侧的寄存器实现归 `espressif/esp32c3`（`zl_i2c_*_pin`）。
//
// 引脚（本包自己的**配对约定**，见芯片包 drivers.h 的「引脚约定」）：
//   传入的是 **SCL**，SDA = SCL + 1；所以 `on chip.gpio4` = SCL=IO4、SDA=IO5。
//   两个脚都要外部 **4.7kΩ 上拉**（400kHz 下内部上拉不够）。
//   IO4/IO5 在 DevKitM-1 的排针上（默认是 JTAG 的 MTMS/MTDI，不接调试器时是普通 GPIO）。
//   芯片包的 I²C 走 GPIO matrix（C3 的 I²C **没有** IO_MUX 复用脚），信号索引
//   `I2CEXT0_SCL/SDA_IN/OUT_IDX = 53/54`（来源：esp-idf gpio_sig_map.h）。
import "bosch/bme280" as bme
import "espressif/esp32c3" as chip

periph bus: I2c.Master(speed = Fast) on chip.gpio4   // SCL=IO4、SDA=IO5

state S = {
  reg: u8[1] = [0xD0u8],
  id: u8[1] = [0u8],
  cal: u8[26] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  ch: u8[7] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  raw: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  t_x100: i32 = 0,
  code: u8 = 0
}

// 第一次进入 `every` 之前不做初始化：语言层的 `every` 块是状态机，初始化放在里面
// （用一个 flag 区分"第一次"与后续）。这样芯片包的 `zl_i2c_init_pin` 由 cgen 的
// `zl_pins_init()` 在启动时调用，示例本身不需要额外的 init 阶段。
fn bring_up() -> u8 {
  state.reg[0] = bme.REG_ID
  let rc: u8 = bme.verify_id(bus, bme.ADDR_GND, state.reg, state.id)
  state.reg[0] = bme.REG_CALIB
  let c1: u8 = bme.read_calib(bus, bme.ADDR_GND, state.reg, state.cal)
  state.reg[0] = bme.REG_CALIB_H
  let c2: u8 = bme.read_calib_h(bus, bme.ADDR_GND, state.reg, state.ch)
  let c3: u8 = bme.configure(bus, bme.ADDR_GND, 1u8, 2u8, 5u8, bme.MODE_NORMAL)
  if rc != bme.OK { rc } else if c1 != bme.OK { c1 } else if c2 != bme.OK { c2 } else { c3 }
}

every 1s {
  state.reg[0] = bme.REG_PRESS_MSB
  state.code = bme.read_raw(bus, bme.ADDR_GND, state.reg, state.raw)
  if state.code == bme.OK {
    let tf: i32 = bme.t_fine_of(state.cal, bme.raw_t(state.raw))
    state.t_x100 = bme.temp_x100(tf)
  } else { }
}
```


## divmod

CH32V003F4P6-EVT-R0（RISC-V 真机档，青稞 V2A / RV32EC）—— `/` 与 `%` 真的能用。

跑法：
zl build --target zhul/rv32ec --cc /opt/homebrew/opt/llvm/bin/clang \
examples/divmod/main.zl

这颗核**没有 M 扩展**（没有除法指令），所以 `/`、`%` 要被编译器降级成
`__udivsi3`/`__umodsi3`。真机档是 `-nostdlib`，libgcc/compiler-rt 不在链接输入里，
于是这两条以前只能靠链接期的 `undefined symbol: __umodsi3` 报错（点名，但很晚，
而且用户没有可行路径）。现在按指令集包的事实 `hw_divide = false` 决定**把运行时自带的
软除法编进来**（`crates/zl-rt/runtime/zl_rt_softdiv.c`，移位-减法，不依赖 libgcc）。

这里故意选两组**非 2 的幂的除数**（1000 与 7），否则 clang 会把除法折成乘法/移位，
这条路径就没被真的走到：
• 2 的幂（如 `% 2u32`）clang 会折成位与 —— 那是"能用"，但证明不了软除法接上了；
• 1000 / 7 只能走真实的除法例程。


源码：`examples/divmod/main.zl`


```zl
// CH32V003F4P6-EVT-R0（RISC-V 真机档，青稞 V2A / RV32EC）—— `/` 与 `%` 真的能用。
//
// 跑法：
//   zl build --target zhul/rv32ec --cc /opt/homebrew/opt/llvm/bin/clang \
//     examples/divmod/main.zl
//
// 这颗核**没有 M 扩展**（没有除法指令），所以 `/`、`%` 要被编译器降级成
// `__udivsi3`/`__umodsi3`。真机档是 `-nostdlib`，libgcc/compiler-rt 不在链接输入里，
// 于是这两条以前只能靠链接期的 `undefined symbol: __umodsi3` 报错（点名，但很晚，
// 而且用户没有可行路径）。现在按指令集包的事实 `hw_divide = false` 决定**把运行时自带的
// 软除法编进来**（`crates/zl-rt/runtime/zl_rt_softdiv.c`，移位-减法，不依赖 libgcc）。
//
// 这里故意选两组**非 2 的幂的除数**（1000 与 7），否则 clang 会把除法折成乘法/移位，
// 这条路径就没被真的走到：
//   • 2 的幂（如 `% 2u32`）clang 会折成位与 —— 那是"能用"，但证明不了软除法接上了；
//   • 1000 / 7 只能走真实的除法例程。
import "wch/ch32v003f4p6_evt" as board

periph led: Gpio.Output on board.led1

state SoftDiv = {
  // 非零初值 ⇒ `.data` 非空 ⇒ "烧进 Flash 的镜像要带初值"这条能被产物断言验证到
  n: u32 = 305419896
  quot: u32 = 3
  rem: u32 = 5
}

every 10ms {
  // `/` 与 `%` 都用一遍（除数 1000 不是 2 的幂）
  state.quot = state.n / 1000u32
  state.rem = state.n % 1000u32
  // 取余的结果驱动 LED：灯亮 = 当前的 n 是偶数
  state.n = state.rem
  led.set(state.n % 7u32 == 0u32)
}
```


## echo-s3

**ESP32-S3（Xtensa LX7）的 UART0 字节回环**：从 RX 读一个字节，再从 TX 原样写回。

这是"语言层能表达 echo"的第一个示例（2026-10-31 起）：RX 与 TX 各自的原语都在自研后端里
有出处、有宿主解释器断言，本示例把它们接起来做端到端样本。

用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `UartFacts` 里逐条带页号）：

1. `keyboard.read()`：读 `UART_STATUS.RXFIFO_CNT`（bits 9:0，TRM **p.961**）——
0 就是 `Empty`（联合值用哨兵 `0xFFFF_FFFF`），否则**读** `UART_FIFO_REG` 出队一个字节
（TRM **p.928/p.947**）。`match` 只支持**语句位置**的 `Ok(u8)+Empty`。
2. `console.write([b])`：把**运行期** `u8` 写进 TX FIFO——轮询 `UART_STATUS.TXFIFO_CNT`
（bits 25:16；先把 bits29..31 的 TXD/RTSN/DTRN 电平挤出去，再按 `cnt ≥ 64` 等空间），
然后 `s8i` 写 `UART_FIFO_REG`（TRM **p.928/p.961/p.947**）。
3. 旋转计数进 `state.n`（u32），便于真板上用 `app.sym` 或后续调试接口观察。

**波特率/时钟不碰**：本后端假设 ROM/二级引导已把 UART0 配成 115200 8N1，且接收时钟在跑
（TRM p.943 的接收使能步骤本后端没做——轮询读只需要 FIFO 有字节）。

**未验证 ✗**：本机没有 ESP32-S3 真板 ⇒ 这段一次都没在真板上跑过；证据是
`cargo test -p zl-cgen-xtensa`（155 条，含 echo 字节序列与 TX 满轮询）与
`cargo test -p zl --test xtensa_build`（14 条，含解码指令字断言 RX 出队/TX 写入）。


源码：`examples/echo-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）的 UART0 字节回环**：从 RX 读一个字节，再从 TX 原样写回。
//
// 这是"语言层能表达 echo"的第一个示例（2026-10-31 起）：RX 与 TX 各自的原语都在自研后端里
// 有出处、有宿主解释器断言，本示例把它们接起来做端到端样本。
//
// 用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `UartFacts` 里逐条带页号）：
//
//   1. `keyboard.read()`：读 `UART_STATUS.RXFIFO_CNT`（bits 9:0，TRM **p.961**）——
//      0 就是 `Empty`（联合值用哨兵 `0xFFFF_FFFF`），否则**读** `UART_FIFO_REG` 出队一个字节
//      （TRM **p.928/p.947**）。`match` 只支持**语句位置**的 `Ok(u8)+Empty`。
//   2. `console.write([b])`：把**运行期** `u8` 写进 TX FIFO——轮询 `UART_STATUS.TXFIFO_CNT`
//      （bits 25:16；先把 bits29..31 的 TXD/RTSN/DTRN 电平挤出去，再按 `cnt ≥ 64` 等空间），
//      然后 `s8i` 写 `UART_FIFO_REG`（TRM **p.928/p.961/p.947**）。
//   3. 旋转计数进 `state.n`（u32），便于真板上用 `app.sym` 或后续调试接口观察。
//
// **波特率/时钟不碰**：本后端假设 ROM/二级引导已把 UART0 配成 115200 8N1，且接收时钟在跑
// （TRM p.943 的接收使能步骤本后端没做——轮询读只需要 FIFO 有字节）。
//
// **未验证 ✗**：本机没有 ESP32-S3 真板 ⇒ 这段一次都没在真板上跑过；证据是
// `cargo test -p zl-cgen-xtensa`（155 条，含 echo 字节序列与 TX 满轮询）与
// `cargo test -p zl --test xtensa_build`（14 条，含解码指令字断言 RX 出队/TX 写入）。
import "espressif/esp32s3" as chip

// TX = GPIO43（芯片包 `[pin.u0txd]`；IO_MUX Function 0 = U0TXD，TRM p.494）。
periph console: Uart(baud = 115_200) on chip.u0txd

// RX = GPIO44（芯片包 `[pin.u0rxd]`；IO_MUX Function 0 = U0RXD，TRM p.494/p.514）。
periph keyboard: Uart(baud = 115_200) on chip.u0rxd

state S = {
  n: u32 = 0
}

fn main() {
  console.write("S3-ECHO\r\n")
  loop {
    match keyboard.read() {
      b => {
        // 运行期 u8 原样写回 TX（`write([b])` 的元素是运行期表达式）。
        console.write([b])
        state.n = state.n + 1u32
      }
      Empty => {
        // 空 FIFO：这一轮什么都不做，下一圈再轮询。
      }
    }
  }
}
```


## echo-uno

**Arduino UNO（ATmega328P）串口字节回环**：复位后先打一行 `UNO-ECHO`（带 CRLF），
之后每收到一个字节就原样写回，并把收到的字节数累加进 `state.n`（u16）。

用到的能力与出处（`crates/zl-cgen-avr/src/lib.rs` 的模块头与包内 `SOURCE` 里逐条带页号/节号）：

1. `console.write_line("UNO-ECHO")`：AVR 后端的行结束符规则是**追加 `\r\n`**（规范
`spec/stdlib.md` G1；Xtensa/C 后端同口径）。
2. `console.read()` → `u8 | Empty`：读 USART0 的接收环（`__isr_usart_rx__` 每收一字节入 128 B
软环，`RXC0` 清由读 `UDR0` 完成；数据手册 §19.7.3 p.154）。
3. `console.write([b])`：运行期 `u8` 写 TX —— 环路径由 `__isr_usart_udre__` 逐字节搬进 `UDR0`
（`UDRE0` = 发送缓冲空，§19.6.3 p.151），直写路径先轮询 `UDRE0`。
4. `loop {}` + `match`（语句位置）：`Empty` 分支什么都不做，下一圈再轮询。
5. `state.n = state.n + 1u16`：SRAM 里的 u16 累加（`state` 在 SRAM 0x0100 起）。

**F_CPU 由板级包给**：`import "arduino/uno" as board` 提供 `[clock] sysclk_hz = 16 MHz`
（板载 Y1）；没有 `[clock]` 时后端会 `E8002 what=F_CPU` 点名，**不猜 16 MHz**。

**未验证 ✗**：本机没有 UNO 板（真板档在 `docs/19 §3.2` 的历史记录里是另一轮验的，本轮这套
echo 程序没上板）；证据是 `zl-avr-sim`（含 USART0 模型 + 时序）的 5 条 UART 真跑 + 构建产物。


源码：`examples/echo-uno/main.zl`


```zl
// **Arduino UNO（ATmega328P）串口字节回环**：复位后先打一行 `UNO-ECHO`（带 CRLF），
// 之后每收到一个字节就原样写回，并把收到的字节数累加进 `state.n`（u16）。
//
// 用到的能力与出处（`crates/zl-cgen-avr/src/lib.rs` 的模块头与包内 `SOURCE` 里逐条带页号/节号）：
//
//   1. `console.write_line("UNO-ECHO")`：AVR 后端的行结束符规则是**追加 `\r\n`**（规范
//      `spec/stdlib.md` G1；Xtensa/C 后端同口径）。
//   2. `console.read()` → `u8 | Empty`：读 USART0 的接收环（`__isr_usart_rx__` 每收一字节入 128 B
//      软环，`RXC0` 清由读 `UDR0` 完成；数据手册 §19.7.3 p.154）。
//   3. `console.write([b])`：运行期 `u8` 写 TX —— 环路径由 `__isr_usart_udre__` 逐字节搬进 `UDR0`
//      （`UDRE0` = 发送缓冲空，§19.6.3 p.151），直写路径先轮询 `UDRE0`。
//   4. `loop {}` + `match`（语句位置）：`Empty` 分支什么都不做，下一圈再轮询。
//   5. `state.n = state.n + 1u16`：SRAM 里的 u16 累加（`state` 在 SRAM 0x0100 起）。
//
// **F_CPU 由板级包给**：`import "arduino/uno" as board` 提供 `[clock] sysclk_hz = 16 MHz`
// （板载 Y1）；没有 `[clock]` 时后端会 `E8002 what=F_CPU` 点名，**不猜 16 MHz**。
//
// **未验证 ✗**：本机没有 UNO 板（真板档在 `docs/19 §3.2` 的历史记录里是另一轮验的，本轮这套
// echo 程序没上板）；证据是 `zl-avr-sim`（含 USART0 模型 + 时序）的 5 条 UART 真跑 + 构建产物。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// UNO 的 USART0：PD1 = TXD（芯片包 `[avr.reg]` 的 UDR0/UCSR0*；数据手册 p.3 引脚表）。
// 波特率 115200 由板级 16 MHz 算出（后端按 §19 的公式，不能表示会点名）。
periph console: Uart(baud = 115_200) on chip.pd1

state S = {
  n: u16 = 0
}

fn main() {
  console.write_line("UNO-ECHO")
  loop {
    match console.read() {
      b => {
        // 运行期 u8 原样写回 TX。
        console.write([b])
        state.n = state.n + 1u16
      }
      Empty => {
        // 环空：这一圈什么都不做，下一圈再轮询。
      }
    }
  }
}
```


## gd32vf103-bringup

GD32VF103CBT6 真板 **P0 二分固件**：只用 GPIO 忙等翻转，**不用 `every`、不用 UART 驱动**。

目的：回答一个只有二值的问题 —— **程序到底有没有跑到 `fn main`？**

· `examples/gd32vf103-hello` 烧进去后串口 0 字节（用户实测 12 s、115200 8N1、termios 确认）。
0 字节有两种解释，靠"看输出"分不开：
① 根本没到 `fn main`（时钟/trap/节拍初始化里就停了）；
② 到了 `fn main`，但 USART0 一个字节都发不出去（驱动/引脚/时钟门控）。
· 本固件把 **UART 与调度器整条拿掉**：`fn main` 里只有一个计数循环 + 写 GPIO。
能看见 PA9 跳变 ⇒ ① 被排除，问题在 ② 那一层；看不见 ⇒ ① 成立。

为什么翻 **PA9** 而不是任务书里的 PD0（这是本轮的一个**实测约束**，不是偏好）：
芯片包 `[pin.*]` 里**没有 PD0**（`SOURCE` §3：从 Datasheet Rev2.3 Table 2-6 抽出 28 脚，
未进表的是 PA13/PB7/PB9/PB11 与 PC13..PC15）⇒ 语言层 `on chip.pd0` 直接报错，
而"补一条 `[pin.pd0]`"在本仓库的规矩下必须先有手册出处，本轮拿不到 ⇒ **不补、不猜**。
PA9 则**已在表里**（`caps` 含 `Gpio.Output`），而且它是 **USART0_TX**，已经接到 USB-TTL 的
**RX**（用户实测接线）⇒ 它的 1 Hz 跳变**可以由本机自己在串口上读出来**，不必靠人看灯，
也不必靠万用表。于是"程序有没有跑到 main"这一问变成**可自动采集的原始字节**。

判据（原始现象，不是"应该"）：
· 读到**成片的字节**（1 Hz 方波在 115200 的接收端表现为每 500 ms 一串 framing 错误的
`00`）⇒ PA9 在跳 ⇒ `fn main` 跑到了；
· 读到 **0 字节**（和 hello 一样）⇒ PA9 是静止的 ⇒ `fn main` 没跑到（或 GPIO 写没生效）。

节奏：一个循环里**每迭代都写一次引脚**（有副作用 ⇒ 编译器既不能把循环当成死代码删掉，
也不能闭式求出迭代次数），引脚值取计数器的第 16 位 ⇒ 每 2^16 次迭代翻转一次。
迭代开销是**数出来的**（`llvm-objdump`：`zl_gpio_set` 19 条 + `zl_gpio_hook` 4 条 +
`zl_gpio_write_pin` 30 条 + 循环 2 条 ≈ 55 条指令 ≈ 65..70 周期 @1.0..1.3 CPI）
⇒ 2^16 × 70 / 8 MHz ≈ **0.57 s 半周期**，即 ≈0.9 Hz 的方波。见 README「节奏实测」。
**不用 `busy_wait_us` / `us_now`**：这颗芯片包没有微秒时基（drivers.h 没有
`zl_chip_delay_us` / `zl_chip_us_now`），用了是 C 编译期 `#error`。


源码：`examples/gd32vf103-bringup/main.zl`


```zl
// GD32VF103CBT6 真板 **P0 二分固件**：只用 GPIO 忙等翻转，**不用 `every`、不用 UART 驱动**。
//
// 目的：回答一个只有二值的问题 —— **程序到底有没有跑到 `fn main`？**
//
//   · `examples/gd32vf103-hello` 烧进去后串口 0 字节（用户实测 12 s、115200 8N1、termios 确认）。
//     0 字节有两种解释，靠"看输出"分不开：
//       ① 根本没到 `fn main`（时钟/trap/节拍初始化里就停了）；
//       ② 到了 `fn main`，但 USART0 一个字节都发不出去（驱动/引脚/时钟门控）。
//   · 本固件把 **UART 与调度器整条拿掉**：`fn main` 里只有一个计数循环 + 写 GPIO。
//     能看见 PA9 跳变 ⇒ ① 被排除，问题在 ② 那一层；看不见 ⇒ ① 成立。
//
// 为什么翻 **PA9** 而不是任务书里的 PD0（这是本轮的一个**实测约束**，不是偏好）：
//   芯片包 `[pin.*]` 里**没有 PD0**（`SOURCE` §3：从 Datasheet Rev2.3 Table 2-6 抽出 28 脚，
//   未进表的是 PA13/PB7/PB9/PB11 与 PC13..PC15）⇒ 语言层 `on chip.pd0` 直接报错，
//   而"补一条 `[pin.pd0]`"在本仓库的规矩下必须先有手册出处，本轮拿不到 ⇒ **不补、不猜**。
//   PA9 则**已在表里**（`caps` 含 `Gpio.Output`），而且它是 **USART0_TX**，已经接到 USB-TTL 的
//   **RX**（用户实测接线）⇒ 它的 1 Hz 跳变**可以由本机自己在串口上读出来**，不必靠人看灯，
//   也不必靠万用表。于是"程序有没有跑到 main"这一问变成**可自动采集的原始字节**。
//
// 判据（原始现象，不是"应该"）：
//   · 读到**成片的字节**（1 Hz 方波在 115200 的接收端表现为每 500 ms 一串 framing 错误的
//     `00`）⇒ PA9 在跳 ⇒ `fn main` 跑到了；
//   · 读到 **0 字节**（和 hello 一样）⇒ PA9 是静止的 ⇒ `fn main` 没跑到（或 GPIO 写没生效）。
//
// 节奏：一个循环里**每迭代都写一次引脚**（有副作用 ⇒ 编译器既不能把循环当成死代码删掉，
// 也不能闭式求出迭代次数），引脚值取计数器的第 16 位 ⇒ 每 2^16 次迭代翻转一次。
// 迭代开销是**数出来的**（`llvm-objdump`：`zl_gpio_set` 19 条 + `zl_gpio_hook` 4 条 +
// `zl_gpio_write_pin` 30 条 + 循环 2 条 ≈ 55 条指令 ≈ 65..70 周期 @1.0..1.3 CPI）
// ⇒ 2^16 × 70 / 8 MHz ≈ **0.57 s 半周期**，即 ≈0.9 Hz 的方波。见 README「节奏实测」。
// **不用 `busy_wait_us` / `us_now`**：这颗芯片包没有微秒时基（drivers.h 没有
// `zl_chip_delay_us` / `zl_chip_us_now`），用了是 C 编译期 `#error`。
import "gigadevice/gd32vf103cbt6_core" as board
import "gigadevice/gd32vf103cbt6" as chip

// PA9 = USART0_TX（UM Rev1.5 Table 7-6 p.108 的 `USART0_REMAP = 0`），这里**当普通推挽输出用**。
periph led: Gpio.Output on chip.pa9

// 翻转用的位（第 16 位）。2^16 次迭代 ≈ 半周期；数值的依据见 README「节奏实测」。
const FLIP: u32 = 0x0001_0000

fn main() {
  let i: u32 = 0
  loop {
    i = i + 1u32
    // 每迭代都写：这是本循环**唯一的副作用**，也是"不能被优化掉"的依据。
    // 值只在第 16 位变化时才翻转 ⇒ 引脚上是方波，而不是 MHz 级噪声。
    led.set((i and FLIP) != 0u32)
  }
}
```


## gd32vf103-gpio-sweep

GD32VF103CBT6（LQFP48）**GPIO 扫描固件**：把芯片包声明的 GPIO 逐个用起来，
靠"1 秒长脉冲的次数"把**序号**编出来 —— 用来在**没有原理图、没有第二条 UART**的情况下，
让持有实物的人报出"板载 D1/D2 到底接在哪两根脚上"。

为什么需要它：`examples/blink-gd32vf103cbt6` 走的是板级包 `sipeed/longan_nano`
（绿=PA1 / 蓝=PA2），只在那块板子上成立；用户的板子**不一定是 Longan Nano**，
灯可能接在别的脚上，也可能**低电平点亮**。所以这里不假设任何一条板级事实：
扫的是**芯片包 `[pin.*]` 里真实声明过的脚**。

── 节奏编码（1 拍 = 200 ms；1 秒 = 5 拍，本文件只有一个 `every 200ms`）────
① 开机标记：**所有 27 根**被声明的脚一起「高 2 s → 低 2 s」。
· 这是"CPU 在跑、GPIO 在写"的自检：万用表直流档点**任意一根**脚，都能看到
3.3 V ↔ 0 V 的 2 秒方波（比 200 ms 短脉冲容易看/量得多）。
· 高电平点亮的灯在前 2 秒亮；低电平点亮的灯在后 2 秒亮。
② 逐脚计数扫描（只扫常用的 **6 根：PA0..PA5**，序号 k = 1..6）：
· **k 次「1 秒高 / 1 秒低」长脉冲** ⇒ 万用表直流档能数清 k 次 3.3 V 跳变；
· 然后**保持低 1 秒**收尾（同时也是与下一根脚的间隔）。
③ 一轮结束（最后一根脚 52.0 s 收尾）后从 ① 重来：下一轮的"全高"在 52.2 s 拉起，
所以**一轮 ≈ 52.2 秒**（≤ 60 秒，见 README 的起止时间表）。

为什么只扫 6 根而不扫 27 根：k 次「1 秒高 + 1 秒低」= 2k 秒，1..6 合计 42 秒，
加收尾 6 秒 + 开机标记 4 秒 = 52 秒；若扫 8 根就是 84 秒，超过"一轮 ≤ 60 秒"
（用户拿万用表一只手数，一轮越短越不容易数丢）。**其余 21 根不参与计数**，
但开机标记仍会把它们拉高/拉低 —— 灯若在它们上面，至少能看到"CPU 在跑"，
只是这一版不报那根脚的序号（见 README「没计入的脚」一节）。

读法：**数"出现了几次 1 秒高"就是序号 k**，查 README 的表 ⇒ 得到脚名。
例：D1 先出现 3 次 1 秒高、随后保持 0 V ⇒ 第 3 根脚 = PA2。

── 引脚清单（27 根，全部来自芯片包 `[pin.*]`，一根都不猜）────────────────
PA0..PA12、PA15、PB0..PB6、PB8、PB10、PB12..PB15
· **PA13 不在名单里**：芯片包 SOURCE §3 点名它没进表（LQFP48 上位置号不唯一）；
· **PA14 不扫**：这是本轮的策略选择（回避调试口那根脚），**不是**硬件结论
—— 它的复用功能原文没有入库，所以既不说"它是 SWCLK"也不说"它不是"
（见 README「没计入的脚」一节）；
· **PC13..PC15 扫不了**：芯片包 `[pin.*]` 里没有那一组（SOURCE §3 的「未进表」），
语言层 `on chip.pc13` 会直接报错 ⇒ 这是本轮**已知盲区**，见 README。

── 时钟 ────────────────────────────────────────────────────────────────
芯片包 `gigadevice/gd32vf103cbt6` 的 `zl_chip_clock_init`：先使能 HXTAL 并等 HXTALSTB，
**HXTAL 起不来就回退 IRC8M(HSI, 8 MHz)**，两路都失败才 `zl_panic`。
板级包 `gigadevice/gd32vf103cbt6_core` 的 `[clock]` 是 8 MHz 晶振 → 8 MHz（HXTAL 直连），
它**一根 LED 脚都不绑**（D1/D2 还没有实测结论），只负责"时钟"这一条事实。
用户已实测确认（2026-10-19）：**板载晶振是 8.000 MHz** ⇒ HXTAL 这一路有依据；
即使晶振不起振，芯片包也会回退内部 8 MHz RC，节拍频率不变。
**为什么不直接用 `sipeed/longan_nano`**：本文件要写 27 根 `on chip.pXX` 就必须
`import` 芯片包，而那个板级包自己也 import 同一颗芯片包 ⇒ 撞 `E9132`
（包图按 import 的路径字符串判重，实测如此）。所以板级包只声明 `[dependencies]`。


源码：`examples/gd32vf103-gpio-sweep/main.zl`


```zl
// GD32VF103CBT6（LQFP48）**GPIO 扫描固件**：把芯片包声明的 GPIO 逐个用起来，
// 靠"1 秒长脉冲的次数"把**序号**编出来 —— 用来在**没有原理图、没有第二条 UART**的情况下，
// 让持有实物的人报出"板载 D1/D2 到底接在哪两根脚上"。
//
// 为什么需要它：`examples/blink-gd32vf103cbt6` 走的是板级包 `sipeed/longan_nano`
// （绿=PA1 / 蓝=PA2），只在那块板子上成立；用户的板子**不一定是 Longan Nano**，
// 灯可能接在别的脚上，也可能**低电平点亮**。所以这里不假设任何一条板级事实：
// 扫的是**芯片包 `[pin.*]` 里真实声明过的脚**。
//
// ── 节奏编码（1 拍 = 200 ms；1 秒 = 5 拍，本文件只有一个 `every 200ms`）────
//   ① 开机标记：**所有 27 根**被声明的脚一起「高 2 s → 低 2 s」。
//      · 这是"CPU 在跑、GPIO 在写"的自检：万用表直流档点**任意一根**脚，都能看到
//        3.3 V ↔ 0 V 的 2 秒方波（比 200 ms 短脉冲容易看/量得多）。
//      · 高电平点亮的灯在前 2 秒亮；低电平点亮的灯在后 2 秒亮。
//   ② 逐脚计数扫描（只扫常用的 **6 根：PA0..PA5**，序号 k = 1..6）：
//        · **k 次「1 秒高 / 1 秒低」长脉冲** ⇒ 万用表直流档能数清 k 次 3.3 V 跳变；
//        · 然后**保持低 1 秒**收尾（同时也是与下一根脚的间隔）。
//   ③ 一轮结束（最后一根脚 52.0 s 收尾）后从 ① 重来：下一轮的"全高"在 52.2 s 拉起，
//      所以**一轮 ≈ 52.2 秒**（≤ 60 秒，见 README 的起止时间表）。
//
// 为什么只扫 6 根而不扫 27 根：k 次「1 秒高 + 1 秒低」= 2k 秒，1..6 合计 42 秒，
// 加收尾 6 秒 + 开机标记 4 秒 = 52 秒；若扫 8 根就是 84 秒，超过"一轮 ≤ 60 秒"
// （用户拿万用表一只手数，一轮越短越不容易数丢）。**其余 21 根不参与计数**，
// 但开机标记仍会把它们拉高/拉低 —— 灯若在它们上面，至少能看到"CPU 在跑"，
// 只是这一版不报那根脚的序号（见 README「没计入的脚」一节）。
//
// 读法：**数"出现了几次 1 秒高"就是序号 k**，查 README 的表 ⇒ 得到脚名。
// 例：D1 先出现 3 次 1 秒高、随后保持 0 V ⇒ 第 3 根脚 = PA2。
//
// ── 引脚清单（27 根，全部来自芯片包 `[pin.*]`，一根都不猜）────────────────
//   PA0..PA12、PA15、PB0..PB6、PB8、PB10、PB12..PB15
//   · **PA13 不在名单里**：芯片包 SOURCE §3 点名它没进表（LQFP48 上位置号不唯一）；
//   · **PA14 不扫**：这是本轮的策略选择（回避调试口那根脚），**不是**硬件结论
//     —— 它的复用功能原文没有入库，所以既不说"它是 SWCLK"也不说"它不是"
//     （见 README「没计入的脚」一节）；
//   · **PC13..PC15 扫不了**：芯片包 `[pin.*]` 里没有那一组（SOURCE §3 的「未进表」），
//     语言层 `on chip.pc13` 会直接报错 ⇒ 这是本轮**已知盲区**，见 README。
//
// ── 时钟 ────────────────────────────────────────────────────────────────
// 芯片包 `gigadevice/gd32vf103cbt6` 的 `zl_chip_clock_init`：先使能 HXTAL 并等 HXTALSTB，
// **HXTAL 起不来就回退 IRC8M(HSI, 8 MHz)**，两路都失败才 `zl_panic`。
// 板级包 `gigadevice/gd32vf103cbt6_core` 的 `[clock]` 是 8 MHz 晶振 → 8 MHz（HXTAL 直连），
// 它**一根 LED 脚都不绑**（D1/D2 还没有实测结论），只负责"时钟"这一条事实。
// 用户已实测确认（2026-10-19）：**板载晶振是 8.000 MHz** ⇒ HXTAL 这一路有依据；
// 即使晶振不起振，芯片包也会回退内部 8 MHz RC，节拍频率不变。
// **为什么不直接用 `sipeed/longan_nano`**：本文件要写 27 根 `on chip.pXX` 就必须
// `import` 芯片包，而那个板级包自己也 import 同一颗芯片包 ⇒ 撞 `E9132`
// （包图按 import 的路径字符串判重，实测如此）。所以板级包只声明 `[dependencies]`。
import "gigadevice/gd32vf103cbt6_core" as board
import "gigadevice/gd32vf103cbt6" as chip

// ── 被声明的 27 根脚（声明顺序 = 开机标记顺序 = 芯片包 `[pin.*]` 顺序）──────
// 每根都是 `Gpio.Output`（芯片包 `[pin.*].caps` 里声明过，不是这里发明的能力）。
// **只有前 6 根参与计数扫描**（k = 1..6，见下面的 `const SCAN_N`）；
// 其余 21 根只参与开机标记的"全高 2 s → 全低 2 s"。
periph pa0: Gpio.Output on chip.pa0 // k = 1（计数扫描）
periph pa1: Gpio.Output on chip.pa1 // k = 2（计数扫描）
periph pa2: Gpio.Output on chip.pa2 // k = 3（计数扫描）
periph pa3: Gpio.Output on chip.pa3 // k = 4（计数扫描）
periph pa4: Gpio.Output on chip.pa4 // k = 5（计数扫描）
periph pa5: Gpio.Output on chip.pa5 // k = 6（计数扫描）
periph pa6: Gpio.Output on chip.pa6 // 只参与开机标记
periph pa7: Gpio.Output on chip.pa7 // 只参与开机标记
periph pa8: Gpio.Output on chip.pa8 // 只参与开机标记
periph pa9: Gpio.Output on chip.pa9 // 只参与开机标记（USART0_TX：引导里用到，跑起来之后是普通脚）
periph pa10: Gpio.Output on chip.pa10 // 只参与开机标记（USART0_RX：同上）
periph pa11: Gpio.Output on chip.pa11 // 只参与开机标记
periph pa12: Gpio.Output on chip.pa12 // 只参与开机标记
periph pa15: Gpio.Output on chip.pa15 // 只参与开机标记
periph pb0: Gpio.Output on chip.pb0 // 只参与开机标记
periph pb1: Gpio.Output on chip.pb1 // 只参与开机标记
periph pb2: Gpio.Output on chip.pb2 // 只参与开机标记
periph pb3: Gpio.Output on chip.pb3 // 只参与开机标记
periph pb4: Gpio.Output on chip.pb4 // 只参与开机标记
periph pb5: Gpio.Output on chip.pb5 // 只参与开机标记
periph pb6: Gpio.Output on chip.pb6 // 只参与开机标记
periph pb8: Gpio.Output on chip.pb8 // 只参与开机标记
periph pb10: Gpio.Output on chip.pb10 // 只参与开机标记
periph pb12: Gpio.Output on chip.pb12 // 只参与开机标记
periph pb13: Gpio.Output on chip.pb13 // 只参与开机标记
periph pb14: Gpio.Output on chip.pb14 // 只参与开机标记
periph pb15: Gpio.Output on chip.pb15 // 只参与开机标记

// 被声明的脚数（= 上面 `periph` 的行数；开机标记驱动全部 27 根）
const N: u32 = 27
// 参与**计数扫描**的脚数（= 上面前 6 行 PA0..PA5；一轮 ≤ 60 秒的关键）
const SCAN_N: u32 = 6

// 一拍 = 200 ms（唯一的周期任务）；下面所有时长都以"拍"为单位
const TICKS_MARK: u32 = 10 // 开机标记的每一段 2 s
const TICKS_PULSE: u32 = 5 // 计数脉冲的每一段 1 s（万用表能数清）
const TICKS_TAIL: u32 = 5 // 每根脚最后的"保持低" 1 s

// 阶段编号（用 u32 而不是联合：这里没有"载荷"，`if` 链读起来比 match 更直）
const PH_MARK_HI: u32 = 0 // 开机标记：全部高
const PH_MARK_LO: u32 = 1 // 开机标记：全部低
const PH_PULSE_HI: u32 = 2 // 第 k 下脉冲的高电平段（1 s）
const PH_PULSE_LO: u32 = 3 // 第 k 下脉冲的低电平段（1 s）
const PH_TAIL: u32 = 4 // 收尾：保持低 1 s（下一根脚之前）

state Sweep = {
  phase: u32 = PH_MARK_HI
  idx: u32 = 0 // 当前脚的序号（0 起；对外报的是 idx + 1；只在前 SCAN_N 根里走）
  left: u32 = 0 // 当前阶段还剩几拍（0 = 这个阶段"还没开始计时"）
  nth: u32 = 1 // 当前是第几下脉冲（1 起）
}

// 按序号驱动一根脚。`i` 越界 ⇒ 点名停机（固件与引脚表不一致时宁可停机，不静默少扫一根）。
// 写成 `if / else if` 链而不是数组：语言层的 `on` 只能绑一个**具名**引脚，
// 没有"引脚数组"这种值（`spec/grammar.ebnf` 的 `periph_decl` 只收一个 `ref`）。
fn drive(i: u32, v: bool) {
  if i == 0u32 {
    pa0.set(v)
  } else if i == 1u32 {
    pa1.set(v)
  } else if i == 2u32 {
    pa2.set(v)
  } else if i == 3u32 {
    pa3.set(v)
  } else if i == 4u32 {
    pa4.set(v)
  } else if i == 5u32 {
    pa5.set(v)
  } else if i == 6u32 {
    pa6.set(v)
  } else if i == 7u32 {
    pa7.set(v)
  } else if i == 8u32 {
    pa8.set(v)
  } else if i == 9u32 {
    pa9.set(v)
  } else if i == 10u32 {
    pa10.set(v)
  } else if i == 11u32 {
    pa11.set(v)
  } else if i == 12u32 {
    pa12.set(v)
  } else if i == 13u32 {
    pa15.set(v)
  } else if i == 14u32 {
    pb0.set(v)
  } else if i == 15u32 {
    pb1.set(v)
  } else if i == 16u32 {
    pb2.set(v)
  } else if i == 17u32 {
    pb3.set(v)
  } else if i == 18u32 {
    pb4.set(v)
  } else if i == 19u32 {
    pb5.set(v)
  } else if i == 20u32 {
    pb6.set(v)
  } else if i == 21u32 {
    pb8.set(v)
  } else if i == 22u32 {
    pb10.set(v)
  } else if i == 23u32 {
    pb12.set(v)
  } else if i == 24u32 {
    pb13.set(v)
  } else if i == 25u32 {
    pb14.set(v)
  } else if i == 26u32 {
    pb15.set(v)
  } else {
    panic "GPIO 扫描：脚序号越界（固件里的 drive() 与 periph 列表不一致）"
  }
}

// 一次驱动**全部**被声明的脚（开机标记与"全灭"用）。循环上界是常量 ⇒ 静态有界。
fn all(v: bool) {
  for i in 0u32..N {
    drive(i, v)
  }
}

// 从第 idx 根脚开始发序号脉冲：k = idx + 1 下。第一拍就拉高并开始计 1 s。
fn begin_pin() {
  state.phase = PH_PULSE_HI
  state.nth = 1u32
  state.left = TICKS_PULSE
  drive(state.idx, true)
}

// 一拍（200 ms）走一步。全部时间都从这里出：改时长只改上面的常量。
fn advance() {
  if state.phase == PH_MARK_HI {
    if state.left == 0u32 {
      // 开机第一拍：全部拉高，开始计 2 s
      all(true)
      state.left = TICKS_MARK
    } else {
      state.left = state.left - 1u32
      if state.left == 0u32 {
        all(false)
        state.phase = PH_MARK_LO
        state.left = TICKS_MARK
      }
    }
  } else if state.phase == PH_MARK_LO {
    state.left = state.left - 1u32
    if state.left == 0u32 {
      state.idx = 0u32
      begin_pin()
    }
  } else if state.phase == PH_PULSE_HI {
    // 第 nth 下的高电平段（1 s）走完 ⇒ 拉低
    state.left = state.left - 1u32
    if state.left == 0u32 {
      drive(state.idx, false)
      state.phase = PH_PULSE_LO
      state.left = TICKS_PULSE
    }
  } else if state.phase == PH_PULSE_LO {
    // 第 nth 下的低电平段（1 s）走完 ⇒ 还有下一发就再拉高，否则进收尾
    state.left = state.left - 1u32
    if state.left == 0u32 {
      if state.nth == state.idx + 1u32 {
        // k 下全走完：脚已经是低，再保持 1 s 作为收尾（也不挤掉最后一下的 1 s 低）
        state.phase = PH_TAIL
        state.left = TICKS_TAIL
      } else {
        state.nth = state.nth + 1u32
        drive(state.idx, true)
        state.phase = PH_PULSE_HI
        state.left = TICKS_PULSE
      }
    }
  } else {
    // PH_TAIL：保持低 1 s；时间到就换下一根脚（或结束一轮）
    state.left = state.left - 1u32
    if state.left == 0u32 {
      state.idx = state.idx + 1u32
      if state.idx >= SCAN_N {
        // 一轮扫完：回到开机标记（用户据此确认"下一轮开始了"）
        state.phase = PH_MARK_HI
        state.left = 0u32
      } else {
        begin_pin()
      }
    }
  }
}

// 唯一的周期任务：200 ms 一拍。**不用 `us_now` / `busy_wait_us`** ——
// 这颗芯片包目前没有微秒时基（`drivers.h` 没有 `zl_chip_us_now` / `zl_delay_us`），
// 用它会在 C 编译期 `#error`；而毫秒节拍是芯片包已经实现的（SysTimer + ECLIC）。
every 200ms {
  advance()
}
```


## gd32vf103-hello

gigadevice/gd32vf103cbt6 的 **第一个能"听见"的固件**：USART0 TX（PA9）115200 8N1。

为什么需要它：这块真板**没有原理图、没有 SWD**，上一轮烧进去的扫描固件的唯一现象
是"万用表看不出变化" ⇒ 程序是在打印之前就停了、还是根本没过时钟、还是调度器没跑，
全都分不清（盲调）。串口是这块板上**唯一可观测的输出**：USB-TTL 的 RX ← PA9、
TX → PA10、GND ↔ GND（用户实测 2026-10-19，`/dev/cu.usbserial-1110`）。

输出（原始字节就是这两行）：
ZL-BOOT-OK\r\n   —— `fn main` 的第一行（CPU / 时钟 / GPIO / USART0 都走到了）
ZL-ALIVE\r\n     —— `every 1s` 的周期任务（节拍 / ECLIC / 调度器都在跑）

跑法（本机需要带 riscv32 后端的 clang）：
../../target/debug/zl build --release --target zhul/rv32imac \
--cc /opt/homebrew/opt/llvm/bin/clang -o target/zl-build/app.elf main.zl

时钟：板级包 `gigadevice/gd32vf103cbt6_core` 的 `[clock]` = 8 MHz 晶振 → 8 MHz
（HXTAL 直连；HXTAL 不起振时芯片包回退 IRC8M 8 MHz）。**没有 `[clock]` 就构建期 E9104**
（芯片包声明了 `ZL_CHIP_REQUIRES_BOARD_CLOCK`：SysTimer 计数 = 核心时钟/4）。

为什么板级包只出现在 `[dependencies]` 而**不 import 它的外设**：包图按 import 路径
字符串判重，板级包自己 import 了同一颗芯片包 ⇒ 应用再 import 板级包会撞 E9132（实测）。
所以这里 import 芯片包写 `on chip.pa9`，板级包只负责给 `[clock]`（与
`examples/gd32vf103-gpio-sweep` 同一做法）。


源码：`examples/gd32vf103-hello/main.zl`


```zl
// gigadevice/gd32vf103cbt6 的 **第一个能"听见"的固件**：USART0 TX（PA9）115200 8N1。
//
// 为什么需要它：这块真板**没有原理图、没有 SWD**，上一轮烧进去的扫描固件的唯一现象
// 是"万用表看不出变化" ⇒ 程序是在打印之前就停了、还是根本没过时钟、还是调度器没跑，
// 全都分不清（盲调）。串口是这块板上**唯一可观测的输出**：USB-TTL 的 RX ← PA9、
// TX → PA10、GND ↔ GND（用户实测 2026-10-19，`/dev/cu.usbserial-1110`）。
//
// 输出（原始字节就是这两行）：
//   ZL-BOOT-OK\r\n   —— `fn main` 的第一行（CPU / 时钟 / GPIO / USART0 都走到了）
//   ZL-ALIVE\r\n     —— `every 1s` 的周期任务（节拍 / ECLIC / 调度器都在跑）
//
// 跑法（本机需要带 riscv32 后端的 clang）：
//   ../../target/debug/zl build --release --target zhul/rv32imac \
//     --cc /opt/homebrew/opt/llvm/bin/clang -o target/zl-build/app.elf main.zl
//
// 时钟：板级包 `gigadevice/gd32vf103cbt6_core` 的 `[clock]` = 8 MHz 晶振 → 8 MHz
// （HXTAL 直连；HXTAL 不起振时芯片包回退 IRC8M 8 MHz）。**没有 `[clock]` 就构建期 E9104**
// （芯片包声明了 `ZL_CHIP_REQUIRES_BOARD_CLOCK`：SysTimer 计数 = 核心时钟/4）。
//
// 为什么板级包只出现在 `[dependencies]` 而**不 import 它的外设**：包图按 import 路径
// 字符串判重，板级包自己 import 了同一颗芯片包 ⇒ 应用再 import 板级包会撞 E9132（实测）。
// 所以这里 import 芯片包写 `on chip.pa9`，板级包只负责给 `[clock]`（与
// `examples/gd32vf103-gpio-sweep` 同一做法）。
import "gigadevice/gd32vf103cbt6_core" as board
import "gigadevice/gd32vf103cbt6" as chip

// PA9 = USART0_TX（芯片包 `[pin.pa9].caps` 里的 `Uart`；出处 UM Table 7-6 p.108 +
// Datasheet Table 2-6 印刷 p.30）。PA10 = USART0_RX 由驱动一起初始化（浮空输入）。
periph console: Uart(baud = 115_200) on chip.pa9

fn main() {
  // **第一行**：只要它在串口上出现，就说明 CPU 在跑、时钟初始化没停机、
  // GPIO 复用与 USART0 的 8N1 配置都成功（它不是"启动横幅"，是 `fn main` 的第一条语句）。
  console.write("ZL-BOOT-OK\r\n")
}

every 1s {
  // 心跳：`fn main` 跑完进调度循环后，每 1 秒一行。没有第二行 ⇒ 节拍/中断/调度器问题，
  // 不是串口问题（第一行已经证明串口通了）。
  console.write("ZL-ALIVE\r\n")
}
```


## gd32vf103-ladder

GD32VF103CBT6 真板 **P2 二分灯塔**（第二档）：芯片包里临时插了"里程碑脉冲 + 直接寄存器版
USART0"，本文件本身只做一件无关紧要的事 —— 保持 PA9 在 main 之后有个已知状态。

为什么本文件这么空：真正要测的东西（时钟初始化走没走到、SysTimer 自检过没过、
USART0 用**字面量寄存器**能不能发字节）都在芯片包 `registers.c` 的临时诊断段里，
而 ZL 语言**没有**裸寄存器写（文法里没有指针/地址操作）⇒ "在 fn main 里直接写寄存器"
表达不出来，只能写在 C 侧。诊断段的判读表见同目录 README。

一次烧写能同时回答三个问题（省掉用户按两次 BOOT0+RST）：
① 程序有没有进 `zl_main`（里程碑 n=1 出现在 `zl_chip_clock_init` 的第一行）
② 没进的话停在哪一段（n=1..7 逐段编码）
③ USART0 用**照手册字面量写的**寄存器能不能发出 `DIRECT\r\n`（n=8/9/10 报结果）


源码：`examples/gd32vf103-ladder/main.zl`


```zl
// GD32VF103CBT6 真板 **P2 二分灯塔**（第二档）：芯片包里临时插了"里程碑脉冲 + 直接寄存器版
// USART0"，本文件本身只做一件无关紧要的事 —— 保持 PA9 在 main 之后有个已知状态。
//
// 为什么本文件这么空：真正要测的东西（时钟初始化走没走到、SysTimer 自检过没过、
// USART0 用**字面量寄存器**能不能发字节）都在芯片包 `registers.c` 的临时诊断段里，
// 而 ZL 语言**没有**裸寄存器写（文法里没有指针/地址操作）⇒ "在 fn main 里直接写寄存器"
// 表达不出来，只能写在 C 侧。诊断段的判读表见同目录 README。
//
// 一次烧写能同时回答三个问题（省掉用户按两次 BOOT0+RST）：
//   ① 程序有没有进 `zl_main`（里程碑 n=1 出现在 `zl_chip_clock_init` 的第一行）
//   ② 没进的话停在哪一段（n=1..7 逐段编码）
//   ③ USART0 用**照手册字面量写的**寄存器能不能发出 `DIRECT\r\n`（n=8/9/10 报结果）
import "gigadevice/gd32vf103cbt6_core" as board
import "gigadevice/gd32vf103cbt6" as chip

// 只有一根脚：等诊断段跑完之后，`fn main` 把它拉低 3 秒再拉高，作为"fn main 真的到了"的
// 第二个独立标记（诊断段在 fn main **之前**跑；这一段在之后）。
periph mark: Gpio.Output on chip.pa9

fn main() {
  // 诊断段若把 PA9 留给了 USART0（AF 模式），这里的 BOP 写不会改引脚电平 —— 因此
  // 这一行使否成立本身就是一条信息（见 README 的判读表最后一行）。
  mark.set(false)
  let i: u32 = 0
  loop {
    i = i + 1u32
    mark.set((i and 0x0001_0000u32) != 0u32)
  }
}
```


## i2c-s3

**ESP32-S3（Xtensa LX7）的 I²C 主机样本**：往地址 0x50（常见 24Cxx EEPROM）写「寄存器 0x00 = 0x5A」，
再从 UART0 打一行 `I2C-W:OK`（写成功）或什么都不打（NACK/超时/仲裁失败 ⇒ 停机，不静默当成功）。

用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `I2cFacts`/`I2cTiming` 里逐条带页号）：

1. **I2C0**（`0x6001_3000`，TRM **p.408–409**）；I2C0 的时钟门是 **`SYSTEM_I2C_EXT0_CLK_EN`
= PERIP_CLK_EN0(0x0018) bit7，复位值 0 ⇒ 必须显式开**（TRM p.831/p.833；复位位要软件清，p.826 注 3）。
2. **引脚走 GPIO 矩阵**（这点和 SPI 不同！）：TRM **p.486 Table 6.11-1** 的 `I2CEXT0_SCL/SDA`
信号索引 **89/90**，且「Direct via IO MUX = **no**」⇒ 输出 `GPIO_FUNCx_OUT_SEL_CFG`
（`OUT_SEL=89/90`、`OEN_SEL=0` 用外设 oe，p.477/p.508）、输入 `GPIO_FUNC89/90_IN_SEL_CFG`
（`SIG_IN_SEL=1`，p.475/p.507）；两线开漏（`CTR.FORCE_OUT` ＋ `GPIO_PINn.PAD_DRIVER=1`）。
固定 **SCL=GPIO18 / SDA=GPIO17**（Datasheet p.17/p.27）。
3. **时序**：`f_SCL = f_I2C_SCLK/(LOW+HIGH+WAIT_HIGH+3)`，九条公式与约束在 TRM **p.991–992 §27.4.7**；
本后端实配 Standard **98.04 kHz** / Fast **370.37 kHz**（都 ≤ 请求值，不往上夹）。
4. **事务**：命令表 `RSTART → WRITE(1+n, ack_check) → STOP`（操作码与 `byte_num`/`ack_*` 出自
TRM **p.993–994 §27.4.9**；事务步骤 **p.997–998 §27.5.1**），TX FIFO 先 `addr<<1` 再数据。
5. **失败处理**：NACK/超时/仲裁失败 ⇒ 错误码写 `a2`（CALL0 返回值寄存器）后 **`ILL` 停机**
（语句位置没有返回值位置；不静默当成功）。

**⚠ 命令字 14 位的位号是跨仓引用**：S3 TRM 的 Figure 27.4-2 是矢量图、无文本层 ⇒ 位号取自同 IP 的
ESP-IDF 头（本仓 C3 包 `registers.c` 已引用，且抽页确认 C3/S3 的 I²C 寄存器逐位一致）；**不是 S3 TRM 抽页**。

**未验证 ✗**：本机没有 S3 板、没有 I²C 从机；也假设二级引导已配好 XTAL/PLL（本后端不配时钟树）。
**未做 ✗**：`read`/`write_read`/`probe`（RX FIFO 读回未接）、4 变体联合的运行期 tag、10 位地址、时钟拉伸；
外部上拉电阻不能省（内部 WPU 只兜底）。


源码：`examples/i2c-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）的 I²C 主机样本**：往地址 0x50（常见 24Cxx EEPROM）写「寄存器 0x00 = 0x5A」，
// 再从 UART0 打一行 `I2C-W:OK`（写成功）或什么都不打（NACK/超时/仲裁失败 ⇒ 停机，不静默当成功）。
//
// 用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `I2cFacts`/`I2cTiming` 里逐条带页号）：
//
//   1. **I2C0**（`0x6001_3000`，TRM **p.408–409**）；I2C0 的时钟门是 **`SYSTEM_I2C_EXT0_CLK_EN`
//      = PERIP_CLK_EN0(0x0018) bit7，复位值 0 ⇒ 必须显式开**（TRM p.831/p.833；复位位要软件清，p.826 注 3）。
//   2. **引脚走 GPIO 矩阵**（这点和 SPI 不同！）：TRM **p.486 Table 6.11-1** 的 `I2CEXT0_SCL/SDA`
//      信号索引 **89/90**，且「Direct via IO MUX = **no**」⇒ 输出 `GPIO_FUNCx_OUT_SEL_CFG`
//      （`OUT_SEL=89/90`、`OEN_SEL=0` 用外设 oe，p.477/p.508）、输入 `GPIO_FUNC89/90_IN_SEL_CFG`
//      （`SIG_IN_SEL=1`，p.475/p.507）；两线开漏（`CTR.FORCE_OUT` ＋ `GPIO_PINn.PAD_DRIVER=1`）。
//      固定 **SCL=GPIO18 / SDA=GPIO17**（Datasheet p.17/p.27）。
//   3. **时序**：`f_SCL = f_I2C_SCLK/(LOW+HIGH+WAIT_HIGH+3)`，九条公式与约束在 TRM **p.991–992 §27.4.7**；
//      本后端实配 Standard **98.04 kHz** / Fast **370.37 kHz**（都 ≤ 请求值，不往上夹）。
//   4. **事务**：命令表 `RSTART → WRITE(1+n, ack_check) → STOP`（操作码与 `byte_num`/`ack_*` 出自
//      TRM **p.993–994 §27.4.9**；事务步骤 **p.997–998 §27.5.1**），TX FIFO 先 `addr<<1` 再数据。
//   5. **失败处理**：NACK/超时/仲裁失败 ⇒ 错误码写 `a2`（CALL0 返回值寄存器）后 **`ILL` 停机**
//      （语句位置没有返回值位置；不静默当成功）。
//
// **⚠ 命令字 14 位的位号是跨仓引用**：S3 TRM 的 Figure 27.4-2 是矢量图、无文本层 ⇒ 位号取自同 IP 的
// ESP-IDF 头（本仓 C3 包 `registers.c` 已引用，且抽页确认 C3/S3 的 I²C 寄存器逐位一致）；**不是 S3 TRM 抽页**。
//
// **未验证 ✗**：本机没有 S3 板、没有 I²C 从机；也假设二级引导已配好 XTAL/PLL（本后端不配时钟树）。
// **未做 ✗**：`read`/`write_read`/`probe`（RX FIFO 读回未接）、4 变体联合的运行期 tag、10 位地址、时钟拉伸；
// 外部上拉电阻不能省（内部 WPU 只兜底）。
import "espressif/esp32s3" as chip

// I2C0 的引脚固定是 SCL=GPIO18 / SDA=GPIO17（芯片包 `[pin.gpio18]`/`[pin.gpio17]`，caps 含 I2c.Master）；
// 这里绑在 SCL 脚上，SDA 由后端按同一句柄配对。
periph bus: I2c.Master(speed = Standard) on chip.gpio18

// TX = GPIO43（IO_MUX Function 0 = U0TXD，TRM p.494）。
periph console: Uart(baud = 115_200) on chip.u0txd

fn main() {
  console.write("I2C-W:")
  // 往从机地址 0x50 写 2 个字节：寄存器地址 0x00、值 0x5A。
  // 地址必须是编译期常量（后端不截断高位）；数据缓冲只收字符串/数组字面量/定长 state u8[N]。
  bus.write(0x50u8, [0x00u8, 0x5Au8])
  console.write("OK\r\n")
}
```


## interrupt-counter

中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。
宿主档跑法（中断按脚本注入，每 250ms 一次）：
zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zy


源码：`examples/interrupt-counter/main.zl`


```zl
// 中断计数（文档里的第三个示例）：EXTI0 在临界区里累加，周期任务据此驱动 LED / PWM。
// 宿主档跑法（中断按脚本注入，每 250ms 一次）：
//   zl build --run --irq EXTI0@250ms examples/interrupt-counter/main.zy
import "zhul/bluepill" as board

periph led:  Gpio.Output on board.led1
periph lamp: Pwm(hz = 1_000) on board.pwm1

state Counter = {
  presses: u16 = 0
  seen: u16 = 0
  level: u8 = 0
}

interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}

every 100ms {
  state.seen = state.presses
  state.level = if state.presses % 2 == 0 { 100 } else { 0 }
  led.set(state.presses % 2 == 0)
  lamp.set(state.level)
}
```


## native-backend

自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。

zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl

与 clang 后端相比：不生成 C、不调用 C 编译器、也不调用链接器——
由 zl 自己编码 Thumb-2 指令、自己写出 ELF。
（进程内还有个极简 Thumb 解释器，用于在开发机上验证这些指令真的算对了。）


源码：`examples/native-backend/main.zl`


```zl
// 自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。
//
//   zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
//
// 与 clang 后端相比：不生成 C、不调用 C 编译器、也不调用链接器——
// 由 zl 自己编码 Thumb-2 指令、自己写出 ELF。
// （进程内还有个极简 Thumb 解释器，用于在开发机上验证这些指令真的算对了。）
fn sum3(a: u16, b: u16, c: u16) -> u16 {
  a + b + c
}

fn scaled(v: u16) -> u16 {
  let k: u16 = 3
  v * k
}

// 条件分支：两个分支都要能走对
fn bigger(a: u16, b: u16) -> u16 {
  if a > b {
    a
  } else {
    b
  }
}

// 循环：1+2+…+n
fn sum_to(n: u16) -> u16 {
  let i: u16 = 1
  let acc: u16 = 0
  while i <= n {
    acc = acc + i
    i = i + 1u16
  }
  acc
}

// 函数间调用（含嵌套调用）
fn twice(v: u16) -> u16 {
  v * 2u16
}

fn quad(v: u16) -> u16 {
  twice(twice(v))
}

fn mix(n: u16) -> u16 {
  sum3(sum_to(n), bigger(n, 3u16), quad(2u16))
}

// 状态单例：一个程序只能有一个 `state`，所有字段都放进去
// （数组写入 + 变量下标读取，含运行期越界检查；越界跳陷阱而不是静默访问）
type Point = { x: i16, y: i16 }
type Phase = Red | Green | Blue

state S = {
  slots: u16[4] = 0
  p: Point = Point(x = 3i16, y = 4i16)
  phase: Phase = Green
}

fn fill(a: u16, b: u16) -> u16 {
  state.slots[0] = 1u16
  state.slots[1] = 2u16
  state.slots[2] = 3u16
  state.slots[3] = 4u16
  let s: u16 = state.slots[0] + state.slots[1]
  s + state.slots[2] + state.slots[3] + a + b
}

fn at(i: u16) -> u16 {
  state.slots[i]
}

// 记录：字段读写（布局与 C 结构体一致：声明序、自然对齐）

fn shift_x(dx: i16) -> i16 {
  state.p.x = state.p.x + dx
  state.p.x + state.p.y
}

// 联合 + match：判别值分派（穷尽 match 由 HIR 保证）

fn phase_code() -> u16 {
  match state.phase {
    Red => 1u16
    Green => 2u16
    Blue => 3u16
  }
}

fn to_blue() -> u16 {
  state.phase = Blue
  phase_code()
}
```


## print-uno

**Arduino UNO 每秒打印递增计数**：复位后先打 `UNO-PRINT`（带 CRLF），之后每 1 s 在 Timer0
溢出中断里打印 `n=<十进制 u32>`（`console.write(state.n)` 走**十进制打印**，不是原始字节）。

用到的能力与出处：

1. `console.write(state.n)`（u32 → 十进制 ASCII）：AVR 后端用 **10 的幂重复减法**
（AVR 无硬件除法）：`CP/CPC` 比较链 + `SUB/SBC` 减链 + `INC` 计数 + 前导零抑制；
证据：`zl-avr-sim` 真跑逐字节对拍（`u32 0xFFFF_FFFF` ⇒ `"4294967295"`）。
2. `console.write("n=")` / `console.write("\r\n")`：字符串按原始字节发。
3. `every 1s { … }`：**Timer0 溢出中断**（基准节拍由后端按 F_CPU 算；板级包给 16 MHz）。
ISR 入口保存 `r0 + SREG + r16..19 + r24..27(+Z)`（所以 `write` 的十进制换算与 UART 环
在中断里是安全的——跨语句状态只在 SRAM）。
4. `state.n = state.n + 1u32`：u32 在 SRAM 里累加（u32 占 4 字节槽）。

**代价提示**：`console.write(<整数>)` 会把十进制换算**内联**进调用点；放一次在 `every` 体里
让镜像明显变大（本示例约 **4.7 KB / 2385 条指令**）——32 KB Flash 的 UNO 仍足够，但如果你要
多处打印，考虑合并成一处或等以后的"共享十进制助手"。

**未验证 ✗**：本机没有 UNO 板；证据是构建产物 + `zl-avr-sim` 的 USART/周期模型真跑 + 十进制对拍。


源码：`examples/print-uno/main.zl`


```zl
// **Arduino UNO 每秒打印递增计数**：复位后先打 `UNO-PRINT`（带 CRLF），之后每 1 s 在 Timer0
// 溢出中断里打印 `n=<十进制 u32>`（`console.write(state.n)` 走**十进制打印**，不是原始字节）。
//
// 用到的能力与出处：
//
//   1. `console.write(state.n)`（u32 → 十进制 ASCII）：AVR 后端用 **10 的幂重复减法**
//      （AVR 无硬件除法）：`CP/CPC` 比较链 + `SUB/SBC` 减链 + `INC` 计数 + 前导零抑制；
//      证据：`zl-avr-sim` 真跑逐字节对拍（`u32 0xFFFF_FFFF` ⇒ `"4294967295"`）。
//   2. `console.write("n=")` / `console.write("\r\n")`：字符串按原始字节发。
//   3. `every 1s { … }`：**Timer0 溢出中断**（基准节拍由后端按 F_CPU 算；板级包给 16 MHz）。
//      ISR 入口保存 `r0 + SREG + r16..19 + r24..27(+Z)`（所以 `write` 的十进制换算与 UART 环
//      在中断里是安全的——跨语句状态只在 SRAM）。
//   4. `state.n = state.n + 1u32`：u32 在 SRAM 里累加（u32 占 4 字节槽）。
//
// **代价提示**：`console.write(<整数>)` 会把十进制换算**内联**进调用点；放一次在 `every` 体里
// 让镜像明显变大（本示例约 **4.7 KB / 2385 条指令**）——32 KB Flash 的 UNO 仍足够，但如果你要
// 多处打印，考虑合并成一处或等以后的"共享十进制助手"。
//
// **未验证 ✗**：本机没有 UNO 板；证据是构建产物 + `zl-avr-sim` 的 USART/周期模型真跑 + 十进制对拍。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// UNO 的 USART0 TX = PD1（数据手册 p.3 引脚表）；波特率按板级 16 MHz 算。
periph console: Uart(baud = 115_200) on chip.pd1

state S = {
  n: u32 = 0
}

every 1s {
  console.write("n=")
  // 运行期 u32 ⇒ 十进制 ASCII（"0"、"1"、…、"4294967295"）。
  console.write(state.n)
  console.write("\r\n")
  state.n = state.n + 1u32
}

fn main() {
  console.write_line("UNO-PRINT")
}
```


## pwm-c3

ESP32-C3 的 **LEDC/PWM** 最小示例（真机档）。

跑法：
zl build --release --target zhul/rv32imc \
--cc /opt/homebrew/opt/llvm/bin/clang examples/pwm-c3/main.zl

板级包 `espressif/esp32c3_devkitm_1` 把 `pwm1` 绑在 IO2（一块空闲的排针脚）；
芯片包的 `zl_pwm_init_pin`/`zl_pwm_write_pin` 落到 **LEDC**（来源逐条写在
`packages/chip/espressif/esp32c3/registers.c` 的 LEDC 一节）。

**注意**：这颗板子的板载 RGB LED（GPIO8）是 WS2812 单总线器件，普通 PWM 不会让它
亮出可控颜色 —— 所以这个示例用的是排针上的 IO2（接一个 LED + 限流电阻即可看到呼吸）。


源码：`examples/pwm-c3/main.zl`


```zl
// ESP32-C3 的 **LEDC/PWM** 最小示例（真机档）。
//
// 跑法：
//   zl build --release --target zhul/rv32imc \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/pwm-c3/main.zl
//
// 板级包 `espressif/esp32c3_devkitm_1` 把 `pwm1` 绑在 IO2（一块空闲的排针脚）；
// 芯片包的 `zl_pwm_init_pin`/`zl_pwm_write_pin` 落到 **LEDC**（来源逐条写在
// `packages/chip/espressif/esp32c3/registers.c` 的 LEDC 一节）。
//
// **注意**：这颗板子的板载 RGB LED（GPIO8）是 WS2812 单总线器件，普通 PWM 不会让它
// 亮出可控颜色 —— 所以这个示例用的是排针上的 IO2（接一个 LED + 限流电阻即可看到呼吸）。
import "espressif/esp32c3_devkitm_1" as board

periph pwm: Pwm(hz = 1_000) on board.pwm1

state Ramp = {
  // 占空比 0..100 来回走：每 20ms 一步
  duty: u32 = 0
  up: bool = true
}

every 20ms {
  if state.up {
    state.duty = state.duty +% 5
    if state.duty >= 100u32 {
      state.up = false
    }
  } else {
    state.duty = state.duty -% 5
    if state.duty == 0u32 {
      state.up = true
    }
  }
  pwm.set(state.duty as u8)
}
```


## pwm-pair-multi-s3

**ESP32-S3 多对互补 PWM 样本**：MCPWM 多对/多模块（task-60）。

资源规则（TRM p.1329 §36.3 / p.408/p.409；`crates/zl-cgen-xtensa` 的 `plan_mcpwm_pairs`）：
* 每对 `PwmPair` 占一个 **operator**（一对 PWMxA/PWMxB + 一个死区模块）；
* **MCPWM0 前 3 对、MCPWM1 后 3 对 ⇒ 最多 6 对**；第 7 对 ⇒ 编译期 `E8002`。
* **同一模块内 `hz` 相同 ⇒ 共享一个 timer**（`TIMERx_CFG0` 只写一次）；不同 `hz` 各占新 timer
（每模块 3 timer）⇒ 同一 timer 上必然同频。
* 信号：MCPWM0 从 GPIO 矩阵信号 **160** 起（160/161、162/163、164/165），MCPWM1 从 **166** 起
（TRM p.489 Table 6.11-1）；两根脚都经 `GPIO_FUNCx_OUT_SEL_CFG` + IO_MUX（p.508/p.514）。

本示例：三对都在 MCPWM0 —— drv_a/drv_b 同为 20 kHz（**共享 timer0**），drv_c 为 1 kHz（**独立 timer1**）。
**未验证 ✗**：本机没有 S3 板/示波器；波形（周期/死区/互补）一次都没量过；`PWM_clk=160 MHz` 是 TRM
公式推论（p.1364 `PWM_clk = 6.25 ns × (PRESCALE+1)`，本后端 PRESCALE=0）。


源码：`examples/pwm-pair-multi-s3/main.zl`


```zl
// **ESP32-S3 多对互补 PWM 样本**：MCPWM 多对/多模块（task-60）。
//
// 资源规则（TRM p.1329 §36.3 / p.408/p.409；`crates/zl-cgen-xtensa` 的 `plan_mcpwm_pairs`）：
//   * 每对 `PwmPair` 占一个 **operator**（一对 PWMxA/PWMxB + 一个死区模块）；
//   * **MCPWM0 前 3 对、MCPWM1 后 3 对 ⇒ 最多 6 对**；第 7 对 ⇒ 编译期 `E8002`。
//   * **同一模块内 `hz` 相同 ⇒ 共享一个 timer**（`TIMERx_CFG0` 只写一次）；不同 `hz` 各占新 timer
//     （每模块 3 timer）⇒ 同一 timer 上必然同频。
//   * 信号：MCPWM0 从 GPIO 矩阵信号 **160** 起（160/161、162/163、164/165），MCPWM1 从 **166** 起
//     （TRM p.489 Table 6.11-1）；两根脚都经 `GPIO_FUNCx_OUT_SEL_CFG` + IO_MUX（p.508/p.514）。
//
// 本示例：三对都在 MCPWM0 —— drv_a/drv_b 同为 20 kHz（**共享 timer0**），drv_c 为 1 kHz（**独立 timer1**）。
// **未验证 ✗**：本机没有 S3 板/示波器；波形（周期/死区/互补）一次都没量过；`PWM_clk=160 MHz` 是 TRM
// 公式推论（p.1364 `PWM_clk = 6.25 ns × (PRESCALE+1)`，本后端 PRESCALE=0）。
import "espressif/esp32s3" as chip

// 20 kHz、死区 500 ns；两对同频 ⇒ 共用 timer0（只写一次 TIMER0_CFG0）。
periph drv_a: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)
periph drv_b: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio6, chip.gpio7)

// 1 kHz、死区 1 µs；不同频 ⇒ 独立 timer1。
periph drv_c: PwmPair(hz = 1_000, dead_time_ns = 1_000) on (chip.gpio8, chip.gpio9)

fn main() {
  // 三对各自动自己的 operator 的 TSTMP_B/FORCE（TEZ 影子生效，互不影响）。
  drv_a.set(50u8) // 主输出 50%
  drv_b.set(25u8) // 主输出 25%
  drv_c.set(75u8) // 主输出 75%
}
```


## pwm-pair-s3

**ESP32-S3 互补 PWM 样本**：MCPWM0 的一对输出（GPIO4 = PWMxA 主输出、GPIO5 = PWMxB 互补输出），
20 kHz、**硬件死区 500 ns**（上升/下降沿独立可配，由 TRM 第 36 章的死区发生器完成）。

语法（决策 6 的 B 路线：独立 `PwmPair` 族，不动 `Pwm`）：
`on <主脚>` ＋ 体外配置 `pin_b = <互补脚>`；解析器本来就有 periph 体内的 `名字 = 路径` 设置，
所以**没有为双引脚改语法**。`on (a, b)` 这种元组写法**当前不支持**（要支持得改 zl-syntax）。

出处（逐条 TRM 页号，`crates/zl-cgen-xtensa` 的 `McpwmFacts` 里有完整列表）：

1. MCPWM0 基址 `0x6001_E000`（TRM **p.408**）；章 = **第 36 章（p.1327 起）**；硬件死区特性
**p.1327 §36.2 Features**「Configurable dead-time on rising and falling edges; each set up
independently」＋ **Table 36.3-1 p.1331**。
2. 时钟门：`SYSTEM_PERIP_CLK_EN0` 的 **bit18 `SYSTEM_PWM0_CLK_EN`（复位 0）**、`SYSTEM_PERIP_RST_EN0`
的 **bit18 `SYSTEM_PWM0_RST`**（**p.831/p.833**）；`MCPWM_CLK_CFG.CLK_PRESCALE[7:0]`
⇒ **PWM_clk = 6.25 ns × (PRESCALE+1)**（**p.1364**），本后端取 PRESCALE=0 ⇒ 160 MHz。
3. 频率：`TIMER0_CFG0` 的 `PRESCALE[7:0]`/`PERIOD[23:8]`、`TIMER0_CFG1` 的 `START`/`MOD`
（**p.1364/1365**）；增计数 **fPWM = PT0_clk/(PERIOD+1)**（**p.1333 §36.3.2.2**）
⇒ 20 kHz 时 PERIOD=7999、PRESCALE=0。
4. 占空比/动作：`GEN0_TSTMP_B`（**p.1375**）＋ Figure 36.3-15（**p.1344**）「PWMxA 的占空调制由 B 决定、
高有效、与 B 成正比」；`GEN0_A/B` 在 UTEZ 置高、UTEB 置低（**p.1377/1378**）；端点用 `GEN0_FORCE`
（**p.1376**）给恒定电平。`UPDATE_CFG.GLOBAL_UP_EN`（**p.1405**）打开影子寄存器（TEZ 生效、无毛刺）。
5. 死区：`DT0_CFG`（**p.1379**，AHC 模式 = Table 36.3-6 **p.1352**；`RED/FED_OUTBYPASS=0`）＋
`DT0_RED/FED_CFG` 16 位 tick（**p.1379/1380**），**RED = DT_RED × T_DT_clk**（**p.1355**）；
T_DT_clk = PWM_clk ⇒ **死区量化 6.25 ns/tick** ⇒ 500 ns = **80 tick**。
6. 引脚：GPIO 矩阵输出信号 **160 = `pwm0_out0a`、161 = `pwm0_out0b`**（TRM **p.489** Table 6.11-1 续；
Direct via IO MUX = no ⇒ 必须走矩阵）；`GPIO_FUNCx_OUT_SEL_CFG = 0x0554 + 4x`（**p.508**）；
IO_MUX `MCU_SEL=1`（**p.514/p.477**）；引脚 GPIO4/GPIO5（Datasheet **p.16** Pin 9/10）。

**语义**：`set(percent)` 的 percent = **PWMxA（主输出）的高电平占比**；互补输出 = 反相再扣掉死区。
中间档 `TSTMP_B = round(percent·N/100) + RED`（TEZ 生效）；0%/100% 用 `GEN0_FORCE` 给恒定电平；
若「占空比 + 2×死区」超过一个周期 ⇒ 编译期 `E8002` / 运行期停机（**不夹取**，死区吃掉占空比是物理事实）。

**未验证 ✗**：本机没有 S3 板/示波器 ⇒ **波形一次都没量过**；**PWM_clk=160 MHz 是 TRM 公式推论**（不是实测）；
死区 500 ns 是否真的出现在两个上升沿之间、端点恒定电平、TEZ 生效时刻都只能上板量。
**未做 ✗**：多对（operator1/2、MCPWM1）、Fault/Carrier/Capture、timer 同步/相位、运行期改频率/死区。


源码：`examples/pwm-pair-s3/main.zl`


```zl
// **ESP32-S3 互补 PWM 样本**：MCPWM0 的一对输出（GPIO4 = PWMxA 主输出、GPIO5 = PWMxB 互补输出），
// 20 kHz、**硬件死区 500 ns**（上升/下降沿独立可配，由 TRM 第 36 章的死区发生器完成）。
//
// 语法（决策 6 的 B 路线：独立 `PwmPair` 族，不动 `Pwm`）：
//   `on <主脚>` ＋ 体外配置 `pin_b = <互补脚>`；解析器本来就有 periph 体内的 `名字 = 路径` 设置，
//   所以**没有为双引脚改语法**。`on (a, b)` 这种元组写法**当前不支持**（要支持得改 zl-syntax）。
//
// 出处（逐条 TRM 页号，`crates/zl-cgen-xtensa` 的 `McpwmFacts` 里有完整列表）：
//
//   1. MCPWM0 基址 `0x6001_E000`（TRM **p.408**）；章 = **第 36 章（p.1327 起）**；硬件死区特性
//      **p.1327 §36.2 Features**「Configurable dead-time on rising and falling edges; each set up
//      independently」＋ **Table 36.3-1 p.1331**。
//   2. 时钟门：`SYSTEM_PERIP_CLK_EN0` 的 **bit18 `SYSTEM_PWM0_CLK_EN`（复位 0）**、`SYSTEM_PERIP_RST_EN0`
//      的 **bit18 `SYSTEM_PWM0_RST`**（**p.831/p.833**）；`MCPWM_CLK_CFG.CLK_PRESCALE[7:0]`
//      ⇒ **PWM_clk = 6.25 ns × (PRESCALE+1)**（**p.1364**），本后端取 PRESCALE=0 ⇒ 160 MHz。
//   3. 频率：`TIMER0_CFG0` 的 `PRESCALE[7:0]`/`PERIOD[23:8]`、`TIMER0_CFG1` 的 `START`/`MOD`
//      （**p.1364/1365**）；增计数 **fPWM = PT0_clk/(PERIOD+1)**（**p.1333 §36.3.2.2**）
//      ⇒ 20 kHz 时 PERIOD=7999、PRESCALE=0。
//   4. 占空比/动作：`GEN0_TSTMP_B`（**p.1375**）＋ Figure 36.3-15（**p.1344**）「PWMxA 的占空调制由 B 决定、
//      高有效、与 B 成正比」；`GEN0_A/B` 在 UTEZ 置高、UTEB 置低（**p.1377/1378**）；端点用 `GEN0_FORCE`
//      （**p.1376**）给恒定电平。`UPDATE_CFG.GLOBAL_UP_EN`（**p.1405**）打开影子寄存器（TEZ 生效、无毛刺）。
//   5. 死区：`DT0_CFG`（**p.1379**，AHC 模式 = Table 36.3-6 **p.1352**；`RED/FED_OUTBYPASS=0`）＋
//      `DT0_RED/FED_CFG` 16 位 tick（**p.1379/1380**），**RED = DT_RED × T_DT_clk**（**p.1355**）；
//      T_DT_clk = PWM_clk ⇒ **死区量化 6.25 ns/tick** ⇒ 500 ns = **80 tick**。
//   6. 引脚：GPIO 矩阵输出信号 **160 = `pwm0_out0a`、161 = `pwm0_out0b`**（TRM **p.489** Table 6.11-1 续；
//      Direct via IO MUX = no ⇒ 必须走矩阵）；`GPIO_FUNCx_OUT_SEL_CFG = 0x0554 + 4x`（**p.508**）；
//      IO_MUX `MCU_SEL=1`（**p.514/p.477**）；引脚 GPIO4/GPIO5（Datasheet **p.16** Pin 9/10）。
//
// **语义**：`set(percent)` 的 percent = **PWMxA（主输出）的高电平占比**；互补输出 = 反相再扣掉死区。
// 中间档 `TSTMP_B = round(percent·N/100) + RED`（TEZ 生效）；0%/100% 用 `GEN0_FORCE` 给恒定电平；
// 若「占空比 + 2×死区」超过一个周期 ⇒ 编译期 `E8002` / 运行期停机（**不夹取**，死区吃掉占空比是物理事实）。
//
// **未验证 ✗**：本机没有 S3 板/示波器 ⇒ **波形一次都没量过**；**PWM_clk=160 MHz 是 TRM 公式推论**（不是实测）；
// 死区 500 ns 是否真的出现在两个上升沿之间、端点恒定电平、TEZ 生效时刻都只能上板量。
// **未做 ✗**：多对（operator1/2、MCPWM1）、Fault/Carrier/Capture、timer 同步/相位、运行期改频率/死区。
import "espressif/esp32s3" as chip

// 主输出 GPIO4（PWMxA）、互补输出 GPIO5（PWMxB）；20 kHz、死区 500 ns。
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {
  pin_b = chip.gpio5
}

fn main() {
  // 50% 占空比（主输出高 50% 周期，互补输出 = 剩下的部分扣掉死区）。
  drv.set(50u8)
}
```


## pwm-s3

**ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100%
（从 `state.level` 运行期表达式调 `pwm.set(...)`，验证运行期百分比路径）。

用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `PwmFacts` 里逐条带页号）：

1. **LEDC 通道 0**（基址 `0x6001_9000`，TRM p.408；第 35 章 p.1310 起）：`fn main` 入口初始化
SYSCON 开 LEDC 时钟/复位脉冲（`SYSTEM_LEDC_CLK_EN/RST` = PERIP_CLK_EN0/_RST_EN0 **bit12，
时钟门复位值 0**，TRM p.831/p.833）→ `LEDC_CONF`（CLK_EN｜APB_CLK_SEL=1）→ `LEDC_TIMER0_CONF`
（小数分频 `A+B/256`，p.1312；`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`，p.1313）→ 通道 0。
2. **占空比**：`duty = round(percent·2^DUTY_RES/100)`（四舍五入），写 `LEDC_CH0_DUTY`（bits18:0，
p.1321）并置 `PARA_UP_CH0`（**新值在下次计数器溢出生效**，p.1313/p.1315）。
3. **引脚经 GPIO 矩阵**（LEDC 的 IO MUX 直连 = no）：`ledc_ls_sig_out0` = 信号 **73**
（TRM p.485–486 Table 6.11-1），`GPIO_FUNC11_OUT_SEL_CFG` 的 `OUT_SEL=73`＋`OEN_SEL=0`（p.508），
IO_MUX `MCU_SEL=1`（p.477/p.514）；引脚 **GPIO11**（Datasheet p.16）。

**未验证 ✗**：本机没有 S3 板、没有示波器 ⇒ 波形一次都没量过；**APB=80 MHz 是假设**（本后端不配时钟树，
频率由 `fPWM = f_clk/(CLK_DIV·2^DUTY_RES)` 推出，实际频率取决于二级引导配的 APB 时钟）。
**未做 ✗**：`invert`/`complementary`/`dead_time_ns`（MIR 里还没有字段）、多通道、渐变/中断/dither。


源码：`examples/pwm-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）的 PWM 输出样本**：1 kHz、占空比 10% → 20% → … → 90% → 100%
// （从 `state.level` 运行期表达式调 `pwm.set(...)`，验证运行期百分比路径）。
//
// 用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `PwmFacts` 里逐条带页号）：
//
//   1. **LEDC 通道 0**（基址 `0x6001_9000`，TRM p.408；第 35 章 p.1310 起）：`fn main` 入口初始化
//      SYSCON 开 LEDC 时钟/复位脉冲（`SYSTEM_LEDC_CLK_EN/RST` = PERIP_CLK_EN0/_RST_EN0 **bit12，
//      时钟门复位值 0**，TRM p.831/p.833）→ `LEDC_CONF`（CLK_EN｜APB_CLK_SEL=1）→ `LEDC_TIMER0_CONF`
//      （小数分频 `A+B/256`，p.1312；`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`，p.1313）→ 通道 0。
//   2. **占空比**：`duty = round(percent·2^DUTY_RES/100)`（四舍五入），写 `LEDC_CH0_DUTY`（bits18:0，
//      p.1321）并置 `PARA_UP_CH0`（**新值在下次计数器溢出生效**，p.1313/p.1315）。
//   3. **引脚经 GPIO 矩阵**（LEDC 的 IO MUX 直连 = no）：`ledc_ls_sig_out0` = 信号 **73**
//      （TRM p.485–486 Table 6.11-1），`GPIO_FUNC11_OUT_SEL_CFG` 的 `OUT_SEL=73`＋`OEN_SEL=0`（p.508），
//      IO_MUX `MCU_SEL=1`（p.477/p.514）；引脚 **GPIO11**（Datasheet p.16）。
//
// **未验证 ✗**：本机没有 S3 板、没有示波器 ⇒ 波形一次都没量过；**APB=80 MHz 是假设**（本后端不配时钟树，
// 频率由 `fPWM = f_clk/(CLK_DIV·2^DUTY_RES)` 推出，实际频率取决于二级引导配的 APB 时钟）。
// **未做 ✗**：`invert`/`complementary`/`dead_time_ns`（MIR 里还没有字段）、多通道、渐变/中断/dither。
import "espressif/esp32s3" as chip

// PWM 通道 0 的输出脚固定是 **GPIO11**（芯片包 `[pin.gpio11]` 的 caps 含 `Pwm`）；
// 频率 1 kHz 在 LEDC 可表示范围（约 4.77 Hz .. 40 MHz）内。
periph pwm: Pwm(hz = 1_000) on chip.gpio11

state S = {
  level: u8 = 10
}

fn main() {
  // 编译期常量 50% ⇒ 下译期直接算成 DUTY，不占运行期软乘/软除。
  pwm.set(50u8)
  // 运行期表达式 ⇒ 后端先做 `percent ≤ 100` 检查（越界 ⇒ a2=5 + ILL），再用软乘/软除助手算 DUTY。
  while state.level < 90u8 {
    state.level = state.level + 10u8
    pwm.set(state.level)
  }
  pwm.set(100u8)
}
```


## pwm-uno

**Arduino UNO PWM 呼吸灯**：Timer1 Fast PWM（WGM13:0 = 14，TOP = ICR1）在 **PB1（OC1A）**
上输出 1 kHz，占空比每 20 ms ±5%，在 0→100→0 之间来回。

用到的能力与出处（`crates/zl-cgen-avr/src/lib.rs` 的模块头与芯片包 `SOURCE §10` 里逐条带页号）：

1. `Pwm(hz = 1_000) on chip.pb1`：**PB1 = OC1A**（数据手册 **p.3 Figure 1-1**）；Timer1 是 16 位、
两个独立输出比较单元；Fast PWM 模式 **WGM13:0 = 14（TOP = ICR1）**（**Table 15-5 p.109**）。
初始化：`TCCR1B=0` 停表 → `TCCR1A=0x02`（WGM11，COM 先断）→ `ICR1=TOP`（16 位寄存器**高字节先**，
§15.3 p.91-93）→ `DDRB.PB1=1`/`PORTB.PB1=0` → `TCCR1B=0x18|CS`（WGM13:12 + 预分频，Table 15-6 p.110）；
`fOCnxPWM = F_CPU/(N·(1+TOP))`（**§15.9.3 p.102**）；1 kHz/16 MHz ⇒ TOP=15999、N=1。
2. `lamp.set(state.level)`（**运行期** percent）：后端算 `high = round(p·(TOP+1)/100)`、`OCR1A = high − 1`
（非反相：BOTTOM 置位、比较匹配清零，**§15.9.3 p.101**）；p=0/p=100 用 **COM 位断开 + GPIO 电平**表达
（`OCR=0` 撞拍、`OCR=TOP` 是手册特例，**Table 15-3 注 1 p.108**）⇒ 端点确定。
3. `every 20ms { … }`：**Timer0** 溢出中断（与 Timer1 PWM 是两个定时器，互不冲突；Timer0 的 PWM 脚
PD6/PD5 会被后端点名"Timer0 已给 every/仅 8 位"）。
4. `state.level: u8` / `state.up: bool`：SRAM 状态。

**未验证 ✗**：本机没有 UNO 板/示波器 ⇒ **波形一次都没量过**；证据是 `zl-avr-sim` 的**寄存器级真跑**
（25% ⇒ `TCCR1A=0x82`、`TCCR1B=0x19`、`ICR1=15999`、`OCR1A=3999`；运行期 40% ⇒ OCR=6399；端点/越界）
与构建产物（**sim 未建模 Timer1 计数/OC 输出 ⇒ 没有"25% ⇒ 高电平 25% 周期"的时序真跑**）。


源码：`examples/pwm-uno/main.zl`


```zl
// **Arduino UNO PWM 呼吸灯**：Timer1 Fast PWM（WGM13:0 = 14，TOP = ICR1）在 **PB1（OC1A）**
// 上输出 1 kHz，占空比每 20 ms ±5%，在 0→100→0 之间来回。
//
// 用到的能力与出处（`crates/zl-cgen-avr/src/lib.rs` 的模块头与芯片包 `SOURCE §10` 里逐条带页号）：
//
//   1. `Pwm(hz = 1_000) on chip.pb1`：**PB1 = OC1A**（数据手册 **p.3 Figure 1-1**）；Timer1 是 16 位、
//      两个独立输出比较单元；Fast PWM 模式 **WGM13:0 = 14（TOP = ICR1）**（**Table 15-5 p.109**）。
//      初始化：`TCCR1B=0` 停表 → `TCCR1A=0x02`（WGM11，COM 先断）→ `ICR1=TOP`（16 位寄存器**高字节先**，
//      §15.3 p.91-93）→ `DDRB.PB1=1`/`PORTB.PB1=0` → `TCCR1B=0x18|CS`（WGM13:12 + 预分频，Table 15-6 p.110）；
//      `fOCnxPWM = F_CPU/(N·(1+TOP))`（**§15.9.3 p.102**）；1 kHz/16 MHz ⇒ TOP=15999、N=1。
//   2. `lamp.set(state.level)`（**运行期** percent）：后端算 `high = round(p·(TOP+1)/100)`、`OCR1A = high − 1`
//      （非反相：BOTTOM 置位、比较匹配清零，**§15.9.3 p.101**）；p=0/p=100 用 **COM 位断开 + GPIO 电平**表达
//      （`OCR=0` 撞拍、`OCR=TOP` 是手册特例，**Table 15-3 注 1 p.108**）⇒ 端点确定。
//   3. `every 20ms { … }`：**Timer0** 溢出中断（与 Timer1 PWM 是两个定时器，互不冲突；Timer0 的 PWM 脚
//      PD6/PD5 会被后端点名"Timer0 已给 every/仅 8 位"）。
//   4. `state.level: u8` / `state.up: bool`：SRAM 状态。
//
// **未验证 ✗**：本机没有 UNO 板/示波器 ⇒ **波形一次都没量过**；证据是 `zl-avr-sim` 的**寄存器级真跑**
// （25% ⇒ `TCCR1A=0x82`、`TCCR1B=0x19`、`ICR1=15999`、`OCR1A=3999`；运行期 40% ⇒ OCR=6399；端点/越界）
// 与构建产物（**sim 未建模 Timer1 计数/OC 输出 ⇒ 没有"25% ⇒ 高电平 25% 周期"的时序真跑**）。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// UNO 的 Timer1 通道 A = PB1（OC1A，p.3）；1 kHz 由板级 16 MHz 算（TOP=15999，N=1）。
periph lamp: Pwm(hz = 1_000) on chip.pb1

state S = {
  level: u8 = 0
  up:    bool = true
}

every 20ms {
  if state.up {
    state.level = state.level + 5u8
    if state.level >= 100u8 {
      state.level = 100u8
      state.up = false
    }
  } else {
    if state.level <= 5u8 {
      state.level = 0u8
      state.up = true
    } else {
      state.level = state.level - 5u8
    }
  }
  lamp.set(state.level)
}

fn main() {
  // 上电先给 0%（COM 断开 + PB1 低电平）。
  lamp.set(0u8)
}
```


## record-point

记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。

演示：记录声明 / 构造式 `Point(x = …)`（**没有**记录字面量）/ 字段读写 /
记录作为函数参数与返回值。跑法： zl build --run examples/record-point/main.zl


源码：`examples/record-point/main.zl`


```zl
// 记录类型：定长、按声明序布局、名义等价（两个字段相同的记录**不兼容**）。
//
// 演示：记录声明 / 构造式 `Point(x = …)`（**没有**记录字面量）/ 字段读写 /
//       记录作为函数参数与返回值。跑法： zl build --run examples/record-point/main.zl
type Point = { x: i16
               y: i16 }

// 记录按值传递与返回（本语言没有指针/引用可选传参，记录直接按值）
fn shift(p: Point, dx: i16) -> Point {
  Point(x = p.x +% dx, y = p.y)
}

state S = {
  p: Point = Point(x = 1i16, y = 2i16)   // 初值必须是编译期常量
  sum: i16 = 0
  steps: u16 = 0
}

every 100ms {
  state.p = shift(state.p, 2i16)
  state.sum = state.p.x + state.p.y
  state.steps = state.steps +% 1
}
```


## running-light

流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。

这个例子想展示的是"嵌入式里最容易写错的东西"在本语言里怎么写：
- 流水位置用**联合**表示 → "下一个位置"由**穷尽 match** 保证不漏分支（漏一个就是 E3007）
- 灯的亮灭由**位置判定**导出 → 不存在"四个灯状态不同步"的可能
- 绑定写在 `on board.ledN` → 换板子只改板级包，不动这份业务代码

宿主档（能直接看到时序与每盏灯的翻转次数）：
zl build --run examples/running-light/main.zl
真机档（生成 STM32F103 的寄存器写，产出 app.elf/app.bin）：
zl build --target thumbv7m-none-eabi examples/running-light/main.zl


源码：`examples/running-light/main.zl`


```zl
// 流水灯：四个 LED 依次点亮、循环推进（每 120ms 走一格）。
//
// 这个例子想展示的是"嵌入式里最容易写错的东西"在本语言里怎么写：
//   - 流水位置用**联合**表示 → "下一个位置"由**穷尽 match** 保证不漏分支（漏一个就是 E3007）
//   - 灯的亮灭由**位置判定**导出 → 不存在"四个灯状态不同步"的可能
//   - 绑定写在 `on board.ledN` → 换板子只改板级包，不动这份业务代码
//
// 宿主档（能直接看到时序与每盏灯的翻转次数）：
//   zl build --run examples/running-light/main.zl
// 真机档（生成 STM32F103 的寄存器写，产出 app.elf/app.bin）：
//   zl build --target thumbv7m-none-eabi examples/running-light/main.zl
import "zhul/bluepill" as board

// 四个灯都是"输出"，具体引脚由板级包绑定（led1 = 板载 PC13）
periph led1: Gpio.Output on board.led1
periph led2: Gpio.Output on board.led2
periph led3: Gpio.Output on board.led3
periph led4: Gpio.Output on board.led4

// 流水位置：联合类型，穷尽 match 才能取下一个
type Spot = S1 | S2 | S3 | S4

state Walk = {
  spot: Spot = S1
  laps: u16 = 0
}

// 下一个位置。四个分支缺任何一个 → E3007（并提示缺少哪个）
fn next(spot: Spot) -> Spot {
  match spot {
    S1 => S2
    S2 => S3
    S3 => S4
    S4 => S1
  }
}

every 120ms {
  state.spot = next(state.spot)
  if state.spot == S1 {
    state.laps = state.laps +% 1
  }
  // 每盏灯只在"轮到自己"时为真 —— 流水效果由此导出
  led1.set(state.spot == S1)
  led2.set(state.spot == S2)
  led3.set(state.spot == S3)
  led4.set(state.spot == S4)
}
```


## servo-sweep

zhul/sg90 的最小示例（**真机档**）：
zl build --target thumbv7m-none-eabi examples/servo-sweep/main.zl

接线：舵机信号线 → BluePill 的 PA1（TIM2_CH2，板级包的 `pwm1`），
舵机电源用**独立 4.8V 电源**、地与 BluePill 共地（不要从板子的 3.3V 取电）。
帧率 **必须 50 Hz**（`servo.set_angle` 无法运行期读句柄配置，见包 README）。

**真板未验证**：本机没有 SG90，也没有示波器 —— 这里只证明"能编进固件、
生成的初始化真的写 50 Hz、每个角度写到正确的占空比"。


源码：`examples/servo-sweep/main.zl`


```zl
// zhul/sg90 的最小示例（**真机档**）：
//   zl build --target thumbv7m-none-eabi examples/servo-sweep/main.zl
//
// 接线：舵机信号线 → BluePill 的 PA1（TIM2_CH2，板级包的 `pwm1`），
//       舵机电源用**独立 4.8V 电源**、地与 BluePill 共地（不要从板子的 3.3V 取电）。
// 帧率 **必须 50 Hz**（`servo.set_angle` 无法运行期读句柄配置，见包 README）。
//
// **真板未验证**：本机没有 SG90，也没有示波器 —— 这里只证明"能编进固件、
// 生成的初始化真的写 50 Hz、每个角度写到正确的占空比"。

import "zhul/bluepill" as board
import "zhul/sg90" as servo

periph pwm: Pwm(hz = 50) on board.pwm1

state Sweep = {
  deg: i16 = -90i16
  up: bool = true
}

every 20ms {
  if state.up {
    state.deg = state.deg + 10i16
    if state.deg >= 90i16 {
      state.up = false
    }
  } else {
    state.deg = state.deg - 10i16
    if state.deg <= -90i16 {
      state.up = true
    }
  }
  let rc: u8 = servo.set_angle(pwm, state.deg)
  if rc != servo.OK {
    // 越界是**具名错误码**（不写寄存器）；程序自己决定怎么处理
    pwm.set(0u8)
  }
}
```


## spi-s3

**ESP32-S3（Xtensa LX7）的 SPI 主机样本**：往从机写一个字节（0x9F），再全双工收 3 字节，
然后把收到的 3 字节从 UART0 打出去（`SPI-ID:` 后面跟 3 个原始字节 + CRLF）。

用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `SpiFacts` 里逐条带页号）：

1. **GP-SPI2**（`0x6002_4000`）：S3 的 SPI0/SPI1 是 **flash/PSRAM 专用**（TRM p.1106 §30.1），
通用主机只能用 GP-SPI2。初始化：开 SPI2 时钟 / 复位脉冲（SYSCON 的 PERIP_CLK_EN0/
PERIP_RST_EN0 bit6，TRM p.831/p.833；复位位必须软件清，p.826 注 3）→ `SPI_CLK_GATE` →
`SPI_SLAVE=0`（主机）→ `SPI_CLOCK` 分频（`f = f_APB/((PRE+1)(N+1))`，且主机要求
`L=N`、`H=(N+1)/2−1`，TRM p.1164）→ `SPI_MISC`（CPOL/关 CS1..5）→ 四脚 IO_MUX。
2. **引脚 = IO MUX Function2 直连**（不需要 GPIO 矩阵信号索引）：GPIO34=CS0、35=MOSI(FSPID)、
36=SCLK(FSPICLK)、37=MISO(FSPIQ) —— TRM **p.493 Table 6.12-1** ＋ **p.486–487**（这些信号
"Direct via IO MUX = yes"）。
3. **传输**：把字节装进 `SPI_W0..W15` → `SPI_MS_DATA_BITLEN` → `SPI_USER` → 复位三个 AFIFO →
`SPI_UPDATE` 并轮询自清 → 置 `SPI_CMD.USR`（bit24）并轮询自清（TRM p.1153–1163）；
全双工再把 W 里的 MISO 字节拆回 `inout` 缓冲。
4. UART：`console.write` 字符串 + **运行期 u8 数组**（这里元素是 `state.rx[i]`，常量下标）。

**假设与未验证 ✗**：① 假设二级引导已把 PLL/APB 配到 80 MHz（本后端不配时钟树；80 MHz 是
`SPI_CLOCK` 分频公式的分子，见 TRM p.533 Table 7.2-4 与 p.1165 的 `MST_CLK_SEL=1`）；
② 本机没有 S3 板、也没接从机 ⇒ 一次都没在真板上跑过；③ CS 用复位值（setup/hold 未按从机调）、
只用 CS0；④ 8 线 flash/PSRAM 模组上 GPIO34..37 被占用（Datasheet **p.26 §2.3.5** 的 P3），
那种模组要用另一组 FSPI 脚（GPIO10..14 的 F4）或走 GPIO 矩阵。

接从机时：把 CS/SCLK/MOSI/MISO 接到 GPIO34/36/35/37（注意 34=CS0、35=MOSI、36=SCLK、37=MISO），
从机若用 3 线/半双工，就把下面 `transfer` 换成 `write`。


源码：`examples/spi-s3/main.zl`


```zl
// **ESP32-S3（Xtensa LX7）的 SPI 主机样本**：往从机写一个字节（0x9F），再全双工收 3 字节，
// 然后把收到的 3 字节从 UART0 打出去（`SPI-ID:` 后面跟 3 个原始字节 + CRLF）。
//
// 用到的能力与出处（`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `SpiFacts` 里逐条带页号）：
//
//   1. **GP-SPI2**（`0x6002_4000`）：S3 的 SPI0/SPI1 是 **flash/PSRAM 专用**（TRM p.1106 §30.1），
//      通用主机只能用 GP-SPI2。初始化：开 SPI2 时钟 / 复位脉冲（SYSCON 的 PERIP_CLK_EN0/
//      PERIP_RST_EN0 bit6，TRM p.831/p.833；复位位必须软件清，p.826 注 3）→ `SPI_CLK_GATE` →
//      `SPI_SLAVE=0`（主机）→ `SPI_CLOCK` 分频（`f = f_APB/((PRE+1)(N+1))`，且主机要求
//      `L=N`、`H=(N+1)/2−1`，TRM p.1164）→ `SPI_MISC`（CPOL/关 CS1..5）→ 四脚 IO_MUX。
//   2. **引脚 = IO MUX Function2 直连**（不需要 GPIO 矩阵信号索引）：GPIO34=CS0、35=MOSI(FSPID)、
//      36=SCLK(FSPICLK)、37=MISO(FSPIQ) —— TRM **p.493 Table 6.12-1** ＋ **p.486–487**（这些信号
//      "Direct via IO MUX = yes"）。
//   3. **传输**：把字节装进 `SPI_W0..W15` → `SPI_MS_DATA_BITLEN` → `SPI_USER` → 复位三个 AFIFO →
//      `SPI_UPDATE` 并轮询自清 → 置 `SPI_CMD.USR`（bit24）并轮询自清（TRM p.1153–1163）；
//      全双工再把 W 里的 MISO 字节拆回 `inout` 缓冲。
//   4. UART：`console.write` 字符串 + **运行期 u8 数组**（这里元素是 `state.rx[i]`，常量下标）。
//
// **假设与未验证 ✗**：① 假设二级引导已把 PLL/APB 配到 80 MHz（本后端不配时钟树；80 MHz 是
// `SPI_CLOCK` 分频公式的分子，见 TRM p.533 Table 7.2-4 与 p.1165 的 `MST_CLK_SEL=1`）；
// ② 本机没有 S3 板、也没接从机 ⇒ 一次都没在真板上跑过；③ CS 用复位值（setup/hold 未按从机调）、
// 只用 CS0；④ 8 线 flash/PSRAM 模组上 GPIO34..37 被占用（Datasheet **p.26 §2.3.5** 的 P3），
// 那种模组要用另一组 FSPI 脚（GPIO10..14 的 F4）或走 GPIO 矩阵。
//
// 接从机时：把 CS/SCLK/MOSI/MISO 接到 GPIO34/36/35/37（注意 34=CS0、35=MOSI、36=SCLK、37=MISO），
// 从机若用 3 线/半双工，就把下面 `transfer` 换成 `write`。
import "espressif/esp32s3" as chip

// SCLK = GPIO36（IO_MUX Function2 = FSPICLK，TRM p.493）。
periph spi: Spi.Master(mode = 0, hz = 1_000_000) on chip.gpio36

// TX = GPIO43（IO_MUX Function 0 = U0TXD，TRM p.494）。
periph console: Uart(baud = 115_200) on chip.u0txd

state S = {
  // 收 3 字节（初值 0；`state` 的定长 u8[N] 数组在后端里按字节存 SRAM）
  rx: u8[3] = 0
}

fn main() {
  console.write("SPI-ID:")
  // ① 半双工写一个命令字节（0x9F = 常见的读 JEDEC ID 命令；具体从机命令按器件手册换）。
  spi.write([0x9Fu8])
  // ② 全双工收 3 字节：发送 3 个 0（MOSI 上的值从机通常忽略），同时把 MISO 写回 `state.rx`。
  spi.transfer([0u8, 0u8, 0u8], state.rx)
  // ③ 把收到的 3 个原始字节 + CRLF 打到 UART0（元素是运行期 u8 表达式）。
  console.write([
    state.rx[0],
    state.rx[1],
    state.rx[2],
    0x0Du8,
    0x0Au8,
  ])
}
```


## stall-watchdog

stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。
跑法： zl build --run --ticks 2000 examples/stall-watchdog/main.zy


源码：`examples/stall-watchdog/main.zl`


```zl
// stall 监视：状态字段 900ms 不变就触发（看门狗式语义）。
// 跑法： zl build --run --ticks 2000 examples/stall-watchdog/main.zy
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state Watch = {
  beat: u8 = 0
  resets: u16 = 0
}

every 400ms {
  if state.beat < 3 { state.beat = state.beat +% 1 }
}

on stall(state.beat, 900ms) {
  state.resets = state.resets +% 1
  led.set(true)
}
```


## street-light

路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。
跑法： zl build --run examples/street-light/main.zy


源码：`examples/street-light/main.zl`


```zl
// 路灯（文档里的示例，P1c 子集）：联合 + match + 周期任务 + PWM。
// 跑法： zl build --run examples/street-light/main.zy
import "zhul/bluepill" as board

type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  bright: u8 = 0
} invariant phase != Green or lux >= 30

pub const THRESHOLD: u16 = 30

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1

// 暗 → 红，微亮 → 黄，够亮 → 绿
fn decide(lux: u16) -> Phase {
  if lux < 10 { Red } else {
    if lux < THRESHOLD { Yellow } else { Green }
  }
}

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  state.bright = if state.phase == Green { 100 } else { 0 }
  led.set(state.phase == Green)
  lamp.set(state.bright)
}
```


## swd-master-gd32vf103

GD32VF103CBT6 **纯 ZL 的 bit-bang SWD 主机**（`docs/23 §7.2` 的示例）。

它要证明的是「**语言层自己能把 SWD 的位时序打出来**」——不依赖 probe-rs / ST-Link /
任何外部调试器。这就是 `docs/23` D3（自研 SWD 调试器）的 M1：M1 的判据是
**读到 DPIDR**（`0x2BA0_xxxx` 这类值的低位 `dpversion=1`、中间有 Arm 的 DESIGNER 号）。

── 接线（真机延后，见 docs/23 §7.5）────────────────────────────────────────
GD32VF103 PA0（SWCLK）→ 目标 SWCLK
GD32VF103 PA1（SWDIO）→ 目标 SWDIO
共地；**SWDIO 必须外接上拉**（4.7k~10k 到 3.3V）—— 本程序把 PA1 配成**开漏**
（`Gpio.OpenDrain`）：写 1 = **释放**总线，靠外部上拉成高；写 0 = 拉低。
推挽不行：主机输出高、目标同时拉低就是**抢线**（对灌电流），不是"时序差一点"。

── 位时序（ADIv5 / IHI0031，与 `crates/zl-swd` 的 `read_dpidr` **逐拍同构**）───────
line reset：SWDIO 释线，打 **56 个** SWCLK（要求 ≥50）→
8 bit 请求 `0xA5`（读 DP 的 DPIDR @0x0，LSB first）→
**1 拍 turnaround**（释线，把总线交给目标）→
读 3 bit ACK（LSB first；`001` = OK / `010` = WAIT / `100` = FAULT）→
再 **1 拍 turnaround** → 读 32 bit 数据 + 1 bit 偶校验 → 串口打印。

**不冒充**：本示例只做「读 DPIDR」（D3-M1 的判据），没有 JTAG→SWD 切换序列
（`0xE79E`，只在"目标还停在 JTAG 状态"时需要；与 `zl-swd` 的 `read_dpidr` 一致），
也没有 AP 访问 / halt / 断点。那些是 M2..M5。

**未验证**：真机（板子在公司 ✗）。离线侧的对拍在
`crates/zl/tests/swd_master_gd32vf103.rs`：把本文件的**生成 C 在宿主上真跑**
（假 GPIO 记录每一次 SWCLK/SWDIO，假目标回 ACK+DPIDR），再与 `zl-swd` 的
`read_dpidr`（用同一套 `SwdPins` 原语）**逐拍比对**。


源码：`examples/swd-master-gd32vf103/main.zl`


```zl
// GD32VF103CBT6 **纯 ZL 的 bit-bang SWD 主机**（`docs/23 §7.2` 的示例）。
//
// 它要证明的是「**语言层自己能把 SWD 的位时序打出来**」——不依赖 probe-rs / ST-Link /
// 任何外部调试器。这就是 `docs/23` D3（自研 SWD 调试器）的 M1：M1 的判据是
// **读到 DPIDR**（`0x2BA0_xxxx` 这类值的低位 `dpversion=1`、中间有 Arm 的 DESIGNER 号）。
//
// ── 接线（真机延后，见 docs/23 §7.5）────────────────────────────────────────
//   GD32VF103 PA0（SWCLK）→ 目标 SWCLK
//   GD32VF103 PA1（SWDIO）→ 目标 SWDIO
//   共地；**SWDIO 必须外接上拉**（4.7k~10k 到 3.3V）—— 本程序把 PA1 配成**开漏**
//   （`Gpio.OpenDrain`）：写 1 = **释放**总线，靠外部上拉成高；写 0 = 拉低。
//   推挽不行：主机输出高、目标同时拉低就是**抢线**（对灌电流），不是"时序差一点"。
//
// ── 位时序（ADIv5 / IHI0031，与 `crates/zl-swd` 的 `read_dpidr` **逐拍同构**）───────
//   line reset：SWDIO 释线，打 **56 个** SWCLK（要求 ≥50）→
//   8 bit 请求 `0xA5`（读 DP 的 DPIDR @0x0，LSB first）→
//   **1 拍 turnaround**（释线，把总线交给目标）→
//   读 3 bit ACK（LSB first；`001` = OK / `010` = WAIT / `100` = FAULT）→
//   再 **1 拍 turnaround** → 读 32 bit 数据 + 1 bit 偶校验 → 串口打印。
//
// **不冒充**：本示例只做「读 DPIDR」（D3-M1 的判据），没有 JTAG→SWD 切换序列
// （`0xE79E`，只在"目标还停在 JTAG 状态"时需要；与 `zl-swd` 的 `read_dpidr` 一致），
// 也没有 AP 访问 / halt / 断点。那些是 M2..M5。
//
// **未验证**：真机（板子在公司 ✗）。离线侧的对拍在
// `crates/zl/tests/swd_master_gd32vf103.rs`：把本文件的**生成 C 在宿主上真跑**
// （假 GPIO 记录每一次 SWCLK/SWDIO，假目标回 ACK+DPIDR），再与 `zl-swd` 的
// `read_dpidr`（用同一套 `SwdPins` 原语）**逐拍比对**。
import "gigadevice/gd32vf103cbt6_core" as board
import "gigadevice/gd32vf103cbt6" as chip

// SWCLK：推挽输出（只要打边沿）。
periph sclk: Gpio.Output on chip.pa0
// SWDIO：**开漏**（双向线）。写 1 = 释线，写 0 = 拉低；读用 `is_high()`（读 ISTAT）。
periph sdi: Gpio.OpenDrain on chip.pa1
// 结果从 USART0_TX（PA9）出来：115200 8N1。
periph console: Uart(baud = 115_200) on chip.pa9

// ── ADIv5 的常量（原文见 `crates/zl-swd/src/lib.rs` 模块头与 SOURCE 引用）──────
// 读 DP 的 DPIDR（地址 0x0）：`Start=1 | APnDP=0 | RnW=1 | A[2]=0 | A[3]=0 |
// parity(覆盖前 4 位) = 1 | Stop=0 | Park=1` ⇒ LSB first = **0xA5**。
// 这一条与 `zl_swd::read_dp(0x0)` 的输出逐位一致（有测试对拍）。
const REQ_READ_DPIDR: u8 = 0xA5
// line reset 要求**连续 ≥50 个** SWCLK 且 SWDIO 为高（ADIv5 §5.4.2）；取 56 留余量
// （与 `zl_swd::line_reset()` 同一个数）。
const LINE_RESET_CLOCKS: u32 = 56
// ACK = `001`（LSB first 读进来是 3 bit）⇒ 数值 1。
const ACK_OK: u32 = 1u32

// ── 位时序原语（**与 `zl-swd` 的 `SwdPins` 四个动作一一对应**）──────────────────
// 半个 SWCLK 的忙等：1 µs ⇒ SWCLK ≈ 500 kHz。ADIv5 只要求"不要超过目标能接受的上限"，
// 偏慢是安全方向（`docs/23 §7.1` 的精度注记）。**纯忙等**，不用 `every`/调度器。
fn delay_half_clock() {
  busy_wait_us(1u32)
}

// SWCLK 电平（每个半周期各写一次）。
fn swclk(level: bool) {
  sclk.set(level)
}

// SWDIO = 释放（开漏写 1，靠外部上拉成高）。对应 `SwdPins::swdio_in()`。
fn swdio_release() {
  sdi.set(true)
}

// SWDIO = 驱动。`true` ⇒ 释放（高，开漏不能主动拉高）；`false` ⇒ 拉低。
// 对应 `SwdPins::swdio_out()`（那份实现里 `true` 也是"驱动高"，这里用释线等价代替，
// 因为开漏的电气语义就是"低 or 高阻+上拉"）。
fn swdio_out(level: bool) {
  sdi.set(level)
}

// 主机 → 目标的一位：先摆 SWDIO，再打一个完整时钟（上升沿目标采样）。
fn write_bit(bit: bool) {
  swdio_out(bit)
  delay_half_clock()
  swclk(true)
  delay_half_clock()
  swclk(false)
}

// 目标 → 主机的一位：上升沿后采样（`is_high()` 读的是**线上电平** ISTAT）。
// **调用前**由调用方 `swdio_release()` 一次（与 `zl-swd` 的 `shift_in` 同结构）。
fn read_bit() -> bool {
  delay_half_clock()
  swclk(true)
  delay_half_clock()
  let v: bool = sdi.is_high()
  swclk(false)
  v
}

// line reset：SWDIO 释线，连续 56 个时钟。
fn line_reset() {
  swdio_release()
  let i: u32 = 0
  while i < LINE_RESET_CLOCKS {
    delay_half_clock()
    swclk(true)
    delay_half_clock()
    swclk(false)
    i = i + 1u32
  }
}

// 8 bit 请求（LSB first）。
fn shift_out_byte(b: u8) {
  let i: u32 = 0
  while i < 8u32 {
    let bit: bool = (((b as u32) >> i) and 1u32) != 0u32
    write_bit(bit)
    i = i + 1u32
  }
}

// 一拍 turnaround：主机释线并空一个完整时钟，把总线交给目标（ADIv5 §5.4.5）。
fn turnaround() {
  swdio_release()
  delay_half_clock()
  swclk(true)
  delay_half_clock()
  swclk(false)
}

// 读 3 bit ACK（LSB first）。
fn read_ack() -> u32 {
  swdio_release()
  let a: u32 = 0
  let i: u32 = 0
  while i < 3u32 {
    if read_bit() {
      a = a or (1u32 << i)
    }
    i = i + 1u32
  }
  a
}

// 读 32 bit 数据（LSB first）。
fn read_word32() -> u32 {
  swdio_release()
  let v: u32 = 0
  let i: u32 = 0
  while i < 32u32 {
    if read_bit() {
      v = v or (1u32 << i)
    }
    i = i + 1u32
  }
  v
}

// 读 1 bit（奇偶校验；本示例只打印，不据此拒收 —— 校验策略留给 M2）。
fn read_parity_bit() -> bool {
  swdio_release()
  read_bit()
}

// ── 结果打印（`Uart.write` 只收 `str`/`u8[]`，所以十六进制要自己拆位）──────
fn write_hex_nibble(n: u32) {
  if n < 10u32 {
    console.write([(0x30u32 + n) as u8])
  } else {
    console.write([(0x41u32 + n - 10u32) as u8])
  }
}

fn write_hex32(v: u32) {
  let i: u32 = 8u32
  while i > 0u32 {
    i = i - 1u32
    write_hex_nibble((v >> (i * 4u32)) and 0xFu32)
  }
}

fn main() {
  console.write("SWD-MASTER\r\n")
  // ① line reset ② 8 bit 请求 ③ turnaround ④ ACK
  line_reset()
  shift_out_byte(REQ_READ_DPIDR)
  turnaround()
  let ack: u32 = read_ack()
  if ack == ACK_OK {
    // ⑤ 再一个 turnaround ⑥ 32 bit + 1 bit 校验
    turnaround()
    let dpidr: u32 = read_word32()
    let par: bool = read_parity_bit()
    console.write("DPIDR=0x")
    write_hex32(dpidr)
    if par {
      console.write(" P=1\r\n")
    } else {
      console.write(" P=0\r\n")
    }
  } else {
    console.write("ACK-ERR\r\n")
  }
}
```


## uart-echo

Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。

这不是"点灯"示例，而是 `tools/uart-selftest.py` 的**对端**：
· `--echo`   ：宿主发 N 轮（序列号 + CRC16）⇒ 本固件逐字节原样回显；
· `--stream` ：宿主只听 ⇒ 本固件每秒一行 `TICK:<n>,V:<n%100>`；
· PING       ：收到 `PING` 回 `PONG`（人肉/脚本的健康检查）。

三条硬约束（与 examples/blink-uno 的"最小"不同，这里是要**扛住**连续字节）：
1. **收发都非阻塞**：接收走 `USART_RX` 中断 + 128 B 环；发送走 `USART_UDRE`
中断 + 128 B 环。`every` 任务里没有任何"等 UDRE0"的自旋。
2. **不丢字节**：RX 环 128 B = 115200 下 11 ms 的流量；`every 1ms` 每拍最多
取 16 字节（16 kB/s > 11.52 kB/s 线速）。环满时后端计数（`rx_drop`/`tx_drop`，
饱和到 255），**不静默**。
3. **不靠人眼看**：TICK 行的 n 严格 +1、V = n%100，宿主可以判"节拍是不是稳"。

为什么不用 `u16`/`u32` 计数器 + `% 100`：AVR 自研后端没有除法/取余（也不做软件除法
运行时）。这里用 5 个十进制数字位 `t4..t0` 自增进位，`V` 直接就是 `t1 t0` 两位 ——
既不取余，也不做十进制转字符串的除法。

为什么每拍调 16 次 `pump()`：后端没有 `while`/数组，一次 `read()` 只取 1 字节。
16 次调用覆盖 16 kB/s（115200 8N1 的线速是 11520 B/s），留了 39% 余量；函数体只
生成一份（`CALL fn_pump`），不会把 flash 撑大。

跑法（仓库根）：
target/debug/zl build --target zhul/avr examples/uart-echo/main.zl
cd examples/uart-echo
../target/debug/zl probe flash ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
../target/debug/zl probe verify ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
--probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream

串口：PD1 = TXD、PD0 = RXD（ATmega328P 数据手册 p.3 引脚表；板载 ATmega16U2
转 USB，所以一根 USB 线就够）。115200 8N1。


源码：`examples/uart-echo/main.zl`


```zl
// Arduino UNO（ATmega328P）**串口自检固件**：逐字节回显 + 1 s 节拍 + PING/PONG。
//
// 这不是"点灯"示例，而是 `tools/uart-selftest.py` 的**对端**：
//   · `--echo`   ：宿主发 N 轮（序列号 + CRC16）⇒ 本固件逐字节原样回显；
//   · `--stream` ：宿主只听 ⇒ 本固件每秒一行 `TICK:<n>,V:<n%100>`；
//   · PING       ：收到 `PING` 回 `PONG`（人肉/脚本的健康检查）。
//
// 三条硬约束（与 examples/blink-uno 的"最小"不同，这里是要**扛住**连续字节）：
//   1. **收发都非阻塞**：接收走 `USART_RX` 中断 + 128 B 环；发送走 `USART_UDRE`
//      中断 + 128 B 环。`every` 任务里没有任何"等 UDRE0"的自旋。
//   2. **不丢字节**：RX 环 128 B = 115200 下 11 ms 的流量；`every 1ms` 每拍最多
//      取 16 字节（16 kB/s > 11.52 kB/s 线速）。环满时后端计数（`rx_drop`/`tx_drop`，
//      饱和到 255），**不静默**。
//   3. **不靠人眼看**：TICK 行的 n 严格 +1、V = n%100，宿主可以判"节拍是不是稳"。
//
// 为什么不用 `u16`/`u32` 计数器 + `% 100`：AVR 自研后端没有除法/取余（也不做软件除法
// 运行时）。这里用 5 个十进制数字位 `t4..t0` 自增进位，`V` 直接就是 `t1 t0` 两位 ——
// 既不取余，也不做十进制转字符串的除法。
//
// 为什么每拍调 16 次 `pump()`：后端没有 `while`/数组，一次 `read()` 只取 1 字节。
// 16 次调用覆盖 16 kB/s（115200 8N1 的线速是 11520 B/s），留了 39% 余量；函数体只
// 生成一份（`CALL fn_pump`），不会把 flash 撑大。
//
// 跑法（仓库根）：
//   target/debug/zl build --target zhul/avr examples/uart-echo/main.zl
//   cd examples/uart-echo
//   ../target/debug/zl probe flash ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   ../target/debug/zl probe verify ../../target/zl-build/avr-debug-uart-echo-main/app.hex \
//     --probe zhul/avr-stk500 --port /dev/cu.usbserial-1110
//   python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
//   python3 ../../tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream
//
// 串口：PD1 = TXD、PD0 = RXD（ATmega328P 数据手册 p.3 引脚表；板载 ATmega16U2
// 转 USB，所以一根 USB 线就够）。115200 8N1。
import "arduino/uno" as board
import "microchip/atmega328p" as chip

// USART0 的 TX（PD1）；RX（PD0）由同一个 USART0 一起配，后端在 `read()` 出现时
// 打开 RXCIE0。
periph console: Uart(baud = 115_200) on chip.pd1

state UartEcho = {
  // `TICK:<n>` 的十进制数字（t4 是万位，t0 是个位）；`V` = t1 t0 = n % 100。
  t0: u8 = 0
  t1: u8 = 0
  t2: u8 = 0
  t3: u8 = 0
  t4: u8 = 0
  // "距离上次收到字节过了多少 ms"（饱和到 200）：有回显流量时**暂停 TICK**，
  // 否则 `TICK:` 行会插进回显字节流里，宿主的逐字节比对就没法做了。
  quiet: u8 = 200
  // `PING` 的状态机（0 = 空闲，1 = 收到 P，2 = PI，3 = PIN）。
  pm: u8 = 0
}

// 取一个字节（如果有）⇒ 原样回显 ⇒ 喂 PING 状态机。**不阻塞**：RX 环空就立刻返回。
fn pump() {
  match console.read() {
    byte => {
      // 回显：`[byte]` 是运行期 u8 数组字面量（后端把它压进 TX 环，非阻塞）。
      console.write([byte])
      // 有流量 ⇒ 重置静默计数（TICK 暂停）。
      state.quiet = 0
      if state.pm == 0 {
        if byte == 80 {
          // 'P'
          state.pm = 1
        }
      } else {
        if state.pm == 1 {
          if byte == 73 {
            // 'I'
            state.pm = 2
          } else {
            state.pm = 0
          }
        } else {
          if state.pm == 2 {
            if byte == 78 {
              // 'N'
              state.pm = 3
            } else {
              state.pm = 0
            }
          } else {
            if byte == 71 {
              // 'G' ⇒ PING 完整
              console.write("PONG\r\n")
              state.pm = 0
            } else {
              state.pm = 0
            }
          }
        }
      }
    }
    Empty => {}
  }
}

// 每 1 ms：排空 RX 环（16 次 × 1 字节）＋ 推进静默计数。
every 1ms {
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  pump()
  if state.quiet == 200 {
  } else {
    state.quiet = state.quiet +% 1
  }
}

// 每 1 s：静默满 200 ms 才发一行 `TICK:<n>,V:<n%100>`。
// n 只在**真的发出去**时 +1 ⇒ 宿主看到的相邻两行一定差 1（不会因为暂停而跳号）。
every 1s {
  if state.quiet == 200 {
    state.t0 = state.t0 +% 1
    if state.t0 == 10 {
      state.t0 = 0
      state.t1 = state.t1 +% 1
      if state.t1 == 10 {
        state.t1 = 0
        state.t2 = state.t2 +% 1
        if state.t2 == 10 {
          state.t2 = 0
          state.t3 = state.t3 +% 1
          if state.t3 == 10 {
            state.t3 = 0
            state.t4 = state.t4 +% 1
            if state.t4 == 10 {
              state.t4 = 0
            }
          }
        }
      }
    }
    console.write("TICK:")
    console.write([0x30 + state.t4])
    console.write([0x30 + state.t3])
    console.write([0x30 + state.t2])
    console.write([0x30 + state.t1])
    console.write([0x30 + state.t0])
    console.write(",V:")
    console.write([0x30 + state.t1])
    console.write([0x30 + state.t0])
    console.write("\r\n")
  }
}
```


## uart-event

事件处理器：UART 收到一整行时触发（main 上下文轮询，docs/04 §8）。
跑法： zl build --run examples/uart-event/main.zy


源码：`examples/uart-event/main.zl`


```zl
// 事件处理器：UART 收到一整行时触发（main 上下文轮询，docs/04 §8）。
// 跑法： zl build --run examples/uart-event/main.zy
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Ev = {
  lines: u16 = 0
  toggles: u8 = 0
}

on console.rx_line(max = 80) {
  state.lines = state.lines +% 1
  state.toggles = state.toggles +% 1
  led.toggle()
}

every 500ms {
  led.set(false)
}
```


## uart-line

UART 行缓冲：把一整行取进定长缓冲，再整段发回。
演示：定长数组、in/inout 切片、内建联合返回类型（`u16 | Empty`）与文档的裸绑定写法。
跑法： zl build --run examples/uart-line/main.zy


源码：`examples/uart-line/main.zl`


```zl
// UART 行缓冲：把一整行取进定长缓冲，再整段发回。
// 演示：定长数组、in/inout 切片、内建联合返回类型（`u16 | Empty`）与文档的裸绑定写法。
// 跑法： zl build --run examples/uart-line/main.zy
import "zhul/bluepill" as board

periph console: Uart(baud = 115_200) on board.usart1
periph led: Gpio.Output on board.led1

state Line = {
  buf: u8[16] = 0
  lines: u16 = 0
  got: u16 = 0
  len: u16 = 0
  flushes: u16 = 0
}

every 100ms {
  // 文档写法：裸绑定匹配成功情形，`Empty` 匹配无数据
  let n: u16 = match console.take_line(inout state.buf) {
    got => got
    Empty => 0
  }
  state.lines = state.lines +% 1
  state.got = state.got +% 1
  state.len = state.len +% n
  match console.flush(10ms) {
    Ok => state.flushes = state.flushes +% 1
    Timeout => state.flushes = state.flushes
  }
  console.write(state.buf)
  led.set(n > 0)
}
```


## wokwi-bluepill

Wokwi（STM32F103C8 / Blue Pill）冒烟示例 —— 本仓库第一份**给真芯片行为**用的固件。

它专门用来喂 Wokwi 的仿真器（在线 wokwi.com 或 Wokwi for VS Code / wokwi-cli）：
* 板载 LED（PC13，低电平点亮）**跟着按键**：按住常亮、松开灭；
* 外接 LED（PB12，高电平点亮）每 250ms 翻转 → 2Hz，用来证"第二根引脚 + 接线"也对；
* USART1（PA9=TX）每 1000ms 打印一行 `t=<毫秒> p=<行号> b=<按键>`，`t` 直接来自
运行时节拍 `now()`：**节拍真的在推进** 只能由这一跑证明（宿主档不算）。

真机档产出（`wokwi/stm32f103c8-bluepill/wokwi.toml` 指向它们）：
./target/debug/zl build --release --target thumbv7m-none-eabi examples/wokwi-bluepill/main.zl
→ target/zl-build/thumbv7m-release-wokwi-bluepill-main/app.{elf,bin,hex,sym,map}

按键（`diagram.json` 里 PA0 → 按键 → GND，按下把引脚拉到低）：
这是 docs/15 S28 修好的那条路径 —— `is_low()` 读的是 **IDR**（输入数据寄存器），
启动时也真的把 PA0 配成了**上拉输入**。修之前它读"最近一次写入值"、引脚还被配成
推挽输出（芯片自己在驱动它），于是 `is_low()` 恒为真、按键永远"被按着"。
现在：**按住按键 → 板载 LED 常亮**（松手灭），串口那行里 `b=` 也跟着变。


源码：`examples/wokwi-bluepill/main.zl`


```zl
// Wokwi（STM32F103C8 / Blue Pill）冒烟示例 —— 本仓库第一份**给真芯片行为**用的固件。
//
// 它专门用来喂 Wokwi 的仿真器（在线 wokwi.com 或 Wokwi for VS Code / wokwi-cli）：
//   * 板载 LED（PC13，低电平点亮）**跟着按键**：按住常亮、松开灭；
//   * 外接 LED（PB12，高电平点亮）每 250ms 翻转 → 2Hz，用来证"第二根引脚 + 接线"也对；
//   * USART1（PA9=TX）每 1000ms 打印一行 `t=<毫秒> p=<行号> b=<按键>`，`t` 直接来自
//     运行时节拍 `now()`：**节拍真的在推进** 只能由这一跑证明（宿主档不算）。
//
// 真机档产出（`wokwi/stm32f103c8-bluepill/wokwi.toml` 指向它们）：
//   ./target/debug/zl build --release --target thumbv7m-none-eabi examples/wokwi-bluepill/main.zl
//   → target/zl-build/thumbv7m-release-wokwi-bluepill-main/app.{elf,bin,hex,sym,map}
//
// 按键（`diagram.json` 里 PA0 → 按键 → GND，按下把引脚拉到低）：
// 这是 docs/15 S28 修好的那条路径 —— `is_low()` 读的是 **IDR**（输入数据寄存器），
// 启动时也真的把 PA0 配成了**上拉输入**。修之前它读"最近一次写入值"、引脚还被配成
// 推挽输出（芯片自己在驱动它），于是 `is_low()` 恒为真、按键永远"被按着"。
// 现在：**按住按键 → 板载 LED 常亮**（松手灭），串口那行里 `b=` 也跟着变。
import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1 // 板载 LED：PC13，低电平点亮（极性在板级包）
periph led2: Gpio.Output on board.led2 // 外接 LED：PB12，高电平点亮
periph console: Uart(baud = 115_200) on board.usart1 // PA9=TX / PA10=RX
periph btn: Gpio.InputPullUp on board.btn1 // PA0：板上按键 → GND，按下为低（板级包已声明上拉）

state S = {
  btn: u32 = 0 // 按键状态（1 = 按下）：真机档从 IDR 读出来的那一位
  lit2: bool = false
  lines: u32 = 0
  flushes: u32 = 0
  ch: u8[1] = 0 // `write` 的形参是定长数组：单字节发送缓冲
}

// 一个字节一个字节地发（缓冲只有 1 字节，不占内存也没什么可丢的）
fn putc(c: u8) {
  state.ch[0] = c
  console.write(state.ch)
}

// 十进制打印（不依赖任何库、不依赖堆）。
// 循环必须**静态有界**（周期任务路径上不许出现无界 `while`，报 E9207）：
// 这里固定 10 位（u32 最多 10 位十进制），`div` 每轮除以 10。
fn put_dec(n: u32) {
  let started: bool = false
  let div: u32 = 1_000_000_000u32
  for i in 0u32..10u32 {
    let d: u8 = ((n / div) % 10u32) as u8
    if started or d != 0u8 or i == 9u32 {
      started = true
      putc(48u8 + d)
    }
    div = div / 10u32
  }
}

fn report() {
  putc(116u8) // 't'
  putc(61u8) // '='
  put_dec(now()) // 运行时节拍（毫秒）
  putc(32u8) // ' '
  putc(112u8) // 'p'
  putc(61u8) // '='
  put_dec(state.lines) // 已打印行数
  putc(32u8) // ' '
  putc(98u8) // 'b'
  putc(61u8) // '='
  put_dec(state.btn) // 按键：1 = 正被按住（读的是 PA0 的 IDR）
  putc(13u8)
  putc(10u8)
  match console.flush(10ms) {
    Ok => state.flushes = state.flushes +% 1
    Timeout => state.flushes = state.flushes
  }
}

// 板载 LED：**跟着按键走** —— 按住常亮、松开灭。
// 这条只在真机上才有意义：它同时验证"输入脚被配成上拉输入"与"读的是 IDR"。
// 50ms 轮询够快，人手按一下就能看出常亮。
//
// 注意：这里**必须**真的调 `btn.is_low()`（读 IDR 的那条路径）——
// `crates/zl/tests/wokwi_handoff.rs` 的 `wokwi_example_reads_the_button_it_wires_up`
// 就钉这一条：示例把按键声明成上拉输入、并且真的去读它（`b=` 那行的值也来自这里）。
// （2026-10-16：这半段曾被一次合并弄丢，只剩注释与 `every 500ms` 闪灯 —— 已按文件
//   自己的说明恢复；`wokwi/stm32f103c8-bluepill/build.sh` 重跑了固件。）
every 50ms {
  if btn.is_low() {
    state.btn = 1u32
    led.high()
  } else {
    state.btn = 0u32
    led.low()
  }
}

// 外接 LED：每 250ms 翻转
every 250ms {
  state.lit2 = not state.lit2
  led2.set(state.lit2)
}

// 串口心跳：每 1000ms 一行
every 1000ms {
  state.lines = state.lines +% 1
  report()
}
```


## ws2812-rgb

zhul/ws2812 的最小示例（**真机档**）：
zl build --target thumbv7m-none-eabi examples/ws2812-rgb/main.zl

接线：WS2812B 的 DIN → BluePill 的 **PA7（SPI1_MOSI）**；SCK（PA5）**不用接**。
LED 用独立 5V 电源，地与 BluePill 共地。
⚠️ F103 输出 3.3V，而 WS2812B（5V 供电）的 VIH = 3.5V —— 可能不够，
要可靠需电平转换（未验证，见包 README）。

**真板未验证**：本机没有 WS2812B 灯珠，也没有逻辑分析仪 —— 这里只证明
"SPI 帧编码 / 临界区 / 复位等待"在生成物与宿主档都对，不证明灯真的亮。


源码：`examples/ws2812-rgb/main.zl`


```zl
// zhul/ws2812 的最小示例（**真机档**）：
//   zl build --target thumbv7m-none-eabi examples/ws2812-rgb/main.zl
//
// 接线：WS2812B 的 DIN → BluePill 的 **PA7（SPI1_MOSI）**；SCK（PA5）**不用接**。
//       LED 用独立 5V 电源，地与 BluePill 共地。
//       ⚠️ F103 输出 3.3V，而 WS2812B（5V 供电）的 VIH = 3.5V —— 可能不够，
//          要可靠需电平转换（未验证，见包 README）。
//
// **真板未验证**：本机没有 WS2812B 灯珠，也没有逻辑分析仪 —— 这里只证明
// "SPI 帧编码 / 临界区 / 复位等待"在生成物与宿主档都对，不证明灯真的亮。

import "st/stm32f103c8t6" as chip
import "zhul/ws2812" as ws

// **必须 2.25 MHz、mode 0**：hz 只是请求值，F103 的 BR 分频实际给 2.25 MHz
// （`zl_f1_spi_br` 取不超过请求值的最小分频）。SCK 无用途，数据在 MOSI。
periph bus: Spi.Master(hz = 2_250_000, mode = 0) on chip.pa7

state Blink = {
  r: u8 = 0x20u8
  g: u8 = 0x00u8
  b: u8 = 0x00u8
}

every 1s {
  let rgb: u8[24] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
    0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
  rgb[0] = state.r
  rgb[1] = state.g
  rgb[2] = state.b
  let rc: u8 = ws.send_pixels(bus, 1u8, rgb)
  if rc != ws.OK {
    // 参数/灯珠数错误是**具名错误码**；示例选择点名停机，绝不静默
    panic "WS2812 发帧失败：参数越界或灯珠数超限（见 zhul/ws2812 的 OK/ERR_*）"
  } else { }
  // 颜色缓慢变化：R→G→B→R（每次只加一档，避免溢出用 +%）
  if state.r > 0u8 {
    state.r = state.r -% 1u8
  } else if state.g < 0x20u8 {
    state.g = state.g +% 1u8
  } else if state.b < 0x20u8 {
    state.b = state.b +% 1u8
  } else {
    state.r = 0x20u8
    state.g = 0u8
    state.b = 0u8
  }
}
```


## ble-advertise-c6

ESP32-C6 真机：**BLE 广播** —— 手机蓝牙列表里出现 `ZL-C6-BLE`。

这条示例要证明的是一条**能看见结果**的链：
① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把同一 commit 的三份 BT 归档
（`libbt.a` = Bluedroid、`libble_app.a` = C6 的 BLE 控制器、`libbtbb.a` = BT 基带）
链进固件（出处 / commit / 每份 SHA-256 见该包 `vendor/idf/SOURCE.md`）；
② 语言层的 `Bluetooth.ble_advertise` 真的发出来（`spec/stdlib.json` 的模板 →
芯片包 `bt.c` 的 `zl_bt_ble_advertise`）；
③ **手机打开蓝牙能扫到 `ZL-C6-BLE`** —— 这是"真的在发射"的唯一证据；
串口那行 `BLE advertising as ZL-C6-BLE` 只证明 start_advertising 被接受。

## 为什么只做广播、不做 GATT

广播已经足够回答"蓝牙能不能用"：手机列表里出现名字 = 射频在发、广播包格式对、
设备名被正确编进 Complete Local Name。GATT 服务/连接/配对是另一层（见
`examples/ble-advertise-c6/README.md` 的「没做什么」一节），本轮不做、也不宣称做了。

## 为什么用 `busy_wait_us` 而不是 `every`

与 `examples/wifi-ap-c6` 同一条理由：C6 的**裸机**档没有节拍源；IDF 档虽然有节拍了，
但这里根本不需要定时器 —— 广播是射频自己按 20..40 ms 的间隔重复发，主循环只要
偶尔查一下状态，少一个依赖少一处风险。


源码：`examples/ble-advertise-c6/src/main.zl`


```zl
// ESP32-C6 真机：**BLE 广播** —— 手机蓝牙列表里出现 `ZL-C6-BLE`。
//
// 这条示例要证明的是一条**能看见结果**的链：
//   ① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把同一 commit 的三份 BT 归档
//      （`libbt.a` = Bluedroid、`libble_app.a` = C6 的 BLE 控制器、`libbtbb.a` = BT 基带）
//      链进固件（出处 / commit / 每份 SHA-256 见该包 `vendor/idf/SOURCE.md`）；
//   ② 语言层的 `Bluetooth.ble_advertise` 真的发出来（`spec/stdlib.json` 的模板 →
//      芯片包 `bt.c` 的 `zl_bt_ble_advertise`）；
//   ③ **手机打开蓝牙能扫到 `ZL-C6-BLE`** —— 这是"真的在发射"的唯一证据；
//      串口那行 `BLE advertising as ZL-C6-BLE` 只证明 start_advertising 被接受。
//
// ## 为什么只做广播、不做 GATT
//
// 广播已经足够回答"蓝牙能不能用"：手机列表里出现名字 = 射频在发、广播包格式对、
// 设备名被正确编进 Complete Local Name。GATT 服务/连接/配对是另一层（见
// `examples/ble-advertise-c6/README.md` 的「没做什么」一节），本轮不做、也不宣称做了。
//
// ## 为什么用 `busy_wait_us` 而不是 `every`
//
// 与 `examples/wifi-ap-c6` 同一条理由：C6 的**裸机**档没有节拍源；IDF 档虽然有节拍了，
// 但这里根本不需要定时器 —— 广播是射频自己按 20..40 ms 的间隔重复发，主循环只要
// 偶尔查一下状态，少一个依赖少一处风险。
import "espressif/esp32c6" as chip

// 蓝牙单实例硬件（一颗芯片一个 BT 控制器）⇒ `periph` **不写 `on`**（不是一根脚）。
periph bt: Bluetooth

state S = {
  // `ble_advertise` 的具名状态码：0 = 已开始广播。release 档没有 dbg 输出，所以状态码
  // 进 state：失败时主循环停在原地（不重试成死循环刷日志、也不假装广播开了）。
  rc: u32 = 0,
  // `advertising()` 最近一次读到的状态：1 = 广播开着，0 = 没开。
  running: u32 = 0,
  // 主循环轮数（每 2 s +1）—— 串口上看到它就不再增长，说明程序卡住了。
  round: u32 = 0
}

fn main() {
  // ① 开广播。名字 = 手机列表里会看到的那一行（上限 26 字节，见芯片包 drivers.h 的
  //    `ZL_BT_NAME_MAX`；这里是 9 字节）。
  state.rc = bt.ble_advertise("ZL-C6-BLE")
  // 起不来就**停在原地**并把状态码留在 state：不重试成死循环、也不假装成功。
  if state.rc != 0u32 {
    loop {
      busy_wait_us(1_000_000u32)
    }
  }
  // ② 守着（广播由射频重复发，这里只是把状态更新一下，顺便证明主循环还活着）。
  loop {
    state.running = bt.advertising()
    state.round = state.round +% 1u32
    busy_wait_us(2_000_000u32)
  }
}
```


## bme280-rp

BME280（RP2040 / Pico 1）—— 每 2 秒读一次芯片 ID 与三路原始值，并打印。

构建（在**本目录**下跑；产物落在 `target/zl-build/…`）：
zl build --release --target zhul/cortex-m0plus src/main.zl
需要串口输出时把 `dbg` 那两行接上，并把 UART 的脚按板级包绑好（本包**没有** UART 驱动，
见 packages/chip/raspberrypi/rp2040/drivers.h 末尾的"未实现"一节）。

接线（**真板未验证**）：BME280 的 SCL→GPIO1、SDA→GPIO0、VCC→3V3、GND→GND；
I²C 需要 4.7kΩ 上拉（芯片内部上拉很弱，400kHz 下不可靠）。


源码：`examples/bme280-rp/src/main.zl`


```zl
// BME280（RP2040 / Pico 1）—— 每 2 秒读一次芯片 ID 与三路原始值，并打印。
//
// 构建（在**本目录**下跑；产物落在 `target/zl-build/…`）：
//   zl build --release --target zhul/cortex-m0plus src/main.zl
// 需要串口输出时把 `dbg` 那两行接上，并把 UART 的脚按板级包绑好（本包**没有** UART 驱动，
// 见 packages/chip/raspberrypi/rp2040/drivers.h 末尾的"未实现"一节）。
//
// 接线（**真板未验证**）：BME280 的 SCL→GPIO1、SDA→GPIO0、VCC→3V3、GND→GND；
// I²C 需要 4.7kΩ 上拉（芯片内部上拉很弱，400kHz 下不可靠）。
import "raspberrypi/rp2040" as chip
import "bosch/bme280" as bme

// 语言层只写一个脚：这一根是 **SCL**（SDA = 同一实例的 GPIO0，由芯片包按功能表推导）。
// 本示例**不**依赖板级包（这样也能在 RP2350 上换一行就编）：脚名直接用芯片包的 `chip.gpioN`。
periph bus: I2c.Master(speed = Fast) on chip.gpio1
periph led: Gpio.Output on chip.gpio25
// 顺手读一路 ADC（GPIO26 = AINSEL 0）：验证 `Adc` 与 I²C 在同一条总线工程里共存。
periph knob: Adc on chip.gpio26

state Bus = {
  reg: u8[1] = [bme.REG_ID]
  id: u8[1] = [0u8]
  data: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
  ok: bool = false
  code: u8 = 0
  knob: u32 = 0
}

every 2s {
  // 先确认"总线上有没有这个地址"（probe 的返回是 bool，不产生错误码）
  state.ok = bus.probe(bme.ADDR_GND)
  // 读 0xD0（ID 寄存器）：写 1 字节寄存器地址 → 重复起始 → 读 1 字节
  state.reg[0] = bme.REG_ID
  state.code = bme.verify_id(bus, bme.ADDR_GND, state.reg, state.id)
  // 读 0xF7..0xFE（press/ temp/ hum 的原始 8 字节）
  state.code = match bus.write_read(bme.ADDR_GND, state.reg, inout state.data) {
    Ok => 0u8
    Nack => 1u8
    Timeout => 2u8
    ArbitrationLost => 3u8
  }
  // ADC：单次转换、12 位原始码（**未校准**，换算成电压用 zl_rp_adc_mv 的口径）
  state.knob = knob.read()
  led.set(state.ok)
}
```


## bme280-v003

CH32V003（RISC-V / RV32EC）上的 **I²C + SPI 最小示例**（真机档）。

跑法：
zl build --release --target zhul/rv32ec \
--cc /opt/homebrew/opt/llvm/bin/clang examples/bme280-v003/src/main.zl

为什么叫 bme280-v003 却**不 import 驱动包**：这个示例要演示的是"一个脚 = 一条总线"的
最小事务 —— 直接对着外设句柄写字节（I²C 探测 + 读寄存器、SPI 读 JEDEC ID），不经驱动层。
（这里曾经写着"再 import 驱动包就超出容量门禁 E9120" —— 那句**已过期**：运行时静态缓冲
改成按芯片 RAM 与引脚数缩放、栈上界只算可达函数之后，带驱动包的同一个工程 `zl build`
直接通过，实测 `RAM 静态 1187 + 栈上界 202 = 1389/2048 B`，见 `crates/zl/tests/hal_ch32v003.rs`。）
**驱动包零改动 × 这颗芯片**的证据在 `crates/zl/tests/hal_ch32v003.rs`：`zl build`
先把所有编译单元编成目标文件，再用**同一个 rust-lld + 同一份 linker.ld** 手工链接，
断言 `llvm-nm -u` 空、12 个钩子在、没有 `__mulsi3`；真实占用见该测试打印的数字。

引脚（全部按芯片包的 **AFIO 重映射表**，来源 RM V1.6 §7.3.2.1 与厂商 Arduino 核心的
`PinMap_ADC`；板级包把它们绑成板级名字）：
· I²C1 默认档（`I2C1_RM=0, I2C1_RM1=0`）：SCL=PC2、SDA=PC1 —— 语言层只写 SCL，
SDA 由芯片包按表推导（三种档位之间没有 SCL±1 那种算术关系）。
· SPI1：SCK=PC5、MOSI=PC6、MISO=PC7（两档重映射只动 NSS，片选是普通 GPIO `cs1`=PC3）。
· 板载 LED = PD0（厂商 GPIO_Toggle 示例点的脚）。
· **不要用 PA1/PA2**：24MHz 晶振的 XI/XO（本包时钟树把 `PA12RM` 置 1）。


源码：`examples/bme280-v003/src/main.zl`


```zl
// CH32V003（RISC-V / RV32EC）上的 **I²C + SPI 最小示例**（真机档）。
//
// 跑法：
//   zl build --release --target zhul/rv32ec \
//     --cc /opt/homebrew/opt/llvm/bin/clang examples/bme280-v003/src/main.zl
//
// 为什么叫 bme280-v003 却**不 import 驱动包**：这个示例要演示的是"一个脚 = 一条总线"的
// 最小事务 —— 直接对着外设句柄写字节（I²C 探测 + 读寄存器、SPI 读 JEDEC ID），不经驱动层。
// （这里曾经写着"再 import 驱动包就超出容量门禁 E9120" —— 那句**已过期**：运行时静态缓冲
// 改成按芯片 RAM 与引脚数缩放、栈上界只算可达函数之后，带驱动包的同一个工程 `zl build`
// 直接通过，实测 `RAM 静态 1187 + 栈上界 202 = 1389/2048 B`，见 `crates/zl/tests/hal_ch32v003.rs`。）
// **驱动包零改动 × 这颗芯片**的证据在 `crates/zl/tests/hal_ch32v003.rs`：`zl build`
// 先把所有编译单元编成目标文件，再用**同一个 rust-lld + 同一份 linker.ld** 手工链接，
// 断言 `llvm-nm -u` 空、12 个钩子在、没有 `__mulsi3`；真实占用见该测试打印的数字。
//
// 引脚（全部按芯片包的 **AFIO 重映射表**，来源 RM V1.6 §7.3.2.1 与厂商 Arduino 核心的
// `PinMap_ADC`；板级包把它们绑成板级名字）：
//   · I²C1 默认档（`I2C1_RM=0, I2C1_RM1=0`）：SCL=PC2、SDA=PC1 —— 语言层只写 SCL，
//     SDA 由芯片包按表推导（三种档位之间没有 SCL±1 那种算术关系）。
//   · SPI1：SCK=PC5、MOSI=PC6、MISO=PC7（两档重映射只动 NSS，片选是普通 GPIO `cs1`=PC3）。
//   · 板载 LED = PD0（厂商 GPIO_Toggle 示例点的脚）。
//   · **不要用 PA1/PA2**：24MHz 晶振的 XI/XO（本包时钟树把 `PA12RM` 置 1）。
import "wch/ch32v003f4p6_evt" as board

periph bus: I2c.Master(speed = Standard) on board.i2c1
periph sflash: Spi.Master(mode = 0, hz = 1_000_000) on board.spi1
periph cs: Gpio.Output on board.cs1
periph led: Gpio.Output on board.led1

state S = {
  reg: u8[1] = [0xD0u8]           // BME280 的 ID 寄存器地址
  id: u8[1] = [0u8]               // 读回值（0x60 = BME280）
  jid: u8[3] = [0x9Fu8, 0u8, 0u8] // W25Q64：0x9F = 读 JEDEC ID
  present: bool = false
  t0: u32 = 0
  dt: u32 = 0
}

every 1s {
  // ① I²C：先探测地址（0x76 = SDO 接地的 BME280），再"写寄存器地址 → 重复起始 → 读 1 字节"
  state.present = bus.probe(0x76u8)
  state.reg[0] = 0xD0u8
  state.id[0] = 0u8
  bus.write_read(0x76u8, state.reg, inout state.id)

  // ② SPI：片选是普通 GPIO；0x9F 之后连发 3 字节时钟换回 JEDEC ID（W25Q64 = EF 40 17）
  state.jid[0] = 0x9Fu8
  state.jid[1] = 0u8
  state.jid[2] = 0u8
  cs.set(false)
  sflash.write(state.jid)
  cs.set(true)

  // ③ 微秒时基：STK 计数 + 1kHz 节拍（与 `busy_wait_us` 同一条时间轴）
  state.t0 = us_now()
  led.toggle()
  state.dt = us_since(state.t0)
}
```


## bme280-weather

bosch/bme280 的最小示例：认器件 → 读标定（26 + 7 字节）→ 每 1s 读 8 字节并补偿。


源码：`examples/bme280-weather/src/main.zl`


```zl
// bosch/bme280 的最小示例：认器件 → 读标定（26 + 7 字节）→ 每 1s 读 8 字节并补偿。
import "bosch/bme280" as bme
import "st/stm32f103c8t6" as chip

periph bus: I2c.Master(speed = Fast) on chip.pb10   // PB10 = I2C2 的 SCL

state S = {
  reg: u8[1] = [0xD0u8],
  id: u8[1] = [0u8],
  cal: u8[26] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  ch: u8[7] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  raw: u8[8] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  t_x100: i32 = 0,
  p_q24_8: u32 = 0,
  h_q22_10: u32 = 0,
  code: u8 = 0
}

fn bring_up() -> u8 {
  state.reg[0] = bme.REG_ID
  let rc: u8 = bme.verify_id(bus, bme.ADDR_GND, state.reg, state.id)
  state.reg[0] = bme.REG_CALIB
  let c1: u8 = bme.read_calib(bus, bme.ADDR_GND, state.reg, state.cal)
  state.reg[0] = bme.REG_CALIB_H
  let c2: u8 = bme.read_calib_h(bus, bme.ADDR_GND, state.reg, state.ch)
  let c3: u8 = bme.configure(bus, bme.ADDR_GND, 1u8, 2u8, 5u8, bme.MODE_NORMAL)
  if rc != bme.OK { rc } else if c1 != bme.OK { c1 } else if c2 != bme.OK { c2 } else { c3 }
}

every 1s {
  state.reg[0] = bme.REG_PRESS_MSB
  state.code = bme.read_raw(bus, bme.ADDR_GND, state.reg, state.raw)
  if state.code == bme.OK {
    let tf: i32 = bme.t_fine_of(state.cal, bme.raw_t(state.raw))
    state.t_x100 = bme.temp_x100(tf)
    state.p_q24_8 = bme.compensate_p(state.cal, tf, bme.raw_p(state.raw))
    state.h_q22_10 = bme.compensate_h(state.cal, state.ch, tf, bme.raw_h(state.raw))
  } else { }
}
```


## dbg-print

zhul/dbg-print —— 目标侧调试打印（R13）示例

主张：`dbg.println` / `dbg.print_hex` **多参数拼接、无格式串**；**debug 档才有**
（release 档整段剔除 ⇒ 零体积零开销）；**显式绑定串口**；**绝不阻塞**（有界超时 + 丢弃计数）。

运行（宿主档，调试行会**原样**写到 stdout，可按字节对账）：
zl build --run --ticks 200 examples/dbg-print/src/main.zl
单元测试（逐字节计数 + 丢弃计数，不需要硬件）：
zl test examples/dbg-print/src/main.zl

release 档（调试打印整段消失，生成的 C 里搜不到 `zl_dbg_`）：
zl build --release --emit-c /tmp/dbg-release.c examples/dbg-print/src/main.zl


源码：`examples/dbg-print/src/main.zl`


```zl
// zhul/dbg-print —— 目标侧调试打印（R13）示例
//
// 主张：`dbg.println` / `dbg.print_hex` **多参数拼接、无格式串**；**debug 档才有**
// （release 档整段剔除 ⇒ 零体积零开销）；**显式绑定串口**；**绝不阻塞**（有界超时 + 丢弃计数）。
//
// 运行（宿主档，调试行会**原样**写到 stdout，可按字节对账）：
//   zl build --run --ticks 200 examples/dbg-print/src/main.zl
// 单元测试（逐字节计数 + 丢弃计数，不需要硬件）：
//   zl test examples/dbg-print/src/main.zl
//
// release 档（调试打印整段消失，生成的 C 里搜不到 `zl_dbg_`）：
//   zl build --release --emit-c /tmp/dbg-release.c examples/dbg-print/src/main.zl

import "st/stm32f103c8t6" as chip

// 调试打印**必须显式绑定**一个已声明的 Uart 句柄（不隐式猜"程序里第一个串口"）
periph console: Uart(baud = 115_200) on chip.pa9
periph dbg: Dbg on console

state S = { lines: u32 = 3, hits: u32 = 0 }

// 一行里混排标签、u64/u32/u8/u16 十进制、bool、i32 —— 全部在**编译期**定型
fn banner() {
  dbg.println("t=", 1234u64, " lines=", state.lines)
}

// 十六进制：宽度按**值类型**定（u8 → 2 位、u16 → 4 位、u32 → 8 位、u64 → 16 位）
fn hexes() {
  dbg.print_hex("a=", 0u8)
  dbg.print_hex("b=", 0xABCu32)
  dbg.print_hex("w=", 0x1234_5678_9ABu64)
}

fn misc() {
  dbg.println("ok=", true, " neg=", -5i32)
}

every 100ms {
  banner()
  hexes()
  misc()
  state.hits = state.hits +% 1u32
}

fn hits() -> u32 {
  state.hits
}

fn lines() -> u32 {
  state.lines
}

// ── 单元测试（`zl test` 才会编进去；宿主档把调试行原样写到 stdout）─────────

// 一个标签 + 一个 u32：`t=`（2） + `1234`（4） + CRLF（2） = 8 字节
test "println：多参数拼接、行尾 CRLF（逐字节计数）" {
  bind console = FakeUart()
  dbg.println("t=", 1234u32)
  assert console.bytes() == 8u32
  // 一行 = 一次写入（成行刷出，不是每个实参一次）
  assert console.frames() == 1u32
  assert dbg.dropped() == 0u32
}

test "println：u64 十进制走完整 64 位（2^32 不是 0）" {
  bind console = FakeUart()
  dbg.println("w=", 4_294_967_296u64)
  // `w=`（2） + `4294967296`（10） + CRLF（2） = 14
  assert console.bytes() == 14u32
}

test "println：bool 打 true/false、i32 带负号" {
  bind console = FakeUart()
  dbg.println("ok=", true)
  // `ok=`（3） + `true`（4） + CRLF（2） = 9
  assert console.bytes() == 9u32
  dbg.println("n=", -12i32)
  // 第二次写入把字节数累加上去：`n=`（2） + `-12`（3） + CRLF（2） = 7 → 9 + 7 = 16
  assert console.bytes() == 16u32
  assert console.frames() == 2u32
}

test "print_hex：宽度按值类型定（u8 2 位 / u32 8 位 / u64 16 位）" {
  bind console = FakeUart()
  dbg.print_hex("a=", 0u8)
  // `a=`（2） + `0x00`（4） + CRLF（2） = 8
  assert console.bytes() == 8u32
  dbg.print_hex("b=", 0xABCu32)
  // `b=`（2） + `0x00000abc`（10） + CRLF（2） = 14 → 8 + 14 = 22
  assert console.bytes() == 22u32
  dbg.print_hex("w=", 0x1234_5678_9ABu64)
  // `w=`（2） + `0x000123456789ab`（18） + CRLF（2） = 22 → 22 + 22 = 44
  assert console.bytes() == 44u32
  assert dbg.dropped() == 0u32
}

test "没有接收方：写路径按有界超时返回、丢弃计数递增、程序继续" {
  // `stall_tx = true`：这个假串口的发送路径不交付字节（模拟"没有任何接收方"）
  bind console = FakeUart(stall_tx = true)
  dbg.println("没人收")
  // 整行被丢弃（不是阻塞、也不是静默截断）
  assert console.bytes() == 0u32
  assert dbg.dropped() == 1u32
  // 程序继续跑（这一行之后的语句照样执行）
  dbg.println("还是没人收")
  assert dbg.dropped() == 2u32
  assert hits() == 0u32
}

test "周期任务：调试打印不影响任务推进" {
  bind console = FakeUart()
  step(250ms)
  // 250ms 里 `every 100ms` 在 t=100、200 各跑一次（不是 t=0）
  assert hits() == 2u32
  // 每次任务 5 行调试打印（banner 1 行 + 3 个 print_hex + misc 1 行）⇒ 10 次写入
  assert console.frames() == 10u32
  assert dbg.dropped() == 0u32
  assert lines() == 3u32
}
```


## dht11-at-wifi

════════════════════════════════════════════════════════════════════════════
examples/dht11-at-wifi —— 真板：DHT11（PB12）→ STM32F103C8T6 → ESP-01S（AT）→ Mac

目标只有一条：**把 DHT11 的温湿度读出来，并通过 ESP-01S 的 AT 指令送到 Mac 上打印**。

── 接线（与实际 GPIO 能力一致；依据见 README §1）────────────────────────────
· DHT11 VCC → 3.3V | GND → GND
· DHT11 DATA → PB12        （开漏 + 10 kΩ 上拉；芯片包 `[pin.pb12].caps`
有 `Gpio.OpenDrain`，板级包把 PB12 叫 `led2`）
· ESP-01S TXD → PA10       （USART1_RX；`[pin.pa10].caps` 有 `Uart`）
· ESP-01S RXD → PA9        （USART1_TX；`[pin.pa9].caps` 有 `Uart`）
· ESP-01S VCC → 独立 3.3V（≥300 mA，见 README §1）、CH_PD/EN 上拉、GND 共地
· **没有第二路 UART**：PA2/PA3 不在芯片包的引脚表里 ⇒ 没有本地调试输出，
所以"结果对不对"只能靠 ① 经 ESP 上报、② SWD 把 RAM 读回来（`trace`/`atline`）。

── 为什么全部逻辑都在 `every` 任务里（没有 `main()`）─────────────────────────
本仓库真机档的 `zl_main` **只调度任务与中断**：`fn main()` 会被编成 `zl_fn_main`
但**没有任何地方调用它**（`crates/zl-cgen/src/lib.rs::emit_main_bare`，实测见 README §6）。
所以这里不写 `main()`：
· `every 1ms`    —— 轮询 DHT11（驱动按手册 ≥2 s 采样间隔挡掉过密的读，返回 `TOO_SOON`）
· `every 1000ms` —— AT 初始化状态机（每拍只推进一格）+ 把 dirty 的读数发出去

── 为什么是 `AT+CIPMUX=0`（单连接）而不是 1 ────────────────────────────────
驱动包的 `at_tcp_connect` / `at_send` 发的是**单连接**形态
（`AT+CIPSTART="TCP","<host>",<port>`、`AT+CIPSEND=<n>`），**不带 link ID**；
而 `AT+CIPMUX=1` 时文档要求 `AT+CIPSTART=<link ID>,"TCP",…`、
`AT+CIPSEND=<link ID>,<n>`。所以真正的多连接要驱动加一个 link 参数 —— 本轮
不改驱动（不在写范围），示例用驱动**唯一正确支持**的 `MUX_SINGLE`，README §6 登记。

── 凭据与 Mac 地址不进仓库 ───────────────────────────────────────────────────
`netcfg.*` 来自 `src/netcfg.zl`：入库的是**全零 stub**，真值由
`tools/inject-net.py` 从环境变量（`ZL_WIFI_SSID` / `ZL_WIFI_PASS` /
`ZL_SINK_HOST` / `ZL_SINK_PORT`）生成。`SSID_LEN == 0` ⇒ **不连 AP**，
停在 `PH_NOCFG`（不瞎试、不假装连上）。
════════════════════════════════════════════════════════════════════════════


源码：`examples/dht11-at-wifi/src/main.zl`


```zl
// ════════════════════════════════════════════════════════════════════════════
// examples/dht11-at-wifi —— 真板：DHT11（PB12）→ STM32F103C8T6 → ESP-01S（AT）→ Mac
//
// 目标只有一条：**把 DHT11 的温湿度读出来，并通过 ESP-01S 的 AT 指令送到 Mac 上打印**。
//
// ── 接线（与实际 GPIO 能力一致；依据见 README §1）────────────────────────────
//   · DHT11 VCC → 3.3V | GND → GND
//   · DHT11 DATA → PB12        （开漏 + 10 kΩ 上拉；芯片包 `[pin.pb12].caps`
//                                有 `Gpio.OpenDrain`，板级包把 PB12 叫 `led2`）
//   · ESP-01S TXD → PA10       （USART1_RX；`[pin.pa10].caps` 有 `Uart`）
//   · ESP-01S RXD → PA9        （USART1_TX；`[pin.pa9].caps` 有 `Uart`）
//   · ESP-01S VCC → 独立 3.3V（≥300 mA，见 README §1）、CH_PD/EN 上拉、GND 共地
//   · **没有第二路 UART**：PA2/PA3 不在芯片包的引脚表里 ⇒ 没有本地调试输出，
//     所以"结果对不对"只能靠 ① 经 ESP 上报、② SWD 把 RAM 读回来（`trace`/`atline`）。
//
// ── 为什么全部逻辑都在 `every` 任务里（没有 `main()`）─────────────────────────
// 本仓库真机档的 `zl_main` **只调度任务与中断**：`fn main()` 会被编成 `zl_fn_main`
// 但**没有任何地方调用它**（`crates/zl-cgen/src/lib.rs::emit_main_bare`，实测见 README §6）。
// 所以这里不写 `main()`：
//   · `every 1ms`    —— 轮询 DHT11（驱动按手册 ≥2 s 采样间隔挡掉过密的读，返回 `TOO_SOON`）
//   · `every 1000ms` —— AT 初始化状态机（每拍只推进一格）+ 把 dirty 的读数发出去
//
// ── 为什么是 `AT+CIPMUX=0`（单连接）而不是 1 ────────────────────────────────
// 驱动包的 `at_tcp_connect` / `at_send` 发的是**单连接**形态
// （`AT+CIPSTART="TCP","<host>",<port>`、`AT+CIPSEND=<n>`），**不带 link ID**；
// 而 `AT+CIPMUX=1` 时文档要求 `AT+CIPSTART=<link ID>,"TCP",…`、
// `AT+CIPSEND=<link ID>,<n>`。所以真正的多连接要驱动加一个 link 参数 —— 本轮
// 不改驱动（不在写范围），示例用驱动**唯一正确支持**的 `MUX_SINGLE`，README §6 登记。
//
// ── 凭据与 Mac 地址不进仓库 ───────────────────────────────────────────────────
// `netcfg.*` 来自 `src/netcfg.zl`：入库的是**全零 stub**，真值由
// `tools/inject-net.py` 从环境变量（`ZL_WIFI_SSID` / `ZL_WIFI_PASS` /
// `ZL_SINK_HOST` / `ZL_SINK_PORT`）生成。`SSID_LEN == 0` ⇒ **不连 AP**，
// 停在 `PH_NOCFG`（不瞎试、不假装连上）。
// ════════════════════════════════════════════════════════════════════════════
import "zhul/bluepill" as board
import "aosong/dht" as dht
import "espressif/esp8266ex" as esp
import "./netcfg.zl" as netcfg

// ── 引脚 ────────────────────────────────────────────────────────────────────
// DHT11 的 DATA 线：**开漏 + 外部上拉**（不是推挽）。板级包把 PB12 绑成 `led2`
// （`Gpio.Output`），这里以 `Gpio.OpenDrain` 复用同一根脚 —— 生成物里是
// `zl_pins[] = { 1u, 12u, 0u }` + `zl_pin_od[] = 1`（走 `zl_gpio_init_pin_od`）。
periph line: Gpio.OpenDrain on board.led2

// ESP-01S：板级包的 `usart1` 绑 PA9（USART1_TX）；芯片驱动 `uart_of()` 把同一路
// USART1 的 RX 配成 PA10（浮空输入）。115200 8N1 是 ESP-AT 的默认值（README §1）。
periph console: Uart(baud = 115_200) on board.usart1

// ⚠ 绕开一个**真 bug**（不在本批写范围，见 README §6.1）：
// cgen 只在**存在输入角色外设**时才装 GPIO 读钩子（`emit_main_bare`：
// `pin_role(&p.kind).input`），而 `spec/stdlib.json` 的 `pinRoles` 把
// `Gpio.OpenDrain` 记成 `input: false` ⇒ 只用 `Gpio.OpenDrain` 的程序在真板上
// 第一次 `line.is_low()` 就 `zl_panic("gpio 读：没有装引脚下层驱动")`（实测：tick 冻在 1）。
// 读钩子是**全局**的（按句柄查 `zl_pins[]`），所以绑一个真正空闲的输入脚
// （板级包的 `btn1` = PA0，上拉输入）就够让 DHT 那根线也读得到。bug 修好后删掉这行。
periph spare: Gpio.InputPullUp on board.btn1

// ── AT 初始化状态机（每拍只推进一格）────────────────────────────────────────
const PH_START: u8 = 0 // 检查凭据、把凭据搬进缓冲
const PH_PROBE: u8 = 1 // AT 探活（模块在吗）
const PH_RESET: u8 = 2 // AT+RST（**必要才做**：探活连续失败时）
const PH_SETTLE: u8 = 3 // 复位后等模块启动（按秒节拍数）
const PH_READY: u8 = 4 // 等启动打印里的 ready
const PH_MODE: u8 = 5 // AT+CWMODE=1（Station）
const PH_JOIN: u8 = 6 // AT+CWJAP
const PH_JOIN_WAIT: u8 = 12 // CWJAP 回了 busy p...（还在关联）：等它忙完
const PH_MUX: u8 = 7 // AT+CIPMUX=0
const PH_CONN: u8 = 8 // AT+CIPSTART
const PH_ONLINE: u8 = 9 // 连上了：可以发
const PH_DEAD: u8 = 10 // AT 不通（**停下，不假装成功**）
const PH_NOCFG: u8 = 11 // 没注入凭据/对端地址

state S = {
  // ── DHT11 ──
  dht_st: dht.St = 0 // 驱动状态仓（上次通信时刻 + 是否读过）
  dht_out: dht.Out = [0i32, 0i32] // 毫 %RH / 毫 ℃（成功才写）
  dht_rc: u8 = 0 // 最近一次的具名状态
  dht_ok: u16 = 0 // OK 次数
  dht_bad: u16 = 0 // 真失败次数（NO_RESPONSE 等）
  dht_soon: u16 = 0 // TOO_SOON 次数（**不是失败**，采样间隔没到）
  t_milli: i32 = 0 // 最近一次成功的温度（毫 ℃）
  h_milli: i32 = 0 // 最近一次成功的湿度（毫 %RH）
  dirty: bool = false // 有新读数待上报

  // ── 网络 ──
  phase: u8 = PH_START
  ssid: esp.Buf = 0
  pwd: esp.Buf = 0
  host: esp.Buf = 0
  atline: esp.LineBuf = 0 // 驱动读到的**最后一行原始回包**（无本地串口时这就是证据）
  // 上报行的拼装缓冲：`Buf`（固定 128 B、写入有界）。
  // 拼好后按字节搬进 `payload`（`esp.Buf = u8[64]`）—— 驱动包的形参类型是定长
  // `u8[64]`，`bytes()`（`u8[]` 视图）传不进去；**不改驱动 API**，所以保留这一份
  // 64 字节的搬运（`payload` 一直是 `at_send` 的形参）。
  buf: Buf = 0
  payload: esp.Buf = 0
  wpos: u16 = 0
  probe_try: u8 = 0
  at_rc: u8 = 0 // 最近一个 AT 结论码（0 Done / 2 Failed / 3 Busy / 4 Timeout / 5 TooLong）
  join_code: u8 = 0 // `+CWJAP:<code>`（1 超时 / 2 密码错 / 3 找不到 AP / 4 连接失败）
  settle_left: u16 = 0 // PH_SETTLE 还要等几拍（每拍 1 s）
  n_sent: u16 = 0 // 成功发出的行数
  n_sendfail: u16 = 0 // 发送失败次数
  n_conn_try: u16 = 0 // CIPSTART 重试次数
  n_join_try: u16 = 0 // CWJAP 重试次数（关联窗口给足；模块找 AP 可能要 15 s 以上）
  // 每步的结论码（stage, code 成对追加）—— 没有本地串口，
  // 这块 RAM 就是"某一步到底返回了什么"的唯一证据，SWD 读回来即可。
  trace: u8[32] = 0
  trace_i: u8 = 0
}

// ── 记一步的结论（stage = 阶段号，code = 驱动给的那个码）────────────────────
// `trace_i` 每次 +2，取值恒为偶数（0,2,…,30）⇒ `trace_i +% 1` 不会越界。
fn note(stage: u8, code: u8) {
  let i: u8 = state.trace_i
  state.trace[i] = stage
  state.trace[i +% 1u8] = code
  state.trace_i = (i +% 2u8) % 32u8
}

// ── 把凭据/对端地址搬进定长缓冲 ────────────────────────────────────────────
// 语言今天没有运行期字符串、也没有数组整体赋值 ⇒ 逐字节 copy（定长 64 = `esp.Buf`）。
fn load_net() {
  for i in 0u16..64 {
    state.ssid[i] = netcfg.SSID[i]
    state.pwd[i] = netcfg.PWD[i]
    state.host[i] = netcfg.HOST[i]
  }
}

// ── 上报行用 `Buf` 拼（文本 `write_str`、数字 `write_u32`，写入有界）──
// 毫单位 → "整数.一位小数"（例 23500 → "23.5"；-12300 → "-12.3"）
fn emit_milli(v: i32) {
  let neg: bool = v < 0i32
  let a: i32 = v
  if neg {
    a = 0i32 - v
    let minus: bool = state.buf.write_str("-")
  }
  let whole: bool = state.buf.write_u32((a / 1000i32) as u32)
  let dot: bool = state.buf.write_str(".")
  let frac: bool = state.buf.write_u32(((a % 1000i32) / 100i32) as u32)
}

// `T=<温度>,H=<湿度>\r\n` —— 与 `tools/at-sink.py` 认的行格式一致
fn build_report() {
  state.buf.clear()
  let t: bool = state.buf.write_str("T=")
  emit_milli(state.t_milli)
  let comma: bool = state.buf.write_str(",H=")
  emit_milli(state.h_milli)
  let crlf: bool = state.buf.write_str("\r\n")
  // `Buf` → 驱动形参 `u8[64]`（定长数组，长度另给）
  let n: u16 = state.buf.len()
  for i in 0u16..n {
    state.payload[i] = state.buf[i]
  }
  state.wpos = n
}

// ── DHT11：每 1 ms 问一次驱动 ───────────────────────────────────────────────
// 驱动按手册的 **≥2 s 采样间隔** 挡掉过密的读（`MIN_INTERVAL_US = 2_000_000`）：
// 没到点返回 `TOO_SOON`、**连总线都不碰**。所以 1 ms 轮询不会把总线打坏，
// 也不会把 `TOO_SOON` 当成失败（那是设计行为，单独计数）。
every 1ms {
  let rc: u8 = dht.read(line, dht.MODEL_DHT11, inout state.dht_st, inout state.dht_out)
  state.dht_rc = rc
  if rc == dht.OK {
    state.t_milli = state.dht_out[dht.OUT_T]
    state.h_milli = state.dht_out[dht.OUT_RH]
    state.dirty = true
    state.dht_ok = state.dht_ok +% 1u16
  } else if rc == dht.TOO_SOON {
    state.dht_soon = state.dht_soon +% 1u16
  } else {
    state.dht_bad = state.dht_bad +% 1u16
  }
}

// ── 探活失败的重试：给模块上电留时间，但**不无限试** ────────────────────────
// 前 2 次失败原地重试；第 3 次失败走"复位一次"；复位后仍不通就判死。
fn retry_probe(code: u8) {
  note(PH_PROBE, code)
  state.probe_try = state.probe_try +% 1u8
  if state.probe_try == 3u8 {
    state.phase = PH_RESET
  } else if state.probe_try >= 6u8 {
    state.phase = PH_DEAD
  }
}

// 关联失败/超时的重试：模块扫 AP 可能要十几秒；给 3 次机会再判死
fn retry_join() {
  state.n_join_try = state.n_join_try +% 1u16
  if state.n_join_try >= 4u16 {
    state.phase = PH_DEAD
  }
}

// ── AT 初始化：一次推进一格 ─────────────────────────────────────────────────
fn net_step() {
  let t0: u32 = now()
  if state.phase == PH_START {
    if netcfg.SSID_LEN == 0u16 or netcfg.HOST_LEN == 0u16 {
      state.phase = PH_NOCFG // 没有凭据/对端地址：**不连**
    } else {
      load_net()
      state.phase = PH_PROBE
    }
  } else if state.phase == PH_PROBE {
    // `AT`：模块在吗？Done 的载荷就是 "OK" 的长度。
    match esp.at_probe(console, inout state.atline, t0, 1500u32, 4096u16) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_PROBE, 0u8)
        // 探活就通 ⇒ **不用复位**（`at_reset` 是"必要时"才做）
        state.phase = PH_MODE
      }
      Failed => {
        state.at_rc = 2u8
        retry_probe(2u8)
      }
      Busy => {
        state.at_rc = 3u8
        retry_probe(3u8)
      }
      Timeout => {
        state.at_rc = 4u8
        retry_probe(4u8)
      }
      TooLong => {
        state.at_rc = 5u8
        retry_probe(5u8)
      }
    }
  } else if state.phase == PH_RESET {
    // `AT+RST`：复位模块（回 OK；随后是启动打印，交给 PH_SETTLE / PH_READY）
    match esp.at_reset(console, inout state.atline, t0, 3000u32, 4096u16) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_RESET, 0u8)
        state.settle_left = 4u16
        state.phase = PH_SETTLE
      }
      Failed => {
        state.at_rc = 2u8
        note(PH_RESET, 2u8)
        state.phase = PH_DEAD
      }
      Busy => {
        state.at_rc = 3u8
        note(PH_RESET, 3u8)
        state.phase = PH_DEAD
      }
      Timeout => {
        state.at_rc = 4u8
        note(PH_RESET, 4u8)
        state.phase = PH_DEAD
      }
      TooLong => {
        state.at_rc = 5u8
        note(PH_RESET, 5u8)
        state.phase = PH_DEAD
      }
    }
  } else if state.phase == PH_SETTLE {
    // 复位后模块要重启：按拍数等（每拍 1 s，不做毫秒算术，回绕也安全）
    if state.settle_left == 0u16 {
      state.phase = PH_READY
    } else {
      state.settle_left = state.settle_left -% 1u16
    }
  } else if state.phase == PH_JOIN_WAIT {
    // 等模块把 CWJAP 处理完（`busy p...` 之后它就不理新命令了）
    if state.settle_left == 0u16 {
      state.phase = PH_JOIN
    } else {
      state.settle_left = state.settle_left -% 1u16
    }
  } else if state.phase == PH_READY {
    // 等启动打印里的 `ready`（最多 8 行，每行有界）
    match esp.at_wait_ready(console, inout state.atline, t0, 4000u32, 4096u16) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_READY, 0u8)
        state.phase = PH_PROBE // 复位之后再探一次活，通了才往下走
      }
      Failed => {
        state.at_rc = 2u8
        note(PH_READY, 2u8)
        state.phase = PH_PROBE
      }
      Busy => {
        state.at_rc = 3u8
        note(PH_READY, 3u8)
        state.phase = PH_PROBE
      }
      Timeout => {
        state.at_rc = 4u8
        note(PH_READY, 4u8)
        state.phase = PH_PROBE // 有的固件不打 ready：让 AT 自己给结论
      }
      TooLong => {
        state.at_rc = 5u8
        note(PH_READY, 5u8)
        state.phase = PH_PROBE
      }
    }
  } else if state.phase == PH_MODE {
    match esp.at_set_mode(console, esp.MODE_STATION, inout state.atline, t0, 3000u32, 4096u16) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_MODE, 0u8)
        state.phase = PH_JOIN
      }
      Failed => {
        state.at_rc = 2u8
        note(PH_MODE, 2u8)
        state.phase = PH_DEAD
      }
      Busy => {
        state.at_rc = 3u8
        note(PH_MODE, 3u8)
        state.phase = PH_DEAD
      }
      Timeout => {
        state.at_rc = 4u8
        note(PH_MODE, 4u8)
        state.phase = PH_DEAD
      }
      TooLong => {
        state.at_rc = 5u8
        note(PH_MODE, 5u8)
        state.phase = PH_DEAD
      }
    }
  } else if state.phase == PH_JOIN {
    // `+CWJAP:<code>` 的错误码会被带回来（`Rejected(code)`），不是"看起来跑了"
    match esp.at_join_ap(
      console,
      state.ssid,
      netcfg.SSID_LEN,
      state.pwd,
      netcfg.PWD_LEN,
      inout state.atline,
      t0,
      45000u32,
      16384u16,
    ) {
      Joined(n) => {
        state.at_rc = 0u8
        note(PH_JOIN, 0u8)
        state.phase = PH_MUX
      }
      Rejected(code) => {
        state.join_code = code
        note(PH_JOIN, code)
        state.phase = PH_DEAD
      }
      JoinFailed => {
        note(PH_JOIN, 9u8)
        retry_join()
      }
      JoinBusy => {
        // `busy p...` = 模块还在处理上一条 CWJAP（实测就是这样回）
        // ⇒ **不是失败**：等它忙完再试
        note(PH_JOIN, 10u8)
        state.settle_left = 15u16
        state.phase = PH_JOIN_WAIT
      }
      JoinTimeout => {
        note(PH_JOIN, 11u8)
        retry_join()
      }
      JoinTooLong => {
        note(PH_JOIN, 12u8)
        state.phase = PH_DEAD
      }
    }
  } else if state.phase == PH_MUX {
    // 单连接：驱动只发 `AT+CIPSTART="TCP",…` / `AT+CIPSEND=<n>`（不带 link ID）
    match esp.at_set_mux(console, esp.MUX_SINGLE, inout state.atline, t0, 3000u32, 4096u16) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_MUX, 0u8)
        state.phase = PH_CONN
      }
      Failed => {
        state.at_rc = 2u8
        note(PH_MUX, 2u8)
        state.phase = PH_DEAD
      }
      Busy => {
        state.at_rc = 3u8
        note(PH_MUX, 3u8)
        state.phase = PH_DEAD
      }
      Timeout => {
        state.at_rc = 4u8
        note(PH_MUX, 4u8)
        state.phase = PH_DEAD
      }
      TooLong => {
        state.at_rc = 5u8
        note(PH_MUX, 5u8)
        state.phase = PH_DEAD
      }
    }
  } else if state.phase == PH_CONN {
    match esp.at_tcp_connect(
      console,
      state.host,
      netcfg.HOST_LEN,
      netcfg.PORT,
      inout state.atline,
      t0,
      8000u32,
      4096u16,
    ) {
      Done(n) => {
        state.at_rc = 0u8
        note(PH_CONN, 0u8)
        state.phase = PH_ONLINE
      }
      Failed => {
        state.at_rc = 2u8
        note(PH_CONN, 2u8)
        state.n_conn_try = state.n_conn_try +% 1u16
      }
      Busy => {
        state.at_rc = 3u8
        note(PH_CONN, 3u8)
        state.n_conn_try = state.n_conn_try +% 1u16
      }
      Timeout => {
        state.at_rc = 4u8
        note(PH_CONN, 4u8)
        state.n_conn_try = state.n_conn_try +% 1u16
      }
      TooLong => {
        state.at_rc = 5u8
        note(PH_CONN, 5u8)
        state.n_conn_try = state.n_conn_try +% 1u16
      }
    }
  }
}

// 发一行：`AT+CIPSEND=<n>` → 等 `>` → 发 n 字节 → 等 `SEND OK`
fn send_report() {
  let t0: u32 = now()
  match esp.at_send(console, state.payload, state.wpos, inout state.atline, t0, 5000u32, 4096u16) {
    Done(n) => {
      state.n_sent = state.n_sent +% 1u16
      state.dirty = false
      note(PH_ONLINE, 0u8)
    }
    Failed => {
      state.n_sendfail = state.n_sendfail +% 1u16
      note(PH_ONLINE, 2u8)
      state.phase = PH_CONN // 连接没了：重连一次
    }
    Busy => {
      state.n_sendfail = state.n_sendfail +% 1u16
      note(PH_ONLINE, 3u8)
      state.phase = PH_CONN
    }
    Timeout => {
      state.n_sendfail = state.n_sendfail +% 1u16
      note(PH_ONLINE, 4u8)
      state.phase = PH_CONN
    }
    TooLong => {
      state.n_sendfail = state.n_sendfail +% 1u16
      note(PH_ONLINE, 5u8)
    }
  }
}

// 每 1 s：推进一格 AT 初始化；连上了就把 dirty 的读数发出去
every 1000ms {
  net_step()
  if state.phase == PH_ONLINE and state.dirty {
    build_report()
    send_report()
  }
}
```


## dht22-read

examples/dht22-read —— aosong/dht 的最小示例（DHT22 / AM2302，接 PA1）。

接线（数据手册的典型电路都要求开漏/三态 + 外部上拉）：
· DHT22 1 脚 VDD → 3.3V（3.3–6V，中文版 p.2/p.6）
· DHT22 2 脚 DATA → PA1（本示例；芯片包 `[pin.pa1].caps` 有 Gpio.OpenDrain）
· DHT22 4 脚 GND → GND（3 脚 NC 悬空；中文版 p.6/p.7）
· DATA 与 VDD 之间接 4.7kΩ–5.1kΩ 上拉（中文版 p.2 注 3：短线 5K 上拉）

`read` 返回具名状态：OK / NO_RESPONSE / BUS_TIMEOUT / BAD_CHECKSUM /
TOO_SOON / BAD_MODEL。`TOO_SOON` 不阻塞（采样间隔 ≥2s，中文版 p.5）；
失败时 `out` 不会被改写。`out[OUT_RH]` 是毫 %RH、`out[OUT_T]` 是毫 ℃。

**未验证**：真器件（本机没有 DHT22，也没有逻辑分析仪）。宿主档的 14 个测试用
假微秒时钟 + 假波形回放把起始/响应/40 位/校验和逐微秒断言；真机档只证明能编进固件。


源码：`examples/dht22-read/src/main.zl`


```zl
// examples/dht22-read —— aosong/dht 的最小示例（DHT22 / AM2302，接 PA1）。
//
// 接线（数据手册的典型电路都要求开漏/三态 + 外部上拉）：
//   · DHT22 1 脚 VDD → 3.3V（3.3–6V，中文版 p.2/p.6）
//   · DHT22 2 脚 DATA → PA1（本示例；芯片包 `[pin.pa1].caps` 有 Gpio.OpenDrain）
//   · DHT22 4 脚 GND → GND（3 脚 NC 悬空；中文版 p.6/p.7）
//   · DATA 与 VDD 之间接 4.7kΩ–5.1kΩ 上拉（中文版 p.2 注 3：短线 5K 上拉）
//
// `read` 返回具名状态：OK / NO_RESPONSE / BUS_TIMEOUT / BAD_CHECKSUM /
// TOO_SOON / BAD_MODEL。`TOO_SOON` 不阻塞（采样间隔 ≥2s，中文版 p.5）；
// 失败时 `out` 不会被改写。`out[OUT_RH]` 是毫 %RH、`out[OUT_T]` 是毫 ℃。
//
// **未验证**：真器件（本机没有 DHT22，也没有逻辑分析仪）。宿主档的 14 个测试用
// 假微秒时钟 + 假波形回放把起始/响应/40 位/校验和逐微秒断言；真机档只证明能编进固件。
import "st/stm32f103c8t6" as chip
import "aosong/dht" as dht

// DATA 线：开漏 + 外部上拉（不是推挽）。
periph line: Gpio.OpenDrain on chip.pa1

state S = {
  // 驱动状态仓（u32[2]：上次通信时刻 + 是否读过；包静态 RAM 0）
  st: dht.St = 0
  // 毫 %RH / 毫 ℃（成功才写）
  out: dht.Out = [0i32, 0i32]
  // 最近一次具名状态与两个计数
  last: u8 = 0
  ok: u16 = 0
  bad: u16 = 0
}

// 采样间隔 ≥2s（手册），所以 `every 2s` 与驱动里的 TOO_SOON 判据一致。
every 2s {
  let rc: u8 = dht.read(line, dht.MODEL_DHT22, inout state.st, inout state.out)
  state.last = rc
  if rc == dht.OK {
    state.ok = state.ok +% 1u16
  } else {
    state.bad = state.bad +% 1u16
  }
}
```


## ds18b20-crc

maxim/ds18b20 的最小示例：**只有纯计算**（CRC 校验 + 温度解码）。
位时序已经实现了（`busy_wait_us` + 假 1-Wire 从机模型，见包内 README 与 SOURCE 第三节），
但那段需要一条**真的接上器件的 1-Wire 线**才有意义 ⇒ 这个示例仍只跑纯函数，
真机档与宿主档都能编过（真板接线未验证，见包内 README「未验证」）。


源码：`examples/ds18b20-crc/src/main.zl`


```zl
// maxim/ds18b20 的最小示例：**只有纯计算**（CRC 校验 + 温度解码）。
// 位时序已经实现了（`busy_wait_us` + 假 1-Wire 从机模型，见包内 README 与 SOURCE 第三节），
// 但那段需要一条**真的接上器件的 1-Wire 线**才有意义 ⇒ 这个示例仍只跑纯函数，
// 真机档与宿主档都能编过（真板接线未验证，见包内 README「未验证」）。
import "maxim/ds18b20" as ds

state S = {
  sp: u8[9] = [0x91u8, 0x01u8, 0x4Bu8, 0x46u8, 0x7Fu8, 0xFFu8, 0xFFu8, 0xFFu8, 0x14u8],
  crc_ok: bool = false,
  t_milli: i32 = 0
}

every 1s {
  state.crc_ok = ds.scratch_crc_ok(state.sp)
  if state.crc_ok {
    state.t_milli = ds.temp_milli_c(ds.raw_temp(state.sp))
  } else { }
}
```


## ds3231-clock

maxim/ds3231 的最小示例：每秒从 0x68 块读 7 字节时间，解码出时分秒。
真机档：`zl build --target thumbv7m-none-eabi examples/ds3231-clock/src/main.zl`


源码：`examples/ds3231-clock/src/main.zl`


```zl
// maxim/ds3231 的最小示例：每秒从 0x68 块读 7 字节时间，解码出时分秒。
// 真机档：`zl build --target thumbv7m-none-eabi examples/ds3231-clock/src/main.zl`
import "maxim/ds3231" as rtc
import "st/stm32f103c8t6" as chip

periph bus: I2c.Master(speed = Fast) on chip.pb6   // PB6 = I2C1 的 SCL（SDA 由芯片包按 SCL 配对）

state S = {
  reg: u8[1] = [0x00u8],
  t: u8[7] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  sec: u8 = 0,
  min: u8 = 0,
  hour: u8 = 0,
  code: u8 = 0
}

every 1s {
  state.reg[0] = rtc.REG_SEC
  state.code = rtc.read_time(bus, rtc.ADDR, state.reg, state.t)
  if state.code == rtc.OK {
    state.sec = rtc.bcd_to_dec(state.t[0])
    state.min = rtc.bcd_to_dec(state.t[1])
    state.hour = rtc.hour_24(state.t[2])
  } else { }
}
```


## esp8266-at

examples/esp8266-at —— ESP8266EX（UART + AT 指令）驱动的**端到端宿主档**示例。

为什么这个示例值钱：以前 `FakeUart` 只能查收发**计数**，没法**注入模块回包**，
于是"按协议解析回包"的驱动在宿主档根本测不了 —— 只能断言"能编译"（弱断言）。
现在替身可以装一条**脚本化接收流**（`FakeUart(rx = "AT\r\n")`，也仍收整数字节数组），
下面每个 test
都把模块的**原始字节**喂进去，再对驱动的结论、载荷逐字节、以及
`bytes()`（发送字节）/`frames()`（写入次数）/`served()`（已交付的接收字节）
这些**可核对的数字**做断言。

运行：`zl test examples/esp8266-at/src/main.zl`
协议事实来源见 packages/driver/espressif/esp8266ex/SOURCE。
**未验证**：真机（真实模块 + 真实 AP）未验证；脚本里的字节是照文档格式写的。


源码：`examples/esp8266-at/src/main.zl`


```zl
// examples/esp8266-at —— ESP8266EX（UART + AT 指令）驱动的**端到端宿主档**示例。
//
// 为什么这个示例值钱：以前 `FakeUart` 只能查收发**计数**，没法**注入模块回包**，
// 于是"按协议解析回包"的驱动在宿主档根本测不了 —— 只能断言"能编译"（弱断言）。
// 现在替身可以装一条**脚本化接收流**（`FakeUart(rx = "AT\r\n")`，也仍收整数字节数组），
// 下面每个 test
// 都把模块的**原始字节**喂进去，再对驱动的结论、载荷逐字节、以及
// `bytes()`（发送字节）/`frames()`（写入次数）/`served()`（已交付的接收字节）
// 这些**可核对的数字**做断言。
//
// 运行：`zl test examples/esp8266-at/src/main.zl`
// 协议事实来源见 packages/driver/espressif/esp8266ex/SOURCE。
// **未验证**：真机（真实模块 + 真实 AP）未验证；脚本里的字节是照文档格式写的。

import "st/stm32f103c8t6" as chip
import "espressif/esp8266ex" as esp

periph console: Uart(baud = 115_200) on chip.pa9

state S = {
  line: esp.LineBuf = 0
  payload: esp.Buf = 0
  frames: u16 = 0
  lines: u16 = 0
  bad: u16 = 0
  closed: bool = false
  last: u16 = 0
}

// ── 文本直接用字符串字面量 ───────────────────────────────────────────────────
// 驱动包的形参是 `esp.Buf = u8[64]`，`str` 可以**零拷贝**传进去（`spec/stdlib.md`
// 的 `str` 一节；`examples/str-demo` 是同一用法的可执行证据）—— 所以这里不再逐字节
// 往 `state.ssid` / `state.host` 里摆，调用点直接写字面量。
// `state.payload` 仍保留：生产逻辑的 `read_ipd` 要一个 out 缓冲。

// ── 生产逻辑：每 500ms 非阻塞地收一帧（预算 256 次读、期限 0）──────────────
// 注意这是**有界轮询**：没有数据就立刻返回 Timeout，不会占住周期任务。
fn net_poll() {
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 256u16) {
    Frame(n) => {
      state.frames = state.frames +% 1u16
      state.last = n
    }
    Oversize(n) => {
      state.frames = state.frames +% 1u16
      state.last = n
    }
    IpdLine(n) => {
      state.lines = state.lines +% 1u16
    }
    IpdClosed => {
      state.closed = true
    }
    IpdFailed => {
      state.bad = state.bad +% 1u16
    }
    IpdBusy => {
      state.bad = state.bad +% 1u16
    }
    BadFrame => {
      state.bad = state.bad +% 1u16
    }
    IpdTimeout => {}
  }
}

every 500ms {
  net_poll()
}

// ── 单元测试（宿主档：脚本化回包 → 逐字节对账）────────────────────────────

test "AT 探针：回显 + 空行 + OK（发送 4 字节 / 3 次写入 / 收 10 字节）" {
  bind console = FakeUart(rx = "AT\r\n\r\nOK\r\n")
  state.frames = 0u16
  let t0: u32 = now()
  match esp.at_probe(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert state.line[0] == 79u8 // 'O'
  assert state.line[1] == 75u8 // 'K'
  assert console.bytes() == 4u32     // "AT" + CRLF
  assert console.frames() == 3u32    // "AT" 一次 + CR 一次 + LF 一次
  assert console.served() == 10u32   // 脚本 10 字节全部交付（回显 + 空行 + OK）
  assert console.rx_len() == 0u16
}

test "AT 探针：模块回 ERROR → Failed（不是「看起来跑了」）" {
  bind console = FakeUart(rx = "AT\r\n\r\nERROR\r\n")
  let t0: u32 = now()
  match esp.at_probe(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert true
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert console.bytes() == 4u32
  assert console.served() == 13u32
}

test "完整流程：CWMODE → CWJAP → CIPMUX → CIPSTART → CIPSEND+数据 → CIPCLOSE" {
  bind console = FakeUart(rx = "AT\r\n\r\nOK\r\nAT+CWMODE=1\r\n\r\nOK\r\nAT+CWJAP=\"ap\",\"pw\"\r\nWIFI CONNECTED\r\nWIFI GOT IP\r\n\r\nOK\r\nAT+CIPMUX=0\r\n\r\nOK\r\nAT+CIPSTART=\"TCP\",\"h\",80\r\nCONNECT\r\n\r\nOK\r\nAT+CIPSEND=2\r\nOK\r\n> \r\nSEND OK\r\nAT+CIPCLOSE\r\n\r\nOK\r\n")
  let t0: u32 = now()
  match esp.at_probe(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.at_set_mode(console, esp.MODE_STATION, inout state.line, t0, 0u32, 512u16) {
    TooLong => {
      assert false
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    Done(n) => {
      assert n == 2u16
    }
  }
  match esp.at_join_ap(console, "ap", 2u16, "pw", 2u16, inout state.line, t0, 0u32, 512u16) {
    Joined(n) => {
      assert n == 2u16
    }
    Rejected(code) => {
      assert false
    }
    JoinFailed => {
      assert false
    }
    JoinBusy => {
      assert false
    }
    JoinTimeout => {
      assert false
    }
    JoinTooLong => {
      assert false
    }
  }
  match esp.at_set_mux(console, esp.MUX_SINGLE, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.at_tcp_connect(console, "h", 1u16, 80u16, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.at_send(console, "hi", 2u16, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 7u16 // "SEND OK"
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.at_close(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  // 发送字节数逐段可算：4 + 13 + 20 + 13 + 26 + (14+2) + 13 = 105
  assert console.bytes() == 105u32
  assert console.served() == 194u32
  assert console.rx_len() == 0u16
}

test "+IPD 单连接帧：长度前缀读载荷，尾随 CRLF 留在缓冲里（分片边界）" {
  bind console = FakeUart(rx = "+IPD,5:hello\r\n")
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert n == 5u16
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert state.payload[0] == 104u8 // 'h'
  assert state.payload[1] == 101u8 // 'e'
  assert state.payload[2] == 108u8 // 'l'
  assert state.payload[3] == 108u8 // 'l'
  assert state.payload[4] == 111u8 // 'o'
  assert console.served() == 12u32  // 只吃 "+IPD,5:hello"，尾随 CRLF 不动
  assert console.rx_len() == 2u16
  // 尾随的空行还能正常按行读出来（流没被读歪）
  match esp.read_line(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 0u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert console.served() == 14u32
}

test "+IPD 多连接与 CIPDINFO=1 的头：link ID ≠ 长度、IP/端口被跳过" {
  // ① 多连接（CIPMUX=1、CIPDINFO=0）：头是 +IPD,<link ID>,<len>:
  bind console = FakeUart(rx = "+IPD,2,3:abc")
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_MULTI, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert n == 3u16
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert state.payload[0] == 97u8 // 'a'
  assert state.payload[2] == 99u8 // 'c'
  assert console.served() == 12u32

  // ② 同一段字节按**单连接**解析 → 字段数与配置不符 → BadFrame（点名，不猜长度）。
  //    这里**重新 bind**（脚本与计数清零）而不是接着喂：头判非法时长度未知，
  //    载荷留在缓冲里 = 流失步 —— 这正是驱动文档里写明的代价，测试不掩盖它。
  bind console = FakeUart(rx = "+IPD,2,3:abc")
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert false
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert true
    }
    IpdTimeout => {
      assert false
    }
  }
  assert console.served() == 9u32 // 只吃了 "+IPD,2,3:"；"abc" 留在缓冲里（失步，如实断言）

  // ③ CIPDINFO=1：头里多了远端 IP 与端口，长度字段仍在固定位置
  bind console = FakeUart(rx = "+IPD,3,192.168.1.9,8080:xyz")
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_ON, t0, 0u32, 512u16) {
    Frame(n) => {
      assert n == 3u16
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert state.payload[0] == 120u8 // 'x'
  assert state.payload[2] == 122u8 // 'z'
  assert console.served() == 27u32
}

test "分片/多包：feed 追加的字节按调用边界各出一帧（served 逐次对账）" {
  bind console = FakeUart(rx = "+IPD,2:hi")
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert n == 2u16
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert state.payload[0] == 104u8 // 'h'
  assert state.payload[1] == 105u8 // 'i'
  assert console.served() == 9u32
  console.feed("+IPD,1:!")
  assert console.rx_len() == 8u16
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert n == 1u16
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert state.payload[0] == 33u8 // '!'
  assert console.served() == 17u32
  assert console.rx_len() == 0u16
}

test "超长帧：载荷放不下 → Oversize(70)，但按长度读干净（后面的 OK 不受影响）" {
  bind console = FakeUart(rx = "+IPD,70:xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\r\nOK\r\n")
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert false
    }
    Oversize(n) => {
      assert n == 70u16
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert console.served() == 78u32 // 8 字节头（"+IPD,70:"）+ 70 字节载荷，全部读掉（不失步）
  match esp.read_line(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 0u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.read_line(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert state.line[0] == 79u8 // 'O'
  assert console.served() == 84u32 // 78 + 2(空行) + 4("OK\r\n")
}

test "超长响应行（> 95 字节无 LF）→ TooLong，已读字节计入 served" {
  bind console = FakeUart(rx = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA")
  let t0: u32 = now()
  match esp.read_line(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert true
    }
  }
  // 触发 TooLong 的那个字节也已经读走：95 字节填满 + 第 96 个触发判定
  assert console.served() == 96u32
  assert console.rx_len() == 24u16
}

test "超时路径 ①：期限到点（now() 已过 timeout_ms）→ Timeout，一个字节都不吃" {
  bind console = FakeUart()
  let t0: u32 = now()
  step(100ms)
  match esp.read_line(console, inout state.line, t0, 50u32, 512u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert true
    }
    TooLong => {
      assert false
    }
  }
  assert console.served() == 0u32
}

test "超时路径 ②：只有半个行（没有 LF）→ Timeout，已吃的字节可核对" {
  bind console = FakeUart(rx = "OK")
  let t0: u32 = now()
  match esp.read_line(console, inout state.line, t0, 0u32, 8u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert true
    }
    TooLong => {
      assert false
    }
  }
  assert console.served() == 2u32
}

test "CWJAP 失败：+CWJAP:2 + ERROR → Rejected(2)（错误码显式带出来）" {
  bind console = FakeUart(rx = "AT+CWJAP=\"ap\",\"pw\"\r\n+CWJAP:2\r\nERROR\r\n")
  let t0: u32 = now()
  match esp.at_join_ap(console, "ap", 2u16, "pw", 2u16, inout state.line, t0, 0u32, 512u16) {
    Joined(n) => {
      assert false
    }
    Rejected(code) => {
      assert code == 2u8
    }
    JoinFailed => {
      assert false
    }
    JoinBusy => {
      assert false
    }
    JoinTimeout => {
      assert false
    }
    JoinTooLong => {
      assert false
    }
  }
  assert console.bytes() == 20u32
  assert console.served() == 37u32
}

test "CIPSEND busy：提示符没等到就**不发数据**（发送字节数不变）" {
  bind console = FakeUart(rx = "AT+CIPSEND=4\r\nbusy p...\r\n")
  let t0: u32 = now()
  match esp.at_send(console, "hi\0\0", 4u16, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert false
    }
    Busy => {
      assert true
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert console.bytes() == 14u32 // 只有 "AT+CIPSEND=4\r\n"，4 字节载荷没发
}

test "CIPSEND 后 SEND FAIL → Failed（数据确实发出去了：14+4 字节）" {
  bind console = FakeUart(rx = "AT+CIPSEND=4\r\nOK\r\n> \r\nSEND FAIL\r\n")
  let t0: u32 = now()
  match esp.at_send(console, "hi", 4u16, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert false
    }
    Failed => {
      assert true
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert console.bytes() == 18u32
}

test "被动模式：CIPRECVMODE=1 → OK、+IPD,5 提示、CIPRECVDATA 取回 5 字节" {
  bind console = FakeUart(rx = "AT+CIPRECVMODE=1\r\n\r\nOK\r\n+IPD,5\r\n+CIPRECVDATA:5,hello\r\n\r\nOK\r\n")
  let t0: u32 = now()
  match esp.at_set_recv_mode(console, esp.RECV_PASSIVE, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  // 被动模式的提示是一行 "+IPD,5"（没有 ':'、没有数据）
  match esp.read_line(console, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 6u16
      assert esp.ipd_pending_len(state.line, n, esp.MUX_SINGLE) == 5u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  match esp.at_recv_data(console, 5u16, inout state.line, inout state.payload, t0, 0u32, 512u16) {
    RecvData(n) => {
      assert n == 5u16
    }
    RecvLine(n) => {
      assert false
    }
    RecvFailed => {
      assert false
    }
    RecvBusy => {
      assert false
    }
    RecvTimeout => {
      assert false
    }
    RecvTooLong => {
      assert false
    }
  }
  assert state.payload[0] == 104u8 // 'h'
  assert state.payload[4] == 111u8 // 'o'
  assert console.rx_len() == 6u16 // 尾随 "\r\nOK\r\n" 还没读
}

test "read_ipd 遇到 ERROR / busy / CLOSED：结论各自点名，不混" {
  bind console = FakeUart(rx = "ERROR\r\n")
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert false
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert true
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  console.feed("busy p...\r\n")
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert false
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert false
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert true
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  console.feed("CLOSED\r\n")
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 0u32, 512u16) {
    Frame(n) => {
      assert false
    }
    Oversize(n) => {
      assert false
    }
    IpdLine(n) => {
      assert false
    }
    IpdClosed => {
      assert true
    }
    IpdFailed => {
      assert false
    }
    IpdBusy => {
      assert false
    }
    BadFrame => {
      assert false
    }
    IpdTimeout => {
      assert false
    }
  }
  assert console.served() == 26u32
}

test "自定义命令（AT+CIFSR 之类）：at_custom 走同一套收发" {
  bind console = FakeUart(rx = "AT+CIFSR\r\n\r\n192.168.4.1\r\nOK\r\n")
  let t0: u32 = now()
  // 命令直接写成字符串字面量（`str` 零拷贝传给收 `esp.Buf` 的位置）
  match esp.at_custom(console, "AT+CIFSR", 8u16, inout state.line, t0, 0u32, 512u16) {
    Done(n) => {
      assert n == 2u16
    }
    Failed => {
      assert false
    }
    Busy => {
      assert false
    }
    Timeout => {
      assert false
    }
    TooLong => {
      assert false
    }
  }
  assert console.bytes() == 10u32
  assert console.served() == 29u32
}
```


## gps-uart

examples/gps-uart —— GNSS 模块（NEO-6M / ATGM336H）的 UART 用法示例。

这个示例只做两件事，都是"接线后第一次上电"就要用到的：
① `every 10ms` 把串口里**已经到达的字节**吃掉（有界：一次最多 96 字节 = 9600 波特下
100ms 的量，没数据就立刻返回 —— 不会占住周期任务），逐字节喂给 `zhul/gps`；
② `every 1s` 判一次"最近一次有效定位还新鲜吗"，把状态与坐标抄进自己的 `state`
（真机上还可以顺手点灯/上报；本示例不猜板级外设）。

为什么不在任务里死等一整句：NMEA 一句 70 多字节、9600 波特下要 70+ ms，阻塞等会把
周期任务拖垮；而 `feed` 是**逐字节状态机**，收到多少喂多少即可。

运行（宿主档，脚本化串口回放，不需要模块、不需要天线）：
zl test examples/gps-uart/src/main.zl
真机档（stm32f103c8t6，出 ELF）：
zl build --target thumbv7m-none-eabi examples/gps-uart/src/main.zl

接线（模块侧引脚由板级包声明，本示例只认一个 `Uart` 句柄）：
· 模块 TX → PA10（MCU 的 RX）、模块 RX ← PA9（MCU 的 TX）—— **交叉接**；
· 模块默认 **9600 8N1**（ATGM336H 模块手册 p.5 "波特率默认是 9600"；NEO-6M 出厂默认
同为 9600，见 packages/driver/zhul/gps/SOURCE）。
**未验证**：真模块、真天线、真天空 —— 全部断言都在宿主档用回放数据跑（见 README）。


源码：`examples/gps-uart/src/main.zl`


```zl
// examples/gps-uart —— GNSS 模块（NEO-6M / ATGM336H）的 UART 用法示例。
//
// 这个示例只做两件事，都是"接线后第一次上电"就要用到的：
//   ① `every 10ms` 把串口里**已经到达的字节**吃掉（有界：一次最多 96 字节 = 9600 波特下
//      100ms 的量，没数据就立刻返回 —— 不会占住周期任务），逐字节喂给 `zhul/gps`；
//   ② `every 1s` 判一次"最近一次有效定位还新鲜吗"，把状态与坐标抄进自己的 `state`
//      （真机上还可以顺手点灯/上报；本示例不猜板级外设）。
//
// 为什么不在任务里死等一整句：NMEA 一句 70 多字节、9600 波特下要 70+ ms，阻塞等会把
// 周期任务拖垮；而 `feed` 是**逐字节状态机**，收到多少喂多少即可。
//
// 运行（宿主档，脚本化串口回放，不需要模块、不需要天线）：
//   zl test examples/gps-uart/src/main.zl
// 真机档（stm32f103c8t6，出 ELF）：
//   zl build --target thumbv7m-none-eabi examples/gps-uart/src/main.zl
//
// 接线（模块侧引脚由板级包声明，本示例只认一个 `Uart` 句柄）：
//   · 模块 TX → PA10（MCU 的 RX）、模块 RX ← PA9（MCU 的 TX）—— **交叉接**；
//   · 模块默认 **9600 8N1**（ATGM336H 模块手册 p.5 "波特率默认是 9600"；NEO-6M 出厂默认
//     同为 9600，见 packages/driver/zhul/gps/SOURCE）。
// **未验证**：真模块、真天线、真天空 —— 全部断言都在宿主档用回放数据跑（见 README）。

import "st/stm32f103c8t6" as chip
import "zhul/gps" as gps

// 模块的串口：9600 8N1（模块出厂默认）
periph console: Uart(baud = 9_600) on chip.pa9

state Nav = {
  // 句子缓冲 + 驱动状态（都由应用持有；包内不能声明 state，见 gps 的文件头）
  line: gps.Line = 0
  st: gps.St = 0
  // 抄出来的"最近一次有效定位"
  status: u8 = 0u8
  lat_e7: i32 = 0i32
  lon_e7: i32 = 0i32
  alt_cm: i32 = 0i32
  sats: u8 = 0u8
  year: u16 = 0u16
  month: u8 = 0u8
  day: u8 = 0u8
  speed_kn_c: u16 = 0u16
  course_cdeg: u16 = 0u16
  // 计数（真机上可以上报）
  fresh: u16 = 0u16
  stale: u16 = 0u16
  msgs: u16 = 0u16
  bad: u16 = 0u16
  ignored: u16 = 0u16
}

/// 超时窗：**2 秒**没更新就算过期（NEO-6M/ATGM336H 出厂都是每秒一帧，2 秒 = 连丢两帧，
/// 足够判"天线被挡/模块掉线"，又不会因为一帧抖动误报）。
const FIX_TIMEOUT_MS: u32 = 2_000u32

/// 一次最多吃多少字节（有界：没数据就返回；有数据也要让出 CPU）。
const PUMP_MAX: u16 = 96u16

// 回放样本：一段真实抓下来的混合流（中科微 ATGM336H-5N 模块手册 p.6 的原文五条，
// 每条校验和都不一样）。声明成 `const u8[N]` 之后**同一串字节只写一份**：
// `FakeUart(rx = …)` 与 `console.feed(…)` 都直接引用它（包内/本文件都可以）。
const STREAM: u8[261] = [36u8, 71u8, 78u8, 71u8, 71u8, 65u8, 44u8, 48u8, 56u8, 52u8, 56u8, 53u8, 50u8, 46u8, 48u8, 48u8, 48u8, 44u8, 50u8, 50u8, 51u8, 54u8, 46u8, 57u8, 52u8, 53u8, 51u8, 44u8, 78u8, 44u8, 49u8, 49u8, 52u8, 48u8, 56u8, 46u8, 52u8, 55u8, 57u8, 48u8, 44u8, 69u8, 44u8, 49u8, 44u8, 48u8, 53u8, 44u8, 51u8, 46u8, 49u8, 44u8, 56u8, 57u8, 46u8, 55u8, 44u8, 77u8, 44u8, 48u8, 46u8, 48u8, 44u8, 77u8, 44u8, 44u8, 42u8, 52u8, 56u8, 13u8, 10u8, 36u8, 66u8, 68u8, 71u8, 83u8, 65u8, 44u8, 65u8, 44u8, 51u8, 44u8, 48u8, 54u8, 44u8, 48u8, 55u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 54u8, 46u8, 51u8, 44u8, 51u8, 46u8, 49u8, 44u8, 53u8, 46u8, 52u8, 42u8, 50u8, 52u8, 13u8, 10u8, 36u8, 66u8, 68u8, 71u8, 83u8, 86u8, 44u8, 49u8, 44u8, 49u8, 44u8, 48u8, 50u8, 44u8, 48u8, 54u8, 44u8, 54u8, 56u8, 44u8, 48u8, 53u8, 53u8, 44u8, 50u8, 55u8, 44u8, 48u8, 55u8, 44u8, 56u8, 50u8, 44u8, 50u8, 49u8, 49u8, 44u8, 51u8, 49u8, 42u8, 54u8, 65u8, 13u8, 10u8, 36u8, 71u8, 78u8, 82u8, 77u8, 67u8, 44u8, 48u8, 56u8, 52u8, 56u8, 53u8, 50u8, 46u8, 48u8, 48u8, 48u8, 44u8, 65u8, 44u8, 50u8, 50u8, 51u8, 54u8, 46u8, 57u8, 52u8, 53u8, 51u8, 44u8, 78u8, 44u8, 49u8, 49u8, 52u8, 48u8, 56u8, 46u8, 52u8, 55u8, 57u8, 48u8, 44u8, 69u8, 44u8, 48u8, 46u8, 53u8, 51u8, 44u8, 50u8, 57u8, 50u8, 46u8, 52u8, 52u8, 44u8, 49u8, 52u8, 49u8, 50u8, 49u8, 54u8, 44u8, 44u8, 44u8, 65u8, 42u8, 55u8, 53u8, 13u8, 10u8, 36u8, 71u8, 80u8, 84u8, 88u8, 84u8, 44u8, 48u8, 49u8, 44u8, 48u8, 49u8, 44u8, 48u8, 49u8, 44u8, 65u8, 78u8, 84u8, 69u8, 78u8, 78u8, 65u8, 32u8, 79u8, 75u8, 42u8, 51u8, 53u8, 13u8, 10u8]
const S_GGA: u8[71] = [36u8, 71u8, 78u8, 71u8, 71u8, 65u8, 44u8, 48u8, 56u8, 52u8, 56u8, 53u8, 50u8, 46u8, 48u8, 48u8, 48u8, 44u8, 50u8, 50u8, 51u8, 54u8, 46u8, 57u8, 52u8, 53u8, 51u8, 44u8, 78u8, 44u8, 49u8, 49u8, 52u8, 48u8, 56u8, 46u8, 52u8, 55u8, 57u8, 48u8, 44u8, 69u8, 44u8, 49u8, 44u8, 48u8, 53u8, 44u8, 51u8, 46u8, 49u8, 44u8, 56u8, 57u8, 46u8, 55u8, 44u8, 77u8, 44u8, 48u8, 46u8, 48u8, 44u8, 77u8, 44u8, 44u8, 42u8, 52u8, 56u8, 13u8, 10u8]
const S_GSA: u8[43] = [36u8, 66u8, 68u8, 71u8, 83u8, 65u8, 44u8, 65u8, 44u8, 51u8, 44u8, 48u8, 54u8, 44u8, 48u8, 55u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 44u8, 54u8, 46u8, 51u8, 44u8, 51u8, 46u8, 49u8, 44u8, 53u8, 46u8, 52u8, 42u8, 50u8, 52u8, 13u8, 10u8]
const S_GSV: u8[44] = [36u8, 66u8, 68u8, 71u8, 83u8, 86u8, 44u8, 49u8, 44u8, 49u8, 44u8, 48u8, 50u8, 44u8, 48u8, 54u8, 44u8, 54u8, 56u8, 44u8, 48u8, 53u8, 53u8, 44u8, 50u8, 55u8, 44u8, 48u8, 55u8, 44u8, 56u8, 50u8, 44u8, 50u8, 49u8, 49u8, 44u8, 51u8, 49u8, 42u8, 54u8, 65u8, 13u8, 10u8]
const S_RMC: u8[72] = [36u8, 71u8, 78u8, 82u8, 77u8, 67u8, 44u8, 48u8, 56u8, 52u8, 56u8, 53u8, 50u8, 46u8, 48u8, 48u8, 48u8, 44u8, 65u8, 44u8, 50u8, 50u8, 51u8, 54u8, 46u8, 57u8, 52u8, 53u8, 51u8, 44u8, 78u8, 44u8, 49u8, 49u8, 52u8, 48u8, 56u8, 46u8, 52u8, 55u8, 57u8, 48u8, 44u8, 69u8, 44u8, 48u8, 46u8, 53u8, 51u8, 44u8, 50u8, 57u8, 50u8, 46u8, 52u8, 52u8, 44u8, 49u8, 52u8, 49u8, 50u8, 49u8, 54u8, 44u8, 44u8, 44u8, 65u8, 42u8, 55u8, 53u8, 13u8, 10u8]
const S_TXT: u8[31] = [36u8, 71u8, 80u8, 84u8, 88u8, 84u8, 44u8, 48u8, 49u8, 44u8, 48u8, 49u8, 44u8, 48u8, 49u8, 44u8, 65u8, 78u8, 84u8, 69u8, 78u8, 78u8, 65u8, 32u8, 79u8, 75u8, 42u8, 51u8, 53u8, 13u8, 10u8]

/// 把串口里**已经到达**的字节全部喂给驱动（有界轮询，不阻塞）。
fn pump() {
  // `for` 的上界是常量 ⇒ 周期任务的有界约束（E9207）成立；没数据就 `break`
  for i in 0u16..PUMP_MAX {
    match console.read() {
      Empty => { break }
      b => {
        gps.feed(inout state.line, inout state.st, b, now())
      }
    }
  }
}

/// 判一次新鲜度并把结果抄进 `state`（**过期时坐标被清零** —— 不静默沿用旧值）。
fn update() {
  let p: gps.Position = gps.position(inout state.st, now(), FIX_TIMEOUT_MS)
  state.status = p.status
  state.msgs = gps.msgs(inout state.st)
  state.bad = gps.bad(inout state.st)
  state.ignored = gps.ignored(inout state.st)
  if p.status == gps.POS_VALID {
    state.lat_e7 = p.fix.lat_e7
    state.lon_e7 = p.fix.lon_e7
    state.alt_cm = p.fix.alt_cm
    state.sats = p.fix.sats
    state.year = p.fix.year
    state.month = p.fix.month
    state.day = p.fix.day
    state.speed_kn_c = p.fix.speed_kn_c
    state.course_cdeg = p.fix.course_cdeg
    state.fresh = state.fresh +% 1u16
  } else {
    // 没有有效定位 / 已经过期：坐标**清零**，调用方不会看到"上次的坐标"
    state.lat_e7 = 0i32
    state.lon_e7 = 0i32
    state.alt_cm = 0i32
    state.sats = 0u8
    if p.status == gps.POS_STALE {
      state.stale = state.stale +% 1u16
    }
  }
}

/// 把串口**读到空**为止（只在测试/一次性初始化里用：4 次 × 96 字节 = 384 字节，
/// 足够装下示例里 261 字节的混合流；真实固件里用 `every 10ms { pump() }` 慢慢吃）。
fn drain() {
  for k in 0u16..4u16 {
    pump()
  }
}

// 收字节：10ms 一次，够 9600 波特下每秒 ~96 字节（一帧 70 字节完全跟得上）
every 10ms {
  pump()
}

// 判新鲜度：1 秒一次（与模块的出帧率同量级）
every 1s {
  update()
}

// ════════════════════════════════════════════════════════════════════════════
// 宿主档断言（`zl test examples/gps-uart/src/main.zl`）：**不需要模块**
//
// 回放数据是**一段真实抓下来的混合流**（中科微 ATGM336H-5N 模块手册 p.6 的原文，
// 每条的校验和都不一样）：
//   $GNGGA…（GPS+北斗组合定位）  $BDGSA…（北斗 DOP）  $BDGSV…（北斗可见星）
//   $GNRMC…（组合最简定位）      $GPTXT…（未知句子 ⇒ 要**忽略**，不是错）
//
// 样本在文件开头声明成 `const u8[N]`（`STREAM` 一整条流 + 五条逐句切片），
// 两个使用点都直接引用：`FakeUart(rx = STREAM)` 与 `console.feed(S_GGA)`。
// 本轮修掉的那个缺陷正是这里：`const` 数组作注入实参时**静默按 0 长度**处理
// （一个字节都收不到、`served()` 恒 0、且没有诊断），所以以前只能把字节抄两遍。
// ════════════════════════════════════════════════════════════════════════════

test "FakeUart 回放（一次给整条流）：GPS 与北斗混在一条流里也能定位" {
  bind console = FakeUart(rx = STREAM)
  // 注入的**长度**来自常量本身（不是猜的 0）：先钉住它
  assert console.rx_len() == 261u16
  gps.reset(inout state.st)
  drain()
  // 逐字节对账：常量数组真的把**全部 261 字节**交给了程序（不是"0 长度也算过"）
  assert console.served() == 261u32
  assert console.rx_len() == 0u16
  update()
  assert state.status == gps.POS_VALID
  assert state.lat_e7 == 226_157_550i32      // 22.6157550（$GNGGA 那条）
  assert state.lon_e7 == 1_141_413_167i32    // 114.1413167
  assert state.alt_cm == 8_970i32            // 89.7 m
  assert state.sats == 5u8
  assert state.year == 2016u16
  assert state.month == 12u8
  assert state.day == 14u8
  assert state.speed_kn_c == 53u16           // 0.53 kn
  assert state.course_cdeg == 29_244u16      // 292.44°
  // 五条里四条被处理（GGA/GSA/GSV/RMC），未知的 $GPTXT 只计入 ignored
  assert state.msgs == 4u16
  assert state.ignored == 1u16
  assert state.bad == 0u16
}

test "分片注入（每句一次 console.feed）⇒ 与整条流一次给完全相同" {
  // 与上一条同一串字节，但**分五次**（模拟模块一句一句地到）。断言是"逐字段相同"。
  bind console = FakeUart()
  gps.reset(inout state.st)
  console.feed(S_GGA)
  console.feed(S_GSA)
  console.feed(S_GSV)
  console.feed(S_RMC)
  console.feed(S_TXT)
  drain()
  update()
  assert state.status == gps.POS_VALID
  assert state.lat_e7 == 226_157_550i32
  assert state.lon_e7 == 1_141_413_167i32
  assert state.alt_cm == 8_970i32
  assert state.sats == 5u8
  assert state.year == 2016u16
  assert state.day == 14u8
  assert state.speed_kn_c == 53u16
  assert state.course_cdeg == 29_244u16
  assert state.msgs == 4u16
  assert state.ignored == 1u16
  assert state.bad == 0u16
}

test "超时未更新：虚拟时间推进 3 秒 ⇒ POS_STALE，坐标被清零、stale 计数加一" {
  bind console = FakeUart(rx = STREAM)
  gps.reset(inout state.st)
  drain()
  update()
  assert state.status == gps.POS_VALID
  assert state.lat_e7 == 226_157_550i32
  let before: u16 = state.stale
  // 虚拟时间推进 3 秒（超时窗 2 秒）：每 10ms / 1s 的任务都会真的跑到
  step(3_000ms)
  assert state.status == gps.POS_STALE
  assert state.lat_e7 == 0i32          // ← 旧坐标不递出去
  assert state.lon_e7 == 0i32
  assert state.alt_cm == 0i32
  assert state.stale == before +% 1u16
}

test "还没收到任何定位：POS_NO_FIX（不是「沿用旧值」）" {
  bind console = FakeUart()
  gps.reset(inout state.st)
  // 注：`state` 在测试之间是保留的（所以只断言"没有新定位进来"，不断言绝对值）
  let before: u16 = state.fresh
  drain()
  update()
  assert state.status == gps.POS_NO_FIX
  assert state.lat_e7 == 0i32
  assert state.lon_e7 == 0i32
  assert state.fresh == before
  assert gps.has_fix(inout state.st) == false
}
```


## hc-sr04-read

examples/hc-sr04-read —— elecfreaks/hc_sr04 的最小示例（HC-SR04，TRIG=PA1，ECHO=PA6）。

接线（HC-SR04 模块）：
· VCC → 5V（模块要 5V 供电；Rapid p.1 表 Working Voltage DC 5V）
· TRIG → PA1（Gpio.Output）
· ECHO → PA6（Timer.Capture；PA6 有该能力）
· GND → GND（两份手册都提醒先接 GND 再上 VCC）
⚠️ ECHO 是 5V 输出、F103 是 3.3V 逻辑：真板上**建议分压/电平转换**，
本示例不处理电气（未验证）。

协议：触发高 10µs → ECHO 高电平宽度 µs ÷ 58 = cm，本驱动输出毫米整数。
无回波时模块给 38ms 高电平 ⇒ `NO_ECHO`；量程 2–400cm ⇒ 超了是 `OUT_OF_RANGE`。
手册建议测量周期 ≥60ms，所以 `every 100ms`。

**未验证**：真器件 / 真板（本机没有 HC-SR04，也没有逻辑分析仪）。宿主档 7 个测试用
假微秒时钟 + 假波形回放断言触发与回波宽度；真机档只证明能编进固件。


源码：`examples/hc-sr04-read/src/main.zl`


```zl
// examples/hc-sr04-read —— elecfreaks/hc_sr04 的最小示例（HC-SR04，TRIG=PA1，ECHO=PA6）。
//
// 接线（HC-SR04 模块）：
//   · VCC → 5V（模块要 5V 供电；Rapid p.1 表 Working Voltage DC 5V）
//   · TRIG → PA1（Gpio.Output）
//   · ECHO → PA6（Timer.Capture；PA6 有该能力）
//   · GND → GND（两份手册都提醒先接 GND 再上 VCC）
//   ⚠️ ECHO 是 5V 输出、F103 是 3.3V 逻辑：真板上**建议分压/电平转换**，
//      本示例不处理电气（未验证）。
//
// 协议：触发高 10µs → ECHO 高电平宽度 µs ÷ 58 = cm，本驱动输出毫米整数。
// 无回波时模块给 38ms 高电平 ⇒ `NO_ECHO`；量程 2–400cm ⇒ 超了是 `OUT_OF_RANGE`。
// 手册建议测量周期 ≥60ms，所以 `every 100ms`。
//
// **未验证**：真器件 / 真板（本机没有 HC-SR04，也没有逻辑分析仪）。宿主档 7 个测试用
// 假微秒时钟 + 假波形回放断言触发与回波宽度；真机档只证明能编进固件。
import "st/stm32f103c8t6" as chip
import "elecfreaks/hc_sr04" as sonar

periph trig: Gpio.Output on chip.pa1
periph echo: Timer.Capture on chip.pa6

state S = {
  // 驱动状态仓（u32[2]：超时配置 / 最近宽度；包静态 RAM 0）
  st: sonar.St = 0
  // 毫米整数（成功才写）
  mm: sonar.Out = [0u16]
  // 最近一次具名状态与三个计数
  last: u8 = 0
  ok: u16 = 0
  no_echo: u16 = 0
  out_of_range: u16 = 0
}

every 100ms {
  let rc: u8 = sonar.read(trig, echo, inout state.st, inout state.mm)
  state.last = rc
  if rc == sonar.OK {
    state.ok = state.ok +% 1u16
  } else if rc == sonar.NO_ECHO {
    state.no_echo = state.no_echo +% 1u16
  } else if rc == sonar.OUT_OF_RANGE {
    state.out_of_range = state.out_of_range +% 1u16
  }
}
```


## ieee802154-tx-c6

ESP32-C6 真机：**IEEE 802.15.4 发一帧广播** —— Zigbee / Thread 的无线电底座。

这条示例要证明的是**最底下那一层**：
① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把两份归档链进固件
（`libieee802154.a` = 802.15.4 驱动本体；`libbtbb.a` = BT 基带，
因为 `esp_ieee802154_enable()` 里要调 `bt_bb_set_zb_tx_on_delay`）；
② 语言层的 `Ieee802154.tx_broadcast` 真的发出来（模板 → 芯片包 `ieee802154.c` 的
`zl_ieee802154_tx_broadcast`），组出来的是一帧**合法的 802.15.4 数据帧**：
PAN ID 压缩、短地址、目标 `0xFFFF` 广播、FCS 由硬件算；
③ 芯片回报 **TX 完成中断**，串口打印 `TX done` 与那 10 字节 MHR。

## 验证到哪一步（**如实**）

`TX done` 证明：帧被射频完整发完了。它**不**证明"有人收到" —— 本机只有一块 C6，
802.15.4 也不支持同芯片自发自收（收发共用一条射频链，没有 loopback 模式）。
要证明互收，需要第二块 C6（或一个 802.15.4 sniffer）—— 那是下一轮的事。

## 为什么每帧都打日志，而不是打一次就停

一次 `tx_done` 可能是巧合（比如中断在别处被触发）。每秒发一帧、每帧都打一行，
连续多行 `TX done` + 递增的序号才是"这条链在稳定工作"的证据。


源码：`examples/ieee802154-tx-c6/src/main.zl`


```zl
// ESP32-C6 真机：**IEEE 802.15.4 发一帧广播** —— Zigbee / Thread 的无线电底座。
//
// 这条示例要证明的是**最底下那一层**：
//   ① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把两份归档链进固件
//      （`libieee802154.a` = 802.15.4 驱动本体；`libbtbb.a` = BT 基带，
//      因为 `esp_ieee802154_enable()` 里要调 `bt_bb_set_zb_tx_on_delay`）；
//   ② 语言层的 `Ieee802154.tx_broadcast` 真的发出来（模板 → 芯片包 `ieee802154.c` 的
//      `zl_ieee802154_tx_broadcast`），组出来的是一帧**合法的 802.15.4 数据帧**：
//      PAN ID 压缩、短地址、目标 `0xFFFF` 广播、FCS 由硬件算；
//   ③ 芯片回报 **TX 完成中断**，串口打印 `TX done` 与那 10 字节 MHR。
//
// ## 验证到哪一步（**如实**）
//
// `TX done` 证明：帧被射频完整发完了。它**不**证明"有人收到" —— 本机只有一块 C6，
// 802.15.4 也不支持同芯片自发自收（收发共用一条射频链，没有 loopback 模式）。
// 要证明互收，需要第二块 C6（或一个 802.15.4 sniffer）—— 那是下一轮的事。
//
// ## 为什么每帧都打日志，而不是打一次就停
//
// 一次 `tx_done` 可能是巧合（比如中断在别处被触发）。每秒发一帧、每帧都打一行，
// 连续多行 `TX done` + 递增的序号才是"这条链在稳定工作"的证据。
import "espressif/esp32c6" as chip

// 802.15.4 射频是单实例硬件 ⇒ `periph` **不写 `on`**（不是一根脚）。
periph radio: Ieee802154

state S = {
  // 最近一帧的具名状态码：0 = 已发出并等到 TX 完成中断。
  rc: u32 = 0,
  // 射频当前信道（11..26；第一次发之前是 0 —— 射频还没开）。
  ch: u32 = 0,
  // 已经发出去的帧数。
  n: u32 = 0
}

fn main() {
  // ① 先读一次信道：射频还没开 ⇒ 0。发过第一帧之后再读就是 15（芯片包 `ieee802154.c`
  //    里设的，与 vendor sdkconfig 的 `CONFIG_OPENTHREAD_NETWORK_CHANNEL` 一致）。
  state.ch = radio.channel()
  // ② 每秒发一帧广播，载荷是 12 字节的 ASCII（MAC 载荷，FCS 由硬件加）。
  loop {
    state.rc = radio.tx_broadcast("ZL-C6-802154")
    state.n = state.n +% 1u32
    state.ch = radio.channel()
    busy_wait_us(1_000_000u32)
  }
}
```


## lora-sx1278

examples/lora-sx1278 —— SX1278（安信可 Ra-01 / Ra-02）的 LoRa 用法示例。

这个示例做三件"接上线第一次上电"就要用到的事：
① 一次性初始化：复位 → LoRa Sleep → 读版本 → 配频率/功率/带宽/SF/CR/前导码；
② `every 2s` 发一包 4 字节（magic、序号、序号取反、0x00 填充）；
③ `every 200ms` 用 RXSINGLE 收一包（有界轮询；没包就是具名 RxTimeout，不算错）。

接线（引脚号来自 Ra-01/Ra-02 模块手册 p.4 的接口定义）：
· 模块 3.3V(3) → 3.3V（模块手册 p.7：供电电流要 >250 mA，别用 3.3V 小电流 LDO 硬扛）
· 模块 GND(2/9/16) → GND
· 模块 SCK(12)  → PA5  （SPI1_SCK）
· 模块 MISO(13) → PA6  （SPI1_MISO）
· 模块 MOSI(14) → PA7  （SPI1_MOSI）
· 模块 NSS(15)  → PB12 （普通输出脚做片选）
· 模块 RESET(4) → PB13 （普通输出脚；本驱动会拉低 100µs、释放后等 5ms）
· 模块 DIO0(5)  → 可选。本驱动**不用** DIO0（它轮询 RegIrqFlags），想用中断就接；
init 后 DIO0 映射为 RxDone，send 时会改成 TxDone（Table 18 p.46）。

SPI 频率为什么是 **9 MHz**：
· 芯片上限：`FSCK ≤ 10 MHz`（SX1276/77/78/79 数据手册 Table 11，p.22）；
· F103 的实际分频：SPI1 在 APB2（72 MHz），`SCLK = fPCLK / 2^(BR+1)`，BR ∈ 0..7
（RM0008 第 28 章 SPI_CR1 的 BR[5:3]；实现见芯片包 `drivers.h` 的
`zl_f1_spi_br`）。要求 10 MHz 时 BR=2 ⇒ **9 MHz**（BR=1 是 18 MHz，超手册）；
声明 9 MHz 时同样是 BR=2 ⇒ **9 MHz**。所以 9 MHz 是这颗芯片在这块板上
**能给出的、不超过手册上限的最高档**（不是"10 MHz 的近似"）。
证据：`crates/zl/tests/driver_lora.rs` 会把 `drivers.h` 编成宿主程序，断言
`zl_f1_spi_br(72 MHz, 10 MHz) = 2`、实际 SCLK = 9 MHz；`--emit-c` 里也能看到
`9000000u`。

频段：芯片 SX1278 是 137..525 MHz（数据手册 p.1）；Ra-01/Ra-02 模块是 410..525 MHz
（模块手册 p.3 Table 1）、工作频率 433 MHz（p.7）。示例用 **433.920 MHz**（在两者内；
`lora.validate` 按**芯片**判 137..525，模块频段另用 `sx127x.ra01_band_ok` 判）。

**未验证**：真模块、真天线、空中收发 —— 全部断言都在宿主档用 FakeSpi/FakeGpio 跑。


源码：`examples/lora-sx1278/src/main.zl`


```zl
// examples/lora-sx1278 —— SX1278（安信可 Ra-01 / Ra-02）的 LoRa 用法示例。
//
// 这个示例做三件"接上线第一次上电"就要用到的事：
//   ① 一次性初始化：复位 → LoRa Sleep → 读版本 → 配频率/功率/带宽/SF/CR/前导码；
//   ② `every 2s` 发一包 4 字节（magic、序号、序号取反、0x00 填充）；
//   ③ `every 200ms` 用 RXSINGLE 收一包（有界轮询；没包就是具名 RxTimeout，不算错）。
//
// 接线（引脚号来自 Ra-01/Ra-02 模块手册 p.4 的接口定义）：
//   · 模块 3.3V(3) → 3.3V（模块手册 p.7：供电电流要 >250 mA，别用 3.3V 小电流 LDO 硬扛）
//   · 模块 GND(2/9/16) → GND
//   · 模块 SCK(12)  → PA5  （SPI1_SCK）
//   · 模块 MISO(13) → PA6  （SPI1_MISO）
//   · 模块 MOSI(14) → PA7  （SPI1_MOSI）
//   · 模块 NSS(15)  → PB12 （普通输出脚做片选）
//   · 模块 RESET(4) → PB13 （普通输出脚；本驱动会拉低 100µs、释放后等 5ms）
//   · 模块 DIO0(5)  → 可选。本驱动**不用** DIO0（它轮询 RegIrqFlags），想用中断就接；
//                     init 后 DIO0 映射为 RxDone，send 时会改成 TxDone（Table 18 p.46）。
//
// SPI 频率为什么是 **9 MHz**：
//   · 芯片上限：`FSCK ≤ 10 MHz`（SX1276/77/78/79 数据手册 Table 11，p.22）；
//   · F103 的实际分频：SPI1 在 APB2（72 MHz），`SCLK = fPCLK / 2^(BR+1)`，BR ∈ 0..7
//     （RM0008 第 28 章 SPI_CR1 的 BR[5:3]；实现见芯片包 `drivers.h` 的
//     `zl_f1_spi_br`）。要求 10 MHz 时 BR=2 ⇒ **9 MHz**（BR=1 是 18 MHz，超手册）；
//     声明 9 MHz 时同样是 BR=2 ⇒ **9 MHz**。所以 9 MHz 是这颗芯片在这块板上
//     **能给出的、不超过手册上限的最高档**（不是"10 MHz 的近似"）。
//   证据：`crates/zl/tests/driver_lora.rs` 会把 `drivers.h` 编成宿主程序，断言
//   `zl_f1_spi_br(72 MHz, 10 MHz) = 2`、实际 SCLK = 9 MHz；`--emit-c` 里也能看到
//   `9000000u`。
//
// 频段：芯片 SX1278 是 137..525 MHz（数据手册 p.1）；Ra-01/Ra-02 模块是 410..525 MHz
// （模块手册 p.3 Table 1）、工作频率 433 MHz（p.7）。示例用 **433.920 MHz**（在两者内；
// `lora.validate` 按**芯片**判 137..525，模块频段另用 `sx127x.ra01_band_ok` 判）。
//
// **未验证**：真模块、真天线、空中收发 —— 全部断言都在宿主档用 FakeSpi/FakeGpio 跑。

import "st/stm32f103c8t6" as chip
import "zhul/sx1278" as lora
import "zhul/sx127x" as x

// 引脚直接绑到芯片包（PA5=SCK / PB12=NSS / PB13=RESET）。这三个脚都在芯片包的
// `[pin.*]` 表里；PA4/PA3 **不在**（`packages/chip/st/stm32f103c8t6/chip.toml`
// 只生成了 17 个脚），写 `on chip.pa4` 会被点名 `E2001 芯片包没有该引脚`。
periph bus: Spi.Master(mode = 0, hz = 9_000_000) on chip.pa5
// 片选：普通输出脚（语言层 Spi.Master 没有片选概念，见 w25q64 的同一段注释）
periph cs: Gpio.Output on chip.pb12
// 复位：普通输出脚
periph rst: Gpio.Output on chip.pb13

state Radio = {
  // 驱动状态仓（32 字节；状态由应用持有，包自身静态 RAM 0）
  st: lora.St = 0
  // 收发缓冲（各 255 字节 = FIFO 单包上限）
  tx: lora.Payload = 0
  rx: lora.Payload = 0
  // 自己维护的计数（真机上可以上报/点灯）
  seq: u8 = 0
  sent: u16 = 0
  got: u16 = 0
  crc_bad: u16 = 0
  tx_to: u16 = 0
  rx_to: u16 = 0
  // 最近一次的信号质量
  rssi_dbm: i16 = 0
  snr_cdb: i16 = 0
  // 最近一次初始化/收发的具名码
  status: u8 = 0
  ready: bool = false
}

/// 频率：433.920 MHz（在 SX1278 的 137..525 与 Ra-01 的 410..525 内）。
const FREQ_HZ: u32 = 433_920_000u32
/// 扩频因子 9：空中时间与灵敏度折中（SF12 更远但一包要 1+ 秒）。
const SF: u8 = 9u8
/// 带宽 125 kHz（Table 15 p.28；`x.BW_125K` = 1250，常量初始化只认字面量，
/// 所以这里写字面量，并在测试里断言它与 `x.BW_125K` 相等）。
const BW_X10: u16 = 1250u16
/// 编码率 4/5。
const CR: u8 = 5u8
/// PA_BOOST 17 dBm（2..17 常规档的最高）。
const POWER_DBM: u8 = 17u8
/// 前导码 8 符号（复位值；实际空中 = 8+4.25 符号）。
const PREAMBLE: u16 = 8u16
/// RXSINGLE 硬件超时 100 符号（复位值；SF9/125k 下约 410 ms）。
const SYMB_TIMEOUT: u16 = 100u16
/// TX 完成等待的轮询上界（**有界预算**，不是毫秒数）：SF9/125k、4 字节包约 100+ ms；
/// 每次轮询 = 1 次 2 字节 SPI 读 + 开销，10 万次足够覆盖（约 0.2~1 s，视主频/开销）。
const TX_LIMIT: u32 = 100_000u32
/// RX 完成等待的轮询上界：硬件 RxTimeout 会先到（100 符号 ≈ 410 ms），
/// 轮询上界只是"驱动这边的保险丝"。
const RX_LIMIT: u32 = 200_000u32
/// 示例发的包长（4 字节）。
const TX_BYTES: u16 = 4u16

/// 构造配置（非法值不会被夹取；`lora.validate`/`init` 会返回具名错误）。
fn make_cfg() -> lora.Cfg {
  lora.config(FREQ_HZ, SF, BW_X10, CR, POWER_DBM, PREAMBLE, SYMB_TIMEOUT)
}

/// 初始化一次（幂等：重复调用就是再复位一次）。返回具名码。
fn init_radio() -> u8 {
  let c: lora.Cfg = make_cfg()
  let rc: u8 = lora.init(bus, cs, rst, c, inout state.st)
  state.status = rc
  state.ready = rc == lora.OK
  rc
}

/// 发一包（4 字节：magic 0xC0、seq、seq 取反、0x00）。`limit` 是 TX 等待的有界预算。
fn send_ping(limit: u32) -> u8 {
  state.tx[0] = 0xC0u8
  state.tx[1] = state.seq
  state.tx[2] = 0xFFu8 xor state.seq
  state.tx[3] = 0x00u8
  let rc: u8 = lora.send(bus, cs, state.tx, TX_BYTES, inout state.st, limit)
  state.status = rc
  if rc == lora.OK {
    state.sent = state.sent +% 1u16
    state.seq = state.seq +% 1u8
  } else if rc == lora.ERR_TX_TIMEOUT {
    state.tx_to = state.tx_to +% 1u16
  } else {
  }
  rc
}

/// 收一包（RXSINGLE + 有界轮询）。没包/超时是具名 `ERR_RX_TIMEOUT`，不算错。
fn poll_rx(limit: u32) -> u8 {
  let rc: u8 = lora.recv(bus, cs, inout state.rx, inout state.st, limit)
  state.status = rc
  if rc == lora.OK {
    state.got = state.got +% 1u16
    state.rssi_dbm = lora.rssi(bus, cs, inout state.st)
    state.snr_cdb = lora.snr(bus, cs, inout state.st)
  } else if rc == lora.ERR_CRC {
    state.crc_bad = state.crc_bad +% 1u16
  } else if rc == lora.ERR_RX_TIMEOUT {
    state.rx_to = state.rx_to +% 1u16
  } else {
  }
  rc
}

/// 清一次应用计数（测试用；驱动状态仓也一起清）。
fn reset_radio() {
  lora.reset(inout state.st)
  state.seq = 0u8
  state.sent = 0u16
  state.got = 0u16
  state.crc_bad = 0u16
  state.tx_to = 0u16
  state.rx_to = 0u16
  state.rssi_dbm = 0i16
  state.snr_cdb = 0i16
  state.status = 0u8
  state.ready = false
}

// 上电后 100ms 初始化一次（`after` 是一次性任务）
after 100ms {
  let rc: u8 = init_radio()
}

// 每 2 秒发一包（SF9/125k 下 4 字节包的空中时间约 100+ ms，2 秒足够让出 CPU）
every 2s {
  if state.ready {
    let rc: u8 = send_ping(TX_LIMIT)
  } else {
  }
}

// 每 200ms 收一次（RXSINGLE 的硬件超时约 410 ms；收不到就是具名 rx_to）
every 200ms {
  if state.ready {
    let rc: u8 = poll_rx(RX_LIMIT)
  } else {
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 宿主档断言（`zl test examples/lora-sx1278/src/main.zl`）：**不需要模块**
//
// 全部用 `FakeSpi(miso = [...])` + `FakeGpio()`；MISO 脚本按初始化/收发的读顺序排：
//   初始化：读 RegVersion = 0x00 0x12
//   发送：  读 RegIrqFlags = 0x00 0x08（TxDone）
//   接收：  读 RegIrqFlags = 0x00 0x40（RxDone）、RegRxNbBytes、RegHopChannel、
//           RegFifoRxCurrentAddr、n 个 RegFifo，再读 rssi/snr
// 逐字节的"发了什么"在 `crates/zl/tests/driver_lora.rs` 里对 `zl: spi[...]` 迹做断言
// （包内测试只能看计数，看不到 MOSI 字节）。
// ════════════════════════════════════════════════════════════════════════════

test "初始化 + 发一包：版本 0x12、TxDone、sent=1、seq=1，事务数对得上" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x12u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_radio()
  assert init_radio() == lora.OK
  assert state.ready == true
  assert state.status == lora.OK
  assert lora.initialized(inout state.st) == true
  // 初始化：20 个事务（见驱动包 test 的逐条名字）
  assert bus.transactions() == 20u32
  // 发送：第一次查 IRQ 就是 TxDone
  bus.feed([0x00u8, 0x08u8])
  let t0: u32 = bus.transactions()
  assert send_ping(8u32) == lora.OK
  assert state.sent == 1u16
  assert state.seq == 1u8
  assert state.status == lora.OK
  // 发送事务：Standby + DIO0 + 指针 + 4 字节 FIFO + 长度 + TX + 1 次轮询 + 清 IRQ = 11
  assert bus.transactions() - t0 == 11u32
  assert bus.mosi_bytes() == 62u32 // 20*2（init） + 11*2（send）
  assert bus.short() == 0u32
}

test "发一包：一直不 TxDone ⇒ 具名 ERR_TX_TIMEOUT，tx_to 加一、sent 不动" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x12u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_radio()
  assert init_radio() == lora.OK
  bus.feed([0x00u8, 0x00u8, 0x00u8, 0x00u8, 0x00u8, 0x00u8])
  assert send_ping(3u32) == lora.ERR_TX_TIMEOUT
  assert state.tx_to == 1u16
  assert state.sent == 0u16
  assert lora.class_of(state.status) == lora.CLS_BUSY_TIMEOUT
  assert lora.last_error(inout state.st) == lora.ERR_TX_TIMEOUT
}

test "收一包：RxDone + CRC 对 ⇒ got=1、负载 DE AD BE EF、RSSI/SNR 跟着读" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x12u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_radio()
  assert init_radio() == lora.OK
  // RxDone / 4 字节 / CRC on / 起始地址 0 / DE AD BE EF
  // 然后 poll_rx 里的 rssi = 0x64、snr = 0x07
  bus.feed([0x00u8, 0x40u8, 0x00u8, 0x04u8, 0x00u8, 0x40u8, 0x00u8, 0x00u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8,
    0x00u8, 0x64u8, 0x00u8, 0x07u8])
  assert poll_rx(8u32) == lora.OK
  assert state.got == 1u16
  assert lora.rx_len(inout state.st) == 4u8
  assert state.rx[0] == 0xDEu8
  assert state.rx[1] == 0xADu8
  assert state.rx[2] == 0xBEu8
  assert state.rx[3] == 0xEFu8
  assert state.rssi_dbm == -64i16
  assert state.snr_cdb == 175i16
  assert lora.rx_count(inout state.st) == 1u16
  assert bus.short() == 0u32
}

test "收一包 CRC 错：数据仍读出、具名 ERR_CRC、crc_bad 加一（got 不动）" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x12u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_radio()
  assert init_radio() == lora.OK
  // RxDone|PayloadCrcError(0x60) / 2 字节 / CRC on / 地址 0 / DE AD
  bus.feed([0x00u8, 0x60u8, 0x00u8, 0x02u8, 0x00u8, 0x40u8, 0x00u8, 0x00u8, 0x00u8, 0xDEu8, 0x00u8, 0xADu8])
  assert poll_rx(8u32) == lora.ERR_CRC
  assert state.crc_bad == 1u16
  assert state.got == 0u16
  assert state.rx[0] == 0xDEu8
  assert state.rx[1] == 0xADu8
  assert lora.class_of(state.status) == lora.CLS_BAD_PACKET
}

test "没包：硬件 RxTimeout ⇒ 具名 ERR_RX_TIMEOUT，rx_to 加一（不是错，也不静默成功）" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x12u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_radio()
  assert init_radio() == lora.OK
  bus.feed([0x00u8, 0x80u8])
  assert poll_rx(8u32) == lora.ERR_RX_TIMEOUT
  assert state.rx_to == 1u16
  assert state.got == 0u16
  assert lora.last_irq(inout state.st) == 0x80u8
  assert lora.class_of(state.status) == lora.CLS_BUSY_TIMEOUT
}

test "非法配置：频率 600MHz / SF6 / 功率 18 都在 init 前被点名，0 事务" {
  fake_clock_reset()
  bind bus = FakeSpi()
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  // 常量与协议库的档位一致（常量初始化只认字面量，所以这里钉一次）
  assert BW_X10 == x.BW_125K
  assert FREQ_HZ == 433_920_000u32
  // 频段：芯片 137..525；Ra-01 模块 410..525（两个判据分开）
  assert x.sx1278_freq_valid(600_000_000u32) == false
  assert x.freq_valid(600_000_000u32) == true // 家族 SX1276 能到 1020，但 SX1278 不能
  assert x.ra01_band_ok(433_920_000u32) == true
  assert x.ra01_band_ok(137_000_000u32) == false
  assert lora.validate(lora.config(600_000_000u32, 9u8, x.BW_125K, 5u8, 17u8, 8u16, 100u16)) == lora.ERR_BAD_FREQ
  assert lora.validate(lora.config(433_920_000u32, 6u8, x.BW_125K, 5u8, 17u8, 8u16, 100u16)) == lora.ERR_BAD_SF
  assert lora.validate(lora.config(433_920_000u32, 9u8, x.BW_125K, 5u8, 18u8, 8u16, 100u16)) == lora.ERR_BAD_POWER
  // init 直接拒：一个事务都不发
  let bad: lora.Cfg = lora.config(600_000_000u32, 9u8, x.BW_125K, 5u8, 17u8, 8u16, 100u16)
  assert lora.init(bus, cs, rst, bad, inout state.st) == lora.ERR_BAD_FREQ
  assert bus.transactions() == 0u32
  assert bus.mosi_bytes() == 0u32
  assert cs.writes() == 0u32
  assert rst.writes() == 0u32
  assert fake_waited_us() == 0u32
}
```


## mpu6050-tilt

invensense/mpu6050 的最小示例：认器件（WHO_AM_I = 0x68）→ 设量程 → 每 100ms 读一组原始值。


源码：`examples/mpu6050-tilt/src/main.zl`


```zl
// invensense/mpu6050 的最小示例：认器件（WHO_AM_I = 0x68）→ 设量程 → 每 100ms 读一组原始值。
import "invensense/mpu6050" as imu
import "st/stm32f103c8t6" as chip

periph bus: I2c.Master(speed = Fast) on chip.pb6

state S = {
  reg: u8[1] = [0x75u8],
  id: u8[1] = [0u8],
  raw: u8[14] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  ax_mg: i32 = 0,
  code: u8 = 0
}

fn bring_up() -> u8 {
  state.reg[0] = imu.REG_WHO_AM_I
  let rc: u8 = imu.verify_id(bus, imu.ADDR_LOW, state.reg, state.id)
  if rc == imu.OK {
    imu.set_range(bus, imu.ADDR_LOW, 0u8, 0u8)     // ±2g / ±250 º/s
  } else {
    rc
  }
}

every 100ms {
  if state.id[0] == 0u8 {
    state.code = bring_up()          // 第一次先认器件 + 设量程
  } else {
    state.reg[0] = imu.REG_ACCEL_XOUT_H
    state.code = imu.read_raw(bus, imu.ADDR_LOW, state.reg, state.raw)
    if state.code == imu.OK {
      state.ax_mg = imu.accel_mg(imu.axis(state.raw, 0u8), 0u8)
    } else { }
  }
}
```


## multi-file

多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。

跑法： zl build --run examples/multi-file/src/main.zl


源码：`examples/multi-file/src/main.zl`


```zl
// 多文件：应用用**相对路径**导入子目录里的驱动模块，驱动模块再用 `../` 导入同包工具模块。
//
// 跑法： zl build --run examples/multi-file/src/main.zl
import "./driver/scale.zl" as scale   // 扩展名可省：写 "./driver/scale" 也行

state S = {
  n: u16 = scale.START      // 跨模块常量做初值
  steps: u16 = 0
}

every 100ms {
  state.n = scale.bump(state.n)
  state.steps = state.steps +% 1
}
```


## nfc-mfrc522

examples/nfc-mfrc522 —— NXP MFRC522（常见 RC522 蓝板）+ MIFARE Classic 1K 卡的用法示例。

这个示例做"接上线第一次上电"就要用到的三件事：
① 一次性初始化：硬复位 → 软复位 → 读版本(0x92/0x91) → 定时器/调制/CRC 预置/天线；
② 每秒轮询一张卡：REQA → ANTICOLLISION（校验 BCC）→ SELECT（校验 SAK+CRC）→
MIFARE Classic 认证（LoadKey 的 12 字节 + MFAuthent）→ 读块 4 → 关场让卡复位；
③ 所有失败都是**具名码**：无卡 / 冲突 / BCC 错 / CRC 错 / 认证失败 / cascade 卡 /
块号越界 / 超时，各有各的计数器，不静默、不夹取。

接线（**模块丝印的常见接法，不是 MFRC522 数据手册的板级事实**）：
· RC522 模块的 SDA/CS → PB12（普通输出做片选）
· SCK              → PA5（SPI1_SCK）
· MOSI             → PA7（SPI1_MOSI）
· MISO             → PA6（SPI1_MISO）
· RST              → PB13（普通输出；驱动拉低 100 µs、释放后等 1 ms）
· IRQ              → 不接（本驱动轮询 ComIrqReg，不用中断）
· 3.3V / GND       → 3.3V / GND（MFRC522 芯片供电 2.5–3.6 V，数据手册 p.2；模块排针
标 3.3 V 是丝印 —— **不要接 5 V 电平逻辑**）
**未验证**：本仓库没有 RC522 模块的官方原理图/脚位表（未入库），上表是模块丝印的
常见接法；MFRC522 数据手册只给**芯片**的引脚功能（§7 p.8–9），不规定模块排针。

SPI 频率为什么是 **9 MHz**：
· 芯片上限：SPI 接口 "data speeds up to 10 Mbit/s"（MFRC522 §8.1.2 p.10）；
· F103 的 SPI1 在 APB2（72 MHz），`SCLK = fPCLK / 2^(BR+1)`（RM0008 第 28 章；
实现见芯片包 `drivers.h` 的 `zl_f1_spi_br`）。请求 10 MHz ⇒ BR=2 ⇒ **9 MHz**
（BR=1 是 18 MHz，超手册）；所以 9 MHz 是这块板能给出的、不超过手册上限的最高档。
与 `examples/lora-sx1278` 同一条依据（`crates/zl/tests/driver_lora.rs` 实测过
`zl_f1_spi_br(72 MHz, 10 MHz) = 2`、实际 9 MHz）。

卡：MIFARE Classic 1K（MF1S50yyX/V1），4 字节 NUID、SAK=08h（MF1S50 §10.2/§9.4 p.17/p.20）。
出厂 Key A 常是 6 个 FFh —— **示例只把"6 个 FF"当输入**，不声称"所有卡都是这个密钥"。

**未验证**：真模块、真卡、天线、Crypto1 加密链路 —— 全部断言都在宿主档用 FakeSpi 跑。
另：Crypto1 是 NXP 的私有算法，本工具链**不实现**；本示例能读块是因为 MFRC522 硬件在
MFCrypto1On=1 时替主机加解密（见驱动包文件头）。


源码：`examples/nfc-mfrc522/src/main.zl`


```zl
// examples/nfc-mfrc522 —— NXP MFRC522（常见 RC522 蓝板）+ MIFARE Classic 1K 卡的用法示例。
//
// 这个示例做"接上线第一次上电"就要用到的三件事：
//   ① 一次性初始化：硬复位 → 软复位 → 读版本(0x92/0x91) → 定时器/调制/CRC 预置/天线；
//   ② 每秒轮询一张卡：REQA → ANTICOLLISION（校验 BCC）→ SELECT（校验 SAK+CRC）→
//      MIFARE Classic 认证（LoadKey 的 12 字节 + MFAuthent）→ 读块 4 → 关场让卡复位；
//   ③ 所有失败都是**具名码**：无卡 / 冲突 / BCC 错 / CRC 错 / 认证失败 / cascade 卡 /
//      块号越界 / 超时，各有各的计数器，不静默、不夹取。
//
// 接线（**模块丝印的常见接法，不是 MFRC522 数据手册的板级事实**）：
//   · RC522 模块的 SDA/CS → PB12（普通输出做片选）
//   · SCK              → PA5（SPI1_SCK）
//   · MOSI             → PA7（SPI1_MOSI）
//   · MISO             → PA6（SPI1_MISO）
//   · RST              → PB13（普通输出；驱动拉低 100 µs、释放后等 1 ms）
//   · IRQ              → 不接（本驱动轮询 ComIrqReg，不用中断）
//   · 3.3V / GND       → 3.3V / GND（MFRC522 芯片供电 2.5–3.6 V，数据手册 p.2；模块排针
//                        标 3.3 V 是丝印 —— **不要接 5 V 电平逻辑**）
//   **未验证**：本仓库没有 RC522 模块的官方原理图/脚位表（未入库），上表是模块丝印的
//   常见接法；MFRC522 数据手册只给**芯片**的引脚功能（§7 p.8–9），不规定模块排针。
//
// SPI 频率为什么是 **9 MHz**：
//   · 芯片上限：SPI 接口 "data speeds up to 10 Mbit/s"（MFRC522 §8.1.2 p.10）；
//   · F103 的 SPI1 在 APB2（72 MHz），`SCLK = fPCLK / 2^(BR+1)`（RM0008 第 28 章；
//     实现见芯片包 `drivers.h` 的 `zl_f1_spi_br`）。请求 10 MHz ⇒ BR=2 ⇒ **9 MHz**
//     （BR=1 是 18 MHz，超手册）；所以 9 MHz 是这块板能给出的、不超过手册上限的最高档。
//     与 `examples/lora-sx1278` 同一条依据（`crates/zl/tests/driver_lora.rs` 实测过
//     `zl_f1_spi_br(72 MHz, 10 MHz) = 2`、实际 9 MHz）。
//
// 卡：MIFARE Classic 1K（MF1S50yyX/V1），4 字节 NUID、SAK=08h（MF1S50 §10.2/§9.4 p.17/p.20）。
// 出厂 Key A 常是 6 个 FFh —— **示例只把"6 个 FF"当输入**，不声称"所有卡都是这个密钥"。
//
// **未验证**：真模块、真卡、天线、Crypto1 加密链路 —— 全部断言都在宿主档用 FakeSpi 跑。
// 另：Crypto1 是 NXP 的私有算法，本工具链**不实现**；本示例能读块是因为 MFRC522 硬件在
// MFCrypto1On=1 时替主机加解密（见驱动包文件头）。

import "st/stm32f103c8t6" as chip
import "zhul/mfrc522" as nfc
import "nxp/mfrc522" as proto

// 引脚绑到芯片包（PA5=SCK / PB12=CS / PB13=RST 都在芯片包的 [pin.*] 表里）。
periph bus: Spi.Master(mode = 0, hz = 9_000_000) on chip.pa5
periph cs: Gpio.Output on chip.pb12
periph rst: Gpio.Output on chip.pb13

state Card = {
  // 驱动状态仓（32 字节；包自身静态 RAM 0，状态在应用这边）
  st: nfc.St = 0
  // 一次命令的响应缓冲（最长 18 字节 = 16 数据 + 2 CRC）
  out: nfc.Buf = 0
  // 4 字节 UID / 6 字节密钥 / 16 字节块
  uid: nfc.Uid = 0
  key: nfc.Key = 0
  blk: nfc.Block = 0
  // 计数与最近结果
  status: u8 = 0
  ready: bool = false
  polls: u16 = 0
  cards: u16 = 0
  reads: u16 = 0
  no_card: u16 = 0
  collisions: u16 = 0
  bcc_bad: u16 = 0
  crc_bad: u16 = 0
  auth_fail: u16 = 0
  cascade: u16 = 0
  bad_block: u16 = 0
  timeouts: u16 = 0
  last_sak: u8 = 0
  // 要读的块号（MIFARE Classic 1K：0..63；块 4 是扇区 1 的第 0 块）
  block_no: u8 = 4
}

/// 一次命令最多查多少次 IRQ（**有界预算，不是毫秒数**）。
///
/// 硬件定时器配的是 25 ms（驱动 init 里 TPrescaler=169、reload=999），所以这个预算
/// 要比"25 ms 内能查的次数"大：9 MHz 下每次查 = 2 字节 SPI + 开销（数 µs），
/// 20000 次 ≈ 几十 ms，足够让硬件 TimerIRq 先到 —— 这样"无卡"会以 `ERR_NO_CARD`
/// 出来，而不是被驱动预算误判成 `ERR_TIMEOUT`。
const LIMIT: u32 = 20_000u32

/// 填出厂的 Key A：6 个 FFh（**输入假设**，见文件头）。
fn load_key() {
  state.key[0] = 0xFFu8
  state.key[1] = 0xFFu8
  state.key[2] = 0xFFu8
  state.key[3] = 0xFFu8
  state.key[4] = 0xFFu8
  state.key[5] = 0xFFu8
}

/// 清一次应用计数与驱动状态（测试用；驱动状态仓也一起清）。
fn reset_app() {
  nfc.reset(inout state.st)
  state.status = 0u8
  state.ready = false
  state.polls = 0u16
  state.cards = 0u16
  state.reads = 0u16
  state.no_card = 0u16
  state.collisions = 0u16
  state.bcc_bad = 0u16
  state.crc_bad = 0u16
  state.auth_fail = 0u16
  state.cascade = 0u16
  state.bad_block = 0u16
  state.timeouts = 0u16
  state.last_sak = 0u8
  state.block_no = 4u8
  let i: u8 = 0u8
  while i < 4u8 {
    state.uid[i] = 0u8
    i = i +% 1u8
  }
  let j: u8 = 0u8
  while j < 16u8 {
    state.blk[j] = 0u8
    j = j +% 1u8
  }
  load_key()
}

/// 初始化一次（硬复位 + 软复位 + 配置；成功 ⇒ ready=true）。
fn init_reader() -> u8 {
  load_key()
  let rc: u8 = nfc.init(bus, cs, rst, inout state.st, LIMIT)
  state.status = rc
  state.ready = rc == nfc.OK
  rc
}

/// 从当前卡片里读块：REQA → ANTICOLL → SELECT → 认证 → READ → 关场。
///
/// 关场（`antenna_off`）是"不实现 Crypto1 时结束会话"的正规做法：认证后 HLTA 必须加密
/// （MF1S50 §8.2.4 p.6），本驱动做不到；关掉 RF 场让卡复位（§8.6.3 p.33），下一轮
/// REQA 才能重新选卡。**不发明文 HALT 让卡静默忽略。**
fn poll_card() -> u8 {
  let rc: u8 = nfc.OK
  state.polls = state.polls +% 1u16
  nfc.antenna_on(bus, cs, inout state.st)
  rc = nfc.request_a(bus, cs, inout state.out, inout state.st, LIMIT)
  if rc == nfc.OK {
    state.status = rc
    rc = nfc.anticoll(bus, cs, inout state.uid, inout state.st, LIMIT)
  } else {
  }
  if rc == nfc.OK {
    state.status = rc
    rc = nfc.select(bus, cs, state.uid, inout state.st, LIMIT)
    state.last_sak = nfc.last_sak(inout state.st)
  } else {
  }
  if rc == nfc.OK {
    state.status = rc
    rc = nfc.authenticate(bus, cs, state.block_no, false, state.key, state.uid, inout state.st, LIMIT)
  } else {
  }
  if rc == nfc.OK {
    state.status = rc
    rc = nfc.read_block(bus, cs, state.block_no, inout state.blk, inout state.st, LIMIT)
  } else {
  }
  if rc == nfc.OK {
    state.cards = state.cards +% 1u16
    state.reads = state.reads +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_NO_CARD {
    state.no_card = state.no_card +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_COLLISION {
    state.collisions = state.collisions +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_BAD_BCC {
    state.bcc_bad = state.bcc_bad +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_CRC {
    state.crc_bad = state.crc_bad +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_AUTH {
    state.auth_fail = state.auth_fail +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_CASCADE {
    state.cascade = state.cascade +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_BAD_CONFIG {
    state.bad_block = state.bad_block +% 1u16
    state.status = rc
  } else if rc == nfc.ERR_TIMEOUT {
    state.timeouts = state.timeouts +% 1u16
    state.status = rc
  } else {
    state.status = rc
  }
  // 不管成功失败都关场：卡复位、下一轮能重新 REQA（也顺手省电）
  nfc.antenna_off(bus, cs, inout state.st)
  state.status
}

/// 认证之后再说再见：HLTA 必须加密（MF1S50 p.6），本驱动不实现 Crypto1 ⇒ 具名拒绝。
fn say_goodbye() -> u8 {
  let rc: u8 = nfc.halt(bus, cs, inout state.st, LIMIT)
  state.status = rc
  rc
}

// 上电后 100 ms 初始化一次（一次性任务）。
after 100ms {
  let rc: u8 = init_reader()
}

// 每秒轮询一张卡（有卡就读块 4；没卡就是具名 no_card，不算错）。
every 1s {
  if state.ready {
    let rc: u8 = poll_card()
  } else {
    let rc: u8 = init_reader()
  }
}

// ════════════════════════════════════════════════════════════════════════════
// 宿主档断言（`zl test examples/nfc-mfrc522/src/main.zl`）：**不需要模块/卡**
//
// 全部用 `FakeSpi(miso = [...])` 回放；MISO 脚本按一次 `poll_card()` 的读顺序排：
//   初始化：读 CommandReg（PowerDown=0）、读 VersionReg
//   REQA：  读 ComIrq（RxIRq）、ErrorReg、FIFOLevel、2 字节 ATQA
//   ANTICOLL：ComIrq、Error、FIFOLevel、5 字节（UID+BCC）
//   SELECT： ComIrq、Error、FIFOLevel、3 字节（SAK+CRC）
//   认证：   ComIrq（IdleIRq）、Status2（MFCrypto1On）、ErrorReg
//   读块：   ComIrq、Error、FIFOLevel、18 字节（16 数据+CRC）
// 逐字节的 MOSI 迹在 `crates/zl/tests/driver_nfc.rs` 里对 `zl: spi[...]` 做顺序断言。
// ════════════════════════════════════════════════════════════════════════════

test "初始化 + 完整流程：版本 0x92、ATQA 0x0004、UID DEADBEEF、SAK 08、认证成功、读块 4" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [
    0x00u8, 0x20u8, 0x00u8, 0x92u8, // init：CommandReg、VersionReg
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8, // REQA：ATQA 04 00
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x22u8, // UID + BCC
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x03u8, 0x00u8, 0x08u8, 0x00u8, 0xCDu8, 0x00u8, 0xBEu8, // SAK 08 + CRC
    0x00u8, 0x10u8, 0x00u8, 0x08u8, 0x00u8, 0x00u8, // 认证：IdleIRq、Crypto1On、Error 0
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x12u8, // 读块：RxIRq、Error、18 字节
    0x00u8, 0x00u8, 0x00u8, 0x11u8, 0x00u8, 0x22u8, 0x00u8, 0x33u8,
    0x00u8, 0x44u8, 0x00u8, 0x55u8, 0x00u8, 0x66u8, 0x00u8, 0x77u8,
    0x00u8, 0x88u8, 0x00u8, 0x99u8, 0x00u8, 0xAAu8, 0x00u8, 0xBBu8,
    0x00u8, 0xCCu8, 0x00u8, 0xDDu8, 0x00u8, 0xEEu8, 0x00u8, 0xFFu8,
    0x00u8, 0x01u8, 0x00u8, 0x64u8 // CRC-A(16 字节) = 0x6401 ⇒ 01 64
  ])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert state.ready == true
  assert nfc.version_code(inout state.st) == 0x92u8
  assert poll_card() == nfc.OK
  assert state.status == nfc.OK
  assert state.cards == 1u16
  assert state.reads == 1u16
  assert state.last_sak == 0x08u8
  assert nfc.last_sak(inout state.st) == 0x08u8
  assert nfc.atqa(inout state.st) == 0x0004u16
  assert nfc.uid_byte(inout state.st, 0u8) == 0xDEu8
  assert nfc.uid_byte(inout state.st, 1u8) == 0xADu8
  assert nfc.uid_byte(inout state.st, 2u8) == 0xBEu8
  assert nfc.uid_byte(inout state.st, 3u8) == 0xEFu8
  assert state.uid[0] == 0xDEu8
  assert state.uid[1] == 0xADu8
  assert state.uid[2] == 0xBEu8
  assert state.uid[3] == 0xEFu8
  assert state.blk[0] == 0x00u8
  assert state.blk[1] == 0x11u8
  assert state.blk[15] == 0xFFu8
  // 关场之后卡复位：selected/认证都清掉（下一轮能重新 REQA）
  assert nfc.selected(inout state.st) == false
  assert nfc.authenticated(inout state.st) == false
  assert bus.short() == 0u32
}

test "没卡：REQA 的 TimerIRq + 0 字节 ⇒ 具名 ERR_NO_CARD，no_card 加一，其余计数不动" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x01u8, 0x00u8, 0x00u8, 0x00u8, 0x00u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert poll_card() == nfc.ERR_NO_CARD
  assert state.status == nfc.ERR_NO_CARD
  assert state.no_card == 1u16
  assert state.cards == 0u16
  assert state.reads == 0u16
  assert nfc.class_of(state.status) == nfc.CLS_NO_CARD
}

test "BCC 错：ANTICOLL 第 5 字节 0x23 ⇒ 具名 ERR_BAD_BCC，bcc_bad 加一、不认证" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x23u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert poll_card() == nfc.ERR_BAD_BCC
  assert state.bcc_bad == 1u16
  assert state.cards == 0u16
  assert nfc.class_of(state.status) == nfc.CLS_BAD_PACKET
}

test "冲突：ANTICOLL 的 CollErr(0x08) ⇒ 具名 ERR_COLLISION，collisions 加一" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x08u8, 0x00u8, 0x00u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert poll_card() == nfc.ERR_COLLISION
  assert state.collisions == 1u16
  assert nfc.class_of(state.status) == nfc.CLS_BAD_PACKET
}

test "认证失败：Status2=0、ProtocolErr=1 ⇒ 具名 ERR_AUTH，auth_fail 加一、cards 不动" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x22u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x03u8, 0x00u8, 0x08u8, 0x00u8, 0xCDu8, 0x00u8, 0xBEu8,
    0x00u8, 0x10u8, 0x00u8, 0x00u8, 0x00u8, 0x01u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert poll_card() == nfc.ERR_AUTH
  assert state.auth_fail == 1u16
  assert state.cards == 0u16
  assert nfc.class_of(state.status) == nfc.CLS_AUTH
}

test "cascade 卡：SAK 04h ⇒ 具名 ERR_CASCADE（本驱动只做 CL1 的 4 字节 UID）" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x22u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x03u8, 0x00u8, 0x04u8, 0x00u8, 0x41u8, 0x00u8, 0x7Fu8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  assert poll_card() == nfc.ERR_CASCADE
  assert state.cascade == 1u16
  assert nfc.class_of(state.status) == nfc.CLS_BAD_CONFIG
}

test "认证后 HALT：HLTA 必须加密（p.6）⇒ 本驱动具名 ERR_CRYPTO1，0 个事务" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x22u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x03u8, 0x00u8, 0x08u8, 0x00u8, 0xCDu8, 0x00u8, 0xBEu8,
    0x00u8, 0x10u8, 0x00u8, 0x08u8, 0x00u8, 0x00u8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  // 一步一步走到"已认证"，不关场
  nfc.antenna_on(bus, cs, inout state.st)
  assert nfc.request_a(bus, cs, inout state.out, inout state.st, LIMIT) == nfc.OK
  assert nfc.anticoll(bus, cs, inout state.uid, inout state.st, LIMIT) == nfc.OK
  assert nfc.select(bus, cs, state.uid, inout state.st, LIMIT) == nfc.OK
  assert nfc.authenticate(bus, cs, 4u8, false, state.key, state.uid, inout state.st, LIMIT) == nfc.OK
  assert nfc.authenticated(inout state.st) == true
  let t0: u32 = bus.transactions()
  assert say_goodbye() == nfc.ERR_CRYPTO1
  assert bus.transactions() == t0
  assert nfc.class_of(state.status) == nfc.CLS_BAD_CONFIG
}

test "块号越界：64 不是 1K 卡的块 ⇒ 认证前就具名 ERR_BAD_CONFIG，0 个新事务" {
  fake_clock_reset()
  bind bus = FakeSpi(miso = [0x00u8, 0x20u8, 0x00u8, 0x92u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x02u8, 0x00u8, 0x04u8, 0x00u8, 0x00u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x05u8,
    0x00u8, 0xDEu8, 0x00u8, 0xADu8, 0x00u8, 0xBEu8, 0x00u8, 0xEFu8, 0x00u8, 0x22u8,
    0x00u8, 0x30u8, 0x00u8, 0x00u8, 0x00u8, 0x03u8, 0x00u8, 0x08u8, 0x00u8, 0xCDu8, 0x00u8, 0xBEu8])
  bind cs = FakeGpio()
  bind rst = FakeGpio()
  reset_app()
  assert init_reader() == nfc.OK
  state.block_no = 64u8
  assert poll_card() == nfc.ERR_BAD_CONFIG
  assert state.bad_block == 1u16
  assert state.cards == 0u16
  assert nfc.class_of(state.status) == nfc.CLS_BAD_CONFIG
}
```


## pico-blink

Pico 1 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。

构建（在**本目录**下跑 —— 产物落在 `target/zl-build/…`）：
zl build --release --target zhul/cortex-m0plus src/main.zl
产出 .uf2（只产文件，不复制、不复位）：
zl flash target/zl-build/cortex-m0plus-release-src-main/app.bin \
--probe ../../packages/probe/zhul/uf2 --chip rp2040
烧录（真板，**未验证** —— 等插上 Pico）：按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒
cp target/zl-build/cortex-m0plus-release-src-main/app.uf2 /Volumes/<盘名>/


源码：`examples/pico-blink/src/main.zl`


```zl
// Pico 1 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。
//
// 构建（在**本目录**下跑 —— 产物落在 `target/zl-build/…`）：
//   zl build --release --target zhul/cortex-m0plus src/main.zl
// 产出 .uf2（只产文件，不复制、不复位）：
//   zl flash target/zl-build/cortex-m0plus-release-src-main/app.bin \
//     --probe ../../packages/probe/zhul/uf2 --chip rp2040
// 烧录（真板，**未验证** —— 等插上 Pico）：按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒
//   cp target/zl-build/cortex-m0plus-release-src-main/app.uf2 /Volumes/<盘名>/

import "raspberrypi/pico" as board

// 板级名 `board.led` 给出引脚与接线事实（GPIO25、高电平点亮）；应用侧再声明自己的句柄
periph led: Gpio.Output on board.led

state Blink = {
  lit: bool = false
  ticks: u32 = 0
}

every 500ms {
  state.lit = if state.lit { false } else { true }
  state.ticks = state.ticks +% 1
  led.set(state.lit)
}
```


## pico2-blink

Pico 2 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。

构建（在**本目录**下跑 —— 产物落在 `target/zl-build/…`）：
zl build --release --target zhul/cortex-m33 src/main.zl
产出 .uf2（只产文件，不复制、不复位）：
zl flash target/zl-build/cortex-m33-release-src-main/app.bin \
--probe ../../packages/probe/zhul/uf2 --chip rp2350
烧录（真板，**未验证** —— 等插上 Pico）：按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒
cp target/zl-build/cortex-m33-release-src-main/app.uf2 /Volumes/<盘名>/


源码：`examples/pico2-blink/src/main.zl`


```zl
// Pico 2 闪烁：板载 LED（GPIO25）每 500ms 翻转一次。
//
// 构建（在**本目录**下跑 —— 产物落在 `target/zl-build/…`）：
//   zl build --release --target zhul/cortex-m33 src/main.zl
// 产出 .uf2（只产文件，不复制、不复位）：
//   zl flash target/zl-build/cortex-m33-release-src-main/app.bin \
//     --probe ../../packages/probe/zhul/uf2 --chip rp2350
// 烧录（真板，**未验证** —— 等插上 Pico）：按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒
//   cp target/zl-build/cortex-m33-release-src-main/app.uf2 /Volumes/<盘名>/

import "raspberrypi/pico2" as board

// 板级名 `board.led` 给出引脚与接线事实（GPIO25、高电平点亮）；应用侧再声明自己的句柄
periph led: Gpio.Output on board.led

state Blink = {
  lit: bool = false
  ticks: u32 = 0
}

every 500ms {
  state.lit = if state.lit { false } else { true }
  state.ticks = state.ticks +% 1
  led.set(state.lit)
}
```


## rotary-encoder

examples/rotary-encoder —— alps/rotary_encoder 的最小示例（EC11 类，A=PA0，B=PA1）。

接线（EC11 的典型接法）：
· 公共端 → GND
· A → PA0（Gpio.Input）、B → PA1（Gpio.Input）
· A/B 各经 **5kΩ 外部上拉**到 VCC —— ALPS 的 3ms 抖动规格就是在 R=5kΩ 下给的。
驱动形参是 `Gpio.Input`（任务书要求的形状）；语言层 `Gpio.InputPullUp` 与
`Gpio.Input` **类型不相容**（E3001），所以本示例用外部上拉、引脚声明为 Input。
F103 只有 PA0/PC13 有 InputPullUp 能力，两脚都用内部上拉本来也做不到。

协议：A/B 两相正交，A 上升沿时 B 低 ⇒ delta +1（顺时针），B 高 ⇒ −1（逆时针）。
3ms 去抖窗口：窗口内的 A 上升沿判 `BOUNCED`，delta 不变但计入 `st[ST_BOUNCED]`。
轮询周期 1ms（窗口内 3 个采样点）。

**未验证**：真器件 / 真板（本机没有 EC11，也没有逻辑分析仪）。宿主档 7 个测试用
假 GPIO + 假时钟断言正反转、抖动与回绕；真机档只证明能编进固件。


源码：`examples/rotary-encoder/src/main.zl`


```zl
// examples/rotary-encoder —— alps/rotary_encoder 的最小示例（EC11 类，A=PA0，B=PA1）。
//
// 接线（EC11 的典型接法）：
//   · 公共端 → GND
//   · A → PA0（Gpio.Input）、B → PA1（Gpio.Input）
//   · A/B 各经 **5kΩ 外部上拉**到 VCC —— ALPS 的 3ms 抖动规格就是在 R=5kΩ 下给的。
//     驱动形参是 `Gpio.Input`（任务书要求的形状）；语言层 `Gpio.InputPullUp` 与
//     `Gpio.Input` **类型不相容**（E3001），所以本示例用外部上拉、引脚声明为 Input。
//     F103 只有 PA0/PC13 有 InputPullUp 能力，两脚都用内部上拉本来也做不到。
//
// 协议：A/B 两相正交，A 上升沿时 B 低 ⇒ delta +1（顺时针），B 高 ⇒ −1（逆时针）。
// 3ms 去抖窗口：窗口内的 A 上升沿判 `BOUNCED`，delta 不变但计入 `st[ST_BOUNCED]`。
// 轮询周期 1ms（窗口内 3 个采样点）。
//
// **未验证**：真器件 / 真板（本机没有 EC11，也没有逻辑分析仪）。宿主档 7 个测试用
// 假 GPIO + 假时钟断言正反转、抖动与回绕；真机档只证明能编进固件。
import "st/stm32f103c8t6" as chip
import "alps/rotary_encoder" as enc

periph a: Gpio.Input on chip.pa0
periph b: Gpio.Input on chip.pa1

state S = {
  // 驱动状态仓（u32[7]；包静态 RAM 0）
  st: enc.St = 0
  // 累计步数（i32[1]；下标 DELTA）
  delta: enc.Delta = [0i32]
  // 最近一次具名状态 + 两个观测量
  last: u8 = 0
  pos: i32 = 0
  bounces: u32 = 0
}

every 1ms {
  let rc: u8 = enc.update(a, b, inout state.st, inout state.delta)
  state.last = rc
  state.pos = state.delta[enc.DELTA]
  state.bounces = state.st[enc.ST_BOUNCED]
}
```


## ssd1306-hello

solomon/ssd1306 的最小示例：上电初始化 → 清屏 → 写 "HELLO"（0x3C）。


源码：`examples/ssd1306-hello/src/main.zl`


```zl
// solomon/ssd1306 的最小示例：上电初始化 → 清屏 → 写 "HELLO"（0x3C）。
import "solomon/ssd1306" as oled
import "st/stm32f103c8t6" as chip

periph bus: I2c.Master(speed = Fast) on chip.pb6

state S = {
  buf: u8[16] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8],
  msg: u8[5] = [0x48u8, 0x45u8, 0x4Cu8, 0x4Cu8, 0x4Fu8],
  code: u8 = 0
}

fn hello() -> u8 {
  let rc: u8 = oled.init(bus, oled.ADDR_3C)
  if rc == oled.OK { rc = oled.clear(bus, oled.ADDR_3C, state.buf) } else { }
  // 用 `for … in 0..5`（有静态上界）：任务调用链里 `while` 会报 E9207（docs/04 §2）
  for i in 0u8..5u8 {
    let c: u8 = oled.putc(bus, oled.ADDR_3C, state.msg[i])
    if c != oled.OK and rc == oled.OK { rc = c } else { }
  }
  rc
}

every 5s {
  state.code = hello()
}
```


## str-demo

examples/str-demo —— `str` / `Buf` 两个**语言内建类型**的用法与逐字节验收。

这个示例只证明语言层的事，不需要模块、不需要 AP：
· `str` 是**不可变 UTF-8 字节序列 + 显式长度**（没有 NUL 终止符）；
· 字面量/常量的 `++` 在**编译期**折成**一个静态数组**（生成 C 里只有一份 `.rodata`，
没有运行期拼接、没有 `memcpy`）；
· `str` 能**零拷贝**传给收 `in u8[]` / `in u8[N]` 的位置 —— 驱动包一行不改；
· 运行期要拼数字（`AT+CIPSEND=<n>`）用 `Buf`：固定缓冲、写入**有界**，
装不下返回 `false`（一个字节都不写），绝不静默截断。

运行：
zl test examples/str-demo/src/main.zl                          # 宿主断言（逐字节）
zl build --target thumbv7m-none-eabi examples/str-demo/src/main.zl   # 真机档 ELF

**未验证**：真机（真实 ESP-01S + 真实 AP）未验证 —— 这里没有硬件；示例只验
「语言/生成本身」，AT 协议的正确性由 `espressif/esp8266ex` 包与它的示例负责。


源码：`examples/str-demo/src/main.zl`


```zl
// examples/str-demo —— `str` / `Buf` 两个**语言内建类型**的用法与逐字节验收。
//
// 这个示例只证明语言层的事，不需要模块、不需要 AP：
//   · `str` 是**不可变 UTF-8 字节序列 + 显式长度**（没有 NUL 终止符）；
//   · 字面量/常量的 `++` 在**编译期**折成**一个静态数组**（生成 C 里只有一份 `.rodata`，
//     没有运行期拼接、没有 `memcpy`）；
//   · `str` 能**零拷贝**传给收 `in u8[]` / `in u8[N]` 的位置 —— 驱动包一行不改；
//   · 运行期要拼数字（`AT+CIPSEND=<n>`）用 `Buf`：固定缓冲、写入**有界**，
//     装不下返回 `false`（一个字节都不写），绝不静默截断。
//
// 运行：
//   zl test examples/str-demo/src/main.zl                          # 宿主断言（逐字节）
//   zl build --target thumbv7m-none-eabi examples/str-demo/src/main.zl   # 真机档 ELF
//
// **未验证**：真机（真实 ESP-01S + 真实 AP）未验证 —— 这里没有硬件；示例只验
// 「语言/生成本身」，AT 协议的正确性由 `espressif/esp8266ex` 包与它的示例负责。

import "st/stm32f103c8t6" as chip
import "espressif/esp8266ex" as esp

periph console: Uart(baud = 115_200) on chip.pa9

// ── 编译期拼接：SSID / 密码是常量 ⇒ `++` 在编译期折成一个静态数组 ──────────
const SSID: str = "琦喻"
const PASS: str = "wifi-pass"
const JOIN_HEAD: str = "AT+CWJAP=\""
const JOIN_MID: str = "\",\""
const JOIN_TAIL: str = "\"\r\n"
const JOIN_CMD: str = JOIN_HEAD ++ SSID ++ JOIN_MID ++ PASS ++ JOIN_TAIL

// UTF-8 逐字节：`琦` = E7 90 A6，`喻` = E5 96 BB ⇒ 6 字节（不是 2 个字符）
const CJK: str = "琦喻"

state S = {
  line: esp.LineBuf = 0
  buf: Buf = 0
  t0: u32 = 0
  sent: u32 = 0
}

// ── 真机任务：把编译期常量直接交给驱动的 `in …: esp.Buf` 形参（零拷贝）──────
fn join_ap() {
  match esp.at_custom(console, JOIN_CMD, JOIN_CMD.len() as u16, inout state.line, state.t0, 5_000u32, 4_096u16) {
    Done(n) => { state.sent = n as u32 }
    Failed => {}
    Busy => {}
    Timeout => {}
    TooLong => {}
  }
}

// `at_send` 的数据形参也是 `esp.Buf`（u8[64]）：`str` 直接传，**驱动零改动**。
// 真实签名还要长度/行缓冲/期限（见驱动包的 `at_send`），这些是协议要求，不是 `str` 的负担。
fn send_payload() {
  match esp.at_send(console, "AT\r\n", 4u16, inout state.line, state.t0, 1_000u32, 64u16) {
    Done(n) => { state.sent = n as u32 }
    Failed => {}
    Busy => {}
    Timeout => {}
    TooLong => {}
  }
}

// ── 运行期拼带数字的命令：`Buf`（固定缓冲，写入有界）────────────────────────
fn build_cipsend(n: u32) -> bool {
  state.buf.clear()
  let ok1: bool = state.buf.write_str("AT+CIPSEND=")
  let ok2: bool = state.buf.write_u32(n)
  let ok3: bool = state.buf.write_str("\r\n")
  ok1 and ok2 and ok3
}

fn send_payload_via_buf() {
  if build_cipsend(173u32) {
    console.write(state.buf.bytes())
  }
}

every 1_000ms {
  send_payload()
}

// ── 宿主断言（`zl test` 在宿主档逐字节核对）──────────────────────────────

test "编译期拼接：JOIN_CMD 是一个静态数组，长度 31（含 UTF-8 的 6 字节）" {
  assert JOIN_CMD.len() == 31u32
}

test "UTF-8「琦喻」逐字节：E7 90 A6 E5 96 BB" {
  assert CJK.len() == 6u32
  assert CJK.has_prefix("琦") == true
}

test "str 零拷贝传给 Uart.write（只读视图，驱动/标准库零改动）" {
  bind console = FakeUart()
  console.write("AT\r\n")
  assert console.bytes() == 4u32
}

test "Buf 运行期拼 AT+CIPSEND=173 并逐字节断言（含 CRLF）" {
  assert build_cipsend(173u32) == true
  assert state.buf.len() == 16u16
  assert state.buf[0] == 65u8 // A
  assert state.buf[11] == 49u8 // 1
  assert state.buf[12] == 55u8 // 7
  assert state.buf[13] == 51u8 // 3
  assert state.buf[14] == 13u8 // \r
  assert state.buf[15] == 10u8 // \n
}

test "Buf 有界：装不下返回 false，一个字节都不写、不静默截断" {
  state.buf.clear()
  for i in 0u16..126u16 {
    assert state.buf.write_u8(65u8) == true
  }
  assert state.buf.write_str("XYZ") == false
  assert state.buf.len() == 126u16
  assert state.buf.write_str("XY") == true
  assert state.buf.len() == 128u16
  assert state.buf.write_u8(66u8) == false
  assert state.buf.len() == 128u16
}

test "Buf 的只读视图能直接喂 Uart.write；eq/has_prefix 按字节比较" {
  state.buf.clear()
  assert state.buf.write_str("AT+GMR\r\n")
  bind console = FakeUart()
  console.write(state.buf.bytes())
  assert console.bytes() == 8u32
  assert state.buf.as_str().len() == 8u32
  assert state.buf.as_str().has_prefix("AT+") == true
  assert state.buf.as_str().eq("AT+GMR\r\n") == true
  assert state.buf.as_str().eq("AT+GMR") == false
}
```


## test-board

**板级外设 + 宿主测试**：生产代码可以直接驱动板级包导出的外设
（`board.led1.high()`，等价于在本包重声明 `periph led: Gpio.Output on board.led1`），
测试里再用 `bind board.led1 = FakeGpio()` 把**同一份生产代码**接到假器件上，
于是「板级设备逻辑」不用上板、不用仿真器就能在电脑上断言。

跑法：
zl test examples/test-board/src/main.zl          # 宿主档真跑（1 条）
zl build --release --target zhul/cortex-m3 examples/test-board/src/main.zl   # 真机档（bluepill）

为什么这条示例重要：板级包 + 驱动包是「别人写好的硬件事实」，应用代码应当**直接用**，
测试时只替换边界。这条链路（跨包外设生产驱动 + 跨包 bind）以前两头都不通。

**未验证 ✗**：本机没有 bluepill 板；真机档只到「构建出 ELF/HEX」，没有上板量电平。


源码：`examples/test-board/src/main.zl`


```zl
// **板级外设 + 宿主测试**：生产代码可以直接驱动板级包导出的外设
// （`board.led1.high()`，等价于在本包重声明 `periph led: Gpio.Output on board.led1`），
// 测试里再用 `bind board.led1 = FakeGpio()` 把**同一份生产代码**接到假器件上，
// 于是「板级设备逻辑」不用上板、不用仿真器就能在电脑上断言。
//
// 跑法：
//   zl test examples/test-board/src/main.zl          # 宿主档真跑（1 条）
//   zl build --release --target zhul/cortex-m3 examples/test-board/src/main.zl   # 真机档（bluepill）
//
// 为什么这条示例重要：板级包 + 驱动包是「别人写好的硬件事实」，应用代码应当**直接用**，
// 测试时只替换边界。这条链路（跨包外设生产驱动 + 跨包 bind）以前两头都不通。
//
// **未验证 ✗**：本机没有 bluepill 板；真机档只到「构建出 ELF/HEX」，没有上板量电平。
import "zhul/bluepill" as board

state S = {
  gates: u16 = 0
}

// ── 生产逻辑：直接驱动板级外设，零测试痕迹 ────────────────────────────────
fn open_gate() {
  board.led1.high()
  state.gates = state.gates +% 1u16
}

// 测试要读状态：加一个只读访问器。
fn gates() -> u16 {
  state.gates
}

test "跨包板级外设：生产驱动 + 宿主 bind 假器件" {
  bind board.led1 = FakeGpio()

  open_gate()
  open_gate()

  assert gates() == 2u16
  // 真正的证据：假器件记录到两次写、一次翻转（high→high 第二次不算翻转）。
  assert board.led1.writes() == 2u32
  assert board.led1.transitions() == 1u32
}

fn main() {
  // 真机档入口：这里只留空；上板时把业务逻辑接到 open_gate()/其它函数上。
}
```


## test-double

zhul/test-double —— 语言级测试替身（`bind`）示例

这里演示 T2 的核心主张：**单元测试不需要硬件，也不需要仿真器**。
`periph` 直接绑到芯片引脚（不需要板级包），测试用 `bind` 把外设换成替身。
运行：`zl test examples/test-double/src/main.zl`


源码：`examples/test-double/src/main.zl`


```zl
// zhul/test-double —— 语言级测试替身（`bind`）示例
//
// 这里演示 T2 的核心主张：**单元测试不需要硬件，也不需要仿真器**。
// `periph` 直接绑到芯片引脚（不需要板级包），测试用 `bind` 把外设换成替身。
// 运行：`zl test examples/test-double/src/main.zl`

import "st/stm32f103c8t6" as chip

periph led: Gpio.Output on chip.pc13
periph ldr: Adc         on chip.pa6
periph console: Uart(baud = 115_200) on chip.pa9

/// 读数联合（变体名来自这里）。
type Reading = Lux(u16) | NoData

state S = { lamp: bool = false, lux: u16 = 0, opens: u16 = 0, n: u16 = 0, buf: u8[8] = 0 }

// ── 生产逻辑（零测试痕迹：它不知道替身的存在）────────────────────────────

fn open_gate() {
  led.high()
  state.opens = state.opens +% 1u16
}

fn close_gate() {
  led.low()
}

fn sample_light() {
  state.lux = match ldr.read() {
    Lux(v) => v
    NoData => 999u16
  }
  state.lamp = state.lux < 50u16
}

// 周期任务：用来验证 `step(dt)` 真的按虚拟时间触发（计数器并进同一个 state，状态是单例）
fn bump() {
  state.n = state.n +% 1u16
}

every 10ms {
  bump()
}

// 生产逻辑：把缓冲区发出去（`write` 会累加字节数与帧数）
fn report() {
  console.write(state.buf)
}

every 100ms {
  sample_light()
}

// ── 单元测试（`zl test` 才会编进去）──────────────────────────────────────

test "FakeGpio：开门一次就是一次写入 + 一次切换" {
  bind led = FakeGpio()
  open_gate()
  assert led.writes() == 1u32
  assert led.transitions() == 1u32
  assert led.last() == true
}

test "FakeGpio：开→关是两次写入、两次切换、最后为低" {
  bind led = FakeGpio()
  open_gate()
  close_gate()
  assert led.writes() == 2u32
  assert led.transitions() == 2u32
  assert led.last() == false
}

test "FakeAnalog：按注入序列读数，暗就点灯" {
  bind ldr = FakeAnalog(series = [120, 25])
  sample_light()
  assert state.lux == 120u16
  assert state.lamp == false
  sample_light()
  assert state.lux == 25u16
  assert state.lamp == true
  assert ldr.reads() == 2u32
}

test "step(dt)：推进虚拟时间，周期任务按时跑" {
  bind led = FakeGpio()
  assert state.n == 0u16
  // `every 10ms` → 25ms 内正好在第 10、20 毫秒各跑一次
  step(25ms)
  assert state.n == 2u16
  assert now() == 25u32
  // `step` 也驱动了真实的生产逻辑：100ms 的采样还没到，但灯确实被写了一次
  open_gate()
  assert led.writes() == 1u32
}

test "FakeUart：报一次就记下字节数与帧数" {
  bind console = FakeUart()
  assert console.bytes() == 0u32
  report()
  // 一次 `write(state.buf)` = 8 字节 + 1 帧；写错长度或没走替身都会在这里红
  assert console.bytes() == 8u32
  assert console.frames() == 1u32
  assert console.lines() == 0u32
}
```


## thread-c6

ESP32-C6 真机：**Thread（OpenThread）单节点自成一网** —— 判据是串口上的 `role=leader`。

这条示例要证明的是一条**能看见结果**的链：
① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 `libopenthread.a`（OpenThread 协议栈
本体 **＋ ESP port 层**：`esp_openthread_init` / `esp_openthread_launch_mainloop` /
`esp_openthread_platform_init` / 91 个 `otPlat*`）与 802.15.4 射频底座
（`libieee802154.a` + `libbtbb.a`）链进固件（出处 / commit / 每份 SHA-256 见该包
`vendor/idf/SOURCE.md` §2.3）；
② 语言层的 `Thread.start` 真的把协议栈起起来了（`spec/stdlib.json` 的模板 →
芯片包 `thread.c` 的 `zl_thread_start`）；
③ 协议栈自己生成数据集、自己选主：单节点最终成为 **leader**（Thread 规范里
「唯一的 FTD 自成一个分区」的行为，**不需要对端**）。

## 为什么"单板也算验证"

Thread 的 leader 是**选出来的**而不是配出来的：一个 FTD 打开 Thread 之后发 MLE
Advertisement，在选主窗口（约 5 s）里没有收到更好的分区通告就自己当 leader。
所以"role=leader"这件事在本机就能完整验到；**没验的是**组网互连（第二个节点加入、
路由转发、SRP/DNS）—— 那需要第二块板。

## 关于打印（**重要**）

`zl build --release` 会把语言层的 `dbg.*` 整段剔除（`spec/stdlib.md` 的编译期开关）⇒
release 档的 ZL 程序**没有**打印能力。所以串口上的状态行由芯片包 `thread.c` 打印
（与 `zigbee.c` 的 `role=coordinator` 同一条先例），而且它打的每个数都是从**下面这几个
语言层入口**读回来的：

[ot] role=leader rloc=0x…. channel=…

本文件的 `loop` 每 2 s 把 `role` / `rloc` / `channel` 取一遍放进 `state`
—— 与 C 侧打印的是同一条取值路径，不是两份各算各的。

## 为什么用 `busy_wait_us` 而不是 `every`

与 `examples/zigbee-c6` 同一条理由：这里不需要定时器 —— 选主与协议栈心跳都在芯片包起的
那个 FreeRTOS 任务里，主循环只要偶尔把状态取回来。少一个依赖少一处风险。


源码：`examples/thread-c6/src/main.zl`


```zl
// ESP32-C6 真机：**Thread（OpenThread）单节点自成一网** —— 判据是串口上的 `role=leader`。
//
// 这条示例要证明的是一条**能看见结果**的链：
//   ① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 `libopenthread.a`（OpenThread 协议栈
//      本体 **＋ ESP port 层**：`esp_openthread_init` / `esp_openthread_launch_mainloop` /
//      `esp_openthread_platform_init` / 91 个 `otPlat*`）与 802.15.4 射频底座
//      （`libieee802154.a` + `libbtbb.a`）链进固件（出处 / commit / 每份 SHA-256 见该包
//      `vendor/idf/SOURCE.md` §2.3）；
//   ② 语言层的 `Thread.start` 真的把协议栈起起来了（`spec/stdlib.json` 的模板 →
//      芯片包 `thread.c` 的 `zl_thread_start`）；
//   ③ 协议栈自己生成数据集、自己选主：单节点最终成为 **leader**（Thread 规范里
//      「唯一的 FTD 自成一个分区」的行为，**不需要对端**）。
//
// ## 为什么"单板也算验证"
//
// Thread 的 leader 是**选出来的**而不是配出来的：一个 FTD 打开 Thread 之后发 MLE
// Advertisement，在选主窗口（约 5 s）里没有收到更好的分区通告就自己当 leader。
// 所以"role=leader"这件事在本机就能完整验到；**没验的是**组网互连（第二个节点加入、
// 路由转发、SRP/DNS）—— 那需要第二块板。
//
// ## 关于打印（**重要**）
//
// `zl build --release` 会把语言层的 `dbg.*` 整段剔除（`spec/stdlib.md` 的编译期开关）⇒
// release 档的 ZL 程序**没有**打印能力。所以串口上的状态行由芯片包 `thread.c` 打印
// （与 `zigbee.c` 的 `role=coordinator` 同一条先例），而且它打的每个数都是从**下面这几个
// 语言层入口**读回来的：
//
//   [ot] role=leader rloc=0x…. channel=…
//
// 本文件的 `loop` 每 2 s 把 `role` / `rloc` / `channel` 取一遍放进 `state`
// —— 与 C 侧打印的是同一条取值路径，不是两份各算各的。
//
// ## 为什么用 `busy_wait_us` 而不是 `every`
//
// 与 `examples/zigbee-c6` 同一条理由：这里不需要定时器 —— 选主与协议栈心跳都在芯片包起的
// 那个 FreeRTOS 任务里，主循环只要偶尔把状态取回来。少一个依赖少一处风险。
import "espressif/esp32c6" as chip

// OpenThread 是单实例（`otInstanceInitSingle`）⇒ `periph` **不写 `on`**（不是一根脚）。
periph ot: Thread

state S = {
  // `start` 的具名状态码：0 = 栈已起。release 档没有 dbg 输出，所以状态码进 state：
  // 失败时主循环停在原地（不重试成死循环、也不假装起来了）。
  rc: u32 = 0,
  // 最近一次读到的角色（芯片包 drivers.h 的 ZL_THREAD_ROLE_*：4 = leader）。
  role: u32 = 0,
  // 本机的 RLOC16（16 位）；还没分配 ⇒ 0。
  rloc: u32 = 0,
  // 当前 802.15.4 信道（11..26）；栈没起 ⇒ 0。
  ch: u32 = 0,
  // 主循环轮数（每 2 s +1）—— 串口上看到它对应的状态行不再变化，说明程序卡住了。
  round: u32 = 0
}

fn main() {
  // ① 起 Thread：NVS → eventfd 的 VFS → `esp_openthread_init` → `esp_openthread_auto_start`
  //    （数据集由协议栈自己生成）→ 起任务跑 main loop。**立刻返回**；选主是异步的，
  //    所以下面主循环里一直把 role/rloc/channel 取回来。
  state.rc = ot.start()
  // 起不来就**停在原地**并把状态码留在 state：不重试成死循环、也不假装成功。
  if state.rc != 0u32 {
    loop {
      busy_wait_us(1_000_000u32)
    }
  }
  // ② 守着：选主完成后 role 变成 4（leader）、rloc 变成非 0、channel 是 11..26 里的一个。
  loop {
    state.role = ot.role()
    state.rloc = ot.rloc()
    state.ch = ot.channel()
    state.round = state.round +% 1u32
    busy_wait_us(2_000_000u32)
  }
}
```


## two-packages

应用包：导入本地依赖包，调用其 pub 函数与常量。
跑法： zl build --run examples/two-packages/src/main.zy


源码：`examples/two-packages/src/main.zl`


```zl
// 应用包：导入本地依赖包，调用其 pub 函数与常量。
// 跑法： zl build --run examples/two-packages/src/main.zy
import "zhul/bluepill" as board
import "example/sensor" as sensor

periph led: Gpio.Output on board.led1
periph lamp: Pwm(hz = 1_000) on board.pwm1

state App = {
  raw: u16 = 30
  adjusted: u16 = 0
  level: sensor.Level = Dim
}

every 100ms {
  state.raw = state.raw +% sensor.SCALE
  state.adjusted = sensor.adjust(state.raw)
  lamp.set(state.adjusted as u8)
  led.set(state.adjusted > 60u16)
  if state.adjusted > 60u16 { state.level = Bright } else { state.level = Normal }
}
```


## w25q64-jedec

winbond/w25q64 的最小示例：SPI1（PA5/PA6/PA7）+ PB12 作片选，读 JEDEC ID，再等 BUSY 落。


源码：`examples/w25q64-jedec/src/main.zl`


```zl
// winbond/w25q64 的最小示例：SPI1（PA5/PA6/PA7）+ PB12 作片选，读 JEDEC ID，再等 BUSY 落。
import "winbond/w25q64" as flash
import "st/stm32f103c8t6" as chip

periph bus: Spi.Master(mode = 0, hz = 1_000_000) on chip.pa5   // PA5 = SPI1 SCK
periph fcs: Gpio.Output on chip.pb12                           // PB12 = 片选（普通输出脚）
// 片选为什么是 PB12 而不是 PA4：PA4 **不在**芯片包的 `[pin.*]` 表里
// （`packages/chip/st/stm32f103c8t6/chip.toml` 只有 17 个脚），写 `on chip.pa4`
// 会被点名 `E2001 芯片包没有该引脚`。PB12 是普通 GPIO 输出，接线时把模块的
// /CS 接到 PB12 即可（SPI1 的 SCK/MISO/MOSI 仍是 PA5/PA6/PA7）。

state S = {
  id: u8[3] = [0u8, 0u8, 0u8],
  sr: u8[1] = [0u8],
  ok: bool = false,
  code: u8 = 0
}

every 1s {
  state.code = flash.verify_jedec(bus, fcs, state.id)
  state.ok = state.code == flash.OK
  if state.ok {
    state.code = flash.wait_ready(bus, fcs, state.sr, flash.POLL_SECTOR)
  } else { }
}
```


## wifi-ap-c6

ESP32-C6 真机：**手机连热点 → 浏览器看网页**（AP + 一条阻塞式 HTTP 应答）。

这条示例要证明的是**整条链**，不只是"打个日志"：
① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 esp-idf v5.1.4 的 WiFi 栈
（esp_wifi / lwIP / FreeRTOS / 闭源射频 blob）链进固件；
② 语言层的 `Wifi.ap_start` / `Wifi.http_serve` 真的发出来（落到 `wifi.c` 的
`zl_wifi_ap_start` / `zl_wifi_http_serve`，模板见 `spec/stdlib.json`）；
③ 手机连上 `ZL-C6` 后打开 `http://192.168.4.1/` 能看到这一页（页面上有芯片名、
热点名、**本次被请求的次数**，以及一个切 GPIO4 的按钮）。

## 凭据：**不进仓库**

`ap_start("ZL-C6", "")` 的两个实参是"热点名"和"空密码"：
· **SSID**：`ZL_WIFI_SSID` 环境变量注入时**以注入为准**（可以盖掉 `ZL-C6`）；
· **密码**：`ZL_WIFI_PASS` 注入时以注入为准；**没注入 ⇒ 开放热点**（无密码）。
所以仓库里**没有任何密码**；要加密热点就在构建时给 `ZL_WIFI_PASS`（8..63 字节）：

ZL_WIFI_PASS='换成你的密码' zl build --release ... examples/wifi-ap-c6/src/main.zl

## 为什么 `http_serve` 是**阻塞**的（不是 `every`）

这条链里的 `main` 跑在 IDF 的 main task 里；`http_serve` 阻塞在 lwIP 的 `accept` 上，
一次服务一个客户端（`listen(1)` + `Connection: close`）—— 手机浏览器对这种响应最省事。
计数用 `state.count` 自增（不用 `every`：C6 的裸机档没有节拍源；IDF 档虽然有节拍了，
但这里根本不需要定时器，少一个依赖少一处风险）。


源码：`examples/wifi-ap-c6/src/main.zl`


```zl
// ESP32-C6 真机：**手机连热点 → 浏览器看网页**（AP + 一条阻塞式 HTTP 应答）。
//
// 这条示例要证明的是**整条链**，不只是"打个日志"：
//   ① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 esp-idf v5.1.4 的 WiFi 栈
//      （esp_wifi / lwIP / FreeRTOS / 闭源射频 blob）链进固件；
//   ② 语言层的 `Wifi.ap_start` / `Wifi.http_serve` 真的发出来（落到 `wifi.c` 的
//      `zl_wifi_ap_start` / `zl_wifi_http_serve`，模板见 `spec/stdlib.json`）；
//   ③ 手机连上 `ZL-C6` 后打开 `http://192.168.4.1/` 能看到这一页（页面上有芯片名、
//      热点名、**本次被请求的次数**，以及一个切 GPIO4 的按钮）。
//
// ## 凭据：**不进仓库**
//
// `ap_start("ZL-C6", "")` 的两个实参是"热点名"和"空密码"：
//   · **SSID**：`ZL_WIFI_SSID` 环境变量注入时**以注入为准**（可以盖掉 `ZL-C6`）；
//   · **密码**：`ZL_WIFI_PASS` 注入时以注入为准；**没注入 ⇒ 开放热点**（无密码）。
// 所以仓库里**没有任何密码**；要加密热点就在构建时给 `ZL_WIFI_PASS`（8..63 字节）：
//
//   ZL_WIFI_PASS='换成你的密码' zl build --release ... examples/wifi-ap-c6/src/main.zl
//
// ## 为什么 `http_serve` 是**阻塞**的（不是 `every`）
//
// 这条链里的 `main` 跑在 IDF 的 main task 里；`http_serve` 阻塞在 lwIP 的 `accept` 上，
// 一次服务一个客户端（`listen(1)` + `Connection: close`）—— 手机浏览器对这种响应最省事。
// 计数用 `state.count` 自增（不用 `every`：C6 的裸机档没有节拍源；IDF 档虽然有节拍了，
// 但这里根本不需要定时器，少一个依赖少一处风险）。
import "espressif/esp32c6" as chip

// WiFi 单实例硬件 ⇒ `periph` **不写 `on`**（WiFi 不是一根脚，见 `spec/stdlib.md` §2.6）。
periph wifi: Wifi

// 页面本身：`const str` 的 `++` 在**编译期**折成一个静态数组（一份 `.rodata`，
// 没有运行期拼接；见 `examples/str-demo`）。`%count%` 是 `http_serve` 唯一的动态替换点
// （7 字节标记 → 计数的十进制），其它字节原样发出去。
const PAGE: str = "<!DOCTYPE html>\r\n" ++
  "<html lang=\"zh-CN\"><head><meta charset=\"utf-8\">\r\n" ++
  "<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\r\n" ++
  "<title>ZL-C6</title>\r\n" ++
  "<style>body{font-family:-apple-system,Segoe UI,Roboto,sans-serif;margin:0;padding:24px;" ++
  "background:#0f172a;color:#e2e8f0}h1{font-size:22px;margin:0 0 4px}" ++
  ".sub{color:#94a3b8;font-size:13px;margin-bottom:18px}" ++
  "table{border-collapse:collapse;margin:12px 0 18px}td{padding:6px 10px;border-bottom:1px solid #1e293b;" ++
  "font-size:14px}td.k{color:#94a3b8}" ++
  "b{color:#38bdf8;font-size:20px}" ++
  "a.btn{display:inline-block;padding:10px 16px;border-radius:8px;background:#2563eb;color:#fff;" ++
  "text-decoration:none;font-size:15px}a.btn:active{background:#1d4ed8}" ++
  "footer{margin-top:22px;color:#64748b;font-size:12px}</style></head>\r\n" ++
  "<body>\r\n" ++
  "<h1>zhul ZL · ESP32-C6</h1>\r\n" ++
  "<div class=\"sub\">RISC-V RV32IMAC · Wi-Fi 6 · 16 MiB Flash · CH343 串口</div>\r\n" ++
  "<table>\r\n" ++
  "<tr><td class=\"k\">芯片</td><td>ESP32-C6-N16</td></tr>\r\n" ++
  "<tr><td class=\"k\">热点</td><td>ZL-C6（本机 AP，192.168.4.1）</td></tr>\r\n" ++
  "<tr><td class=\"k\">固件</td><td>esp-idf v5.1.4 WiFi 栈 + ZL 语言层</td></tr>\r\n" ++
  "</table>\r\n" ++
  "<div>本页第 <b>%count%</b> 次被请求</div>\r\n" ++
  "<p><a class=\"btn\" href=\"/led\">切换 GPIO4</a></p>\r\n" ++
  "<footer>每次刷新 +1；按钮走 /led（先切 GPIO4 再回这一页）。</footer>\r\n" ++
  "</body></html>\r\n"

state S = {
  // 页面被请求的次数（每次 `http_serve` 返回后 +1）。页面上看到的就是它。
  count: u32 = 0,
  // `ap_start` 的具名状态码：0 = 成功。release 档没有 dbg 输出，所以状态码进 state，
  // 失败时主循环仍然停在原地（不静默退出、也不假装热点起来了）。
  rc: u32 = 0,
  // `http_serve` 每次的返回码（0 = 服务完一次）。留着便于调试器/后续串口输出。
  served: u32 = 0
}

fn main() {
  // ① 开热点。凭据优先级见文件头（注入 > 实参；密码空 = 开放热点）。
  state.rc = wifi.ap_start("ZL-C6", "")
  // 起不来就**停在原地**并把状态码留在 state：不重试成死循环刷日志、也不假装成功。
  if state.rc != 0u32 {
    loop {
      busy_wait_us(1_000_000u32)
    }
  }
  // ② 阻塞服务：accept → GET → 回页面 → 关连接。一次一个客户端。
  state.count = 0
  loop {
    state.count = state.count +% 1u32
    state.served = wifi.http_serve(PAGE, state.count)
  }
}
```


## wifi-scan

ESP32-C3 真机：**真的调 WiFi**（esp-idf 的 esp_wifi 栈）—— 扫一遍 AP，把 SSID/RSSI/信道
从串口打出来；构建期注入了凭据就顺带 join + 报 IP/RSSI，最后断开。

这条示例要证明的是**语言层**：`Wifi.scan(...)` / `join(...)` / `ip()` / `rssi()` /
`disconnect()` 都从 ZL 里发出来，落到芯片包 `espressif/esp32c3` 的 `wifi.c`
（`spec/stdlib.json` 的 `Wifi` 种类 → cgen 模板 → `zl_wifi_*`）。启动链（IDF 的
`call_start_cpu0` → FreeRTOS → `app_main` → ZL 的 `main`）在上一轮已经打通。

**凭据绝不写在这里**：`join("", "")` 传的是**空字符串**（长度 0）⇒ 真正的 SSID/密码
由**构建期**环境变量 `ZL_WIFI_SSID` / `ZL_WIFI_PASS` 注入
（`zl build` 编成 `-DZL_WIFI_SSID="…"`）。没注入时 `join` 返回
`ZL_WIFI_ERR_NO_CRED(1)` 并在串口点名「未注入凭据」，**不内置任何默认凭据**。
用法与证据见同目录 README。


源码：`examples/wifi-scan/src/main.zl`


```zl
// ESP32-C3 真机：**真的调 WiFi**（esp-idf 的 esp_wifi 栈）—— 扫一遍 AP，把 SSID/RSSI/信道
// 从串口打出来；构建期注入了凭据就顺带 join + 报 IP/RSSI，最后断开。
//
// 这条示例要证明的是**语言层**：`Wifi.scan(...)` / `join(...)` / `ip()` / `rssi()` /
// `disconnect()` 都从 ZL 里发出来，落到芯片包 `espressif/esp32c3` 的 `wifi.c`
// （`spec/stdlib.json` 的 `Wifi` 种类 → cgen 模板 → `zl_wifi_*`）。启动链（IDF 的
// `call_start_cpu0` → FreeRTOS → `app_main` → ZL 的 `main`）在上一轮已经打通。
//
// **凭据绝不写在这里**：`join("", "")` 传的是**空字符串**（长度 0）⇒ 真正的 SSID/密码
// 由**构建期**环境变量 `ZL_WIFI_SSID` / `ZL_WIFI_PASS` 注入
// （`zl build` 编成 `-DZL_WIFI_SSID="…"`）。没注入时 `join` 返回
// `ZL_WIFI_ERR_NO_CRED(1)` 并在串口点名「未注入凭据」，**不内置任何默认凭据**。
// 用法与证据见同目录 README。
import "air2m/core_esp32c3" as board

periph console: Uart(baud = 115_200) on board.uart1
periph dbg: Dbg on console
periph wifi: Wifi

state S = {
  // 扫描结果缓冲。`ssids` 的每格是 33 字节（32 字节 SSID + NUL，见 `drivers.h` 的
  // `ZL_WIFI_SSID_STRIDE`）⇒ 10 个 AP = 330 字节。语言层拿到的是**真的字节**，
  // 不只是"打了个日志"。
  ssids: u8[330] = 0,
  rssis: i16[10] = 0,
  // `out_n`：本次写入的 AP 数（`u32[1]`，out 参数在 ZL 里就是数组）
  n: u32[1] = 0,
  // 状态码也放进 state：release 档会整段剔除 `dbg.*`，**调用本身不能跟着消失**
  // （否则 `--release` 的镜像里根本没有 ip/rssi 的调用，等于没验证语言层接线）
  st: u32 = 0,
  joined: u32 = 0,
  ip: u32 = 0,
  rssi: i32 = 0,
  disco: u32 = 0,
  // 心跳计数：真板上「完全没有输出」时，用它区分「程序没跑起来」与「跑了但控制台不对」。
  // release 档 `dbg.*` 整段剔除 ⇒ 心跳行只在 debug 档可见（与上面的 `st` 同一个理由）。
  tick: u32 = 0,
}

fn main() {
  // 第一行**可识别前缀**：把「程序没跑起来」与「跑起来了但控制台不对」区分开。
  // 注意：`--release` 档在降级阶段把 `dbg.*` **整段剔除**（`crates/zl-mir`），所以这一行
  // 只有 **debug 档**发得出来；release 档的最早输出是 C 侧那句
  // `ZL: boot ok (app_main reached; console = USB Serial/JTAG)`
  // （`vendor/idf/src/zl_esp_app.c` 的 `zl_boot_banner()`，不受档位影响 —— 它就是为此加的）。
  dbg.println("ZL: boot ok (zl_main)")
  dbg.println("[ZL] app_main reached: idf startup + clang + rust-lld OK")
  dbg.println("[ZL] Wifi.scan：扫一遍（串口上的 ssid/rssi/ch 由芯片 HAL 打）")
  state.st = wifi.scan(inout state.ssids, inout state.rssis, inout state.n, 10u32)
  dbg.println("[ZL] scan 状态码 =", state.st, "（0 = 成功）")
  dbg.println("[ZL] AP 数 =", state.n[0])
  // 把 HAL 写回来的 dBm 从**语言层**再打一遍：这批数字来自 state.rssis（out 参数真的填了）
  for i in 0u32..10u32 {
    if i < state.n[0] {
      dbg.println("[ZL]   #", i, " rssi(dBm) =", state.rssis[i])
    }
  }
  if state.st == 0u32 {
    dbg.println("[ZL] Wifi.join：凭据走构建期注入（ZL_WIFI_SSID / ZL_WIFI_PASS）")
    state.joined = wifi.join("", "")
    dbg.println("[ZL] join 状态码 =", state.joined)
    if state.joined == 0u32 {
      state.ip = wifi.ip()
      state.rssi = wifi.rssi()
      dbg.println("[ZL] ip =", state.ip, " rssi =", state.rssi)
      state.disco = wifi.disconnect()
      dbg.println("[ZL] disconnect 状态码 =", state.disco)
    }
  }
  // `main` 返回会让 IDF 的 main task 退出（平台会 abort/复位）⇒ 打印完停在原地。
  //
  // 停在这里的同时**每秒打一行心跳**（`ZL: alive t=N`）：真板上把「程序没跑起来」与
  // 「跑起来了但控制台不对/输出被丢掉」分开 —— 这两件事以前只看「有没有字节」是分不清的。
  // 打开串口晚于开机也没关系：心跳会一直来。release 档 `dbg.*` 整段剔除 ⇒ 心跳只在
  // debug 档可见（release 档的最早输出是 C 侧那句 `ZL: boot ok (app_main reached; …)`）。
  loop {
    busy_wait_us(1_000_000u32)
    state.tick = state.tick +% 1u32
    dbg.println("ZL: alive t=", state.tick)
  }
}
```


## zigbee-c6

ESP32-C6 真机：**Zigbee 协调器（ZC）自建网络** —— 单板自成一网。

这条示例要证明的是一条**能看见结果**的链：
① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把同一 commit 的三份 Zigbee 归档
（`libesp_zb_api_zczr.a` = `esp_zb_*` API、`libzboss_stack.zczr.a` = ZBOSS 协议栈、
`libzboss_port.a` = ESP 平台移植层）链进固件（出处 / commit / 每份 SHA-256 见该包
`vendor/idf/SOURCE.md` §2.3）；
② 语言层的 `Zigbee.start_coordinator` 真的把协议栈起起来了
（`spec/stdlib.json` 的模板 → 芯片包 `zigbee.c` 的 `zl_zigbee_start_coordinator`）；
③ 协议栈自己挑了信道、形成了网络：串口打印的 `pan=0x…` / `channel=…` / `short=0x0000`
三个值都是**从协议栈读回**的（`esp_zb_get_pan_id` / `esp_zb_get_current_channel` /
`esp_zb_get_short_address`），不是我们编的常数。

## 为什么"单板也算验证"

Zigbee 的协调器**不需要对端**就能完成 network formation：它自己扫描 11..26 找一个空闲信道、
随机取一个 PAN ID、把短地址定成 0x0000（规范里协调器的固定短地址）。所以"网形成了"这件事
在本机就能完整验到；**没验的是**"另一个节点加进来"（那需要第二块板或一个 Zigbee 网关）。

## 为什么用 `busy_wait_us` 而不是 `every`

与 `examples/ble-advertise-c6` 同一条理由：这里不需要定时器 —— 建网与协议栈心跳都在
芯片包起的那个 FreeRTOS 任务里，主循环只要偶尔把状态取回来。少一个依赖少一处风险。


源码：`examples/zigbee-c6/src/main.zl`


```zl
// ESP32-C6 真机：**Zigbee 协调器（ZC）自建网络** —— 单板自成一网。
//
// 这条示例要证明的是一条**能看见结果**的链：
//   ① 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把同一 commit 的三份 Zigbee 归档
//      （`libesp_zb_api_zczr.a` = `esp_zb_*` API、`libzboss_stack.zczr.a` = ZBOSS 协议栈、
//      `libzboss_port.a` = ESP 平台移植层）链进固件（出处 / commit / 每份 SHA-256 见该包
//      `vendor/idf/SOURCE.md` §2.3）；
//   ② 语言层的 `Zigbee.start_coordinator` 真的把协议栈起起来了
//      （`spec/stdlib.json` 的模板 → 芯片包 `zigbee.c` 的 `zl_zigbee_start_coordinator`）；
//   ③ 协议栈自己挑了信道、形成了网络：串口打印的 `pan=0x…` / `channel=…` / `short=0x0000`
//      三个值都是**从协议栈读回**的（`esp_zb_get_pan_id` / `esp_zb_get_current_channel` /
//      `esp_zb_get_short_address`），不是我们编的常数。
//
// ## 为什么"单板也算验证"
//
// Zigbee 的协调器**不需要对端**就能完成 network formation：它自己扫描 11..26 找一个空闲信道、
// 随机取一个 PAN ID、把短地址定成 0x0000（规范里协调器的固定短地址）。所以"网形成了"这件事
// 在本机就能完整验到；**没验的是**"另一个节点加进来"（那需要第二块板或一个 Zigbee 网关）。
//
// ## 为什么用 `busy_wait_us` 而不是 `every`
//
// 与 `examples/ble-advertise-c6` 同一条理由：这里不需要定时器 —— 建网与协议栈心跳都在
// 芯片包起的那个 FreeRTOS 任务里，主循环只要偶尔把状态取回来。少一个依赖少一处风险。
import "espressif/esp32c6" as chip

// Zigbee 栈单实例（一颗芯片一个 ZBOSS）⇒ `periph` **不写 `on`**（不是一根脚）。
periph zig: Zigbee

state S = {
  // `start_coordinator` 的具名状态码：0 = 栈起来了。release 档没有 dbg 输出，所以状态码
  // 进 state：失败时主循环停在原地（不重试成死循环、也不假装建了网）。
  rc: u32 = 0,
  // 最近一次读到的角色（芯片包 drivers.h 的 ZL_ZIGBEE_ROLE_*：1 = 协调器）。
  role: u32 = 0,
  // 形成网络后的 PAN ID；还没形成 ⇒ 0。
  pan: u32 = 0,
  // 形成网络后的信道（11..26）；还没形成 ⇒ 0。
  ch: u32 = 0,
  // 主循环轮数（每 2 s +1）—— 串口上看到它就不再增长，说明程序卡住了。
  round: u32 = 0
}

fn main() {
  // ① 起协调器：初始化 ZBOSS → 注册端点（Basic + Identify）→ 起栈 → 发 BDB 建网请求。
  //    **立刻返回**（协议栈心跳在它自己的任务里跑）；建网是异步的，所以下面主循环里
  //    一直把 role/pan/ch 取回来。
  state.rc = zig.start_coordinator()
  // 起不来就**停在原地**并把状态码留在 state：不重试成死循环、也不假装成功。
  if state.rc != 0u32 {
    loop {
      busy_wait_us(1_000_000u32)
    }
  }
  // ② 守着：建网完成后 role 变成 1（协调器）、pan/ch 变成非 0。
  loop {
    state.role = zig.role()
    state.pan = zig.pan_id()
    state.ch = zig.channel()
    state.round = state.round +% 1u32
    busy_wait_us(2_000_000u32)
  }
}
```


## 相关

- [安装与第一个程序](/guide/getting-started)
- [构建、烧写与调试](/guide/build-and-flash)
