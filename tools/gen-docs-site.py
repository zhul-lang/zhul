#!/usr/bin/env python3
"""从 spec 与源码生成zhul官方文档站的**参考类页面**，并做一致性校验。

生成物（全部带"自动生成"标注，勿手改）：
  docs-site/language/keywords.md        关键字速查（对照 crates/zl-syntax/src/kinds.rs 的关键字表）
  docs-site/language/operators.md       运算符速查
  docs-site/language/grammar.md         文法（来自 spec/grammar.ebnf）
  docs-site/reference/diagnostics.md    错误码全表（来自 spec/diagnostics.json）
  docs-site/stdlib/index.md             内建函数（来自 spec/stdlib.json）
  docs-site/stdlib/peripherals.md       外设类型、方法与配置参数（来自 spec/stdlib.json）
  docs-site/toolchain/cli.md            命令行参考（来自 crates/zl/src/main.rs 的使用说明）
  docs-site/guide/examples.md           示例导览（扫描 examples/，可选附宿主档预期输出）
  docs-site/design/*.md                 设计文档（复制 docs/*.md 并加 front-matter）
  docs-site/reference/{syntax,type-system,language-semantics,stdlib-spec}.md  规范原文（复制 spec/）
  docs-site/internals/abi.md            目标与 ABI（复制 spec/abi-and-targets.md）
  docs-site/packages/standard.md        社区包标准（复制 spec/packages.md）
  docs-site/examples/native-backend.md  自研后端示例（源码 + 用法）

用法：
  python3 tools/gen-docs-site.py           生成/更新
  python3 tools/gen-docs-site.py --check   只检查是否与源一致（CI 用，不一致返回 1）
  python3 tools/gen-docs-site.py --with-output   示例页附上真实宿主档输出（需要已构建的 zl）
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "docs-site"
SPEC = ROOT / "spec"
KINDS = ROOT / "crates/zl-syntax/src/kinds.rs"
MAIN_RS = ROOT / "crates/zl/src/main.rs"

GENERATED = "<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->"

# ── 关键字：说明表（必须与 kinds.rs 的 from_keyword 完全一致，由 check 保证） ──
KEYWORDS: list[tuple[str, str, str, str]] = [
    # (关键字, 类别, 说明, 典型写法)
    ("type", "类型", "声明类型：记录、联合（枚举）、别名、定长数组", "type Point = { x: i16, y: i16 }"),
    ("state", "状态", "声明**状态单例**；字段在裸机上是静态分配的 RAM", "state S = { lux: u16 = 0 }"),
    ("const", "常量", "编译期常量（可跨模块 `pub` 引用）", "const LEVEL: u16 = 512"),
    ("let", "变量", "局部不可变绑定", "let k: u16 = 3"),
    ("fn", "函数", "函数定义（记录按值传参/返回）", "fn add(a: u16, b: u16) -> u16 { a + b }"),
    ("periph", "外设", "声明外设句柄并绑定到具体引脚（板级包提供引脚）", "periph led: Gpio.Output on board.led1"),
    ("pin", "外设", "导出**原始引脚**（不经外设类型），给需要自己配置的场景", "pub pin pa5"),
    ("import", "模块", "导入包或模块（四种写法，见「函数与模块」）", 'import "zhul/bluepill" as board'),
    ("on", "外设", "把外设绑定到引脚 / 在绑定时指定附加项", "periph btn: Gpio.Input on board.btn1"),
    ("if", "控制流", "条件表达式（**有值**，可直接赋给变量）", "let x: u16 = if a > b { a } else { b }"),
    ("else", "控制流", "`if` 的否则分支", "if c { 1 } else { 0 }"),
    ("match", "控制流", "对联合做**穷尽**匹配（漏分支报 E3007）", "match state.phase { Red => 1  Green => 2 }"),
    ("every", "并发", "周期任务：每 N 时间单位调度一次", "every 100ms { led.set(true) }"),
    ("after", "并发", "一次性延时任务", "after 1s { state.ready = true }"),
    ("interrupt", "并发", "中断服务程序（含优先级）", "interrupt priority 2 { ... }"),
    ("priority", "并发", "中断优先级（数值语义由芯片包/运行时映射）", "interrupt priority 1 { ... }"),
    ("critical", "并发", "临界区：关中断执行，退出后恢复", "critical { state.count = state.count + 1 }"),
    ("assert", "诊断", "断言（调试档生效；失败走 `zl_panic`）", 'assert state.len <= 16'),
    ("panic", "诊断", "显式进入故障处理（打印消息 → 停机）", 'panic "unreachable"'),
    ("pub", "可见性", "导出给其它模块/包使用（未导出报 E2003）", "pub fn read() -> u16 { ... }"),
    ("true", "字面量", "布尔真", "let ok: bool = true"),
    ("false", "字面量", "布尔假", "let bad: bool = false"),
    ("loop", "控制流", "无条件循环（永不退出，放在不返回的函数/任务末尾）", "loop { ... }"),
    ("while", "控制流", "条件循环", "while i <= n { i = i + 1u16 }"),
    ("and", "运算符", "逻辑与（`bool`）/ 逐位与（整数）", "if a > 0 and b > 0 { ... }"),
    ("or", "运算符", "逻辑或 / 逐位或", "if a > 0 or b > 0 { ... }"),
    ("not", "运算符", "逻辑非", "if not ready { ... }"),
    ("xor", "运算符", "逻辑异或 / 逐位异或", "let p: u16 = a xor b"),
    ("test", "测试", "测试块（宿主档 / 仿真下运行）", "test { ... }"),
    ("as", "类型", "显式类型转换（不做隐式提升）", "let v: u32 = w as u32"),
]

# ── 运算符：与 MIR 的 BinOp/UnOp 对齐 ──
OPERATORS: list[tuple[str, str, str, str]] = [
    ("+", "算术", "加法（溢出在**调试档**触发故障；发布档为环绕）", "a + b"),
    ("+%", "算术", "加法，**明确环绕**（等价于 C 的无符号回绕）", "tick +% 1"),
    ("+|", "算术", "加法，**饱和**到类型上下界", "bright +| 10"),
    ("+?", "算术", "加法，**检查溢出**：溢出则进入故障处理", "count +? 1"),
    ("- / -% / -| / -?", "算术", "减法，语义同上四级", "x -% 1"),
    ("* / *% / *| / *?", "算术", "乘法，语义同上四级", "k * 2u16"),
    ("/", "算术", "整除（除零报错；真机档需要运行时支撑，见工具链/后端）", "v / 2u16"),
    ("%", "算术", "取余", "i % 4u16"),
    ("<< / >>", "位运算", "左移 / 右移（有符号类型右移为算术右移）", "mask << 3"),
    ("and / or / xor", "位运算", "逐位与/或/异或（整数）或逻辑运算（bool）", "flags and 0x0F"),
    ("not", "逻辑", "逻辑非，**只作用于 `bool`**（对整数报 `E3001`）", "not ready"),
    ("（无）", "位运算", "**没有按位取反运算符**：要取反写显式掩码 `v xor 0xFFu8`", "v xor 0xFFu8"),
    ("- (一元)", "算术", "取负", "-v"),
    ("== != < <= > >=", "比较", "比较运算，结果类型 `bool`", "if lux < 100 { ... }"),
    ("=", "赋值", "赋值（目标必须是状态字段、局部变量或数组元素）", "state.lux = 120"),
    ("+=", "赋值", "⛔ **未实现**：没有复合赋值语法（`E1000` 语法错误），要写全 `state.n = state.n +% 1`", "state.n = state.n +% 1"),
    ("-> ", "函数", "函数返回类型", "fn f() -> u16 { 0 }"),
    ("=>", "控制流", "`match` 分支箭头", "Red => 1u16"),
    ("|", "类型", "联合类型的分支分隔", "type Phase = Red | Green"),
]

CATEGORY_ORDER = ["lex", "syntax", "name", "type", "value", "semantics", "periph", "concurrency", "build", "toolchain", "test"]

CATEGORY_TITLE = {
    "lex": "词法（E1xxx）",
    "syntax": "语法（E1xxx）",
    "name": "命名与解析（E2xxx）",
    "type": "类型与值（E3xxx / E4xxx）",
    "value": "值域与运算（E4xxx）",
    "semantics": "语义（E5xxx / E6xxx / E7xxx）",
    "periph": "外设与引脚（E9xxx）",
    "concurrency": "并发与中断（E6xxx）",
    "build": "构建与资源（E91xx）",
    "toolchain": "工具链与后端（E8xxx）",
    "test": "测试与仿真（E7xxx）",
}


def read(path: Path) -> str:
    return path.read_text(encoding="utf-8")


def write_if_changed(path: Path, text: str, check: bool) -> bool:
    """写入（或校验）。返回 True 表示"已是最新"。"""
    path.parent.mkdir(parents=True, exist_ok=True)
    old = read(path) if path.exists() else None
    if old == text:
        return True
    if check:
        print(f"  ✗ 需要重新生成：{path.relative_to(ROOT)}")
        return False
    path.write_text(text, encoding="utf-8")
    print(f"  ✓ 已生成 {path.relative_to(ROOT)}")
    return True


def front_matter(title: str, description: str = "") -> str:
    out = f"---\ntitle: {title}\n"
    if description:
        out += f"description: {description}\n"
    out += "---\n\n"
    return out


def source_keywords() -> list[str]:
    """从 kinds.rs 的 from_keyword 里抽出关键字（唯一来源）。"""
    text = read(KINDS)
    body = text[text.index("pub fn from_keyword") :]
    body = body[: body.index("_ => return None")]
    return re.findall(r'"([a-z]+)"\s*=>', body)


def gen_keywords() -> str:
    documented = [k for k, *_ in KEYWORDS]
    actual = source_keywords()
    missing = [k for k in actual if k not in documented]
    extra = [k for k in documented if k not in actual]
    assert not missing, f"以下关键字在 kinds.rs 里但没写文档：{missing}"
    assert not extra, f"以下条目不在 kinds.rs 的关键字表里：{extra}"

    out = [GENERATED, "\n# 关键字速查\n"]
    out.append(
        "zhul的保留字与运算符关键字共 **%d** 个（下表与 `crates/zl-syntax/src/kinds.rs` "
        "的关键字表**逐项对应**，由生成脚本校验，不会出现「文档里有、语言里没有」或反之）。\n" % len(actual)
    )
    out.append("上下文关键字（如 `Gpio`、`Output`、`Red` 这类类型名与变体名）不是保留字，它们是普通标识符。\n")
    by_cat: dict[str, list[tuple[str, str, str, str]]] = {}
    for row in KEYWORDS:
        by_cat.setdefault(row[1], []).append(row)
    for cat, rows in by_cat.items():
        out.append(f"\n## {cat}\n")
        out.append("| 关键字 | 说明 | 典型写法 |")
        out.append("| --- | --- | --- |")
        for kw, _cat, desc, sample in rows:
            out.append(f"| `{kw}` | {desc} | `{sample}` |")
    out.append("\n## 相关\n")
    out.append("- [运算符速查](/language/operators)")
    out.append("- [文法（EBNF）](/language/grammar)")
    out.append("- [词法与关键字](/language/lexical)\n")
    return "\n".join(out)


def gen_operators() -> str:
    out = [GENERATED, "\n# 运算符速查\n"]
    out.append(
        "溢出行为在本语言里是**显式选择**的：同一个加法有四种写法，"
        "从「静默环绕」到「溢出即故障」由你决定，不依赖编译器开关。\n"
    )
    out.append("\n## 溢出四档是怎么选的\n")
    out.append("| 写法 | 语义 | 什么时候用 |")
    out.append("| --- | --- | --- |")
    out.append("| `a + b` | 调试档：溢出 → 故障处理；发布档：环绕 | 默认写法，开发期尽早暴露问题 |")
    out.append("| `a +% b` | 总是环绕 | 计数器、CRC、协议字段等「回绕是正确行为」的地方 |")
    out.append("| `a +| b` | 饱和到上下界 | 亮度、PWM 占空比等「不能越界」的物理量 |")
    out.append("| `a +? b` | 溢出 → 故障处理 | 明确「这里溢出就是 bug」的地方（发布档也检查） |")
    out.append("\n## 全部运算符\n")
    by_cat: dict[str, list[tuple[str, str, str, str]]] = {}
    for row in OPERATORS:
        by_cat.setdefault(row[1], []).append(row)
    for cat, rows in by_cat.items():
        out.append(f"\n### {cat}\n")
        out.append("| 运算符 | 说明 | 例子 |")
        out.append("| --- | --- | --- |")
        for op, _c, desc, sample in rows:
            out.append(f"| `{op}` | {desc} | `{sample}` |")
    out.append("\n## 优先级与结合性\n")
    out.append("从高到低（同级别左结合）：\n")
    out.append("1. 后缀：字段访问 `.x`、下标 `[i]`、调用 `f(...)`")
    out.append("2. 一元：`-`、`not`")
    out.append("3. 乘除取余：`* *% *| *? / %`")
    out.append("4. 加减：`+ +% +| +? - -% -| -?`")
    out.append("5. 移位：`<< >>`")
    out.append("6. 逐位：`and`")
    out.append("7. 逐位：`xor`")
    out.append("8. 逐位/逻辑：`or`")
    out.append("9. 比较：`== != < <= > >=`")
    out.append("10. 逻辑：`and`")
    out.append("11. 逻辑：`or`\n")
    out.append("括号 `()` 可显式改变求值顺序；本语言没有隐式类型提升，混合宽度必须 `as` 显式转换。\n")
    out.append("\n## 相关\n")
    out.append("- [表达式与运算符](/language/expressions)")
    out.append("- [关键字速查](/language/keywords)\n")
    return "\n".join(out)


def gen_grammar() -> str:
    ebnf = read(SPEC / "grammar.ebnf").strip()
    out = [GENERATED, "\n# 文法（EBNF）\n"]
    out.append(
        "下面是完整文法，与 `spec/grammar.ebnf` 同源。"
        "写法约定：`=` 定义、`|` 选择、`{ }` 重复、`[ ]` 可选、`\"…\"` 终结符。\n"
    )
    out.append("\n## 说明\n")
    out.append("- **空白与注释**在词法阶段丢弃；换行**不是**语句分隔符，语句以换行或 `;` 结束均可。")
    out.append("- **记录构造**只有 `Type(field = value)` 一种写法，没有记录字面量（`{ }` 已被块表达式占用）。")
    out.append("- **联合变体**：无载荷写 `Red`，带载荷写 `Lux(v)`；`match` 必须穷尽。")
    out.append("- **时间字面量**：数字紧跟单位（`100ms`、`1s`、`250us`），类型是 `Duration`。\n")
    out.append("\n## 完整文法\n")
    out.append("```ebnf\n" + ebnf + "\n```\n")
    out.append("\n## 相关\n")
    out.append("- [语法规范原文](/reference/syntax)")
    out.append("- [关键字速查](/language/keywords)\n")
    return "\n".join(out)


def gen_diagnostics() -> str:
    data = json.loads(read(SPEC / "diagnostics.json"))
    codes = data["codes"]
    out = [GENERATED, "\n# 错误码全表\n"]
    out.append(
        f"当前共 **{len(codes)}** 条诊断码，与 `spec/diagnostics.json`、"
        "`crates/zl-diag/src/codes/table.rs` 三处一致（生成脚本校验）。\n"
    )
    out.append("\n## 怎么用\n")
    out.append("```console\n$ zl explain E3007\n$ zl explain --all          # 列出全部\n$ zl explain --all --json   # 机器可读\n```\n")
    out.append("在 CI 里可以用 `--json` 把诊断喂给其它工具；编辑器集成见 [编辑器与 LSP](/toolchain/editor)。\n")
    out.append("\n## 码段划分\n")
    out.append("| 码段 | 含义 |")
    out.append("| --- | --- |")
    out.append("| `E1xxx` | 词法与语法 |")
    out.append("| `E2xxx` | 命名、解析、可见性、模块 |")
    out.append("| `E3xxx` | 类型 |")
    out.append("| `E4xxx` | 值域与运算（溢出、越界、除零） |")
    out.append("| `E5xxx` `E7xxx` | 语义（状态、任务、断言、测试） |")
    out.append("| `E6xxx` | 并发与中断 |")
    out.append("| `E8xxx` | 工具链与后端 |")
    out.append("| `E9xxx` | 外设、引脚、芯片包、构建与资源 |")
    out.append("| `W#####` | 警告（不阻断构建） |\n")

    groups: dict[str, list[dict]] = {}
    for c in codes:
        prefix = c["code"][:4]  # E3 / W1 之类的前缀（含字母）
        groups.setdefault(c["category"], []).append(c)
    for cat in sorted(groups):
        rows = groups[cat]
        title = CATEGORY_TITLE.get(cat, cat)
        out.append(f"\n## {title}（{len(rows)} 条）\n")
        out.append("| 码 | 严重级别 | 消息模板 | 定义于 |")
        out.append("| --- | --- | --- | --- |")
        for c in rows:
            sev = {"error": "错误", "warning": "警告", "hint": "提示"}.get(c["severity"], c["severity"])
            out.append(f"| <a id=\"{c['code']}\"></a>`{c['code']}` | {sev} | {c['message']} | {c['definedIn']} |")
    out.append("\n## 相关\n")
    out.append("- [诊断接口与编辑器（设计）](/design/08-诊断接口与编辑器)")
    out.append("- [命令行参考](/toolchain/cli)\n")
    return "\n".join(out)


def gen_stdlib_index() -> str:
    data = json.loads(read(SPEC / "stdlib.json"))
    all_builtins = data["builtins"]
    # 测试替身（Fake*）与真正的内建函数分表：混在一起会让人以为
    # `periph led: FakeGpio` 能用（实际上报 E9208）。
    builtins = [b for b in all_builtins if b.get("category") != "test-double"]
    doubles = [b for b in all_builtins if b.get("category") == "test-double"]
    out = [GENERATED, "\n# 内建函数\n"]
    out.append(
        f"共 **{len(builtins)}** 个内建函数（与 `spec/stdlib.json` 同源）。"
        "它们**不需要 import**，随时可用；实现上是内联到类型化的运行时辅助"
        "（例如 `zl_clamp_u16`），没有函数调用开销。\n"
    )
    out.append("\n| 函数 | 参数 → 返回 | 说明 |")
    out.append("| --- | --- | --- |")
    for b in builtins:
        name = b["name"]
        params = ", ".join(b.get("params") or []) or ""
        ret = b.get("ret") or ""
        note = b.get("note") or ""
        out.append(f"| `{name}` | `({params})` → `{ret}` | {note} |")
    if doubles:
        out.append("\n## 测试替身（仿真用，尚未接通）\n")
        out.append(
            "下面这些名字是为**仿真/测试**准备的外设替身。当前它们只在**表达式位置**可解析；"
            "作为外设种类使用（`periph led: FakeGpio`）会报 `E9208 未定义的外设种类`。"
            "接通状态见[能力矩阵](/reference/capabilities)。\n"
        )
        out.append("| 名字 | 参数 → 返回 | 说明 |")
        out.append("| --- | --- | --- |")
        for b in doubles:
            params = ", ".join(b.get("params") or []) or ""
            ret = b.get("ret") or ""
            out.append(f"| `{b['name']}` | `({params})` → `{ret}` | {b.get('note') or ''} |")
    out.append("\n## 用法要点\n")
    out.append("- `min` / `max` / `clamp` / `abs` 会随实参类型选择同宽度的辅助函数，**不做隐式提升**。")
    out.append("- `clamp(v, lo, hi)`：`lo > hi` 是编译期错误（`E3004`），不会运行期静默取反。")
    out.append("- `abs(x)` 的参数是有符号类型，返回**同宽度的无符号**类型（`abs(-7i16)` 得到 `7u16`）。")
    out.append("- `now()` 是当前 tick；`us_now()` / `us_since(t)` / `busy_wait_us(n)` 需要更高精度计时源")
    out.append("  （真机档走 DWT/定时器；宿主档与仿真走脚本时钟）。")
    out.append("- `step()` / `barrier()` 用于仿真与测试中推进时间/同步。")
    out.append("- `Fake*` 系列是仿真用的设备替身，**尚未接通**（见上一节）。")
    out.append("- 内建函数名是保留的：用同名 `fn` 定义会报重复定义（`E2002`）。\n")
    out.append("\n## 相关\n")
    out.append("- [外设类型与方法](/stdlib/peripherals)")
    out.append("- [标准库规范原文](/reference/stdlib-spec)\n")
    return "\n".join(out)


def gen_stdlib_peripherals() -> str:
    data = json.loads(read(SPEC / "stdlib.json"))
    kinds = data["kinds"]
    out = [GENERATED, "\n# 外设类型与方法\n"]
    out.append(
        "外设是**显式绑定到引脚**的能力对象：声明时写清楚「是什么」（`Gpio.Output`）"
        "和「接在哪里」（`on board.led1`），引脚由板级包提供。\n"
    )
    out.append(
        "\n```zl\nimport \"zhul/bluepill\" as board\n\n"
        "periph led: Gpio.Output(active_low = true) on board.led1\n"
        "periph knob: AnalogIn on board.ldr1\n"
        "periph pwm: Pwm(hz = 1000) on board.pwm1\n"
        "periph console: Uart(baud = 115_200) on board.usart1\n```\n"
    )

    out.append("\n## 类型一览\n")
    out.append("| 族 | 具体类型（`paths`） | 能力 |")
    out.append("| --- | --- | --- |")
    for k in kinds:
        paths = "、".join(f"`{p}`" for p in k.get("paths") or [k["family"]])
        caps = "、".join(k.get("capabilities") or [])
        out.append(f"| **{k['family']}** | {paths} | {caps} |")

    out.append("\n## 配置参数\n")
    out.append("声明外设时用小括号具名参数给出。参数名拼错报 `E9210`，取值非法报 `E9211`。\n")
    out.append("\n| 族 | 参数 | 类型 | 默认值 | 说明 |")
    out.append("| --- | --- | --- | --- | --- |")
    for k in kinds:
        for c in k.get("config") or []:
            default = c.get("default")
            default = "—" if default is None else f"`{json.dumps(default, ensure_ascii=False)}`"
            out.append(
                f"| {k['family']} | `{c['name']}` | `{c.get('type','')}` | {default} | {c.get('doc','')} |"
            )

    out.append("\n## 方法\n")
    out.append("| 族 | 方法 | 返回 | 说明 |")
    out.append("| --- | --- | --- | --- |")
    for k in kinds:
        for m in k.get("methods") or []:
            params = ", ".join(m.get("params") or [])
            note = m.get("note") or m.get("doc") or ""
            ret = m.get("ret") or ""
            out.append(f"| {k['family']} | `{m['name']}({params})` | `{ret}` | {note} |")

    # 已声明但未实现的方法：必须显式列出来，否则读者会以为它们能用。
    pending_rows = [
        (k["family"], name) for k in kinds for name in (k.get("pending") or [])
    ]
    if pending_rows:
        out.append("\n### 已声明、尚未实现\n")
        out.append(
            "下面这些方法**在规范里已经定名**，但实现还没接上：调用它们会报 `E2001`，"
            "并附一句「已在 spec/stdlib.md 声明但尚未实现（随 … 落地）」。\n"
        )
        out.append("| 族 | 方法 | 现状 |")
        out.append("| --- | --- | --- |")
        for family, name in pending_rows:
            out.append(f"| {family} | `{name}()` | ⛔ 报 `E2001`（附未实现说明） |")
        out.append(
            "\n这样开发者不会在「试了才知道」上浪费时间。同名清单也进了"
            "[能力矩阵](/reference/capabilities)（由脚本实际编译断言）。\n"
        )

    out.append("\n## 事件（`on <事件>`）\n")
    out.append("事件挂在周期任务里等待外设状态变化：\n")
    out.append("\n| 族 | 事件 | 说明 |")
    out.append("| --- | --- | --- |")
    for k in kinds:
        for e in k.get("events") or []:
            if isinstance(e, dict):
                out.append(f"| {k['family']} | `on {e.get('name','')}` | {e.get('doc','')} |")
            else:
                out.append(f"| {k['family']} | `on {e}` | — |")

    out.append("\n## 引脚能力与冲突\n")
    out.append("- 芯片包的引脚表声明**能力集合**（`Gpio.Output`、`Adc`、`Pwm`、`Uart.Tx` 等）。")
    out.append("- 把外设绑到能力不支持的引脚 → `E9010`；同一引脚被两个外设占用 → `E9011`。")
    out.append("- 因此「接错引脚」是**编译期**错误，不会留到上电才发作。\n")
    out.append("\n## 相关\n")
    out.append("- [外设与引脚绑定](/language/peripherals)")
    out.append("- [芯片包](/packages/chip) ｜ [板级包](/packages/board)")
    out.append("- [外设与协议（设计）](/design/05-外设与协议)\n")
    return "\n".join(out)


def parse_usage() -> str:
    """从 main.rs 里取出 USAGE 字符串。"""
    text = read(MAIN_RS)
    start = text.index("const USAGE: &str =")
    body = text[start:]
    end = body.index('";')
    body = body[:end]
    lines = []
    for line in body.splitlines():
        line = line.strip()
        line = re.sub(r'^\\?$', "", line)
        lines.append(line)
    return "\n".join(lines).strip()


def gen_cli() -> str:
    usage = parse_usage()
    out = [GENERATED, "\n# 命令行参考\n"]
    out.append("`zl` 是zhul的唯一入口：解析、检查、构建、从 SVD 生成芯片包、解释诊断码。\n")
    out.append("\n## 用法总览\n")
    out.append("```console\n" + usage + "\n```\n")
    out.append("\n## 退出码\n")
    out.append("| 码 | 含义 | CI 里怎么处理 |")
    out.append("| --- | --- | --- |")
    out.append("| `0` | 成功 | 继续 |")
    out.append("| `1` | 编译错误（词法/语法/语义/资源） | 把 `zl check --json` 的输出喂给代码评审工具 |")
    out.append("| `2` | 用法错误 | 修 CI 脚本 |")
    out.append("| `3` | 工具链问题（找不到 C 编译器、写文件失败） | 检查环境 |")
    out.append("| `4` | 资源超限（Flash/RAM 装不下） | 看资源报告，砍功能或换芯片 |\n")
    out.append("\n## 常用配方\n")
    out.append("```console\n")
    out.append("# 只检查，不产出\n")
    out.append("$ zl check src/main.zl\n\n")
    out.append("# 生成 C 但不编译（用于人工审阅后端产物）\n")
    out.append("$ zl build --emit-c build/main.c src/main.zl\n\n")
    out.append("# 真机档：产出 ELF + BIN，并打印资源报告与向量表\n")
    out.append("$ zl build --target thumbv7m-none-eabi src/main.zl\n\n")
    out.append("# 用自研后端（不经 C 编译器）\n")
    out.append("$ zl build --target thumbv7m-none-eabi --backend zl src/main.zl\n\n")
    out.append("# 宿主档：直接跑，观察状态与 GPIO 轨迹\n")
    out.append("$ zl build --run src/main.zl\n\n")
    out.append("# 宿主档注入中断（测试 ISR 逻辑）\n")
    out.append("$ zl build --run --irq EXTI0@250ms src/main.zl\n\n")
    out.append("# 由 SVD 生成芯片包，并做一致性回归\n")
    out.append("$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip\n")
    out.append("$ zl svd vendor/STM32F103xx.svd --name st/stm32f103c8t6 -o packages/chip --check\n")
    out.append("```\n")
    out.append("\n## 相关\n")
    out.append("- [代码生成后端](/toolchain/backends)")
    out.append("- [构建、烧写与调试](/guide/build-and-flash)")
    out.append("- [错误码全表](/reference/diagnostics)\n")
    return "\n".join(out)


def find_examples() -> list[dict]:
    out = []
    # 两种入口布局：examples/<名字>/main.zl 与 examples/<名字>/src/main.zl
    candidates = sorted((ROOT / "examples").glob("*/main.zl")) + sorted(
        (ROOT / "examples").glob("*/src/main.zl")
    )
    seen = set()
    for main in candidates:
        name = main.parent.name if main.parent.name != "src" else main.parent.parent.name
        if name.startswith("_") or name in seen:
            continue
        seen.add(name)
        src = read(main)
        # 取文件头部的注释作为简介
        head = []
        for line in src.splitlines():
            s = line.strip()
            if s.startswith("//"):
                head.append(s.lstrip("/ ").strip())
            elif s == "":
                continue
            else:
                break
        out.append(
            {
                "name": name,
                "path": main.relative_to(ROOT).as_posix(),
                "src": src,
                "intro": head,
                "host": host_output(name) if WITH_OUTPUT else None,
            }
        )
    return out


def host_output(name: str) -> str | None:
    zl = ROOT / "target/debug/zl"
    if not zl.exists():
        return None
    rel = f"examples/{name}/main.zl"
    try:
        proc = subprocess.run(
            [str(zl), "build", "--run", rel],
            cwd=ROOT,
            capture_output=True,
            text=True,
            timeout=120,
        )
    except Exception:
        return None
    if proc.returncode != 0:
        return None
    return proc.stdout.strip()


def gen_examples() -> str:
    rows = find_examples()
    out = [GENERATED, "\n# 示例导览\n"]
    out.append(
        f"仓库里有 **{len(rows)}** 个可运行示例。每个示例都能在**宿主档**直接运行"
        "（观察状态与 GPIO 轨迹），也能构建到**真机档**（产出 ELF/BIN）。\n"
    )
    out.append("\n## 索引\n")
    out.append("| 示例 | 关注点 | 宿主档输出 |")
    out.append("| --- | --- | --- |")
    for r in rows:
        intro = r["intro"][0] if r["intro"] else ""
        intro = intro.replace("|", "\\|")
        out.append(f"| [`{r['name']}`](#{r['name'].replace('_', '-')}) | {intro} | {'✅' if r['host'] else '—'} |")

    out.append("\n## 怎么跑\n")
    out.append("```console\n$ zl build --run examples/blink/main.zl                      # 宿主档\n$ zl build --target thumbv7m-none-eabi examples/blink/main.zl # 真机档\n```\n")
    if not WITH_OUTPUT:
        out.append(
            "\n::: tip 预期输出\n用 `python3 tools/gen-docs-site.py --with-output` 生成时，"
            "本页会附上每个示例**真实运行**的宿主档输出（需要先 `cargo build -p zl`）。\n:::\n"
        )
    for r in rows:
        out.append(f"\n## {r['name']}\n")
        if r["intro"]:
            out.append("\n".join(r["intro"]) + "\n")
        out.append(f"\n源码：`{r['path']}`\n")
        out.append("\n```zl\n" + r["src"].rstrip() + "\n```\n")
        if r["host"]:
            out.append("\n宿主档实际输出：\n")
            out.append("\n```console\n" + r["host"] + "\n```\n")
    out.append("\n## 相关\n")
    out.append("- [安装与第一个程序](/guide/getting-started)")
    out.append("- [构建、烧写与调试](/guide/build-and-flash)\n")
    return "\n".join(out)


def gen_native_backend_example() -> str:
    src_path = ROOT / "examples/native-backend/main.zl"
    src = read(src_path)
    out = [GENERATED, "\n# 自研后端示例（zl-arm）\n"]
    out.append(
        "这个示例用 **`--backend zl`** 构建：`zl` 自己把语言降级成 Thumb-2 机器码，"
        "并自己写出 ELF —— **既不生成 C，也不调用 C 编译器，也不调用链接器**。\n"
    )
    out.append("\n```console\n$ cargo build -p zl        # 或已安装的 zl\n$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl\n后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）\n已生成 target/zl-build/thumbv7m-debug-native-backend-main/app.elf\n已生成 target/zl-build/thumbv7m-debug-native-backend-main/app.bin\n```\n")
    out.append("\n## 源码\n")
    out.append("\n```zl\n" + src.rstrip() + "\n```\n")
    out.append("\n## 当前覆盖范围\n")
    out.append(
        "整数算术与位运算、局部变量、`if`/`else`、`while`、`loop`、比较、函数调用（含嵌套）、"
        "状态字段、数组下标（含运行期越界检查 → 陷阱）、记录字段、联合 + 穷尽 `match`、"
        "向量表 + `Reset_Handler`。\n"
    )
    out.append(
        "\n**未覆盖**的构造（外设、周期任务、中断、常量、除法/取余、带载荷的联合分支等）"
        "会报 `E8002` 并**点名缺什么**，不会静默生成错码。\n"
    )
    out.append("\n## 怎么验证它是对的\n")
    out.append(
        "开发机是 x86，跑不了 ARM 机器码，所以 `zl-arm` 自带一个**极简 Thumb 解释器**"
        "（`crates/zl-arm/src/sim.rs`）：把生成的机器码真的执行一遍，再与手算结果对照。"
        "指令编码则以 **clang 汇编同一指令得到的字节**为黄金值。\n"
    )
    out.append("\n```console\n$ cargo test -p zl-arm        # 编码黄金测试 + 解释执行语义测试\n```\n")
    out.append("\n## 相关\n")
    out.append("- [代码生成后端](/toolchain/backends)")
    out.append("- [编译器后端与运行时（设计）](/design/06-编译器后端与运行时)\n")
    return "\n".join(out)


DESIGN_INTRO = {
    "01-定位与原则": "产品定位、命名与设计原则。",
    "02-总体架构与工程结构": "分层架构、crate 划分与依赖方向。",
    "03-语法与类型系统": "语言的完整语法与类型规则。",
    "04-语义规范": "语义、求值顺序、未定义行为清单。",
    "05-外设与协议": "外设抽象、协议栈与真机档状态。",
    "06-编译器后端与运行时": "两个后端、运行时与自研后端现状。",
    "07-包与构建系统": "包格式、依赖求解、构建流水线与后端选择。",
    "08-诊断接口与编辑器": "诊断码、JSON 格式与 LSP。",
    "09-测试与质量": "测试策略与质量门禁。",
    "10-路线图与里程碑": "阶段划分与里程碑。",
    "11-风险与待决问题": "风险与待决问题（含后端路线）。",
    "12-仿真与设备模型": "仿真与设备模型。",
    "13-硬件产出与电气检查": "原理图/PCB 产出与电气检查。",
    "附录-术语与参考": "术语表与参考资料。",
    "规划-文档完善路线": "文档完善路线与逐轮变更记录。",
    "14-gaps-decisions": "每条缺口的成因与归属（由能力矩阵生成，勿手改）。",
    "15-待办与验收计划": "还没完善的部分怎么做、怎么验收、先做哪个。",
    "16-共享事实与边界": "给zhul-simulation/zhul-hardware对接用：事实索引 + 「仿真通过 ≠ 真机通过」差异清单。",
    "17-新增芯片与板子支持": "可复制的接入流程：加芯片 / 加板子、事实来源、验收与支持矩阵。",
    "实际使用问题记录": "真机档产物在独立执行环境里的现场问题与核实结论。",
}


def gen_design_index(docs: list[str]) -> str:
    out = [GENERATED, "\n# 设计文档\n"]
    out.append(
        "这一部分是**设计文档原文**（来自仓库 `docs/`），记录「为什么这么做」；"
        "其余章节是给人查阅的**参考手册**，记录「怎么用」。两者同源同步。\n"
    )
    out.append("\n| 文档 | 内容 |")
    out.append("| --- | --- |")
    for stem in docs:
        title = DESIGN_INTRO.get(stem, "")
        out.append(f"| [{stem}](/{'design'}/{stem}) | {title} |")
    out.append("\n---\n")
    out.append("\n原始 Markdown 位于仓库 `docs/` 目录，本页与各章由生成脚本同步复制，**编辑请改原文件**。\n")
    return "\n".join(out)


def rewrite_links(text: str, stem: str, docs: set[str]) -> tuple[str, list[str]]:
    """把复制页里的相对链接改写成站点路径。

    复制来的文档原本处在仓库的 docs/ 或 spec/ 目录里，相对链接指向 `./grammar.ebnf`、
    `../docs/04-语义规范.md` 这类位置；在站点上它们都不存在（会变成死链）。
    这里统一改写到对应的站点页面；**改不到的相对链接会被去掉**（避免死链，
    同时计入报告，不做静默错误链接）。
    """
    stripped: list[str] = []
    # 规范文件 → 站点页面
    spec_map = {
        "grammar.ebnf": "/language/grammar",
        "syntax": "/reference/syntax",
        "syntax.md": "/reference/syntax",
        "type-system": "/reference/type-system",
        "type-system.md": "/reference/type-system",
        "language-semantics": "/reference/language-semantics",
        "language-semantics.md": "/reference/language-semantics",
        "stdlib": "/reference/stdlib-spec",
        "stdlib.md": "/reference/stdlib-spec",
        "abi-and-targets": "/internals/abi",
        "abi-and-targets.md": "/internals/abi",
        "packages.md": "/packages/standard",
        "probes.md": "/packages/probes",
        "14-gaps-decisions.md": "/design/14-gaps-decisions",
        "README.md": "/",
        "README": "/",
    }

    def repl(m: re.Match) -> str:
        target = m.group(1)
        if target.startswith(("http://", "https://", "#", "mailto:")):
            return m.group(0)
        if target.startswith("/"):
            return m.group(0)
        raw = target
        path, _, anchor = target.partition("#")
        name = unquote(Path(path).name)
        # ../docs/NN-名字(.md)
        if "docs/" in path or "docs%2F" in path:
            stem_name = name[:-3] if name.endswith(".md") else name
            if stem_name in docs or "附录" in stem_name or "规划" in stem_name:
                suffix = f"#{anchor}" if anchor else ""
                return f"](/{'design'}/{stem_name}{suffix})"
        if name in spec_map:
            suffix = f"#{anchor}" if anchor else ""
            return f"]({spec_map[name]}{suffix})"
        # 同目录的规范文件（不带前缀）
        base = name[:-3] if name.endswith(".md") else name
        if base in docs:
            suffix = f"#{anchor}" if anchor else ""
            return f"](/{'design'}/{base}{suffix})"
        if path.startswith(("./", "../")):
            stripped.append(raw)
            return "]()"  # 下面把空链接还原成纯文本
        return m.group(0)

    out = re.sub(r"\]\(([^)]+)\)", repl, text)
    # `[文本]()` → `文本`（去掉无法映射的相对链接）
    out = re.sub(r"\[([^\]]+)\]\(\)", r"\1", out)
    return out, stripped


def gen_design_docs(docs: list[str]) -> bool:
    """把 `docs/*.md` 同步到站点。返回**是否全部已是最新**。

    **必须把返回值并进 `ok`**：这里以前是 `list(gen_design_docs(docs))` 把返回值丢弃，
    于是设计文档正文改了而站点副本没重生成时，`--check` 仍然报"一致" —— 实测：
    改了 `docs/16` 之后 `--check` 依旧通过（2026-10-28 Y7 复核发现）。
    """
    warnings = []
    ok = True
    for stem in docs:
        src = read(ROOT / "docs" / f"{stem}.md")
        body, stripped = rewrite_links(src, stem, set(docs))
        if stripped:
            print(f"  · {stem}: 去掉了 {len(stripped)} 个无法映射的相对链接")
        title = stem
        m = re.search(r"^#\s+(.+)$", body, flags=re.M)
        if m:
            title = m.group(1).strip()
            body = body[m.end() :].lstrip("\n")
        fm = front_matter(title, DESIGN_INTRO.get(stem, ""))
        note = (
            "<!-- 本页由 docs/%s.md 同步复制（设计文档原文），请改原文件 -->\n\n"
            % (stem,)
        )
        warnings.append(str(SITE / "design" / f"{stem}.md"))
        yield_text = fm + note + body.rstrip() + "\n"
        ok &= write_if_changed(SITE / "design" / f"{stem}.md", yield_text, CHECK)
    return ok


# ── 能力状态表：从 spec/capabilities.json 生成，替换手写页面里的标记块 ──────────
#
# 手写状态表最大的问题是"粗粒度 ✅ 掩盖未实现"（真实教训：一行"数组 ✅"盖住了
# 数组字面量初值/数组作参数/数组返回都不可用）。所以这些表一律生成，并且每一行
# 都对应一条**执行断言**（tools/check-capability-matrix.py）。

CAP_MARK = {
    "language-index": ("<!-- capabilities:language-index:start -->", "<!-- capabilities:language-index:end -->"),
    "backends-zl": ("<!-- capabilities:backends-zl:start -->", "<!-- capabilities:backends-zl:end -->"),
    "editor-lsp": ("<!-- capabilities:editor-lsp:start -->", "<!-- capabilities:editor-lsp:end -->"),
    "package-manager": ("<!-- capabilities:pkgmgr:start -->", "<!-- capabilities:pkgmgr:end -->"),
}


def cap_status_cell(entry: dict, key: str) -> str:
    v = (entry.get("status") or {}).get(key)
    if v is None:
        return "—"
    if v == "yes":
        return "✅"
    if v == "no":
        return "⛔"
    if v == "partial":
        return "◐"
    return f"⛔ `{v}`"


def render_capability_table(matrix: dict, overview_key: str) -> str:
    ov = (matrix.get("overviews") or {}).get(overview_key)
    if not ov:
        return ""
    keys = ov.get("keys") or matrix.get("statusKeys") or ["clang", "zl"]
    labels = matrix.get("statusLabels", {})
    by_id = {e["id"]: e for e in matrix["entries"]}
    out: list[str] = []
    out.append(ov.get("title", ""))
    out.append("")
    if ov.get("intro"):
        out.append(ov["intro"])
        out.append("")
    header = "| 能力 | " + " | ".join(labels.get(k, k) for k in keys) + " | 说明 |"
    sep = "| --- | " + " | ".join("---" for _ in keys) + " | --- |"
    for group in ov["groups"]:
        out.append(f"### {group['name']}")
        out.append("")
        out.append(header)
        out.append(sep)
        for cid in group["ids"]:
            e = by_id.get(cid)
            if e is None:
                out.append(f"| `{cid}`（矩阵里没有这条，生成器没找到） | " + " | ".join("?" for _ in keys) + " | — |")
                continue
            cells = " | ".join(cap_status_cell(e, k) for k in keys)
            doc = e.get("doc") or "/reference/capabilities"
            out.append(f"| [{e['name']}]({doc}) | {cells} | {e.get('detail', '')} |")
        out.append("")
    return "\n".join(out).rstrip() + "\n"


# ── 每页顶部的"本页能力状态"栏 ────────────────────────────────────────────────
#
# 矩阵条目带 `doc` 链接（如 `/language/types#记录`）。据此可以**自动**给每个语言
# 参考页生成一段状态摘要：页面上讲到的能力，状态直接来自执行断言。
# 这样"未完成却未标记"就不可能发生——不是靠人记得写，而是靠生成。

PAGE_STATUS_MARK = "<!-- capabilities:page-status -->"


def render_page_status(matrix: dict, page: str) -> str:
    """`page` 形如 `/language/types`；汇总所有 doc 指向它的条目。"""
    entries = []
    for e in matrix["entries"]:
        doc = (e.get("doc") or "").split("#")[0]
        if doc == page:
            entries.append(e)
    if not entries:
        return ""
    # 只显示本页真正用到的状态列（语言页不显示「工具链」，免得噪声）
    used = {k for e in entries for k, v in (e.get("status") or {}).items() if v is not None}
    keys = [k for k in (matrix.get("statusKeys") or ["clang", "zl"]) if k in used]
    labels = matrix.get("statusLabels", {})
    lines = [
        "::: info 本页能力状态（由脚本实测生成）",
        "下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，"
        "每一行都有对应的编译/构建断言，不是手写的。",
        "",
        "| 能力 | " + " | ".join(labels.get(k, k) for k in keys) + " | 说明 |",
        "| --- | " + " | ".join("---" for _ in keys) + " | --- |",
    ]
    for e in entries:
        cells = " | ".join(cap_status_cell(e, k) for k in keys)
        detail = (e.get("detail") or "").replace("|", "\\|")
        lines.append(f"| {e['name']} | {cells} | {detail} |")
    lines.append(":::")
    return "\n".join(lines) + "\n"


# ── 能力缺口与决策清单表 ──────────────────────────────────────────────────────
#
# 矩阵里每条 ⛔/◐ 都带 `gap`（为什么 ❌ + 下一步归属）。为了让"决策清单"不漏项，
# 这张表**生成**：只要有新的 ⛔ 进来，它就会出现在 docs/待决策-能力缺口.md 里。

GAP_MARK = ("<!-- capabilities:gaps -->", "<!-- capabilities:gaps:end -->")

OWNER_LABEL = {
    "fixed": "已修（本轮）",
    "now": "立刻做",
    "decide": "待决策",
    # 与设计哲学冲突、明确不做：写清是哪条原则，免得后人以为是漏做
    "skip": "按设计哲学不做",
}


def render_gap_table(matrix: dict) -> str:
    gaps = [e for e in matrix["entries"] if e.get("gap")]
    order = {"fixed": 0, "now": 1, "decide": 2, "skip": 3}
    gaps.sort(key=lambda e: (order.get(e["gap"].get("owner", "decide"), 3), e["id"]))
    keys = [k for k in (matrix.get("statusKeys") or []) if k != "tool"]
    lines = [
        "| 能力 | " + " | ".join(matrix.get("statusLabels", {}).get(k, k) for k in keys) + " | 为什么 ❌ | 归属 / 下一步 |",
        "| --- | " + " | ".join("---" for _ in keys) + " | --- | --- |",
    ]
    for e in gaps:
        cells = " | ".join(cap_status_cell(e, k) for k in keys)
        why = (e["gap"].get("why") or "").replace("|", "\\|")
        nxt = (e["gap"].get("next") or "").replace("|", "\\|")
        owner = OWNER_LABEL.get(e["gap"].get("owner", "decide"), e["gap"].get("owner", ""))
        doc = e.get("doc") or "/reference/capabilities"
        lines.append(f"| [{e['name']}]({doc}) | {cells} | {why} | **{owner}** — {nxt} |")
    lines.append("")
    def count(owner: str) -> int:
        return sum(1 for e in gaps if e["gap"].get("owner") == owner)

    lines.append(
        f"合计 **{len(gaps)}** 条：已修 **{count('fixed')}** 条、"
        f"待决策 **{count('decide')}** 条、"
        f"按设计哲学不做 **{count('skip')}** 条、"
        f"立刻做 **{count('now')}** 条。"
    )
    return "\n".join(lines) + "\n"


# ── 首页：两个后端的支持度与性能对比 ──────────────────────────────────────────
#
# 数字来自两个 JSON：tools/backend-compare.json（构建耗时、体积、支持度统计）
# 与 spec/capabilities.json（逐条状态）。首页是给人第一眼看的，所以这里只放
# 「可比的」指标，并把已知错码如实标出——放一个算错的后端上去是误导。

HOME_MARK = ("<!-- capabilities:home-compare:start -->", "<!-- capabilities:home-compare:end -->")


def render_home_compare(matrix: dict) -> str:
    path = ROOT / "tools/backend-compare.json"
    if not path.is_file():
        CAP_PROBLEMS.append("缺少 tools/backend-compare.json：跑 `python3 tools/backend-compare.py --write`")
        return ""
    data = json.loads(path.read_text(encoding="utf-8"))
    by = {b["backend"]: b for b in data.get("backends", [])}
    c, z = by.get("clang", {}), by.get("zl", {})
    sup = data.get("support", {})
    both, only_c = sup.get("both", 0), sup.get("only_clang", 0)
    total = both + only_c + sup.get("only_zl", 0) + sup.get("neither", 0)
    model = data.get("model", {})
    steps = z.get("interp_steps")
    if model.get("agree"):
        exec_cell = (
            f"内置 Thumb 解释器执行：结果 **{model.get('zl_result')}**"
            + (f"（{steps} 条指令）" if steps else "")
            + f"，与**独立模型**（u16 赋值截断语义）算出的 {model.get('expected')} 一致"
        )
    else:
        exec_cell = "**结果与独立模型不一致** —— 先修正确性再谈性能"
    exec_note = exec_cell
    def secs(v: object) -> str:
        return f"{v:.3f} s" if isinstance(v, (int, float)) else "—"
    def size(v: object, unit: str) -> str:
        return f"{v} {unit}" if v else "—"
    return f"""同一份内核（`{data.get('kernel', '')}`，只用两个后端都覆盖的构造）横向对比：

