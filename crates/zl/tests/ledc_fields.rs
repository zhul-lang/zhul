//! **LEDC 定时器/通道的位号：芯片包 `drivers.h` 的宏 = 厂商 SVD 的事实**。
//!
//! 为什么单独一条：ESP32-C3 的 LEDC 通道/定时器寄存器是 SVD 里的 **`<dim>` 数组**
//! （`TIMER%s_CONF` / `CH%s_CONF0` / `CH%s_DUTY`），生成器把数组平铺成
//! `TIMER0_CONF …` / `CH0_CONF0 …`；而**字段位号**没有进生成的 `registers.h`
//! （那里只有寄存器名与偏移）。于是驱动里的位号必须由芯片包自己写 —— 那就必须有一条
//! **与来源逐条比对**的断言，否则"位号写错"会一路走到"上板写到别的位上"。
//!
//! 这一条的做法：从包内厂商 SVD 里解出位号 →
//! 生成一个 C 程序 `#include` 芯片包的 `drivers.h`，让它把宏的取值打印出来 →
//! 编译运行 → 逐条比对（shift 与"字段宽度对应的掩码"都要对上）。
//!
//! 依赖本机 `cc`；没有就**跳过并打印原因**（不伪装成通过）。

use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 从 SVD 文本里取一个 `<register>` 块（按名字精确匹配），返回 `(field, offset, width)`。
///
/// 只做这件事：SVD 里 `<dim>` 数组寄存器的名字里带 `%s`，字段位号就写在那个块里。
fn svd_fields(xml: &str, register: &str) -> Vec<(String, u32, u32)> {
    let needle = format!("<name>{register}</name>");
    let Some(pos) = xml.find(&needle) else {
        return Vec::new();
    };
    let tail = &xml[pos..];
    let Some(open) = tail.find("<fields>") else {
        return Vec::new();
    };
    let Some(close) = tail[open..].find("</fields>") else {
        return Vec::new();
    };
    let body = &tail[open..open + close];
    let mut out = Vec::new();
    for chunk in body.split("<field>").skip(1) {
        let name = chunk
            .split("<name>")
            .nth(1)
            .and_then(|s| s.split("</name>").next())
            .unwrap_or("")
            .to_string();
        let num = |tag: &str| -> Option<u32> {
            chunk
                .split(tag)
                .nth(1)
                .and_then(|s| s.split('<').next())
                .and_then(|s| s.trim().trim_start_matches("0x").parse::<u32>().ok())
        };
        if let (Some(off), Some(w)) = (num("<bitOffset>"), num("<bitWidth>")) {
            out.push((name, off, w));
        }
    }
    out
}

