# examples/dht11-at-wifi —— 真板：DHT11 → STM32F103C8T6 → ESP-01S（AT）→ Mac

**唯一目标**：在真板上把 DHT11 的温湿度读出来，并通过 ESP-01S 的 AT 指令送到 Mac 上打印。

- 依赖三件（只有这三件）：板级包 `zhul/bluepill`、驱动包 `aosong/dht`、
  驱动包 `espressif/esp8266ex`。
- **没有第二路 UART**（USART2 的 PA2/PA3 不在芯片包引脚表里）⇒ 没有本地调试输出。
  所以"结果对不对"有两条可证明的路径：① 经 ESP 上报到 Mac；② SWD 把 `zl_state` 读回来。
- **凭据与 Mac 的内网地址不进仓库**：入库的 `src/netcfg.zl` 是**全零 stub**，
  真值由 `tools/inject-net.py` 从环境变量生成（§5）。

## 0 一句话结论（2026-10-18 真板实测）

| 环节 | 状态 | 证据 |
| --- | --- | --- |
| ST-Link 认出 | ✅ | `st-info --probe` ⇒ `Found 1 stlink programmers`、chipid `0x410` |
| 编译（真机档 release） | ✅ | `app.bin` 10756 B（**注入凭据后**的构建；入库 stub 构建 9912 B）、`llvm-nm -u` **0 行** |
| 烧写 + 校验 | ✅ | `st-flash` ⇒ `Flash written and verified! jolly good!` |
| DHT11 读数 | ✅ | 真板 SWD 读回 `T=24.0 ℃ H=66.7 %RH`，多次读数在变（§4.2） |
| AT 链路 | ✅ | `trace=(1,0),(5,0)`：`AT` 探活 `OK`、`AT+CWMODE=1` `OK` |
| **AT+CWJAP 关联 AP** | ❌ **卡这里** | 模块只回 `WIFI DISCONNECT` / `busy p...`，拿不到 `WIFI GOT IP` + `OK` |
| Mac 收到 `T=..,H=..` | ❌ 未达成 | `tools/at-sink.py` 一直**没有连接进来**（因为上一步没通） |

**卡点不在固件**：`AT`、`AT+CWMODE`、`AT+CIPMUX` 的命令通路都验证过；卡在 ESP-01S
与 AP `<SSID>` 的关联。下一步要查的与环境有关，见 §6。

## 1 接线表（与芯片包的实际 GPIO 能力一致）

| 信号 | STM32 引脚 | 芯片包 `caps`（来源：`packages/chip/st/stm32f103c8t6/chip.toml`） | 对端 |
| --- | --- | --- | --- |
| DHT11 DATA | **PB12** | `Gpio.Output`、`Gpio.OpenDrain`、`Gpio.Input` ⇒ 开漏可用（驱动要求 `Gpio.OpenDrain`） | DHT11 2 脚 DATA，10 kΩ 上拉到 3.3V |
| DHT11 VCC / GND | 3.3V / GND | — | DHT11 1 脚 / 4 脚（3 脚 NC） |
| ESP TXD → MCU RX | **PA10** | `Gpio.Input`、`Uart`、`Rs485` ⇒ USART1_RX 可用 | ESP-01S **TXD** |
| ESP RXD → MCU TX | **PA9** | `Gpio.Output`、`Gpio.OpenDrain`、`Gpio.Input`、`Uart`、`Rs485` ⇒ USART1_TX 可用 | ESP-01S **RXD** |
| ESP 供电 | 独立 3.3V（≥300 mA） | — | ESP-01S VCC；CH_PD/EN 上拉到 3.3V；GND 与板子共地 |
| 本地调试输出 | **没有** | PA2/PA3（USART2）**不在引脚表里** | — |

引脚与波特率在生成物里可以逐条核对（`zl build --emit-c`）：

```text
static const zl_rt_pin zl_pins[] = {
  { 1u, 12u, 0u }, /* line */      ← PB12（DHT11 DATA）
  { 0u,  9u, 0u }, /* console */   ← PA9（USART1_TX；RX 由芯片驱动配成 PA10）
  { 0u,  0u, 0u }, /* spare */     ← PA0（见 §6.1 的绕行）
};
static const u8 zl_pin_od[] = { 1u, 0u, 0u };   ← DHT11 那根线是开漏
static const u32 zl_uart_baud[] = { 115_200u, … };
```

