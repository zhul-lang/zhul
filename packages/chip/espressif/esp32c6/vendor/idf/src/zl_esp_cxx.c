// C++ 运行时的一小撮入口（**本仓库自写**，见 SOURCE 的「为什么需要」）。
//
// 为什么需要：`nvs_flash` 是**用 C++ 写的**（`nvs_api.cpp` / `nvs_page.cpp` / `nvs_pagemanager.cpp`），
// 一旦链接里真的用到 `nvs_flash_init()`，那几个 .cpp.obj 就会被拉进来，于是需要
// libstdc++ / libgcc_eh 的运行时入口：异常人格函数、栈展开、`operator new/delete`、
// 静态初始化守卫。官方构建里这些由 `riscv32-esp-elf` 工具链的 `libstdc++.a` /
// `libgcc_eh.a` 提供；本链不带那两个归档（见 SOURCE 的「未提供」）。
//
// **这里给的是"能链上、不崩"的最小实现，不是完整的 C++ 运行时**：
//   * 异常**不会**被正确展开（`__gxx_personality_v0` 直接返回 0 = "本帧无 handler"，
//     `_Unwind_RaiseException` 直接 `abort()`）—— 也就是说 C++ 异常一旦真的抛出就是
//     明确的崩溃，而不是"静默跑错"。IDF 的 NVS 在正常路径上不抛（它用 `esp_err_t`）。
//   * `operator new/delete` 走 IDF 的 `heap_caps_malloc/free`（同一套堆），不是 libc 的堆。
//
// 判据不是"猜还有哪些符号"，而是链接期的"未定义符号 == 0"（见
// `crates/zl/tests/idf_wifi_link.rs`）；缺哪个补哪个，补不了的就在 SOURCE 里如实登记。

#include <stddef.h>
#include <stdint.h>

// IDF 的堆（`libheap.a`：`heap_caps_malloc/free`）
void *heap_caps_malloc(size_t size, uint32_t caps);
void heap_caps_free(void *ptr);

// `MALLOC_CAP_8BIT`（`esp_heap_caps.h` 的 1 << 2）
#define ZL_MALLOC_CAP_8BIT (1u << 2)

void abort(void) __attribute__((noreturn));
void _exit(int status) __attribute__((noreturn));

// ── 栈展开 / 异常人格：**不实现**真正的展开（见文件头）
int __gxx_personality_v0(int version, int actions, uint64_t exception_class, void *exception_object,
                         void *context)
{
    (void)version;
    (void)actions;
    (void)exception_class;
    (void)exception_object;
    (void)context;
    return 0;  // _URC_CONTINUE_UNWIND：本帧没有 handler
}

void _Unwind_RaiseException(void *exception_object)
{
    (void)exception_object;
    abort();  // 没有异常运行时 ⇒ 明确崩，不静默
}

void _Unwind_Resume(void *exception_object)
{
    (void)exception_object;
    abort();
}

void _Unwind_DeleteException(void *exception_object) { (void)exception_object; }

void *__cxa_begin_catch(void *exception) { return exception; }

void __cxa_end_catch(void) {}

void __cxa_throw(void *thrown, void *type_info, void (*destructor)(void *))
{
    (void)thrown;
    (void)type_info;
    (void)destructor;
    abort();
}

void *__cxa_allocate_exception(size_t size)
{
    (void)size;
    return 0;  // 见文件头：不支持异常
}

void __cxa_free_exception(void *exception)
{
    (void)exception;
}

// 静态初始化守卫（`-fno-threadsafe-statics` 时不需要，但头文件里的 inline 会引用）
int __cxa_guard_acquire(uint32_t *guard)
{
    (void)guard;
    return 1;
}

void __cxa_guard_release(uint32_t *guard) { (void)guard; }

void __cxa_guard_abort(uint32_t *guard) { (void)guard; }

void __cxa_pure_virtual(void) { abort(); }

// ── operator new / delete：走 IDF 的堆
//
// 这个文件是 **C**（不是 C++）：`operator new` 在 C 里没有语法，所以按 **Itanium C++ ABI
// 的修饰名**定义（`_Znwj` = `operator new(unsigned int)`、`_Znaj` = `operator new[]`、
// `_ZdlPv` = `operator delete(void*)`、`_ZdaPv` = `operator delete[](void*)`、
// 带 size 的那两个是 `_ZdlPvj` / `_ZdaPvj`）。用 asm 标签把 C 函数名绑到修饰名上。
void *zl_op_new(unsigned long n) __asm__("_Znwj");
void *zl_op_new(unsigned long n) { return heap_caps_malloc(n, ZL_MALLOC_CAP_8BIT); }

void *zl_op_new_arr(unsigned long n) __asm__("_Znaj");
void *zl_op_new_arr(unsigned long n) { return heap_caps_malloc(n, ZL_MALLOC_CAP_8BIT); }

void zl_op_del(void *p) __asm__("_ZdlPv");
void zl_op_del(void *p) { heap_caps_free(p); }

void zl_op_del_arr(void *p) __asm__("_ZdaPv");
void zl_op_del_arr(void *p) { heap_caps_free(p); }

void zl_op_del_sz(void *p, unsigned long n) __asm__("_ZdlPvj");
void zl_op_del_sz(void *p, unsigned long n)
{
    (void)n;
    heap_caps_free(p);
}

void zl_op_del_arr_sz(void *p, unsigned long n) __asm__("_ZdaPvj");
void zl_op_del_arr_sz(void *p, unsigned long n)
{
    (void)n;
    heap_caps_free(p);
}

// ── `std::nothrow` 那一组（nvs 的 C++ 代码用 `new (std::nothrow)`）
//
// `_ZSt7nothrow` 是 `std::nothrow` 这个全局对象；它的**内容不被读**（只作为标签传递），
// 所以这里就是一个 1 字节的占位。
unsigned char zl_std_nothrow[1] __asm__("_ZSt7nothrow");
unsigned char zl_std_nothrow[1] = {0};

void *zl_op_new_arr_nt(unsigned long n, const void *nt) __asm__("_ZnajRKSt9nothrow_t");
void *zl_op_new_arr_nt(unsigned long n, const void *nt)
{
    (void)nt;
    return heap_caps_malloc(n, ZL_MALLOC_CAP_8BIT);
}

void zl_op_del_arr_nt(void *p, const void *nt) __asm__("_ZdaPvRKSt9nothrow_t");
void zl_op_del_arr_nt(void *p, const void *nt)
{
    (void)nt;
    heap_caps_free(p);
}

// `atexit`：IDF 的 `libnewlib.a` 里有一套注册表；这里直接成功返回（不执行）。
int atexit(void (*fn)(void))
{
    (void)fn;
    return 0;
}
