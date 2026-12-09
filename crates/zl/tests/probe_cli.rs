//! 统一探针命令面（`spec/probes.md`）：**JSON 与 text 同源**、点名错误、退出码、`--dry-run`。
//!
//! 这些是**单元测试**：验的是命令面与契约（字段、错误码、退出码），不碰真实硬件
//! （真机 HIL 不在zhul做）。`probe-rs` 后端真跑一条的断言是"设备不在时**点名**报错"，
//! 而本机确实没有调试探针 —— 插上探针时它会改判成"必须连得上"（两支都断言，不静默跳过）。

use std::path::{Path, PathBuf};
use std::process::Command;

use zl_json::Json;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn fresh(tag: &str) -> PathBuf {
    let root = workspace_root().join(format!("target/zl-e2e/probe-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 跑一次 `zl`，返回（退出码, stdout, stdout+stderr）。
fn run_parts(dir: &Path, home: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(zl())
        .args(args)
        .env("ZL_HOME", home)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let combined = format!("{stdout}{}", String::from_utf8_lossy(&out.stderr));
    (out.status.code().unwrap_or(-1), stdout, combined)
}

/// 跑一次 `zl`，返回（退出码, stdout+stderr）—— 人读断言用（提示走 stderr 也算）。
fn run(dir: &Path, home: &Path, args: &[&str]) -> (i32, String) {
    let (code, _stdout, combined) = run_parts(dir, home, args);
    (code, combined)
}

/// 跑一次 `--format json`，返回（退出码, 解析后的 JSON, stdout+stderr）。
///
/// **只解析 stdout**：JSON 是 stdout 上的那一个对象，提示走 stderr（这样管道给 agent 才干净）。
fn run_json(dir: &Path, home: &Path, args: &[&str]) -> (i32, Json, String) {
    let mut a: Vec<&str> = args.to_vec();
    a.push("--format");
    a.push("json");
    let (code, stdout, combined) = run_parts(dir, home, &a);
    let v = zl_json::parse(&stdout).unwrap_or_else(|e| {
        panic!(
            "`zl {}` 的 stdout 不是合法 JSON（{e}）：\n{stdout}",
            args.join(" ")
        );
    });
    (code, v, combined)
}

/// text 与 json 里 `key=value` 的写法：空值渲染成 `-`。
fn kv(key: &str, v: Option<&str>) -> String {
    match v {
        Some(s) if !s.is_empty() => format!("{key}={s}"),
        _ => format!("{key}=-"),
    }
}

/// **同源对账**：JSON 里的每个机器可读字段，text 里都能按 `key=value` 找到。
///
/// 这是"不许各写一套"的可执行判据：谁把 text 改成另一份数据，这条立刻红。
fn assert_same_source(json: &Json, text: &str, label: &str) {
    let probe = json.get("probe").expect("probe 字段");
    let target = json.get("target").expect("target 字段");
    let mut want: Vec<String> = vec![
        kv("probe", probe.str_at("name")),
        kv("backend", probe.str_at("backend")),
        format!(
            "present={}",
            match probe.get("present").unwrap() {
                Json::Bool(b) => *b,
                other => panic!("present 应是布尔：{other:?}"),
            }
        ),
        kv("serial", probe.str_at("serial")),
        kv("capability", json.str_at("capability")),
        format!(
            "ok={}",
            match json.get("ok").unwrap() {
                Json::Bool(b) => *b,
                other => panic!("ok 应是布尔：{other:?}"),
            }
        ),
        kv("chip", target.str_at("chip")),
        kv("core", target.str_at("core")),
    ];
    if let Some(Json::Obj(_)) = json.get("error") {
        let e = json.get("error").unwrap();
        want.push(format!("error[{}]", e.str_at("code").unwrap_or("?")));
        want.push(kv("kind", e.get("detail").and_then(|d| d.str_at("kind"))));
    }
    for w in want {
        assert!(
            text.contains(&w),
            "{label}：text 里应有 `{w}`（JSON 有、text 没有就是两套实现）\n--- text ---\n{text}"
        );
    }
}

/// 探针包目录（仓库里三个内置 external-tool 包 + 自研原生后端）。
fn builtin_probe_dir(name: &str) -> PathBuf {
    workspace_root().join("packages/probe").join(name)
}

/// `zl probe list --format json`：三个内置外部工具包 + 自研后端，且带 `present` 与能力矩阵。
#[test]
fn list_reports_builtins_and_the_native_backend() {
    let dir = fresh("list");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "list"]);
    assert_eq!(code, 0, "列出探针应成功：{out}");
    assert!(json.bool_at("ok") == Some(true), "{out}");
    let probes = json
        .get("result")
        .and_then(|r| r.arr_at("probes"))
        .expect("result.probes");
    let names: Vec<&str> = probes.iter().filter_map(|p| p.str_at("name")).collect();
    for want in ["zhul/stlink", "zhul/jlink", "zhul/dap", "zhul/probe-rs"] {
        assert!(names.contains(&want), "应列出 {want}：{names:?}");
    }
    // 自研后端的矩阵：有 flash/verify/regs/bp，**没有 debug**（如实标注，不假装）
    let native = probes
        .iter()
        .find(|p| p.str_at("name") == Some("zhul/probe-rs"))
        .expect("自研后端应在列表里");
    assert_eq!(native.str_at("backend"), Some("probe-rs"));
    assert!(
        matches!(native.get("present"), Some(Json::Bool(_))),
        "每个探针都要有 present：{native:?}"
    );
    let caps: Vec<&str> = native
        .arr_at("capabilities")
        .expect("能力矩阵")
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    for want in [
        "flash", "verify", "reset", "halt", "run", "step", "regs", "read", "write", "erase", "bp",
    ] {
        assert!(caps.contains(&want), "原生后端应支持 {want}：{caps:?}");
    }
    assert!(
        !caps.contains(&"debug"),
        "原生后端不做 GDB server：不许声明 debug（应点名 E9308）：{caps:?}"
    );
    assert!(
        json.get("result").unwrap().int_at("count").unwrap_or(0) >= 4,
        "count 应 >= 4：{out}"
    );
}

/// text 与 json **数据同源**（四条命令各对一次账），且退出码与 `--format` 无关。
#[test]
fn json_and_text_are_the_same_source() {
    let dir = fresh("same-source");
    let home = dir.join("home");
    // 先准备一个"没有能力"的假探针包与一个假产物
    let (stub, _marker) = stub_probe(&dir, "same-source", "");
    let art = dir.join("app.bin");
    std::fs::write(&art, [0u8; 8]).unwrap();
    let art_s = art.to_str().unwrap();
    let stub_s = stub.to_str().unwrap();

    let cases: Vec<Vec<&str>> = vec![
        vec!["probe", "list"],
        // 能力不支持：E9308
        vec!["probe", "regs", "--probe", stub_s],
        // 探针不在：E9321（本机没有调试探针）
        vec![
            "probe",
            "reset",
            "--probe",
            "zhul/probe-rs",
            "--chip",
            "STM32F103C8",
        ],
        // dry-run：计划用 JSON 里的字段表达
        vec![
            "flash",
            art_s,
            "--probe",
            stub_s,
            "--addr",
            "0x08000000",
            "--dry-run",
        ],
        // 串口引导（R4）：拿不到芯片包的引导条件 ⇒ E9320，两种格式都要点名
        vec![
            "probe",
            "erase",
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            "/dev/cu.zl-no-such-port",
            "--dry-run",
        ],
        // 串口引导：串口打不开 ⇒ E9321（这个路径在任何机器上都稳定：设备名不可能存在）
        vec![
            "probe",
            "reset",
            "--probe",
            "zhul/stm32-an3155",
            "--port",
            "/dev/cu.zl-no-such-port",
        ],
    ];
    for case in cases {
        let (jc, json, _jout) = run_json(&dir, &home, &case);
        let (tc, tout) = run(&dir, &home, &case);
        assert_eq!(jc, tc, "两种格式的退出码必须一样：{}", case.join(" "));
        assert_same_source(&json, &tout, &case.join(" "));
    }
}

/// 退出码表（`spec/probes.md` §7）：0 成功 / 2 用法 / 3 硬件不在 / 5 能力不支持 / 1 其它。
#[test]
fn exit_codes_follow_the_spec() {
    let dir = fresh("exit");
    let home = dir.join("home");
    let (stub, _m) = stub_probe(&dir, "exit", "");

    // 0：列出探针
    let (c, _o) = run(&dir, &home, &["probe", "list"]);
    assert_eq!(c, 0, "list 应成功");

    // 2：`--format` 取值不认识
    let (c, o) = run(&dir, &home, &["probe", "list", "--format", "yaml"]);
    assert_eq!(c, 2, "用法错误应是 2：{o}");
    assert!(o.contains("E9309"), "用法错误报 E9309：{o}");

    // 5：探针没有这个能力
    let (c, o) = run(
        &dir,
        &home,
        &["probe", "regs", "--probe", stub.to_str().unwrap()],
    );
    assert_eq!(c, 5, "能力不支持应是 5：{o}");
    assert!(o.contains("E9308"), "{o}");
    assert!(o.contains("kind=capability-not-supported"), "{o}");

    // 3：探针不在（本机没有调试探针；插着探针时这一支不成立 ⇒ 见下一条测试）
    let (c, o) = run(
        &dir,
        &home,
        &[
            "probe",
            "reset",
            "--probe",
            "zhul/probe-rs",
            "--chip",
            "STM32F103C8",
        ],
    );
    if o.contains("E9321") {
        assert_eq!(c, 3, "硬件不在应是 3：{o}");
        assert!(o.contains("kind=hardware-absent"), "{o}");
    }

    // 1：产物不存在（其它类错误）
    let (c, o) = run(
        &dir,
        &home,
        &[
            "flash",
            dir.join("missing.bin").to_str().unwrap(),
            "--probe",
            stub.to_str().unwrap(),
        ],
    );
    assert_eq!(c, 1, "产物类错误应是 1：{o}");
    assert!(o.contains("E9303"), "{o}");
}

/// 自研后端在**没有硬件**时点名报错；探针在场时按"能不能真打开"分支：
///
/// * 能打开 ⇒ 必须读出寄存器（`ok = true`、`result.regs` 在）；
/// * 在场但打不开（本机 ST-Link 被别的进程占用 / USB 权限 / 固件不匹配 ⇒
///   `E9322` + `detail.kind = operation-failed`）⇒ **打印原因后跳过** —— 这是环境问题，
///   不是命令面实现问题，但**不许静默通过**；设 `ZL_REAL_PROBE=1` 则不容忍跳过，
///   要求真的读出寄存器。
/// * 不在场 ⇒ 仍按 `E9321 hardware-absent` 断言；此时若设了 `ZL_REAL_PROBE=1` 就判失败
///   （"我要真探针"和"没有探针"不能同时成立）。
#[test]
fn native_backend_is_honest_about_missing_hardware() {
    let dir = fresh("native-absent");
    let home = dir.join("home");
    let (_, list, _) = run_json(&dir, &home, &["probe", "list"]);
    let (present, serial) = list
        .get("result")
        .and_then(|r| r.arr_at("probes"))
        .and_then(|ps| {
            ps.iter()
                .find(|p| p.str_at("name") == Some("zhul/probe-rs"))
                .map(|p| {
                    (
                        p.bool_at("present").unwrap(),
                        p.str_at("serial").unwrap_or("-").to_string(),
                    )
                })
        })
        .expect("列表里应有自研后端");

    let (code, json, out) = run_json(
        &dir,
        &home,
        &[
            "probe",
            "regs",
            "--probe",
            "zhul/probe-rs",
            "--chip",
            "STM32F103C8",
        ],
    );
    let strict = std::env::var("ZL_REAL_PROBE").is_ok_and(|v| v == "1");
    if present {
        if code == 0 {
            assert!(json.bool_at("ok") == Some(true), "{out}");
            assert!(
                json.get("result").and_then(|r| r.get("regs")).is_some(),
                "应给出寄存器：{out}"
            );
            return;
        }
        let e = json.get("error").expect("失败时应带 error 字段");
        let unusable = e.str_at("code") == Some("E9322")
            && e.get("detail").and_then(|d| d.str_at("kind")) == Some("operation-failed");
        if unusable && !strict {
            eprintln!(
                "跳过：探针在场（serial={serial}）但打不开（E9322 operation-failed：{}）；\
                 这是环境问题（USB 权限 / 被别的进程占用 / 固件不匹配），不是命令面实现问题。\
                 设 ZL_REAL_PROBE=1 可要求真读寄存器",
                e.str_at("message").unwrap_or("?")
            );
            return;
        }
        panic!("插着探针时应能读寄存器（serial={serial}）：{out}");
    } else {
        assert!(
            !strict,
            "设了 ZL_REAL_PROBE=1 但 `probe list` 里没有在场探针：{out}"
        );
        assert_eq!(code, 3, "没有探针时应是退出码 3：{out}");
        assert!(json.bool_at("ok") == Some(false), "{out}");
        let e = json.get("error").expect("error 字段");
        assert_eq!(e.str_at("code"), Some("E9321"), "应点名 E9321：{out}");
        assert_eq!(
            e.get("detail").and_then(|d| d.str_at("kind")),
            Some("hardware-absent"),
            "detail.kind 要能机器判据：{out}"
        );
        assert!(
            json.get("probe").and_then(|p| p.bool_at("present")) == Some(false),
            "present 应如实为 false：{out}"
        );
    }
}

/// `--dry-run` **不执行**：没有硬件也能成功；去掉 `--dry-run` 就必须报"探针不在"。
///
/// 这一对断言才说明"dry-run 真的没动手"：同一台机器、同一条命令，差别只有 `--dry-run`。
#[test]
fn dry_run_plans_without_touching_the_device() {
    let dir = fresh("dry");
    let home = dir.join("home");
    let elf = workspace_root().join("wokwi/stm32f103c8-bluepill/fw/app.elf");
    // 夹具是**输入**（仓库里已入库的产物），读一次顺手证明它真的在；
    // 它的形状由 crates/zl/tests/wokwi_handoff.rs 钉住。
    std::fs::read(&elf).unwrap_or_else(|e| panic!("读夹具 {}：{e}", elf.display()));
    let base = [
        "flash",
        elf.to_str().unwrap(),
        "--probe",
        "zhul/probe-rs",
        "--chip",
        "STM32F103C8",
    ];

    let mut with_dry = base.to_vec();
    with_dry.push("--dry-run");
    let (code, json, out) = run_json(&dir, &home, &with_dry);
    assert_eq!(code, 0, "dry-run 不该因为没硬件而失败：{out}");
    assert!(
        json.get("result").and_then(|r| r.bool_at("dryRun")) == Some(true),
        "result.dryRun 应为 true：{out}"
    );
    let plan = json
        .get("result")
        .and_then(|r| r.str_at("plan"))
        .unwrap_or("");
    assert!(plan.contains("probe-rs"), "计划里应写明动作：{out}");
    // **烧完默认 reset+run**（R4 的 UX 收口）：计划里与结构化字段里都要有，
    // 否则"计划"与"真干的事"就是两处漂移。字段名与真跑的报告一致。
    assert!(
        plan.contains("reset-run"),
        "原生后端 flash 的计划里要写清烧完会复位并运行：{out}"
    );
    let r = json.get("result").expect("result");
    assert_eq!(
        r.str_at("afterFlash"),
        Some("reset-run"),
        "flash 的计划里要有 afterFlash=reset-run：{out}"
    );
    assert_eq!(
        r.bool_at("leftHalted"),
        Some(false),
        "flash 烧完会把内核放开（leftHalted=false）：{out}"
    );

    // dry-run 的结果里**不该有真烧写的痕迹**（只有计划，没有 bytes/artifact）
    let r = json.get("result").expect("result");
    assert!(
        r.get("bytes").is_none(),
        "dry-run 不该产出烧写结果（bytes）：{out}"
    );

    // 去掉 --dry-run：本机没有探针时必须点名 E9321（说明 dry-run 才是"没动手"的那条路）
    let (code2, json2, out2) = run_json(&dir, &home, &base);
    if out2.contains("E9321") {
        assert_eq!(code2, 3, "{out2}");
        assert!(out2.contains("hardware-absent"), "{out2}");
        assert_ne!(
            code, code2,
            "没有硬件时：dry-run 成功、真跑必须失败 —— 差别就是「没动手」"
        );
    } else {
        // 本机真插着探针：那就必须真的成功（同样不静默跳过），而且**报告里要看得到
        // 烧完 reset+run** —— 这条只有真动手那一刻才能验，所以它在"有探针"这一支里。
        assert_eq!(code2, 0, "有探针时应真的烧成功：{out2}");
        assert_eq!(
            json2.get("result").and_then(|r| r.bool_at("leftHalted")),
            Some(false),
            "真烧之后内核必须是放开的（leftHalted=false）：{out2}"
        );
        let steps: Vec<&str> = json2
            .arr_at("steps")
            .unwrap_or_else(|| panic!("steps 必须是数组：{out2}"))
            .iter()
            .filter_map(|s| s.str_at("step"))
            .collect();
        assert!(
            steps.contains(&"reset-run"),
            "真烧的报告里应出现 reset-run 这一步：{steps:?}"
        );
    }
}

/// 原生后端也要做"地址在不在 Flash 内"这条前置校验（与 external-tool 同一条规矩）。
#[test]
fn native_flash_range_is_checked_before_touching_hardware() {
    let root = fresh("native-range");
    let chip_src = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(
        root.join("zl.toml"),
        format!(
            "[package]\nname = \"acme/app\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"越界测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
             [dependencies]\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip_src.display()
        ),
    )
    .unwrap();
    std::fs::write(root.join("src/main.zl"), "state S = { n: u16 = 0 }\n").unwrap();
    let big = root.join("huge.bin");
    std::fs::write(&big, vec![0u8; 70 * 1024]).unwrap();
    let home = root.join("home");
    let (code, json, out) = run_json(
        &root,
        &home,
        &[
            "flash",
            big.to_str().unwrap(),
            "--probe",
            "zhul/probe-rs",
            "--addr",
            "0x08000000",
            "--dry-run",
        ],
    );
    assert_eq!(code, 1, "越界应是退出码 1：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9304"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("artifact-outside-flash"),
        "{out}"
    );
    // 带上这颗芯片的**末地址**：证明用的是芯片包的容量，不是默认值
    assert!(out.contains("0x08010000"), "应说清 Flash 上限：{out}");
}

/// 假探针包：能力不支持要点名（列清单），`probe.toml` 写坏的字段也要点名。
#[test]
fn unsupported_capabilities_and_bad_packages_are_pointed_out() {
    let dir = fresh("caps");
    let home = dir.join("home");
    let (stub, _m) = stub_probe(&dir, "caps", "");
    let stub_s = stub.to_str().unwrap();

    // 它只有 flash：要 regs 必须点名 E9308，并列出它有什么
    let (code, json, out) = run_json(&dir, &home, &["probe", "regs", "--probe", stub_s]);
    assert_eq!(code, 5, "{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9308"), "{out}");
    let detail = e.get("detail").expect("detail");
    assert_eq!(detail.str_at("kind"), Some("capability-not-supported"));
    assert_eq!(detail.str_at("want"), Some("regs"));
    let have: Vec<&str> = detail
        .arr_at("have")
        .unwrap_or_else(|| panic!("detail.have 应是能力清单：{out}"))
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert_eq!(have, vec!["flash"], "要列出它有什么能力：{out}");

    // 后端取值不认识 ⇒ E9307（**不静默当缺省**）
    let bad = dir.join("bad-probe");
    std::fs::create_dir_all(&bad).unwrap();
    std::fs::write(bad.join("README.md"), "坏探针\n").unwrap();
    std::fs::write(
        bad.join("probe.toml"),
        "[probe]\nname = \"acme/bad\"\nbackend = \"magic\"\nartifact = \"bin\"\n",
    )
    .unwrap();
    let art = dir.join("app.bin");
    std::fs::write(&art, [0u8; 8]).unwrap();
    let (code, out) = run(
        &dir,
        &home,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            bad.to_str().unwrap(),
        ],
    );
    assert_eq!(code, 1, "坏包应是退出码 1：{out}");
    assert!(out.contains("E9307"), "应点名探针包字段非法：{out}");
    assert!(out.contains("magic"), "应点名那个取值：{out}");
}

