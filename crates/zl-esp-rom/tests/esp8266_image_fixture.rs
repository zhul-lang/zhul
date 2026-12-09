//! **对拍夹具**：把"点灯程序 → ESP8266 镜像"钉到 esptool **独立产出**的字节上。
//!
//! 这两份期望值不是我们自己算的：它们是用本机 `/tmp/esptool_venv` 的
//! esptool **4.8.1**（GPL-2.0-or-later，**只用来对拍**，不进生产路径）生成的，
//! 事后又被我们逐字节复核过。复现命令：
//!
//! ```text
//! # 我们的产物（先落盘）
//! cargo run -p zl-esp-rom --example esp8266_blink -- --dump /tmp/blink-v1.bin
//! cargo run -p zl-esp-rom --example esp8266_blink -- --version 2 --dump /tmp/blink-v2.bin
//!
//! # ① esptool 从同样的段**从零构造**（段数据取自我们镜像里的 76 字节代码）
//! python3 - <<'PY'
//! from esptool.bin_image import ESP8266ROMFirmwareImage, ESP8266V2FirmwareImage, ImageSegment
//! code = open('/tmp/blink-v1.bin','rb').read()[16:16+76]
//! i1 = ESP8266ROMFirmwareImage(); i1.flash_mode, i1.flash_size_freq, i1.entrypoint = 2, 0x40, 0x40100010
//! i1.segments = [ImageSegment(0x40100000, code)]; i1.save('/tmp/x-esp-v1')
//! i2 = ESP8266V2FirmwareImage(); i2.flash_mode, i2.flash_size_freq, i2.entrypoint = 2, 0x40, 0x40100010
//! i2.segments = [ImageSegment(0x40200010, code), ImageSegment(0x40100000, code)]
//! i2.save('/tmp/x-esp-v2.bin')
//! PY
//! # ② 结果（本文件的两个夹具就是这两份字节）
//! #   v1 96 B   sha256 44c96cdc0441e32c540cf868aaceb3c1a4cec04c4668c71a8a8e6809320f34b8
//! #   v2 196 B  sha256 0da00c77eb0c1b8a997f4bcab7a0cf5ba49f183c570966894c438f871c4ab9bf
//! # ③ esptool 读回我们的 v1 再存 ⇒ 字节不变（无损往返）
//! #    esptool image_info 报：Entry 40100010 / 1 segment / IRAM @0x40100000 / Checksum 4c (valid)
//! #    esptool image_info --version 2 报：Image version 2 / 2 segments / 4MB / 40m / DIO /
//! #                                    Checksum 0x4c (valid)
//! ```
//!
//! **v2 的反向（把我们的 v2 交给 esptool 读回再存）不是逐字节相同的** —— 那是 esptool
//! 自己的读回有损：`bin_image.py:500` 把 IROM 段的装载地址清成 0 并标记"不进校验和"，
//! 于是再存时它认不出那是 IROM 段，把两段都塞进第二个头。**我们不做这种往返**：
//! 生产路径只有"我们的打包器 → 字节 → 烧"，夹具钉的是**正向**的逐字节一致。

use zl_cgen_xtensa::blink::{self, BlinkSpec};
use zl_esp_image::esp8266 as img;

/// esptool 从零构造的 v1 镜像（96 B）。
const FIXTURE_V1: [u8; 96] = [
    0xE9, 0x01, 0x02, 0x40, 0x10, 0x00, 0x10, 0x40, 0x00, 0x00, 0x10, 0x40, 0x4C, 0x00, 0x00, 0x00,
    0x00, 0x03, 0x00, 0x60, 0x00, 0x09, 0x00, 0x60, 0x04, 0x00, 0x00, 0x00, 0x73, 0x00, 0x00, 0x00,
    0x81, 0xFC, 0xFF, 0x91, 0xFC, 0xFF, 0xA1, 0xFC, 0xFF, 0xB1, 0xFC, 0xFF, 0xC2, 0xA0, 0x00, 0xC2,
    0x69, 0x00, 0xA2, 0x68, 0x04, 0xA2, 0x68, 0x02, 0x85, 0x00, 0x00, 0xA2, 0x68, 0x01, 0x45, 0x00,
    0x00, 0x06, 0xFC, 0xFF, 0x22, 0xA7, 0xD0, 0x32, 0xA7, 0xD0, 0x32, 0xC3, 0xFF, 0x56, 0x93, 0xFF,
    0xB2, 0x69, 0x05, 0x22, 0xC2, 0xFF, 0x56, 0xD2, 0xFE, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4C,
];

