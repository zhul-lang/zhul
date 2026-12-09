//! **元器件驱动第 1 批**（6 个包）的验收：逐字节事务 + 真机档 ELF 无未定义符号。
//!
//! 六条能力行（`spec/capabilities.json` 的 `pkg.driver-*`）都指向本文件，
//! 每台器件一个 `#[test]`，一次跑完两件事：
//!
//! ① **包自带的 `test` 块**（宿主档，不需要硬件）：`zl test packages/driver/<厂商>/<名字>/src/lib.zl`
//!    必须全过，并且**逐字节事务的原文**必须出现在输出里
//!    （`zl: i2c[0] txn=1 [S 0x68+W 0x00 Sr 0x68+R … P] -> Ok`、`-> Nack`、`-> Timeout`、
//!    `zl: spi[0] txn=1 [S mosi 0x9F 0x00 0x00 0x00 | miso 0x00 0xEF 0x40 0x17] -> Ok`）。
//!    为什么要断言**原文**而不是"退出码 0"：退出码 0 只能证明"断言没失败"，
//!    证明不了"事务真的是那个字节序"——而字节序正是这一批驱动唯一能兑现的承诺。
//!
//! ② **真机档**：`examples/<示例>/` 用 `zl build --target thumbv7m-none-eabi` 出 ELF，
//!    再用 `zl_link::parse_elf` 断言**未定义符号 0 个**（`-nostdlib` 下这是最容易漏的一类），
//!    并断言驱动包自己的符号真的链进了产物（不是"编译过、链接时被 gc 光"）。
//!
//! **未验证**：真板一律未验证 —— 这一整套只证明"字节序/换算/错误路径与手册一致"，
//! 不证明接上器件就能通（每台器件的 `SOURCE` 里都列了自己的未验证项）。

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

fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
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

/// 一台器件的全部证据。
struct Device {
    /// `packages/driver/` 下的相对目录（`maxim/ds3231`）
    pkg: &'static str,
    /// 示例目录（`examples/ds3231-clock`）
    example: &'static str,
    /// 包自带 `test` 块的个数
    tests: usize,
    /// 必须出现在 `zl test` 输出里的**逐字节事务原文**
    lines: &'static [&'static str],
    /// 必须出现在 ELF 里的驱动符号（`zl_fn_<命名空间>_<名字>__<函数>`，证明包真被链进固件）
    symbol: &'static str,
}

