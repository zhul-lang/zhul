#!/usr/bin/env python3
"""把 esp-idf 头文件的 **#include 闭包**落进芯片包的 `vendor/idf/include/`。

为什么需要这个脚本：`vendor/idf/include/` 是按 esp-idf 的 `-iwithprefixbefore` 布局放的
（`<组件>/<子路径>/…`，见 `vendor/idf/incdirs.txt`），而"某个头文件到底要连带哪些头"
只能由 `#include` 关系算出来。手工挑一定会漏（本项目真实发生过：`nvs_flash.h` 需要
`esp_partition.h`，`esp_partition.h` 又要 `esp_flash.h`…）。

输入是**固定 ref** 的同一个仓库（与组件归档同源，见 `vendor/idf/SOURCE`）：
`espressif/esp32-arduino-libs@1a029d52a9cbc5863b00d0316124d79be1de2922`。
远端文件清单来自 GitHub 的 git tree API（`esp32c3/include` 子树，2229 个 blob）——
**清单本身只用来"按名字找路径"**，落盘的每个文件都是逐字节抓的。

用法：
  python3 tools/fetch-idf-includes.py                # 补齐闭包（幂等，已有的不重下）
  python3 tools/fetch-idf-includes.py --list         # 只打印缺哪些

`--tree-json <路径>` 可以喂一份本地缓存的文件清单（离线跑时用）：格式与
`GET /repos/{owner}/{repo}/git/trees/{sha}?recursive=1` 的响应相同。
"""

from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REF = "1a029d52a9cbc5863b00d0316124d79be1de2922"

# 每颗芯片：`esp32<chip>/include` 子树的 tree sha（同一 commit，`GET /contents/esp32<chip>`
# 里 `include` 那一项的 sha）+ 下载基址。
CHIPS: dict[str, dict] = {
    "esp32c3": {
        "tree": "8e29c26baa17556809eecd5ff26d5f93f01eb14a",
        "whole_dirs": [],
        "base": f"https://cdn.jsdelivr.net/gh/espressif/esp32-arduino-libs@{REF}/esp32c3/include/",
    },
    "esp32c6": {
        # `https://api.github.com/repos/espressif/esp32-arduino-libs/contents/esp32c6?ref=<REF>`
        # 里 `include` 的 `sha`
        "tree": "2828a8b9ef38fbcdc01678bb24d9803930826f3c",
        # **整目录**入库（不走闭包）：lwIP 的头是**两层同名**的（`lwip/include/lwip/sockets.h`
        # 是一层 `#include_next` 的转发壳，真正的内容在 `lwip/lwip/src/include/lwip/sockets.h`），
        # 而闭包按"名字"去重 —— 只会收下转发壳，`#include_next` 找不到本体。
        # 这里把 lwIP 的头**整棵**收下（两层都在，搜索顺序里各自就位）。
        "whole_dirs": [
            "lwip/include/",
            "lwip/lwip/src/include/",
            "lwip/port/include/",
            "lwip/port/freertos/include/",
            "lwip/port/esp32xx/include/",
        ],
        # jsdelivr 对 esp32c6/include 的批量抓取会回 403（限流）；raw.githubusercontent
        # 是同一个 commit 的同一份字节（sha 由 git tree 固定），所以 C6 走 raw。
        "base": f"https://raw.githubusercontent.com/espressif/esp32-arduino-libs/{REF}/esp32c6/include/",
    },
}

# 需要闭包的**种子**：就是本仓库的 C 源里真正 include 的那几个 IDF 公开头
# （`packages/chip/espressif/esp32c3/wifi.c` 与 `vendor/idf/src/*.S`）。
SEEDS = [
    "esp_err.h",
    "esp_wifi.h",
    "esp_event.h",
    "esp_netif.h",
    "nvs.h",
    "nvs_flash.h",
    "esp_timer.h",
    "esp_partition.h",
    "freertos/FreeRTOS.h",
    "freertos/task.h",
    "freertos/event_groups.h",
    # lwIP 的 socket 面（`examples/wifi-ap-c6` 的 HTTP 服务端走它：accept/recv/send）。
    # 以前没有这条种子，因为那时没有谁 include 过它。
    "lwip/sockets.h",
    "lwip/netdb.h",
]