/// 自研后端不做 `debug`（GDB server）：必须**点名**能力缺失，不许静默换动作。
#[test]
fn native_backend_refuses_debug_by_name() {
    let dir = fresh("nodebug");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "debug", "--probe", "zhul/probe-rs"]);
    assert_eq!(code, 5, "不支持的能力应是退出码 5：{out}");
    let e = json.get("error").expect("error");
    assert_eq!(e.str_at("code"), Some("E9308"), "{out}");
    assert_eq!(
        e.get("detail").and_then(|d| d.str_at("kind")),
        Some("capability-not-supported"),
        "{out}"
    );
}

/// `zl probe info`：一个探针的详情；找不到包时点名 E9305。
#[test]
fn probe_info_reports_the_contract_fields() {
    let dir = fresh("info");
    let home = dir.join("home");
    let (code, json, out) = run_json(&dir, &home, &["probe", "info", "zhul/probe-rs"]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        json.get("probe").unwrap().str_at("backend"),
        Some("probe-rs"),
        "{out}"
    );
    assert_eq!(
        json.get("probe").unwrap().str_at("name"),
        Some("zhul/probe-rs")
    );
    let r = json.get("result").expect("result");
    assert_eq!(r.str_at("artifact"), Some("elf"), "{out}");
    let fams: Vec<&str> = r
        .arr_at("families")
        .expect("families")
        .iter()
        .filter_map(|f| f.as_str())
        .collect();
    assert_eq!(
        fams,
        vec!["stlink", "jlink", "cmsisdap", "blackmagic", "wchlink"],
        "五族：WCH-Link 走 probe-rs 的 `WchLinkFactory`（RV），见 docs/15 §S62：{out}"
    );
    assert!(
        r.str_at("dir").unwrap_or("").contains("probe-rs"),
        "应给出包目录：{out}"
    );

    let (code, json, out) = run_json(&dir, &home, &["probe", "info", "acme/nope"]);
    assert_eq!(code, 1, "找不到包应是 1：{out}");
    assert_eq!(
        json.get("error").unwrap().str_at("code"),
        Some("E9305"),
        "{out}"
    );
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.str_at("kind")),
        Some("probe-package-not-found"),
        "{out}"
    );
}

