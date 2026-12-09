//! **方言审计**：我们生成的 C 里，有多少东西是"只认 ISO C 的编译器一定不认"的。
//!
//! 为什么这是一条测试而不是一段文档：8051 那条链只能用 **SDCC**（LLVM 没有 mcs51 后端），
//! 而 SDCC 手册以 ISO C 为口径、**没有** GNU 语句表达式 `({ … })` —— 我们的 `if`/`match`
//! 表达式、数组下标越界检查正是用它实现的。于是"接 8051 要改多少处"这个问题**可以提前用
//! 仓库里已有的 C 回答**，而且答案会因为示例不同差一个数量级：
//!
//! ```text
//! 例                     stmt-expr  compound-literal
//! blink（板 + 值位置 if）      1            0
//! interrupt-counter            1            0
//! divmod                       0            0     ← 没有值位置 if/match，一处都没有
//! str-demo（字符串/数组字面量）27           58     ← 越界检查 + 复合字面量
//! ```
//!
//! 所以"哪个示例能编"根本不代表"生成器干净" —— 这条测试就是为了不让这句话靠人记。
//!
//! **未验证**：本机没有 `sdcc`（`which sdcc` 空），这些 C **一次都没有真的被 SDCC 编过**。
//! 本测试只证明"用了哪些构造"，不证明"SDCC 会怎么报错"。见 docs/15 §S66.1/§S66.3。
//!
//! 依赖别的包的示例（`str-demo` 用到 `espressif/esp8266ex` 驱动）只钉"形状在不在"，
//! 不钉精确条数 —— 那个数字会随驱动实现变化，钉死它只会让别的轮次无端变红。
//! 精确条数钉在**自己写的夹具**上（`fixture_census_is_pinned`）。

use std::path::{Path, PathBuf};
use std::process::Command;

/// 工作区根（`crates/zl` 的上两级）。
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

/// 夹具工程（板级包 `zhul/bluepill` + `st/stm32f103c8t6`，全部绝对路径）。
fn fixture(name: &str, source: &str) -> PathBuf {
    let root = workspace_root();
    let dir = root.join("target/zl-e2e").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建夹具目录");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname        = \"zhul-test/{name}\"\nversion     = \"0.1.0\"\n\
             kind        = \"app\"\ndescription = \"方言审计夹具\"\n\
             license     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n\
             [dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            root.join("packages/board/zhul/bluepill").display(),
            root.join("packages/chip/st/stm32f103c8t6").display()
        ),
    )
    .expect("写夹具清单");
    std::fs::write(dir.join("main.zl"), source).expect("写夹具源文件");
    dir
}

/// 把 `example` 复制到 `target/zl-e2e/dialect-<tag>-<example>/`，并把清单里的相对
/// `path = "…"` 改写成绝对路径（否则复制品找不到 `packages/`）。
///
/// 复制的原因：`zl build` 会在工程目录下写 `target/zl-build/…`，直接在 `examples/` 里跑
/// 会和别的测试并发写同一个目录。
///
/// 示例的清单是**共用**的：多数示例目录里没有 `zl.toml`，包图从最近的一份
/// （= `examples/zl.toml`）出发做 name → path 解析。所以复制品也必须带上那一份。
fn copy_example(example: &str, tag: &str) -> PathBuf {
    let root = workspace_root();
    let src = root.join("examples").join(example);
    let dst = root
        .join("target/zl-e2e")
        .join(format!("dialect-{tag}-{example}"));
    let _ = std::fs::remove_dir_all(&dst);
    copy_dir(&src, &dst);
    // 自己带了清单就用自己的（`str-demo` / `divmod`），否则用 `examples/zl.toml`。
    let (manifest_src, base) = if src.join("zl.toml").is_file() {
        (src.join("zl.toml"), src.clone())
    } else {
        (root.join("examples/zl.toml"), root.join("examples"))
    };
    // 直接读：读失败时把**路径**和 **OS 错误**一起报出来（比先 `is_file()` 再 `expect` 信息多）。
    let text = std::fs::read_to_string(&manifest_src)
        .unwrap_or_else(|e| panic!("读示例清单失败（{}）：{e}", manifest_src.display()));
    std::fs::write(dst.join("zl.toml"), absolute_dep_paths(&text, &base)).expect("写示例清单");
    dst
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).expect("建目录");
    for entry in std::fs::read_dir(src).expect("读目录") {
        let entry = entry.expect("目录项");
        let name = entry.file_name();
        let from = entry.path();
        let to = dst.join(&name);
        if entry.file_type().expect("类型").is_dir() {
            // 构建产物不复制（可能很大，而且会被重新生成）。
            if name != "target" {
                copy_dir(&from, &to);
            }
        } else {
            std::fs::copy(&from, &to).expect("复制文件");
        }
    }
}

