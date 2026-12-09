/*
 * probe-stc-usb-isp —— STC8H8K64U 板载 USB-ISP 的**只读**可行性探测。
 *
 * 为什么要有它
 * ------------
 * 这块板唯一的下载口是板载 USB-ISP（Mac 上枚举成 USB 设备 `USB-ISP`，**没有**
 * `/dev/cu.*`）。串口 ISP 那条路在这台机器上真板不通（见 `crates/zl-stc-isp`），
 * 所以先要回答一个更小的问题：**这个 USB 设备能不能被我们自己的代码打开**。
 *
 * 本程序只做三件事，**没有** erase / write / options 命令（一个字节都不发）：
 *   1. 用 libusb 读设备/配置/接口/端点描述符（只读，不打开设备也能读）；
 *   2. 用 IOKit IOHIDManager 枚举 HID 设备、按 VID/PID 找到它、读字符串描述符；
 *   3. 如果给了 `--init`：打开 HID，发**一帧** INIT（`46 B9 6A 00 07 00 71 16`，
 *      后补 0x00 到 64 字节），读一帧应答并解码芯片 ID / 版本 / IRC 频率。
 *
 * 协议出处（**不是**猜的）
 * ------------------------
 * - STC8H 手册 §5.1.2（`packages/chip/stc/stc8h8k64u/vendor/STC8H-manual-cn.pdf`，
 *   印刷页 128 = PDF 页 150）原文：「现在 STC 的带硬件 USB 的 MCU 支持用硬件 USB
 *   下载，因为用的是 **USB-HID 通信协议，不需要安装任何驱动**」「等待 STC-ISP 下载
 *   软件中自动识别出 **STC USB Writer (HID1)**」。
 * - 帧格式与命令码来自公开实现 `stc8usb.py`（Stefan Wagner / wagiminator，MIT）：
 *   `https://github.com/wagiminator/MCU-Flash-Tools` 的 `stc8usb.py`（v0.2，
 *   SHA-256 `3490bc647f7da238ebfcdc60128377fb4e2a483450f1094a31b736441bc1f4b7`）。
 *   它声明 VID `0x34BF` / PID `0x1001`、HID 64 字节报告。
 * - STC 官方只公开了 **VID 0x34BF**（USB-IF 分配，十进制 13503；见手册 PDF 页 930），
 *   **bootloader 的 PID 与主机侧帧格式官方没有公开** —— 这一点必须如实写。
 *
 * 用法
 * ----
 *   probe-stc-usb-isp                 # 列 HID + 转储描述符 + 不打开（默认安全）
 *   probe-stc-usb-isp --init          # 再打开 HID、发一帧 INIT、读应答
 *   probe-stc-usb-isp --handshake     # INIT + BAUD_SET(dummy) + BAUD_CHECK（都来自上面那份公开实现）
 *   probe-stc-usb-isp --vid 0x34bf --pid 0x1001
 *   probe-stc-usb-isp --any           # 只按 VID 匹配（PID 未知时用）
 *
 * 退出码：0=成功；2=用法/构建；3=没找到设备；4=打开失败；5=打开成功但无应答。
 *
 * 依赖：macOS 自带的 IOKit / CoreFoundation，以及本机**已存在**的 libusb-1.0
 * （Homebrew：/opt/homebrew）。不联网、不装任何东西。若 libusb 头不存在，
 * 仍可用包装脚本里的 `ioreg` 纯文本路径。
 */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

#include <CoreFoundation/CoreFoundation.h>
#include <IOKit/hid/IOHIDManager.h>
#include <IOKit/hid/IOHIDKeys.h>
#include <IOKit/IOReturn.h>

#include <libusb-1.0/libusb.h>

#define STC_VID_DEFAULT 0x34BF
#define STC_PID_DEFAULT 0x1001
#define HID_REPORT_SIZE 64

/* ---- 帧常量（出自 stc8usb.py v0.2） ---- */
#define STC_PREFIX 0x46
#define STC_BREAK 0x5A
#define STC_SUFFIX 0x16
#define STC_TX_CODE 0x6A
#define STC_RX_CODE 0x68
#define STC_CMD_INIT 0x00
#define STC_CMD_BAUD_SET 0x01
#define STC_CMD_BAUD_CHECK 0x05

