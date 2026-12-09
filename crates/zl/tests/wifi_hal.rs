//! **`Wifi` / `Net` 的语言层接线**（`spec/stdlib.md` §2.6）与**芯片包 HAL 契约**。
//!
//! 这一轮的缺口是"ZL 程序调不到 WiFi"：`wifi.c` 里的 `zl_wifi_scan()` 等函数早就链进镜像，
//! 但 `spec/stdlib.json` 里**没有 `Wifi` 种类**，cgen 也就发不出调用。本文件把三件事钉住：
//!
//! 1. **规范**：`spec/stdlib.json` 声明了 `Wifi`（五个**已实现**方法）与 `Net`（六个
//!    **pending** 方法 + 逐方法的 `pendingNotes`）—— 方法集合是闭集，改了这里就该红；
//! 2. **语言层真的认**：示例 `examples/wifi-scan`（`periph wifi: Wifi` + `scan` / `join` /
//!    `ip` / `rssi` / `disconnect`）`zl check` 无问题；而 `Net.ping` 用时报 `E2001` 且
//!    note 里**点名缺什么**（lwIP 的 ICMP 接线），不是一句"尚未实现"糊过去；
//! 3. **契约两端对上**：`drivers.h` 的声明 ↔ `wifi.c` 的定义（五个函数 + 具名错误码），
//!    以及**生成的 C 真的调用它们**（`zl build --emit-c` 的产物里逐条出现）。
//!
//! 还钉一条**凭据规矩**：`-DZL_WIFI_SSID="…"` 必须出现在**编译命令行**上、而**不许**
//! 出现在生成的 C 里（凭据不进源码/产物文本）。用的是一次性的 CC 包装脚本（记录 argv
//! 再 exec clang），凭据全是假值。

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("读 {rel} 失败：{e}"))
}

/// 找一个带 riscv32 后端的 clang（与 `esp_boot_chain.rs` / `esp_image.rs` 同一策略）。
fn riscv_clang() -> Option<String> {
    for cand in [
        "/opt/homebrew/opt/llvm/bin/clang",
        "clang",
        "cc",
        "/usr/bin/clang",
    ] {
        let ok = Command::new(cand)
            .arg("--print-targets")
            .output()
            .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("riscv32"))
            .unwrap_or(false);
        if ok {
            return Some(cand.to_string());
        }
    }
    None
}

fn fresh(tag: &str) -> PathBuf {
    let dir = root().join("target/zl-e2e").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    dir
}

/// 一个只依赖**真实板级包**的夹具（因此也间接依赖真实芯片包 `espressif/esp32c3`）。
fn fixture(tag: &str, src_name: &str, body: &str) -> PathBuf {
    let dir = fresh(tag);
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname        = \"zhul/wifi-hal-fixture\"\nversion     = \"0.1.0\"\n\
         kind        = \"app\"\ndescription = \"WiFi 语言层回归夹具\"\nlicense     = \"MIT OR Apache-2.0\"\n\
         zl          = \">=0.3.0\"\nauthors     = [\"Zhul\"]\n\n[dependencies]\n\
         \"air2m/core_esp32c3\" = { path = \"../../../packages/board/air2m/core_esp32c3\" }\n",
    )
    .unwrap();
    std::fs::write(
        dir.join(format!("src/{src_name}.zl")),
        format!("import \"air2m/core_esp32c3\" as board\n\n{body}"),
    )
    .unwrap();
    dir
}

// ───────────────────────── ① 规范：两个新种类 ─────────────────────────

