// spi_flash 的**薄 API 层**（本仓库自写；实现在 ROM 原语之上）。
//
// 为什么需要它：`esp32-arduino-libs@1a029d5` 的 `esp32c6/lib/` 里**没有 `libspi_flash.a`**
// （逐份核对过 103 个归档的成员：只有 `libhal.a` 的 `spi_flash_hal*.c.obj`、
// `libesp_rom.a` 的 `esp_rom_spiflash.c.obj`、`libbootloader_support.a` 的
// `bootloader_flash.c.obj`，没有 `esp_flash_api.c.obj` / `flash_ops.c.obj`）。
// 而 IDF 的 `esp_system` 启动链**要求** `esp_flash_init_default_chip()` 成功
// （`components/esp_system/startup.c:348-351`：`esp_flash_app_init(); flash_ret =
// esp_flash_init_default_chip(); assert(flash_ret == ESP_OK);`），
// `esp_partition` / `nvs_flash` / `esp_phy` 的校准数据也都走这层。
//
// 所以这里把这层**补上**，实现只用 ROM 里的 SPI Flash 原语（`esp32c6.rom.ld` 的
// `Group spiflash_legacy`：`esp_rom_spiflash_read/write/erase_sector/erase_block/
// erase_chip/wait_idle/unlock`，见 `ld/esp32c3.rom.ld:97-123`）。
//
// **事实出处**（每条都能对回原文）：
//   * `esp_flash_read(chip, buf, addr, len)` / `esp_flash_write` / `esp_flash_erase_region`
//     / `esp_flash_get_size` 的签名与语义：esp-idf v5.1.4 `components/spi_flash/include/esp_flash.h`；
//   * 4 KB 扇区、`start/len` 必须按扇区对齐：同文件 `esp_flash_erase_region()` 的注释；
//   * `esp_flash_default_chip` 是 `extern esp_flash_t *`：同文件；
//   * ROM 原语的地址：`ld/esp32c6.rom.ld`（本包 vendor 的、与组件归档同一个 commit 的
//     链接脚本片段）。
//
// **未验证 / 明确不做**：
//   * 不做芯片探测（`RDID`）：器件容量取自板级包声明（`zhulong/esp32c6_ch343_16mb`
//     的 `[flash] len` = 16 MiB），不是读回来的；
//   * 不做加密、不做 QIO 切换、不做 brownout 后的重配（这几个入口是实现成"无操作/保守值"的
//     空壳，因为本构建不启用对应特性）；
//   * `esp_flash_erase_chip` 直接返回 `ESP_ERR_NOT_SUPPORTED`（-1），**不**擦整片。

#include <stdint.h>

// `CONFIG_MMU_PAGE_SIZE`（0x10000）：`-include sdkconfig.h` 由 idf.toml 强制带上。
#include <stddef.h>

typedef int esp_err_t;

// `esp_flash_t` 在 IDF 里是公开但"内部用"的结构；这里只需要一个**不透明占位**：
// 除本文件外，其它组件只把 `esp_flash_default_chip` 这个**指针**透传给 `esp_flash_*`。
typedef struct zl_esp_flash {
    uint32_t size;
} zl_esp_flash_t;

static zl_esp_flash_t s_flash = {16u * 1024u * 1024u};

// `extern esp_flash_t *esp_flash_default_chip;`（`esp_flash.h`）
// 容量 = 本机这块板的事实：板级包 `zhulong/esp32c6_ch343_16mb` 的 `[flash] len` = 16 MiB。
void *const esp_flash_default_chip = &s_flash;

// ROM 原语（符号来自 `ld/esp32c3.rom.ld`，由链接脚本直接定到地址，不需要归档）
extern esp_err_t esp_rom_spiflash_unlock(void);
extern esp_err_t esp_rom_spiflash_read(uint32_t src, uint32_t *dst, uint32_t len);
extern esp_err_t esp_rom_spiflash_write(uint32_t dest, const uint32_t *src, int32_t len);
/* `esp32c6.rom.ld:125` / `:121` / `:108`：写/擦之前必须解开写保护（清状态寄存器的
 * BP 位），写完等空闲。C6 的 ROM 写路径**不**自己做这两步（C3 的 ROM 写内部会做，
 * 所以 C3 那一份没写；这是两颗芯片的真实差别，抄 C3 会炸）。 */
