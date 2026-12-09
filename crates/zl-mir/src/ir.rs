//! 目标无关 IR 的定义。
//!
//! P1b 用**树形 IR**：表达式是表达式树、语句是语句树（`if`/`while`/`loop` 保结构）。
//! 这样代码生成可以直接映射到 C；CFG 化、常量折叠、DCE、内联等 pass 在 P2 引入。

use zl_hir::{IntTy, Type as HTy};

/// 机器无关的基本类型。P1b 只覆盖标量（联合/数组见 `E8002`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ty {
    /// `u8`
    U8,
    /// `u16`
    U16,
    /// `u32`
    U32,
    /// `u64`
    U64,
    /// `i8`
    I8,
    /// `i16`
    I16,
    /// `i32`
    I32,
    /// `i64`
    I64,
    /// `bool`
    Bool,
    /// `f32`
    F32,
    /// 联合（名义，tagged union）：索引到 [`Program::unions`]。
    Union(u16),
    /// 记录（struct）：索引到 [`Program::records`]。
    Record(u16),
    /// 定长数组：索引到 [`Program::arrays`]。
    Array(u16),
    /// 字符串视图：`{ const u8 *p; u32 n; }`（**字节 + 显式长度**，没有 NUL）。
    ///
    /// 为什么是肥指针而不是裸指针：`Buf.as_str()`、局部变量与形参的 `str` 长度只有
    /// 运行期知道；裸指针会让 `len()`/`eq()`/`has_prefix()` 无从下手。编译期常量
    /// （字面量/常量/`++`）也统一成这个视图，生成 C 里指向 `.rodata` 的静态数组。
    Str,
    /// 固定缓冲（`Buf` / `Buf(N)`）：`u8 data[N] + u16 len`，无分配。
    Buf,
    /// 编译期时间量（C 侧用毫秒整数表示）。
    Duration,
    /// 外设句柄（引脚绑定的值）。
    ///
    /// 单独一个类型而不是复用 `U8`：句柄**只能**出现在"期望类型是句柄"的地方
    /// （形参、实参、句柄之间赋值），于是"外设名当值用"那条边界不会被顺手放开。
    /// 具体是哪个种类由声明/形参表记着（方法签名要按种类查）。
    Handle,
    /// 无返回值。
    Void,
    /// 类型未知（上下文无法确定）：下游**不检查**，代码生成不应遇到。
    Error,
}

impl Ty {
    /// 从 HIR 类型映射；`None` 表示 P1b 后端暂不支持（调用方报 `E8002`）。
    pub fn from_hir(t: &HTy) -> Option<Ty> {
        Some(match t {
            HTy::Int(IntTy::U8) => Ty::U8,
            HTy::Int(IntTy::U16) => Ty::U16,
            HTy::Int(IntTy::U32) => Ty::U32,
            HTy::Int(IntTy::U64) => Ty::U64,
            HTy::Int(IntTy::I8) => Ty::I8,
            HTy::Int(IntTy::I16) => Ty::I16,
            HTy::Int(IntTy::I32) => Ty::I32,
            HTy::Int(IntTy::I64) => Ty::I64,
            HTy::Bool => Ty::Bool,
            HTy::Float => Ty::F32,
            HTy::Duration => Ty::Duration,
            // 外设句柄：MIR 里就是一个句柄值（种类由声明/形参表记着）
            HTy::Periph(_) => Ty::Handle,
            HTy::Str => Ty::Str,
            HTy::Buf(_) => Ty::Buf,
            HTy::Void => Ty::Void,
            // 「未知」不是「不支持」：原样带下去，交给上下文决定
            HTy::Error => Ty::Error,
            _ => return None,
        })
    }

    /// C 类型名。
    pub fn c_name(self) -> &'static str {
        match self {
            Ty::U8 => "u8",
            Ty::U16 => "u16",
            Ty::U32 => "u32",
            Ty::U64 => "u64",
            Ty::I8 => "i8",
            Ty::I16 => "i16",
            Ty::I32 => "i32",
            Ty::I64 => "i64",
            Ty::Bool => "bool",
            Ty::F32 => "float",
            Ty::Union(_) => "zl_union",
            Ty::Record(_) => "zl_record",
            Ty::Array(_) => "zl_array",
            Ty::Str => "zl_str",
            Ty::Buf => "zl_buf",
            Ty::Duration => "u32",
            // 句柄就是一个整数值（C 侧是 `ZL_PERIPH_*` 枚举，隐式转换到 u8 没问题）
            Ty::Handle => "u8",
            Ty::Void => "void",
            // 未知类型不应到达代码生成（HIR 的 E3002/E8002 会先拦住）
            Ty::Error => "u8",
        }
    }

    /// 是否是数组。
    pub fn is_array(self) -> bool {
        matches!(self, Ty::Array(_))
    }

    /// 是否无符号整数。
    pub fn is_unsigned(self) -> bool {
        matches!(self, Ty::U8 | Ty::U16 | Ty::U32 | Ty::U64)
    }

    /// 是否是联合类型。
    pub fn is_union(self) -> bool {
        matches!(self, Ty::Union(_))
    }

    /// 是否是整数。
    pub fn is_int(self) -> bool {
        !matches!(
            self,
            Ty::Bool | Ty::F32 | Ty::Void | Ty::Union(_) | Ty::Error | Ty::Str | Ty::Buf
        )
    }

    /// 类型是否未知。
    pub fn is_error(self) -> bool {
        self == Ty::Error
    }

    /// 位宽（非整数返回 `None`）。
    pub fn bits(self) -> Option<u32> {
        Some(match self {
            Ty::U8 | Ty::I8 => 8,
            Ty::U16 | Ty::I16 => 16,
            Ty::U32 | Ty::I32 => 32,
            Ty::U64 | Ty::I64 => 64,
            _ => return None,
        })
    }
}

/// 二元运算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    /// `+`
    Add,
    /// `-`
    Sub,
    /// `*`
    Mul,
    /// `/`
    Div,
    /// `%`
    Rem,
    /// `+%`
    AddWrap,
    /// `-%`
    SubWrap,
    /// `*%`
    MulWrap,
    /// `+|`
    AddSat,
    /// `-|`
    SubSat,
    /// `*|`
    MulSat,
    /// `+?`
    AddChk,
    /// `-?`
    SubChk,
    /// `*?`
    MulChk,
    /// `<<`
    Shl,
    /// `>>`
    Shr,
    /// `and`（`bool` 走逻辑，整数走逐位 —— 见 docs/03 §4）
    And,
    /// `or`
    Or,
    /// `xor`（`bool` 走逻辑，整数走逐位）
    Xor,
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

impl BinOp {
    /// 是否是比较运算（结果是 `bool`）。
    pub fn is_cmp(self) -> bool {
        matches!(
            self,
            BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
        )
    }

    /// 是否是逻辑运算（短路）。
    pub fn is_logical(self) -> bool {
        matches!(self, BinOp::And | BinOp::Or)
    }

    /// C 运算符。
    pub fn c_op(self) -> &'static str {
        match self {
            BinOp::Add | BinOp::AddWrap => "+",
            BinOp::Sub | BinOp::SubWrap => "-",
            BinOp::Mul | BinOp::MulWrap => "*",
            BinOp::Div => "/",
            BinOp::Rem => "%",
            BinOp::Shl => "<<",
            BinOp::Shr => ">>",
            BinOp::And => "&&",
            BinOp::Or => "||",
            BinOp::Xor => "!=",
            BinOp::Eq => "==",
            BinOp::Ne => "!=",
            BinOp::Lt => "<",
            BinOp::Le => "<=",
            BinOp::Gt => ">",
            BinOp::Ge => ">=",
            // 饱和/检查运算由运行时辅助函数实现
            BinOp::AddSat | BinOp::SubSat | BinOp::MulSat => "?",
            BinOp::AddChk | BinOp::SubChk | BinOp::MulChk => "?",
        }
    }

    /// 需要运行时辅助函数的运算（饱和/检查）。
    pub fn helper(self) -> Option<&'static str> {
        Some(match self {
            BinOp::AddSat => "zl_add_sat",
            BinOp::SubSat => "zl_sub_sat",
            BinOp::MulSat => "zl_mul_sat",
            BinOp::AddChk => "zl_add_chk",
            BinOp::SubChk => "zl_sub_chk",
            BinOp::MulChk => "zl_mul_chk",
            _ => return None,
        })
    }
}

/// 一元运算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    /// 取负 `-`
    Neg,
    /// `not`（逻辑非，只对 bool）
    Not,
    /// `~`（按位取反，只对整数）
    BitNot,
}

/// 编译期常量。
///
/// 注意：**没有 `Eq`** —— 浮点常量只能 `PartialEq`（`NaN != NaN`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Const {
    /// 整数。
    Int(i128),
    /// 布尔。
    Bool(bool),
    /// 浮点（`f32` 字面量）。
    ///
    /// 单独一个变体是必须的：以前浮点字面量被 `as i128` **静默截断**
    /// （`1.5` 变成 `1.0f`，两个后端都受影响）。裸机上要用浮点就得有软浮点运行时，
    /// 所以自研后端遇到它会**明确拒绝**，而 C 后端照常。
    Float(f64),
}

impl Const {
    /// C 字面量。
    pub fn c_lit(self, ty: Ty) -> String {
        match self {
            Const::Bool(b) => if b { "true" } else { "false" }.to_string(),
            // 必须带小数点：`0f` 在 C 里是非法记号（八进制常量里出现 f）
            Const::Float(v) => {
                let t = format!("{v}");
                if t.contains('.') || t.contains('e') || t.contains('E') {
                    format!("{t}f")
                } else {
                    format!("{t}.0f")
                }
            }
            Const::Int(v) => match ty {
                Ty::I32 | Ty::I64 => format!("{v}"),
                _ => format!("({}){v}u", ty.c_name()),
            },
        }
    }
}

/// 规范类型 → IR 类型（`ctx` 返回 `None`，表示"由上下文决定"）。
impl Ty {
    /// 由规范类型映射；`Ctx` 返回 `None`。
    pub fn from_std(t: zl_spec::StdTy) -> Option<Ty> {
        Some(match t {
            zl_spec::StdTy::Void => Ty::Void,
            zl_spec::StdTy::Bool => Ty::Bool,
            zl_spec::StdTy::U8 => Ty::U8,
            zl_spec::StdTy::U16 => Ty::U16,
            zl_spec::StdTy::U32 => Ty::U32,
            zl_spec::StdTy::U64 => Ty::U64,
            zl_spec::StdTy::I8 => Ty::I8,
            zl_spec::StdTy::I16 => Ty::I16,
            zl_spec::StdTy::I32 => Ty::I32,
            zl_spec::StdTy::I64 => Ty::I64,
            zl_spec::StdTy::F32 => Ty::F32,
            zl_spec::StdTy::Duration => return None,
            zl_spec::StdTy::Str => Ty::Str,
            // `u8[]` 是**长度未知**的切片：MIR 不登记（调用点按视图处理）
            zl_spec::StdTy::U8Slice => return None,
            // 内建记录的字段/数组由 HIR 的 `Type::Record` 走 `map_ty_mut` 登记
            // （`StdTy` 只用于**外设方法签名**，记录载荷在 HIR 已展开成记录类型）。
            zl_spec::StdTy::Array(_, _) | zl_spec::StdTy::Record(_) => return None,
            zl_spec::StdTy::Ctx => return None,
        })
    }
}

/// 联合的一个变体。
#[derive(Debug, Clone, PartialEq)]
pub struct VariantDef {
    /// 变体名。
    pub name: String,
    /// 载荷类型（无载荷为 `None`）。
    pub payload: Option<Ty>,
}

/// 联合类型定义（名义）。
#[derive(Debug, Clone, PartialEq)]
pub struct UnionDef {
    /// 类型名。
    pub name: String,
    /// 变体（声明序即判别值）。
    pub variants: Vec<VariantDef>,
}

/// 定长数组定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArrayDef {
    /// 元素类型。
    pub elem: Ty,
    /// 长度（≥ 1）。
    pub len: u32,
}

