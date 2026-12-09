//! `zl-rp-boot` —— **RP2040 / RP2350 引导 ROM 的契约**（算法在代码里，数值在包里）。
//!
//! 为什么单独一个 crate（Step 3 的第 3 步，见 `docs/15` §S56）：下面这三样是**引导 ROM
//! 定死的事实**，与"运行时该给哪些文件 / 链接脚本怎么拼"无关，而 `zl-rt` 是运行时 crate
//! （`RuntimeFiles` / 时钟 / SysTick / 链接脚本）。搬走之后 `zl-rt` 只剩**通用**的链接脚本
//! 生成与运行时选择；RP 的引导契约在这里。
//!
//! * [`inject_image_def`]：RP2350 要求镜像前 4 KiB 内有一个 `IMAGE_DEF` 块（数据手册
//!   §5.9.5.1）—— 把芯片包给的那 20 字节**紧跟向量表**写进链接脚本；
//! * [`fixup_flash_image`]：把链接产物变成引导 ROM 认得的 Flash 镜像（填二级引导、
//!   核它的 SHA-256 与引导 ROM 口径校验和、查 `IMAGE_DEF` 在不在窗口内）；
//! * [`FlashImageRules`]：这些规则的**数值**（`stage2_offset` / `stage2_len` /
//!   `stage2_checksum` / `image_def` / `image_def_window`）—— 全部来自芯片包的
//!   `[boot.rp]`，本 crate 里**没有一个是写死的**（Step 1 已配置化，见 `docs/15` §S54）；
//! * [`bootrom_checksum`]：引导 ROM 固化的镜像校验和（逐字照 pico-sdk `pad_checksum`）。
//!
//! **不做**：不产出二级引导本身（那是 pico-sdk 的产物，见 `spec/packages.md` §4.5），
//! 只校验 / 填 / 查。真板一律未验证（本机没有板子）。
//!
//! 规范：[`spec/packages.md`](../../../spec/packages.md) §4.5。

