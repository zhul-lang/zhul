#!/bin/bash
# 等 USB-TTL（最多 20 分钟）→ 串口引导烧写/校验/复位 → 读 10 秒原始字节。
# 真板进引导要人手 BOOT0+RST（UM Rev1.5 §1.4 Table 1-3 p.29），脚本只能重试。
set -u
ROOT="/Users/zhouqiyu/Documents/InteElectron/zhul"
EX="$ROOT/examples/gd32vf103-hello"
BIN="$EX/target/zl-build/rv32imac-release-main/app.bin"
ZL="$ROOT/target/debug/zl"
LOG="/tmp/gd32_hello_board.log"
RAW="/tmp/gd32_hello_serial.bin"
DEADLINE=$(( $(date +%s) + 1200 ))
: > "$LOG"
: > "$RAW"
echo "[$(date '+%H:%M:%S')] 目标：$BIN ($(stat -f%z "$BIN") 字节, $(shasum -a 256 "$BIN" | cut -c1-16)…)" >> "$LOG"
echo "[$(date '+%H:%M:%S')] 等串口出现（USB-TTL 插上）…" >> "$LOG"
seen=""
while [ "$(date +%s)" -lt "$DEADLINE" ]; do
  port=$(ls /dev/cu.usbserial-* 2>/dev/null | head -1)
  if [ -z "${port}" ]; then
    sleep 2
    continue
  fi
  if [ "${port}" != "$seen" ]; then
    echo "[$(date '+%H:%M:%S')] 看到串口 ${port}；请把 BOOT0 拉高 + 按 RESET（最多等 20 分钟）" >> "$LOG"
    seen="${port}"
  fi
  # 试一次烧写：板子还没进引导时会超时，等 3 秒再试。
  if "$ZL" probe flash "$BIN" --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1; then
    echo "[$(date '+%H:%M:%S')] FLASH OK" >> "$LOG"
    "$ZL" probe verify "$BIN" --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] VERIFY rc=$?" >> "$LOG"
    "$ZL" probe reset --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] RESET rc=$?；开始读 10 秒 8N1 115200" >> "$LOG"
    PYTHONUTF8=1 python3 "$EX/read_serial.py" "${port}" 10 >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] 读串口结束" >> "$LOG"
    exit 0
  fi
  echo "[$(date '+%H:%M:%S')] 本次烧写没成功（多半还没进引导），3 秒后重试" >> "$LOG"
  sleep 3
done
echo "[$(date '+%H:%M:%S')] TIMEOUT：20 分钟内没等到可用引导（或串口始终没出现）" >> "$LOG"
exit 1