/// 状态字段的初值。
#[derive(Debug, Clone, PartialEq)]
pub enum Init {
    /// 标量初值。
    Scalar(Const),
    /// 变体初值（下标进所属联合的 `variants`）。
    Variant(u16),
    /// 记录初值（按声明序）。
    RecordLit(Vec<Init>),
    /// 数组初值（按元素序；长度由类型给出）。
    ArrayLit(Vec<Init>),
}

impl Init {
    /// 标量初值 → [`Const`]；非标量返回 `None`。
    ///
    /// 存在的理由：常量表现在既能放标量也能放数组，而"把常量引用当标量值用"的老路径
    /// （初值里 `DEFAULT` 这种）必须**只**在真是标量时命中 —— 否则数组常量会被
    /// 静默当成一个整数塞进标量初值。
    pub fn scalar(&self) -> Option<Const> {
        match self {
            Init::Scalar(c) => Some(*c),
            _ => None,
        }
    }

    /// 数组初值 → 元素列表；非数组返回 `None`。
    pub fn elems(&self) -> Option<&[Init]> {
        match self {
            Init::ArrayLit(xs) => Some(xs),
            _ => None,
        }
    }
}

/// 表达式。
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// 常量。
    Const(Const, Ty),
    /// 状态字段读取。
    StateField(String, Ty),
    /// 局部变量/形参读取。
    Local(String, Ty),
    /// 命名常量读取。
    ConstRef(String, Ty),
    /// 二元运算。
    Bin(BinOp, Box<Expr>, Box<Expr>, Ty),
    /// 一元运算。
    Un(UnOp, Box<Expr>, Ty),
    /// `as` 转换（**无运行期检查**的那些）：等宽位重解释、窄→宽扩展、恒等。
    ///
    /// 这些组合按定义不会越界，所以**不插检查代码**（既有产物逐字节不变）。
    Cast(Box<Expr>, Ty),
    /// `as` **宽→窄**转换（`spec/type-system.md §3`：「运行期检查：越界 → trap」）。
    ///
    /// 只在**可能越界**的组合上生成：整数且 `dst.bits() < src.bits()`。
    /// 语义按规范：先按数值判断源值是否落在目标类型范围内 ——
    /// 不在范围 ⇒ 运行期 trap（`E4001`，各后端用已有停机机制）；
    /// 在范围 ⇒ 与普通 [`Self::Cast`] 一样的截断/重解释结果。
    ///
    /// 为什么单独一个变体而不是给 `Cast` 加标志：①合法/等宽/扩展路径的代码生成
    /// **一个字节都不该变**（`Cast` 保持原样）；②各后端能一眼看到"这里要插检查"，
    /// 不会漏掉某个 arm（漏了编译不过，而不是静默不检查）。
    ///
    /// 常量可求值的情形在 HIR 就报 `E4001`（编译期），不会走到这里；这里兜**运行期**值。
    CastChecked(Box<Expr>, Ty),
    /// 调用用户函数。
    Call(String, Vec<Expr>, Ty),
    /// 内建函数内联到运行时辅助：`name(args)` 原样发射（如 `zl_clamp_u16`）。
    Intrinsic(String, Vec<Expr>, Ty),
    /// 记录字段访问：`base.field`。
    Field(Box<Expr>, String, Ty),
    /// 记录构造：`Point(x = 1, y = 2)`；值按**声明序**给出。
    RecordLit(Ty, Vec<Expr>),
    /// 外设句柄的**值**（C 侧 `ZL_PERIPH_<名>`）。
    ///
    /// 只在"期望类型是句柄"的地方产生 —— 于是"外设名当值用"那条边界没被放开。
    Handle(String),
    /// 调用外设方法。
    Periph {
        /// 句柄名：全局外设名，或**句柄形参**的名字。
        handle: String,
        /// 句柄的**种类路径**（`Gpio.Output`）。句柄形参必须带上它 ——
        /// 方法签名与 C 模板都按种类查，而形参名本身说明不了种类。
        kind: Option<String>,
        /// **替身族覆盖**：该句柄此刻被 `bind` 成了替身（如 `FakeGpio`）时记在这里。
        ///
        /// 只影响"方法签名按哪个族查"；句柄在 C 里仍然是全局外设枚举
        /// （形参与全局的区别由 `kind` 决定，两件事不混在一个字段里）。
        fake: Option<String>,
        /// 方法名。
        method: String,
        /// 实参。
        args: Vec<Expr>,
        /// 返回类型。
        ret: Ty,
    },
    /// `if` 表达式。
    If(Box<Expr>, Vec<Stmt>, Vec<Stmt>, Ty),
    /// 下标访问：`a[i]`（数组）。
    Index {
        /// 数组表达式。
        base: Box<Expr>,
        /// 下标表达式。
        index: Box<Expr>,
        /// 数组类型（`Ty::Array`）。
        ty: Ty,
        /// 元素类型。
        elem: Ty,
    },
    /// 数组字面量：`[1, 2, 3]`。
    ArrayLit {
        /// 元素。
        elems: Vec<Expr>,
        /// 数组类型。
        ty: Ty,
    },
    /// 变体构造：`Red` 或 `Lux(v)`。
    Variant {
        /// 所属联合的类型（`Ty::Union`）。
        ty: Ty,
        /// 变体下标。
        variant: u16,
        /// 载荷表达式。
        arg: Option<Box<Expr>>,
    },
    /// `match` 表达式（需要值时）。
    Match {
        /// 判别式。
        scrutinee: Box<Expr>,
        /// 分支。
        arms: Vec<Arm>,
        /// 结果类型。
        ty: Ty,
    },
    /// 编译期字符串常量：索引到 [`Program::strings`]（生成 C 里是 `.rodata` 的静态数组）。
    ///
    /// 值类型是 [`Ty::Str`]（视图）；长度是静态已知的，但统一用视图的 `n` 字段，
    /// 这样"字面量/常量/`++`"与 `Buf.as_str()` 走**同一条**代码生成路径。
    StrLit(u32),
    /// 运行期只读视图：`{ ptr, len }`（`Buf.as_str()` / `Buf.bytes()`）。
    StrView {
        /// 数据指针表达式。
        ptr: Box<Expr>,
        /// 长度表达式（字节）。
        len: Box<Expr>,
    },
    /// 固定缓冲方法调用（`b.write_str(s)` / `b.len()` / `b.as_str()` …）。
    ///
    /// 单独一个变体而不是 `Intrinsic`：方法要拿到缓冲的**地址**（`&zl_state.b`），
    /// `Intrinsic` 的实参都是值，塞不进去。
    BufCall {
        /// 缓冲的 lvalue 表达式（`state.b` / 局部 `b`）。
        base: Box<Expr>,
        /// 方法名（`write_str` / `write_u8` / `write_u32` / `write_i32` / `write_hex`
        /// / `len` / `as_str` / `bytes` / `clear`）。
        method: String,
        /// 实参。
        args: Vec<Expr>,
        /// 返回类型（`bool` / `u16` / `Ty::Str` / `()`）。
        ret: Ty,
    },
    /// `str` 作为**只读字节视图**传给 `u8[N]` 形参：C 侧取 `.p` 并转成 `u8 *`。
    StrAsArray(Box<Expr>),
}

/// 一个 `match` 分支。
#[derive(Debug, Clone, PartialEq)]
pub struct Arm {
    /// 变体下标。
    pub variant: u16,
    /// 载荷绑定（名字, 类型）。
    pub binding: Option<(String, Ty)>,
    /// 分支体（末尾为 `Return` 或表达式）。
    pub body: Vec<Stmt>,
}

impl Expr {
    /// 简短描述（诊断/断言消息用）。
    pub fn name_hint(&self) -> String {
        match self {
            Expr::StateField(n, _) => format!("state.{n}"),
            Expr::Local(n, _) => n.clone(),
            Expr::ConstRef(n, _) => n.clone(),
            Expr::Const(c, _) => format!("{c:?}"),
            Expr::Bin(op, _, _, _) => format!("{op:?}"),
            Expr::Un(op, _, _) => format!("{op:?}"),
            Expr::Cast(_, t) | Expr::CastChecked(_, t) => format!("as {}", t.c_name()),
            Expr::Call(n, _, _) | Expr::Intrinsic(n, _, _) => format!("{n}()"),
            Expr::Field(b, f, _) => format!("{b:?}.{f}"),
            Expr::RecordLit(t, _) => format!("{t:?}{{…}}"),
            Expr::Handle(n) => format!("handle:{n}"),
            Expr::Periph { handle, method, .. } => format!("{handle}.{method}()"),
            Expr::If(..) => "if".to_string(),
            Expr::Variant { variant, .. } => format!("变体 #{variant}"),
            Expr::Match { .. } => "match".to_string(),
            Expr::Index { .. } => "下标".to_string(),
            Expr::ArrayLit { .. } => "数组字面量".to_string(),
            Expr::StrLit(_) => "字符串常量".to_string(),
            Expr::StrView { .. } => "字符串视图".to_string(),
            Expr::BufCall { method, .. } => format!("Buf.{method}()"),
            Expr::StrAsArray(_) => "str 字节视图".to_string(),
        }
    }

    /// 结果类型。
    pub fn ty(&self) -> Ty {
        match self {
            Expr::Const(_, t)
            | Expr::StateField(_, t)
            | Expr::Local(_, t)
            | Expr::ConstRef(_, t)
            | Expr::Bin(_, _, _, t)
            | Expr::Un(_, _, t)
            | Expr::Cast(_, t)
            | Expr::CastChecked(_, t)
            | Expr::Call(_, _, t)
            | Expr::Intrinsic(_, _, t)
            | Expr::Field(_, _, t)
            | Expr::RecordLit(t, _)
            | Expr::If(_, _, _, t)
            | Expr::Match { ty: t, .. } => *t,
            Expr::Variant { ty, .. } => *ty,
            Expr::Index { elem, .. } => *elem,
            Expr::ArrayLit { ty, .. } => *ty,
            Expr::Handle(_) => Ty::Handle,
            Expr::Periph { ret, .. } => *ret,
            Expr::StrLit(_) | Expr::StrView { .. } => Ty::Str,
            Expr::BufCall { ret, .. } => *ret,
            // 视图本身仍是 `str`（C 侧取 `.p`；类型只用于"这是不是一个 str 值"的判断）
            Expr::StrAsArray(_) => Ty::Str,
        }
        // 变体构造/`match` 的类型已由各自的字段给出
    }
}

/// 赋值目标。
#[derive(Debug, Clone, PartialEq)]
pub enum Target {
    /// `state.x = …`
    StateField(String),
    /// `state.p.x = …`（state 字段的字段路径）
    StatePath {
        /// state 字段名。
        field: String,
        /// 字段路径（至少一段）。
        path: Vec<String>,
    },
    /// `p.x = …`（局部/形参的字段路径）
    LocalPath {
        /// 局部变量名。
        name: String,
        /// 字段路径（至少一段）。
        path: Vec<String>,
    },
    /// 局部变量
    Local(String),
    /// 数组元素：`state.buf[i] = …` 或 `local[i] = …`
    Index {
        /// 数组所在位置：`state` 字段或局部变量。
        name: String,
        /// 是否是 `state` 字段。
        is_state: bool,
        /// 下标。
        index: Box<Expr>,
        /// 数组长度（运行期越界检查用）。
        len: u32,
        /// 元素类型。
        elem: Ty,
    },
    /// `Buf` 数据区的元素：`state.buf[i] = …` / `b[i] = …`。
    ///
    /// 与数组的 `Index` 分开：`Buf` 的 C 表示是 `{ u8 d[N]; u16 n; }`，写的是 `d[i]`；
    /// 越界边界是**容量**（不是已写入长度）。
    BufIndex {
        /// `Buf` 所在位置：`state` 字段或局部变量。
        name: String,
        /// 是否是 `state` 字段。
        is_state: bool,
        /// 下标。
        index: Box<Expr>,
        /// 容量（运行期越界检查用）。
        cap: u32,
    },
    /// 数组元素的**字段**：`state.ps[i].x = …`
    ///
    /// 单独一种目标，是因为它的寻址是"先算元素地址、再加字段偏移"——
    /// 早先它会被当成普通字段路径 `state.ps.x`（**下标被静默丢掉**）。
    IndexPath {
        /// 数组所在的 state 字段名。
        field: String,
        /// 下标。
        index: Box<Expr>,
        /// 数组长度（运行期越界检查用）。
        len: u32,
        /// 字段路径（至少一段），从**元素类型**出发。
        path: Vec<String>,
    },
}

