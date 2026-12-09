#!/usr/bin/env python3
"""CMSIS-SVD 公开语料 → **社区支持包**（`packages/community/<厂>/<型号>/`）导入流水线。

为什么有这条流水线
------------------
社区语料（`cmsis-svd/cmsis-svd-data` 等）里有上千份厂商 SVD。它们能提供**寄存器映射与
中断号**（这是 SVD 的定义域），但**不提供**主频、封装引脚、数据手册级的驱动行为。
把上千份 SVD 手工变成包，既慢又必然出现「同一个事实两处不一致」。

本流水线做三件事，一件都不含糊：

1. **拉取**：按**钉死的 commit**（`SOURCES[<源>][ref]`）从 raw 取 SVD，落进包内
   `vendor/<文件>.svd`，并记 SHA-256。__不按分支拉__：`main` 会漂，昨天的包今天重现不出来。
2. **生成**：调用**已有的生成器** `zl svd <svd> --name <厂>/<型号> --license <该文件的许可证>
   --target <指令集包> -o packages/community`（`docs/07-包与构建系统.md` §4）。
   **不自己写第二套生成器**：寄存器布局、别名 union、空隙补齐、向量表规模都只有一处实现。
3. **核事实**：从 SVD 自身提取 `<cpu>` / `<cpu><fpuPresent>` / `<memory>`，据此决定指令集包、
   并把**缺的字段逐条点名**写进 `spec/community-packages.json`。

铁律（与 `docs/17-新增芯片与板子支持.md` 一致）
-----------------------------------------------
**没有出处的硬件事实一个字都不写。** 所以：

- `cpu_hz` / `max_sysclk_hz`：SVD 里没有 → **永远缺**，不猜。
- `[pin.*]` 引脚能力表：SVD 里没有（SVD 不含封装）→ **永远缺**，不猜、不套同族。
- `flash_*` / `ram_*`：只有 SVD 里真有 `<memory>` 块才写；没有就点名缺
  （实测本语料绝大多数 SVD **没有** `<memory>` 块，见 `spec/community-packages.json`）。
- `has_thumb2` / `has_hw_divide` / `has_fpu` / `has_bitband`：**由指令集包决定**（生成器写入），
  不是数据手册事实 —— 与 SVD 的 `<fpuPresent>` 冲突时记进 `fields_disputed`，不静默。
- 许可证：**逐文件记录**（上游各厂商不同）。取不到就写「未核实」并写明为什么，
  __绝不默认 MIT__。

用法
----
```bash
# 1) 取厂商文件清单（离线：用一份 blobless clone，或 GitHub trees API）
git clone --depth 1 --filter=blob:none --no-checkout https://github.com/cmsis-svd/cmsis-svd-data /tmp/svd
git -C /tmp/svd rev-parse HEAD          # ← 把这个 sha 填进本文件的 SOURCES/ref
git -C /tmp/svd ls-tree -r --name-only HEAD -- data/STMicro > /tmp/STMicro.paths

# 2) 导入一个厂商（可重复；已存在的包不动，除非 --force）
python3 tools/import-cmsis-svd.py --paths /tmp/STMicro.paths --vendor STMicro

# 3) 只核对（**离线**：读 spec/community-packages.json + 包内 vendor/*.svd 重算 SHA-256）
python3 tools/import-cmsis-svd.py --check
python3 tools/import-cmsis-svd.py --check --fast   # 跳过 `zl svd --check`（门禁里用这条）

# 4) 覆盖率数字
python3 tools/import-cmsis-svd.py --summary
```

`--check` 是**门禁**（`tools/check-packages.py` 的社区目录分支就调用它），它核：
目录结构、`SOURCE` 四要素（URL/ref/SHA-256/许可证）、**有没有编造字段**
（`chip.toml` 的键必须在 `fields_present` 里、`fields_missing` 的键不许出现）、
以及**从包内 vendor SVD 重新推导** cpu/flash/ram 与 `chip.toml` 是否一致。
"""

from __future__ import annotations

import argparse
import hashlib
import html as html_mod
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.error
import urllib.request
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent.parent
ZL = ROOT / "target/debug/zl"
COMMUNITY = ROOT / "packages/community"
MANIFEST = ROOT / "spec/community-packages.json"

MANIFEST_VERSION = 1

# ── 语料源（ref 一律钉死；换语料版本 = 改这里 + 重跑 --check） ──
SOURCES: dict[str, dict] = {
    "cmsis-svd-data": {
        "repo": "cmsis-svd/cmsis-svd-data",
        "ref": "c65f8551e57c770344d229dcaa0bf838fa29aff4",
        "ref_kind": "commit",
        "data_prefix": "data/",
        "license_dir_rule": (
            "上游 README：data 下**每个厂商目录自带的许可证**优先，"
            "文件自身写了许可证就以文件为准"
        ),
    },
    # WCH 补充源：cmsis-svd-data 没有 CH32 全家族，ch32-rs 有（docs/15 S30 缺的来源之一）。
    "ch32-rs": {
        "repo": "ch32-rs/ch32-rs",
        "ref": "main",  # ← 首次导入时用 `git ls-remote` 取 sha 后改成 commit
        "ref_kind": "branch",
        "data_prefix": "svd/vendor/",
        "license_dir_rule": "上游仓库根 LICENSE（整仓一个许可证）",
    },
}

# SVD 的 <cpu><name> → 指令集包（本仓 packages/target/zhul/*）。
# 「机械映射」：CM4 有两个包（带/不带 FPU），由 SVD 的 <fpuPresent> 选；没有对应的包就**不生成**。
CPU_TARGETS: dict[str, tuple[str | None, str | None]] = {
    "CM0": ("zhul/cortex-m0", None),
    "CM0+": ("zhul/cortex-m0plus", None),
    "CM0PLUS": ("zhul/cortex-m0plus", None),
    "CM3": ("zhul/cortex-m3", None),
    "CM4": ("zhul/cortex-m4", "zhul/cortex-m4f"),
    "CM7": (None, "zhul/cortex-m7"),
    "CM23": ("zhul/cortex-m23", None),
    "CM33": (None, "zhul/cortex-m33"),
    "CM35P": (None, "zhul/cortex-m33"),
    "CM55": (None, "zhul/cortex-m55"),
    "CM85": (None, "zhul/cortex-m55"),
    # RISC-V（实测语料里有 ESP32-C3/S3 这类 `RV32IMC`、以及 `RV32IMAC`）。
    # **只做精确映射**：`RV32IMAFC` 这种带 F/D 扩展的，本仓还没有对应指令集包 ⇒ 不生成
    # （宁缺勿猜：拿 rv32imc 去当 RV32IMAFC 用会让浮点指令在链接期才炸）。
    "RV32EC": ("zhul/rv32ec", None),
    "RV32IMC": ("zhul/rv32imc", None),
    "RV32IMAC": ("zhul/rv32imac", None),
}

# 指令集包有没有 FPU —— 来自 packages/target/zhul/*/target.toml 的 fpu 项（读一次，写死在这里
# 会让两处脱节，所以运行时从 target.toml 读；这个常量只是兜底断言用）。
TARGET_FPU_FALLBACK = {
    "zhul/cortex-m33": True,
    "zhul/cortex-m4f": True,
    "zhul/cortex-m55": True,
    "zhul/cortex-m7": True,
}

# 永远缺的字段：SVD 的定义域里根本没有这些事实。理由与解锁方式写进 JSON 的 fieldPolicy。
ALWAYS_MISSING = ["cpu_hz", "max_sysclk_hz", "pin.*", "drivers.h", "registers.c", "board_verification"]

MEMORY_FIELDS = ["flash_origin", "flash_len", "ram_origin", "ram_len"]

# 生成器写的机器事实键（由指令集包决定，不是数据手册事实）
MACHINE_FIELDS = ["has_thumb2", "has_hw_divide", "has_fpu", "has_bitband"]

# 厂商目录 → 包命名空间。默认取目录名小写；别名表里的是与官方线一致的缩写
# （`STMicro` → `st`，与 `packages/chip/st/…`、docs/17 §4 的支持矩阵同名）。
VENDOR_NS_ALIAS = {
    "STMicro": "st",
    "TexasInstruments": "ti",
    "ARM_SAMPLE": "arm-sample",
}

# `[community] missing` 只列 **chip.toml 层面**缺的字段；驱动与上板那几条在 JSON 里。
NON_CHIP_MISSING = ("drivers.h", "registers.c", "board_verification")


def log(msg: str) -> None:
    print(msg, flush=True)


# ── 小工具 ──
def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def http_get(url: str, timeout: int = 180) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "zhul-import-cmsis-svd"})
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token and "api.github.com" in url:
        req.add_header("Authorization", "Bearer " + token)
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        return resp.read()


def raw_url(source: str, repo_path: str) -> str:
    src = SOURCES[source]
    # 语料里有带空格的路径（Freescale 的 PDF 许可证），URL 必须百分号编码，
    # 否则 urllib 直接抛 `URL can't contain control characters`（实测踩到）。
    return (
        "https://raw.githubusercontent.com/"
        + src["repo"]
        + "/"
        + src["ref"]
        + "/"
        + quote(repo_path)
    )


def run(cmd: list[str], cwd: Path | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, capture_output=True, text=True, cwd=str(cwd or ROOT))


def tag_text(block: str, tag: str) -> str:
    m = re.search(r"<" + tag + r">\s*(.*?)\s*</" + tag + r">", block, re.S)
    return m.group(1).strip() if m else ""


