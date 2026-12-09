//! **宿主真跑传感器驱动**：DS18B20（1-Wire）与 DHT11 的驱动接 `FakeGpio` 假器件 ——
//! 证明"用 ZL 写的传感器驱动能在开发机上真跑"（不是 `zl check` 能过，而是 `zl test`
//! 在宿主档**执行**驱动代码、逐值断言）。
//!
//! 四条硬规矩（本文件逐条验收）：
//!
//! 1. **真跑**：每条 e2e 都调 `zl test`（宿主档，`zl_rt_host.c` 的假微秒时钟 + 假 1-Wire
//!    从机/假波形），断言**逐值**（85.0℃ = 85000 毫℃、53 %RH = 53000 毫 %RH、校验和、
//!    存在脉冲宽度、复位低电平 480µs…），并断言退出码与 stdout 的用例名；
//! 2. **不假绿**：失败路径（无存在脉冲 / CRC 错 / 坏校验和 / 无响应）各有断言，
//!    驱动必须返回**具名错误**且不把"全 0 数据"当成功；
//! 3. **两层驱动都测**：① `crates/zl/tests/` 里**内联**的最小驱动（用户自己写驱动时的形状）；
//!    ② **仓库里真实发布的驱动包**（`maxim/ds18b20`、`aosong/dht`）从一个应用里 import 出来、
//!    接假器件真读 —— 这一层以前只有"包内 `zl test`"，没有"应用 + 假器件"的 e2e；
//! 4. **假器件能力有边界记录**：`FakeGpio.onewire(bits)` 的位脚本上限是 **128 位**
//!    （`crates/zl-rt/runtime/zl_rt_host.c` 的 `ZL_FAKE_1W_MAX_BITS`；2026-10-30 从 64 提到
//!    128 —— 64 位装不下 DS18B20 读 9 字节暂存器的 72 位）。129 位必须**点名停机**，
//!    本文件有专门的边界 e2e 钉住它（不许静默截断）。
//!
//! ## 协议事实与**来源等级**（仓库内**有**器件手册原件，不是"按公开协议构造"）
//!
//! * **DS18B20** —— 出处：`packages/driver/maxim/ds18b20/SOURCE`，原件是包内
//!   `vendor/DS18B20.pdf` = **Maxim 19-7487; Rev 6; 7/19**（包 SOURCE 第一节逐条登记）：
//!   - 位时序窗口（AC Electrical Characteristics **p.4**）：tRSTL ≥480µs、tPDHIGH 15–60µs、
//!     tPDLOW 60–240µs、tSLOT 60–120µs、tREC ≥1µs、tLOW0 60–120µs、tLOW1 1–15µs、tRDV ≤15µs；
//!   - ROM 命令（**Table 3 p.13-14** + ROM Commands p.10-12）：Skip ROM `0xCC`、
//!     Convert T `0x44`、Read Scratchpad `0xBE`；
//!   - 暂存器布局（§「Memory」**p.5-6**）：byte0 温度 LSB、byte1 MSB、byte2 TH、byte3 TL、
//!     byte4 配置、byte5–7 保留、**byte8 = CRC**；
//!   - 温度格式（**Figure 4 p.6**）：16 位二进制补码、分辨率 **1/16 ℃**；
//!     **Table 1 p.6**：+85 = `0550h`（上电默认）、−10.125 = `FF5Eh`；
//!   - CRC8（§「CRC Generation」**p.9**）：多项式 X^8+X^5+X^4+1、**LSB first**、初值 0；
//!     校验通过时把 CRC 也移进去，寄存器应为 0。
//! * **DHT11** —— 出处：`packages/driver/aosong/dht/SOURCE`，**四份入库原件**（DHT11 英文
//!   Product Manual 9 页、DHT11 中文 2022-12 说明书、AM2302 中文、DHT22/AM2302 英文，
//!   包 SOURCE 逐份登记 SHA-256）：
//!   - 起始低电平 ≥18ms（DHT11 英文版 p.5 / 中文版表 7 Tbe 18–30ms）；
//!   - 响应 = 80µs 低 + 80µs 高（两份手册；中文版还给了 78–88 / 80–92µs 的窗口）；
//!   - 每位 = 50µs 低 + 高电平 **26–28µs = 0 / 70µs = 1**（DHT11 英文版 p.7、
//!     DHT22 英文版 p.8–9、中文版 TH0/TH1）；判 0/1 用"**上升沿后 40µs 采样**"
//!     （落在两侧区间 28 与 68 之间，见包 `BIT_SAMPLE_US` 的说明）；
//!   - 校验和 = 前 4 字节之和的末 8 位 == 第 5 字节（两份手册同一句）。
//!
//! 本文件里的假器件脚本**由 Rust 侧按上面这些协议事实逐位/逐段构造**（与包内 `build_wave`
//! 同构）：1-Wire 位脚本 = 每个字节 **LSB first** 展开；DHT11 波形 = 高 20µs → 低 80 →
//! 高 80 → 40 ×（低 50 + 高 26/70）→ 低 50。**没有一处是"看起来像"的经验值。**
//!
//! **未验证 ✗**：真器件 / 真板 —— 本机没有 DS18B20、没有 DHT11、没有逻辑分析仪；这里证明的
//! 是"驱动逻辑 + 假器件脚本 + 宿主假时钟对得上协议"，**不证明**接上真器件就能读
//! （上拉电阻、边沿、器件实际脉宽分布、寄生供电都没测）。