static const unsigned char kInitFrame[9] = {0x46, 0xB9, 0x6A, 0x00, 0x07,
                                            0x00, 0x00, 0x71, 0x16};

static void hex_dump(const char *tag, const unsigned char *p, size_t n);
static size_t build_frame(unsigned char *out, const unsigned char *data,
                          size_t n);

/* ------------------------------------------------------------------ */
/* 小工具                                                              */
/* ------------------------------------------------------------------ */

static long cf_int(IOHIDDeviceRef dev, CFStringRef key, long dflt) {
  CFTypeRef v = IOHIDDeviceGetProperty(dev, key);
  if (v == NULL || CFGetTypeID(v) != CFNumberGetTypeID()) return dflt;
  long out = dflt;
  if (!CFNumberGetValue((CFNumberRef)v, kCFNumberLongType, &out)) return dflt;
  return out;
}

static void cf_str(IOHIDDeviceRef dev, CFStringRef key, char *buf, size_t n) {
  buf[0] = '\0';
  CFTypeRef v = IOHIDDeviceGetProperty(dev, key);
  if (v == NULL || CFGetTypeID(v) != CFStringGetTypeID()) return;
  CFStringGetCString((CFStringRef)v, buf, (CFIndex)n, kCFStringEncodingUTF8);
}

static const char *endpoint_type(uint8_t attr) {
  switch (attr & 0x03) {
    case 0: return "control";
    case 1: return "isochronous";
    case 2: return "bulk";
    case 3: return "interrupt";
    default: return "?";
  }
}

static const char *io_return_text(IOReturn r) {
  switch (r) {
    case kIOReturnSuccess: return "success";
    case kIOReturnNotPermitted: return "kIOReturnNotPermitted（权限/沙箱）";
    case kIOReturnExclusiveAccess: return "kIOReturnExclusiveAccess（被别的进程独占）";
    case kIOReturnNotOpen: return "kIOReturnNotOpen（还没打开）";
    case kIOReturnUnsupported: return "kIOReturnUnsupported";
    case kIOReturnNoDevice: return "kIOReturnNoDevice（设备已拔掉）";
    case kIOReturnBadArgument: return "kIOReturnBadArgument";
    case kIOReturnNoResources: return "kIOReturnNoResources";
    default: return "见 IOReturn.h";
  }
}

/* 帧自检：不碰设备也能证明 INIT 帧的 8 个字节算对了（与公开实现逐字节一致）。 */
static int frame_self_test(void) {
  unsigned char f[HID_REPORT_SIZE];
  memset(f, 0, sizeof(f));
  size_t n = build_frame(f, (const unsigned char[]){STC_CMD_INIT}, 1);
  int ok = (n == sizeof(kInitFrame)) && memcmp(f, kInitFrame, n) == 0;
  printf("INIT 帧自检：%s（算出 %zu 字节）\n", ok ? "通过" : "**不一致**", n);
  hex_dump("  帧 ", f, n);
  return ok ? 0 : 2;
}

static void hex_dump(const char *tag, const unsigned char *p, size_t n) {
  printf("%s", tag);
  for (size_t i = 0; i < n; i++) {
    if (i && i % 16 == 0) printf("\n%*s", (int)strlen(tag), "");
    printf("%02X ", p[i]);
  }
  printf("\n");
}

/* ------------------------------------------------------------------ */
/* 第 1 部分：libusb 描述符转储（不打开设备也能读）                    */
/* ------------------------------------------------------------------ */