/// `spec/stdlib.json` 里 `Wifi` 是**九个已实现方法**（STA 五个 + AP/HTTP 四个）、
/// `Net` 是**六个 pending 方法**，且每个 pending 方法都有 `pendingNotes`
/// （用时报错要能点名缺什么）。
#[test]
fn spec_declares_wifi_and_net_kinds() {
    let spec = zl_json::parse(&read("spec/stdlib.json")).expect("stdlib.json 应是合法 JSON");
    let kinds = spec.arr_at("kinds").expect("kinds");
    let kind = |family: &str| {
        kinds
            .iter()
            .find(|k| k.str_at("family") == Some(family))
            .unwrap_or_else(|| panic!("spec/stdlib.json 缺种类 {family}"))
    };

    let wifi = kind("Wifi");
    assert_eq!(wifi.arr_at("paths").unwrap().len(), 1);
    let methods = wifi.arr_at("methods").expect("Wifi.methods");
    let names: Vec<&str> = methods.iter().filter_map(|m| m.str_at("name")).collect();
    assert_eq!(
        names,
        vec![
            "scan",
            "join",
            "ip",
            "rssi",
            "disconnect",
            "ap_start",
            "ap_stop",
            "ap_ip",
            "http_serve"
        ],
        "Wifi 的方法集合是闭集（顺序即文档顺序）；AP/HTTP 四个在 C6 上实现"
    );
    assert!(
        wifi.arr_at("pending").expect("pending").is_empty(),
        "Wifi 的九个方法都实现了，不该有 pending"
    );
    // 每个方法的 C 模板都必须以 `zl_wifi_` 开头（HAL 契约的名字，不是别的符号）
    for m in methods {
        let c = m.str_at("c").expect("c 模板");
        assert!(
            c.starts_with("zl_wifi_"),
            "Wifi.{} 的 C 模板应调芯片包 HAL：{c}",
            m.str_at("name").unwrap_or("?")
        );
    }
    let scan = methods
        .iter()
        .find(|m| m.str_at("name") == Some("scan"))
        .unwrap();
    assert_eq!(scan.str_at("ret"), Some("u32"), "scan 返回具名状态码");
    let params: Vec<&str> = scan
        .arr_at("params")
        .expect("params")
        .iter()
        .filter_map(|p| p.as_str())
        .collect();
    assert_eq!(
        params,
        vec!["inout u8[]", "inout i16[]", "inout u32[]", "u32"],
        "scan(out_ssids, out_rssis, out_n, limit)"
    );

    let net = kind("Net");
    assert!(
        net.arr_at("methods").expect("methods").is_empty(),
        "Net 一个方法都没实现 ⇒ methods 必须是空的（不许把 pending 混进 methods）"
    );
    let pending: Vec<&str> = net
        .arr_at("pending")
        .expect("pending")
        .iter()
        .filter_map(|p| p.as_str())
        .collect();
    assert_eq!(
        pending,
        vec![
            "ping",
            "tcp_connect",
            "tcp_send",
            "tcp_recv",
            "tcp_close",
            "dns_resolve"
        ]
    );
    let notes = net.get("pendingNotes").expect("Net.pendingNotes");
    for name in &pending {
        assert!(
            notes.str_at(name).is_some_and(|s| !s.is_empty()),
            "Net.{name} 没有 pendingNotes：用时报错就只能说「尚未实现」"
        );
    }
}

// ───────────────────────── ② 语言层真的认 ─────────────────────────

/// 示例 `examples/wifi-scan` 真的用了五个方法 ⇒ `zl check` 必须无问题。
#[test]
fn example_uses_every_wifi_method_and_checks_clean() {
    let out = Command::new(zl())
        .args(["check", "examples/wifi-scan/src/main.zl"])
        .current_dir(root())
        .output()
        .expect("运行 zl check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        out.status.success() && text.contains("无问题"),
        "示例应当通过（它是语言层的真用例）：\n{text}"
    );
    // 五个方法都要**出现在源码里**（不是只在注释里）：这是"示例真的调了"的静态证据，
    // 生成 C 那一侧的证据在 `generated_c_calls_the_wifi_hal`。
    let src = read("examples/wifi-scan/src/main.zl");
    for call in [
        "wifi.scan(",
        "wifi.join(",
        "wifi.ip()",
        "wifi.rssi()",
        "wifi.disconnect()",
    ] {
        assert!(src.contains(call), "示例里少了 `{call}`");
    }
}

/// `Net.ping` 是 pending ⇒ 用时报 `E2001`，且 note 里点名**缺 lwIP 的接线**。
#[test]
fn net_methods_name_what_is_missing() {
    let dir = fixture(
        "wifi-hal-net-pending",
        "net_pending",
        "periph net: Net\n\nstate S = { ip: u32 = 0 }\n\n\
         every 100ms {\n  let v: u16 = net.ping(0u32, 1000u32)\n}\n",
    );
    let out = Command::new(zl())
        .args(["check", "src/net_pending.zl"])
        .current_dir(&dir)
        .output()
        .expect("运行 zl check");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        text.contains("error[E2001]"),
        "Net.ping 应当报 E2001（已声明但尚未实现）：\n{text}"
    );
    assert!(
        text.contains("lwIP"),
        "E2001 的 note 应当点名缺什么（`Net.ping` 的 pendingNotes 写了 lwIP 的 ICMP 接线）：\n{text}"
    );
    assert!(
        !text.contains("无问题"),
        "pending 方法不许被静默接受：\n{text}"
    );
}

