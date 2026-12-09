//! 类型表示。
//!
//! 规则来源：[`spec/type-system.md`](../../spec/type-system.md)。
//! 记录与联合是**名义类型**（两个字段相同的记录不兼容）；别名在解析期被透传，不产生新类型。

/// 整数类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntTy {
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
}

impl IntTy {
    /// 从后缀/类型名解析。
    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "u8" => IntTy::U8,
            "u16" => IntTy::U16,
            "u32" => IntTy::U32,
            "u64" => IntTy::U64,
            "i8" => IntTy::I8,
            "i16" => IntTy::I16,
            "i32" => IntTy::I32,
            "i64" => IntTy::I64,
            _ => return None,
        })
    }

    /// 名字。
    pub fn name(self) -> &'static str {
        match self {
            IntTy::U8 => "u8",
            IntTy::U16 => "u16",
            IntTy::U32 => "u32",
            IntTy::U64 => "u64",
            IntTy::I8 => "i8",
            IntTy::I16 => "i16",
            IntTy::I32 => "i32",
            IntTy::I64 => "i64",
        }
    }

    /// 位宽。
    pub fn bits(self) -> u32 {
        match self {
            IntTy::U8 | IntTy::I8 => 8,
            IntTy::U16 | IntTy::I16 => 16,
            IntTy::U32 | IntTy::I32 => 32,
            IntTy::U64 | IntTy::I64 => 64,
        }
    }

    /// 是否有符号。
    pub fn is_signed(self) -> bool {
        matches!(self, IntTy::I8 | IntTy::I16 | IntTy::I32 | IntTy::I64)
    }

    /// 可表示的最大值（无符号）或最大值（有符号）。
    pub fn max(self) -> i128 {
        let bits = self.bits();
        if self.is_signed() {
            (1i128 << (bits - 1)) - 1
        } else {
            (1i128 << bits) - 1
        }
    }

    /// 可表示的最小值。
    pub fn min(self) -> i128 {
        if self.is_signed() {
            -(1i128 << (self.bits() - 1))
        } else {
            0
        }
    }
}

/// 记录类型（名义）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordTy {
    /// 类型名（声明处的名字）。
    pub name: String,
    /// 字段（按声明序）。
    pub fields: Vec<(String, Type)>,
}

/// 联合类型（名义）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnionTy {
    /// 类型名。
    pub name: String,
    /// 变体：名字 + 可选载荷类型。
    pub variants: Vec<(String, Option<Type>)>,
}

/// 类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type {
    /// 整数。
    Int(IntTy),
    /// 布尔。
    Bool,
    /// 字符串：**不可变 UTF-8 字节序列 + 显式长度**（没有 NUL 终止符）。
    ///
    /// 字面量/常量/`++` 折叠出来的 `str` 是**编译期常量**（生成 C 里是 `.rodata` 的静态字节
    /// 数组）；`Buf.as_str()`、局部变量与形参则是运行期**只读视图**（指针 + 长度）。
    /// 两种形态都能传给收 `in u8[]` 的位置（零拷贝），但**不能**传给需要可变数组的形参。
    Str,
    /// 固定缓冲（标准库内建类型）：`Buf` / `Buf(N)`，`N` 是字节容量（默认 128）。
    ///
    /// 运行期表示 = `u8[N]` 数据区 + `u16` 长度；**无分配、无 NUL**。
    /// 写入一律**有界**：装不下就返回 `false`，绝不静默截断（见 `spec/stdlib.md`）。
    Buf(u32),
    /// 浮点（默认禁用，见 OQ-5）。
    Float,
    /// 时间量（`100ms` 这类字面量）。
    Duration,
    /// 定长数组；长度未知时为 `None`（例如由表达式给出）。
    Array(Box<Type>, Option<u32>),
    /// 记录（名义）。
    Record(RecordTy),
    /// 联合（名义）。
    Union(UnionTy),
    /// 外设种类，如 `Gpio.Output`。
    Periph(String),
    /// 无返回值。
    Void,
    /// 错误占位：避免级联报错。
    Error,
}

impl Type {
    /// 数组类型。
    pub fn array(elem: Type, len: Option<u32>) -> Self {
        Type::Array(Box::new(elem), len)
    }

    /// 是否整数。
    pub fn is_int(&self) -> bool {
        matches!(self, Type::Int(_))
    }

    /// 是否是「错误」占位类型。
    pub fn is_error(&self) -> bool {
        matches!(self, Type::Error)
    }

    /// 可读名字（诊断消息用）。
    pub fn name(&self) -> String {
        match self {
            Type::Int(i) => i.name().to_string(),
            Type::Bool => "bool".to_string(),
            Type::Str => "str".to_string(),
            Type::Buf(n) => {
                if *n == crate::BUF_DEFAULT {
                    "Buf".to_string()
                } else {
                    format!("Buf({n})")
                }
            }
            Type::Float => "f32".to_string(),
            Type::Duration => "Duration".to_string(),
            Type::Array(e, Some(n)) => format!("{}[{n}]", e.name()),
            Type::Array(e, None) => format!("{}[]", e.name()),
            Type::Record(r) => r.name.clone(),
            Type::Union(u) => u.name.clone(),
            Type::Periph(p) => p.clone(),
            Type::Void => "()".to_string(),
            Type::Error => "<错误>".to_string(),
        }
    }

    /// 声明序查找记录字段。
    pub fn field(&self, name: &str) -> Option<&Type> {
        match self {
            Type::Record(r) => r.fields.iter().find(|(n, _)| n == name).map(|(_, t)| t),
            _ => None,
        }
    }

    /// 联合的变体名列表。
    pub fn variant_names(&self) -> Vec<String> {
        match self {
            Type::Union(u) => u.variants.iter().map(|(n, _)| n.clone()).collect(),
            _ => Vec::new(),
        }
    }

    /// 窄化到目标类型是否合法（[`spec/type-system.md`]§3 的转换表）。
    ///
    /// [`spec/type-system.md`]: ../../spec/type-system.md
    pub fn can_cast_to(&self, target: &Type) -> bool {
        match (self, target) {
            (Type::Error, _) | (_, Type::Error) => true,
            (Type::Int(_), Type::Int(_)) => true,
            (Type::Int(_), Type::Float) | (Type::Float, Type::Int(_)) => true,
            (Type::Float, Type::Float) => true,
            (a, b) if a == b => true,
            _ => false,
        }
    }
}
