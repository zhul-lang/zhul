# GD32VF103CBT6 串口打招呼（USART0 TX=PA9，115200 8N1）

这块 GD32VF103CBT6 真板**没有原理图、没有 SWD**，本轮之前烧进去的固件唯一能观察的是
"灯/万用表"，而失败时（不闪、不亮）根本分不清是时钟没起、GPIO 没配、节拍没跑还是
调度器没进。**串口是这块板上唯一的可观测输出**：USB-TTL 的 **RX ← PA9（USART0_TX）**、
**TX → PA10（USART0_RX）**、**GND ↔ GND**。

本示例只做一件事：上电后从 PA9 打两行字。

| 时机 | 输出（原始字节，含 CRLF） | 证明什么 |
| --- | --- | --- |
| `fn main` 第一行 | `ZL-BOOT-OK\r\n`（12 字节：`5A 4C 2D 42 4F 4F 54 2D 4F 4B 0D 0A`） | CPU 在跑、`zl_chip_clock_init` 没停机、GPIO 复用与 USART0 8N1 配置成功、`fn main` 真的被调用 |
| `every 1s` | `ZL-ALIVE\r\n`（10 字节：`5A 4C 2D 41 4C 49 56 45 0D 0A`），每秒一行 | SysTimer 节拍 / ECLIC 中断 / 调度器都在跑 |

**判读**：

* 两行都出现 ⇒ CPU / 时钟 / GPIO / USART0 / 中断 / 调度器**整条链**都通。
* 只有 `ZL-BOOT-OK`、没有 `ZL-ALIVE` ⇒ 串口没问题，**节拍或调度器**没跑（ECLIC/SysTimer）。
* **一个字节都没有** ⇒ 程序在打印之前就停了。按 §5 的二分表往更早的位置加打印，
  不要先怀疑 USB-TTL（先确认接线与波特率，再用回环/示波器排除线）。

## 1 硬件事实（逐条有出处）

* **PA9 = USART0_TX、PA10 = USART0_RX**：GD32VF103 User Manual Rev1.5 **Table 7-6 p.108**
  的 `USART0_REMAP = 0` 行；GD32VF103 Datasheet Rev2.3 **Table 2-6 印刷 p.30**（LQFP48
  第 30 / 31 脚）。
* **USART0 基址 `0x4001 3800`**：UM **§16.4 p.324**。
* **`RCU_APB2EN` 的 USART0EN = bit14**（寄存器 @offset 0x18）：UM **§5.3.7 p.82**。
* **USART0 挂 APB2**，APB2 预分频复位 /1 ⇒ `PCLK2 = CK_SYS`：UM **Figure 5-2 p.63**。
* **8N1**：`CTL0.WL=0`（8 位）、`PCEN=0`（无校验）、`CTL1.STB=00`（1 停止位）——
  UM **§16.4.4 p.327-328** / **§16.4.5 p.329**。
* **波特率**：`USARTDIV = PCLK2/(16×Baud)`，`BAUD = INTDIV[15:4] + FRADIV[3:0]` ——
  UM **§16.3.2 p.312 式(16-1)** / **§16.4.3 p.326-327**。8 MHz / 115200 ⇒
  `BAUD = round(8e6/115200) = 69 = 0x45`（INTDIV=4、FRADIV=5 ⇒ 线上 115942，误差 +0.64%）。
* **GPIO 复用**：每脚 4 位 = `MD[1:0]` + `CTL[1:0]`；AFIO 推挽 50 MHz = `0xB`、
  浮空输入 = `0x4` —— UM **§7.5.1 p.111-113**。

**与 STM32F103 的关系**：两颗是同代 IP，`STAT`/`BAUD`/`CTL0`/`CTL1` 的位号**数值相同**
（TBE=7、TC=6、RBNE=5、UEN=13、TEN=3、REN=2；BAUD 的分数编码也相同），所以芯片包的写法
直接复用 STM32F103 那一套。**唯一的行为差别**是 GD 的 UM 明确写着
「The software must not write this register when the USART is enabled (UEN=1)」（p.326）
⇒ `zl_uart_set_baud_pin` 先等 `TC`、清 `UEN`、写 `BAUD`、再恢复 `CTL0`（STM32F1 是直接写 BRR）。

