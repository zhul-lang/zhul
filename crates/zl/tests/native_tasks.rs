//! 自研后端的周期任务：`every` / `after` + SysTick 节拍（端到端）。
//!
//! 语义细节（周期倍数、一次性标志、向量表）由 `zl-arm` 的单测**真跑**验证；
//! 这份测试管的是**整条链路**：板级包的时钟被发现 → 自研后端算出 1ms 重装值 →
//! 产出 ELF/BIN。板级包的 `[clock]` 只有在**被 import 进源码**时才会被登记。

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

struct Proj {
    dir: PathBuf,
}

impl Proj {
    /// 造一个引用真实板级包 / 芯片包的临时工程。
    fn new(tag: &str, source: &str) -> Self {
        let root = workspace_root();
        let dir = root.join(format!("target/zl-e2e/native-tasks-{tag}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let board = root.join("packages/board/zhul/bluepill");
        let chip = root.join("packages/chip/st/stm32f103c8t6");
        std::fs::write(
            dir.join("zl.toml"),
            format!(
                "[package]\nname        = \"probe/tasks\"\nversion     = \"0.1.0\"\nkind        = \"app\"\ndescription = \"周期任务探针\"\nlicense     = \"MIT OR Apache-2.0\"\nzl          = \">=0.3.0\"\n\n[dependencies]\n\"zhul/bluepill\" = {{ path = \"{}\" }}\n\"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
                board.display(),
                chip.display()
            ),
        )
        .unwrap();
        std::fs::write(dir.join("src/main.zl"), source).unwrap();
        Proj { dir }
    }

    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = Command::new(zl())
            .args(args)
            .current_dir(&self.dir)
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

    fn exe(&self) -> PathBuf {
        self.dir
            .join("target/zl-build/thumbv7m-debug-src-main/app.bin")
    }
}

const WITH_BOARD: &str = "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\nevery 100ms {\n  state.n = state.n +% 1\n}\n\nafter 500ms {\n  state.n = 0u16\n}\n";

#[test]
fn native_backend_builds_periodic_tasks() {
    let p = Proj::new("build", WITH_BOARD);
    let (ok, out) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(ok, "自研后端应能构建周期任务：{out}");
    assert!(out.contains("自研 ARMv7-M 后端"), "{out}");
    let bin = p.exe();
    // 不只"文件在、还不空"：**读回来核对向量表**。
    // 首字 = 初始栈顶（落在 RAM 0x2000_0000 起），次字 = 复位入口（Thumb，bit0 = 1）。
    let bytes = std::fs::read(&bin).unwrap_or_else(|e| panic!("读 {}：{e}", bin.display()));
    assert!(
        bytes.len() >= 8,
        "镜像至少要装得下向量表：{} 字节",
        bytes.len()
    );
    let sp = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let reset = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    assert!(
        (0x2000_0000..0x2001_0000).contains(&sp),
        "初始栈顶应在该芯片的 RAM 里（0x2000_0000 起），实际 0x{sp:08X}"
    );
    assert_eq!(reset & 1, 1, "复位入口应有 Thumb 位：0x{reset:08X}");
    assert!(
        (0x0800_0000..0x0801_0000).contains(&(reset & !1)),
        "复位入口应落在 Flash 里，实际 0x{reset:08X}"
    );
}

/// 有任务但板级包没声明时钟 → 明确报错（不静默按错误的频率走）。
#[test]
fn tasks_without_a_clock_are_rejected_with_a_clear_error() {
    // 不 import 板级包 → `[clock]` 不会被登记
    let p = Proj::new(
        "noclock",
        "state S = { n: u16 = 0 }\n\nevery 100ms {\n  state.n = state.n +% 1\n}\n",
    );
    let (ok, out) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(!ok, "没有时钟应报错：{out}");
    assert!(out.contains("时钟"), "应说清缺的是时钟：{out}");
}

/// 任务的**数量**不影响 `zl_main` 的调度结构，但内核异常向量表里
/// 第 15 项（SysTick）必须始终指向处理器而不是 Default_Handler。
#[test]
fn systick_vector_is_installed() {
    let p = Proj::new("vector", WITH_BOARD);
    let (ok, out) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(ok, "{out}");
    let bytes = std::fs::read(p.exe()).unwrap();
    // 前 64 字节是向量表；第 15 项（偏移 60）应是 SysTick_Handler，
    // 而它一定落在 `.text`（0x08000040 之后）而不是复位循环处（0x08000042）。
    let entry = u32::from_le_bytes([bytes[60], bytes[61], bytes[62], bytes[63]]);
    assert!(
        entry > 0x0800_0042,
        "SysTick 向量应指向真正的处理器（不是 Default_Handler）：0x{entry:08X}"
    );
    assert_eq!(entry & 1, 1, "Thumb 地址最低位应为 1");
}

#[test]
fn deterministic_output_for_the_same_source() {
    let p = Proj::new("determinism", WITH_BOARD);
    let (ok, _) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(ok);
    let first = std::fs::read(p.exe()).unwrap();
    let (ok, _) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "--rebuild",
        "src/main.zl",
    ]);
    assert!(ok);
    let second = std::fs::read(p.exe()).unwrap();
    assert_eq!(first, second, "同一份源码应产出逐字节相同的镜像");
}

