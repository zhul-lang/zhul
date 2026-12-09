/* startup_stm32f103.c —— 启动文件与向量表（STM32F103C8T6，Cortex-M3）。
 *
 * 由 `zl build --target thumbv7m-none-eabi` 与链接脚本一起使用：
 *   向量表放在 FLASH 起始（0x08000000），Reset_Handler 负责
 *   设置栈、搬运 .data、清零 .bss，然后调用生成的 `zl_main()`。
 */
#include <stdint.h>

/* 中断号来自芯片包（`zl svd` 生成）——向量表因此与芯片手册不可能不一致。
 * 没有该头文件时退化为"只有内核异常"，其它芯片包也能用同一份 startup。 */
#if defined(__has_include)
#if __has_include("interrupts.h")
#include "interrupts.h"
#endif
#endif
/* 没有芯片包时退化为"只有 16 个内核异常"。
 * 有芯片包时表长取 **16 + ZL_IRQ_MAX + 1**：芯片报几条中断就留几个槽位。 */
#ifndef ZL_IRQ_MAX
#define ZL_IRQ_MAX 0
#endif
#ifndef ZL_VECTOR_COUNT
#define ZL_VECTOR_COUNT (16 + ZL_IRQ_MAX + 1)
#endif

extern uint32_t _sidata, _sdata, _edata, _sbss, _ebss, _estack;
extern int zl_main(void);

/* 生成代码里登记的中断服务程序（弱符号，未使用时为默认空处理） */
void zl_irq_dispatch(int idx);

void Reset_Handler(void);
void Default_Handler(void);
void SysTick_Handler(void);
/// **所有**外设中断槽位共用的入口（见下面的说明）。
void zl_irq_dispatch_generic(void);

/* 向量表：内核异常 + 外设中断。
 *
 * 外设中断**所有槽位共用同一个入口** `zl_irq_dispatch_generic`：它读 NVIC 的
 * "当前活动向量号"（ICSR.VECTACTIVE，PM0214 §4.4.3）再分发。
 *
 * 为什么不再"每个中断名一个槽位"：以前这里只声明了 `EXTI0_IRQHandler` /
 * `TIM2_IRQHandler` 两个槽位，而且分发的序号**写死成 0/1** —— 与登记用的
 * `ZL_IRQ_*`（芯片号：EXTI0 = 6、TIM2 = 28）对不上。后果有两种，都是静默的：
 *   ① 只声明 EXTI0 时"恰好"能用（声明序 0 = 芯片号 0 的那条除外）；
 *   ② **任何别的** `interrupt X { … }` 在真机档根本不会被调用（没有槽位），
 *      编译、链接、门禁全绿。
 * 现在槽位是"芯片报了几条中断就留几个"（`ZL_IRQ_MAX` 来自芯片包的 `interrupts.h`），
 * 号与登记号是同一个来源。
 *
 * 未登记处理函数的中断 → 分发里查不到 → 什么也不做（不跑飞）；内核异常槽位兜底为
 * `Default_Handler`（停机），不会跑飞到 0 地址。 */
__attribute__((section(".isr_vector"), used)) const void *const
    __Vectors[ZL_VECTOR_COUNT] = {
        [0] = (const void *)&_estack, /* 初始栈顶 */
        [1] = Reset_Handler,          /* Reset */
        [2 ... ZL_VECTOR_COUNT - 1] = Default_Handler, /* 兜底 */
        [15] = SysTick_Handler,       /* SysTick（运行时提供） */
        [16 ... 16 + ZL_IRQ_MAX] = zl_irq_dispatch_generic, /* 全部外设中断槽位 */
};

void Default_Handler(void) {
  for (;;) {
  }
}

/* 外设中断的通用入口：活动向量号由 NVIC 给出（16 + IRQn） */
void zl_irq_dispatch_generic(void) {
  uint32_t active = (*(volatile uint32_t *)0xE000ED04u) & 0x1FFu; /* ICSR.VECTACTIVE */
  if (active >= 16u) {
    zl_irq_dispatch((int)(active - 16u));
  }
}

void Reset_Handler(void) {
  uint32_t *src = &_sidata;
  uint32_t *dst = &_sdata;
  while (dst < &_edata)
    *dst++ = *src++;
  dst = &_sbss;
  while (dst < &_ebss)
    *dst++ = 0u;
  (void)zl_main();
  for (;;) {
  }
}
