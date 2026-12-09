# CMSIS-DAP 探针包（pyOCD）

支持 CMSIS-DAP / DAPLink 类探针（以及 pyOCD 能驱动的其它调试器）。与 ST-Link、J-Link 一样，
它只是一个**包**：换探针就是换包，`zl` 本身不认识任何具体探针。

## 能力

| 能力 | 命令 | 说明 |
| --- | --- | --- |
| `flash` | `pyocd flash -t <芯片> --base-address <地址> <产物>` | 烧写（顶层 `command` 是它的简写）|
| `reset` | `pyocd reset -t <芯片>` | 复位并运行 |
| `erase` | `pyocd erase -t <芯片> --chip` | 全片擦除 |
| `debug` | `pyocd gdbserver -t <芯片>` | 起 GDB server（默认 3333 端口）|

```console
$ zl flash  --probe zhul/dap --dry-run
$ zl probe reset --probe zhul/dap
$ zl probe debug --probe zhul/dap
```

## 装工具

```console
$ pip install pyocd
$ pyocd list            # 确认探针被认出来
```

`{chip}` 来自芯片包的型号名；pyOCD 的 target 名与其内置列表一致（如 `stm32f103c8`），
不一致时用 `--chip <名字>` 覆盖。
