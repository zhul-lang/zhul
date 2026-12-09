//! 极小的 8051 IR：只表达本轮骨架支持的那一点语义（**不支持的东西在 `emit` 里点名报错**）。
//!
//! 这不是 ZL 的 HIR/MIR：它只是"8051 后端能吃什么"的最小形状。接 HIR/MIR 的那一层
//! **还没做**（见 crate 文档的边界），所以这里不假装它已经是 ZL 的中间表示。

/// 整数类型（8051 上 `int` 是 16 位；本骨架显式支持 u8 / u16 / **u32（L1）**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    /// 8 位无符号。
    U8,
    /// 16 位无符号。
    U16,
    /// 32 位无符号：**L1** = 变量/赋值/常量/`==`·`!=`/`+`·`-`（4 字节进位链）/`as` 截断零扩展；
    /// **L1.5** = 顺序比较（`<` `<=` `>` `>=`，4 字节 `SUBB` 借位链）＋ `for i in lo..hi` 的 **u32 界**；
    /// **L2** = 常量移位（≤31 位）；**L3a** = 乘法（8×8 部分积，模 2^32）；
    /// **L3b** = 除法/取模（8n 轮移位-减，u8 用 `DIV AB`）；**L4** = 十进制打印（重复减 10 的幂）。
    U32,
}

impl Type {
    /// 字节数。
    pub fn size(self) -> u16 {
        match self {
            Type::U8 => 1,
            Type::U16 => 2,
            Type::U32 => 4,
        }
    }
}

/// 变量希望落在哪块内存。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpaceHint {
    /// 按大小/用途自动选：小标量 DATA，数组/大缓冲 XDATA。
    Auto,
    /// 必须进 DATA（`30H..7FH`）；装不下就报错。
    Data,
    /// 必须进 XDATA（`0000H..1FFFH`）。
    Xdata,
}

/// 一个全局变量（或函数内 `let` —— 骨架把局部变量也按静态分配处理，不做递归/重入）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Global {
    /// 名字。
    pub name: String,
    /// 元素类型。
    pub ty: Type,
    /// 元素个数（`1` = 标量；`> 1` = 缓冲，按 `ty.size() * len` 分配）。
    pub len: u16,
    /// 内存空间提示。
    pub space: SpaceHint,
}

impl Global {
    /// 总字节数。
    pub fn bytes(&self) -> u16 {
        self.ty.size().saturating_mul(self.len)
    }

    /// 是否是缓冲（数组 / 大于 4 字节）。
    pub fn is_buffer(&self) -> bool {
        self.len > 1 || self.bytes() > 4
    }
}

/// 表达式（只支持整数常量、变量、加减、按常量移位）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    /// 8 位立即数。
    U8(u8),
    /// 16 位立即数。
    U16(u16),
    /// 32 位立即数（`0..=0xFFFF_FFFF`；**小端**按 4 字节写进变量）。
    U32(u32),
    /// 变量（按名字查 [`crate::mem::MemoryPlan`]）。
    Var(String),
    /// 加法。
    Add(Box<Expr>, Box<Expr>),
    /// 减法。
    Sub(Box<Expr>, Box<Expr>),
    /// 乘法（`*` 与 `*%` 同一下沉：**模 2^位宽**，与既有 `+`/`-` 的"机器就是回绕语义"同口径）。
    ///
    /// 两侧必须**同类型**（u8/u16/u32）；`emit` 用 8051 的 `MUL AB`（8×8→16 位）
    /// 做**部分积累加**：只保留低 `n` 字节（`i+j ≤ n-1` 的项，u32 是 10 项），
    /// 高位丢弃 = 模 2^(8n)。推演见 `emit::Emit::mul_places` 的注释。
    Mul(Box<Expr>, Box<Expr>),
    /// 除法（`/`）：两侧同类型、无符号；`emit` 做**移位-减长除**（u8 用 `DIV AB`），
    /// 推演见 `emit::Emit::divmod_places`。
    ///
    /// **除零**：常量 0 除数是**编译错误**（`docs/03:140`/`docs/04:111`：「常量 → 编译错误」），
    /// 在 `lower`/`emit` 两层点名；运行期除数为 0 在 ZL 是 **trap**，但 8051 没有可引用的
    /// trap/非法指令编码 ⇒ 落成**确定的可观测停机**（`SJMP $`），绝不静默返回 0（详见
    /// `emit::Emit::divmod_places` 的注释与报告）。
    Div(Box<Expr>, Box<Expr>),
    /// 取模（`%`）：与 [`Expr::Div`] 同一套长除，取余数。
    Rem(Box<Expr>, Box<Expr>),
    /// 左移（移位量**必须是常量**；运行期变量移位骨架不做）。
    Shl(Box<Expr>, u8),
    /// 右移（同上）。
    Shr(Box<Expr>, u8),
    /// 宽度转换（`as u8` / `as u16` / `as u32`）：**截断/零扩展**，不是重新解释符号。
    ///
    /// 语义：窄化**丢掉高位字节**（截断）、宽化把多出来的高字节**清零**（无符号零扩展；
    /// 8051 这三个类型全是无符号）。这与**现有后端同口径**（AVR 后端
    /// `crates/zl-cgen-avr/src/lib.rs:1942` 的注释原文："收窄：丢掉高位；放宽：高位补 0"；
    /// C 后端也是裸 C 强转）。
    ///
    /// **诚实的边界**：`docs/03:129`/`docs/04:28`/`docs/04:117` 写的是"`as` 窄化**运行期检查**
    /// （越界 trap）"—— 那是目标语义，**不是现有任何后端的已实现行为**（C/AVR 都是截断），
    /// 本批也没做检查（8051 没有可引用的"非法指令 trap"机制，做不出可验证的 trap）。
    /// 这条"文档-实现不一致"如实登记在报告里，不假装做了。
    ///
    /// 形状上做成一条 IR 语句而不是"让后端猜"：`emit` 逐字节搬 ＋ 补零，不依赖窄化/宽化
    /// 在哪一层被悄悄做掉。
    Cast(Box<Expr>, Type),
    /// **`as` 宽 → 窄的运行期检查**（task-65；语义按 `spec/type-system.md §3`）：
    /// 源值装不进目标类型 ⇒ **确定停机** `SJMP $`（`80 FE`，与运行期除零同一出口；
    /// 8051 没有 trap/非法指令编码，这是 trap 的**近似**，报告里如实登记）。
    /// 在范围内 ⇒ 结果与 [`Self::Cast`] 完全一致（截断/零扩展）。
    ///
    /// 判据**只在 MIR**（`CastChecked` 只在 `dst.bits() < src.bits()` 时生成）；
    /// 8051 的 `lower`/`emit` 只消费，不重复判断。
    CastChecked(Box<Expr>, Type),
    /// 读端口引脚电平：`P<port>.<bit>` 读出 0/1（`u8`）。
    ///
    /// 出处：手册 §10.1.1 印刷 **p.327**（PDF p.349）「读：直接读端口管脚上的电平」＋
    /// §10.1.2（同页）`PnM0/PnM1` 的地址表；位寻址规则见 `regs::bit_address`。
    /// **输入模式由 [`Stmt::PortMode`] 显式配置**（L2 起）：手册 §10 印刷 **p.324** 写明
    /// 「P3.0/P3.1 上电后为准双向/弱上拉，**其余所有 I/O 上电后都是高阻输入**，用户在使用
    /// IO 口前必须先设置 IO 口模式」⇒ 不能依赖复位值（以前这里写"除 P3.0/P3.1 都是准双向"
    /// 是错的，按 p.324 更正）。
    GpioBit {
        /// 端口号（0..=7）。
        port: u8,
        /// 位号（0..=7）。
        bit: u8,
    },
    /// **数组元素读**：`buf[i]` / `state.buf[i]`（元素类型本轮**只做 u8**）。
    ///
    /// `name` 是 [`Global`] 的名字（`state` 数组带 `state_` 前缀，由 `lower` 统一加上）。
    /// `index` 是**下标表达式**：编译期常量由 `lower` 折成 [`Expr::U8`]/[`Expr::U16`]
    /// （常量越界在 `lower` 点名）；运行期下标必须是 `u8`。
    ///
    /// 寻址方式由 [`crate::mem::MemoryPlan`] 的分配决定（**不是一律 XDATA**）：
    /// * `Space::Xdata`：`MOV DPTR,#base` ＋ 低位加下标（`ADD` 进位 `ADDC` 串到高字节）
    ///   ＋ `MOVX A,@DPTR`；
    /// * `Space::Data`：`MOV A,#base` ＋ `ADD A,idx` ＋ `MOV R0,A` ＋ `MOV A,@R0`
    ///   （`@Ri` 只认 R0/R1）。
    ///
    /// 出处：STC8H 手册 §11 指令系统 PDF 第 387–388 页（印刷 p.365–366）的
    /// `MOV A,@Ri`/`MOV @Ri,A`/`MOVX A,@DPTR`/`MOVX @DPTR,A` 行。
    Index {
        /// 数组变量名（[`Global`] 里的名字）。
        name: String,
        /// 下标（常量 = [`Expr::U8`]/[`Expr::U16`]；运行期必须 u8）。
        index: Box<Expr>,
    },
}

/// 比较运算符（无符号）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cmp {
    /// `==`
    Eq,
    /// `!=`
    Ne,
    /// `<`
    Lt,
    /// `<=`
    Le,
    /// `>`
    Gt,
    /// `>=`
    Ge,
}

impl Cmp {
    /// 源码写法（诊断里点名用：`u32 的 \`<\` 比较未实现`）。
    pub fn symbol(self) -> &'static str {
        match self {
            Cmp::Eq => "==",
            Cmp::Ne => "!=",
            Cmp::Lt => "<",
            Cmp::Le => "<=",
            Cmp::Gt => ">",
            Cmp::Ge => ">=",
        }
    }
}

/// 条件：`left op right`（骨架只支持比较，不支持任意布尔表达式）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cond {
    /// 左操作数。
    pub left: Expr,
    /// 运算符。
    pub op: Cmp,
    /// 右操作数。
    pub right: Expr,
}

/// 一个 I/O 引脚的**工作模式**（对应 `PnM1.x:PnM0.x` 两位）。
///
/// 出处：STC8H 手册 §10 印刷 **p.324**（4 种模式：准双向口/弱上拉、推挽输出/强上拉、
/// 高阻输入、开漏输出）＋ §10.1.2 印刷 **p.327** 的模式表（`PnM1.x PnM0.x = 00` 准双向、
/// `01` 推挽、`10` 高阻、`11` 开漏）＋ 同页 `PnM0/PnM1` 地址表（复位值见 p.325：
/// `PnM1 = 1111,1111`、`PnM0 = 0000,0000`，即复位后全部高阻输入；`P3M1` 复位 `1111,1100`
/// ⇒ P3.0/P3.1 是准双向/弱上拉）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoMode {
    /// `M1:M0 = 00`：准双向口/弱上拉（标准 8051 口模式，`Gpio.InputPullUp` 用它）。
    QuasiBidirectional = 0b00,
    /// `M1:M0 = 01`：推挽输出（`Gpio.Output` / `Gpio.Toggle` 用它）。
    PushPull = 0b01,
    /// `M1:M0 = 10`：高阻输入（`Gpio.Input` 用它）。
    HighZ = 0b10,
    /// `M1:M0 = 11`：开漏输出（`Gpio.OpenDrain` 用它；写 1 = 释放、写 0 = 拉低）。
    OpenDrain = 0b11,
}

/// **UART1 接收环的来源**（接收中断模式；task-239）：行缓冲的 `take_line` 在中断模式下
/// **从环形缓冲取字节**（ISR 填环），而不是轮询 `SCON.RI`。`ring` 是 XDATA 32 B（掩码
/// `0x1F`）、`head`/`tail` 是 DATA 里的 u8 指针（与 `read()` 的 `UartRingRead` 同一套）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UartRingSrc {
    /// 环形缓冲（XDATA，32 B）。
    pub ring: String,
    /// 写指针（DATA u8，ISR 维护）。
    pub head: String,
    /// 读指针（DATA u8，主循环维护）。
    pub tail: String,
}

/// **UART 发送队列的来源**（发送中断模式；task-241）：十进制打印的每个 ASCII 字节**入队**
///（与 `UartTxWrite` 同一条队列），空闲时首字节立即启动。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UartTxQueueSrc {
    /// 串口号（1~4；本批只有 UART1 的 tx 模式走十进制打印）。
    pub uart: u8,
    /// 发送队列（XDATA 32 B）。
    pub queue: String,
    /// 写指针（DATA u8，主循环维护）。
    pub head: String,
    /// 读指针（DATA u8，ISR 维护）。
    pub tail: String,
    /// 空闲标志（DATA u8：1 = 队列空、可立即启动首字节）。
    pub idle: String,
    /// `tx_dropped()` 被用到时才有：队列满丢弃计数的 u16 DATA 槽名（lazy 插桩）。
    pub drop: Option<String>,
}