> 为什么 DATA 写 `on board.led2`：板级包把 PB12 绑成了 `led2`（`Gpio.Output`）。同一根脚
> 以 `Gpio.OpenDrain` 复用是语言层允许的（`on` 指向板级名字），生成物里 `zl_pin_od[line]=1`、
> 初始化走 `zl_gpio_init_pin_od`。`zl.toml` **不能**再直接列 `st/stm32f103c8t6`
> （芯片包由板级包传递依赖进来，再列一遍会被 `E9132`「一次构建至多一个 chip 包」拒）。

## 2 事实与出处

| 事实 | 值 | 出处（URL / ref / SHA-256） |
| --- | --- | --- |
| ESP8266EX 频段 | 802.11 b/g/n（HT20），**2.4 GHz ~ 2.5 GHz** | Espressif *ESP8266EX Datasheet* **v7.1**（2025.11，封面标 NRND）§1.1 与 Table 1-1；URL `https://www.espressif.com/sites/default/files/documentation/0a-esp8266ex_datasheet_en.pdf`；取回 2026-10-18，1244466 B，SHA-256 `3a038e2fd3040ad06d95d41b16afc8292090339e9f8e728ce46a83db439cecf1` |
| ESP8266EX 默认 UART 引脚 | **U0TXD = GPIO1（28 脚封装 pin 26）**、**U0RXD = GPIO3（pin 25）** | 同上，§2 Table 2-1「Pin Definitions」原文：`25 U0RXD I/O UART Rx during flash programming; GPIO3`、`26 U0TXD I/O UART TX during flash programming; GPIO1` |
| ESP8266EX 电流需求 | TX 802.11b CCK 11 Mbps @ +17 dBm **170 mA**（典型）；TX 802.11g 140 mA；TX 802.11n 120 mA；RX 50 ~ 56 mA | 同上，Table 5-3「Power Consumption」；§5.2 注明测量条件 3.0 V、25 ℃、50 % 占空比 |
| ESP8266EX 上电/复位时序 | `t5 CHIP_EN goes high after EXT_RSTB` 0.1 ms（最小） | 同上，Table 5-2 |
| ESP-01S 模组自身（8 脚、3.3V、默认波特率） | **未取得官方文档** | Ai-Thinker 的 ESP-01S 规格书 `https://docs.ai-thinker.com/_media/esp8266/docs/esp-01s_product_specification_en.pdf` 本机取回 **HTTP 403**（146 B 的 HTML），**没有入库、不猜**。模块的 AT 波特率由 §4.1 的**真板实测**确定为 115200（`AT` 有 `OK` 回应） |
| AT 指令集（驱动对齐的版本） | ESP-AT User Guide（ESP8266）**release v2.3.0.0**；`AT` / `AT+RST` / `AT+CWMODE` / `AT+CWJAP`（`+CWJAP:<code>` 1–4）/ `AT+CIPMUX` / `AT+CIPSTART` / `AT+CIPSEND` / `AT+CIPDINFO` / `AT+CIPRECVMODE` / `+IPD` | 包内 `packages/driver/espressif/esp8266ex/SOURCE`（逐条核对过原文）；Basic AT Commands 页 URL `https://docs.espressif.com/projects/esp-at/en/release-v2.3.0.0_esp8266/AT_Command_Set/Basic_AT_Commands.html`，取回 2026-10-18，108145 B，SHA-256 `cc1cd6a5d8108c5f0ff9be8f3070ebfd524b7d34917b46bf0e9a214a0b0f261e`；该页给出 `AT+UART_CUR=115200,8,1,0,3` / `AT+UART_DEF=115200,8,1,0,3` 的**文档示例值**（"出厂默认一定是 115200"这句话该页没写，故不当作文档事实，只当作实测事实） |
| 模块自己的 AT 固件版本 | **未验证**（没读 `AT+GMR`） | 读它要多烧一次固件、从 RAM 里 dump 字符串；本轮把烧写次数留给主线。已在 §6 登记 |
| DHT11 采样间隔 | **≥ 2 s** | 已入库手册：`packages/driver/aosong/dht/vendor/DHT11-Datasheet-2022-12-CN.pdf` 表 2 / §5.1；`DHT11-Product-Manual-EN.pdf` p.3。驱动 `MIN_INTERVAL_US = 2_000_000` |
| DHT11 分辨率/量程/精度 | 湿度 8 位整数 + 8 位小数（0.1 %RH）、温度 8 位整数 + 8 位小数；5–95 %RH / -20–60 ℃；±5 %RH / ±2 ℃ | 同上（英文版 p.2、中文版表 1/表 3）；包内 `README.md` 的两型号对照表 |

