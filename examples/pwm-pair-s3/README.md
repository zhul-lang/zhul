# `examples/pwm-pair-s3` —— ESP32-S3 互补 PWM（MCPWM0 + 硬件死区）（**真板未验证 ✗**）

`PwmPair` 是 **决策 6 B 路线**落地的新族：一对输出（主 + 互补）+ **硬件死区**，走 **MCPWM0**
（不是 LEDC——LEDC 逐寄存器没有死区/互补，见 `docs/23 §7.3`）。示例：**GPIO4 = PWMxA（主）**、
**GPIO5 = PWMxB（互补）**、**20 kHz**、**死区 500 ns**。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/pwm-pair-s3/main.zl
```

产物：`target/zl-build/xtensa-release-pwm-pair-s3-main/`（**约 659 B / 65 条指令**，含 `app.bin`/`app.hex`/`app.lst`）。

## 语法（双引脚怎么写）

```zl
periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {
  pin_b = chip.gpio5
}
drv.set(50)
```

`on` 是主输出（PWMxA），periph 体内固定名 **`pin_b`** 是互补输出（PWMxB）。选这个写法是因为
periph 体内的 `名字 = 路径` 设置语法**本来就有**，**零语法改动**；`on (a, b)` 这种元组写法当前
不支持（要支持需改 `crates/zl-syntax`）。

## 它用到的能力（都有 TRM 出处，逐条见 `main.zl` 头注释）

| 能力 | 出处 |
| --- | --- |
| MCPWM0 基址 `0x6001_E000`、第 36 章 | TRM **p.408**；**p.1327 起** |
| 硬件死区（上升/下降沿独立）| **p.1327 §36.2**、**Table 36.3-1 p.1331**、**p.1355** 公式、`DT0_CFG` **p.1379** |
| 时钟门/复位 `SYSTEM_PWM0_CLK_EN`/`_RST`（bit18，复位 0）| **p.831 / p.833** |
| `PWM_clk = 6.25 ns × (CLK_PRESCALE+1)` | **p.1364**（本后端 PRESCALE=0 ⇒ 160 MHz，**推论，未实测**）|
| `fPWM = PT0_clk/(PERIOD+1)` | **p.1333 §36.3.2.2**；20 kHz ⇒ PERIOD=7999 |
| 占空比 → `GEN0_TSTMP_B`、A/B 动作、端点 `GEN0_FORCE` | **p.1375/1377/1378/1376**、Figure 36.3-15 **p.1344** |
| 影子寄存器（TEZ 生效）| `UPDATE_CFG.GLOBAL_UP_EN` **p.1405** |
| 引脚经 GPIO 矩阵（信号 160/161）| **p.489 Table 6.11-1**；`GPIO_FUNCx_OUT_SEL_CFG` **p.508**；Pin 9/10 Datasheet **p.16** |

## 语义

- `set(percent)`：`percent` = **主输出（PWMxA）高电平占比**；互补输出 = 反相再扣掉死区；
- 中间档 `TSTMP_B = round(percent·N/100) + RED`（TEZ 影子更新，无半周期毛刺）；
- `0%`/`100%`：用 `GEN0_FORCE` 输出**恒定**电平（不是靠比较值去凑）；
- 「占空比 + 2×死区」超过周期 ⇒ 编译期 `E8002` / 运行期停机（**不夹取**）。

## 真板怎么验（**尚未做 ✗**）

1. 烧写（仓库目前**没有 S3 探针**，用 esptool 或 ESP-IDF；见 `docs/26` 的 S3 节）：

   ```sh
   # 示例（具体串口号/引导方式按你的板子）
   esptool.py -p /dev/cu.usbserial-XXXX write_flash 0x0 ../../target/zl-build/xtensa-release-pwm-pair-s3-main/app.espimage.bin
   ```

2. **示波器双通道**（GPIO4 / GPIO5）：
   - 周期应 **50 µs**（20 kHz）；
   - 两路**互补**：A 高时 B 低，A 低时 B 高；
   - **死区 500 ns**：A 的上升沿比 B 的下降沿晚约 500 ns、B 的上升沿比 A 的下降沿晚约 500 ns
     （AHC 模式：A 升沿延迟 RED、B 升沿延迟 FED，TRM Figure 36.3-22 **p.1353**）；
   - `set(0)`/`set(100)` 时两路为**恒定电平**（无脉冲）。
3. 换脚：把 `on chip.gpio4`/`pin_b = chip.gpio5` 换成其它 GPIO，验证矩阵路由（信号 160/161 不变）。

**未验证 ✗**：本机没有 S3 板与示波器；证据 = 构建产物 + `cargo test -p zl-cgen-xtensa`（199 条，
含 MCPWM 初始化**逐寄存器写序列** 22 条、频率/死区/duty_plan 单测）＋ `xtensa_build`（25 条 e2e，
含 `PwmPair` 真构建断言 15 个 MCPWM 寄存器偏移/两脚矩阵地址/MOVI 160/161）。
`PWM_clk = 160 MHz` 是 TRM 公式推论（**不是实测**）。