/// 一条语句。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stmt {
    /// `let name: Type = init`（骨架里等价于静态分配 + 赋值）。
    Let {
        /// 名字。
        name: String,
        /// 类型。
        ty: Type,
        /// 初值。
        init: Expr,
    },
    /// 给已有变量赋值。
    Assign {
        /// 名字。
        name: String,
        /// 新值。
        value: Expr,
    },
    /// `Gpio.Output`：把端口 `port` 的第 `bit` 位写成 `value` 的最低有效位。
    GpioWrite {
        /// 端口号（0..=5）。
        port: u8,
        /// 位号（0..=7）。
        bit: u8,
        /// 值（u8）。
        value: Expr,
    },
    /// `Gpio.Toggle`：翻转端口 `port` 的第 `bit` 位（一条 `CPL bit`，`B2 bit`）。
    ///
    /// 这是"闪灯"的最小形状：`every` 的 ISR 里放一条 `GpioToggle`，每次中断翻一次。
    /// **注意**：8051 的 16 位定时器在 24 MHz / 1T 下最长只有 `65536 / 24 MHz ≈ 2.73 ms`，
    /// 所以 0.5 s 的翻转周期不能只靠重装数；见 [`Timer0`] 的说明（用软件计数器分频）。
    GpioToggle {
        /// 端口号（0..=5）。
        port: u8,
        /// 位号（0..=7）。
        bit: u8,
    },
    /// 把端口 `port` 的第 `bit` 位配成 [`IoMode`]（`PnM1.x`/`PnM0.x` 两位）。
    ///
    /// 为什么是**单引脚**而不是整字节写 `PnM0/PnM1`：同一端口上可能同时有输出脚（推挽）
    /// 与输入脚（高阻/弱上拉），整字节写会互相覆盖；这里按位 `ORL`/`ANL`，别的位保持不动。
    /// 出处：手册 §10.1.2 印刷 p.327（模式表 + 地址）与 §10 印刷 p.324（复位状态；
    /// 不能依赖复位值，`P3.0/P3.1` 与其它口不同）。
    ///
    /// 复位默认值：`PnM1 = FFH`、`PnM0 = 00H` ⇒ **高阻输入**（`P3M1` 复位 `FCH` 例外），
    /// 所以"输出要显式配推挽、输入要显式配高阻/弱上拉"两件事都必须发。
    PortMode {
        /// 端口号（0..=7）。
        port: u8,
        /// 位号（0..=7）。
        bit: u8,
        /// 目标模式。
        mode: IoMode,
    },
    /// **硬件 I²C 主机 `probe(addr7)`**（task-102，STC8H L1）。
    ///
    /// 展开成 STC8H 硬件 I²C 的寄存器序列（`ir` 只有 8-bit 直接 SFR 与 XDATA；I²C 寄存器在
    /// **扩展 SFR** 0xFE80 起，`emit` 用 `MOVX @DPTR` + `EAXFR=1` 访问）：
    ///
    /// 1. `P_SW2 |= 80H`（EAXFR=1，允许访问 XFR；§3.1.2 印刷 p.96）；
    /// 2. `P_SW2.I2C_S` = `i2c_s`（选 SCL/SDA 脚；§21.1 印刷 p.735）；
    /// 3. `I2CCFG = ENI2C|MSSL|MSSPEED`（总线速度公式 `FOSC/2/(MSSPEED*2+4)`；§21.3.1 p.737）；
    /// 4. `MSCMD=0001`（START）→ 等 `MSIF` → 清 `MSIF`（§21.3.2 p.738、§21.3.4 p.739）；
    /// 5. `I2CTXD = addr7<<1`（写事务）→ `MSCMD=1010`（发送+接收 ACK）→ 等 `MSIF`；
    /// 6. 读 `I2CMSST.MSACKI`（B1，`0` = 收到 ACK）⇒ 结果 `dst`（u8 0/1）；
    /// 7. `MSCMD=0110`（STOP）→ 等 `MSIF`。
    ///
    /// **不做**（点名）：`write`/`read`/`write_read`（返回四变体联合，8051 IR 无 union）；
    /// 多主机/10 位地址/SMBus/仲裁与超时检测 —— STC8H 手册 §21 印刷 p.735 明确
    /// 「发送 START 后不进行仲裁」「SCL 停在低电平时不做超时检测」⇒ 硬件也报不出
    /// `ArbitrationLost`/`Timeout`，如实 E8002 点名。
    I2cProbe {
        /// SCL 脚（端口号, 位号）—— 决定 `I2C_S` 取值与 SDA 脚（§21.1 表）。
        scl: (u8, u8),
        /// `P_SW2.I2C_S[1:0]`（0..=3）。
        i2c_s: u8,
        /// `I2CCFG.MSSPEED[5:0]`（按 §21.3.1 的公式从 SYSclk 与 speed 算，常量）。
        msspeed: u8,
        /// 7 位地址（u8；只取低 7 位）。
        addr: Expr,
        /// **10 位地址模式**（task-178）：`true` ⇒ 地址阶段发两字节（`11110xx0`+低 8 位；
        /// 读方向重复起始 + `11110xx1`）；`false` = 标准 7 位（`addr<<1|R/W`，旧行为）。
        ten_bit: bool,
        /// 结果变量名（u8 0/1）。
        dst: String,
    },
    /// **硬件 I²C `write(addr7, data)`**（task-105，L2）：同 [`Stmt::I2cProbe`] 的前缀
    /// （EAXFR/I2C_S/I2CCFG），然后发 `addr<<1`（W）→ 逐字节 `I2CTXD` + MSCMD=1010（发送+收 ACK）。
    ///
    /// 结果 `dst` = **union tag**（1 字节，变体按 `spec/stdlib.json` 的返回联合声明序）：
    /// `Ok`（全部 ACK）或 `Nack`（任一字节 NACK）。`Timeout`/`ArbitrationLost` **永不返回**：
    /// STC8H 手册 §21 印刷 p.735 明确「发送 START 后不进行仲裁」「SCL 停在低电平时不做超时检测」。
    I2cWrite {
        /// SCL 脚（端口号, 位号）；决定 I2C_S 与 SDA 脚（手册 §21.1 印刷 p.735）。
        scl: (u8, u8),
        /// `P_SW2.I2C_S[1:0]`。
        i2c_s: u8,
        /// `I2CCFG.MSSPEED[5:0]`（§21.3.1 p.737 的公式，常量）。
        msspeed: u8,
        /// 7 位地址。
        addr: Expr,
        /// **10 位地址模式**（task-178）：`true` ⇒ 地址阶段发两字节（`11110xx0`+低 8 位；
        /// 读方向重复起始 + `11110xx1`）；`false` = 标准 7 位（`addr<<1|R/W`，旧行为）。
        ten_bit: bool,
        /// 数据缓冲（XDATA 数组名, 长度）——元素类型只做 u8。
        data: (String, u16),
        /// `Ok` 变体的 tag 值。
        tag_ok: u8,
        /// `Nack` 变体的 tag 值。
        tag_nack: u8,
        /// 结果变量（u8 tag）。
        dst: String,
    },
    /// **硬件 I²C `read(addr7, n, buf)`**（task-105，L3）：发 `addr<<1|1`（R）→ 逐字节
    /// MSCMD=1011（接收+ACK）／最后一字节 1100（接收+NAK）→ `I2CRXD` 存进缓冲。
    ///
    /// 结果 tag 同 [`Stmt::I2cWrite`]（`Ok`/`Nack`；`Timeout`/`ArbitrationLost` 永不返回）。
    I2cRead {
        /// SCL 脚（端口号, 位号）。
        scl: (u8, u8),
        /// `P_SW2.I2C_S[1:0]`。
        i2c_s: u8,
        /// `I2CCFG.MSSPEED[5:0]`。
        msspeed: u8,
        /// 7 位地址。
        addr: Expr,
        /// **10 位地址模式**（task-178）：`true` ⇒ 地址阶段发两字节（`11110xx0`+低 8 位；
        /// 读方向重复起始 + `11110xx1`）；`false` = 标准 7 位（`addr<<1|R/W`，旧行为）。
        ten_bit: bool,
        /// 接收缓冲（XDATA 数组名, 长度）。
        buf: (String, u16),
        /// `Ok` 变体的 tag 值。
        tag_ok: u8,
        /// `Nack` 变体的 tag 值。
        tag_nack: u8,
        /// 结果变量（u8 tag）。
        dst: String,
    },
    /// **硬件 I²C `write_read(addr7, wdata, rbuf)`**（task-105，L3）：写阶段同 `I2cWrite`，
    /// 然后**重复 START**（MSCMD=0001 在忙状态下触发重复起始，手册 §21.3.2 印刷 p.738）
    /// + `addr<<1|1` 读阶段（同 `I2cRead`），最后 STOP。
    I2cWriteRead {
        /// SCL 脚（端口号, 位号）。
        scl: (u8, u8),
        /// `P_SW2.I2C_S[1:0]`。
        i2c_s: u8,
        /// `I2CCFG.MSSPEED[5:0]`。
        msspeed: u8,
        /// 7 位地址。
        addr: Expr,
        /// **10 位地址模式**（task-178）：`true` ⇒ 地址阶段发两字节（`11110xx0`+低 8 位；
        /// 读方向重复起始 + `11110xx1`）；`false` = 标准 7 位（`addr<<1|R/W`，旧行为）。
        ten_bit: bool,
        /// 写缓冲（XDATA 数组名, 长度）。
        wdata: (String, u16),
        /// 读缓冲（XDATA 数组名, 长度）。
        rbuf: (String, u16),
        /// `Ok` 变体的 tag 值。
        tag_ok: u8,
        /// `Nack` 变体的 tag 值。
        tag_nack: u8,
        /// 结果变量（u8 tag）。
        dst: String,
    },
    /// **STC8H 高级 PWM（PWMA）初始化**（task-123，L0）：声明期一次性配置（`main` 开头）。
    ///
    /// 取证的寄存器/位（STC8H 手册 §22，印刷页 = PDF 页 − 22；**PWMA 是扩展 SFR/XFR**）：
    /// * `PWMA_PS` = **FEB2H**：C1PS[1:0] 选通道 1 输出脚（00=P1.0、01=P2.0、10=P6.0）—— 印刷 **p.808**；
    /// * `PWMA_ENO` = **FEB1H**：B0=ENO1P（通道 1 正输出使能）—— 印刷 **p.809**；
    /// * `PWMA_PSCR` = **FED0H/FED1H**（16 位预分频，高字节先写）—— 印刷 **p.802/830**；
    /// * `PWMA_ARR` = **FED2H/FED3H**（16 位自动重装，高字节先写；ARR=0 时计数器不工作）—— 印刷 **p.830**；
    /// * `PWMA_CCMR1` = **FEC8H**：OC1M[2:0]=110 = PWM 模式 1（CNT<CCR 输出高）、OC1PE=1（PWM 模式必须预装载）—— 印刷 **p.820**；
    /// * `PWMA_CCER1` = **FECCH**：B0=CC1E（输出使能）、B1=CC1P（输出极性，1=反相）—— 印刷 **p.816**（地址表 p.316）；
    /// * `PWMA_BKR` = **FEDDH**：B7=MOE（主输出使能）—— 印刷 **p.832**；
    /// * `PWMA_CR1` = **FEC0H**：B0=CEN（计数使能）、B7=ARPE（ARR 预装载）—— 地址表 印刷 **p.316**；
    /// * `PWMA_EGR` = **FEC7H**：B0=UG（软件产生更新事件，把预装载值送影子寄存器）—— 地址表 印刷 **p.316**；
    /// * `PWMA_CCR1` = **FED5H/FED6H**（16 位比较值，高字节先写）—— 印刷 **p.830**；
    /// * 通道 1 脚切换表：C1PS=00 ⇒ PWM1P=P1.0 / PWM1N=P1.1 —— 印刷 **p.808**；
    /// * 输出脚需推挽输出（I/O 模式表 §10.1.2 印刷 p.327；手册未单列 PWM 脚模式要求）。
    ///
    /// 本批做 **PWMA 通道 1、单路输出**：`align=1`（缺省）边沿对齐 `CMS=00`；`align=2` 中心对齐
    /// `CMS=01`（task-162）。**中心对齐频率公式是推导（证据 B）**：
    /// `f = SYSclk/((PSCR+1)×2×(ARR+1))`（每方向 ARR+1 个 CK_CNT；`ARR=99` ⇒ 200 个计数）；
    /// 手册没有整条中心对齐公式（§22.3.6 印刷 p.783 只描述上/下计数），若芯片实际按 `2×ARR`
    /// 计则频率偏差 `1/(ARR+1)` ≈ **1%**——**真板未验证 ✗**。占空比沿用 `CCR/(ARR+1)`
    /// （`set(percent)` 的 100 级语义）。互补/死区/PwmPair 见 [`Stmt::PwmPairInit`]；
    /// 多通道/中断/PWMB 未做（`lower` 逐条 E8002 点名）。
    PwmInit {
        /// 输出脚（端口号, 位号）—— 只做 bit 可寻址端口（P1.0/P2.0）。
        pin: (u8, u8),
        /// `PWMA_PS` 立即数（C1PS[1:0]）。
        ps: u8,
        /// `PWMA_PSCR` 值（写 FED0H/FED1H，高字节先）。
        pscr: u16,
        /// `PWMA_ARR` 值（写 FED2H/FED3H，高字节先）。
        arr: u16,
        /// `PWMA_CCMR1` 立即数（OC1M=110 PWM 模式 1 + OC1PE=1 ⇒ 0x68）。
        ccmr: u8,
        /// `PWMA_CCER1` 立即数（CC1E=1，`invert` 时 CC1P=1）。
        ccer: u8,
        /// `PWMA_ENO` 立即数（ENO1P=1）。
        eno: u8,
        /// `PWMA_BKR` 立即数（MOE=1）。
        bkr: u8,
        /// `PWMA_CR1` 立即数：`CEN=1`（B0）；`align=2` 时再加 `CMS=01`（B6:B5 ⇒ `0x20`）
        /// ⇒ `0x21`。`CMS[1:0]`：00=边沿、01/10/11=中央对齐模式 1/2/3（§22.7.4 印刷 p.811-812）。
        cr1: u8,
    },
    /// **PWMA 组级初始化**（task-256，多通道）：只写**全组共用**的寄存器——`EAXFR=1`
    /// （`P_SW2.B7`，§3.1.2 印刷 p.96）、`PWMA_PSCR`（FED0/FED1，高字节先）、`PWMA_ARR`
    /// （FED2/FED3，高字节先）。各通道的 `PS`/`CCMRx`/`CCERx`/`ENOx`/`CCRx` 见
    /// [`Stmt::PwmChannelInit`]，输出总闸（`BKR.MOE` + `EGR.UG` + `CR1.CEN`）见
    /// [`Stmt::PwmStart`]。
    ///
    /// 为什么拆开：PWMA 是**单定时器四通道**（§22.3 印刷 p.779 时基单元全组唯一；
    /// §22.7.20 印刷 p.829「PWMA 和 PWMB 两组 PWM 的输出频率计算公式相同，且每组可设置
    /// 不同的频率」⇒ 组内同频是推论 C，但 §22.8.14 印刷 p.874-875 的四通道例程共用
    /// `ARR=0x0800` 是 A 级实测）。**通道 1 单路仍然走 [`Stmt::PwmInit`]**（字节序列与
    /// 单通道时代逐字节相同），只有出现通道 2/3/4 时才用本组 + [`Stmt::PwmChannelInit`]。
    PwmGroupInit {
        /// `PWMA_PSCR` 值（写 FED0H/FED1H，高字节先）。
        pscr: u16,
        /// `PWMA_ARR` 值（写 FED2H/FED3H，高字节先）。
        arr: u16,
    },
    /// **PWMA 单通道初始化**（task-256，通道 1~4 的**正输出** PWMxP）。
    ///
    /// 手册事实（印刷页 = PDF 索引 − 21）：
    /// * `PWMA_CCMR1/2/3/4` = **FEC8/9/A/BH**（每通道一个独立 8 位寄存器；B6:B4=OCxM，
    ///   PWM 模式 1 = 110、B3=OCxPE=1 ⇒ `0x68`）—— 寄存器总表 印刷 p.315-317 / §22.7.13-15 p.823-825；
    /// * `PWMA_CCER1` = **FECCH**（B3:B0=通道 1、**B7:B4=通道 2** 的 CCxNP/CCxNE/CCxP/CCxE）、
    ///   `PWMA_CCER2` = **FECDH**（B3:B0=通道 3、B7:B4=通道 4）—— p.315-317、§22.7.16/17 p.826-828；
    /// * `PWMA_ENO` = **FEB1H**：B0=ENO1P、B2=ENO2P、B4=ENO3P、B6=ENO4P（正/反相邻）—— §22.7.2 p.809；
    /// * `PWMA_PS` = **FEB2H**：C1PS=B1:0、C2PS=B3:2、C3PS=B5:4、C4PS=B7:6 —— §22.7.1 p.808；
    /// * `PWMA_CCR1~4` = **FED5H..FEDCH**（16 位、高字节先写、写高字节时锁影子）—— §22.5.1 p.794；
    /// * `PWMA_IOAUX` = **FEB3H**：**必须为 0**（否则 PWMxP 输出还要过 `PWMA_BKR` 门控）—— §22.7.3 p.810-811。
    ///
    /// 通道脚表（§22.7.1 印刷 p.808；只收 bit 可寻址端口，`disable()` 要 `CLR bit`）：
    /// ch1 00=P1.0 / 01=P2.0；ch2 00=P1.2 / 01=P2.2；ch3 00=P1.4 / 01=P2.4；
    /// ch4 00=P1.6 / 01=P2.6 / 11=P3.4（ch4 的 `11` 编码有效；ch2/ch3 的 `11` 无效；
    /// P6.x 不是 bit 可寻址 ⇒ 不收）。
    PwmChannelInit {
        /// 通道号 1..=4。
        channel: u8,
        /// 正输出脚（端口号, 位号）。
        pin: (u8, u8),
        /// `PWMA_PS` 的两-bit 编码（00/01/11，由 `lower` 按脚表算出）。
        ps: u8,
        /// `invert = true`：`CCxP = 1`（输出反相）。
        invert: bool,
    },
    /// **PWMA 输出总闸**（task-256）：`PWMA_BKR.MOE=1`（主输出使能，§22.7.33 印刷 p.832）、
    /// `PWMA_EGR.UG=1`（把预装载值送影子寄存器；手册 §22.5.7 印刷 p.798 要求启动前 UG）、
    /// `PWMA_CR1`（`CEN=1`；中央对齐再写 `CMS`，§22.7.4 印刷 p.811-812）。
    /// 只在出现通道 2/3/4 时由 `lower` 追加一次（单通道 1 走 `PwmInit`，字节不变）。
    PwmStart {
        /// `PWMA_BKR` 立即数（MOE=1 ⇒ 0x80）。
        bkr: u8,
        /// `PWMA_CR1` 立即数（CEN=1；中央对齐加 CMS）。
        cr1: u8,
    },
    /// **STC8H PWM `set(percent)`**（task-123，L0）：百分比 0..=100 → 比较值。
    ///
    /// `ARR=99`（TOP+1=100 ⇒ spec 的 100 级量化就是 `CCR=percent`，运行期不需要除法）；
    /// 端点由比较器语义给出：`CCR=0` ⇒ CNT<CCR 永不成立 ⇒ 0% 低；`CCR=100>ARR` ⇒ 恒高
    /// ⇒ 100%（PWM 模式 1 定义见 印刷 p.820）。`percent>100` 运行期 ⇒ **停机 trap**（不夹取）。
    PwmSetPercent {
        /// PWMA 通道号 1..=4（task-256 多通道：写该通道的 `CCRx`）。
        channel: u8,
        /// 百分比表达式（u8）。
        percent: Expr,
    },
    /// **STC8H PWM `set_raw(raw)`**（task-123，L1）：直接写 16 位比较值。
    ///
    /// 有效范围 `0..=ARR(99)`（本批 ARR 固定 99，见 [`Stmt::PwmInit`]）；常量越界在
    /// `lower` 报 `E4001`，运行期越界 **停机 trap**（不夹取/不截断；spec 口径）。
    PwmSetRaw {
        /// PWMA 通道号 1..=4（写该通道的 `CCRx`）。
        channel: u8,
        /// 原始比较值表达式（u16）。
        raw: Expr,
    },
    /// **STC8H PWM `enable()`**（task-123，L2）：`PWMA_ENO` 重新使能输出（比较值保留）。
    PwmEnable {
        /// PWMA 通道号 1..=4（置该通道的 `ENOxP` 位）。
        channel: u8,
    },
    /// **STC8H PWM `disable()`**（task-123，L2）：关断输出（ENO1P=0），并把引脚拉**物理低**
    /// （spec：与 `invert` 无关）；定时器继续跑、比较值保留。
    PwmDisable {
        /// PWMA 通道号 1..=4（清该通道的 `ENOxP` 位）。
        channel: u8,
        /// 输出脚（用于 `CLR bit`；只做 bit 可寻址端口）。
        pin: (u8, u8),
    },
    /// **`PwmPair.enable()`**（task-258）：恢复互补对输出门控——`PWMA_ENO` 置
    /// `ENO1P|ENO1N`（B0/B1，§22.7.2 印刷 p.809）。**读-改-写**（ENO 是多通道共享字节，
    /// task-256 起同一寄存器里还有其它通道的位）。
    PwmPairEnable,
    /// **`PwmPair.disable()`**（task-258）：关断互补对输出——`PWMA_ENO` 清 `ENO1P|ENO1N`
    /// （读-改-写），并把 **PWM1P/PWM1N 两脚拉物理低**（`CLR bit`；与 `invert` 无关，
    /// spec 与单路 `Pwm.disable` 同口径）。定时器继续跑、比较值保留。
    PwmPairDisable {
        /// PWM1P 脚（端口号, 位号）。
        p_pin: (u8, u8),
        /// PWM1N 脚（端口号, 位号）。
        n_pin: (u8, u8),
    },
    /// **STC8H `PwmPair`（互补对）初始化**（task-155，L2）：PWMA 通道 1 的 **PWM1P/PWM1N 互补输出
    /// + 死区**。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * **死区硬件存在**：`PWMA_DTR = FEDEH`，`DTGA[7:0]` 死区时间编码表（DTG[7:5] 分段：
    ///   000/001/010/011 = `DTG[7:0]×tCK_PSC`；100/101 = `(64+DTG[6:0])×2×tCK_PSC`；
    ///   110 = `(32+DTG[5:0])×8×tCK_PSC`；111 = `(32+DTG[4:0])×16×tCK_PSC`）—— §22.7.34 印刷
    ///   **p.833**（PDF p.855）；通道 1 输出模块框图/DTG 位置 —— §22.5.4 印刷 **p.796-797**（PDF p.818-819）。
    /// * **互补输出**：`PWMA_CCER1` 的 `CC1E`(bit0)/`CC1NE`(bit2)/`CC1P`(bit1)/`CC1NP`(bit3)；
    ///   两者都使能时 OC1 有效、OC1N 相反（带死区）—— §22.7.x 地址表 印刷 **p.316**；
    ///   重定向/极性说明 —— 印刷 **p.802**（PDF p.824）；`PWMA_BKR.MOE` 主输出使能 —— 印刷 **p.832**。
    /// * 脚切换：C1PS=00 ⇒ PWM1P=P1.0 / PWM1N=P1.1；01 ⇒ P2.0/P2.1 —— §22.7.1 印刷 **p.808**。
    /// * `PWMA_ENO`：B0=ENO1P、B1=ENO1N —— 印刷 **p.809**。
    /// * **XFR 访问需 `EAXFR=1`**（`P_SW2.B7`，§3.1.2 印刷 **p.96**）—— 本路径初始化显式置位
    ///   （既有单路 Pwm 初始化未置位，属预置缺陷，本任务报告登记、产物不动）。
    /// * 频率/ARR/PSCR/UG 与边沿对齐单路一致（ARR=99、PSCR+1=SYSclk/(hz*100) 必须整除）。
    ///
    /// **本批只做 `PwmPair.set(percent)` + `dead_time_ns`**：`CCR1=percent`（PWM 模式 1，
    /// 占空比 = CCR/(ARR+1)）；`trip/release/set_raw/enable/disable/...` 仍 E8002 点名。
    PwmPairInit {
        /// PWM1P 脚（端口号, 位号）。
        p_pin: (u8, u8),
        /// PWM1N 脚（端口号, 位号）。
        n_pin: (u8, u8),
        /// `PWMA_PS` 立即数（C1PS）。
        ps: u8,
        /// `PWMA_PSCR` 值（高字节先写）。
        pscr: u16,
        /// `PWMA_ARR` 值（固定 99）。
        arr: u16,
        /// `PWMA_CCMR1` 立即数（PWM 模式 1 + 预装载）。
        ccmr: u8,
        /// `PWMA_CCER1` 立即数（CC1E|CC1NE 等）。
        ccer: u8,
        /// `PWMA_ENO` 立即数（ENO1P|ENO1N）。
        eno: u8,
        /// `PWMA_BKR` 立即数（MOE=1）。
        bkr: u8,
        /// `PWMA_DTR` 立即数（死区编码；0 = 无死区）。
        dtr: u8,
    },
    /// **STC8H ADC 连续采样初始化**（task-170，`Adc(continuous = true)`）：
    /// 开电源 + 选通道 + 启动**第一次**转换（之后每次 `read()` 负责续转）。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * `ADC_CONTR = BCH`：**B7=ADC_POWER、B6=ADC_START（转换完成后硬件自动清零）、
    ///   B5=ADC_FLAG（必须软件清零）、B4=ADC_EPWMT（PWM 实时触发）、B3:0=ADC_CHS[3:0]** ——
    ///   §19.1.1 印刷 **p.678**（PDF 700）；**写 ADC_START=0 不会停止正在进行的转换**（同页原文）；
    /// * `ADCCFG = DEH`：**B5=RESFMT、B3:0=SPEED[3:0]**（`FADC = SYSclk/2/(SPEED+1)`，≤800 kHz）——
    ///   §19.1.2 印刷 **p.679-680**（PDF 701-702）；**没有 CONT/CONTC 这类连续转换位** ⇒
    ///   本芯片**无硬件连续/自由运行模式**；
    /// * 连续采样只能**软件续转**：手册 ISR 例（清 `ADC_FLAG` → 读 `ADC_RES/ADC_RESL` →
    ///   `ADC_CONTR |= 0x40` 继续转换）—— §19.6 例 印刷 **p.690-691**（PDF 712-713）；
    ///   **PWM 实时触发 ADC（`ADC_EPWMT`）未做 ✗**。
    ///
    /// 因此 `continuous = true` 的语义是：初始化开电源+选通道+启动一次；每次 `read()` 等 FLAG →
    /// 清 FLAG → 读 RES/RESL → **重写 START 续转**（一次只有一个转换在飞，无后台中断/DMA）。
    /// **无 `stop()`**（START 写 0 不停、FLAG 软件清零；停只能关电源 B7）；真板未验证 ✗。
    AdcInitContinuous {
        /// 模拟输入脚（端口号, 位号）—— 设高阻；通道号由脚位映射（印刷 p.678-679）。
        pin: (u8, u8),
        /// ADC 通道号（`ADC_CHS[3:0]`）。
        channel: u8,
        /// `ADCCFG` 立即数（`RESFMT=1` 右对齐 + `SPEED`）。
        adccfg: u8,
    },
    /// **STC8H ADC 连续采样的一次 `read()`**（task-170）：等 `ADC_FLAG` → 清 FLAG →
    /// 读 `ADC_RES/ADC_RESL`（右对齐 12 位）→ **重写 `ADC_START` 续转**。
    ///
    /// 页号/语义见 [`Stmt::AdcInitContinuous`]；一次只有一个转换在飞、无中断/DMA；
    /// 通道沿用初始化时写入的 `ADC_CHS`（本批单通道）。真板未验证 ✗。
    AdcReadContinuous {
        /// ADC 通道号（用于通道 15/BGV 的注入模型；写寄存器时沿用 `ADC_CONTR` 现有通道位）。
        channel: u8,
        /// 结果目标（DATA 里的 u16，右对齐）。
        dst: String,
    },
    /// **ADC 完成中断模式初始化**（task-219b）：脚高阻 → `ADCCFG` → 开电源+选通道 →
    /// ~1ms 稳定等待 → 启动第一次转换 → **打开 `IE.EADC`（B5）与 `EA`（B7）**（`IE |= A0H`）。
    ///
    /// 出处（STC8H 手册，印刷页 = PDF−22）：中断列表 **§12.3 印刷 p.372**（ADC 向量 **002BH**、
    /// 次序 5、请求位 `ADC_FLAG`、允许位 `EADC`）；`IE = A8H` 位表 **§12.4.1 印刷 p.377**
    /// （B7 EA / B5 EADC）；`ADC_CONTR = BCH` 位表 §19.1.1 **p.678**。
    /// **只做静态配置 + 后台 ISR 续转；不建模中断时序/嵌套/优先级**（Exec8051 无中断派发）。
    /// 真板未验证 ✗。
    AdcIrqInit {
        /// 模拟输入脚（端口号, 位号）—— 设高阻。
        pin: (u8, u8),
        /// ADC 通道号（`ADC_CHS[3:0]`）。
        channel: u8,
        /// `ADCCFG` 立即数（`RESFMT=1` 右对齐 + `SPEED`）。
        adccfg: u8,
    },
    /// **ADC 完成中断的静态优先级**（task-219b 续）：`IP.B5 = PADC`、`IPH.B5 = PADCH`，
    /// 写 2 位优先级 0..=3（0 最低/3 最高）。寄存器/位：`IP=B8H`（PADC=B5）、`IPH=B7H`
    /// （PADCH=B5）—— §12.4 表 印刷 **p.375**。**只在 `Adc(irq = true)` 下有语句生成**；
    /// 只配置静态位、不建模嵌套抢占/排队时序（Exec8051 无中断派发）；真板未验证 ✗。
    AdcIrqPriority {
        /// 优先级 0..=3（`IPH.B5:IP.B5` 2 位）。
        prio: u8,
    },
    /// **ADC 中断模式的一次 `read()`**（task-219b）：等隐藏"就绪"标志 → 取值 → 清就绪。
    ///
    /// 语义与阻塞式 `read()` 相同（**仍然阻塞到有值**），区别只在"谁把转换结果搬进隐藏槽"：
    /// 中断模式由 ISR（002BH）搬，主循环只等标志。`dst` 必须是 DATA 里的 u16。
    /// 隐藏槽名固定：`__zl_adc_latest`（u16）/ `__zl_adc_ready`（u8，0/1）。真板未验证 ✗。
    AdcReadLatest {
        /// 结果目标（DATA 里的 u16）。
        dst: String,
    },
    /// **PWM 更新中断初始化**（task-219b 收尾）：`PWMA_IER` 的 **UIE（B0）**置 1 + `EA=1`。
    ///
    /// 寄存器（§12.4 印刷 p.375）：`PWMA_IER = FEC4H`（XFR 空间 ⇒ `MOVX @DPTR`，且需
    /// `EAXFR=1`——PWM 初始化已置位）；中断向量 **00D3H**、次序 26、请求位 `PWMA_SR`/允许
    /// `PWMA_IER`（§12.3 印刷 p.373）。**只配静态使能，不建模中断时序/嵌套**（Exec8051
    /// 无中断派发）；真板未验证 ✗。
    PwmIrqInit,
    /// **PWMA 比较中断初始化（task-257）**：按句柄所在通道置 `PWMA_IER` 的 **CCxIE** 位
    /// 并开 `EA`（与更新中断共用向量 00D3H）。
    ///
    /// 事实（本批取证，印刷页 = PDF 索引 − 21）：`PWMA_IER` = **FEC4H**（XFR：`MOVX @DPTR`，
    /// 需 `EAXFR=1`，`P_SW2.B7` §3.1.2 印刷 p.96；位表见 [`Stmt::PwmCcIsr`]）⇒ 与 `irq` 的
    /// `UIE` 一样是「允许位」，**与 `irq` 互斥**（本批只做单实例单源）。
    PwmCcIrqInit {
        /// 通道号 1..=4（`CCxIE` 位 = `1 << channel`）。
        channel: u8,
    },
    /// **PWMA 比较中断 ISR 体（task-257）**：与 `UartIsr`/`PwmIrqInit` 同一套「合成内部函数」
    /// 机制——`lower` 合成 `__zl_pwm_cc_isr` 函数（body 只有本语句），`emit` 在向量 00D3H 放
    /// `LJMP isr_pwm_cc` 并按中断包装发射：保存 ACC/PSW/DPL/DPH → **清本通道 CCxIF**
    /// （`PWMA_SR1` = **FEC5H**，**由软件写 0 清**：读-改-写 `old & ~(1<<channel)`，写 1 的位
    /// 不受影响）→ 32 位隐藏计数 `__zl_pwm_irqs` +1 → 恢复 → `RETI`。
    /// 计数通过 `Pwm.irq_count()` / `irq_count_reset()` 读出（与更新事件共用同一计数器）。
    PwmCcIsr {
        /// 通道号 1..=4（`CCxIF` 位 = `1 << channel`）。
        channel: u8,
    },
    /// **PWM 更新中断的静态优先级**（task-219b 收尾续）：`IP2.B2 = PPWMA`、`IP2H.B2 = PPWMAH`，
    /// 2 位编码 0..=3（0 最低/3 最高）。寄存器/位：`IP2 = B5H`、`IP2H = B6H`（§12.4.3
    /// 中断优先级寄存器 印刷 **p.386**）。**只写 B2**，与 UART2 的 PS2/PS2H（B0）、SPI 的
    /// PSPI/PSPIH（B1）、PWMB 的 PPWMB/PPWMBH（B3）不互踩。只在 `Pwm(irq = true)` 时生成；
    /// **只配静态位、不建模嵌套抢占/排队时序**；真板未验证 ✗。
    PwmIrqPriority {
        /// 优先级 0..=3（`IP2H.B2:IP2.B2` 2 位）。
        prio: u8,
    },
    /// **PWM 更新中断累计次数读取**（task-219b 收尾）：把隐藏 32 位计数 `__zl_pwm_irqs`
    /// 搬进 `dst`（u32，DATA）。计数由 ISR 维护、**不清零**（单调递增）。真板未验证 ✗。
    PwmIrqCount {
        /// 目标（DATA 里的 u32）。
        dst: String,
    },
    /// **PWM 更新中断计数「取走」**（task-235）：把隐藏 32 位计数 `__zl_pwm_irqs` 搬进 `dst`
    /// （u32，DATA），随后把该计数清零（返回值 = 上次取走以来的次数）。
    ///
    /// **读+清不是原子的**：ISR（00D3H）在两次操作之间插入就会丢掉那一次计数 ⇒ 发射时用
    /// `CLR EA`（`C2 AF`）→ 读 → 清 → `SETB EA`（`D2 AF`）把四字节读写包起来；`irq = true`
    /// 时 ISR 初始化已 `SETB EA`，所以「恢复成 SETB EA」是正确的恢复值。
    /// **Exec8051 无中断派发 ⇒ 这条竞态测不出来**（真板未验证 ✗，文档不得写成已验证）。
    PwmIrqCountReset {
        /// 目标（DATA 里的 u32）。
        dst: String,
    },
    /// **ADC 完成中断计数「取走」**（task-235）：把隐藏 32 位计数 `__zl_adc_irqs` 搬进 `dst`
    /// （u32，DATA），随后清零。槽是 **lazy 分配**的：只有程序里真的用到
    /// `AnalogIn.irq_count_reset()` 时才在 `lower` 里声明、并让 ADC ISR（002BH）每次转换
    /// 完成把它 +1；否则 ISR 字节与旧产物逐字节相同。读+清的 EA 守卫同
    /// [`Stmt::PwmIrqCountReset`]。真板未验证 ✗。
    AdcIrqCountReset {
        /// 目标（DATA 里的 u32）。
        dst: String,
    },
    /// **ADC 完成中断计数：只读 peek**（task-237）：把隐藏 32 位计数 `__zl_adc_irqs` 搬进
    /// `dst`（u32，DATA），**不清零**。与 [`Stmt::AdcIrqCountReset`] 共用同一个 lazy 槽
    /// （两个方法任一被用到就会分配/维护）。**读 4 字节不是原子快照**：ISR 在字节之间插入
    /// 可能读到撕裂值（**不会丢计数**）；要强一致用「取走」变体（它关 EA）。真板未验证 ✗。
    AdcIrqCount {
        /// 目标（DATA 里的 u32）。
        dst: String,
    },
    /// **STC8H `Pwm.hz(f)` 运行期改频**（task-149）：重算 PWMA 预分频并生效，**CCR1 不动**。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * `fCK_CNT = fCK_PSC / (PSCR[15:0] + 1)` —— §22.3.3 印刷 **p.780**（PDF p.802）；
    /// * PWM 模式"由 **PWMA_ARR** 寄存器确定频率、由 PWMA_CCRi 确定占空比" —— §22.7.7 印刷
    ///   **p.798**（PDF p.820）；边沿对齐向上计数 ⇒ 一个周期 = `ARR+1` 个 CK_CNT
    ///   ⇒ **`f_pwm = SYSclk / ((PSCR+1) × (ARR+1))`** —— 该**组合公式是推导**（证据等级 B：
    ///   由上述两条 + 向上计数模式得到；手册未直接写整条公式）；
    /// * PSCR 分频值 1~65536、16 位寄存器 —— §22 表头 印刷 **p.775**；PSCR 写影子 + 更新事件
    ///   生效（高字节先写）—— §22.3.3 印刷 **p.780**；`EGR.UG` 产生更新事件 —— 地址表 印刷 **p.316**；
    /// * **中心对齐**（向上/向下计数）—— §22.3.6 印刷 **p.783**、`CMS[1:0]` §22.7.4 印刷
    ///   **p.811-812**：本批按推导 `f = SYSclk/((PSCR+1)×2×(ARR+1))` 实现（**证据 B**）；
    ///   若芯片实际按 `2×ARR` 计，频率偏差 `1/(ARR+1)` ≈ **1%**（真板未验证 ✗）。
    ///
    /// **数值口径（不假装精确）**：`ARR = 99` 固定（TOP+1 = 100 ⇒ `set_percent` 的 100 级占空比
    /// 语义不变），只重算 `PSCR+1 = (SYSclk/100) / f`；**要求整除**（余数非 0 ⇒ 停机 trap；
    /// 常量 ⇒ lower 的 E8002），因此**频率误差 = 0（可达值精确）**，不可达值直接点名而不是
    /// 四舍五入。可达范围：`f ∈ [SYSclk/100/65536, SYSclk/100]`（24 MHz ⇒ 约 3.66 Hz..240 kHz，
    /// 且必须整除 240000）；`f = 0` / 超出范围 ⇒ 常量 E4001、运行期停机 trap。
    /// **SYSclk 事实来源**：板级 `[clock] sysclk_hz`（8051 PWM 初始化本来就要求它；无板级时钟 ⇒
    /// lower 的 E8002）。
    PwmSetHz {
        /// 目标频率表达式（u32；常量走编译期精确计算，变量走运行期 u32 长除 + 范围检查）。
        hz: Expr,
        /// 板级 SYSclk（Hz）—— 编译期常量（`[clock]` 事实）；边沿对齐算 `SYSclk/100/hz`，
        /// 中心对齐算 `SYSclk/200/hz`（见 `center`）。
        clock_hz: u32,
        /// `Pwm(align=2)` 中心对齐：分母 `2×(ARR+1)=200`（边沿对齐 `ARR+1=100`）。
        /// **公式是推导（证据 B）**，若硬件实际按 `2×ARR` 计则偏差 ≈1%（真板未验证 ✗）。
        center: bool,
    },
    /// **STC8H 12 位 ADC 单次转换**（task-117，L1）：选通道 → 上电 → 等 ~1ms → 启动 →
    /// 轮询 `ADC_FLAG` → 清 flag → 读 `ADC_RES/ADC_RESL` 组装 u16（**右对齐**，RESFMT=1）。
    ///
    /// 寄存器/位定义（STC8H 手册 §19，印刷页 = PDF 页 − 22）：
    /// * `ADC_CONTR` = **BCH**：B7=ADC_POWER、B6=ADC_START（写完 1 后硬件自动清）、
    ///   B5=ADC_FLAG（**必须软件清零**）、B4=ADC_EPWMT、B3:0=ADC_CHS[3:0] —— 印刷 **p.678**；
    /// * `ADCCFG` = **DEH**：B5=RESFMT（1 = 右对齐：RES 存高 4 位 D11:D8、RESL 存 D7:D0）、
    ///   B3:0=SPEED（FADC = SYSclk/2/(SPEED+1)，最大 12 位 ADC 800 kHz）—— 印刷 **p.679-680**；
    /// * `ADC_RES` = **BDH**、`ADC_RESL` = **BEH** —— 印刷 **p.680**；
    /// * 通道表（STC8H8K64U 列）：ADC0..7 = P1.0..P1.7、ADC8..14 = P0.0..P0.6、ADC15 = 内部 1.19V
    ///   —— 印刷 **p.678-679**；
    /// * 选中通道的 I/O **必须设成高阻输入**（PxM0/PxM1）—— 印刷 **p.678**；
    /// * ADC 上电后**建议等约 1ms** 再工作 —— 印刷 **p.678**（本实现用简化的约 1ms 软件循环，
    ///   非精确延时：没有周期级时序表可引）。
    AdcRead {
        /// 模拟输入脚（端口号, 位号）；用于设高阻输入 + 查通道号。
        pin: (u8, u8),
        /// `ADC_CHS[3:0]`（0..=14）。
        channel: u8,
        /// `ADCCFG` 立即数（RESFMT=1 | SPEED）。
        adccfg: u8,
        /// 结果（u16，DATA；右对齐 12 位）。
        dst: String,
    },
    /// **ADC `read_mv()` 的底层能力**（task-141）：用**内部 1.19V 基准（BGV，ADC 通道 15）**
    /// 反推 VCC，再换算目标通道的 mV 值。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * 内部 1.19V 参考（BGV）标准值 **1190 mV**（04A6H），制造误差约 ±1%；**BGV 电压不受
    ///   VCC 影响** ⇒ 可用它校准 ADC/反推 VCC —— §19 表头 印刷 **p.677**；BGV 校准值可从
    ///   CHIPID7/8（**FDE7H/FDE8H**，高/低字节，单位 mV）读取 —— 印刷 **p.245**（PDF p.267）；
    /// * **ADC 通道 15 = 内部 1.19V 参考信号源** —— §19.1.1 通道表 印刷 **p.678-679**；
    /// * 结果右对齐：`ADC_RES`=D11:D8、`ADC_RESL`=D7:D0 —— §19.1.2 印刷 **p.679**；
    /// * **手册示例公式**（12 位 ADC）：`vcc = (int)(4096L * BGV / res)`，其中 `BGV` 是从
    ///   idata/CHIPID 读到的 **mV 值**、`res` 是通道 15 的 ADC 读数 —— §19.6 示例 印刷 **p.697**
    ///   （PDF p.719）。本实现用该公式的**代数等价形**（先约掉 4096，避免中间取整两次）：
    ///   `mv = raw_adc * 1190 / raw_bgv`（整数截断；等价于 raw_adc*(1190*4096/raw_bgv)/4096
    ///   在无溢出区间的化简；误差只来自整数截断）。
    ///
    /// **证据等级**：公式形状 = **A（手册示例 p.697）**；`read_mv` 的"先算 VCC 再按满量程
    /// 换算"这一步 = **B（由分压关系推导：raw_bgv ∝ 1190/VCC）**。BGV 用**标称 1190 mV**
    /// （工厂校准值 CHIPID7/8 未读，未做 ✗，误差 ±1%）。
    ///
    /// **位宽/除法**：`raw_adc*1190 ≤ 4095*1190 = 4,873,050` 需 u32；8051 有 u32 长除
    /// （`divmod_places` 的移位-减），除数为 0 时**确定停机**（trap）；商 > 65535（raw_bgv
    /// 过小，意味着 VCC 超量程）也**确定停机**（不夹取/不假装精确）。
    /// **`Adc(irq = true)` + `read_mv()` 的电平校准（task-260）**：ADC 上电后先做一次
    /// **轮询**的 BGV（内部 1.19V，通道 15）转换，把 12 位原始码存进隐藏槽 `__zl_adc_bgv`
    ///（u16）。之后 ISR 只续转目标通道（`read()` 的语义不变），`read_mv()` 用这**一份**
    /// 校准值换算——**假定供电 VCC 在运行期不变**（真板未验证 ✗）。
    AdcMvCalib {
        /// `ADCCFG`（RESFMT=1 右对齐 + SPEED），与目标通道转换同一套。
        adccfg: u8,
    },
    /// **中断模式下的 `read_mv()`（task-260）**：raw 取 ISR 存的 `__zl_adc_latest`、
    /// BGV 取初始化校准的 `__zl_adc_bgv`；公式与 [`Stmt::AdcReadMv`] 相同
    ///（`mV = raw × 1190 / bgv`；BGV=0 或商 > 65535 ⇒ 停机 trap，不夹取）。
    AdcReadMvIrq {
        /// 目标变量（DATA 里的 u16）。
        dst: String,
    },
    /// **`continuous = true` 下的 `read_mv()`（task-261）**：raw 来自该句柄的一次**续转**
    /// 读数（`AdcReadContinuous` 写进临时槽），BGV 来自初始化校准槽 `__zl_adc_bgv`；换算同
    /// [`Stmt::AdcReadMvIrq`]。**校准必须在 `continuous` 的首次启动之前**（lower 负责把它插到
    /// `adc_init` 最前面）。
    AdcReadMvFromRaw {
        /// 已读到的 12 位原始码（DATA u16；通常是 lower 声明的临时槽）。
        raw: String,
        /// 目标变量（DATA u16，mV）。
        dst: String,
    },
    /// **`read_mv()`（非中断模式，task-144）**：先轮询转换内部 BGV（通道 15）、再转换目标
    /// 通道，按 `mV = raw×1190/bgv` 换算；公式/证据等级/位宽见上面的长注释。
    AdcReadMv {
        /// 目标模拟输入脚（端口号, 位号）；用于设高阻输入 + 查目标通道号。
        pin: (u8, u8),
        /// 目标通道 `ADC_CHS[3:0]`（0..=14；通道 15 专用于 BGV，不能作目标）。
        channel: u8,
        /// `ADCCFG` 立即数（RESFMT=1 | SPEED）。
        adccfg: u8,
        /// 结果（u16，mV；DATA）。
        dst: String,
    },
    /// **硬件 SPI 主机 `write`**（task-109，L1）：STC8H 硬件 SPI（§20）。
    ///
    /// 序列：`P_SW1.SPI_S` 选脚 → 三根功能脚设模式（MOSI/SCLK 推挽、MISO 高阻；§10.1.2
    /// 印刷 p.327）→ `SPCTL = SSIG|SPEN|MSTR|CPOL|CPHA|SPR`（§20.2.2 印刷 p.714；速度表同页）
    /// → 清 `SPSTAT`（SPIF/WCOL 写 1 清，§20.2.1 印刷 p.713-714）→ 逐字节 `SPDAT=…` →
    /// 等 `SPIF`（`SPSTAT.B7`）→ 写 1 清 `SPIF`。MISO 数据丢弃（`write` 只发不收）。
    ///
    /// 出处：§20 印刷 **p.713**（硬件 SPI 存在 / 脚切换表）、**p.713-714**（SPSTAT/SPCTL/SPDAT
    /// 地址 CDH/CEH/CFH 与位定义）、**p.716-717**（单主单从/单主多从：SSIG=1、MSTR=1 主机模式）。
    SpiWrite {
        /// SPI_S[1:0]（P_SW1 的 B3:B2；§20.1 p.713）。
        spi_s: u8,
        /// `SPCTL` 的立即数（SSIG|SPEN|MSTR|DORD|CPOL|CPHA|SPR）。
        spctl: u8,
        /// MOSI 脚（端口号, 位号）—— 需要设成推挽输出。
        mosi: (u8, u8),
        /// MISO 脚 —— 设成高阻输入。
        miso: (u8, u8),
        /// SCLK 脚 —— 设成推挽输出。
        sclk: (u8, u8),
        /// 发送缓冲（XDATA 数组名, 长度）。
        tx: (String, u16),
    },
    /// **硬件 SPI 主机 `transfer`**（task-109，L2）：全双工；长度取两个缓冲里较短的
    ///（`spec/stdlib.json` 的 `Spi.transfer` 语义）。MOSI 逐字节取 `tx`，MISO 逐字节写进 `rx`。
    SpiTransfer {
        /// SPI_S[1:0]。
        spi_s: u8,
        /// `SPCTL` 立即数。
        spctl: u8,
        /// MOSI 脚。
        mosi: (u8, u8),
        /// MISO 脚。
        miso: (u8, u8),
        /// SCLK 脚。
        sclk: (u8, u8),
        /// 发送缓冲。
        tx: (String, u16),
        /// 接收缓冲。
        rx: (String, u16),
        /// 实际传输长度（min(两缓冲长度)，下译期算好）。
        len: u16,
    },
    /// `console.write`：向 UART1（`uart = 1`）或 UART2（`uart = 2`）轮询写一个字节。
    ConsoleWrite {
        /// 串口号（只认 1 / 2）。
        uart: u8,
        /// 要写的字节（u8）。
        value: Expr,
    },
    /// `console.write("...")`：把字符串按 **UTF-8 字节**逐个轮询写到 UART。
    ///
    /// 每个字节都走 [`Stmt::ConsoleWrite`] 的同一条轮询路径（等 `TI` / `S2TI` 后清标志），
    /// 所以 `\r\n` 也是两个真实字节。
    ConsoleWriteStr {
        /// 串口号（只认 1 / 2）。
        uart: u8,
        /// 要写的文本。
        text: String,
    },
    /// `console.write(n)`（十进制）：把 `u8` / `u16` / `u32` 值写成 ASCII（u8 ≤3 位、
    /// u16 ≤5 位、u32 ≤10 位）。
    ///
    /// 实现是**重复减法**（不调用除法库、不需要缓冲）：对 10 的幂（u32：1e9…1；
    /// u16：1e4…1；u8 先零扩展到 u16）依次减，减一次就 `INC` 一位数字；前导零被抑制
    /// （`0` 仍然输出 `"0"`）。`n` 本身不被破坏（先求值到临时变量）。
    ConsoleWriteDec {
        /// 串口号（只认 1 / 2）。
        uart: u8,
        /// 要写的值（`u8` / `u16` / `u32`）。
        value: Expr,
        /// **字节去向**（task-241）：`None` = 逐字节阻塞写（轮询，既有）；`Some` = 发送中断
        /// 模式的**非阻塞入队**（每个 ASCII 字节入 32 B 发送队列；满 ⇒ 丢新字节，可选 lazy
        /// `tx_dropped()` 计数；空闲 ⇒ 首字节立即启动）。真板未验证 ✗。
        tx: Option<UartTxQueueSrc>,
    },
    /// `console.read()`（UART1 接收）的**非阻塞**轮询：`RI = 1` 时读 `SBUF`、清 `RI`，
    /// 结果写进两个变量；`RI = 0` 时不阻塞（`flag` 写 0）—— 正好对应语言层
    /// `read() -> u8 | Empty` 的 `Ok(u8)` / `Empty` 两个变体。
    ///
    /// 出处：STC8H 手册 §16.2 印刷 **p.550**（`SCON = 98H`，位序 `SM0/FE SM1 SM2 REN
    /// TB8 RB8 TI RI`，复位 `0000,0000`；`SBUF = 99H`）＋ §16.3.1 印刷 **p.551**
    /// （`RI`：模式 0 外「串行接收到停止位的中间时刻由硬件自动将 RI 置 1 …… 响应中断后
    /// RI 必须由软件清零」；`REN`：0 禁止/1 允许接收；`SBUF`：读 SBUF = 读接收缓冲区、
    /// 写 SBUF = 触发发送）＋ §16.3.3 印刷 **p.554**（模式 1 接收过程：`REN=1` 检测 RxD
    /// 下降沿；条件 `RI=0` 且 `SM2=0`（或停止位=1）时装入 SBUF 并置 RI；「接收有效，
    /// 在响应中断后，RI 标志位必须由软件清 0」）。
    ///
    /// 为什么是**非阻塞**：`read()` 的语言层语义是"现在有字节就给、没有就是 `Empty`"，
    /// 不是"等到有字节"。等字节要靠调用方写成 `loop { match … }`。
    UartRead {
        /// 有无字节的标志变量名（`u8`：1 = 读到、0 = 空）。
        flag: String,
        /// 收到的字节写进哪个变量（`u8`）。
        data: String,
    },
    /// **STC8H UART2 初始化**（task-182）：`S2CON`/`S2BUF` + **Timer2 波特率发生器**。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * `S2CON = 9AH`：**B7 S2SM0、B6 -、B5 S2SM2、B4 S2REN、B3 S2TB8、B2 S2RB8、
    ///   B1 S2TI、B0 S2RI**（复位 `0100,0000`）；`S2BUF = 9BH`（读=接收缓冲，写=触发发送）——
    ///   §16.2 印刷 **p.550**、§16.4.1/16.4.2 印刷 **p.559**；
    /// * **波特率 = Timer2（不是 S2REL）**：手动例 `T2L/T2H = BRT`、`AUXR = 0x14`，
    ///   `BRT = 65536 - (FOSC/115200+2)/4`（注释式 `65536-11059200/115200/4`）——
    ///   §16.8.4 印刷 **p.580-583**（PDF 602-605）；`T2H=0D6H`、`T2L=0D7H`、
    ///   `AUXR=8EH`（B4 T2R 运行、B3 T2_C/T=0 定时、B2 T2x12=1 ⇒ 1T）—— 印刷 **p.550**；
    ///   ⇒ `baud = SYSclk / (4 × (65536 − reload))`（推导，证据 B；本后端要求**整除**，
    ///   否则 E8002，不做四舍五入）；
    /// * 引脚：`P_SW2.S2_S`（BAH.B0）：0 ⇒ RxD2=P1.0/TxD2=P1.1，1 ⇒ P4.6/P4.7 ——
    ///   §3.1.2 印刷 **p.95-96**、§16.1 印刷 **p.549-550**；
    /// * UART3/4 在本芯片存在（`S3CON=ACH`/`S3BUF=ADH`、`S4CON=84H`/`S4BUF=85H`，印刷
    ///   **p.550/383**）但**本批只做 UART2**（点名）。真板未验证 ✗。
    Uart2Init {
        /// TXD2 脚（端口号, 位号）：P1.1（S2_S=0）或 P4.7（S2_S=1）。
        txd: (u8, u8),
        /// RXD2 脚（端口号, 位号）：P1.0 或 P4.6。
        rxd: (u8, u8),
        /// `P_SW2.S2_S` 值（0/1）。
        s2_sel: u8,
        /// Timer2 重装值（`T2H:T2L`）。
        reload: u16,
        /// **Timer2 走 12T**（task-245，`Uart(baud_12t = true)`）：true ⇒ 清 `AUXR.T2x12`（B2=0）
        /// 并按 §16.4.3（印刷 p.560）的 12T 行：`reload = 65536 − SYSclk/(12×4×baud)`。
        twelve_bit: bool,
    },
    /// **UART1 接收中断初始化**（task-199）：环形缓冲 head/tail 清零 + `IE` 的 `ES|EA` 置位。
    ///
    /// 手册：`IE = A8H`：**B7 EA、B4 ES（串口 1 中断允许位）**（§12.4 表 印刷 **p.375**、
    /// §12.4.1 印刷 **p.377**）；UART1 中断向量 **0023H**（次序 4、请求 `RI||TI`、允许 `ES`，
    /// §12.3 中断列表 印刷 **p.372**）；`SCON.RI = 98H.B0`（§16.2 印刷 p.550），RI 置位后
    /// **必须软件清 0**（§16.3.1 p.551 / §16.3.3 p.554）。官方 UART1 中断例 §16.8.3 印刷
    /// **p.576-577**（`UartIsr() interrupt 4` + `SCON=0x50; ES=1; EA=1;`）。真板未验证 ✗。
    UartRingInit {
        /// 串口号（1..=4）：决定使能 `IE.ES`（UART1）或 `IE2.ES2/ES3/ES4`（UART2/3/4）。
        uart: u8,
        /// 环形缓冲（XDATA 数组名，32 B）。
        ring: String,
        /// 写指针（DATA u8）。
        head: String,
        /// 读指针（DATA u8）。
        tail: String,
    },
    /// **UART1~4 共用向量的中断服务体（TI 先 / RI 后）**（task-199/206/209）。
    ///
    /// 向量请求位是 `RI || TI`（§12.3 印刷 p.372）；TI=SxCON.B1、RI=SxCON.B0（§16.2 p.550 /
    /// §16.4.1 p.559）。发送（`tx` 为 Some）：清 TI → 从 32 B 环形发送队列取下一字节写 `SxBUF`，
    /// 队列空置空闲停发；接收（`rx` 为 Some）再清 RI → `MOV A,SxBUF` 写接收环。**先 TI 后 RI**
    ///（官方 ISR 例 §16.8.3 p.576-577 同样先判 TI）。真板未验证 ✗。
    UartIsr {
        /// 串口号（1..=4）。
        uart: u8,
        /// 接收环（XDATA 32 B, head DATA u8）；None = 未开接收中断。
        rx: Option<(String, String)>,
        /// 发送队列（XDATA 32 B）与 head/tail/idle（DATA u8）；None = 未开发送中断。
        tx: Option<(String, String, String, String)>,
        /// **环形缓冲覆盖计数**（task-219b 收尾续，lazy 插桩）：`Some((tail, counter))` =
        /// 用户调用过 `rx_dropped()` ⇒ 每次"环满（`(head+1)&0x1F == tail`）仍覆盖最旧字节"时把
        /// u16 计数 +1（低字节回绕进位，**不饱和** ✗）。`None` ⇒ ISR 字节序列与旧版**完全一致**。
        rx_drop: Option<(String, String)>,
    },
    /// **UART 环形缓冲覆盖计数读取**（task-219b 收尾续）：把 `counter` 的 u16 **零扩展**搬进
    /// `dst`（u32）。语义 = 接收环满后覆盖最旧未读字节的**事件次数**（不是"丢弃新字节"：
    /// 既有覆盖策略不变，只是把次数暴露出来）。真板未验证 ✗。
    UartRingDropped {
        /// 目标（DATA 里的 u32）。
        dst: String,
        /// 计数器槽名（DATA u16，由 lower 在用到 `rx_dropped()` 时声明）。
        counter: String,
    },
    /// **UART 中断静态优先级**（task-217）：`IP/IPH`（UART1 PS/PSH=B4）、`IP2/IP2H`
    /// （UART2 PS2/PS2H=B0）、`IP3/IP3H`（UART3 PS3/PS3H=B0、UART4 PS4/PS4H=B1）写 2 位
    /// 优先级 0..=3（0 最低/3 最高）。寄存器地址/位：`IP=B8H`/`IPH=B7H`/`IP2=B5H`/
    /// `IP2H=B6H`/`IP3=DFH`/`IP3H=EEH` —— §12.4 表 印刷 **p.375**。**只配置静态位，
    /// 不建模嵌套抢占/排队时序**（Exec8051 无中断派发）；真板未验证 ✗。
    UartIrqPriority {
        /// 串口号（1..=4）。
        uart: u8,
        /// 优先级 0..=3（`IPxH:IPx` 2 位）。
        prio: u8,
    },
    /// **`every` 任务的静态中断优先级**（task-219a）：`IP.B1 = PT0`、`IPH.B1 = PT0H`，
    /// 写 2 位优先级 0..=3（0 最低/3 最高）。寄存器/位：`IP=B8H`（PT0=B1）、`IPH=B7H`
    /// （PT0H=B1）—— §12.4 表 印刷 **p.375**。**只配置静态位，不建模嵌套抢占/排队时序**
    ///（Exec8051 无中断派发）；真板未验证 ✗。
    Timer0IrqPriority {
        /// 优先级 0..=3（`IPH.B1:IP.B1` 2 位）。
        prio: u8,
    },
    /// **UART 发送中断初始化**（task-209）：队列 head/tail 清零、`idle=1`，置使能位
    ///（UART1 `IE.ES|EA`；UART2~4 `IE2.ESx` + `IE.EA`）。真板未验证 ✗。
    UartTxInit {
        /// 串口号（1..=4）。
        uart: u8,
        /// 发送队列（XDATA 数组名, 32 B）。
        queue: String,
        /// 队首写指针（DATA u8）。
        head: String,
        /// 队尾读指针（DATA u8）。
        tail: String,
        /// 空闲标志（DATA u8：1=当前没有正在发送的字节）。
        idle: String,
    },
    /// **tx_interrupt 模式下的字符串/单字节写**（task-209）：字面量字节**非阻塞入队**，
    /// 空闲时立即写首字节 `SxBUF` 启动；**队列满丢弃新字节、无丢失计数 ✗**。
    UartTxWrite {
        /// 串口号（1..=4）。
        uart: u8,
        /// 要发送的字节（字面量编译期展开）。
        bytes: Vec<u8>,
        /// 发送队列（XDATA 数组名, 32 B）。
        queue: String,
        /// 队首写指针（DATA u8）。
        head: String,
        /// 队尾读指针（DATA u8）。
        tail: String,
        /// 空闲标志（DATA u8）。
        idle: String,
        /// **队列满丢弃计数槽名**（task-219b 收尾续）：`Some` = 该串口的 `tx_dropped()` 被用到，
        /// 入队时若队列满则把该 u16 DATA 计数 **饱和 +1**（`None` = 不计数，既有产物字节不变）。
        drop: Option<String>,
    },
    /// **UART 发送队列的丢弃计数读取**（task-219b 收尾续）：把 `counter` 的 u16 **零扩展**
    /// 搬进 `dst`（u32）。计数由 `UartTxWrite` 在队列满（`(head+1)&0x1F == tail`）时饱和 +1；
    /// 与行缓冲模式的 `UartTxDropped` 是**不同的槽**（那是写超时计数）。
    UartTxQueueDropped {
        /// 目标（DATA 里的 u32）。
        dst: String,
        /// 计数器槽名（DATA u16，由 lower 在用到 `tx_dropped()` 时声明）。
        counter: String,
    },
    /// **UART1 接收中断模式下的 `read()`**（task-199）：从环形缓冲取一个字节（非阻塞）。
    /// `head == tail` ⇒ `flag = 0`（`Empty`）；否则 `data = ring[tail & 0x1F]`、
    /// `tail = (tail+1) & 0x1F`、`flag = 1`（`Ok(b)`）。语言语义与原有 `UartRead` 相同。
    UartRingRead {
        /// 环形缓冲（XDATA）。
        ring: String,
        /// 写指针（DATA u8）。
        head: String,
        /// 读指针（DATA u8）。
        tail: String,
        /// 有无字节的标志变量（u8：1=读到、0=空）。
        flag: String,
        /// 收到的字节写进哪个变量（u8）。
        data: String,
    },
    /// **PWM 实时触发 ADC 初始化**（task-191）：`ADC_CONTR = ADC_POWER | ADC_EPWMT | ADC_CHS`。
    ///
    /// 手册依据：`ADC_CONTR= BCH` 的 **B4 = ADC_EPWMT（使能 PWM 实时触发 ADC）**，详情见
    /// §19.1.1 印刷 **p.678**（PDF 700）；§22.7.5 印刷 **p.812-813** 的注：「当需要使用 PWM 触发
    /// ADC 转换时，需要先设置 ADC_CONTR 里的 ADC_POWER、ADC_CHS 以及 ADC_EPWMT，当 PWM 产生
    /// TRGO 内部信号时，系统会自动设置 ADC_START 来启动 AD 转换」；范例 §22.8.18 印刷
    /// **p.877-878**：`ADC_CONTR = ADC_POWER | ADC_EPWMT | 通道` → 等电源稳定 → `PWMA_CR2=0x20`
    /// （MMSA=010 更新事件为 TRGO）→ `PWMA_CR1=0x01`（CEN）开始周期触发。
    ///
    /// 本后端：单通道 + 单个 PWMA 单通道 Pwm 作触发源，**更新事件（周期）触发**；
    /// 不写 `ADC_START`（由 TRGO 硬件置位）。真板未验证 ✗。
    AdcInitEpwmt {
        /// 模拟输入脚（设为高阻输入，§19.1.1 p.678）。
        pin: (u8, u8),
        /// `ADC_CHS[3:0]`。
        channel: u8,
        /// `ADCCFG`（RESFMT=1 右对齐 + SPEED，§19.1.2 p.679-680）。
        adccfg: u8,
    },
    /// **PWMA 的 TRGO 选择（PWM 实时触发 ADC 的 PWM 侧配置）**（task-191）：
    /// 写 `PWMA_CR2 = FEC1H` 的 `MMSA[2:0] = 010`（**更新事件**为 TRGO），
    /// 使每周期更新事件自动触发 ADC（官方范例 §22.8.18 印刷 p.877-878）。
    /// `MMSA` 主模式选择表见 §22.7.5 印刷 p.813（000 复位/001 使能-CEN/010 更新/011 比较脉冲/
    /// 100-111 比较 OCxREF）；**只有 PWMA 的 TRGO 能触发 ADC**（p.814 注）。
    PwmaTriggerAdc {
        /// `PWMA_CR2.MMSA[2:0]` 编码（写 `PWMA_CR2` 的 B6:B4）：
        /// `0x10`=001 CEN 使能信号（官方例 §22.8.17 印刷 p.876-877，`PWMA_CR2=0x10`）；
        /// `0x20`=010 更新事件（PWM 周期重复触发，§22.8.18 p.877-878）；
        /// `0x30`=011 比较脉冲（`CC1IF` 在 `CNT==CCR1` 时置位，§22.7.9 p.817；**仅位表、
        /// 无官方范例**）；`0x40`=100 OC1REF（同上，**仅位表、无官方范例**）；
        /// `0x50/0x60/0x70`=101/110/111 OC2/3/4REF（需通道 2/3/4 ⇒ 8051 单通道 PWM1 **未做 ✗**）。
        mmsa: u8,
    },
    /// **PWM 触发模式下的一次 `Adc.read()`**（task-191）：只等 `ADC_FLAG` → 清 FLAG → 读
    /// `ADC_RES/ADC_RESL`（右对齐 12 位）；**不写 `ADC_START`、不续转**（触发由 PWM TRGO 产生；
    /// 官方 ISR 例 §22.8.17/22.8.18 印刷 p.876-878 只 `ADC_CONTR &= ~ADC_FLAG`）。
    AdcReadEpwmt {
        /// 结果变量（DATA 里的 u16）。
        dst: String,
    },
    /// **STC8H UART3 / UART4 初始化**（task-185）：`S3CON`/`S4CON` + **共享 Timer2 波特率**。
    ///
    /// 手册事实/页号（印刷页 = PDF 页 − 22）：
    /// * `S3CON = ACH`（B7 S3SM0、B6 S3ST3、B5 S3SM2、B4 S3REN、B3 S3TB8、B2 S3RB8、
    ///   B1 S3TI、B0 S3RI，复位 `0000,0000`）、`S3BUF = ADH`；`S4CON = 84H`（B7 S4SM0、
    ///   B6 S4ST4、…）、`S4BUF = 85H` —— §16.2 表 印刷 **p.550**、通用 SFR 表 印刷 **p.383**；
    /// * **波特率可用 Timer2**（本后端选这个共享方案）：官方例 `S3CON=10H`、`T2L/T2H=BRT`、
    ///   `AUXR=14H`（UART3 §16.8.5 印刷 **p.584-586**）；`S4CON=10H`、`T2L/T2H=BRT`、
    ///   `AUXR=14H`（UART4 §16.8.7 印刷 **p.591-595**）。⇒ UART2/3/4 共享 Timer2：
    ///   **同程序里它们的波特率必须一致**（否则 E8002），`baud = SYSclk/(4×(65536−reload))`；
    /// * **专用定时器方案未做 ✗**（手册也给了 UART3 用 Timer3：`S3CON=50H`、`T3L/T3H`、
    ///   `T4T3M=0AH` §16.8.6 p.587-590；UART4 用 Timer4：`S4CON=50H`、`T4L/T4H`、
    ///   `T4T3M=0A0H` §16.8.8 p.595-598；`T4T3M=0D1H`、`T3H/T3L=0D4H/0D5H`、
    ///   `T4H/T4L=0D2H/0D3H`）；
    /// * 引脚：`P_SW2` 的 **S3_S（B1）**：0 ⇒ RxD3=P0.0/TxD3=P0.1、1 ⇒ P5.0/P5.1；
    ///   **S4_S（B2）**：0 ⇒ RxD4=P0.2/TxD4=P0.3、1 ⇒ P5.2/P5.3 —— §3.1.2 印刷 **p.95-96**、
    ///   §16.1 印刷 **p.549-550**；
    /// * 中断（本批未做 ✗）：UART3 向量 17（0x008B）、UART4 向量 18（0x0093）；`IE2` 的
    ///   ES3=B3（`IE2=08H`）、ES4=B4（`IE2=10H`）—— §16.8.5/16.8.7 例 印刷 p.584-599。
    ///
    /// 真板未验证 ✗。
    Uart34Init {
        /// 串口号（3 或 4）。
        uart: u8,
        /// TXD 脚（P0.1/P5.1 或 P0.3/P5.3）。
        txd: (u8, u8),
        /// RXD 脚（P0.0/P5.0 或 P0.2/P5.2）。
        rxd: (u8, u8),
        /// `P_SW2` 的选择位值（S3_S 或 S4_S，0/1）。
        s_sel: u8,
        /// 波特率定时器：`2` = 共享 Timer2（缺省，task-185 行为）；`3`/`4` = 专用 Timer3/Timer4
        ///（task-188，`baud_timer` 配置显式选择；`timer=3` 只允许 UART3、`timer=4` 只允许 UART4）。
        timer: u8,
        /// 重装值：`timer=2` ⇒ `T2H:T2L`；`timer=3/4` ⇒ `T3H:T3L`/`T4H:T4L`。
        ///
        /// 公式（1T，由官方例推得、**证据 B**）：`baud = SYSclk/(4×(65536−reload))`；
        /// **12T 模式未用/未做 ✗**（12T 时周期 ×12；本后端固定写 `T3x12/T4x12=1`）。
        reload: u16,
        /// **波特率定时器走 12T**（task-245）：true ⇒ Timer2 清 `AUXR.T2x12`（B2=0）、
        /// Timer3/4 清 `T4T3M.T3x12/T4x12`（B1/B5=0），重装 = `65536 − SYSclk/(12×4×baud)`
        /// （§16.5.3 印刷 p.563 / §16.6.3 p.566 / §16.4.3 p.560）。
        twelve_bit: bool,
    },
    /// **STC8H UART3 / UART4 非阻塞接收**（task-185）：`S3CON`/`S4CON` 不可位寻址 ⇒
    /// `MOV A,SxCON` + `JNB ACC.0`；有字节读 `SxBUF`、软件清 `SxRI`（`ANL SxCON,#0FEH`）。
    /// 页号/语义见 [`Stmt::Uart34Init`]。真板未验证 ✗。
    Uart34Read {
        /// 串口号（3 或 4）。
        uart: u8,
        /// 有无字节的标志变量（u8：1=读到、0=空）。
        flag: String,
        /// 收到的字节写进哪个变量（u8）。
        data: String,
    },
    /// **STC8H UART2 非阻塞接收**（task-182）：`S2CON(9AH)` **不可位寻址** ⇒ 每轮
    /// `MOV A,S2CON` + `JNB ACC.0`；有字节读 `S2BUF`、**软件清 `S2RI`**（`ANL S2CON,#0FEH`）。
    /// 页号/语义见 [`Stmt::Uart2Init`]（§16.4.1 印刷 p.559）。真板未验证 ✗。
    Uart2Read {
        /// 有无字节的标志变量（u8：1=读到、0=空）。
        flag: String,
        /// 收到的字节写进哪个变量（u8）。
        data: String,
    },
    /// `if cond { then } else { otherwise }`。
    If {
        /// 条件。
        cond: Cond,
        /// 条件为真。
        then: Vec<Stmt>,
        /// 条件为假。
        otherwise: Vec<Stmt>,
    },
    /// `while cond { body }`。
    While {
        /// 条件。
        cond: Cond,
        /// 循环体。
        body: Vec<Stmt>,
    },
    /// `loop { body }`：**无限循环**（`label: body; LJMP label`）。
    ///
    /// 为什么需要它：8051 的 `main` 是"从上往下跑完就飞出去"，没有运行时帮你停在那里。
    /// 一个把打印放在主循环里的程序必须有一个不退出的循环（`IF` 单条 `if` 只能判一次）；
    /// 用 [`Stmt::While`] 写 `while 1 == 1` 虽然也能编（骨架会把常量比较算出个结果），
    /// 但那种写法在代码里读起来像"条件可能变"，不如显式说"这就是主循环"。
    ///
    /// 语义与 `while (1)` 完全一致：先执行一次 `body`，再无条件跳回开头。`body` 里的
    /// [`Stmt::Break`] 可以跳出去（`emit` 在循环出口放一个标签），`continue` 回到开头。
    LoopForever {
        /// 循环体。
        body: Vec<Stmt>,
    },
    /// `break`：跳出**最近一层**循环（`while` / `for` 下沉出的 `while` / `loop`）。
    ///
    /// **为什么是显式的 `Break` 而不是 `Jump { label }`**：目标标签是 `emit` 按循环结构
    /// 自己起的名字（`while_end_N` 之类），IR 层不该、也无法知道它；`emit` 在发射
    /// [`Stmt::While`]/[`Stmt::LoopForever`] 时把 `(continue 标签, break 标签)` 压一个
    /// **循环栈**，`Break`/`Continue` 取栈顶 —— 于是嵌套循环天然只跳最近一层，
    /// 而所有既有 `While`/`LoopForever` 的构造点一个都不用改。
    Break,
    /// `continue`：进入**最近一层**循环的下一轮。
    ///
    /// 落点：`while`/`loop` 是循环条件/开头；`for` 下沉出的 `while` 是
    /// [`Stmt::ContinueTarget`] 处 —— 即**增量语句之前**（见那里的出处说明）。
    Continue,
    /// **本循环的 `continue` 落点**（只由 `lower` 插进 `for` 下沉出的 [`Stmt::While`] 体里，
    /// 位置正好在增量语句之前；用户程序写不出它，这是下沉细节）。
    ///
    /// 为什么需要这个标记：ZL 的语义是「`for` + `continue` 会正常执行递增步」
    /// （`docs/14-gaps-decisions.md:243` 决策 4 表；ARM 后端同样把 `continue` 目标放在
    /// 递增步上，见 `crates/zl-arm/src/lib.rs` 的 `ForRange` 三个标签 `top/cont/end`）。
    /// 而 8051 的 IR 把 `for` 下沉成 `while` ＋"循环体末尾 `i = i + 1`" —— 如果
    /// `continue` 像普通 `while` 那样跳回条件处，就会**跳过**递增步（错误的语义：
    /// `for i in 0..n { continue }` 会变成死循环）。所以 `lower` 在增量前插这个标记，
    /// `emit` 把当前循环的 continue 标签落在标记处 ⇒ 语义与 C/ARM 一致。
    ContinueTarget,
    /// **数组元素写**：`buf[i] = value` / `state.buf[i] = value`（元素类型本轮只做 u8）。
    ///
    /// `name`/`index` 的口径同 [`Expr::Index`]；`value` 必须是 u8（`lower` 把关）。
    ///
    /// **越界**：常量下标在 `lower` 点名（编译错误）；运行期下标在 `emit` 做
    /// `CLR C` ＋ `SUBB A,#len` ＋ `JC`，越界 ⇒ **确定停机** `SJMP $`
    /// （`docs/04-语义规范.md:110` 表格「数组越界 | 运行期检查 → trap」；
    /// 8051 没有 trap/非法指令编码，与运行期除零/`as` 窄化检查同一出口）。
    IndexAssign {
        /// 数组变量名（[`Global`] 里的名字）。
        name: String,
        /// 下标（常量 = [`Expr::U8`]/[`Expr::U16`]；运行期必须 u8）。
        index: Expr,
        /// 新值（u8）。
        value: Expr,
    },
    /// **`Uart.take_line(inout buf)` 的非阻塞取行原语**（行缓冲在 `emit` 侧按 UART 实例
    /// 固定分配：XDATA 32 B 行缓冲 ＋ 长度/就绪/丢弃计数）。
    ///
    /// 语义对齐 C 端真机运行时（`crates/zl-rt/runtime/zl_rt_bare.c` 的 `uart_drain`/
    /// `zl_uart_take_line`，`ZL_UART_LINE_MAX = 32u`，见 `zl_rt.h`）：
    /// * 行结束判据是 **`\n` 或 `\r` 任一**（`b == '\n' || b == '\r'`）；**空行不交付**
    ///   （`uart_len == 0` 时换行只被吃掉，`\r\n` 不会多出一条空行）；
    /// * 行满（长度 = 32）时的字节：**先把当前行标记为可交付，再丢这一个字节并计入
    ///   `rx_dropped`（饱和计数）** —— 不静默丢、也不把整行一直卡住；
    /// * 交付时 `n = min(行长, 缓冲容量)`（容量 = 目标数组长度）；**超出容量的尾巴被丢弃**
    ///   （这是 C 端 `take_line` 的既有口径，报告里如实写明）。
    UartTakeLine {
        /// 目标缓冲区（数组变量名：`state` 数组或数组形参；容量 = 数组长度）。
        buf: String,
        /// 取到的字节数（u16）落到哪个变量。
        len: String,
        /// 标志变量（u8：1 = 取到一行、0 = Empty）。
        flag: String,
        /// **字节来源**（task-239）：`None` = 轮询 `SCON.RI`（既有）；`Some` = 从接收环取
        ///（`Uart(rx_interrupt = true)` 模式，ISR 填环、主循环 drain）。
        /// 两种来源走**同一套**换行/空行/行满/交付口径（对齐 C 端 `uart_drain`）。
        ring: Option<UartRingSrc>,
    },
    /// **`Uart.flush(Duration)`**：8051 的写是**逐字节等 `TI` 完成的同步写**（没有后台发送队列），
    /// 所以调用 flush 时没有挂起字节 ⇒ 清掉可能残留的 `TI` 后返回 `Ok`（flag = 1）。
    ///
    /// 与 C 端真机档的差异（报告写明）：`zl_rt_bare.c` 的 `zl_uart_flush` 不做等待、**恒返回
    /// `Timeout`**（tag=1）；8051 这里能给出更准确的语义，因为写路径已经把"等 TI"做在前面的语句里。
    /// `Duration` 实参不消费（C 端 `zl_uart_flush(h)` 也收不到 duration，超时语义在运行时内部）。
    UartFlush {
        /// 结果变量（u8：1 = Ok、0 = Timeout）。
        flag: String,
    },
    /// **`Uart.baud(u32)` 运行期改速**：把新的定时器 1 重装值写进 `TH1`/`TL1`
    /// （模式 2 是 8 位自动重装，两个寄存器同值）。
    ///
    /// 公式（手册 §16.3.6 波特率表，印刷 p.555，Timer1 / 模式 2 / 1T / SMOD=1 一行）：
    /// `重装值 = 256 − 2^SMOD × SYSclk / (32 × 波特率)`；`SMOD=1` 由初始化写 `PCON.7` 定死，
    /// `AUXR.T1x12=1`（1T）同样在初始化里写死 ⇒ 运行期只改重装值即可。
    /// `baud` 字段保留原值，供 `emit` 计算"等 TI 上界"（改速后要用**最慢**的那个上界）。
    UartSetBaud {
        /// 重装值（`TH1 = TL1 = reload`，1..=255）。
        reload: u8,
        /// 源波特率（Hz）。
        baud: u32,
    },
    /// **`Uart.tx_dropped()`**：发送方向丢掉的字节数（`u32`；8051 的"丢"= **等 TI 超时**）。
    ///
    /// 与 C 端口径的差异（报告写明）：C 端真机档在**没接驱动**时才计 `tx_drop`；8051 后端总
    /// 有驱动（直接写 `SBUF`），但每次写是**有界**等 `TI`，超时后照样清 `TI` 继续 ⇒ 这一帧
    /// 实际没发出去，计一次丢弃（饱和到 65535）。让应用能看出"有没有静默丢字节"。
    UartTxDropped {
        /// 结果落到哪个变量（`u32`）。
        dst: String,
    },
    /// **`Uart.rx_len()`**：行缓冲里当前攒的字节数（`u16`，**不消费**）。
    UartRxLen {
        /// 结果落到哪个变量（`u16`）。
        dst: String,
    },
    /// **`Uart.rx_dropped()`**：接收方向被丢掉的字节数（`u32`；内部 `u16` 饱和到 65535）。
    UartRxDropped {
        /// 结果落到哪个变量（`u32`）。
        dst: String,
    },
    /// **函数返回**（只出现在 [`Function::body`] 里；`main` 不返回）。
    ///
    /// 值先求值进该函数的**静态返回值槽**，再 `LJMP` 到函数出口的 `RET`（`22`）。
    /// 与"局部变量静态分配"同一口径：没有真栈帧，只有 LCALL/RET 用的硬件栈（放返回地址）。
    Return(Option<Expr>),
    /// **调用**（返回值丢弃 / void 函数）：先把实参写进被调函数的**静态形参槽**，再 `LCALL`。
    ///
    /// 8051 没有栈帧/重入：形参槽与被调函数的局部变量都是**固定全局地址**，
    /// 所以递归/重入被 `lower` 点名禁止（`emit` 也按"每函数一组固定槽"生成）。
    Call {
        /// 被调函数名（[`Function::name`]）。
        name: String,
        /// 实参（顺序与形参一一对应）。
        args: Vec<Arg>,
    },
    /// **调用并把返回值存进 `dst`**（`let x = f(…)` / `state.x = f(…)`）。
    CallAssign {
        /// 被调函数名。
        name: String,
        /// 返回值落到哪个变量（全局/静态局部）。
        dst: String,
        /// 实参。
        args: Vec<Arg>,
    },
}

