# -*- coding: utf-8 -*-
"""读 GD32VF103 的 PA9 线（USB-TTL 的 RX ← PA9）并把**收到的字节数画成时间线**。

与 `examples/gd32vf103-hello/read_serial.py` 的区别：那个只报"收到了什么字节"，
这个报"**什么时候**收到了多少字节" —— 本轮的 P0 固件（`main.zl`）把 PA9 当普通 GPIO
输出 0.9 Hz 方波，PA9 在低电平的半个周期里会让 USB-TTL 的接收端持续产生帧错误，
于是每一段有字节、下一段没有：**时间线本身就是引脚在跳的证据**。

用法：python3 read_timeline.py /dev/cu.usbserial-1110 [秒数] [帧格(bps)]
"""
import os
import select
import sys
import termios
import time

port = sys.argv[1]
seconds = float(sys.argv[2]) if len(sys.argv) > 2 else 20.0
baud = int(sys.argv[3]) if len(sys.argv) > 3 else 115200
BPS = {
    9600: termios.B9600,
    19200: termios.B19200,
    38400: termios.B38400,
    57600: termios.B57600,
    115200: termios.B115200,
    230400: getattr(termios, "B230400", termios.B115200),
}
if baud not in BPS:
    print("不支持的波特率:", baud)
    sys.exit(2)

fd = os.open(port, os.O_RDWR | os.O_NOCTTY | os.O_NONBLOCK)
attrs = termios.tcgetattr(fd)
attrs[0] = 0  # iflag 全关：IGNBRK/BRKINT/IGNPAR 都 0 ⇒ 帧错误字节照收
attrs[1] = 0
attrs[2] = termios.CS8 | termios.CREAD | termios.CLOCAL
attrs[3] = 0
attrs[4] = attrs[5] = BPS[baud]
attrs[6][termios.VMIN] = 0
attrs[6][termios.VTIME] = 0
termios.tcsetattr(fd, termios.TCSANOW, attrs)
termios.tcflush(fd, termios.TCIOFLUSH)

BUCKET = 0.05  # 每格 50 ms
buckets = []
first = b""
total = 0
start = time.time()
end = start + seconds
while time.time() < end:
    r, _, _ = select.select([fd], [], [], BUCKET)
    n = 0
    if r:
        try:
            chunk = os.read(fd, 65536)
        except OSError:
            chunk = b""
        n = len(chunk)
        if n and len(first) < 64:
            first += chunk[: 64 - len(first)]
    total += n
    now = time.time()
    k = int((now - start) / BUCKET)
    while len(buckets) <= k:
        buckets.append(0)
    buckets[k] += n
os.close(fd)

print("PORT:", port, "BAUD:", baud, "SECONDS:", seconds)
print("TOTAL_BYTES:", total)
print("FIRST_64_HEX:", first.hex(" ") if first else "(空)")
print("每格 = %.0f ms；数字 = 该格收到的字节数（cap 显示为 9）：" % (BUCKET * 1000))
for i, c in enumerate(buckets):
    d = "9" if c >= 9 else ("." if c == 0 else str(c))
    sys.stdout.write(d)
    if (i + 1) % 20 == 0:
        sys.stdout.write("  t=%5.2fs\n" % ((i + 1) * BUCKET))
if len(buckets) % 20:
    sys.stdout.write("\n")
print("VERDICT:", "PA9 在跳（有成片的字节）" if total else "PA9 静止（0 字节）")