def parse_num(text: str) -> int:
    t = text.strip().replace("_", "")
    if not t:
        return 0
    try:
        return int(t, 0)
    except ValueError:
        return 0


def attr_dict(raw: str) -> dict:
    return {k.lower(): v for k, v in re.findall(r'([A-Za-z_][\w.-]*)\s*=\s*"([^"]*)"', raw)}


# ── SVD 事实提取（**与生成器同一套判据**，见 crates/zl-svd/src/lib.rs） ──
def svd_facts(text: str) -> dict:
    """从 SVD 正文提取本流水线要用的事实。

    判据必须与 `crates/zl-svd/src/lib.rs` 一致，否则门禁会与生成器打架：

    * 设备名 = **`<cpu>` 段之外**的第一个 `<name>`
    * CPU 名 = `<cpu><name>`
    * 内存段 = **三种写法都认**（生成器的 `parse_memories` 同样认三种）：
      ① 子元素式 `<memory><name/><address/><size/></memory>`
      ② TI 的变体 `<memory><name/><baseAddress/><addressBlock><size/></addressBlock></memory>`
      ③ CMSIS-SVD 1.3 属性式 `<memory name=… start=… size=… />`

    ③ 的原始块**另记一份**在 `svd_memory_blocks_attributes`（出处证据），同时进
    `memories` —— 生成器现在也解析它，所以 `flash_*` / `ram_*` 该有值。判据与
    `zl_svd::pick_memory` 一样：名字**含** `FLASH` / `RAM` 的第一块，`RAM` 跳过
    名字里带 `BACKUP` 的块（备份域几 KB，不是主 RAM）。
    """
    cpu_block_m = re.search(r"<cpu>(.*?)</cpu>", text, re.S)
    cpu_block = cpu_block_m.group(1) if cpu_block_m else ""
    cpu = tag_text(cpu_block, "name")
    fpu_raw = tag_text(cpu_block, "fpuPresent")
    outside = text.replace(cpu_block_m.group(0), "", 1) if cpu_block_m else text
    device = tag_text(outside, "name") or tag_text(text, "name")
    memories: list[dict] = []
    memories_attr: list[dict] = []
    for m in re.finditer(r"<memory([^>]*)>", text):
        raw_attrs = m.group(1)
        if raw_attrs.rstrip().endswith("/"):
            a = attr_dict(raw_attrs.rstrip()[:-1])
            mem = {
                "name": a.get("name", ""),
                "address": parse_num(a.get("start") or a.get("address") or a.get("baseAddress", "")),
                "size": parse_num(a.get("size", "")),
                "form": "attributes",
            }
            memories_attr.append(mem)
            memories.append(mem)
            continue
        # 子元素式：地址可能是 <address>（经典）或 <baseAddress>（TI）；
        # 大小可能在 <size> 或 <addressBlock><size>（TI）
        end = text.find("</memory>", m.end())
        block = text[m.end() : end] if end > 0 else ""
        addr_raw = (
            tag_text(block, "address")
            or tag_text(block, "baseAddress")
            or tag_text(block, "start")
        )
        size_raw = tag_text(block, "size")
        if not size_raw:
            ab = re.search(r"<addressBlock>(.*?)</addressBlock>", block, re.S)
            if ab:
                size_raw = tag_text(ab.group(1), "size")
        memories.append(
            {
                "name": tag_text(block, "name"),
                "address": parse_num(addr_raw),
                "size": parse_num(size_raw),
                "form": "child-elements",
            }
        )
    peripherals = len(re.findall(r"<peripheral[ >]", text))
    return {
        "device": device,
        "cpu": cpu,
        "fpu_present": fpu_raw.lower(),
        "memories": memories,
        "memories_attributes": memories_attr,
        "peripherals": peripherals,
    }


def memory_pick(memories: list[dict], needle: str) -> dict | None:
    """与 `zl_svd::pick_memory` 同一规则：名字**包含** needle 的第一段。

    `RAM` 跳过名字里带 `BACKUP` 的块：AlifSemi 的属性式内存块里 `Backup_SRAM` 排第一，
    它是备份域（4 KB @0x4902C000），不是主 RAM（`SRAM0` 4 MB @0x02000000）。
    这是**选择规则**，取到的数值仍逐字节来自 SVD。
    """
    for m in memories:
        if needle == "RAM" and "BACKUP" in m["name"].upper():
            continue
        if needle in m["name"]:
            return m
    return None


def target_has_fpu(target: str) -> bool:
    """指令集包有没有 FPU：读 packages/target/zhul/<x>/target.toml 的 fpu 项。"""
    name = target.split("/")[-1]
    toml = ROOT / "packages/target/zhul" / name / "target.toml"
    if toml.is_file():
        text = toml.read_text(encoding="utf-8")
        if re.search(r"^\s*fpu\s*=", text, re.M):
            return True
    return TARGET_FPU_FALLBACK.get(target, False)


def select_target(cpu: str, fpu_present: str) -> tuple[str | None, str, list[str]]:
    """选指令集包。返回 `(包名或 None, has_fpu 的出处说明, fields_disputed)`。

    **推不出来就不生成**（宁可少一个包，也不写一个猜的 `target`）。
    """
    key = cpu.strip().upper()
    if not key:
        return None, "SVD 无 <cpu> 段 ⇒ 无法确定指令集（不生成）", ["cpu", "target"]
    entry = CPU_TARGETS.get(key)
    if entry is None:
        hint = ""
        if key.startswith("RV32") or key.startswith("RV64"):
            hint = "（zhul/ 里只有 rv32ec / rv32imc / rv32imac；带 F/D 扩展的还没有）"
        return None, "SVD 的 <cpu> = " + cpu + " 在本仓没有对应的指令集包（不生成）" + hint, ["cpu", "target"]
    plain, with_fpu = entry
    if fpu_present == "true":
        chosen = with_fpu or plain
    elif fpu_present == "false":
        chosen = plain or with_fpu
    else:
        chosen = plain or with_fpu
    if chosen is None:
        return None, "SVD 的 <cpu> = " + cpu + " 没有可用指令集包", ["cpu", "target"]

    disputed: list[str] = []
    if fpu_present == "true":
        source = "指令集包 " + chosen + "（SVD <fpuPresent>=true）"
        if not target_has_fpu(chosen):
            disputed.append("has_fpu")
    elif fpu_present == "false":
        source = "指令集包 " + chosen + "（SVD <fpuPresent>=false）"
        # 上游语料的 <fpuPresent> 已知不可靠（同族里既有 true 也有 false），
        # 所以「有 FPU 的核」上一律标为待核：不许把它当成数据手册事实。
        if key in ("CM4", "CM7", "CM33", "CM55"):
            disputed.append("has_fpu")
        if target_has_fpu(chosen):
            disputed.append("has_fpu")
    else:
        source = "指令集包 " + chosen + "（SVD 未给 <fpuPresent>）"
        disputed.append("has_fpu")
    return chosen, source, sorted(set(disputed))


# ── 许可证（逐文件记录；取不到就写「未核实」并说明为什么） ──
LICENSE_FILE_RE = re.compile(r"(licen[cs]e|copying|notice)", re.I)


def license_files_for(paths: list[str]) -> list[str]:
    return [p for p in paths if LICENSE_FILE_RE.search(p.rsplit("/", 1)[-1])]


def license_label(name: str, blob: bytes) -> str:
    """从上游许可证文件里取一个**短标签**（确定性；不许默认 MIT）。"""
    suffix = name.rsplit(".", 1)[-1].lower()
    if suffix == "pdf":
        return "未解析（上游为 PDF：" + name + "；需人工阅读）"
    text = blob.decode("utf-8", errors="replace")
    if suffix in ("html", "htm"):
        m = re.search(r"<title>(.*?)</title>", text, re.S | re.I)
        if m:
            label = re.sub(r"\s+", " ", html_mod.unescape(m.group(1))).strip()
            if label:
                return label[:120]
        text = re.sub(r"<[^>]+>", " ", text)
    text = html_mod.unescape(text)
    text = re.sub(r"\s+", " ", text).strip()
    if not text:
        return "未核实（上游许可证文件为空：" + name + "）"
    # 优先取「... (Version x)」这类标题片段：上游许可证文件多是一整篇，标签要短且确定。
    m = re.match(r"^.{0,80}?\(Version [^)]{1,20}\)", text)
    if m:
        return m.group(0).strip()[:120]
    head = text[:160]
    cut = head.find(". ")
    if 20 <= cut <= 140:
        head = head[: cut + 1]
    return head.strip()[:120]


def license_excerpt(blob: bytes) -> str:
    text = blob.decode("utf-8", errors="replace")
    text = re.sub(r"<[^>]+>", " ", text)
    text = html_mod.unescape(text)
    return re.sub(r"\s+", " ", text).strip()[:200]


UNVERIFIED_LICENSE = (
    "未核实（上游厂商目录内没有许可证文件；上游 README 说许可证随厂商目录提供，"
    "再分发前须人工核对）"
)


