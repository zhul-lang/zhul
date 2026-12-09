//! **自研 SWD（Serial Wire Debug）协议层** —— 位时序编码 ＋ DP/AP 请求/应答。
//!
//! 这一层**只产出 / 吃进 bit 序列**（`Vec<bool>`），**不碰 GPIO**：真引脚那一层在
//! `docs/23` D3 的 M1 后半（要逻辑分析仪验位时序）。这样协议部分可以**离线自证**，
//! 仪器一到只剩"把 bit 打到引脚上"。
//!
//! ## 事实出处（PDF 已入库：`packages/probe/zhul/dap/vendor/`，SHA-256 见该目录 SOURCE.md）
//! * **ADIv5（IHI0031）**：SWD 请求 = 8 bit（`Start(1) | APnDP | RnW | A[2:3] | Parity | Stop(0) | Park(1)`），
//!   read 的**响应** = 3 bit（`OK/WAIT/FAULT` + parity）＋ 32 bit 数据 ＋ 1 bit parity；
//!   **line reset = 连续 ≥50 个 SWCLK 高**；JTAG→SWD 切换序列 = `0xE79E`（16 bit）。
//! * **Armv7-M ARM（DDI0403E）**：`DHCSR(0xE000EDF0)` / `DCRSR` / `DCRDR` / `DEMCR`，FPB v1 断点。
//!
//! ## 这一层**不是**什么
//! * 不做 USB/SWD 适配器（那是 `zhul/dap` / `zhul/stlink` 走的外部工具）；
//! * 不做 GPIO 时序（`docs/23` D3-M1 后半）；
//! * 不做 FPB 断点的策略（M5）。

#![forbid(unsafe_code)]

/// SWD 的一个 bit。
pub type Bit = bool;

/// 一位的**奇偶校验**口径（ADIv5 §5.4.4）：请求里覆盖 `APnDP`/`RnW`/`A[2:3]`；
/// read 响应里覆盖 32 bit 数据。**偶校验**（1 的个数为偶数时 parity=0）。
pub fn even_parity(bits: &[Bit]) -> Bit {
    bits.iter().filter(|b| **b).count() % 2 == 1
}

/// `line reset`：**连续 ≥50 个 SWCLK 高**（ADIv5 §5.4.2）。返回 56 个 `true`（留余量）。
pub fn line_reset() -> Vec<Bit> {
    vec![true; 56]
}

/// `JTAG → SWD` 切换序列（ADIv5 §5.4.3）：在 **line reset 之后**直接送出 `0xE79E`（LSB first）。
pub fn jtag_to_swd() -> Vec<Bit> {
    (0..16).map(|i| 0xE79Eu16 & (1 << i) != 0).collect()
}

/// SWD 请求的 8 个 bit（ADIv5 §5.4.4）。
///
/// 位序（先发低位）：`Start(1) | APnDP | RnW | A[2] | A[3] | Parity | Stop(0) | Park(1)`。
pub fn request_bits(apndp: bool, read: bool, addr: u8) -> Vec<Bit> {
    // A[2:3] 取【寄存器地址的 bit2 与 bit3】（ADIv5 §5.4.4 的请求格式）
    let a = [(addr >> 2) & 1 != 0, (addr >> 3) & 1 != 0];
    let check = even_parity(&[apndp, read, a[0], a[1]]);
    vec![
        true,  // Start = 1
        apndp, // 0 = DP, 1 = AP
        read,  // 1 = read (DP->host)
        a[0],  // A[2]
        a[1],  // A[3]
        check, // Parity
        false, // Stop = 0
        true,  // Park = 1
    ]
}

/// 读 DP 寄存器（`addr` 是 0x0/0x4/0x8/0xC 这一档）。
pub fn read_dp(addr: u8) -> Vec<Bit> {
    request_bits(false, true, addr)
}

/// 写 DP 寄存器。
pub fn write_dp(addr: u8) -> Vec<Bit> {
    request_bits(false, false, addr)
}

/// 读 AP 寄存器。
pub fn read_ap(addr: u8) -> Vec<Bit> {
    request_bits(true, true, addr)
}

/// 写 AP 寄存器。
pub fn write_ap(addr: u8) -> Vec<Bit> {
    request_bits(true, false, addr)
}