// ───────────────────────── ③ HAL 契约两端对上 ─────────────────────────

/// `drivers.h` 的声明 ↔ `wifi.c` 的定义：五个入口 + 具名错误码，一个都不许少。
#[test]
fn chip_package_declares_the_wifi_hal() {
    let drivers = read("packages/chip/espressif/esp32c3/drivers.h");
    let wifi_c = read("packages/chip/espressif/esp32c3/wifi.c");
    // wifi.c **include** drivers.h（唯一来源）而不是自己再抄一套错误码
    assert!(
        wifi_c.contains("#include \"drivers.h\""),
        "wifi.c 必须 include drivers.h（错误码/签名只写一处）"
    );
    // 五个入口：声明 + 定义都在
    for (sig, def) in [
        ("uint32_t zl_wifi_scan(", "uint32_t zl_wifi_scan("),
        ("uint32_t zl_wifi_join(", "uint32_t zl_wifi_join("),
        ("uint32_t zl_wifi_ip(void);", "uint32_t zl_wifi_ip(void)"),
        ("int32_t zl_wifi_rssi(void);", "int32_t zl_wifi_rssi(void)"),
        (
            "uint32_t zl_wifi_disconnect(void);",
            "uint32_t zl_wifi_disconnect(void)",
        ),
    ] {
        assert!(drivers.contains(sig), "drivers.h 缺声明：{sig}");
        assert!(wifi_c.contains(def), "wifi.c 缺定义：{def}");
    }
    // 具名错误码：0 = 成功，其余逐个具名（不静默）
    for code in [
        "ZL_WIFI_OK",
        "ZL_WIFI_ERR_NO_CRED",
        "ZL_WIFI_ERR_INIT",
        "ZL_WIFI_ERR_ARG",
        "ZL_WIFI_ERR_SCAN",
        "ZL_WIFI_ERR_JOIN",
        "ZL_WIFI_ERR_DISCONNECT",
        "ZL_WIFI_ERR_NOT_INIT",
    ] {
        assert!(drivers.contains(code), "drivers.h 缺具名错误码 {code}");
    }
    // 缓冲契约（ZL 侧按它开数组）
    assert!(drivers.contains("ZL_WIFI_SSID_STRIDE 33u"));
    // 五个入口都被**钉进镜像**（keep 表）：否则 --gc-sections 会把它们连同整条 vendor 链回收
    for f in [
        "zl_wifi_scan",
        "zl_wifi_join",
        "zl_wifi_ip",
        "zl_wifi_rssi",
        "zl_wifi_disconnect",
    ] {
        let line = format!("(void *){f},");
        assert!(
            wifi_c.contains(&line),
            "wifi.c 的 zl_wifi_hal_keep 里缺 {f}（链接器会回收它）"
        );
    }
}

// ───────────────────────── ④ 生成的 C + 凭据注入 ─────────────────────────

