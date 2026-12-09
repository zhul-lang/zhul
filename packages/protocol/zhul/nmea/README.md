# zhul/nmea

NMEA 0183 的**帧层 + 句子层**（`kind = "lib"`）：纯解析、不碰任何硬件，因此**在开发机上
就能完全断言**（不需要模块、天线、串口、时钟）。

- **帧**：`$xxSSS,data*cs<CR><LF>`；`cs` = `$` 与 `*` 之间所有字节的 **XOR**。
- **句子**：`GGA`（时间/经纬度/质量/星数/高度）、`RMC`（日期/有效标志/速度/航向）、
  `GSA`（DOP 与参与解算的卫星）、`GSV`（可见卫星，逐槽取）。
- **talker 无关**：`$GP`（GPS）/`$GN`（组合）/`$BD`（北斗实抓）/`$GB`（u-blox 默认）
  走**同一个解析器** —— 句子格式由**句子标识符**决定，talker 只记在记录里
  （`Gga.talker` 等）。`$GL`/`$GA` 也照解析（归 `TLK_OTHER`，不报错）。
- **未知句子 ⇒ 忽略**（`SK_UNKNOWN`，只计数、不算错），不影响后面的句子。
- **错误全部具名**（`ERR_*` + `Num.code` / 记录里的 `status`），**无堆、定长、无浮点**。

## 怎么用（三段式）

```zl
import "zhul/nmea" as nmea

state Nav = {
  line: nmea.Line = 0      // 句子正文缓冲（96 字节）
  st: nmea.Buf = 0         // 解析器状态仓（64 字节，布局是本包内部约定）
}

fn on_byte(b: u8) {
  nmea.feed(inout state.line, inout state.st, b)
  if nmea.status(inout state.st) == nmea.ST_SENTENCE {
    nmea.ack(inout state.st)                       // 这一帧处理过了
    let n: u16 = nmea.body_len(inout state.st)
    if nmea.sentence_kind(in state.line, n) == nmea.SK_GGA {
      let g: nmea.Gga = nmea.decode_gga(in state.line, n)
      if g.status == nmea.ERR_NONE {
        // g.lat_e7 / g.lon_e7 / g.alt_cm / g.sats / g.utc_cs / g.hdop_c / g.geoid_cm …
      }
    }
  } else if nmea.status(inout state.st) == nmea.ST_ERROR {
    nmea.ack(inout state.st)
    // nmea.error(inout state.st) 是具名错误码（坏校验和/超长/截断/坏十六进制/重同步）
  }
}
```

> 为什么状态是 `u8[64]` 字节仓、而不是 `state Parser = { … }`：语言现状里**包内不能声明
> `state`**（`E2004`）、**记录不能作 `inout` 形参**（`E3001`）、**跨包的记录构造式解析不到**
> （`E2001`）。三条合起来 ⇒ "库定义状态、应用持有它"只能走字节数组。这与 C 里
> `struct ctx` 由调用方分配是同一形态，而且长度在类型里。

## API 一览

| 层 | 函数 | 说明 |
| --- | --- | --- |
| 帧 | `feed(inout line, inout st, b)` | 喂一个字节（四相状态机） |
| 帧 | `feed_bytes(inout line, inout st, in chunk, n)` | 喂一段（内部逐字节，**分片不改结果**） |
| 帧 | `status` / `error` / `body_len` / `frames` / `errors` / `resyncs` / `ack` | 结果、具名错误、计数、确认 |
| 字段 | `field_count` / `field` / `field_empty` | 按逗号切；**超长不截断**（`FIELD_OVER`） |
| 句子 | `talker` / `sentence_id` / `sentence_kind` | `TLK_GN/GP/BD/GB/OTHER`、`SK_GGA/RMC/GSA/GSV/UNKNOWN` |
| 数值 | `dec_u32` / `dec_scaled` / `dec_time` / `dec_date` / `dec_coord` | 都返回 `Num { ok, code, v }` |
| 解句 | `decode_gga` / `decode_rmc` / `decode_gsa` / `decode_gsv` | 语义记录（见下） |
| GSV | `gsv_prn` / `gsv_elv` / `gsv_az` / `gsv_cno` | 逐槽取（记录字段只能是标量，见 SOURCE §六） |