/// esptool 从零构造的 v2 镜像（196 B）。
const FIXTURE_V2: [u8; 196] = [
    0xEA, 0x04, 0x02, 0x40, 0x10, 0x00, 0x10, 0x40, 0x00, 0x00, 0x00, 0x00, 0x50, 0x00, 0x00, 0x00,
    0x00, 0x03, 0x00, 0x60, 0x00, 0x09, 0x00, 0x60, 0x04, 0x00, 0x00, 0x00, 0x73, 0x00, 0x00, 0x00,
    0x81, 0xFC, 0xFF, 0x91, 0xFC, 0xFF, 0xA1, 0xFC, 0xFF, 0xB1, 0xFC, 0xFF, 0xC2, 0xA0, 0x00, 0xC2,
    0x69, 0x00, 0xA2, 0x68, 0x04, 0xA2, 0x68, 0x02, 0x85, 0x00, 0x00, 0xA2, 0x68, 0x01, 0x45, 0x00,
    0x00, 0x06, 0xFC, 0xFF, 0x22, 0xA7, 0xD0, 0x32, 0xA7, 0xD0, 0x32, 0xC3, 0xFF, 0x56, 0x93, 0xFF,
    0xB2, 0x69, 0x05, 0x22, 0xC2, 0xFF, 0x56, 0xD2, 0xFE, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0xE9, 0x01, 0x02, 0x40, 0x10, 0x00, 0x10, 0x40, 0x00, 0x00, 0x10, 0x40, 0x4C, 0x00, 0x00, 0x00,
    0x00, 0x03, 0x00, 0x60, 0x00, 0x09, 0x00, 0x60, 0x04, 0x00, 0x00, 0x00, 0x73, 0x00, 0x00, 0x00,
    0x81, 0xFC, 0xFF, 0x91, 0xFC, 0xFF, 0xA1, 0xFC, 0xFF, 0xB1, 0xFC, 0xFF, 0xC2, 0xA0, 0x00, 0xC2,
    0x69, 0x00, 0xA2, 0x68, 0x04, 0xA2, 0x68, 0x02, 0x85, 0x00, 0x00, 0xA2, 0x68, 0x01, 0x45, 0x00,
    0x00, 0x06, 0xFC, 0xFF, 0x22, 0xA7, 0xD0, 0x32, 0xA7, 0xD0, 0x32, 0xC3, 0xFF, 0x56, 0x93, 0xFF,
    0xB2, 0x69, 0x05, 0x22, 0xC2, 0xFF, 0x56, 0xD2, 0xFE, 0x80, 0x00, 0x00, 0x00, 0x00, 0x00, 0x4C,
    0xDF, 0xD3, 0x9E, 0x35,
];

fn build_v1() -> img::Image {
    let program = blink::blink_program(BlinkSpec::default()).unwrap();
    let ram = img::Segment::new(program.origin, program.code.clone());
    img::pack_v1(blink::entry_point(), img::HeaderParams::default(), &[ram]).unwrap()
}

fn build_v2() -> img::Image {
    let program = blink::blink_program(BlinkSpec::default()).unwrap();
    let irom = img::Segment::new(img::IROM_MAP_START + 0x10, program.code.clone());
    let ram = img::Segment::new(program.origin, program.code.clone());
    img::pack_v2(
        blink::entry_point(),
        img::HeaderParams::default(),
        Some(&irom),
        &[ram],
    )
    .unwrap()
}

/// v1 镜像与 esptool 的产物**逐字节相同**（含 SHA-256）。
#[test]
fn v1_image_is_byte_identical_to_esptool() {
    let image = build_v1();
    assert_eq!(image.bytes, FIXTURE_V1);
    assert_eq!(image.len(), 96);
    assert_eq!(
        zl_pkg::sha256::digest_hex(&image.bytes),
        "sha256-44c96cdc0441e32c540cf868aaceb3c1a4cec04c4668c71a8a8e6809320f34b8"
    );
}

/// v2 镜像与 esptool 的产物**逐字节相同**（含 CRC32 尾巴）。
#[test]
fn v2_image_is_byte_identical_to_esptool() {
    let image = build_v2();
    assert_eq!(image.bytes, FIXTURE_V2);
    assert_eq!(image.len(), 196);
    assert_eq!(
        zl_pkg::sha256::digest_hex(&image.bytes),
        "sha256-0da00c77eb0c1b8a997f4bcab7a0cf5ba49f183c570966894c438f871c4ab9bf"
    );
    // 末尾 4 字节是 CRC32（小端），与 `esp8266_crc32` 一致
    assert_eq!(image.crc32, Some(0x359E_D3DF));
    assert_eq!(&image.bytes[192..196], &[0xDF, 0xD3, 0x9E, 0x35]);
}

/// esptool `image_info` 报出来的那些事实，我们在自己的解析器里也要读得一模一样。
///
/// 期望值逐条抄自 `esptool --chip esp8266 image_info`（v1）与 `image_info --version 2`
/// （v2）的实际输出，见本文件模块头。
#[test]
fn parsed_facts_match_what_esptool_prints() {
    let p1 = img::parse(&FIXTURE_V1).unwrap();
    assert_eq!(p1.version, 1);
    assert_eq!(p1.entry, 0x4010_0010);
    assert_eq!(p1.segments, vec![(0x4010_0000, 76)]);
    assert_eq!(p1.checksum, 0x4C);
    assert_eq!(p1.checksum, p1.checksum_recomputed);
    assert_eq!(p1.crc32, None);

    let p2 = img::parse(&FIXTURE_V2).unwrap();
    assert_eq!(p2.version, 2);
    assert_eq!(p2.entry, 0x4010_0010);
    assert_eq!(p2.segments, vec![(0, 80), (0x4010_0000, 76)]);
    assert_eq!(p2.checksum, 0x4C);
    assert_eq!(p2.checksum, p2.checksum_recomputed);
    // "Flash size: 4MB / Flash freq: 40m / Flash mode: DIO" ⇒ 0x40 / 0x40 / 2
    assert_eq!(p2.flash_mode, 2);
    assert_eq!(p2.flash_size_freq, 0x40);
    assert_eq!(p2.crc32, p2.crc32_recomputed);
}