const DEVICES: &[Device] = &[
    Device {
        pkg: "maxim/ds3231",
        example: "examples/ds3231-clock",
        tests: 11,
        lines: &[
            // 读时间：S 0x68+W 0x00 Sr 0x68+R <7 字节> P
            "zl: i2c[0] txn=1 [S 0x68+W 0x00 Sr 0x68+R 0x00 0x42 0x23 0x02 0x15 0x07 0x25 P] -> Ok",
            // 写时间：一次块写 8 字节
            "zl: i2c[0] txn=1 [S 0x68+W 0x00 0x00 0x42 0x23 0x02 0x15 0x07 0x25 P] -> Ok",
            // 错误路径：无应答 / 应答流取完
            "zl: i2c[0] txn=1 [S 0x68+W] -> Nack",
            "zl: i2c[0] txn=1 [S 0x68+W 0x00 Sr 0x68+R] -> Timeout",
            // 温度 11h
            "zl: i2c[0] txn=1 [S 0x68+W 0x11 Sr 0x68+R 0x19 0x40 P] -> Ok",
        ],
        symbol: "zl_fn_maxim_ds3231__read_time",
    },
    Device {
        pkg: "invensense/mpu6050",
        example: "examples/mpu6050-tilt",
        tests: 12,
        lines: &[
            "zl: i2c[0] txn=1 [S 0x68+W 0x75 Sr 0x68+R 0x68 P] -> Ok",
            // AD0 = 1 时地址跟着变
            "zl: i2c[0] txn=1 [S 0x69+W 0x75 Sr 0x69+R 0x68 P] -> Ok",
            // 14 字节块读（加速度 6 + 温度 2 + 陀螺 6）
            "zl: i2c[0] txn=1 [S 0x68+W 0x3B Sr 0x68+R 0x0F 0xA0 0xF0 0x60 0x00 0x00 0x0F 0x00 0xFF 0x9C 0x00 0x83 0x7F 0xFF P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x68+W] -> Nack",
            "zl: i2c[0] txn=1 [S 0x68+W 0x75 Sr 0x68+R] -> Timeout",
            // 唤醒 + 设量程（FS_SEL/AFS_SEL 在 bit4:3）
            "zl: i2c[0] txn=1 [S 0x68+W 0x6B 0x01 P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x68+W 0x1C 0x10 P] -> Ok",
            "zl: i2c[0] txn=2 [S 0x68+W 0x1B 0x08 P] -> Ok",
        ],
        symbol: "zl_fn_invensense_mpu6050__verify_id",
    },
    Device {
        pkg: "bosch/bme280",
        example: "examples/bme280-weather",
        tests: 12,
        lines: &[
            "zl: i2c[0] txn=1 [S 0x76+W 0xD0 Sr 0x76+R 0x60 P] -> Ok",
            // BMP280 的 0x58 必须被判成 ERR_BAD_ID
            "zl: i2c[0] txn=1 [S 0x76+W 0xD0 Sr 0x76+R 0x58 P] -> Ok",
            // 26 字节标定（0x88 起）
            "zl: i2c[0] txn=1 [S 0x76+W 0x88 Sr 0x76+R 0x60 0x6D 0x84 0x67 0x32 0x00 0xA0 0x8C 0x60 0xD7 0x58 0x00 0xE8 0x1C 0x50 0xFB 0xF9 0xFF 0xAC 0x26 0x0A 0xD8 0xBD 0x10 0x00 0x4B P] -> Ok",
            // 7 字节湿度标定（0xE1 起）
            "zl: i2c[0] txn=1 [S 0x76+W 0xE1 Sr 0x76+R 0x63 0x01 0x00 0x13 0x26 0x03 0x1E P] -> Ok",
            // 8 字节数据（0xF7 起）
            "zl: i2c[0] txn=1 [S 0x76+W 0xF7 Sr 0x76+R 0x54 0x7A 0xD0 0x80 0xA7 0x00 0x71 0x5C P] -> Ok",
            // 配置：先 ctrl_hum 再 ctrl_meas
            "zl: i2c[0] txn=1 [S 0x76+W 0xF2 0x01 P] -> Ok",
            "zl: i2c[0] txn=2 [S 0x76+W 0xF4 0x57 P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x76+W] -> Nack",
            "zl: i2c[0] txn=2 [S 0x77+W 0xD0 Sr 0x77+R] -> Timeout",
        ],
        symbol: "zl_fn_bosch_bme280__compensate_p",
    },
    Device {
        pkg: "solomon/ssd1306",
        example: "examples/ssd1306-hello",
        tests: 12,
        lines: &[
            "zl: i2c[0] txn=1 [S 0x3C+W 0x00 0xAE P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x3C+W 0x00 0xD5 0x80 P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x3C+W 0x00 0x21 0x00 0x7F P] -> Ok",
            // 写 'A'：5 列字形 7C 12 11 12 7C + 1 列空白（Adafruit glcdfont.c 原字节）
            "zl: i2c[0] txn=1 [S 0x3C+W 0x40 0x7C 0x12 0x11 0x12 0x7C 0x00 P] -> Ok",
            // 写 '0'：3E 51 49 45 3E
            "zl: i2c[0] txn=1 [S 0x3D+W 0x40 0x3E 0x51 0x49 0x45 0x3E 0x00 P] -> Ok",
            // 16 字节数据块
            "zl: i2c[0] txn=1 [S 0x3C+W 0x40 0x01 0x02 0x03 0x04 0x05 0x06 0x07 0x08 0x09 0x0A 0x0B 0x0C 0x0D 0x0E 0x0F 0x10 P] -> Ok",
            "zl: i2c[0] txn=1 [S 0x3C+W] -> Nack",
        ],
        symbol: "zl_fn_solomon_ssd1306__putc",
    },
    Device {
        pkg: "winbond/w25q64",
        example: "examples/w25q64-jedec",
        tests: 11,
        lines: &[
            // JEDEC ID = EF 40 17
            "zl: spi[0] txn=1 [S mosi 0x9F 0x00 0x00 0x00 | miso 0x00 0xEF 0x40 0x17] -> Ok",
            // IM/JM 版的 EF 70 17 会被判 ERR_BAD_ID
            "zl: spi[0] txn=1 [S mosi 0x9F 0x00 0x00 0x00 | miso 0x00 0xEF 0x70 0x17] -> Ok",
            // 状态寄存器
            "zl: spi[0] txn=1 [S mosi 0x05 0x00 | miso 0x00 0x03] -> Ok",
            "zl: spi[0] txn=1 [S mosi 0x05 0x00 | miso 0x00 0x01] -> Ok",
            "zl: spi[0] txn=2 [S mosi 0x05 0x00 | miso 0x00 0x00] -> Ok",
            // 读 16 字节：03 + 24 位地址 + 16 个哑字节
            "zl: spi[0] txn=1 [S mosi 0x03 0x00 0x10 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 0x00 | miso 0x00 0x00 0x00 0x00 0xA0 0xA1 0xA2 0xA3 0xA4 0xA5 0xA6 0xA7 0xA8 0xA9 0xAA 0xAB 0xAC 0xAD 0xAE 0xAF] -> Ok",
            // 页写：先写使能，再 02 + 地址，再 16 字节数据
            "zl: spi[0] txn=1 [S mosi 0x06 | miso -] -> Ok",
            "zl: spi[0] txn=2 [S mosi 0x02 0x00 0x20 0x00 | miso -] -> Ok",
            // 扇区擦
            "zl: spi[0] txn=2 [S mosi 0x20 0x00 0x30 0x00 | miso -] -> Ok",
        ],
        symbol: "zl_fn_winbond_w25q64__verify_jedec",
    },
    Device {
        pkg: "maxim/ds18b20",
        example: "examples/ds18b20-crc",
        // 7 条协议纯函数 + 8 条位时序/假时钟（`busy_wait_us` 与假 1-Wire 从机模型）
        tests: 15,
        // 1-Wire **没有** I²C/SPI 那种"总线事务"打印：它的证据是**逐微秒的等待序列**
        // （`fake_wait_us(i)`）与存在脉冲宽度，断言在包自己的 `test` 块里
        // （`crates/zl/tests/lang_primitives.rs` 也复核这 15 条）。这里如实留空。
        lines: &[],
        symbol: "zl_fn_maxim_ds18b20__scratch_crc_ok",
    },
];