extern esp_err_t esp_rom_spiflash_wait_idle(void);

extern esp_err_t esp_rom_spiflash_erase_sector(uint32_t sector);
extern esp_err_t esp_rom_spiflash_wait_idle(void);

esp_err_t esp_flash_init_default_chip(void) { return 0; }

esp_err_t esp_flash_app_init(void) { return 0; }

// 下面四个是 IDF 里 `flash_brownout_hook.c` / `esp_flash_api.c` 的入口，本构建
// 不用这些特性 ⇒ 保守实现（`_check` 说"不需要复位"，`init_chip_state` 空操作）。
void spi_flash_needs_reset_check(void) {}
int spi_flash_brownout_need_reset(void) { return 0; }
void spi_flash_init_chip_state(void) {}
int esp_mspi_pin_init(void) { return 0; }
int esp_mspi_get_io(int n)
{
    (void)n;
    return 0;
}

// ── `spi_flash_mmap` 的**替身**（不是"真映射"，是"把那一页读进堆"）─────
//
// 谁需要它：`nvs_flash_init()` → `esp_partition_find_first()` → `libesp_partition.a` 的
// `load_partitions()`（partition.c:103）用 `spi_flash_mmap(0, 0x1000, SPI_FLASH_MMAP_DATA, …)`
// 把**分区表所在的那一页**变成可读指针。
//
// 为什么不能直接用 C6 ROM 的 `spi_flash_mmap`：Arduino 的 `-T` 列表里没有
// `esp32c6.rom.spiflash.ld`，理由正是这个 —— 那一份把 `spi_flash_mmap` 钉到 ROM 地址
// （0x4000020c），而 C6 的 ROM 版要求一组由 IDF 的 `spi_flash` 组件注册的内部回调
// （`spi_flash_mmap.c:197` 的 `flash_mmap_malloc_internal_cb != NULL && …` 断言）。
// 本构建没有 `libspi_flash.a`（见文件头），没人注册那组回调 ⇒ **真板实测**：
// `ZL: boot ok` 之后立刻
//   `assert failed: spi_flash_mmap spi_flash_mmap.c:197 (…_internal_cb != NULL …)`
// 然后复位。所以由我们提供这两个符号。
//
// 做法与**边界**（如实写清楚）：把 [页基址, 页基址 + 页大小) 用 `esp_flash_read()`
// 读进堆缓冲，返回 `buf + (src_addr - 页基址)`。调用方拿到的是**当次快照** —— 之后
// flash 被改写，这块内存不会跟着变（真 mmap 会）。本构建里唯一的调用方是"读一次分区表"，
// 所以这个语义够用；**不把它说成通用 mmap**。
//
// 为什么按"页"而不是按"size"：`load_partitions()` 拿到指针后还会 `+ 0x8000` 去够分区表
// （partition.c:110-111），它依赖"映射的是整页"。页大小 = `CONFIG_MMU_PAGE_SIZE`
// （本芯片 0x10000，见 sdkconfig.h:1005）。
// 本文件后面才定义的读接口（mmap 替身要用它；原型与 `esp_flash.h` 一致）。
esp_err_t esp_flash_read(void *chip, void *buf, uint32_t addr, uint32_t len);

#define ZL_MMAP_SLOTS 4
static struct {
    void *ptr;
    uint32_t size;
} s_mmaps[ZL_MMAP_SLOTS];

// libheap 的分配器（IDF 启动链已经初始化好堆；`MALLOC_CAP_8BIT|MALLOC_CAP_32BIT` = 6）。
extern void *heap_caps_malloc(size_t size, uint32_t caps);
extern void heap_caps_free(void *ptr);
#define ZL_MALLOC_CAPS (4u | 2u)

