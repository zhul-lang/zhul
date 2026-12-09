//! STC8H8K64U 的 SFR 地址表（**逐条来自手册附录 DD「STC8H 系列头文件定义」p.2023-2039**）。
//!
//! 官方 `STC8H.h` **已入库**：`packages/chip/stc/stc8h8k64u/vendor/STC8H.h`
//! （67,789 B，SHA-256 `36bd885141b6e433d6601bcc0723d215ddde2955ff30a99829ec8dbdba093b75`，
//! 106 个 `sfr`）。本表的每个地址都与它**逐条对拍**；第二出处是手册正文的附录 DD
//! 「STC8H 系列头文件定义」p.2023-2039（`sfr P0 = 0x80;` 逐条，摘录在
//! `packages/probe/zhul/stc-isp/vendor/stc8h-isp-8.md`）。
//!
//! 我们**不走 C 方言**：8051 后端直接发机器码，所以没有 `sfr P0 = 0x80;` 被某个编译器
//! 静默当成赋值的坑（SDCC 手册 §3.5.1.7 p.41 记的就是那个坑）。

/// `P0`（p.2023：`sfr P0 = 0x80;`）。
pub const P0: u8 = 0x80;
/// `SP`（p.2023：`sfr SP = 0x81;`）。
pub const SP: u8 = 0x81;
/// `DPL`（p.2023：`sfr DPL = 0x82;`）。
pub const DPL: u8 = 0x82;
/// `DPH`（p.2023：`sfr DPH = 0x83;`）。
pub const DPH: u8 = 0x83;
/// `PCON`（p.2023：`sfr PCON = 0x87;`）。
pub const PCON: u8 = 0x87;
/// `TCON`（p.2023：`sfr TCON = 0x88;`）。
pub const TCON: u8 = 0x88;
/// `TMOD`（p.2023：`sfr TMOD = 0x89;`）。
pub const TMOD: u8 = 0x89;
/// `TL0`（p.2023：`sfr TL0 = 0x8a;`）。
pub const TL0: u8 = 0x8A;
/// `TL1`（p.2023：`sfr TL1 = 0x8b;`）。
pub const TL1: u8 = 0x8B;
/// `TH0`（p.2023：`sfr TH0 = 0x8c;`）。
pub const TH0: u8 = 0x8C;
/// `TH1`（p.2023：`sfr TH1 = 0x8d;`）。
pub const TH1: u8 = 0x8D;
/// `AUXR`（p.2023：`sfr AUXR = 0x8e;`；`EXTRAM` 位见 §10.2.3 p.836）。
pub const AUXR: u8 = 0x8E;
/// `P1`（p.2023：`sfr P1 = 0x90;`）。
pub const P1: u8 = 0x90;
/// `P1M1`（p.2024：`sfr P1M1 = 0x91;`）。
pub const P1M1: u8 = 0x91;
/// `P1M0`（p.2024：`sfr P1M0 = 0x92;`）。
pub const P1M0: u8 = 0x92;
/// `P0M1`（p.2024：`sfr P0M1 = 0x93;`）。
pub const P0M1: u8 = 0x93;
/// `P0M0`（p.2024：`sfr P0M0 = 0x94;`）。
pub const P0M0: u8 = 0x94;
/// `P2M1`（p.2024：`sfr P2M1 = 0x95;`）。
pub const P2M1: u8 = 0x95;
/// `P2M0`（p.2024：`sfr P2M0 = 0x96;`）。
pub const P2M0: u8 = 0x96;
/// `SCON`（p.2024：`sfr SCON = 0x98;`）。
pub const SCON: u8 = 0x98;
/// `SBUF`（p.2024：`sfr SBUF = 0x99;`）。
pub const SBUF: u8 = 0x99;
/// `S2CON`（p.2024：`sfr S2CON = 0x9a;`）。
pub const S2CON: u8 = 0x9A;
/// `S2BUF`（p.2024：`sfr S2BUF = 0x9b;`）。
pub const S2BUF: u8 = 0x9B;
/// `P2`（p.2024：`sfr P2 = 0xa0;`）。
pub const P2: u8 = 0xA0;
/// `P_SW1`（p.2024：`sfr P_SW1 = 0xa2;`）。
pub const P_SW1: u8 = 0xA2;
/// `IE`（p.2024：`sfr IE = 0xa8;`）。
pub const IE: u8 = 0xA8;
/// **`IE2 = AFH`**（中断允许寄存器 2）：UART2/3/4 接收中断使能位 **ES2=B0(0x01)、
/// ES3=B3(0x08)、ES4=B4(0x10)**（§12.4 表印刷 p.375 / §12.4.1 印刷 p.377；位值由官方例
/// §16.8.4/16.8.5/16.8.7 的 `IE2=0x01/0x08/0x10` 交叉确认）。复位 `0000,0000`。
pub const IE2: u8 = 0xAF;
/// `P3`（p.2024：`sfr P3 = 0xb0;`）。
pub const P3: u8 = 0xB0;
/// `P3M1`（p.2024：`sfr P3M1 = 0xb1;`）。
pub const P3M1: u8 = 0xB1;
/// `P3M0`（p.2024：`sfr P3M0 = 0xb2;`）。
pub const P3M0: u8 = 0xB2;
/// `P4M1`（p.2024：`sfr P4M1 = 0xb3;`）。
pub const P4M1: u8 = 0xB3;
/// `P4M0`（p.2024：`sfr P4M0 = 0xb4;`）。
pub const P4M0: u8 = 0xB4;
/// `IP`（p.2024：`sfr IP = 0xb8;`）。
pub const IP: u8 = 0xB8;
/// `P_SW2`（p.2024：`sfr P_SW2 = 0xba;`；`EAXFR` 是 B7）。
pub const P_SW2: u8 = 0xBA;
/// `P4`（p.2024：`sfr P4 = 0xc0;`）。
pub const P4: u8 = 0xC0;
/// `P5`（p.2025：`sfr P5 = 0xc8;`）。
pub const P5: u8 = 0xC8;
/// `P5M1`（p.2025：`sfr P5M1 = 0xc9;`）。
pub const P5M1: u8 = 0xC9;
/// `P5M0`（p.2025：`sfr P5M0 = 0xca;`）。
pub const P5M0: u8 = 0xCA;
/// `P6M1`（p.2025：`sfr P6M1 = 0xcb;`）。
pub const P6M1: u8 = 0xCB;
/// `P6M0`（p.2025：`sfr P6M0 = 0xcc;`）。
pub const P6M0: u8 = 0xCC;
/// `P7M1`（p.2026：`sfr P7M1 = 0xe1;`）。
pub const P7M1: u8 = 0xE1;
/// `P7M0`（p.2026：`sfr P7M0 = 0xe2;`）。
pub const P7M0: u8 = 0xE2;
/// `PSW`（p.2025：`sfr PSW = 0xd0;`）。
pub const PSW: u8 = 0xD0;
/// `T2H`（p.2025：`sfr T2H = 0xd6;`）。
pub const T2H: u8 = 0xD6;
/// `T2L`（p.2025：`sfr T2L = 0xd7;`）。
pub const T2L: u8 = 0xD7;
/// `ACC`（p.2026：`sfr ACC = 0xe0;`）。
pub const ACC: u8 = 0xE0;
/// `P6`（p.2026：`sfr P6 = 0xe8;`）。
pub const P6: u8 = 0xE8;
/// `B`（p.2026：`sfr B = 0xf0;`）。
pub const B: u8 = 0xF0;
/// `P7`（p.2027：`sfr P7 = 0xf8;`）。
pub const P7: u8 = 0xF8;