## 3 构建与烧写（可复现命令）

```console
# ① 宿主档（`check-packages` 走的也是这条；不需要任何硬件）
zl build examples/dht11-at-wifi/src/main.zl

# ② 真机档。**必须 --release**：-O0 时驱动把 `u8[64]` 按值传给 `put_bytes`，
#    clang 会发 `__aeabi_memcpy`，而裸机运行时只补了 `__aeabi_memclr` ⇒ 链接失败
#    （既有缺陷，见 §6.2）。-O2 会把那次拷贝消掉，未定义符号 0 个。
zl build --release --target thumbv7m-none-eabi examples/dht11-at-wifi/src/main.zl
llvm-nm -u examples/dht11-at-wifi/target/zl-build/thumbv7m-release-src-main/app.elf   # ⇒ 空

# ③ 烧写（`zl flash` 默认用 st-flash；要的是"写+校验"两行）
zl flash examples/dht11-at-wifi/target/zl-build/thumbv7m-release-src-main/app.bin \
  --probe zhul/stlink

# ④ 没有本地串口 ⇒ 用 SWD 把 RAM 读回来（这一条是本示例的"观测面"）
cd examples/dht11-at-wifi          # 从包目录里跑，产物才落在本目录的 target/
zl build --release --target thumbv7m-none-eabi --emit-c /tmp/main.c src/main.zl
st-flash read /tmp/state.bin 0x20000000 0x1c0   # `zl_state` 的地址与大小见 app.sym / llvm-nm
python3 - <<'PY'                                # 字段偏移从 /tmp/main.c 的 struct 里数
raw=open('/tmp/state.bin','rb').read()
print('phase =', raw[33])                       # 9 = ONLINE, 10 = DEAD, 11 = NOCFG
print('trace =', [(raw[402+i], raw[403+i]) for i in range(0,32,2)])
PY
```

`src/at-probe.zl` 与 `src/dht-probe.zl` 是两个**更小的、只验一件事**的入口
（分别验 AT 原始字节、验 DHT11），构建方式相同（换文件名）。

## 4 真板实测（2026-10-18，原始输出）

### 4.1 ①ST-Link ②AT 探活

```console
$ st-info --probe
Found 1 stlink programmers
  version:    V2J28S18
  serial:     01790145504600233638414E
  flash:      65536 (pagesize: 1024)
  sram:       20480
  chipid:     0x410
  dev-type:   STM32F1xx_MD
  voltage:    43 mV
```

> `voltage: 43 mV` 是这颗克隆 ST-Link 的**错读数**（不是板子没电）：`st-flash` 的
> 写+读回校验全部成功，`st-info` 也能读到 chipid `0x410` 与 20 KiB SRAM。

AT 探活的判据**不是"看起来跑了"，而是驱动给出的结论码**。主固件把每一步的
(阶段号, 结论码) 写进 `zl_state.trace`，SWD 读回来：

```text
phase=10   trace=[(1, 0), (5, 0), (6, 11), (6, 10), (6, 11), (6, 10)]   n_join_try=4
atline = b'busy p...\xe7\x90\xa6\xe5\x96\xbb","<PASSWORD>"'
```

读法：

- `(1, 0)` = `PH_PROBE` + `Done` ⇒ **`AT` 回 `OK`**（模块活着、115200 对）；
- `(5, 0)` = `PH_MODE` + `Done` ⇒ **`AT+CWMODE=1` 回 `OK`**；
- `(6, 11)` = `PH_JOIN` + `JoinTimeout`；`(6, 10)` = `PH_JOIN` + `JoinBusy`；
- `atline` 里是模块的**原文**：`busy p...`（ESP-AT 的"还在处理"提示）与
  `WIFI DISCONNECT`（关联上又掉了）—— 这两句只有在模块真的在说话时才可能出现。