static int usb_dump_descriptors(int vid, int pid, int any_pid) {
  libusb_context *ctx = NULL;
  if (libusb_init(&ctx) != 0) {
    fprintf(stderr, "libusb_init 失败\n");
    return 2;
  }
  libusb_device **list = NULL;
  ssize_t n = libusb_get_device_list(ctx, &list);
  if (n < 0) {
    fprintf(stderr, "libusb_get_device_list 失败\n");
    libusb_exit(ctx);
    return 2;
  }

  int found = 0;
  for (ssize_t i = 0; i < n; i++) {
    struct libusb_device_descriptor d;
    if (libusb_get_device_descriptor(list[i], &d) != 0) continue;
    if (d.idVendor != (uint16_t)vid) continue;
    if (!any_pid && d.idProduct != (uint16_t)pid) {
      printf("注意：VID 匹配但 PID=0x%04X 不等于 0x%04X，仍然 dump（真实 PID 可能就是它）\n",
             d.idProduct, pid);
    }
    found++;

    printf("== USB 设备 ==\n");
    printf("总线/地址        : %u / %u\n", libusb_get_bus_number(list[i]),
           libusb_get_device_address(list[i]));
    printf("bcdUSB           : 0x%04X\n", d.bcdUSB);
    printf("idVendor         : 0x%04X\n", d.idVendor);
    printf("idProduct        : 0x%04X\n", d.idProduct);
    printf("bcdDevice        : 0x%04X\n", d.bcdDevice);
    printf("bDeviceClass     : 0x%02X\n", d.bDeviceClass);
    printf("bDeviceSubClass  : 0x%02X\n", d.bDeviceSubClass);
    printf("bDeviceProtocol  : 0x%02X\n", d.bDeviceProtocol);
    printf("bMaxPacketSize0  : %u\n", d.bMaxPacketSize0);
    printf("bNumConfigurations: %u\n", d.bNumConfigurations);
    printf("iManufacturer=%u iProduct=%u iSerialNumber=%u\n", d.iManufacturer,
           d.iProduct, d.iSerialNumber);

    /* 字符串描述符：需要句柄（只读，不 claim 接口） */
    libusb_device_handle *h = NULL;
    int opened = (libusb_open(list[i], &h) == 0 && h != NULL);
    printf("libusb_open      : %s\n", opened ? "可以打开（仅用于读字符串）" : "打不开（描述符仍已读到）");
    if (opened) {
      char s[256];
      if (d.iManufacturer && libusb_get_string_descriptor_ascii(
                                  h, d.iManufacturer, (unsigned char *)s,
                                  sizeof(s)) > 0)
        printf("  iManufacturer  : \"%s\"\n", s);
      if (d.iProduct && libusb_get_string_descriptor_ascii(
                            h, d.iProduct, (unsigned char *)s, sizeof(s)) > 0)
        printf("  iProduct       : \"%s\"\n", s);
      if (d.iSerialNumber && libusb_get_string_descriptor_ascii(
                                 h, d.iSerialNumber, (unsigned char *)s,
                                 sizeof(s)) > 0)
        printf("  iSerialNumber  : \"%s\"\n", s);
    }

    for (uint8_t ci = 0; ci < d.bNumConfigurations; ci++) {
      struct libusb_config_descriptor *cfg = NULL;
      if (libusb_get_config_descriptor(list[i], ci, &cfg) != 0) continue;
      printf("\n-- 配置 %u --\n", cfg->bConfigurationValue);
      printf("wTotalLength     : %u\n", cfg->wTotalLength);
      printf("bNumInterfaces   : %u\n", cfg->bNumInterfaces);
      printf("bmAttributes     : 0x%02X\n", cfg->bmAttributes);
      printf("bMaxPower        : %u mA\n", (unsigned)cfg->MaxPower * 2);

      for (uint8_t ii = 0; ii < cfg->bNumInterfaces; ii++) {
        const struct libusb_interface *itf = &cfg->interface[ii];
        for (int ai = 0; ai < itf->num_altsetting; ai++) {
          const struct libusb_interface_descriptor *id = &itf->altsetting[ai];
          printf("\n   接口 %u 备用设置 %u\n", id->bInterfaceNumber,
                 id->bAlternateSetting);
          printf("     bInterfaceClass    : 0x%02X  (%s)\n", id->bInterfaceClass,
                 id->bInterfaceClass == 3 ? "HID" : "非 HID");
          printf("     bInterfaceSubClass : 0x%02X\n", id->bInterfaceSubClass);
          printf("     bInterfaceProtocol : 0x%02X\n", id->bInterfaceProtocol);
          printf("     bNumEndpoints      : %u\n", id->bNumEndpoints);
          for (uint8_t ei = 0; ei < id->bNumEndpoints; ei++) {
            const struct libusb_endpoint_descriptor *ep = &id->endpoint[ei];
            printf("     端点 0x%02X  %s  %s  wMaxPacketSize=%u  bInterval=%u\n",
                   ep->bEndpointAddress,
                   (ep->bEndpointAddress & 0x80) ? "IN（设备→主机）" : "OUT（主机→设备）",
                   endpoint_type(ep->bmAttributes),
                   (unsigned)(ep->wMaxPacketSize & 0x7FF), ep->bInterval);
          }
        }
      }
      libusb_free_config_descriptor(cfg);
    }
    if (opened) libusb_close(h);
    printf("\n");
  }

  libusb_free_device_list(list, 1);
  libusb_exit(ctx);
  if (!found) {
    printf("未找到 VID 0x%04X 的设备（当前没有接入；PID 0x%04X 只是公开实现的声明，"
           "不匹配也会照样 dump）。\n", vid, pid);
  }
  return found ? 0 : 3;
}