/// 端口号 → 端口 SFR（P0..P7）。**不认识的端口号返回 `None`**，不按偏移猜。
pub fn port_sfr(port: u8) -> Option<u8> {
    Some(match port {
        0 => P0,
        1 => P1,
        2 => P2,
        3 => P3,
        4 => P4,
        5 => P5,
        6 => P6,
        7 => P7,
        _ => return None,
    })
}

/// 端口号 → `(M1, M0)` 两个模式寄存器的地址（p.2024-2025）。
///
/// 手册 §12 p.936：`M1:M0 = 00` 准双向、`01` 推挽、`10` 高阻、`11` 开漏。
/// `Gpio.Output` 用**推挽**（`M0=1, M1=0`）。
pub fn port_mode_sfr(port: u8) -> Option<(u8, u8)> {
    Some(match port {
        0 => (P0M1, P0M0),
        1 => (P1M1, P1M0),
        2 => (P2M1, P2M0),
        3 => (P3M1, P3M0),
        4 => (P4M1, P4M0),
        5 => (P5M1, P5M0),
        6 => (P6M1, P6M0),
        7 => (P7M1, P7M0),
        _ => return None,
    })
}

/// 可位寻址 SFR 的位地址：`sfr + bit`（SFR 地址必须 8 的倍数，bit 0..=7）。
///
/// 8051 的位地址空间里，SFR 区从 `80H` 起按"字节地址 + 位号"线性排列；P0-P7、TCON、
/// SCON、IE、ACC 等都满足 8 的倍数（附录 DD 的 `sbit P00 = P0^0;` 同一条规则）。
pub fn bit_address(sfr: u8, bit: u8) -> Option<u8> {
    if sfr % 8 == 0 && bit < 8 {
        Some(sfr + bit)
    } else {
        None
    }
}