def license_from_license_text(xml: str) -> dict | None:
    """SVD **文件自身**的 `<licenseText>`（CMSIS-SVD 允许写在 `<device>` 里）。

    上游 README 的规矩：文件自身写了许可证就以文件为准（连目录里的许可证都让位）。
    实测 918 份语料 SVD 带 `<licenseText>`，而且**逐厂商不同**（有 SPDX 标识、有 BSD 式条款、
    有 Renesas 那种「只能配 Renesas 产品」的限制性条款）—— 所以这是逐文件记许可证的**首选**出处。
    """
    m = re.search(r"<licenseText>(.*?)</licenseText>", xml, re.S | re.I)
    if not m:
        return None
    raw = html_mod.unescape(m.group(1))
    raw = re.sub(r"<!--.*?-->", " ", raw, flags=re.S)
    raw = raw.replace("\\n", " ").replace("\\t", " ")
    flat = re.sub(r"\s+", " ", raw).strip()
    flat = flat.lstrip("*=#- \t")
    if not flat:
        return None
    spdx = re.search(r"SPDX-License-Identifier:\s*([A-Za-z0-9.+\-]+)", flat)
    if spdx:
        label = "SPDX: " + spdx.group(1) + "（SVD 文件内 <licenseText>）"
    else:
        head = flat[:140]
        cut = head.find(". ")
        if 20 <= cut <= 120:
            head = head[: cut + 1]
        label = "SVD 文件内 <licenseText>：" + head.strip()
    return {
        "license": label[:200],
        "license_source": "SVD 文件内 <licenseText>",
        "license_excerpt": flat[:200],
        "license_kind": "svd-licenseText",
    }


def resolve_vendor_license(source: str, vendor: str, paths: list[str], offline: bool) -> dict:
    """厂商目录级许可证（`data/<厂商>/` 里的 License*/COPYING* 文件）。

    它是**兜底**：文件自身有 `<licenseText>` 时以文件为准（见 `license_from_license_text`）。
    """
    files = license_files_for(paths)
    if not files:
        return {
            "license": UNVERIFIED_LICENSE,
            "license_source": "",
            "license_excerpt": "",
            "license_kind": "unverified",
        }
    # 多份许可证文件时取字典序第一份（确定性），其余列在 JSON 里
    main = sorted(files)[0]
    try:
        blob = http_get(raw_url(source, main))
    except (urllib.error.URLError, urllib.error.HTTPError, OSError) as exc:
        if offline:
            return {
                "license": "未核实（离线且未缓存许可证文件：" + main + "）",
                "license_source": raw_url(source, main),
                "license_excerpt": "",
                "license_kind": "unverified",
            }
        return {
            "license": "未核实（取许可证文件失败：" + str(exc)[:60] + "）",
            "license_source": raw_url(source, main),
            "license_excerpt": "",
            "license_kind": "unverified",
        }
    return {
        "license": license_label(main, blob),
        "license_source": raw_url(source, main),
        "license_excerpt": license_excerpt(blob),
        "license_kind": "upstream-file",
        "license_files": sorted(files),
        "license_file": main,
    }


def license_for_file(xml: str, vendor_license: dict) -> dict:
    """逐文件的有效许可证：**文件自身的 `<licenseText>` 优先**，否则退到厂商目录的许可证。"""
    own = license_from_license_text(xml)
    if own is not None:
        merged = dict(own)
        merged["license_vendor_dir"] = vendor_license.get("license", "")
        merged["license_vendor_dir_source"] = vendor_license.get("license_source", "")
        return merged
    merged = dict(vendor_license)
    merged["license_vendor_dir"] = vendor_license.get("license", "")
    merged["license_vendor_dir_source"] = vendor_license.get("license_source", "")
    return merged


# ── 包内容（**全部确定性**：同一份 SVD + 同一个 ref 必然产出同一批字节） ──
COMMUNITY_SECTION_MARK = "[community]"


def community_section(entry: dict) -> str:
    """`chip.toml` 末尾的 `[community]` 段。

    为什么不写成 `[chip]` 段里的注释：生成器重建 `[chip]` 时会**丢掉段内注释**，
    而 `[chip]` 之外的段是**原样保留**的（`zl svd --check` 因此仍能一致）。
    """
    lines = [
        COMMUNITY_SECTION_MARK,
        "# 社区支持包：只填有出处的字段；缺的一律点名写缺，绝不猜（见 spec/community-packages.json）",
        "# missing = 本 chip.toml 里**缺出处**的键；unverified = 有值但上游来源不可靠的键",
        "missing = ["
        + ", ".join(json.dumps(f, ensure_ascii=False) for f in chip_missing(entry))
        + "]",
        "importer = " + json.dumps("tools/import-cmsis-svd.py", ensure_ascii=False),
        "svd_url = " + json.dumps(entry["svd_url"]),
        "svd_ref = " + json.dumps(entry["svd_ref"]),
        "svd_sha256 = " + json.dumps(entry["svd_sha256"]),
        "license = " + json.dumps(entry["license"], ensure_ascii=False),
        "unverified = [" + ", ".join(json.dumps(f, ensure_ascii=False) for f in entry.get("fields_disputed", [])) + "]",
        "unparsed = [" + ", ".join(json.dumps(f, ensure_ascii=False) for f in entry.get("fields_unparsed", [])) + "]",
    ]
    return "\n".join(lines) + "\n"


def source_body(entry: dict) -> str:
    """`SOURCE` 的正文（生成器只写前四行，正文原样保留）。"""
    is_missing_mem = "flash_len" in entry["fields_missing"]
    lines = [
        "",
        "## 上游来源（由 tools/import-cmsis-svd.py 生成，勿手改）",
        "",
        "- URL： " + entry["svd_url"],
        "- 仓库与引用： " + entry["svd_repo"] + " @ " + entry["svd_ref"] + "（" + entry["svd_ref_kind"] + "）",
        "- 上游路径： " + entry["svd_path"],
        "- SHA-256： " + entry["svd_sha256"],
        "- 许可证： " + entry["license"],
    ]
    if entry.get("license_source"):
        lines.append("- 许可证出处： " + entry["license_source"])
    if entry.get("license_excerpt"):
        lines.append("- 许可证原文开头： " + entry["license_excerpt"][:150])
    lines += [
        "",
        "## 事实与出处",
        "",
        "- 寄存器映射 / 中断号：SVD 生成（`zl svd <本包 vendor/*.svd>`；`zl svd --check` 一致）。",
        "- target / cpu：SVD 的 `<cpu><name>` = " + entry["cpu_from_svd"] + " ⇒ 指令集包 " + entry["target_package"] + "。",
        "- has_thumb2 / has_hw_divide / has_fpu / has_bitband：" + entry["machine_facts_source"] + "。",
        "- 设备名（SVD 的 `<device><name>`）：" + (entry.get("device_name") or "（空）") + "。",
        "",
        "## 缺出处（一律不猜；逐条机器可读版见 spec/community-packages.json）",
        "",
        "- `cpu_hz` / `max_sysclk_hz`：SVD 不含主频。需要：数据手册 / 厂商产品页。",
        "- `[pin.*]` 引脚能力表：SVD 不含封装引脚。需要：数据手册的引脚定义与复用表。",
    ]
    if is_missing_mem:
        lines.append(
            "- `flash_*` / `ram_*`：本 SVD **没有 `<memory>` 块**（实测上游语料绝大多数如此）。"
            "需要：数据手册 / 厂商头文件里的映射地址与容量。"
        )
    else:
        lines.append("- `flash_*` / `ram_*`：取自 SVD 的 `<memory>` 块（见上面的事实出处）。")
    lines += [
        "- `drivers.h` / `registers.c`：未实现（SVD 不含驱动行为）。需要：数据手册的寄存器时序。",
        "- 上板验证：**未验证**（没有板子）。",
        "",
        "## 未核实",
        "",
        "- 许可证明细见上面的「许可证」与出处行；上游若标「未核实」，再分发前须人工核对。",
    ]
    if entry.get("fields_disputed"):
        lines.append(
            "- `" + "` / `".join(entry["fields_disputed"]) + "`：上游 SVD 的 `<fpuPresent>` 已知不可靠"
            "（同一核在不同文件里既写 true 也写 false），本包的 `has_fpu` 是**指令集包**的编译事实，"
            "不是数据手册事实。要用 FPU 请按数据手册核对后把 target 换成带 FPU 的指令集包。"
        )
    lines.append("- 该 SVD 覆盖哪些具体型号（封装/容量）：上游 `Contents.txt` 有零件号清单，本包不声称支持某个封装。")
    return "\n".join(lines) + "\n"


def status_md(entry: dict) -> str:
    def mark(ok: bool) -> str:
        return "✓" if ok else "✗"

    mem_ok = "flash_len" not in entry["fields_missing"]
    lines = [
        "# 社区支持包：" + entry["package"],
        "",
        "社区支持：SVD 生成；缺：cpu_hz、max_sysclk_hz、pin 表；未验证上板",
        "",
        "| 项 | 状态 | 出处 / 缺什么 |",
        "| --- | --- | --- |",
        "| 寄存器映射 `registers.h` | " + mark(True) + " 生成 | SVD（`zl svd --check` "
        + mark(bool(entry.get("svd_check"))) + "） |",
        "| 中断表 `interrupts.h` | " + mark(True) + " 生成 | SVD |",
        "| `target` / `cpu` | " + mark(True) + " 生成 | SVD 的 `<cpu><name>` = "
        + entry["cpu_from_svd"] + " ⇒ " + entry["target_package"] + " |",
        "| `has_*` 机器事实 | " + mark(True) + " 生成 | " + entry["machine_facts_source"] + " |",
        "| `flash_*` / `ram_*` | " + mark(mem_ok) + " | "
        + ("SVD 的 `<memory>` 块" if mem_ok else "SVD **无 `<memory>` 块**；需要数据手册") + " |",
        "| `cpu_hz` / `max_sysclk_hz` | ✗ 缺 | SVD 不含主频；需要数据手册 |",
        "| `[pin.*]` 引脚能力表 | ✗ 缺 | SVD 不含封装引脚；需要数据手册 |",
        "| `drivers.h` / `registers.c` | ✗ 未实现 | 需要数据手册的驱动行为 |",
        "| 上板验证 | ✗ 未验证 | 没有板子 |",
        "",
        "机器可读清单：`spec/community-packages.json`（" + entry["package"] + " 一条）。",
        "上游 SVD：`" + entry["svd_file"] + "`（SHA-256 `" + entry["svd_sha256"][:16] + "…`，许可证："
        + entry["license"] + "）。",
        "",
        "本目录由 `tools/import-cmsis-svd.py` 生成；`zl svd --check` 会核生成物与 SVD 是否一致。",
    ]
    return "\n".join(lines) + "\n"


