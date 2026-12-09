# 社区支持包：atmel/atsaml11e16a

社区支持：SVD 生成；缺：cpu_hz、max_sysclk_hz、pin 表；未验证上板

| 项 | 状态 | 出处 / 缺什么 |
| --- | --- | --- |
| 寄存器映射 `registers.h` | ✓ 生成 | SVD（`zl svd --check` ✓） |
| 中断表 `interrupts.h` | ✓ 生成 | SVD |
| `target` / `cpu` | ✓ 生成 | SVD 的 `<cpu><name>` = CM23 ⇒ zhul/cortex-m23 |
| `has_*` 机器事实 | ✓ 生成 | 指令集包 zhul/cortex-m23（SVD <fpuPresent>=false） |
| `flash_*` / `ram_*` | ✗ | SVD **无 `<memory>` 块**；需要数据手册 |
| `cpu_hz` / `max_sysclk_hz` | ✗ 缺 | SVD 不含主频；需要数据手册 |
| `[pin.*]` 引脚能力表 | ✗ 缺 | SVD 不含封装引脚；需要数据手册 |
| `drivers.h` / `registers.c` | ✗ 未实现 | 需要数据手册的驱动行为 |
| 上板验证 | ✗ 未验证 | 没有板子 |

机器可读清单：`spec/community-packages.json`（atmel/atsaml11e16a 一条）。
上游 SVD：`packages/community/atmel/atsaml11e16a/vendor/ATSAML11E16A.svd`（SHA-256 `ec339d65ce79cfbd…`，许可证：The files in this directory are licensed under either the BSD license (see embedded file comments) or, if obtained via t）。

本目录由 `tools/import-cmsis-svd.py` 生成；`zl svd --check` 会核生成物与 SVD 是否一致。
