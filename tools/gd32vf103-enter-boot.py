#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""GD32VF103 串口引导：进引导模式的自查 + 握手（0x7F）逐帧取字节。

为什么要有这个脚本：**进引导模式有一步是手动的** —— GD32VF103 的引导源由
BOOT0 / BOOT1 两个引脚在复位后「CK_SYS 的第 4 个上升沿」采样决定（GD32VF103 User
Manual Rev1.5 §1.4 Table 1-3，p.29）：Boot1=0 且 Boot0=1 ⇒ Boot loader。软件拉不了
这两个脚，只能由人手（或板上跳线帽 / BOOT 按键）来。于是这里把「下一步该怎么接、
怎么复位」写成可执行的自查：

  ① 只握手：发 `0x7F`（AN3155 §1 p.5 的同步帧），等芯片回 `0x79`；
  ② 可选的只读识别：`Get 0x00` / `Get ID 0x02` / `Get Version 0x01` —— 只读，不擦不写。

脚本**不用 pyserial**（本机没装，也不想为一次自查去装包）：串口参数直接用
macOS / POSIX 的 `termios` 设成 **8E1 + 无流控**（8 数据位、偶校验、1 停止位 —— 与
`zl flash` 的 `serialport` 参数逐项一致），读写走 `os.read` / `os.write` + `select`。
因此它对「`zl` 看到的字节」是**同一根线上的同一串字节**，可以互相对账。

它**不替 zl 烧写**：烧写仍然交给 `zl flash --probe zhul/gd32vf103-usart`；
本脚本只回答「现在到底进没进引导、芯片回的原始字节是什么」。

用法（中文说明也打在 `--help` 里）：

  python3 tools/gd32vf103-enter-boot.py --port /dev/cu.usbserial-1110
  python3 tools/gd32vf103-enter-boot.py --port /dev/cu.usbserial-1110 --identify
  python3 tools/gd32vf103-enter-boot.py --list          # 只列候选串口