/// 造一个桩探针包（只有 `flash` 能力；工具是 shell 脚本）。
fn stub_probe(root: &Path, tag: &str, extra: &str) -> (PathBuf, PathBuf) {
    let dir = root.join(format!("stub-{tag}"));
    let marker = dir.join("ran.txt");
    std::fs::create_dir_all(&dir).unwrap();
    let tool = dir.join("stub-tool.sh");
    std::fs::write(
        &tool,
        format!("#!/bin/sh\nprintf '%s\\n' \"$@\" >> {}\n", marker.display()),
    )
    .unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut p = std::fs::metadata(&tool).unwrap().permissions();
        p.set_mode(0o755);
        std::fs::set_permissions(&tool, p).unwrap();
    }
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/stub\"\nversion = \"0.1.0\"\nkind = \"probe\"\n\
         description = \"测试用桩探针\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("probe.toml"),
        format!(
            "[probe]\nname = \"acme/stub\"\ntool = \"{0}\"\nartifact = \"bin\"\ninterface = \"swd\"\n\
             command = [\"{0}\", \"write\", \"{{artifact}}\", \"{{addr}}\"]\n{extra}",
            tool.display(),
        ),
    )
    .unwrap();
    std::fs::write(dir.join("README.md"), "桩探针\n").unwrap();
    (dir, marker)
}

