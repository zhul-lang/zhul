# examples/blink-c6 —— ESP32-C6（CH343 串口版）真机交替闪灯

## 跑法（本机已实测通过，2026-10-20）

```sh
# ① 构建（C6 = RV32IMAC；产物是 ESP 应用镜像 app.espimage.bin）
target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang examples/blink-c6/main.zl

# ② 烧进 factory 分区（0x10000；不动 0x0 的二级引导与 0x8000 的分区表）
cd examples/blink-c6
../../target/release/zl flash ../../target/zl-build/rv32imac-release-blink-c6-main/app.espimage.bin \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801

# ③ 看输出（115200 8N1）
screen /dev/cu.usbmodem5CCD0033801 115200     # 或任意串口工具；退出 screen：Ctrl-A K
```

## 真板上看到什么（实测原始字节）

```
43362d424f4f542d4f4b0d0a   "C6-BOOT-OK\r\n"
43362d414c4956450d0a       "C6-ALIVE\r\n"   × N，实测周期 1.01–1.02 s
```

`C6-BOOT-OK` 是 `fn main` 的第一条语句（CPU 在跑、ROM 控制台通、GPIO 初始化没停机）；
`C6-ALIVE` 每一秒一行。**两根 LED 的交替**：GPIO4 与 GPIO5 反相，各 500 ms 一次
—— 这一条**只能靠人看**（本机没有逻辑分析仪/摄像头对着板子）。

## 接线

两颗 LED（各串 330Ω）分别接 **GPIO4**、**GPIO5**，共阴极到 GND；两灯交替亮。

**为什么是 4/5，以及哪些脚不能用**（详见 `main.zl` 头部）：
GPIO12/13 是 USB-Serial/JTAG（esptool `targets/esp32c6.py:227-233` 原文）；
GPIO16/17 是控制台（真板实测，GPIO16 = U0TXD）；GPIO8 是板载 WS2812 的数据线
（出厂固件日志）。

## 这一版与 C3 版的**实质差别**：没有 `every`

C6 的芯片包**没有节拍中断**（SYSTIMER/中断矩阵的寄存器事实本机取不到，见
`packages/chip/espressif/esp32c6/SOURCE` §7）⇒ `zl_tick_ms` 不会自己走 ⇒ `every` 永远不会触发。
所以这里用 `loop { … busy_wait_us(500_000u32) … }`：**阻塞延时**、单线程、没有调度器。
同一条边界也意味着 `us_now()` / `us_since()` 在 C6 上**构建期点名**（不是静默返回 0）。

## 踩过的坑（都在这条链上真实发生过）

1. **镜像只有一段 flash 段 ⇒ 二级引导断言失败**：
   `Assert failed in unpack_load_app, bootloader_utility.c:764 (rom_index == 2)`。
   C6 的 D/I 虚拟地址共用，引导要求段表里恰好两段落在 flash 窗口；修法是让 `.data` 非空
   （芯片包 `registers.c` 里两个有初值的静态变量），于是 `.data` 的装载镜像落到链接脚本
   本来就留好的 `FLASH_DATA` 页。镜像因此 68000 B → 131120 B（多一段页对齐填充）。
2. **C3 的复位序列不适用**：CH343 是外置 USB-TTL，必须用 esptool 的 `ClassicReset`
   （`reset.py:86-99`），不是内置 USB-JTAG 那一套（`reset.py:110-131`）。
3. **C3 的魔数/chip_id 不适用**：C6 的魔数是 `0x2CE0806F`、`IMAGE_CHIP_ID = 13`
   （C3 是四个魔数之一 + 5）；识别函数以前写死 C3 的表，现在按芯片包取值。
4. **RTC 看门狗**：不关的话应用约 9 s 被复位（出厂引导在装应用时喂狗，进应用后没人喂）。

## 未验证

* **LED 到底亮不亮**（需要人看）：GPIO 输出链路的间接证据是"上拉读回 = 1"
  （`p4.is_high()` 在真板上打印 1，见 `SOURCE`）与 ROM `gpio_output_set` 被调用；
  但没有测量焊盘电压。
* **GPIO5 作为输出**只与 GPIO4 同一条代码路径（同一组 ROM 函数），没有单独实验。
* 4800/9600 等**其它波特率**：不写分频器（见芯片包 SOURCE），只支持引导器留下的 115200。
