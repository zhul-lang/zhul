---
title: 发布检查清单
description: 发版前必须逐项通过的可执行检查，以及各自在防什么
---

# 发布检查清单

发版不是"感觉差不多了"，而是**逐项跑一遍**。zhul把这份清单做成了一个脚本：

```console
$ python3 tools/release-check.py                     # 全部（含构建，较慢）
$ python3 tools/release-check.py --fast              # 跳过构建类（CI 分阶段用）
$ python3 tools/release-check.py --timing            # 逐项打印耗时（开发体验数字，见性能页）
$ python3 tools/release-check.py --save-timing tools/gate-timing.json   # 存耗时基线
$ python3 tools/release-check.py --timing-compare tools/gate-timing.json # 宽松比对（超基线 2 倍且多 5 s 才报警）
```

它会打印一张表，任何一项失败就以非零码退出。

## 检查项与"在防什么"

| 检查 | 防的是什么 |
| --- | --- |
| 版本号合法（Cargo / VSCode / JetBrains） | 发版时三处版本号写乱；工具链与插件是**独立交付物**，版本不必相同，但必须都是合法语义化版本，脚本会把三者列出来 |
| 许可证（文件 + Cargo 声明） | 忘了放 `LICENSE` / `Cargo.toml` 没声明 `license`，导致下游不敢用 |
| 变更记录存在 | 发版却没有可追溯的变更记录 |
| `cargo fmt --check` | 格式不一致造成的无意义 diff |
| `cargo clippy -D warnings` | 潜在 bug 与坏味道（把警告当错误） |
| `cargo test --workspace` | 行为回归（含真机档构建、LSP 协议、示例语义） |
| 文档一致性 `check-docs.py` | 设计文档与码表/关键字/链接脱节 |
| 诊断码表 / 标准库表已生成 | `spec/*.json` 改了但生成的 Rust 表没跟上 |
| 语法副本单一来源 | VSCode / JetBrains / 文档站三处语法文件漂移 |
| 编辑器插件交叉引用 | `package.json`/`plugin.xml` 引用的文件、命令、实现类不存在（IDE 里表现为静默不高亮） |
| **能力矩阵执行断言** | 文档说"支持/不支持"而实现不是——每条断言都会真的编译或运行 |
| 文档片段可编译 | 文档里写了解析器不接受的语法 |
| 标准库参考穷尽校验 | `spec/stdlib.json` 的方法在参考页里漏写或写错 |
| 构建 zl（供后续冒烟/构建使用） | 后续检查用到的 `zl` 二进制本身编不出来 |
| 真进程 LSP 冒烟 | LSP 只在单元测试里"看起来对"，真起进程收不到响应（编辑器里表现为没有补全/诊断） |
| 社区包门禁（结构 + 能编译） | 社区包标准被绕过：结构不合规、或包本身编不过 |
| 文档状态标记（不许手写能力状态） | 能力状态被手写进文档，与矩阵/实现脱节（文档写着支持、实现其实没做） |
| 性能回归（体积/步数） | 悄悄变胖或变慢：Flash 体积与解释器步数相对基线退化 |
| 后端对比数据（支持度一致） | clang 与自研后端对同一份源码给出不同结论（一方说支持、一方报错） |
| 芯片包与 SVD 一致 | 有人手改了 `registers.h` / `interrupts.h` / `chip.toml` 生成物 |
| Arm 真机档（Cortex-M0 / M0+）产出 ELF/BIN/HEX/SYM/MAP | 没有硬件除法的 Arm 核（M0/M0+）整条路断了：真机档 `-nostdlib` 不带 libgcc，而运行时的 C 自己也有一处除法（节拍重装值）⇒ 以前只会得到链接期 `undefined symbol: __aeabi_uidiv`。断言不止「文件在」：五种产物 + `e_machine = ARM(40)` + **未定义符号 0 个**（软除法符号是 weak，有些链接器对 weak 未定义不报错，所以必须看符号表） |
| 真机档示例产出 ELF+BIN | 真机档链路（startup / 向量表 / 链接脚本 / 资源报告）断了 |
| 文档站构建 / VSCode 扩展构建 | 交付物本身编不出来 |
| VSCode 安装包（`.vsix`） | 打不出可安装的包 |

## 一次典型的输出

