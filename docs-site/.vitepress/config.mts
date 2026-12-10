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

export default defineConfig({
  base: process.env.VITEPRESS_BASE || '/',
  lang: 'zh-CN',
  title: 'zhul',
  description:
    'zhul（Zhul）：面向 MCU 裸机与轻量固件的静态编译嵌入式语言与 Rust 单栈工具链 —— 语言参考、标准库、包与构建、工具链与设计文档',
  cleanUrls: true,
  lastUpdated: true,
  head: [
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
      {
        text: '更多',
        items: [
          { text: '内部实现', link: '/internals/' },
          { text: '设计文档', link: '/design/' },
          { text: '示例', link: '/examples/' },
          { text: '规范原文', link: '/reference/' },
          { text: '性能基线', link: '/toolchain/performance' },
          { text: '社区包标准', link: '/packages/standard' },
          { text: '探针与烧录规范', link: '/packages/probes' },
          { text: '能力矩阵', link: '/reference/capabilities' },
          { text: '发布检查清单', link: '/reference/release-checklist' },
          { text: '错误码速查', link: '/reference/diagnostics' },
        ],
      },
    ],

    sidebar: {
      '/guide/': [
        {
          text: '开始使用',
          items: [
            { text: '文档总览与阅读路径', link: '/guide/' },
            { text: '安装与第一个程序', link: '/guide/getting-started' },
            { text: '项目结构与 zl.toml', link: '/guide/project' },
            { text: '构建、烧写与调试', link: '/guide/build-and-flash' },
          ],
        },
        {
          text: '芯片与烧写',
          items: [
            { text: '芯片与板子一览（能对哪些芯片做什么）', link: '/design/24-芯片与板子一览' },
            { text: '真板验证手册（接线/预期/判据/回填）', link: '/design/26-真板验证手册' },
            { text: '烧写指南（每种板子怎么烧）', link: '/design/27-烧写指南' },
          ],
        },
        {
          text: '示例导览',
          items: [
            { text: '全部示例（含预期输出）', link: '/guide/examples' },
            { text: '自研后端示例', link: '/examples/native-backend' },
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
          text: '速查表 [生成]',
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
            { text: '命令行参考', link: '/toolchain/cli' },
            { text: '代码生成后端（clang / zl）', link: '/toolchain/backends' },
            { text: '编辑器与 LSP', link: '/toolchain/editor' },
          ],
        },
      ],

      '/internals/': [
        {
          text: '内部实现',
          items: [
            { text: '总体架构与 crate 结构', link: '/internals/' },
            { text: '编译流水线', link: '/internals/pipeline' },
            { text: '目标与 ABI', link: '/internals/abi' },
          ],
        },
      ],

      '/reference/': [
        {
          text: '参考',
          items: [
            { text: '规范原文', link: '/reference/' },
            { text: '能力矩阵 [生成·执行校验]', link: '/reference/capabilities' },
            { text: '发布检查清单', link: '/reference/release-checklist' },
            { text: '错误码全表 [生成]', link: '/reference/diagnostics' },
            { text: '语法规范 [原文]', link: '/reference/syntax' },
            { text: '类型系统规范 [原文]', link: '/reference/type-system' },
            { text: '语义规范 [原文]', link: '/reference/language-semantics' },
            { text: '标准库规范 [原文]', link: '/reference/stdlib-spec' },
          ],
        },
      ],

      '/design/': [
        {
          text: '设计文档',
          items: [
            { text: '索引', link: '/design/' },
            { text: '01 定位与原则', link: '/design/01-定位与原则' },
            { text: '02 总体架构与工程结构', link: '/design/02-总体架构与工程结构' },
            { text: '03 语法与类型系统', link: '/design/03-语法与类型系统' },
            { text: '04 语义规范', link: '/design/04-语义规范' },
            { text: '05 外设与协议', link: '/design/05-外设与协议' },
            { text: '06 编译器后端与运行时', link: '/design/06-编译器后端与运行时' },
            { text: '07 包与构建系统', link: '/design/07-包与构建系统' },
            { text: '08 诊断接口与编辑器', link: '/design/08-诊断接口与编辑器' },
            { text: '09 测试与质量', link: '/design/09-测试与质量' },
            { text: '10 路线图与里程碑', link: '/design/10-路线图与里程碑' },
            { text: '11 风险与待决问题', link: '/design/11-风险与待决问题' },
            { text: '12 仿真与设备模型', link: '/design/12-仿真与设备模型' },
            { text: '13 硬件产出与电气检查', link: '/design/13-硬件产出与电气检查' },
            { text: '附录 术语与参考', link: '/design/附录-术语与参考' },
            { text: '14 缺口与决策', link: '/design/14-gaps-decisions' },
            { text: '15 待办与验收计划', link: '/design/15-待办与验收计划' },
            { text: '16 共享事实与边界', link: '/design/16-共享事实与边界' },
            { text: '17 新增芯片与板子支持', link: '/design/17-新增芯片与板子支持' },
            { text: '18 外部仿真器契约', link: '/design/18-外部仿真器契约（核内外设与观测语义）' },
            { text: '19 真板测试矩阵', link: '/design/19-真板测试矩阵' },
            { text: '20 新后端调研（8051 / AVR）', link: '/design/20-新后端调研-8051与AVR' },
            { text: '21 文档核对报告', link: '/design/21-文档核对报告' },
            { text: '22 未做但预期要做（路线图）', link: '/design/22-未做但预期要做' },
            { text: '实际使用问题记录', link: '/design/实际使用问题记录' },
            { text: '文档完善路线（变更记录）', link: '/design/规划-文档完善路线' },
          ],
        },
      ],

      '/examples/': [
        {
          text: '示例',
          items: [
            { text: '示例索引', link: '/guide/examples' },
            { text: '自研后端（zl-arm）', link: '/examples/native-backend' },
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

    socialLinks: [{ icon: 'github', link: 'https://github.com/' }],

    footer: {
      message: 'zhul（Zhulong）—— 面向裸机目标的嵌入式语言与工具链',
      copyright: '文档中的生成内容（关键字 / 运算符 / 文法 / 标准库 / 错误码 / CLI）均由 `tools/gen-docs-site.py` 从 spec 与源码同步生成',
    },
  },
})