**单位（定点，全整数）**：经纬度 **1e-7 度**（南/西为负）、海拔/大地水准面差距 **1 cm**、
UTC 时刻 **当日 0.01 秒**、地速 **1/100 节**、航向与 DOP **1/100**。
换算与截断规则写在 `dec_coord` / `dec_scaled` 的注释里（短了补零、长了**截断**、不四舍五入）。

## 资源（真机档实测，`thumbv7m-none-eabi` / `st/stm32f103c8t6`）

| 项 | 数字 | 说明 |
| --- | --- | --- |
| 库自身静态 RAM | **0 字节** | `.bss`/`.data` 里没有包的符号；状态全在调用方 |
| 调用方要给的缓冲 | `Line` 96 + `Buf` 64 = **160 字节** | 一个解析器实例 |
| 解码在栈上的临时量 | 一个 `Field`(16) + 记录（Gga ≈ 36） | 逐帧用完即弃 |
| 代码 | 见 `cargo test -p zl --test driver_gps` 的 `gps_runtime_footprint`（debug 档把两个包的可达函数加起来约 12.9 KB；release 档 1.5 KB 级、其余被内联） | `llvm-size` |

## 校验与测试

```console
$ zl pkg check packages/protocol/zhul/nmea
$ zl test packages/protocol/zhul/nmea/src/lib.zl   # 27 个 test 块
$ cargo test -p zl --test driver_gps                   # CI：包 + 示例 + 真机档 ELF + 体积
```

27 条覆盖：**校验和自洽**（u-blox 的 GGA/GSV/GLL 与 ATGM336H 的整段实抓，8 条样本逐条实算）、
帧层五类具名错误（坏校验和 / 超长 / 截断 / 坏十六进制 / 重同步）、`$` 前的垃圾字节被忽略、
**1/3/7 字节分片与整段结果相同**、talker 与句子种类、四个句子的**逐字段**断言、
经纬度两家手册算例（`2236.9453`→`226157550`、`11408.4790`→`1141413167`、
`4717.112671`→`472852112`、任务给的 `3112.3456`→`312057600`）与六类非法输入、
时间/日期越界、缺字段与字段类型错、**未知句子⇒忽略**、u-blox 手册两条勘误。

**样本的校验和都是真算的**：手册里的样本按原文逐字节算；合成样本（只用于非法输入）
在测试里现算 `checksum()` 再补 `*hh`。**只采信自洽的样本** —— u-blox 手册里 GSA/RMC
两个例子的校验和与印刷正文不符（按 2.3 的字段集算的），这两条被当成"必须判坏"的反例。

## 未验证（点名）

- **真模块/真天线**：本包是纯解析，不涉及；"能不能定上位"在 `zhul/gps` 的 README 里说明。
- **NMEA 0183 标准原文**未入库（收费文档）：所有"标准"陈述来自 u-blox / 中科微 / ComNav
  三份**厂商公开手册**的转述与实抓，逐条标了页码，见 SOURCE §五。
- **ATGM336H 的字段表是图片**（取不到文字），所以"北斗句子与 GPS 同构"靠 p.6 的实抓
  输出 + p.7 的 talker 说明 + u-blox 的字段表三处合起来，**没有**从它的字段表读；
  这是本包最弱的一环，SOURCE §五 已写明。
- 只做 `GGA`/`RMC`/`GSA`/`GSV` 四个句子；`GLL`/`VTG`/`GNS`/`ZDA`/`GBS`/`GST` 未做。
- 1e-7 度的**绝对精度**没有外部基准比对（只有两家手册的算例逐位对上）；真机上的
  定位误差远大于 1.1 cm，所以这个刻度不是瓶颈。
