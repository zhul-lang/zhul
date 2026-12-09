//! 打印第一阶段的自证程序：**机器码字节 + Intel HEX**。
//!
//! 运行：`cargo run -p zl-cgen-xtensa --example xtensa_smoke`
//!
//! 这不是可烧写的 blink：没有启动代码、没有 GPIO 初始化、没有 Flash 镜像头
//! （第二阶段）。它只证明"指令编码 + 标签回填 + 自己的 Intel HEX"这条链是通的。

use zl_cgen_xtensa::smoke_program;

fn main() {
    // IRAM 起点（ESP8266 的指令 RAM）；4 字节对齐，`j` 才有合法目标。
    let image = smoke_program(0x4010_0000);
    println!("origin = {:#010X}", image.origin);
    println!(
        "bytes  = {}（{} 条 24 位指令）",
        image.len(),
        image.instructions()
    );
    print!("code   =");
    for (i, b) in image.code.iter().enumerate() {
        if i % 3 == 0 {
            print!(" ");
        }
        print!("{b:02X}");
    }
    println!();
    println!("{}", image.to_hex());
}
