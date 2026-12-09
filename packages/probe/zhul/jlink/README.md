# J-Link 探针包

用 `JLinkExe` 的命令文件完成烧写与复位运行。

| 项 | 值 |
| --- | --- |
| 工具 | `JLinkExe`（SEGGER J-Link 软件包）|
| 产物 | `app.bin`（纯镜像）|
| 接口 | SWD |
| 命令文件 | 由 `script` 行生成临时文件，路径经 `{script}` 传入 |

```console
$ zl flash --probe zhul/jlink --dry-run
$ zl flash --probe zhul/jlink
```

## 为什么需要 `script`

`JLinkExe` 的烧写动作（`loadbin`）没法只用命令行参数表达，必须走 CommanderScript。
探针包用 `script` 声明那几行（同样支持占位符），`zl flash` 负责写临时文件、执行、清理。

## `{chip}` 从哪来

来自**芯片包**的型号名。J-Link 要求设备名与其器件库一致（例如 `STM32F103C8`）；
若芯片包里的名字与 J-Link 的写法不同，用 `--chip <名字>` 覆盖即可（不改包）。