/// 内置包与仓库里 `packages/probe/**` 的内容一致（`zl` 二进制里嵌的就是这些文件）。
#[test]
fn builtin_native_package_matches_the_repository() {
    let dir = fresh("builtin-native");
    let home = dir.join("home");
    let (code, out) = run(&dir, &home, &["pkg", "install", "--builtin"]);
    assert_eq!(code, 0, "{out}");
    let f = builtin_probe_dir("zhul/probe-rs").join("probe.toml");
    let text = std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("读 {}：{e}", f.display()));
    assert!(text.contains("backend    = \"probe-rs\""), "{text}");
    assert!(text.contains("\"blackmagic\""), "要声明覆盖的族：{text}");
    assert!(
        !text.contains("command ="),
        "原生后端不写 command（命令面由 zl 实现）：{text}"
    );
    // 物化到全局目录里的那一份必须与仓库里的**同一份**（读回来核对，不看"文件在不在"）
    let installed = home.join("packages/zhul/probe-rs/probe.toml");
    let same = std::fs::read_to_string(&installed)
        .unwrap_or_else(|e| panic!("读 {}：{e}", installed.display()));
    assert_eq!(same, text, "物化出来的应与仓库里的同一份");
}

/// **schema 与实现一致**：`spec/json-schema/probe-report.schema.json` 里 `required` 的字段，
/// 实现输出里必须都有，且类型对得上（`oneOf` 的 `error: null | object` 也照办）。
///
/// 为什么值得写这么一段小校验器：schema 是给 agent 与外部消费者看的**契约**，
/// 而"文档写了、实现没给"正是最容易漂移的地方（这一类漂移以前只在站点构建时才暴露）。
#[test]
fn json_shape_matches_the_spec_schema() {
    let schema_path = workspace_root().join("spec/json-schema/probe-report.schema.json");
    let text = std::fs::read_to_string(&schema_path)
        .unwrap_or_else(|e| panic!("读 {}：{e}", schema_path.display()));
    let schema = zl_json::parse(&text).expect("schema 应是合法 JSON");

    let dir = fresh("schema");
    let home = dir.join("home");
    // 成功与失败两条路径都要合契约
    let cases: Vec<Vec<&str>> = vec![
        vec!["probe", "list"],
        vec![
            "probe",
            "regs",
            "--probe",
            "zhul/probe-rs",
            "--chip",
            "STM32F103C8",
        ],
    ];
    for case in cases {
        let (_code, json, out) = run_json(&dir, &home, &case);
        check_schema(&schema, &json, "root")
            .unwrap_or_else(|e| panic!("`zl {}` 的输出不合契约：{e}\n{out}", case.join(" ")));
    }
}