use std::path::{Path, PathBuf};
use std::process::Command;

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("workspace root")
        .to_path_buf()
}

fn zl() -> &'static str {
    env!("CARGO_BIN_EXE_zl")
}

/// 在临时工程里跑 `zl <args>`，返回（成功与否, stdout+stderr）。
fn run(dir: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(zl())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("运行 zl");
    (
        out.status.success(),
        format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    )
}

/// 建一个临时工程（`tag` 只由本文件的用例名决定，互不覆盖）。
fn project(tag: &str, deps: &[(&str, PathBuf)], main: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/fake-sensor-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("src")).expect("建工程目录");
    let mut toml = String::from(
        "[package]\nname = \"acme/fake-sensor\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
         description = \"宿主真跑传感器驱动\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\n\
         [dependencies]\n",
    );
    for (name, path) in deps {
        toml.push_str(&format!(
            "\"{name}\" = {{ path = \"{}\" }}\n",
            path.display()
        ));
    }
    std::fs::write(dir.join("zl.toml"), toml).expect("写 zl.toml");
    std::fs::write(dir.join("src/main.zl"), main).expect("写 main.zl");
    dir
}

fn chip(name: &str) -> PathBuf {
    workspace_root().join("packages/chip/st").join(name)
}

fn driver(pkg: &str) -> PathBuf {
    workspace_root().join("packages/driver").join(pkg)
}

// ───────────────────────── 假器件脚本（按协议事实逐位/逐段构造） ─────────────────────────

/// DS18B20 的 **CRC8**（Maxim 19-7487 §「CRC Generation」p.9：多项式 X^8+X^5+X^4+1、
/// LSB first、初值 0）。这是 Rust 侧的**独立实现**，用来构造"合法 CRC"的暂存器；
/// ZL 驱动里有它自己的逐位实现（两份独立实现互相印证，不是同一份代码抄两遍）。
fn ds18b20_crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0x8C
            } else {
                crc >> 1
            };
        }
    }
    crc
}

/// 按器件手册构造 9 字节暂存器（温度 LSB/MSB + TH/TL/config + 保留 3 字节 + CRC）。
///
/// 温度是 16 位补码、单位 1/16 ℃（Figure 4 p.6）；TH/TL/config/保留 取
/// `packages/driver/maxim/ds18b20/src/lib.zl` 测试里那组寄存器值（0x4B/0x46/0x7F/0xFF/0x0C/0x10）。
fn ds18b20_scratchpad(temp_raw: i16) -> [u8; 9] {
    let u = temp_raw as u16;
    let mut sp = [
        (u & 0xFF) as u8,
        (u >> 8) as u8,
        0x4B,
        0x46,
        0x7F,
        0xFF,
        0x0C,
        0x10,
        0,
    ];
    sp[8] = ds18b20_crc8(&sp[..8]);
    sp
}

/// 1-Wire 位脚本：**每个字节 LSB first**（1-Wire 先发最低位；读时隙按这个顺序回放）。
fn onewire_bits(bytes: &[u8]) -> String {
    let mut out: Vec<String> = Vec::with_capacity(bytes.len() * 8);
    for b in bytes {
        for i in 0..8 {
            out.push(format!("{}u8", (b >> i) & 1));
        }
    }
    out.join(", ")
}