/* ------------------------------------------------------------------ */
/* 第 2 部分：IOHID 枚举                                                */
/* ------------------------------------------------------------------ */

static void hid_list_all(int vid, int pid, int any_pid) {
  IOHIDManagerRef mgr = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
  if (mgr == NULL) {
    fprintf(stderr, "IOHIDManagerCreate 失败\n");
    return;
  }
  IOHIDManagerSetDeviceMatching(mgr, NULL);
  IOReturn r = IOHIDManagerOpen(mgr, kIOHIDOptionsTypeNone);
  if (r != kIOReturnSuccess) {
    printf("IOHIDManagerOpen => 0x%08X（%s）\n", r, io_return_text(r));
    CFRelease(mgr);
    return;
  }
  CFSetRef set = IOHIDManagerCopyDevices(mgr);
  CFIndex count = set ? CFSetGetCount(set) : 0;
  printf("IOHID 设备总数：%ld（只打印 VID=0x%04X 的条目）\n", (long)count, vid);
  if (set != NULL) {
    const void **arr = calloc((size_t)count, sizeof(void *));
    if (arr != NULL) {
      CFSetGetValues(set, arr);
      for (CFIndex i = 0; i < count; i++) {
        IOHIDDeviceRef d = (IOHIDDeviceRef)arr[i];
        long v = cf_int(d, CFSTR(kIOHIDVendorIDKey), -1);
        long p = cf_int(d, CFSTR(kIOHIDProductIDKey), -1);
        if (v != vid) continue;
        if (!any_pid && p != pid) {
          printf("  （PID 0x%04lX 与 0x%04X 不同，仍列出）\n", p, pid);
        }
        char prod[256], man[256], ser[256], transport[64];
        cf_str(d, CFSTR(kIOHIDProductKey), prod, sizeof(prod));
        cf_str(d, CFSTR(kIOHIDManufacturerKey), man, sizeof(man));
        cf_str(d, CFSTR(kIOHIDSerialNumberKey), ser, sizeof(ser));
        cf_str(d, CFSTR(kIOHIDTransportKey), transport, sizeof(transport));
        printf("  HID %04lX:%04lX  usagePage=0x%lX usage=0x%lX  "
               "in=%ld out=%ld  transport=%s\n",
               v, p, cf_int(d, CFSTR(kIOHIDPrimaryUsagePageKey), -1),
               cf_int(d, CFSTR(kIOHIDPrimaryUsageKey), -1),
               cf_int(d, CFSTR(kIOHIDMaxInputReportSizeKey), -1),
               cf_int(d, CFSTR(kIOHIDMaxOutputReportSizeKey), -1), transport);
        printf("      product=\"%s\"  manufacturer=\"%s\"  serial=\"%s\"\n",
               prod, man, ser);
      }
      free(arr);
    }
    CFRelease(set);
  }
  IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
  CFRelease(mgr);
}

/* ------------------------------------------------------------------ */
/* 第 3 部分：打开 HID、发 INIT、读应答                                  */
/* ------------------------------------------------------------------ */

typedef struct {
  int got;
  CFIndex len;
  unsigned char data[HID_REPORT_SIZE];
} report_ctx;