#[allow(dead_code)]
fn unused(_: &Path) {}

const WITH_IRQ: &str = "import \"st/stm32f103c8t6\" as chip\n\nstate S = { n: u16 = 0 }\n\ninterrupt EXTI0 priority 1 {\n  state.n = state.n +% 1\n}\n";

/// 外设中断：向量号从**芯片包的 `interrupts.h`** 读（单一事实来源），
/// 向量表下标 = 16 + 向量号（STM32F103C8 的 EXTI0 = 6）。
#[test]
fn native_backend_builds_an_interrupt_and_installs_its_vector() {
    let p = Proj::new("irq", WITH_IRQ);
    let (ok, out) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(ok, "自研后端应能构建中断：{out}");
    let bytes = std::fs::read(p.exe()).unwrap();
    let i = (16 + 6) * 4;
    let entry = u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
    assert_eq!(entry & 1, 1, "Thumb 位");
    assert!(
        entry > 0x0800_0042,
        "向量表第 16+6 项应指向真正的中断处理器：0x{entry:08X}"
    );
}

/// 芯片包的中断表里没有这个名字 → 点名报错，不猜向量号。
#[test]
fn native_backend_rejects_an_unknown_interrupt_name() {
    let p = Proj::new(
        "irq-unknown",
        "state S = { n: u16 = 0 }\n\ninterrupt NOPE priority 1 {\n  state.n = state.n +% 1\n}\n",
    );
    let (ok, out) = p.run(&[
        "build",
        "--target",
        "thumbv7m-none-eabi",
        "--backend",
        "zl",
        "src/main.zl",
    ]);
    assert!(!ok, "未知中断名应报错：{out}");
    assert!(out.contains("NOPE"), "应点名是哪个中断：{out}");
    assert!(out.contains("interrupts.h"), "应指出该去哪加：{out}");
}