/// 跑一次 `zl build --emit-c`：生成的 C 里五个入口都**真的被调用**，且
/// `ZL_WIFI_SSID` / `ZL_WIFI_PASS` 只出现在**编译命令行**（`-D`）上、不在 C 源里。
///
/// 为什么用 CC 包装脚本：`zl build` 不打印 `cc` 的 argv，而"凭据编成 `-D`"这件事的
/// 证据只能在 argv 上看到（这也顺带证明**没有**把它写进生成的 C —— 那是凭据进仓库/
/// 进产物的另一条路）。
#[test]
fn generated_c_calls_the_wifi_hal_and_keeps_credentials_out_of_source() {
    let Some(cc) = riscv_clang() else {
        eprintln!("跳过：本机没有带 riscv32 后端的 clang");
        return;
    };
    let dir = fixture(
        "wifi-hal-emit",
        "wifi_emit",
        "periph console: Uart(baud = 115_200) on board.uart1\n\
         periph dbg: Dbg on console\nperiph wifi: Wifi\n\n\
         state S = {\n  ssids: u8[33] = 0,\n  rssis: i16[1] = 0,\n  n: u32[1] = 0,\n\
         \x20 ssid: u8[1] = 0,\n  pass: u8[1] = 0,\n  st: u32 = 0,\n  ip: u32 = 0,\n}\n\n\
         fn main() {\n\
         \x20 state.st = wifi.scan(inout state.ssids, inout state.rssis, inout state.n, 1u32)\n\
         \x20 state.st = wifi.join(state.ssid, state.pass)\n\
         \x20 state.ip = wifi.ip()\n\
         \x20 state.st = wifi.rssi() as u32\n\
         \x20 state.st = wifi.disconnect()\n}\n",
    );
    // CC 包装：把 argv 逐行记到日志，再 exec 真正的 clang（版本/目标探测也会走它，无所谓）
    let log = dir.join("cc-argv.log");
    let wrapper = dir.join("cc-wrapper.sh");
    std::fs::write(
        &wrapper,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\nexec '{}' \"$@\"\n",
            log.display(),
            cc
        ),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let emit = dir.join("main.c");
    let out = Command::new(zl())
        .args([
            "build",
            "--target",
            "zhul/rv32imc",
            "--cc",
            wrapper.to_str().unwrap(),
            "--emit-c",
            emit.to_str().unwrap(),
            "--rebuild",
            "src/wifi_emit.zl",
        ])
        // 凭据是**假值**：只用来证明"环境变量 → `-D`"这条链路通，不是任何真实凭据
        .env("ZL_WIFI_SSID", "fake-ssid-for-test")
        .env("ZL_WIFI_PASS", "fake-pass-for-test")
        .current_dir(&dir)
        .output()
        .expect("运行 zl build");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "构建应当成功：\n{text}");
    let emitted = std::fs::read_to_string(&emit).expect("生成的 C");
    // 五个入口都真的被调用（不是只声明）
    for call in [
        "zl_wifi_scan(zl_state.ssids, 33u, zl_state.rssis, 1u, zl_state.n, 1u, (u32)1u)",
        "zl_wifi_join(zl_state.ssid, 1u, zl_state.pass, 1u)",
        "zl_wifi_ip()",
        "zl_wifi_rssi()",
        "zl_wifi_disconnect()",
    ] {
        assert!(
            emitted.contains(call),
            "生成的 C 里缺 `{call}`：\n{emitted}"
        );
    }
    // 契约块（告诉读者这条链落在哪、缺了会怎样）
    assert!(
        emitted.contains("WiFi / `Net` 的芯片 HAL 契约"),
        "生成的 C 里应有 WiFi 契约块"
    );
    // 凭据：**不许**出现在生成的 C 里（源码/产物文本都不含凭据）
    assert!(
        !emitted.contains("fake-ssid-for-test") && !emitted.contains("fake-pass-for-test"),
        "凭据不许进生成的 C：\n{emitted}"
    );
    // 凭据：**必须**出现在编译命令行上（`-D` 带 C 字符串字面量的引号）
    let argv = std::fs::read_to_string(&log).expect("CC 的 argv 日志");
    assert!(
        argv.contains("-DZL_WIFI_SSID=\"fake-ssid-for-test\""),
        "编译命令行缺 `-DZL_WIFI_SSID=\"…\"`：\n{argv}"
    );
    assert!(
        argv.contains("-DZL_WIFI_PASS=\"fake-pass-for-test\""),
        "编译命令行缺 `-DZL_WIFI_PASS=\"…\"`：\n{argv}"
    );
    // 没有注入时**不定义**宏（默认值绝不进仓库；`wifi.c` 走 `ZL_WIFI_ERR_NO_CRED`）
    let out2 = Command::new(zl())
        .args([
            "build",
            "--target",
            "zhul/rv32imc",
            "--cc",
            cc.as_str(),
            "--emit-c",
            dir.join("main2.c").to_str().unwrap(),
            "--rebuild",
            "src/wifi_emit.zl",
        ])
        .env_remove("ZL_WIFI_SSID")
        .env_remove("ZL_WIFI_PASS")
        .current_dir(&dir)
        .output()
        .expect("运行第二次 zl build");
    assert!(
        out2.status.success(),
        "没凭据时构建也要能过（运行时返回 NO_CRED，而不是编不过）：\n{}{}",
        String::from_utf8_lossy(&out2.stdout),
        String::from_utf8_lossy(&out2.stderr)
    );
}
