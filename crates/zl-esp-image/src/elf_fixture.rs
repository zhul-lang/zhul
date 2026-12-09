//! 测试夹具：手工拼一个最小的 ELF32（带程序头）。**本文件是 `zl-link` 同名夹具的副本**，
//! 因为 `pack_esp_app_image` 在 Step 3 搬到了本 crate，而夹具本身留在 `zl-link` 的
//! `#[cfg(test)]` 里（跨 crate 的测试夹具要么开 feature、要么复制 —— 这里选复制，
//! 避免为了测试往 `zl-link` 的公开 API 上加门）。
//!
//! **为什么需要它**：`elf_to_bin` 与 `pack_esp_app_image` 的输入是"链接产物的形状"
//! （程序头里的 `p_paddr` 才是 LMA）。手工拼的夹具能精确构造边界（LMA 在 RAM、
//! 段长不是 4 的倍数、空文件），而真产物构造不出这些。真产物那一半在
//! `crates/zl/tests/esp_image.rs` 里（端到端构建 + 与 esptool 对照）。
//!
//! **它不能替代真产物**：本页的夹具自己也可能写错（那种"照着实现手写的夹具"曾经
//! 把 `zl svd` 的六个缺陷全部背书过，见 docs/15 S17）—— 所以凡是用它的测试，
//! 都要先断言夹具本身符合预期形状（例如 `LMA ≠ VMA`），而不是直接信它。

/// 拼一个 ET_EXEC 的 ELF32（EM_ARM = 40），段表与程序头一一对应。
///
/// `segs` 是 `(LMA, 数据)`：VMA 取与 LMA 相同的值（本夹具不构造"VMA 在 RAM"的段，
/// 那种形状由 `lib.rs` 里的 `elf_fixture` 负责）。空表时只产出头部（用于"没有可装载段"
/// 这类边界）。
pub(crate) fn elf_with_segments(segs: &[(u32, Vec<u8>)], entry: u32) -> Vec<u8> {
    let phnum = segs.len();
    let shnum = segs.len() + 1; // 段表项 + .shstrtab
    let ph_off = 52usize;
    let sh_off = ph_off + phnum * 32;
    let blob_off = sh_off + shnum * 40;
    let blob_len: usize = segs.iter().map(|(_, d)| d.len()).sum();
    let shstr = b"\0.shstrtab\0";
    let strtab_off = blob_off + blob_len;

    let mut e = vec![0u8; 52];
    e[0..4].copy_from_slice(b"\x7fELF");
    e[4] = 1; // ELF32
    e[5] = 1; // little endian
    e[16] = 2; // ET_EXEC
    e[18] = 40; // EM_ARM
    e[24..28].copy_from_slice(&entry.to_le_bytes());
    e[28..32].copy_from_slice(&(ph_off as u32).to_le_bytes());
    e[32..36].copy_from_slice(&(sh_off as u32).to_le_bytes());
    e[42..44].copy_from_slice(&32u16.to_le_bytes());
    e[44..46].copy_from_slice(&(phnum as u16).to_le_bytes());
    e[46..48].copy_from_slice(&40u16.to_le_bytes());
    e[48..50].copy_from_slice(&(shnum as u16).to_le_bytes());
    e[50..52].copy_from_slice(&(phnum as u16).to_le_bytes()); // shstrndx = 最后一个

    let mut ph = vec![0u8; phnum * 32];
    let mut sh = vec![0u8; shnum * 40];
    let mut cur = blob_off;
    for (i, (addr, data)) in segs.iter().enumerate() {
        let b = i * 32;
        ph[b..b + 4].copy_from_slice(&1u32.to_le_bytes()); // PT_LOAD
        ph[b + 4..b + 8].copy_from_slice(&(cur as u32).to_le_bytes());
        ph[b + 8..b + 12].copy_from_slice(&addr.to_le_bytes()); // vaddr
        ph[b + 12..b + 16].copy_from_slice(&addr.to_le_bytes()); // paddr = LMA
        ph[b + 16..b + 20].copy_from_slice(&(data.len() as u32).to_le_bytes());
        ph[b + 20..b + 24].copy_from_slice(&(data.len() as u32).to_le_bytes());
        ph[b + 24..b + 28].copy_from_slice(&6u32.to_le_bytes()); // RW
        let s = i * 40;
        sh[s + 4..s + 8].copy_from_slice(&1u32.to_le_bytes()); // PROGBITS
        sh[s + 8..s + 12].copy_from_slice(&0x2u32.to_le_bytes()); // ALLOC
        sh[s + 12..s + 16].copy_from_slice(&addr.to_le_bytes());
        sh[s + 16..s + 20].copy_from_slice(&(cur as u32).to_le_bytes());
        sh[s + 20..s + 24].copy_from_slice(&(data.len() as u32).to_le_bytes());
        cur += data.len();
    }
    let s = phnum * 40;
    sh[s + 4..s + 8].copy_from_slice(&3u32.to_le_bytes()); // STRTAB
    sh[s + 16..s + 20].copy_from_slice(&(strtab_off as u32).to_le_bytes());
    sh[s + 20..s + 24].copy_from_slice(&(shstr.len() as u32).to_le_bytes());

    e.extend_from_slice(&ph);
    e.extend_from_slice(&sh);
    for (_, d) in segs {
        e.extend_from_slice(d);
    }
    e.extend_from_slice(shstr);
    e
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 夹具本身要符合预期形状：程序头可被解析、LMA / filesz 与输入一致。
    #[test]
    fn fixture_round_trips_through_the_parser() {
        let elf = elf_with_segments(&[(0x4200_0000, vec![1, 2, 3, 4])], 0x4200_0000);
        let segs = zl_link::parse_program_headers(&elf);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].lma, 0x4200_0000);
        assert_eq!(segs[0].filesz, 4);
        assert_eq!(zl_link::entry_point(&elf), Some(0x4200_0000));
        let o = zl_link::parse_elf(&elf).expect("解析");
        assert_eq!(o.sections.len(), 2);
    }
}