def zl_toml(entry: dict, description: str) -> str:
    return (
        "# 社区支持包（由 tools/import-cmsis-svd.py 生成；勿手改）\n"
        "[package]\n"
        'name        = "' + entry["package"] + '"\n'
        'version     = "0.1.0"\n'
        'kind        = "chip"\n'
        'description = "' + description + '"\n'
        'license     = "MIT OR Apache-2.0"\n'
        'zl          = ">=0.3.0"\n'
        'authors     = ["Zhul community import"]\n'
        'keywords    = ["svd", "community", "chip"]\n'
        'target      = "' + entry["target_package"] + '"\n'
    )


PIN_TAIL_MARK = "# 引脚能力表（SVD 不含封装引脚，需按数据手册手写）"


def strip_pin_tail(chip_toml_text: str) -> str:
    """去掉文件末尾的「生成器/导入器尾巴」，让 `--regen` **幂等**。

    要切两样，都从**行首**匹配（正文里提到这两个词的句子不算）：

    * `[community]` 段：这是**导入器**写的，每次都要整段重写 —— 以前只切 `[pin.*]`
      注释，于是每跑一次 `--regen` 就在末尾再叠一个 `[community]`（实测跑 3 次叠出
      8 段；两段值相同、`zl svd --check` 又只看字节自洽，所以一直没被发现）。
    * `[pin.*]` 注释：生成器只在**首次生成**时写，第二次生成不写；而 `zl svd --check`
      比的是字节 —— 落盘的 `chip.toml` 必须与「第二次生成」的形状一致，否则 `--check` 永远不过。
    """
    cut = len(chip_toml_text)
    for marker in (COMMUNITY_SECTION_MARK, PIN_TAIL_MARK):
        idx = chip_toml_text.find(marker)
        while idx > 0 and chip_toml_text[idx - 1] != "\n":
            idx = chip_toml_text.find(marker, idx + 1)
        if idx >= 0:
            cut = min(cut, idx)
    return chip_toml_text[:cut].rstrip("\n") + "\n"


# ── 清单读写 ──
def load_manifest() -> dict:
    if MANIFEST.is_file():
        try:
            return json.loads(MANIFEST.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            pass
    return {"version": MANIFEST_VERSION, "packages": [], "sources": {}, "vendors": {}}


def save_manifest(man: dict) -> None:
    entries = man.get("packages", [])
    for e in entries:
        for k in [k for k in e if k.startswith("_")]:
            e.pop(k, None)
    man["version"] = MANIFEST_VERSION
    man["note"] = (
        "社区支持包清单：每包一条，记 URL / ref / SHA-256 / 许可证 / 有哪些字段 / 缺哪些字段。"
        "由 tools/import-cmsis-svd.py 生成，是「不许编造硬件事实」这条规矩的机器可读证据。"
        "官方能力矩阵 spec/capabilities.json **不含**社区包（两份清单分开维护）。"
    )
    man["sources"] = {
        k: {
            "repo": v["repo"],
            "ref": v["ref"],
            "ref_kind": v["ref_kind"],
            "data_prefix": v["data_prefix"],
            "url_template": "https://raw.githubusercontent.com/" + v["repo"] + "/" + v["ref"] + "/<path>",
            "license_rule": v["license_dir_rule"],
        }
        for k, v in SOURCES.items()
    }
    man["fieldPolicy"] = {
        "present": {
            "target": "SVD <cpu><name> 机械映射到指令集包（tools/import-cmsis-svd.py 的 CPU_TARGETS）",
            "cpu": "SVD <cpu><name>（生成器按指令集包校正，见 zl svd 的说明）",
            "has_thumb2/has_hw_divide/has_fpu/has_bitband": "指令集包 packages/target/zhul/*/target.toml（编译事实，非数据手册事实）",
            "flash_origin/flash_len/ram_origin/ram_len": "SVD <memory> 块（有才写）",
        },
        "missing_forever": {
            "cpu_hz": "SVD 不含主频",
            "max_sysclk_hz": "SVD 不含主频上限",
            "pin.*": "SVD 不含封装引脚与复用表",
            "drivers.h/registers.c": "SVD 不含驱动行为",
            "board_verification": "没有板子",
        },
        "rule": "没有出处的硬件事实一个字都不写；缺的字段在 fields_missing 里点名，绝不用同族值套。",
    }
    man["summary"] = summarize(entries, man.get("vendors", {}))
    man["capable"] = sorted(e["package"] for e in entries if e.get("buildable"))
    man["capableNote"] = (
        "独立清单：**字段齐全且生成物能编译**的社区包（在官方能力矩阵 spec/capabilities.json 之外）。"
        "「字段齐全」= `[chip]` 的 target / cpu / flash / ram 全都有出处（全部来自包内 SVD）。"
        "本批非空，靠的是 `<memory>` 的三种写法都能解析（TI 的 `<baseAddress>`＋"
        "`<addressBlock><size>`、CMSIS-SVD 1.3 的属性式 `start`/`size`）；"
        "只有 SVD 里**真给了**名叫 `FLASH`/`RAM` 的内存块、且生成的 C 头能过 `cc` 的包才在这里。"
        "AlifSemi 的 25 份虽然能解析，但它的代码存储叫 `MRAM`（不叫 `FLASH`）⇒ 不猜，不进本清单。"
    )
    man["extractedClean"] = sorted(
        e["package"] for e in entries if e.get("generated") and not e.get("fields_unparsed")
    )
    man["extractedCleanNote"] = (
        "SVD 里**有的**字段被完整提取进包的清单（未含 fields_unparsed 非空的那几个）。"
        "它与 `capable` 是两件事：这里只说「SVD 给的都拿到了」，不说「芯片事实齐全」。"
    )
    # 导入过程暴露的**生成器缺口**：逐条记录，点名到包与修法（这就是真实语料的价值）。
    gen = [e for e in entries if e.get("generated")]
    gaps: list[dict] = []
    ti_mem = [
        e["package"]
        for e in entries
        if not e.get("generated") and "非法数字" in e.get("skip_reason", "")
    ]
    if ti_mem:
        gaps.append(
            {
                "id": "memory-child-element-forms",
                "where": "crates/zl-svd/src/lib.rs 的 parse_svd（<memory> 解析）",
                "symptom": "52 份 TexasInstruments SVD 报 `error[E8001]: 解析 SVD 失败：非法数字：`（字段为空），"
                "于是这 52 个包没有生成 —— 而它们**正是全语料唯一带子元素式 `<memory>` 的 52 份**。",
                "cause": "TI 的 `<memory>` 用 `<baseAddress>` + `<addressBlock><size>`，"
                "生成器只认 `<address>` + `<size>`；AlifSemi 的 25 份用 CMSIS-SVD 1.3 的属性式 "
                "`<memory name=… start=… size=… />`，也没被认。",
                "fix": "`parse_svd` 的内存解析接受三种写法：`<address>`/`<baseAddress>`、"
                "`<size>`/`<addressBlock><size>`、属性式 `start`/`size`；改完跑 "
                "`python3 tools/import-cmsis-svd.py --regen`（这 52 个还会被重新生成，"
                "`fields_unparsed` 应清空、`capable` 清单应出现 52 条）。",
                "affected": ti_mem[:6] + (["…"] if len(ti_mem) > 6 else []),
                "count": len(ti_mem),
            }
        )
    bad = [e for e in gen if not e.get("headers_compile")]
    if bad:
        gaps.append(
            {
                "id": "generated-c-header-does-not-compile",
                "where": "crates/zl-svd/src/lib.rs 的 generate_registers_h",
                "symptom": str(len(bad)) + " 个包生成的 `registers.h` **过不了 C 编译器**（本流水线逐包用 `cc -fsyntax-only` 核过）。",
                "cause": "两类：① 同偏移别名 union 里出现重名成员（`member of anonymous union redeclares`）；"
                "② `<dim>`/占位符没展开，生成了字面量 `[%s]`。",
                "affected": [e["package"] for e in bad],
                "count": len(bad),
            }
        )
    derived = [
        e["package"]
        for e in entries
        if not e.get("generated") and "derivedFrom" in e.get("skip_reason", "")
    ]
    if derived:
        gaps.append(
            {
                "id": "derivedFrom-missing-parent",
                "where": "crates/zl-svd/src/lib.rs 的 derivedFrom 解析",
                "symptom": "1 份 SVD 的 `<interrupt>` 写了 `derivedFrom` 指向不存在的外设，生成直接失败。",
                "fix": "`derivedFrom` 找不到父节点时应**跳过该节点并给警告**，而不是整个包生成失败。",
                "affected": derived,
                "count": len(derived),
            }
        )
    no_cpu = [
        e["package"] for e in entries if not e.get("generated") and "无 <cpu>" in e.get("skip_reason", "")
    ]
    if no_cpu:
        gaps.append(
            {
                "id": "svd-without-cpu",
                "where": "语料侧（不是生成器缺陷）",
                "symptom": str(len(no_cpu)) + " 份 SVD 没有 `<cpu>` 段 ⇒ 无法确定指令集，**按规矩不生成**。",
                "fix": "要么补数据手册出处的 `--target`（`zl svd … --target zhul/cortex-m3`），"
                "要么就保持缺（本清单如实记 skip_reason）。",
                "affected": no_cpu[:6] + (["…"] if len(no_cpu) > 6 else []),
                "count": len(no_cpu),
            }
        )
    man["generatorGaps"] = gaps
    # 生成器的指纹：社区包是**生成物**，`zl svd` 改了就得重新生成。
    # 记下来，门禁就能在「包是旧生成器产的」时点出来（不是错误，是提醒跑 --regen）。
    man["generator"] = {
        "zl_sha256": (sha256_file(ZL) if ZL.is_file() else ""),
        "zl_mtime": (int(ZL.stat().st_mtime) if ZL.is_file() else 0),
        "regenCommand": "python3 tools/import-cmsis-svd.py --regen",
        "note": "社区包是 zl svd 的生成物：生成器一改，这些包就要用 --regen 重新生成（不是手写代码）。",
    }
    tmp = MANIFEST.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(man, ensure_ascii=False, indent=1, sort_keys=False) + "\n", encoding="utf-8")
    os.replace(tmp, MANIFEST)


