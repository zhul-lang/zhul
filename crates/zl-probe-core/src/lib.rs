//! `zl-probe-core` —— 探针后端的**共享契约**（与厂商无关的那一层）。
//!
//! 为什么单独一个 crate：厂商协议实现（`zl-uf2` / `zl-esp-rom` / `zl-wch-isp`）是**独立 crate**，
//! 它们只该依赖"报告怎么写、串口怎么收、读回怎么比"这些**与厂商无关**的东西，而不该依赖
//! 装着注册表和本机 USB 后端的 `zl-probe`（否则依赖成环）。于是这一层被抽到最底下：
//!
//! * [`report`]：探针动作的**统一报告**（JSON 与 text 由同一份结构渲染）；
//! * [`serial_bootloader`]：串口引导的**传输层**（真串口 / 假串口同一接口）＋ ST AN3155
//!   协议（`backend = "serial-bootloader"` 的缺省协议，仍是内核里的通用串口机制）；
//! * [`verify`]：读回**逐字节比对**的唯一实现；
//! * [`session`]：一次动作的请求（[`session::Request`]）与点名错误的**唯一实现**
//!   （`E9303` / `E9304` / `E9309` 的措辞各后端共用一份，不各抄一遍）；
//! * [`facts`]：芯片包 / 板级包的**事实**（Flash 范围、每型号引导条件）——只读数据，
//!   不解释协议；取不到就是 `None`，由各后端点名；
//! * [`backend`]：**后端注册表**的机制（[`backend::Handler`] trait + [`backend::Registry`]，
//!   `(backend, protocol)` → 实现 crate），填充与查询在 `zl-probe` 里完成。
//!
//! 规范：[`spec/probes.md`](../../../spec/probes.md)。

pub mod backend;
pub mod facts;
pub mod report;
pub mod serial_bootloader;
pub mod session;
pub mod verify;
