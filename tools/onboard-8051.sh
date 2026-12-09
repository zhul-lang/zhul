#!/usr/bin/env bash
# onboard-8051.sh —— STC8H8K64U 真板上板验证包（2026-11-16 批次·一百一十四准备）
#
# 目的：把「机器码/HEX 级证据」升级成「真板实测证据」。本脚本**只构建 + 打印烧写命令与判据**，
# 不碰硬件（烧写由人决定何时执行：需要 P3.2 接地 + 重新上电进 USB-ISP 下载模式）。
#
# 前置：
#   - 板子插 USB；把 P3.2 短接到 GND 后**重新上电（USB 拔插）**，再松开 P3.2；此时板载
#     USB 枚举成 HID 设备 USB-ISP（VID:PID 34BF:1001）。
#   - 内置探针包要能物化：沙箱里 `~/.zhul` 不可写 ⇒ 必须 `ZL_HOME=<可写目录>`。
#
# 用法：
#   tools/onboard-8051.sh              # 建夹具 + 构建两个固件 + 打印烧写命令/判据
#   ZL_HOME=/tmp/zlhome tools/onboard-8051.sh
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
export ZL_HOME="${ZL_HOME:-/tmp/zhul-home}"
mkdir -p "$ZL_HOME"

zl="$root/target/debug/zl"
[ -x "$zl" ] || { echo "缺 $zl（先 cargo build -p zl）" >&2; exit 1; }

base="$root/target/zl-e2e/onboard-8051"
rm -rf "$base"
mkdir -p "$base/board/src"

# ── 板级夹具：只提供 [clock]（**假设值**，真板实测时用于频率判据；不影响 LED 可见性） ──
# STC8H8K64U 复位后默认内部 HIRC 24 MHz —— 本夹具按 24 MHz 计算 PSCR/波特率；
# **该假设本身待真板确认**（若实测频率不符，只影响"频率精确值"这条判据，不影响"在跑"）。
cat >"$base/board/zl.toml" <<'EOF'
[package]
name = "test/stc8h-onboard-board"
version = "0.1.0"
kind = "board"
description = "上板验证夹具：STC8H8K64U 最小系统板，[clock] 假设 24 MHz（待真板确认）"
license = "MIT OR Apache-2.0"
zl = ">=0.3.0"

[dependencies]
"stc/stc8h8k64u" = { path = "../../../packages/chip/stc/stc8h8k64u" }

[clock]
hse_hz = 24000000
sysclk_hz = 24000000
EOF
echo '// 上板验证夹具：只声明 [clock]（24 MHz 假设，待真板确认）。' >"$base/board/src/lib.zl"

# ── 固件 1：P3.4 软件延时翻转（不需要 [clock]，验证「烧写 + GPIO 输出」） ──
mkdir -p "$base/01-blink"
cat >"$base/01-blink/zl.toml" <<'EOF'
[package]
name = "test/onboard-01-blink"
version = "0.1.0"
kind = "app"
description = "上板验证 ①：P3.4 LED 软件延时翻转（验证烧写链路 + GPIO）"
license = "MIT OR Apache-2.0"
zl = ">=0.3.0"

[dependencies]
"test/stc8h-onboard-board" = { path = "../board" }
"stc/stc8h8k64u" = { path = "../../../../packages/chip/stc/stc8h8k64u" }
EOF
cat >"$base/01-blink/main.zl" <<'EOF'
// 上板验证 ①：P3.4 低电平点亮（LED 常亮/闪烁肉眼可见）。
// 不做精确计时（软件空转），只要能看到「亮 → 灭」循环 ⇒ 烧写成功 + GPIO 生效。
import "test/stc8h-onboard-board" as board
import "stc/stc8h8k64u" as chip

periph led: Gpio.Output on chip.p3_4

fn main() {
  loop {
    led.toggle()
    let i: u16 = 0
    while i < 30000u16 {
      i = i + 1u16
    }
  }
}
EOF

# ── 固件 2：P3.4 上跑 PWMA 通道 4（PWM4P，PS=11）慢速占空比扫描（呼吸灯） ──
mkdir -p "$base/02-pwm-breath"
cat >"$base/02-pwm-breath/zl.toml" <<'EOF'
[package]
name = "test/onboard-02-pwm-breath"
version = "0.1.0"
kind = "app"
description = "上板验证 ②：P3.4 上的 PWMA 通道 4 呼吸灯（验证多通道 PWM/PS=11/ENO 门控）"
license = "MIT OR Apache-2.0"
zl = ">=0.3.0"

[dependencies]
"test/stc8h-onboard-board" = { path = "../board" }
"stc/stc8h8k64u" = { path = "../../../../packages/chip/stc/stc8h8k64u" }
EOF
cat >"$base/02-pwm-breath/main.zl" <<'EOF'
// 上板验证 ②：P3.4 = PWM4P（ch4 唯一有效编码 PS=11，§22.7.1 印刷 p.808）。
// hz=1_000（24 MHz 假设下 PSCR=239、ARR=99 ⇒ 1000 Hz）；占空比 0→100→0 扫描 ⇒ 呼吸灯。
// 肉眼判据：LED 亮度连续变化（不是亮/灭跳变）⇒ 通道 4 的 PS/CCMR4/CCER2/ENO4P 都生效。
import "test/stc8h-onboard-board" as board
import "stc/stc8h8k64u" as chip

