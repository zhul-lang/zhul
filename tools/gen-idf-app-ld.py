#!/usr/bin/env python3
"""把 esp-idf 的链接脚本**片段**拼成一条可供 rust-lld 直接吃的脚本。

为什么要拼：esp-idf 的 `-T` 片段是**给 GNU ld 用的**，它们之间有两条依赖顺序是 GNU ld
能容忍、rust-lld 不能的：

  ① `memory.ld` 里 `_data_seg_org = ORIGIN(rtc_data_seg);` 出现在
     `REGION_ALIAS("rtc_data_seg", rtc_iram_seg);` **之前**。GNU ld 一次读完所有脚本，
     rust-lld 按 `-T` 的先后逐份处理 ⇒ 直接单份 `-T` 会报
     `memory region not defined: rtc_data_seg`。**修法**：把那一行挪到三个
     `REGION_ALIAS` 之后（语义不变：它只是取 `rtc_iram_seg` 的起始地址）。

  ② 片段的先后顺序本身有意义：ROM 符号表（`esp32c3.rom*.ld`）必须在 `sections.ld`
     之前被读到。**修法**：按 esp-idf 自己的 `-T` 顺序拼（与
     `esp32-arduino-libs` 的 `esp32c3/platformio-build.py:136-144` 逐行一致）：
     peripherals → rom → rom.api → rom.libgcc → rom.newlib → rom.version → rom.eco3
     → memory → sections。

除这两条之外**一个字符都不改**；输入是 `packages/chip/espressif/<芯片>/vendor/idf/ld/`
下的原件（逐份 SHA-256 见同目录 `SOURCE`），输出 `ld/zl-<芯片>-app.ld`。

**两颗芯片的 `-T` 顺序不同**（不是我们挑的，是 Arduino 构建脚本逐行决定的）：
`esp32c3` 是 9 份（`esp32c3/platformio-build.py:136-144`），`esp32c6` 是 15 份
（`esp32c6/platformio-build.py:136-150`）—— C6 多了 `rom.rvfp` / `rom.phy` /
`rom.coexist` / `rom.net80211` / `rom.pp` / `rom.wdt` / `rom.newlib-normal` / `rom.heap`。
两张表都在下面的 `CHIPS` 里；**默认 `esp32c3`，输出与以前逐字节相同**。

用法：`python3 tools/gen-idf-app-ld.py [--chip esp32c3|esp32c6] [--check]`
"""

from __future__ import annotations

import hashlib
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 每颗芯片一张表：**顺序照抄 Arduino 的 `-T` 行**（不是我们挑的）。
# 新增芯片时把它的 `platformio-build.py` 里 `-T` 那几行逐行抄进来即可。
CHIPS: dict[str, dict] = {
    "esp32c3": {
        # 与 `esp32c3/platformio-build.py:136-144` 的 `-T` 顺序逐行一致
        "order": [
            "esp32c3.peripherals.ld",
            "esp32c3.rom.ld",
            "esp32c3.rom.api.ld",
            "esp32c3.rom.libgcc.ld",
            "esp32c3.rom.newlib.ld",
            "esp32c3.rom.version.ld",
            "esp32c3.rom.eco3.ld",
            "memory.ld",
            "sections.ld",
        ],
        "pio_line": "platformio-build.py:136-144",
    },
    "esp32c6": {
        # 与 `esp32c6/platformio-build.py:136-150` 的 `-T` 顺序逐行一致
        # （C6 的 ROM 接口表比 C3 多：rvfp / phy / coexist / net80211 / pp / wdt /
        #   newlib-normal / heap —— 少了任何一份，对应组件里的 ROM 符号就变成未定义）
        "order": [
            "esp32c6.peripherals.ld",
            "esp32c6.rom.ld",
            "esp32c6.rom.api.ld",
            "esp32c6.rom.rvfp.ld",
            "esp32c6.rom.newlib.ld",
            "esp32c6.rom.version.ld",
            "esp32c6.rom.phy.ld",
            "esp32c6.rom.coexist.ld",
            "esp32c6.rom.net80211.ld",
            "esp32c6.rom.pp.ld",
            "esp32c6.rom.wdt.ld",
            # **故意不列 `esp32c6.rom.newlib-normal.ld`**（Arduino 的列表有它，C3 的
            # `-T` 列表里没有对应的一份 —— C3 的 `rom.newlib.ld` 只给 memcpy/str*）。
            # 那份片段把 `printf` / `vprintf` / `vsnprintf` / `sprintf` / `snprintf` 全体
            # 钉到 ROM 的 newlib 实现上（`0x400005f0` 等），**盖掉我们自己的**
            # `vendor/idf/src/zl_esp_libc.c`；而 ROM 那份 newlib printf 依赖 ROM 里那套
            # `_impure_ptr`/FILE 状态，本构建没有它 ⇒ 真板实测：第一条带格式的日志就
            # Load access fault（`lw …, 100(s3)`，s3 = 0；MTVAL = 0x64），然后复位。
            # 我们自己的 libc 提供 printf 家族（与 C3 同一条路），所以这份 ROM 别名不要。
            "esp32c6.rom.heap.ld",
            # **故意不列 `esp32c6.rom.spiflash.ld`**（Arduino 的 `-T` 列表也没列它）。
            # 那份片段把 `spi_flash_mmap` 等**绝对符号**钉到 ROM 地址上，而 C6 的 ROM 版
            # `spi_flash_mmap` 要一组由 IDF 的 `spi_flash` 组件注册的内部回调（`spi_flash_mmap.c:197`
            # 的 assert）—— 本构建没有 `libspi_flash.a`（见 src/zl_esp_flash.c 的说明），
            # 那组回调没人注册 ⇒ 一调就 panic（真板实测：`nvs_flash_init` → 读分区表 → mmap）。
            # 所以那几个符号改由 `src/zl_esp_flash.c` 提供（`spi_flash_mmap` 的替身 + cache 查询）。
            "memory.ld",
            "sections.ld",
        ],
        "pio_line": "platformio-build.py:136-150",
    },
}


