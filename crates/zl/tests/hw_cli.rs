//! `zl hw check` / `zl hw export` CLI 集成测试（对应缺陷 D3 / §7）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn zl_bin() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates")
        .parent()
        .expect("workspace root")
        .to_path_buf()
}

#[test]
fn hw_check_and_export_work_on_real_blink_example() {
    let root = workspace_root();
    let blink = root.join("examples/blink/main.zl");

    // 1. 文本模式 ERC 检查
    let text = Command::new(zl_bin())
        .args(["hw", "check", blink.to_str().expect("utf8")])
        .output()
        .expect("run zl hw check");
    assert!(
        text.status.success(),
        "blink 应通过基础 ERC：stdout={} stderr={}",
        String::from_utf8_lossy(&text.stdout),
        String::from_utf8_lossy(&text.stderr)
    );
    assert!(String::from_utf8_lossy(&text.stdout).contains("ERC: 0 errors"));

    // 2. JSON 模式 ERC 检查
    let json = Command::new(zl_bin())
        .args(["hw", "check", "--json", blink.to_str().expect("utf8")])
        .output()
        .expect("run zl hw check --json");
    assert!(json.status.success());
    let jout = String::from_utf8_lossy(&json.stdout);
    assert!(jout.contains("\"schemaVersion\": \"1.0\""), "{jout}");
    assert!(jout.contains("\"errors\": 0"), "{jout}");

    // 3. 导出全套一期交接物并验证确定性（两次导出 netlist.json 逐字节一致）
    let out1 = std::env::temp_dir().join(format!("zl-hw-cli-1-{}", std::process::id()));
    let out2 = std::env::temp_dir().join(format!("zl-hw-cli-2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out1);
    let _ = std::fs::remove_dir_all(&out2);

    for out_dir in [&out1, &out2] {
        let exp = Command::new(zl_bin())
            .args([
                "hw",
                "export",
                blink.to_str().expect("utf8"),
                "--out",
                out_dir.to_str().expect("utf8"),
            ])
            .output()
            .expect("run zl hw export");
        assert!(
            exp.status.success(),
            "zl hw export 失败：{}",
            String::from_utf8_lossy(&exp.stderr)
        );
    }

    for f in [
        "netlist.json",
        "wiring.csv",
        "wiring.md",
        "bom.csv",
        "pinout.svg",
        "erc-report.txt",
        "erc-report.json",
        "README.md",
    ] {
        assert!(out1.join(f).is_file(), "缺少产物 {f}");
    }

    let nl1 = std::fs::read_to_string(out1.join("netlist.json")).expect("read nl1");
    let nl2 = std::fs::read_to_string(out2.join("netlist.json")).expect("read nl2");
    assert_eq!(nl1, nl2, "同一示例两次导出的 netlist.json 必须逐字节一致");
    assert!(nl1.contains("\"st/stm32f103c8t6\""), "{nl1}");
    assert!(nl1.contains("\"zhul/bluepill\""), "{nl1}");
    assert!(nl1.contains("\"U1.PC13\""), "{nl1}");

    let _ = std::fs::remove_dir_all(&out1);
    let _ = std::fs::remove_dir_all(&out2);
}