/// DHT11 一帧（5 字节：湿度整/小、温度整/小、校验和）→ **84 段电平脚本**。
///
/// 电平从**高**开始逐段交替：高 20µs → 低 80（响应低）→ 高 80（响应高）→
/// 40 ×（低 50 + 高 26/70）→ 低 50（末位之后的低电平）。
/// 判据与出处见文件头（DHT11 英文版 p.5/p.7、中文版表 7）。
fn dht11_wave(frame: &[u8; 5]) -> String {
    let mut durs: Vec<u16> = vec![20, 80, 80];
    for &byte in frame {
        for i in (0..8).rev() {
            // DHT 的 40 位是**高位先出**（MSB first），与 1-Wire 的 LSB first 相反。
            durs.push(50); // 每位起始的 50µs 低电平
            durs.push(if (byte >> i) & 1 != 0 { 70 } else { 26 });
        }
    }
    durs.push(50);
    assert_eq!(
        durs.len(),
        84,
        "DHT11 一帧应是 84 段（3 段响应 + 40×2 位 + 1 段收尾）"
    );
    durs.iter()
        .map(|d| format!("{d}u16"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn zl_u8_array(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|b| format!("0x{b:02X}u8"))
        .collect::<Vec<_>>()
        .join(", ")
}

// ───────────────────────── ① 内联 1-Wire 驱动（DS18B20） ─────────────────────────
//
// 这就是"用户自己写一个 1-Wire 驱动"的形状：复位/存在检测/位/字节/CRC/温度解码全在
// 应用源码里（`zl test` 才需要假器件；真机档同一份代码走芯片包的 GPIO）。
// 占位符 `__BITS_*__` 由 Rust 侧按协议事实生成（见上面的构造函数）。
const DS18B20_INLINE: &str = r#"// 极简 1-Wire 驱动（DS18B20）：协议事实见包内 vendor/DS18B20.pdf（Maxim 19-7487 Rev 6）
// 的 AC 表 p.4 与功能命令 Table 3 p.13-14；本文件只做"读一次温度"这一条最小路径。
import "st/stm32f103c8t6" as chip

// 1-Wire 的电气形态：一条线 + 外部上拉 ⇒ **开漏**（写 1 = 释放，读回看从机是否拉低）。
periph line: Gpio.OpenDrain on chip.pc13

const T_RSTL_US: u32 = 480u32
const T_PDHIGH_MAX_US: u16 = 60u16
const T_PDLOW_MAX_US: u16 = 240u16
const T_REC_US: u32 = 1u32

const DS_OK: u8 = 0u8
const DS_NO_DEVICE: u8 = 1u8
const DS_BAD_CRC: u8 = 2u8

type Presence = { seen: bool
                  high_us: u16
                  low_us: u16 }

/// 复位 + 存在脉冲（Initialization p.11 + AC 表 p.4）。
/// 返回**实测**的 tPDHIGH / tPDLOW 两个宽度（只回 bool 就把"宽度对不对"丢掉了）。
fn ow_reset(line: Gpio.OpenDrain) -> Presence {
  line.low()
  busy_wait_us(T_RSTL_US)
  line.high()
  let seen: bool = false
  let high_us: u16 = 0u16
  for i in 0u16..T_PDHIGH_MAX_US {
    if line.is_low() {
      seen = true
      break
    }
    busy_wait_us(1u32)
    high_us = high_us + 1u16
  }
  if not seen {
    Presence(seen = false, high_us = high_us, low_us = 0u16)
  } else {
    let low_us: u16 = 0u16
    for i in 0u16..T_PDLOW_MAX_US {
      if line.is_high() {
        break
      }
      busy_wait_us(1u32)
      low_us = low_us + 1u16
    }
    busy_wait_us(T_REC_US)
    Presence(seen = true, high_us = high_us, low_us = low_us)
  }
}

/// 写一位（Write Time Slots p.14）：写 1 低 2µs（tLOW1 1–15）、写 0 低 60µs（tLOW0 60–120）。
fn ow_write_bit(line: Gpio.OpenDrain, b: bool) {
  line.low()
  if b {
    busy_wait_us(2u32)
    line.high()
    busy_wait_us(58u32)
  } else {
    busy_wait_us(60u32)
    line.high()
    busy_wait_us(10u32)
  }
}

/// 读一位（Read Time Slots p.14）：拉低 2µs → 释放 → **12µs 处采样**（tRDV ≤15µs）→ 补足时隙。
fn ow_read_bit(line: Gpio.OpenDrain) -> bool {
  line.low()
  busy_wait_us(2u32)
  line.high()
  busy_wait_us(10u32)
  let v = line.is_high()
  busy_wait_us(48u32)
  v
}

fn ow_write_byte(line: Gpio.OpenDrain, b: u8) {
  let i: u8 = 0u8
  while i < 8u8 {
    ow_write_bit(line, ((b >> i) and 0x01u8) != 0u8)
    i = i + 1u8
  }
}

/// 读一字节：**LSB first**（1-Wire 先读到最低位）。
fn ow_read_byte(line: Gpio.OpenDrain) -> u8 {
  let v: u8 = 0u8
  let i: u8 = 0u8
  while i < 8u8 {
    if ow_read_bit(line) {
      v = v or (1u8 << i)
    } else {
    }
    i = i + 1u8
  }
  v
}

fn ow_crc8_step(crc: u8, b: u8) -> u8 {
  let c: u8 = crc xor b
  let i: u8 = 0u8
  while i < 8u8 {
    if (c and 0x01u8) != 0u8 {
      c = (c >> 1) xor 0x8Cu8
    } else {
      c = c >> 1
    }
    i = i + 1u8
  }
  c
}

/// 暂存器 9 字节的 CRC 是否通过：把 CRC 也移进去，寄存器应为 0（p.9）。
fn ow_scratch_crc_ok(in sp: u8[9]) -> bool {
  let crc: u8 = 0u8
  let i: u8 = 0u8
  while i < 9u8 {
    crc = ow_crc8_step(crc, sp[i])
    i = i + 1u8
  }
  crc == 0u8
}

/// 暂存器原始温度（16 位补码，单位 1/16 ℃，Figure 4 p.6）。
fn ow_raw_temp(in sp: u8[9]) -> i16 {
  let u: u16 = ((sp[1] as u16) << 8) or (sp[0] as u16)
  if u >= 0x8000u16 {
    ((u as i32) - 65536) as i16
  } else {
    u as i16
  }
}

fn ow_milli_c(raw: i16) -> i32 {
  ((raw as i32) * 1000) / 16
}

/// 一次完整读：Skip ROM → Convert T → 等 750ms（12 位上限，Table 2 p.9）→
/// Skip ROM → Read Scratchpad → 9 字节 → CRC。返回具名状态（失败不把数据当成功）。
fn ds_read_scratch(inout sp: u8[9]) -> u8 {
  let st: u8 = DS_NO_DEVICE
  let p = ow_reset(line)
  if p.seen {
    ow_write_byte(line, 0xCCu8)
    ow_write_byte(line, 0x44u8)
    busy_wait_us(750_000u32)
    let p2 = ow_reset(line)
    if p2.seen {
      ow_write_byte(line, 0xCCu8)
      ow_write_byte(line, 0xBEu8)
      let i: u8 = 0u8
      while i < 9u8 {
        sp[i] = ow_read_byte(line)
        i = i + 1u8
      }
      if ow_scratch_crc_ok(sp) {
        st = DS_OK
      } else {
        st = DS_BAD_CRC
      }
    } else {
    }
  } else {
  }
  st
}

fn main() {
}

test "存在脉冲：实测 30/120µs（手册窗口 tPDHIGH 15–60 / tPDLOW 60–240，AC 表 p.4）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  let p = ow_reset(line)
  assert p.seen == true
  assert p.high_us == 30u16
  assert p.low_us == 120u16
  // 复位低电平 tRSTL = 480µs 是第一次等待（逐微秒迹，不是"看起来对"）
  assert fake_wait_us(0u32) == 480u32
  // 480（tRSTL）+ 30（tPDHIGH）+ 120（tPDLOW）+ 1（tREC）
  assert fake_waited_us() == 631u32
}

test "DS18B20 +85.0°C：0xCC/0x44 + 等转换 + 0xCC/0xBE 读 9 字节（含 CRC）= 85000 毫℃" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.onewire([__BITS_85__])
  let sp: u8[9] = [__SP_ZERO__]
  let st = ds_read_scratch(inout sp)
  assert st == DS_OK
  // 0x0550 = +85.0℃（Table 1 p.6 的上电默认值）
  assert sp[0] == 0x50u8
  assert sp[1] == 0x05u8
  assert ow_scratch_crc_ok(sp) == true
  assert ow_raw_temp(sp) == 1360
  assert ow_milli_c(ow_raw_temp(sp)) == 85000
}

