# zhul 官方文档手册（VitePress）

这是 **zhul** 面向开发者与 AI 的官方文档站点，使用 **VitePress** + **bun** 构建，所有章节均为手工编写和维护，可直接编辑 Markdown 并实时预览。

## 本地预览与构建

```console
$ cd docs-site
$ bun install          # 安装依赖（bun 1.4+）
$ bun run dev          # 本地热更新预览：http://localhost:5173
$ bun run build        # 构建静态站点到 .vitepress/dist
$ bun run preview      # 预览构建产物
```

## 目录结构

```text
docs-site/
├── .vitepress/
│   ├── config.mts          # 导航、侧边栏、本地搜索、Favicon 与主题配置
│   ├── grammars/           # zl 与 ebnf 语法高亮定义
│   └── theme/              # 主题配色与样式定制
├── public/logo.svg         # 站点 Logo 与 Favicon
├── index.md                # 首页
├── guide/                  # 指南：简介、快速上手、项目结构、构建烧录、示例导览
├── language/               # 语言参考：语法、类型、表达式、状态机、外设、并发、速查
├── stdlib/                 # 标准库：内建函数、外设类型与方法
├── packages/               # 包与构建：包管理、芯片包、板级包、SVD 生成
├── toolchain/              # 工具链：总览、CLI 手册、双后端对比、编译性能、LSP
└── reference/              # 参考：架构与能力矩阵、错误码手册
```
