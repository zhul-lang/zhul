//! 烧写探针（`kind = "probe"`）：能力解析、前置校验、命令拼装、自带全局包。
//!
//! 这些是**单元测试**：验的是"命令拼得对不对、校验拦不拦得住"，
//! 不碰真实硬件（真机 HIL 不在zhul做）。做法是拿一个**桩探针**当外部工具 ——
//! 它会把自己的参数写进一个文件，于是"到底有没有执行、执行时带了什么"都可断言。

use std::path::{Path, PathBuf};
use std::process::Command;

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
    let root = workspace_root().join(format!("target/zl-e2e/flash-{tag}"));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// 造一个桩探针包：`tool` 是一个把参数写进 `marker` 的 shell 脚本。
///
/// 返回（包目录, marker 路径）。
fn stub_probe(tag: &str, extra: &str) -> (PathBuf, PathBuf) {
    let dir = fresh(tag);
    let marker = dir.join("ran.txt");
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

/// 一个 8 字节的假产物（内容无所谓：校验只看格式与地址范围）。
fn fake_artifact(dir: &Path) -> PathBuf {
    let p = dir.join("app.bin");
    std::fs::write(&p, [0u8; 8]).unwrap();
    p
}

fn run_with_home(dir: &Path, home: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .env("ZL_HOME", home)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 内置探针包：`zl pkg install --builtin` 物化到全局目录，然后**按包名**就能用
/// （不需要清单、不需要写依赖 —— 这就是"装好 zl 就自带"那条路）。
#[test]
fn builtin_probes_install_and_resolve_by_name() {
    let dir = fresh("builtin");
    let home = dir.join("home");
    let (ok, out) = run_with_home(&dir, &home, &["pkg", "install", "--builtin"]);
    assert!(ok, "{out}");
    // 不光看"文件在"：**读回来核对工具与命令**（存在 ≠ 内容对）
    for (want, tool) in [
        ("zhul/stlink", "st-flash"),
        ("zhul/jlink", "JLinkExe"),
        ("zhul/dap", "pyocd"),
    ] {
        assert!(out.contains(want), "应装上 {want}：{out}");
        let f = home.join("packages").join(want).join("probe.toml");
        let text =
            std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("读 {}：{e}", f.display()));
        assert!(
            text.contains("tool"),
            "{} 应有 tool 字段：{text}",
            f.display()
        );
        assert!(
            text.contains(tool),
            "{} 的工具应是 {tool}：{text}",
            f.display()
        );
        assert!(
            text.contains("{artifact}"),
            "{} 的命令应引用 {{artifact}}：{text}",
            f.display()
        );
    }

    // 按包名解析 + dry-run（本机没装 pyocd 也不该失败：dry-run 不要求工具在位）
    let art = fake_artifact(&dir);
    let (ok, out) = run_with_home(
        &dir,
        &home,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            "zhul/dap",
            "--dry-run",
        ],
    );
    assert!(ok, "{out}");
    assert!(out.contains("pyocd flash"), "应拼出 pyocd 命令：{out}");
}

/// 真执行：桩探针被调用，且参数里有产物与地址；`--dry-run` 则**不执行**。
#[test]
fn flash_runs_the_tool_and_dry_run_does_not() {
    let (probe_dir, marker) = stub_probe("run", "");
    let art = fake_artifact(&probe_dir);
    let probe = probe_dir.to_str().unwrap();

    let (ok, out) = run_with_home(
        &probe_dir,
        &probe_dir,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            probe,
            "--addr",
            "0x08000000",
        ],
    );
    assert!(ok, "{out}");
    let ran = std::fs::read_to_string(&marker).unwrap_or_default();
    assert!(ran.contains("write"), "工具应被调用：{ran}");
    assert!(ran.contains("0x08000000"), "地址应传进去：{ran}");
    assert!(ran.contains("app.bin"), "产物路径应传进去：{ran}");

    // dry-run：不再执行（marker 内容不变）
    let before = std::fs::read_to_string(&marker).unwrap_or_default();
    let (ok, out) = run_with_home(
        &probe_dir,
        &probe_dir,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            probe,
            "--dry-run",
        ],
    );
    assert!(ok, "{out}");
    assert!(
        out.contains("将执行"),
        "dry-run 应打印将要执行的命令：{out}"
    );
    let after = std::fs::read_to_string(&marker).unwrap_or_default();
    assert_eq!(before, after, "dry-run 不该执行外部命令");
}

