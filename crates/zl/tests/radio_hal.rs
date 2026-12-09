//! **蓝牙 / IEEE 802.15.4 的接线**（`spec/stdlib.md` §2.7）与**芯片包 HAL 契约**。
//!
//! 与 `wifi_hal.rs` 同一套三段式，只是射频换成了 BLE 与 802.15.4：
//!
//! 1. **规范**：`spec/stdlib.json` 声明了 `Bluetooth`（3 个已实现方法）与 `Ieee802154`
//!    （2 个），方法集合是闭集；每个方法的 C 模板必须以 `zl_bt_` / `zl_ieee802154_` 开头
//!    （模板调的是**芯片包 HAL**，不是语言层运行时）；
//! 2. **契约两端对上**：`espressif/esp32c6` 的 `drivers.h` 声明了那 5 个函数与具名状态码，
//!    `bt.c` / `ieee802154.c` include 了 `drivers.h`（唯一来源）并给出定义；
//! 3. **构建清单对得上**：`idf.toml` 的 `trigger` 含这两族、`libs_bt` / `libs_ieee802154`
//!    列出的归档**都真的在 `lib/` 里**，且 `vendor/idf/SOURCE.md` 的 SHA-256 表里有它们的
//!    行（字节数与磁盘一致）—— "库在、表也对"是同一条证据的两个面。
//!
//! 这一条特别值得钉：本轮踩过的坑正是"归档没入库/表没更新"会让构建在别人的机器上
//! 崩在链接期（`undefined symbol: sscanf` / `bt_bb_set_zb_tx_on_delay`）。

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("读 {rel} 失败：{e}"))
}

const CHIP: &str = "packages/chip/espressif/esp32c6";

// ───────────────────────── ① 规范 ─────────────────────────

/// `Bluetooth` = `ble_advertise`/`advertising`/`stop`；`Ieee802154` = `tx_broadcast`/`channel`。
/// 两个都是**已实现**（`pending` 为空）—— 真板验证状态写在 `spec/stdlib.json` 的 `doc` 里，
/// 不在这里断言（测试断言的是"接没接线"，不是"扫到没有"）。
#[test]
fn spec_declares_bluetooth_and_ieee802154_kinds() {
    let spec = zl_json::parse(&read("spec/stdlib.json")).expect("stdlib.json 应是合法 JSON");
    let kinds = spec.arr_at("kinds").expect("kinds");
    let kind = |family: &str| {
        kinds
            .iter()
            .find(|k| k.str_at("family") == Some(family))
            .unwrap_or_else(|| panic!("spec/stdlib.json 缺种类 {family}"))
    };

    for (family, prefix, want) in [
        (
            "Bluetooth",
            "zl_bt_",
            vec!["ble_advertise", "advertising", "stop"],
        ),
        (
            "Ieee802154",
            "zl_ieee802154_",
            vec!["tx_broadcast", "channel"],
        ),
    ] {
        let k = kind(family);
        let methods = k.arr_at("methods").expect("methods");
        let names: Vec<&str> = methods.iter().filter_map(|m| m.str_at("name")).collect();
        assert_eq!(names, want, "{family} 的方法集合是闭集");
        assert!(
            k.arr_at("pending").expect("pending").is_empty(),
            "{family} 的方法都实现了，不该有 pending"
        );
        for m in methods {
            let c = m.str_at("c").expect("c 模板");
            assert!(
                c.starts_with(prefix),
                "{family}.{} 的 C 模板应调芯片包 HAL（{prefix}*）：{c}",
                m.str_at("name").unwrap_or("?")
            );
        }
    }
}

// ───────────────────────── ② drivers.h ↔ .c ─────────────────────────

