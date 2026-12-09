# nxp/mfrc522

NXP **MFRC522**（13.56 MHz ISO/IEC 14443 A / MIFARE 前端）的**寄存器层与帧层**
（`kind = "lib"`，纯计算、不碰任何硬件）。协议事实全部来自 NXP 公开数据手册，
原件在 `vendor/`；URL / 修订 / SHA-256 / 页码 / 许可证见同目录 [`SOURCE`](SOURCE)。

- **不碰 SPI/GPIO**：只把帧写进调用方给的 `Frame = u8[32]`，所以宿主上可完全断言。
- **包自身静态 RAM = 0**：没有 `state`、没有 static 表；所有缓冲由调用方持有。
- **无堆、无浮点**：CRC-A、BCC、帧构造、状态机全是整数纯函数。
- **错误全部具名**：越界地址/块号/版本/自检不符都有明确的 `false`/`0xFF`/具名常量，
  不夹取、不静默。

## 它回答什么 / 不回答什么

| 问题 | 本包 | 驱动包 `zhul/mfrc522` |
| --- | --- | --- |
| SPI 地址字节怎么拼？ | ✅ `read_addr()` / `write_addr()` | 用它 |
| 寄存器地址/复位值/位域？ | ✅ `REG_*` / `RESET_*` / `*_MASK` | 用它 |
| 命令码？ | ✅ `PCD_IDLE`…`PCD_SOFTRESET` | 用它 |
| CRC-A？ | ✅ `crc_a()`（0x1021 / 0x6363） | 用它（软件 CRC） |
| 卡侧帧（REQA/ANTICOLL/SELECT/HALT/READ/WRITE）？ | ✅ `frame_*()` | 用它 |
| MFAuthent 的 12 字节 FIFO？ | ✅ `auth_fifo()` | 用它 |
| PICC 状态机？ | ✅ `picc_next()` | 用它 |
| 版本/自检期望表？ | ✅ `version_valid()` / `selftest_byte()` | 用它 |
| 真 SPI 事务、有界等待、具名错误、状态仓？ | ❌ 不是本包的职责 | ✅ |

## 关键事实与页码（逐条在代码注释里也标了）

**SPI 地址字节**（MFRC522 §8.1.2.3 p.11 Table 8）：bit7 = 1 读 / 0 写，
bit6..1 = 寄存器地址，bit0 = 0。所以 `read_addr(0x37) = 0xEE`、`write_addr(0x37) = 0x6E`。
地址 0x00..0x3F；越界返回 `ADDR_INVALID = 0xFF`（真地址 bit0 恒 0，不可能撞上）。

**寄存器表**（Table 20 p.36–37；逐寄存器的表在 p.38–69）：本包给 `REG_*` 常量、
`reset_value()`（`RESET_*`，含 `xx` 未定义时 `reset_defined() == false`）、每一位的
`*_MASK`/`*_BIT` 常量。关键地址：

| 寄存器 | 地址 | 复位值 | 页 |
| --- | --- | --- | --- |
| CommandReg | 0x01 | 20h | p.38 Table 23 |
| ComIrqReg | 0x04 | 14h | p.39 Table 29 |
| DivIrqReg | 0x05 | x0h | p.40 Table 31 |
| ErrorReg | 0x06 | 00h | p.41 Table 33 |
| Status2Reg | 0x08 | 00h | p.43 Table 37 |
| FIFODataReg | 0x09 | xx | p.44 Table 39 |
| FIFOLevelReg | 0x0A | 00h | p.44 Table 41 |
| BitFramingReg | 0x0D | 00h | p.46 Table 47 |
| CollReg | 0x0E | xx | p.46 Table 49 |
| ModeReg | 0x11 | 3Fh | p.48 Table 55 |
| TxControlReg | 0x14 | 80h | p.50 Table 61 |
| TxASKReg | 0x15 | 00h | p.51 Table 63 |
| TModeReg | 0x2A | 00h | p.60 Table 105 |
| TPrescalerReg | 0x2B | 00h | p.61 Table 107 |
| TReloadReg H/L | 0x2C/0x2D | 00h | p.62 Table 109/111 |
| AutoTestReg | 0x36 | 40h | p.66 Table 129 |
| VersionReg | 0x37 | xx | p.66 Table 131 |