static void input_report_cb(void *context, IOReturn result, void *sender,
                            IOHIDReportType type, uint32_t report_id,
                            uint8_t *report, CFIndex report_length) {
  (void)sender;
  (void)type;
  (void)report_id;
  report_ctx *c = (report_ctx *)context;
  if (result != kIOReturnSuccess) return;
  if (report_length < 0 || report_length > HID_REPORT_SIZE) return;
  memcpy(c->data, report, (size_t)report_length);
  c->len = report_length;
  c->got = 1;
}

static size_t build_frame(unsigned char *out, const unsigned char *data,
                          size_t n) {
  size_t size = n + 6;
  unsigned parity =
      STC_TX_CODE + ((size >> 8) & 0xFF) + (size & 0xFF);
  for (size_t i = 0; i < n; i++) parity += data[i];
  size_t k = 0;
  out[k++] = STC_PREFIX;
  out[k++] = (unsigned char)(STC_PREFIX ^ 0xFF);
  out[k++] = STC_TX_CODE;
  out[k++] = (unsigned char)((size >> 8) & 0xFF);
  out[k++] = (unsigned char)(size & 0xFF);
  memcpy(out + k, data, n);
  k += n;
  out[k++] = (unsigned char)((parity >> 8) & 0xFF);
  out[k++] = (unsigned char)(parity & 0xFF);
  out[k++] = STC_SUFFIX;
  return k;
}

static int hid_send_recv(IOHIDDeviceRef dev, const unsigned char *payload,
                         size_t n, report_ctx *rx, const char *label) {
  unsigned char frame[HID_REPORT_SIZE];
  memset(frame, 0, sizeof(frame));
  size_t flen = build_frame(frame, payload, n);
  printf("\n-- 发送 %s（%zu 字节帧，补 0x00 到 %d 字节）--\n", label, flen,
         HID_REPORT_SIZE);
  hex_dump("  TX ", frame, HID_REPORT_SIZE);

  IOReturn r = IOHIDDeviceSetReport(dev, kIOHIDReportTypeOutput, 0, frame,
                                    HID_REPORT_SIZE);
  printf("IOHIDDeviceSetReport => 0x%08X（%s）\n", r, io_return_text(r));
  if (r != kIOReturnSuccess) return 4;

  rx->got = 0;
  rx->len = 0;
  CFAbsoluteTime deadline = CFAbsoluteTimeGetCurrent() + 1.0;
  while (!rx->got && CFAbsoluteTimeGetCurrent() < deadline) {
    CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.05, false);
  }
  if (!rx->got) {
    printf("1.0 s 内没有收到输入报告（打开成功，但设备未应答）\n");
    return 5;
  }
  printf("收到 %ld 字节：\n", (long)rx->len);
  hex_dump("  RX ", rx->data, (size_t)rx->len);
  return 0;
}

static void decode_init_reply(const report_ctx *rx) {
  const unsigned char *b = rx->data;
  if (rx->len < 6) {
    printf("应答太短，无法解析\n");
    return;
  }
  size_t size = ((size_t)b[3] << 8) | b[4];
  printf("应答帧：前缀 %02X %02X，code %02X（期望 %02X），size=%zu，suffix %02X\n",
         b[0], b[1], b[2], STC_RX_CODE, size, b[rx->len - 1]);
  if (b[0] != STC_PREFIX || b[1] != (STC_PREFIX ^ 0xFF) || b[2] != STC_RX_CODE) {
    printf("  警告：应答前缀/命令码不符合 stc8usb.py 的约定\n");
  }
  if (size < 6 || size > (size_t)rx->len) {
    printf("  size 字段超出实际长度，停止解析\n");
    return;
  }
  const unsigned char *p = b + 5;
  size_t plen = size - 6;
  printf("  载荷长度 = %zu\n", plen);
  if (plen >= 5) {
    unsigned long fosc = ((unsigned long)p[1] << 24) | ((unsigned long)p[2] << 16) |
                         ((unsigned long)p[3] << 8) | p[4];
    printf("  FOSC（USER-IRC 频率）: %lu Hz%s\n", fosc,
           fosc == 0xFFFFFFFFUL ? "（未校准）" : "");
  }
  if (plen >= 18) printf("  版本字节 p[17] = 0x%02X，p[18] = '%c'\n", p[17], p[18]);
  if (plen >= 22) {
    unsigned chip = ((unsigned)p[20] << 8) | p[21];
    const char *name = "未知（不在 stc8usb.py 的 5 个型号表里）";
    switch (chip) {
      case 0xF781: name = "STC8H8K16U"; break;
      case 0xF782: name = "STC8H8K32U"; break;
      case 0xF783: name = "STC8H8K60U"; break;
      case 0xF784: name = "STC8H8K64U"; break;
      case 0xF785: name = "STC8H8K48U"; break;
    }
    printf("  芯片 ID = 0x%04X（%s）\n", chip, name);
  }
}

