# zhul/probe-rs —— 自研本机探针后端

随 `zl` 自带的**原生**探针包：`backend = "probe-rs"`，用 [`probe-rs`](https://github.com/probe-rs/probe-rs)
库（MIT / Apache-2.0）直接走 USB 与 SWD/JTAG，**不需要** `st-flash` / `OpenOCD` / `JLinkExe` / `pyocd`。

## 覆盖的探针族

| 探针族 | 说明 |
| --- | --- |
| `stlink` | ST-Link / ST-Link V2 / V3 |
| `jlink` | SEGGER J-Link |
| `cmsisdap` | CMSIS-DAP、DAPLink |
| `blackmagic` | Black Magic Probe |
| `wchlink` | WCH-Link(RV)：USB `1a86:8010`、产品串 `WCH-Link`；**只讲 RISC-V 的 JTAG DTM**（SWIO），后端按族把线协议钉成 JTAG，包里的 `interface = "swd"` 对它不生效 |

**如实标注**：上面是 `probe-rs` 库自身的支持范围（声明）。真板实测记录（含**没通过**的那些）：

* ST-Link / J-Link / CMSIS-DAP / Black Magic：**未验证**（本仓库没有这些探针的真板记录）；
* WCH-Link：设备能枚举、`present = true`；但本机那只 WCH-Link 的固件
  `GetProbeInfo` 只回 **2 字节**（`82 0D 02 02 01`，即 2.1 级、没有 variant 字节），
  `probe-rs` 0.32 的 WCH-Link 驱动要求 **≥ 3 字节（固件 ≥ 2.7）** ⇒ 真烧停在
  `E9322 open-probe: Invalid payload`。原始字节与判读见 `docs/15` §S62。

`wchlink` 的固件门槛是**探针侧**的事，不是接线问题：低于 2.7 的 WCH-Link 连
`open` 都过不去（`wlink::WchLink::init` 的 `get_probe_info` 先解析失败）。
另外 `probe-rs` 与 `ch32-rs/wlink` 都把 **CH549 版** WCH-Link 标成"不支持
CH32V003（RV32EC）"—— 要烧 CH32V003 请用 **WCH-LinkE（CH32V305）** 且固件 ≥ 2.7。

## 用法

```console
$ zl probe list --format json                      # 先看设备在不在、能力有哪些
$ zl flash app.elf --probe zhul/probe-rs --chip STM32F103C8
$ zl probe verify app.elf --probe zhul/probe-rs --chip STM32F103C8
$ zl probe reset --probe zhul/probe-rs --chip STM32F103C8
$ zl probe regs --format json
$ zl probe read 0xE000E010 8 --format json         # 例如 SysTick CTRL/LOAD
```

`--dry-run` 只打印计划，**连设备都不打开**（可以在没有硬件的机器上验证接线）：

```console
$ zl flash app.elf --probe zhul/probe-rs --chip STM32F103C8 --dry-run
```

## 与三个 `external-tool` 包的关系

换后端**不换命令、不换输出**：`zl probe list|info|reset|halt|run|step|regs|read|write|verify|erase|bp`
与 `zl flash` 对所有探针一视同仁（`--format json|text` 亦然）。差别只在 `probe.toml` 的这一行：

```toml
backend = "probe-rs"      # 本机 USB 原生
# backend = "external-tool"（缺省）—— 拼命令调 st-flash / JLinkExe / pyocd
```

## 不支持的事（点名报错，不静默退化）

| 事项 | 表现 |
| --- | --- |
| `debug`（起 GDB server） | `E9308` + `detail.kind = capability-not-supported`，列出它有什么 |
| `bp list` 的"已设断点列表" | `probe-rs` 不提供该查询：`result.listed = false`，只给可用断点单元数 |
| `bin` 没给 `--addr` | `E9302`（不猜 0） |
| 设备不在 USB 上 | `E9321` + `detail.kind = hardware-absent`，退出码 3 |

## 平台注意

Linux 上访问 USB 调试器需要 udev 规则（probe-rs 仓库的 `udev` 规则文件），否则会报"打开失败"。
macOS / Windows 不需要额外配置。
