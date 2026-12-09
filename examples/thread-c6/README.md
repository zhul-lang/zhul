# examples/thread-c6 —— ESP32-C6 真机：**Thread（OpenThread）单节点自成一网**

这条示例要证明的是一条**能看见结果**的链：

1. 芯片包 `espressif/esp32c6` 的 `vendor/idf/` 把 `libopenthread.a`
   （7342364 B，`8b97b414…`：OpenThread 协议栈本体 **＋ ESP port 层** ——
   `esp_openthread_init` / `esp_openthread_launch_mainloop` / `esp_openthread_platform_init`
   与 91 个 `otPlat*` 都在里面，逐份 `llvm-nm` 核过）与 802.15.4 射频底座
   （`libieee802154.a` + `libbtbb.a`）链进固件。出处 / commit / 每份 SHA-256 见
   `packages/chip/espressif/esp32c6/vendor/idf/SOURCE.md` §2.3。
2. 语言层的 `Thread.start` 真的把协议栈起起来了（`spec/stdlib.json` 的模板 →
   芯片包 `thread.c` 的 `zl_thread_start`）。
3. 协议栈自己生成数据集、自己选主：**单节点最终成为 leader**（Thread 规范里
   「唯一的 FTD 自成一个分区」的行为，**不需要对端**）。

## 1 跑法

```sh
# ① 构建（C6 = RV32IMAC；声明了 `Thread` ⇒ 自动走芯片包的 IDF 那条链）
#    注意：**在示例目录里构建**（构建目录名按源文件路径起名，不含包名）。
cd examples/thread-c6
../../target/release/zl build --release --target zhul/rv32imac \
  --cc /opt/homebrew/opt/llvm/bin/clang src/main.zl --rebuild

# ② 烧进 factory 分区（0x10000），**连分区表一起**（0x8000）
../../target/release/zl flash target/zl-build/rv32imac-release-src-main/app.espimage.bin \
  --partition-table auto \
  --probe ../../packages/probe/zhul/esp32c6-serial \
  --port /dev/cu.usbmodem5CCD0033801 --format text

# ③ 看串口（115200 8N1）
screen /dev/cu.usbmodem5CCD0033801 115200     # 退出 screen：Ctrl-A K
```

判据：串口上出现 `[ot] role=leader rloc=…. channel=…`（见 §4）。

## 2 构建产物（本机实测数字，2026-10-21 终版）

```
入口：call_start_cpu0 0x408042F0
镜像（esp-app）：app.espimage.bin（864704 字节，4 段，校验和 0x66，
                    SHA-256 56c35b345e4e40664d3d64978ed12df87928688f66f25e71c567904a9a4725ad）
Flash 镜像 app.bin 828736 字节
```

* **864704 字节 < factory 分区的 1966080 字节（0x1E0000）** —— 余量 1.1 MB；
* **产物确定性**：同一份源码 + 同一个 `zl`，连跑两次 ⇒ 同一个 SHA-256（本机复核过）；
* 镜像里**真的链进了**协议栈（`app.sym` 里逐个可查，终版地址）：
  `esp_openthread_init` 0x4203B6A0、`esp_openthread_auto_start` 0x4203B7B6、
  `esp_openthread_launch_mainloop` 0x4203BA52、`otThreadGetDeviceRole` 0x4203EBCE、
  `otThreadGetRloc16` 0x4203EC42、`otLinkGetChannel` 0x4203E61A、
  `esp_ieee802154_enable` 0x4208A712、`zl_thread_start` 0x4200012C。

## 3 烧写（真板实测原文，14 步）

```
step 1/14 check-chip-facts ok=true          step 8/14 flash-partition-table ok=true
step 2/14 check-range ok=true               step 9/14 partition-table-reenter-download-mode ok=true
step 3/14 open-port ok=true                 step 10/14 partition-table-readback ok=true
step 4/14 enter-download-mode ok=true       step 11/14 app-reenter-download-mode ok=true
step 5/14 identify ok=true                  step 12/14 flash ok=true
step 6/14 disable-watchdogs ok=true         step 13/14 reenter-download-mode ok=true
step 7/14 spi-attach ok=true                step 14/14 readback ok=true
written=864704  mismatches=0  readbackChecked=true
```

分区表现场打包（`--partition-table auto`）：**3072 B @ 0x8000**，
`sha256-566038efe656c04a0dee5cabef51c9c7fdc93550af4261b51d50640153c18e40`，4 条条目
（`nvs data@0x9000+0x6000`、`phy_init data@0xF000+0x1000`、
`factory app@0x10000+0x1E0000`、`zb_storage data@0x1F0000+0x10000`），写完也读回对账。

