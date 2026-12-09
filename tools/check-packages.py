#!/usr/bin/env python3
"""社区包门禁：仓库里**每一个包**都必须是合规的、且能真的编译。

分六层检查（对应 `spec/packages.md`）：

  A 结构合规   `zl pkg check <包目录>`——必填字段、命名、kind、必备文件、SOURCE、
               依赖声明、工具链版本要求（错误码 E9140–E9149）
  B 能编译     包里的 ZL 入口（`src/lib.zl` 或 `src/main.zl`）必须能过 `zl build`
               ——**"校验通过却编译不过"是最容易漏的一类问题**（曾经真实发生过：
               驱动包写了数组形参，`zl check` 过、`zl build` 报 E8002）
  C 无空壳      `packages/<kind>/<命名空间>/<名字>/` 下必须有 `zl.toml`；
               否则就是"占位目录"，会让使用者以为包已经存在
  D 白名单      `zl_pkg::standard::OFFICIAL_PACKAGES`（代码里的官方包白名单）
               必须与 `packages/` 下真实存在的官方包一致，避免两处脱节
  E 社区支持包  `packages/community/**`：另一套标准（结构 / SOURCE 四要素 / 无编造字段）
  F 种类一致    §2 的「目录段 = 清单 kind」：`kind` 必须在 §1 的种类表里，且标准布局
               `packages/<kind>/<命名空间>/<名字>/` 的那一段要与清单的 `kind` 相同。
               **允许值从 `spec/packages.md` §1 的表解析**，不在这里另抄一份列表
               （同一事实写两处就会漂移）。`packages/community/**` 不适用本层

用法：
  python3 tools/check-packages.py            全部检查
  python3 tools/check-packages.py --quiet    只报问题
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ZL = ROOT / "target/debug/zl"
STANDARD_RS = ROOT / "crates/zl-pkg/src/standard.rs"


def package_dirs() -> list[Path]:
    """所有含 `zl.toml` 的包目录（packages/ 与 examples/ 下）。

    **社区支持包（`packages/community/`）不在这里**：它们是「SVD 能给的字段 + 点名写缺」的
    低门槛层，`zl pkg check` 必然过不了（缺 `[pin.*]` / `flash_len` / `ram_len` —— 见 §E）。
    把它们混进 A/B 两层只会让门禁天天红，最后还是被无视。E 层单独查，标准不同。
    """
    out = []
    for base in (ROOT / "packages", ROOT / "examples"):
        if not base.is_dir():
            continue
        for manifest in sorted(base.rglob("zl.toml")):
            if "community" in manifest.parts:
                continue
            out.append(manifest.parent)
    return out


def community_packages() -> list[Path]:
    """`packages/community/<厂商>/<型号>/` 下有 `zl.toml` 的社区包目录。"""
    base = ROOT / "packages/community"
    if not base.is_dir():
        return []
    return [m.parent for m in sorted(base.rglob("zl.toml"))]


def placeholder_dirs() -> list[Path]:
    """`packages/<kind>/<ns>/<name>/` 下没有 zl.toml 的目录（空壳）。"""
    out = []
    base = ROOT / "packages"
    if not base.is_dir():
        return out
    for kind_dir in sorted(p for p in base.iterdir() if p.is_dir()):
        for ns_dir in sorted(p for p in kind_dir.iterdir() if p.is_dir()):
            for pkg_dir in sorted(p for p in ns_dir.iterdir() if p.is_dir()):
                if not (pkg_dir / "zl.toml").is_file():
                    out.append(pkg_dir)
    return out


def official_in_repo(code: set[str]) -> set[str]:
    """`packages/` 下**算官方包**的那些名字。

    两类都算：
      ① 使用保留命名空间（`zhul/`）的包 —— 它们**必须**登记进 `OFFICIAL_PACKAGES`；
      ② 名字已经写在 `OFFICIAL_PACKAGES` 里、而且仓库里真的有这个包（厂商命名空间也允许，
         例如 `maxim/ds3231`：官方维护的元器件驱动，名字仍按厂商命名空间）。
    第三方命名空间（如 `st/`）不登记也不受限；`OFFICIAL_PACKAGES` 里写了但仓库里没有的
    名字，仍然会被 D 层当成"白名单过期"抓出来。
    """
    names: set[str] = set()
    for manifest in sorted((ROOT / "packages").rglob("zl.toml")):
        text = manifest.read_text(encoding="utf-8")
        m = re.search(r'^\s*name\s*=\s*"([^"]+)"', text, flags=re.M)
        if m and (m.group(1).startswith("zhul/") or m.group(1) in code):
            names.add(m.group(1))
    return names


def official_in_code() -> set[str]:
    text = STANDARD_RS.read_text(encoding="utf-8")
    m = re.search(r"OFFICIAL_PACKAGES:\s*&\[&str\]\s*=\s*&\[(.*?)\];", text, flags=re.S)
    if not m:
        return set()
    return set(re.findall(r'"([^"]+)"', m.group(1)))


def zl_entry(pkg: Path) -> Path | None:
    for rel in ("src/lib.zl", "src/main.zl"):
        if (pkg / rel).is_file():
            return pkg / rel
    return None


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, capture_output=True, text=True, cwd=cwd)


def community_check(quiet: bool) -> tuple[list[str], dict]:
    """社区支持包（E 层）：**调用导入流水线里的同一份核对实现**。

    为什么复用而不是在这里重写一遍：社区层的核心规则是「没有编造字段」，它必须与
    **生成时的判据**（`tools/import-cmsis-svd.py` 的 `svd_facts` / `select_target` / `memory_pick`）
    逐字相同。两处各写一份，迟早一份松一份紧，松的那份就是漏网的口子。
    这里跑的是 `--fast` 形态：不调 `zl svd --check`（那是流水线自己每批跑的事；门禁要快）。
    """
    path = ROOT / "tools/import-cmsis-svd.py"
    if not path.is_file():
        return ([f"{path.relative_to(ROOT)} 不存在：社区包没有核对实现"], {})
    import importlib.util

    spec = importlib.util.spec_from_file_location("zl_import_cmsis_svd", path)
    if spec is None or spec.loader is None:
        return ([f"{path.relative_to(ROOT)} 无法加载"], {})
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    problems, stats = mod.check_community(svd_check=False, quiet=True)
    if not quiet and not problems:
        print(
            f"  ✓ 社区包 {stats.get('generated', 0)} 个（登记 {stats.get('registered', 0)} 条）："
            f"结构 / SOURCE 四要素 / 无编造字段"
        )
    return problems, stats


def manifest_kind(pkg: Path) -> str | None:
    """清单里的 `kind`（没有就返回 None —— §3 把它列为必填）。"""
    manifest = pkg / "zl.toml"
    if not manifest.is_file():
        return None
    text = manifest.read_text(encoding="utf-8")
    m = re.search(r'^\s*kind\s*=\s*"([^"]+)"', text, flags=re.M)
    return m.group(1) if m else None


def spec_kinds() -> list[str]:
    """`spec/packages.md` §1 那张表的 kind 列（**唯一来源**，这里不另抄一份）。

    表格行的形状是 `| \`chip\` | **芯片 / SoC**：… | … |`，所以只认「第一格是反引号包裹的
    全小写标识符」的行；表头（`| kind | 是什么 |`）与小节标题都不会被匹配到。
    """
    path = ROOT / "spec/packages.md"
    if not path.is_file():
        return []
    text = path.read_text(encoding="utf-8")
    m = re.search(r"^## 1 包的种类.*?$(.*?)^### ", text, flags=re.S | re.M)
    if not m:
        return []
    return re.findall(r"^\|\s*`([a-z][a-z0-9]*)`\s*\|", m.group(1), flags=re.M)


def kind_problems() -> list[str]:
    """F 层：§1 的种类表 + §2 的「目录段 = 清单 kind」。

    为什么这一层要单独查：`zl pkg check` 只校验 kind **是不是**已知种类（E9143），
    它不看目录（包可以放在任何路径下）。而 `packages/` 是**标准布局**，目录段是给读者与
    工具看的第二种身份 —— 两处不一致时（例如 `packages/protocol/…` 的清单写 `lib`）
    文档里「目录段 = kind」这句话就变成假的。`packages/community/**` 是社区支持包
    （另一套标准，E 层），不适用。
    """
    problems: list[str] = []
    kinds = spec_kinds()
    if not kinds:
        return [
            "spec/packages.md §1 的种类表解析不到：种类校验没有依据（grep '| `chip` |' 确认表还在）"
        ]
    for pkg in package_dirs():
        rel = pkg.relative_to(ROOT)
        kind = manifest_kind(pkg)
        if kind is None:
            problems.append(
                f"{rel}：清单里没有 `kind`（spec/packages.md §3 必填；没有它无法判定目录是否合规）"
            )
            continue
        if kind not in kinds:
            problems.append(
                f"{rel}：kind = \"{kind}\" 不在 spec/packages.md §1 的种类表里"
                f"（可用：{' / '.join(kinds)}）"
            )
        parts = rel.parts
        if parts and parts[0] == "packages" and len(parts) >= 2 and parts[1] != "community":
            seg = parts[1]
            if seg != kind:
                problems.append(
                    f"{rel}：目录段 `{seg}/` 与清单 kind = \"{kind}\" 不一致"
                    f"（spec/packages.md §2：标准布局是 <仓库>/<kind>/<命名空间>/<名字>/）"
                )
    return problems


def main() -> int:
    quiet = "--quiet" in sys.argv[1:]
    if not ZL.is_file():
        print(f"跳过：找不到 {ZL}（先 cargo build -p zl）")
        return 0

    problems: list[str] = []
    checked = built = 0

    # A 结构合规
    for pkg in package_dirs():
        proc = run([str(ZL), "pkg", "check", str(pkg)], ROOT)
        checked += 1
        if proc.returncode != 0:
            detail = (proc.stderr or proc.stdout).strip().splitlines()
            head = next((l for l in detail if l.startswith("error[")), detail[0] if detail else "?")
            rel = pkg.relative_to(ROOT)
            problems.append(f"{rel}：结构不合规 —— {head}")
        elif not quiet:
            print(f"  ✓ 结构 {pkg.relative_to(ROOT)}")

    # B 能编译（包自己的 ZL 入口）
    for pkg in package_dirs():
        entry = zl_entry(pkg)
        if entry is None:
            continue  # 纯芯片包（只有 chip.toml + C 头）没有 ZL 入口
        proc = run([str(ZL), "build", str(entry)], pkg)
        built += 1
        if proc.returncode != 0:
            rel = entry.relative_to(ROOT)
            first = (proc.stdout + proc.stderr).strip().splitlines()
            head = next((l for l in first if l.startswith("error[")), first[0] if first else "?")
            problems.append(f"{rel}：包能过校验但**编译不过** —— {head}")
        elif not quiet:
            print(f"  ✓ 编译 {entry.relative_to(ROOT)}")

    # C 无空壳
    for pkg in placeholder_dirs():
        problems.append(
            f"{pkg.relative_to(ROOT)}：目录里没有 zl.toml（空壳）——补一个合规清单，或删掉这个目录"
        )

    # D 白名单一致
    in_code = official_in_code()
    in_repo = official_in_repo(in_code)
    for name in sorted(in_repo - in_code):
        problems.append(
            f"官方包 `{name}` 在仓库里存在，但没登记进 OFFICIAL_PACKAGES"
            f"（crates/zl-pkg/src/standard.rs）——否则 `zl pkg check` 会把它当成占用保留命名空间"
        )
    for name in sorted(in_code - in_repo):
        problems.append(f"OFFICIAL_PACKAGES 里的 `{name}` 在 packages/ 下不存在（白名单过期）")

    # E 社区支持包（`packages/community/`）：**另一套标准**
    #
    # 这层只查三件事，而且**不要求能编译**（它们的 `[pin.*]`、`flash_len`、`ram_len`
    # 在 SVD 里根本没有出处，`zl pkg check` 必然不过 —— 硬要它们过就等于逼人编造）：
    #   ① 目录结构：zl.toml / chip.toml / SOURCE / STATUS.md / registers.h / interrupts.h / vendor/*.svd
    #   ② SOURCE 四要素：URL + ref(commit) + SHA-256（与包内 SVD 实测值一致）+ 许可证
    #   ③ **没有编造字段**：chip.toml 的键必须登记在 fields_present；fields_missing 的键不许出现；
    #      并从包内 vendor SVD **重新推导** cpu / flash / ram 与 chip.toml 对照
    # 逐包规则与覆盖率数字都在 spec/community-packages.json，由 tools/import-cmsis-svd.py 生成。
    community_problems, community_stats = community_check(quiet=quiet)
    problems.extend(community_problems)

    # F 种类一致（§1 的种类表 + §2 的「目录段 = 清单 kind」）
    f_problems = kind_problems()
    problems.extend(f_problems)
    if not quiet and not f_problems:
        print(
            f"  ✓ 种类 {len(spec_kinds())} 种（spec/packages.md §1）："
            f"每个包的 kind 都在表里、且标准布局的目录段与清单一致"
        )

    if problems:
        print("\n包门禁**失败**：")
        for p in problems:
            print(f"  ✗ {p}")
        return 1
    print(
        f"\n包门禁通过：{checked} 个包结构合规、{built} 个包能编译、无空壳目录、官方白名单一致；"
        f"社区支持包 {community_stats.get('generated', 0)} 个（登记 {community_stats.get('registered', 0)} 条）"
        f"结构/SOURCE/无编造字段三项合规、其中字段齐全且可编译 {community_stats.get('capable', 0)} 个"
        f"（社区层不要求能编译，见 spec/community-packages.json）。"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