/// 32 bit 数据 + parity（LSB first）。**写**请求带着它；**读**响应带着它。
pub fn data_bits(value: u32) -> Vec<Bit> {
    let mut v: Vec<Bit> = (0..32).map(|i| value & (1 << i) != 0).collect();
    v.push(even_parity(&v));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 位序列拼成可读串（`1`/`0`），便于对着手册时序图核。
    fn s(bits: &[Bit]) -> String {
        bits.iter().map(|b| if *b { '1' } else { '0' }).collect()
    }

    #[test]
    fn line_reset_is_at_least_50_high() {
        let b = line_reset();
        assert!(
            b.len() >= 50,
            "line reset 要 ≥50 个高电平，实得 {}",
            b.len()
        );
        assert!(b.iter().all(|x| *x));
    }

    #[test]
    fn jtag_to_swd_is_e79e_lsb_first() {
        // 0xE79E = 1110 0111 1001 1110，LSB first ⇒ 0111 1001 1110 0111
        let b = jtag_to_swd();
        assert_eq!(b.len(), 16);
        assert_eq!(s(&b), "0111100111100111");
    }

    #[test]
    fn read_dpidr_request_bits() {
        // 读 DPIDR：APnDP=0, RnW=1, A[2:3]=00 ⇒ Start=1,0,1,0,0,parity,0,1
        // parity(0,1,0,0)：1 的个数 1 ⇒ 奇 ⇒ parity 要 1 才成偶数 ⇒ parity=1
        assert_eq!(s(&read_dp(0x0)), "10100101");
    }

    #[test]
    fn read_dp_ctrl_stat_request_bits() {
        // 读 CTRL/STAT(0x4)：地址 bit2=1,bit3=0 ⇒ A=[1,0]
        // 请求位：1,0,1,1,0 ⇒ parity 覆盖 [0,1,1,0]（2 个 1 ⇒ 偶数 ⇒ parity=0）
        assert_eq!(s(&read_dp(0x4)), "10110001");
    }

    #[test]
    fn write_dp_select_request_bits() {
        // 写 SELECT(0x8)：地址 bit2=0,bit3=1 ⇒ A=[0,1]
        // 请求位：1,0,0,0,1 ⇒ parity 覆盖 [0,0,0,1]（1 个 1 ⇒ 奇数 ⇒ parity=1）
        assert_eq!(s(&write_dp(0x8)), "10001101");
    }

    #[test]
    fn read_ap_idr_request_bits() {
        // 读 AP IDR(0xFC)：地址 bit2=1,bit3=1 ⇒ A=[1,1]
        // 请求位：1,1,1,1,1 ⇒ parity 覆盖 [1,1,1,1]（4 个 1 ⇒ 偶数 ⇒ parity=0）
        assert_eq!(s(&read_ap(0xFC)), "11111001");
    }

    #[test]
    fn request_always_has_start_1_stop_0_park_1() {
        for apndp in [false, true] {
            for read in [false, true] {
                for addr in [0u8, 4, 8, 0xC, 0x10, 0x18, 0xFC] {
                    let b = request_bits(apndp, read, addr);
                    assert_eq!(b.len(), 8);
                    assert!(b[0], "Start 必须 1");
                    assert!(!b[6], "Stop 必须 0");
                    assert!(b[7], "Park 必须 1");
                    assert_eq!(b[1], apndp);
                    assert_eq!(b[2], read);
                }
            }
        }
    }

    #[test]
    fn request_parity_is_even() {
        for apndp in [false, true] {
            for read in [false, true] {
                for addr in [0u8, 4, 8, 0xC, 0x10, 0x18] {
                    let b = request_bits(apndp, read, addr);
                    let ones = b[1..=5].iter().filter(|x| **x).count();
                    assert_eq!(ones % 2, 0, "请求的 bit1..bit5 必须偶数个 1（{addr:#x}）");
                }
            }
        }
    }

    #[test]
    fn data_bits_32_plus_parity() {
        let b = data_bits(0x0000_0001);
        assert_eq!(b.len(), 33);
        assert!(b[0], "LSB first：value=1 ⇒ 第一个 bit 是 1");
        assert!(b[32], "value=1（1 个 1）⇒ parity 必须 1 才凑偶数");
    }

    #[test]
    fn data_bits_zero_has_even_parity_zero() {
        let b = data_bits(0);
        assert_eq!(b.len(), 33);
        assert!(!b[32], "全 0 ⇒ 偶数个 1 ⇒ parity=0");
    }

    #[test]
    fn dpidr_value_parses() {
        // DPIDR 的典型值（ADIv5：dpversion=1 ⇒ bit0=1；DESIGNER 在 bit1..11 = 0x23B=Arm）
        let v: u32 = (0x23B << 1) | 1;
        let b = data_bits(v);
        let back: u32 = (0..32).filter(|i| b[*i]).fold(0u32, |a, i| a | (1 << i));
        assert_eq!(back, v);
    }
}

