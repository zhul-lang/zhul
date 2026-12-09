---
title: 探针与烧录规范（原文）
description: 烧录器与调试器的权威契约：能力、命令面、报告与退出码。
---

<!-- 本页由 spec/probes.md 同步复制，请改原文件 -->

本文件是**烧录器与调试器的权威契约**：回答「命令叫什么、输出长什么样、哪一步会报错、退出码是几」。
设计与动机见 `../docs/15-待办与验收计划.md`§6 与
[`packages.md`](/packages/standard)§4.1。实现与规范冲突时，**以本文件为准**（改实现或改本文件，不许两处漂移）。

## 1 三条硬规矩

| 规矩 | 含义 |
| --- | --- |
| **后端无关的命令面** | 用户与 agent 用**同一套命令、同一套输出**操作任何探针。换探针只换包；命令、字段、错误码、退出码一个都不变 |
| **JSON 为权威，text 同源** | `--format json` 是权威形式；`--format text` 由**同一份结构**渲染，不许各写一套。任何出现在 JSON 里的字段，text 里都能按 `key=value` 找到 |
| **不支持必须点名** | 探针没有的能力、后端不做的事情、设备不在 USB 上 —— 一律**点名报错**（`error.code` + `error.detail.kind`），**绝不静默退化**、绝不"试试看" |

## 2 命令面

命令与后端**无关**：`external-tool`（厂商命令行）、`probe-rs`（本机 USB 原生后端）、
`serial-bootloader`、`uf2` 都走这同一张表。每条命令都接受 `--format json|text`（默认 `text`）。

| 命令 | 能力名（`capability`） | 需要产物 | 说明 |
| --- | --- | --- | --- |
| `zl probe list` | `list` | 否 | 列出全部探针包 + 能力矩阵 + `present` |
| `zl probe info <探针>` | `info` | 否 | 一个探针的详情（包目录、后端、能力、设备） |
| `zl flash <产物>` / `zl probe flash <产物>` | `flash` | 是 | 把产物写进芯片；`--dry-run` 只打印不执行（**两种写法等价**：`zl probe <能力>` 的产物写在能力名之后） |
| `zl probe verify <产物>` | `verify` | 是 | 读回并**逐字节**比对（不写） |
| `zl probe reset` | `reset` | 否 | 复位并运行 |
| `zl probe halt` | `halt` | 否 | 停住内核 |
| `zl probe run` | `run` | 否 | 放开内核 |
| `zl probe step` | `step` | 否 | 单步一条指令 |
| `zl probe regs [--core N]` | `regs` | 否 | 读内核寄存器（含 `pc` / `sp` / `lr`） |
| `zl probe read <地址> <长度>` | `read` | 否 | 读内存（十六进制打印 + `result.bytes`） |
| `zl probe write <地址> <十六进制>` | `write` | 否 | 写内存（`--file <路径>` 亦可） |
| `zl probe erase [--addr/--len]` | `erase` | 否 | 擦除（后端不支持按范围时报点名错误） |
| `zl probe bp add <地址>` | `bp` | 否 | 加硬件断点（`result.action = "add"`） |
| `zl probe bp del <地址>` | `bp` | 否 | 删硬件断点（`result.action = "del"`） |
| `zl probe bp list` | `bp` | 否 | 列硬件断点（`result.action = "list"`） |
| `zl probe debug` | `debug` | 是（带符号的 `.elf`）| 起 GDB server，并用 GDB 客户端连上去读**我们的 ELF 符号**（**命令长驻**，外部工具后端专有；见 §6.6）|

公共选项（**所有**命令都认）：

| 选项 | 含义 |
| --- | --- |
| `--format json\|text` | 输出格式（默认 `text`）；未知取值 → 用法错误（退出码 2） |
| `--probe <包名或目录>` | 探针（缺省取清单 `[flash] probe`） |
| `--chip <型号名>` | 覆盖芯片型号（`external-tool` 传 `{chip}`；`probe-rs` 当目标名） |
| `--port <取值>` | `{port}` 占位符的取值；**`serial-bootloader` 用它指定串口设备**（如 `/dev/cu.usbserial-XXXX`） |
| `--addr <十六进制>` | 地址（缺省取芯片包 `flash_origin`；`bin` 走原生后端时**必给**，不给报 `E9302`） |
| `--len <十六进制>` | 长度（`read` / `erase` 用；也可以写成位置参数） |
| `--file <路径>` | `write` 的字节来自文件（与十六进制字符串二选一） |
| `--baud <整数>` | 串口引导的波特率（缺省 115200；**`an3155` 的范围 1200..115200**，见 AN3155 §2 p.6；**`wch-isp` 只跑 115200**，别的取值点名 `E9320` + `missing = set-baud-reopen`，见 §6.9）—— 其它后端忽略 |
| `--family <十六进制>` | UF2 的**家族号**（如 `0xE48BFF56`）：**显式**给 familyID 的第二种写法（第一种是 `--chip <RP 型号>`）。取值必须在**有出处**的族表里（见 §6.5），否则点名 `E9320`；与 `--chip` 同时给且不是一家 → 用法错 `E9309`。其它后端忽略 |
| `--core <编号>` | 多核芯片上取第几个核（缺省 0） |
| `--dry-run` | **只打印计划，不执行**（也不因为工具缺失或设备不在而失败） |
| `--serial <序列号>` | 指定探针（同一台机器插多个时） |
| `--verify-sig` | **固件签名校验（R11，§6.7）**：**动手之前**验清单 + 签名块 + 镜像摘要 + 版本防回退，**动手之后**验 `--readback`。只在 `flash` 能力上有意义（别处给 ⇒ 用法错） |
| `--sig-key <密钥文件>` | `--verify-sig` 用的密钥（也可用环境变量 `ZL_SIGN_KEY`）；缺 ⇒ 点名 `E9335` |
| `--min-version <整数>` | 设备/记录里已有的版本；清单里的版本比它旧 ⇒ 点名 `E9334` 拒绝（防回退） |
| `--readback <文件>` | 「烧完读回」的字节从哪来；不给就**如实**写 `readbackChecked = false`（真机读回见 §6.7 的未验证） |
| `--partition-table <bin\|auto>` | **连分区表一起烧**（`esp-rom` 专有，见 §6.8）：`auto` = 按芯片包 `[boot.idf.partition.*]` 打包；`<路径>` = 一个 `partition-table.bin`。缺省**不碰** `0x8000`。只在 `flash` 上有意义（别处给 ⇒ 用法错 `E9309`）|
| `--partitions <file.csv>` | 配合 `--partition-table auto`：用**自定义 CSV**（ESP-IDF `gen_esp32part.py` 格式，与 `zl build --partitions` 同一个解析器）代替芯片包默认表。**app 分区偏移仍必须等于芯片包 `[boot.esp-rom] app_offset`**（烧写偏移来自芯片包；自定义表只换数据分区布局，例如更大的 nvs），否则 `E9303` 点名拒绝 |

`zl flash --probe <包名或目录>` 的旧用法**保持不变**：文件位置参数、四条动手前校验、`--dry-run` 语义都不变。

`--partitions` 的**用法约束**（与 `zl build --partitions` 同一条实现，2026-10-29 收口）：

- 只在 `--partition-table auto` 下有定义；**单给** `--partitions`（或配一个 `.bin` 路径）⇒ 用法错点名，
  不许静默忽略（"用户以为换了表、产物里却没有"那类坑）；
- 自定义表必须过 `validate_partition_layout`（**不压分区表自身 / 条目不重叠 / 不越界** ——
  `build` 与 `flash` 共用 `zl-esp-image` 的同一处实现）；
- app 条目的偏移必须仍等于芯片包 `[boot.esp-rom] app_offset`（烧写偏移来自芯片包），
  因此自定义表只换**数据分区布局**。

## 3 JSON 契约

`--format json` 输出**恰好一个** JSON 对象，字段如下（`additionalProperties: true`，
消费者必须忽略未知字段）。机器可读 schema：[`json-schema/probe-report.schema.json`](json-schema/probe-report.schema.json)。

| 字段 | 类型 | 必有 | 含义 |
| --- | --- | --- | --- |
| `schemaVersion` | string | 是 | 契约版本，当前 `"1.0"`（MINOR 只增字段，MAJOR 才允许删除/改语义） |
| `ok` | bool | 是 | 本次动作是否成功（失败的**唯一**判据，不看退出码猜） |
| `capability` | string | 是 | 本次动作的能力名：`list` / `info` / `flash` / `verify` / `reset` / `halt` / `run` / `step` / `regs` / `read` / `write` / `erase` / `bp` / `debug` |
| `probe.name` | string | 是 | 探针包名（`命名空间/名字`；`list` 时为空串） |
| `probe.backend` | string | 是 | 后端：`external-tool` / `probe-rs` / `serial-bootloader` / `uf2` / `wchlink` / `usb-hid`（`list` 时为空串） |
| `probe.serial` | string \| null | 是 | 探针序列号；**拿不到就是 `null`**（`null` 表示"不知道"，不表示"没有"） |
| `probe.present` | bool | 是 | 这个探针**现在能不能用**（见 §6.3 的判定口径） |
| `target.chip` | string \| null | 是 | 芯片型号 |
| `target.core` | string \| null | 是 | 内核（如 `cortex-m3`） |
| `target.addr` | integer \| null | 是 | 本次动作的地址（字节） |
| `target.size` | integer \| null | 是 | 本次动作的长度（字节） |
| `result` | object | 是 | 动作的**结构化结果**（成功与失败都在，可为空对象） |
| `steps[]` | array | 是 | 步骤流水：`{step, ok, ms}` |
| `error` | object \| null | 是 | 失败时的 `{code, message, detail}`；成功时 `null` |
| `error.code` | string | 失败时必有 | 诊断码（`spec/diagnostics.json` 里必须登记） |
| `error.message` | string | 失败时必有 | 给人看的一句话 |
| `error.detail` | object | 失败时必有 | 结构化细节；**必有 `kind`**（见 §5） |

例子（探针不在 USB 上）：

```json
{
  "schemaVersion": "1.0",
  "ok": false,
  "capability": "regs",
  "probe": { "name": "zhul/probe-rs", "backend": "probe-rs", "serial": null, "present": false },
  "target": { "chip": "st/stm32f103c8t6", "core": "cortex-m3", "addr": null, "size": null },
  "result": {},
  "steps": [ { "step": "check-probe-package", "ok": true, "ms": 1 } ],
  "error": {
    "code": "E9321",
    "message": "探针不在（没有可用的设备）",
    "detail": { "kind": "hardware-absent", "backend": "probe-rs", "enumerated": [] }
  }
}
```

### 3.1 text 与 json 同源（可对账）

`--format text` 由**同一份** `Report` 结构渲染（一处实现，不许另写一套）。渲染规则：

1. 每个 JSON 顶层字段渲染成一行，行内必须带该字段的机器可读形式：
   `probe=<名字> backend=<后端> present=<true|false> serial=<序列号|->`、
   `capability=<能力> ok=<true|false>`、`target chip=<…> core=<…> addr=<…> size=<…>`；
2. 若 `error` 非 `null`：一行 `error[<code>] <message>`，另起一行 `detail kind=<kind> …`；
3. `steps[]` 每条一行：`step <n>/<总数> <名字> ok=<true|false> ms=<毫秒>`；
4. 其余行是给人看的说明（可增删，不带字段的语义）。**机器可读的那几行不许省**。

因此"text 与 json 数据同源"是**可执行断言**：解析 JSON 取出 `probe.name` / `probe.backend` /
`probe.present` / `capability` / `ok` / `target.chip` / `error.code` / `error.detail.kind`，
逐项在 text 输出里找对应的 `key=value`。对不上就是红。

## 4 能力矩阵

- 每个探针包用 `[probe.capability.<名字>]` 声明它支持哪些能力（见 [`packages.md`](/packages/standard)§4.1）；
  `flash` 是**最低要求**；`[probe] capabilities = [...]` 是给原生后端用的简写（两者等价，实现里只有一处展开）。
- `zl probe list --format json` 的 `result.probes[]` 给出每个探针的矩阵：
  `{name, backend, present, serial, capabilities[]}`；`capabilities[]` 是**支持**的那些名字。
  顶层 `probe` 在 `list` 时是**空探针**（`name=""`、`backend=""`、`present=false`、`serial=null`）
  —— 本次动作不对某一个探针下手，矩阵在 `result.probes[]` 里。
- 探针没有该能力 → `E9308`，`error.detail` 里 `kind = "capability-not-supported"`、
  `have` = 它有什么、`want` = 要的是什么。**不静默换一个动作**。

### 4.1 能力 × 后端矩阵（14 条能力 × 9 个后端）

这张表回答一件事：**哪个后端到底能给哪些能力**。最要紧的一眼是 ——
**串口 ISP 一条线都给不了调试**：`halt` / `run` / `step` / `regs` / `bp` / `debug` 在五种串口引导
协议上**全是 ❌**（问就是 `E9308`，`detail.kind = "capability-not-supported"`，不静默换动作）。
**为什么一定没有**（逐协议的线上命令集，不是"感觉不行"）见 §4.1.2。
同理 `read` / `write` / `erase` 也不是"串口都有"：各家协议能做什么是**逐条**事实，
按 `backend` 取值去猜就会撒谎。

本节的聚合列取**该列最强的一格**；同一个后端取值下不同探针包能干的活并不一样
（例如 `esp-rom` 的 C3 包不声明 `read`、C6 包声明）⇒ **逐包（13 个包）的那一份在 §4.1.1**，
它才与 `probe.toml` 和 `zl probe list` / `zl probe info` 的 `capabilities[]` 逐项对应。

图例三档，别混：

| 记号 | 含义 | 判据 |
| --- | --- | --- |
| ✅ | **已实现 ＋ 真板验过** | 该能力对应的**线上动作**在真板上执行过，证据可查（原始字节 / 日志 / 报告字段），见 §4.3 |
| ⚙️ | **已实现，未在真板验证** | 代码与离线断言在，真板没跑过（缺硬件 / 缺资料）；**不写成"能用"** |
| ❌ | **不支持** | 探针**不声明**该能力 ⇒ `E9308`；或后端明确不做 ⇒ `E9320`。**不静默换成别的动作** |

14 条能力 = §2 命令面的 14 个 `capability` 取值。前 2 条（`list` / `info`）是**命令级能力**
（不下发给探针、不与设备通信，所以九个后端同一格 ✅）；后 12 条是设备能力，名字的唯一来源是
`crates/zl-pkg/src/probe.rs:600` 的 `KNOWN_CAPABILITIES`（包里写错一个名字 ⇒ `E9307`）。

9 个后端 = `external-tool`（`crates/zl/src/probe.rs:1705` 的 `run_external`，**不在**后端注册表里）
＋ `crates/zl-probe/src/backend.rs:21` 的 `Implementation` 枚举里**有探针包在用的 8 个变体**
（`Native` / `An3155` / `EspRom` / `WchIsp` / `AvrStk500` / `StcIsp` / `StcUsb` / `Uf2`）。
枚举里的第 9 个变体是 `WchLink`，它**没有探针包写 `backend = "wchlink"`**：WCH-Link 走
`zhul/probe-rs` 的 `families = [… "wchlink"]`、由 `Native` 按族把线协议钉成 JTAG
（§6.4），所以矩阵不单列一列 —— 不是漏了。`protocol` 是**显式声明**的，`zl` 从不猜：
帧发错的代价是"发一堆字节然后等超时"。表头括号里是**该列的实现入口**：

