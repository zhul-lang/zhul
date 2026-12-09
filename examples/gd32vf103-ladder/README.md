# GD32VF103CBT6 真板 **第二档二分灯塔**：里程碑脉冲 + 直接寄存器版 USART0

这是**诊断工具**，不是示例。它把"程序走到哪一段"与"USART0 用照手册字面量写的寄存器能不能
发字节"压进**一次烧写**，因为每次烧写都要人手拉 BOOT0 再按 RESET（成本最高的一步）。

## 1 为什么探针写在**芯片包的 C** 里，而不是 `fn main` 里

任务书写的是"在 `fn main` 里直接写寄存器"。**这件事在 ZL 语言层表达不出来**：
`spec/grammar.ebnf` 里没有指针、没有地址运算、没有裸内存访问 ⇒ `*(volatile uint32_t*)0x40013808 = 0x45`
没有任何写法。而这块板上唯一能被本机采到的输出是 **PA9**（= USART0_TX，已接 USB-TTL 的 RX）。

所以探针写进 `packages/chip/gigadevice/gd32vf103cbt6/registers.c` 的**临时诊断段**
（`ladder-diag.c.inc`，用 `apply-patch.py` 插入、`apply-patch.py revert` 撤回）。它：

* 用**字面量地址**（`0x40010804` / `0x40021018` / `0x400138xx`），**不依赖本文件任何 helper**
  —— 因为里程碑 1 要跑的时机比 GPIO 驱动更早；
* 与 `zl_uart_init_pin` **不共享一行**（没有 struct、没有 `zl_gd32_usart_baud`）⇒ 它若也不出字节，
  就不能再说"是我们驱动写错了"。

## 2 手势：脉冲数 = 里程碑编号

每个里程碑在 PA9 上发 **n 个 ~300 ms 方波**（低 ~150 ms / 高 ~150 ms）。n 这样读：
PA9 低的每一段都会让 USB-TTL 的接收端持续产生帧错误 ⇒ `read_timeline.py` 的时间线上
出现**一段有字节、一段没有**；数"有字节的段"就是 n。

| n | 时刻 | 说明 |
| --- | --- | --- |
| 1 | `zl_chip_clock_init()` 第一行 | **进了 `zl_main`**（`zl_start_c` → `zl_main` → `zl_clock_init` → 这里） |
| 2 | 时钟源已确定 | HXTAL 起振成功或已回退 IRC8M，且 `SCSS` 读回一致 |
| — | 随后的 `DIRECT\r\n` | ⑥ 直接寄存器版 USART0 发出的 8 个字节（若成功） |
| 3 | `zl_chip_tick_init()` 第一行 | 时钟段完全通过 |
| 4 | SysTimer 自检通过 | `0xD1000000` 的 `mtime` 真的在变 |
| 5 | tick 配置完成 | `mtimecmp` 与 ECLIC（IE/ATTR/CTL）都写好 |
| 6 | `zl_uart_init_pin()` 进 | 走到驱动版 USART0 初始化 |
| 7 | 驱动版写完 USART0 寄存器 | 之后驱动会发 `ZL-BOOT-OK`（若链路通） |
| 9 | 直接版 8 字节全部写进 `DATA` | 走了 ⑥ 全部路径（不代表线路上真有电平） |
| 10 | 直接版卡在 `STAT.TBE` | 2,000,000 次轮询都没等到 TBE=1 |

`fn main` 之后还有 P0 那种 ~0.9 Hz 的方块（诊断段若把 PA9 留给 USART0 的 AF 模式，这一段就
不会出现 —— 这本身也是一条信息）。

## 3 判读表

| 观测到的序列 | 结论 |
| --- | --- |
| 1 之后就什么都没有 | `zl_main` 进了，但**卡在时钟初始化里**（HXTAL 起振/切换/`SCSS` 回读），即"程序没到 main 之后"这一层 |
| 有 1、2，无 `DIRECT`、无 3 | 时钟通了，但 **`zl_chip_tick_init` 之前的某处没继续**（本固件里 2 之后紧接着就是直接版 USART0 ⇒ 同时说明 **USART0 一个字节都没出去**） |
| 1、2、`DIRECT` 都在，然后 3..7 | **USART0 硬件链路是通的** ⇒ 问题在"我们的驱动 vs 直写"的差异上（逐寄存器对照见 §4） |
| 1..7 都在，但串口**没有** `ZL-BOOT-OK` | 驱动写完了寄存器却发不出字节 ⇒ 差异一定在那 5 条寄存器写里（对照 §4） |
| 有 `DIRECT` 而没有 P0 的方块 | 正常：直接版把 PA9 配成了 USART0 的 AF 推挽，普通 GPIO 写（BOP）不再改变引脚电平 |
| 一个脉冲都没有 | `zl_start_c` 都没走到 `zl_main`（.data/.bss、`mtvec`/`mtvt2`、栈）—— 下一步查 `startup_riscv.c` |