"""

from __future__ import annotations

import argparse
import glob
import os
import select
import sys
import termios
import time

SYNC = 0x7F
ACK = 0x79
NACK = 0x1F

CMD_GET = 0x00
CMD_GET_VERSION = 0x01
CMD_GET_ID = 0x02

DEFAULT_PORT = "/dev/cu.usbserial-1110"
DEFAULT_BAUD = 115200


def hexs(data: bytes) -> str:
    return " ".join(f"{b:02X}" for b in data)


def candidate_ports() -> list[str]:
    """候选串口（macOS 的 cu.*；Linux 的 ttyUSB*/ttyACM*）。只列名字，不猜哪个对。"""
    found = sorted(glob.glob("/dev/cu.*")) + sorted(glob.glob("/dev/ttyUSB*"))
    found += sorted(glob.glob("/dev/ttyACM*"))
    return [p for p in found if "Bluetooth" not in p and "debug-console" not in p]


def open_8e1(port: str, baud: int, parity: str) -> int:
    """打开串口并设成 8 数据位 / 偶校验(或无) / 1 停止位 / 无流控 / raw。"""
    fd = os.open(port, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
    attrs = termios.tcgetattr(fd)
    iflag, oflag, cflag, lflag = attrs[0], attrs[1], attrs[2], attrs[3]

    # 输入：不做任何字符转换/软件流控（否则 0x0D/0x11/0x13 会被吃掉）
    iflag &= ~(
        termios.IGNBRK
        | termios.BRKINT
        | termios.PARMRK
        | termios.ISTRIP
        | termios.INLCR
        | termios.IGNCR
        | termios.ICRNL
        | termios.IXON
        | termios.IXOFF
        | termios.IXANY
    )
    # 输出：原样输出（不把 \n 翻成 \r\n）
    oflag &= ~termios.OPOST
    # 行规程：raw —— 不要回显、不要行缓冲、不要把 0x03 当信号
    lflag &= ~(termios.ECHO | termios.ECHONL | termios.ICANON | termios.ISIG | termios.IEXTEN)
    # 控制：8 数据位、1 停止位、使能接收、忽略调制解调器控制线
    cflag &= ~(termios.CSIZE | termios.PARENB | termios.PARODD | termios.CSTOPB)
    cflag |= termios.CS8 | termios.CREAD | termios.CLOCAL
    if parity == "even":
        cflag |= termios.PARENB
    elif parity == "odd":
        cflag |= termios.PARENB | termios.PARODD

    attrs[0], attrs[1], attrs[2], attrs[3] = iflag, oflag, cflag, lflag
    attrs[4] = termios.B115200 if baud == 115200 else attrs[4]
    attrs[5] = termios.B115200 if baud == 115200 else attrs[5]
    attrs[6][termios.VMIN] = 0
    attrs[6][termios.VTIME] = 0
    termios.tcsetattr(fd, termios.TCSANOW, attrs)
    if baud != 115200:
        # 其它档位（9600/57600…）走 cfsetispeed/cfsetospeed 的通用路径
        speed = getattr(termios, f"B{baud}", None)
        if speed is None:
            os.close(fd)
            raise SystemExit(f"不支持的波特率：{baud}（本脚本只映射到 termios 的 Bxxx 常量）")
        attrs = termios.tcgetattr(fd)
        attrs[4] = speed
        attrs[5] = speed
        termios.tcsetattr(fd, termios.TCSANOW, attrs)
    termios.tcflush(fd, termios.TCIOFLUSH)
    return fd


def drain(fd: int, quiet_s: float, total_s: float) -> bytes:
    """读到连续 quiet_s 秒没有新字节为止（总时长不超过 total_s）。"""
    out = bytearray()
    deadline = time.monotonic() + total_s
    while time.monotonic() < deadline:
        r, _, _ = select.select([fd], [], [], quiet_s)
        if not r:
            break
        try:
            chunk = os.read(fd, 4096)
        except BlockingIOError:
            break
        if not chunk:
            break
        out += chunk
    return bytes(out)


def write_frame(fd: int, bytes_out: bytes) -> None:
    os.write(fd, bytes_out)
    # 没有 tcdrain 的替代：等到输出队列排空（tcflow 不保证，睡一个字符时间足够 @115200）
    time.sleep(max(0.002, len(bytes_out) * 10 / DEFAULT_BAUD))


def ping(fd: int) -> bytes:
    """发同步帧 0x7F，返回芯片回的字节（可能为空）。"""
    write_frame(fd, bytes([SYNC]))
    return drain(fd, quiet_s=0.15, total_s=1.0)


def cmd_pair(code: int) -> bytes:
    """命令码 + 它的反码（XOR = 0xFF）—— AN3155 §Protection 第 2 条（p.8）。"""
    return bytes([code, code ^ 0xFF])


def read_exact(fd: int, n: int, total_s: float = 1.0) -> bytes:
    out = bytearray()
    deadline = time.monotonic() + total_s
    while len(out) < n and time.monotonic() < deadline:
        r, _, _ = select.select([fd], [], [], 0.05)
        if not r:
            continue
        try:
            chunk = os.read(fd, n - len(out))
        except BlockingIOError:
            continue
        if not chunk:
            break
        out += chunk
    return bytes(out)


def get_command(fd: int) -> dict:
    """`Get 0x00`（AN3155 §3.1 Figure 3 p.9-10）：ACK → N → N+1 字节 → ACK。"""
    sent = cmd_pair(CMD_GET)
    write_frame(fd, sent)
    first = read_exact(fd, 1)
    rec = first
    info = {"sent": sent, "received": rec, "ack": first[:1] == bytes([ACK])}
    if not info["ack"]:
        return info
    n = read_exact(fd, 1)
    rec += n
    if len(n) != 1:
        info["received"] = rec
        return info
    body = read_exact(fd, n[0] + 1)
    rec += body
    tail = read_exact(fd, 1)
    rec += tail
    info["received"] = rec
    info["version"] = body[0] if body else None
    info["commands"] = list(body[1:])
    return info


def get_version(fd: int) -> dict:
    """`Get Version 0x01`（AN3155 §3.2 p.12-13）：ACK → 3 字节 → ACK。"""
    sent = cmd_pair(CMD_GET_VERSION)
    write_frame(fd, sent)
    first = read_exact(fd, 1)
    rec = first
    info = {"sent": sent, "received": rec, "ack": first[:1] == bytes([ACK])}
    if info["ack"]:
        body = read_exact(fd, 3)
        tail = read_exact(fd, 1)
        rec += body + tail
        info["received"] = rec
        info["version"] = body[0] if body else None
    return info


def get_id(fd: int) -> dict:
    """`Get ID 0x02`（AN3155 §3.3 p.14）：ACK → N → N+1 字节 PID（MSB 先）→ ACK。"""
    sent = cmd_pair(CMD_GET_ID)
    write_frame(fd, sent)
    first = read_exact(fd, 1)
    rec = first
    info = {"sent": sent, "received": rec, "ack": first[:1] == bytes([ACK])}
    if info["ack"]:
        n = read_exact(fd, 1)
        rec += n
        body = read_exact(fd, n[0] + 1) if n else b""
        tail = read_exact(fd, 1)
        rec += body + tail
        info["received"] = rec
        info["pid"] = (body[0] << 8 | body[1]) if len(body) >= 2 else None
    return info


MANUAL_STEPS = """\
== 需要人手的一步（软件拉不了）========================================
目标：让芯片**停在引导里**，而不是跑 Flash 里的应用。

GD32VF103 的引导源由 BOOT0 / BOOT1 两个引脚决定（GD32VF103 User Manual Rev1.5
§1.4 Table 1-3，p.29）：Boot1=0 且 Boot0=1 ⇒ Boot loader；Boot1=x 且 Boot0=0 ⇒
主 Flash。引脚电平在复位后「CK_SYS 的第 4 个上升沿」被采样，此后就自由了。

