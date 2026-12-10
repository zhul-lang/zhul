// zhul官方文档站配置。
//
// 说明：侧边栏里凡标 `[...]` 的条目由 `tools/gen-docs-site.py` 生成
// （内容来自 spec/diagnostics.json、spec/stdlib.json、spec/grammar.ebnf 与源码里的关键字表），
// 生成脚本 `--check` 会校验本文件列出的页面都存在，避免"文档站与实现脱节"。
import { defineConfig } from 'vitepress'
import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

// 自定义 zl 语法（Shiki 用 TextMate 语法）。
// 不注册的话代码块会退化成纯文本，语法高亮就没了。
const zlGrammar = JSON.parse(
  readFileSync(fileURLToPath(new URL('./grammars/zl.tmLanguage.json', import.meta.url)), 'utf8'),
)
const ebnfGrammar = JSON.parse(
  readFileSync(fileURLToPath(new URL('./grammars/ebnf.tmLanguage.json', import.meta.url)), 'utf8'),
)

const base = process.env.VITEPRESS_BASE || '/'

export default defineConfig({
  base,
  lang: 'zh-CN',
  title: 'zhul',
  description:
    'zhul（Zhul）：面向 MCU 裸机与轻量固件的静态编译嵌入式语言与高速原生 Rust 工具链',
  cleanUrls: true,
  lastUpdated: true,
  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: `${base}logo.svg` }],
    ['meta', { name: 'theme-color', content: '#7c3aed' }],
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:title', content: 'zhul 官方文档' }],
  ],

  markdown: {
    theme: { light: 'github-light', dark: 'github-dark' },
    lineNumbers: true,
    // 让 Shiki 认识 zl；C / toml / console 由内置语法处理
    languages: [zlGrammar as never, ebnfGrammar as never],
  },

  themeConfig: {
    logo: '/logo.svg',
    siteTitle: 'zhul',

    nav: [
      { text: '指南', link: '/guide/', activeMatch: '^/guide/' },
      { text: '语言参考', link: '/language/', activeMatch: '^/language/' },
      { text: '标准库', link: '/stdlib/', activeMatch: '^/stdlib/' },
      { text: '包与构建', link: '/packages/', activeMatch: '^/packages/' },
      { text: '工具链', link: '/toolchain/', activeMatch: '^/toolchain/' },
      { text: '参考', link: '/reference/', activeMatch: '^/reference/' },
    ],

    sidebar: {
      '/guide/': [
        {
          text: '开始使用',
          items: [
            { text: '文档总览', link: '/guide/' },
            { text: '安装与快速上手', link: '/guide/getting-started' },
            { text: '项目结构与 zl.toml', link: '/guide/project' },
            { text: '构建、烧写与调试', link: '/guide/build-and-flash' },
            { text: '示例导览', link: '/guide/examples' },
          ],
        },
      ],

      '/language/': [
        {
          text: '语言总览',
          items: [
            { text: '语言是什么样子的', link: '/language/' },
            { text: '词法与关键字', link: '/language/lexical' },
            { text: '类型系统', link: '/language/types' },
          ],
        },
        {
          text: '表达式与语句',
          items: [
            { text: '表达式与运算符', link: '/language/expressions' },
            { text: '语句与控制流', link: '/language/statements' },
            { text: '函数与模块', link: '/language/functions-modules' },
          ],
        },
        {
          text: '嵌入式核心概念',
          items: [
            { text: '状态与状态机', link: '/language/state' },
            { text: '外设与引脚绑定', link: '/language/peripherals' },
            { text: '中断、周期任务与并发', link: '/language/concurrency' },
          ],
        },
        {
          text: '速查表',
          items: [
            { text: '关键字速查', link: '/language/keywords' },
            { text: '运算符速查', link: '/language/operators' },
            { text: '文法（EBNF）', link: '/language/grammar' },
          ],
        },
      ],

      '/stdlib/': [
        {
          text: '内置库',
          items: [
            { text: '内建函数', link: '/stdlib/' },
            { text: '外设类型与方法', link: '/stdlib/peripherals' },
            { text: '配置参数全集', link: '/stdlib/peripherals#配置参数' },
          ],
        },
      ],

      '/packages/': [
        {
          text: '包与构建',
          items: [
            { text: '包、依赖与构建', link: '/packages/' },
            { text: '芯片包', link: '/packages/chip' },
            { text: '板级包', link: '/packages/board' },
            { text: '由 SVD 生成芯片包', link: '/packages/svd' },
          ],
        },
      ],

      '/toolchain/': [
        {
          text: '工具链',
          items: [
            { text: '工具链总览', link: '/toolchain/' },
            { text: '命令行参考', link: '/toolchain/cli' },
            { text: '自研后端 vs clang', link: '/toolchain/backends' },
            { text: '性能与速度对比', link: '/toolchain/performance' },
            { text: '编辑器与 LSP', link: '/toolchain/editor' },
          ],
        },
      ],

      '/reference/': [
        {
          text: '参考',
          items: [
            { text: '参考总览', link: '/reference/' },
            { text: '能力矩阵', link: '/reference/capabilities' },
            { text: '错误码速查', link: '/reference/diagnostics' },
          ],
        },
      ],
    },

    outline: { level: [2, 3], label: '本页目录' },
    docFooter: { prev: '上一篇', next: '下一篇' },
    lastUpdated: { text: '最后更新' },
    returnToTopLabel: '回到顶部',
    darkModeSwitchLabel: '主题',
    sidebarMenuLabel: '目录',
    notFound: {
      title: '页面不存在',
      quote: '这里没有你要找的文档，试试左侧目录或站内搜索。',
      linkText: '回到首页',
    },

    search: {
      provider: 'local',
      options: {
        translations: {
          button: { buttonText: '搜索文档', buttonAriaLabel: '搜索文档' },
          modal: {
            noResultsText: '没有找到相关结果',
            resetButtonTitle: '清除条件',
            footer: { selectText: '选择', navigateText: '切换', closeText: '关闭' },
          },
        },
      },
    },

    socialLinks: [{ icon: 'github', link: 'https://github.com/zhul-lang/zhul' }],

    footer: {
      message: 'zhul — 面向裸机目标的嵌入式语言与 Rust 单栈工具链',
      copyright: 'MIT OR Apache-2.0 · zhul-lang',
    },
  },
})