## 2 构建

```console
$ cd examples/gd32vf103-hello
$ ../../target/debug/zl build --release --rebuild --target zhul/rv32imac \
      --cc /opt/homebrew/opt/llvm/bin/clang main.zl
# ⇒ target/zl-build/rv32imac-release-main/app.bin
```

时钟来自板级包 `gigadevice/gd32vf103cbt6_core` 的 `[clock]`（8 MHz 晶振 → HXTAL 直连
8 MHz；HXTAL 不起振时芯片包回退 IRC8M 8 MHz）。**没有 `[clock]` 就构建期 `E9104`**
（SysTimer 计数 = 核心时钟 / 4）。

## 3 烧写（我们自己的串口引导链路）

```console
$ ../../target/debug/zl probe flash target/zl-build/rv32imac-release-main/app.bin \
      --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
$ ../../target/debug/zl probe verify target/zl-build/rv32imac-release-main/app.bin \
      --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
$ ../../target/debug/zl probe reset \
      --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
```

### 需要人做的一步：进引导（软件拉不了 BOOT0）

依据：UM Rev1.5 **§1.4 Table 1-3 p.29** —— `Boot1=0` 且 `Boot0=1` ⇒ Boot loader；
引脚电平在**复位后 CK_SYS 的第 4 个上升沿**采样一次。

1. 接线：USB-TTL 的 **RX ← PA9**、**TX → PA10**、**GND 共地**。
2. **BOOT0 拉高到 3.3 V**（板上有 BOOT 键就按住）；**BOOT1 保持低**。
3. 保持 BOOT0 高，**按一下 RESET**（或断电重上电）。之后 BOOT0 可以松开。
4. 先跑 `flash` → 再跑 `verify`（应 `mismatches = 0`）→ 最后 `reset`（`Go 0x08000000`）；
   `reset` 之后芯片离开引导、开始执行 Flash 里的程序。

## 4 读串口（原始字节）

`reset` 之后用 8N1 / 115200 读 5–10 秒。仓库里现成的脚本按 `select` 读原始字节：

```console
$ python3 - <<'PY'
import os, select, termios, time
fd = os.open("/dev/cu.usbserial-1110", os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
attrs = termios.tcgetattr(fd)
attrs[2] = termios.CS8 | termios.CREAD | termios.CLOCAL   # 8N1、无流控
attrs[4] = attrs[5] = termios.B115200
termios.tcsetattr(fd, termios.TCSANOW, attrs)
buf = b""
end = time.time() + 10
while time.time() < end:
    r, _, _ = select.select([fd], [], [], 0.5)
    if r:
        buf += os.read(fd, 4096)
os.close(fd)
print("raw hex:", buf.hex(" "))
print("text:", repr(buf))
PY
```

**期望**：`text: b'ZL-BOOT-OK\r\nZL-ALIVE\r\nZL-ALIVE\r\n…'`（`fn main` 之后
调度循环的 tick 0 就可能先打一行 `ZL-ALIVE`，最迟 1 秒内出现；之后每秒一行）。
判断只看字节，不看终端是否"显示正常"。

> 注意：GD 的 **ROM 引导**用 **8E1**（AN027 Table 3-1 p.7），退出引导后我们的应用是
> **8N1**。如果你的串口工具在 `reset` 之后仍停在 8E1，会看到"有字节但全是乱码/帧错"——
> 先把串口重开成 8N1 再读。

## 5 「一个字节都没有」时的二分表

不要先怀疑 USB-TTL：先确认 ①`/dev/cu.usbserial-*` 存在 ②RX/TX 交叉接对 ③GND 共地
④应用是 8N1、引导是 8E1（别混）。然后按"打印点往前挪"的顺序二分（每次只改一处、重烧）：

