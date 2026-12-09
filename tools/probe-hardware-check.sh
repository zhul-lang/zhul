#!/usr/bin/env bash
# ST-Link 真板验收（R3 的硬要求）：烧 + 读回逐字节校验 + 复位后读寄存器与节拍。
#
# 为什么要有这个脚本：**未验证的东西不许假装验证过**。本机现在没有调试探针
# （`st-info --probe` → `Found 0 stlink programmers`），所以真板这一格是
# 「未验证：硬件不在」。脚本把整条命令序列**原样固化**下来，插上探针就能一键复跑，
# 并把每一步的 JSON 原样打出来（汇报里贴的就是它的输出）。
#
# 用法：
#   tools/probe-hardware-check.sh                     # 默认 zhul/probe-rs + STM32F103C8
#   tools/probe-hardware-check.sh --probe zhul/stlink   # 换厂商工具后端（同一条命令面）
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
zl="$root/target/debug/zl"
fw="$root/wokwi/stm32f103c8-bluepill/fw"
bin="$fw/app.bin"
sym="$fw/app.sym"
addr="0x08000000"
probe="zhul/probe-rs"
chip="STM32F103C8"

while [ $# -gt 0 ]; do
  case "$1" in
    --probe) probe="$2"; shift 2 ;;
    --chip) chip="$2"; shift 2 ;;
    --bin) bin="$2"; shift 2 ;;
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
echo "== 1/6 探针与能力矩阵（agent 先查这个）"
"$zl" probe list --format json || exit 1

present="$("$zl" probe list --format json | python3 -c '
import json, sys
doc = json.load(sys.stdin)
name = sys.argv[1]
for p in doc["result"]["probes"]:
    if p["name"] == name:
        print("yes" if p["present"] else "no")
        break
else:
    print("missing")
' "$probe")"

if [ "$present" != "yes" ]; then
  cat <<EOF

== 未验证：硬件不在
探针 \`$probe\` 现在不可用（未插上 / 打不开 / 工具不在 PATH）。
下面就是插上探针后本脚本会**原样执行**的命令序列（现在不跑，也不假装跑过）：

  $zl flash   $bin --probe $probe --chip $chip --addr $addr --format json
  $zl probe verify $bin --probe $probe --chip $chip --addr $addr --format json
  $zl probe reset  --probe $probe --chip $chip --format json
  $zl probe read   0xE000E010 8 --probe $probe --chip $chip --format json
  $zl probe read   <zl_tick_ms> 4 --probe $probe --chip $chip --format json   # 隔 1 s 再读一次
  $zl probe regs   --probe $probe --chip $chip --format json

判定：verify 的 result.mismatches 必须为 0；两次读到的 zl_tick_ms 必须严格递增。
EOF
  exit 3
fi

echo
echo "== 2/6 烧写（probe-rs 原生后端；不经过 st-flash）"
"$zl" flash "$bin" --probe "$probe" --chip "$chip" --addr "$addr" --format json || exit 1

echo
echo "== 3/6 读回逐字节校验（probe-rs 的 verify：把 flash 读回来与产物比）"
"$zl" probe verify "$bin" --probe "$probe" --chip "$chip" --addr "$addr" --format json || exit 1

echo
echo "== 4/6 复位并运行"
"$zl" probe reset --probe "$probe" --chip "$chip" --format json || exit 1

echo
echo "== 5/6 读 SysTick（CTRL 0xE000E010 / LOAD 0xE000E014，各 4 字节）"
"$zl" probe read 0xE000E010 8 --probe "$probe" --chip "$chip" --format json || exit 1

echo
echo "== 6/6 zl_tick_ms 递增（地址从 app.sym 读，不写死）"
tick="$(grep -E ' zl_tick_ms$' "$sym" | head -1 | awk '{print "0x"$1}')"
if [ -z "$tick" ]; then
  echo "app.sym 里没有 zl_tick_ms：$sym" >&2
  exit 1
fi
echo "   zl_tick_ms @ $tick"
a="$("$zl" probe read "$tick" 4 --probe "$probe" --chip "$chip" --format json)"
sleep 1
b="$("$zl" probe read "$tick" 4 --probe "$probe" --chip "$chip" --format json)"
echo "$a"
echo "$b"
python3 - "$a" "$b" <<'PY'
import json
import sys

def tick(doc):
    return int(doc["result"]["bytes"], 16)

first = tick(json.loads(sys.argv[1]))
second = tick(json.loads(sys.argv[2]))
if second <= first:
    print("FAIL：zl_tick_ms 没有递增（{} -> {}）".format(first, second))
    sys.exit(1)
print("OK：zl_tick_ms 递增 {} -> {}（1 s 内）".format(first, second))
PY

echo
echo "== 全过：真板烧写 + 读回逐字节校验 + 复位读寄存器 + 节拍递增"