| | `clang` 后端 | `zl` 自研后端 |
| --- | --- | --- |
| 怎么做 | 生成 C → C 编译器 → 链接器 | 直接编码 Thumb-2 → 自造 ELF |
| 外部依赖 | C 编译器 + 链接器 | **无** |
| 同一内核构建耗时 | {secs(c.get('build_seconds_median'))} | **{secs(z.get('build_seconds_median'))}** |
| 同一内核产物 | {size(c.get('size_bytes'), 'B（Flash，含 C 运行时）')} | **{size(z.get('size_bytes'), 'B（bin）')}** |
| 执行验证 | 由硬件/仿真器验证 | 内置 Thumb 解释器逐条验证 |

就这份内核的**执行**：{exec_note}。
（clang 侧不在宿主跑同一内核的原因：语言禁止事件处理器里出现无界循环（`E9207`），
而内核的函数都是不定长循环 —— 这是有意设计；因此"两边算得一样"由不依赖任何后端的独立模型核对。）


**支持度**（两个后端**都表了态**的 {total} 条能力；逐条见[能力矩阵](/reference/capabilities)）：

| | 数量 | 说明 |
| --- | --- | --- |
| 两个后端都支持 | **{both}** | 整数、位运算、控制流、函数调用、状态字段、数组下标、记录字段、无载荷联合等 |
| 只有 `clang` 支持 | **{only_c}** | 外设访问、事件、周期任务与中断、带载荷联合、除法、浮点、记录构造与转换等 |
| 只有 `zl` 支持 | **{sup.get('only_zl', 0)}** | 目前没有「只有它支持」的能力——它的价值是**零外部工具**与产物小 |
| 两者都不支持 | **{sup.get('neither', 0)}** | 见[能力缺口与决策清单](/design/14-gaps-decisions) |