| 打印点 | 放在哪 | 能区分什么 |
| --- | --- | --- |
| P0 | `fn main` 第一行（本示例） | 时钟 + GPIO + USART0 + `fn main` 全通 |
| P1 | `zl_chip_clock_init` **之后立刻**（C 侧 `zl_uart_*` 直接调，或语言层最早的任务） | 时钟初始化没停机；P0 没了 ⇒ USART0 配置/`fn main` 调用 |
| P2 | `zl_chip_clock_init` 的**每个分支**（HXTAL 成功 / 回退 IRC8M / 两路失败前） | 停在哪一路时钟 |
| P3 | `zl_rt_init()` 之后、`zl_fn_main()` 之前（C 侧） | SysTimer/ECLIC 初始化是否挂住（P3 有、P0 无 ⇒ 节拍初始化之后停） |

芯片包的 `zl_panic` 是**停机**（不死循环、不打印）：如果程序停在某条 `zl_panic`，
串口上就是"P 之前有、P 之后没有"——这正是二分表要读的信号。

## 6 证据（不是"读代码相信"）

* 宿主夹具：`crates/zl/tests/hal_gd32vf103.rs` 把芯片包的**真 `registers.c`** 编进
  假 USART0/GPIOA/RCU，跑 **34 条**断言：PA9 的 4 位 = `0xB`、PA10 = `0x4`、
  `RCU_APB2EN` bit14、`BAUD = 0x45`、发字节写 `DATA`、**TBE=0 时不写 DATA**、
  TBE 永不来时**有界点名停机**（< 5 s）、TC/RX/错误位/改波特率/非法参数。
* 波特率纯函数 ↔ Rust 独立真值（8 组 + 0 + 不可表示）。
* rv32imac 目标文件：九个 `zl_uart_*_pin` 都在、未定义符号只有运行时四个。
* 端到端：五种产物 + `e_machine = 243` + 入口 `0x08000000` + 未定义符号 0 +
  生成 C 里的 `ZL-BOOT-OK`/`ZL-ALIVE` 字节序列与"时钟 → USART0 → `fn main`"顺序。

**未验证** ✗：真板上的串口字节（要人接 USB-TTL + BOOT0 + RST）。**2026-10-19 的 20 分钟轮询
（21:40:28 → 22:00:29）内 `/dev/cu.usbserial-*` 从未出现在本机**（`zl probe list` 的
`serialPorts` 只有蓝牙/调试控制台）⇒ 没有采集到任何原始字节（不是空输出）。有字节之后把
原始输出贴进本文件 §4 与 `docs/15` §S60；没有字节就按 §5 二分，不要写"应该能打印"。

## 7 「`go` 能跑、按 RESET 就静默」—— 冷启动的起始 PC（2026-10-20）

**真板现象（用户实测两次）**：烧写 `written=4156`、`verify mismatches=0` 之后

| 入口 | 现象 |
| --- | --- |
| `zl probe reset`（引导器 `Go 0x08000000`） | ✅ 串口 `TICK:4,V:4 … TICK:15,V:15`，逐秒递增 |
| 按板载 **RESET**（BOOT0=0，从 Flash 冷启动） | 修前 ❌ 串口**0 字节**（引导器也不再应答）；**修后 ✅ 出现 `ZL-ALIVE` 周期行**（用户实测 2026-10-20）|

**根因（不是驱动、不是时钟、不是调度器）**：GD32VF103 的 **复位 PC 是 `0x00000000`**，
而 `0x0000 0000 - 0x002F FFFF` 是 Main Flash 的**别名区**（UM Rev1.5 §1.2 Table 1-2 印刷 p.28、
§1.4 Table 1-3 p.29）；引导器 `Go 0x08000000` 才把 PC 设成链接地址。
`Reset_Handler` 的第一条 `la sp, _estack` 展开成 `auipc`（**PC 相对**）：