def summarize(entries: list[dict], vendors: dict) -> dict:
    missing_counts: dict[str, int] = {}
    disputed_counts: dict[str, int] = {}
    unparsed_counts: dict[str, int] = {}
    skip_reasons: dict[str, int] = {}
    for e in entries:
        if not e.get("generated"):
            reason = e.get("skip_reason", "?")
            skip_reasons[reason] = skip_reasons.get(reason, 0) + 1
            continue
        # 缺字段计数只统计**真的生成了的包**（跳过的那些没有包，混进来会虚高）
        for f in e.get("fields_missing", []):
            missing_counts[f] = missing_counts.get(f, 0) + 1
        for f in e.get("fields_disputed", []):
            disputed_counts[f] = disputed_counts.get(f, 0) + 1
        for f in e.get("fields_unparsed", []):
            unparsed_counts[f] = unparsed_counts.get(f, 0) + 1
    generated = [e for e in entries if e.get("generated")]
    return {
        "svdFiles": len(entries),
        "generated": len(generated),
        "skipped": len(entries) - len(generated),
        "fieldsComplete": sum(1 for e in generated if e.get("fields_complete")),
        "svdCheckOk": sum(1 for e in generated if e.get("svd_check")),
        "headersCompileOk": sum(1 for e in generated if e.get("headers_compile")),
        "zlPkgCheckOk": sum(1 for e in generated if e.get("zl_pkg_check")),
        "buildable": sum(1 for e in generated if e.get("buildable")),
        "missingCounts": dict(sorted(missing_counts.items())),
        "disputedCounts": dict(sorted(disputed_counts.items())),
        "unparsedCounts": dict(sorted(unparsed_counts.items())),
        "bytesVendored": 0,
        "skipReasons": dict(sorted(skip_reasons.items())),
        "vendorsDone": sorted(vendors.keys()),
    }


# ── 单个包的生成 ──
def package_dir(vendor_ns: str, model: str) -> Path:
    return COMMUNITY / vendor_ns / model


def existing_package_names() -> dict[str, list[str]]:
    """`packages/`（社区层之外）与 `examples/` 里已经用掉的包名。

    社区包的命名空间就是厂商名，**可能与官方线撞名**（例如官方线后来也加了
    `st/stm32f401`）。撞上不报错，但要在清单里点名，免得用户以为两份包是同一个东西。
    """
    out: dict[str, list[str]] = {}
    for base in ("packages", "examples"):
        root = ROOT / base
        if not root.is_dir():
            continue
        for man in sorted(root.rglob("zl.toml")):
            if "community" in man.parts:
                continue
            m = re.search(r'^\s*name\s*=\s*"([^"]+)"', man.read_text(encoding="utf-8"), re.M)
            if m:
                out.setdefault(m.group(1), []).append(man.parent.relative_to(ROOT).as_posix())
    return out


def model_name(stem: str) -> str:
    return re.sub(r"[^a-z0-9_-]", "-", stem.lower())


def vendor_namespace(vendor: str) -> str:
    if vendor in VENDOR_NS_ALIAS:
        return VENDOR_NS_ALIAS[vendor]
    return re.sub(r"[^a-z0-9_.-]", "-", vendor.lower())


def chip_missing(entry: dict) -> list[str]:
    """`chip.toml` 层面缺的字段（驱动实现与上板验证不是芯片字段）。"""
    return [f for f in entry.get("fields_missing", []) if f not in NON_CHIP_MISSING]


def build_entry(
    *,
    source: str,
    vendor: str,
    repo_path: str,
    svd_basename: str,
    svd_sha: str,
    facts: dict,
    license_info: dict,
) -> dict:
    vendor_ns = vendor_namespace(vendor)
    stem = svd_basename[:-4] if svd_basename.lower().endswith(".svd") else svd_basename
    model = model_name(stem)
    pkg = vendor_ns + "/" + model
    entry: dict = {
        "vendor": vendor_ns,
        "vendor_dir": vendor,
        "model": model,
        "package": pkg,
        "dir": "packages/community/" + vendor_ns + "/" + model,
        "generated": False,
        "source": source,
        "svd_repo": SOURCES[source]["repo"],
        "svd_path": repo_path,
        "svd_file": "packages/community/" + vendor_ns + "/" + model + "/vendor/" + svd_basename,
        "svd_url": raw_url(source, repo_path),
        "svd_ref": SOURCES[source]["ref"],
        "svd_ref_kind": SOURCES[source]["ref_kind"],
        "svd_sha256": svd_sha,
        "license": license_info["license"],
        "license_source": license_info.get("license_source", ""),
        "license_excerpt": license_info.get("license_excerpt", ""),
        "license_kind": license_info.get("license_kind", ""),
        "license_vendor_dir": license_info.get("license_vendor_dir", ""),
        "license_vendor_dir_source": license_info.get("license_vendor_dir_source", ""),
        "device_name": facts["device"],
        "cpu_from_svd": facts["cpu"],
        "fpu_present_svd": facts["fpu_present"],
        "svd_memory_blocks": facts["memories"],
        "svd_memory_blocks_attributes": facts.get("memories_attributes", []),
    }
    target, fpu_source, disputed = select_target(facts["cpu"], facts["fpu_present"])
    if target is None:
        entry["skip_reason"] = fpu_source
        entry["fields_present"] = []
        entry["fields_missing"] = sorted(set(["cpu", "target"] + ALWAYS_MISSING + MEMORY_FIELDS))
        entry["fields_disputed"] = disputed
        entry["buildable"] = False
        return entry

    flash = memory_pick(facts["memories"], "FLASH")
    ram = memory_pick(facts["memories"], "RAM")
    present = ["target", "cpu"] + MACHINE_FIELDS
    missing = list(ALWAYS_MISSING)
    if flash is None:
        missing += ["flash_origin", "flash_len"]
    else:
        present += ["flash_origin", "flash_len"]
    if ram is None:
        missing += ["ram_origin", "ram_len"]
    else:
        present += ["ram_origin", "ram_len"]
    entry.update(
        {
            "target_package": target,
            "machine_facts_source": fpu_source,
            "fields_present": present,
            "fields_missing": sorted(missing),
            "fields_disputed": disputed,
            "has_flash_block": flash is not None,
            "has_ram_block": ram is not None,
        }
    )
    # `fields_unparsed`：SVD 里**有**、生成物里却**没有**的字段（生成器的解析缺口）。
    #
    # 判据收紧成"生成器**本该**写出这个字段却没写"：
    #   * `flash` 缺 + SVD 里**有名字含 FLASH 的块** → 解析缺口（以前属性式写法就是这一类）；
    #   * `ram` 缺 + SVD 里有名字含 RAM 的块（同样跳过 BACKUP）→ 解析缺口；
    #   * SVD 里**没有**叫 FLASH 的块（AlifSemi 把代码存储叫 `MRAM`、RAM 块叫 `SRAM0`）
    #     → 不是解析缺口，是 `fields_missing`（名字对不上就不猜它是 flash）。
    # 这样「三种 `<memory>` 写法都能解析」之后，`unparsed` 会清空；真出现解析缺口时仍会被抓住。
    unparsed: list[str] = []
    if flash is None and any("FLASH" in m["name"] for m in facts["memories"]):
        unparsed += ["flash_origin", "flash_len"]
    if ram is None:
        if any(
            "RAM" in m["name"] and "BACKUP" not in m["name"].upper()
            for m in facts["memories"]
        ):
            unparsed += ["ram_origin", "ram_len"]
    if unparsed:
        entry["fields_unparsed"] = sorted(set(unparsed))
        entry["fields_unparsed_reason"] = (
            "SVD 里有对应的 `<memory>` 块，生成物里却没有 flash/ram —— **这是生成器的"
            "解析缺口，不是缺出处**（原始内存块已记录在 svd_memory_blocks 里）；"
            "修生成器后跑 `--regen` 即可补上。"
        )
    return entry