def paths_for(chip: str) -> tuple[Path, Path, Path]:
    """(芯片包 vendor/idf 目录, ld 目录, 生成物路径)。"""
    idf = ROOT / f"packages/chip/espressif/{chip}/vendor/idf"
    return idf, idf / "ld", idf / f"ld/zl-{chip}-app.ld"

MOVED = "_data_seg_org = ORIGIN(rtc_data_seg);"
ANCHOR = 'REGION_ALIAS("rtc_data_location", rtc_iram_seg );'

# ── 只有 C6 需要的一条结构性改写：两个 `(NOLOAD)` dummy 段 ──────────────────────
#
# 为什么 C3 不需要而 C6 需要：这两段是 esp-idf 用来"把 drom/dram 的位置计数器推过
# irom/iram 已经占掉的那一段"的。**C3 的 irom(0x42000020) 与 drom(0x3C000020) 是两个
# 不同地址** ⇒ 段之间不重叠，rust-lld 不吭声；**C6 的 irom 与 drom 是同一个地址
# 0x42000020**（IRAM/DRAM 也是同一个 0x40800000，见 `ld/memory.ld:44-58`）⇒ 一个 NOLOAD
# 段与 `.flash.text` / `.iram0.text` 的虚拟地址区间在 LLD 眼里"重叠"，直接报
#   error: section .flash_rodata_dummy virtual address range overlaps with .flash.text
# 而这些段里**一个字节都没有**（只有 `. = …` 推进位置计数器）。所以这里把它们改写成
# **同义的位置计数器推进**（不建输出段）：GNU ld 的语义等价，rust-lld 接受。
# 除了"段头不要了"，两条 `. = …` 表达式逐字照抄 esp-idf 原文（含 ALIGN/SIZEOF）。
# ── 只有 C6 需要的三个 ROM 符号 ────────────────────────────────────────────────
#
# 这三个是 `esp32c6.rom.spiflash.ld:21-23` 里的**逐字地址**（同一 commit、本包已 vendor
# 那份片段）。我们**不链整份 `rom.spiflash.ld`**（理由见 `order` 里 esp32c6 那一段：
# 它会把 `spi_flash_mmap` 钉到 ROM 的旧实现上，而那套要一组 IDF 没给我们的回调），
# 但这三个符号必须留着：
#   · `spi_flash_cache_enabled`：`libesp_system.a(panic_handler.c.obj)` 要它；
#   · `spi_flash_disable_cache` / `spi_flash_restore_cache`：写 flash 之前必须关 cache
#     （代码本身就在 flash 里！），本构建没有 IDF 的 `cache_utils.c`（随 `libspi_flash.a`），
#     所以由 `src/zl_esp_flash.c` 在 IRAM 里调这两个 ROM 原语。
EXTRA_SYMBOLS = {
    "esp32c6": """/* 出处：esp32c6.rom.spiflash.ld:21-23（Group spi_flash_cache） */
PROVIDE(spi_flash_disable_cache = 0x400001f0);
PROVIDE(spi_flash_restore_cache = 0x400001f4);
PROVIDE(spi_flash_cache_enabled = 0x400001f8);""",
}

