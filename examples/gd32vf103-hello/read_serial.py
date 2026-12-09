# -*- coding: utf-8 -*-
"""读 GD32VF103 应用串口：8N1 / 115200 / 无流控，select 读 N 秒，打印原始字节。

用法：python3 read_serial.py /dev/cu.usbserial-1110 [秒数]
"""
import os
import select
import sys
import termios
import time

port = sys.argv[1]
seconds = float(sys.argv[2]) if len(sys.argv) > 2 else 10.0

fd = os.open(port, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
attrs = termios.tcgetattr(fd)
attrs[0] = 0
attrs[1] = 0
attrs[2] = termios.CS8 | termios.CREAD | termios.CLOCAL
attrs[3] = 0
attrs[4] = attrs[5] = termios.B115200
attrs[6][termios.VMIN] = 0
attrs[6][termios.VTIME] = 0
termios.tcsetattr(fd, termios.TCSANOW, attrs)
termios.tcflush(fd, termios.TCIOFLUSH)

buf = b""
end = time.time() + seconds
while time.time() < end:
    r, _, _ = select.select([fd], [], [], 0.5)
    if r:
        try:
            chunk = os.read(fd, 4096)
        except OSError:
            chunk = b""
        if chunk:
            buf += chunk
            print("  +%5.2fs %3d B  %s" % (seconds - (end - time.time()), len(chunk), chunk.hex(" ")))
os.close(fd)

print("RAW_HEX:", buf.hex(" ") if buf else "(空)")
print("RAW_LEN:", len(buf))
print("RAW_TEXT:", repr(buf))
if b"ZL-BOOT-OK" in buf:
    print("VERDICT: 看到 ZL-BOOT-OK")
elif buf:
    print("VERDICT: 有字节但没有 ZL-BOOT-OK（可能是波特率/帧格式不对或别的输出）")
else:
    print("VERDICT: 一个字节都没有")