def generate_package(entry: dict, force: bool, verify: bool) -> dict:
    """跑 `zl svd`，然后补 zl.toml / STATUS.md / SOURCE / chip.toml 的社区段。"""
    src_dir = COMMUNITY / entry["vendor"] / entry["model"]
    vendor_dir = src_dir / "vendor"
    vendor_dir.mkdir(parents=True, exist_ok=True)
    svd_name = entry["svd_path"].rsplit("/", 1)[-1]
    local_svd = vendor_dir / svd_name
    if entry["_downloaded"]:
        shutil.copyfile(entry["_tmp_svd"], local_svd)

    rel_svd = local_svd.relative_to(ROOT).as_posix()
    cmd = [
        str(ZL),
        "svd",
        rel_svd,
        "--name",
        entry["package"],
        "--license",
        entry["license"],
        "--target",
        entry["target_package"],
        "-o",
        "packages/community",
    ]
    proc = run(cmd)
    if proc.returncode != 0:
        out_lines = (proc.stdout + proc.stderr).strip().splitlines()
        first_err = next((ln for ln in out_lines if ln.startswith("error[")), None)
        entry["skip_reason"] = "zl svd 失败：" + (first_err or (out_lines[0] if out_lines else "?"))
        entry["generated"] = False
        # 生成失败时**不留半成品目录**（半成品会让门禁以为包存在）
        if src_dir.is_dir() and not (src_dir / "chip.toml").is_file():
            shutil.rmtree(src_dir, ignore_errors=True)
        return entry

    counts = re.search(r"（(\d+) 个外设 / (\d+) 条中断", proc.stdout)
    if counts:
        entry["peripherals"] = int(counts.group(1))
        entry["interrupts"] = int(counts.group(2))

    chip_path = src_dir / "chip.toml"
    chip_text = strip_pin_tail(chip_path.read_text(encoding="utf-8"))
    chip_path.write_text(chip_text + "\n" + community_section(entry), encoding="utf-8")

    gen_source = (src_dir / "SOURCE").read_text(encoding="utf-8")
    head = "\n".join(gen_source.splitlines()[:4]) + "\n"
    (src_dir / "SOURCE").write_text(head + source_body(entry), encoding="utf-8")

    (src_dir / "zl.toml").write_text(
        zl_toml(entry, entry["device_name"] + "：社区支持（SVD 生成的寄存器/中断映射，未验证上板）"),
        encoding="utf-8",
    )
    entry["generated"] = True
    if verify:
        verify_package(entry)
    (src_dir / "STATUS.md").write_text(status_md(entry), encoding="utf-8")
    return entry


def verify_package(entry: dict) -> None:
    """生成后立刻自检：`zl svd --check` + C 头语法检查 + 字段齐全性 + zl pkg check。"""
    src_dir = ROOT / entry["dir"]
    entry["svd_check"] = False
    entry["headers_compile"] = False
    entry["zl_pkg_check"] = False
    if "target_package" in entry:
        proc = run(
            [
                str(ZL),
                "svd",
                entry["svd_file"],
                "--name",
                entry["package"],
                "--target",
                entry["target_package"],
                "-o",
                "packages/community",
                "--check",
            ]
        )
        entry["svd_check"] = proc.returncode == 0
        if not entry["svd_check"]:
            entry["svd_check_detail"] = (proc.stderr or proc.stdout).strip().splitlines()[:3]
    cc = os.environ.get("CC", "cc")
    ok = True
    detail = ""
    for hdr in ("registers.h", "interrupts.h"):
        p = src_dir / hdr
        if not p.is_file():
            ok = False
            detail = hdr + " 不存在"
            break
        proc = run([cc, "-x", "c", "-fsyntax-only", "-std=gnu11", "-I", str(src_dir), str(p)])
        if proc.returncode != 0:
            ok = False
            detail = (proc.stderr or proc.stdout).strip().splitlines()[:2]
            break
    entry["headers_compile"] = ok
    if detail:
        entry["headers_compile_detail"] = detail
    entry["cc_used"] = cc
    proc = run([str(ZL), "pkg", "check", str(src_dir)])
    entry["zl_pkg_check"] = proc.returncode == 0
    if not entry["zl_pkg_check"]:
        entry["zl_pkg_check_detail"] = [
            ln for ln in (proc.stdout + proc.stderr).splitlines() if ln.startswith("error[")
        ][:3]
    entry["fields_complete"] = bool(
        entry.get("target_package")
        and entry.get("cpu_from_svd")
        and entry.get("has_flash_block")
        and entry.get("has_ram_block")
    )
    entry["buildable"] = bool(entry["fields_complete"] and entry["headers_compile"])


# ── 导入主流程 ──
def import_vendor(
    *,
    source: str,
    vendordir: str,
    paths: list[str],
    only: set[str],
    limit: int,
    force: bool,
    verify: bool,
    offline: bool,
    quiet: bool,
    cache: Path | None = None,
) -> list[dict]:
    svd_paths = sorted(p for p in paths if p.lower().endswith(".svd"))
    if only:
        svd_paths = [p for p in svd_paths if model_name(p.rsplit("/", 1)[-1][:-4]) in only]
    if limit:
        svd_paths = svd_paths[:limit]
    license_info = resolve_vendor_license(source, vendordir, paths, offline)
    if not quiet:
        log(
            "厂商 "
            + vendordir
            + "：SVD "
            + str(len(svd_paths))
            + " 份；许可证 = "
            + license_info["license"][:80]
        )
    entries: list[dict] = []
    tmpdir = Path(os.environ.get("TMPDIR", "/tmp")) / "zl-import-svd"
    tmpdir.mkdir(parents=True, exist_ok=True)
    for repo_path in svd_paths:
        stem = repo_path.rsplit("/", 1)[-1][:-4]
        model = model_name(stem)
        vendor_ns = vendor_namespace(vendordir)
        dst = package_dir(vendor_ns, model) / "vendor" / repo_path.rsplit("/", 1)[-1]
        downloaded = False
        tmp_svd = tmpdir / (vendor_ns + "__" + model + ".svd")
        if dst.is_file() and not force:
            svd_sha = sha256_file(dst)
            local = dst
        else:
            cached = (cache / vendordir / repo_path.rsplit("/", 1)[-1]) if cache else None
            if cached is not None and cached.is_file():
                # 本地缓存（例如并行 curl 预取的语料）：**仍然重算 SHA-256**，缓存只是省网络
                shutil.copyfile(cached, tmp_svd)
                svd_sha = sha256_file(tmp_svd)
                local = tmp_svd
                downloaded = True
            elif offline:
                if not quiet:
                    log("  跳过 " + stem + "：离线且包内与缓存里都没有 vendor SVD")
                continue
            else:
                try:
                    blob = http_get(raw_url(source, repo_path))
                except (urllib.error.URLError, urllib.error.HTTPError, OSError) as exc:
                    entries.append(
                        {
                            "vendor": vendor_ns,
                            "vendor_dir": vendordir,
                            "model": model,
                            "package": vendor_ns + "/" + model,
                            "dir": "packages/community/" + vendor_ns + "/" + model,
                            "generated": False,
                            "source": source,
                            "svd_path": repo_path,
                            "svd_url": raw_url(source, repo_path),
                            "svd_ref": SOURCES[source]["ref"],
                            "svd_ref_kind": SOURCES[source]["ref_kind"],
                            "svd_sha256": "",
                            "license": license_info["license"],
                            "skip_reason": "下载失败：" + str(exc)[:80],
                            "fields_present": [],
                            "fields_missing": sorted(ALWAYS_MISSING),
                            "buildable": False,
                        }
                    )
                    continue
                tmp_svd.write_bytes(blob)
                svd_sha = sha256_file(tmp_svd)
                local = tmp_svd
                downloaded = True
        svd_text = local.read_text(encoding="utf-8", errors="replace")
        facts = svd_facts(svd_text)
        entry = build_entry(
            source=source,
            vendor=vendordir,
            repo_path=repo_path,
            svd_basename=repo_path.rsplit("/", 1)[-1],
            svd_sha=svd_sha,
            facts=facts,
            license_info=license_for_file(svd_text, license_info),
        )
        entry["_downloaded"] = downloaded
        entry["_tmp_svd"] = str(tmp_svd)
        if entry["generated"] is False and entry.get("skip_reason"):
            if not quiet:
                log("  跳过 " + stem + "：" + entry["skip_reason"])
            entries.append(entry)
            continue
        entry = generate_package(entry, force=force, verify=verify)
        if entry.get("generated"):
            if not quiet:
                log(
                    "  ✓ "
                    + entry["package"]
                    + "（"
                    + str(entry.get("peripherals", "?"))
                    + " 外设 / "
                    + str(entry.get("interrupts", "?"))
                    + " 中断；"
                    + ("字段齐全且可编译" if entry.get("buildable") else "缺字段，未纳入可编译清单")
                    + "）"
                )
        else:
            if not quiet:
                log("  ✗ " + stem + "：" + entry.get("skip_reason", "?"))
        entries.append(entry)
    return entries


