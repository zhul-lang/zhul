<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 命令行参考

`zl` 是zhul的唯一入口：解析、检查、构建、从 SVD 生成芯片包、解释诊断码。


## 用法总览

```console
const USAGE: &str = "\
zl —— zhul平台命令行（嵌入式 ZL 语言的编译、校验与测试）

用法：
zl check [--json] <文件.zl>...   解析并输出诊断（默认文本，--json 为机器可读）
zl parse [--dump] <文件.zl>      输出 CST 概览（--dump 打印整棵树）
zl build [选项] <文件.zl>       编译到目标（默认 host 档，可直接运行）
zl test [<文件>]                   运行文件里的 test 块（宿主档真跑）
--target <host|thumbv7m-none-eabi>  --ticks N   --emit-c <路径>  --release
--rebuild（忽略构建缓存，强制重新编译链接）  --stats（打印性能统计）
--irq <中断名>@<周期，如 EXTI0@250ms>（可重复；宿主档脚本注入）
--backend <clang|zl>           代码生成后端（默认 clang；可在 zl.toml 的 [build] backend 指定）
-o <可执行>   --cc <C 编译器>   --run
--sign <密钥文件>（R11：给产物旁写 <产物>.manifest.json + <产物>.sig，见 spec/probes.md §6.7）
--version <N>（清单版本号；不写就是上一次清单 +1，**不许回退**）
--boot-chain（ESP32-C3：多产**能启动的**合并镜像 flash.espimage.bin = 二级引导 + 分区表 + 应用，
见 spec/packages.md §4.5.1；拿不到引导就点名 E8004）
--bootloader <路径>（二级引导产物：IDF 打的 .bin 或 esp32-arduino-libs 的 .elf）
--partitions <file.csv>（自定义分区表：ESP-IDF gen_esp32part.py 的 CSV 格式；
S3 直接产出 partitions.bin，C3 需配合 --boot-chain；装不进 app 分区报 E8004）
zl probe list|info [选项]        列出探针与能力矩阵 / 看一个探针的详情（agent 先查这个）
zl probe <能力> [参数] [选项]     探针动作：reset / halt / run / step / regs / read / write /
verify / erase / bp add|del|list / debug（规范见 spec/probes.md）
zl flash [<产物>] [选项]          把真机档产物写进芯片（探针来自包，见 spec/packages.md §4.1）
--probe <包名或含 probe.toml 的目录>   --chip <型号名>   --port <取值>
--baud <整数>（串口引导的波特率，默认 115200，范围 1200..115200；其它后端忽略）
--family <十六进制>（UF2 的家族号，如 0xE48BFF56；与 --chip 二选一或同给，见 spec/probes.md §6.5）
--gdb <命令>（debug 的 GDB 客户端，缺省 arm-none-eabi-gdb；见 spec/probes.md §6.6）
--gdb-port <整数>（debug 的 GDB server 监听端口；缺省按工具名取：st-util 4242 / JLinkGDBServer 2331 / pyocd 3333）
--serial <序列号>   --core <核号>   --addr <十六进制，默认取芯片包 flash_origin>
--verify-sig（R11：动手前验清单 + 签名块 + 镜像摘要 + 版本防回退，见 spec/probes.md §6.7）
--sig-key <密钥文件>（验签密钥；也可用环境变量 ZL_SIGN_KEY）
--min-version <整数>（设备/记录里已有的版本；清单比它旧 ⇒ 点名 E9334 拒绝）
--readback <文件>（「烧完读回」的字节从哪来；不给就如实写 readbackChecked=false）
--partition-table <bin|auto>（ESP ROM 引导：**连分区表一起烧**（写在应用之前、各自读回对账）；
auto = 按芯片包 [boot.idf.partition.*] 现场打包；见 spec/probes.md §6.8）
--partitions <file.csv>（配合 `--partition-table auto`：用自定义表代替芯片包默认表；
app 偏移仍必须等于芯片包 app_offset，只换数据分区布局）
--format <json|text>（默认 text；JSON 为权威，text 与 JSON 同源）
--dry-run（只打印计划，不执行；原生后端连设备都不打开）
例：zl probe list --format json ｜ zl probe read 0xE000E010 8 --format json
例（debug 的 GDB 联动）：zl probe debug app.elf --probe zhul/stlink（起 st-util，再由 gdb 连上去读符号）
例（串口引导，AN3155）：zl flash app.bin --probe zhul/stm32-an3155 --port /dev/cu.usbserial-XXXX
例（UF2 拖盘，RP2040）：zl flash app.bin --probe zhul/uf2 --chip rp2040（产出同目录 app.uf2）
zl svd <文件.svd> --name <包名> -o <目录> [--target <三元组>] [--check] [--license <许可证>]
由 SVD 生成芯片包（registers.h / chip.toml / SOURCE）
zl pkg check [<目录>] [--json]  按社区包标准校验包（spec/packages.md）
zl new <目录> [--name <命名空间/名字>]
新建应用（zl.toml + src/main.zl + README，默认包名 demo/<目录名>）
zl pkg init <命名空间/名字> --kind <种类>
生成合规骨架（chip/board/platform/driver/lib/sim/probe/app）
zl lsp                          以 LSP 服务器方式运行（stdio；供编辑器插件调用）
zl fmt [--check|--stdout] <文件.zl>...
格式化源码（默认原地写回；--check 仅检查差异；--stdout 输出到标准输出）
zl hw check [--json] <文件或工程>
构建确定性网表并运行电气规则检查（ERC）
zl hw export <文件或工程> --out <目录>
导出硬件一期交接物（netlist.json / 接线表 / 引脚图 / BOM 草稿 / ERC 报告）
zl sim run <文件.zl> [--stats] [--ms <N>] [--max-steps <N>]
在 MIR 确定性解释器中运行程序（虚拟时间推进，--stats 打印步数/栈深/虚拟时间）
zl explain <错误码>             解释一个错误码（如 E3007）
zl explain --all [--json]       列出全部错误码
zl --version                    打印版本（`zl <版本>`，供脚本与插件解析）\n  zl --help                       显示本帮助

退出码：0 成功 ｜ 1 编译错误/操作失败 ｜ 2 用法错误 ｜ 3 工具链或硬件不可用 ｜ 4 资源超限 ｜ 5 能力不支持
```


