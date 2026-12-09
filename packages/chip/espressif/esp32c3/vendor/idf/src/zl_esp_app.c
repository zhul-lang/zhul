// 把 ZL 程序的 `main()` 接到 esp-idf 的启动链上（**本仓库自写**）。
//
// 谁调用 `app_main`：`components/esp_system/startup.c` 的 `esp_startup_start_app()` 里
// 建出 main task，task 函数第一句就是 `app_main()`（IDF v5.1.4，见
// `components/esp_system/startup.c` 与 `port/cpu_start.c` 的 `call_start_cpu0`）。
// 所以：**ELF 的入口是 IDF 的 `call_start_cpu0`（链接脚本 `ENTRY(call_start_cpu0)`）**，
// ZL 的 `main` 变成 `app_main` 的被调用方 —— 这样 heap / 中断 / esp_timer / FreeRTOS
// 调度器 / PHY 这些初始化全都走 IDF 自己的序列，我们不重写、也不猜。
//
// 同时补两个启动链要用、但本构建不启用对应特性的入口（见每个函数的注释）。
//
// 用到 ROM 的 `esp_rom_printf`：声明在 `vendor/idf/include/esp_rom/include/esp_rom_sys.h`
// （路径由 `idf.toml` 的 `include_dirs_file` 提供）。
#include "esp_rom_sys.h"

// cgen 生成的入口叫 `zl_main`（它再调各个 ZL 函数；名字见 `crates/zl-cgen` 的
// `zl_main` 一节 —— 语言层的 `fn main` 在 C 侧是 `zl_fn_main`，包一层的 `zl_main`
// 负责外设初始化与任务调度）。
int zl_main(void);

// 最早的一行输出：**在 `zl_main`（外设初始化、WiFi 初始化）之前**，直接写 USB-C 口的
// 内置 USB Serial/JTAG。两个目的：
//   ① 把「程序没跑起来」与「跑起来了但控制台不对」分开 —— 这一行出现就说明 IDF 的
//      `call_start_cpu0` → 调度器 → main task → `app_main` 这条链通了；
//   ② 这一板（合宙 AirM2M CORE ESP32-C3）的 USB 只接内置 USB Serial/JTAG，UART0 引到
//      排针，所以控制台必须走 USB —— 实现与逐条出处见芯片包 `registers.c` 的
//      「内置 USB Serial/JTAG（USB-C 口）」一节。
#if defined(CONFIG_ESP_CONSOLE_USB_SERIAL_JTAG_ENABLED)
void zl_usb_console_write(const char *s, unsigned n);

static void zl_boot_banner(void)
{
    static const char line[] =
        "ZL: boot ok (app_main reached; console = USB Serial/JTAG)\r\n";
    // 长度用 sizeof：不依赖 strlen（本构建的 libc 是自写的，少一条依赖少一处风险）
    zl_usb_console_write(line, (unsigned)(sizeof line - 1u));
    // 同一行再走一遍 **ROM 自己的 printf**：这条路的输出通道由 ROM 决定（本板 ROM 的
    // `UARTDEV_BUF_NO=3` = 内置 USB Serial/JTAG，`zl probe` 在识别阶段读到过这个值），
    // 与上面那段**我们自己写寄存器**的实现是两条独立的路。哪条通、哪条不通，
    // 由此一眼分开（ROM 的 `ets_printf` 在 `g_uart_print`/`g_usb_print` 都开着时两边都写，
    // 这两个标志由归档里的 `esp_rom_install_uart_printf()` 置真 —— 见
    // esp-idf v5.1.4 `components/esp_rom/patches/esp_rom_sys.c:24-33`）。
    esp_rom_printf("ZL: boot ok (esp_rom_printf, ROM console)\r\n");
}
#else
static void zl_boot_banner(void) {}
#endif

void app_main(void)
{
    // **第一件事：关掉 IDF 启动链留下的看门狗。**
    // ZL 的真机档把 CPU 整个交给 `zl_main` 的超级循环（不建 FreeRTOS 任务、不喂 INT WDT），
    // 而 IDF 的 `CONFIG_ESP_INT_WDT_TIMEOUT_MS = 300`（见 vendor/idf/sdkconfig.h）会让它
    // 300 ms 后 panic 并软复位 —— 真板原始字节见 docs/15 §S51。实现与逐条出处见芯片包
    // `registers.c` 的「关掉 IDF 启动链留下的看门狗」一节。
    void zl_chip_disable_watchdogs(void);
    zl_chip_disable_watchdogs();
    zl_boot_banner();
    (void)zl_main();
}

// `CONFIG_VFS_SUPPORT_IO=y` ⇒ `startup.c:310-311` 会
// `esp_err_t vfs_err = esp_vfs_console_register(); assert(vfs_err == ESP_OK);`。
// **本构建不注册 vfs 终端**（标准输出是 `zl_esp_libc.c` 里那条路：写 UART0 的数据
// 寄存器 + 镜像一份到内置 USB Serial/JTAG），
// 所以返回 ESP_OK 只是让启动链的断言过 —— `/dev/console` 并不存在。
int esp_vfs_console_register(void) { return 0; }

// `CONFIG_ESP_COREDUMP_ENABLE` 关掉时这两个符号不该被引用（panic.c 里受宏保护），
// 但预编译归档里那份是开着的 ⇒ 补空壳。**不产生 coredump**（如实登记）。
int esp_core_dump_init(void) { return 0; }
int esp_core_dump_write(void *a, void *b)
{
    (void)a;
    (void)b;
    return 0;
}
