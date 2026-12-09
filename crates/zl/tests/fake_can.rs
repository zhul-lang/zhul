//! **`Can` 种类 + `FakeCan`（task-78，方案 B 标量 API）的可执行验收**：
//! `zl test` 在宿主档**真跑**假 CAN 总线（不是静态检查、也不是"编个形状"）。
//!
//! 证据边界：宿主档**没有真 CAN 控制器**（真机档也没有芯片驱动 ⇒ 声明即 `E8002`）；
//! 这里断言的是**假总线模型**：发送帧逐字节记录/轨迹、接收脚本回放、错误注入。
//! **未验证真板 ✗**（CAN 时序/电气/仲裁行为都没有模型）。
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

fn fixture(tag: &str) -> PathBuf {
    let dir = workspace_root().join(format!("target/zl-e2e/fake-can-{tag}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("建目录");
    let chip = workspace_root().join("packages/chip/st/stm32f103c8t6");
    std::fs::write(
        dir.join("zl.toml"),
        format!(
            "[package]\nname = \"test/fake-can-{tag}\"\nversion = \"0.1.0\"\nkind = \"app\"\n\
             description = \"测试\"\nlicense = \"MIT OR Apache-2.0\"\nzl = \">=0.3.0\"\n\
             authors = [\"test\"]\nkeywords = [\"test\"]\n\n[dependencies]\n\
             \"st/stm32f103c8t6\" = {{ path = \"{}\" }}\n",
            chip.display()
        ),
    )
    .expect("写 zl.toml");
    dir
}

fn write(dir: &Path, name: &str, src: &str) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, src).expect("写源文件");
    p
}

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

/// 公共前缀：`Can` 是**总线**（TX/RX 两根脚），宿主档按 `spec/stdlib.md §2.3` **不用绑脚**
///（与 I²C/SPI 同一条规则）；真机档才需要绑脚 + 芯片驱动。
const PRELUDE: &str =
    "periph bus: Can(bitrate = 500_000)\n\nstate S = { ret: u8 = 0 }\n\nfn main() {}\n\n";

/// ① 发送两帧：`sent()`/`sent_id`/`sent_dlc`/`sent_byte` 逐字节，且宿主打印逐帧轨迹。
#[test]
fn fake_can_send_frames_bytewise_and_trace() {
    let dir = fixture("send");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"FakeCan：发送逐字节\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 match bus.send(0x123u32, false, false, [0x11u8,0x22u8,0x33u8,0x44u8,0x55u8,0x66u8,0x77u8,0x88u8]) {{\n\
             \x20   Ok => {{ state.ret = 1u8 }}\n\
             \x20   MailboxFull => {{ state.ret = 2u8 }}\n\
             \x20   BusError => {{ state.ret = 3u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 1u8\n\
             \x20 match bus.send(0x7FFu32, true, true, [0xA5u8]) {{\n\
             \x20   Ok => {{ state.ret = 1u8 }}\n\
             \x20   MailboxFull => {{ state.ret = 2u8 }}\n\
             \x20   BusError => {{ state.ret = 3u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 1u8\n\
             \x20 assert bus.sent() == 2u32\n\
             \x20 assert bus.sent_id(0u32) == 0x123u32\n\
             \x20 assert bus.sent_id(1u32) == 0x7FFu32\n\
             \x20 assert bus.sent_dlc(0u32) == 8u8\n\
             \x20 assert bus.sent_dlc(1u32) == 1u8\n\
             \x20 assert bus.sent_byte(0u32, 0u32) == 0x11u8\n\
             \x20 assert bus.sent_byte(0u32, 7u32) == 0x88u8\n\
             \x20 assert bus.sent_byte(1u32, 0u32) == 0xA5u8\n\
             \x20 assert bus.bus_errors() == 0u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeCan 发送应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    // trace 逐字节（`zl: can[h] txn=N [id=0x123 ext=0 rtr=0 dlc=8 data 11 22 33 44 55 66 77 88] -> Ok`）
    assert!(
        out.contains("zl: can[")
            && out.contains("id=0x123 ext=0 rtr=0 dlc=8 data 11 22 33 44 55 66 77 88")
            && out.contains("-> Ok"),
        "应打印 CAN 发送轨迹（逐字节）：{out}"
    );
    assert!(
        out.contains("id=0x7FF ext=1 rtr=1 dlc=1 data A5"),
        "第二帧的 ext/rtr/dlc 应出现在轨迹里：{out}"
    );
}

