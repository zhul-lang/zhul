#!/usr/bin/env python3
"""真进程 LSP 冒烟：起 `zl lsp`，走 stdio，发 initialize/didOpen，读诊断与大纲。

为什么要有它：`cargo test -p zl-lsp` 是**进程内**测试（直接调 `Server::handle`），
覆盖不到"CLI 子命令 -> stdio 主循环 -> Content-Length 分帧 -> 真实二进制的行为"。
这个脚本把整条链路跑一遍，也是发布检查的一项。

注意：必须用**新构建**的二进制（改完 LSP 记得 `cargo build -p zl`），
否则冒烟的是旧代码——这里踩过一次。

用法：
  python3 tools/lsp-smoke.py [--zl <路径>]
"""
import json, subprocess, sys, tempfile, pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
ZL = str(ROOT / "target/debug/zl")
if "--zl" in sys.argv:
    ZL = sys.argv[sys.argv.index("--zl") + 1]

def frame(obj):
    body = json.dumps(obj, ensure_ascii=False).encode()
    return b"Content-Length: %d\r\n\r\n" % len(body) + body

def read_msg(f):
    length = None
    while True:
        line = f.readline()
        if not line:
            return None
        line = line.strip()
        if not line:
            break
        if line.lower().startswith(b"content-length:"):
            length = int(line.split(b":")[1])
    return json.loads(f.read(length))

work = tempfile.mkdtemp(prefix="zl-lsp-smoke-")
src = pathlib.Path(work) / "src"
src.mkdir(parents=True)
(src / "main.zl").write_text(
    'state S = {\n  lux: u16 = 0\n  lit: bool = false\n}\n\n'
    'fn bright(lux: u16) -> u8 {\n  if lux < 100u16 {\n    0u8\n  } else {\n    100u8\n  }\n}\n\n'
    'every 100ms {\n  state.lit = bright(state.lux) > 0u8\n}\n', encoding="utf-8")
# 故意留一个错误：未解析的引用
broken = (pathlib.Path(work) / "src/main.zl").read_text().replace("bright(state.lux)", "nope(state.lux)")
( pathlib.Path(work) / "src/main.zl").write_text(broken, encoding="utf-8")

proc = subprocess.Popen([ZL, "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                        stderr=subprocess.PIPE, cwd=work)
uri = "file://" + str(pathlib.Path(work, "src/main.zl"))
msgs = [
    {"jsonrpc":"2.0","id":1,"method":"initialize","params":{"rootUri":"file://"+work}},
    {"jsonrpc":"2.0","method":"initialized","params":{}},
    {"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{
        "uri":uri,"languageId":"zl","version":1,"text":broken}}},
    {"jsonrpc":"2.0","id":2,"method":"textDocument/documentSymbol","params":{"textDocument":{"uri":uri}}},
    {"jsonrpc":"2.0","id":3,"method":"shutdown"},
    {"jsonrpc":"2.0","method":"exit"},
]
try:
    out, err = proc.communicate(b"".join(frame(m) for m in msgs), timeout=30)
except subprocess.TimeoutExpired:
    proc.kill(); print("✗ 超时：服务器没退出"); sys.exit(1)

import io
f = io.BytesIO(out)
got = []
while True:
    m = read_msg(f)
    if m is None: break
    got.append(m)

caps = None; diags = None; syms = None; ids = []
for m in got:
    if m.get("id") == 1 and "result" in m: caps = m["result"]["capabilities"]
    if m.get("method") == "textDocument/publishDiagnostics": diags = m["params"]
    if m.get("id") == 2 and "result" in m: syms = m["result"]
    if "id" in m: ids.append(m["id"])

print("响应 id：", ids)
print("能力：", sorted(k for k in (caps or {}) if k.endswith("Provider") or k == "textDocumentSync"))
assert caps and caps.get("completionProvider") and caps.get("hoverProvider"), "能力声明不全"
assert diags is not None, "没有收到诊断通知"
codes = [d["code"] for d in diags["diagnostics"]]
print("诊断：", codes, "→", diags["diagnostics"][0]["message"] if diags["diagnostics"] else "")
assert "E2001" in codes, f"应报未解析的引用：{codes}"
assert isinstance(syms, list) and any(s["name"] == "S" for s in syms), f"大纲应有 state：{syms}"
print("退出码：", proc.returncode)
assert proc.returncode == 0, proc.returncode
print("✓ 真进程 LSP 冒烟通过：initialize → didOpen → 诊断(E2001) → documentSymbol → shutdown/exit")