/// 测试替身（`bind` 的右值，见 `spec/stdlib.md` §1.1）。
///
/// 只列**已实现**的替身；其余替身由降级阶段点名报 `E8002`（不静默、不假装支持）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fake {
    /// 记录写入与切换次数的 GPIO（宿主档：宿主运行时本来就在计数）。
    Gpio,
    /// 按序列给出读数的 ADC。
    Analog,
    /// 记录收发计数的串口。
    Uart,
    /// **假 I²C 总线**：逐字节记录事务、按脚本应答、可把某个地址标成 NAK。
    I2c,
    /// **假 SPI 主机**：逐字节记录 MOSI、按脚本回放 MISO。
    Spi,
    /// **假 CAN 总线**（task-78，方案 B 标量 API）：记录发送帧、按脚本回放接收帧、
    /// 可注入总线错误。宿主档专用（真机档 `Can` 声明级 `E8002`）。
    Can,
}

impl Fake {
    /// 源码里的名字。
    pub fn name(self) -> &'static str {
        match self {
            Fake::Gpio => "FakeGpio",
            Fake::Analog => "FakeAnalog",
            Fake::Uart => "FakeUart",
            Fake::I2c => "FakeI2c",
            Fake::Spi => "FakeSpi",
            Fake::Can => "FakeCan",
        }
    }

    /// 按名字找；**未实现或不存在**的都返回 `None`，由调用方给出各自的报错。
    pub fn parse(name: &str) -> Option<Fake> {
        Some(match name {
            "FakeGpio" => Fake::Gpio,
            "FakeAnalog" => Fake::Analog,
            "FakeUart" => Fake::Uart,
            "FakeI2c" => Fake::I2c,
            "FakeSpi" => Fake::Spi,
            "FakeCan" => Fake::Can,
            _ => return None,
        })
    }

    /// 这个替身的注入数组是**按字节回放的脚本**吗（`rx = [...]` / `miso = [...]`）？
    ///
    /// 串口、I²C、SPI 都是：每个元素必须落在 `0..=255`（越界不许静默截断）。
    /// `FakeGpio` 没有注入；`FakeAnalog` 的注入是**读数**（`u16`），没有这一层。
    pub fn injects_bytes(self) -> bool {
        matches!(self, Fake::Uart | Fake::I2c | Fake::Spi | Fake::Can)
    }

    /// 这个替身带「脚本化注入数组」吗（位置不限，按名字给文档）。
    pub fn takes_script(self) -> bool {
        matches!(self, Fake::Analog) || self.injects_bytes()
    }
}

/// 调试打印的一个实参（`dbg.println` / `dbg.print_hex`，见 spec/stdlib.md §2.5）。
///
/// 单独一个类型而不是 `Expr`：**字符串字面量在 MIR 里没有值形态**（`Expr::Const` 只有
/// 整数/浮点/布尔），而调试打印要拿到字面量的**内容**（标签）。把"标签文本"和
/// "按宽度转十进制的数值"分开，代码生成就不必去猜一个字符串表达式是什么意思。
#[derive(Debug, Clone, PartialEq)]
pub enum DbgArg {
    /// 字符串字面量（去掉引号、按 `spec/syntax.md` 的转义表**解码后的字节**）。
    ///
    /// 为什么是 `Vec<u8>` 而不是 `String`：`\xFF` 这类转义解出来**不是合法 UTF-8**，
    /// 而调试打印承诺"逐字节"（`"\n"` 就是一个 0x0A 字节）。C 侧再用不含 `\x` 的
    /// 八进制字面量重新编码（C 的 `\x` 是贪婪的，会并掉后面的十六进制字符）。
    Label(Vec<u8>),
    /// 可打印的值：按 `ty` 的宽度转十进制（`bool` → `true`/`false`）。
    Value(Expr, Ty),
}

/// 一条调试打印语句（`dbg.println(...)` / `dbg.print_hex(...)`）。
///
/// 为什么不是普通的 `Expr::Periph`：调试打印要**多参数拼接**，而方法调用的 C 模板
/// 只有 `{0}`/`{1}` 两个占位符（定参）；更关键的是 release 档要能**整段剔除**
/// （零体积零开销），剔除点放在降级阶段最省事也最不容易漏。
#[derive(Debug, Clone, PartialEq)]
pub struct DbgStmt {
    /// 绑定的串口句柄（**全局外设名**，C 侧是 `ZL_PERIPH_*` 枚举常量）。
    pub handle: String,
    /// 形态：`any`（十进制/标签混排）或 `hex`（成对：标签 + 值）。
    pub flavor: String,
    /// 实参。
    pub args: Vec<DbgArg>,
}

/// 语句。
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    /// `bind <外设> = Fake…(…)`：把外设绑定换成测试替身（只在 `test` 块里）。
    Bind {
        /// 外设句柄名（源码里的裸名字）。
        name: String,
        /// 替身种类。
        fake: Fake,
        /// 注入数据：`FakeAnalog` 的读数序列（`series = [...]`）、
        /// `FakeUart` 的脚本化接收字节（`rx = [...]`）；`FakeGpio` 为空。
        series: Vec<i32>,
        /// `FakeUart(stall_tx = true)`：这个假串口的**发送路径不交付字节**
        /// （模拟"没有任何接收方"）⇒ 调试打印走完**有界重试**后丢整行 + 计数
        /// （`dbg.dropped()` 递增），**绝不阻塞主循环**。其余替身忽略它。
        stall_tx: bool,
    },
    /// `let x: T = …`
    Let {
        /// 名字。
        name: String,
        /// 类型。
        ty: Ty,
        /// 初值。
        value: Expr,
    },
    /// 赋值。
    Assign {
        /// 目标。
        target: Target,
        /// 值。
        value: Expr,
    },
    /// 表达式语句。
    Expr(Expr),
    /// `if` 语句。
    If {
        /// 条件。
        cond: Expr,
        /// 真分支。
        then: Vec<Stmt>,
        /// 假分支。
        els: Vec<Stmt>,
    },
    /// `while`
    While {
        /// 条件。
        cond: Expr,
        /// 循环体。
        body: Vec<Stmt>,
    },
    /// `for <名> in <起点>..<终点> { … }`（整数半开区间）。
    ///
    /// **不脱糖成 `while`**：`continue` 必须跳到递增步而不是跳过它，
    /// 而 `while` 没有"递增"这个概念 —— 交给后端各自实现（C 用 `for`，自研后端显式标签）。
    ForRange {
        /// 循环变量。
        name: String,
        /// 起点。
        lo: Expr,
        /// 终点（不含）。
        hi: Expr,
        /// 循环体。
        body: Vec<Stmt>,
    },
    /// `break`（跳出最近一层循环）。
    Break,
    /// `continue`（跳到下一次迭代）。
    Continue,
    /// `loop`
    Loop {
        /// 循环体。
        body: Vec<Stmt>,
    },
    /// `match` 语句（语句位置）。
    Match {
        /// 判别式。
        scrutinee: Expr,
        /// 分支。
        arms: Vec<Arm>,
    },
    /// `critical { … }`
    Critical(Vec<Stmt>),
    /// `assert cond`
    Assert(Expr),
    /// 调试打印（`dbg.println` / `dbg.print_hex`）—— **debug 档才有**；
    /// release 档在降级阶段整段剔除（见 `DbgStmt`）。
    Dbg(DbgStmt),
    /// `panic "msg"`
    Panic(String),
    /// `return`（用于函数体末尾的值）
    Return(Option<Expr>),
}

/// 函数。
#[derive(Debug, Clone, PartialEq)]
pub struct Fn {
    /// 名字（源码名）。
    pub name: String,
    /// C 符号前缀（所属模块；根模块为空）。
    pub prefix: String,
    /// 形参。
    pub params: Vec<(String, Ty)>,
    /// 返回类型。
    pub ret: Ty,
    /// 函数体。
    pub body: Vec<Stmt>,
}

/// 周期任务。
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    /// 生成名（如 `zl_task_100ms_0`）。
    pub name: String,
    /// 周期（`every`）或延时（`after`），单位毫秒。
    pub period_ms: u64,
    /// 是否是一次性任务（`after`）。
    pub oneshot: bool,
    /// 任务体。
    pub body: Vec<Stmt>,
}

/// 外设声明。
#[derive(Debug, Clone, PartialEq)]
pub struct Periph {
    /// 名字（源码名）。
    pub name: String,
    /// C 符号前缀（所属模块；根模块为空）。
    pub prefix: String,
    /// 种类路径（如 `Gpio.Output`）；方法签名按它查 `spec/stdlib.json`。
    pub kind: String,
    /// 绑定的物理引脚（端口, 位）；来自引脚绑定解析（`on board.led1` → `chip.pc13`）。
    pub pin: Option<(u8, u8)>,
    /// 低电平有效（`Gpio.Output(active_low = true)`）：写寄存器时按逻辑值取反。
    pub active_low: bool,
    /// 开漏输出（`Gpio.Output(open_drain = true)` / `Gpio.OpenDrain`）：cgen 发
    /// `zl_pin_od[]` 并在启动时调 `zl_gpio_init_pin_od`（推挽仍是 `zl_gpio_init_pin`）。
    /// **不再**出现"接受配置、芯片驱动仍推挽"的静默退化（docs/15 S36）。
    pub open_drain: bool,
    /// PWM 频率（`Pwm(hz = 1_000)`）；非 PWM 外设为 `None`。
    pub hz: Option<u32>,
    /// 串口波特率（`Uart(baud = 115_200)`）；非串口外设为 `None`。
    pub baud: Option<u32>,
    /// I²C 总线速率（Hz），来自符号配置 `speed = Standard | Fast`（`spec/stdlib.json`
    /// 的两个取值：Standard = 100 kHz、Fast = 400 kHz）—— **没有**匿名数字可写，
    /// 所以降级时就把符号翻成 Hz，供代码生成初始化总线（`zl_i2c_init_pin`）。
    /// 非 I²C 外设为 `None`。
    pub i2c_hz: Option<u32>,
    /// SPI 模式 0..3（`Spi(mode = 0)`，CPOL/CPHA 组合）；非 SPI 外设为 `None`。
    pub spi_mode: Option<u32>,
    /// **ADC 分辨率（位）**：`AnalogIn`/`Adc` 族的 `resolution_bits: u32` 配置
    /// （`spec/stdlib.json` 的 `AnalogIn.config`）。
    ///
    /// 为什么进 MIR：以前这条配置**只到 HIR 就被丢掉**——后端读不到 `Periph` 的
    /// `resolution_bits`，于是"写了配置却被静默忽略"（整条链路里没有任何 ERROR/WARN）。
    /// 现在原样带下去，由各后端**按自己芯片的硬件事实**判定支持范围并 `E8002` 点名
    /// （Xtensa/S3：9..=12；AVR/ATmega328P：只 10），**不许静默忽略**。
    ///
    /// `None` = 源码没写这个配置（按硬件满分辨率/后端默认，不是"0 位"）。
    pub resolution_bits: Option<u32>,
    /// **ADC 连续转换**：`AnalogIn`/`Adc` 族的 `continuous: bool` 配置
    /// （`spec/stdlib.json` 里默认 `false`）。
    ///
    /// 为什么是 `Option<bool>` 而不是 `bool`：`None`（没写）与 `Some(false)`（显式写 false）
    /// 在**语义上等价于单次**，但保留区别才能让诊断说清"是你显式要求的连续转换"。
    /// `Some(true)` 在后端一律 `E8002` 点名（连续转换要定时器/DMA/仲裁器，未取证；
    /// **不许假实现**）。
    pub continuous: Option<bool>,
    /// **PWM 输出反相**：`Pwm(invert = true)`（`spec/stdlib.json` 的 `Pwm.config`，
    /// 默认 `false`）。
    ///
    /// 为什么进 MIR：以前这条配置**只到 HIR 就被丢掉**（MIR 的 `Periph` 没有字段）——
    /// 用户写了 `invert = true` 却**静默按正常极性输出**，后端连点名都做不到。
    /// 现在原样带下去，由各后端按自己芯片的事实实现或点名（Xtensa/S3 用 LEDC 通道的
    /// 空闲电平位实现，见 `crates/zl-cgen-xtensa/src/mir_lower.rs` 的 `PwmFacts`）。
    ///
    /// `None` = 源码没写（等价于 `false`：正常极性），保留区别只为让诊断能说清
    /// "是你显式写的要求"。
    pub invert: Option<bool>,
    /// **PWM 互补输出**：`Pwm(complementary = true)`（默认 `false`）。
    ///
    /// 为什么是 `Option<bool>`：与 [`Self::continuous`] 同一口径 —— `None`（没写）与
    /// `Some(false)`（显式写 false）语义等价，但保留区别才能让诊断说清"是显式要求"。
    /// `Some(true)` 需要**两路互补输出 + 死区**；各后端若没有硬件支持就 `E8002` 点名
    /// （Xtensa/S3 的 LEDC **没有硬件死区**，要第二通道+相位，未取证）。
    pub complementary: Option<bool>,
    /// **PWM 死区时间（纳秒）**：`Pwm(dead_time_ns = 500)`（`spec/stdlib.json` 的
    /// `Pwm.config`，没有默认值）。
    ///
    /// 只有互补输出才用得上；但本字段**独立保存**：写了死区却没写 `complementary`
    /// 也要能被后端点名（"死区没有互补输出没有意义"），不许静默丢弃。
    pub dead_time_ns: Option<u32>,
    /// **调试目标**：`Dbg` 外设绑定的串口。存的是**全局外设名**（C 侧符号名，
    /// 已带模块前缀）；其它种类为 `None`。
    pub debug_target: Option<String>,
}