/// 一个函数形参的类别（**8051 的静态帧模型**）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// 标量按值传递：值写进该形参的静态槽（`u8/u16/u32`）。
    Scalar(Type),
    /// **数组形参**（只读或 `inout`）：编译期已知长度的数组，调用期把数组**基址**
    /// （XDATA 16 位地址）写进该形参的静态槽；被调方按下标读写（与 `state` 数组同一条寻址路径）。
    ///
    /// 为什么只传基址、不传长度：ZL 用户函数的数组形参必须是**具体长度**（`u8[N]`；
    /// 语法不接受 `u8[]` 的形参）⇒ 长度在编译期已知，被调方直接用类型里的长度做越界检查/循环上界。
    Array {
        /// 元素类型（本轮只做 u8）。
        elem: Type,
        /// 元素个数（编译期已知）。
        len: u16,
    },
}

/// 一个函数形参。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Param {
    /// 参数名（`lower` 会按函数做**命名空间隔离**，避免两个函数的同名局部/形参撞车）。
    pub name: String,
    /// 类别（标量/数组）。
    pub kind: ParamKind,
}

/// 一个用户函数（`fn f(…) -> T { … }`）。
///
/// **没有栈帧/重入**：形参槽、返回值槽、局部变量都是静态分配的固定地址
/// （与既有"局部变量静态分配"口径一致；`main` 的局部也是全局）。
/// 硬件栈只用来存 `LCALL` 的返回地址（每层 2 字节）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Function {
    /// 函数名（源码名；标签由 `emit` 加前缀）。
    pub name: String,
    /// 形参。
    pub params: Vec<Param>,
    /// 返回类型（`None` = void；union 返回见 `ret_union`）。
    pub ret: Option<Type>,
    /// **union 返回值的静态返回槽**（task-174）：`<fn>$ret`（tag u8）＋
    /// `<fn>$ret__pl`（定宽 payload，可选）。函数内 `return` 把 tag+payload 写进这两个
    /// DATA 槽；调用点**紧接着**整块复制到目标。
    ///
    /// 为什么用静态槽（而非调用方缓冲/隐藏指针）：8051 本后端所有局部/形参/返回槽都是
    /// **静态帧**（无栈、无重入；递归已由 `check_call_graph` 禁止），且 union 返回值
    /// **只允许立即消费位置**（`let x: U = f()` / `state.u = f()`）⇒ 任一时刻最多一个
    /// 未复制的 union 返回值 ⇒ 静态槽不会互相覆盖。调用方缓冲要用 `@Ri`/DPTR 间接写，
    /// 指令面见 STC8H 手册指令集 印刷 p.364-366（`MOV @Ri,A`/`MOVX @DPTR,A`），本批未走。
    /// 真板未验证 ✗。
    pub ret_union: Option<UnionRet>,
    /// 函数体（末尾的 `Return` 是可选的：没有就顺序落到隐式返回）。
    pub body: Vec<Stmt>,
}

