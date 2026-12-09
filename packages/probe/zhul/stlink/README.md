# ST-Link 探针包

把烧写这件事描述成**数据**：`probe.toml` 说清用哪个工具、吃什么产物、命令怎么拼。
`zl flash` 读它，做四条**动手前**的校验，然后执行（或 `--dry-run` 只打印）。

## 用什么

| 项 | 值 |
| --- | --- |
| 工具 | `st-flash`（stlink 工具集）|
| 产物 | `app.bin`（纯镜像）|
| 接口 | SWD |
| 写入地址 | 芯片包的 `flash_origin`（默认 `0x08000000`）|

```console
$ zl flash                       # 用应用清单里 [flash] probe 声明的探针
$ zl flash --probe zhul/stlink --dry-run
$ zl flash --probe ../my-probe/probe.toml --port 0
```

## 装工具

```console
$ brew install stlink            # macOS
$ sudo apt install stlink-tools  # Debian/Ubuntu
```

Linux 下通常还需要 udev 规则才能免 root 访问 ST-Link。

## 换一块板/换一种探针

探针包**不认识芯片与板卡**，所以换探针只需换一个包（或用 `--probe` 指过去）。
自定义接口（DAPLink、串口 bootloader、厂内工装）照 `spec/packages.md` §4.1 的形状写一个
`kind = "probe"` 的包即可。
