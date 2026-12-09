//! **从 crate 外面**验证第一阶段的自证契约：公开 API → 机器码 → Intel HEX。
//!
//! 单元测试在 `src/` 里贴着实现；这一份只走 `pub` API，防止"只有内部函数能拼出
//! 正确字节、外面的接口是坏的"。

use zl_cgen_xtensa::{Image, isa, smoke_program};

/// 最小程序的 30 字节必须逐字节等于手工期望值（每条编码的 RM 页码见 `src/isa.rs`）。
#[test]
fn public_smoke_program_is_byte_exact() {
    let image = smoke_program(0);
    assert_eq!(image.origin, 0);
    assert_eq!(image.len(), 30);
    assert_eq!(image.instructions(), 10);
    assert_eq!(
        image.code,
        vec![
            0x22, 0xA0, 0x01, // movi a2,1        RM p.421
            0x32, 0xA0, 0x02, // movi a3,2        RM p.421
            0x30, 0x42, 0x80, // add a4,a2,a3     RM p.248
            0x20, 0x54, 0xC0, // sub a5,a4,a2     RM p.542
            0x62, 0xA0, 0x00, // movi a6,0        RM p.421
            0x20, 0x66, 0x80, // add a6,a6,a2     RM p.248
            0x72, 0x28, 0x00, // l32i a7,a8,0     RM p.378
            0x72, 0x68, 0x00, // s32i a7,a8,0     RM p.510
            0x56, 0x36, 0xFF, // bnez a6,loop     RM p.290（回跳 13 字节）
            0x46, 0xF8, 0xFF, // j start          RM p.366（回跳 31 字节）
        ]
    );
}

/// HEX 是我们自己的：IRAM 起点要有扩展线性地址记录，数据记录与 EOF 逐字节可对。
#[test]
fn public_hex_at_iram_is_byte_exact() {
    let image = smoke_program(0x4010_0000);
    assert_eq!(
        image.to_hex(),
        ":020000044010AA\n\
         :1000000022A00132A0023042802054C062A0002011\n\
         :0E00100066807228007268005636FF46F8FFC0\n\
         :00000001FF\n"
    );
}

/// 每条支持的指令都在表里、都有**两条**手册页码（RM + Overview）与位模式。
#[test]
fn public_instruction_table_has_pages_for_every_entry() {
    assert_eq!(isa::INSTRUCTIONS.len(), 15);
    for info in isa::INSTRUCTIONS {
        assert!(info.rm_page > 0, "{} 缺少 ISA RM 页码", info.mnemonic);
        assert!(info.page > 0, "{} 缺少 Overview 页码", info.mnemonic);
        assert!(!info.bits.is_empty(), "{} 缺少位模式", info.mnemonic);
    }
}

/// 空镜像只有 EOF；`to_hex` 不产生假记录。
#[test]
fn public_empty_image_hex_is_eof_only() {
    let image = Image {
        origin: 0x4020_0000,
        code: Vec::new(),
    };
    assert!(image.is_empty());
    assert_eq!(image.to_hex(), ":00000001FF\n");
}
