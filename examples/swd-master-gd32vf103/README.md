# swd-master-gd32vf103 —— 纯 ZL 的 bit-bang SWD 主机（`docs/23 §7.2`）

**这是 D3「自研 SWD 调试器」的 M1**：不依赖 `probe-rs` / OpenOCD / ST-Link，**用 ZL 自己**
把 ADIv5 的位时序打到 GPIO 上，读回目标的 **DPIDR**（`docs/23 §1.2` 定的 M1 判据）。
`crates/zl-swd` 是同一套协议的 Rust 协议层（离线可测）；本示例是它的**纯 ZL bit-bang 版**，
两边用同一套 `SwdPins` 原语、**逐条动作对拍**（见下面「离线验收」）。

## 1 接线

| GD32VF103CBT6 | 目标 | 说明 |
| --- | --- | --- |
| **PA0** | SWCLK | 推挽输出（`Gpio.Output`），只打边沿 |
| **PA1** | SWDIO | **开漏**（`Gpio.OpenDrain`）；**必须外接 4.7k~10k 上拉到 3.3 V** |
| GND | GND | 共地（必须） |
| **PA9** | USB-TTL 的 RX | USART0_TX，115200 8N1，打印结果 |

**为什么 SWDIO 必须开漏**：写 1 = **释放**总线（靠外部上拉成高）、写 0 = 拉低。推挽输出高、
目标同时拉低就是**抢线**（对灌电流），不是"时序差一点"。芯片包侧的出处：GD32VF103
User Manual Rev1.5 §7.1 p.101（每根 GPIO 都能推挽/开漏）＋ §7.5.1 p.112-113（`CTL=01` 开漏、
`MD=10` 2 MHz ⇒ 4 位 `0x6`）＋ §7.5.3 p.114（读回走 `ISTAT`）。

## 2 运行与判读

```bash
# ① 构建（仓库根；需要带 riscv32 后端的 clang）
/opt/homebrew/opt/llvm/bin/clang   # 本机路径；没有就跳过 clang 参数
target/debug/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang examples/swd-master-gd32vf103/main.zl

# ② 烧写（真机延后：板子在公司 ✗，`docs/23 §7.5`）；路径是 `target/zl-build/…/app.hex`
# ③ 串口（115200 8N1）——成功的形状：
#   SWD-MASTER
#   DPIDR=0x6BA02477 P=1      ← 数值随目标不同；关键是"能读出一个 32 位值"
```

判读表（原始现象，不是"应该"）：

| 串口看到 | 含义 |
| --- | --- |
| `SWD-MASTER` | `fn main` 跑到了、USART0 通了（**与 SWD 无关**的第一步）|
| `DPIDR=0x…` | line reset、8 bit 请求、turnaround、ACK=OK、32 bit + parity 全部走通 |
| `ACK-ERR` | 位时序打出去了，但目标回的 ACK 不是 `001`。**先查 SWDIO 上拉**（最常见）、再查 SWCLK/SWDIO 是否接反、共地 |
| 什么都没有 | 程序没跑到 `fn main`（时钟/USART 层）——与 SWD 无关 |

`DPIDR` 的典型形状（ADIv5 §5.2.2）：bit0 = `dpversion`（应为 1）、bit1..11 = `DESIGNER`
（Arm = `0x23B`）。所以若读到的是一个"全 0 / 全 1"的值，说明位采样落在了错误的窗口里
（上拉、接线、或目标没上电复位）。

## 3 位时序（与 `crates/zl-swd` 的 `read_dpidr` **逐拍同构**）

```
line reset:  SWDIO 释线，连续 56 个 SWCLK（ADIv5 §5.4.2 要求 ≥50）
请求 8 bit:  0xA5 = 读 DP 的 DPIDR@0x0（LSB first；Start=1 APnDP=0 RnW=1 A=00 parity=1 Stop=0 Park=1）
turnaround:  主机释线 + 空一个完整时钟（把总线交给目标）
ACK 3 bit:   001 = OK / 010 = WAIT / 100 = FAULT（LSB first）
turnaround:  再一次
数据 33 bit: 32 bit DPIDR + 1 bit 偶校验（LSB first）
```

半时钟 = `busy_wait_us(1)` ⇒ SWCLK ≈ 500 kHz（偏慢是安全方向；`docs/23 §7.1` 的精度注记）。
**纯忙等**，不用 `every`/调度器 ⇒ 上界可控。

## 4 离线验收（不需要真板的部分，已做 ✓）

`crates/zl/tests/swd_master_gd32vf103.rs` 三条测试：
1. **产物形状**：真能出 rv32imac 的 ELF；**未定义符号 0 个**；符号表里有
   `zl_gpio_init_pin_od`（开漏真的落地）与 `zl_delay_us`（`busy_wait_us` 真的落地）；
   生成 C 里 `zl_pin_od[]` **只有 SWDIO 那一位是 1**。
2. **位序列逐条对拍**（§7.2 的验收判据）：把**同一份生成 C 在宿主上真跑**（假芯片驱动
   记录每一次 SWCLK/SWDIO，假目标按队列回 `ACK=001` + DPIDR + parity），再把动作序列与
   `zl_swd::read_dpidr`（参考实现）**逐条比对**。当前结果：
   `OD_INIT=1 PP_INIT=1 DELAYS=204 TARGET_CONSUMED=36/36`，轨迹**完全一致**，
   串口打印 `DPIDR=0x6BA02477 P=1`（正是假目标给的值）。
   *一处归一*：参考侧的 `swdio_out(true)`（推挽驱动高）与 `swdio_in()` 都归一成"释放"
   （开漏不能主动拉高）—— 与真实电气语义一致，测试里有注释。
3. **协议常量对拍**：示例里手写的 `0xA5` / `56` / `1` 必须与 `zl_swd` 独立算出来的一致
   （防"两份协议事实各写一份、改一边忘另一边"）。

跑法：

```bash
cargo test -p zl --test swd_master_gd32vf103
```

## 5 未验证（如实登记）✗

- **真板**：SWDIO 外部上拉、500 kHz 下目标的采样余量、"目标真的回 DPIDR" —— 本机没有
  第二块板 / 逻辑分析仪可测（`docs/23 §7.5` 登记为延后）。
- **JTAG→SWD 切换序列**（`0xE79E`）**没有**做：只在"目标还停在 JTAG 状态"时需要；
  与 `zl-swd` 的 `read_dpidr` 现状一致，留给 M2。
- **没有** AP 访问 / halt / 断点 / SWD 写事务 —— 那些是 M2..M5。

## 6 相关文件

| 文件 | 作用 |
| --- | --- |
| `main.zl` | 本示例（纯 ZL 位时序 + 串口打印）|
| `crates/zl-swd/src/lib.rs` | 协议层（`SwdPins` / `line_reset` / `read_dpidr` / `Ack`），15 条测试 |
| `crates/zl/tests/swd_master_gd32vf103.rs` | 离线验收（产物形状 / 位序列对拍 / 常量对拍）|
| `crates/zl/tests/fixtures/swd_gd32vf103_host_fake.c` | 宿主夹具：假芯片驱动 + 假 SWD 目标 + 轨迹记录 |
| `packages/chip/gigadevice/gd32vf103cbt6/` | 开漏输出的芯片实现（`zl_gpio_init_pin_od`）与出处 |
