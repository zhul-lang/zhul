# zhul Zhul —— JetBrains 插件

给 `.zl` 文件提供 **语法高亮、注释与括号匹配**，并通过 LSP 接入 `zl lsp` 获得
**诊断、补全、悬停、跳转、大纲与格式化**。

::: warning 这里只做"编辑器体验"，不重复实现语言能力
类型检查、诊断、补全全部来自 `zl lsp`（zhul自带的 LSP 服务器）。
插件里不写第二套实现——否则两边迟早给出不一致的答案。
:::

## 前置条件

| 依赖 | 说明 |
| --- | --- |
| JDK 17+ | Gradle 与 Kotlin 编译需要（`java -version` 应能输出版本号） |
| Gradle 8.5+ | 或先用系统 Gradle 生成 wrapper（见下） |
| `zl` 可执行文件 | 语言服务器；`cargo build --release -p zl` 产出 `target/release/zl` |
| 联网（首次构建） | 需要下载 IntelliJ Platform SDK 与 Kotlin 编译器 |

```console
$ java -version        # 需要 17 或更高
$ gradle --version     # 需要 8.5 或更高；没有就先装 Gradle
```

## 构建

```console
$ cd editors/jetbrains

# 首次：生成本仓库的 Gradle wrapper（wrapper jar 是二进制，随用随生成，不入库）
$ gradle wrapper --gradle-version 8.10.2

$ ./gradlew buildPlugin        # 产出 build/distributions/zhul-zl-jetbrains-0.1.0.zip
$ ./gradlew runIde             # 起一个带本插件的沙箱 IDE（手动验证）
$ ./gradlew verifyPlugin       # 插件兼容性校验（需联网，较慢）
```

安装：IDE → Settings → Plugins → ⚙️ → **Install Plugin from Disk…** → 选上面那个 zip。

::: info 构建前的一致性校验
`buildPlugin` 会先跑 `checkGrammarSynced`：如果插件里的 TextMate 语法与
仓库单一来源 `editors/syntaxes/zl.tmLanguage.json` 不一致，**直接失败**并提示运行
`python3 tools/sync-editor-grammars.py`。这样不会出现"插件打包了过期语法"。
:::

## 接入语言服务器

### 方式 A：LSP4IJ（推荐，Community 与 Ultimate 都可用）

1. 安装 **LSP4IJ** 插件（Red Hat，市场里搜 `LSP4IJ`）；
2. Settings → Languages & Frameworks → **Language Servers** → 新增：
   - Name：`Zhul (zl lsp)`
   - Command：`zl lsp`（或写成 `zl` 的绝对路径，例如 `/path/to/zhul/target/release/zl lsp`）
   - File type / 语言：`Zhul`，匹配 `*.zl`
3. 打开任意 `.zl` 文件即可看到诊断与补全。

仓库里备好了可直接照抄的定义片段：`src/main/resources/lsp4ij/zl-server.json`
（字段名与 LSP4IJ 设置页一致；`clientCapabilities` 里声明了 markdown 文档格式与
`publishDiagnostics.relatedInformation`，与 `zl lsp` 的实现对齐）。

### 方式 B：IDE 内置 LSP 客户端（Ultimate 2024.1+）

Ultimate 自带 LSP API，可在 Settings → Languages & Frameworks → Language Servers 里
用同样的命令（`zl lsp`）注册。菜单路径随版本略有差异，以 IDE 内的搜索为准。

### 验证服务器本身

```console
$ echo -n '' | ./target/release/zl lsp     # 应立刻退出（读不到报文）
$ ./target/release/zl --help | grep lsp    # 用法里应有 `zl lsp`
```

更完整的冒烟：用 VSCode 扩展（`editors/vscode`）打开同一份 `.zl`，
若诊断/补全正常，说明 `zl lsp` 本身没问题，JetBrains 侧只是接入配置问题。

## 语法高亮从哪来

`src/main/resources/textmate/zl.tmLanguage.json` 是**同步副本**，
唯一手写文件在 `editors/syntaxes/`：

```console
$ python3 ../../tools/sync-editor-grammars.py          # 同步
$ python3 ../../tools/sync-editor-grammars.py --check  # 校验（CI）
```

JetBrains 平台通过内置的 **TextMate 支持**读取插件资源里的 `textmate/` 目录
（因此 `plugin.xml` 把 `org.jetbrains.plugins.textmate` 声明为**可选依赖**：
没装它插件照样能加载，只是没有高亮）。

## 工程结构

```
editors/jetbrains/
├── build.gradle.kts / settings.gradle.kts / gradle.properties   构建与版本
├── src/main/kotlin/dev/zhul/zl/
│   ├── ZlLanguage.kt       语言实例
│   ├── ZlFileType.kt       .zl 文件类型与图标
│   ├── ZlCommenter.kt      // 与 /* */
│   ├── ZlBraceMatcher.kt   {} [] () 配对
│   └── ZlTokens.kt         括号匹配用的最小 token 集合
└── src/main/resources/
    ├── META-INF/plugin.xml 插件清单（语言、注释、括号匹配）
    ├── META-INF/pluginIcon.svg
    ├── icons/zl.svg        .zl 文件图标
    ├── textmate/           TextMate 语法（同步副本）
    └── lsp4ij/             LSP 服务器定义片段
```

## 已验证 / 未验证

**在仓库 CI 里离线验证**（`python3 tools/check-editor-plugins.py`）：

- `plugin.xml` 是合法 XML，且 `<extensions>` 里 `implementationClass` 指向的 Kotlin
  object/类**确实存在**（拼错会在这里失败）；
- `gradle.properties` 的 `pluginVersion` / `pluginSinceBuild` / `platformVersion` 与
  `build.gradle.kts` 的引用一致；
- 关键资源都在：TextMate 语法、插件图标、文件图标、LSP 定义片段；
- 语法副本与单一来源一致；
- README 里写明了 `gradlew` / `buildPlugin` / `zl lsp` 这些必要步骤。

**本机（写这个插件的环境）未验证**——因为该环境**没有可用的 JDK 与 Gradle**：

- `./gradlew buildPlugin` 是否真的能产出 zip；
- 插件在真实 IDE 里的加载与高亮效果；
- LSP4IJ 的具体设置页字段（`zl-server.json` 的字段名按 LSP4IJ 文档书写，未实机核对）。

请在装有 JDK 17+ 的机器上按上面的步骤跑一次 `./gradlew buildPlugin`；
若失败，把报错贴回来，我按实际 API 修（而不是继续照着文档猜）。