按顺序做这三步：
  ① 接线：USB-TTL 的 RX ← 芯片 PA9（USART0_TX）、TX → 芯片 PA10（USART0_RX）、
     GND 与板子共地（同 §1.4 p.29：引导可由 USART0 的 PA9/PA10 激活）。
  ② 把 BOOT0 拉高到 3.3V（板上若是 BOOT 按键：按住不放），BOOT1 保持低（接 GND
     或悬空 —— 引导模式下 Boot1 必须是 0）。
  ③ 保持 BOOT0 高，按一下板上的 RESET（或断电再上电）—— 复位后芯片就进引导了；
     之后 BOOT0 可以松开（引脚只在复位后被采样一次）。
  ④ 然后重新跑本脚本：能收到 0x79 就说明进引导了。
=====================================================================
"""


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(
        description="GD32VF103 串口引导自查：发 0x7F 握手（8E1 115200），可选的只读识别",
        epilog="握手不通时脚本会打印「需要人手的一步」（BOOT0 怎么拉、什么时候拉）。",
    )
    ap.add_argument("--port", default=DEFAULT_PORT, help=f"串口设备（缺省 {DEFAULT_PORT}）")
    ap.add_argument("--baud", type=int, default=DEFAULT_BAUD, help="波特率（缺省 115200）")
    ap.add_argument(
        "--parity",
        choices=["even", "none", "odd"],
        default="even",
        help="校验位（缺省 even = 8E1，与 zl flash 的 serialport 参数一致）",
    )
    ap.add_argument("--identify", action="store_true", help="握手后再发 Get/Get ID/Get Version（只读）")
    ap.add_argument("--list", action="store_true", help="只列出候选串口，不打开")
    args = ap.parse_args(argv)

    if args.list:
        ports = candidate_ports()
        print("候选串口：")
        for p in ports:
            print(f"  {p}")
        if not ports:
            print("  （没有找到 /dev/cu.* 之类；插上 USB-TTL 再看）")
        return 0

    if not os.path.exists(args.port):
        print(f"打不开 {args.port}：设备不存在（--list 看候选口）", file=sys.stderr)
        return 2

    try:
        fd = open_8e1(args.port, args.baud, args.parity)
    except OSError as e:
        print(f"打不开 {args.port}：{e}", file=sys.stderr)
        return 2

    try:
        parity_letter = {"even": "E", "none": "N", "odd": "O"}[args.parity]
        print(f"== 打开 {args.port}  {args.baud} 8{parity_letter}1 无流控")
        print(f"== 发同步帧 0x7F，等 0x79（AN3155 §1 p.5）")
        got = ping(fd)
        print(f"   发：{hexs(bytes([SYNC]))}")
        print(f"   收：{hexs(got) if got else '(空 —— 一个字节都没回)'}")
        if got[:1] != bytes([ACK]):
            if got[:1] == bytes([NACK]):
                print(
                    "   !! 芯片回了 NACK 0x1F：它**已经在引导里且同步过了** —— 这颗的 0x7F"
                    " 在一次复位周期里只认第一次（实测 2026-10-19）。直接发命令即可"
                    "（`zl probe …` 会自动处理：NACK 判成已同步，超时则补发一个 0x7F 冲掉半帧）。",
                    file=sys.stderr,
                )
            else:
                print(
                    "   !! 没握手成功：芯片不在串口引导里（或者接线/波特率/校验位不对）。"
                    "若它其实已经在引导里（刚烧过、没重新复位），单个 0x7F 会被当成命令码的第一个"
                    "字节存着 —— 再跑一次本脚本（第二个 0x7F 会凑成一对并得到 NACK）。",
                    file=sys.stderr,
                )
            print(MANUAL_STEPS, file=sys.stderr)
            return 1
        print("   握手成功：设备回 0x79 = ACK")

        if args.identify:
            for name, fn in (("Get 0x00", get_command), ("Get ID 0x02", get_id), ("Get Version 0x01", get_version)):
                info = fn(fd)
                print(f"   {name}：发 {hexs(info['sent'])}  收 {hexs(info['received'])}")
                if not info["ack"]:
                    print(f"      !! {name} 没被 ACK（设备回了 "
                          f"{'NACK 0x1F' if info['received'][:1] == bytes([NACK]) else '别的字节'}）")
                    continue
                if "commands" in info and info.get("commands"):
                    cmds = " ".join(f"{c:02X}" for c in info["commands"])
                    print(f"      协议版本 {info['version']:02X}；命令表 {cmds}")
                elif "pid" in info and info.get("pid") is not None:
                    print(f"      PID {info['pid']:04X}（byte1=0x{info['pid'] >> 8:02X} byte2=0x{info['pid'] & 0xFF:02X}）")
                elif info.get("version") is not None:
                    print(f"      引导版本 {info['version']:02X}")
        return 0
    finally:
        os.close(fd)


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
