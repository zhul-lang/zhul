# raspberrypi/pico

Raspberry Pi **Pico**（RP2040）的板级包：把芯片引脚绑成板级名，并声明板载事实。

```console
$ zl pkg check packages/board/raspberrypi/pico
$ zl build --release --target zhul/cortex-m0plus examples/pico-blink/src/main.zl
$ zl flash <产物>/app.bin --probe packages/probe/zhul/uf2 --chip rp2040
```

## 板载事实（逐条有出处，见 `SOURCE`）

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 板载 LED | GPIO25（**高电平点亮**） | pico-sdk `boards/pico.h` 的 `PICO_DEFAULT_LED_PIN 25` |
| 板载 Flash | 2 MB（Winbond W25Q16JV） | Pico 1 板卡数据手册 §1 |
| 晶振 | 12 MHz | Pico 1 板卡数据手册 / pico-sdk `boards/pico.h` |
| BOOTSEL | 芯片的 QSPI CSn 脚（不是普通 GPIO） | Pico 1 板卡数据手册 §4.1 |

## 烧录（真板步骤，**未验证**）

与 Pico 2 相同（按住 BOOTSEL 插 USB ⇒ 出现大容量盘 ⇒ `cp app.uf2 /Volumes/<盘名>/`）。
**未验证** —— 本机没有 Pico。文件层面的断言：`cargo test -p zl --test rp_boot_images`。

## 已知边界

* **主频写 132 MHz 而不是 133 MHz**：RP2040 的额定上限是 133 MHz，而 12 MHz × 11.083… 不是整数倍；
  本仓库的 PLL 模型只支持整数倍频 ⇒ 取最接近的 132 MHz（12 × 11）。
* **本包只绑 GPIO**：芯片包的其余外设驱动**还没实现**（同上）。
