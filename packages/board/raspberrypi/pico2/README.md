# raspberrypi/pico2

Raspberry Pi **Pico 2**（RP2350A）的板级包：把芯片引脚绑成板级名，并声明板载事实。

```console
$ zl pkg check packages/board/raspberrypi/pico2
$ zl build --release --target zhul/cortex-m33 examples/pico2-blink/src/main.zl
$ zl flash <产物>/app.bin --probe packages/probe/zhul/uf2 --chip rp2350
```

## 板载事实（逐条有出处，见 `SOURCE`）

| 事实 | 值 | 出处 |
| --- | --- | --- |
| 板载 LED | GPIO25（**高电平点亮**） | pico-sdk `boards/pico2.h` 的 `PICO_DEFAULT_LED_PIN 25` |
| 板载 Flash | 4 MB（Winbond W25Q32RV） | Pico 2 数据手册 §1 |
| 晶振 | 12 MHz（Abracon ABM8-272-T3） | Pico 2 数据手册 §1 |
| BOOTSEL | 芯片的 QSPI CSn 脚（不是普通 GPIO） | Pico 2 数据手册 §5.1 |

## 烧录（真板步骤，**未验证**）

1. 让板子**断电**，按住 **BOOTSEL** 按钮，再插 USB（或按住 BOOTSEL 上电）。
2. 电脑上出现一个名为 `RP2350` / `RPI-RP2` 的大容量盘。
3. `cp app.uf2 /Volumes/<盘名>/`（盘名可用 `zl probe list --format json` 的 `result.volumes` 看）。
4. 板子会自动重启并运行。

> **未验证**：以上四步**没有在真板上跑过**（本机没有 Pico 2）。文件层面（链接地址 = `0x10000000`、
> 镜像里有 `IMAGE_DEF`、`.uf2` 首块 `targetAddr = 0x10000000`、拼回逐字节相同）都有可执行断言：
> `cargo test -p zl --test rp_boot_images`。

## 已知边界

* **主频写 144 MHz 而不是 150 MHz**：Pico 2 的 12 MHz 晶振要 ×12.5 才到 150 MHz，而本仓库的 PLL 模型
  只支持 2…16 的**整数**倍频（`zl build` 的 `E9104`）。要 150 MHz 得先支持小数分频。
* **本包只绑 GPIO**：芯片包的 UART/I2C/SPI/PWM/ADC 驱动**还没实现**，绑上去会在链接期点名缺符号
  （比"声明了却不能用"好）。