于是"AT 只读探活"这一步是**通过**的；卡点在 §6.3。

### 4.2 ③编译 ④烧写 ⑥两次不同读数

```console
$ zl build --release --target thumbv7m-none-eabi src/main.zl
……
已链接 …/app.elf；Flash 镜像 …/app.bin（10756 字节）+ app.hex + app.sym
# ↑ 这是**注入了凭据**的构建；入库的全零 stub 构建是 9912 B（常量为零 ⇒ 被常量折叠）
向量表：@0x08000000 SP=0x20005000 Reset=0x080021ED

$ llvm-nm -u …/app.elf
（0 行 —— 未定义符号 0 个）

$ zl flash …/app.bin --probe zhul/stlink
file …/app.bin md5 checksum: 40366eb2e7dc44a81ea0645d7a2c28d0, stlink checksum: 0x0010e72b
INFO common_flash.c: Attempting to write 10756 (0x2a04) bytes to stm32 address: 134217728 (0x8000000)
……
INFO common_flash.c: Starting verification of write complete
INFO common_flash.c: Flash written and verified! jolly good!
INFO common_legacy.c: NRST is not connected --> using software reset via AIRCR
```

DHT11（`src/dht-probe.zl`，同样是 115200 的 `USART1` 不参与，只读 PB12）：

```text
# 第 1 次读（上电 14 s）
tick=13903ms ok=7  soon=13895 bad=1 rc=4
T=24.0C H=66.7%RH
ring T: [24020, 24020, 24020, 24020, 24020, 24020, 24020, 0]
ring H: [66500, 66500, 66600, 66600, 66700, 66700, 66700, 0]

# 第 2 次读（上电 36 s）
tick=35762ms ok=18 soon=35743 bad=1 rc=4
T=24.0C H=66.7%RH
ring T: [24020, 24020, 24020, 24020, 24020, 24020, 24020, 24020]
ring H: [66700, 66700, 66700, 66700, 66800, 66800, 66800, 66800]
```

- **两次读数不同**：湿度 `66.5 → 66.8 %RH`（同一串ring 内），跨会话更有 `74.4 → 66.3 %RH`、
  温度 `25.1 → 24.0 ℃` 的跨度 ⇒ **不是常量**。
- `ok` 在长、`soon` 远大于 `ok`：1 ms 轮询被驱动的 **≥2 s 采样间隔** 挡掉了
  （`TOO_SOON` 是设计行为，**不当失败**，单独计数）；`bad=1` 是上电后第一帧
  （传感器还没准备好）。
- 读数与真实环境相符（室内 24 ℃ / 66 %RH 量级）。**没有做"用手摸/哈气"的强制变化对照**
  —— 那一步需要人在板子边上；本轮只证明了"读数会随时间变化、且落在合理量程内"。
- ⚠ 这一支能跑通的前提是 §6.1 的绕行（多绑一个 `Gpio.InputPullUp` 让 GPIO 读钩子被装上）。

### 4.3 ⑤Mac 侧

```console
$ python3 tools/at-sink.py --port 5555
at-sink：监听 0.0.0.0:5555（等 ESP-01S 连上来；Ctrl-C 结束）
$ lsof -nP -iTCP:5555 -sTCP:LISTEN
Python 28503 zhouqiyu 3u IPv4 … TCP *:5555 (LISTEN)
$ ipconfig getifaddr en0
192.168.1.100
```

**Mac 端从头到尾没有收到任何一行** —— 因为 §6.3 的 CWJAP 没成功，ESP 从未发起
`AT+CIPSTART`，`n_conn_try = 0`。这里的"没有输出"是**如实记录**，不是没看。

## 5 凭据怎么进去（不进仓库）

