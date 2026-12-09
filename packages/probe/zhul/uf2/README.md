# `zhul/uf2` —— RP2040 / RP2350 的 UF2 探针（自研后端）

**不做 USB 通信、不开任何 host 工具**：它把固件**打包成 `.uf2`**，用户把它拖进板子的
**BOOTSEL 大容量盘**即完成烧录。`picotool`、`uf2conv`、`OpenOCD` 一个都不需要。

- 后端：`backend = "uf2"`；产物：`app.uf2`（落在**与 `.bin` 同目录**，基名相同）；
- 能力：**只有 `flash`**（不复制、不复位、不读回 —— 问别的动作就是 `E9308`，点名不静默）；
- 格式依据：**Microsoft UF2 规范** `README.md` §File format —— 块 **512 字节**、三个魔数
  `0x0A324655` / `0x9E5D5157` / `0x0AB16F30`、`familyID` 在**偏移 28**、`payloadSize` ≤ 476；
- **familyID 来自 `raspberrypi/pico-sdk` 原文**（`src/common/boot_uf2_headers/include/boot/uf2.h`：
  `RP2040_FAMILY_ID 0xe48bff56u`、`RP2350_ARM_S_FAMILY_ID 0xe48bff59u`、RISC-V 与 arm-ns 各一），
  **不凭记忆写**；表里没有的型号一律点名 `E9320`，不套用别的型号。给法有两条：
  `--chip rp2040`（或 `rp2350` / `rp2350-riscv` / `rp2350-arm-ns`）与 `--family 0xE48BFF56`
  （**显式族号**，必须在有出处的族表里；与 `--chip` 同给且不是一家 ⇒ 用法错 `E9309`）；
- 实现：`crates/zl-uf2/src/lib.rs`（常量逐条注明文件与章节；自带一个**按规范独立实现**的
  读回器，`zl flash` 写完会**读回来逐字节对账**）。证据链另见同目录 `SOURCE`。

## 用法（Pico / Pico 2）

```console
# ① 构建真机档（RP2040 = Cortex-M0+ / thumbv6m；RP2350 = Cortex-M33 / thumbv8m.main）
$ zl build --release --target zhul/cortex-m0plus src/main.zl

# ② 产出 app.uf2（落在 app.bin 旁边；familyID 必须点名，不许猜）
$ zl flash target/zl-build/cortex-m0plus-release-src-main/app.bin \
    --probe zhul/uf2 --chip rp2040 --format json

# ③ 按住 BOOTSEL 插 USB，等到大容量盘出现，把 app.uf2 拖进去（或一行 cp）
$ cp target/zl-build/cortex-m0plus-release-src-main/app.uf2 /Volumes/RP2040/
```

`zl flash` 也会在报告里给现成的 `result.copyCommand`（有盘时就是真盘符：
`zl probe list --format json` 的 `result.volumes` 按规范的 `INFO_UF2.TXT` 认盘）；
`--dry-run` 只报计划、**不写文件**。

**只产 `.uf2`，不负责 BOOTSEL 流程**：不自动复制、不复位、不动板子 —— 拖进去之后的
重新插拔/复位由你做（这也是这个后端"零主机工具"的全部好处）。

## 未验证（如实标注）

- **「拖进去真的能烧」未验证：无硬件** ✗ —— 本机没有 Pico / Pico 2，因此只验证到
  「产出的 `.uf2` 逐字节合规范 + 能被官方 `uf2conv.py` 读回 + 与输入镜像逐字节相同」；
  真板上的 BOOTSEL 枚举与写入**没有跑过**。
- 范围检查：清单里若没有带 `flash_origin`/`flash_len` 的芯片包（RP 的芯片包排在
  `docs/15` §6.8 的 **R14**），报告里 `result.rangeChecked = false` 并写明**没查**，
  不假装查过。
