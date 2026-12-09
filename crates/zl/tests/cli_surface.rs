//! CLI 表面契约：用户真正摸到的那一层（版本、帮助、未知命令）。
//!
//! 为什么单独一条：`zl --version` 以前**只打横幅、不打版本号**，而脚本与编辑器插件会解析它；
//! 横幅里还写着早已过时的「P0 子集」。这类东西不会让任何测试变红，却直接影响"能不能发布"。

use std::process::Command;

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

fn run(args: &[&str]) -> (i32, String) {
    let out = Command::new(zl()).args(args).output().expect("运行 zl");
    (
        out.status.code().unwrap_or(-1),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// `zl --version` 必须打出**可解析的版本行**，且与 crate 版本一致。
#[test]
fn version_is_machine_readable_and_matches_the_crate() {
    for flag in ["--version", "-V"] {
        let (code, out) = run(&[flag]);
        assert_eq!(code, 0, "{flag} 应成功：{out}");
        let want = format!("zl {}", env!("CARGO_PKG_VERSION"));
        assert_eq!(
            out.trim(),
            want,
            "{flag} 应精确输出 `{want}`（脚本与插件会解析这一行）"
        );
    }
}

/// 帮助里必须列出**所有**命令 —— 新加命令却忘了写进帮助是很容易漏的一步。
#[test]
fn help_lists_every_command() {
    let (code, out) = run(&["--help"]);
    assert_eq!(code, 0, "{out}");
    // 清单就是"用户能敲的命令"。加命令时这条会红，提醒同步帮助与文档。
    for cmd in [
        "check",
        "parse",
        "build",
        "test",
        "probe",
        "flash",
        "svd",
        "pkg",
        "lsp",
        "explain",
        "--version",
        "--help",
    ] {
        // 只认 `zl <命令>` 这种**命令行形式** —— 裸名字哪都可能出现，那是弱断言
        assert!(
            out.contains(&format!("zl {cmd}")),
            "帮助里没有 `zl {cmd}`：{out}"
        );
    }
    // 横幅不该再挂过时的阶段标记（"P0 子集"这类说法会误导使用者）
    assert!(
        !out.contains("P0 子集"),
        "横幅里的过时阶段标记应已去掉：{out}"
    );
}

/// 未知命令：退出码 2 + 用法（便于脚本区分"用法错误"与"构建失败"）。
#[test]
fn unknown_command_exits_with_usage() {
    let (code, out) = run(&["definitely-not-a-command"]);
    assert_eq!(code, 2, "未知命令应退出 2：{out}");
    assert!(out.contains("用法："), "应打印用法：{out}");
}

/// 渲染出来的诊断里**不该有没被替换的占位符**（`{what}` 这种）。
///
/// 这是"用户真的会看到"的那一层：模板与源码参数名对不上时渲染不会报错，
/// 只断言"报了某个码"的测试也照样过 —— 只有盯着**渲染结果**才能发现。
/// （全量校验在工具层：`tools/check-diagnostic-args.py`。）
#[test]
fn rendered_diagnostics_have_no_unfilled_placeholders() {
    let dir = std::env::temp_dir().join(format!("zl-placeholder-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("probe.toml"),
        "[probe]\nname = \"acme/bad\"\ntool = \"true\"\nartifact = \"bin\"\ninterface = \"swd\"\n\
         command = [\"true\", \"{bogus}\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("zl.toml"),
        "[package]\nname = \"acme/bad\"\nversion = \"0.1.0\"\nkind = \"probe\"\n\
         description = \"坏模板\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("README.md"), "x\n").unwrap();

    let mut seen = 0;
    for args in [
        vec![
            "flash",
            "nope.bin",
            "--probe",
            dir.to_str().unwrap(),
            "--dry-run",
        ],
        vec!["build", "--target", "zhul/nope", "no-such-file.zl"],
    ] {
        let (_, out) = run(&args);
        for line in out.lines() {
            // 只看诊断行，避免误伤正常文本里的花括号
            if line.contains("error[E") || line.contains("= note:") || line.contains("错误：") {
                seen += 1;
                for hole in [
                    "{what}",
                    "{expected}",
                    "{actual}",
                    "{key}",
                    "{list}",
                    "{tool}",
                ] {
                    assert!(
                        !line.contains(hole),
                        "诊断里出现了没被替换的占位符 {hole}：{line}"
                    );
                }
            }
        }
    }
    assert!(
        seen > 0,
        "应当真的产生过诊断输出（否则这条测试什么也没验到）"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
