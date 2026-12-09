# `examples/pwm-pair-multi-s3` —— 多对互补 PWM（MCPWM 多对/多模块）（**真板未验证 ✗**）

演示 `PwmPair` **多对**：三对输出（GPIO4/5、GPIO6/7、GPIO8/9），其中两对 20 kHz（**共享一个 timer**）、
一对 1 kHz（独立 timer）。实现见 `crates/zl-cgen-xtensa` 的 `plan_mcpwm_pairs`/`McpwmFacts::for_module`。

## 构建

```sh
cargo run -p zl -- build --release --target espressif/xtensa-lx7 examples/pwm-pair-multi-s3/main.zl
```

实测产物：**1305 B / 139 条指令**（`app.bin` 与 `app.hex` 逐字节一致，HEX 84 条记录自检通过）。

## 资源规则（有 TRM 出处）

| 规则 | 出处 |
| --- | --- |
| 每对占一个 operator；**每模块 3 operator/3 timer ⇒ 最多 6 对**（MCPWM0 前 3、MCPWM1 后 3）；第 7 对 `E8002` | TRM **p.1329 §36.3**、**p.408/p.409** |
| 同模块内**同 `hz` 共享 timer**（`TIMERx_CFG0` 只写一次）；不同 `hz` 各占 timer | `TIMERx_CFG0` **p.1364** |
| MCPWM0 信号 **160..165**（op0..2 × A/B），MCPWM1 信号 **166..171** | TRM **p.489 Table 6.11-1** |
| 引脚经 `GPIO_FUNCx_OUT_SEL_CFG` + IO_MUX | **p.508/p.514** |
| `PWM_clk = 6.25 ns × (PRESCALE+1)`（本后端 PRESCALE=0 ⇒ 160 MHz，**推论**） | **p.1364** |
| 死区量化 6.25 ns/tick（AHC 模式） | **p.1352 Table 36.3-6**、**p.1355** |

## 双重写法都支持（语法糖）

```zl
// 推荐：元组
periph drv_a: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)
// 等价旧写法
periph drv_b: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio6 { pin_b = chip.gpio7 }
```

两种写法产物**逐字节相同**（`crates/zl/tests/pair_syntax.rs` 3 条 e2e）。

## 真板怎么验（**尚未做 ✗**）

1. 逻辑分析仪/示波器多通道量：
   - GPIO4/5、GPIO6/7：**20 kHz（周期 50 µs）**，各自互补 + 死区 500 ns；
   - GPIO8/9：**1 kHz（周期 1 ms）**，死区 1 µs；
   - 两组 20 kHz 的相位一致（共享 timer0 ⇒ 同一计数器/同一 TEZ，应同相）。
2. 第 7 对：写 7 个 `PwmPair` ⇒ 应报 **`E8002`（2 模块 × 3 operator = 最多 6 对）**。
3. 4 对：前 3 对在 MCPWM0、第 4 对自动落 **MCPWM1**（基址 `0x6002_C000`、信号 166 起）——量第 4 对时注意信号/引脚矩阵不同。

**未验证 ✗**：无 S3 板与示波器；`PWM_clk=160 MHz` 是 TRM 公式推论，不是实测；多对相位/死区/波形只能上板量。
