# zhul 官方文档手册（Astro Starlight）

这是 **zhul** 面向开发者与 AI 的官方文档站点，基于 **Astro Starlight** + **bun** 构建，内置 Expressive Code（含 `zl` / `ebnf` 自定义语法高亮）与 Pagefind 本地全文搜索。

## 本地预览与构建

```console
$ cd docs-site
$ bun install          # 安装依赖（bun 1.4+）
$ bun run dev          # 本地热更新预览：http://localhost:4321
$ ASTRO_BASE=/zhul/ bun run build   # 构建 GitHub Pages 静态产物到 dist/
$ bun run preview      # 预览构建产物
```

## 目录结构

```text
docs-site/
├── astro.config.mjs            # Astro Starlight 配置、侧边栏、Shiki 语法与 base 链接处理
├── public/logo.svg             # 浏览器 Favicon
└── src/
    ├── assets/logo.svg         # 站点与首页 Hero Logo
    ├── grammars/               # zl 与 ebnf 的 TextMate 语法高亮定义
    ├── styles/custom.css       # 电光紫 × 琥珀金品牌主题与首页样式
    └── content/docs/
        ├── index.mdx           # 首页（Splash 布局 + 性能条 + 交互代码标签页）
        ├── guide/              # 指南：简介、快速上手、项目结构、构建烧录、示例导览
        ├── language/           # 语言参考与速查表
        ├── stdlib/             # 标准库：内建函数与外设 API
        ├── packages/           # 包与硬件生态：芯片包、板级包、SVD 生成
        ├── toolchain/          # 工具链：总览、编译性能、双后端对比、CLI、LSP
        └── reference/          # 参考：指令集与能力矩阵、错误码速查
```
