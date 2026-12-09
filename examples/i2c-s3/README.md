# `examples/i2c-s3` —— ESP32-S3 I²C 主机（I2C0）写 1 字节（**真板未验证 ✗**）

往地址 `0x50`（常见 24Cxx EEPROM）写「寄存器 0x00 = 0x5A」，成功则从 UART0 打印 `I2C-W:OK`；
收到 NACK/超时/仲裁失败时**停机**（错误码写 `a2` + `ILL`），不会假装成功。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/i2c-s3/main.zl
```

## 连接（**引脚必须走 GPIO 矩阵，不是 IO MUX 直连**）

| 信号 | GPIO | 出处 |
| --- | --- | --- |
| SCL | **GPIO18** | Datasheet p.17/p.27；芯片包 `[pin.gpio18]` |
| SDA | **GPIO17** | Datasheet p.17/p.27；芯片包 `[pin.gpio17]` |

S3 的 I²C0 在 TRM **p.486 Table 6.11-1** 里的信号索引是 **89/90**，且「Direct via IO MUX = **no**」
⇒ 只能经 **GPIO 矩阵**（输出 `GPIO_FUNCx_OUT_SEL_CFG` 的 `OUT_SEL`、输入 `GPIO_FUNC89/90_IN_SEL_CFG`
的 `FUNC_IN_SEL`）；两线是开漏，**必须接外部上拉电阻**（内部 WPU 只是兜底，不能替代）。

## 它用到的能力（都有出处）

- I2C0 `0x6001_3000`（TRM p.408–409）；时钟门 `SYSTEM_I2C_EXT0_CLK_EN`=PERIP_CLK_EN0 bit7 **复位值 0**
  ⇒ 后端在 `fn main` 入口显式开时钟 + 复位脉冲（p.831/p.833；复位位要软件清 p.826 注 3）。
- 时序：九条公式 + 约束 **p.991–992 §27.4.7**；实配 Standard **98.04 kHz** / Fast **370.37 kHz**。
- 事务：命令表 **p.993–994 §27.4.9**（RSTART=6/WRITE=1/STOP=2/END=4）、步骤 **p.997–998 §27.5.1**；
  `CTR`/`SR`/`DATA`/`INT_RAW`/`COMD0..7` 见 **p.1018–1035**。
- ACK/NACK/超时/仲裁失败 ⇒ `a2` 错误码 + `ILL` 停机。

## ⚠ 已知边界

1. **命令字 14 位的位号是跨仓引用**（S3 TRM Figure 27.4-2 是矢量图无文本层；位号取自同 IP 的 IDF 头，
   本仓 C3 包已引用，且抽页确认 C3/S3 寄存器逐位一致）——**不是 S3 TRM 抽页**。
2. **不支持**：`read`/`write_read`/`probe`（RX FIFO 读回未接）、4 变体联合的运行期 tag、10 位地址、
   时钟拉伸、多主机仲裁恢复。
3. **时钟树假设**：后端不配 XTAL/PLL，假设二级引导已把 `SCLK_SEL=0` 的 XTAL 配成 40 MHz（TRM p.988）。
4. **本机没有 S3 板、没有 I²C 从机** ⇒ 一次都没在真板上跑过；证据只有构建产物与
   `cargo test -p zl-cgen-xtensa`（170 条）＋ `cargo test -p zl --test xtensa_build`（17 条）。

## 真板怎么验

SCL/SDA 分别接 GPIO18/GPIO17（各 4.7 kΩ 上拉到 3.3 V），接一个 0x50 的 EEPROM 或任意 I²C 从机；
打开 UART0 115200 8N1，复位后应看到 `I2C-W:OK`。若无输出（停机）：先用示波器/逻辑分析仪看
START 与 9 个 SCL 脉冲是否出现、ACK 位是否被从机拉低——那属于"真板未验证 ✗"里的第一件事。