def source_seeds(chip: str) -> list[str]:
    """从**本仓库的 C 源**里再取一批种子（`#include <...>` 的名字）。

    为什么要自动扫：种子是"闭包的入口"，手写一张表就会漏（加了 `lwip/sockets.h` 到
    wifi.c 却忘了加进 SEEDS ⇒ 头文件没 vendor ⇒ 编译期在用户机器上报缺头）。
    扫描范围是芯片包**目录下所有 `*.c`**（`wifi.c` / `bt.c` / `ieee802154.c` /
    `registers.c` …）与 `vendor/idf/src/**`（本仓库自己的 C 源；预编译归档的头文件
    依赖不在其中，那些由 `incdirs.txt` 的搜索顺序兜住）。

    以前这里写死 `[wifi.c, registers.c]` —— 加 `bt.c` / `ieee802154.c` 时就会漏掉
    `esp_bt.h` / `esp_ieee802154.h` 两个种子（头文件不进 vendor ⇒ 在用户机器上编译期
    才发现）。改成通配之后，新增芯片包 C 源不需要再改这个脚本。
    """
    chip_dir = ROOT / f"packages/chip/espressif/{chip}"
    cands = sorted(chip_dir.glob("*.c")) + [chip_dir / "registers.c"]
    src = chip_dir / "vendor/idf/src"
    if src.is_dir():
        cands += sorted(p for p in src.rglob("*") if p.suffix in (".c", ".h", ".S"))
    names: list[str] = []
    for f in cands:
        if not f.is_file():
            continue
        for dep in INC_RE.findall(f.read_text(errors="replace")):
            if dep not in names:
                names.append(dep)
    return names

INC_RE = re.compile(r'^\s*#\s*include\s*[<"]([^>"]+)[>"]', re.M)

# `#include_next "x"`：esp-idf 用它做"芯片层覆盖通用层"的转发壳（`hal/esp32c6/include/hal/
# efuse_hal.h` → `hal/include/hal/efuse_hal.h`）。它**不是** `#include` 的拼写变体 ——
# 语义是"从下一个 `-I` 目录继续搜"，所以单独一条正则、单独一条解析规则。
INC_NEXT_RE = re.compile(r'^\s*#\s*include_next\s*[<"]([^>"]+)[>"]')


def deps_of(path: Path) -> list[tuple[str, bool]]:
    """一个头文件的依赖列表：`(名字, 是否 include_next)`。

    按行扫（两个正则都带 `^`）：先试 `include_next` 再试 `include` —— 后者会匹配前者的
    前缀，顺序反了就把 `include_next` 当成普通 `include` 处理（= 又回到"只收转发壳"的 bug）。
    """
    out: list[tuple[str, bool]] = []
    for line in path.read_text(errors="replace").splitlines():
        m = INC_NEXT_RE.match(line)
        if m:
            out.append((m.group(1), True))
            continue
        m = INC_RE.match(line)
        if m:
            out.append((m.group(1), False))
    return out


def file_list(tree: str, chip: str) -> set[str]:
    """该芯片 `include/` 子树的文件清单（**只用来按名字找路径**）。

    缓存文件**按芯片分开**：以前只有 `/tmp/idf-tree-include.json` 一份，跑第二颗芯片时
    会读到上一颗的清单 —— 于是 `soc/esp32c6/...` 一个都解析不到，闭包"收敛"在一份
    错误的清单上（真实事故：C6 的 `soc/soc.h` 因此没进 vendor，编译期缺头）。
    """
    local = Path(f"/tmp/idf-tree-include-{chip}.json")
    if local.is_file():
        text = local.read_text()
        if text.lstrip().startswith("{"):
            d = json.loads(text)
            return {t["path"] for t in d["tree"] if t["type"] == "blob"}
        # 也接受**一行一个路径**的纯文本清单（`git ls-tree -r HEAD --name-only esp32c6/include`
        # 的输出减去前缀）—— GitHub 的 tree API 有 60 次/小时的匿名限流，离线时用 git 取。
        rows = [l.strip() for l in text.splitlines() if l.strip()]
        prefix = f"{chip}/include/"
        return {r[len(prefix):] if r.startswith(prefix) else r for r in rows}
    url = f"https://api.github.com/repos/espressif/esp32-arduino-libs/git/trees/{tree}?recursive=1"
    d = json.loads(urllib.request.urlopen(url, timeout=120).read())
    return {t["path"] for t in d["tree"] if t["type"] == "blob"}


def chip_arg() -> str:
    if "--chip" not in sys.argv:
        return "esp32c3"
    i = sys.argv.index("--chip")
    if i + 1 >= len(sys.argv) or sys.argv[i + 1] not in CHIPS:
        raise SystemExit(f"--chip 只能是 {sorted(CHIPS)}（收到 {sys.argv[i + 1:]!r}）")
    return sys.argv[i + 1]