| 能力 | external-tool（`probe.rs:1705`）| probe-rs（`native.rs:406`）| 串口 an3155（`serial_bootloader.rs`）| 串口 esp-rom（C3/C6，`zl-esp-rom/lib.rs:1631`）| 串口 wch-isp（`zl-wch-isp/lib.rs:895`）| 串口 stc-isp（`zl-stc-isp/run.rs:21`）| 串口 stk500（`avr_stk500.rs:839`）| usb-hid stc-usb（`zl-stc-usb/run.rs:44`）| uf2（`probe.rs:2394`）|
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `list` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `info` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `flash` | ✅ 真板（stlink）| ⚙️ | ✅ 真板 | ✅ 真板（C3/C6）| ⚙️ | ⚙️ | ✅ 真板 | ✅ 真板 | ⚙️ |
| `verify` | ❌ `E9308` | ⚙️ | ✅ 真板 | ✅ 真板（C3/C6）| ⚙️ 芯片内比对 | ❌ `E9308` | ✅ 真板 | ⚙️ | ❌ `E9308` |
| `reset` | ⚙️ | ⚙️ | ✅ 真板 | ⚙️（C3 落回下载模式）| ⚙️ | ❌ `E9308` | ✅ 真板 | ✅ 真板 | ❌ `E9308` |
| `halt` | ❌ `E9308` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `run` | ❌ `E9308` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `step` | ❌ `E9308` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `regs` | ❌ `E9308` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `read` | ❌ `E9308` | ⚙️ | ✅ 真板 | ❌ C3 · ✅ C6 真板（读回）| ⚙️ 只读 DataFlash | ❌ `E9308` | ✅ 真板 | ❌ `E9308` | ❌ `E9308` |
| `write` | ❌ `E9308` | ⚙️ | ✅ 真板 | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `erase` | ⚙️ jlink/dap · ❌ stlink | ⚙️ | ✅ 真板 | ❌ `E9308` | ⚙️ | ⚙️ | ✅ 真板 | ❌ `E9308` | ❌ `E9308` |
| `bp` | ❌ `E9308` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |
| `debug` | ⚙️ | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` | ❌ `E9308` |

四条读表规则：

1. **❌ 的判据是"没声明"**，不是"没实现"：`E9308` 由 `crates/zl/src/probe.rs:852` 在**动手之前**
   统一给出（`detail.have` 列它有什么、`detail.want` 列要什么），后端实现根本不会被调用。
   每列到底声明了什么，见 §4.2 的 `probe.toml` 行号（逐包见 §4.1.1）。
2. **`verify` 有两种语义，表里不混**：`wch-isp` 的 ISP 协议里没有读 CodeFlash 的命令 ⇒ 它的
   `verify` 是**芯片内部比对**（`VERIFY 0xA6`），报告写 `verifyMethod = "wch-isp-chip-verify"`、
   `readbackChecked = false`；其余 ✅ 的 `verify` 都是**zl 自己读回逐字节算** `mismatches`。
3. **`read` / `write` 的"✅ 真板"指线上动作跑过**：an3155 的 `Read Memory` / `Write Memory`、
   stk500 的 `READ_PAGE` / `LOAD_ADDRESS+PROG_PAGE` 都是 `verify` / `flash` 的必经步骤，
   真板上逐字节对过；但**独立的 `zl probe write <地址> <hex>` 没有在真板上单跑过**
   （an3155 的 `write` 因此按"线上动作验过"记 ✅，只在 §4.3 写明"未单跑"）。
   同一条口径也适用于 `esp-rom` 的 `read`：C6 的 `READ_FLASH_SLOW` 是 `flash` 读回的必经步骤
   （`crates/zl-esp-rom/src/lib.rs` 的 `verify_image`），**独立的 `zl probe read` 没有记录**。
4. **聚合列 ≠ 逐包**：`external-tool` 的 `flash` 是 ✅（`stlink` 真板），`jlink` / `dap` 只有 ⚙️；
   `esp-rom` 的 `read` 只有 C6 声明。**以 §4.1.1 的逐包格子为准**，本节聚合列只回答"这条线
   到底有没有人做到过"。

### 4.1.1 能力 × 探针包矩阵（14 条能力 × 13 个包）

这张表是**逐包**的那一份：每一格只由该包 `probe.toml` 的 `capabilities` 决定
（`[probe.capability.<名字>]` 与 `[probe] capabilities = [...]` 等价；`external-tool` 包的
`flash` 来自顶层 `command`）。它与 `zl probe list --format json` / `zl probe info <目录> --format json`
的 `result.probes[].capabilities[]` **逐项一致**（2026-10-23 逐个核对，见 §4.2 的行号）。

| 能力 | `stlink` | `jlink` | `dap` | `probe-rs` | `stm32-an3155` | `gd32vf103-usart` | `esp32c3-serial` | `esp32c6-serial` | `wch-isp` | `stc-isp` | `avr-stk500` | `stc-usb-isp` | `uf2` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 后端 / 协议 | `external-tool` | `external-tool` | `external-tool` | `probe-rs`（原生）| `serial-bootloader` / `an3155` | `serial-bootloader` / `an3155` | `serial-bootloader` / `esp-rom` | `serial-bootloader` / `esp-rom` | `serial-bootloader` / `wch-isp` | `serial-bootloader` / `stc-isp` | `serial-bootloader` / `stk500` | `usb-hid` / `stc-usb` | `uf2` |
| `list` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `info` | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ |
| `flash` | ✅ | ⚙️ | ⚙️ | ⚙️ | ⚙️ | ✅ | ✅ | ✅ | ⚙️ | ⚙️ | ✅ | ✅ | ⚙️ |
| `verify` | ❌ | ❌ | ❌ | ⚙️ | ⚙️ | ✅ | ✅ | ✅ | ⚙️ | ❌ | ✅ | ⚙️ | ❌ |
| `reset` | ⚙️ | ⚙️ | ⚙️ | ⚙️ | ⚙️ | ✅ | ⚙️ | ⚙️ | ⚙️ | ❌ | ✅ | ✅ | ❌ |
| `halt` | ❌ | ❌ | ❌ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `run` | ❌ | ❌ | ❌ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `step` | ❌ | ❌ | ❌ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `regs` | ❌ | ❌ | ❌ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `read` | ❌ | ❌ | ❌ | ⚙️ | ⚙️ | ✅ | ❌ | ✅ | ⚙️ | ❌ | ✅ | ❌ | ❌ |
| `write` | ❌ | ❌ | ❌ | ⚙️ | ⚙️ | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `erase` | ❌ | ⚙️ | ⚙️ | ⚙️ | ⚙️ | ✅ | ❌ | ❌ | ⚙️ | ⚙️ | ⚙️ | ❌ | ❌ |
| `bp` | ❌ | ❌ | ❌ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |
| `debug` | ⚙️ | ⚙️ | ⚙️ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ |

> 读法：`❌` = 包里**没声明** ⇒ `E9308`（`detail.have` / `detail.want` 都填，退出码 5）；
> `⚙️` = 声明了、代码在，但**没有真板证据**；`✅` = 该能力的线上动作在真板上跑过（§4.3）。
> **八个"不给调试"的包**一眼可见：`stm32-an3155` / `gd32vf103-usart` / `esp32c3-serial` /
> `esp32c6-serial` / `wch-isp` / `stc-isp` / `avr-stk500` / `stc-usb-isp` 的
> `halt` / `run` / `step` / `regs` / `bp` / `debug` **六格全 ❌**；`uf2` 更彻底（连 `reset` /
> `verify` 也没有，它根本不与设备通信）；`probe-rs` 的 `debug` 也是 ❌（按设计只到 `bp`）。
>
> 一处**包清单的落差**（如实登记，本轮不改代码）：仓库 `packages/probe/zhul/` 下是 **13 个**包，
> 而 `crates/zl-pkg/src/builtin.rs:21` 的 `BUILTIN_PROBES` 只物化 **11 个**（少了 `stc-isp` 与
> `esp32c6-serial`）⇒ `zl pkg install --builtin` 之后 `zl probe list` 里看不到这两个包；
> 它们要用 `--probe <目录>` 显式指过去（`examples/blink-c6/README.md` 就是这么烧的）。
> 逐项核对时对这两个包用的是 `zl probe info packages/probe/zhul/<包> --format json`。

### 4.1.2 串口 ISP（含 stk500）与 UF2 为什么给不了 debug

判据不是"试过不行"，而是**协议层根本没有那条通道**。调试要的是**核级调试通道**：
Cortex-M 的 SWD/JTAG（DHCSR / DCRSR/DCRDR / DEMCR / FPB）或 RISC-V 的 Debug Module
（`dmcontrol` / `abstractcs` / `command`），收发的是**调试器的报文**而不是"下载一条数据"。
串口 ISP 的 ROM 只认下面这些线上命令，**一条都不是调试**：

| 后端 / 协议 | 线上命令（实现的常量）| 出处 | 缺的那一层 |
| --- | --- | --- | --- |
| `serial-bootloader` / `an3155` | `0x00` Get / `0x01` Get Version / `0x02` Get ID / `0x11` Read Memory / `0x21` Go / `0x31` Write Memory / `0x43` Erase / `0x44` Extended Erase | `crates/zl-probe-core/src/serial_bootloader.rs:45`–`:61` | 没有停机 / 单步 / 读核寄存器 / 断点；`Go` 只是"跳过去跑"，跳过去就再也叫不停 |
| `serial-bootloader` / `esp-rom` | `0x08` SYNC / `0x02` FLASH_BEGIN / `0x03` FLASH_DATA / `0x04` FLASH_END / `0x09` WRITE_REG / `0x0A` READ_REG / `0x0D` SPI_ATTACH / `0x0E` READ_FLASH_SLOW / `0x14` GET_SECURITY_INFO | `crates/zl-esp-rom/src/lib.rs:94`–`:110` | `READ_REG` / `WRITE_REG` 读写的是**下载模式下的外设寄存器**（认芯片、关看门狗），不是核的调试寄存器；没有 halt/step/断点 |
| `serial-bootloader` / `wch-isp` | `0xA1` IDENTIFY / `0xA2` ISP_END / `0xA3` ISP_KEY / `0xA4` ERASE / `0xA5` PROGRAM / `0xA6` VERIFY / `0xA7` READ_CONFIG / `0xAB` DATA_READ / `0xC5` SET_BAUD | `crates/zl-wch-isp/src/lib.rs:91`–`:107` | 下载 / 擦 / 校验 / 读 DataFlash；没有调试通道 |
| `serial-bootloader` / `stc-isp` | `0x01` 设波特率 / `0x05` 准备 / `0x03` 整片擦除 / `0x22` 首块 / `0x02` 续块 | `crates/zl-stc-isp/src/lib.rs:94`–`:102` | 连"读 Flash"都没有（所以 `verify` / `read` 也不声明）|
| `serial-bootloader` / `stk500` | `0x30` GET_SYNC / `0x42` SET_DEVICE / `0x45` SET_DEVICE_EXT / `0x50` ENTER_PROGMODE / `0x51` LEAVE_PROGMODE / `0x52` CHIP_ERASE / `0x55` LOAD_ADDRESS / `0x64` PROG_PAGE / `0x74` READ_PAGE / `0x75` READ_SIGN | `crates/zl-probe/src/avr_stk500.rs:108`–`:126` | 这是**编程器**协议：操作对象是 Flash 页，不是内核 |
| `usb-hid` / `stc-usb` | `0x00` INIT / `0x01` BAUD_SET / `0x02` 续块 / `0x03` ERASE / `0x05` BAUD_CHECK / `0x32` 首块 / `0xFF` EXIT（`0x04` OPTIONS 本包**不发**）| `crates/zl-stc-usb/src/lib.rs:129`–`:143` | 同一套 `46 B9` 包络的 USB 版；没有读 Flash、没有调试 |
| `uf2` | **不是协议**：UF2 是**文件格式**（512 B 块 + 三个魔数），后端只产 `.uf2`，不与设备通信 | `crates/zl-uf2/src/lib.rs`；§6.5 | 连"发一帧"都没有 → 除 `flash` 外全部 ❌ |

今天真正能**停核**的只有两条路：`probe-rs` 后端（`crates/zl-probe/src/native.rs:500` 起）与
`external-tool` 的厂商 GDB server（`debug`，§6.6）—— 两者都**还没有真板记录**（§4.3、`docs/22` D1/D2）。
所以「串口 ISP 能不能 debug」的答案是：**不能，而且不是"没做"，是那条线的 ROM 里没有这个通道**。

### 4.2 每个探针包声明了什么（机器读的那一份）

矩阵的**机器可读来源**是探针包的 `capabilities`（`[probe.capability.*]` 与
`[probe] capabilities = [...]` 两种写法等价，展开只有一处实现）。**13 个包**逐个核对过
（2026-10-23）：前 **11 个**在 `crates/zl-pkg/src/builtin.rs:21` 的 `BUILTIN_PROBES` 里，
`zl probe list --format json` 的 `result.probes[].capabilities[]` 能直接读到；`stc-isp` 与
`esp32c6-serial` **不在内置清单**里，用 `zl probe info <包目录> --format json` 读（同样的
`probes[].capabilities[]` 形状）。两种读法的取值必须与本表逐项一致（有断言：
`cargo test -p zl --test probe_*` 里的 `probe list` 能力矩阵用例）：

| 探针包 | `backend` / `protocol` | 声明的能力 | 声明位置 |
| --- | --- | --- | --- |
| `zhul/stlink` | `external-tool` | `flash` `reset` `debug` | `probe.toml:38`（reset）、`:42`（debug）、顶层 `command`（flash） |
| `zhul/jlink` | `external-tool` | `flash` `reset` `erase` `debug` | `probe.toml:27` / `:33` / `:39` |
| `zhul/dap` | `external-tool` | `flash` `reset` `erase` `debug` | `probe.toml:23` / `:27` / `:31` |
| `zhul/probe-rs` | `probe-rs` | `flash` `verify` `reset` `halt` `run` `step` `regs` `read` `write` `erase` `bp`（**没有 `debug`**）| `probe.toml:21` |
| `zhul/stm32-an3155` | `serial-bootloader` / `an3155` | `flash` `verify` `reset` `erase` `read` `write` | `probe.toml:21` |
| `zhul/gd32vf103-usart` | `serial-bootloader` / `an3155` | 同上 | `probe.toml:33` |
| `zhul/esp32c3-serial` | `serial-bootloader` / `esp-rom` | `flash` `verify` `reset` | `probe.toml:29` |
| `zhul/esp32c6-serial` | `serial-bootloader` / `esp-rom` | `flash` `verify` `reset` `read` | `probe.toml:33` |
| `zhul/wch-isp` | `serial-bootloader` / `wch-isp` | `flash` `verify` `reset` `read` `erase` | `probe.toml:39` |
| `zhul/stc-isp` | `serial-bootloader` / `stc-isp` | `flash` `erase` | `probe.toml:29` |
| `zhul/avr-stk500` | `serial-bootloader` / `stk500` | `flash` `verify` `reset` `erase` `read` | `probe.toml:40` |
| `zhul/stc-usb-isp` | `usb-hid` / `stc-usb` | `flash` `verify` `reset` | `probe.toml:32` |
| `zhul/uf2` | `uf2` | 只有 `flash` | `probe.toml:29` |

### 4.3 真板证据与未验证（按列）

**✅ 的证据都在 `../docs/19-真板测试矩阵.md` §3**，这里只给指路；
**没有硬件的列一律 ⚙️**，不写"应该没问题"：

| 后端 | 真板证据 | 未验证（为什么）|
| --- | --- | --- |
| `external-tool` | `zhul/stlink` 在 bluepill 上 `zl flash` ⇒ `st-flash` 打印 `Flash written and verified!`（`docs/19` §3.1）；`debug` 的链路已实现（起 server → 等端口 → GDB 读符号），**本机无 gdb、无板** ⇒ 未真连 | `reset` / `erase` 没在真板单跑；J-Link / CMSIS-DAP 无硬件（`jlink` / `dap` 的 `flash` 因此是 ⚙️）|
| `probe-rs` | 无（本机 `st-info --probe` = `Found 0 stlink programmers`）| `halt` / `run` / `step` / `regs` / `bp` / `read` / `write` 全部等硬件；`debug` 按设计不做（`E9308`）|
| 串口 `an3155` | GD32VF103CBT6：`7F→79`、`00 FF` 回 13 条命令、PID `0x0410`、`44 BB FF FF 00` 擦、15×`31 CE` 写 2436 B、`verify` `mismatches = 0`、`go 0x08000000`（2026-10-19，`docs/19` §3.3）| STM32F103C8T6 的**同一协议**缺 USB-TTL，`STM32` 那颗一次没烧过；按页擦未实现 |
| 串口 `esp-rom` | **C3**（`/dev/tty.usbmodem3101`，2026-10-17）：进下载模式、`0x1B31506F` / `chip_id 5`、131120 B 烧写、读回 `mismatches = 0`（§6.8）；应用输出 2026-10-20 真板读到 `C3-ALIVE` 每秒一行（`docs/15` §S70、`docs/19` §3.5 ④）。**C6**（`/dev/cu.usbmodem5CCD0033801`，CH343，2026-10-20，`examples/blink-c6/README.md`）：`zl flash --probe …/esp32c6-serial` 之后串口出 `C6-BOOT-OK` / `C6-ALIVE`（`read` / `verify` 是同一条 `READ_FLASH_SLOW` 读回）| `reset`（复位并运行）：C3 上 `zl probe reset` 会**落回下载模式**（`docs/15` §S70.6 ③），C6 没有记录 ⇒ 记 ⚙️；C3 包不声明 `read` ⇒ `E9308`；`erase` 不做（厂商 stub 专属）|
| 串口 `wch-isp` | 无（本机没有 CH592F 板；`ZL_CH592_PORT` 一给就能跑只读握手）| 握手 / 真烧 / 读回全部未验证；`verify` 是芯片内部比对；末块 8 字节对齐是推断（§6.9）|
| 串口 `stc-isp` | 无（只有 offline 断言；`docs/19` §6 写明串口 ISP 那条线未上板）| 全部未验证；协议没有读 Flash 命令 ⇒ 无 `verify` / `read` |
| 串口 `stk500` | Arduino UNO（2026-10-20）：`GET_SYNC` 第 4 次通、`READ_SIGN 1E 95 0F`、4 页写 442 B、`mismatches = 0`、`LEAVE_PROGMODE` 后 D13 每 0.5 s 翻转（`docs/19` §3.2）| 只有 Optiboot 的应用区；换引导程序不在能力内 |
| `usb-hid` | STC8H8K64U 板载 USB-ISP（2026-10-20）：`INIT` 应答 `0xF784`、`ERASE` 645 ms、128 B 一块 `WRITE` 应答 `02 54`、`EXIT` 后设备消失（`docs/19` §6、`docs/15` §S69）| `verify` 只复核身份与帧计划（`readbackChecked = false`）；LED 未验证 |
| `uf2` | 文件层：真实芯片包的 `.uf2` 与官方 `uf2conv.py` 读回逐字节相同、按 `targetAddr` 拼回与输入相同 | **拖进 BOOTSEL 盘**未验证（无 Pico / Pico 2）|

> 这张表的"❌"不是缺陷清单，而是**边界**：串口引导的 ROM 里根本没有调试通道，
> 所以问 `halt` / `step` / `regs` / `bp` / `debug` 一定是 `E9308`；要调试只能换
> `probe-rs`（本机 USB）或 `external-tool`（厂商 GDB server）两条路。

## 5 点名错误：码与 `detail.kind`

`error.detail.kind` 是**稳定的机器判据**（脚本按它分支，不解析中文消息）。

| `detail.kind` | 码 | 何时 | 退出码 |
| --- | --- | --- | --- |
| `usage` | `E9309` / `E9335` | 选项用法错误（未知选项、缺取值、`--format` 取值不认识）/ 签名输入缺失或非法（缺密钥、算法不认识、`--sig-key` 等离开 `--verify-sig`） | 2 |
| `capability-not-supported` | `E9308` | 探针没有这个能力 | 5 |
| `tool-missing` | `E9301` | `external-tool` 后端：工具不在 `PATH` 或版本不符 | 3 |
| `hardware-absent` | `E9321` | 探针不在 USB 上 / 打不开 | 3 |
| `backend-unsupported` | `E9320` | 该后端不做这个动作（例如 `external-tool` 不支持逐字节读回） | 5 |
| `probe-package-invalid` | `E9307` | 探针包字段缺失或非法（含 `backend` 取值不认识） | 1 |
| `probe-package-not-found` | `E9305` | 找不到探针包 | 1 |
| `template-invalid` | `E9302` | 命令模板占位符不认识 / 缺 `--port` | 1 |
| `artifact-missing` | `E9303` / `E9330` / `E9331` / `E9332` | 产物不存在或格式不符 / 固件清单缺失（`E9330`）或字段非法（`E9331`）/ 签名块缺失、非法或与清单不符（`E9332`，另有稳定 `detail.reason`） | 1 |
| `artifact-outside-flash` | `E9304` | 产物超出芯片 Flash 范围 | 1 |
| `operation-failed` | `E9306` / `E9322` / `E9333` / `E9334` | 动手之后失败（工具退出码非 0 / 后端报错）/ **固件摘要不符（改一个字节就被拒）** / **版本回退被拒** | 1 |

> 码的**唯一来源**是 [`diagnostics.json`](diagnostics.json)；表里没登记的码不许出现在实现里
> （`zl explain <码>` 必须能解释它）。

`operation-failed`（`E9322`）另有**稳定的** `detail.reason`：`timeout`（设备没答 / 应答不足）、
`nack`（设备回 `0x1F` 拒收）、`unexpected-byte`（应答错位，附 `got`）、`length`、`chip-id`、
`no-erase-command`、`not-multiple-of-4`、`io`。串口引导的协议层失败一律走它 ——
脚本按 `reason` 分支，不解析中文消息。

`serial-bootloader` + **`protocol = "esp-rom"`**（ESP32-C3，§6.8）另加三个稳定 `reason`：

| `reason` | 何时 |
| --- | --- |
| `download-mode` | 发了内置 USB Serial/JTAG 的复位序列（`reset.py:110-131`）与**有界重试**的 `SYNC`（7 轮 × 5 次）之后仍等不到 ROM 应答 ⇒ **芯片没进下载模式**。note 给可操作步骤（按住 BOOT → 点一下 RST → 松开 BOOT），报告里 `result.resetSteps` 写清复位序列到底按了什么 |
| `status` | ROM 的**状态字非 0**（`loader.py:511-520` 的 `byte(status_bytes, 0) != 0`），`detail.status` 是原始两字节。`READ_REG` 的判据同源（`data[0] != 0`，`loader.py:803-807`）也报 `status` |
| `command-not-supported` | ROM 回了 `0x05`（`ROM_INVALID_RECV_MSG`，`loader.py:250`）⇒ 这条命令这颗芯片的 ROM 不认识 |

**`serial-bootloader` + `protocol = "wch-isp"`**（WCH CH59x，§6.9）用同一批 `reason`，
其中两条要说清：`download-mode` = 有界重试的 `IDENTIFY`（4 轮 × 2 次）之后仍等不到应答
（note 给**经核实的**步骤：PB22 接地 → 上电/复位 → 松开）；`nack` = 芯片回的**状态字非 0**
（`ERASE` / `PROGRAM` / `VERIFY` / `ISP_END` 的 `data[0..2]` 不全是 `0`，`detail.status` 是原始两字节）。

**固件签名（§6.7）的稳定 `detail.reason`**（同样：脚本按它分支，不解析中文）：

| 码 | `reason` 取值 |
| --- | --- |
| `E9330` | `manifest-missing` |
| `E9331` | `manifest-json` / `manifest-shape` / `manifest-field` / `manifest-schema-version` |
| `E9332` | `signature-missing` / `signature-header` / `signature-syntax` / `signature-field` / `signature-mac` / `algorithm-unsupported` / `algorithm-mismatch` / `manifest-digest-mismatch` / `mac-mismatch` / `key-id-mismatch` / `signer-mismatch` |
| `E9333` | `image-digest-mismatch` / `readback-digest-mismatch` / `artifact-unreadable` |
| `E9334` | `version-downgrade` |
| `E9335` | `key-missing` / `key-unreadable` / `key-header` / `key-syntax` / `key-field-missing` / `key-hex` / `key-too-short` / `algorithm-unsupported` |

## 6 后端（`probe.toml` 的 `backend`）

### 6.1 取值

| `backend` | 实现 | 谁做 | 典型包 |
| --- | --- | --- | --- |
| `external-tool` | 拼命令 + 执行厂商工具（缺省值，向后兼容） | 探针包只写模板 | `zhul/stlink`（`st-flash`）、`zhul/jlink`、`zhul/dap` |
| `probe-rs` | **本机 USB 原生后端**（Rust，`probe-rs` 库），不经任何厂商命令行工具 | `zl` 自带 | `zhul/probe-rs` |
| `serial-bootloader` | 串口引导（AN3155 / ESP32 ROM / WCH ISP / AVR STK500 / STC ISP）；**同一个后端取值下有 5 个 `protocol`** | `zl` 自带（**AN3155 已实现**，R4，§6.4；**ESP32 的 ROM 下载协议已实现**，R15，§6.8，C3 与 C6 共用同一实现；**WCH ISP 已实现**，§6.9；**STK500 v1 与 STC ISP 已实现** —— 本文件暂无独立小节，逐帧出处见两个包内的 `SOURCE`；**GD32VF103 复用 `an3155`**，§6.10）| `zhul/stm32-an3155`（`an3155`，缺省）、`zhul/gd32vf103-usart`（`an3155`，§6.10）、`zhul/esp32c3-serial` / `zhul/esp32c6-serial`（`esp-rom`）、`zhul/wch-isp`（`wch-isp`）、`zhul/avr-stk500`（`stk500`）、`zhul/stc-isp`（`stc-isp`）|
| `uf2` | UF2 拖入（RP2040 / RP2350） | `zl` 自带（**已实现**，R5，见 §6.5）—— 只产 `.uf2`，不与设备通信 | `zhul/uf2` |
| `usb-hid` | **USB HID**（STC8H 板载 USB-ISP）：字节走 64 B HID 报告，不开串口；`protocol` 与 `serial-bootloader` 同义（「线上跑哪套帧」） | `zl` 自带（**已实现**且**真板烧写通过**，见 §6.11 与 `docs/15` §S69）| `zhul/stc-usb-isp`（`protocol = "stc-usb"`）|

`external-tool` 之外的后端**不该写 `command`**：命令面由 `zl` 实现，包只声明"支持哪些能力"
（`[probe] capabilities = [...]` 或 `[probe.capability.<名字>]`）。`--dry-run` 对原生后端打印
**将要做的动作与参数**（不打印命令行，因为它不经命令行）。

包里**仍然**写了 `command`/`script` 时（有人把它当文档写一份），`zl` **不执行它，也不静默**：
`zl probe list` / `zl probe info --format json` 会给出 `ignoredTemplate = true`，动作前还会在
stderr 提示一句「模板不执行」。包的加载**不会因此失败**（`E9307` 只留给真正非法的字段）。

### 6.2 `probe-rs` 后端

| 项 | 值 |
| --- | --- |
| 库 | `probe-rs`（MIT / Apache-2.0，crates.io） |
| 覆盖的探针族 | `stlink`（ST-Link）／`jlink`（J-Link）／`cmsisdap`（CMSIS-DAP、DAPLink）／`blackmagic`（Black Magic Probe） |
| 目标选择 | `--chip <probe-rs 目标名>`（如 `STM32F103C8`）；不给则用 `probe-rs` 的自动识别 |
| 支持的产物 | `elf`（推荐，地址来自段表）／`hex`／`bin`（**必须**给 `--addr`） |
| 能力 | `flash` `verify` `reset` `halt` `run` `step` `regs` `read` `write` `erase` `bp` |
| 不做 | `debug`（GDB server 由厂商工具起；`probe-rs` 的 DAP 协议不在本轮范围）→ 点名 `E9308` |
| 打包 | 随 `zl` 自带（`include_str!` 进二进制，`zl pkg install --builtin` 物化） |

**如实标注**：探针族的支持是 `probe-rs` 库自身的支持范围（声明），本仓库**只在本机实测了
"没有探针时的行为"**；ST-Link / J-Link / CMSIS-DAP / Black Magic 的**真板**验证各自需要硬件，
未验证的一律写「未验证：硬件不在」，见 `../docs/15-待办与验收计划.md`§6.3。

### 6.3 `present` 的判定口径

`probe.present` 回答"这个探针**现在**能不能用"，判定**按后端**（一处实现，不许各命令自己猜）：

| 后端 | `present = true` 的条件 | 拿不到的字段 |
| --- | --- | --- |
| `external-tool` | 命令模板要的工具在 `PATH` 里 | `serial = null`（厂商工具不报序列号；**不猜**） |
| `probe-rs` | 枚举到的 USB 探针里，有匹配该包 `families` 的（`--serial` 给了就还要匹配序列号） | `serial` 取枚举值，拿不到就是 `null` |
| `serial-bootloader` | `--port` 给的串口设备**打得开**（不存在 / 被占用 / 权限不够都算不在）；没给 `--port` 一律 `false` | `serial = null`（串口设备没有序列号可读；`--serial` 不适用） |
| `uf2` | **恒为 `true`** —— 这个后端不依赖设备、也不依赖任何 host 工具（"把 `.uf2` 产出来"现在就能做）。**板子在不在**另看 `result.volumes`（§6.5：按规范的 `INFO_UF2.TXT` 认盘，没有就是空表） | `serial = null`（它与设备没有通信） |
| `usb-hid` | 枚举到 `34BF:1001`（HID）就算在；**只枚举、不打开**（不抢正在跑的下载工具） | `serial = null`（这块 bootloader 不报序列号） |

设备插着但**被别的进程占用**不算 `present`（拿不到就是拿不到，不猜成 true）。

### 6.4 `serial-bootloader` 后端（STM32 AN3155，R4）

**协议也是我们自己实现的**（第一段完全自研的烧录协议，不经 `stm32flash` / `esptool` 等任何厂商工具）。
逐帧依据 ST **AN3155**（随包 `packages/probe/zhul/stm32-an3155/vendor/an3155.md`），
实现 `crates/zl-probe-core/src/serial_bootloader.rs`（**每个函数上方都标了页码**）：

| 帧 | 字节 | 出处 |
| --- | --- | --- |
| 同步 | `7F` → `ACK(79)` | AN3155 §1 Figure 1，p.5 |
| `Get` | `00 FF` → `N` → `N+1` 字节（版本 + 命令码）→ `79` | §3.1 Figure 3，p.9-10 |
| `Get Version` | `01 FE` → 3 字节 → `79` | §3.2 Figure 5，p.12-13 |
| `Get ID` | `02 FD` → `N` → PID（MSB 先）→ `79` | §3.3 Figure 6，p.14 |
| `Read Memory` | `11 EE` → `79` → 地址 + XOR → `79` → `N` + 它的反码 → `79` → `N+1` 字节数据 | §3.4 Figure 8/9，p.15-17 |
| `Go` | `21 DE` → `79` → 地址 + XOR → `79` → 跳转 | §3.5 Figure 10/11，p.18-20 |
| `Write Memory` | `31 CE` → `79` → 地址 + XOR → `79` → `N` + 数据 + XOR(`N`, 数据…) → `79` | §3.6 Figure 12/13，p.20-23 |
| `Erase`（整片） | `43 BC` → `79` → `FF 00 FF` → `79` | §3.7 Figure 14/15，p.23-25 |
| `Extended Erase`（整片） | `44 BB` → `79` → `FF FF 00` → `79` | §3.8 Figure 16，p.26-28 |

规则（每条都有可执行断言）：

1. **命令码 + 它的反码**；**校验和 = 已发字节的 XOR**（整体异或结果为 `0x00`）；
   `ACK = 0x79`、`NACK = 0x1F`（§Protection，p.8）。
2. `Erase` 与 `Extended Erase` **互斥**（Table 2 脚注 4，p.7）：先发 `Get`，按设备报的命令表选 ——
   两条都没有就点名 `reason = no-erase-command`，不静默换动作。
3. 写块 ≤ 256 字节（§3.6 p.20），**末尾一块补 `0xFF` 到 4 的倍数**
   （Figure 12 脚注 2，p.21；`0xFF` = 擦除态，内容不变），补了多少字节在 `result.written` 里看得见。
4. **引导条件是每型号事实**（哪条 USART、哪两个引脚、`BOOT0`/`BOOT1`、帧格式、PID，来源 ST
   **AN2606**），写在芯片包的 `[boot.uart]`；**拿不到就点名 `E9320`**
   （`detail.missing = boot.uart` 或 `chip-package`），**绝不套用别的型号**。
   设备报的 PID 与芯片包声明的 `id` 不同 ⇒ `reason = chip-id`。
5. **Flash 范围检查不跳过**：没有范围（芯片包缺 `flash_len`）或产物越界都报 `E9304`
   （与另两个后端同一条规矩，但这里**不允许**"没有芯片包 ⇒ 跳过检查"）。
6. `--port` 是唯一指定串口的方式（缺了是用法错 `E9309`）；串口打不开报 `E9321`
   （`hardware-absent`，退出码 3），`steps[]` 里留下 `open-port` 失败那一步。
7. 每个动作的报告都带**逐帧字节账**：`result.frames`（`"sync: 7F"`、`"write-memory 0x0800_0000 256 B: 31 CE …（共 265 B）"`）、
   `result.sentBytes` / `receivedBytes` / `chipId` / `protocolVersion` / `peripheral` / `txPin` / `rxPin` / `frame`。
   长帧**显式截断**（带 `…` 与总字节数）。
8. 分工照 §8：`flash` **只擦写、不跳转**（`result.note` 里写明）；`reset` 才是 `Go`；
   不给 `--addr/--len` 的 `erase` 是**整片擦除**，按范围擦**未做**（页号要页大小这个数据手册事实，
   芯片包没有 ⇒ 点名 `E9320`，`detail.missing = flash_page_len`）。
9. 能力只有 `flash` `verify` `reset` `erase` `read` `write`；`halt/run/step/regs/bp/debug` **不声明**
   （ROM 引导没有调试通道）⇒ 问就是 `E9308`。
10. **识别命令只对设备自己声明过的发问**：`enter` 的顺序是 同步 → `Get` →（`Get ID` →`Get Version`，
    **只在这两条出现在 `Get` 报的命令表里时才发**）。理由是命令表本身就是设备在说"我有哪些命令"：
    ST 的 F10xxx 报 11 条（含 `0x01`/`0x02`，AN3155 Table 2 p.7），GD 的报 10 条
    （`00 11 21 31 44 63 73 82 92 06`，**没有** `0x01`/`0x02`，GD AN228 Table 3-1 p.7 与 p.10 的应答），
    而"表里没有的命令一律回 `NACK`"（AN228 §3 p.7）—— 照发会让**识别**这一步就把烧写路径掐断。
    这与本文件对待 `Erase`/`Extended Erase` 的态度是同一条规矩（Table 2 脚注 4 p.7：按命令表选，**不猜**）。
    **不静默**：跳过了谁由 `Bootloader::skipped()` 说出来，报告里 `result.chipId` 因此为空
    （拿不到就是不知道），帧账里也没有那一帧。`Get` 本身就回版本字节 ⇒ `result.protocolVersion` 照样有。
11. **同步帧可能"只认一次"**：`0x7F` 回 `NACK(0x1F)` 或**超时**都不一定是"设备不在" ——
    有些引导程序（实测 GD32VF103）在一次复位周期里**只认第一次** `0x7F`，之后要么回 NACK
    （`0x7F` 不在它的命令表里，AN228 §3 p.7 的规则），要么把单个 `0x7F` 当成**命令码的第一个字节**
    存着等反码（于是"一个字节都不回"）。所以 `sync()` 的判据是：`ACK` ⇒ 刚同步（`Fresh`）；
    `NACK` ⇒ **已同步**（`AlreadySynchronized`，继续发命令）；**超时 ⇒ 补发一个 `0x7F` 把半帧冲掉**，
    再判（NACK ⇒ 已同步；还是超时 ⇒ 真的不在引导里，`reason=timeout`）；既不是 ACK 也不是 NACK ⇒
    仍然 `reason=unexpected-byte`。**不静默**：`Bootloader::sync_mode()` 与帧账（`sync: 7F 7F`）
    都看得见这次走的是哪条；对 STM32 零影响（它每次回 ACK，走 `Fresh`）。

**未验证（如实标注）**：**真板未验证 —— 缺 USB-TTL**。本机 `zl probe list --format json` 的
`result.serialPorts` 里只有蓝牙/调试控制台，没有 USB-TTL；`tools/probe-serial-check.sh` 把
"接线 + BOOT0=1 + 烧 + 读回 + Go"固化成一键脚本，无 USB-TTL 时它打印「未验证：缺 USB-TTL」并列出
将要执行的命令（不假装跑过）。克隆版 ST-Link **没有虚拟串口**，不能顶替 USB-TTL。

### 6.5 `uf2` 后端（RP2040 / RP2350，R5）

**这个后端不与任何设备通信，也不开任何 host 工具**：它把我们的产物（`.bin` / `.elf`）打成
**`.uf2`**，用户按住 BOOTSEL 插 USB 后把文件拖进那块大容量盘即完成烧录 —— 由板子的 ROM 引导
完成剩下的事。实现 `crates/zl-uf2/src/lib.rs`（**每个常量都注明文件与章节**），包
`packages/probe/zhul/uf2`（含 `SOURCE`：上游 URL + ref + SHA-256）。

格式依据：Microsoft **UF2 规范** `README.md` §File format —— 块 **512 字节**；三个魔数
`0x0A324655`（偏移 0）/ `0x9E5D5157`（4）/ `0x0AB16F30`（508）；`flags` 偏移 8、`targetAddr`
偏移 12、`payloadSize` 偏移 16（≤ **476**）、`blockNo` 偏移 20（从 0 起）、`numBlocks` 偏移 24
（整个文件的块数）、**`familyID` 偏移 28**（配 `flags` 的 `0x00002000` = familyID present）、
数据从偏移 32 起并补零；字段都是 32 位小端。我们每块装 **256** 字节（规范允许 ≤476；
官方 `uf2conv.py` 与 `CURRENT.UF2` 都用 256）。

**familyID 必须有来源（不许猜）**：族表在 `uf2::FAMILIES`，每一项都带出处
（`raspberrypi/pico-sdk` 的 `src/common/boot_uf2_headers/include/boot/uf2.h`，并与 Microsoft UF2 的
`utils/uf2families.json` 逐值核对）：

| 型号（`--chip`） | familyID | 出处（pico-sdk 的宏） |
| --- | --- | --- |
| `rp2040` | `0xE48BFF56` | `RP2040_FAMILY_ID` |
| `rp2350`（= `rp2350-arm-s`） | `0xE48BFF59` | `RP2350_ARM_S_FAMILY_ID` |
| `rp2350-riscv` | `0xE48BFF5A` | `RP2350_RISCV_FAMILY_ID` |
| `rp2350-arm-ns` | `0xE48BFF5B` | `RP2350_ARM_NS_FAMILY_ID` |

Flash（XIP）基址 `0x10000000` 取自 pico-sdk 两份 `addressmap.h` 的 `XIP_BASE`。规则：

1. **familyID 只能来自显式来源**：`--family <0x…>`（家族号）或 `--chip <RP 型号>`（型号名），
   其次才是清单里**直接依赖**的芯片包的包名（末段比，如 `raspberrypi/rp2040`）；
   **都没有 / 都不认识 ⇒ 点名 `E9320`**（`detail.missing = familyID`，退出码 5），
   **绝不默认 `rp2040`**、也绝不"显式给了个不认识的型号就悄悄退回芯片包"。
   `--family` 与 `--chip` 同时给且不是一家 ⇒ 用法错 `E9309`（不静默二选一）。
2. **符号名与产物**：吃 `.bin`（地址优先 `--addr`，其次芯片包的 `flash_origin`，最后 pico-sdk 的
   `XIP_BASE` —— 报告里 `result.addrSource` 写明是哪一种）、`.elf`（**按程序头的装载地址 LMA**
   取段，由 `zl-link` 的解析给出；**地址连续的两段合并**，于是同一份固件喂 `.bin` 与 `.elf`
   打出的 `.uf2` **逐字节相同**）、以及现成的 `.uf2`（读回来**逐项校验**，家族号与 `--chip`
   不符 ⇒ `E9322` + `reason=family-mismatch`）。别的后缀 ⇒ `E9303`（点名收到的是什么）。
   产物写在与输入**同目录同基名**的 `app.uf2`；`.uf2` 的大小 = `numBlocks × 512`。
3. **Flash 范围检查不跳过，但也不假装查过**：有芯片包（`flash_origin`/`flash_len`）就查，
   越界报 `E9304`；**没有芯片包时 `result.rangeChecked = false`** 并写明"没查"（RP 的正式芯片包
   排在 `docs/15` §6.8 的 **R14**）。
4. **写完读回逐字节对账**：用同一份**按规范独立实现**的读回器（`uf2::parse`）把刚写的文件解开，
   按 `targetAddr` 拼回镜像与输入比对（`result.mismatches` 必须是 0）—— 这条与"编码器对不对"
   是两件事，所以各有一条断言（另有官方 `uf2conv.py` 的第三方交叉验证，见测试）。
5. 能力只有 `flash`：**只有这一步**是这个后端能做的（`verify`/`reset`/`erase`/`regs`…
   问就是 `E9308`，**不静默换个动作**）。`result` 里给 `{uf2, blocks, numBlocks, blockSize,
   payloadSize, bytes, addr, end, family, familyID, familySource, uf2Bytes, mismatches,
   rangeChecked, copyCommand, note}`；`--dry-run` 只打印计划（`result.plan`），**不写文件**。
6. **只产 UF2**：不复制、不复位、不进 BOOTSEL —— 拖进去之后的重新插拔/复位由用户与 ROM 引导完成。
   `result.copyCommand` 给一行 `cp`：有盘时是**真盘符**，没有时是占位符（`result.bootselVolume`）。
   认盘按规范：盘根有 `INFO_UF2.TXT`（大小写两种写法都认）才算 UF2 板子 —— **不按盘符名字猜**。

**未验证（如实标注）**：**「拖进 BOOTSEL 盘真的能烧」未验证：无硬件** ✗ —— 本机没有 Pico /
Pico 2，因此只验到「产出的 `.uf2` 逐字节合规范 + 能被官方 `uf2conv.py` 读回 + 与输入镜像逐字节
相同」；真板上的 BOOTSEL 枚举与写入**没有跑过**。操作步骤与一行命令见包 README。

### 6.6 `debug` 的 GDB 联动（R6）

```console
$ zl probe debug <app.elf> [--probe <包>] [--gdb <命令>] [--gdb-port <整数>] [--dry-run] [--format json|text]
```

把**我们的真机档 ELF**（`zl build … --target <真机档>` 产出的 `app.elf`，带符号）与探针后端接起来。
`debug` 是**外部工具后端专有**的能力：`packages/probe/zhul/{stlink,jlink,dap}` 各有一套
`[probe.capability.debug]` 命令模板；自研 `probe-rs` 后端**不声明**它 ⇒ 点名 `E9308`（不静默换动作）。

模板里的 `{gdb_port}` 是 **GDB server 的监听端口**（与串口后端的 `{port}` 不是一回事）。取值顺序 =
`--gdb-port` > 探针包的 `gdb_port` > 按工具名的具名缺省（`st-util` 4242 / `JLinkGDBServer` 2331 /
`pyocd gdbserver` 3333）；**用的是哪一种写进 `result.gdbPortSource`**，不许静默。`--gdb` 是 **GDB
客户端**命令：`--gdb` > 探针包的 `gdb` > `arm-none-eabi-gdb`。

这条路径真的做三件事（**不许只打印一段"你自己去连"**）：

1. **起**后端的长驻 GDB server（命令由包模板渲染，`{gdb_port}` 换成实际端口）；
2. **等**端口真的被监听（只认端口，不认日志里那句"waiting for connection"）；
3. 用 **GDB 客户端**跑一份命令文件（`result.gdbCommands` 逐行给出，也落盘成 `result.commandFile`）：
   `file <我们的 ELF>` + `target extended-remote 127.0.0.1:<端口>` + `info files` / `info address main`；
   命中标记即 `result.connected = true` / `result.symbolsLoaded = true`。server **留在后台**
   （`result.serverPid` + `result.log`），报告里明说 `kill <pid>` 怎么收尾。

**动手之前的顺序（四种点名报错全在这之前；`error.code` + `detail.kind` + 退出码都稳定）**：

| 顺序 | 检查 | 失败时的点名 |
| --- | --- | --- |
| 1 | 产物（位置参数给了、文件在、后缀是 `.elf`）| `E9303` + `kind=artifact-missing`（退出码 1）；给 `.bin` 时 `detail.want=elf` / `detail.got=bin`，**不拿它顶替符号文件** |
| 2 | GDB server 工具在不在 | `E9301` + `kind=tool-missing`（退出码 3）|
| 3 | GDB 客户端在不在 | `E9301` + `kind=tool-missing`（退出码 3），`detail.tool` 是那个名字 |
| 4 | server 模板能不能渲染（`{port}` 之类）| `E9302` + `kind=template-invalid`（退出码 1）|
| 5 | `127.0.0.1:<端口>` 被别的进程占用 | `E9309` + `kind=usage`（退出码 2）：**不悄悄换端口、不假装连上了**，`detail.port` 是那个端口 |
| 6 | `--dry-run` | 到这一步为止：**不起任何进程**（没有 `serverPid` / `commandFile` / `log`），只把计划写进 `result`（`dryRun=true` / `serverCommand` / `connectCommand` / `gdbCommands`）；**所以没有硬件也能成功**，工具缺失只提示不报错 |
| 7 | 起 server + 等端口 | 起不来或端口一直没人监听 ⇒ `E9321` + `kind=hardware-absent`（退出码 3），`detail` 带 `serverCommand` 与 `log`，note 里贴 server 的原话 |

**text 与 json 同源**：上面每个 `result` 字段在 `--format text` 里都能按 `key=value` 找到
（§3.1 的同源规则同样适用于 `debug`；`--format` 只改输出、不改退出码）。

**可执行断言**：`cargo test -p zl --test gdb_debug`（**7 条**）—— ① json/text 逐项同源（成功与
失败两条路径）；② 拿 `zl build` 出来的**真机档 ELF** 干跑：计划里有**我们的 ELF 路径**
（`file <路径>`）、`target extended-remote 127.0.0.1:<端口>`、server 参数（`st-util -m -p 4242`），
且 `--gdb-port` 能把端口换掉（排除写死 4242）、`--dry-run` 不起进程；③ 四种点名报错各一条
（`E9301` / `E9303` / `E9321` / `E9309`：断言码 + `detail.kind` + 退出码 + **不是 panic** +
"动手之前"没有起过进程）；④ 宿主有 `gdb` 时真连一次读符号，**没有就如实跳过并打印原因**。

**未验证（如实标注）**：**真板**（ST-Link 插在 USB 上）跑一轮 `halt` / `step` / `regs` / `bp`
**未验证：无硬件** —— 本机 `st-info --probe` = `Found 0 stlink programmers`、
`zl probe list --format json` 的 `result.devices = []`（列表里 `zhul/stlink` 的 `present=true`
是**工具在 PATH 里**，不是探针在 USB 上）；宿主也没有 `gdb` / `arm-none-eabi-gdb` / `gdb-multiarch`
⇒「真连 + 读符号」走跳过分支，**不假装连过**。自研 `probe-rs` 后端**按设计不做 `debug`**
（点名 `E9308`），它的 `halt` / `step` / `regs` / `bp` 同样要等硬件到位才能复验（见 §10）。

### 6.7 固件签名（`zl build --sign` / `zl flash --verify-sig`，R11）

**这一层是什么、不是什么（先说清楚，免得被读成别的东西）**：

* **是**：**完整性**（产物改一个字节就必须被拒）+ **版本防回退**（清单版本不许比记录版本旧）。
* **不是**：「不可伪造的发布者身份」。本层走**对称密钥摘要**（`hmac-sha256`，RFC 2104，只用
  本仓库自己的 SHA-256 实现 `crates/zl-pkg/src/sha256.rs`，**不引任何密码学依赖**）：验证方必须
  **持有同一把密钥**才能验 ⇒ 不能只凭公钥验证、也没有不可抵赖性。**真正的非对称签名
  （Ed25519 / 国密 SM2）与目标侧验签（R12 的 bootloader）要不要做、要不要为此引入密码学依赖，
  是产品决策**（见下面「待决策」）—— 本层**不擅自引入新 crate**，只把算法名留成**可插拔的一处
  取值**（清单 `sigAlgorithm` / 签名块 `algorithm`）：不认识的算法**点名**
  （`E9335` 或 `E9332` + `reason=algorithm-unsupported`），**绝不静默退化**。

**产物**（写在产物**旁边**；后缀是**追加**，不改扩展名）：

* `<产物>.manifest.json`（一行 JSON；字段顺序稳定 ⇒ 摘要可复现）：`schemaVersion`（本层 `1`）、
  `artifact`、`imageBytes`、**`imageSha256`**（`sha256-<64 位十六进制>` —— 与 `zl.lock` 同一种
  写法、**同一个实现**）、`sigAlgorithm`、**`signer`**、`target`、**`timestamp`**（Unix 秒，UTC）、
  **`version`**（版本号）。
* `<产物>.sig`（文本；头一行 `ZL-SIG/1`，其余 `key=value` 按字段名字典序）：`algorithm`、
  `keyId`（密钥摘要的前 16 位十六进制，**不泄露密钥**）、`mac`（`HMAC-SHA-256(key, 清单原文)` 的
  64 位十六进制）、`manifestSha256`（清单**原文**的摘要）、`signer`（必须与清单一致）。

**密钥文件**（`.zlkey`；**永不进仓库 / CI / 产线**）：头一行 `ZL-KEY/1`，然后是 `algorithm`、
`signer`、`secret`（≥ 32 字节的十六进制；短了/坏了**点名拒绝**）。本层的验证要同一把密钥，
所以**没有"公钥"可进仓库** —— 换非对称算法之后才会有那一层。

```console
$ zl build <文件.zl> --sign <密钥文件> [--version N]
$ zl flash <产物> --verify-sig [--sig-key <密钥文件>] [--min-version N] [--readback <文件>]
```

1. **签与验是同一份代码**：`crates/zl-pkg/src/fwsign.rs` 是**唯一实现**
   （`sign` / `verify` / `verify_readback` / `check_no_downgrade`），两个 CLI 面只决定
   "签哪个文件、验哪个文件、怎么渲染"。`zl build --sign` **签完立刻用同一个 `verify_image`
   自检**（对不上就报错退出，不留下半成品）。
2. **版本单调**：不写 `--version` 就是「上一次清单 +1」；显式给的版本**比已有清单旧** ⇒
   `E9334` 点名拒绝。**相同版本允许**（重签/重烧同一版不是回退）。
3. **动手之前的顺序**（`zl flash --verify-sig`）：① 能力必须是 `flash`（否则 `E9335`）→
   ② 产物在不在（`E9303`）→ ③ 密钥（`--sig-key` 或环境变量 `ZL_SIGN_KEY`；缺 ⇒ `E9335`）→
   ④ 清单（缺 ⇒ `E9330`；JSON/字段坏 ⇒ `E9331`）→ ⑤ 签名块（缺/坏/与清单不符 ⇒ `E9332` +
   稳定 `reason`）→ ⑥ 镜像摘要（不符 ⇒ **`E9333`**，这条就是「改一个字节必被拒」）→
   ⑦ 版本防回退（`--min-version` 比清单版本高 ⇒ **`E9334`**）。**任何一条不满足都不碰硬件**
   （`steps[]` 为空，后端一步都不跑、也不落任何文件）。
4. **烧完读回**：`--readback <文件>` 提供「读回来的字节」，与清单摘要比对（不符 ⇒ `E9333` +
   `reason=readback-digest-mismatch`）。**没给 `--readback` 时报告如实写
   `readbackChecked = false` + 原因**，绝不假装读过：原因里写明**经探针把真机 Flash 读回来
   再验签这条路径尚未实现**（真板也没有 ⇒ 见下面的未验证）。
5. **报告字段**（`result`，json/text 同源）：`sigVerified` / `sigAlgorithm` / `signer` /
   `keyId` / `version` / `minVersion` / `downgradeChecked` / `imageSha256` / `imageBytes` /
   `manifestSha256` / `manifestPath` / `sigPath` / `readbackChecked` / `readbackMatches` /
   `readbackPath` / `readbackBytes` / `readbackSha256` / `sigNote`（`sigNote` 里逐字写明
   「这一层不是不可伪造的发布者身份」）。步骤名：`verify-signature`（动手前）、
   `verify-readback`（动手后）。
6. `--sig-key` / `--min-version` / `--readback` **离开 `--verify-sig` 没有意义** ⇒ 用法错
   （点名，**不静默忽略**）。

**可执行断言**：`cargo test -p zl --test firmware_sign`（**7 条**：改一字节被拒且不碰后端、
正确产物通过且报告如实、缺清单/缺签名块/清单缺字段/版本回退四种点名、与 `zl_pkg::sha256`
的交叉一致（含 `keyId` 由测试自己从密钥文件算）、json/text 同源（成功与失败两条路径）、
私钥不进仓库的扫描断言、签名的版本单调）+ `cargo test -p zl-pkg fwsign`（**8 条**，含 RFC 4231
的 HMAC-SHA-256 **公开标准向量**）+ 能力矩阵 `tool.firmware-sign`。

**未验证（如实标注）**：①**经探针把真机 Flash 读回来再验签**这条路径**未实现**，
真板也没有 ⇒ 只验到「读回字节从文件来」（`--readback`）这条诚实替身；②`zl build --sign`
产出的固件**由芯片上的 bootloader 验签**（目标侧验签）属 **R12**，**未做**；
③非对称签名（Ed25519 / SM2）**未做**（待决策）。

**待决策（产品；本层只留接口位置，不许擅自拍板）**：

| 问题 | 现状 | 备选 |
| --- | --- | --- |
| 要不要**非对称签名**（Ed25519 / 国密 SM2）？ | 本层是 `hmac-sha256` 对称密钥摘要 | ① 保持对称（验证方持有同一把密钥）② 引一个密码学 crate（Ed25519）③ 自研（不推荐） |
| 要不要**目标侧验签**（R12 在芯片上验）？ | 本层是 **host 侧**校验 | 与 R12 一起决定；F103 的 20 KB SRAM 限制见 `docs/15` §6.4 的边界 |
| 要不要为它**引入新依赖**？ | **没有引入**（只用现成的 `sha256.rs`） | 引入**要先问**（本仓库的硬规矩：离线即可构建） |

### 6.8 ESP32-C3 的 ROM 串口引导（`backend = "serial-bootloader"` + `protocol = "esp-rom"`，R15）

**同一根串口线，两套帧**：`backend` 说的是"字节从哪条线出去"，`protocol` 说的是"线上跑的是哪套
帧格式"。STM32 的系统存储器引导是 ST **AN3155**（命令码＋反码、`ACK/NACK`、**8E1**，§6.4）；
ESP32-C3 的 ROM 下载协议是 **SLIP 帧 ＋ ESP 命令**（`0xC0` 定界 / `0xDB` 转义、**8N1**）。
包用 `probe.toml` 的 `protocol` **显式**声明走哪一套（缺省 `an3155`，向后兼容）——
`zl` 永远不去猜协议（猜错就是"发出去一堆字节然后等超时"，而且可能把别的型号带进错误的模式）。

**实现**：`crates/zl-esp-rom/src/lib.rs`（**每个常量与函数都标了"文件 + 行"**；命令面的每型号校验与会话也在这里 —— `zl` 只查注册表、按标签分发，见 `docs/15` §S56）；
**包**：`packages/probe/zhul/esp32c3-serial`（**内置**，`artifact = "bin"`）；
**每型号事实**：芯片包 `packages/chip/espressif/esp32c3` 的 `[boot.esp-rom]`
（烧写偏移、芯片识别魔数、`chip_id`、走不走内置 USB Serial/JTAG）；**板级 Flash 容量**：
板级包的 `[flash] len`（见 [`packages.md`](/packages/standard) §3）。

**协议事实的出处**（`ref = espressif/esptool` tag **v4.8.1**，commit
`8567885ff1e8549439e55a188a3ee3cbdf1d495b`；**入库副本** `vendor/esptool-*.py`，
URL + ref + SHA-256 记在 `packages/probe/zhul/esp32c3-serial/SOURCE`；行号指入库副本）：

| 帧 / 规则 | 字节 | 出处 |
| --- | --- | --- |
| SLIP 定界 / 转义 | `0xC0` / `0xDB 0xDC` / `0xDB 0xDD`（**先转 `0xDB` 再转 `0xC0`**） | `loader.py:414-421`、`:1596-1610` |
| 命令帧 | `<BBHI>` `00 op len(data) chk` ＋ data（**`chk` 是 4 字节小端**，校验和初值 `0xEF` 逐字节 XOR） | `loader.py:481`、`:265`、`:436-441` |
| 应答帧 | `<BBHI>` `resp`(==1) `op_ret` `len_ret` `val` ＋ data；状态字 2 字节在尾部 | `loader.py:492-499`、`:284`、`:511-520` |
| `SYNC` | `08` ＋ `07 07 12 20` ＋ `0x55`×32（校验和 0），随后读 7 个空命令应答；**应答没有状态字** | `loader.py:223`、`:538-549` |
| `SPI_ATTACH` | `0D` ＋ `<I` value ＋ `is_legacy`(1) ＋ 3×`0`（ROM 模式 8 字节）| `loader.py:229`、`:1253-1266`；`__init__.py:885-890` |
| `READ_REG` / `WRITE_REG` | `0A` `<I` addr ／ `09` `<IIII` addr,value,mask,delay_us | `loader.py:224-225`、`:799-822` |
| `GET_SECURITY_INFO` | `14`（无载荷）→ `<IBBBBBBBBII`：flags, flash_crypt_cnt, 7×key_purposes, chip_id, api_version | `loader.py:238`、`:993-1004` |
| `FLASH_BEGIN` | `02` ＋ `<IIII` erase_size, num_blocks, **`0x400`**, offset ＋（C3 支持加密烧写 ⇒ 再 4 字节 `0`） | `loader.py:217`、`:894-922`；`targets/esp32c3.py` |
| `FLASH_DATA` | `03` ＋ `<IIII` len, seq, 0, 0 ＋ data（chk = 数据 XOR）；**每块写满 `0x400`，末块补 `0xFF`** | `loader.py:218`、`:923-942`；`cmds.py:651-657` |
| `FLASH_END` | `04` ＋ `<I` `int(not reboot)` | `loader.py:219`、`:970-974` |
| `READ_FLASH_SLOW` | `0E` ＋ `<II` offset, block_len；**每块 ≤64 字节**（应答带 4 字节尾部，状态字取末 2 字节） | `loader.py:230`；`targets/esp32.py:392-424` |
| 4 字节对齐 / 4096 对齐前缀 | `pad_to(image,4)`（`0xFF`）／地址下对齐 + 前置 `0xFF` | `cmds.py:582`、`:587-591`；`util.py:52-57` |
| 进下载模式（USB Serial/JTAG） | `RTS=0,DTR=0`→100 ms→`DTR=1`→`RTS=0`→100 ms→`RTS=1`,`DTR=0`,`RTS=1`→100 ms→`DTR=0`,`RTS=0` | `reset.py:110-131` |
| 硬复位（跑应用） | `RTS=1`（EN→LOW）→100 ms→`RTS=0` | `reset.py:133-152` |
| 连接重试（有界） | 复位后最多 **5** 次 sync（每次先 flush、间隔 50 ms），整轮最多 **7** 次 | `loader.py:590-641`、`:98` |

**两条"实测才敢写"的事实**（本仓库在真板上一米一米量出来的，与 esptool 的**命名**相反或不清楚，
所以写在这里而不是当默认行为）：

1. **`SPI_ATTACH 0x0D` 不是可选项**：`--no-stub`（我们就是纯 ROM）路径必须先发它
   （`__init__.py:885-890`："ROM loader doesn't enable flash unless we explicitly do it"）。
   实测：**不发它，`FLASH_BEGIN 0x02` 与 `READ_FLASH_SLOW 0x0E` 都不应答**（不是报错，是沉默），
   而且芯片要重新进一次下载模式才恢复。报告里 `result.spiAttach` 写明这条命令发过。
2. **`FLASH_END` 的取值与"留在下载模式"的关系**：实测本机 ESP32-C3 上
   参数 **`0` = 留在下载模式**、**`1` = 离开下载模式去跑用户代码**；但**只要真的擦了/写了 Flash**
   （4 KiB 与 131120 B 各测一次），芯片都会离开下载模式（线上能看到 ROM 打印 `user code done`
   与随后的 panic 转储）。因此 `flash` 的读回对账**不指望同一次会话**：
   写完 → **重新进一次下载模式**（`Rom::connect` 的复位序列 + `SPI_ATTACH`）→ `READ_FLASH_SLOW`
   读回逐字节比对；报告里 `result.flashEndArg` / `flashEndNote` / `readbackReenterDownloadMode`
   把这两件事都写明白（要跑用户代码是 `reset` 能力，用的是 `FLASH_BEGIN size=0` ＋ `FLASH_END`
   参数 `1` —— 与 esptool 的 `run` 同一套帧，见 `cmds.py:735`）。

**动手之前的顺序**（与本仓库另两个后端同一条规矩，一条都不能少）：
① `--port`（缺 ⇒ 用法错 `E9309`）→ ② 芯片包的 `[boot.esp-rom]`（缺 ⇒ `E9320` +
`detail.missing = boot.esp-rom` / `chip-package`）→ ③ **板级包** `[flash] len`
（缺 ⇒ `E9304`，**不跳过范围检查、不拿芯片包的映射窗口当器件容量**）→ ④ `--baud`
（1200..921600；ROM 会自适配，`loader.py:257-258`）→ ⑤ 产物存在、是 `.bin`、
**且是给这颗芯片的 ESP 应用镜像**（首字节 `0xE9` ＋ 偏移 12 的 `chip_id` 与芯片包声明一致，
否则 `E9303`）→ ⑥ Flash 范围（对齐后的写入区间整个落在 `[flash] len` 里，否则 `E9304`）
→ ⑦ `--dry-run` 到此为止（**连串口都不打开**）→ ⑧ 才开串口（打不开 ⇒ `E9321`）。

**启动链与烧写偏移（2026-10-17 补，见 `spec/packages.md` §4.5.1）**：芯片包声明了
`[boot.esp-rom]` 的 `bootloader_offset` / `partition_table_offset` 时，第 ⑤ 步多一道**形状判定**
（纯字节，不看文件名，`zl_link::boot_chain::classify_flash_image`）：

| 产物形状 | 判据 | 动作 |
| --- | --- | --- |
| **合并镜像**（引导 + 分区表 + 应用）| 偏移 0 是 ESP 镜像头、`partition_table_offset` 处是 `0x50AA` 分区表、表里 `factory` app 条目的偏移处又是 ESP 镜像头 | 从 **`bootloader_offset`（= 0）** 烧（`result.imageShape = "boot-chain"`、`result.bootloaderOffset`、`result.appOffset`），并**顺手核分区表的 MD5**（不符 ⇒ `E9303`：二级引导的 `esp_partition_table_verify()` 会拒它）|
| **裸应用镜像** | 偏移 0 是 ESP 镜像头且 `chip_id` 对，但 `partition_table_offset` 处没有分区表 | **点名拒绝**（`E9303` + `detail.want = "boot-chain"`）：ROM 上电去的是偏移 `bootloader_offset`（那里要二级引导），烧到 `app_offset` 也跑不起来；note 里给修法（`zl build --boot-chain`）|

`--addr` 显式给了就按它烧（合并镜像默认取 `bootloader_offset`）。裸应用镜像**不再静默烧**：
这正是"能烧但跑不了"的来源（真板实测 `Illegal instruction` + `PC = 0`）。

**能力**：`flash`（擦写 + 读回对账）、`verify`（只读回逐字节比对）、`reset`（跑用户代码 + 硬复位）；
`read`（`--addr` + `--len`，用 `READ_FLASH_SLOW 0x0E` 把 Flash 的字节 dump 出来，`result.bytes`
是十六进制）**由 `zhul/esp32c6-serial` 声明**（换分区表之前先备份 `0x8000` 那一格就靠它；
C3 的探针包没声明它，问就是 `E9308`）。
**没有** `erase`（ROM 的整片擦除是**厂商 stub 专属**：`ESP_ERASE_FLASH = 0xD0` 在
`loader.py:240-241` 的 "Some commands supported by stub only" 段里，`erase_flash` 还带
`@stub_function_only`；我们不链 stub ⇒ 不声明）、也没有 `write`/`halt`/`run`/`step`/`regs`/
`bp`/`debug`（ROM 下载协议没有调试通道；`write` 只写 RAM，而 Flash 的写路径是 `flash`）——
问就是 `E9308`，**不静默换动作**。

#### `--partition-table <bin|auto>`：连分区表一起烧（2026-10-21 补）

**为什么需要**：ESP 的 `factory` 分区在出厂表里往往只有 1 MiB（本机这块 C6 板的出厂表：
`nvs 0x9000/0x6000`、`phy_init 0xF000/0x1000`、`factory 0x10000/0x100000`），而带蓝牙的镜像
已经 1037840 B —— 再往上加协议栈（Thread / Zigbee）就装不下。要换表，就得有人会写 `0x8000`。

| 取值 | 含义 |
| --- | --- |
| 不给（缺省） | **不碰 `0x8000`**：出厂表原样保留，行为与加这个参数之前逐字节相同（报告里 `result.partitionTable = "untouched…"`）|
| `auto` | 按**芯片包的** `[boot.idf.partition.*]` 现场打包（字段与 IDF 的 `partitions_*.csv` 一一对应：label / type / subtype / offset / size），打包器是 `zl_esp_image::boot_chain::pack_partition_table`（与官方 `gen_esp32part.py` **逐字节相同**，有单元测试钉住 SHA-256）|
| `<路径>` | 读一个 `partition-table.bin`，**独立解析**它（每条魔数 `0x50AA`、`EB EB` 条目的 MD5、`0xFFFF` 结束标记 —— 与引导的 `esp_partition_table_verify()` 同一套判据）|

**动手之前的交叉核对（任一条不满足就拒绝，绝不先烧了再说）**：

1. 芯片包必须有 `[boot.idf]`（表的偏移 / 占多大是**芯片事实**）；
2. 表 ≤ `partition_table_flash_size`（C6 = 一个擦除扇区 `0x1000`）；`0xC00` 之后只能是擦除态 `0xFF`
   （整扇区的 dump 允许 —— 备份/恢复走的就是这条路）；
3. 表里那条 `type = "app"` 的偏移必须等于 `[boot.esp-rom] app_offset`（**烧写偏移与分区表必须
   同一个数**，否则烧完引导去别处找应用）；
4. app 分区要装得下这次要烧的产物（装不下 ⇒ `E9304`，note 里写"把 size 放大到多少"）。

**烧的顺序与读回**：`分区表 @0x8000` → 读回对账（`partitionTableReadbackChecked`）→
**另起一次下载会话** → 应用 → 读回对账。第二步那一次"另起会话"是**真板实测逼出来的**：
同一个会话里先写表、再 `READ_FLASH_SLOW` 读回、紧接着发第二个 `FLASH_BEGIN`（写应用），
ROM 会回 **`status = 0xFF 0xFF`**（`E9322` / `detail.reason = status`）；复位重进一次就正常。

**报告**：`partitionTableSource` / `partitionTableOffset` / `partitionTableBytes` /
`partitionTableSha256` / `partitionTableMd5` / `partitionTableEntries`（每条一行）/
`partitionTableWritten` / `partitionTableReadbackChecked` / `partitionTableMismatches`
（必须为 0）/ `partitionTableWriteOffset`；`--dry-run` 的计划里也会写清这两步。

**报告**：`result.protocol = "esp-rom"`、`port`、`baud`、`frame = "8N1"`、`resetSequence`、
`resetSteps`、`chipMagic`、`chipId`、`apiVersion`、`uartNo`、`usbJtagSerial`、`spiAttach`、
`watchdogsDisabled`（`UARTDEV_BUF_NO == 3` 时才写寄存器，否则如实写 `false` + 原因）、
`written`/`blocks`/`padded4`/`alignPrefix`/`flashEndArg`、**`frames`**（线上每一个字节，长帧显式截断）、
`sentBytes`/`receivedBytes`/**`rawResponse`**（收到的原始字节，允许离线复核）、
`readbackChecked`/`mismatches`（`flash` 与 `verify` 都必须为 0）。

**可执行断言**：`cargo test -p zl --test esp32c3_serial`（**16 条**：多两条 —— 裸应用镜像被点名拒绝、合并镜像的分区表 MD5 坏掉也拒；成功路径的夹具改成**合并镜像**：dry-run 不开串口且计划里逐帧写清、
json/text 同源（成功 + 失败）、四种点名 `E9309`/`E9321`/`E9320`/`E9304` 与产物三条 `E9303`、
`E9308`（探针没声明的能力）、`--baud` 超范围、`probe list` 里的能力矩阵、**`PATH` 清空也得照跑**（本后端零 host 工具依赖 ⇒ 这条路径上**没有** `E9301` 可点名），外加**两条真端口只读**：
识别到 ESP32-C3（魔数 `0x1B31506F` / `chip_id = 5` / `UARTDEV_BUF_NO = 3`）并把**原始响应字节**打出来、
`reset` 之后 `SYNC` 不通 ⇒ 芯片真的离开了下载模式）+ `cargo test -p zl-probe`（**57 条**，其中
`esp_rom` 的 9 条是协议层：SLIP 固定向量（含 `0xC0`/`0xDB` 转义）、命令帧逐字节（`SYNC` /
`FLASH_BEGIN` 的 `<IIII`＋加密占位 / `FLASH_DATA` 的校验和）、`prepare_write` 的两条对齐规则、
镜像头 `chip_id`、假串口下的 `connect()` 失败（`E9322` + `reason = download-mode`、**有界重试 =
35 次 SYNC 且 2 秒内返回**）、超时点名、`SYNC` 的应答与 7 个 tail 包、`identify` 的两条
`reason = chip-id`）。

**真板实测（本机插着合宙 CORE ESP32-C3，`/dev/tty.usbmodem3101`，2026-10-17）**：
「进下载模式 ✓（第 1 轮复位后 SYNC 成功）只读识别 ✓（魔数 `0x1B31506F`、`chip_id = 5`、
`api_version = 3`、`uart_no = 3` = 内置 USB Serial/JTAG）**真烧一次 ✓**（`app.espimage.bin`
131120 B → 129 块 × `0x400`，`written = 131120`）**读回逐字节对账 ✓**（`mismatches = 0`）」。
逐字输出与退出码记在 `../docs/15-待办与验收计划.md` §6.8 的 R15 行。

**未验证（如实标注）**：**"烧完复位真的跑起我们的 app" 未验证** ✗ —— 我们的应用镜像**缺引导链**
（[`packages.md`](/packages/standard) §4.5 的三层表：镜像格式 ✅ / 烧写偏移 ✅ / 板上启动 ❌）；
实测 `reset` 之后芯片确实离开下载模式去执行 Flash 里的代码，但看到的是
`Guru Meditation Error ... (Illegal instruction)` 与寄存器转储（PC = 0）—— 这与"没有二级引导
把我们的段装进 IROM/DRAM"是一致的。**加密烧写 / Secure Download Mode / 厂商 stub / 压缩传输
（`FLASH_DEFL_*`）**都**没做**，用到就由 ROM 的状态字或 `0x05` 点名。


### 6.9 WCH 的 ISP 串口下载（`backend = "serial-bootloader"` + `protocol = "wch-isp"`）

**同一根串口线，第三套帧**：`backend` 说的是"字节从哪条线出去"，`protocol` 说的是"线上跑的是
哪套帧格式"。STM32 是 ST **AN3155**（§6.4），ESP32-C3 是 **SLIP 帧＋ESP 命令**（§6.8），
WCH 的 CH59x 是 **`57 AB` 请求帧 / `55 AA` 应答帧 ＋ `0xA1`..`0xC5` 命令码**（**8N1，115200**）。
包用 `probe.toml` 的 `protocol` **显式**声明走哪一套（缺省仍是 `an3155`）——
`zl` 永远不去猜协议（猜错就是"发出去一堆字节然后等超时"，而且可能把芯片带进错误的模式）。

**实现**：`crates/zl-wch-isp/src/lib.rs`（**每个常量与函数都标了"文件 + 行"**；命令面的每型号校验与会话也在这里，见 `docs/15` §S56）；
**包**：`packages/probe/zhul/wch-isp`（**内置**，`artifact = "bin"`）；
**每型号事实**：芯片包 `packages/chip/wch/ch592f` 的 `[boot.wch-isp]`
（`device_type` / `chip_id` / 进下载模式的引脚 / 串口引脚）；拿不到 ⇒ `E9320` +
`detail.missing = boot.wch-isp` 或 `chip-package`，**绝不套用别的型号**
（CH591 是 `chip_id 0x91`、CH592 是 `0x92` —— 混了就是烧错芯片）。

**协议事实的出处**（`ref = ch32-rs/wchisp` 的 `nightly` / `main`，commit
`553327eeeea9fdc30414f1e5c74d1ff14b228a26`；**入库副本** `vendor/wchisp-*.rs` /
`vendor/wchisp-devices-0x22-CH59x.yaml`，URL + ref + SHA-256 记在
`packages/probe/zhul/wch-isp/SOURCE`；行号指入库副本）：

| 帧 / 规则 | 字节 | 出处 |
| --- | --- | --- |
| 请求帧 | `57 AB` ＋ `cmd` ＋ `len`(u16 LE) ＋ data ＋ checksum | `wchisp-transport-serial.rs:110-120` |
| 应答帧 | `55 AA` ＋ `cmd` ＋ `00` ＋ `len`(u16 LE) ＋ data ＋ checksum | `wchisp-transport-serial.rs:122-162` |
| 校验和 | **从 `cmd` 起、到 data 末字节止**逐字节相加（u8 回绕），不含 `57 AB` / `55 AA` | `wchisp-transport-serial.rs:115`、`:157`；`cokpoweehu-wch-isp-wch_if_uart.c:80-81`、`:121-122` |
| `IDENTIFY` | `0xA1`；data = `device_id` ＋ `device_type` ＋ `"MCU ISP & WCH.CN"`（`len = 0x12`）；应答 `data[0]` = 真 `chip_id`、`data[1]` = 真 `device_type` | `wchisp-protocol.rs:147-158`、`wchisp-flashing.rs:26-34`；`ch55xtool-usb.c:33` |
| `READ_CONFIG` | `0xA7`；data = 掩码 u16 LE；应答 `data[0..2]` = **回显的掩码**、配置字从 `data[2]` 起（**BTVER** 在配置 +12、**UID** 在 +16） | `wchisp-protocol.rs:205-208`、`wchisp-flashing.rs:48-63`；`cokpoweehu-wch-isp-main.c:111-137` |
| `ISP_KEY` | `0xA3`；data = 密钥种子（**30 字节全零**）；应答 `data[0]` = 密钥校验和 | `wchisp-protocol.rs:160-167`、`wchisp-flashing.rs:209-216` |
| **XOR 密钥** | `s = Σ UID[0..8]`（u8 回绕）⇒ `key = [s; 8]`、`key[7] += chip_id` | `wchisp-flashing.rs:535-544`；`cokpoweehu-wch-isp-main.c:146-166` |
| `ERASE` | `0xA4`；data = **扇区数 u32 LE**（扇区 = **1024 B**，下限 **8**）；应答 `data[0..2]` 必须都是 `0` | `wchisp-protocol.rs:171-175`、`wchisp-constants.rs:4`、`wchisp-device.rs:223-229` |
| `PROGRAM` / `VERIFY` | `0xA5` / `0xA6`；`len = 5 + n`，data = 地址 u32 LE ＋ **padding(1)** ＋ n 字节（**逐字节 XOR 密钥**）；应答 `data[0..2]` 必须都是 `0`（**VERIFY 的比对在芯片里做**） | `wchisp-protocol.rs:176-204`、`wchisp-flashing.rs:423-454` |
| 分块 | 每块 **56 B**（8 的倍数）；末块补齐到 8 的倍数（补 `0xFF` = 擦除态；**推断**，见下） | `wchisp-flashing.rs:218`；`cokpoweehu-wch-isp-main.c:203-207` |
| 收尾写 | 写完**再发一次空数据的 `PROGRAM`** | `wchisp-flashing.rs:227-228` |
| `ISP_END` | `0xA2`；data = `reason`；`1` = 复位并跑用户程序 | `wchisp-protocol.rs:159`、`wchisp-flashing.rs:197-204`；`ch55xtool-usb.c:40-41` |
| `DATA_READ` | `0xAB`；data = 地址 u32 LE ＋ 长度 u16 LE（**一次 ≤ `0x3A` = 58 B**）；应答 `data[2..]` = 读到的字节。**读的是 DataFlash** | `wchisp-protocol.rs:217-225`、`wchisp-flashing.rs:381-421` |
| `SET_BAUD` | `0xC5`；data = 波特率 u32 LE；应答 `data[0] == 0xFE` ⇒ 该芯片不支持自定义波特率 | `wchisp-protocol.rs:264-276`、`wchisp-transport-serial.rs:90-104` |
| 进下载模式 | **PB22 接地（评估板 = 按住 DOWNLOAD）→ 上电/复位 → 松开**；串口下载 = **UART1 `PA9(TX)`/`PA8(RX)`** | WCH 官方《CH592EVT Evaluation Board Manual》§4（入库 `vendor/CH592EVT_Evaluation_Board_Manual.pdf`）；芯片包 `[boot.wch-isp]` |

**交叉核对（不是只看一份实现）**：入库的还有两份**独立**实现 ——
`COKPOWEHEU/wch-isp`（C，commit `5355fbde…` 的 `main.c` / `wch_if_uart.c`）与
`eddy/ch55x` 的 `CH55xtool/usb.c`（commit `5186c6a3…`）。上表每一行在 `SOURCE` §1.1 里都有
"三处是否一致"的逐条对照（帧前缀、校验和范围、`IDENTIFY` 载荷与应答、`READ_CONFIG` 的回显掩码、
`PROGRAM`/`VERIFY` 的 `len = 5 + n` 与 XOR 规则、`ISP_END` 的 reason）。

**能力**：`flash`（`ISP_KEY` → `ERASE` → 逐块 `PROGRAM` → 收尾空写 → 芯片内 `VERIFY`）、
`verify`（只核不写）、`reset`（`ISP_END reason=1`）、`read`（`DATA_READ`，**只读 DataFlash**）、
`erase`（整片 CodeFlash；**按范围擦做不到** —— 协议里没有"从哪个扇区开始"⇒ `E9320` +
`detail.missing = range-erase`）。**没有** `halt`/`run`/`step`/`regs`/`bp`/`debug`/`write`
（ISP 下载协议没有调试通道，也没有任意写内存的命令）—— 问就是 `E9308`，**不静默换动作**。

**动手之前的顺序**（与本仓库另两个串口后端同一条规矩）：
① `--port`（缺 ⇒ 用法错 `E9309`）→ ② `--baud`（**只跑 115200**；别的取值 ⇒ `E9320` +
`detail.missing = set-baud-reopen`，`SET_BAUD` 的帧有断言但"切完重开串口"未验证，
**不静默假装切了**）→ ③ 芯片包的 `[boot.wch-isp]`（缺 ⇒ `E9320`）→ ④ Flash 范围
（`E9304`，**不跳过**）→ ⑤ 产物存在、是 `.bin`（`E9303`）→ ⑥ `--dry-run` 到此为止
（**连串口都不打开**）→ ⑦ 才开串口（打不开 ⇒ `E9321` + `hardware-absent`，退出码 3）。

**报告**：`result.protocol = "wch-isp"`、`port`、`baud`、`frame = "8N1"`、
`deviceType`/`expectedChipId`/`variant`/`downloadPin`/`resetPin`/`txPin`/`rxPin`/`activation`、
`chipId`、`chipUid`、`bootloaderVersion`、`configWords`、`xorKey`/`xorKeyChecksum`（与
`xorKeyChecksumExpected` 必须相同，否则点名拒绝）、`eraseSectors`/`minEraseSectors`、
`written`/`artifactBytes`/`chunks`/`padded`/`programChunk`/`finalEmptyWrite`、
`verifyMethod`/`readbackChecked`（**必须如实为 `false`**）/`mismatches`、
**`frames`**（线上每一个字节，长帧显式截断）、`sentBytes`/`receivedBytes`/**`rawResponse`**
（收到的原始字节，允许离线复核）。

**可执行断言**：`cargo test -p zl-probe wch_isp`（**17 条**：`IDENTIFY` 的固定向量
`57 AB A1 12 00 00 00 4D 43 55 20 49 53 50 20 26 20 57 43 48 2E 43 4E AB`、`READ_CONFIG` /
`ERASE` / `ISP_END` / `PROGRAM` / `VERIFY` / `DATA_READ` / `SET_BAUD` 的逐字节向量（**按文档
手算**，注释里写出每个校验和的加法）、应答解析的四种坏帧、XOR 密钥 `24×7 B6` 与校验和 `0xB2`、
分块的补齐规则、假串口下的 `reason = download-mode`（**有界重试 = 4 轮 × 2 次**且 2 秒内返回）、
`timeout` / `unexpected-byte` / `nack` / `length`）+ `cargo test -p zl --test ch592f_serial`
（**16 条**：dry-run 逐帧计划且不开串口、json/text 同源（成功 + 失败）、
`E9309`/`E9321`/`E9320`×3/`E9303`/`E9304`/`E9308` 各一条且断言不是 panic、
**`PATH=""` 下 dry-run 仍成功**（⇒ 这条路径上**没有** `E9301` 可点名）、`probe list` 的能力矩阵、
真端口只读握手在没给 `ZL_CH592_PORT` 时**跳过并打印原因**）。

**未验证（如实标注）**：① **真板** —— 本机没有 CH592F 板子，`PB22 接地进 BootLoader`、
串口握手、真烧一个镜像、读回**全都没有在真机上跑过**（只读握手那条测试给了
`ZL_CH592_PORT` 就能跑）；② **CodeFlash 读不回来** —— 这套协议里唯一的读命令 `DATA_READ`
读的是 **DataFlash**，**没有**读 CodeFlash 的命令 ⇒ `verify` 走**芯片内部比对**
（`verifyMethod = "wch-isp-chip-verify"`、`readbackChecked = false`），
**不是**"读回逐字节对账"；③ 末块 **8 字节对齐**是三个实现一致暗示的**推断**（厂商文档没有
这句话），补了几字节在 `padded` 里可见；④ `SET_BAUD` 的"切完重开串口"路径未验证；
⑤ **内置 USB 下载未做**（WCH 自有 vendor USB 设备，VID `0x4348`/`0x1A86` + PID `0x55E0`，
要引 libusb 一类的新依赖）⇒ 问到就点名 `E9320` + `detail.missing = "usb-isp"`。

### 6.10 GD32VF103 的串口引导（`backend = "serial-bootloader"` + `protocol = "an3155"`）

**包**：`packages/probe/zhul/gd32vf103-usart`（**内置**，`artifact = "bin"`，`protocol = "an3155"`）；
**实现：一行没改** —— 复用 §6.4 的 `crates/zl-probe-core/src/serial_bootloader.rs`。
这一节存在的理由是"**配置优先、内核零厂商**"：同一个芯片厂商之外的新型号，只要帧同构，
新增成本就是**一个探针包 + 芯片包里的一段 `[boot.uart]`**，代码里不出现型号名。

**为什么敢复用（逐条对着 GD 的原文比）**：GD 的 USART ISP 与 ST AN3155 在**帧这一层**同构 ——

| 帧/规则 | GD 的原文（出处） | AN3155（§6.4） | 同/异 |
| --- | --- | --- | --- |
| 同步帧 | 发 `0x7F`，收 `0x79` 即成功，最多重试 10 次（AN027 Table 3-4 p.9-10） | `7F` → `79`（§1 p.5） | 同 |
| 应答 | `ACK=0x79`、`NACK=0x1F`、表里没有的命令回 NACK（AN228 §3 p.7） | §Protection p.8 | 同 |
| 命令码 | 命令码 + 它的反码（`0xFF - code`；AN027 Table 3-6 p.11、Table 3-7 p.12） | §Protection 第 2 条 p.8 | 同 |
| 校验和 | 逐字节 XOR、整体为 `0x00`；单字节再补反码（AN228 §3 p.7） | §Protection 第 1 条 p.8 | 同 |
| `Get` | `00 FF` → ACK → `N`(长度-1) → 版本 → 命令码… → ACK（AN228 §4 p.8-10） | §3.1 p.9-10 | 同（**命令表不同**） |
| `Get ID`/`Get Version` | AN228 的示例表里没有（p.10 的 10 条）；**但这颗实测有**（13 条命令，见下） | 有（p.14 / p.12） | 文档没保证、实测有 ⇒ 规则 §6.4 第 10 条（按声明发） |
| `Read Memory` | `11 EE` → ACK → 地址 + 校验 → ACK → `N` + 反码 → ACK → 数据（AN228 §5 p.11-13） | §3.4 p.15-17 | 同 |
| 写块 | `31 CE` → ACK → 地址 + 校验 → ACK → `N`(≤255) + 数据 + 校验（AN027 Table 3-7 p.12；AN228 §7 p.17） | §3.6 p.20-21 | 同（GD 也要求 4 字节对齐：AN027 Table 3-8 p.13） |
| 擦除 | `44 BB`：特殊擦除 `FF Fx`（`F` = 整片）或按页擦 `N-1` + 页号（AN228 §8 p.20-22；AN027 Table 3-6 p.11） | `44 BB`：`FF FF 00` 整片 / 页号表（§3.8 p.26-28） | 同（表格里**只有 `0x44`**，没有 `0x43`） |
| 跳转 | `21 DE` + 地址 + 校验（AN228 §6 p.14） | `Go`（§3.5 p.18） | 同 |
| 收尾 | **BOOT0 拉低 + 复位**（AN027 §3.3 第 5 步 p.13） | `Go` | **异**（我们的 `reset` 走 `Go`，NACK 就按 AN027 的做法） |

**每型号事实在芯片包 `gigadevice/gd32vf103cbt6` 的 `[boot.uart]`**（不在探针包里 ——
`run_serial` 只从芯片包读这些字段，写在探针包里就是没人读的配置）：

| 字段 | 值 | 出处 |
| --- | --- | --- |
| `peripheral` / `rx_pin` / `tx_pin` | `USART0` / `PA10` / `PA9` | UM Rev1.5 §1.4 p.29（引导可由 USART0 的 PA9/PA10 激活）；Datasheet §2.6.3 Table 2-6 印刷 p.30（PA9=TX 第 30 脚、PA10=RX 第 31 脚） |
| `activation` | `BOOT0=1, BOOT1=0`（复位后 **CK_SYS 第 4 个上升沿**采样） | UM Rev1.5 §1.4 Table 1-3 p.29 |
| `frame` | `8E1` | GD 的 USART ISP 官方例程：偶校验 + 含校验位的 9 位字长（AN027 Table 3-1 p.7）—— **是 AN027 的做法，不是这颗的手册原话** |
| `id` | **不写**（不校验） | 厂商没有公开这颗的 ISP PID；UM p.45 的 `FMC_PID` 是 Product reserved ID code register、复位值写 `0xXXXX XXXX`，**不是** ISP 的 PID |
| `baud_min` / `baud_max` | **不写** | 厂商没有公开范围；AN027 的例程用 **57600**（一个做法，不是范围表）⇒ `--baud` 缺省 115200，**115200 沉默就先试 `--baud 57600`** |

**本机实测（2026-10-19，全链跑通）**：BOOT0 拉高 + RST 之后，原始字节 ——
`7F → 79`（同步）、`00 FF → 79 0D 30 00 01 02 11 21 31 43 44 63 73 82 92 06 79`
（版本 `0x30`、**13 条命令**：`0x01`/`0x02`/`0x43`/`0x44` 都在）、`02 FD → 79 01 04 10 79`
（**PID `0x0410`**）、`01 FE → 79 30 00 00 79`。`zl probe flash`（2436 B，`eraseCommand =
extended-erase`，`sentBytes 2539`）→ `zl probe verify` **`mismatches = 0`** → `zl probe reset`
（`go 0x08000000`），之后 `0x7F`/`00 FF` **不再应答** ⇒ 芯片已离开引导、在执行 Flash 里的代码。

**实测到一条手册里没有的行为**：`0x7F` 在**一次复位周期里只认第一次** —— 已同步后 `7F` 回
`NACK`，或把单个 `7F` 当命令码存着等反码（静默；再发一个 `7F` 就回 `NACK`，之后 `00 FF` 正常）。
实现按 §6.4 规则 11 处理（NACK/超时都判"已同步"，超时后补发一个 `7F` 冲半帧）⇒ `zl` 的
flash / verify / reset **每次调用都能用**，不必每次重新按 BOOT+RST。

**未验证（如实标注）**：**板上 LED 是否真的在闪**（我们的 `blink` 每 100 ms 翻转 PA1）——
没有人眼确认，所以只写到"CPU 已离开引导、在执行 Flash 里的代码"，**不写"看到灯闪"**；
13 条命令表与"`0x7F` 只认一次"**只有实测支撑、没有手册原文**（厂商没公开这颗的 USART ISP
逐帧文档）；按页擦除未实现（`erase --addr/--len` ⇒ `E9320`）。
自查脚本 `tools/gd32vf103-enter-boot.py`（只握手 + 只读识别）；真板用例在
`crates/zl/tests/gd32vf103_serial.rs`，**没设 `ZL_GD32VF103_PORT` 就跳过并打印原因**。

### 6.11 STC8H 板载 USB-ISP（`backend = "usb-hid"` + `protocol = "stc-usb"`）

**第五套帧，但走 USB HID 不是串口**：STC8H8K64U 的 bootloader 在芯片里枚举成 HID 设备
`USB-ISP`（`34BF:1001`，接口类 `0x03`，端点 `0x84 IN` / `0x04 OUT`，各 **64 B**，`bInterval=1`），
所以 `backend` 单列一个 `usb-hid`（「字节从 USB 报告出去」），而 `protocol` 仍然说明「线上跑哪套帧」。

**实现**：`crates/zl-stc-usb/src/`（`lib.rs` 帧与命令、`iohid.rs` macOS IOKit、`hex.rs` Intel HEX、
`run.rs` 会话）；**包**：`packages/probe/zhul/stc-usb-isp`（内置，`artifact = "hex"`，
`capabilities = ["flash", "verify", "reset"]`，`SOURCE` 里记 MIT 署名与逐条事实）。

**协议出处**：`stc8usb.py` v0.2（**Stefan Wagner / wagiminator，MIT**，commit
`f72f516c37895aad7adcd208f30416ef45e7a214`，文件 SHA-256 `3490bc64…`；原文件与 MIT 许可证都入库在
`packages/probe/zhul/stc-usb-isp/vendor/`）。STC 官方只公开了 VID `0x34BF`（手册 §24.3 PDF p.930），
**PID 与主机侧帧格式官方没有公开** —— 这是社区逆向，如实标注。

| 帧 / 规则 | 字节 | 出处（`stc8usb.py` 的函数） |
| --- | --- | --- |
| 包络 | `46 B9` ＋ code(1) ＋ size(2 **大端** = data + 6) ＋ data ＋ parity(2 大端) ＋ `16` | `transmit()` |
| 方向 | 主机→芯片 `6A`；芯片→主机 `68` | `STC_TX_CODE` / `STC_RX_CODE` |
| parity | `code + size_hi + size_lo + Σdata`（u16 回绕） | `transmit()` |
| HID | 64 B 报告，短帧补 `00`；大帧跨多个报告（设备按 `size` 重组） | `paddata(block, STC_HID_SIZE, 0)` |
| `INIT 0x00` | data = `00`；应答载荷 54 B：`[1..5]` FOSC、`[17]` 版本、`[18]` 字母、`[20..22]` 芯片 ID、`[9..12] + [15..17]` 选项快照 | `connect()` |
| `BAUD_SET 0x01` / `BAUD_CHECK 0x05` | `01 00 00 00 00 00 00 80` / `05 00 00 5A A5` | `connect()`（真机实测：省掉它们 `ERASE` 无应答，见下） |
| `ERASE 0x03` | `03 00 00 5A A5`；应答 `data[0] == 03` | `erase()` |
| `WRITE 0x32` / `WRITE_CONT 0x02` | `32 / 02` ＋ 地址高 ＋ 地址低 ＋ `5A A5` ＋ ≤128 B 代码；应答 `data[0] == 02`；镜像先补 `0xFF` 到 128 B | `writeflash()` |
| `EXIT 0xFF` | `FF`；**不等应答** | `disconnect()` |
| `OPTIONS 0x04` | `04 00 00 5A A5` ＋ 24 B ＋ 频率(4) ＋ trim(3) ＋ 9 B；**本后端绝不发** | `setfreq()` |

**能力**：`flash`（`INIT` 校验芯片 ID = `0xF784` → `BAUD_SET`/`BAUD_CHECK` → `ERASE` → 逐块
`WRITE` → `EXIT`）、`verify`（只复核芯片身份 + 帧计划）、`reset`（`INIT` → `EXIT`）。
**没有** `read` / `erase` 单列 / `options` / 调试能力 —— 这套协议**没有读 Flash 的命令**
（`stc8usb.py` 与 `stcgal` 都没有）⇒ `readbackChecked = false`，`mismatches` 只表示「写应答不符的块数」。

**真机事实（2026-10-20，逐帧 hex 在 `docs/15` §S69）**：`INIT` 应答 `0xF784` / `11059200 Hz`；
`ERASE` 645 ms；128 B 一块 `WRITE` 应答 `02 54`；`EXIT` 后设备从 USB 消失（芯片在跑用户程序）。
**一个真机教训**：只发 `INIT` 就 `ERASE` 会**收不到应答**并掉出下载模式 —— 必须照参考实现先发
`BAUD_SET` + `BAUD_CHECK`。**失败不发 `EXIT`**，芯片留在 ISP，P3.2 接地 + 重新上电即可重来。


## 7 退出码

| 退出码 | 含义 |
| --- | --- |
| 0 | 成功 |
| 1 | 操作失败（硬件在、动作失败：`E9306` / `E9322` / 包与产物类错误；签名层的 `E9330`–`E9332`（清单/签名块）与 `E9333`（改一字节被拒）/ `E9334`（版本回退被拒）） |
| 2 | 用法错误（`E9309` / 签名输入缺失或非法 `E9335`） |
| 3 | 硬件或工具不可用（`E9321` 探针不在 / `E9301` 工具缺失或版本不符） |
| 4 | 资源超限（沿用 `docs/07` 的既有约定） |
| 5 | 能力不支持（`E9308` / `E9320`） |

同一条命令的退出码**稳定**：`--format` 只改输出，不改退出码。

## 8 各能力的语义

| 能力 | 做的事 | 成功时的 `result` |
| --- | --- | --- |
| `flash` | 擦除需要的区域并写入产物 | `{artifact, bytes, addr, chip}`；串口引导另有 `{eraseCommand, written, frames, sentBytes, note}`（**不跳转**） |
| `verify` | **只读**回并**逐字节**比对（比对由 `zl` 自己算，不是"库说通过了"）；读回期间把核停住，读完放回。**例外（如实标注）**：`wch-isp` 的 ISP 协议里**没有**读 CodeFlash 的命令 ⇒ 它的 `verify` 是**芯片内部比对**（`VERIFY 0xA6`，逐块 56 B），报告写 `verifyMethod = "wch-isp-chip-verify"` + `readbackChecked = false`（§6.9）| `{artifact, bytes, mismatches}`（必须为 0；不一致时另给 `firstMismatch`，并报 `E9322`）|
| `reset` | 复位并运行 | `{reset: "run"}`；串口引导是发 `Go` 跳到应用基址 |
| `halt` | 停住内核 | `{halted: true}` |
| `run` | 放开内核 | `{halted: false}` |
| `step` | 单步一条指令 | `{pc: "0x…"}` |
| `regs` | 读内核寄存器 | `{regs: {名字: "0x…"}, pc, sp, lr}` |
| `read` | 读内存 | `{addr, len, bytes: "十六进制"}`（`bytes` 是大写十六进制，可直接与 `app.bin` 对账）|
| `write` | 写内存 | `{addr, len, verified: true}` |
| `erase` | 擦除 | `{erased: bytes}`；串口引导是整片擦除（`erased = "all"` + `eraseCommand`），按范围擦点名 `E9320` |
| `bp` | 硬件断点增删列 | `{action: "add"\|"del"\|"list", breakpoints: ["0x…"], units}`；`list` 另有 `listed`（`probe-rs` 不暴露"已设哪些断点"，所以 `listed = false` 并给 `note`，**不假装列出来了**）|
| `debug` | 起 GDB server（长驻）→ 等端口 → GDB 客户端连上去读我们的 ELF 符号（§6.6）| `{artifact, symbols, gdbserver, gdb, gdbPath, gdbHost, gdbPort, gdbPortSource, gdbSource, serverCommand, connectCommand, gdbCommands, connected, symbolsLoaded}`；`--dry-run` 另有 `{dryRun: true, plan}`（**不起进程**），真跑另有 `{serverPid, commandFile, log, gdbOutput, reconnect, note}` |

失败时 `result` 保留已经拿到的部分（**不假装什么都没发生**），并在 `steps[]` 里标明哪一步断的。

## 9 打包边界（与 §6.1 一致的负面清单）

| 类别 | 是否随 `zl` 安装 | 说明 |
| --- | --- | --- |
| 指令集包（`target`） | **内置** | 主流核心默认可用 |
| 烧录器包（`probe`） | **内置** | 三个 `external-tool` 包 + `probe-rs` 原生后端 |
| 芯片包（`chip`） | 内置（现有三颗） | 事实来自厂商 SVD，逐条注明来源 |
| 板级包（`board`） | **不随安装包** | 进官方镜像仓库，`zl install` 获取 |
| 元器件驱动包（`driver`） | **不随安装包** | 同上 |

## 10 未验证项（如实标注，不许假装跑过）

| 项 | 状态 |
| --- | --- |
| ST-Link 真板：烧 + 读回逐字节校验 + 复位读寄存器 | **未验证：硬件不在**（本机 `st-info --probe` = `Found 0 stlink programmers`） |
| J-Link / CMSIS-DAP / Black Magic 真板 | **未验证：硬件不在** |
| `serial-bootloader` 的**真板**（STM32F103C8T6 + USB-TTL + BOOT0=1） | **未验证：缺 USB-TTL**（本机 `result.serialPorts` 里没有 USB 串口设备）。协议层用**假串口**逐字节断言（`cargo test -p zl-probe`），CLI 层离线路径有断言（`cargo test -p zl --test probe_serial`）；一键脚本 `tools/probe-serial-check.sh` |
| `serial-bootloader` 的 GD32VF103（`protocol = "an3155"`，§6.10）| **已实现 + 真板全链实测通过**（2026-10-19，`/dev/cu.usbserial-1110`，BOOT0 拉高 + RST）：原始字节 `7F → 79`、`00 FF → 79 0D 30 00 01 02 11 21 31 43 44 63 73 82 92 06 79`（13 条命令）、`02 FD → 79 01 04 10 79`（PID `0x0410`）；`zl probe flash` 2436 B（`extended-erase`）→ `zl probe verify` **`mismatches = 0`** → `zl probe reset`（`go 0x08000000`），之后同步不再应答 ⇒ 已离开引导。离线断言：`cargo test -p zl --test gd32vf103_serial` **7 passed** ＋ `cargo test -p zl-probe-core` **42 passed**。**未验证**：**LED 真的在闪**（没人眼确认 ⇒ 不写"看到灯闪"）；13 条命令表与"`0x7F` 只认一次"只有实测、无手册原文；按页擦未实现 |
| `serial-bootloader` 的 ESP32-C3 ROM（`protocol = "esp-rom"`）| **已实现并有真板实测**（R15，§6.8）：合宙 CORE ESP32-C3（`/dev/tty.usbmodem3101`，内置 USB Serial/JTAG）上「进下载模式 + 只读识别（魔数 `0x1B31506F` / `chip_id = 5` / `UARTDEV_BUF_NO = 3`）+ 真烧 131120 B + 读回逐字节对账 `mismatches = 0`」都跑过。**未验证**：**"烧完复位真的跑起我们的 app"** —— 我们的镜像缺引导链（`packages.md` §4.5），实测看到的是 `Illegal instruction` + 寄存器转储；加密烧写 / Secure Download Mode / 厂商 stub / 压缩传输**未做** |
| `serial-bootloader` 的 WCH ISP（`protocol = "wch-isp"`）| **已实现**（§6.9）：帧逐字节自研（`ch32-rs/wchisp` 原文 + 两份独立实现交叉核对），协议层 **17 条**固定向量断言、CLI 层 **16 条**离线断言（`cargo test -p zl --test ch592f_serial`）。**未验证**：**真板**（本机没有 CH592F 板子 ⇒ `PB22 接地进 BootLoader` / 串口握手 / 真烧 / 读回全都没跑过；`ZL_CH592_PORT` 一给就能跑那条只读握手）；**CodeFlash 读不回来**（协议里没有读 CodeFlash 的命令 ⇒ `verify` 是**芯片内部比对**，不是读回逐字节对账）；末块 **8 字节对齐**是三份实现共同暗示的**推断**；`SET_BAUD` 的「切完重开串口」路径未验证（CLI 因此点名 `E9320`）；内置 USB 下载未做 |
| `uf2` 后端的**真板**（Pico / Pico 2 的 BOOTSEL 枚举 + 拖入即烧） | **未验证：无硬件**（本机没有 Pico / Pico 2）。文件层面另有断言：`cargo test -p zl --test rp_boot_images`（**真实芯片包 + 板级包**：RP2040 前 256 字节 == 入库二级引导且校验和正确、向量表在 +0x100；RP2350 的 `IMAGE_DEF` 在前 4 KiB 内、向量表在偏移 0；`.uf2` 首块 `targetAddr = 0x10000000`、拼回逐字节相同、ELF 的 LMA 与 `targetAddr` 一致）、`--test uf2_rp_targets`（RP2040/RP2350 产物 + 独立读回器逐字节）、`--test probe_uf2`（按规范字面偏移的独立读回器 + **官方 `uf2conv.py` 交叉验证**）、`--test uf2_flash`（`--family` 与 json/text 同源）。**操作步骤（真板）**：按住 **BOOTSEL** 插 USB ⇒ 出现大容量盘 ⇒ `cp app.uf2 /Volumes/<盘名>/` ⇒ 拔插即运行 |
| `debug` 的 GDB 联动（起 server → 等端口 → GDB 客户端连上去读我们的 ELF 符号）| **已落地**（§6.6；`cargo test -p zl --test gdb_debug`）。**未验证**：真板上的 `halt` / `step` / `regs` / `bp` 一轮 —— **无硬件**（`Found 0 stlink programmers`）；**真连读符号也不在本机验过** —— 宿主没有 `gdb`（跳过分支会**打印原因**，不假装）|

## 6.12 能力 × 后端矩阵（D4）—— 只有一处，在 §4.1

这张表**不在这里重复**（以前这里另有一份手写表，与 `probe.toml` 的声明对不上：它把
`dap`/`jlink`/`stlink` 的 `verify`/`read`/`write`/`erase` 写成 ✅、把 `probe-rs` 的 `debug`
写成 ✅，而这三个 `external-tool` 包**没有声明** `verify`/`read`/`write`，`probe-rs`
**按设计不做** `debug`）。现在的唯一来源是：

* **§4.1** —— 14 条能力 × 9 个后端/协议的聚合矩阵（每列给实现入口、每格给 ✅/⚙️/❌）；
* **§4.1.1** —— 14 条能力 × **13 个探针包**的逐包矩阵（每格只由该包 `probe.toml` 的
  `capabilities` 决定，与 `zl probe list` / `zl probe info` 的 `capabilities[]` 逐项一致）；
* **§4.1.2** —— 「串口 ISP / STK500 / UF2 为什么给不了 `debug`」的**协议层**判据（逐条列线上命令）。

> 相关待办（`docs/22`）：D1（`probe-rs` 真板跑通 debug）、D2（GDB 真连）、D3（自研 SWD）、D5（RISC-V DM）。
