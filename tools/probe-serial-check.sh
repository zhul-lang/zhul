#!/usr/bin/env bash
# STM32 串口引导真板验收（R4 的硬要求）：AN3155 烧写 + 读回逐字节校验 + Go 跑起来。
#
# 为什么要有这个脚本：**未验证的东西不许假装验证过**。串口引导的真板验收需要
#   ① 一个 USB-TTL（或任何能把主机串口接到芯片的适配器）
#   ② 手动把 BOOT0 拉高（BOOT1 保持低）后复位 —— 芯片进 ROM 引导
#   ③ 接线：USB-TTL 的 RX ← 芯片 PA9(TX)，TX → 芯片 PA10(RX)，GND 共地
# 本机现在**没有 USB-TTL**（`zl probe list --format json` 的 result.serialPorts 里只有
# 蓝牙/调试控制台，没有 usbserial / usbmodem 之类），所以真板这一格是
# 「未验证：缺 USB-TTL」。脚本把整条命令序列原样固化下来，接上线就能一键复跑，
# 并把每一步的 JSON 原样打出来（汇报里贴的就是它的输出）。
#
# 注意：克隆版 ST-Link **没有虚拟串口**（VCP）—— 别拿它顶替 USB-TTL（已核实）。
#
# 用法：
#   tools/probe-serial-check.sh --port /dev/cu.usbserial-XXXX
#   tools/probe-serial-check.sh --port /dev/ttyUSB0 --baud 115200 --bin path/to/app.bin
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
zl="$root/target/debug/zl"
bin="$root/wokwi/stm32f103c8-bluepill/fw/app.bin"
addr="0x08000000"
probe="zhul/stm32-an3155"
baud="115200"
port=""

while [ $# -gt 0 ]; do
  case "$1" in
    --port) port="$2"; shift 2 ;;
    --baud) baud="$2"; shift 2 ;;
    --bin) bin="$2"; shift 2 ;;
    --addr) addr="$2"; shift 2 ;;
    --probe) probe="$2"; shift 2 ;;
    *) echo "未知参数：$1" >&2; exit 2 ;;
  esac
done

if [ ! -x "$zl" ]; then
  echo "== 先构建 zl（cargo build -p zl）"
  (cd "$root" && cargo build -p zl) || exit 1
fi

echo "== 产物：$bin"
[ -f "$bin" ] || { echo "产物不存在：$bin" >&2; exit 2; }
echo "   大小：$(wc -c < "$bin") B"

echo
echo "== 0/6 串口候选（result.serialPorts；USB-TTL 通常叫 /dev/cu.usbserial-* 或 /dev/cu.usbmodem*）"
"$zl" probe list --format json | python3 -c '
import json, sys
doc = json.load(sys.stdin)
ports = doc["result"].get("serialPorts") or []
print("   候选：" + ("、".join(ports) if ports else "（一个都没有）"))
for p in doc["result"]["probes"]:
    if p["name"] == "zhul/stm32-an3155":
        print("   探针 {} backend={} present={}".format(p["name"], p["backend"], p["present"]))
'

if [ -z "$port" ]; then
  cat <<EOF

== 未验证：缺 USB-TTL
没有给 「--port」，而且本机没有可用的 USB-TTL（串口引导需要一根）。
下面就是接上之后本脚本会**原样执行**的命令序列（现在不跑，也不假装跑过）：

  1) 接线（AN2606 Table 45 p.116）：USB-TTL 的 RX ← 芯片 PA9(TX)，TX → 芯片 PA10(RX)，GND 共地
  2) 进引导（AN2606 Table 2 Pattern 1 p.34）：BOOT0=1、BOOT1=0，然后复位
  3) 跑（8E1，波特率 1200..115200，AN3155 §2 p.6）：

  $zl probe list --format json
  $zl flash        $bin --probe $probe --port <串口> --addr $addr --baud $baud --format json
  $zl probe verify $bin --probe $probe --port <串口> --addr $addr --baud $baud --format json
  $zl probe reset       --probe $probe --port <串口> --addr $addr --baud $baud --format json   # Go：跳到应用

判定：「probe verify」的 result.mismatches 必须为 0；「flash」之后设备仍在 ROM 引导里
（本后端**不**自动跳转），所以「verify」能在同一次引导会话里接着读回；最后用「reset」（Go）
把应用跑起来 —— 把 BOOT0 跳回 0 再复位，板子才会从 Flash 启动。
EOF
  exit 3
fi

echo
echo "== 1/6 探针与芯片事实（干跑，**不碰串口**）"
"$zl" flash "$bin" --probe "$probe" --port "$port" --addr "$addr" --baud "$baud" --dry-run --format json || exit 1

echo
echo "== 2/6 烧写（AN3155：同步 7F → Get → Get ID → Get Version → 整片擦除 → Write Memory 分块）"
"$zl" flash "$bin" --probe "$probe" --port "$port" --addr "$addr" --baud "$baud" --format json || exit 1

echo
echo "== 3/6 读回逐字节校验（Read Memory 11 EE 分块读，本仓库自己比对）"
"$zl" probe verify "$bin" --probe "$probe" --port "$port" --addr "$addr" --baud "$baud" --format json || exit 1

echo
echo "== 4/6 读 Flash 头 16 字节（Read Memory 11 EE；向量表前两字应是 SP/Reset）"
echo "   （芯片 ID 与协议版本在每个动作的 result.chipId / result.protocolVersion 里：期望 0x0410）"
"$zl" probe read 0x08000000 16 --probe "$probe" --port "$port" --baud "$baud" --format json || exit 1

echo
echo "== 5/6 Go：跳到应用（0x08000000；设备随即离开 ROM 引导，之后的命令都要重新进引导）"
"$zl" probe reset --probe "$probe" --port "$port" --addr "$addr" --baud "$baud" --format json || exit 1

echo
echo "== 6/6 逐帧字节账（每次动作的 result.frames 都在 JSON 里；这里把最后一次的帧打出来）"
"$zl" probe erase --probe "$probe" --port "$port" --baud "$baud" --format json \
  | python3 -c 'import json,sys; d=json.load(sys.stdin); print("\n".join("   " + f for f in d["result"].get("frames", [])))'

cat <<'EOF'

== 全过：真板串口引导烧写 + 读回逐字节校验 + Go
收尾（人工）：把 BOOT0 跳回 0 并复位 —— 板子这才从 Flash 启动（ROM 引导只在 BOOT0=1 时进）。
EOF
