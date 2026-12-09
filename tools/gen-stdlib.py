#!/usr/bin/env python3
"""由 spec/stdlib.json 生成 crates/zl-spec/src/stdlib.rs（数据表）。

用法：
    python3 tools/gen-stdlib.py            # 生成
    python3 tools/gen-stdlib.py --check    # 校验是否最新（CI 用）
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec" / "stdlib.json"
OUT = ROOT / "crates" / "zl-spec" / "src" / "stdlib.rs"

HEADER = """//! 标准库签名表 —— **由 `spec/stdlib.json` 生成，请勿手工编辑**。
//!
//! 重新生成：`python3 tools/gen-stdlib.py`
//!
//! 本文件整体跳过 rustfmt（`cargo fmt` 不得改动生成物，否则新鲜度检查会失败）。

use crate::StdTy;
"""


BUILTIN_VARIANTS = {"Ok", "Empty", "Timeout", "WouldBlock", "Nack", "ArbitrationLost",
                    "MailboxFull", "BusError", "Invalid"}
# 内建记录的名单（`records` 段；`ty()` 解析联合载荷/字段类型时要认）
RECORD_NAMES = set()


def ret(spec: str) -> str:
    """`u8` / `ctx` / `u16 | Empty` / `Ok | Timeout` → StdRet。"""
    if "|" not in spec:
        if spec == "ctx":
            return "StdRet::Ctx"
        return f"StdRet::Ty({ty(spec)})"
    parts = [p.strip() for p in spec.split("|")]
    out = []
    for p in parts:
        if p in BUILTIN_VARIANTS:
            out.append(f"StdRetPart::Variant(\"{p}\")")
        else:
            out.append(f"StdRetPart::Ty({ty(p)})")
    return "StdRet::Union(&[" + ", ".join(out) + "])"


def param(spec: str) -> str:
    """`u8` / `in u8[]` / `inout u8[]` → StdParam 构造。"""
    mode = "Value"
    body = spec.strip()
    for marker, m in (("inout ", "InOut"), ("in ", "In")):
        if body.startswith(marker):
            mode = m
            body = body[len(marker):]
            break
    slice_ = body.endswith("[]")
    if slice_:
        body = body[:-2]
    return f"StdParam {{ ty: {ty(body)}, mode: StdMode::{mode}, slice: {'true' if slice_ else 'false'} }}"


def ty(name: str) -> str:
    mapping = {
        "()": "Void", "bool": "Bool", "u8": "U8", "u16": "U16", "u32": "U32",
        "u64": "U64", "i8": "I8", "i16": "I16", "i32": "I32", "i64": "I64",
        "f32": "F32", "Duration": "Duration", "ctx": "Ctx",
        "str": "Str", "u8[]": "U8Slice",
    }
    if name in mapping:
        return f"StdTy::{mapping[name]}"
    # 定长数组：`u8[8]` ⇒ `StdTy::Array(&StdTy::U8, 8)`（记录字段用；联合载荷不用数组）
    if name.endswith("]") and "[" in name:
        base, _, n = name[:-1].rpartition("[")
        try:
            ln = int(n)
        except ValueError:
            raise SystemExit(f"未知数组长度：{name}")
        return f"StdTy::Array(&{ty(base.strip())}, {ln})"
    if name in RECORD_NAMES:
        return f"StdTy::Record(\"{name}\")"
    raise SystemExit(f"未知类型名：{name}（见 spec/stdlib.json 的 typeNames/records）")


def emit(doc: dict) -> str:
    out = [HEADER]
    # 种类
    out.append("/// 外设种类（含方法签名与 C 调用模板）。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdKind {")
    out.append("    /// 种类族名（如 `Gpio`）。")
    out.append("    pub family: &'static str,")
    out.append("    /// 可接受的种类路径（如 `Gpio.Output`）。")
    out.append("    pub paths: &'static [&'static str],")
    out.append("    /// 这个种类绑**几根引脚**：1（绝大多数）或 2（互补对 `PwmPair`）。")
    out.append("    ///")
    out.append("    /// 2 根时语法是 `on <主脚>` ＋ periph 体内 `pin_b = <从脚>`（解析器已支持，")
    out.append("    /// 见 HIR 的 `check_periph`）；HIR 会查两脚的可用能力与重复绑定。")
    out.append("    pub pins: u8,")
    out.append("    /// 能力标签（见 spec/stdlib.md）。")
    out.append("    pub capabilities: &'static [&'static str],")
    out.append("    /// 已实现的方法。")
    out.append("    pub methods: &'static [StdMethod],")
    out.append("    /// 规范已声明、尚未实现的方法（HIR 报 E2001 时附说明）。")
    out.append("    pub pending: &'static [&'static str],")
    out.append("    /// 每个 `pending` 方法的**具名原因**（方法名, 原因）。用时报错里点名缺什么。")
    out.append("    pub pending_notes: &'static [(&'static str, &'static str)],")
    out.append("    /// 事件（`on <外设>.<事件>`）：名字 + 宿主轮询模板。")
    out.append("    pub events: &'static [StdEvent],")
    out.append("    /// 声明时的配置参数（`Gpio.Output(active_low = true)`）。")
    out.append("    pub config: &'static [StdConfig],")
    out.append("}")
    out.append("")
    out.append("/// 外设声明时的配置参数（docs/05 §2 的「配置参数」列）。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdConfig {")
    out.append("    /// 参数名。")
    out.append("    pub name: &'static str,")
    out.append("    /// 类型（`bool` / `u32`）；符号值参数为空串。")
    out.append("    pub ty: &'static str,")
    out.append("    /// 符号值集合（`parity` 的 `None`/`Even`/`Odd`）；值参数为空。")
    out.append("    pub values: &'static [&'static str],")
    out.append("    /// 布尔默认值（`None` 表示必须显式给出）。")
    out.append("    pub default_bool: Option<bool>,")
    out.append("}")
    out.append("")
    out.append("/// 方法形参：类型 + 传递方式（值 / 只读切片 / 可写切片）。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdParam {")
    out.append("    /// 元素类型。")
    out.append("    pub ty: StdTy,")
    out.append("    /// 传递方式。")
    out.append("    pub mode: StdMode,")
    out.append("    /// 是否是切片（`u8[]`）：C 侧是「指针 + 长度」两个实参。")
    out.append("    pub slice: bool,")
    out.append("}")
    out.append("")
    out.append("/// 返回类型：具体类型 / 由上下文决定 / 内建联合。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub enum StdRet {")
    out.append("    /// 具体类型。")
    out.append("    Ty(StdTy),")
    out.append("    /// 由上下文决定（`ctx`）。")
    out.append("    Ctx,")
    out.append("    /// 内建联合：`T | 变体`。")
    out.append("    Union(&'static [StdRetPart]),")
    out.append("}")
    out.append("")
    out.append("/// 内建联合的一个组成部分。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub enum StdRetPart {")
    out.append("    /// 载荷类型（成为 `Ok(T)`）。")
    out.append("    Ty(StdTy),")
    out.append("    /// 无载荷的内建变体名（如 `Empty`）。")
    out.append("    Variant(&'static str),")
    out.append("}")
    out.append("")
    out.append("/// 形参传递方式。")
    out.append("#[derive(Debug, Clone, Copy, PartialEq, Eq)]")
    out.append("#[rustfmt::skip]")
    out.append("pub enum StdMode {")
    out.append("    /// 传值。")
    out.append("    Value,")
    out.append("    /// `in`：只读切片。")
    out.append("    In,")
    out.append("    /// `inout`：可写切片。")
    out.append("    InOut,")
    out.append("}")
    out.append("")
    out.append("/// 外设方法签名。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdMethod {")
    out.append("    /// 方法名。")
    out.append("    pub name: &'static str,")
    out.append("    /// 形参类型。")
    out.append("    pub params: &'static [StdParam],")
    out.append("    /// 形参的**类型集合**（可选；非空时实参只需匹配其中任一项）。")
    out.append("    ///")
    out.append("    /// 用途：`Uart.write` 既要收 `str`/`u8[]`（原始字节），也要收 u8/u16/u32")
    out.append("    /// （十进制 ASCII 文本）。`params` 仍是「主签名」（切片 = 指针+长度，C 模板按它展开），")
    out.append("    /// `accepts` 只放宽**实参类型检查**；整数实参的发射由各后端按自身能力处理。")
    out.append("    pub accepts: &'static [StdParam],")
    out.append("    /// 返回类型。")
    out.append("    pub ret: StdRet,")
    out.append("    /// 运行时是否以 `zl_any` 传值（生成代码按上下文适配）。")
    out.append("    pub returns_any: bool,")
    out.append("    /// 变参形态：空 = 定参；`any` / `hex` = 任意个实参（调试打印，见 spec/stdlib.md §2.5）。")
    out.append("    pub variadic: &'static str,")
    out.append("    /// C 调用模板：`{handle}` 与 `{0}`/`{1}` 为占位符。")
    out.append("    pub c: &'static str,")
    out.append("}")
    out.append("")
    out.append("/// 外设事件（闭集，见 spec/stdlib.md §4）。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdEvent {")
    out.append("    /// 事件名。")
    out.append("    pub name: &'static str,")
    out.append("    /// 宿主轮询模板（`{handle}` 为占位符）：返回真表示事件到达。")
    out.append("    pub poll: &'static str,")
    out.append("}")
    out.append("")
    out.append("/// 种类路径 → 引脚动作（要不要读？上下拉？）。")
    out.append("///")
    out.append("/// 唯一来源是 `spec/stdlib.json` 的 `pinRoles`：cgen 按 `input` 决定**装不装 GPIO 读钩子**，")
    out.append("/// 并对真正的输入种类决定 `zl_gpio_init_input_pin(port, bit, pull)` 的参数。")
    out.append("/// `Gpio.OpenDrain` 是唯一的例外：它 `input = true`（开漏输出脚要能读 IDR，1-Wire 必需），")
    out.append("/// 但启动仍按 `zl_pin_od[]` 配成开漏输出 —— 见 cgen 的 `zl_pin_is_open_drain`。")
    out.append("/// 以前只按「输出」一种档配置引脚，于是输入脚停在复位态（真机档 `is_low()` 恒真 —— docs/15 S28）。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdPinRole {")
    out.append("    /// 种类路径（如 `Gpio.InputPullUp`）。")
    out.append("    pub path: &'static str,")
    out.append("    /// 这个脚**可读吗**（要读 IDR 就得装读钩子）；真正的输入种类也用它来配输入脚。")
    out.append("    pub input: bool,")
    out.append("    /// 上下拉：`none` / `up` / `down`（对应运行时的 `ZL_PULL_*`）。")
    out.append("    pub pull: &'static str,")
    out.append("}")
    out.append("")
    out.append("/// 全部引脚角色（覆盖 `KINDS` 里出现的每一条种类路径）。")
    out.append("#[rustfmt::skip]")
    out.append("pub static PIN_ROLES: &[StdPinRole] = &[")
    for role in doc["pinRoles"]:
        out.append("    StdPinRole {")
        out.append(f'        path: "{role["path"]}",')
        out.append(f'        input: {"true" if role.get("input") else "false"},')
        out.append(f'        pull: "{role.get("pull", "none")}",')
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// 内建函数签名。")
    out.append("#[derive(Debug)]")
    out.append("#[rustfmt::skip]")
    out.append("pub struct StdFn {")
    out.append("    /// 名字。")
    out.append("    pub name: &'static str,")
    out.append("    /// 形参类型（内建只有传值）。")
    out.append("    pub params: &'static [StdTy],")
    out.append("    /// 返回类型。")
    out.append("    pub ret: StdTy,")
    out.append("}")
    out.append("")
    out.append("/// 全部外设种类。")
    out.append("#[rustfmt::skip]")
    out.append("pub static KINDS: &[StdKind] = &[")
    for kind in doc["kinds"]:
        out.append("    StdKind {")
        out.append(f'        family: "{kind["family"]}",')
        paths = ", ".join(f'"{p}"' for p in kind["paths"])
        out.append(f"        paths: &[{paths}],")
        out.append(f'        pins: {int(kind.get("pins", 1))},')
        caps = ", ".join(f'"{c}"' for c in kind.get("capabilities", []))
        out.append(f"        capabilities: &[{caps}],")
        out.append("        methods: &[")
        for m in kind["methods"]:
            params = ", ".join(param(p) for p in m["params"])
            accepts = ", ".join(param(p) for p in m.get("accepts", []))
            out.append("            StdMethod {")
            out.append(f'                name: "{m["name"]}",')
            out.append(f"                params: &[{params}],")
            out.append(f"                accepts: &[{accepts}],")
            out.append(f'                ret: {ret(m["ret"])},')
            out.append(
                f'                returns_any: {"true" if m.get("returnsAny") else "false"},'
            )
            out.append(f'                variadic: "{m.get("variadic", "")}",')
            c = m["c"].replace('"', '\\"')
            out.append(f'                c: "{c}",')
            out.append("            },")
        out.append("        ],")
        out.append("        config: &[")
        for cf in kind.get("config", []):
            d = cf.get("default", None)
            dstr = (
                "Some(true)"
                if d is True
                else "Some(false)"
                if d is False
                else "None"
            )
            out.append("            StdConfig {")
            out.append(f'                name: "{cf["name"]}",')
            out.append(f'                ty: "{cf.get("type", "")}",')
            vals = ", ".join(f'"{v}"' for v in cf.get("values", []))
            out.append(f"                values: &[{vals}],")
            out.append(f"                default_bool: {dstr},")
            out.append("            },")
        out.append("        ],")
        pend = ", ".join(f'"{x}"' for x in kind.get("pending", []))
        out.append(f"        pending: &[{pend}],")
        out.append("        pending_notes: &[")
        for name, note in (kind.get("pendingNotes") or {}).items():
            escaped = note.replace('"', '\\"')
            out.append(f'            ("{name}", "{escaped}"),')
        out.append("        ],")
        out.append("        events: &[")
        for ev in kind.get("events", []):
            poll = ev["poll"].replace('"', '\\"')
            out.append("            StdEvent {")
            out.append(f'                name: "{ev["name"]}",')
            out.append(f'                poll: "{poll}",')
            out.append("            },")
        out.append("        ],")
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// 全部内建函数。")
    out.append("#[rustfmt::skip]")
    out.append("pub static BUILTINS: &[StdFn] = &[")
    for b in doc["builtins"]:
        params = ", ".join(ty(p) for p in b["params"])
        out.append("    StdFn {")
        out.append(f'        name: "{b["name"]}",')
        out.append(f"        params: &[{params}],")
        out.append(f'        ret: {ty(b["ret"])},')
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// 一个内建记录（`records` 段；如 CAN 的 `CanFrame`）：字段类型也是规范类型。")
    out.append("#[derive(Debug)]")
    out.append("pub struct StdRecord {")
    out.append("    /// 记录名（如 `CanFrame`）。")
    out.append("    pub name: &'static str,")
    out.append("    /// 规范里的说明。")
    out.append("    pub doc: &'static str,")
    out.append("    /// 字段（声明序；C 侧结构体布局按这个顺序）。")
    out.append("    pub fields: &'static [(&'static str, StdTy)],")
    out.append("}")
    out.append("")
    out.append("/// 内建记录表（唯一来源是 `spec/stdlib.json` 的 `records`）。")
    out.append("#[rustfmt::skip]")
    out.append("pub static BUILTIN_RECORDS: &[StdRecord] = &[")
    for r in doc.get("records", []):
        out.append("    StdRecord {")
        out.append(f'        name: "{r["name"]}",')
        escaped = r.get("doc", "").replace('"', '\\"')
        out.append(f'        doc: "{escaped}",')
        fields = ", ".join(f'(\"{f["name"]}\", {ty(f["ty"])})' for f in r["fields"])
        out.append(f"        fields: &[{fields}],")
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// 一个测试替身（`bind` 用）。")
    out.append("#[derive(Debug, Clone, Copy, PartialEq, Eq)]")
    out.append("pub struct TestDouble {")
    out.append("    /// 名字（`FakeGpio` / `FakeAnalog` / …）。")
    out.append("    pub name: &'static str,")
    out.append("    /// 实现了没有（未实现的在用时报 `E8002` 并点名）。")
    out.append("    pub implemented: bool,")
    out.append("}")
    out.append("")
    out.append("/// 测试替身（`bind` 用）：名字 + 实现状态。")
    out.append("///")
    out.append("/// **唯一来源是 `spec/stdlib.json`** —— 别处（zl-spec 的判据、zl-mir 的枚举、")
    out.append("/// 工具脚本）都必须从这里派生，否则就是「同一事实写多处」。")
    out.append("#[rustfmt::skip]")
    out.append("pub static TEST_DOUBLES: &[TestDouble] = &[")
    for b in doc["builtins"]:
        if b.get("category") != "test-double":
            continue
        out.append("    TestDouble {")
        out.append(f'        name: "{b["name"]}",')
        out.append(f'        implemented: {"true" if b.get("implemented") else "false"},')
        out.append("    },")
    out.append("];")
    out.append("")
    return "\n".join(out)


def main() -> int:
    doc = json.loads(SPEC.read_text(encoding="utf-8"))
    # 基本校验
    names = set(doc["typeNames"])
    # 内建记录：名字进 RECORD_NAMES（`ty()` 认它），字段类型必须是已知类型
    for r in doc.get("records", []):
        if r["name"] in names or r["name"] in BUILTIN_VARIANTS:
            raise SystemExit(f"record 名与已有类型/变体冲突：{r['name']}")
        RECORD_NAMES.add(r["name"])
    for r in doc.get("records", []):
        for f in r["fields"]:
            ty(f["ty"])  # 未知类型会 SystemExit（含数组元素）
    for kind in doc["kinds"]:
        pins = kind.get("pins", 1)
        if pins not in (1, 2):
            raise SystemExit(f"kinds[{kind['family']}].pins 只能是 1 或 2（收到 {pins}）")
        for m in kind["methods"]:
            for p in m["params"]:
                body = p.strip()
                for marker in ("inout ", "in "):
                    if body.startswith(marker):
                        body = body[len(marker):]
                        break
                if body.endswith("[]"):
                    body = body[:-2]
                if body not in names:
                    raise SystemExit(f"{kind['family']}.{m['name']}：未知类型 {p}")
            r = m["ret"]
            if "|" in r:
                for part in [x.strip() for x in r.split("|")]:
                    if part in BUILTIN_VARIANTS:
                        continue
                    if part not in names and part not in RECORD_NAMES:
                        raise SystemExit(
                            f"{kind['family']}.{m['name']}：未知返回类型部分 {part}"
                        )
            elif r not in names and r not in RECORD_NAMES:
                raise SystemExit(f"{kind['family']}.{m['name']}：未知返回类型 {r}")
            # 模板占位符必须与形参个数一致（变参方法的模板只引用 `{handle}` 与 `{0}`）
            import re as _re
            for idx in _re.findall(r"\{(\d+)(:len)?\}", m["c"]):
                if m.get("variadic"):
                    if int(idx[0]) > 1:
                        raise SystemExit(
                            f"{kind['family']}.{m['name']}：变参模板只能引用 {{{idx[0]}}}（0/1）"
                        )
                    continue
                if int(idx[0]) >= len(m["params"]):
                    raise SystemExit(f"{kind['family']}.{m['name']}：模板引用了不存在的实参 {{{idx[0]}}}")
        # `pendingNotes` 只能解释 `pending` 里的方法：写错一个键就等于**没有**给那个方法
        # 任何原因（HIR 报错时退回通用说明），而多出来的键永远不会被显示 —— 两者都是静默漂移。
        for name in kind.get("pendingNotes") or {}:
            if name not in (kind.get("pending") or []):
                raise SystemExit(
                    f"{kind['family']}.{name}：pendingNotes 的键必须是 pending 里的方法"
                )
    for b in doc["builtins"]:
        for p in b["params"] + [b["ret"]]:
            if p not in names:
                raise SystemExit(f"内建 {b['name']}：未知类型 {p}")
    # GPIO 引脚角色必须**覆盖** `Gpio` 族的每一条种类路径：漏一条就会让那条种类的引脚
    # 按"输出"配置，而症状是"输入读永远为低"这种只有上板才发现的静默错（docs/15 S28）。
    # 别的族（Pwm / AnalogIn / Uart）的引脚由各自的初始化负责，不在这张表里。
    roles = {r["path"]: r for r in doc.get("pinRoles", [])}
    gpio = next((k for k in doc["kinds"] if k["family"] == "Gpio"), None)
    if gpio is not None:
        for p in gpio["paths"]:
            if p not in roles:
                raise SystemExit(
                    f"spec/stdlib.json 的 pinRoles 缺种类路径 {p}"
                    f"（{gpio['family']} 的 paths 里有它）—— 补一条再生成"
                )
    for path, role in roles.items():
        if role.get("pull", "none") not in ("none", "up", "down"):
            raise SystemExit(f"pinRoles[{path}].pull 只能是 none/up/down")
    text = emit(doc)
    if "--check" in sys.argv:
        # 只比较**内容**：rustfmt 可能调整空行，格式由 `cargo fmt --check` 守
        def content(t: str) -> list[str]:
            return [line.rstrip() for line in t.splitlines() if line.strip()]

        if not OUT.exists() or content(OUT.read_text(encoding="utf-8")) != content(text):
            print(f"{OUT.relative_to(ROOT)} 已过期，请运行： python3 tools/gen-stdlib.py")
            return 1
        print(
            f"stdlib.rs 是最新的（{len(doc['kinds'])} 个种类 / "
            f"{sum(len(k.get('config', [])) for k in doc['kinds'])} 个配置参数 / "
            f"{sum(len(k['methods']) for k in doc['kinds'])} 个方法 / "
            f"{len(doc['builtins'])} 个内建）"
        )
        return 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(text, encoding="utf-8")
    print(
        f"已生成 {OUT.relative_to(ROOT)}：{len(doc['kinds'])} 个种类 / "
        f"{sum(len(k.get('config', [])) for k in doc['kinds'])} 个配置参数 / "
        f"{sum(len(k['methods']) for k in doc['kinds'])} 个方法 / {len(doc['builtins'])} 个内建"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