```
# 修前（llvm-objdump -d）
08000000: auipc sp, 0x18008   # 在 0x08000000 上 = 0x20008000（对）
08000004: mv    sp, sp        # 在 0x00000000 上 = 0x18008000（RAM 之外，差 0x08000000）
08000008: jal   zl_start_c    # 进去第一条 sw ra, 0xc(sp) 就非法访存 ⇒ trap ⇒ 回到 0x0 ⇒ 死循环
```

⇒ 冷启动时 `sp = 0x18008000`（SRAM 是 `0x2000 0000-0x2000 7FFF`），一个字节都出不来。
第三方佐证：`rust-embedded/riscv-rt` issue #44（"with GD32VF103 … default value of PC after reset
is `0x0000_0000` … SP will get initialized with wrong value"）与 libopencm3 的 gd32v 移植
（`reset_handler` 用 `lui`+`jr` 做"position independent jump to start()"）。

**修**：芯片包 `drivers.h` 声明 `ZL_CHIP_BOOT_ALIAS 1`，`crates/zl-rt/runtime/startup_riscv.c`
的 `Reset_Handler` 在**第一条**指令做一次**绝对**跳转（`lui` + `addi` + `jr`，与 PC 无关）落到
链接地址上的 `.Lzl_rebased`，然后才设 `sp`：

```
# 修后（llvm-objdump -d）
08000000: lui   t0, 0x8000     # t0 = 0x08000000（立即数，与 PC 无关）
08000004: addi  t0, t0, 0xa    # t0 = 0x0800000a
08000008: jr    t0
0800000a: auipc sp, 0x18008    # PC 已是链接地址 ⇒ 0x2000800a
0800000e: addi  sp, sp, -0xa   # ⇒ 0x20008000 = _estack ✓
```

`Go` 进来时这条跳转是恒等的，所以 `go` 那条路行为不变。**只改了 GD32VF103**：别的 RISC-V
芯片包不声明这个宏，启动目标文件**逐字节不变**（`crates/zl/tests/riscv_boot_alias.rs` 钉住）。

### 7.1 验证步骤（要人按一次 RESET）

```console
# ① 烧（BOOT0=1 后按一次 RESET 进引导；见 §3）
$ ../../target/debug/zl probe flash target/zl-build/rv32imac-release-main/app.bin \
      --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
# ② 校验 ⇒ 期望 mismatches = 0
$ ../../target/debug/zl probe verify target/zl-build/rv32imac-release-main/app.bin \
      --probe zhul/gd32vf103-usart --port /dev/cu.usbserial-1110
# ③ 先按 §3 把 BOOT0 松开（回到 0 / 接地），再**按板载 RESET**（这一次是冷启动，不发 Go）
# ④ 读 8N1 / 115200 的原始字节（§4 的脚本，或你自己的串口工具）
```

**判读（只看字节，不看终端显示）**：期望 `ZL-BOOT-OK\r\n` 紧跟每秒一行 `ZL-ALIVE\r\n`
（`5A 4C 2D 42 4F 4F 54 2D 4F 4B 0D 0A` / `5A 4C 2D 41 4C 49 56 45 0D 0A`）。
**修好的判据是「按 RESET 之后也有这两串」**，不是「`go` 之后有」——后者修前就成立。

### 7.2 复验结果（2026-10-20，**已通** ✓）

用户按板载 RESET（BOOT0 = 0，冷启动，不发 `Go`）之后，串口**出现 `ZL-ALIVE` 周期行**，
不再是一个字节都没有。`ZL_CHIP_BOOT_ALIAS` 这条修法因此闭环。

**如实标注**：`ZL-ALIVE` 与 `ZL-BOOT-OK` 是同一条打印路径，实测到前者即证明 `fn main` 已进；
**`ZL-BOOT-OK` 的原始字节没有单独留档**，本轮也没有重新采十六进制时间线（`TICK:` 那组日志是
`Go` 入口那一轮的）。完整口径见 `docs/19` §3.3 与 `docs/15` §S67.10。