/// 极简 JSON Schema 子集校验：`type` / `required` / `properties` / `items` / `oneOf` / `enum`。
fn check_schema(schema: &Json, value: &Json, path: &str) -> Result<(), String> {
    if let Some(branches) = schema.arr_at("oneOf") {
        let hit = branches.iter().find(|b| type_ok(b, value));
        return match hit {
            Some(b) => check_schema(b, value, path),
            None => Err(format!("{path}: 不在 oneOf 的任何分支里")),
        };
    }
    if !type_ok(schema, value) {
        return Err(format!("{path}: 类型不符（值 {value:?}）"));
    }
    if let Some(req) = schema.arr_at("required") {
        for k in req.iter().filter_map(|x| x.as_str()) {
            if value.get(k).is_none() {
                return Err(format!("{path}: 契约要求字段 `{k}`，实现里没有"));
            }
        }
    }
    if let Some(allowed) = schema.arr_at("enum") {
        let ok = allowed.iter().any(|a| a == value);
        if !ok {
            return Err(format!("{path}: 取值不在 enum 里（值 {value:?}）"));
        }
    }
    if let (Json::Obj(props), Json::Obj(fields)) =
        (schema.get("properties").unwrap_or(&Json::Null), value)
    {
        for (k, sub) in props {
            if let Some(v) = fields.get(k)
                && !matches!(v, Json::Null)
            {
                check_schema(sub, v, &format!("{path}.{k}"))?;
            }
        }
    }
    if let Some(items) = schema.get("items")
        && let Json::Arr(a) = value
    {
        for (i, v) in a.iter().enumerate() {
            check_schema(items, v, &format!("{path}[{i}]"))?;
        }
    }
    Ok(())
}