fn run(cmd: &mut Command) -> (bool, String) {
    let out = cmd.output().expect("运行命令");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 每个被核对的字段：SVD 寄存器、SVD 字段名、`drivers.h` 里的 shift 宏、掩码宏（可选）。
///
/// 掩码宏按"字段宽度"核对：`MASK << SHIFT == ((1 << width) - 1) << offset`。
const FIELDS: &[(&str, &str, &str, Option<&str>)] = &[
    (
        "TIMER%s_CONF",
        "DUTY_RES",
        "ZL_LEDC_TIMER_CONF_DUTY_RES_SHIFT",
        Some("ZL_LEDC_TIMER_CONF_DUTY_RES_MASK"),
    ),
    (
        "TIMER%s_CONF",
        "CLK_DIV",
        "ZL_LEDC_TIMER_CONF_CLK_DIV_SHIFT",
        Some("ZL_LEDC_TIMER_CONF_CLK_DIV_MASK"),
    ),
    (
        "TIMER%s_CONF",
        "PAUSE",
        "ZL_LEDC_TIMER_CONF_PAUSE_SHIFT",
        None,
    ),
    ("TIMER%s_CONF", "RST", "ZL_LEDC_TIMER_CONF_RST_SHIFT", None),
    (
        "TIMER%s_CONF",
        "TICK_SEL",
        "ZL_LEDC_TIMER_CONF_TICK_SEL_SHIFT",
        None,
    ),
    (
        "TIMER%s_CONF",
        "PARA_UP",
        "ZL_LEDC_TIMER_CONF_PARA_UP_SHIFT",
        None,
    ),
    (
        "CH%s_CONF0",
        "TIMER_SEL",
        "ZL_LEDC_CH_CONF0_TIMER_SEL_SHIFT",
        None,
    ),
    (
        "CH%s_CONF0",
        "SIG_OUT_EN",
        "ZL_LEDC_CH_CONF0_SIG_OUT_EN_SHIFT",
        None,
    ),
    (
        "CH%s_CONF0",
        "IDLE_LV",
        "ZL_LEDC_CH_CONF0_IDLE_LV_SHIFT",
        None,
    ),
    // `CHn_DUTY` 的 `DUTY` 从 bit0 起，驱动里直接用掩码（没有单独的 SHIFT 宏）
    (
        "CH%s_DUTY",
        "DUTY",
        "ZL_LEDC_CH_DUTY_MASK",
        Some("ZL_LEDC_CH_DUTY_MASK"),
    ),
];

#[test]
fn ledc_bit_positions_match_the_vendor_svd() {
    let root = workspace_root();
    let svd_path = root.join("packages/chip/espressif/esp32c3/vendor/esp32c3.svd");
    let xml = std::fs::read_to_string(&svd_path).expect("读厂商 SVD");
    let header = root.join("packages/chip/espressif/esp32c3/drivers.h");
    assert!(header.is_file(), "芯片包应有 drivers.h");

    // ① 期望值来自 SVD（不是手抄）。先确认真的解到了 —— 否则这条测试会"空过"。
    let mut wants: Vec<(String, u32, u32, Option<String>)> = Vec::new();
    for (reg, field, shift_macro, mask_macro) in FIELDS {
        let fs = svd_fields(&xml, reg);
        assert!(
            !fs.is_empty(),
            "SVD 里应有 {reg} 的字段（解析器至少要认得 <fields>/<bitOffset>/<bitWidth>）"
        );
        let (_, off, w) = fs
            .iter()
            .find(|(n, _, _)| n == field)
            .unwrap_or_else(|| panic!("SVD 的 {reg} 里应有字段 {field}：{fs:?}"));
        wants.push((
            (*shift_macro).to_string(),
            *off,
            *w,
            mask_macro.map(|m| (*m).to_string()),
        ));
    }

    // ② 让 C 编译器把宏的值打印出来（宏是唯一来源；测试不重抄一遍数字）
    let out_dir = root.join("target/zl-e2e/ledc-fields");
    std::fs::create_dir_all(&out_dir).expect("建临时目录");
    let mut code = String::from("#include <stdio.h>\n");
    code.push_str(&format!("#include \"{}\"\n", header.display()));
    code.push_str("int main(void) {\n");
    for (i, (shift, off, w, mask)) in wants.iter().enumerate() {
        // `_MASK` 形态的宏本身就代表字段宽度；`_SHIFT` 形态的宏要与 bitOffset 相等。
        if shift.ends_with("_MASK") {
            code.push_str(&format!(
                "  printf(\"mask {} %u %u\\n\", (unsigned)({shift}), (unsigned)({w}));\n",
                i
            ));
        } else {
            code.push_str(&format!(
                "  printf(\"shift {} %u %u\\n\", (unsigned)({shift}), (unsigned)({off}));\n",
                i
            ));
            if let Some(m) = mask {
                code.push_str(&format!(
                    "  printf(\"mask {} %u %u\\n\", (unsigned)({m}), (unsigned)({w}));\n",
                    i
                ));
            }
        }
    }
    code.push_str("  return 0;\n}\n");
    let c = out_dir.join("fields.c");
    std::fs::write(&c, code).expect("写 fields.c");
    let exe = out_dir.join("fields");
    let (ok, log) = run(Command::new("cc").args([
        "-std=gnu11",
        "-I",
        header.parent().expect("包目录").to_str().expect("路径"),
        // `drivers.h` include 了运行时的头（`zl_panic` 等）—— 与 riscv_uart 的夹具同一做法
        "-I",
        root.join("crates/zl-rt/runtime").to_str().expect("路径"),
        c.to_str().expect("路径"),
        "-o",
        exe.to_str().expect("路径"),
    ]));
    assert!(ok, "位号夹具应能编成宿主可执行文件：{log}");
    let (ok, out) = run(&mut Command::new(&exe));
    assert!(ok, "夹具应能跑：{out}");

    // ③ 逐条比对
    let mut checked = 0usize;
    for line in out.lines() {
        let f: Vec<&str> = line.split_whitespace().collect();
        let kind = f.first().copied().unwrap_or("");
        let idx: usize = f[1].parse().expect("序号");
        let got: u32 = f[2].parse().expect("宏的值");
        let want: u32 = f[3].parse().expect("SVD 的期望值");
        match kind {
            "shift" => {
                assert_eq!(
                    got, want,
                    "宏 {} 的 shift 应等于 SVD 里 {} 的 bitOffset",
                    wants[idx].0, FIELDS[idx].1
                );
                checked += 1;
            }
            "mask" => {
                assert_eq!(
                    got,
                    (1u32 << want) - 1,
                    "宏 {}（或 {} 的掩码）应与 SVD 的字段宽度 {want} 一致（宽度不符 = 会写到相邻字段上）",
                    wants[idx].3.clone().unwrap_or_default(),
                    wants[idx].0
                );
                checked += 1;
            }
            other => panic!("未预期的输出行：{other}"),
        }
    }
    // 每条字段至少核一次（SHIFT 或 MASK）：防止断言被写空
    assert!(
        checked >= wants.len(),
        "每个字段都要至少核一次，实际 {checked}/{}",
        wants.len()
    );
}
