# zhul编辑器插件

两个主流 IDE 的插件都在这里。**语言能力只有一份实现**：`zl lsp`
（zhul自带的 LSP 服务器）。插件负责编辑器体验与接入，不重复实现类型检查。

```
editors/
├── syntaxes/                    语法高亮与语言配置的**单一来源**
│   ├── zl.tmLanguage.json       （VSCode / JetBrains / 文档站三处共用）
│   └── language-configuration.json
├── vscode/                      VSCode 扩展（bun + esbuild，可打 .vsix）
└── jetbrains/                   JetBrains 插件（Gradle + Kotlin，可打 .zip）
```

## 能力对照

| 能力 | VSCode | JetBrains |
| --- | --- | --- |
| 语法高亮 | ✅ TextMate（扩展自带） | ✅ TextMate（插件自带） |
| 注释 / 括号匹配 | ✅ 语言配置 | ✅ `Commenter` / `BraceMatcher` |
| 诊断 / 补全 / 悬停 / 跳转 / 大纲 / 格式化 | ✅ 扩展内置 LSP 客户端 | ✅ 经 LSP4IJ（或 IDE 内置 LSP 客户端） |
| 服务器查找 | 设置 → 工作区 `target/{release,debug}/zl` → `PATH` | 设置页里填命令（建议绝对路径） |

## 构建

```console
# VSCode
$ cd editors/vscode && bun install && bun run build && bun run package   # → *.vsix

# JetBrains（需要 JDK 17+ 与 Gradle 8.5+）
$ cd editors/jetbrains && gradle wrapper && ./gradlew buildPlugin        # → build/distributions/*.zip
```

## 一致性门禁

```console
$ python3 tools/sync-editor-grammars.py --check    # 三处语法副本与单一来源一致
$ python3 tools/check-editor-plugins.py            # 两个插件的内部交叉引用一致
```

第二条会检查：`package.json` 里声明的语法/配置/图标文件是否真的存在、
声明的命令是否在 `extension.ts` 里注册、`plugin.xml` 引用的实现类是否真的在 Kotlin 源码里、
Gradle 版本字段是否一致、README 是否写清了必要步骤。它做过**反向验证**
（故意改坏引用会立刻失败），不是"永远通过"的摆设。
