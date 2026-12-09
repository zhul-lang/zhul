---
title: 规范原文
description: 语言、类型、语义、标准库与 ABI 的规范文本
---

# 规范原文

这一部分是**规范原文**（来自仓库 `spec/`），是实现与文档共同的依据。
它们比"参考手册"更精确，适合用来确认边界行为。

| 文档 | 内容 |
| --- | --- |
| [语法规范](/reference/syntax) | 词法、文法、优先级与结合性 |
| [类型系统规范](/reference/type-system) | 类型规则、转换边界、布局 |
| [语义规范](/reference/language-semantics) | 求值语义、状态与并发语义 |
| [标准库规范](/reference/stdlib-spec) | 内建函数与外设类型的规范描述 |
| [目标与 ABI](/internals/abi) | 目标三元组、内存布局、调用约定 |
| [错误码全表](/reference/diagnostics) | 74 条诊断码（生成自 `spec/diagnostics.json`） |
| [能力矩阵](/reference/capabilities) | 每条能力的支持状态，**由脚本实际编译/运行断言**（生成自 `spec/capabilities.json`） |
| [发布检查清单](/reference/release-checklist) | 发版前逐项跑的可执行检查（`tools/release-check.py`） |

## 规范与生成物的关系

```
spec/diagnostics.json ──┐
spec/stdlib.json ───────┼──► 生成的 Rust 表（crates/zl-diag、crates/zl-spec）
spec/grammar.ebnf ──────┘         │
                                  └──► 本文档站的速查页（生成）
```

三处必须一致，由门禁脚本校验：

```console
$ python3 tools/gen-diagnostics.py --check
$ python3 tools/gen-stdlib.py --check
$ python3 tools/check-docs.py docs
$ python3 tools/gen-docs-site.py --check
```

## 相关

- [语言参考](/language/)
- [错误码全表](/reference/diagnostics)