def main() -> int:
    chip = chip_arg()
    idf = ROOT / f"packages/chip/espressif/{chip}/vendor/idf"
    inc = idf / "include"
    files = file_list(CHIPS[chip]["tree"], chip)
    dirs = [l.strip().rstrip("/") for l in (idf / "incdirs.txt").read_text().splitlines() if l.strip()]

    def dir_index(p: str) -> int:
        """`p`（`include/` 下的相对路径）能被哪个 `-I` 目录解析到 —— 返回**最长匹配**的下标。

        为什么需要它：`#include_next` 的语义是"从**当前头所在目录之后**继续搜"。
        没有这个下标就只会在第一个同名头上原地打转。
        """
        best = -1
        for i, d in enumerate(dirs):
            if p.startswith(d + "/"):
                if best < 0 or len(d) > len(dirs[best]):
                    best = i
        return best

    def resolve(name: str, includer: str | None, is_next: bool = False) -> str | None:
        # 已经是**完整路径**（整目录那批就是这样喂进来的）：直接用。
        if name in files:
            return name
        if includer:
            d = os.path.dirname(includer)
            cand = os.path.normpath(f"{d}/{name}" if d else name)
            if cand in files:
                return cand
        # `#include_next`：跳过 includer 自己所在的那一层，从下一个 `-I` 目录继续搜。
        # 真实形状：`hal/esp32c6/include/hal/efuse_hal.h` 是一层 `#include_next` 转发壳，
        # 本体在 `hal/include/hal/efuse_hal.h`。以前这里只按 INC_RE 找 `#include`，
        # `include_next` 一行都没被走 ⇒ 本体永远不进 vendor ⇒ 编译期才在用户机器上报
        # `'hal/efuse_hal.h' file not found`（本轮 BT 头闭包就是这样撞上的）。
        start = dir_index(includer) + 1 if (is_next and includer) else 0
        for d in dirs[start:]:
            p = os.path.normpath(f"{d}/{name}" if d else name)
            if p in files:
                return p
        return None

    # `seen` 存**解析后的路径**，不是 include 的**名字**。
    #
    # 这条区别是 `#include_next` 成立的前提：`hal/efuse_hal.h` 这个名字对应两个文件
    # （转发壳 + 本体），按名字去重会把本体直接跳过 —— 症状是"闭包显示完整，编译期缺头"。
    # 按路径去重之后，同名两层各自进闭包（与 `whole_dirs` 那条注释里 lwIP 的坑同一个根因）。
    seen: set[str] = set()
    external: set[str] = set()
    missing: list[str] = []
    seeds = list(SEEDS) + [n for n in source_seeds(chip) if n not in SEEDS]

    def walk(stack: list[tuple[str, str | None, bool]]) -> None:
        while stack:
            name, includer, is_next = stack.pop()
            p = resolve(name, includer, is_next)
            if p is None:
                external.add(name)
                continue
            if p in seen:
                continue
            path = inc / p
            if not path.is_file():
                # **别记进 `seen`**：文件还没落盘时记了，下一轮就不会再走它的
                # `#include`（真实事故：`lwipopts.h` 里的 `esp_task.h` 因此永远进不了闭包）。
                if p not in missing:
                    missing.append(p)
                continue
            seen.add(p)
            for dep, dep_next in deps_of(path):
                stack.append((dep, p, dep_next))

    walk([(s, None, False) for s in seeds])
    # 整目录（见 CHIPS 里的 `whole_dirs`）：闭包之外的"同名两层"头，整棵收下。
    # **收下之后还要把它们的 `#include` 也走一遍**（否则整目录里的头引入的依赖 --
    # 例：`lwipopts.h` 引入 `esp_task.h` -- 永远进不了闭包，编译期才炸）。
    whole: list[str] = []
    for d in CHIPS[chip].get("whole_dirs") or []:
        whole += sorted(p for p in files if p.startswith(d))
    for p in whole:
        if not (inc / p).is_file() and p not in missing:
            missing.append(p)
    for _ in range(8):
        todo = [(p, None, False) for p in whole if p not in seen]
        if not todo:
            break
        walk(todo)
        for p in missing:
            if p not in whole:
                whole.append(p)
    if "--list" in sys.argv:
        for p in sorted(missing):
            print(p)
        print(f"# 已 vendor {len(seen) - len(missing)} 个，缺 {len(missing)} 个；"
              f"非 IDF 头 {len(external)} 个（应由 include/zl-libc 提供）", file=sys.stderr)
        return 0
    for p in sorted(missing):
        dst = inc / p
        dst.parent.mkdir(parents=True, exist_ok=True)
        print(f"抓 {p}")
        subprocess.run(["curl", "-sSf", "--max-time", "300", "-o", str(dst), CHIPS[chip]["base"] + p], check=True)
    if missing:
        print(f"补齐 {len(missing)} 个；它们都在 include 闭包里，重新跑一遍以确认收敛")
    else:
        print(f"闭包已完整（已 vendor {len(seen)} 个头）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