/// `drivers.h` 的声明 ↔ `bt.c` / `ieee802154.c` 的定义：五个入口 + 两套具名状态码。
///
/// 这条断言的作用是**别让契约只写一半**：只加声明不加定义 ⇒ 链接期 `undefined symbol`；
/// 只加定义不加声明 ⇒ C 里 `call to undeclared function`（都是编译/链接期才炸）。
#[test]
fn chip_package_declares_the_radio_hal() {
    let drivers = read(&format!("{CHIP}/drivers.h"));
    let bt = read(&format!("{CHIP}/bt.c"));
    let ieee = read(&format!("{CHIP}/ieee802154.c"));

    // 两个 .c 都 include drivers.h（错误码/签名只写一处），与 wifi.c 同一条规矩
    for (name, src) in [("bt.c", &bt), ("ieee802154.c", &ieee)] {
        assert!(
            src.contains("#include \"drivers.h\""),
            "{name} 必须 include drivers.h（具名状态码/签名只写一处）"
        );
        // 裸机档必须编成空翻译单元（否则 blink-c6 会因缺 IDF 头而编不过）
        assert!(
            src.contains("CONFIG_IDF_TARGET_ESP32C6"),
            "{name} 缺构建门 `#if defined(CONFIG_IDF_TARGET_ESP32C6)`"
        );
    }

    for sig in [
        "uint32_t zl_bt_ble_advertise(const uint8_t *name, uint32_t len);",
        "uint32_t zl_bt_advertising(void);",
        "uint32_t zl_bt_stop(void);",
        "uint32_t zl_ieee802154_tx_broadcast(const uint8_t *payload, uint32_t len);",
        "uint32_t zl_ieee802154_channel(void);",
    ] {
        assert!(drivers.contains(sig), "drivers.h 缺声明：{sig}");
    }
    for def in [
        "uint32_t zl_bt_ble_advertise(",
        "uint32_t zl_bt_advertising(void)",
        "uint32_t zl_bt_stop(void)",
    ] {
        assert!(bt.contains(def), "bt.c 缺定义：{def}");
    }
    for def in [
        "uint32_t zl_ieee802154_tx_broadcast(",
        "uint32_t zl_ieee802154_channel(void)",
    ] {
        assert!(ieee.contains(def), "ieee802154.c 缺定义：{def}");
    }

    // 具名状态码：数值改了要两处一起改（cgen 也按这些宏判"这颗芯片有没有这份 HAL"）
    for code in [
        "ZL_BT_OK",
        "ZL_BT_ERR_INIT",
        "ZL_BT_ERR_ADV",
        "ZL_BT_ERR_ARG",
        "ZL_BT_ERR_TIMEOUT",
        "ZL_BT_ERR_NOT_INIT",
        "ZL_IEEE802154_OK",
        "ZL_IEEE802154_ERR_INIT",
        "ZL_IEEE802154_ERR_ARG",
        "ZL_IEEE802154_ERR_TX",
        "ZL_IEEE802154_ERR_TIMEOUT",
    ] {
        assert!(drivers.contains(code), "drivers.h 缺具名错误码 {code}");
    }
}

// ───────────────────────── ③ 构建清单 ↔ 库/表 ─────────────────────────