/// ② 接收脚本回放：`recv_ready()/recv_into(buf)/rx_id()/rx_dlc()/rx_flags()` 与数据逐字节；
/// 脚本取完 ⇒ `recv_ready()` 为假（不静默补帧）。
#[test]
fn fake_can_rx_script_replays_frames() {
    let dir = fixture("rx");
    // 扁平帧编码：id_b3 id_b2 id_b1 id_b0 flags dlc data[dlc]
    // 帧 1：id=0x00000ABC、flags=0x03（ext|rtr）、dlc=2、data AA BB
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"FakeCan：接收脚本回放\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8, 0x00u8, 0x0Au8, 0xBCu8, 0x03u8, 0x02u8, 0xAAu8, 0xBBu8])\n\
             \x20 assert bus.recv_ready() == true\n\
             \x20 let buf: u8[8] = 0\n\
             \x20 let dlc: u8 = bus.recv_into(inout buf)\n\
             \x20 assert dlc == 2u8\n\
             \x20 assert bus.rx_id() == 0xABCu32\n\
             \x20 assert bus.rx_dlc() == 2u8\n\
             \x20 assert bus.rx_flags() == 0x03u8\n\
             \x20 assert buf[0] == 0xAAu8\n\
             \x20 assert buf[1] == 0xBBu8\n\
             \x20 assert bus.recv_ready() == false\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeCan 接收脚本应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// ③ 真机档声明 `Can` ⇒ **编译期 E8002 点名**（C 端没有芯片 CAN 驱动），不产出半成品。
#[test]
fn can_on_real_target_is_named_e8002() {
    let dir = fixture("real");
    write(
        &dir,
        "main.zl",
        "periph bus: Can(bitrate = 500_000)\n\nfn main() {}\n",
    );
    let (ok, out) = run(
        &dir,
        &["build", "--target", "thumbv7m-none-eabi", "main.zl"],
    );
    assert!(!ok, "真机档声明 Can 应当编译失败（无驱动）：{out}");
    assert!(out.contains("E8002"), "应报 E8002：{out}");
    assert!(
        out.contains("CAN") && out.contains("FakeCan"),
        "E8002 要点名缺驱动并提示宿主档用 FakeCan：{out}"
    );
}

/// ④ 总线错误注入：`error_after(1)` ⇒ 第 2 次发送返回 `BusError`（不静默成功），`bus_errors()==1`。
#[test]
fn fake_can_error_injection_is_not_silent() {
    let dir = fixture("error");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"FakeCan：总线错误注入\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 bus.error_after(1u32)\n\
             \x20 match bus.send(0x101u32, false, false, [0x01u8]) {{\n\
             \x20   Ok => {{ state.ret = 1u8 }}\n\
             \x20   MailboxFull => {{ state.ret = 2u8 }}\n\
             \x20   BusError => {{ state.ret = 3u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 1u8\n\
             \x20 match bus.send(0x102u32, false, false, [0x02u8]) {{\n\
             \x20   Ok => {{ state.ret = 1u8 }}\n\
             \x20   MailboxFull => {{ state.ret = 2u8 }}\n\
             \x20   BusError => {{ state.ret = 3u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 3u8\n\
             \x20 assert bus.bus_errors() == 1u32\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "FakeCan 错误注入应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
    assert!(out.contains("-> BusError"), "轨迹应显示 BusError：{out}");
}

/// ⑤ 没有 `bind` 就用 FakeCan 的查询方法 ⇒ **HIR 点名**（`E2001`，真 `Can` 族没有 `sent()`）。
#[test]
fn fake_can_query_without_bind_is_named() {
    let dir = fixture("nobind");
    write(
        &dir,
        "main.zl",
        "periph bus: Can(bitrate = 500_000)\n\nfn main() {}\n\n\
         test \"未 bind 就用 sent()\" {\n  assert bus.sent() == 0u32\n}\n",
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(!ok, "未 bind 用 sent() 应当被点名：{out}");
    assert!(out.contains("E2001"), "应报 E2001：{out}");
    assert!(
        out.contains("sent") || out.contains("FakeCan"),
        "点名信息应提到方法/替身：{out}"
    );
}

// ── `recv() -> CanFrame | Empty`（task-111：内建记录）────────────────────────

/// **`recv()` 返回 `CanFrame` 内建记录**：字段逐字节（id/ext/rtr/len/data[i]）可断言。
/// 扁平脚本：id=0x00000123、flags=0x01（ext）、dlc=2、data AA BB（其余字节应为 0）。
#[test]
fn fake_can_recv_returns_canframe_fields_bytewise() {
    let dir = fixture("frame");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"CanFrame：字段逐字节\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8, 0x00u8, 0x01u8, 0x23u8, 0x01u8, 0x02u8, 0xAAu8, 0xBBu8])\n\
             \x20 match bus.recv() {{\n\
             \x20   Ok(f) => {{\n\
             \x20     assert f.id == 0x123u32\n\
             \x20     assert f.ext == true\n\
             \x20     assert f.rtr == false\n\
             \x20     assert f.len == 2u8\n\
             \x20     assert f.data[0] == 0xAAu8\n\
             \x20     assert f.data[1] == 0xBBu8\n\
             \x20     assert f.data[2] == 0u8\n\
             \x20     assert f.data[7] == 0u8\n\
             \x20     state.ret = 1u8\n\
             \x20   }}\n\
             \x20   Empty => {{ state.ret = 2u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 1u8\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "CanFrame 字段应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **空 FIFO ⇒ `Empty` 分支**（不阻塞、不静默给零帧）。
#[test]
fn fake_can_recv_empty_branch() {
    let dir = fixture("frame-empty");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"CanFrame：空 FIFO ⇒ Empty\" {{\n\
             \x20 bind bus = FakeCan()\n\
             \x20 match bus.recv() {{\n\
             \x20   Ok(f) => {{ state.ret = 1u8 }}\n\
             \x20   Empty => {{ state.ret = 2u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 2u8\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "空 FIFO 的 Empty 分支应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **`recv()` 与 `recv_into/rx_*` 共用同一个 FIFO、混用互相消费**：
/// 脚本两帧；先 `recv_into` 消费第 1 帧（`rx_id()==0x111`），再 `recv()` 必须拿到**第 2 帧**
/// （不能重复交第 1 帧），最后再 `recv()` ⇒ `Empty`。
#[test]
fn fake_can_recv_and_recv_into_share_one_fifo() {
    let dir = fixture("frame-fifo");
    write(
        &dir,
        "main.zl",
        &format!(
            "{PRELUDE}test \"共享 FIFO：recv_into 与 recv 不重复消费\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8,0x00u8,0x01u8,0x11u8,0x00u8,0x01u8,0x11u8,\n\
             \x20                        0x00u8,0x00u8,0x02u8,0x22u8,0x00u8,0x01u8,0x22u8])\n\
             \x20 let buf: u8[8] = 0\n\
             \x20 let dlc: u8 = bus.recv_into(inout buf)\n\
             \x20 assert dlc == 1u8\n\
             \x20 assert bus.rx_id() == 0x111u32\n\
             \x20 assert buf[0] == 0x11u8\n\
             \x20 match bus.recv() {{\n\
             \x20   Ok(f) => {{\n\
             \x20     assert f.id == 0x222u32\n\
             \x20     assert f.data[0] == 0x22u8\n\
             \x20     state.ret = 1u8\n\
             \x20   }}\n\
             \x20   Empty => {{ state.ret = 2u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 1u8\n\
             \x20 match bus.recv() {{\n\
             \x20   Ok(f) => {{ state.ret = 3u8 }}\n\
             \x20   Empty => {{ state.ret = 4u8 }}\n\
             \x20 }}\n\
             \x20 assert state.ret == 4u8\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "共享 FIFO 的消费顺序应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

// ── `CanFrame` 显式类型标注 / 别名（task-115）───────────────────────────────

/// **显式标注 + 类型别名**（`let g: CanFrame` / `type Frame = CanFrame`）：
/// 宿主 `zl test` 真跑，字段访问逐字节；标注与别名解析到同一条内建记录。
#[test]
fn fake_can_recv_with_explicit_canframe_annotation_and_alias() {
    let dir = fixture("frame-annot");
    write(
        &dir,
        "main.zl",
        &format!(
            "type Frame = CanFrame\n\n\
             {PRELUDE}\
             fn frame_id(f: CanFrame) -> u32 {{\n\
             \x20 f.id\n\
             }}\n\n\
             test \"CanFrame：显式标注 + 别名\" {{\n\
             \x20 bind bus = FakeCan(rx = [0x00u8, 0x00u8, 0x01u8, 0x23u8, 0x01u8, 0x02u8, 0xAAu8, 0xBBu8])\n\
             \x20 match bus.recv() {{\n\
             \x20   Ok(f) => {{\n\
             \x20     let g: CanFrame = f\n\
             \x20     let h: Frame = g\n\
             \x20     assert frame_id(h) == 0x123u32\n\
             \x20     assert g.len == 2u8\n\
             \x20     assert g.data[0] == 0xAAu8\n\
             \x20   }}\n\
             \x20   Empty => {{ state.ret = 9u8 }}\n\
             \x20 }}\n\
             }}\n"
        ),
    );
    let (ok, out) = run(&dir, &["test", "main.zl"]);
    assert!(ok, "CanFrame 显式标注/别名应真跑通过：{out}");
    assert!(out.contains("全部 1 个测试通过"), "{out}");
}

/// **C 真构建**（宿主档）：`CanFrame` 用于函数参数标注时不报错、生成 C 里有记录 typedef；
/// **不用 `CanFrame` 的程序不产生该 typedef**（产物不变）。
#[test]
fn canframe_annotation_builds_host_c_with_record_typedef() {
    let dir = fixture("frame-build");
    write(
        &dir,
        "main.zl",
        "type Frame = CanFrame\n\n\
         fn frame_id(f: CanFrame) -> u32 { f.id }\n\n\
         fn alias_id(f: Frame) -> u32 { f.id }\n\n\
         fn main() {}\n",
    );
    let (ok, out) = run(&dir, &["build", "--run", "main.zl"]);
    assert!(ok, "带 CanFrame 标注的宿主构建应成功：{out}");
    // 找到生成的 main.c 并断言记录 typedef（字段声明序）
    let build_dir = dir.join("target/zl-build");
    let mut c_path = None;
    if let Ok(entries) = std::fs::read_dir(&build_dir) {
        for e in entries.flatten() {
            let p = e.path().join("main.c");
            if p.is_file() {
                c_path = Some(p);
                break;
            }
        }
    }
    let c = std::fs::read_to_string(c_path.expect("应生成 main.c")).expect("读 main.c");
    assert!(
        c.contains("} CanFrame;"),
        "应生成 CanFrame 记录 typedef：{c}"
    );
    assert!(
        c.contains("u32 id;") && c.contains("u8 data[8];"),
        "字段布局应来自内建记录定义：{c}"
    );

    // 对照：不用 CanFrame 的程序不产生记录 typedef（产物不变）
    let dir2 = fixture("frame-build-plain");
    write(&dir2, "main.zl", "fn main() {}\n");
    let (ok2, out2) = run(&dir2, &["build", "--run", "main.zl"]);
    assert!(ok2, "普通程序应构建成功：{out2}");
    let build_dir2 = dir2.join("target/zl-build");
    let mut c2 = String::new();
    if let Ok(entries) = std::fs::read_dir(&build_dir2) {
        for e in entries.flatten() {
            let p = e.path().join("main.c");
            if p.is_file() {
                c2 = std::fs::read_to_string(p).expect("读 main.c");
                break;
            }
        }
    }
    assert!(!c2.is_empty(), "对照程序也应生成 main.c");
    assert!(
        !c2.contains("CanFrame"),
        "不用 CanFrame 的程序不该出现记录 typedef：{c2}"
    );
}