/// 中断服务程序。
#[derive(Debug, Clone, PartialEq)]
pub struct Irq {
    /// 中断名（如 `EXTI0`），生成句柄时用。
    pub name: String,
    /// 优先级（0 最高）。
    pub priority: u8,
    /// 中断体。
    pub body: Vec<Stmt>,
}

/// `on <外设>.<事件>` 处理器（在 main 上下文轮询触发）。
#[derive(Debug, Clone, PartialEq)]
pub struct EventHandler {
    /// 外设名。
    pub handle: String,
    /// 事件名（闭集见 spec/stdlib.md §4）。
    pub event: String,
    /// 处理体。
    pub body: Vec<Stmt>,
}

/// `on stall(state.f, 时长)` 处理器。
#[derive(Debug, Clone, PartialEq)]
pub struct StallHandler {
    /// 被监视的状态字段。
    pub field: String,
    /// 字段类型（用于影子变量）。
    pub ty: Ty,
    /// 超时（毫秒）。
    pub timeout_ms: u64,
    /// 触发体。
    pub body: Vec<Stmt>,
}

/// 状态字段。
#[derive(Debug, Clone, PartialEq)]
pub struct StateField {
    /// 名字。
    pub name: String,
    /// 类型。
    pub ty: Ty,
    /// 初始值。
    pub init: Init,
}

/// 记录（struct）定义。
#[derive(Debug, Clone, PartialEq)]
pub struct RecordDef {
    /// 名字（已带模块前缀）。
    pub name: String,
    /// 字段（声明序；与 C 结构体字段一一对应）。
    pub fields: Vec<(String, Ty)>,
}

/// 命名常量。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstDef {
    /// 名字（源码名）。
    pub name: String,
    /// C 符号前缀（所属模块；根模块为空）。
    pub prefix: String,
    /// 类型。
    pub ty: Ty,
    /// 值。
    ///
    /// **是 [`Init`] 而不是 [`Const`]**：`pub const FONT: u8[475] = [ … ]` 这类
    /// **定长数组常量**没有标量常量可放（`Const` 只有整数/布尔/浮点）—— 硬塞就只能是
    /// "首个元素"或"截断"，两种都是静默错。标量常量仍然是 `Init::Scalar`，
    /// 代码生成对它的形态与以前逐字一致（`#define`）。
    pub value: Init,
}

/// 一个 `test "名称" { … }` 块：降级成一个无参函数，供测试运行器依次调用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Test {
    /// 显示名（源码里 `test "名称"` 的名字）。
    pub name: String,
    /// 降级出来的函数名（MIR 里的名字，含模块前缀）。
    pub func: String,
}

/// **`PwmPair` 的 PCM carrier 配置**（`spec/stdlib.json` 的 `PwmPair.config` 三条
/// `carrier_*`；TRM §36.3.3.3 p.1356-1358）。
///
/// 三个都是 `Option`：**写了 `carrier_hz` 才启用 carrier**，另外两条必须同时写
/// （后端声明级检查；`None` = 源码没写）。这里只做"原样搬运"，不做支持性判断。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PwmPairCarrier {
    /// 载波时钟频率（Hz）→ `MCPWM_CARRIERx_PRESCALE`（4 位，载波时钟 = PWM_clk/(n+1)）。
    pub carrier_hz: Option<u32>,
    /// 载波占空比 = `carrier_duty`/8（3 位 `DUTY` 字段，1..=7）。
    pub carrier_duty: Option<u32>,
    /// 载波首个脉冲宽度，单位 = 载波周期数（5 位 `OSHTWTH` 字段，0..=31）。
    pub carrier_first_pulse: Option<u32>,
}

/// **`PwmPair` 的真实故障源配置**（`spec/stdlib.json` 的 `PwmPair.config` 三条
/// `fault_*`；TRM `MCPWM_FAULT_DETECT` p.1400 + GPIO 矩阵输入 p.507）。
///
/// 三个都是 `Option`：写了 `fault_gpio` 才启用真实故障源（`fault_polarity` 必须同时写，
/// `fault_mode` 不写默认 one-shot）；这里只做"原样搬运"，支持性判断在 Xtensa 后端。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PwmPairFault {
    /// 故障输入 GPIO 号（后端算 GPIO 矩阵路由与 IO_MUX 输入使能）。
    pub fault_gpio: Option<u32>,
    /// 触发极性：0 = level low（低有效）、1 = level high（高有效）。
    pub fault_polarity: Option<u32>,
    /// 响应模式：0 = one-shot（OST）/ 1 = cycle-by-cycle（CBC）。
    pub fault_mode: Option<u32>,
    /// CBC 恢复/刷新点（只在 `fault_mode = 1` 时生效）：0 = TEZ、1 = TEP、2 = 两者。
    pub fault_cbc_pulse: Option<u32>,
}

/// **`PwmPair` 的 timer 同步/相位配置**（`spec/stdlib.json` 的 `sync_group`/`phase_ticks`；
/// TRM §36.3.2.4 p.1338 ＋ `MCPWM_TIMERx_SYNC` p.1366）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PwmPairSync {
    /// 同步组号（0/未写 = 不参与同步）；同组的对强制共用同一 timer，第一对是 master。
    pub sync_group: Option<u32>,
    /// 相位偏移（PT_clk tick）；只在同组非 master 的对上生效。
    pub phase_ticks: Option<u32>,
}

/// **`PwmCapture`（MCPWM 硬件捕获）的配置**（`spec/stdlib.json` 的 `edge`/`prescale`/`timer`；
/// TRM §36.3.4 p.1360 ＋ `CAP_CHx_CFG` p.1402 ＋ `CAP_TIMER_CFG` p.1401）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PwmCaptureCfg {
    /// 捕获边沿：1 = rising、2 = falling、3 = both（映射 `CAPx_MODE` bits2:1，p.1402）。
    pub edge: Option<u32>,
    /// 输入预分频（1..=256；寄存器字段 = prescale−1，p.1402）。
    pub prescale: Option<u32>,
    /// 可选：捕获定时器同步的 PWM timer（0/1/2 ⇒ `CAP_SYNCI_SEL` = timer+1，p.1401）。
    pub timer: Option<u32>,
    /// 捕获定时器在同步事件上装载的相位值（`CAP_TIMER_PHASE`，p.1401；需 `timer`）。
    pub timer_phase: Option<u32>,
    /// 捕获输入反相（`CAPx_IN_INVERT` bit11，p.1402-1403）；三态：没写=None。
    pub invert: Option<bool>,
}

/// 一个可编译的模块。/// 一个可编译的模块。/// 一个可编译的模块。/// 一个可编译的模块。/// 一个可编译的模块。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Program {
    /// 记录（struct）定义。
    pub records: Vec<RecordDef>,
    /// 联合类型定义（生成 C 的 typedef 与变体宏）。
    pub unions: Vec<UnionDef>,
    /// 定长数组定义。
    pub arrays: Vec<ArrayDef>,
    /// 函数名 → 每个**显式形参**是否 `inout`（可写引用；长度与 `Fn.params` 对齐）。
    ///
    /// 为什么放 `Program` 而不是 `Fn` 新字段：`Fn` 的 struct literal 遍布后端测试，
    /// 加字段会破坏它们；而 `Program` 的手搭全部走 `..Program::default()`。
    /// 前端（HIR/MIR）早已支持 `inout` 数组参数（HIR 别名检查 + MIR 写保护豁免），
    /// 但 C/8051 等后端天然按数组指针写回、**AVR 后端需要这个标志才能"直传调用方地址"**
    /// 而不是按值拷贝（task-192）。
    pub inout_params: std::collections::BTreeMap<String, Vec<bool>>,
    /// 编译期字符串常量（去重后的字节序列）。
    ///
    /// 生成 C 里是一组 `static const u8 zl_str_N[] = { … };`（`.rodata`，不占 RAM）。
    pub strings: Vec<Vec<u8>>,
    /// `const <名字>: str = …`：限定名 → 字节（跨模块折叠用）。
    pub str_consts: Vec<(String, Vec<u8>)>,
    /// 常量。
    pub consts: Vec<ConstDef>,
    /// 状态字段（按声明序）。
    pub state: Vec<StateField>,
    /// `state S = { … }` 里的类型名（`S`）。
    ///
    /// 为什么要留着：用户很容易写 `S.n`（拿类型名当命名空间）——
    /// 有了它，报错才能点名真因，而不是含糊地说「跨模块引用」。
    pub state_type_name: Option<String>,
    /// 函数。
    pub fns: Vec<Fn>,
    /// 测试块（按源码顺序）—— `zl test` 依次调用它们。
    pub tests: Vec<Test>,
    /// 周期任务。
    pub tasks: Vec<Task>,
    /// **`every` 任务的静态中断优先级**（task-219a）：任务名 → 0..=3（0 最低/3 最高）。
    ///
    /// 为什么放 `Program` 而不是给 [`Task`] 加字段：`Task` 的 struct literal 遍布各后端
    /// 测试（AVR/8051 都手搭），加字段会破坏它们；`Program` 的手搭全部走
    /// `..Program::default()`（与本文件里 `inout_params`/`periph_pin_b` 同一条理由）。
    /// 只有 8051 后端消费（`IP/IPH.B1 = PT0/PT0H`，§12.4 印刷 p.375）；其它后端遇到
    /// 非空映射一律 `E8002` 点名，**不许静默丢弃**。缺省空 = 源码没写 `priority`。
    pub task_irq_priority: std::collections::BTreeMap<String, u8>,
    /// 外设。
    pub periphs: Vec<Periph>,
    /// **双引脚外设**（今天只有 `PwmPair`）的**第二根脚**：全局外设名（带模块前缀）→
    /// （端口索引, 位号）。第一根脚仍走 [`Periph::pin`]。
    ///
    /// 为什么放在 `Program` 而不是 `Periph`：`Periph` 是别处（AVR/8051 后端的测试）手搭
    /// 的 struct literal 热点，加字段会让那些 crate 编译失败；`Program` 的手搭全部用
    /// `..Program::default()`，加字段零破坏。第二根脚只有 Xtensa 的 MCPWM 后端消费。
    ///
    /// 端口索引用与 [`Periph::pin`] 同一张表（`A`=0、`B`=1 …；见 zl-mir 的
    /// `port_index_of` 与其测试锚点）。
    pub periph_pin_b: std::collections::BTreeMap<String, (u8, u8)>,
    /// **`PwmPair` 的 PCM carrier 配置**（task-72）：全局外设名 → 三个载波参数
    /// （TRM §36.3.3.3 p.1356-1358 与 `MCPWM_CARRIERx_CFG` p.1380）。
    ///
    /// 为什么放 `Program` 而不是给 `Periph` 加字段：与 [`Self::periph_pin_b`] 同一条理由
    /// （`Periph` 是 AVR/8051 后端测试的手搭 struct literal 热点，加字段会破坏那些 crate；
    /// `Program` 的手搭全部用 `..Program::default()`）。只有 Xtensa 的 MCPWM 后端消费。
    pub pwm_pair_carrier: std::collections::BTreeMap<String, PwmPairCarrier>,
    /// **`PwmPair` 的真实故障源配置**（task-85）：全局外设名 → `fault_gpio`/`fault_polarity`/
    /// `fault_mode`（TRM `MCPWM_FAULT_DETECT` p.1400 ＋ GPIO 矩阵输入路由 p.507）。
    /// 与 [`Self::pwm_pair_carrier`] 同一理由放 `Program` 级映射（不破坏 `Periph` 字面量）。
    pub pwm_pair_fault: std::collections::BTreeMap<String, PwmPairFault>,
    /// **`PwmPair` 的 timer 同步/相位配置**（task-95）：全局外设名 → `sync_group`/`phase_ticks`。
    /// 与 [`Self::pwm_pair_fault`] 同一理由放 `Program` 级映射。
    pub pwm_pair_sync: std::collections::BTreeMap<String, PwmPairSync>,
    /// **`PwmCapture`（MCPWM 硬件捕获）配置**（task-98）：全局外设名 → `PwmCaptureCfg`。
    pub pwm_capture_cfg: std::collections::BTreeMap<String, PwmCaptureCfg>,
    /// **`Gpio.Exti(edge = 1|2|3)` 的边沿极性**（task-140）：外设全局名 → 极性
    /// （1 上升 / 2 下降 / 3 任意逻辑变化）。**只收合法值**；非法值/写在非 `Gpio.Exti` 上
    /// 在 MIR 降级期就 `E8002` 点名。表里没有 = 源码没写 ⇒ 缺省 3（任意变化），与旧写法
    /// 语义/产物完全一致。放 `Program` 而非 `Periph` 字段：`Periph` 是多后端测试手搭字面量，
    /// 加字段会波及其它 crate（本任务写域不含它们）。
    pub exti_edge: std::collections::BTreeMap<String, u32>,
    /// 中断服务程序（声明序即句柄序）。
    pub irqs: Vec<Irq>,
    /// `on stall(...)` 处理器。
    pub stalls: Vec<StallHandler>,
    /// `on <外设>.<事件>` 处理器。
    pub handlers: Vec<EventHandler>,
    /// 状态不变式（`invariant`）：（源码文本, 表达式），debug 档在迁移点求值。
    pub invariants: Vec<(String, Expr)>,
}

