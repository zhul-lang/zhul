//! **macOS 的 HID 传输**：IOKit `IOHIDManager` / `IOHIDDevice`，只用系统框架。
//!
//! 为什么不用第三方 crate：本仓库的网络与依赖纪律是"不联网装依赖"（`docs/09`），而
//! macOS 的 HID 走 `IOHID*` 这套 C API 就够 —— 这条路径已经在真板上验证过：
//! `tools/probe-stc-usb-isp.c` 用同一组调用（`IOHIDManagerCreate` → 按 VID/PID 找设备 →
//! `IOHIDDeviceOpen` → `IOHIDDeviceRegisterInputReportCallback` + `IOHIDDeviceSetReport`）
//! 成功打开 `34BF:1001` 并收到 INIT 应答。本模块是那段 C 的 Rust 版，**调用顺序刻意保持一致**。
//!
//! ## 安全边界
//!
//! 本模块是**整个 crate 唯一**出现 `unsafe` 的地方（协议层 `lib.rs` 与 HEX 解析 `hex.rs`
//! 一行都没有）。每个 `unsafe` 块前都有 `SAFETY` 注释；CoreFoundation 的引用计数规则按
//! "Create/Copy = +1、Get = 0" 逐条对照（`CFRelease` 只配对 Create/Copy/Retain）。
//!
//! ## 与 C 版的一处差别（**故意的**）
//!
//! C 版把帧补到 64 B 后 `IOHIDDeviceSetReport` 一次发 64 B；本模块对**大于 64 B 的帧**
//! （128 B 写块 = 141 B 帧）按 64 B 切成多个报告逐个发 —— 见
//! [`crate::pad_frame`] 的说明：设备侧按帧里的 `size` 字段重组，而真机描述符的输出报告
//! 上限就是 64 B。这条**在真板上验证过**（见 `docs/15` §S69 的原始收发）。

use std::ffi::c_void;
use std::time::{Duration, Instant};

use crate::{HidTransport, POLL_INTERVAL, REPORT_SIZE, TransportError};

type CFTypeRef = *const c_void;
type CFIndex = isize;
type IOReturn = i32;
type IOHIDManagerRef = *mut c_void;
type IOHIDDeviceRef = *mut c_void;
type CFSetRef = *const c_void;
type CFRunLoopRef = *mut c_void;
type IOHIDReportCallback = unsafe extern "C" fn(
    context: *mut c_void,
    result: IOReturn,
    sender: *mut c_void,
    kind: u32,
    report_id: u32,
    report: *mut u8,
    report_len: CFIndex,
);