/// `IMAGE_DEF` 块在链接脚本里的落点：**紧跟在向量表之后**。
///
/// RP2350 数据手册 §5.9.5 只要求它"在镜像的前 4 KiB 内"，而向量表必须按 Cortex-M 约定
/// 留在偏移 0（引导 ROM 从那里取 SP 与复位入口）。
///
/// **修前的位置是"`.text`/`.bss` 之后、`/DISCARD/` 之前"** —— 小程序看不出来（镜像 < 4 KiB，
/// 它在 0x60C 附近），一旦镜像超过 4 KiB（本批的 bme280+w25q64 工程是 11.9 KB），
/// `.zl_image_def` 就被推到 **0x2EB4**，引导 ROM 扫不到 ⇒ **编得过、烧上去不动**。
/// 现在紧跟向量表（`.isr_vector` 只有 68 字节）⇒ 恒在偏移 0x44 附近，与镜像大小无关。
/// 构建侧仍按镜像里的实际位置校验"在不在前 N 字节内"（不在就点名报错），两道都在。
///
/// `bytes` 是**块的内容**（来自芯片包的 `[boot.rp] image_def`）：本 crate 不认识它的语义。
pub fn inject_image_def(script: &str, bytes: &[u8]) -> String {
    // 锚点 = Arm 的向量表段（`image_def` 只在 Arm 目标上开），插在它**后面**
    const ANCHOR: &str = "  .isr_vector : {\n    KEEP(*(.isr_vector))\n  } > FLASH\n\n";
    debug_assert!(
        script.contains(ANCHOR),
        "链接脚本模板变了：找不到 .isr_vector 段"
    );
    // 字节**直接由链接脚本写出去**（不是"某个 .o 里的一个段，等着没人引用的段被 --gc-sections
    // 收走"）：`BYTE()` 生成的数据一定在镜像里，位置也一定在我们算得出的地方。
    // 注意 lld 的语法：**一条 BYTE() 一个字节**（逗号分隔的列表会被拒绝）。
    let bytes = bytes
        .iter()
        .map(|b| format!("    BYTE(0x{b:02X})\n"))
        .collect::<String>();
    script.replacen(
        ANCHOR,
        &format!(
            "{ANCHOR}  /* 引导 ROM 要求镜像前若干字节内有一个 IMAGE_DEF 块（RP2350 数据手册 §5.9.5.1 的\n\
             \x20    20 字节最小 Arm 块）。字节来自芯片包的 `[boot.rp] image_def`；\n\
             \x20    它**紧跟向量表**，因此与镜像大小无关地落在窗口内。 */\n  \
             .zl_image_def : {{\n{bytes}  }} > FLASH\n\n"
        ),
        1,
    )
}
/// 把**链接产物**变成引导 ROM 认得的 Flash 镜像：填二级引导、查 `IMAGE_DEF`。
///
/// 为什么要这一步（两个真实的"编得过、上板起不来"）：① RP2040 引导 ROM 把 Flash 偏移 0 的
/// 256 字节读进 SRAM 执行，向量表在 `+0x100` —— 我们把向量表放在偏移 0 就等于把栈顶当指令；
/// ② RP2350 引导 ROM 要求前 4 KiB 内有合法的 `IMAGE_DEF`，没有就掉回 BOOTSEL。
///
/// `flash_origin` 是镜像在 Flash 里的基址（芯片事实，来自芯片包的 `[flash] origin`）。
/// `rules` 是**引导 ROM 的数值契约**（全部来自芯片包 `[boot.rp]` + `[chip.boot]`）：
/// 见 [`FlashImageRules`]。`blob` 是二级引导（`rules.stage2_len` 字节，已核对过 SHA-256）；
/// `sha256` 非空时**再核一次**（改了 blob 就该报错，而不是烧一个没验过的二级引导进去）；
/// `rules.image_def` 非空时镜像里必须已经含那段块（链接脚本给了槽位），否则点名报错。
///
/// 返回值是给人看的报告行；出错返回 `Err(消息)`。**任何一项不满足都报错，绝不静默放过**。
pub fn fixup_flash_image(
    bin: &mut [u8],
    flash_origin: u32,
    blob: Option<&[u8]>,
    sha256: Option<&str>,
    rules: &FlashImageRules,
) -> Result<String, String> {
    let mut notes: Vec<String> = Vec::new();
    if let Some(blob) = blob {
        let len = rules.stage2_len;
        if blob.len() != len {
            return Err(format!(
                "二级引导 blob 必须是 {len} 字节（引导 ROM 只读偏移 {} 的前 {} 字节），实际 {} 字节",
                rules.stage2_offset,
                len,
                blob.len()
            ));
        }
        if let Some(want) = sha256 {
            let got = sha256_hex(blob);
            if got != want.to_ascii_lowercase() {
                return Err(format!(
                    "二级引导 blob 的 SHA-256 与包里记的对不上：包里 {want}，文件 {got}\
                     （blob 是硬件事实，对不上不许烧）"
                ));
            }
        }
        if rules.stage2_checksum {
            // 引导 ROM 口径的校验和：它固化在硅里，错了镜像起不来。
            // `checksum_kind` 由芯片包的 `[boot.rp] checksum` 声明（不认识的名字在包解析时就被拒）。
            verify_stage2_checksum(blob, len)?;
        }
        if bin.len() < len {
            return Err(format!(
                "链接产物只有 {} 字节，放不下 {} 字节的二级引导",
                bin.len(),
                len
            ));
        }
        bin[..len].copy_from_slice(blob);
        notes.push(format!(
            "二级引导：镜像 0x{:08X}..0x{:08X}（{} 字节）；向量表在 0x{:08X}",
            flash_origin,
            flash_origin + len as u32,
            len,
            flash_origin + len as u32
        ));
    }
    if let Some(def) = rules.image_def.as_deref() {
        match find_image_def(bin, def, rules.image_def_window) {
            Some(off) => notes.push(format!(
                "IMAGE_DEF：镜像偏移 0x{off:X}（0x{:08X}，前 {} KiB 内 ✓）",
                flash_origin + off as u32,
                rules.image_def_window / 1024
            )),
            None => {
                return Err(format!(
                    "镜像里找不到 IMAGE_DEF 块（引导 ROM 要求它落在镜像前 {} 字节内，\
                     否则会掉回 BOOTSEL）：说明链接脚本没用 `.zl_image_def` 段，\
                     或那段被 --gc-sections 回收了",
                    rules.image_def_window
                ));
            }
        }
    }
    Ok(notes.join("｜"))
}