def cmd_import(args: argparse.Namespace) -> int:
    if not ZL.is_file():
        log("找不到 " + str(ZL) + "：先 `cargo build -q -p zl`")
        return 2
    path_files = args.paths or []
    if not path_files:
        log("要给 --paths <文件>（一行一个语料内路径；见本文件用法）")
        return 2
    by_vendor: dict[str, list[str]] = {}
    for pf in path_files:
        text = Path(pf).read_text(encoding="utf-8")
        for line in text.splitlines():
            line = line.strip()
            if not line or line.startswith("#"):
                continue
            parts = line.split("/")
            if len(parts) < 3:
                continue
            vendor = parts[1]
            if args.vendor and vendor not in args.vendor:
                continue
            by_vendor.setdefault(vendor, []).append(line)
    if not by_vendor:
        log("按 --paths/--vendor 过滤后没有任何语料路径")
        return 2
    man = load_manifest()
    done = {e["package"]: e for e in man.get("packages", [])}
    for vendor, paths in sorted(by_vendor.items()):
        entries = import_vendor(
            source=args.source,
            vendordir=vendor,
            paths=paths,
            only=set(args.only or []),
            limit=args.limit,
            force=args.force,
            verify=not args.no_verify,
            offline=args.offline,
            quiet=args.quiet,
            cache=(Path(args.cache) if args.cache else None),
        )
        for e in entries:
            done[e["package"]] = e
        used = existing_package_names()
        for e in entries:
            if e["package"] in used:
                e["name_used_elsewhere"] = used[e["package"]]
                log(
                    "  注意："
                    + e["package"]
                    + " 这个名字在社区层之外也用了（"
                    + " / ".join(used[e["package"]])
                    + "）—— 用户 import 时要看清是哪一份"
                )
        man.setdefault("vendors", {})[vendor] = {
            "namespace": vendor_namespace(vendor),
            # 目录级许可证（`data/<厂>/License*`）：可能为空/未核实 —— 那时逐文件看
            # 每条的 `license`（SVD 文件自身的 `<licenseText>` 优先）。
            "license": (entries[0].get("license_vendor_dir") or UNVERIFIED_LICENSE) if entries else UNVERIFIED_LICENSE,
            "licenseSource": (entries[0].get("license_vendor_dir_source", "") if entries else ""),
            "licenseExcerpt": (entries[0].get("license_excerpt", "") if entries else ""),
            "licenseKind": (entries[0].get("license_kind", "") if entries else ""),
            "fileLicenseKinds": sorted({e.get("license_kind", "") for e in entries if e.get("generated")}),
            "svdTotal": len([p for p in paths if p.lower().endswith(".svd")]),
            "generated": sum(1 for e in entries if e.get("generated")),
            "skipped": sum(1 for e in entries if not e.get("generated")),
        }
        man["packages"] = sorted(done.values(), key=lambda e: (e.get("vendor", ""), e.get("model", "")))
        save_manifest(man)
        log("已写 " + str(MANIFEST.relative_to(ROOT)) + "（厂商 " + vendor + " 完成）")
    s = man["summary"]
    log(
        "覆盖率：SVD "
        + str(s["svdFiles"])
        + " / 生成 "
        + str(s["generated"])
        + " / 字段齐全 "
        + str(s["fieldsComplete"])
        + " / 可编译 "
        + str(s["headersCompileOk"])
        + " / 跳过 "
        + str(s["skipped"])
    )
    return 0


# ── 只核对（离线；门禁的社区目录分支调用这里） ──
def check_community(svd_check: bool = False, quiet: bool = False) -> tuple[list[str], dict]:
    problems: list[str] = []

    def bad(msg: str) -> None:
        problems.append(msg)

    if not MANIFEST.is_file():
        return (["spec/community-packages.json 不存在（社区包必须登记）"], {})
    man = json.loads(MANIFEST.read_text(encoding="utf-8"))
    entries = man.get("packages", [])
    seen_dirs: set[str] = set()
    n_ok = n_gen = 0
    for e in entries:
        pkg = e.get("package", "?")
        rel = e.get("dir", "")
        d = ROOT / rel if rel else None
        if not e.get("generated"):
            reason = e.get("skip_reason", "")
            if not reason:
                bad(pkg + "：未生成却没写 skip_reason")
            if d is not None and d.exists():
                bad(pkg + "：清单说未生成，但目录存在（要么补生成要么删目录）")
            continue
        n_gen += 1
        if d is None or not d.is_dir():
            bad(pkg + "：清单说已生成，但目录不存在（" + rel + "）")
            continue
        seen_dirs.add(d.resolve().as_posix())
        # ① 目录结构
        for req in ("zl.toml", "chip.toml", "SOURCE", "STATUS.md", "registers.h", "interrupts.h"):
            if not (d / req).is_file():
                bad(pkg + "：缺 " + req)
        vdir = d / "vendor"
        svds = sorted(vdir.glob("*.svd")) if vdir.is_dir() else []
        if len(svds) != 1:
            bad(pkg + "：vendor/ 下的 .svd 应有且只有 1 份，实到 " + str(len(svds)))
        # ② SOURCE 四要素 + SHA-256 与包内文件一致
        src = (d / "SOURCE").read_text(encoding="utf-8") if (d / "SOURCE").is_file() else ""
        for label, needle in (
            ("URL", "https://raw.githubusercontent.com/"),
            ("ref", e.get("svd_ref", "?")),
            ("SHA-256", e.get("svd_sha256", "?")),
            ("许可证", "许可证："),
        ):
            if needle and needle not in src:
                bad(pkg + "：SOURCE 缺「" + label + "」（" + needle[:40] + "）")
        if svds:
            real = sha256_file(svds[0])
            if e.get("svd_sha256") and real != e["svd_sha256"]:
                bad(pkg + "：包内 SVD 的 SHA-256 与清单不一致（磁盘上被改过？）")
            if real not in src:
                bad(pkg + "：SOURCE 里的 SHA-256 与包内 SVD 实际值不一致")
        if e.get("license") and e["license"] not in src:
            bad(pkg + "：SOURCE 里的许可证与清单不一致")
        # ③ 没有编造字段：chip.toml 的键必须都在 fields_present 里；fields_missing 的键不许出现
        chip = (d / "chip.toml").read_text(encoding="utf-8") if (d / "chip.toml").is_file() else ""
        keys = chip_section_keys(chip)
        present = set(e.get("fields_present", []))
        missing = set(e.get("fields_missing", []))
        for k in sorted(keys - present - {"name"}):
            bad(pkg + "：chip.toml 有 `" + k + "`，但清单的 fields_present 里没有它（疑似编造字段）")
        for k in sorted(keys & missing):
            bad(pkg + "：chip.toml 写了 `" + k + "`，但清单说它缺出处（不许猜）")
        # chip.toml 的 [community] 段要如实列出缺字段
        com = community_section_values(chip)
        if sorted(com.get("missing", [])) != sorted(chip_missing(e)):
            bad(pkg + "：chip.toml 的 [community] missing 与清单 fields_missing（芯片字段）不一致")
        if sorted(com.get("unverified", [])) != sorted(e.get("fields_disputed", [])):
            bad(pkg + "：chip.toml 的 [community] unverified 与清单 fields_disputed 不一致")
        if com.get("svd_sha256") and com["svd_sha256"] != e.get("svd_sha256"):
            bad(pkg + "：chip.toml 的 [community] svd_sha256 与清单不一致")
        # ④ 从包内 SVD **重新推导** cpu / flash / ram，与 chip.toml 对照（最强的反编造证据）
        if svds:
            facts = svd_facts(svds[0].read_text(encoding="utf-8", errors="replace"))
            derived = derive_chip_facts(facts)
            if e.get("cpu_from_svd") != derived["cpu"]:
                bad(pkg + "：清单里的 cpu 与包内 SVD 不一致")
            for key, val in derived["chip"].items():
                if chip_value(chip, key) != val:
                    bad(
                        pkg
                        + "：chip.toml 的 `"
                        + key
                        + "` 与包内 SVD 推导值不一致（SVD 说 "
                        + str(val)
                        + "）"
                    )
            if e.get("target_package") != derived["target"][0]:
                bad(pkg + "：清单里的 target 与 SVD 的 <cpu> 推导结果不一致")
        # ⑤ 可选：生成器自洽（慢，默认不在门禁里跑）
        if svd_check:
            proc = run(
                [
                    str(ZL),
                    "svd",
                    e.get("svd_file", ""),
                    "--name",
                    pkg,
                    "--target",
                    e.get("target_package", ""),
                    "-o",
                    "packages/community",
                    "--check",
                ]
            )
            if proc.returncode != 0:
                bad(pkg + "：zl svd --check 不过（生成物与 SVD 不一致）")
        n_ok += 1
    # 目录里有没有清单没登记的包？
    if COMMUNITY.is_dir():
        for vdir in sorted(p for p in COMMUNITY.iterdir() if p.is_dir()):
            for pdir in sorted(p for p in vdir.iterdir() if p.is_dir()):
                if pdir.resolve().as_posix() not in seen_dirs:
                    bad(
                        pdir.relative_to(ROOT).as_posix()
                        + "：社区目录里的包没登记进 spec/community-packages.json"
                    )
    stats = {
        "registered": len(entries),
        "generated": n_gen,
        "ok": n_ok,
        "capable": len(man.get("capable", [])),
        "summary": man.get("summary", {}),
    }
    # 生成器漂移提醒（**不是错误**）：社区包是 `zl svd` 的生成物，生成器一改就得重新生成。
    recorded = (man.get("generator") or {}).get("zl_sha256", "")
    if recorded and ZL.is_file() and sha256_file(ZL) != recorded:
        stats["generator_drift"] = True
        if not quiet:
            log(
                "  提醒：target/debug/zl 与上次导入时不同（生成器升级过）——"
                "社区包是生成物，请跑 `python3 tools/import-cmsis-svd.py --regen` 让它们跟上"
                "（再跑一次 `--check` 会核对每包与 SVD 是否一致）。"
            )
    if not quiet:
        log(
            "社区包：登记 "
            + str(len(entries))
            + " 条（生成 "
            + str(n_gen)
            + "）；字段齐全且可编译 "
            + str(stats["capable"])
        )
    return problems, stats


