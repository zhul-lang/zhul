# Arm 调试接口规范（入库副本）—— 自研 SWD 调试器的协议依据

| 文件 | 字节 | SHA-256 | 用途 |
| --- | --- | --- | --- |
| `IHI0031-ADIv5.pdf` | 1 743 460 | `0ac591391f6fbbfb8064412c25eddaefedb8759174a6a6f4c4a6b759716fcd1e` | **ADIv5**：SWD 物理层（SWCLK/SWDIO、line reset ≥50 高电平、JTAG→SWD 切换 `0xE79E`）、DP 寄存器（`DPIDR`/`CTRL/STAT`/`SELECT`/`RDBUFF`）、MEM-AP（`CSW`/`TAR`/`DRW`/`IDR`）|
| `IHI0074F-ADIv6.pdf` | 4 269 959 | `881625c3389148fc69ab10f628a87f59c32380beefd9162f555efa367b2c85eb` | **ADIv6**：多 AP 空间、新的 DP 寄存器布局、`BASEPTR` 链 —— 新芯片（Cortex-M23/M33/M55 等）用 v6 口径 |

| `DDI0403E-Armv7M-ARM.pdf` | — | `76500176d20f897eaf05eeadb5a6202cef641e332073b107905c8898e0ee0747` | **Armv7-M ARM**：Cortex-M 的调试寄存器与断点 —— `DHCSR(0xE000EDF0)`／`DCRSR(0xE000EDF4)`／`DCRDR(0xE000EDF8)`／`DEMCR(0xE000EDFC)`，FPB v1（`FP_CTRL(0xE0002000)`／`FP_COMP0..5(0xE0002008+)`）|
## 来源（用户 2026-10-23 提供）

- ADIv5：`https://support.arm.com/documentation/ihi0031/a/Introduction/About-the-ARM-Debug-Interface-version-5--ADIv5-`
- ADIv6：`https://support.arm.com/documentation/ihi0074/f/`

> 这两份是 `docs/23` §1.1 里列的 **D3（自研 SWD 调试器）的硬前置**：没有它们不许写一行协议代码。
> 现在已入库 ⇒ **前置①（文档）已满足 ✓**；前置②（逻辑分析仪/示波器测位时序）仍未满足 ✗。
