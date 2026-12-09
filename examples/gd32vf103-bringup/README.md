# GD32VF103CBT6 真板 P0 二分固件：`fn main` 里只做 GPIO 忙等翻转

**这不是示例，是二分工具。** 它只回答一个二值问题：**程序到底有没有跑到 `fn main`？**

## 1 为什么要这一档

`examples/gd32vf103-hello` 烧进真板后，串口 **12 秒 0 字节**（用户实测，115200 8N1 已用
termios 确认）。"0 字节"有两个互斥的解释，靠看输出分不开：

| 解释 | 含义 |
| --- | --- |
| ① 没到 `fn main` | `zl_main` 里的 `zl_clock_init()` / `zl_rt_init()` / `zl_uart_pins_init()` 某一处停住了（`zl_panic` 是死循环） |
| ② 到了 `fn main`，但一个字节都发不出去 | USART0 的时钟门控 / 引脚复用 / 帧格式 / 发送路径有问题 |

本固件把 **UART 与调度器整条拿掉**：`fn main` 里只有一个计数循环 + 写一个 GPIO。
能看见它跳 ⇒ ① 被排除；看不见 ⇒ ① 成立。**没有第三种解释**（这两条路之外的代码
一行都不执行）。

## 2 为什么翻 PA9 而不是 PD0

任务书里写的是 PD0。**芯片包 `[pin.*]` 里没有 PD0**：`SOURCE` §3 记的是"从 Datasheet Rev2.3
Table 2-6 抽出 28 脚，未进表的是 PA13/PB7/PB9/PB11 与 PC13..PC15"。语言层写
`on chip.pd0` 会直接编译报错，而"补一条 `[pin.pd0]`"必须先有手册出处 —— 本轮拿不到
（产品页只说 I/O 上限 37，28+4+3+2 = 37 只是**能对上**，不是逐脚出处的原文）⇒ **不补、不猜**。

改用 **PA9** 的三个理由：

1. 它在表里（`caps` 含 `Gpio.Output`），不需要新增任何硬件事实；
2. 它**已经接到 USB-TTL 的 RX**（用户实测接线：RX←PA9 / TX→PA10 / GND 共地）
   ⇒ 它的跳变**本机自己能采**，不必靠人看灯或读表；
3. 它同时是"实验 3（信号与时钟）"要量的那根脚 ⇒ 一次烧写答两问。

## 3 节奏：为什么是"每迭代写一次 + 第 16 位取反"

```zl
fn main() {
  let i: u32 = 0
  loop {
    i = i + 1u32
    led.set((i and FLIP) != 0u32)   // FLIP = 0x0001_0000
  }
}
```

* **每迭代写一次引脚**是循环里**唯一的副作用** ⇒ 编译器既不能把循环当死代码删掉
  （`-O2` 的 LoopDeletion 会删"结果没人用且没有副作用"的空循环），也不能闭式求出迭代次数；
* 引脚值取计数器的**第 16 位** ⇒ 每 2^16 次迭代翻转一次。

迭代开销是**数出来的**（不是估的）：`llvm-objdump -d app.elf` 的循环体是

```text
080000ba: slli a1, s0, 0xf      # 第 16 位
080000be: srli a1, a1, 0x1f
080000c0: li   a0, 0x0
080000c2: jal  0x8000106 <zl_gpio_set>   # 19 条
080000c4: addi s0, s0, 0x1
080000c6: j    0x80000ba
```

`zl_gpio_set` 19 条 + `zl_gpio_hook` 4 条 + `zl_gpio_write_pin` 30 条 + 循环本身 2 条
≈ **55 条指令/迭代** ≈ 65..70 周期（N200 顺序核，load 2 周期、分支 1..3）⇒
`2^16 × 70 / 8 MHz ≈ 0.57 s` 半周期 ⇒ **≈0.9 Hz 方波**。

**不用 `busy_wait_us` / `us_now`**：这颗芯片包的 `drivers.h` 没有 `zl_chip_us_now` /
`zl_delay_us`，用了是 C 编译期 `#error`（见 `docs/15` §S60 与 `spec/stdlib.md` §1.3）。

## 4 判据（三条通道，任一条成立即可下结论）

| 通道 | "PA9 在跳"的原始现象 |
| --- | --- |
| 本机采串口（`read_timeline.py`） | `TOTAL_BYTES` 明显 > 0，且 50 ms 一格的时间线上**成片出现 / 成片为空交替**（PA9 低的半周期里 USB-TTL 接收端持续帧错误） |
| 万用表（直流电压档，黑笔 GND） | PA9 在 **≈3.3 V ↔ ≈0 V** 之间慢摆（不是稳定值） |
| USB-TTL 板上的 RX 指示灯 | 约 1 Hz 闪 |

反过来，**三种"静止"读数各自还多告诉一件事**：

| PA9 读数 | 说明 |
| --- | --- |
| 稳定 **≈0 V** | `zl_pins_init()` 已经把 PA9 配成推挽输出且输出锁存为 0 ⇒ **已经过了 `zl_uart_pins_init()` 与安装钩子那段**，停在这一句与循环的第一次拉高之间 |
| 稳定 **≈3.3 V**（或悬空读数） | 连 `zl_pins_init()` 都没到 ⇒ 停在 `zl_clock_init()` / `zl_rt_init()` 里 |
| 0 字节 + 上面两种之一 | 见对应行；**不要**下"UART 驱动坏了"的结论 |

## 5 构建 / 烧写 / 读

```console
$ cd examples/gd32vf103-bringup
$ ../../target/debug/zl build --release --rebuild --target zhul/rv32imac \
      --cc /opt/homebrew/opt/llvm/bin/clang main.zl
# ⇒ target/zl-build/rv32imac-release-main/app.bin
```

烧写要**人手进引导**（软件拉不了 BOOT0，UM Rev1.5 §1.4 Table 1-3 p.29：BOOT1=0 且
BOOT0=1 时复位进 Boot loader；引脚电平在复位后 CK_SYS 的第 4 个上升沿采样）：

1. BOOT0 拉高到 3.3 V（BOOT1 保持低）→ 按一下 RESET；
2. `bash p0-poll.sh 20` —— 它反复试 sync，成功就自动 `flash → verify → reset(Go) → 读 20 秒`；
3. 或者手动：`zl probe flash … && zl probe verify … && zl probe reset …`，
   再 `python3 read_timeline.py /dev/cu.usbserial-1110 20`。

`p0-poll.sh` 必须在**示例目录**里跑（`zl` 从最近的 `zl.toml` 解析芯片包；在仓库根跑会
`E9320 missing=chip-package`，实测）。