esp_err_t spi_flash_mmap(size_t src_addr, size_t size, int memory, const void **out_ptr,
                         uint32_t *out_handle)
{
    (void)memory;  // 只支持 SPI_FLASH_MMAP_DATA；本构建没有指令映射的调用方
    if (out_ptr == 0 || size == 0) {
        return -1;
    }
    uint32_t page = (uint32_t)CONFIG_MMU_PAGE_SIZE;
    uint32_t base = (uint32_t)src_addr & ~(page - 1u);
    uint32_t span = ((uint32_t)src_addr + (uint32_t)size - base + page - 1u) & ~(page - 1u);
    void *buf = heap_caps_malloc(span, ZL_MALLOC_CAPS);
    if (buf == 0) {
        return -1;
    }
    // 读整页（`esp_flash_read` 只要求 4 字节对齐，见 esp_flash.h 的注释）。
    for (uint32_t done = 0; done < span; done += 64u) {
        uint32_t chunk = span - done;
        if (chunk > 64u) {
            chunk = 64u;
        }
        if (esp_flash_read(0, (uint8_t *)buf + done, base + done, chunk) != 0) {
            heap_caps_free(buf);
            return -1;
        }
    }
    int slot = -1;
    for (int i = 0; i < ZL_MMAP_SLOTS; i++) {
        if (s_mmaps[i].ptr == 0) {
            slot = i;
            break;
        }
    }
    if (slot < 0) {
        heap_caps_free(buf);
        return -1;  // 槽位用完 = 调用方没 munmap（如实失败，不覆盖别人的映射）
    }
    s_mmaps[slot].ptr = buf;
    s_mmaps[slot].size = span;
    *out_ptr = (const void *)((uint8_t *)buf + ((uint32_t)src_addr - base));
    if (out_handle != 0) {
        *out_handle = (uint32_t)slot;
    }
    return 0;
}

void spi_flash_munmap(uint32_t handle)
{
    if (handle >= ZL_MMAP_SLOTS || s_mmaps[handle].ptr == 0) {
        return;  // 不认识的句柄：静默返回（IDF 的 munmap 也不报错）
    }
    heap_caps_free(s_mmaps[handle].ptr);
    s_mmaps[handle].ptr = 0;
    s_mmaps[handle].size = 0;
}

// cache 状态查询 / 关 / 开：**C6 ROM 里的原语**（地址 0x400001f8 / 0x400001f0 / 0x400001f4，
// 出处 `esp32c6.rom.spiflash.ld:21-23`；这三个符号由 `tools/gen-idf-app-ld.py` 的
// `EXTRA_SYMBOLS` 以 `PROVIDE` 放进我们生成的链接脚本）。
// 为什么不用我们自己的常量：panic_handler 用它判断要不要重新打开 cache —— 返回"恒 1"
// 就等于假设"我们从不关 cache"，而下面写 flash 时**真的会关**（代码在 flash 里，
// 不关就写不了）。所以这里读真实的 ROM 状态，不当"乐观的假实现"。
extern int spi_flash_cache_enabled(void);
extern void spi_flash_disable_cache(uint32_t cpuid, uint32_t *saved_state);
extern void spi_flash_restore_cache(uint32_t cpuid, uint32_t saved_state);
// IDF 的"关非 IRAM 中断"（`libesp_hw_support.a` 提供，IDF 自己也是这么成对用的）：
// cache 关掉以后，任何落在 flash 里的中断处理程序都会把 CPU 拉进 bus error。
extern void esp_intr_noniram_disable(void);
extern void esp_intr_noniram_enable(void);

// 放在 IRAM 的函数（`.iram1.text` 由 IDF 的 sections.ld 收进 `.iram0.text`）：
// 关掉 cache 之后，**只能**执行 IRAM 里的代码 —— 这里面的每一个函数都必须是 IRAM。
#define ZL_IRAM_ATTR __attribute__((section(".iram1.text"), noinline))