/// 探针没有的能力要**点名**（不静默、不猜）。
#[test]
fn unknown_capability_is_pointed_out() {
    let (probe_dir, _) = stub_probe("nocap", "");
    let (ok, out) = run_with_home(
        &probe_dir,
        &probe_dir,
        &["probe", "teleport", "--probe", probe_dir.to_str().unwrap()],
    );
    assert!(!ok, "没有的能力应报错：{out}");
    assert!(out.contains("E9308"), "{out}");
    assert!(out.contains("teleport"), "应点名那个能力：{out}");
    assert!(out.contains("flash"), "应列出它有什么能力：{out}");
}

/// 没有 `flash` 能力的探针包不合法（烧写是探针的最低要求）。
#[test]
fn probe_without_flash_capability_is_rejected() {
    let dir = fresh("noflash");
    std::fs::write(
        dir.join("probe.toml"),
        "[probe]\nname = \"acme/noflash\"\ntool = \"true\"\nartifact = \"bin\"\n\
         [probe.capability.reset]\ncommand = [\"true\"]\n",
    )
    .unwrap();
    let art = fake_artifact(&dir);
    let (ok, out) = run_with_home(
        &dir,
        &dir,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            dir.to_str().unwrap(),
            "--dry-run",
        ],
    );
    assert!(!ok, "缺 flash 能力应报错：{out}");
    assert!(out.contains("E9307"), "{out}");
}

/// 模板用了 `{port}` 就必须给 `--port`（**不静默传空**）。
#[test]
fn port_placeholder_requires_the_flag() {
    let (probe_dir, _) = stub_probe(
        "port",
        "\n[probe.capability.reset]\ncommand = [\"true\", \"--port\", \"{port}\"]\n",
    );
    let (ok, out) = run_with_home(
        &probe_dir,
        &probe_dir,
        &[
            "probe",
            "reset",
            "--probe",
            probe_dir.to_str().unwrap(),
            "--dry-run",
        ],
    );
    assert!(!ok, "缺 --port 应报错：{out}");
    assert!(out.contains("E9302"), "{out}");
    assert!(out.contains("port"), "应点名那个占位符：{out}");
}

/// 产物超出芯片 Flash 范围要拦住（不许把固件写到 RAM 或越界）。
///
/// 用一个"芯片包 + 70 KB 产物"的工程：F103C8T6 只有 64 KB Flash，必然越界。
#[test]
fn artifact_outside_flash_range_is_rejected() {
    let root = fresh("range");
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

    let (probe_dir, _) = stub_probe("range-probe", "");
    let (ok, out) = run_with_home(
        &root,
        &root,
        &[
            "flash",
            big.to_str().unwrap(),
            "--probe",
            probe_dir.to_str().unwrap(),
            "--dry-run",
        ],
    );
    assert!(!ok, "越界应报错（E9304 + 这颗芯片的容量）：{out}");
    assert!(out.contains("error[E9304]"), "越界应报专门的码：{out}");
    // 断言**带上下文**的形式：裸 "65536" 在别处（默认芯片的容量报告）也成立，
    // 那样这条测试就证明不了"越界检查用的是这颗芯片的容量"。
    // `0x08010000` = 0x08000000 + 64 KiB：这个**末地址**正是"用的是这颗芯片的容量"的证明
    assert!(
        out.contains("0x08010000"),
        "应说清这颗芯片的 Flash 上限（+64 KiB = 0x08010000）：{out}"
    );
}

/// 桩探针：`--version` 打印**真实工具的版本行**（默认就是 `st-flash --version` 的
/// 实测输出 `v1.9.0` —— 只有版本号，没有工具名），其余调用把参数写进 marker。
fn versioned_stub_probe(tag: &str, version_line: &str, probe_extra: &str) -> (PathBuf, PathBuf) {
    let dir = fresh(tag);
    let marker = dir.join("ran.txt");
    let tool = dir.join("stub-tool.sh");
    std::fs::write(
        &tool,
        format!(
            "#!/bin/sh\nif [ \"$1\" = \"--version\" ]; then printf '%s\\n' '{version_line}'; exit 0; fi\n\
             printf '%s\\n' \"$@\" >> {}\n",
            marker.display()
        ),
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
             command = [\"{0}\", \"write\", \"{{artifact}}\", \"{{addr}}\"]\n{probe_extra}",
            tool.display(),
        ),
    )
    .unwrap();
    std::fs::write(dir.join("README.md"), "桩探针\n").unwrap();
    (dir, marker)
}