> **这次运行之后（2026-10-21 晚些时候）**芯片包又加了一条 `zb_fct`
> （`data@0x1E0000+0x1000`，Zigbee 的 ZBOSS 要它），`factory` 相应收到 `0x1D0000`。
> 那是分区表的事：**本示例的应用镜像（`56c35b34…`）一个字节都没变**，上面这条 4 条条目的
> 打包记录是当时那次运行的原始事实，保留不动。

## 4 真板串口原文（2026-10-21，115200 8N1，**原始字节转文本**）

选主过程（同一块板、同一次运行；`rloc=0xfffe` 是 OpenThread 的"无效 RLOC16"）：

```
[ot] role=detached rloc=0xfffe channel=15
[ot] role=detached rloc=0xfffe channel=15
[ot] role=detached rloc=0xfffe channel=15
E (33878) OT_STATE: Failed to post OPENTHREAD_EVENT_ROLE_CHANGED
E (33879) OT_STATE: handle_ot_role_change(69): Failed to post OPENTHREAD_EVENT_ATTACHED. Err: ESP_OK
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
[ot] role=leader rloc=0x7000 channel=15
```

**判据达成**：`role=leader`（`ZL_THREAD_ROLE_LEADER` = 4）连续 16 行、2 s 一行稳定；
`rloc=0x7000`（router id 28、child id 0）、`channel=15` 都是 OpenThread 自己选的。

> 那两条 `E (...) OT_STATE` 是 IDF port 层想把事件 post 到 **默认事件循环**，而我们的构建
> 没有建那个循环（`HOST_CONNECTION_MODE_NONE`、也不做 `esp_netif`）⇒ `esp_event_post`
> 失败并打了日志。它**不影响选主**（下一行就是 `role=leader`），如实留在这里。
> 顺带：这两行能打出来，正说明 §4.2 修的那个 `%.*s` 生效了 —— 在此之前 OT 的日志格式串
> 一进来就 Load access fault。

### 4.1 第一次真板跑：崩在 `esp_vfs_write`（**已修**，留档）

第一次烧的镜像（864480 B / `92f622b3…`）起来后立刻挂：

```
ZL: boot ok (app_main reached; console = UART0/CH343)
[ot] 占位 fd=0（OpenThread 的 eventfd 会是下一个）
Guru Meditation Error: Core  0 panic'ed (Store access fault). Exception was unhandled.
MEPC    : 0x4200d7aa  RA      : 0x4203c40e  SP      : 0x4087efe0  GP      : 0x4080a630
MSTATUS : 0x00001881  MTVEC   : 0x40800001  MCAUSE  : 0x00000007  MTVAL   : 0x00000001
```

反查（`app.sym` + `llvm-objdump`）：

| 值 | 符号 | 含义 |
| --- | --- | --- |
| `MCAUSE=0x7` | — | Store/AMO access fault |
| `MTVAL=0x1` | — | 写地址 **1** |
| `MEPC=0x4200d7aa` | `esp_vfs_write+0x3e` | `sw a5, 0x0(s2)`（把 errno 写到 **a0 指向的 int**） |
| `RA=0x4203c40e` | `otTaskletsSignalPending+0x20` | 它 `jalr <write>`（写 eventfd 8 字节） |

**根因**：本构建的 `libvfs.a` 里 `esp_vfs_write` / `esp_vfs_read` / `esp_vfs_close` 是
**newlib retarget 形态** —— 第一个实参是 errno 槽指针（`struct _reent *`，第 0 个字段就是
`int _errno`），不是 `int fd`。`vfs.c.obj` 的序言是 `mv s2,a0; mv a0,a1`，错误分支
`sw a5,0x0(s2)` 就是证据；`esp_vfs_read` / `esp_vfs_close` 一模一样。
我们按 3 实参传 `fd=1` ⇒ 它把 errno 写到了地址 0x1。
**修法**：`thread.c` 按真实 ABI 声明 `(int *errno_slot, int fd, …)`，传 `__errno()`。

> **同一颗雷在 Zigbee 那条链上**：`zigbee.c` 的 `read`/`write` 当初也是同样的 3 实参原型
> （注释还写着"与 esp-idf v5.1 的 vfs.c 一致"）。ZBOSS 的 `zb_esp_set_event` 会写 eventfd
> ⇒ 就算它过了 NVRAM 断言，也会以同样的方式崩在地址 0x1。本轮按"只做 Thread、
> 别碰 Zigbee"的约定**没有改**它 —— **2026-10-21 的下一轮已经按这里的 ABI 改掉了**
> （`zigbee.c` 现在也是 `(int *errno_slot, int fd, …)` + `__errno()`，见
> `examples/zigbee-c6/README.md` §4.2）。