def chip_section_keys(chip_text: str) -> set[str]:
    keys: set[str] = set()
    inside = False
    for line in chip_text.splitlines():
        t = line.strip()
        if t.startswith("["):
            inside = t == "[chip]"
            continue
        if not inside or not t or t.startswith("#") or "=" not in t:
            continue
        keys.add(t.split("=", 1)[0].strip())
    return keys


def community_section_values(chip_text: str) -> dict:
    """读 `[community]` 段的键值（只认字符串/字符串数组）。"""
    out: dict = {}
    inside = False
    for line in chip_text.splitlines():
        t = line.strip()
        if t.startswith("["):
            inside = t == COMMUNITY_SECTION_MARK
            continue
        if not inside or not t or t.startswith("#") or "=" not in t:
            continue
        k, v = t.split("=", 1)
        k, v = k.strip(), v.strip()
        if v.startswith("["):
            try:
                out[k] = json.loads(v)
            except json.JSONDecodeError:
                out[k] = []
        elif v.startswith('"'):
            try:
                out[k] = json.loads(v)
            except json.JSONDecodeError:
                out[k] = v.strip('"')
        else:
            out[k] = v
    return out


def chip_value(chip_text: str, key: str) -> int | None:
    for line in chip_text.splitlines():
        t = line.strip()
        if t.startswith("[") or t.startswith("#") or "=" not in t:
            continue
        k, v = t.split("=", 1)
        if k.strip() == key:
            v = v.strip().strip('"')
            return parse_num(v)
    return None


def derive_chip_facts(facts: dict) -> dict:
    """门禁侧的独立推导：SVD 事实 → chip.toml 应有的数字。"""
    flash = memory_pick(facts["memories"], "FLASH")
    ram = memory_pick(facts["memories"], "RAM")
    chip: dict[str, int] = {}
    if flash is not None:
        chip["flash_origin"] = flash["address"]
        chip["flash_len"] = flash["size"]
    if ram is not None:
        chip["ram_origin"] = ram["address"]
        chip["ram_len"] = ram["size"]
    target, _src, _d = select_target(facts["cpu"], facts["fpu_present"])
    return {"cpu": facts["cpu"], "target": (target, ""), "chip": chip}


def cmd_check(args: argparse.Namespace) -> int:
    problems, stats = check_community(svd_check=not args.fast, quiet=args.quiet)
    if problems:
        log("社区包门禁**失败**：")
        for p in problems:
            log("  ✗ " + p)
        return 1
    if not args.quiet:
        log(
            "社区包门禁通过：登记 "
            + str(stats["registered"])
            + " 条、生成 "
            + str(stats["generated"])
            + "、字段齐全且可编译 "
            + str(stats["capable"])
        )
    return 0


def cmd_regen(args: argparse.Namespace) -> int:
    """用**当前**的 `zl svd` 重新生成所有社区包（离线：用包内已存的 vendor SVD）。

    为什么需要：社区包是生成物。`zl svd` 一升级（例如开始生成 RCC 时钟使能位），
    旧包立刻与生成器不一致 —— `zl svd --check` 会报「生成后手改过」。
    这条命令是把整个社区层跟上生成器的唯一动作（**不许手工改生成物**）。
    """
    if not ZL.is_file():
        log("找不到 " + str(ZL) + "：先 `cargo build -q -p zl`")
        return 2
    man = load_manifest()
    entries = man.get("packages", [])
    n = 0
    for e in entries:
        if not e.get("generated"):
            continue
        if not (ROOT / e.get("svd_file", "")).is_file():
            log("  跳过 " + e["package"] + "：包内 vendor SVD 不在（" + e.get("svd_file", "") + "）")
            continue
        # 许可证也从包内 SVD 重算（文件自身 `<licenseText>` 优先；老条目用目录级兜底）
        fallback = {
            "license": e.get("license_vendor_dir") or e.get("license", ""),
            "license_source": e.get("license_vendor_dir_source") or e.get("license_source", ""),
            "license_excerpt": e.get("license_excerpt", ""),
            "license_kind": e.get("license_kind", ""),
        }
        svd_text = (ROOT / e["svd_file"]).read_text(encoding="utf-8", errors="replace")
        fresh = license_for_file(svd_text, fallback)
        for k in ("license", "license_source", "license_excerpt", "license_kind",
                  "license_vendor_dir", "license_vendor_dir_source"):
            e[k] = fresh.get(k, "")
        e["_downloaded"] = False
        e["_tmp_svd"] = ""
        e = generate_package(e, force=False, verify=not args.no_verify)
        n += 1
        if not e.get("generated"):
            log("  ✗ " + e["package"] + "：" + e.get("skip_reason", "?"))
        elif not args.quiet and n % 50 == 0:
            log("  已重生成 " + str(n) + " 个…")
    man["packages"] = sorted(entries, key=lambda x: (x.get("vendor", ""), x.get("model", "")))
    save_manifest(man)
    log(
        "已用当前生成器重新生成 "
        + str(n)
        + " 个社区包；`zl svd --check` 一致 "
        + str(man["summary"]["svdCheckOk"])
        + " / "
        + str(man["summary"]["generated"])
    )
    return 0


def cmd_summary(args: argparse.Namespace) -> int:
    man = load_manifest()
    s = man.get("summary", {})
    log("== 覆盖率 ==")
    log("SVD 文件总数: " + str(s.get("svdFiles", 0)))
    log("生成成功:     " + str(s.get("generated", 0)))
    log("跳过:         " + str(s.get("skipped", 0)))
    log("字段齐全:     " + str(s.get("fieldsComplete", 0)))
    log("--check 一致: " + str(s.get("svdCheckOk", 0)))
    log("C 头可编译:   " + str(s.get("headersCompileOk", 0)))
    log("zl pkg 合规:  " + str(s.get("zlPkgCheckOk", 0)))
    log("可编译清单:   " + str(s.get("buildable", 0)))
    log("缺字段计数:")
    for k, v in s.get("missingCounts", {}).items():
        log("  " + str(k) + ": " + str(v))
    log("跳过原因:")
    for k, v in s.get("skipReasons", {}).items():
        log("  " + str(v) + " × " + str(k))
    log("厂商:")
    for v, info in sorted(man.get("vendors", {}).items()):
        log(
            "  "
            + v
            + ": SVD "
            + str(info.get("svdTotal"))
            + " / 生成 "
            + str(info.get("generated"))
            + " / 跳过 "
            + str(info.get("skipped"))
            + " / 许可证 "
            + str(info.get("license", ""))[:60]
        )
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="CMSIS-SVD 语料 → 社区支持包（packages/community/）")
    ap.add_argument("--paths", action="append", default=[], help="语料路径清单文件（一行一个路径）")
    ap.add_argument("--vendor", action="append", default=[], help="只处理这些厂商目录")
    ap.add_argument("--only", action="append", default=[], help="只处理这些型号（归一化后的名字）")
    ap.add_argument("--source", default="cmsis-svd-data", choices=sorted(SOURCES))
    ap.add_argument("--limit", type=int, default=0, help="每个厂商最多处理几份（调试用）")
    ap.add_argument("--force", action="store_true", help="重下并重新生成（默认：包内已有 SVD 就复用）")
    ap.add_argument("--offline", action="store_true", help="不许联网（缺的文件直接跳过）")
    ap.add_argument(
        "--cache",
        default="",
        help="本地语料缓存目录（按 `<厂商目录>/<文件名>` 找：全语料里有 89 个文件名跨厂商重名，"
        "扁平缓存会把 Fujitsu 的文件当成 Spansion 的。命中仍重算 SHA-256）",
    )
    ap.add_argument("--no-verify", action="store_true", help="跳过逐包自检（zl svd --check 等）")
    ap.add_argument("--check", action="store_true", help="只核对（离线）：结构 / SOURCE / 无编造字段 / 与 SVD 一致")
    ap.add_argument("--fast", action="store_true", help="配 --check：跳过 `zl svd --check`（门禁用）")
    ap.add_argument("--summary", action="store_true", help="打印覆盖率数字")
    ap.add_argument("--regen", action="store_true", help="用当前的 zl svd 重新生成所有已导入的社区包（离线）")
    ap.add_argument("--quiet", action="store_true", help="少说话")
    args = ap.parse_args()
    if args.summary:
        return cmd_summary(args)
    if args.regen:
        return cmd_regen(args)
    if args.check:
        return cmd_check(args)
    return cmd_import(args)


if __name__ == "__main__":
    sys.exit(main())