## 4 直接版 vs 驱动版：逐寄存器对照（UM Rev1.5）

| 步骤 | 直接版（`zl_bp_usart0_direct`） | 驱动版（`zl_uart_init_pin`） | 差异 |
| --- | --- | --- | --- |
| GPIOA 时钟 | `RCU_APB2EN(0x40021018) \|= 1<<2` | 同（`ZL_RCU->APB2EN \|= ZL_RCU_APB2EN_PA`） | 无 |
| USART0 时钟 | `RCU_APB2EN \|= 1<<14` | 同 | 无 |
| PA9 | `CTL1(0x40010804)` 的 bit7:4 = `0xB` | `ctl_write(A,9,0xB)` 读改写同一格 | 无（同一格同一值） |
| PA10 | `CTL1` 的 bit11:8 = `0x4` | `ctl_write(A,10,0x4)` | 无 |
| `CTL0` 先清 | 写 `0x4001380C = 0` | `u->CTL0 = 0` | 无 |
| `BAUD` | 写 `0x40013808 = 0x45`（手算见 §5） | `zl_gd32_usart_baud(8e6,115200)` = 0x45 | 无 |
| `CTL1` | `0` | `0` | 无 |
| `CTL2` | `0` | `0` | 无 |
| 清错误 | 读 `STAT` 再读 `DATA` | 同 | 无 |
| `CTL0` 终值 | `0x200C`（UEN\|TEN\|REN） | 同 | 无 |
| 发字节 | 等 `STAT.TBE(bit7)` 再写 `DATA`，上限 2,000,000 | 同，上限 `ZL_HW_TIMEOUT` = 1,000,000 | 只有超时上限 |

**这张表是本轮一个必须说清的事实**：两条路径写下去的寄存器值**完全一致**（都来自同一份 UM）。
所以"直写也不出字节"**不能**被解释成"驱动写错了"—— 它说明的是**更下面一层**（引脚/时钟门控/
板上的线/对端接收）有问题。反过来，如果直写出字节而驱动不出，那差异只可能出在 §4 最后一行
之外的实现细节（例如本表的某一格被读改写的顺序改变了），那时再逐格打点。

## 5 `BAUD = 0x45` 的手算（不抄代码）

`USARTDIV = PCLK2 / (16 × baud)`（UM §16.3.2 p.312 式 16-1）
= 8 000 000 / (16 × 115 200) = 8 000 000 / 1 843 200 = **4.340277…**
⇒ `INTDIV = 4`（整数部分）
⇒ `FRADIV = round(0.340277…) × 16 = round(5.4444) = 5`
⇒ `BAUD = (INTDIV << 4) | FRADIV = (4 << 4) | 5 =` **`0x45`**
⇒ 线上波特率 = 8 000 000 / (16 × 4.3125) = **115 942 Bd**（对 115 200 误差 **+0.64%**）

## 6 复现

```console
# ① 打补丁（会先把 registers.c 备份到 /tmp/bkBQ_gd32_registers.c）
$ cd examples/gd32vf103-ladder
$ python3 apply-patch.py patch
# ② 构建
$ ../../target/debug/zl build --release --rebuild --target zhul/rv32imac \
      --cc /opt/homebrew/opt/llvm/bin/clang main.zl
# ③ 烧写 + 读（要人手 BOOT0=高 + RESET；脚本自动轮询）
$ bash ../gd32vf103-bringup/p0-poll.sh 40     # 换成这里的 app.bin 见脚本里的 BIN 变量
# ④ **一定**撤回补丁
$ python3 apply-patch.py revert
```

不撤回的代价：gd32 的每个产物都多 ~2 KB 代码与 ~3 秒脉冲，`hal_gd32vf103.rs` 的端到端
尺寸断言会失败（2488 → 4664 字节，已实测）。