test "DS18B20 −10.125°C：16 位补码 0xFF5E ⇒ -10125 毫℃（Table 1 p.6）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.onewire([__BITS_NEG__])
  let sp: u8[9] = [__SP_ZERO__]
  let st = ds_read_scratch(inout sp)
  assert st == DS_OK
  assert sp[0] == 0x5Eu8
  assert sp[1] == 0xFFu8
  assert ow_raw_temp(sp) == -162
  assert ow_milli_c(ow_raw_temp(sp)) == -10125
}

test "无存在脉冲 ⇒ 驱动报「无器件」（不把全 0 数据当 0°C 的假成功）" {
  bind line = FakeGpio()
  fake_clock_reset()
  // 不装 onewire_presence / onewire ⇒ 线上没有从机
  let sp: u8[9] = [__SP_ZERO__]
  let st = ds_read_scratch(inout sp)
  assert st == DS_NO_DEVICE
  assert sp[0] == 0u8
  assert sp[1] == 0u8
}

test "CRC 错（第 9 字节改一位）⇒ 驱动报 BAD_CRC，不静默成功" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.onewire([__BITS_BAD__])
  let sp: u8[9] = [__SP_ZERO__]
  let st = ds_read_scratch(inout sp)
  assert st == DS_BAD_CRC
  // 前 8 字节数据没错（0x50/0x05 就是 85℃），但 CRC 位坏了 ⇒ 数据不可信
  assert sp[0] == 0x50u8
  assert ow_scratch_crc_ok(sp) == false
}
"#;

// ───────────────────────── ② 内联 DHT11 驱动（假波形回放 40 位） ─────────────────────────
const DHT11_INLINE: &str = r#"// 极简 DHT11 驱动：协议事实见包 packages/driver/aosong/dht/SOURCE（四份入库手册）：
// 起始低 ≥18ms、响应 80µs 低 + 80µs 高、每位 50µs 低 + 高 26–28µs=0 / 70µs=1、
// 上升沿后 40µs 采样、校验和 = 前 4 字节之和。
import "st/stm32f103c8t6" as chip

// DHT 的 DATA 是**一条双向线**：主机拉低起始、释放后读 ⇒ 开漏 + 外部上拉。
periph line: Gpio.OpenDrain on chip.pc13

const DHT_OK: u8 = 0u8
const DHT_NO_RESPONSE: u8 = 1u8
const DHT_TIMEOUT: u8 = 2u8
const DHT_BAD_CHECKSUM: u8 = 3u8