impl Program {
    /// 按索引取联合定义。
    pub fn union(&self, idx: u16) -> Option<&UnionDef> {
        self.unions.get(idx as usize)
    }

    /// 取（联合名, 变体名）。
    pub fn union_of(&self, ty: Ty, variant: u16) -> Option<(String, String)> {
        let Ty::Union(i) = ty else { return None };
        let u = self.union(i)?;
        let v = u.variants.get(variant as usize)?;
        Some((u.name.clone(), v.name.clone()))
    }

    /// 按索引取数组定义。
    pub fn array(&self, idx: u16) -> Option<ArrayDef> {
        self.arrays.get(idx as usize).copied()
    }

    /// 按（元素类型, 长度）找或插入数组定义。
    pub fn intern_array(&mut self, elem: Ty, len: u32) -> Ty {
        if let Some(i) = self
            .arrays
            .iter()
            .position(|a| a.elem == elem && a.len == len)
        {
            return Ty::Array(i as u16);
        }
        self.arrays.push(ArrayDef { elem, len });
        Ty::Array((self.arrays.len() - 1) as u16)
    }

    /// 按字节序列去重登记一个字符串常量，返回索引（[`Expr::StrLit`] 用）。
    ///
    /// 去重让同一个命令的多次出现只占一份 `.rodata`；`"AT" ++ "\r\n"` 与
    /// `"AT\r\n"` 也因此得到同一份字节。
    pub fn intern_str(&mut self, bytes: Vec<u8>) -> u32 {
        if let Some(i) = self.strings.iter().position(|s| *s == bytes) {
            return i as u32;
        }
        self.strings.push(bytes);
        (self.strings.len() - 1) as u32
    }

    /// 取字符串常量的字节。
    pub fn string(&self, idx: u32) -> Option<&Vec<u8>> {
        self.strings.get(idx as usize)
    }

    /// 按限定名找 `str` 常量。
    pub fn str_const_of(&self, name: &str) -> Option<&Vec<u8>> {
        self.str_consts
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v)
    }

    /// 按名字找联合下标。
    pub fn union_index(&self, name: &str) -> Option<u16> {
        self.unions
            .iter()
            .position(|u| u.name == name)
            .map(|i| i as u16)
    }

    /// 中断名 → 句柄序号。
    pub fn irq_index(&self, name: &str) -> Option<usize> {
        self.irqs.iter().position(|i| i.name == name)
    }

    /// 外设名 → 句柄序号。
    pub fn periph_handles(&self) -> Vec<(String, usize)> {
        self.periphs
            .iter()
            .enumerate()
            .map(|(i, p)| (p.name.clone(), i))
            .collect()
    }

    /// 按名字找常量。
    pub fn const_of(&self, name: &str) -> Option<&ConstDef> {
        self.consts.iter().find(|c| c.name == name)
    }

    /// 按名字找函数。
    pub fn fn_of(&self, name: &str) -> Option<&Fn> {
        self.fns.iter().find(|f| f.name == name)
    }

    /// 记录在表里的下标（按名字）。
    pub fn record_index(&self, name: &str) -> Option<usize> {
        self.records.iter().position(|r| r.name == name)
    }

    /// 按名字找外设。
    pub fn periph_of(&self, name: &str) -> Option<&Periph> {
        self.periphs.iter().find(|p| p.name == name)
    }

    /// **入口可达性**：这份固件实际会执行哪些语言层函数。
    ///
    /// 动机（来自《实际使用问题记录》U1/U3）：真机档的 `zl_main` 只调**任务**与**中断**，
    /// 而 `bench()` 这类零参入口只在宿主档的 `--stats` / `zl test` 下被调用 ——
    /// 一个"只为 `--stats` 写的核"编出来的固件上电后只会空转，而且**一声不吭**。
    /// 这里给出静态依据：从真正的固件入口出发，哪些函数可达、哪些会被 `--gc-sections` 回收。
    ///
    /// 必须在**链接前**算（链接之后未引用的符号已被回收，事后扫 ELF 是查不出来的）。
    pub fn reachability(&self) -> Reachability {
        self.reachability_from(&[])
    }

    /// 同 [`Program::reachability`]，但**额外把若干函数名当入口**。
    ///
    /// 为什么要这个通道：入口集合取决于**谁在调用语言层**，而那件事由目标决定。
    /// 例：vendor 了 esp-idf 时，固件入口是 IDF 的 `call_start_cpu0` → `app_main`，
    /// 而 `app_main` 由运行时的 `zl_esp_app.c` 调 ZL 的 `main()` ⇒ 这份固件**会**执行
    /// `main`，但 `tasks` / `irqs` / `stalls` 三个集合里都没有它。不传这个通道就只能
    /// 报一条 W8001 假警告（"上电后只会空转"），而那与事实相反。
    pub fn reachability_from(&self, extra_roots: &[String]) -> Reachability {
        // 固件入口：任务 / 中断 / 看门狗体里直接调用到的函数
        let mut roots: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut queue: Vec<String> = Vec::new();
        for name in extra_roots {
            roots.insert(name.clone());
            queue.push(name.clone());
        }
        let push_calls = |body: &[Stmt]| {
            let mut names = Vec::new();
            collect_calls(body, &mut names);
            names
        };
        for t in &self.tasks {
            for n in push_calls(&t.body) {
                roots.insert(n.clone());
                queue.push(n);
            }
        }
        for i in &self.irqs {
            for n in push_calls(&i.body) {
                roots.insert(n.clone());
                queue.push(n);
            }
        }
        for h in &self.stalls {
            for n in push_calls(&h.body) {
                roots.insert(n.clone());
                queue.push(n);
            }
        }
        let mut reachable: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        while let Some(name) = queue.pop() {
            if !reachable.insert(name.clone()) {
                continue;
            }
            if let Some(f) = self.fns.iter().find(|f| f.name == name) {
                let mut names = Vec::new();
                collect_calls(&f.body, &mut names);
                queue.extend(names);
            }
        }
        let unreachable = self
            .fns
            .iter()
            .filter(|f| !reachable.contains(&f.name))
            .map(|f| f.name.clone())
            .collect();
        Reachability {
            roots,
            reachable,
            unreachable,
        }
    }
}

/// 入口可达性分析结果（见 [`Program::reachability`]）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reachability {
    /// 固件入口（任务/中断/看门狗）直接调用的函数。
    pub roots: std::collections::BTreeSet<String>,
    /// 从入口出发可达的语言层函数。
    pub reachable: std::collections::BTreeSet<String>,
    /// 定义了但没接进调度的语言层函数（链接期会被 `--gc-sections` 回收）。
    pub unreachable: std::collections::BTreeSet<String>,
}

impl Program {
    /// 这个程序用不用浮点（`f32`）。
    ///
    /// **一处实现、两处使用**：clang 后端用它决定"目标没有 FPU 就明确报错"，
    /// 自研后端用它决定"我不做浮点"。以前两边各写一份扫描，正是"同一逻辑两处"的老毛病。
    pub fn uses_f32(&self) -> bool {
        let scalar = |t: &Ty| *t == Ty::F32;
        if self
            .state
            .iter()
            .any(|f| scalar(&f.ty) || init_uses_f32(&f.init))
        {
            return true;
        }
        self.fns.iter().any(|f| {
            scalar(&f.ret) || f.params.iter().any(|(_, t)| scalar(t)) || stmts_use_f32(&f.body)
        }) || self.tasks.iter().any(|t| stmts_use_f32(&t.body))
            || self.irqs.iter().any(|i| stmts_use_f32(&i.body))
            || self.stalls.iter().any(|h| stmts_use_f32(&h.body))
    }

    /// 这个程序用不用**整数除法或取余**（`/`、`%`）。
    ///
    /// 为什么单独扫一遍（S19）：`/` 与 `%` 在 C 里就是除法指令，而 clang 在**没有硬件除法**的
    /// 目标上（RV32EC、Cortex-M0/M0+）会把它降级成对 `__udivsi3`/`__umodsi3`（Arm 是
    /// `__aeabi_uidiv`）的调用 —— `-nostdlib` 下这些符号没有定义，以前只能靠链接期
    /// 的 `undefined symbol: __umodsi3` 报错（点名，但很晚、且用户没有可行路径）。
    ///
    /// 与 `uses_f32()` 同一套写法（"一处实现、两处使用"）：`zl build` 用它决定
    /// ①要不要把 `zl_rt_softdiv.c` 编进真机档、②缺软除法时要不要在**编译期**报 `E9313`。
    ///
    /// 只看 `/` 与 `%` 两个**运算符**：`+%`/`*|` 那些是加/乘的档位，不是除法。
    pub fn uses_int_div(&self) -> bool {
        self.int_div_use().any()
    }

    /// 全程序扫一遍 `/`、`%` 的宽度分布（**唯一遍历**：`uses_int_div` 与
    /// `uses_int_div64` 都从它取字段，两者不可能漂移）。
    fn int_div_use(&self) -> DivUse {
        let fold = |stmts: &[Stmt], acc: DivUse| acc.merge(stmts_div_use(stmts));
        let acc = self
            .fns
            .iter()
            .fold(DivUse::default(), |a, f| fold(&f.body, a));
        let acc = self.tasks.iter().fold(acc, |a, t| fold(&t.body, a));
        let acc = self.irqs.iter().fold(acc, |a, i| fold(&i.body, a));
        self.stalls.iter().fold(acc, |a, h| fold(&h.body, a))
    }