/// `kCFNumberSInt32Type`（`CFNumber.h`）。
const CF_NUMBER_SINT32: i32 = 3;
/// `kCFStringEncodingUTF8`（`CFStringEncodingExt.h`）。
const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
/// `kIOHIDOptionsTypeNone`（`IOHIDLib.h`）。
const HID_OPTIONS_NONE: u32 = 0;
/// `kIOHIDReportTypeOutput`（`IOHIDLib.h`）。
const REPORT_TYPE_OUTPUT: u32 = 1;
/// `kIOReturnExclusiveAccess`（`IOReturn.h`：`err_system(0x38) | 0x2c5`）。
const IORETURN_EXCLUSIVE_ACCESS: IOReturn = 0xE000_02C5_u32 as IOReturn;
/// `kIOReturnNotPermitted`（`err_system(0x38) | 0x2e2`）。
const IORETURN_NOT_PERMITTED: IOReturn = 0xE000_02E2_u32 as IOReturn;
/// `kIOReturnNoDevice`（`err_system(0x38) | 0x2c0`）。
const IORETURN_NO_DEVICE: IOReturn = 0xE000_02C0_u32 as IOReturn;
/// `kIOReturnNotOpen`（`err_system(0x38) | 0x2cd`）。
const IORETURN_NOT_OPEN: IOReturn = 0xE000_02CD_u32 as IOReturn;
/// `kIOReturnBadArgument`（`err_system(0x38) | 0x2c2`）。
const IORETURN_BAD_ARGUMENT: IOReturn = 0xE000_02C2_u32 as IOReturn;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(cf: CFTypeRef);
    fn CFSetGetCount(set: CFSetRef) -> CFIndex;
    fn CFSetGetValues(set: CFSetRef, values: *mut *const c_void);
    fn CFStringCreateWithCString(alloc: CFTypeRef, c_str: *const i8, encoding: u32) -> CFTypeRef;
    fn CFStringGetCString(s: CFTypeRef, buf: *mut i8, size: CFIndex, encoding: u32) -> u8;
    fn CFGetTypeID(cf: CFTypeRef) -> usize;
    fn CFStringGetTypeID() -> usize;
    fn CFNumberGetTypeID() -> usize;
    fn CFNumberGetValue(num: CFTypeRef, kind: i32, value: *mut c_void) -> u8;
    fn CFRunLoopGetCurrent() -> CFRunLoopRef;
    fn CFRunLoopRunInMode(
        mode: CFTypeRef,
        seconds: f64,
        return_after_source_handled: u8,
    ) -> CFTypeRef;
    /// `kCFRunLoopDefaultMode`（CoreFoundation 导出的 `CFStringRef` 全局）。
    static kCFRunLoopDefaultMode: CFTypeRef;
}

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOHIDManagerCreate(alloc: CFTypeRef, options: u32) -> IOHIDManagerRef;
    fn IOHIDManagerSetDeviceMatching(manager: IOHIDManagerRef, matching: CFTypeRef);
    fn IOHIDManagerOpen(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerClose(manager: IOHIDManagerRef, options: u32) -> IOReturn;
    fn IOHIDManagerCopyDevices(manager: IOHIDManagerRef) -> CFSetRef;
    fn IOHIDDeviceOpen(device: IOHIDDeviceRef, options: u32) -> IOReturn;
    fn IOHIDDeviceClose(device: IOHIDDeviceRef, options: u32) -> IOReturn;
    fn IOHIDDeviceGetProperty(device: IOHIDDeviceRef, key: CFTypeRef) -> CFTypeRef;
    fn IOHIDDeviceSetReport(
        device: IOHIDDeviceRef,
        kind: u32,
        report_id: CFIndex,
        report: *const u8,
        len: CFIndex,
    ) -> IOReturn;
    fn IOHIDDeviceRegisterInputReportCallback(
        device: IOHIDDeviceRef,
        report: *mut u8,
        report_len: CFIndex,
        callback: IOHIDReportCallback,
        context: *mut c_void,
    );
    fn IOHIDDeviceScheduleWithRunLoop(
        device: IOHIDDeviceRef,
        run_loop: CFRunLoopRef,
        mode: CFTypeRef,
    );
    fn IOHIDDeviceUnscheduleFromRunLoop(
        device: IOHIDDeviceRef,
        run_loop: CFRunLoopRef,
        mode: CFTypeRef,
    );
}

/// 收到的输入报告（回调写它，`read_report` 读它）。
#[derive(Debug)]
struct RxState {
    got: bool,
    len: isize,
    data: [u8; REPORT_SIZE],
}

/// IOKit 的 `IOReturn` 原文（**点名**，不把 0xE00002C5 当"未知错误"）。
pub fn io_return_text(r: IOReturn) -> String {
    let text = match r {
        0 => "success",
        IORETURN_EXCLUSIVE_ACCESS => "kIOReturnExclusiveAccess（设备已被别的进程独占）",
        IORETURN_NOT_PERMITTED => "kIOReturnNotPermitted（权限不足，见系统隐私/输入监控设置）",
        IORETURN_NO_DEVICE => "kIOReturnNoDevice（设备已拔掉）",
        IORETURN_NOT_OPEN => "kIOReturnNotOpen（设备还没打开）",
        IORETURN_BAD_ARGUMENT => "kIOReturnBadArgument（参数不对）",
        _ => "见 IOReturn.h",
    };
    format!("IOReturn 0x{:08X}（{text}）", r as u32)
}

/// 打开的设备句柄（`Drop` 里按打开顺序反向关闭）。
pub struct Transport {
    manager: IOHIDManagerRef,
    set: CFSetRef,
    device: IOHIDDeviceRef,
    run_loop: CFRunLoopRef,
    rx: Box<RxState>,
    scheduled: bool,
    /// 设备的 `Product` 字符串（`USB-ISP`），报告里给人看。
    product: String,
    /// 设备的 `Manufacturer` 字符串（`STC`）。
    manufacturer: String,
}