# ── 必须 **KEEP 住**的输入段（只被 section symbol 引用的只读段）────────────────
#
# 为什么需要（真板 + 反汇编，2026-10-21）：Zigbee 的 ZBOSS 移植层 `zb_esp_nvram.c.obj`
# 里 `zb_osif_nvram_init()` 找分区用的是
#   `esp_partition_find_first(type=data, subtype=0x81, label="zb_storage")`
# 而那个 `"zb_storage"` 是**section symbol**（`.LC2` → `.rodata.zb_osif_nvram_init.str1.4`
# 偏移 0）。rust-lld 在 `--gc-sections` 下把这个"只被 section symbol 引用"的只读段当成
# 无人引用**丢掉**，并把 `.LC2` 解析到**别的地址**：同一份固件里 `--gc-sections` 时标签
# 指针是 `0x42072F0C`（落在 `/builds/thread_zigbee/…` 路径串中间），KEEP 之后是
# `0x42072F60`（就是 `"zb_storage"`）。前者让 `find` 返回 NULL ⇒ `__assert_func` ⇒ abort。
#
# 为什么用 KEEP 而不是全局关 `--gc-sections`：后者会让所有"死函数"活过来、连带要求
# 一批本构建没有的符号（实测 `zl_us_now` / `zl_chip_irq_route_enable` /
# `uart_get_sclk_freq` / `rtc_io_number_get` …），而 KEEP 只保这一段 19 字节。
# **只对 C6 生效**，且这条 pattern 在 WiFi / BLE / 802.15.4 的构建里匹配不到任何输入段
# ⇒ 那四个镜像仍逐字节不变（2026-10-21 复核过）。
KEEP_SECTIONS = {
    "esp32c6": [
        # ZBOSS 的 NVRAM 分区标签（`zb_esp_nvram.c.obj`）
        ".rodata.zb_osif_nvram_init.str1.4",
    ],
}

DUMMY_REWRITES = {
    "esp32c6": [
        (
            """.dram0.dummy (NOLOAD):
  {
    . = ORIGIN(dram0_0_seg) + _iram_end - _iram_start;
  } > dram0_0_seg""",
            """/* rust-lld：见 tools/gen-idf-app-ld.py 的 DUMMY_REWRITES —— 这一段一个字节都没有，
   * 只把 dram 的起点推过 iram 已经占掉的那一段；LLD 会判 NOLOAD 段与 .iram0.text
   * "虚拟地址区间重叠"（C6 的 iram/dram 同址 0x40800000），所以改成给下一段**显式
   * 起始地址**（效果等价，见紧随其后的 `.dram0.data` 段头）。 */""",
        ),
        (
            """  .dram0.data :""",
            """  .dram0.data ORIGIN(dram0_0_seg) + _iram_end - _iram_start :""",
        ),
        (
            """.flash_rodata_dummy (NOLOAD):
  {
    _flash_rodata_dummy_start = .;
    /* Start at the same alignment constraint than .flash.text */
    . = ALIGN(ALIGNOF(.flash.text));
    /* Create an empty gap as big as .flash.text section */
    . = . + SIZEOF(.flash.text);
    /* Prepare the alignment of the section above. Few bytes (0x20) must be
     * added for the mapping header. */
    . = ALIGN(_esp_mmu_block_size) + 0x20;
  } > default_rodata_seg""",
            """/* rust-lld：同 `.dram0.dummy` 的理由（C6 的 irom/drom 同址 0x42000020）——
   * 这一段只有"推进位置计数器"的作用，不建成输出段；原表达式逐字保留成两个
   * 绝对符号，`.flash.appdesc` 用它们做**显式起始地址**（见下一处改写）。 */
  _flash_rodata_dummy_start = ORIGIN(default_rodata_seg);
  /* 从**区域起点**算（原 dummy 段的起点就是 drom 的区域游标），不是从当前位置计数器算
     ——后者在 .flash.text 末尾，会把 appdesc 推到 0x42140020（真板实测过这个错）。 */
  _flash_appdesc_start = ALIGN(ORIGIN(default_rodata_seg), ALIGNOF(.flash.text)) + SIZEOF(.flash.text);
  _flash_appdesc_start = ALIGN(_flash_appdesc_start, _esp_mmu_block_size) + 0x20;""",
        ),
        (
            """.flash.appdesc : ALIGN(0x10)""",
            """/* rust-lld：显式起始地址（原 dummy 段的效果），对齐约束照旧是 ALIGN(0x10)。 */
  .flash.appdesc _flash_appdesc_start : ALIGN(0x10)""",
        ),
    ],
}


