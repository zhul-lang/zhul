#!/usr/bin/env python3
"""at-sink.py —— Mac 侧的本地 TCP 接收端：把 ESP-01S 通过 AT 指令送出来的行**原样打印**。

用途：`examples/dht11-at-wifi` 里 ESP-01S 建好 TCP 连接后 `AT+CIPSEND` 发
「T=..,H=..\\r\\n」，本脚本监听一个端口、按行切开、带时间戳打到 stdout。
它**不解析、不改写**收到的字节（只认行结束符 `\\r\\n` 或 `\\n`），所以打出来的
就是板上真实发上来的一行 —— 这是"数据真的到了 Mac"的唯一证据链。

用法（Mac 的 LAN IP 用 `ipconfig getifaddr en0` 取，示例代码里不写死）：

    python3 tools/at-sink.py --port 5555
    # 另开一个终端：
    ipconfig getifaddr en0            # ⇒ 例 192.168.1.100
    ZL_SINK_HOST=192.168.1.100 ZL_SINK_PORT=5555 \\
      python3 examples/dht11-at-wifi/tools/inject-net.py

说明：本脚本只依赖标准库；不落盘、不留日志（凭据/内网地址不进仓库）。
注意：第一次运行时 macOS 会弹「是否允许 python 接受传入连接」，必须允许；
否则 ESP 侧 `AT+CIPSTART` 会回 `ERROR`（那也算真证据，见 examples 的 README）。
"""

from __future__ import annotations

import argparse
import socket
import sys
import time


def serve(host: str, port: int, once: bool) -> int:
    srv = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    srv.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
    srv.bind((host, port))
    srv.listen(1)
    print(f"at-sink：监听 {host}:{port}（等 ESP-01S 连上来；Ctrl-C 结束）", flush=True)
    total = 0
    while True:
        conn, peer = srv.accept()
        print(f"at-sink：连接来自 {peer[0]}:{peer[1]}", flush=True)
        buf = b""
        conn.settimeout(1.0)
        while True:
            try:
                chunk = conn.recv(4096)
            except socket.timeout:
                continue
            except OSError as exc:  # 对端复位等
                print(f"at-sink：读失败 {exc}", flush=True)
                break
            if not chunk:
                break
            total += len(chunk)
            buf += chunk
            while b"\n" in buf:
                line, buf = buf.split(b"\n", 1)
                text = line.rstrip(b"\r").decode("utf-8", "backslashreplace")
                stamp = time.strftime("%H:%M:%S")
                print(f"[{stamp}] {text}   （累计 {total} 字节）", flush=True)
        conn.close()
        print("at-sink：连接关闭（等下一次）", flush=True)
        if once:
            break
    srv.close()
    print(f"at-sink：结束，共收到 {total} 字节", flush=True)
    return 0


def main() -> int:
    ap = argparse.ArgumentParser(description="把 ESP-01S 经 AT 送出的行原样打印出来")
    ap.add_argument("--host", default="0.0.0.0", help="监听地址（默认 0.0.0.0 = 所有网卡）")
    ap.add_argument("--port", type=int, default=5555, help="监听端口（默认 5555）")
    ap.add_argument("--once", action="store_true", help="只接受一条连接，断开就退出")
    args = ap.parse_args()
    try:
        return serve(args.host, args.port, args.once)
    except KeyboardInterrupt:
        print("at-sink：被 Ctrl-C 结束", flush=True)
        return 0


if __name__ == "__main__":
    sys.exit(main())
