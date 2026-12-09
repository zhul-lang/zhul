# zhul官方文档站（VitePress）

这是zhul（Zhulong）的官方技术文档站，用 **VitePress** + **bun** 构建。

## 快速开始

```console
$ cd docs-site
$ bun install          # 安装依赖（bun 1.4+）
$ bun run dev          # 本地预览：默认 http://localhost:5173
$ bun run build        # 构建静态站点到 .vitepress/dist
$ bun run preview      # 预览构建产物
```

::: tip 沙箱/CI 里安装失败的两种情况
- 如果 bun 报 `unable to write files to tempdir`，把临时目录与缓存指到可写位置：
  `TMPDIR=$PWD/.tmp BUN_INSTALL_CACHE_DIR=$PWD/.bun-cache bun install`
- Algolia 相关子依赖（我们用**本地搜索**，用不到它）在解析时会挑版本，
  `package.json` 里的 `overrides` 已把两个包钉到可用版本。
:::

## 内容从哪来

站点内容分两类，页面顶部会标注：

| 类别 | 来源 | 谁维护 |
| --- | --- | --- |
| **手写章节**（指南、语言参考、包与工具链、内部实现） | `docs-site/**/*.md` | 手写 |
| **生成页**（关键字 / 运算符 / 文法 / 标准库 / 错误码 / CLI / 示例 / 自研后端示例） | `spec/*.json`、`spec/grammar.ebnf`、源码 | `tools/gen-docs-site.py` |
| **设计文档与规范原文** | 仓库 `docs/`、`spec/` | 改原文件 |

生成与同步：

```console
$ bun run sync          # 重新生成（写了哪些文件会打印出来）
$ bun run sync:check    # 只校验是否与源一致（CI 用）
```

`sync:check` 还会校验：

- **侧边栏里每个链接都有对应页面**（防止"目录里有、页面上没有"）；
- **front-matter 没有 YAML 陷阱**（值里有冒号必须加引号，否则 VitePress 构建会失败）；
- 关键字表与 `crates/zl-syntax/src/kinds.rs` **逐项对应**。

## 文档里的代码会被真的编译

```console
$ bun run snippets:check     # 等价于 python3 ../tools/check-doc-snippets.py
```

它把站点里所有 ` ```zl ` 代码块抽出来，放进一个临时工程（依赖指向仓库里真实的板级包与芯片包），
用 `zl check` 逐个跑。约定：

- 首行含 `✗` 的块视为"故意写错的示例"，跳过；
- 多文件插图（引用 `./xxx.zl`）跳过，由仓库里对应的完整示例工程保证；
- 其余块**必须编译通过**。

这条门禁已经抓出过若干"文档写了语言里没有的语法"的问题（例如 `return` 语句、
`state.on` 用了保留字当字段名、`write_line("字符串")` 传错类型），
所以改文档时请务必跑一遍。

## 目录结构

```
docs-site/
├── .vitepress/
│   ├── config.mts              # 导航、侧边栏、本地搜索、主题
│   ├── grammars/               # zl 与 ebnf 的 TextMate 语法（代码高亮）
│   └── theme/                  # 主题定制（配色、代码块、表格）
├── public/logo.svg
├── index.md                    # 首页
├── guide/                      # 指南：安装、项目结构、构建烧写、示例导览[生成]
├── language/                   # 语言参考 + 速查[生成]
├── stdlib/                     # 标准库[生成]
├── packages/                   # 包与构建、芯片包、板级包、SVD
├── toolchain/                  # CLI[生成]、后端、编辑器
├── internals/                  # 架构、流水线、ABI[复制]
├── reference/                  # 规范原文[复制]、错误码全表[生成]
├── design/                     # 设计文档[复制]
└── examples/                   # 自研后端示例[生成]
```

## 相关脚本

| 脚本 | 作用 |
| --- | --- |
| `../tools/gen-docs-site.py` | 生成参考页 + 同步复制设计文档与规范（`--check` 校验） |
| `../tools/check-doc-snippets.py` | 文档代码块编译校验 |
| `../tools/check-docs.py` | 仓库设计文档的一致性检查（错误码表、关键字等） |