```console
# 1) Mac 侧接收端（另开一个终端）
python3 tools/at-sink.py --port 5555

# 2) 把 SSID/密码与 Mac 的 LAN IP 烧进 src/netcfg.zl（值只在环境变量里）
ZL_WIFI_SSID='…' ZL_WIFI_PASS='…' \
ZL_SINK_HOST="$(ipconfig getifaddr en0)" ZL_SINK_PORT=5555 \
  python3 examples/dht11-at-wifi/tools/inject-net.py
#   ⇒ inject-net：已注入（SSID 6 字节 / 密码 10 字节 / 对端 14 字节 / 端口 5555）

# 3) 构建 + 烧写（§3 的 ②③）
# 4) 用完**把 stub 写回去**，别把凭据提交进仓库：
python3 examples/dht11-at-wifi/tools/inject-net.py --restub
```

`inject-net.py` 只打印**长度**，不回显凭据；`src/netcfg.zl` 入库的版本是全零 stub
（`crates/zl/tests/dht11_at_wifi.rs` 有一条断言钉住这点）。SSID/密码**不做转义**
（AT 文档要求含 `,` `"` `\` 时写转义序列；本示例与驱动都不代转义，如实登记）。

## 6 卡点，以及"发现但不在本批写范围"的四条既有缺陷

### 6.1 卡点：`AT+CWJAP` 关联不上 AP（真板，2026-10-18）

实测现象（原文在 §4.1）：

- `AT` ⇒ `OK`、`AT+CWMODE=1` ⇒ `OK`（命令通路没问题）；
- `AT+CWJAP="<SSID>","<PASSWORD>"` ⇒ **没有** `WIFI CONNECTED` / `WIFI GOT IP` / `OK`，
  只有 `busy p...`（还在处理）与 `WIFI DISCONNECT`（关联上又掉），
  4 次重试、每次 45 s 窗口，全部一样。

按可能性排序要查的三件事（都**未在本轮验证**，因为都需要动硬件/环境）：

1. **AP 是不是 2.4 GHz**：ESP8266EX 只支持 2.4 GHz（§2 的出处）。Mac 现在在
   `192.168.1.100`（路由器网段），若 `<SSID>` 是同一台路由器的 **5 GHz** SSID，
   ESP-01S 根本看不见它 —— 这与"扫不到 + 反复 DISCONNECT"完全吻合。
2. **供电**：ESP-01S 关联时峰值 170 mA（Table 5-3，@3.0 V）+ 板上 LDO/瞬态，若 3.3 V
   源给不出 300 mA 以上，会**掉电重启**（表现正是 `WIFI DISCONNECT`）。必须独立 3.3V
   且与板子共地。
3. **SSID/密码本身**：SSID 是中文（UTF-8 6 字节），模块按字节比较，理论上没问题；
   但若 AP 是手机热点且没开、或改过名，也会是"扫不到"。

一个**不依赖猜测**的判据：烧一次只发 `AT+CWLAP` 的固件，把 `atline` 读回来 ——
如果列表里没有 `<SSID>`，就是 1 或 3；如果有却连不上，看 `+CWJAP:<code>`（2 = 密码错）。

### 6.2 缺陷（不在写范围）：真机档 `-O0` 缺 `__aeabi_memcpy`，`esp8266ex` 驱动链不上

`--release` 能过，`--target`（debug，`-O0`）**链接失败**：

```text
rust-lld: error: undefined symbol: __aeabi_memcpy
>>> referenced by main.c
>>>               …/main.c.o:(zl_fn_espressif_esp8266ex__at_tcp_connect)
```

根因：`espressif/esp8266ex` 的 `put_bytes(in b: Buf, n: u16)` 把 `u8[64]` **按值**传，
`-O0` 下 clang 发 `__aeabi_memcpy`；而 `crates/zl-rt/runtime/zl_rt_bare.c` 只补了
`__aeabi_memclr`（memset 家族），**没有 memcpy 家族**。修法是一处 6 行：
在 `zl_rt_bare.c` 里比照 `__aeabi_memclr` 补 `__aeabi_memcpy/4/8`。
`crates/zl-rt` 不在本批写范围 ⇒ **登记，不改**。

### 6.3 缺陷（不在写范围）：`Gpio.OpenDrain` 不装 GPIO 读钩子 ⇒ DHT 驱动在真板上点名停机

`crates/zl-cgen` 的 `emit_main_bare` 只在**存在输入角色外设**时装读钩子
（`zl_spec::pin_role(&p.kind).input`），而 `spec/stdlib.json` 的 `pinRoles` 把
`Gpio.OpenDrain` 记成 `input: false`。于是**只用 `Gpio.OpenDrain` 的程序**
（包括仓库自带的 `examples/dht22-read`）在真板上第一次 `line.is_low()` 就：

```text
zl: panic: gpio 读：没有装引脚下层驱动（芯片包缺 zl_gpio_read_pin）
```

实测形态：`tick` 冻在 `1`（第一拍就停住）、`ok/bad/soon` 全 0。单总线协议本来就要
**读写同一根线**，所以 `Gpio.OpenDrain` 的 `input` 应为 `true`（或 cgen 无条件装钩子）。
`spec/stdlib*` 与 `crates/zl-cgen` 都在禁改清单里 ⇒ 本示例用 §6.1 之外的**一处绕行**：
多绑一个空闲的 `Gpio.InputPullUp`（板级 `btn1` = PA0）把**全局**读钩子装上
（`main.zl` / `dht-probe.zl` 里那行 `periph spare` 就是它，注释里写明了"bug 修好后删掉"）。

### 6.4 缺陷（不在写范围）：`fn main()` 在真机档里**从不被调用**

`zl build --target` 生成的 `zl_main` 只做「初始化 + 任务/中断调度」，`fn main()` 被编成
`static void zl_fn_main(void)` 之后**没有任何调用点**（`--gc-sections` 会把它整段丢掉）：

```console
$ zl build --target thumbv7m-none-eabi --emit-c /tmp/x.c <一个带 fn main 的核>
$ grep -n 'zl_fn_main' /tmp/x.c
79:static void zl_fn_main(void) {      ← 只有定义，没有调用
```

所以本示例**不写 `main()`**：全部逻辑放在 `every 1ms` / `every 1000ms` 里
（`at_probe` 等都是**有界轮询**，可以在周期任务里调用）。

### 6.5 缺陷（不在写范围）：驱动的 CIPSTART/CIPSEND **只支持单连接**

`at_tcp_connect` 发的是 `AT+CIPSTART="TCP","<host>",<port>`、`at_send` 发的是
`AT+CIPSEND=<n>`，都**不带 link ID**；而 `AT+CIPMUX=1` 时文档要求
`AT+CIPSTART=<link ID>,"TCP",…` 与 `AT+CIPSEND=<link ID>,<n>`。所以
`at_set_mux(MUX_MULTI)` + 这两个函数在真板上必然失败。本示例因此用驱动**唯一正确支持**
的 `MUX_SINGLE`（`main.zl` 顶部有说明）。修法是给这两个函数加一个 `link: u8` 参数。

## 7 测试

```console
$ cargo test -p zl --test dht11_at_wifi        # 7 passed（不需要硬件）
$ zl build examples/dht11-at-wifi/src/main.zl  # 宿主档（check-packages 的 B 层）
```

7 条断言钉住：清单三件依赖且不列芯片包、宿主档能编、真机档 release 链接且未定义符号 0、
生成物里 PB12 开漏 / PA9 / 115200 / AT 命令字节 / `MODEL_DHT11` / 读钩子逐条对得上、
入库的 `netcfg.zl` 全零、`tools/at-sink.py` 可运行、**真板用例默认跳过并打印原因**。

## 8 未验证清单（逐条点名，不假装）

1. **Mac 收到 `T=..,H=..` 行**：未达成（卡在 §6.1 的 CWJAP）。
2. **AP 关联成功后的完整链路**（`CIPSTART`/`CIPSEND`/`SEND OK`/Mac 打印）：未验证。
3. **模块自己的 AT 固件版本**（`AT+GMR`）：未读。
4. **强制改变环境的对照**（用手摸/哈气让读数显著变化）：未做（需人在板边）。
5. **`st-info` 的 `voltage: 43 mV`**：与"板子在工作"矛盾，判为克隆工具的读数错误；
   未用万用表核对实际电压。
6. **DHT11 的 2 s 采样间隔在硅上的绝对时序**：只用驱动的 `TOO_SOON` 计数间接证明
   （`soon ≈ tick`），没有逻辑分析仪波形。
