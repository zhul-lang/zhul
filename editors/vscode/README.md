# zhul Zhul —— VSCode 扩展

给 `.zl` 文件提供：语法高亮、诊断、补全、悬停、跳转、大纲与格式化。
语言能力全部来自 `zl lsp`（zhul自带的 LSP 服务器），本扩展只是客户端。

## 依赖

需要一个可用的 `zl`（含 `lsp` 子命令，见仓库根 README）：

```console
$ cargo build --release -p zl      # 产出 target/release/zl
$ ./target/release/zl lsp          # 手动验证：应进入 stdio 等待 LSP 报文
```

扩展按以下顺序找服务器，找不到再退回 `PATH` 里的 `zl`：

1. 设置 `zl.serverPath`
2. `<工作区>/target/release/zl`
3. `<工作区>/target/debug/zl`

## 开发与构建

```console
$ bun install
$ bun run typecheck     # 类型检查
$ bun run build         # 产出 dist/extension.js
$ bun run package       # 打出 .vsix（需要 @vscode/vsce，会联网下载依赖）
```

本机调试：用 VSCode 打开 `editors/vscode`，按 <kbd>F5</kbd>（Launch Extension）启动扩展宿主，
再打开任意 `.zl` 文件。

## 设置项

| 设置 | 默认 | 说明 |
| --- | --- | --- |
| `zl.serverPath` | `""` | `zl` 可执行文件路径；留空则按上面的顺序自动查找 |
| `zl.serverArgs` | `["lsp"]` | 传给 `zl` 的参数 |
| `zl.trace.server` | `off` | LSP 报文跟踪级别 |
| `zl.formatOnSave` | `false` | 保存时格式化（走语言服务器的格式化能力） |

## 命令

| 命令 | 说明 |
| --- | --- |
| `zhul：重启语言服务器` | 改完配置或重编译 `zl` 后重启 |
| `zhul：显示语言服务器日志` | 看启动命令、失败原因与报文 |

## 语法高亮从哪来

`syntaxes/zl.tmLanguage.json` 与 `language-configuration.json` 是**同步副本**，
唯一手写文件在仓库的 `editors/syntaxes/`：

```console
$ python3 ../../tools/sync-editor-grammars.py          # 同步
$ python3 ../../tools/sync-editor-grammars.py --check  # 校验（CI）
```
