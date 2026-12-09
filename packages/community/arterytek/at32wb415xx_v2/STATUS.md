# 社区支持包：arterytek/at32wb415xx_v2

社区支持：SVD 生成；缺：cpu_hz、max_sysclk_hz、pin 表；未验证上板

| 项 | 状态 | 出处 / 缺什么 |
| --- | --- | --- |
| 寄存器映射 `registers.h` | ✓ 生成 | SVD（`zl svd --check` ✓） |
| 中断表 `interrupts.h` | ✓ 生成 | SVD |
| `target` / `cpu` | ✓ 生成 | SVD 的 `<cpu><name>` = CM4 ⇒ zhul/cortex-m4f |
| `has_*` 机器事实 | ✓ 生成 | 指令集包 zhul/cortex-m4f（SVD <fpuPresent>=true） |
| `flash_*` / `ram_*` | ✗ | SVD **无 `<memory>` 块**；需要数据手册 |
| `cpu_hz` / `max_sysclk_hz` | ✗ 缺 | SVD 不含主频；需要数据手册 |
| `[pin.*]` 引脚能力表 | ✗ 缺 | SVD 不含封装引脚；需要数据手册 |
| `drivers.h` / `registers.c` | ✗ 未实现 | 需要数据手册的驱动行为 |
| 上板验证 | ✗ 未验证 | 没有板子 |

机器可读清单：`spec/community-packages.json`（arterytek/at32wb415xx_v2 一条）。
上游 SVD：`packages/community/arterytek/at32wb415xx_v2/vendor/AT32WB415xx_v2.svd`（SHA-256 `f2c9ce838ea2043a…`，许可证：SVD 文件内 <licenseText>：ARM Limited (ARM) is supplying this software for use with Cortex-M processor based microcontroller, but can be equally used for other suitab）。

本目录由 `tools/import-cmsis-svd.py` 生成；`zl svd --check` 会核生成物与 SVD 是否一致。
