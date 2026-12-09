//! `zl-probe` —— 探针契约、**后端注册表**与自研本机后端。
//!
//! 分层（2026-10-19 的 Step 2，见 `docs/15` §S55）：
//!
//! * 共享契约在 [`zl_probe_core`]（`report` / `serial_bootloader` / `verify` / 注册表类型）——
//!   厂商协议 crate 只依赖它，不依赖本 crate（否则依赖成环）；
//! * **五个厂商协议实现是独立 crate**：[`zl-uf2`]（UF2 拖入）、[`zl-esp-rom`]（ESP32-C3 ROM
//!   串口下载）、[`zl-wch-isp`]（WCH ISP 串口下载）、[`zl-stc-isp`]（STC ISP 串口下载）、
//!   [`zl-stc-usb`]（STC8H 板载 USB-ISP，HID）。
//!   本 crate 只**再导出**它们，所以
//!   `zl_probe::uf2::…` / `zl_probe::esp_rom::…` / `zl_probe::wch_isp::…` / `zl_probe::stc_isp::…` /
//!   `zl_probe::stc_usb::…` 这些既有路径**一个都不用改**（测试与命令面零改动）；
//! * [`backend`]：`(backend, protocol)` → 实现的注册表（`probe.toml` 的 `backend=` 按它解析）；
//! * [`native`]：**自研本机后端**（`backend = "probe-rs"`，用 `probe-rs` 库直接走 USB，
//!   不经 `st-flash` / `OpenOCD` / `JLinkExe` 等厂商命令行工具）。
//! * [`wchlink`]：**自研 WCH-Link 后端**（`backend = "wchlink"`，自己解 WCH-Link 的
//!   USB 批量帧；老固件只回 2 字节版本、`probe-rs` 会 `Invalid payload` 的那条路径）。
//!
//! 再导出的模块各自的唯一来源不变：
//!
//! * `report`：探针动作的**统一报告**（`spec/probes.md` §3）。JSON 与 text 由**同一份结构**
//!   渲染，因此"两种格式数据同源"是结构保证，而不是两处实现碰巧一致。
//! * `serial_bootloader`：**自研串口引导后端**（`backend = "serial-bootloader"`，逐帧照
//!   ST AN3155 实现；传输层可注入，所以协议能脱离硬件逐字节断言）。同一后端下的另外两套
//!   协议已搬到独立 crate：`esp_rom`（`protocol = "esp-rom"`）与 `wch_isp`（`protocol = "wch-isp"`）。
//! * `uf2`：**UF2 拖入后端**（`backend = "uf2"`，RP2040 / RP2350），现在在 `zl-uf2` 里。
//! * `verify`：读回**逐字节比对**的唯一实现（所有后端共用一处）。
//! * `session`：一次动作的请求（`session::Request`）与点名错误的唯一实现 —— 搬到独立 crate
//!   的协议实现读它，而不是各自再抄一遍 `E9303` / `E9304` / `E9309` 的措辞。
//! * `facts`：芯片包 / 板级包的事实（Flash 范围、每型号 `[boot.*]`、板载 Flash 容量）。
//!
//! 规范：[`spec/probes.md`](../../../spec/probes.md)。命令面与后端无关；换后端只换 `probe.toml`
//! 的一行，命令、字段、错误码、退出码都不变。

pub mod avr_stk500;
pub mod backend;
pub mod native;
pub mod wchlink;

pub use zl_esp_rom as esp_rom;
pub use zl_probe_core::{facts, report, serial_bootloader, session, verify};
pub use zl_stc_isp as stc_isp;
pub use zl_stc_usb as stc_usb;
pub use zl_uf2 as uf2;
pub use zl_wch_isp as wch_isp;
