# winbond/w25q64

W25Q64JV（**8 MB SPI NOR Flash**；JEDEC ID **EF 40 17**；页 256 字节 / 扇区 4 KB）的**纯协议驱动**。

- **JEDEC ID 必须匹配**：`9Fh` 读到的三字节不是 `EF 40 17` 就返回具名 `ERR_BAD_ID` 并把实测值
  留在缓冲里（同族的 **W25Q64JV-IM/JM 是 `EF 70 17`**，会被正确拒绝，见 [`SOURCE`](SOURCE) §二）。
- **有界等待 BUSY**：`wait_ready(spi, cs, out, limit)` 最多查 `limit` 次状态寄存器，用尽返回
  `ERR_BUSY_TIMEOUT`（0xE7）—— 手册只给时间上界（页写 3 ms / 扇区擦 400 ms），
  轮询次数由调用方按自己的节拍换算，驱动**不假装知道**毫秒数。
- **片选是显式的第二个句柄**：语言层 `Spi.Master` 没有片选概念，而 W25Q64 的每条指令以 /CS 定界
  ⇒ 每条函数收 `spi: Spi.Master` + `cs: Gpio.Output`。

## API

| 函数 | 事务形状（`<CS>` 表示片选拉低/拉高） | 说明 |
| --- | --- | --- |
| `verify_jedec(spi, cs, inout out)` | `<CS>` `9F 00 00 00` `<CS>` | `OK` / `ERR_BAD_ID`(0xE6) |
| `read_jedec(spi, cs, inout out)` | 同上 | 只读不判（ID 在 `out[0..3]`） |
| `read_status1(spi, cs, inout out)` | `<CS>` `05 00` `<CS>` | 状态寄存器 1 |
| `wait_ready(spi, cs, inout out, limit)` | 反复 `05 00` | 有界等待，`ERR_BUSY_TIMEOUT` |
| `write_enable` / `write_disable` | `<CS>` `06` / `04` `<CS>` | 页写/擦除前必须 `06` |
| `read16(spi, cs, addr, inout out)` | `<CS>` `03 A2 A1 A0` + 16 哑字节 `<CS>` | 16 字节粒度 |
| `page_program16(spi, cs, addr, in data)` | `06` → `02 A2 A1 A0` + 16 字节 | 写完要 `wait_ready` |
| `sector_erase(spi, cs, addr)` | `06` → `20 A2 A1 A0` | 4 KB，地址必须对齐 |
| `block_erase64k(spi, cs, addr)` | `06` → `D8 A2 A1 A0` | 64 KB，地址必须对齐 |
| `is_busy(sr1)` / `write_enabled(sr1)` | 纯函数 | S0 / S1 判据 |
| `jedec_ok(in id)` | 纯函数 | `EF 40 17` 判据 |
| `addr_hi/mid/lo` | 纯函数 | 24 位地址拆字节 |
| `valid_page_addr` / `valid_sector_addr` | 纯函数 | 对齐 + 越界判据 |

常量：`CMD_*`（9F/05/06/04/03/02/20/D8/C7）、`JEDEC_MFR`(0xEF)/`JEDEC_ID_HI`(0x40)/`JEDEC_ID_LO`(0x17)、
`SR1_BUSY`(0x01)/`SR1_WEL`(0x02)、`PAGE_BYTES`(256)/`SECTOR_BYTES`(4096)/`BLOCK_BYTES`(65536)/
`TOTAL_BYTES`(8388608)、`CHUNK`(16)、`POLL_PAGE`(100)/`POLL_SECTOR`(20000)、错误码。

## 怎么用

```zl
import "winbond/w25q64" as flash

periph bus: Spi.Master(mode = 0, hz = 1_000_000) on board.spi1
periph fcs: Gpio.Output on board.flash_cs

state S = { id: u8[3] = [0u8, 0u8, 0u8], sr: u8[1] = [0u8], buf: u8[16] = [0u8, …] }

fn bring_up() -> u8 {
  let rc: u8 = flash.verify_jedec(bus, fcs, state.id)      // 必须 EF 40 17
  if rc == flash.OK { rc = flash.wait_ready(bus, fcs, state.sr, flash.POLL_SECTOR) } else { }
  rc
}
```

## 校验与测试

```console
$ zl pkg check packages/driver/winbond/w25q64
$ zl test packages/driver/winbond/w25q64/src/lib.zl     # 11 个测试
$ cargo test -p zl --test driver_batch1                 # CI 里再跑一遍（含真机档 ELF）
```

**未验证**：真器件（没有模块、没有 SPI 波形实测）；页写/扇区擦的**实际**耗時没量过，
`POLL_*` 只是建议值；Dual/Quad、SFDP、安全寄存器、块锁都没实现。