    /// 这个程序用不用**64 位**整数除法或取余（`u64`/`i64` 的 `/`、`%`）。
    ///
    /// 为什么宽度要单独扫（2026-10-16 的真 bug）：`u64 / u64` 在**任何** Cortex-M / RV32 上
    /// 都没有硬件指令（`UDIV`/`SDIV` 只做 32 位），clang 一律降级成 `__aeabi_uldivmod` /
    /// `__udivdi3` 这类库调用。于是"目标有没有硬件除法"**管不了 64 位那条**：
    /// 64 位只取决于"软除法实现（`zl_rt_softdiv.c`）在不在"，所以判定必须知道宽度。
    ///
    /// 判据与 [`Self::uses_int_div`] **同一个遍历**（[`Self::int_div_use`]），只取不同字段，
    /// 所以两者不可能漂移。**只看 `/` 与 `%`**：`+%`/`*|` 是加/乘的档位。
    pub fn uses_int_div64(&self) -> bool {
        self.int_div_use().wide
    }

    /// 这个程序有没有**调试打印**（`Stmt::Dbg`）。
    ///
    /// **一处实现、两处使用**：`zl build` 用它决定要不要给运行时打开调试打印那部分
    /// （`-DZL_HAS_DBG=1`），运行时据此决定要不要定义行缓冲与丢弃计数。
    ///
    /// 为什么非要这个开关：调试打印的状态是**静态 RAM**（行缓冲 + 每句柄丢弃计数）。
    /// 不用它的程序（**包括 release 档** —— 那里 `dbg.*` 已在降级阶段整段剔除）连这几十
    /// 字节都不该占：CH32V003 只有 2 KB RAM，白占 200 B 就是"链接器说装不下"。
    /// 判据是**降级后的产物**里还有没有 `Stmt::Dbg`，所以 release 天然是"没有"。
    pub fn uses_dbg(&self) -> bool {
        self.fns.iter().any(|f| stmts_use_dbg(&f.body))
            || self.tasks.iter().any(|t| stmts_use_dbg(&t.body))
            || self.irqs.iter().any(|i| stmts_use_dbg(&i.body))
            || self.stalls.iter().any(|h| stmts_use_dbg(&h.body))
    }

    /// 这个程序有没有读 **UART 丢弃计数**（`uart.rx_dropped()` / `tx_dropped()`）。
    ///
    /// 与 [`Self::uses_dbg`] 同一条理由、同一套写法：那两个计数是**静态 RAM**
    /// （每句柄两个 u16）＋写路径上的自增。不查它们的程序一个字节都不该多占
    /// （CH32V003 只有 2 KB RAM），所以 `zl build` 只在用到时给运行时
    /// `-DZL_HAS_UART_DROPPED=1`，运行时据此决定要不要定义计数与自增。
    ///
    /// 判据是**降级后的产物**里还有没有这两个方法调用（依赖包的函数也在 `fns` 里）。
    pub fn uses_uart_dropped(&self) -> bool {
        self.fns
            .iter()
            .any(|f| stmts_use_method(&f.body, "rx_dropped"))
            || self
                .fns
                .iter()
                .any(|f| stmts_use_method(&f.body, "tx_dropped"))
            || self
                .tasks
                .iter()
                .any(|t| stmts_use_method(&t.body, "rx_dropped"))
            || self
                .tasks
                .iter()
                .any(|t| stmts_use_method(&t.body, "tx_dropped"))
            || self
                .irqs
                .iter()
                .any(|i| stmts_use_method(&i.body, "rx_dropped"))
            || self
                .irqs
                .iter()
                .any(|i| stmts_use_method(&i.body, "tx_dropped"))
            || self
                .stalls
                .iter()
                .any(|h| stmts_use_method(&h.body, "rx_dropped"))
            || self
                .stalls
                .iter()
                .any(|h| stmts_use_method(&h.body, "tx_dropped"))
    }

    /// 这个程序有没有**逐字节读串口**（`Uart.read()`）。
    ///
    /// 用途：`zl build` 据此打开运行时的 **RX 环形缓冲 ＋ 中断**（`-DZL_HAS_UART_RX_RING=1`）。
    /// 与 [`Program::uses_dbg`] / [`Program::uses_uart_dropped`] 同一条取舍：环是**静态 RAM**
    /// （每句柄 128 B），不逐字节读串口的程序一个字节都不该多占（CH32V003 只有 2 KB）。
    ///
    /// 判据要**按句柄查品种**，不能只看方法名：MIR 的 `Expr::Periph.kind` 对普通外设是
    /// `None`（只有 `bind` 出来的替身才带 kind），所以只看方法名会把 `AnalogIn.read()`
    /// 也算进来 —— 那会白占 128 B，还会把 USART RX 中断打开。
    pub fn uses_uart_read(&self) -> bool {
        let uart: Vec<&str> = self
            .periphs
            .iter()
            .filter(|p| {
                p.kind
                    .split('.')
                    .next()
                    .is_some_and(|f| f == "Uart" || f == "FakeUart")
            })
            .map(|p| p.name.as_str())
            .collect();
        if uart.is_empty() {
            return false;
        }
        let any = |body: &[Stmt]| stmts_use_uart_read(body, &uart);
        self.fns.iter().any(|f| any(&f.body))
            || self.tasks.iter().any(|t| any(&t.body))
            || self.irqs.iter().any(|i| any(&i.body))
            || self.stalls.iter().any(|h| any(&h.body))
    }
    /// 这个程序里有没有对**某个外设句柄**调用**某个方法**（`Expr::Periph { handle, method }`，
    /// 递归进分支/循环/任务/中断/停顿处理器）。
    ///
    /// 用途：Xtensa 的 MCPWM 后端按"这一对 `PwmPair` 有没有用到 `trip()`/`release()`"决定
    /// 初始化时要不要写 fault handler 的寄存器（`FHx_CFG0`）——不用的对**一个字节都不该多写**
    /// （既有产物逐字节不变）。与 [`Self::uses_uart_dropped`] 同一套取舍。
    pub fn uses_periph_method(&self, handle: &str, method: &str) -> bool {
        let any = |body: &[Stmt]| stmts_use_periph_method_on(body, handle, method);
        self.fns.iter().any(|f| any(&f.body))
            || self.tasks.iter().any(|t| any(&t.body))
            || self.irqs.iter().any(|i| any(&i.body))
            || self.stalls.iter().any(|h| any(&h.body))
    }
}

fn stmts_use_periph_method_on(body: &[Stmt], handle: &str, method: &str) -> bool {
    body.iter()
        .any(|st| stmt_uses_periph_method_on(st, handle, method))
}

fn stmt_uses_periph_method_on(st: &Stmt, handle: &str, method: &str) -> bool {
    match st {
        Stmt::Let { value, .. } => expr_uses_periph_method_on(value, handle, method),
        Stmt::Assign { target, value } => {
            target_uses_periph_method_on(target, handle, method)
                || expr_uses_periph_method_on(value, handle, method)
        }
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => {
            expr_uses_periph_method_on(e, handle, method)
        }
        Stmt::If { cond, then, els } => {
            expr_uses_periph_method_on(cond, handle, method)
                || stmts_use_periph_method_on(then, handle, method)
                || stmts_use_periph_method_on(els, handle, method)
        }
        Stmt::While { cond, body } => {
            expr_uses_periph_method_on(cond, handle, method)
                || stmts_use_periph_method_on(body, handle, method)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_periph_method_on(lo, handle, method)
                || expr_uses_periph_method_on(hi, handle, method)
                || stmts_use_periph_method_on(body, handle, method)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => {
            stmts_use_periph_method_on(body, handle, method)
        }
        Stmt::Match { scrutinee, arms } => {
            expr_uses_periph_method_on(scrutinee, handle, method)
                || arms
                    .iter()
                    .any(|a| stmts_use_periph_method_on(&a.body, handle, method))
        }
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => false,
        Stmt::Bind { .. } => false,
    }
}

fn target_uses_periph_method_on(t: &Target, handle: &str, method: &str) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            expr_uses_periph_method_on(index, handle, method)
        }
        _ => false,
    }
}

fn expr_uses_periph_method_on(e: &Expr, handle: &str, method: &str) -> bool {
    match e {
        Expr::Periph {
            handle: h,
            method: m,
            args,
            ..
        } => {
            (h == handle && m == method)
                || args
                    .iter()
                    .any(|a| expr_uses_periph_method_on(a, handle, method))
        }
        Expr::Bin(_, a, b, _) => {
            expr_uses_periph_method_on(a, handle, method)
                || expr_uses_periph_method_on(b, handle, method)
        }
        Expr::Un(_, a, _)
        | Expr::Field(a, _, _)
        | Expr::Cast(a, _)
        | Expr::CastChecked(a, _)
        | Expr::StrAsArray(a) => expr_uses_periph_method_on(a, handle, method),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => args
            .iter()
            .any(|a| expr_uses_periph_method_on(a, handle, method)),
        Expr::RecordLit(_, vals) => vals
            .iter()
            .any(|a| expr_uses_periph_method_on(a, handle, method)),
        Expr::Index { base, index, .. } => {
            expr_uses_periph_method_on(base, handle, method)
                || expr_uses_periph_method_on(index, handle, method)
        }
        Expr::ArrayLit { elems, .. } => elems
            .iter()
            .any(|a| expr_uses_periph_method_on(a, handle, method)),
        Expr::Variant { arg: Some(a), .. } => expr_uses_periph_method_on(a, handle, method),
        Expr::If(c, then, els, _) => {
            expr_uses_periph_method_on(c, handle, method)
                || stmts_use_periph_method_on(then, handle, method)
                || stmts_use_periph_method_on(els, handle, method)
        }
        _ => false,
    }
}

fn stmts_use_uart_read(body: &[Stmt], uart: &[&str]) -> bool {
    body.iter().any(|st| stmt_uses_uart_read(st, uart))
}

fn stmt_uses_uart_read(st: &Stmt, uart: &[&str]) -> bool {
    match st {
        Stmt::Let { value, .. } => expr_uses_uart_read(value, uart),
        Stmt::Assign { target, value } => {
            target_uses_uart_read(target, uart) || expr_uses_uart_read(value, uart)
        }
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_uses_uart_read(e, uart),
        Stmt::If { cond, then, els } => {
            expr_uses_uart_read(cond, uart)
                || stmts_use_uart_read(then, uart)
                || stmts_use_uart_read(els, uart)
        }
        Stmt::While { cond, body } => {
            expr_uses_uart_read(cond, uart) || stmts_use_uart_read(body, uart)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_uart_read(lo, uart)
                || expr_uses_uart_read(hi, uart)
                || stmts_use_uart_read(body, uart)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_uart_read(body, uart),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_uart_read(scrutinee, uart)
                || arms.iter().any(|a| stmts_use_uart_read(&a.body, uart))
        }
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => false,
        Stmt::Bind { .. } => false,
    }
}

fn target_uses_uart_read(t: &Target, uart: &[&str]) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            expr_uses_uart_read(index, uart)
        }
        _ => false,
    }
}

fn expr_uses_uart_read(e: &Expr, uart: &[&str]) -> bool {
    match e {
        Expr::Periph {
            handle,
            kind,
            method,
            args,
            ..
        } => {
            let is_uart = kind
                .as_deref()
                .and_then(|k| k.split('.').next())
                .is_some_and(|f| f == "Uart" || f == "FakeUart")
                || uart.contains(&handle.as_str());
            (is_uart && method == "read") || args.iter().any(|a| expr_uses_uart_read(a, uart))
        }
        Expr::Bin(_, a, b, _) => expr_uses_uart_read(a, uart) || expr_uses_uart_read(b, uart),
        Expr::Un(_, a, _)
        | Expr::Field(a, _, _)
        | Expr::Cast(a, _)
        | Expr::CastChecked(a, _)
        | Expr::StrAsArray(a) => expr_uses_uart_read(a, uart),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().any(|a| expr_uses_uart_read(a, uart))
        }
        Expr::RecordLit(_, vals) => vals.iter().any(|a| expr_uses_uart_read(a, uart)),
        Expr::Index { base, index, .. } => {
            expr_uses_uart_read(base, uart) || expr_uses_uart_read(index, uart)
        }
        Expr::ArrayLit { elems, .. } => elems.iter().any(|a| expr_uses_uart_read(a, uart)),
        Expr::Variant { arg: Some(a), .. } => expr_uses_uart_read(a, uart),
        Expr::If(c, then, els, _) => {
            expr_uses_uart_read(c, uart)
                || stmts_use_uart_read(then, uart)
                || stmts_use_uart_read(els, uart)
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_uses_uart_read(scrutinee, uart)
                || arms.iter().any(|a| stmts_use_uart_read(&a.body, uart))
        }
        _ => false,
    }
}

