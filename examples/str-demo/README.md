# examples/str-demo —— `str` / `Buf` 内置类型的用法

这个示例只演示**语言层**的两件事，不需要 ESP-01S、不需要 AP：

| 类型 | 用来做什么 | 关键性质 |
| --- | --- | --- |
| `str` | 编译期就知道的文本（AT 指令、SSID/密码） | 不可变 UTF-8 字节序列 + 显式长度（**无 NUL**）；`++` 在**编译期**折成一个静态数组 |
| `Buf` | 运行期拼 **带数字** 的命令（`AT+CIPSEND=<n>`） | 固定 128 字节、无分配；`write_*` **有界**（装不下返回 `false`，一个字节都不写） |

## 跑法

```console
$ zl test examples/str-demo/src/main.zl
$ zl build --target thumbv7m-none-eabi examples/str-demo/src/main.zl
$ llvm-nm -u target/zl-build/thumbv7m-debug-src-main/app.elf   # 应为空
```

## 六个宿主断言（逐字节）

1. 编译期拼接：`JOIN_CMD` 长度 **31**（`AT+CWJAP="` 10 + 琦喻 6 + `","` 3 + `wifi-pass` 9 + `"\r\n` 3）；
2. UTF-8：`"琦喻"` = 6 字节 `E7 90 A6 E5 96 BB`；
3. `str` 零拷贝传给 `Uart.write`（`len` 由视图给出）；
4. `Buf` 拼 `AT+CIPSEND=173\r\n`：16 字节，`[11..15] = 49 55 51 13 10`；
5. 有界：128 字节写满后 `write_u8` 返回 `false` 且长度不变（不静默截断）；
6. `Buf.as_str()` / `bytes()` 是只读视图，`len` / `has_prefix` / `eq` 按字节比较。

## 生成物证据

- 编译期拼接只产生**一份** `static const u8 ZL_STR_LIT_0[31]`（`.rodata`），全文**没有** `memcpy`；
- `esp.at_send(console, "AT\r\n", 4u16, …)` / `esp.at_custom(console, JOIN_CMD, 31u16, …)`
  直接编译：驱动的形参仍是 `u8 v_data[64]` / `u8 v_cmd[64]`，调用点传静态数组指针（**驱动包一行未改**）。

## 未验证

- **真机**：没有 ESP-01S、没有 AP —— 只证明语言层与生成的 C/ELF；AT 协议正确性归
  `packages/driver/espressif/esp8266ex` 与它的示例。
- 自研后端（`--backend zl`）尚不支持 `str`/`Buf`（用到会点名报错）；真机档用默认 clang 后端。
- `Buf` 容量固定 128 字节、不能作形参（按值传会复制）；要跨函数传缓冲请用 `u8[N]` + `inout`。