/// **引导镜像的收尾规则**（数值全部来自芯片包；内核只按数干话）。
///
/// 为什么是入参而不是常量：`boot2` 多长、向量表在哪、`IMAGE_DEF` 里那 20 字节是什么、
/// 校验算法用哪个 —— 都是**每颗芯片**的引导 ROM 事实（`packages/chip/raspberrypi/*/chip.toml`
/// 的 `[boot.rp]`）。以前这些写死在 `zl-rt` 里，换芯片就得改内核。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FlashImageRules {
    /// 二级引导在镜像里的偏移（RP2040 = 0）。
    pub stage2_offset: u32,
    /// 二级引导的字节数（0 = 这颗芯片不需要二级引导）。
    pub stage2_len: usize,
    /// 二级引导末 4 字节要不要按**引导 ROM 口径**复核（算法见 [`bootrom_checksum`]）。
    pub stage2_checksum: bool,
    /// `IMAGE_DEF` 块的字节内容（`None` = 这颗芯片不要求 IMAGE_DEF）。
    pub image_def: Option<Vec<u8>>,
    /// `IMAGE_DEF` 必须落在镜像的前这么多字节内。
    pub image_def_window: usize,
}

/// 在镜像里找 `IMAGE_DEF` 块，返回它的偏移（**按字节逐项核对**，不是只找魔数）。
///
/// `def` 是芯片包给的块内容（RP2350 = 数据手册 §5.9.5.1 Table 503 的 20 字节：
/// 块首魔数 `0xffffded3`、`IMAGE_TYPE` 项、末项 `LAST`、自环的相对偏移 0、
/// 块尾魔数 `0xab123579`）；整体必须落在前 `window` 字节内。
pub fn find_image_def(bin: &[u8], def: &[u8], window: usize) -> Option<usize> {
    if def.is_empty() {
        return None;
    }
    // `limit` 是**最后一个可能的起点**（含）：起点最大 = limit - 块长。
    // 写成 `0..=last` 而不是 `0..last` —— 差这一格，正好贴在窗口末尾的块就找不到
    //（本仓库真踩过：IMAGE_DEF 落在镜像最后一格时被判"没有 IMAGE_DEF"）。
    let limit = bin.len().min(window);
    let last = limit.checked_sub(def.len())?;
    (0..=last)
        .step_by(4)
        .find(|&off| bin[off..].starts_with(def))
}

/// 复核二级引导末 4 字节的**引导 ROM 口径校验和**（算法见 [`bootrom_checksum`]）。
///
/// 为什么构建期要复核：这个校验和固化在硅里，错了镜像起不来（引导 ROM 直接拒绝）。
/// 以前它只在测试里核；现在由芯片包 `[boot.rp] checksum = "rp2040-pad-checksum"` 打开。
fn verify_stage2_checksum(blob: &[u8], len: usize) -> Result<(), String> {
    if len < 4 || blob.len() < 4 {
        return Err(format!(
            "二级引导声明了校验和，但长度只有 {} 字节（不够末 4 字节的校验和）",
            blob.len()
        ));
    }
    let body = &blob[..len - 4];
    let stored = u32::from_le_bytes([blob[len - 4], blob[len - 3], blob[len - 2], blob[len - 1]]);
    let got = bootrom_checksum(body, len);
    if got != stored {
        return Err(format!(
            "二级引导的校验和不符（末 4 字节是 0x{stored:08X}，按引导 ROM 口径独立复算是 0x{got:08X}）\
             —— 校验和固化在引导 ROM 里，对不上就起不来（blob 来路见芯片包的 `[boot.rp]`）"
        ));
    }
    Ok(())
}

/// 十六进制小写 SHA-256（自己实现，免得为一个校验和拉依赖）。
pub fn sha256_hex(data: &[u8]) -> String {
    let d = sha256(data);
    let mut s = String::with_capacity(64);
    for b in d {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// SHA-256（FIPS 180-4）。**为什么自己写**：包里记的是 blob 的校验和，构建期要核它；
/// 为这一个用途给 `zl-rt`（跑在目标上的运行时 crate）拉一个 hash 依赖不划算。
pub fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bitlen = (data.len() as u64) * 8;
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bitlen.to_be_bytes());
    for chunk in msg.chunks(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[i * 4],
                chunk[i * 4 + 1],
                chunk[i * 4 + 2],
                chunk[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (i, v) in [a, b, c, d, e, f, g, hh].iter().enumerate() {
            h[i] = h[i].wrapping_add(*v);
        }
    }
    let mut out = [0u8; 32];
    for (i, v) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
    }
    out
}