def build(chip: str = "esp32c3") -> str:
    cfg = CHIPS[chip]
    order = cfg["order"]
    _, ld, _ = paths_for(chip)
    head = [
        "/*",
        " * 由 tools/gen-idf-app-ld.py 生成（**不要手改**）。",
        " *",
        f" * 输入：packages/chip/espressif/{chip}/vendor/idf/ld/ 下的 esp-idf 原件",
        " *       （esp-idf v5.1.4 的构建产物，Apache-2.0；逐份 SHA-256 见 vendor/idf/SOURCE）。",
        f" * 拼的顺序：esp32-arduino-libs@1a029d5 的 {chip}/{cfg['pio_line']}。",
        " * 唯一的结构性改动：memory.ld 的 `_data_seg_org = ORIGIN(rtc_data_seg);`",
        " *   挪到三个 REGION_ALIAS 之后（rust-lld 逐份处理 -T，GNU ld 一次读完）。",
        " * 详见 tools/gen-idf-app-ld.py 的模块注释。",
        " */",
        "",
    ]
    parts = []
    for name in order:
        text = (ld / name).read_text()
        if name == "memory.ld":
            if MOVED not in text or ANCHOR not in text:
                raise SystemExit(f"memory.ld 里找不到要挪的行或锚点（{MOVED!r} / {ANCHOR!r}）")
            text = text.replace(MOVED, "", 1)
            text = text.replace(ANCHOR, ANCHOR + "\n" + MOVED, 1)
        if name == "sections.ld":
            for old, new in DUMMY_REWRITES.get(chip, []):
                if old not in text:
                    raise SystemExit(
                        f"sections.ld 里找不到要改写的 dummy 段（{chip}）：{old[:60]!r}…"
                    )
                text = text.replace(old, new, 1)
            # KEEP：只被 section symbol 引用的只读段（理由见 KEEP_SECTIONS）
            for sec in KEEP_SECTIONS.get(chip, []):
                wlog = "    *(.rodata_wlog_error .rodata_wlog_error.*)\n"
                if wlog not in text:
                    raise SystemExit(f"sections.ld 里找不到 KEEP 的插入锚点（{chip}）")
                text = text.replace(
                    wlog,
                    wlog
                    + "    /* [zl] KEEP：只被 section symbol 引用的只读段，rust-lld 的"
                    " --gc-sections 会把它丢掉并把符号解析错（见 tools/gen-idf-app-ld.py"
                    " 的 KEEP_SECTIONS） */\n"
                    + f"    KEEP(*({sec}))\n",
                    1,
                )
        parts.append(f"/* ======== {name} ======== */\n{text}\n")
    extra = EXTRA_SYMBOLS.get(chip)
    if extra:
        parts.append("/* ======== 本仓库补的 ROM 符号（见 tools/gen-idf-app-ld.py）======== */\n" + extra + "\n")
    return "\n".join(head) + "\n".join(parts)


def chip_arg() -> str:
    if "--chip" not in sys.argv:
        return "esp32c3"
    i = sys.argv.index("--chip")
    if i + 1 >= len(sys.argv) or sys.argv[i + 1] not in CHIPS:
        raise SystemExit(f"--chip 只能是 {sorted(CHIPS)}（收到 {sys.argv[i + 1:]!r}）")
    return sys.argv[i + 1]


def main() -> int:
    chip = chip_arg()
    _, _, out = paths_for(chip)
    text = build(chip)
    if "--check" in sys.argv:
        cur = out.read_text() if out.exists() else ""
        if cur != text:
            print(f"{out} 与生成结果不一致：跑 python3 tools/gen-idf-app-ld.py --chip {chip} 重新生成")
            return 1
        print(f"{out} 与生成结果一致（{len(text)} 字节）")
        return 0
    out.write_text(text)
    sha = hashlib.sha256(text.encode()).hexdigest()
    print(f"写入 {out}（{len(text)} 字节，SHA-256 {sha}）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
