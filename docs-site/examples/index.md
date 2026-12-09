---
title: 示例
description: 可运行示例索引
---

# 示例

仓库里的每个示例都能**在宿主档直接运行**（看状态与 GPIO 轨迹），也能构建到真机档。

- **[示例导览（含每个示例的真实输出）](/guide/examples)** —— 源码 + 实际运行结果
- **[自研后端示例（zl-arm）](/examples/native-backend)** —— 用 `--backend zl` 构建

```console
$ zl build --run examples/blink/main.zl                       # 宿主档
$ zl build --target thumbv7m-none-eabi examples/blink/main.zl # 真机档
```
