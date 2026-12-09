# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-12-09

### Added
- **CLI 与工具链（`zl`）**：
  - `zl check` / `zl parse` / `zl build` / `zl test` / `zl explain` / `zl svd` / `zl pkg` / `zl new` / `zl probe` / `zl flash` / `zl lsp` / `zl fmt [--check|--stdout]`。
  - 构建签名与验签防回退（`--sign` / `--verify-sig` / `--min-version`）。
  - `zl fmt` 复用 `zl-lsp` 确定性格式化器，内置非 trivia token 等价安全网并接入 CI。
- **自研后端与代码生成**：
  - `zl-cgen`（C 后端，覆盖宿主档与 Cortex-M / RISC-V 真机档）。
  - `zl-cgen-avr`（全自研 AVR 后端，已支持算术 `-`/`*`、外设与定时器；`/`、`%` 暂以显式不支持标出待 `zl-sim` 验证）。
  - `zl-cgen-8051`（全自研 8051 后端，覆盖 STC8H8K64U）。
  - `zl-cgen-xtensa`（Xtensa LX7 46 条指令编码器与下译地基）。
  - ESP32-S3 / ESP32-C3 分区表与启动镜像支持（`partitions.bin`、`--boot-chain`）。
- **探针与烧写（`zl-probe` / `zl-swd`）**：
  - 13 个内置探针包（含自研 STK500、AN3155、STC USB-ISP HID、ESP ROM、WCH ISP、UF2 等）。
  - `zl-swd` SWD 协议层（`line_reset`、`jtag_to_swd`、`read_dpidr` 等）。
- **包与芯片生态**：
  - 145 个官方包（芯片/板级/驱动/协议/探针/目标，66 个可编译）及 1,483 个社区 CMSIS-SVD 支持包。
  - 真板实测通过：ATmega328P（UNO）、GD32VF103、STM32F103（bluepill）、STC8H8K64U、ESP32-C3、ESP32-C6。
  - 板级 `[clock]` 支持 PREDV0 与分数倍频（如 GD32F103 108 MHz）。
- **LSP 与编辑器支持（`zl-lsp`）**：
  - 支持诊断、补全、悬停文档、跳转定义、文档格式化与 stdio 协议层。
- **门禁与发行**：
  - `rust-toolchain.toml` 与 CI 统一锁定 Rust `1.98.0`。
  - 自动化门禁覆盖 `check-docs.py`、`gen-diagnostics.py`、`gen-readme-numbers.py`、`check-packages.py`、`check-assertions.py`、`check-stdlib-methods.py` 与 `check-release.py`。
  - 发行打包脚本 `tools/release-package.py` 支持 `darwin-arm64` / `linux-x86_64` / `windows-x86_64` 及解包自检。

### Fixed
- 修复 `ssd1306` 与 `w25q64` 驱动在运行期 `as` 窄化触发 `E4001` trap 的问题（补齐 `0xFF` 掩码）。
- 修复 `tools/backend-compare.py` 漏计 `sum_for(64)` 导致的模型对账偏差。
- 修复 18 个 e2e 测试的构建目录隔离问题，并发构建产物 SHA-256 一致。