/// 清单里 `path = "../../packages/x"` → 绝对路径（相对于**原**目录解析）。
fn absolute_dep_paths(manifest: &str, base: &Path) -> String {
    let mut out = String::new();
    for line in manifest.lines() {
        if let Some(start) = line.find("path = \"") {
            let after = start + "path = \"".len();
            if let Some(len) = line[after..].find('"') {
                let rel = &line[after..after + len];
                if !rel.starts_with('/') {
                    out.push_str(&line[..after]);
                    out.push_str(&base.join(rel).display().to_string());
                    out.push_str(&line[after + len..]);
                    out.push('\n');
                    continue;
                }
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// 示例/夹具的入口文件（`main.zl` 或 `src/main.zl`）。
///
/// 判据是**读得到非空内容**，不是 `is_file()`：本仓库的 `tools/check-assertions.py`
/// 把"只断言存在"当弱断言（存在但空的文件照样会让 `zl build` 失败）。
fn entry_of(dir: &Path) -> &'static str {
    match std::fs::read(dir.join("main.zl")) {
        Ok(b) if !b.is_empty() => "main.zl",
        _ => "src/main.zl",
    }
}

/// 编一份 C 出来（`--emit-c` 在**编译之前**落盘，所以"编译器缺该目标后端"不影响本测试：
/// 例如 Apple clang 没有 riscv32 后端，`divmod` 会在编译阶段失败，但 C 已经写出来了）。
fn emit_c(dir: &Path, target: Option<&str>) -> String {
    let entry = entry_of(dir);
    // 选项必须排在**位置参数之前**（`zl build` 的解析器不接受"文件之后再给 --target"）。
    let mut args: Vec<&str> = vec!["build", "--rebuild", "--emit-c", "audit.c"];
    if let Some(t) = target {
        args.extend(["--target", t]);
    }
    args.push(entry);
    let out = Command::new(zl())
        .args(&args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    let log = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let c_path = dir.join("audit.c");
    assert!(
        c_path.is_file(),
        "`zl build --emit-c` 没有落盘（{dir:?} target={target:?}）：{log}"
    );
    std::fs::read_to_string(&c_path).expect("读 audit.c")
}

/// 审计结果的紧凑形式：（构造名，次数）。
fn census(c: &str) -> Vec<(&'static str, usize)> {
    zl_cgen::audit::audit(c)
        .iter()
        .map(|k| (k.kind.name(), k.count))
        .collect()
}

/// 生成器自己不许发的东西（**每个**例子都查）：GNU 属性、内联汇编、宿主专有头。
fn assert_no_generator_only_gnu(c: &str, who: &str) {
    let found = zl_cgen::audit::audit(c);
    for k in &found {
        assert!(
            !matches!(k.kind.name(), "attribute" | "inline-asm"),
            "{who}: 生成的 C 里不该有 {}（那些在 zl-rt 的运行时文件里，不在生成器里）",
            k.kind.name()
        );
        assert_ne!(
            k.kind.name(),
            "host-header",
            "{who}: 真机档的 C 里不该有 <stdio.h>"
        );
        assert!(k.first_line >= 1, "{who}: 行号应该 1 起");
    }
}

/// 夹具（自己写的程序，形状可控）—— **精确**钉住构造条数。
///
/// 三条形状各对应一处 C 构造：
/// ① `fn pick` 的值位置 `if` ⇒ 1 处 `stmt-expr`；
/// ② `buf[i]`（变量下标）⇒ 1 处越界检查 `stmt-expr`；
/// ③ `console.write([65u8, 66u8])` 的数组字面量 ⇒ 1 处 `compound-literal`。
#[test]
fn fixture_census_is_pinned() {
    let src = r#"import "zhul/bluepill" as board

periph led: Gpio.Output on board.led1

state S = {
  level: u8 = 0
}

fn pick(x: u16) -> u8 {
  if x > 10u16 { 100u8 } else { 0u8 }
}

fn sum2(xs: u8[2]) -> u8 {
  xs[0] + xs[1]
}

every 100ms {
  let buf: u8[8] = 0
  let i: u8 = 0
  buf[i] = pick(11u16)
  state.level = buf[i]
  state.level = state.level + sum2([65u8, 66u8])
  led.set(state.level > 0u8)
}
"#;
    let dir = fixture("dialect-census", src);
    let c = emit_c(&dir, Some("thumbv7m-none-eabi"));
    let got = census(&c);
    assert_eq!(
        got,
        vec![("stmt-expr", 2), ("compound-literal", 1)],
        "夹具的形状变了（值位置 if / 越界检查 / 数组字面量）：\n{c}"
    );
    assert_no_generator_only_gnu(&c, "夹具");
    // SDCC 会拒的正是这些 —— 阶段 2 的 `--no-stmt-expr` 把它们降到 0。
    let bad = zl_cgen::backend::CBackend::SDCC_MCS51.rejects(&c);
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].count, 2);
    assert!(
        zl_cgen::backend::CBackend::CLANG_GNU11
            .rejects(&c)
            .is_empty()
    );
}

/// 仓库里**已有**的示例：只钉"形状在不在"，并打印真实条数（进 docs/15 §S66.2 的表）。
#[test]
fn repo_examples_census() {
    // （示例，目标，必须出现的构造）
    let cases: &[(&str, Option<&str>, &[&str])] = &[
        ("blink", Some("thumbv7m-none-eabi"), &["stmt-expr"]),
        (
            "interrupt-counter",
            Some("thumbv7m-none-eabi"),
            &["stmt-expr"],
        ),
        // 没有值位置 `if`/`match`：这份 C 里**一处**目标编译器不认的东西都没有。
        ("divmod", Some("zhul/rv32ec"), &[]),
        (
            "str-demo",
            Some("thumbv7m-none-eabi"),
            &["stmt-expr", "compound-literal"],
        ),
    ];
    let mut table = String::new();
    for (example, target, must) in cases {
        let dir = copy_example(example, "census");
        let c = emit_c(&dir, *target);
        let got = census(&c);
        table.push_str(&format!("{example:20} {got:?}\n"));
        for k in *must {
            assert!(
                got.iter().any(|(n, _)| n == k),
                "{example} 里应该出现 {k}（否则这条用例在空转）：{table}"
            );
        }
        if must.is_empty() {
            assert!(
                got.is_empty(),
                "{example} 应该一处构造都没有（它就是那个能直接喂给 SDCC 的样本）：{got:?}"
            );
        }
        assert_no_generator_only_gnu(&c, example);
    }
    // 打印出来是为了让跑测试的人（和写文档的人）看到**真实数字**，不是只看到绿。
    eprintln!("方言审计（target 见用例）：\n{table}");
    assert!(
        table.contains("stmt-expr"),
        "表里一次语句表达式都没有，这条测试可能在空转：\n{table}"
    );
}

/// SDCC 的判据（**未实测**，见文件头）：无 GNU 扩展的编译器会拒哪些构造。
#[test]
fn sdcc_rejects_exactly_the_statement_expressions() {
    let dir = copy_example("blink", "sdcc");
    let c = emit_c(&dir, Some("thumbv7m-none-eabi"));
    let bad = zl_cgen::backend::CBackend::SDCC_MCS51.rejects(&c);
    assert_eq!(bad.len(), 1, "blink 应该只有一类构造被 SDCC 拒：{bad:?}");
    assert_eq!(bad[0].kind.name(), "stmt-expr");
    assert_eq!(bad[0].count, 1);
    let line = c
        .lines()
        .nth(bad[0].first_line - 1)
        .expect("行号应指向真实行");
    assert!(line.contains("({"), "首次出现的行应真的含 `({{`：{line}");
    // clang 侧一条都不拒（现状后端收得下自己的产物）。
    assert!(
        zl_cgen::backend::CBackend::CLANG_GNU11
            .rejects(&c)
            .is_empty()
    );
}