// ───────────────────────────── 引脚抽象 ＋ 事务 ─────────────────────────────

/// SWD 需要的**引脚能力**（只有 4 件事）。
///
/// 具体实现由各芯片包/示例提供（GD32VF103 版是 bit-bang；将来 ESP32-S3 版可以走 RMT）。
/// 这一层**故意做得很窄**：能离线用 `MockPins` 把整个事务跑通并断言 bit 序列 ✓。
pub trait SwdPins {
    /// 把 SWCLK 拉到 `high`。
    fn swclk(&mut self, high: bool);
    /// 把 SWDIO 设为**输出**并驱动到 `high`（主机 → 目标）。
    fn swdio_out(&mut self, high: bool);
    /// 把 SWDIO 设为**输入**（目标 → 主机，用于 turnaround 之后）。
    fn swdio_in(&mut self);
    /// 读 SWDIO 当前电平（输入态下有效）。
    fn read_swdio(&mut self) -> bool;
    /// 半个时钟周期的延时（实现方自己决定忙等/延时器）。
    fn delay_half_clock(&mut self);
}

/// 一次 SWD 事务的结果（`ACK` 三态，ADIv5 §5.4.5）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ack {
    /// `001` —— OK
    Ok,
    /// `010` —— WAIT（重试）
    Wait,
    /// `100` —— FAULT（需要读 CTRL/STAT）
    Fault,
}

impl Ack {
    /// 从 3 个 bit（先收到低位）解出 ACK。
    pub fn from_bits(b: &[Bit]) -> Option<Ack> {
        if b.len() < 3 {
            return None;
        }
        match (b[0], b[1], b[2]) {
            (true, false, false) => Some(Ack::Ok),
            (false, true, false) => Some(Ack::Wait),
            (false, false, true) => Some(Ack::Fault),
            _ => None,
        }
    }
}

/// 把一串 bit 一个时钟一个地打到 SWDIO 上（MSB 由调用方决定顺序，本函数不改顺序）。
fn shift_out<P: SwdPins>(pins: &mut P, bits: &[Bit]) {
    for b in bits {
        pins.swdio_out(*b);
        pins.delay_half_clock();
        pins.swclk(true);
        pins.delay_half_clock();
        pins.swclk(false);
    }
}

/// 一个时钟一个地读 SWDIO（用于读 ACK 与数据）。
fn shift_in<P: SwdPins>(pins: &mut P, n: usize) -> Vec<Bit> {
    let mut out = Vec::with_capacity(n);
    pins.swdio_in();
    for _ in 0..n {
        pins.delay_half_clock();
        pins.swclk(true);
        pins.delay_half_clock();
        out.push(pins.read_swdio());
        pins.swclk(false);
    }
    out
}

/// 做一次 **line reset**（ADIv5 §5.4.2）。
pub fn do_line_reset<P: SwdPins>(pins: &mut P) {
    pins.swdio_out(true);
    for _ in 0..56 {
        pins.delay_half_clock();
        pins.swclk(true);
        pins.delay_half_clock();
        pins.swclk(false);
    }
}

/// **读 DPIDR**（M1 的判据）。返回 `(dpidr, ack)`。
///
/// 流程（照 ADIv5）：
/// `line reset` → 请求 8 bit → **1 个 turnaround**（SWDIO 转输入）→ 读 ACK 3 bit
/// → **1 个 turnaround**（转输出）→ 若是 OK：读 32 bit 数据 ＋ 1 bit parity。
pub fn read_dpidr<P: SwdPins>(pins: &mut P) -> (Option<u32>, Ack) {
    do_line_reset(pins);
    shift_out(pins, &read_dp(0x0));
    // 请求之后 SWDIO 要空一个时钟给目标驱动（turnaround）
    pins.swdio_in();
    pins.delay_half_clock();
    pins.swclk(true);
    pins.delay_half_clock();
    pins.swclk(false);
    let ack_bits = shift_in(pins, 3);
    let ack = Ack::from_bits(&ack_bits).unwrap_or(Ack::Fault);
    if ack != Ack::Ok {
        return (None, ack);
    }
    // 数据阶段前面还有 1 个 turnaround（目标已在上一个时钟后交出总线）
    pins.swdio_in();
    pins.delay_half_clock();
    pins.swclk(true);
    pins.delay_half_clock();
    pins.swclk(false);
    let data = shift_in(pins, 32);
    let parity = shift_in(pins, 1);
    if parity.is_empty() {
        return (None, ack);
    }
    let mut v: u32 = 0;
    for (i, b) in data.iter().enumerate() {
        if *b {
            v |= 1 << i;
        }
    }
    (Some(v), ack)
}