/// union 返回值的静态返回槽（task-174）：tag 槽 + 可选 payload 槽（均为 DATA 标量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnionRet {
    /// tag 槽名（u8）。
    pub tag: String,
    /// payload 槽名 + 类型（无载荷 union 为 `None`）。
    pub payload: Option<(String, Type)>,
}

/// 调用实参。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Arg {
    /// 标量按值：调用前把表达式求值进形参槽。
    Value(Expr),
    /// 数组实参：把该数组的基址写进被调函数的数组形参槽。
    ///
    /// 名字是**数组在 IR 里的名字**（全局/局部/`state` 数组，或**调用方自己的数组形参**——
    /// 后者把调用方的基址槽原样抄给被调方，用于把缓冲再传下去）。
    Array(String),
}

/// `every`（Timer0 中断）的骨架形状。
///
/// # 周期上限与"软件分频"
///
/// Timer0 模式 0 是 **16 位自动重装**（手册 §16 p.1146-1148），`period_us` 的重装数按
/// `65536 - clock_hz × period_us / 1e6` 算。`T0x12 = 1`（1T）时计数脉冲就是系统时钟，
/// 所以**硬件单次中断的上限**是 `65536 / clock_hz`：24 MHz 下只有 **2730.7 µs**（约 2.73 ms）。
///
/// 因此 `period_us = 500_000`（0.5 s）**不可能**直接用 16 位重装数做到；本骨架的做法是
/// 选一个能装下的硬件周期（例如 2 ms），在 [`Timer0::body`] 里用一个 `u16` 计数器做软件分频
/// （`counter += 1; if counter == 250 { toggle }`）。`emit` 对超出 16 位的 `period_us`
/// **点名报错**，不会悄悄截断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Timer0 {
    /// 中断周期（微秒）。按 1T 模式换算重装数：`65536 - clock_hz * period_us / 1e6`。
    ///
    /// 必须满足 `1 <= clock_hz * period_us / 1e6 <= 65536`；24 MHz / 1T 下最大约 2730 µs。
    pub period_us: u32,
    /// 中断服务程序。
    pub body: Vec<Stmt>,
}