### 4.2 第二次真板跑：崩在 `vsnprintf`（**已修**，留档）

修完 VFS 后，崩溃点前进到 OpenThread 自己打日志的地方：

```
[ot] 占位 fd=0（OpenThread 的 eventfd 会是下一个）
Guru Meditation Error: Core  0 panic'ed (Load access fault). Exception was unhandled.
MEPC    : 0x42000924  RA      : 0x00000073  SP      : 0x4087efe0
MSTATUS : 0x00001881  MTVEC   : 0x40800001  MCAUSE  : 0x00000005  MTVAL   : 0x0000000e
```

反查：`MEPC` = `vsnprintf+0x14c`（`lbu a7, 0x0(s5)`，`s5=0xE`），调用链（从栈上逐个符号
解出来）`esp_openthread_init → ot::Instance::InitSingle → ot::Instance::Instance →
ot::Mac::Mac → ot::Mac::SubMac::Enable → ot::Logger::LogAtLevel<DEBG> →
Logger::LogVarArgs → ot::StringWriter::Append("%.*s%s: ") → vsnprintf`。

**根因**：本仓库的 printf 引擎（`vendor/idf/src/zl_esp_libc.c`）只认字面宽度，**不支持
`*` 宽度/精度** ⇒ `"%.*s%s: "` 里 `%.*s` 的**精度实参（14）被当成 `%s` 的字符串指针**，
对地址 0xE 取字节 ⇒ Load access fault。
**修法**：给引擎加 `*` 宽度/精度（含 `%.*s` 的截断语义），**用宏门** `ZL_LIBC_STAR_FORMAT`
**只在声明了 `Thread` 的构建**里编进来（`crates/zl/src/main.rs` 加 `-D`）。
为什么必须门控：这个文件是所有 IDF 构建共用的，无条件改会让 WiFi / BLE / 802.15.4 /
Zigbee 四个镜像的 `.text` 变化 —— 而本轮的硬约束是它们**逐字节不变**（改完复核过：

`wifi-ap-c6 d1dc5e7e…` ✓ `ble-advertise-c6 8a3aa5f9…` ✓
`ieee802154-tx-c6 5ef64de7…` ✓ `blink-c6 8f0bd154…` ✓）。

## 5 打印为什么在 C 侧（不是"没做完"）

`zl build --release` 会把语言层的 `dbg.*` 整段剔除（`spec/stdlib.md` 的编译期开关）⇒
release 档的 ZL 程序**没有**打印能力。所以状态行由芯片包 `thread.c` 打印 —— 与
`zigbee.c` 的 `role=coordinator` 是同一条先例；而且 `thread.c` 打的每个数都是从**语言层
同一个入口**（`zl_thread_role()` / `zl_thread_rloc()` / `zl_thread_channel()`）读回来的，
`examples/thread-c6/src/main.zl` 的主循环走的也是这三个入口 ⇒ 串口上的 `role=` 就是
`Thread.role()` 的返回值，不是另算一份。

## 6 验证到哪一步（**如实**）

- **已验证（真板）**：构建 / 烧写（14 步 + 读回对账）/ 引导 / `esp_openthread_init` /
  `esp_openthread_auto_start` / **选主到 `role=leader`**（`rloc=0x7000`、`channel=15`，
  连续 16 行稳定）。
- **未验证（本轮范围外）**：组网互连 —— 第二个节点加入、路由转发、SRP/DNS、
  与 Border Router 的边界。本机只有一块 C6 ⇒ 验的是"单节点自己当选 leader"这条规范行为。
- **未实现**：Thread CLI（`CONFIG_OPENTHREAD_CLI` 那套要 `linenoise` / `esp_console`，
  本包没有 vendor）；host 连接（CLI over UART / RCP over UART 或 SPI）——
  `thread.c` 对那条路上用到的 driver 符号给的是**点名停机**的替身（真走到就 `zl_panic`）。
- **顺带记录**：`OT_STATE` 那两条 `esp_event_post` 失败日志（见 §4）说明我们没有建默认
  事件循环 / `esp_netif`；单节点选主不需要它们，但**将来要接 `esp_netif` 或 DTLS
  commissioning 时**得先把这一层补上**（§4.1 那个 Zigbee VFS 原型已经补上了）。
