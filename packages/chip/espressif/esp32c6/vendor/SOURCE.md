# ESP32-C6 官方资料（入库副本）

| 文件 | SHA-256 | 用途 |
| --- | --- | --- |
| `esp32-c6_datasheet_en.pdf` | `372a5b42b2900c83ef4309149c8835e9ae2d1be19244995bf2fb83af4dc5edf1` | 引脚/IO_MUX/**GPIO 外设基址**/UART/PCR/**LP_WDT**/电压/封装 —— 补 SVD 缺口的首选一手来源 |

> 来源：用户 2026-10-21 提供（`esp32-c6_datasheet_en.pdf`）。
> 规矩：**新手册一律先落 `vendor/` 再引用，并在本表登记 SHA-256**。
> 已知缺口（见 `docs/15` §S72）：C6 的 **SVD / soc/*_reg.h / 预编译协议栈库** 仍缺。

## 能力预构建库（per-chip / per-capability，用户 2026-10-21 授权联网取得）

| 能力 | 文件 | 大小 | SHA-256 | 来源 | commit |
| --- | --- | --- | --- | --- | --- |
| 蓝牙（BLE） | `idf/bt/libble_app.a` | 1826326 | `531af028deed2131a53be5127f3d77efa4d95c8c44641694cc18d8cc730b32df` | https://github.com/espressif/esp32c6-bt-lib（`esp32c6/`） | `dbbe6a3d367e392c20b60220ae85e2f7f2ab8375` |
| 802.15.4（Zigbee/Thread 底座） | `idf/ieee802154/lib802154.a` | 589954 | `def92ec6115051f9ae7572abb39265b68fbd0ecdef07c0d889131e292797f8bf` | https://github.com/espressif/esp-ieee802154-lib（`esp32c6/`） | `102b03c8095de8a337c293f79dce189be63186f3` |

> 规矩：**不同芯片包只放自己那颗芯片的预构建库**（C6 的库不放 C3 目录 ✓ 反之亦然 ✓）。
> WiFi 栈在 `idf/lib/`（来源 https://github.com/espressif/esp32-wifi-lib 的 `esp32c6/`）。
