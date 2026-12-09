// spi_flash 的**薄 API 层**（本仓库自写；实现在 ROM 原语之上）。
//
// 为什么需要它：`esp32-arduino-libs@1a029d5` 的 `esp32c3/lib/` 里**没有 `libspi_flash.a`**
// （逐份核对过 103 个归档的成员：只有 `libhal.a` 的 `spi_flash_hal*.c.obj`、
// `libesp_rom.a` 的 `esp_rom_spiflash.c.obj`、`libbootloader_support.a` 的
// `bootloader_flash.c.obj`，没有 `esp_flash_api.c.obj` / `flash_ops.c.obj`）。
// 而 IDF 的 `esp_system` 启动链**要求** `esp_flash_init_default_chip()` 成功
// （`components/esp_system/startup.c:348-351`：`esp_flash_app_init(); flash_ret =
// esp_flash_init_default_chip(); assert(flash_ret == ESP_OK);`），
// `esp_partition` / `nvs_flash` / `esp_phy` 的校准数据也都走这层。
//
// 所以这里把这层**补上**，实现只用 ROM 里的 SPI Flash 原语（`esp32c3.rom.ld` 的
// `Group spiflash_legacy`：`esp_rom_spiflash_read/write/erase_sector/erase_block/
// erase_chip/wait_idle/unlock`，见 `ld/esp32c3.rom.ld:97-123`）。
//
// **事实出处**（每条都能对回原文）：
//   * `esp_flash_read(chip, buf, addr, len)` / `esp_flash_write` / `esp_flash_erase_region`
//     / `esp_flash_get_size` 的签名与语义：esp-idf v5.1.4 `components/spi_flash/include/esp_flash.h`；
//   * 4 KB 扇区、`start/len` 必须按扇区对齐：同文件 `esp_flash_erase_region()` 的注释；
//   * `esp_flash_default_chip` 是 `extern esp_flash_t *`：同文件；
//   * ROM 原语的地址：`ld/esp32c3.rom.ld`（本包 vendor 的、与组件归档同一个 commit 的
//     链接脚本片段）。
//
// **未验证 / 明确不做**：
//   * 不做芯片探测（`RDID`）：器件容量取自板级包声明（4 MB），不是读回来的；
//   * 不做加密、不做 QIO 切换、不做 brownout 后的重配（这几个入口是实现成"无操作/保守值"的
//     空壳，因为本构建不启用对应特性）；
//   * `esp_flash_erase_chip` 直接返回 `ESP_ERR_NOT_SUPPORTED`（-1），**不**擦整片。

#include <stdint.h>

typedef int esp_err_t;

// `esp_flash_t` 在 IDF 里是公开但"内部用"的结构；这里只需要一个**不透明占位**：
// 除本文件外，其它组件只把 `esp_flash_default_chip` 这个**指针**透传给 `esp_flash_*`。
typedef struct zl_esp_flash {
    uint32_t size;
} zl_esp_flash_t;

static zl_esp_flash_t s_flash = {4u * 1024u * 1024u};

// `extern esp_flash_t *esp_flash_default_chip;`（`esp_flash.h`）
void *const esp_flash_default_chip = &s_flash;

// ROM 原语（符号来自 `ld/esp32c3.rom.ld`，由链接脚本直接定到地址，不需要归档）
extern esp_err_t esp_rom_spiflash_unlock(void);
extern esp_err_t esp_rom_spiflash_read(uint32_t src, uint32_t *dst, uint32_t len);
extern esp_err_t esp_rom_spiflash_write(uint32_t dest, const uint32_t *src, int32_t len);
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

// 二级引导的镜像头（`esp_image_header_t`）：`bootloader_flash_config_esp32c3.c` 读它拿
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

esp_err_t esp_flash_write(void *chip, const void *buf, uint32_t addr, uint32_t len)
{
    (void)chip;
    const uint32_t *s = (const uint32_t *)buf;
    uint32_t done = 0;
    while (done < len) {
        uint32_t chunk = len - done;
        if (chunk > 64) {
            chunk = 64;
        }
        esp_err_t e = esp_rom_spiflash_write(addr + done, s + (done >> 2), (int32_t)chunk);
        if (e) {
            return e;
        }
        done += chunk;
    }
    return 0;
}

esp_err_t esp_flash_erase_region(void *chip, uint32_t start, uint32_t len)
{
    (void)chip;
    uint32_t first = start / 4096u;
    uint32_t last = (start + len + 4095u) / 4096u;
    for (uint32_t s = first; s < last; s++) {
        esp_err_t e = esp_rom_spiflash_erase_sector(s);
        if (e) {
            return e;
        }
    }
    return 0;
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
