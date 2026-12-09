---
title: 编辑器与 LSP
description: zl lsp 的能力、JSON 诊断与各 IDE 的接入方式
---

# 编辑器与 LSP

zhul自带 LSP 服务器：`zl lsp`（stdio）。VSCode 与 JetBrains 插件都只是它的客户端，
因此**语言能力只有一份实现**，插件侧不重复造类型检查。

## 能力矩阵

<!-- capabilities:editor-lsp:start -->

LSP 能力（由协议端到端测试断言）

下面每一行都由 `zl-lsp` 的**真进程/进程内协议测试**覆盖：起服务器、发 `initialize`/`didOpen`、读响应。

### 已实现

| 能力 | 工具链 | 说明 |
| --- | --- | --- |
| [LSP：诊断（`publishDiagnostics`）](/toolchain/editor) | ✅ | 跨模块的项目级分析结果按文件发布；编辑器里未保存的内容优先于磁盘 |
| [LSP：补全（`completion`）](/toolchain/editor) | ✅ | 关键字、内建函数、外设类型与配置参数、本文件符号、`state` 字段、`别名.` 成员、句柄方法 |
| [LSP：悬停（`hover`）](/toolchain/editor) | ✅ | 关键字说明、内建函数签名、外设类型能力、表达式类型、`state` 字段类型 |
| [LSP：跳转定义（`definition`）](/toolchain/editor) | ✅ | 本文件顶层符号、`state` 字段，以及跨模块的 `别名.名字` |
| [LSP：文档符号（`documentSymbol`）](/toolchain/editor) | ✅ | 顶层声明大纲；`state` 的字段作为子符号 |
| [LSP：格式化（`documentFormatting`）](/toolchain/editor) | ✅ | 按括号深度重排缩进；以「token 序列不变」做安全网，改不动就不返回编辑 |

### 未实现（会回 `MethodNotFound`，不静默）

| 能力 | 工具链 | 说明 |
| --- | --- | --- |
| [LSP：引用查找 / 重命名 / 语义高亮](/toolchain/editor) | ⛔ | **未实现**：请求会回 `MethodNotFound`（-32601）而不是静默返回空——这一点由协议测试断言 |

<!-- capabilities:editor-lsp:end -->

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

::: warning 插件侧的验证状态
插件的**实际编译与在 IDE 里的加载**未在本仓库的构建环境验证（该环境没有 JDK/Gradle）。
已离线验证的是：`plugin.xml` 合法、其引用的实现类确实存在于 Kotlin 源码、
资源文件齐全、Gradle 版本字段一致、构建步骤写清（`tools/check-editor-plugins.py`）。
:::


## 机器可读诊断（不依赖 LSP）

```console
$ zl check --json src/main.zl
$ zl explain --all --json
```

可以把 JSON 喂给 CI（转 SARIF / JUnit）或自建工具链。

## 相关

- [编辑器与 LSP（设计）](/design/08-诊断接口与编辑器)
- [命令行参考](/toolchain/cli)
- [错误码全表](/reference/diagnostics)
