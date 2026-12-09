#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""串口自检：适配器回环 / 板端回显 / 板端节拍流。

为什么要有这个脚本：串口「通没通」不能靠人眼看灯或看字符 —— 本工具把三件事变成
**可重复、能判错、有机读结果**的检查：

  ① `--loopback`：USB 转串口的 **TX↔RX 短接**。发一段包含**全部 256 个字节值**＋
     递增计数＋CRC16 的已知 payload，收到必须**逐字节相同**；失败指出第几个字节、
     期望/实际。
  ② `--echo`：板端固件（`examples/uart-echo`）把收到的每个字节原样回显。宿主发
     N 轮、每轮 `序列号(u16 LE) + 载荷 + CRC16`；校验回显逐字节，并统计
     轮数 / 丢字节 / 错字节 / 超时 / 吞吐。
  ③ `--stream`：板端每秒一行 `TICK:<n>,V:<n%100>`。校验 n 严格 +1、V = n%100，
     并统计相邻时间戳间隔的均值 / 抖动，判「节拍稳不稳」。

**不依赖 pyserial**：串口参数直接用 POSIX `termios`（8N1、raw、无流控），读写走
`os.read`/`os.write` + `select`。这与 `zl probe flash` 看到的是**同一根线上的同一串
字节**，可以互相对账。

退出码：0 = 全过；1 = 有检查失败；2 = 用法错误；3 = 串口/夹具打不开。

`--json` 输出机读结果（进 CI 用）：`{ok, mode, port, checks[], stats{}, errors[]}`。

真板用法（UNO；打开串口会拉 DTR 复位，Optiboot 约 1 s 后才跳应用，所以默认
`--boot-wait 1.5`）：
    python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --echo
    python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --stream --duration 10
    python3 tools/uart-selftest.py --port /dev/cu.usbserial-1110 --loopback   # 需人手短接

无硬件也能跑（PTY 夹具，走**同一套 termios/解析/判据**）：
    python3 tools/uart-selftest.py --fixture echo-ok --json
    python3 tools/uart-selftest.py --fixture echo-drop-one --json
    python3 tools/uart-selftest.py --fixture stream-gap --json