periph led: Pwm(hz = 1_000) on chip.p3_4

fn main() {
  led.set(50)
  loop {
    let p: u8 = 0
    while p < 100u8 {
      led.set(p)
      let i: u16 = 0
      while i < 600u16 {
        i = i + 1u16
      }
      p = p + 1u8
    }
    let q: u8 = 100
    while q > 0u8 {
      led.set(q)
      let i: u16 = 0
      while i < 600u16 {
        i = i + 1u16
      }
      q = q - 1u8
    }
  }
}
EOF

echo "== 构建上板固件（target stc/mcs51）"
rc=0
for app in 01-blink 02-pwm-breath; do
  out="$("$zl" build --release --target stc/mcs51 "$base/$app/main.zl" 2>&1)"
  status=$?
  echo "-- $app: exit=$status"
  echo "$out" | tail -3
  [ $status -ne 0 ] && rc=1
done

echo
echo "== 产物与 SHA-256"
for app in 01-blink 02-pwm-breath; do
  hexf=$(ls "$root/target/zl-build/mcs51-release-$app-main/app.hex" 2>/dev/null || true)
  binf=$(ls "$root/target/zl-build/mcs51-release-$app-main/app.bin" 2>/dev/null || true)
  if [ -n "$hexf" ]; then
    echo "-- $app"
    echo "   HEX: $hexf ($(wc -c <"$hexf" | tr -d ' ') B)"
    echo "   BIN: $binf ($(wc -c <"$binf" | tr -d ' ') B)  sha256=$(shasum -a 256 "$binf" | cut -d' ' -f1)"
  fi
done

echo
echo "== 产物自检（P3.4 = PWM4P 的通道 4 编码必须在场）"
python3 - "$root/target/zl-build/mcs51-release-02-pwm-breath-main/app.bin" <<'PY2'
import sys
b = open(sys.argv[1], "rb").read()
def has(seq):
    return any(b[i:i+len(seq)] == bytes(seq) for i in range(len(b)-len(seq)+1))
checks = {
    "EAXFR=1（43 BA 80）": [0x43, 0xBA, 0x80],
    "PS 读-改-写补 C4PS=11（90 FE B2 E0 54 3F 44 C0 F0）": [0x90,0xFE,0xB2,0xE0,0x54,0x3F,0x44,0xC0,0xF0],
    "CCMR4=FECBH=0x68（PWM 模式 1+预装载）": [0x90,0xFE,0xCB,0x74,0x68,0xF0],
    "CCER2=FECDH 读-改-写置 CC4E（E0 54 0F 44 10 F0）": [0x90,0xFE,0xCD,0xE0,0x54,0x0F,0x44,0x10,0xF0],
    "ENO4P=B6（90 FE B1 E0 44 40 F0）": [0x90,0xFE,0xB1,0xE0,0x44,0x40,0xF0],
    "CCR4 高字节 FEDBH": [0x90,0xFE,0xDB],
    "CCR4 低字节 FEDCH": [0x90,0xFE,0xDC],
    "CR1.CEN=1（90 FE C0 74 01 F0）": [0x90,0xFE,0xC0,0x74,0x01,0xF0],
}
bad = 0
for name, seq in checks.items():
    ok = has(seq)
    print(("  OK   " if ok else "  MISS ") + name)
    bad += 0 if ok else 1
sys.exit(1 if bad else 0)
PY2
[ $? -ne 0 ] && rc=1

echo
echo "== 烧写命令（板子进 USB-ISP 后执行）"
echo "   # 进下载模式：P3.2 短接 GND → 重新插 USB → 松开 P3.2"
for app in 01-blink 02-pwm-breath; do
  echo "   ZL_HOME=$ZL_HOME $zl probe flash $root/target/zl-build/mcs51-release-$app-main/app.hex --probe zhul/stc-usb-isp"
done

cat <<'EOF'

== 观察判据（每项都对上才算「真板实测 ✅」）
① 01-blink：P3.4 的 LED「亮↔灭」循环（低电平点亮；若肉眼看不到，改用万用表量 P3.4 电压在 0/3.3V 间跳）。
② 02-pwm-breath：LED 亮度**连续变化**（呼吸），不是亮灭两态跳变；示波器条件量 P3.4：1 kHz、占空比 0..100% 扫描。
③ 烧写日志：7F 握手 → 01 设波特率 → 05 准备 → 03 擦除 → 22/02 写块，全部返回成功（工具会打印逐帧结果）。

失败时先查：板子是否真的枚举成 USB-ISP（ZL_HOME=... zl probe list 里 zhul/stc-usb-isp 的 present 应为 true）；
P3.2 是否在重新上电那一刻保持接地；USB 线是否数据线（不是只充电线）。
EOF
exit $rc