/// RP2040 引导 ROM 的镜像校验和（**逐字照 pico-sdk `boot_stage2/pad_checksum`**）。
///
/// `pad`（镜像总长，含末 4 字节校验和）来自芯片包的 `[boot.rp] boot2_len`
/// —— 以前它写死成 `256`，换一颗芯片就得改这里。算法本身是**代码**（不是数值）：
///
/// 算法（原文，`packages/probe/zhul/uf2/vendor/pico-sdk/rp2040/pad_checksum`）：
///
/// ```python
/// idata_padded = idata + bytes(pad - 4 - len(idata))          # 补零到 pad-4
/// checksum = bitrev(
///     (binascii.crc32(bytes(bitrev(b, 8) for b in idata_padded), seed ^ 0xffffffff) ^ 0xffffffff)
///     & 0xffffffff, 32)
/// ```
///
/// **必须照抄的是 `binascii.crc32` 的语义**：它的第二个参数是"再异或一个值"
///（`binascii.crc32(d, v) == crc32_raw(d, 0) ^ v`，`crc32_raw` 用**初值 0**），
/// 不是"CRC 寄存器的初值"。所以 `crc32(…, seed ^ 0xffffffff) ^ 0xffffffff` 这一段
/// 会**整体抵消**成 `crc32_raw(padded, 0)` —— 少看一层就会算成另一个数
///（本仓库真踩过：先用"初值 0xffffffff"实现，结果与 pico-sdk 不一致，被回归抓住）。
///
/// 于是 `seed = 0`（默认）时等价于：`bitrev(crc32_raw(padded, 0))`。
pub fn bootrom_checksum(body: &[u8], pad: usize) -> u32 {
    let mut padded = vec![0u8; pad.saturating_sub(4)];
    let n = body.len().min(pad.saturating_sub(4));
    padded[..n].copy_from_slice(&body[..n]);
    let flipped: Vec<u8> = padded.iter().map(|b| b.reverse_bits()).collect();
    // ① 逐字节位反转 ② crc32（初值 0）③ seed ^ 0xffffffff 再 ^ 0xffffffff = 抵消
    // （seed 恒为 0：本仓库不做校验和种子定制，`pico-sdk` 的默认也是 0）
    bitrev32(crc32(&flipped, 0))
}

/// 32 位位反转。
fn bitrev32(x: u32) -> u32 {
    x.reverse_bits()
}

/// 标准 CRC-32（IEEE，反射多项式 0xEDB88320，逐位实现，表在下面那个函数里生成）。
fn crc32(data: &[u8], init: u32) -> u32 {
    let mut crc = init;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SHA-256 的 NIST 向量（这段实现随 Step 3 搬过来了，向量是它没被搬坏的证据）。
    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    /// `IMAGE_DEF` 贴在窗口**最后一格**时必须找得到（这条曾经真踩过：差一格就判"没有"）。
    #[test]
    fn image_def_at_the_last_possible_start_is_found() {
        let def = [0x01u8, 0x02, 0x03, 0x04];
        let mut bin = vec![0xAAu8; 64];
        let at = 60; // 64 - 4：最后一个可能起点
        bin[at..at + def.len()].copy_from_slice(&def);
        assert_eq!(find_image_def(&bin, &def, 64), Some(at));
        // 窗口比它小 1 字节 ⇒ 合法的"不在窗口内"，返回 None（不猜）
        assert_eq!(find_image_def(&bin, &def, 63), None);
    }

    /// 链接脚本里 `IMAGE_DEF` 的槽位**紧跟向量表**（与镜像大小无关地落在窗口内）。
    #[test]
    fn image_def_section_follows_the_vector_table() {
        let script =
            "  .isr_vector : {\n    KEEP(*(.isr_vector))\n  } > FLASH\n\n  .text : {} > FLASH\n";
        let out = inject_image_def(script, &[0xD3, 0xDE, 0xFF, 0xFF]);
        let vectors = out.find(".isr_vector").expect("向量表段");
        let def = out.find(".zl_image_def").expect("IMAGE_DEF 段");
        let text = out.find("  .text :").expect("代码段");
        assert!(
            vectors < def && def < text,
            "IMAGE_DEF 必须夹在向量表与 .text 之间"
        );
        // 一条 BYTE() 一个字节（lld 的语法），字节值原样
        assert_eq!(out.matches("BYTE(0x").count(), 4);
        assert!(out.contains("BYTE(0xD3)") && out.contains("BYTE(0xFF)"));
    }
}