const START_LOW_US: u32 = 18_000u32
const RESP_WAIT_US: u16 = 200u16
const RESP_EDGE_MAX_US: u16 = 150u16
const RESP_MIN_US: u32 = 70u32
const RESP_MAX_US: u32 = 100u32
const BIT_SAMPLE_US: u32 = 40u32
const BIT_LOW_MAX_US: u16 = 80u16
const BIT_HIGH_MAX_US: u16 = 100u16

fn wait_high(line: Gpio.OpenDrain, limit: u16) -> bool {
  let seen: bool = false
  let i: u16 = 0u16
  while i < limit {
    if line.is_high() {
      seen = true
      break
    }
    busy_wait_us(1u32)
    i = i + 1u16
  }
  seen
}

fn wait_low(line: Gpio.OpenDrain, limit: u16) -> bool {
  let seen: bool = false
  let i: u16 = 0u16
  while i < limit {
    if line.is_low() {
      seen = true
      break
    }
    busy_wait_us(1u32)
    i = i + 1u16
  }
  seen
}

/// 读一帧 DHT11：起始 → 响应（80+80，窗口 70–100µs）→ 40 位（高位先出）→ 校验和。
/// 成功才写 out（毫 %RH / 毫 ℃）；任何失败**不写 out**。
fn dht11_read(line: Gpio.OpenDrain, inout out: i32[2]) -> u8 {
  let st: u8 = DHT_OK
  line.low()
  busy_wait_us(START_LOW_US)
  line.high()
  if not wait_low(line, RESP_WAIT_US) {
    st = DHT_NO_RESPONSE
  } else {
    let t_low = us_now()
    if not wait_high(line, RESP_EDGE_MAX_US) {
      st = DHT_TIMEOUT
    } else {
      let low_us: u32 = us_since(t_low)
      let t_high = us_now()
      if not wait_low(line, RESP_EDGE_MAX_US) {
        st = DHT_TIMEOUT
      } else {
        let high_us: u32 = us_since(t_high)
        if low_us < RESP_MIN_US or low_us > RESP_MAX_US or high_us < RESP_MIN_US or high_us > RESP_MAX_US {
          st = DHT_NO_RESPONSE
        } else {
          let bits: u8[40] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                              0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                              0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8,
                              0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8]
          let i: u8 = 0u8
          while i < 40u8 {
            // 每位：先等低电平结束（上升沿），然后在上沿后 40µs 采样
            if not wait_high(line, BIT_LOW_MAX_US) {
              st = DHT_TIMEOUT
              break
            }
            busy_wait_us(BIT_SAMPLE_US)
            if line.is_high() {
              bits[i] = 1u8
            } else {
              bits[i] = 0u8
            }
            if i < 39u8 {
              if not wait_low(line, BIT_HIGH_MAX_US) {
                st = DHT_TIMEOUT
                break
              }
            }
            i = i + 1u8
          }
          if st == DHT_OK {
            // 40 位（高位先出）→ 5 字节
            let raw: u8[5] = [0u8, 0u8, 0u8, 0u8, 0u8]
            let k: u8 = 0u8
            while k < 40u8 {
              if bits[k] != 0u8 {
                let byte: u8 = k / 8u8
                let sh: u8 = 7u8 - (k % 8u8)
                raw[byte] = raw[byte] or (1u8 << sh)
              } else {
              }
              k = k + 1u8
            }
            let sum: u8 = raw[0] +% raw[1] +% raw[2] +% raw[3]
            if sum != raw[4] {
              st = DHT_BAD_CHECKSUM
            } else {
              // DHT11 布局：湿度整/小（0.1 %RH）、温度整/小（0.01 ℃）
              out[0] = (raw[0] as i32) * 1000 + (raw[1] as i32) * 100
              out[1] = (raw[2] as i32) * 1000
            }
          } else {
          }
        }
      }
    }
  }
  st
}

fn main() {
}

test "DHT11 40 位帧：53 %RH / 24℃ / 校验和 0x4D ⇒ OK（53000 毫%RH / 24000 毫℃）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_wave([__WAVE_OK__])
  let out: i32[2] = [-1i32, -1i32]
  let rc = dht11_read(line, inout out)
  assert rc == DHT_OK
  assert out[0] == 53000i32
  assert out[1] == 24000i32
  // 起始低电平 18000µs 是第一次等待（DHT11 英文版 p.5 / 中文版表 7）
  assert fake_wait_us(0u32) == 18_000u32
}

test "DHT11 坏校验和（第 5 字节 0x4D→0x4C）⇒ BAD_CHECKSUM，out 不被改写" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_wave([__WAVE_BAD__])
  let out: i32[2] = [-1i32, -1i32]
  let rc = dht11_read(line, inout out)
  assert rc == DHT_BAD_CHECKSUM
  assert out[0] == -1i32
  assert out[1] == -1i32
}

test "DHT11 无响应（没装波形）⇒ NO_RESPONSE，out 不被改写" {
  bind line = FakeGpio()
  fake_clock_reset()
  let out: i32[2] = [-1i32, -1i32]
  let rc = dht11_read(line, inout out)
  assert rc == DHT_NO_RESPONSE
  assert out[0] == -1i32
  assert out[1] == -1i32
  // 18000（起始）+ 200（等响应的窗口）
  assert fake_waited_us() == 18_200u32
}
"#;