/// `type` 判据（含 `["string","null"]` 这种联合类型）。
fn type_ok(schema: &Json, value: &Json) -> bool {
    let t = match schema.get("type") {
        Some(Json::Str(s)) => vec![s.clone()],
        Some(Json::Arr(a)) => a
            .iter()
            .filter_map(|x| x.as_str().map(str::to_string))
            .collect(),
        _ => return true,
    };
    t.iter().any(|name| match name.as_str() {
        "object" => matches!(value, Json::Obj(_)),
        "array" => matches!(value, Json::Arr(_)),
        "string" => matches!(value, Json::Str(_)),
        "integer" | "number" => matches!(value, Json::Num(_)),
        "boolean" => matches!(value, Json::Bool(_)),
        "null" => matches!(value, Json::Null),
        _ => true,
    })
}

/// 原生后端包里写了 `command`：**不执行、但不静默**（`ignoredTemplate` + 提示）。
///
/// 这条钉住的是"同一套命令面"这条标准：原生后端的动作由 `zl` 实现，包里的模板只有文档价值；
/// 既不许因此拒绝加载（那是包装自由的），也不许悄悄照它执行（那就是两套命令面）。
///
/// 这里用 `backend = "uf2"`（R5 起**四个后端全部已实现**，没有"未实现的后端"这条路径了）：
/// 真跑时它按 `E9320` 点名 —— 原因是**拿不到 familyID**（既没 `--chip`/`--family`，当前目录
/// 也没有芯片包），`detail.missing = familyID`；这条断言顺带钉住"原生后端**不执行**包里那个
/// 模板"（`NEVER-RUN` 不许出现在任何输出里）。
#[test]
fn native_packages_with_a_command_template_are_flagged_not_executed() {
    let dir = fresh("ignored-template");
    let home = dir.join("home");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("README.md"), "原生包带一份文档模板\n").unwrap();
    std::fs::write(
        dir.join("probe.toml"),
        "[probe]\nname = \"acme/native\"\nbackend = \"uf2\"\nartifact = \"bin\"\n\
         interface = \"uart\"\ntool = \"zl\"\n\
         command = [\"echo\", \"NEVER-RUN\", \"{artifact}\", \"{addr}\"]\n\
         capabilities = [\"flash\"]\n",
    )
    .unwrap();
    let art = dir.join("app.bin");
    std::fs::write(&art, [0u8; 8]).unwrap();
    let pdir = dir.to_str().unwrap();

    // 加载不失败：`info` 成功，并明确标出模板被忽略
    let (code, json, out) = run_json(&dir, &home, &["probe", "info", pdir]);
    assert_eq!(code, 0, "原生包不该因为写了模板而加载失败：{out}");
    let r = json.get("result").expect("result");
    assert_eq!(
        r.bool_at("ignoredTemplate"),
        Some(true),
        "必须明确标出模板被忽略：{out}"
    );
    assert!(r.str_at("ignoredTemplateNote").is_some(), "{out}");

    // 真跑：后端未实现 ⇒ 点名 E9320（**不是**去执行那个 echo）
    let (code, json, out) = run_json(
        &dir,
        &home,
        &["flash", art.to_str().unwrap(), "--probe", pdir],
    );
    assert_eq!(code, 5, "未实现的后端应是退出码 5：{out}");
    assert_eq!(
        json.get("error").unwrap().str_at("code"),
        Some("E9320"),
        "应点名「该后端不做这个动作」：{out}"
    );
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.str_at("kind")),
        Some("backend-unsupported"),
        "{out}"
    );
    // 点名的**具体理由**：缺 familyID（不是"后端没实现" —— 四个后端都已实现）
    assert_eq!(
        json.get("error")
            .and_then(|e| e.get("detail"))
            .and_then(|d| d.str_at("missing")),
        Some("familyID"),
        "应点名缺的是 familyID：{out}"
    );
    assert!(
        out.contains("模板不执行"),
        "要提示一句「模板不执行」（不静默）：{out}"
    );
    assert!(
        !out.contains("NEVER-RUN"),
        "绝不执行原生包里的 command 模板：{out}"
    );
}
