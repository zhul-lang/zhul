#!/bin/bash
# 轮询等真板进串口引导 → 烧 **P2 灯塔**固件 → 校验 → reset(Go) → 读 90 秒 PA9 时间线。
#
# 为什么是"轮询"：进引导必须**人手**把 BOOT0 拉高再按 RESET（UM Rev1.5 §1.4 Table 1-3 p.29：
# 引脚电平在复位后 CK_SYS 的第 4 个上升沿采样）—— 软件拉不了 BOOT0。所以脚本只能反复
# 试 sync，用户按下 RESET 的那一次就会成功。
#
# 用法：bash p0-poll.sh [秒数]      （默认读 90 秒）
set -u
ROOT="/Users/zhouqiyu/Documents/InteElectron/zhul"
EX="$ROOT/examples/gd32vf103-ladder"
BIN="$EX/target/zl-build/rv32imac-release-main/app.bin"
ZL="$ROOT/target/debug/zl"
LOG="/tmp/gd32_ladder_p2.log"
SECS="${1:-90}"
DEADLINE=$(( $(date +%s) + 1800 ))   # 最多等 30 分钟
cd "$EX" || exit 1   # zl 必须从示例目录跑：芯片包事实由最近的 zl.toml 解析（在仓库根会 E9320 missing=chip-package）
: > "$LOG"
echo "[$(date '+%H:%M:%S')] 目标：$BIN ($(stat -f%z "$BIN") 字节, $(shasum -a 256 "$BIN" | cut -c1-16)…)" >> "$LOG"
port=$(ls /dev/cu.usbserial-* 2>/dev/null | head -1)
if [ -z "${port}" ]; then
  echo "[$(date '+%H:%M:%S')] 没有 /dev/cu.usbserial-*（USB-TTL 没插？）" >> "$LOG"
  exit 1
fi
echo "[$(date '+%H:%M:%S')] 串口 ${port}；等他进引导（BOOT0 高 + RESET）" >> "$LOG"
while [ "$(date +%s)" -lt "$DEADLINE" ]; do
  if "$ZL" probe flash "$BIN" --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1; then
    echo "[$(date '+%H:%M:%S')] FLASH OK" >> "$LOG"
    "$ZL" probe verify "$BIN" --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] VERIFY rc=$?" >> "$LOG"
    "$ZL" probe reset --probe zhul/gd32vf103-usart --port "${port}" >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] RESET(Go 0x08000000) rc=$?；开始读 ${SECS} 秒" >> "$LOG"
    # 灯塔脚本要读得久一点：8 条里程碑的脉冲（每条最多 10 个 ~300 ms 方波）本身就要几十秒
    PYTHONUTF8=1 python3 "$ROOT/examples/gd32vf103-bringup/read_timeline.py" "${port}" "${SECS}" >> "$LOG" 2>&1
    echo "[$(date '+%H:%M:%S')] 读串口结束" >> "$LOG"
    exit 0
  fi
  sleep 3
done
echo "[$(date '+%H:%M:%S')] TIMEOUT：30 分钟内没进引导" >> "$LOG"
exit 1