**命令集**（Table 149 p.70）：`Idle 0000` / `Mem 0001` / `Generate RandomID 0010` /
`CalcCRC 0011` / `Transmit 0100` / `NoCmdChange 0111` / `Receive 1000` /
`Transceive 1100` / `MFAuthent 1110` / `SoftReset 1111`。

**CRC-A**（§8.2.5 p.29 Table 17）：16 位、多项式固定 `x^16+x^12+x^5+1`（0x1021）、
预置值由 ModeReg 的 `CRCPreset[1:0]` 选 0000h/6363h/A671h/FFFFh（p.48 Table 56）；
ISO/IEC 14443 A 用 **6363h**。本包 `crc_a()` 是 MSB-first、不取反、不异或输出。
帧里 CRC **低字节在前**（MF0ICU1 Fig 14 p.16 把两个 CRC 字节画成 `C0 C1`）。
固定向量：`"123456789"` ⇒ `0xA16F`（独立 C 实现核对，见 SOURCE §四）。

**BCC**：ISO/IEC 14443-3 的校验字节 = 该 cascade level 的 4 个字节逐字节 XOR。
MF0ICU1 §7.5.1 p.10 逐字写出 `BCC0 = CT⊕SN0⊕SN1⊕SN2`、`BCC1 = SN3⊕…⊕SN6`；
4 字节 UID 的卡（MF1S50 的 NUID）CL1 就是 `UID0…UID3`，所以 `BCC = UID0⊕UID1⊕UID2⊕UID3`。
ISO/IEC 14443-3 原文**未入库**（收费），本包不引用它的条款号。

**卡侧帧**（MF1S50 Table 9 p.15 + MF0ICU1 p.14–16）：

| 帧 | 字节 | 出处 |
| --- | --- | --- |
| REQA | `26h`（**7 位短帧**） | MF1S50 p.15 |
| WUPA | `52h`（7 位短帧） | MF1S50 p.15 |
| ANTICOLLISION CL1 | `93h 20h` | MF1S50 p.15；MF0ICU1 p.14 |
| SELECT CL1 | `93h 70h` + 4 字节 UID + BCC + CRC-A = 9 字节 | MF0ICU1 p.14 Fig 11 |
| ANTICOLLISION/ SELECT CL2 | `95h 20h` / `95h 70h` | MF1S50 p.15（常量有，帧不做） |
| HALT | `50h 00h` + CRC-A = 4 字节 | MF0ICU1 p.16 Table 11/Fig 15 |
| READ | `30h` + 块号 + CRC-A = 4 字节 | MF1S50 p.23 Table 22 |
| WRITE 第一段 | `A0h` + 块号 + CRC-A = 4 字节 | MF1S50 p.24 Table 24 |
| WRITE 第二段 | 16 字节数据 + CRC-A = 18 字节 | MF1S50 p.24 |
| MFAuthent FIFO | 12 字节：`60h/61h` + 块号 + 6 密钥 + 4 UID | MFRC522 p.72 §10.3.1.9 |

**PICC 状态机**（MF0ICU1 §7.2 p.8–9、MF1S50 Fig 4 p.6）：`IDLE → READY1 →
（SAK cascade=1）READY2 → … → ACTIVE → HALT`；HALT 只能被 WUPA 唤醒，
ACTIVE 的 HALT 才合法；非法组合返回 `PICC_STATE_INVALID`，**不猜**。

## 认证流程：`LoadKey` 是"写 12 字节"，不是一条命令

MFRC522 的 Table 149（p.70）**没有独立的 LoadKey 命令**。所谓 LoadKey 就是：

1. 把 12 字节写进 FIFO：`[0x60 或 0x61, 块号, key0..key5, uid0..uid3]`
   （§10.3.1.9 p.72）——本包的 `auth_fifo()`；
2. 写 `CommandReg = 0x0E`（MFAuthent）；
3. 等命令结束，读 `Status2Reg` 的 `MFCrypto1On`（bit3）与 `ErrorReg` 的
   `ProtocolErr`（bit0）；成功 ⇒ Crypto1On=1，失败 ⇒ ProtocolErr=1 且 Crypto1On=0（p.73）。

