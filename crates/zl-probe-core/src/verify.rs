//! **读回逐字节比对**：`verify` 能力的唯一判据。
//!
//! 为什么单独一个模块：两个后端（`zl-probe` 的 USB/SWD 原生后端与
//! [`crate::serial_bootloader`] 的串口引导、以及 `zl-esp-rom` / `zl-wch-isp`）都要回答同一个问题 ——
//! "设备里的字节与我手里的产物**逐字节**相同吗？第一处不同在哪？"。
//! 结论必须由本仓库自己算，而不是"库说通过了"；两处各写一遍必然漂移（S1 的教训）。

/// 比对（读回来的 vs 产物里的）：返回（不一致字节数, 首个不一致的（地址, 期望, 实际））。
///
/// 语义（每条都有断言，见本模块测试）：
///
/// * 一致 ⇒ `(0, None)`；
/// * 不一致 ⇒ 数量累加，`first` 取**地址最小**的那一处；
/// * 读回**短了** ⇒ 缺的字节按不一致算（**不许**静默当通过）。
pub fn compare_readback(
    want: &[(u64, Vec<u8>)],
    got: &[(u64, Vec<u8>)],
) -> (usize, Option<(u64, u8, u8)>) {
    let mut mismatches = 0usize;
    let mut first_bad: Option<(u64, u8, u8)> = None;
    for (i, (addr, w)) in want.iter().enumerate() {
        let empty: &[u8] = &[];
        let g = got.get(i).map(|(_, d)| d.as_slice()).unwrap_or(empty);
        for (j, wb) in w.iter().enumerate() {
            let gb = g.get(j).copied();
            if gb != Some(*wb) {
                mismatches += 1;
                if first_bad.is_none() {
                    first_bad = Some((*addr + j as u64, *wb, gb.unwrap_or(0)));
                }
            }
        }
    }
    (mismatches, first_bad)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **逐字节比对**：一致时 0 处；不一致时报数量与**首个**（地址最小的那个）的地址与两个字节。
    #[test]
    fn readback_comparison_counts_and_locates_mismatches() {
        let want = vec![
            (0x0800_0000u64, vec![0x11, 0x22, 0x33]),
            (0x0800_0100u64, vec![0xAA, 0xBB]),
        ];
        assert_eq!(
            compare_readback(&want, &want.clone()),
            (0, None),
            "完全一致时不许报不一致"
        );
        let mut one = want.clone();
        one[1].1[1] = 0x00;
        assert_eq!(
            compare_readback(&want, &one),
            (1, Some((0x0800_0101, 0xBB, 0x00))),
            "要给出**地址**与期望/实际两个字节"
        );
        let mut two = want.clone();
        two[0].1[0] = 0xFF;
        two[1].1[1] = 0x00;
        assert_eq!(
            compare_readback(&want, &two),
            (2, Some((0x0800_0000, 0x11, 0xFF))),
            "多处不一致：数量累加，首个取地址最小的"
        );
        // 读回短了：缺的字节算不一致（不许静默当通过）
        let short = vec![(0x0800_0000u64, vec![0x11, 0x22])];
        let (n, first) = compare_readback(&[(0x0800_0000u64, vec![0x11, 0x22, 0x33])], &short);
        assert_eq!(n, 1, "少了 1 个字节就是 1 处不一致");
        assert_eq!(first, Some((0x0800_0002, 0x33, 0x00)));
    }
}