/// 一段语句里有没有调用某个**外设方法**（`Expr::Periph { method }`，递归进分支/循环）。
///
/// 用途：`uart.rx_dropped()` / `tx_dropped()` 的运行时代码按"用不用"取舍（见
/// [`Program::uses_uart_dropped`]）—— 与 `Stmt::Dbg` 那条开关同一条理由。
fn stmts_use_method(body: &[Stmt], name: &str) -> bool {
    body.iter().any(|st| stmt_uses_method(st, name))
}

fn stmt_uses_method(st: &Stmt, name: &str) -> bool {
    match st {
        Stmt::Let { value, .. } => expr_uses_method(value, name),
        Stmt::Assign { target, value } => {
            target_uses_method(target, name) || expr_uses_method(value, name)
        }
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_uses_method(e, name),
        Stmt::If { cond, then, els } => {
            expr_uses_method(cond, name)
                || stmts_use_method(then, name)
                || stmts_use_method(els, name)
        }
        Stmt::While { cond, body } => expr_uses_method(cond, name) || stmts_use_method(body, name),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_method(lo, name) || expr_uses_method(hi, name) || stmts_use_method(body, name)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_method(body, name),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_method(scrutinee, name)
                || arms.iter().any(|a| stmts_use_method(&a.body, name))
        }
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Dbg(_) | Stmt::Panic(_) => false,
        Stmt::Bind { .. } => false,
    }
}

fn target_uses_method(t: &Target, name: &str) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            expr_uses_method(index, name)
        }
        _ => false,
    }
}

fn expr_uses_method(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Periph { method, args, .. } => {
            method == name || args.iter().any(|a| expr_uses_method(a, name))
        }
        Expr::Bin(_, a, b, _) => expr_uses_method(a, name) || expr_uses_method(b, name),
        Expr::Un(_, a, _)
        | Expr::Field(a, _, _)
        | Expr::Cast(a, _)
        | Expr::CastChecked(a, _)
        | Expr::StrAsArray(a) => expr_uses_method(a, name),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => {
            args.iter().any(|a| expr_uses_method(a, name))
        }
        Expr::RecordLit(_, vals) => vals.iter().any(|a| expr_uses_method(a, name)),
        Expr::Index { base, index, .. } => {
            expr_uses_method(base, name) || expr_uses_method(index, name)
        }
        Expr::ArrayLit { elems, .. } => elems.iter().any(|a| expr_uses_method(a, name)),
        Expr::Variant { arg: Some(a), .. } => expr_uses_method(a, name),
        Expr::If(c, then, els, _) => {
            expr_uses_method(c, name) || stmts_use_method(then, name) || stmts_use_method(els, name)
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_uses_method(scrutinee, name)
                || arms.iter().any(|a| stmts_use_method(&a.body, name))
        }
        _ => false,
    }
}

/// 一段语句里有没有**调试打印**（`Stmt::Dbg`，见 [`Program::uses_dbg`]）。
///
/// 与 `stmts_use_f32` / `stmts_div_use` 同一套写法：递归进分支、循环体与表达式里的块。
fn stmts_use_dbg(body: &[Stmt]) -> bool {
    body.iter().any(stmt_uses_dbg)
}

fn stmt_uses_dbg(st: &Stmt) -> bool {
    match st {
        Stmt::Dbg(_) => true,
        Stmt::Bind { .. } => false,
        Stmt::Let { value, .. } => expr_uses_dbg(value),
        Stmt::Assign { target, value } => target_uses_dbg(target) || expr_uses_dbg(value),
        Stmt::Expr(e) | Stmt::Assert(e) | Stmt::Return(Some(e)) => expr_uses_dbg(e),
        Stmt::If { cond, then, els } => {
            expr_uses_dbg(cond) || stmts_use_dbg(then) || stmts_use_dbg(els)
        }
        Stmt::While { cond, body } => expr_uses_dbg(cond) || stmts_use_dbg(body),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_dbg(lo) || expr_uses_dbg(hi) || stmts_use_dbg(body)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_dbg(body),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_dbg(scrutinee) || arms.iter().any(|a| stmts_use_dbg(&a.body))
        }
        Stmt::Return(None) | Stmt::Break | Stmt::Continue | Stmt::Panic(_) => false,
    }
}

fn target_uses_dbg(t: &Target) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => expr_uses_dbg(index),
        _ => false,
    }
}

fn expr_uses_dbg(e: &Expr) -> bool {
    match e {
        Expr::Bin(_, a, b, _) => expr_uses_dbg(a) || expr_uses_dbg(b),
        Expr::Un(_, a, _)
        | Expr::Field(a, _, _)
        | Expr::Cast(a, _)
        | Expr::CastChecked(a, _)
        | Expr::StrAsArray(a) => expr_uses_dbg(a),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) | Expr::Periph { args, .. } => {
            args.iter().any(expr_uses_dbg)
        }
        Expr::RecordLit(_, vals) => vals.iter().any(expr_uses_dbg),
        Expr::Index { base, index, .. } => expr_uses_dbg(base) || expr_uses_dbg(index),
        Expr::ArrayLit { elems, .. } => elems.iter().any(expr_uses_dbg),
        Expr::Variant { arg: Some(a), .. } => expr_uses_dbg(a),
        Expr::If(c, then, els, _) => expr_uses_dbg(c) || stmts_use_dbg(then) || stmts_use_dbg(els),
        Expr::Match {
            scrutinee, arms, ..
        } => expr_uses_dbg(scrutinee) || arms.iter().any(|a| stmts_use_dbg(&a.body)),
        _ => false,
    }
}

/// 一个 `state` 字段的初值里有没有浮点（见 [`Program::uses_f32`]）。
fn init_uses_f32(init: &Init) -> bool {
    match init {
        Init::Scalar(Const::Float(_)) => true,
        Init::Scalar(_) | Init::Variant(_) => false,
        Init::RecordLit(items) | Init::ArrayLit(items) => items.iter().any(init_uses_f32),
    }
}

fn stmts_use_f32(body: &[Stmt]) -> bool {
    body.iter().any(stmt_uses_f32)
}

fn stmt_uses_f32(st: &Stmt) -> bool {
    match st {
        Stmt::Bind { .. } => false, // 替身本身不带浮点
        Stmt::Let { value, .. } => expr_uses_f32(value),
        Stmt::Assign { target, value } => target_uses_f32(target) || expr_uses_f32(value),
        Stmt::Expr(e) => expr_uses_f32(e),
        Stmt::If { cond, then, els } => {
            expr_uses_f32(cond) || stmts_use_f32(then) || stmts_use_f32(els)
        }
        Stmt::While { cond, body } => expr_uses_f32(cond) || stmts_use_f32(body),
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_f32(lo) || expr_uses_f32(hi) || stmts_use_f32(body)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_f32(body),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_f32(scrutinee) || arms.iter().any(|a| stmts_use_f32(&a.body))
        }
        Stmt::Assert(e) => expr_uses_f32(e),
        Stmt::Return(Some(e)) => expr_uses_f32(e),
        _ => false,
    }
}

fn target_uses_f32(t: &Target) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => expr_uses_f32(index),
        _ => false,
    }
}

fn expr_uses_f32(e: &Expr) -> bool {
    match e {
        Expr::Const(Const::Float(_), _) => true,
        Expr::Bin(_, a, b, t) => *t == Ty::F32 || expr_uses_f32(a) || expr_uses_f32(b),
        Expr::Un(_, a, t) => *t == Ty::F32 || expr_uses_f32(a),
        Expr::Cast(a, t) | Expr::CastChecked(a, t) => *t == Ty::F32 || expr_uses_f32(a),
        Expr::Call(_, args, t) => *t == Ty::F32 || args.iter().any(expr_uses_f32),
        Expr::Intrinsic(_, args, t) => *t == Ty::F32 || args.iter().any(expr_uses_f32),
        Expr::Periph { args, ret, .. } => *ret == Ty::F32 || args.iter().any(expr_uses_f32),
        Expr::Field(b, _, t) => *t == Ty::F32 || expr_uses_f32(b),
        Expr::Index {
            base, index, elem, ..
        } => *elem == Ty::F32 || expr_uses_f32(base) || expr_uses_f32(index),
        Expr::ArrayLit { elems, ty } => *ty == Ty::F32 || elems.iter().any(expr_uses_f32),
        Expr::RecordLit(_, vals) => vals.iter().any(expr_uses_f32),
        Expr::Variant {
            arg: Some(a), ty, ..
        } => *ty == Ty::F32 || expr_uses_f32(a),
        Expr::If(c, then, els, t) => {
            *t == Ty::F32 || expr_uses_f32(c) || stmts_use_f32(then) || stmts_use_f32(els)
        }
        Expr::Match {
            scrutinee,
            arms,
            ty,
        } => {
            *ty == Ty::F32
                || expr_uses_f32(scrutinee)
                || arms.iter().any(|a| stmts_use_f32(&a.body))
        }
        _ => false,
    }
}

/// 收集一段语句里出现的**用户函数**调用名（递归进分支与循环体）。
fn collect_calls(body: &[Stmt], out: &mut Vec<String>) {
    for st in body {
        collect_calls_stmt(st, out);
    }
}

/// 一段语句里有没有调用**某个内建辅助**（`Expr::Intrinsic(name)`，递归进分支与循环体）。
///
/// 用途：`busy_wait_us` 在真机档要转调芯片包的 `zl_delay_us`，而 cgen 必须知道
/// "这个程序到底用不用它" —— 不用就不该要求芯片包实现、更不该发 `#error`
/// （否则每个不碰微秒时序的固件都会被一个无关的能力要求挡住）。
/// 与 [`Program::uses_f32`] / [`Program::uses_int_div`] 同一套写法：
/// **一次遍历、调用方只读结论**。
pub fn stmts_use_intrinsic(body: &[Stmt], name: &str) -> bool {
    body.iter().any(|st| stmt_uses_intrinsic(st, name))
}

fn stmt_uses_intrinsic(st: &Stmt, name: &str) -> bool {
    match st {
        Stmt::Let { value, .. } => expr_uses_intrinsic(value, name),
        Stmt::Assign { target, value } => {
            target_uses_intrinsic(target, name) || expr_uses_intrinsic(value, name)
        }
        Stmt::Expr(e) => expr_uses_intrinsic(e, name),
        Stmt::If { cond, then, els } => {
            expr_uses_intrinsic(cond, name)
                || stmts_use_intrinsic(then, name)
                || stmts_use_intrinsic(els, name)
        }
        Stmt::While { cond, body } => {
            expr_uses_intrinsic(cond, name) || stmts_use_intrinsic(body, name)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_intrinsic(lo, name)
                || expr_uses_intrinsic(hi, name)
                || stmts_use_intrinsic(body, name)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_intrinsic(body, name),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_intrinsic(scrutinee, name)
                || arms.iter().any(|a| stmts_use_intrinsic(&a.body, name))
        }
        Stmt::Assert(e) => expr_uses_intrinsic(e, name),
        Stmt::Return(Some(e)) => expr_uses_intrinsic(e, name),
        _ => false,
    }
}

fn target_uses_intrinsic(t: &Target, name: &str) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            expr_uses_intrinsic(index, name)
        }
        _ => false,
    }
}