/// **版本判据不许挡住对的工具**：`st-flash --version` 实测只打印 `v1.9.0`（没有工具名），
/// 所以判据要是"形状"（`v*`）或者多候选。这条用一个打印 `v1.9.0` 的桩工具走完整条烧写路径。
#[test]
fn version_criterion_accepts_what_the_tool_really_prints() {
    let (dir, marker) = versioned_stub_probe(
        "version-ok",
        "v1.9.0",
        "version_args = [\"--version\"]\nversion_expect_any = [\"v*\", \"stlink\"]\n",
    );
    let art = fake_artifact(&dir);
    let (ok, out) = run_with_home(
        &dir,
        &dir,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            dir.to_str().unwrap(),
            "--addr",
            "0x08000000",
        ],
    );
    assert!(ok, "版本判据命中时烧写应继续：{out}");
    let ran = std::fs::read_to_string(&marker).unwrap_or_default();
    assert!(
        ran.contains("write"),
        "版本校验通过后工具应真的被调用：{ran}"
    );
}

/// 判据**不命中**时要点名报错，并把工具的实际输出原样打出来（否则用户无从改判据）。
///
/// 这里刻意用**原来那个写死的判据**（`st-flash`）配真实输出（`v1.9.0`）——
/// 它必须失败，这正是"官方包每次烧写都被挡住"的复现。
#[test]
fn version_criterion_failure_shows_the_real_output() {
    let (dir, _marker) = versioned_stub_probe(
        "version-bad",
        "v1.9.0",
        "version_args = [\"--version\"]\nversion_expect = \"st-flash\"\n",
    );
    let art = fake_artifact(&dir);
    let (ok, out) = run_with_home(
        &dir,
        &dir,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            dir.to_str().unwrap(),
            "--addr",
            "0x08000000",
        ],
    );
    assert!(!ok, "判据不命中必须拦住（不静默放行）：{out}");
    assert!(out.contains("E9301"), "应报 E9301：{out}");
    assert!(
        out.contains("v1.9.0"),
        "要把工具的**实际输出**打出来，用户才知道怎么改判据：{out}"
    );
    assert!(
        out.contains("version_expect_any"),
        "要指出该改哪个字段：{out}"
    );
}

/// **内置探针包按名字就能用**，不要求先跑 `zl pkg install --builtin`。
///
/// 以前 `resolve_probe_dir` 只看 `$ZL_HOME/packages/…` 那个目录：目录没物化
/// 就报 `E9305`（按路径给却能用 —— 正是"自带却没按名字登记"的形状）。
#[test]
fn builtin_probe_resolves_by_name_without_installing() {
    let dir = fresh("builtin-name");
    let home = dir.join("empty-home"); // **故意不建**：模拟"从没装过内置包"
    let art = fake_artifact(&dir);
    let (ok, out) = run_with_home(
        &dir,
        &home,
        &[
            "flash",
            art.to_str().unwrap(),
            "--probe",
            "zhul/dap",
            "--dry-run",
        ],
    );
    assert!(ok, "内置探针包按名字应能解析（不需要先安装）：{out}");
    assert!(out.contains("pyocd flash"), "应拼出 pyocd 命令：{out}");
    // 物化出来的内容来自**同一份**内置包（`zl_pkg::builtin`），不是另写一份 ——
    // 所以**读回来核对**工具名（存在 ≠ 内容对）
    let materialized = home.join("packages/zhul/dap/probe.toml");
    let text = std::fs::read_to_string(&materialized)
        .unwrap_or_else(|e| panic!("读 {}：{e}", materialized.display()));
    assert!(
        text.contains("tool      = \"pyocd\"") || text.contains("tool = \"pyocd\""),
        "物化出来的应是内置 DAP 包（tool = pyocd）：{text}"
    );
    assert!(
        text.contains("{artifact}") && text.contains("{addr}"),
        "物化出来的模板应带占位符：{text}"
    );
}