"""

from __future__ import annotations

import argparse
import json
import os
import pty
import re
import select
import struct
import sys
import termios
import threading
import time

TOOL = "uart-selftest"
SCHEMA = 1

# 回显轮默认 64 B；帧 = 2 B 序号 + 载荷 + 2 B CRC16。
DEFAULT_BAUD = 115200
DEFAULT_ROUNDS = 100
DEFAULT_BYTES = 64
DEFAULT_TIMEOUT = 0.5
DEFAULT_DURATION = 10.0
DEFAULT_MAX_JITTER_MS = 100.0
DEFAULT_BOOT_WAIT = 1.5
# 触发固件进入「静默 200 ms」（暂停 TICK）的哨兵字节；它的回显被丢弃。
QUIET_TRIGGER = 0x00


# ───────────────────────────── CRC16 ─────────────────────────────


def crc16(data: bytes, init: int = 0xFFFF) -> int:
    """CRC-16/CCITT-FALSE（poly=0x1021，init=0xFFFF，不反转、无 xorout）。

    选它的理由：帧短、实现无表依赖（纯 Python 也够快），且两端（宿主与固件/对端）
    都可以用同一组常数复核。CRC 覆盖的是 `序号 + 载荷`，不含 CRC 自身。
    """
    crc = init & 0xFFFF
    for byte in data:
        crc ^= (byte & 0xFF) << 8
        for _ in range(8):
            if crc & 0x8000:
                crc = ((crc << 1) ^ 0x1021) & 0xFFFF
            else:
                crc = (crc << 1) & 0xFFFF
    return crc


# ───────────────────────────── 帧构造／解析 ─────────────────────────────


def build_echo_round(seq: int, size: int = DEFAULT_BYTES) -> bytes:
    """一轮回显帧：`seq(u16 LE) + payload + crc16(seq+payload)(u16 LE)`。"""
    if size < 6:
        raise ValueError("每轮至少 6 B（2 B 序号 + 2 B CRC + 2 B 载荷）")
    body_len = size - 4
    seq_b = struct.pack("<H", seq & 0xFFFF)
    payload = bytes(((seq * 31 + i * 7 + 0xA5) & 0xFF) for i in range(body_len))
    body = seq_b + payload
    return body + struct.pack("<H", crc16(body))


def parse_echo_round(frame: bytes) -> dict:
    """把收到的回显帧拆开并**独立**复核 CRC（不复用发送端的结论）。"""
    out = {"ok": False, "seq": None, "crc_ok": False, "reason": ""}
    if len(frame) < 4:
        out["reason"] = "too-short"
        return out
    seq = struct.unpack("<H", frame[0:2])[0]
    body, got_crc = frame[:-2], struct.unpack("<H", frame[-2:])[0]
    want_crc = crc16(body)
    out.update(
        {
            "seed": seq,
            "crc_ok": got_crc == want_crc,
            "crc_expected": want_crc,
            "crc_actual": got_crc,
            "reason": "ok" if got_crc == want_crc else "crc-mismatch",
        }
    )
    out["ok"] = out["crc_ok"]
    return out


TICK_RE = re.compile(r"^TICK:(\d+),V:(\d+)(?:,[A-Za-z]+:[-0-9]+)*\s*$")


def parse_tick_line(line: str) -> dict | None:
    """解析 `TICK:<n>,V:<n%100>`（允许尾随 `,D:...` 这类附加字段）。

    返回 `{n, v, raw}`；不是 TICK 行返回 `None`（不抛异常 —— 噪声行要计数，不是崩）。
    """
    m = TICK_RE.match(line.strip())
    if not m:
        return None
    return {"n": int(m.group(1)), "v": int(m.group(2)), "raw": line}


def analyze_ticks(lines: list[dict], max_jitter_ms: float, min_ticks: int) -> dict:
    """判节拍：n 严格 +1、V == n % 100、相邻间隔的均值/抖动。"""
    stats = {
        "lines": len(lines),
        "sequence_gaps": 0,
        "v_mismatches": 0,
        "bad_lines": 0,
        "interval_mean_ms": None,
        "interval_stdev_ms": None,
        "interval_min_ms": None,
        "interval_max_ms": None,
        "jitter_ms": None,
        "max_abs_dev_ms": None,
        "stable": False,
    }
    errors: list[dict] = []
    parsed = [x for x in lines if x.get("n") is not None]
    stats["bad_lines"] = len(lines) - len(parsed)
    for prev, cur in zip(parsed, parsed[1:]):
        if cur["n"] != prev["n"] + 1:
            stats["sequence_gaps"] += 1
            errors.append(
                {
                    "kind": "sequence",
                    "message": "TICK 的 n 不是严格 +1",
                    "prev": prev["n"],
                    "actual": cur["n"],
                    "expected": prev["n"] + 1,
                }
            )
    for row in parsed:
        if row["v"] != row["n"] % 100:
            stats["v_mismatches"] += 1
            errors.append(
                {
                    "kind": "v-value",
                    "message": "TICK 的 V 不等于 n % 100",
                    "n": row["n"],
                    "expected": row["n"] % 100,
                    "actual": row["v"],
                }
            )
    if len(parsed) >= 2:
        stamps = [row["t"] for row in parsed]
        intervals = [b - a for a, b in zip(stamps, stamps[1:])]
        mean = sum(intervals) / len(intervals)
        var = sum((x - mean) ** 2 for x in intervals) / len(intervals)
        stats.update(
            {
                "interval_mean_ms": round(mean * 1000.0, 3),
                "interval_stdev_ms": round((var**0.5) * 1000.0, 3),
                "interval_min_ms": round(min(intervals) * 1000.0, 3),
                "interval_max_ms": round(max(intervals) * 1000.0, 3),
                "jitter_ms": round((max(intervals) - min(intervals)) * 1000.0, 3),
                "max_abs_dev_ms": round(max(abs(x - mean) for x in intervals) * 1000.0, 3),
            }
        )
    enough = len(parsed) >= max(2, min_ticks)
    stats["timing_ok"] = bool(
        enough
        and stats["interval_stdev_ms"] is not None
        and stats["interval_stdev_ms"] <= max_jitter_ms
    )
    stats["stable"] = bool(
        stats["timing_ok"]
        and stats["sequence_gaps"] == 0
        and stats["v_mismatches"] == 0
        and stats["bad_lines"] == 0
    )
    return {"stats": stats, "errors": errors, "enough": enough}


def build_loopback_payload() -> bytes:
    """回环 payload：**全部 256 个字节值** + 递增计数（256 B） + CRC16。"""
    body = bytes(range(256)) + bytes(i & 0xFF for i in range(256))
    return body + struct.pack("<H", crc16(body))


def diff_bytes(expected: bytes, actual: bytes, limit: int = 8) -> list[dict]:
    """逐字节对账：返回前 `limit` 个不一致（含缺失/多余字节）。"""
    out = []
    n = min(len(expected), len(actual))
    for i in range(n):
        if expected[i] != actual[i]:
            out.append(
                {
                    "index": i,
                    "expected": expected[i],
                    "actual": actual[i],
                    "expected_hex": f"{expected[i]:02X}",
                    "actual_hex": f"{actual[i]:02X}",
                }
            )
            if len(out) >= limit:
                return out
    if len(actual) < len(expected):
        for i in range(len(actual), min(len(expected), len(actual) + limit - len(out))):
            out.append(
                {
                    "index": i,
                    "expected": expected[i],
                    "actual": None,
                    "expected_hex": f"{expected[i]:02X}",
                    "actual_hex": None,
                    "note": "missing",
                }
            )
    elif len(actual) > len(expected):
        for i in range(len(expected), min(len(actual), len(expected) + limit - len(out))):
            out.append(
                {
                    "index": i,
                    "expected": None,
                    "actual": actual[i],
                    "expected_hex": None,
                    "actual_hex": f"{actual[i]:02X}",
                    "note": "extra",
                }
            )
    return out


# ───────────────────────────── 串口（纯 termios） ─────────────────────────────


class SerialError(Exception):
    pass


_BAUD = {
    9600: termios.B9600,
    19200: termios.B19200,
    38400: termios.B38400,
    57600: termios.B57600,
    115200: termios.B115200,
    230400: termios.B230400,
}


class SerialPort:
    """最小串口：raw 8N1、无流控、非阻塞 + select。"""

    def __init__(self, path: str, baud: int = DEFAULT_BAUD, preopened_fd: int | None = None):
        self.path = path
        self.baud = baud
        self.fd = -1
        self._preopened_fd = preopened_fd

    def open(self) -> None:
        try:
            if self._preopened_fd is not None:
                self.fd = os.dup(self._preopened_fd)
                os.set_blocking(self.fd, False)
            else:
                self.fd = os.open(self.path, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
        except OSError as exc:
            raise SerialError(f"打不开串口 {self.path}：{exc}") from exc
        try:
            self._configure()
        except Exception:
            self.close()
            raise

    def _configure(self) -> None:
        if self.baud not in _BAUD:
            raise SerialError(f"不支持的波特率 {self.baud}（可用：{sorted(_BAUD)}）")
        try:
            attrs = termios.tcgetattr(self.fd)
        except termios.error as exc:
            raise SerialError(f"tcgetattr({self.path}) 失败：{exc}") from exc
        iflag, oflag, cflag, lflag, _, _, cc = attrs
        # 8N1、raw、无流控（与 zl 的 serial-bootloader 8N1 一致）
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
            | termios.INPCK
        )
        oflag &= ~termios.OPOST
        lflag &= ~(
            termios.ECHO
            | termios.ECHONL
            | termios.ICANON
            | termios.ISIG
            | termios.IEXTEN
        )
        cflag &= ~(termios.CSIZE | termios.PARENB | termios.CSTOPB)
        cflag |= termios.CS8 | termios.CREAD | termios.CLOCAL
        cc = list(cc)
        cc[termios.VMIN] = 0
        cc[termios.VTIME] = 0
        try:
            termios.tcsetattr(
                self.fd,
                termios.TCSANOW,
                [iflag, oflag, cflag, lflag, _BAUD[self.baud], _BAUD[self.baud], cc],
            )
        except termios.error as exc:
            raise SerialError(f"tcsetattr({self.path}) 失败：{exc}") from exc

    def flush_input(self) -> None:
        if self.fd >= 0:
            try:
                termios.tcflush(self.fd, termios.TCIFLUSH)
            except termios.error:
                pass

    def write_all(self, data: bytes, timeout: float = 2.0) -> int:
        if self.fd < 0:
            raise SerialError("串口没有打开")
        sent = 0
        deadline = time.monotonic() + timeout
        while sent < len(data):
            remain = deadline - time.monotonic()
            if remain <= 0:
                raise SerialError(f"写超时：只写出 {sent}/{len(data)} B")
            _, w, _ = select.select([], [self.fd], [], remain)
            if not w:
                continue
            try:
                n = os.write(self.fd, data[sent:])
            except BlockingIOError:
                continue
            except OSError as exc:
                raise SerialError(f"写串口失败：{exc}") from exc
            sent += n
        return sent

    def read_some(self, max_bytes: int, timeout: float) -> bytes:
        if self.fd < 0:
            raise SerialError("串口没有打开")
        if timeout <= 0:
            return b""
        r, _, _ = select.select([self.fd], [], [], timeout)
        if not r:
            return b""
        try:
            return os.read(self.fd, max_bytes)
        except BlockingIOError:
            return b""
        except OSError as exc:
            raise SerialError(f"读串口失败：{exc}") from exc

    def read_exact(self, want: int, timeout: float) -> bytes:
        """读到 `want` B 或到 deadline；返回实际读到的（可能短）。"""
        buf = bytearray()
        deadline = time.monotonic() + timeout
        while len(buf) < want:
            remain = deadline - time.monotonic()
            if remain <= 0:
                break
            chunk = self.read_some(want - len(buf), remain)
            if not chunk:
                time.sleep(0.001)
                continue
            buf.extend(chunk)
        return bytes(buf)

    def read_until(self, terminator: bytes, timeout: float, max_bytes: int = 4096) -> bytes:
        """读到 `terminator`（含）或 deadline/上限；返回实际读到的（可能不含终止符）。"""
        buf = bytearray()
        deadline = time.monotonic() + timeout
        while len(buf) < max_bytes:
            remain = deadline - time.monotonic()
            if remain <= 0:
                break
            chunk = self.read_some(min(4096, max_bytes - len(buf)), remain)
            if not chunk:
                time.sleep(0.001)
                continue
            buf.extend(chunk)
            idx = buf.find(terminator)
            if idx >= 0:
                return bytes(buf[: idx + len(terminator)])
        return bytes(buf)

    def close(self) -> None:
        if self.fd >= 0:
            try:
                os.close(self.fd)
            finally:
                self.fd = -1


# ───────────────────────────── 三个检查档 ─────────────────────────────


def run_loopback(ser: SerialPort, timeout: float) -> dict:
    payload = build_loopback_payload()
    ser.flush_input()
    t0 = time.monotonic()
    sent = ser.write_all(payload)
    got = ser.read_exact(len(payload), timeout)
    elapsed = max(time.monotonic() - t0, 1e-9)
    diffs = diff_bytes(payload, got)
    body = got[:-2] if len(got) >= 2 else b""
    got_crc = struct.unpack("<H", got[-2:])[0] if len(got) >= 2 else None
    want_crc = crc16(body) if body else None
    stats = {
        "bytes_sent": sent,
        "bytes_received": len(got),
        "lost_bytes": max(0, len(payload) - len(got)),
        "mismatched_bytes": sum(1 for d in diff_bytes(payload, got, limit=10**9)),
        "elapsed_s": round(elapsed, 6),
        "throughput_bps": round(len(got) / elapsed, 1),
        "payload_bytes": len(payload),
        "all_256_values_sent": len(set(payload[:256])) == 256,
        "all_256_values_received": len(set(got[:256])) == 256,
    }
    checks = [
        {
            "name": "length",
            "ok": len(got) == len(payload),
            "detail": f"发送 {len(payload)} B，收到 {len(got)} B",
        },
        {
            "name": "content",
            "ok": not diffs,
            "detail": "逐字节一致" if not diffs else f"第 {diffs[0]['index']} 个字节不一致",
        },
        {
            "name": "crc16",
            "ok": got_crc is not None and got_crc == want_crc,
            "detail": f"收到 CRC={got_crc}，独立重算={want_crc}",
        },
        {
            "name": "all-byte-values",
            "ok": stats["all_256_values_received"],
            "detail": "回环数据包含全部 256 个字节值",
        },
    ]
    errors = []
    if diffs:
        first = diffs[0]
        errors.append(
            {
                "kind": "mismatch",
                "message": "回环收到的字节与发送不一致",
                "index": first["index"],
                "expected": first["expected"],
                "actual": first["actual"],
                "expected_hex": first["expected_hex"],
                "actual_hex": first["actual_hex"],
                "diffs": diffs,
            }
        )
    return {"stats": stats, "checks": checks, "errors": errors}


def run_echo(
    ser: SerialPort,
    rounds: int,
    size: int,
    timeout: float,
    boot_wait: float,
    encoding: str = "raw",
) -> dict:
    # 打开串口常拉 DTR；UNO 会复位进 Optiboot，约 1 s 后才跳应用。
    if boot_wait > 0:
        time.sleep(boot_wait)
    ser.flush_input()
    # 哨兵：让固件把「静默计数」清零（暂停 TICK 行），再丢掉它的回显。
    # raw 档是 1 个字节；hex-line 档是一整行（32 个 hex 字符 + LF）。
    try:
        if encoding == "hex-line":
            trigger = b"00" * 16 + b"\n"
            ser.write_all(trigger)
            ser.read_until(b"\n", min(0.5, max(timeout, 0.2)), 256)
        else:
            ser.write_all(bytes([QUIET_TRIGGER]))
            ser.read_exact(1, min(0.3, timeout))
    except SerialError:
        pass
    ser.flush_input()

    stats = {
        "rounds_expected": rounds,
        "rounds_ok": 0,
        "rounds_failed": 0,
        "bytes_sent": 0,
        "bytes_received": 0,
        "lost_bytes": 0,
        "bad_bytes": 0,
        "timeouts": 0,
        "crc_errors": 0,
        "desyncs": 0,
        "elapsed_s": 0.0,
        "throughput_bps": 0.0,
        "frame_bytes": size,
        "encoding": encoding,
        "wire_bytes_sent": 0,
        "wire_bytes_received": 0,
    }
    errors: list[dict] = []
    t0 = time.monotonic()
    for seq in range(rounds):
        frame = build_echo_round(seq, size)
        if encoding == "hex-line":
            wire = frame.hex().encode("ascii") + b"\n"
            ser.write_all(wire)
            stats["wire_bytes_sent"] += len(wire)
            line = ser.read_until(b"\n", timeout, 512)
            stats["wire_bytes_received"] += len(line)
            body = line.rstrip(b"\r\n")
            try:
                got = bytes.fromhex(body.decode("ascii")) if body else b""
            except (ValueError, UnicodeDecodeError):
                got = b""
        else:
            ser.write_all(frame)
            stats["wire_bytes_sent"] += len(frame)
            got = ser.read_exact(size, timeout)
            stats["wire_bytes_received"] += len(got)
        stats["bytes_sent"] += len(frame)
        stats["bytes_received"] += len(got)
        short = size - len(got)
        if short > 0:
            stats["lost_bytes"] += short
            stats["timeouts"] += 1
        if len(got) != size:
            stats["rounds_failed"] += 1
            diffs = diff_bytes(frame, got, limit=8)
            first = diffs[0] if diffs else None
            err = {
                "kind": "timeout" if not got else "short-read",
                "message": "这一轮没有回显满帧",
                "round": seq,
                "expected_bytes": size,
                "actual_bytes": len(got),
                "lost_bytes": short,
                "prefix_hex": got[:16].hex().upper(),
            }
            if first is not None:
                err.update(
                    {
                        "offset": first["index"],
                        "expected": first["expected"],
                        "actual": first["actual"],
                        "expected_hex": first["expected_hex"],
                        "actual_hex": first["actual_hex"],
                    }
                )
            if 0x21 in got or 0x3F in got:
                err["note"] = (
                    "收到 0x21/0x3F：可能是板端 128 B 环满时注入的标记"
                    "（`!`/`?` 后跟 1 字节丢弃计数）"
                )
            errors.append(err)
            # 短读后可能还有迟到字节，下一轮前清干净，避免把两轮拼在一起。
            time.sleep(0.02)
            ser.flush_input()
            continue
        if got == frame:
            stats["rounds_ok"] += 1
        else:
            stats["rounds_failed"] += 1
            diffs = diff_bytes(frame, got)
            first = diffs[0]
            if first["expected"] is not None and first["actual"] is not None:
                stats["bad_bytes"] += sum(
                    1 for d in diff_bytes(frame, got, limit=10**9) if d.get("note") is None
                )
            parsed = parse_echo_round(got)
            if not parsed["crc_ok"]:
                stats["crc_errors"] += 1
            errors.append(
                {
                    "kind": "crc" if not parsed["crc_ok"] else "mismatch",
                    "message": "回显帧与发送帧不一致",
                    "round": seq,
                    "offset": first["index"],
                    "expected": first["expected"],
                    "actual": first["actual"],
                    "expected_hex": first["expected_hex"],
                    "actual_hex": first["actual_hex"],
                    "crc_ok": parsed["crc_ok"],
                    "crc_expected": parsed.get("crc_expected"),
                    "crc_actual": parsed.get("crc_actual"),
                }
            )
            if 0x21 in got or 0x3F in got:
                errors[-1]["note"] = (
                    "收到 0x21/0x3F：可能是板端 128 B 环满时注入的标记"
                    "（`!`/`?` 后跟 1 字节丢弃计数）"
                )
        # 多出来的字节（例如 TICK 行插进来）算失步；清掉再继续。
        extra = ser.read_some(4096, 0.0)
        if extra:
            stats["desyncs"] += 1
            ser.flush_input()
    elapsed = max(time.monotonic() - t0, 1e-9)
    stats["elapsed_s"] = round(elapsed, 6)
    stats["throughput_bps"] = round(stats["bytes_received"] / elapsed, 1)
    checks = [
        {
            "name": "rounds",
            "ok": stats["rounds_ok"] == rounds,
            "detail": f"{stats['rounds_ok']}/{rounds} 轮逐字节正确",
        },
        {
            "name": "lost-bytes",
            "ok": stats["lost_bytes"] == 0,
            "detail": f"丢 {stats['lost_bytes']} B",
        },
        {
            "name": "bad-bytes",
            "ok": stats["bad_bytes"] == 0,
            "detail": f"错 {stats['bad_bytes']} B",
        },
        {
            "name": "crc16",
            "ok": stats["crc_errors"] == 0,
            "detail": f"CRC 错 {stats['crc_errors']} 次",
        },
        {
            "name": "timeouts",
            "ok": stats["timeouts"] == 0,
            "detail": f"超时 {stats['timeouts']} 次",
        },
    ]
    return {"stats": stats, "checks": checks, "errors": errors}


class LineReader:
    def __init__(self, ser: SerialPort):
        self.ser = ser
        self.buf = bytearray()

    def lines(self, duration: float):
        deadline = time.monotonic() + duration
        while True:
            remain = deadline - time.monotonic()
            if remain <= 0:
                return
            chunk = self.ser.read_some(4096, min(0.1, remain))
            if chunk:
                self.buf.extend(chunk)
            while True:
                pos = self.buf.find(b"\n")
                if pos < 0:
                    break
                raw = bytes(self.buf[: pos + 1])
                del self.buf[: pos + 1]
                yield (time.monotonic(), raw)


def run_stream(
    ser: SerialPort,
    duration: float,
    boot_wait: float,
    max_jitter_ms: float,
    min_ticks: int,
) -> dict:
    if boot_wait > 0:
        time.sleep(boot_wait)
    ser.flush_input()
    reader = LineReader(ser)
    parsed: list[dict] = []
    bad: list[dict] = []
    for stamp, raw in reader.lines(duration):
        text = raw.decode("ascii", "replace").rstrip("\r\n")
        row = parse_tick_line(text)
        if row is None:
            if text.strip():
                bad.append({"t": stamp, "raw": raw[:80].hex(), "text": text[:120]})
            continue
        row["t"] = stamp
        parsed.append(row)
    analysis = analyze_ticks(parsed, max_jitter_ms, min_ticks)
    stats = analysis["stats"]
    stats["bad_lines"] = len(bad)
    if bad:
        stats["stable"] = False
    stats["duration_s"] = duration
    stats["bad_line_samples"] = bad[:5]
    stats["max_jitter_ms"] = max_jitter_ms
    stats["min_ticks"] = min_ticks
    checks = [
        {
            "name": "lines",
            "ok": analysis["enough"],
            "detail": f"收到 {stats['lines']} 行 TICK（至少 {min_ticks} 行）",
        },
        {
            "name": "sequence",
            "ok": stats["sequence_gaps"] == 0,
            "detail": f"n 不连续 {stats['sequence_gaps']} 次",
        },
        {
            "name": "v-value",
            "ok": stats["v_mismatches"] == 0,
            "detail": f"V != n%100 {stats['v_mismatches']} 次",
        },
        {
            "name": "jitter",
            "ok": stats["timing_ok"],
            "detail": (
                "抖动 std={} ms（阈值 {} ms）".format(
                    stats["interval_stdev_ms"], max_jitter_ms
                )
                if stats["interval_stdev_ms"] is not None
                else "没有足够的相邻间隔"
            ),
        },
    ]
    errors = analysis["errors"]
    if stats["bad_lines"]:
        errors = errors + [
            {"kind": "bad-line", "message": "不是 TICK 行", "sample": x}
            for x in bad[:3]
        ]
    return {"stats": stats, "checks": checks, "errors": errors}


# ───────────────────────────── PTY 夹具（无硬件） ─────────────────────────────


class FakeBoard(threading.Thread):
    """在 PTY master 端扮演板子；工具照常打开 slave 走**真实 termios** 代码路径。"""

    def __init__(
        self,
        master_fd: int,
        kind: str,
        frame_len: int,
        stop: threading.Event,
        encoding: str = "raw",
    ):
        super().__init__(daemon=True)
        self.master = master_fd
        self.kind = kind
        self.frame_len = frame_len
        self.stop = stop
        self.encoding = encoding
        self.received = bytearray()
        self.trigger_seen = False
        self.trigger_buf = bytearray()

    def _write(self, data: bytes) -> None:
        if not data:
            return
        deadline = time.monotonic() + 1.0
        off = 0
        while off < len(data) and not self.stop.is_set():
            remain = deadline - time.monotonic()
            if remain <= 0:
                return
            _, w, _ = select.select([], [self.master], [], remain)
            if not w:
                continue
            try:
                off += os.write(self.master, data[off:])
            except (BlockingIOError, OSError):
                return

    def _echo_stream(self) -> None:
        """逐字节回显（或按 fixture 在固定位置丢/坏/超时）。"""
        idx = 0
        while not self.stop.is_set():
            r, _, _ = select.select([self.master], [], [], 0.02)
            if not r:
                continue
            try:
                chunk = os.read(self.master, 4096)
            except (BlockingIOError, OSError):
                continue
            if not chunk:
                continue
            for byte in chunk:
                if not self.trigger_seen:
                    if self.encoding == "hex-line":
                        self.trigger_buf.append(byte)
                        self._write(bytes([byte]))
                        if byte == 0x0A:
                            self.trigger_seen = True
                        continue
                    self.trigger_seen = True
                    self._write(bytes([byte]))
                    continue
                seq = idx // self.frame_len
                off = idx % self.frame_len
                idx += 1
                out = bytearray([byte])
                if self.kind == "echo-ok":
                    pass
                elif self.kind == "echo-drop-one":
                    if seq == 2 and off == 7:
                        out.clear()
                elif self.kind == "echo-corrupt-crc":
                    if seq == 2 and off == self.frame_len - 1:
                        out[0] ^= 0xFF
                elif self.kind == "echo-bad-byte":
                    if seq == 0 and off == 5:
                        out[0] ^= 0x01
                elif self.kind == "echo-timeout":
                    if seq == 1:
                        out.clear()
                elif self.kind == "loopback-corrupt":
                    if idx == 101:  # 1-based 第 101 个字节（idx 先自增了）
                        out[0] ^= 0x01
                self._write(bytes(out))

    def _stream_lines(self) -> None:
        time.sleep(0.15)
        n = 1
        while not self.stop.is_set():
            v = n % 100
            line = f"TICK:{n:05d},V:{v:02d}\r\n"
            if self.kind == "stream-gap" and n == 5:
                n += 1
                continue
            if self.kind == "stream-badv" and n == 3:
                line = f"TICK:{n:05d},V:{(v + 1) % 100:02d}\r\n"
            if self.kind == "stream-jitter":
                pause = 0.01 if n % 2 else 0.40
            else:
                pause = 0.04
            self._write(line.encode("ascii"))
            n += 1
            end = time.monotonic() + pause
            while time.monotonic() < end and not self.stop.is_set():
                time.sleep(0.005)

    def run(self) -> None:
        try:
            if self.kind.startswith("stream-"):
                self._stream_lines()
            else:
                self._echo_stream()
        finally:
            pass


FIXTURES = {
    "loopback-ok": "适配器回环：全部字节原样返回",
    "loopback-corrupt": "适配器回环：第 100 个字节被改坏",
    "echo-ok": "板端回显：逐字节正确",
    "echo-drop-one": "板端回显：第 3 轮丢第 8 个字节",
    "echo-corrupt-crc": "板端回显：第 3 轮 CRC 字节被改坏",
    "echo-bad-byte": "板端回显：第 1 轮第 6 个字节被改坏",
    "echo-timeout": "板端回显：第 2 轮完全不应答",
    "stream-ok": "板端节拍：n 连续、V 正确、抖动小",
    "stream-gap": "板端节拍：跳过 n=5（递增断）",
    "stream-badv": "板端节拍：n=3 的 V 不等于 n%100",
    "stream-jitter": "板端节拍：间隔 10/400 ms 交替（抖动大）",
}


def fixture_mode(fixture: str) -> str:
    if fixture.startswith("loopback-"):
        return "loopback"
    if fixture.startswith("echo-"):
        return "echo"
    return "stream"


# ───────────────────────────── 输出 ─────────────────────────────


def emit(doc: dict, as_json: bool) -> None:
    if as_json:
        print(json.dumps(doc, ensure_ascii=False, indent=2))
        return
    print(f"档位 {doc['mode']} ｜ 串口 {doc.get('port') or doc.get('fixture')} ｜ 波特率 {doc['baud']}")
    for chk in doc.get("checks", []):
        mark = "PASS" if chk["ok"] else "FAIL"
        print(f"  [{mark}] {chk['name']}: {chk['detail']}")
    stats = doc.get("stats", {})
    if doc["mode"] == "echo":
        print(
            "  统计：轮数 {}/{} ｜ 丢字节 {} ｜ 错字节 {} ｜ 超时 {} ｜ CRC 错 {} ｜ "
            "吞吐 {:.1f} B/s ｜ 用时 {:.3f} s".format(
                stats.get("rounds_ok", 0),
                stats.get("rounds_expected", 0),
                stats.get("lost_bytes", 0),
                stats.get("bad_bytes", 0),
                stats.get("timeouts", 0),
                stats.get("crc_errors", 0),
                stats.get("throughput_bps", 0.0),
                stats.get("elapsed_s", 0.0),
            )
        )
    elif doc["mode"] == "stream":
        print(
            "  统计：行数 {} ｜ 递增断 {} ｜ V 错 {} ｜ 间隔均值 {} ms ｜ 抖动 std {} ms ｜ "
            "min {} / max {} ms".format(
                stats.get("lines", 0),
                stats.get("sequence_gaps", 0),
                stats.get("v_mismatches", 0),
                stats.get("interval_mean_ms"),
                stats.get("interval_stdev_ms"),
                stats.get("interval_min_ms"),
                stats.get("interval_max_ms"),
            )
        )
    else:
        print(
            "  统计：发送 {} B ｜ 收到 {} B ｜ 丢 {} B ｜ 错 {} B ｜ 吞吐 {:.1f} B/s".format(
                stats.get("bytes_sent", 0),
                stats.get("bytes_received", 0),
                stats.get("lost_bytes", 0),
                stats.get("mismatched_bytes", 0),
                stats.get("throughput_bps", 0.0),
            )
        )
    for err in doc.get("errors", [])[:5]:
        print(f"  ERROR {err.get('kind')}: {err.get('message')} {dict((k, v) for k, v in err.items() if k not in ('message', 'kind', 'diffs', 'sample'))}")
    print("结果：" + ("通过" if doc["ok"] else "失败"))


# ───────────────────────────── main ─────────────────────────────


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        description="串口自检（适配器回环 / 板端回显 / 板端节拍流）",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    mode = p.add_mutually_exclusive_group()
    mode.add_argument("--loopback", action="store_true", help="适配器回环（需 TX↔RX 短接）")
    mode.add_argument("--echo", action="store_true", help="板端逐字节回显")
    mode.add_argument("--stream", action="store_true", help="板端 TICK 节拍流")
    p.add_argument("--port", help="串口设备（如 /dev/cu.usbserial-1110）")
    p.add_argument("--baud", type=int, default=DEFAULT_BAUD, help=f"波特率（默认 {DEFAULT_BAUD}）")
    p.add_argument("--rounds", type=int, default=DEFAULT_ROUNDS, help=f"回显轮数（默认 {DEFAULT_ROUNDS}）")
    p.add_argument("--bytes", type=int, default=DEFAULT_BYTES, help=f"每轮字节数（默认 {DEFAULT_BYTES}）")
    p.add_argument("--timeout", type=float, default=DEFAULT_TIMEOUT, help=f"单轮读超时秒（默认 {DEFAULT_TIMEOUT}）")
    p.add_argument("--duration", type=float, default=DEFAULT_DURATION, help=f"节拍流观察时长秒（默认 {DEFAULT_DURATION}）")
    p.add_argument("--max-jitter-ms", type=float, default=DEFAULT_MAX_JITTER_MS, help=f"抖动阈值毫秒（默认 {DEFAULT_MAX_JITTER_MS}）")
    p.add_argument("--min-ticks", type=int, default=3, help="节拍流至少收多少行（默认 3）")
    p.add_argument("--boot-wait", type=float, default=DEFAULT_BOOT_WAIT, help=f"打开串口后等应用启动的秒数（默认 {DEFAULT_BOOT_WAIT}）")
    p.add_argument(
        "--encoding",
        choices=["raw", "hex-line"],
        default="raw",
        help="回显档的线上编码：raw = 原始字节；hex-line = 每轮十六进制文本一行（C 后端 take_line 用，每轮 ≤16 B）",
    )
    p.add_argument("--json", action="store_true", help="输出机读 JSON")
    p.add_argument("--fixture", choices=sorted(FIXTURES), help="用 PTY 夹具模拟板子（无需硬件）")
    p.add_argument("--list-fixtures", action="store_true", help="列出夹具")
    return p


def resolve_mode(args) -> str:
    if args.fixture:
        return fixture_mode(args.fixture)
    if args.loopback:
        return "loopback"
    if args.stream:
        return "stream"
    return "echo"


def run_fixture(args, mode: str) -> dict:
    master, slave = pty.openpty()
    # 夹具端也设 raw，避免 PTY 的行规程把 \r\n 改掉。
    try:
        attrs = termios.tcgetattr(slave)
        iflag, oflag, cflag, lflag, isp, osp, cc = attrs
        iflag &= ~(termios.ICRNL | termios.INLCR | termios.IXON | termios.IXOFF)
        oflag &= ~termios.OPOST
        lflag &= ~(termios.ECHO | termios.ICANON | termios.ISIG | termios.IEXTEN)
        cc = list(cc)
        cc[termios.VMIN] = 0
        cc[termios.VTIME] = 0
        termios.tcsetattr(slave, termios.TCSANOW, [iflag, oflag, cflag, lflag, isp, osp, cc])
    except termios.error:
        pass
    os.set_blocking(master, False)
    stop = threading.Event()
    board = FakeBoard(master, args.fixture, args.bytes, stop, args.encoding)
    board.start()
    try:
        slave_path = os.ttyname(slave)
    except OSError:
        slave_path = f"<pty-fd:{slave}>"
    ser = SerialPort(slave_path, args.baud, preopened_fd=slave)
    try:
        ser.open()
        return run_mode(args, mode, ser, boot_wait=0.02)
    finally:
        stop.set()
        board.join(timeout=1.0)
        ser.close()
        try:
            os.close(master)
        except OSError:
            pass
        try:
            os.close(slave)
        except OSError:
            pass


def run_mode(args, mode: str, ser: SerialPort, boot_wait: float) -> dict:
    if mode == "loopback":
        result = run_loopback(ser, args.timeout)
    elif mode == "echo":
        result = run_echo(
            ser, args.rounds, args.bytes, args.timeout, boot_wait, args.encoding
        )
    else:
        result = run_stream(
            ser,
            args.duration,
            boot_wait,
            args.max_jitter_ms,
            args.min_ticks,
        )
    return result


def main(argv: list[str]) -> int:
    args = build_parser().parse_args(argv)
    if args.list_fixtures:
        for name in sorted(FIXTURES):
            print(f"{name}: {FIXTURES[name]}")
        return 0
    if not args.port and not args.fixture:
        print("需要 --port（真串口）或 --fixture（PTY 夹具）", file=sys.stderr)
        return 2
    if args.bytes < 6:
        print("--bytes 至少 6", file=sys.stderr)
        return 2
    if args.encoding == "hex-line" and args.bytes > 16:
        print("--encoding hex-line 时 --bytes 最多 16（C 后端 take_line 的行缓冲 32 B）", file=sys.stderr)
        return 2
    mode = resolve_mode(args)
    doc = {
        "tool": TOOL,
        "schema": SCHEMA,
        "mode": mode,
        "port": args.port,
        "fixture": args.fixture,
        "baud": args.baud,
        "encoding": args.encoding if mode == "echo" else None,
        "ok": False,
        "checks": [],
        "stats": {},
        "errors": [],
    }
    try:
        if args.fixture:
            result = run_fixture(args, mode)
        else:
            ser = SerialPort(args.port, args.baud)
            ser.open()
            try:
                result = run_mode(args, mode, ser, args.boot_wait)
            finally:
                ser.close()
    except (SerialError, OSError) as exc:
        doc["errors"] = [{"kind": "serial", "message": str(exc)}]
        doc["checks"] = [{"name": "serial", "ok": False, "detail": str(exc)}]
        emit(doc, args.json)
        return 3
    doc.update(result)
    doc["ok"] = all(chk["ok"] for chk in doc.get("checks", [])) and not doc.get("errors")
    # fixture 的 echo 检查里，`errors` 只记第一处失败；`ok` 仍以 checks 为准。
    emit(doc, args.json)
    return 0 if doc["ok"] else 1


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except KeyboardInterrupt:
        sys.exit(130)