/// `EA`（`IE^7`，p.2024：`sbit EA = IE^7;`）。
pub const EA_BIT: u8 = IE + 7;
/// `ET0`（`IE^1`，p.2024：`sbit ET0 = IE^1;`）。
pub const ET0_BIT: u8 = IE + 1;
/// `TR0`（`TCON^4`，p.2023：`sbit TR0 = TCON^4;`）。
pub const TR0_BIT: u8 = TCON + 4;
/// `TR1`（`TCON^6`，p.2023：`sbit TR1 = TCON^6;`）。
pub const TR1_BIT: u8 = TCON + 6;
/// `RI`（`SCON^0`，位地址 **98H**；§16.2 印刷 p.550 的位序表把 `RI` 放在 B0，
/// §16.3.1 印刷 p.551 定义「串行接收到停止位的中间时刻由硬件自动将 RI 置 1 …
/// 响应中断后 RI 必须由软件清零」）。
pub const RI_BIT: u8 = SCON;
/// `TI`（`SCON^1`，p.2024：`sbit TI = SCON^1;`）。
pub const TI_BIT: u8 = SCON + 1;
/// `REN`（`SCON^4`，p.2024：`sbit REN = SCON^4;`）。
pub const REN_BIT: u8 = SCON + 4;
/// `S2TI` 在 `ACC` 里的位地址（`S2CON` 地址 `9AH` **不可位寻址**，只能先 `MOV A,S2CON`）。
pub const ACC_BIT0: u8 = ACC;
/// `ACC.1`（位地址 E1H；UART2 的 `S2TI` 经 `MOV A,S2CON` + `JNB ACC.1` 轮询）。
pub const ACC_BIT1: u8 = ACC + 1;

/// **UART3**：`S3CON = ACH`、`S3BUF = ADH`（STC8H 手册 §16.2 印刷 p.550；
/// 位序 `S3SM0 S3ST3 S3SM2 S3REN S3TB8 S3RB8 S3TI S3RI`，复位 `0000,0000`）。
pub const S3CON: u8 = 0xAC;
/// UART3 数据寄存器（写触发发送、读取接收缓冲）。
pub const S3BUF: u8 = 0xAD;
/// **UART4**：`S4CON = 84H`、`S4BUF = 85H`（同上；位序 `S4SM0 S4ST4 S4SM2 S4REN ...`）。
pub const S4CON: u8 = 0x84;
/// UART4 数据寄存器（写触发发送、读取接收缓冲）。
pub const S4BUF: u8 = 0x85;

/// **定时器 4/3 控制寄存器 `T4T3M = 0D1H`**（STC8H 手册 §14.2 印刷 p.453、§14.5.1 p.465）：
/// `B7 T4R / B6 T4_C/T / B5 T4x12 / B4 T4CLKO / B3 T3R / B2 T3_C/T / B1 T3x12 / B0 T3CLKO`，
/// 复位 `0000,0000`。UART3/4 专用波特率用 T3/T4（1T 模式 ⇒ `T3x12/T4x12=1`）。
pub const T4T3M: u8 = 0xD1;
/// `T4H = 0D2H`、`T4L = 0D3H`（定时器 4 的 16 位重装，高/低字节）。
pub const T4H: u8 = 0xD2;
/// 定时器 4 重装低字节。
pub const T4L: u8 = 0xD3;
/// `T3H = 0D4H`、`T3L = 0D5H`（定时器 3 的 16 位重装，高/低字节）。
pub const T3H: u8 = 0xD4;
/// 定时器 3 重装低字节。
pub const T3L: u8 = 0xD5;

/// 中断优先级寄存器：`IP=B8H`（PS=B4/PT1=B3/PX1=B2/PT0=B1/PX0=B0）、`IPH=B7H`（PSH=B4…）；
/// `IP2=B5H`（PS2=B0）、`IP2H=B6H`（PS2H=B0）；`IP3=DFH`（PS3=B0、PS4=B1）、
/// `IP3H=EEH`（PS3H=B0、PS4H=B1）—— §12.4 表 印刷 p.375。复位 `x000,0000`/`xxxx,x000`。
pub const IPH: u8 = 0xB7;
/// `IP2 = B5H`：中断优先级控制寄存器 2（PS2=B0，§12.4 p.375）。
pub const IP2: u8 = 0xB5;
/// `IP2H = B6H`：高中断优先级控制寄存器 2（PS2H=B0，§12.4 p.375）。
pub const IP2H: u8 = 0xB6;
/// `IP3 = DFH`：中断优先级控制寄存器 3（PS3=B0/PS4=B1，§12.4 p.375）。
pub const IP3: u8 = 0xDF;
/// `IP3H = EEH`：高中断优先级控制寄存器 3（PS3H=B0/PS4H=B1，§12.4 p.375）。
pub const IP3H: u8 = 0xEE;
