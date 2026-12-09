//! `zl-esp-image` —— **ESP32 家族的镜像格式**（应用镜像 + 分区表 + 引导链形状）。
//!
//! 为什么单独一个 crate（Step 3 的第 2 步，见 `docs/15` §S56）：这些是**厂商格式事实**
//! （魔数 `0xE9`、扩展头里的 `chip_id`、分区表条目 `0x50AA` 与 MD5、`0xEBEB` 结束标记、
//! 二级引导的大小上限、`sha256` 追加位置……），与"哪个工程要打什么包"无关。
//! 搬走之后 `zl-link` 只剩**与厂商无关**的东西（ELF 解析、资源报告、`objcopy` 语义的
//! `elf_to_bin`），`zl` 只按配置（`[image.esp_app]` / `[boot.idf]` 的数值）调用这里的函数。
//!
//! * [`image`]：应用镜像（公共头 + 扩展头 + 段表 + 校验和 + 可选 SHA-256）；
//! * [`esp8266`]：**ESP8266 的 v1 / v2 应用镜像**（8 字节头 ＋ 段 ＋ 校验和 ＋ v2 的 CRC32，
//!   逐字段照 esptool `bin_image.py`；与 ESP32 的 `esp_app` 是两套格式，不许互相冒充）；
//! * [`boot_chain`]：分区表（条目 / MD5 / 打包 / 解析）、引导链合并与**形状判定**
//!   （"这是合并镜像还是裸应用"）、二级引导镜像的校验与 Flash 容量字节。
//!
//! **数值不在代码里**：`chip_id` / 映射窗口 / MMU 页对齐 / 分区偏移对齐 / 分区条目
//! 全部来自芯片包的 `chip.toml`（Step 1 已配置化，见 `docs/15` §S54）；本 crate 只实现
//! **格式与结构**。逐项出处写在各模块头的表格里（espressif/esptool 与 esp-idf v5.1.4）。
//!
//! 规范：[`spec/packages.md`](../../../spec/packages.md) §4.5 ｜
//! [`spec/probes.md`](../../../spec/probes.md)。

pub mod boot_chain;
pub mod esp8266;
pub mod image;

/// 测试夹具（手工拼 ELF）：只在测试构建里存在。
#[cfg(test)]
pub(crate) mod elf_fixture;
