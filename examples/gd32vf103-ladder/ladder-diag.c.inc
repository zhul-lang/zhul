/* ══ 临时诊断：真板二分灯塔（本轮实验用；**验证完必须删除**）══════════════════
 *
 * 为什么需要它：ZL 语言**没有**裸寄存器写（文法里没有指针/地址操作），所以"在 fn main 里
 * 直接写 USART0 寄存器"这件事在语言层表达不出来。而二分必须能观测 —— 这块板上唯一能
 * 被本机采到的输出是 **PA9**（USART0_TX，已接 USB-TTL 的 RX）。于是把探针写在**芯片包的 C**里：
 * 它用**字面量地址**，不依赖本文件的任何 helper，因此在 GPIO 时钟还没配、GPIO 驱动还没
 * 被调用的时刻也能工作。
 *
 * 手势：每个里程碑在 PA9 上发 n 个 ~300 ms 的方波（低 ~150 ms / 高 ~150 ms）。n 从串口
 * 时间线上数（每一段低电平都会让 USB-TTL 的接收端持续出帧错误字节）。
 *   n=1  zl_chip_clock_init 进入          n=2  时钟源已确定（HXTAL / IRC8M）
 *   n=3  zl_chip_tick_init 进入           n=4  SysTimer 自检通过（mtime 在走）
 *   n=5  tick 配置完成                    n=6  zl_uart_init_pin 进入（驱动）
 *   n=7  驱动已写完 USART0 寄存器         n=8  直接寄存器版：开始
 *   n=9  直接寄存器版：12 字节全部写完     n=10 直接寄存器版：卡在 TBE 超时
 *
 * **不参与宿主夹具**：夹具会调 zl_chip_clock_init，若让它真去写 0x40010810 会段错误。
 */
#ifndef ZL_CHIP_HOST_TEST
#define ZL_BP_RCU_APB2EN (*(volatile uint32_t *)0x40021018u) /* UM §5.3.7 p.82：@0x18 */
#define ZL_BP_GPIOA_CTL1 (*(volatile uint32_t *)0x40010804u) /* 脚 8..15 的 4 位组 */
#define ZL_BP_GPIOA_BOP (*(volatile uint32_t *)0x40010810u)  /* 低 16 位置位 / 高 16 位复位 */
#define ZL_BP_USART0_STAT (*(volatile uint32_t *)0x40013800u) /* UM §16.4 p.324 */
#define ZL_BP_USART0_DATA (*(volatile uint32_t *)0x40013804u) /* §16.4.2 p.326 */

static void zl_bp_delay(uint32_t n) {
  for (volatile uint32_t i = 0; i < n; i++) {
  }
}

/* 在 PA9 上发 n 个方波。全字面量：不依赖 gpio_clock_on / ctl_write / zl_gd32_* */
static void zl_bp_pulses(uint32_t n) {
  ZL_BP_RCU_APB2EN |= (1u << 2); /* RCU_APB2EN.PA（UM §5.3.7 p.82） */
  /* PA9 在 CTL1 的 bit 7:4（脚 9 ⇒ (9-8)*4 = 4）；推挽输出 2MHz = MODE 10 + CNF 00 = 0x2 */
  ZL_BP_GPIOA_CTL1 = (ZL_BP_GPIOA_CTL1 & ~(0xFu << 4)) | (0x2u << 4);
  for (uint32_t k = 0; k < n; k++) {
    ZL_BP_GPIOA_BOP = (1u << (9u + 16u)); /* PA9 低 */
    zl_bp_delay(300000u);
    ZL_BP_GPIOA_BOP = (1u << 9u); /* PA9 高 */
    zl_bp_delay(300000u);
  }
}

/* ── 实验 2：**直接写 USART0 寄存器**（照 UM §16.4，字面量地址/位号/BAUD 值）──
 *
 * 与芯片包的 `zl_uart_init_pin` **不共享任何一行**：没有 struct、没有 helper、
 * 没有 `zl_gd32_usart_baud()`。若它也不出字节 ⇒ 不是"我们驱动写错了"。
 *
 * ① RCU_APB2EN |= PA(bit2) | USART0(bit14)：UM §5.3.7 p.82
 * ② PA9 = AF 推挽 50MHz = 0xB（MD=11、CTL=10）：UM §7.5.1 p.111-113
 * ③ PA10 = 浮空输入 0x4（MD=00、CTL=01）：同页
 * ④ BAUD = 0x45 —— **手算**：USARTDIV = PCLK2/(16×baud) = 8 000 000/(16×115 200)
 *    = 4.34027… ⇒ INTDIV = 4、FRADIV = round(0.34027×16) = round(5.444) = 5
 *    ⇒ BAUD = (INTDIV<<4)|FRADIV = (4<<4)|5 = **0x45**（UM §16.3.2 p.312 式(16-1) + §16.4.3 p.326）
 *    ⇒ 线上 8e6/(16×4.3125) = 115 942 Bd（误差 +0.64%）
 * ⑤ CTL0 = UEN(bit13)|TEN(bit3)|REN(bit2)；CTL1 = 0（STB=00 ⇒ 1 停止位，§16.4.5 p.329）
 * ⑥ 逐字节：先等 STAT.TBE(bit7)=1 再写 DATA[8:0]（§16.3.3 p.313 / §16.4.1 p.324）
 *
 * **CTL0 先清 0 再写 BAUD**：UM p.326 原文「软件不得在 UEN=1 时写 BAUD」，而引导程序
 * 交棒时 USART0 可能还是使能着的（ISP 就走这条串口）⇒ 先把 UEN 清掉。
 */
static void zl_bp_usart0_direct(void) {
  static const char msg[] = {'D', 'I', 'R', 'E', 'C', 'T', '\r', '\n'};
  ZL_BP_RCU_APB2EN |= (1u << 2) | (1u << 14);                    /* ① */
  ZL_BP_GPIOA_CTL1 = (ZL_BP_GPIOA_CTL1 & ~(0xFu << 4)) | (0xBu << 4); /* ② PA9 */
  ZL_BP_GPIOA_CTL1 = (ZL_BP_GPIOA_CTL1 & ~(0xFu << 8)) | (0x4u << 8); /* ③ PA10 */
  *(volatile uint32_t *)0x4001380Cu = 0u;  /* CTL0 = 0（UEN=0，允许写 BAUD） */
  *(volatile uint32_t *)0x40013808u = 0x45u; /* ④ BAUD */
  *(volatile uint32_t *)0x40013810u = 0u;    /* CTL1 = 0：1 个停止位 */
  *(volatile uint32_t *)0x40013814u = 0u;    /* CTL2 = 0：无流控/DMA/半双工 */
  (void)ZL_BP_USART0_STAT;
  (void)ZL_BP_USART0_DATA; /* 读 STAT 再读 DATA 清残留错误（UM p.325-326） */
  *(volatile uint32_t *)0x4001380Cu = (1u << 13) | (1u << 3) | (1u << 2); /* ⑤ 8N1 + 收发使能 */
  for (uint32_t i = 0; i < sizeof msg; i++) {
    uint32_t g = 2000000u;
    while ((ZL_BP_USART0_STAT & (1u << 7)) == 0u && g > 0u) {
      g--;
    }
    if (g == 0u) {
      zl_bp_pulses(10u); /* TBE 永不来：10 个脉冲 */
      return;
    }
    ZL_BP_USART0_DATA = (uint32_t)(uint8_t)msg[i]; /* ⑥ */
  }
  zl_bp_pulses(9u); /* 12 字节全部写进 DATA ⇒ 9 个脉冲 */
}
#endif /* ZL_CHIP_HOST_TEST */