/// 一台器件的完整验收（两个断言都在里面）。
fn check_device(dev: &Device, root: &Path) {
    // ① 包自带 test 块：全过 + 逐字节事务原文
    let pkg_dir = root.join("packages/driver").join(dev.pkg);
    let (ok, out) = run(&pkg_dir, &["test", "src/lib.zl"]);
    assert!(
        ok,
        "{} 的 `zl test` 应当全过（输出前 40 行）：\n{}",
        dev.pkg,
        out.lines().take(40).collect::<Vec<_>>().join("\n")
    );
    assert!(
        out.contains(&format!("全部 {} 个测试通过", dev.tests)),
        "{} 应当有 {} 个 test 块全过：\n{out}",
        dev.pkg,
        dev.tests
    );
    for line in dev.lines {
        assert!(
            out.contains(line),
            "{} 的逐字节事务原文没出现：\n  期望：{line}\n实际输出：\n{out}",
            dev.pkg
        );
    }

    // ② 真机档：ELF + 未定义符号 0 个 + 驱动符号真的链进去了
    let ex_dir = root.join(dev.example);
    let (ok, out) = run(
        &ex_dir,
        &["build", "--target", "thumbv7m-none-eabi", "src/main.zl"],
    );
    assert!(ok, "{} 的真机档应当构建成功：\n{out}", dev.example);
    let elf = ex_dir.join("target/zl-build/thumbv7m-debug-src-main/app.elf");
    assert!(
        elf.is_file(),
        "{} 没有产物 ELF：{}",
        dev.example,
        elf.display()
    );
    let bytes = std::fs::read(&elf).expect("读 ELF");
    assert!(
        bytes.len() > 1024,
        "{} 的产物太小：{} 字节",
        dev.example,
        bytes.len()
    );
    let obj = zl_link::parse_elf(&bytes).expect("产物不是 ELF");
    assert!(
        obj.undefined.is_empty(),
        "{} 的产物里有未定义符号（-nostdlib 下就是链接失败）：{:?}",
        dev.example,
        obj.undefined
    );
    assert!(
        obj.symbols.contains_key(dev.symbol),
        "{} 的产物里没有驱动符号 `{}` —— 包没被真的链进固件（符号表前 20 个：{:?}）",
        dev.example,
        dev.symbol,
        obj.symbols.keys().take(20).collect::<Vec<_>>()
    );
    assert!(
        obj.symbols.contains_key("SysTick_Handler"),
        "{} 的产物里没有 SysTick_Handler（芯片包接管节拍的证据）",
        dev.example
    );
}

#[test]
fn ds3231_driver_package_and_example() {
    check_device(&DEVICES[0], &workspace_root());
}

#[test]
fn mpu6050_driver_package_and_example() {
    check_device(&DEVICES[1], &workspace_root());
}

#[test]
fn bme280_driver_package_and_example() {
    check_device(&DEVICES[2], &workspace_root());
}

#[test]
fn ssd1306_driver_package_and_example() {
    check_device(&DEVICES[3], &workspace_root());
}

#[test]
fn w25q64_driver_package_and_example() {
    check_device(&DEVICES[4], &workspace_root());
}

#[test]
fn ds18b20_driver_package_and_example() {
    check_device(&DEVICES[5], &workspace_root());
}
