# solomon/ssd1306

SSD1306（**128×64 单色 OLED 控制器**；7 位地址 **0x3C / 0x3D**）的**协议驱动**：
控制字节、初始化序列、列/页窗口、清屏、写字符（**5×7 点阵**，字库有出处）。

- 器件事实**逐条来自数据手册**（见同目录 [`SOURCE`](SOURCE)：地址/控制字节/命令表/GDDRAM 位序/
  寻址模式，均标了章节与页码）。原件在 [`vendor/SSD1306-Rev1.1.pdf`](vendor/SSD1306-Rev1.1.pdf)。
- **字库不是自造的**：ASCII 0x20..0x7E 的 95 个字形来自 Adafruit-GFX-Library 的 `glcdfont.c`
  （**BSD**，版权声明随字体一起入库），原件在 [`vendor/glcdfont.c`](vendor/glcdfont.c) +
  [`vendor/Adafruit-GFX-LICENSE.txt`](vendor/Adafruit-GFX-LICENSE.txt)；
  字库是 **`pub const FONT_5X7: u8[475]`**（2026-10-18：语言层支持 const 数组后从 95 条 `if/else` 改成一张表），`glyph()` 只负责按 `ch*5` 打包成 u64，**没改字形**；C 侧 `static const` ⇒ 进 `.rodata`（不占 RAM）。
- **不静默**：`Nack` → `0xE1`、`Timeout` → `0xE2`、`ArbitrationLost` → `0xE3`、
  地址拼错 → `0xE4`（一次事务都不发）、页/列越界 → `0xE5`。

## API

| 函数 | 事务形状 | 说明 |
| --- | --- | --- |
| `cmd(dev, addr, c)` | `S <addr>+W 0x00 <c> P` | 控制字节 0x00 = 命令流 |
| `cmd_arg(dev, addr, c, a)` | `S <addr>+W 0x00 <c> <a> P` | 带 1 个参数 |
| `cmd_arg2(dev, addr, c, a, b)` | `S <addr>+W 0x00 <c> <a> <b> P` | 列/页窗口 |
| `init(dev, addr)` | 16 条命令 | AE / D5 80 / A8 3F / D3 00 / 40 / 8D 14 / 20 00 / A1 / C8 / DA 12 / 81 CF / D9 F1 / DB 40 / A4 / A6 / AF |
| `set_full_window(dev, addr)` | `21 00 7F` + `22 00 07` | 整屏窗口 |
| `data16(dev, addr, in bytes)` | `S <addr>+W 0x40 <16> P` | 控制字节 0x40 = 数据流 |
| `clear(dev, addr, inout buf)` | 窗口 + 64 × 16 字节 | 1024 字节全 0；buf 由函数清零 |
| `putc(dev, addr, ch)` | `S <addr>+W 0x40 <5 列> 0x00 P` | 5 列字形 + 1 列间距 |
| `glyph(ch) -> u64` | 纯函数 | 5 列打包（低 5 字节），0x20..0x7E 之外返回 0 |
| `column(g, i) -> u8` | 纯函数 | 取第 i 列 |
| `page_of(y)` / `bit_of(y)` | 纯函数 | 页号 / 位号（**bit0 在最上面**） |
| `with_pixel(page_byte, y, lit) -> u8` | 纯函数 | 点亮/熄灭一个像素后的页字节 |
| `is_lit(page_byte, y) -> bool` | 纯函数 | 该像素是否点亮 |

常量：`ADDR_3C`(0x3C) / `ADDR_3D`(0x3D) / `CTRL_CMD`(0x00) / `CTRL_DATA`(0x40) / `WIDTH`(128) /
`HEIGHT`(64) / `PAGES`(8) / `SCREEN_BYTES`(1024) / `CHUNK`(16) / `CHAR_COLS`(6) / `CMD_*` /
`CHARGE_PUMP_ON|OFF` / `ADDR_MODE_HORIZONTAL` / 错误码。

## 怎么用

```zl
import "solomon/ssd1306" as oled

periph bus: I2c.Master(speed = Fast) on board.i2c1

state S = { buf: u8[16] = [0u8, …], msg: u8[5] = [0x48u8, 0x45u8, 0x4Cu8, 0x4Cu8, 0x4Fu8] }

fn hello() -> u8 {
  let rc: u8 = oled.init(bus, oled.ADDR_3C)
  if rc == oled.OK { rc = oled.clear(bus, oled.ADDR_3C, state.buf) } else { }
  let i: u8 = 0
  while i < 5u8 {
    let c: u8 = oled.putc(bus, oled.ADDR_3C, state.msg[i])
    if c != oled.OK and rc == oled.OK { rc = c } else { }
    i = i + 1u8
  }
  rc
}
```

单画一个点：用 `with_pixel` 改页字节，再用 `cmd_arg2(21h/22h)` 把窗口收到那一列 + `data16` 写回
（`data16` 一次 16 字节，收窄窗口时多写的字节落在窗口外会被面板丢弃 —— 想精确到 1 字节请自己用
`dev.write` 发 `0x40` + 1 字节，本包不替你把这件事藏起来）。

## 校验与测试

```console
$ zl pkg check packages/driver/solomon/ssd1306
$ zl test packages/driver/solomon/ssd1306/src/lib.zl     # 12 个测试
$ cargo test -p zl --test driver_batch1                  # CI 里再跑一遍（含真机档 ELF）
```

**未验证**：真面板（没有模块、没有上拉实测）；上电时序、电荷泵建立时间、对比度/预充电的观感
（0xCF/0xF1 是本仓库取值）没量过；只有 ASCII 0x20..0x7E 的 5×7 字库，没有大字号与图形函数。
