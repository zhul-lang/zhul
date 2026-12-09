# `examples/test-board` —— 板级外设 + 宿主测试（**真板未验证 ✗**）

演示两件**以前做不到**的事：

1. **生产代码直接驱动板级包导出的外设**：`board.led1.high()`（不再要求在本包重声明
   `periph led: Gpio.Output on board.led1`；MIR 会按板级包导出表合成带引脚的真外设）。
2. **同一份生产代码在宿主上测试**：`test` 块里 `bind board.led1 = FakeGpio()`，
   断言 `writes()` / `transitions()`——**不需要硬件、不需要仿真器**。

## 跑

```sh
# 宿主档真跑（1 条测试，几秒）
zl test examples/test-board/src/main.zl

# 真机档构建（bluepill / STM32F103C8T6）
zl build --release --target zhul/cortex-m3 examples/test-board/src/main.zl
```

宿主档预期输出：

```
运行测试：examples/test-board/src/main.zl
[1/1] 跨包板级外设：生产驱动 + 宿主 bind 假器件
全部 1 个测试通过
```

## 它用到的能力

| 能力 | 说明 |
| --- | --- |
| 跨包外设**生产驱动** | `board.led1.high()` 在非 test 代码可用；MIR 按板级包导出的 kind/pin/active_low 合成真外设（真机档会出现该引脚的初始化）|
| 跨包 **`bind`** | `bind board.led1 = FakeGpio()` 把板级包的外设替换成假器件（词法作用域；真机固件不编替身代码）|
| 假器件查询 | `writes()` / `transitions()` / `last()` 等（`FakeGpio`）|
| 状态访问器 | `test` 块通过只读函数读 `state`（`gates()`）|

## 边界（**未验证 ✗**）

- 本机**没有 bluepill 板**：真机档只验证到"构建出产物"，没有上板量 LED/电平；
- 假器件是**宿主档模型**，不等于真实引脚时序（真机档不编 `zl_fake_*`/`__zl_test_*`）；
- 更完整的真板步骤见 [`docs/26`](../../docs/26-真板验证手册.md)。
