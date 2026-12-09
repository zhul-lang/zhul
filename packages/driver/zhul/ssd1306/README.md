# zhul/ssd1306

SSD1306 OLED 的**协议侧**驱动：命令表、显存布局、`set_pixel`。

## 为什么没有 `init()` / `flush()`

zhul目前（0.3.x）有一条硬边界：**外设方法调用只能出现在应用根模块**。

| 写法 | 结果 |
| --- | --- |
| 根模块里 `oled.send(cmd)` | ✅ |
| 根模块里 `fn f(v: bool) { led.set(v) }` | ✅（句柄在函数体里被捕获） |
| `fn f(dev: I2c)` —— 句柄作参数 | ⛔ `E8002` |
| 依赖模块（含本包）里调用外设方法 | ⛔ `E8002` `外部命名空间调用` |
| 数组作函数参数 `fn f(buf: u8[16])` | ⛔ `E8002` `数组形参（需要指针与别名分析）` |

所以本包只负责**算**：算命令、算显存下标、算"某位点亮后的字节值"。
把字节写回缓冲、再送出去的那几行，写在**应用的根模块**里（那里既能拿句柄、也能改数组）：

```zl
import "zhul/bluepill" as board
import "zhul/ssd1306" as oled

periph i2c: I2c on board.ldr1          // 实际项目里换成你接屏的那组引脚
state S = { fb: u8[1024] = 0 }

fn draw_dot(x: u8, y: u8) {
  let i: u16 = oled.index_of(x, y)
  state.fb[i] = oled.with_pixel(state.fb[i], y, true)
}
```

限制与进展：`spec/packages.md` §1.1、[能力矩阵](/reference/capabilities)。

## 校验

```console
$ zl pkg check packages/driver/zhul/ssd1306
```
