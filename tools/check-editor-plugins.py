#!/usr/bin/env python3
"""校验编辑器插件工程内部与仓库之间的一致性（**离线**可跑，无需 JDK / IDE）。

为什么需要它：插件工程里充满了"字符串引用"——
`package.json` 里的语法文件路径、`plugin.xml` 里的实现类名、Gradle 里的版本号……
写错一个，IDE 里表现为"静默不高亮 / 插件加载失败"，很难查。
这里把这些引用逐条对齐，让错误在 CI 里就暴露。

检查项：
  VSCode 扩展
    1. package.json 是合法 JSON，字段齐全（name/version/engines/main）
    2. 声明的 languages[].configuration、grammars[].path、icon 文件都存在
    3. main 指向的文件在构建后存在（构建过才检查）
    4. contributes.commands 里的每个命令都在 src/extension.ts 里 registerCommand
    5. serverArgs 默认值包含 `lsp`（否则扩展拉起的不是语言服务器）
  JetBrains 插件
    6. plugin.xml 是合法 XML，且 META-INF 下的 config-file 引用存在
    7. plugin.xml 里 implementationClass 指向的 Kotlin object/类在源码里存在
    8. gradle.properties 的 pluginVersion/sinceBuild 被 build.gradle.kts 引用
    9. 关键资源存在：textmate 语法、插件图标、文件图标、LSP 服务器定义片段
 两者共有
   10. 语法文件副本与 editors/syntaxes/ 的单一来源一致（等价于 sync --check）

用法：
  python3 tools/check-editor-plugins.py           检查
  python3 tools/check-editor-plugins.py --quiet   只报问题
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
VSCODE = ROOT / "editors/vscode"
JETBRAINS = ROOT / "editors/jetbrains"
SYNTAX = ROOT / "editors/syntaxes"


def digest(p: Path) -> str:
    return hashlib.sha256(p.read_bytes()).hexdigest()


def check_vscode(problems: list[str], notes: list[str]) -> None:
    manifest_path = VSCODE / "package.json"
    if not manifest_path.is_file():
        problems.append("VSCode：缺少 package.json")
        return
    try:
        m = json.loads(manifest_path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as e:
        problems.append(f"VSCode：package.json 不是合法 JSON：{e}")
        return

    for key in ("name", "version", "engines", "main", "contributes"):
        if key not in m:
            problems.append(f"VSCode：package.json 缺少字段 `{key}`")
    if "vscode" not in m.get("engines", {}):
        problems.append("VSCode：engines 里缺少 vscode")

    contributes = m.get("contributes", {})
    for lang in contributes.get("languages", []):
        cfg = lang.get("configuration")
        if cfg and not (VSCODE / cfg).is_file():
            problems.append(f"VSCode：语言配置不存在：{cfg}")
        if not lang.get("extensions"):
            problems.append(f"VSCode：语言 {lang.get('id')} 没有声明扩展名")
    for g in contributes.get("grammars", []):
        p = g.get("path")
        if p and not (VSCODE / p).is_file():
            problems.append(f"VSCode：语法文件不存在：{p}")
    icon = m.get("icon")
    if icon and not (VSCODE / icon).is_file():
        problems.append(f"VSCode：图标不存在：{icon}")

    main = (m.get("main") or "").lstrip("./")
    if main and not (VSCODE / main).is_file():
        notes.append(f"VSCode：{main} 还没构建（bun run build 后会有）")

    src = VSCODE / "src/extension.ts"
    src_text = src.read_text(encoding="utf-8") if src.is_file() else ""
    for cmd in contributes.get("commands", []):
        cid = cmd.get("command", "")
        if cid and f"'{cid}'" not in src_text:
            problems.append(f"VSCode：命令 `{cid}` 在 extension.ts 里没有注册")
    for prop in contributes.get("configuration", {}).get("properties", {}):
        # 设置项应在源码里被读取（allow-list：trace.server 由客户端读）
        short = prop.split(".")[-1]
        if prop.endswith("trace.server"):
            continue
        if short not in src_text:
            notes.append(f"VSCode：设置 `{prop}` 在源码里没被读取（可能是客户端内部用）")

    args = (
        contributes.get("configuration", {})
        .get("properties", {})
        .get("zl.serverArgs", {})
        .get("default")
    )
    if isinstance(args, list) and "lsp" not in args:
        problems.append(f"VSCode：zl.serverArgs 默认值不含 `lsp`：{args}")


def check_jetbrains(problems: list[str], notes: list[str]) -> None:
    plugin_xml = JETBRAINS / "src/main/resources/META-INF/plugin.xml"
    if not plugin_xml.is_file():
        problems.append("JetBrains：缺少 plugin.xml")
        return
    try:
        tree = ET.parse(plugin_xml)
    except ET.ParseError as e:
        problems.append(f"JetBrains：plugin.xml 不是合法 XML：{e}")
        return
    root = tree.getroot()

    for tag in ("id", "name", "vendor", "depends"):
        if root.find(tag) is None:
            problems.append(f"JetBrains：plugin.xml 缺少 <{tag}>")

    # implementationClass / fieldName → Kotlin 源码里必须有对应 object/class
    kotlin_dir = JETBRAINS / "src/main/kotlin"
    kotlin_text = "\n".join(
        p.read_text(encoding="utf-8") for p in sorted(kotlin_dir.rglob("*.kt"))
    )
    for ext in root.iter():
        impl = ext.get("implementationClass")
        if not impl:
            continue
        cls = impl.split(".")[-1]
        if not re.search(rf"\b(object|class)\s+{cls}\b", kotlin_text):
            problems.append(f"JetBrains：plugin.xml 引用的实现类 `{cls}` 在 Kotlin 源码里不存在")
        if ext.get("fieldName") and ext.get("fieldName") != "INSTANCE":
            notes.append(
                f"JetBrains：{cls} 的 fieldName={ext.get('fieldName')}（Kotlin object 一般为 INSTANCE）"
            )

    # config-file 引用（可选依赖的附加描述符）
    for d in root.findall("depends"):
        cfg = d.get("config-file")
        if cfg and not (plugin_xml.parent / cfg).is_file():
            problems.append(f"JetBrains：config-file 不存在：{cfg}")

    # Gradle 版本一致性
    props = {}
    gp = JETBRAINS / "gradle.properties"
    if gp.is_file():
        for line in gp.read_text(encoding="utf-8").splitlines():
            if "=" in line and not line.strip().startswith("#"):
                k, v = line.split("=", 1)
                props[k.strip()] = v.strip()
    build = (JETBRAINS / "build.gradle.kts").read_text(encoding="utf-8") if (JETBRAINS / "build.gradle.kts").is_file() else ""
    for key in ("pluginVersion", "pluginSinceBuild", "pluginUntilBuild", "platformVersion"):
        if key not in props:
            problems.append(f"JetBrains：gradle.properties 缺少 {key}")
        elif key not in build:
            notes.append(f"JetBrains：build.gradle.kts 里没有引用 {key}（可能写死了值）")
    if not (JETBRAINS / "gradle/wrapper/gradle-wrapper.properties").is_file():
        notes.append("JetBrains：没有 gradle wrapper 配置（需要系统 gradle 或先跑 gradle wrapper）")

    # 关键资源
    res = JETBRAINS / "src/main/resources"
    for rel in ("textmate/zl.tmLanguage.json", "META-INF/pluginIcon.svg", "icons/zl.svg", "lsp4ij/zl-server.json"):
        if not (res / rel).is_file():
            problems.append(f"JetBrains：缺少资源 {rel}")

    # README 必须写明"需要 JDK/Gradle"这类前置条件
    readme = JETBRAINS / "README.md"
    if not readme.is_file():
        problems.append("JetBrains：缺少 README.md（构建步骤要可复现）")
    else:
        text = readme.read_text(encoding="utf-8")
        for want in ("gradlew", "buildPlugin", "zl lsp"):
            if want not in text:
                problems.append(f"JetBrains：README 里应说明 `{want}`")


def check_grammar_sync(problems: list[str]) -> None:
    src = SYNTAX / "zl.tmLanguage.json"
    if not src.is_file():
        problems.append("缺少语法单一来源：editors/syntaxes/zl.tmLanguage.json")
        return
    for target in (
        ROOT / "docs-site/.vitepress/grammars/zl.tmLanguage.json",
        VSCODE / "syntaxes/zl.tmLanguage.json",
        JETBRAINS / "src/main/resources/textmate/zl.tmLanguage.json",
    ):
        if not target.is_file():
            problems.append(f"语法副本缺失：{target.relative_to(ROOT)}")
        elif digest(src) != digest(target):
            problems.append(f"语法副本与单一来源不一致:{target.relative_to(ROOT)}")


def main() -> int:
    quiet = "--quiet" in sys.argv[1:]
    problems: list[str] = []
    notes: list[str] = []
    check_vscode(problems, notes)
    check_jetbrains(problems, notes)
    check_grammar_sync(problems)

    if problems:
        print("编辑器插件一致性检查**失败**：")
        for p in problems:
            print(f"  ✗ {p}")
        return 1
    if not quiet:
        if notes:
            print("提示（不阻断）：")
            for n in notes:
                print(f"  · {n}")
        print("编辑器插件一致性检查通过：VSCode 扩展 + JetBrains 插件。")
    return 0


if __name__ == "__main__":
    sys.exit(main())
