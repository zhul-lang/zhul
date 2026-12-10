---
title: 编辑器与 LSP
description: zl lsp 的能力、JSON 诊断与各 IDE 的接入方式
---

# 编辑器与 LSP

zhul自带 LSP 服务器：`zl lsp`（stdio）。VSCode 与 JetBrains 插件都只是它的客户端，
因此**语言能力只有一份实现**，插件侧不重复造类型检查。

## 支持的 LSP 能力

| 能力 | 说明 |
| --- | --- |
| 诊断（`publishDiagnostics`） | 跨模块的项目级静态检查，未保存内容优先于磁盘 |
| 补全（`completion`） | 关键字、内建函数、外设类型与配置参数、符号、`state` 字段与句柄方法 |
| 悬停（`hover`） | 关键字说明、内建函数签名、外设能力与表达式类型 |
| 跳转定义（`definition`） | 本文件顶层符号、`state` 字段与跨模块符号 |
| 引用查找与重命名（`references` / `rename`） | 跨文件查找引用并安全重命名标识符 |
| 文档大纲与语义高亮（`documentSymbol` / `semanticTokens`） | 顶层声明大纲与精准语法语义着色 |
| 格式化（`documentFormatting`） | 与 `zl fmt` 一致的代码格式化 |

```console
$ zl lsp          # 以 LSP 服务器方式运行（stdio）
```

::: tip 为什么诊断能跨文件
`zl lsp` 会从打开的文件向上找 `zl.toml`，按 `src/main.zl` 做一次**项目级分析**，
并把编辑器里**未保存的内容**优先用于分析。所以改一个被引用的模块，另一个文件里的诊断也会跟着更新。
:::

## 语法高亮与语言配置

仓库里提供同一份 TextMate 语法（`editors/*/syntaxes/zl.tmLanguage.json`），
两边的插件都用它，颜色不依赖任何外部扩展。

| 文件 | 作用 |
| --- | --- |
| `zl.tmLanguage.json` | 关键字、类型、内建函数、时间字面量、四档溢出运算符的着色 |
| `language-configuration.json` | 括号配对、注释、缩进规则 |

## VSCode

```console
$ cd editors/vscode
$ bun install
$ bun run build     # 产出 dist/extension.js
$ bun run package   # 打出 .vsix（需要 @vscode/vsce）
```

安装后打开任意 `.zl` 文件即生效；扩展会自动寻找 `zl`（或从设置里指定路径）。

## JetBrains

`editors/jetbrains/` 是一个 Gradle 插件工程（Kotlin）：注册 `.zl` 语言、注释与括号匹配，
并打包同一份 TextMate 语法做高亮。**需要 JDK 17+ 与 Gradle 8.5+**。

```console
$ cd editors/jetbrains
$ gradle wrapper                 # 首次生成 wrapper（jar 是二进制，不入库）
$ ./gradlew buildPlugin          # 产出 build/distributions/zhul-zl-jetbrains-0.1.0.zip
$ ./gradlew runIde               # 起一个带插件的沙箱 IDE 手动验证
```

接入语言服务器：装 **LSP4IJ**（Community 与 Ultimate 都可用），
在 Settings → Languages & Frameworks → **Language Servers** 里新增一条：

| 字段 | 值 |
| --- | --- |
| Name | `Zhul (zl lsp)` |
| Command | `zl lsp`（建议写绝对路径，如 `/path/to/zhul/target/release/zl lsp`） |
| File type | `Zhul`，匹配 `*.zl` |

仓库里备好了可直接照抄的定义片段：`editors/jetbrains/src/main/resources/lsp4ij/zl-server.json`。
Ultimate 2024.1+ 也可以用 IDE 内置的 LSP 客户端，命令同样是 `zl lsp`。

## 相关

- [命令行参考](/toolchain/cli)
- [错误码速查](/reference/diagnostics)