impl Transport {
    /// 枚举并打开 `vid:pid`；`poll` 内反复枚举（用户可能刚好还没进下载模式）。
    ///
    /// 三种失败分开点名：**枚举不到**（`no-device`）、**打不开**（`open-failed` + IOReturn 原文）、
    /// **管理器起不来**（`no-device` + IOReturn 原文）。
    pub fn open(vid: u16, pid: u16, poll: Duration) -> Result<Transport, TransportError> {
        let deadline = Instant::now() + poll;
        loop {
            match unsafe { try_open(vid, pid) } {
                Ok(t) => return Ok(t),
                Err(OpenError::NotFound) => {
                    if Instant::now() >= deadline {
                        return Err(TransportError::Absent(format!(
                            "{poll:?} 内没有找到 HID 设备 {vid:04X}:{pid:04X}（USB-ISP）—— \
                             芯片不在下载模式：拔掉 USB，**P3.2 接地 + 重新上电**再插上"
                        )));
                    }
                    std::thread::sleep(POLL_INTERVAL);
                }
                Err(OpenError::Fatal(m)) => return Err(TransportError::Absent(m)),
            }
        }
    }

    /// 设备的 `Product` 字符串（拿不到就是空串）。
    pub fn product(&self) -> &str {
        &self.product
    }

    /// 设备的 `Manufacturer` 字符串（拿不到就是空串）。
    pub fn manufacturer(&self) -> &str {
        &self.manufacturer
    }
}

impl HidTransport for Transport {
    fn write_report(&mut self, report: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        // SAFETY: `self.device` 由 `try_open` 打开且在本结构体活着期间一直有效（Drop 里才关）；
        // `report` 是 64 B 的栈数组，指针与长度匹配（REPORT_SIZE）。
        let r = unsafe {
            IOHIDDeviceSetReport(
                self.device,
                REPORT_TYPE_OUTPUT,
                0,
                report.as_ptr(),
                REPORT_SIZE as CFIndex,
            )
        };
        if r == 0 {
            Ok(())
        } else {
            Err(TransportError::Io(format!(
                "IOHIDDeviceSetReport 失败：{}",
                io_return_text(r)
            )))
        }
    }

    fn read_report(&mut self, timeout: Duration) -> Result<[u8; REPORT_SIZE], TransportError> {
        self.rx.got = false;
        self.rx.len = 0;
        let deadline = Instant::now() + timeout;
        // `rx.got` 是**输入报告回调**（`on_report`，经 IOKit 从另一个栈帧）写的，clippy 看不到
        // 这个写者；用 `loop` + `break` 表达"回调把它置真就退出"，而不是 `while !got`。
        loop {
            if self.rx.got {
                break;
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            // 每次最多跑 50 ms 的 run loop：既让输入报告回调有机会跑，又不会一直卡住。
            let step = left.as_secs_f64().min(0.05);
            // SAFETY: `kCFRunLoopDefaultMode` 是 CoreFoundation 导出的有效 CFString；
            // `CFRunLoopGetCurrent` 返回当前线程的 run loop（不转移所有权）。
            unsafe {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, step, 0);
            }
        }
        if self.rx.got {
            Ok(self.rx.data)
        } else {
            Err(TransportError::Timeout {
                ms: timeout.as_millis() as u64,
            })
        }
    }
}

impl Drop for Transport {
    fn drop(&mut self) {
        // SAFETY: 四个指针都是 `try_open` 里创建/复制的，且都只在这里释放一次；
        // 关闭顺序与打开顺序相反（先 unschedule/close device，再关 manager，最后释放 set/manager）。
        unsafe {
            if self.scheduled {
                IOHIDDeviceUnscheduleFromRunLoop(self.device, self.run_loop, kCFRunLoopDefaultMode);
            }
            if !self.device.is_null() {
                IOHIDDeviceClose(self.device, HID_OPTIONS_NONE);
            }
            if !self.set.is_null() {
                CFRelease(self.set);
            }
            if !self.manager.is_null() {
                IOHIDManagerClose(self.manager, HID_OPTIONS_NONE);
                CFRelease(self.manager);
            }
        }
    }
}

enum OpenError {
    /// 管理器起来了，但没有匹配的设备（可以再等）。
    NotFound,
    /// 管理器/设备层面已经失败（重试没意义）。
    Fatal(String),
}

/// 造一个 CFString（调用方负责 `CFRelease`）。
unsafe fn cfstr(s: &str) -> CFTypeRef {
    let Ok(c) = std::ffi::CString::new(s) else {
        return std::ptr::null();
    };
    // SAFETY: `c` 以 NUL 结尾且在本调用期间有效；NULL allocator = 缺省分配器。
    unsafe { CFStringCreateWithCString(std::ptr::null(), c.as_ptr(), CF_STRING_ENCODING_UTF8) }
}

