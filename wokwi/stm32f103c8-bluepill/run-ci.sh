#!/usr/bin/env bash
# 用 Wokwi CI（wokwi-cli）**真跑一次仿真**，并用**串口文本**做机器可判定的断言。
#
# 为什么用串口文本当判据：固件每 1 秒打一行 `t=<毫秒> p=<行号>`，
# 其中 `t=` 来自 SysTick 中断推进的 tick 计数 —— 所以「等到 p=2」
# 就等于证明了「SysTick 中断真的来了、tick 真的在跑」。
# 这是本项目此前**从未验证过**的那一层（之前只验到形状/符号/寄存器偏移）。
#
# 需要一次性拿一个 CI token：https://wokwi.com/dashboard/ci
#   export WOKWI_CLI_TOKEN=wok_……
#
# 用法：wokwi/stm32f103c8-bluepill/run-ci.sh
set -euo pipefail

cd "$(dirname "$0")/../.." # 仓库根

if ! command -v wokwi-cli >/dev/null 2>&1; then
  echo "PATH 上没有 wokwi-cli。官方 CLI **不在 npm 上**（实测 npx wokwi-cli 与 @wokwi/cli 都是 registry 404）。" >&2
  echo "  可先用不需要 token 的 VS Code 扩展：F1 → Wokwi: Select Config File → Wokwi: Start Simulator" >&2
  echo "  或按 wokwi.com/ci 的指引装好 CLI 再跑本脚本。" >&2
  exit 2
fi

if [ -z "${WOKWI_CLI_TOKEN:-}" ]; then
  echo "缺 WOKWI_CLI_TOKEN（一次性）。取一个：https://wokwi.com/dashboard/ci" >&2
  echo "  export WOKWI_CLI_TOKEN=wok_……   然后重跑本脚本" >&2
  exit 2
fi

DIR=wokwi/stm32f103c8-bluepill
LOG="$DIR/fw/serial.log"
rm -f "$LOG"

echo "── 真跑仿真（12 秒仿真时间；等到串口出现 p=2 才算过）──"
# 注：`--expect-text` 没等到就会以非 0 退出（这正是我们要的断言）；
# `--serial-log-file` 把整段串口输出落盘，便于事后核对 t= 的间隔约 1000ms。
wokwi-cli "$DIR" \
  --timeout 12000 \
  --expect-text "p=2" \
  --serial-log-file "$LOG"

echo
echo "── 串口日志（「tick 真的在跑」的证据；t= 每行应相差约 1000）──"
tail -6 "$LOG" 2>/dev/null || echo "（没有日志文件：请把上面的输出整段贴回来）"
