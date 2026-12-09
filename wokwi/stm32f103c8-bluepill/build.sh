#!/usr/bin/env bash
# 生成 wokwi/stm32f103c8-bluepill/fw/（wokwi.toml 指向的那三个文件），
# 并当场核对镜像形状、写下 fw/PROVENANCE.txt（供 crates/zl/tests/wokwi_handoff.rs 钉住）。
#
# 用法（在仓库根或本目录都行）：
#   wokwi/stm32f103c8-bluepill/build.sh
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
src="examples/wokwi-bluepill/main.zl"
slug="thumbv7m-release-wokwi-bluepill-main"

cd "$root"
if [ ! -x ./target/debug/zl ]; then
  echo "== 先构建 zl（cargo build -p zl）"
  cargo build -p zl
fi

echo "== 1/3 真机档构建（真实命令，不是包装）"
./target/debug/zl build --release --target thumbv7m-none-eabi "$src"

echo "== 2/3 拷贝产物到 $here/fw/"
mkdir -p "$here/fw"
for f in app.elf app.bin app.hex app.sym app.map; do
  cp "target/zl-build/$slug/$f" "$here/fw/$f"
done

echo "== 3/3 本地核对（向量表 / ELF / HEX 往返）+ 写 PROVENANCE.txt"
python3 - "$here" "$src" <<'PY'
import hashlib
import pathlib
import struct
import sys

here = pathlib.Path(sys.argv[1])
src_rel = sys.argv[2]
root = here.parent.parent
src = (root / src_rel).read_text(encoding='utf-8')

fw = here / 'fw'
bin_b = (fw / 'app.bin').read_bytes()
elf = (fw / 'app.elf').read_bytes()
hex_t = (fw / 'app.hex').read_text(encoding='utf-8')

# ── 向量表（真芯片从上电那一刻读的就是这两个字）──
sp, reset = struct.unpack_from('<II', bin_b, 0)
assert sp == 0x20005000, '初始栈顶应是 RAM 末尾 0x20005000，实际 0x%08X' % sp
assert reset & 1 == 1, '复位入口必须是 Thumb 地址（bit0 = 1）'
assert 0x08000000 <= (reset & ~1) < 0x08010000, '复位入口应落在 64 KiB Flash 内'

# ── ELF：机器类型与入口必须与 app.bin 的向量表一致 ──
assert elf[:4] == b'\x7fELF', 'app.elf 不是 ELF'
machine = struct.unpack_from('<H', elf, 18)[0]
entry = struct.unpack_from('<I', elf, 24)[0]
assert machine == 40, 'STM32F103C8 是 Arm（e_machine 应为 40），实际 %d' % machine
assert entry == reset, 'ELF 入口 0x%08X 与向量表复位入口 0x%08X 不一致' % (entry, reset)

# ── Intel HEX 往返：读回来必须与 app.bin 逐字节相同、基址 = Flash 起始 ──
mem: dict[int, int] = {}
base = None
ext = 0
for line in hex_t.split():
    assert line[0] == ':', 'HEX 行不以冒号开头'
    raw = bytes.fromhex(line[1:])
    assert (sum(raw) & 0xFF) == 0, 'HEX 校验和不对：%s' % line
    n, off, typ = raw[0], int.from_bytes(raw[1:3], 'big'), raw[3]
    data = raw[4:4 + n]
    if typ == 0:
        addr = ext + off
        if base is None:
            base = addr
        for i, b in enumerate(data):
            mem[addr + i] = b
    elif typ == 4:
        ext = int.from_bytes(data, 'big') << 16
round_trip = bytes(mem[base + i] for i in range(len(mem)))
assert base == 0x08000000, 'HEX 基址应是 Flash 起始，实际 0x%08X' % base
assert round_trip == bin_b, 'HEX 读回来与 app.bin 不同（%d B vs %d B）' % (
    len(round_trip), len(bin_b))

import subprocess
ver = subprocess.run([str(root / 'target/debug/zl'), '--version'],
                     capture_output=True, text=True).stdout.strip()

prov = [
    '# 由 wokwi/stm32f103c8-bluepill/build.sh 生成 —— 勿手改。',
    '# 作用：钉住 fw/ 里的固件是哪份源码、哪个 zl 编出来的（cargo test --test wokwi_handoff 会核对）。',
    'zl_version = %s' % ver,
    'source = %s' % src_rel,
    'source_sha256 = %s' % hashlib.sha256(src.encode('utf-8')).hexdigest(),
    'source_bytes = %d' % len(src.encode('utf-8')),
    'source_lines = %d' % len(src.splitlines()),
    'build_cmd = zl build --release --target thumbv7m-none-eabi %s' % src_rel,
    'app_bin_bytes = %d' % len(bin_b),
    'app_hex_bytes = %d' % len(hex_t.encode('utf-8')),
    'app_elf_bytes = %d' % len(elf),
    'vector_sp = 0x%08X' % sp,
    'vector_reset = 0x%08X' % reset,
    'flash_len_used_of = 65536',
    'elf_machine = %d' % machine,
    'hex_base = 0x%08X' % base,
    'wokwi_toml_firmware = fw/app.hex',
    'wokwi_toml_elf = fw/app.elf',
]
(here / 'fw' / 'PROVENANCE.txt').write_text('\n'.join(prov) + '\n', encoding='utf-8')

print('   向量表      ：SP=0x%08X  Reset=0x%08X（Thumb 位 1，落在 Flash 内）' % (sp, reset))
print('   ELF         ：e_machine=%d（Arm）e_entry=0x%08X 与向量表一致' % (machine, entry))
print('   HEX 往返    ：基址 0x%08X，%d 字节与 app.bin 逐字节相同' % (base, len(round_trip)))
print('   Flash 占用  ：%d / 65536 B（%.1f%%）' % (len(bin_b), 100.0 * len(bin_b) / 65536.0))
print('   产物        ：' + '  '.join(
    '%s=%d B' % (p.name, p.stat().st_size) for p in sorted(fw.glob('app.*'))))
print('   已写        ：%s' % (here / 'fw' / 'PROVENANCE.txt'))
PY

echo "== 完成：Wokwi 侧指向 $here/wokwi.toml（firmware=fw/app.hex, elf=fw/app.elf）"