/// 读一个整数属性（拿不到就是 `None`）。
unsafe fn prop_int(device: IOHIDDeviceRef, key: CFTypeRef) -> Option<i32> {
    // SAFETY: `device`/`key` 都由调用方保证有效；`IOHIDDeviceGetProperty` 返回 +0 引用，
    // 不归我们释放。
    unsafe {
        let v = IOHIDDeviceGetProperty(device, key);
        if v.is_null() || CFGetTypeID(v) != CFNumberGetTypeID() {
            return None;
        }
        let mut out: i32 = 0;
        let ok = CFNumberGetValue(v, CF_NUMBER_SINT32, (&raw mut out).cast::<c_void>());
        (ok != 0).then_some(out)
    }
}

/// 读一个字符串属性（拿不到就是空串）。
unsafe fn prop_str(device: IOHIDDeviceRef, key: CFTypeRef) -> String {
    // SAFETY: 同 `prop_int`：返回 +0 引用；缓冲区足够，`CFStringGetCString` 会写 NUL。
    unsafe {
        let v = IOHIDDeviceGetProperty(device, key);
        if v.is_null() || CFGetTypeID(v) != CFStringGetTypeID() {
            return String::new();
        }
        let mut buf = [0i8; 256];
        if CFStringGetCString(
            v,
            buf.as_mut_ptr(),
            buf.len() as CFIndex,
            CF_STRING_ENCODING_UTF8,
        ) == 0
        {
            return String::new();
        }
        std::ffi::CStr::from_ptr(buf.as_ptr())
            .to_string_lossy()
            .into_owned()
    }
}

/// 输入报告回调：把报告拷进 `RxState`（`context` 是它的裸指针）。
unsafe extern "C" fn on_report(
    context: *mut c_void,
    result: IOReturn,
    _sender: *mut c_void,
    _kind: u32,
    _report_id: u32,
    report: *mut u8,
    report_len: CFIndex,
) {
    if result != 0 || context.is_null() || report.is_null() {
        return;
    }
    // SAFETY: `context` 是 `try_open` 里 `Box::into_raw` 出来的 `RxState` 指针，且
    // `Transport` 活着期间不会被释放；`report_len` 由 IOKit 给出，做上界检查后再拷。
    unsafe {
        let rx = &mut *context.cast::<RxState>();
        let n = report_len.clamp(0, REPORT_SIZE as CFIndex) as usize;
        // **注意**：注册给 `IOHIDDeviceRegisterInputReportCallback` 的缓冲区就是 `rx.data`，
        // 所以 IOKit 回调里的 `report` 常常**就是同一个指针** —— `copy_nonoverlapping`
        // 要求两段不重叠，同指针会触发 UB 检查（真机上实测 abort）。这里先判等：
        // 同一个缓冲区就只补零尾部，否则才拷（`ptr::copy` 允许重叠）。
        if report != rx.data.as_mut_ptr() {
            std::ptr::copy(report, rx.data.as_mut_ptr(), n);
        }
        if n < REPORT_SIZE {
            rx.data[n..].fill(0);
        }
        rx.len = n as isize;
        rx.got = true;
    }
}

