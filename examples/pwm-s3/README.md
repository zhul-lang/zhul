# `examples/pwm-s3` —— ESP32-S3 PWM（LEDC 通道 0，1 kHz，10%→100%）（**真板未验证 ✗**）

用 `Pwm(hz = 1_000)` 在 **GPIO11** 上输出 1 kHz PWM；先 `set(50)`，然后 `while` 循环里从 10% 走到 90%，
最后 `set(100)`。既覆盖**编译期常量占空比**（下译期算好），也覆盖**运行期表达式占空比**（越界检查 + 软乘/软除）。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/pwm-s3/main.zl
```

产物在 `target/zl-build/xtensa-release-pwm-s3-main/`（本示例约 **908 B 扁平镜像 / 152 条指令**，五件产物齐全）。

## 引脚（**必须走 GPIO 矩阵，LEDC 没有 IO MUX 直连输出**）

| 信号 | GPIO | 出处 |
| --- | --- | --- |
| `ledc_ls_sig_out0`（通道 0） | **GPIO11** | TRM **p.485–486 Table 6.11-1** 信号 **73**；`GPIO_FUNC11_OUT_SEL_CFG.OUT_SEL=73`、`OEN_SEL=0`（p.508）；IO_MUX `MCU_SEL=1`（p.477/p.514）|

## 它用到的能力（都有 TRM 出处）

- LEDC 基址 `0x6001_9000`（TRM p.408，第 35 章 p.1310 起）。
- `SYSTEM_LEDC_CLK_EN`/`SYSTEM_LEDC_RST` = `PERIP_CLK_EN0`/`PERIP_RST_EN0` **bit12**：**时钟门复位值是 0**
  ⇒ 后端在 `fn main` 入口显式开时钟 + 复位脉冲（p.831/p.833）。
- 时钟：`LEDC_CONF.APB_CLK_SEL=1`（APB_CLK，p.1312）；小数分频 `CLK_DIV = A + B/256`（**p.1312 §35.3.2.2**）；
  **`fPWM = f_clk/(CLK_DIV·2^DUTY_RES)`**（**p.1313 §35.3.2.3**）；本示例取 1 kHz 下最大可用分辨率
  （DUTY_RES=14、CLK_DIV≈4.88）。
- 占空比：`duty = round(percent·2^DUTY_RES/100)`，写 `LEDC_CH0_DUTY`（bits18:0，p.1321）+ `PARA_UP_CH0`
  （下次溢出生效，p.1313/p.1315）；`HPOINT=0` ⇒ 高电平占比 = `duty/2^RES`。
- 运行期 `percent` 越界 ⇒ 后端生成 `percent ≤ 100` 检查，越界 `a2=5` + `ILL` 停机（**不夹取**）。

## 已知假设 / 未验证 ✗

1. **时钟树假设**：后端不配 PLL/APB，假设二级引导已把 APB 配成 **80 MHz**（`fPWM` 公式的分子来自 APB_CLK，
   TRM p.533 Table 7.2-4）。实际 APB 不同则实际频率按比例偏。
2. **未做**：`invert`/`complementary`/`dead_time_ns`（MIR 里还没有字段）、多通道（8 通道/4 定时器）、
   渐变/中断/dither。
3. **本机没有 S3 板、没有示波器** ⇒ 波形一次都没量过；证据只有构建产物与
   `cargo test -p zl-cgen-xtensa`（184 条）＋ `cargo test -p zl --test xtensa_build`（20 条）。

## 真板怎么验

GPIO11 接 LED（串限流电阻）或示波器：复位后占空比约 10%（若从 10% 起）逐步走到 90%、然后 100%；
示波器量周期应为 **1 ms**（1 kHz）、占空比与 `set()` 的百分比一致；再单独测 `pwm.set(0)` / `set(100)` 两个边界。
