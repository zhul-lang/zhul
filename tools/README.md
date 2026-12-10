# `tools/` 脚本清单

> 由各脚本自己的模块 docstring 生成；用法与参数以 `--help` 为准。
> 这份文件回答一个问题：**「跑哪个脚本、大概要多久、会不会很慢」**。

| 脚本 | 作用 | `--check` | 备注 |
| --- | --- | --- | --- |
| `at-sink.py` | at-sink.py —— Mac 侧的本地 TCP 接收端：把 ESP-01S 通过 AT 指令送出来的行**原样打印**。 |  |  |
| `backend-compare.py` | 两个后端的横向对比：构建耗时、产物体积、支持度。 | ✓ |  |
| `bench.py` | zhul性能基线：运行时 / 代码体积 / 编译耗时。 |  |  |
| `check-assertions.py` | 断言强度审计（S2）：找出**能通过、但通过得没有意义**的断言。 |  |  |
| `check-capability-matrix.py` | 能力矩阵的**执行校验**与文档生成。 | ✓ | **约 1 小时** ✗（要跑全量矩阵才刷新 docs-site/reference/capabilities） |
| `check-diagnostic-args.py` | 诊断参数名校验：参数名必须与该错误码模板里的占位符对得上。 |  |  |
| `check-doc-snippets.py` | 校验文档站里的 ```zl 代码块**真的能编译**。 |  |  |
| `check-doc-status.py` | 文档状态标记门禁：能力状态**不许手写**。 |  |  |
| `check-docs.py` | 校验zhul设计文档的一致性。 |  |  |
| `check-editor-plugins.py` | 校验编辑器插件工程内部与仓库之间的一致性（**离线**可跑，无需 JDK / IDE）。 | ✓ |  |
| `check-packages.py` | 社区包门禁：仓库里**每一个包**都必须是合规的、且能真的编译。 | ✓ |  |
| `check-shared-facts.py` | 共享事实校验（T3）：这份文档是给zhul-simulation/zhul-hardware对接用的，它**必须与实现一致**。 |  |  |
| `check-stdlib-methods.py` | 标准库参考的**穷尽执行校验**。 |  |  |
| `fetch-idf-includes.py` | 把 esp-idf 头文件的 **#include 闭包**落进芯片包的 `vendor/idf/include/`。 |  |  |
| `gd32vf103-enter-boot.py` | GD32VF103 串口引导：进引导模式的自查 + 握手（0x7F）逐帧取字节。 |  |  |
| `gen-diagnostics.py` | 从 spec/diagnostics.json 生成 crates/zl-diag/src/codes.rs。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-docs-site.py` | 从 spec 与源码生成zhul官方文档站的**参考类页面**，并做一致性校验。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-idf-app-ld.py` | 把 esp-idf 的链接脚本**片段**拼成一条可供 rust-lld 直接吃的脚本。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-idf-sdkconfig.py` | 由 `vendor/idf/sdkconfig` 生成 `vendor/idf/sdkconfig.h`（机械转换 + 一处**具名覆盖**）。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-readme-numbers.py` | 把 README 里的**数字**从"手写"改成"脚本核对/生成" —— 根治数字漂移。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-rp-boot2.py` | 从**入库的 pico-sdk 原文**重新生成 RP2040 / RP2350 的二级引导 blob，并核对 SHA-256。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-rp-registers.py` | 从**入库的 pico-sdk 原文**机械生成芯片包的 `registers.h`（RP2040 / RP2350）。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `gen-stdlib.py` | 由 spec/stdlib.json 生成 crates/zl-spec/src/stdlib.rs（数据表）。 | ✓ | 生成器（带 `--check` 时不写盘） |
| `import-cmsis-svd.py` | CMSIS-SVD 公开语料 → **社区支持包**（`packages/community/<厂>/<型号>/`）导入流水线。 | ✓ |  |
| `lsp-bench.py` | LSP 编辑延迟计时：真起 `zl lsp`，模拟"一个多模块工程里连续敲字"。 |  |  |
| `lsp-smoke.py` | 真进程 LSP 冒烟：起 `zl lsp`，走 stdio，发 initialize/didOpen，读诊断与大纲。 |  |  |
| `release-check.py` | 发布检查：把「能不能发」拆成一条条**可执行**的检查，一次跑完并给表。 | ✓ | **收尾轮专用，全量约 60 分钟** ✗ |
| `release-package.py` | 发布打包 + **从零解包验证**（"可发布"的最后一公里）。 |  |  |
| `sync-editor-grammars.py` | 把语法高亮文件同步到各消费方（**单一来源**，避免三份副本漂移）。 | ✓ |  |
| `uart-selftest.py` | 串口自检：适配器回环 / 板端回显 / 板端节拍流。 |  |  |

## 耗时的坑（重要 ✗）

```
check-capability-matrix.py   ~1 小时     ⇒ 只在发布前跑；平时它挡路 ✗
release-check.py             全量约 60 分钟（含 cargo test --workspace）⇒ 收尾轮专用 ✗
check-packages.py            数十秒（133 包）✓
check-assertions.py          数秒 ✓
check-docs.py                数秒 ✓
gen-docs-site.py             ~10 秒 ✓
gen-readme-numbers.py        数秒 ✓（--check 可进 CI）
```
