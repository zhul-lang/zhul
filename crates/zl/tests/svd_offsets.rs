//! **生成的结构体偏移 = SVD 声明的事实**（`zl svd` 的寄存器布局回归）。
//!
//! 为什么单独一条：`zl svd --check` 只证明"文件没被手改过"（自洽），**不证明地址对**。
//! 实测踩到过：生成器把"空隙 > 4 字节"的空隙只补**一个** `RESERVED_x` 字段 ——
//! 模型里的游标走对了、C 结构体里却只占 4 字节，于是空隙之后的成员**全部偏移错位**，
//! 而 `registers.h` 照样编得过、`zl svd --check` 照样绿。后果是"编得过、上板写到别的
//! 寄存器上"，属于最难查的一类。三份真厂商 SVD 都有多字空隙（STM32F103 33 处 /
//! ESP32-C3 81 处 / CH32V003 12 处），所以这条断言覆盖**每一颗芯片包的每一个 32 位寄存器**：
//!
//! 1. 用 `zl_svd::parse_svd` 从包内 `vendor/*.svd` 拿到期望偏移；
//! 2. 生成一个 C 程序，打印 `offsetof(__typeof__(*ZL_外设), 寄存器)` 的实测值；
//! 3. 编译并运行它，逐条比对。
//!
//! 用 `__typeof__(*ZL_PFIC)` 而不是写死结构体名：`derivedFrom` 的外设会**共用**同一个
//! 结构体类型（`ZL_GPIOB` 指向 `zl_gpioa_t`），写死名字会张冠李戴。
//!
//! 依赖：本机有 `cc`（clang/gcc 都行）。没有就**跳过并打印原因**（不伪装成通过）。

use std::path::PathBuf;
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

/// 三颗芯片包：目录、SVD、以及"至少有多少个 32 位寄存器"（防止断言被写空）。
const PACKAGES: &[(&str, &str)] = &[
    ("packages/chip/st/stm32f103c8t6", "vendor/STM32F103.svd"),
    ("packages/chip/espressif/esp32c3", "vendor/esp32c3.svd"),
    ("packages/chip/wch/ch32v003", "vendor/ch32v003.svd"),
    // 一型号一包的 9 颗（2026-10-17 入）：**同一个断言对每一份厂商 SVD 都跑一遍** ——
    // 生成器写进 `registers.h` 的每个偏移都拿 SVD 里的声明核对（本轮就靠它把
    // "同偏移同名寄存器重复" 那个生成器缺陷照出来了：4 份 ST SVD 各 1..2 个结构体编不过）。
    ("packages/chip/st/stm32f401ccu6", "vendor/stm32f401.svd"),
    ("packages/chip/st/stm32f407vgt6", "vendor/stm32f407.svd"),
    ("packages/chip/st/stm32f411ceu6", "vendor/stm32f411.svd"),
    ("packages/chip/st/stm32g070rbt6", "vendor/stm32g070.svd"),
    ("packages/chip/st/stm32g431cbt6", "vendor/stm32g431.svd"),
    ("packages/chip/st/stm32g474ret6", "vendor/stm32g474.svd"),
    ("packages/chip/st/stm32h743vit6", "vendor/stm32h743v.svd"),
    (
        "packages/chip/gigadevice/gd32f103c8t6",
        "vendor/GD32F10x_MD.svd",
    ),
    (
        "packages/chip/gigadevice/gd32vf103cbt6",
        "vendor/GD32VF103.svd",
    ),
];

