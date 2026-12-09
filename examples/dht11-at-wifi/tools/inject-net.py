#!/usr/bin/env python3
"""inject-net.py —— 把凭据与 Mac 的内网地址**从环境变量**烧进 `src/netcfg.zl`。

为什么需要它：本示例的 AT 驱动是纯 ZL，而 ZL 今天没有运行期字符串、也没有读环境变量
的内建；`zl build` 的构建期注入（`ZL_WIFI_SSID` → `-D` 宏）只服务 **C 侧**的 WiFi 栈。
所以"不把凭据写进仓库"在本示例落成：**入库的是一份全零 stub**，真值由本脚本生成。

环境变量：
    ZL_WIFI_SSID   AP 的 SSID（必填，≤32 字节）
    ZL_WIFI_PASS   AP 的密码（必填，≤64 字节）
    ZL_SINK_HOST   Mac 的 LAN IP 或主机名（必填；用 `ipconfig getifaddr en0` 取）
    ZL_SINK_PORT   Mac 侧 at-sink.py 的端口（缺省 5555）

用法：
    ZL_WIFI_SSID='…' ZL_WIFI_PASS='…' \\
    ZL_SINK_HOST="$(ipconfig getifaddr en0)" ZL_SINK_PORT=5555 \\
      python3 examples/dht11-at-wifi/tools/inject-net.py

**注意**：重写后的 `src/netcfg.zl` 里有真实凭据，**不要提交**。用完把它恢复成全零
stub（`git checkout -- examples/dht11-at-wifi/src/netcfg.zl`，或本脚本的 `--restub`）。
"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TARGET = HERE.parent / "src" / "netcfg.zl"


def byte_block(name: str, data: bytes, total: int = 64) -> str:
    """生成一个 `pub const NAME: u8[64] = [ … ]`（每行 16 个，补 0 到 total）。"""
    padded = list(data) + [0] * (total - len(data))
    lines = [f"pub const {name}: u8[{total}] = ["]
    for i in range(0, total, 16):
        row = ", ".join(f"{b}u8" for b in padded[i : i + 16])
        lines.append(f"  {row},")
    lines.append("]")
    return "\n".join(lines)


def render(ssid: bytes, pwd: bytes, host: bytes, port: int) -> str:
    return f"""// ════════════════════════════════════════════════════════════════════════════
// **本文件由 tools/inject-net.py 生成**（凭据来自环境变量，不入库）。
//
// 这里含真实凭据与内网地址 ⇒ **不要提交**。要恢复成入库的全零 stub：
//     git checkout -- examples/dht11-at-wifi/src/netcfg.zl
// （或 python3 examples/dht11-at-wifi/tools/inject-net.py --restub）
// ════════════════════════════════════════════════════════════════════════════

{byte_block("SSID", ssid)}
pub const SSID_LEN: u16 = {len(ssid)}u16

{byte_block("PWD", pwd)}
pub const PWD_LEN: u16 = {len(pwd)}u16

{byte_block("HOST", host)}
pub const HOST_LEN: u16 = {len(host)}u16

pub const PORT: u16 = {port}u16
"""


def main() -> int:
    ap = argparse.ArgumentParser(description="把凭据/对端地址注入 src/netcfg.zl")
    ap.add_argument("--restub", action="store_true", help="写回全零 stub（清掉真实凭据）")
    args = ap.parse_args()

    if args.restub:
        TARGET.write_text(render(b"", b"", b"", 0), encoding="utf-8")
        print(f"inject-net：已写回全零 stub ⇒ {TARGET}")
        return 0

    ssid = os.environ.get("ZL_WIFI_SSID", "")
    pwd = os.environ.get("ZL_WIFI_PASS", "")
    host = os.environ.get("ZL_SINK_HOST", "")
    port_text = os.environ.get("ZL_SINK_PORT", "5555")
    missing = [
        name
        for name, value in (
            ("ZL_WIFI_SSID", ssid),
            ("ZL_WIFI_PASS", pwd),
            ("ZL_SINK_HOST", host),
        )
        if not value
    ]
    if missing:
        print(f"inject-net：缺少环境变量 {'、'.join(missing)} —— 什么都没有写", file=sys.stderr)
        return 2
    if len(ssid.encode()) > 32:
        print("inject-net：「SSID 超过 32 字节」（esp.Buf 是 64，但 AT 文档上限是 32）", file=sys.stderr)
        return 2
    if len(pwd.encode()) > 64:
        print("inject-net：「密码超过 64 字节」", file=sys.stderr)
        return 2
    try:
        port = int(port_text, 0)
    except ValueError:
        print(f"inject-net：「端口不是整数」{port_text!r}", file=sys.stderr)
        return 2
    if not 1 <= port <= 65535:
        print(f"inject-net：「端口超出 1..65535」{port}", file=sys.stderr)
        return 2
    host_bytes = host.encode()
    if len(host_bytes) > 63:
        print("inject-net：「主机名/IP 超过 63 字节」", file=sys.stderr)
        return 2

    TARGET.write_text(render(ssid.encode(), pwd.encode(), host_bytes, port), encoding="utf-8")
    # 只报长度，**不回显**凭据本身
    print(
        f"inject-net：已注入（SSID {len(ssid.encode())} 字节 / 密码 {len(pwd.encode())} 字节 / "
        f"对端 {len(host_bytes)} 字节 / 端口 {port}）⇒ {TARGET}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
