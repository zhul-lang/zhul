---
title: 文档总览与阅读路径
description: zhul官方文档的结构与推荐阅读顺序
---

# 文档总览与阅读路径

zhul（Zhulong）是**面向 STM32 等裸机目标的嵌入式语言与工具链**。
这份站点同时服务两类读者：**要写固件的人**和**要理解/扩展实现的人**。

## 三类文档，各管一件事

| 部分 | 回答的问题 | 什么时候看 |
| --- | --- | --- |
| [指南](/guide/getting-started) | 怎么装、怎么写第一个程序、怎么烧进板子 | 第一次接触 |
| [语言参考](/language/) · [标准库](/stdlib/) | 语法怎么写、类型怎么算、外设怎么用 | 天天查 |
| [包与构建](/packages/) · [工具链](/toolchain/) | 依赖怎么组织、芯片包怎么来的、CLI 怎么用 | 建工程、接新芯片 |
| [内部实现](/internals/) · [设计文档](/design/) | 编译器怎么分层、为什么这么设计 | 想改实现或评审设计 |

## 建议的阅读顺序

1. **[安装与第一个程序](/guide/getting-started)** —— 五分钟内让 LED 闪起来（宿主档先跑通，再上真机）。
2. **[项目结构与 zl.toml](/guide/project)** —— 一个zhul工程长什么样。
3. **[语言总览](/language/)** —— 用一段完整程序建立整体印象，对照 C 看差异。
4. 需要什么查什么：
   - 语法细节 → [词法与关键字](/language/lexical)、[表达式与运算符](/language/expressions)、[语句与控制流](/language/statements)
   - 数据结构 → [类型系统](/language/types)
   - 状态机 → [状态与状态机](/language/state)
   - 点灯 / ADC / PWM / 串口 → [外设与引脚绑定](/language/peripherals)、[外设类型与方法](/stdlib/peripherals)
   - 定时与中断 → [中断、周期任务与并发](/language/concurrency)
   - 报错了 → [错误码全表](/reference/diagnostics)、`zl explain <码>`
5. 上真机 → **[构建、烧写与调试](/guide/build-and-flash)**。
6. 接新芯片 → **[由 SVD 生成芯片包](/packages/svd)**。

## 文档的可信度约定

这份文档有两条硬规矩，用于避免"文档和实现对不上"：

1. **速查类内容全部由源生成**。关键字、运算符、文法、标准库、错误码、CLI 用法、示例输出
   都由 `tools/gen-docs-site.py` 从 `spec/*.json`、`spec/grammar.ebnf` 与源码同步生成，
   页面上会标注 `[生成]`。生成脚本带 `--check`，在门禁里运行：
   ```console
   $ python3 tools/gen-docs-site.py --check
   ```
   它还会校验本页侧边栏列出的每个链接都真实存在，防止"目录里有、页面上没有"。
2. **未实现的东西会写明"未实现"**。zhul的实现是分阶段推进的，凡是尚未落地的能力
   （例如 `for` 循环、数组字面量初值、带载荷的联合分支在某个后端上的支持），
   文档里都会显式标注状态，而不是写成"已支持"。

::: tip 想知道某个特性是否已实现
最快的办法是直接问编译器：写一小段代码用 `zl check` 跑一下。
语言层不支持的构造通常给 `E8002`（后端尚不支持）或语法错误，并且会告诉你缺什么。
:::

## 相关

- [安装与第一个程序](/guide/getting-started)
- [语言总览](/language/)
- [示例导览](/guide/examples)（每个示例都可以宿主档直接跑）