// ───────────────────────── ③ 真实发布的驱动包 + 假器件 ─────────────────────────
const REAL_PACKAGES: &str = r#"// 应用 import **仓库里真实发布的驱动包**，接 FakeGpio 假器件真读 ——
// 这一层证明"包 + 应用 + 假器件"整条链在宿主上跑得通（包内测试只证明包自己）。
import "st/stm32f103c8t6" as chip
import "maxim/ds18b20" as ds
import "aosong/dht" as dht

periph line: Gpio.OpenDrain on chip.pc13
periph data: Gpio.OpenDrain on chip.pa1

const DS_OK: u8 = 0u8
const DS_BAD_CRC: u8 = 2u8

fn main() {
}

/// 用真实包做一次"Skip ROM → Convert T → 等 → Skip ROM → Read Scratchpad 9 字节"。
fn real_read_scratch(inout sp: u8[9]) -> u8 {
  let st: u8 = DS_BAD_CRC
  let p1 = ds.reset(line)
  if p1.seen {
    ds.write_byte(line, ds.CMD_SKIP_ROM)
    ds.write_byte(line, ds.CMD_CONVERT_T)
    busy_wait_us(750_000u32)
    let p2 = ds.reset(line)
    if p2.seen {
      ds.write_byte(line, ds.CMD_SKIP_ROM)
      ds.write_byte(line, ds.CMD_READ_SCRATCHPAD)
      let i: u8 = 0u8
      while i < 9u8 {
        sp[i] = ds.read_byte(line)
        i = i + 1u8
      }
      if ds.scratch_crc_ok(sp) {
        st = DS_OK
      } else {
        st = DS_BAD_CRC
      }
    } else {
    }
  } else {
  }
  st
}

test "真实包 maxim/ds18b20 + 假器件：读 9 字节暂存器 ⇒ +85.0°C（0x0550）/ 85000 毫℃" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.onewire([__BITS_85__])
  let sp: u8[9] = [__SP_ZERO__]
  let st = real_read_scratch(inout sp)
  assert st == DS_OK
  assert sp[0] == 0x50u8
  assert sp[1] == 0x05u8
  assert ds.raw_temp(sp) == 1360
  assert ds.temp_milli_c(ds.raw_temp(sp)) == 85000
}

test "真实包 maxim/ds18b20：存在脉冲宽度过 presence 窗口判据（15–60 / 60–240µs）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  let p = ds.reset(line)
  assert p.seen == true
  assert ds.presence_high_ok(p.high_us) == true
  assert ds.presence_low_ok(p.low_us) == true
  assert ds.reset_low_ok(480u16) == true
}

test "真实包 maxim/ds18b20：CRC 位改坏 ⇒ scratch_crc_ok = false（驱动报 BAD_CRC）" {
  bind line = FakeGpio()
  fake_clock_reset()
  line.onewire_presence(30u16, 120u16)
  line.onewire([__BITS_BAD__])
  let sp: u8[9] = [__SP_ZERO__]
  let st = real_read_scratch(inout sp)
  assert st == DS_BAD_CRC
  assert sp[0] == 0x50u8
  assert ds.scratch_crc_ok(sp) == false
}

test "真实包 aosong/dht + 假波形：DHT11 一帧 ⇒ 53 %RH / 24℃、校验 OK" {
  bind data = FakeGpio()
  fake_clock_reset()
  data.onewire_wave([__WAVE_OK__])
  let st: dht.St = [0u32, 0u32]
  let out: dht.Out = [-1i32, -1i32]
  let rc = dht.read(data, dht.MODEL_DHT11, inout st, inout out)
  assert rc == dht.OK
  assert out[dht.OUT_RH] == 53000i32
  assert out[dht.OUT_T] == 24000i32
}

test "真实包 aosong/dht：校验和错 ⇒ BAD_CHECKSUM、out 不被改写（不静默成功）" {
  bind data = FakeGpio()
  fake_clock_reset()
  data.onewire_wave([__WAVE_BAD__])
  let st: dht.St = [0u32, 0u32]
  let out: dht.Out = [-1i32, -1i32]
  let rc = dht.read(data, dht.MODEL_DHT11, inout st, inout out)
  assert rc == dht.BAD_CHECKSUM
  assert out[dht.OUT_RH] == -1i32
  assert out[dht.OUT_T] == -1i32
}
"#;

/// 把占位符替换成按协议构造的假器件脚本（`__SP_ZERO__` 是 9 字节全 0 的初始缓冲）。
fn fill(
    source: &str,
    bits_85: &str,
    bits_neg: &str,
    bits_bad: &str,
    wave_ok: &str,
    wave_bad: &str,
) -> String {
    source
        .replace("__BITS_85__", bits_85)
        .replace("__BITS_NEG__", bits_neg)
        .replace("__BITS_BAD__", bits_bad)
        .replace("__WAVE_OK__", wave_ok)
        .replace("__WAVE_BAD__", wave_bad)
        .replace("__SP_ZERO__", &zl_u8_array(&[0u8; 9]))
}

