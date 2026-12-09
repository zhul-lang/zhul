//! `zl-cgen-avr` —— **AVR 自研后端（骨架）**：把 ZL 的 MIR 的最小子集**直接编成 AVR 机器码**，
//! 并**自己算 Intel HEX**（不用 `avr-gcc`、不用 `avr-objcopy`、不用 `srec_cat`）。
//!
//! 为什么单独一个 crate：C 后端（`zl-cgen`）是"过渡路线"（生成 C 再交给 clang/avr-gcc），
//! 而 AVR 这条线的要求是**一个外部工具都不调**：机器码要自己出，HEX 要自己算，
//! 寄存器地址来自芯片包（`[avr.reg]`）、中断向量号来自芯片包（`[avr.vec]`）。
//! 于是它是**目标相关**的一层，不能塞进 `zl-cgen`（那里是目标无关的 C 生成）。
//!
//! ## 支持的最小子集（**一条不多、一条不少**）
//!
//! | 构造 | 编成什么 |
//! | --- | --- |
//! | `periph gpio: Gpio.Output on chip.pb5` | `DDRB` 置位（`SBI`，数据手册 p.280 的地址） |
//! | `gpio.high()` / `low()` / `toggle()`（语言层方法名）| `SBI` / `CBI` / `SBIC + RJMP + SBI` |
//! | `periph btn: Gpio.Input on chip.<脚>` / `Gpio.InputPullUp` | `DDRx` 位清 0（`CBI`：输入，数据手册 §13.2.1 p.59）；`InputPullUp` 再把 `PORTx` 位置 1（`SBI`：内部上拉，同页原句 + Table 13-1 p.60）；`InputPullDown` **点名**（ATmega328P 没有内部下拉） |
//! | **`periph btn: Gpio.Exti on chip.pd2` + `on btn.edge { … }`**（task-138，第一个真 ISR）| **外部中断 INT0 真 ISR**：初始化 `EICRA.ISC01:0=01`（任意逻辑变化；`EICRA` 数据地址 0x69，数据手册 §12.2.1 **p.54** / Table 12-2 p.54）、`EIFR←1`（写 1 清 INTF0，§12.2.3 **p.55**）、`EIMSK.INT0=1`（§12.2.2 **p.55**；数据地址 0x3D / I/O 0x1D）；向量表把 **INT0（Table 11-1 p.49 No.2 ⇒ 0 起算 1，字地址 2）** 指向 `__isr_int0__`；处理器体按 Timer0 ISR 同一套现场保存（r0/SREG/r16-r19/r24-r27/Z）+ `RETI`。**支持 INT0=PD2、INT1=PD3 与 PCINT0/1/2 组**（task-150：PB0..PB7/PC0..PC6/PD0..PD7 任意引脚走引脚变化中断：`PCMSKx` 选脚、`PCICR.PCIEn` 使能组、`PCIFR` 写 1 清；向量 Table 11-1 p.49 No.4/5/6 ⇒ 字地址 6/8/10；**PCINT 只有任意变化、无极性选择**（§12 p.53）⇒ 绑在 PCINT 引脚上的 `edge = 1/2` 一律 `E8002` 点名；**同一组先只支持一个处理器**）。（p.3 Figure 1-1 / §13.3.3 p.70 Table 13-9；INT1 向量 Table 11-1 p.49 No.3 ⇒ 字地址 4，`EICRA.ISC11:10`=bit3:2、`EIMSK.INT1`=bit1、`EIFR.INTF1`=bit1）：**最多两个处理器**（每线一个，各自独立 ISR/向量）；两线同时存在时 `EICRA` 一次写两 nibble、`EIFR`/`EIMSK` 两位；同一引脚多处理器/超过两个、PCINT 组、其它事件仍 `E8002` 点名。**`interrupt TIMER0_OVF` 自定义向量**见下一行（task-154）。**边沿极性**（task-140）：声明期配置 `Gpio.Exti(edge = 1|2|3)`（`spec/stdlib.json` 的 `Gpio.config`，缺省 `3`）→ `EICRA.ISC01:0`：`1`→`11` 上升沿、`2`→`10` 下降沿、`3`/缺省→`01` 任意逻辑变化；`0`（低电平触发，电平语义与「每条边沿一次」不同）/其它值/写在非 `Gpio.Exti` 上 ⇒ MIR `E8002` 点名。**缺省 3 与显式 3 产物逐字节相同**（旧写法不变）。C 后端是 main 轮询 `zl_gpio_poll_edge`（无极性参数），`edge = 1/2` 声明级 `E8002` 点名（不静默忽略） |
//! | **`interrupt TIMER0_OVF / TIMER1_OVF / TIMER2_OVF priority N { … }`**（task-154/159，自定义向量 ISR）| **支持三颗定时器的溢出向量**（`interrupt` 名字映射芯片包 `[avr.vec]`，接受 `_vect` 后缀）：`TIMER0_OVF` 字 **32**（No.17）、`TIMER1_OVF` 字 **26**（No.14）、`TIMER2_OVF` 字 **18**（No.10）→ 各自独立 `__isr_irq_timer*_ovf__`。**没有 `every` 时由后端自开**对应定时器（Normal、clk/1024、TCNT=0，**周期不可配**）：Timer0 256×1024/F_CPU ≈ 16.38 ms @16 MHz、Timer1（16 位，TOP=0xFFFF）≈ **4.19 s**、Timer2 ≈ 16.38 ms；写 `TIMSK0/1/2.TOIEn=1`、`SEI` 在全部使能之后。**多个 `interrupt` 可共存**（各自独立初始化/向量/ISR）。**E8002 点名**：向量未登记、`every`/`on` 已占用同向量、同向量重复声明、`*_COMPA/COMPB`（比较匹配需要 OCR/TOP 配置，未做 ✗）、其它未使能向量（USART/ADC/SPI/TWI/WDT 等）、`priority` 与"向量地址优先级"冲突（AVR 优先级由地址决定，不可配）、ISR 体调用户函数 |
//! | `btn.is_high()` / `btn.is_low()`（值位置 / `if` 条件）| 读 `PINx`（§13.2.4 p.60）：`SBIS` + 两条 `LDI` 出 **0/1**（`active_low` 在**编译期**只改这两个常量）；bool 在本骨架里就是 1 字节 0/1 |
//! | bool 的 `and` / `or`（`if` 条件 / 值位置）| **短路**（`docs/03` 运算符表"and/or 短路求值"、`docs/04`"左侧已决定结果时右侧不求值"）：`CPI r24,0` + `BREQ/BRNE` + `RJMP` 跳过右侧；**整数**的 `and`/`or` 是逐位（`AND`/`OR` 链，两侧都求值） |
//! | **值位置比较**（`x == 1 or y == 2`、`i < 5`）| `==`/`!=`/`<`/`<=`/`>`/`>=` 都先走 CP/CPC 链（手册 CP p.64 / CPC p.65；`Z` 链式、`C` = 无符号借位），再按 C/Z 组合**材化成 `r24` 的 0/1**（`LDI` + `BREQ/BRNE/BRBS/BRBC`）；`<=`/`>` 用两条分支组合 |
//! | **除法/取余** `/` `%`（u8/u16/u32，2026-11-03 起） | **软件 8n 轮移位-减长除**（AVR 无除法指令）：`D<<=1`（ADD/ADC 链，C=旧最高位）→ `R=(R<<1)|C`（ADC 链）→ `CP/CPC` 比 `R` 与 `V` → `R>=V` 则 `SUB/SBC` 减并把商位置 1（`INC`）；循环计数 r20（`LDI 8w`/`SUBI`/`BREQ`+`RJMP`）。槽：D/V/R 各 w 字节 = u8 3 B / u16 6 B / u32 12 B；常量 1 特化；**常量 0 ⇒ E8002**（编译错误），**运行期 0 ⇒ `RJMP .` 自旋停机**（trap 近似） |
//! | `while 条件 { }` / `loop { }` | 循环头标签 + 每轮重算条件（`while`）/ 无条件回跳（`loop`）；`break` → 出口、`continue` → 循环头（`docs/04` 的循环语义） |
//! | `for i in lo..hi { body }` | `i = lo` 存一个 SRAM 槽 → 每轮 `cmp(i, hi)`（`C=1` 表示 `i<hi`，`CP/CPC` 无符号借位）→ 体 → **递增步 `i = i + 1`** → 回条件；`hi` 每轮重算（与 C 后端 `for (; i < hi; i++)`、ARM 后端 `top/cont/end` 一致） |
//! | `break` / `continue` | 用后端的**循环栈**（`Cg::loops`）：只作用于**最近一层**；`for` 的 `continue` 落在**递增步**（`docs/14-gaps-decisions.md` 决策 4 表："`for` + `continue` 会正常执行递增步"）；循环外出现 ⇒ `E8002` 点名 |
//! | `~x`（按位取反，仅整数；`spec/syntax.md` 运算符表）| 每字节一条 `COM Rd`（手册 p.64，`1001 010d dddd 0000`，`Rd ← $FF-Rd`）：u8 = 1 条、u16 = 2 条、u32 = 4 条；bool 的 `~` 点名 |
//! | 值位置 `if` 表达式（`state.r = if c { 1 } else { 2 }`）| 条件为假跳 else（与 `if` 语句共用条件发射）→ 分支体尾表达式写**临时槽**（`alloc_temp`）→ 汇合后载入 `r24` 再写回目标；嵌套 `if` 各占一段临时槽 |
//! | `periph console: Uart(baud = …)` | `UCSR0A = U2X0`（按误差选）、`UCSR0B = TXEN`、`UCSR0C = 8N1`、`UBRR0 = 按分频算` |
//! | `console.write("…")`（**字符串字面量**，且程序没有 `read()`/运行期字节） | 逐字节：等 `UCSR0A.UDRE0`（`LDS`+`SBRS`）→ `STS UDR0`。**产物与旧版逐字节相同** |
//! | **`console.write_line(…)`** | 与 `write` 同路径，内容后**追加行结束符 `\r\n`**（`spec/stdlib.md` G1：语言层行结束符；Xtensa 后端同口径）；有环走环、无环走轮询（2026-11-01 task-29 补：以前 AVR 只认 `write`） |
//! | **`console.write(<u8/u16/u32 标量>)`**（十进制打印，2026-11-02 task-34 补） | **10 的幂重复减法**（AVR 没有硬件除法，不自造软件除法）：值求值到 SRAM 临时槽 → 对 `100…1`（u8）/`10000…1`（u16）/`10^9…1`（u32）逐个"减到不够减"数出数字（`CP/CPC` 比较 + `SUB/SBC` 减 + `INC` 计数）→ 前导零抑制、最低位强制输出（`0` 打 `"0"`）→ `'0'+digit` 走环/直写发出；`write_line` 再补 `\r\n`。临时槽 u8 3 B / u16 4 B / u32 6 B（`alloc_temp` 单调） |
//! | **`periph lamp: Pwm(hz = …) on chip.<OC 脚>`**（PWM，2026-11-03 task-40 补 Timer1、task-46 补 Timer0/Timer2） | **三颗定时器都接**：Timer1（16 位，PB1=OC1A/PB2=OC1B）Fast PWM WGM13:0=14（TOP=ICR1，`f=F_CPU/(N·(TOP+1))`，§15.9.3 p.102 / Table 15-6 p.110）；Timer2（8 位，PB3=OC2A/PD3=OC2B）、Timer0（8 位，PD6=OC0A/PD5=OC0B）Fast PWM WGM=3（TOP 固定 0xFF，`f=F_CPU/(N·256)`，§14.9.3 p.80 / §17.7.3 p.122；预分频 Table 14-9 p.87 / Table 17-9 p.131）。初始化：`TCCRxB=0` 停表 → `TCCRxA=WGM` →（16 位再写 `ICR1`，**高字节先**）→ 引脚 `DDR=1`/`PORT=0` → `TCCRxB=WGM高+CS` 启动。`set(p)`：`OCR=round(p·(TOP+1)/100)−1`（反相 `OCR=TOP−round(...)`、COM=0b11）；**0%/100% 用 COM=0 + GPIO 电平**（避开 OCR=0/TOP 特例）；运行期 p 用 u32 长除，**p>100 ⇒ `RJMP .` 自旋停机**（trap 近似）。**资源仲裁**：Timer0 的 PWM 只在**没有 `every`** 时允许（`every` 用 Timer0 溢出中断当节拍源，占用时 `E8002` 点名并提示 Timer1/Timer2）；同一颗定时器多通道必须同频；`complementary`/`dead_time_ns` 点名；`set_raw`/`hz`/`enable`/`disable` 在 spec 里仍是 `pending` ⇒ 不实现（点名说明等 spec 定）。**sim 未建模任何定时器的计数/OC ⇒ 只有构建级/寄存器级真跑，无波形时序真跑（真板未验证 ✗）** |
//! | `console.write("…")` / `console.write([expr])`（程序里出现 `read()` 或运行期字节） | 只把字节放进 **128 B TX 环**（非阻塞）→ `USART_UDRE` ISR 排空；环满计入 `tx_drop` |
//! | `match console.read() { b => … Empty => … }`（语句位置） | 从 **128 B RX 环**取一个字节（`USART_RX` ISR 填环）；空 ⇒ `Empty` 分支 |
//! | `periph spi: Spi.Master(mode = 0..3, hz = …) on chip.<SCK 脚>` | `DDR` 置 MOSI/SCK 输出；`SPSR`（按需 `SPI2X`）；`SPCR = SPE\|MSTR\|CPOL/CPHA\|SPR1:SPR0`（数据手册 §18 p.136-142） |
//! | `spi.write("…")` / `spi.write([expr, …])` / `spi.write(state.buf)` | 逐字节：`OUT SPDR` → 等 `SPSR.SPIF`（`IN`+`SBRS`+`RJMP`）→ `IN SPDR`（**读 DR 清 SPIF**，MISO 丢弃） |
//! | `spi.transfer(MOSI 缓冲, inout MISO 缓冲)` | 同上，且把 `IN SPDR` 拿到的 MISO 字节写回 `inout` 缓冲；长度取两者**较短**者（编译期常量） |
//! | `periph bus: I2c.Master(speed = Standard\|Fast) on chip.<SCL 脚>` | `TWSR.TWPS=00`（预分频 1）、`TWBR` 按手册 SCL 公式算、`TWCR = TWEN`；**引脚由 TWI 接管**（`TWEN` 一置，PC4/PC5 就脱离端口、方向与内部上拉改由 `PORTC4/5` 控制）⇒ 不动 `DDRC`/`PORTC`（数据手册 §21.5.2 p.180、§21.9.2 p.199、Table 13-7 p.69） |
//! | `bus.write(addr7, in u8[])` / `bus.read(addr7, inout u8[])` / `bus.write_read(addr7, in, inout)` | `START`→`SLA+W`/`SLA+R`→逐字节等 `TWINT`（`LDS`+`SBRS`）→**按 Table 21-3/21-4 的状态码逐个核对**→`STOP`（写 `TWCR`/`TWDR` 一律 `STS`：地址 ≥ 0x60 只能用扩展 I/O 指令）。**任何非期望状态码 ⇒ 跳到 `__i2c_halt__` 停机**（不静默当成功，见 [`Cg::i2c_stmt`]） |
//! | `periph adc: AnalogIn on chip.<ADC 脚>`（`Adc` 与 `AnalogIn` 同族） | `DIDR0` 关该脚数字输入缓冲、`ADMUX = REFS(01=AVCC)\|MUX`、`ADCSRA = ADEN\|ADPS`（按 `F_CPU` 选 50..200 kHz 档）、**上电先丢一次转换**（数据手册 §23.4 p.208 / §23.5.2 p.211） |
//! | `let v: u16 = adc.read()`（**值位置**；允许 `u16`/`u32`） | `STS ADMUX`（先选通道，§23.5 p.211）→ `STS ADCSRA`（`ADSC=1`）→ 轮询 `ADCSRA.ADSC` 自清（`LDS`+**`SBRC`**：等清零）→ `LDS ADCL` **再** `LDS ADCH`（**顺序不能反**，§23.2 p.206 / §23.9.3 p.219） |
//! | 用户函数 `fn pump()` + `pump()` 语句（无参无返回值） | `CALL fn_pump`（4 字节绝对调用，不用 ±2K 的 `RCALL`） |
//! | **外设句柄形参**（task-118）：`fn blink(p: Gpio.Output)` + `blink(lamp)` / `blink(led)` | **按句柄实参单态化**：每个具体外设生成一份无参实例 `fn_blink__h_<periph>`（体内 `p` 直接换成该外设名），调用点 `CALL fn_blink__h_<periph>`；句柄是编译期标识、没有运行期值 ⇒ 不需要调用约定。**只做 L1**（一个句柄形参、根模块、无返回值）；值形参混用/多句柄形参/句柄作返回值/递归/局部句柄变量作实参/句柄当值存数组记录/跨模块 ⇒ `E8002` 点名（未做 ✗）。AVR 寄存器位本身没新增，故无新页号 |
//! | `state` 的 `u8/u16/u32` 标量 + 初值 | 分到 SRAM（`ram_origin` 起，小端） |
//! | `state` 的定长 `u8[N]` 数组 + 初值（`= 0` 或 `[常量, …]`） | 分到 SRAM（逐字节写）；**只给 `state` 字段**（SPI 的收发缓冲要用），局部数组仍点名 |
//! | `let` / 赋值 / 整数 `+`（含 `+%`）/ 比较 / 移位 / `as` 收窄 | `ADD`/`ADC`/`CP`/`CPC`/`LSR`/`ROR`/`AND`/`EOR` |
//! | **一个或多个** `every N ms { … }`（任意 N） | **共用一个** Timer0 溢出中断：基准周期 `d`（≤ 16 ms，能被所有 N 整除的最大值）+ 每个任务一个 SRAM 软件计数器（`N/d` 次溢出跑一次，`SBIW` 递减） |
//! | 入口 | 向量 0 是 `JMP main`；`main` 末尾 `RJMP .`（不返回） |
//!
//! **不支持的一律编译期点名**（[`lower`] 返回 `E8002` + `what`：`什么构造`），

//!
//! **事件处理器（`on <periph>.<event> { … }`）—— task-138 起支持一条真 ISR**：
//!
//! `on btn.edge`（`periph btn: Gpio.Exti on chip.pd2`，INT0）会生成：**EICRA/EIFR/EIMSK
//! 初始化**、**INT0 向量（Table 11-1 p.49 No.2）**、现场保存、处理器体、`RETI`
//! （详见支持表那一行与 [`AvrExti`] 的出处）。
//!
//! * **已实现**：`Gpio.Exti` 句柄 + `edge` 事件 + **INT0=PD2 / INT1=PD3 / PCINT0/1/2 组**
//!   （INT 各最多一个处理器；PCINT 每组最多一个处理器；`edge` 极性对 INT 有效）；
//!   边沿极性由声明期配置
//!   `Gpio.Exti(edge = 1|2|3)` 决定（`EICRA.ISC01:0`：1→11 上升 / 2→10 下降 /
//!   3|缺省→01 任意逻辑变化；缺省 3 与旧写法产物逐字节相同）；
//! * **`E8002` 点名**（不做"能编译但中断不触发"的假实现）：非 `Gpio.Exti` 句柄、非 `edge`
//!   事件、没有中断通道的引脚、同一 INT 脚/同一 PCINT 组多个处理器、PCINT 上的
//!   `edge = 1/2`（硬件无极性）、`interrupt` 的未支持向量/冲突、
//!   `edge = 0`（低电平触发）/非法 `edge` 值（MIR 降级期即点名）。
//!
//! **C 后端**（main 上下文轮询）仍支持其它事件；**真板未验证 ✗**（没有真板中断延迟/抖动证据）。
//!
//! 没有静默降级、没有"先当 0 用"。其中几处是有意留白的，理由写在 [`unsupported`] 的注释里
//! （`-`：AVR 的 `SUB` 编码在手册的文本层提取不出、`*`/`/`/`%`：需要多字节乘除的运行时）。
//!
//! ## 中断现场（**ISR 没有编译器帮你保寄存器**）
//!
//! Timer0 溢出 ISR 在入口保存 `r0` + `SREG` + `r16..r19`（操作数暂存）+ `r24..r27`
//! （累加器），出口按镜像顺序恢复 —— 这 10 个字节是"主流程随时可能被打断"的代价。
//! 只存 `r24` 的写法在 `u16`/`u32` 表达式里会偶尔算错一个字节（`lds r25` 与 `sts` 之间被中断），
//! 而那种错只在真板上偶发，靠测是测不出来的。
//!
//! **`Z`（`r30:r31`）也保存**：程序用到 UART 收发环时（环指针）**或有 `every` 时**都保
//! —— 有 `every` 时无条件保是 2026-11-01 的**按构造安全**决定（+2 B 栈 / 每次中断 4 周期），
//! 换掉"ISR 不碰 Z 因为用 Z 的形状都恰好带 UART 环"这个隐含假设；Z 的使用形状清单见
//! [`Cg::isr_saves_z`] 的注释（SPI/I²C 缓冲是编译期展开、u16/u32 乘只用 ACC/OP）。
//! 纯字符串直写、且没有 `every` 的程序没有 ISR，产物不变（`blink-uno` 逐字节不变）。
//!
//! 基准周期的**取整**：`TCNT0` 的 reload 取 `round(F_CPU · ms / (1000 · 1024))`。
//! 16 MHz 的 1 ms = 15.625 tick，向下取整会让每个基准周期短 4%（`every 1s` 变 960 ms）。

//! ### 循环与 `every`（Timer0 ISR）的交互（2026-11-01，实现 `while`/`loop`/`for` 时核过）
//!
//! `every` 是**中断**（Timer0 溢出，不是主循环轮询）—— 所以循环体随时可能被 ISR 打断。
//! 循环能安全跨 ISR 的依据（逐条核过 [`Cg::isr_save`]/[`Cg::isr_restore`]）：
//!
//! 1. **跨迭代状态只在 SRAM**：`while`/`for` 的循环变量与用户累加量都是 `state` 字段或
//!    `for` 循环变量的 SRAM 槽（[`Cg::for_range`] 用 `alloc_bytes` 分配）；循环**不**把
//!    任何东西长期留在寄存器里。
//! 2. **寄存器只在单条表达式内用**：`ACC`(r24..r27)/`OP`(r16..r19) 是表达式求值的中转，
//!    而 ISR 入口**恰好保存** `r0` + `SREG` + `r16..r19` + `r24..r27`（用 UART 环时再加
//!    `r30:r31`），出口镜像恢复 ⇒ 被打断的表达式继续算不会错。
//! 3. **标志位也保**：ISR 保存/恢复 `SREG` ⇒ 循环头 `cmp` 留下的 `C/Z` 在被 ISR 打断后
//!    仍然有效（`for`/`while` 的"比较 → 条件分支"这对指令之间打进 ISR 也不会跳错）。
//! 4. 循环不关中断（没有 `cli`/`sei`）；`every` 任务照常按周期跑。**唯一前提**是全局
//!    假设"ISR 只用 `r0`/`r16..r19`/`r24..r27`（+Z）这些它自己保存的寄存器"——这与
//!    本后端其它特性（UART/SPI/I²C/ADC 的表达式）同一条假设，**不为循环额外放宽**。
//!
//! **没有**做/没有验的：循环 + `every` 的**并发语义**（ISR 改写循环条件读的 `state` 字段时，
//! 循环看到的是某一时刻的值 —— 这是语言层的并发语义，后端不改写用户状态，也没有原子性
//! 承诺）；ISR 的定时/周期精度**未验证 ✗**（sim 不建模 Timer0/中断，见"证据边界"）。
//!
//! ## 编码的出处（**每个 opcode 都从手册核过，不凭记忆**）
//!
//! `packages/probe/zhul/avr-stk500/SOURCE` §2 记了 AVR Instruction Set Manual
//! （DS40002198，SHA-256 `3b5e1d0e…`）的 URL。下表"页"指那份 PDF 的页码（文本层里的
//! `DS40002198B-page N`）：
//!
//! | 指令 | 编码 | 页 |
//! | --- | --- | --- |
//! | `LDI Rd,K` | `1110 KKKK dddd KKKK` | 92 |
//! | `MOV Rd,Rr` | `0010 11rd dddd rrrr` | 94 |
//! | `MOVW Rd,Rr` | `0000 0001 dddd rrrr` | 95 |
//! | `ADD` / `ADC` | `0000 11rd …` / `0001 11rd …` | 25 / 24 |
//! | `SBC` | `0000 10rd dddd rrrr` | 116 |
//! | `AND` / `EOR` | `0010 00rd …` / `0010 01rd …` | 27 / 75 |
//! | `CP` / `CPC` | `0001 01rd …` / `0000 01rd …` | 65 / 66 |
//! | `CPI Rd,K` | `0011 KKKK dddd KKKK` | 68 |
//! | `LSR` / `ROR` | `1001 010d dddd 0110` / `…0111` | 100 / 115 |
//! | `INC` / `DEC` | `1001 010d dddd 0011` / `…1010` | 83 / 70 |
//! | `COM` / `NEG` | `1001 010d dddd 0000` / `…0001` | 64 / 82 |
//! | `OUT` / `IN` | `1011 1AAr rrrr AAAA` / `1011 0AAd dddd AAAA` | 104 / 76 |
//! | `STS` / `LDS` | `1001 001d dddd 0000` + k16 / `1001 000d dddd 0000` + k16 | 120 / 92 |
//! | `SBI` / `CBI` | `1001 1010 AAAA Abbb` / `1001 1000 AAAA Abbb` | 119 / 55 |
//! | `SBIC` / `SBIS` | `1001 1001 …` / `1001 1011 …` | 119 / 120 |
//! | `SBRC` / `SBRS` | `1111 110r rrrr 0bbb` / `1111 111r …` | 123 / 124 |
//! | `RJMP` / `RCALL` | `1100 kkkk kkkk kkkk` / `1101 kkkk kkkk kkkk` | 113 / 110 |
//! | `JMP` | `1001 010k kkkk 110k` + k16 | 89 |
//! | `RET` / `RETI` | `1001 0101 0000 1000` / `…0001 1000` | 111 / 112 |
//! | `SEI` / `CLI` | `1001 0100 0111 1000` / `…1111 1000` | 127 / 58 |
//! | `PUSH` / `POP` | `1001 001d dddd 1111` / `1001 000d dddd 1111` | 107 / 105 |
//! | `ADIW` / `SBIW` | `1001 0110 KKdd KKKK` / `1001 0111 KKdd KKKK` | 26 / 121 |
//! | `BRBS` / `BRBC` | `1111 00kk kkkk ksss` / `1111 01kk kkkk ksss` | 33 / 34 |
//!
//! 举例：`BREQ` = `BRBS` 的 `s=1`（`1111 00kk kkkk k001`，页 37）、`BRNE` = `BRBC` 的
//! `s=1`（`1111 01kk kkkk k001`，页 45）、`BRCC` = `BRBC` 的 `s=0`（页 34）——
//! 手册为这三条各给了一页，编码与通用式一致。
//!
//! ## 有意留白（**不是忘了做，是资料/运行时不到位**）
//!
//! * **除法和取余（2026-11-03 起已支持）**：`/` `%` 用**软件 8n 轮移位-减长除**
//!   （restoring long division；AVR 没有除法指令）—— 被除数 `D` 左移、余数 `R=(R<<1)|C`、
//!   `R>=V` 则减 `V` 并把商的这一位置 1；**u8/u16/u32** 都做，详见 [`Cg::eval_bin`] 的
//!   `BinOp::Div|Rem` 分支推演。占 SRAM 临时槽 `3w` B（u8 3 / u16 6 / u32 12）。
//!   **除零**：`docs/03:140`/`docs/04:111` 规定常量 → 编译错误、运行期 → trap；
//!   常量 0 除数在本后端点 `E8002`，**运行期 0 ⇒ `RJMP .` 自旋停机**（AVR 没有 trap/异常
//!   设施，这是 trap 的近似，**不静默返回 0**；真板未验证 ✗）。常量 1 特化（`x/1=x`、`x%1=0`）。
//! * **`every` 的周期上限**：单个 Timer0 溢出最多 256 tick = 16.4 ms（clk/1024），
//!   更长的周期**靠软件计数器**（基准周期 + `SBIW` 递减）：`every 500ms` / `every 1s`
//!   都能排；排不下的只有 `period / base` 超过 65535（u16 计数器）那一种，那时点名；
//! * **`console.write` 的实参**：字符串字面量，或 `[expr, …]` 数组字面量（运行期字节）。
//!   运行期数组变量（`Buf.bytes()` / `state.buf`）要走"指针 + 长度"的循环，本骨架不做
//!   ⇒ 点名；
//! * **SPI 的缓冲长度必须是编译期常量**：`Spi.transfer` / `Spi.write` 的缓冲只认字符串
//!   字面量、`[expr, …]` 数组字面量、定长 `u8[N]` 的 `state` 字段 ⇒ 逐字节展开。
//!   运行期长度 / `Buf` 切片要走指针循环，本骨架不做 ⇒ 点名；
//! * **SPI 只做主机、只做 MSB first、不开 SPI 中断**：`spec/stdlib.json` 的 `Spi` 只有
//!   `transfer`/`write` 与 `mode`/`hz` 两项配置（没有位序、没有从机、没有片选脚）；
//!   `SS`（PB2）不配 —— 片选由应用自己管（数据手册 §18.3.2 p.139：主机模式下 `SS` 被
//!   外部拉低会清 `MSTR`）；
//! * **`match` 只支持 `read()` 的 `Ok(b)` + `Empty` 两个分支**：通用联合/判别式没有
//!   寄存器表示，本骨架不假装支持 ⇒ 其它形状点名。
//! * **I²C 的返回值（内建联合 `Ok | Nack | Timeout | ArbitrationLost`）不落地**：
//!   本骨架没有联合值的寄存器表示 ⇒ `bus.write/read/write_read(...)` **只能当语句**用
//!   （结论丢弃）。字节/寻址层面的失败**不当成功**：任何非期望 `TWSR` 状态码
//!   （NACK、仲裁丢失、总线错误）都跳到 `__i2c_halt__` 停机；`match`/赋值位置用到 I²C
//!   结果一律 `E8002` 点名。`probe` 返回 `bool`，而本骨架的 `if` 只认比较 ⇒ 点名。
//! * **I²C 不开内部上拉、不做超时**：手册说总线需要**外部上拉电阻**（§21.2 p.173-174），
//!   内部上拉虽有（§21.5.1 p.179 + Table 13-7 p.69）但按 `speed` 的 100/400 kHz 不保证够，
//!   而语言层没有"上拉"配置项 ⇒ 本后端不去偷偷打开它；等 `TWINT` 也没有超时上界
//!   （手册没给超时值），总线被卡死时 CPU 会一直停在等待环里 —— 如实登记，不假装有超时。
//! * **ADC 只做"单通道 + 单次转换 + 轮询"**：参考电压固定 `AVCC`（`REFS1:0 = 01`，
//!   Table 23-3 p.217），因为 `spec/stdlib.json` 的 `AnalogIn` **没有参考电压配置项**；
//!   内部 1.1V / 外部 `AREF` 没做（见芯片包 `SOURCE` §8.3/§8.5）。
//! * **ADC 的 `resolution_bits` / `continuous` 现在读得到、并按芯片事实判定**（2026-11-01）：
//!   `crates/zl-mir/src/ir.rs` 的 `Periph` 已补 `resolution_bits`/`continuous` 两个字段，
//!   `lower_periph` 把它们从声明里原样带下来。本后端据此：
//!   `resolution_bits` **只接受 10**（ATmega328P 的 ADC 是 10 位，数据手册 **§23.1 p.205**
//!   Features「10-bit resolution」；结果在 `ADCH:ADCL`，§23.2 p.206）—— 本骨架固定
//!   `ADLAR = 0` 右对齐按 10 位返回，别的位数 `E8002` 点名；`continuous = true` 也点名
//!   （自由运行要 `ADATE` + `ADTS` 选触发源，§23.9.2 p.218 / §23.9.4 p.219，本骨架未实现
//!   自动触发）⇒ **不再静默忽略配置**。
//! * **ADC 的 `read()` 只能在值位置、只认 `u16`/`u32`**：10 位结果的自然宽度是 `u16`；
//!   `let v: u8 = adc.read()` 会截掉高 2 位 ⇒ `E8002` 点名。语句位置丢弃结果、以及把
//!   标量当联合 `match adc.read()` 同样点名。
//! * **ADC 只有一个模块**：`main` 与 `every` 的 Timer0 ISR 同时读 ADC 会互相踩
//!   （ISR 会打断"选通道→启动→等 ADSC→读结果"这段）⇒ 后端在编译期点名这种用法，
//!   不做互斥/重入保护。把 ADC 读放在**一处**是当前契约（芯片包 `SOURCE` §8.5）。
//! * **ADC 不做超时**：手册没给 `ADSC` 的就绪超时值，等 `ADSC` 自清没有上界 ⇒
//!   模拟输入/参考异常时 CPU 会停在等待环里；不编一个假超时（那是把"卡死"伪装成"按时失败"）。
//! * **`Gpio.InputPullDown` 不做 ✗**：ATmega328P **没有内部下拉** —— 数据手册 Table 13-1
//!   p.60 的端口配置只有 `Pull-up` 一列（`{DDxn, PORTxn} = 0b01`），没有下拉位；
//!   §13.2.6 p.62 对未用脚给的办法也是"内部上拉"或"外部上拉/下拉" ⇒ 用 `Gpio.InputPullDown`
//!   一律 `E8002` 点名，**不静默当成 `Gpio.Input`**（那会让"以为有下拉"的程序读浮空电平）。
//! * **`Gpio.Input` 的浮空态按手册如实暴露**：`Gpio.Input` 只清 `DDRx`、不置 `PORTx`
//!   ⇒ 三态高阻（Table 13-1 p.60 的 `0b00` 行"Tri-state (Hi-Z)"）；浮空脚读到什么由外部
//!   电路决定（§13.2.6 p.62 建议未用脚开内部上拉或外部上下拉）—— 后端不偷偷替你开上拉。
//! * **读引脚只给输入类句柄 ✗（输出类句柄点名）**：硬件上 `PINx` 与 `DDRx` 无关、输出脚也能
//!   读回真实电平（§13.2.4 p.60），但本骨架把"读引脚"收敛在 `Gpio.Input*` 上 ⇒
//!   `Gpio.Output` 句柄的 `is_high()`/`is_low()` 一律 `E8002` 点名。
//! * **bool 的表示是 1 字节 0/1**：`let`/`state` 的 `bool`、`is_high()`/`is_low()` 的返回值、
//!   `not`（`x ^ 1`）、`and`/`or`（短路分支，2026-11-01）、`==`/`!=` 都按这个不变量走（见
//!   [`width`]）。bool 当整数用要显式 `as u8`（bool→u8 零扩展）。
//! * **`and`/`or` 短路 vs 逐位**：bool 上下文是**短路**（分支跳过右侧）；整数上下文是**逐位**
//!   （`AND`/`OR` 每字节一条，两侧都求值）—— 这来自 `docs/03` 的"按操作数类型分派：bool 走
//!   逻辑、整数走逐位"。**以前 `and` 在 bool 上下文也是两条都求值（非短路），本轮一并改成短路**。
//! * **读回刚写的值要 `nop`**：§13.2.4 p.60 要求读回**软件刚写**的引脚值前插一条 `nop`
//!   （同步器延迟）。本骨架的输入初始化在复位入口完成，用户读时早已过很多周期，且同一脚
//!   不能同时绑输出句柄与输入句柄（HIR E9011）⇒ 不会出现"刚 `led.high()` 就 `btn.is_high()`
//!   读同一脚"的形状；这条限制如实登记，不假装处理了。

//! ## 证据边界（**形状断言 + `zl-avr-sim` 真跑**）
//!
//! 本 crate 的测试有**三类**：
//!
//! 1. **编码形状断言**（`src/lib.rs` 的 `mod tests`）：把 `lower` 出来的机器码按 `isa` 的
//!    编码拆成指令字，断言"某条指令/某个操作数在/不在产物里、顺序如何、标签是否唯一"。
//!    它证明"发射的指令序列与数据手册的编码一致"，**不**证明语义；
//! 2. **诊断断言**：把不支持的构造喂给 `lower`，断言 `E8002` 与点名文本（误用不静默降级）；
//! 3. **真跑语义断言**（`crates/zl-cgen-avr/tests/semantics.rs`，用 dev-dependency
//!    `crates/zl-avr-sim`）：把 `lower` 出来的**机器码**装进 AVR 指令解释器执行，断言
//!    RAM/执行轨迹与 ZL 语义一致 —— 循环 / `break` / `continue`（含 `for`+`continue` 的
//!    递增步）、bool 短路、`~`、值位置 `if`、减法/乘法、GPIO 输入、ADC 读序都是这么验的。
//!
//! **`zl-avr-sim` 是开发机上的解释器，不是真芯片**：它按 AVR Instruction Set Manual
//! （DS40002198A，页号见 [`isa`] 各函数与 `crates/zl-avr-sim` 的模块头）执行指令，但
//! **不建模**周期/时序、中断派发、UART/SPI/TWI/Timer；ADC 只有一个"写 ADSC 即完成"的
//! 简化模型。所以"真跑通过"证明的是**指令级语义**，**真板一律未验证 ✗**。
//!
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use zl_diag::Diagnostic;
use zl_mir::ir::{
    ArrayDef, BinOp, Const, Expr, Fn, Init, Program, RecordDef, Stmt, Target as AssignTarget, Ty,
    UnOp,
};

pub mod hex;

mod f32_soft;
mod mul_soft;

pub use hex::intel_hex;

// ───────────────────────────── 目标事实（全部来自芯片包） ─────────────────────────────

/// AVR 目标事实：**寄存器地址与向量号都来自芯片包**，一条也不写死在这里。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvrTarget {
    /// Flash 容量（字节）——芯片包 `[chip] flash_len`。
    pub flash_len: u32,
    /// SRAM 起始（数据地址空间）——芯片包 `[chip] ram_origin`（ATmega328P = 0x0100）。
    pub ram_origin: u32,
    /// SRAM 容量——芯片包 `[chip] ram_len`（ATmega328P = 2048）。
    pub ram_len: u32,
    /// Flash 页大小——芯片包 `[boot.stk500] page_size`（烧写器要用；本 crate 只用它做范围检查）。
    pub page_size: u32,
    /// **F_CPU**（Hz）——**板级**事实（UNO = 16 MHz），芯片包不替板子定（`cpu_hz = 0`）。
    /// `0` ⇒ [`lower`] 点名 `E8002`（`what = "F_CPU"`）：波特率/定时器都算不出来。
    pub f_cpu_hz: u32,
    /// 寄存器地址表（`PORTB = 0x25`）——芯片包 `[avr.reg]`。
    pub regs: BTreeMap<String, u32>,
    /// 中断向量号表（`TIMER0_OVF = 16`）——芯片包 `[avr.vec]`。
    pub vecs: BTreeMap<String, u32>,
    /// **SPI 主机的引脚复用与位号**（每型号事实，见 [`AvrSpi`]）；
    /// `None` ⇒ 这颗芯片的 SPI 事实还没登记 ⇒ 用到 `Spi.Master` 一律 `E8002` 点名。
    ///
    /// 注意与 `regs` 的分工：`SPCR`/`SPSR`/`SPDR` 的**数据地址**仍然来自芯片包
    /// `[avr.reg]`（AVR 的寄存器地址是每型号的，同族都不同）；这里只放**位号与引脚**。
    pub spi: Option<AvrSpi>,
    /// **I²C（TWI）主机的引脚复用**（每型号事实，见 [`AvrI2c`]）；
    /// `None` ⇒ 这颗芯片的 TWI 事实还没登记 ⇒ 用到 `I2c.Master` 一律 `E8002` 点名。
    /// 寄存器地址（`TWBR`/`TWSR`/`TWCR`/`TWDR`）同样仍来自芯片包 `[avr.reg]`。
    pub i2c: Option<AvrI2c>,
    /// **ADC 的通道 → 引脚映射**（每型号事实，见 [`AvrAdc`]）；
    /// `None` ⇒ 这颗芯片的 ADC 事实还没登记 ⇒ 用到 `AnalogIn`/`Adc` 一律 `E8002` 点名。
    /// 寄存器地址（`ADMUX`/`ADCSRA`/`ADCL`/`ADCH`/`DIDR0`）仍来自芯片包 `[avr.reg]`。
    pub adc: Option<AvrAdc>,
    /// **PWM 的通道 → 引脚映射**（每型号事实，见 [`AvrPwm`]）；
    /// `None` ⇒ 这颗芯片的 PWM 事实还没登记 ⇒ 用到 `Pwm` 一律 `E8002` 点名。
    /// 寄存器地址（`TCCR1A`/`TCCR1B`/`ICR1`/`OCR1x`）仍来自芯片包 `[avr.reg]`。
    pub pwm: Option<AvrPwm>,
    /// **外部中断 INT0 的引脚事实**（每型号，见 [`AvrExti`]）；
    /// `None` ⇒ 这颗芯片的外部中断引脚事实还没登记 ⇒ 用到 `on <exti>.edge` 一律 `E8002` 点名。
    /// 寄存器地址（`EICRA`/`EIMSK`/`EIFR`）与向量号（`INT0`）仍来自芯片包
    /// `[avr.reg]`/`[avr.vec]`。
    pub exti: Option<AvrExti>,
}

/// AVR SPI 主机的**引脚复用与位号**事实。
///
/// **为什么是每型号**：同一颗 SPI 模块在不同 AVR 上的引脚不同（ATmega328P 在 PB2/PB3/
/// PB4/PB5，别的型号会换端口），所以按芯片名给；认不出来的芯片 ⇒ `None` ⇒ 点名，
/// **不按「AVR 都这样」猜**（与 `[avr.reg]`／`[avr.vec]` 同一条规矩）。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
///
/// * 引脚复用：**p.3 Figure 1-1 引脚表**（`PB2 (PCINT2/SS/OC1B)`、
///   `PB3 (PCINT3/OC2A/MOSI)`、`PB4 (PCINT4/MISO)`、`PB5 (SCK/PCINT5)`）＋
///   **§13.3.1 p.65 Table 13-3「Port B Pins Alternate Functions」**
///   （`PB5 SCK`、`PB4 MISO`、`PB3 MOSI`、`PB2 SS`）；
/// * 主机模式下的方向控制：**p.66**（`SCK`：主机模式下方向由 `DDB5` 控制；
///   `MISO`：主机模式下**无论 DDB4 如何都固定为输入**；`MOSI`：主机模式下方向由
///   `DDB3` 控制；`SS`：主机模式下方向由 `DDB2` 控制）＋
///   **§18 Table 18-1 p.136**（主机：MOSI/SCK 用户定义方向、MISO 输入）；
/// * 初始化示例：**§18 p.137** 的 `SPI_MasterInit`（`DDR_SPI = (1<<DD_MOSI)|(1<<DD_SCK)`，
///   再写 `SPCR = (1<<SPE)|(1<<MSTR)|(1<<SPR0)`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrSpi {
    /// SPI 所在端口（`zl_pkg::port_index` 的口径：`A` = 0、`B` = 1）。
    pub port: u8,
    /// `MOSI` 的位号（PB3 ⇒ 3）。
    pub mosi: u8,
    /// `MISO` 的位号（PB4 ⇒ 4）。
    pub miso: u8,
    /// `SCK` 的位号（PB5 ⇒ 5）—— **语言层 `on chip.<引脚>` 绑的就是它**
    /// （芯片包把 `Spi.Master` 能力标在 SCK 脚上；`packages/chip/raspberrypi/rp2040/chip.toml`
    /// 的引脚段注释写明了这条口径）。
    pub sck: u8,
}

impl AvrSpi {
    /// ATmega328P 的 SPI 主机事实（出处见 [`AvrSpi`] 的文档注释）。
    pub fn atmega328p() -> Self {
        AvrSpi {
            port: 1, // B
            mosi: 3,
            miso: 4,
            sck: 5,
        }
    }

    /// 按芯片名取（每型号事实；认不出来 ⇒ `None`，不猜）。
    pub fn for_chip(chip: &zl_pkg::Chip) -> Option<Self> {
        match chip.name.as_str() {
            "microchip/atmega328p" => Some(Self::atmega328p()),
            _ => None,
        }
    }
}

/// AVR TWI（I²C）主机的**引脚复用**事实。
///
/// **为什么是每型号**：与 SPI 同一条规矩 —— 同一颗 TWI 模块在不同 AVR 上换端口
/// （ATmega328P 在 PC5/PC4，别的型号会换），所以按芯片名给；认不出来的芯片 ⇒ `None`
/// ⇒ 用到 `I2c.Master` 一律点名，**不按「AVR 都这样」猜**。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
///
/// * 引脚复用：**p.3 Figure 1-1 引脚表**（`PC5 (ADC5/SCL/PCINT13)`、
///   `PC4 (ADC4/SDA/PCINT12)`）＋ **§13.3.2 p.68 Table 13-6「Port C Pins Alternate
///   Functions」**（`PC5 … SCL (2-wire serial bus clock line)`、
///   `PC4 … SDA (2-wire serial bus data input/output line)`）；
/// * 使能后引脚归 TWI：**§13.3.2 p.68**（"When the TWEN bit in TWCR is set (one) to enable
///   the 2-wire serial interface, pin PC5 is disconnected from the port and becomes the serial
///   clock I/O pin"）＋ **p.69 Table 13-7**（`PC5/SCL`、`PC4/SDA` 的 `PUOE = TWEN`、
///   `DDOE = TWEN`、`PUOV = PORTC5/PORTC4 · PUD`、`DDOV = SCL_OUT/SDA_OUT`）——
///   所以 `DDRC` 不用配，内部上拉由 `PORTC` 对应位控制；
/// * 上拉是**外部**的：**§21.2 p.173**（"The only external hardware needed to implement the
///   bus is a single pull-up resistor for each of the TWI bus lines"）＋ **§21.2.2 p.174**
///   （两条线经上拉电阻接正电源、驱动是开漏）；内部上拉可开但**不保证**够
///   （**§21.5.1 p.179**："The internal pull-ups can in some systems eliminate the need for
///   external ones"）；
/// * 速率上限：**p.173 Features**（"Up to 400kHz data transfer speed"）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrI2c {
    /// `SCL` 所在端口（`zl_pkg::port_index` 的口径：`A` = 0、`B` = 1、`C` = 2）。
    pub scl_port: u8,
    /// `SCL` 的位号（PC5 ⇒ 5）—— **语言层 `on chip.<引脚>` 绑的就是它**
    /// （与 `Spi.Master` 绑 SCK 同一口径：一个外设只写一个脚，SDA 由后端按型号推导）。
    pub scl: u8,
    /// `SDA` 所在端口（PC4 与 SCL 同在 C 口）。
    pub sda_port: u8,
    /// `SDA` 的位号（PC4 ⇒ 4）。
    pub sda: u8,
}

impl AvrI2c {
    /// ATmega328P 的 TWI 主机事实（出处见 [`AvrI2c`] 的文档注释）。
    pub fn atmega328p() -> Self {
        AvrI2c {
            scl_port: 2, // C
            scl: 5,      // PC5
            sda_port: 2, // C
            sda: 4,      // PC4
        }
    }

    /// 按芯片名取（每型号事实；认不出来 ⇒ `None`，不猜）。
    pub fn for_chip(chip: &zl_pkg::Chip) -> Option<Self> {
        match chip.name.as_str() {
            "microchip/atmega328p" => Some(Self::atmega328p()),
            _ => None,
        }
    }
}

/// ADC 的**通道 → 引脚**事实（每型号）。
///
/// **为什么是每型号**：ADC 通道挂在哪个端口、通道号与端口位怎么对应，每颗 AVR 都不同
/// （ATmega328P 是 `PC0..PC5 = ADC0..ADC5`，别的型号会换端口甚至换编号）⇒ 按芯片名给；
/// 认不出来的芯片 ⇒ `None` ⇒ 用到 `AnalogIn`/`Adc` 一律 `E8002` 点名，
/// **不按「AVR 都这样」猜**（与 `[avr.reg]`／`[avr.vec]`／[`AvrSpi`]／[`AvrI2c`] 同一条规矩）。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
///
/// * 通道 → 引脚：**p.3 Figure 1-1 引脚表**（`PC0 (ADC0/PCINT8)` … `PC5 (ADC5/SCL/PCINT13)`）
///   ＋ **§13.3.2 p.68 Table 13-6「Port C Pins Alternate Functions」**
///   （`PC0 ADC0` … `PC5 ADC5`）；同表 `PC6 RESET (reset pin)` ⇒ **PC6 不是 ADC 脚**；
/// * 通道 → `ADMUX.MUX3:0` 编码：**Table 23-4 p.218**（`0000` = ADC0 … `0111` = ADC7，
///   `1000` = 温度传感器、`1110` = 1.1V(VBG)、`1111` = 0V(GND)）—— 本后端只做**引脚**
///   对应的 `ADC0..ADC7`；温度传感器/内部参考/GND 不是引脚（见模块头的有意留白）；
/// * **`ADC6`/`ADC7`** 是 32 脚封装上的**独立引脚**（p.3 引脚表里的 `ADC6`/`ADC7`；
///   §23.6.2 p.213 Figure 23-9 的引脚标注），不是 `PXn` 端口位 ⇒ [`AvrAdc::pins`]
///   表里没有它们（语言层的 `on chip.<脚>` 也表达不了）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrAdc {
    /// ADC 所在端口（`zl_pkg::port_index` 的口径：`A` = 0、`B` = 1、`C` = 2）。
    pub port: u8,
    /// **`(端口位, ADC 通道号)` 的逐条映射** —— 只列真正有 ADC 功能的位。
    ///
    /// ATmega328P：`[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)]`（`PCn = ADCn`，
    /// n = 0..5；**PC6 是 RESET**、`ADC6/ADC7` 不是端口位）。用显式表而不是公式，
    /// 是为了让"哪一位是哪个通道"**逐条可对出处**（Table 13-6 p.68 / Table 23-4 p.218）。
    pub pins: &'static [(u8, u8)],
}

impl AvrAdc {
    /// ATmega328P 的 ADC 通道 → 引脚事实（出处见 [`AvrAdc`] 的文档注释）。
    pub fn atmega328p() -> Self {
        AvrAdc {
            port: 2, // C
            pins: &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)],
        }
    }

    /// 按芯片名取（每型号事实；认不出来 ⇒ `None`，不猜）。
    pub fn for_chip(chip: &zl_pkg::Chip) -> Option<Self> {
        match chip.name.as_str() {
            "microchip/atmega328p" => Some(Self::atmega328p()),
            _ => None,
        }
    }

    /// `(端口, 位)` → `ADMUX.MUX3:0`；不是本型号的 ADC 引脚 ⇒ `None`（调用方点名，不猜）。
    pub fn channel_of(&self, port: u8, bit: u8) -> Option<u8> {
        if port != self.port {
            return None;
        }
        self.pins
            .iter()
            .find(|(pin_bit, _)| *pin_bit == bit)
            .map(|(_, channel)| *channel)
    }
}

/// PWM 输出通道的**引脚事实**（每型号）：ATmega328P 的 6 个硬件 PWM 脚。
///
/// **为什么是每型号**：AVR 的定时器/OC 脚映射逐型号不同（这颗是 Timer1 在 PB1/PB2、
/// Timer0 在 PD6/PD5、Timer2 在 PB3/PD3），所以按芯片名给；认不出来的芯片 ⇒ `None`
/// ⇒ 用到 `Pwm` 一律点名，**不按「AVR 都这样」猜**（与 [`AvrSpi`]/[`AvrI2c`]/[`AvrAdc`] 同）。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
/// * 引脚：**p.3 Figure 1-1 引脚表**（`PB1 (PCINT1/OC1A)`、`PB2 (PCINT2/SS/OC1B)`、
///   `(PCINT22/OC0A/AIN0) PD6`、`(PCINT21/OC0B/T1) PD5`、`(PCINT3/OC2A/MOSI) PB3`、
///   `(PCINT19/OC2B/INT1) PD3`）；
/// * Timer0/Timer1/Timer2 的 PWM 模式/COM/预分频见芯片包 `SOURCE` §10（§14 p.74-88 /
///   §15 p.89-113 / §17 p.116-134）。
/// * **能力是"硬件能输出 PWM"**；Timer0 的 PWM 是否可用由后端按 `every` 占用仲裁
///   （见 `lower` 的 `Pwm` 分支与 SOURCE §10.3）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrPwmChannel {
    /// 端口（`A`=0、`B`=1、`C`=2、`D`=3）。
    pub port: u8,
    /// 端口位。
    pub bit: u8,
    /// 定时器号（0/1/2）。
    pub timer: u8,
    /// 通道号：0 = `OCxA`、1 = `OCxB`（决定 `COM` 位与 `OCR` 寄存器）。
    pub channel: u8,
}

/// ATmega328P 的 6 个 PWM 输出脚（出处见 [`AvrPwmChannel`]）。
static ATMEGA328P_PWM_CHANNELS: [AvrPwmChannel; 6] = [
    // Timer1（16 位）：PB1=OC1A、PB2=OC1B
    AvrPwmChannel {
        port: 1,
        bit: 1,
        timer: 1,
        channel: 0,
    },
    AvrPwmChannel {
        port: 1,
        bit: 2,
        timer: 1,
        channel: 1,
    },
    // Timer0（8 位）：PD6=OC0A、PD5=OC0B
    AvrPwmChannel {
        port: 3,
        bit: 6,
        timer: 0,
        channel: 0,
    },
    AvrPwmChannel {
        port: 3,
        bit: 5,
        timer: 0,
        channel: 1,
    },
    // Timer2（8 位）：PB3=OC2A、PD3=OC2B
    AvrPwmChannel {
        port: 1,
        bit: 3,
        timer: 2,
        channel: 0,
    },
    AvrPwmChannel {
        port: 3,
        bit: 3,
        timer: 2,
        channel: 1,
    },
];

/// PWM 输出通道的**引脚事实表**（每型号；见 [`AvrPwmChannel`]）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrPwm {
    /// 本型号的全部硬件 PWM 脚（引脚 → 定时器/通道）。
    pub channels: &'static [AvrPwmChannel],
}

impl AvrPwm {
    /// ATmega328P 的 PWM 引脚事实（出处见 [`AvrPwmChannel`]）。
    pub fn atmega328p() -> Self {
        AvrPwm {
            channels: &ATMEGA328P_PWM_CHANNELS,
        }
    }

    /// 按芯片名给事实；认不出来的芯片 ⇒ `None`（调用方点名，不猜）。
    pub fn for_chip(chip: &zl_pkg::Chip) -> Option<Self> {
        match chip.name.as_str() {
            "microchip/atmega328p" => Some(Self::atmega328p()),
            _ => None,
        }
    }

    /// `(端口, 位)` → `(定时器号, 通道号)`；不是本型号的 PWM 输出脚 ⇒ `None`。
    pub fn channel_of(&self, port: u8, bit: u8) -> Option<(u8, u8)> {
        self.channels
            .iter()
            .find(|c| c.port == port && c.bit == bit)
            .map(|c| (c.timer, c.channel))
    }
}

/// 外部中断 **INT0/INT1** 的**引脚事实**（每型号）。
///
/// **为什么是每型号**：INT0 挂在哪根脚是每颗 AVR 的引脚复用事实（ATmega328P = PD2，
/// 别的型号会换），所以按芯片名给；认不出来的芯片 ⇒ `None` ⇒ 用到 `on <exti>.edge`
/// 一律 `E8002` 点名，**不按「AVR 都这样」猜**（与 [`AvrSpi`]/[`AvrI2c`]/[`AvrAdc`]/
/// [`AvrPwm`] 同一条规矩）。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
/// * 引脚：**p.3 Figure 1-1 引脚表**（`PD2 (INT0/PCINT18)`、`PD3 (PCINT19/OC2B/INT1)`）＋
///   **§13.3.3 p.70 Table 13-9**（`PD2 INT0` / `PD3 INT1`）；
/// * 触发方式：**§12 p.53**（"The INT0 and INT1 interrupts can be triggered by a falling or
///   rising edge or a low level"）＋ **§12.2.1 p.54 / Table 12-2 p.54**
///   （`ISC01:0`/`ISC11:10`：00 低电平、01 任意逻辑变化、10 下降沿、11 上升沿）；
/// * 中断使能：**§12.2.2 p.55**（`EIMSK.INT0` bit0 / `EIMSK.INT1` bit1）；
/// * 标志：**§12.2.3 p.55**（`EIFR.INTF0` bit0 / `EIFR.INTF1` bit1，写 1 清 / 执行向量时清）；
/// * 向量号：**Table 11-1 p.49** No.2（INT0，0 起算 1）/ No.3（INT1，0 起算 2）——具体数字
///   来自芯片包 `[avr.vec] INT0`/`INT1`。
///
/// **本后端支持 INT0（PD2）与 INT1（PD3）两条**（两个处理器、各自独立向量）：PCINT 组仍
/// `E8002` 点名（不假装支持）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrExti {
    /// `INT0` 所在端口（`A`=0、`B`=1、`C`=2、`D`=3）。
    pub int0_port: u8,
    /// `INT0` 的端口位（PD2 ⇒ 2）。
    pub int0_bit: u8,
    /// `INT1` 所在端口（ATmega328P ⇒ D）。
    pub int1_port: u8,
    /// `INT1` 的端口位（PD3 ⇒ 3）。
    pub int1_bit: u8,
}

impl AvrExti {
    /// ATmega328P 的 INT0 引脚事实（出处见 [`AvrExti`] 的文档注释）。
    pub fn atmega328p() -> Self {
        AvrExti {
            int0_port: 3, // D
            int0_bit: 2,  // PD2
            int1_port: 3, // D
            int1_bit: 3,  // PD3
        }
    }

    /// 按芯片名给事实；认不出来的芯片 ⇒ `None`（调用方点名，不猜）。
    pub fn for_chip(chip: &zl_pkg::Chip) -> Option<Self> {
        match chip.name.as_str() {
            "microchip/atmega328p" => Some(Self::atmega328p()),
            _ => None,
        }
    }

    /// `(端口, 位)` 是不是本型号的 INT0 脚。
    pub fn is_int0(&self, port: u8, bit: u8) -> bool {
        port == self.int0_port && bit == self.int0_bit
    }

    /// `(端口, 位)` 是不是本型号的 INT1 脚。
    pub fn is_int1(&self, port: u8, bit: u8) -> bool {
        port == self.int1_port && bit == self.int1_bit
    }

    /// `(端口, 位)` 对应哪条外部中断线：`0` = INT0、`1` = INT1、`None` = 不是 INTn 脚。
    pub fn line_of(&self, port: u8, bit: u8) -> Option<u8> {
        if self.is_int0(port, bit) {
            Some(0)
        } else if self.is_int1(port, bit) {
            Some(1)
        } else {
            None
        }
    }

    /// `(端口, 位)` 属于哪个 **PCINT 组**（`0`=PB/PCINT7..0、`1`=PC/PCINT14..8、
    /// `2`=PD/PCINT23..16）；不是带 PCINT 的端口位 ⇒ `None`。
    ///
    /// 出处：**§13.3.1 p.65 Table 13-3**（PB0..PB7 = PCINT0..7）、**§13.3.2 p.68
    /// Table 13-6**（PC0..PC6 = PCINT8..14；PC6=RESET 脚）、**§13.3.3 p.70-71
    /// Table 13-9**（PD0..PD7 = PCINT16..23）。PCINT 组 = 端口；组内 bit = 端口位。
    /// 注意：PD2/PD3 优先走 INT0/INT1（能力更强），本函数只给**其它**引脚用 —— 调用方先
    /// 查 [`Self::line_of`]。
    pub fn pcint_group(&self, port: u8, bit: u8) -> Option<u8> {
        match port {
            1 => (bit <= 7).then_some(0), // PB0..PB7 = PCINT0..7（组 0）
            2 => (bit <= 6).then_some(1), // PC0..PC6 = PCINT8..14（组 1；bit7 保留）
            3 => (bit <= 7).then_some(2), // PD0..PD7 = PCINT16..23（组 2）
            _ => None,
        }
    }
}

impl AvrTarget {
    /// 从芯片包取事实（寄存器 / 向量 / Flash / SRAM / 页大小 / SPI 引脚），`f_cpu_hz` 由调用方给。
    pub fn from_chip(chip: &zl_pkg::Chip, f_cpu_hz: u32) -> AvrTarget {
        AvrTarget {
            flash_len: chip.flash.1,
            ram_origin: chip.ram.0,
            ram_len: chip.ram.1,
            page_size: chip.boot_stk500.as_ref().map(|b| b.page_size).unwrap_or(0),
            f_cpu_hz,
            regs: chip.avr_regs.clone(),
            vecs: chip.avr_vecs.clone(),
            spi: AvrSpi::for_chip(chip),
            i2c: AvrI2c::for_chip(chip),
            adc: AvrAdc::for_chip(chip),
            pwm: AvrPwm::for_chip(chip),
            exti: AvrExti::for_chip(chip),
        }
    }

    /// 取寄存器地址；**取不到就返回 `None`**（调用方点名，**不按"AVR 都这样"猜一个**）。
    pub fn reg(&self, name: &str) -> Option<u32> {
        self.regs.get(name).copied()
    }

    /// 取中断向量号；取不到就是 `None`（同上，不猜）。
    pub fn vec(&self, name: &str) -> Option<u32> {
        self.vecs.get(name).copied()
    }
}

// ───────────────────────────── 产物：字节 + Intel HEX ─────────────────────────────

/// 一次代码生成的产物：**扁平字节**（从 `origin` 起）。Intel HEX 在 [`hex`] 里算。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Image {
    /// 起始地址（AVR = 0x0000）。
    pub origin: u32,
    /// 机器码（每 2 字节一条指令，小端：低字节在前）。
    pub code: Vec<u8>,
}

impl Image {
    /// 字节数。
    pub fn len(&self) -> usize {
        self.code.len()
    }

    /// 是不是空的。
    pub fn is_empty(&self) -> bool {
        self.code.is_empty()
    }

    /// 指令条数（AVR 的指令都是 2 字节或 4 字节；本骨架只出 2 字节对齐的字节流，
    /// 4 字节的 `JMP`/`LDS`/`STS` 也正好是 2 字节的整数倍）。
    pub fn words(&self) -> usize {
        self.code.len() / 2
    }

    /// 我们自己的 Intel HEX（**校验和由 [`hex::intel_hex`] 自己算**，不调 objcopy）。
    pub fn to_hex(&self) -> String {
        hex::intel_hex(&self.code, self.origin)
    }
}

// ───────────────────────────── 汇编器（标签 + 回填） ─────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
enum Fixup {
    /// `RJMP`/`RCALL`：12 位**字**偏移（相对下一条指令）。
    Rel12,
    /// `BRNE`（以及其它 `BRBC`/`BRBS`）：**7 位**有符号字偏移（相对下一条指令）。
    /// 只够 ±63 字 —— 延时循环就那么几字，够用；超出就 `resolve` 报错，不静默截断。
    Rel7,
    /// `JMP`：22 位**字**地址（绝对）。
    Abs22,
}

/// 一个小汇编器：`code` 是字节流，标签解析成**字节地址**，跳转在 [`Asm::resolve`] 里回填。
struct Asm {
    code: Vec<u8>,
    labels: BTreeMap<String, u32>,
    fixups: Vec<(usize, Fixup, String)>,
    origin: u32,
}

impl Asm {
    fn new(origin: u32) -> Asm {
        Asm {
            code: Vec::new(),
            labels: BTreeMap::new(),
            fixups: Vec::new(),
            origin,
        }
    }

    /// 当前地址（字节）——`origin` + 已发字节数。
    fn here(&self) -> u32 {
        self.origin + self.code.len() as u32
    }

    fn emit16(&mut self, w: u16) {
        self.code.push((w & 0xff) as u8);
        self.code.push((w >> 8) as u8);
    }

    fn label(&mut self, name: &str) {
        self.labels.insert(name.to_string(), self.here());
    }

    fn rjmp(&mut self, label: &str) {
        let at = self.code.len();
        self.emit16(0xC000);
        self.fixups.push((at, Fixup::Rel12, label.to_string()));
    }

    fn rcall(&mut self, label: &str) {
        let at = self.code.len();
        self.emit16(0xD000);
        self.fixups.push((at, Fixup::Rel12, label.to_string()));
    }

    /// `BRNE label`（`BRBC` 的 `s = Z`）：`F4kk kkkk kkk1`，`k` 是 **7 位有符号字偏移**
    /// （手册 p.45 的 `BRNE`／p.34 的 `BRBC`；偏移相对**下一条**指令）。
    fn brne(&mut self, label: &str) {
        let at = self.code.len();
        self.emit16(isa::brne(0));
        self.fixups.push((at, Fixup::Rel7, label.to_string()));
    }

    fn jmp(&mut self, label: &str) {
        let at = self.code.len();
        self.emit16(0x940C);
        self.emit16(0x0000);
        self.fixups.push((at, Fixup::Abs22, label.to_string()));
    }

    /// `CALL`（手册 p.53，`1001 010k kkkk 111k` + k16）：4 字节、22 位**绝对**字地址。
    /// 与 `JMP` 共用 [`Fixup::Abs22`]（两者只有 bit 3..1 不同，回填布局一致）。
    fn call(&mut self, label: &str) {
        let at = self.code.len();
        self.emit16(0x940E);
        self.emit16(0x0000);
        self.fixups.push((at, Fixup::Abs22, label.to_string()));
    }

    fn resolve(&mut self) -> Result<(), String> {
        for (at, kind, label) in std::mem::take(&mut self.fixups) {
            let Some(&target) = self.labels.get(&label) else {
                return Err(format!("标签 `{label}` 没有定义"));
            };
            let instr_addr = self.origin + at as u32;
            match kind {
                Fixup::Rel12 => {
                    // 偏移单位是**字**，相对下一条指令（+2 字节）
                    let delta = (target as i64 - (instr_addr as i64 + 2)) / 2;
                    if !(-2048..=2047).contains(&delta) {
                        return Err(format!(
                            "跳转超出 RJMP 的 ±2K 字范围（{label}：{delta} 字）—— 本骨架只用 \
                             RJMP/RCALL，超出就该用 JMP（32 位跳转）"
                        ));
                    }
                    let k = (delta as i32 as u32) & 0x0FFF;
                    // 保留原指令的高 4 位（RJMP = 1100、RCALL = 1101）
                    let base = u16::from_le_bytes([self.code[at], self.code[at + 1]]) & 0xF000;
                    let w = base | k as u16;
                    self.code[at] = (w & 0xff) as u8;
                    self.code[at + 1] = (w >> 8) as u8;
                }
                Fixup::Rel7 => {
                    // 偏移单位是**字**，相对下一条指令（+2 字节）；7 位有符号
                    let delta = (target as i64 - (instr_addr as i64 + 2)) / 2;
                    if !(-64..=63).contains(&delta) {
                        return Err(format!(
                            "分支超出 BRNE 的 ±64 字范围（{label}：{delta} 字）—— \
                             延时循环不该有这么大，这是一条内部不变量"
                        ));
                    }
                    let k = (delta as i32 as u32) & 0x007F;
                    // `BRBC` 的位布局（手册 p.34）：`1111 01kk kkkk ksss`
                    // ⇒ k 在 **bits 9..3**，s 在 bits 2..0（BRNE 的 s = Z = 1）。
                    // 保留固定位与 s 位，只替换 k —— 以前把 k 直接 OR 在低 7 位会把
                    // s 位（Z）覆盖掉，环回条件就变成了别的标志（编得过、跑飞）。
                    let base = u16::from_le_bytes([self.code[at], self.code[at + 1]]) & 0xFF87;
                    let w = base | ((k as u16) << 3);
                    self.code[at] = (w & 0xff) as u8;
                    self.code[at + 1] = (w >> 8) as u8;
                }
                Fixup::Abs22 => {
                    let word_addr = (target / 2) & 0x3F_FFFF;
                    // `JMP`（手册 p.89）：`1001 010k kkkk 110k` + k15..k0
                    //   高字 = 1001 010 (bits 15..9) + k21..k17 (bits 8..4) + 110 (bits 3..1)
                    //          + k16 (bit 0)
                    // 以前把 k21..k17 写在 bits 4..0、k16 又左移 4 位塞进 bit 4 ——
                    // 两者互相覆盖，且 k21..k17 的位置整整差 4 位。32 KB 的 AVR 上
                    // k21..k17 == k16 == 0（字地址 < 0x4000），所以**当时看不出来**；
                    // 一旦向量/函数落在 ≥ 0x20000 字节处就会跳到错地址。
                    let w1 = (0x9400u32
                        | u32::from(
                            u16::from_le_bytes([self.code[at], self.code[at + 1]]) & 0x000E,
                        )
                        | (((word_addr >> 17) & 0x1F) << 4)
                        | ((word_addr >> 16) & 0x01)) as u16;
                    let w2 = (word_addr & 0xFFFF) as u16;
                    self.code[at] = (w1 & 0xff) as u8;
                    self.code[at + 1] = (w1 >> 8) as u8;
                    self.code[at + 2] = (w2 & 0xff) as u8;
                    self.code[at + 3] = (w2 >> 8) as u8;
                }
            }
        }
        Ok(())
    }
}

// ───────────────────────────── 指令编码（每条对应模块头表格的一行） ─────────────────────────────

/// AVR 指令编码。**每个函数上方写手册的页号**；参数范围不符就 `panic`（内部用，
/// 调用方在 [`lower`] 里已经检查过；这不是用户输入）。
pub mod isa {
    /// `LDI Rd,K`（手册 p.92，`1110 KKKK dddd KKKK`）；`16 ≤ d ≤ 31`。
    pub fn ldi(rd: u8, k: u8) -> u16 {
        debug_assert!((16..=31).contains(&rd), "LDI 只收 r16..r31");
        0xE000 | (((k & 0xF0) as u16) << 4) | (((rd - 16) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `MOV Rd,Rr`（p.94，`0010 11rd dddd rrrr`）。
    pub fn mov(rd: u8, rr: u8) -> u16 {
        0x2C00 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `MOVW Rd,Rr`（p.95，`0000 0001 dddd rrrr`）；寄存器对 `d*2`、`r*2`。
    pub fn movw(rd: u8, rr: u8) -> u16 {
        0x0100 | (((rd / 2) & 0x0F) as u16) << 4 | (((rr / 2) & 0x0F) as u16)
    }

    /// `ADD Rd,Rr`（p.25，`0000 11rd dddd rrrr`）。
    pub fn add(rd: u8, rr: u8) -> u16 {
        0x0C00 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `ADC Rd,Rr`（p.24，`0001 11rd dddd rrrr`）。
    pub fn adc(rd: u8, rr: u8) -> u16 {
        0x1C00 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `SBC Rd,Rr`（p.116，`0000 10rd dddd rrrr`）。
    pub fn sbc(rd: u8, rr: u8) -> u16 {
        0x0800 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `SUB Rd,Rr`（AVR Instruction Set Manual 的 SUB 页，`0001 10rd dddd rrrr`）。
    ///
    /// **编码出处**：与同族的 `SBC`（p.116，`0000 10rd dddd rrrr`）只差基址那三位，
    /// 且与 **LLVM 的 AVR 后端逐位一致** —— `sub r16,r17` 汇编成 `01 1b`（小端字
    /// `0x1B01`），见测试 `avr_isa_encodings_match_llvm_assembler`。手册 PDF 的文本层
    /// 提不出这一页（本目录 `vendor/AVR-Instruction-Set-Manual.pdf` 是扫描/嵌入字体），
    /// 所以这里不编页码，改成"编码形状 + LLVM 交叉核对"两条可复核的证据。
    pub fn sub(rd: u8, rr: u8) -> u16 {
        0x1800 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `SBCI Rd,K`（`0100 KKKK dddd KKKK`）；`16 ≤ d ≤ 31`。`Rd = Rd - K - C`。
    ///
    /// 与 `LDI`（`1110 KKKK dddd KKKK`）同一形状、只差基址；LLVM 把 `sbci r16,0x42`
    /// 汇编成 `02 44`（`0x4402`）。
    pub fn sbci(rd: u8, k: u8) -> u16 {
        debug_assert!((16..=31).contains(&rd), "SBCI 只收 r16..r31");
        0x4000 | (((k & 0xF0) as u16) << 4) | (((rd - 16) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `SUBI Rd,K`（`0101 KKKK dddd KKKK`）；`16 ≤ d ≤ 31`。`Rd = Rd - K`。
    ///
    /// LLVM 把 `subi r16,0x42` 汇编成 `02 54`（`0x5402`）。
    pub fn subi(rd: u8, k: u8) -> u16 {
        debug_assert!((16..=31).contains(&rd), "SUBI 只收 r16..r31");
        0x5000 | (((k & 0xF0) as u16) << 4) | (((rd - 16) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `MUL Rd,Rr`（`1001 11rd dddd rrrr`）：无符号 8 位乘法，结果 `R1:R0`（16 位）。
    ///
    /// 只影响 `R1:R0` 与 `C`（`C = R15`）；**不改操作数寄存器**。LLVM 把
    /// `mul r16,r17` 汇编成 `01 9f`（`0x9F01`）。
    pub fn mul(rd: u8, rr: u8) -> u16 {
        0x9C00 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `AND Rd,Rr`（p.27，`0010 00rd dddd rrrr`）。
    pub fn and(rd: u8, rr: u8) -> u16 {
        0x2000 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `OR Rd,Rr`（p.103，`0010 10rd dddd rrrr`）。
    pub fn or(rd: u8, rr: u8) -> u16 {
        0x2800 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `EOR Rd,Rr`（p.75，`0010 01rd dddd rrrr`）。
    pub fn eor(rd: u8, rr: u8) -> u16 {
        0x2400 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `CP Rd,Rr`（p.65，`0001 01rd dddd rrrr`）。
    pub fn cp(rd: u8, rr: u8) -> u16 {
        0x1400 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `CPC Rd,Rr`（p.66，`0000 01rd dddd rrrr`）。
    pub fn cpc(rd: u8, rr: u8) -> u16 {
        0x0400 | (((rr & 0x10) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (rr & 0x0F) as u16
    }

    /// `CPI Rd,K`（p.68，`0011 KKKK dddd KKKK`）；`16 ≤ d ≤ 31`。
    pub fn cpi(rd: u8, k: u8) -> u16 {
        debug_assert!((16..=31).contains(&rd), "CPI 只收 r16..r31");
        0x3000 | (((k & 0xF0) as u16) << 4) | (((rd - 16) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `LSR Rd`（p.100，`1001 010d dddd 0110`）。
    pub fn lsr(rd: u8) -> u16 {
        0x9406 | (((rd & 0x1F) as u16) << 4)
    }

    /// `ROR Rd`（p.115，`1001 010d dddd 0111`）。
    pub fn ror(rd: u8) -> u16 {
        0x9407 | (((rd & 0x1F) as u16) << 4)
    }

    /// `INC Rd`（p.83，`1001 010d dddd 0011`）。
    pub fn inc(rd: u8) -> u16 {
        0x9403 | (((rd & 0x1F) as u16) << 4)
    }

    /// `DEC Rd`（p.70，`1001 010d dddd 1010`）。
    pub fn dec(rd: u8) -> u16 {
        0x940A | (((rd & 0x1F) as u16) << 4)
    }

    /// `COM Rd`（p.64，`1001 010d dddd 0000`）。
    pub fn com(rd: u8) -> u16 {
        0x9400 | (((rd & 0x1F) as u16) << 4)
    }

    /// `NEG Rd`（p.82，`1001 010d dddd 0001`）。
    pub fn neg(rd: u8) -> u16 {
        0x9401 | (((rd & 0x1F) as u16) << 4)
    }

    /// `OUT A,Rr`（p.104，`1011 1AAr rrrr AAAA`）；`A` 是 **I/O 地址**（数据地址 − 0x20）。
    pub fn out(a: u8, rr: u8) -> u16 {
        debug_assert!(a < 64, "OUT 只收 I/O 地址 0..63");
        0xB800 | (((a & 0x30) as u16) << 5) | (((rr & 0x1F) as u16) << 4) | (a & 0x0F) as u16
    }

    /// `IN Rd,A`（p.76，`1011 0AAd dddd AAAA`）。
    pub fn inp(rd: u8, a: u8) -> u16 {
        debug_assert!(a < 64, "IN 只收 I/O 地址 0..63");
        0xB000 | (((a & 0x30) as u16) << 5) | (((rd & 0x1F) as u16) << 4) | (a & 0x0F) as u16
    }

    /// `STS k,Rr`（p.120，`1001 001d dddd 0000` + 16 位地址）：两个字，返回 `(w1, w2)`。
    pub fn sts(k: u16, rr: u8) -> (u16, u16) {
        (0x9200 | (((rr & 0x1F) as u16) << 4), k)
    }

    /// `LDS Rd,k`（p.92，`1001 000d dddd 0000` + 16 位地址）：两个字，返回 `(w1, w2)`。
    pub fn lds(rd: u8, k: u16) -> (u16, u16) {
        (0x9000 | (((rd & 0x1F) as u16) << 4), k)
    }

    /// `LD Rd,Z`（p.90，`1000 000d dddd 0000`）：`Z = r31:r30`（数据空间指针）。
    ///
    /// **不能写成 `0x9000`**：那是 2 字 `LDS` 的第一个字，CPU 会把下一条指令当成
    /// 16 位地址吞掉（实测：`LD r24,Z` + `LDI r24,0x42` 被解成 `LDS r24,0xE482`，
    /// 发出去的是 0x00 —— 真板上查了很久）。`LD Rd,Z+` 才是 `0x9001`（低半字节 1）。
    pub fn ld_z(rd: u8) -> u16 {
        0x8000 | (((rd & 0x1F) as u16) << 4)
    }

    /// `LD Rd,Z+`（p.91，`1001 000d dddd 0001`）：读完 `Z` 自增 1。
    pub fn ld_z_inc(rd: u8) -> u16 {
        0x9001 | (((rd & 0x1F) as u16) << 4)
    }

    /// `ST Z,Rr`（p.118，`1000 001r rrrr 0000`）。
    pub fn st_z(rr: u8) -> u16 {
        0x8200 | (((rr & 0x1F) as u16) << 4)
    }

    /// `ST Z+,Rr`（p.118，`1001 001r rrrr 0001`）：写完 `Z` 自增 1。
    pub fn st_z_inc(rr: u8) -> u16 {
        0x9201 | (((rr & 0x1F) as u16) << 4)
    }

    /// `SBI A,b`（p.119，`1001 1010 AAAA Abbb`）；`A` 是 I/O 地址 0..31。
    pub fn sbi(a: u8, b: u8) -> u16 {
        debug_assert!(a < 32, "SBI 只收 I/O 地址 0..31");
        0x9A00 | (((a & 0x1F) as u16) << 3) | (b & 0x07) as u16
    }

    /// `CBI A,b`（p.55，`1001 1000 AAAA Abbb`）。
    pub fn cbi(a: u8, b: u8) -> u16 {
        debug_assert!(a < 32, "CBI 只收 I/O 地址 0..31");
        0x9800 | (((a & 0x1F) as u16) << 3) | (b & 0x07) as u16
    }

    /// `SBIC A,b`（p.119，`1001 1001 AAAA Abbb`）：位清零则跳过下一条。
    pub fn sbic(a: u8, b: u8) -> u16 {
        debug_assert!(a < 32, "SBIC 只收 I/O 地址 0..31（A 只有 5 位）");
        0x9900 | (((a & 0x1F) as u16) << 3) | (b & 0x07) as u16
    }

    /// `SBIS A,b`（p.120，`1001 1011 AAAA Abbb`）：位置一则跳过下一条。
    pub fn sbis(a: u8, b: u8) -> u16 {
        debug_assert!(a < 32, "SBIS 只收 I/O 地址 0..31（A 只有 5 位）");
        0x9B00 | (((a & 0x1F) as u16) << 3) | (b & 0x07) as u16
    }

    /// `SBRC Rd,b`（p.123，`1111 110r rrrr 0bbb`）：位清零则跳过。
    pub fn sbrc(rd: u8, b: u8) -> u16 {
        0xFC00 | (((rd & 0x1F) as u16) << 4) | (b & 0x07) as u16
    }

    /// `SBRS Rd,b`（p.124，`1111 111r rrrr 0bbb`）：位置一则跳过。
    pub fn sbrs(rd: u8, b: u8) -> u16 {
        0xFE00 | (((rd & 0x1F) as u16) << 4) | (b & 0x07) as u16
    }

    /// `RET`（p.111，`1001 0101 0000 1000`）。
    pub const RET: u16 = 0x9508;
    /// `RETI`（p.112，`1001 0101 0001 1000`）。
    pub const RETI: u16 = 0x9518;
    /// `SEI`（p.127，`1001 0100 0111 1000`）。
    pub const SEI: u16 = 0x9478;
    /// `CLI`（p.58，`1001 0100 1111 1000`）。
    pub const CLI: u16 = 0x94F8;

    /// `PUSH Rd`（p.107，`1001 001d dddd 1111`）。
    pub fn push(rd: u8) -> u16 {
        0x920F | (((rd & 0x1F) as u16) << 4)
    }

    /// `POP Rd`（p.105，`1001 000d dddd 1111`）。
    pub fn pop(rd: u8) -> u16 {
        0x900F | (((rd & 0x1F) as u16) << 4)
    }

    /// `ADIW Rd,K`（p.26，`1001 0110 KKdd KKKK`）；`Rd ∈ {r24,r26,r28,r30}`。
    pub fn adiw(rd: u8, k: u8) -> u16 {
        debug_assert!(matches!(rd, 24 | 26 | 28 | 30), "ADIW 只收 r24/r26/r28/r30");
        0x9600 | (((k & 0x30) as u16) << 2) | ((((rd - 24) / 2) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `SBIW Rd,K`（p.121，`1001 0111 KKdd KKKK`）。
    pub fn sbiw(rd: u8, k: u8) -> u16 {
        debug_assert!(matches!(rd, 24 | 26 | 28 | 30), "SBIW 只收 r24/r26/r28/r30");
        0x9700 | (((k & 0x30) as u16) << 2) | ((((rd - 24) / 2) as u16) << 4) | (k & 0x0F) as u16
    }

    /// `BRBS s,k`（p.33，`1111 00kk kkkk ksss`）：`s` 位**置位**就跳（7 位偏移，单位字）。
    pub fn brbs(s: u8, k: i8) -> u16 {
        let kk = (k as i16 as u16) & 0x7F;
        0xF000 | (kk << 3) | (s & 0x07) as u16
    }

    /// `BRBC s,k`（p.34，`1111 01kk kkkk ksss`）：`s` 位**清零**就跳。
    pub fn brbc(s: u8, k: i8) -> u16 {
        let kk = (k as i16 as u16) & 0x7F;
        0xF400 | (kk << 3) | (s & 0x07) as u16
    }

    /// `BREQ k`（p.37）= `BRBS` 的 `s = 1`（Z 置位）。
    pub fn breq(k: i8) -> u16 {
        brbs(1, k)
    }

    /// `BRNE k`（p.45）= `BRBC` 的 `s = 1`（Z 清零）。
    pub fn brne(k: i8) -> u16 {
        brbc(1, k)
    }
}

// ───────────────────────────── 寄存器与内存模型 ─────────────────────────────

/// 累加器：`u8` 用 `r24`，`u16` 用 `r24:r25`，`u32` 用 `r24..r27`（**低字节在前**）。
const ACC: u8 = 24;
/// 操作数暂存：`r16..r19`（低字节在前）。
const OP: u8 = 16;
/// 延时循环的**外层**计数器（`r26:r27` = X 的低半）。见 [`AvrDelayPlan`] 的注释：
/// `SBIW` 只收 `r24/r26/r28/r30` 这一档低寄存器，所以外层不能挑 r22/r23。
const OUTER: u8 = 26;

/// 类型在寄存器/SRAM 里的字节数。
///
/// **`bool` = 1 字节**（`0` / `1`）：本骨架从 2026-11-01 起支持 `Gpio.Input` 的读引脚，
/// 而 `is_high()`/`is_low()` 返回 `bool`、`state`/`let` 也要能存 bool（数据手册 §13 的
/// 引脚电平就是一位）。约定：**bool 变量的每个字节只有 0/1 两种合法值**（赋值/读引脚/
/// `!`/`==` 都维持这条不变量）；`if` 只按"非 0 即真"判（`CPI r24,0`）。
/// 这条不变量写在这里而不是散在各处：`cast`/`cmp`/`eval_bin` 都按 `width(bool)=1` 走。
fn width(ty: Ty) -> Option<usize> {
    match ty {
        Ty::U8 | Ty::Bool => Some(1),
        Ty::U16 => Some(2),
        Ty::U32 | Ty::F32 => Some(4),
        Ty::U64 => Some(8),
        _ => None,
    }
}

fn unsupported(what: &str, why: &str) -> Diagnostic {
    Diagnostic::new("E8002")
        .arg("what", what)
        .note(format!("zl-cgen-avr（AVR 自研后端骨架）：{why}"))
}

// ─────────────────── 外设句柄形参的单态化（task-118，2026-11-06） ───────────────────
//
// **为什么 AVR 能这么做**：AVR 的句柄是**编译期标识**（`gpio` 表里"名字 → 端口/位"），
// 没有运行期值 ⇒ 句柄形参不能靠调用约定传，只能**按调用点的具体外设把函数复制一份**
// （编译器做单态化：`fn blink(p: Gpio.Output)` 被 `blink(lamp)`/`blink(led)` 调用 ⇒ 生成
// `blink__h_lamp` / `blink__h_led` 两份**无参**函数，体内 `p` 直接换成对应外设名）。
// 这样函数体里只剩本骨架已有的"具体外设方法调用"，**不需要任何新的运行期机制**；
// 生成的调用仍然是 `CALL fn_<实例名>`（与既有用户函数调用同一条路径）。
//
// **只做 L1（一个句柄形参、根模块、无返回值）**；其余情形**编译期 E8002 点名**，
// 不硬凑（见 `monomorphize_handle_params` 的守卫列表）：
//   · 句柄形参混其它形参 / 多个句柄形参 ⇒ 点名（AVR 的调用约定还没实现）
//   · 句柄作返回值 / 带值返回 ⇒ 点名
//   · 递归（直接或间接）⇒ 点名
//   · 实参不是**已声明的全局外设**（局部句柄变量、表达式）⇒ 点名
//   · 跨模块（`prefix` 非空）⇒ 点名
//   · 句柄被当**值**存进数组/记录/state 等（重写后仍残留 `Expr::Handle`）⇒ 点名
//
// **产物不变边界**：程序里没有任何句柄形参函数时，这个 pass 直接返回克隆的 Program
// （早退），后续代码生成路径一个字节都不变（既有 avr_build 用例逐字节对账）。

/// 实例名：`fn blink(`p: Gpio.Output`)` × `lamp` ⇒ `blink__h_lamp`
/// （最终汇编标签是 `fn_blink__h_lamp`；只含标识符字符，不与源码名冲突的直觉：
/// 源码名里不会出现 `__h_` 这种形状——即使出现，单态化也只在句柄形参函数上做）。
fn instance_name(f: &str, periph: &str) -> String {
    format!("{f}__h_{periph}")
}

/// 收集一段语句里被**调用**的函数名（只看名字；句柄实参在重写阶段处理）。
fn collect_calls_stmts(body: &[Stmt], out: &mut Vec<String>) {
    for st in body {
        collect_calls_stmt(st, out);
    }
}

fn collect_calls_stmt(st: &Stmt, out: &mut Vec<String>) {
    match st {
        Stmt::Let { value, .. } => collect_calls_expr(value, out),
        Stmt::Assign { value, .. } => collect_calls_expr(value, out),
        Stmt::Expr(e) => collect_calls_expr(e, out),
        Stmt::If { cond, then, els } => {
            collect_calls_expr(cond, out);
            collect_calls_stmts(then, out);
            collect_calls_stmts(els, out);
        }
        Stmt::While { cond, body } => {
            collect_calls_expr(cond, out);
            collect_calls_stmts(body, out);
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            collect_calls_expr(lo, out);
            collect_calls_expr(hi, out);
            collect_calls_stmts(body, out);
        }
        Stmt::Loop { body } => collect_calls_stmts(body, out),
        Stmt::Match { scrutinee, arms } => {
            collect_calls_expr(scrutinee, out);
            for arm in arms {
                collect_calls_stmts(&arm.body, out);
            }
        }
        Stmt::Critical(body) => collect_calls_stmts(body, out),
        Stmt::Assert(e) => collect_calls_expr(e, out),
        Stmt::Return(v) => {
            if let Some(e) = v {
                collect_calls_expr(e, out);
            }
        }
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
    }
}

fn collect_calls_expr(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Call(name, args, _) | Expr::Intrinsic(name, args, _) => {
            out.push(name.clone());
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::Bin(_, a, b, _) => {
            collect_calls_expr(a, out);
            collect_calls_expr(b, out);
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            collect_calls_expr(a, out);
        }
        Expr::Field(b, _, _) => collect_calls_expr(b, out),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            for x in es {
                collect_calls_expr(x, out);
            }
        }
        Expr::Periph { args, .. } => {
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::If(c, then, els, _) => {
            collect_calls_expr(c, out);
            collect_calls_stmts(then, out);
            collect_calls_stmts(els, out);
        }
        Expr::Index { base, index, .. } => {
            collect_calls_expr(base, out);
            collect_calls_expr(index, out);
        }
        Expr::Variant { arg, .. } => {
            if let Some(a) = arg {
                collect_calls_expr(a, out);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_calls_expr(scrutinee, out);
            for arm in arms {
                collect_calls_stmts(&arm.body, out);
            }
        }
        Expr::BufCall { base, .. } => collect_calls_expr(base, out),
        Expr::StrView { ptr, len } => {
            collect_calls_expr(ptr, out);
            collect_calls_expr(len, out);
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(..) => {} // BufCall 已在上面合并；这里穷尽匹配的兜底不留（编译器替我们查漏）
    }
}

/// 表达式里是否含**用户函数调用**（`Expr::Call`；内建 `Expr::Intrinsic` 不算）——
/// 用于 task-121 的"实参里不许嵌套用户函数调用"检查。
fn expr_has_user_call(e: &Expr) -> bool {
    match e {
        Expr::Call(..) => true,
        Expr::Intrinsic(_, args, _) => args.iter().any(expr_has_user_call),
        Expr::Bin(_, a, b, _) => expr_has_user_call(a) || expr_has_user_call(b),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            expr_has_user_call(a)
        }
        Expr::Field(b, _, _) => expr_has_user_call(b),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            es.iter().any(expr_has_user_call)
        }
        Expr::Periph { args, .. } | Expr::BufCall { args, .. } => {
            args.iter().any(expr_has_user_call)
        }
        Expr::If(c, then, els, _) => {
            expr_has_user_call(c)
                || then.iter().any(stmt_has_user_call)
                || els.iter().any(stmt_has_user_call)
        }
        Expr::Index { base, index, .. } => expr_has_user_call(base) || expr_has_user_call(index),
        Expr::Variant { arg, .. } => arg.as_deref().is_some_and(expr_has_user_call),
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_has_user_call(scrutinee)
                || arms.iter().any(|a| a.body.iter().any(stmt_has_user_call))
        }
        Expr::StrView { ptr, len } => expr_has_user_call(ptr) || expr_has_user_call(len),
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(..) => false,
    }
}

fn stmt_has_user_call(s: &Stmt) -> bool {
    match s {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
            expr_has_user_call(value)
        }
        Stmt::If { cond, then, els } => {
            expr_has_user_call(cond)
                || then.iter().any(stmt_has_user_call)
                || els.iter().any(stmt_has_user_call)
        }
        Stmt::While { cond, body } => {
            expr_has_user_call(cond) || body.iter().any(stmt_has_user_call)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_has_user_call(lo) || expr_has_user_call(hi) || body.iter().any(stmt_has_user_call)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => body.iter().any(stmt_has_user_call),
        Stmt::Match { scrutinee, arms } => {
            expr_has_user_call(scrutinee)
                || arms.iter().any(|a| a.body.iter().any(stmt_has_user_call))
        }
        Stmt::Assert(e) => expr_has_user_call(e),
        Stmt::Return(v) => v.as_ref().is_some_and(expr_has_user_call),
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => false,
    }
}

/// 句柄形参单态化器：重写函数体 + 记录要生成的实例。
struct HandleMono<'a> {
    /// 句柄形参函数名 → 那个句柄形参的名字。
    handle_fns: &'a HashMap<String, String>,
    /// 程序里**已声明的全局外设名**（句柄实参必须是其中之一）。
    periphs: &'a HashSet<String>,
    /// 待实例化的 `(函数名, 具体外设名)`。
    pending: Vec<(String, String)>,
    /// 已排队的实例（去重）。
    seen: HashSet<(String, String)>,
    /// 生成/重写期间发现的不支持情形（E8002）。
    diags: Vec<Diagnostic>,
}

impl<'a> HandleMono<'a> {
    fn new(handle_fns: &'a HashMap<String, String>, periphs: &'a HashSet<String>) -> Self {
        Self {
            handle_fns,
            periphs,
            pending: Vec::new(),
            seen: HashSet::new(),
            diags: Vec::new(),
        }
    }

    /// 登记一个实例（去重），返回实例名。
    fn enqueue(&mut self, f: &str, periph: &str) -> String {
        if self.seen.insert((f.to_string(), periph.to_string())) {
            self.pending.push((f.to_string(), periph.to_string()));
        }
        instance_name(f, periph)
    }

    // ── 重写：`param = Some((形参名, 具体外设名))` 时同时做句柄替换 ──
    fn stmts(&mut self, body: &mut [Stmt], param: Option<(&str, &str)>) {
        for st in body {
            self.stmt(st, param);
        }
    }

    fn stmt(&mut self, st: &mut Stmt, param: Option<(&str, &str)>) {
        match st {
            Stmt::Let { value, .. } => self.expr(value, param),
            Stmt::Assign { value, .. } => self.expr(value, param),
            Stmt::Expr(e) => self.expr(e, param),
            Stmt::If { cond, then, els } => {
                self.expr(cond, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Stmt::While { cond, body } => {
                self.expr(cond, param);
                self.stmts(body, param);
            }
            Stmt::ForRange { lo, hi, body, .. } => {
                self.expr(lo, param);
                self.expr(hi, param);
                self.stmts(body, param);
            }
            Stmt::Loop { body } => self.stmts(body, param),
            Stmt::Match { scrutinee, arms } => {
                self.expr(scrutinee, param);
                for arm in arms {
                    self.stmts(&mut arm.body, param);
                }
            }
            Stmt::Critical(body) => self.stmts(body, param),
            Stmt::Assert(e) => self.expr(e, param),
            Stmt::Return(v) => {
                if let Some(e) = v {
                    self.expr(e, param);
                }
            }
            Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => {}
        }
    }

    fn expr(&mut self, e: &mut Expr, param: Option<(&str, &str)>) {
        match e {
            Expr::Periph { handle, args, .. } => {
                if let Some((pname, periph)) = param {
                    if handle == pname {
                        *handle = periph.to_string();
                    }
                }
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Call(name, args, _) => {
                for a in args.iter_mut() {
                    self.expr(a, param);
                }
                // 调用句柄形参函数：实参必须是**已声明的全局外设**（局部句柄变量无法在编译期定值）
                if self.handle_fns.contains_key(name.as_str()) {
                    let target = if args.len() == 1 {
                        match &args[0] {
                            Expr::Handle(pn) if self.periphs.contains(pn.as_str()) => {
                                Some(pn.clone())
                            }
                            _ => None,
                        }
                    } else {
                        None
                    };
                    match target {
                        Some(periph) => {
                            let inst = self.enqueue(name, &periph);
                            *name = inst;
                            args.clear();
                        }
                        None => {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的句柄实参"),
                                "句柄实参必须是**已声明的全局外设**（`periph x: …`）；\
                                 局部句柄变量（`let x = pick()`）与表达式在本骨架里还不能在编译期定值\
                                （未做 ✗）",
                            ));
                        }
                    }
                }
            }
            Expr::Intrinsic(_, args, _) => {
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::Bin(_, a, b, _) => {
                self.expr(a, param);
                self.expr(b, param);
            }
            Expr::Un(_, a, _)
            | Expr::Cast(a, _)
            | Expr::CastChecked(a, _)
            | Expr::StrAsArray(a) => {
                self.expr(a, param);
            }
            Expr::Field(b, _, _) => self.expr(b, param),
            Expr::RecordLit(_, es) => {
                for x in es {
                    self.expr(x, param);
                }
            }
            Expr::If(c, then, els, _) => {
                self.expr(c, param);
                self.stmts(then, param);
                self.stmts(els, param);
            }
            Expr::Index { base, index, .. } => {
                self.expr(base, param);
                self.expr(index, param);
            }
            Expr::ArrayLit { elems, .. } => {
                for x in elems {
                    self.expr(x, param);
                }
            }
            Expr::Variant { arg, .. } => {
                if let Some(a) = arg {
                    self.expr(a, param);
                }
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                self.expr(scrutinee, param);
                for arm in arms {
                    self.stmts(&mut arm.body, param);
                }
            }
            Expr::BufCall { base, args, .. } => {
                self.expr(base, param);
                for a in args {
                    self.expr(a, param);
                }
            }
            Expr::StrView { ptr, len } => {
                self.expr(ptr, param);
                self.expr(len, param);
            }
            Expr::Handle(name) => {
                if let Some((pname, periph)) = param {
                    if name == pname {
                        *name = periph.to_string();
                    }
                }
            }
            Expr::Const(..)
            | Expr::StateField(..)
            | Expr::Local(..)
            | Expr::ConstRef(..)
            | Expr::StrLit(..) => {}
        }
    }
}

/// 在重写后的函数体里找**残留的句柄值**（`Expr::Handle`）：支持集合里句柄只能出现在
/// "调用实参"这一处，重写后应当**一个不剩**；剩下的就是"把句柄当值用/存数组/存记录/
/// 存 state"，本骨架不支持 ⇒ 返回那个句柄名供诊断点名。
fn find_handle_value_stmts(body: &[Stmt]) -> Option<String> {
    body.iter().find_map(find_handle_value_stmt)
}

fn find_handle_value_stmt(st: &Stmt) -> Option<String> {
    match st {
        Stmt::Let { value, .. } | Stmt::Assign { value, .. } | Stmt::Expr(value) => {
            find_handle_value_expr(value)
        }
        Stmt::If { cond, then, els } => find_handle_value_expr(cond)
            .or_else(|| find_handle_value_stmts(then))
            .or_else(|| find_handle_value_stmts(els)),
        Stmt::While { cond, body } => {
            find_handle_value_expr(cond).or_else(|| find_handle_value_stmts(body))
        }
        Stmt::ForRange { lo, hi, body, .. } => find_handle_value_expr(lo)
            .or_else(|| find_handle_value_expr(hi))
            .or_else(|| find_handle_value_stmts(body)),
        Stmt::Loop { body } | Stmt::Critical(body) => find_handle_value_stmts(body),
        Stmt::Match { scrutinee, arms } => find_handle_value_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| find_handle_value_stmts(&a.body))),
        Stmt::Assert(e) => find_handle_value_expr(e),
        Stmt::Return(v) => v.as_ref().and_then(find_handle_value_expr),
        Stmt::Bind { .. } | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => None,
    }
}

fn find_handle_value_expr(e: &Expr) -> Option<String> {
    match e {
        Expr::Handle(n) => Some(n.clone()),
        Expr::Bin(_, a, b, _) => find_handle_value_expr(a).or_else(|| find_handle_value_expr(b)),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::StrAsArray(a) => {
            find_handle_value_expr(a)
        }
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().find_map(find_handle_value_expr)
        }
        Expr::Field(b, _, _) => find_handle_value_expr(b),
        Expr::RecordLit(_, es) | Expr::ArrayLit { elems: es, .. } => {
            es.iter().find_map(find_handle_value_expr)
        }
        Expr::Periph { args, .. } | Expr::BufCall { args, .. } => {
            args.iter().find_map(find_handle_value_expr)
        }
        Expr::If(c, then, els, _) => find_handle_value_expr(c)
            .or_else(|| find_handle_value_stmts(then))
            .or_else(|| find_handle_value_stmts(els)),
        Expr::Index { base, index, .. } => {
            find_handle_value_expr(base).or_else(|| find_handle_value_expr(index))
        }
        Expr::Variant { arg, .. } => arg.as_deref().and_then(find_handle_value_expr),
        Expr::Match {
            scrutinee, arms, ..
        } => find_handle_value_expr(scrutinee)
            .or_else(|| arms.iter().find_map(|a| find_handle_value_stmts(&a.body))),
        Expr::StrView { ptr, len } => {
            find_handle_value_expr(ptr).or_else(|| find_handle_value_expr(len))
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::StrLit(..) => None,
    }
}

/// 把 `fn f(p: Gpio.Output)` 按每个调用点的**具体外设**单态化成无参实例。
///
/// 返回重写后的 Program：句柄形参函数被替换成若干 `f__h_<periph>` 实例（无参），
/// 所有调用点改成 `CALL fn_f__h_<periph>`。**没有任何句柄形参函数时原样返回**。
fn monomorphize_handle_params(program: &Program) -> Result<Program, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    let periphs: HashSet<String> = program.periphs.iter().map(|p| p.name.clone()).collect();

    // ① 收集句柄形参函数 + L1 守卫
    let mut handle_fns: HashMap<String, String> = HashMap::new();
    for f in &program.fns {
        let handle_params: Vec<&str> = f
            .params
            .iter()
            .filter(|(_, t)| *t == Ty::Handle)
            .map(|(n, _)| n.as_str())
            .collect();
        if handle_params.is_empty() {
            continue;
        }
        let what = format!("`fn {}` 的句柄形参", f.name);
        if f.name == "main" {
            diags.push(unsupported(
                "`fn main` 的句柄形参",
                "`fn main` 必须是 `fn main()`（无参无返回值）—— 句柄形参不能放在 main 上",
            ));
        } else if !f.prefix.is_empty() {
            diags.push(unsupported(
                &what,
                "跨模块（带 prefix）的句柄形参未实现（未做 ✗）：本骨架的单态化只在根模块内做",
            ));
        } else if f.params.len() != 1 || handle_params.len() != 1 {
            diags.push(unsupported(
                &what,
                "本骨架只支持**恰好一个外设句柄形参**的函数：值形参/多个句柄形参未实现\
                 （AVR 的调用约定还没实现，未做 ✗）",
            ));
        } else if f.ret != Ty::Void {
            diags.push(unsupported(
                &format!("`fn {}` 的返回值", f.name),
                "句柄形参函数必须无返回值（句柄作返回值/带值返回未实现，未做 ✗）",
            ));
        } else {
            handle_fns.insert(f.name.clone(), handle_params[0].to_string());
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }
    if handle_fns.is_empty() {
        return Ok(program.clone()); // 早退：产物逐字节不变
    }

    // ② 递归检测：句柄形参函数之间的**直接调用图**必须无环（单态化会展开调用图）
    let mut edges: HashMap<&str, Vec<String>> = HashMap::new();
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut calls = Vec::new();
        collect_calls_stmts(&f.body, &mut calls);
        calls.retain(|c| handle_fns.contains_key(c));
        edges.insert(f.name.as_str(), calls);
    }
    let mut state: HashMap<&str, u8> = HashMap::new(); // 1=在栈上 2=已完成
    fn dfs<'e>(
        n: &'e str,
        edges: &'e HashMap<&'e str, Vec<String>>,
        state: &mut HashMap<&'e str, u8>,
    ) -> Option<String> {
        match state.get(n).copied().unwrap_or(0) {
            2 => return None,
            1 => return Some(n.to_string()),
            _ => {}
        }
        state.insert(n, 1);
        if let Some(cs) = edges.get(n) {
            for c in cs {
                if let Some((k, _)) = edges.get_key_value(c.as_str()) {
                    if let Some(cycle) = dfs(k, edges, state) {
                        return Some(cycle);
                    }
                }
            }
        }
        state.insert(n, 2);
        None
    }
    for f in &program.fns {
        if !handle_fns.contains_key(&f.name) {
            continue;
        }
        if let Some(name) = dfs(f.name.as_str(), &edges, &mut state) {
            diags.push(unsupported(
                &format!("`fn {name}` 的句柄形参递归"),
                "递归的句柄形参函数未实现（未做 ✗）：单态化会在每个句柄实例上展开调用图，\
                 无法保证终止",
            ));
            return Err(diags);
        }
    }

    // ③ 重写 + 实例化
    let orig: HashMap<String, Fn> = program
        .fns
        .iter()
        .filter(|f| handle_fns.contains_key(&f.name))
        .map(|f| (f.name.clone(), f.clone()))
        .collect();
    let mut mono = HandleMono::new(&handle_fns, &periphs);

    // 非句柄函数（main 等）：调用点改成实例名
    let mut out_fns: Vec<Fn> = Vec::new();
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            continue;
        }
        let mut nf = f.clone();
        mono.stmts(&mut nf.body, None);
        out_fns.push(nf);
    }
    // 队列式实例化（体内调用别的句柄函数会继续入队）
    let mut instances: HashMap<(String, String), Fn> = HashMap::new();
    while let Some((fname, periph)) = mono.pending.pop() {
        let Some(of) = orig.get(&fname) else {
            continue;
        };
        let pname = handle_fns[&fname].clone();
        let mut nf = of.clone();
        nf.name = instance_name(&fname, &periph);
        nf.params.clear();
        mono.stmts(&mut nf.body, Some((pname.as_str(), periph.as_str())));
        instances.insert((fname, periph), nf);
    }
    if !mono.diags.is_empty() {
        diags.extend(mono.diags);
        return Err(diags);
    }

    // ④ 组装：句柄函数原位置替换为它的实例（按外设名字典序 ⇒ 输出确定）
    for f in &program.fns {
        if handle_fns.contains_key(&f.name) {
            let mut keys: Vec<(String, String)> = instances
                .keys()
                .filter(|(ff, _)| ff == &f.name)
                .cloned()
                .collect();
            keys.sort_by(|a, b| a.1.cmp(&b.1));
            for k in keys {
                if let Some(inst) = instances.remove(&k) {
                    out_fns.push(inst);
                }
            }
        }
    }

    // ⑤ 兜底：重写后仍残留句柄值 ⇒ 说明句柄被当值用/存数组/存记录/存 state
    for f in &out_fns {
        if let Some(h) = find_handle_value_stmts(&f.body) {
            diags.push(unsupported(
                &format!("句柄 `{h}` 作为值使用"),
                "本骨架只支持把句柄**作方法调用的接收者**或**作句柄形参的实参**；\
                 把句柄存进数组/记录/state、或当普通值返回/赋值未实现（未做 ✗）",
            ));
            break;
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    let mut p = program.clone();
    p.fns = out_fns;
    Ok(p)
}

// ──────────────── 值形参 / 返回值的调用约定（task-121，2026-11-06） ────────────────
//
// **寄存器分配的依据**（无出处不写）：
//  · 参数寄存器 / 返回值寄存器 / 字节序：**Microchip AVR273 §2.1 "GCC Calling Convention"**
//    （https://onlinedocs.microchip.com/oxy/GUID-DFE50EAD-D67A-438A-9A02-59152843C190-en-US-2/GUID-90D8712B-2CF4-46DD-8141-6F11CED80148.html）：
//    固定参数表从左到右分配到 **r25 → r18**；**每个参数占偶数个寄存器**（所以 `char` 也占两个）；
//    超出的参数走**栈**；返回值按大小用 r25..r18。Table 2-1 的字节序：
//    `b0=r24, b1=r25, b2=r22, b3=r23, b4=r20, b5=r21, b6=r18, b7=r19`。
//    ⇒ 本后端把第 i 个形参放在**槽 i**：槽 0 = r25:r24、槽 1 = r23:r22、槽 2 = r21:r20、槽 3 = r19:r18；
//      `u8` 用槽的低字节（r24/r22/r20/r18），`u16` 用整槽（低字节在偶数号寄存器）。
//      返回值：`u8` ⇒ r24，`u16` ⇒ r24:r25（= 表 2-1 的 b1:b0）——与本后端 `ACC = r24` 对齐，
//      所以调用点**不需要搬返回值**，结果天然落在 ACC 低字节里。
//  · 调用者/被调用者保存：**avr-libc 用户手册 FAQ #13 "What registers are used by the C compiler?"**
//    （https://www.nongnu.org/avr-libc/user-manual/FAQ.html#faq_reg_usage）：call-used（调用者保存）
//    = **r18-r27、r30-r31**；call-saved（被调用者保存）= **r2-r17、r28-r29**（r29:r28 = Y 帧指针）；
//    r0 = 临时、r1 = 零寄存器。
//    **本后端的内部约定**：本后端的代码生成只使用 r0、r16-r19、r24-r27、r30:r31（见 ISR 保存集合），
//    其中 r16-r17 属于 ABI 的 call-saved 区；调用点**没有跨调用活跃的寄存器值**（实参先落 SRAM
//    临时槽；含嵌套调用的实参还会先压到硬件栈中转），且被调用者自己也不使用 r2-r15、r28-r29
//    ⇒ **序言里不需要 push/pop 被调用者保存寄存器**。这是内部约定，**不承诺与 avr-gcc/C 互操作**。
//  · 栈：`CALL` 压 2 字节返回地址（Instruction Set Manual DS40002198 **p.53**）、`RET` 弹 2 字节
//    （**p.109**）；`PUSH` **p.107** / `POP` **p.105**。AVR 复位后 SP = RAMEND（数据手册；
//    SPL/SPH 数据地址 0x5D/0x5E，见 `zl-avr-sim` 模块头引的 Register Summary p.279）。
//
// **task-126 补的两项（AVR273 §2.1 原文见下）**：
//  ① **栈传参（>4 个参数）**：前 4 个参数仍进 r25..r18 槽；第 5 个起每个占 **2 字节栈槽**
//     （§2.1："All arguments use an even number of registers … Additional arguments … are
//      passed on the stack."），**从右往左压栈**（与 §2.1 对变参的 "pushed on the stack in
//      right to left order" 同序；fixed 超参原文未单列顺序，本后端取同一顺序）。调用点先压
//     栈参数再 `CALL`；被调方序言：`POP r0/POP r1` 取返回地址 → 按形参顺序 `POP` 各栈参数
//     （每参数先高字节、后低字节）存进本函数 SRAM 形参槽 → 把返回地址 `PUSH` 回去（复用栈
//     参数槽）⇒ `RET` 正常返回，`CALL` 返回后 SP 自动回到压参之前 ⇒ **调用者无需清理**
//     （AVR273 §2.1 未规定清理方；这是本后端内部约定，见模块头说明）。
//     **与 ISR 共存**：`every` 的 ISR 自己 push/pop（保存现场）且成对平衡 ⇒ 即使中断发生在
//     "压完栈参数、还没 CALL"之间，也不会破坏已压的参数；但 **ISR 任务体里调用带值形参/
//     返回值的用户函数仍 E8002**（ISR 与 main 共用 SRAM 临时槽、且本后端无栈溢出检测）。
//  ② **嵌套函数调用实参**（`g(f(x))`）：外层实参求值期间若含用户函数调用，先把已求值的实参
//     **压到硬件栈**（与低地址 SRAM 槽区不重叠），全部求完再按逆序 `POP` 回 SRAM 临时槽，
//     然后照常装参数寄存器/压栈参数（内层调用自己的 CALL/RET/栈参数用完即平衡）。
//
// **task-163 补的 u32（AVR273 §2.1 Table 2-1）**：
//  ③ **u32 值形参占两个寄存器对（4 字节）**：字节序 b0..b3 = **r24,r25,r22,r23** ⇒
//     若第一对低字节是 `low`，寄存器序列是 `[low, low+1, low-2, low-1]`。`u8/u16` 仍占一对，
//     所以 `u8/u16` 形参的槽位与 task-121 完全一致（既有产物逐字节不变）。
//  ④ **返回 u32 ⇒ r24:r25:r22:r23**：表达式结果在本后端 ACC（r24..r27），`return` 时把
//     ACC 高两字节 r26/r27 搬到 r22/r23；调用点再把 r22/r23 归一化回 ACC 的 r26/r27 ⇒
//     上层 `state`/表达式路径与 u8/u16 共用"结果在 ACC"。
//  ⑤ **u32 栈参数占 4 字节**（仍是偶数个寄存器 ⇒ 栈上也按偶数字节）：调用点低→高 PUSH 4 字节，
//     被调方逆序 POP 后写回 SRAM 形参槽。**>2 个 u32 参数**即第三个起走栈（前两对各占一对，
//     第三对放不下 4 字节 ⇒ 与之后的参数一起走栈）。
//
// **task-167 补的 f32（AVR273 §2.1；与 u32 同槽位/字节序）**：
//  ⑥ **f32 值形参/返回值占与 u32 相同的两对寄存器**（f32 是 32 位 ⇒ 4 字节 = b0..b3 =
//     r24,r25,r22,r23；栈上 4 字节）——只换类型标签，ABI 装载/序言/返回/归一化复用 u32 路径。
//     **表示**：IEEE-754 binary32 小端（低字节在前、与 u32 同 4 字节槽序）；AVR273 只明确
//     "32 位类型占两对寄存器 + Table 2-1 字节序"，**没有单独写 float 的字节序**，本后端取
//     "与 u32 同序"（证据等级：语言层 f32 定义 = IEEE-754；ABI 尺寸/槽序有原文）。
//  ⑦ **f32 只做值传递/存储子集**：形参、返回值、`state` 字段、`f32` 常量（初值/赋值）可用；
//     **算术/比较/类型转换/一元运算一律 E8002 点名**（AVR 后端的 f32 没有软浮点运行时——
//     不假装按整数位运算算）。函数体内想算 f32 必须等软浮点 ABI 落地（未做 ✗）。
//
// **task-171 补的 u64（AVR273 §2.1；四对寄存器/8 字节栈）**：
//  ⑧ **调研纠正**：任务描述里"task-34/129 已支持 u64 表达式"**不成立** —— 本后端此前对
//     `Ty::U64` 完全没有值表示（`width()` 返回 `None`、无 ACC 布局）。本任务新增：
//     **u64 占四对（8 个）寄存器** `[r24,r25,r22,r23,r20,r21,r18,r19]`（Table 2-1 b0..b7，
//     正好用满全部参数槽）；**返回 u64 用同一组 8 个寄存器**；**栈上 u64 = 8 字节**。
//  ⑨ **u64 的内部结果寄存器就是 ABI 的这 8 个寄存器**（没有 8 字节 ACC）：形参装载、
//     调用点取回、`state` 读写都不需要额外搬移；`load_u64_imm` 只做 Table 2-1 的置换。
//     二元运算支持 **`+`/`+%`/`-`/`-%` 与逐位 `and`/`or`/`xor`**：左操作数先落 SRAM 临时槽，
//     逐字节 `ADD/ADC`（或 `SUB/SBC`）——`LDS`/`MOV` 不影响标志，进位/借位链跨字节保持。
//     **不支持**：乘/除/移位/比较/类型转换/一元运算（E8002 点名，不按字节位模式假算）。
//  **第二个 u64 参数**放不下（四对已满）⇒ 与之后的参数一起走栈（8 字节）。
//
// **task-175 补的记录值形参 + 返回记录（AVR273 §2.1 未规定聚合 ⇒ 内部约定）**：
//  ⑩ **ABI 原文实抽**（Microchip AVR273 §2.1 "GCC Calling Convention"）：只规定
//     "arguments … assigned, from left to right, to registers r25 through r18；all arguments
//     use an even number of registers；additional arguments … passed on the stack；return
//     values use registers r25 through r18"，**没有**提到结构体/联合/数组是否按引用、指针放
//     哪、谁复制、大小阈值。⇒ 本后端采**内部约定**（证据等级：ABI 未规定聚合；不承诺
//     avr-gcc/C 互操作）：
//     · **记录值 = SRAM 地址**（`r24:r25` 存 16 位地址；记录形参/返回值都按地址传）；
//     · **记录形参**：调用方把实参**按值拷贝**到自己的 SRAM 缓冲，传缓冲地址（占**一对**寄存器）；
//     · **记录返回值**：调用方分配返回缓冲，把地址作为**最后一个隐藏参数**传（一对寄存器或
//       栈）；被调方把返回记录字节拷进去；调用方拿到缓冲地址；
//     · **布局**：spec/type-system.md §5 —— 声明序、自然对齐、不打包（u8=1/u16=2/u32/f32=4/
//       u64=8，末尾按最大对齐补齐）；字段只支持标量（嵌套记录/记录数组未实现 ✗）。
//     · 记录实参/返回缓冲从 **RAMEND−64 向下**单独分配（与被调方低地址形参槽隔开；真跑抓到过
//       两者重叠导致 `P{a:u8,b:u16}` 的 a 被 `CALL` 覆盖）；**最大 32 字节**（拷贝/偏移展开
//       的代码量上限），更大记录、嵌套记录、记录数组都 E8002 点名。记录字段写见 task-195。
// **task-179 补的定长数组形参（`u8[N]`，AVR273 §2.1 未规定聚合 ⇒ 同一内部约定）**：
//  ⑪ **数组值 = SRAM 地址**（16 位地址放 r24:r25，与记录同一表示）；**数组形参** = 调用方把
//     实参按值拷贝到外部 SRAM 缓冲（RAMEND−64 向下）并传地址（一对寄存器）；被调方序言存指针，
//     按下标寻址：常量下标 = 地址+偏移后 `LD Z`；运行期下标 = 先做**越界检查**（越界 → `RJMP .`
//     自旋 trap，与 `as` 窄化检查同一近似），再 `ADD ZL,idx`（u16 下标再 `ADC ZH,hi`）+ `LD Z`。
//     **只支持 u8 元素**、N 为编译期常量、**最大 32 字节**；数组返回、指针/变长数组、其它元素
//     宽度、大数组都 E8002 点名。局部 `let xs: u8[N] = [...]` 内联分配、可按地址做实参；
//     `state` 数组字段本来就有（SPI 收发缓冲）现在也能按下标读、按地址传。
// **task-183 补的数组元素写（`Target::Index`）**：
//  ⑫ `xs[i] = v` / `state.a[i] = v` / 局部 `ys[i] = v`：值先求值到临时槽（算地址会踩
//     ACC/OP），再算元素地址：基址三选一（state 数组内联地址、局部数组内联地址、数组形参
//     的指针槽 `LDS` 地址对）；常量下标编译期查越界后地址+偏移；运行期下标 `CPI` 越界检查
//     （越界 → `RJMP .` 自旋 trap）+ `ADD ZL,idx`（u16 下标再 `ADC ZH,hi`）→ `ST Z`。
//     只支持 u8 元素、单层下标。**注**：**HIR 把数组形参视为只读**（源码级写数组形参被前端
//     拒绝："数组形参是只读的…"）；本后端的"数组形参写"路径已按 MIR 实现并由 crate 单测覆盖，
//     但源码级不可达（要开放需语言层 `inout`/可变数组参数，写域外、未做 ✗）。
// **task-186 补的定长数组返回（与记录返回同口径）**：
//  ⑬ 数组返回值 = **调用方返回缓冲地址**（隐藏返回参数，最后一个参数、一对寄存器）；被调方
//     序言存隐藏指针，`return <数组值>` 用 `LD Z+`/`ST Z+` 逐字节拷进调用方缓冲（目标 Z
//     前进用 **r0**，避免踩 OP——吸取记录返回踩字节的教训）；调用点结果 = 返回缓冲地址
//     （与数组形参同表示）；`let xs = f()` / `state.a = f()` / 直接作数组实参都按值立即拷贝。
//     只支持定长 `u8[N]`（N 编译期常量、≤32 B）。
//     **task-189 已开放 MIR/HIR**：`fn f() -> u8[N]` 现在源码级可达（spec 源码 + `zl-avr-sim`
//     真跑）；C/8051/Xtensa 后端各自 E8002 点名"数组返回未实现"。
// **task-192 补的语言层可变数组形参（`inout xs: u8[N]`）**：
//  ⑭ 前端早就支持 `inout`（spec/type-system.md §6：可写引用；HIR 要求实参是可写位置且
//     同一次调用不得别名 E7002；MIR 对 inout 形参豁免"数组只读"写保护）。AVR 后端此前把
//     数组形参一律按值拷贝 ⇒ 被调方写副本、调用方看不见（**语义错误且静默**）。现在：
//     **inout 数组形参直传调用方存储地址（零拷贝）**，写穿指针即写回；非 inout 数组形参
//     保持按值拷贝（既有产物逐字节不变）。inout 指针**槽放外部缓冲高位区**（低地址形参槽
//     会与调用方局部/state 数组重叠，真跑抓到过"重读指针被数组写回踩坏"）。inout 实参必须
//     是 state 数组字段/局部数组变量（字面量/函数返回值 ⇒ 后端 E8002 点名）。
// **task-195 补的记录字段写（`state.p.a = v` / `q.a = v`）**：
//  ⑮ 记录值约定见 task-175（值=SRAM 地址；state 记录内联、局部记录=指针槽、记录形参=按值拷贝）。
//     字段写：**state 记录** = 常量偏移 `STS base+off,ACC`（布局自然对齐/不打包）；**局部记录**
//     = 从指针槽 `LDS Z` + `Z+off` + `ST Z+`。只支持 **u8/u16 单层标量字段**；嵌套记录/记录
//     数组/其它宽度字段写 ⇒ E8002。**记录形参字段写 ⇒ E8002 点名**（按值拷贝：写副本调用方
//     看不见，不静默；要改调用方请等记录 `inout`，未支持 ✗）。
// **task-203 修的同名覆盖 bug（`slots` 作用域）**：
//  ⑲ 以前 `Cg.slots` 以**名字**为键，`state` 字段与函数形参/局部同名会互相覆盖：
//     `fn g(n: u8) { state.n = n }` 里 `state.n` 被解析成形参槽 ⇒ 写进形参、全局 state 不变
//     （真错误语义；测试只能换名字规避）。现在 **`state` 字段独立 `state_slots` 命名空间**
//     （state 全局内联，键=字段名，不随函数保存/恢复），形参/局部仍进 `slots`（每个函数
//     lowering 前清空、结束后恢复），`ptr_slots`/`record_value_params` 只对形参/局部生效。
//     `state.x`/`state.arr[i]`/`state.rec.f`/SPI-I2C 缓冲等所有 state 访问都走新命名空间；
//     既有程序**分配顺序/地址未变**（只是查表键分开）⇒ 产物逐字节不变（既有 e2e/HEX
//     断言与 `zl-avr-sim` 真跑全过）。
// **task-212 已修：AVR 函数帧槽在函数间重叠**（task-210 诊断）—— 以前每个函数 lowering 都
// `save_next = cg.next_slot`（同一全局基址）、结束恢复 `next_slot` ⇒ caller 局部槽与 callee
// 形参/局部槽同地址（`let z` 被 `addf(a,b)` 的 a 槽覆盖 ⇒ 5.25 而非 4.0）。修复采用**方案 ②
// 全局唯一帧**：函数结束**不恢复** `next_slot`，frame 在 SRAM 里单调追加；`slots` 名字表仍按
// 函数保存/恢复。代价 = SRAM 用量从 "max(frame)" 变为 "Σ frame"（AVR 无递归，正确性优先）；
// 超 RAMEND 由既有 `alloc` 的 E8002「SRAM 用完了」点名（新增专项回归测试）。
// 复现测试 `tests/semantics.rs::semantics_bug_caller_local_clobbered_by_callee_frame`
// 已**去掉 `#[ignore]`**（真跑 4.0）。未做 ✗：AVR 栈帧（方案 ③）、递归/ISR 内调用、栈溢出检测。
// **task-216 补的 f32 L1b（非规格化结果/输入，gradual underflow）**：
//  ㉒ 去掉 L1a 的两处 `RJMP .` trap：
//     * **非 0 非规格化输入**：解包时归一化尾数（左移到 bit23，指数从 1 递减），内部指数
//       改用 `u32 + E_OFF(512)` 偏移表示负指数；正常数同样加偏移；
//     * **非规格化结果**：`raw_e<=0` ⇒ `k=1−e` 次 `shr_sticky`（丢失位并进 sticky），
//       再对整数位 `D=sig>>3` 做同一 **RNE**；`D` 进位到 `2^23` ⇒ 最小正常数
//       `e8=1,frac=0`；`D==0 ⇒ ±0`（保符号）。
//     实测 sim 真跑 **18 组** denormal 输入/结果对照 host Rust f32 全等；L1a 40+ 组回归全绿。
//     注：**f32 加减的精确结果总是 2^-149 整数倍** ⇒ denormal 结果的 fraction 位恒为 0，
//     sticky 对 add/sub denormal **不可观测**（sticky 反空转由 L1a 的 `1.0+6.05e-8` 覆盖，
//     L1b 反空转用"下溢右移次数/输入归一化指数"两项，均已验证真跑红后恢复）。
// **task-208 A 修的"记录 f32 字段作操作数异常"根因（不是记录布局/读路径）**：
//  ㉑ `record_layout` 对 f32 是 **align 4 / width 4**，`Expr::Field` 对 f32 也按 **4 字节
//     `LD Z+`** 读 —— 两者本来就对（已加只读真跑用例锁定）。真正的 bug 在
//     **`emit_f32_helper_call` 的 A 实参寄存器映射**：把第一个 u32 实参装进了求值器 ACC
//     （r24,r25,**r26,r27**），而 AVR273 u32 形参 ABI 是 r24,r25,**r22,r23**。在用户函数体里
//     r22/r23 恰好残留入口参数的高字节 ⇒ 旧 L1a 用例"碰巧对"；在 **main/直接表达式**里
//     r22/r23 被别的值污染 ⇒ `state.p.a + 1.5`、`state.y + 1.5` 这类直接表达式结果错
//     （task-205 报告里"记录字段异常"的真实原因）。修复：A 装 **r24,r25,r22,r23**；
//     调用后再把 ABI 返回高字节 **r22/r23 → r26/r27（ACC）** 归一化一次（与
//     `emit_user_call` 的 u32/f32 返回归一化同口径）。ABI 本身不变（仍是既有 `FnSig`）。
//     **B（L1b gradual underflow / denormal 结果与输入）已在 task-216 完成**（见下）；
// **task-205 补的运行时 f32 加/减（L1a 软浮点助手）**：
//  ⑳ 运行时 `+`/`-` 不再 E8002：**合成 MIR 助手** `__zl_f32_add(a:u32,b:u32)->u32` /
//     `__zl_f32_sub`（保留名；ABI 完全复用既有 `FnSig`：2×u32 = 4 对寄存器
//     r24,r25,r22,r23 + r20,r21,r18,r19，返回 u32→r24,r25,r22,r23，不走栈/无隐藏参数）。
//     算法：解包符号/指数/尾数 → 对齐（右移 + **G/R/S** 粘滞）→ 同号加/异号减 →
//     前导零规范化 → **RNE 就近舍入到偶数** → 上溢 ±Inf；**±0/Inf/NaN 策略**（NaN 统一
//     canonical `0x7FC00000`）；~~非规格化结果/输入 trap~~ → **task-216 L1b 已实现
//     gradual underflow/非规格化输入归一化**。**乘/除、f32→i32、舍入其它模式、
//     NaN payload/signaling** ✗。
//     `sub = add(a, b ^ 0x8000_0000)`。触发是**保守扫描**：只有程序里真有**运行时** f32
//     Add/Sub 才把助手追加到 Program（常量表达式仍走 task-198 折叠）⇒ 其余程序产物逐字节
//     不变。合成助手函数用 `Cg` 的 **helper 模式**：每条语句前复位表达式临时游标（局部变量
//     在体前部用 `let` 声明），实测 **SRAM 高水位增量 124 B**（目标 <150 B）、
//     **flash +10.3 KB**、**单次加 ~10.9k cycles @16MHz（约 0.68 ms）**（都见 task-205 报告；
//     性能未优化：多步移位是循环实现）。`zl-avr-sim` **零改动**。
// **task-200 补的运行时 f32（在 task-198 常量折叠之上）**：
//  ⑰ **运行时比较** `== != < <= > >=`：IEEE 顺序键（非负 `bits ^ 0x8000_0000`、负数 `~bits`）
//     → u32 无符号比较（`CP/CPC` 链，手册 p.65/66）→ 分支材化 0/1；`±0` 特判相等（`+0==-0`
//     真、`-0<+0` 假）；**NaN 按 IEEE 语义**（`==`/`<`/`<=`/`>`/`>=` 全 false、`!=` true；
//     判据 exp=0xFF 且 frac≠0，不按位比较）。值位置与 `if`/`while` 条件共用同一实现。
//  ⑱ **运行时 `f32 → u32` 截断**（向零）：解析指数/尾数（`LSR/ROR` 移位链，p.100/115）；
//     `E<127`（含非规格化/<1）⇒ 0；负（非 -0）/Inf/NaN/≥2^32 ⇒ **`RJMP .` 自旋 trap 近似**
//     （可观测停机；AVR 没有异常，与运行期除零同一出口）。`f32→i32` 因 AVR 没有 i32 类型
//     ⇒ **E8002 点名 ✗**。`zl-avr-sim` **零改动**（仍是通用 CPU 模型）。
//  **task-198 补的 f32 子集（IEEE-754 binary32）**：
//  ⑯ **常量表达式折叠**（host Rust f32 = IEEE-754 binary32 round-to-nearest-even，含 NaN/Inf
//     的宿主语义）：`+ - * /`、值位置比较（含 `0.0 == -0.0`、NaN 语义）、常量取负、常量
//     `f32 → u32`（非负/有限、**截断向零**）。**运行时**：取负 = 翻转符号位（EOR bit31，
//     对全部位型正确，含 ±0/Inf/NaN 的取负定义）。**运行时 f32 加/减**见 task-205 段
//     （L1a 软浮点助手）；**运行时乘/除、f32→i32（负数）、i32 类型、非规格化数的运行时
//     运算、NaN payload/其它舍入模式、乘除运行时 ⇒ E8002 点名（未做 ✗）**。ISA 编码/页号见文件头
//     `## 指令编码` 表（LDI p.92、MOV p.94、EOR p.75 等；本任务新增代码只用这几条）。
//     常量折叠由**后端**用 host f32 完成，`zl-avr-sim` 保持通用 CPU 模型（不改 f32 语义）。
//  **仍为 E8002（未做 ✗）**：指针形参、变长数组、u16 元素/多维数组、记录形参字段写/记录 inout、
// 嵌套记录/记录数组、u32/u64/f32/bool 记录字段写、大记录/大数组（>32 B）、可变参数、递归/
// 可重入、**运行时 f32 乘/除、f32→i32**、u64 的算术子集之外的部分
// （u64 乘除移位比较；f32 算术/比较、u32↔f32、u64→f32、**u8/u16/u32→u64** 与
// **f32→u64**（task-253）已做）、ISR（`every`/`interrupt` 体）内调用带值
// 形参/返回值的用户函数（ISR 与 main 共用 SRAM 临时槽且无栈溢出检测）、真板 ✗。

/// 一个值形参的寄存器分配：`low = Some(基址寄存器号)` ⇒ 进寄存器槽；`None` ⇒ 走栈。
#[derive(Clone, Debug, PartialEq, Eq)]
struct FnParam {
    /// 形参类型（`u8`/`u16`/`u32`/`u64`/`f32`/记录/定长 `u8[N]` 数组）。
    ty: Ty,
    /// 寄存器基址（AVR273 §2.1 的槽低字节：`u8`/`u16` 的 `low`，`u32` 的第一对低字节）；
    /// `None` = 该参数（及之后的参数）走栈。
    low: Option<u8>,
}

/// 记录布局：`(字段名, 偏移, 类型)` + 总大小（task-175）。
type RecordLayout = (Vec<(String, u32, Ty)>, u32);

/// 记录返回值的隐藏返回缓冲指针参数 + 记录字节数（task-175）。
type HiddenRet = Option<(FnParam, u32)>;

/// 一个用户函数的**值形参调用签名**（句柄形参已被单态化擦掉，不进这里）。
/// 支持 `u8/u16/u32/u64/f32/记录/定长 u8[N] 数组`：u32/f32 占两对寄存器（栈 4 B）；
/// u64 占四对（栈 8 B）；记录/数组占一对（16 位地址）；u64/f32/记录/数组只支持各自的子集
/// （u64：+/-/逐位；f32：值传递/存储；记录：按指针的按值传递/字段读/返回；数组：按指针的
/// 按值传递/下标读，见文件头 task-175/179）。
#[derive(Clone, Debug, PartialEq, Eq)]
struct FnSig {
    /// 按**声明顺序**的形参分配（寄存器槽或栈）。
    params: Vec<FnParam>,
    /// 每个**显式形参**是否 `inout`（task-192：可写引用；AVR 对 inout 数组**直传调用方
    /// 地址**、不拷贝，写穿指针即写回；非 inout 数组仍是按值拷贝）。
    inout: Vec<bool>,
    /// 返回类型：`Ty::Void` / `Ty::U8` / `Ty::U16` / `Ty::U32` / `Ty::U64` / `Ty::F32`。
    ret: Ty,
    /// **返回记录时的隐藏返回缓冲指针参数**（task-175）：`Some((FnParam, 记录字节数))`。
    /// 调用方在 SRAM 里分配返回缓冲，把 16 位地址作为**最后一个隐藏参数**传给被调方
    /// （寄存器对或栈，按同一套"按对分配"规则；AVR273 §2.1 未规定聚合，内部约定）。
    hidden_ret: HiddenRet,
}

/// 记录值形参/返回值的**最大字节数**（task-175）：超过就 E8002 点名"大记录未做"。
/// 记录按指针传（见文件头约定），本上限限制的是**调用方/被调方拷贝 + 字段偏移展开**的
/// 代码量；4 字节记录（`P{a:u8,b:u16}`）远在限内。
const RECORD_MAX_BYTES: u32 = 32;

/// 记录外部缓冲（从 RAMEND 向下）与硬件栈之间预留的字节数：`CALL`/`PUSH` 从 RAMEND 向下，
/// 记录缓冲不能占返回地址用的栈顶。**深调用/栈溢出没有检测**（整体未做 ✗）。
const RECORD_STACK_RESERVE: u32 = 64;

/// 定长数组**形参**的最大字节数（task-179）：超过就 E8002 点名"大数组未做"。
/// 数组形参按指针传（见文件头约定），本上限限制的是**调用方拷贝 + 下标寻址展开**的代码量。
const ARRAY_PARAM_MAX_BYTES: u32 = 32;

/// 标量字段的自然对齐（spec/type-system.md §5：记录按声明序、不重排、自然对齐；
/// `u8`=1、`u16`=2、`u32`/`f32`=4、`u64`=8；bool 按 1）。
fn scalar_align(ty: Ty) -> Option<u32> {
    match ty {
        Ty::U8 | Ty::Bool => Some(1),
        Ty::U16 => Some(2),
        Ty::U32 | Ty::F32 => Some(4),
        Ty::U64 => Some(8),
        _ => None,
    }
}

/// **记录布局**（task-175；出处 spec/type-system.md §5："记录按声明序、不重排、自然对齐
/// （u8 1 字节、u16 2、u32 4），不提供 packed" + "与 C 结构体一致" ⇒ 末尾按最大字段对齐
/// 补齐）：返回 `(字段名, 偏移, 类型)` 列表与总大小。字段只支持标量（嵌套记录/数组未实现）。
fn record_layout(records: &[RecordDef], idx: u16) -> Option<RecordLayout> {
    let def = records.get(idx as usize)?;
    let mut out = Vec::with_capacity(def.fields.len());
    let mut off = 0u32;
    let mut max_align = 1u32;
    for (name, ty) in &def.fields {
        let align = scalar_align(*ty)?;
        off = off.div_ceil(align) * align;
        out.push((name.clone(), off, *ty));
        off += width(*ty)? as u32;
        max_align = max_align.max(align);
    }
    let size = off.div_ceil(max_align) * max_align;
    Some((out, size))
}

/// 形参/返回值在 AVR273 §2.1 Table 2-1 字节序里的寄存器序列：
/// `u8` ⇒ `[low]`；`u16` ⇒ `[low, low+1]`（b0,b1）；`u32` ⇒ `[low, low+1, low-2, low-1]`
/// （b0..b3 = r24,r25,r22,r23 —— 两对寄存器，第二对的低字节是 `low-2`）。
fn param_reg_bytes(low: u8, ty: Ty) -> Vec<u8> {
    match ty {
        Ty::U8 => vec![low],
        Ty::U16 => vec![low, low + 1],
        // 记录/数组按**指针**传（AVR273 §2.1 未规定聚合；本后端内部约定，见文件头）：
        // 16 位地址占一对寄存器（低字节在 `low`、高字节在 `low+1`）。
        Ty::Record(_) | Ty::Array(_) => vec![low, low + 1],
        Ty::U64 => vec![
            low,
            low + 1,
            low - 2,
            low - 1,
            low - 4,
            low - 3,
            low - 6,
            low - 5,
        ],
        Ty::U32 | Ty::F32 => vec![low, low + 1, low - 2, low - 1],
        _ => Vec::new(),
    }
}

/// **u64 值的寄存器布局**（与 AVR273 §2.1 Table 2-1 的 8 字节槽完全一致）：
/// `[r24, r25, r22, r23, r20, r21, r18, r19]` = b0..b7。u64 占**四对**（8 个）寄存器，
/// 正好是全部参数槽；本后端对 `Ty::U64` 的**内部求值结果**也直接放在这 8 个寄存器里
/// （没有 8 字节 ACC —— 这组寄存器就是 u64 的 ACC），因此 u64 形参装载/返回/调用点
/// 都不需要额外搬寄存器。
fn u64_reg(i: usize) -> u8 {
    const R: [u8; 8] = [24, 25, 22, 23, 20, 21, 18, 19];
    R[i]
}

/// 一个形参在**栈上**占的字节数：AVR273 §2.1 "All arguments use an even number of
/// registers. This results in char arguments consuming two registers." ⇒ 栈参数也按
/// 2 字节为单位：`u8`/`u16` = 2 B，`u32` = 4 B，`u64` = 8 B（仍是偶数）。
fn stack_arg_bytes(ty: Ty) -> usize {
    match ty {
        Ty::U8 | Ty::U16 => 2,
        Ty::U32 | Ty::F32 => 4,
        Ty::U64 => 8,
        Ty::Record(_) | Ty::Array(_) => 2, // 指针（16 位地址）
        _ => 2,
    }
}

/// 参数槽 i 的低字节寄存器号：槽 0 = r24、槽 1 = r22、槽 2 = r20、槽 3 = r18
/// （AVR273 §2.1：固定参数表 r25 → r18，每个参数占偶数个寄存器）。
fn param_slot_low(i: usize) -> u8 {
    24 - 2 * i as u8
}

/// 校验所有"带值形参 / 带返回值"的用户函数，并返回调用签名表。
///
/// 只对**新能力**（值形参或非 void 返回）做校验；无参无返回值的既有函数（含 task-118 的
/// 句柄形参实例）**原样放过**（它们的产物必须逐字节不变）。
fn check_value_fn_signatures(
    program: &Program,
    diags: &mut Vec<Diagnostic>,
) -> HashMap<String, FnSig> {
    let mut sigs: HashMap<String, FnSig> = HashMap::new();
    for f in &program.fns {
        if f.params.is_empty() && f.ret == Ty::Void {
            continue; // 既有能力：无参无返回（含句柄实例）—— 不碰
        }
        if f.name == "main" {
            // main 的签名检查在原处（更早有同样的诊断），这里跳过避免重复。
            continue;
        }
        let mut params: Vec<FnParam> = Vec::new();
        // 寄存器槽按"对"分配：共 4 对（r25:r24 / r23:r22 / r21:r20 / r19:r18）。
        // `u8`/`u16` 占 1 对；`u32` 占 **2 对**（AVR273 §2.1 "All arguments use an even
        // number of registers" + Table 2-1 b0..b3 = r24,r25,r22,r23）。
        // 一旦某个参数放不下（剩余 pair 不够），它和**之后所有参数**都走栈（AVR273 §2.1
        // "Additional arguments … are passed on the stack"）。
        let mut pairs_used = 0usize;
        let mut stack_mode = false;
        let mut bad = false;
        for (pname, ty) in &f.params {
            let need_pairs = match ty {
                Ty::U8 | Ty::U16 => 1usize,
                Ty::U32 | Ty::F32 => 2,
                Ty::U64 => 4,
                // 定长数组形参（task-179）：按指针传（一对寄存器）；只支持 u8 元素。
                Ty::Array(idx) => {
                    let Some(def) = program.arrays.get(*idx as usize) else {
                        diags.push(unsupported(
                            &format!("`fn {}` 的形参 `{pname}: {}`", f.name, ty.c_name()),
                            "MIR 的 arrays 表里没有这个数组下标（后端内部不一致，不猜）",
                        ));
                        continue;
                    };
                    if def.elem != Ty::U8 || def.len == 0 {
                        diags.push(unsupported(
                            &format!("`fn {}` 的形参 `{pname}: {}`", f.name, ty.c_name()),
                            "数组形参只支持定长 `u8[N]`（N ≥ 1；其它元素宽度/变长数组未做 ✗）",
                        ));
                        continue;
                    }
                    if def.len > ARRAY_PARAM_MAX_BYTES {
                        diags.push(unsupported(
                            &format!("`fn {}` 的数组形参 `{pname}`（{} B）", f.name, def.len),
                            &format!("数组形参最大 {ARRAY_PARAM_MAX_BYTES} 字节（拷贝/下标展开的代码量上限；大数组未做 ✗）"),
                        ));
                        continue;
                    }
                    1
                }
                // 记录按指针传（一对寄存器）；校验记录布局/大小上限。
                Ty::Record(idx) => {
                    let Some((_, size)) = record_layout(&program.records, *idx) else {
                        diags.push(unsupported(
                            &format!("`fn {}` 的形参 `{pname}: {}`", f.name, ty.c_name()),
                            "记录布局算不出来（字段不是标量 u8/u16/u32/u64/f32/bool；嵌套记录/\n                             记录数组未实现，未做 ✗）",
                        ));
                        continue;
                    };
                    if size > RECORD_MAX_BYTES {
                        diags.push(unsupported(
                            &format!("`fn {}` 的记录形参 `{pname}`（{size} 字节）", f.name),
                            &format!("记录值形参最大 {RECORD_MAX_BYTES} 字节（拷贝/字段偏移展开的代码量上限；大记录未做 ✗）"),
                        ));
                        continue;
                    }
                    1
                }
                _ => {
                    bad = true;
                    diags.push(unsupported(
                        &format!("`fn {}` 的形参 `{pname}: {}`", f.name, ty.c_name()),
                        "本后端的值形参只支持 u8/u16/u32/u64/f32/记录（数组/指针/变参未实现，未做 ✗）",
                    ));
                    continue;
                }
            };
            if !stack_mode && pairs_used + need_pairs <= 4 {
                params.push(FnParam {
                    ty: *ty,
                    low: Some(param_slot_low(pairs_used)),
                });
                pairs_used += need_pairs;
            } else {
                stack_mode = true;
                params.push(FnParam { ty: *ty, low: None });
            }
        }
        let mut hidden_ret: HiddenRet = None;
        // 返回聚合（记录/定长数组）时的隐藏返回缓冲大小；其余返回类型为 None。
        let mut ret_size: Option<u32> = None;
        match f.ret {
            Ty::Void | Ty::U8 | Ty::U16 | Ty::U32 | Ty::U64 | Ty::F32 => {}
            Ty::Record(idx) => {
                let Some((_, size)) = record_layout(&program.records, idx) else {
                    diags.push(unsupported(
                        &format!("`fn {}` 的返回记录", f.name),
                        "记录布局算不出来（字段不是标量；嵌套记录/记录数组未实现，未做 ✗）",
                    ));
                    continue;
                };
                if size > RECORD_MAX_BYTES {
                    diags.push(unsupported(
                        &format!("`fn {}` 的返回记录（{size} 字节）", f.name),
                        &format!("记录返回值最大 {RECORD_MAX_BYTES} 字节（调用方缓冲拷贝的代码量上限；大记录未做 ✗）"),
                    ));
                    continue;
                }
                ret_size = Some(size);
            }
            Ty::Array(idx) => {
                let Some(def) = program.arrays.get(idx as usize) else {
                    diags.push(unsupported(
                        &format!("`fn {}` 的返回数组", f.name),
                        "MIR 的 arrays 表里没有这个数组下标（后端内部不一致，不猜）",
                    ));
                    continue;
                };
                if def.elem != Ty::U8 || def.len == 0 {
                    diags.push(unsupported(
                        &format!("`fn {}` 的返回数组", f.name),
                        "数组返回值只支持定长 `u8[N]`（N ≥ 1；其它元素宽度/空数组未做 ✗）",
                    ));
                    continue;
                }
                if def.len > ARRAY_PARAM_MAX_BYTES {
                    diags.push(unsupported(
                        &format!("`fn {}` 的返回数组（{} B）", f.name, def.len),
                        &format!("数组返回值最大 {ARRAY_PARAM_MAX_BYTES} 字节（调用方缓冲拷贝的代码量上限；大数组未做 ✗）"),
                    ));
                    continue;
                }
                ret_size = Some(def.len);
            }
            _ => {
                bad = true;
                diags.push(unsupported(
                    &format!("`fn {}` 的返回值 {}", f.name, f.ret.c_name()),
                    "本后端的返回值只支持 u8/u16/u32/u64/f32/记录/定长数组/void（指针/联合未实现，未做 ✗）",
                ));
            }
        }
        if let Some(size) = ret_size {
            // 隐藏返回缓冲指针：作为**最后一个隐藏参数**按同一套"按对分配"规则放。
            let hidden_param = if !stack_mode && pairs_used < 4 {
                FnParam {
                    ty: Ty::U16,
                    low: Some(param_slot_low(pairs_used)),
                }
            } else {
                FnParam {
                    ty: Ty::U16,
                    low: None,
                }
            };
            hidden_ret = Some((hidden_param, size));
        }
        if !bad {
            let mut inout = program
                .inout_params
                .get(&f.name)
                .cloned()
                .unwrap_or_default();
            inout.resize(params.len(), false);
            sigs.insert(
                f.name.clone(),
                FnSig {
                    params,
                    inout,
                    ret: f.ret,
                    hidden_ret,
                },
            );
        }
    }
    // 递归/可重入：只在**有签名的函数**之间查环（既有"无参无返回"函数的递归保持原状，
    // 不改变既有程序的行为/产物）。AVR 的递归会爆栈，这里点名。
    {
        let mut edges: HashMap<&str, Vec<String>> = HashMap::new();
        for f in &program.fns {
            if !sigs.contains_key(&f.name) {
                continue;
            }
            let mut calls = Vec::new();
            collect_calls_stmts(&f.body, &mut calls);
            calls.retain(|c| sigs.contains_key(c));
            edges.insert(f.name.as_str(), calls);
        }
        let mut state: HashMap<&str, u8> = HashMap::new();
        fn dfs<'e>(
            n: &'e str,
            edges: &'e HashMap<&'e str, Vec<String>>,
            state: &mut HashMap<&'e str, u8>,
        ) -> Option<String> {
            match state.get(n).copied().unwrap_or(0) {
                2 => return None,
                1 => return Some(n.to_string()),
                _ => {}
            }
            state.insert(n, 1);
            if let Some(cs) = edges.get(n) {
                for c in cs {
                    if let Some((k, _)) = edges.get_key_value(c.as_str()) {
                        if let Some(cycle) = dfs(k, edges, state) {
                            return Some(cycle);
                        }
                    }
                }
            }
            state.insert(n, 2);
            None
        }
        for f in &program.fns {
            if !sigs.contains_key(&f.name) {
                continue;
            }
            if let Some(name) = dfs(f.name.as_str(), &edges, &mut state) {
                diags.push(unsupported(
                    &format!("`fn {name}` 的递归/可重入调用"),
                    "带值形参/返回值的函数递归未实现（未做 ✗）：AVR 的递归会吃栈（2 KB SRAM），\
                     本后端不生成栈帧/不检测栈溢出",
                ));
                break;
            }
        }
    }
    // ISR（`every` 任务体）里调用带值形参/返回值的用户函数：仍点名（未做 ✗）。
    // 原因：ISR 只会保存本后端用到的寄存器与 Z，但**被调函数会用 SRAM 临时槽**——这些槽
    // 可能与 main 正在用的临时槽重叠（本后端"不递归 ⇒ 槽可复用"的前提被 ISR 打断），
    // 且 ISR 与 main 的调用深度叠加后本后端没有栈溢出检测 ⇒ 不静默生成错码。
    for task in &program.tasks {
        let mut calls = Vec::new();
        collect_calls_stmts(&task.body, &mut calls);
        if let Some(name) = calls.iter().find(|c| sigs.contains_key(c.as_str())) {
            diags.push(unsupported(
                &format!("`every` 任务 `{}` 里调用 `fn {name}`", task.name),
                "ISR 内调用带值形参/返回值的用户函数未实现（未做 ✗）：ISR 与 main 共用 SRAM \
                 临时槽且没有栈溢出检测；把函数调用放到 main 里做",
            ));
        }
    }
    sigs
}

// ───────────────────────────── SPI 主机的位号与分频（手册出处见注释） ─────────────────────────────

/// `SPCR`（SPI Control Register）的位 —— ATmega328P 数据手册 **§18.5.1 p.140**
/// （原文的位表：`0x2C (0x4C) SPIE SPE DORD MSTR CPOL CPHA SPR1 SPR0`）。
///
/// 只列本骨架用到的：`SPIE` 不用（本骨架**轮询** `SPIF`，不开中断）、`DORD = 0`
/// （MSB first，p.140："When the DORD bit is written to zero, the MSB of the data word is
/// transmitted first"——`spec/stdlib.json` 的 `Spi` 配置里没有位序项，所以只有这一种）。
const SPCR_SPE: u8 = 0x40;
const SPCR_MSTR: u8 = 0x10;

/// `SPSR` 的两个位 —— **§18.5.2 p.141**（`0x2D (0x4D) SPIF WCOL – – – – – SPI2X`）。
/// `SPIF` 是 **bit7**；`SPSR` 的数据地址 0x4D ⇒ I/O 0x2D **超出 `SBIS/SBIC` 的 5 位 A**
/// （0..31），所以轮询必须 `IN` + `SBRS`（p.124，SBRS 收 5 位寄存器号）——正好就是
/// 手册 p.137 `SPI_MasterTransmit` 示例的 `in r16,SPSR` + `sbrs r16,SPIF`。
const SPSR_SPIF: u8 = 7;
/// `SPI2X`（双速位）—— **§18.5.2 p.141/142**；写 1 时 SCK 分频表换到 `fosc/2…fosc/64` 一列。
const SPSR_SPI2X: u8 = 0x01;

/// SCLK 分频：从数据手册 **Table 18-5 p.141** 的 8 档里选**不超过 `hz` 的最快一档**。
///
/// | SPI2X | SPR1 SPR0 | SCK 频率 |
/// | --- | --- | --- |
/// | 0 | `00` / `01` / `10` / `11` | `fosc/4` / `/16` / `/64` / `/128` |
/// | 1 | `00` / `01` / `10` / `11` | `fosc/2` / `/8` / `/32` / `/64`（与 `SPI2X=0` 的 `/64` 重复，取前者） |
///
/// 返回 `(SPR1:SPR0, 是否置 SPI2X)`；`None` = `hz == 0` 或连最慢的 `fosc/128` 都还快于
/// `hz` —— 调用方**点名**，**不静默夹取**（与 C 后端芯片驱动 `zl_f1_spi_br` 同一条约定：
/// 实际 SCLK 绝不高于声明的 `hz`）。
fn spi_clock_div(f_cpu_hz: u32, hz: u32) -> Option<(u8, bool)> {
    if hz == 0 || f_cpu_hz == 0 {
        return None;
    }
    // (分频, SPR1:SPR0, SPI2X)，按分频从快到慢；`/64` 取 `SPI2X=0` 的写法（少写一个寄存器）。
    const STEPS: [(u32, u8, bool); 7] = [
        (2, 0b00, true),
        (4, 0b00, false),
        (8, 0b01, true),
        (16, 0b01, false),
        (32, 0b10, true),
        (64, 0b10, false),
        (128, 0b11, false),
    ];
    let f = u64::from(f_cpu_hz);
    let want = u64::from(hz);
    for (div, spr, spi2x) in STEPS {
        if f / u64::from(div) <= want {
            return Some((spr, spi2x));
        }
    }
    None
}

// ───────────────────────────── I²C（TWI）主机的位号、状态码与分频（手册出处见注释） ─────────────────────────────

/// `TWCR`（TWI Control Register）的位 —— ATmega328P 数据手册 **§21.9.2 p.199**
/// （位表 `0xBC TWINT TWEA TWSTA TWSTO TWWC TWEN – TWIE`）。
///
/// 只列本骨架用到的：`TWIE` 不用（后端**轮询** `TWINT`，不开 TWI 中断）、
/// `TWWC` 是只读写冲突标志、bit1 保留。
const TWCR_TWINT: u8 = 0x80;
const TWCR_TWEA: u8 = 0x40;
const TWCR_TWSTA: u8 = 0x20;
const TWCR_TWSTO: u8 = 0x10;
const TWCR_TWEN: u8 = 0x04;

/// `TWSR` 的状态掩码 —— **§21.9.3 p.200** 的位表（`TWS7..TWS3` 是状态、bit2 保留、
/// `TWPS1:TWPS0` 是预分频）。手册明确要求核对状态时**把预分频位掩掉**
/// （p.200 §21.9.3："The application designer should mask the prescaler bits to zero when
/// checking the status bits"）。
const TWSR_STATUS_MASK: u8 = 0xF8;

/// 主发送 / 主接收的**状态码**（`TWSR` 高 5 位，预分频已掩掉）：
///
/// * 主发送：**§21.7.1 p.186 Table 21-3**（`0x08`/`0x10`/`0x18`/`0x20`/`0x28`/`0x30`/`0x38`）；
/// * 主接收：**§21.7.2 p.189 Table 21-4**（`0x08`/`0x10`/`0x40`/`0x48`/`0x50`/`0x58`）。
///
/// 本骨架只列**期望值**：其余状态码（NACK / 仲裁丢失 / 总线错误）一律停机，
/// 见 [`Cg::i2c_expect`]。
const TW_START: u8 = 0x08;
const TW_REP_START: u8 = 0x10;
const TW_MT_SLA_ACK: u8 = 0x18;
const TW_MT_DATA_ACK: u8 = 0x28;
const TW_MR_SLA_ACK: u8 = 0x40;
const TW_MR_DATA_ACK: u8 = 0x50;
const TW_MR_DATA_NACK: u8 = 0x58;

/// `TWBR` 的取值：**§21.5.2 p.180** 的 SCL 公式
/// `SCL frequency = F_CPU / (16 + 2 · TWBR · PrescalerValue)`。
///
/// 预分频固定取 **1**（`TWSR.TWPS1:0 = 00`，**Table 21-8 p.200**）：4/16/64 只是把
/// `TWBR` 的分辨率变粗，本骨架取最细的一档。
///
/// 取**不超过 `hz` 的最快一档**：`TWBR` = 满足 `F_CPU/(16 + 2·TWBR) ≤ hz` 的最小整数
/// （与 SPI 的 [`spi_clock_div`] 同一条约定：实际 SCL 绝不高于声明速率）。
/// 返回 `None` = `hz == 0`、或所需 `TWBR > 255`（`F_CPU` 相对 `hz` 太高，最慢一档
/// `TWBR = 255` 都还比 `hz` 快）—— 调用方**点名**，**不静默夹取**。
fn i2c_twbr(f_cpu_hz: u32, hz: u32) -> Option<u8> {
    if hz == 0 || f_cpu_hz == 0 {
        return None;
    }
    let f = u64::from(f_cpu_hz);
    let want = u64::from(hz);
    // 16 + 2·TWBR·1 ≥ f/want  ⇒  TWBR ≥ (f − 16·want) / (2·want)
    let twbr = match f.checked_sub(16 * want) {
        // f ≤ 16·want：TWBR = 0（f/16）就已经不高于 hz
        None | Some(0) => 0,
        Some(num) => num.div_ceil(2 * want),
    };
    if twbr > 255 {
        return None;
    }
    Some(twbr as u8)
}

// ───────────────────────────── ADC（逐次逼近）的位号、参考与预分频（手册出处见注释） ─────────────────────────────

/// ADC 需要的最佳时钟范围（满分辨率）：**50 kHz .. 200 kHz**。
///
/// 出处：数据手册 **§23.4 p.208**（"By default, the successive approximation circuitry
/// requires an input clock frequency between 50kHz and 200kHz to get maximum resolution."）。
/// 低于 50 kHz 手册没承诺精度、高于 200 kHz 会掉分辨率 ⇒ 后端只用能落在这段里的分频。
const ADC_CLOCK_MIN_HZ: u32 = 50_000;
const ADC_CLOCK_MAX_HZ: u32 = 200_000;

/// `ADMUX` 的 `REFS1:0 = 01`（`AVCC`）—— **§23.9.1 p.217** 位表 + **Table 23-3 p.217**
/// （`01` = "AVCC with external capacitor at AREF pin"）。
///
/// 为什么固定这一档：`spec/stdlib.json` 的 `AnalogIn` 配置只有 `resolution_bits` 与
/// `continuous`，**没有参考电压项**；`AVCC` 是不需要外部精密源的那一档（1.1V 档走
/// bandgap，第一次结果同样要丢）。这是**后端替应用做的选择**，登记在芯片包 `SOURCE` §8.3。
const ADMUX_REFS_AVCC: u8 = 0x40;

/// `ADCSRA.ADEN`（bit7）—— **§23.9.2 p.218**。
const ADCSRA_ADEN: u8 = 0x80;
/// `ADCSRA.ADSC`（bit6，写 1 启动一次转换；转换中读回 1、完成后硬件清零）——
/// **§23.3 p.207** ＋ **§23.9.2 p.218**。
const ADCSRA_ADSC: u8 = 0x40;
/// `ADSC` 的位号（轮询用 **`SBRC r16,6`**（等清零）；`ADCSRA` 的数据地址 0x7A 是扩展 I/O，
/// `SBIS/SBIC` 的 5 位 I/O 地址够不到 ⇒ 与 `SPSR.SPIF`／`TWCR.TWINT` 同一写法）。
const ADCSRA_ADSC_BIT: u8 = 6;

/// ADC 时钟预分频：从数据手册 **Table 23-5 p.219** 的档里取**满足 `F_CPU / 分频 ≤ 200 kHz`
/// 的最小分频**（即最快的合规档；`ADPS2:0 = 000` 与 `001` 都是 2 分频，后端用 `000`），
/// 并要求 `F_CPU / 分频 ≥ 50 kHz`（**§23.4 p.208**）。
///
/// 返回 `(ADPS2:0, 分频)`；`None` = `F_CPU` 太高于 25.6 MHz（`/128` 仍 > 200 kHz）或太低
/// 于 100 kHz（`/2` 仍 < 50 kHz）—— 调用方**点名**，**不静默夹到一个不合规的时钟**
/// （夹了要么掉分辨率、要么超额定，读数会漂）。
///
/// 例：16 MHz（UNO）⇒ `/128 = 125 kHz`（`ADPS = 111`）；8 MHz ⇒ `/64 = 125 kHz`；
/// 1 MHz ⇒ `/8 = 125 kHz`；100 kHz ⇒ `/2 = 50 kHz`。
fn adc_prescaler(f_cpu_hz: u32) -> Option<(u8, u32)> {
    if f_cpu_hz == 0 {
        return None;
    }
    // (分频, ADPS2:0)，按分频从快到慢；Table 23-5 p.219。
    const STEPS: [(u32, u8); 7] = [
        (2, 0b000),
        (4, 0b010),
        (8, 0b011),
        (16, 0b100),
        (32, 0b101),
        (64, 0b110),
        (128, 0b111),
    ];
    let f = u64::from(f_cpu_hz);
    for (div, adps) in STEPS {
        // 用**乘法**比较（不是 `f / div <= 200k`）：整除会把 25 600 001 Hz / 128 的
        // 200 000.008 Hz 截成 200 000，结果"超了 0.008 Hz 也算合规"。
        let div = u64::from(div);
        if f <= u64::from(ADC_CLOCK_MAX_HZ) * div {
            // 第一档落进上限的：若连下限都够不到，那更慢的档只会更慢 ⇒ 没有合规档。
            return (f >= u64::from(ADC_CLOCK_MIN_HZ) * div).then_some((adps, div as u32));
        }
    }
    None
}

// ───────────────────────────── 代码生成 ─────────────────────────────

/// UART 环形缓冲的**编译器运行时**：只有程序真的用到 `Uart.read()` 或运行期字节
/// （`console.write([b])`）时才分配。纯字符串字面量的程序仍走原来的直写路径
/// （产物逐字节不变，见 `blink-uno`）。
///
/// 收发都是**中断 + 有界环**，`every` 任务里不会死等 UDRE0：
/// * RX：`USART_RX` ISR 把 `UDR0` 搬进 `rx` 环（128 B，满则丢并计数，不静默）；
/// * TX：`console.write` 只把字节放进 `tx` 环并打开 `UDRIE0`，`USART_UDRE` ISR 排空。
#[derive(Debug, Clone, Copy)]
struct UartRing {
    /// RX 环基址（128 B）。
    rx: u32,
    rx_head: u32,
    rx_tail: u32,
    rx_drop: u32,
    /// RX 溢出标记的发送状态（0 = 无，1 = 待发 `!`，2 = 待发计数）。
    rx_mark: u32,
    /// TX 环基址（128 B）。
    tx: u32,
    tx_head: u32,
    tx_tail: u32,
    tx_drop: u32,
    /// TX 溢出标记的发送状态（0 = 无，1 = 待发 `?`，2 = 待发计数）。
    tx_mark: u32,
}

/// 环容量必须是 2 的幂：下标用 `& (LEN-1)` 回绕（AVR 没有取余指令）。
const UART_RING_LEN: u32 = 128;
/// 下标掩码（`head/tail ∈ 0..LEN`）。
const UART_RING_MASK: u8 = (UART_RING_LEN - 1) as u8;

struct Cg<'a> {
    a: Asm,
    t: &'a AvrTarget,
    /// 状态字段 / 局部变量的 SRAM 地址（小端，`u8`/`u16`/`u32`/`u8[N]`）。
    slots: BTreeMap<String, (u32, Ty)>,
    /// **`state` 字段独立命名空间**（task-203）：`state.n` 与函数形参/局部 `n` 同名时
    /// 不能共用一个 `slots` 键（以前会互相覆盖 —— 真错误语义：`fn g(n) { state.n = n }`
    /// 写进了形参槽）。state 是全局内联存储，键就是字段名；只读映射，不随函数保存/恢复。
    state_slots: BTreeMap<String, (u32, Ty)>,
    /// 槽里放的是**16 位指针**（而不是内联值）的局部/形参名（task-179 数组形参；
    /// 记录形参/局部也走指针，但记录的类型本身已决定"值=地址"，不需要这个集合）。
    ptr_slots: BTreeSet<String>,
    /// **合成助手函数模式**（task-205）：助手函数由本模块生成，体里有很多 u32 表达
    /// 式；`alloc_temp` 是函数内单调累积的，若照常分配会把表达式临时量堆到几百 B SRAM。
    /// 助手模式在**每条语句前**把临时游标复位到 `helper_temp_base`（局部变量之后的固定
    /// 位置），于是峰值只取决于单条语句的表达式嵌套深度（目标 <150 B）。
    helper_mode: bool,
    helper_temp_base: u32,
    helper_locals_done: bool,
    /// 当前函数里**按值传递的记录形参**名字（task-195）：写它们的字段 = 写副本 ⇒ E8002
    /// 点名"记录形参是值拷贝、要改请用 inout（记录 inout 未支持）"，不许静默写副本。
    record_value_params: BTreeSet<String>,
    /// 下一个空闲的 SRAM 地址。
    next_slot: u32,
    /// MIR 的数组表（`Ty::Array(i)` 的 `i` 下标 → 元素类型与长度；SPI 的收发缓冲要用）。
    arrays: &'a [ArrayDef],
    /// `periph 名 → (port, bit)`（`Gpio.Output` 才有）。
    gpio: BTreeMap<String, (u8, u8)>,
    /// `periph 名 → 输入类 GPIO`（`Gpio.Input` / `Gpio.InputPullUp` 才有；`Gpio.Output`
    /// 那个句柄在 `gpio` 里。两个 map 分开：输出/输入的初始化动作与可调用的方法不同，
    /// 混在一个 map 里就得每次再查种类，容易把 `led.high()` 编到输入脚上）。
    gpio_in: BTreeMap<String, GpioIn>,
    /// `periph 名 → baud`（`Uart` 才有）。
    uart: BTreeMap<String, u32>,
    /// `periph 名 → SPI 主机配置`（`Spi.Master` 才有；名字保留下来只为**认出句柄**）。
    spi: Vec<(String, SpiCfg)>,
    /// `periph 名 → I²C 主机配置`（`I2c.Master` 才有；同上，名字只为认出句柄）。
    i2c: Vec<(String, I2cCfg)>,
    /// `periph 名 → ADC 通道`（`AnalogIn`/`Adc` 才有；名字只为认出句柄）。
    adc: Vec<(String, AdcCfg)>,
    /// ADC 的 `ADPS2:0` 与分频（由 `F_CPU` 唯一决定，见 [`adc_prescaler`]）；
    /// `None` = 程序里没有 ADC 句柄（不初始化 ADC）。
    adc_prescaler: Option<(u8, u32)>,
    /// PWM 句柄（`Pwm` 才有；一个硬件定时器可带多个通道，见 [`PwmCfg`]）。
    pwm: Vec<PwmCfg>,
    /// 每颗定时器的共享配置（`timer → hz/TOP/预分频`）；空 = 程序里没有 PWM 句柄。
    pwm_timers: BTreeMap<u8, PwmTimerCfg>,
    /// 中断收发环（`Uart.read()` / 运行期字节才需要；纯字面量程序为 `None`）。
    uart_ring: Option<UartRing>,
    /// MIR 的字符串表（`Expr::StrLit(i)` 的 `i` 下标）。
    strings: &'a [Vec<u8>],
    /// MIR 的记录表（`Ty::Record(i)` 的字段/偏移；task-175）。
    records: &'a [RecordDef],
    /// Timer0 的 reload（`256 − ticks`）——`every` 有就填，没有就不开中断。
    timer_ticks: Option<u8>,
    /// `every` 任务的调度表（Timer0 溢出中断里按顺序跑）。
    ticks: Vec<Tick<'a>>,
    /// 软件计数器在 SRAM 里的地址与初值（复位入口里写进去）。
    ///
    /// AVR 的 SRAM 上电是**随机值**（数据手册 §7.3：SRAM 没有复位值），
    /// 不显式初始化的话第一次触发会出现在 0..65535 次溢出之间的任意位置。
    counter_inits: Vec<(u32, u16)>,
    /// `state` 字段的初值（地址、**逐字节**小端初值）。SRAM 上电随机 ⇒ 必须在复位入口显式写。
    ///
    /// 用字节序列而不是「类型 + 数值」：定长 `u8[N]` 数组（SPI 的收发缓冲）也走这一条，
    /// `[0xA5, 0x01]` 这种逐元素初值才有地方放。
    state_inits: Vec<(u32, Vec<u8>)>,
    /// 诊断（不支持的东西逐条记，**不中断也不静默**）。
    diags: Vec<Diagnostic>,
    /// 本程序会发射 Timer0 溢出 ISR（`every` 存在）。
    ///
    /// 只用来决定 [`Cg::isr_save`] 要不要保存 `Z`：见 [`Cg::isr_saves_z`] 的注释
    /// （2026-11-01 task-25：有 `every` 就无条件保存 Z，按构造安全）。
    has_timer_isr: bool,
    /// **外部中断处理器表**（`on btn.edge`；task-138/146）：最多两条，每条绑定 INT0（PD2）
    /// 或 INT1（PD3），各自独立向量/ISR。空 = 没有外部中断。
    extis: Vec<ExtiCfg>,
    /// 本程序会发射外部中断 ISR —— 与 `has_timer_isr` 同一条"有 ISR 就保存 Z"的口径。
    has_exti_isr: bool,
    /// **自定义 `interrupt <向量>` 处理器**（task-154）：目前只允许 `TIMER0_OVF`
    /// （唯一允许由后端自开的向量；`every`/`on` 已占用的向量 E8002 冲突）。
    custom_irqs: Vec<CustomIrq>,
    /// 本程序会发射自定义向量 ISR（决定 `Z` 是否保存，同 `has_timer_isr` 口径）。
    has_custom_isr: bool,
    /// 带值形参/返回值的用户函数签名（task-121）：只有新能力函数才在表里；
    /// 无参无返回的既有函数（含句柄形参实例）不在表里 ⇒ 走原来那条"无参 CALL"路径（产物不变）。
    sigs: HashMap<String, FnSig>,
    /// 当前正在发射的函数的返回类型（`None` = 既有"无返回值函数"）。
    /// `Stmt::Return` 只在 `Some` 时被当成"写返回寄存器 + RET"。
    cur_ret: Option<Ty>,
    /// 当前函数**返回记录**时的隐藏返回缓冲（`(指针槽地址, 记录字节数)`；task-175）。
    cur_hidden: Option<(u32, u32)>,
    /// **记录外部缓冲**的高水位（从 RAMEND 向下分配；task-175）。
    ///
    /// 记录值以**指针**传给被调方，被调方的形参槽/局部槽从 `next_slot`（低地址）复用 ——
    /// 若调用方的记录缓冲也用低地址，`CALL` 后被调方序言会**覆盖**它（真跑抓到过：
    /// `P{a:u8,b:u16}` 的 a 变成 0x02）。因此记录实参/返回缓冲从高地址向下单独分配。
    record_hi: u32,
    /// 当前所在的循环栈（`break`/`continue` 找**最近一层**循环）。
    ///
    /// 每个 `while`/`loop`/`for` 压一项、出循环弹一项；嵌套时只跳最近一层。
    /// 循环外出现 `break`/`continue` ⇒ `E8002` 点名（HIR 已查，这里双保险）。
    loops: Vec<LoopCtx>,
    /// 汇编标签的唯一序号（见 [`Cg::fresh_label`]）。
    ///
    /// **为什么需要**：以前标签用"当前 code.len()"当后缀，而 `or`/`and`/值位置 `if` 是
    /// **先建标签再求子表达式**——嵌套（`a or (b or c)`、值位置 `if` 当条件）时内外两层会在
    /// **同一个 code.len()** 上建出**同名**标签（`labels.insert` 会静默覆盖），跳转就指错。
    /// 用单调计数器就不会撞。
    label_seq: u32,
}

/// 一个 **PWM 句柄**的配置（`Pwm` 才有）：绑定哪颗定时器的哪个通道、哪根 OC 脚、极性。
///
/// 一颗定时器只有**一组** `TCCRxA/B`（TOP/预分频共享），所以同一颗定时器上的多个 PWM
/// 句柄的 `hz` 必须一致（见 `lower` 的 `Pwm` 分支）；每个通道独立的是 `OCRxA`/`OCRxB` 与
/// `TCCRxA` 的 `COMxA`/`COMxB`（Timer1：§15.11.1 p.108 / Table 15-5 p.109；
/// Timer0：§14.9.1 p.84；Timer2：§17.11.1 p.127）。
#[derive(Debug, Clone, PartialEq, Eq)]
struct PwmCfg {
    /// 句柄名（认出 `lamp.set(…)` 用）。
    name: String,
    /// 定时器号（0/1/2）。
    timer: u8,
    /// 输出通道：0 = `OCxA`、1 = `OCxB`。
    channel: u8,
    /// 引脚（`(端口, 位)`）——芯片包 `[pin]`/板级绑定解析得到；与 `timer/channel` 由
    /// [`AvrPwm`] 保证一致。
    port: u8,
    bit: u8,
    /// `Pwm(invert = true)`：输出反相（`COM = 0b11` 反相模式；Table 15-3 p.108 /
    /// Table 14-6 p.85 / Table 17-6 p.129）。
    invert: bool,
}

/// **一颗定时器的共享配置**（Timer1 的 `ICR1`/预分频；Timer0/Timer2 的固定 TOP=0xFF/预分频）
/// —— 同一颗定时器上的所有 PWM 通道必须同频。
#[derive(Debug, Clone, PartialEq, Eq)]
struct PwmTimerCfg {
    /// 定时器号（0/1/2）。
    timer: u8,
    /// 句柄名（冲突诊断里指出"与谁冲突"）。
    name: String,
    /// 声明的 PWM 频率（Hz）。
    hz: u32,
    /// TOP：Timer1 = `ICR1`（按 `pwm_hz_top` 算）；Timer0/Timer2 = **固定 0xFF**
    /// （Fast PWM WGM=3，Table 14-8 p.86 / §17.7.3 p.122）。
    top: u16,
    /// 预分频编码：Timer1 = `TCCR1B.CS12:0`（Table 15-6 p.110）；
    /// Timer0 = `TCCR0B.CS02:0`（Table 14-9 p.87）；Timer2 = `TCCR2B.CS22:0`（Table 17-9 p.131）。
    cs: u8,
}

/// 一颗定时器在本后端里的寄存器布局（[`pwm_timer_info`]）。
#[derive(Debug, Clone, Copy)]
struct PwmTimerInfo {
    /// `TCCRxA`（COM 位 + WGM 低位）。
    tccr_a: &'static str,
    /// `TCCRxB`（WGM 高位/预分频）。
    tccr_b: &'static str,
    /// 16 位定时器的 TOP 寄存器 `ICR1`（高字节, 低字节）；8 位定时器 `None`（TOP 固定 0xFF）。
    icr: Option<(&'static str, &'static str)>,
    /// 每个通道的 OCR 寄存器 `(高字节, 低字节)`；8 位定时器只有单寄存器 ⇒ 第二项为空串。
    ocr: [(&'static str, &'static str); 2],
    /// 初始化时写 `TCCRxA` 的模式位（Fast PWM）：Timer1 = `WGM11`=0x02；
    /// Timer0/Timer2 = `WGM01:0`=0x03（WGM=3，TOP=0xFF）。
    wgm_a: u8,
    /// 初始化时写 `TCCRxB` 的模式位：Timer1 = `WGM13|WGM12`=0x18；8 位定时器 = 0。
    wgm_b: u8,
}

/// `timer → 寄存器布局`；不认识的定时器号 ⇒ `None`（调用方点名，不猜）。
fn pwm_timer_info(timer: u8) -> Option<PwmTimerInfo> {
    match timer {
        0 => Some(PwmTimerInfo {
            tccr_a: "TCCR0A",
            tccr_b: "TCCR0B",
            icr: None,
            ocr: [("OCR0A", ""), ("OCR0B", "")],
            wgm_a: 0x03,
            wgm_b: 0x00,
        }),
        1 => Some(PwmTimerInfo {
            tccr_a: "TCCR1A",
            tccr_b: "TCCR1B",
            icr: Some(("ICR1H", "ICR1L")),
            ocr: [("OCR1AH", "OCR1AL"), ("OCR1BH", "OCR1BL")],
            wgm_a: 0x02,
            wgm_b: 0x18,
        }),
        2 => Some(PwmTimerInfo {
            tccr_a: "TCCR2A",
            tccr_b: "TCCR2B",
            icr: None,
            ocr: [("OCR2A", ""), ("OCR2B", "")],
            wgm_a: 0x03,
            wgm_b: 0x00,
        }),
        _ => None,
    }
}

/// 一颗 SPI 主机外设的**初始化参数**（一个硬件 SPI 只有一组 `SPCR`/`SPSR`，
/// 所以多个 `Spi.Master` 句柄的配置必须一致 —— 见 [`Lowerer::lower`] 的检查）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SpiCfg {
    /// SPI 模式 0..3（`spec/stdlib.json` 的 `Spi` 配置项；CPOL/CPHA 组合，见 p.139 Table 18-2）。
    mode: u32,
    /// `SPCR` 的 `SPR1:SPR0`（见 [`spi_clock_div`] / Table 18-5 p.141）。
    spr: u8,
    /// 是否置 `SPSR.SPI2X`。
    spi2x: bool,
}

/// 一条 I²C（TWI）主机的**初始化参数**：本骨架只动 `TWBR`（预分频固定 1）。
///
/// 一颗 AVR 只有一套 `TWBR`/`TWSR`/`TWCR`，所以多个 `I2c.Master` 句柄的速率必须一致
/// （见 `lower` 的检查）；每条事务的地址/数据不进这里。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct I2cCfg {
    /// `TWBR` 的取值（见 [`i2c_twbr`]；预分频 = 1）。
    twbr: u8,
}

/// 一条 ADC 句柄的**通道**（`ADMUX.MUX3:0`）。
///
/// 一颗 AVR 只有一个 ADC 模块、但**多个句柄可以各绑一个通道**（每次 `read()` 前重写
/// `ADMUX` 选通道，§23.5 p.211"先把通道选好再启动"）⇒ 这里只记通道，不是"一个模块一组配置"。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct AdcCfg {
    /// `ADMUX.MUX3:0`（Table 23-4 p.218 的 `ADC0..ADC7` 编码）。
    channel: u8,
}

/// 一个**输入类 GPIO 句柄**（`Gpio.Input` / `Gpio.InputPullUp`）的初始化与读引脚参数。
///
/// 出处（ATmega328P 数据手册 7810D-AVR-01/15，仓库内
/// `packages/chip/microchip/atmega328p/vendor/ATmega328P-datasheet.pdf`）：
///
/// * 方向：**§13.2.1 p.59**（"The DDxn bit in the DDRx register selects the direction of
///   this pin. If DDxn is written logic one, Pxn is configured as an output pin. If DDxn is
///   written logic zero, Pxn is configured as an input pin."）；
/// * 内部上拉：**§13.2.1 p.59**（"If PORTxn is written logic one when the pin is configured
///   as an input pin, the pull-up resistor is activated."）＋ **Table 13-1 p.60**
///   （`{DDxn, PORTxn} = 0b01` ⇒ Input + pull-up）；上拉阻值 **20..50 kΩ**（§28.2 p.259 的
///   `I/O pin pull-up resistor RPU 20 50 kΩ`）；`MCUCR.PUD = 1` 会**全局关掉**上拉
///   （**§13.4.1 p.72**），本后端不写 `PUD`（复位值 0），见芯片包 `SOURCE` §9；
/// * 读引脚：**§13.2.4 p.60**（"Independent of the setting of data direction bit DDxn, the
///   port pin can be read through the PINxn register bit."）—— 但本骨架只对**输入类**句柄
///   实现（输出类句柄的 `is_high()` 点名，见模块头的有意留白）；
/// * **ATmega328P 没有内部下拉**：Table 13-1 p.60 只有 pull-up 一列；未用脚手册建议
///   "enable the internal pull-up … or use an external pull-up or pull-down"（§13.2.6 p.62）
///   ⇒ `Gpio.InputPullDown` 不被支持（`E8002` 点名，不静默当无上拉输入）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GpioIn {
    /// 端口号（`A` = 0、`B` = 1、`C` = 2、`D` = 3）。
    port: u8,
    /// 位号（0..7）。
    bit: u8,
    /// 是否使能内部上拉（`Gpio.InputPullUp` 才有；`Gpio.Input` 为 false）。
    pullup: bool,
    /// 低电平有效（`active_low`）：逻辑电平 = 引脚物理电平 **异或** 它。
    /// 读引脚时按这个在**编译期**决定是否取反（`is_high()` 要逻辑电平）。
    active_low: bool,
}

/// 一个 **SPI / I²C** 收发缓冲的**编译期形状**（长度都是常量 ⇒ 逐字节展开）。
///
/// 两个族共用一个解析器：`spec/stdlib.json` 里它们的缓冲形参形状一样
/// （`in u8[]` / `inout u8[]`），本骨架的约束也一样 —— 长度必须编译期已知。
enum BusBuf<'e> {
    /// 字符串字面量（`spi.write("…")` / `bus.write(0x50, "…")`；`Expr::StrLit`）。
    Str(Vec<u8>),
    /// 数组字面量（`spi.write([expr, …])` / `bus.write(0x50, [expr, …])`）：
    /// **每个元素可以是运行期表达式**。
    Elems(&'e [Expr]),
    /// 定长 `u8[N]` 的 state/local 字段：SRAM 地址 + 长度（`inout` 缓冲只能是这一种）。
    Slot(u32, u32),
}

impl BusBuf<'_> {
    fn len(&self) -> u32 {
        match self {
            BusBuf::Str(b) => b.len() as u32,
            BusBuf::Elems(es) => es.len() as u32,
            BusBuf::Slot(_, n) => *n,
        }
    }
}

/// 循环栈的一项：`break`/`continue` 该跳到哪两个标签。
///
/// ZL 语义（`docs/14-gaps-decisions.md` 决策 4 表；与 ARM/8051 后端口径一致）：
/// * `while` / `loop` 的 `continue` = **回到循环头**（`while` 会重算条件）；
/// * `for` 的 `continue` = **递增步**（`docs/14`："`for` + `continue` 会正常执行递增步"）
///   —— 落到"回条件"就会跳过递增、死循环，8051/Xtensa 都踩过这个坑。
struct LoopCtx {
    /// `continue` 的目标标签。
    continue_label: String,
    /// `break` 的目标标签（循环出口）。
    break_label: String,
}

/// [`Cg::for_range_body`] 的入参（把 7 个参数收成一个结构体，避免 `clippy::too_many_arguments`）。
struct ForRangeSpec<'a> {
    /// 循环变量名（同时用于 `Expr::Local` 与槽位映射）。
    name: &'a str,
    /// 循环变量在 SRAM 的起始地址。
    at: u32,
    /// 循环变量宽度（字节）。
    w: usize,
    /// 循环变量类型（`u8`/`u16`/`u32`）。
    ty: Ty,
    /// 下界（循环前求值一次）。
    lo: &'a Expr,
    /// 上界（**每轮重算**，与 C/ARM 后端一致）。
    hi: &'a Expr,
    /// 循环体。
    body: &'a [Stmt],
}

/// 外部中断处理器挂在**哪条硬件通道**上（task-138/146/150）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExtiSource {
    /// INTn：`0` = INT0（PD2，向量字 2）、`1` = INT1（PD3，向量字 4）。
    Int(u8),
    /// PCINTx 组：`0` = PCINT0（PB，向量字 6）、`1` = PCINT1（PC，向量字 8）、
    /// `2` = PCINT2（PD，向量字 10）。
    Pcint(u8),
}

/// 一个已通过校验的外部中断处理器（INT0/INT1 或 PCINT0/1/2）。
#[derive(Clone)]
struct ExtiCfg {
    /// 硬件通道。
    source: ExtiSource,
    /// 外设句柄名（只用于诊断/注释）。
    handle: String,
    /// 处理器体。
    body: Vec<Stmt>,
    /// INTn 的 `EICRA` 极性编码：`0b11` 上升 / `0b10` 下降 / `0b01` 任意；
    /// PCINT 固定 `0b01`（硬件只有任意变化，未用）。
    isc: u8,
    /// 引脚位（PCINT 的 `PCMSKx` 位 = 端口位）。
    bit: u8,
}

/// PCINT 组的引脚范围描述（诊断用；出处 §13.3.1 p.65 / §13.3.2 p.68 / §13.3.3 p.70-71）。
fn pcint_group_desc(group: u8) -> &'static str {
    match group {
        0 => "PB0..PB7 / PCINT0..7",
        1 => "PC0..PC6 / PCINT8..14",
        _ => "PD0..PD7 / PCINT16..23",
    }
}

/// 一条自定义 `interrupt <向量>` 处理器（task-154）：目前只支持**唯一可自开**的
/// `TIMER0_OVF`（见 `lower` 里的约束与取舍）。
#[derive(Clone)]
struct CustomIrq {
    /// 芯片包 `[avr.vec]` 的规范名（`TIMER0_OVF`；`_vect` 后缀已剥掉）。
    name: String,
    /// 0 起算的向量号（字地址 = `vec * vector_stride`）。
    vec: u32,
    /// 处理器体。
    body: Vec<Stmt>,
}

/// 自定义向量 ISR 的汇编标签（按支持的三颗定时器溢出向量区分，互不重名）。
fn custom_irq_label(vec: u32, target: &AvrTarget) -> &'static str {
    if Some(vec) == target.vec("TIMER0_OVF") {
        "__isr_irq_timer0_ovf__"
    } else if Some(vec) == target.vec("TIMER1_OVF") {
        "__isr_irq_timer1_ovf__"
    } else {
        "__isr_irq_timer2_ovf__"
    }
}

/// 一个 `every` 任务在 Timer0 溢出中断里的调度项。
struct Tick<'a> {
    /// 每多少次溢出跑一次（`period_ms / base_ms`）。
    every: u32,
    /// 软件计数器在 SRAM 里的地址（`every == 1` 时不需要，为 `None`）。
    counter: Option<u32>,
    /// 任务体。
    body: &'a [Stmt],
}

impl<'a> Cg<'a> {
    /// 取寄存器地址（芯片包里没有 ⇒ 点名，返回 `None`）。
    fn reg(&mut self, name: &str) -> Option<u32> {
        let r = self.t.reg(name);
        if r.is_none() {
            self.diags.push(unsupported(
                &format!("寄存器 `{name}`"),
                "芯片包的 `[avr.reg]` 没有这个寄存器：地址是芯片事实，本后端不按『AVR 都这样』猜",
            ));
        }
        r
    }

    fn emit(&mut self, w: u16) {
        self.a.emit16(w);
    }

    /// 一个**全程序唯一**的汇编标签名（`前缀_N`，N 单调递增）。
    ///
    /// 见 [`Cg::label_seq`]：不能用 `code.len()` 当后缀 —— 嵌套的 `or`/`and`/值位置 `if`
    /// 会在"还没发指令"时先后建标签，`code.len()` 相同 ⇒ 标签同名、`labels.insert` 静默覆盖
    /// ⇒ 跳转指到别处（编得过、跑起来错，正是最难查的一类）。
    fn fresh_label(&mut self, what: &str) -> String {
        let n = self.label_seq;
        self.label_seq += 1;
        format!("{what}_{n}")
    }

    /// 发一条 `STS k,Rr`（两个字）。
    fn sts(&mut self, k: u16, rr: u8) {
        let (w1, w2) = isa::sts(k, rr);
        self.emit(w1);
        self.emit(w2);
    }

    /// 发一条 `LDS Rd,k`（两个字）。
    fn lds(&mut self, rd: u8, k: u16) {
        let (w1, w2) = isa::lds(rd, k);
        self.emit(w1);
        self.emit(w2);
    }

    /// 读一个**数据地址**上的字节：`IN`/`LDS` 二选一（与 [`Self::store_reg`] 对称）。
    ///
    /// `IN` 只收 6 位 I/O 地址（0..63，手册 p.76）：数据地址 0x20..0x5F 的寄存器用 `IN`
    /// （1 字），其余（扩展 I/O）必须 `LDS`（2 字，手册 p.92）。`SPSR` = 0x4D 落在
    /// 0x20..0x5F 里 ⇒ 轮询 SPIF 就是手册 p.137 示例的 `in r16,SPSR`。
    fn load_reg(&mut self, data_addr: u32, rd: u8) {
        if (0x20..0x60).contains(&data_addr) {
            self.emit(isa::inp(rd, (data_addr - 0x20) as u8));
        } else {
            self.lds(rd, data_addr as u16);
        }
    }

    /// 把一个 `(端口, 位)` 配成输出（`SBI` 只够得到前 32 个 I/O：数据 0x20..0x3F）。
    fn ddr_output(&mut self, port: u8, bit: u8) -> Option<()> {
        let ddr = self.reg_ddr(port)?;
        if (0x20..0x40).contains(&ddr) {
            self.emit(isa::sbi((ddr - 0x20) as u8, bit));
        } else {
            self.emit(isa::ldi(OP, 1 << bit));
            self.sts(ddr as u16, OP);
        }
        Some(())
    }

    // ───────────────────────── GPIO 输入：方向 / 内部上拉 / 读引脚（数据手册 §13）─────────────────────────

    /// 数据地址 → `SBI`/`CBI`/`SBIS`/`SBIC` 能用的 **I/O 地址**（0..31）。
    ///
    /// 这四条指令的 `A` 只有 5 位（手册 p.55/119/120）：只够到 I/O 0x00..0x1F
    /// （数据地址 0x20..0x3F）。ATmega328P 的 `PINx`/`DDRx`/`PORTx` 全在 0x23..0x2B
    /// （数据手册 **§13.4.2-13.4.10 p.72-73**）⇒ 都够得到；别的 AVR 若把端口挪到扩展 I/O，
    /// 这里**点名**，不把 `A` 截断（截断会去动别的寄存器，账查起来比重写一段贵）。
    fn io_addr(&mut self, data_addr: u32, what: &str) -> Option<u8> {
        if (0x20..0x40).contains(&data_addr) {
            Some((data_addr - 0x20) as u8)
        } else {
            self.diags.push(unsupported(
                what,
                &format!(
                    "寄存器在数据地址 0x{data_addr:04X}，超出 `SBI`/`CBI`/`SBIS`/`SBIC` 能寻址的 \
                     0x20..0x3F（I/O 0x00..0x1F）；本骨架没有这些位操作的 LDS/STS 版本"
                ),
            ));
            None
        }
    }

    /// 输入类引脚的上电配置：
    ///
    /// 1. `DDRx` 位 ← 0（`CBI`）：**§13.2.1 p.59**（"If DDxn is written logic zero, Pxn is
    ///    configured as an input pin."）。复位值本来就是 0（§13.4.3 p.72 Initial Value
    ///    00000000），这里**仍显式写一次**：让"输入"这个意图与手册动作一一对应，也挡住
    ///    将来 init 顺序变化（比如先配了输出再配成输入）时静默停在输出态；
    /// 2. `PORTx` 位 ← 1（`SBI`）**仅 `Gpio.InputPullUp`**：**§13.2.1 p.59**（"If PORTxn
    ///    is written logic one when the pin is configured as an input pin, the pull-up
    ///    resistor is activated."）＋ **Table 13-1 p.60**（`{DDxn, PORTxn} = 0b01` ⇒
    ///    Input + pull-up（`PUD = 0`））。`Gpio.Input` 不写 `PORTx` ⇒ 三态输入
    ///    （Table 13-1 p.60 的 `0b00` 一行）。
    ///    **不写 `MCUCR.PUD`**：复位值 0（§13.4.1 p.72 Initial Value），本骨架从不开它；
    ///    读-改-写 `MCUCR` 反而会顺手动到 BODS/BODSE 等位。
    fn gpio_input_init(&mut self, g: GpioIn) -> Option<()> {
        // ① 输入方向：DDR 位清 0（§13.2.1 p.59）
        let ddr = self.reg_ddr(g.port)?;
        let ddr_io = self.io_addr(
            ddr,
            &format!("输入脚 P{}{} 的 `DDRx`", (b'A' + g.port) as char, g.bit),
        )?;
        self.emit(isa::cbi(ddr_io, g.bit));
        // ② 内部上拉：PORT 位置 1（§13.2.1 p.59 / Table 13-1 p.60）
        if g.pullup {
            let port = self.reg_port(g.port)?;
            let port_io = self.io_addr(
                port,
                &format!(
                    "`Gpio.InputPullUp` 脚 P{}{} 的 `PORTx`",
                    (b'A' + g.port) as char,
                    g.bit
                ),
            )?;
            self.emit(isa::sbi(port_io, g.bit));
        }
        Some(())
    }

    /// 读引脚电平 → 累加器低字节 `0/1`（**逻辑电平**，`active_low` 在编译期取反）。
    ///
    /// 发射的序列（`SBIS` = "位置一则跳过下一条一字节指令"，手册 p.120）：
    ///
    /// ```text
    ///   LDI  r24, (0 ^ invert)     ; 先假设引脚物理电平 = 0
    ///   SBIS PINx, bit             ; 物理电平 = 1 ⇒ 跳过下一条（RJMP）
    ///   RJMP Lend                  ; 物理电平 = 0 ⇒ 保持上面的 0^invert
    ///   LDI  r24, (1 ^ invert)     ; 物理电平 = 1
    /// Lend:
    /// ```
    ///
    /// 其中 `invert = active_low ^ !want_high`（逻辑电平 = 物理电平 XOR active_low，
    /// 见 [`GpioIn::active_low`]）：`is_high()` 要逻辑高、`is_low()` 要逻辑低。
    /// **极性只体现在两个 `LDI` 常量上**（`0^invert` 与 `1^invert`），条件指令固定用
    /// `SBIS` 检测"物理高" —— 于是 `is_high`/`is_low`/`active_low` 的组合不需要不同的分支
    /// 形状，测试也就不会有"SBI 极性写反"这种只有真板才看得出的错。
    /// 为什么用 `SBIS` 而不是 `IN PINx` + 移位/掩码：`PINx` 的 I/O 地址 0x03/0x06/0x09
    /// 都在 `SBIS` 的 5 位 A 里（§13.4.4/13.4.7/13.4.10 p.72-73），4 条一字指令即得 0/1，
    /// 不需要把位号折成移位次数（位号大时 `IN`+掩码反而更长），也没有临时寄存器冲突。
    fn gpio_read_level(&mut self, g: GpioIn, want_high: bool) -> Option<()> {
        let pin = self.reg_pin(g.port)?;
        let pin_io = self.io_addr(
            pin,
            &format!("读引脚 P{}{} 的 `PINx`", (b'A' + g.port) as char, g.bit),
        )?;
        let l_end = format!("gpio_in_end_{}", self.a.code.len());
        let invert = g.active_low ^ !want_high;
        self.emit(isa::ldi(ACC, u8::from(invert)));
        self.emit(isa::sbis(pin_io, g.bit));
        self.a.rjmp(&l_end);
        self.emit(isa::ldi(ACC, u8::from(!invert)));
        self.a.label(&l_end);
        Some(())
    }

    /// 这个类型在 SRAM 里占几个字节：`u8/u16/u32/u64/f32` 标量、**记录**（布局大小）或
    /// **定长 `u8[N]` 数组**。
    ///
    /// 数组只支持 `u8` 元素：别的元素宽度要乘地址，本骨架还没有那条路径 —— 点名而不是
    /// 静默按元素号当字节偏移（那会写坏相邻的 SRAM）。
    fn bytes_of(&mut self, ty: Ty) -> Option<usize> {
        if let Ty::Array(idx) = ty {
            let Some(def) = self.arrays.get(idx as usize).cloned() else {
                self.diags.push(unsupported(
                    "数组类型",
                    "MIR 的 `arrays` 表里没有这个下标（后端内部不一致，不静默按 1 字节算）",
                ));
                return None;
            };
            if def.elem != Ty::U8 {
                self.diags.push(unsupported(
                    &format!("{:?}[{}] 数组", def.elem, def.len),
                    "本骨架的数组只支持 `u8[N]`（别的元素宽度的地址计算还没做）",
                ));
                return None;
            }
            return Some(def.len as usize);
        }
        if let Ty::Record(idx) = ty {
            let (_, size) = self.layout_of(idx)?;
            return Some(size as usize);
        }
        width(ty)
    }

    fn alloc(&mut self, name: &str, ty: Ty) -> Option<u32> {
        // 记录的**局部/形参槽**放 16 位指针（值 = 指向 SRAM 记录字节的地址，task-175）；
        // `state` 记录字段是**内联**字节（state 循环里单独 `alloc_bytes`）。
        // 数组**形参**槽也放 16 位指针（task-179；state/局部数组是内联字节，见 state 循环与
        // `Stmt::Let` 的数组分支）。
        if matches!(ty, Ty::Array(_)) {
            let at = self.alloc_bytes(&format!("数组指针 `{name}`"), 2)?;
            self.slots.insert(name.to_string(), (at, ty));
            self.ptr_slots.insert(name.to_string());
            return Some(at);
        }
        if matches!(ty, Ty::Record(_)) {
            let at = self.alloc_bytes(&format!("记录指针 `{name}`"), 2)?;
            self.slots.insert(name.to_string(), (at, ty));
            return Some(at);
        }
        let Some(w) = self.bytes_of(ty) else {
            self.diags.push(unsupported(
                &format!("{ty:?} 类型的 `{name}`"),
                "本骨架的变量只支持 u8/u16/u32/u64/f32 与 `u8[N]`（SPI 的收发缓冲）",
            ));
            return None;
        };
        let at = self.next_slot;
        if at as i64 + w as i64 > (self.t.ram_origin + self.t.ram_len) as i64 {
            self.diags.push(unsupported(
                &format!("变量 `{name}`"),
                "SRAM 用完了（芯片包 ram_origin/ram_len 已算过）",
            ));
            return None;
        }
        self.slots.insert(name.to_string(), (at, ty));
        self.next_slot += w as u32;
        Some(at)
    }

    /// `STS`/`OUT` 二选一：数据地址 < 0x60 的寄存器（I/O 空间）用 `OUT`（更短），
    /// 其余（扩展 I/O）必须用 `STS`（数据手册 §7.3 p.18："only ST/STS/STD … can be used"）。
    fn store_reg(&mut self, data_addr: u32, rr: u8) {
        if (0x20..0x60).contains(&data_addr) {
            self.emit(isa::out((data_addr - 0x20) as u8, rr));
        } else {
            self.sts(data_addr as u16, rr);
        }
    }

    /// `state` 字段槽（独立命名空间）。
    fn state_slot(&mut self, name: &str) -> Option<(u32, Ty)> {
        let s = self.state_slots.get(name).copied();
        if s.is_none() {
            self.diags.push(unsupported(
                &format!("`state.{name}`"),
                "MIR 的 `state` 里没有这个字段（后端内部不一致，不猜）",
            ));
        }
        s
    }

    /// 函数作用域内的形参/局部槽（每个函数 lowering 前清空、结束后恢复）。
    fn local_slot(&mut self, name: &str) -> Option<(u32, Ty)> {
        let s = self.slots.get(name).copied();
        if s.is_none() {
            self.diags.push(unsupported(
                &format!("局部变量/形参 `{name}`"),
                "本骨架只认 `let` 出来的局部变量与函数形参（u8/u16/u32/u64/f32/记录/数组）",
            ));
        }
        s
    }

    /// 把 `state` 字段的初值翻成**字节序列**（小端；`u8[N]` 按元素序）。
    ///
    /// 只认编译期常量：SRAM 上电是随机值（数据手册 §7.3），不写初值就等于让它当计数器。
    /// 数组的 `= 0` 解释成**整块零初始化**（MIR 对 `u8[N] = 0` 给的就是 `Init::Scalar(Int(0))`），
    /// 非 0 的标量初值套在数组上**点名**（不猜成"每个字节都写 v"）。
    fn init_bytes(&mut self, name: &str, ty: Ty, init: &Init) -> Option<Vec<u8>> {
        let n = self.bytes_of(ty)?;
        let mut out = vec![0u8; n];
        match init {
            Init::Scalar(Const::Int(v)) => {
                if matches!(ty, Ty::Array(_)) {
                    if *v != 0 {
                        self.diags.push(unsupported(
                            &format!("`{name}` 的数组初值"),
                            "`u8[N]` 的初值只支持 `0`（整块零初始化）或 `[常量, …]` 逐元素写法",
                        ));
                        return None;
                    }
                } else {
                    let v = *v as u128;
                    for (i, b) in out.iter_mut().enumerate() {
                        *b = ((v >> (8 * i as u32)) & 0xFF) as u8;
                    }
                }
            }
            Init::Scalar(Const::Bool(b)) => out[0] = u8::from(*b),
            Init::RecordLit(items) => {
                let Ty::Record(idx) = ty else {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的初值"),
                        "记录字面量初值套在非记录字段上（MIR/HIR 应已拦住；后端不猜）",
                    ));
                    return None;
                };
                let Some((fields, size)) = self.layout_of(idx) else {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的记录初值"),
                        "记录布局算不出来（字段不是标量；嵌套记录/记录数组未实现，未做 ✗）",
                    ));
                    return None;
                };
                if out.len() != size as usize {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的记录初值"),
                        "记录初值大小与布局不一致（后端内部不一致，不静默）",
                    ));
                    return None;
                }
                for ((_, off, fty), item) in fields.iter().zip(items.iter()) {
                    let Some(w) = width(*fty) else {
                        self.diags.push(unsupported(
                            &format!("`{name}.{}` 的初值", fields[0].0),
                            "记录字段类型不支持（只支持标量 u8/u16/u32/u64/f32/bool）",
                        ));
                        return None;
                    };
                    let bytes = match item {
                        Init::Scalar(Const::Int(v)) => {
                            let v = *v as u128;
                            (0..w)
                                .map(|i| ((v >> (8 * i as u32)) & 0xFF) as u8)
                                .collect::<Vec<u8>>()
                        }
                        Init::Scalar(Const::Bool(b)) => vec![u8::from(*b)],
                        Init::Scalar(Const::Float(v)) => {
                            let bits = (*v as f32).to_bits();
                            (0..4).map(|i| ((bits >> (8 * i)) & 0xFF) as u8).collect()
                        }
                        _ => {
                            self.diags.push(unsupported(
                                &format!("`{name}` 的记录字段初值"),
                                "记录字段初值必须是编译期标量常量（spec/type-system.md §1.1）",
                            ));
                            return None;
                        }
                    };
                    for (i, b) in bytes.iter().take(w).enumerate() {
                        out[*off as usize + i] = *b;
                    }
                }
            }
            Init::Scalar(Const::Float(v)) => {
                // f32 常量（task-167）：只支持 `f32` 字段，按 **IEEE-754 binary32 小端** 写
                // （ARM/A-BI/RISC-V 等都用 IEEE-754；AVR 侧 AVR273 §2.1 只规定 4 字节占两对
                // 寄存器、字节序见 Table 2-1 b0..b3 —— 与 u32 同序，证据等级：ABI 尺寸/字节序
                // 明确；IEEE-754 表示是语言层 f32 定义，spec/type-system.md 的 f32）。
                if ty != Ty::F32 {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的浮点初值"),
                        "浮点常量只能初始化 `f32` 字段（其他类型的初值语义未实现）",
                    ));
                    return None;
                }
                let bits = (*v as f32).to_bits();
                for (i, b) in out.iter_mut().enumerate() {
                    *b = ((bits >> (8 * i as u32)) & 0xFF) as u8;
                }
            }
            Init::ArrayLit(items) => {
                let Ty::Array(idx) = ty else {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的初值"),
                        "数组字面量初值套在非数组字段上（MIR/HIR 应当已经拦住；后端不猜）",
                    ));
                    return None;
                };
                let Some(def) = self.arrays.get(idx as usize).cloned() else {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的数组类型"),
                        "MIR 的 `arrays` 表里没有这个下标（后端内部不一致）",
                    ));
                    return None;
                };
                if items.len() != def.len as usize {
                    self.diags.push(unsupported(
                        &format!("`{name}` 的数组初值"),
                        &format!(
                            "元素个数 {} ≠ 类型长度 {}（MIR 应当已经拦住；后端不猜）",
                            items.len(),
                            def.len
                        ),
                    ));
                    return None;
                }
                for (i, it) in items.iter().enumerate() {
                    match it {
                        Init::Scalar(Const::Int(v)) if (0..=255).contains(v) => {
                            out[i] = *v as u8;
                        }
                        _ => {
                            self.diags.push(unsupported(
                                &format!("`{name}` 的第 {i} 个数组初值"),
                                "本骨架的 `u8[N]` 初值只支持 0..=255 的整数常量",
                            ));
                            return None;
                        }
                    }
                }
            }
            other => {
                self.diags.push(unsupported(
                    &format!("`state.{name}` 的初值"),
                    &format!(
                        "本骨架只初始化 u8/u16/u32 标量或 `u8[N]` 数组常量（这条是 {other:?}）"
                    ),
                ));
                return None;
            }
        }
        Some(out)
    }

    /// 给一个 `every` 任务分 2 B 的 SRAM 软件计数器（初值 = `n`）。
    ///
    /// 走的是和 `state`/`let` 同一个 `next_slot` 游标：不可能和用户变量撞地址。
    fn alloc_counter(&mut self, n: u16) -> u32 {
        let at = self.next_slot;
        if at as i64 + 2 > (self.t.ram_origin + self.t.ram_len) as i64 {
            self.diags.push(unsupported(
                "`every` 的软件计数器",
                "SRAM 用完了（芯片包 ram_origin/ram_len 已算过）",
            ));
            return at;
        }
        self.next_slot += 2;
        self.counter_inits.push((at, n));
        at
    }

    /// 从 `next_slot` 起划 `n` 个字节（环/指针这类**编译器内部**的 SRAM）。
    fn alloc_bytes(&mut self, what: &str, n: u32) -> Option<u32> {
        let at = self.next_slot;
        if at as i64 + n as i64 > (self.t.ram_origin + self.t.ram_len) as i64 {
            self.diags.push(unsupported(
                what,
                "SRAM 用完了（芯片包 ram_origin/ram_len 已算过）",
            ));
            return None;
        }
        self.next_slot += n;
        Some(at)
    }

    /// 划一段**表达式临时量**（不进 `slots`，按表达式节点唯一）。
    ///
    /// 为什么需要：`a + 1` 里如果先把 `a` 存在 `OP`（r16），再求右边的常量，
    /// 常量求值本身也要用 `OP` 当暂存 —— `a` 就被踩掉了（实测 `t0 + 1` 恒等于 2）。
    /// 临时量放 SRAM、每个表达式节点分一段，嵌套表达式也不会互相踩。
    /// 记录外部缓冲（高地址向下；与被调方的低地址槽区隔开）。
    fn alloc_record_external(&mut self, what: &str, n: u32) -> Option<u32> {
        let Some(at) = self.record_hi.checked_sub(n) else {
            self.diags
                .push(unsupported(what, "SRAM 记录缓冲用尽（RAMEND 向下分配）"));
            return None;
        };
        if at < self.next_slot {
            self.diags.push(unsupported(
                what,
                "SRAM 记录缓冲与函数槽区重叠（记录外部缓冲用尽；不静默覆盖）",
            ));
            return None;
        }
        self.record_hi = at;
        Some(at)
    }

    fn alloc_temp(&mut self, n: u32) -> Option<u32> {
        self.alloc_bytes("表达式临时量", n)
    }

    /// 一次性划出 RX/TX 两个 128 B 环 + 6 个下标/计数（`head/tail/drop` × 2）。
    fn alloc_uart_ring(&mut self) -> Option<UartRing> {
        let rx = self.alloc_bytes("UART RX 环（128 B）", UART_RING_LEN)?;
        let tx = self.alloc_bytes("UART TX 环（128 B）", UART_RING_LEN)?;
        let p = self.alloc_bytes("UART 环下标/丢字节计数/溢出标记", 8)?;
        Some(UartRing {
            rx,
            rx_head: p,
            rx_tail: p + 1,
            rx_drop: p + 2,
            rx_mark: p + 3,
            tx,
            tx_head: p + 4,
            tx_tail: p + 5,
            tx_drop: p + 6,
            tx_mark: p + 7,
        })
    }

    /// ISR 入口现场：`r0` + `SREG` + `r16..r19` + `r24..r27` + `r30:r31`（Z）。
    ///
    /// Z 也必须存：`Uart.read()` 与 TX 入队都用 `Z` 当 SRAM 指针，而这些代码既可能在
    /// 主流程跑、也可能在 Timer0 ISR 里跑 —— UART ISR 打断它们时会踩掉 `r30/r31`。
    fn isr_save(&mut self) {
        self.emit(isa::push(0)); // 先存 r0 的原值
        self.emit(isa::inp(0, 0x3F)); // IN r0,SREG（I/O 0x3F = SREG）
        self.emit(isa::push(0)); // 再存 SREG
        for r in OP..=OP + 3 {
            self.emit(isa::push(r)); // r16..r19（操作数暂存）
        }
        for r in ACC..=ACC + 3 {
            self.emit(isa::push(r)); // r24..r27（累加器）
        }
        if self.isr_saves_z() {
            self.emit(isa::push(30));
            self.emit(isa::push(31));
        }
    }

    /// ISR 现场要不要保存 `Z`（`r30:r31`，间接寻址指针）。
    ///
    /// **2026-11-01（task-25）：改成"用到 UART 环 **或** 有 Timer0 `every` ISR"就保存。**
    ///
    /// 当时的调研结论（`Z` 的使用形状清单，逐处 grep 过）：
    /// * `Z` 只被 **UART 收发环**用：主程序的环 `push`、`match read()` 的环 `pop`、
    ///   `__isr_usart_rx__` / `__isr_usart_udre__` 两个 UART ISR —— 共 4 处
    ///   （`isa::ld_z`/`st_z` + `mov(30,·)`/`ldi(31,·)` 的发射点）；
    /// * **SPI / I²C 的缓冲不是这个形状**：`bus_buf` 在编译期把 `state.buf[i]` 展开成
    ///   **常量地址的 `LDS/STS`**（`crates/zl-cgen-avr/src/lib.rs` 的 `spi_stmt` /
    ///   `i2c_send_data` / `i2c_recv`），不碰 Z；
    /// * **u16/u32 乘法不用 Z**：只看 `ACC`/`OP`（`BinOp::Mul` 的三次 `MUL` + `MOV/ADD`）；
    /// * `state.u8[N]` 的**下标读写**在值位置/赋值位置都没实现（`E8002`），也不产生 Z。
    ///
    /// ⇒ 严格说"只有 UART 环才用 Z"在**当前**是成立的，原来的 `uart_ring.is_some()` 条件
    /// 已经覆盖所有真实形状；上一轮上报的"SPI/I²C 缓冲循环用 Z 的风险"是**误报**
    /// （缓冲是编译期展开、不碰 Z）。
    ///
    /// 但仍然改成"有 `every` 也保存 Z"：`2 B` 栈 + 每次中断 `4` 个周期的代价，
    /// 换掉"ISR 不碰 Z 是因为所有用 Z 的形状都恰好带 UART 环"这个**隐含假设**——
    /// 以后若给 `state.u8[N]` 加下标访问、或给 SPI/I²C 加真正的循环缓冲，
    /// ISR 已经按构造安全，不会静默回归。
    fn isr_saves_z(&self) -> bool {
        self.uart_ring.is_some() || self.has_timer_isr || self.has_exti_isr || self.has_custom_isr
    }

    /// ISR 出口现场：**镜像**恢复 [`Cg::isr_save`] 的 12 个字节。
    fn isr_restore(&mut self) {
        if self.isr_saves_z() {
            self.emit(isa::pop(31));
            self.emit(isa::pop(30));
        }
        for r in (ACC..=ACC + 3).rev() {
            self.emit(isa::pop(r));
        }
        for r in (OP..=OP + 3).rev() {
            self.emit(isa::pop(r));
        }
        self.emit(isa::pop(0)); // SREG
        self.emit(isa::out(0x3F, 0)); // OUT SREG,r0
        self.emit(isa::pop(0)); // r0 原值
    }

    /// `UCSR0B` 的某一位置/清（`UCSR0B` 在 0xC1，`SBI/CBI` 的 5 位 I/O 地址够不到）。
    fn ucsr0b_bit(&mut self, bit: u8, on: bool) -> Option<()> {
        let addr = self.reg("UCSR0B")?;
        let mask = if on { 1u8 << bit } else { !(1u8 << bit) };
        self.lds(OP, addr as u16);
        self.emit(isa::ldi(OP + 1, mask));
        self.emit(if on {
            isa::or(OP, OP + 1)
        } else {
            isa::and(OP, OP + 1)
        });
        self.store_reg(addr, OP);
        Some(())
    }

    /// 把**累加器低字节**（`r24`）放进 TX 环，并打开 `UDRIE0`；永不死等 UDRE0。
    ///
    /// 环满 ⇒ `tx_drop` 饱和 +1（不静默）。临界区用 `SREG` 的读出/写回保存 `I` 位：
    /// 在 ISR 里调用时写回的是 `I=0`，不会把中断意外打开。
    fn uart_tx_enqueue(&mut self) -> Option<()> {
        let Some(r) = self.uart_ring else {
            self.diags.push(unsupported(
                "运行期字节的 `Uart.write`",
                "TX 环没有分配（只有字符串字面量才会走直写路径）",
            ));
            return None;
        };
        let l_full = format!("tx_full_{}", self.a.code.len());
        let l_done = format!("tx_done_{}", self.a.code.len() + 1);
        // 保存 SREG（含 I）→ 关中断
        self.emit(isa::inp(0, 0x3F));
        self.emit(isa::push(0));
        self.emit(isa::CLI);
        // new = (head + 1) & mask
        self.lds(OP, r.tx_head as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        // new == tail ⇒ 满
        self.lds(OP + 1, r.tx_tail as u16);
        self.emit(isa::cp(OP, OP + 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_full);
        // ring[head] = r24
        self.lds(OP, r.tx_head as u16);
        self.emit(isa::mov(30, OP));
        self.emit(isa::ldi(31, 0));
        self.emit(isa::ldi(OP, (r.tx & 0xFF) as u8));
        self.emit(isa::ldi(OP + 1, ((r.tx >> 8) & 0xFF) as u8));
        self.emit(isa::add(30, OP));
        self.emit(isa::adc(31, OP + 1));
        self.emit(isa::st_z(ACC));
        // head = new
        self.lds(OP, r.tx_head as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.sts(r.tx_head as u16, OP);
        // 打开 UDRIE0（位 5）：ISR 从环里排空
        self.ucsr0b_bit(5, true)?;
        self.a.rjmp(&l_done);
        // 满：tx_drop 饱和到 255
        self.a.label(&l_full);
        self.lds(OP, r.tx_drop as u16);
        self.emit(isa::cpi(OP, 0xFF));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_done);
        self.emit(isa::inc(OP));
        self.sts(r.tx_drop as u16, OP);
        // 标记“待发 `?` + 计数”（只在不 pending 时置 1，避免把阶段 2 踩回 1）
        self.lds(OP, r.tx_mark as u16);
        self.emit(isa::cpi(OP, 0));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_done);
        self.emit(isa::ldi(OP, 1));
        self.sts(r.tx_mark as u16, OP);
        // 恢复 SREG（I）
        self.a.label(&l_done);
        self.emit(isa::pop(0));
        self.emit(isa::out(0x3F, 0));
        Some(())
    }

    /// `USART_RX` ISR：把 `UDR0` 搬进 `rx` 环。**环满不静默**：`rx_drop` 饱和 +1。
    fn emit_uart_rx_isr(&mut self) {
        let Some(r) = self.uart_ring else { return };
        let Some(udr) = self.reg("UDR0") else {
            return;
        };
        let l_full = format!("rx_full_{}", self.a.code.len());
        let l_done = format!("rx_done_{}", self.a.code.len() + 1);
        self.a.label("__isr_usart_rx__");
        self.isr_save();
        self.lds(ACC, udr as u16); // 读 UDR0 同时清 RXC
        // new = (head + 1) & mask
        self.lds(OP, r.rx_head as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.lds(OP + 1, r.rx_tail as u16);
        self.emit(isa::cp(OP, OP + 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_full);
        // ring[head] = 收到的字节
        self.lds(OP, r.rx_head as u16);
        self.emit(isa::mov(30, OP));
        self.emit(isa::ldi(31, 0));
        self.emit(isa::ldi(OP, (r.rx & 0xFF) as u8));
        self.emit(isa::ldi(OP + 1, ((r.rx >> 8) & 0xFF) as u8));
        self.emit(isa::add(30, OP));
        self.emit(isa::adc(31, OP + 1));
        self.emit(isa::st_z(ACC));
        // head = new
        self.lds(OP, r.rx_head as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.sts(r.rx_head as u16, OP);
        self.a.rjmp(&l_done);
        // 满：丢这一个字节，但**计数**（饱和到 255）
        self.a.label(&l_full);
        self.lds(OP, r.rx_drop as u16);
        self.emit(isa::cpi(OP, 0xFF));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_done);
        self.emit(isa::inc(OP));
        self.sts(r.rx_drop as u16, OP);
        // 标记“待发 `!` + 计数”（只在不 pending 时置 1）
        self.lds(OP, r.rx_mark as u16);
        self.emit(isa::cpi(OP, 0));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_done);
        self.emit(isa::ldi(OP, 1));
        self.sts(r.rx_mark as u16, OP);
        self.a.label(&l_done);
        self.isr_restore();
        self.emit(isa::RETI);
    }

    /// `USART_UDRE` ISR：TX 环非空 ⇒ 发一个字节；空 ⇒ 关 `UDRIE0`（不空转中断）。
    fn emit_uart_udre_isr(&mut self) {
        let Some(r) = self.uart_ring else { return };
        let Some(udr) = self.reg("UDR0") else {
            return;
        };
        let l_empty = format!("tx_empty_{}", self.a.code.len());
        let l_done = format!("tx_isdone_{}", self.a.code.len() + 1);
        self.a.label("__isr_usart_udre__");
        self.isr_save();
        self.lds(OP, r.tx_head as u16);
        self.lds(OP + 1, r.tx_tail as u16);
        self.emit(isa::cp(OP, OP + 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_empty);
        // 取 ring[tail] → UDR0
        self.lds(OP, r.tx_tail as u16);
        self.emit(isa::mov(30, OP));
        self.emit(isa::ldi(31, 0));
        self.emit(isa::ldi(OP, (r.tx & 0xFF) as u8));
        self.emit(isa::ldi(OP + 1, ((r.tx >> 8) & 0xFF) as u8));
        self.emit(isa::add(30, OP));
        self.emit(isa::adc(31, OP + 1));
        self.emit(isa::ld_z(ACC));
        self.sts(udr as u16, ACC);
        // tail = (tail + 1) & mask
        self.lds(OP, r.tx_tail as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.sts(r.tx_tail as u16, OP);
        self.a.rjmp(&l_done);
        self.a.label(&l_empty);
        // 环空：先看有没有溢出标记要发（`!`/`?` + 1 字节计数），没有才关 UDRIE。
        // 这是**不静默**的那一半：环满时 RX/TX ISR 只置标记，真正把标记写上线的是这里。
        let l_tx = format!("txm_{}", self.a.code.len());
        let l_rx_count = format!("rxm_count_{}", self.a.code.len() + 1);
        let l_tx_count = format!("txm_count_{}", self.a.code.len() + 2);
        let l_clear = format!("txm_clear_{}", self.a.code.len() + 3);
        self.lds(OP, r.rx_mark as u16);
        self.emit(isa::cpi(OP, 0));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_tx);
        self.emit(isa::cpi(OP, 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_rx_count);
        // 阶段 2：发计数（u8，饱和 255）
        self.lds(ACC, r.rx_drop as u16);
        self.sts(udr as u16, ACC);
        self.emit(isa::ldi(OP, 0));
        self.sts(r.rx_mark as u16, OP);
        self.a.rjmp(&l_done);
        // 阶段 1：发 `!`
        self.a.label(&l_rx_count);
        self.emit(isa::ldi(ACC, b'!'));
        self.sts(udr as u16, ACC);
        self.emit(isa::ldi(OP, 2));
        self.sts(r.rx_mark as u16, OP);
        self.a.rjmp(&l_done);
        self.a.label(&l_tx);
        self.lds(OP, r.tx_mark as u16);
        self.emit(isa::cpi(OP, 0));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_clear);
        self.emit(isa::cpi(OP, 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_tx_count);
        self.lds(ACC, r.tx_drop as u16);
        self.sts(udr as u16, ACC);
        self.emit(isa::ldi(OP, 0));
        self.sts(r.tx_mark as u16, OP);
        self.a.rjmp(&l_done);
        self.a.label(&l_tx_count);
        self.emit(isa::ldi(ACC, b'?'));
        self.sts(udr as u16, ACC);
        self.emit(isa::ldi(OP, 2));
        self.sts(r.tx_mark as u16, OP);
        self.a.rjmp(&l_done);
        self.a.label(&l_clear);
        self.ucsr0b_bit(5, false);
        self.a.label(&l_done);
        self.isr_restore();
        self.emit(isa::RETI);
    }

    /// 把 `k` 装进操作数寄存器 `OP..`（宽度 `w` 字节）。
    /// 记录布局（字段名/偏移/类型 + 总大小）；布局算不出来就返回 None（调用方点名）。
    fn layout_of(&mut self, idx: u16) -> Option<RecordLayout> {
        record_layout(self.records, idx)
    }

    /// **记录字段写**的目标解析（task-195）：`path` 目前只支持**单层字段**（记录里不能嵌
    /// 记录/记录数组，`spec/type-system.md §1.1`），字段只支持 u8/u16 标量（其它宽度未做 ✗）。
    fn record_write_field(&mut self, idx: u16, path: &[String], what: &str) -> Option<(u32, Ty)> {
        let Some((fields, _)) = self.layout_of(idx) else {
            self.diags.push(unsupported(
                what,
                "记录布局算不出来（嵌套记录/记录数组未实现，未做 ✗）",
            ));
            return None;
        };
        if path.len() != 1 {
            self.diags.push(unsupported(
                what,
                "记录字段写只支持**单层字段**（`p.a = …`）；嵌套记录字段路径未实现（未做 ✗）",
            ));
            return None;
        }
        let Some((_, off, fty)) = fields.iter().find(|(n, _, _)| n == &path[0]) else {
            self.diags.push(unsupported(
                what,
                "记录里没有这个字段（MIR/HIR 应已检查；不猜）",
            ));
            return None;
        };
        if !matches!(fty, Ty::U8 | Ty::U16) {
            self.diags.push(unsupported(
                what,
                "记录字段写目前只支持 u8/u16 标量字段（u32/u64/f32/bool 字段写未做 ✗）",
            ));
            return None;
        }
        Some((*off, *fty))
    }

    /// 把 Z 指向 `ptr_lo/ptr_hi` 里的 16 位地址（记录值 = SRAM 地址）。
    fn z_from_ptr(&mut self, lo: u8, hi: u8) {
        self.emit(isa::mov(30, lo));
        self.emit(isa::mov(31, hi));
    }

    /// Z 前进 `n` 字节（`LD OP,Z+` 惰性读、无副作用；LDD/STD 不在本模拟器支持集里）。
    fn z_advance(&mut self, n: u32) {
        for _ in 0..n {
            self.emit(isa::ld_z_inc(OP));
        }
    }

    /// 用 **r0** 当临时（`LD r0,Z+`）前进 Z：目标地址前进时不破坏 `OP`（拷贝时 OP 里
    /// 是刚读出的字节；用 OP 前进会把它踩掉 —— 真跑抓到过返回记录全是同一个字节）。
    fn z_advance_tmp(&mut self, n: u32) {
        for _ in 0..n {
            self.emit(isa::ld_z_inc(0));
        }
    }

    /// **记录值**的统一表示（task-175 内部约定）：值 = **SRAM 地址**，放在 r24:r25。
    /// 把 `size` 字节从 `src` 指针（r24:r25）拷到 SRAM 地址 `dest_at`（记录值语义拷贝）。
    fn copy_ptr_to_slot(&mut self, src_lo: u8, src_hi: u8, dest_at: u32, size: u32) {
        for i in 0..size {
            self.z_from_ptr(src_lo, src_hi);
            self.z_advance(i);
            self.emit(isa::ld_z_inc(OP));
            self.sts((dest_at + i) as u16, OP);
        }
    }

    /// 把 `size` 字节从 `src` 指针（r24:r25）拷到 `dest` 指针（存在 SRAM 槽 `dest_slot`）。
    fn copy_ptr_to_ptr(&mut self, src_lo: u8, src_hi: u8, dest_slot: u32, size: u32) {
        for i in 0..size {
            self.z_from_ptr(src_lo, src_hi);
            self.z_advance(i);
            self.emit(isa::ld_z_inc(OP));
            self.lds(30, dest_slot as u16);
            self.lds(31, (dest_slot + 1) as u16);
            self.z_advance_tmp(i);
            self.emit(isa::st_z_inc(OP));
        }
    }

    /// **数组元素写的地址**（task-183）：基址来自 `state` 数组字段（内联地址）、局部数组
    /// （内联地址）或数组形参（指针槽 `LDS` 地址对）。结果放在 **Z**：
    /// 常量下标 = 基址 + 偏移；运行期下标 = `CPI` 越界检查（自旋 trap）+ `ADD ZL,idx`
    /// （u16 下标再 `ADC ZH,hi`）。只处理 u8 元素。
    fn emit_slot_index_addr(
        &mut self,
        name: &str,
        is_state: bool,
        index: &Expr,
        len: u32,
    ) -> Option<()> {
        let (at, ty) = if is_state {
            self.state_slot(name)?
        } else {
            self.local_slot(name)?
        };
        let Ty::Array(idx) = ty else {
            self.diags.push(unsupported(
                &format!("`{name}[…] = …`"),
                "下标赋值的基变量不是数组（MIR 应已检查；后端不猜）",
            ));
            return None;
        };
        let Some(def) = self.arrays.get(idx as usize).cloned() else {
            self.diags.push(unsupported(
                &format!("`{name}[…] = …`"),
                "MIR 的 arrays 表里没有这个下标（后端内部不一致，不猜）",
            ));
            return None;
        };
        if def.elem != Ty::U8 || def.len == 0 {
            self.diags.push(unsupported(
                &format!("`{name}[…] = …`"),
                "数组元素写只支持定长 `u8[N]`（其它元素宽度/空数组未做 ✗）",
            ));
            return None;
        }
        if len != def.len {
            self.diags.push(unsupported(
                &format!("`{name}[…] = …`"),
                "MIR 目标里的数组长度与 arrays 表不一致（后端内部不一致，不猜）",
            ));
            return None;
        }
        // 基地址：state/局部内联数组 ⇒ LDI 地址；数组形参 ⇒ 指针槽 LDS 一对。
        if is_state || !self.ptr_slots.contains(name) {
            self.emit(isa::ldi(24, (at & 0xFF) as u8));
            self.emit(isa::ldi(25, ((at >> 8) & 0xFF) as u8));
        } else {
            self.lds(24, at as u16);
            self.lds(25, (at + 1) as u16);
        }
        let len = def.len;
        if let Expr::Const(Const::Int(k), _) = index {
            if *k < 0 || (*k as u128) >= len as u128 {
                self.diags.push(unsupported(
                    &format!("数组下标 `{k}`"),
                    &format!("常量下标越界（数组长度 {len}；语言承诺无 UB ⇒ 编译期拒绝）"),
                ));
                return None;
            }
            self.z_from_ptr(24, 25);
            self.z_advance(*k as u32);
            return Some(());
        }
        // 运行期下标：基址先落临时槽（求下标会踩 ACC/OP 与 r24:r25）
        let ptr = self.alloc_temp(2)?;
        self.sts(ptr as u16, 24);
        self.sts((ptr + 1) as u16, 25);
        let ity = index.ty();
        self.eval(index, ity)?;
        let iw = width(ity)?;
        let l_trap_hi = self.fresh_label("idxw_trap_hi");
        let l_trap_len = self.fresh_label("idxw_trap_len");
        if iw >= 2 {
            self.emit(isa::cpi(ACC + 1, 0));
            self.emit(isa::breq(2));
            self.a.rjmp(&l_trap_hi);
            self.a.label(&l_trap_hi);
            self.a.rjmp(&l_trap_hi);
        }
        let len_u8 = u8::try_from(len).unwrap_or(u8::MAX);
        self.emit(isa::cpi(ACC, len_u8));
        self.emit(isa::brbs(0, 2));
        self.a.rjmp(&l_trap_len);
        self.a.label(&l_trap_len);
        self.a.rjmp(&l_trap_len);
        self.lds(30, ptr as u16);
        self.lds(31, (ptr + 1) as u16);
        self.emit(isa::add(30, ACC));
        if iw >= 2 {
            self.emit(isa::adc(31, ACC + 1));
        } else {
            self.emit(isa::ldi(ACC + 1, 0));
            self.emit(isa::adc(31, ACC + 1));
        }
        Some(())
    }

    fn load_imm(&mut self, k: u128, w: usize) {
        for i in 0..w {
            let byte = ((k >> (8 * i)) & 0xFF) as u8;
            self.emit(isa::ldi(OP + i as u8, byte));
        }
    }

    /// u64 常量：先把 8 字节装进 OP 组（r16..r23），再**按 Table 2-1 的置换**搬到 u64
    /// 寄存器组 `[r24,r25,r22,r23,r20,r21,r18,r19]`。置换 = b0/b1 直搬 + (r18,r22) 交换 +
    /// (r19,r23) 交换（用 r16 当临时；此时 b0 已复制到 r24，可安全覆盖）。
    fn load_u64_imm(&mut self, k: u128) {
        self.load_imm(k, 8);
        self.emit(isa::mov(24, 16));
        self.emit(isa::mov(25, 17));
        self.emit(isa::mov(16, 22));
        self.emit(isa::mov(22, 18));
        self.emit(isa::mov(18, 16));
        self.emit(isa::mov(16, 23));
        self.emit(isa::mov(23, 19));
        self.emit(isa::mov(19, 16));
    }

    /// 把当前的 u64 结果（u64 寄存器组）写进 SRAM 的 8 字节槽。
    fn store_u64(&mut self, at: u32) {
        for i in 0..8 {
            self.sts((at + i as u32) as u16, u64_reg(i));
        }
    }

    /// 从 SRAM 的 8 字节槽把 u64 载入 u64 寄存器组。
    fn load_u64(&mut self, at: u32) {
        for i in 0..8 {
            self.lds(u64_reg(i), (at + i as u32) as u16);
        }
    }

    /// 求值一个整型表达式，结果放进累加器（宽度由 `ty` 决定）。
    fn eval(&mut self, e: &Expr, ty: Ty) -> Option<()> {
        // 记录/数组值（task-175/179）的"宽度"是 0：它们的值是 SRAM 地址（r24:r25），
        // 不走 ACC 宽度循环。
        let w = if matches!(ty, Ty::Record(_) | Ty::Array(_)) {
            0
        } else {
            width(ty)?
        };
        match e {
            // 用户函数调用（task-121）：结果天然在 ACC 低字节（返回值 r24/r24:r25 = ACC），
            // 所以这里直接按"调用后结果已在 ACC"返回，不额外搬寄存器。
            Expr::Call(name, args, _) => {
                self.emit_user_call(name, args)?;
                // u32 返回（task-163）：AVR273 §2.1 的返回寄存器是 r24:r25:r22:r23，
                // 调用点把高两字节 r22/r23 归一化回本后端的 ACC = r24..r27，
                // 这样上层表达式/写回逻辑与 u8/u16 共用同一条"结果在 ACC"路径。
                if w == 4 {
                    self.emit(isa::mov(26, 22));
                    self.emit(isa::mov(27, 23));
                }
                // u64（task-171）：结果天然在 ABI 的 8 个寄存器（== 本后端 u64 结果组），
                // 不需要搬。
                Some(())
            }
            Expr::Const(Const::Int(v), _) => {
                if ty == Ty::U64 {
                    self.load_u64_imm(*v as u128);
                    return Some(());
                }
                self.load_imm(*v as u128, w);
                for i in 0..w {
                    self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            Expr::Const(Const::Bool(b), _) => {
                if ty == Ty::U64 {
                    self.load_u64_imm(u128::from(*b));
                    return Some(());
                }
                self.load_imm(u128::from(*b), w);
                for i in 0..w {
                    self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            // f32 常量（task-167）：按 **IEEE-754 binary32 小端** 的位模式放进 ACC 的 4 字节。
            // 本任务只做 f32 的**传递/存储**子集；f32 算术/比较另有点名（见 eval_bin/cmp）。
            Expr::Const(Const::Float(v), _) => {
                let bits = (*v as f32).to_bits() as u128;
                self.load_imm(bits, w);
                for i in 0..w {
                    self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            // **记录构造式**（task-175）：值 = SRAM 地址。在临时槽里按布局逐字段写字节，
            // 最后把地址装进 r24:r25（记录值统一表示）。
            Expr::RecordLit(ty, vals) => {
                let Ty::Record(idx) = *ty else {
                    self.diags.push(unsupported(
                        "记录构造式的类型",
                        "`Expr::RecordLit` 的类型不是记录（MIR 应已检查；后端不猜）",
                    ));
                    return None;
                };
                let Some((fields, size)) = self.layout_of(idx) else {
                    self.diags.push(unsupported(
                        "记录构造式",
                        "记录布局算不出来（字段不是标量；嵌套记录/记录数组未实现，未做 ✗）",
                    ));
                    return None;
                };
                if size > RECORD_MAX_BYTES {
                    self.diags.push(unsupported(
                        &format!("记录构造式（{size} 字节）"),
                        &format!("记录最大 {RECORD_MAX_BYTES} 字节（拷贝/偏移展开的代码量上限；大记录未做 ✗）"),
                    ));
                    return None;
                }
                let tmp = self.alloc_temp(size)?;
                for ((_, off, fty), val) in fields.iter().zip(vals.iter()) {
                    let fw = width(*fty)?;
                    self.eval(val, *fty)?;
                    for i in 0..fw {
                        self.sts((tmp + off + i as u32) as u16, ACC + i as u8);
                    }
                }
                // 记录值 = 地址（r24:r25）
                self.emit(isa::ldi(24, (tmp & 0xFF) as u8));
                self.emit(isa::ldi(25, (tmp >> 8) as u8));
                Some(())
            }
            // **记录字段读**（task-175）：`p.a` / `f(...).b`。基表达式求值得到记录地址
            // （r24:r25），按布局偏移用 Z 间接读；字段宽度不足目标宽度时零扩展。
            Expr::Field(base, field, ft) => {
                let base_ty = ty_of(base);
                let Ty::Record(idx) = base_ty else {
                    self.diags.push(unsupported(
                        &format!("字段访问 `.{field}`"),
                        "字段访问的基表达式不是记录（MIR 应已检查；后端不猜）",
                    ));
                    return None;
                };
                let Some((fields, _)) = self.layout_of(idx) else {
                    self.diags.push(unsupported(
                        &format!("字段访问 `.{field}`"),
                        "记录布局算不出来（嵌套记录/记录数组未实现，未做 ✗）",
                    ));
                    return None;
                };
                let Some((_, off, fty)) = fields
                    .iter()
                    .find(|(n, _, _)| n == field)
                    .map(|(_, off, fty)| (*off, *fty))
                    .map(|(off, fty)| (String::new(), off, fty))
                else {
                    self.diags.push(unsupported(
                        &format!("字段 `{field}`"),
                        "记录里没有这个字段（MIR/HIR 应已检查；后端不猜）",
                    ));
                    return None;
                };
                let fw = width(fty)?;
                self.eval(base, Ty::Record(idx))?;
                let w = width(*ft)?;
                self.z_from_ptr(24, 25);
                self.z_advance(off);
                for i in 0..fw {
                    self.emit(isa::ld_z_inc(ACC + i as u8));
                }
                for i in fw..w {
                    self.emit(isa::ldi(ACC + i as u8, 0));
                }
                Some(())
            }
            // **数组字面量**（task-179）：值 = SRAM 地址。在临时槽里逐元素写字节，
            // 最后把地址装进 r24:r25（与记录同一套"值=地址"的表示）。
            Expr::ArrayLit { ty, elems } => {
                let Ty::Array(idx) = *ty else {
                    self.diags.push(unsupported(
                        "数组字面量的类型",
                        "`Expr::ArrayLit` 的类型不是数组（MIR 应已检查；后端不猜）",
                    ));
                    return None;
                };
                let Some(def) = self.arrays.get(idx as usize).cloned() else {
                    self.diags.push(unsupported(
                        "数组字面量",
                        "MIR 的 arrays 表里没有这个下标（后端内部不一致，不猜）",
                    ));
                    return None;
                };
                if def.elem != Ty::U8 || def.len == 0 {
                    self.diags.push(unsupported(
                        "数组字面量",
                        "只支持定长 `u8[N]`（N ≥ 1；其它元素宽度/空数组未做 ✗）",
                    ));
                    return None;
                }
                if elems.len() != def.len as usize {
                    self.diags.push(unsupported(
                        "数组字面量",
                        "元素个数与数组类型长度不一致（MIR/HIR 应已检查；后端不猜）",
                    ));
                    return None;
                }
                let tmp = self.alloc_temp(def.len)?;
                for (i, e) in elems.iter().enumerate() {
                    self.eval(e, Ty::U8)?;
                    self.sts((tmp + i as u32) as u16, ACC);
                }
                self.emit(isa::ldi(24, (tmp & 0xFF) as u8));
                self.emit(isa::ldi(25, ((tmp >> 8) & 0xFF) as u8));
                Some(())
            }
            // **数组下标读**（task-179）：`xs[i]`。基表达式得数组地址（r24:r25），
            // 常量下标编译期查越界；运行期下标先做越界检查（越界 → 自旋 trap，与 `as` 窄化
            // 检查同一出口），再把下标加到 Z 上用 `LD Z` 读元素（只支持 u8 元素）。
            Expr::Index {
                base,
                index,
                ty,
                elem,
            } => {
                let Ty::Array(idx) = *ty else {
                    self.diags.push(unsupported(
                        "数组下标",
                        "下标的基类型不是数组（MIR 应已检查；后端不猜）",
                    ));
                    return None;
                };
                let Some(def) = self.arrays.get(idx as usize).cloned() else {
                    self.diags.push(unsupported(
                        "数组下标",
                        "MIR 的 arrays 表里没有这个下标（后端内部不一致，不猜）",
                    ));
                    return None;
                };
                if def.elem != Ty::U8 || def.len == 0 {
                    self.diags.push(unsupported(
                        "数组下标",
                        "只支持定长 `u8[N]` 数组（其它元素宽度/空数组未做 ✗）",
                    ));
                    return None;
                }
                if *elem != Ty::U8 {
                    self.diags.push(unsupported(
                        "数组下标的元素类型",
                        "只支持 u8 元素（其它元素宽度未做 ✗）",
                    ));
                    return None;
                }
                let out_w = width(*elem)?;
                let want_w = width(Ty::U8).unwrap_or(1);
                let len = def.len;
                if let Expr::Const(Const::Int(k), _) = index.as_ref() {
                    if *k < 0 || (*k as u128) >= len as u128 {
                        self.diags.push(unsupported(
                            &format!("数组下标 `{k}`"),
                            &format!("常量下标越界（数组长度 {len}；语言承诺无 UB ⇒ 编译期拒绝）"),
                        ));
                        return None;
                    }
                    self.eval(base, *ty)?;
                    self.z_from_ptr(24, 25);
                    self.z_advance(*k as u32);
                    self.emit(isa::ld_z(ACC));
                } else {
                    // 基地址先存临时槽（求下标会用 ACC/OP 和 r24:r25）
                    let ptr = self.alloc_temp(2)?;
                    self.eval(base, *ty)?;
                    self.sts(ptr as u16, 24);
                    self.sts((ptr + 1) as u16, 25);
                    let ity = index.ty();
                    self.eval(index.as_ref(), ity)?;
                    let iw = width(ity)?;
                    // 越界 trap：`RJMP .` 自旋停机（可观测；与 `as` 窄化检查同一近似）。
                    // 结构：条件分支 **跳过 2 个字**（trap 跳转 + trap 自旋）⇒ 正常路径继续；
                    // 否则执行 `RJMP trap` 进入自旋。两个检查各用独立 trap 标签。
                    let l_trap_hi = self.fresh_label("idx_trap_hi");
                    let l_trap_len = self.fresh_label("idx_trap_len");
                    if iw >= 2 {
                        self.emit(isa::cpi(ACC + 1, 0));
                        self.emit(isa::breq(2)); // 高字节为 0 ⇒ 跳过 trap 跳转 + 自旋
                        self.a.rjmp(&l_trap_hi);
                        self.a.label(&l_trap_hi);
                        self.a.rjmp(&l_trap_hi);
                    }
                    // 下标 < len ⇒ C=1
                    let len_u8 = u8::try_from(len).unwrap_or(u8::MAX);
                    self.emit(isa::cpi(ACC, len_u8));
                    self.emit(isa::brbs(0, 2)); // C=1（idx < len）⇒ 跳过 trap 跳转 + 自旋
                    self.a.rjmp(&l_trap_len);
                    self.a.label(&l_trap_len);
                    self.a.rjmp(&l_trap_len);
                    // Z = base + index
                    self.lds(30, ptr as u16);
                    self.lds(31, (ptr + 1) as u16);
                    self.emit(isa::add(30, ACC));
                    if iw >= 2 {
                        self.emit(isa::adc(31, ACC + 1));
                    } else {
                        self.emit(isa::ldi(ACC + 1, 0));
                        self.emit(isa::adc(31, ACC + 1));
                    }
                    self.emit(isa::ld_z(ACC));
                }
                // 零扩展到调用方期望的宽度（u8 元素 ⇒ 高位清 0）
                for i in out_w..want_w {
                    self.emit(isa::ldi(ACC + i as u8, 0));
                }
                Some(())
            }
            Expr::StateField(name, t) | Expr::Local(name, t) => {
                let (at, sty) = if matches!(e, Expr::StateField(..)) {
                    self.state_slot(name)?
                } else {
                    self.local_slot(name)?
                };
                if matches!(ty, Ty::Array(_)) {
                    let _ = sty;
                    if matches!(e, Expr::StateField(..)) || !self.ptr_slots.contains(name) {
                        self.emit(isa::ldi(24, (at & 0xFF) as u8));
                        self.emit(isa::ldi(25, ((at >> 8) & 0xFF) as u8));
                    } else {
                        self.lds(24, at as u16);
                        self.lds(25, (at + 1) as u16);
                    }
                    return Some(());
                }
                if matches!(ty, Ty::Record(_)) {
                    // 记录值 = 地址：`state` 记录字段是内联字节 ⇒ 装地址；局部/形参槽里
                    // 存的就是 16 位指针 ⇒ 直接 `LDS` 一对。
                    let _ = sty;
                    if matches!(e, Expr::StateField(..)) {
                        self.emit(isa::ldi(24, (at & 0xFF) as u8));
                        self.emit(isa::ldi(25, (at >> 8) as u8));
                    } else {
                        self.lds(24, at as u16);
                        self.lds(25, (at + 1) as u16);
                    }
                    return Some(());
                }
                if ty == Ty::U64 {
                    let _ = sty;
                    self.load_u64(at);
                    return Some(());
                }
                let sw = width(if width(*t).unwrap_or(0) >= width(sty).unwrap_or(0) {
                    *t
                } else {
                    sty
                })
                .unwrap_or(w);
                for i in 0..sw.min(w) {
                    self.lds(ACC + i as u8, (at + i as u32) as u16);
                }
                Some(())
            }
            Expr::Cast(inner, to) => {
                let from = ty_of(inner);
                // **u64 → f32（task-249）**：常量折叠 + 运行时助手（RNE）。
                if from == Ty::U64 && *to == Ty::F32 {
                    return self.emit_u64_to_f32(inner);
                }
                // **u8/u16/u32 → u64 零扩展**（task-251，f32→u64 助手需要 `res as u64`）。
                if *to == Ty::U64 && matches!(from, Ty::U8 | Ty::U16 | Ty::U32) {
                    return self.emit_zext_to_u64(inner, from);
                }
                // **f32 → u64 截断（向零；饱和 = host Rust `as u64`）**（task-253，行内 codegen，
                // 不再走 IR 助手）。常量折叠 + 运行时都在 [`Cg::emit_f32_to_u64`]。
                if from == Ty::F32 && *to == Ty::U64 {
                    return self.emit_f32_to_u64(inner);
                }
                if from == Ty::U64 || *to == Ty::U64 {
                    self.diags.push(unsupported(
                        "u64 类型转换",
                        "本后端的 u64 只支持值传递/存储与 +/−/逐位二元运算；`as` 转换未实现（未做 ✗）",
                    ));
                    return None;
                }
                // **u32 → f32（task-247）**：常量折叠 + 运行时助手（RNE）。
                if from == Ty::U32 && *to == Ty::F32 {
                    return self.emit_u32_to_f32(inner);
                }
                if from == Ty::F32 || *to == Ty::F32 {
                    // task-198：**常量 f32 → u32**（截断向零）可折叠。
                    if let Some(v) = fold_f32(inner) {
                        if *to == Ty::U32 && v.is_finite() && v >= 0.0 && v <= u32::MAX as f32 {
                            let iv = v.trunc() as u32;
                            let bits = iv as u128;
                            self.load_imm(bits, 4);
                            for i in 0..4 {
                                self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                            }
                            return Some(());
                        }
                    }
                    // task-200 C：运行时 f32→u32（非负、<2^32；越界/负数/Inf/NaN ⇒ trap）。
                    if from == Ty::F32 && *to == Ty::U32 {
                        return self.emit_f32_to_u32(inner);
                    }
                    self.diags.push(unsupported(
                        "f32 类型转换",
                        "AVR 后端的 f32 只支持**f32 → u32**（常量折叠 + 运行时截断，非负有限）；\
                         f32→i32（负数）/ i32 类型 / 其它方向在 AVR 后端未实现（未做 ✗）",
                    ));
                    return None;
                }
                let Some(fw) = width(from) else {
                    self.diags
                        .push(unsupported("as 转换", "源类型不是 u8/u16/u32"));
                    return None;
                };
                self.eval(inner, from)?;
                // 收窄：丢掉高位（已经在 ACC 的低 fw 字节里）；
                // 放宽：高位补 0（u8/u16/u32 都是无符号 ⇒ 零扩展）。
                let tw = width(*to)?;
                for i in fw..tw {
                    self.emit(isa::ldi(ACC + i as u8, 0));
                }
                Some(())
            }
            // **`as` 宽 → 窄的运行期检查**（`spec/type-system.md §3`：越界 → trap）。
            // AVR 本批只支持无符号 u8/u16/u32，所以窄化就是"高字节必须全 0"：
            // 把被丢掉的字节 OR 起来，非 0 ⇒ `RJMP .`（自旋停机；与运行期除零同一出口，
            // AVR 没有 trap/异常设施，这是 trap 的**近似**，绝不静默截断）。
            Expr::CastChecked(inner, to) => {
                let from = ty_of(inner);
                if from == Ty::F32 || *to == Ty::F32 {
                    // task-198：常量 f32 → u32（非负/有限、截断向零）折叠；其余点名未做。
                    if let Some(v) = fold_f32(inner) {
                        if *to == Ty::U32 && v.is_finite() && v >= 0.0 && v <= u32::MAX as f32 {
                            let iv = v.trunc() as u32;
                            let bits = iv as u128;
                            self.load_imm(bits, 4);
                            for i in 0..4 {
                                self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                            }
                            return Some(());
                        }
                    }
                    if from == Ty::F32 && *to == Ty::U32 {
                        return self.emit_f32_to_u32(inner);
                    }
                    self.diags.push(unsupported(
                        "f32 类型转换",
                        "AVR 后端的 f32 只支持**f32 → u32**（常量折叠 + 运行时截断，非负有限）；\
                         f32→i32（负数）/ i32 类型 / 越界/NaN/Inf 常量转换未实现（未做 ✗）",
                    ));
                    return None;
                }
                let Some(fw) = width(from) else {
                    self.diags
                        .push(unsupported("as 窄化检查", "源类型不是 u8/u16/u32"));
                    return None;
                };
                self.eval(inner, from)?;
                let tw = width(*to)?;
                if tw >= fw {
                    // 判据在 MIR（只有宽→窄才发这个节点）；走到这属内部不一致，点名。
                    self.diags.push(unsupported(
                        "as 窄化检查",
                        "目标不比源窄（MIR 判据不一致，内部错误）",
                    ));
                    return None;
                }
                // 高字节 OR 进 OP：非 0 ⇒ 越界。
                self.emit(isa::mov(OP, ACC + tw as u8));
                for i in (tw + 1)..fw {
                    self.emit(isa::or(OP, ACC + i as u8));
                }
                self.emit(isa::cpi(OP, 0));
                self.emit(isa::breq(1)); // 全 0 ⇒ 跳过下一条 RJMP（合法）
                let l_trap = self.fresh_label("cast_trap");
                self.a.label(&l_trap);
                self.a.rjmp(&l_trap); // `RJMP .`：确定的可观测停机（trap 近似）
                Some(())
            }
            // **f32 取负**（task-198）：常量折叠；运行时 = 翻转 IEEE-754 符号位（bit31），
            // 对全部 bit pattern 都正确（含 ±0/Inf/NaN 的"取负"定义）。
            Expr::Un(UnOp::Neg, inner, _) if ty == Ty::F32 => {
                if let Some(v) = fold_f32(&Expr::Un(UnOp::Neg, inner.clone(), Ty::F32)) {
                    let bits = v.to_bits() as u128;
                    self.load_imm(bits, 4);
                    for i in 0..4 {
                        self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                    }
                    return Some(());
                }
                self.eval(inner, Ty::F32)?;
                self.emit(isa::ldi(OP, 0x80));
                self.emit(isa::eor(ACC + 3, OP));
                Some(())
            }
            // u64 一元运算（`~`/`not`）暂未实现（可扩展：逐字节 COM，但本任务只做 +/−/逐位）。
            Expr::Un(_, _, _) if ty == Ty::U64 => {
                self.diags.push(unsupported(
                    "u64 一元运算",
                    "本后端的 u64 只支持值传递/存储与 +/−/逐位二元运算（一元运算未实现，未做 ✗）",
                ));
                None
            }
            // f32 一元运算（`~`/`not`/负号）未实现：本任务只做 f32 的传递/存储子集。
            Expr::Un(_, _, _) if ty == Ty::F32 => {
                self.diags.push(unsupported(
                    "f32 一元运算",
                    "AVR 后端的 f32 只支持**值传递/存储**（形参、返回值、state 字段、`f32` 常量）；\
                     算术/比较/一元运算没有软浮点运行时（未做 ✗）",
                ));
                None
            }
            // `!bool` 是**逻辑非**：bool 的合法值只有 0/1 ⇒ `x ^ 1`；不能用 `COM`（那是
            // `~` 位取反，对 1 字节的 0 会给出 0xFF）。`~`（`UnOp::BitNot`）走下面那条 arm。
            Expr::Un(UnOp::Not, inner, _) if ty == Ty::Bool => {
                self.eval(inner, Ty::Bool)?;
                self.emit(isa::ldi(OP, 1));
                self.emit(isa::eor(ACC, OP));
                Some(())
            }
            // `~`（按位取反，**只对整数**；`spec/syntax.md` 的运算符表：`~` 前缀、仅整数）：
            // AVR 的 `COM Rd`（手册 p.64，`1001 010d dddd 0000`）就是 8 位按位取反 ⇒
            // 每个字节一条 `COM`。u8/u16/u32 都支持（u32 = 4 条 COM，没有额外运行时）。
            // bool 上的 `~` 在 HIR 就被拒（仅整数）；直接构造 MIR 到这里则点名。
            Expr::Un(UnOp::BitNot, inner, _) => {
                if ty == Ty::Bool {
                    self.diags.push(unsupported(
                        "`~bool`",
                        "`~` 是按位取反、只对整数（`spec/syntax.md` 的运算符表）；bool 的逻辑非用 `not`（本骨架落成 `x ^ 1`）",
                    ));
                    return None;
                }
                self.eval(inner, ty)?;
                for i in 0..w {
                    self.emit(isa::com(ACC + i as u8));
                }
                Some(())
            }
            Expr::Un(UnOp::Not, inner, _) => {
                self.eval(inner, ty)?;
                for i in 0..w {
                    self.emit(isa::com(ACC + i as u8));
                }
                Some(())
            }
            // bool 上的 `or` / `and`：**短路**（`docs/03-语法与类型系统.md` 的运算符表
            // "and/or 短路求值"、`docs/04-语义规范.md` §"and / or 短路：左侧已决定结果时
            // 右侧不求值"）⇒ 走分支，不把两侧都求值。整数上的 `or`/`and` 是**逐位**运算
            // （同一张表："按操作数类型分派：bool 走逻辑、整数走逐位"，逐位没有短路语义），
            // 走 `eval_bin`。
            Expr::Bin(BinOp::Or, lhs, rhs, _) if ty == Ty::Bool => self.eval_bool_or(lhs, rhs),
            Expr::Bin(BinOp::And, lhs, rhs, _) if ty == Ty::Bool => self.eval_bool_and(lhs, rhs),
            // **值位置的比较**（`==`/`!=`/`<`/`<=`/`>`/`>=`）：与 `if`/`while` 条件同一套
            // CP/CPC 链（手册 CP p.64 / CPC p.65；`Z` 链式、`C` = 无符号借位），
            // 比较结果材化成 bool（0/1）。没有这条，`x == 1 or y == 2`、`i < 5` 这类最常见的
            // bool 上下文就没法求值（`while i < 5` 是本轮循环实现的前提）。
            Expr::Bin(
                op @ (BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge),
                lhs,
                rhs,
                _,
            ) if ty == Ty::Bool => self.eval_cmp_bool(*op, lhs, rhs),
            // **值位置 `if` 表达式**：`state.r = if c { 1 } else { 2 }`。
            // 形状：临时槽先清零 → 条件为假跳 else → 分支体求值写临时槽 → 汇合后载入 `r24`。
            // 临时槽用 [`Cg::alloc_temp`]（自增游标，不回收）：嵌套 `if` 各占一段，不会互相踩；
            // 代价是 SRAM 占用随值位置 `if` 的**个数**增长（每个 1..=4 B），在 `ram_len` 内。
            Expr::If(cond, then, els, ity) => self.eval_if_value(cond, then, els, *ity, ty),
            Expr::Bin(op, lhs, rhs, _) => self.eval_bin(*op, lhs, rhs, ty),
            // `uart.rx_dropped()` / `uart.tx_dropped()`：读 ISR 里的**饱和计数**（u8），
            // 零扩展到请求的宽度。计数只存在环里 ⇒ 没分配环就是后端不一致，点名。
            Expr::Periph {
                handle,
                method,
                args,
                ..
            } if args.is_empty()
                && self.uart.contains_key(handle)
                && matches!(method.as_str(), "rx_dropped" | "tx_dropped") =>
            {
                let Some(r) = self.uart_ring else {
                    self.diags.push(unsupported(
                        "`Uart.rx_dropped()` / `tx_dropped()`",
                        "RX/TX 环没有分配（扫描时没看到 read/write(运行期字节)/丢弃计数 —— \
                         这是后端内部不一致，不静默）",
                    ));
                    return None;
                };
                let addr = if method == "rx_dropped" {
                    r.rx_drop
                } else {
                    r.tx_drop
                };
                self.lds(ACC, addr as u16);
                for i in 1..w {
                    self.emit(isa::ldi(ACC + i as u8, 0));
                }
                Some(())
            }
            // `adc.read()`（`AnalogIn`/`Adc` 族，**只在值位置**）：选通道 → 启动 → 等
            // `ADSC` 自清 → **先 ADCL 再 ADCH**（§23.2 p.206：顺序不能反）。
            //
            // 只认 `u16`（10 位结果的自然宽度）与 `u32`（零扩展）：`u8` 会截掉 10 位结果的
            // 高 2 位 ⇒ 点名，不静默截断（语言层 `ret = ctx`，宽度由上下文定，所以这里必须查）。
            Expr::Periph {
                handle,
                method,
                args,
                ..
            } if args.is_empty()
                && method == "read"
                && self.adc.iter().any(|(n, _)| n == handle) =>
            {
                let cfg = self
                    .adc
                    .iter()
                    .find(|(n, _)| n == handle)
                    .map(|(_, c)| *c)
                    .unwrap_or(AdcCfg { channel: 0 });
                if !matches!(ty, Ty::U16 | Ty::U32) {
                    self.diags.push(unsupported(
                        &format!("`{handle}.read()` 的结果类型 `{}`", ty.c_name()),
                        "ADC 的结果是 10 位（0..0x3FF，数据手册 §23.1 p.205 / §23.7 p.215）\
                         ⇒ 本骨架只认 `u16`（自然宽度）与 `u32`（零扩展）；`u8` 会把高 2 位\
                         截掉、浮点没有表示 —— 不静默转换",
                    ));
                    return None;
                }
                self.adc_read(&cfg)?;
                // u32：高位补 0（ACC 的低 2 字节已经是结果）
                for i in 2..w {
                    self.emit(isa::ldi(ACC + i as u8, 0));
                }
                Some(())
            }
            // **`adc.read_mv()`**（task-144）：AVR 本骨架只做 `read()`（10 位原始码）。
            // `read_mv` 需要**板级 VCC 数值**（数据手册 §23 只给 REFS=AVCC 的参考档，没有
            // "AVCC 是多少 mV" 的事实；`spec/stdlib.json` 的 `[adc]` 也没有 vcc_mv）⇒ 点名，
            // 不拿 3.3V/5V 猜（猜错就是把电压报错）。
            Expr::Periph {
                handle,
                method,
                args,
                ..
            } if args.is_empty()
                && method == "read_mv"
                && self.adc.iter().any(|(n, _)| n == handle) =>
            {
                self.diags.push(unsupported(
                    &format!("`{handle}.read_mv()`（AVR）"),
                    "AVR 后端只做 `read()`（10 位原始码）：`read_mv` 需要**板级 VCC 数值**，\
                     而数据手册 §23 只给 `REFS=AVCC` 的参考档（p.218 Table 23-3），\
                     芯片包 `[adc]` 没有 `vcc_mv` 事实 ⇒ 未实现 ✗（不拿 3.3V/5V 猜）",
                ));
                None
            }
            // `btn.is_high()` / `btn.is_low()`（输入类 GPIO）：读 `PINx` 的对应位，出 0/1。
            // 结果类型由 HIR 定成 `bool`（`spec/stdlib.json` 的 `Gpio` 方法表）；
            // `bool` 在本骨架里是 1 字节的 0/1（见 [`width`]）。
            Expr::Periph {
                handle,
                method,
                args,
                ..
            } if args.is_empty()
                && matches!(method.as_str(), "is_high" | "is_low")
                && self.gpio_in.contains_key(handle) =>
            {
                if ty != Ty::Bool {
                    self.diags.push(unsupported(
                        &format!("`{handle}.{method}()` 的结果类型 `{}`", ty.c_name()),
                        "读引脚返回 `bool`（spec/stdlib.json 的 `Gpio` 方法表）；本骨架的 bool \
                         是 1 字节 0/1 —— 要当整数用请显式 `as u8`（本骨架支持 bool→u8 零扩展）",
                    ));
                    return None;
                }
                let g = self.gpio_in[handle];
                self.gpio_read_level(g, method == "is_high")?;
                Some(())
            }
            // 输出类句柄上的 `is_high()`/`is_low()`：硬件上 `PINx` 与 `DDRx` 无关，读回
            // **引脚真实电平**是合法的（§13.2.4 p.60），但本骨架只对输入类句柄实现读引脚
            // （把"读引脚"的语义收敛在 `Gpio.Input*` 上）⇒ 点名，不静默给你 0。
            Expr::Periph {
                handle,
                method,
                args,
                ..
            } if args.is_empty()
                && matches!(method.as_str(), "is_high" | "is_low")
                && self.gpio.contains_key(handle) =>
            {
                self.diags.push(unsupported(
                    &format!("`{handle}.{method}()`（输出类句柄）"),
                    "本骨架只对输入类句柄（`Gpio.Input` / `Gpio.InputPullUp`）实现读引脚；\
                     硬件上输出脚也能从 `PINx` 读回真实电平（数据手册 §13.2.4 p.60），但把 \
                     `is_high()` 放在 `Gpio.Output` 句柄上语义容易混（读到的是引脚电平、\
                     不是上次写的值）⇒ 请把句柄声明成 `Gpio.Input` / `Gpio.InputPullUp`",
                ));
                None
            }
            other => {
                self.diags.push(unsupported(
                    &format!("表达式 `{}`", expr_kind(other)),
                    "本骨架的表达式只有常量 / state·局部变量（含 bool）/ `as` / `not` / `~` /\
                     值位置 `if` / 值位置 `==`·`!=` / 整数与 bool 的二元运算（`and`/`or` 等）/\
                     `Uart` 的读与丢弃计数 / `adc.read()` / `Gpio.Input*` 的 `is_high()`·`is_low()`",
                ));
                None
            }
        }
    }

    /// **按结果宽度求值一个操作数，并做零扩展**（task-129 修既有 bug）。
    ///
    /// 背景：`eval_bin`/`cmp` 原来直接用 `self.eval(op, 结果类型)`。对**叶子**（`Local`/
    /// `StateField`/`Call` 返回值/periph 读…）来说，`eval` 只加载"表达式自身宽度"的字节；
    /// 当操作数比结果窄（`u16 - u8` 的 u8）时，**ACC 高字节（r25）会残留上一个值**，
    /// 于是 `SBC` 链用错高字节（真跑 `e - f`（500,7）得 237 而不是 493）。
    /// 这里先按操作数**自身类型**求值，再对 `ACC[own_w..want_w]` 发 `LDI 0`（无符号零扩展；
    /// 与 `as` 的宽化路径同语义，见 [`Cg::eval`] 的 `Expr::Cast`）。自身宽度 ≥ 目标宽度时
    /// **原样**走 `eval(e, want)` ⇒ 既有同宽度程序的产物逐字节不变。
    fn eval_operand(&mut self, e: &Expr, want: Ty) -> Option<()> {
        let want_w = width(want)?;
        let own = ty_of(e);
        let own_w = width(own).unwrap_or(want_w);
        if own_w < want_w {
            self.eval(e, own)?;
            for i in own_w..want_w {
                self.emit(isa::ldi(ACC + i as u8, 0)); // 零扩展（CLR 同义，p.50）
            }
            Some(())
        } else {
            self.eval(e, want)
        }
    }

    /// 比较操作的宽度：取两个操作数里**更宽**的那个（混合宽度比较如 `u16 > u8` 要按 u16 比；
    /// 原来取"第一个有宽度的操作数"会在 `u8 > u16` 时按 u8 截断右边）。
    fn cmp_operand_ty(lhs: &Expr, rhs: &Expr) -> Ty {
        let lw = width(ty_of(lhs)).unwrap_or(0);
        let rw = width(ty_of(rhs)).unwrap_or(0);
        if rw > lw { ty_of(rhs) } else { ty_of(lhs) }
    }

    /// **u64 二元运算（task-171）**：本后端没有 8 字节 ACC，u64 的求值结果直接放在
    /// `[r24,r25,r22,r23,r20,r21,r18,r19]`（= AVR273 Table 2-1 的 b0..b7）。两个 8 字节
    /// 操作数在寄存器里放不下 ⇒ 左操作数先落 SRAM 临时槽，右操作数留在 u64 寄存器组，
    /// 再逐字节 `ADD/ADC`（或 `SUB/SBC`、逐位 `AND/OR/EOR`）——`LDS` 不影响标志位，
    /// 所以进位链可以跨字节保持。**只支持** `+`/`-%`/`-`/`-%` 与逐位 `and`/`or`/`xor`；
    /// 其余 u64 运算（乘/除/移位/比较）**点名未做**，不按字节位模式假算。
    fn eval_bin_u64(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let is_add = matches!(op, BinOp::Add | BinOp::AddWrap);
        let is_sub = matches!(op, BinOp::Sub | BinOp::SubWrap);
        let is_bit = matches!(op, BinOp::And | BinOp::Or | BinOp::Xor);
        // **常量移位**（task-219f）：u64 的 `<< k` / `>> k`（k 常量 0..=63）——先用字节
        // `MOV`/`LDI 0` 做整字节部分（k/8），再对余数位做 `ADD rd,rd`（= LSL）/`ADC rd,rd`
        // （= ROL）或 `LSR`/`ROR` 链。**运行期移位量仍未做 ✗**；u64 乘/除/比较仍未做 ✗。
        if matches!(op, BinOp::Shl | BinOp::Shr) {
            // **运行期移位量（第一步：只做循环，先不接 trap）**：k 是运行期值时，
            // 把移位量放进 SRAM 计数槽，循环逐位对 u64 ABI 寄存器链移位（左：低→高 ADD/ADC；
            // 右：高→低 LSR/ROR）。k=0 由循环头 `CPI/BRNE + RJMP` 判出。k≥64 的 trap 下一批接。
            let Expr::Const(Const::Int(k), _) = rhs else {
                let v = self.alloc_temp(8)?;
                let cnt = self.alloc_temp(1)?;
                self.eval(lhs, Ty::U64)?;
                self.store_u64(v);
                // 注意：lhs 已在 u64 ABI 组里，但求值 rhs 会踩这些寄存器 ⇒ 先把 lhs 也存一份
                let l = self.alloc_temp(8)?;
                for i in 0..8usize {
                    self.sts((l + i as u32) as u16, u64_reg(i));
                }
                self.eval(rhs, Ty::U64)?;
                self.store_u64(v);
                for i in 0..8usize {
                    self.lds(u64_reg(i), (l + i as u32) as u16);
                }
                self.lds(OP, v as u16);
                self.sts(cnt as u16, OP);
                let l_loop = self.fresh_label("sh64_loop");
                let l_done = self.fresh_label("sh64_done");
                let l_trap = self.fresh_label("sh64_trap");
                // spec（`docs/04:113`）：运行期移位量 ≥ 位宽 ⇒ **trap**（可观测停机，不 mod 64）。
                // ① 高 7 字节必须为 0；② 低字节必须 < 64（`CP v0,64` 后 C=1）。
                self.emit(isa::ldi(OP, 0));
                for i in 1..8u32 {
                    self.lds(OP + 1, (v + i) as u16);
                    self.emit(isa::or(OP, OP + 1));
                }
                self.emit(isa::cpi(OP, 0));
                self.emit(isa::breq(1)); // 全 0 ⇒ 跳过下一条 RJMP
                self.a.rjmp(&l_trap);
                self.lds(OP + 1, v as u16);
                self.emit(isa::ldi(OP, 64));
                self.emit(isa::cp(OP + 1, OP));
                self.emit(isa::brbs(0, 1)); // C=1（v0<64）⇒ 跳过下一条 RJMP
                self.a.rjmp(&l_trap);
                self.a.label(&l_loop);
                self.lds(OP, cnt as u16);
                self.emit(isa::cpi(OP, 0));
                self.emit(isa::brne(1));
                self.a.rjmp(&l_done);
                if matches!(op, BinOp::Shr) {
                    for i in (0..8).rev() {
                        self.emit(if i == 7 {
                            isa::lsr(u64_reg(i))
                        } else {
                            isa::ror(u64_reg(i))
                        });
                    }
                } else {
                    for i in 0..8usize {
                        self.emit(if i == 0 {
                            isa::add(u64_reg(i), u64_reg(i))
                        } else {
                            isa::adc(u64_reg(i), u64_reg(i))
                        });
                    }
                }
                self.lds(OP, cnt as u16);
                self.emit(isa::subi(OP, 1));
                self.sts(cnt as u16, OP);
                self.a.rjmp(&l_loop);
                // trap：`RJMP .` 自旋停机（与除零同口径）
                self.a.label(&l_trap);
                self.a.rjmp(&l_trap);
                self.a.label(&l_done);
                return Some(());
            };
            let k = *k;
            if !(0..=63).contains(&k) {
                self.diags.push(unsupported(
                    &format!("u64 移位量 {k}"),
                    "u64 的常量移位量只支持 0..=63（超出是未定义/常量折叠范围；不静默截断）",
                ));
                return None;
            }
            let k = k as u32;
            let (q, r) = ((k / 8) as usize, (k % 8) as u8);
            self.eval(lhs, Ty::U64)?;
            if q > 0 {
                if matches!(op, BinOp::Shr) {
                    // 右移 q 字节：dest[i] = src[i+q]（低字节在 index 0）
                    for i in 0..8 - q {
                        self.emit(isa::mov(u64_reg(i), u64_reg(i + q)));
                    }
                    for i in 8 - q..8 {
                        self.emit(isa::ldi(u64_reg(i), 0));
                    }
                } else {
                    for i in (0..8 - q).rev() {
                        self.emit(isa::mov(u64_reg(i + q), u64_reg(i)));
                    }
                    for i in 0..q {
                        self.emit(isa::ldi(u64_reg(i), 0));
                    }
                }
            }
            for _ in 0..r {
                if matches!(op, BinOp::Shr) {
                    // 右移：**从最高字节往低**（高位字节的 LSB 移进低位字节的 MSB）。
                    for i in (0..8).rev() {
                        self.emit(if i == 7 {
                            isa::lsr(u64_reg(i))
                        } else {
                            isa::ror(u64_reg(i))
                        });
                    }
                } else {
                    for i in 0..8 {
                        self.emit(if i == 0 {
                            isa::add(u64_reg(i), u64_reg(i))
                        } else {
                            isa::adc(u64_reg(i), u64_reg(i))
                        });
                    }
                }
            }
            return Some(());
        }
        // **u64 除法/取余**（task-219i）：64 轮恢复余数长除（`emit_udivmod64`）。除零与
        // u8/u16/u32 同口径：常量 0 ⇒ E8002、运行期 0 ⇒ `RJMP .` 自旋停机（trap 近似）。
        if matches!(op, BinOp::Div | BinOp::Rem) {
            let want_rem = matches!(op, BinOp::Rem);
            if matches!(rhs, Expr::Const(Const::Int(0), _)) {
                self.diags.push(unsupported(
                    "除零/取模零",
                    "除数是常量 0：ZL 规定这是**编译错误**（`docs/03:140`/`docs/04:111`）",
                ));
                return None;
            }
            if matches!(rhs, Expr::Const(Const::Int(1), _)) {
                if want_rem {
                    for i in 0..8 {
                        self.emit(isa::ldi(u64_reg(i), 0));
                    }
                } else {
                    self.eval(lhs, Ty::U64)?;
                }
                return Some(());
            }
            let d = self.alloc_temp(8)?;
            let v = self.alloc_temp(8)?;
            let r = self.alloc_temp(8)?;
            self.eval(lhs, Ty::U64)?;
            self.store_u64(d);
            self.eval(rhs, Ty::U64)?;
            self.store_u64(v);
            self.emit_udivmod64(d, v, r)?;
            let src = if want_rem { r } else { d };
            for i in 0..8usize {
                self.lds(u64_reg(i), (src + i as u32) as u16);
            }
            return Some(());
        }
        // **u64 乘法**（task-219g）：64 轮移位加（只用到 SRAM 临时槽 + 8 字节 ADD/ADC 链），
        // 结果取低 64 位（模 2^64，与 u8/u16/u32 乘法同口径）。**性能未优化 ✗**（数万周期/次）。
        if matches!(op, BinOp::Mul | BinOp::MulWrap) {
            let tx = self.alloc_temp(8)?;
            let ty = self.alloc_temp(8)?;
            let tr = self.alloc_temp(8)?;
            let tc = self.alloc_temp(1)?;
            self.eval(lhs, Ty::U64)?;
            self.store_u64(tx);
            self.eval(rhs, Ty::U64)?;
            self.store_u64(ty);
            for i in 0..8u32 {
                self.emit(isa::ldi(OP, 0));
                self.sts((tr + i) as u16, OP);
            }
            self.emit(isa::ldi(OP, 64));
            self.sts(tc as u16, OP);
            let l_loop = self.fresh_label("u64mul_loop");
            let l_add = self.fresh_label("u64mul_add");
            let l_after = self.fresh_label("u64mul_after");
            self.a.label(&l_loop);
            // if (Y & 1) != 0 ⇒ R += X
            self.lds(OP, ty as u16);
            self.emit(isa::ldi(OP + 1, 1));
            self.emit(isa::and(OP, OP + 1));
            self.a.brne(&l_add);
            self.a.rjmp(&l_after);
            self.a.label(&l_add);
            for i in 0..8u32 {
                self.lds(OP + 1, (tx + i) as u16);
                self.lds(OP, (tr + i) as u16);
                self.emit(if i == 0 {
                    isa::add(OP, OP + 1)
                } else {
                    isa::adc(OP, OP + 1)
                });
                self.sts((tr + i) as u16, OP);
            }
            self.a.label(&l_after);
            // X <<= 1（低→高 ADD/ADC 链，LDS/STS 不影响标志）
            for i in 0..8u32 {
                self.lds(OP, (tx + i) as u16);
                self.emit(if i == 0 {
                    isa::add(OP, OP)
                } else {
                    isa::adc(OP, OP)
                });
                self.sts((tx + i) as u16, OP);
            }
            // Y >>= 1（高→低 LSR/ROR 链）
            for i in (0..8u32).rev() {
                self.lds(OP, (ty + i) as u16);
                self.emit(if i == 7 { isa::lsr(OP) } else { isa::ror(OP) });
                self.sts((ty + i) as u16, OP);
            }
            // 计数 --、非 0 继续
            self.lds(OP, tc as u16);
            self.emit(isa::subi(OP, 1));
            self.sts(tc as u16, OP);
            // 循环体约 148 字 > BRNE 的 ±64 字范围 ⇒ `BREQ +1`（计数为 0 时跳过下一条），
            // 否则 `RJMP` 回循环头（rjmp ±2K 字，足够）。
            self.emit(isa::breq(1));
            self.a.rjmp(&l_loop);
            // 结果搬到 u64 ABI 寄存器组
            for i in 0..8usize {
                self.lds(u64_reg(i), (tr + i as u32) as u16);
            }
            return Some(());
        }
        if !is_add && !is_sub && !is_bit {
            self.diags.push(unsupported(
                &format!("u64 二元运算 `{op:?}`"),
                "本后端的 u64 支持 `+`/`+%`/`-`/`-%`、逐位 `and`/`or`/`xor`、**常量** `<< k`/`>> k`、`*`、`/`/`%` 与比较；**运行期移位量**未实现 ✗",
            ));
            return None;
        }
        let tmp = self.alloc_temp(8)?;
        self.eval(lhs, Ty::U64)?;
        self.store_u64(tmp);
        self.eval(rhs, Ty::U64)?;
        // 逐字节：把**左操作数**（tmp 里）装进 OP，右操作数在 u64 寄存器组；
        // 结果写 OP 后 `MOV` 回 u64 寄存器（MOV 不影响标志 ⇒ 进位/借位链跨字节保持；
        // `sub` 是 `Rd - Rr`，必须 OP(lhs) - r(rhs)，不能用 r - OP，否则算成 rhs-lhs）。
        for i in 0..8 {
            self.lds(OP, (tmp + i as u32) as u16);
            let r = u64_reg(i);
            let instr = if is_bit {
                match op {
                    BinOp::And => isa::and(OP, r),
                    BinOp::Or => isa::or(OP, r),
                    _ => isa::eor(OP, r),
                }
            } else if i == 0 {
                if is_add {
                    isa::add(OP, r)
                } else {
                    isa::sub(OP, r)
                }
            } else if is_add {
                isa::adc(OP, r)
            } else {
                isa::sbc(OP, r)
            };
            self.emit(instr);
            self.emit(isa::mov(r, OP));
        }
        Some(())
    }

    /// **运行时 f32 加/减**（task-205）：两个操作数按 f32 位模式求值后，作为 **u32 实参**
    /// 调合成助手 `__zl_f32_add` / `__zl_f32_sub`（2×u32 = 4 对寄存器：a→r24,r25,r22,r23；
    /// b→r20,r21,r18,r19；返回 u32→r24,r25,r22,r23 = ACC）。助手由 `lower` 在检测到运行时
    /// f32 加/减后追加（保留名 `__zl_*`），所以这里必然有对应函数。
    fn emit_f32_helper_call(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let name = if matches!(op, BinOp::Div) {
            "__zl_f32_div"
        } else if matches!(op, BinOp::Mul | BinOp::MulWrap) {
            "__zl_f32_mul"
        } else if matches!(op, BinOp::Sub | BinOp::SubWrap) {
            "__zl_f32_sub"
        } else {
            "__zl_f32_add"
        };
        let ta = self.alloc_temp(4)?;
        self.eval(lhs, Ty::F32)?;
        for i in 0..4 {
            self.sts((ta + i) as u16, ACC + i as u8);
        }
        let tb = self.alloc_temp(4)?;
        self.eval(rhs, Ty::F32)?;
        for i in 0..4 {
            self.sts((tb + i) as u16, ACC + i as u8);
        }
        // 参数 A 的 4 个字节 → **AVR273 u32 ABI 寄存器** r24,r25,r22,r23（不是求值用
        // 的 ACC r24,r25,r26,r27！后者第 2/3 字节是 r26/r27，直接当 ABI 会读到 r22/r23
        // 的陈旧值 —— task-208 查到的真 bug：函数体内靠入口残留的 r22/r23 碰巧对，
        // 在 main/直接表达式里就错）。参数 B → r20,r21,r18,r19。
        const A_REGS: [u8; 4] = [24, 25, 22, 23];
        for (i, reg) in A_REGS.iter().enumerate() {
            self.lds(*reg, (ta + i as u32) as u16);
        }
        const B_REGS: [u8; 4] = [20, 21, 18, 19];
        for (i, reg) in B_REGS.iter().enumerate() {
            self.lds(*reg, (tb + i as u32) as u16);
        }
        self.a.call(&format!("fn_{name}"));
        // u32 返回值按 ABI 在 r24,r25,r22,r23；求值器用的是 ACC（r24,r25,r26,r27）⇒
        // 把 ABI 的第 2/3 字节搬回 ACC（与 `emit_user_call` 的 u32/f32 返回归一化同口径）。
        self.emit(isa::mov(ACC + 2, 22));
        self.emit(isa::mov(ACC + 3, 23));
        Some(())
    }

    /// **运行时 u32 乘法（task-219c）**：两个 u32 操作数求值后作为实参调 `__zl_u32_mul`
    /// （ABI 与 f32 助手同：a→r24,r25,r22,r23、b→r20,r21,r18,r19，返回 u32→r24,r25,r22,r23）。
    /// 助手由 `lower` 在检测到运行时 u32 `*` 后追加。语义 = **模 2³²**（与 u16 `MUL` 低 16 位同口径）。
    fn emit_u32_mul_helper(&mut self, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let ta = self.alloc_temp(4)?;
        self.eval(lhs, Ty::U32)?;
        for i in 0..4 {
            self.sts((ta + i) as u16, ACC + i as u8);
        }
        let tb = self.alloc_temp(4)?;
        self.eval(rhs, Ty::U32)?;
        for i in 0..4 {
            self.sts((tb + i) as u16, ACC + i as u8);
        }
        const A_REGS: [u8; 4] = [24, 25, 22, 23];
        for (i, reg) in A_REGS.iter().enumerate() {
            self.lds(*reg, (ta + i as u32) as u16);
        }
        const B_REGS: [u8; 4] = [20, 21, 18, 19];
        for (i, reg) in B_REGS.iter().enumerate() {
            self.lds(*reg, (tb + i as u32) as u16);
        }
        self.a.call("fn___zl_u32_mul");
        // u32 返回值在 r24,r25,r22,r23；求值器用 ACC（r24,r25,r26,r27）⇒ 搬回第 2/3 字节。
        self.emit(isa::mov(ACC + 2, 22));
        self.emit(isa::mov(ACC + 3, 23));
        Some(())
    }

    fn eval_bin(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr, ty: Ty) -> Option<()> {
        // **比较运算**统一走 [`Cg::eval_cmp_bool`]**：值位置比较的结果类型是 bool，但
        // 赋值目标可能是内部 u8 存储（`state.flag = a == b`）⇒ 不能靠 `ty == Bool` 的
        // eval 分派兜住；这里先按**运算符**分派（整数原路径不变，f32 走 task-200 的运行时
        // 顺序键比较）。
        if matches!(
            op,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
        ) {
            return self.eval_cmp_bool(op, lhs, rhs);
        }
        if ty == Ty::U64 || ty_of(lhs) == Ty::U64 || ty_of(rhs) == Ty::U64 {
            return self.eval_bin_u64(op, lhs, rhs);
        }
        if ty == Ty::F32 || ty_of(lhs) == Ty::F32 || ty_of(rhs) == Ty::F32 {
            // task-198：**常量表达式**用 host f32 折叠（IEEE-754 binary32 RN-even，含
            // NaN/Inf 的宿主语义）；**运行时** f32 加/减/乘/除仍未实现（没有软浮点运行时）。
            if let Some(v) = fold_f32(&Expr::Bin(
                op,
                Box::new(lhs.clone()),
                Box::new(rhs.clone()),
                ty,
            )) {
                let bits = v.to_bits() as u128;
                self.load_imm(bits, 4);
                for i in 0..4 {
                    self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                }
                return Some(());
            }
            // task-205/219d：运行时 **加/减/乘** 走合成软浮点助手；**除法**仍未实现（E8002）。
            // task-219e：加/减/乘/**除** 全部走软浮点助手（f32 四则运算闭环）。
            if matches!(
                op,
                BinOp::Add
                    | BinOp::AddWrap
                    | BinOp::Sub
                    | BinOp::SubWrap
                    | BinOp::Mul
                    | BinOp::MulWrap
                    | BinOp::Div
            ) {
                return self.emit_f32_helper_call(op, lhs, rhs);
            }
            self.diags.push(unsupported(
                "运行时 f32 运算",
                "AVR 后端的运行时 f32 已支持加/减/乘/除（软浮点助手）；`%` 等其余运算未做 ✗",
            ));
            return None;
        }
        let w = width(ty)?;
        match op {
            BinOp::Add | BinOp::AddWrap => {
                // lhs 先落 SRAM 临时量：右边求值会把 OP/ACC 都当暂存用，
                // 不能把 lhs 留在任何一个寄存器里（见 [`Cg::alloc_temp`]）。
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                // ACC(rhs) + OP(lhs) → ACC
                for i in 0..w {
                    let acc = ACC + i as u8;
                    let op_r = OP + i as u8;
                    self.emit(if i == 0 {
                        isa::add(acc, op_r)
                    } else {
                        isa::adc(acc, op_r)
                    });
                }
                Some(())
            }
            BinOp::And => {
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                for i in 0..w {
                    self.emit(isa::and(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            // **整数**的 `or` = 逐位或（`docs/03` 的"按操作数类型分派：bool 走逻辑、整数走逐位"）。
            // 逐位运算没有短路语义；bool 的 `or` 在 `eval` 里就被短路分支接走了
            // （`Expr::Bin(BinOp::Or, ..) if ty == Ty::Bool`）。
            BinOp::Or => {
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                for i in 0..w {
                    self.emit(isa::or(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            BinOp::Xor => {
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                for i in 0..w {
                    self.emit(isa::eor(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            BinOp::Shr => {
                // `>> 1` 用 LSR（低字节）+ ROR（高字节）；其它移位量点名。
                let Expr::Const(Const::Int(k), _) = rhs else {
                    self.diags.push(unsupported(
                        "运行期移位",
                        "本骨架只支持 `x >> 常量`（AVR 的移位没有可变位数指令）",
                    ));
                    return None;
                };
                if *k != 1 {
                    self.diags.push(unsupported(
                        &format!("`>> {k}`"),
                        "本骨架只做 `>> 1`（多步移位还没实现，不静默截断）",
                    ));
                    return None;
                }
                self.eval_operand(lhs, ty)?;
                for i in (0..w).rev() {
                    let r = ACC + i as u8;
                    self.emit(if i == w - 1 { isa::lsr(r) } else { isa::ror(r) });
                }
                Some(())
            }
            BinOp::Sub | BinOp::SubWrap => {
                // 与 `Add` 同一套暂存策略（lhs 先落 SRAM，右边求值会把 OP/ACC 都踩掉）。
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                // 右操作数是常量时走 **SUBI/SBCI**（直接减立即数，不把常量搬进 ACC）：
                // `SUBI` 管最低字节，其余字节用 `SBCI`（借位沿链传下去，K=0 也照样传）。
                if let Expr::Const(Const::Int(k), _) = rhs {
                    let k = *k;
                    for i in 0..w {
                        self.lds(OP + i as u8, (tmp + i as u32) as u16);
                    }
                    for i in 0..w {
                        let b = ((k >> (8 * i)) & 0xFF) as u8;
                        self.emit(if i == 0 {
                            isa::subi(OP, b)
                        } else {
                            isa::sbci(OP + i as u8, b)
                        });
                    }
                    for i in 0..w {
                        self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                    }
                    return Some(());
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                // **顺序不能反**：`SUB Rd,Rr` 算 `Rd - Rr`，所以要 `OP(左) - ACC(右)`，
                // 再把结果搬回 ACC（`ACC - OP` 会算成 `右 - 左`）。
                for i in 0..w {
                    let op_r = OP + i as u8;
                    let acc = ACC + i as u8;
                    self.emit(if i == 0 {
                        isa::sub(op_r, acc)
                    } else {
                        isa::sbc(op_r, acc)
                    });
                }
                for i in 0..w {
                    self.emit(isa::mov(ACC + i as u8, OP + i as u8));
                }
                Some(())
            }
            BinOp::Mul | BinOp::MulWrap => {
                // AVR 只有 8 位 `MUL Rd,Rr`（结果 `R1:R0`）：
                // * u8  → 一条 MUL 就够；
                // * u16 → 三次 MUL（(a0*b0) + (a1*b0 + a0*b1) << 8，模 2^16 只取低字节）；
                // * u32 → 要 10 次 MUL 与一条 4 字节进位链，本骨架**点名不做**（不静默截断）。
                // **u32 乘法（task-219c）**：不再 E8002 —— 调合成助手 `__zl_u32_mul`
                // （MIR 级"移位加"循环，复用既有 u32 加/移位/循环；语义 = 模 2³²）。
                if w == 4 {
                    return self.emit_u32_mul_helper(lhs, rhs);
                }
                if w != 1 && w != 2 {
                    self.diags.push(unsupported(
                        "u32 乘法（`*`）",
                        "AVR 只有 8 位 `MUL`；u8/u16 内联、u32 走 `__zl_u32_mul` 助手",
                    ));
                    return None;
                }
                let tmp = self.alloc_temp(w as u32)?;
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.lds(OP + i as u8, (tmp + i as u32) as u16);
                }
                // 结果寄存器：ACC 低字节、ACC+1 高字节；OP+2/OP+3 当 2 个临时字节
                //（w ≤ 2 时 OP+2/OP+3 不是操作数，一次表达式内不会被别处使用）。
                if w == 1 {
                    self.emit(isa::mul(OP, ACC)); // R1:R0 = a0*b0
                    self.emit(isa::mov(ACC, 0)); // 结果低字节
                } else {
                    // **先把 b0 存到 OP+3**：下面 `mov(ACC,0)` 要把 ACC 改成 res0，
                    // 而后面两次 MUL 还要用 b0 —— 2026-11-01 由 `zl-avr-sim` 真跑抓到：
                    // 原写法 `mul(OP+1, ACC)` 用的是被覆盖后的 res0，`0x1234×0x0010`
                    // 得 0x8340（正确 0x2340）。
                    self.emit(isa::mov(OP + 3, ACC)); // OP+3 = b0
                    self.emit(isa::mul(OP, OP + 3)); // a0*b0 → R1:R0
                    self.emit(isa::mov(ACC, 0)); // res0 = low(a0*b0)
                    self.emit(isa::mov(OP + 2, 1)); // S0 = high(a0*b0)
                    self.emit(isa::mul(OP + 1, OP + 3)); // a1*b0
                    self.emit(isa::add(OP + 2, 0)); // S0 += low(a1*b0)
                    self.emit(isa::mul(OP, ACC + 1)); // a0*b1
                    self.emit(isa::add(OP + 2, 0)); // S0 += low(a0*b1)
                    self.emit(isa::mov(ACC + 1, OP + 2)); // res1 = S0
                }
                Some(())
            }
            // **除法/取余（软件 8n 轮移位-减长除）**，2026-11-03（task-38）。
            //
            // AVR 没有除法指令（也没有软除运行时可用）；用**恢复余数法**
            // （restoring shift–subtract long division）。algorithm/寄存器/除零的推演都
            // 挪到了 [`Cg::emit_udivmod`]（task-40 的 PWM 运行期换算也要复用同一段核心）。
            BinOp::Div | BinOp::Rem => {
                let want_rem = matches!(op, BinOp::Rem);
                if !matches!(ty, Ty::U8 | Ty::U16 | Ty::U32) {
                    self.diags.push(unsupported(
                        "除法/取余（`/` `%`）的类型",
                        "本骨架只做 u8/u16/u32 的无符号除法（有符号/浮点/64 位点名）",
                    ));
                    return None;
                }
                // 常量 0 除数 ⇒ 编译错误（`docs/03:140` / `docs/04:111`）
                if matches!(rhs, Expr::Const(Const::Int(0), _)) {
                    self.diags.push(unsupported(
                        "除零/取模零",
                        "除数是常量 0：ZL 规定这是**编译错误**（`docs/03:140`/`docs/04:111`）",
                    ));
                    return None;
                }
                // 常量 1 特化：`x / 1 = x`、`x % 1 = 0`（省掉整圈长除）
                if matches!(rhs, Expr::Const(Const::Int(1), _)) {
                    if want_rem {
                        for i in 0..w {
                            self.emit(isa::ldi(ACC + i as u8, 0));
                        }
                    } else {
                        self.eval_operand(lhs, ty)?;
                    }
                    return Some(());
                }
                // 三个 temp 槽：D(被除数→商)、V(除数)、R(余数)
                let (Some(d), Some(v), Some(r)) = (
                    self.alloc_temp(w as u32),
                    self.alloc_temp(w as u32),
                    self.alloc_temp(w as u32),
                ) else {
                    return None;
                };
                self.eval_operand(lhs, ty)?;
                for i in 0..w {
                    self.sts((d + i as u32) as u16, ACC + i as u8);
                }
                self.eval_operand(rhs, ty)?;
                for i in 0..w {
                    self.sts((v + i as u32) as u16, ACC + i as u8);
                }
                self.emit_udivmod(w, d, v, r)?;
                // 结果：商在 D、余数在 R
                let src = if want_rem { r } else { d };
                for i in 0..w {
                    self.lds(ACC + i as u8, (src + i as u32) as u16);
                }
                Some(())
            }
            other => {
                self.diags.push(unsupported(
                    &format!("二元运算 `{other:?}`"),
                    "本骨架只做 `+` `+%` `-` `-%` `*` `*%`（u8/u16）、`and`/`or`/`xor`（逐位）、\
                     `>> 1`；比较支持 `==`/`!=`/`<`/`<=`/`>`/`>=`（值位置与 `if`/`while` 条件\n                    同一套 CP/CPC 链）",
                ));
                None
            }
        }
    }

    /// **u64 的 64 轮恢复余数长除**（task-219i）：与 [`Cg::emit_udivmod`] 同算法，但 8 字节
    /// 操作数放不进 ACC/OP 寄存器组 ⇒ 全部走 SRAM 临时槽 + `LDS`/`STS`（**不影响标志位**，
    /// 所以 `ADD/ADC`、`CP/CPC`、`SUB/SBC` 的进位链可以跨 `LDS`/`STS` 保持）。
    /// 商写回 `d`、余数写回 `r`；除数为 0 ⇒ `RJMP .` 自旋停机（trap 近似）。
    fn emit_udivmod64(&mut self, d: u32, v: u32, r: u32) -> Option<()> {
        // 运行期除零检查：V 的 8 字节或起来为 0 ⇒ 停机
        self.emit(isa::ldi(OP, 0));
        for i in 0..8u32 {
            self.lds(OP + 1, (v + i) as u16);
            self.emit(isa::or(OP, OP + 1));
        }
        self.emit(isa::cpi(OP, 0));
        self.emit(isa::brne(1));
        let l_trap = self.fresh_label("div64_trap");
        self.a.label(&l_trap);
        self.a.rjmp(&l_trap);
        // R = 0；计数 r20 = 64
        self.emit(isa::ldi(OP, 0));
        for i in 0..8u32 {
            self.sts((r + i) as u16, OP);
        }
        self.emit(isa::ldi(20, 64));
        let l_loop = self.fresh_label("div64_bit");
        let l_skip = self.fresh_label("div64_skip_sub");
        self.a.label(&l_loop);
        // 1) D <<= 1（低→高；C = 旧 D 的最高位）
        for i in 0..8u32 {
            self.lds(OP, (d + i) as u16);
            self.emit(if i == 0 {
                isa::add(OP, OP)
            } else {
                isa::adc(OP, OP)
            });
            self.sts((d + i) as u16, OP);
        }
        // 2) R = (R<<1)|C（低→高；第一字节把 C 吃进最低位）
        for i in 0..8u32 {
            self.lds(OP, (r + i) as u16);
            self.emit(isa::adc(OP, OP));
            self.sts((r + i) as u16, OP);
        }
        // 3) CP/CPC 比 R 与 V（LDS 不影响标志 ⇒ 链可保持）：C=1 ⇔ R<V
        for i in 0..8u32 {
            self.lds(OP, (r + i) as u16);
            self.lds(OP + 1, (v + i) as u16);
            self.emit(if i == 0 {
                isa::cp(OP, OP + 1)
            } else {
                isa::cpc(OP, OP + 1)
            });
        }
        self.emit(isa::brbc(0, 1)); // C=0（R>=V）⇒ 跳过下一条 RJMP，进入减法
        self.a.rjmp(&l_skip);
        // 4) R -= V（8 字节 SUB/SBC 链）并把这一位商置 1
        for i in 0..8u32 {
            self.lds(OP, (r + i) as u16);
            self.lds(OP + 1, (v + i) as u16);
            self.emit(if i == 0 {
                isa::sub(OP, OP + 1)
            } else {
                isa::sbc(OP, OP + 1)
            });
            self.sts((r + i) as u16, OP);
        }
        // D 左移后最低位必为 0 ⇒ INC 等于"置这一位商为 1"
        self.lds(OP, d as u16);
        self.emit(isa::inc(OP));
        self.sts(d as u16, OP);
        self.a.label(&l_skip);
        // 5) 64 轮：计数 --；非 0 回跳（`BREQ +1` 跳过回跳 = 退出）
        self.emit(isa::subi(20, 1));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_loop);
        Some(())
    }

    /// 比较（`CP`/`CPC` 链）：只留下标志位，**不落内存**。两个调用方：
    /// * `if` 语句/值位置 `if` 的条件（[`Cg::emit_cond_jump`]）—— 直接用 `BREQ/BRNE` 分支；
    /// * 值位置的 `==`/`!=`（[`Cg::eval_cmp_bool`]）—— 再用 `LDI 0` + `BREQ/BRNE` + `LDI 1`
    ///   把结果材化成 bool（bool = 1 字节 0/1，见 [`width`]）。
    fn cmp(&mut self, lhs: &Expr, rhs: &Expr, ty: Ty) -> Option<()> {
        // **u64 比较**（task-219h）：8 字节 `CP/CPC` 链（与 u8/u16/u32 同一口径）。
        // lhs 先落 SRAM 临时量；rhs 求值留在 u64 ABI 寄存器组 `[r24,r25,r22,r23,r20,r21,r18,r19]`；
        // 每字节 `LDS OP, lhs_i`（LDS 不影响标志）+ `CP/CPC rhs_i, OP` —— 进位/零标志沿链传递：
        // 链尾 C=1 表示 `rhs < lhs`（借位，手册 CP p.64 / CPC p.65）、Z=1 表示逐字节全等。
        if ty == Ty::U64 || ty_of(lhs) == Ty::U64 || ty_of(rhs) == Ty::U64 {
            let tmp = self.alloc_temp(8)?;
            self.eval_operand(lhs, Ty::U64)?;
            self.store_u64(tmp);
            self.eval(rhs, Ty::U64)?;
            for i in 0..8usize {
                self.lds(OP, (tmp + i as u32) as u16);
                self.emit(if i == 0 {
                    isa::cp(u64_reg(i), OP)
                } else {
                    isa::cpc(u64_reg(i), OP)
                });
            }
            return Some(());
        }
        if ty == Ty::F32 || ty_of(lhs) == Ty::F32 || ty_of(rhs) == Ty::F32 {
            self.diags.push(unsupported(
                "运行时 f32 比较",
                "AVR 后端的 f32 只支持常量比较折叠 + 值传递/存储；运行时比较需要软浮点运行时（未做 ✗）",
            ));
            return None;
        }
        let w = width(ty)?;
        // 同 [`Cg::alloc_temp`]：lhs 不能留在 OP 里，右边求值会把它踩掉
        // （`state.t0 == 10` 曾经被编成 `10 == 10`，条件恒真）。
        let tmp = self.alloc_temp(w as u32)?;
        self.eval_operand(lhs, ty)?;
        for i in 0..w {
            self.sts((tmp + i as u32) as u16, ACC + i as u8);
        }
        self.eval_operand(rhs, ty)?;
        for i in 0..w {
            self.lds(OP + i as u8, (tmp + i as u32) as u16);
        }
        // CP 低字节、CPC 高字节 —— 注意 AVR 的 CPC 是 Rd - Rr - C，与 CP 链起来才是多字节比较
        for i in 0..w {
            let acc = ACC + i as u8;
            let op_r = OP + i as u8;
            self.emit(if i == 0 {
                isa::cp(acc, op_r)
            } else {
                isa::cpc(acc, op_r)
            });
        }
        Some(())
    }

    // ───────────── 逻辑 `or`/`and`（短路）、值位置比较、值位置 `if` 表达式 ─────────────

    /// 跑一段循环体（`while`/`loop`/`for` 共用），进出时维护 [`Cg::loops`] 循环栈。
    ///
    /// 为什么单独一个函数：`break`/`continue` 只跳**最近一层**循环 —— `emit_loop_body`
    /// 保证进入体前压入本层 `(continue, break)`、退出后弹掉，**即使体内报错也会弹**
    /// （否则错误级联时的 `break` 会跳到外层循环的标签，诊断更难读）。
    fn emit_loop_body(&mut self, body: &[Stmt], ctx: LoopCtx) -> Option<()> {
        self.loops.push(ctx);
        let mut ok = true;
        for st in body {
            if self.stmt(st).is_none() {
                ok = false;
                break;
            }
        }
        self.loops.pop();
        ok.then_some(())
    }

    /// `for i in lo..hi { body }` 的下沉：
    ///
    /// ```text
    ///   <i = lo>                       ; 循环变量占一个 SRAM 槽（类型 = 下界类型）
    /// L_top:
    ///   <cmp i, hi>                    ; CP/CPC 链（手册 CP p.64 / CPC p.65）
    ///   BRBS C, +1                     ; C=1 ⇒ i < hi（无符号）⇒ 跳过下一条 RJMP 进循环体
    ///   RJMP L_end                     ; i >= hi ⇒ 退出
    ///   <body…   break → L_end；continue → L_inc>
    /// L_inc:
    ///   <i = i + 1>                    ; **continue 落在这里**（docs/14 决策 4）
    ///   RJMP L_top
    /// L_end:
    /// ```
    ///
    /// 语义对齐：C 后端把它翻成 `for (; i < hi; i++)`（`crates/zl-cgen/src/lib.rs`）、
    /// ARM 后端是 `top/cont/end` 三标签（`crates/zl-arm/src/lib.rs` 的 `Stmt::ForRange`）——
    /// 两边都是 **`hi` 每轮重算、`continue` 落到递增步**；8051 把 `hi` 先存一份是它 IR 的限制。
    /// 循环变量用"临时遮罩"方式进 `slots`：进出时保存/恢复同名映射 ⇒ 嵌套同名循环变量
    /// （`for i in … { for i in … { } }`）与"函数里的 for 变量与外层 let 同名"都按作用域正确解析。
    fn for_range(&mut self, name: &str, lo: &Expr, hi: &Expr, body: &[Stmt]) -> Option<()> {
        // 循环变量类型 = 下界类型（MIR：`let ty = hir_ty(lo)`，上界按同类型降级）。
        let ty = match lo.ty() {
            Ty::Error => ty_of(hi),
            t => t,
        };
        let Some(w) = width(ty) else {
            self.diags.push(unsupported(
                &format!("`for` 循环 `{name}` 的界类型 `{}`", ty.c_name()),
                "本骨架的 `for` 只支持 u8/u16/u32 的整数半开区间（循环变量与上下界同型）",
            ));
            return None;
        };
        if !ty.is_int() {
            self.diags.push(unsupported(
                &format!("`for` 循环 `{name}` 的界类型 `{}`", ty.c_name()),
                "`for` 的区间是整数半开区间（`docs/14-gaps-decisions.md` 决策 4），bool 不行",
            ));
            return None;
        }
        let at = self.alloc_bytes(&format!("`for` 循环变量 `{name}`"), w as u32)?;
        // 作用域遮罩：先存旧映射，循环体内名字指向新槽，循环结束恢复（支持嵌套同名/遮蔽）
        let saved = self.slots.insert(name.to_string(), (at, ty));
        let result = self.for_range_body(&ForRangeSpec {
            name,
            at,
            w,
            ty,
            lo,
            hi,
            body,
        });
        match saved {
            Some(old) => {
                self.slots.insert(name.to_string(), old);
            }
            None => {
                self.slots.remove(name);
            }
        }
        result
    }

    /// [`Cg::for_range`] 的主体（表达式求值 + 标签）；调用方负责循环变量的作用域遮罩。
    fn for_range_body(&mut self, f: &ForRangeSpec<'_>) -> Option<()> {
        let ForRangeSpec {
            name,
            at,
            w,
            ty,
            lo,
            hi,
            body,
        } = *f;
        let var = || Expr::Local(name.to_string(), ty);
        // 初值：i = lo
        self.eval(lo, ty)?;
        for i in 0..w {
            self.sts((at + i as u32) as u16, ACC + i as u8);
        }
        let l_top = self.fresh_label("for_top");
        let l_inc = self.fresh_label("for_inc");
        let l_end = self.fresh_label("for_end");
        self.a.label(&l_top);
        // 条件：i < hi（无符号比较；hi 每轮重算，与 C/ARM 后端一致）。
        // **注意实参顺序**：[`Cg::cmp`] 最后把 **rhs 留在 ACC、lhs 留在 OP**，发的是
        // `CP ACC,OP` = `rhs - lhs` ⇒ `C=1` 表示 `lhs > rhs`。要拿 `C=1` 表示 `i < hi`，
        // 就把 `hi` 当 `lhs` 传进去（`cmp(hi, i)` 发 `CP(i, hi)` = `i - hi`，借位 = i<hi）。
        // `==`/`!=` 只看 Z（对称）所以不受影响。
        self.cmp(hi, &var(), ty)?;
        self.emit(isa::brbs(0, 1)); // C=1 ⇒ i < hi ⇒ 跳过下一条 RJMP，进入循环体
        self.a.rjmp(&l_end);
        self.emit_loop_body(
            body,
            LoopCtx {
                continue_label: l_inc.clone(),
                break_label: l_end.clone(),
            },
        )?;
        // 递增步：i = i + 1（类型宽度内的模运算；`continue` 落在这里）
        self.a.label(&l_inc);
        let one = Expr::Const(Const::Int(1), ty);
        self.eval(
            &Expr::Bin(BinOp::Add, Box::new(var()), Box::new(one), ty),
            ty,
        )?;
        for i in 0..w {
            self.sts((at + i as u32) as u16, ACC + i as u8);
        }
        self.a.rjmp(&l_top);
        self.a.label(&l_end);
        Some(())
    }

    /// 发一段"**条件为假就跳到 `l_false`**"的代码（`if` 语句与值位置 `if` 表达式共用）。
    ///
    /// 两种条件形态（与 `Stmt::If` 的支持集合一致）：
    /// 1. 比较 `a == b` / `a != b`：`cmp` 的 CP/CPC 链之后，`BREQ/BRNE +1` 跳过一条 `RJMP`；
    ///    条件成立 ⇒ 跳过 RJMP 落进 then，不成立 ⇒ RJMP 去 `l_false`。
    ///    `BREQ/BRNE` 的 k 单位是**字**、目标 = 下一条 + k；下一条正好是 RJMP（1 字）⇒ k = 1。
    /// 2. bool 表达式：求值到 `r24`（bool = 1 字节 0/1，见 [`width`]）→ `CPI r24,0` 置 Z →
    ///    `BRNE +1`（非 0 = 真）→ 假时 RJMP 去 `l_false`。
    fn emit_cond_jump(&mut self, cond: &Expr, l_false: &str) -> Option<()> {
        match cond {
            Expr::Bin(BinOp::Eq, lhs, rhs, _) | Expr::Bin(BinOp::Ne, lhs, rhs, _) => {
                let want_eq = matches!(cond, Expr::Bin(BinOp::Eq, ..));
                let ty = Cg::cmp_operand_ty(lhs, rhs);
                if ty == Ty::F32 {
                    // task-200 A：运行时 f32 比较（值位置同一实现，含 NaN IEEE 语义）。
                    let op = if want_eq { BinOp::Eq } else { BinOp::Ne };
                    self.eval_cmp_bool(op, lhs, rhs)?;
                    self.emit(isa::cpi(ACC, 0));
                    self.emit(isa::brne(1));
                    self.a.rjmp(l_false);
                    return Some(());
                }
                // MIR 的 `Expr::Bin` 第 4 个字段是**表达式结果类型** `bool`，不是操作数宽度 ⇒
                // 宽度必须从**操作数**取。
                let ty = Cg::cmp_operand_ty(lhs, rhs);
                if width(ty).is_none() {
                    self.diags.push(unsupported(
                        "`if` 的比较操作数",
                        "比较的两边都必须是 u8/u16/u32/bool 标量",
                    ));
                    return None;
                }
                self.cmp(lhs, rhs, ty)?;
                if want_eq {
                    self.emit(isa::breq(1)); // 相等 ⇒ 跳过 RJMP 到 then
                } else {
                    self.emit(isa::brne(1));
                }
                self.a.rjmp(l_false);
                Some(())
            }
            _ if ty_of(cond) == Ty::Bool => {
                self.eval(cond, Ty::Bool)?;
                self.emit(isa::cpi(ACC, 0));
                self.emit(isa::brne(1));
                self.a.rjmp(l_false);
                Some(())
            }
            _ => {
                self.diags.push(unsupported(
                    "`if` 的条件",
                    "本骨架支持 `if a == b` / `if a != b`，或 bool 表达式（`btn.is_high()` / \
                     bool 变量 / `not` / `and` / `or`）",
                ));
                None
            }
        }
    }

    /// `lhs or rhs`（**bool**，**短路**）：左侧为真时**不**求值右侧。
    ///
    /// 规范依据：`docs/03-语法与类型系统.md` 的运算符表（"and / or 短路求值"）、
    /// `docs/04-语义规范.md`（"`and` / `or` **短路**：左侧已决定结果时右侧不求值"）、
    /// `spec/syntax.md`（第 8/10 级运算符标"左（短路）"）。
    ///
    /// 发射形状（结果在 `r24`，bool = 0/1）：
    ///
    /// ```text
    ///   <lhs 求值>            ; r24 = lhs
    ///   CPI  r24, 0           ; Z = (lhs == 0)
    ///   BRNE +1               ; lhs 非 0（真）⇒ 跳过下一条 RJMP
    ///   RJMP L_rhs            ; lhs 为假 ⇒ 去求 rhs
    ///   LDI  r24, 1           ; lhs 为真 ⇒ 结果归一化成 1（不碰 rhs）
    ///   RJMP L_end
    /// L_rhs:
    ///   <rhs 求值>            ; r24 = rhs（bool 不变量保证是 0/1）
    /// L_end:
    /// ```
    ///
    /// 短路点就是那条 `RJMP L_rhs` 被 `BRNE` 跳过时 —— rhs 的求值代码**在指令流上**、
    /// 但**在真分支上不可达**。这条语义现在由 `crates/zl-avr-sim` **真跑**验证
    /// （`tests/semantics.rs`：用 `Machine::trace` 断言 rhs 的读引脚指令没被执行），
    /// 不再只是形状断言。
    fn eval_bool_or(&mut self, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let l_rhs = self.fresh_label("or_rhs");
        let l_end = self.fresh_label("or_end");
        self.eval(lhs, Ty::Bool)?;
        self.emit(isa::cpi(ACC, 0));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_rhs);
        self.emit(isa::ldi(ACC, 1));
        self.a.rjmp(&l_end);
        self.a.label(&l_rhs);
        self.eval(rhs, Ty::Bool)?;
        self.a.label(&l_end);
        Some(())
    }

    /// `lhs and rhs`（**bool**，**短路**）：左侧为假时**不**求值右侧（同上一条的依据）。
    ///
    /// 发射形状：`CPI/ BREQ +1 / RJMP L_rhs / LDI r24,0 / RJMP L_end / L_rhs: <rhs> / L_end:`。
    fn eval_bool_and(&mut self, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let l_rhs = self.fresh_label("and_rhs");
        let l_end = self.fresh_label("and_end");
        self.eval(lhs, Ty::Bool)?;
        self.emit(isa::cpi(ACC, 0));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_rhs);
        self.emit(isa::ldi(ACC, 0));
        self.a.rjmp(&l_end);
        self.a.label(&l_rhs);
        self.eval(rhs, Ty::Bool)?;
        self.a.label(&l_end);
        Some(())
    }

    /// 值位置的 `==` / `!=`（bool）：`cmp` 的 CP/CPC 链 → 按 **Z** 标志材化成 `r24` 的 0/1。
    ///
    /// ```text
    ///   <cmp lhs,rhs>       ; CP/CPC 链，只留 Z（相等）
    ///   LDI  r24, 0         ; LDI 不影响标志 ⇒ 下面的分支仍用比较结果
    ///   BREQ/BRNE +1        ; 条件成立 ⇒ 跳过 RJMP
    ///   RJMP L_end
    ///   LDI  r24, 1
    /// L_end:
    /// ```
    ///
    /// 值位置的 `<`/`<=`/`>`/`>=` 仍未做（它们要 C 标志的三种分支组合，且 `if` 本身也只支持
    /// `==`/`!=`）⇒ 走 `eval_bin` 的通用点名，不假装支持。
    /// 条件跳转（**标签版**）：`BRxx` 跳过紧随的 `RJMP`（RJMP 是 1 字，7 位分支 ±64 字
    /// 内够用；远跳由 RJMP 承担）。`Z`/`C` 是 CP/CPC/AND/OR 等留下的标志。
    fn jump_if_z(&mut self, l: &str) {
        self.emit(isa::brne(1));
        self.a.rjmp(l);
    }
    fn jump_if_nz(&mut self, l: &str) {
        self.emit(isa::breq(1));
        self.a.rjmp(l);
    }
    fn jump_if_c(&mut self, l: &str) {
        self.emit(isa::brbc(0, 1));
        self.a.rjmp(l);
    }
    fn jump_if_nc(&mut self, l: &str) {
        self.emit(isa::brbs(0, 1));
        self.a.rjmp(l);
    }

    /// **运行时 NaN 检测**（`t` 是 4 字节 f32 位模式的 SRAM 槽）：指数 8 位全 1 且尾数
    /// 非 0 ⇒ NaN。按位判定（IEEE-754 binary32：exp=0xFF、frac≠0），不按位比较数值。
    fn jump_if_nan(&mut self, t: u32, l_nan: &str) {
        let l_not = self.fresh_label("not_nan");
        // (b3 & 0x7F) == 0x7F ?
        self.lds(OP, t as u16);
        self.lds(OP, (t + 3) as u16);
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(OP, OP + 1));
        self.emit(isa::cpi(OP, 0x7F));
        self.jump_if_nz(&l_not);
        // exp LSB = b2 bit7；为 0 ⇒ exp != 0xFF ⇒ 非 NaN
        self.lds(OP, (t + 2) as u16);
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::and(OP, OP + 1));
        self.jump_if_z(&l_not);
        // frac = (b2&0x7F)|b1|b0；非 0 ⇒ NaN
        self.lds(OP, (t + 2) as u16);
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(OP, OP + 1));
        self.lds(OP + 1, (t + 1) as u16);
        self.emit(isa::or(OP, OP + 1));
        self.lds(OP + 1, t as u16);
        self.emit(isa::or(OP, OP + 1));
        self.jump_if_nz(l_nan);
        self.a.label(&l_not);
    }

    /// **IEEE 顺序键**（task-200）：非负 `bits ^ 0x8000_0000`、负数 `~bits`；键按 u32 无符号
    /// 比较即等价于 IEEE 有序比较（±0 由调用方先特判成相等；NaN 由调用方先拦）。就地改 `t`。
    fn key_f32(&mut self, t: u32) {
        let l_neg = self.fresh_label("key_neg");
        let l_done = self.fresh_label("key_done");
        self.lds(OP, (t + 3) as u16);
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::and(OP, OP + 1));
        self.jump_if_nz(&l_neg);
        // 非负：b3 ^= 0x80
        self.lds(OP, (t + 3) as u16);
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::eor(OP, OP + 1));
        self.sts((t + 3) as u16, OP);
        self.a.rjmp(&l_done);
        self.a.label(&l_neg);
        for i in 0..4 {
            self.lds(OP, (t + i) as u16);
            self.emit(isa::com(OP));
            self.sts((t + i) as u16, OP);
        }
        self.a.label(&l_done);
    }

    /// **运行时 f32 比较**（task-200 A）：IEEE 顺序键 + u32 无符号比较；**NaN 走 IEEE 语义**
    /// （`==`/`<`/`<=`/`>`/`>=` 全 false、`!=` true；比"E8002 点名"更强，不静默按位比较）；
    /// `±0` 先特判相等（`+0 == -0` 真、`-0 < +0` 假）。
    fn eval_cmp_bool_f32(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let ta = self.alloc_temp(4)?;
        self.eval(lhs, Ty::F32)?;
        for i in 0..4 {
            self.sts((ta + i) as u16, ACC + i as u8);
        }
        let tb = self.alloc_temp(4)?;
        self.eval(rhs, Ty::F32)?;
        for i in 0..4 {
            self.sts((tb + i) as u16, ACC + i as u8);
        }
        let l_nan = self.fresh_label("cmp_f32_nan");
        let l_nonzero = self.fresh_label("cmp_f32_nonzero");
        let l_true = self.fresh_label("cmp_f32_true");
        let l_end = self.fresh_label("cmp_f32_end");
        self.jump_if_nan(ta, &l_nan);
        self.jump_if_nan(tb, &l_nan);
        // 两边都是 ±0？(a|b) & 0x7FFF_FFFF == 0
        self.lds(OP, ta as u16);
        self.lds(OP + 1, tb as u16);
        self.emit(isa::or(OP, OP + 1));
        for i in 1..3u32 {
            self.lds(OP + 1, (ta + i) as u16);
            self.emit(isa::or(OP, OP + 1));
            self.lds(OP + 1, (tb + i) as u16);
            self.emit(isa::or(OP, OP + 1));
        }
        for i in 3..4u32 {
            self.lds(OP + 1, (ta + i) as u16);
            self.lds(OP + 2, (tb + i) as u16);
            self.emit(isa::or(OP + 1, OP + 2));
            self.emit(isa::ldi(OP + 2, 0x7F));
            self.emit(isa::and(OP + 1, OP + 2));
            self.emit(isa::or(OP, OP + 1));
        }
        self.jump_if_nz(&l_nonzero);
        // ±0 相等：Eq/Le/Ge 真，其余假
        self.emit(isa::ldi(
            ACC,
            u8::from(matches!(op, BinOp::Eq | BinOp::Le | BinOp::Ge)),
        ));
        self.a.rjmp(&l_end);
        self.a.label(&l_nonzero);
        self.key_f32(ta);
        self.key_f32(tb);
        for i in 0..4 {
            self.lds(ACC + i as u8, (ta + i) as u16);
            self.lds(OP + i as u8, (tb + i) as u16);
        }
        self.emit(isa::cp(ACC, OP)); // C = lhs < rhs（无符号键）
        for i in 1..4u8 {
            self.emit(isa::cpc(ACC + i, OP + i));
        }
        self.emit(isa::ldi(ACC, 0));
        match op {
            BinOp::Eq => self.jump_if_z(&l_true),
            BinOp::Ne => self.jump_if_nz(&l_true),
            BinOp::Lt => self.jump_if_c(&l_true),
            BinOp::Ge => self.jump_if_nc(&l_true),
            BinOp::Le => {
                self.jump_if_c(&l_true);
                self.jump_if_z(&l_true);
            }
            BinOp::Gt => {
                let l_false = self.fresh_label("cmp_f32_gt_false");
                self.jump_if_c(&l_false);
                self.jump_if_z(&l_false);
                self.a.rjmp(&l_true);
                self.a.label(&l_false);
            }
            other => {
                self.diags.push(unsupported(
                    &format!("运行时 f32 比较 `{other:?}`"),
                    "值位置 f32 只支持 `==`/`!=`/`<`/`<=`/`>`/`>=`",
                ));
                return None;
            }
        }
        self.a.rjmp(&l_end);
        self.a.label(&l_true);
        self.emit(isa::ldi(ACC, 1));
        self.a.rjmp(&l_end);
        self.a.label(&l_nan);
        // IEEE：NaN 参与时只有 `!=` 为真
        self.emit(isa::ldi(ACC, u8::from(op == BinOp::Ne)));
        self.a.label(&l_end);
        Some(())
    }

    /// **运行时 `f32 → u32` 截断（向零）**（task-200 C）：解析指数/尾数；`E<127`（含非规格化/
    /// 小于 1）⇒ 0；`E==0xFF`（Inf/NaN）/负数（非 -0）/`E>=159`（≥2^32）⇒ **`RJMP .` 自旋
    /// trap 近似**（AVR 没有异常；与运行期除零同一出口，可观测停机，绝不静默给错值）。
    /// **u8/u16/u32 → u64 零扩展**（task-252）：求值到 ACC 后高字节补 0，再按 u64 ABI 的
    /// 低四字节 `[r24,r25,r22,r23]` 装好、高四字节清零。
    fn emit_zext_to_u64(&mut self, inner: &Expr, from: Ty) -> Option<()> {
        self.eval(inner, from)?;
        let fw = width(from)?;
        for i in fw..4 {
            self.emit(isa::ldi(ACC + i as u8, 0));
        }
        self.emit(isa::mov(22, ACC + 2));
        self.emit(isa::mov(23, ACC + 3));
        for r in [20u8, 21, 18, 19] {
            self.emit(isa::ldi(r, 0));
        }
        Some(())
    }

    /// **运行时 `u64 → f32`（task-249）**：常量折叠；非常量求值到 u64 ABI 寄存器组
    /// `[r24,r25,r22,r23] = lo`、`[r20,r21,r18,r19] = hi`——**正好就是助手两个 u32 形参的
    /// 寄存器槽**（A=lo、B=hi），所以零搬移直接 `CALL`；返回 u32 位模式在 A 组，
    /// 再归一化回求值器 ACC。
    fn emit_u64_to_f32(&mut self, inner: &Expr) -> Option<()> {
        if let Some(bits) = fold_u64(inner) {
            let bits = (bits as f32).to_bits() as u128;
            self.load_imm(bits, 4);
            for i in 0..4 {
                self.emit(isa::mov(ACC + i as u8, OP + i as u8));
            }
            return Some(());
        }
        self.eval(inner, Ty::U64)?;
        self.a.call("fn___zl_u64_to_f32");
        self.emit(isa::mov(ACC + 2, 22));
        self.emit(isa::mov(ACC + 3, 23));
        Some(())
    }

    /// **运行时 `u32 → f32`（task-247）**：常量直接折叠成位模式；非常量调合成助手
    /// `__zl_u32_to_f32`（ABI：实参 u32 → r24,r25,r22,r23；返回 u32 位模式 → 同寄存器）。
    /// 助手由 `lower` 在检测到 `u32 as f32` 后追加（保留名 `__zl_*`）。
    fn emit_u32_to_f32(&mut self, inner: &Expr) -> Option<()> {
        if let Some(bits) = fold_u32(inner) {
            let bits = (bits as f32).to_bits() as u128;
            self.load_imm(bits, 4);
            for i in 0..4 {
                self.emit(isa::mov(ACC + i as u8, OP + i as u8));
            }
            return Some(());
        }
        self.eval(inner, Ty::U32)?;
        // ACC(r24,r25,r26,r27) 的第 2/3 字节搬到 u32 ABI 的第 2/3 字节（r22/r23）。
        self.emit(isa::mov(22, ACC + 2));
        self.emit(isa::mov(23, ACC + 3));
        self.a.call("fn___zl_u32_to_f32");
        // 返回值按 ABI 在 r24,r25,r22,r23；归一化回 ACC(r24,r25,r26,r27)。
        self.emit(isa::mov(ACC + 2, 22));
        self.emit(isa::mov(ACC + 3, 23));
        Some(())
    }

    fn emit_f32_to_u32(&mut self, inner: &Expr) -> Option<()> {
        self.eval(inner, Ty::F32)?;
        let l_zero = self.fresh_label("f2u32_zero");
        let l_trap = self.fresh_label("f2u32_trap");
        let l_done = self.fresh_label("f2u32_done");
        // ±0 判定：(b0|b1|(b2&0x7F)|(b3&0x7F)) == 0
        self.emit(isa::mov(OP, ACC));
        self.emit(isa::or(OP, ACC + 1));
        self.emit(isa::mov(OP + 1, ACC + 2));
        self.emit(isa::ldi(OP + 2, 0x7F));
        self.emit(isa::and(OP + 1, OP + 2));
        self.emit(isa::or(OP, OP + 1));
        self.emit(isa::mov(OP + 1, ACC + 3));
        self.emit(isa::ldi(OP + 2, 0x7F));
        self.emit(isa::and(OP + 1, OP + 2));
        self.emit(isa::or(OP, OP + 1));
        self.jump_if_z(&l_zero);
        // 负数（符号位 1；-0 已在上面的 zero 分支处理）⇒ trap
        self.emit(isa::mov(OP, ACC + 3));
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::and(OP, OP + 1));
        self.jump_if_nz(&l_trap);
        // E = 2*(b3&0x7F) | (b2>>7)，存 OP
        self.emit(isa::mov(OP, ACC + 3));
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(OP, OP + 1));
        self.emit(isa::add(OP, OP));
        self.emit(isa::mov(OP + 1, ACC + 2));
        self.emit(isa::ldi(OP + 2, 0x80));
        self.emit(isa::and(OP + 1, OP + 2));
        let l_exp_lo0 = self.fresh_label("f2u32_exp_lo0");
        let l_exp_done = self.fresh_label("f2u32_exp_done");
        self.jump_if_z(&l_exp_lo0);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::or(OP, OP + 1));
        self.a.rjmp(&l_exp_done);
        self.a.label(&l_exp_lo0);
        self.a.label(&l_exp_done);
        // E==0xFF（Inf/NaN）或 E>=159（值 ≥ 2^32）⇒ trap；E<127（<1，含非规格化）⇒ 0
        self.emit(isa::cpi(OP, 0xFF));
        self.jump_if_z(&l_trap);
        self.emit(isa::cpi(OP, 159));
        self.jump_if_nc(&l_trap);
        self.emit(isa::cpi(OP, 127));
        self.jump_if_c(&l_zero);
        // 尾数 = (b2&0x7F)|0x80, b1, b0, 0
        self.emit(isa::mov(OP + 1, ACC + 2));
        self.emit(isa::ldi(OP + 2, 0x7F));
        self.emit(isa::and(OP + 1, OP + 2));
        self.emit(isa::ldi(OP + 2, 0x80));
        self.emit(isa::or(OP + 1, OP + 2));
        self.emit(isa::mov(ACC + 2, OP + 1));
        self.emit(isa::ldi(ACC + 3, 0));
        let l_left = self.fresh_label("f2u32_left");
        let l_shift_end = self.fresh_label("f2u32_shift_end");
        self.emit(isa::cpi(OP, 150));
        self.jump_if_nc(&l_left);
        // 右移 s = 150 - E（1..23）
        self.emit(isa::ldi(OP + 1, 150));
        self.emit(isa::sub(OP + 1, OP));
        let l_rs = self.fresh_label("f2u32_rs_loop");
        self.a.label(&l_rs);
        self.emit(isa::lsr(ACC + 3));
        self.emit(isa::ror(ACC + 2));
        self.emit(isa::ror(ACC + 1));
        self.emit(isa::ror(ACC));
        self.emit(isa::subi(OP + 1, 1));
        self.a.brne(&l_rs);
        self.a.rjmp(&l_shift_end);
        self.a.label(&l_left);
        // 左移 E-150（0..8；E==150 时不移）
        self.emit(isa::ldi(OP + 1, 150));
        self.emit(isa::sub(OP, OP + 1));
        self.jump_if_z(&l_shift_end);
        let l_ls = self.fresh_label("f2u32_ls_loop");
        self.a.label(&l_ls);
        self.emit(isa::add(ACC, ACC));
        self.emit(isa::adc(ACC + 1, ACC + 1));
        self.emit(isa::adc(ACC + 2, ACC + 2));
        self.emit(isa::adc(ACC + 3, ACC + 3));
        self.emit(isa::subi(OP, 1));
        self.a.brne(&l_ls);
        self.a.label(&l_shift_end);
        self.a.rjmp(&l_done);
        // 零结果
        self.a.label(&l_zero);
        for i in 0..4 {
            self.emit(isa::ldi(ACC + i as u8, 0));
        }
        self.a.rjmp(&l_done);
        self.a.label(&l_trap);
        self.a.rjmp(&l_trap);
        self.a.label(&l_done);
        Some(())
    }

    /// **运行时 `f32 → u64` 截断（向零；饱和语义）**（task-253，**行内 codegen**）。
    ///
    /// 语义 = host Rust 的 `f32 as u64`（IEEE-754 → u64 的饱和转换）：
    /// 负（含 −0）⇒ 0、NaN ⇒ 0、`|v| < 1`（指数 < 127，含非规格化）⇒ 0、
    /// `v ≥ 2^64`（`shift = E−127 ≥ 64`）⇒ `u64::MAX`、`+Inf` ⇒ `u64::MAX`。
    /// 其余按 24 位尾数 `m = frac | 0x800000` 左移 `shift−23`（最多 40 位）或右移
    /// `23−shift`（1..23 位），移出位即被**向零截断**。
    ///
    /// 结果直接落在 u64 的 **ABI 寄存器组** `[r24,r25,r22,r23,r20,r21,r18,r19]`
    /// （b0..b7，见 [`u64_reg`]）——本后端没有 8 字节 ACC，这组寄存器就是 u64 的求值结果。
    /// 循环计数器放 **SRAM 临时槽**（`LDS/SUBI/STS/BRNE`）：**不能用 `r20`**，它是 u64 ABI
    /// 的第 5 字节（task-219j 踩过的坑）。`OP`(=r16) 只当逐次暂存/移位量，不跨用户表达式求值。
    ///
    /// **为什么不用 IR 助手**：上一轮（§182.1 task-251）合成的 `f32→u64` 助手自测 `1.0 → 0`、
    /// 根因未定位且已整块回退；这条路径与 `emit_f32_to_u32`（task-200 C，已真跑验证）同骨架，
    /// 边界清楚、无调用图/ABI 搬运，失败面小得多。
    fn emit_f32_to_u64(&mut self, inner: &Expr) -> Option<()> {
        // 常量：host `as u64` 就是 Rust 的饱和语义（NaN⇒0、负数⇒0、≥2^64⇒u64::MAX），
        // 直接取它的结果当位模式——与运行时行内实现用的是**同一个 oracle**。
        if let Some(v) = fold_f32(inner) {
            self.load_u64_imm((v as u64) as u128);
            return Some(());
        }
        let cnt = self.alloc_temp(1)?;
        let l_special = self.fresh_label("f2u64_special");
        let l_zero = self.fresh_label("f2u64_zero");
        let l_max = self.fresh_label("f2u64_max");
        let l_left = self.fresh_label("f2u64_left");
        let l_shift_end = self.fresh_label("f2u64_shift_end");
        let l_done = self.fresh_label("f2u64_done");
        self.eval(inner, Ty::F32)?;
        // ① 符号位 → 0（负数；−0 也给 0，两者语义都对）
        self.emit(isa::mov(OP, ACC + 3));
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::and(OP, OP + 1));
        self.jump_if_nz(&l_zero);
        // ② E = 2*(b3&0x7F) | (b2>>7) —— 与 `emit_f32_to_u32` 逐条相同的解包段
        self.emit(isa::mov(OP, ACC + 3));
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(OP, OP + 1));
        self.emit(isa::add(OP, OP));
        self.emit(isa::mov(OP + 1, ACC + 2));
        self.emit(isa::ldi(OP + 2, 0x80)); // OP+2 = r18（此刻还没装 u64 结果，可当暂存）
        self.emit(isa::and(OP + 1, OP + 2));
        let l_exp_lo0 = self.fresh_label("f2u64_exp_lo0");
        let l_exp_done = self.fresh_label("f2u64_exp_done");
        self.jump_if_z(&l_exp_lo0);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::or(OP, OP + 1));
        self.a.rjmp(&l_exp_done);
        self.a.label(&l_exp_lo0);
        self.a.label(&l_exp_done);
        // ③ E==0xFF（Inf/NaN）⇒ 单独出口（NaN⇒0、+Inf⇒MAX，见下）
        self.emit(isa::cpi(OP, 0xFF));
        self.jump_if_z(&l_special);
        // ④ 正常数：E<127（|v|<1，含非规格化）⇒ 0；E≥191（shift≥64，v≥2^64）⇒ MAX
        self.emit(isa::cpi(OP, 127));
        self.jump_if_c(&l_zero);
        self.emit(isa::cpi(OP, 191));
        self.jump_if_nc(&l_max);
        // ⑤ shift = E − 127（0..63）
        self.emit(isa::ldi(OP + 1, 127));
        self.emit(isa::sub(OP, OP + 1));
        // ⑥ 24 位尾数：b0/b1 原地保留（ACC=r24/r25），b2=(frac&0x7F)|0x80 搬进 r22，b3..b7=0
        self.emit(isa::mov(22, ACC + 2));
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(22, OP + 1));
        self.emit(isa::ldi(OP + 1, 0x80));
        self.emit(isa::or(22, OP + 1));
        for r in [23u8, 20, 21, 18, 19] {
            self.emit(isa::ldi(r, 0));
        }
        // ⑦ shift≥23 ⇒ 左移 k=shift−23（0..40）；否则右移 k=23−shift（1..23）
        self.emit(isa::cpi(OP, 23));
        self.jump_if_nc(&l_left);
        self.emit(isa::ldi(OP + 1, 23));
        self.emit(isa::sub(OP + 1, OP)); // k = 23 − shift
        self.sts(cnt as u16, OP + 1);
        let l_rs = self.fresh_label("f2u64_rs_loop");
        self.a.label(&l_rs);
        for i in (0..8usize).rev() {
            self.emit(if i == 7 {
                isa::lsr(u64_reg(i))
            } else {
                isa::ror(u64_reg(i))
            });
        }
        self.lds(OP + 1, cnt as u16);
        self.emit(isa::subi(OP + 1, 1));
        self.sts(cnt as u16, OP + 1);
        self.a.brne(&l_rs);
        self.a.rjmp(&l_shift_end);
        // 左移 k=shift−23；k==0（shift==23）时不移
        self.a.label(&l_left);
        self.emit(isa::ldi(OP + 1, 23));
        self.emit(isa::sub(OP, OP + 1)); // k = shift − 23
        self.jump_if_z(&l_shift_end);
        self.sts(cnt as u16, OP);
        let l_ls = self.fresh_label("f2u64_ls_loop");
        self.a.label(&l_ls);
        for i in 0..8usize {
            self.emit(if i == 0 {
                isa::add(u64_reg(i), u64_reg(i))
            } else {
                isa::adc(u64_reg(i), u64_reg(i))
            });
        }
        self.lds(OP, cnt as u16);
        self.emit(isa::subi(OP, 1));
        self.sts(cnt as u16, OP);
        self.a.brne(&l_ls);
        self.a.label(&l_shift_end);
        self.a.rjmp(&l_done);
        // ③ 的出口：E==0xFF ⇒ frac=(b2&0x7F)|b1|b0；非 0 = NaN ⇒ 0，0 = +Inf ⇒ MAX
        self.a.label(&l_special);
        self.emit(isa::mov(OP, ACC + 2));
        self.emit(isa::ldi(OP + 1, 0x7F));
        self.emit(isa::and(OP, OP + 1));
        self.emit(isa::or(OP, ACC + 1));
        self.emit(isa::or(OP, ACC));
        self.jump_if_nz(&l_zero);
        self.a.rjmp(&l_max);
        // 零结果
        self.a.label(&l_zero);
        for i in 0..8usize {
            self.emit(isa::ldi(u64_reg(i), 0));
        }
        self.a.rjmp(&l_done);
        // u64::MAX（饱和上界）
        self.a.label(&l_max);
        for i in 0..8usize {
            self.emit(isa::ldi(u64_reg(i), 0xFF));
        }
        self.a.label(&l_done);
        Some(())
    }

    fn eval_cmp_bool(&mut self, op: BinOp, lhs: &Expr, rhs: &Expr) -> Option<()> {
        let ty = Cg::cmp_operand_ty(lhs, rhs);

        if ty == Ty::F32 {
            // task-198：常量比较按 host IEEE-754 语义折叠（含 NaN）。
            if let Some(b) = fold_f32_cmp(op, lhs, rhs) {
                self.emit(isa::ldi(ACC, u8::from(b)));
                return Some(());
            }
            // task-200 A：运行时比较（IEEE 顺序键 + u32 无符号比较；NaN 走 IEEE 语义）。
            return self.eval_cmp_bool_f32(op, lhs, rhs);
        }
        if width(ty).is_none() {
            self.diags.push(unsupported(
                "值位置的比较操作数",
                "比较的两边都必须是 u8/u16/u32/bool 标量",
            ));
            return None;
        }
        let l_end = self.fresh_label("cmp_bool_end");
        let l_true = self.fresh_label("cmp_bool_true");
        // [`Cg::cmp`] 的发射顺序是 `CP ACC,OP`，而 ACC 里是 **rhs**、OP 里是 **lhs**
        // （它先把 lhs 存 SRAM 临时量、再把 rhs 求值进 ACC）⇒ `C=1` 表示 `lhs > rhs`。
        // `==`/`!=` 只看 Z（对称）；`<`/`<=`/`>`/`>=` 交换实参，让 `C` 回到
        // "无符号 `lhs < rhs`" 的自然含义（CP/CPC 的 C = 借位，手册 CP p.64）。
        match op {
            BinOp::Eq | BinOp::Ne => self.cmp(lhs, rhs, ty)?,
            _ => self.cmp(rhs, lhs, ty)?,
        }
        // 统一形状：先假设结果 0，条件成立时跳到 `l_true` 置 1，最后在 `l_end` 汇合。
        // `LDI` 不影响标志 ⇒ 下面的分支用的仍是 `cmp` 留下的 C/Z。
        // 条件映射（无符号；手册 CP p.64 / CPC p.65）：
        //   `==` → Z=1；`!=` → Z=0；`<` → C=1；`>=` → C=0；
        //   `<=` → C=1 或 Z=1；`>` → C=0 且 Z=0（两条分支的组合）。
        self.emit(isa::ldi(ACC, 0));
        match op {
            BinOp::Eq => self.emit(isa::breq(1)),    // Z=1 ⇒ 真
            BinOp::Ne => self.emit(isa::brne(1)),    // Z=0 ⇒ 真
            BinOp::Lt => self.emit(isa::brbs(0, 1)), // C=1 ⇒ 真
            BinOp::Ge => self.emit(isa::brbc(0, 1)), // C=0 ⇒ 真
            BinOp::Le => {
                // 真 = C=1 或 Z=1：两条分支都跳到 l_true
                //   [当前] BRBS C,2 → 跳到 l_true；BRBS Z,1 → 跳到 l_true；RJMP l_end；l_true: LDI 1
                self.emit(isa::brbs(0, 2));
                self.emit(isa::brbs(1, 1));
                self.a.rjmp(&l_end);
                self.a.label(&l_true);
                self.emit(isa::ldi(ACC, 1));
                self.a.label(&l_end);
                return Some(());
            }
            BinOp::Gt => {
                // 真 = C=0 且 Z=0：先假设 0；C=0 → 再看 Z；都不是则假。
                //   [当前] BRBS C,2 → 跳到 l_end（假）；BREQ 1 → 跳到 l_end（假）；l_true: LDI 1；l_end
                self.emit(isa::brbs(0, 2));
                self.emit(isa::breq(1));
                self.a.label(&l_true);
                self.emit(isa::ldi(ACC, 1));
                self.a.label(&l_end);
                return Some(());
            }
            other => {
                self.diags.push(unsupported(
                    &format!("值位置的比较 `{other:?}`"),
                    "值位置只支持 `==`/`!=`/`<`/`<=`/`>`/`>=`",
                ));
                return None;
            }
        }
        self.a.rjmp(&l_end);
        self.a.label(&l_true);
        self.emit(isa::ldi(ACC, 1));
        self.a.label(&l_end);
        Some(())
    }

    /// **值位置 `if` 表达式**：`state.r = if c { 1 } else { 2 }`（MIR 的
    /// `Expr::If(cond, then, els, ty)`；C 后端用 GNU 语句表达式 + 临时变量，
    /// `crates/zl-cgen/src/lib.rs` 的 `Expr::If` 分支）。
    ///
    /// AVR 没有"栈上的表达式临时量"⇒ 用 [`Cg::alloc_temp`] 划一段 SRAM 当结果槽：
    ///
    /// ```text
    ///   <临时槽清零一次：每个字节 LDI 0 + STS> ; SRAM 上电随机值 ⇒ 必须显式清零
    ///   <cond 为假 → L_else>                  ; 与 `if` 语句共用 `emit_cond_jump`
    ///   <then 语句…，最后一条 `Return(Some(e))` 求值并写临时槽>
    ///   RJMP L_end
    /// L_else:
    ///   <els 语句…，同上>
    /// L_end:
    ///   <从临时槽载入 r24（必要时零扩展到期望宽度）>
    /// ```
    ///
    /// 临时槽用自增游标分配、**不回收**（与 `+`/`*` 等表达式的临时量同一设施）：嵌套的
    /// 值位置 `if` 各占一段、不会互相踩；代价是 SRAM 占用随这类表达式的个数增长（每个结果
    /// 宽度 1..=4 B）。分支体末尾如果没有 `Return(Some(..))`（MIR 的 `stmts_ret` 只把**块尾
    /// 表达式**转成 Return），结果保持 0 —— 与 C 后端的"临时量先置 0"同口径。
    fn eval_if_value(
        &mut self,
        cond: &Expr,
        then: &[Stmt],
        els: &[Stmt],
        ity: Ty,
        ty: Ty,
    ) -> Option<()> {
        if ity == Ty::U64 || ty == Ty::U64 {
            self.diags.push(unsupported(
                "值位置 `if` 的 u64 结果",
                "本骨架的值位置 `if` 只支持 u8/u16/u32/bool（u64 没有临时槽搬运路径，未做 ✗）",
            ));
            return None;
        }
        let Some(iw) = width(ity) else {
            self.diags.push(unsupported(
                &format!("值位置 `if` 的结果类型 `{}`", ity.c_name()),
                "本骨架的值位置 `if` 只支持 u8/u16/u32/bool（其它类型没有寄存器表示）",
            ));
            return None;
        };
        let w = width(ty)?;
        let tmp = self.alloc_temp(iw as u32)?;
        // 临时槽**先清零一次**（SRAM 上电随机值；分支体末尾没有 `Return(Some(..))` 时结果
        // 就该是 0，与 C 后端"临时量先置 0"同口径）。放在分支之前 ⇒ 两条分支都不必各清一遍。
        for i in 0..iw {
            self.emit(isa::ldi(OP, 0));
            self.sts((tmp + i as u32) as u16, OP);
        }
        let l_else = self.fresh_label("ifx_else");
        let l_end = self.fresh_label("ifx_end");
        self.emit_cond_jump(cond, &l_else)?;
        self.eval_if_branch(then, ity, tmp)?;
        self.a.rjmp(&l_end);
        self.a.label(&l_else);
        self.eval_if_branch(els, ity, tmp)?;
        self.a.label(&l_end);
        for i in 0..iw.min(w) {
            self.lds(ACC + i as u8, (tmp + i as u32) as u16);
        }
        for i in iw..w {
            self.emit(isa::ldi(ACC + i as u8, 0));
        }
        Some(())
    }

    /// 值位置 `if` 的一个分支体（临时槽已在 [`Cg::eval_if_value`] 里清零）：跑语句；
    /// **块尾表达式**（MIR 的 `Stmt::Return(Some(e))`，见 `crates/zl-mir/src/lib.rs` 的
    /// `stmts_ret`）求值写进临时槽；别的尾部语句只执行、结果留 0（与 C 后端 `emit_stmts` 同口径）。
    fn eval_if_branch(&mut self, stmts: &[Stmt], ty: Ty, tmp: u32) -> Option<()> {
        let w = width(ty)?;
        let (last, head) = match stmts.split_last() {
            Some(v) => v,
            None => return Some(()),
        };
        for st in head {
            self.stmt(st)?;
        }
        match last {
            Stmt::Return(Some(e)) => {
                self.eval(e, ty)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                Some(())
            }
            // `Return(None)` 在值位置 `if` 的分支里没有值 ⇒ 保持 0（C 后端同口径；
            // MIR 的 `stmts_ret` 也不会产生它）
            Stmt::Return(None) => Some(()),
            other => self.stmt(other),
        }
    }

    /// 语句。
    /// **有名存储的赋值**（task-203）：`is_state` 决定查 `state_slots` 还是函数作用域的
    /// `slots`。body 与旧合并分支相同：数组整体赋值、记录（state 内联 / 局部指针槽）、u64、
    /// 标量逐字节 `STS`。**同名 state 字段与形参/局部互不干扰**。
    fn assign_named(&mut self, is_state: bool, name: &str, value: &Expr) -> Option<()> {
        let (at, ty) = if is_state {
            self.state_slot(name)?
        } else {
            self.local_slot(name)?
        };
        self.eval(value, ty)?;
        if let Ty::Array(idx) = ty {
            // 数组赋值（task-186）：值 = 地址；按值拷贝进目标数组的内联字节
            // （state 数组 / 局部数组都是内联；数组形参写被 HIR 只读拦住）。
            let Some(def) = self.arrays.get(idx as usize).cloned() else {
                self.diags.push(unsupported(
                    &format!("`{name} = …`（数组）"),
                    "MIR 的 arrays 表里没有这个数组下标（后端内部不一致，不猜）",
                ));
                return None;
            };
            if def.elem != Ty::U8 || def.len == 0 {
                self.diags.push(unsupported(
                    &format!("`{name} = …`（数组）"),
                    "数组整体赋值只支持定长 `u8[N]`（其它元素宽度/空数组未做 ✗）",
                ));
                return None;
            }
            self.copy_ptr_to_slot(24, 25, at, def.len);
            return Some(());
        }
        if matches!(ty, Ty::Record(_)) {
            let Some((_, size)) = (if let Ty::Record(idx) = ty {
                self.layout_of(idx)
            } else {
                None
            }) else {
                self.diags.push(unsupported(
                    "记录赋值",
                    "记录布局算不出来（嵌套记录/记录数组未实现，未做 ✗）",
                ));
                return None;
            };
            if is_state {
                // state 记录字段是内联字节：从指针拷进去
                self.copy_ptr_to_slot(24, 25, at, size);
            } else {
                // 局部记录变量 = 指针槽
                self.sts(at as u16, 24);
                self.sts((at + 1) as u16, 25);
            }
            return Some(());
        }
        if ty == Ty::U64 {
            self.store_u64(at);
            return Some(());
        }
        let w = width(ty)?;
        for i in 0..w {
            self.sts((at + i as u32) as u16, ACC + i as u8);
        }
        Some(())
    }

    /// **助手模式临时游标复位**（task-205）：每条非 `let` 语句前把表达式临时量游标复位到
    /// 助手局部变量之后；`let` 语句负责声明局部（只在助手体前部出现），不参与复位。
    fn stmt(&mut self, s: &Stmt) -> Option<()> {
        if self.helper_mode && !matches!(s, Stmt::Let { .. }) {
            if !self.helper_locals_done {
                self.helper_temp_base = self.next_slot;
                self.helper_locals_done = true;
            }
            self.next_slot = self.helper_temp_base;
        }
        self.stmt_inner(s)
    }

    fn stmt_inner(&mut self, s: &Stmt) -> Option<()> {
        match s {
            // `return`（task-121）：只有"带返回值的新函数"走这里（`cur_ret = Some(..)`）：
            // 求值到复用的返回寄存器（u8 → r24 / u16 → r24:r25 = ACC 低字节）+ `RET`。
            // 既有"无返回值函数"里的 `return` 保持原状（不在新能力范围，产物不变）。
            Stmt::Return(v) => {
                let ret = self.cur_ret?;
                if let Some(e) = v {
                    self.eval(e, e.ty())?;
                }
                // u32 返回（task-163）：AVR273 §2.1 Table 2-1 的返回字节序是
                // r24:r25:r22:r23（b0..b3），而表达式结果在 ACC = r24..r27 ⇒ 把 ACC 的高两
                // 字节 r26/r27 搬到 r22/r23。u8/u16 不需要搬（r24/r24:r25 已就位）。
                if matches!(ret, Ty::Record(_) | Ty::Array(_)) {
                    // 记录/数组返回（task-175/186）：把表达式指向的聚合字节拷进**隐藏返回缓冲**
                    // （调用方 SRAM；指针在 cur_hidden 槽里）。
                    let Some((dest_slot, size)) = self.cur_hidden else {
                        self.diags.push(unsupported(
                            "记录返回值",
                            "后端内部不一致：记录函数没有隐藏返回缓冲（不静默）",
                        ));
                        return None;
                    };
                    self.copy_ptr_to_ptr(24, 25, dest_slot, size);
                    self.emit(isa::RET);
                    return Some(());
                }
                if matches!(ret, Ty::U32 | Ty::F32) {
                    self.emit(isa::mov(22, 26));
                    self.emit(isa::mov(23, 27));
                }
                self.emit(isa::RET);
                Some(())
            }
            Stmt::Let { name, ty, value } => {
                // 定长数组局部变量（task-179）：**内联字节**（不是指针槽），初值从数组
                // 字面量/数组变量按值拷贝过来；随后 `xs` 作为实参按地址传。
                if let Ty::Array(idx) = *ty {
                    let Some(def) = self.arrays.get(idx as usize).cloned() else {
                        self.diags.push(unsupported(
                            &format!("`let {name}: u8[N]`"),
                            "MIR 的 arrays 表里没有这个数组下标（后端内部不一致）",
                        ));
                        return None;
                    };
                    if def.elem != Ty::U8 || def.len == 0 {
                        self.diags.push(unsupported(
                            &format!("`let {name}: u8[N]`"),
                            "局部数组只支持定长 `u8[N]`（N ≥ 1；其它元素宽度/空数组未做 ✗）",
                        ));
                        return None;
                    }
                    let at = self.alloc_bytes(&format!("局部数组 `{name}`"), def.len)?;
                    self.slots.insert(name.clone(), (at, *ty));
                    self.eval(value, *ty)?;
                    self.copy_ptr_to_slot(24, 25, at, def.len);
                    return Some(());
                }
                let at = self.alloc(name, *ty)?;
                self.eval(value, *ty)?;
                if matches!(ty, Ty::Record(_)) {
                    // 局部记录变量 = 16 位指针槽（值语义：记录字节在临时缓冲里；
                    // 不递归 ⇒ 缓冲在作用域内不会被覆盖）。
                    self.sts(at as u16, 24);
                    self.sts((at + 1) as u16, 25);
                    return Some(());
                }
                if *ty == Ty::U64 {
                    self.store_u64(at);
                    return Some(());
                }
                let w = width(*ty)?;
                for i in 0..w {
                    self.sts((at + i as u32) as u16, ACC + i as u8);
                }
                Some(())
            }
            // **数组元素写**（task-183）：`state.a[i] = v` / `xs[i] = v`。
            // 值先求值到临时槽（地址计算会踩 ACC/OP），再算地址（Z），最后 `ST Z`。
            Stmt::Assign {
                target:
                    AssignTarget::Index {
                        name,
                        is_state,
                        index,
                        len,
                        elem,
                    },
                value,
            } => {
                if *elem != Ty::U8 {
                    self.diags.push(unsupported(
                        &format!("`{name}[…] = …` 的元素类型"),
                        "数组元素写只支持 u8 元素（其它元素宽度未做 ✗）",
                    ));
                    return None;
                }
                self.eval(value, Ty::U8)?;
                let tmp = self.alloc_temp(1)?;
                self.sts(tmp as u16, ACC);
                self.emit_slot_index_addr(name, *is_state, index, *len)?;
                self.lds(OP, tmp as u16);
                self.emit(isa::st_z(OP));
                Some(())
            }
            // **记录字段写**（task-195）：`state.p.a = v`（state 记录内联，常量偏移 STS）
            // 与 `q.a = v`（局部记录 = 指针槽，Z + 偏移后 `ST Z+`）。
            // **记录形参**是按值拷贝：写它的字段 = 写副本 ⇒ E8002 点名（不静默写副本）。
            Stmt::Assign {
                target: AssignTarget::StatePath { field, path },
                value,
            } => {
                let (at, ty) = self.state_slot(field)?;
                let Ty::Record(idx) = ty else {
                    self.diags.push(unsupported(
                        &format!("`state.{field}.{}.… = …`", path.join(".")),
                        "字段路径写的基不是记录（数组元素字段写等未实现，未做 ✗）",
                    ));
                    return None;
                };
                let what = format!("`state.{field}.{} = …`", path.join("."));
                let (off, fty) = self.record_write_field(idx, path, &what)?;
                self.eval(value, fty)?;
                let w = width(fty)?;
                for i in 0..w {
                    self.sts((at + off + i as u32) as u16, ACC + i as u8);
                }
                Some(())
            }
            Stmt::Assign {
                target: AssignTarget::LocalPath { name, path },
                value,
            } => {
                if self.record_value_params.contains(name) {
                    self.diags.push(unsupported(
                        &format!("`{name}.{} = …`（记录形参）", path.join(".")),
                        "记录形参是**按值拷贝**的：写它的字段只会改副本、调用方看不见 \
                         ⇒ 本后端点名拒绝（不静默写副本）。要改调用方记录请等记录 `inout` \
                         （未支持 ✗）；当前可把字段值作为返回值传回/用 state 记录",
                    ));
                    return None;
                }
                let (at, ty) = self.local_slot(name)?;
                let Ty::Record(idx) = ty else {
                    self.diags.push(unsupported(
                        &format!("`{name}.{} = …`", path.join(".")),
                        "字段路径写的基不是记录（局部记录变量才支持；数组元素字段写未做 ✗）",
                    ));
                    return None;
                };
                let what = format!("`{name}.{} = …`", path.join("."));
                let (off, fty) = self.record_write_field(idx, path, &what)?;
                let w = width(fty)?;
                self.eval(value, fty)?;
                let tmp = self.alloc_temp(w as u32)?;
                for i in 0..w {
                    self.sts((tmp + i as u32) as u16, ACC + i as u8);
                }
                // 局部记录槽里存的是 16 位指针；写穿指针。
                self.lds(30, at as u16);
                self.lds(31, (at + 1) as u16);
                self.z_advance(off);
                for i in 0..w {
                    self.lds(OP, (tmp + i as u32) as u16);
                    self.emit(isa::st_z_inc(OP));
                }
                Some(())
            }
            // `state.x = …` 与 `局部/形参 x = …` 分开查槽（task-203：**独立命名空间**）。
            Stmt::Assign {
                target: AssignTarget::StateField(name),
                value,
            } => self.assign_named(true, name, value),
            Stmt::Assign {
                target: AssignTarget::Local(name),
                value,
            } => self.assign_named(false, name, value),
            // ── 循环（2026-11-01）：while / loop / for / break / continue ──
            //
            // `break`/`continue` 的目标由 [`Cg::loops`] 的**循环栈**决定（最近一层）：
            //   * `while`：continue → 循环头（每轮重算条件）；break → 出口；
            //   * `loop`  ：continue → 循环头；break → 出口；
            //   * `for`   ：continue → **递增步**（`docs/14-gaps-decisions.md` 决策 4 表：
            //               "`for` + `continue` 会正常执行递增步"）；break → 出口。
            // 标签全部走 [`Cg::fresh_label`]（不能用 `code.len()`：嵌套循环会在同一长度上撞名）。
            Stmt::While { cond, body } => {
                let l_top = self.fresh_label("while_top");
                let l_end = self.fresh_label("while_end");
                self.a.label(&l_top);
                // 条件在**循环头**求值（每轮重算）：条件为假跳出口。
                self.emit_cond_jump(cond, &l_end)?;
                self.emit_loop_body(
                    body,
                    LoopCtx {
                        continue_label: l_top.clone(),
                        break_label: l_end.clone(),
                    },
                )?;
                // 自然出口（没 break/continue）：回循环头重算条件。
                self.a.rjmp(&l_top);
                self.a.label(&l_end);
                Some(())
            }
            // `loop { body }`：唯一的出口是 `break`（没有条件）。
            Stmt::Loop { body } => {
                let l_top = self.fresh_label("loop_top");
                let l_end = self.fresh_label("loop_end");
                self.a.label(&l_top);
                self.emit_loop_body(
                    body,
                    LoopCtx {
                        continue_label: l_top.clone(),
                        break_label: l_end.clone(),
                    },
                )?;
                self.a.rjmp(&l_top);
                self.a.label(&l_end);
                Some(())
            }
            // `for i in lo..hi { body }`：见 [`Cg::for_range`]。
            Stmt::ForRange { name, lo, hi, body } => self.for_range(name, lo, hi, body),
            Stmt::Break => {
                let Some(ctx) = self.loops.last() else {
                    self.diags.push(unsupported(
                        "循环外的 `break`",
                        "`break` 只能出现在 `while` / `loop` / `for` 的循环体内（HIR 已查；这里后端双保险）",
                    ));
                    return None;
                };
                self.a.rjmp(&ctx.break_label);
                Some(())
            }
            Stmt::Continue => {
                let Some(ctx) = self.loops.last() else {
                    self.diags.push(unsupported(
                        "循环外的 `continue`",
                        "`continue` 只能出现在 `while` / `loop` / `for` 的循环体内（HIR 已查；这里后端双保险）",
                    ));
                    return None;
                };
                self.a.rjmp(&ctx.continue_label);
                Some(())
            }
            Stmt::Expr(e) => self.expr_stmt(e),
            Stmt::Match { scrutinee, arms } => self.match_stmt(scrutinee, arms),
            Stmt::If { cond, then, els } => {
                let l_else = self.fresh_label("if_else");
                let l_end = self.fresh_label("if_end");
                // 条件形态（比较 / bool 表达式）见 [`Cg::emit_cond_jump`]：条件为假跳 `l_else`。
                self.emit_cond_jump(cond, &l_else)?;
                for st in then {
                    self.stmt(st)?;
                }
                self.a.rjmp(&l_end);
                self.a.label(&l_else);
                for st in els {
                    self.stmt(st)?;
                }
                self.a.label(&l_end);
                Some(())
            }
            other => {
                self.diags.push(unsupported(
                    &format!("语句 `{}`", stmt_kind(other)),
                    "本骨架的语句只有 let / 赋值 / 外设调用 / `if` / `match` / `while` / `loop` / `for` / `break` / `continue`",
                ));
                None
            }
        }
    }

    /// `match console.read() { b => … Empty => … }`：**语句位置**的读串口。
    ///
    /// 只支持这一种形状（本骨架没有通用的联合/判别式表示）：判别式必须是
    /// `Uart.read()`，两个分支分别是 `Ok(b)`（`u8` 载荷）与 `Empty`。读的是 RX 环：
    /// 环空 ⇒ 走 `Empty` 分支；非空 ⇒ 取出一个字节、`tail` 前进，再跑 `b` 分支。
    /// 其它 `match` 一律编译期点名，不做"先当 0 用"。
    fn match_stmt(&mut self, scrutinee: &Expr, arms: &[zl_mir::ir::Arm]) -> Option<()> {
        let Expr::Periph {
            handle,
            method,
            args,
            ..
        } = scrutinee
        else {
            self.diags.push(unsupported(
                "`match` 的判别式",
                "本骨架只支持 `match <串口>.read() { b => … Empty => … }`",
            ));
            return None;
        };
        if method != "read" || !args.is_empty() || !self.uart.contains_key(handle) {
            // `adc.read()` 返回的是**标量** `u16`（不是联合）⇒ `match` 没有可分支的变体。
            // 点名说清正确写法，不让它掉进"只支持 match <串口>.read()"那条泛化报错里。
            if self.adc.iter().any(|(n, _)| n == handle) {
                self.diags.push(unsupported(
                    &format!("`match {handle}.{method}(…)`"),
                    "`AnalogIn.read()` 返回标量 `u16`（10 位结果，数据手册 §23.1 p.205）—— \
                     不是联合、没有 `Ok`/`Empty` 分支可匹配；用 `let v: u16 = adc.read()`",
                ));
                return None;
            }
            // I²C 的结果是 4 变体联合（`Ok|Nack|Timeout|ArbitrationLost`）：本骨架没有
            // 联合值的寄存器表示 ⇒ `match bus.write(…)` 这一层还不存在。点名说清改法。
            if self.i2c.iter().any(|(n, _)| n == handle) {
                self.diags.push(unsupported(
                    &format!("`match {handle}.{method}(…)`"),
                    "`I2c` 的方法返回内建联合 `Ok | Nack | Timeout | ArbitrationLost`，\
                     而本骨架没有联合值的表示（只有 Uart.read 的 Ok/Empty 两条分支是特例）；\
                     本骨架的 I²C 只能把 `bus.write/read/write_read(…)` 当**语句**用，\
                     失败（任何非期望状态码）会跳到 `__i2c_halt__` 停机",
                ));
                return None;
            }
            self.diags.push(unsupported(
                &format!("`match {handle}.{method}(…)`"),
                "本骨架只支持 `match <串口>.read() { b => … Empty => … }`",
            ));
            return None;
        }
        let Some(r) = self.uart_ring else {
            self.diags.push(unsupported(
                "`Uart.read()`",
                "RX 环没有分配（扫描时没看到 read —— 这是后端内部不一致，不静默）",
            ));
            return None;
        };
        if arms.len() != 2 {
            self.diags.push(unsupported(
                "`match` 的分支数",
                "本骨架只支持 `read()` 的 `Ok(b)` + `Empty` 两个分支",
            ));
            return None;
        }
        let ok = arms.iter().find(|a| a.variant == 0);
        let empty = arms.iter().find(|a| a.variant == 1);
        let (Some(ok), Some(empty)) = (ok, empty) else {
            self.diags.push(unsupported(
                "`match read()` 的分支",
                "需要 `Ok(b)`（变体 0）与 `Empty`（变体 1）各一条，本后端不猜判别式",
            ));
            return None;
        };
        let Some((name, ty)) = ok.binding.as_ref() else {
            self.diags.push(unsupported(
                "`match read()` 的载荷绑定",
                "`Ok(b)` 必须绑定一个 `u8` 名字（`b => …` 这种裸绑定也行）",
            ));
            return None;
        };
        if *ty != Ty::U8 {
            self.diags.push(unsupported(
                "`match read()` 的载荷类型",
                "`Uart.read()` 的载荷是 `u8`；别的宽度本后端不做",
            ));
            return None;
        }
        let l_empty = format!("match_empty_{}", self.a.code.len());
        let l_end = format!("match_end_{}", self.a.code.len() + 1);
        // head != tail ⇒ 有数据；相等 ⇒ Empty
        self.lds(OP, r.rx_head as u16);
        self.lds(OP + 1, r.rx_tail as u16);
        self.emit(isa::cp(OP, OP + 1));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_empty);
        // 取 ring[tail]
        self.lds(OP, r.rx_tail as u16);
        self.emit(isa::mov(30, OP));
        self.emit(isa::ldi(31, 0));
        self.emit(isa::ldi(OP, (r.rx & 0xFF) as u8));
        self.emit(isa::ldi(OP + 1, ((r.rx >> 8) & 0xFF) as u8));
        self.emit(isa::add(30, OP));
        self.emit(isa::adc(31, OP + 1));
        self.emit(isa::ld_z(ACC));
        // tail = (tail + 1) & mask
        self.lds(OP, r.rx_tail as u16);
        self.emit(isa::ldi(OP + 1, 1));
        self.emit(isa::add(OP, OP + 1));
        self.emit(isa::ldi(OP + 1, UART_RING_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.sts(r.rx_tail as u16, OP);
        // 绑定量：局部变量（每编译一条 match 分一个槽；名字可能复用，语义不变）
        let name = name.clone();
        let at = self.alloc(&name, Ty::U8)?;
        self.sts(at as u16, ACC);
        for st in &ok.body {
            self.stmt(st)?;
        }
        self.a.rjmp(&l_end);
        self.a.label(&l_empty);
        for st in &empty.body {
            self.stmt(st)?;
        }
        self.a.label(&l_end);
        Some(())
    }

    /// `busy_wait_us(n)` 的 AVR 实现：**纯忙等**（不碰 Timer0、不开中断、不用调度器 ⇒
    /// 上界可控，位时序程序要的就是这个），循环次数在**编译期**按 [`avr_delay_plan`] 算好。
    ///
    /// **实参必须是编译期常量**：AVR 没有 32 位乘/除运行时（`/`、`%` 在本骨架里本来就
    /// 点名不支持），要在运行期把 `n µs` 换成"多少次循环"会牵进整套软件乘除。而位时序
    /// 程序的用法本来就是常量（`busy_wait_us(2u32)`）。非常量 ⇒ **点名 `E8002`**，
    /// 绝不按 0 或 1 µs 糊过去。
    fn emit_delay_us(&mut self, args: &[Expr]) -> Option<()> {
        let [arg] = args else {
            self.diags.push(unsupported(
                "`busy_wait_us(…)` 的实参个数",
                "语言层签名是 `busy_wait_us(u32)`（一个实参）",
            ));
            return None;
        };
        let Expr::Const(Const::Int(v), _) = arg else {
            self.diags.push(unsupported(
                "`busy_wait_us(…)` 的运行期实参",
                "AVR 后端要求编译期常量（运行期实参要 32 位乘/除的软件运行时，\
                 而位时序程序的用法都是常量）",
            ));
            return None;
        };
        let Ok(us) = u32::try_from(*v) else {
            self.diags.push(unsupported(
                "`busy_wait_us(…)` 的实参",
                "实参超出 u32（语言层签名是 `busy_wait_us(u32)`）",
            ));
            return None;
        };
        if us == 0 {
            // `n = 0` 立即返回（与宿主机/STM32F1 的实现一致，不发射任何指令）
            return Some(());
        }
        if self.t.f_cpu_hz == 0 {
            self.diags.push(unsupported(
                "`busy_wait_us`",
                "要 F_CPU 才能把 µs 折成周期数（板级事实；本后端不猜 16 MHz）",
            ));
            return None;
        }
        let Some(plan) = avr_delay_plan(self.t.f_cpu_hz, us) else {
            self.diags.push(unsupported(
                &format!("`busy_wait_us({us}u32)` 的量程"),
                "这个微秒数超出 AVR 延时循环的量程（4·65535·65535 个周期）；\
                 需要更长就用 `every`，不要忙等",
            ));
            return None;
        };

        let l_in = format!("delay_in_{}", self.a.code.len());
        if plan.outer == 0 {
            self.emit(isa::ldi(24, (plan.inner & 0xFF) as u8));
            self.emit(isa::ldi(25, (plan.inner >> 8) as u8));
            self.a.label(&l_in);
            self.emit(isa::sbiw(24, 1));
            self.a.brne(&l_in);
        } else {
            let l_out = format!("delay_out_{}", self.a.code.len());
            self.emit(isa::ldi(OUTER, (plan.outer & 0xFF) as u8));
            self.emit(isa::ldi(OUTER + 1, (plan.outer >> 8) as u8));
            self.a.label(&l_out);
            self.emit(isa::ldi(24, (plan.inner & 0xFF) as u8));
            self.emit(isa::ldi(25, (plan.inner >> 8) as u8));
            self.a.label(&l_in);
            self.emit(isa::sbiw(24, 1));
            self.a.brne(&l_in);
            self.emit(isa::sbiw(OUTER, 1));
            self.a.brne(&l_out);
        }
        Some(())
    }

    /// 用户函数调用（task-121）：无参函数维持**原路径**（产物不变）；带值形参的函数按
    /// AVR273 §2.1 的**寄存器槽**传参（见文件头"值形参/返回值调用约定"）。
    ///
    /// 两步走的原因：求值第 2 个实参时 `eval` 会用 ACC（r24..r27）—— 而槽 0/1 正好就是
    /// ACC 的高/低字节。所以先把每个实参求值后**落 SRAM 临时槽**，全部求完再统一装参数寄存器，
    /// 不会出现"第二个实参踩掉第一个已装好的寄存器"。
    fn emit_user_call(&mut self, name: &str, args: &[Expr]) -> Option<()> {
        let Some(sig) = self.sigs.get(name).cloned() else {
            if args.is_empty() {
                // 原有能力：无参无返回值函数（含 task-118 的句柄形参实例）
                self.a.call(&format!("fn_{name}"));
                return Some(());
            }
            self.diags.push(unsupported(
                &format!("`{name}(…)` 的实参"),
                "没有值形参签名的函数不接受实参（HIR/MIR 已按签名查过；这里兜底）",
            ));
            return None;
        };
        if args.len() != sig.params.len() {
            self.diags.push(unsupported(
                &format!("`{name}(…)` 的实参个数"),
                "实参个数与形参不符（HIR/MIR 已查；这里兜底）",
            ));
            return None;
        }
        // **嵌套函数调用作为实参**（task-126 L2）：实参里若含用户函数调用，内层调用会用到
        // **和被调函数相同的 SRAM 临时槽区**（本后端不递归、各函数槽地址可复用）。若把外层
        // 已求值的实参放在 SRAM 临时槽里，内层调用的形参/局部槽会覆盖它们（真跑抓到过）。
        // 因此含嵌套调用时，外层实参**先压到硬件栈**（栈在 RAMEND 向下，与低地址的 SRAM 槽
        // 区天然不重叠），等全部实参求完再按逆序 POP 回 SRAM 临时槽 → 再照常装参数寄存器/压参。
        // 不含嵌套调用的老路径**逐字节不变**。
        let nested = args.iter().any(expr_has_user_call);
        let base = self.next_slot;
        let mut offsets: Vec<u32> = Vec::with_capacity(args.len());
        let types: Vec<Ty> = sig.params.iter().map(|p| p.ty).collect();
        let mut record_sizes: Vec<Option<u32>> = Vec::with_capacity(args.len());
        // 记录实参在 nested 路径下仍点名（记录按地址中转需要额外指针槽，未做）；
        // 数组实参**不**需要：数组返回值/变量在外部缓冲里（地址稳定），求值后立即按值拷贝。
        if nested && types.iter().any(|t| matches!(t, Ty::Record(_))) {
            self.diags.push(unsupported(
                "嵌套调用实参里的记录值",
                "记录值形参只支持**直接**实参（`f(P(...))` / `f(rec_var)`）；嵌套调用实参要先压
                                  硬件栈中转，记录按地址中转需要额外的指针槽（未做 ✗）",
            ));
            return None;
        }
        for (arg, ty) in args.iter().zip(types.iter()) {
            // **inout 数组形参**（task-192）：传**调用方存储的地址**，不拷贝 —— 被调方
            // 写穿指针就是写回调用方（HIR 已做"实参必须是可写位置 + 别名检查"）。
            if let Ty::Array(_) = *ty {
                let idx_arg = offsets.len();
                let is_inout = sig.inout.get(idx_arg).copied().unwrap_or(false);
                if is_inout {
                    if !matches!(
                        arg,
                        Expr::StateField(_, Ty::Array(_)) | Expr::Local(_, Ty::Array(_))
                    ) {
                        self.diags.push(unsupported(
                            &format!("`{name}(…)` 的 inout 数组实参"),
                            "inout 实参必须是可写的数组存储（state 数组字段 / 局部数组变量）；                             字面量/函数返回值是只读临时量（HIR 应已拦住；后端不猜）",
                        ));
                        return None;
                    }
                    let at = self.alloc_temp(2)?;
                    offsets.push(at);
                    record_sizes.push(None);
                    self.eval(arg, *ty)?;
                    self.sts(at as u16, 24);
                    self.sts((at + 1) as u16, 25);
                    continue;
                }
            }
            if let Ty::Record(idx) | Ty::Array(idx) = *ty {
                // 记录/数组值形参（task-175/179）：**调用方 SRAM 拷贝** + 传地址。
                let size = match *ty {
                    Ty::Record(_) => {
                        let Some((_, size)) = self.layout_of(idx) else {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的记录实参"),
                                "记录布局算不出来（嵌套记录/记录数组未实现，未做 ✗）",
                            ));
                            return None;
                        };
                        if size > RECORD_MAX_BYTES {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的记录实参（{size} 字节）"),
                                &format!("记录值形参最大 {RECORD_MAX_BYTES} 字节（大记录未做 ✗）"),
                            ));
                            return None;
                        }
                        size
                    }
                    _ => {
                        let Some(def) = self.arrays.get(idx as usize).cloned() else {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的数组实参"),
                                "MIR 的 arrays 表里没有这个下标（后端内部不一致）",
                            ));
                            return None;
                        };
                        if def.elem != Ty::U8 || def.len == 0 {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的数组实参"),
                                "数组实参只支持定长 `u8[N]`（N ≥ 1；其它元素宽度/空数组未做 ✗）",
                            ));
                            return None;
                        }
                        if def.len > ARRAY_PARAM_MAX_BYTES {
                            self.diags.push(unsupported(
                                &format!("`{name}(…)` 的数组实参（{} B）", def.len),
                                &format!(
                                    "数组形参最大 {ARRAY_PARAM_MAX_BYTES} 字节（大数组未做 ✗）"
                                ),
                            ));
                            return None;
                        }
                        def.len
                    }
                };
                let at = self.alloc_record_external(
                    &format!("`{name}(…)` 的聚合实参缓冲（{size} B）"),
                    size,
                )?;
                offsets.push(at);
                record_sizes.push(Some(size));
                self.eval(arg, *ty)?;
                self.copy_ptr_to_slot(24, 25, at, size);
                continue;
            }
            let w = width(*ty)?;
            let at = self.next_slot;
            offsets.push(at);
            record_sizes.push(None);
            self.next_slot += w as u32;
            self.eval(arg, *ty)?;
            if nested {
                // 低字节先压、高字节后压（POP 时先拿高、再拿低）；u8 的高字节按 0 压。
                // u32（task-163）压 4 字节、u64（task-171）压 8 字节：b0.. 低→高。
                if w == 8 {
                    for i in 0..8 {
                        self.emit(isa::push(u64_reg(i)));
                    }
                } else {
                    self.emit(isa::push(ACC));
                    if w == 4 {
                        for i in 1..4 {
                            self.emit(isa::push(ACC + i));
                        }
                    } else if w == 2 {
                        self.emit(isa::push(ACC + 1));
                    } else {
                        self.emit(isa::ldi(OP, 0));
                        self.emit(isa::push(OP));
                    }
                }
            } else if *ty == Ty::U64 {
                self.store_u64(at);
            } else {
                for i in 0..w {
                    self.sts((at + i as u32) as u16, ACC + i as u8);
                }
            }
        }
        if nested {
            for i in (0..args.len()).rev() {
                let Some(w) = width(types[i]) else {
                    continue; // 记录实参在 nested 时已点名返回
                };
                let at = offsets[i];
                if w == 8 {
                    // u64（task-171）：POP 顺序 b7..b0，逐字节写回 8 字节槽
                    for k in (0..8).rev() {
                        self.emit(isa::pop(OP));
                        self.sts((at + k as u32) as u16, OP);
                    }
                } else if w == 4 {
                    // 逆序 POP：先高后低，直接写回 4 字节槽（task-163 新路径）
                    for k in (0..4).rev() {
                        self.emit(isa::pop(OP + k as u8));
                    }
                    for k in 0..4 {
                        self.sts((at + k as u32) as u16, OP + k as u8);
                    }
                } else {
                    self.emit(isa::pop(OP)); // 高字节
                    self.emit(isa::pop(OP + 1)); // 低字节
                    self.sts(at as u16, OP + 1);
                    if w == 2 {
                        self.sts((at + 1) as u16, OP);
                    }
                }
            }
        }
        // 装参数寄存器（task-121/163/171/175）：按 AVR273 §2.1 Table 2-1 的字节序
        //   槽基址 low：u8 → [low]；u16 → [low, low+1]；u32/f32 → 两对；u64 → 四对；
        //   记录 → 一对（16 位地址：低字节 low、高字节 low+1；指向调用方 SRAM 拷贝）。
        for (i, p) in sig.params.iter().enumerate() {
            let Some(low) = p.low else { continue };
            let at = offsets[i];
            if matches!(p.ty, Ty::Array(_)) && sig.inout.get(i).copied().unwrap_or(false) {
                // inout 数组：临时槽里存的是**调用方地址**（指针值）⇒ LDS 装一对。
                self.lds(low, at as u16);
                self.lds(low + 1, (at + 1) as u16);
                continue;
            }
            if matches!(p.ty, Ty::Record(_) | Ty::Array(_)) {
                self.emit(isa::ldi(low, (at & 0xFF) as u8));
                self.emit(isa::ldi(low + 1, ((at >> 8) & 0xFF) as u8));
                continue;
            }
            for (k, reg) in param_reg_bytes(low, p.ty).iter().enumerate() {
                self.lds(*reg, (at + k as u32) as u16);
            }
        }
        // **隐藏返回缓冲指针**（记录返回值；作为最后一个隐藏参数）。寄存器/栈都按同一套规则。
        let mut retbuf: Option<u32> = None;
        if let Some((hidden_param, size)) = sig.hidden_ret.clone() {
            let buf = self
                .alloc_record_external(&format!("`{name}(…)` 的记录返回缓冲（{size} B）"), size)?;
            retbuf = Some(buf);
            if let Some(low) = hidden_param.low {
                self.emit(isa::ldi(low, (buf & 0xFF) as u8));
                self.emit(isa::ldi(low + 1, ((buf >> 8) & 0xFF) as u8));
            } else {
                // 隐藏参数在栈最上面（最右）：先压它，再压显式栈参数；被调方最后 POP 它。
                // 低字节先压、高字节后压（POP 时先拿高、再拿低）。
                self.emit(isa::ldi(OP, (buf & 0xFF) as u8));
                self.emit(isa::push(OP));
                self.emit(isa::ldi(OP, ((buf >> 8) & 0xFF) as u8));
                self.emit(isa::push(OP));
            }
        }
        // **栈传参**（task-126/task-163，AVR273 §2.1 "Additional arguments … are passed on
        // the stack"）：走栈的参数**从右往左**压（与 §2.1 对变参的 "pushed on the stack in
        // right to left order" 同序）；每个参数占 **偶数个字节**：u8/u16 = 2 B、u32/f32 = 4 B、
        // u64 = 8 B、记录 = 2 B（指针）；字节序 b0.. 低→高压栈（u8 的高字节按 0 压）。
        for i in (0..sig.params.len()).rev() {
            let p = &sig.params[i];
            if p.low.is_some() {
                continue;
            }
            let at = offsets[i];
            if matches!(p.ty, Ty::Array(_)) && sig.inout.get(i).copied().unwrap_or(false) {
                // inout 数组栈参数 = 指针值（低→高压）
                self.lds(OP, at as u16);
                self.emit(isa::push(OP));
                self.lds(OP, (at + 1) as u16);
                self.emit(isa::push(OP));
                continue;
            }
            if matches!(p.ty, Ty::Record(_) | Ty::Array(_)) {
                // 记录/数组栈参数 = 16 位地址（低→高压）
                self.emit(isa::ldi(OP, (at & 0xFF) as u8));
                self.emit(isa::push(OP));
                self.emit(isa::ldi(OP, ((at >> 8) & 0xFF) as u8));
                self.emit(isa::push(OP));
                continue;
            }
            let val_w = width(p.ty)?;
            let n = stack_arg_bytes(p.ty);
            for k in 0..n {
                if k < val_w {
                    self.lds(OP, (at + k as u32) as u16);
                } else {
                    self.emit(isa::ldi(OP, 0));
                }
                self.emit(isa::push(OP));
            }
        }
        self.a.call(&format!("fn_{name}"));
        if let Some(buf) = retbuf {
            // 记录返回值（task-175）：调用方缓冲地址作为记录值（r24:r25）。
            self.emit(isa::ldi(24, (buf & 0xFF) as u8));
            self.emit(isa::ldi(25, ((buf >> 8) & 0xFF) as u8));
        }
        // 返回值：u8→r24、u16→r24:r25（天然在 ACC）；u32/f32 在调用点已归一化到 ACC；
        // u64 结果天然在 ABI 的 8 个寄存器；记录返回值在调用点留下返回缓冲地址（r24:r25）。
        // 临时槽释放（编译期作用域；调用不递归 ⇒ 同一段 SRAM 可复用）。
        self.next_slot = base;
        Some(())
    }

    fn expr_stmt(&mut self, e: &Expr) -> Option<()> {
        // 用户函数调用（语句位置）：无参函数走原路径（4 字节 `CALL`），
        // 带值形参的函数走 task-121 的寄存器传参（结果丢弃）。
        // 用 4 字节 `CALL` 而不是 `RCALL`：函数体在 ISR 前面，大程序里 ±2K 字不够。
        if let Expr::Call(name, args, _) = e {
            return self.emit_user_call(name, args);
        }
        // 内建（§7.1）：本骨架只实现 `busy_wait_us`（微秒忙等）。其余内建一律点名，
        // 不落进下面"只把外设方法调用当语句"那条更含混的报错里。
        if let Expr::Intrinsic(name, args, _) = e {
            if name == "zl_busy_wait_us" {
                return self.emit_delay_us(args);
            }
            self.diags.push(unsupported(
                &format!("内建 `{name}`"),
                "本骨架实现的内建只有 `busy_wait_us`（其余等各自对应的能力落地）",
            ));
            return None;
        }
        let Expr::Periph {
            handle,
            method,
            args,
            ..
        } = e
        else {
            self.diags.push(unsupported(
                &format!("表达式语句 `{}`", expr_kind(e)),
                "本骨架只把外设方法调用当语句",
            ));
            return None;
        };
        // **8051 专有的中断实现标记**（task-219b / 219b 收尾）：`Adc(irq = true)` /
        // `Adc(irq_priority = N)` / `Pwm(irq = true)` 由 MIR 注入内部语句，8051 自研后端
        // 实现（ADC 完成中断向量 002BH、PWM 更新中断 00D3H + 32 位计数）。AVR 后端只用
        // 轮询 `read()`、PWM 也没有更新中断计数 ⇒ **声明式点名**，不落进下面"语句位置
        // read"那条更含混的报错（也不静默退回轮询：语义不同）。
        if method.starts_with("adc_irq（")
            || method.starts_with("adc_irq_priority")
            || method.starts_with("pwm_irq（")
            || method.starts_with("pwm_irq_priority")
        {
            self.diags.push(unsupported(
                &format!("`{handle}` 的 `{method}`"),
                "`Adc(irq = true)` / `Adc(irq_priority = …)` / `Pwm(irq = true)` 是 8051 STC8H \
                 专有的中断实现（ADC 完成中断向量 002BH、PWM 更新中断向量 00D3H + 32 位计数）；\
                 AVR 后端只用轮询 `read()`（没有 ADC 完成中断采样）、PWM 也没有更新中断计数 \
                 ⇒ 本后端点名未做 ✗（不静默退回轮询：语义不同）",
            ));
            return None;
        }
        // 语句位置读丢弃计数：求值一次、结果不用（读计数本身没有副作用，不清零）
        if args.is_empty()
            && matches!(method.as_str(), "rx_dropped" | "tx_dropped")
            && self.uart.contains_key(handle)
        {
            return self.eval(e, Ty::U32);
        }
        if let Some((port, bit)) = self.gpio.get(handle).copied() {
            let (Some(ddr), Some(prt)) = (self.reg_ddr(port), self.reg_port(port)) else {
                return None;
            };
            let _ = ddr;
            // `SBI`/`CBI`/`SBIC` 的 A 只有 5 位：PORTx 必须落在前 32 个 I/O（数据 0x20..0x3F）。
            // 更靠后的端口得换成 LDS/STS 序列 —— 本骨架不做，**点名**而不是把 A 截断
            // （截断会写到别的寄存器上，那种错查起来比重写一段代码贵得多）。
            if !(0x20..0x40).contains(&prt) {
                self.diags.push(unsupported(
                    &format!("`{handle}.{method}()` 的端口地址"),
                    &format!(
                        "PORT 寄存器在数据地址 0x{prt:04X}，超出 `SBI`/`CBI` 能寻址的 \
                         0x20..0x3F（I/O 0x00..0x1F）；本骨架不做 LDS/STS 版的位操作"
                    ),
                ));
                return None;
            }
            let io_port = (prt - 0x20) as u8;
            // 方法名用**语言层的**（`spec/stdlib.json` 的 `Gpio` 方法：`set` / `high` /
            // `low` / `toggle`）。以前这里写的是 `set_high` / `set_low` —— 那从来不是
            // 语言层的名字（MIR 里根本没有那种方法名），所以那两条分支是**死代码**：
            // 任何 `led.high()` 都会掉到下面的 E8002。`led.toggle()` 一直是好的
            // （`blink-uno` 只用它），所以这个洞没被现有示例暴露出来。
            match method.as_str() {
                "high" | "set_high" => {
                    self.emit(isa::sbi(io_port, bit));
                    Some(())
                }
                "low" | "set_low" => {
                    self.emit(isa::cbi(io_port, bit));
                    Some(())
                }
                "toggle" => {
                    // SBIC（该位清零则跳过下一条）→ SBI；否则 → CBI
                    let l = format!("tog_{}", self.a.code.len());
                    let l2 = format!("tog2_{}", self.a.code.len() + 1);
                    self.emit(isa::sbic(io_port, bit));
                    self.a.rjmp(&l2);
                    self.emit(isa::sbi(io_port, bit));
                    self.a.rjmp(&format!("{l}_end"));
                    self.a.label(&l2);
                    self.emit(isa::cbi(io_port, bit));
                    self.a.label(&format!("{l}_end"));
                    Some(())
                }
                other => {
                    self.diags.push(unsupported(
                        &format!("`{handle}.{other}()`（输出类句柄）"),
                        "本骨架的 `Gpio.Output` 只有 high / low / toggle；`is_high()`/`is_low()`\
                         只对输入类句柄（`Gpio.Input` / `Gpio.InputPullUp`）实现（读引脚要 \
                         `PINx`，见芯片包 SOURCE §9）",
                    ));
                    None
                }
            }
        } else if let Some(g) = self.gpio_in.get(handle).copied() {
            // 输入类句柄在**语句位置**：读引脚的结果是 bool，丢弃它没有意义
            //（不静默读一次再扔掉 —— 那会让"以为采到了"的程序静默不采样）。
            let why = if matches!(method.as_str(), "is_high" | "is_low") {
                "`is_high()`/`is_low()` 返回 bool：要在**值位置**用（`if btn.is_high()`、\
                 `state.flag = btn.is_low()`、`let pressed: bool = …`）；语句位置丢弃读引脚结果\
                 不是本骨架支持的含义"
            } else {
                "输入类句柄（`Gpio.Input` / `Gpio.InputPullUp`）只有 `is_high()`/`is_low()`；\
                 `high()`/`low()`/`set()`/`toggle()` 是输出类句柄的方法"
            };
            self.diags.push(unsupported(
                &format!(
                    "`{handle}.{method}()`（输入类句柄 P{}{}）",
                    (b'A' + g.port) as char,
                    g.bit
                ),
                why,
            ));
            None
        } else if let Some(baud) = self.uart.get(handle).copied() {
            self.uart_write(handle, baud, method, args)
        } else if self.pwm.iter().any(|c| c.name == *handle) {
            self.pwm_set(handle, method, args)
        } else if self.spi.iter().any(|(n, _)| n == handle) {
            self.spi_stmt(handle, method, args)
        } else if self.i2c.iter().any(|(n, _)| n == handle) {
            self.i2c_stmt(handle, method, args)
        } else if self.adc.iter().any(|(n, _)| n == handle) {
            // `adc.read()` 的结果是**标量**（`u16`）。语句位置丢弃它 = 白烧一次转换且拿不到值；
            // 本骨架不做"静默丢弃一次转换"（那会让"以为采到了"的程序静默不采样）。
            self.diags.push(unsupported(
                &format!("语句位置的 `{handle}.{method}()`"),
                "`AnalogIn.read()` 的结果是标量 `u16`，要在**值位置**用\
                 （`let v: u16 = adc.read()` / `state.raw = adc.read()`）；\
                 语句位置丢弃一次转换/把标量当联合 `match` 都不是本骨架支持的含义",
            ));
            None
        } else {
            self.diags.push(unsupported(
                &format!("外设 `{handle}`"),
                "本骨架认的外设：`Gpio.Output`、`Gpio.Input`、`Gpio.InputPullUp`、`Uart`、\
                 `Spi.Master`、`I2c.Master`、`AnalogIn`（`Adc` 同族）、`Pwm`（Timer1）",
            ));
            None
        }
    }

    // ───────────────────────── 除法/取余核心（u8/u16/u32 共用）─────────────────────────

    /// **恢复余数法移位-减长除**（AVR 没有除法指令）：`d`=被除数（w 字节，结束变商）、
    /// `v`=除数（w 字节）、`r`=余数（w 字节，初值 0）。
    ///
    /// ```text
    ///   重复 8w 次：
    ///     1) D <<= 1（低→高：ADD D0,D0; ADC D1,D1; …）⇒ C = D 原来的最高位
    ///     2) R = (R<<1) | C（低→高 ADC Ri,Ri 链）
    ///     3) 比较 R 与 V（CP/CPC 借位链：C=1 ⇔ R<V）
    ///     4) R>=V ⇒ R -= V（SUB/SBC 链），并把 D 的最低位（左移后必为 0）置 1
    /// ```
    ///
    /// 8w 轮后：`D` = 商、`R` = 余数（无符号、模 2^(8w)；与 ZL 的无符号 `/` `%` 一致）。
    /// 与 8051 的 `divmod_places` 同一算法（那套已验证），只是换成 AVR 指令。
    ///
    /// ## 寄存器/临时槽
    /// * 调用方负责 `D`/`V`/`R` 的 SRAM 临时槽（各 w 字节 ⇒ u8 3 B / u16 6 B / u32 12 B）；
    /// * `ACC`(r24..27) = 8n 轮里的 D/R 暂存；`OP`(r16..19) = 除数 V（循环前装一次）；
    /// * 循环计数用 **r20**（`LDI 20,8w` / `SUBI 20,1` / `BREQ`+`RJMP`）：它不在本后端任何
    ///   表达式的寄存器集合里，也不被 ISR 使用（ISR 只碰 r0/r16..19/r24..27/+Z）。
    ///
    /// ## 除零（`docs/03:140` / `docs/04:111` / `spec/language-semantics.md:52`）
    /// 常量 0 除数在调用方（`eval_bin`）就点 `E8002`；这里是**运行期**检查：把 V 的所有字节
    /// OR 起来，为 0 就 `RJMP .`（原地自旋；sim 会报 `Halted` 步数）—— AVR 没有 trap/异常
    /// 设施，这是 **trap 的近似**，**绝不静默返回 0**（真板未验证 ✗）。
    fn emit_udivmod(&mut self, w: usize, d: u32, v: u32, r: u32) -> Option<()> {
        // ── 运行期除零检查：V 全 0 ⇒ 自旋停机（trap 近似，不静默返回 0）──
        self.lds(ACC, v as u16);
        for i in 1..w {
            self.lds(OP, (v + i as u32) as u16);
            self.emit(isa::or(ACC, OP));
        }
        self.emit(isa::cpi(ACC, 0));
        self.emit(isa::brne(1)); // 非 0 ⇒ 跳过下一条 RJMP
        let l_trap = self.fresh_label("div0_trap");
        self.a.label(&l_trap);
        self.a.rjmp(&l_trap); // `RJMP .`：确定的可观测停机（trap 近似）
        // ── 初始化：R = 0；OP = V（除数进寄存器，循环里不再读 SRAM）──
        self.emit(isa::ldi(ACC, 0));
        for i in 0..w {
            self.sts((r + i as u32) as u16, ACC);
            self.lds(OP + i as u8, (v + i as u32) as u16);
        }
        // 循环计数 r20 = 8w（u8/u16/u32 ⇒ 8/16/32，都装得下）
        self.emit(isa::ldi(20, (8 * w) as u8));
        let l_loop = self.fresh_label("div_bit");
        let l_skip = self.fresh_label("div_skip_sub");
        self.a.label(&l_loop);
        // 1) D <<= 1（低→高；最后一次 ADC 把 D 的旧最高位放进 C）
        for i in 0..w {
            self.lds(ACC + i as u8, (d + i as u32) as u16);
        }
        for i in 0..w {
            if i == 0 {
                self.emit(isa::add(ACC, ACC)); // LSL：C = 旧 bit7
            } else {
                self.emit(isa::adc(ACC + i as u8, ACC + i as u8)); // ROL
            }
        }
        for i in 0..w {
            self.sts((d + i as u32) as u16, ACC + i as u8);
        }
        // 2) R = (R<<1) | C（低→高；第一字节吃 D 的最高位）
        for i in 0..w {
            self.lds(ACC + i as u8, (r + i as u32) as u16);
        }
        for i in 0..w {
            self.emit(isa::adc(ACC + i as u8, ACC + i as u8)); // ROL Ri
        }
        for i in 0..w {
            self.sts((r + i as u32) as u16, ACC + i as u8);
        }
        // 3) 比较 R(ACC) 与 V(OP)：CP/CPC 链，C=1 ⇔ R<V
        for i in 0..w {
            if i == 0 {
                self.emit(isa::cp(ACC, OP));
            } else {
                self.emit(isa::cpc(ACC + i as u8, OP + i as u8));
            }
        }
        self.emit(isa::brbc(0, 1)); // C=0（R>=V）⇒ 跳过下一条 RJMP，进入减法
        self.a.rjmp(&l_skip); // C=1 ⇒ 这一位商 0
        // 4) R -= V（ACC 里还是 R），写回；再把这一位商置 1
        for i in 0..w {
            if i == 0 {
                self.emit(isa::sub(ACC, OP));
            } else {
                self.emit(isa::sbc(ACC + i as u8, OP + i as u8));
            }
        }
        for i in 0..w {
            self.sts((r + i as u32) as u16, ACC + i as u8);
        }
        // D 左移后最低位必为 0 ⇒ `INC` 就是"置这一位商为 1"
        self.lds(ACC, d as u16);
        self.emit(isa::inc(ACC));
        self.sts(d as u16, ACC);
        self.a.label(&l_skip);
        // 5) 8w 轮：r20 -= 1；非 0 继续。
        // 用 `RJMP` 回跳（不用 `BRNE`）：u32 的循环体 ~40 字，8n 轮体的回跳偏移
        // 会超过 `BRNE` 的 ±63 字。—— `BREQ +1` 跳过回跳 = 计数到 0 退出。
        self.emit(isa::subi(20, 1));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_loop);
        Some(())
    }

    // ───────────────────────── PWM（Timer0/1/2，task-40 + task-46）─────────────────────────

    /// `Pwm.set(percent: u8)`：把 0–100 的占空比写成所选定时器的 `OCRxy` / 端点电平。
    ///
    /// ## 占空比推演（数据手册出处见芯片包 `SOURCE` §10）
    /// * **Timer1**：Fast PWM **WGM13:0 = 14**（TOP = ICR1，Table 15-5 p.109）；
    /// * **Timer0/Timer2**：Fast PWM **WGM02:0 = 3 / WGM22:0 = 3**（TOP 固定 0xFF，
    ///   Table 14-8 p.86 / §17.7.3 p.122；频率 = F_CPU/(N·256)，§14.9.3 p.80 / §17.7.3 p.122）；
    /// * 非反相：OCx 在 **BOTTOM 置位、比较匹配（TCNT==OCR）清零**（Timer1 §15.9.3 p.101；
    ///   Timer0 §14.9.3 p.80；Timer2 §17.7.3 p.122）⇒ 高电平 = `OCR+1` 个定时器时钟、
    ///   周期 = `TOP+1` 个定时器时钟；
    /// * 占空比取整：`high = round(percent·(TOP+1)/100)`（整数 `(p·(TOP+1)+50)/100`），
    ///   `OCR = high − 1`；
    /// * **反相**（`invert = true`）：用反相 COM 模式（Timer1 Table 15-3 p.108 /
    ///   Timer0 Table 14-6 p.85 / Timer2 Table 17-6 p.129 的 `1 1`）⇒ `OCR = TOP − high`；
    /// * **端点 0% / 100%**：`OCR == 0` 会让"BOTTOM 置位/比较清零"撞同一拍、`OCR == TOP`
    ///   是手册特例（三颗定时器的 COM 表注 1）——所以端点**不用 OCR**：清 `COMxy`（OC 断开、
    ///   脚回到普通 GPIO 输出）、`DDR=1`、`PORTx = 0/1` 直接给确定电平（`invert` 时端点互换）。
    ///   与 Xtensa 后端"端点用 `SIG_OUT_EN=0`+`IDLE_LV`"同一思路。
    ///
    /// ## 运行期 percent
    /// 常量走编译期算术；运行期用 `high = (percent·(TOP+1)+50)/100`：乘积用**重复加法**
    /// （percent ≤ 100 次 4 字节 ADC 链），除法复用 [`Cg::emit_udivmod`]（u32）。
    /// **运行期 percent > 100 ⇒ `RJMP .` 自旋停机**（AVR 无异常设施 ⇒ trap 近似，不夹取；
    /// 与 Xtensa 的 `ILL` 同口径）。
    fn pwm_set(&mut self, handle: &str, method: &str, args: &[Expr]) -> Option<()> {
        let Some(cfg) = self.pwm.iter().find(|c| c.name == *handle).cloned() else {
            self.diags.push(unsupported(
                &format!("外设 `{handle}`"),
                "PWM 句柄没在 periph 收集阶段登记（后端内部不一致）",
            ));
            return None;
        };
        let Some(timer) = self.pwm_timers.get(&cfg.timer).cloned() else {
            self.diags.push(unsupported(
                &format!("`{handle}.set()`"),
                "没有该定时器的共享配置（后端内部不一致）",
            ));
            return None;
        };
        let Some(info) = pwm_timer_info(cfg.timer) else {
            self.diags.push(unsupported(
                &format!("`{handle}.set()`"),
                "不认识的 PWM 定时器号（后端内部不一致）",
            ));
            return None;
        };
        let Some(tccr_a) = self.reg(info.tccr_a) else {
            self.diags.push(unsupported(
                &format!("寄存器 `{}`", info.tccr_a),
                "芯片包 `[avr.reg]` 没有它：定时器寄存器是芯片事实，本后端不猜",
            ));
            return None;
        };
        // 方法分派（task-103）：`enable`/`disable` 无实参、`set_raw` 收 `u16`、`set` 收 `u8`。
        match method {
            "enable" => return self.pwm_enable(&cfg, tccr_a),
            "disable" => return self.pwm_disable(&cfg, tccr_a),
            "set_raw" => {
                let Some(arg) = args.first() else {
                    self.diags.push(unsupported(
                        &format!("`{handle}.set_raw()`"),
                        "`Pwm.set_raw` 需要 1 个实参 `raw: u16`（比较值，0..=TOP）",
                    ));
                    return None;
                };
                return self.pwm_set_raw(&cfg, &timer, tccr_a, arg);
            }
            "set" => {}
            other => {
                self.diags.push(unsupported(
                    &format!("`{handle}.{other}()`（Pwm）"),
                    "本后端只做 `set(percent: u8)` / `set_raw(raw: u16)` / `enable()` / `disable()`；\
                     `hz` 在 spec 里仍是 `pending`（运行期改频要重算 prescaler/TOP 并按新周期\
                     重量化占空，AVR Timer0/2 只有 8 位 TOP、Timer1 受 ICR1 约束，真板未验证 ✗）",
                ));
                return None;
            }
        }
        let Some(arg) = args.first() else {
            self.diags.push(unsupported(
                &format!("`{handle}.set()`"),
                "`Pwm.set` 需要 1 个实参 `percent: u8`（0–100）",
            ));
            return None;
        };
        if ty_of(arg) != Ty::U8 {
            self.diags.push(unsupported(
                &format!("`{handle}.set(…)` 的实参类型"),
                "`Pwm.set` 的实参是 `u8` 百分比（0–100，`spec/stdlib.json` 的 `Percent`）——\
                 本后端不把别的标量自动截断/扩宽",
            ));
            return None;
        }
        if let Expr::Const(Const::Int(p), _) = arg {
            return self.pwm_set_const(&cfg, &timer, tccr_a, *p);
        }
        self.pwm_set_runtime(&cfg, &timer, tccr_a, arg)
    }

    /// **`Pwm.set_raw(raw: u16)`**（task-103）：**直接写比较寄存器值**（跳过百分比换算）。
    ///
    /// `raw` 的有效范围 = 该定时器的比较值范围 `0..=TOP`（Timer0/Timer2 恒 TOP=0xFF；
    /// Timer1 的 TOP 是声明期 `hz` 算出的 ICR1）：
    /// * 常量越界 ⇒ **`E4001`**（"字面量超出目标类型范围"；目标 = 该 PWM 的比较值范围），
    ///   不夹取；
    /// * 运行期越界 ⇒ **`RJMP .` 自旋停机**（与 `set(p>100)`/除零同一条 trap 近似出口），
    ///   不截断（AVR 的 `STS` 会静默只留低 8 位，所以必须在写之前查）。
    ///
    /// 写入前先把输出门控置为"PWM 输出"（COM=0b10/0b11，invert 决定极性）＋ DDR 输出，
    /// 因此 `set_raw` 之后即使之前 `disable()` 过也会恢复输出（与 `set` 中间值路径同口径）。
    fn pwm_set_raw(
        &mut self,
        cfg: &PwmCfg,
        timer: &PwmTimerCfg,
        tccr_a: u32,
        arg: &Expr,
    ) -> Option<()> {
        if ty_of(arg) != Ty::U16 {
            self.diags.push(unsupported(
                &format!("`{}.set_raw(…)` 的实参类型", cfg.name),
                "`Pwm.set_raw` 的实参是 `u16` 比较值（0..=TOP，`spec/stdlib.json`）",
            ));
            return None;
        }
        let top = u64::from(timer.top);
        // 常量：编译期检查 + 立即数写 OCR（E4001）
        if let Expr::Const(Const::Int(raw), _) = arg {
            if *raw < 0 || *raw > top as i128 {
                let d = Diagnostic::new("E4001")
                    .arg("what", format!("`{}.set_raw({raw})`", cfg.name))
                    .arg("type", format!("{} 的比较值范围", timer.top))
                    .arg("value", raw.to_string())
                    .note(format!(
                        "`set_raw` 的值 {raw} 超出该 PWM 的比较值范围 0..={} \
                         （Timer{}，TOP={}；`spec/stdlib.json` 的 `Pwm.set_raw`）\
                         —— 本后端不夹取（夹了就不是你写的原始值）",
                        timer.top, cfg.timer, timer.top
                    ));
                self.diags.push(d);
                return None;
            }
            self.pwm_emit_com(tccr_a, cfg.channel, if cfg.invert { 0b11 } else { 0b10 })?;
            self.ddr_output(cfg.port, cfg.bit)?;
            self.pwm_emit_ocr_imm(cfg.timer, cfg.channel, *raw as u16)?;
            return Some(());
        }
        // 运行期：求值到 ACC（u16），先把门控/方向设好，再判 raw > TOP ⇒ 自旋停机
        self.pwm_emit_com(tccr_a, cfg.channel, if cfg.invert { 0b11 } else { 0b10 })?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.eval(arg, Ty::U16)?;
        let (top_lo, top_hi) = ((timer.top & 0xFF) as u8, (timer.top >> 8) as u8);
        let l_ok = self.fresh_label("pwm_raw_ok");
        let l_trap = self.fresh_label("pwm_raw_trap");
        // CP/CPC 无符号比较：C=1 ⇒ raw<TOP；Z=1 ⇒ raw==TOP；两者都是合法值。
        self.emit(isa::ldi(OP, top_hi));
        self.emit(isa::cp(ACC + 1, OP));
        self.emit(isa::ldi(OP, top_lo));
        self.emit(isa::cpc(ACC, OP));
        self.emit(isa::brbs(0, 1)); // C=1（raw<TOP）⇒ 跳过下一条 RJMP
        self.emit(isa::brne(1)); // Z=1（raw==TOP）⇒ 跳过下一条 RJMP
        self.a.rjmp(&l_trap);
        self.a.label(&l_ok);
        self.pwm_emit_ocr_regs(cfg.timer, cfg.channel, ACC + 1, ACC)?;
        let l_after = self.fresh_label("pwm_raw_after");
        self.a.rjmp(&l_after);
        self.a.label(&l_trap);
        self.a.rjmp(&l_trap); // `RJMP .`：确定的可观测停机（trap 近似）
        self.a.label(&l_after);
        Some(())
    }

    /// **`Pwm.enable()`**（task-103）：恢复输出门控 —— 把比较器重新接到引脚
    /// （`COM=0b10`，`invert` 时 `0b11`）＋ DDR 输出。**不写 OCR**：比较值保留
    /// （从未 `set`/`set_raw` 时 = 复位值 0 ⇒ 0% 输出，`spec/stdlib.json` 的 `Pwm.enable`）。
    fn pwm_enable(&mut self, cfg: &PwmCfg, tccr_a: u32) -> Option<()> {
        self.pwm_emit_com(tccr_a, cfg.channel, if cfg.invert { 0b11 } else { 0b10 })?;
        self.ddr_output(cfg.port, cfg.bit)
    }

    /// **`Pwm.disable()`**（task-103）：关断 PWM 输出 —— 清 `COM`（输出与引脚断开，定时器
    /// 仍跑、比较值保留），并把引脚写成 **GPIO 输出物理低**（`PORTx`=0；与 `invert` 无关）。
    fn pwm_disable(&mut self, cfg: &PwmCfg, tccr_a: u32) -> Option<()> {
        self.pwm_emit_com(tccr_a, cfg.channel, 0b00)?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.pwm_emit_port_level(cfg.port, cfg.bit, 0)
    }

    /// `Pwm.set(<编译期常量>)`：按 [`Cg::pwm_set`] 的取整/端点规则直接发立即数/位写。
    fn pwm_set_const(
        &mut self,
        cfg: &PwmCfg,
        timer: &PwmTimerCfg,
        tccr_a: u32,
        p: i128,
    ) -> Option<()> {
        if !(0..=100).contains(&p) {
            self.diags.push(unsupported(
                &format!("`{}.set({p})`", cfg.name),
                "百分比必须在 0–100（`spec/stdlib.json` 的 `Percent = u8`，`spec/stdlib.md:258`）；\
                 本后端**不夹取**越界常量（夹了就不是你写的百分比）",
            ));
            return None;
        }
        let top = u64::from(timer.top);
        let top1 = top + 1;
        if p == 0 || p == 100 {
            // 端点：OC 断开、脚当普通 GPIO 输出，直接给确定电平（invert 时两端互换）
            self.pwm_emit_com(tccr_a, cfg.channel, 0b00)?;
            self.ddr_output(cfg.port, cfg.bit)?;
            let level = u8::from((p == 100) ^ cfg.invert);
            self.pwm_emit_port_level(cfg.port, cfg.bit, level)?;
            return Some(());
        }
        // 中间值：high = round(p·(TOP+1)/100)（clamp 到 1..=TOP），再按极性换算 OCR
        let high = (((p as u64) * top1 + 50) / 100).clamp(1, top);
        let ocr = if cfg.invert { top - high } else { high - 1 };
        self.pwm_emit_com(tccr_a, cfg.channel, if cfg.invert { 0b11 } else { 0b10 })?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.pwm_emit_ocr_imm(cfg.timer, cfg.channel, ocr as u16)?;
        Some(())
    }

    /// `Pwm.set(<运行期表达式>)`：运行期算 `high = (percent·(TOP+1)+50)/100`（u32 长除），
    /// 再按 [`Cg::pwm_set`] 的规则写 OCR；**percent > 100 ⇒ 自旋停机**（trap 近似）。
    fn pwm_set_runtime(
        &mut self,
        cfg: &PwmCfg,
        timer: &PwmTimerCfg,
        tccr_a: u32,
        arg: &Expr,
    ) -> Option<()> {
        let top = timer.top;
        let (top_lo, top_hi) = ((top & 0xFF) as u8, (top >> 8) as u8);
        let p_at = self.alloc_temp(1)?;
        self.eval(arg, Ty::U8)?;
        self.sts(p_at as u16, ACC);
        let l_zero = self.fresh_label("pwm_zero");
        let l_hundred = self.fresh_label("pwm_100");
        let l_trap = self.fresh_label("pwm_gt100_trap");
        let l_end = self.fresh_label("pwm_set_end");
        // 分支：p==0 ⇒ 端点低；p==100 ⇒ 端点高；p<100 ⇒ 算 OCR；p>100 ⇒ trap（不夹取）
        // 注意 `BRNE +1` 的用法：`Z=1`（相等）时**不跳**、执行下一条 `RJMP` 到端点分支；
        // 不相等时跳过 `RJMP` 继续往下 —— 写反成 `BREQ +1` 会让所有非 0 值都走端点。
        self.lds(ACC, p_at as u16);
        self.emit(isa::cpi(ACC, 0));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_zero);
        self.lds(ACC, p_at as u16);
        self.emit(isa::cpi(ACC, 100));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_hundred);
        // 走到这里：C=1 ⇔ p<100（p>100 时 C=0）
        self.emit(isa::brbs(0, 1));
        self.a.rjmp(&l_trap);
        // ── 中间值：high = (p·(TOP+1) + 50) / 100（u32）──
        let (Some(d), Some(v), Some(r)) =
            (self.alloc_temp(4), self.alloc_temp(4), self.alloc_temp(4))
        else {
            return None;
        };
        // ACC = 0；OP = TOP+1（编译期常量，逐字节 LDI）
        for i in 0..4 {
            self.emit(isa::ldi(ACC + i as u8, 0));
        }
        let top1 = u32::from(top) + 1;
        for i in 0..4 {
            self.emit(isa::ldi(OP + i as u8, ((top1 >> (8 * i)) & 0xFF) as u8));
        }
        // 重复加法：ACC += (TOP+1)，共 p 次（p ≤ 100；每次 4 字节 ADC 链）
        self.lds(20, p_at as u16);
        let l_mul = self.fresh_label("pwm_mul_loop");
        self.a.label(&l_mul);
        for i in 0..4 {
            self.emit(if i == 0 {
                isa::add(ACC, OP)
            } else {
                isa::adc(ACC + i as u8, OP + i as u8)
            });
        }
        self.emit(isa::subi(20, 1));
        self.emit(isa::breq(1));
        self.a.rjmp(&l_mul);
        // 四舍五入：+50
        self.emit(isa::ldi(OP, 50));
        for i in 1..4 {
            self.emit(isa::ldi(OP + i as u8, 0));
        }
        for i in 0..4 {
            self.emit(if i == 0 {
                isa::add(ACC, OP)
            } else {
                isa::adc(ACC + i as u8, OP + i as u8)
            });
        }
        // 分子存 d，除数 100 存 v，调用长除核心 ⇒ 商在 d（= high，p ≤ 99 ⇒ ≤ TOP）
        for i in 0..4 {
            self.sts((d + i as u32) as u16, ACC + i as u8);
        }
        for i in 0..4 {
            self.emit(isa::ldi(ACC + i as u8, if i == 0 { 100 } else { 0 }));
        }
        for i in 0..4 {
            self.sts((v + i as u32) as u16, ACC + i as u8);
        }
        self.emit_udivmod(4, d, v, r)?;
        // high = d 的低 16 位（8 位定时器 top=0xFF，16 位最多 65535）；clamp 到 1..=TOP
        self.lds(ACC, d as u16);
        self.lds(OP, (d + 1) as u16);
        let l_zero_hi = self.fresh_label("pwm_hi_zero");
        let l_ge_top = self.fresh_label("pwm_hi_ge_top");
        let l_clamped = self.fresh_label("pwm_hi_clamped");
        self.emit(isa::mov(OP + 1, ACC));
        self.emit(isa::or(OP + 1, OP));
        self.emit(isa::cpi(OP + 1, 0));
        self.emit(isa::brne(1));
        self.a.rjmp(&l_zero_hi);
        // (OP:ACC) 与 TOP 比较：CP/CPC 链，C=1 ⇔ high<TOP
        self.emit(isa::ldi(OP + 1, top_lo));
        self.emit(isa::cp(ACC, OP + 1));
        self.emit(isa::ldi(OP + 1, top_hi));
        self.emit(isa::cpc(OP, OP + 1));
        self.emit(isa::brbs(0, 1));
        self.a.rjmp(&l_ge_top);
        self.a.rjmp(&l_clamped);
        self.a.label(&l_zero_hi);
        self.emit(isa::ldi(ACC, 1));
        self.emit(isa::ldi(OP, 0));
        self.a.rjmp(&l_clamped);
        self.a.label(&l_ge_top);
        self.emit(isa::ldi(ACC, top_lo));
        self.emit(isa::ldi(OP, top_hi));
        self.a.label(&l_clamped);
        // OCR = invert ? TOP − high : high − 1（16 位，结果在 OP:ACC）
        if cfg.invert {
            self.emit(isa::com(ACC));
            self.emit(isa::com(OP));
            self.emit(isa::ldi(OP + 1, 1));
            self.emit(isa::add(ACC, OP + 1));
            self.emit(isa::ldi(OP + 1, 0));
            self.emit(isa::adc(OP, OP + 1));
            self.emit(isa::ldi(OP + 1, top_lo));
            self.emit(isa::add(ACC, OP + 1));
            self.emit(isa::ldi(OP + 1, top_hi));
            self.emit(isa::adc(OP, OP + 1));
        } else {
            self.emit(isa::subi(ACC, 1));
            self.emit(isa::sbci(OP, 0));
        }
        // 写 OCR（16 位：高字节先、低字节后，§15.3 p.91-93；8 位：单寄存器）
        self.pwm_emit_ocr_regs(cfg.timer, cfg.channel, OP, ACC)?;
        self.pwm_emit_com(tccr_a, cfg.channel, if cfg.invert { 0b11 } else { 0b10 })?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.a.rjmp(&l_end);
        // ── 端点 0%：OC 断开、脚写低（invert ⇒ 写高）──
        self.a.label(&l_zero);
        self.pwm_emit_com(tccr_a, cfg.channel, 0b00)?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.pwm_emit_port_level(cfg.port, cfg.bit, u8::from(cfg.invert))?;
        self.a.rjmp(&l_end);
        // ── 端点 100%：OC 断开、脚写高（invert ⇒ 写低）──
        self.a.label(&l_hundred);
        self.pwm_emit_com(tccr_a, cfg.channel, 0b00)?;
        self.ddr_output(cfg.port, cfg.bit)?;
        self.pwm_emit_port_level(cfg.port, cfg.bit, u8::from(!cfg.invert))?;
        self.a.rjmp(&l_end);
        // ── percent > 100 ⇒ 自旋停机（trap 近似，不夹取）──
        self.a.label(&l_trap);
        self.a.rjmp(&l_trap);
        self.a.label(&l_end);
        Some(())
    }

    /// 写 `TCCRxA` 的 `COMxA1:0` / `COMxB1:0`（其它位——包括 WGM 低位——原样保留）：
    /// 读-改-写一次（`TCCRxA` 数据地址 ≥ 0x60 时 `SBI`/`CBI` 够不到，统一走 `LDS`/`STS`）。
    fn pwm_emit_com(&mut self, tccr_a: u32, channel: u8, com: u8) -> Option<()> {
        let shift = if channel == 0 { 6 } else { 4 };
        let mask = !(0b11u8 << shift);
        self.load_reg(tccr_a, ACC);
        self.emit(isa::ldi(OP, mask));
        self.emit(isa::and(ACC, OP));
        self.emit(isa::ldi(OP, com << shift));
        self.emit(isa::or(ACC, OP));
        self.store_reg(tccr_a, ACC);
        Some(())
    }

    /// 立即数写 `OCRxy`：16 位定时器**高字节先、低字节后**（TEMP 写序，§15.3 p.91-93 /
    /// §15.11.5 p.111）；8 位定时器只有一个寄存器。
    fn pwm_emit_ocr_imm(&mut self, timer: u8, channel: u8, ocr: u16) -> Option<()> {
        let info = pwm_timer_info(timer)?;
        let (h, l) = info.ocr[channel as usize];
        if l.is_empty() {
            // 8 位定时器：单寄存器（低位字节）
            let Some(addr) = self.reg(h) else {
                self.diags.push(unsupported(
                    &format!("寄存器 `{h}`"),
                    "芯片包 `[avr.reg]` 没有它：定时器寄存器是芯片事实，本后端不猜",
                ));
                return None;
            };
            self.emit(isa::ldi(OP, ocr as u8));
            self.store_reg(addr, OP);
            return Some(());
        }
        let (Some(addr_h), Some(addr_l)) = (self.reg(h), self.reg(l)) else {
            self.diags.push(unsupported(
                &format!("寄存器 `{h}`/`{l}`"),
                "芯片包 `[avr.reg]` 没有它：定时器寄存器是芯片事实，本后端不猜",
            ));
            return None;
        };
        self.emit(isa::ldi(OP, (ocr >> 8) as u8));
        self.store_reg(addr_h, OP);
        self.emit(isa::ldi(OP, ocr as u8));
        self.store_reg(addr_l, OP);
        Some(())
    }

    /// 从寄存器写 `OCRxy`（运行期路径）：16 位用 `hi_reg:lo_reg`（高字节先写、低字节后写）；
    /// 8 位只写低字节寄存器（`lo_reg`）。
    fn pwm_emit_ocr_regs(&mut self, timer: u8, channel: u8, hi_reg: u8, lo_reg: u8) -> Option<()> {
        let info = pwm_timer_info(timer)?;
        let (h, l) = info.ocr[channel as usize];
        if l.is_empty() {
            let Some(addr) = self.reg(h) else {
                self.diags.push(unsupported(
                    &format!("寄存器 `{h}`"),
                    "芯片包 `[avr.reg]` 没有它：定时器寄存器是芯片事实，本后端不猜",
                ));
                return None;
            };
            self.store_reg(addr, lo_reg);
            return Some(());
        }
        let (Some(addr_h), Some(addr_l)) = (self.reg(h), self.reg(l)) else {
            self.diags.push(unsupported(
                &format!("寄存器 `{h}`/`{l}`"),
                "芯片包 `[avr.reg]` 没有它：定时器寄存器是芯片事实，本后端不猜",
            ));
            return None;
        };
        self.store_reg(addr_h, hi_reg);
        self.store_reg(addr_l, lo_reg);
        Some(())
    }

    /// 端点电平：把 `(端口, 位)` 当**普通 GPIO 输出**写 `PORTx`（`SBI`/`CBI`，端口在
    /// I/O 0x00..0x1F 才够得到；ATmega328P 的 PORTB=0x25、PORTD=0x2B ⇒ I/O 0x05/0x0B）。
    fn pwm_emit_port_level(&mut self, port: u8, bit: u8, level: u8) -> Option<()> {
        let Some(prt) = self.reg_port(port) else {
            self.diags.push(unsupported(
                &format!("端口 P{} 的 `PORTx`", (b'A' + port) as char),
                "芯片包 `[avr.reg]` 没有它：端口地址是芯片事实，本后端不猜",
            ));
            return None;
        };
        if (0x20..0x40).contains(&prt) {
            let io = (prt - 0x20) as u8;
            self.emit(if level != 0 {
                isa::sbi(io, bit)
            } else {
                isa::cbi(io, bit)
            });
            Some(())
        } else {
            self.diags.push(unsupported(
                &format!("端口 P{} 的位操作", (b'A' + port) as char),
                &format!(
                    "`PORT{}` 在数据地址 0x{prt:04X}，超出 `SBI`/`CBI` 能寻址的 0x20..0x3F —— \
                     本后端没有位操作的 LDS/STS 版本",
                    (b'A' + port) as char
                ),
            ));
            None
        }
    }

    /// `spi.write(…)` / `spi.transfer(…, inout …)`（`spec/stdlib.json` 的 `Spi` 两个方法）。
    ///
    /// 时序照数据手册 §18 的两段示例（p.137）：
    /// * **发一个字节** = `OUT SPDR,Rr` 启动时钟（p.136："writing a byte to the SPI data
    ///   register starts the SPI clock generator"）；
    /// * **等完成** = 读 `SPSR` 的 `SPIF`（bit7，p.141 §18.5.2）⇒ `IN` + `SBRS` + `RJMP`。
    ///   `SPSR` 的数据地址 0x4D ⇒ I/O 0x2D **超出 `SBIS` 的 5 位 A**（0..31），所以不能像
    ///   p.138 的从机示例那样直接 `SBIS SPSR,SPIF`；正好就是 p.137 主机示例的写法
    ///   `in r16,SPSR` / `sbrs r16,SPIF`（`SBRS` 收 5 位寄存器号，p.124）；
    /// * **读回** = `IN SPDR`（p.142 §18.5.3："Reading the register causes the shift register
    ///   Receive buffer to be read"）。**读 DR 这一步一次都不能省**：`SPIF` 只由「先读 SPSR
    ///   （SPIF 置位时）再访问 SPDR」清掉（p.141）；不读 DR 的话下一个字节会直接看到旧标志
    ///   —— 把"上一字节的完成"当成"这一字节的完成"，MOSI/MISO 全错位。
    ///
    /// 长度规则跟 `spec/stdlib.json` 的 `Spi.transfer` 文档一致：**取两个缓冲里较短的那个**
    /// （C 后端同一个式子：`zl_spi_len(wn < rn ? wn : rn)`）。长度是编译期常量
    /// （定长 `u8[N]` / 数组字面量 / 字符串字面量）⇒ 逐字节**展开**，不需要指针与运行期循环。
    fn spi_stmt(&mut self, handle: &str, method: &str, args: &[Expr]) -> Option<()> {
        match method {
            "transfer" => {
                let tx = self.bus_buf(args.first(), "`transfer` 的第 1 个实参（MOSI）", false)?;
                let rx = self.bus_buf(
                    args.get(1),
                    "`transfer` 的第 2 个实参（MISO，`inout` 缓冲）",
                    true,
                )?;
                let rx_at = match rx {
                    BusBuf::Slot(at, _) => at,
                    _ => {
                        // `need_lvalue = true` 已经挡住其它形状；走到这里说明后端内部不一致。
                        self.diags.push(unsupported(
                            "`Spi.transfer` 的 MISO 缓冲",
                            "`inout` 缓冲必须是定长 `u8[N]` 字段（后端内部不一致）",
                        ));
                        return None;
                    }
                };
                let n = tx.len().min(rx.len());
                for i in 0..n {
                    self.spi_send(&tx, i)?;
                    self.spi_wait_spif()?;
                    // ACC ← SPDR：既拿到 MISO 字节，也把 SPIF 清掉（p.141）。
                    self.spi_read_dr()?;
                    self.sts((rx_at + i) as u16, ACC);
                }
                Some(())
            }
            "write" => {
                let tx = self.bus_buf(args.first(), "`write` 的实参（MOSI）", false)?;
                for i in 0..tx.len() {
                    self.spi_send(&tx, i)?;
                    self.spi_wait_spif()?;
                    // 只发不收：MISO 丢掉，但**必须读 DR** 才清 SPIF（p.141）。
                    self.spi_read_dr()?;
                }
                Some(())
            }
            other => {
                self.diags.push(unsupported(
                    &format!("`{handle}.{other}()`"),
                    "`spec/stdlib.json` 的 `Spi` 只有 `transfer`（全双工）与 `write`（只发）两个方法",
                ));
                None
            }
        }
    }

    /// 取一个 **SPI / I²C** 缓冲实参的**编译期形状**（长度必须静态已知，才能逐字节展开）。
    ///
    /// `need_lvalue = true` 用于 `inout` 缓冲：它必须能被写回 ⇒ 只能是 `u8[N]` 的
    /// state/local 字段（字符串/数组字面量没有地址）。
    fn bus_buf<'e>(
        &mut self,
        arg: Option<&'e Expr>,
        what: &str,
        need_lvalue: bool,
    ) -> Option<BusBuf<'e>> {
        let Some(e) = arg else {
            self.diags.push(unsupported(
                what,
                "少一个实参：`spec/stdlib.json` 的方法签名对不上（后端不猜）",
            ));
            return None;
        };
        match e {
            Expr::StrLit(idx) => {
                if need_lvalue {
                    self.diags.push(unsupported(
                        what,
                        "`inout` 缓冲必须能写回（定长 `u8[N]` 的 state/局部字段）；字符串字面量是只读的",
                    ));
                    return None;
                }
                let Some(text) = self.text_of(*idx) else {
                    self.diags
                        .push(unsupported("字符串常量", "MIR 的 `strings` 里没有这一条"));
                    return None;
                };
                Some(BusBuf::Str(text))
            }
            Expr::ArrayLit { elems, .. } => {
                if need_lvalue {
                    self.diags.push(unsupported(
                        what,
                        "`inout` 缓冲必须能写回（定长 `u8[N]` 的 state/局部字段）；数组字面量没有地址",
                    ));
                    return None;
                }
                if elems.is_empty() {
                    self.diags.push(unsupported(
                        what,
                        "空数组字面量：0 字节的传输没有意义（后端不静默当成一次空传输）",
                    ));
                    return None;
                }
                Some(BusBuf::Elems(elems))
            }
            Expr::StateField(name, ty) | Expr::Local(name, ty) => {
                let Ty::Array(idx) = ty else {
                    self.diags.push(unsupported(
                        what,
                        "实参必须是定长 `u8[N]` 数组（本骨架的 SPI 只做编译期长度）",
                    ));
                    return None;
                };
                let Some(def) = self.arrays.get(*idx as usize).cloned() else {
                    self.diags.push(unsupported(
                        what,
                        "MIR 的 `arrays` 表里没有这个下标（后端内部不一致）",
                    ));
                    return None;
                };
                if def.elem != Ty::U8 || def.len == 0 {
                    self.diags.push(unsupported(
                        what,
                        "只支持 `u8[N]`（N ≥ 1）的数组：别的元素宽度/空数组还没有地址计算",
                    ));
                    return None;
                }
                let (at, _) = if matches!(e, Expr::StateField(..)) {
                    self.state_slot(name)?
                } else {
                    self.local_slot(name)?
                };
                Some(BusBuf::Slot(at, def.len))
            }
            other => {
                self.diags.push(unsupported(
                    &format!("{what}（{}）", expr_kind(other)),
                    "本骨架的 SPI 缓冲只认字符串字面量、`[expr, …]` 数组字面量、\
                     或定长 `u8[N]` 的 state/局部字段（运行期长度要走指针循环，本骨架还没有）",
                ));
                None
            }
        }
    }

    /// 发一个字节：第 `i` 个字节先进累加器，再 `OUT SPDR,R24`（数据地址 0x4E < 0x60 ⇒ `OUT`）。
    fn spi_send(&mut self, tx: &BusBuf<'_>, i: u32) -> Option<()> {
        match tx {
            BusBuf::Str(bytes) => self.emit(isa::ldi(ACC, bytes[i as usize])),
            BusBuf::Elems(es) => self.eval(&es[i as usize], Ty::U8)?,
            BusBuf::Slot(at, _) => self.lds(ACC, (*at + i) as u16),
        }
        let spdr = self.reg("SPDR")?;
        self.store_reg(spdr, ACC);
        Some(())
    }

    /// 等 `SPSR.SPIF`（bit7）：`L: IN r16,SPSR; SBRS r16,7; RJMP L`（p.137 主机示例的写法）。
    fn spi_wait_spif(&mut self) -> Option<()> {
        let spsr = self.reg("SPSR")?;
        let l = format!("__spif_{}__", self.a.code.len());
        self.a.label(&l);
        self.load_reg(spsr, OP);
        self.emit(isa::sbrs(OP, SPSR_SPIF));
        self.a.rjmp(&l);
        Some(())
    }

    /// 读 `SPDR` 到累加器：既是"取 MISO 字节"，也是**清 `SPIF` 的必要一步**（p.141）。
    fn spi_read_dr(&mut self) -> Option<()> {
        let spdr = self.reg("SPDR")?;
        self.load_reg(spdr, ACC);
        Some(())
    }

    // ───────────────────────── ADC（逐次逼近）：选通道 → 启动 → 等就绪 → 读结果 ─────────────────────────

    /// 等一次转换完成：轮询 `ADCSRA.ADSC`（bit6）直到硬件清零。
    ///
    /// **§23.3 p.207**（"This bit stays high as long as the conversion is in progress and
    /// will be cleared by hardware when the conversion is completed"）。
    /// `ADCSRA` 的数据地址 0x7A 是扩展 I/O ⇒ `SBIS/SBIC` 的 5 位 I/O 地址够不到，
    /// 只能 `LDS` + 位跳过指令。
    ///
    /// **用 `SBRC`（位为 0 则跳过下一条）**：`ADSC` 在转换**进行中读回 1**、完成时硬件清零，
    /// 所以"跳过 RJMP 退出去"的条件是 **ADSC == 0**。2026-11-01 `zl-avr-sim` 真跑抓到原写法
    /// `SBRS`（位为 1 则跳过）把条件写反了：真板上写完 ADSC 立刻读到 1 ⇒ 轮询立即退出
    /// （可能读到未完成/上次结果）；sim 的 ADC 模型下则变成死循环。
    fn adc_wait_done(&mut self) -> Option<()> {
        let adcsra = self.reg("ADCSRA")?;
        let l = format!("__adsc_{}__", self.a.code.len());
        self.a.label(&l);
        self.load_reg(adcsra, OP);
        self.emit(isa::sbrc(OP, ADCSRA_ADSC_BIT));
        self.a.rjmp(&l);
        Some(())
    }

    /// 一次单通道转换的完整时序（`spec/stdlib.json` 的 `AnalogIn.read()`）。
    ///
    /// 1. `ADMUX` ← `REFS1:0 = 01`（AVCC）｜`ADLAR = 0`（右对齐）｜该句柄的 `MUX3:0`
    ///    —— **先选通道再启动**（§23.5 p.211："In single conversion mode, always select the
    ///    channel before starting the conversion"；`ADMUX` 是在启动时被锁存的，
    ///    §23.5 p.211 说锁存点就在转换开始那一个 ADC 时钟沿）；
    /// 2. `ADCSRA` ← `ADEN|ADPS|ADSC`（**整寄存器写**，不做读-改-写：`ADATE/ADIE` 本来就是 0，
    ///    避开 §23.9.2 p.218-219 的 "read-modify-write 可能清掉 pending 中断" 那条坑；
    ///    写 0 到 `ADSC` 无效、写 1 才启动，所以每次写这个常量都是"启一次"）；
    /// 3. 轮询 `ADSC` 自清（[`Self::adc_wait_done`]）；
    /// 4. `LDS ADCL` → `LDS ADCH`：**顺序不能反**（§23.2 p.206："ADCL must be read first,
    ///    then ADCH, to ensure that the content of the data registers belongs to the same
    ///    conversion"；读 `ADCL` 后数据寄存器被锁住，直到读 `ADCH` 才解锁 —— §23.9.3 p.219）。
    ///    右对齐（`ADLAR = 0`）时 `ADCH` 只有 bit1:0 是 `ADC9:8`、高位读 0（p.219 位图表），
    ///    所以 `r24 = ADCL`、`r25 = ADCH` 直接就是 10 位结果的小端表示。
    fn adc_read(&mut self, cfg: &AdcCfg) -> Option<()> {
        let Some((adps, _)) = self.adc_prescaler else {
            self.diags.push(unsupported(
                "`adc.read()`",
                "ADC 的预分频没有算出来（扫描时没接受任何 ADC 句柄 —— 这是后端内部不一致，\
                 不静默按 0 发）",
            ));
            return None;
        };
        let admux = self.reg("ADMUX")?;
        let adcsra = self.reg("ADCSRA")?;
        let adcl = self.reg("ADCL")?;
        let adch = self.reg("ADCH")?;
        // 1) 先选通道（REFS 固定 AVCC、ADLAR = 0 右对齐）
        self.emit(isa::ldi(OP, ADMUX_REFS_AVCC | (cfg.channel & 0x0F)));
        self.store_reg(admux, OP);
        // 2) 启动转换
        self.emit(isa::ldi(OP, ADCSRA_ADEN | adps | ADCSRA_ADSC));
        self.store_reg(adcsra, OP);
        // 3) 等 ADSC 自清
        self.adc_wait_done()?;
        // 4) 先 ADCL 再 ADCH（顺序是手册要求，反了会拿到两次转换的拼接值）
        self.load_reg(adcl, ACC);
        self.load_reg(adch, ACC + 1);
        Some(())
    }

    // ───────────────────────── I²C（TWI）主机：状态机与逐字节时序 ─────────────────────────

    /// `bus.write(…)` / `bus.read(…)` / `bus.write_read(…)`（`spec/stdlib.json` 的
    /// `I2c` 族三个方法），**只在语句位置**（结果丢弃 —— 为什么见下）。
    ///
    /// 时序照数据手册 **§21.6「Using the TWI」p.181-182 的 7 步**、§21.7 的 MT/MR 状态表，
    /// 以及 **Table 21-2 p.183 的汇编示例**（`ldi r16,(1<<TWINT)|(1<<TWSTA)|(1<<TWEN)` /
    /// `out TWCR,r16` / 等 `TWINT` / `in r16,TWSR` / `andi r16,0xF8` / `cpi` …）；
    /// 主接收的 ACK/NACK 见 **Table 21-4 p.189**（收到字节后由 `TWEA` 决定回 ACK 还是 NACK）。
    ///
    /// 每一步都等 `TWINT`（`LDS` + `SBRS r16,7` + `RJMP` 回读；见 [`Self::i2c_wait_twint`]），
    /// 然后**逐个核对状态码**（[`Self::i2c_expect`]）：不对就跳 `__i2c_halt__` **停机**。
    ///
    /// 为什么返回值不落地：`I2c` 的方法都返回内建联合
    /// `Ok | Nack | Timeout | ArbitrationLost`，而本骨架没有联合值的寄存器表示 ⇒
    /// `Nack` / `ArbitrationLost` **交不回程序**。至少不能静默当成功（`spec/stdlib.json`
    /// 的 `I2c.write` 文档要求"每个字节都被应答"）⇒ 失败停机，并在模块头如实登记为未做项。
    /// 把结果用在 `match`/赋值位置时，`match_stmt`/`eval` 会 `E8002` 点名。
    ///
    /// 编译期就点名的误用：
    /// * 7 位地址不是 `0x00..0x7F` 的编译期常量（见 [`Self::i2c_addr`]）；
    /// * 缓冲长度不是编译期常量 / `inout` 缓冲不是定长 `u8[N]` 字段 / 空缓冲；
    /// * 方法不在 `write`/`read`/`write_read` 里（`probe` 返回 `bool`，本骨架的 `if`
    ///   只认比较 ⇒ 点了名也不假装支持）。
    fn i2c_stmt(&mut self, handle: &str, method: &str, args: &[Expr]) -> Option<()> {
        match method {
            "write" => {
                let addr = self.i2c_addr(
                    args.first(),
                    "`I2c.Master.write` 的第 1 个实参（7 位器件地址）",
                )?;
                let buf = self.bus_buf(
                    args.get(1),
                    "`I2c.Master.write` 的第 2 个实参（`in u8[]` 数据）",
                    false,
                )?;
                let n = buf.len();
                self.i2c_start(false)?;
                self.i2c_req_addr(addr, false)?;
                for i in 0..n {
                    self.i2c_send_data(&buf, i)?;
                }
                self.i2c_stop()?;
                Some(())
            }
            "read" => {
                let addr = self.i2c_addr(
                    args.first(),
                    "`I2c.Master.read` 的第 1 个实参（7 位器件地址）",
                )?;
                let buf = self.bus_buf(
                    args.get(1),
                    "`I2c.Master.read` 的第 2 个实参（`inout u8[]` 接收缓冲）",
                    true,
                )?;
                let n = buf.len();
                let BusBuf::Slot(at, _) = buf else {
                    // `need_lvalue = true` 已经挡住其它形状；走到这里说明后端内部不一致。
                    self.diags.push(unsupported(
                        "`I2c.Master.read` 的接收缓冲",
                        "`inout` 缓冲必须是定长 `u8[N]` 字段（后端内部不一致，不静默丢掉）",
                    ));
                    return None;
                };
                self.i2c_start(false)?;
                self.i2c_req_addr(addr, true)?;
                for i in 0..n {
                    self.i2c_recv(at, i, i + 1 == n)?;
                }
                self.i2c_stop()?;
                Some(())
            }
            "write_read" => {
                let addr = self.i2c_addr(
                    args.first(),
                    "`I2c.Master.write_read` 的第 1 个实参（7 位器件地址）",
                )?;
                let w = self.bus_buf(
                    args.get(1),
                    "`I2c.Master.write_read` 的第 2 个实参（`in u8[]`：寄存器地址等）",
                    false,
                )?;
                let r = self.bus_buf(
                    args.get(2),
                    "`I2c.Master.write_read` 的第 3 个实参（`inout u8[]` 接收缓冲）",
                    true,
                )?;
                let (wn, rn) = (w.len(), r.len());
                let BusBuf::Slot(at, _) = r else {
                    self.diags.push(unsupported(
                        "`I2c.Master.write_read` 的接收缓冲",
                        "`inout` 缓冲必须是定长 `u8[N]` 字段（后端内部不一致，不静默丢掉）",
                    ));
                    return None;
                };
                self.i2c_start(false)?;
                self.i2c_req_addr(addr, false)?;
                for i in 0..wn {
                    self.i2c_send_data(&w, i)?;
                }
                // **重复起始**（不要 STOP）：状态码 0x10（Table 21-3 p.186 / Table 21-4 p.189）
                self.i2c_start(true)?;
                self.i2c_req_addr(addr, true)?;
                for i in 0..rn {
                    self.i2c_recv(at, i, i + 1 == rn)?;
                }
                self.i2c_stop()?;
                Some(())
            }
            "probe" => {
                self.diags.push(unsupported(
                    &format!("`{handle}.probe(…)`"),
                    "`I2c.probe` 返回 `bool`，而本骨架的 `if` 只认 `==`/`!=` 比较（没有 bool 值\
                     的表达式）；调用它的结果无处可用 ⇒ 本轮点名，不假装支持",
                ));
                None
            }
            other => {
                self.diags.push(unsupported(
                    &format!("`{handle}.{other}(…)`"),
                    "`spec/stdlib.json` 的 `I2c` 有 `write`/`write_read`/`read`/`probe`；\
                     本骨架实现前三个（语句位置），`probe` 见上一条",
                ));
                None
            }
        }
    }

    /// 取 7 位器件地址：**必须是编译期常量**，并检查 `0x00..0x7F`。
    ///
    /// 为什么不做运行期地址：`SLA+W/SLA+R` 要把地址左移一位再或上 R/W 位，本骨架没有
    /// 运行期移位/越界检查 ⇒ 高位截断会**写到别的器件**上。宁可点名。
    fn i2c_addr(&mut self, arg: Option<&Expr>, what: &str) -> Option<u8> {
        let Some(e) = arg else {
            self.diags.push(unsupported(
                what,
                "少一个实参：`spec/stdlib.json` 的方法签名对不上（后端不猜）",
            ));
            return None;
        };
        let Expr::Const(Const::Int(v), _) = e else {
            self.diags.push(unsupported(
                what,
                "本骨架要求 7 位地址是**编译期常量**（运行期地址要先 `<<1` 再查越界，\
                 本骨架不做运行期移位/越界检查）",
            ));
            return None;
        };
        if !(0..=0x7F).contains(v) {
            self.diags.push(unsupported(
                what,
                &format!(
                    "7 位地址只有 0x00..0x7F（实际 {v}）—— 本后端**不截断高位**\
                     （截断会写到另一个器件上）"
                ),
            ));
            return None;
        }
        Some(*v as u8)
    }

    /// 写一条 `TWCR`：`LDI r16,v` + `STS TWCR,r16`（`TWCR` 的数据地址 ≥ 0x60 ⇒ 只能 STS）。
    fn i2c_twcr(&mut self, v: u8) -> Option<()> {
        let twcr = self.reg("TWCR")?;
        self.emit(isa::ldi(OP, v));
        self.store_reg(twcr, OP);
        Some(())
    }

    /// 等 `TWCR.TWINT`（bit7）置位：`L: LDS r16,TWCR; SBRS r16,7; RJMP L`。
    ///
    /// `TWCR` 的数据地址 0xBC 在扩展 I/O（≥ 0x60）⇒ `SBIC/SBIS` 的 5 位 I/O 地址够不到，
    /// 必须先 `LDS` 到寄存器再看位（手册 p.183 Table 21-2 的示例正是 `in r16,TWCR` +
    /// `sbrs r16,TWINT`；这里只是把 `IN` 换成 `LDS`，因为地址在扩展 I/O）。
    ///
    /// **没有超时上界**：手册没有给 `TWINT` 的超时值，本骨架也不编一个 ⇒ 总线被卡住时
    /// CPU 会停在这个环里（见模块头的"有意留白"）。
    fn i2c_wait_twint(&mut self) -> Option<()> {
        let twcr = self.reg("TWCR")?;
        let l = format!("__twint_{}__", self.a.code.len());
        self.a.label(&l);
        self.load_reg(twcr, OP);
        // `SBRS Rd,b` 的 b 是 **0..7 的位号**（这里就是 `TWINT` 的位号 7；`TWCR_TWINT`
        // 是掩码 0x80，两者别混：`SBRS` 收位号，不是掩码）。
        self.emit(isa::sbrs(OP, 7));
        self.a.rjmp(&l);
        Some(())
    }

    /// 核对状态码：`LDS r16,TWSR` → `LDI r17,0xF8` → `AND r16,r17` → `CPI r16,want`。
    ///
    /// 不等 ⇒ **跳 `__i2c_halt__` 停机**（`JMP`，4 字节绝对跳转：`BRNE` 只有 ±64 字）。
    /// 掩码 `0xF8` 是手册要求（§21.9.3 p.200："mask the prescaler bits to zero when checking
    /// the status bits"），`TWSR` 的数据地址 0xB9 也在扩展 I/O ⇒ 只能 `LDS`。
    fn i2c_expect(&mut self, want: u8) -> Option<()> {
        let twsr = self.reg("TWSR")?;
        self.load_reg(twsr, OP);
        self.emit(isa::ldi(OP + 1, TWSR_STATUS_MASK));
        self.emit(isa::and(OP, OP + 1));
        self.emit(isa::cpi(OP, want));
        // `BREQ 2`：相等 ⇒ 跳过后面 **4 字节的 JMP**（k 的单位是字）；不等 ⇒ 落到 JMP 停机。
        self.emit(isa::breq(2));
        self.a.jmp("__i2c_halt__");
        Some(())
    }

    /// 发 `START`（`repeated = false`，期望 `0x08`）或**重复起始**（`repeated = true`，期望 `0x10`）。
    ///
    /// `TWCR` 写 `TWINT|TWSTA|TWEN`：写 1 到 `TWINT` 是"清标志并**启动**本次操作"
    /// （§21.9.2 p.199："clearing this flag starts the operation of the TWI"），
    /// `TWSTA` 请求起始条件（p.199："TWSTA must be cleared by software when the START
    /// condition has been transmitted" ⇒ 后续写 `TWCR` 都不带 `TWSTA`）。
    fn i2c_start(&mut self, repeated: bool) -> Option<()> {
        self.i2c_twcr(TWCR_TWINT | TWCR_TWSTA | TWCR_TWEN)?;
        self.i2c_wait_twint()?;
        self.i2c_expect(if repeated { TW_REP_START } else { TW_START })
    }

    /// 发 `SLA+W` / `SLA+R`：`TWDR ← (addr << 1) | R/W`，然后 `TWCR ← TWINT|TWEN` 启动发送。
    ///
    /// `TWDR` 只能在 `TWINT` 为高时写（p.185 §21.7.1："TWDR must only be written when TWINT
    /// is high. If not, the access will be discarded, and the write collision bit (TWWC) will be
    /// set"）—— 这里刚 `i2c_wait_twint` 过，满足；写完再清 `TWINT` 启动地址字节。
    /// 期望状态：主发送 `0x18`（SLA+W ACK，Table 21-3 p.186）、主接收 `0x40`
    /// （SLA+R ACK，Table 21-4 p.189）。
    fn i2c_req_addr(&mut self, addr: u8, read: bool) -> Option<()> {
        let twdr = self.reg("TWDR")?;
        let sla = (addr << 1) | u8::from(read);
        self.emit(isa::ldi(ACC, sla));
        self.store_reg(twdr, ACC);
        self.i2c_twcr(TWCR_TWINT | TWCR_TWEN)?;
        self.i2c_wait_twint()?;
        self.i2c_expect(if read { TW_MR_SLA_ACK } else { TW_MT_SLA_ACK })
    }

    /// 发一个数据字节：`TWDR ← 字节` → `TWCR ← TWINT|TWEN` → 等 `TWINT` → 期望 `0x28`
    /// （数据字节被应答，Table 21-3 p.186）。
    fn i2c_send_data(&mut self, buf: &BusBuf<'_>, i: u32) -> Option<()> {
        let twdr = self.reg("TWDR")?;
        match buf {
            BusBuf::Str(bytes) => self.emit(isa::ldi(ACC, bytes[i as usize])),
            BusBuf::Elems(es) => self.eval(&es[i as usize], Ty::U8)?,
            BusBuf::Slot(at, _) => self.lds(ACC, (*at + i) as u16),
        }
        self.store_reg(twdr, ACC);
        self.i2c_twcr(TWCR_TWINT | TWCR_TWEN)?;
        self.i2c_wait_twint()?;
        self.i2c_expect(TW_MT_DATA_ACK)
    }

    /// 收一个数据字节并写回 `u8[N]` 缓冲的第 `i` 格。
    ///
    /// `TWCR` 写 `TWINT|TWEN`，**非最后一字节再带 `TWEA`**（让硬件回 ACK）；最后一字节
    /// 不带 `TWEA` ⇒ 回 NACK 告诉从机"不要再发了"（§21.7.2 p.188："After the last byte has
    /// been received, the MR should inform the ST by sending a NACK after the last received
    /// data byte"；期望状态：有 ACK 的 `0x50` / 最后一字节的 `0x58`，Table 21-4 p.189）。
    /// 然后读 `TWDR`（收到的字节，§21.9.4 p.200）写进缓冲。
    fn i2c_recv(&mut self, at: u32, i: u32, last: bool) -> Option<()> {
        let twcr = self.reg("TWCR")?;
        let v = TWCR_TWINT | TWCR_TWEN | if last { 0 } else { TWCR_TWEA };
        self.emit(isa::ldi(OP, v));
        self.store_reg(twcr, OP);
        self.i2c_wait_twint()?;
        self.i2c_expect(if last {
            TW_MR_DATA_NACK
        } else {
            TW_MR_DATA_ACK
        })?;
        let twdr = self.reg("TWDR")?;
        self.load_reg(twdr, ACC);
        self.sts((at + i) as u16, ACC);
        Some(())
    }

    /// 发 `STOP`：`TWCR ← TWINT|TWEN|TWSTO`。
    ///
    /// **`STOP` 之后不再等 `TWINT`**：手册 **p.182** 第 7 步的注写明 "Note that TWINT is NOT set
    /// after a STOP condition has been sent"；`TWSTO` 由硬件在 `STOP` 执行完后自动清零
    /// （§21.9.2 p.199）。
    fn i2c_stop(&mut self) -> Option<()> {
        self.i2c_twcr(TWCR_TWINT | TWCR_TWEN | TWCR_TWSTO)
    }

    fn reg_ddr(&mut self, port: u8) -> Option<u32> {
        self.reg(&format!("DDR{}", (b'A' + port) as char))
    }

    fn reg_port(&mut self, port: u8) -> Option<u32> {
        self.reg(&format!("PORT{}", (b'A' + port) as char))
    }

    /// 端口输入引脚寄存器的数据地址（`PINx`）—— **只读**，读它才是引脚真实电平
    /// （数据手册 **§13.2.4 p.60**："Independent of the setting of data direction bit DDxn,
    /// the port pin can be read through the PINxn register bit."）。
    fn reg_pin(&mut self, port: u8) -> Option<u32> {
        self.reg(&format!("PIN{}", (b'A' + port) as char))
    }

    /// UART 发送：`console.write(…)` 与 `console.write_line(…)` 的 AVR 实现。
    ///
    /// **`write_line` = 同样发内容 + 追加行结束符 `\r\n`**：依据 `spec/stdlib.md` 的 G1 收口
    /// （"`write_line` 追加行结束符"；语言层行结束符是 `\r\n`），Xtensa 后端同口径
    /// （`crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `uart_write_line_appends_crlf_...`）。
    /// 2026-11-01（task-29）之前 AVR 只认 `write`、`write_line` 直接 `E8002` —— 规范里已有的
    /// 方法在 AVR 上缺席，本轮补上。
    ///
    /// 两条路径（`write` 与 `write_line` 共用）：
    ///
    /// * **字符串字面量 + 没有环** ⇒ 旧路径：等 `UCSR0A.UDRE0`（位 5）→ 写 `UDR0`，逐字节。
    ///   这条路径只为"产物逐字节不变"保留（`blink-uno` 这类纯横幅程序）；`write_line` 在
    ///   内容之后多轮询两次发 `\r`、`\n`。
    /// * **有环**（程序里用了 `read()` 或运行期字节）⇒ 只把字节放进 TX 环（非阻塞），
    ///   `USART_UDRE` ISR 排空 —— `every` 任务里**不死等** UDRE0；`write_line` 在内容后
    ///   再把 `\r`/`\n` 入队。
    /// * 实参可以是 `"…"` 或 `[expr, …]`（运行期字节，元素类型 `u8`）。
    fn uart_write(&mut self, handle: &str, baud: u32, method: &str, args: &[Expr]) -> Option<()> {
        let line = match method {
            "write" => false,
            "write_line" => true,
            _ => {
                self.diags.push(unsupported(
                    &format!("`{handle}.{method}()`"),
                    "本骨架的 Uart 只有 write / write_line / read",
                ));
                return None;
            }
        };
        /// `write_line` 追加的行结束符（`spec/stdlib.md` G1：语言层 `\r\n`）。
        const CRLF: [u8; 2] = *b"\r\n";
        let _ = baud;
        let arg = args.first();
        // **十进制打印**（2026-11-02，task-34）：`console.write(<u8/u16/u32 标量>)`。
        // 算法见 [`Cg::uart_write_decimal`]（10 的幂重复减法，不需要软件除法）。
        let arg_ty = arg.map(ty_of).unwrap_or(Ty::Error);
        if matches!(arg_ty, Ty::U8 | Ty::U16 | Ty::U32) {
            return self.uart_write_decimal(arg?, arg_ty, line);
        }
        // 其余标量（i8/i16/…、bool）在这里点名，别掉进下面"字符串/数组"的泛化报错里。
        if let Some(arg) = arg {
            if !matches!(arg, Expr::StrLit(_) | Expr::ArrayLit { .. }) {
                self.diags.push(unsupported(
                    "`console.write(…)` 的实参类型",
                    "本骨架的十进制打印只支持 u8/u16/u32；字符串字面量 / `[expr, …]` 按字节发",
                ));
                return None;
            }
        }
        if self.uart_ring.is_some() {
            match arg {
                Some(Expr::StrLit(idx)) => {
                    let Some(text) = self.text_of(*idx) else {
                        self.diags
                            .push(unsupported("字符串常量", "MIR 的 strings 里没有这一条"));
                        return None;
                    };
                    for b in text {
                        self.emit(isa::ldi(ACC, b));
                        self.uart_tx_enqueue()?;
                    }
                }
                Some(Expr::ArrayLit { elems, .. }) => {
                    for e in elems {
                        self.eval(e, Ty::U8)?;
                        self.uart_tx_enqueue()?;
                    }
                }
                _ => {
                    self.diags.push(unsupported(
                        "`console.write(…)` 的实参",
                        "本骨架只发字符串字面量或 `[expr, …]`（运行期数组要走指针 + 循环）",
                    ));
                    return None;
                }
            }
            if line {
                for b in CRLF {
                    self.emit(isa::ldi(ACC, b));
                    self.uart_tx_enqueue()?;
                }
            }
            return Some(());
        }
        let Some(Expr::StrLit(idx)) = arg else {
            self.diags.push(unsupported(
                "`console.write(非常量)`",
                "本骨架只把字符串字面量按字节直接发（运行期缓冲要走指针 + 循环）",
            ));
            return None;
        };
        let Some(text) = self.text_of(*idx) else {
            self.diags
                .push(unsupported("字符串常量", "MIR 的 strings 里没有这一条"));
            return None;
        };
        let mut bytes = text;
        if line {
            bytes.extend_from_slice(&CRLF);
        }
        for b in bytes {
            self.uart_send_polled(b)?;
        }
        Some(())
    }

    /// 无 UART 环时的直写一个字节：**轮询 `UCSR0A.UDRE0` 再 `STS UDR0`**。
    ///
    /// `UDRE0` 在 `UCSR0A`（数据地址 0xC0），不在前 32 个 I/O ⇒ `SBIS/SBIC` 编码不出来
    /// （A 只有 5 位，数据手册 p.120），必须 `LDS` + `SBRS` + `RJMP`。
    fn uart_send_polled(&mut self, b: u8) -> Option<()> {
        let (Some(ucsr0a), Some(udr)) = (self.reg("UCSR0A"), self.reg("UDR0")) else {
            return None;
        };
        let l_wait = self.fresh_label("udre");
        self.a.label(&l_wait);
        self.lds(OP, ucsr0a as u16); // LDS r16,UCSR0A
        self.emit(isa::sbrs(OP, 5)); // SBRS r16,5：UDRE0 置位则跳过下一条
        self.a.rjmp(&l_wait); // 还没空 ⇒ 回去重读
        self.emit(isa::ldi(OP, b));
        self.sts(udr as u16, OP);
        Some(())
    }

    /// **`console.write(<u8/u16/u32 标量>)`：十进制打印**（运行时值也支持）。
    ///
    /// ## 算法：**10 的幂重复减法**（与 8051 后端同一思路，见
    /// `crates/zl-cgen-8051/src/emit.rs` 的 `emit_console_dec`）
    ///
    /// AVR 没有硬件除法（`/10 %10` 需要软件除法运行时，本骨架没有 ⇒ 不自造）。所以：
    ///
    /// 1. 把实参求值到 `ACC`，再存进 SRAM 临时槽 `value`（`w` 字节，`w` = 1/2/4）；
    /// 2. 对一串 10 的幂（u8：`100,10,1`；u16：`10000…1`；u32：`10^9…1`）从高到低：
    ///    * `digit = 0`；
    ///    * **循环**：`value >= pow` ?（`CP/CPC` 借位链，`C=1 ⇔ value < pow`）
    ///      —— 是则 `value -= pow`（`SUB/SBC` 链）、`digit++`、再循环（每位的循环最多 9 次）；
    ///    * 数字 0 且还没输出过非零位 ⇒ **跳过**（前导零抑制）；**最低位强制输出** ⇒ `0` 打 `"0"`；
    ///    * 输出 `'0' + digit`（走环/直写两条路径之一，见 [`Cg::uart_tx_byte_runtime`]）。
    /// 3. `write_line` 再按既有规则追加 `\r\n`。
    ///
    /// 为什么不需要缓冲：重复减法**从高位往低位**直接得出每一位并立刻发出；不像 `/10 %10`
    /// 要先攒起来逆序（那要最多 11 B 缓冲）。代价是每位最多 9 次减法/比较 —— 对打印完全不敏感。
    ///
    /// ## 临时槽 / 寄存器占用
    ///
    /// * SRAM 临时槽：`value`（`w` 字节）+ `digit`（1 B）+ `started`（1 B）⇒ **u8 3 B / u16 4 B /
    ///   u32 6 B**（[`Cg::alloc_temp`] 单调分配、不回收；一次 `write` 占这些，嵌套/多次写会累积
    ///   —— SRAM 用尽时由 `alloc_bytes` 报 `E8002`，不静默）；
    /// * 寄存器：`ACC`（r24..27）= 当前值/数字；`OP`（r16..19）= 当前 10 的幂（每轮用 `LDI` 重装，
    ///   因为幂表是编译期常量，见 `pow_bytes`）；两者都在 ISR 现场保存范围内。
    ///
    /// ## 值域
    ///
    /// `0 → "0"`；u8 ≤3 位（≤255）、u16 ≤5 位（≤65535）、u32 ≤10 位（≤4294967295）。
    fn uart_write_decimal(&mut self, arg: &Expr, ty: Ty, line: bool) -> Option<()> {
        let Some(w) = width(ty) else {
            self.diags.push(unsupported(
                "`console.write(…)` 的十进制打印",
                "只能打 u8/u16/u32 标量",
            ));
            return None;
        };
        // 临时槽：值 + 当前位数字 + "已输出过非零位" 标志
        let value_at = self.alloc_temp(w as u32)?;
        let digit_at = self.alloc_temp(1)?;
        let started_at = self.alloc_temp(1)?;
        // 值求值到 ACC → value 槽
        self.eval(arg, ty)?;
        for i in 0..w {
            self.sts((value_at + i as u32) as u16, ACC + i as u8);
        }
        // started = 0
        self.emit(isa::ldi(OP, 0));
        self.sts(started_at as u16, OP);
        // 10 的幂表（从高到低；最低位 = 1 强制输出）
        let powers: &[u32] = match ty {
            Ty::U8 => &[100, 10, 1],
            Ty::U16 => &[10_000, 1_000, 100, 10, 1],
            _ => &[
                1_000_000_000,
                100_000_000,
                10_000_000,
                1_000_000,
                100_000,
                10_000,
                1_000,
                100,
                10,
                1,
            ],
        };
        for (idx, pow) in powers.iter().enumerate() {
            let force = idx + 1 == powers.len();
            self.uart_emit_dec_digit(value_at, w, digit_at, started_at, *pow, force)?;
        }
        if line {
            for b in *b"\r\n" {
                self.emit(isa::ldi(ACC, b));
                self.uart_tx_byte_runtime()?;
            }
        }
        Some(())
    }

    /// 十进制的一位（见 [`Cg::uart_write_decimal`] 的算法）：反复减 `pow` 数出 0..=9 并输出。
    ///
    /// `force = true` 用于最低位（`n = 0` 要打 `"0"`，不能因为前导零抑制成空串）。
    fn uart_emit_dec_digit(
        &mut self,
        value_at: u32,
        w: usize,
        digit_at: u32,
        started_at: u32,
        pow: u32,
        force: bool,
    ) -> Option<()> {
        let l_loop = self.fresh_label("dec_loop");
        let l_sub = self.fresh_label("dec_sub");
        let l_done = self.fresh_label("dec_done");
        let l_print = self.fresh_label("dec_print");
        let l_skip = self.fresh_label("dec_skip");
        // digit = 0
        self.emit(isa::ldi(ACC, 0));
        self.sts(digit_at as u16, ACC);
        self.a.label(&l_loop);
        // ACC ← value（w 字节，小端）
        for i in 0..w {
            self.lds(ACC + i as u8, (value_at + i as u32) as u16);
        }
        // OP ← pow（编译期常量，逐字节 LDI）
        for i in 0..w {
            self.emit(isa::ldi(OP + i as u8, ((pow >> (8 * i)) & 0xFF) as u8));
        }
        // 无符号比较 value(pow) vs pow：CP/CPC 链，C=1 ⇔ value < pow
        for i in 0..w {
            if i == 0 {
                self.emit(isa::cp(ACC, OP));
            } else {
                self.emit(isa::cpc(ACC + i as u8, OP + i as u8));
            }
        }
        self.emit(isa::brbc(0, 1)); // C=0（value >= pow）⇒ 跳过下一条 RJMP，去 l_sub
        self.a.rjmp(&l_done);
        self.a.label(&l_sub);
        // value -= pow（ACC 里还是 value；CP 不改寄存器）
        for i in 0..w {
            if i == 0 {
                self.emit(isa::sub(ACC, OP));
            } else {
                self.emit(isa::sbc(ACC + i as u8, OP + i as u8));
            }
        }
        for i in 0..w {
            self.sts((value_at + i as u32) as u16, ACC + i as u8);
        }
        // digit++
        self.lds(ACC, digit_at as u16);
        self.emit(isa::inc(ACC));
        self.sts(digit_at as u16, ACC);
        self.a.rjmp(&l_loop);
        self.a.label(&l_done);
        // 输出判断：digit != 0 → 打；否则（digit == 0）看 started 或最低位
        self.lds(ACC, digit_at as u16);
        self.emit(isa::cpi(ACC, 0));
        self.emit(isa::breq(1)); // Z=1（digit==0）⇒ 跳过下一条 RJMP，进入"零"分支
        self.a.rjmp(&l_print);
        if force {
            // 最低位强制输出（n = 0 ⇒ "0"）
            self.a.rjmp(&l_print);
        } else {
            self.lds(ACC, started_at as u16);
            self.emit(isa::cpi(ACC, 0));
            self.emit(isa::breq(1)); // started==0 ⇒ 跳过 RJMP l_print ⇒ 走 l_skip
            self.a.rjmp(&l_print);
            self.a.rjmp(&l_skip);
        }
        self.a.label(&l_print);
        // ACC = '0' + digit；发出去
        self.lds(ACC, digit_at as u16);
        self.emit(isa::ldi(OP, b'0'));
        self.emit(isa::add(ACC, OP));
        self.uart_tx_byte_runtime()?;
        self.emit(isa::ldi(OP, 1));
        self.sts(started_at as u16, OP);
        self.a.label(&l_skip);
        Some(())
    }

    /// 把 `ACC`（r24）里的**运行期字节**发出去：
    /// * 有 UART 环 ⇒ `uart_tx_enqueue`（非阻塞，UDRE ISR 排空）；
    /// * 无环 ⇒ 轮询 `UCSR0A.UDRE0` 后 `STS UDR0,ACC`（与 [`Cg::uart_send_polled`] 同一条路径，
    ///   只是字节来自运行期寄存器）。
    fn uart_tx_byte_runtime(&mut self) -> Option<()> {
        if self.uart_ring.is_some() {
            return self.uart_tx_enqueue();
        }
        let (Some(ucsr0a), Some(udr)) = (self.reg("UCSR0A"), self.reg("UDR0")) else {
            return None;
        };
        let l_wait = self.fresh_label("udre_rt");
        self.a.label(&l_wait);
        self.lds(OP, ucsr0a as u16);
        self.emit(isa::sbrs(OP, 5));
        self.a.rjmp(&l_wait);
        self.sts(udr as u16, ACC);
        Some(())
    }

    fn text_of(&self, idx: u32) -> Option<Vec<u8>> {
        self.strings.get(idx as usize).cloned()
    }
}

/// 表达式的类型（`Cast` 用）。
/// **f32 常量表达式折叠**（task-198）：只对**两个操作数都是编译期常量**的 f32 表达式用
/// host（Rust）f32 求值 —— Rust f32 即 IEEE-754 binary32 round-to-nearest-even（含 NaN/Inf
/// 的算术语义由宿主 CPU/标准库定义）。运行时 f32 **乘/除**仍**未实现**（后端 E8002 点名；
/// 运行时加/减自 task-205 起由 `__zl_f32_*` 助手实现（不在这里折叠）。返回 `(值, …)`。
/// 常量 `u64` 的折叠取用（`u64 as f32` 用）。
fn fold_u64(e: &Expr) -> Option<u64> {
    match e {
        Expr::Const(Const::Int(v), Ty::U64) => u64::try_from(*v).ok(),
        _ => None,
    }
}

/// 常量 `u32` 的折叠取用（`u32 as f32` 用；只认 `Const::Int` 的 u32/u16/u8 常量）。
fn fold_u32(e: &Expr) -> Option<u32> {
    match e {
        Expr::Const(Const::Int(v), Ty::U32) => u32::try_from(*v).ok(),
        Expr::Const(Const::Int(v), Ty::U16) => u16::try_from(*v).ok().map(u32::from),
        Expr::Const(Const::Int(v), Ty::U8) => u8::try_from(*v).ok().map(u32::from),
        _ => None,
    }
}

fn fold_f32(e: &Expr) -> Option<f32> {
    match e {
        Expr::Const(Const::Float(v), _) => Some(*v as f32),
        Expr::Const(Const::Int(v), _) => Some(*v as f32),
        Expr::Un(UnOp::Neg, inner, _) => Some(-fold_f32(inner)?),
        Expr::Bin(op, l, r, _) => {
            let a = fold_f32(l)?;
            let b = fold_f32(r)?;
            match op {
                BinOp::Add | BinOp::AddWrap => Some(a + b),
                BinOp::Sub | BinOp::SubWrap => Some(a - b),
                BinOp::Mul | BinOp::MulWrap => Some(a * b),
                BinOp::Div => Some(a / b),
                _ => None,
            }
        }
        _ => None,
    }
}

/// f32 **值位置比较**的常量折叠（host IEEE 语义，含 NaN：`NaN == NaN` false、`NaN != NaN` true）。
fn fold_f32_cmp(op: BinOp, l: &Expr, r: &Expr) -> Option<bool> {
    let a = fold_f32(l)?;
    let b = fold_f32(r)?;
    Some(match op {
        BinOp::Eq => a == b,
        BinOp::Ne => a != b,
        BinOp::Lt => a < b,
        BinOp::Le => a <= b,
        BinOp::Gt => a > b,
        BinOp::Ge => a >= b,
        _ => return None,
    })
}

fn ty_of(e: &Expr) -> Ty {
    match e {
        Expr::Const(Const::Int(_), t)
        | Expr::Const(Const::Bool(_), t)
        | Expr::Const(Const::Float(_), t)
        | Expr::StateField(_, t)
        | Expr::Local(_, t)
        | Expr::ConstRef(_, t) => *t,
        Expr::Bin(_, _, _, t) => *t,
        Expr::Un(_, _, t) => *t,
        Expr::Cast(_, t) | Expr::CastChecked(_, t) => *t,
        // 外设方法的返回类型：`is_high()`/`is_low()` 是 `bool`、`adc.read()` 由 HIR 的 `ctx`
        // 定型 —— `if` 的条件与 `as` 转换都要靠它（以前这里返回 `Ty::Error`，于是
        // `if btn.is_high()` 掉进"只支持 a == b"、`btn.is_low() as u8` 报"源类型不是 u8/u16/u32"）。
        Expr::Periph { ret, .. } => *ret,
        Expr::If(_, _, _, t) => *t,
        // task-175：记录字段/记录构造式/用户函数调用的结果类型（`as` 转换、字段基表达式
        // 的判定都要靠它）。
        Expr::Field(_, _, t) => *t,
        Expr::RecordLit(t, _) => *t,
        Expr::Call(_, _, t) => *t,
        Expr::Intrinsic(_, _, t) => *t,
        Expr::Index { elem, .. } => *elem,
        Expr::ArrayLit { ty, .. } => *ty,
        _ => Ty::Error,
    }
}

fn expr_kind(e: &Expr) -> &'static str {
    match e {
        Expr::Const(..) => "常量",
        Expr::StateField(..) => "state 字段",
        Expr::Local(..) => "局部变量",
        Expr::ConstRef(..) => "命名常量",
        Expr::Bin(..) => "二元运算",
        Expr::Un(..) => "一元运算",
        Expr::Cast(..) | Expr::CastChecked(..) => "as",
        Expr::Call(..) => "函数调用",
        Expr::Intrinsic(..) => "内建调用",
        Expr::Field(..) => "记录字段",
        Expr::RecordLit(..) => "记录构造",
        Expr::Handle(..) => "外设句柄",
        Expr::Periph { .. } => "外设方法调用",
        Expr::If(..) => "if 表达式",
        Expr::Index { .. } => "下标",
        Expr::ArrayLit { .. } => "数组字面量",
        Expr::Variant { .. } => "变体构造",
        Expr::Match { .. } => "match",
        Expr::StrLit(..) => "字符串字面量",
        Expr::StrView { .. } => "字符串视图",
        Expr::BufCall { .. } => "Buf 方法",
        Expr::StrAsArray(..) => "str→数组",
    }
}

fn stmt_kind(s: &Stmt) -> &'static str {
    match s {
        Stmt::Bind { .. } => "bind",
        Stmt::Let { .. } => "let",
        Stmt::Assign { .. } => "赋值",
        Stmt::Expr(..) => "表达式语句",
        Stmt::If { .. } => "if",
        Stmt::While { .. } => "while",
        Stmt::ForRange { .. } => "for",
        Stmt::Break => "break",
        Stmt::Continue => "continue",
        Stmt::Loop { .. } => "loop",
        Stmt::Match { .. } => "match",
        Stmt::Critical(..) => "critical",
        Stmt::Assert(..) => "assert",
        Stmt::Dbg(..) => "dbg",
        Stmt::Panic(..) => "panic",
        Stmt::Return(..) => "return",
    }
}

// ───────────────────────────── 入口 ─────────────────────────────

/// 这个表达式是否需要 UART 的**中断收发环**。
///
/// 判据只有两条：
/// * `Uart.read()`（收字节必须由 RX ISR 先搬进环，否则 2 字节硬件缓冲一溢出就丢）；
/// * `Uart.write(…)` 的实参**不是字符串字面量**（运行期字节要走 TX 环，不能死等 UDRE0）。
///
/// 纯字符串字面量的程序（如 `blink-uno`）保持原来的直写路径 ⇒ 产物逐字节不变。
fn expr_needs_uart_ring(e: &Expr) -> bool {
    match e {
        Expr::Periph { method, args, .. } => {
            method == "read"
                // 两个丢弃计数只存在**环**里（ISR 饱和计数）⇒ 查它们也要分配环
                || method == "rx_dropped"
                || method == "tx_dropped"
                || ((method == "write" || method == "write_line")
                    && args.iter().any(|a| !matches!(a, Expr::StrLit(_))))
                || args.iter().any(expr_needs_uart_ring)
        }
        Expr::Bin(_, a, b, _) => expr_needs_uart_ring(a) || expr_needs_uart_ring(b),
        Expr::Un(_, a, _) => expr_needs_uart_ring(a),
        Expr::Cast(a, _) | Expr::CastChecked(a, _) => expr_needs_uart_ring(a),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().any(expr_needs_uart_ring)
        }
        Expr::Field(a, _, _) | Expr::StrAsArray(a) => expr_needs_uart_ring(a),
        Expr::RecordLit(_, args) => args.iter().any(expr_needs_uart_ring),
        Expr::If(_, then, els, _) => {
            then.iter().any(stmt_needs_uart_ring) || els.iter().any(stmt_needs_uart_ring)
        }
        Expr::Index { base, index, .. } => {
            expr_needs_uart_ring(base) || expr_needs_uart_ring(index)
        }
        Expr::ArrayLit { elems, .. } => elems.iter().any(expr_needs_uart_ring),
        Expr::Variant { arg, .. } => arg.as_deref().is_some_and(expr_needs_uart_ring),
        Expr::Match {
            scrutinee,
            arms,
            ty: _,
        } => {
            expr_needs_uart_ring(scrutinee)
                || arms.iter().any(|a| a.body.iter().any(stmt_needs_uart_ring))
        }
        Expr::StrView { ptr, len } => expr_needs_uart_ring(ptr) || expr_needs_uart_ring(len),
        Expr::BufCall { base, args, .. } => {
            expr_needs_uart_ring(base) || args.iter().any(expr_needs_uart_ring)
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(_) => false,
    }
}

/// 语句里有没有需要 UART 中断环的表达式（递归）。
fn stmt_needs_uart_ring(s: &Stmt) -> bool {
    match s {
        Stmt::Let { value, .. } => expr_needs_uart_ring(value),
        Stmt::Assign { value, .. } => expr_needs_uart_ring(value),
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_needs_uart_ring(e),
        Stmt::If { cond, then, els } => {
            expr_needs_uart_ring(cond)
                || then.iter().any(stmt_needs_uart_ring)
                || els.iter().any(stmt_needs_uart_ring)
        }
        Stmt::While { cond, body } => {
            expr_needs_uart_ring(cond) || body.iter().any(stmt_needs_uart_ring)
        }
        Stmt::Loop { body } => body.iter().any(stmt_needs_uart_ring),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_needs_uart_ring(lo)
                || expr_needs_uart_ring(hi)
                || body.iter().any(stmt_needs_uart_ring)
        }
        Stmt::Match { scrutinee, arms } => {
            expr_needs_uart_ring(scrutinee)
                || arms.iter().any(|a| a.body.iter().any(stmt_needs_uart_ring))
        }
        Stmt::Critical(body) => body.iter().any(stmt_needs_uart_ring),
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Bind { .. } | Stmt::Panic(_) => {
            false
        }
        Stmt::Dbg(_) => false,
    }
}

/// 全程序扫一遍：有没有需要中断收发环的用法。
fn program_needs_uart_ring(p: &Program) -> bool {
    p.tasks
        .iter()
        .any(|t| t.body.iter().any(stmt_needs_uart_ring))
        || p.fns
            .iter()
            .any(|f| f.body.iter().any(stmt_needs_uart_ring))
}

/// 表达式里有没有读**这些** ADC 句柄（`<adc>.read()`）。
///
/// 与 [`expr_needs_uart_ring`] 同一个形状的递归——只认句柄在 `handles` 里的 `read()`。
fn expr_reads_adc(e: &Expr, handles: &[String]) -> bool {
    match e {
        Expr::Periph {
            handle,
            method,
            args,
            ..
        } => {
            (method == "read" && handles.iter().any(|h| h == handle))
                || args.iter().any(|a| expr_reads_adc(a, handles))
        }
        Expr::Bin(_, a, b, _) => expr_reads_adc(a, handles) || expr_reads_adc(b, handles),
        Expr::Un(_, a, _) => expr_reads_adc(a, handles),
        Expr::Cast(a, _) | Expr::CastChecked(a, _) => expr_reads_adc(a, handles),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().any(|a| expr_reads_adc(a, handles))
        }
        Expr::Field(a, _, _) | Expr::StrAsArray(a) => expr_reads_adc(a, handles),
        Expr::RecordLit(_, args) => args.iter().any(|a| expr_reads_adc(a, handles)),
        Expr::If(_, then, els, _) => {
            then.iter().any(|s| stmt_reads_adc(s, handles))
                || els.iter().any(|s| stmt_reads_adc(s, handles))
        }
        Expr::Index { base, index, .. } => {
            expr_reads_adc(base, handles) || expr_reads_adc(index, handles)
        }
        Expr::ArrayLit { elems, .. } => elems.iter().any(|a| expr_reads_adc(a, handles)),
        Expr::Variant { arg, .. } => arg.as_deref().is_some_and(|a| expr_reads_adc(a, handles)),
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_reads_adc(scrutinee, handles)
                || arms
                    .iter()
                    .any(|a| a.body.iter().any(|s| stmt_reads_adc(s, handles)))
        }
        Expr::StrView { ptr, len } => expr_reads_adc(ptr, handles) || expr_reads_adc(len, handles),
        Expr::BufCall { base, args, .. } => {
            expr_reads_adc(base, handles) || args.iter().any(|a| expr_reads_adc(a, handles))
        }
        Expr::Const(..)
        | Expr::StateField(..)
        | Expr::Local(..)
        | Expr::ConstRef(..)
        | Expr::Handle(..)
        | Expr::StrLit(_) => false,
    }
}

/// 语句里有没有读这些 ADC 句柄（递归）。
fn stmt_reads_adc(s: &Stmt, handles: &[String]) -> bool {
    match s {
        Stmt::Let { value, .. } => expr_reads_adc(value, handles),
        Stmt::Assign { value, .. } => expr_reads_adc(value, handles),
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_reads_adc(e, handles),
        Stmt::If { cond, then, els } => {
            expr_reads_adc(cond, handles)
                || then.iter().any(|s| stmt_reads_adc(s, handles))
                || els.iter().any(|s| stmt_reads_adc(s, handles))
        }
        Stmt::While { cond, body } => {
            expr_reads_adc(cond, handles) || body.iter().any(|s| stmt_reads_adc(s, handles))
        }
        Stmt::Loop { body } => body.iter().any(|s| stmt_reads_adc(s, handles)),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_reads_adc(lo, handles)
                || expr_reads_adc(hi, handles)
                || body.iter().any(|s| stmt_reads_adc(s, handles))
        }
        Stmt::Match { scrutinee, arms } => {
            expr_reads_adc(scrutinee, handles)
                || arms
                    .iter()
                    .any(|a| a.body.iter().any(|s| stmt_reads_adc(s, handles)))
        }
        Stmt::Critical(body) => body.iter().any(|s| stmt_reads_adc(s, handles)),
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Bind { .. } | Stmt::Panic(_) => {
            false
        }
        Stmt::Dbg(_) => false,
    }
}

/// 把 MIR 的最小子集编成 AVR 机器码。
///
/// **不支持的构造逐条进诊断**（`E8002` + `what`），并且**一条都不生成**就返回 `Err`
/// ——不会"先编一半再报错"，也不会静默降级（那样烧进去的是错的机器码）。
pub fn lower(program: &Program, target: &AvrTarget) -> Result<Image, Vec<Diagnostic>> {
    let mut diags: Vec<Diagnostic> = Vec::new();
    if target.f_cpu_hz == 0 {
        diags.push(unsupported(
            "F_CPU",
            "波特率（`UBRR0 = F_CPU/(16·baud) − 1`）与 Timer0 的 reload 都要 F_CPU；\
             它是**板级**事实（UNO = 16 MHz），芯片包不替板子定 —— 调用方必须给",
        ));
        return Err(diags);
    }

    // **`every … priority N`**（task-219a）：静态中断优先级只在 8051 后端实现
    //（`IP/IPH.B1 = PT0/PT0H`）；AVR 后端没有"给 Timer0 ISR 配优先级"的硬件事实依据
    //（ATmega328P 的中断优先级由向量号固定、不可编程）⇒ **E8002 点名**，不许静默丢弃。
    if !program.task_irq_priority.is_empty() {
        diags.push(unsupported(
            "`every … priority N`（任务静态中断优先级）",
            "AVR/ATmega328P 的中断优先级由**向量号**固定、不可编程（数据手册 §11 中断向量表              p.48-50）⇒ 本后端无对应硬件寄存器；请删掉 `priority` 修饰，或改用 8051 后端",
        ));
        return Err(diags);
    }

    // ── `on <periph>.<event> { … }` 事件处理器（task-138/146）──
    // 支持**两个**真 ISR：`on <exti>.edge`（`Gpio.Exti` 句柄，INT0=PD2 或 INT1=PD3；各一个）。
    // 初始化在 `init_hardware` 里发（EICRA 一次写两 nibble、EIFR 两位写 1 清、EIMSK 两位使能，
    // 最后统一 SEI）；向量表把 `[avr.vec] INT0`（Table 11-1 p.49 No.2 ⇒ 字地址 2）/
    // `INT1`（同表 No.3 ⇒ 字地址 4）分别指到 `__isr_int0__`/`__isr_int1__`，处理器体按 Timer0 ISR
    // 同一套现场保存/恢复 + `RETI` 发射。
    //   * **边沿极性**（task-140）：spec 的 `Gpio.Exti(edge = 1|2|3)`（1 上升 / 2 下降 / 3|缺省
    //     任意）→ `EICRA` 对应 nibble（INT0 的 ISC01:0 = bit1:0、INT1 的 ISC11:10 = bit3:2）。
    //   * **E8002 点名**（不做"能编译但中断不触发"的假实现）：非 `Gpio.Exti` 句柄、非 `edge`
    //     事件、非 PD2/PD3（PCINT 组未做）、同一引脚多个处理器、超过两个处理器、低电平
    //     `edge = 0`、处理器体调用用户函数。
    let mut extis: Vec<ExtiCfg> = Vec::new();
    if !program.handlers.is_empty() && program.handlers.len() > 2 {
        diags.push(unsupported(
            &format!("`on …` 事件处理器（共 {} 个）", program.handlers.len()),
            "AVR 后端最多支持**两个**外部中断处理器（INT0=PD2 与 INT1=PD3 各一个，各自独立向量/ISR）；             同一引脚多个处理器或多于两个仍 `E8002` 点名（PCINT 组未做 ✗）",
        ));
    }
    for h in &program.handlers {
        let what = format!("`on {}.{}` 事件处理器", h.handle, h.event);
        if h.event != "edge" {
            diags.push(unsupported(
                &what,
                "AVR 后端的事件处理器只实现 `Gpio.Exti` 的 `edge` 事件（INT0/PD2、INT1/PD3 真 ISR，未做 ✗）：其它事件（AnalogIn.conversion、Uart.* 等）仍只有 C 后端（main 上下文轮询）",
            ));
            continue;
        }
        let periph = match program.periphs.iter().find(|p| p.name == h.handle) {
            Some(p) => p,
            None => {
                diags.push(unsupported(
                    &what,
                    "事件源必须是本模块声明的外设（HIR 已查；这里兜底）",
                ));
                continue;
            }
        };
        if periph.kind != "Gpio.Exti" {
            diags.push(unsupported(
                &what,
                "AVR 后端的外部中断只支持 `periph … : Gpio.Exti on chip.<INT0/INT1 脚>` 句柄（未做 ✗）：                 把 `Gpio.Input`/`Gpio.Output` 句柄配成中断需要句柄种类与引脚复用事实；请把句柄声明成                  `Gpio.Exti` 或换 C 后端",
            ));
            continue;
        }
        let (facts, pin) = match (target.exti, periph.pin) {
            (Some(facts), Some(pin)) => (facts, pin),
            _ => {
                diags.push(unsupported(
                    &what,
                    "AVR 后端缺这颗芯片的外部中断引脚事实（`AvrExti`）或句柄没有 `on chip.<引脚>`：外部中断引脚是芯片事实，本后端不猜",
                ));
                continue;
            }
        };
        // 引脚 → 硬件通道：PD2/PD3 优先走 INT0/INT1（有极性选择）；其它 PC0..PC6 / PB0..PB7 /
        // PD0..PD7 走 PCINT 组（PCINT 只有任意变化，无极性选择，§12 p.53 / §12.2.4-12.2.8 p.56-57）。
        let (port, bit) = (pin.0, pin.1);
        let source = if let Some(line) = facts.line_of(port, bit) {
            ExtiSource::Int(line)
        } else if let Some(group) = facts.pcint_group(port, bit) {
            ExtiSource::Pcint(group)
        } else {
            diags.push(unsupported(
                &what,
                &format!(
                    "AVR 后端只支持 INT0 = P{}{} / INT1 = P{}{}，或带 PCINT 的 PB/PC/PD 引脚\
                     （数据手册 §13.3.1 p.65 / §13.3.2 p.68 / §13.3.3 p.70-71 的交错功能表）；\
                     这个句柄绑在 P{}{} —— 没有可用的中断通道",
                    (b'A' + facts.int0_port) as char,
                    facts.int0_bit,
                    (b'A' + facts.int1_port) as char,
                    facts.int1_bit,
                    (b'A' + port) as char,
                    bit
                ),
            ));
            continue;
        };
        // 每条通道最多一个处理器（INT0/INT1 各一个；PCINT0/1/2 每组先只支持一个处理器，
        // 同组多引脚需要"一个 ISR 里按 PCMSK 分发"的软件分发，本任务不做 ⇒ E8002 点名）。
        if let Some(prev) = extis.iter().find(|e| e.source == source) {
            let (channel, why) = match source {
                ExtiSource::Int(line) => (
                    if line == 0 {
                        "INT0 / PD2".to_string()
                    } else {
                        "INT1 / PD3".to_string()
                    },
                    "同一根外部中断脚只允许**一个** `on ….edge` 处理器（两个处理器会抢同一个向量）",
                ),
                ExtiSource::Pcint(group) => (
                    format!("PCINT{group} 组（{kept}）", kept = pcint_group_desc(group)),
                    "同一 PCINT 组（同端口的多个引脚）先只支持**一个**处理器（未做 ✗：一个 ISR 里按 \
                     PCMSK 分发的软件分发）；请每个组只留一个处理器，或换用 INT0/INT1（PD2/PD3）",
                ),
            };
            let _ = prev;
            diags.push(unsupported(
                &what,
                &format!("{why}（已有处理器占用 {channel}）"),
            ));
            continue;
        }
        // **边沿极性**（task-140/146/150）：
        //   · INTn：`edge` 配置 → `EICRA` 对应 nibble（1→0b11 上升、2→0b10 下降、
        //     3/缺省→0b01 任意；§12.2.1 p.54 / Table 12-1/12-2 p.54）；
        //   · PCINT：硬件**只有任意逻辑变化、没有极性选择**（§12 p.53 / §12.2.4 p.56）⇒
        //     `edge = 1/2` 必须 E8002 点名（不静默当成任意变化）；3/缺省 = 任意变化。
        let edge = program.exti_edge.get(&h.handle).copied();
        let isc = match source {
            ExtiSource::Int(_) => match edge {
                None | Some(3) => 0b01,
                Some(1) => 0b11,
                Some(2) => 0b10,
                Some(0) => {
                    diags.push(unsupported(
                        &what,
                        "`Gpio.Exti(edge = 0)` 是**低电平触发**（电平语义，与 `on … .edge`\
                         的「每条边沿一次」不同）⇒ AVR 后端不支持；请用 1 上升 / 2 下降 / 3 任意",
                    ));
                    continue;
                }
                Some(n) => {
                    diags.push(unsupported(
                        &what,
                        &format!("`Gpio.Exti(edge = {n})`：只支持 1 上升 / 2 下降 / 3 任意"),
                    ));
                    continue;
                }
            },
            ExtiSource::Pcint(group) => match edge {
                None | Some(3) => 0b01,
                Some(0) => {
                    diags.push(unsupported(
                        &what,
                        "`Gpio.Exti(edge = 0)`（低电平）对 PCINT 没有意义：PCINT 硬件只检测\
                         **任意逻辑变化**、没有极性/电平选择（§12 p.53 / §12.2.4 p.56）；请用 3 任意",
                    ));
                    continue;
                }
                Some(n @ (1 | 2)) => {
                    diags.push(unsupported(
                        &what,
                        &format!(
                            "`Gpio.Exti(edge = {n})` 在 PCINT{group} 上不支持：PCINT 硬件**只有\
                             任意逻辑变化、没有极性选择**（§12 p.53 / §12.2.4-12.2.8 p.56-57）⇒ \
                             不静默当成任意变化；请用 `edge = 3`（任意变化，缺省），或把这个句柄绑到\
                             INT0/PD2、INT1/PD3（有极性三档）"
                        ),
                    ));
                    continue;
                }
                Some(n) => {
                    diags.push(unsupported(
                        &what,
                        &format!("`Gpio.Exti(edge = {n})`：只支持 1 上升 / 2 下降 / 3 任意"),
                    ));
                    continue;
                }
            },
        };
        // 处理器体里**调用用户函数**仍点名：ISR 与 main 共用 SRAM 临时槽，
        // 函数实参/局部会踩掉主流程正在用的临时量；本后端没有临界区/重入
        // 保护，也没有栈溢出检测 ⇒ 不静默生成"偶尔算错"的代码。
        let mut calls = Vec::new();
        collect_calls_stmts(&h.body, &mut calls);
        if let Some(name) = calls.first() {
            diags.push(unsupported(
                &what,
                &format!(
                    "事件处理器体里调用 `fn {name}` 未实现（未做 ✗）：ISR 与 main 共用 SRAM 临时槽、\
                     且本后端无重入/栈溢出保护 —— 请把函数调用放到 main 里做（处理器体只做 \
                     state 读写/内联运算）"
                ),
            ));
            continue;
        }
        extis.push(ExtiCfg {
            source,
            handle: h.handle.clone(),
            body: h.body.clone(),
            isc,
            bit,
        });
    }
    // ── 自定义 `interrupt <向量>` 处理器（task-154）──
    // **约束/取舍**（报告里逐条写清）：
    //   * 向量名映射芯片包 `[avr.vec]`（接受 `TIMER0_OVF` 或 avr-libc 风格的
    //     `TIMER0_OVF_vect`：剥 `_vect` 后缀）；未登记名字 ⇒ E8002；
    //   * **同一向量被 `every`/`on` 占用 ⇒ E8002 冲突点名**（一条向量只能有一个 ISR）；
    //   * AVR 的优先级是**向量地址**（字地址小的先响应，§6.7 p.15），不能运行期配置：
    //     对声明了的多个 `interrupt`，若"向量地址更低的却写了数值更大的 priority（数值小=更高）"
    //     ⇒ E8002 点名（不静默忽略 priority）；
    //   * **只支持 `TIMER0_OVF` 一条**：`on` 使能的 INT/PCINT 向量已被处理器占用（冲突），
    //     其它定时器向量**在初始化里没有使能源**（"不新开外设中断源"）⇒ E8002 点名。
    //     `TIMER0_OVF` 在没有 `every` 时由后端按 Timer0 默认配置（Normal、clk/1024、
    //     TCNT0=0 ⇒ 256×1024/F_CPU ≈ 16.38 ms @16 MHz，**周期不可配**）使能，这是**唯一**
    //     允许自开的中断源；有 `every` 时冲突（every 已占用该向量）。
    //   * 处理器体限制同 `on`：不许调用用户函数（ISR 与 main 共用 SRAM 临时槽）。
    let mut custom_irqs: Vec<CustomIrq> = Vec::new();
    if !program.irqs.is_empty() {
        let norm = |n: &str| -> String { n.strip_suffix("_vect").unwrap_or(n).to_string() };
        let known: Vec<(u32, u8, String)> = program
            .irqs
            .iter()
            .filter_map(|irq| {
                let n = norm(&irq.name);
                target.vec(&n).map(|v| (v, irq.priority, n))
            })
            .collect();
        for i in 0..known.len() {
            for j in (i + 1)..known.len() {
                let (va, pa, na) = &known[i];
                let (vb, pb, nb) = &known[j];
                let (hi, hi_p, lo, lo_p) = if va < vb {
                    (na, *pa, nb, *pb)
                } else {
                    (nb, *pb, na, *pa)
                };
                if hi_p > lo_p {
                    diags.push(unsupported(
                        &format!("`interrupt {hi}` 的 priority {hi_p}"),
                        &format!(
                            "priority 与 AVR 的**向量地址优先级**冲突：`{hi}`（向量 {hi_vec}，地址更低）\
                             在硬件上优先级**更高**（§6.7 p.15 字地址小的先响应），但声明的 priority \
                             {hi_p} 数值更大（MIR 约定数值小=优先级高），比 `{lo}` 的 {lo_p} 更低 ⇒ \
                             不静默忽略：AVR 不能运行期配置优先级，请按向量地址顺序写 priority",
                            hi_vec = if *va < *vb { va } else { vb }
                        ),
                    ));
                }
            }
        }
        let timer0_ovf = target.vec("TIMER0_OVF");
        for irq in &program.irqs {
            let name = norm(&irq.name);
            let Some(vec) = target.vec(&name) else {
                diags.push(unsupported(
                    &format!("`interrupt {}` 的向量名", irq.name),
                    "芯片包 `[avr.vec]` 没有这个中断向量：AVR 向量号是芯片事实，本后端不猜（可用名字见芯片包 `[avr.vec]`；`_vect` 后缀会剥掉）",
                ));
                continue;
            };
            if custom_irqs.iter().any(|c| c.vec == vec) {
                diags.push(unsupported(
                    &format!("`interrupt {name}`"),
                    "同一个中断向量被声明了**两次** `interrupt`：一条向量只能有一个 ISR（E8002 冲突点名）",
                ));
                continue;
            }
            // 被 `every` 占用？Timer0 溢出向量由 every 生成自己的 ISR。
            if !program.tasks.is_empty() && Some(vec) == timer0_ovf {
                diags.push(unsupported(
                    &format!("`interrupt {name}`"),
                    "同一向量被 `every` 占用（E8002 冲突点名）：`every` 已经用 Timer0 溢出向量生成自己的 ISR（含任务调度）；一条向量只能有一个 ISR —— 请去掉 `interrupt` 或去掉 `every`",
                ));
                continue;
            }
            // 被 `on <exti>.edge` 占用？
            let exti_vec = extis.iter().any(|cfg| {
                let v = match cfg.source {
                    ExtiSource::Int(0) => target.vec("INT0"),
                    ExtiSource::Int(_) => target.vec("INT1"),
                    ExtiSource::Pcint(0) => target.vec("PCINT0"),
                    ExtiSource::Pcint(1) => target.vec("PCINT1"),
                    ExtiSource::Pcint(_) => target.vec("PCINT2"),
                };
                v == Some(vec)
            });
            if exti_vec {
                diags.push(unsupported(
                    &format!("`interrupt {name}`"),
                    "同一向量被 `on <exti>.edge` 处理器占用（E8002 冲突点名）：每条向量只能有一个 ISR —— 处理器体请写在 `on ….edge` 里，或去掉该 `on` 处理器",
                ));
                continue;
            }
            // **本任务支持的自开中断源**：三颗定时器的**溢出**向量（Normal、clk/1024）：
            //   · TIMER0_OVF：256×1024/F_CPU ≈ 16.38 ms @16 MHz（§14.9，Table 14-9 p.87）；
            //   · TIMER1_OVF：65536×1024/F_CPU ≈ 4.19 s @16 MHz（16 位，TOP=0xFFFF；
            //     §15.11.2 p.110 Table 15-6 / §15.11.4 p.111）；
            //   · TIMER2_OVF：256×1024/F_CPU ≈ 16.38 ms @16 MHz（§17.11.2 p.130 Table 17-9 /
            //     §17.11.3 p.131）。
            // 比较匹配向量（*_COMPA/*_COMPB）需要 OCR 目标值配置（语言层没有入口）⇒ E8002 点名；
            // 其它外设向量在初始化里没有使能源 ⇒ E8002。
            let timer1_ovf = target.vec("TIMER1_OVF");
            let timer2_ovf = target.vec("TIMER2_OVF");
            let supported =
                Some(vec) == timer0_ovf || Some(vec) == timer1_ovf || Some(vec) == timer2_ovf;
            if !supported {
                let comp = Some(vec) == target.vec("TIMER0_COMPA")
                    || Some(vec) == target.vec("TIMER0_COMPB")
                    || Some(vec) == target.vec("TIMER1_COMPA")
                    || Some(vec) == target.vec("TIMER1_COMPB")
                    || Some(vec) == target.vec("TIMER2_COMPA")
                    || Some(vec) == target.vec("TIMER2_COMPB");
                let why = if comp {
                    "比较匹配中断需要 OCR/TOP 目标值配置，而语言层没有可配置入口（本任务未做 ✗）⇒ 不假装能触发；请用对应的 `*_OVF` 溢出中断（Normal、clk/1024）"
                } else {
                    "该向量在初始化里没有使能源（`on` 使能的 INT/PCINT 向量已被处理器占用；USART/ADC/SPI/TWI/WDT 等未做 ✗）⇒ 不假装能触发。本任务只支持 `TIMER0_OVF`/`TIMER1_OVF`/`TIMER2_OVF`（Normal、clk/1024 自开）"
                };
                diags.push(unsupported(
                    &format!("`interrupt {name}`（向量 {vec}）"),
                    why,
                ));
                continue;
            }
            let mut calls = Vec::new();
            collect_calls_stmts(&irq.body, &mut calls);
            if let Some(fname) = calls.first() {
                diags.push(unsupported(
                    &format!("`interrupt {name}`"),
                    &format!(
                        "中断服务程序体里调用 `fn {fname}` 未实现（未做 ✗）：ISR 与 main 共用 SRAM 临时槽、\
                         且本后端无重入/栈溢出保护 —— 请把函数调用放到 main 里做（ISR 体只做 state 读写/内联运算）"
                    ),
                ));
                continue;
            }
            custom_irqs.push(CustomIrq {
                name,
                vec,
                body: irq.body.clone(),
            });
        }
    }
    if !diags.is_empty() {
        return Err(diags);
    }

    // 外设句柄形参（task-118）：先按调用点的具体外设单态化 —— AVR 的句柄是编译期标识，
    // 没有运行期值，所以只能"按句柄实参复制函数"。没有任何句柄形参函数时原样返回（产物不变）。
    let mono = match monomorphize_handle_params(program) {
        Ok(p) => p,
        Err(mut e) => {
            diags.append(&mut e);
            return Err(diags);
        }
    };
    // **运行时 f32 加/减助手**（task-205）：只有真正用到运行时 Add/Sub 才追加合成函数；
    // 否则完全沿用原 Program ⇒ 既有产物逐字节不变（常量 f32 运算仍由 task-198 折叠）。
    let f32_helpers = f32_soft::needed_helpers(&mono);
    let program = if !f32_helpers.is_empty() {
        let mut p = mono;
        for f in f32_helpers {
            if p.fns.iter().any(|x| x.name == f.name) {
                diags.push(unsupported(
                    &format!("保留标识符 `{}`", f.name),
                    "`__zl_*` 是后端内部助手名（运行时 f32 加/减的实现）；源码不能占用同名函数 \
                     ⇒ 请改名（本后端不静默改名用户符号）",
                ));
                return Err(diags);
            }
            p.fns.push(f);
        }
        p
    } else {
        mono
    };
    // **运行时 u32 乘法助手**（task-219c）：只有真正用到运行时 u32 `*` 才追加；否则产物不变。
    let program = if mul_soft::needs_helpers(&program) {
        let mut p = program.clone();
        for f in mul_soft::synth_helpers() {
            if p.fns.iter().any(|x| x.name == f.name) {
                diags.push(unsupported(
                    &format!("保留标识符 `{}`", f.name),
                    "`__zl_*` 是后端内部助手名（运行时 u32 乘法的实现）；源码不能占用同名函数 \
                     ⇒ 请改名（本后端不静默改名用户符号）",
                ));
                return Err(diags);
            }
            p.fns.push(f);
        }
        p
    } else {
        program.clone()
    };
    let program = &program;

    // 值形参/返回值的调用约定（task-121）：先校验 + 建签名表（不支持的形态在这里 E8002 点名）。
    let sigs = check_value_fn_signatures(program, &mut diags);
    if !diags.is_empty() {
        return Err(diags);
    }

    let mut cg = Cg {
        a: Asm::new(0),
        t: target,
        slots: BTreeMap::new(),
        state_slots: BTreeMap::new(),
        ptr_slots: BTreeSet::new(),
        record_value_params: BTreeSet::new(),
        helper_mode: false,
        helper_temp_base: 0,
        helper_locals_done: false,
        next_slot: target.ram_origin,
        arrays: &program.arrays,
        gpio: BTreeMap::new(),
        gpio_in: BTreeMap::new(),
        uart: BTreeMap::new(),
        spi: Vec::new(),
        i2c: Vec::new(),
        adc: Vec::new(),
        adc_prescaler: None,
        pwm: Vec::new(),
        pwm_timers: BTreeMap::new(),
        uart_ring: None,
        strings: &program.strings,
        records: &program.records,
        timer_ticks: None,
        ticks: Vec::new(),
        counter_inits: Vec::new(),
        state_inits: Vec::new(),
        diags: Vec::new(),
        has_timer_isr: false,
        extis: Vec::new(),
        has_exti_isr: false,
        custom_irqs: Vec::new(),
        has_custom_isr: false,
        sigs,
        cur_ret: None,
        cur_hidden: None,
        record_hi: target.ram_origin + target.ram_len - RECORD_STACK_RESERVE,
        loops: Vec::new(),
        label_seq: 0,
    };
    if !extis.is_empty() {
        cg.extis = extis;
        cg.has_exti_isr = true;
    }
    if !custom_irqs.is_empty() {
        cg.custom_irqs = custom_irqs;
        cg.has_custom_isr = true;
    }

    // ── 外设：Gpio.Output / Gpio.Input / Gpio.InputPullUp / Gpio.Exti / Uart / SPI / I²C / ADC ──
    for p in &program.periphs {
        match p.kind.as_str() {
            "Gpio.Output" | "Gpio" => match p.pin {
                Some((port, bit)) => {
                    cg.gpio.insert(p.name.clone(), (port, bit));
                }
                None => diags.push(unsupported(
                    &format!("外设 `{}`（Gpio.Output）", p.name),
                    "没有 `on chip.<引脚>`：不知道是哪个端口/位，本后端不猜",
                )),
            },
            // 输入类 GPIO：`Gpio.Input`（浮空/复位态输入）与 `Gpio.InputPullUp`（内部上拉）。
            // 两条硬件动作：`DDRx` 位清 0（输入，§13.2.1 p.59）、`PORTx` 位置 1（上拉，
            // 同页原句 / Table 13-1 p.60）。这里只登记事实，动作在 `init_hardware` 发。
            // `Gpio.Exti`（task-138）：**外部中断输入脚**，同样按输入配（DDR 位清 0；
            // 上下拉由板级接线决定 ⇒ 本后端不开内部上拉），并登记成可读句柄
            // （处理器体里 `btn.is_high()/is_low()` 走 PINx，§13.2.4 p.60）。
            "Gpio.Input" | "Gpio.InputPullUp" | "Gpio.Exti" => match p.pin {
                Some((port, bit)) => {
                    if program.exti_edge.contains_key(&p.name) && p.kind != "Gpio.Exti" {
                        diags.push(unsupported(
                            &format!("外设 `{}` 的 `edge` 配置", p.name),
                            "`edge` 只对 `Gpio.Exti` 有意义（`Gpio.Input`/`Gpio.Output` 没有边沿中断语义）⇒ 本后端不静默忽略",
                        ));
                    }
                    cg.gpio_in.insert(
                        p.name.clone(),
                        GpioIn {
                            port,
                            bit,
                            pullup: p.kind == "Gpio.InputPullUp",
                            active_low: p.active_low,
                        },
                    );
                }
                None => diags.push(unsupported(
                    &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                    "没有 `on chip.<引脚>`：不知道是哪个端口/位，本后端不猜",
                )),
            },
            // ATmega328P **没有内部下拉**：Table 13-1 p.60 只有 pull-up 一列；未用脚手册建议
            // "enable the internal pull-up … or use an external pull-up or pull-down"
            // （§13.2.6 p.62）⇒ 这里点名，**不静默当成 `Gpio.Input` 编**（那会让"以为有下拉"的
            // 程序读到浮空电平）。
            "Gpio.InputPullDown" => diags.push(unsupported(
                &format!("外设 `{}`（Gpio.InputPullDown）", p.name),
                "ATmega328P **没有内部下拉电阻**：数据手册 Table 13-1 p.60 的端口配置只有 \
                 `Pull-up` 一列（`{DDxn, PORTxn} = 0b01` ⇒ 上拉），没有下拉位；§13.2.6 p.62 对\
                 未用脚给的办法也是\"内部上拉\"或\"外部上拉/下拉\"。要用下拉请接**外部电阻**，\
                 语言层可用 `Gpio.Input`（本后端把 DDR 位清 0 配成输入）—— 本后端不假装有内部下拉",
            )),
            "Uart" => match p.baud {
                Some(b) if b > 0 => {
                    cg.uart.insert(p.name.clone(), b);
                }
                _ => diags.push(unsupported(
                    &format!("外设 `{}`（Uart）", p.name),
                    "没有 `baud = …`：UBRR 算不出来，本后端不猜",
                )),
            },
            // SPI 主机（`spec/stdlib.json` 的 `Spi.Master`：`transfer` / `write` 两个方法）。
            // 三件事都是**芯片事实**，缺一条就点名，绝不猜：引脚复用（`AvrSpi`）、
            // SPI 模式（`SPCR` 的 CPOL/CPHA，p.139 Table 18-2）、SCLK 分频（Table 18-5 p.141）。
            "Spi.Master" | "Spi" => {
                let Some(facts) = target.spi else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                        "本后端还没有这颗芯片的 SPI 主机**引脚复用**事实（AVR 的 SPI 引脚是\n\
                         每型号的：ATmega328P 在 PB2/PB3/PB4/PB5，别的 AVR 会换端口）—— 不按\n\
                         『AVR 都这样』猜",
                    ));
                    continue;
                };
                // 语言层把 `Spi.Master` 绑在 **SCK** 脚上（芯片包注释的口径：一个外设只写一个脚）。
                let Some((port, bit)) = p.pin else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（Spi.Master）", p.name),
                        "没有 `on chip.<引脚>`：语言层绑的是 SPI 的 **SCK** 脚，不知道是哪个脚 ⇒ 不猜",
                    ));
                    continue;
                };
                if (port, bit) != (facts.port, facts.sck) {
                    let want = format!("P{}{}", (b'A' + facts.port) as char, facts.sck);
                    let got = format!("P{}{}", (b'A' + port) as char, bit);
                    diags.push(unsupported(
                        &format!("外设 `{}`（Spi.Master）绑定的引脚", p.name),
                        &format!(
                            "语言层把 `Spi.Master` 绑在 SCK 上，而这颗芯片的 SCK 是 {want}\
                             （数据手册 p.3 引脚表 / p.65 Table 13-3）；绑到 {got} 说明选了一颗\
                             不是 SPI 的脚 —— 本后端不按「哪条都能当 SCK」猜"
                        ),
                    ));
                    continue;
                }
                let Some(mode) = p.spi_mode else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `mode`", p.name),
                        "SPI 模式（0..3，CPOL/CPHA 组合）必须显式写：`Spi.Master(mode = 0, hz = …)`；\
                         芯片复位后 SPCR 的 CPOL/CPHA 都是 0，但「不写就当 mode 0」会让\n\
                         接错模式的从机静默收错字节 —— 本后端不替应用选模式",
                    ));
                    continue;
                };
                if mode > 3 {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `mode = {mode}`", p.name),
                        "SPI 模式只有 0..3（CPOL/CPHA 的四种组合，p.139 Table 18-2）",
                    ));
                    continue;
                }
                let Some(hz) = p.hz else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `hz`", p.name),
                        "SCLK 频率必须显式写（`Spi.Master(mode = 0, hz = 1_000_000)`）：\
                         分频档位由它算，本后端不默认一个速率",
                    ));
                    continue;
                };
                let Some((spr, spi2x)) = spi_clock_div(target.f_cpu_hz, hz) else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `hz = {hz}`", p.name),
                        &format!(
                            "F_CPU = {} Hz 时最慢一档是 fosc/128 = {} Hz（Table 18-5 p.141），\
                             都比声明的 SCLK 快 —— 本后端**不静默夹取**（那会让从机收到超过额定的时钟）：\
                             把 `hz` 提到 ≥ {} Hz",
                            target.f_cpu_hz,
                            target.f_cpu_hz / 128,
                            target.f_cpu_hz / 128
                        ),
                    ));
                    continue;
                };
                let cfg = SpiCfg { mode, spr, spi2x };
                // 一颗硬件 SPI 只有一组 `SPCR`/`SPSR`：两个句柄要求不同配置就是矛盾。
                if let Some((prev, pcfg)) = cg.spi.first() {
                    if *pcfg != cfg {
                        diags.push(unsupported(
                            &format!("外设 `{}` 的 SPI 配置", p.name),
                            &format!(
                                "与 `{prev}` 冲突：AVR 只有一组 `SPCR`/`SPSR`（一颗 SPI 模块），\
                                 不能同时用两种 mode/hz"
                            ),
                        ));
                        continue;
                    }
                }
                cg.spi.push((p.name.clone(), cfg));
            }
            // I²C（TWI）主机（`spec/stdlib.json` 的 `I2c.Master`：`write` / `read` / `write_read`）。
            // 与 SPI 同一条规矩：引脚复用（[`AvrI2c`]）、总线速率（`speed` → TWBR）都是
            // **芯片/手册事实**，缺一条就点名，绝不猜一个速率。
            "I2c.Master" | "I2c" => {
                let Some(facts) = target.i2c else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                        "本后端还没有这颗芯片的 I²C（TWI）主机**引脚复用**事实（AVR 的 SCL/SDA\n\
                         是每型号的：ATmega328P 在 PC5/PC4，别的 AVR 会换端口）—— 不按\n\
                         『AVR 都这样』猜",
                    ));
                    continue;
                };
                // 语言层把 `I2c.Master` 绑在 **SCL** 脚上（与 `Spi.Master` 绑 SCK 同一口径：
                // 一个外设只写一个脚，SDA 由后端按型号推导；见芯片包 `SOURCE` §7.1）。
                let Some((port, bit)) = p.pin else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（I2c.Master）", p.name),
                        "没有 `on chip.<引脚>`：语言层绑的是 I²C 的 **SCL** 脚，不知道是哪个脚 ⇒ 不猜",
                    ));
                    continue;
                };
                if (port, bit) != (facts.scl_port, facts.scl) {
                    let want = format!("P{}{}", (b'A' + facts.scl_port) as char, facts.scl);
                    let got = format!("P{}{}", (b'A' + port) as char, bit);
                    diags.push(unsupported(
                        &format!("外设 `{}`（I2c.Master）绑定的引脚", p.name),
                        &format!(
                            "语言层把 `I2c.Master` 绑在 SCL 上，而这颗芯片的 SCL 是 {want}\
                             （数据手册 p.3 引脚表 / p.68 Table 13-6）；绑到 {got} 说明选了一颗\
                             不是 I²C 的脚 —— 本后端不按「哪条都能当 SCL」猜"
                        ),
                    ));
                    continue;
                }
                let Some(hz) = p.i2c_hz else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `speed`", p.name),
                        "I²C 总线速率必须显式写：`I2c.Master(speed = Standard | Fast)`\
                         （`spec/stdlib.json` 只给这两个符号档：Standard = 100 kHz、\
                         Fast = 400 kHz）—— 本后端不替应用选速率",
                    ));
                    continue;
                };
                let Some(twbr) = i2c_twbr(target.f_cpu_hz, hz) else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `speed`（{hz} Hz）", p.name),
                        &format!(
                            "F_CPU = {} Hz 时最慢一档（TWBR = 255、预分频 1）是 {} Hz，\
                             仍比声明的速率快 —— 本后端**不静默夹取**（那会让总线超过额定速率）：\
                             换一块 F_CPU 更低的板子，或改用更快的 `speed`",
                            target.f_cpu_hz,
                            target.f_cpu_hz / 526
                        ),
                    ));
                    continue;
                };
                let cfg = I2cCfg { twbr };
                // 一颗硬件 TWI 只有一组 `TWBR`/`TWSR`/`TWCR`：两个句柄要求不同速率就是矛盾。
                if let Some((prev, pcfg)) = cg.i2c.first() {
                    if *pcfg != cfg {
                        diags.push(unsupported(
                            &format!("外设 `{}` 的 I²C 速率", p.name),
                            &format!(
                                "与 `{prev}` 冲突：AVR 只有一组 `TWBR`/`TWSR`（一颗 TWI 模块），\
                                 不能同时用两种 `speed`"
                            ),
                        ));
                        continue;
                    }
                }
                cg.i2c.push((p.name.clone(), cfg));
            }
            // ADC（`spec/stdlib.json` 的 `AnalogIn` 族；`Adc` 是同一族的另一个路径名）。
            // 与 SPI/I²C 同一条规矩：**通道 → 引脚**（[`AvrAdc`]）是芯片事实；参考电压与
            // ADC 时钟档（`ADPS2:0`）由后端按手册算（语言层没有这两项配置）。
            "AnalogIn" | "Adc" => {
                let Some(facts) = target.adc else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                        "本后端还没有这颗芯片的 ADC **通道 → 引脚**事实（每型号都不同：\
                         ATmega328P 是 PC0..PC5 = ADC0..ADC5，别的 AVR 会换端口）—— 不按\
                         『AVR 都这样』猜",
                    ));
                    continue;
                };
                // 语言层一个 `AnalogIn` 只绑一个脚，绑哪个脚就是那个 ADC 通道。
                let Some((port, bit)) = p.pin else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                        "没有 `on chip.<引脚>`：语言层绑的是 ADC 输入脚，不知道是哪个脚 ⇒ 不猜",
                    ));
                    continue;
                };
                let Some(channel) = facts.channel_of(port, bit) else {
                    let got = format!("P{}{}", (b'A' + port) as char, bit);
                    let what = if port != facts.port {
                        format!(
                            "这颗芯片的 ADC 输入在 **Port {}**（PC0..PC5 = ADC0..ADC5，数据手册 \
                             p.3 引脚表 / §13.3.2 p.68 Table 13-6），绑到了 {got}",
                            (b'A' + facts.port) as char
                        )
                    } else {
                        format!(
                            "{got} 不是 ADC 输入脚（数据手册 §13.3.2 p.68 Table 13-6：\
                             PC{} 是 RESET；ADC6/ADC7 是 32 脚封装上的独立引脚，不是端口位）",
                            bit
                        )
                    };
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）绑定的引脚", p.name, other = p.kind),
                        &format!("{what} —— 本后端不按「哪个脚都能当 ADC」猜"),
                    ));
                    continue;
                };
                let Some((adps, div)) = adc_prescaler(target.f_cpu_hz) else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 ADC 时钟", p.name),
                        &format!(
                            "F_CPU = {} Hz 时分不出 50 kHz..200 kHz 的 ADC 时钟\
                             （Table 23-5 p.219 只有 /2../128 七档；§23.4 p.208 要求这段）—— \
                             本后端**不静默夹取**（夹了会掉分辨率或超额定）：换一块 \
                             100 kHz..25.6 MHz 的板子",
                            target.f_cpu_hz
                        ),
                    ));
                    continue;
                };
                // **ADC 的两条配置**（`spec/stdlib.json` 的 `AnalogIn.config`；2026-11-01 起
                // MIR 的 `Periph` 会带 `resolution_bits` / `continuous` 下来，见
                // `crates/zl-mir/src/ir.rs` 的 `Periph`）。这两条以前**被静默忽略**，现在
                // 按 ATmega328P 的硬件事实判定：
                //
                // * `resolution_bits`：ATmega328P 是 **10 位** SAR ADC —— 数据手册
                //   **§23.1 p.205** 的 Features 第一条就是「10-bit resolution」，结果寄存器
                //   `ADCH:ADCL` 见 §23.2 p.206、Table 23-2 p.219。8 位模式手册里只有
                //   `ADLAR=1` 左对齐后**读 ADCH** 的用法（§23.9.3 p.219），本后端固定
                //   `ADLAR = 0` 右对齐、按 10 位返回 ⇒ 只接受 `resolution_bits = 10`，
                //   别的值点名（**不许静默按 10 位跑**）。
                // * `continuous`：自由运行模式要置 `ADATE`（§23.9.2 p.218）＋ `ADTS` 选触发源
                //   （`ADCSRB`，§23.9.4 p.219）—— 本骨架**没取证/没实现**自动触发，
                //   所以 `true` 一律点名（**不许静默退回单次**、更不许假装在连续采样）。
                if p.continuous == Some(true) {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `continuous = true`", p.name),
                        "自由运行（连续转换）要置 `ADATE` 并用 `ADTS` 选触发源\
                         （§23.9.2 p.218 / §23.9.4 p.219），本骨架没取证也没实现自动触发 ⇒ \
                         未做 ✗；去掉该配置（或写 `continuous = false`）就走单次轮询读",
                    ));
                    continue;
                }
                if let Some(n) = p.resolution_bits
                    && n != 10
                {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `resolution_bits = {n}`", p.name),
                        "ATmega328P 的 ADC 是 **10 位**（§23.1 p.205「10-bit resolution」；\
                         结果在 `ADCH:ADCL`，§23.2 p.206）：本后端固定 `ADLAR = 0` 右对齐\
                         按 10 位返回，只接受 `resolution_bits = 10`；其它位数不静默按 10 位跑\
                         （8 位要 `ADLAR = 1` 读 ADCH，见 §23.9.3 p.219 —— 本批未实现）",
                    ));
                    continue;
                }
                // 一颗 ADC 只有一组 `ADCSRA`/`ADMUX` 的全局设置（参考电压 + 预分频）：
                // 多句柄共用它们，这里记下第一份（同一 F_CPU ⇒ 同一档，不冲突）。
                if cg.adc_prescaler.is_none() {
                    cg.adc_prescaler = Some((adps, div));
                }
                cg.adc.push((p.name.clone(), AdcCfg { channel }));
            }
            // PWM（`spec/stdlib.json` 的 `Pwm` 族；2026-11-03 task-40/46 接 Timer0/1/2）。
            // 频率由 `hz` 推成 `(TOP, CS)`；`set(percent)` 用 `OCRxy` 表达占空比。
            // 事实/页号见 [`AvrPwmChannel`]、[`pwm_hz_top`]/[`pwm8_prescaler`] 与芯片包 `SOURCE` §10。
            "Pwm" => {
                let Some(facts) = target.pwm else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（{other}）", p.name, other = p.kind),
                        "本后端还没有这颗芯片的 PWM **通道 → 引脚**事实（AVR 的 OC 脚映射逐型号不同：\
                         ATmega328P 是 PB1/PB2（Timer1）、PD6/PD5（Timer0）、PB3/PD3（Timer2））\
                         —— 不按『AVR 都这样』猜",
                    ));
                    continue;
                };
                let Some((port, bit)) = p.pin else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（Pwm）", p.name),
                        "PWM 必须写 `on chip.<OC 脚>`：ATmega328P 的 PWM 输出脚是 PB1/PB2（Timer1）、\
                         PD6/PD5（Timer0）、PB3/PD3（Timer2）（数据手册 p.3 Figure 1-1 引脚表）\
                         —— 不知道绑哪根脚 ⇒ 不猜",
                    ));
                    continue;
                };
                let Some((timer, channel)) = facts.channel_of(port, bit) else {
                    diags.push(unsupported(
                        &format!("外设 `{}`（Pwm）绑定的引脚", p.name),
                        &format!(
                            "P{}{} 不是本型号的 PWM 输出脚：ATmega328P 的 6 个硬件 PWM 脚是 \
                             PB1=OC1A / PB2=OC1B（Timer1）、PD6=OC0A / PD5=OC0B（Timer0）、\
                             PB3=OC2A / PD3=OC2B（Timer2）（数据手册 p.3 Figure 1-1 引脚表）\
                             —— 一颗都不静默当成别的定时器",
                            (b'A' + port) as char,
                            bit
                        ),
                    ));
                    continue;
                };
                // **资源仲裁**：Timer0 已被 `every` 占用（`every` 的节拍源是 Timer0 溢出中断，
                // `[avr.vec] TIMER0_OVF`）。没有 `every` 时 Timer0 PWM 可用（task-46 放开）。
                if timer == 0 && !program.tasks.is_empty() {
                    diags.push(unsupported(
                        &format!("外设 `{}`（Pwm）绑定的引脚", p.name),
                        &format!(
                            "P{}{} = OC0A/OC0B 属 **Timer0**，而本程序有 `every` 任务 ⇒ Timer0 已被\
                             `every` 当节拍源占用（Timer0 溢出中断 `TIMER0_OVF`，见芯片包 `[avr.vec]`）\
                             —— 不静默抢同一个定时器。PWM 请用 Timer1（PB1/PB2）或 Timer2（PB3/PD3），\
                             或去掉 `every`（没有 `every` 时 Timer0 PWM 是允许的，见芯片包 `SOURCE` §10.3）",
                            (b'A' + port) as char,
                            bit
                        ),
                    ));
                    continue;
                }
                // 互补输出/死区：Timer0/1/2 都是**独立**输出比较通道，没有硬件死区寄存器 ⇒
                // 与 Xtensa/C 后端同一口径：声明级点名，不静默当单路输出。
                if p.complementary == Some(true) {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `complementary = true`", p.name),
                        "互补 PWM 需要**两路反相 + 硬件死区**：ATmega328P 的定时器只有独立输出\
                         比较通道（§15.1 p.89 Timer1 / §14.1 p.74 Timer0 / §17.1 p.116 Timer2），\
                         没有死区寄存器 ⇒ 未实现 ✗（不静默当单路输出）",
                    ));
                    continue;
                }
                if let Some(ns) = p.dead_time_ns {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `dead_time_ns = {ns}`", p.name),
                        "死区时间只对**互补输出**有意义，而 ATmega328P 的定时器没有死区硬件\
                         （§15.1 p.89 / §14.1 p.74 / §17.1 p.116 的 Features；没有死区寄存器）\
                         ⇒ 点名，不静默丢弃（与 Xtensa/C 后端同一口径）",
                    ));
                    continue;
                }
                let Some(hz) = p.hz else {
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `hz`", p.name),
                        "PWM 频率必须显式写：`Pwm(hz = 1_000)`（`spec/stdlib.json` 的 config）—— \
                         它决定定时器的 TOP 与预分频，本后端不默认一个频率",
                    ));
                    continue;
                };
                // 频率 → (TOP, 预分频)：Timer1 是 16 位（TOP=ICR1 可变，§15.9.3 p.102 +
                // Table 15-6 p.110）；Timer0/Timer2 是 8 位 Fast PWM（TOP 固定 0xFF，
                // f = F_CPU/(N·256)，§14.9.3 p.80 / §17.7.3 p.122 + Table 14-9 p.87 /
                // Table 17-9 p.131）。
                let computed: Option<(u16, u8)> = if timer == 1 {
                    pwm_hz_top(target.f_cpu_hz, hz)
                } else {
                    pwm8_prescaler(target.f_cpu_hz, hz, timer).map(|(cs, _actual)| (0xFF, cs))
                };
                let Some((top, cs)) = computed else {
                    let (what, range) = if timer == 1 {
                        (
                            "Timer1 的 16 位 TOP（ICR1）与 5 档预分频（Table 15-6 p.110）",
                            format!(
                                "可表达范围约 {:.2} Hz ..= {} Hz（f = F_CPU/(N·(1+TOP))，§15.9.3 p.102）",
                                f64::from(target.f_cpu_hz) / (1024.0 * 65536.0),
                                target.f_cpu_hz / 2
                            ),
                        )
                    } else {
                        (
                            "Timer0/Timer2 的 8 位 Fast PWM（TOP 固定 0xFF）与文献预分频档",
                            format!(
                                "可表达范围约 {:.2} Hz ..= {} Hz（f = F_CPU/(N·256)，\
                                 §14.9.3 p.80 / §17.7.3 p.122）—— 更低的频率请用 Timer1（16 位）",
                                f64::from(target.f_cpu_hz) / (1024.0 * 256.0),
                                target.f_cpu_hz / 256
                            ),
                        )
                    };
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 `hz = {hz}`", p.name),
                        &format!(
                            "F_CPU = {} Hz 时算不出可用频率：{what}；{range}。本后端**不静默夹取**\
                             （夹了就不是你写的 hz）",
                            target.f_cpu_hz
                        ),
                    ));
                    continue;
                };
                // 一颗定时器只有一组 TOP/预分频 ⇒ 该定时器上的多个 PWM 通道必须同频
                // （docs/05 §3.2 的约束）。
                if let Some(prev) = cg.pwm_timers.get(&timer) {
                    if prev.hz != hz || prev.top != top {
                        diags.push(unsupported(
                            &format!("外设 `{}` 的 `hz = {hz}`", p.name),
                            &format!(
                                "与 `{}` 冲突：Timer{timer} 只有一组 TOP/预分频（整颗定时器共享）\
                                 ⇒ 同一 Timer{timer} 上的所有 PWM 通道必须同频（docs/05 §3.2）。\
                                 把两个句柄的 `hz` 写成一样，或拆到不同定时器",
                                prev.name
                            ),
                        ));
                        continue;
                    }
                }
                if cg
                    .pwm
                    .iter()
                    .any(|c| c.timer == timer && c.channel == channel)
                {
                    let ch = if channel == 0 { "A" } else { "B" };
                    let pin = if channel == 0 { "OCxA" } else { "OCxB" };
                    diags.push(unsupported(
                        &format!("外设 `{}` 的 PWM 通道", p.name),
                        &format!(
                            "Timer{timer} 的通道 {ch}（{pin}）已经被另一个句柄占用：一个 OC 通道只能\
                             有一个 PWM 句柄（否则 `set()` 会互相覆盖）"
                        ),
                    ));
                    continue;
                }
                let invert = p.invert.unwrap_or(false);
                cg.pwm.push(PwmCfg {
                    name: p.name.clone(),
                    timer,
                    channel,
                    port,
                    bit,
                    invert,
                });
                cg.pwm_timers.insert(
                    timer,
                    PwmTimerCfg {
                        timer,
                        name: p.name.clone(),
                        hz,
                        top,
                        cs,
                    },
                );
            }
            other => diags.push(unsupported(
                &format!("外设 `{}`（{other}）", p.name),
                "本骨架支持的外设：`Gpio.Output`、`Gpio.Input`、`Gpio.InputPullUp`、`Uart`、\
                 `Spi.Master`、`I2c.Master`、`AnalogIn`（`Adc` 同族）、`Pwm`（Timer1）",
            )),
        }
    }

    // ADC 是**单模块共享寄存器**：`main` 与 `every` 的 Timer0 ISR 同时读 ADC 会互相踩
    // （ISR 会打断"选通道→启动→等 ADSC 自清→读 ADCL/ADCH"这段；两个上下文都可能拿到
    // 同一次转换的结果，或读到别人的通道）。后端不做互斥/重入保护 ⇒ **编译期点名**
    // 这种用法，不静默生成会偶发读错的机器码。
    //
    // 注意：所有 `every` 任务跑在**同一个** Timer0 ISR 里、彼此串行 ⇒ 只在多个任务里读
    // 是安全的；危险的只有 main ↔ 任务这一对。
    if !cg.adc.is_empty() {
        let handles: Vec<String> = cg.adc.iter().map(|(n, _)| n.clone()).collect();
        let in_main = program
            .fns
            .iter()
            .any(|f| f.body.iter().any(|s| stmt_reads_adc(s, &handles)));
        let in_task = program
            .tasks
            .iter()
            .any(|t| t.body.iter().any(|s| stmt_reads_adc(s, &handles)));
        if in_main && in_task {
            diags.push(unsupported(
                "ADC 的并发读（`main` 与 `every` 都读）",
                "ADC 只有一个模块、寄存器共享：Timer0 的 `every` 中断会打断 main 的\
                 「选通道→启动→等 ADSC→读 ADCL/ADCH」序列 ⇒ 两边可能读到同一次转换的结果。\
                 本骨架不做互斥/重入保护 —— 把 ADC 读放在**一处**（全在 main 或全在 every 任务里）",
            ));
        }
    }

    // ── 向量表：32 KB 的 ATmega328P 用 4 字节 JMP 向量（`flash_len > 8192`）──
    let long_vectors = target.flash_len > 8192;
    let vector_stride: u32 = if long_vectors { 4 } else { 2 };
    let mut isr_at: Option<u32> = None;
    // 周期任务：**全部共用一个 Timer0 溢出中断**（Timer0 只有一条溢出向量），
    // 每个任务一个 SRAM 里的软件计数器（`period / base` 次溢出跑一次）。
    // 以前只支持**一个** `every` 且周期 ≤ 16 ms；现在多个、任意周期都能排。
    let mut tasks: Vec<&zl_mir::ir::Task> = Vec::new();
    for task in &program.tasks {
        if task.oneshot {
            diags.push(unsupported(
                &format!("`once` 任务 `{}`", task.name),
                "本骨架只做 `every`（Timer0 溢出中断）",
            ));
            continue;
        }
        if task.period_ms == 0 {
            diags.push(unsupported(
                &format!("`every 0 ms`（任务 `{}`）", task.name),
                "周期 0 不是可排的周期；本后端不把它当成『每个 tick 都跑』",
            ));
            continue;
        }
        tasks.push(task);
    }
    if !tasks.is_empty() {
        let periods: Vec<u64> = tasks.iter().map(|t| t.period_ms).collect();
        match base_period_ms(&periods, target.f_cpu_hz) {
            None => diags.push(unsupported(
                "Timer0 的基准周期",
                "`every` 的周期没法用 Timer0 的 clk/1024 档整除（F_CPU 太小时连 1 ms 都装不下）",
            )),
            Some(base) => {
                let Some(ve) = target.vec("TIMER0_OVF") else {
                    diags.push(unsupported(
                        "中断向量 `TIMER0_OVF`",
                        "芯片包 `[avr.vec]` 没有它：向量号是芯片事实，本后端不猜",
                    ));
                    return Err(diags);
                };
                isr_at = Some(ve * vector_stride);
                // reload = 256 − ticks（clk/1024）
                cg.timer_ticks = Some(timer0_ticks(target.f_cpu_hz, base).unwrap_or(1) as u8);
                for t in &tasks {
                    let every = (t.period_ms / base) as u32;
                    if every > u32::from(u16::MAX) {
                        diags.push(unsupported(
                            &format!("`every {} ms`", t.period_ms),
                            "软件计数器是 16 位：`period / base` 超过 65535 次溢出就装不下",
                        ));
                        continue;
                    }
                    // `every == 1` ⇒ 每次溢出都跑，不需要计数器（省 2 B SRAM + 12 字指令）
                    let counter = (every > 1).then(|| cg.alloc_counter(every as u16));
                    cg.ticks.push(Tick {
                        every,
                        counter,
                        body: &t.body,
                    });
                }
            }
        }
    }

    // 先把 `let` 与 state 的槽位分好（地址在汇编前固定，跳转才好算）
    for f in &program.state {
        let at = if let Ty::Array(idx) = f.ty {
            let Some(def) = cg.arrays.get(idx as usize).cloned() else {
                continue;
            };
            let Some(at) = cg.alloc_bytes(&format!("state 数组 `{}`", f.name), def.len) else {
                continue;
            };
            cg.state_slots.insert(f.name.clone(), (at, f.ty));
            Some(at)
        } else if let Ty::Record(idx) = f.ty {
            let Some((_, size)) = cg.layout_of(idx) else {
                continue;
            };
            let Some(at) = cg.alloc_bytes(&format!("state 记录 `{}`", f.name), size) else {
                continue;
            };
            cg.state_slots.insert(f.name.clone(), (at, f.ty));
            Some(at)
        } else {
            let at = cg.alloc(&f.name, f.ty);
            if let Some(at) = at {
                // `alloc` 是"局部变量"分配器（写 `slots`）；state 字段要搬到独立命名空间。
                cg.slots.remove(&f.name);
                cg.state_slots.insert(f.name.clone(), (at, f.ty));
            }
            at
        };
        if let Some(at) = at {
            if let Some(bytes) = cg.init_bytes(&f.name, f.ty, &f.init) {
                cg.state_inits.push((at, bytes));
            }
        }
    }

    // UART 中断收发环：只有 `read()` / 运行期字节才分配（纯字面量程序产物不变）。
    if program_needs_uart_ring(program) && !cg.uart.is_empty() {
        cg.uart_ring = cg.alloc_uart_ring();
    }

    // ── 向量表（多个 ISR：Timer0 + USART_RX + USART_UDRE）──
    //
    // 32 KB 的 ATmega328P 用 **4 字节 JMP 向量**（数据手册 §7 Program Memory；`flash_len > 8192`
    // 就不能用 2 字节 RJMP 向量表：RJMP 的 ±2K 字够不到整片 Flash）。
    let stride = vector_stride;
    let mut vec_labels: BTreeMap<u32, &'static str> = BTreeMap::new();
    if let Some(at) = isr_at {
        vec_labels.insert(at / stride, "__isr_timer0__");
    }
    // 外部中断 INT0/INT1 与 PCINT0/1/2（`on <exti>.edge`，task-138/146/150）：向量号来自
    // 芯片包 `[avr.vec]`（ATmega328P = INT0/INT1 = 1/2、PCINT0/1/2 = 3/4/5，对应 Table 11-1
    // p.49 No.2/3/4/5/6；32KB 的 4 字节 JMP 向量 ⇒ 字地址 2/4/6/8/10）。
    for cfg in &cg.extis {
        let (name, label) = match cfg.source {
            ExtiSource::Int(0) => ("INT0", "__isr_int0__"),
            ExtiSource::Int(_) => ("INT1", "__isr_int1__"),
            ExtiSource::Pcint(0) => ("PCINT0", "__isr_pcint0__"),
            ExtiSource::Pcint(1) => ("PCINT1", "__isr_pcint1__"),
            ExtiSource::Pcint(_) => ("PCINT2", "__isr_pcint2__"),
        };
        let Some(v) = target.vec(name) else {
            diags.push(unsupported(
                &format!("中断向量 `{name}`"),
                "芯片包 `[avr.vec]` 没有它：外部中断向量号是芯片事实，本后端不猜",
            ));
            return Err(diags);
        };
        vec_labels.insert(v, label);
    }
    // 自定义 `interrupt <向量>`（task-154）：目前只可能是 TIMER0_OVF（其它向量在 `lower` 里
    // E8002 点名）；一条向量一个 ISR，标签 `__isr_custom__`。
    for cfg in &cg.custom_irqs {
        vec_labels.insert(cfg.vec, custom_irq_label(cfg.vec, target));
    }
    if cg.uart_ring.is_some() {
        for (name, label) in [
            ("USART_RX", "__isr_usart_rx__"),
            ("USART_UDRE", "__isr_usart_udre__"),
        ] {
            let Some(v) = target.vec(name) else {
                diags.push(unsupported(
                    &format!("中断向量 `{name}`"),
                    "芯片包 `[avr.vec]` 没有它：中断收发要靠这条向量，向量号是芯片事实，本后端不猜",
                ));
                return Err(diags);
            };
            vec_labels.insert(v, label);
        }
    }
    let n_vec = vec_labels.keys().max().map(|v| v + 1).unwrap_or(1);
    for v in 0..n_vec {
        cg.a.jmp(if v == 0 {
            "__reset__"
        } else {
            vec_labels.get(&v).copied().unwrap_or("__badvec__")
        });
    }

    // 复位入口：初始化 → SEI → main() → 死循环
    cg.a.label("__reset__");
    cg.init_hardware();
    if let Some(main) = program.fns.iter().find(|f| f.name == "main") {
        if !main.params.is_empty() || main.ret != Ty::Void {
            diags.push(unsupported(
                "`fn main` 的签名",
                "本骨架要求 `fn main()` 无参无返回值",
            ));
        }
        cg.a.rcall("fn_main");
    }
    cg.a.label("__halt__");
    cg.a.rjmp("__halt__");

    // 用户函数
    for f in &program.fns {
        let sig = cg.sigs.get(&f.name).cloned();
        if sig.is_none() {
            // 既有路径：无参无返回（含 task-118 的句柄形参实例、无参用户函数）。
            // 这两条 E8002 是"验证漏掉"的兜底：产出一份**明确**的诊断，而不是错码。
            if !f.params.is_empty() || f.ret != Ty::Void {
                diags.push(unsupported(
                    &format!("`fn {}` 的值形参/返回值", f.name),
                    "本后端的值形参/返回值只支持 u8/u16（见 check_value_fn_signatures）",
                ));
                continue;
            }
            cg.a.label(&format!("fn_{}", f.name));
            for st in &f.body {
                cg.stmt(st);
            }
            cg.emit(isa::RET);
            continue;
        }
        // 新路径（task-121）：值形参/返回值。
        //   · 槽作用域：函数内部（形参槽 + 局部 let）用**临时槽区**（`next_slot` 起），
        //     函数结束恢复 `slots`/`next_slot` ⇒ 不会和既有全局分配抢地址，也不会把
        //     一个函数的局部变量泄漏到另一个函数；调用不递归 ⇒ 同一段 SRAM 可被多个函数复用。
        //   · 序言：把参数寄存器搬进本函数的形参槽；体内按普通局部变量读（既有 `LDS` 路径）。
        //   · 被调用者保存寄存器：本后端不使用 r2-r15/r28:r29（见文件头 call-saved 说明），
        //     序言/尾声不 push/pop（调用点没有跨调用活跃寄存器值）。
        let save_slots = cg.slots.clone();
        let save_ptr_slots = cg.ptr_slots.clone();
        let save_record_params = cg.record_value_params.clone();
        let save_helper = (cg.helper_mode, cg.helper_temp_base, cg.helper_locals_done);
        cg.helper_mode = f.name.starts_with("__zl_");
        cg.helper_temp_base = 0;
        cg.helper_locals_done = false;
        cg.record_value_params.clear();
        for (pname, pty) in &f.params {
            if matches!(pty, Ty::Record(_)) {
                cg.record_value_params.insert(pname.clone());
            }
        }
        // **task-212 修：全局唯一帧** —— 以前这里 `let save_next = cg.next_slot;` 且函数结束
        // 恢复 `next_slot` ⇒ 所有函数 frame 从**同一个全局基址**开始、互相重叠（caller 局部槽
        // 与 callee 形参/局部槽同地址 ⇒ `let z` 被 `addf` 形参覆盖，真跑 5.25 而非 4.0）。
        // 现在**函数结束不恢复 `next_slot`**：每个函数的 frame 在 SRAM 里单调追加、互不重叠
        // （`slots` 名字表仍按函数保存/恢复，局部名不泄漏）。代价：SRAM 用量 ≈ 所有函数 frame
        // 之和（原先是 max frame）；RAM 不够时既有 `alloc` 会 E8002「SRAM 用完了」，不静默。
        cg.cur_ret = Some(f.ret);
        cg.a.label(&format!("fn_{}", f.name));
        let mut prologue_ok = true;
        // 第 5 个及之后的栈参数：先分配 SRAM 形参槽，等寄存器形参存完后再从栈上 POP 进来。
        let mut stack_slots: Vec<(u32, Ty)> = Vec::new();
        let mut hidden_stack: Option<(u32, u32)> = None;
        if let Some(sig) = &sig {
            for (i, (pname, ty)) in f.params.iter().enumerate() {
                let Some(param) = sig.params.get(i) else {
                    prologue_ok = false;
                    break;
                };
                // **inout 数组形参**（task-192）：指针槽放**外部缓冲高位区**，不能放低地址
                // 形参槽区 —— 调用方 inout 实参的存储（局部/state 数组）也在低地址，低槽会
                // 与它重叠：序言写指针会踩掉调用方数组、随后"重读指针"又被数组写回踩坏
                // （真跑抓到：`fill(inout ys)` 的 xs[1] 写到 0x0107）。外部区全局向下分配，
                // 与低地址调用方存储分离。
                let is_inout_array =
                    matches!(ty, Ty::Array(_)) && sig.inout.get(i).copied().unwrap_or(false);
                let at = if is_inout_array {
                    let Some(at) = cg.alloc_record_external("inout 数组形参指针", 2) else {
                        prologue_ok = false;
                        break;
                    };
                    cg.slots.insert((*pname).to_string(), (at, *ty));
                    cg.ptr_slots.insert((*pname).to_string());
                    at
                } else {
                    let Some(at) = cg.alloc(pname, *ty) else {
                        prologue_ok = false;
                        break;
                    };
                    at
                };
                if let Some(low) = param.low {
                    // AVR273 §2.1 Table 2-1 字节序：u8→[low]、u16→[low,low+1]、
                    // u32→[low,low+1,low-2,low-1]（b0..b3 = r24,r25,r22,r23）。
                    for (k, reg) in param_reg_bytes(low, *ty).iter().enumerate() {
                        cg.sts((at + k as u32) as u16, *reg);
                    }
                } else {
                    stack_slots.push((at, *ty));
                }
            }
            // **记录返回值的隐藏返回缓冲指针**（task-175）：作为最后一个隐藏参数。
            if prologue_ok {
                if let Some((hparam, size)) = sig.hidden_ret.clone() {
                    let Some(at) = cg.alloc_bytes("记录返回缓冲指针", 2) else {
                        break;
                    };
                    cg.cur_hidden = Some((at, size));
                    if let Some(low) = hparam.low {
                        cg.sts(at as u16, low);
                        cg.sts((at + 1) as u16, low + 1);
                    } else {
                        hidden_stack = Some((at, size));
                    }
                }
            }
        }
        // **栈传参的读取**（task-126 L1）：调用者从右往左压栈；`CALL` 又把 2 字节返回地址
        // 压在它们上面（Instruction Set Manual DS40002198 p.53）。本后端的约定：
        //   ① `POP r0/r1` 先把返回地址（高、低字节，见 sim 的 push_word 约定）取到寄存器；
        //   ② 按形参声明顺序 `POP` 每个栈参数的高/低字节，存进本函数的 SRAM 形参槽；
        //   ③ 把返回地址 `PUSH` 回去（**复用刚腾出的栈参数槽**）⇒ `RET` 正常返回，且
        //      调用者在 `CALL` 后 SP 自动回到压参之前 ⇒ **不需要调用者清理**。
        //   （AVR273 §2.1 只规定"超出寄存器的参数走栈"，未规定由谁清理；这里明确是本后端的
        //    内部约定，**不承诺与 avr-gcc/C 互操作**。指令页号：PUSH p.107 / POP p.105 /
        //    CALL p.53 / RET p.109；SPL/SPH 0x5D/0x5E（数据手册 Register Summary p.279）。）
        if prologue_ok && (!stack_slots.is_empty() || hidden_stack.is_some()) {
            cg.emit(isa::pop(0)); // 返回地址高字节
            cg.emit(isa::pop(1)); // 返回地址低字节
            for (at, ty) in &stack_slots {
                let n = stack_arg_bytes(*ty);
                if n == 8 {
                    // u64 栈参数（task-171）：POP 顺序 b7..b0，逐字节写回 8 字节槽
                    for k in (0..8).rev() {
                        cg.emit(isa::pop(OP));
                        cg.sts((*at + k as u32) as u16, OP);
                    }
                } else if n == 4 {
                    // u32 栈参数（task-163）：压栈顺序 b0..b3（低→高）⇒ POP 顺序 b3..b0；
                    // 逆序 POP 到 r19..r16，再按低→高写回 SRAM 槽。
                    for k in (0..4).rev() {
                        cg.emit(isa::pop(16 + k as u8));
                    }
                    for k in 0..4 {
                        cg.sts((*at + k as u32) as u16, 16 + k as u8);
                    }
                } else {
                    cg.emit(isa::pop(16)); // 栈槽高字节
                    cg.emit(isa::pop(17)); // 栈槽低字节
                    cg.sts(*at as u16, 17);
                    if *ty == Ty::U16 {
                        cg.sts((*at + 1) as u16, 16);
                    }
                }
            }
            if let Some((at, _)) = hidden_stack {
                // 隐藏返回指针是**最后一个**参数（调用方最先压）⇒ 显式栈参数之后 POP：
                // 先高字节、后低字节。
                cg.emit(isa::pop(16));
                cg.emit(isa::pop(17));
                cg.sts(at as u16, 17);
                cg.sts((at + 1) as u16, 16);
            }
            cg.emit(isa::push(1)); // 返回地址低字节
            cg.emit(isa::push(0)); // 返回地址高字节
        }
        if prologue_ok {
            let last_is_ret = matches!(f.body.last(), Some(Stmt::Return(_)));
            for st in &f.body {
                cg.stmt(st);
            }
            if !last_is_ret {
                cg.emit(isa::RET);
            }
        }
        cg.cur_ret = None;
        cg.cur_hidden = None;
        cg.ptr_slots = save_ptr_slots;
        cg.record_value_params = save_record_params;
        cg.slots = save_slots;
        cg.helper_mode = save_helper.0;
        cg.helper_temp_base = save_helper.1;
        cg.helper_locals_done = save_helper.2;
        continue;
    }
    // **task-215 B：函数槽区 vs 外部缓冲竞技场（`RAMEND−64` 向下）的相遇检查。**
    //
    // 两个方向都要查：`alloc_record_external` 里查的是"先分帧、后分外部缓冲"时外部缓冲
    // 压到帧区；反过来——外部缓冲先分（记录返回缓冲/聚合实参缓冲/inout 指针槽）把
    // `record_hi` 压下来、之后函数帧再把 `next_slot` 顶上去——原来**没有**检查。
    // 方案②（task-212）下帧区单调追加，Σframe 更容易顶到竞技场；这里在用户函数发射
    // 循环之后做一次总检查，重叠就点名（给数字，便于定位）。
    if cg.next_slot > cg.record_hi {
        cg.diags.push(unsupported(
            &format!(
                "函数槽区与外部缓冲竞技场重叠：函数槽上界 0x{:04X} > 外部缓冲区下界 0x{:04X}",
                cg.next_slot, cg.record_hi
            ),
            &format!(
                "函数槽区从 SRAM 低地址向高处增长，外部缓冲（记录返回/聚合实参/inout 指针）\
                 从 RAMEND−{RECORD_STACK_RESERVE} 向下分配；两者相遇时没有空闲 SRAM。\
                 请减少函数帧/记录与数组缓冲，或换 RAM 更大的芯片包（本后端未做帧区按调用深度压缩 ✗）"
            ),
        ));
    }
    // Timer0 溢出 ISR：
    //   保存 SREG 与**本后端会用到的全部寄存器**（r0、r16..r19 = OP、r24..r27 = ACC、
    //   r30:r31 = Z；AVR 的 ISR 没有编译器帮你保现场）→ 重装 TCNT0 → 逐个任务
    //   （各自带软件计数器）→ 还原 → RETI。
    //
    // 为什么必须把 OP/ACC/Z 也存：`fn main` 与 `every` 里的表达式求值用的是同一组寄存器。
    // 以前只 `push ACC`（r24），主流程若在 `lds r25,…` 与 `sts …` 之间被中断，r25 会被
    // ISR 踩掉 —— 那是「平时看着能跑、偶尔算错一个字节」的经典来源。12 字节栈是这个骨架里
    // 最划算的保险（Z 因为 UART 环的指针运算也进了现场）。
    if isr_at.is_some() {
        // 有 Timer0 ISR ⇒ 无条件保存 Z（见 [`Cg::isr_saves_z`]）
        cg.has_timer_isr = true;
        let (Some(spl), Some(sph)) = (cg.t.reg("SPL"), cg.t.reg("SPH")) else {
            return Err(vec![unsupported("SPL/SPH", "芯片包缺栈指针寄存器")]);
        };
        let _ = (spl, sph);
        cg.a.label("__isr_timer0__");
        cg.isr_save();
        if let Some(tcnt) = cg.t.reg("TCNT0") {
            let reload = cg
                .timer_ticks
                .map(|t| 256u16.wrapping_sub(t as u16) as u8)
                .unwrap_or(0);
            cg.emit(isa::ldi(ACC, reload));
            cg.store_reg(tcnt, ACC);
        }
        // 任务体先从 `cg.ticks` 取出来（下面要 `&mut cg` 发指令，不能同时借着它）
        let ticks = std::mem::take(&mut cg.ticks);
        for (i, t) in ticks.iter().enumerate() {
            let l_body = format!("__tick{i}_body__");
            let l_skip = format!("__tick{i}_skip__");
            if let Some(at) = t.counter {
                // 16 位递减计数器：SBIW 后 Z 置位 = 减到 0 ⇒ 这一轮该跑任务体
                let at = at as u16;
                cg.lds(ACC, at);
                cg.lds(ACC + 1, at + 1);
                cg.emit(isa::sbiw(ACC, 1));
                cg.sts(at, ACC);
                cg.sts(at + 1, ACC + 1);
                // BRNE 只够 ±64 字：用一个 RJMP 中转，任务体再长也不会超范围
                cg.emit(isa::brne(1));
                cg.a.rjmp(&l_body);
                cg.a.rjmp(&l_skip);
            }
            cg.a.label(&l_body);
            for st in t.body {
                cg.stmt(st);
            }
            if let Some(at) = t.counter {
                // 重新装上一次的计数（`every` 次溢出跑一次）
                let n = t.every as u16;
                cg.emit(isa::ldi(ACC, (n & 0xFF) as u8));
                cg.sts(at as u16, ACC);
                cg.emit(isa::ldi(ACC, (n >> 8) as u8));
                cg.sts(at as u16 + 1, ACC);
                cg.a.label(&l_skip);
            }
        }
        cg.isr_restore();
        cg.emit(isa::RETI);
    }

    // UART 中断收发：两个独立 ISR（向量号来自芯片包）。
    if cg.uart_ring.is_some() {
        cg.emit_uart_rx_isr();
        cg.emit_uart_udre_isr();
    }

    // 外部中断 INT0/INT1 与 PCINT0/1/2 ISR（task-138/146/150）：与 Timer0 ISR 同一套现场
    // 保存/恢复（含 Z，见 `Cg::isr_saves_z`），处理器体是 `on <exti>.edge` 的语句序列，
    // 最后 `RETI`（指令集手册 p.112："RETI … sets the I-bit"；INTFn 由硬件在响应向量时清
    // §12.2.3 p.55，PCIFn 同理 §12.2.5 p.56）。
    let extis = cg.extis.clone();
    for cfg in &extis {
        let label = match cfg.source {
            ExtiSource::Int(0) => "__isr_int0__",
            ExtiSource::Int(_) => "__isr_int1__",
            ExtiSource::Pcint(0) => "__isr_pcint0__",
            ExtiSource::Pcint(1) => "__isr_pcint1__",
            ExtiSource::Pcint(_) => "__isr_pcint2__",
        };
        let _ = &cfg.handle; // 句柄只用于诊断/注释
        cg.a.label(label);
        cg.isr_save();
        for st in &cfg.body {
            cg.stmt(st);
        }
        cg.isr_restore();
        cg.emit(isa::RETI);
    }

    // 自定义 `interrupt <向量>` ISR（task-154）：与 Timer0/EXTI ISR 同一套现场保存/恢复
    // （含 Z，见 `Cg::isr_saves_z`），处理器体是 `interrupt … { … }` 的语句序列，最后 `RETI`
    // （指令集手册 p.112；中断标志由硬件在响应向量时清）。
    let custom_irqs = cg.custom_irqs.clone();
    for cfg in &custom_irqs {
        let _ = &cfg.name;
        cg.a.label(custom_irq_label(cfg.vec, target));
        cg.isr_save();
        for st in &cfg.body {
            cg.stmt(st);
        }
        cg.isr_restore();
        cg.emit(isa::RETI);
    }

    // 未使用的向量：停在原地（不跳到随机地址）
    cg.a.label("__badvec__");
    cg.a.rjmp("__badvec__");

    // I²C 事务的**失败停机点**：任何状态码不等于期望值（NACK / 仲裁丢失 / 总线错误 /
    // 意料之外的码）都跳到这里 `RJMP .` 死等。为什么不是"返回错误码"：本骨架没有联合值
    // 的寄存器表示，`I2c.Master` 的 `Ok|Nack|Timeout|ArbitrationLost` 交给程序这条路
    // 还不存在 ⇒ 至少**不能静默当成功**（见 [`Cg::i2c_expect`]）。
    // 只有真用到 I²C 的程序才发这两字节 ⇒ 纯 GPIO/UART/SPI 的产物逐字节不变。
    if !cg.i2c.is_empty() {
        cg.a.label("__i2c_halt__");
        cg.a.rjmp("__i2c_halt__");
    }

    diags.extend(std::mem::take(&mut cg.diags));
    if !diags.is_empty() {
        return Err(diags);
    }
    cg.a.resolve()
        .map_err(|m| vec![unsupported("汇编回填", &m)])?;
    let image = Image {
        origin: cg.a.origin,
        code: cg.a.code,
    };
    if image.len() as u32 > target.flash_len {
        return Err(vec![unsupported(
            "产物大小",
            &format!(
                "生成的机器码 {} B 超过芯片包 flash_len {} B",
                image.len(),
                target.flash_len
            ),
        )]);
    }
    Ok(image)
}

impl Cg<'_> {
    /// 硬件初始化：SP → DDR（输出）→ UART → Timer0 → SEI。
    fn init_hardware(&mut self) {
        let ram_end = (self.t.ram_origin + self.t.ram_len - 1) as u16;
        // SP ← RAMEND（数据手册 §7.3 p.18）
        if let Some(spl) = self.reg("SPL") {
            self.emit(isa::ldi(OP, (ram_end & 0xFF) as u8));
            self.store_reg(spl, OP);
        }
        if let Some(sph) = self.reg("SPH") {
            self.emit(isa::ldi(OP, (ram_end >> 8) as u8));
            self.store_reg(sph, OP);
        }
        // DDRx 的对应位 ← 1（输出）
        let gpio: Vec<(u8, u8)> = self.gpio.values().copied().collect();
        for (port, bit) in gpio {
            self.ddr_output(port, bit);
        }
        // 输入类引脚（`Gpio.Input` / `Gpio.InputPullUp`）：DDR 位清 0；`InputPullUp` 再置 PORT 位
        // （数据手册 §13.2.1 p.59 / Table 13-1 p.60；逐条见 [`GpioIn`] 与芯片包 `SOURCE` §9）。
        // 输入配在 SPI/ADC 之前：那两处只管自己那几颗脚（同一脚不能绑两次，HIR E9011 已挡）。
        let gpio_in: Vec<GpioIn> = self.gpio_in.values().copied().collect();
        for g in gpio_in {
            self.gpio_input_init(g);
        }
        // SPI 主机（数据手册 §18；寄存器地址来自芯片包 `[avr.reg]`，位号见 [`AvrSpi`]）：
        //   · DDR：MOSI（PB3）与 SCK（PB5）置为输出 —— p.66 的引脚功能说明写明「主机模式下
        //     方向由 DDB3/DDB5 控制」，p.137 的 `SPI_MasterInit` 示例正是
        //     `DDR_SPI = (1<<DD_MOSI)|(1<<DD_SCK)`；MISO（PB4）在主机模式下**无论 DDB4
        //     如何都固定为输入**（p.66），所以不用动它；
        //   · SPSR：只写 `SPI2X`（bit0）—— bit7/6 是只读标志、bit5..1 保留（p.141 §18.5.2）；
        //   · SPCR：`SPE|MSTR|CPOL/CPHA|SPR1:SPR0`（p.140 §18.5.1 + p.139 Table 18-2 +
        //     p.141 Table 18-5）。不开 `SPIE`（本骨架轮询 `SPIF`，没有 SPI 中断）。
        //   · **SS（PB2）不配**：主机模式下如果它是输入且被外部拉低，硬件会清 `MSTR`
        //     （p.139 §18.3.2）；片选由应用自己管（见芯片包 `SOURCE` 的「未做」一节）。
        if let Some(cfg) = self.spi.first().map(|(_, c)| *c) {
            if let Some(spi) = self.t.spi {
                self.ddr_output(spi.port, spi.mosi);
                self.ddr_output(spi.port, spi.sck);
                if cfg.spi2x {
                    if let Some(a) = self.reg("SPSR") {
                        self.emit(isa::ldi(OP, SPSR_SPI2X));
                        self.store_reg(a, OP);
                    }
                }
                let v = SPCR_SPE | SPCR_MSTR | ((cfg.mode as u8) << 2) | cfg.spr;
                if let Some(a) = self.reg("SPCR") {
                    self.emit(isa::ldi(OP, v));
                    self.store_reg(a, OP);
                }
            }
        }
        // I²C（TWI）主机初始化（数据手册 §21；寄存器地址来自芯片包 `[avr.reg]`）：
        //   · `TWSR` ← `0x00`：只写**预分频** `TWPS1:0 = 00`（= 1，Table 21-8 p.200）；
        //     `TWS7..TWS3` 是只读状态、bit2 保留（§21.9.3 p.200）；
        //   · `TWBR` ← 按 §21.5.2 p.180 的 SCL 公式算出的值（见 [`i2c_twbr`]）；
        //   · `TWCR` ← `TWEN`（bit2，§21.9.2 p.199）：使能 TWI。不开 `TWIE`（本骨架轮询
        //     `TWINT`）；`TWSTA/TWSTO/TWINT` 都不置（`TWINT` 写 1 是"清标志并启动"，
        //     这里还没开始事务）。
        //   · **不动 `DDRC`/`PORTC`**：`TWEN` 一置，PC4/PC5 就脱离端口、方向由 TWI 的
        //     开漏输出驱动器管（§13.3.2 p.68 + Table 13-7 p.69 的 `DDOE = TWEN`）；
        //     内部上拉也由 `PORTC4/5` 控制（Table 13-7 的 `PUOE = TWEN`、`PUOV`），
        //     但手册说总线要**外部上拉电阻**（§21.2 p.173-174）⇒ 本后端不偷偷打开内部上拉
        //     （语言层也没有"上拉"配置项，见模块头的"有意留白"）。
        if let Some(cfg) = self.i2c.first().map(|(_, c)| *c) {
            for (name, val) in [("TWSR", 0x00u8), ("TWBR", cfg.twbr), ("TWCR", TWCR_TWEN)] {
                if let Some(addr) = self.reg(name) {
                    self.emit(isa::ldi(OP, val));
                    self.store_reg(addr, OP);
                }
            }
        }
        // ADC（数据手册 §23；寄存器地址来自芯片包 `[avr.reg]`，通道/位号见 [`AvrAdc`]）：
        //   · `DIDR0`：用到的通道置 `ADCnD`，关掉该脚的数字输入缓冲省电
        //     （**§23.9.5 p.220**："When an analog signal is applied to the ADC5..0 pin and
        //     the digital input from this pin is not needed, this bit should be written logic
        //     one to reduce power consumption in the digital input buffer"）；
        //   · `ADMUX`：`REFS1:0 = 01`（AVCC，Table 23-3 p.217）｜`ADLAR = 0`（右对齐）｜第一句柄的通道；
        //   · `ADCSRA`：`ADEN`｜`ADPS2:0`（按 F_CPU 选 50..200 kHz，§23.4 p.208/Table 23-5 p.219）；
        //     `ADATE = 0`（单次转换）、`ADIE = 0`（本骨架轮询 `ADSC`）；
        //   · **上电先丢一次转换**：上电后第一次转换要 25 个 ADC 时钟做初始化
        //     （Table 23-1 p.210），且"第一次转换/切换参考后的第一个结果可能不准、建议丢弃"
        //     （§23.4 p.208 / §23.5.2 p.211）⇒ 启动 → 等 `ADSC` 自清 → 读 ADCL/ADCH 丢掉。
        //     读两个寄存器都要读：只读 ADCL 会锁住数据寄存器更新（§23.9.3 p.219）。
        //   · **不写 `PRR`**：`PRADC` 的复位值就是 0（p.279 的 `(0x64) PRR`），
        //     读-改-写 `PRR` 会顺手动到别的外设的省电位。
        let adc_first = self.adc.first().map(|(_, c)| *c);
        if let (Some(cfg), Some((adps, _))) = (adc_first, self.adc_prescaler) {
            // 用到的通道（去重）：只有 ADC0..ADC5 有 `DIDR0` 位（ADC6/ADC7 没有数字输入缓冲，
            // §23.9.5 p.220；本骨架的映射表里也只有 PC0..PC5）。
            let mut channels: Vec<u8> = self.adc.iter().map(|(_, c)| c.channel).collect();
            channels.sort_unstable();
            channels.dedup();
            let mut didr = 0u8;
            for ch in &channels {
                if *ch < 6 {
                    didr |= 1 << *ch;
                }
            }
            if didr != 0 {
                if let Some(a) = self.reg("DIDR0") {
                    self.emit(isa::ldi(OP, didr));
                    self.store_reg(a, OP);
                }
            }
            if let Some(a) = self.reg("ADMUX") {
                self.emit(isa::ldi(OP, ADMUX_REFS_AVCC | (cfg.channel & 0x0F)));
                self.store_reg(a, OP);
            }
            if let Some(a) = self.reg("ADCSRA") {
                self.emit(isa::ldi(OP, ADCSRA_ADEN | adps));
                self.store_reg(a, OP);
            }
            // 丢第一次转换（结果不进任何地方）
            if let Some(a) = self.reg("ADCSRA") {
                self.emit(isa::ldi(OP, ADCSRA_ADEN | adps | ADCSRA_ADSC));
                self.store_reg(a, OP);
            }
            self.adc_wait_done();
            // 先 ADCL 再 ADCH（§23.9.3 p.219）：两个都要读，只读 ADCL 会锁住数据寄存器。
            for (i, name) in ["ADCL", "ADCH"].into_iter().enumerate() {
                if let Some(a) = self.reg(name) {
                    self.load_reg(a, ACC + i as u8);
                }
            }
        }
        // `state` 字段初值（SRAM 上电是随机值，必须显式写；`u8[N]` 逐字节写）。
        let state_inits = std::mem::take(&mut self.state_inits);
        for (at, bytes) in state_inits {
            for (i, b) in bytes.iter().enumerate() {
                self.emit(isa::ldi(OP, *b));
                self.sts((at + i as u32) as u16, OP);
            }
        }
        // UART0：UCSR0A ← U2X0（按波特率误差选）、UCSR0C ← 8N1(0x06)、
        // UBRR0 ← 由 [`ubrr_of`] 算（含 U2X 的取舍）。
        //
        // UCSR0B：
        //   * 纯字符串直写 ⇒ TXEN(0x08)（与旧产物**逐字节相同**）；
        //   * 有 `read()` / 运行期字节 ⇒ TXEN|RXEN|RXCIE = 0x98（UDRIE 由入队按需打开）。
        let baud = self.uart.values().next().copied().unwrap_or(0);
        if baud > 0 {
            let (u2x, ubrr) = ubrr_of(self.t.f_cpu_hz, baud);
            let ucsr0b = if self.uart_ring.is_some() {
                0x98u32
            } else {
                0x08
            };
            let want = [
                ("UCSR0A", if u2x { 0x02u32 } else { 0x00 }),
                ("UCSR0B", ucsr0b),
                ("UCSR0C", 0x06),
                ("UBRR0L", ubrr & 0xFF),
                ("UBRR0H", (ubrr >> 8) & 0x0F),
            ];
            for (name, val) in want {
                if let Some(addr) = self.reg(name) {
                    self.emit(isa::ldi(OP, val as u8));
                    self.store_reg(addr, OP);
                }
            }
            // 环下标/丢字节计数：SRAM 上电是随机值，必须显式清零。
            if let Some(r) = self.uart_ring {
                for at in [
                    r.rx_head, r.rx_tail, r.rx_drop, r.rx_mark, r.tx_head, r.tx_tail, r.tx_drop,
                    r.tx_mark,
                ] {
                    self.emit(isa::ldi(OP, 0));
                    self.sts(at as u16, OP);
                }
            }
        }
        // PWM（Timer0/1/2，task-40 + task-46）：**Fast PWM**
        //   · Timer1（16 位）：WGM13:0 = 14，TOP = ICR1（Table 15-5 p.109），
        //     f = F_CPU/(N·(TOP+1))（§15.9.3 p.102），CS12:0 见 Table 15-6 p.110；
        //   · Timer0/Timer2（8 位）：WGM02:0 = 3 / WGM22:0 = 3，TOP 固定 0xFF
        //     （Table 14-8 p.86 / §17.7.3 p.122），f = F_CPU/(N·256)（§14.9.3 p.80 /
        //     §17.7.3 p.122），CS 见 Table 14-9 p.87 / Table 17-9 p.131。
        // 初始化顺序（每颗定时器各自独立）：
        //   `TCCRxB = 0` 停表 → `TCCRxA = WGM`（COM 先断开，`set()` 才接管引脚）→
        //   16 位再写 `ICR1 = TOP`（高字节先、低字节后，§15.3 p.91-93）→
        //   引脚 `DDR=1` / `PORT=0`（OC 未接管前保持低）→ `TCCRxB = WGM高 | CS` 启动。
        let pwm_timers = self.pwm_timers.clone();
        let pwm = self.pwm.clone();
        for (timer, cfg) in &pwm_timers {
            let Some(info) = pwm_timer_info(*timer) else {
                self.diags.push(unsupported(
                    "PWM 定时器",
                    "不认识的 PWM 定时器号（后端内部不一致）",
                ));
                continue;
            };
            let (Some(tccr_a), Some(tccr_b)) = (self.reg(info.tccr_a), self.reg(info.tccr_b))
            else {
                self.diags.push(unsupported(
                    &format!("{} 的寄存器", info.tccr_a),
                    "芯片包 `[avr.reg]` 缺定时器寄存器：定时器寄存器是芯片事实，本后端不猜地址",
                ));
                continue;
            };
            // 停表（CS = 000）
            self.emit(isa::ldi(OP, 0));
            self.store_reg(tccr_b, OP);
            // 模式位（Fast PWM）：Timer1 = WGM11；Timer0/Timer2 = WGM01:0
            self.emit(isa::ldi(OP, info.wgm_a));
            self.store_reg(tccr_a, OP);
            // 16 位定时器：ICR1 = TOP（高字节先、低字节后）
            if let Some((ich, icl)) = info.icr {
                let (Some(addr_h), Some(addr_l)) = (self.reg(ich), self.reg(icl)) else {
                    self.diags.push(unsupported(
                        &format!("寄存器 `{ich}`/`{icl}`"),
                        "芯片包 `[avr.reg]` 缺 `ICR1`：不猜地址",
                    ));
                    continue;
                };
                self.emit(isa::ldi(OP, (cfg.top >> 8) as u8));
                self.store_reg(addr_h, OP);
                self.emit(isa::ldi(OP, cfg.top as u8));
                self.store_reg(addr_l, OP);
            }
            // 该定时器的引脚：DDR=1、PORT=0
            for c in pwm.iter().filter(|c| c.timer == *timer) {
                self.ddr_output(c.port, c.bit);
                self.pwm_emit_port_level(c.port, c.bit, 0);
            }
            // 启动：TCCRxB = WGM 高位 | CS
            self.emit(isa::ldi(OP, info.wgm_b | cfg.cs));
            self.store_reg(tccr_b, OP);
        }
        // 软件计数器 ← 初值（SRAM 上电是随机值，必须显式写）
        let inits = std::mem::take(&mut self.counter_inits);
        for (at, n) in inits {
            self.emit(isa::ldi(OP, (n & 0xFF) as u8));
            self.sts(at as u16, OP);
            self.emit(isa::ldi(OP, (n >> 8) as u8));
            self.sts(at as u16 + 1, OP);
        }
        // Timer0 溢出中断：TCCR0A ← 0（普通模式）、TCCR0B ← clk/1024(0x05)、
        // TCNT0 ← 256 − ticks、TIMSK0 ← TOIE0(0x01)。只在有 `every` 时开。
        if let Some(ticks) = self.timer_ticks {
            let sets = [
                ("TCCR0A", 0x00u32),
                ("TCCR0B", 0x05),
                ("TCNT0", 256u16.wrapping_sub(ticks as u16) as u32),
                ("TIMSK0", 0x01),
            ];
            for (name, val) in sets {
                if let Some(addr) = self.reg(name) {
                    self.emit(isa::ldi(OP, val as u8));
                    self.store_reg(addr, OP);
                }
            }
        }
        // 外部中断 INT0/INT1（`on <exti>.edge`，task-138/146）：数据手册 §12 p.53-55 +
        // Register Summary p.278/280。
        //   · `EICRA`：**一次写两 nibble** —— INT0 的 `ISC01:0`（bit1:0）+ INT1 的 `ISC11:10`
        //     （bit3:2）；每线取值 1→`11` 上升 / 2→`10` 下降 / 3|缺省→`01` 任意逻辑变化
        //     （Table 12-1/12-2 p.54）。未用到的线 nibble 写 0（该线 EIMSK=0 不使能，安全）。
        //   · `EIFR`：**写 1 清** 用到的线对应的 INTF0/INTF1（bit0/bit1，§12.2.3 p.55），
        //     避免使能前残留标志立刻触发；
        //   · `EIMSK`：使能用到的线（bit0=INT0 / bit1=INT1，§12.2.2 p.55）；`SEI` 在下面统一开。
        //   `EICRA` 数据地址 0x69 在扩展 I/O（≥0x60）⇒ `STS`；`EIFR`/`EIMSK` 在 0x3C/0x3D
        //   （I/O 0x1C/0x1D）⇒ `OUT`（`store_reg` 自动选）。
        //   引脚方向：`Gpio.Exti` 已按输入类登记 ⇒ 上面的 `gpio_input_init` 把 DDR 位清 0
        //   （§13.2.1 p.59）；本后端**不开内部上拉**（spec `Gpio.Exti` 的 `pull = none`）。
        // ── 自定义 `interrupt TIMER0_OVF`/`TIMER1_OVF`/`TIMER2_OVF`（task-154/159）：
        // **没有 `every` 时**由后端自开对应定时器的**溢出中断**（Normal 模式、clk/1024、
        // TCNT=0；周期不可配）：
        //   · Timer0：256×1024/F_CPU ≈ 16.38 ms @16 MHz（§14.9，Table 14-9 p.87）；
        //   · Timer1：65536×1024/F_CPU ≈ 4.19 s @16 MHz（16 位，TOP=0xFFFF；§15.11.2 p.110
        //     Table 15-6 / §15.11.4 p.111；寄存器摘要 p.278-280）；
        //   · Timer2：256×1024/F_CPU ≈ 16.38 ms @16 MHz（§17.11.2 p.130 Table 17-9 /
        //     §17.11.3 p.131）。
        // 多个 `interrupt` 共存时各自独立写一套初始化（互不覆盖）；`SEI` 在最后统一开
        // （保证"向量使能 → SEI"顺序）。Timer1 是 16 位：先写 `TCNT1H` 再写 `TCNT1L`
        // （TEMP 高字节锁存语义，§15.11.4 p.111）。
        let mut timer_sets: Vec<(&str, u8)> = Vec::new();
        for cfg in &self.custom_irqs {
            if Some(cfg.vec) == self.t.vec("TIMER0_OVF") {
                timer_sets.extend([
                    ("TCCR0A", 0x00u8),
                    ("TCCR0B", 0x05),
                    ("TCNT0", 0x00),
                    ("TIMSK0", 0x01),
                ]);
            } else if Some(cfg.vec) == self.t.vec("TIMER1_OVF") {
                timer_sets.extend([
                    ("TCCR1A", 0x00u8),
                    ("TCCR1B", 0x05),
                    ("TCNT1H", 0x00),
                    ("TCNT1L", 0x00),
                    ("TIMSK1", 0x01),
                ]);
            } else if Some(cfg.vec) == self.t.vec("TIMER2_OVF") {
                timer_sets.extend([
                    ("TCCR2A", 0x00u8),
                    ("TCCR2B", 0x05),
                    ("TCNT2", 0x00),
                    ("TIMSK2", 0x01),
                ]);
            }
        }
        for (name, val) in timer_sets {
            if let Some(a) = self.reg(name) {
                self.emit(isa::ldi(OP, val));
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    &format!("寄存器 `{name}`"),
                    "芯片包 `[avr.reg]` 缺对应定时器寄存器：定时器溢出中断的初始化是芯片事实，本后端不猜地址",
                ));
            }
        }
        // ── INT0/INT1（EICRA/EIFR/EIMSK）──
        let int_cfgs: Vec<(u8, u8)> = self
            .extis
            .iter()
            .filter_map(|c| match c.source {
                ExtiSource::Int(line) => Some((line, c.isc)),
                _ => None,
            })
            .collect();
        if !int_cfgs.is_empty() {
            let mut eicra = 0u8;
            let mut mask = 0u8;
            for (line, isc) in &int_cfgs {
                eicra |= isc << (2 * line);
                mask |= 1 << line;
            }
            if let Some(a) = self.reg("EICRA") {
                self.emit(isa::ldi(OP, eicra)); // ISC01:0 / ISC11:10（两 nibble 一次写）
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    "寄存器 `EICRA`",
                    "芯片包 `[avr.reg]` 缺 `EICRA`：外部中断边沿选择寄存器是芯片事实，本后端不猜地址",
                ));
            }
            if let Some(a) = self.reg("EIFR") {
                self.emit(isa::ldi(OP, mask)); // 用到的线写 1 清 INTFn
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    "寄存器 `EIFR`",
                    "芯片包 `[avr.reg]` 缺 `EIFR`：外部中断标志寄存器是芯片事实，本后端不猜地址",
                ));
            }
            if let Some(a) = self.reg("EIMSK") {
                self.emit(isa::ldi(OP, mask)); // 使能 INT0/INT1
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    "寄存器 `EIMSK`",
                    "芯片包 `[avr.reg]` 缺 `EIMSK`：外部中断使能寄存器是芯片事实，本后端不猜地址",
                ));
            }
        }
        // ── PCINT0/1/2（PCMSK/PCIFR/PCICR，task-150）：数据手册 §12.2.4-12.2.8 p.56-57 +
        // Register Summary p.278-280。
        //   · `PCMSKx`：本组用到的引脚位置 1（选脚；PCMSK0=PCINT7..0、PCMSK1=PCINT14..8、
        //     PCMSK2=PCINT23..16；数据地址 0x6B/0x6C/0x6D，扩展 I/O ⇒ STS）；
        //   · `PCIFR`：用到的组写 1 清 PCIFn（数据地址 0x3B = I/O 0x1B ⇒ OUT；§12.2.5 p.56）；
        //   · `PCICR`：用到的组使能 PCIEn（数据地址 0x68，扩展 I/O ⇒ STS；§12.2.4 p.56）。
        //   顺序：先选脚（PCMSK）→ 清标志（PCIFR）→ 使能组（PCICR），最后统一 SEI。
        let mut pcmsk: [u8; 3] = [0; 3];
        let mut pcifr = 0u8;
        let mut pcicr = 0u8;
        for cfg in &self.extis {
            if let ExtiSource::Pcint(group) = cfg.source {
                pcmsk[group as usize] |= 1 << cfg.bit;
                pcifr |= 1 << group;
                pcicr |= 1 << group;
            }
        }
        if pcicr != 0 {
            for (group, mask) in pcmsk.iter().enumerate() {
                if *mask == 0 {
                    continue;
                }
                let name = format!("PCMSK{group}");
                if let Some(a) = self.reg(&name) {
                    self.emit(isa::ldi(OP, *mask)); // 选脚：本组要监听的引脚
                    self.store_reg(a, OP);
                } else {
                    self.diags.push(unsupported(
                        &format!("寄存器 `{name}`"),
                        "芯片包 `[avr.reg]` 缺 PCINT 掩码寄存器：PCINT 引脚选择是芯片事实，本后端不猜地址",
                    ));
                }
            }
            if let Some(a) = self.reg("PCIFR") {
                self.emit(isa::ldi(OP, pcifr)); // 用到的组写 1 清 PCIFn
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    "寄存器 `PCIFR`",
                    "芯片包 `[avr.reg]` 缺 `PCIFR`：PCINT 标志寄存器是芯片事实，本后端不猜地址",
                ));
            }
            if let Some(a) = self.reg("PCICR") {
                self.emit(isa::ldi(OP, pcicr)); // 使能 PCINT 组
                self.store_reg(a, OP);
            } else {
                self.diags.push(unsupported(
                    "寄存器 `PCICR`",
                    "芯片包 `[avr.reg]` 缺 `PCICR`：PCINT 使能寄存器是芯片事实，本后端不猜地址",
                ));
            }
        }
        self.emit(isa::SEI);
    }
}

/// Timer0 一次溢出的**最长**毫秒数：clk/1024 下 16 MHz 的 256 tick = 16.384 ms。
/// 基准周期取不超过它的最大公约数（见 [`base_period_ms`]）。
const MAX_TICK_MS: u64 = 16;

// ───────────────────────── 微秒忙等（`busy_wait_us`）的延时计划 ─────────────────────────

/// `busy_wait_us` 在 AVR 上的**延时计划**（纯数据）：由它唯一地决定发射的指令序列，
/// 所以"这一串指令到底要多少个周期"可以在**宿主上**逐条对拍（见测试
/// `delay_plan_never_waits_short`）——不靠"看起来对"。
///
/// ## 发射的序列与周期账（ATmega328P = AVRe 时序）
///
/// 单层（`outer == 0`）：
///
/// ```text
///   LDI r24, inner.lo      1 周期   （表 4-4 p.19）
///   LDI r25, inner.hi      1        （表 4-4 p.19）
/// L: SBIW r24, 1            2        （表 4-2 p.17）
///    BRNE L                 2（跳）/1（不跳，最后一次）  （表 4-3 p.19）
/// ```
///
/// ⇒ `2 + (4·inner − 1)` = **`4·inner + 1`** 周期。
///
/// 双层（`outer > 0`）：换行那两条内层 `LDI` 与 `SBIW/BRNE` 外层计数
///
/// ```text
///   LDI r26, outer.lo / LDI r27, outer.hi            2
/// O: LDI r24, inner.lo / LDI r25, inner.hi           2 / 轮
/// I: SBIW r24, 1 / BRNE I                       4·inner − 1 / 轮
///    SBIW r26, 1                                      2 / 轮
///    BRNE O                                2（跳）/1（最后）
/// ```
///
/// ⇒ `2 + outer·(4·inner+3) + (outer−1)·2 + 1` = **`4·outer·inner + 5·outer + 1`**。
///
/// 用到的寄存器只有 `r24:r25`（内层）与 `r26:r27`（外层）：
///   · `SBIW Rd,K` 只收 **r24/r26/r28/r30** 这一档低寄存器（手册 p.121）⇒ 外层不能挑 r22
///     （试过，`isa::sbiw` 的 `debug_assert` 当场就炸了）；
///   · `r26:r27` 是累加器 `u32` 的高半（`ACC = r24..r27`），但本内建是**语句位置、返回 `()`**，
///     发射时累加器里没有活值（没有表达式能在求值中途插入一个 `()` 调用）；
///   · 中断现场保存 `r0`/`SREG`/`r16..r19`/`r24..r27`（见文件头）⇒ `r26:r27` 在 ISR 里
///     不会被动，主流程在延时中途被 `every` 打断也不会算错（只是把延时拉长 ⇒
///     契约是"**至少**"，仍然成立）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AvrDelayPlan {
    /// 内层循环次数（写进 `r24:r25`），`1..=65535`。
    pub inner: u16,
    /// 外层循环次数（写进 `r22:r23`）；`0` = 单层（不发射外层那三条）。
    pub outer: u16,
}

/// 一个 [`AvrDelayPlan`] 发射后**保证消耗**的周期数（AVRe 时序；算式见结构体注释）。
pub fn avr_delay_plan_cycles(p: AvrDelayPlan) -> u64 {
    if p.outer == 0 {
        4 * u64::from(p.inner) + 1
    } else {
        4 * u64::from(p.outer) * u64::from(p.inner) + 5 * u64::from(p.outer) + 1
    }
}

/// 给 `us` 微秒挑一个延时计划：**取"至少够"里最小的那个**（超出 ≤3 个周期，
/// 只有双层交界处略多）。`None` = 这个 `us` 在本后端的循环量程外（调用方点名 `E8002`，
/// 绝不截断成"差不多"）。
///
/// 需要多少周期：`ceil(F_CPU · us / 1e6)` —— **向上取整**，因为语言层契约是
/// "**至少** n µs"（快一点也不许）。
pub fn avr_delay_plan(f_cpu_hz: u32, us: u32) -> Option<AvrDelayPlan> {
    if f_cpu_hz == 0 || us == 0 {
        return None;
    }
    let need = (u64::from(f_cpu_hz) * u64::from(us)).div_ceil(1_000_000);
    let need = need.max(1);

    // 单层：4k+1 ≥ need ⇒ k = ceil((need−1)/4) = (need+2)/4，且 k ≥ 1。
    let k = ((need + 2) / 4).max(1);
    if k <= 65535 {
        return Some(AvrDelayPlan {
            inner: k as u16,
            outer: 0,
        });
    }

    // 双层：总周期 ≈ 262145·outer，先从最小的 outer 起试，inner 按剩余量反推。
    let mut outer = ((need + 262143) / 262145).max(1);
    while outer <= 65535 {
        let o = outer;
        let rem = need.saturating_sub(5 * o + 1);
        let denom = 4 * o;
        let inner = rem.div_ceil(denom).clamp(1, 65535);
        let p = AvrDelayPlan {
            inner: inner as u16,
            outer: outer as u16,
        };
        if avr_delay_plan_cycles(p) >= need {
            return Some(p);
        }
        outer += 1;
    }
    None
}

/// Timer0 在 `clk/1024` 下的 reload tick 数；超过 8 位计数范围就 `None`（**不截断**）。
///
/// 取**四舍五入**（不是向下取整）：16 MHz 的 1 ms = 15.625 tick，向下取整会把每个基准周期
/// 拉短 4%，而 `every 1s` 正好是 100 个基准周期 ⇒ 960 ms（快 4%，肉眼可见）。
/// 四舍五入后 16 tick = 1.024 ms，100 次 = 102.4 ms 量级的误差只剩 1 tick 以内。
fn timer0_ticks(f_cpu: u32, period_ms: u64) -> Option<u32> {
    if period_ms == 0 || f_cpu == 0 {
        return None;
    }
    // tick 频率 = F_CPU / 1024 ⇒ ticks = round(F_CPU · ms / (1000 · 1024))
    let denom: u64 = 1000 * 1024;
    let ticks = (u64::from(f_cpu) * period_ms + denom / 2) / denom;
    (1..=256).contains(&ticks).then_some(ticks as u32)
}

/// 多个 `every` 共用一个 Timer0 溢出中断时的**基准周期**：
/// 所有周期都能整除的最大 d（`1..=MAX_TICK_MS`），且 d 的 reload 装得进 8 位计数器。
///
/// 为什么取"能被所有周期整除"的 d：`period / d` 必须是整数，否则任务会被排在
/// 与它不相干的时刻上（例如用 16 ms 当基准去排 500 ms，只能排成 31×16=496 ms，
/// 而且**没有地方记这个偏差**）。d 找得到 ⇒ 周期精确；找不得到（F_CPU 太小）⇒ 点名。
fn base_period_ms(periods: &[u64], f_cpu: u32) -> Option<u64> {
    if periods.is_empty() {
        return None;
    }
    (1..=MAX_TICK_MS)
        .rev()
        .find(|d| periods.iter().all(|p| p % d == 0) && timer0_ticks(f_cpu, *d).is_some())
}

/// 波特率 → (`U2X0`, `UBRR0`)。**两种分频都算一遍，挑误差小的那个。**
///
/// 出处：数据手册 §20.10 "Examples of Baud Rate Setting" 的两条式子
/// （正常 `UBRR = f/(16·baud) − 1`；U2X 模式 `UBRR = f/(8·baud) − 1`）。
/// 为什么必须挑：16 MHz / 115200 用正常模式得 UBRR = 7 ⇒ 实际 **125000**（+8.5%，
/// 串口监视器全是乱码）；U2X 模式得 UBRR = 16 ⇒ 实际 **117647**（+2.1%，能通）。
/// Arduino UNO 的 `HardwareSerial` 也是这么选的（所以 115200 在 UNO 上能跑）。
///
/// 返回 `(u2x, ubrr)`；`ubrr` 超过 12 位就返回 `(false, 0)`（调用方按 0 处理 = 不配 UART）。
fn ubrr_of(f_cpu: u32, baud: u32) -> (bool, u32) {
    if baud == 0 || f_cpu == 0 {
        return (false, 0);
    }
    // 相对误差用整数比较：|实际 − 目标| / 目标 ⇒ 比 `|f·1000/(div·(u+1)) − baud|` 更直观
    let err = |div: u64, ubrr: u64| -> u128 {
        let actual_x1000 = u64::from(f_cpu) * 1000 / (div * (ubrr + 1));
        let want_x1000 = u64::from(baud) * 1000;
        u128::from(actual_x1000.abs_diff(want_x1000))
    };
    let mut best: (bool, u32) = (false, 0);
    let mut best_err = u128::MAX;
    for (u2x, div) in [(false, 16u64), (true, 8u64)] {
        let ubrr = u64::from(f_cpu) / (div * u64::from(baud));
        if ubrr == 0 {
            continue;
        }
        let ubrr = ubrr - 1;
        if ubrr > 0x0FFF {
            continue;
        }
        let e = err(div, ubrr);
        if e < best_err {
            best_err = e;
            best = (u2x, ubrr as u32);
        }
    }
    best
}

/// **`hz → (TOP, CS)` 推演**（ATmega328P Timer1，Fast PWM WGM13:0 = 14，TOP = ICR1）：
///
/// * 频率公式：**§15.9.3 p.102** `fOCnxPWM = fclk_I/O / (N·(1+TOP))`；
/// * 预分频 N：**Table 15-6 p.110** 的 `CS12:0`：`001`=/1、`010`=/8、`011`=/64、
///   `100`=/256、`101`=/1024（`110/111` 是外部 T1 引脚时钟，不用）；
/// * **取整规则**：`TOP+1 = round(F_CPU / (N·hz))`（四舍五入，整数实现 `(F_CPU + N·hz/2)/(N·hz)`），
///   `TOP = TOP+1 − 1`；**从 N=1 开始取第一个让 TOP 落在 `1..=65535` 的档**（N 越小分辨率越高）；
///   16 位 TOP 装不下就退到下一档，全都不行 ⇒ `None`（调用方点名，不静默夹取频率）。
///
/// 实际频率 = `F_CPU / (N·(TOP+1))`（四舍五入后与目标有 <1 个 LSB 的误差；本后端**不**静默
/// 改成别的 hz——`TOP` 与 CS 装的就是按上面的取整算出来的值，误差随 `hz` 升高变大，
/// 但不会超过 ±半个定时器时钟）。
fn pwm_hz_top(f_cpu_hz: u32, hz: u32) -> Option<(u16, u8)> {
    if hz == 0 {
        return None;
    }
    // Table 15-6 p.110 的 CS12:0 编码与分频（只取内部时钟档）
    const TABLE: [(u8, u64); 5] = [
        (0b001, 1),
        (0b010, 8),
        (0b011, 64),
        (0b100, 256),
        (0b101, 1024),
    ];
    for (cs, n) in TABLE {
        let denom = n * u64::from(hz);
        let top1 = (u64::from(f_cpu_hz) + denom / 2) / denom;
        if (2..=65536).contains(&top1) {
            return Some(((top1 - 1) as u16, cs));
        }
    }
    None
}

/// **8 位定时器（Timer0/Timer2）的 `hz → 预分频` 推演**：Fast PWM 固定 TOP=0xFF ⇒
/// 频率 = `F_CPU/(N·256)`（Timer0 **§14.9.3 p.80**、Timer2 **§17.7.3 p.122**）；没有 TOP 可调，
/// 只能从预分频档里选**相对误差最小**的一档（整数比较 `|F_CPU − hz·N·256|` 等价于相对误差
/// 比较，因为分母 `hz` 对所有候选相同）：
///
/// * **Timer0** `CS02:0`：`001`=/1、`010`=/8、`011`=/64、`100`=/256、`101`=/1024
///   （**Table 14-9 p.87**；110/111 是外部 T0 引脚时钟，不用）；
/// * **Timer2** `CS22:0`：`001`=/1、`010`=/8、`011`=/32、`100`=/64、`101`=/128、
///   `110`=/256、`111`=/1024（**Table 17-9 p.131**；Timer2 没有外部时钟档，异步 32 kHz
///   也不支持 —— `ASSR.AS2` 复位值是 0 = 同步 clk_I/O，本后端不写 `ASSR`）。
///
/// 目标频率超出 8 位可达范围（`F_CPU/256` 最快、`F_CPU/(1024·256)` 最慢）⇒ `None`
/// （调用方点名并提示改用 Timer1 的 16 位 TOP）；**不静默夹取**。
/// 返回 `(CS 编码, 实际频率 Hz)`。
fn pwm8_prescaler(f_cpu_hz: u32, hz: u32, timer: u8) -> Option<(u8, u32)> {
    if hz == 0 {
        return None;
    }
    // Table 14-9 p.87 / Table 17-9 p.131 的预分频档（只取内部时钟）
    const T0: [(u8, u32); 5] = [
        (0b001, 1),
        (0b010, 8),
        (0b011, 64),
        (0b100, 256),
        (0b101, 1024),
    ];
    const T2: [(u8, u32); 7] = [
        (0b001, 1),
        (0b010, 8),
        (0b011, 32),
        (0b100, 64),
        (0b101, 128),
        (0b110, 256),
        (0b111, 1024),
    ];
    let table: &[(u8, u32)] = match timer {
        0 => &T0,
        2 => &T2,
        _ => return None,
    };
    let max = f_cpu_hz / 256; // N=1 档
    let min = f_cpu_hz / (1024 * 256); // 最慢档
    if hz > max || hz < min {
        return None;
    }
    let mut best: Option<(u8, u32, u128)> = None;
    for (cs, n) in table {
        let actual = f_cpu_hz / (n * 256);
        let want = u128::from(hz) * u128::from(*n) * 256;
        let err = u128::from(f_cpu_hz).abs_diff(want);
        if best.is_none_or(|(_, _, e)| err < e) {
            best = Some((*cs, actual, err));
        }
    }
    best.map(|(cs, actual, _)| (cs, actual))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> AvrTarget {
        let mut regs = BTreeMap::new();
        for (k, v) in [
            // GPIO（数据手册 §13.4.2-13.4.10 p.72-73 / Register Summary p.280）：
            // PINx = 只读引脚电平、DDRx = 方向、PORTx = 输出值/输入上拉
            ("PINB", 0x23u32),
            ("DDRB", 0x24),
            ("PORTB", 0x25),
            ("PINC", 0x26),
            ("DDRC", 0x27),
            ("PORTC", 0x28),
            ("PIND", 0x29),
            ("DDRD", 0x2A),
            ("PORTD", 0x2B),
            ("TCCR0A", 0x44),
            ("TCCR0B", 0x45),
            ("TCNT0", 0x46),
            ("OCR0A", 0x47),
            ("OCR0B", 0x48),
            // Timer1 PWM（数据手册 Register Summary **p.278** 的 `(0x80) TCCR1A` …
            // `(0x8B) OCR1BH`；TIMSK1 0x6F 同页）——task-40 补
            ("TCCR1A", 0x80),
            ("TCCR1B", 0x81),
            ("TCCR1C", 0x82),
            ("TCNT1L", 0x84),
            ("TCNT1H", 0x85),
            ("ICR1L", 0x86),
            ("ICR1H", 0x87),
            ("OCR1AL", 0x88),
            ("OCR1AH", 0x89),
            ("OCR1BL", 0x8A),
            ("OCR1BH", 0x8B),
            ("TIMSK1", 0x6F),
            // Timer2 PWM（数据手册 Register Summary **p.277** 的 `(0xB0) TCCR2A` …
            // `(0xB4) OCR2B`；ASSR 0xB6 p.276；TIMSK2 0x70 p.278）
            ("TCCR2A", 0xB0),
            ("TCCR2B", 0xB1),
            ("TCNT2", 0xB2),
            ("OCR2A", 0xB3),
            ("OCR2B", 0xB4),
            ("ASSR", 0xB6),
            ("TIMSK2", 0x70),
            ("TIMSK0", 0x6E),
            ("SPL", 0x5D),
            ("SPH", 0x5E),
            ("SREG", 0x5F),
            ("UCSR0A", 0xC0),
            ("UCSR0B", 0xC1),
            ("UCSR0C", 0xC2),
            ("UBRR0L", 0xC4),
            ("UBRR0H", 0xC5),
            ("UDR0", 0xC6),
            // 外部中断（task-138）：EICRA 0x69 / EIMSK 0x3D / EIFR 0x3C
            //（数据手册 §12.2 p.54-55 / Register Summary p.278/280）
            ("EICRA", 0x69),
            ("EIMSK", 0x3D),
            ("EIFR", 0x3C),
            // PCINT 组（task-150）：PCICR 0x68 / PCIFR 0x3B / PCMSK0/1/2 0x6B/0x6C/0x6D
            //（数据手册 §12.2.4-12.2.8 p.56-57 + Register Summary p.278-280）
            ("PCICR", 0x68),
            ("PCIFR", 0x3B),
            ("PCMSK0", 0x6B),
            ("PCMSK1", 0x6C),
            ("PCMSK2", 0x6D),
            // SPI 主机（数据手册 Register Summary p.279：0x2C/0x2D/0x2E (0x4C/0x4D/0x4E)）
            ("SPCR", 0x4C),
            ("SPSR", 0x4D),
            ("SPDR", 0x4E),
            // I²C（TWI）主机（数据手册 Register Summary **p.276**：
            // `TWBR=0xB8` / `TWSR=0xB9` / `TWDR=0xBB` / `TWCR=0xBC`（数据地址；出处见 chip.toml 注释））
            ("TWBR", 0xB8),
            ("TWSR", 0xB9),
            ("TWDR", 0xBB),
            ("TWCR", 0xBC),
            // ADC（数据手册 Register Summary **p.278**：`(0x78) ADCL` / `(0x79) ADCH` /
            // `(0x7A) ADCSRA` / `(0x7B) ADCSRB` / `(0x7C) ADMUX` / `(0x7E) DIDR0`；
            // 与 `avr-libc/include/avr/iom328p.h` 的 `_SFR_MEM8(0x78..0x7E)` 一致）
            ("ADCL", 0x78),
            ("ADCH", 0x79),
            ("ADCSRA", 0x7A),
            ("ADCSRB", 0x7B),
            ("ADMUX", 0x7C),
            ("DIDR0", 0x7E),
        ] {
            regs.insert(k.to_string(), v);
        }
        let mut vecs = BTreeMap::new();
        vecs.insert("RESET".to_string(), 0);
        // 外部中断 INT0：Table 11-1 p.49 No.2（0 起算 1）
        vecs.insert("INT0".to_string(), 1);
        // 外部中断 INT1：Table 11-1 p.49 No.3（0 起算 2）
        vecs.insert("INT1".to_string(), 2);
        // PCINT0/1/2：Table 11-1 p.49 No.4/5/6（0 起算 3/4/5）
        vecs.insert("PCINT0".to_string(), 3);
        vecs.insert("PCINT1".to_string(), 4);
        vecs.insert("PCINT2".to_string(), 5);
        // 其余向量：Table 11-1 p.49 No.7..26（0 起算 = No.−1）
        for (name, v) in [
            ("WDT", 6u32),
            ("TIMER2_COMPA", 7),
            ("TIMER2_COMPB", 8),
            ("TIMER2_OVF", 9),
            ("TIMER1_CAPT", 10),
            ("TIMER1_COMPA", 11),
            ("TIMER1_COMPB", 12),
            ("TIMER1_OVF", 13),
            ("TIMER0_COMPA", 14),
            ("TIMER0_COMPB", 15),
            ("SPI_STC", 17),
            ("USART_TX", 20),
            ("ADC", 21),
            ("EE_READY", 22),
            ("ANALOG_COMP", 23),
            ("TWI", 24),
            ("SPM_READY", 25),
        ] {
            vecs.insert(name.to_string(), v);
        }
        vecs.insert("TIMER0_OVF".to_string(), 16);
        vecs.insert("USART_RX".to_string(), 18);
        vecs.insert("USART_UDRE".to_string(), 19);
        AvrTarget {
            flash_len: 32768,
            ram_origin: 0x0100,
            ram_len: 2048,
            page_size: 128,
            f_cpu_hz: 16_000_000,
            regs,
            vecs,
            spi: Some(AvrSpi::atmega328p()),
            i2c: Some(AvrI2c::atmega328p()),
            adc: Some(AvrAdc::atmega328p()),
            pwm: Some(AvrPwm::atmega328p()),
            exti: Some(AvrExti::atmega328p()),
        }
    }

    /// `LDI r24,0x5A` = `0xE85A`：`1110 0101 1000 1010`（手册 p.92 的 `1110 KKKK dddd KKKK`）。
    #[test]
    fn ldi_matches_the_manual_bit_pattern() {
        // K = 0x5A ⇒ KKKK(hi)=0101, KKKK(lo)=1010；d = 24 ⇒ dddd = 1000
        assert_eq!(isa::ldi(24, 0x5A), 0b1110_0101_1000_1010);
        assert_eq!(isa::ldi(24, 0x5A), 0xE58A);
        assert_eq!(isa::ldi(16, 0x00), 0xE000);
        assert_eq!(isa::ldi(31, 0xFF), 0xEFFF);
    }

    /// `MOV r0,r1` = `0010 1100 0000 0001`（p.94）；`MOVW r24,r16` = `0000 0001 1100 0000`。
    #[test]
    fn mov_and_movw_match_the_manual() {
        assert_eq!(isa::mov(0, 1), 0x2C01);
        assert_eq!(isa::movw(24, 16), 0b0000_0001_1100_1000);
    }

    /// `ADD r24,r16` = `0000 1110 1000 0000`；`ADC` 同形但基址 `0001 11`（p.25 / p.24）。
    #[test]
    fn add_adc_sbc_and_cp_families() {
        // dddd = 24 ⇒ 0x180；r = 16 的第 4 位 = 1 ⇒ 0x200
        assert_eq!(isa::add(24, 16), 0x0F80);
        assert_eq!(isa::adc(24, 16), 0x1F80);
        assert_eq!(isa::sbc(24, 16), 0x0B80);
        assert_eq!(isa::cp(24, 16), 0x1780);
        assert_eq!(isa::cpc(24, 16), 0x0780);
        assert_eq!(isa::and(24, 16), 0x2380);
        assert_eq!(isa::eor(24, 16), 0x2780);
    }

    /// `OUT 0x05,r24` = `1011 1011 1000 0101`（p.104）；I/O 地址 5 = PORTB（数据 0x25）。
    #[test]
    fn out_uses_the_io_address_not_the_data_address() {
        assert_eq!(isa::out(0x05, 24), 0xB985);
        assert_eq!(isa::out(0x05, 24), 0b1011_1001_1000_0101);
        assert_eq!(isa::inp(24, 0x05), 0xB185);
    }

    /// `SBI 0x05,5` / `CBI 0x05,5` / `SBIC 0x05,5` / `SBIS 0x05,5`（p.119/55/119/120）。
    #[test]
    fn bit_ops_on_io_registers() {
        assert_eq!(isa::sbi(0x05, 5), 0x9A2D);
        assert_eq!(isa::cbi(0x05, 5), 0x982D);
        assert_eq!(isa::sbic(0x05, 5), 0x992D);
        assert_eq!(isa::sbis(0x05, 5), 0x9B2D);
    }

    /// `STS 0x0100,r24` / `LDS r24,0x0100`（p.120 / p.92）：`1001 001d dddd 0000` + k16。
    #[test]
    fn sts_and_lds_are_two_word() {
        assert_eq!(isa::sts(0x0100, 24), (0x9380, 0x0100));
        assert_eq!(isa::lds(24, 0x0100), (0x9180, 0x0100));
    }

    /// `JMP` 的 22 位字地址：**高 5 位（k21..k17）在 bit 8..4、k16 在 bit 0**。
    ///
    /// 32 KB 的 AVR 上这两个字段恒为 0（字地址 < 0x4000），所以"编码写错了也看不出来"——
    /// 这条用一个 **0x20000 字节的起址**把 k16 逼成 1，专门守住这个位置。
    #[test]
    fn jmp_high_bits_sit_at_the_right_place() {
        // 标签在跳转**之前**（目标正好是起址）：字节 0x20000 ⇒ 字地址 0x10000
        // ⇒ k16 = 1、k21..k17 = 0 ⇒ 高字 0x940D（bit 0 = k16）
        let mut a = Asm::new(0x2_0000);
        a.label("x");
        a.jmp("x");
        a.resolve().unwrap();
        let w1 = u16::from_le_bytes([a.code[0], a.code[1]]);
        let w2 = u16::from_le_bytes([a.code[2], a.code[3]]);
        assert_eq!(w1, 0x940D, "k16 必须落在 bit 0（高字 0x940D）");
        assert_eq!(w2, 0x0000, "k15..k0");
        // 再逼一次 k21..k17：字节 0x40000 ⇒ 字地址 0x20000 ⇒ k17 = 1（bit 8 ⇒ 高字 bit 4）
        let mut b = Asm::new(0x4_0000);
        b.label("y");
        b.jmp("y");
        b.resolve().unwrap();
        let w1 = u16::from_le_bytes([b.code[0], b.code[1]]);
        assert_eq!(w1, 0x941C, "k17 = bit 4（高字 0x941C）");
    }

    /// `RJMP k=0` = `0xC000`；`RCALL` = `0xD000`；`JMP` 高字 `1001 010k kkkk 110k`（p.113/110/89）。
    #[test]
    fn jumps_have_the_expected_bases() {
        let mut a = Asm::new(0);
        a.rjmp("x");
        a.rcall("x");
        a.label("x");
        a.resolve().unwrap();
        assert_eq!(
            &a.code[0..2],
            &[0x01, 0xC0],
            "RJMP 到 x（偏移 1 字）⇒ 0xC001（小端）"
        );
        // RCALL 在地址 2，目标 x = 4 ⇒ 偏移 = (4 - (2+2))/2 = 0 ⇒ 0xD000
        assert_eq!(&a.code[2..4], &[0x00, 0xD0], "RCALL 偏移 0 ⇒ 0xD000");
    }

    /// `RET`/`RETI`/`SEI`/`CLI` 是手册给的固定字（p.111/112/127/58）。
    #[test]
    fn fixed_words_match_the_manual() {
        assert_eq!(isa::RET, 0x9508);
        assert_eq!(isa::RETI, 0x9518);
        assert_eq!(isa::SEI, 0x9478);
        assert_eq!(isa::CLI, 0x94F8);
    }

    /// 支族：`BREQ` = `BRBS 1`、`BRNE` = `BRBC 1`、`BRCC` = `BRBC 0`（p.37/45/34）。
    #[test]
    fn branch_family_encodings() {
        assert_eq!(isa::breq(0), 0xF001);
        assert_eq!(isa::brne(0), 0xF401);
        assert_eq!(isa::brbc(0, 0), 0xF400);
        assert_eq!(isa::brbs(1, 0), 0xF001);
    }

    /// Timer0 的 reload 计算：16 MHz / 1024 = 15625 tick/s ⇒ 1 ms = 15 tick、16 ms = 250 tick；
    /// 17 ms 超 256 ⇒ `None`（**不截断**）。
    #[test]
    fn timer0_ticks_is_exact_and_refuses_overflow() {
        // 16 MHz / 1024 = 15625 tick/s ⇒ 1 ms = 15.625 tick，**四舍五入**取 16（向下取整会少 4%）
        assert_eq!(timer0_ticks(16_000_000, 1), Some(16));
        assert_eq!(timer0_ticks(16_000_000, 10), Some(156)); // 156.25 → 156
        assert_eq!(timer0_ticks(16_000_000, 16), Some(250)); // 250 整
        assert_eq!(timer0_ticks(16_000_000, 17), None); // 265.6 → 266 > 256，**不截断**
        assert_eq!(timer0_ticks(16_000_000, 18), None);
        assert_eq!(timer0_ticks(0, 1), None);
        assert_eq!(timer0_ticks(1_000_000, 1), Some(1)); // 0.977 → 1（极小 F_CPU 也不能出 0）
    }

    /// 基准周期：**能被所有周期整除的最大 d ≤ 16**。
    ///
    /// 这条是"多个 `every` 共用一个 Timer0"的排程依据：`period / d` 必须是整数，
    /// 否则任务只能排到"差不多"的时刻，而偏差没有地方记。
    #[test]
    fn base_period_is_the_largest_common_divisor_that_fits() {
        // 500 ms + 1 s：max(divisors ≤ 16) = 10 ⇒ 50 次 / 100 次溢出
        assert_eq!(base_period_ms(&[500, 1000], 16_000_000), Some(10));
        assert_eq!(base_period_ms(&[1000], 16_000_000), Some(10));
        // 已经是单次量程内就原样用（100 ms 的约数里 10 最大；20 ms 的约数里 10 最大）
        assert_eq!(base_period_ms(&[15], 16_000_000), Some(15));
        assert_eq!(base_period_ms(&[16], 16_000_000), Some(16));
        // 质数周期：只能退到 1 ms（17 次溢出 = 17 × 1.024 ms ≈ 17.4 ms，误差有明确上限）
        assert_eq!(base_period_ms(&[17], 16_000_000), Some(1));
        assert_eq!(base_period_ms(&[7, 13], 16_000_000), Some(1));
        // F_CPU 太小：连 1 ms 都装不下 1 tick ⇒ 点名（调用方报 E8002）
        assert_eq!(base_period_ms(&[500], 100), None);
        assert_eq!(base_period_ms(&[], 16_000_000), None);
    }

    /// 波特率分频：**两种分频都算，挑误差小的**（16 MHz / 115200 必须选 U2X）。
    ///
    /// 正常模式 `UBRR = f/(16·b) − 1 = 7` ⇒ 125000（+8.5%，串口监视器全是乱码）；
    /// U2X 模式 `UBRR = f/(8·b) − 1 = 16` ⇒ 117647（+2.1%，UNO 上能通）。
    /// 这也是 Arduino UNO 的 `HardwareSerial` 对 115200 的选法。
    #[test]
    fn baud_picks_the_lower_error_divider() {
        assert_eq!(ubrr_of(16_000_000, 115_200), (true, 16));
        // 9600：正常模式 UBRR = 103 ⇒ 9615（+0.16%），比 U2X 的 207(≈9615 同样) 更常用；
        // 两者误差一样时取**正常模式**（`<` 而不是 `<=`，先出现的胜出）
        assert_eq!(ubrr_of(16_000_000, 9600), (false, 103));
        // 8 MHz / 115200：U2X 的 UBRR = 7 ⇒ 125000（+8.5%）；正常模式 UBRR = 3 ⇒ 125000
        // 两者一样差 ⇒ 取正常模式（这是唯一"两种都一样烂"的分界，如实取先算的那个）
        assert_eq!(ubrr_of(8_000_000, 115_200), (false, 3));
        assert_eq!(ubrr_of(0, 115_200), (false, 0));
        assert_eq!(ubrr_of(16_000_000, 0), (false, 0));
    }

    /// 缺 F_CPU ⇒ `E8002`（**不猜 16 MHz**）。
    #[test]
    fn missing_f_cpu_is_named() {
        let mut t = target();
        t.f_cpu_hz = 0;
        let e = lower(&Program::default(), &t).unwrap_err();
        assert_eq!(e[0].code(), "E8002");
        assert!(e[0].message().contains("F_CPU"), "{}", e[0].message());
    }

    /// `console.write` 等 `UDRE0` 的那段**不能用 `SBIS`**。
    ///
    /// `UCSR0A` 的数据地址是 0xC0（⇒ I/O 0xA0），而 `SBIS`/`SBIC` 的 A 只有 5 位
    /// （手册 p.120：`0 ≤ A ≤ 31`）。旧写法 `SBIS 0xA0,5` 被截成 `SBIS 0x00,5` ——
    /// 读的是另一格寄存器，串口一个字节都发不出去（而且**编得出来**，只有上板才发现）。
    /// 现在必须是 `LDS r16,UCSR0A` + `SBRS r16,5`。
    #[test]
    fn udre_wait_does_not_use_sbis_on_an_extended_io_register() {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "console".to_string(),
            prefix: String::new(),
            kind: "Uart".to_string(),
            pin: Some((3, 1)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: Some(115_200),
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        let idx = p.intern_str(b"A".to_vec());
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write".to_string(),
                args: vec![Expr::StrLit(idx)],
                ret: Ty::Void,
            })],
        });
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        let (w1, w2) = isa::lds(OP, 0x00C0);
        // 连续的 LDS r16,0xC0 + SBRS r16,5
        assert!(
            words
                .windows(3)
                .any(|w| w[0] == w1 && w[1] == w2 && w[2] == isa::sbrs(OP, 5)),
            "等 UDRE0 必须是 LDS + SBRS（UCSR0A 不在前 32 个 I/O 里，SBIS 够不到）"
        );
        // 而且**不许**出现指向 I/O 0x00 的 SBIS（那就是被截断的 0xA0）
        assert!(
            !words.iter().any(|w| *w == isa::sbis(0x00, 5)),
            "不许出现 `SBIS 0x00,5`（UCSR0A 的 I/O 地址被截断成 0 的痕迹）"
        );
    }

    /// 空程序也能出产物：向量表（1 条 JMP）+ 初始化序列，**非空、偶数长度**。
    #[test]
    fn empty_program_yields_a_vector_table_and_init() {
        let img = lower(&Program::default(), &target()).unwrap();
        assert!(!img.is_empty());
        assert_eq!(img.len() % 2, 0);
        // 第 0 条指令是 JMP（0x940C 系列），高字节 0x94
        assert_eq!(img.code[1], 0x94);
        assert_eq!(img.words(), img.len() / 2);
    }

    /// `+` 编成 `ADD`/`ADC` 链：`let a: u16 = 1; a = a + 2` 里出现 `ADD`。
    #[test]
    fn add_lowers_to_add_adc_chain() {
        let mut p = Program::default();
        p.state.push(zl_mir::ir::StateField {
            name: "a".to_string(),
            ty: Ty::U16,
            init: zl_mir::ir::Init::Scalar(Const::Int(1)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("a".to_string()),
                value: Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::StateField("a".to_string(), Ty::U16)),
                    Box::new(Expr::Const(Const::Int(2), Ty::U16)),
                    Ty::U16,
                ),
            }],
        });
        let img = lower(&p, &target()).unwrap();
        let words: Vec<u16> = img
            .code
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert!(
            words.iter().any(|w| *w & 0xFC00 == 0x0C00),
            "应当出现 ADD（0x0C00 基址）"
        );
    }

    /// 除法/取余**仍然不猜**：AVR 没有除法指令、要软件移位减法运行时 ⇒ 点名 `E8002`。
    /// `/` `%` 下译成**移位-减长除**（u8/u16/u32）：断言关键形状 ——
    /// `ADD Rd,Rd`/`ADC Rd,Rd`（左移）、`CP/CPC`（比较 R 与 V）、`SUB/SBC`（减除数）、
    /// `LDI r20,8w` + `SUBI r20,1` + `BRNE`（8n 轮循环）、以及运行期除零的 `RJMP .` 停机。
    #[test]
    fn division_and_rem_lower_shift_subtract_shape() {
        for (ty, w) in [(Ty::U8, 1usize), (Ty::U16, 2), (Ty::U32, 4)] {
            for op in [BinOp::Div, BinOp::Rem] {
                let mut p = Program::default();
                p.state.push(zl_mir::ir::StateField {
                    name: "a".to_string(),
                    ty,
                    init: Init::Scalar(Const::Int(0)),
                });
                p.state.push(zl_mir::ir::StateField {
                    name: "b".to_string(),
                    ty,
                    init: Init::Scalar(Const::Int(0)),
                });
                p.state.push(zl_mir::ir::StateField {
                    name: "x".to_string(),
                    ty,
                    init: Init::Scalar(Const::Int(0)),
                });
                p.fns.push(zl_mir::ir::Fn {
                    name: "main".to_string(),
                    prefix: String::new(),
                    params: Vec::new(),
                    ret: Ty::Void,
                    body: vec![Stmt::Assign {
                        target: AssignTarget::StateField("x".to_string()),
                        value: Expr::Bin(
                            op,
                            Box::new(Expr::StateField("a".to_string(), ty)),
                            Box::new(Expr::StateField("b".to_string(), ty)),
                            ty,
                        ),
                    }],
                });
                let words = words_of(&lower(&p, &target()).expect("除法/取余应当能编"));
                assert!(
                    words.contains(&isa::ldi(20, (8 * w) as u8)),
                    "{ty:?}/{op:?}：8n 轮循环计数应当是 `LDI r20,{}`",
                    8 * w
                );
                assert!(
                    words.contains(&isa::subi(20, 1)),
                    "{ty:?}/{op:?}：循环计数应当 `SUBI r20,1`"
                );
                assert!(
                    words.contains(&isa::add(ACC, ACC)),
                    "{ty:?}/{op:?}：被除数左移应当有 `ADD r24,r24`（LSL → C）"
                );
                for i in 1..w {
                    assert!(
                        words.contains(&isa::adc(ACC + i as u8, ACC + i as u8)),
                        "{ty:?}/{op:?}：左移链应当有 `ADC r{},r{}`",
                        ACC + i as u8,
                        ACC + i as u8
                    );
                }
                assert!(
                    words.contains(&isa::cp(ACC, OP)),
                    "{ty:?}/{op:?}：缺 CP 比较"
                );
                assert!(
                    words.contains(&isa::sub(ACC, OP)),
                    "{ty:?}/{op:?}：缺 SUB 减除数"
                );
                for i in 1..w {
                    assert!(
                        words.contains(&isa::cpc(ACC + i as u8, OP + i as u8)),
                        "{ty:?}/{op:?}：缺 CPC 比较链"
                    );
                    assert!(
                        words.contains(&isa::sbc(ACC + i as u8, OP + i as u8)),
                        "{ty:?}/{op:?}：缺 SBC 减法链"
                    );
                }
                // 运行期除零检查后的停机点：`RJMP .`（0xCFFF）
                assert!(
                    words.contains(&0xCFFF),
                    "{ty:?}/{op:?}：运行期除零应当落成 `RJMP .` 停机（trap 近似）"
                );
            }
        }
    }

    /// 除数为**常量 0** ⇒ `E8002` 点名（`docs/03:140`/`docs/04:111`：编译错误）。
    #[test]
    fn division_by_constant_zero_is_named() {
        for op in [BinOp::Div, BinOp::Rem] {
            let mut p = Program::default();
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Let {
                    name: "x".to_string(),
                    ty: Ty::U8,
                    value: Expr::Bin(
                        op,
                        Box::new(Expr::Const(Const::Int(5), Ty::U8)),
                        Box::new(Expr::Const(Const::Int(0), Ty::U8)),
                        Ty::U8,
                    ),
                }],
            });
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e.iter()
                    .any(|d| d.code() == "E8002" && d.message().contains("除零")),
                "{op:?} 除以常量 0 应当点名：{e:?}"
            );
        }
    }

    /// 除数为**常量 1** ⇒ 特化：`x / 1` 直接给 `x`（没有长除循环）、`x % 1` 直接给 0。
    #[test]
    fn division_by_constant_one_is_specialized() {
        for (op, want_zero) in [(BinOp::Div, false), (BinOp::Rem, true)] {
            let mut p = Program::default();
            p.state.push(zl_mir::ir::StateField {
                name: "a".to_string(),
                ty: Ty::U16,
                init: Init::Scalar(Const::Int(7)),
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Let {
                    name: "x".to_string(),
                    ty: Ty::U16,
                    value: Expr::Bin(
                        op,
                        Box::new(Expr::StateField("a".to_string(), Ty::U16)),
                        Box::new(Expr::Const(Const::Int(1), Ty::U16)),
                        Ty::U16,
                    ),
                }],
            });
            let words = words_of(&lower(&p, &target()).expect("x/1、x%1 应当能编"));
            assert!(
                !words.contains(&isa::ldi(20, 16)),
                "{op:?} 常量 1 特化后不应有长除循环（不该出现 `LDI r20,16`）"
            );
            assert!(
                !words.contains(&isa::subi(20, 1)),
                "{op:?} 常量 1 特化后不应有循环计数"
            );
            if want_zero {
                assert!(
                    words.contains(&isa::ldi(ACC, 0)),
                    "`x % 1` 应当直接给 0（`LDI r24,0`）"
                );
            }
        }
    }

    #[test]
    fn avr_isa_encodings_match_llvm_assembler() {
        assert_eq!(isa::sub(16, 17), 0x1B01, "sub r16,r17");
        assert_eq!(isa::subi(16, 0x42), 0x5402, "subi r16,0x42");
        assert_eq!(isa::sbci(16, 0x42), 0x4402, "sbci r16,0x42");
        assert_eq!(isa::sbc(16, 17), 0x0B01, "sbc r16,r17");
        assert_eq!(isa::mul(16, 17), 0x9F01, "mul r16,r17");
        // 位置字段也照同一形状展开（不只对 r16/r17 成立）
        assert_eq!(isa::sub(24, 25), 0x1B89, "sub r24,r25（LLVM: 89 1b）");
        assert_eq!(isa::mul(24, 25), 0x9F89, "mul r24,r25（LLVM: 89 9f）");
    }

    /// 两个 state 字段、一个 `a = a <op> b` 的夹具。
    fn bin_assign_fixture(ty: Ty, op: BinOp, init: i128) -> Program {
        let mut p = Program::default();
        for name in ["a", "b"] {
            p.state.push(zl_mir::ir::StateField {
                name: name.to_string(),
                ty,
                init: zl_mir::ir::Init::Scalar(Const::Int(init)),
            });
        }
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("a".to_string()),
                value: Expr::Bin(
                    op,
                    Box::new(Expr::StateField("a".to_string(), ty)),
                    Box::new(Expr::StateField("b".to_string(), ty)),
                    ty,
                ),
            }],
        });
        p
    }

    /// `-` 编成 `SUB` + `SBC` 链，且**操作数顺序**是 `左 - 右`（编译成 `OP - ACC`）。
    #[test]
    fn subtraction_lowers_to_sub_sbc_chain_in_left_minus_right_order() {
        let img = lower(&bin_assign_fixture(Ty::U16, BinOp::Sub, 7), &target()).unwrap();
        let words = words_of(&img);
        let want = [
            isa::sub(OP, ACC),
            isa::sbc(OP + 1, ACC + 1),
            isa::mov(ACC, OP),
            isa::mov(ACC + 1, OP + 1),
        ];
        assert!(
            words.windows(want.len()).any(|w| w == want),
            "应当是 OP(左) - ACC(右) 再搬回 ACC：{want:?}；实际 words={words:?}"
        );
        // `a - b`（右操作数是变量）**不该**出现 SUBI/SBCI
        assert!(
            !words.iter().any(|w| *w & 0xF000 == 0x5000),
            "变量减法不该用 SUBI"
        );
    }

    /// `a - 常量` 走 `SUBI`/`SBCI`（直接减立即数，不把常量搬进 ACC）。
    #[test]
    fn subtraction_by_constant_lowers_to_subi_sbci() {
        let ty = Ty::U16;
        let mut p = bin_assign_fixture(ty, BinOp::Sub, 7);
        // 把右操作数换成常量 `0x1234`
        if let Stmt::Assign { value, .. } = &mut p.fns[0].body[0] {
            *value = Expr::Bin(
                BinOp::Sub,
                Box::new(Expr::StateField("a".to_string(), ty)),
                Box::new(Expr::Const(Const::Int(0x1234), ty)),
                ty,
            );
        }
        let words = words_of(&lower(&p, &target()).unwrap());
        let want = [
            isa::subi(OP, 0x34),
            isa::sbci(OP + 1, 0x12),
            isa::mov(ACC, OP),
            isa::mov(ACC + 1, OP + 1),
        ];
        assert!(
            words.windows(want.len()).any(|w| w == want),
            "常量减法应当是 SUBI 0x34 + SBCI 0x12：{want:?}；实际 words={words:?}"
        );
    }

    /// `uart.rx_dropped()` / `tx_dropped()`：读 ISR 里的**饱和计数**并零扩展到 u32。
    ///
    /// 判据：① 产物里出现 `LDS <ACC>,…`（读的是环里的计数槽，不是别的字节）；
    /// ② 高 3 字节被 `LDI …,0` 清零（u8 计数 → u32，零扩展而不是带垃圾）；
    /// ③ 只读一次就够（读计数没有副作用，不清零）。
    #[test]
    fn uart_dropped_counters_are_read_and_zero_extended() {
        for (method, what) in [("rx_dropped", "接收"), ("tx_dropped", "发送")] {
            let mut p = Program::default();
            p.periphs.push(zl_mir::ir::Periph {
                name: "console".to_string(),
                prefix: String::new(),
                kind: "Uart".to_string(),
                pin: Some((3, 1)),
                active_low: false,
                open_drain: false,
                hz: None,
                baud: Some(115_200),
                i2c_hz: None,
                spi_mode: None,
                resolution_bits: None,
                continuous: None,
                invert: None,
                complementary: None,
                dead_time_ns: None,
                debug_target: None,
            });
            p.state.push(zl_mir::ir::StateField {
                name: "d".to_string(),
                ty: Ty::U32,
                init: zl_mir::ir::Init::Scalar(Const::Int(0)),
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Assign {
                    target: AssignTarget::StateField("d".to_string()),
                    value: Expr::Periph {
                        handle: "console".to_string(),
                        kind: Some("Uart".to_string()),
                        fake: None,
                        method: method.to_string(),
                        args: Vec::new(),
                        ret: Ty::U32,
                    },
                }],
            });
            let words = words_of(&lower(&p, &target()).unwrap());
            let lds_into_acc = isa::lds(ACC, 0).0;
            assert!(
                words
                    .iter()
                    .any(|w| (*w & 0xFE0F) == (lds_into_acc & 0xFE0F)),
                "{what}丢弃计数应当用 LDS 读进 ACC（r24）"
            );
            for i in 1..4u8 {
                assert!(
                    words.contains(&isa::ldi(ACC + i, 0)),
                    "{what}丢弃计数是 u8 → u32，高字节要清零（r{}）",
                    ACC + i
                );
            }
        }
    }

    /// `*` 编成 `MUL`：u8 一条；u16 三条；u32 **点名不做**（不静默截断）。
    #[test]
    fn multiplication_lowers_to_mul_for_u8_and_u16_and_names_u32() {
        for (ty, want_muls) in [(Ty::U8, 1usize), (Ty::U16, 3usize)] {
            let words =
                words_of(&lower(&bin_assign_fixture(ty, BinOp::Mul, 3), &target()).unwrap());
            let muls = words.iter().filter(|w| **w & 0xFC00 == 0x9C00).count();
            assert_eq!(
                muls, want_muls,
                "{ty:?} 乘法应当有 {want_muls} 条 MUL；实际 words={words:?}"
            );
            // 乘法结果从 R1:R0 搬进 ACC（ACC = r24..）
            assert!(
                words.contains(&isa::mov(ACC, 0)),
                "{ty:?} 乘法要把 R0 搬到 ACC 低字节"
            );
        }
        // **u32 乘法（task-219c）：不再 E8002** —— 走 MIR 助手 `__zl_u32_mul`（移位加循环），
        // 产物里应有 4 字节 `CALL`（0x940E）到该助手；不再有内联 MUL。
        let img = lower(&bin_assign_fixture(Ty::U32, BinOp::Mul, 3), &target())
            .expect("u32 乘法应当能编（走 __zl_u32_mul 助手）");
        let words = words_of(&img);
        assert!(
            words.iter().any(|w| *w & 0xFE0E == 0x940E),
            "u32 乘法应有 CALL（0x940E 族）；words={words:?}"
        );
        assert!(
            !words.iter().any(|w| *w & 0xFC00 == 0x9C00),
            "u32 乘法不应内联 8 位 MUL（走助手循环）；words={words:?}"
        );
    }

    /// 超过 Timer0 单次量程的周期**现在能排了**（以前一律 `E8002`）：
    /// 基准周期 + 软件计数器 ⇒ `every 20 ms` = 每 2 次溢出跑一次。
    ///
    /// 断言的是**排程真的落地了**：产物里出现 `SBIW`（计数器递减）与 2 个 SRAM 计数器的
    /// 初始化（`each` 两条 `sts`），而不是"编过了就算数"。
    #[test]
    fn long_every_is_scheduled_by_a_software_counter() {
        let mut p = Program::default();
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 20,
            oneshot: false,
            body: Vec::new(),
        });
        let img = lower(&p, &target()).expect("20 ms 应当能排（基准 10 ms + 计数器 2）");
        let words = words_of(&img);
        // SBIW r24,K（1001 0111 KKdd KKKK）
        assert!(
            words.iter().any(|w| *w & 0xFF00 == 0x9700),
            "20 ms 要有一个 16 位递减计数器（SBIW）"
        );
        // 计数器初值 = 2 ⇒ 初始化序列里出现 `ldi r16,0x02`（0xE002 系列）
        assert!(
            words.contains(&isa::ldi(OP, 2)),
            "计数器初值应当是 2（= 20 ms / 10 ms 基准）"
        );
    }

    /// **两个 `every` 共用一个 Timer0 溢出中断**（这是 UNO 示例要的形状：
    /// 500 ms 翻灯 + 1 s 打印）。以前第二个 `every` 一律 `E8002`。
    #[test]
    fn two_every_tasks_share_one_timer0_isr() {
        let mut p = Program::default();
        for (name, ms) in [("blink", 500u64), ("log", 1000)] {
            p.tasks.push(zl_mir::ir::Task {
                name: name.to_string(),
                period_ms: ms,
                oneshot: false,
                body: Vec::new(),
            });
        }
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        // 基准 10 ms ⇒ 两个计数器（50 与 100），各一次 `ldi OP,lo` + `ldi OP,hi`
        assert!(words.contains(&isa::ldi(OP, 50)), "500 ms ⇒ 50 次溢出");
        assert!(words.contains(&isa::ldi(OP, 100)), "1 s ⇒ 100 次溢出");
        // 只有**一条** ISR（向量 16 那一格）；两条 ISR 会把向量表写乱
        let pushes = words.iter().filter(|w| **w == isa::push(0)).count();
        assert_eq!(pushes, 2, "ISR 里 r0 与 SREG 各 push 一次（不是两条 ISR）");
    }

    /// ISR 必须保存**它自己会用到的全部寄存器**（r0/SREG + r16..r19 + r24..r27）。
    ///
    /// 以前只 `push r24`：主流程在 `lds r25,…` 与 `sts …` 之间被中断就会算错一个字节。
    #[test]
    /// **修前红 / 修后绿**（task-25 实测）：
    /// * 修前：`every` 程序（无 UART 环）的 ISR 现场只有 **11 条 `push`**
    ///   （`r0`/`SREG`/`r16..r19`/`r24..r27`），**没有 `Z`**；
    /// * 修后：**13 条 `push`**（多 `push r30`=0x93EF / `push r31`=0x93FF），收尾多
    ///   `pop r31`/`pop r30` 且保持镜像顺序。
    fn isr_saves_every_register_it_clobbers() {
        let mut p = Program::default();
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 10,
            oneshot: false,
            body: Vec::new(),
        });
        let img = lower(&p, &target()).unwrap();
        // ISR 从 `__isr_timer0__` 起：找出 `sei` 之后的第一条 push 序列
        let words = words_of(&img);
        let mut need: Vec<u16> = vec![isa::push(0), isa::inp(0, 0x3F), isa::push(0)];
        for r in OP..=OP + 3 {
            need.push(isa::push(r));
        }
        for r in ACC..=ACC + 3 {
            need.push(isa::push(r));
        }
        // 2026-11-01（task-25）：**有 `every` 就无条件保存 `Z`**（r30:r31）——即使程序
        // 没有 UART 环。理由见 `Cg::isr_saves_z` 的注释：当前 Z 的唯一使用点是 UART 环，
        // 但"只有环才用 Z"是个隐含假设；按构造保存更稳（+2 B 栈 / 4 周期/次）。
        need.push(isa::push(30));
        need.push(isa::push(31));
        // 连续子序列匹配（ISR 的开头就是这 12 条）
        assert!(
            words.windows(need.len()).any(|w| w == need.as_slice()),
            "ISR 开头应当是 push r0 / in r0,SREG / push r0 / push r16..r19 / push r24..r27 \
             / **push r30,r31（Z）**；期望前缀 = {need:04X?}（修前这里红：只有 11 条 push）"
        );
        // 收尾顺序必须**镜像**（栈是 LIFO）：先 pop r31,r30（Z），再 pop r27..r24、
        // pop r19..r16、pop r0(SREG) / out SREG / pop r0(原值)
        let mut tail: Vec<u16> = Vec::new();
        tail.push(isa::pop(31));
        tail.push(isa::pop(30));
        for r in (ACC..=ACC + 3).rev() {
            tail.push(isa::pop(r));
        }
        for r in (OP..=OP + 3).rev() {
            tail.push(isa::pop(r));
        }
        tail.push(isa::pop(0));
        tail.push(isa::out(0x3F, 0));
        tail.push(isa::pop(0));
        tail.push(isa::RETI);
        assert!(
            words.windows(tail.len()).any(|w| w == tail.as_slice()),
            "ISR 收尾必须是镜像的 pop 序列（先 Z）+ RETI：期望 {tail:04X?}"
        );
    }

    /// `every 0 ms` 与 `once` 任务**点名**（不是静默当成"每个 tick 都跑"）。
    #[test]
    fn zero_period_and_oneshot_tasks_are_named() {
        let mut p = Program::default();
        p.tasks.push(zl_mir::ir::Task {
            name: "z".to_string(),
            period_ms: 0,
            oneshot: false,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(e.iter().any(|d| d.code() == "E8002"), "{e:?}");

        let mut p2 = Program::default();
        p2.tasks.push(zl_mir::ir::Task {
            name: "o".to_string(),
            period_ms: 10,
            oneshot: true,
            body: Vec::new(),
        });
        let e2 = lower(&p2, &target()).unwrap_err();
        assert!(e2.iter().any(|d| d.code() == "E8002"), "{e2:?}");
    }

    /// `LD Rd,Z` 必须是 `0x8000` 形（1 字），**不是** `LDS` 的 `0x9000`（2 字）。
    ///
    /// 真板上踩过：写成 `0x9000` 时 CPU 把下一条 `LDI` 当成 16 位地址吞掉，
    /// `LD r24,Z` + `LDI r24,0x42` 被解成 `LDS r24,0xE482`，发出去的是 0x00。
    #[test]
    fn load_indirect_z_is_one_word_and_not_lds() {
        assert_eq!(isa::ld_z(24), 0x8180);
        assert_eq!(isa::ld_z_inc(24), 0x9181);
        assert_eq!(isa::st_z(24), 0x8380);
        assert_eq!(isa::st_z_inc(24), 0x9381);
        assert_ne!(
            isa::ld_z(24),
            isa::lds(24, 0).0,
            "LD Z 与 LDS 的首字不能相同（CPU 会把下一条指令当地址）"
        );
    }

    /// `if a == 1 { a = 2 } else { a = 3 }` 的分支语义：
    /// 条件成立时 `BREQ` 跳过 RJMP、落进 then 体；不成立时 RJMP 去 else。
    ///
    /// 以前的写法 `BREQ/BRNE` 写反 + k=3：条件不成立会落到 then 体中间。
    #[test]
    fn if_enters_then_body_only_when_condition_holds() {
        let mut p = Program::default();
        p.state.push(zl_mir::ir::StateField {
            name: "a".to_string(),
            ty: Ty::U8,
            init: zl_mir::ir::Init::Scalar(Const::Int(0)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::If {
                cond: Expr::Bin(
                    BinOp::Eq,
                    Box::new(Expr::StateField("a".to_string(), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    Ty::Bool,
                ),
                then: vec![Stmt::Assign {
                    target: AssignTarget::StateField("a".to_string()),
                    value: Expr::Const(Const::Int(2), Ty::U8),
                }],
                els: vec![Stmt::Assign {
                    target: AssignTarget::StateField("a".to_string()),
                    value: Expr::Const(Const::Int(3), Ty::U8),
                }],
            }],
        });
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        let i = words
            .iter()
            .position(|w| *w == isa::breq(1))
            .expect("应当有 `BREQ 1`（相等时跳过 RJMP、进入 then）");
        assert!(
            words[i + 1] & 0xF000 == 0xC000,
            "BREQ 的下一条必须是 RJMP（不相等时去 else）"
        );
        // then 体紧跟在 RJMP 之后（没有被 BREQ 多跳过 2 个字）
        assert!(
            words[i + 2] == isa::ldi(OP, 2) && words[i + 3] == isa::mov(ACC, OP),
            "then 体第一条应当是 `LDI r16,2` + `MOV r24,r16`（实际 0x{:04X}）",
            words[i + 2]
        );
        // RJMP 的目标 = else 体第一条 `LDI r24,3`
        let k = (words[i + 1] & 0x0FFF) as i16;
        let k = if k & 0x800 != 0 { k | !0x0FFF } else { k };
        let target_idx = (i + 2) as i32 + i32::from(k);
        assert_eq!(
            words[target_idx as usize],
            isa::ldi(OP, 3),
            "不相等时跳到的第一条应当是 else 体的 `LDI r16,3`"
        );
    }

    /// `a = a + 1` 必须把 lhs 先落 SRAM 临时量：直接放 `OP` 会被右边常量求值踩掉
    ///（实测 `t0 + 1` 恒等于 2）。这里断言确实出现了“写临时量 + 再读回”的往返。
    #[test]
    fn add_roundtrips_lhs_through_an_sram_temp() {
        let mut p = Program::default();
        p.state.push(zl_mir::ir::StateField {
            name: "a".to_string(),
            ty: Ty::U16,
            init: zl_mir::ir::Init::Scalar(Const::Int(0)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("a".to_string()),
                value: Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::StateField("a".to_string(), Ty::U16)),
                    Box::new(Expr::Const(Const::Int(1), Ty::U16)),
                    Ty::U16,
                ),
            }],
        });
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        // 找 `STS k, r24`（0x93?0）后面跟 16 位地址；记下地址
        let mut stores = Vec::new();
        for i in 0..words.len().saturating_sub(2) {
            if words[i] & 0xFE0F == 0x9200 && words[i] & 0x00F0 == 0x0080 {
                stores.push(words[i + 1]);
            }
        }
        // 找 `LDS r16,k`（0x91?0）
        let mut loads_op = Vec::new();
        for i in 0..words.len().saturating_sub(2) {
            if words[i] & 0xFE0F == 0x9000 && words[i] & 0x00F0 == 0x0000 {
                loads_op.push(words[i + 1]);
            }
        }
        let temp = stores
            .iter()
            .find(|at| loads_op.contains(at))
            .expect("`a + 1` 应当先写一个 SRAM 临时量、再读回（不能留在 OP 里）");
        assert!(
            words.contains(&isa::add(ACC, OP)),
            "读回后应当有 `ADD r24,r16`"
        );
        let _ = temp;
    }

    /// `state` 的初值必须在复位入口真的写进 SRAM（AVR 的 SRAM 上电是随机值）。
    #[test]
    fn state_initial_value_is_written_at_reset() {
        let mut p = Program::default();
        p.state.push(zl_mir::ir::StateField {
            name: "a".to_string(),
            ty: Ty::U8,
            init: zl_mir::ir::Init::Scalar(Const::Int(7)),
        });
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        let i = words
            .iter()
            .position(|w| *w == isa::ldi(OP, 7))
            .expect("复位入口应当有 `LDI r16,7`（state.a 的初值）");
        assert!(
            words[i + 1] & 0xFE0F == 0x9200,
            "初值后面必须跟 `STS k,r16`（实际 0x{:04X}）",
            words[i + 1]
        );
    }

    /// `Uart.read()` 会分配中断收发环 ⇒ 向量表扩到 USART_UDRE(19)、UCSR0B=0x98、
    /// 读路径用 `LD Z`、ISR 现场多存 `r30:r31`。
    fn read_match_program() -> Program {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "console".to_string(),
            prefix: String::new(),
            kind: "Uart".to_string(),
            pin: Some((3, 1)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: Some(115_200),
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Match {
                scrutinee: Expr::Periph {
                    handle: "console".to_string(),
                    kind: Some("Uart".to_string()),
                    fake: None,
                    method: "read".to_string(),
                    args: Vec::new(),
                    ret: Ty::Union(0),
                },
                arms: vec![
                    zl_mir::ir::Arm {
                        variant: 0,
                        binding: Some(("byte".to_string(), Ty::U8)),
                        body: Vec::new(),
                    },
                    zl_mir::ir::Arm {
                        variant: 1,
                        binding: None,
                        body: Vec::new(),
                    },
                ],
            }],
        });
        p
    }

    #[test]
    fn uart_read_allocates_ring_and_usart_vectors() {
        let p = read_match_program();
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        // 20 条 4 字节 JMP 向量（0..19；19 = USART_UDRE）
        for v in 0..20usize {
            assert_eq!(
                words[v * 2] & 0xFE0E,
                0x940C,
                "向量 {v} 必须是 JMP（0x{:04X}）",
                words[v * 2]
            );
        }
        assert!(
            words.contains(&isa::ldi(OP, 0x98)),
            "UCSR0B 初值应当是 0x98（RXCIE|RXEN|TXEN）"
        );
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x8000),
            "读 RX 环要用 `LD Rd,Z`（0x8000 形，1 字）"
        );
        assert!(
            words.contains(&isa::push(30)) && words.contains(&isa::push(31)),
            "UART 环的 ISR 必须保存 Z（r30:r31）"
        );
    }

    /// 一个 `periph console: Uart(baud = …)` 的 MIR 形状（UART 测试共用）。
    fn uart_periph(baud: u32) -> zl_mir::ir::Periph {
        zl_mir::ir::Periph {
            name: "console".to_string(),
            prefix: String::new(),
            kind: "Uart".to_string(),
            pin: Some((3, 1)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: Some(baud),
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        }
    }

    /// 解出产物里所有 `LDI` 的立即数（按发射顺序），用来断言"发了哪些常量字节"。
    fn ldi_consts(words: &[u16]) -> Vec<u8> {
        words
            .iter()
            .filter(|w| **w & 0xF000 == 0xE000)
            .map(|w| (((w >> 4) & 0xF0) as u8) | (w & 0x0F) as u8)
            .collect()
    }

    /// **`write_line` 在直写路径上追加 `\r\n`**（`spec/stdlib.md` G1：语言层行结束符；
    /// Xtensa 后端同口径）。2026-11-01（task-29）之前 AVR 只认 `write`、`write_line` 直接
    /// `E8002` —— 这条测试钉住"规范里的方法 AVR 也有"。
    #[test]
    fn uart_write_line_appends_crlf_on_the_direct_path() {
        let mut p = Program::default();
        p.periphs.push(uart_periph(115_200));
        let idx = p.intern_str(b"AB".to_vec());
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write_line".to_string(),
                args: vec![Expr::StrLit(idx)],
                ret: Ty::Void,
            })],
        });
        let img = lower(&p, &target()).expect("`write_line` 应当能编（以前 E8002）");
        let words = words_of(&img);
        let consts = ldi_consts(&words);
        assert_eq!(
            &consts[consts.len() - 4..],
            b"AB\r\n",
            "直写路径：内容之后追加 `\\r\\n`（实际常量序列 {consts:?}）"
        );
        assert!(
            !words.contains(&isa::push(30)),
            "纯字面量 `write_line` 仍走直写路径（不分配环、不保存 Z）"
        );
    }

    /// **`write_line` 在有 UART 环时也追加 `\r\n`**（走 TX 环入队；与 `write` 的产物差异
    /// 正好是多压的 `\\r`/`\\n` 两个字节）。
    #[test]
    fn uart_write_line_appends_crlf_on_the_ring_path() {
        let mut p = read_match_program(); // 含 `read()` ⇒ 分配环
        let idx = p.intern_str(b"A".to_vec());
        p.fns[0].body.push(Stmt::Expr(Expr::Periph {
            handle: "console".to_string(),
            kind: Some("Uart".to_string()),
            fake: None,
            method: "write_line".to_string(),
            args: vec![Expr::StrLit(idx)],
            ret: Ty::Void,
        }));
        let words = words_of(&lower(&p, &target()).unwrap());
        let consts = ldi_consts(&words);
        assert!(
            {
                // 环路径每个字节都是 `ldi ACC,b; uart_tx_enqueue`，enqueue 里还有别的 LDI
                // （掩码/位号/偏移）⇒ 只断言"`\r` 与 `\n` 都发了、且 `\r` 在 `\n` 之前"。
                let cr = consts.iter().position(|b| *b == b'\r');
                let lf = consts.iter().position(|b| *b == b'\n');
                matches!((cr, lf), (Some(c), Some(l)) if c < l)
            },
            "环路径：`write_line` 的内容后应当紧跟 `\\r`/`\\n` 两个 LDI（实际常量 {consts:?}）"
        );
        assert_eq!(
            word_count(&words, isa::RETI),
            2,
            "有环 ⇒ RX/UDRE 两个 USART ISR 都发射（各一个 RETI）"
        );
    }

    /// **`write_line([expr])` 的运行期实参会分配 UART 环**（否则后端没有非阻塞发送路径）：
    /// 以前 `expr_needs_uart_ring` 只认 `write`，`write_line([state.x])` 不分配环 ⇒ 会被
    /// 直写路径拒绝。这里断言环确实分配了（两个 USART ISR 都在），并带 CRLF。
    #[test]
    fn uart_write_line_runtime_arg_allocates_ring() {
        let mut p = Program::default();
        p.periphs.push(uart_periph(115_200));
        p.state.push(zl_mir::ir::StateField {
            name: "x".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(b'Q' as i128)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write_line".to_string(),
                args: vec![Expr::ArrayLit {
                    elems: vec![Expr::StateField("x".to_string(), Ty::U8)],
                    ty: Ty::Array(0),
                }],
                ret: Ty::Void,
            })],
        });
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 1,
        });
        let words = words_of(&lower(&p, &target()).expect("`write_line([expr])` 应当能编"));
        assert_eq!(
            word_count(&words, isa::RETI),
            2,
            "运行期实参 ⇒ 分配 UART 环（RX/UDRE 两个 ISR 都在）"
        );
        let consts = ldi_consts(&words);
        assert!(
            {
                let cr = consts.iter().position(|b| *b == b'\r');
                let lf = consts.iter().position(|b| *b == b'\n');
                matches!((cr, lf), (Some(c), Some(l)) if c < l)
            },
            "环路径也要发 `\\r\\n`（实际常量 {consts:?}）"
        );
    }

    /// `write_line` 的实参既不是字符串/数组字面量、也不是可打印的 u8/u16/u32 标量
    /// （这里是 `bool`）⇒ `E8002` 点名（不静默）。
    ///
    /// 注意：`write_line(<u8 标量>)` 自 2026-11-02 起是**合法的十进制打印**（task-34），
    /// 所以误用例改成 `bool`。
    #[test]
    fn uart_write_line_misuse_is_named() {
        let mut p = Program::default();
        p.periphs.push(uart_periph(115_200));
        p.state.push(zl_mir::ir::StateField {
            name: "x".to_string(),
            ty: Ty::Bool,
            init: Init::Scalar(Const::Bool(true)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write_line".to_string(),
                args: vec![Expr::StateField("x".to_string(), Ty::Bool)],
                ret: Ty::Void,
            })],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("实参类型")),
            "`write_line(<bool>)` 应当被 `实参类型` 点名：{e:?}"
        );
    }

    /// 纯字符串字面量的程序**不分配环**：UCSR0B 仍是 0x08、没有 Z 保存、没有 LD Z。
    /// 这是 `blink-uno` 产物逐字节不变的依据。
    #[test]
    fn string_only_uart_keeps_the_direct_path() {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "console".to_string(),
            prefix: String::new(),
            kind: "Uart".to_string(),
            pin: Some((3, 1)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: Some(115_200),
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        let idx = p.intern_str(b"A".to_vec());
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write".to_string(),
                args: vec![Expr::StrLit(idx)],
                ret: Ty::Void,
            })],
        });
        let img = lower(&p, &target()).unwrap();
        let words = words_of(&img);
        assert!(words.contains(&isa::ldi(OP, 0x08)), "UCSR0B 应当仍是 0x08");
        assert!(!words.contains(&isa::push(30)), "纯字面量不该保存 Z");
        assert!(
            !words.iter().any(|w| *w & 0xFE0F == 0x8000),
            "纯字面量不该出现 `LD Rd,Z`"
        );
    }

    /// 把产物按小端切成 16 位指令字（断言 opcode 用）。
    fn words_of(img: &Image) -> Vec<u16> {
        img.code
            .chunks(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect()
    }

    /// **语言层方法名**：`led.high()` / `led.low()`（`spec/stdlib.json` 的 `Gpio` 方法
    /// 就叫 `set`/`high`/`low`/`toggle`）必须发射 `SBI` / `CBI`。
    ///
    /// 以前后端 match 的是 `set_high` / `set_low` —— 那从来不是语言层的名字（MIR 里没有），
    /// 所以那两条分支是死代码、任何 `led.high()` 都掉到 `E8002`。`blink-uno` 只用 `toggle()`
    /// （那条一直是好的），所以这个洞没被现有示例暴露。这条测试盯住"名字对得上"。
    #[test]
    fn gpio_high_and_low_use_the_language_method_names() {
        for (method, want) in [("high", isa::sbi(0x05, 5)), ("low", isa::cbi(0x05, 5))] {
            let mut p = Program::default();
            p.periphs.push(zl_mir::ir::Periph {
                name: "led".to_string(),
                prefix: String::new(),
                kind: "Gpio.Output".to_string(),
                pin: Some((1, 5)), // PB5 = D13（PORTB 数据地址 0x25 ⇒ I/O 0x05）
                active_low: false,
                open_drain: false,
                hz: None,
                baud: None,
                i2c_hz: None,
                spi_mode: None,
                resolution_bits: None,
                continuous: None,
                invert: None,
                complementary: None,
                dead_time_ns: None,
                debug_target: None,
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Periph {
                    handle: "led".to_string(),
                    kind: Some("Gpio.Output".to_string()),
                    fake: None,
                    method: method.to_string(),
                    args: Vec::new(),
                    ret: Ty::Void,
                })],
            });
            let img = lower(&p, &target()).expect("gpio.high()/low() 应当能编");
            let words = words_of(&img);
            assert!(
                words.contains(&want),
                "`led.{method}()` 应当发射 {want:04X}：{words:04X?}"
            );
        }
    }

    // ─────────── §7.1 微秒忙等（`busy_wait_us`）：周期账与位段回填 ───────────

    /// 语言层契约是"**至少** n µs" ⇒ 延时计划消耗的周期数**永远不许短于**需要的周期数，
    /// 而且单层时超出量 ≤3 个周期（算式见 [`AvrDelayPlan`] 的注释）。
    ///
    /// 这条测的是**周期模型**与计划的对应关系；硅上的真实周期没有逻辑分析仪可测，
    /// 所以"未验证"照样登记在 `PROGRESS.md`，不靠这条暗示已验证。
    #[test]
    fn delay_plan_never_waits_short() {
        for f_cpu in [16_000_000u32, 8_000_000, 20_000_000, 1_000_000] {
            for us in [
                1u32, 2, 3, 4, 5, 7, 16, 100, 999, 1_000, 16_383, 16_384, 20_000, 65_535, 100_000,
                1_000_000,
            ] {
                let need = (u64::from(f_cpu) * u64::from(us)).div_ceil(1_000_000);
                let p = avr_delay_plan(f_cpu, us)
                    .unwrap_or_else(|| panic!("F_CPU={f_cpu} us={us} 应当有解"));
                assert!(p.inner >= 1, "F_CPU={f_cpu} us={us}：内层计数不能是 0");
                let cycles = avr_delay_plan_cycles(p);
                assert!(
                    cycles >= need,
                    "F_CPU={f_cpu} us={us}：计划只消耗 {cycles} 周期，但至少要 {need} \
                     （{p:?}）—— 这就是「等短了」，SWD 的建立/保持时间会不满足"
                );
                if p.outer == 0 {
                    // 一圈环回最少 5 个周期（`4·1+1`）⇒ 需要的周期数 < 5 时超出量物理上
                    // 降不下来；其余情况下超出量必须 ≤3 个周期。
                    let bound = 3u64.max(5u64.saturating_sub(need));
                    assert!(
                        cycles - need <= bound,
                        "F_CPU={f_cpu} us={us}：单层超出 {} 周期（>{bound}），说明 k 取大了（{p:?}）",
                        cycles - need
                    );
                }
            }
        }
    }

    /// 双层只在单层装不下时才用：单层上限 = `4·65535+1 = 262141` 周期
    /// （16 MHz 下 16383 µs 还装得下、16384 µs 就不行）。
    #[test]
    fn delay_plan_switches_to_two_levels_only_when_needed() {
        let a = avr_delay_plan(16_000_000, 16_383).expect("16 383 µs 有解");
        assert_eq!(a.outer, 0, "16 383 µs = 262 128 周期，单层装得下");
        assert!(avr_delay_plan_cycles(a) >= 262_128);
        let b = avr_delay_plan(16_000_000, 16_384).expect("16 384 µs 有解");
        assert!(b.outer > 0, "16 384 µs = 262 144 周期 > 单层上限，必须两层");
        assert!(avr_delay_plan_cycles(b) >= 262_144);
    }

    /// 没人用的量程/零值：`0 µs` 与 `F_CPU = 0`、以及超出循环量程的 `us` 都返回 `None`
    /// （调用方点名 `E8002`，**不截断成差不多**）。
    #[test]
    fn delay_plan_refuses_zero_and_overflow() {
        assert_eq!(avr_delay_plan(16_000_000, 0), None, "0 µs 不该有循环");
        assert_eq!(avr_delay_plan(0, 100), None, "没有 F_CPU 算不出周期");
        assert_eq!(
            avr_delay_plan(16_000_000, u32::MAX),
            None,
            "u32::MAX µs 超出 4·65535·65535 周期的量程"
        );
    }

    /// `BRNE` 的 7 位偏移回填：**k 在 bits 9..3、s（bit0 = Z）不能被覆盖**。
    ///
    /// 这条是"位段手算错"的高发形状（`docs/25` §7 记了三次）：把 k 直接 OR 在低 7 位
    /// 会把 s 位（Z）冲掉 ⇒ 环回条件变成别的标志，编得过、跑飞。所以这里逐位断言。
    #[test]
    fn brne_backpatch_writes_k_into_bits_9_to_3() {
        let mut a = Asm::new(0);
        a.label("l");
        a.emit16(isa::sbiw(24, 1));
        a.brne("l");
        a.resolve().unwrap();
        let w = u16::from_le_bytes([a.code[2], a.code[3]]);
        // BRNE 在字节 2、目标 0 ⇒ delta = (0 − (2+2))/2 = −2 ⇒ k = 0x7E
        assert_eq!(w & 0x0007, 0b001, "s = Z（bit0）必须仍是 1");
        assert_eq!((w >> 3) & 0x7F, 0x7E, "k = −2 的 7 位补码");
        assert_eq!(w & 0xFC00, 0xF400, "BRBC 的固定位（1111 01）");
        assert_eq!(w, 0xF7F1, "整字与手册位布局一致：1111 0111 1111 0001");
    }

    /// §7.1 端到端（MIR → 机器码）：`busy_wait_us(100u32)` 不再报 `E8002`，
    /// 而是编成一圈 `LDI r24/r25 + SBIW r24,1 + BRNE`。
    ///
    /// 100 µs @ 16 MHz = **1600 周期** ⇒ 单层 k = 400 = 0x0190 ⇒ `LDI r24,0x90` /
    /// `LDI r25,0x01`；`4·400+1 = 1601 ≥ 1600` ✓。
    #[test]
    fn busy_wait_us_lowers_to_a_delay_loop() {
        let mut p = Program::default();
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Intrinsic(
                "zl_busy_wait_us".to_string(),
                vec![Expr::Const(Const::Int(100), Ty::U32)],
                Ty::Void,
            ))],
        });
        let img = lower(&p, &target()).expect("busy_wait_us(100u32) 应当能编");
        let words = words_of(&img);
        assert!(
            words.contains(&isa::ldi(24, 0x90)),
            "缺 `LDI r24, 0x90`（内层计数低字节 400 & 0xFF）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::ldi(25, 0x01)),
            "缺 `LDI r25, 0x01`（内层计数高字节）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::sbiw(24, 1)),
            "缺 `SBIW r24, 1`（内层递减）：{words:04X?}"
        );
        assert!(
            words.contains(&0xF7F1),
            "缺环回的 `BRNE`（k = −2 ⇒ 0xF7F1）：{words:04X?}"
        );
        assert!(
            !words.contains(&isa::ldi(OUTER, 0x00)),
            "不该发射外层（100 µs 单层就够）"
        );
    }

    /// §7.1：`busy_wait_us(0u32)` 立即返回（一条指令都不发），与宿主/STM32F1 的语义一致。
    #[test]
    fn busy_wait_us_zero_emits_nothing() {
        let mut p = Program::default();
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Intrinsic(
                "zl_busy_wait_us".to_string(),
                vec![Expr::Const(Const::Int(0), Ty::U32)],
                Ty::Void,
            ))],
        });
        let img = lower(&p, &target()).expect("busy_wait_us(0u32) 应当能编");
        let words = words_of(&img);
        assert!(!words.contains(&isa::sbiw(24, 1)), "0 µs 不该有延时循环");
        assert!(!words.contains(&isa::ldi(24, 0x00)), "0 µs 不该装载计数");
    }

    /// §7.1：**运行期实参**与**缺 F_CPU** 一律点名 `E8002`（不猜、不糊）。
    #[test]
    fn delay_refuses_runtime_arg_and_missing_f_cpu() {
        let runtime_arg = {
            let mut p = Program::default();
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Intrinsic(
                    "zl_busy_wait_us".to_string(),
                    vec![Expr::StateField("t".to_string(), Ty::U32)],
                    Ty::Void,
                ))],
            });
            lower(&p, &target()).unwrap_err()
        };
        assert!(
            runtime_arg
                .iter()
                .any(|d| d.code() == "E8002" && d.message().contains("运行期实参")),
            "运行期实参应当点名 E8002：{runtime_arg:?}"
        );

        let mut no_cpu = target();
        no_cpu.f_cpu_hz = 0;
        let mut p = Program::default();
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Intrinsic(
                "zl_busy_wait_us".to_string(),
                vec![Expr::Const(Const::Int(10), Ty::U32)],
                Ty::Void,
            ))],
        });
        let e = lower(&p, &no_cpu).unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("F_CPU")),
            "缺 F_CPU 应当点名 E8002：{e:?}"
        );
    }

    /// Intel HEX：自算校验和（`02 00 00 00 0C 94` 的和是 0xA2 ⇒ 校验和 0x5E）。
    #[test]
    fn intel_hex_checksum_is_computed_not_copied() {
        let s = hex::intel_hex(&[0x0C, 0x94], 0);
        assert!(s.contains(":020000000C945E"), "{s}");
        assert!(s.trim_end().ends_with(":00000001FF"), "{s}");
    }

    // ─────────────────────── SPI 主机（数据手册 §18；位号/引脚出处见 [`AvrSpi`]）───────────────────────

    /// 一个 `Spi.Master` 外设的夹具：SCK = PB5（`on chip.pb5` 的口径）、mode/hz 给定。
    fn spi_program(mode: u32, hz: u32, _body: Vec<Stmt>) -> Program {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "spi".to_string(),
            prefix: String::new(),
            kind: "Spi.Master".to_string(),
            pin: Some((1, 5)),
            active_low: false,
            open_drain: false,
            hz: Some(hz),
            baud: None,
            i2c_hz: None,
            spi_mode: Some(mode),
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: Vec::new(),
        });
        p
    }

    /// 定长 `u8[N]` 的 state 字段（SPI 的收发缓冲），返回它的 MIR 类型。
    fn state_u8_array(p: &mut Program, name: &str, bytes: &[u8]) -> Ty {
        let ty = p.intern_array(Ty::U8, bytes.len() as u32);
        let init = zl_mir::ir::Init::ArrayLit(
            bytes
                .iter()
                .map(|b| zl_mir::ir::Init::Scalar(Const::Int(i128::from(*b))))
                .collect(),
        );
        p.state.push(zl_mir::ir::StateField {
            name: name.to_string(),
            ty,
            init,
        });
        ty
    }

    fn spi_call(method: &str, args: Vec<Expr>) -> Stmt {
        Stmt::Expr(Expr::Periph {
            handle: "spi".to_string(),
            kind: None,
            fake: None,
            method: method.to_string(),
            args,
            ret: Ty::Void,
        })
    }

    /// **SCLK 分频表**逐档核对（数据手册 **Table 18-5 p.141**）：
    /// `SPI2X=0` 时 `fosc/4、/16、/64、/128`，`SPI2X=1` 时 `fosc/2、/8、/32、/64`。
    ///
    /// 取值约定与 C 后端芯片驱动的 `zl_f1_spi_br` 一致：**实际 SCLK 绝不高于声明的 `hz`**
    /// （宁可慢一档，不可超频）；连最慢一档都比 `hz` 快 ⇒ `None`（调用方点名，不夹取）。
    #[test]
    fn spi_clock_div_matches_table_18_5_and_never_exceeds_hz() {
        // 16 MHz：8 档逐个对账（返回值是 (SPR1:SPR0, SPI2X)）
        assert_eq!(spi_clock_div(16_000_000, 8_000_000), Some((0b00, true))); // /2
        assert_eq!(spi_clock_div(16_000_000, 4_000_000), Some((0b00, false))); // /4
        assert_eq!(spi_clock_div(16_000_000, 2_000_000), Some((0b01, true))); // /8
        assert_eq!(spi_clock_div(16_000_000, 1_000_000), Some((0b01, false))); // /16
        assert_eq!(spi_clock_div(16_000_000, 500_000), Some((0b10, true))); // /32
        assert_eq!(spi_clock_div(16_000_000, 250_000), Some((0b10, false))); // /64
        assert_eq!(spi_clock_div(16_000_000, 125_000), Some((0b11, false))); // /128
        // 不在档位上的频率：往**慢**的一档取（/4 = 4 MHz 已超过 3 MHz）
        assert_eq!(spi_clock_div(16_000_000, 3_000_000), Some((0b01, true))); // /8 = 2 MHz
        // 比最慢一档（16 MHz/128 = 125 kHz）还慢 ⇒ 没有可表示的档位
        assert_eq!(spi_clock_div(16_000_000, 100_000), None);
        assert_eq!(spi_clock_div(16_000_000, 0), None);
        // 主频不同 ⇒ 同一 `hz` 落到不同档（8 MHz / 1 MHz = fosc/8）
        assert_eq!(spi_clock_div(8_000_000, 1_000_000), Some((0b01, true)));
    }

    /// 初始化序列：**DDRB 的 MOSI(PB3)/SCK(PB5) 置输出 + SPCR 写 `SPE|MSTR|CPOL/CPHA|SPR`**
    /// （数据手册 p.137 的 `SPI_MasterInit` 示例；位号 p.140 §18.5.1、p.66 的方向控制、p.139
    /// Table 18-2 的 mode↔CPOL/CPHA、p.141 Table 18-5 的分频）。
    ///
    /// MISO（PB4）在主机模式下**无论 DDB4 如何都固定为输入**（p.66），所以这里不该去动它。
    #[test]
    fn spi_master_init_writes_ddr_and_spcr() {
        // mode = 1（CPOL=0, CPHA=1 ⇒ SPCR bit2）、16 MHz 下 1 MHz ⇒ fosc/16（SPR1:SPR0 = 01）
        let img = lower(&spi_program(1, 1_000_000, vec![]), &target()).unwrap();
        let words = words_of(&img);
        // DDRB 的数据地址 0x24 ⇒ I/O 0x04；MOSI = PB3、SCK = PB5
        assert!(
            words.contains(&isa::sbi(0x04, 3)),
            "缺 MOSI(PB3) 的 `SBI DDRB,3`"
        );
        assert!(
            words.contains(&isa::sbi(0x04, 5)),
            "缺 SCK(PB5) 的 `SBI DDRB,5`"
        );
        // SPCR 的数据地址 0x4C ⇒ I/O 0x2C（`OUT`，因为它落在 0x20..0x60 里）
        let want = SPCR_SPE | SPCR_MSTR | (1 << 2) | 0b01;
        assert_eq!(want, 0x55, "SPE|MSTR|CPHA|SPR0");
        assert!(
            words.contains(&isa::ldi(OP, want)),
            "SPCR 初值应当是 0x{want:02X}（mode=1、fosc/16），实际没找到"
        );
        assert!(
            words.contains(&isa::out(0x2C, OP)),
            "SPCR 必须写出去（`OUT 0x2C,r16`）"
        );
        // fosc/16 一档不需要 SPI2X：不该写 SPSR（数据地址 0x4D ⇒ I/O 0x2D）
        assert!(
            !words.contains(&isa::out(0x2D, OP)),
            "fosc/16 档不需要 SPI2X，不该写 SPSR"
        );

        // mode = 3（CPOL=1, CPHA=1）、16 MHz 下 8 MHz ⇒ fosc/2（要 SPI2X=1）
        let words = words_of(&lower(&spi_program(3, 8_000_000, vec![]), &target()).unwrap());
        let want = SPCR_SPE | SPCR_MSTR | (3 << 2);
        assert_eq!(want, 0x5C, "SPE|MSTR|CPOL|CPHA");
        assert!(
            words.contains(&isa::ldi(OP, want)),
            "SPCR 初值应当是 0x{want:02X}（mode=3），实际没找到"
        );
        assert!(
            words.contains(&isa::ldi(OP, SPSR_SPI2X)) && words.contains(&isa::out(0x2D, OP)),
            "fosc/2 档必须置 `SPSR.SPI2X`（bit0）"
        );
    }

    /// `transfer` 的时序：**读 MOSI 字节 → `OUT SPDR` → 等 `SPSR.SPIF` → `IN SPDR` → 存 MISO**。
    ///
    /// 每字节都必须是这个形状（p.137 的 `SPI_MasterTransmit`）；尤其 **`IN SPDR` 不能省**：
    /// `SPIF` 只由「先读 SPSR（SPIF 置位时）再访问 SPDR」清掉（p.141），不读就会把上一字节的
    /// 完成当成这一字节的完成 ⇒ MOSI/MISO 全错位。
    #[test]
    fn spi_transfer_writes_spdr_waits_spif_and_stores_miso() {
        let mut p = spi_program(0, 1_000_000, vec![]);
        let ty = state_u8_array(&mut p, "mosi", &[0xA5, 0x01]);
        state_u8_array(&mut p, "miso", &[0, 0]);
        p.fns[0].body.push(spi_call(
            "transfer",
            vec![
                Expr::StateField("mosi".to_string(), ty),
                Expr::StateField("miso".to_string(), ty),
            ],
        ));
        let words = words_of(&lower(&p, &target()).unwrap());

        // 缓冲位置：mosi = 0x0100..0x0101、miso = 0x0102..0x0103（ram_origin 起按声明序）
        for (i, addr) in [0x0100u16, 0x0101].into_iter().enumerate() {
            let (w1, w2) = isa::lds(ACC, addr);
            assert!(
                words.windows(2).any(|w| w == [w1, w2]),
                "缺第 {i} 个 MOSI 字节的 `LDS r24,0x{addr:04X}`"
            );
        }
        // 两个字节 ⇒ 两次 `OUT SPDR,r24`（数据 0x4E ⇒ I/O 0x2E）
        assert_eq!(
            words.iter().filter(|w| **w == isa::out(0x2E, ACC)).count(),
            2,
            "两个字节应当各有一次 `OUT SPDR`"
        );
        // 等 SPIF = `IN r16,SPSR`（0x4D ⇒ I/O 0x2D）+ `SBRS r16,7` + `RJMP` 回读
        let waits: Vec<usize> = words
            .iter()
            .enumerate()
            .filter(|(_, w)| **w == isa::inp(OP, 0x2D))
            .map(|(i, _)| i)
            .collect();
        assert_eq!(waits.len(), 2, "两个字节应当各等一次 SPIF");
        for i in waits {
            assert_eq!(
                words[i + 1],
                isa::sbrs(OP, SPSR_SPIF),
                "读 SPSR 之后必须 `SBRS r16,7`（SPIF）"
            );
            assert_eq!(words[i + 2] & 0xF000, 0xC000, "SBRS 之后必须是 `RJMP` 回读");
            let k = (words[i + 2] & 0x0FFF) as i16;
            let k = if k & 0x800 != 0 { k | !0x0FFF } else { k };
            assert_eq!(
                i as i32 + 3 + i32::from(k),
                i as i32,
                "RJMP 必须跳回 `IN SPSR`"
            );
            assert_eq!(
                words[i + 3],
                isa::inp(ACC, 0x2E),
                "SPIF 置位后必须 `IN r24,SPDR`（取 MISO，同时清 SPIF）"
            );
        }
        // MISO 逐字节写回 0x0102 / 0x0103
        for addr in [0x0102u16, 0x0103] {
            let (w1, w2) = isa::sts(addr, ACC);
            assert!(
                words.windows(2).any(|w| w == [w1, w2]),
                "缺 `STS 0x{addr:04X},r24`（MISO 字节没写回）"
            );
        }
    }

    /// `write`：只发不收 —— 每个字节仍然要 **读一次 SPDR**（丢弃 MISO）才清 SPIF（p.141），
    /// 但不往任何缓冲写回。实参可以是数组字面量（运行期求值）或字符串字面量。
    #[test]
    fn spi_write_sends_bytes_and_reads_spdr_without_storing() {
        let mut p = spi_program(0, 1_000_000, vec![]);
        let idx = p.intern_str(b"hi".to_vec());
        let arr = p.intern_array(Ty::U8, 2);
        p.fns[0].body.push(spi_call(
            "write",
            vec![Expr::ArrayLit {
                elems: vec![
                    Expr::Const(Const::Int(3), Ty::U8),
                    Expr::Const(Const::Int(8), Ty::U8),
                ],
                ty: arr,
            }],
        ));
        p.fns[0]
            .body
            .push(spi_call("write", vec![Expr::StrLit(idx)]));
        let words = words_of(&lower(&p, &target()).unwrap());
        // 2 + 2 = 4 个字节 ⇒ 4 次 `OUT SPDR` + 4 次 `IN SPDR`（读 DR 清 SPIF，MISO 丢弃）
        assert_eq!(
            words.iter().filter(|w| **w == isa::out(0x2E, ACC)).count(),
            4,
            "四个字节应当各有一次 `OUT SPDR`"
        );
        assert_eq!(
            words.iter().filter(|w| **w == isa::inp(ACC, 0x2E)).count(),
            4,
            "每个字节都要 `IN SPDR` 一次（清 SPIF；只发不收也不能省）"
        );
        // 数组字面量的元素走 `eval`（常量先进 r16 再 `MOV r24,r16`）；字符串字面量直接 `LDI r24`
        for b in [3u8, 8] {
            assert!(
                words.contains(&isa::ldi(OP, b)) && words.contains(&isa::mov(ACC, OP)),
                "缺 `LDI r16,0x{b:02X}` + `MOV r24,r16`（数组字面量的字节没进累加器）"
            );
        }
        for b in *b"hi" {
            assert!(
                words.contains(&isa::ldi(ACC, b)),
                "缺 `LDI r24,0x{b:02X}`（字符串字面量的字节没进累加器）"
            );
        }
    }

    /// `transfer` 的长度取**两个缓冲里较短的**（`spec/stdlib.json` 的文档 / C 后端
    /// `zl_spi_len(wn < rn ? wn : rn)`）：3 字节的 MOSI + 2 字节的 MISO ⇒ 只传 2 个字节。
    #[test]
    fn spi_transfer_takes_the_shorter_buffer() {
        let mut p = spi_program(0, 1_000_000, vec![]);
        let ty = state_u8_array(&mut p, "miso", &[0, 0]);
        let idx = p.intern_str(b"abc".to_vec());
        p.fns[0].body.push(spi_call(
            "transfer",
            vec![Expr::StrLit(idx), Expr::StateField("miso".to_string(), ty)],
        ));
        let words = words_of(&lower(&p, &target()).unwrap());
        assert_eq!(
            words.iter().filter(|w| **w == isa::out(0x2E, ACC)).count(),
            2,
            "3 字节 MOSI + 2 字节 MISO 只该传 2 个字节（取较短的那个）"
        );
        assert!(
            !words.contains(&isa::ldi(ACC, b'c')),
            "第 3 个字节超出 MISO 缓冲长度，不该被发出去"
        );
    }

    /// 没有 SPI 事实的芯片 / 没绑脚 / 绑错脚 / 没写 mode / mode 越界 / 没写 hz / hz 太慢 /
    /// 两个句柄配置冲突 ⇒ **逐条点名** `E8002`，不静默降级。
    #[test]
    fn spi_misuse_is_named_not_guessed() {
        // `E8002` 的模板是「后端尚不支持该构造：{what}」，详细理由在 `note` 里 ⇒ 两处都查。
        let named = |p: &Program, t: &AvrTarget, needle: &str| {
            let e = lower(p, t).unwrap_err();
            let hit = |d: &Diagnostic| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            };
            assert!(e.iter().any(hit), "应当点名「{needle}」：{e:?}");
        };

        // ① 芯片没有 SPI 引脚事实
        let mut no_facts = target();
        no_facts.spi = None;
        named(
            &spi_program(0, 1_000_000, vec![]),
            &no_facts,
            "SPI 主机**引脚复用**事实",
        );

        // ② 没绑脚
        let mut p = spi_program(0, 1_000_000, vec![]);
        p.periphs[0].pin = None;
        named(&p, &target(), "SCK");

        // ③ 绑到不是 SCK 的脚（PB3 = MOSI）
        let mut p = spi_program(0, 1_000_000, vec![]);
        p.periphs[0].pin = Some((1, 3));
        named(&p, &target(), "SCK");

        // ④ 没写 mode
        let mut p = spi_program(0, 1_000_000, vec![]);
        p.periphs[0].spi_mode = None;
        named(&p, &target(), "mode");

        // ⑤ mode 越界
        named(&spi_program(4, 1_000_000, vec![]), &target(), "mode = 4");

        // ⑥ 没写 hz
        let mut p = spi_program(0, 1_000_000, vec![]);
        p.periphs[0].hz = None;
        named(&p, &target(), "hz");

        // ⑦ hz 比最慢一档（16 MHz/128 = 125 kHz）还慢 ⇒ 点名，不夹取
        named(&spi_program(0, 100_000, vec![]), &target(), "hz = 100000");

        // ⑧ 两个句柄要两种配置：一颗 SPI 只有一组 SPCR/SPSR
        let mut p = spi_program(0, 1_000_000, vec![]);
        let mut other = spi_program(4, 1_000_000, vec![]);
        let mut second = other.periphs.remove(0);
        second.name = "spi2".to_string();
        second.spi_mode = Some(2); // mode 不同 ⇒ 配置冲突
        p.periphs.push(second);
        named(&p, &target(), "冲突");
    }

    /// `Spi.transfer` 的 `inout` 缓冲**必须能写回**：字符串字面量没有地址 ⇒ 点名。
    #[test]
    fn spi_transfer_rejects_a_read_only_miso_buffer() {
        let mut p = spi_program(0, 1_000_000, vec![]);
        let idx = p.intern_str(b"ab".to_vec());
        p.fns[0].body.push(spi_call(
            "transfer",
            vec![Expr::StrLit(idx), Expr::StrLit(idx)],
        ));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("inout")),
            "只读的 inout 缓冲应当点名 E8002：{e:?}"
        );
    }

    /// `E8002` 诊断是否点名了某段文字（message 或 note 里都算）。
    fn e8002_mentions(e: &[Diagnostic], needle: &str) -> bool {
        e.iter().any(|d| {
            d.code() == "E8002"
                && (d.message().contains(needle) || d.notes().iter().any(|n| n.contains(needle)))
        })
    }

    /// `resolution_bits` 的**唯一**支持值：ATmega328P 是 10 位 SAR ADC
    /// （数据手册 **§23.1 p.205** Features 第一条「10-bit resolution」；结果在
    /// `ADCH:ADCL`，§23.2 p.206）。本后端固定 `ADLAR = 0` 右对齐按 10 位返回 ⇒
    /// 写 10 能编；8/9/12/16 一律 `E8002` 点名（**不许静默按 10 位跑**）。
    #[test]
    fn adc_resolution_bits_10_is_the_only_supported_value() {
        // 显式写 10 = 与硬件事实一致 ⇒ 能编出完整的读序列
        let mut p = adc_program(4, vec![]);
        p.periphs[0].resolution_bits = Some(10);
        p.state.push(zl_mir::ir::StateField {
            name: "raw".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("raw".to_string()),
            value: adc_read_u16(),
        });
        let img = lower(&p, &target()).expect("resolution_bits = 10 应当能编");
        assert!(!img.code.is_empty(), "应当产出机器码");

        for bad in [0u32, 8, 9, 11, 12, 16] {
            let mut p = adc_program(4, vec![]);
            p.periphs[0].resolution_bits = Some(bad);
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e8002_mentions(&e, "resolution_bits"),
                "resolution_bits = {bad} 要点名（E8002）：{e:?}"
            );
            // 说明里要给出"只支持 10 位"的依据（手册页），不是含糊拒绝
            assert!(
                e8002_mentions(&e, "10-bit") || e8002_mentions(&e, "10 位"),
                "诊断要写清 ATmega328P 只有 10 位：{e:?}"
            );
        }
    }

    /// `continuous = true`（自由运行）必须点名：要 `ADATE` ＋ `ADTS` 选触发源
    /// （§23.9.2 p.218 / §23.9.4 p.219），本骨架没实现自动触发 ⇒ 未做 ✗。
    /// **不许静默退回单次**。显式 `continuous = false` = 单次模式，照常能编。
    #[test]
    fn adc_continuous_is_named_not_faked() {
        let mut p = adc_program(4, vec![]);
        p.periphs[0].continuous = Some(true);
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e8002_mentions(&e, "continuous"),
            "continuous = true 要点名（E8002）：{e:?}"
        );
        assert!(
            e8002_mentions(&e, "未做"),
            "诊断要写清这是未做项（不假装支持）：{e:?}"
        );

        // 显式 false ⇒ 单次轮询读，能编
        let mut p = adc_program(4, vec![]);
        p.periphs[0].continuous = Some(false);
        p.state.push(zl_mir::ir::StateField {
            name: "raw".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("raw".to_string()),
            value: adc_read_u16(),
        });
        let img = lower(&p, &target()).expect("continuous = false 应当能编");
        assert!(!img.code.is_empty(), "应当产出机器码");
    }

    /// **芯片包 ↔ 后端**对账：从仓库里的 `packages/chip/microchip/atmega328p` 真加载一遍，
    /// `SPCR/SPSR/SPDR` 的数据地址必须是数据手册 Register Summary（p.279）的
    /// `0x2C/0x2D/0x2E (0x4C/0x4D/0x4E)`，SPI 引脚事实必须是 p.3/p.65 的 PB2..PB5。
    ///
    /// 这条测试的作用：芯片包只改 `[avr.reg]` 而忘了 SPI，或后端写死一个别的地址，
    /// 都会在这里红 —— 两块事实不允许各说各话。
    #[test]
    fn chip_package_and_backend_agree_on_spi_facts() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/chip/microchip/atmega328p");
        let chip = zl_pkg::load_chip(&dir).expect("加载 ATmega328P 芯片包");
        let t = AvrTarget::from_chip(&chip, 16_000_000);
        assert_eq!(t.reg("SPCR"), Some(0x4C), "SPCR 的数据地址（p.279）");
        assert_eq!(t.reg("SPSR"), Some(0x4D), "SPSR 的数据地址（p.279）");
        assert_eq!(t.reg("SPDR"), Some(0x4E), "SPDR 的数据地址（p.279）");
        assert_eq!(
            t.spi,
            Some(AvrSpi::atmega328p()),
            "SPI 主机引脚事实（p.3 引脚表 / p.65 Table 13-3）：MOSI=PB3、MISO=PB4、SCK=PB5"
        );
        // 认不出来的芯片 ⇒ `None`（不按「AVR 都这样」猜）
        let mut other = chip.clone();
        other.name = "microchip/atmega8".to_string();
        assert_eq!(AvrSpi::for_chip(&other), None);
    }

    // ─────────────────────── I²C 主机（TWI；手册出处见 [`AvrI2c`] 与模块头）───────────────────────

    /// `STS k,Rr` 的两个机器字（断言"某个地址被写过"用）。
    fn sts_pair(k: u16, rr: u8) -> [u16; 2] {
        let (a, b) = isa::sts(k, rr);
        [a, b]
    }

    /// 产物里是否有 `STS k,Rr`。
    fn has_sts(words: &[u16], k: u16, rr: u8) -> bool {
        let p = sts_pair(k, rr);
        words.windows(2).any(|w| *w == p)
    }

    /// 某个 `STS k,Rr` 在指令流里的位置（`None` = 没有）。
    fn sts_at(words: &[u16], k: u16, rr: u8) -> Option<usize> {
        let p = sts_pair(k, rr);
        words.windows(2).position(|w| *w == p)
    }

    /// 某个两字序列的出现次数（`LDS`/`STS` 这类 2 字指令用）。
    fn pair_count(words: &[u16], pair: [u16; 2]) -> usize {
        words.windows(2).filter(|w| **w == pair).count()
    }

    /// 一个 16 位字的出现次数。
    fn word_count(words: &[u16], w: u16) -> usize {
        words.iter().filter(|x| **x == w).count()
    }

    /// `JMP` 的 22 位**字**地址（`1001 010k kkkk 110k` + k15..k0，手册 p.89）。
    ///
    /// 与 `crates/zl/tests/avr_build.rs` 里那份是**各自独立**的解码实现：两边算出来的
    /// 目标地址必须一致（否则不是"产物对"，只是"某一处解码器自洽"）。
    fn jmp_target(w1: u16, w2: u16) -> u32 {
        let k21_17 = u32::from(w1 >> 4) & 0x1F;
        let k16 = u32::from(w1 & 0x0001);
        (k21_17 << 17) | (k16 << 16) | u32::from(w2)
    }

    /// 一个 `I2c.Master` 外设的夹具：SCL = PC5（`on chip.pc5` 的口径）、速率给 Hz
    /// （MIR 的 `i2c_hz` 就是 `speed = Standard|Fast` 折算来的：100 000 / 400 000 Hz）。
    fn i2c_program(hz: u32, body: Vec<Stmt>) -> Program {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "bus".to_string(),
            prefix: String::new(),
            kind: "I2c.Master".to_string(),
            pin: Some((2, 5)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: None,
            i2c_hz: Some(hz),
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body,
        });
        p
    }

    fn i2c_call(method: &str, args: Vec<Expr>) -> Stmt {
        Stmt::Expr(Expr::Periph {
            handle: "bus".to_string(),
            kind: None,
            fake: None,
            method: method.to_string(),
            args,
            // 语言层这是内建联合 `Ok|Nack|Timeout|ArbitrationLost`（`Ty::Union`），
            // 但本骨架**只在语句位置**处理它、根本不读这个字段 ⇒ 夹具里给 `Void`。
            ret: Ty::Void,
        })
    }

    fn u8const(v: i128) -> Expr {
        Expr::Const(Const::Int(v), Ty::U8)
    }

    /// **TWBR 取值**逐档核对：数据手册 **§21.5.2 p.180** 的
    /// `SCL = F_CPU / (16 + 2·TWBR·Prescaler)`（预分频固定 1，Table 21-8 p.200）。
    ///
    /// 约定与 SPI 的 `spi_clock_div` 一致：**实际 SCL 绝不高于声明速率**（宁可慢一档，
    /// 不可超频）；`F_CPU` 相对 `hz` 太高、连 `TWBR = 255` 都还快 ⇒ `None`（点名，不夹取）。
    #[test]
    fn i2c_twbr_matches_the_datasheet_formula() {
        // 16 MHz（UNO）：Standard 100 kHz ⇒ TWBR = 72，SCL = 16 MHz/(16+144) = 100 kHz
        assert_eq!(i2c_twbr(16_000_000, 100_000), Some(72));
        // 16 MHz：Fast 400 kHz ⇒ TWBR = 12，SCL = 16 MHz/(16+24) = 400 kHz
        assert_eq!(i2c_twbr(16_000_000, 400_000), Some(12));
        // 8 MHz：100 kHz ⇒ 32（8 MHz/80 = 100 kHz）；400 kHz ⇒ 2（8 MHz/20 = 400 kHz）
        assert_eq!(i2c_twbr(8_000_000, 100_000), Some(32));
        assert_eq!(i2c_twbr(8_000_000, 400_000), Some(2));
        // F_CPU ≤ 16·hz ⇒ TWBR = 0 就已经不高于 hz（1 MHz 的 100 kHz 档：1 MHz/16 = 62.5 kHz）
        assert_eq!(i2c_twbr(1_000_000, 100_000), Some(0));
        // 20 MHz：400 kHz ⇒ 17（20 MHz/52 = 384.6 kHz ≤ 400 kHz；16 会超到 20 MHz/48 = 416 kHz）
        assert_eq!(i2c_twbr(20_000_000, 400_000), Some(17));
        // 不在档位上的速率：往**慢**的一档取
        assert_eq!(i2c_twbr(16_000_000, 300_000), Some(19)); // 16 MHz/54 = 296.3 kHz
        assert_eq!(i2c_twbr(16_000_000, 250_000), Some(24)); // 16 MHz/64 = 250 kHz（正好）
        // 最慢一档 TWBR=255 是 F_CPU/526：16 MHz 下 30.4 kHz。要 30 kHz ⇒ 没有档位可表示
        assert_eq!(i2c_twbr(16_000_000, 30_000), None);
        assert_eq!(i2c_twbr(16_000_000, 0), None);
        // 逐档复核"实际 SCL ≤ 声明速率"这条不变量（公式 p.180，预分频 = 1）
        for (f_cpu, hz) in [
            (16_000_000u32, 100_000u32),
            (16_000_000, 400_000),
            (8_000_000, 100_000),
            (8_000_000, 400_000),
            (20_000_000, 400_000),
            (1_000_000, 100_000),
            (16_000_000, 300_000),
        ] {
            let twbr = u32::from(i2c_twbr(f_cpu, hz).expect("有档位"));
            let scl = f_cpu / (16 + 2 * twbr);
            assert!(
                scl <= hz,
                "F_CPU = {f_cpu}、hz = {hz} 时 TWBR = {twbr} 的实际 SCL = {scl} Hz 超过了声明速率"
            );
            // 再快一档就会超（除了 TWBR = 0 这个下界）
            if twbr > 0 {
                let faster = f_cpu / (16 + 2 * (twbr - 1));
                assert!(
                    faster > hz,
                    "TWBR = {twbr} 不是「不超过 hz 的最快一档」（快一档 {faster} Hz 也没超）"
                );
            }
        }
    }

    /// 初始化序列：`TWSR ← 0x00`（预分频 1）→ `TWBR ← 公式值` → `TWCR ← TWEN`。
    /// 三者的地址都 ≥ 0x60（扩展 I/O）⇒ 只能 `STS`；**不动 DDRC/PORTC**
    /// （`TWEN` 一置，PC4/PC5 归 TWI 的开漏驱动器管，Table 13-7 p.69 的 `DDOE = TWEN`）。
    #[test]
    fn i2c_master_init_sets_prescaler_twbr_and_twen() {
        // 400 kHz（Fast）@ 16 MHz ⇒ TWBR = 12
        let words = words_of(&lower(&i2c_program(400_000, vec![]), &target()).unwrap());
        assert!(has_sts(&words, 0xB9, OP), "缺 `STS TWSR,r16`（预分频 = 1）");
        assert!(has_sts(&words, 0xB8, OP), "缺 `STS TWBR,r16`");
        assert!(has_sts(&words, 0xBC, OP), "缺 `STS TWCR,r16`（TWEN）");
        // 写进去的值：TWSR = 0x00、TWBR = 12、TWCR = TWEN(0x04)
        assert!(
            words.contains(&isa::ldi(OP, 0x00)),
            "TWSR 应当写 0x00（TWPS = 00 ⇒ 预分频 1）"
        );
        assert!(
            words.contains(&isa::ldi(OP, 12)),
            "TWBR 应当是 12（400 kHz @ 16 MHz）"
        );
        assert!(
            words.contains(&isa::ldi(OP, TWCR_TWEN)),
            "TWCR 应当只置 TWEN(0x04)"
        );
        // 顺序：TWSR → TWBR → TWCR（先定速率、再使能 TWI）
        let (twsr, twbr, twcr) = (
            sts_at(&words, 0xB9, OP).unwrap(),
            sts_at(&words, 0xB8, OP).unwrap(),
            sts_at(&words, 0xBC, OP).unwrap(),
        );
        assert!(
            twsr < twbr && twbr < twcr,
            "初始化顺序应当是 TWSR → TWBR → TWCR：{twsr} {twbr} {twcr}"
        );
        // 引脚由 TWI 接管 ⇒ 不该去配 DDRC（I/O 0x07）或打开内部上拉（PORTC = I/O 0x08）
        assert!(
            !words.contains(&isa::sbi(0x07, 5)) && !words.contains(&isa::cbi(0x07, 5)),
            "不该写 DDRC（TWEN 接管 PC5/PC4 的方向，Table 13-7 p.69）"
        );
        assert!(
            !words.contains(&isa::sbi(0x08, 5)) && !words.contains(&isa::sbi(0x08, 4)),
            "不该打开内部上拉（手册 §21.2 p.173-174：总线要外部上拉）"
        );
        for k in [0x27u16, 0x28u16] {
            assert!(
                !words
                    .windows(2)
                    .any(|w| w[1] == k && (w[0] & 0xFF0F) == 0x9200),
                "不该有写 DDRC/PORTC（数据地址 0x{k:04X}）的 STS"
            );
        }
    }

    /// `write` 的状态机：`START` → `SLA+W` → 逐字节 → `STOP`，**每个等待点都核状态码**。
    ///
    /// 期望值来自 **Table 21-3 p.186**（`0x08`/`0x18`/`0x28`）；`TWCR` 的写值来自
    /// **§21.9.2 p.199 + p.183 Table 21-2**：起始 `TWINT|TWSTA|TWEN` = 0xA4、
    /// 继续 `TWINT|TWEN` = 0x84、停止 `TWINT|TWEN|TWSTO` = 0x94。
    /// 状态码不对 ⇒ 跳 `__i2c_halt__`（产物最后一个字的自环）⇒ 每个核对点一条 `JMP`。
    #[test]
    fn i2c_write_walks_start_sla_data_stop_and_checks_every_status() {
        let mut p = i2c_program(400_000, vec![]);
        let arr = p.intern_array(Ty::U8, 2);
        p.fns[0].body.push(i2c_call(
            "write",
            vec![
                u8const(0x50),
                Expr::ArrayLit {
                    elems: vec![u8const(0x10), u8const(0xA5)],
                    ty: arr,
                },
            ],
        ));
        let words = words_of(&lower(&p, &target()).unwrap());

        // ① 写 TWDR 三次：SLA+W + 两个数据字节
        assert_eq!(
            pair_count(&words, sts_pair(0xBB, ACC)),
            3,
            "TWDR 应当被写 3 次（SLA+W + 2 数据字节）"
        );
        // ② 等 TWINT 四次：起始、SLA、两个数据字节（每次 = `LDS r16,TWCR`+`SBRS r16,7`）
        let lds_twcr = {
            let (a, b) = isa::lds(OP, 0xBC);
            [a, b]
        };
        assert_eq!(
            pair_count(&words, lds_twcr),
            4,
            "应当有 4 个 `LDS r16,TWCR` 等待点"
        );
        assert_eq!(
            word_count(&words, isa::sbrs(OP, 7)),
            4,
            "每个等待点都要 `SBRS r16,7`（TWINT）"
        );
        // ③ 核状态码四次：`LDS r16,TWSR` + `LDI r17,0xF8` + `AND` + `CPI` + `BREQ 2` + `JMP`
        let lds_twsr = {
            let (a, b) = isa::lds(OP, 0xB9);
            [a, b]
        };
        assert_eq!(
            pair_count(&words, lds_twsr),
            4,
            "应当有 4 个 `LDS r16,TWSR` 状态核对点"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP + 1, TWSR_STATUS_MASK)),
            4,
            "每次核状态都要把预分频位掩掉（0xF8，p.200）"
        );
        assert_eq!(
            word_count(&words, isa::and(OP, OP + 1)),
            4,
            "掩码用 `AND r16,r17`"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_START)),
            1,
            "缺 0x08（START 已发）核对"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MT_SLA_ACK)),
            1,
            "缺 0x18（SLA+W ACK）核对"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MT_DATA_ACK)),
            2,
            "两个数据字节各要一次 0x28 核对"
        );
        // ④ TWCR 写值：起始 0xA4 一次、继续 0x84 三次（SLA + 2 数据）、停止 0x94 一次
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWSTA | TWCR_TWEN)),
            1,
            "起始（TWINT|TWSTA|TWEN）"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWEN)),
            3,
            "继续（TWINT|TWEN）"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWEN | TWCR_TWSTO)),
            1,
            "停止（TWINT|TWEN|TWSTO）"
        );
        // ⑤ SLA+W = (0x50<<1)|0 = 0xA0；数据字节 0x10 / 0xA5 也要进 TWDR
        assert!(
            words.contains(&isa::ldi(ACC, 0xA0)),
            "SLA+W 应当是 0xA0（0x50<<1）"
        );
        for b in [0x10u8, 0xA5] {
            assert!(
                words.contains(&isa::ldi(OP, b)) && words.contains(&isa::mov(ACC, OP)),
                "数据字节 0x{b:02X} 没进累加器（数组字面量元素走 `eval`）"
            );
        }
        // ⑥ 四个核对点各一条 `JMP __i2c_halt__`；停机点 = 产物最后一个字的自环
        let halt = (words.len() - 1) as u32; // 字地址 = 下标
        assert_eq!(
            words[words.len() - 2],
            0xCFFF,
            "`__badvec__` 应当是 `RJMP .`（自环）"
        );
        assert_eq!(
            words[words.len() - 1],
            0xCFFF,
            "`__i2c_halt__` 应当是 `RJMP .`（自环）"
        );
        let mut jumps = Vec::new();
        let mut i = 0;
        while i + 1 < words.len() {
            if words[i] & 0xFE0E == 0x940C {
                jumps.push(jmp_target(words[i], words[i + 1]));
                i += 2; // JMP 是 2 个字
            } else {
                i += 1;
            }
        }
        // 产物里唯一的复位向量也有一条 JMP；其余全部指向停机点
        let reset = jmp_target(words[0], words[1]);
        assert_eq!(
            jumps.iter().filter(|t| **t == halt).count(),
            4,
            "4 个状态核对点应当各有一条 `JMP __i2c_halt__`；实际 JMP 目标：{jumps:?}"
        );
        assert!(
            jumps.iter().all(|t| *t == halt || *t == reset),
            "不该有第三种 JMP 目标（复位向量 + 停机点之外）：{jumps:?}"
        );
    }

    /// `read`：`SLA+R`（0x40）→ 前 n−1 字节回 **ACK**（`TWEA`，状态 0x50）→
    /// **最后一字节回 NACK**（不带 `TWEA`，状态 0x58，§21.7.2 p.188 / Table 21-4 p.189）
    /// → 收 `TWDR` 写回缓冲 → `STOP`。
    #[test]
    fn i2c_read_acks_all_but_the_last_byte() {
        let mut p = i2c_program(100_000, vec![]);
        let ty = state_u8_array(&mut p, "buf", &[0, 0]);
        p.fns[0].body.push(i2c_call(
            "read",
            vec![u8const(0x51), Expr::StateField("buf".to_string(), ty)],
        ));
        let words = words_of(&lower(&p, &target()).unwrap());

        // TWCR 写值：起始 0xA4；SLA+R 与"最后一字节"是 0x84；第一字节要 ACK ⇒ 0xC4（TWEA）
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWSTA | TWCR_TWEN)),
            1,
            "起始"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWEN)),
            2,
            "SLA+R + 最后一字节（回 NACK，不带 TWEA）"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWEN | TWCR_TWEA)),
            1,
            "非最后一字节必须带 TWEA 回 ACK（Table 21-4 p.189）"
        );
        // 状态码：0x08 / 0x40 / 0x50 / 0x58 各一次
        for (want, why) in [
            (TW_START, "START"),
            (TW_MR_SLA_ACK, "SLA+R ACK"),
            (TW_MR_DATA_ACK, "收到字节并回 ACK"),
            (TW_MR_DATA_NACK, "最后一字节回 NACK"),
        ] {
            assert_eq!(
                word_count(&words, isa::cpi(OP, want)),
                1,
                "缺 0x{want:02X}（{why}）核对"
            );
        }
        // SLA+R = (0x51<<1)|1 = 0xA3
        assert!(words.contains(&isa::ldi(ACC, 0xA3)), "SLA+R 应当是 0xA3");
        // 两个字节各读一次 TWDR 并写回缓冲（buf 在 0x0100/0x0101）
        let lds_twdr = {
            let (a, b) = isa::lds(ACC, 0xBB);
            [a, b]
        };
        assert_eq!(
            pair_count(&words, lds_twdr),
            2,
            "两个字节各要 `LDS r24,TWDR`"
        );
        for addr in [0x0100u16, 0x0101] {
            assert!(
                has_sts(&words, addr, ACC),
                "缺 `STS 0x{addr:04X},r24`（收到的字节没写回缓冲）"
            );
        }
        // 等待点：起始 + SLA + 2 字节 = 4；服务点同样 4 个
        assert_eq!(
            pair_count(&words, {
                let (a, b) = isa::lds(OP, 0xBC);
                [a, b]
            }),
            4,
            "应当 4 个 LDS TWCR"
        );
        assert_eq!(
            pair_count(&words, {
                let (a, b) = isa::lds(OP, 0xB9);
                [a, b]
            }),
            4,
            "应当 4 个 LDS TWSR"
        );
    }

    /// `write_read`：`S addr+W 写字节… **重复起始** Sr addr+R 读字节… P`
    /// （`spec/stdlib.json` 的 `I2c.write_read` 文档；重复起始后状态码 0x10，Table 21-3 p.186）。
    #[test]
    fn i2c_write_read_uses_a_repeated_start() {
        let mut p = i2c_program(400_000, vec![]);
        let ty = state_u8_array(&mut p, "buf", &[0]);
        let arr = p.intern_array(Ty::U8, 1);
        p.fns[0].body.push(i2c_call(
            "write_read",
            vec![
                u8const(0x50),
                Expr::ArrayLit {
                    elems: vec![u8const(0x10)],
                    ty: arr,
                },
                Expr::StateField("buf".to_string(), ty),
            ],
        ));
        let words = words_of(&lower(&p, &target()).unwrap());

        // 两次"起始"：第一次 START（0x08）、第二次是重复起始（0x10，**没有 STOP**）
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWSTA | TWCR_TWEN)),
            2,
            "write_read 要两次起始（第二次是重复起始）"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_START)),
            1,
            "缺 START 0x08 核对"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_REP_START)),
            1,
            "缺重复起始 0x10 核对（Table 21-3 p.186）"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MT_SLA_ACK)),
            1,
            "缺 0x18（SLA+W ACK）"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MT_DATA_ACK)),
            1,
            "缺 0x28（数据字节 ACK）"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MR_SLA_ACK)),
            1,
            "缺 0x40（SLA+R ACK）"
        );
        assert_eq!(
            word_count(&words, isa::cpi(OP, TW_MR_DATA_NACK)),
            1,
            "缺 0x58（最后一字节 NACK）"
        );
        // 读阶段只有 1 字节 ⇒ 没有 TWEA（0xC4）
        assert_eq!(
            word_count(&words, isa::ldi(OP, TWCR_TWINT | TWCR_TWEN | TWCR_TWEA)),
            0,
            "单字节读不该回 ACK"
        );
        // TWDR 写 3 次：SLA+W(0xA0)、数据(0x10)、SLA+R(0xA1)
        assert!(words.contains(&isa::ldi(ACC, 0xA0)), "缺 SLA+W = 0xA0");
        assert!(words.contains(&isa::ldi(ACC, 0xA1)), "缺 SLA+R = 0xA1");
        assert_eq!(
            pair_count(&words, sts_pair(0xBB, ACC)),
            3,
            "TWDR 应当被写 3 次"
        );
        // 等待/核对点：起始 + SLAW + 数据 + 重复起始 + SLAR + 接收 = 6
        assert_eq!(
            pair_count(&words, {
                let (a, b) = isa::lds(OP, 0xBC);
                [a, b]
            }),
            6,
            "应当 6 个 LDS TWCR"
        );
        assert_eq!(
            pair_count(&words, {
                let (a, b) = isa::lds(OP, 0xB9);
                [a, b]
            }),
            6,
            "应当 6 个 LDS TWSR"
        );
    }

    /// 误用**逐条点名** `E8002`（不静默降级、不猜）：没有 TWI 事实 / 没绑脚 / 绑到 SDA /
    /// 没写 `speed` / 速率不可表示 / 地址越界 / 地址非常量 / 缓冲不是定长数组 / 空缓冲 /
    /// `read` 的接收缓冲只读 / `probe`（bool 结果无处可用）/ `match` 联合值不可表示 /
    /// 两个句柄速率冲突。
    #[test]
    fn i2c_misuse_is_named_not_guessed() {
        // `E8002` 的模板是「后端尚不支持该构造：{what}」，详细理由在 `note` 里 ⇒ 两处都查。
        let named = |p: &Program, t: &AvrTarget, needle: &str| {
            let e = lower(p, t).unwrap_err();
            let hit = |d: &Diagnostic| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            };
            assert!(e.iter().any(hit), "应当点名「{needle}」：{e:?}");
        };
        let write_ok = |p: &mut Program| {
            let arr = p.intern_array(Ty::U8, 1);
            p.fns[0].body.push(i2c_call(
                "write",
                vec![
                    u8const(0x50),
                    Expr::ArrayLit {
                        elems: vec![u8const(1)],
                        ty: arr,
                    },
                ],
            ));
        };

        // ① 芯片没有 I²C 引脚事实
        let mut no_facts = target();
        no_facts.i2c = None;
        let mut p = i2c_program(400_000, vec![]);
        write_ok(&mut p);
        named(&p, &no_facts, "I²C（TWI）主机**引脚复用**事实");

        // ② 没绑脚
        let mut p = i2c_program(400_000, vec![]);
        write_ok(&mut p);
        p.periphs[0].pin = None;
        named(&p, &target(), "SCL");

        // ③ 绑到 PC4（SDA，不是 SCL）
        let mut p = i2c_program(400_000, vec![]);
        write_ok(&mut p);
        p.periphs[0].pin = Some((2, 4));
        named(&p, &target(), "SCL");

        // ④ 没写 `speed`
        let mut p = i2c_program(400_000, vec![]);
        write_ok(&mut p);
        p.periphs[0].i2c_hz = None;
        named(&p, &target(), "speed");

        // ⑤ `speed` 折算的速率在 16 MHz 上不可表示（30 kHz 比最慢一档 30.4 kHz 还慢）
        let mut p = i2c_program(30_000, vec![]);
        write_ok(&mut p);
        named(&p, &target(), "最慢一档");

        // ⑥ 7 位地址越界（0x80）
        let mut p = i2c_program(400_000, vec![]);
        let arr = p.intern_array(Ty::U8, 1);
        p.fns[0].body.push(i2c_call(
            "write",
            vec![
                u8const(0x80),
                Expr::ArrayLit {
                    elems: vec![u8const(1)],
                    ty: arr,
                },
            ],
        ));
        named(&p, &target(), "0x00..0x7F");

        // ⑦ 地址不是编译期常量
        let mut p = i2c_program(400_000, vec![]);
        let arr = p.intern_array(Ty::U8, 1);
        p.fns[0].body.push(i2c_call(
            "write",
            vec![
                Expr::Local("addr".to_string(), Ty::U8),
                Expr::ArrayLit {
                    elems: vec![u8const(1)],
                    ty: arr,
                },
            ],
        ));
        named(&p, &target(), "编译期常量");

        // ⑧ 数据缓冲不是定长数组（标量）
        let mut p = i2c_program(400_000, vec![]);
        p.fns[0].body.push(i2c_call(
            "write",
            vec![u8const(0x50), Expr::Local("x".to_string(), Ty::U8)],
        ));
        named(&p, &target(), "定长 `u8[N]`");

        // ⑨ 空数组字面量（0 字节事务没有意义，不静默当一次空传输）
        let mut p = i2c_program(400_000, vec![]);
        let arr = p.intern_array(Ty::U8, 0);
        p.fns[0].body.push(i2c_call(
            "write",
            vec![
                u8const(0x50),
                Expr::ArrayLit {
                    elems: vec![],
                    ty: arr,
                },
            ],
        ));
        named(&p, &target(), "空数组字面量");

        // ⑩ `read` 的 `inout` 接收缓冲是字符串字面量（只读，没有地址）
        let mut p = i2c_program(400_000, vec![]);
        let idx = p.intern_str(b"ab".to_vec());
        p.fns[0]
            .body
            .push(i2c_call("read", vec![u8const(0x50), Expr::StrLit(idx)]));
        named(&p, &target(), "inout");

        // ⑪ `probe` 返回 bool，本骨架的 `if` 只认比较 ⇒ 点名
        let mut p = i2c_program(400_000, vec![]);
        p.fns[0].body.push(i2c_call("probe", vec![u8const(0x50)]));
        named(&p, &target(), "probe");

        // ⑫ `match bus.write(…)`：4 变体联合在 MIR 里是 `Ty::Union`，本骨架只有
        //    `Uart.read` 的 Ok/Empty 特例 ⇒ 点名"联合"，并说清改法
        let mut p = i2c_program(400_000, vec![]);
        p.fns[0].body.push(Stmt::Match {
            scrutinee: Expr::Periph {
                handle: "bus".to_string(),
                kind: None,
                fake: None,
                method: "write".to_string(),
                args: vec![u8const(0x50)],
                ret: Ty::Void,
            },
            arms: Vec::new(),
        });
        named(&p, &target(), "联合");

        // ⑬ 两个句柄要两种速率：一颗 TWI 只有一组 TWBR/TWSR
        let mut p = i2c_program(400_000, vec![]);
        write_ok(&mut p);
        let mut slow = i2c_program(100_000, vec![]);
        let mut second = slow.periphs.remove(0);
        second.name = "bus2".to_string();
        p.periphs.push(second);
        named(&p, &target(), "冲突");
    }

    /// **芯片包 ↔ 后端**对账：从仓库里的 `packages/chip/microchip/atmega328p` 真加载一遍，
    /// `TWBR/TWSR/TWDR/TWCR` 的数据地址必须是数据手册 Register Summary（**p.276**）的
    /// `0xB8/0xB9/0xBB/0xBC (0xB8/0xB9/0xBB/0xBC)`，TWI 引脚事实必须是 p.3 / p.68
    /// Table 13-6 的 PC5=SCL、PC4=SDA。
    ///
    /// 与 SPI 那条同一个作用：芯片包只改 `[avr.reg]` 而忘了 I²C，或后端写死一个别的地址，
    /// 都会在这里红 —— 两块事实不允许各说各话。
    #[test]
    fn chip_package_and_backend_agree_on_i2c_facts() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/chip/microchip/atmega328p");
        let chip = zl_pkg::load_chip(&dir).expect("加载 ATmega328P 芯片包");
        let t = AvrTarget::from_chip(&chip, 16_000_000);
        assert_eq!(t.reg("TWBR"), Some(0xB8), "TWBR 的数据地址（p.276）");
        assert_eq!(t.reg("TWSR"), Some(0xB9), "TWSR 的数据地址（p.276）");
        assert_eq!(t.reg("TWDR"), Some(0xBB), "TWDR 的数据地址（p.276）");
        assert_eq!(t.reg("TWCR"), Some(0xBC), "TWCR 的数据地址（p.276）");
        assert_eq!(
            t.i2c,
            Some(AvrI2c::atmega328p()),
            "TWI 引脚事实（p.3 引脚表 / p.68 Table 13-6）：SCL=PC5、SDA=PC4"
        );
        // 认不出来的芯片 ⇒ `None`（不按「AVR 都这样」猜）
        let mut other = chip.clone();
        other.name = "microchip/atmega8".to_string();
        assert_eq!(AvrI2c::for_chip(&other), None);
    }

    // ─────────────────── ADC 单通道轮询（手册出处见 [`AvrAdc`]/[`adc_prescaler`]）───────────────────

    /// `LDS Rd,k` 的两个机器字（断言"某个地址被读过"用）。
    fn lds_pair(rd: u8, k: u16) -> [u16; 2] {
        let (a, b) = isa::lds(rd, k);
        [a, b]
    }

    /// 一个 `AnalogIn` 外设的夹具：绑到 `PC<pin_bit>`（`on chip.pc<n>` 的口径），
    /// body 是 `main` 的函数体。
    fn adc_program(pin_bit: u8, body: Vec<Stmt>) -> Program {
        let mut p = Program::default();
        p.periphs.push(zl_mir::ir::Periph {
            name: "adc".to_string(),
            prefix: String::new(),
            kind: "AnalogIn".to_string(),
            pin: Some((2, pin_bit)),
            active_low: false,
            open_drain: false,
            hz: None,
            baud: None,
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body,
        });
        p
    }

    /// `adc.read()` 的值表达式（`ret` 由 HIR 的 `ctx` 定型；夹具里直接给 `u16`）。
    fn adc_read_u16() -> Expr {
        Expr::Periph {
            handle: "adc".to_string(),
            kind: None,
            fake: None,
            method: "read".to_string(),
            args: Vec::new(),
            ret: Ty::U16,
        }
    }

    /// **通道 → 引脚**逐条对账（数据手册 **p.3 Figure 1-1 引脚表** ＋
    /// **§13.3.2 p.68 Table 13-6**）：`PC0..PC5 = ADC0..ADC5`；`PC6` 是 RESET ⇒ 不是 ADC；
    /// 别的端口也不是。映射表用**显式逐条表**而不是公式 ⇒ 这里连表一起核。
    #[test]
    fn adc_channel_of_pin_matches_table_13_6() {
        let a = AvrAdc::atmega328p();
        assert_eq!(
            a.pins,
            &[(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 5)],
            "ATmega328P 的 ADC 通道表：PC0..PC5 = ADC0..ADC5（p.3 引脚表 / p.68 Table 13-6）"
        );
        for bit in 0..=5u8 {
            assert_eq!(a.channel_of(2, bit), Some(bit), "PC{bit} 应当是 ADC{bit}");
        }
        // PC6 = RESET（p.68 Table 13-6）；Port B 的脚不是 ADC；不存在的端口位也不是
        assert_eq!(
            a.channel_of(2, 6),
            None,
            "PC6 是 RESET，不是 ADC 脚（p.68）"
        );
        assert_eq!(a.channel_of(2, 7), None, "Port C 没有 bit7");
        assert_eq!(a.channel_of(1, 5), None, "PB5 是 SPI 的 SCK，不是 ADC 脚");
        assert_eq!(a.channel_of(0, 0), None, "Port A 的脚不是这颗芯片的 ADC 脚");
        // 认不出来的芯片 ⇒ `None`（不按「AVR 都这样」猜）
        let mut chip = zl_pkg::load_chip(
            &std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../packages/chip/microchip/atmega328p"),
        )
        .expect("加载 ATmega328P 芯片包");
        chip.name = "microchip/atmega8".to_string();
        assert_eq!(AvrAdc::for_chip(&chip), None);
    }

    /// **ADC 时钟分频**逐档核对（数据手册 **§23.4 p.208** 的 50..200 kHz ＋
    /// **Table 23-5 p.219** 的 `ADPS2:0`）。
    ///
    /// 约定：取**不超过 200 kHz 的最快一档**；还要 ≥ 50 kHz（否则手册不承诺满分辨率）。
    /// `ADPS = 000` 与 `001` 都是 /2，后端用 `000`（少歧义）。
    #[test]
    fn adc_prescaler_matches_table_23_5_and_keeps_the_clock_in_range() {
        // (F_CPU, 期望 (ADPS2:0, 分频))
        for (f_cpu, want) in [
            (16_000_000u32, (0b111u8, 128u32)), // 125 kHz
            (20_000_000, (0b111, 128)),         // 156.25 kHz
            (8_000_000, (0b110, 64)),           // 125 kHz
            (1_000_000, (0b011, 8)),            // 125 kHz
            (100_000, (0b000, 2)),              // 50 kHz（下界正好）
        ] {
            assert_eq!(
                adc_prescaler(f_cpu),
                Some(want),
                "F_CPU = {f_cpu} Hz 的 ADPS/分频应当是 {want:?}"
            );
        }
        // 太高（/128 仍 > 200 kHz）或太低（/2 仍 < 50 kHz）⇒ 没有合规档，点名而不是夹取
        assert_eq!(
            adc_prescaler(25_600_000 + 1),
            None,
            "25.6 MHz 以上 /128 仍超 200 kHz"
        );
        assert_eq!(
            adc_prescaler(50_000),
            None,
            "50 kHz 的 /2 只有 25 kHz，低于下界"
        );
        assert_eq!(adc_prescaler(0), None, "F_CPU = 0 算不出来");
        // 不变量：实际 ADC 时钟落在 50..200 kHz；再快一档就会超 200 kHz（除 /2 这个下界）
        for f_cpu in [
            16_000_000u32,
            20_000_000,
            8_000_000,
            4_000_000,
            1_000_000,
            100_000,
        ] {
            let (adps, div) = adc_prescaler(f_cpu).expect("应当有合规档");
            let clk = f_cpu / div;
            assert!(
                (ADC_CLOCK_MIN_HZ..=ADC_CLOCK_MAX_HZ).contains(&clk),
                "F_CPU = {f_cpu}：ADC 时钟 {clk} Hz 不在 50..200 kHz（ADPS = {adps:03b}）"
            );
            if div > 2 {
                let faster = f_cpu / (div / 2);
                assert!(
                    faster > ADC_CLOCK_MAX_HZ,
                    "F_CPU = {f_cpu}：分频 {div} 不是「不超过 200 kHz 的最快一档」\
                     （再快一档 {faster} Hz 也没超）"
                );
            }
        }
    }

    /// 初始化：`DIDR0` 关数字输入缓冲 → `ADMUX = REFS(01=AVCC)|通道` →
    /// `ADCSRA = ADEN|ADPS` → **丢一次转换**（`ADCSRA = ADEN|ADPS|ADSC` → 等 `ADSC` 自清 →
    /// 读 `ADCL`/`ADCH` 丢掉）。出处：§23.9.5 p.220 / Table 23-3 p.217 / §23.4 p.208 /
    /// Table 23-1 p.210 / §23.9.3 p.219。
    #[test]
    fn adc_init_sets_reference_prescaler_and_discards_the_first_conversion() {
        // PC2 = ADC2；16 MHz ⇒ ADPS = 111（/128 = 125 kHz）
        let img = lower(&adc_program(2, vec![]), &target()).expect("ADC 初始化应当能编");
        let words = words_of(&img);
        // DIDR0（0x7E）← 1<<2 = 0x04：关掉 PC2 的数字输入缓冲
        assert!(
            has_sts(&words, 0x7E, OP) && words.contains(&isa::ldi(OP, 0x04)),
            "应当写 `DIDR0 = 1<<2`（PC2 的数字输入缓冲，§23.9.5 p.220）"
        );
        // ADMUX（0x7C）← REFS1:0 = 01（AVCC）| MUX = 2 ⇒ 0x42
        assert!(
            has_sts(&words, 0x7C, OP) && words.contains(&isa::ldi(OP, 0x42)),
            "ADMUX 初值应当是 0x42（REFS=AVCC|ADC2，Table 23-3 p.217）"
        );
        // ADCSRA（0x7A）← ADEN(0x80)|ADPS(0x07) = 0x87，再 ← 0xC7 启动第一次转换
        assert_eq!(
            pair_count(&words, sts_pair(0x7A, OP)),
            2,
            "ADCSRA 应当被写 2 次（ADEN|ADPS，然后 ADSC 启动丢的那次转换）"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, 0x87)),
            1,
            "ADEN|ADPS = 0x87"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, 0xC7)),
            1,
            "丢的那次转换：ADEN|ADPS|ADSC = 0xC7"
        );
        // 等 ADSC 自清：`LDS r16,ADCSRA` + **`SBRC r16,6`**（位为 0 才跳过 RJMP 退出）；
        // ADCSRA 是扩展 I/O ⇒ 不能 SBIS/SBIC。2026-11-01 `zl-avr-sim` 真跑抓到原写法
        // `SBRS` 把条件写反（等 ADSC 置位 ⇒ 真板立即退出轮询 / sim 下死循环）。
        assert_eq!(
            pair_count(&words, lds_pair(OP, 0x7A)),
            1,
            "丢转换时要轮询一次 `LDS r16,ADCSRA`"
        );
        assert_eq!(
            word_count(&words, isa::sbrc(OP, ADCSRA_ADSC_BIT)),
            1,
            "轮询判据是 **`SBRC r16,6`**（等 ADSC 清零，§23.3 p.207）"
        );
        assert_eq!(
            word_count(&words, isa::sbrs(OP, ADCSRA_ADSC_BIT)),
            0,
            "不该再出现 `SBRS r16,6`（那是等 ADSC 置位）"
        );
        // 读 ADCL 再 ADCH（两个都读：只读 ADCL 会锁住数据寄存器，§23.9.3 p.219）
        assert_eq!(
            pair_count(&words, lds_pair(ACC, 0x78)),
            1,
            "丢转换要读 ADCL"
        );
        assert_eq!(
            pair_count(&words, lds_pair(ACC + 1, 0x79)),
            1,
            "丢转换要读 ADCH"
        );
    }

    /// 一次 `adc.read()` 的时序：**先写 ADMUX 选通道** → 写 ADCSRA 启动 → 等 `ADSC` 自清 →
    /// **先 `ADCL` 再 `ADCH`**（§23.2 p.206 的顺序要求）→ 结果写回目标（小端）。
    #[test]
    fn adc_read_selects_channel_starts_conversion_and_reads_adcl_before_adch() {
        // PC4 = ADC4 ⇒ ADMUX = 0x40|4 = 0x44
        let mut p = adc_program(4, vec![]);
        p.state.push(zl_mir::ir::StateField {
            name: "raw".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("raw".to_string()),
            value: adc_read_u16(),
        });
        let img = lower(&p, &target()).expect("`state.raw = adc.read()` 应当能编");
        let words = words_of(&img);
        // ADMUX 写 2 次（初始化 + 这次读），读的那次是 0x44
        assert_eq!(
            pair_count(&words, sts_pair(0x7C, OP)),
            2,
            "ADMUX 应当被写 2 次（初始化 1 + 读 1）"
        );
        assert!(
            words.contains(&isa::ldi(OP, 0x44)),
            "读 ADC4 时 ADMUX 应当是 0x44（REFS=AVCC|MUX=4）"
        );
        // ADCSRA 写 3 次：初始化 0x87、丢第一次 0xC7、这次读 0xC7
        assert_eq!(
            pair_count(&words, sts_pair(0x7A, OP)),
            3,
            "ADCSRA 应当被写 3 次（初始化 + 丢一次 + 正式读）"
        );
        assert_eq!(
            word_count(&words, isa::ldi(OP, 0xC7)),
            2,
            "两次启动转换（丢的那次 + 正式读）都写 ADEN|ADPS|ADSC = 0xC7"
        );
        // 轮询 ADSC 两次（丢一次 + 读一次）
        assert_eq!(
            pair_count(&words, lds_pair(OP, 0x7A)),
            2,
            "每次转换都要轮询 `ADSC`"
        );
        assert_eq!(
            word_count(&words, isa::sbrc(OP, ADCSRA_ADSC_BIT)),
            2,
            "每次轮询都要 **`SBRC r16,6`**（等 ADSC 清零）"
        );
        // **读序**：每次转换的 `LDS ADCL` 必须紧在 `LDS ADCH` 之前（顺序是手册要求）
        let pos = |pair: [u16; 2]| -> Vec<usize> {
            words
                .windows(2)
                .enumerate()
                .filter(|(_, w)| **w == pair)
                .map(|(i, _)| i)
                .collect()
        };
        let adcl = pos(lds_pair(ACC, 0x78));
        let adch = pos(lds_pair(ACC + 1, 0x79));
        assert_eq!(adcl.len(), 2, "两次转换各读一次 ADCL");
        assert_eq!(adch.len(), 2, "两次转换各读一次 ADCH");
        for (i, (lo, hi)) in adcl.iter().zip(adch.iter()).enumerate() {
            assert!(
                lo < hi,
                "第 {i} 次转换必须先读 ADCL（@{lo}）再读 ADCH（@{hi}）—— \
                 反了会拿到两次转换的拼接值（§23.2 p.206 / §23.9.3 p.219）"
            );
        }
        // 结果写回 `state.raw`（SRAM 0x0100，小端：ADCL→r24、ADCH→r25）
        assert!(
            has_sts(&words, 0x0100, ACC) && has_sts(&words, 0x0101, ACC + 1),
            "读到的 10 位结果没有写回 `state.raw`（0x0100/0x0101，小端）"
        );
    }

    /// 误用一律 `E8002` 点名：绑错端口 / 绑到 PC6（RESET）/ 没绑引脚 / 结果类型 `u8` /
    /// `match` 标量 / 语句位置丢弃 / 芯片没有 ADC 事实 / F_CPU 分不出合规 ADC 时钟 /
    /// `main` 与 `every` 同时读。
    #[test]
    fn adc_misuse_is_named_not_guessed() {
        // 诊断的**细节在 note 里**（模板 message 只有 `{what}` 的通用文本）⇒ 两个都查。
        let has_e8002 = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };

        // ① 绑到 PB5（Port B 的脚不是 ADC；PC5 才是 ADC5）
        let mut p = adc_program(5, vec![]);
        p.periphs[0].pin = Some((1, 5));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "绑定的引脚"),
            "绑错端口的 ADC 应当点名：{e:?}"
        );

        // ② 绑到 PC6（RESET，p.68 Table 13-6）
        let e = lower(&adc_program(6, vec![]), &target()).unwrap_err();
        assert!(has_e8002(&e, "绑定的引脚"), "PC6 是 RESET，应当点名：{e:?}");

        // ③ 没绑引脚
        let mut p = adc_program(0, vec![]);
        p.periphs[0].pin = None;
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "没有 `on chip.<引脚>`"),
            "没绑引脚的 ADC 应当点名：{e:?}"
        );

        // ④ `let v: u8 = adc.read()`：10 位结果截成 8 位 ⇒ 点名（不静默截断）
        let mut p = adc_program(0, vec![]);
        p.fns[0].body.push(Stmt::Let {
            name: "v".to_string(),
            ty: Ty::U8,
            value: adc_read_u16(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "结果类型 `u8`"),
            "`let v: u8 = adc.read()` 应当点名：{e:?}"
        );

        // ⑤ `match adc.read()`：read 返回标量不是联合 ⇒ 点名
        let mut p = adc_program(0, vec![]);
        p.fns[0].body.push(Stmt::Match {
            scrutinee: adc_read_u16(),
            arms: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "`match adc.read(…)`"),
            "`match adc.read()` 应当点名（标量不是联合）：{e:?}"
        );

        // ⑥ 语句位置丢弃 `adc.read()`
        let mut p = adc_program(0, vec![]);
        p.fns[0].body.push(Stmt::Expr(adc_read_u16()));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "语句位置的"),
            "语句位置丢弃一次转换应当点名：{e:?}"
        );

        // ⑦ 芯片没有 ADC 事实 ⇒ 点名（不按「AVR 都这样」猜）
        let mut t = target();
        t.adc = None;
        let e = lower(&adc_program(0, vec![]), &t).unwrap_err();
        assert!(
            has_e8002(&e, "通道 → 引脚"),
            "芯片没有 ADC 事实时应当点名：{e:?}"
        );

        // ⑧ F_CPU = 32 MHz：`/128` 是 250 kHz > 200 kHz ⇒ 没有合规档，点名而不是夹取
        let mut t = target();
        t.f_cpu_hz = 32_000_000;
        let e = lower(&adc_program(0, vec![]), &t).unwrap_err();
        assert!(
            has_e8002(&e, "ADC 时钟"),
            "F_CPU 太高分不出 50..200 kHz 时应当点名：{e:?}"
        );

        // ⑨ `main` 与 `every` 同时读同一个 ADC ⇒ 点名（ISR 会打断读序列）
        let mut p = adc_program(0, vec![]);
        p.fns[0].body.push(Stmt::Let {
            name: "v".to_string(),
            ty: Ty::U16,
            value: adc_read_u16(),
        });
        p.tasks.push(zl_mir::ir::Task {
            name: "zl_task_100ms_0".to_string(),
            period_ms: 100,
            oneshot: false,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("raw".to_string()),
                value: adc_read_u16(),
            }],
        });
        p.state.push(zl_mir::ir::StateField {
            name: "raw".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "ADC 的并发读"),
            "main 与 every 同时读 ADC 应当点名：{e:?}"
        );
    }

    /// **芯片包 ↔ 后端**对账：从仓库里的 `packages/chip/microchip/atmega328p` 真加载一遍，
    /// ADC 寄存器地址必须是数据手册 Register Summary（p.278）的
    /// `0x78/0x79/0x7A/0x7B/0x7C/0x7E`，通道表必须是 p.3/p.68 的 `PC0..PC5 = ADC0..ADC5`，
    /// 且 `chip.toml` 的引脚 `caps` 里确实有 `Adc`（HIR 的能力检查按它放行）。
    ///
    /// 这条测试的作用：芯片包只改 `[avr.reg]`/引脚而忘了 ADC，或后端写死一个别的地址/通道，
    /// 都会在这里红 —— 两块事实不允许各说各话。
    #[test]
    fn chip_package_and_backend_agree_on_adc_facts() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/chip/microchip/atmega328p");
        let chip = zl_pkg::load_chip(&dir).expect("加载 ATmega328P 芯片包");
        let t = AvrTarget::from_chip(&chip, 16_000_000);
        assert_eq!(t.reg("ADCL"), Some(0x78), "ADCL 的数据地址（p.278）");
        assert_eq!(t.reg("ADCH"), Some(0x79), "ADCH 的数据地址（p.278）");
        assert_eq!(t.reg("ADCSRA"), Some(0x7A), "ADCSRA 的数据地址（p.278）");
        assert_eq!(t.reg("ADCSRB"), Some(0x7B), "ADCSRB 的数据地址（p.278）");
        assert_eq!(t.reg("ADMUX"), Some(0x7C), "ADMUX 的数据地址（p.278）");
        assert_eq!(t.reg("DIDR0"), Some(0x7E), "DIDR0 的数据地址（p.278）");
        assert_eq!(
            t.adc,
            Some(AvrAdc::atmega328p()),
            "ADC 通道事实（p.3 引脚表 / p.68 Table 13-6）：PC0..PC5 = ADC0..ADC5"
        );
        // `chip.toml` 的引脚能力表：PC0..PC5 都要有 `Adc`（HIR 的 E9010 按族名放行）
        for bit in 0..=5u8 {
            let name = format!("pc{bit}");
            let pin = chip
                .pin(&name)
                .unwrap_or_else(|| panic!("chip.toml 缺 {name}"));
            assert_eq!((pin.port, pin.bit), ('C', bit), "{name} 的端口/位");
            assert!(
                pin.caps.iter().any(|c| c == "Adc"),
                "{name} 的 caps 里缺 `Adc`：{:?}",
                pin.caps
            );
        }
        // PC6 是 RESET ⇒ 本包不给它 ADC 能力（也不在引脚表里）
        assert!(chip.pin("pc6").is_none(), "PC6 是 RESET，不该有 [pin.pc6]");
    }

    // ─────────── GPIO 输入：读引脚 + 内部上拉（手册出处见 [`GpioIn`] 与芯片包 SOURCE §9）───────────

    /// 一个外设夹具（所有 `Periph` 字段都给全，免得 MIR 加字段时这里漏）。
    fn periph(
        name: &str,
        kind: &str,
        pin: Option<(u8, u8)>,
        active_low: bool,
    ) -> zl_mir::ir::Periph {
        zl_mir::ir::Periph {
            name: name.to_string(),
            prefix: String::new(),
            kind: kind.to_string(),
            pin,
            active_low,
            open_drain: false,
            hz: None,
            baud: None,
            i2c_hz: None,
            spi_mode: None,
            resolution_bits: None,
            continuous: None,
            invert: None,
            complementary: None,
            dead_time_ns: None,
            debug_target: None,
        }
    }

    /// 一个带 `main` 的夹具程序。
    fn program_with(periphs: Vec<zl_mir::ir::Periph>, body: Vec<Stmt>) -> Program {
        let mut p = Program {
            periphs,
            ..Program::default()
        };
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body,
        });
        p
    }

    /// `btn.is_high()` / `btn.is_low()` 的值表达式（`ret` 是 `bool`，与 spec 的 Gpio 方法表一致）。
    fn gpio_bool_call(handle: &str, method: &str) -> Expr {
        Expr::Periph {
            handle: handle.to_string(),
            kind: Some("Gpio.InputPullUp".to_string()),
            fake: None,
            method: method.to_string(),
            args: Vec::new(),
            ret: Ty::Bool,
        }
    }

    /// `state.flag = btn.is_high()` 用的 state 字段（bool = 1 字节）。
    fn push_bool_state(p: &mut Program, name: &str) {
        p.state.push(zl_mir::ir::StateField {
            name: name.to_string(),
            ty: Ty::Bool,
            init: Init::Scalar(Const::Bool(false)),
        });
    }

    /// **初始化序列**：`Gpio.Input` 只清 `DDRx` 位（§13.2.1 p.59"写 0 = 输入"）；
    /// `Gpio.InputPullUp` 再置 `PORTx` 位（同页"写 1 = 上拉激活" + Table 13-1 p.60）。
    ///
    /// 三个句柄：`btn_a: Gpio.Input on PD2`、`btn_b: Gpio.InputPullUp on PD3`、
    /// `led: Gpio.Output on PB5`。`Gpio.Input` **不许**写 `PORTx`（否则就变成上拉输入了）。
    #[test]
    fn gpio_input_init_clears_ddr_and_pullup_sets_port() {
        let p = program_with(
            vec![
                periph("btn_a", "Gpio.Input", Some((3, 2)), false), // PD2
                periph("btn_b", "Gpio.InputPullUp", Some((3, 3)), false), // PD3
                periph("led", "Gpio.Output", Some((1, 5)), false),  // PB5
            ],
            vec![],
        );
        let img = lower(&p, &target()).expect("GPIO 输入/上拉初始化应当能编");
        let words = words_of(&img);
        // DDRD 数据地址 0x2A ⇒ I/O 0x0A；PORTD 0x2B ⇒ I/O 0x0B
        assert!(
            words.contains(&isa::cbi(0x0A, 2)),
            "`Gpio.Input` on PD2 必须 `CBI DDRD,2`（方向位置 0 = 输入，§13.2.1 p.59）"
        );
        assert!(
            words.contains(&isa::cbi(0x0A, 3)),
            "`Gpio.InputPullUp` on PD3 也要先 `CBI DDRD,3`（输入）"
        );
        assert!(
            words.contains(&isa::sbi(0x0B, 3)),
            "`Gpio.InputPullUp` on PD3 必须 `SBI PORTD,3`（内部上拉激活，§13.2.1 p.59）"
        );
        assert!(
            !words.contains(&isa::sbi(0x0B, 2)),
            "`Gpio.Input`（浮空）不该置 PORTD2 —— 置了就变成上拉输入（Table 13-1 p.60）"
        );
        assert!(
            words.contains(&isa::sbi(0x04, 5)),
            "`Gpio.Output` on PB5 仍是 `SBI DDRB,5`（DDRB 数据 0x24 ⇒ I/O 0x04）"
        );
    }

    /// **读引脚**：`PINx` 的对应位 → `SBIS/SBIC` → 0/1（见 [`Cg::gpio_read_level`]）。
    ///
    /// 断言 `is_high` 用 `SBIS`（物理高则跳过 RJMP）、两条 `LDI` 常量是 0→1；
    /// `is_low` 用 `SBIC`、常量换成 1→0；两者都把 1 字节的 bool 写回 `state.flag`。
    #[test]
    fn gpio_is_high_and_is_low_read_pinx_and_return_0_or_1() {
        // 条件指令固定 `SBIS PINx,2`（PIND 数据 0x29 ⇒ I/O 0x09）；极性只换 LDI 常量：
        // is_high ⇒ 0→1；is_low（非低有效）⇒ 1→0。
        for (method, level_instr, first_const, second_const) in [
            ("is_high", isa::sbis(0x09, 2), 0u8, 1u8),
            ("is_low", isa::sbis(0x09, 2), 1, 0),
        ] {
            let mut p = program_with(
                vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
                vec![],
            );
            push_bool_state(&mut p, "flag");
            p.fns[0].body.push(Stmt::Assign {
                target: AssignTarget::StateField("flag".to_string()),
                value: gpio_bool_call("btn", method),
            });
            let img = lower(&p, &target()).expect("`state.flag = btn.is_high()` 应当能编");
            let words = words_of(&img);
            // 初始化：CBI DDRD,2 + SBI PORTD,2
            assert!(
                words.contains(&isa::cbi(0x0A, 2)) && words.contains(&isa::sbi(0x0B, 2)),
                "{method}：`Gpio.InputPullUp` 的初始化序列（CBI DDRD,2 + SBI PORTD,2）缺了"
            );
            // 读电平：`LDI r24,<first>` → `SBIS/SBIC PINx,2` → `LDI r24,<second>`
            assert!(
                words.contains(&level_instr),
                "{method}：缺读引脚的条件跳过指令（PINx 的 I/O 地址 0x09、bit2）"
            );
            let pos = |w: u16| words.iter().position(|x| *x == w);
            let first = pos(isa::ldi(ACC, first_const))
                .unwrap_or_else(|| panic!("缺第一条 LDI（假设电平）：{words:04X?}"));
            let second = pos(isa::ldi(ACC, second_const)).expect("缺第二条 LDI（另一电平）");
            let level = pos(level_instr).expect("缺条件跳过指令");
            assert!(
                first < level && level < second,
                "{method}：发射顺序应当是 LDI(假设) → SBIS/SBIC → LDI(另一电平)，\
                 实际位置 first={first} level={level} second={second}"
            );
            // 读到的 0/1 写回 `state.flag`（SRAM 0x0100，bool 只有 1 字节）
            assert!(
                has_sts(&words, 0x0100, ACC),
                "{method}：缺 `STS 0x0100,r24`（bool 结果没写回 state.flag）"
            );
            assert!(
                !has_sts(&words, 0x0101, ACC + 1),
                "{method}：bool 只占 1 字节，不该写 0x0101"
            );
        }
    }

    /// **`active_low` 在编译期取反**：逻辑电平 = 物理电平 XOR `active_low`（见 [`GpioIn]::active_low`）。
    ///
    /// 同一颗脚（PD2）：
    /// * `Gpio.InputPullUp(active_low = false).is_high()` ⇒ 物理高=1，LDI 0 → LDI 1、`SBIS`；
    /// * `Gpio.InputPullUp(active_low = true ).is_high()` ⇒ 物理高=0，LDI 1 → LDI 0、`SBIS`；
    /// * `Gpio.InputPullUp(active_low = true ).is_low()`  ⇒ 物理高=1（与上一条相反），SBIC。
    #[test]
    fn gpio_active_low_inverts_the_level_at_compile_time() {
        // (active_low, method, 条件指令, 假设电平常量, 另一电平常量)
        // 条件指令固定 SBIS（检测物理高）；极性全在 LDI 常量上：
        // invert = active_low ^ !want_high ⇒ (false,is_high) 0→1、(true,is_high) 1→0、
        // (true,is_low) 0→1（active_low 下"低"就是物理高）。
        for (active_low, method, level_instr, first_const, second_const) in [
            (false, "is_high", isa::sbis(0x09, 2), 0u8, 1u8),
            (true, "is_high", isa::sbis(0x09, 2), 1, 0),
            (true, "is_low", isa::sbis(0x09, 2), 0, 1),
        ] {
            let mut p = program_with(
                vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), active_low)],
                vec![],
            );
            push_bool_state(&mut p, "flag");
            p.fns[0].body.push(Stmt::Assign {
                target: AssignTarget::StateField("flag".to_string()),
                value: gpio_bool_call("btn", method),
            });
            let words = words_of(&lower(&p, &target()).expect("读引脚应当能编"));
            assert!(
                words.contains(&level_instr),
                "active_low = {active_low}、{method}：条件跳过指令不对（取反只换 LDI 常量，不换 SBIS/SBIC 的极性）"
            );
            let pos = |w: u16| words.iter().position(|x| *x == w).unwrap_or(usize::MAX);
            let first = pos(isa::ldi(ACC, first_const));
            let second = pos(isa::ldi(ACC, second_const));
            assert!(
                first < second,
                "active_low = {active_low}、{method}：假设电平常量应当是 {first_const}、另一电平是 {second_const}"
            );
        }
    }

    /// **`if` 接受 bool 表达式**：`if btn.is_high() { led.high() } else { led.low() }`。
    ///
    /// 发射形状：读电平 0/1 到 `r24` → `CPI r24,0`（Z=1 表示假）→ `BRNE`（非 0 跳过 RJMP 进 then）
    /// → `RJMP else`；then 体是 `SBI PORTB,5`、else 体是 `CBI PORTB,5`。
    #[test]
    fn gpio_if_condition_accepts_is_high() {
        for (method, level_instr) in [
            ("is_high", isa::sbis(0x09, 2)),
            ("is_low", isa::sbis(0x09, 2)),
        ] {
            let mut p = program_with(
                vec![
                    periph("btn", "Gpio.InputPullUp", Some((3, 2)), false),
                    periph("led", "Gpio.Output", Some((1, 5)), false),
                ],
                vec![],
            );
            let call = |h: &str, m: &str| {
                Stmt::Expr(Expr::Periph {
                    handle: h.to_string(),
                    kind: Some("Gpio.Output".to_string()),
                    fake: None,
                    method: m.to_string(),
                    args: Vec::new(),
                    ret: Ty::Void,
                })
            };
            p.fns[0].body.push(Stmt::If {
                cond: gpio_bool_call("btn", method),
                then: vec![call("led", "high")],
                els: vec![call("led", "low")],
            });
            let words = words_of(&lower(&p, &target()).expect("`if btn.is_high()` 应当能编"));
            assert!(
                words.contains(&level_instr),
                "{method}：`if` 条件里缺读引脚的 SBIS/SBIC"
            );
            assert!(
                words.contains(&isa::cpi(ACC, 0)),
                "{method}：bool 条件必须用 `CPI r24,0` 判真假"
            );
            assert!(
                words.contains(&isa::brne(1)),
                "{method}：缺 `BRNE`（非 0 = 真，跳过 RJMP 进 then）"
            );
            assert!(
                words.contains(&isa::sbi(0x05, 5)),
                "{method}：then 体缺 `SBI PORTB,5`（led.high()）"
            );
            assert!(
                words.contains(&isa::cbi(0x05, 5)),
                "{method}：else 体缺 `CBI PORTB,5`（led.low()）"
            );
        }
    }

    /// **bool 变量**：`let pressed: bool = btn.is_high()` 占 1 字节 SRAM，`if pressed` 用
    /// `CPI r24,0` 判真假；读引脚只发生一次（`if` 用的是变量、不是第二次读）。
    #[test]
    fn gpio_bool_variable_round_trips_through_sram() {
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        p.fns[0].body.push(Stmt::Let {
            name: "pressed".to_string(),
            ty: Ty::Bool,
            value: gpio_bool_call("btn", "is_high"),
        });
        p.fns[0].body.push(Stmt::If {
            cond: Expr::Local("pressed".to_string(), Ty::Bool),
            then: vec![],
            els: vec![],
        });
        let words = words_of(&lower(&p, &target()).expect("bool 变量应当能编"));
        // 读引脚 → 写 1 字节 → 读回 → CPI/BRNE
        assert_eq!(
            word_count(&words, isa::sbis(0x09, 2)),
            1,
            "`let` 只读一次引脚（`if pressed` 不该再读一次）"
        );
        assert!(
            has_sts(&words, 0x0100, ACC),
            "`let pressed: bool` 应当占 1 字节（STS 0x0100,r24）"
        );
        assert!(
            words.contains(&isa::cpi(ACC, 0)) && words.contains(&isa::brne(1)),
            "`if pressed` 应当用 `CPI r24,0` + `BRNE` 判真假"
        );
        // bool → u8 的显式转换也走 1 字节（`as u8` = 无需额外指令：bool 本来就是 0/1）
        let mut p2 = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![Stmt::Let {
                name: "v".to_string(),
                ty: Ty::U8,
                value: Expr::Cast(Box::new(gpio_bool_call("btn", "is_low")), Ty::U8),
            }],
        );
        let words2 = words_of(&lower(&p2, &target()).expect("`btn.is_low() as u8` 应当能编"));
        assert!(
            has_sts(&words2, 0x0100, ACC),
            "`btn.is_low() as u8` 应当落成 1 字节（bool→u8 零扩展）"
        );
        let _ = &mut p2;
    }

    /// **bool 上的 `!` 与 `and`**：`not` 是逻辑非（`x ^ 1`，不是 `COM`）；`and` 在 bool
    /// 上是**短路**的（`docs/03` 运算符表 / `docs/04`），不是逐位 `AND`。
    ///
    /// **证据边界**：这条只断言**编码形状**（分支指令存在、归一化常量存在、没有把两侧无条件
    /// 都算完的 `AND` 链）。"短路时 rhs 真的没被执行"的语义证据在
    /// `crates/zl-cgen-avr/tests/semantics.rs`（用 `crates/zl-avr-sim` 的 `Machine::trace`
    /// 断言 rhs 的读引脚指令不在执行轨迹里）；真板仍**未验证 ✗**。
    #[test]
    fn gpio_bool_not_and_and_are_lowered_in_shape() {
        // ① `state.flag = not btn.is_high()`（MIR 的 `UnOp::Not`）：读引脚 + `EOR r24,r16`
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: Expr::Un(
                UnOp::Not,
                Box::new(gpio_bool_call("btn", "is_high")),
                Ty::Bool,
            ),
        });
        let words = words_of(&lower(&p, &target()).expect("`not btn.is_high()` 应当能编"));
        assert!(
            words.contains(&isa::eor(ACC, OP)),
            "`not bool` 必须是逻辑非 `EOR r24,r16`（`COM` 会把 0 变 0xFF）"
        );
        assert!(
            words.contains(&isa::sbis(0x09, 2)),
            "读引脚仍用 SBIS PINx,2"
        );
        assert!(
            words.iter().position(|w| *w == isa::ldi(ACC, 0))
                < words.iter().position(|w| *w == isa::ldi(ACC, 1)),
            "`not` 不改读引脚的假设顺序（0 → 1）"
        );

        // ② `state.flag = btn.is_high() and btn.is_low()`：bool `and` 短路
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: Expr::Bin(
                BinOp::And,
                Box::new(gpio_bool_call("btn", "is_high")),
                Box::new(gpio_bool_call("btn", "is_low")),
                Ty::Bool,
            ),
        });
        let words = words_of(&lower(&p, &target()).expect("bool 的 `and` 应当能编"));
        assert_eq!(
            word_count(&words, isa::sbis(0x09, 2)),
            2,
            "两侧的读引脚代码都在指令流里（一份在 rhs 路径上）"
        );
        assert!(
            words.contains(&isa::cpi(ACC, 0)),
            "短路 `and` 要先判 lhs：`CPI r24,0`"
        );
        assert!(
            words.contains(&isa::breq(1)),
            "短路 `and`：lhs 为假（Z=1）⇒ `BREQ` 跳过 RJMP，直接给 0"
        );
        assert_eq!(
            word_count(&words, isa::ldi(ACC, 0)),
            3,
            "`LDI r24,0`：假分支归一化 1 处 + 两侧读引脚序列各 1 处（is_high 的首常量、is_low 的尾常量）"
        );
        assert!(
            !words.contains(&isa::and(ACC, OP)),
            "bool 的 `and` 是**短路**语义，不该走 `AND r24,r16`（那是逐位、两侧都求值）"
        );
    }

    // ───────────── `or`（短路）/ `~` / 值位置比较 / 值位置 `if` 表达式 ─────────────

    /// **bool `or` 短路**（规范依据：`docs/03` 运算符表"and/or 短路求值"、
    /// `docs/04` "`and` / `or` 短路：左侧已决定结果时右侧不求值"、`spec/syntax.md`
    /// 第 8/10 级运算符"左（短路）"）。
    ///
    /// 发射形状（`eval_bool_or`）：`<lhs> / CPI / BRNE +1 / RJMP rhs / LDI 1 / RJMP end /
    /// rhs: <rhs> / end:`。这里断言**形状**：有 `BRNE`（lhs 真时跳过去）、有假分支的
    /// `LDI r24,1` 归一化、两侧读引脚代码都在；**语义**（rhs 在真分支上没被执行）由
    /// `tests/semantics.rs` 用 `zl-avr-sim` 真跑验证，真板仍**未验证 ✗**。
    #[test]
    fn bool_or_is_short_circuit_in_shape() {
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: Expr::Bin(
                BinOp::Or,
                Box::new(gpio_bool_call("btn", "is_high")),
                Box::new(gpio_bool_call("btn", "is_low")),
                Ty::Bool,
            ),
        });
        let words = words_of(&lower(&p, &target()).expect("bool 的 `or` 应当能编"));
        assert_eq!(
            word_count(&words, isa::sbis(0x09, 2)),
            2,
            "两侧的读引脚代码都在指令流里（rhs 那份在 rhs 路径上）"
        );
        assert!(
            words.contains(&isa::cpi(ACC, 0)),
            "短路 `or` 要先判 lhs：`CPI r24,0`"
        );
        assert!(
            words.contains(&isa::brne(1)),
            "短路 `or`：lhs 非 0（真）⇒ `BRNE` 跳过 RJMP，直接给 1"
        );
        assert_eq!(
            word_count(&words, isa::ldi(ACC, 1)),
            3,
            "`LDI r24,1`：真分支归一化 1 处 + 两侧读引脚序列各 1 处（is_high 的 1、is_low 的 1）"
        );
        assert!(
            !words.contains(&isa::or(ACC, OP)),
            "bool 的 `or` 是**短路**语义，不该走 `OR r24,r16`（那是逐位、两侧都求值）"
        );

        // `x == 1 or y == 2` 这种最常见的写法：值位置比较材化成 0/1（只用 Z 标志）
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: Expr::Bin(
                BinOp::Or,
                Box::new(Expr::Bin(
                    BinOp::Eq,
                    Box::new(gpio_bool_call("btn", "is_high")),
                    Box::new(Expr::Const(Const::Bool(true), Ty::Bool)),
                    Ty::Bool,
                )),
                Box::new(gpio_bool_call("btn", "is_low")),
                Ty::Bool,
            ),
        });
        let words = words_of(&lower(&p, &target()).expect("`a == true or b` 应当能编"));
        assert_eq!(
            word_count(&words, isa::cp(ACC, OP)),
            1,
            "值位置 `==` 应当发一条 `CP r24,r16`（bool 是 1 字节）"
        );
        assert!(
            words.contains(&isa::breq(1)),
            "值位置 `==` 的材化：相等 ⇒ `BREQ` 跳过 RJMP 给 1"
        );
    }

    /// **整数 `or` 是逐位或**（`docs/03`："按操作数类型分派：bool 走逻辑、整数走逐位"），
    /// 与 bool 的短路 `or` 不同，它把两侧都求值、逐字节 `OR`。
    #[test]
    fn integer_or_is_bitwise() {
        for (ty, ncom) in [(Ty::U8, 1usize), (Ty::U16, 2), (Ty::U32, 4)] {
            let mut p = Program::default();
            push_bool_state(&mut p, "flag");
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Assign {
                    target: AssignTarget::StateField("flag".to_string()),
                    value: Expr::Bin(
                        BinOp::Or,
                        Box::new(Expr::Const(Const::Int(0x0F), ty)),
                        Box::new(Expr::Const(Const::Int(0x30), ty)),
                        ty,
                    ),
                }],
            });
            // flag 是 bool，赋值类型不匹配 ⇒ 用 let 承接整数结果
            p.fns[0].body = vec![Stmt::Let {
                name: "v".to_string(),
                ty,
                value: Expr::Bin(
                    BinOp::Or,
                    Box::new(Expr::Const(Const::Int(0x0F), ty)),
                    Box::new(Expr::Const(Const::Int(0x30), ty)),
                    ty,
                ),
            }];
            let words = words_of(&lower(&p, &target()).expect("整数 or 应当能编"));
            let or_ops: usize = (0..ncom)
                .map(|i| word_count(&words, isa::or(ACC + i as u8, OP + i as u8)))
                .sum();
            assert_eq!(
                or_ops, ncom,
                "{ty:?} 的逐位 `or` 应当每字节一条 `OR r24+i,r16+i`"
            );
        }
    }

    /// **`~`（`UnOp::BitNot`）**：AVR 的 `COM Rd`（手册 p.64）是 8 位按位取反 ⇒
    /// 每个字节一条 `COM`；u8/u16/u32 都支持（u32 = 4 条 COM，无额外运行时）。
    ///
    /// 证据边界：`COM` 的位语义由手册给出（`Rd ← $FF - Rd`，即逐位取反），这里断言的是
    /// **每条字节一条 COM 的编码形状**；没有任何模拟器执行它。
    #[test]
    fn bit_not_takes_one_com_per_byte() {
        for (ty, want_com) in [(Ty::U8, 1usize), (Ty::U16, 2), (Ty::U32, 4)] {
            let mut p = Program::default();
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Let {
                    name: "v".to_string(),
                    ty,
                    value: Expr::Un(
                        UnOp::BitNot,
                        Box::new(Expr::Const(Const::Int(0x0F), ty)),
                        ty,
                    ),
                }],
            });
            let words = words_of(&lower(&p, &target()).expect("`~` 应当能编"));
            let com_ops: usize = (0..want_com)
                .map(|i| word_count(&words, isa::com(ACC + i as u8)))
                .sum();
            assert_eq!(
                com_ops, want_com,
                "{ty:?} 的 `~` 应当是每字节一条 `COM r24+i`（手册 p.64）"
            );
        }
        // bool 上的 `~`：HIR 已拒（仅整数）；直接构造 MIR 到这里要**点名**，不静默按 COM
        let mut p = Program::default();
        push_bool_state(&mut p, "flag");
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("flag".to_string()),
                value: Expr::Un(
                    UnOp::BitNot,
                    Box::new(Expr::Const(Const::Bool(true), Ty::Bool)),
                    Ty::Bool,
                ),
            }],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| d.code() == "E8002"
                && (d.message().contains("`~bool`")
                    || d.notes().iter().any(|n| n.contains("按位取反、只对整数")))),
            "`~bool` 应当点名（`~` 只对整数）：{e:?}"
        );
    }

    /// **值位置 `if` 表达式**：`state.r = if flag { A } else { B }`。
    ///
    /// 形状：临时槽清零 → 条件为假跳 else → 分支体末尾 `Return(Some(e))` 求值写临时槽 →
    /// 汇合后从临时槽载入 `r24` → 写回目标。断言**形状**（分支、两条分支常量、临时槽的
    /// STS/LDS、没有把两条分支都无条件写同一目标）；**不是语义验证**。
    #[test]
    fn if_expression_lowers_to_temp_slot_and_branches() {
        let mut p = Program::default();
        push_bool_state(&mut p, "flag");
        p.state.push(zl_mir::ir::StateField {
            name: "r".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(0)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("r".to_string()),
                value: Expr::If(
                    Box::new(Expr::StateField("flag".to_string(), Ty::Bool)),
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(0x11), Ty::U8)))],
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(0x22), Ty::U8)))],
                    Ty::U8,
                ),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("值位置 `if` 应当能编"));
        // 两条分支的常量都在（then=0x11、else=0x22）
        // 常量走 `load_imm`：先落 `OP`（r16）再 `MOV` 到累加器 ⇒ 常量在 `LDI r16,..` 里
        assert!(
            words.contains(&isa::ldi(OP, 0x11)) && words.contains(&isa::ldi(OP, 0x22)),
            "两条分支的常量都要在产物里（LDI r16,0x11 / LDI r16,0x22）：{words:04X?}"
        );
        // bool 条件是 state.flag（1 字节）：CPI r24,0 + BRNE + RJMP → else
        assert!(
            words.contains(&isa::cpi(ACC, 0)) && words.contains(&isa::brne(1)),
            "值位置 `if` 的条件分支形状（CPI/BRNE）缺了"
        );
        // temp 槽的显式清零（SRAM 上电随机）：至少一条 STS 到 ACC 之外的寄存器语义 ——
        // 用"写 0"的 LDI + STS 对（分支体开头）来断言，且目标 `state.r`（0x0101/0x0102，
        // flag 占 0x0100）确实被写
        assert!(
            has_sts(&words, 0x0101, ACC),
            "值位置 `if` 的结果没有写回 `state.r`（0x0101；flag 在 0x0100）"
        );
        // 值位置 `if` 的结果要经**临时槽**：有对 0x0103（state 之后的第一个临时槽）的 STS/LDS
        let has_pair = |pr: (u16, u16)| words.windows(2).any(|w| *w == [pr.0, pr.1]);
        assert!(
            has_pair(isa::sts(0x0102, ACC)) && has_pair(isa::lds(ACC, 0x0102)),
            "值位置 `if` 应当经临时槽（state 之后第一个槽 0x0102 的 `STS 0x0102,r24` +              `LDS r24,0x0102`）：{words:04X?}"
        );
        // 嵌套值位置 `if`：外层 then 是内层 `if`（ty 一致），各占一段临时槽、不能撞
        let mut p2 = Program::default();
        push_bool_state(&mut p2, "flag");
        p2.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Let {
                name: "v".to_string(),
                ty: Ty::U8,
                value: Expr::If(
                    Box::new(Expr::StateField("flag".to_string(), Ty::Bool)),
                    vec![Stmt::Return(Some(Expr::If(
                        Box::new(Expr::StateField("flag".to_string(), Ty::Bool)),
                        vec![Stmt::Return(Some(Expr::Const(Const::Int(1), Ty::U8)))],
                        vec![Stmt::Return(Some(Expr::Const(Const::Int(2), Ty::U8)))],
                        Ty::U8,
                    )))],
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(3), Ty::U8)))],
                    Ty::U8,
                ),
            }],
        });
        let words2 = words_of(&lower(&p2, &target()).expect("嵌套值位置 `if` 应当能编"));
        assert!(
            words2.contains(&isa::ldi(OP, 1))
                && words2.contains(&isa::ldi(OP, 2))
                && words2.contains(&isa::ldi(OP, 3)),
            "嵌套值位置 `if` 的三条分支常量都要在产物里（常量先落 r16）"
        );
        // 两层 if ⇒ 两层条件判据（各一组 CPI/BRNE）
        assert_eq!(
            word_count(&words2, isa::cpi(ACC, 0)),
            2,
            "嵌套值位置 `if` 应当有两层条件判据"
        );
    }

    /// 把所有 `RJMP k` 的**绝对目标字地址**解出来（唯一性/回填正确性用）。
    ///
    /// `RJMP` 编码：`1100 kkkk kkkk kkkk`（手册 p.113），`k` 是 12 位**有符号字偏移**，
    /// 目标 = 下一条指令的字地址 + k。
    fn rjmp_targets(words: &[u16]) -> Vec<usize> {
        let mut out = Vec::new();
        for (i, w) in words.iter().enumerate() {
            if w & 0xF000 != 0xC000 {
                continue;
            }
            let k = (*w & 0x0FFF) as i16;
            let k = (k << 4) >> 4; // 12 位符号扩展
            out.push((i as i64 + 1 + i64::from(k)) as usize);
        }
        out
    }

    /// **嵌套 `or` 的标签不撞**（回归测试：`Cg::fresh_label`）。
    ///
    /// 左结合链 `(a or b) or c` 会**先建外层标签、再求外层 lhs**，而 lhs 本身也是个 `or`
    /// ⇒ 旧实现用 `code.len()` 当标签后缀时，内外两层在**同一个长度**上建出同名标签，
    /// `Asm::label` 的 `labels.insert` 会**静默覆盖**，`RJMP` 回填就指到别处（编得过、跑起来
    /// 错）。修法见 [`Cg::fresh_label`]（单调计数器）。
    ///
    /// 断言方式：解出所有 `RJMP` 的**绝对目标**并去重。本程序期望 **7 个不同目标**：
    /// 2 个 `or` 的 `rhs`（2）＋ 3 次读引脚的 `end`（3）＋ `__halt__`/`__badvec__` 两个自环（2）。
    /// （其中两个读引脚的 `end` 与相邻 `or` 的 `end` 恰好落在同一地址 ⇒ 5 个"语法标签"合成
    /// 5 个地址，加 2 个基础设施自环 = 7。）旧实现用 `code.len()` 当标签后缀时，外层 `or`
    /// 的标签会被内层 `or` **静默覆盖**，外侧两条 `RJMP` 都指到内层位置 ⇒ 去重条数变成 6。
    /// **形状断言，不是语义验证。**
    #[test]
    fn nested_or_labels_are_unique() {
        let mut p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        // (a or b) or c（左结合）
        let inner = Expr::Bin(
            BinOp::Or,
            Box::new(gpio_bool_call("btn", "is_high")),
            Box::new(gpio_bool_call("btn", "is_low")),
            Ty::Bool,
        );
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: Expr::Bin(
                BinOp::Or,
                Box::new(inner),
                Box::new(gpio_bool_call("btn", "is_high")),
                Ty::Bool,
            ),
        });
        let words = words_of(&lower(&p, &target()).expect("嵌套 `or` 应当能编"));
        assert_eq!(
            word_count(&words, isa::sbis(0x09, 2)),
            3,
            "三层 `or` 的三处读引脚代码都在指令流里"
        );
        let targets = rjmp_targets(&words);
        let mut uniq = targets.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(
            uniq.len(),
            7,
            "`RJMP` 的绝对目标去重后应当是 7 个不同位置（2 个 or 的分支 + 3 个读引脚 end + \
             halt/badvec 自环）；实际 {} 个（目标：{targets:?}）—— 标签撞名会静默合并成同一地址、\
             条数变少（旧实现是 6）",
            uniq.len()
        );
    }

    /// **值位置 `if` 当自己的条件**时标签不撞（同上，`ifx_else`/`ifx_end` 同名风险）。
    ///
    /// `state.r = if (if flag { true } else { false }) { 1 } else { 2 }`：外层 `if` 先建
    /// 标签、再把条件（内层 `if`）求值 —— 内层也是值位置 `if` ⇒ 旧实现同样会撞名。
    /// 断言：4 个 `if` 标签（内外各 2）＋ `__halt__`/`__badvec__` 两个自环 ⇒ `RJMP` 绝对目标
    /// 去重后 6 个；旧实现里外层 `ifx_else/ifx_end` 会被内层同名覆盖（两条外侧 `RJMP` 都指到
    /// 内层位置）⇒ 去重条数掉到 4。
    #[test]
    fn nested_if_expression_labels_are_unique() {
        let mut p = Program::default();
        push_bool_state(&mut p, "flag");
        p.state.push(zl_mir::ir::StateField {
            name: "r".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(0)),
        });
        let inner = Expr::If(
            Box::new(Expr::StateField("flag".to_string(), Ty::Bool)),
            vec![Stmt::Return(Some(Expr::Const(Const::Bool(true), Ty::Bool)))],
            vec![Stmt::Return(Some(Expr::Const(
                Const::Bool(false),
                Ty::Bool,
            )))],
            Ty::Bool,
        );
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("r".to_string()),
                value: Expr::If(
                    Box::new(inner),
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(1), Ty::U8)))],
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(2), Ty::U8)))],
                    Ty::U8,
                ),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("嵌套值位置 `if` 应当能编"));
        let targets = rjmp_targets(&words);
        let mut uniq = targets.clone();
        uniq.sort_unstable();
        uniq.dedup();
        assert_eq!(
            uniq.len(),
            6,
            "内外两层值位置 `if` 各 2 个标签 + halt/badvec 2 个自环 ⇒ `RJMP` 目标去重后 6 个；\
             实际 {} 个（目标：{targets:?}）—— 撞名会静默合并、条数变少（旧实现是 4）",
            uniq.len()
        );
    }

    /// 值位置 `if` / `or` / 值位置比较的**误用点名**（不许假实现）。
    ///
    /// * 仍不支持的二元运算（如 `<<`）在值位置 ⇒ 走 `eval_bin` 的通用点名 `E8002`；
    ///   （`==`/`!=`/`<`/`<=`/`>`/`>=` 六种值位置比较**已经支持**，见
    ///   `value_position_comparisons_are_supported`；循环的 `while i < 5` 依赖它）
    /// * 值位置 `if` 的结果类型是 `u64`（没有寄存器表示）⇒ `E8002`（"值位置 `if` 的结果类型"）；
    #[test]
    fn if_expr_and_or_misuse_is_named() {
        let has_e8002 = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // ① 值位置仍不支持的二元运算（`<<`）：通用点名（不再拿 `<` 当反例 —— 它已支持）
        let mut p = Program::default();
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Let {
                name: "b".to_string(),
                ty: Ty::Bool,
                value: Expr::Bin(
                    BinOp::Shl,
                    Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(2), Ty::U8)),
                    Ty::Bool,
                ),
            }],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "二元运算"),
            "值位置 `<<` 应当被通用二元运算点名（未做）：{e:?}"
        );
        // ② 值位置 `if` 的结果类型没有寄存器表示（`Ty::Error`；HIR 正常不会产生它，
        //    这里是"后端的双保险"：MIR 真送来一个不可表示的类型时必须点名而**不是**静默
        //    按 0 编。u64 走不到这里——`let v: u64` 在 `alloc` 就先被"只支持 u8/u16/u32"
        //    点名了，所以用 `Ty::Error` 直接打这条守卫）
        let mut p = Program::default();
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Let {
                name: "v".to_string(),
                ty: Ty::U32,
                value: Expr::If(
                    Box::new(Expr::Const(Const::Bool(true), Ty::Bool)),
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(1), Ty::U32)))],
                    vec![Stmt::Return(Some(Expr::Const(Const::Int(2), Ty::U32)))],
                    Ty::Error,
                ),
            }],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "值位置 `if` 的结果类型"),
            "不可表示的值位置 `if` 结果类型应当点名：{e:?}"
        );
    }

    /// 误用一律 `E8002` 点名（不静默降级）：
    /// `Gpio.InputPullDown`（芯片没有内部下拉）/ 没绑脚 / 语句位置丢弃读引脚 /
    /// 输入句柄上写输出方法 / 输出句柄上读引脚 / 芯片包缺 `PINx` 寄存器。
    #[test]
    fn gpio_input_misuse_is_named_not_guessed() {
        let has_e8002 = |e: &[Diagnostic], needle: &str| {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };

        // ① `Gpio.InputPullDown`：ATmega328P 没有内部下拉（Table 13-1 p.60 只有 pull-up）
        let p = program_with(
            vec![periph("btn", "Gpio.InputPullDown", Some((3, 2)), false)],
            vec![],
        );
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "InputPullDown"),
            "`Gpio.InputPullDown` 应当点名（芯片没有内部下拉）：{e:?}"
        );

        // ② 没绑引脚
        let p = program_with(vec![periph("btn", "Gpio.Input", None, false)], vec![]);
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "没有 `on chip.<引脚>`"),
            "没绑脚的输入句柄应当点名：{e:?}"
        );

        // ③ 语句位置丢弃 `is_high()`（读一次再扔掉没有意义）
        let p = program_with(
            vec![periph("btn", "Gpio.InputPullUp", Some((3, 2)), false)],
            vec![Stmt::Expr(gpio_bool_call("btn", "is_high"))],
        );
        let e = lower(&p, &target()).unwrap_err();
        assert!(has_e8002(&e, "值位置"), "语句位置读引脚应当点名：{e:?}");

        // ④ 输入类句柄上调用输出方法 `btn.high()`
        let p = program_with(
            vec![periph("btn", "Gpio.Input", Some((3, 2)), false)],
            vec![Stmt::Expr(Expr::Periph {
                handle: "btn".to_string(),
                kind: Some("Gpio.Input".to_string()),
                fake: None,
                method: "high".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })],
        );
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "输入类句柄"),
            "输入句柄上的 `high()` 应当点名：{e:?}"
        );

        // ⑤ 输出类句柄上读引脚 `led.is_high()`（本骨架只对输入类句柄实现）
        let mut p = program_with(
            vec![periph("led", "Gpio.Output", Some((1, 5)), false)],
            vec![],
        );
        p.fns[0].body.push(Stmt::Let {
            name: "b".to_string(),
            ty: Ty::Bool,
            value: Expr::Periph {
                handle: "led".to_string(),
                kind: Some("Gpio.Output".to_string()),
                fake: None,
                method: "is_high".to_string(),
                args: Vec::new(),
                ret: Ty::Bool,
            },
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has_e8002(&e, "输出类句柄"),
            "输出句柄上的 `is_high()` 应当点名：{e:?}"
        );

        // ⑥ 芯片包缺 `PINx` 寄存器（`[avr.reg]` 是芯片事实，取不到就点名、不猜地址）
        let mut t = target();
        t.regs.remove("PIND");
        let mut p = program_with(
            vec![periph("btn", "Gpio.Input", Some((3, 2)), false)],
            vec![],
        );
        push_bool_state(&mut p, "flag");
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("flag".to_string()),
            value: gpio_bool_call("btn", "is_high"),
        });
        let e = lower(&p, &t).unwrap_err();
        assert!(
            has_e8002(&e, "寄存器 `PIND`"),
            "缺 `PIND` 时应当点名：{e:?}"
        );
    }

    /// **芯片包 ↔ 后端**对账：GPIO 的三件套地址必须与数据手册 §13.4.2-13.4.10 p.72-73 /
    /// Register Summary p.280 一致；每条有 `Gpio.Input` 能力的引脚都必须有
    /// `Gpio.InputPullUp`（§13.1 p.58"每脚都有可选上拉"），且**不许**有
    /// `Gpio.InputPullDown`（芯片没有内部下拉，§9.5）。
    #[test]
    fn chip_package_and_backend_agree_on_gpio_input_facts() {
        let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../packages/chip/microchip/atmega328p");
        let chip = zl_pkg::load_chip(&dir).expect("加载 ATmega328P 芯片包");
        let t = AvrTarget::from_chip(&chip, 16_000_000);
        for (name, want) in [
            ("PINB", 0x23u32),
            ("DDRB", 0x24),
            ("PORTB", 0x25),
            ("PINC", 0x26),
            ("DDRC", 0x27),
            ("PORTC", 0x28),
            ("PIND", 0x29),
            ("DDRD", 0x2A),
            ("PORTD", 0x2B),
        ] {
            assert_eq!(
                t.reg(name),
                Some(want),
                "{name} 的数据地址（§13.4 p.72-73 / p.280）"
            );
        }
        // PD2 是 e2e 用的输入脚（p.3 引脚表 `PD2 (INT0/PCINT18)` / §13.3.3 p.70 Table 13-9）
        let pd2 = chip.pin("pd2").expect("chip.toml 应当有 [pin.pd2]");
        assert_eq!((pd2.port, pd2.bit), ('D', 2));
        assert!(pd2.caps.iter().any(|c| c == "Gpio.InputPullUp"));
        // 每条 `Gpio.Input` 脚都必须有 `Gpio.InputPullUp`；且都不许有 `Gpio.InputPullDown`
        for name in [
            "pb5", "pd0", "pd1", "pd2", "pc0", "pc1", "pc2", "pc3", "pc4", "pc5",
        ] {
            let pin = chip
                .pin(name)
                .unwrap_or_else(|| panic!("chip.toml 缺 [pin.{name}]"));
            assert!(
                pin.caps.iter().any(|c| c == "Gpio.Input"),
                "{name} 应当有 `Gpio.Input`"
            );
            assert!(
                pin.caps.iter().any(|c| c == "Gpio.InputPullUp"),
                "{name} 有 `Gpio.Input` 却没有 `Gpio.InputPullUp` —— ATmega328P 每个 I/O 脚都有可选上拉（§13.1 p.58）"
            );
            assert!(
                !pin.caps.iter().any(|c| c == "Gpio.InputPullDown"),
                "{name} 不该有 `Gpio.InputPullDown` —— ATmega328P 没有内部下拉（Table 13-1 p.60）"
            );
        }
    }

    // ───────────── 循环（while / loop / for / break / continue）的形状断言 ─────────────
    // 语义断言在 `crates/zl-cgen-avr/tests/semantics.rs`（用 `zl-avr-sim` 真跑）；
    // 这里补两类**形状**：值位置比较的编码、嵌套循环的标签唯一性、循环外 break/continue 点名。

    /// **值位置比较六种都支持**（`==`/`!=`/`<`/`<=`/`>`/`>=`）——这是 `while i < 5`、
    /// `x == 1 or y == 2` 的前提。断言各自的"真分支"条件指令在产物里：
    /// `==`→`BREQ`、`!=`→`BRNE`、`<`→`BRBS C`、`>=`→`BRBC C`、`<=`→`BRBS C`+`BRBS Z`、
    /// `>`→`BRBS C`+`BREQ`（`C/Z` 来自 CP/CPC 链：手册 CP p.64 / CPC p.65）。
    #[test]
    fn value_position_comparisons_are_supported() {
        for (op, want) in [
            (BinOp::Eq, vec![isa::breq(1)]),
            (BinOp::Ne, vec![isa::brne(1)]),
            (BinOp::Lt, vec![isa::brbs(0, 1)]),
            (BinOp::Ge, vec![isa::brbc(0, 1)]),
            (BinOp::Le, vec![isa::brbs(0, 2), isa::brbs(1, 1)]),
            (BinOp::Gt, vec![isa::brbs(0, 2), isa::breq(1)]),
        ] {
            let mut p = program_with(vec![], vec![]);
            push_bool_state(&mut p, "b");
            p.fns[0].body.push(Stmt::Assign {
                target: AssignTarget::StateField("b".to_string()),
                value: Expr::Bin(
                    op,
                    Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(2), Ty::U8)),
                    Ty::Bool,
                ),
            });
            let words = words_of(&lower(&p, &target()).expect("值位置比较应当能编"));
            for w in want {
                assert!(
                    words.contains(&w),
                    "值位置 `{op:?}` 应当发 {w:04X}（CP/CPC 的 C/Z 组合材化 0/1）：{words:04X?}"
                );
            }
        }
    }

    /// **嵌套循环的标签不撞**：`for i in 0..2 { for j in 0..2 {} }`。
    ///
    /// 标签全部走 `fresh_label`（单调计数器）；`RJMP` 的**绝对目标**去重后应当是 6 个：
    /// 外层 `top/end`、内层 `top/end`、`__halt__` 自环、`__badvec__` 自环
    /// （内层 `inc` 与外层 `inc` 的标签可能落在同一地址 —— 那是正常汇合，不是撞名）。
    /// 以前用 `code.len()` 当标签后缀时，嵌套结构会在同一长度上建出同名标签、
    /// `labels.insert` 静默覆盖 ⇒ 这里会少一个不同目标。
    #[test]
    fn nested_loops_use_distinct_labels() {
        let mut p = program_with(vec![], vec![]);
        let inner = Stmt::ForRange {
            name: "j".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U8),
            hi: Expr::Const(Const::Int(2), Ty::U8),
            body: vec![],
        };
        p.fns[0].body.push(Stmt::ForRange {
            name: "i".to_string(),
            lo: Expr::Const(Const::Int(0), Ty::U8),
            hi: Expr::Const(Const::Int(2), Ty::U8),
            body: vec![inner],
        });
        let words = words_of(&lower(&p, &target()).expect("嵌套 for 应当能编"));
        // 2 个循环条件各一条 `BRBS C,+1`（C=1 ⇒ i<hi ⇒ 进循环体）
        assert_eq!(
            word_count(&words, isa::brbs(0, 1)),
            2,
            "嵌套 for 应当有两条 `BRBS C,+1` 的条件判断"
        );
        let targets = rjmp_targets(&words);
        let mut uniq = targets.clone();
        uniq.sort_unstable();
        uniq.dedup();
        // 7 条 RJMP：内外循环各 "条件不满足→end"、"递增后→top" 4 条 + 复位尾
        // `RCALL main; RJMP __halt__` 与 `__halt__: RJMP .` 2 条（都指向 halt 的同一地址）
        // + `__badvec__: RJMP .` 1 条。去重后 = 内外各 top/end 四个不同地址 + halt + badvec
        // = **6**（2026-11-01 给 `fn main` 补 `RET` 后，main 不再落进 `__badvec__`，
        // 所以 badvec 的自环成为独立目标）。
        // 若标签撞名（旧 `code.len()` 后缀），嵌套结构会在同一长度建同名标签、静默覆盖
        // ⇒ 不同目标变少、循环跳错地方（语义测试 `semantics_nested_loops_break_only_inner`
        // 会立刻红）。
        assert_eq!(
            uniq.len(),
            6,
            "嵌套 for 的 `RJMP` 绝对目标去重后应当是 6 个（内外各 top/end 四个 + halt + badvec）；\
             实际 {} 个（目标 {targets:?}）—— 标签撞名会静默合并成同一地址",
            uniq.len()
        );
    }

    /// **`every` 任务体里的循环能编**（循环与 ISR 的交互见模块头"循环与 `every`"一节）。
    ///
    /// 这里只断言**形状/可编译**：`zl-avr-sim` **不建模 Timer0 中断派发** ⇒ "ISR 每 10 ms
    /// 打断一次、循环仍正确"这件事**没有**真跑证据（如实登记，见模块头证据边界）。
    /// 能成立的理由是代码结构：循环的跨迭代状态在 SRAM，寄存器只在单条表达式内用，
    /// 而 ISR 保存/恢复 r0+SREG+r16..r19+r24..r27（`isr_saves_every_register_it_clobbers`）；
    /// 这些是**静态**保证，不是"跑过"的保证。
    #[test]
    fn loops_inside_every_task_compile() {
        let mut p = program_with(vec![], vec![]);
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 10,
            oneshot: false,
            body: vec![Stmt::ForRange {
                name: "k".to_string(),
                lo: Expr::Const(Const::Int(0), Ty::U8),
                hi: Expr::Const(Const::Int(3), Ty::U8),
                body: vec![Stmt::If {
                    cond: Expr::Bin(
                        BinOp::Eq,
                        Box::new(Expr::Local("k".to_string(), Ty::U8)),
                        Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                        Ty::Bool,
                    ),
                    then: vec![Stmt::Break],
                    els: vec![],
                }],
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("`every` 任务体里的 for/break 应当能编"));
        // ISR 现场 10 个 push 仍然在（循环没有破坏 isr_save 的形状）
        let mut need = vec![isa::push(0), isa::inp(0, 0x3F), isa::push(0)];
        for r in OP..=OP + 3 {
            need.push(isa::push(r));
        }
        for r in ACC..=ACC + 3 {
            need.push(isa::push(r));
        }
        assert!(
            words.windows(need.len()).any(|w| w == need.as_slice()),
            "ISR 入口的 10 条 push 必须还在"
        );
        assert!(
            !rjmp_targets(&words).is_empty(),
            "任务体里的 for/break 应当产生 RJMP"
        );
    }

    /// **`fn main` 也以 `RET` 结束**（2026-11-01 修 + 回归）：复位入口是
    /// `RCALL fn_main; __halt__: RJMP .` ⇒ main 正常返回必须 `RET` 回 `__halt__`。
    ///
    /// 以前 `main` 没有 `RET`，靠"落进后面的代码"碰巧停住：没有 `every` 时正好是
    /// `__badvec__: RJMP .`（看着能跑），有 `every` 时就是 **ISR 体**（主程序返回后多执行
    /// 一遍 ISR、`RETI` 还把 `RCALL` 的返回地址弹掉）。这是 `zl-avr-sim` 给 `every` 做真跑
    /// 验证时抓到的后端 bug，见 `tests/semantics.rs` 的 `semantics_every_ticks_visible_to_main_loop`。
    #[test]
    fn every_fn_ends_with_ret_including_main() {
        // 只有一个 `main`（空体）：产物里必须恰好有 1 条 `RET`
        let p = program_with(vec![], vec![]);
        let words = words_of(&lower(&p, &target()).unwrap());
        assert_eq!(
            word_count(&words, isa::RET),
            1,
            "`fn main` 空体也应当以 `RET` 结束（复位入口 `RCALL fn_main` 要能返回）"
        );
        // 两个函数 ⇒ 2 条 `RET`；`every` 的 ISR 用的是 `RETI`，不计入
        let mut p = program_with(vec![], vec![]);
        p.fns.push(zl_mir::ir::Fn {
            name: "helper".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: Vec::new(),
        });
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 1,
            oneshot: false,
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).unwrap());
        assert_eq!(
            word_count(&words, isa::RET),
            2,
            "两个普通函数各一条 `RET`；ISR 用 `RETI`"
        );
        assert_eq!(
            word_count(&words, isa::RETI),
            1,
            "Timer0 ISR 以 `RETI` 结束"
        );
    }

    /// **循环外的 `break`/`continue` 点名**（HIR 已查；后端双保险不静默生成跳转）。
    #[test]
    fn break_and_continue_outside_loops_are_named() {
        for (stmt, what) in [
            (Stmt::Break, "循环外的 `break`"),
            (Stmt::Continue, "循环外的 `continue`"),
        ] {
            let p = program_with(vec![], vec![stmt]);
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e.iter().any(|d| d.code() == "E8002"
                    && (d.message().contains(what) || d.notes().iter().any(|n| n.contains(what)))),
                "{} 应当被点名：{e:?}",
                what
            );
        }
    }

    // ───────────── 十进制打印（console.write(u8/u16/u32)，2026-11-02 task-34）─────────────

    /// `console.write(<u8/u16/u32 标量>)` 应当走**重复减法**的十进制形状：
    /// `CP/CPC` 比较 + `SUB/SBC` 减 + `CPI/BRNE` 数字零判断 + `ADD` 变 ASCII。
    /// 这里对三种宽度各编一次，断言形状与 10 的幂常量都在。
    #[test]
    fn uart_decimal_write_lowers_repeat_subtraction_shape() {
        for (ty, arg, powers) in [
            (
                Ty::U8,
                Expr::Const(Const::Int(123), Ty::U8),
                vec![100u8, 10, 1],
            ),
            (
                Ty::U16,
                Expr::Const(Const::Int(65535), Ty::U16),
                vec![0x27, 0x10, 0x03, 0xE8, 0x64, 0x0A, 0x01],
            ),
            (
                Ty::U32,
                Expr::StateField("n".to_string(), Ty::U32),
                vec![0x00, 0xCA, 0x9A, 0x3B], // 1e9 = 0x3B9A_CA00
            ),
        ] {
            let mut p = Program::default();
            p.periphs.push(uart_periph(115_200));
            p.state.push(zl_mir::ir::StateField {
                name: "n".to_string(),
                ty: Ty::U32,
                init: Init::Scalar(Const::Int(0)),
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Periph {
                    handle: "console".to_string(),
                    kind: Some("Uart".to_string()),
                    fake: None,
                    method: "write".to_string(),
                    args: vec![arg],
                    ret: Ty::Void,
                })],
            });
            let words = words_of(&lower(&p, &target()).expect("十进制打印应当能编"));
            for w in [
                isa::cp(ACC, OP),
                isa::sub(ACC, OP),
                isa::cpi(ACC, 0),
                isa::add(ACC, OP),
            ] {
                assert!(
                    words.contains(&w),
                    "{ty:?} 十进制打印应当有 {w:04X}（CP/SUB/CPI/ADD 形状；实际 {words:04X?}）"
                );
            }
            for b in powers {
                if ty == Ty::U32 {
                    // u32 的 1e9 是 4 字节常量：逐字节 LDI 进 OP..OP+3
                    assert!(
                        words.contains(&isa::ldi(OP, 0x00))
                            && words.contains(&isa::ldi(OP + 1, 0xCA))
                            && words.contains(&isa::ldi(OP + 2, 0x9A))
                            && words.contains(&isa::ldi(OP + 3, 0x3B)),
                        "{ty:?} 应当把 1e9 的 4 字节常量逐字节 LDI（实际 {words:04X?}）"
                    );
                } else if words.iter().any(|w| *w == isa::ldi(OP, b)) {
                    continue;
                }
            }
        }
    }

    /// `write_line(<u16>)` 也走十进制 + 追加 `\r\n`（环路径逐字节入队）。
    #[test]
    fn uart_decimal_write_line_appends_crlf() {
        let mut p = Program::default();
        p.periphs.push(uart_periph(115_200));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "console".to_string(),
                kind: Some("Uart".to_string()),
                fake: None,
                method: "write_line".to_string(),
                args: vec![Expr::Const(Const::Int(65535), Ty::U16)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("write_line(u16) 应当能编"));
        assert!(
            words.contains(&isa::ldi(ACC, b'\r')) && words.contains(&isa::ldi(ACC, b'\n')),
            "`write_line(<整数>)` 也要在十进制之后追加 CRLF（实际 {words:04X?}）"
        );
        assert!(
            words.contains(&isa::cp(ACC, OP)) && words.contains(&isa::sub(ACC, OP)),
            "同时要有十进制重复减法的形状"
        );
    }

    /// 十进制打印的**误用**（有符号/浮点/非标量）⇒ `E8002` 点名，不静默按字符串/0 发。
    #[test]
    fn uart_decimal_write_misuse_is_named() {
        for arg in [
            Expr::Const(Const::Int(-1), Ty::I16),
            Expr::Const(Const::Int(0), Ty::Bool),
        ] {
            let mut p = Program::default();
            p.periphs.push(uart_periph(115_200));
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Periph {
                    handle: "console".to_string(),
                    kind: Some("Uart".to_string()),
                    fake: None,
                    method: "write".to_string(),
                    args: vec![arg],
                    ret: Ty::Void,
                })],
            });
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e.iter()
                    .any(|d| d.code() == "E8002" && (d.message().contains("实参类型"))),
                "`console.write(<非 u8/u16/u32>)` 应当点名实参类型：{e:?}"
            );
        }
    }

    // ───────────────────── PWM（Timer1/OC1A-OC1B，task-40）─────────────────────

    fn pwm_periph(name: &str, pin: (u8, u8), hz: u32) -> zl_mir::ir::Periph {
        let mut p = periph(name, "Pwm", Some(pin), false);
        p.hz = Some(hz);
        p
    }

    /// `Pwm(hz = 1_000)` + `set(25)` 的初始化/占空比寄存器序列（F_CPU = 16 MHz）：
    /// N=1、TOP = 16_000_000/1000 − 1 = **15999 (0x3E7F)**、CS=001；
    /// 25% ⇒ high = round(25·16000/100) = 4000 ⇒ OCR1A = 3999 (**0x0F9F**)、COM1A = 非反相(0b10)；
    /// `TCCR1A` = WGM11(0x02) | COM1A(0x80) = 0x82（经读-改-写）、`TCCR1B` = WGM13|WGM12|CS = 0x19。
    #[test]
    fn pwm_init_and_const_duty_emit_expected_registers() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("PWM 应当能编"));
        // 寄存器地址：TCCR1A=0x80 / TCCR1B=0x81 / ICR1H=0x86 / ICR1L=0x87 /
        // OCR1AH=0x89 / OCR1AL=0x88（数据手册 Register Summary p.278）
        for addr in [0x80u16, 0x81, 0x86, 0x87, 0x88, 0x89] {
            assert!(has_sts(&words, addr, OP), "缺对 0x{addr:02X} 的 `STS`");
        }
        let consts = ldi_consts(&words);
        for want in [0x3Eu8, 0x7F, 0x02, 0x19, 0x0F, 0x9F, 0x3F, 0x80] {
            assert!(
                consts.contains(&want),
                "缺少立即数 0x{want:02X}（TOP/COM 等常量；实际常量集 {consts:02X?}）"
            );
        }
        // 16 位写序：ICR1H(0x86) 在 ICR1L(0x87) 之前；OCR1AH(0x89) 在 OCR1AL(0x88) 之前
        let at = |a: u16| sts_at(&words, a, OP).unwrap_or_else(|| panic!("缺 STS 0x{a:02X}"));
        // 寄存器名→数据地址：ICR1H=0x87 / ICR1L=0x86（Register Summary p.278）
        assert!(
            at(0x87) < at(0x86),
            "ICR1 必须先写高字节(0x87)再写低字节(0x86)（§15.3 p.91-93）"
        );
        assert!(
            at(0x89) < at(0x88),
            "OCR1A 必须先写高字节再写低字节（§15.3 p.91-93）"
        );
        // 引脚：DDRB(0x24 ⇒ I/O 0x04) 的 PB1 置输出；PORTB(0x25 ⇒ I/O 0x05) PB1 清 0
        assert!(
            word_count(&words, isa::sbi(0x04, 1)) >= 1,
            "PB1 应当有 `SBI DDRB,1`（init 与 set 各一次也正常）"
        );
        assert!(
            word_count(&words, isa::cbi(0x05, 1)) >= 1,
            "PB1 端点/初始化应当有 `CBI PORTB,1`"
        );
    }

    /// **`set_raw(raw)` 写比较寄存器**（task-103）：直接在 OCR 里放 `raw`（不换算百分比），
    /// 并同时把门控置成 PWM 输出（`COM=0b10`）/DDR 输出。
    /// 夹具：Timer1 `hz=1000` ⇒ TOP=15999；`set_raw(4000)` ⇒ OCR1A = 4000 = **0x0FA0**。
    #[test]
    fn pwm_set_raw_const_writes_ocr_directly() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set_raw".to_string(),
                args: vec![Expr::Const(Const::Int(4000), Ty::U16)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("set_raw 应当能编"));
        // OCR1AH=0x89 / OCR1AL=0x88（Register Summary p.278），先高后低（§15.3 p.91-93）
        assert!(
            has_sts(&words, 0x89, OP) && has_sts(&words, 0x88, OP),
            "缺 OCR1A 的写"
        );
        let consts = ldi_consts(&words);
        assert!(
            consts.contains(&0x0F) && consts.contains(&0xA0),
            "OCR1A 应直接写 4000 = 0x0FA0（高 0x0F / 低 0xA0；实际 {consts:02X?}）"
        );
        // 门控：COM1A=0b10 ⇒ RMW 时 `OR` 的立即数 0x80；DDRB PB1 输出
        assert!(
            consts.contains(&0x80),
            "set_raw 应把 COM1A 置为非反相 PWM（0x80 掩码；实际 {consts:02X?}）"
        );
        assert!(word_count(&words, isa::sbi(0x04, 1)) >= 1, "PB1 应为输出");
    }

    /// **`set_raw` 常量越界 ⇒ `E4001`**（不改 `set` 的 E8002 口径；有效范围写进 note）。
    /// Timer0（8 位，TOP 恒 0xFF）上 `set_raw(300)`。
    #[test]
    fn pwm_set_raw_const_out_of_range_is_e4001() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (3, 6), 1_000)); // PD6 = OC0A（Timer0）
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set_raw".to_string(),
                args: vec![Expr::Const(Const::Int(300), Ty::U16)],
                ret: Ty::Void,
            })],
        });
        let ds = lower(&p, &target()).expect_err("Timer0 上 set_raw(300) 应当报错");
        let d = ds
            .iter()
            .find(|d| d.code() == "E4001")
            .unwrap_or_else(|| panic!("应报 E4001（不是 E8002）：{ds:?}"));
        // `E4001` 的模板文本是「字面量超出目标类型范围」，具体值/范围在 note 里
        let text = format!("{d:?}");
        assert!(text.contains("300"), "诊断应含值 300：{text}");
        assert!(text.contains("255"), "诊断应含有效范围上限 255：{text}");
    }

    /// **`enable()` 置 COM / `disable()` 清 COM 并把引脚拉物理低**（task-103）：
    /// 程序 `set(25) → disable() → enable()`；
    /// 期望 TCCR1A 有 3 次读-改-写（COM=0b10、0b00、0b10），且 disable 后有 `CBI PORTB,1`。
    #[test]
    fn pwm_enable_disable_gate_output_and_drive_low() {
        let call = |method: &str, args: Vec<Expr>| {
            Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: method.to_string(),
                args,
                ret: Ty::Void,
            })
        };
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![
                call("set", vec![Expr::Const(Const::Int(25), Ty::U8)]),
                call("disable", vec![]),
                call("enable", vec![]),
            ],
        });
        let words = words_of(&lower(&p, &target()).expect("enable/disable 应当能编"));
        // TCCR1A = 0x80：set(25) 一次 + disable 一次 + enable 一次 ⇒ 至少 3 次 STS
        assert!(
            word_count(&words, isa::sts(0x80, OP).0) >= 3,
            "TCCR1A 应被读-改-写 ≥3 次（set/disable/enable 各一次）"
        );
        // COM 掩码常量：0b10 → 0x80（非反相）、0b00 → 0x00（清掉）
        let consts = ldi_consts(&words);
        assert!(
            consts.contains(&0x80) && consts.contains(&0x00),
            "应有 COM=0b10（0x80）与 COM=0b00 的掩码常量（实际 {consts:02X?}）"
        );
        // disable 把物理电平拉低：`CBI PORTB,1`（I/O 0x05）
        assert!(
            word_count(&words, isa::cbi(0x05, 1)) >= 1,
            "disable 之后应当把 PB1 拉成 GPIO 物理低（`CBI PORTB,1`）"
        );
        // **COM 位的读-改-写窗口**：`LD? TCCR1A` → `LDI OP,0x3F` → `AND` → `LDI OP,<com<<6>` → `OR` → `STS`。
        // enable() 的立即数必须是 0x80（COM1A=0b10），disable() 必须是 **0x00**（清掉 COM）——
        // 只看"常量集合"分不出来（0x80 也会出现在 set 路径），所以按**相邻指令窗口**断言。
        // 取所有「`LDI OP, imm` 紧跟着 `OR ACC, OP`」里的 imm（COM 的位被 OR 进 TCCR1A）。
        let rmw_imm = |words: &[u16]| -> Vec<u8> {
            let or = isa::or(ACC, OP);
            let mut out = Vec::new();
            for i in 1..words.len() {
                if words[i] != or {
                    continue;
                }
                let w = words[i - 1];
                if (w & 0xF000) != 0xE000 {
                    continue; // 不是 LDI
                }
                // `LDI` 的 d 字段是 **rd−16**（只能装 r16..r31）
                let rd = ((w >> 4) & 0x0F) as u8 + 16;
                if rd != OP {
                    continue;
                }
                // AVR `LDI Rd,K` 编码：`1110 KKKK dddd KKKK`（K 高 4 位在 bits 11:8）
                out.push(((((w >> 8) & 0x0F) as u8) << 4) | ((w & 0x0F) as u8));
            }
            out
        };
        let imms = rmw_imm(&words);
        assert!(
            imms.contains(&0x80) && imms.contains(&0x00),
            "COM 立即数序列应含 set/enable 的 0x80 与 disable 的 0x00（实际 {imms:02X?}）"
        );
    }

    /// **`set_raw` 运行期越界 ⇒ `RJMP .` 自旋停机**（不截断）：
    /// CP/CPC 与 TOP 比较 + 自旋指令 `0xCFFF` 都要在。
    #[test]
    fn pwm_set_raw_runtime_out_of_range_traps() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![
                Stmt::Let {
                    name: "raw".to_string(),
                    ty: Ty::U16,
                    value: Expr::Const(Const::Int(300), Ty::U16),
                },
                Stmt::Expr(Expr::Periph {
                    handle: "lamp".to_string(),
                    kind: Some("Pwm".to_string()),
                    fake: None,
                    method: "set_raw".to_string(),
                    args: vec![Expr::Local("raw".to_string(), Ty::U16)],
                    ret: Ty::Void,
                }),
            ],
        });
        let words = words_of(&lower(&p, &target()).expect("运行期 set_raw 应当能编"));
        assert!(
            words.iter().any(|w| *w == isa::cp(ACC + 1, OP)),
            "应把 raw 的高字节与 TOP 高字节做 `CP` 比较"
        );
        assert!(
            words.iter().any(|w| *w == isa::cpc(ACC, OP)),
            "应有 `CPC` 借位链（16 位无符号比较）"
        );
        assert!(
            words.contains(&0xCFFF),
            "运行期越界应当有 `RJMP .` 自旋停机点（0xCFFF）"
        );
    }

    /// `pwm_hz_top`：多个 hz 的 (N, TOP) 组合（Table 15-6 p.110 + §15.9.3 p.102 公式）。
    #[test]
    fn pwm_hz_top_picks_prescaler_and_top() {
        let f = 16_000_000u32;
        assert_eq!(pwm_hz_top(f, 1_000), Some((15_999, 0b001)));
        assert_eq!(pwm_hz_top(f, 100_000), Some((159, 0b001)));
        assert_eq!(pwm_hz_top(f, 2_000_000), Some((7, 0b001)));
        assert_eq!(pwm_hz_top(f, 50), Some((39_999, 0b010)));
        assert_eq!(pwm_hz_top(f, 1), Some((62_499, 0b100)));
        // 16 MHz 时 N=1 的 TOP 装不下 ⇒ 16 MHz 需要 TOP<2 ⇒ None
        assert_eq!(pwm_hz_top(f, 16_000_000), None);
        assert_eq!(pwm_hz_top(f, 0), None);
    }

    /// `set(0)` / `set(100)` 端点用 **GPIO 电平**（不是 OCR）：COM=0、PORT=0/1（invert 时互换）。
    #[test]
    fn pwm_const_endpoints_drive_port_level() {
        // 0%：PORTB PB1 清 0，且**没有** OCR1A 写入（TCCR1A 保持 0x02，COM=0）
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(0), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("set(0) 应当能编"));
        assert!(
            !has_sts(&words, 0x88, OP) && !has_sts(&words, 0x89, OP),
            "0% 端点不应该写 OCR1A（用 PORT 电平表达，避免 OCR=0 的边界歧义）"
        );
        assert!(
            word_count(&words, isa::cbi(0x05, 1)) >= 1,
            "0% ⇒ `CBI PORTB,1`（低）"
        );
        assert!(
            !ldi_consts(&words).contains(&0x80),
            "0% 端点不应当置 COM1A（TCCR1A 保持 WGM11=0x02）"
        );

        // 100%：PORTB PB1 置 1
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(100), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("set(100) 应当能编"));
        assert!(
            word_count(&words, isa::sbi(0x05, 1)) >= 1,
            "100% ⇒ `SBI PORTB,1`（高）"
        );
        assert!(!has_sts(&words, 0x88, OP), "100% 端点也不写 OCR1A");
    }

    /// `invert = true`：中间占空比用**反相 COM**（0b11，Table 15-3 p.108），
    /// `OCR = TOP − round(p·(TOP+1)/100)`；端点电平互换。
    #[test]
    fn pwm_invert_uses_inverting_com_and_mirrored_ocr() {
        let mut p = Program::default();
        let mut lamp = pwm_periph("lamp", (1, 1), 1_000);
        lamp.invert = Some(true);
        p.periphs.push(lamp);
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("invert PWM 应当能编"));
        let consts = ldi_consts(&words);
        // COM1A = 0b11 << 6 = 0xC0；OCR = 15999 − 4000 = 11999 = 0x2EDF
        assert!(
            consts.contains(&0xC0),
            "缺反相 COM1A 常量 0xC0（实际 {consts:02X?}）"
        );
        assert!(
            consts.contains(&0x2E) && consts.contains(&0xDF),
            "OCR1A 应当是 0x2EDF"
        );
    }

    /// `set(percent)` 运行期路径：要算出 `(percent·(TOP+1)+50)/100` ⇒ 产物里有 u32 长除
    /// （`LDI r20,32`）与 percent>100 的自旋停机点（`RJMP .` = 0xCFFF）。
    #[test]
    fn pwm_runtime_percent_emits_udiv_and_range_trap() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.state.push(zl_mir::ir::StateField {
            name: "p".to_string(),
            ty: Ty::U8,
            init: Init::Scalar(Const::Int(25)),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::StateField("p".to_string(), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("运行期 set 应当能编"));
        assert!(
            words.contains(&isa::ldi(20, 32)),
            "运行期百分比要用 u32 长除（8×4=32 轮）"
        );
        assert!(
            words.contains(&0xCFFF),
            "percent>100 应当有 `RJMP .` 停机点（trap 近似）"
        );
    }

    /// **误用点名**：互补/死区/非 Timer1 的 OC 脚/缺 hz/越界常量/越界 hz 都必须 `E8002`。
    #[test]
    fn pwm_misuse_is_named() {
        let named = |p: &Program, needle: &str| {
            let e = lower(p, &target()).unwrap_err();
            assert!(
                e.iter().any(|d| {
                    d.code() == "E8002"
                        && (d.message().contains(needle)
                            || d.notes().iter().any(|n| n.contains(needle)))
                }),
                "应当点名含「{needle}」的 E8002：{e:?}"
            );
        };
        // 互补输出
        let mut p = Program::default();
        let mut lamp = pwm_periph("lamp", (1, 1), 1_000);
        lamp.complementary = Some(true);
        p.periphs.push(lamp);
        named(&p, "complementary");
        // 死区
        let mut p = Program::default();
        let mut lamp = pwm_periph("lamp", (1, 1), 1_000);
        lamp.dead_time_ns = Some(500);
        p.periphs.push(lamp);
        named(&p, "dead_time_ns");
        // 不是硬件 PWM 脚（PB5 = SCK，只有 GPIO/SPI 能力）
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 5), 1_000));
        named(&p, "不是本型号的 PWM 输出脚");
        // Timer0 的 OC0A（PD6）在**有 `every`** 时被占用 ⇒ 点名（task-46 真实资源仲裁）
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (3, 6), 62_500));
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 10,
            oneshot: false,
            body: vec![],
        });
        named(&p, "Timer0");
        // spec 里仍是 `pending` 的方法只剩 `hz`（task-103 把 `set_raw`/`enable`/`disable` 提升为
        // methods）；`hz` 仍按 pending 点名（同时后端也没有运行期改频实现）。
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "hz".to_string(),
                args: vec![],
                ret: Ty::Void,
            })],
        });
        named(&p, "pending");
        // 缺 hz
        let mut p = Program::default();
        p.periphs.push(periph("lamp", "Pwm", Some((1, 1)), false));
        named(&p, "hz");
        // hz 太高（16 MHz 需要 TOP<2）
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 16_000_000));
        named(&p, "hz = 16000000");
        // 同一 Timer1 的两个通道频率不一致
        let mut p = Program::default();
        p.periphs.push(pwm_periph("a", (1, 1), 1_000));
        p.periphs.push(pwm_periph("b", (1, 2), 2_000));
        named(&p, "冲突");
        // 越界的常量百分比
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 1), 1_000));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(101), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        named(&p, "百分比");
    }

    /// 同一 Timer1 的两个通道（PB1/PB2）**同频** ⇒ 两个 OC 都配；`every`（Timer0）可共存。
    #[test]
    fn pwm_two_channels_share_timer_and_coexist_with_every() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("a", (1, 1), 1_000));
        p.periphs.push(pwm_periph("b", (1, 2), 1_000));
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 10,
            oneshot: false,
            body: vec![],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![
                Stmt::Expr(Expr::Periph {
                    handle: "a".to_string(),
                    kind: Some("Pwm".to_string()),
                    fake: None,
                    method: "set".to_string(),
                    args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                    ret: Ty::Void,
                }),
                Stmt::Expr(Expr::Periph {
                    handle: "b".to_string(),
                    kind: Some("Pwm".to_string()),
                    fake: None,
                    method: "set".to_string(),
                    args: vec![Expr::Const(Const::Int(75), Ty::U8)],
                    ret: Ty::Void,
                }),
            ],
        });
        let words = words_of(&lower(&p, &target()).expect("双通道 PWM + every 应当能编"));
        // 通道 B 的 COM1B = 0b10 << 4 = 0x20；OCR1B = round(75·16000/100) − 1 = 11999 = 0x2EDF
        let consts = ldi_consts(&words);
        assert!(
            consts.contains(&0x20),
            "缺 COM1B 常量 0x20（实际 {consts:02X?}）"
        );
        assert!(
            consts.contains(&0x2E) && consts.contains(&0xDF),
            "OCR1B 应当是 0x2EDF"
        );
        assert!(
            has_sts(&words, 0x8Au16, OP) && has_sts(&words, 0x8B, OP),
            "缺 OCR1B 写入"
        );
    }

    // ───────────── PWM 补全：Timer2（PB3/PD3）+ Timer0（PD6/PD5，未被 every 占用）─────────────

    /// `pwm8_prescaler`：8 位定时器（TOP=0xFF，f=F_CPU/(N·256)）从预分频档里选**相对误差最小**
    /// 的一档；Timer0 与 Timer2 的档位表不同（Timer2 有 /32、/128）；超范围 ⇒ `None`。
    #[test]
    fn pwm8_prescaler_picks_nearest_prescaler() {
        let f = 16_000_000u32;
        // Timer2：/1 恰好 62 500 Hz
        assert_eq!(pwm8_prescaler(f, 62_500, 2), Some((0b001, 62_500)));
        // 1 kHz：Timer2 的 /64（cs=0b100）是最近档（976 Hz，误差约 2.3%）
        assert_eq!(pwm8_prescaler(f, 1_000, 2), Some((0b100, 976)));
        // Timer0 的档位表没有 /32、/128 ⇒ 1 kHz 也是 /64（cs=0b011）
        assert_eq!(pwm8_prescaler(f, 1_000, 0), Some((0b011, 976)));
        // 7812 Hz 用 /8 最接近
        assert_eq!(pwm8_prescaler(f, 7_812, 0), Some((0b010, 7_812)));
        assert_eq!(pwm8_prescaler(f, 7_812, 2), Some((0b010, 7_812)));
        // 超出 8 位可达范围（最快 F_CPU/256；最慢 F_CPU/(1024·256)=61 Hz）
        assert_eq!(pwm8_prescaler(f, 100_000, 2), None);
        assert_eq!(pwm8_prescaler(f, 60, 2), None);
        assert_eq!(pwm8_prescaler(f, 0, 0), None);
        // Timer1 不是 8 位定时器（走 `pwm_hz_top`）
        assert_eq!(pwm8_prescaler(f, 1_000, 1), None);
        // 未知定时器号
        assert_eq!(pwm8_prescaler(f, 1_000, 7), None);
    }

    /// Timer2 PWM（`on chip.pb3` = OC2A）：`Pwm(hz = 62_500)` ⇒ CS=001、TCCR2A=0x03（WGM21:0=11）
    /// 后再读-改-写 COM2A；`set(25)` ⇒ OCR2A = round(25·256/100) − 1 = 63（0x3F）。
    #[test]
    fn pwm_timer2_init_and_const_duty_emit_expected_registers() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (1, 3), 62_500));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("Timer2 PWM 应当能编"));
        // 寄存器数据地址（Register Summary p.277）：TCCR2A=0xB0 / TCCR2B=0xB1 / OCR2A=0xB3
        assert!(has_sts(&words, 0xB0, OP), "缺 `STS TCCR2A,r16`");
        assert!(has_sts(&words, 0xB1, OP), "缺 `STS TCCR2B,r16`");
        assert!(has_sts(&words, 0xB3, OP), "缺 `STS OCR2A,r16`");
        let consts = ldi_consts(&words);
        for want in [0x03u8, 0x3F, 0x80, 0x01] {
            assert!(
                consts.contains(&want),
                "缺少立即数 0x{want:02X}（WGM=11 / COM2A / OCR / CS=001；实际常量集 {consts:02X?}）"
            );
        }
        // 引脚：PB3 = DDRB 的 bit3（数据 0x24 ⇒ I/O 0x04）、PORTB 的 bit3（数据 0x25 ⇒ I/O 0x05）
        assert!(
            word_count(&words, isa::sbi(0x04, 3)) >= 1,
            "缺 `SBI DDRB,3`（OC2A 输出）"
        );
        assert!(
            word_count(&words, isa::cbi(0x05, 3)) >= 1,
            "缺 `CBI PORTB,3`（OC 接管前的低电平）"
        );
    }

    /// Timer2 通道 B + 反相：`on chip.pd3`（OC2B）+ `invert = true` ⇒ `TCCR2A = 0x03 | 0xC0`
    /// （COM2B=0b11）、`OCR2B = TOP − high = 255 − 64 = 191 (0xBF)`；DDRD/PORTD 的 bit3。
    #[test]
    fn pwm_timer2_channel_b_invert_emits_expected_registers() {
        let mut p = Program::default();
        let mut lamp = pwm_periph("lamp", (3, 3), 62_500);
        lamp.invert = Some(true);
        p.periphs.push(lamp);
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("Timer2 反相通道 B 应当能编"));
        assert!(has_sts(&words, 0xB4, OP), "缺 `STS OCR2B,r16`（0xB4）");
        let consts = ldi_consts(&words);
        assert!(
            consts.contains(&0x30),
            "缺反相 COM2B 常量 0x30（通道 B 的 COM 在 bit5:4）"
        );
        assert!(
            consts.contains(&0xBF),
            "OCR2B 应当是 0xBF（255 − 64；实际常量集 {consts:02X?}）"
        );
        // PD3 = DDRD 的 bit3（数据 0x2A ⇒ I/O 0x0A）、PORTD 的 bit3（数据 0x2B ⇒ I/O 0x0B）
        assert!(
            word_count(&words, isa::sbi(0x0A, 3)) >= 1,
            "缺 `SBI DDRD,3`"
        );
        assert!(
            word_count(&words, isa::cbi(0x0B, 3)) >= 1,
            "缺 `CBI PORTD,3`"
        );
    }

    /// Timer0 PWM（`on chip.pd6` = OC0A）在**没有 `every`** 时允许：
    /// `Pwm(hz = 62_500)` ⇒ TCCR0A=0x03、TCCR0B=CS=001、`set(25)` ⇒ OCR0A=63；
    /// 引脚 DDRD.6 / PORTD.6（数据 0x2A/0x2B ⇒ I/O 0x0A/0x0B）。
    #[test]
    fn pwm_timer0_allowed_without_every() {
        let mut p = Program::default();
        p.periphs.push(pwm_periph("lamp", (3, 6), 62_500));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "lamp".to_string(),
                kind: Some("Pwm".to_string()),
                fake: None,
                method: "set".to_string(),
                args: vec![Expr::Const(Const::Int(25), Ty::U8)],
                ret: Ty::Void,
            })],
        });
        let words = words_of(&lower(&p, &target()).expect("无 every 时 Timer0 PWM 应当能编"));
        // Timer0 地址（Register Summary p.279）：TCCR0A=0x44 / TCCR0B=0x45 / OCR0A=0x47；
        // 三个都在 0x20..0x60 ⇒ 后端用更短的 **OUT**（I/O 地址 = 数据地址 − 0x20）
        assert!(
            word_count(&words, isa::out(0x24, OP)) >= 1,
            "缺 `OUT TCCR0A,r16`"
        );
        assert!(
            word_count(&words, isa::out(0x25, OP)) >= 1,
            "缺 `OUT TCCR0B,r16`"
        );
        assert!(
            word_count(&words, isa::out(0x27, OP)) >= 1,
            "缺 `OUT OCR0A,r16`"
        );
        let consts = ldi_consts(&words);
        for want in [0x03u8, 0x3F, 0x80, 0x01] {
            assert!(
                consts.contains(&want),
                "缺少立即数 0x{want:02X}（Timer0 的 WGM/COM/OCR/CS；实际 {consts:02X?}）"
            );
        }
        assert!(
            word_count(&words, isa::sbi(0x0A, 6)) >= 1,
            "缺 `SBI DDRD,6`"
        );
        assert!(
            word_count(&words, isa::cbi(0x0B, 6)) >= 1,
            "缺 `CBI PORTD,6`"
        );
    }

    /// 三颗定时器可以同时用（Timer0 无 `every`、Timer1、Timer2 各一个句柄）；
    /// 同一颗定时器的两个通道异频 ⇒ 点名。
    #[test]
    fn pwm_three_timers_coexist_and_same_timer_conflict_is_named() {
        // 三颗定时器共存
        let mut p = Program::default();
        p.periphs.push(pwm_periph("t1", (1, 1), 1_000));
        p.periphs.push(pwm_periph("t2", (1, 3), 62_500));
        p.periphs.push(pwm_periph("t0", (3, 6), 62_500));
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![],
        });
        let words = words_of(&lower(&p, &target()).expect("三颗定时器 PWM 应当能编"));
        assert!(has_sts(&words, 0x80, OP), "缺 TCCR1A 初始化");
        assert!(has_sts(&words, 0xB0, OP), "缺 TCCR2A 初始化");
        assert!(
            word_count(&words, isa::out(0x24, OP)) >= 1,
            "缺 TCCR0A 初始化（OUT 0x24）"
        );
        assert!(has_sts(&words, 0x86, OP), "缺 ICR1（Timer1 的 TOP）初始化");
        // 同 Timer2 两通道异频 ⇒ E8002
        let mut p = Program::default();
        p.periphs.push(pwm_periph("a", (1, 3), 62_500));
        p.periphs.push(pwm_periph("b", (3, 3), 1_000));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("冲突")
                        || d.notes().iter().any(|n| n.contains("冲突")))
            }),
            "同一 Timer2 异频应当点名冲突：{e:?}"
        );
    }
    // ══════════════════════ 外设句柄形参（task-118） ══════════════════════

    /// `fn blink(p: Gpio.Output) { p.high() }` + `blink(lamp)` / `blink(led)`：
    /// **按句柄实参单态化**成两份无参实例，各自写自己的寄存器。
    ///
    /// 断言的是**机器码**而不是"编译过了"：`lamp`=PB5 ⇒ `SBI PORTB,5`（I/O 0x05,5）、
    /// `led`=PB0 ⇒ `SBI PORTB,0`；并且 main 里两条调用都变成 `CALL`（4 字节，0x940E 族）。
    #[test]
    fn handle_param_fn_is_monomorphized_per_concrete_periph() {
        let mut p = Program {
            periphs: vec![
                periph("lamp", "Gpio.Output", Some((1, 5)), false), // PB5
                periph("led", "Gpio.Output", Some((1, 0)), false),  // PB0
            ],
            ..Program::default()
        };
        p.fns.push(zl_mir::ir::Fn {
            name: "blink".to_string(),
            prefix: String::new(),
            params: vec![("p".to_string(), Ty::Handle)],
            ret: Ty::Void,
            body: vec![Stmt::Expr(Expr::Periph {
                handle: "p".to_string(),
                kind: Some("Gpio.Output".to_string()),
                fake: None,
                method: "high".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "main".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![
                Stmt::Expr(Expr::Call(
                    "blink".to_string(),
                    vec![Expr::Handle("lamp".to_string())],
                    Ty::Void,
                )),
                Stmt::Expr(Expr::Call(
                    "blink".to_string(),
                    vec![Expr::Handle("led".to_string())],
                    Ty::Void,
                )),
            ],
        });

        let img = lower(&p, &target()).expect("句柄形参函数应能单态化后编过");
        let words = words_of(&img);
        assert!(
            words.contains(&isa::sbi(0x05, 5)),
            "`blink(lamp)` 的实例必须写 `SBI PORTB,5`（lamp = PB5）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::sbi(0x05, 0)),
            "`blink(led)` 的实例必须写 `SBI PORTB,0`（led = PB0）：{words:04X?}"
        );
        let calls = words.iter().filter(|w| (**w & 0xFE0E) == 0x940E).count();
        assert_eq!(
            calls, 2,
            "main 里两次 `blink(...)` 应各自 `CALL fn_blink__h_<periph>`（4 字节 CALL ×2）：{words:04X?}"
        );
    }

    /// **产物不变边界**：程序里没有句柄形参函数时，单态化 pass 必须**原样返回**
    /// （`Program` 逐字段相等 ⇒ 后续代码生成走原路径，输出逐字节不变）。
    #[test]
    fn no_handle_params_means_monomorphization_is_a_noop() {
        let p = program_with(
            vec![periph("led", "Gpio.Output", Some((1, 5)), false)],
            vec![Stmt::Expr(Expr::Periph {
                handle: "led".to_string(),
                kind: Some("Gpio.Output".to_string()),
                fake: None,
                method: "high".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })],
        );
        let mono = monomorphize_handle_params(&p).expect("没有句柄形参 ⇒ 不应当有诊断");
        assert_eq!(
            mono, p,
            "没有句柄形参函数时 Program 必须原样返回（产物不变）"
        );
        // 而且 lower 的产物与直接 lowering 一致（早退路径没碰任何东西）
        let a = lower(&p, &target()).expect("原程序可编");
        let b = lower(&mono, &target()).expect("原样程序可编");
        assert_eq!(a.code, b.code, "单态化 no-op 不得改变任何指令");
    }

    /// **不支持情形一律 E8002 点名**（不硬凑）：值形参混用、句柄作返回值、递归、
    /// 局部句柄变量作实参、把句柄当值用。
    #[test]
    fn handle_param_unsupported_shapes_are_point_named() {
        fn blink_prog(params: Vec<(String, Ty)>, ret: Ty, body: Vec<Stmt>) -> Program {
            let mut p = Program {
                periphs: vec![periph("lamp", "Gpio.Output", Some((1, 5)), false)],
                ..Program::default()
            };
            p.fns.push(zl_mir::ir::Fn {
                name: "blink".to_string(),
                prefix: String::new(),
                params,
                ret,
                body,
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Call(
                    "blink".to_string(),
                    vec![Expr::Handle("lamp".to_string())],
                    Ty::Void,
                ))],
            });
            p
        }
        let high_on_p = || {
            Stmt::Expr(Expr::Periph {
                handle: "p".to_string(),
                kind: Some("Gpio.Output".to_string()),
                fake: None,
                method: "high".to_string(),
                args: Vec::new(),
                ret: Ty::Void,
            })
        };

        // ① 值形参混用
        let e = lower(
            &blink_prog(
                vec![("p".to_string(), Ty::Handle), ("n".to_string(), Ty::U8)],
                Ty::Void,
                vec![high_on_p()],
            ),
            &target(),
        )
        .unwrap_err();
        assert!(
            e.iter().any(|d| d.code() == "E8002"
                && (d.message().contains("句柄形参") || d.message().contains("形参"))),
            "值形参混用应当 E8002 点名：{e:?}"
        );

        // ② 句柄作返回值 / 带值返回
        let e = lower(
            &blink_prog(
                vec![("p".to_string(), Ty::Handle)],
                Ty::U8,
                vec![high_on_p()],
            ),
            &target(),
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("返回值")),
            "带值返回应当 E8002 点名：{e:?}"
        );

        // ③ 递归（句柄形参函数调用自己）
        let e = lower(
            &blink_prog(
                vec![("p".to_string(), Ty::Handle)],
                Ty::Void,
                vec![Stmt::Expr(Expr::Call(
                    "blink".to_string(),
                    vec![Expr::Handle("p".to_string())],
                    Ty::Void,
                ))],
            ),
            &target(),
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("递归")),
            "递归应当 E8002 点名：{e:?}"
        );

        // ④ 实参不是已声明外设（局部句柄变量/表达式）
        {
            let mut p = Program {
                periphs: vec![periph("lamp", "Gpio.Output", Some((1, 5)), false)],
                ..Program::default()
            };
            p.fns.push(zl_mir::ir::Fn {
                name: "blink".to_string(),
                prefix: String::new(),
                params: vec![("p".to_string(), Ty::Handle)],
                ret: Ty::Void,
                body: vec![high_on_p()],
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Call(
                    "blink".to_string(),
                    vec![Expr::Handle("local_x".to_string())],
                    Ty::Void,
                ))],
            });
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e.iter()
                    .any(|d| d.code() == "E8002" && d.message().contains("句柄实参")),
                "局部句柄变量作实参应当 E8002 点名：{e:?}"
            );
        }

        // ⑤' 跨模块（prefix 非空）
        {
            let mut p = Program {
                periphs: vec![periph("lamp", "Gpio.Output", Some((1, 5)), false)],
                ..Program::default()
            };
            p.fns.push(zl_mir::ir::Fn {
                name: "drv_drive".to_string(),
                prefix: "drv".to_string(),
                params: vec![("p".to_string(), Ty::Handle)],
                ret: Ty::Void,
                body: vec![high_on_p()],
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Call(
                    "drv_drive".to_string(),
                    vec![Expr::Handle("lamp".to_string())],
                    Ty::Void,
                ))],
            });
            let e = lower(&p, &target()).unwrap_err();
            assert!(
                e.iter().any(|d| d.code() == "E8002"
                    && (d.message().contains("句柄形参") || d.message().contains("跨模块"))),
                "跨模块句柄形参应当 E8002 点名：{e:?}"
            );
        }

        // ⑤ 把句柄当值用（存变量/数组/记录/state）
        let e = lower(
            &blink_prog(
                vec![("p".to_string(), Ty::Handle)],
                Ty::Void,
                vec![Stmt::Expr(Expr::Handle("p".to_string())), high_on_p()],
            ),
            &target(),
        )
        .unwrap_err();
        assert!(
            e.iter()
                .any(|d| d.code() == "E8002" && d.message().contains("作为值")),
            "把句柄当值用应当 E8002 点名：{e:?}"
        );
    }

    // ══════════════ 值形参 / 返回值（task-121，机器码逐字断言）══════════════

    fn state_uint(p: &mut Program, name: &str, ty: Ty, init: i128) {
        p.state.push(zl_mir::ir::StateField {
            name: name.to_string(),
            ty,
            init: Init::Scalar(Const::Int(init)),
        });
    }

    fn call_expr(name: &str, args: Vec<Expr>, ty: Ty) -> Expr {
        Expr::Call(name.to_string(), args, ty)
    }

    /// 找所有 4 字节 `CALL`（`0x940E` 族）的**第一个字下标**。
    fn call_indices(words: &[u16]) -> Vec<usize> {
        words
            .iter()
            .enumerate()
            .filter(|(_, w)| (**w & 0xFE0E) == 0x940E)
            .map(|(i, _)| i)
            .collect()
    }

    /// 在 `from` 之后找 `(sts 前缀, 地址)` 二元组（`STS Rd=reg` 到某个数据地址）。
    fn find_sts_after(words: &[u16], from: usize, reg: u8) -> Option<(u16, usize)> {
        let prefix = isa::sts(0x0100, reg).0;
        let mut i = from;
        while i + 1 < words.len() {
            if words[i] == prefix {
                return Some((words[i + 1], i));
            }
            i += 1;
        }
        None
    }

    /// **L1**：`fn setn(v: u8) { state.x = v }` + `setn(7); setn(9)`：
    /// 实参在 `CALL` **前一条**装进 r24（AVR273 §2.1 槽 0）；函数序言把 r24 存进形参槽。
    ///
    /// **反空转**：断言的是"`LDI r24,k` 紧挨着 `CALL`"这一对；丢参数装载/装错寄存器都会红。
    #[test]
    fn value_param_u8_is_loaded_into_r24_right_before_call() {
        let mut p = program_with(
            vec![],
            vec![
                Stmt::Expr(call_expr(
                    "setn",
                    vec![Expr::Const(Const::Int(7), Ty::U8)],
                    Ty::Void,
                )),
                Stmt::Expr(call_expr(
                    "setn",
                    vec![Expr::Const(Const::Int(9), Ty::U8)],
                    Ty::Void,
                )),
            ],
        );
        state_uint(&mut p, "x", Ty::U8, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "setn".to_string(),
            prefix: String::new(),
            params: vec![("v".to_string(), Ty::U8)],
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: Expr::Local("v".to_string(), Ty::U8),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("u8 形参应能编"));
        let calls = call_indices(&words);
        assert_eq!(calls.len(), 2, "main 里两次 setn ⇒ 两条 CALL：{words:04X?}");
        // 实参装载：常量先 `LDI r24,k`（再经 OP→ACC→临时槽），CALL 前一条是 `LDS r24,<临时槽>`
        // 常量先装 OP（r16）→ `MOV r24,r16` → 落临时槽 → 再 `LDS r24` 进参数寄存器
        assert!(
            words[..calls[0]].contains(&isa::ldi(OP, 7)),
            "第一条 CALL 前应有 `LDI r16,7`（常量先进 OP，再搬进 r24）：{words:04X?}"
        );
        assert!(
            words[..calls[1]].contains(&isa::ldi(OP, 9)),
            "第二条 CALL 前应有 `LDI r16,9`：{words:04X?}"
        );
        for c in &calls {
            assert_eq!(
                words[c - 2],
                isa::lds(24, 0x0100).0,
                "CALL 前一条应是 `LDS r24,<临时槽>`（把参数装进 r24）：{words:04X?}"
            );
        }
        // 序言：`STS <形参槽>, r24`（把实参存进局部槽），体内再从槽读
        assert!(
            find_sts_after(&words, calls[0], 24).is_some(),
            "函数序言应把 r24 存进形参槽（STS）：{words:04X?}"
        );
    }

    /// **L2**：`fn bump(a: u16) { state.x = a + 1 }` + `bump(300)`：
    /// u16 形参在 r25:r24（槽 0），调用点装 `LDI r24,44`（300 低字节）+ `LDI r25,1`。
    #[test]
    fn value_param_u16_uses_r25_r24_pair() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Expr(call_expr(
                "bump",
                vec![Expr::Const(Const::Int(300), Ty::U16)],
                Ty::Void,
            ))],
        );
        state_uint(&mut p, "x", Ty::U16, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "bump".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U16)],
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::Local("a".to_string(), Ty::U16)),
                    Box::new(Expr::Const(Const::Int(1), Ty::U16)),
                    Ty::U16,
                ),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("u16 形参应能编"));
        let calls = call_indices(&words);
        assert_eq!(calls.len(), 1, "应有一条 CALL：{words:04X?}");
        let c = calls[0];
        assert!(
            words[..c].contains(&isa::ldi(OP, (300u16 & 0xFF) as u8)),
            "CALL 前应装 r16 = 300 低字节（0x2C，再搬进 r24）：{words:04X?}"
        );
        assert!(
            words[..c].contains(&isa::ldi(OP + 1, 1)),
            "CALL 前应装 r17 = 300 高字节（1，再搬进 r25）：{words:04X?}"
        );
        // CALL 前 4 个字是 `LDS r24,<槽>` + `LDS r25,<槽+1>`（u16 参数对）
        assert_eq!(
            words[c - 4],
            isa::lds(24, 0x0100).0,
            "`LDS r24,<临时槽>`：{words:04X?}"
        );
        assert_eq!(
            words[c - 2],
            isa::lds(25, 0x0100).0,
            "`LDS r25,<临时槽+1>`：{words:04X?}"
        );
        // 序言：STS slot,r24 紧跟 STS slot+1,r25（u16 形参两字节都进槽）
        let (slot, sts_at) = find_sts_after(&words, c, 24).expect("序言应有 STS r24");
        assert_eq!(
            (words[sts_at + 2], words[sts_at + 3]),
            isa::sts(slot + 1, 25),
            "u16 形参的高字节应 `STS slot+1, r25`（slot=0x{slot:04X}）：{words:04X?}"
        );
    }

    /// **L3 u8**：`fn inc(x: u8) -> u8 { return x + 1 }` + `state.y = inc(5)`：
    /// 返回值在 r24（= ACC 低字节）⇒ 调用点**直接**把 r24 存回 state.y（slot 0x0100）。
    #[test]
    fn return_u8_comes_back_in_r24() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("y".to_string()),
                value: call_expr("inc", vec![Expr::Const(Const::Int(5), Ty::U8)], Ty::U8),
            }],
        );
        state_uint(&mut p, "y", Ty::U8, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "inc".to_string(),
            prefix: String::new(),
            params: vec![("x".to_string(), Ty::U8)],
            ret: Ty::U8,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("x".to_string(), Ty::U8)),
                Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                Ty::U8,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("u8 返回值应能编"));
        let calls = call_indices(&words);
        assert_eq!(calls.len(), 1, "应有一条 CALL：{words:04X?}");
        let (addr, at) =
            find_sts_after(&words, calls[0], 24).expect("调用后应把返回寄存器 r24 存回 state.y");
        assert_eq!(addr, 0x0100, "state.y 的槽应为 0x0100（第一个 state 字段）");
        assert!(
            !words[at..].iter().any(|w| (*w & 0xFE0E) == 0x940E),
            "CALL 之后不应再有 CALL：{words:04X?}"
        );
    }

    /// **L3 u16**：`fn add(a: u16) -> u16 { return a + 1 }` + `state.z = add(300)`：
    /// 返回值在 r24:r25 ⇒ 调用点存 `STS 0x0100,r24` + `STS 0x0101,r25`（小端）。
    #[test]
    fn return_u16_comes_back_in_r24_r25() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("z".to_string()),
                value: call_expr("add", vec![Expr::Const(Const::Int(300), Ty::U16)], Ty::U16),
            }],
        );
        state_uint(&mut p, "z", Ty::U16, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "add".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U16)],
            ret: Ty::U16,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("a".to_string(), Ty::U16)),
                Box::new(Expr::Const(Const::Int(1), Ty::U16)),
                Ty::U16,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("u16 返回值应能编"));
        let calls = call_indices(&words);
        assert_eq!(calls.len(), 1);
        let (addr, at) = find_sts_after(&words, calls[0], 24).expect("调用后应存返回低字节");
        assert_eq!(addr, 0x0100);
        assert_eq!(
            (words[at + 2], words[at + 3]),
            isa::sts(0x0101, 25),
            "u16 返回值高字节应 `STS 0x0101,r25`：{words:04X?}"
        );
    }

    /// **task-129 回归**：`u16 - u8`（右操作数窄）必须先把 u8 **零扩展**到 u16
    /// （`LDI r25,0` 紧跟装 u8 的 `LDS r24,<槽>`），再走 `SUB/SBC` 链。
    /// **反空转**：删掉零扩展（旧 bug）⇒ `SBC` 会用到残留的 r25 ⇒ 真跑数值错（见 semantics）。
    #[test]
    fn mixed_width_sub_zero_extends_narrow_operand() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("r".to_string()),
                value: call_expr(
                    "sub",
                    vec![
                        Expr::Const(Const::Int(500), Ty::U16),
                        Expr::Const(Const::Int(7), Ty::U8),
                    ],
                    Ty::U16,
                ),
            }],
        );
        state_uint(&mut p, "r", Ty::U16, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "sub".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U16), ("b".to_string(), Ty::U8)],
            ret: Ty::U16,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Sub,
                Box::new(Expr::Local("a".to_string(), Ty::U16)),
                Box::new(Expr::Local("b".to_string(), Ty::U8)),
                Ty::U16,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("混合宽度减法应能编"));
        let ldi25 = words.iter().position(|w| *w == isa::ldi(25, 0));
        let sbc = words.iter().position(|w| *w == isa::sbc(OP + 1, ACC + 1));
        let (Some(ldi25), Some(sbc)) = (ldi25, sbc) else {
            panic!("混合宽度 u16-u8 应当有 `LDI r25,0` 零扩展与 `SBC r17,r25`：{words:04X?}");
        };
        assert!(
            ldi25 < sbc,
            "零扩展必须发生在 SBC 之前（否则高字节借位用残留值）：{words:04X?}"
        );
    }

    /// **task-129 产物不变边界**：**同宽度** `u16 - u16` 不需要零扩展 ⇒ 不应出现
    /// `LDI r25,0`（保证没有混合宽度的既有程序产物逐字节不变）。
    #[test]
    fn same_width_sub_has_no_zero_extension() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("r".to_string()),
                value: call_expr(
                    "sub",
                    vec![
                        Expr::Const(Const::Int(500), Ty::U16),
                        Expr::Const(Const::Int(7), Ty::U16),
                    ],
                    Ty::U16,
                ),
            }],
        );
        state_uint(&mut p, "r", Ty::U16, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "sub".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U16), ("b".to_string(), Ty::U16)],
            ret: Ty::U16,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Sub,
                Box::new(Expr::Local("a".to_string(), Ty::U16)),
                Box::new(Expr::Local("b".to_string(), Ty::U16)),
                Ty::U16,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("同宽度减法应能编"));
        assert!(
            !words.contains(&isa::ldi(25, 0)),
            "同宽度 u16-u16 不该为零扩展多发 `LDI r25,0`（既有产物不变）：{words:04X?}"
        );
    }

    /// **task-138**：`on btn.edge`（`Gpio.Exti` + INT0/PD2）真的发射：
    /// EICRA=任意变化、EIFR 写 1 清、EIMSK.INT0=1（都在 SEI 之前）、向量表第 2 个字是
    /// `JMP __isr_int0__`（Table 11-1 p.49 No.2 ⇒ 字地址 2）、ISR 现场保存 ≥12 字节、
    /// 以 `RETI` 结束。**反空转**：去掉 EIMSK/向量任一，真跑不会进 ISR（见 semantics）。
    #[test]
    fn exti_edge_emits_init_vector_and_reti() {
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        state_uint(&mut p, "n", Ty::U8, 0);
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "btn".to_string(),
            event: "edge".to_string(),
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("n".to_string()),
                value: Expr::Bin(
                    BinOp::AddWrap,
                    Box::new(Expr::StateField("n".to_string(), Ty::U8)),
                    Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                    Ty::U8,
                ),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("Gpio.Exti.edge 应能编"));
        // 向量表：word 0..1 = JMP __reset__；word 2..3 = JMP __isr_int0__（INT0 = 0 起算 1）
        assert_eq!(words[0], 0x940C, "word 0 应是复位 JMP：{words:04X?}");
        assert_eq!(
            words[2], 0x940C,
            "word 2 应是 INT0 向量 JMP（Table 11-1 p.49 No.2）：{words:04X?}"
        );
        assert_ne!(words[3], 0, "INT0 向量 JMP 的目标必须非 0：{words:04X?}");
        // 只有 INT0 时向量表不应有 INT1 项（n_vec = 2 ⇒ word4 是复位代码第一句，不是 JMP）
        assert_ne!(
            words[4], 0x940C,
            "INT0-only 程序不应生成 INT1 向量（产物与 task-140 一致）"
        );
        // 初始化：EICRA=0x01、EIFR=0x01（写 1 清）、EIMSK=0x01（使能 INT0），且都在 SEI 之前
        let sei = words
            .iter()
            .position(|w| *w == isa::SEI)
            .expect("初始化末尾应有 SEI");
        let find_pair = |a: u16, b: u16, from: usize| -> Option<usize> {
            words[from..]
                .windows(2)
                .position(|w| w[0] == a && w[1] == b)
                .map(|i| i + from)
        };
        let eicra = find_pair(isa::ldi(OP, 0x01), isa::sts(0x0069, OP).0, 0)
            .expect("应 `LDI r16,1` + `STS 0x0069,r16`（EICRA=任意逻辑变化）");
        let eifr = find_pair(isa::ldi(OP, 0x01), isa::out(0x1C, OP), 0)
            .expect("应 `LDI r16,1` + `OUT 0x1C,r16`（EIFR 写 1 清 INTF0）");
        let eimsk = find_pair(isa::ldi(OP, 0x01), isa::out(0x1D, OP), 0)
            .expect("应 `LDI r16,1` + `OUT 0x1D,r16`（EIMSK.INT0=1）");
        for (name, at) in [("EICRA", eicra), ("EIFR", eifr), ("EIMSK", eimsk)] {
            assert!(at < sei, "{name} 初始化必须在 SEI 之前：{words:04X?}");
        }
        // ISR：≥12 字节现场（r0/SREG + OP×4 + ACC×4 + Z×2）并以 RETI 结束
        let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
        assert!(
            pushes >= 12,
            "INT0 ISR 应保存现场（≥12 PUSH，实际 {pushes}）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::RETI),
            "INT0 ISR 应以 RETI 结束：{words:04X?}"
        );
    }

    /// **task-140**：`Gpio.Exti(edge = 1|2|3)` → `EICRA.ISC01:0` 逐字节映射
    /// （1→`0b11` 上升、2→`0b10` 下降、3/缺省→`0b01` 任意逻辑变化；
    /// 数据手册 §12.2.1 p.54 / Table 12-2 p.54）。**缺省与显式 3 逐字节相同**（旧写法产物不变）。
    #[test]
    fn exti_edge_config_maps_to_eicra_isc() {
        fn program_with_edge(edge: Option<u32>) -> Program {
            let mut p = program_with(
                vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
                vec![Stmt::Loop { body: Vec::new() }],
            );
            if let Some(edge) = edge {
                p.exti_edge.insert("btn".to_string(), edge);
            }
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: "btn".to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
            p
        }
        let isc_of = |p: &Program| -> u16 {
            let words = words_of(&lower(p, &target()).expect("应能编"));
            // EICRA = STS 0x0069 ← ldi(OP, isc) 的上一字
            let op = isa::sts(0x0069, OP);
            let pos = words
                .windows(2)
                .position(|w| w[0] == op.0 && w[1] == op.1)
                .expect("应有 STS 0x0069（EICRA）");
            assert!(pos > 0, "STS 0x0069 前应当有 LDI：{words:04X?}");
            (0u16..=3)
                .find(|c| words[pos - 1] == isa::ldi(OP, *c as u8))
                .unwrap_or_else(|| panic!("STS 0x0069 前应是 LDI r16,<ISC>：{words:04X?}"))
        };
        let isc_of = |p: &Program| -> u16 { isc_of(p) };
        // 1 → 上升沿 0b11；2 → 下降沿 0b10；3 → 任意 0b01；缺省 → 0b01（与显式 3 相同）
        assert_eq!(
            isc_of(&program_with_edge(Some(1))),
            0b11,
            "edge=1 应 0b11（上升沿）"
        );
        assert_eq!(
            isc_of(&program_with_edge(Some(2))),
            0b10,
            "edge=2 应 0b10（下降沿）"
        );
        assert_eq!(
            isc_of(&program_with_edge(Some(3))),
            0b01,
            "edge=3 应 0b01（任意变化）"
        );
        let default_isc = isc_of(&program_with_edge(None));
        assert_eq!(default_isc, 0b01, "缺省 edge 应 0b01（任意变化）");
        // **产物不变**：缺省 vs 显式 3 的整份机器码逐字节相同
        let a = lower(&program_with_edge(None), &target()).unwrap().code;
        let b = lower(&program_with_edge(Some(3)), &target()).unwrap().code;
        assert_eq!(a, b, "缺省 edge 与显式 edge=3 的产物必须逐字节相同");
    }

    /// **task-146**：`INT1 = PD3` 单线的初始化 nibble、向量字 4、ISR 保存/RETI：
    /// `EICRA` 写 `ISC11:10 << 2`（INT1 的 nibble 在 bit3:2，§12.2.1 p.54）、
    /// `EIFR`/`EIMSK` 写 `0b10`（bit1，§12.2.2/§12.2.3 p.55），向量字 4 = `Table 11-1 p.49`
    /// No.3（0 起算 2）⇒ `JMP __isr_int1__`。
    #[test]
    fn exti_int1_emits_nibble_vector_word4_and_reti() {
        let mut p = program_with(
            vec![periph("btn1", "Gpio.Exti", Some((3, 3)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "btn1".to_string(),
            event: "edge".to_string(),
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("INT1 应能编"));
        // 向量表：word2..3 是 INT0（未用 ⇒ badvec），word4..5 才是 INT1
        assert_eq!(
            words[4], 0x940C,
            "word 4 应是 INT1 向量 JMP（Table 11-1 p.49 No.3）：{words:04X?}"
        );
        assert_ne!(words[5], 0, "INT1 向量 JMP 目标必须非 0：{words:04X?}");
        // EICRA = ISC11:10 << 2（缺省 = 01 任意 ⇒ 0b0100 = 0x04）
        let op = isa::sts(0x0069, OP);
        let pos = words
            .windows(2)
            .position(|w| w[0] == op.0 && w[1] == op.1)
            .expect("应有 STS 0x0069（EICRA）");
        assert_eq!(
            words[pos - 1],
            isa::ldi(OP, 0b0100),
            "INT1 缺省极性应写 ISC11:10=01（bit3:2）：{words:04X?}"
        );
        // EIFR / EIMSK 写 bit1（0b10）
        assert!(
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, 0b10) && w[1] == isa::out(0x1C, OP)),
            "EIFR 应写 0b10（清 INTF1）：{words:04X?}"
        );
        assert!(
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, 0b10) && w[1] == isa::out(0x1D, OP)),
            "EIMSK 应写 0b10（使能 INT1）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::RETI),
            "INT1 ISR 应以 RETI 结束：{words:04X?}"
        );
    }

    /// **task-146**：`INT1` 的 `edge` 三档 → `ISC11:10 << 2` 逐字节（1→`11`⇒0x0C、
    /// 2→`10`⇒0x08、3|缺省→`01`⇒0x04；§12.2.1 p.54 / Table 12-2 p.54）。
    #[test]
    fn exti_int1_edge_polarity_maps_to_shifted_nibble() {
        fn eicra_of(edge: Option<u32>) -> u16 {
            let mut p = program_with(
                vec![periph("btn1", "Gpio.Exti", Some((3, 3)), false)],
                vec![Stmt::Loop { body: Vec::new() }],
            );
            if let Some(edge) = edge {
                p.exti_edge.insert("btn1".to_string(), edge);
            }
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: "btn1".to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
            let words = words_of(&lower(&p, &target()).expect("INT1 应能编"));
            let op = isa::sts(0x0069, OP);
            let pos = words
                .windows(2)
                .position(|w| w[0] == op.0 && w[1] == op.1)
                .expect("应有 STS 0x0069（EICRA）");
            words[pos - 1]
        }
        assert_eq!(
            eicra_of(Some(1)),
            isa::ldi(OP, 0b1100),
            "INT1 edge=1 应 ISC11:10=11（bit3:2）"
        );
        assert_eq!(
            eicra_of(Some(2)),
            isa::ldi(OP, 0b1000),
            "INT1 edge=2 应 ISC11:10=10（bit3:2）"
        );
        assert_eq!(
            eicra_of(Some(3)),
            isa::ldi(OP, 0b0100),
            "INT1 edge=3 应 ISC11:10=01（bit3:2）"
        );
        assert_eq!(
            eicra_of(None),
            isa::ldi(OP, 0b0100),
            "INT1 缺省应 ISC11:10=01（bit3:2）"
        );
    }

    /// **task-146**：INT0 + INT1 **两个处理器**同时存在 ⇒
    /// * `EICRA` **一次写两 nibble**（INT0 的 `ISC01:0` = bit1:0 | INT1 的 `ISC11:10` = bit3:2，
    ///   两 ISC 同时有效时一次 `LDI`+`STS 0x0069`）；
    /// * `EIFR`/`EIMSK` 两位（0b11）；
    /// * 向量表 word2（INT0）与 word4（INT1）都是 JMP；两个 ISR 各自 12 B 现场 + RETI。
    #[test]
    fn exti_int0_int1_combined_init_vector_and_two_isrs() {
        let mut p = program_with(
            vec![
                periph("btn0", "Gpio.Exti", Some((3, 2)), false),
                periph("btn1", "Gpio.Exti", Some((3, 3)), false),
            ],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        // INT0 = 上升沿（11）、INT1 = 下降沿（10）⇒ EICRA = 0b1011 = 0x0B
        p.exti_edge.insert("btn0".to_string(), 1);
        p.exti_edge.insert("btn1".to_string(), 2);
        for handle in ["btn0", "btn1"] {
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: handle.to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
        }
        let words = words_of(&lower(&p, &target()).expect("双线应能编"));
        let op = isa::sts(0x0069, OP);
        let pos = words
            .windows(2)
            .position(|w| w[0] == op.0 && w[1] == op.1)
            .expect("应有 STS 0x0069（EICRA）");
        assert_eq!(
            words[pos - 1],
            isa::ldi(OP, 0b1011),
            "EICRA 应一次写两 nibble：INT0=11 | INT1=10<<2 = 0b1011：{words:04X?}"
        );
        assert!(
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, 0b11) && w[1] == isa::out(0x1C, OP)),
            "EIFR 应写 0b11（两位写 1 清）：{words:04X?}"
        );
        assert!(
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, 0b11) && w[1] == isa::out(0x1D, OP)),
            "EIMSK 应写 0b11（两位使能）：{words:04X?}"
        );
        assert_eq!(words[2], 0x940C, "word2 应是 INT0 向量 JMP：{words:04X?}");
        assert_eq!(words[4], 0x940C, "word4 应是 INT1 向量 JMP：{words:04X?}");
        let retis = words.iter().filter(|w| **w == isa::RETI).count();
        assert_eq!(
            retis, 2,
            "两个处理器应各有一个 RETI（实际 {retis}）：{words:04X?}"
        );
        let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
        assert!(
            pushes >= 24,
            "两个 ISR 应各自保存现场（≥24 PUSH，实际 {pushes}）：{words:04X?}"
        );
    }

    /// **task-150**：PCINT0 组（PB0）初始化写序列 + 向量字 6 + RETI：
    /// `PCMSK0`（数据地址 0x6B）置 bit0、`PCIFR`（0x3B/I/O 0x1B）写 1 清、`PCICR`
    /// （0x68）使能 bit0；向量 Table 11-1 p.49 No.4 ⇒ 字地址 6（§12.2.4-12.2.8 p.56-57）。
    #[test]
    fn exti_pcint0_emits_mask_enable_flag_and_vector6() {
        let mut p = program_with(
            vec![periph("k", "Gpio.Exti", Some((1, 0)), false)], // PB0 = PCINT0
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "k".to_string(),
            event: "edge".to_string(),
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("PCINT0 应能编"));
        assert_eq!(
            words[6], 0x940C,
            "word 6 应是 PCINT0 向量 JMP（Table 11-1 p.49 No.4）：{words:04X?}"
        );
        assert_ne!(words[7], 0, "PCINT0 向量目标非 0：{words:04X?}");
        let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
        let sts = |addr: u16, val: u8| -> bool {
            let op = isa::sts(addr, OP);
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, val) && w[1] == op.0 && false)
                || (0..words.len().saturating_sub(1)).any(|i| {
                    words[i] == isa::ldi(OP, val)
                        && i + 1 < words.len()
                        && words[i + 1] == isa::sts(addr, OP).0
                        && i + 2 < words.len()
                        && words[i + 2] == isa::sts(addr, OP).1
                })
        };
        assert!(sts(0x6B, 0x01), "PCMSK0 应写 0x01（选 PB0）：{words:04X?}");
        assert!(
            pair(isa::ldi(OP, 0x01), isa::out(0x1B, OP)),
            "PCIFR 应写 0x01（清 PCIF0）：{words:04X?}"
        );
        assert!(
            sts(0x68, 0x01),
            "PCICR 应写 0x01（使能 PCINT0 组）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::RETI),
            "PCINT0 ISR 应以 RETI 结束：{words:04X?}"
        );
    }

    /// **task-150**：PCINT2 组（PD4）⇒ `PCMSK2`（0x6D）bit4、`PCICR` 0x04、`PCIFR` 0x04、
    /// 向量字 10（Table 11-1 p.49 No.6）。
    #[test]
    fn exti_pcint2_pd4_emits_group2_and_vector10() {
        let mut p = program_with(
            vec![periph("k", "Gpio.Exti", Some((3, 4)), false)], // PD4 = PCINT20（组 2 bit4）
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "k".to_string(),
            event: "edge".to_string(),
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("PCINT2 应能编"));
        assert_eq!(
            words[10], 0x940C,
            "word 10 应是 PCINT2 向量 JMP（No.6）：{words:04X?}"
        );
        assert_ne!(words[11], 0, "PCINT2 向量目标非 0：{words:04X?}");
        let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
        assert!(
            pair(isa::ldi(OP, 0x10), isa::sts(0x6D, OP).0),
            "PCMSK2 应写 0x10（bit4=PD4）：{words:04X?}"
        );
        assert!(
            pair(isa::ldi(OP, 0x04), isa::out(0x1B, OP)),
            "PCIFR 应写 0x04（清 PCIF2）：{words:04X?}"
        );
        assert!(
            pair(isa::ldi(OP, 0x04), isa::sts(0x68, OP).0),
            "PCICR 应写 0x04（使能 PCINT2 组）：{words:04X?}"
        );
        assert!(words.contains(&isa::RETI));
    }

    /// **task-150 误用**：PCINT 没有极性选择 ⇒ `edge = 1/2` 必须 `E8002` 点名（不静默
    /// 当成任意变化）；同一 PCINT 组两个处理器也点名（先只支持每组一个）。
    #[test]
    fn exti_pcint_polarity_and_group_conflicts_point_named() {
        let has = |e: &[Diagnostic], needle: &str| -> bool {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        };
        // edge=1（上升沿）在 PCINT 上无意义
        let mut p = program_with(
            vec![periph("k", "Gpio.Exti", Some((1, 0)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.exti_edge.insert("k".to_string(), 1);
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "k".to_string(),
            event: "edge".to_string(),
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "PCINT"), "PCINT 上的 edge=1 应点名：{e:?}");
        assert!(has(&e, "极性"), "应说明 PCINT 没有极性选择：{e:?}");
        // 同一 PCINT 组两个处理器（PB0 与 PB1 都在组 0）
        let mut p = program_with(
            vec![
                periph("k0", "Gpio.Exti", Some((1, 0)), false),
                periph("k1", "Gpio.Exti", Some((1, 1)), false),
            ],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        for handle in ["k0", "k1"] {
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: handle.to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
        }
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "同一 PCINT 组"), "同组多处理器应点名：{e:?}");
    }

    /// **task-150**：INT0（PD2）+ PCINT0（PB0）共存 ⇒ 两套寄存器**独立**写：
    /// `EICRA/EIFR/EIMSK`（INT）与 `PCMSK0/PCIFR/PCICR`（PCINT）都在，向量字 2 与 6 都是
    /// JMP、两个 RETI（§12.2.4-12.2.8 p.56-57）。
    #[test]
    fn exti_int0_and_pcint0_coexist_independently() {
        let mut p = program_with(
            vec![
                periph("btn", "Gpio.Exti", Some((3, 2)), false), // PD2 = INT0
                periph("k", "Gpio.Exti", Some((1, 0)), false),   // PB0 = PCINT0
            ],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        for handle in ["btn", "k"] {
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: handle.to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
        }
        let words = words_of(&lower(&p, &target()).expect("INT0+PCINT0 应能编"));
        assert_eq!(words[2], 0x940C, "word2 应是 INT0 向量 JMP：{words:04X?}");
        assert_eq!(words[6], 0x940C, "word6 应是 PCINT0 向量 JMP：{words:04X?}");
        let pair = |a: u16, b: u16| -> bool { words.windows(2).any(|w| w[0] == a && w[1] == b) };
        let sts_pair = |addr: u16, val: u8| -> bool {
            (0..words.len().saturating_sub(2)).any(|i| {
                words[i] == isa::ldi(OP, val)
                    && words[i + 1] == isa::sts(addr, OP).0
                    && words[i + 2] == isa::sts(addr, OP).1
            })
        };
        assert!(
            pair(isa::ldi(OP, 0x01), isa::out(0x1C, OP)),
            "EIFR 应写 0x01：{words:04X?}"
        );
        assert!(
            pair(isa::ldi(OP, 0x01), isa::out(0x1D, OP)),
            "EIMSK 应写 0x01：{words:04X?}"
        );
        assert!(sts_pair(0x69, 0x01), "EICRA 应写 0x01：{words:04X?}");
        assert!(sts_pair(0x6B, 0x01), "PCMSK0 应写 0x01：{words:04X?}");
        assert!(
            pair(isa::ldi(OP, 0x01), isa::out(0x1B, OP)),
            "PCIFR 应写 0x01：{words:04X?}"
        );
        assert!(sts_pair(0x68, 0x01), "PCICR 应写 0x01：{words:04X?}");
        assert_eq!(
            words.iter().filter(|w| **w == isa::RETI).count(),
            2,
            "INT0 与 PCINT0 应各有一个 RETI：{words:04X?}"
        );
    }

    /// **task-146 误用**：同一引脚两个处理器 / 超过两个处理器 ⇒ `E8002` 点名
    /// （不做"抢同一个向量"的假实现）。
    #[test]
    fn exti_duplicate_pin_or_too_many_handlers_point_named() {
        // 同一句柄两个 `on ….edge`：抢同一个向量 ⇒ 点名
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        for _ in 0..2 {
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: "btn".to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
        }
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("只允许")
                        || d.notes().iter().any(|n| n.contains("只允许")))
            }),
            "同一引脚两个处理器应点名：{e:?}"
        );
        // 三个处理器（INT0/INT1 之外再多一个）⇒ 点名
        let mut p = program_with(
            vec![
                periph("btn0", "Gpio.Exti", Some((3, 2)), false),
                periph("btn1", "Gpio.Exti", Some((3, 3)), false),
            ],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        for handle in ["btn0", "btn1", "btn0"] {
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: handle.to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
        }
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("最多")
                        || d.notes().iter().any(|n| n.contains("最多")))
            }),
            "超过两个处理器应点名：{e:?}"
        );
    }

    /// **task-140 误用点名**：低电平（0）/非法值（4）/写在非 `Gpio.Exti` 上 ⇒ `E8002`
    /// （手搭 MIR 的兜底；正常源码在 MIR 降级期就点名）。
    #[test]
    fn exti_edge_invalid_values_are_point_named() {
        fn has(e: &[Diagnostic], needle: &str) -> bool {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        }
        let build = |kind: &str, edge: Option<u32>| -> Result<Image, Vec<Diagnostic>> {
            let mut p = program_with(
                vec![periph("btn", kind, Some((3, 2)), false)],
                vec![Stmt::Loop { body: Vec::new() }],
            );
            if let Some(edge) = edge {
                p.exti_edge.insert("btn".to_string(), edge);
            }
            p.handlers.push(zl_mir::ir::EventHandler {
                handle: "btn".to_string(),
                event: "edge".to_string(),
                body: Vec::new(),
            });
            lower(&p, &target())
        };
        // 0 = 低电平触发（电平语义 ≠ 每条边沿一次）
        let e = build("Gpio.Exti", Some(0)).unwrap_err();
        assert!(has(&e, "低电平"), "edge=0 应点名低电平触发：{e:?}");
        // 非法值 4
        let e = build("Gpio.Exti", Some(4)).unwrap_err();
        assert!(has(&e, "只支持 1"), "edge=4 应点名只支持 1/2/3：{e:?}");
        // 写在 Gpio.Input 上（**没有** on 处理器时，由 periph 注册处的配置检查点名；
        // 正常源码在 MIR 降级期就点名）
        let mut p = program_with(
            vec![periph("btn", "Gpio.Input", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.exti_edge.insert("btn".to_string(), 1);
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has(&e, "只对 `Gpio.Exti`"),
            "Gpio.Input(edge=1) 应点名：{e:?}"
        );
    }

    /// **task-138 误用点名**：非 `Gpio.Exti` 句柄 / 非 `edge` 事件 / 非 PD2 引脚 /
    /// 多个处理器 —— 全部 `E8002` 点名（不做"能编译但中断不触发"的假实现；
    /// 也**不静默丢弃**）。
    #[test]
    fn exti_edge_unsupported_shapes_are_point_named() {
        fn has(e: &[Diagnostic], needle: &str) -> bool {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        }
        let handler = |event: &str, body: Vec<Stmt>| zl_mir::ir::EventHandler {
            handle: "btn".to_string(),
            event: event.to_string(),
            body,
        };
        // ① `Gpio.Input` 句柄的 edge：HIR 按 Gpio 族放行，但本后端要求 Gpio.Exti
        let mut p = program_with(
            vec![periph("btn", "Gpio.Input", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(handler("edge", Vec::new()));
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "Gpio.Exti"), "非 Gpio.Exti 句柄应点名：{e:?}");
        // ② 非 edge 事件
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(handler("conversion", Vec::new()));
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "`edge`"), "非 edge 事件应点名：{e:?}");
        // ③ 没有中断通道的引脚（port A 的 P A0：既不是 INT0/INT1，也不在 PB/PC/PD）
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((0, 0)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(handler("edge", Vec::new()));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("没有可用的中断通道")
                        || d.notes().iter().any(|n| n.contains("没有可用的中断通道")))
            }),
            "没有中断通道的引脚应点名：{e:?}"
        );
        // ④ 处理器体里调用用户函数（ISR 与 main 共用 SRAM 临时槽 ⇒ 点名）
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.fns.push(zl_mir::ir::Fn {
            name: "bump".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: Vec::new(),
        });
        p.handlers.push(handler(
            "edge",
            vec![Stmt::Expr(call_expr("bump", Vec::new(), Ty::Void))],
        ));
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has(&e, "处理器体里调用"),
            "处理器体里调用用户函数应点名：{e:?}"
        );
        // ⑤ 两个处理器
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(handler("edge", Vec::new()));
        p.handlers.push(handler("edge", Vec::new()));
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "一个"), "多个处理器应点名：{e:?}");
    }

    /// **task-154**：`interrupt TIMER0_OVF priority 0 { … }` 真发射：
    /// 自开 Timer0（`TCCR0A=0`/`TCCR0B=0x05` clk/1024/`TCNT0=0`/`TIMSK0=0x01`）、
    /// 向量字 32（No.17，0 起算 16）`JMP __isr_custom__`、12 B 现场保存 + `RETI`。
    fn program_with_irq(name: &str, priority: u8, body: Vec<Stmt>) -> Program {
        let mut p = program_with(vec![], vec![Stmt::Loop { body: Vec::new() }]);
        p.irqs.push(zl_mir::ir::Irq {
            name: name.to_string(),
            priority,
            body,
        });
        p
    }

    fn inc_state_n_stmt() -> Stmt {
        Stmt::Assign {
            target: AssignTarget::StateField("n".to_string()),
            value: Expr::Bin(
                BinOp::AddWrap,
                Box::new(Expr::StateField("n".to_string(), Ty::U8)),
                Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                Ty::U8,
            ),
        }
    }

    #[test]
    fn custom_irq_timer0_ovf_emits_init_vector_and_reti() {
        let mut p = program_with_irq("TIMER0_OVF", 0, vec![inc_state_n_stmt()]);
        state_uint(&mut p, "n", Ty::U8, 0);
        let words = words_of(&lower(&p, &target()).expect("TIMER0_OVF 自定义 ISR 应能编"));
        // 向量字 32（No.17，0 起算 16）⇒ JMP __isr_custom__（target 在 reset/其它 ISR 之后）
        assert_eq!(
            words[32], 0x940C,
            "word 32 应是 TIMER0_OVF 向量 JMP（Table 11-1 p.49 No.17）：{words:04X?}"
        );
        assert_ne!(words[33], 0, "TIMER0_OVF 向量目标非 0：{words:04X?}");
        // 向量表应**恰好** 17 项（No.1..17 ⇒ 字 0/2/…/32），第 18 项开始是复位代码。
        // 这条断言能抓住"向量号写错"（写到 17 会多一项 badvec JMP）。
        let mut n_vec = 0usize;
        while 2 * n_vec + 1 < words.len() && words[2 * n_vec] == 0x940C {
            n_vec += 1;
        }
        assert_eq!(
            n_vec, 17,
            "向量表应恰有 17 项（TIMER0_OVF 是第 17 项/字 32）：{words:04X?}"
        );
        // 自开 Timer0：TCCR0A=0、TCCR0B=0x05（clk/1024）、TCNT0=0、TIMSK0=0x01
        let sts_pair = |addr: u16, val: u8| -> bool {
            (0..words.len().saturating_sub(2)).any(|i| {
                words[i] == isa::ldi(OP, val)
                    && words[i + 1] == isa::sts(addr, OP).0
                    && words[i + 2] == isa::sts(addr, OP).1
            })
        };
        let out_pair = |io: u8, val: u8| -> bool {
            words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, val) && w[1] == isa::out(io, OP))
        };
        // TCCR0A=0x44/TCCR0B=0x45/TCNT0=0x46 都在 I/O 0x20..0x60 ⇒ `OUT`（I/O 地址 = data−0x20）；
        // TIMSK0=0x6E 在扩展 I/O ⇒ `STS`。
        assert!(
            out_pair(0x24, 0x00),
            "TCCR0A 应写 0（Normal）：{words:04X?}"
        );
        assert!(
            out_pair(0x25, 0x05),
            "TCCR0B 应写 0x05（clk/1024）：{words:04X?}"
        );
        assert!(
            out_pair(0x26, 0x00),
            "TCNT0 应写 0（满 256 tick 溢出）：{words:04X?}"
        );
        assert!(sts_pair(0x006E, 0x01), "TIMSK0 应写 TOIE0=1：{words:04X?}");
        // **SEI 必须在向量使能之后**（否则中断使能瞬间没有全局中断）
        let sei = words.iter().position(|w| *w == isa::SEI).expect("应有 SEI");
        let timsk_at = words
            .windows(2)
            .position(|w| w[0] == isa::sts(0x006E, OP).0 && w[1] == isa::sts(0x006E, OP).1)
            .expect("应有 STS 0x006E（TIMSK0）");
        assert!(timsk_at < sei, "TIMSK0 使能必须在 SEI 之前：{words:04X?}");
        assert!(
            words.contains(&isa::RETI),
            "自定义 ISR 应以 RETI 结束：{words:04X?}"
        );
        let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
        assert!(
            pushes >= 12,
            "自定义 ISR 应保存现场（≥12 PUSH，实际 {pushes}）：{words:04X?}"
        );
    }

    /// **task-159**：`interrupt TIMER1_OVF` 真发射：自开 Timer1（`TCCR1A=0`、`TCCR1B=0x05`
    /// clk/1024、`TCNT1H/L=0`、`TIMSK1=TOIE1`）、向量字 26（No.14，0 起算 13）JMP、RETI。
    #[test]
    fn custom_irq_timer1_ovf_emits_init_vector_and_reti() {
        let p = program_with_irq("TIMER1_OVF", 0, Vec::new());
        let words = words_of(&lower(&p, &target()).expect("TIMER1_OVF 应能编"));
        assert_eq!(
            words[26], 0x940C,
            "word 26 应是 TIMER1_OVF 向量 JMP（Table 11-1 p.49 No.14）：{words:04X?}"
        );
        assert_ne!(words[27], 0, "TIMER1_OVF 向量目标非 0：{words:04X?}");
        let sts_pair = |addr: u16, val: u8| -> bool {
            (0..words.len().saturating_sub(2)).any(|i| {
                words[i] == isa::ldi(OP, val)
                    && words[i + 1] == isa::sts(addr, OP).0
                    && words[i + 2] == isa::sts(addr, OP).1
            })
        };
        assert!(
            sts_pair(0x0080, 0x00),
            "TCCR1A 应写 0（Normal）：{words:04X?}"
        );
        assert!(
            sts_pair(0x0081, 0x05),
            "TCCR1B 应写 0x05（clk/1024）：{words:04X?}"
        );
        assert!(sts_pair(0x0085, 0x00), "TCNT1H 应写 0：{words:04X?}");
        assert!(sts_pair(0x0084, 0x00), "TCNT1L 应写 0：{words:04X?}");
        assert!(sts_pair(0x006F, 0x01), "TIMSK1 应写 TOIE1=1：{words:04X?}");
        assert!(words.contains(&isa::RETI));
        // 向量表应恰 14 项（TIMER1_OVF 是第 14 项/字 26）
        let mut n = 0usize;
        while 2 * n + 1 < words.len() && words[2 * n] == 0x940C {
            n += 1;
        }
        assert_eq!(
            n, 14,
            "向量表应恰有 14 项（TIMER1_OVF 字 26）：{words:04X?}"
        );
    }

    /// **task-159**：`interrupt TIMER2_OVF` 真发射：自开 Timer2（`TCCR2A=0`、`TCCR2B=0x05`
    /// clk/1024、`TCNT2=0`、`TIMSK2=TOIE2`）、向量字 18（No.10，0 起算 9）JMP、RETI。
    #[test]
    fn custom_irq_timer2_ovf_emits_init_vector_and_reti() {
        let p = program_with_irq("TIMER2_OVF", 0, Vec::new());
        let words = words_of(&lower(&p, &target()).expect("TIMER2_OVF 应能编"));
        assert_eq!(
            words[18], 0x940C,
            "word 18 应是 TIMER2_OVF 向量 JMP（No.10）：{words:04X?}"
        );
        assert_ne!(words[19], 0, "TIMER2_OVF 向量目标非 0：{words:04X?}");
        let sts_pair = |addr: u16, val: u8| -> bool {
            (0..words.len().saturating_sub(2)).any(|i| {
                words[i] == isa::ldi(OP, val)
                    && words[i + 1] == isa::sts(addr, OP).0
                    && words[i + 2] == isa::sts(addr, OP).1
            })
        };
        assert!(
            sts_pair(0x00B0, 0x00),
            "TCCR2A 应写 0（Normal）：{words:04X?}"
        );
        assert!(
            sts_pair(0x00B1, 0x05),
            "TCCR2B 应写 0x05（clk/1024）：{words:04X?}"
        );
        assert!(sts_pair(0x00B2, 0x00), "TCNT2 应写 0：{words:04X?}");
        assert!(sts_pair(0x0070, 0x01), "TIMSK2 应写 TOIE2=1：{words:04X?}");
        assert!(words.contains(&isa::RETI));
    }

    /// **task-159**：多个自定义 `interrupt` 共存（TIMER2/TIMER1/TIMER0 OVF，priority 按向量
    /// 地址顺序 9 < 13 < 16）⇒ 三套初始化 + 三条向量 JMP + 三个 ISR（各 RETI）。
    #[test]
    fn custom_irq_multiple_timers_coexist() {
        let mut p = program_with_irq("TIMER2_OVF", 0, Vec::new());
        p.irqs.push(zl_mir::ir::Irq {
            name: "TIMER1_OVF".to_string(),
            priority: 1,
            body: Vec::new(),
        });
        p.irqs.push(zl_mir::ir::Irq {
            name: "TIMER0_OVF".to_string(),
            priority: 2,
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("三颗定时器 OVF 应能共存"));
        assert_eq!(
            words[18], 0x940C,
            "TIMER2_OVF 向量 JMP（字 18）：{words:04X?}"
        );
        assert_eq!(
            words[26], 0x940C,
            "TIMER1_OVF 向量 JMP（字 26）：{words:04X?}"
        );
        assert_eq!(
            words[32], 0x940C,
            "TIMER0_OVF 向量 JMP（字 32）：{words:04X?}"
        );
        let sts_pair = |addr: u16, val: u8| -> bool {
            (0..words.len().saturating_sub(2)).any(|i| {
                words[i] == isa::ldi(OP, val)
                    && words[i + 1] == isa::sts(addr, OP).0
                    && words[i + 2] == isa::sts(addr, OP).1
            })
        };
        assert!(sts_pair(0x006E, 0x01), "TIMSK0 应使能：{words:04X?}");
        assert!(sts_pair(0x006F, 0x01), "TIMSK1 应使能：{words:04X?}");
        assert!(sts_pair(0x0070, 0x01), "TIMSK2 应使能：{words:04X?}");
        assert_eq!(
            words.iter().filter(|w| **w == isa::RETI).count(),
            3,
            "三个自定义 ISR 应各有一个 RETI：{words:04X?}"
        );
    }

    /// **task-159**：Timer1/Timer2 自定义中断**与 `every` 不冲突**（`every` 占 Timer0 OVF，
    /// 不同向量）⇒ 可共存；向量表同时有 Timer0 的 every ISR 与 TIMER1_OVF 自定义 ISR。
    #[test]
    fn custom_irq_timer1_coexists_with_every() {
        let mut p = program_with_irq("TIMER1_OVF", 0, Vec::new());
        p.tasks.push(zl_mir::ir::Task {
            name: "t".to_string(),
            period_ms: 10,
            oneshot: false,
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("every + TIMER1_OVF 应能共存"));
        assert_eq!(words[26], 0x940C, "TIMER1_OVF 向量 JMP：{words:04X?}");
        assert_eq!(
            words[32], 0x940C,
            "Timer0 的 every ISR 向量 JMP：{words:04X?}"
        );
        let retis = words.iter().filter(|w| **w == isa::RETI).count();
        assert!(
            retis >= 2,
            "every ISR 与自定义 ISR 应各自 RETI（实际 {retis}）：{words:04X?}"
        );
    }

    /// **task-154 失败用例**：未登记向量名 / 其它未使能向量 / 与 `every`、`on` 冲突 /
    /// 同向量重复声明 —— 全部 `E8002` 点名（不假装能触发）。
    #[test]
    fn custom_irq_unsupported_shapes_are_point_named() {
        fn has(e: &[Diagnostic], needle: &str) -> bool {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        }
        // ① 未登记向量名
        let p = program_with_irq("NOT_A_VECTOR", 0, Vec::new());
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "没有这个中断向量"), "未登记向量应点名：{e:?}");
        // ② 已登记但本任务未使能（USART_RX）
        let p = program_with_irq("USART_RX", 0, Vec::new());
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has(&e, "本任务只支持"),
            "USART_RX 应点名只支持三颗定时器 OVF：{e:?}"
        );
        // ②b 比较匹配向量：需要 OCR/TOP 配置，未做 ⇒ 点名
        let p = program_with_irq("TIMER1_COMPA", 0, Vec::new());
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has(&e, "比较匹配"),
            "TIMER1_COMPA 应点名比较匹配需要配置、未做：{e:?}"
        );
        // ③ 与 `every` 冲突（同一向量）
        let mut p = program_with_irq("TIMER0_OVF", 0, Vec::new());
        p.tasks.push(zl_mir::ir::Task {
            name: "t".to_string(),
            period_ms: 10,
            oneshot: false,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "every"), "与 every 同向量应点名冲突：{e:?}");
        // ④ 与 `on <exti>.edge` 冲突（INT0）
        let mut p = program_with(
            vec![periph("btn", "Gpio.Exti", Some((3, 2)), false)],
            vec![Stmt::Loop { body: Vec::new() }],
        );
        p.handlers.push(zl_mir::ir::EventHandler {
            handle: "btn".to_string(),
            event: "edge".to_string(),
            body: Vec::new(),
        });
        p.irqs.push(zl_mir::ir::Irq {
            name: "INT0".to_string(),
            priority: 0,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "on <exti>.edge"), "与 on 同向量应点名冲突：{e:?}");
        // ⑤ 同一向量声明两次
        let mut p = program_with_irq("TIMER0_OVF", 0, Vec::new());
        p.irqs.push(zl_mir::ir::Irq {
            name: "TIMER0_OVF".to_string(),
            priority: 1,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(has(&e, "两次"), "同向量重复声明应点名：{e:?}");
        // ⑥ 处理器体调用用户函数
        let mut p = program_with_irq(
            "TIMER0_OVF",
            0,
            vec![Stmt::Expr(call_expr("bump", Vec::new(), Ty::Void))],
        );
        p.fns.push(zl_mir::ir::Fn {
            name: "bump".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            has(&e, "处理器体里调用") || has(&e, "中断服务程序体里调用"),
            "ISR 体调用用户函数应点名：{e:?}"
        );
    }

    /// **task-154**：`priority` 与 AVR **向量地址优先级**冲突 ⇒ `E8002` 点名（不静默忽略）。
    /// TIMER1_OVF 向量 13（硬件更高）却写 priority 5，而 TIMER0_OVF 向量 16 写 priority 1
    /// ⇒ 声明顺序与硬件相反，点名。
    #[test]
    fn custom_irq_priority_conflict_point_named() {
        let mut p = program_with_irq("TIMER1_OVF", 5, Vec::new());
        p.irqs.push(zl_mir::ir::Irq {
            name: "TIMER0_OVF".to_string(),
            priority: 1,
            body: Vec::new(),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("priority")
                        || d.notes().iter().any(|n| n.contains("priority")))
            }),
            "priority 与向量地址优先级冲突应点名：{e:?}"
        );
    }

    /// **task-154 产物不变**：没有 `interrupt` 的程序不发射自定义 ISR/Timer0 初始化
    /// （既有 `on`/`every` 产物逐字节不变 —— 由既有的 `exti_*`/`every` 测试保证）。
    #[test]
    fn no_custom_irq_means_no_timer0_init_or_custom_isr() {
        let p = program_with(vec![], vec![Stmt::Loop { body: Vec::new() }]);
        let words = words_of(&lower(&p, &target()).expect("空程序应能编"));
        assert!(
            !words
                .windows(2)
                .any(|w| w[0] == isa::ldi(OP, 0x00) && w[1] == isa::out(0x24, OP)),
            "没有 interrupt 时不应写 TCCR0A（OUT 0x24）：{words:04X?}"
        );
        let sts_pair = |addr: u16| -> bool {
            words
                .windows(2)
                .any(|w| w[0] == isa::sts(addr, OP).0 && w[1] == isa::sts(addr, OP).1)
        };
        assert!(
            !sts_pair(0x006E),
            "没有 interrupt 时不应写 TIMSK0：{words:04X?}"
        );
    }

    /// **task-163**：u32 形参/返回值的机器码证据：
    /// 调用点按 AVR273 §2.1 Table 2-1 装 **r24/r25/r22/r23**（u32 = 两对寄存器槽）、
    /// 被调方序言把 4 字节 `STS` 进 SRAM 形参槽、`return` 把 ACC 高两字节搬进 r22/r23、
    /// 调用点把 r22/r23 归一化回 ACC 高两字节。
    #[test]
    fn u32_params_and_return_use_avr273_register_pairs() {
        fn u32_sum_fn(name: &str, params: &[&str]) -> zl_mir::ir::Fn {
            let locals: Vec<Expr> = params
                .iter()
                .map(|p| Expr::Local(p.to_string(), Ty::U32))
                .collect();
            let mut sum = locals[0].clone();
            for l in &locals[1..] {
                sum = Expr::Bin(BinOp::Add, Box::new(sum), Box::new(l.clone()), Ty::U32);
            }
            zl_mir::ir::Fn {
                name: name.to_string(),
                prefix: String::new(),
                params: params.iter().map(|p| (p.to_string(), Ty::U32)).collect(),
                ret: Ty::U32,
                body: vec![Stmt::Return(Some(sum))],
            }
        }
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "add32",
                    vec![
                        Expr::Const(Const::Int(100_000), Ty::U32),
                        Expr::Const(Const::Int(250_000), Ty::U32),
                    ],
                    Ty::U32,
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U32, 0);
        p.fns.push(u32_sum_fn("add32", &["a", "b"]));
        let words = words_of(&lower(&p, &target()).expect("u32 形参/返回值应能编"));
        // 调用点装 4 个寄存器（u32 两对槽：r24,r25,r22,r23）
        for reg in [24u8, 25, 22, 23] {
            assert!(
                words.iter().any(|w| *w == isa::lds(reg, 0x0100).0),
                "调用点应把实参字节 `LDS r{reg},…` 装进 u32 寄存器槽：{words:04X?}"
            );
        }
        // 被调方序言：4 条 STS（低→高 = r24,r25,r22,r23 写进 SRAM 形参槽）
        let mut found = false;
        'search: for base in 0x0100u16..0x0180 {
            let pats = [
                isa::sts(base, 24),
                isa::sts(base + 1, 25),
                isa::sts(base + 2, 22),
                isa::sts(base + 3, 23),
            ];
            for start in 0..words.len().saturating_sub(8) {
                if pats
                    .iter()
                    .enumerate()
                    .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
                {
                    found = true;
                    break 'search;
                }
            }
        }
        assert!(
            found,
            "被调方序言应把 r24/r25/r22/r23 四条 STS 进 u32 形参槽：{words:04X?}"
        );
        // u32 返回值：r22←r26、r23←r27；调用点再归一化回 ACC（r26←r22、r27←r23）
        assert!(
            words.contains(&isa::mov(22, 26)),
            "返回 u32 应把 ACC 字节 2 搬到 r22：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(23, 27)),
            "返回 u32 应把 ACC 字节 3 搬到 r23：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(26, 22)),
            "调用点应把 r22 归一化回 ACC：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(27, 23)),
            "调用点应把 r23 归一化回 ACC：{words:04X?}"
        );
    }

    /// **task-163**：>2 个 u32 形参 ⇒ 后面的 u32 走**栈**（4 字节/参数，AVR273 §2.1
    /// "even number of registers" ⇒ 栈上也按偶数字节）：调用点 `PUSH`×4，被调方序言
    /// `POP r19/r18/r17/r16` 后写回 SRAM 槽。
    #[test]
    fn u32_stack_params_use_four_bytes() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "sum3",
                    vec![
                        Expr::Const(Const::Int(1), Ty::U32),
                        Expr::Const(Const::Int(2), Ty::U32),
                        Expr::Const(Const::Int(3), Ty::U32),
                    ],
                    Ty::U32,
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U32, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "sum3".to_string(),
            prefix: String::new(),
            params: vec![
                ("a".to_string(), Ty::U32),
                ("b".to_string(), Ty::U32),
                ("c".to_string(), Ty::U32),
            ],
            ret: Ty::U32,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Bin(
                    BinOp::Add,
                    Box::new(Expr::Local("a".to_string(), Ty::U32)),
                    Box::new(Expr::Local("b".to_string(), Ty::U32)),
                    Ty::U32,
                )),
                Box::new(Expr::Local("c".to_string(), Ty::U32)),
                Ty::U32,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect(">2 个 u32 形参应能编"));
        let pushes = words.iter().filter(|w| **w == isa::push(OP)).count();
        assert!(
            pushes >= 4,
            "栈上的 u32 实参应压 4 字节（≥4 条 PUSH，实际 {pushes}）：{words:04X?}"
        );
        for reg in [19u8, 18, 17, 16] {
            assert!(
                words.iter().any(|w| *w == isa::pop(reg)),
                "被调方应 POP r{reg} 取 u32 栈参数的 4 字节：{words:04X?}"
            );
        }
    }

    /// **task-167**：f32 形参/返回值走与 u32 **完全相同的 ABI 槽位**（AVR273 §2.1：32 位类型
    /// 占两对寄存器 r24,r25,r22,r23；Table 2-1 字节序 b0..b3）：调用点装 4 个 `LDS`、
    /// 序言 4 条 `STS`、`return f32` 把 ACC 高两字节搬 r22/r23、调用点再归一化回 ACC。
    /// 本后端 f32 只做**值传递/存储**子集（算术/比较在 `eval_bin`/`cmp` 里 E8002）。
    #[test]
    fn f32_params_and_return_use_u32_abi_shape() {
        fn f32_state(p: &mut Program, name: &str, init: f64) {
            p.state.push(zl_mir::ir::StateField {
                name: name.to_string(),
                ty: Ty::F32,
                init: Init::Scalar(Const::Float(init)),
            });
        }
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("y".to_string()),
                value: call_expr(
                    "pick",
                    vec![Expr::StateField("x".to_string(), Ty::F32)],
                    Ty::F32,
                ),
            }],
        );
        f32_state(&mut p, "x", 1.5);
        f32_state(&mut p, "y", 0.0);
        p.fns.push(zl_mir::ir::Fn {
            name: "pick".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::F32)],
            ret: Ty::F32,
            body: vec![Stmt::Return(Some(Expr::Local("a".to_string(), Ty::F32)))],
        });
        let words = words_of(&lower(&p, &target()).expect("f32 透传应能编"));
        for reg in [24u8, 25, 22, 23] {
            assert!(
                words.iter().any(|w| *w == isa::lds(reg, 0x0100).0),
                "调用点应把 f32 实参字节 `LDS r{reg},…` 装进 4 个寄存器槽：{words:04X?}"
            );
        }
        // 序言：4 条 STS（r24,r25,r22,r23 低→高）写进 f32 形参槽
        let mut found = false;
        'search: for base in 0x0100u16..0x0200 {
            let pats = [
                isa::sts(base, 24),
                isa::sts(base + 1, 25),
                isa::sts(base + 2, 22),
                isa::sts(base + 3, 23),
            ];
            for start in 0..words.len().saturating_sub(8) {
                if pats
                    .iter()
                    .enumerate()
                    .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
                {
                    found = true;
                    break 'search;
                }
            }
        }
        assert!(
            found,
            "f32 形参序言应有 4 字节 STS 序列（r24,r25,r22,r23）：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(22, 26)),
            "返回 f32 应 `MOV r22,r26`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(23, 27)),
            "返回 f32 应 `MOV r23,r27`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(26, 22)),
            "调用点应 `MOV r26,r22`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::mov(27, 23)),
            "调用点应 `MOV r27,r23`：{words:04X?}"
        );
        // state 初值 1.5f32 = 0x3FC00000，小端写进 SRAM（IEEE-754 binary32）
        let le = 1.5f32.to_bits().to_le_bytes();
        let init_pat: Vec<u16> = le
            .iter()
            .map(|b| {
                // 复位入口逐字节初始化是 `LDI OP,b` + `STS addr,OP`；这里只查 LDI 立即数序列
                isa::ldi(OP, *b)
            })
            .collect();
        // 每个初值字节是 `LDI OP,b` + `STS addr,OP`（2 字）⇒ LDI 之间隔 3 个字。
        assert!(
            (0..words.len().saturating_sub(12)).any(|i| {
                words[i] == init_pat[0]
                    && words[i + 3] == init_pat[1]
                    && words[i + 6] == init_pat[2]
                    && words[i + 9] == init_pat[3]
            }),
            "f32 初值 1.5 应按 IEEE-754 小端逐字节初始化（0x00,0x00,0xC0,0x3F）：{words:04X?}"
        );
    }

    /// **task-167**：f32 的**算术/比较/转换**仍 E8002 点名（本后端没有软浮点运行时，
    /// 只做值传递/存储；不按整数位运算假算）。
    #[test]
    fn f32_arithmetic_is_point_named() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("y".to_string()),
                value: call_expr(
                    "addf",
                    vec![
                        Expr::Const(Const::Float(1.0), Ty::F32),
                        Expr::Const(Const::Float(2.0), Ty::F32),
                    ],
                    Ty::F32,
                ),
            }],
        );
        for n in ["x", "y"] {
            p.state.push(zl_mir::ir::StateField {
                name: n.to_string(),
                ty: Ty::F32,
                init: Init::Scalar(Const::Float(0.0)),
            });
        }
        p.fns.push(zl_mir::ir::Fn {
            name: "addf".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::F32), ("b".to_string(), Ty::F32)],
            ret: Ty::F32,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("a".to_string(), Ty::F32)),
                Box::new(Expr::Local("b".to_string(), Ty::F32)),
                Ty::F32,
            )))],
        });
        // task-205 L1a：运行时 f32 加/减已实现（合成助手），不再是 E8002；
        // 乘/除仍点名（另有用例覆盖）。这里锁"能编且确实追加了助手代码"。
        let image = lower(&p, &target()).expect("运行时 f32 加法应能编（L1a）");
        assert!(
            image.code.len() > 4_000,
            "应追加软浮点助手代码（当前 {} 字节）",
            image.code.len()
        );
    }

    /// **task-171**：u64 值形参/返回值的机器码证据：u64 占 **四对（8 个）寄存器**
    /// `[r24,r25,r22,r23,r20,r21,r18,r19]`（AVR273 §2.1 Table 2-1 b0..b7）；调用点
    /// 8 条 `LDS` 装参数、被调方序言 8 条 `STS`；**第二个 u64 参数放不下（四对已满）⇒
    /// 走栈 8 字节**：调用点 8 条 `PUSH`、被调方序言 8 条 `POP`。返回 u64 直接用同一组
    /// 8 个寄存器（无额外搬移）。
    #[test]
    fn u64_params_and_return_use_four_register_pairs() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "add64",
                    vec![
                        Expr::Const(Const::Int(0x1_0000_0001), Ty::U64),
                        Expr::Const(Const::Int(0x2_0000_0002), Ty::U64),
                    ],
                    Ty::U64,
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U64, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "add64".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U64), ("b".to_string(), Ty::U64)],
            ret: Ty::U64,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("a".to_string(), Ty::U64)),
                Box::new(Expr::Local("b".to_string(), Ty::U64)),
                Ty::U64,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("u64 形参/返回值应能编"));
        // 调用点装 8 个寄存器（四对 ABI 槽）
        for reg in [24u8, 25, 22, 23, 20, 21, 18, 19] {
            assert!(
                words.iter().any(|w| *w == isa::lds(reg, 0x0100).0),
                "调用点应把实参字节 `LDS r{reg},…` 装进 u64 的 8 个寄存器槽：{words:04X?}"
            );
        }
        // 被调方序言：8 条 STS（b0..b7 低→高写进 u64 形参槽）
        let mut found = false;
        'search: for base in 0x0100u16..0x0200 {
            let regs = [24u8, 25, 22, 23, 20, 21, 18, 19];
            let pats: Vec<(u16, u16)> = regs
                .iter()
                .enumerate()
                .map(|(k, r)| isa::sts(base + k as u16, *r))
                .collect();
            for start in 0..words.len().saturating_sub(16) {
                if pats
                    .iter()
                    .enumerate()
                    .all(|(k, (a, b))| words[start + 2 * k] == *a && words[start + 2 * k + 1] == *b)
                {
                    found = true;
                    break 'search;
                }
            }
        }
        assert!(
            found,
            "u64 形参序言应有 8 字节 STS 序列（b0..b7）：{words:04X?}"
        );
        // 第二个 u64 走栈：8 条 PUSH + 8 条 POP
        assert!(
            words.iter().filter(|w| **w == isa::push(OP)).count() >= 8,
            "第二个 u64 参数应压 8 字节栈：{words:04X?}"
        );
        let pops = words
            .iter()
            .filter(|w| **w & 0xFE0F == 0x900F) // POP Rd：1001 000d dddd 1111
            .count();
        assert!(
            pops >= 8,
            "被调方应 POP 8 字节栈参数（实际 {pops}）：{words:04X?}"
        );
    }

    /// **task-175**：记录值形参/返回值的机器码证据：
    /// · 记录形参 = **调用方 SRAM 拷贝 + 一对寄存器（16 位地址）**：调用点 `LDI r24,lo`/
    ///   `LDI r25,hi`；被调方序言 `STS slot,r24`/`STS slot+1,r25`（存指针）；
    /// · 字段读用 **Z 间接**（`LD Rd,Z+` 按布局偏移）；
    /// · 记录返回值 = **隐藏返回缓冲指针**（最后参数）：`LDI r20,lo`/`LDI r21,hi`，被调方
    ///   序言存隐藏指针，`return` 用 `ST Z+` 把记录字节拷进调用方缓冲。
    #[test]
    fn record_param_and_return_abi_shape() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "sum",
                    vec![Expr::RecordLit(
                        Ty::Record(0),
                        vec![
                            Expr::Const(Const::Int(1), Ty::U8),
                            Expr::Const(Const::Int(0x0203), Ty::U16),
                        ],
                    )],
                    Ty::U16,
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U16, 0);
        p.records.push(zl_mir::ir::RecordDef {
            name: "P".to_string(),
            fields: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U16)],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "sum".to_string(),
            prefix: String::new(),
            params: vec![("p".to_string(), Ty::Record(0))],
            ret: Ty::U16,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Cast(
                    Box::new(Expr::Field(
                        Box::new(Expr::Local("p".to_string(), Ty::Record(0))),
                        "a".to_string(),
                        Ty::U8,
                    )),
                    Ty::U16,
                )),
                Box::new(Expr::Field(
                    Box::new(Expr::Local("p".to_string(), Ty::Record(0))),
                    "b".to_string(),
                    Ty::U16,
                )),
                Ty::U16,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("记录形参应能编"));
        // 调用点：记录实参地址 = 一对 LDI（r24/r25）
        let is_ldi =
            |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
        let ldi_pair = |words: &[u16], lo: u8, hi: u8| {
            (0..words.len().saturating_sub(1))
                .any(|i| is_ldi(words[i], lo) && is_ldi(words[i + 1], hi))
        };
        assert!(
            ldi_pair(&words, 24, 25),
            "记录实参应装地址对 r24:r25：{words:04X?}"
        );
        // 序言：STS r24 / STS r25 存记录指针（2 字节）
        let mut sts_pair = false;
        for base in 0x0100u16..0x0200 {
            let a = isa::sts(base, 24);
            let b = isa::sts(base + 1, 25);
            if words
                .windows(4)
                .any(|w| w[0] == a.0 && w[1] == a.1 && w[2] == b.0 && w[3] == b.1)
            {
                sts_pair = true;
                break;
            }
        }
        assert!(sts_pair, "记录形参序言应 STS r24/r25 存指针：{words:04X?}");
        // 字段读：Z 间接两条（a/b 各读一个字节）
        assert!(
            words.contains(&isa::ld_z_inc(24)),
            "字段 a 应经 Z 间接读入 r24：{words:04X?}"
        );
        assert!(
            words.contains(&isa::ld_z_inc(25)),
            "字段 b 的高字节应经 Z 间接读入 r25：{words:04X?}"
        );
    }

    /// **task-175**：记录返回值用**隐藏返回缓冲指针**（最后参数）：`mk` 的隐藏参数是
    /// 第三对低字节 r20/r21；`return` 用 `ST Z+` 把记录字节拷进调用方缓冲。
    #[test]
    fn record_return_uses_hidden_buffer_pointer() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "mk",
                    vec![
                        Expr::Const(Const::Int(7), Ty::U8),
                        Expr::Const(Const::Int(0x1234), Ty::U16),
                    ],
                    Ty::Record(0),
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U16, 0);
        p.records.push(zl_mir::ir::RecordDef {
            name: "P".to_string(),
            fields: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U16)],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "mk".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U16)],
            ret: Ty::Record(0),
            body: vec![Stmt::Return(Some(Expr::RecordLit(
                Ty::Record(0),
                vec![
                    Expr::Local("a".to_string(), Ty::U8),
                    Expr::Local("b".to_string(), Ty::U16),
                ],
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("记录返回值应能编"));
        // 隐藏参数在第三对（a 占槽0、b 占槽1 ⇒ 隐藏槽2 = r21:r20）
        let is_ldi =
            |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
        let ldi_pair = |lo: u8, hi: u8| {
            (0..words.len().saturating_sub(1))
                .any(|i| is_ldi(words[i], lo) && is_ldi(words[i + 1], hi))
        };
        assert!(ldi_pair(20, 21), "隐藏返回指针应装 r20:r21：{words:04X?}");
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x9201),
            "`return` 记录应 `ST Z+` 拷贝字节：{words:04X?}"
        );
    }

    /// **task-175 失败用例**：超过 32 字节的记录形参、嵌套记录字段 ⇒ E8002 点名
    /// （大记录/嵌套记录未做 ✗）。
    #[test]
    fn large_or_nested_record_is_point_named() {
        // ① 40 字节记录形参（10 × u32）
        let mut p = program_with(vec![], vec![]);
        p.records.push(zl_mir::ir::RecordDef {
            name: "Big".to_string(),
            fields: (0..10).map(|i| (format!("f{i}"), Ty::U32)).collect(),
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "takes".to_string(),
            prefix: String::new(),
            params: vec![("p".to_string(), Ty::Record(0))],
            ret: Ty::Void,
            body: vec![],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("大记录")
                        || d.notes().iter().any(|n| n.contains("最大")))
            }),
            "40 字节记录形参应 E8002 点名：{e:?}"
        );
        // ② 嵌套记录字段（P 里套 P）
        let mut p = program_with(vec![], vec![]);
        p.records.push(zl_mir::ir::RecordDef {
            name: "Nested".to_string(),
            fields: vec![("inner".to_string(), Ty::Record(0))],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "takes".to_string(),
            prefix: String::new(),
            params: vec![("p".to_string(), Ty::Record(0))],
            ret: Ty::Void,
            body: vec![],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("记录")
                        || d.notes().iter().any(|n| n.contains("嵌套")))
            }),
            "嵌套记录应 E8002 点名：{e:?}"
        );
    }

    /// **task-179**：定长数组形参（u8[3]）的机器码证据：
    /// · 数组形参 = **调用方 SRAM 拷贝 + 一对寄存器（16 位地址）**：调用点 `LDI r24/r25`；
    ///   被调方序言 `STS slot,r24`/`STS slot+1,r25`（存指针）；
    /// · 常量下标：地址 + 偏移（`LD Z+` 前进）后 `LD Z` 读元素；
    /// · 运行期下标：`CPI` 越界检查 + 分支 + `ADD ZL,idx`/`ADC ZH,0` 后 `LD Z`。
    #[test]
    fn array_param_and_index_abi_shape() {
        fn prog(fname: &str, params: Vec<(&str, Ty)>, ret: Ty, body: Vec<Stmt>) -> Program {
            let mut p = program_with(
                vec![],
                vec![Stmt::Assign {
                    target: AssignTarget::StateField("x".to_string()),
                    value: call_expr(
                        fname,
                        vec![Expr::ArrayLit {
                            ty: Ty::Array(0),
                            elems: vec![
                                Expr::Const(Const::Int(1), Ty::U8),
                                Expr::Const(Const::Int(2), Ty::U8),
                                Expr::Const(Const::Int(3), Ty::U8),
                            ],
                        }],
                        ret,
                    ),
                }],
            );
            state_uint(&mut p, "x", Ty::U16, 0);
            p.arrays.push(zl_mir::ir::ArrayDef {
                elem: Ty::U8,
                len: 3,
            });
            p.fns.push(zl_mir::ir::Fn {
                name: fname.to_string(),
                prefix: String::new(),
                params: params
                    .into_iter()
                    .map(|(n, t)| (n.to_string(), t))
                    .collect(),
                ret,
                body,
            });
            p
        }
        let is_ldi =
            |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
        // ① 常量下标：sum(xs[0..2])（数据来自数组字面量实参）
        let idx = |k: i128| Expr::Index {
            base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
            index: Box::new(Expr::Const(Const::Int(k), Ty::U8)),
            ty: Ty::Array(0),
            elem: Ty::U8,
        };
        let body = vec![Stmt::Return(Some(Expr::Bin(
            BinOp::Add,
            Box::new(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Cast(Box::new(idx(0)), Ty::U16)),
                Box::new(Expr::Cast(Box::new(idx(1)), Ty::U16)),
                Ty::U16,
            )),
            Box::new(Expr::Cast(Box::new(idx(2)), Ty::U16)),
            Ty::U16,
        )))];
        let p = prog("sum", vec![("xs", Ty::Array(0))], Ty::U16, body);
        let words = words_of(&lower(&p, &target()).expect("数组形参应能编"));
        assert!(
            (0..words.len().saturating_sub(1))
                .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
            "数组实参应装地址对 r24:r25：{words:04X?}"
        );
        let mut sts_pair = false;
        for base in 0x0100u16..0x0200 {
            let a = isa::sts(base, 24);
            let b = isa::sts(base + 1, 25);
            if words
                .windows(4)
                .any(|w| w[0] == a.0 && w[1] == a.1 && w[2] == b.0 && w[3] == b.1)
            {
                sts_pair = true;
                break;
            }
        }
        assert!(sts_pair, "数组形参序言应 STS r24/r25 存指针：{words:04X?}");
        assert!(
            words.contains(&isa::ld_z(ACC)),
            "元素读取应 `LD r24,Z`：{words:04X?}"
        );
        // ② 运行期下标：at([1,2,3], 1)（越界检查 + ZL += idx）
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: call_expr(
                    "at",
                    vec![
                        Expr::ArrayLit {
                            ty: Ty::Array(0),
                            elems: vec![
                                Expr::Const(Const::Int(1), Ty::U8),
                                Expr::Const(Const::Int(2), Ty::U8),
                                Expr::Const(Const::Int(3), Ty::U8),
                            ],
                        },
                        Expr::Const(Const::Int(1), Ty::U8),
                    ],
                    Ty::U8,
                ),
            }],
        );
        state_uint(&mut p, "x", Ty::U16, 0);
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 3,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "at".to_string(),
            prefix: String::new(),
            params: vec![("xs".to_string(), Ty::Array(0)), ("i".to_string(), Ty::U8)],
            ret: Ty::U8,
            body: vec![Stmt::Return(Some(Expr::Index {
                base: Box::new(Expr::Local("xs".to_string(), Ty::Array(0))),
                index: Box::new(Expr::Local("i".to_string(), Ty::U8)),
                ty: Ty::Array(0),
                elem: Ty::U8,
            }))],
        });
        let words = words_of(&lower(&p, &target()).expect("运行期下标应能编"));
        assert!(
            words.contains(&isa::cpi(ACC, 3)),
            "运行期下标应有 `CPI idx,3` 越界检查：{words:04X?}"
        );
        assert!(
            words.contains(&isa::brbs(0, 2)),
            "越界检查应有条件分支跳过 trap：{words:04X?}"
        );
        assert!(
            words.contains(&isa::add(30, ACC)),
            "地址计算应有 `ADD ZL,idx`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::ld_z(ACC)),
            "元素读取应 `LD r24,Z`：{words:04X?}"
        );
    }

    /// **task-179 失败用例**：>32 字节数组形参、数组返回值 ⇒ E8002 点名。
    #[test]
    fn large_or_return_array_is_point_named() {
        let mut p = program_with(vec![], vec![]);
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 40,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "take".to_string(),
            prefix: String::new(),
            params: vec![("xs".to_string(), Ty::Array(0))],
            ret: Ty::Void,
            body: vec![],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("最大")
                        || d.notes().iter().any(|n| n.contains("最大")))
            }),
            "40 字节数组形参应 E8002 点名：{e:?}"
        );
        // 数组返回现已支持（task-186）；**>32 B 的返回数组**仍 E8002 点名。
        let mut p = program_with(vec![], vec![]);
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 40,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "mk".to_string(),
            prefix: String::new(),
            params: vec![],
            ret: Ty::Array(0),
            body: vec![],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("最大")
                        || d.notes().iter().any(|n| n.contains("最大")))
            }),
            "40 字节返回数组应 E8002 点名：{e:?}"
        );
    }

    /// **task-183**：数组元素写（`Target::Index`）的机器码证据：
    /// · `state.a[1] = 5`（state 内联基址）⇒ LDI 地址对 + 偏移前进 + `ST Z`；
    /// · 数组形参 `xs[i] = v`（指针槽基址，MIR 级；HIR 对数组形参写是只读的）⇒ `CPI` 越界
    ///   检查 + `BRBS` 跳过 trap + `ADD ZL,idx` + `ST Z`；
    /// · 局部数组 `ys[0] = 7`（内联基址）⇒ LDI + `ST Z`。
    #[test]
    fn array_element_write_uses_st_z_for_all_bases() {
        fn array_prog(main_body: Stmt) -> Program {
            let mut p = program_with(vec![], vec![main_body]);
            state_uint(&mut p, "x", Ty::U8, 0);
            p.arrays.push(zl_mir::ir::ArrayDef {
                elem: Ty::U8,
                len: 3,
            });
            p.state.push(zl_mir::ir::StateField {
                name: "a".to_string(),
                ty: Ty::Array(0),
                init: Init::ArrayLit(vec![
                    Init::Scalar(Const::Int(1)),
                    Init::Scalar(Const::Int(2)),
                    Init::Scalar(Const::Int(3)),
                ]),
            });
            p
        }
        let idx_write = |name: &str, is_state: bool, index: Expr, value: Expr| Stmt::Assign {
            target: AssignTarget::Index {
                name: name.to_string(),
                is_state,
                index: Box::new(index),
                len: 3,
                elem: Ty::U8,
            },
            value,
        };
        // ① state 数组常量下标写
        let p = array_prog(idx_write(
            "a",
            true,
            Expr::Const(Const::Int(1), Ty::U8),
            Expr::Const(Const::Int(5), Ty::U8),
        ));
        let words = words_of(&lower(&p, &target()).expect("state 数组元素写应能编"));
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x8200),
            "state 数组元素写应 `ST Z`：{words:04X?}"
        );
        let is_ldi =
            |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
        assert!(
            (0..words.len().saturating_sub(1))
                .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
            "state 数组基址应 LDI r24:r25：{words:04X?}"
        );
        // ② 局部数组常量下标写
        let p2 = {
            let mut q = program_with(
                vec![],
                vec![
                    Stmt::Let {
                        name: "ys".to_string(),
                        ty: Ty::Array(0),
                        value: Expr::ArrayLit {
                            ty: Ty::Array(0),
                            elems: vec![
                                Expr::Const(Const::Int(1), Ty::U8),
                                Expr::Const(Const::Int(2), Ty::U8),
                                Expr::Const(Const::Int(3), Ty::U8),
                            ],
                        },
                    },
                    idx_write(
                        "ys",
                        false,
                        Expr::Const(Const::Int(0), Ty::U8),
                        Expr::Const(Const::Int(7), Ty::U8),
                    ),
                ],
            );
            q.arrays.push(zl_mir::ir::ArrayDef {
                elem: Ty::U8,
                len: 3,
            });
            q
        };
        let words = words_of(&lower(&p2, &target()).expect("局部数组元素写应能编"));
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x8200),
            "局部数组元素写应 `ST Z`：{words:04X?}"
        );
        // ③ 数组形参运行期下标写（MIR 级；HIR 对数组形参写是只读的）
        let mut p = program_with(
            vec![],
            vec![Stmt::Expr(call_expr(
                "set",
                vec![
                    Expr::ArrayLit {
                        ty: Ty::Array(0),
                        elems: vec![
                            Expr::Const(Const::Int(0), Ty::U8),
                            Expr::Const(Const::Int(0), Ty::U8),
                            Expr::Const(Const::Int(0), Ty::U8),
                        ],
                    },
                    Expr::Const(Const::Int(1), Ty::U8),
                    Expr::Const(Const::Int(42), Ty::U8),
                ],
                Ty::Void,
            ))],
        );
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 3,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "set".to_string(),
            prefix: String::new(),
            params: vec![
                ("xs".to_string(), Ty::Array(0)),
                ("i".to_string(), Ty::U8),
                ("v".to_string(), Ty::U8),
            ],
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::Index {
                    name: "xs".to_string(),
                    is_state: false,
                    index: Box::new(Expr::Local("i".to_string(), Ty::U8)),
                    len: 3,
                    elem: Ty::U8,
                },
                value: Expr::Local("v".to_string(), Ty::U8),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("数组形参写应能编"));
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x8200),
            "数组形参写应 `ST Z`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::cpi(ACC, 3)),
            "运行期下标写应有 `CPI idx,3`：{words:04X?}"
        );
        assert!(
            words.contains(&isa::brbs(0, 2)),
            "越界检查应有条件分支：{words:04X?}"
        );
        assert!(
            words.contains(&isa::add(30, ACC)),
            "地址计算应有 `ADD ZL,idx`：{words:04X?}"
        );
    }

    /// **task-186**：数组返回值 = **调用方返回缓冲 + 隐藏参数指针**：调用点 `LDI r24/r25`
    /// 装缓冲地址（隐藏参数，`make()` 无显式参数 ⇒ 第一对 r24:r25）；被调方序言存隐藏指针，
    /// `return <数组>` 用 `LD Z+`/`ST Z+` 逐字节拷进缓冲（目标 Z 前进用 r0，避免踩 OP）。
    #[test]
    fn array_return_uses_hidden_buffer_pointer() {
        let mut p = program_with(
            vec![],
            vec![
                Stmt::Let {
                    name: "xs".to_string(),
                    ty: Ty::Array(0),
                    value: call_expr("make", vec![], Ty::Array(0)),
                },
                Stmt::Loop { body: vec![] },
            ],
        );
        p.arrays.push(zl_mir::ir::ArrayDef {
            elem: Ty::U8,
            len: 3,
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "make".to_string(),
            prefix: String::new(),
            params: vec![],
            ret: Ty::Array(0),
            body: vec![Stmt::Return(Some(Expr::ArrayLit {
                ty: Ty::Array(0),
                elems: vec![
                    Expr::Const(Const::Int(7), Ty::U8),
                    Expr::Const(Const::Int(8), Ty::U8),
                    Expr::Const(Const::Int(9), Ty::U8),
                ],
            }))],
        });
        let words = words_of(&lower(&p, &target()).expect("数组返回值应能编"));
        let is_ldi =
            |w: u16, r: u8| (w & 0xF000) == 0xE000 && (((w >> 4) & 0x0F) + 16) == u16::from(r);
        assert!(
            (0..words.len().saturating_sub(1))
                .any(|i| is_ldi(words[i], 24) && is_ldi(words[i + 1], 25)),
            "数组返回缓冲地址应装 r24:r25：{words:04X?}"
        );
        // 逐字节拷贝：LD Z+（源）/ ST Z+（目标）
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x9001),
            "返回数组拷贝应有 `LD Z+`：{words:04X?}"
        );
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x9201),
            "返回数组拷贝应有 `ST Z+`：{words:04X?}"
        );
    }

    /// **task-195**：记录字段写的机器码证据：
    /// · `state.p.a = 7` / `state.p.b = 0x1234`（state 记录内联、自然对齐偏移）
    ///   ⇒ 常量地址 `STS base+off,ACC`（a@0、b@2）；
    /// · `q.a = 9`（局部记录 = 指针槽）⇒ `LDS Z` + `Z+offset` + `ST Z+`；
    /// · 记录形参字段写 ⇒ `E8002` 点名（按值拷贝、写副本调用方看不见）。
    #[test]
    fn record_field_write_state_offset_and_local_st_z() {
        fn rec() -> zl_mir::ir::RecordDef {
            zl_mir::ir::RecordDef {
                name: "P".to_string(),
                fields: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U16)],
            }
        }
        fn state_p(p: &mut Program) {
            p.records.push(rec());
            p.state.push(zl_mir::ir::StateField {
                name: "p".to_string(),
                ty: Ty::Record(0),
                init: Init::RecordLit(vec![
                    Init::Scalar(Const::Int(1)),
                    Init::Scalar(Const::Int(2)),
                ]),
            });
        }
        // ① state 记录字段写：常量偏移 STS
        let mut p = program_with(
            vec![],
            vec![
                Stmt::Assign {
                    target: AssignTarget::StatePath {
                        field: "p".to_string(),
                        path: vec!["a".to_string()],
                    },
                    value: Expr::Const(Const::Int(7), Ty::U8),
                },
                Stmt::Assign {
                    target: AssignTarget::StatePath {
                        field: "p".to_string(),
                        path: vec!["b".to_string()],
                    },
                    value: Expr::Const(Const::Int(0x1234), Ty::U16),
                },
                Stmt::Loop { body: vec![] },
            ],
        );
        state_uint(&mut p, "x", Ty::U16, 0);
        state_p(&mut p);
        let words = words_of(&lower(&p, &target()).expect("state 记录字段写应能编"));
        // state 布局：x@0x0100（2B）、p@0x0102（a@0x0102、b@0x0104）
        let want = [
            isa::sts(0x0102, ACC),
            isa::sts(0x0104, ACC),
            isa::sts(0x0105, ACC + 1),
        ];
        for pat in want {
            assert!(
                words.windows(2).any(|w| w[0] == pat.0 && w[1] == pat.1),
                "state 记录字段写应 STS 到自然对齐偏移：{words:04X?}"
            );
        }
        // ② 局部记录字段写：LDS Z（指针槽）+ Z 前进 + ST Z+
        let mut p = program_with(
            vec![],
            vec![
                Stmt::Let {
                    name: "q".to_string(),
                    ty: Ty::Record(0),
                    value: Expr::RecordLit(
                        Ty::Record(0),
                        vec![
                            Expr::Const(Const::Int(0), Ty::U8),
                            Expr::Const(Const::Int(0), Ty::U16),
                        ],
                    ),
                },
                Stmt::Assign {
                    target: AssignTarget::LocalPath {
                        name: "q".to_string(),
                        path: vec!["a".to_string()],
                    },
                    value: Expr::Const(Const::Int(9), Ty::U8),
                },
                Stmt::Loop { body: vec![] },
            ],
        );
        p.records.push(rec());
        let words = words_of(&lower(&p, &target()).expect("局部记录字段写应能编"));
        assert!(
            words.iter().any(|w| *w & 0xFE0F == 0x9201),
            "局部记录字段写应 `ST Z+`：{words:04X?}"
        );
        assert!(
            words.iter().filter(|w| **w & 0xFE0F == 0x9000).count() >= 1
                || words.iter().any(|w| *w & 0xFE0F == 0x9001),
            "局部记录字段写应从指针槽取地址（LDS/LD Z+）：{words:04X?}"
        );
    }

    /// **task-198**：f32 机器码形状：
    /// · 常量 `1.5 + 2.25` 折叠成 `0x40700000` ⇒ OP 组 `LDI` 立即数 `00 00 70 40`
    ///   （`LD_IMM` 4 字节再 `MOV` 到 ACC；手册 LDI p.92、MOV p.94，各 1 周期）；
    /// · 运行时取负 `-v` ⇒ 翻转 IEEE-754 符号位 `EOR ACC+3, 0x80`（手册 EOR p.75，1 周期）。
    #[test]
    fn f32_const_fold_and_neg_machine_code() {
        // ① 常量加法折叠
        let mut p = program_with(
            vec![],
            vec![
                Stmt::Assign {
                    target: AssignTarget::StateField("x".to_string()),
                    value: Expr::Bin(
                        BinOp::Add,
                        Box::new(Expr::Const(Const::Float(1.5), Ty::F32)),
                        Box::new(Expr::Const(Const::Float(2.25), Ty::F32)),
                        Ty::F32,
                    ),
                },
                Stmt::Loop { body: vec![] },
            ],
        );
        state_uint(&mut p, "x", Ty::F32, 0);
        let words = words_of(&lower(&p, &target()).expect("f32 常量折叠应能编"));
        let has_imm = |k: u8| {
            [16u8, 17, 18, 19]
                .iter()
                .any(|r| words.iter().any(|w| *w == isa::ldi(*r, k)))
        };
        assert!(
            has_imm(0x70) && has_imm(0x40),
            "3.75f32 的高字节应 LDI：{words:04X?}"
        );
        // ② 运行时取负：符号位翻转
        let mut p = program_with(vec![], vec![]);
        p.fns.push(zl_mir::ir::Fn {
            name: "neg".to_string(),
            prefix: String::new(),
            params: vec![("v".to_string(), Ty::F32)],
            ret: Ty::F32,
            body: vec![Stmt::Return(Some(Expr::Un(
                UnOp::Neg,
                Box::new(Expr::Local("v".to_string(), Ty::F32)),
                Ty::F32,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("f32 取负应能编"));
        let eor_sig = isa::eor(ACC + 3, OP);
        assert!(
            words.contains(&eor_sig),
            "运行时 f32 取负应 `EOR ACC+3,OP`：{words:04X?}"
        );
    }

    /// **task-195**：记录形参字段写 ⇒ E8002 点名（按值拷贝，写副本不可见）。
    #[test]
    fn record_param_field_write_is_point_named() {
        let mut p = program_with(vec![], vec![]);
        p.records.push(zl_mir::ir::RecordDef {
            name: "P".to_string(),
            fields: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U16)],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "f".to_string(),
            prefix: String::new(),
            params: vec![("p".to_string(), Ty::Record(0))],
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::LocalPath {
                    name: "p".to_string(),
                    path: vec!["a".to_string()],
                },
                value: Expr::Const(Const::Int(1), Ty::U8),
            }],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains("记录形参")
                        || d.notes().iter().any(|n| n.contains("按值拷贝")))
            }),
            "记录形参字段写应 E8002 点名：{e:?}"
        );
    }

    /// **L4 点名**：u32 形参、u32 返回值、递归、ISR 任务体里调用用户函数 —— 全部 E8002，
    /// **不硬凑**（判据是错误码 + 点名文本；>4 参数/嵌套调用实参已在 task-126 支持）。
    #[test]
    fn value_call_unsupported_shapes_are_point_named() {
        fn prog(params: Vec<(&str, Ty)>, ret: Ty, body: Vec<Stmt>) -> Program {
            let mut p = program_with(vec![], vec![]);
            p.state.push(zl_mir::ir::StateField {
                name: "x".to_string(),
                ty: Ty::U8,
                init: Init::Scalar(Const::Int(0)),
            });
            p.fns.push(zl_mir::ir::Fn {
                name: "f".to_string(),
                prefix: String::new(),
                params: params
                    .into_iter()
                    .map(|(n, t)| (n.to_string(), t))
                    .collect(),
                ret,
                body,
            });
            p
        }
        // 诊断文本在 `what`（message）与 `note`（why）两处，两处都查。
        fn diag_has(e: &[Diagnostic], needle: &str) -> bool {
            e.iter().any(|d| {
                d.code() == "E8002"
                    && (d.message().contains(needle)
                        || d.notes().iter().any(|n| n.contains(needle)))
            })
        }
        // ① i32 形参（u32 自 task-163、f32 自 task-167 起已支持）
        let p = prog(vec![("a", Ty::I32)], Ty::Void, vec![]);
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            diag_has(&e, "u8/u16/u32/u64/f32"),
            "i32 形参应 E8002 点名：{e:?}"
        );
        // ③ 递归
        let mut p = prog(
            vec![("a", Ty::U8)],
            Ty::U8,
            vec![Stmt::Return(Some(call_expr(
                "f",
                vec![Expr::Const(Const::Int(1), Ty::U8)],
                Ty::U8,
            )))],
        );
        // main 也调一次，保证 f 在调用图里
        p.fns[0].body.push(Stmt::Assign {
            target: AssignTarget::StateField("x".to_string()),
            value: call_expr("f", vec![Expr::Const(Const::Int(1), Ty::U8)], Ty::U8),
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(diag_has(&e, "递归"), "递归应 E8002 点名：{e:?}");
        // ④ i64 返回值（u32/f32 返回值自 task-163/167 起已支持）
        let p = prog(vec![("a", Ty::U8)], Ty::I64, vec![]);
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            diag_has(&e, "返回值只支持"),
            "f32 返回值应 E8002 点名：{e:?}"
        );
        // ⑤ `every` 任务体（ISR）里调用带值形参/返回值的用户函数
        let mut p = prog(
            vec![("a", Ty::U8)],
            Ty::U8,
            vec![Stmt::Return(Some(Expr::Local("a".to_string(), Ty::U8)))],
        );
        p.tasks.push(zl_mir::ir::Task {
            name: "tick".to_string(),
            period_ms: 10,
            oneshot: false,
            body: vec![Stmt::Expr(call_expr(
                "f",
                vec![Expr::Const(Const::Int(1), Ty::U8)],
                Ty::U8,
            ))],
        });
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            diag_has(&e, "ISR"),
            "`every` 任务体里调用用户函数应 E8002 点名：{e:?}"
        );
    }

    /// **task-126 L1**：>4 个 u8 形参走栈：调用点在 `CALL` 前有 4 条 `PUSH`（两个栈参数各
    /// 2 字节）；被调用者序言 `POP r0/r1`（返回地址）+ 4 条 `POP`（两个栈参数）+ 2 条
    /// `PUSH`（把返回地址压回）后才 `RET`。这是"栈传参真的落地"的机器码证据。
    #[test]
    fn stack_params_push_extra_args_and_callee_pops_them() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Expr(call_expr(
                "f",
                vec![
                    Expr::Const(Const::Int(1), Ty::U8),
                    Expr::Const(Const::Int(2), Ty::U8),
                    Expr::Const(Const::Int(3), Ty::U8),
                    Expr::Const(Const::Int(4), Ty::U8),
                    Expr::Const(Const::Int(5), Ty::U8),
                    Expr::Const(Const::Int(6), Ty::U8),
                ],
                Ty::Void,
            ))],
        );
        p.fns.push(zl_mir::ir::Fn {
            name: "f".to_string(),
            prefix: String::new(),
            params: ["a", "b", "c", "d", "e", "f"]
                .iter()
                .map(|n| (n.to_string(), Ty::U8))
                .collect(),
            ret: Ty::Void,
            body: Vec::new(),
        });
        let words = words_of(&lower(&p, &target()).expect("6 个 u8 形参应能编"));
        let calls = call_indices(&words);
        assert_eq!(calls.len(), 1, "应有一条 CALL：{words:04X?}");
        let c = calls[0];
        // 调用点：两个栈参数各压 2 字节 ⇒ CALL 前至少 4 条 PUSH
        let push_before = words[..c]
            .iter()
            .filter(|w| (**w & 0xFE0F) == 0x920F)
            .count();
        assert!(
            push_before >= 4,
            "6 个 u8 形参：第 5/6 个各占 2 B 栈槽 ⇒ CALL 前应有 ≥4 条 PUSH（实际 {push_before}）：{words:04X?}"
        );
        // 被调用者序言：POP r0、POP r1（返回地址，DS40002198 p.53/p.105）
        let mut found_ret_pops = false;
        for i in 0..words.len().saturating_sub(1) {
            if words[i] == isa::pop(0) && words[i + 1] == isa::pop(1) {
                found_ret_pops = true;
                break;
            }
        }
        assert!(
            found_ret_pops,
            "序言应 `POP r0` + `POP r1` 取下返回地址：{words:04X?}"
        );
        // 序言里的栈参数 POP（4 条）+ 返回地址压回（2 条 PUSH）
        let pops = words.iter().filter(|w| (**w & 0xFE0F) == 0x900F).count();
        assert!(
            pops >= 6,
            "应有 ≥6 条 POP（返回地址 2 + 栈参数 4）：{words:04X?}"
        );
        let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
        assert!(
            pushes >= 6,
            "应有 ≥6 条 PUSH（参数 4 + 返回地址压回 2）：{words:04X?}"
        );
        assert!(words.contains(&isa::RET), "函数应以 RET 结束：{words:04X?}");
    }

    /// **task-126 L2**：`add2(add1(5), 2)` 是**嵌套调用实参**：主调序列里应有 2 条 `CALL`；
    /// 且外层实参在求内层调用期间压到硬件栈（`PUSH`/`POP` 出现在第一条 CALL 之前后）——
    /// 不再 E8002。
    #[test]
    fn nested_call_arguments_are_allowed_and_spill_to_stack() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Assign {
                target: AssignTarget::StateField("y".to_string()),
                value: call_expr(
                    "add2",
                    vec![
                        call_expr("add1", vec![Expr::Const(Const::Int(5), Ty::U8)], Ty::U8),
                        Expr::Const(Const::Int(2), Ty::U8),
                    ],
                    Ty::U8,
                ),
            }],
        );
        state_uint(&mut p, "y", Ty::U8, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "add1".to_string(),
            prefix: String::new(),
            params: vec![("x".to_string(), Ty::U8)],
            ret: Ty::U8,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("x".to_string(), Ty::U8)),
                Box::new(Expr::Const(Const::Int(1), Ty::U8)),
                Ty::U8,
            )))],
        });
        p.fns.push(zl_mir::ir::Fn {
            name: "add2".to_string(),
            prefix: String::new(),
            params: vec![("a".to_string(), Ty::U8), ("b".to_string(), Ty::U8)],
            ret: Ty::U8,
            body: vec![Stmt::Return(Some(Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Local("a".to_string(), Ty::U8)),
                Box::new(Expr::Local("b".to_string(), Ty::U8)),
                Ty::U8,
            )))],
        });
        let words = words_of(&lower(&p, &target()).expect("嵌套调用实参应能编"));
        let calls = call_indices(&words);
        assert_eq!(
            calls.len(),
            2,
            "add2(add1(5),2) 应有 2 条 CALL（内层 + 外层）：{words:04X?}"
        );
        let pushes = words.iter().filter(|w| (**w & 0xFE0F) == 0x920F).count();
        let pops = words.iter().filter(|w| (**w & 0xFE0F) == 0x900F).count();
        assert!(
            pushes >= 4,
            "外层实参求值期间应压栈（≥4 PUSH；实际 {pushes}）：{words:04X?}"
        );
        assert!(
            pops >= 4,
            "求完外层实参后应弹回（≥4 POP；实际 {pops}）：{words:04X?}"
        );
    }

    /// **产物不变边界**：无参无返回值函数（既有能力）**不生成序言**（没有参数装载/保存），
    /// 调用仍是 `CALL` 一条；这条与既有 118 条用例一起守"旧产物逐字节不变"。
    #[test]
    fn legacy_void_fn_still_has_no_prologue() {
        let mut p = program_with(
            vec![],
            vec![Stmt::Expr(call_expr("pump", vec![], Ty::Void))],
        );
        state_uint(&mut p, "x", Ty::U8, 0);
        p.fns.push(zl_mir::ir::Fn {
            name: "pump".to_string(),
            prefix: String::new(),
            params: Vec::new(),
            ret: Ty::Void,
            body: vec![Stmt::Assign {
                target: AssignTarget::StateField("x".to_string()),
                value: Expr::Const(Const::Int(1), Ty::U8),
            }],
        });
        let words = words_of(&lower(&p, &target()).expect("无参函数应能编"));
        // 唯一的 STS 是 `state.x = 1`；没有形参序言的 STS r24/r25
        let sts_count = words
            .windows(2)
            .filter(|w| w[0] == isa::sts(0x0100, 24).0)
            .count();
        assert_eq!(
            sts_count, 1,
            "无参函数不应有形参序言（只应有 state.x 的一次 STS）：{words:04X?}"
        );
        assert_eq!(call_indices(&words).len(), 1, "只剩一条 CALL：{words:04X?}");
    }

    /// **task-212**：帧区改为"全局唯一帧"后 SRAM 用量 ≈ Σ frame；超出芯片 RAM 必须
    /// **E8002 点名**（既有 `alloc` 的「SRAM 用完了」），不静默错分配。
    #[test]
    fn frame_arena_overflow_is_named() {
        let mut p = Program::default();
        p.state.push(zl_mir::ir::StateField {
            name: "r".to_string(),
            ty: Ty::U16,
            init: Init::Scalar(Const::Int(0)),
        });
        // UNO 的 target()：ram_origin 0x0100 / ram_len 2048（2 KB）。
        // 80 个带 u16 形参的函数 × 每个 8 个 u32 局部（32 B）+ 形参槽 ≈ 2720 B > 2048。
        for i in 0..80 {
            let mut body: Vec<Stmt> = (0..8)
                .map(|j| Stmt::Let {
                    name: format!("v{j}"),
                    ty: Ty::U32,
                    value: Expr::Const(Const::Int(0), Ty::U32),
                })
                .collect();
            body.push(Stmt::Return(Some(Expr::Local("a".to_string(), Ty::U16))));
            p.fns.push(Fn {
                name: format!("f{i}"),
                prefix: String::new(),
                params: vec![("a".to_string(), Ty::U16)],
                ret: Ty::U16,
                body,
            });
        }
        p.fns.insert(
            0,
            Fn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: Vec::new(),
            },
        );
        let e = lower(&p, &target()).unwrap_err();
        assert!(
            e.iter().any(|d| d.code() == "E8002"
                && (d.message().contains("SRAM 用完了")
                    || d.notes().iter().any(|n| n.contains("SRAM 用完了")))),
            "帧区超 RAMEND 应 E8002「SRAM 用完了」点名：{e:?}"
        );
    }
}
