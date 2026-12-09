# ESP32-C6 Thread（OpenThread）预构建库

| 文件 | 大小 | SHA-256 | 来源 | commit |
| --- | --- | --- | --- | --- |
| `libopenthread_br.a` | 559698 | `7fb7930d03f234feb52a4e5146ff9c83e385bc4f98261c33917462355364d824` | https://github.com/espressif/esp-thread-lib（`esp32c6/`） | `776fc2772066d4365cfb073d5e1e7a4083108965` |

> 本目录只放 **C6** 的 Thread 预构建库（per-chip ✓）。
> `libopenthread_br.a` 是 Thread Border Router 部分；**完整 OpenThread 栈**还要
> IDF 的 `libopenthread.a`/`libopenthread_cli.a` 等（`esp-idf/components/openthread/lib/esp32c6/` ✓ 待取）。
> 802.15.4 无线电底座在 `../ieee802154/lib802154.a` ✓（Zigbee/Thread 都依赖它）。