/// `idf.toml` 的 trigger + `libs_bt`/`libs_ieee802154` 必须与磁盘上和 `SOURCE.md` 的表对上。
///
/// 三件事一起断言，因为它们的失效方式是同一个（"清单说有、盘上没有"或"盘上有、表没有"），
/// 而症状都在**远离真因**的地方：链接期缺符号 / 别人 clone 下来编不过。
#[test]
fn build_manifest_lists_the_radio_archives_and_source_md_records_them() {
    let toml = read(&format!("{CHIP}/vendor/idf/idf.toml"));
    let source = read(&format!("{CHIP}/vendor/idf/SOURCE.md"));

    // trigger 必须覆盖六族（Wifi/Net 是基线，Bluetooth/Ieee802154 是射频，
    // Zigbee/Thread 是两条并列的协议栈）
    assert!(
        toml.contains(
            r#"trigger = ["Wifi", "Net", "Bluetooth", "Ieee802154", "Zigbee", "Thread"]"#
        ),
        "idf.toml 的 trigger 必须列出六族（按程序事实接管）"
    );

    // 每个按键里的归档：清单里有、盘上有、SOURCE.md 的表里有（字节数一致）
    for (key, libs) in [
        ("libs_bt", vec!["libbt.a", "libble_app.a", "libbtbb.a"]),
        ("libs_ieee802154", vec!["libieee802154.a", "libbtbb.a"]),
        // Zigbee 那三份 + 802.15.4 驱动本体（ZBOSS 的 MAC 传输层直接调 `esp_ieee802154_*`）
        (
            "libs_zigbee",
            vec![
                "libesp_zb_api_zczr.a",
                "libzboss_stack.zczr.a",
                "libzboss_port.a",
                "libieee802154.a",
                "libbtbb.a",
            ],
        ),
        // Thread：一份 OpenThread 协议栈（含 ESP port 层）+ 同一份 802.15.4 底座
        (
            "libs_openthread",
            vec!["libopenthread.a", "libieee802154.a", "libbtbb.a"],
        ),
    ] {
        let start = toml
            .find(&format!("{key} = ["))
            .unwrap_or_else(|| panic!("idf.toml 缺 {key}"));
        let rest = &toml[start..];
        let end = rest.find(']').expect("数组应以 ] 结束");
        let block = &rest[..=end];
        for lib in &libs {
            assert!(block.contains(lib), "{key} 应包含 {lib}");
        }
    }

    for lib in ["libbt.a", "libble_app.a", "libbtbb.a", "libieee802154.a"] {
        let path = root().join(format!("{CHIP}/vendor/idf/lib/{lib}"));
        let size = std::fs::metadata(&path)
            .unwrap_or_else(|e| panic!("归档 {} 不在盘上：{e}", path.display()))
            .len();
        let row_prefix = format!("| `lib/{lib}` | {size} |");
        assert!(
            source.contains(&row_prefix),
            "SOURCE.md 的 SHA-256 表缺 `lib/{lib}` 的 {size} 字节那一行（库换了表没换？）"
        );
        // 同一行里必须有一个 64 位十六进制（SHA-256 的位置被占着，不是空表）
        let line = source
            .lines()
            .find(|l| l.starts_with(&row_prefix))
            .expect("上面刚断言过");
        let hexish = line
            .split('`')
            .any(|seg| seg.len() == 64 && seg.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(
            hexish,
            "`lib/{lib}` 那一行没有 64 位十六进制 SHA-256：{line}"
        );
    }
}

// ───────────────────────── ④ Zigbee（协议栈，不是射频底座）─────────────────────────

/// `Zigbee` 种类：4 个方法、C 模板前缀 `zl_zigbee_`、`pending` 为空。
///
/// 与 `Bluetooth` / `Ieee802154` 同一个形状，但它**是另一层**（ZBOSS 协议栈跑在 802.15.4
/// 射频之上）⇒ 三个族各自一个 cgen 开关（`chip_bt` / `chip_ieee802154` / `chip_zigbee`）。
/// 这条断言钉住"别把 Zigbee 折进 802.15.4 的开关里"。
#[test]
fn spec_declares_the_zigbee_kind() {
    let spec = zl_json::parse(&read("spec/stdlib.json")).expect("stdlib.json 应是合法 JSON");
    let kinds = spec.arr_at("kinds").expect("kinds");
    let k = kinds
        .iter()
        .find(|k| k.str_at("family") == Some("Zigbee"))
        .expect("spec/stdlib.json 缺种类 Zigbee");

    let methods = k.arr_at("methods").expect("methods");
    let names: Vec<&str> = methods.iter().filter_map(|m| m.str_at("name")).collect();
    assert_eq!(
        names,
        vec!["start_coordinator", "role", "pan_id", "channel"],
        "Zigbee 的方法集合是闭集"
    );
    assert!(
        k.arr_at("pending").expect("pending").is_empty(),
        "Zigbee 的四个方法都实现了，不该有 pending"
    );
    // `role()` 的 0 是「没开始」，不是协调器 —— 这条语义写在芯片包 drivers.h 的具名码里，
    // spec 的 doc 必须说清楚（免得有人把 `role() == 0` 当成"协调器"）
    for m in methods {
        let c = m.str_at("c").expect("c 模板");
        assert!(
            c.starts_with("zl_zigbee_"),
            "Zigbee.{} 的 C 模板应调芯片包 HAL（zl_zigbee_*）：{c}",
            m.str_at("name").unwrap_or("?")
        );
    }
}

/// `drivers.h` 的 `ZL_ZIGBEE_*` ↔ `zigbee.c` 的四组定义，以及**为什么这族单独一个判据**。
///
/// 三件事一起断言：具名状态码 / 角色码 / 四个入口 / `.c` 的构建门。少任何一条，
/// 症状都会跑到远离真因的地方（链接期缺符号、或者裸机档因为缺 IDF 头编不过）。
#[test]
fn chip_package_declares_the_zigbee_hal() {
    let drivers = read(&format!("{CHIP}/drivers.h"));
    let zigbee = read(&format!("{CHIP}/zigbee.c"));

    assert!(
        zigbee.contains("#include \"drivers.h\""),
        "zigbee.c 必须 include drivers.h（具名状态码/签名只写一处）"
    );
    assert!(
        zigbee.contains("CONFIG_IDF_TARGET_ESP32C6"),
        "zigbee.c 缺构建门 `#if defined(CONFIG_IDF_TARGET_ESP32C6)`"
    );
    for sig in [
        "uint32_t zl_zigbee_start_coordinator(void);",
        "uint32_t zl_zigbee_role(void);",
        "uint32_t zl_zigbee_pan_id(void);",
        "uint32_t zl_zigbee_channel(void);",
    ] {
        assert!(drivers.contains(sig), "drivers.h 缺声明：{sig}");
    }
    for def in [
        "uint32_t zl_zigbee_start_coordinator(void) {",
        "uint32_t zl_zigbee_role(void) {",
        "uint32_t zl_zigbee_pan_id(void) {",
        "uint32_t zl_zigbee_channel(void) {",
    ] {
        assert!(zigbee.contains(def), "zigbee.c 缺定义：{def}");
    }
    for code in [
        "ZL_ZIGBEE_OK",
        "ZL_ZIGBEE_ERR_INIT",
        "ZL_ZIGBEE_ERR_START",
        "ZL_ZIGBEE_ERR_TIMEOUT",
        "ZL_ZIGBEE_ROLE_NOT_STARTED",
        "ZL_ZIGBEE_ROLE_COORDINATOR",
        "ZL_ZIGBEE_ROLE_ROUTER",
        "ZL_ZIGBEE_ROLE_ED",
        "ZL_ZIGBEE_ROLE_NONE",
    ] {
        assert!(drivers.contains(code), "drivers.h 缺具名码 {code}");
    }

    // **调用序列的每一步都必须在**：少一步就不是"协调器自建网络"了
    // （`esp_zb_platform_config` 显式给平台配置；`esp_zb_start(false)` 立刻返回；
    //  `esp_zb_main_loop_iteration()` 在任务里转；建网在 SKIP_STARTUP 信号里发起）。
    for call in [
        "esp_zb_platform_config(&platform)",
        "esp_zb_init(&nwk_cfg)",
        "esp_zb_device_register(ep_list)",
        "esp_zb_set_primary_network_channel_set(",
        "esp_zb_start(false)",
        "esp_zb_main_loop_iteration()",
        "ESP_ZB_ZDO_SIGNAL_SKIP_STARTUP",
        "esp_zb_bdb_start_top_level_commissioning(ESP_ZB_BDB_MODE_NETWORK_FORMATION)",
        "esp_zb_get_pan_id()",
        "esp_zb_get_current_channel()",
        "esp_zb_get_short_address()",
        "esp_zb_app_signal_handler",
    ] {
        assert!(zigbee.contains(call), "zigbee.c 的调用序列缺一步：{call}");
    }
}

/// 三份 Zigbee 归档：盘上有、`SOURCE.md` 的表里有（字节数 + 64 位十六进制）。
///
/// 与 BT / 802.15.4 那一条同一条理由：**库换了表没换**是"在别人机器上崩在链接期"的经典来源。
#[test]
fn zigbee_archives_are_on_disk_and_recorded_in_source_md() {
    let source = read(&format!("{CHIP}/vendor/idf/SOURCE.md"));
    for lib in [
        "libesp_zb_api_zczr.a",
        "libzboss_stack.zczr.a",
        "libzboss_port.a",
    ] {
        let path = root().join(format!("{CHIP}/vendor/idf/lib/{lib}"));
        let size = std::fs::metadata(&path)
            .unwrap_or_else(|e| panic!("归档 {} 不在盘上：{e}", path.display()))
            .len();
        let row_prefix = format!("| `{lib}` | {size} |");
        assert!(
            source.contains(&row_prefix),
            "SOURCE.md 缺 `{lib}` 的 {size} 字节那一行（库换了表没换？）"
        );
        let line = source
            .lines()
            .find(|l| l.starts_with(&row_prefix))
            .expect("上面刚断言过");
        let hexish = line
            .split('`')
            .any(|seg| seg.len() == 64 && seg.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(hexish, "`{lib}` 那一行没有 64 位十六进制 SHA-256：{line}");
    }
}

// ───────────────────────── ⑤ Thread（OpenThread：与 Zigbee 并列的另一条协议栈）────────────────

/// `Thread` 种类：4 个方法、C 模板前缀 `zl_thread_`、`pending` 为空。
///
/// 与 `Zigbee` 同一个形状，但它是**另一条协议栈**（OpenThread 跑在同一份 802.15.4 射频上）
/// ⇒ 四个族各有一个 cgen 开关（`chip_bt` / `chip_ieee802154` / `chip_zigbee` / `chip_thread`）。
/// 这条断言钉住"别把 Thread 折进 Zigbee 或 802.15.4 的开关里"。
#[test]
fn spec_declares_the_thread_kind() {
    let spec = zl_json::parse(&read("spec/stdlib.json")).expect("stdlib.json 应是合法 JSON");
    let kinds = spec.arr_at("kinds").expect("kinds");
    let k = kinds
        .iter()
        .find(|k| k.str_at("family") == Some("Thread"))
        .expect("spec/stdlib.json 缺种类 Thread");

    let methods = k.arr_at("methods").expect("methods");
    let names: Vec<&str> = methods.iter().filter_map(|m| m.str_at("name")).collect();
    assert_eq!(
        names,
        vec!["start", "role", "rloc", "channel"],
        "Thread 的方法集合是闭集"
    );
    assert!(
        k.arr_at("pending").expect("pending").is_empty(),
        "Thread 的四个方法都实现了，不该有 pending"
    );
    for m in methods {
        let c = m.str_at("c").expect("c 模板");
        assert!(
            c.starts_with("zl_thread_"),
            "Thread.{} 的 C 模板应调芯片包 HAL（zl_thread_*）：{c}",
            m.str_at("name").unwrap_or("?")
        );
    }
    // `role()` 的 0 是「没起来」，leader 是 4 —— 这条语义写在芯片包 drivers.h 的具名码里，
    // spec 的 doc 必须说清楚（免得有人把 `role() == 0` 当成 leader）。
    let role_doc = methods
        .iter()
        .find(|m| m.str_at("name") == Some("role"))
        .and_then(|m| m.str_at("doc"))
        .expect("Thread.role 的 doc");
    assert!(
        role_doc.contains("leader"),
        "Thread.role 的 doc 必须点名 leader"
    );
}

/// `drivers.h` 的 `ZL_THREAD_*` ↔ `thread.c` 的四组定义、调用序列与构建门。
///
/// 三件事一起断言：具名状态码 / 角色码 / 四个入口 / `.c` 的构建门与调用序列。少任何一条，
/// 症状都会跑到远离真因的地方（链接期缺符号、或者裸机档因为缺 IDF 头编不过）。
#[test]
fn chip_package_declares_the_thread_hal() {
    let drivers = read(&format!("{CHIP}/drivers.h"));
    let thread = read(&format!("{CHIP}/thread.c"));

    assert!(
        thread.contains("#include \"drivers.h\""),
        "thread.c 必须 include drivers.h（具名状态码/签名只写一处）"
    );
    assert!(
        thread.contains("CONFIG_IDF_TARGET_ESP32C6"),
        "thread.c 缺构建门 `#if defined(CONFIG_IDF_TARGET_ESP32C6)`"
    );
    for sig in [
        "uint32_t zl_thread_start(void);",
        "uint32_t zl_thread_role(void);",
        "uint32_t zl_thread_rloc(void);",
        "uint32_t zl_thread_channel(void);",
    ] {
        assert!(drivers.contains(sig), "drivers.h 缺声明：{sig}");
    }
    for def in [
        "uint32_t zl_thread_start(void) {",
        "uint32_t zl_thread_role(void) {",
        "uint32_t zl_thread_rloc(void) {",
        "uint32_t zl_thread_channel(void) {",
    ] {
        assert!(thread.contains(def), "thread.c 缺定义：{def}");
    }
    for code in [
        "ZL_THREAD_OK",
        "ZL_THREAD_ERR_INIT",
        "ZL_THREAD_ERR_START",
        "ZL_THREAD_ERR_TIMEOUT",
        "ZL_THREAD_ROLE_NOT_STARTED",
        "ZL_THREAD_ROLE_DETACHED",
        "ZL_THREAD_ROLE_CHILD",
        "ZL_THREAD_ROLE_ROUTER",
        "ZL_THREAD_ROLE_LEADER",
    ] {
        assert!(drivers.contains(code), "drivers.h 缺具名码 {code}");
    }

    // **调用序列的每一步都必须在**：少一步就不是"节点自己起 Thread 并自成一网"了
    // （`esp_openthread_init` 吃平台配置；`auto_start` 生成数据集并开 Ip6/Thread；
    //  `launch_mainloop` 在任务里转；三个查询走 API 锁）。
    for call in [
        "nvs_flash_init()",
        "esp_vfs_eventfd_register(",
        "esp_openthread_init(&config)",
        "esp_openthread_get_instance()",
        "esp_openthread_auto_start(NULL)",
        "esp_openthread_launch_mainloop()",
        "esp_openthread_lock_acquire(",
        "otThreadGetDeviceRole(",
        "otThreadGetRloc16(",
        "otLinkGetChannel(",
        "RADIO_MODE_NATIVE",
        "HOST_CONNECTION_MODE_NONE",
    ] {
        assert!(thread.contains(call), "thread.c 的调用序列缺一步：{call}");
    }
}

/// `libopenthread.a`：盘上有、`SOURCE.md` 的表里有（字节数 + 64 位十六进制），
/// 并且 **ABI 取证**（`memcpy(..., 0xd0)` 那几条）也记在 SOURCE.md 里。
///
/// ABI 那一条为什么也要钉：那 5（＋6）个头来自 esp-idf **v5.1.4 tag**，与归档的 ref
/// 差 674 提交。若哪天有人换了归档而没重核结构体布局，症状会是"协议栈初始化阶段随机崩溃"
/// —— 离真因非常远。断言 SOURCE.md 里留着偏移/尺寸的原文，等于把当时的取证固定下来。
#[test]
fn thread_archive_and_abi_evidence_are_recorded_in_source_md() {
    let source = read(&format!("{CHIP}/vendor/idf/SOURCE.md"));
    let lib = "libopenthread.a";
    let path = root().join(format!("{CHIP}/vendor/idf/lib/{lib}"));
    let size = std::fs::metadata(&path)
        .unwrap_or_else(|e| panic!("归档 {} 不在盘上：{e}", path.display()))
        .len();
    let row_prefix = format!("| `{lib}` | {size} |");
    assert!(
        source.contains(&row_prefix),
        "SOURCE.md 缺 `{lib}` 的 {size} 字节那一行（库换了表没换？）"
    );
    let line = source
        .lines()
        .find(|l| l.starts_with(&row_prefix))
        .expect("上面刚断言过");
    assert!(
        line.split('`')
            .any(|seg| seg.len() == 64 && seg.chars().all(|c| c.is_ascii_hexdigit())),
        "`{lib}` 那一行没有 64 位十六进制 SHA-256：{line}"
    );
    for needle in ["0xd0", "0x70", "0xc8", "memcpy"] {
        assert!(
            source.contains(needle),
            "SOURCE.md 缺 ABI 取证里的 `{needle}`（那几条 objdump 证据别删）"
        );
    }
    // 本轮补的依赖头：每份都要有"字节数 + SHA-256"那一行
    for h in [
        "include/esp_rom/include/esp_rom_gpio.h",
        "include/hal/include/hal/spi_types.h",
        "include/driver/spi_common.h",
        "include/driver/gpio_etm.h",
        "include/esp_system/include/esp_ipc.h",
        "include/esp_hw_support/include/intr_types.h",
    ] {
        let hp = root().join(format!("{CHIP}/vendor/idf/{h}"));
        let hsize = std::fs::metadata(&hp)
            .unwrap_or_else(|e| panic!("{h} 不在盘上：{e}"))
            .len();
        assert!(
            source.contains(&format!("| `{h}` | {hsize} |")),
            "SOURCE.md 缺 `{h}` 的 {hsize} 字节那一行"
        );
    }
}

/// `%.*s`（`*` 精度）这个 printf 引擎的补丁**只在声明了 `Thread` 的构建里编**。
///
/// 真板证据（`examples/thread-c6/README.md` §4.2）：OpenThread 的日志前缀是
/// `"%.*s%s: "`，而 `zl_esp_libc.c` 的引擎原来不认 `*` ⇒ 精度实参被当成 `%s` 的指针
/// （`MTVAL=0xE` 的 Load access fault）。补丁必须门控：那个文件是所有 IDF 构建共用的，
/// 无条件改会让 WiFi / BLE / 802.15.4 / Zigbee 四个镜像变字节（硬约束：逐字节不变）。
#[test]
fn star_format_support_is_gated_to_thread_builds() {
    let main = read("crates/zl/src/main.rs");
    let libc = read(&format!("{CHIP}/vendor/idf/src/zl_esp_libc.c"));
    // ① 引擎里有那段代码，但被 `ZL_LIBC_STAR_FORMAT` 包着
    assert!(
        libc.contains("ZL_LIBC_STAR_FORMAT"),
        "zl_esp_libc.c 缺 `ZL_LIBC_STAR_FORMAT` 门控（`%.*s` 的修复）"
    );
    assert!(
        libc.contains("prec"),
        "zl_esp_libc.c 的 `%.*s` 精度处理不见了"
    );
    // ② 只有程序声明了 `Thread` 才加这个 `-D`
    assert!(
        main.contains("\"-DZL_LIBC_STAR_FORMAT=1\""),
        "main.rs 没有给 Thread 构建加 `-DZL_LIBC_STAR_FORMAT=1`"
    );
    let i = main
        .find("\"-DZL_LIBC_STAR_FORMAT=1\"")
        .expect("上面刚断言过");
    let before = &main[..i];
    let window = &before[before.len().saturating_sub(400)..];
    assert!(
        window.contains("Some(\"Thread\")"),
        "`-DZL_LIBC_STAR_FORMAT=1` 必须挂在「程序声明了 Thread」这个条件里"
    );
}