/// 供离线测试用的**假引脚**：记录每一次 SWCLK/SWDIO 的驱动，并可注入读回 bit。
#[cfg(test)]
pub struct MockPins {
    pub swclk_log: Vec<bool>,
    pub swdio_out_log: Vec<bool>,
    pub swdio_is_input: bool,
    pub read_queue: std::collections::VecDeque<bool>,
}

#[cfg(test)]
impl MockPins {
    pub fn new() -> Self {
        MockPins {
            swclk_log: Vec::new(),
            swdio_out_log: Vec::new(),
            swdio_is_input: false,
            read_queue: std::collections::VecDeque::new(),
        }
    }
    /// 预置"目标会回给我们的 bit"（ACK + 数据 + parity）。
    pub fn feed(&mut self, bits: &[Bit]) {
        self.read_queue.extend(bits.iter().copied());
    }
}

#[cfg(test)]
impl Default for MockPins {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
impl SwdPins for MockPins {
    fn swclk(&mut self, high: bool) {
        self.swclk_log.push(high);
    }
    fn swdio_out(&mut self, high: bool) {
        self.swdio_is_input = false;
        self.swdio_out_log.push(high);
    }
    fn swdio_in(&mut self) {
        self.swdio_is_input = true;
    }
    fn read_swdio(&mut self) -> bool {
        self.read_queue.pop_front().unwrap_or(true)
    }
    fn delay_half_clock(&mut self) {}
}

#[cfg(test)]
mod txn_tests {
    use super::*;

    #[test]
    fn ack_decoding() {
        assert_eq!(Ack::from_bits(&[true, false, false]), Some(Ack::Ok));
        assert_eq!(Ack::from_bits(&[false, true, false]), Some(Ack::Wait));
        assert_eq!(Ack::from_bits(&[false, false, true]), Some(Ack::Fault));
        assert_eq!(Ack::from_bits(&[true, true, true]), None);
    }

    #[test]
    fn line_reset_drives_56_high_clocks() {
        let mut p = MockPins::new();
        do_line_reset(&mut p);
        // 56 个 full clock = 56 次 clk(true) + 56 次 clk(false)
        assert_eq!(p.swclk_log.iter().filter(|b| **b).count(), 56);
        assert_eq!(p.swclk_log.len(), 112);
        assert!(
            p.swdio_out_log.iter().all(|b| *b),
            "line reset 期间 SWDIO 必须是高"
        );
    }

    #[test]
    fn read_dpidr_sends_the_8bit_request_first() {
        let mut p = MockPins::new();
        // 目标回：ACK=001(OK) + DPIDR + parity（这里只关心请求，先喂够 bit）
        p.feed(&[true, false, false]);
        p.feed(&data_bits(0x2BA0_0001));
        let (v, ack) = read_dpidr(&mut p);
        assert_eq!(ack, Ack::Ok);
        assert_eq!(v, Some(0x2BA0_0001));
        // line reset 只驱动一次 SWDIO=true（不是每位一次），随后才是请求的 8 bit
        let req: Vec<bool> = p.swdio_out_log.iter().skip(1).take(8).copied().collect();
        assert_eq!(
            req.iter()
                .map(|b| if *b { '1' } else { '0' })
                .collect::<String>(),
            "10100101"
        );
    }

    #[test]
    fn read_dpidr_returns_none_on_wait_ack() {
        let mut p = MockPins::new();
        p.feed(&[false, true, false]); // WAIT
        let (v, ack) = read_dpidr(&mut p);
        assert_eq!(ack, Ack::Wait);
        assert_eq!(v, None);
    }
}