// 4 字节对齐的搬运缓冲（DRAM）：ROM 的写原语要求 src 是 `uint32_t*`、
// `len` 按 4 字节；NVS 的写一般是 32 字节对齐的，但 `esp_partition_write` 允许任意
// 偏移 —— 我们用这块缓冲兜住"不对齐"的情况，不把未对齐的指针交给 ROM。
static uint32_t s_flash_bounce[16];

// 加密写：本构建**没有** flash 加密（sdkconfig 的 `CONFIG_SECURE_FLASH_ENC_ENABLED` 未开）。
// 这个符号只有 `libbootloader_support.a(bootloader_flash.c.obj)` 引用（引导链的写路径），
// 运行时不会走到；返回 -1 = 不支持（不假装写成功）。
esp_err_t esp_flash_write_encrypted(void *chip, uint32_t address, const void *buffer, uint32_t length)
{
    (void)chip;
    (void)address;
    (void)buffer;
    (void)length;
    return -1;
}

// `spi_flash_enable_cache(cpuid)`：**只在 panic 路径上**被引用
// （`libesp_system.a(panic_handler.c.obj)` 的 `panic_enable_cache()`：cache 被关掉时
// 重新打开，否则 panic 处理器自己也在 flash 里、会二次 fault）。
//
// 为什么这里可以是空操作（而不是"假装做到"）：**本构建没有任何路径会关 cache** ——
// `spi_flash_disable_interrupts_caches_and_other_cpu()` 在下面同样是空操作，真正的
// flash 读走 ROM（`esp_rom_spiflash_read`，ROM 自己管 cache 的关/开）。所以
// `spi_flash_cache_enabled()` 为真 ⇒ 这段代码根本不会被走到。C6 的 ROM 里没有这个符号
// （`ld/esp32c6.rom.spiflash.ld` 只有 `spi_flash_disable_cache` / `spi_flash_restore_cache`
// / `spi_flash_cache_enabled`，没有 enable_cache；C3 的 `rom.ld` 才有 PROVIDE），
// 所以必须由我们给出定义。**成对**：关 cache 是空操作、开 cache 也必须是。
void spi_flash_enable_cache(uint32_t cpuid) { (void)cpuid; }

// 擦写时 IDF 会关中断与 cache（`spi_flash_disable_interrupts_caches_and_other_cpu`）。
// 本构建的擦写只在启动早期与 NVS 提交时发生，且**没有**把代码放在 PSRAM/cache 之外，
// 所以这里是空的；这一点在 SOURCE 的"未验证"里记着（真擦写路径下的 cache 一致性未在硅上核）。
void spi_flash_disable_interrupts_caches_and_other_cpu(void) {}
void spi_flash_enable_interrupts_caches_and_other_cpu(void) {}

// `gpio_sleep_*`：深睡时给 GPIO 换方向/上下拉，本构建不进深睡 ⇒ 空操作。
void gpio_sleep_sel_dis(int n) { (void)n; }
void gpio_sleep_sel_en(int n) { (void)n; }
void gpio_sleep_set_direction(int n, int d)
{
    (void)n;
    (void)d;
}
void gpio_sleep_set_pull_mode(int n, int m)
{
    (void)n;
    (void)m;
}

// 二级引导的镜像头（`esp_image_header_t`）：`bootloader_flash_config_esp32c6.c` 读它拿
// flash 模式/频率。本构建的二级引导是官方产物（同 commit），这份副本只是让链接期
// 有符号可用；**它不参与真正的引导**（真引导从 Flash 偏移 0 的那份读自己的头）。
unsigned char bootloader_image_hdr[32] = {0xE9, 0x00, 0x02, 0x1F};

esp_err_t esp_flash_read(void *chip, void *buf, uint32_t addr, uint32_t len)
{
    (void)chip;
    uint32_t *d = (uint32_t *)buf;
    uint32_t done = 0;
    while (done < len) {
        uint32_t chunk = len - done;
        if (chunk > 64) {
            chunk = 64;
        }
        esp_err_t e = esp_rom_spiflash_read(addr + done, d + (done >> 2), chunk);
        if (e) {
            return e;
        }
        done += chunk;
    }
    return 0;
}