/// 三条设备脚本 + 断言期望值（**Rust 侧独立算一遍**，与 ZL 驱动的解码互为印证）。
struct Fixtures {
    bits_85: String,
    bits_neg: String,
    bits_bad: String,
    wave_ok: String,
    wave_bad: String,
}

fn fixtures() -> Fixtures {
    // +85.0℃：Table 1 p.6 的上电默认值 0x0550
    let sp85 = ds18b20_scratchpad(1360);
    assert_eq!(
        (sp85[0], sp85[1], sp85[8]),
        (0x50, 0x05, 0x1C),
        "85.0℃ 的暂存器：LSB=0x50 MSB=0x05、CRC=0x1C（Rust 侧独立 CRC8 算出来的）"
    );
    // −10.125℃：Table 1 p.6 的 0xFF5E
    let spneg = ds18b20_scratchpad(-162);
    assert_eq!(
        (spneg[0], spneg[1], spneg[8]),
        (0x5E, 0xFF, 0x6A),
        "−10.125℃ 的暂存器：LSB=0x5E MSB=0xFF、CRC=0x6A"
    );
    // CRC 位坏一位（第 9 字节 0x1C → 0x1D）
    let mut spbad = sp85;
    spbad[8] = 0x1D;
    assert_ne!(
        ds18b20_crc8(&spbad[..8]),
        spbad[8],
        "改一位之后 CRC 必须对不上"
    );

    // DHT11 帧：湿度 53 %RH（0x35 0x00）、温度 24℃（0x18 0x00）、校验和 0x4D
    let frame: [u8; 5] = [0x35, 0x00, 0x18, 0x00, 0x4D];
    assert_eq!(
        frame[0]
            .wrapping_add(frame[1])
            .wrapping_add(frame[2])
            .wrapping_add(frame[3]),
        frame[4],
        "DHT11 校验和 = 前 4 字节之和的末 8 位"
    );
    let mut bad = frame;
    bad[4] = 0x4C;

    Fixtures {
        bits_85: onewire_bits(&sp85),
        bits_neg: onewire_bits(&spneg),
        bits_bad: onewire_bits(&spbad),
        wave_ok: dht11_wave(&frame),
        wave_bad: dht11_wave(&bad),
    }
}

// ───────────────────────────────── 用例 ─────────────────────────────────

