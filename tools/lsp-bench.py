#!/usr/bin/env python3
"""LSP 编辑延迟计时：真起 `zl lsp`，模拟"一个多模块工程里连续敲字"。

**为什么量这个**：编辑器体验的成本几乎全在"改一个字 → 重新分析 → 回诊断"这条往返上。
`cargo test -p zl-lsp` 是进程内测试，量不到它；`tools/lsp-smoke.py` 只证明链路通、不报时间。

口径：`didChange` 发出 → 收到同一轮的 `publishDiagnostics`，取**中位**毫秒（各轮内容不同，
绕开"内容没变就不重算"的短路；同时报告"内容没变"那一路，它是纯缓存命中）。

用法：
  python3 tools/lsp-bench.py [--modules N] [--rounds K] [--zl <路径>] [--dir <工程目录>]
"""
import json
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = pathlib.Path(__file__).resolve().parent.parent
ZL = str(ROOT / "target/debug/zl")
MODULES = 12
ROUNDS = 30


def frame(obj) -> bytes:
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
    if length is None:
        return None
    return json.loads(f.read(length))


def make_project(root: pathlib.Path, n: int) -> pathlib.Path:
    (root / "src").mkdir(parents=True, exist_ok=True)
    deps, mods = [], []
    for i in range(n):
        d = root / "deps" / f"m{i}"
        (d / "src").mkdir(parents=True, exist_ok=True)
        (d / "zl.toml").write_text(
            f'[package]\nname = "bench/m{i}"\nversion = "0.1.0"\nkind = "lib"\n'
            f'description = "模块 {i}"\nlicense = "MIT OR Apache-2.0"\nzl = ">=0.3.0"\n',
            encoding="utf-8",
        )
        (d / "src/lib.zl").write_text(
            "".join(
                f"pub fn f{i}_{j}(x: u16) -> u16 {{ x +% {j}u16 }}\n" for j in range(30)
            ),
            encoding="utf-8",
        )
        deps.append(f'"bench/m{i}" = {{ path = "deps/m{i}" }}')
        mods.append(f'import "bench/m{i}" as m{i}')
    (root / "zl.toml").write_text(
        '[package]\nname = "bench/app"\nversion = "0.1.0"\nkind = "app"\n'
        'description = "lsp 分析计时"\nlicense = "MIT OR Apache-2.0"\nzl = ">=0.3.0"\n\n'
        "[dependencies]\n" + "\n".join(deps) + "\n",
        encoding="utf-8",
    )
    calls = "\n".join(f"  acc = acc +% m{i}.f{i}_7(acc)" for i in range(n))
    main = "\n".join(mods) + f"\n\nstate S = {{ acc: u16 = 1 }}\n\nfn accumulate() {{\n{calls}\n}}\n\nevery 1ms {{ accumulate() }}\n"
    (root / "src/main.zl").write_text(main, encoding="utf-8")
    return root / "src/main.zl"


def main() -> int:
    args = sys.argv[1:]
    n = int(args[args.index("--modules") + 1]) if "--modules" in args else MODULES
    rounds = int(args[args.index("--rounds") + 1]) if "--rounds" in args else ROUNDS
    zl = args[args.index("--zl") + 1] if "--zl" in args else ZL
    if "--dir" in args:
        root = pathlib.Path(args[args.index("--dir") + 1])
        root.mkdir(parents=True, exist_ok=True)
        main_zl = make_project(root, n)
    else:
        tmp = tempfile.mkdtemp(prefix="zl-lsp-bench-")
        root = pathlib.Path(tmp)
        main_zl = make_project(root, n)

    if not pathlib.Path(zl).is_file():
        print(f"跳过：找不到 {zl}（先 cargo build -p zl）")
        return 0

    proc = subprocess.Popen(
        [zl, "lsp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE
    )
    uri = main_zl.resolve().as_uri()
    text = main_zl.read_text(encoding="utf-8")

    proc.stdin.write(frame({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"capabilities": {}}}))
    proc.stdin.write(frame({"jsonrpc": "2.0", "method": "initialized", "params": {}}))
    proc.stdin.write(frame({"jsonrpc": "2.0", "method": "textDocument/didOpen",
                            "params": {"textDocument": {"uri": uri, "languageId": "zl", "version": 1, "text": text}}}))
    proc.stdin.flush()
    # 等首轮诊断
    while True:
        m = read_msg(proc.stdout)
        if m is None or m.get("method") == "textDocument/publishDiagnostics":
            break

    rid = [100]

    def hover_roundtrip() -> float:
        """发一个 `hover` 请求并等它的响应 —— 编辑器等一次分析就是这个往返。

        为什么不靠 `publishDiagnostics`：规范允许服务器**只在诊断变化时**才推，
        拿它当"分析完成"的信号会量到 0（我第一版就是这么错的）。
        """
        rid[0] += 1
        t0 = time.perf_counter()
        proc.stdin.write(frame({
            "jsonrpc": "2.0", "id": rid[0], "method": "textDocument/hover",
            "params": {"textDocument": {"uri": uri}, "position": {"line": 0, "character": 0}},
        }))
        proc.stdin.flush()
        while True:
            m = read_msg(proc.stdout)
            if m is None:
                return (time.perf_counter() - t0) * 1000
            if m.get("id") == rid[0]:
                return (time.perf_counter() - t0) * 1000

    # ① 真改动：每轮都换一点内容（避免命中"内容没变就不重算"）
    edit_ms = []
    for k in range(rounds):
        new = text.replace("acc: u16 = 1", f"acc: u16 = {k + 2}")
        proc.stdin.write(frame({
            "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": {"textDocument": {"uri": uri, "version": k + 2},
                       "contentChanges": [{"text": new}]},
        }))
        proc.stdin.flush()
        edit_ms.append(hover_roundtrip())

    # ② 内容不变：应命中缓存
    same_ms = []
    same_text = text.replace("acc: u16 = 1", f"acc: u16 = {rounds + 1}")
    for k in range(rounds):
        proc.stdin.write(frame({
            "jsonrpc": "2.0", "method": "textDocument/didChange",
            "params": {"textDocument": {"uri": uri, "version": rounds + k + 2},
                       "contentChanges": [{"text": same_text}]},
        }))
        proc.stdin.flush()
        same_ms.append(hover_roundtrip())

    # 规矩地收尾：shutdown → exit；不行就兜底 kill（计时工具不该因为礼数卡住）
    try:
        proc.stdin.write(frame({"jsonrpc": "2.0", "id": 999, "method": "shutdown", "params": None}))
        proc.stdin.write(frame({"jsonrpc": "2.0", "method": "exit", "params": None}))
        proc.stdin.flush()
        proc.stdin.close()
        proc.wait(timeout=5)
    except Exception:
        proc.kill()
        proc.wait(timeout=5)

    err = b""
    try:
        proc.stderr.close()
        err = b""
    except Exception:
        pass
    print(f"工程：{n + 1} 个模块；轮数 {rounds}")
    print(f"改一个字（重新分析）后 hover 往返：中位 {statistics.median(edit_ms):.1f} ms　最快 {min(edit_ms):.1f} ms")
    print(f"内容不变（应命中缓存）后 hover 往返：中位 {statistics.median(same_ms):.1f} ms　最快 {min(same_ms):.1f} ms")
    return 0


if __name__ == "__main__":
    sys.exit(main())
