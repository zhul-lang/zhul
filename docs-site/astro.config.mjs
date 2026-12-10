import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const rawBase = process.env.ASTRO_BASE || '/';
const base = rawBase.endsWith('/') ? rawBase : `${rawBase}/`;

const zlGrammar = JSON.parse(
  readFileSync(fileURLToPath(new URL('./src/grammars/zl.tmLanguage.json', import.meta.url)), 'utf8'),
);
const ebnfGrammar = JSON.parse(
  readFileSync(fileURLToPath(new URL('./src/grammars/ebnf.tmLanguage.json', import.meta.url)), 'utf8'),
);

/**
 * 自动为 Markdown 中的站内根相对链接（如 `/guide/getting-started`）加上 Astro `base` 前缀，
 * 确保本地预览（`/`）与 GitHub Pages（`/zhul/`）都能零死链跳转。
 */
function remarkPrefixBase() {
  return (tree) => {
    if (base === '/') return;
    const prefix = base.replace(/\/$/, '');
    const visit = (node) => {
      if (node && typeof node === 'object') {
        if (node.type === 'link' && typeof node.url === 'string') {
          if (node.url.startsWith('/') && !node.url.startsWith('//') && !node.url.startsWith(base)) {
            node.url = `${prefix}${node.url}`;
          }
        }
        if (Array.isArray(node.children)) {
          for (const child of node.children) visit(child);
        }
      }
    };
    visit(tree);
  };
}

export default defineConfig({
  site: 'https://zhul-lang.github.io',
  base,
  markdown: {
    remarkPlugins: [remarkPrefixBase],
  },
  integrations: [
    starlight({
      title: 'zhul',
      description: '面向裸机 MCU 的现代嵌入式语言与高速原生 Rust 工具链',
      defaultLocale: 'root',
      locales: {
        root: {
          label: '简体中文',
          lang: 'zh-CN',
        },
      },
      logo: {
        src: './src/assets/logo.svg',
        replacesTitle: false,
      },
      favicon: '/logo.svg',
      social: {
        github: 'https://github.com/zhul-lang/zhul',
      },
      customCss: ['./src/styles/custom.css'],
      expressiveCode: {
        themes: ['github-dark', 'github-light'],
        shiki: {
          langs: [zlGrammar, ebnfGrammar],
        },
        styleOverrides: {
          borderRadius: '0.65rem',
        },
      },
      editLink: {
        baseUrl: 'https://github.com/zhul-lang/zhul/edit/main/docs-site/',
      },
      sidebar: [
        {
          label: '指南',
          items: [
            { label: '简介', slug: 'guide' },
            { label: '安装与快速上手', slug: 'guide/getting-started' },
            { label: '项目结构与 zl.toml', slug: 'guide/project' },
            { label: '构建、烧写与调试', slug: 'guide/build-and-flash' },
            { label: '示例导览', slug: 'guide/examples' },
          ],
        },
        {
          label: '语言参考',
          items: [
            { label: '语言总览', slug: 'language' },
            { label: '词法与关键字', slug: 'language/lexical' },
            { label: '类型系统', slug: 'language/types' },
            { label: '表达式与运算符', slug: 'language/expressions' },
            { label: '语句与控制流', slug: 'language/statements' },
            { label: '函数与模块', slug: 'language/functions-modules' },
            { label: '状态与状态机', slug: 'language/state' },
            { label: '外设与引脚绑定', slug: 'language/peripherals' },
            { label: '中断、周期任务与并发', slug: 'language/concurrency' },
            { label: '关键字速查', slug: 'language/keywords' },
            { label: '运算符速查', slug: 'language/operators' },
            { label: '文法（EBNF）', slug: 'language/grammar' },
          ],
        },
        {
          label: '标准库',
          items: [
            { label: '内建函数', slug: 'stdlib' },
            { label: '外设类型与方法', slug: 'stdlib/peripherals' },
          ],
        },
        {
          label: '包与硬件生态',
          items: [
            { label: '包、依赖与构建', slug: 'packages' },
            { label: '芯片包与社区适配', slug: 'packages/chip' },
            { label: '板级包', slug: 'packages/board' },
            { label: '由 SVD 生成芯片包', slug: 'packages/svd' },
          ],
        },
        {
          label: '工具链与性能',
          items: [
            { label: '工具链总览', slug: 'toolchain' },
            { label: '编译性能与底层架构', slug: 'toolchain/performance', badge: { text: '3.5×', variant: 'tip' } },
            { label: '自研后端 vs clang', slug: 'toolchain/backends' },
            { label: '命令行参考', slug: 'toolchain/cli' },
            { label: '编辑器与 LSP', slug: 'toolchain/editor' },
          ],
        },
        {
          label: '参考',
          items: [
            { label: '参考总览', slug: 'reference' },
            { label: '指令集与能力矩阵', slug: 'reference/capabilities' },
            { label: '错误码速查', slug: 'reference/diagnostics' },
          ],
        },
      ],
    }),
  ],
});