**Crypto1 不实现**（NXP 私有流密码，公开手册没有算法）。本包与驱动只做
"帧层面正确 + 认证命令正确"：把密钥发进去、读状态位；三遍交换与之后的加解密由
MFRC522 硬件完成。README 与 SOURCE 都明说这一点，**不假装懂加密细节**。

## 用法

```zl
import "nxp/mfrc522" as p

let f: p.Frame = 0
let n: u8 = p.frame_reqa(f)            // REQA：f[0] = 0x26，n = 1；发送时 TxLastBits=7
let c: u16 = p.crc_a(f, n)             // 0x7B61（REQA 单字节的 CRC，仅演示；REQA 不带 CRC）
```

```zl
let u: p.Uid = 0
u[0] = 0xDEu8
u[1] = 0xADu8
u[2] = 0xBEu8
u[3] = 0xEFu8
let sel: p.Frame = 0
let sn: u8 = p.frame_select(u, sel)    // 93 70 DE AD BE EF 22 14 31
assert sn == 9u8
assert p.crc_ok(sel, 7u8) == true
assert p.uid_bcc(u) == 0x22u8
```

## 自带测试（17 个 `zl test` 块）

`zl test packages/protocol/nxp/mfrc522/src/lib.zl` ⇒ `全部 17 个测试通过`。

1. SPI 地址字节（读/写/越界）；
2. 寄存器表地址/复位值；
3. 命令集（十个码 + 保留码非法）；
4. CRC-A（空串=0x6363、`123456789`=0xA16F、逐字节=整段）；
5. CRC 追加/校验（低字节在前、固定向量 0x3114）；
6. BCC（DE AD BE EF ⇒ 22、04 11 22 33 ⇒ 04）；
7. REQA/WUPA/ANTICOLL/短帧位数；
8. SELECT 帧 9 字节逐字节；
9. HALT/READ/WRITE 两段逐字节；
10. auth_fifo 12 字节逐字节；
11. 块号 0..63（64/255 非法）；
12. 版本 0x91/0x92（其它非法）；
13. PICC 状态机（含 HALT 只能 WUPA、非法组合）；
14. 定时器公式（25 µs / 25 ms / 39.59 s 量级）；
15. 位域（IRQ/Error/Status2/FIFO/CollPos）；
16. 自检期望表 1.0/2.0；
17. 卡侧命令常量对照。

## 未验证

- 与硬件无关，所以没有"真机未验证"这一项；但 **ISO/IEC 14443-3 原文未入库**
  （收费），BCC/帧形状用同厂 MF0ICU1 数据手册的 XOR 定义与帧图作公开依据。
- **CRC 的字节顺序（低字节先发）**来自 MF0ICU1 Fig 14 p.16 的 `C0 C1` 画法；
  MFRC522 数据手册没有逐字写"先发低字节"。
- **7 字节 UID 的 CL2**、Cascade Level 2 的完整选择流程、Value block 的
  Increment/Decrement/Restore/Transfer **未实现**（命令码有，帧不做）。
- 自检第 2 步的 "Config command" 在 Table 149 里不存在，驱动用 `Mem`（0001b，
  25 字节）解释——这是**对一处手册措辞的解释**，见驱动 SOURCE §二。

## 原件（`vendor/`，一字未改）

| 文件 | 页数 | SHA-256（前 12） | 修订 |
| --- | --- | --- | --- |
| `MFRC522_Rev3.9_2016-04-27.pdf` | 95 | `5e2fdff12348` | Rev. 3.9 — 27 April 2016 |
| `MF1S50YYX_V1_Rev3.0_2014-03-03.pdf` | 40 | `46e9e99592d9` | Rev. 3.0 — 3 March 2014 |
| `MF0ICU1_Rev3.9_2014-07-23.pdf` | 31 | `12b11af185c2` | Rev. 3.9 — 23 July 2014 |

完整 SHA-256、URL、取回过程与许可证见 [`SOURCE`](SOURCE)。