## 退出码

| 码 | 含义 | CI 里怎么处理 |
| --- | --- | --- |
| `0` | 成功 | 继续 |
| `1` | 编译错误（词法/语法/语义/资源） | 把 `zl check --json` 的输出喂给代码评审工具 |
| `2` | 用法错误 | 修 CI 脚本 |
| `3` | 工具链问题（找不到 C 编译器、写文件失败） | 检查环境 |
| `4` | 资源超限（Flash/RAM 装不下） | 看资源报告，砍功能或换芯片 |


## 常用配方

```console

# 只检查，不产出

$ zl check src/main.zl


# 生成 C 但不编译（用于人工审阅后端产物）

$ zl build --emit-c build/main.c src/main.zl


# 真机档：产出 ELF + BIN，并打印资源报告与向量表

$ zl build --target thumbv7m-none-eabi src/main.zl


# 用自研后端（不经 C 编译器）

$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl


# 宿主档：直接跑，观察状态与 GPIO 轨迹

$ zl build --run src/main.zl


# 宿主档注入中断（测试 ISR 逻辑）

$ zl build --run --irq EXTI0@250ms src/main.zl


# 由 SVD 生成芯片包，并做一致性回归

$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip

$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check

```


## 相关

- [代码生成后端](/toolchain/backends)
- [构建、烧写与调试](/guide/build-and-flash)
- [错误码全表](/reference/diagnostics)