fn expr_uses_intrinsic(e: &Expr, name: &str) -> bool {
    match e {
        Expr::Intrinsic(n, args, _) => {
            n == name || args.iter().any(|a| expr_uses_intrinsic(a, name))
        }
        Expr::Bin(_, a, b, _)
        | Expr::Index {
            base: a, index: b, ..
        } => expr_uses_intrinsic(a, name) || expr_uses_intrinsic(b, name),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::Field(a, _, _) => {
            expr_uses_intrinsic(a, name)
        }
        Expr::Call(_, args, _) | Expr::ArrayLit { elems: args, .. } => {
            args.iter().any(|a| expr_uses_intrinsic(a, name))
        }
        Expr::Periph { args, .. } => args.iter().any(|a| expr_uses_intrinsic(a, name)),
        Expr::RecordLit(_, vals) => vals.iter().any(|a| expr_uses_intrinsic(a, name)),
        Expr::Variant { arg: Some(a), .. } => expr_uses_intrinsic(a, name),
        Expr::If(c, then, els, _) => {
            expr_uses_intrinsic(c, name)
                || stmts_use_intrinsic(then, name)
                || stmts_use_intrinsic(els, name)
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_uses_intrinsic(scrutinee, name)
                || arms.iter().any(|a| stmts_use_intrinsic(&a.body, name))
        }
        _ => false,
    }
}

/// 一段语句里有没有调用**某个外设方法**（`Expr::Periph{method}`，递归进分支与循环体）。
///
/// 用途：`Timer.Capture.capture_edge()` 在真机档由**运行时**实现（`zl_rt_bare.c` 里轮询
/// `zl_us_now()` + 读引脚），而 `zl_us_now` 的 glue 只在"程序真的用到 µs 时基"时才发。
/// 少了这条判据，一个**只用 `capture_edge`、不直接写 `us_now`** 的固件会以
/// `undefined symbol: zl_us_now` 收场 —— 那正是"报错离真因很远"的形状
///（glue 与芯片钩子都摆在那儿，缺的只是 cgen 没发它）。
/// 与 [`stmts_use_intrinsic`] 同一套写法：**一次遍历、调用方只读结论**。
pub fn stmts_use_periph_method(body: &[Stmt], method: &str) -> bool {
    body.iter().any(|st| stmt_uses_periph_method(st, method))
}

fn stmt_uses_periph_method(st: &Stmt, method: &str) -> bool {
    match st {
        Stmt::Let { value, .. } => expr_uses_periph_method(value, method),
        Stmt::Assign { target, value } => {
            target_uses_periph_method(target, method) || expr_uses_periph_method(value, method)
        }
        Stmt::Expr(e) => expr_uses_periph_method(e, method),
        Stmt::If { cond, then, els } => {
            expr_uses_periph_method(cond, method)
                || stmts_use_periph_method(then, method)
                || stmts_use_periph_method(els, method)
        }
        Stmt::While { cond, body } => {
            expr_uses_periph_method(cond, method) || stmts_use_periph_method(body, method)
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            expr_uses_periph_method(lo, method)
                || expr_uses_periph_method(hi, method)
                || stmts_use_periph_method(body, method)
        }
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_use_periph_method(body, method),
        Stmt::Match { scrutinee, arms } => {
            expr_uses_periph_method(scrutinee, method)
                || arms
                    .iter()
                    .any(|a| stmts_use_periph_method(&a.body, method))
        }
        Stmt::Assert(e) => expr_uses_periph_method(e, method),
        Stmt::Return(Some(e)) => expr_uses_periph_method(e, method),
        _ => false,
    }
}

fn target_uses_periph_method(t: &Target, method: &str) -> bool {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            expr_uses_periph_method(index, method)
        }
        _ => false,
    }
}

fn expr_uses_periph_method(e: &Expr, method: &str) -> bool {
    match e {
        Expr::Periph {
            method: m, args, ..
        } => m == method || args.iter().any(|a| expr_uses_periph_method(a, method)),
        Expr::Bin(_, a, b, _)
        | Expr::Index {
            base: a, index: b, ..
        } => expr_uses_periph_method(a, method) || expr_uses_periph_method(b, method),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) | Expr::Field(a, _, _) => {
            expr_uses_periph_method(a, method)
        }
        Expr::Call(_, args, _)
        | Expr::Intrinsic(_, args, _)
        | Expr::ArrayLit { elems: args, .. } => {
            args.iter().any(|a| expr_uses_periph_method(a, method))
        }
        Expr::RecordLit(_, vals) => vals.iter().any(|a| expr_uses_periph_method(a, method)),
        Expr::Variant { arg: Some(a), .. } => expr_uses_periph_method(a, method),
        Expr::If(c, then, els, _) => {
            expr_uses_periph_method(c, method)
                || stmts_use_periph_method(then, method)
                || stmts_use_periph_method(els, method)
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            expr_uses_periph_method(scrutinee, method)
                || arms
                    .iter()
                    .any(|a| stmts_use_periph_method(&a.body, method))
        }
        _ => false,
    }
}

/// 一段语句里有没有整数除法/取余（见 [`Program::uses_int_div`]）。
/// 一段代码里 `/`、`%` 的**宽度分布**（见 [`Program::uses_int_div`] 与
/// [`Program::uses_int_div64`]）。
///
/// 为什么一个结构体而不是两个 `bool` 函数各扫一遍：两个函数必须**永远同源**
///（否则"有没有除法"与"有没有 64 位除法"会给出互相矛盾的答案），
/// 所以只留一个遍历，两个公开函数都从它取字段。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DivUse {
    /// 出现过 8/16/32 位操作数的 `/`、`%`。
    pub narrow: bool,
    /// 出现过 64 位操作数（`u64`/`i64`）的 `/`、`%`。
    pub wide: bool,
}

impl DivUse {
    fn merge(self, other: DivUse) -> DivUse {
        DivUse {
            narrow: self.narrow || other.narrow,
            wide: self.wide || other.wide,
        }
    }

    fn any(self) -> bool {
        self.narrow || self.wide
    }
}

/// 一段语句里 `/`、`%` 的宽度分布（递归进分支、循环体、表达式内的块）。
fn stmts_div_use(body: &[Stmt]) -> DivUse {
    body.iter()
        .fold(DivUse::default(), |acc, st| acc.merge(stmt_div_use(st)))
}

fn stmt_div_use(st: &Stmt) -> DivUse {
    match st {
        Stmt::Bind { .. } => DivUse::default(),
        Stmt::Let { value, .. } => expr_div_use(value),
        Stmt::Assign { target, value } => target_div_use(target).merge(expr_div_use(value)),
        Stmt::Expr(e) => expr_div_use(e),
        Stmt::If { cond, then, els } => expr_div_use(cond)
            .merge(stmts_div_use(then))
            .merge(stmts_div_use(els)),
        Stmt::While { cond, body } => expr_div_use(cond).merge(stmts_div_use(body)),
        Stmt::ForRange { lo, hi, body, .. } => expr_div_use(lo)
            .merge(expr_div_use(hi))
            .merge(stmts_div_use(body)),
        Stmt::Loop { body } | Stmt::Critical(body) => stmts_div_use(body),
        Stmt::Match { scrutinee, arms } => arms.iter().fold(expr_div_use(scrutinee), |acc, a| {
            acc.merge(stmts_div_use(&a.body))
        }),
        Stmt::Assert(e) => expr_div_use(e),
        Stmt::Return(Some(e)) => expr_div_use(e),
        _ => DivUse::default(),
    }
}

fn target_div_use(t: &Target) -> DivUse {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => expr_div_use(index),
        _ => DivUse::default(),
    }
}

fn expr_div_use(e: &Expr) -> DivUse {
    // 一个二元表达式自身是不是除法（是的话记下**结果类型**的宽度）
    let own = |op: &BinOp, ty: &Ty| -> DivUse {
        if !matches!(op, BinOp::Div | BinOp::Rem) {
            return DivUse::default();
        }
        if ty.bits() == Some(64) {
            DivUse {
                narrow: false,
                wide: true,
            }
        } else {
            DivUse {
                narrow: true,
                wide: false,
            }
        }
    };
    match e {
        Expr::Bin(op, a, b, ty) => own(op, ty).merge(expr_div_use(a)).merge(expr_div_use(b)),
        Expr::Un(_, a, _) | Expr::Cast(a, _) | Expr::CastChecked(a, _) => expr_div_use(a),
        Expr::Call(_, args, _) | Expr::Intrinsic(_, args, _) => args
            .iter()
            .fold(DivUse::default(), |acc, x| acc.merge(expr_div_use(x))),
        Expr::Periph { args, .. } => args
            .iter()
            .fold(DivUse::default(), |acc, x| acc.merge(expr_div_use(x))),
        Expr::Field(b, _, _) => expr_div_use(b),
        Expr::Index { base, index, .. } => expr_div_use(base).merge(expr_div_use(index)),
        Expr::ArrayLit { elems, .. } => elems
            .iter()
            .fold(DivUse::default(), |acc, x| acc.merge(expr_div_use(x))),
        Expr::RecordLit(_, vals) => vals
            .iter()
            .fold(DivUse::default(), |acc, x| acc.merge(expr_div_use(x))),
        Expr::Variant { arg: Some(a), .. } => expr_div_use(a),
        Expr::If(c, then, els, _) => expr_div_use(c)
            .merge(stmts_div_use(then))
            .merge(stmts_div_use(els)),
        Expr::Match {
            scrutinee, arms, ..
        } => arms.iter().fold(expr_div_use(scrutinee), |acc, a| {
            acc.merge(stmts_div_use(&a.body))
        }),
        _ => DivUse::default(),
    }
}

fn collect_calls_stmt(st: &Stmt, out: &mut Vec<String>) {
    match st {
        Stmt::Bind { .. } => {}
        Stmt::Let { value, .. } => collect_calls_expr(value, out),
        Stmt::Assign { target, value } => {
            collect_calls_target(target, out);
            collect_calls_expr(value, out);
        }
        Stmt::Expr(e) => collect_calls_expr(e, out),
        Stmt::If { cond, then, els } => {
            collect_calls_expr(cond, out);
            collect_calls(then, out);
            collect_calls(els, out);
        }
        Stmt::While { cond, body } => {
            collect_calls_expr(cond, out);
            collect_calls(body, out);
        }
        Stmt::ForRange { lo, hi, body, .. } => {
            collect_calls_expr(lo, out);
            collect_calls_expr(hi, out);
            collect_calls(body, out);
        }
        Stmt::Loop { body } | Stmt::Critical(body) => collect_calls(body, out),
        Stmt::Match { scrutinee, arms } => {
            collect_calls_expr(scrutinee, out);
            for a in arms {
                collect_calls(&a.body, out);
            }
        }
        Stmt::Assert(e) => collect_calls_expr(e, out),
        Stmt::Return(Some(e)) => collect_calls_expr(e, out),
        _ => {}
    }
}

fn collect_calls_target(t: &Target, out: &mut Vec<String>) {
    match t {
        Target::Index { index, .. } | Target::IndexPath { index, .. } => {
            collect_calls_expr(index, out)
        }
        _ => {}
    }
}

fn collect_calls_expr(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Call(name, args, _) => {
            out.push(name.clone());
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::Bin(_, a, b, _) => {
            collect_calls_expr(a, out);
            collect_calls_expr(b, out);
        }
        Expr::Un(_, a, _) | Expr::Cast(a, _) => collect_calls_expr(a, out),
        Expr::Field(b, _, _) => collect_calls_expr(b, out),
        Expr::Index { base, index, .. } => {
            collect_calls_expr(base, out);
            collect_calls_expr(index, out);
        }
        Expr::ArrayLit { elems, .. } => {
            for a in elems {
                collect_calls_expr(a, out);
            }
        }
        Expr::RecordLit(_, vals) => {
            for a in vals {
                collect_calls_expr(a, out);
            }
        }
        Expr::Variant { arg: Some(a), .. } => collect_calls_expr(a, out),
        Expr::Periph { args, .. } | Expr::Intrinsic(_, args, _) => {
            for a in args {
                collect_calls_expr(a, out);
            }
        }
        Expr::Match {
            scrutinee, arms, ..
        } => {
            collect_calls_expr(scrutinee, out);
            for a in arms {
                collect_calls(&a.body, out);
            }
        }
        Expr::If(cond, then, els, _) => {
            collect_calls_expr(cond, out);
            collect_calls(then, out);
            collect_calls(els, out);
        }
        _ => {}
    }
}