static int hid_probe(int vid, int pid, int any_pid, int do_init,
                     int do_handshake) {
  IOHIDManagerRef mgr = IOHIDManagerCreate(kCFAllocatorDefault, kIOHIDOptionsTypeNone);
  if (mgr == NULL) return 2;
  IOHIDManagerSetDeviceMatching(mgr, NULL);
  IOReturn r = IOHIDManagerOpen(mgr, kIOHIDOptionsTypeNone);
  if (r != kIOReturnSuccess) {
    printf("IOHIDManagerOpen => 0x%08X（%s）\n", r, io_return_text(r));
    CFRelease(mgr);
    return 4;
  }

  IOHIDDeviceRef target = NULL;
  IOHIDDeviceRef fallback = NULL;
  long fallback_pid = -1;
  CFSetRef set = IOHIDManagerCopyDevices(mgr);
  CFIndex count = set ? CFSetGetCount(set) : 0;
  const void **arr = calloc((size_t)count, sizeof(void *));
  if (set != NULL && arr != NULL) {
    CFSetGetValues(set, arr);
    for (CFIndex i = 0; i < count; i++) {
      IOHIDDeviceRef d = (IOHIDDeviceRef)arr[i];
      long v = cf_int(d, CFSTR(kIOHIDVendorIDKey), -1);
      long p = cf_int(d, CFSTR(kIOHIDProductIDKey), -1);
      if (v != vid) continue;
      if (any_pid || p == pid) {
        target = d;
        break;
      }
      if (fallback == NULL) {
        fallback = d;
        fallback_pid = p;
      }
    }
  }
  if (target == NULL && fallback != NULL) {
    target = fallback;
    printf("注意：没有 PID 0x%04X，改用 VID 0x%04X 匹配到的 PID 0x%04lX（只读打开，不写）\n",
           pid, vid, fallback_pid);
  }
  if (target == NULL) {
    printf("IOHID 里没有 VID 0x%04X%s 的设备：当前未接入。\n", vid,
           any_pid ? "" : " / PID 0x1001");
    free(arr);
    if (set) CFRelease(set);
    IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
    CFRelease(mgr);
    return 3;
  }

  printf("\n== 找到目标 HID 设备，尝试打开 ==\n");
  r = IOHIDDeviceOpen(target, kIOHIDOptionsTypeNone);
  printf("IOHIDDeviceOpen => 0x%08X（%s）\n", r, io_return_text(r));
  if (r != kIOReturnSuccess) {
    printf("结论：**打不开**。错误原文：IOReturn 0x%08X %s\n", r,
           io_return_text(r));
    free(arr);
    if (set) CFRelease(set);
    IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
    CFRelease(mgr);
    return 4;
  }

  if (do_init) {
    report_ctx rx;
    memset(&rx, 0, sizeof(rx));
    IOHIDDeviceRegisterInputReportCallback(target, rx.data, HID_REPORT_SIZE,
                                           input_report_cb, &rx);
    IOHIDDeviceScheduleWithRunLoop(target, CFRunLoopGetCurrent(),
                                   kCFRunLoopDefaultMode);

    int rc = hid_send_recv(target, (const unsigned char[]){STC_CMD_INIT}, 1, &rx,
                           "INIT(0x00)");
    if (rc == 0) decode_init_reply(&rx);

    if (rc == 0 && do_handshake) {
      /* BAUD_SET：stc8usb.py 里是 dummy（0x80），非破坏性 */
      unsigned char baud_set[8] = {STC_CMD_BAUD_SET, 0, 0, 0, 0, 0, 0, 0x80};
      rc = hid_send_recv(target, baud_set, sizeof(baud_set), &rx, "BAUD_SET(0x01)");
      if (rc == 0) {
        unsigned char baud_chk[5] = {STC_CMD_BAUD_CHECK, 0, 0, 0x5A, 0xA5};
        rc = hid_send_recv(target, baud_chk, sizeof(baud_chk), &rx,
                           "BAUD_CHECK(0x05)");
      }
    }

    IOHIDDeviceUnscheduleFromRunLoop(target, CFRunLoopGetCurrent(),
                                     kCFRunLoopDefaultMode);
    IOHIDDeviceClose(target, kIOHIDOptionsTypeNone);
    free(arr);
    if (set) CFRelease(set);
    IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
    CFRelease(mgr);
    return rc;
  }

  printf("（没有给 --init，所以只验证了“能打开”，一个字节都没发）\n");
  IOHIDDeviceClose(target, kIOHIDOptionsTypeNone);
  free(arr);
  if (set) CFRelease(set);
  IOHIDManagerClose(mgr, kIOHIDOptionsTypeNone);
  CFRelease(mgr);
  return 0;
}