/// ① 内联 1-Wire 驱动（用户自己写的形状）+ 假器件：**5 个 test 块全部真跑通过**，
/// 断言 +85.0℃ / −10.125℃ / 存在脉冲宽度 / 无器件 / CRC 错。
#[test]
fn ds18b20_inline_driver_runs_on_host_with_fake_device() {
    let f = fixtures();
    let src = fill(DS18B20_INLINE, &f.bits_85, &f.bits_neg, &f.bits_bad, "", "");
    let dir = project(
        "ds18b20-inline",
        &[("st/stm32f103c8t6", chip("stm32f103c8t6"))],
        &src,
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl", "--rebuild"]);
    assert!(
        ok,
        "内联 DS18B20 驱动应当在宿主档真跑通过：\n{}",
        out.lines().take(120).collect::<Vec<_>>().join("\n")
    );
    for name in [
        "存在脉冲：实测 30/120µs（手册窗口 tPDHIGH 15–60 / tPDLOW 60–240，AC 表 p.4）",
        "DS18B20 +85.0°C：0xCC/0x44 + 等转换 + 0xCC/0xBE 读 9 字节（含 CRC）= 85000 毫℃",
        "DS18B20 −10.125°C：16 位补码 0xFF5E ⇒ -10125 毫℃（Table 1 p.6）",
        "无存在脉冲 ⇒ 驱动报「无器件」（不把全 0 数据当 0°C 的假成功）",
        "CRC 错（第 9 字节改一位）⇒ 驱动报 BAD_CRC，不静默成功",
    ] {
        assert!(out.contains(name), "应当逐条跑过用例「{name}」：\n{out}");
    }
    assert!(
        out.contains("全部 5 个测试通过"),
        "五个 test 块应当全过：\n{out}"
    );
    eprintln!("内联 DS18B20 驱动（宿主真跑）证据：\n{out}");
}

/// ② 内联 DHT11 驱动 + `onewire_wave` 假波形：40 位帧解码（53 %RH / 24℃ / 校验和）
/// 与两条失败路径（坏校验和、无响应）。
#[test]
fn dht11_inline_driver_decodes_40bit_frame_on_host() {
    let f = fixtures();
    let src = fill(DHT11_INLINE, "", "", "", &f.wave_ok, &f.wave_bad);
    let dir = project(
        "dht11-inline",
        &[("st/stm32f103c8t6", chip("stm32f103c8t6"))],
        &src,
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl", "--rebuild"]);
    assert!(
        ok,
        "内联 DHT11 驱动应当在宿主档真跑通过：\n{}",
        out.lines().take(120).collect::<Vec<_>>().join("\n")
    );
    for name in [
        "DHT11 40 位帧：53 %RH / 24℃ / 校验和 0x4D ⇒ OK（53000 毫%RH / 24000 毫℃）",
        "DHT11 坏校验和（第 5 字节 0x4D→0x4C）⇒ BAD_CHECKSUM，out 不被改写",
        "DHT11 无响应（没装波形）⇒ NO_RESPONSE，out 不被改写",
    ] {
        assert!(out.contains(name), "应当逐条跑过用例「{name}」：\n{out}");
    }
    assert!(
        out.contains("全部 3 个测试通过"),
        "三个 test 块应当全过：\n{out}"
    );
    eprintln!("内联 DHT11 驱动（宿主真跑）证据：\n{out}");
}

/// ③ **仓库里真实发布的驱动包** + 假器件：应用 import `maxim/ds18b20` 与 `aosong/dht`，
/// 在 `test` 块里 `bind` 假器件真读 —— 这是"包内测试"之外缺的那层 e2e。
#[test]
fn published_drivers_run_against_fake_devices_on_host() {
    let f = fixtures();
    let src = fill(
        REAL_PACKAGES,
        &f.bits_85,
        &f.bits_neg,
        &f.bits_bad,
        &f.wave_ok,
        &f.wave_bad,
    );
    let dir = project(
        "real-packages",
        &[
            ("st/stm32f103c8t6", chip("stm32f103c8t6")),
            ("maxim/ds18b20", driver("maxim/ds18b20")),
            ("aosong/dht", driver("aosong/dht")),
        ],
        &src,
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl", "--rebuild"]);
    assert!(
        ok,
        "真实驱动包 + 假器件应当在宿主档真跑通过：\n{}",
        out.lines().take(120).collect::<Vec<_>>().join("\n")
    );
    for name in [
        "真实包 maxim/ds18b20 + 假器件：读 9 字节暂存器 ⇒ +85.0°C（0x0550）/ 85000 毫℃",
        "真实包 maxim/ds18b20：存在脉冲宽度过 presence 窗口判据（15–60 / 60–240µs）",
        "真实包 maxim/ds18b20：CRC 位改坏 ⇒ scratch_crc_ok = false（驱动报 BAD_CRC）",
        "真实包 aosong/dht + 假波形：DHT11 一帧 ⇒ 53 %RH / 24℃、校验 OK",
        "真实包 aosong/dht：校验和错 ⇒ BAD_CHECKSUM、out 不被改写（不静默成功）",
    ] {
        assert!(out.contains(name), "应当逐条跑过用例「{name}」：\n{out}");
    }
    assert!(
        out.contains("全部 5 个测试通过"),
        "五个 test 块应当全过：\n{out}"
    );
    eprintln!("真实驱动包 + 假器件（宿主真跑）证据：\n{out}");
}

/// ④ **假器件能力边界**：`FakeGpio.onewire(bits)` 的位脚本上限 = **128 位**
/// （`crates/zl-rt/runtime/zl_rt_host.c` 的 `ZL_FAKE_1W_MAX_BITS`；2026-10-30 由 64 提到 128，
/// 因为 DS18B20 读 9 字节暂存器 = **72 位**，64 位装不下）。
///
/// 这条钉住两件事：① 128 位**装得下**（DS18B20 的 72 位、ROM 8 字节的 64 位都在范围内）；
/// ② 129 位**点名停机**（`zl_rt_host.c` 的 `zl_panic("假 1-Wire 的位流超过 128 位上限 …")`）——
/// 不许静默截断（截断会让"读到全 1"看起来像器件数据）。
#[test]
fn fake_onewire_bit_script_cap_is_128_and_named() {
    let bits128 = ["1u8"; 128].join(", ");
    let bits129 = ["0u8"; 129].join(", ");
    let src = format!(
        r#"import "st/stm32f103c8t6" as chip

periph line: Gpio.OpenDrain on chip.pc13

fn main() {{
}}

test "128 位装得下（上限边界内）" {{
  bind line = FakeGpio()
  line.onewire([{bits128}])
}}

test "129 位 ⇒ 点名停机（不静默截断）" {{
  bind line = FakeGpio()
  line.onewire([{bits129}])
}}
"#
    );
    let dir = project(
        "bit-script-cap",
        &[("st/stm32f103c8t6", chip("stm32f103c8t6"))],
        &src,
    );
    let (ok, out) = run(&dir, &["test", "src/main.zl", "--rebuild"]);
    assert!(
        !ok,
        "129 位的位脚本必须让 `zl test` 失败（点名停机，不静默截断）：\n{out}"
    );
    assert!(
        out.contains("[1/2] 128 位装得下（上限边界内）"),
        "128 位应当先跑过（72 位的 DS18B20 读与 64 位 ROM 读都靠它）：\n{out}"
    );
    assert!(
        out.contains("[2/2] 129 位 ⇒ 点名停机（不静默截断）"),
        "应当跑到 129 位那条用例：\n{out}"
    );
    assert!(
        out.contains("假 1-Wire 的位流超过 128 位上限"),
        "超限的 panic 必须点名 128 位上限：\n{out}"
    );
    eprintln!("假器件位脚本上限（边界记录）：\n{out}");
}
