# spec/ —— 权威规范

本目录存放**规范性**文本：回答「到底是什么」，是实现与 agent 的唯一依据。
设计文档（[`../docs/`](../docs/)）回答「为什么这样设计」，两者不重复；冲突时以本目录为准。

| 文件 | 内容 | 状态 |
| --- | --- | --- |
| [`grammar.ebnf`](grammar.ebnf) | 完整文法（74 条产生式，机器可读） | ✅ |
| [`syntax.md`](syntax.md) | 语法：词法、关键字三分类、优先级、歧义消解、合法/非法对照 | ✅ |
| [`type-system.md`](type-system.md) | 类型分类、转换表、字面量定型、布局、引用参数 | ✅ |
| [`language-semantics.md`](language-semantics.md) | 内存、数值、求值顺序、时间、并发、状态机、UB 清单、优化契约 | ✅ |
| [`stdlib.md`](stdlib.md) | 内建函数与外设 API 全表、通道类型、事件闭集 | ✅ |
| [`packages.md`](packages.md) | 包种类、`zl.toml` / `chip.toml` / `probe.toml` / `target.toml` 字段、依赖解析、官方镜像源契约 | ✅ |
| [`probes.md`](probes.md) | 探针与烧录/调试接口：命令面、JSON 契约、能力矩阵、点名错误、退出码、后端（含自研 `probe-rs`）| ✅ |
| [`diagnostics.json`](diagnostics.json) | 错误码表（103 条，唯一来源；生成 `zl explain` 与 LSP 诊断） | ✅ |
| [`abi-and-targets.md`](abi-and-targets.md) | 目标矩阵、调用约定、布局、启动、库依赖、C 互操作、符号约定 | ✅ |
| [`json-schema/`](json-schema/) | 机器可读接口的 schema（diagnostics / netlist / report / probe-report） | ✅ |

## 一致性约束（由 `tools/check-docs.py` 校验）

1. `diagnostics.json` 的码集必须与 [`../docs/08-诊断接口与编辑器.md`](../docs/08-诊断接口与编辑器.md)§1.6 的表**逐条一致**。
2. 文档（`docs/` 与 `spec/`）中出现的任何 `Exxxx` / `Wxxxx` / `Hxxxx` 必须在该 JSON 中登记。
3. [`syntax.md`](syntax.md) 声明的每个关键字必须出现在 [`grammar.ebnf`](grammar.ebnf) 中。
4. 所有 JSON 必须可解析。

## 尚未规范化的部分

`Dac` / `Usb.Device` / `Rtc` / `Spi.Slave` / `I2c.Slave` 的方法集待定（P5+）；
泛型、浮点、异步、FPGA 硬件语义仍在 [OQ](../docs/11-风险与待决问题.md) 中。

## 规范 ↔ 校验脚本对照表

> 回答「**哪条规范由哪个脚本保证**」。改规范时跑对应的脚本；加规范时要加脚本 ✗。
> 用法：`python3 tools/<脚本> --check`（带 `--check` 的才是不写盘的校验）。

| 规范 | 校验脚本 | 它具体检查什么 |
| --- | --- | --- |
| `grammar.ebnf` / `syntax.md` | `cargo test -p zl-syntax`（`zl-syntax` 的测试） | 文法能解析全部 `examples/` 与 `tests/` 里的代码；非法样例被拒 |
| `type-system.md` / `language-semantics.md` | `cargo test --workspace`（`zl-hir` / `zl-mir` / `zl-cgen` 的测试） | 类型检查、求值顺序、UB 清单对应的诊断 |
| `stdlib.md` / `stdlib.json` | **`tools/gen-stdlib.py --check`** ＋ **`tools/check-stdlib-methods.py`** | `spec/stdlib.json` ↔ `zl-spec` 的注册表 ↔ 运行时 C 的方法名三处一致；每个方法有断言 |
| `diagnostics.json` | **`tools/check-docs.py docs`** ＋ `tools/check-diagnostic-args.py` | 111 条错误码在文档里**全部出现**（双向一致）；每个码的参数说明一致 |
| `packages.md` | **`tools/check-packages.py --quiet`** | 133 个包的结构/必填字段/`SOURCE`/无编造字段；白名单与 `standard.rs` 一致 |
| `probes.md` | **`tools/check-packages.py`**（探针包部分）＋ `cargo test -p zl --test probe_cli` | 13 个探针包的能力声明 ↔ `backend.rs` 的实现 ↔ CLI 的 `--format json` 同源 |
| `abi-and-targets.md` | **`tools/check-packages.py`**（target 包）＋ `cargo test -p zl-pkg` | 15 个指令集包的 `arch`/`cpu`/`thumb2`/`hw_divide` 字段 |
| `capabilities.json` | **`tools/check-capability-matrix.py`**（**~1 小时** ✗） | 183 条能力的三列 status ↔ verifier（`cargo test` / build 片段）；不跑它就**不会刷新** `docs-site/reference/capabilities.md` ✗ |
| `community-packages.json` | **`tools/check-packages.py`** | 1483 个社区包的结构/SOURCE/无编造字段三项 |
| `json-schema/*.json` | `cargo test -p zl --test probe_cli`（schema 与实现一致） | `probe-report.schema.json` 的 `required`/类型 ↔ 实际 `Report` 的字段 |
| **强断言纪律**（不是规范但是硬约束）| **`tools/check-assertions.py`** | 弱断言必须带理由注释；**0 条**为过 |

## 文档与代码的同步检查（跨目录）

| 检查 | 脚本 | 说明 |
| --- | --- | --- |
| 文档站与源码一致 | **`tools/gen-docs-site.py --check`** | `docs/` 与 `spec/` 生成到 `docs-site/` 后是否一致（含侧边栏链接完整性）|
| 文档内的代码块能跑 | **`tools/check-doc-snippets.py`** | 抽取文档里的示例代码块并实际编译/检查 |
| 文档格式（表格/围栏/链接）| **`tools/check-docs.py docs`** | 表格列数、围栏配对、相对链接、小节引用 |
| **数字不漂** | **`tools/gen-readme-numbers.py --check`** | README 里的 crate/示例/文档/包数量 ↔ 文件系统实测（可进 CI）|

## 一个"跑全量"的清单（发布前）

```bash
PY=python3
$PY tools/check-packages.py --quiet
$PY tools/check-assertions.py
$PY tools/check-docs.py docs
$PY tools/gen-docs-site.py --check
$PY tools/gen-stdlib.py --check
$PY tools/check-stdlib-methods.py
$PY tools/check-doc-snippets.py
$PY tools/gen-readme-numbers.py --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
# 慢的放最后（~1 小时）：
$PY tools/check-capability-matrix.py
```
