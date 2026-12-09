# zhul/stc-isp —— STC 的 ISP 串口烧写探针

把 `zl build` 产出的 `app.bin` 通过 **STC8H 芯片自带的 ISP 下载协议**写进 STC8H 系列
（本包按 **STC8H8K64U** 接）。**不需要任何 host 工具**：不用 STC-ISP / AiCube-ISP，
也不用 sdcc；帧是我们自己发的，逐字节照 STC8H 手册 §8.2 p.797-798 与 §8.3 p.799-805
（摘录入库在 `vendor/stc8h-isp-8.md`，全本 URL / SHA-256 见 `SOURCE`）。

```console
$ zl probe flash app.bin --probe zhul/stc-isp --port /dev/cu.usbserial-XXXX
$ zl probe erase        --probe zhul/stc-isp --port /dev/cu.usbserial-XXXX
```

先加 `--dry-run`：只打印计划，**连串口都不打开**，硬件不在也能成功。

## 1 接线与进下载模式（**顺序不能反**）

1. 串口 1 缺省 **P3.0 = RxD / P3.1 = TxD**（手册 §18.1 p.1267，`P_SW1.S1_S = 00`）；
   主机 RX 接 **P3.1**、主机 TX 接 **P3.0**、共地。帧格式 **8E1**（8 位数据 + 偶校验，
   手册 §8.3 p.799 的 `SCON = 0xd0;` + `TB8 = P;`）。
2. **先执行 Download**：主机开始跑 `zl probe flash …`，反复发 `7F`；
3. **再给目标芯片上电**（或做一次硬件复位）；
4. 目标回到 `50` 开头的 status 包，主机继续 `01 → 05 → 03 → 22/02`。

手册原文（§8.3 p.799）：「使用本代码对 STC8H系列的单片机进行下载时,必须要执行了 Download
代码之后, 才能给目标芯片上电,否则目标芯片将无法正确下载」；§8.1 p.795 也说 ISP 下载需要
**硬件复位**才能进入下载模式。

> 为什么不是"上电后再按一下"：`7F` 只在目标刚复位/刚上电的那一小段窗口里被 BSL 接受。
> `--help`/错误提示里的进法与引脚**逐字来自芯片包**的 `[boot.stc-isp]`，不会拿别的型号顶。

## 2 支持的能力

| 能力 | 做什么 | 说明 |
| --- | --- | --- |
| `flash` | `7F` 握手 → `01` 设最高波特率 → `05` 准备 → `03` 擦除 → `22` 第一块 / `02` 后续块 | 每块 ≤128 字节代码；写应答必须是 `02 54`（`'T'`） |
| `erase` | `7F` 握手 → `01` → `05` → `03` | `03` 是**整片**用户 Flash（手册 §8.2 p.797） |

**没有** `verify` / `read`：这套 ISP 协议**没有读 Flash 的命令**。所以：

- 不把"写命令返回 `02 54`"说成读回对账；
- 报告里 `readbackChecked = false`、`verifiedOnHardware = false` 如实写；
- 问 `verify` / `read` 就是点名 `E9320`（`missing = stc-isp-readback`），不静默换动作。

**没有** `halt/run/step/regs/bp/debug/write`：ISP 下载协议没有调试通道。

## 3 `--dry-run` 的报告形状（节选）

```json
{
  "ok": true,
  "result": {
    "dryRun": true,
    "protocol": "stc-isp",
    "frame": "8E1",
    "port": "/dev/cu.usbserial-XXXX",
    "handshakeBaud": 2400,
    "baud": 115200,
    "reload": "0xFFCC",
    "pageSize": 128,
    "addr": "0x00000000",
    "bytes": 186,
    "chunks": 2,
    "flashLen": 65536,
    "plan": "8E1 /dev/cu.usbserial-XXXX：握手 2400 → 下载 115200（重装 0xFFCC，FUSER=24000000 Hz）→ 7F 握手 → 01 设波特率 → 05 准备 → 03 擦除 → 22 写第 1 块 → 02 写后续 1 块（每块 ≤128 B，共 186 B） @0x00000000；芯片 stc/stc8h8k64u（Flash 65536 B）；进法：…"
  }
}
```

这些数字**全部来自芯片包**：`page_size` / `handshake_baud` / `baud` / `isp_clock_hz` /
`serial_tx` / `serial_rx` / `activation` 在
`packages/chip/stc/stc8h8k64u/chip.toml` 的 `[boot.stc-isp]`，本包一条也不写死。

## 4 逐帧字节账

报告里 `result.frames` 是**线上每一个数据包**的摘要（长包显式截断并写总字节数），
`rawRequest` / `rawResponse` 是整段十六进制。包络：

```text
46 B9 6A 00 0B 05 00 00 5A A5 01 79 16      # 05 准备（len = 5+6 = 0x000B；校验 = 0x0179）
```

- 起始 `46 B9`；方向 `6A`（主机）/`68`（芯片）；`len` = data 长度 + 6（u16 大端）；
- 校验和 = `方向 + len_hi + len_lo + Σdata`（u16 回绕，大端）；
- 结束 `16`。

固定向量与逐字节断言在 `crates/zl-stc-isp/src/lib.rs` 的单元测试里（10 条，含完整会话）。

## 5 边界（如实写）

- **没有真板**：本机没有 STC8H8K64U 板、没有 USB-TTL 冷启动开关 ⇒ 本 README 的命令
  **没有在真机上跑过**；报告 `verifiedOnHardware = false`。
- **没有逐字节真机抓包**：所有断言都是"按手册手算的固定向量 + 脚本化夹具"。
- **第二实现的两处差异**（stcgal）：BSL ≥ 7.2 的 `07` 收尾包、每块补齐到 128 字节 ——
  手册参考代码都没写，本后端按手册**不跟**，报告 `finishPacket = false`、`padded = 0`。
  见 `SOURCE` §3。
