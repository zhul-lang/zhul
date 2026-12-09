#!/usr/bin/env bash
# 生成 wokwi/esp32c3-devkitm-1/fw/（wokwi.toml 指向它），并当场核对**镜像格式**。
#
# 现在这条路会**同时**产出两份：
#   fw/app.bin            —— 平镜像（objcopy -O binary 语义；首字节不是 0xE9）
#   fw/app.espimage.bin   —— **ESP 应用镜像**（魔数 0xE9、段表、校验和、SHA-256）
# wokwi.toml 目前仍指向 fw/app.bin（旧的失败证据）；想试 Wokwi 就把它改成
# fw/app.espimage.bin —— 那一次**未验证**。见同目录 README.md。
#
# 用法：
#   wokwi/esp32c3-devkitm-1/build.sh
set -euo pipefail

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd "$here/../.." && pwd)"
src="examples/blink-c3/main.zl"
slug="rv32imc-release-blink-c3-main"
cc="${ZL_RISCV_CC:-/opt/homebrew/opt/llvm/bin/clang}"

cd "$root"
if [ ! -x ./target/debug/zl ]; then
  echo "== 先构建 zl（cargo build -p zl）"
  cargo build -p zl
fi

echo "== 1/3 真机档构建（RISC-V 后端用官方 LLVM clang；会同时产出 ESP 应用镜像）"
./target/debug/zl build --release --target zhul/rv32imc --cc "$cc" "$src"

echo "== 2/3 拷贝产物到 $here/fw/"
mkdir -p "$here/fw"
for f in app.elf app.bin app.hex app.sym app.map app.espimage.bin; do
  cp "target/zl-build/$slug/$f" "$here/fw/$f"
done

echo "== 3/3 核对 ESP32-C3 镜像格式 + 写 PROVENANCE.txt"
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

machine = struct.unpack_from('<H', elf, 18)[0]
entry = struct.unpack_from('<I', elf, 24)[0]
first = bin_b[0]
# ESP-IDF 应用镜像的第一个字节是魔数 0xE9，紧随其后是段数、SPI 模式/速度/大小、入口地址
# （来源：esptool 的 ESP32 image format 文档 / esp-idf 的 esp_app_format.h）
is_idf = first == 0xE9
if is_idf:
    seg_count = bin_b[1]
    entry_hdr = struct.unpack_from('<I', bin_b, 4)[0]
    print('   镜像首字节 0xE9：这是 ESP-IDF 应用镜像（段数 %d，头里的入口 0x%08X）' % (
        seg_count, entry_hdr))
else:
    print('   镜像首字节 0x%02X ≠ 0xE9：**不是** ESP-IDF 应用镜像' % first)
print('   ELF         ：e_machine=%d（243 = RISC-V）e_entry=0x%08X' % (machine, entry))
print('   产物        ：' + '  '.join(
    '%s=%d B' % (p.name, p.stat().st_size) for p in sorted(fw.glob('app.*'))))

import subprocess
ver = subprocess.run([str(root / 'target/debug/zl'), '--version'],
                     capture_output=True, text=True).stdout.strip()

prov = [
    '# 由 wokwi/esp32c3-devkitm-1/build.sh 生成 —— 勿手改。',
    'zl_version = %s' % ver,
    'source = %s' % src_rel,
    'source_sha256 = %s' % hashlib.sha256(src.encode('utf-8')).hexdigest(),
    'source_bytes = %d' % len(src.encode('utf-8')),
    'source_lines = %d' % len(src.splitlines()),
    'build_cmd = zl build --release --target zhul/rv32imc --cc %s %s' % (
        '/opt/homebrew/opt/llvm/bin/clang', src_rel),
    'app_bin_bytes = %d' % len(bin_b),
    'app_elf_bytes = %d' % len(elf),
    'elf_machine = %d' % machine,
    'elf_entry = 0x%08X' % entry,
    'image_first_byte = 0x%02X' % first,
    'esp_idf_app_image_magic = 0xE9',
    'is_esp_idf_app_image = %s' % ('true' if is_idf else 'false'),
    'wokwi_toml_firmware = fw/app.bin',
    'wokwi_toml_elf = fw/app.elf',
]
(here / 'fw' / 'PROVENANCE.txt').write_text('\n'.join(prov) + '\n', encoding='utf-8')
print('   已写        ：%s' % (here / 'fw' / 'PROVENANCE.txt'))
PY

echo "== 完成（本目录的 wokwi.toml 在 Wokwi 里**预期失败**：镜像不是 ESP-IDF 应用镜像）"
