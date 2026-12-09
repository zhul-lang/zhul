# espressif/esp8266ex

ESP8266EX WiFi 模块的 **AT 指令驱动**（`kind = driver`）：初始化/复位、连 AP、TCP 连接、
发送、（主动/被动两种）接收，含 `+IPD` 帧解析。

- 协议事实**逐条来自官方文档**（见同目录 [`SOURCE`](SOURCE)：ESP-AT User Guide 的
  Basic / Wi-Fi / TCP-IP AT Commands 与 TCP/IP AT Examples，另用 4A-ESP8266 AT
  Instruction Set v0.30 交叉核对 `+IPD` 与 `CIPSEND` 的形状）。**没有凭记忆写的命令格式**。
- 外设走本仓库已有的**句柄形参**机制：每个函数收一个 `Uart` 句柄（见
  `crates/zl/tests/handle_param.rs`），本包不声明 `periph`、不依赖任何芯片/板级包。
- **无堆、定长缓冲**：缓冲由调用方给（`Buf = u8[64]`、`LineBuf = u8[96]`）。
- **不静默**：失败 / 超时 / 形状非法都是联合类型里的显式变体；`+IPD` 头解析不出来
  报 `BadFrame`，绝不"猜一个长度"继续读（那会把流读歪）。

## 怎么用

```zl
import "zhul/bluepill" as board
import "espressif/esp8266ex" as esp

periph console: Uart(baud = 115_200) on board.usart1   // ESP-WROOM-02 默认 UART：TX=GPIO1 / RX=GPIO3

state S = {
  ssid: u8[64] = 0       // 必须与 esp.Buf 同长（数组形参按长度做类型检查）
  pwd:  u8[64] = 0
  host: u8[64] = 0
  line: esp.LineBuf = 0
  payload: esp.Buf = 0
}

fn bring_up() {
  let t0: u32 = now()
  match esp.at_probe(console, inout state.line, t0, 1000u32, 512u16) {
    Done(n) => {
      // 设 Station + 连 AP：`+CWJAP:<code>` 的错误码会作为 Rejected(code) 交回来
      match esp.at_set_mode(console, esp.MODE_STATION, inout state.line, t0, 1000u32, 512u16) {
        Done(n) => {}
        Failed => {}
        Busy => {}
        Timeout => {}
        TooLong => {}
      }
      match esp.at_join_ap(console, state.ssid, 2u16, state.pwd, 2u16, inout state.line, t0, 20000u32, 4096u16) {
        Joined(n) => {}
        Rejected(code) => {}
        JoinFailed => {}
        JoinBusy => {}
        JoinTimeout => {}
        JoinTooLong => {}
      }
    }
    Failed => {}
    Busy => {}
    Timeout => {}
    TooLong => {}
  }
}

// 收：主动模式（默认）用 read_ipd —— `+IPD,<len>:` 是**长度前缀**的，不是按行结束的
every 100ms {
  let t0: u32 = now()
  match esp.read_ipd(console, inout state.line, inout state.payload, esp.MUX_SINGLE, esp.DINFO_OFF, t0, 20u32, 512u16) {
    Frame(n) => {}      // payload[0..n] 是这一帧的数据
    Oversize(n) => {}   // 帧比 64 字节大：已按长度读干净并丢弃（流没失步）
    IpdLine(n) => {}    // 这轮拿到的是一行（OK/CLOSED/通知…）
    IpdClosed => {}
    IpdFailed => {}
    IpdBusy => {}
    BadFrame => {}      // 头形状非法（无法知道长度 ⇒ 流会失步，需重新同步）
    IpdTimeout => {}    // 本次没有数据
  }
}
```

发一包：`at_send(console, data, n, inout line, t0, timeout_ms, budget)`
（内部走 `AT+CIPSEND=<n>` → 等 `>` → 发 n 字节 → 等 `SEND OK`）。

## 等待的语义（重要）

所有等待都是**有界轮询**，不是占挂钟的阻塞：

| 参数 | 含义 |
| --- | --- |
| `budget` | 最多尝试读取的次数（命中一个字节算一次、读到 `Empty` 也算一次）。它给循环**静态上界**，所以本包函数可以**直接在 `every` 任务里调用**（不会触发 E9207 的无界循环检查） |
| `t0` / `timeout_ms` | `now() -% t0 >= timeout_ms` **且当前没有字节**时判 `Timeout`。期限语义与 `us_since` 同款（回绕安全）；调用方负责"多久算超时" |
| 返回 `Timeout` | 期限到点**或**预算用尽；**不等于**挂钟阻塞超时 |

周期任务里的用法：给一个小的 `budget` + `timeout_ms = 0`，每拍轮询一次，没数据立刻返回
（`examples/esp8266-at` 的 `net_poll()` 就是这样）。

## 明确的能力边界（未验证 / 未做，逐条点名）

1. **真机未验证**：没有 ESP8266 模块、没有 AP。**全部断言都在宿主档**用脚本化回包
   （`FakeUart(rx = [...])`）完成：字节级的收/发对账与协议结论。真机上的握手、
   波特率误差、模块固件版本差异、掉电重启**未验证**。
2. **驱动是无状态的协议层**：一次 `read_ipd` 必须把一个帧**读完**（预算与期限要留够）——
   半途返回会丢同步（`Timeout` 时已经读掉的字节无法退回）。要"边到边收"的增量收帧，
   调用方得自己持有状态机；本包不假装有。
3. **被动模式（`AT+CIPRECVMODE=1`）的 `AT+CIPRECVDATA` 响应是按行读的**（文档没规定
   载荷里的 CR/LF 转义）⇒ 载荷里出现 CR/LF 会截断，且受 `LineBuf`（96 字节）限制。
   二进制/大块数据请用**主动模式**的 `read_ipd`（长度前缀，没有这个限制）。
4. **`AT+CIPDINFO=1` + IPv6 远端**：`+IPD` 头里的 IPv6 地址含 `:`，与"头结束"的 `:`
   在文本上有歧义 ⇒ 判成 `BadFrame`（点名，不猜长度）。要收 IPv6 远端数据请保持
   `AT+CIPDINFO=0`（默认）。
5. **SSID/密码不做转义**：文档要求含 `,` `"` `\` 时写转义序列，本包不代转义（如实登记）。
6. 没封装的命令走 `at_custom(console, cmd_buf, len, ...)`（`AT+GMR` / `AT+CIFSR` 之类）。
   语言今天**没有运行期字符串**，命令要逐字节摆进缓冲。

## 校验与测试

```console
$ zl pkg check packages/driver/espressif/esp8266ex        # 结构合规（包门禁里也跑）
$ zl test   packages/driver/espressif/esp8266ex/src/lib.zl # 10 个纯解析测试
$ zl test   examples/esp8266-at/src/main.zl                # 16 个脚本化回包测试（逐字节对账）
$ cargo test -p zl --test esp8266_at                       # 上面两层 + 注入边界，进发布门禁
```

`examples/esp8266-at` 里有可核对的数字：发送字节数（`console.bytes()`）、写入次数
（`frames()`）、**已交付的接收字节数**（`served()`）、每帧载荷的逐字节内容、以及
`+IPD`/`ERROR`/`busy`/`CLOSED`/超时/超长各自的结论。
