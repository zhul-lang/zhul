/* libm 的**声明子集**（本仓库自写；与 `src/zl_esp_libc.c` 的实现一一对应）
 *
 * 为什么要这一份：`<math.h>` 不在 clang 的 freestanding 头里（`<stdint.h>` / `<stdbool.h>`
 * 在），而 vendor 的 `espressif__esp-zigbee-lib/include/esp_zigbee_type.h:12` 无条件
 * `#include <math.h>` ⇒ 没有这一份，任何 include `esp_zigbee_core.h` 的翻译单元都在
 * 第一行就报 `'math.h' file not found`。
 *
 * **只声明我们真的实现了的符号**：`src/zl_esp_libc.c` 的 `floor()` 是这套归档唯一需要的
 * libm 符号（`libpp.a` 的 `if_hwctrl.o` 引用它；见那里的注释）。别的 libm 函数**故意不声明**
 * —— 用了就是编译期未声明 / 链接期缺符号，两者都会**点名**，不会静默返回 0。
 *
 * 与同目录其它头一样：这是**声明**，实现只有一份（`src/zl_esp_libc.c`）。
 */
#pragma once
#ifdef __cplusplus
extern "C" {
#endif

/* C 标准把这两个 typedef 放在 `<math.h>` 里（C11 §7.12）。**他们必须在这里**：
 * vendor 的 `esp_zigbee_type.h` 用 `float_t` 当结构体字段类型（ZCL 的 analog value /
 * 温湿度 / PM2.5 那些 attribute 结构），而它的唯一来源就是这个头。
 * 取值：RISC-V IMAC **没有 FPU**（`chip.toml` 的 `has_fpu = false`）⇒ `FLT_EVAL_METHOD`
 * 是 0 ⇒ `float_t` = `float`、`double_t` = `double`（C11 §5.2.4.2.2 的实现定义值）。 */
typedef float float_t;
typedef double double_t;

/* 向下取整（向负无穷）。实现见 `src/zl_esp_libc.c`（只用 ROM libgcc 的 `__fixdfdi`）。 */
double floor(double x);

#ifdef __cplusplus
}
#endif