/// **能力提示必须与实现一致**（声明 ↔ 现实）。
///
/// 报告末尾那行「已覆盖 X；Y 会明确报 E8002」是给用户看的**能力声明**，但它曾经写着
/// 「中断会报 E8002」—— 而中断其实早已支持（同一个程序用 `--backend zl` 构建成功、
/// 符号里还有 `zl_irq_EXTI0`）。这组断言逐条跑：列在「已覆盖」的必须能构建，
/// 列在「会报 E8002」的必须真的报。后端一长本事、那行不改，这里就会红。
#[test]
fn native_backend_capability_hint_matches_reality() {
    // ① 声明「已覆盖」的构造：必须能构建成功
    let covered: [(&str, &str); 5] = [
        (
            "周期任务 every",
            "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\nevery 100ms {\n  state.n = state.n +% 1\n}\n",
        ),
        (
            "中断",
            "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\nfn bump() { state.n = state.n +% 1u16 }\n\ninterrupt EXTI0 priority 1 {\n  bump()\n}\n\nevery 1ms { }\n",
        ),
        (
            "无载荷联合 match",
            "import \"zhul/bluepill\" as board\n\ntype Flag = On | Off\n\nstate S = { f: Flag = Off, n: u16 = 0 }\n\nfn read() -> u16 {\n  match state.f {\n    On => 1u16\n    Off => 0u16\n  }\n}\n\nevery 1ms {\n  state.n = read()\n}\n",
        ),
        (
            "u32 四则运算（内联）",
            "import \"zhul/bluepill\" as board\n\nstate S = { a: u32 = 4, b: u32 = 2, c: u32 = 0 }\n\nevery 1ms {\n  state.c = state.a / state.b\n}\n",
        ),
        (
            "记录字段 + 数组下标",
            "import \"zhul/bluepill\" as board\n\nstate S = { buf: u8[4] = 0, n: u16 = 0 }\n\nfn tick() {\n  state.buf[0] = 1u8\n  state.n = state.n +% 1u16\n}\n\nevery 1ms {\n  tick()\n}\n",
        ),
    ];
    for (name, src) in covered {
        let p = Proj::new(&format!("cover-{}", name.len()), src);
        let (ok, out) = p.run(&[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "src/main.zl",
        ]);
        assert!(ok, "提示说 `{name}` 已覆盖，但构建失败：{out}");
        assert!(
            !out.contains("error[E8002]"),
            "`{name}` 不该报 E8002：{out}"
        );
    }

    // ② 声明「会明确报 E8002」的构造：必须真的报（而不是静默产出错误代码/漏到 C 编译器）
    let unsupported: [(&str, &str); 2] = [
        (
            "浮点",
            "import \"zhul/bluepill\" as board\n\nstate S = { x: f32 = 0.0, n: u16 = 0 }\n\nfn tick() {\n  state.x = state.x + 0.5\n  state.n = state.n +% 1u16\n}\n\nevery 1ms {\n  tick()\n}\n",
        ),
        (
            "外设通道",
            "import \"zhul/bluepill\" as board\n\nperiph led: Gpio.Output on board.led1\n\nstate S = { n: u16 = 0 }\n\nfn tick() {\n  led.set(true)\n  state.n = state.n +% 1u16\n}\n\nevery 1ms {\n  tick()\n}\n",
        ),
    ];
    for (name, src) in unsupported {
        let p = Proj::new(&format!("unsup-{}", name.len()), src);
        let (ok, out) = p.run(&[
            "build",
            "--target",
            "thumbv7m-none-eabi",
            "--backend",
            "zl",
            "src/main.zl",
        ]);
        assert!(!ok, "提示说 `{name}` 会报 E8002，但构建成功了：{out}");
        assert!(out.contains("error[E8002]"), "`{name}` 应报 E8002：{out}");
    }
}

/// **入口可达性（W8001）与后端无关**：两条后端路径都要报。
///
/// 以前只有 clang 路径调 `bare_report`，自研后端走自己的报告 —— 同一份程序
/// 换个后端就**少一条警告**（"同一事实两条路径"，S1 的老毛病）。现在共用
/// `emit_entry_reachability`，这份测试把两个后端都钉住。
#[test]
fn entry_point_warning_is_reported_by_both_backends() {
    // 只有内联赋值、没有任何语言层函数入口 → 该报 W8001
    let src = "import \"zhul/bluepill\" as board\n\nstate S = { n: u16 = 0 }\n\ninterrupt EXTI0 priority 1 {\n  state.n = state.n +% 1u16\n}\n\nevery 1ms { }\n";
    let p = Proj::new("w8001-both", src);
    for (backend, target) in [("clang", "zhul/cortex-m3"), ("zl", "thumbv7m-none-eabi")] {
        let (ok, out) = p.run(&[
            "build",
            "--backend",
            backend,
            "--target",
            target,
            "src/main.zl",
        ]);
        assert!(ok, "{backend} 应能构建：{out}");
        assert!(
            out.contains("warning[W8001]"),
            "{backend} 也应报 W8001（入口可达性与后端无关）：{out}"
        );
    }
}
