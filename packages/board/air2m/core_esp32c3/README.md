# `air2m/core_esp32c3` —— 合宙 AirM2M「CORE ESP32-C3」核心板

**一句话**：ESP32-C3（RISC-V `rv32imc`）核心板，**板载 4MB SPI Flash**，USB-C **直连芯片内置
USB Serial/JTAG**（macOS **免驱**，一根线既烧写又看日志），两颗板载 LED 在 **GPIO12/GPIO13**
（**高电平有效**），**BOOT = GPIO9**、**RST = 芯片复位**。

```console
$ zl build examples/blink/main.zl --release --target zhul/rv32imc   # 产出 app.espimage.bin
$ zl probe flash <…>/app.espimage.bin \
      --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101      # 走 ROM 下载协议真烧
$ zl probe verify <…>/app.espimage.bin \
      --probe zhul/esp32c3-serial --port /dev/tty.usbmodem3101      # 读回逐字节对账
```

（本机实测的端口名是 `/dev/tty.usbmodem3101`；候选口见 `zl probe list --format json` 的
`result.serialPorts`。**进不了下载模式时**：按住 `BOOT` → 点一下 `RST` → 松开 `BOOT`，再重跑。）

## 板级事实一览（逐条出处见 [`SOURCE`](SOURCE)）

| 事实 | 取值 | 板的哪一处 | 出处（复核用的词） |
| --- | --- | --- | --- |
| LED `D4` | **GPIO12，高电平点亮** | 板载贴片 LED | 合宙官方 wiki 表 4-1（`高电平有效`） |
| LED `D5` | **GPIO13，高电平点亮** | 板载贴片 LED | 合宙官方 wiki 表 4-1（`高电平有效`） |
| `BOOT` 按键 | **GPIO9**，按下为低（进下载模式） | 板边两颗按键之一 | 合宙官方 wiki 表 4-2（`BOOT/GPIO9`） |
| `RST` 按键 | 芯片复位（**不是 GPIO**） | 板边两颗按键之一 | 合宙官方 wiki 表 4-2（`RST`） |
| UART0 | `U0_TX = GPIO21`、`U0_RX = GPIO20` | 排针（另有 USB 直连通道） | 合宙官方 wiki 管脚定义表 08/09 |
| USB | **内置 USB Serial/JTAG**（`USB_D- = GPIO18`、`USB_D+ = GPIO19`） | USB-C 座 | 合宙官方 wiki「特别注意」第 2 条 |
| Flash | **4MB**（板载外置 SPI Flash，DIO 模式） | 模组/板级 | 合宙官方 wiki「二、硬件资源」第 1 条（`板载4MB`） |
| 主频 | 160 MHz（`f_cpu`） | 芯片 | PlatformIO 板定义 `build.f_cpu`（交叉核对） |

**要点两条**：

1. **LED 极性是"高电平有效"，与同芯片的 `espressif/esp32c3_supermini`（GPIO8、多数版本低电平点亮）
   → 相反** —— 板级事实按板写，**不能按芯片推**。
2. **`[flash] len = 4MB` 是板级事实**：ESP32-C3 裸片**没有内置 Flash**，容量在模组/板子上
   （芯片包里的 `flash_len` 是 **IROM 映射窗口** `0x42000000..0x42800000`，**不是**器件容量）。
   `zl probe flash` 的 Flash 范围检查读的就是这里的 `[flash] len`；拿不到就不放行（`E9304`，不跳过）。

## 本包提供什么、不提供什么

**提供**（板级名 → 芯片引脚，`src/lib.zl`）：

| 板级名 | 绑在 | 为什么 |
| --- | --- | --- |
| `led1` | `chip.gpio12`（`Gpio.Output`，高电平有效） | 板载 LED `D4` |
| `led2` | `chip.gpio13`（`Gpio.Output`，高电平有效） | 板载 LED `D5` |
| `btn1` | `chip.gpio9`（`Gpio.InputPullUp`） | `BOOT` 按键（按下拉低） |
| `uart1` | `chip.gpio21`（`Uart`） | UART0 的 TX 脚（引到排针） |

**故意不提供**：`[clock]`（时钟树序列无来源）、排针上的 PWM/I2C/SPI 绑定（那是**外接**事实，
不是板载器件）、`RST` 按键（接复位脚，不是 GPIO）、WS2812（这两颗是普通贴片 LED）。
理由逐条写在 [`SOURCE`](SOURCE) 与 `zl.toml` / `src/lib.zl` 的注释里。

## 未验证（如实标注）

- **"烧完复位真的跑起我们的 app" 未验证** ✗ —— 我们的应用镜像**缺少引导链**
  （`spec/packages.md` §4.5 的三层表：镜像格式 ✅ / 烧写偏移 ✅ / 板上启动 ❌）。
  本机实测到的是"进下载模式 ✓、只读识别 ✓（魔数 `0x1B31506F`、`chip_id = 5`）、
  真烧一次 + 读回逐字节对账 ✓"。
- **LED 在真板上真的亮**：未验证（没烧过带 LED 逻辑的镜像）。
- **经典款（焊了 CH343 USB-TTL 的版本）**：那条路未验证（本机是新款 USB 直连）。
- **`[flash] len` 与实物一致**：来源是厂商 wiki + PlatformIO 板定义交叉一致，**没有读 `RDID` 实测**。
- **原理图 / PCB 源文件未取得**：wiki 的「硬件资料」子页实测返回对象存储的 404 页面
  （`https://wiki-zh.luatos.org/chips/esp32c3/hardware.html`，HTTP 200 但是 "Object not found"）
  ⇒ 只写在原理图上的东西（丝印、限流电阻、上下拉）本包**一律不写**。
