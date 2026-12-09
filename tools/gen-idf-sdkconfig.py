#!/usr/bin/env python3
"""由 `vendor/idf/sdkconfig` 生成 `vendor/idf/sdkconfig.h`（机械转换 + 一处**具名覆盖**）。

为什么需要：esp-idf 的头文件按 `sdkconfig.h` 里的 `CONFIG_*` 取宏（例：`esp_wifi.h` 会
按 `CONFIG_ESP_WIFI_*` 决定结构体成员），而归档是用 **那一份 sdkconfig** 编的 ⇒ 我们的
编译单元必须看到**同一组宏**。`sdkconfig.h` 是 Kconfig 工具（kconfiglib）的产物，
这里按它同样的规则做**机械转换**：

  `CONFIG_X=y`      → `#define CONFIG_X 1`
  `CONFIG_X=n`      → 不定义（kconfiglib 也不定义）
  `CONFIG_X=123`    → `#define CONFIG_X 123`
  `CONFIG_X="abc"`  → `#define CONFIG_X "abc"`
  `# CONFIG_X is not set` → 不定义

**不做**的事：不解析 depends_on/choice 逻辑（那是 Kconfig 求值，sdkconfig 已经是结果）。

## 与控制台有关的一处覆盖（`CONSOLE_OVERRIDES`）

上游那份 sdkconfig 是 esp32-arduino-libs 用 `CONFIG_ESP_CONSOLE_UART_DEFAULT=y`（控制台
在 **UART0**）编出来的，我们**不改 `sdkconfig` 文件本身**（上游 Kconfig 输出，SHA-256 记在
`vendor/idf/SOURCE`，改了就说不清"归档是哪份配置编的"），而是在**生成 `sdkconfig.h`
这一步**按 Kconfig 的求值结果改这几行 —— 因为这一板（合宙 AirM2M CORE ESP32-C3）的
USB-C 直连芯片**内置的 USB Serial/JTAG**，UART0 只引到排针。

出处（esp-idf **v5.1.4**，`components/esp_system/Kconfig`，SHA-256
`905189bd34f16af493be8dc74aee0bead82af042dba9fee2fc2ff1d467997add`）：

  · `:214-246` `choice ESP_CONSOLE_UART`（`prompt "Channel for console output"`）里面有
    `ESP_CONSOLE_UART_DEFAULT` `:232`、`ESP_CONSOLE_USB_SERIAL_JTAG` `:238`（`depends on
    SOC_USB_SERIAL_JTAG_SUPPORTED`）等五项 —— **choice 的成员互斥**：同一时刻只有一项 =y，
    所以 `ESP_CONSOLE_UART_DEFAULT` 与 `ESP_CONSOLE_USB_SERIAL_JTAG` **不能同时开**。
  · `:248-268` `choice ESP_CONSOLE_SECONDARY` 里 `:260-267`
    `ESP_CONSOLE_SECONDARY_USB_SERIAL_JTAG` 带 `depends on !ESP_CONSOLE_USB_SERIAL_JTAG`
    ⇒ 主控制台已经是 USB 时，**次控制台不能再选 USB**（只能 `ESP_CONSOLE_SECONDARY_NONE`）。
  · `:270-273` `config ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED`（内部符号，无 prompt）
    `default y if ESP_CONSOLE_USB_SERIAL_JTAG || ESP_CONSOLE_SECONDARY_USB_SERIAL_JTAG`
    ⇒ **要它 =y，主控制台选 USB 就够了**（不必手写；本文件里它是推导出来的）。
  · `:275-278` `config ESP_CONSOLE_UART`（内部符号）`default y if ESP_CONSOLE_UART_DEFAULT
    || ESP_CONSOLE_UART_CUSTOM` ⇒ 主控制台不是 UART 时它应为**未定义**（连带
    `ESP_CONSOLE_UART_NUM` / `_BAUDRATE` 一并消失）。

**覆盖的效力范围（必须说清）**：`sdkconfig.h` 只被**我们自己用 clang 编的**那些编译单元
看到（`idf.toml` 的 `force_include`）；预编译归档（`vendor/idf/lib/*.a`）**已经按上游那份
sdkconfig 编完了** ⇒ 覆盖**改变不了归档里的行为**，也不打算改。所以让字节真的出现在
USB 口上的是芯片包 `registers.c` 里的 USB Serial/JTAG 控制台实现（这段实现正是用
`CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED` 开关的 —— 覆盖与实现同源，改一处就同步）。

**每颗芯片的覆盖表不同**：`esp32c3` 有上面那组控制台覆盖（这一板的 USB-C 直连
USB Serial/JTAG）；`esp32c6` **没有覆盖**（这块板子是 CH343 → UART0，上游的
`CONFIG_ESP_CONSOLE_UART_DEFAULT=y` 正是我们要的）⇒ 纯机械转换，一个符号都不动。

用法：`python3 tools/gen-idf-sdkconfig.py [--chip esp32c3|esp32c6] [--check]`
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

# 覆盖表：`符号 -> 新值`（`None` = 未定义/不出现）。
# 值必须与 Kconfig **求值结果**一致（理由与逐行出处见模块 docstring 的「与控制台有关的一处覆盖」）。
# 只碰控制台这七个符号，其它 CONFIG_* 一律逐字照转。
C3_CONSOLE_OVERRIDES: dict[str, str | None] = {
    "CONFIG_ESP_CONSOLE_UART_DEFAULT": None,
    "CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG": "y",
    "CONFIG_ESP_CONSOLE_SECONDARY_USB_SERIAL_JTAG": None,
    "CONFIG_ESP_CONSOLE_SECONDARY_NONE": "y",
    "CONFIG_ESP_CONSOLE_UART": None,
    "CONFIG_ESP_CONSOLE_UART_NUM": None,
    "CONFIG_ESP_CONSOLE_UART_BAUDRATE": None,
}

# 派生符号：由 Kconfig 的 `default y if ...` 推出来，不写进覆盖表，只在这里**断言**
# 覆盖之后它仍然是 y（改错了就在 `--check` 前炸出来，而不是静默少一个宏）。
C3_DERIVED_REQUIRED = {
    "CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED": "1",
}

# 每颗芯片一张表。`overrides` 为空 = 纯机械转换（C6 走这条：CH343 接 UART0，
# 上游 sdkconfig 的控制台选择正是我们想要的）。
CHIPS: dict[str, dict] = {
    "esp32c3": {"overrides": C3_CONSOLE_OVERRIDES, "derived": C3_DERIVED_REQUIRED},
    "esp32c6": {"overrides": {}, "derived": {}},
}


def build(chip: str = "esp32c3") -> str:
    cfg = CHIPS[chip]
    overrides: dict[str, str | None] = cfg["overrides"]
    derived: dict[str, str] = cfg["derived"]
    out = [
        "/* 由 tools/gen-idf-sdkconfig.py 从 sdkconfig 机械生成（**不要手改**）。",
        " * 输入：vendor/idf/sdkconfig（esp-arduino-libs 同一个 commit 的 Kconfig 输出）。",
        *(
            [
                " * 唯一偏离上游的地方是控制台那一组（CONSOLE_OVERRIDES）：主控制台改为内置",
                " * USB Serial/JTAG。理由/出处/效力范围见该脚本的 docstring —— 覆盖只影响我们",
                " * 自己编的编译单元，**不改变**预编译归档里的行为。 */",
            ]
            if overrides
            else [
                " * 这颗芯片**没有覆盖**（控制台就是上游的 UART0）⇒ 纯机械转换，逐符号照转。",
                " * 与 sdkconfig 的差异只有注释与 `CONFIG_X=y` → `#define CONFIG_X 1` 这一步。 */",
            ]
        ),
        "#pragma once",
    ]
    seen: set[str] = set()
    for line in (ROOT / f"packages/chip/espressif/{chip}/vendor/idf/sdkconfig").read_text().splitlines():
        line = line.rstrip()
        if line.startswith("CONFIG_") and "=" in line:
            k, v = line.split("=", 1)
            if k in overrides:
                v = overrides[k]
                if v is None:
                    continue
            seen.add(k)
            if v == "y":
                out.append(f"#define {k} 1")
            elif v == "n":
                continue
            elif re.fullmatch(r"-?\d+", v) or v.startswith('"'):
                out.append(f"#define {k} {v}")
            else:
                out.append(f"#define {k} {v}")
        elif line.startswith("# CONFIG_") and line.endswith(" is not set"):
            k = line[len("# ") : -len(" is not set")]
            if k in overrides:
                v = overrides[k]
                if v is None:
                    continue
                seen.add(k)
                if v == "y":
                    out.append(f"#define {k} 1")
                elif v == "n":
                    continue
                else:
                    out.append(f"#define {k} {v}")
                continue
            continue
    # 覆盖表里"输入中根本没有这行"的符号：追加在末尾（当前覆盖表不需要，留个兜底，
    # 免得将来改了表却静默漏掉一个宏）。
    for k, v in overrides.items():
        if v is not None and k not in seen:
            out.append(f"#define {k} 1" if v == "y" else f"#define {k} {v}")
    text = "\n".join(out) + "\n"
    for k, v in derived.items():
        if f"#define {k} {v}\n" not in text:
            print(
                f"内部错误：覆盖后应有 `{k} {v}`（Kconfig `default y if ESP_CONSOLE_"
                f"USB_SERIAL_JTAG || ...`，见 docstring），实际没有 —— 覆盖表写错了"
            )
            raise SystemExit(2)
    return text


def chip_arg() -> str:
    if "--chip" not in sys.argv:
        return "esp32c3"
    i = sys.argv.index("--chip")
    if i + 1 >= len(sys.argv) or sys.argv[i + 1] not in CHIPS:
        raise SystemExit(f"--chip 只能是 {sorted(CHIPS)}（收到 {sys.argv[i + 1:]!r}）")
    return sys.argv[i + 1]


def main() -> int:
    chip = chip_arg()
    idf = ROOT / f"packages/chip/espressif/{chip}/vendor/idf"
    src = idf / "sdkconfig"
    out_path = idf / "sdkconfig.h"
    text = build(chip)
    if "--check" in sys.argv:
        cur = out_path.read_text() if out_path.exists() else ""
        if cur != text:
            print(f"{out_path} 与 sdkconfig 不一致：跑 python3 tools/gen-idf-sdkconfig.py --chip {chip} 重新生成")
            return 1
        print(f"{out_path} 与 sdkconfig 一致（{len(text.splitlines())} 行）")
        return 0
    out_path.write_text(text)
    print(f"写入 {out_path}（{len(text.splitlines())} 行）")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