#[test]
fn generated_struct_offsets_match_the_vendor_svd() {
    let root = workspace_root();
    let out_dir = root.join("target/zl-e2e/svd-offsets");
    std::fs::create_dir_all(&out_dir).expect("建临时目录");
    let mut checked_total = 0usize;

    for (pkg, svd_rel) in PACKAGES {
        let dir = root.join(pkg);
        let svd_path = dir.join(svd_rel);
        let Ok(xml) = std::fs::read_to_string(&svd_path) else {
            panic!("芯片包里应有厂商 SVD：{}", svd_path.display());
        };
        let dev = zl_svd::parse_svd(&xml).expect("解析厂商 SVD");

        // 期望：32 位寄存器 → 偏移（继承 derivedFrom 的布局）
        let mut wants: Vec<(String, u32)> = Vec::new();
        for p in &dev.peripherals {
            let regs: Vec<&zl_svd::SvdRegister> = if p.registers.is_empty() {
                match &p.derived_from {
                    Some(src) => dev
                        .peripherals
                        .iter()
                        .find(|q| &q.name == src)
                        .map(|q| q.registers.iter().collect())
                        .unwrap_or_default(),
                    None => Vec::new(),
                }
            } else {
                p.registers.iter().collect()
            };
            for r in regs {
                if r.size == 32 {
                    wants.push((format!("{}.{}", p.name, r.name), r.offset));
                }
            }
        }
        assert!(
            wants.len() >= 100,
            "{pkg} 的 SVD 里 32 位寄存器太少（{} 个），这条断言会变成空转",
            wants.len()
        );

        // 生成的 C：逐条打印实测偏移
        let mut c = String::from("#include <stdint.h>\n#include <stdio.h>\n#include <stddef.h>\n");
        c.push_str("#include \"registers.h\"\n\nint main(void) {\n");
        for (name, _) in &wants {
            let (periph, reg) = name.split_once('.').expect("外设.寄存器");
            // 宏名 = `ZL_<SVD 里的外设名>`，**原样、不转大写**：厂商 SVD 里有
            // `ADC_Common` / `I2S2ext` 这种混大小写的名字，转大写拼出来的宏根本不存在
            // （实测 F401/F407/F411/H743 的夹具因此编不过），而生成器写的是原样名字。
            c.push_str(&format!(
                "  printf(\"{} %lu\\n\", (unsigned long)offsetof(__typeof__(*ZL_{}), {}));\n",
                name, periph, reg
            ));
        }
        c.push_str("  return 0;\n}\n");
        let c_path = out_dir.join(format!("{}.c", pkg.replace('/', "_")));
        std::fs::write(&c_path, &c).expect("写 C 夹具");
        let exe = out_dir.join(format!("{}.exe", pkg.replace('/', "_")));

        let cc = std::env::var("CC").unwrap_or_else(|_| "cc".to_string());
        let build = Command::new(&cc)
            .arg("-std=gnu11")
            .arg("-I")
            .arg(&dir)
            .arg(&c_path)
            .arg("-o")
            .arg(&exe)
            .output();
        match build {
            Ok(o) if o.status.success() => {}
            Ok(o) => panic!(
                "{pkg} 的偏移夹具编不过（说明生成的 registers.h 有问题）：\n{}",
                String::from_utf8_lossy(&o.stderr)
            ),
            Err(e) => {
                eprintln!("跳过：本机没有 `cc`（{e}）");
                return;
            }
        }
        let run = Command::new(&exe).output().expect("运行偏移夹具");
        assert!(run.status.success(), "{pkg} 的偏移夹具运行失败");
        let stdout = String::from_utf8_lossy(&run.stdout).to_string();
        let mut lines = 0usize;
        for line in stdout.lines() {
            let Some((name, actual)) = line.rsplit_once(' ') else {
                continue;
            };
            let actual: u32 = actual.parse().expect("偏移是十进制");
            let expect = wants
                .iter()
                .find(|(n, _)| n == name)
                .map(|(_, o)| *o)
                .expect("打印的行应来自期望表");
            assert_eq!(
                actual, expect,
                "{pkg} 的 {name}：生成的结构体偏移 0x{actual:X} != SVD 声明的 0x{expect:X}\n\
                 （这类错误编得过、门禁也绿，但上板会写到别的寄存器上）"
            );
            lines += 1;
        }
        assert_eq!(
            lines,
            wants.len(),
            "{pkg}：只核对到 {lines}/{} 个寄存器",
            wants.len()
        );
        checked_total += lines;
    }
    assert!(
        checked_total >= 300,
        "总共只核对了 {checked_total} 个寄存器，太少（断言可能没真的跑起来）"
    );
    eprintln!("已逐条核对 {checked_total} 个寄存器偏移");
}

/// 间接守护：芯片包必须自带厂商 SVD（少了它就没法重生成、也没法核对偏移）。
#[test]
fn every_chip_package_keeps_its_vendor_svd() {
    let root = workspace_root();
    for (pkg, svd_rel) in PACKAGES {
        let p = root.join(pkg).join(svd_rel);
        let len = std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        assert!(len > 100_000, "芯片包应自带厂商 SVD：{}", p.display());
    }
}