unsafe fn try_open(vid: u16, pid: u16) -> Result<Transport, OpenError> {
    // SAFETY: 全套 CoreFoundation/IOKit 调用都按 "Create/Copy = +1" 记账：
    // 下面每个 Create/Copy 出来的引用都在本函数结束时（或 `Transport` 的 Drop 里）释放一次。
    unsafe {
        let manager = IOHIDManagerCreate(std::ptr::null(), HID_OPTIONS_NONE);
        if manager.is_null() {
            return Err(OpenError::Fatal(
                "IOHIDManagerCreate 失败（没有管理器句柄）".to_string(),
            ));
        }
        IOHIDManagerSetDeviceMatching(manager, std::ptr::null());
        let r = IOHIDManagerOpen(manager, HID_OPTIONS_NONE);
        if r != 0 {
            CFRelease(manager);
            return Err(OpenError::Fatal(format!(
                "IOHIDManagerOpen 失败：{}",
                io_return_text(r)
            )));
        }

        let vendor_key = cfstr("VendorID");
        let product_key = cfstr("ProductID");
        let product_name_key = cfstr("Product");
        let manufacturer_key = cfstr("Manufacturer");
        let set = IOHIDManagerCopyDevices(manager);
        let mut found: IOHIDDeviceRef = std::ptr::null_mut();
        let mut product = String::new();
        let mut manufacturer = String::new();
        if !set.is_null() {
            let count = CFSetGetCount(set);
            if count > 0 {
                let mut devices: Vec<*const c_void> = vec![std::ptr::null(); count as usize];
                CFSetGetValues(set, devices.as_mut_ptr());
                for d in devices {
                    let d = d.cast_mut().cast::<c_void>();
                    if d.is_null() {
                        continue;
                    }
                    let v = prop_int(d, vendor_key);
                    let p = prop_int(d, product_key);
                    if v == Some(i32::from(vid)) && p == Some(i32::from(pid)) {
                        found = d;
                        product = prop_str(d, product_name_key);
                        manufacturer = prop_str(d, manufacturer_key);
                        break;
                    }
                }
            }
        }
        for k in [vendor_key, product_key, product_name_key, manufacturer_key] {
            if !k.is_null() {
                CFRelease(k);
            }
        }
        if found.is_null() {
            if !set.is_null() {
                CFRelease(set);
            }
            IOHIDManagerClose(manager, HID_OPTIONS_NONE);
            CFRelease(manager);
            return Err(OpenError::NotFound);
        }

        let r = IOHIDDeviceOpen(found, HID_OPTIONS_NONE);
        if r != 0 {
            CFRelease(set);
            IOHIDManagerClose(manager, HID_OPTIONS_NONE);
            CFRelease(manager);
            return Err(OpenError::Fatal(format!(
                "IOHIDDeviceOpen {vid:04X}:{pid:04X} 失败：{}",
                io_return_text(r)
            )));
        }

        let mut rx = Box::new(RxState {
            got: false,
            len: 0,
            data: [0u8; REPORT_SIZE],
        });
        let run_loop = CFRunLoopGetCurrent();
        IOHIDDeviceRegisterInputReportCallback(
            found,
            rx.data.as_mut_ptr(),
            REPORT_SIZE as CFIndex,
            on_report,
            (&raw mut *rx).cast::<c_void>(),
        );
        IOHIDDeviceScheduleWithRunLoop(found, run_loop, kCFRunLoopDefaultMode);
        Ok(Transport {
            manager,
            set,
            device: found,
            run_loop,
            rx,
            scheduled: true,
            product,
            manufacturer,
        })
    }
}

/// 系统里现在有没有 `vid:pid` 的 HID 设备（**只枚举、不打开**；`zl probe list` 用）。
///
/// 与 [`Transport::open`] 的区别：这里不 `IOHIDDeviceOpen`，所以不会和正在跑的下载工具
/// 抢设备，也不会改变任何状态。枚举失败（管理器起不来）按"不在"处理 —— 调用方拿到的是
/// `false`，而真正的动作会走 `open` 并**点名**失败原因。
pub fn present(vid: u16, pid: u16) -> bool {
    // SAFETY: 与 `try_open` 相同的 CoreFoundation 记账规则：Create/Copy 出来的引用各释放一次，
    // 且所有指针在本函数返回前都有效。
    unsafe { enumerate(vid, pid) }
}

unsafe fn enumerate(vid: u16, pid: u16) -> bool {
    // SAFETY: 见 `present`；每个 Create/Copy 都有对应的 CFRelease。
    unsafe {
        let manager = IOHIDManagerCreate(std::ptr::null(), HID_OPTIONS_NONE);
        if manager.is_null() {
            return false;
        }
        IOHIDManagerSetDeviceMatching(manager, std::ptr::null());
        if IOHIDManagerOpen(manager, HID_OPTIONS_NONE) != 0 {
            CFRelease(manager);
            return false;
        }
        let vendor_key = cfstr("VendorID");
        let product_key = cfstr("ProductID");
        let set = IOHIDManagerCopyDevices(manager);
        let mut found = false;
        if !set.is_null() {
            let count = CFSetGetCount(set);
            if count > 0 {
                let mut devices: Vec<*const c_void> = vec![std::ptr::null(); count as usize];
                CFSetGetValues(set, devices.as_mut_ptr());
                for d in devices {
                    let d = d.cast_mut();
                    if d.is_null() {
                        continue;
                    }
                    if prop_int(d, vendor_key) == Some(i32::from(vid))
                        && prop_int(d, product_key) == Some(i32::from(pid))
                    {
                        found = true;
                        break;
                    }
                }
            }
            CFRelease(set);
        }
        for k in [vendor_key, product_key] {
            if !k.is_null() {
                CFRelease(k);
            }
        }
        IOHIDManagerClose(manager, HID_OPTIONS_NONE);
        CFRelease(manager);
        found
    }
}