/// 一个可编译的程序。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    /// 全局变量（以及函数内 `let` —— 它们也会被收集进来）。
    pub globals: Vec<Global>,
    /// 用户函数（不含 `main`；`main` 的语句在 [`Program::main`]）。
    pub fns: Vec<Function>,
    /// `main` 的语句。
    pub main: Vec<Stmt>,
    /// `every` Timer0 中断（最多一个）。
    pub timer0: Option<Timer0>,
    /// 系统时钟（Hz）—— 重装数的唯一依据（板级事实）。
    pub clock_hz: u32,
    /// UART1 的波特率；`None` = 不初始化 UART1（`console.write` 仍然可以写，但波特率由调用方负责）。
    pub uart1_baud: Option<u32>,
    /// **UART1 走 12T 波特率模式**（task-243，`Uart(baud_12t = true)`）：true ⇒ 清
    /// `AUXR.T1x12`（B6=0）并按手册 §16.3.6 的 12T 行重算 `TH1/TL1`
    /// （`256 − 2^SMOD×SYSclk/(12×32×波特率)`；印刷 p.555）。缺省 false（1T，旧产物不变）。
    pub uart1_12t: bool,
    /// **UART1 工作模式**（task-254，`Uart(mode = 0|1|2)`）：**1 = 模式 1（缺省，8 位 UART +
    /// 可变波特率，旧产物逐字节不变）**；**0 = 模式 0（同步移位寄存器，固定 `SYSclk/12`）**；
    /// **2 = 模式 2（9 位 UART，固定 `SYSclk/64`）**。模式 0/2 不占用定时器 ⇒
    /// `uart1_baud` 为 `None`，固定波特率由 [`crate::emit::Emit::emit_uart1_fixed_init`] 按模式写
    /// `SCON`/`AUXR`/`PCON`。手册：模式表 §16.3.1 印刷 p.551、模式 0 §16.3.5 p.552-553、
    /// 模式 2 §16.3.7 p.556。
    pub uart1_mode: u8,
}