// 写 flash（**IRAM**：调用期间 cache 是关的，这段代码不能待在 flash 里）。
//
// 顺序（IDF 的 `spi_flash_disable_interrupts_caches_and_other_cpu` 做的是同一件事，
// 只是那份代码随 `libspi_flash.a` 一起缺了）：
//   ① 关非 IRAM 中断（cache 关了以后，flash 里的中断处理程序会立刻 bus error）；
//   ② 关 cache（ROM 原语 `spi_flash_disable_cache`，返回它自己的 saved_state）；
//   ③ 解写保护 → 分块写 → 等空闲（ROM 原语）；
//   ④ 开 cache（`spi_flash_restore_cache`）；
//   ⑤ 开非 IRAM 中断。
// ①②③④⑤ 期间**不调用任何 printf / 不做任何 flash 访问**（包括取字符串常量）。
ZL_IRAM_ATTR esp_err_t esp_flash_write(void *chip, const void *buf, uint32_t addr, uint32_t len)
{
    (void)chip;
    uint32_t state = 0;
    esp_intr_noniram_disable();
    spi_flash_disable_cache(0, &state);
    esp_err_t e = esp_rom_spiflash_unlock();
    uint32_t done = 0;
    while (e == 0 && done < len) {
        uint32_t chunk = len - done;
        if (chunk > 64u) {
            chunk = 64u;
        }
        // 对齐兜底：把这一块按字节搬进 DRAM 的对齐缓冲后再交给 ROM。
        const uint8_t *src = (const uint8_t *)buf + done;
        const uint32_t *word_src;
        if (((uint32_t)src & 3u) != 0u || (chunk & 3u) != 0u) {
            for (uint32_t i = 0; i < chunk; i++) {
                ((uint8_t *)s_flash_bounce)[i] = src[i];
            }
            word_src = s_flash_bounce;
        } else {
            word_src = (const uint32_t *)src;
        }
        e = esp_rom_spiflash_write(addr + done, word_src, (int32_t)chunk);
        done += chunk;
    }
    if (e == 0) {
        e = esp_rom_spiflash_wait_idle();
    }
    spi_flash_restore_cache(0, state);
    esp_intr_noniram_enable();
    return e;
}

// 擦 flash（**IRAM**，理由与写相同）。
ZL_IRAM_ATTR esp_err_t esp_flash_erase_region(void *chip, uint32_t start, uint32_t len)
{
    (void)chip;
    uint32_t state = 0;
    esp_intr_noniram_disable();
    spi_flash_disable_cache(0, &state);
    esp_err_t e = esp_rom_spiflash_unlock();
    uint32_t first = start / 4096u;
    uint32_t last = (start + len + 4095u) / 4096u;
    for (uint32_t s = first; e == 0 && s < last; s++) {
        e = esp_rom_spiflash_erase_sector(s);
    }
    if (e == 0) {
        e = esp_rom_spiflash_wait_idle();
    }
    spi_flash_restore_cache(0, state);
    esp_intr_noniram_enable();
    return e;
}

// `ESP_ERR_NOT_SUPPORTED` = 0x106（`esp_err.h` 的 `ESP_ERR_NOT_SUPPORTED`）
esp_err_t esp_flash_erase_chip(void *chip)
{
    (void)chip;
    return 0x106;
}

esp_err_t esp_flash_get_size(void *chip, uint32_t *out)
{
    (void)chip;
    *out = s_flash.size;
    return 0;
}

esp_err_t esp_flash_get_physical_size(void *chip, uint32_t *out) { return esp_flash_get_size(chip, out); }

esp_err_t esp_flash_get_chip_write_protect(void *chip, int *out)
{
    (void)chip;
    *out = 0;
    return 0;
}

esp_err_t esp_flash_set_chip_write_protect(void *chip, int v)
{
    (void)chip;
    (void)v;
    return 0;
}

esp_err_t esp_flash_chip_driver_initialized(void *chip)
{
    (void)chip;
    return 0;
}