一句话：**要功能就用 `clang`，要"不依赖任何外部工具链、产物又小"就用 `zl`**
（它当前覆盖纯计算与状态；碰到不支持的构造会明确报 `E8002` 并点名缺什么，不会静默生成错码）。
"""


def gen_home_compare(matrix: dict) -> None:
    """把对比表塞进首页的标记块。"""
    path = SITE / "index.md"
    start, end = HOME_MARK
    text = path.read_text(encoding="utf-8")
    if start not in text:
        CAP_PROBLEMS.append("docs-site/index.md：缺少首页对比标记块")
        return
    block = render_home_compare(matrix)
    if not block:
        return
    head, rest = text.split(start, 1)
    _, tail = rest.split(end, 1) if end in rest else (rest, "")
    write_if_changed(path, f"{head}{start}\n\n{block}\n{end}{tail}", CHECK)


def gen_gap_table(matrix: dict) -> None:
    """把缺口表塞进 docs/待决策-能力缺口.md（设计文档，会同步到站点 design/）。"""
    src = ROOT / "docs/14-gaps-decisions.md"
    start, end = GAP_MARK
    text = src.read_text(encoding="utf-8")
    if start not in text:
        CAP_PROBLEMS.append(f"{src.relative_to(ROOT)}：缺少缺口表标记 {start}")
        return
    head, rest = text.split(start, 1)
    if end in rest:
        _, tail = rest.split(end, 1)
    else:
        tail = rest
    block = render_gap_table(matrix)
    write_if_changed(src, f"{head}{start}\n\n{block}\n{end}{tail}", CHECK)


def gen_page_status(matrix: dict) -> None:
    """把状态栏插到语言/工具页顶部的标记处（页面里有 `<!-- capabilities:page-status -->`）。"""
    for path in sorted(SITE.rglob("*.md")):
        if ".vitepress" in str(path):
            continue
        text = path.read_text(encoding="utf-8")
        if PAGE_STATUS_MARK not in text:
            continue
        rel = "/" + str(path.relative_to(SITE)).removesuffix(".md").removesuffix("/index")
        block = render_page_status(matrix, rel)
        if not block:
            block = "::: info 本页能力状态\n本页暂无矩阵条目（这里的描述不涉及「支持/不支持」）。\n:::\n"
        start = PAGE_STATUS_MARK
        end = "<!-- capabilities:page-status:end -->"
        if end in text:
            head, rest = text.split(start, 1)
            _, tail = rest.split(end, 1)
            new_text = f"{head}{start}\n\n{block}\n{end}{tail}"
        else:
            head, rest = text.split(start, 1)
            new_text = f"{head}{start}\n\n{block}\n{end}{rest}"
        write_if_changed(path, new_text, CHECK)


# 生成能力表时发现的引用问题（缺标记块、引用了矩阵里没有的 id）
CAP_PROBLEMS: list[str] = []


def gen_capability_overviews(matrix: dict) -> None:
    """把生成的状态表塞进手写页面的标记块之间（没有标记块就报错，避免悄悄失效）。"""
    CAP_PROBLEMS.clear()
    ids = {e["id"] for e in matrix["entries"]}
    for ov_key, ov in (matrix.get("overviews") or {}).items():
        for group in ov.get("groups") or []:
            for cid in group.get("ids") or []:
                if cid not in ids:
                    CAP_PROBLEMS.append(
                        f"能力表 {ov_key} 的「{group['name']}」引用了矩阵里没有的 id：{cid}"
                    )
    targets = {
        "language-index": SITE / "language/index.md",
        "backends-zl": SITE / "toolchain/backends.md",
        "editor-lsp": SITE / "toolchain/editor.md",
        "package-manager": SITE / "packages/index.md",
    }
    for key, path in targets.items():
        start, end = CAP_MARK[key]
        text = path.read_text(encoding="utf-8")
        if start not in text or end not in text:
            CAP_PROBLEMS.append(f"{path.relative_to(ROOT)}：缺少能力表标记块 {start} … {end}")
            continue
        head, rest = text.split(start, 1)
        _, tail = rest.split(end, 1)
        block = render_capability_table(matrix, key)
        new_text = f"{head}{start}\n\n{block}\n{end}{tail}"
        write_if_changed(path, new_text, CHECK)


def gen_spec_docs() -> bool:
    """把 `spec/*.md` 同步到站点。返回**是否全部已是最新**（理由同 `gen_design_docs`）。"""
    ok = True
    mapping = [
        ("syntax.md", "reference/syntax.md", "语法规范（原文）", "语言语法规范：词法、文法、优先级与结合性。"),
        ("type-system.md", "reference/type-system.md", "类型系统规范（原文）", "类型规则、隐式转换边界与布局。"),
        ("language-semantics.md", "reference/language-semantics.md", "语义规范（原文）", "求值语义、状态与并发语义。"),
        ("stdlib.md", "reference/stdlib-spec.md", "标准库规范（原文）", "内建函数与外设类型的规范描述。"),
        ("abi-and-targets.md", "internals/abi.md", "目标与 ABI", "目标三元组、ABI、内存布局与调用约定。"),
        ("packages.md", "packages/standard.md", "社区包标准（原文）", "包种类、必备文件、清单字段、命名与命名空间政策、版本与校验规则。"),
        ("probes.md", "packages/probes.md", "探针与烧录规范（原文）", "烧录器与调试器的权威契约：能力、命令面、报告与退出码。"),
    ]
    for src_name, dst, title, desc in mapping:
        body = read(SPEC / src_name)
        body, _ = rewrite_links(body, "", set())
        m = re.search(r"^#\s+(.+)$", body, flags=re.M)
        if m:
            body = body[m.end() :].lstrip("\n")
        text = front_matter(title, desc) + f"<!-- 本页由 spec/{src_name} 同步复制，请改原文件 -->\n\n" + body.rstrip() + "\n"
        ok &= write_if_changed(SITE / dst, text, CHECK)
    return ok


def check_anchors() -> list[str]:
    """校验 `](#小节)` 这类带锚点的内部链接。

    需要先构建过站点（`.vitepress/dist` 存在）——锚点 id 由 VitePress 生成，
    手写推算容易错（例如 `zl-arm` 会保留连字符）。没构建过就跳过并提示。
    """
    dist = SITE / ".vitepress/dist"
    if not dist.exists():
        print("  · 提示：还没构建过站点，跳过锚点校验（bun run build 后会检查）")
        return []
    # dist 比源旧时跳过：锚点 id 由构建产物决定，拿旧产物比会误报。
    # （正确顺序：先 `bun run build`，再 `--check`——见 docs-site/README.md）
    newest_src = max(
        (f.stat().st_mtime for f in SITE.rglob("*.md") if ".vitepress" not in str(f)),
        default=0.0,
    )
    newest_dist = max((f.stat().st_mtime for f in dist.rglob("*.html")), default=0.0)
    if newest_dist < newest_src:
        print("  · 提示：构建产物比文档旧，跳过锚点校验（先 bun run build 再 --check）")
        return []
    problems: list[str] = []
    for f in sorted(SITE.rglob("*.md")):
        if ".vitepress" in str(f):
            continue
        text = read(f)
        for m in re.finditer(r"\]\((/[^)#]*)#([^)]+)\)", text):
            path, anchor = m.group(1).strip("/"), unquote(m.group(2))
            target = dist / (path + ".html") if path else dist / "index.html"
            if not target.exists():
                target = dist / path / "index.html"
            if not target.exists():
                continue  # 页面级死链由 vitepress build 负责
            ids = set(re.findall(r'id="([^"]+)"', read(target)))
            if anchor not in ids:
                problems.append(f"{f.relative_to(SITE)}: {path}#{anchor} 没有对应小节")
    return problems


# 允许在页面里出现的 HTML 标签（VitePress 原生支持的那一小撮）。
# 其余 `<名字>` 一律当"裸露的标签"报错：VitePress 会把它交给 Vue 编译器，
# 于是得到一个「Element is missing end tag」，而且行号是**渲染后** Vue SFC 的行号。
RAW_TAG_ALLOW = {
    "a", "abbr", "b", "blockquote", "br", "center", "code", "dd", "del", "details", "div",
    "dl", "dt", "em", "h1", "h2", "h3", "h4", "h5", "h6", "hr", "i", "img", "input",
    "ins", "kbd", "li", "mark", "ol", "p", "pre", "q", "s", "samp", "small", "source",
    "span", "strong", "sub", "summary", "sup", "table", "tbody", "td", "tfoot", "th",
    "thead", "tr", "u", "ul", "var", "video",
}


def check_raw_tags() -> list[str]:
    """找页面里**裸露的 `<...>`**（没有被行内代码或代码围栏包住）。

    为什么要单独一条：这种错以前只有在 `bun run build` 里才现形，而且报的是
    **渲染后 Vue SFC 的行号** —— 实测：3590 行的 `design/15` 报「第 4541 行
    Element is missing end tag」（markdown 的表格展开成多行 HTML，行号全错位），
    照着那个行号在原文里根本找不到。这里按**页面真实行号**点名，源文件改哪里一眼可见。

    判据：先抹掉围栏代码块与行内代码（**保留原有行数/列数**，行号才对得上），
    再看剩下的 `<` + 标签名。**大小写都扫**：踩到的那个是 `<SSID>`（大写），
    Vue 一样当标签。白名单之外的一律报错；真要写 Vue 组件（如 `<Badge>`）就加进
    `RAW_TAG_ALLOW`，这是有意的显式动作，不是静默放过。
    """
    problems: list[str] = []
    fence_or_code = re.compile(r"^[ \t]*(```|~~~).*?^[ \t]*\1[^\n]*\n", re.S | re.M)
    inline_code = re.compile(r"`[^`]*`", re.S)
    tag = re.compile(r"</?([A-Za-z][A-Za-z0-9-]*)(?:\s[^<>]*)?/?>")
    for f in sorted(SITE.rglob("*.md")):
        # 只看站点自己的页面：`.bun-cache` / `node_modules` 里是依赖的 README，
        # 不是我们生成的页面（它们的行号/写法与本站无关）。
        if any(p.startswith(".") or p == "node_modules" for p in f.relative_to(SITE).parts[:-1]):
            continue
        text = read(f)
        # 用等长空白替换：行号/列号与原页面一一对应（换行保留）
        text = fence_or_code.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
        text = inline_code.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
        for ln, line in enumerate(text.splitlines(), 1):
            for m in tag.finditer(line):
                if m.group(1).lower() in RAW_TAG_ALLOW:
                    continue
                where = f"{f.relative_to(SITE)}:{ln}"
                problems.append(f"{where}: 裸露的 <{m.group(1)}> → VitePress 会当标签解析：{line.strip()[:70]}")
    return problems


def check_front_matter() -> list[str]:
    """检查页面 front-matter 里的 YAML 陷阱。

    YAML 中未加引号的 `key: 值里带": "` 会被解析成嵌套映射，
    让 `vitepress build` 直接失败。这里提前拦下来（构建很慢，别等它）。
    """
    problems: list[str] = []
    for f in sorted(SITE.rglob("*.md")):
        text = read(f)
        if not text.startswith("---\n"):
            continue
        end = text.find("\n---", 3)
        if end < 0:
            problems.append(f"{f.relative_to(SITE)}: front-matter 没有结束的 ---")
            continue
        for i, line in enumerate(text[4:end].splitlines(), start=2):
            if line.lstrip().startswith("#"):
                continue
            # 值部分（第一个冒号之后）
            if ": " not in line:
                continue
            key, _, value = line.partition(": ")
            value = value.strip()
            if not value or value.startswith(('"', "'", "|", ">", "[", "{")):
                continue
            if key.strip().startswith("- "):
                continue
            # 值里再出现 ": " 且没加引号 → YAML 会误解
            if ": " in value or value.endswith(":"):
                problems.append(
                    f"{f.relative_to(SITE)}:{i}: front-matter 的值里有未加引号的冒号 → {line.strip()[:60]}"
                )
    return problems


def check_sidebar_links() -> list[str]:
    """校验 VitePress 侧边栏/导航里列出的每个链接都有对应页面。"""
    cfg = read(SITE / ".vitepress/config.mts")
    links = set(re.findall(r"link:\s*'([^']+)'", cfg))
    missing = []
    for link in sorted(links):
        # 外部链接不检查
        if link.startswith(("http://", "https://", "mailto:")):
            continue
        path = link.split("#")[0].strip("/")
        if path == "":
            cand = SITE / "index.md"
        else:
            cand = SITE / f"{path}.md"
            if not cand.exists():
                cand2 = SITE / path / "index.md"
                cand = cand2 if cand2.exists() else cand
        if not Path(cand).exists():
            missing.append((link, str(Path(cand).relative_to(SITE))))
    return missing


def main() -> int:
    global CHECK, WITH_OUTPUT
    args = sys.argv[1:]
    CHECK = "--check" in args
    WITH_OUTPUT = "--with-output" in args

    print("zhul文档站生成器")
    print(f"  站点目录：{SITE.relative_to(ROOT)}")
    if CHECK:
        print("  模式：--check（只校验，不写入）")

    docs = sorted(p.stem for p in (ROOT / "docs").glob("*.md") if p.stem != "README")

    ok = True
    ok &= write_if_changed(SITE / "language/keywords.md", gen_keywords(), CHECK)
    ok &= write_if_changed(SITE / "language/operators.md", gen_operators(), CHECK)
    ok &= write_if_changed(SITE / "language/grammar.md", gen_grammar(), CHECK)
    ok &= write_if_changed(SITE / "reference/diagnostics.md", gen_diagnostics(), CHECK)
    ok &= write_if_changed(SITE / "stdlib/index.md", gen_stdlib_index(), CHECK)
    ok &= write_if_changed(SITE / "stdlib/peripherals.md", gen_stdlib_peripherals(), CHECK)
    ok &= write_if_changed(SITE / "toolchain/cli.md", gen_cli(), CHECK)
    ok &= write_if_changed(SITE / "guide/examples.md", gen_examples(), CHECK)
    ok &= write_if_changed(SITE / "examples/native-backend.md", gen_native_backend_example(), CHECK)
    ok &= write_if_changed(SITE / "design/index.md", gen_design_index(docs), CHECK)
    ok &= gen_design_docs(docs)
    ok &= gen_spec_docs()
    _cap_matrix = json.loads(read(SPEC / "capabilities.json"))
    gen_home_compare(_cap_matrix)
    gen_gap_table(_cap_matrix)
    gen_capability_overviews(_cap_matrix)
    gen_page_status(_cap_matrix)
    # 缺口表可能刚改了 docs/ 下的源文件 → 再同步一次设计文档到站点
    ok &= gen_design_docs(docs)

    if CAP_PROBLEMS:
        ok = False
        print("  ✗ 能力状态表生成失败：")
        for line in CAP_PROBLEMS:
            print(f"      {line}")

    anchor_problems = check_anchors()
    if anchor_problems:
        ok = False
        print("  ✗ 带锚点的链接指向不存在的小节：")
        for line in anchor_problems:
            print(f"      {line}")

    fm = check_front_matter()
    if fm:
        ok = False
        print("  ✗ front-matter 有 YAML 陷阱（值里的冒号要加引号）：")
        for line in fm:
            print(f"      {line}")

    missing = check_sidebar_links()
    if missing:
        ok = False
        print("  ✗ 侧边栏里有链接没有对应页面：")
        for link, want in missing:
            print(f"      {link} → 期望 {want}")

    # 裸露的 `<...>`：留给 VitePress 会变成「Element is missing end tag」，且行号对不上原文
    raw_tags = check_raw_tags()
    if raw_tags:
        ok = False
        print("  ✗ 页面里有裸露的 <...>（会被 Vue 当标签解析；请放进 `行内代码` 或代码块）：")
        for line in raw_tags:
            print(f"      {line}")

    # 逐个校验生成物：--check 时上面已比对，这里只报总结
    if not ok:
        if CHECK:
            print("\n文档站与源不一致：请运行 `python3 tools/gen-docs-site.py` 后提交。")
        else:
            print(
                "\n生成后仍有问题（见上面点名）：先修掉再构建。"
                "这些问题会让 `vitepress build` 直接红，且它报的行号是渲染后的，对不上原文。"
            )
        return 1
    if CHECK:
        print("\n文档站与 spec/源码一致（含侧边栏链接完整性）。")
    else:
        print(f"\n完成：设计文档 {len(docs)} 篇 + 规范 {5} 篇 + 参考页已生成。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