/* ------------------------------------------------------------------ */

static void usage(const char *argv0) {
  fprintf(stderr,
          "用法：%s [--vid 0x34bf] [--pid 0x1001] [--any] [--init] "
          "[--handshake] [--no-descriptors]\n"
          "  --init       打开 HID 并发一帧 INIT(0x00)（只读识别，不擦不写）\n"
          "  --handshake  再发 BAUD_SET/BAUD_CHECK（同样来自 stc8usb.py）\n"
          "  --any        只按 VID 匹配，PID 未知时用\n",
          argv0);
}

int main(int argc, char **argv) {
  int vid = STC_VID_DEFAULT;
  int pid = STC_PID_DEFAULT;
  int any_pid = 0;
  int do_init = 0;
  int do_handshake = 0;
  int do_desc = 1;

  for (int i = 1; i < argc; i++) {
    if (!strcmp(argv[i], "--vid") && i + 1 < argc) {
      vid = (int)strtol(argv[++i], NULL, 16);
    } else if (!strcmp(argv[i], "--pid") && i + 1 < argc) {
      pid = (int)strtol(argv[++i], NULL, 16);
    } else if (!strcmp(argv[i], "--any")) {
      any_pid = 1;
    } else if (!strcmp(argv[i], "--init")) {
      do_init = 1;
    } else if (!strcmp(argv[i], "--handshake")) {
      do_init = 1;
      do_handshake = 1;
    } else if (!strcmp(argv[i], "--no-descriptors")) {
      do_desc = 0;
    } else if (!strcmp(argv[i], "-h") || !strcmp(argv[i], "--help")) {
      usage(argv[0]);
      return 0;
    } else {
      fprintf(stderr, "未知参数：%s\n", argv[i]);
      usage(argv[0]);
      return 2;
    }
  }

  printf("目标：VID 0x%04X  PID %s\n\n", vid,
         any_pid ? "（任意）" : "0x1001（可用 --pid 覆盖）");
  frame_self_test();
  printf("\n");

  printf("===== 1. libusb 描述符（只读；不 claim 接口）=====\n");
  int desc_rc = do_desc ? usb_dump_descriptors(vid, pid, any_pid) : 3;

  printf("\n===== 2. IOHID 枚举 =====\n");
  hid_list_all(vid, pid, any_pid);

  printf("\n===== 3. 打开与握手 =====\n");
  int rc = hid_probe(vid, pid, any_pid, do_init, do_handshake);
  if (rc == 0 && !do_init) {
    printf("结论：**能打开**（未发字节）。\n");
  } else if (rc == 0) {
    printf("结论：**能打开且有应答**。\n");
  } else if (rc == 3 && desc_rc == 3) {
    printf("结论：设备未接入，无法判定。\n");
  } else if (rc == 3 && desc_rc == 0) {
    printf("结论：设备在、描述符读到了，但它没有作为 IOHID 设备出现"
           "（可能不是 HID 类，或被别的进程独占）。\n");
  }
  return rc;
}
