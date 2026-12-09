# 社区支持包：freescale/mke04z1284

社区支持：SVD 生成；缺：cpu_hz、max_sysclk_hz、pin 表；未验证上板

| 项 | 状态 | 出处 / 缺什么 |
| --- | --- | --- |
| 寄存器映射 `registers.h` | ✓ 生成 | SVD（`zl svd --check` ✓） |
| 中断表 `interrupts.h` | ✓ 生成 | SVD |
| `target` / `cpu` | ✓ 生成 | SVD 的 `<cpu><name>` = CM0PLUS ⇒ zhul/cortex-m0plus |
| `has_*` 机器事实 | ✓ 生成 | 指令集包 zhul/cortex-m0plus（SVD <fpuPresent>=false） |
| `flash_*` / `ram_*` | ✗ | SVD **无 `<memory>` 块**；需要数据手册 |
| `cpu_hz` / `max_sysclk_hz` | ✗ 缺 | SVD 不含主频；需要数据手册 |
| `[pin.*]` 引脚能力表 | ✗ 缺 | SVD 不含封装引脚；需要数据手册 |
| `drivers.h` / `registers.c` | ✗ 未实现 | 需要数据手册的驱动行为 |
| 上板验证 | ✗ 未验证 | 没有板子 |

机器可读清单：`spec/community-packages.json`（freescale/mke04z1284 一条）。
上游 SVD：`packages/community/freescale/mke04z1284/vendor/MKE04Z1284.svd`（SHA-256 `17beb67b01a2c240…`，许可证：SVD 文件内 <licenseText>：Redistribution and use in source and binary forms, with or without modification, are permitted provided that the following conditions are me）。

本目录由 `tools/import-cmsis-svd.py` 生成；`zl svd --check` 会核生成物与 SVD 是否一致。