```console
$ python3 tools/release-check.py

zhul发布检查
=================================================================================================
 ✓ 版本号合法（Cargo / VSCode / JetBrains）             Cargo=0.3.0 ｜ VSCode=0.1.0 ｜ JetBrains=0.1.0
 ✓ 许可证（文件 + Cargo 声明）                          MIT OR Apache-2.0；LICENSE, LICENSE-MIT, LICENSE-APACHE
 ✓ 变更记录存在                                         docs/规划-文档完善路线.md
 ✓ cargo fmt --check
 ✓ cargo clippy -D warnings
 ✓ cargo test --workspace                               425 个测试通过
 ✓ 文档一致性 check-docs.py
 ✓ 诊断码表已生成
 ✓ 标准库表已生成
 ✓ 语法副本单一来源
 ✓ 编辑器插件交叉引用
 ✓ 能力矩阵执行断言
 ✓ 标准库参考穷尽校验
 ✓ 断言强度审计
 ✓ 共享事实校验
 ✓ 诊断参数名校验
 ✓ 文档片段可编译
 ✓ 构建 zl（供后续冒烟/构建使用）
 ✓ 真进程 LSP 冒烟
 ✓ 社区包门禁（结构 + 能编译）
 ✓ 文档状态标记（不许手写能力状态）
 ✓ 性能回归（体积/步数）
 ✓ 后端对比数据（支持度一致）
 ✓ 芯片包与 SVD 一致（st/stm32f103c8t6）
 ✓ 芯片包与 SVD 一致（wch/ch32v003）
 ✓ 芯片包与 SVD 一致（espressif/esp32c3）
 ✓ 发布打包与解包验证
 ✓ 文档站构建
 ✓ VSCode 扩展构建
 ✓ 真机档示例产出 ELF/BIN/HEX/SYM                       blink: 4820 B
 ✓ Arm 真机档（cortex-m0）产出 ELF/BIN/HEX/SYM/MAP      blink（zhul/cortex-m0）: 3144 B；5 种产物齐 ｜ e_machine = ARM(40) ｜ 未定义符号 0 个
 ✓ Arm 真机档（cortex-m0plus）产出 ELF/BIN/HEX/SYM/MAP  blink（zhul/cortex-m0plus）: 3144 B；5 种产物齐 ｜ e_machine = ARM(40) ｜ 未定义符号 0 个
 ✓ VSCode 安装包（.vsix）                               zhul-zl-0.1.0.vsix（92978 字节）
 ✓ RISC-V 真机档产出 ELF/BIN/HEX/SYM/MAP                blink-c3（clang = /opt/homebrew/opt/llvm/bin/clang，e_machine = 243）: 1380 B；5 种产物齐（含 .map）
=================================================================================================
全部通过（34 项检查）
```

（上面是本机实测的一次输出；逐项耗时用 `--timing` 才会打印。耗时是开发体验数字，
不适合卡死，见[性能页](/toolchain/performance)。）

## 还需要**人工**确认的（脚本替代不了）

| 项 | 为什么脚本不行 |
| --- | --- |
| JetBrains 插件在真实 IDE 里的加载与高亮 | 需要 JDK + 一个 IDE 实例；本仓库的构建环境没有 JDK，因此只做了离线交叉引用校验 |
| `zl lsp` 在真实编辑器里的交互 | 协议层有端到端测试，但"打开 `.zl` 就出红线"要靠人眼确认一次 |
| 真机行为（时序、电气特性、GPIO 波形） | 需要硬件与逻辑分析仪；宿主档只能验证逻辑与时序关系 |
| 官方 SVD 接入 | 本仓库用的是**最小手写 SVD 夹具**；换成 ST 官方文件后需要人工核对 `git diff` 里的基址与中断号 |
| 文档可读性与分组是否合理 | 需要人来读 |

## 发版流程（建议）

```console
# 1) 全绿
$ python3 tools/release-check.py

# 2) 打两个安装包
$ (cd editors/vscode && bun run package)          # → *.vsix
$ (cd editors/jetbrains && ./gradlew buildPlugin) # → build/distributions/*.zip

# 3) 手工冒烟（各一次）
$ ./target/release/zl build --run examples/blink/main.zl
$ ./target/release/zl build --target thumbv7m-none-eabi examples/blink/main.zl
$ ./target/release/zl lsp        # 编辑器里打开 .zl，确认诊断/补全

# 4) 更新变更记录与版本号（三处），回到第 1 步
```

## 相关

- [能力矩阵](/reference/capabilities)（每行都有编译断言）
- [错误码全表](/reference/diagnostics)
- [测试与质量（设计）](/design/09-测试与质量)
