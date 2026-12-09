#!/usr/bin/env python3
"""标准库参考的**穷尽执行校验**。

`docs-site/stdlib/*` 是从 `spec/stdlib.json` 生成的，所以"页面与 spec 一致"是
生成机制保证的。这个脚本检查的是另一件更容易出错的事：**spec 说的状态与实现是否一致**。

对 `spec/stdlib.json` 里的每一项：
  · 每个**已实现**方法 → 必须能在程序里解析（不得报 `E2001`/`E9208` 这类"方法不存在"）
  · 每个 **pending** 方法   → 必须报 `E2001`，且 note 里说明「已声明但尚未实现」
  · 每个配置参数            → 必须被接受（不得报 `E9210`）；拼错时必须报 `E9210`
  · 每个内建函数            → 必须能解析；`pending` 的内建（若有）同理
  · spec 自身的自洽性       → `methods` 与 `pending` 不得重名

参数是**合成**的（按 spec 里的类型给一个字面量）；脚本只关心"名字认不认得"，
不关心实参个数对不对——所以类型/参数错误被容忍，只有"解析不到"才算失败。
这样断言稳定，不会因为签名微调而误报。

用法：
  python3 tools/check-stdlib-methods.py
  python3 tools/check-stdlib-methods.py --quiet
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec/stdlib.json"
ZL = ROOT / "target/debug/zl"

# 每个外设族在 bluepill 板级包上的可用句柄（与 package 里的导出对应）
HANDLE = {
    "Gpio": ("led", "Gpio.Output", "board.led1"),
    # `Timer` 族以前**不在这张表里** ⇒ 回退成 `dev: Gpio.Output on board.led1`，
    # 而 `capture_edge` 曾是 `Gpio` 经 `zl_spec::also("Gpio") => ["Timer"]` **借**来的
    # ⇒ 那条断言实际测的是「借来的方法能不能解析」，不是 `Timer.Capture` 自己。
    # 现在借用撤了，必须给 Timer 族一个**真句柄**：bluepill 的 pwm1 = PA1（F103 的
    # TIM2_CH2，芯片包 `[pin.pa1].caps` 里有 `Timer.Capture`）⇒ 解析失败就说明
    # `Timer.Capture.capture_edge` 真的不可用，而不是「碰巧借到了」。
    "Timer": ("cap", "Timer.Capture", "board.pwm1"),
    "Pwm": ("pwm", "Pwm", "board.pwm1"),
    "AnalogIn": ("knob", "AnalogIn", "board.ldr1"),
    "Adc": ("knob", "AnalogIn", "board.ldr1"),
    "Uart": ("console", "Uart(baud = 9600)", "board.usart1"),
    # `Dbg` 不是板级包的导出：它的句柄是**本模块自己声明**的名字，而
    # `periph_lines()` 声明的正是 `dbg`。这里必须用同一个名字，否则合成的调用是
    # `dev.println()`（整段片段里 `dev` 根本不存在）—— 那测的就不是「pending 方法
    # 报不报 E2001」，而是「未解析的基名会不会被静默放过」。
    "Dbg": ("dbg", "Dbg", "board.usart1"),
    # 总线（`I2c` / `Spi`）**不绑引脚**：一条总线不是单个引脚（I²C 要 SCL+SDA），
    # 而 `on` 只能写一个脚 —— `spec/stdlib.md` §2.3 把这条写明了。空串 = 不写 `on`。
    "I2c": ("bus", "I2c.Master(speed = Standard)", ""),
    "Spi": ("spi", "Spi.Master(mode = 0, hz = 1000000)", ""),
    # `Wifi` / `Net` 与总线同一形状（**不绑引脚**），而且更进一步：没有任何板级包导出
    # 它们的句柄 —— 它们描述的是**芯片能力**（ESP32-C3 的 esp_wifi / lwIP），句柄由应用
    # 自己声明（`periph wifi: Wifi`，与 `Dbg` 同一种写法）。所以句柄名是本脚本自己起的，
    # 这里只验「名字认不认得」，不验「这块板子有没有 WiFi」（那是链接期/芯片包的事）。
    "Wifi": ("wifi", "Wifi", ""),
    "Net": ("net", "Net", ""),
    # 蓝牙 / 802.15.4 与 `Wifi` 同一形状（**不绑引脚**，是芯片能力不是板级导出）。
    # 句柄名是本脚本自己起的；这里只验「方法名认不认得」，不验「这块板子有没有射频」
    # （那是芯片包 `drivers.h` + cgen 的 `#error` 的事）。
    "Bluetooth": ("bt", "Bluetooth", ""),
    "Ieee802154": ("radio", "Ieee802154", ""),
    # Zigbee 与 `Wifi` / `Bluetooth` 同一形状（**不绑引脚**：协议栈不是一根脚，而且
    # 一颗芯片可以没有它 —— 那是芯片包 `drivers.h` + cgen `#error` 的事）。
    "Zigbee": ("zig", "Zigbee", ""),
    # Thread（OpenThread）与 Zigbee 同一形状（**不绑引脚**：协议栈不是一根脚，
    # 而且它与 Zigbee 是**两条并列的协议栈** —— 一个是 ZBOSS，一个是 OpenThread）。
    "Thread": ("ot", "Thread", ""),
    # 下面三族同样**没有任何板级包导出句柄**（`packages/board/*` 里没有 `Can` /
    # `PwmPair` / `PwmCapture` 的 `pub periph`），因此与上面的 `Wifi` / `Net` 同一约定：
    # 句柄名由本脚本自己起，只验「方法名认不认得」，不验「这块板子有没有该外设」
    # （那由芯片包 caps 与 cgen 的 `#error` 负责）。
    #
    # 声明形状会报 `E9010 引脚能力不符` / `E9011 同一物理引脚被重复绑定`（board.pwm1
    # 已被板级包自己绑过）—— 这属于"合成片段不是真板代码"，本脚本按设计忽略：
    # 只有 `E2001/E9208/E9209` 才算"名字不存在"。
    # 端到端证据另在 `crates/zl/tests/{fake_can,can_last_error,pwm_pair_host,pwm_gate}.rs`。
    "Can": ("can1", "Can", ""),
    # `PwmPair` 必须绑**两个**引脚，而 bluepill 只导出一个 `Pwm` 引脚（pwm1=PA1），
    # 第二个位置用任意已导出句柄占位即可（这里不验引脚能力）。
    "PwmPair": ("pwm_pair", "PwmPair", "(board.pwm1, board.led2)"),
    "PwmCapture": ("pwm_capture", "PwmCapture", "board.pwm1"),
}

PRELUDE = (
    'import "zhul/bluepill" as board\n\n'
    "state S = { buf: u8[8] = [0u8, 1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8],"
    " buf2: u8[8] = [0u8, 1u8, 2u8, 3u8, 4u8, 5u8, 6u8, 7u8] }\n\n"
)


def on_clause(pin: str) -> str:
    """`on <引脚>` 片段；空串表示**不绑引脚**（总线种类没有单引脚的写法）。"""
    return (" on " + pin) if pin else ""


def periph_lines(family: str, handle: str, decl: str, pin: str) -> str:
    """合成 `periph` 声明块。

    `Dbg` 是**外设种类**（`periph dbg: Dbg on console`，见 zl-hir 的 dbg_uart_of），
    它绑定的来源是一个 Uart 句柄 ⇒ 必须**同时**声明那个 Uart，否则片段里 `dbg` 会在
    "未解析名字"处就报 E2001（发生在方法查找之前），拿不到「已声明但尚未实现」的 note。
    """
    if family == "Dbg":
        return (
            "periph console: Uart(baud = 9600) on board.usart1\n"
            "periph dbg: Dbg on console\n\n"
        )
    return "periph %s: %s%s\n\n" % (handle, decl, on_clause(pin))

# 方法"不存在"时会出现的码；出现任一即视为没解析到
NOT_FOUND = ("E2001", "E9208", "E9209")


def synth_arg(ty: str) -> str:
    """按 spec 里的类型文字合成一个字面量实参。"""
    t = ty.strip()
    if t.startswith("in ") or t.startswith("inout ") or t.endswith("[]"):
        return "state.buf"
    if t.startswith("Duration"):
        return "1ms"
    return {
        "bool": "true",
        "u8": "1u8",
        "u16": "1u16",
        "u32": "1u32",
        "u64": "1u64",
        "i8": "1i8",
        "i16": "1i16",
        "i32": "1i32",
        "ctx": "1u16",
    }.get(t, "1u16")


def synth_args(params: list[str]) -> str:
    """合成实参；**切片实参交替用两个不同缓冲**。

    为什么交替：`write_read(addr, in reg, inout buf)` 有两个切片实参，若两个都写成
    `state.buf`，HIR 的「同一调用里既作 inout 又被别的实参访问」检查会报 `E7002`（别名）——
    那是**片段写错**，不是方法不存在，但它会糊住这条断言（拼错的 E2001 与别名的 E7002
    混在一起，读日志的人分不清到底在测什么）。
    """
    out: list[str] = []
    slices = 0
    for p in params:
        t = p.strip()
        if t.startswith("in ") or t.startswith("inout ") or t.endswith("[]"):
            out.append("state.buf" if slices % 2 == 0 else "state.buf2")
            slices += 1
        else:
            out.append(synth_arg(p))
    return ", ".join(out)


def compile_snippet(body: str, tmp: Path) -> tuple[int, str]:
    proj = tmp / "proj"
    (proj / "src").mkdir(parents=True, exist_ok=True)
    deps = [
        ("zhul/bluepill", ROOT / "packages/board/zhul/bluepill"),
        ("st/stm32f103c8t6", ROOT / "packages/chip/st/stm32f103c8t6"),
    ]
    lines = ["[package]", 'name = "stdlib-check"', 'version = "0.0.0"', "", "[dependencies]"]
    lines += [f'"{n}" = {{ path = "{p}" }}' for n, p in deps]
    (proj / "zl.toml").write_text("\n".join(lines) + "\n", encoding="utf-8")
    (proj / "src/main.zl").write_text(PRELUDE + body, encoding="utf-8")
    p = subprocess.run(
        [str(ZL), "check", "src/main.zl"], cwd=proj, capture_output=True, text=True
    )
    return p.returncode, p.stdout + p.stderr


def main() -> int:
    quiet = "--quiet" in sys.argv[1:]
    if not ZL.is_file():
        print("需要先构建 zl：cargo build -p zl")
        return 1
    spec = json.loads(SPEC.read_text(encoding="utf-8"))
    problems: list[str] = []
    checked = 0

    with tempfile.TemporaryDirectory() as td:
        tmp = Path(td)

        # ① spec 自洽性：methods 与 pending 不得重名
        for k in spec["kinds"]:
            names = {m["name"] for m in k.get("methods") or []}
            both = names & set(k.get("pending") or [])
            if both:
                problems.append(f"spec：{k['family']} 的方法 {sorted(both)} 同时在 methods 与 pending 里")

        # ② 每个已实现方法必须能解析
        #
        # 例外：**测试替身**。它们是表达式层类型（只能在 `bind` 右值、只在 test 块里），
        # 不能当外设种类 —— `periph dev: FakeGpio` 正是要报 E9208（见 ⑤）。
        # 所以替身的方法用**另一条形状**验证：`bind` + 替身查询，见
        # `cargo test -p zl --test targets test_doubles`（真包 + 示例两处）。
        # 测试替身名单**从规范派生**（以前在这里手抄了一份，是"同一事实写多处"）
        doubles = {
            b["name"]
            for b in (spec.get("builtins") or [])
            if b.get("category") == "test-double"
        }
        for k in spec["kinds"]:
            if k["family"] in doubles:
                for m in k.get("methods") or []:
                    checked += 1
                    if not quiet:
                        print(f"  ✓ {k['family']}.{m['name']:<14} 由 bind 的测试覆盖（另见 ⑤）")
                continue
            handle, decl, pin = HANDLE.get(k["family"], ("dev", "Gpio.Output", "board.led1"))
            for m in k.get("methods") or []:
                params = [p if isinstance(p, str) else p.get("ty", "u16") for p in (m.get("params") or [])]
                call = f"{handle}.{m['name']}({synth_args(params)})"
                body = (
                    f'{periph_lines(k["family"], handle, decl, pin)}'
                    f"fn use_it() {{\n  let _v: u16 = 0\n  {call}\n}}\n\nevery 100ms {{\n  {call}\n}}\n"
                )
                rc, out = compile_snippet(body, tmp)
                checked += 1
                hit = [c for c in NOT_FOUND if f"error[{c}]" in out]
                if hit:
                    problems.append(
                        f"{k['family']}.{m['name']}：spec 说是已实现，但编译报 {hit[0]}"
                    )
                elif not quiet:
                    print(f"  ✓ {k['family']}.{m['name']:<14} 可解析")

        # ③ 每个 pending 方法必须报 E2001 且带未实现说明
        for k in spec["kinds"]:
            handle, decl, pin = HANDLE.get(k["family"], ("dev", "Gpio.Output", "board.led1"))
            for name in k.get("pending") or []:
                body = (
                    f'{periph_lines(k["family"], handle, decl, pin)}'
                    f"every 100ms {{\n  let v: u16 = {handle}.{name}()\n}}\n"
                )
                rc, out = compile_snippet(body, tmp)
                checked += 1
                if "error[E2001]" not in out:
                    problems.append(f"{k['family']}.{name}：spec 说是未实现，但编译没报 E2001")
                elif not re.search(r"尚未实现|未实现", out):
                    problems.append(f"{k['family']}.{name}：报了 E2001 但没说明「已声明但尚未实现」")
                elif not quiet:
                    print(f"  ✓ {k['family']}.{name:<14} 按预期报 E2001（含未实现说明）")

        # ④ 配置参数：正确拼写必须接受，拼错必须报 E9210
        for k in spec["kinds"]:
            handle, _, pin = HANDLE.get(k["family"], ("dev", "Gpio.Output", "board.led1"))
            for c in k.get("config") or []:
                name = c["name"]
                values = c.get("values") or []
                if values:
                    arg = f"{name} = {values[0]}"
                elif c.get("ty") == "bool":
                    arg = f"{name} = true"
                else:
                    arg = f"{name} = 1"
                body = f"periph dev: {k['paths'][0]}({arg}){on_clause(pin)}\n\nevery 100ms {{ }}\n"
                rc, out = compile_snippet(body, tmp)
                checked += 1
                if "error[E9210]" in out or "error[E9211]" in out:
                    problems.append(f"配置参数 {k['family']}.{name}：spec 里有，但编译被拒")
                elif not quiet:
                    print(f"  ✓ 配置 {k['family']}.{name:<14} 被接受")
            # 拼错一个参数名 → 必须报 E9210（只在有参数时测一次）
            if k.get("config"):
                first = k["config"][0]
                body = f"periph dev: {k['paths'][0]}({first['name']}_typo = true){on_clause(pin)}\n\nevery 100ms {{ }}\n"
                rc, out = compile_snippet(body, tmp)
                checked += 1
                if "error[E9210]" not in out:
                    problems.append(f"配置参数拼错（{k['family']}）应当报 E9210，实际没有")
                elif not quiet:
                    print(f"  ✓ 配置 {k['family']} 拼错参数名  按预期报 E9210")

        # ⑤ 测试替身：文档承诺"作为外设种类尚未接通" → 必须以 E9208 被拒
        for b in spec.get("builtins") or []:
            if b.get("category") != "test-double":
                continue
            body = f"periph dev: {b['name']}\n\nevery 100ms {{ }}\n"
            rc, out = compile_snippet(body, tmp)
            checked += 1
            if "error[E9208]" not in out:
                problems.append(
                    f"测试替身 {b['name']}：文档说作为外设种类尚未接通（E9208），实际没有报 E9208"
                )
            elif not quiet:
                print(f"  ✓ 替身 {b['name']:<14} 作外设种类按预期报 E9208")

        # ⑥ 内建函数必须能解析（测试替身另测）
        for b in spec.get("builtins") or []:
            params = [p if isinstance(p, str) else "u16" for p in (b.get("params") or [])]
            call = f"{b['name']}({synth_args(params)})"
            body = f"fn use_it() -> u32 {{\n  let v: u32 = {call}\n  v\n}}\n"
            rc, out = compile_snippet(body, tmp)
            checked += 1
            if "error[E2001]" in out:
                problems.append(f"内建 {b['name']}：spec 里有，但编译报未解析")
            elif not quiet:
                print(f"  ✓ 内建 {b['name']:<14} 可解析")

    if problems:
        print("\n标准库参考与实现不一致：")
        for p in problems:
            print(f"  ✗ {p}")
        return 1
    print(f"\n标准库参考检查通过：{checked} 项断言（已实现方法可解析 / pending 报 E2001 且带说明 / 配置参数被接受或按预期报错 / 内建可解析）。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
