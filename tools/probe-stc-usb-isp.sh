#!/usr/bin/env bash
# probe-stc-usb-isp.sh —— 板载 USB-ISP（STC8H8K64U 内置 USB Bootloader）可行性探测。
#
# 这是**只读**探测：只 dump 描述符、只打开 HID、最多发一帧 INIT（识别芯片）。
# 本脚本与它的 C 助手**没有** erase / write / 改选项字节的命令。
#
# 用法：
#   tools/probe-stc-usb-isp.sh                  # 列设备 + 描述符 + 只验证“能打开”
#   tools/probe-stc-usb-isp.sh --init           # 再发一帧 INIT(0x00)，读芯片 ID/版本/FOSC
#   tools/probe-stc-usb-isp.sh --handshake      # INIT + BAUD_SET/BAUD_CHECK（同一份公开实现）
#   tools/probe-stc-usb-isp.sh --any            # PID 未知时只按 VID 0x34BF 匹配
#
# 所有原始文本都会存到 $TMPDIR/stc-usb-isp-<时间>/，便于把「原始证据」贴进文档。
#
# 依赖：macOS 自带 ioreg / hidutil / IOKit；libusb-1.0 用本机已装的
# （/opt/homebrew 或 /usr/local）。**不联网、不装任何包**。没有 libusb 时
# 退化为纯 ioreg 路径（仍能给出 VID/PID/字符串/接口/端点线索）。
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
src="$root/tools/probe-stc-usb-isp.c"
bin="$root/target/probe-stc-usb-isp"
outdir="${TMPDIR:-/tmp}/stc-usb-isp-$(date +%Y%m%d-%H%M%S)"
mkdir -p "$outdir"

echo "== 0. 证据目录：$outdir"
echo "   本脚本只读：不擦除、不写 Flash、不改选项字节。"

# ---------- 1. 原始 ioreg / system_profiler / hidutil ----------
ioreg -p IOUSB -l -w0 >"$outdir/ioreg-IOUSB.txt" 2>&1
ioreg -r -c IOUSBHostDevice -l -w0 >"$outdir/ioreg-hostdev.txt" 2>&1
system_profiler SPUSBDataType >"$outdir/system_profiler.txt" 2>/dev/null || true
hidutil list >"$outdir/hidutil.txt" 2>/dev/null || true

echo
echo "== 1. ioreg -p IOUSB 里的 USB-ISP 原始块 =="
if grep -q "USB-ISP" "$outdir/ioreg-IOUSB.txt"; then
  grep -n -B4 -A120 "USB-ISP" "$outdir/ioreg-IOUSB.txt"
else
  echo "当前 ioreg 里没有 USB-ISP。接在机器上的 USB 设备只有："
  grep -o '"kUSBProductString" = "[^"]*"' "$outdir/ioreg-IOUSB.txt" 2>/dev/null || echo "  （一个都没读到）"
  echo "提示：USB-ISP 需要「P3.2 接地 + 重新上电」才会枚举；纯上电不按 BOOT 会直接跑用户程序。"
fi

echo
echo "== 2. hidutil 里的 0x34BF（STC 的 VID）=="
if grep -qi "0x34bf" "$outdir/hidutil.txt"; then
  grep -i "0x34bf" "$outdir/hidutil.txt"
else
  echo "（没有条目。hidutil 只读枚举，不需要额外权限。）"
fi

# ---------- 3. 编译并运行 C 助手 ----------
echo
echo "== 3. libusb 描述符 + IOHID 打开/握手 =="
inc=""
lib=""
for p in /opt/homebrew /usr/local; do
  [ -z "$inc" ] && [ -f "$p/include/libusb-1.0/libusb.h" ] && inc="$p/include"
  if [ -z "$lib" ] && { [ -f "$p/lib/libusb-1.0.dylib" ] || [ -f "$p/lib/libusb-1.0.a" ]; }; then
    lib="$p/lib"
  fi
done

if [ -z "$inc" ] || [ -z "$lib" ]; then
  echo "本机没有 libusb 头/库（$inc / $lib）：跳过 C 助手，只用上面的 ioreg 证据。"
  echo "（不联网安装；这是如实降级。）"
  exit 3
fi

if [ ! -x "$bin" ] || [ "$src" -nt "$bin" ]; then
  echo "编译 $src ..."
  "${CC:-clang}" -O2 -Wall -Wextra -o "$bin" "$src" \
    -I"$inc" -L"$lib" -lusb-1.0 -framework IOKit -framework CoreFoundation \
    2>"$outdir/build.log"
  if [ $? -ne 0 ]; then
    echo "编译失败，原文："
    sed -n '1,40p' "$outdir/build.log"
    exit 2
  fi
fi

"$bin" "$@" 2>&1 | tee "$outdir/probe.txt"
rc=${PIPESTATUS[0]}

echo
case "$rc" in
  0) echo "== 结论：设备在，且（按传入参数）打开/握手成功 ==" ;;
  3) echo "== 结论：没找到设备（未接入 / PID 不符）⇒ 本机现在无法判定 ==" ;;
  4) echo "== 结论：找到了但**打不开**（权限或独占）⇒ 见上面的 IOReturn 原文 ==" ;;
  5) echo "== 结论：能打开，但 1 s 内没有应答 ⇒ 值得继续查帧/端点 ==" ;;
  *) echo "== 结论：退出码 $rc ==" ;;
esac
echo "原始文件都在：$outdir"
exit "$rc"
