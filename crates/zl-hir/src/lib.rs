//! zl-hir —— 名字解析、类型检查与语言级静态检查。
//!
//! 设计依据：[`spec/type-system.md`](../../spec/type-system.md) ｜ [`spec/language-semantics.md`](../../spec/language-semantics.md)
//! ｜ 诊断码：[`spec/diagnostics.json`](../../spec/diagnostics.json)
//!
//! 本层直接遍历 CST（不另建降级表示），产出**表达式类型表**与**诊断**；
//! 面向代码生成的降级（typed IR）与 `zl-mir` 一同落地。
//!
//! **P1a 的边界**：外设方法签名需要一个来自 [`spec/stdlib.md`](../../spec/stdlib.md) 的签名表，
//! 尚未接入，因此这类调用一律视为「类型未知」，**不参与检查**（宁可漏报，不误报）。
//!
//! [`spec/stdlib.md`]: ../../spec/stdlib.md

pub mod ty;

use std::collections::HashMap;

use zl_diag::Diagnostic;
use zl_syntax::{Cst, NodeId, SyntaxKind as K, parse_int_literal};
use zl_text::{FileId, Span};

pub use ty::{IntTy, RecordTy, Type, UnionTy};

/// `Buf` 的默认容量（字节）。`Buf(N)` 可以显式给出别的容量。
///
/// 为什么默认 128：一条 `AT+CWJAP="<ssid>","<pwd>"\r\n` 在 SSID 32 + 密码 64 的
/// 上限下是 32+64+20 = 116 字节；128 留了一点余量，又不会让每个缓冲都占一大块 RAM。
pub const BUF_DEFAULT: u32 = 128;

/// `Buf(N)` 的容量上限：一个固定缓冲不该把栈撑爆。
pub const BUF_MAX: u32 = 4096;

/// 顶层符号的种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemKind {
    /// 类型声明。
    Type,
    /// 常量。
    Const,
    /// 状态。
    State,
    /// 函数。
    Fn,
    /// 外设。
    Periph,
    /// 引脚能力。
    Pin,
    /// 周期/延时任务。
    Task,
    /// 事件处理器。
    Event,
    /// 中断服务程序。
    Interrupt,
    /// 测试块。
    Test,
}

/// 一个顶层符号。
#[derive(Debug, Clone)]
pub struct ItemInfo {
    /// 名字（任务/事件/中断/测试没有名字时为空串）。
    pub name: String,
    /// 种类。
    pub kind: ItemKind,
    /// CST 节点。
    pub node: NodeId,
    /// 已知类型（外设、任务等为 `None`）。
    pub ty: Option<Type>,
}

/// 分析结果。
#[derive(Debug, Clone, Default)]
pub struct Analysis {
    /// 顶层符号。
    pub items: Vec<ItemInfo>,
    /// 已检查节点的类型（表达式、模式、**类型表达式**等）。
    pub expr_types: HashMap<NodeId, Type>,
    /// 诊断（已按位置排序）。
    pub diagnostics: Vec<Diagnostic>,
    /// 记录字段的默认值：记录名 → 字段名 → 常量值。
    ///
    /// 存**常量值**而不是 CST 节点：默认值必须是编译期常量（`E3021`），
    /// 而且记录可能在包里声明、在应用里构造 —— 那时节点不属于同一份 CST。
    pub record_defaults: HashMap<String, HashMap<String, ConstDefault>>,
    /// 调试打印绑定（R13）：`Dbg` 外设名 → （串口外设名, 该名字是否是本模块局部声明）。
    ///
    /// `periph dbg: Dbg on console` 的解析结果。**必须显式绑定**（不隐式猜）：
    /// 目标必须是本模块或导入包里声明过的 `Uart` 族外设，否则报 `E2006`。
    pub debug_bindings: Vec<(String, String, bool)>,
    /// **编译期可求值的 `str` 表达式** → 字节序列。
    ///
    /// 只登记字面量 / 常量引用 / `++` 折叠结果；局部变量与形参是运行期视图，不在这里
    /// （它们没有"编译期值"）。`++` 的折叠由 HIR 完成，MIR 只负责把这份字节变成静态数组 ——
    /// 两边各算一遍必然会漂移（转义表、UTF-8 校验、常量查找都在 HIR）。
    pub str_values: HashMap<NodeId, Vec<u8>>,
    /// **跨包外设 `bind` 的解析结果**（task-50：`bind board.led1 = FakeGpio()`）。
    ///
    /// 为什么由 HIR 记录、而不是让 MIR 自己查导出表：导出表在 HIR 里
    ///（`ModuleInput` 的导入导出 + 依赖包的 `Export::Periph`），MIR 只拿到降级输入里的
    /// `imports`（别名 → C 符号前缀），看不到"这个包导出过哪些外设、种类是什么"。
    /// HIR 在 `bind` 处本来就要解析一遍（做族校验），把 `(别名, 外设名) → 种类` 交给 MIR，
    /// MIR 据此**合成一个替身专用句柄**（跨包外设本来不占运行时句柄）——不重复解析包图。
    pub cross_binds: Vec<CrossBind>,
    /// **双引脚种类**（`spec/stdlib.json` 的 `kinds[].pins == 2`，今天只有 `PwmPair`）的
    /// **第二根脚**（periph 体内 `pin_b = chip.gpio5`）：periph 名 → （端口字母, 位号）。
    ///
    /// 为什么不放进 `ProjectAnalysis::bindings`：那份绑定表的元组形状被
    /// `crates/zl/src/main.rs` 按 5 元组解构（主引脚），改形状会破坏驱动；第二根脚只给
    /// MIR 用，而 MIR 的 `UnitInput.hir` 就是本结构 ⇒ 从这里取最省。
    pub pair_pins: HashMap<String, (char, u8)>,
}

/// **跨包外设的解析结果**（task-50 的 bind 替身 + task-52 的生产驱动共用；
/// 见 [`Analysis::cross_binds`]）。
///
/// 记录时机：HIR 在两种地方解析到 `别名.外设` 就登记一条（按 `(alias, name)` 去重）——
/// ① `bind 别名.外设 = Fake…()` 的左值；② 方法调用 `别名.外设.方法(…)` 的句柄部分。
/// MIR 据此**合成一个运行时句柄**（跨包外设本来不占运行时句柄）：
/// * 只被 `bind` 用到 ⇒ `pin: None` 的替身专用句柄（真机固件里没有引脚初始化）；
/// * 被生产代码用到 ⇒ 用这里的 `pin`/`active_low`/`open_drain` 合成**带引脚的真外设**
///   （真机固件按普通 `periph` 一样初始化，见 `zl_cgen` 的 `zl_pins[]`/`zl_kind_flags`）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrossBind {
    /// 导入别名（`board`）。
    pub alias: String,
    /// 被导入包导出的外设名（`led1`）。
    pub name: String,
    /// 该外设的种类路径（`Gpio.Output`）——MIR 合成句柄时要用（方法表/族判定）。
    pub kind: String,
    /// 导出时已解析好的**引脚绑定**（`on chip.pc13` → `('C', 13)`）；
    /// `None` = 板级包自己的 `pub periph` 没有引脚绑定（或绑定链未解析到）。
    pub pin: Option<(char, u8)>,
    /// 低电平有效（板级包 `pub periph led1: Gpio.Output(active_low = true)` 继承来的）。
    pub active_low: bool,
    /// 开漏输出（同上，随绑定链继承）。
    pub open_drain: bool,
}

/// 字段默认值的常量形式（`spec/type-system.md`：默认值必须是编译期常量）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConstDefault {
    /// 布尔字面量。
    Bool(bool),
    /// 整数字面量（可带一元负号）。
    Int(i128),
}

impl Analysis {
    /// 某个 CST 节点的类型。
    pub fn type_of(&self, node: NodeId) -> Option<&Type> {
        self.expr_types.get(&node)
    }
}

/// 分析一个已解析的文件。
pub fn analyze(file: FileId, src: &str, cst: &Cst) -> Analysis {
    let mut c = Checker::new(file, src, cst);
    c.run();
    Analysis {
        items: c.items,
        expr_types: c.types,
        diagnostics: c.diagnostics,
        record_defaults: c.record_defaults,
        debug_bindings: c.debug_bindings,
        str_values: c.str_values,
        cross_binds: c.cross_binds,
        pair_pins: c.pair_pins,
    }
}

/// 一次引脚绑定解析的结果。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Binding {
    /// 被绑定项的种类（板级包导出时给出）。
    kind: Option<String>,
    /// 物理引脚。
    pin: Option<ChipPinInfo>,
    /// 低电平有效（沿绑定链继承）。
    active_low: bool,
    /// 开漏输出（`Gpio.Output(open_drain = true)` / `Gpio.OpenDrain`，沿绑定链继承）。
    open_drain: bool,
}

/// 芯片包里的一个引脚（由 `zl-pkg` 的 `Chip` 转换而来，避免层次依赖）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChipPinInfo {
    /// 端口字母。
    pub port: char,
    /// 位号。
    pub bit: u8,
    /// 可用能力（`Gpio.Output` 等）。
    pub caps: Vec<String>,
}

/// 芯片包信息（绑定解析用）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChipInfo {
    /// 包名（`st/stm32f103c8t6`）。
    pub package: String,
    /// 引脚表。
    pub pins: HashMap<String, ChipPinInfo>,
    /// 该芯片的中断向量名（来自芯片包的 `interrupts.h`）。
    ///
    /// **为空表示"这份芯片包没有声明向量表"** —— 那时不校验（不猜），
    /// 而不是把所有中断都当成错的。
    pub interrupts: Vec<String>,
}

impl ChipInfo {
    /// 按引脚名取。
    pub fn pin(&self, name: &str) -> Option<&ChipPinInfo> {
        self.pins.get(name)
    }
}

/// 一个模块的输入（项目分析用）。
pub struct ModuleInput<'a> {
    /// 包路径（根模块为 manifest 的包名）。
    pub package: &'a str,
    /// C 符号前缀（根模块为空）：本模块声明的**类型名**也带此前缀，避免跨包同名冲突。
    pub prefix: &'a str,
    /// 该模块的源码。
    pub src: &'a str,
    /// 该模块的 CST。
    pub cst: &'a Cst,
    /// 是否是应用（根）模块。
    pub is_root: bool,
    /// 芯片包信息（有则做绑定解析与引脚能力检查）。
    pub chip: Option<&'a ChipInfo>,
    /// `import` 别名 → 被导入模块的身份（由包解析器给出，路径式导入也能对齐）。
    ///
    /// 为空时退回从源码文本提取（单文件分析与单元测试用）。
    pub import_aliases: &'a [(String, String)],
    /// **debug 档**吗（`zl build` 不带 `--release` 时为真）。
    ///
    /// release 档里调试打印（`dbg.*`）的实参**不做未解析名检查**：那些语句在降级阶段
    /// 被整段剔除（零体积零开销），而调试语句里引用的状态字段/变量本来就可能只为调试存在。
    /// 两档都检查的话，release 会因为"调试用的临时量"报错 —— 用户只能删掉调试语句，
    /// 那不是"编译期开关"该有的样子。debug 档里调试语句**照常全量检查**（不静默）。
    pub debug: bool,
}

/// 一个模块对外可见的项。
#[derive(Debug, Clone)]
pub enum Export {
    /// `pub const`（类型在第二遍后填充）。
    Const(Type),
    /// `pub fn`
    Fn {
        /// 形参类型。
        params: Vec<Type>,
        /// 返回类型。
        ret: Type,
        /// 每个形参是不是 `inout`（跨模块调用也要做别名检查）。
        inout: Vec<bool>,
    },
    /// `pub periph`：种类路径 + 已解析的引脚绑定 + 极性。
    Periph {
        /// 种类路径（`Gpio.Output`）。
        kind: String,
        /// 绑定的引脚（`on chip.pc13` 解析结果）。
        pin: Option<ChipPinInfo>,
        /// 低电平有效（`Gpio.Output(active_low = true)`）；随绑定链继承给应用。
        active_low: bool,
        /// 开漏输出（`Gpio.Output(open_drain = true)`）；随绑定链继承给应用。
        open_drain: bool,
    },
    /// `pub pin`
    Pin(String),
    /// `pub type`（解析后的类型；名字已带模块前缀）
    Type(Type),
}

/// 一个模块的导出表。
#[derive(Debug, Clone, Default)]
pub struct ModuleExports {
    /// `pub` 项。
    pub public: HashMap<String, Export>,
    /// 非 `pub` 项的名字（用于把 `E2001` 区分成 `E2003`）。
    pub private: Vec<String>,
    /// `pub` 类型的变体名 → 联合类型名（导入方据此解析裸变体）。
    pub variants: HashMap<String, String>,
    /// `pub const <名字>: str = …` 的**字节值**（导入方折叠 `++` / 生成静态数组时要）。
    ///
    /// 类型表里只有 `Type::Str`，它说明不了"是哪几个字节"；字符串常量的值必须跟着
    /// 导出表一起走，否则跨包引用只能退化成运行期视图（`++` 也就折不了）。
    pub str_consts: HashMap<String, Vec<u8>>,
}

/// 一条引脚绑定：`(periph 名, 端口字母, 位, 低电平有效, 开漏输出)`。
///
/// 单列成类型别名是给 clippy 的 `type_complexity` 一个名字，也方便阅读 —— 五个字段里
/// 后两个都是**电气形态**（极性 / 开漏），不是"顺手加上去的布尔"。
pub type PinBinding = (String, char, u8, bool, bool);

/// 项目级分析（模块按依赖拓扑序：被依赖者在前，根在最后）。
#[derive(Debug, Clone, Default)]
pub struct ProjectAnalysis {
    /// 每个模块的分析结果（与输入同序）。
    pub modules: Vec<Analysis>,
    /// 每个模块的导出表（与输入同序）。
    pub exports: Vec<ModuleExports>,
    /// 全部模块的诊断。
    pub diagnostics: Vec<Diagnostic>,
    /// 每个模块的引脚绑定（供代码生成）：periph 名 → （端口, 位, 低电平有效, 开漏）。
    pub bindings: Vec<Vec<PinBinding>>,
}

/// 分析一个项目的多个模块。
///
/// 依赖必须**先于**使用者出现在 `inputs` 里（模块图的拓扑序由 `zl-pkg` 保证）。
pub fn analyze_project(inputs: &[ModuleInput<'_>]) -> ProjectAnalysis {
    let mut out = ProjectAnalysis::default();
    let mut by_package: HashMap<String, usize> = HashMap::new();
    for (i, input) in inputs.iter().enumerate() {
        // 该模块的导入别名 → 导出表
        let mut imports: HashMap<String, ModuleExports> = HashMap::new();
        let mut import_packages: HashMap<String, String> = HashMap::new();
        let declared: Vec<(String, String)> = if input.import_aliases.is_empty() {
            collect_imports(input.cst, input.src)
        } else {
            input.import_aliases.to_vec()
        };
        for (alias, pkg) in declared {
            import_packages.insert(alias.clone(), pkg.clone());
            if let Some(idx) = by_package.get(&pkg) {
                imports.insert(alias, out.exports[*idx].clone());
            }
        }
        let file = FileId(i as u32);
        let mut c = Checker::new(file, input.src, input.cst);
        for m in imports.values() {
            for (vn, un) in &m.variants {
                c.variants.entry(vn.clone()).or_insert(un.clone());
            }
            for e in m.public.values() {
                if let Export::Type(t) = e {
                    if let Type::Union(u) = t {
                        c.imported_types.insert(u.name.clone(), t.clone());
                    } else if let Type::Record(r) = t {
                        c.imported_types.insert(r.name.clone(), t.clone());
                    }
                }
            }
        }
        c.imports = imports;
        c.import_packages = import_packages;
        c.chip = input.chip.cloned();
        c.is_root = input.is_root;
        c.prefix = input.prefix.to_string();
        c.debug = input.debug;
        // 工程级分析：有包图，别名解析不到就是真错误（见 `resolve_binding` 第 3 步）。
        c.project = true;
        c.run();
        // 导出 `pub` 类型时填上解析后的类型与它的变体索引
        let pub_types: Vec<String> = c
            .module_exports
            .public
            .iter()
            .filter(|(_, e)| matches!(e, Export::Type(_)))
            .map(|(n, _)| n.clone())
            .collect();
        for name in &pub_types {
            let ty = c.resolve_type_named(name);
            c.module_exports
                .public
                .insert(name.clone(), Export::Type(ty));
        }
        // 导出 `pub periph` 时解析绑定链（`on chip.pc13` → 端口/位）
        let pub_periphs: Vec<String> = c
            .module_exports
            .public
            .iter()
            .filter(|(_, e)| matches!(e, Export::Periph { .. }))
            .map(|(n, _)| n.clone())
            .collect();
        for name in &pub_periphs {
            if let Some(node) = c.decl_node_of(name) {
                let target = c.periph_target(node);
                let (pin, inherited, inherited_od) = match target {
                    Some(t) => {
                        // 元组写法（`on (a, b)`）的导出属性按**主脚**取；
                        // 第二根脚（`pair_pins`）不进 `Export::Periph`（它只描述单引脚能力）。
                        let t = c.main_pin_node(t);
                        let path = c.path_names(t);
                        // 这一遍只为**取出**已解析的绑定：同一个 periph 节点在
                        // `c.run()` 里已经查过（绑定链 + 能力 + 重复引脚），诊断不能
                        // 再报一次 —— 否则一条 `E2001` 会在输出里出现两遍（实测踩到）。
                        let before = c.diagnostics.len();
                        let b = c.resolve_binding(&path, t);
                        c.diagnostics.truncate(before);
                        (b.pin, b.active_low, b.open_drain)
                    }
                    None => (None, false, false),
                };
                // 本模块自己声明的极性/开漏优先；否则继承绑定链上游（板级包）的
                let own = c.setting_is_true(node, "active_low");
                let own_od = c.setting_is_true(node, "open_drain");
                if let Some(Export::Periph { kind, .. }) =
                    c.module_exports.public.get(name).cloned()
                {
                    c.module_exports.public.insert(
                        name.clone(),
                        Export::Periph {
                            kind,
                            pin,
                            active_low: own || inherited,
                            open_drain: own_od || inherited_od,
                        },
                    );
                }
            }
        }
        let mut variants = HashMap::new();
        for (vn, un) in &c.variants {
            let bare = un.strip_prefix(&c.prefix).unwrap_or(un);
            if pub_types.iter().any(|n| n == bare) {
                variants.insert(vn.clone(), un.clone());
            }
        }
        c.module_exports.variants = variants;
        // `pub const <名字>: str = …`：把**字节值**也导出（MIR 在导入方要折叠/发静态数组）
        let pub_str: Vec<(String, Vec<u8>)> = c
            .module_exports
            .public
            .iter()
            .filter(|(_, e)| matches!(e, Export::Const(Type::Str)))
            .filter_map(|(n, _)| c.str_consts.get(n).map(|v| (n.clone(), v.clone())))
            .collect();
        for (n, v) in pub_str {
            c.module_exports.str_consts.insert(n, v);
        }
        let exports = c.module_exports.clone();
        out.modules.push(Analysis {
            items: c.items,
            expr_types: c.types,
            diagnostics: c.diagnostics,
            record_defaults: c.record_defaults,
            debug_bindings: c.debug_bindings.clone(),
            str_values: c.str_values,
            cross_binds: c.cross_binds.clone(),
            pair_pins: c.pair_pins.clone(),
        });
        out.exports.push(exports);
        let binds: Vec<PinBinding> = c
            .pin_bindings
            .iter()
            .map(|(n, (p, b), inv, od)| (n.clone(), *p, *b, *inv, *od))
            .collect();
        out.bindings.push(binds);
        by_package.insert(input.package.to_string(), i);
    }
    for m in &out.modules {
        out.diagnostics.extend(m.diagnostics.iter().cloned());
    }
    out.diagnostics
        .sort_by_key(|d| d.spans().first().map(|s| (s.file.0, s.start, s.end)));
    out
}

/// 收集一个模块的 `import "包" as 别名`（按出现序）。
pub fn imports_of(cst: &Cst, src: &str) -> Vec<(String, String)> {
    collect_imports(cst, src)
}

fn collect_imports(cst: &Cst, src: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for item in cst.node_children(cst.root()) {
        if cst.kind(item) != K::ImportDecl {
            continue;
        }
        let pkg = cst
            .token_children(item)
            .find(|t| t.kind == K::Str)
            .map(|t| t.text(src).trim_matches('"').to_string());
        let alias = cst
            .token_children(item)
            .skip_while(|t| t.kind != K::KwAs)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(src).to_string());
        if let (Some(pkg), Some(alias)) = (pkg, alias) {
            out.push((alias, pkg));
        }
    }
    out
}

/// 并发上下文（`main` 或某个中断）。
#[derive(Debug, Clone)]
struct Ctx {
    /// 展示名。
    name: String,
    /// 优先级（`main` 用 `u8::MAX`；数值越小优先级越高）。
    priority: u8,
    /// 该上下文包含的 CST 节点（`main` 是全部任务/处理器；中断是其声明）。
    nodes: Vec<NodeId>,
    /// 是否是 `main` 上下文。
    main: bool,
}

/// 两个上下文是否可能互相抢占（同优先级中断不会互相嵌套）。
fn contexts_preemptible(a: &Ctx, b: &Ctx) -> bool {
    match (a.main, b.main) {
        (true, true) => false,
        (true, false) | (false, true) => true,
        (false, false) => a.priority != b.priority,
    }
}

#[derive(Clone)]
enum Global {
    Type,
    Const(Type),
    Fn {
        params: Vec<Type>,
        ret: Type,
        /// 每个形参是不是 `inout`（可写引用）。调用点靠它做别名检查。
        inout: Vec<bool>,
    },
    State,
    Periph(String),
    Pin(String),
    /// 导入的包命名空间（如 `chip`、`board`、`modbus`）。
    Namespace,
}

struct Checker<'a> {
    /// 未声明 `state` 只报一次（避免每个字段访问都刷屏）。
    reported_missing_state: bool,
    /// 是否已经声明过 `state`（单例检查）。
    state_declared: bool,
    src: &'a str,
    cst: &'a Cst,
    globals: HashMap<String, Global>,
    type_decls: HashMap<String, NodeId>,
    type_cache: HashMap<String, Type>,
    resolving: Vec<String>,
    variants: HashMap<String, String>,
    /// 是否正在分析 `test` 块体。
    ///
    /// 用途：`bind` / `step` 都**只允许出现在 test 块里**（spec/stdlib.md §1）——
    /// 以前没人查：`step` 会一直漏到 C 编译器（报 `zl_step_ms` 未声明，离真因很远），
    /// `bind` 更糟 —— 它**静默生效**，把生产外设悄悄换成了替身。
    in_test: bool,
    /// 变体名 → **解析好的联合类型**（本模块自用）。
    ///
    /// 为什么要两份：`variants` 里存的是**带模块前缀**的联合体名（跨模块用得上，
    /// 见 `imported_types`），而 `type_decls` 的键是**裸名**。根模块前缀为空，
    /// 两者恰好相同 —— 于是依赖包里由变体名反查联合体就一直失败（S8）。
    variant_types: HashMap<String, Type>,
    scopes: Vec<HashMap<String, Type>>,
    /// 导入别名 → 被导入模块的导出表。
    imports: HashMap<String, ModuleExports>,
    /// 本模块的导出表（`pub` 项）。
    module_exports: ModuleExports,
    /// 本模块声明了 `pub` 的项（第二遍填类型用）。
    pub_items: Vec<String>,
    /// 是否是应用（根）模块（`state` 只能声明在根模块）。
    is_root: bool,
    /// 本模块的符号前缀（类型名后缀用）。
    prefix: String,
    /// 被导入模块的 `pub` 类型（限定名 → 类型），裸变体回落用。
    imported_types: HashMap<String, Type>,
    /// 芯片包信息（绑定解析）。
    chip: Option<ChipInfo>,
    /// 别名 → 包名（判断哪个别名指向芯片包）。
    import_packages: HashMap<String, String>,
    /// 已占用的引脚（E9011）：名字 → （端口, 位, 低电平有效）。
    pin_bindings: Vec<(String, (char, u8), bool, bool)>,
    /// 抑制未解析引用：外设参数与设置里的名字由芯片包/板级包/stdlib 解析，
    /// 本层看不到，因此不报 `E2001`（宁可漏报，不误报）。
    suppress_unresolved: bool,
    items: Vec<ItemInfo>,
    types: HashMap<NodeId, Type>,
    diagnostics: Vec<Diagnostic>,
    /// 记录字段默认值（记录名 → 字段 → 常量），构造时用来补齐。
    record_defaults: HashMap<String, HashMap<String, ConstDefault>>,
    /// 当前循环嵌套深度（`break` / `continue` 只允许出现在循环体内）。
    loop_depth: usize,
    /// 当前函数的**只读形参**（数组形参）。
    ///
    /// 只读是关键：正因为被调方写不了，才不需要别名分析。
    readonly_params: std::collections::HashSet<String>,
    /// debug 档吗（release 档不检查 `dbg.*` 的实参 —— 那些语句会被整段剔除）。
    debug: bool,
    /// 跨包外设 `bind` 的解析结果（task-50；见 [`Analysis::cross_binds`]）。
    cross_binds: Vec<CrossBind>,
    /// **编译期可确定的整数常量值**（本模块的 `const NAME: uN = <整数字面量>`）。
    ///
    /// 用途（task-65）：`as` 宽→窄 + 常量操作数时，在**编译期**就报 `E4001`
    ///（`spec/type-system.md §3`："`E4001` 覆盖常量情形"），不必等到运行期才 trap。
    /// 只收**直接字面量/负字面量/引用本模块已登记常量**这几种可确定情形；
    /// 复杂表达式（`A + 1` 等常量折叠）不做 —— 那会走到运行期检查，报告里登记边界。
    const_ints: HashMap<String, i128>,
    /// **已注册的 `on <外设>.<事件>` 处理器**（task-136）：每个 (handle, event) 只允许一个。
    ///
    /// 为什么要 HIR 挡：MIR 的 `Program.handlers` 是 `Vec`、C 后端 `emit_events()` 会为每个
    /// handler 生成函数并在 tick 里都轮询 ⇒ 两个 `on bus.frame` 会**都被调用**（事件被处理
    /// 两遍、难察觉）。事件是"每个外设每个事件一个处理器"的语义，重复必须点名。
    /// 存首次注册的 span（诊断里指出"已在哪里注册"）。
    event_handlers: Vec<(String, String, zl_text::Span)>,
    /// 正在检查 `dbg.*` 的**标签字面量**（调试打印承诺逐字节，不要求 UTF-8）。
    ///
    /// 与 `in_dbg_args` 分开：后者只关掉 release 档的"未解析名"报错，debug 档仍要查；
    /// 这里只关掉 `str` 字面量的 **UTF-8 校验**（`"\xFF"` 作为调试标签是合法的）。
    in_dbg_label: bool,
    /// 正在检查的 `dbg.*` 实参**且当前是 release 档**（此时"未解析名"不报错）。
    ///
    /// 取值由 `variadic_args_ty` 按 `self.debug` 定：debug 档恒为假 ⇒ 实参照常全量检查。
    in_dbg_args: bool,
    /// 调试打印绑定：`Dbg` 外设名 → （串口外设名, 是否本模块局部）。
    debug_bindings: Vec<(String, String, bool)>,
    /// 这是**工程级**分析吗（`analyze_project`：有包图可查）。
    ///
    /// 单模块入口 [`analyze`] 只有一个文件的源码，**看不到别的包**：`on board.led1`
    /// 在这一层本来就解析不到。所以「别名解析不到 ⇒ 报错」只在工程级成立；
    /// 单模块层沿用「宁可漏报，不误报」（与 `suppress_unresolved` 同一条规矩）。
    project: bool,
    /// 本模块的 `const <名字>: str = …` 字节值（MIR 导出/折叠用）。
    str_consts: HashMap<String, Vec<u8>>,
    /// 编译期可求值的 `str` 表达式 → 字节（见 [`Analysis::str_values`]）。
    str_values: HashMap<NodeId, Vec<u8>>,
    /// 双引脚种类（`pins == 2`）的第二根脚：periph 名 → （端口字母, 位号）。
    pair_pins: HashMap<String, (char, u8)>,
}

impl<'a> Checker<'a> {
    fn new(_file: FileId, src: &'a str, cst: &'a Cst) -> Self {
        // 内建函数表来自 spec/stdlib.json（zl-spec）；`ctx` 返回类型按"未知"处理
        let mut globals: HashMap<String, Global> = HashMap::new();
        for f in zl_spec::BUILTINS {
            let params = f.params.iter().map(|p| std_ty(*p)).collect();
            globals.insert(
                f.name.to_string(),
                Global::Fn {
                    params,
                    ret: std_ty(f.ret),
                    inout: Vec::new(),
                },
            );
        }
        Self {
            src,
            cst,
            globals,
            type_decls: HashMap::new(),
            type_cache: HashMap::new(),
            resolving: Vec::new(),
            variants: HashMap::new(),
            variant_types: HashMap::new(),
            in_test: false,
            imports: HashMap::new(),
            module_exports: ModuleExports::default(),
            pub_items: Vec::new(),
            is_root: true,
            prefix: String::new(),
            imported_types: HashMap::new(),
            chip: None,
            import_packages: HashMap::new(),
            pin_bindings: Vec::new(),
            scopes: Vec::new(),
            reported_missing_state: false,
            state_declared: false,
            suppress_unresolved: false,
            items: Vec::new(),
            types: HashMap::new(),
            diagnostics: Vec::new(),
            record_defaults: HashMap::new(),
            loop_depth: 0,
            readonly_params: std::collections::HashSet::new(),
            debug: true,
            in_dbg_label: false,
            in_dbg_args: false,
            debug_bindings: Vec::new(),
            project: false,
            str_consts: HashMap::new(),
            str_values: HashMap::new(),
            cross_binds: Vec::new(),
            pair_pins: HashMap::new(),
            const_ints: HashMap::new(),
            event_handlers: Vec::new(),
        }
    }

    // ── 小工具 ──────────────────────────────────────────────────────────

    fn span(&self, node: NodeId) -> Span {
        self.cst.span(node)
    }

    fn token_text(&self, node: NodeId, kind: K) -> Option<&'a str> {
        self.cst
            .token_children(node)
            .find(|t| t.kind == kind)
            .map(|t| t.text(self.src))
    }

    /// 路径段：`state.lux` 里的 `state` 是**保留字**，所以不能只收 Ident。
    fn path_names(&self, node: NodeId) -> Vec<&'a str> {
        self.cst
            .token_children(node)
            .filter(|t| matches!(t.kind, K::Ident | K::KwState))
            .map(|t| t.text(self.src))
            .collect()
    }

    /// `bind` 的左值路径：单名（`led`）或跨包路径（`board.led1`，task-50）。
    ///
    /// 单名时 CST 里是裸 `Ident` token（保持旧形状，HIR/MIR 的既有读法不变）；
    /// 写了 `.` 时解析器给一个 `NameRef` 节点 —— 与普通表达式路径同一形状。
    fn bind_lhs(&self, st: NodeId) -> Vec<String> {
        if let Some(n) = self.cst.node_children(st).next()
            && self.cst.kind(n) == K::NameRef
        {
            return self.path_names(n).into_iter().map(str::to_string).collect();
        }
        self.decl_names(st, &["bind"])
            .into_iter()
            .map(str::to_string)
            .collect()
    }

    /// 登记一条**跨包外设引用**（按 `(别名, 外设名)` 去重；task-50/52）。
    ///
    /// 属性来自导入包的 `Export::Periph`（HIR 在工程级分析里已把绑定链解析成引脚/极性），
    /// MIR 拿到后据此合成句柄：`bind` 用 ⇒ 替身句柄；生产驱动 ⇒ 带引脚的真外设。
    fn record_cross_periph(
        &mut self,
        alias: &str,
        name: &str,
        kind: &str,
        pin: Option<(char, u8)>,
        active_low: bool,
        open_drain: bool,
    ) {
        if self
            .cross_binds
            .iter()
            .any(|b| b.alias == alias && b.name == name)
        {
            return;
        }
        self.cross_binds.push(CrossBind {
            alias: alias.to_string(),
            name: name.to_string(),
            kind: kind.to_string(),
            pin,
            active_low,
            open_drain,
        });
    }

    /// 声明名：跳过上下文关键字（`bind` / `in` / `inout` 都是 Ident）。
    fn decl_names(&self, node: NodeId, skip: &[&str]) -> Vec<&'a str> {
        self.idents(node)
            .into_iter()
            .filter(|n| !skip.contains(n))
            .collect()
    }

    fn idents(&self, node: NodeId) -> Vec<&'a str> {
        self.cst
            .token_children(node)
            .filter(|t| t.kind == K::Ident)
            .map(|t| t.text(self.src))
            .collect()
    }

    /// 记录一个节点的类型并返回它（供下游查询）。
    fn record(&mut self, node: NodeId, ty: Type) -> Type {
        self.types.insert(node, ty.clone());
        ty
    }

    fn diag(&mut self, code: &'static str, span: Span, args: &[(&str, String)]) {
        let mut d = Diagnostic::new(code).span(span);
        for (k, v) in args {
            d = d.arg(k, v);
        }
        self.diagnostics.push(d);
    }

    /// 期望类型与实际类型不符时报 `E3001`（任一为「错误/未知」则跳过）。
    fn expect_type(&mut self, span: Span, expected: &Type, actual: &Type) {
        if expected.is_error() || actual.is_error() || expected == actual {
            return;
        }
        // **替身句柄可以传给「它替换的能力族」的形参**（决策 1 路线 A × 语言级替身）。
        //
        // `bind console = FakeUart(rx = […])` 之后 `console` 的类型是 `FakeUart`，而驱动包的
        // 形参声明是 `Uart`：运行期就是**同一个句柄值**（C 侧一个枚举），替身也已在
        // `zl_spec::also` 里声明"我替换的就是 Uart 族"。少了这条，所有"驱动包收句柄 +
        // 替身注入回包"的宿主档测试都会在这里红 —— 协议驱动于是只能断言"能编译"
        // （弱断言），看不出解析到底对不对。反向（`FakeUart` → `Gpio.Output`）仍然报错。
        //
        // **判据必须限定在替身上**（`is_fake`）：`also` 链只描述"测试替身替换哪个族"
        // （2026-10-18 撤掉了 `Gpio` 借 `Timer` 的跨族共用，见 `zl_spec::also`）。
        // 那是"方法解析 / 替身归属"的关系，不是"类型相容"的关系：`Gpio` 的值**不许**
        // 因此传给 `Timer` 形参（`fn f(t: Timer)` 收一个 LED 句柄是实打实的错）。
        if let (Type::Periph(e), Type::Periph(a)) = (expected, actual) {
            let ef = e.split('.').next().unwrap_or(e.as_str());
            let af = a.split('.').next().unwrap_or(a.as_str());
            if zl_spec::is_fake(af) && zl_spec::also(af).contains(&ef) {
                return;
            }
        }
        self.diag(
            "E3001",
            span,
            &[("expected", expected.name()), ("actual", actual.name())],
        );
    }

    // ── 入口 ────────────────────────────────────────────────────────────

    fn run(&mut self) {
        self.collect_items();
        self.build_variant_index();
        self.check_bodies();
        self.check_data_races();
        self.check_call_graph();
        self.diagnostics
            .sort_by_key(|d| d.spans().first().map(|s| (s.start, s.end)));
    }

    /// 调用图检查（[`docs/04`](../../docs/04-语义规范.md)§2）与有界约束（[`docs/05`](../../docs/05-外设与协议.md)§4）：
    ///
    /// - 调用图有环 → `E7001`（禁递归，换取"栈上界可静态计算"）
    /// - 从任务/中断/处理器可达的代码里出现 `loop` / `while` → `E9207`（无静态上界）
    fn check_call_graph(&mut self) {
        let fns: Vec<(String, NodeId)> = self
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::Fn && !i.name.is_empty())
            .map(|i| (i.name.clone(), i.node))
            .collect();
        let names: Vec<String> = fns.iter().map(|(n, _)| n.clone()).collect();
        // 用户函数 → 它调用的用户函数
        let mut edges: HashMap<String, Vec<(String, Span)>> = HashMap::new();
        for (name, node) in &fns {
            let mut calls = Vec::new();
            if let Some(body) = self.cst.child_of_kind(*node, K::Block) {
                self.collect_calls(body, &names, &mut calls);
            }
            edges.insert(name.clone(), calls);
        }
        // 1) 环检测（三色 DFS）
        let mut color: HashMap<String, u8> = names.iter().map(|n| (n.clone(), 0u8)).collect();
        let mut stack: Vec<String> = Vec::new();
        let mut reported: Vec<String> = Vec::new();
        for (name, _) in &fns {
            self.detect_cycle(name, &edges, &mut color, &mut stack, &mut reported);
        }
        // 2) 有界约束：从任务/中断/处理器出发可达的代码不得有无界循环
        let roots: Vec<(String, NodeId)> = self
            .items
            .iter()
            .filter(|i| {
                matches!(
                    i.kind,
                    ItemKind::Task | ItemKind::Event | ItemKind::Interrupt
                )
            })
            .map(|i| (self.root_label(i), i.node))
            .collect();
        let mut reachable: Vec<String> = Vec::new();
        let mut queue: Vec<String> = Vec::new();
        for (label, node) in &roots {
            self.report_unbounded(*node, label);
            let mut calls = Vec::new();
            self.collect_calls(*node, &names, &mut calls);
            for (callee, _) in calls {
                if !queue.contains(&callee) {
                    queue.push(callee);
                }
            }
        }
        while let Some(name) = queue.pop() {
            if reachable.contains(&name) {
                continue;
            }
            reachable.push(name.clone());
            let label = format!("被 `{name}` 调用");
            if let Some((_, node)) = fns.iter().find(|(n, _)| *n == name) {
                self.report_unbounded(*node, &label);
            }
            for (callee, _) in edges.get(&name).cloned().unwrap_or_default() {
                if !reachable.contains(&callee) && !queue.contains(&callee) {
                    queue.push(callee);
                }
            }
        }
    }

    /// 上下文的可读名字（诊断用）。
    fn root_label(&self, it: &ItemInfo) -> String {
        match it.kind {
            ItemKind::Interrupt => format!("interrupt {}", it.name),
            ItemKind::Event => "on stall 处理器".to_string(),
            _ => match self.token_text(it.node, K::Duration) {
                Some(d) => format!("every/after {d}"),
                None => "任务".to_string(),
            },
        }
    }

    /// 收集子树里对**用户函数**的调用。
    fn collect_calls(&self, node: NodeId, names: &[String], out: &mut Vec<(String, Span)>) {
        if self.cst.kind(node) == K::CallExpr {
            if let Some(callee) = self.cst.node_children(node).next() {
                let path = self.path_names(callee);
                if path.len() == 1 && names.iter().any(|n| n == path[0]) {
                    out.push((path[0].to_string(), self.span(callee)));
                }
            }
        }
        for child in self.cst.node_children(node) {
            self.collect_calls(child, names, out);
        }
    }

    /// 三色 DFS 找环；每条环只报一次。
    fn detect_cycle(
        &mut self,
        name: &str,
        edges: &HashMap<String, Vec<(String, Span)>>,
        color: &mut HashMap<String, u8>,
        stack: &mut Vec<String>,
        reported: &mut Vec<String>,
    ) {
        if color.get(name).copied().unwrap_or(0) == 2 {
            return;
        }
        color.insert(name.to_string(), 1);
        stack.push(name.to_string());
        for (callee, span) in edges.get(name).cloned().unwrap_or_default() {
            match color.get(&callee).copied().unwrap_or(0) {
                1 => {
                    let path: Vec<String> = stack
                        .iter()
                        .skip_while(|n| **n != callee)
                        .cloned()
                        .collect();
                    let key = path.join("->");
                    if !reported.contains(&key) {
                        reported.push(key);
                        let note = format!(
                            "调用环：{} → {}（禁止递归，换取栈上界可静态计算）",
                            path.join(" → "),
                            callee
                        );
                        let d = Diagnostic::new("E7001").span(span).note(note);
                        self.diagnostics.push(d);
                    }
                }
                0 => self.detect_cycle(&callee, edges, color, stack, reported),
                _ => {}
            }
        }
        stack.pop();
        color.insert(name.to_string(), 2);
    }

    /// 子树里的无界循环（`loop` / `while`）→ `E9207`。
    fn report_unbounded(&mut self, node: NodeId, label: &str) {
        let mut spans: Vec<(bool, Span)> = Vec::new();
        self.collect_loops(node, &mut spans);
        for (is_loop, span) in spans {
            let what = if is_loop { "loop" } else { "while" };
            let d = Diagnostic::new("E9207").span(span).note(format!(
                "`{what}` 没有静态上界；{label} 要求代码有界（docs/04 §2、docs/05 §4）"
            ));
            self.diagnostics.push(d);
        }
    }

    fn collect_loops(&self, node: NodeId, out: &mut Vec<(bool, Span)>) {
        match self.cst.kind(node) {
            K::LoopStmt => out.push((true, self.span(node))),
            K::WhileStmt => out.push((false, self.span(node))),
            _ => {}
        }
        for child in self.cst.node_children(node) {
            self.collect_loops(child, out);
        }
    }

    /// 并发检查（[`docs/04`](../../docs/04-语义规范.md)§5）：被**可互相抢占**的上下文
    /// 访问的 `state` 字段，若存在冲突（双写，或写+非原子读）且未全部包在 `critical` 内 → `E6001`。
    fn check_data_races(&mut self) {
        let ctxs = self.contexts();
        if ctxs.len() < 2 {
            return;
        }
        // (上下文下标, 字段, 是否写, 是否在 critical 内, 位置)
        let mut accesses: Vec<(usize, String, bool, bool, Span)> = Vec::new();
        for (idx, ctx) in ctxs.iter().enumerate() {
            let mut acc = Vec::new();
            for node in &ctx.nodes {
                self.collect_accesses(*node, false, &mut acc);
            }
            for (field, is_write, in_critical, span) in acc {
                accesses.push((idx, field, is_write, in_critical, span));
            }
        }
        let atomic: HashMap<String, bool> = self.state_atomic_map();
        let mut reported: Vec<(String, usize, usize)> = Vec::new();
        for i in 0..accesses.len() {
            for j in (i + 1)..accesses.len() {
                let (ca, fa, wa, crita, spana) = &accesses[i];
                let (cb, fb, wb, critb, _) = &accesses[j];
                if fa != fb || ca == cb {
                    continue;
                }
                if !contexts_preemptible(&ctxs[*ca], &ctxs[*cb]) {
                    continue;
                }
                let is_atomic = *atomic.get(fa).unwrap_or(&true);
                let conflict = match (wa, wb) {
                    (true, true) => true,
                    (true, false) | (false, true) => !is_atomic,
                    (false, false) => false,
                };
                if !conflict {
                    continue;
                }
                if *crita && *critb {
                    continue;
                }
                let key = (fa.clone(), (*ca).min(*cb), (*ca).max(*cb));
                if reported.contains(&key) {
                    continue;
                }
                reported.push(key);
                let name_a = ctxs[*ca].name.clone();
                let name_b = ctxs[*cb].name.clone();
                self.diag(
                    "E6001",
                    *spana,
                    &[("field", fa.clone()), ("ctxA", name_a), ("ctxB", name_b)],
                );
            }
        }
    }

    /// 上下文表：`main`（任务与 stall 处理器）与各中断。
    fn contexts(&self) -> Vec<Ctx> {
        // main 上下文 = 全部周期任务与 stall 处理器（中断体不属于 main）
        let main_nodes: Vec<NodeId> = self
            .items
            .iter()
            .filter(|i| matches!(i.kind, ItemKind::Task | ItemKind::Event))
            .map(|i| i.node)
            .collect();
        let mut out = vec![Ctx {
            name: "main".to_string(),
            priority: u8::MAX,
            nodes: main_nodes,
            main: true,
        }];
        for it in &self.items {
            if it.kind != ItemKind::Interrupt {
                continue;
            }
            let priority = self
                .cst
                .node_children(it.node)
                .find_map(|n| match self.cst.kind(n) {
                    K::Block => None,
                    _ => self.int_value(n).and_then(|v| u8::try_from(v).ok()),
                });
            out.push(Ctx {
                name: format!("interrupt {}", it.name),
                priority: priority.unwrap_or(0),
                nodes: vec![it.node],
                main: false,
            });
        }
        out
    }

    fn int_value(&self, node: NodeId) -> Option<i128> {
        let text = self.token_text(node, K::Int)?;
        let (v, _) = parse_int_literal(text);
        v
    }

    /// 遍历一个上下文，收集 `state.<字段>` 的访问。
    fn collect_accesses(
        &self,
        node: NodeId,
        in_critical: bool,
        out: &mut Vec<(String, bool, bool, Span)>,
    ) {
        let kind = self.cst.kind(node);
        // 赋值左值：写
        if kind == K::AssignStmt {
            let kids: Vec<NodeId> = self.cst.node_children(node).collect();
            if let Some(lhs) = kids.first() {
                for f in self.state_fields_in(*lhs) {
                    out.push((f, true, in_critical, self.span(*lhs)));
                }
            }
            if let Some(rhs) = kids.last() {
                self.collect_accesses(*rhs, in_critical, out);
            }
            return;
        }
        // `inout state.f` 实参：写
        if kind == K::Arg {
            let is_inout = self
                .cst
                .token_children(node)
                .any(|t| t.kind == K::Ident && matches!(t.text(self.src), "inout" | "in"));
            let write = self
                .cst
                .token_children(node)
                .any(|t| t.kind == K::Ident && t.text(self.src) == "inout");
            let _ = is_inout;
            if let Some(e) = self.cst.node_children(node).last() {
                for f in self.state_fields_in(e) {
                    out.push((f, write, in_critical, self.span(e)));
                }
                self.collect_accesses(e, in_critical, out);
            }
            return;
        }
        let next_critical = in_critical || kind == K::CriticalStmt;
        // 其它节点的 `state.f` 出现：读（赋值左值已在上面的分支处理）
        if kind == K::NameRef || kind == K::MemberExpr {
            for f in self.state_fields_in(node) {
                out.push((f, false, in_critical, self.span(node)));
            }
        }
        for child in self.cst.node_children(node) {
            self.collect_accesses(child, next_critical, out);
        }
    }

    /// 节点里出现的 `state.<字段>` 名字。
    fn state_fields_in(&self, node: NodeId) -> Vec<String> {
        let path = self.path_names(node);
        if path.first().copied() == Some("state") {
            if let Some(f) = path.get(1) {
                return vec![f.to_string()];
            }
        }
        Vec::new()
    }

    /// 字段 → 单次访问是否原子（宽度 ≤ 32 位的标量视为原子）。
    fn state_atomic_map(&self) -> HashMap<String, bool> {
        let mut map = HashMap::new();
        for it in &self.items {
            if it.kind != ItemKind::State {
                continue;
            }
            let Some(rec) = self.cst.child_of_kind(it.node, K::RecordType) else {
                continue;
            };
            for f in self.cst.children_of_kind(rec, K::FieldDecl) {
                let Some(name) = self.idents(f).first().copied() else {
                    continue;
                };
                let ty = self
                    .cst
                    .child_of_kind(f, K::PrimaryType)
                    .and_then(|t| self.types.get(&t).cloned());
                let atomic = match ty {
                    Some(Type::Int(i)) => i.bits() <= 32,
                    Some(Type::Bool) => true,
                    // 联合体整体、数组、u64 等一律非原子
                    _ => false,
                };
                map.insert(name.to_string(), atomic);
            }
        }
        map
    }

    fn collect_items(&mut self) {
        // 预扫描 A：类型名（函数签名与字段可能引用后面声明的类型）
        for item in self.cst.node_children(self.cst.root()) {
            if self.cst.kind(item) != K::TypeDecl {
                continue;
            }
            let Some(name) = self.idents(item).first().copied() else {
                continue;
            };
            if self.globals.contains_key(name) {
                self.diag("E2002", self.span(item), &[("name", name.to_string())]);
                continue;
            }
            self.type_decls.insert(name.to_string(), item);
            self.globals.insert(name.to_string(), Global::Type);
            if self.cst.token_children(item).any(|t| t.kind == K::KwPub) {
                // 占位；分析结束后刷新为解析好的类型
                self.module_exports
                    .public
                    .insert(name.to_string(), Export::Type(Type::Error));
                self.pub_items.push(name.to_string());
            }
        }
        // 预扫描 B：函数签名（允许前向引用；调用图检查也依赖它）
        for item in self.cst.node_children(self.cst.root()) {
            if self.cst.kind(item) != K::FnDecl {
                continue;
            }
            let Some(name) = self.idents(item).first().copied() else {
                continue;
            };
            if self.globals.contains_key(name) {
                self.diag("E2002", self.span(item), &[("name", name.to_string())]);
                continue;
            }
            let ret = self
                .cst
                .child_of_kind(item, K::TypeExpr)
                .map(|t| self.type_from_node(t, None))
                .unwrap_or(Type::Void);
            let mut params = Vec::new();
            let mut inout: Vec<bool> = Vec::new();
            if let Some(list) = self.cst.child_of_kind(item, K::ParamList) {
                for p in self.cst.children_of_kind(list, K::Param) {
                    let pty = match self.cst.child_of_kind(p, K::TypeExpr) {
                        Some(t) => self.type_from_node(t, None),
                        None => Type::Error,
                    };
                    inout.push(self.idents(p).contains(&"inout"));
                    params.push(pty);
                }
            }
            let params_for_export = params.clone();
            self.globals.insert(
                name.to_string(),
                Global::Fn {
                    params,
                    ret: ret.clone(),
                    inout: inout.clone(),
                },
            );
            if self.cst.token_children(item).any(|t| t.kind == K::KwPub) {
                self.module_exports.public.insert(
                    name.to_string(),
                    Export::Fn {
                        params: params_for_export,
                        ret,
                        inout: inout.clone(),
                    },
                );
            }
        }
        for item in self.cst.node_children(self.cst.root()) {
            let name = self.idents(item).first().copied().map(str::to_string);
            let kind = match self.cst.kind(item) {
                K::TypeDecl => ItemKind::Type,
                K::ConstDecl => ItemKind::Const,
                K::StateDecl => ItemKind::State,
                K::FnDecl => ItemKind::Fn,
                K::PeriphDecl => ItemKind::Periph,
                K::PinDecl => ItemKind::Pin,
                K::EveryTask | K::AfterTask => ItemKind::Task,
                K::EventDecl => ItemKind::Event,
                K::InterruptDecl => ItemKind::Interrupt,
                K::TestDecl => ItemKind::Test,
                K::ImportDecl => {
                    self.register_import(item);
                    continue;
                }
                _ => continue,
            };
            let name = name.unwrap_or_default();
            let mut item_ty: Option<Type> = None;
            let is_pub = self.cst.token_children(item).any(|t| t.kind == K::KwPub);
            // `state` 只能声明在应用（根）模块（docs/07 §2）
            if kind == ItemKind::State && !self.is_root {
                self.diag("E2004", self.span(item), &[]);
            }
            if !name.is_empty() {
                if is_pub {
                    self.pub_items.push(name.clone());
                } else {
                    self.module_exports.private.push(name.clone());
                }
            }
            if !name.is_empty() {
                // 类型与函数已在预扫描登记（那里也做了重复检查）
                let pre_registered = matches!(kind, ItemKind::Type | ItemKind::Fn);
                if !pre_registered && self.globals.contains_key(&name) {
                    self.diag("E2002", self.span(item), &[("name", name.clone())]);
                }
                match kind {
                    // 类型已在预扫描 A 登记（含重复检查）
                    ItemKind::Type => {}
                    ItemKind::State => {
                        // 单例：`state` 全程序只能声明一次（名字不同也不行）。
                        // 以前没有这个检查，示例里写了三个 state 也能过，
                        // 直到"字段不存在"的诊断出现才暴露出来。
                        if self.state_declared {
                            let span = self.span(item);
                            let d = Diagnostic::new("E2002")
                                .span(span)
                                .arg("name", "state")
                                .note("`state` 是状态单例：整个程序只能声明一次，请把字段合并进同一个 `state`".to_string());
                            self.diagnostics.push(d);
                        }
                        self.state_declared = true;
                        self.globals.insert(name.clone(), Global::State);
                    }
                    ItemKind::Periph | ItemKind::Pin => {
                        // 记录种类路径，供类型检查与后续镜像使用
                        let path = self.kind_path(item);
                        item_ty = Some(Type::Periph(path.clone()));
                        if is_pub {
                            self.module_exports.public.insert(
                                name.clone(),
                                if kind == ItemKind::Periph {
                                    Export::Periph {
                                        kind: path.clone(),
                                        pin: None,
                                        active_low: false,
                                        open_drain: false,
                                    }
                                } else {
                                    Export::Pin(path.clone())
                                },
                            );
                        }
                        self.globals.insert(
                            name.clone(),
                            if kind == ItemKind::Periph {
                                Global::Periph(path)
                            } else {
                                Global::Pin(path)
                            },
                        );
                    }
                    ItemKind::Const => {
                        // 有标注的常量在第一遍就登记，便于前向引用
                        let declared = self
                            .cst
                            .child_of_kind(item, K::TypeExpr)
                            .map(|t| self.type_from_node(t, None));
                        if let Some(t) = declared {
                            self.globals.insert(name.clone(), Global::Const(t));
                        }
                    }
                    _ => {}
                }
            }
            self.items.push(ItemInfo {
                name,
                kind,
                node: item,
                ty: item_ty,
            });
        }
    }

    /// `import "vendor/pkg" as alias` → 登记命名空间（别名缺省取包名末段）。
    fn register_import(&mut self, item: NodeId) {
        let alias = self
            .cst
            .token_children(item)
            .skip_while(|t| t.kind != K::KwAs)
            .find(|t| t.kind == K::Ident)
            .map(|t| t.text(self.src).to_string());
        let name = alias.or_else(|| {
            self.token_text(item, K::Str).map(|s| {
                s.trim_matches('"')
                    .rsplit('/')
                    .next()
                    .unwrap_or("pkg")
                    .to_string()
            })
        });
        if let Some(name) = name {
            self.globals.insert(name, Global::Namespace);
        }
    }

    /// 外设/引脚的种类路径（`Gpio.Output`）。
    fn kind_path(&self, decl: NodeId) -> String {
        self.cst
            .node_children(decl)
            .find(|n| self.cst.kind(*n) == K::NameRef)
            .map(|n| self.idents(n).join("."))
            .unwrap_or_default()
    }

    /// 变体名 → 联合类型。**本地优先**，再退回"带前缀名 + 导入表"。
    ///
    /// 为什么需要"本地优先"：`variants` 里存的是**带模块前缀**的联合体名（跨模块用），
    /// 而 `type_decls` 的键是**裸名**。根模块前缀为空时两者恰好相同 ——
    /// 于是一直到在**依赖包**里声明并使用联合体时才暴露出这个错配（S8）。
    fn variant_union(&mut self, variant: &str) -> Option<Type> {
        if let Some(t) = self.variant_types.get(variant).cloned() {
            return Some(t);
        }
        let uname = self.variants.get(variant).cloned()?;
        if let Some(t) = self.imported_types.get(&uname) {
            return Some(t.clone());
        }
        Some(self.resolve_type_named(&uname))
    }

    fn build_variant_index(&mut self) {
        let names: Vec<String> = self.type_decls.keys().cloned().collect();
        for name in names {
            if let Type::Union(u) = self.resolve_type_named(&name) {
                for (v, _) in &u.variants {
                    self.variants.entry(v.clone()).or_insert(u.name.clone());
                    // 本模块自用：直接记解析好的类型，绕开"前缀名 vs 裸名"的错配
                    self.variant_types
                        .entry(v.clone())
                        .or_insert_with(|| Type::Union(u.clone()));
                }
            }
        }
    }

    // ── 类型解析 ────────────────────────────────────────────────────────

    fn resolve_type_named(&mut self, name: &str) -> Type {
        if let Some(t) = self.type_cache.get(name) {
            return t.clone();
        }
        let Some(node) = self.type_decls.get(name).copied() else {
            return Type::Error;
        };
        if self.resolving.iter().any(|n| n == name) {
            self.diag("E3002", self.span(node), &[("name", name.to_string())]);
            return Type::Error;
        }
        self.resolving.push(name.to_string());
        let declared = self.cst.child_of_kind(node, K::TypeExpr).unwrap_or(node);
        // 类型名带模块前缀（`zhul_sensor__Level`），跨包同名不冲突
        let qualified = format!("{}{}", self.prefix, name);
        let ty = self.type_from_node(declared, Some(&qualified.clone()));
        self.resolving.pop();
        self.type_cache.insert(name.to_string(), ty.clone());
        ty
    }

    fn type_from_node(&mut self, node: NodeId, name: Option<&str>) -> Type {
        match self.cst.kind(node) {
            K::TypeExpr => {
                let inner = self.cst.node_children(node).next().unwrap_or(node);
                let ty = self.type_from_node(inner, name);
                self.record(node, ty)
            }
            K::RecordType => {
                let mut fields = Vec::new();
                // 有默认值的字段：求成常量存起来（构造时用它补齐）
                let mut defaults: HashMap<String, ConstDefault> = HashMap::new();
                for f in self.cst.children_of_kind(node, K::FieldDecl) {
                    let fname = self
                        .idents(f)
                        .first()
                        .copied()
                        .unwrap_or("<字段>")
                        .to_string();
                    let fty = match self.cst.child_of_kind(f, K::PrimaryType) {
                        Some(t) => self.type_from_node(t, None),
                        None => Type::Error,
                    };
                    // `{ x: i16 = 5 }`：默认值必须是编译期常量
                    if self.cst.token_children(f).any(|t| t.kind == K::Eq) {
                        if let Some(expr) = self.cst.node_children(f).last() {
                            match self.const_default(expr) {
                                Some(v) => {
                                    defaults.insert(fname.clone(), v);
                                }
                                None => {
                                    let span = self.span(expr);
                                    let mut diag =
                                        Diagnostic::new("E3021").span(span).arg("name", &fname);
                                    diag = diag.note(
                                        "默认值只支持字面量常量（整数或布尔）；需要复杂初值就用显式构造",
                                    );
                                    self.diagnostics.push(diag);
                                }
                            }
                        }
                    }
                    fields.push((fname, fty));
                }
                let rname = name.unwrap_or("匿名记录").to_string();
                if !defaults.is_empty() {
                    self.record_defaults.insert(rname.clone(), defaults);
                }
                let ty = Type::Record(RecordTy {
                    name: rname,
                    fields,
                });
                self.record(node, ty)
            }
            K::UnionType => {
                let mut variants = Vec::new();
                for v in self.cst.children_of_kind(node, K::PrimaryType) {
                    let vname = self
                        .idents(v)
                        .first()
                        .copied()
                        .unwrap_or("<变体>")
                        .to_string();
                    let payload = self
                        .cst
                        .child_of_kind(v, K::TypeArgs)
                        .and_then(|args| self.cst.node_children(args).next())
                        .map(|t| self.type_from_node(t, None));
                    variants.push((vname, payload));
                }
                let ty = Type::Union(UnionTy {
                    name: name.unwrap_or("匿名联合").to_string(),
                    variants,
                });
                self.record(node, ty)
            }
            K::PrimaryType => {
                let path = self.idents(node).join(".");
                let base = self.builtin_or_named(&path, node);
                // 数组后缀 `[N]`：长度必须是编译期常量整数（spec/type-system.md §5）
                if self.cst.token_children(node).any(|t| t.kind == K::LBracket) {
                    let len_node = self.cst.node_children(node).next();
                    let len = len_node
                        .and_then(|n| self.token_text(n, K::Int))
                        .map(parse_int_literal)
                        .and_then(|(v, _)| v)
                        .and_then(|v| u32::try_from(v).ok())
                        .filter(|v| *v >= 1);
                    let Some(len) = len else {
                        let span = self.span(len_node.unwrap_or(node));
                        self.diag("E3010", span, &[]);
                        return self.record(node, Type::Error);
                    };
                    let ty = Type::array(base, Some(len));
                    return self.record(node, ty);
                }
                self.record(node, base)
            }
            _ => Type::Error,
        }
    }

    fn builtin_or_named(&mut self, path: &str, node: NodeId) -> Type {
        if let Some(i) = IntTy::parse(path) {
            return Type::Int(i);
        }
        match path {
            "bool" => return Type::Bool,
            "f32" => return Type::Float,
            "Duration" => return Type::Duration,
            "str" => return Type::Str,
            _ => {}
        }
        if let Some((alias, name)) = path.split_once('.') {
            if let Some(exports) = self.imports.get(alias).cloned() {
                match exports.public.get(name) {
                    // 跨模块类型：直接用被导入模块解析好的类型（名字已带其前缀）
                    Some(Export::Type(t)) => return t.clone(),
                    None if exports.private.iter().any(|n| n == name) => {
                        let what = path.to_string();
                        self.diag("E2003", self.span(node), &[("name", what)]);
                        return Type::Error;
                    }
                    _ => {}
                }
            }
            // 外设种类来自芯片包/板级包：本层不校验其存在
            return Type::Periph(path.to_string());
        }
        // 固定缓冲：`Buf`（默认容量）是**内建类型**，但允许同名 `type Buf = u8[N]` **遮蔽**它。
        // 这不是妥协：`espressif/esp8266ex` 早就把 `Buf = u8[64]` 当类型别名发布，
        // 驱动包必须**零改动**继续用它（数组语义、`inout` 可写、按长度检查）。
        // 应用里没有同名声明时，`Buf` 才是下面这个内建固定缓冲。
        if path == "Buf" && !self.type_decls.contains_key(path) {
            return match self.buf_capacity(node) {
                Some(n) => Type::Buf(n),
                None => Type::Error,
            };
        }
        if self.type_decls.contains_key(path) {
            return self.resolve_type_named(path);
        }
        // **内建记录名**（`spec/stdlib.json` 的 `records` 段，如 `CanFrame`）：可直接用于
        // 类型标注（`let f: CanFrame`、函数参数/返回、`type Frame = CanFrame` 别名）。
        // 全局可用、不需要 import；**用户同名 `type` 声明优先**（上面的 `type_decls` 分支）。
        // 惰性：只有真被标注/引用时才产生 `Type::Record`，MIR 按名去重登记 ⇒ 不用它的程序
        // `program.records` 不变（C 产物逐字节不变）。
        if let Some(r) = zl_spec::record(path) {
            let ty = std_ty(zl_spec::StdTy::Record(r.name));
            return self.record(node, ty);
        }
        // 单段的外设种类路径（`Uart` / `Pwm` / `AnalogIn` / `Gpio`）也是合法类型：
        // 驱动包要能用 `fn send(dev: Uart, …)` 接收句柄。带点的路径（`Gpio.Output`）
        // 在上面就返回了；这里补上不带点的那几种，否则驱动包对 UART/PWM/ADC 完全没法写。
        if zl_spec::kind_of_path(path).is_some() {
            return Type::Periph(path.to_string());
        }
        self.diag("E3002", self.span(node), &[("name", path.to_string())]);
        Type::Error
    }

    // ── 第二遍：检查声明体 ──────────────────────────────────────────────

    fn check_bodies(&mut self) {
        let items = self.items.clone();
        for it in &items {
            match it.kind {
                ItemKind::Type => {
                    // 记录声明本身的类型，供下游（zl-mir 等）读取联合结构
                    if !it.name.is_empty() {
                        let t = self.resolve_type_named(&it.name);
                        self.types.insert(it.node, t);
                    }
                }
                ItemKind::State => self.check_state(it.node),
                ItemKind::Const => self.check_const(it.node),
                ItemKind::Fn => self.check_fn(it.node),
                ItemKind::Periph | ItemKind::Pin => self.check_periph(it.node),
                ItemKind::Task | ItemKind::Event | ItemKind::Interrupt | ItemKind::Test => {
                    self.check_task_like(it.node, it.kind)
                }
            }
        }
    }

    fn check_state(&mut self, node: NodeId) {
        let Some(rec) = self.cst.child_of_kind(node, K::RecordType) else {
            return;
        };
        let state_name = self.idents(node).first().copied().unwrap_or("state");
        let mut fields = Vec::new();
        for f in self.cst.children_of_kind(rec, K::FieldDecl) {
            let fname = self
                .idents(f)
                .first()
                .copied()
                .unwrap_or("<字段>")
                .to_string();
            let fty = match self.cst.child_of_kind(f, K::PrimaryType) {
                Some(t) => self.type_from_node(t, None),
                None => Type::Error,
            };
            // 状态是**运行期存储**：`str` 是编译期常量或只读视图（指向别处），
            // 放进状态里语义不明（谁拥有它？）。要缓冲请用 `Buf`。
            if fty == Type::Str {
                let d = Diagnostic::new("E3001")
                    .span(self.span(f))
                    .arg("expected", "运行期存储类型（`Buf` 或 `u8[N]`）")
                    .arg("actual", "str（编译期常量 / 只读视图）")
                    .note(
                        "`str` 不能作状态字段：它是编译期常量或只读视图，不拥有字节。\
                         运行期要攒命令请声明 `buf: Buf = 0`"
                            .to_string(),
                    );
                self.diagnostics.push(d);
            }
            // **句柄不能存进 state**（task-71）：句柄没有值语义（C 侧是一个枚举标签，
            // 不代表可保存的设备状态），而且 `state` 是跨任务共享的运行期存储 ——
            // 存句柄会把"设备绑定"和"可变状态"混在一起。驱动封装应把句柄作为**形参**
            // 传（`fn blink(led: Gpio.Output)`），state 只放值类型。
            if let Type::Periph(kind) = &fty {
                let mut d = Diagnostic::new("E3001")
                    .span(self.span(f))
                    .arg("expected", "运行期存储类型（bool/整数/`Buf`/记录/联合）")
                    .arg("actual", format!("{kind}（外设句柄）"));
                d = d.note(
                    "句柄不能作 `state` 字段：请把它当**函数形参**传（`fn blink(led: Gpio.Output)`），\
                     或写成 `periph` 声明后用 `on <板级外设>`；state 只放值类型"
                        .to_string(),
                );
                self.diagnostics.push(d);
                // 置 Error：跳过默认值类型检查，避免级联出"非常量的状态初值"这类误导诊断
                let has_default = self.cst.token_children(f).any(|t| t.kind == K::Eq);
                if has_default {
                    let _ = self.cst.node_children(f).last();
                }
                fields.push((fname, Type::Error));
                continue;
            }
            let has_default = self.cst.token_children(f).any(|t| t.kind == K::Eq);
            if !has_default {
                // 状态字段必须有默认值（spec/language-semantics.md §2）
                self.diag("E3020", self.span(f), &[("name", fname.clone())]);
            } else if let Some(def) = self.cst.node_children(f).last() {
                let actual = self.expr_ty(def, Some(&fty));
                self.expect_type(self.span(def), &fty, &actual);
            }
            fields.push((fname, fty));
        }
        self.types.insert(
            node,
            Type::Record(RecordTy {
                name: state_name.to_string(),
                fields,
            }),
        );
        if let Some(inv) = self.cst.child_of_kind(node, K::InvariantClause) {
            // 不变式的作用域是状态字段本身：`invariant phase != Green or lux >= 30`
            let scope: HashMap<String, Type> = self
                .types
                .get(&node)
                .and_then(|t| match t {
                    Type::Record(r) => Some(r.fields.iter().cloned().collect()),
                    _ => None,
                })
                .unwrap_or_default();
            self.scopes.push(scope);
            if let Some(e) = self.cst.node_children(inv).next() {
                let t = self.expr_ty(e, Some(&Type::Bool));
                self.expect_type(self.span(e), &Type::Bool, &t);
            }
            self.scopes.pop();
        }
    }

    /// 字段默认值的常量求值：只认字面量（可带一元负号）。
    fn const_default(&self, node: NodeId) -> Option<ConstDefault> {
        match self.cst.kind(node) {
            K::Literal => {
                if let Some(v) = self.int_literal(node) {
                    return Some(ConstDefault::Int(v));
                }
                let t = self.cst.token_children(node).next()?;
                match t.text(self.src).trim() {
                    "true" => Some(ConstDefault::Bool(true)),
                    "false" => Some(ConstDefault::Bool(false)),
                    _ => None,
                }
            }
            K::UnaryExpr => {
                // `-5`：一元负号 + 整数字面量（正文在子节点里，不能只看 token 文本）
                let neg = self
                    .cst
                    .token_children(node)
                    .any(|t| t.text(self.src).trim() == "-");
                if !neg {
                    return None;
                }
                let inner = self.cst.node_children(node).next()?;
                self.int_literal(inner).map(|v| ConstDefault::Int(-v))
            }
            _ => None,
        }
    }

    fn check_const(&mut self, node: NodeId) {
        let declared = self
            .cst
            .child_of_kind(node, K::TypeExpr)
            .map(|t| self.type_from_node(t, None));
        let Some(value) = self.cst.node_children(node).last() else {
            return;
        };
        let actual = self.expr_ty(value, declared.as_ref());
        if let Some(d) = &declared {
            self.expect_type(self.span(value), d, &actual);
        }
        if let Some(name) = self.idents(node).first().copied() {
            self.globals
                .insert(name.to_string(), Global::Const(actual.clone()));
            // 整型常量且值可确定 ⇒ 记进表，供 `as` 窄化的编译期 `E4001` 判定。
            if matches!(actual, Type::Int(_))
                && let Some(v) = self.const_int_of(value)
            {
                self.const_ints.insert(name.to_string(), v);
            }
        }
        if let Some(it) = self
            .items
            .iter_mut()
            .find(|i| i.kind == ItemKind::Const && i.node == node)
        {
            it.ty = Some(actual.clone());
        }
        if let Some(name) = self.idents(node).first().copied() {
            // `const <名字>: str = …` 的**字节值**：类型表只说明"是 str"，
            // 说不清"是哪几个字节"；跨模块折叠 `++` 需要值跟着走。
            if actual == Type::Str {
                if let Some(bytes) = self.str_value(value) {
                    self.str_consts.insert(name.to_string(), bytes);
                }
            }
            if self.pub_items.iter().any(|n| n == name) {
                self.module_exports
                    .public
                    .insert(name.to_string(), Export::Const(actual));
            }
        }
    }

    fn check_fn(&mut self, node: NodeId) {
        let ret = self
            .cst
            .child_of_kind(node, K::TypeExpr)
            .map(|t| self.type_from_node(t, None))
            .unwrap_or(Type::Void);
        let mut params = Vec::new();
        let mut inout_flags: Vec<bool> = Vec::new();
        if let Some(list) = self.cst.child_of_kind(node, K::ParamList) {
            for p in self.cst.children_of_kind(list, K::Param) {
                let pname = self
                    .decl_names(p, &["in", "inout"])
                    .first()
                    .copied()
                    .unwrap_or("<参数>")
                    .to_string();
                // `inout`：可写引用（决策 1 路线 A 第二步）。
                // 受限之处在于它**只能作形参** —— 不能保存、不能返回（语法上就没有别的写法）。
                let is_inout = self.idents(p).contains(&"inout");
                let pty = self
                    .cst
                    .child_of_kind(p, K::TypeExpr)
                    .map(|t| self.type_from_node(t, None))
                    .unwrap_or(Type::Error);
                if matches!(pty, Type::Buf(_)) {
                    let d = Diagnostic::new("E3001")
                        .span(self.span(p))
                        .arg("expected", "state 字段或局部变量（`Buf` 不能作形参）")
                        .arg("actual", "Buf")
                        .note(
                            "本版本的 `Buf` 只能声明在 `state` 或 `let` 上：按值传形参会复制整块缓冲，                             写回语义不明确。要跨函数传缓冲，请传 `in u8[N]`/`inout u8[N]`                             （数组形参有明确的只读/可写约定）"
                                .to_string(),
                        );
                    self.diagnostics.push(d);
                }
                if is_inout && !matches!(pty, Type::Array(_, _)) {
                    let span = self.span(p);
                    let d = Diagnostic::new("E3001")
                        .span(span)
                        .arg("expected", "数组")
                        .arg("actual", format!("{pty:?}"));
                    self.diagnostics.push(d);
                }
                // 只登记**只读**的数组形参：赋值处据此报错
                if matches!(pty, Type::Array(_, _)) && !is_inout {
                    self.readonly_params.insert(pname.clone());
                }
                inout_flags.push(is_inout);
                params.push((pname, pty));
            }
        }
        // 只读形参是按函数算的：先清空再按本函数登记（`inout` 的不算只读）
        self.readonly_params.clear();
        for (idx, (n, t)) in params.iter().enumerate() {
            let is_inout = inout_flags.get(idx).copied().unwrap_or(false);
            if matches!(t, Type::Array(_, _)) && !is_inout {
                self.readonly_params.insert(n.clone());
            }
        }
        if let Some(name) = self.idents(node).first().copied() {
            let plist = params.iter().map(|(_, t)| t.clone()).collect();
            self.globals.insert(
                name.to_string(),
                Global::Fn {
                    params: plist,
                    ret: ret.clone(),
                    inout: inout_flags.clone(),
                },
            );
        }
        self.scopes.push(params.into_iter().collect());
        if let Some(body) = self.cst.child_of_kind(node, K::Block) {
            let actual = self.block_ty(body, Some(&ret));
            if ret != Type::Void {
                self.expect_type(self.span(body), &ret, &actual);
            }
        }
        self.scopes.pop();
    }

    /// `periph <名>: Dbg on <串口>`：**显式绑定**一个已有的串口句柄。
    ///
    /// 为什么必须显式：调试打印写的是某个具体 `Uart` 句柄，猜（"程序里第一个串口"）
    /// 会在多串口程序里静默写错口；显式绑定让"写哪个口"在源码里看得见，也让"没绑定就
    /// 用 `dbg`"变成编译错误（`E2006`）而不是运行期什么都不输出。
    ///
    /// 目标必须是**已经声明过的** `Uart` 族外设：本模块的裸名字（`on console`）或
    /// 导入包的 `pub periph`（`on board.usart1`）。找不到、或目标不是串口 → `E2006`。
    fn check_dbg_binding(&mut self, node: NodeId, decl_name: &str) {
        let Some(target) = self.periph_target(node) else {
            let d = Diagnostic::new("E2006")
                .span(self.span(node))
                .arg("name", decl_name);
            self.diagnostics.push(d);
            return;
        };
        let path: Vec<&str> = self.path_names(target);
        match self.dbg_uart_of(&path) {
            Some((target_name, local)) => {
                self.debug_bindings
                    .push((decl_name.to_string(), target_name, local));
            }
            None => {
                let what = path.join(".");
                let d = Diagnostic::new("E2006")
                    .span(self.span(target))
                    .arg("name", what)
                    .arg("kind", decl_name)
                    .note(
                        "调试打印必须显式绑定一个已经声明过的 `Uart` 外设：\
                         本模块的裸名字（`periph dbg: Dbg on console`）或导入包的 \
                         `pub periph`（`on board.usart1`）"
                            .to_string(),
                    );
                self.diagnostics.push(d);
            }
        }
    }

    /// 调试绑定目标 → `Uart` 族外设。返回（外设名, 是否本模块局部声明）。
    fn dbg_uart_of(&self, path: &[&str]) -> Option<(String, bool)> {
        let is_uart = |kind: &str| {
            zl_spec::kind_of_path(kind)
                .map(|k| k.family)
                .is_some_and(|f| f == "Uart")
        };
        match path {
            // 本模块的裸名字
            [one] => match self.globals.get(*one) {
                Some(Global::Periph(kind)) if is_uart(kind) => Some(((*one).to_string(), true)),
                _ => None,
            },
            // 导入包的 `pub periph`
            [alias, name] => match self.imports.get(*alias).and_then(|e| e.public.get(*name)) {
                Some(Export::Periph { kind, .. }) if is_uart(kind) => {
                    Some(((*name).to_string(), false))
                }
                _ => None,
            },
            _ => None,
        }
    }

    fn check_periph(&mut self, node: NodeId) {
        // 种类必须已在 spec/stdlib.json 中定义（否则 E9208）
        let kind_path = self.kind_path(node);
        let decl_name = self
            .idents(node)
            .first()
            .copied()
            .unwrap_or("?")
            .to_string();
        // 测试替身是**表达式层**类型，不是外设能力：`periph dev: FakeGpio` 必须被拒
        let known = zl_spec::kind_of_path(&kind_path).is_some()
            && !zl_spec::is_test_double_path(&kind_path);
        if !kind_path.is_empty() && !known {
            let span = self.span(node);
            self.diag("E9208", span, &[("name", kind_path.clone())]);
        }
        // 声明里的配置参数：必须在该种类族的 `spec/stdlib.json` 里声明（否则 E9210）
        if let Some(fam) = zl_spec::kind_of_path(&kind_path).map(|k| k.family) {
            if let Some(args) = self.cst.child_of_kind(node, K::ArgList) {
                let entries: Vec<(Option<String>, NodeId)> = self
                    .cst
                    .children_of_kind(args, K::Arg)
                    .into_iter()
                    .map(|a| {
                        // 参数名是 **token** 子节点（`Ident Eq`），值是唯一的 node 子节点
                        let name = self
                            .cst
                            .token_children(a)
                            .find(|t| t.kind == K::Ident)
                            .map(|t| t.text(self.src).to_string());
                        let value = self.cst.node_children(a).last().unwrap_or(a);
                        (name, value)
                    })
                    .collect();
                for (name, value) in entries {
                    let Some(name) = name else { continue };
                    match zl_spec::config_of(fam, &name) {
                        None => {
                            let available = zl_spec::config_names(fam);
                            let mut d = Diagnostic::new("E9210")
                                .span(self.span(value))
                                .arg("kind", kind_path.clone())
                                .arg("name", name.clone());
                            if available.is_empty() {
                                d = d.note(format!("`{fam}` 没有配置参数"));
                            } else {
                                d = d.note(format!("可用参数：{}", available.join("、")));
                            }
                            self.diagnostics.push(d);
                        }
                        Some(cf) => {
                            // 符号值参数（`parity = None`）：值必须是指定集合里的名字
                            if !cf.values.is_empty() {
                                let word = self
                                    .cst
                                    .token_children(value)
                                    .find(|t| t.kind == K::Ident)
                                    .map(|t| t.text(self.src).to_string());
                                let ok = word.as_deref().is_some_and(|w| cf.values.contains(&w));
                                if !ok {
                                    let d = Diagnostic::new("E9211")
                                        .span(self.span(value))
                                        .arg("kind", fam)
                                        .arg("name", name.clone())
                                        .note(format!(
                                            "`{}` 只能是：{}",
                                            name,
                                            cf.values.join(" / ")
                                        ));
                                    self.diagnostics.push(d);
                                }
                                continue;
                            }
                            // 期望类型来自规范：字面量据此定型（`hz = 1_000` 推导为 u32）
                            let expected = match cf.ty {
                                "bool" => Type::Bool,
                                "u8" => Type::Int(IntTy::U8),
                                "u16" => Type::Int(IntTy::U16),
                                "u32" => Type::Int(IntTy::U32),
                                _ => Type::Error,
                            };
                            let actual = self.expr_ty(value, Some(&expected));
                            let ok = expected == Type::Error
                                || actual == expected
                                || actual == Type::Error;
                            if !ok {
                                let d = Diagnostic::new("E9211")
                                    .span(self.span(value))
                                    .arg("kind", fam)
                                    .arg("name", name.clone())
                                    .note(format!("`{}` 应为 `{}`", name, cf.ty));
                                self.diagnostics.push(d);
                            }
                        }
                    }
                }
            }
        }
        // 调试打印（`periph dbg: Dbg on …`）：**显式绑定串口**，不落到引脚绑定链上
        // （`dbg` 没有物理引脚；它绑的是"哪个 Uart 句柄"）。不显式绑定 → `E2006`。
        if kind_path == "Dbg" {
            let decl_name = decl_name.clone();
            self.check_dbg_binding(node, &decl_name);
        }
        // 绑定链：`on <board.x>` / `on <chip.pc13>` → 引脚 + 能力检查（`Dbg` 除外）
        else if let Some(target) = self.periph_target(node) {
            // 元组写法（`on (a, b)`）的主脚是第一根；第二根脚在下面 `pins == 2` 分支处理。
            let main = self.main_pin_node(target);
            let path = self.path_names(main);
            let binding = self.resolve_binding(&path, main);
            let own_polarity = self.setting_is_true(node, "active_low");
            let active_low = own_polarity || binding.active_low;
            // 开漏同样沿绑定链继承：板级包声明 `open_drain = true` 时，应用不写也知道
            // （与 active_low 同一套规则；否则"板子说是开漏、应用按推挽编"就是静默错）。
            let own_open_drain = self.setting_is_true(node, "open_drain");
            let open_drain = own_open_drain || binding.open_drain;
            if let Some(p) = binding.pin {
                // 能力检查：按 spec 的**种类族**比较（`AnalogIn` 与 `Adc` 同族）
                // 能力匹配：**精确名优先**，族名回退仅用于双方都是裸族名时
                // （否则 `Gpio.Output` 与 `Gpio.Input` 同族会误判为可用）
                let declared = kind_path.as_str();
                let ok = p.caps.iter().any(|c| {
                    if c == declared {
                        return true;
                    }
                    let both_bare = !c.contains('.') && !declared.contains('.');
                    both_bare
                        && zl_spec::kind_of_path(c).map(|k| k.family)
                            == zl_spec::kind_of_path(declared).map(|k| k.family)
                });
                if !ok {
                    let pin_name = path.join(".");
                    let use_ = kind_path.clone();
                    let avail = p.caps.join("、");
                    let mut d = Diagnostic::new("E9010")
                        .span(self.span(target))
                        .arg("pin", pin_name)
                        .arg("use", use_);
                    if !avail.is_empty() {
                        d = d.note(format!("该引脚可用能力：{avail}"));
                    }
                    self.diagnostics.push(d);
                }
                // 同一物理引脚被两处绑定 → E9011
                let here = (p.port, p.bit);
                if let Some((prev, _)) = self
                    .pin_bindings
                    .iter()
                    .find(|(_, q, _, _)| *q == here)
                    .map(|(n, q, _, _)| (n.clone(), *q))
                {
                    let pin_name = format!("P{}{}", p.port, p.bit);
                    let d = Diagnostic::new("E9011")
                        .span(self.span(target))
                        .arg("pin", pin_name)
                        .note(format!("已被 `{prev}` 绑定"));
                    self.diagnostics.push(d);
                } else {
                    let name = self
                        .idents(node)
                        .first()
                        .copied()
                        .unwrap_or("?")
                        .to_string();
                    self.pin_bindings.push((name, here, active_low, open_drain));
                }
            }
        }
        // **双引脚种类**（`spec/stdlib.json` 的 `kinds[].pins == 2`，今天只有 `PwmPair`）：
        // 两种**等价**写法（task-63 把后者做成语法糖，产物逐字节相同）：
        //   ① `on <主脚> { pin_b = <互补脚> }`（task-56 的既有写法，零语法改动）
        //   ② `on (<主脚>, <互补脚>)`（元组写法；主脚在第 1 位、互补脚在第 2 位）
        // 两根脚都做能力检查（E9010）与重复占用检查（E9011）；第二根脚记进
        // `Analysis::pair_pins` 供 MIR 取用（主引脚仍走 `ProjectAnalysis::bindings`）。
        //
        // **两种写法同时写 ⇒ E2001 点名歧义**（不许"元组赢/`pin_b` 赢"这种隐式规则）；
        // 单脚种类（`pins == 1`）写元组 ⇒ E2001 点名（元组只对双引脚种类有意义）。
        let pin_count = zl_spec::kind_of_path(&kind_path)
            .map(|k| k.pins)
            .unwrap_or(1);
        let target = self.periph_target(node);
        let tuple = target.and_then(|t| self.pin_tuple_parts(t));
        let pin_b_node = self.periph_setting_node(node, "pin_b");
        let ambiguous = tuple.is_some() && pin_b_node.is_some();
        if ambiguous {
            let d = Diagnostic::new("E2001")
                .span(self.span(node))
                .arg("name", decl_name.clone())
                .note(format!(
                    "`{decl_name}` 的**第二根脚写了两遍**：`on (主脚, 互补脚)` 元组与体内 \
                     `pin_b = 互补脚` 是**等价**的两种写法，只能二选一（产物相同；\
                     同时写无法判断哪个是互补脚）"
                ));
            self.diagnostics.push(d);
        }
        let pair_help = format!(
            "`{kind_path}` 绑**两根**引脚，两种写法**等价**：\
             ① `on <主脚> {{ pin_b = <互补脚> }}`（例如 `on chip.gpio4 {{ pin_b = chip.gpio5 }}`）\
             ② `on (<主脚>, <互补脚>)`（例如 `on (chip.gpio4, chip.gpio5)`）"
        );
        // **总线类例外**（task-78）：`Can` 的 pins=2 是 TX/RX 两根脚，但"总线不是单脚"——
        // `spec/stdlib.md §2.3` 对 I²C/SPI 已明确"`on` 可选（宿主档与假总线够用）"；
        // CAN 同理：宿主档 `bind bus = FakeCan()` 时**不需要绑定物理脚**。
        // 给了 `on (tx, rx)` 时仍走下面的两脚校验（能力/重复占用），真机档还要有驱动
        //（今天没有 ⇒ C 后端声明级 E8002）。
        let bus_like = zl_spec::kind_of_path(&kind_path)
            .map(|k| k.family == "Can")
            .unwrap_or(false);
        if bus_like && target.is_none() {
            // 不绑脚：只校验配置（上面已做），方法与族校验由调用点负责。
        } else if pin_count >= 2 {
            if target.is_none() {
                let mut d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", decl_name.clone());
                d = d.note(pair_help.clone());
                self.diagnostics.push(d);
            }
            // 第二根脚：元组第 2 位优先（两种写法同时写已在上面点名，这里不再重复处理）。
            let second = if ambiguous {
                None
            } else {
                tuple.map(|(_, b)| b).or(pin_b_node)
            };
            match second {
                None if !ambiguous => {
                    let mut d = Diagnostic::new("E2001")
                        .span(self.span(node))
                        .arg("name", decl_name.clone());
                    d = d.note(pair_help.clone());
                    self.diagnostics.push(d);
                }
                None => {}
                Some(value) => {
                    let path = self.path_names(value);
                    let binding = self.resolve_binding(&path, value);
                    if let Some(p) = binding.pin {
                        // 能力检查：与主引脚同一规则（精确名优先，裸族名回退）
                        let declared = kind_path.as_str();
                        let ok = p.caps.iter().any(|c| {
                            if c == declared {
                                return true;
                            }
                            let both_bare = !c.contains('.') && !declared.contains('.');
                            both_bare
                                && zl_spec::kind_of_path(c).map(|k| k.family)
                                    == zl_spec::kind_of_path(declared).map(|k| k.family)
                        });
                        if !ok {
                            let pin_name = path.join(".");
                            let use_ = kind_path.clone();
                            let avail = p.caps.join("、");
                            let d = Diagnostic::new("E9010")
                                .span(self.span(value))
                                .arg("pin", pin_name)
                                .arg("use", use_)
                                .note(format!(
                                    "`pin_b` 是互补对的第二根脚；该引脚可用能力：{avail}"
                                ));
                            self.diagnostics.push(d);
                        }
                        let here = (p.port, p.bit);
                        if let Some((prev, _)) = self
                            .pin_bindings
                            .iter()
                            .find(|(_, q, _, _)| *q == here)
                            .map(|(n, q, _, _)| (n.clone(), *q))
                        {
                            let pin_name = format!("P{}{}", p.port, p.bit);
                            let d = Diagnostic::new("E9011")
                                .span(self.span(value))
                                .arg("pin", pin_name)
                                .note(format!("`pin_b` 已被 `{prev}` 绑定"));
                            self.diagnostics.push(d);
                        } else {
                            // **名字要加后缀**：`ProjectAnalysis::bindings`/驱动的 pins 表是
                            // **按 periph 名做键**的（`drv → 主脚`）；如果这里也用 `drv` 记第二根脚，
                            // 后写入的会覆盖主脚（踩过：MIR 的 `Periph::pin` 变成第二根脚，
                            // 两根脚都接到 PWM0B）。用 `drv.pin_b` 只参与 E9011 的占用检查。
                            self.pin_bindings.push((
                                format!("{decl_name}.pin_b"),
                                here,
                                false,
                                false,
                            ));
                            self.pair_pins.insert(decl_name.clone(), (p.port, p.bit));
                        }
                    }
                }
            }
        } else {
            if pin_b_node.is_some() {
                let d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", decl_name.clone())
                    .note(format!(
                        "`{kind_path}` 只绑一根脚：`pin_b` 只对双引脚种类（`spec/stdlib.json` 的 \
                         `pins = 2`，如 `PwmPair`）有意义"
                    ));
                self.diagnostics.push(d);
            }
            if tuple.is_some() {
                // 元组写了但种类只有一根脚：**点名**，不静默忽略第二根脚（那会变成
                // "编过了、第二根脚没人管"——正是这个任务要消灭的静默）。
                let d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", decl_name.clone())
                    .note(format!(
                        "`{kind_path}` 只绑**一根**脚：`on (a, b)` 元组只对双引脚种类\
                         （`spec/stdlib.json` 的 `pins == 2`，如 `PwmPair`）有意义；\
                         单脚种类请写 `on <脚>`"
                    ));
                self.diagnostics.push(d);
            }
        }
        // 种类与设置里的表达式：签名未知 → 期望类型为「未知」，避免误报未定型字面量
        if let Some(args) = self.cst.child_of_kind(node, K::ArgList) {
            self.check_args_unknown(Some(args));
        }
        if let Some(body) = self.cst.child_of_kind(node, K::PeriphBody) {
            let saved = self.suppress_unresolved;
            self.suppress_unresolved = true; // 寄存器名来自芯片包
            for s in self.cst.children_of_kind(body, K::Setting) {
                if let Some(e) = self.cst.node_children(s).last() {
                    self.expr_ty(e, Some(&Type::Error));
                }
            }
            self.suppress_unresolved = saved;
        }
    }

    /// 检查「签名未知」的实参：期望类型为未知，且抑制未解析引用。
    fn check_args_unknown(&mut self, args: Option<NodeId>) {
        let saved = self.suppress_unresolved;
        self.suppress_unresolved = true;
        if let Some(a) = args {
            for arg in self.cst.children_of_kind(a, K::Arg) {
                if let Some(e) = self.cst.node_children(arg).last() {
                    self.expr_ty(e, Some(&Type::Error));
                }
            }
        }
        self.suppress_unresolved = saved;
    }

    fn check_task_like(&mut self, node: NodeId, kind: ItemKind) {
        for m in self.cst.children_of_kind(node, K::TaskMod) {
            if let Some(e) = self.cst.node_children(m).last() {
                self.expr_ty(e, Some(&Type::Int(IntTy::U8)));
            }
        }
        if kind == ItemKind::Interrupt {
            // 中断名必须是**该芯片的中断向量名**（芯片包的 `interrupts.h`）。
            // 以前只有自研后端会拒绝未知名字，clang 路径**静默接受** —— 于是
            // `interrupt NONEXIST { … }` 编得过、但那个 ISR 永远不会被调用。
            if let Some(chip) = self.chip.clone() {
                if !chip.interrupts.is_empty() {
                    if let Some(name) = self.idents(node).first().copied() {
                        if !chip.interrupts.iter().any(|n| n == name) {
                            // arg 供 JSON 消费者；note 供**人读**——E2001 的模板没有占位符，
                            // 只传 arg 的话文本输出里细节会被静默丢掉（实测踩到）。
                            let mut d = zl_diag::Diagnostic::new("E2001")
                                .arg("name", name)
                                .span(self.span(node));
                            d = d.note(format!(
                                "`{name}` 不是芯片 {pkg} 的中断向量名（对照它的 interrupts.h）",
                                pkg = chip.package
                            ));
                            self.diagnostics.push(d);
                        }
                    }
                }
            }
            // interrupt NAME priority <expr> { ... }：第一个非块子节点是优先级
            if let Some(e) = self
                .cst
                .node_children(node)
                .find(|n| self.cst.kind(*n) != K::Block)
            {
                let t = self.expr_ty(e, Some(&Type::Int(IntTy::U8)));
                self.expect_type(self.span(e), &Type::Int(IntTy::U8), &t);
            }
        }
        if kind == ItemKind::Event {
            // `on <外设>.<事件>`：事件名必须是该 kind 的闭集成员（spec/stdlib.md §4）
            let is_stall = self
                .cst
                .token_children(node)
                .any(|t| t.kind == K::Ident && t.text(self.src) == "stall");
            if !is_stall {
                if let Some(target) = self.cst.node_children(node).next() {
                    let path = self.path_names(target);
                    // **跨包事件未支持**（task-136）：`on board.led.edge` 这类三段路径现在
                    // 既不是本模块 `periph.<事件>` 的写法、也没有解析 `pub periph` 的导出，
                    // 以前是**静默忽略**；点名（不假装支持）。
                    // **跨包事件 `on <别名>.<外设>.<事件>`**（task-172）：只有导出包把外设声明成
                    // `pub periph` 才允许；事件闭集仍按该外设族的 spec `events` 校验；解析到的
                    // 导出属性（kind/pin/极性/开漏）登记成一条跨包外设引用（MIR 据此合成句柄）。
                    if path.len() == 3 {
                        let (alias, name, event) = (path[0], path[1], path[2]);
                        let exported = self
                            .imports
                            .get(alias)
                            .and_then(|m| m.public.get(name))
                            .cloned();
                        match exported {
                            Some(Export::Periph {
                                kind,
                                pin,
                                active_low,
                                open_drain,
                            }) => {
                                if let Some(k) = zl_spec::kind_of_path(&kind) {
                                    if zl_spec::event(k.family, event).is_none() {
                                        let names = zl_spec::event_names(k.family).join("、");
                                        let note = if names.is_empty() {
                                            format!(
                                                "`{}` 族没有可导出的事件（spec/stdlib.md §4）",
                                                k.family
                                            )
                                        } else {
                                            format!("`{}` 可用事件：{names}", k.family)
                                        };
                                        let d = Diagnostic::new("E2001")
                                            .span(self.span(target))
                                            .arg("name", path.join("."))
                                            .note(note);
                                        self.diagnostics.push(d);
                                    } else {
                                        self.record_cross_periph(
                                            alias,
                                            name,
                                            &kind,
                                            pin.as_ref().map(|p| (p.port, p.bit)),
                                            active_low,
                                            open_drain,
                                        );
                                        let handle = format!("{alias}.{name}");
                                        if let Some((_, _, first)) = self
                                            .event_handlers
                                            .iter()
                                            .find(|(h, e, _)| h == &handle && e == event)
                                            .cloned()
                                        {
                                            let d = Diagnostic::new("E2001")
                                                .span(self.span(target))
                                                .arg("name", path.join("."))
                                                .note(format!(
                                                    "每个外设的每个事件只允许**一个** `on` 处理器：\
                                                     `{handle}.{event}` 已在源码前面注册过（字节偏移 {}..{}）",
                                                    first.start, first.end
                                                ));
                                            self.diagnostics.push(d);
                                        } else {
                                            self.event_handlers.push((
                                                handle,
                                                event.to_string(),
                                                self.span(target),
                                            ));
                                        }
                                    }
                                }
                            }
                            _ => {
                                let d = Diagnostic::new("E2001")
                                    .span(self.span(target))
                                    .arg("name", path.join("."))
                                    .note(format!(
                                        "跨包事件源 `{alias}.{name}` 不是可导出外设：\
                                         导出包必须声明 `pub periph {name}: <族>(…) on <引脚>` \
                                         （普通 `periph` 不导出；只有 `pub` 项跨包可见）"
                                    ));
                                self.diagnostics.push(d);
                            }
                        }
                    } else if path.len() > 3 {
                        let d = Diagnostic::new("E2001")
                            .span(self.span(target))
                            .arg("name", path.join("."))
                            .note(
                                "事件目标最多三段：`on <别名>.<外设>.<事件>`（本模块写 `on <外设>.<事件>`）",
                            );
                        self.diagnostics.push(d);
                    }
                    if path.len() == 2 {
                        let (handle, event) = (path[0], path[1]);
                        let kind_path = match self.lookup(handle) {
                            Some(Global::Periph(p)) | Some(Global::Pin(p)) => Some(p),
                            _ => None,
                        };
                        if kind_path.is_none() {
                            // 事件源必须是本模块声明的外设（命名空间不行）
                            let what = path.join(".");
                            let d = Diagnostic::new("E2001")
                                .span(self.span(target))
                                .arg("name", what)
                                .note("事件源必须是本模块的 `periph`");
                            self.diagnostics.push(d);
                        }
                        if let Some(kind_path) = kind_path {
                            if let Some(k) = zl_spec::kind_of_path(&kind_path) {
                                if zl_spec::event(k.family, event).is_none() {
                                    let names = zl_spec::event_names(k.family).join("、");
                                    let what = format!("{handle}.{event}");
                                    let note = if names.is_empty() {
                                        format!(
                                            "`{}` 没有事件（可用的见 spec/stdlib.md §4）",
                                            k.family
                                        )
                                    } else {
                                        format!("`{}` 可用事件：{names}", k.family)
                                    };
                                    let d = Diagnostic::new("E2001")
                                        .span(self.span(target))
                                        .arg("name", what)
                                        .note(note);
                                    self.diagnostics.push(d);
                                } else if let Some((_, _, first)) = self
                                    .event_handlers
                                    .iter()
                                    .find(|(h, e, _)| h == handle && e == event)
                                    .cloned()
                                {
                                    // **每外设每事件只允许 1 个处理器**（task-136）：
                                    // 两个处理器会都生成并被轮询调用（事件被处理两遍），必须点名。
                                    let what = format!("{handle}.{event}");
                                    let d = Diagnostic::new("E2001")
                                        .span(self.span(target))
                                        .arg("name", what)
                                        .note(format!(
                                            "每个外设的每个事件只允许**一个** `on` 处理器：\
                                             `{handle}.{event}` 已在源码前面注册过（字节偏移 {}..{}）；\
                                             重复处理器会被轮询调用两次（事件被处理两遍），\
                                             请合并成一个处理器",
                                            first.start, first.end
                                        ));
                                    self.diagnostics.push(d);
                                } else {
                                    self.event_handlers.push((
                                        handle.to_string(),
                                        event.to_string(),
                                        self.span(target),
                                    ));
                                }
                            }
                        }
                    }
                }
            }
            for e in self.cst.node_children(node) {
                match self.cst.kind(e) {
                    K::Block => {}
                    K::ArgList => self.check_args_unknown(Some(e)),
                    _ => {
                        self.expr_ty(e, Some(&Type::Error));
                    }
                }
            }
        }
        if let Some(body) = self.cst.child_of_kind(node, K::Block) {
            let saved = self.in_test;
            if kind == ItemKind::Test {
                self.in_test = true;
            }
            self.block_ty(body, None);
            self.in_test = saved;
        }
    }

    // ── 语句 ────────────────────────────────────────────────────────────

    /// 分支体/块体统一入口：CST 里 `=> expr` 是表达式节点，不是语句。
    fn body_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        match self.cst.kind(node) {
            K::LetStmt
            | K::BindStmt
            | K::AssignStmt
            | K::AssertStmt
            | K::PanicStmt
            | K::CriticalStmt
            | K::WhileStmt
            | K::ForStmt
            | K::LoopStmt
            | K::BreakStmt
            | K::ContinueStmt
            | K::ExprStmt
            | K::Block => self.stmt_ty(node, expected),
            _ => self.expr_ty(node, expected),
        }
    }

    fn block_ty(&mut self, block: NodeId, expected: Option<&Type>) -> Type {
        self.scopes.push(HashMap::new());
        let mut last = Type::Void;
        for st in self.cst.node_children(block) {
            last = self.stmt_ty(st, expected);
        }
        self.scopes.pop();
        last
    }

    fn stmt_ty(&mut self, st: NodeId, expected: Option<&Type>) -> Type {
        match self.cst.kind(st) {
            // **裸块**（`match` 分支体 `A => { … }` 走的就是这条）：
            // 块本身要逐句定型，否则块里的类型错误**整个漏检** ——
            // 以前这里没有这一支，落到 `_ => Type::Void`，块里的语句一句都没被检查。
            K::Block => self.block_ty(st, expected),
            K::LetStmt => {
                let declared = self
                    .cst
                    .child_of_kind(st, K::TypeExpr)
                    .map(|t| self.type_from_node(t, None));
                let Some(value) = self.cst.node_children(st).last() else {
                    return Type::Void;
                };
                let actual = self.expr_ty(value, declared.as_ref());
                if let Some(d) = &declared {
                    self.expect_type(self.span(value), d, &actual);
                }
                let bound = declared.unwrap_or(actual);
                if let Some(name) = self.idents(st).first().copied() {
                    if let Some(scope) = self.scopes.last_mut() {
                        scope.insert(name.to_string(), bound);
                    }
                }
                Type::Void
            }
            K::BindStmt => {
                // `bind <外设> = Fake…(…)`：**只允许在 test 块里**。
                // 这条以前没人查 —— 写在生产代码里会**静默生效**（把外设悄悄换成替身），
                // 属于最坏的一类问题：不报错、行为却变了。
                if !self.in_test {
                    self.diag(
                        "E2005",
                        self.span(st),
                        &[("what", "bind 测试替身".to_string())],
                    );
                }
                // 左值：本包外设名（`led`）或**跨包外设路径**（`board.led1`，task-50）。
                // 解析不出来的名字由 E2001 兜住。
                let lhs = self.bind_lhs(st);
                let rhs = self.cst.node_children(st).last();
                let fake = rhs
                    .and_then(|r| self.cst.first_ident_where(r, self.src, zl_spec::is_fake))
                    .unwrap_or_default();
                // 解析目标：`(作用域键, 种类路径)`。
                //   · 单名 ⇒ 当前模块的 `periph` 声明（键就是名字）；
                //   · 路径 ⇒ 导入包导出的 `pub periph`（键是源码里那个路径
                //     `board.led1`）——于是 `board.led1.writes()` 的替身覆盖能按同一个键查。
                let target: Option<(String, String)> = match lhs.as_slice() {
                    [one] => match self.lookup(one) {
                        Some(Global::Periph(kind)) => Some((one.clone(), kind)),
                        _ => {
                            self.diag("E2001", self.span(st), &[("name", one.clone())]);
                            None
                        }
                    },
                    [alias, name] => {
                        let key = format!("{alias}.{name}");
                        let found = self
                            .imports
                            .get(alias)
                            .and_then(|e| e.public.get(name))
                            .cloned();
                        match found {
                            Some(Export::Periph {
                                kind,
                                pin,
                                active_low,
                                open_drain,
                            }) => {
                                // 记给 MIR：跨包外设没有运行时句柄，降级阶段要按这些属性
                                // 合成句柄（`bind` 用 ⇒ 替身句柄；生产驱动 ⇒ 带引脚真外设）。
                                self.record_cross_periph(
                                    alias,
                                    name,
                                    &kind,
                                    pin.as_ref().map(|p| (p.port, p.bit)),
                                    active_low,
                                    open_drain,
                                );
                                Some((key, kind))
                            }
                            _ => {
                                let mut d = Diagnostic::new("E2001")
                                    .span(self.span(st))
                                    .arg("name", key.clone());
                                d = d.note(format!(
                                    "`bind` 只能替换**外设**：`{alias}` 里没有名为 `{name}` 的 \
                                     `pub periph`（芯片包的 `pub pin` 是引脚能力、不是外设句柄）"
                                ));
                                self.diagnostics.push(d);
                                None
                            }
                        }
                    }
                    _ => {
                        let name = lhs.join(".");
                        let d = Diagnostic::new("E2001")
                            .span(self.span(st))
                            .arg("name", name)
                            .note(
                                "`bind` 的左值只能是本包外设名或 `别名.外设名` 两段路径\
                                 （如 `led` / `board.led1`）；更深的路径没有对应语义"
                                    .to_string(),
                            );
                        self.diagnostics.push(d);
                        None
                    }
                };
                if let (Some((key, kind)), true) = (target.as_ref(), zl_spec::is_fake(&fake)) {
                    // **族校验**（`zl_spec::also`）：替身只能替换它声明要替换的那个能力族。
                    //
                    // 以前这里不查 ⇒ `periph console: Uart(…)` + `bind console = FakeI2c()`
                    // **直接通过**，之后 `console.write(…)` 按 I²C 的方法解析、生成
                    // `zl_i2c_write(…)` —— 源码写着串口、产物却走 I²C 假总线。跨族替身
                    // 还有更隐蔽的一种：`Spi.Master` 句柄被换成 `FakeI2c` 后，两个族的
                    // 同名方法 `write` 签名不同（SPI 的 `write` 只有一个缓冲），能否解析
                    // 取决于方法名先命中哪一族 —— 报错位置离真因很远。
                    //
                    // 判据用**能力族**（`kind_of_path(..).family`）而不是种类路径：
                    // `Gpio.Output` / `Gpio.Input` 同属 `Gpio` 族，`FakeGpio` 两个都能替。
                    let want = zl_spec::kind_of_path(kind).map(|k| k.family);
                    let replaces = zl_spec::also(&fake);
                    if let Some(want) = want
                        && !replaces.contains(&want)
                    {
                        let actual = if replaces.is_empty() {
                            fake.clone()
                        } else {
                            format!("{fake}（替换 {}）", replaces.join(" / "))
                        };
                        let d = Diagnostic::new("E3001")
                            .span(self.span(st))
                            .arg("expected", want)
                            .arg("actual", actual)
                            .note(format!(
                                "`bind` 的右值必须是**替换该外设能力族**的替身：\
                                 `{key}` 是 `{kind}`（{want} 族）"
                            ));
                        self.diagnostics.push(d);
                    }
                    // 该键在**当前作用域内**的类型换成替身 —— 于是 `led.writes()` /
                    // `board.led1.writes()` 只有在 bind 过之后才解析得到
                    //（规范约束靠类型系统保证，而不是靠运行时检查）。
                    if let Some(scope) = self.scopes.last_mut() {
                        scope.insert(key.clone(), Type::Periph(fake.clone()));
                    }
                }
                if let Some(e) = rhs {
                    self.expr_ty(e, Some(&Type::Error));
                }
                Type::Void
            }
            K::AssignStmt => {
                let kids: Vec<NodeId> = self.cst.node_children(st).collect();
                // 只读数组形参：能读、不能写（写不了 → 不需要别名分析）
                if let Some(lhs) = kids.first() {
                    // `a[i] = …` 的基底是第一个子节点；`a = …` 就是它自己
                    let base = if self.cst.kind(*lhs) == K::IndexExpr {
                        self.cst.node_children(*lhs).next().unwrap_or(*lhs)
                    } else {
                        *lhs
                    };
                    let path = self.path_names(base);
                    if path.len() == 1 && self.readonly_params.contains(path[0]) {
                        let span = self.span(*lhs);
                        let what = format!(
                            "写数组形参 `{}`（数组形参是**只读**的：能读、不能写；要写请等受限 `inout`）",
                            path[0]
                        );
                        let d = Diagnostic::new("E8002").span(span).arg("what", what);
                        self.diagnostics.push(d);
                    }
                }
                let lt = kids
                    .first()
                    .map(|l| self.place_ty(*l))
                    .unwrap_or(Type::Error);
                if let Some(r) = kids.last() {
                    let rt = self.expr_ty(*r, Some(&lt));
                    self.expect_type(self.span(*r), &lt, &rt);
                }
                // 赋值**不是表达式**：语句本身的类型恒为 `Void`。
                // 以前这里 `return rt`，于是"以赋值结尾的块"会被当成有值 ——
                // `match` 各分支体因此类型不一致，报错位置与措辞都会指错地方。
                Type::Void
            }
            K::AssertStmt => {
                if let Some(e) = self.cst.node_children(st).next() {
                    let t = self.expr_ty(e, Some(&Type::Bool));
                    self.expect_type(self.span(e), &Type::Bool, &t);
                }
                Type::Void
            }
            K::PanicStmt => Type::Void,
            K::ExprStmt => {
                if let Some(e) = self.cst.node_children(st).last() {
                    return self.expr_ty(e, expected);
                }
                Type::Void
            }
            K::CriticalStmt => {
                if let Some(b) = self.cst.child_of_kind(st, K::Block) {
                    return self.block_ty(b, None);
                }
                Type::Void
            }
            // `loop`：体里允许 `break` / `continue`（循环深度 +1）
            K::LoopStmt => {
                if let Some(b) = self.cst.child_of_kind(st, K::Block) {
                    self.loop_depth += 1;
                    let t = self.block_ty(b, None);
                    self.loop_depth -= 1;
                    return t;
                }
                Type::Void
            }
            K::WhileStmt => {
                if let Some(c) = self
                    .cst
                    .node_children(st)
                    .find(|n| self.cst.kind(*n) != K::Block)
                {
                    let t = self.expr_ty(c, Some(&Type::Bool));
                    self.expect_type(self.span(c), &Type::Bool, &t);
                }
                if let Some(b) = self.cst.child_of_kind(st, K::Block) {
                    self.loop_depth += 1;
                    let t = self.block_ty(b, None);
                    self.loop_depth -= 1;
                    return t;
                }
                Type::Void
            }
            // `break` / `continue`：只能在循环体内（否则报 E2001，与"未解析的引用"同为使用错误）
            K::BreakStmt | K::ContinueStmt => {
                if self.loop_depth == 0 {
                    let span = self.span(st);
                    let d = Diagnostic::new("E2001")
                        .span(span)
                        .arg("name", "break/continue（只能在循环体内）");
                    self.diagnostics.push(d);
                }
                Type::Void
            }
            // `for i in 起点..终点 { … }`：受限 for（只支持整数半开区间）
            K::ForStmt => {
                let idents: Vec<String> = self
                    .cst
                    .token_children(st)
                    .filter(|t| t.kind == K::Ident)
                    .map(|t| t.text(self.src).to_string())
                    .collect();
                let var = idents.get(1).cloned().unwrap_or_else(|| "_".to_string());
                // 起点与终点：两个表达式节点（跳过块）
                let bounds: Vec<NodeId> = self
                    .cst
                    .node_children(st)
                    .filter(|n| self.cst.kind(*n) != K::Block)
                    .collect();
                let mut ty = Type::Int(IntTy::U16);
                for (i, b) in bounds.iter().enumerate() {
                    let inferred = if i == 0 { None } else { Some(&ty) };
                    let t = self.expr_ty(*b, inferred);
                    if i == 0 {
                        ty = t.clone();
                    }
                    if !matches!(t, Type::Error | Type::Void) {
                        if i > 0 {
                            // 终点必须与起点同类型：区间是同一类型的两个端点
                            self.expect_type(self.span(*b), &ty, &t);
                        }
                        if !matches!(
                            ty,
                            Type::Int(IntTy::U8)
                                | Type::Int(IntTy::U16)
                                | Type::Int(IntTy::U32)
                                | Type::Int(IntTy::I8)
                                | Type::Int(IntTy::I16)
                                | Type::Int(IntTy::I32)
                        ) {
                            // 参数名必须与 E3001 模板的 `{expected}` / `{actual}` 对上
                            self.diag(
                                "E3001",
                                self.span(st),
                                &[("expected", "整数类型".to_string()), ("actual", ty.name())],
                            );
                        }
                    }
                }
                // 循环变量在循环体的作用域里；体里**不许再声明同名**（脱糖后是同一个局部）
                if let Some(b) = self.cst.child_of_kind(st, K::Block) {
                    if self
                        .cst
                        .children_of_kind(b, K::LetStmt)
                        .iter()
                        .any(|l| self.idents(*l).first().map(|n| *n == var).unwrap_or(false))
                    {
                        let span = self.span(b);
                        let d = Diagnostic::new("E2002").span(span).arg("name", var.clone());
                        self.diagnostics.push(d);
                    }
                    self.scopes.push(HashMap::from([(var, ty)]));
                    self.loop_depth += 1;
                    let t = self.block_ty(b, None);
                    self.loop_depth -= 1;
                    self.scopes.pop();
                    return t;
                }
                Type::Void
            }
            _ => Type::Void,
        }
    }

    fn place_ty(&mut self, node: NodeId) -> Type {
        // 数组元素（`state.buf[i] = …`）不需要特例：下面会走 `expr_ty`，
        // 它返回元素类型、记录基底类型并做常量越界检查（`E4002`）。
        // 记录字段：`state.p.x = …` / `p.x = …`（逐级取字段）
        let path = self.path_names(node);
        if let Some(t) = self.member_path_ty(&path) {
            return t;
        }
        if path.first().copied() == Some("state") {
            if let Some(field) = path.get(1) {
                return self.state_field_ty(field);
            }
        }
        self.expr_ty(node, Some(&Type::Error))
    }

    fn state_field_ty(&mut self, field: &str) -> Type {
        let Some(state) = self
            .items
            .iter()
            .find(|i| i.kind == ItemKind::State)
            .map(|i| i.node)
        else {
            // 用了 `state.<字段>` 却没有 `state` 声明：必须报出来。
            // 否则会一路漏到后端（生成的 C 引用不存在的 `zl_state`），
            // 用户看到的是"C 编译失败"而不是"你没声明 state"。
            if !self.reported_missing_state {
                self.reported_missing_state = true;
                let d = Diagnostic::new("E2001").arg("name", "state").note(
                    "本模块没有 `state` 声明；`state` 是状态单例，只能在根模块声明一次".to_string(),
                );
                self.diagnostics.push(d);
            }
            return Type::Error;
        };
        if let Some(Type::Record(r)) = self.types.get(&state).cloned() {
            if let Some((_, t)) = r.fields.iter().find(|(n, _)| n == field) {
                return t.clone();
            }
            // 字段不存在：列出可用字段，别让用户猜
            let d = Diagnostic::new("E2001")
                .arg("name", format!("state.{field}"))
                .note(format!(
                    "`state` 的字段是：{}",
                    r.fields
                        .iter()
                        .map(|(n, _)| n.as_str())
                        .collect::<Vec<_>>()
                        .join("、")
                ));
            self.diagnostics.push(d);
        }
        Type::Error
    }

    // ── 表达式 ──────────────────────────────────────────────────────────

    fn expr_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let ty = match self.cst.kind(node) {
            K::Literal => self.literal_ty(node, expected),
            K::NameRef => self.name_ty(node),
            K::IndexExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let bt = kids
                    .first()
                    .map(|b| self.expr_ty(*b, Some(&Type::Error)))
                    .unwrap_or(Type::Error);
                let idx_ty = Type::Int(IntTy::U32);
                if let Some(i) = kids.get(1) {
                    // 下标放宽为任意整数类型（无符号/有符号都行；后端按 u32 做越界检查）
                    let t = self.expr_ty(*i, Some(&idx_ty));
                    if !t.is_int() && !t.is_error() {
                        let actual = t.name();
                        self.diag(
                            "E3001",
                            self.span(*i),
                            &[("expected", "整数下标".to_string()), ("actual", actual)],
                        );
                    }
                    // 常量下标：编译期越界检查（动态下标由后端插入运行期检查）
                    if let (Type::Array(_, Some(len)), Some(v)) = (&bt, self.int_value(*i)) {
                        if v < 0 || v >= i128::from(*len) {
                            let value = v.to_string();
                            let len = len.to_string();
                            self.diag("E4002", self.span(*i), &[("value", value), ("len", len)]);
                        }
                    }
                }
                match bt {
                    Type::Array(e, _) => *e,
                    // `Buf` 的下标读的是**数据区**（`b[i]`，0 <= i < 容量）。
                    // 长度不参与下标检查：`b.len()` 是"写了多少"，容量才是越界边界
                    //（与 C 的数组一致；写到哪由 `write_*` 负责）。
                    Type::Buf(cap) => {
                        if let Some(i) = kids.get(1) {
                            if let Some(v) = self.int_value(*i) {
                                if v < 0 || v >= i128::from(cap) {
                                    let value = v.to_string();
                                    let len = cap.to_string();
                                    self.diag(
                                        "E4002",
                                        self.span(*i),
                                        &[("value", value), ("len", len)],
                                    );
                                }
                            }
                        }
                        Type::Int(IntTy::U8)
                    }
                    Type::Error => Type::Error,
                    other => {
                        let actual = other.name();
                        self.diag(
                            "E3001",
                            self.span(node),
                            &[("expected", "数组".to_string()), ("actual", actual)],
                        );
                        Type::Error
                    }
                }
            }
            K::MemberExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let bt = kids
                    .first()
                    .map(|b| self.expr_ty(*b, Some(&Type::Error)))
                    .unwrap_or(Type::Error);
                let member = self
                    .cst
                    .token_children(node)
                    .filter(|t| t.kind == K::Ident)
                    .nth(1)
                    .map(|t| t.text(self.src).to_string());
                match (bt, member) {
                    (Type::Record(r), Some(m)) => r
                        .fields
                        .iter()
                        .find(|(n, _)| *n == m)
                        .map(|(_, t)| t.clone())
                        .unwrap_or(Type::Error),
                    _ => Type::Error,
                }
            }
            K::CastExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let src_ty = kids
                    .first()
                    .map(|n| self.expr_ty(*n, Some(&Type::Error)))
                    .unwrap_or(Type::Error);
                let target = kids
                    .iter()
                    .rev()
                    .find(|n| self.cst.kind(**n) == K::TypeExpr)
                    .map(|n| self.type_from_node(*n, None))
                    .unwrap_or(Type::Error);
                if src_ty.can_cast_to(&target) {
                    // **常量窄化越界 ⇒ 编译期 E4001**（规范"E4001 覆盖常量情形"）。
                    // 只对能确定值的情形（字面量 / 本模块整型常量名）报；复杂常量表达式
                    // 走运行期检查（`Expr::CastChecked`），报告里登记这个边界。
                    if let (Type::Int(src_i), Type::Int(dst_i)) = (&src_ty, &target)
                        && dst_i.bits() < src_i.bits()
                        && let Some(v) = kids.first().and_then(|n| self.const_int_of(*n))
                        && (v < dst_i.min() || v > dst_i.max())
                    {
                        let name = dst_i.name().to_string();
                        self.diag(
                            "E4001",
                            self.span(node),
                            &[("type", name), ("value", v.to_string())],
                        );
                    }
                    target
                } else {
                    self.diag(
                        "E3001",
                        self.span(node),
                        &[("expected", target.name()), ("actual", src_ty.name())],
                    );
                    Type::Error
                }
            }
            K::UnaryExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let is_not = self.cst.token_children(node).any(|t| t.kind == K::KwNot);
                let is_tilde = self.cst.token_children(node).any(|t| t.kind == K::Tilde);
                let t = kids
                    .last()
                    .map(|n| self.expr_ty(*n, expected))
                    .unwrap_or(Type::Error);
                if is_not {
                    let span = self.span(node);
                    self.expect_type(span, &Type::Bool, &t);
                    Type::Bool
                } else if is_tilde {
                    // `~` 只作用于整数：`not` 是逻辑非，两者各管一摊（一个符号一种语义）
                    let span = self.span(node);
                    if !matches!(t, Type::Int(_) | Type::Error) {
                        self.expect_type(span, &Type::Int(crate::ty::IntTy::U8), &t);
                        Type::Error
                    } else {
                        t
                    }
                } else {
                    t
                }
            }
            K::BinaryExpr => self.binary_ty(node, expected),
            K::ParenExpr => self
                .cst
                .node_children(node)
                .next()
                .map(|n| self.expr_ty(n, expected))
                .unwrap_or(Type::Error),
            K::ArrayLit => self.array_ty(node, expected),
            K::IfExpr => self.if_ty(node, expected),
            K::MatchExpr => self.match_ty(node, expected),
            K::CallExpr => self.call_ty(node, expected),
            K::Block => self.block_ty(node, expected),
            _ => Type::Error,
        };
        // 编译期可求值的 `str`（字面量 / 常量 / `++` 折叠）在这里统一登记：
        // MIR 只消费这份字节，不再自己解一遍转义表（两处实现必然漂移）。
        if matches!(ty, Type::Str) {
            let _ = self.str_value(node);
        }
        self.types.insert(node, ty.clone());
        ty
    }

    fn literal_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let kind = self.cst.token_children(node).next().map(|t| t.kind);
        match kind {
            Some(K::Int) => {
                let text = self.token_text(node, K::Int).unwrap_or("");
                let (value, suffix) = parse_int_literal(text);
                if let Some(i) = suffix.and_then(IntTy::parse) {
                    let ty = Type::Int(i);
                    self.check_int_range(node, &ty, value);
                    return ty;
                }
                match expected {
                    // 上下文未知（外设参数等）：不抱怨缺少类型
                    Some(t) if t.is_error() => Type::Error,
                    Some(Type::Int(i)) => {
                        let ty = Type::Int(*i);
                        self.check_int_range(node, &ty, value);
                        ty
                    }
                    // 数组字段可用 `0` 零填充
                    Some(Type::Array(elem, len)) if value == Some(0) => {
                        Type::array((**elem).clone(), *len)
                    }
                    // `Buf` 也接受 `0` 零填充（与数组同一条"零初始化"规则）
                    Some(Type::Buf(n)) if value == Some(0) => Type::Buf(*n),
                    Some(other) => {
                        let other = other.clone();
                        self.diag(
                            "E3001",
                            self.span(node),
                            &[("expected", other.name()), ("actual", "整数".to_string())],
                        );
                        Type::Error
                    }
                    None => {
                        self.diag("E1004", self.span(node), &[]);
                        Type::Error
                    }
                }
            }
            Some(K::Duration) => Type::Duration,
            Some(K::Float) => Type::Float,
            Some(K::Str) => {
                // `str` 的承诺是「**UTF-8** 字节序列 + 显式长度」。`\xFF` 这类转义
                // 解出来不是合法 UTF-8 —— 要么报错，要么假装没事。选**报错**，理由：
                //   · `str` 的语义（以及将来任何"按字符看"的操作）依赖它是 UTF-8；
                //   · 要发任意字节，语言本来就有正确的形态：`u8[N]` 数组字面量；
                //   · 静默允许会让 `len()` 的语义（字节数 vs 字符数）变成暗雷。
                // `dbg` 的标签**不校验**：调试打印承诺逐字节，`"\xFF"` 是合法标签。
                if !self.in_dbg_label {
                    if let Some(raw) = self.token_text(node, K::Str) {
                        let bytes = decode_str_literal(raw);
                        if let Err(e) = std::str::from_utf8(&bytes) {
                            let at = e.valid_up_to();
                            let bad = bytes.get(at).copied().unwrap_or(0);
                            let mut d = Diagnostic::new("E3001")
                                .span(self.span(node))
                                .arg("expected", "合法的 UTF-8（`str` 的语义）")
                                .arg("actual", format!("第 {at} 字节 0x{bad:02X} 不是 UTF-8"))
                                .note(
                                    "`str` 是不可变的 **UTF-8** 字节序列（长度显式、没有 NUL）；\
                                     要发任意字节（二进制协议、GBK 文本等）请用 `u8[N]` 数组字面量\
                                     （`[0xFFu8, 0x00u8]`），它逐字节原样、不要求 UTF-8"
                                        .to_string(),
                                );
                            // 把具体是哪一段源码标出来（用户要改的是这个字面量）
                            d = d.note(format!("这个字面量：{raw}"));
                            self.diagnostics.push(d);
                        }
                        self.str_values.insert(node, bytes);
                    }
                }
                Type::Str
            }
            Some(K::KwTrue) | Some(K::KwFalse) => Type::Bool,
            _ => Type::Error,
        }
    }

    fn check_int_range(&mut self, node: NodeId, ty: &Type, value: Option<i128>) {
        if let (Type::Int(i), Some(v)) = (ty, value) {
            if v < i.min() || v > i.max() {
                let name = i.name().to_string();
                let shown = v.to_string();
                self.diag(
                    "E4001",
                    self.span(node),
                    &[("type", name), ("value", shown)],
                );
            }
        }
    }

    fn name_ty(&mut self, node: NodeId) -> Type {
        let path = self.path_names(node);
        let Some(first) = path.first().copied() else {
            return Type::Error;
        };
        // 记录字段访问：`p.x`、`state.p.x`、`state.p.q.x`（逐级取字段）
        if let Some(t) = self.member_path_ty(&path) {
            return t;
        }
        // **类型名当字段基用**（`S.n`，S 是 state/记录/联合类型名）：语言层就该报。
        //
        // 以前这条规则只在 **MIR/codegen** 报，而且挂在 `E8002`（"后端尚不支持该构造"）下 ——
        // 两处都不对：①`zl check`（编辑器只看 HIR）说"无问题"，用户在编辑器里看不到；
        // ②它根本不是后端限制，是语言写法错误。现在在 HIR 报，并给出「该怎么写」的提示。
        if path.len() >= 2
            && matches!(
                self.lookup(first),
                // `type X = …` 与 `state S = …` 都是类型名：拿它们当字段基都是这个错
                Some(Global::Type) | Some(Global::State)
            )
        {
            // 分层：**结构化数据进 arg**（JSON 消费者拿 `name`）、**给人读的话进 note**。
            // 早先把整句提示塞进 arg，文本里就渲染成 `= detail: name=S 是类型名…` —— 难读。
            let d = Diagnostic::new("E2001")
                .span(self.span(node))
                .arg("name", first)
                .note(format!(
                    "`{first}` 是类型名，不能这样取字段：状态字段请写 `state.<字段>`；若它是个局部值，先 `let x: {first} = …` 再用 `x.<字段>`"
                ));
            self.diagnostics.push(d);
            return Type::Error;
        }
        if first == "state" {
            if let Some(field) = path.get(1) {
                return self.state_field_ty(field);
            }
            return Type::Error;
        }
        if path.len() == 1 {
            if let Some(t) = self.lookup_local(first) {
                return t;
            }
        }
        // 跨模块：`board.LEVEL` / `board.night`
        if path.len() == 2 {
            if let Some(exports) = self.imports.get(first).cloned() {
                return self.imported_ty(&exports, first, path[1], node);
            }
        }
        match self.lookup(first) {
            Some(Global::Const(t)) if path.len() == 1 => t,
            Some(Global::Fn { ret, .. }) => ret,
            // **纯语言规则上移到 HIR**（S3）：外设/引脚名在 HIR 里就是**它的句柄类型**。
            //
            // 这样"能不能这么用"由**位置**决定 —— 由期望类型检查统一判定：
            //   · `drive(led, true)`（形参是句柄）→ 合法；
            //   · `fn f() -> u16 { led }` → 期望 u16、实际 `Gpio.Output` → E3001。
            // 以前这里返回 `Type::Error`（**静默**），规则只剩 MIR 报 —— 于是
            // `zl check`（编辑器只看 HIR）说"无问题"、构建才报，编辑器里看不到。
            // 教训：一开始我在这里直接报 E8002，立刻被"句柄当参数传"的既有测试打回 ——
            // 规则要**位置感知**，而期望类型检查本来就是干这个的。
            Some(Global::Periph(p)) | Some(Global::Pin(p)) => Type::Periph(p.clone()),
            Some(_) => Type::Error,
            None => {
                // 联合变体可当值用：`state.phase == Green`（含跨模块类型）
                if let Some(t) = self.variant_union(first) {
                    return t;
                }
                // 调试点名：`dbg.*` 的名字来自 `periph dbg: Dbg on <串口>` 声明。
                // 直接说"该怎么写"比 `E2001 未声明的名字 dbg` 有用得多（这也是
                // "显式绑定串口"那条设计在报错层面的落点）。
                if first == "dbg" && path.len() >= 2 && self.lookup("dbg").is_none() {
                    let d = Diagnostic::new("E2006")
                        .span(self.span(node))
                        .arg("name", "dbg")
                        .note(
                            "调试打印要先显式绑定串口，例如：\
                             `periph dbg: Dbg on console`（`console` 是已声明的 `Uart` 外设）"
                                .to_string(),
                        );
                    self.diagnostics.push(d);
                    return Type::Error;
                }
                if !self.suppress_unresolved && !self.in_dbg_args {
                    let name = first.to_string();
                    self.diag("E2001", self.span(node), &[("name", name)]);
                }
                Type::Error
            }
        }
    }

    /// 变参方法的实参检查（`spec/stdlib.md` §2.5）。
    ///
    /// 规则（两档都执行；release 档只是**不检查未解析名**，类型错误照报）：
    /// - `any`（`dbg.println`）：实参可以是字符串字面量（原样打印或作为紧邻数值的标签），
    ///   可以是 `bool` 或任意宽度的整数（u8/u16/u32/u64/i8/i16/i32/i64 都行 ——
    ///   "每个实参的类型与宽度在编译期定"）。**裸整数字面量默认 `u32`**：
    ///   十进制/十六进制都按 u32 取值、宽度进生成代码，不需要用户写后缀。
    /// - `hex`（`dbg.print_hex`）：实参必须**成对**（标签字符串 + 整数值），至少一对。
    fn variadic_args_ty(&mut self, flavor: &str, actual: &[NodeId], node: NodeId) -> Type {
        // `in_dbg_args` 的唯一含义：**release 档**里 `dbg.*` 实参中的未解析名不报错
        // （那些语句会被整段剔除，名字本来就可能只为调试存在）。debug 档**照常全量检查** ——
        // 这正是 `ModuleInput::debug` 的文档承诺，也是「`zl check`（一律 debug 档）与
        // `zl build` 结论一致」的落点：以前它恒为真，于是 `dbg.println("t=", nosuchvalue)`
        // 在 `zl check` 下"无问题"，而 `zl build` 报的是**误导性的** `E8002`
        //（"把 nosuchvalue 当值使用"，指向生成阶段而不是名字本身）。
        let outer = self.in_dbg_args;
        let outer_label = self.in_dbg_label;
        self.in_dbg_args = !self.debug;
        self.in_dbg_label = true;
        let int_like = |t: &Type| matches!(t, Type::Int(_) | Type::Bool | Type::Error);
        let str_like = |t: &Type| matches!(t, Type::Str | Type::Error);
        if flavor == "hex" {
            if actual.is_empty() || actual.len() % 2 != 0 {
                let span = self.span(node);
                self.diag(
                    "E3001",
                    span,
                    &[
                        (
                            "expected",
                            "成对的实参（标签字符串 + 整数值），至少一对".to_string(),
                        ),
                        ("actual", format!("{} 个实参", actual.len())),
                    ],
                );
            }
            let mut i = 0usize;
            while i < actual.len() {
                let label = self.expr_ty(actual[i], Some(&Type::Str));
                let span = self.span(actual[i]);
                if !str_like(&label) {
                    let actual = label.name();
                    self.diag(
                        "E3001",
                        span,
                        &[
                            ("expected", "字符串字面量（十六进制标签）".to_string()),
                            ("actual", actual),
                        ],
                    );
                }
                // 数值按 u32 定型：`print_hex("t=", 0x4D2)` 不写后缀也合法，且宽度进生成代码
                let want = Type::Int(IntTy::U32);
                if let Some(v) = actual.get(i + 1) {
                    let vt = self.expr_ty(*v, Some(&want));
                    let span = self.span(*v);
                    if !int_like(&vt) {
                        let actual = vt.name();
                        self.diag(
                            "E3001",
                            span,
                            &[("expected", "整数".to_string()), ("actual", actual)],
                        );
                    }
                }
                i += 2;
            }
        } else {
            for a in actual {
                let t = self.expr_ty(*a, Some(&Type::Int(IntTy::U32)));
                let span = self.span(*a);
                if str_like(&t) || int_like(&t) {
                    continue; // 字符串（标签/原样打印）或数值（按各自宽度转十进制）
                }
                let got = t.name();
                self.diag(
                    "E3001",
                    span,
                    &[
                        (
                            "expected",
                            "字符串字面量 / bool / u8..u64 / i8..i64".to_string(),
                        ),
                        ("actual", got),
                    ],
                );
            }
        }
        self.in_dbg_args = outer;
        self.in_dbg_label = outer_label;
        Type::Void
    }

    /// 检查外设方法调用：实参个数与类型、返回类型。
    fn periph_method_ty(
        &mut self,
        kind_path: &str,
        handle: &str,
        method: &str,
        node: NodeId,
        args: Option<NodeId>,
        expected: Option<&Type>,
    ) -> Type {
        // 注意：**这里不排除替身** —— `bind led = FakeGpio()` 之后 `led.writes()`
        // 正是走这条路（名字在作用域里是 `Type::Periph("FakeGpio")`）。
        // 替身不得当**外设种类**用的不变量，由 `check_periph` 守。
        let Some(kind) = zl_spec::kind_of_path(kind_path) else {
            let span = self.span(node);
            let what = kind_path.to_string();
            self.diag("E9208", span, &[("name", what)]);
            self.check_args_unknown(args);
            return Type::Error;
        };
        let Some(m) = zl_spec::method(kind.family, method) else {
            let span = self.span(node);
            let name = format!("{handle}.{method}");
            let mut d = Diagnostic::new("E2001")
                .span(span)
                .arg("name", name.clone());
            if let Some(note) = pending_method_note(kind.family, method) {
                d = d.note(note);
            } else if is_fake_query_method(method) {
                // 最常见的"未解析方法"之一：用户没 `bind` 就查替身计数。
                // 直说"缺 bind"比"未解析的引用"有用得多（spec/stdlib.md §1.1 的四条硬规矩）。
                d = d.note(format!(
                    "`{method}()` 是**测试替身**的查询方法：在 `test` 块里先 \
                     `bind {handle} = FakeGpio()` / `FakeUart()` / `FakeI2c()` / `FakeSpi()` / \
                     `FakeAnalog()`（见 `spec/stdlib.md` §1.1）；生产代码里没有这些方法"
                ));
            }
            self.diagnostics.push(d);
            self.check_args_unknown(args);
            return Type::Error;
        };
        let actual: Vec<NodeId> = args
            .map(|a| {
                self.cst
                    .children_of_kind(a, K::Arg)
                    .into_iter()
                    .filter_map(|g| self.cst.node_children(g).last())
                    .collect()
            })
            .unwrap_or_default();
        if !m.variadic.is_empty() {
            // **变参方法**（只有调试打印 `dbg.println` / `dbg.print_hex`）：实参个数不定，
            // 每个实参的类型与宽度在**编译期**定死（`spec/stdlib.md` §2.5），运行期不解析格式串。
            return self.variadic_args_ty(m.variadic, &actual, node);
        }
        if actual.len() != m.params.len() {
            let span = self.span(node);
            self.diag(
                "E3001",
                span,
                &[
                    ("expected", format!("{} 个实参", m.params.len())),
                    ("actual", format!("{} 个实参", actual.len())),
                ],
            );
        }
        let mut inout_places: Vec<String> = Vec::new();
        for (i, e) in actual.iter().enumerate() {
            let Some(p) = m.params.get(i) else { continue };
            // spec 的 **`accepts`：实参类型集合**（`Uart.write`/`write_line` 收
            // `str`/`u8[]`/`u8`/`u16`/`u32`）。非空时走集合校验，`params` 仍表示
            // 「主签名」（切片 = C 侧指针+长度，C 模板按它展开）。
            if !m.accepts.is_empty() {
                self.check_arg_accepts(self.span(*e), m.accepts, *e);
                continue;
            }
            let want = if p.slice {
                // 切片：实参必须是数组，元素类型一致
                Type::array(std_ty(p.ty), None)
            } else if !p.ty.is_ctx() {
                std_ty(p.ty)
            } else {
                Type::Error // 上下文相关：不检查
            };
            let t = self.expr_ty(*e, Some(&want));
            let span = self.span(*e);
            if p.slice {
                match &t {
                    Type::Array(elem, _) if **elem == std_ty(p.ty) => {}
                    // `str` 是只读字节视图：可以传给 `in u8[]`（零拷贝）。
                    // 但 `inout u8[]` 是要写的 —— 明确拒绝，并说清替代方案。
                    Type::Str if std_ty(p.ty) == Type::Int(IntTy::U8) => {
                        if p.mode == zl_spec::StdMode::InOut {
                            let mut d = Diagnostic::new("E3001")
                                .span(span)
                                .arg("expected", "可写数组 u8[]（inout）")
                                .arg("actual", "str（只读视图）")
                                .note(
                                    "`str` 是只读视图，不能当可变数组用：要攒数据请用 `Buf`（固定缓冲，`write_*` 有界写入）"
                                        .to_string(),
                                );
                            d = d.note(
                                "只读收字节的位置（例如 `Uart.write(in u8[])`）可以直接传 `str`"
                                    .to_string(),
                            );
                            self.diagnostics.push(d);
                        }
                    }
                    Type::Error => {}
                    other => {
                        let want_name = format!("{}[]", std_ty(p.ty).name());
                        let actual = other.name();
                        self.diag(
                            "E3001",
                            span,
                            &[("expected", want_name), ("actual", actual)],
                        );
                    }
                }
            } else {
                self.check_arg_type(span, &want, &t, p.mode == zl_spec::StdMode::InOut, *e);
            }
            // `inout` 实参必须是可写位置，且同一次调用里不得互为别名（E7002）
            if p.mode == zl_spec::StdMode::InOut {
                let place = self.path_names(*e).join(".");
                if place.is_empty() {
                    let actual = t.name();
                    self.diag(
                        "E3001",
                        span,
                        &[
                            ("expected", "可写位置（inout 实参）".to_string()),
                            ("actual", actual),
                        ],
                    );
                } else if inout_places.contains(&place) {
                    self.diag("E7002", span, &[]);
                } else {
                    inout_places.push(place);
                }
            }
        }
        // 返回类型：`ctx` 由上下文决定；内建联合按规范合成
        let t = match &m.ret {
            zl_spec::StdRet::Ctx => expected.cloned().unwrap_or(Type::Error),
            zl_spec::StdRet::Ty(t) => std_ty(*t),
            zl_spec::StdRet::Union(_) => self.builtin_union(&m.ret),
        };
        self.types.insert(node, t.clone());
        t
    }

    /// 合成规范里的内建联合（`u16 | Empty` → `ZlRet_Ok_u16_Empty`），并登记变体名。
    fn builtin_union(&mut self, ret: &zl_spec::StdRet) -> Type {
        let variants = zl_spec::union_variants(ret);
        let name = zl_spec::union_name(&variants);
        if let Some(t) = self.type_cache.get(&name) {
            return t.clone();
        }
        let vs: Vec<(String, Option<Type>)> = variants
            .iter()
            .map(|(vn, vt)| (vn.clone(), vt.map(std_ty)))
            .collect();
        let ty = Type::Union(UnionTy {
            name: name.clone(),
            variants: vs.clone(),
        });
        for (vn, _) in &vs {
            self.variants.entry(vn.clone()).or_insert(name.clone());
        }
        self.type_cache.insert(name, ty.clone());
        ty
    }

    /// 整数字面量的值（非字面量返回 `None`）。
    fn int_literal(&self, node: NodeId) -> Option<i128> {
        let mut n = node;
        if self.cst.kind(n) == K::ParenExpr {
            n = self.cst.node_children(n).next()?;
        }
        if self.cst.kind(n) != K::Literal {
            return None;
        }
        let t = self.cst.token_children(n).next()?;
        if t.kind != K::Int {
            return None;
        }
        parse_int_literal(t.text(self.src)).0
    }

    /// **编译期可确定的整数值**（`as` 窄化检查用）：字面量 / 括号 / 一元负号 /
    /// 本模块已登记的整型常量名。其它形态 ⇒ `None`（交给运行期检查）。
    fn const_int_of(&self, node: NodeId) -> Option<i128> {
        match self.cst.kind(node) {
            K::Literal => self.int_literal(node),
            K::ParenExpr => self
                .cst
                .node_children(node)
                .next()
                .and_then(|n| self.const_int_of(n)),
            K::UnaryExpr => {
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let neg = self.cst.token_children(node).any(|t| t.kind == K::Minus);
                let v = self.const_int_of(*kids.last()?)?;
                if neg { Some(-v) } else { Some(v) }
            }
            K::NameRef => {
                let path = self.path_names(node);
                match path.as_slice() {
                    [one] => self.const_ints.get(*one).copied(),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// 是否是**无后缀**整数字面量（`write(123)` 这种；`write(123u8)` 不算）。
    ///
    /// `accepts` 校验要据此决定"给哪个候选类型当期望类型"：有后缀的字面量自己带类型，
    /// 无后缀的必须靠上下文定型（否则会报 `E1004 整数没有默认类型`）。
    fn untyped_int_literal(&self, node: NodeId) -> bool {
        let mut n = node;
        if self.cst.kind(n) == K::ParenExpr {
            let Some(inner) = self.cst.node_children(n).next() else {
                return false;
            };
            n = inner;
        }
        if self.cst.kind(n) != K::Literal {
            return false;
        }
        let Some(t) = self.cst.token_children(n).next() else {
            return false;
        };
        t.kind == K::Int && parse_int_literal(t.text(self.src)).1.is_none()
    }

    /// 找某个顶层名字对应的声明节点。
    fn decl_node_of(&self, name: &str) -> Option<NodeId> {
        self.items
            .iter()
            .find(|i| i.name == name && !i.name.is_empty())
            .map(|i| i.node)
    }

    /// `periph ... on <path>` 的目标路径节点。
    fn periph_target(&self, node: NodeId) -> Option<NodeId> {
        // 结构：[pub] periph NAME : KIND [on TARGET]
        //
        // `TARGET` 有两种形状：单路径 `NameRef`（`on chip.pc13`）或**双引脚元组**
        // `PinTuple`（`on (chip.gpio4, chip.gpio5)`，task-63 的 `PwmPair` 语法糖）。
        // 两者都算"有 on"，各自的主脚节点用 [`Self::main_pin_node`] 取。
        let mut seen_kind = false;
        for child in self.cst.node_children(node) {
            match self.cst.kind(child) {
                K::NameRef if seen_kind => return Some(child),
                K::NameRef => seen_kind = true, // 第一个 NameRef 是种类
                K::PinTuple if seen_kind => return Some(child),
                _ => {}
            }
        }
        None
    }

    /// `on (a, b)` 的两根脚节点（主脚, 互补脚）；不是元组 ⇒ `None`。
    ///
    /// 仅在 `periph_target` 返回 `PinTuple` 时有意义；解析器保证一个元组里**恰好两个**
    /// `NameRef`（缺第二根脚在语法层就报 `E1000`，HIR 不必猜半截元组）。
    fn pin_tuple_parts(&self, target: NodeId) -> Option<(NodeId, NodeId)> {
        if self.cst.kind(target) != K::PinTuple {
            return None;
        }
        let parts: Vec<NodeId> = self
            .cst
            .node_children(target)
            .filter(|n| self.cst.kind(*n) == K::NameRef)
            .collect();
        match parts.as_slice() {
            [a, b] => Some((*a, *b)),
            _ => None,
        }
    }

    /// 绑定目标的**主脚**节点：元组取第一根脚，单路径就是目标本身。
    ///
    /// 主脚走的仍是原有那条路（`path_names` + `resolve_binding` + 记 `pin_bindings`）——
    /// 元组下方只负责第二根脚，所以"单脚/双引脚种类的差异"只体现在第二根脚上。
    fn main_pin_node(&self, target: NodeId) -> NodeId {
        self.pin_tuple_parts(target)
            .map(|(a, _)| a)
            .unwrap_or(target)
    }

    /// periph **体内**（`{ … }`）名为 `key` 的设置的值节点（`NAME = <expr>` 的右值）。
    ///
    /// 用途：双引脚种类的第二根脚 `pin_b = chip.gpio5`（见 `check_periph`）。
    fn periph_setting_node(&self, node: NodeId, key: &str) -> Option<NodeId> {
        let body = self.cst.child_of_kind(node, K::PeriphBody)?;
        for st in self.cst.children_of_kind(body, K::Setting) {
            let k = self
                .cst
                .node_children(st)
                .next()
                .and_then(|n| self.cst.token_children(n).find(|t| t.kind == K::Ident))
                .map(|t| t.text(self.src).to_string());
            if k.as_deref() == Some(key) {
                return self.cst.node_children(st).last();
            }
        }
        None
    }

    /// `periph` 声明里是否有 `NAME = true` 设置（如 `active_low = true`）。
    fn setting_is_true(&self, node: NodeId, key: &str) -> bool {
        let Some(args) = self.cst.child_of_kind(node, K::ArgList) else {
            return false;
        };
        for a in self.cst.children_of_kind(args, K::Arg) {
            let named = self
                .cst
                .token_children(a)
                .find(|t| t.kind == K::Ident)
                .map(|t| t.text(self.src) == key)
                .unwrap_or(false);
            if !named {
                continue;
            }
            let truthy = self
                .cst
                .node_children(a)
                .last()
                .map(|v| self.cst.token_children(v).any(|t| t.kind == K::KwTrue))
                .unwrap_or(false);
            if truthy {
                return true;
            }
        }
        false
    }

    /// 芯片包引脚表的**可读清单**（报错用）：点名的脚不存在时，把该包声明的脚全列出来。
    ///
    /// 为什么要列：只写"没有该引脚"会让用户去猜包里的脚名（`pa4` 还是 `PA4`？这颗芯片到底
    /// 有没有它？）。列出来 + 指出 `[pin.*]` 在哪个文件，用户不需要再翻别处。
    fn chip_pin_list(&self, chip: &ChipInfo) -> String {
        let mut pins: Vec<&str> = chip.pins.keys().map(String::as_str).collect();
        pins.sort_unstable();
        let total = pins.len();
        // 脚多的芯片（RP2350 这类 30+）别把一行诊断撑成几百字：超过 32 个就截断并报总数
        let shown = pins.iter().take(32).copied().collect::<Vec<_>>().join("、");
        if total > 32 {
            format!("{shown}…（共 {total} 个）")
        } else {
            format!("{shown}（共 {total} 个）")
        }
    }

    /// 解析绑定链：`on <path>` → （被绑定项的种类, 引脚, 极性）。
    ///
    /// - `chip.pc13`：别名指向芯片包 → 直接查芯片引脚表
    /// - `board.led1`：别名指向模块 → 用该模块导出里已解析好的 `pub periph`
    ///
    /// **脚名必须在芯片包的 `[pin.*]` 里**（⑦）：找不到就点名报错，并列出该包有哪些脚。
    /// 以前这里还有一条**静默**的路：`path.len() != 2` 直接返回默认绑定（不报错），
    /// 于是 `on chip.gpio.pa4` 这种写法**编得过**、生成的 `zl_pins[]` 却是 `{0xFF, 0xFF}`
    /// （cgen 对"没绑定"的占位）—— 上板才炸。现在它报 `E2001` 并说明 `on` 只收两段。
    fn resolve_binding(&mut self, path: &[&str], node: NodeId) -> Binding {
        if path.is_empty() {
            return Binding::default();
        }
        if path.len() == 1 {
            let d = Diagnostic::new("E2001")
                .span(self.span(node))
                .arg("name", path[0])
                .note(
                    "`on` 后面要写 `<包别名>.<名字>`：芯片引脚如 `chip.pa4`，\
                     板级/驱动包导出的实例如 `board.led1`"
                        .to_string(),
                );
            self.diagnostics.push(d);
            return Binding::default();
        }
        if path.len() > 2 {
            // **不接受三段以上**：芯片脚名永远是 `[pin.<一段>]`，板级名也是单段。
            // 这条以前是静默的（见函数文档），现在点名。
            let what = path.join(".");
            let note = match (path[0], self.chip.as_ref()) {
                ("chip", Some(chip)) => format!(
                    "`on` 只收两段 `<包别名>.<脚>`（`{what}` 有 {} 段，不是引脚绑定的形状）；\
                     芯片包 `{}` 声明的脚是 {}。该表在芯片包的 `chip.toml` 的 `[pin.*]` 段，\
                     脚名要与它逐字一致（大小写也算）",
                    path.len(),
                    chip.package,
                    self.chip_pin_list(chip)
                ),
                _ => format!(
                    "`on` 只收两段 `<包别名>.<名字>`（`{what}` 有 {} 段）：\
                     芯片引脚如 `chip.pa4`，板级/驱动包导出的实例如 `board.led1`",
                    path.len()
                ),
            };
            let d = Diagnostic::new("E2001")
                .span(self.span(node))
                .arg("name", what)
                .note(note);
            self.diagnostics.push(d);
            return Binding::default();
        }
        let (alias, name) = (path[0], path[1]);
        // 1) 芯片包引脚
        let is_chip = self
            .import_packages
            .get(alias)
            .zip(self.chip.as_ref().map(|c| c.package.clone()))
            .is_some_and(|(pkg, chip_pkg)| *pkg == chip_pkg);
        if is_chip {
            let chip = self.chip.clone();
            if let Some(pin) = chip.as_ref().and_then(|c| c.pin(name).cloned()) {
                // 芯片引脚本身没有极性；极性由板级包声明
                return Binding {
                    kind: None,
                    pin: Some(pin),
                    active_low: false,
                    open_drain: false,
                };
            }
            let what = format!("{alias}.{name}");
            let note = match chip.as_ref() {
                Some(c) => format!(
                    "芯片包 `{}` 的 `[pin.*]` 里没有 `{name}`：它声明的脚是 {}。\
                     `on <别名>.<脚>` 的脚名必须与芯片包 `chip.toml` 的 `[pin.*]` 段逐字相同\
                     （大小写也算）；要用这颗脚，先按手册在芯片包里补 `[pin.{name}]` 的 \
                     port / bit / caps",
                    c.package,
                    self.chip_pin_list(c)
                ),
                None => format!(
                    "`{what}` 解析不到：本次构建没有芯片包（根清单的 [dependencies] 里没有\
                     含 chip.toml 的包，或板级包没有 import 它）"
                ),
            };
            let d = Diagnostic::new("E2001")
                .span(self.span(node))
                .arg("name", what)
                .note(note);
            self.diagnostics.push(d);
            return Binding::default();
        }
        // 2) 模块导出的 `pub periph`
        if let Some(exports) = self.imports.get(alias).cloned() {
            match exports.public.get(name) {
                Some(Export::Periph {
                    kind,
                    pin,
                    active_low,
                    open_drain,
                }) => {
                    return Binding {
                        kind: Some(kind.clone()),
                        pin: pin.clone(),
                        active_low: *active_low,
                        open_drain: *open_drain,
                    };
                }
                Some(_) => {
                    let what = format!("{alias}.{name}");
                    let d = Diagnostic::new("E9010")
                        .span(self.span(node))
                        .arg("pin", what)
                        .arg("use", "periph 绑定");
                    self.diagnostics.push(d);
                    return Binding::default();
                }
                None => {
                    let what = format!("{alias}.{name}");
                    self.diag("E2001", self.span(node), &[("name", what)]);
                    return Binding::default();
                }
            }
        }
        // 单模块分析：没有包图可查，别名在这一层本来就解析不到 ⇒ 不报（宁可漏报，不误报）。
        if !self.project {
            return Binding::default();
        }
        // 3) 别名**解析不到** —— 必须报错，不许静默不绑定。
        //
        // 引脚绑定只有两条来路：芯片引脚（`chip.<脚>`）或别的模块的 `pub periph`
        // （`board.<名>`）。走到这里说明源码写错了别名。以前这里 `return
        // Binding::default()`，而 cgen 对「没绑定」发的是 `{ 0xFFu, 0xFFu, … }`
        // ⇒ `periph cs: Gpio.Output on chip.pb12` 在 `chip` 别名没登记时**编得过**，
        // 上板才炸（`zl_gpio_init_pin(0xFF,0xFF)` 点名停机/写错寄存器）。
        // 现在宁可编译失败：一个假引脚号比一条错误可怕得多。
        let what = format!("{alias}.{name}");
        let note = match (alias, self.chip.as_ref()) {
            ("chip", Some(chip)) => format!(
                "`{what}` 解析不到：芯片引脚要求本模块写 `import \"{pkg}\" as chip`",
                pkg = chip.package
            ),
            ("chip", None) => format!(
                "`{what}` 解析不到：本次构建没有芯片包（根清单的 \
                 [dependencies] 里没有含 chip.toml 的包，或板级包没有 import 它）"
            ),
            _ => format!(
                "`{alias}` 不是本模块导入的包别名：`on <别名>.<名字>` 只能绑芯片引脚\
                 或别的模块的 `pub periph`"
            ),
        };
        let d = Diagnostic::new("E2001")
            .span(self.span(node))
            .arg("name", what)
            .note(note);
        self.diagnostics.push(d);
        Binding::default()
    }

    /// 记录字段访问的类型：`p.x`、`state.p.x`、`state.p.q.x`。
    ///
    /// 返回 `None` 表示"看起来不是字段访问"（交给其它分支），
    /// 返回 `Some(Type::Error)` 表示是字段访问但字段不存在（已报 `E2001`）。
    /// `Buf` / `Buf(N)` 的容量（`N` 必须是 1..=BUF_MAX 的整数字面量）。
    ///
    /// 不写参数 ⇒ [`BUF_DEFAULT`]。写了但不是常量/越界 ⇒ `E3010`（与数组长度同一条规矩：
    /// 容量是**编译期事实**，不许运行期决定）。
    fn buf_capacity(&mut self, node: NodeId) -> Option<u32> {
        let Some(args) = self.cst.child_of_kind(node, K::TypeArgs) else {
            return Some(BUF_DEFAULT);
        };
        let Some(arg) = self.cst.node_children(args).next() else {
            return Some(BUF_DEFAULT);
        };
        let v = self
            .token_text(arg, K::Int)
            .map(parse_int_literal)
            .and_then(|(v, _)| v)
            .and_then(|v| u32::try_from(v).ok());
        match v {
            Some(v) if v == BUF_DEFAULT => Some(v),
            Some(v) if (1..=BUF_MAX).contains(&v) => {
                let d = Diagnostic::new("E3001")
                    .span(self.span(arg))
                    .arg(
                        "expected",
                        format!("`Buf`（本版本的容量固定为 {BUF_DEFAULT} 字节）"),
                    )
                    .arg("actual", format!("Buf({v})"))
                    .note(format!(
                        "本版本的 `Buf` 容量固定为 {BUF_DEFAULT} 字节（C 侧是同一个 `zl_buf` 类型，所有 `write_*` 按它做有界检查）。需要别的容量请先用 `Buf`，或在应用里声明 `u8[N]` 自己管长度"
                    ));
                self.diagnostics.push(d);
                None
            }
            _ => {
                let d = Diagnostic::new("E3010").span(self.span(arg)).note(format!(
                    "`Buf` 的容量必须是整数字面量（本版本固定 {BUF_DEFAULT} 字节）"
                ));
                self.diagnostics.push(d);
                None
            }
        }
    }

    /// `str` 方法调用（`s.len()` / `s.eq(t)` / `s.has_prefix(p)` / `s.bytes()`）。
    ///
    /// 接收者由 `receiver_ty` 判定；这里只负责方法表与实参。`bytes()` 的返回类型是
    /// **长度未知的 `u8[]`**（只读视图）——它只能传给收 `in u8[]` 的位置；要按下标读，
    /// 请先写进 `Buf`（长度是运行期的，编译期无从做下标检查）。
    fn str_method_ty(&mut self, method: &str, node: NodeId, args: Option<NodeId>) -> Type {
        let actual = self.arg_nodes(args);
        let want: Vec<Type> = match method {
            "len" | "bytes" => Vec::new(),
            "eq" | "has_prefix" => vec![Type::Str],
            _ => {
                let d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", format!("str.{method}"))
                    .note(
                        "`str` 的操作是：`len()` / `bytes()` / `eq(s)` / `has_prefix(prefix)`；\
                         拼接只在**编译期**做（`++`，操作数必须是字面量/常量）。\
                         运行期拼命令请用 `Buf`"
                            .to_string(),
                    );
                self.diagnostics.push(d);
                return Type::Error;
            }
        };
        if actual.len() != want.len() {
            let span = self.span(node);
            self.diag(
                "E3001",
                span,
                &[
                    ("expected", format!("{} 个实参", want.len())),
                    ("actual", format!("{} 个实参", actual.len())),
                ],
            );
        }
        for (i, e) in actual.iter().enumerate() {
            let w = want.get(i).cloned().unwrap_or(Type::Error);
            let t = self.expr_ty(*e, Some(&w));
            let span = self.span(*e);
            self.check_arg_type(span, &w, &t, false, *e);
        }
        match method {
            "len" => Type::Int(IntTy::U32),
            "bytes" => Type::array(Type::Int(IntTy::U8), None),
            _ => Type::Bool,
        }
    }

    /// `Buf` 方法调用（`b.write_str(s)` / `b.write_u32(n)` / `b.len()` / `b.as_str()` …）。
    ///
    /// 所有 `write_*` 返回 `bool`：`true` = 整段写入成功，`false` = **装不下、一个字节都没写**
    /// （有界、不静默截断；调用方必须处理这个返回值）。
    fn buf_method_ty(&mut self, method: &str, node: NodeId, args: Option<NodeId>) -> Type {
        let actual = self.arg_nodes(args);
        let u8t = Type::Int(IntTy::U8);
        let want: Vec<Type> = match method {
            // `write_str` 收 `str`（也接受 `u8[]` 只读视图：`s.bytes()` / 别的字节视图）
            "write_str" => vec![Type::Str],
            "write_u8" => vec![u8t.clone()],
            "write_u32" => vec![Type::Int(IntTy::U32)],
            "write_i32" => vec![Type::Int(IntTy::I32)],
            "write_hex" => vec![Type::Int(IntTy::U32), u8t.clone()],
            "len" | "as_str" | "bytes" | "clear" => Vec::new(),
            _ => {
                let d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", format!("Buf.{method}"))
                    .note(
                        "`Buf` 的操作是：`write_str(s)` / `write_u8(v)` / `write_u32(v)` / \
                         `write_i32(v)` / `write_hex(v, digits)` / `len()` / `as_str()` / \
                         `bytes()` / `clear()`；`write_*` 返回 `bool`（`false` = 装不下，\
                         一个字节都没写）"
                            .to_string(),
                    );
                self.diagnostics.push(d);
                return Type::Error;
            }
        };
        if actual.len() != want.len() {
            let span = self.span(node);
            self.diag(
                "E3001",
                span,
                &[
                    ("expected", format!("{} 个实参", want.len())),
                    ("actual", format!("{} 个实参", actual.len())),
                ],
            );
        }
        for (i, e) in actual.iter().enumerate() {
            let w = want.get(i).cloned().unwrap_or(Type::Error);
            let t = self.expr_ty(*e, Some(&w));
            let span = self.span(*e);
            if method == "write_str" {
                // 第二形态：只读字节视图（`s.bytes()` / `b.bytes()`），元素必须是 u8
                match &t {
                    Type::Array(el, _) if **el == u8t => continue,
                    _ => {}
                }
            }
            self.check_arg_type(span, &w, &t, false, *e);
        }
        match method {
            "len" => Type::Int(IntTy::U16),
            "as_str" => Type::Str,
            "bytes" => Type::array(u8t, None),
            "clear" => Type::Void,
            _ => Type::Bool,
        }
    }

    /// 方法调用的实参节点（`Arg` 包装里最后一个子节点）。
    fn arg_nodes(&self, args: Option<NodeId>) -> Vec<NodeId> {
        args.map(|a| {
            self.cst
                .children_of_kind(a, K::Arg)
                .into_iter()
                .filter_map(|g| self.cst.node_children(g).last())
                .collect()
        })
        .unwrap_or_default()
    }

    /// 一个实参的类型是否可接受（`str` 的**只读视图**规则都在这里）。
    ///
    /// 规则（`spec/stdlib.md` §6）：
    /// · `str` → `str`：可以。
    /// · `str` → `in u8[]`（只读切片）：可以，**零拷贝**视图（长度 = `str` 的字节数）。
    /// · `str` → `in u8[N]`：可以，但只接受**编译期已知长度**的 `str`，且要求 n <= N
    ///   （`u8[N]` 在 C 里退化成指针；长度在编译期就核对，运行期视图不许混进来）。
    /// · `str` → `inout u8[N]`（可变）：**报错** —— `str` 是只读视图。
    /// 按 spec 的 **`accepts`（实参类型集合）** 校验一个实参。
    ///
    /// `Uart.write`/`write_line` 既收 `str`/`u8[]`（原始字节），也收 u8/u16/u32
    /// （十进制 ASCII 文本）。类型检查**由 spec 驱动**（不能散成 HIR 里的硬编码 if）：
    ///
    /// * **无后缀整数字面量**：必须先定一个期望类型（否则 `E1004 整数没有默认类型`）——
    ///   取集合里**第一个整数类型**（本 spec 是 `u8`）当期望类型；
    /// * 其它实参：逐个候选"探测类型"（每次失败把探测期诊断回滚，与导出 `pub periph`
    ///   时"只取绑定、不重复报诊断"的既有做法同一手法）；
    /// * 全不匹配：`E3001`，`expected` 写清整个集合（如 `u8[] | u8 | u16 | u32`）。
    ///
    /// `str` 归到 `in u8[]` 候选（零拷贝只读视图；`inout` 位置仍拒绝，见上面的既有分支）。
    fn check_arg_accepts(&mut self, span: Span, accepts: &[zl_spec::StdParam], arg: NodeId) {
        // 无后缀整数字面量：给它集合里第一个整数类型当期望类型（结果是确定的）。
        if let Some(first_int) = accepts.iter().find(|p| !p.slice && p.ty.is_int())
            && self.untyped_int_literal(arg)
        {
            let want = std_ty(first_int.ty);
            let t = self.expr_ty(arg, Some(&want));
            if accepts.iter().any(|p| accepts_match(p, &t)) {
                return;
            }
            // 类型对不上（例如范围错误已由 literal_ty 报过）：仍把集合报清楚。
            self.diag_accepts_mismatch(span, accepts, &t);
            return;
        }
        // 一般情形：逐个候选探测；不匹配就回滚这次探测产生的诊断。
        let mut first_ty: Option<Type> = None;
        for cand in accepts {
            let want = accepts_want(cand);
            let before = self.diagnostics.len();
            let t = self.expr_ty(arg, Some(&want));
            if accepts_match(cand, &t) {
                return;
            }
            self.diagnostics.truncate(before);
            if first_ty.is_none() {
                first_ty = Some(t);
            }
        }
        // 全不匹配。若第一次探测得到的类型本身就是「错误」（实参内部有错，例如未声明变量），
        // 重新探测一次**保留**诊断，让真正的错误冒出来（而不是报一条级联的 E3001）。
        let first = first_ty.unwrap_or(Type::Error);
        if first.is_error() {
            let before = self.diagnostics.len();
            let want = accepts_want(&accepts[0]);
            let _ = self.expr_ty(arg, Some(&want));
            if self.diagnostics.len() > before {
                return;
            }
        }
        self.diag_accepts_mismatch(span, accepts, &first);
    }

    /// `E3001`：实参类型不在 spec 的 `accepts` 集合里；`expected` 写清整个集合。
    fn diag_accepts_mismatch(&mut self, span: Span, accepts: &[zl_spec::StdParam], actual: &Type) {
        let expected: Vec<String> = accepts
            .iter()
            .map(|p| {
                if p.slice {
                    format!("{}[]", std_ty(p.ty).name())
                } else {
                    std_ty(p.ty).name().to_string()
                }
            })
            .collect();
        self.diag(
            "E3001",
            span,
            &[
                ("expected", expected.join(" | ")),
                ("actual", actual.name()),
            ],
        );
    }

    fn check_arg_type(
        &mut self,
        span: Span,
        want: &Type,
        actual: &Type,
        mutable: bool,
        arg: NodeId,
    ) {
        if *actual != Type::Str {
            self.expect_type(span, want, actual);
            return;
        }
        match want {
            Type::Str => {}
            Type::Buf(cap) => {
                if mutable {
                    let d = Diagnostic::new("E3001")
                        .span(span)
                        .arg("expected", format!("可写 {}", want.name()))
                        .arg("actual", "str（只读视图）")
                        .note(
                            "`str` 是只读视图，不能当可变缓冲用：要用 `Buf` 先把字节写进去（`b.write_str(s)`）"
                                .to_string(),
                        );
                    self.diagnostics.push(d);
                } else if let Some(bytes) = self.str_value(arg) {
                    if bytes.len() as u32 > *cap {
                        self.diag(
                            "E3001",
                            span,
                            &[
                                (
                                    "expected",
                                    format!("最多 {cap} 字节的 str（目标是 {cap} 字节缓冲）"),
                                ),
                                ("actual", format!("{} 字节", bytes.len())),
                            ],
                        );
                    }
                }
            }
            Type::Array(elem, len) if **elem == Type::Int(IntTy::U8) => {
                if mutable {
                    let mut d = Diagnostic::new("E3001")
                        .span(span)
                        .arg("expected", format!("可写数组 {}", want.name()))
                        .arg("actual", "str（只读视图）")
                        .note(
                            "`str` 是只读视图，不能当可变数组用：要拼要写请用 `Buf`\
                             （固定缓冲，`write_str`/`write_u32` 有界写入），\
                             或自己填一个 `u8[N]`"
                                .to_string(),
                        );
                    d = d.note("要“先填进缓冲再发”，模式是：`Buf` → `b.write_str(\"AT+CIPSEND=\")` → `b.write_u32(n)` → `console.write(b.bytes())`".to_string());
                    self.diagnostics.push(d);
                } else if let Some(n) = len {
                    match self.str_value(arg) {
                        Some(bytes) => {
                            if bytes.len() as u32 > *n {
                                let want_s = format!("最多 {n} 字节的 str（形参是 u8[{n}]）");
                                let got_s = format!("{} 字节", bytes.len());
                                self.diag(
                                    "E3001",
                                    span,
                                    &[("expected", want_s), ("actual", got_s)],
                                );
                            }
                        }
                        None => {
                            let d = Diagnostic::new("E3001")
                                .span(span)
                                .arg(
                                    "expected",
                                    format!("编译期已知长度的 str（形参是 u8[{n}]）"),
                                )
                                .arg("actual", "运行期 str 视图（长度只有运行期知道）")
                                .note(
                                    "运行期视图请传给收 `in u8[]` 的位置（例如 `Uart.write`），\
                                     或先写进 `Buf` 再 `console.write(b.bytes())`"
                                        .to_string(),
                                );
                            self.diagnostics.push(d);
                        }
                    }
                }
                // 长度已知（`u8[]` 切片）：直接是视图，运行期视图也允许
            }
            Type::Error => {}
            other => {
                // 其余目标类型照常报错（例如 `str` 传给 `u16`）
                self.expect_type(span, other, actual);
            }
        }
    }

    /// 编译期可求值的 `str` → 字节。字面量 / 常量（含跨模块）/ 括号 / `++` 折叠。
    ///
    /// 局部变量与形参**不**可求值（它们是运行期视图）；`Buf.as_str()` 同理。
    /// 结果同时记进 [`Analysis::str_values`]，MIR 直接用（不再自己解一遍转义）。
    fn str_value(&mut self, node: NodeId) -> Option<Vec<u8>> {
        if let Some(v) = self.str_values.get(&node) {
            return Some(v.clone());
        }
        let v = match self.cst.kind(node) {
            K::Literal => self.token_text(node, K::Str).map(decode_str_literal),
            K::ParenExpr => {
                let inner = self.cst.node_children(node).next()?;
                self.str_value(inner)
            }
            K::NameRef => {
                let path = self.path_names(node);
                match path.as_slice() {
                    [one] => self.str_consts.get(*one).cloned(),
                    [alias, name] => self
                        .imports
                        .get(*alias)
                        .and_then(|e| e.str_consts.get(*name))
                        .cloned(),
                    _ => None,
                }
            }
            K::BinaryExpr => {
                if !self.cst.token_children(node).any(|t| t.kind == K::PlusPlus) {
                    return None;
                }
                let kids: Vec<NodeId> = self.cst.node_children(node).collect();
                let (l, r) = (kids.first().copied()?, kids.last().copied()?);
                let mut a = self.str_value(l)?;
                let b = self.str_value(r)?;
                a.extend_from_slice(&b);
                Some(a)
            }
            _ => None,
        };
        if let Some(v) = &v {
            self.str_values.insert(node, v.clone());
        }
        v
    }

    /// 方法接收者的类型（`s.len()` 的 `s`、`state.b.write_str(…)` 的 `state.b`）。
    ///
    /// 只解析**类型**，不报错（解析不到就返回 `None`，由调用方沿用原有路径）。
    fn receiver_ty(&mut self, recv: &[&'a str], node: NodeId) -> Option<Type> {
        let first = *recv.first()?;
        if first == "state" {
            return match recv.len() {
                2 => Some(self.state_field_ty(recv[1])),
                _ => self.member_path_ty(recv),
            };
        }
        if recv.len() == 1 {
            if let Some(t) = self.lookup_local(first) {
                return Some(t);
            }
            if let Some(Global::Const(t)) = self.lookup(first) {
                return Some(t);
            }
            return None;
        }
        if recv.len() == 2 {
            if let Some(exports) = self.imports.get(first).cloned() {
                return match exports.public.get(recv[1]) {
                    Some(Export::Const(t)) => Some(t.clone()),
                    _ => None,
                };
            }
        }
        let _ = node;
        self.member_path_ty(recv)
    }

    fn member_path_ty(&mut self, path: &[&str]) -> Option<Type> {
        if path.len() < 2 {
            return None;
        }
        // 前缀：要么 `state.<字段>`，要么一个局部/形参
        let (mut cur, rest): (Type, &[&str]) = if path[0] == "state" {
            if path.len() < 3 {
                return None; // `state.x` 由专门分支处理
            }
            (self.state_field_ty(path[1]), &path[2..])
        } else {
            (self.lookup_local(path[0])?, &path[1..])
        };
        for f in rest {
            match &cur {
                Type::Record(r) => match r.fields.iter().find(|(n, _)| n == f) {
                    Some((_, t)) => cur = t.clone(),
                    None => {
                        let what = format!("{}.{}", cur.name(), f);
                        let d = Diagnostic::new("E2001").arg("name", what).note(format!(
                            "`{}` 的字段是：{}",
                            cur.name(),
                            r.fields
                                .iter()
                                .map(|(n, _)| n.as_str())
                                .collect::<Vec<_>>()
                                .join("、")
                        ));
                        self.diagnostics.push(d);
                        return Some(Type::Error);
                    }
                },
                _ => return None, // 不是记录：交给其它分支/诊断
            }
        }
        Some(cur)
    }

    /// 解析 `别名.名字`：`pub` 项可用，非 `pub` 报 `E2003`，都没有报 `E2001`。
    fn imported_ty(
        &mut self,
        exports: &ModuleExports,
        alias: &str,
        name: &str,
        node: NodeId,
    ) -> Type {
        match exports.public.get(name) {
            Some(Export::Const(t)) => t.clone(),
            Some(Export::Fn { ret, .. }) => ret.clone(),
            Some(Export::Periph {
                kind,
                pin,
                active_low,
                open_drain,
            }) => {
                // **记录导出属性**（task-71）：以前只有"跨包外设方法调用/`bind`"会记
                // `cross_binds`；句柄**作值**用（`blink(board.led1)`）只走到这里。
                // MIR 合成句柄/引脚要这份属性（与 `board.led1.high()` 同一套）。
                self.record_cross_periph(
                    alias,
                    name,
                    kind,
                    pin.as_ref().map(|p| (p.port, p.bit)),
                    *active_low,
                    *open_drain,
                );
                Type::Periph(kind.clone())
            }
            Some(Export::Pin(kind)) => Type::Periph(kind.clone()),
            Some(Export::Type(_)) => {
                // 表达式位置把类型名当值用：不支持
                let what = format!("{alias}.{name}");
                self.diag("E2001", self.span(node), &[("name", what)]);
                Type::Error
            }
            None => {
                let what = format!("{alias}.{name}");
                if exports.private.iter().any(|n| n == name) {
                    self.diag("E2003", self.span(node), &[("name", what)]);
                } else {
                    let mut names: Vec<String> = exports.public.keys().cloned().collect();
                    names.sort();
                    let note = if names.is_empty() {
                        format!("模块 `{alias}` 没有导出任何项")
                    } else {
                        format!("模块 `{alias}` 导出了：{}", names.join("、"))
                    };
                    let d = Diagnostic::new("E2001")
                        .span(self.span(node))
                        .arg("name", what)
                        .note(note);
                    self.diagnostics.push(d);
                }
                Type::Error
            }
        }
    }

    fn lookup(&self, name: &str) -> Option<Global> {
        self.globals.get(name).cloned()
    }

    fn lookup_local(&self, name: &str) -> Option<Type> {
        self.scopes.iter().rev().find_map(|s| s.get(name).cloned())
    }

    fn array_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        // 元素期望类型：由数组自身期望类型推导，否则沿用「未知」语义
        let want: Option<Type> = match expected {
            Some(Type::Array(e, _)) => Some((**e).clone()),
            Some(t) => Some(t.clone()),
            None => None,
        };
        let elems: Vec<NodeId> = self
            .cst
            .children_of_kind(node, K::Arg)
            .into_iter()
            .filter_map(|a| self.cst.node_children(a).last())
            .collect();
        let mut elem_ty = Type::Error;
        for (i, e) in elems.iter().enumerate() {
            let t = if i == 0 {
                self.expr_ty(*e, want.as_ref())
            } else {
                let w = elem_ty.clone();
                self.expr_ty(*e, Some(&w))
            };
            if i == 0 {
                elem_ty = t;
            } else {
                let span = self.span(*e);
                let prev = elem_ty.clone();
                self.expect_type(span, &prev, &t);
            }
        }
        Type::array(elem_ty, u32::try_from(elems.len()).ok())
    }

    fn binary_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let kids: Vec<NodeId> = self.cst.node_children(node).collect();
        let op = self.cst.token_children(node).next().map(|t| t.kind);
        let (Some(l), Some(r)) = (kids.first(), kids.last()) else {
            return Type::Error;
        };
        let lt = self.expr_ty(*l, expected);
        let rt = self.expr_ty(*r, Some(&lt));
        // `str` / `Buf` 上没有别的运算符：`==`/`<`/`+` 在 C 里要么比较结构体（编不过），
        // 要么语义不清。**点名**给出正确的写法，而不是让 C 编译器报一句看不懂的错。
        let op_is_plusplus = op == Some(K::PlusPlus);
        if !op_is_plusplus && (matches!(lt, Type::Str) || matches!(rt, Type::Str)) {
            let d = Diagnostic::new("E3001")
                .span(self.span(node))
                .arg(
                    "expected",
                    "str 的 `++`（编译期拼接）或方法 `eq` / `has_prefix` / `len` / `bytes`",
                )
                .arg("actual", "对 str 使用其它运算符")
                .note(
                    "`str` 是只读视图：按字节比较用 `eq(a, b)`、前缀用 `has_prefix(s, p)`、\
                     长度用 `len(s)`、字节视图用 `bytes(s)`；拼接用编译期 `++` 或运行期 `Buf`"
                        .to_string(),
                );
            self.diagnostics.push(d);
            return Type::Error;
        }
        if !op_is_plusplus && (matches!(lt, Type::Buf(_)) || matches!(rt, Type::Buf(_))) {
            let d = Diagnostic::new("E3001")
                .span(self.span(node))
                .arg(
                    "expected",
                    "Buf 的方法（`write_*` / `len` / `as_str` / `bytes` / `clear`）",
                )
                .arg("actual", "对 Buf 使用运算符")
                .note(
                    "`Buf` 是固定缓冲（数据区 + 长度）：比较请用 `b.as_str().eq(...)`，\
                     前缀用 `has_prefix`，长度用 `b.len()`"
                        .to_string(),
                );
            self.diagnostics.push(d);
            return Type::Error;
        }
        match op {
            // `++`：**编译期**字符串拼接。两个操作数都必须是可求值的 `str`
            // （字面量 / 常量 / 它们的 `++`）——只要有一个是运行期值（局部变量、形参、
            // `Buf.as_str()`），就**点名报错**并给出替代方案：运行期拼接需要固定缓冲。
            Some(K::PlusPlus) => {
                let lspan = self.span(*l);
                let rspan = self.span(*r);
                if !matches!(lt, Type::Str | Type::Error) {
                    let actual = lt.name();
                    self.diag(
                        "E3001",
                        lspan,
                        &[("expected", "str".to_string()), ("actual", actual)],
                    );
                }
                if !matches!(rt, Type::Str | Type::Error) {
                    let actual = rt.name();
                    self.diag(
                        "E3001",
                        rspan,
                        &[("expected", "str".to_string()), ("actual", actual)],
                    );
                }
                match (self.str_value(*l), self.str_value(*r)) {
                    (Some(a), Some(b)) => {
                        let mut out = a;
                        out.extend_from_slice(&b);
                        self.str_values.insert(node, out);
                        Type::Str
                    }
                    (lval, rval) => {
                        // 哪一侧不是编译期值：报在那一侧上（用户要改的是那里）
                        let (span, side) = match (lval.is_some(), rval.is_some()) {
                            (false, _) => (lspan, "左侧"),
                            (_, false) => (rspan, "右侧"),
                            _ => (self.span(node), "某一侧"),
                        };
                        let d = Diagnostic::new("E3001")
                            .span(span)
                            .arg("expected", "编译期字符串常量（str）")
                            .arg("actual", format!("{side}是运行期值"))
                            .note(
                                "运行时字符串拼接需要固定缓冲：用 `Buf` \
                                 （`b.write_str(\"AT+CIPSEND=\")` → `b.write_u32(n)` → \
                                 `console.write(b.bytes())`）；`++` 只把**字面量/常量** \
                                 在编译期折成一个静态数组"
                                    .to_string(),
                            );
                        self.diagnostics.push(d);
                        Type::Error
                    }
                }
            }
            Some(K::EqEq | K::NotEq | K::Lt | K::LtEq | K::Gt | K::GtEq) => {
                let span = self.span(*r);
                self.expect_type(span, &lt, &rt);
                Type::Bool
            }
            Some(K::Shl | K::Shr) => lt,
            Some(K::KwAnd | K::KwOr | K::KwXor) => {
                let span = self.span(*r);
                self.expect_type(span, &lt, &rt);
                if lt.is_error() { rt } else { lt }
            }
            _ => {
                let span = self.span(*r);
                self.expect_type(span, &lt, &rt);
                lt
            }
        }
    }

    fn if_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let kids: Vec<NodeId> = self.cst.node_children(node).collect();
        if let Some(c) = kids.first() {
            let t = self.expr_ty(*c, Some(&Type::Bool));
            self.expect_type(self.span(*c), &Type::Bool, &t);
        }
        let then_ty = kids
            .get(1)
            .map(|b| self.block_ty(*b, expected))
            .unwrap_or(Type::Void);
        if let Some(e) = kids.get(2) {
            let else_ty = match self.cst.kind(*e) {
                K::Block => self.block_ty(*e, expected),
                _ => self.expr_ty(*e, expected),
            };
            let span = self.span(*e);
            self.expect_type(span, &then_ty, &else_ty);
        }
        then_ty
    }

    /// 从 `match` 分支模式推断联合类型：要求所有模式名同属一个联合。
    fn infer_union_from_patterns(&mut self, match_node: NodeId) -> Option<Type> {
        let mut names: Vec<String> = Vec::new();
        for arm in self.cst.children_of_kind(match_node, K::MatchArm) {
            if let Some(p) = self.cst.child_of_kind(arm, K::Pattern) {
                if let Some(n) = self.path_names(p).first() {
                    names.push(n.to_string());
                }
            }
        }
        if names.is_empty() {
            return None;
        }
        let candidates: Vec<String> = self
            .variants
            .iter()
            .filter(|(v, _)| *v == &names[0])
            .map(|(_, u)| u.clone())
            .collect();
        for uname in candidates {
            if let Type::Union(u) = self.resolve_type_named(&uname) {
                let all = names
                    .iter()
                    .all(|n| u.variants.iter().any(|(vn, _)| vn == n));
                if all {
                    return Some(Type::Union(u));
                }
            }
        }
        None
    }

    fn match_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let Some(scrutinee) = self.cst.node_children(node).next() else {
            return Type::Error;
        };
        // 判别式类型未知时（如 `match sun.read() { Lux(v) => …, NoData => … }`）：
        // 若分支模式都是**同一个**联合的变体，就用它作为判别式的期望类型。
        let st = match self.infer_union_from_patterns(node) {
            Some(u) => self.expr_ty(scrutinee, Some(&u)),
            None => self.expr_ty(scrutinee, Some(&Type::Error)),
        };
        // **match 只用于联合体**（分支模式是联合变体，见 spec/type-system.md §3）。
        // 判别式是**已知的非联合类型**时必须报错：以前放过了，结果生成出
        // `u16 zl_s1 = …; switch (zl_s1.tag)` 这种**编不过的 C** ——
        // 诊断一声不响、只有 C 编译器报错，正是最该防的形态。
        // 合法判别式：**联合体**、**bool**（`match state.b { true => …, false => … }`），
        // 以及未知/上下文推断（`Error`）。其余（整数等）必须报错 —— 它们会生成
        // `u16 zl_s1 = …; switch (zl_s1.tag)` 这种编不过的 C。
        if let Type::Union(_) | Type::Error | Type::Bool = st {
            // 正常走下面
        } else {
            // 参数名必须与 E3001 模板里的 `{expected}` / `{actual}` 对上 ——
            // 我第一版随手传了 `detail`，结果用户看到的是没被替换的占位符。
            // （现在另有一道门禁专门查这件事，见 tools/check-diagnostic-args.py）
            self.diag(
                "E3001",
                self.span(scrutinee),
                &[("expected", "联合体".to_string()), ("actual", st.name())],
            );
        }
        let mut covered: Vec<String> = Vec::new();
        let mut result: Option<Type> = None;
        for arm in self.cst.children_of_kind(node, K::MatchArm) {
            let pat = self.cst.child_of_kind(arm, K::Pattern);
            let body = self.cst.node_children(arm).last();
            let mut bindings: Vec<(String, Type)> = Vec::new();
            if let Some(p) = pat {
                let names = self.path_names(p);
                if let Some(variant) = names.first().copied() {
                    let union = match &st {
                        Type::Union(u) => Some(u.clone()),
                        _ => None,
                    };
                    let is_variant = union
                        .as_ref()
                        .is_some_and(|u| u.variants.iter().any(|(n, _)| n == variant));
                    if is_variant {
                        covered.push(variant.to_string());
                        let payload = union
                            .as_ref()
                            .and_then(|u| u.variants.iter().find(|(n, _)| n == variant))
                            .and_then(|(_, p)| p.clone());
                        if let (Some(t), Some(bind)) = (payload, names.get(1)) {
                            bindings.push((bind.to_string(), t));
                        }
                    } else if names.len() == 1 {
                        // 裸绑定：`T | Empty` 的 `n => n` 等价于 `Ok(n) => …`（docs/05 §4）
                        let ok_payload = union
                            .as_ref()
                            .and_then(|u| u.variants.iter().find(|(n, _)| n == "Ok"))
                            .and_then(|(_, p)| p.clone());
                        match ok_payload {
                            Some(t) => {
                                covered.push("Ok".to_string());
                                bindings.push((variant.to_string(), t));
                            }
                            // 通配绑定：整个值
                            None => bindings.push((variant.to_string(), st.clone())),
                        }
                    }
                }
            }
            self.scopes.push(bindings.into_iter().collect());
            let bt = body
                .map(|b| self.body_ty(b, expected))
                .unwrap_or(Type::Void);
            self.scopes.pop();
            match &result {
                None => result = Some(bt),
                Some(prev) => {
                    let prev = prev.clone();
                    let span = self.span(node);
                    self.expect_type(span, &prev, &bt);
                }
            }
        }
        if let Type::Union(u) = &st {
            let missing: Vec<String> = u
                .variants
                .iter()
                .map(|(n, _)| n.clone())
                .filter(|n| !covered.contains(n))
                .collect();
            if !missing.is_empty() {
                let span = self.span(scrutinee);
                self.diag("E3007", span, &[("missing", missing.join(", "))]);
            }
        }
        result.unwrap_or(Type::Void)
    }

    /// `inout` 实参的**别名检查**：同一次调用里，被写成 `inout` 的那个数组
    /// 不能被别的实参（含另一个 `inout`）同时访问。
    ///
    /// 这是一条**保守**规则：按"数组根"（`state.buf`、局部名）比较，
    /// 宁可多报一次，也不放行"同一块内存既读又写"的调用。
    fn check_inout_aliasing(&mut self, inout: &[bool], args: &[NodeId]) {
        if !inout.iter().any(|x| *x) {
            return;
        }
        // 每个实参提到的"数组根"
        let roots: Vec<std::collections::HashSet<String>> = args
            .iter()
            .map(|a| {
                let mut set = std::collections::HashSet::new();
                self.collect_array_roots(*a, &mut set);
                set
            })
            .collect();
        let arg_nodes: Vec<NodeId> = args.to_vec();
        for (i, is_inout) in inout.iter().enumerate() {
            if !*is_inout {
                continue;
            }
            let Some(mine) = roots.get(i) else { continue };
            for (j, other) in roots.iter().enumerate() {
                if i == j {
                    continue;
                }
                if let Some(shared) = mine.intersection(other).next() {
                    let span = self.span(*arg_nodes.get(j).unwrap_or(&arg_nodes[i]));
                    let what = format!(
                        "别名：`{shared}` 在这一调用里既作 `inout` 又被别的实参访问（先读到局部变量再传，或分两次调用）"
                    );
                    let d = Diagnostic::new("E8002").span(span).arg("what", what);
                    self.diagnostics.push(d);
                    return;
                }
            }
        }
    }

    /// 收集一段实参表达式里出现的"数组根"（`state.<字段>` 或裸名字）。
    fn collect_array_roots(&self, node: NodeId, out: &mut std::collections::HashSet<String>) {
        match self.cst.kind(node) {
            K::NameRef => {
                let path = self.path_names(node);
                let key = if path.first().copied() == Some("state") {
                    path.get(1).map(|f| format!("state.{f}"))
                } else {
                    path.first().map(|n| n.to_string())
                };
                if let Some(k) = key {
                    out.insert(k);
                }
            }
            K::IndexExpr => {
                if let Some(base) = self.cst.node_children(node).next() {
                    self.collect_array_roots(base, out);
                }
                return;
            }
            _ => {}
        }
        for c in self.cst.node_children(node) {
            self.collect_array_roots(c, out);
        }
    }

    fn call_ty(&mut self, node: NodeId, expected: Option<&Type>) -> Type {
        let Some(callee) = self.cst.node_children(node).next() else {
            return Type::Error;
        };
        let args = self.cst.child_of_kind(node, K::ArgList);
        // 外设方法（`led.set(..)`）：签名表尚未接入 → 不检查、返回未知
        let callee_path = self.path_names(callee);
        let first = callee_path.first().copied().unwrap_or("");
        // **内建记录不能字面量构造**（task-111）：`CanFrame` 由运行时构造（`Can.recv()`），
        // 应用侧只读。给具名诊断（不新增错误码；沿用 `E8002`「这东西本层不做/不可用」的口径），
        // 而不是让用户撞上"未解析的引用"再自己猜。
        if callee_path.len() == 1
            && zl_spec::record(first).is_some()
            && !matches!(self.lookup(first), Some(Global::Type))
        {
            let span = self.span(node);
            let d = Diagnostic::new("E8002")
                .span(span)
                .arg("what", format!("内建记录 `{first}` 的字面量构造"))
                .note(format!(
                    "`{first}` 是**运行时构造的内置记录**（如 `Can.recv()` 的返回载荷），\
                     应用侧只读：字段访问、`match` 解构、`f.data[i]` 下标都可以，\
                     但**不能**用 `{first}(…)` 自己构造（`spec/stdlib.md` 的 `Can` 一节）"
                ));
            self.diagnostics.push(d);
            return Type::Error;
        }
        // ── 后缀链里的方法（`state.buf.as_str().len()`）──────────────────
        //
        // 这种形状的 callee 是 `MemberExpr`：基底是一个**调用表达式**，不是路径。
        // 先给基底定型（`as_str()` → `str`），再按它的类型派发方法。
        if self.cst.kind(callee) == K::MemberExpr {
            let method = self
                .cst
                .token_children(callee)
                .filter(|t| t.kind == K::Ident)
                .map(|t| t.text(self.src))
                .last()
                .unwrap_or("");
            let base = self.cst.node_children(callee).next();
            if let Some(b) = base {
                let bt = self.expr_ty(b, Some(&Type::Error));
                match bt {
                    Type::Str => return self.str_method_ty(method, node, args),
                    Type::Buf(_) => return self.buf_method_ty(method, node, args),
                    _ => {}
                }
            }
        }
        // ── 内建类型的方法（`str` / `Buf`）────────────────────────────────
        //
        // 接收者不是外设句柄，而是**值**：`s.len()`、`state.buf.write_u32(n)`。
        // 只有已知方法名才去解析接收者（否则 `x.y.z()` 这类别的形状照旧走原来的路径，
        // 不在这里引入新诊断）。解析出来的接收者是 `str`/`Buf` 才归这里管。
        if callee_path.len() >= 2 {
            let method = *callee_path.last().unwrap();
            let known = matches!(
                method,
                "len"
                    | "bytes"
                    | "eq"
                    | "has_prefix"
                    | "write_str"
                    | "write_u8"
                    | "write_u32"
                    | "write_i32"
                    | "write_hex"
                    | "as_str"
                    | "clear"
            );
            if known {
                let recv = &callee_path[..callee_path.len() - 1];
                match self.receiver_ty(recv, callee) {
                    Some(Type::Str) => return self.str_method_ty(method, node, args),
                    Some(Type::Buf(_)) => return self.buf_method_ty(method, node, args),
                    _ => {}
                }
            }
        }
        // 跨模块函数调用：`board.night(lux)`
        if callee_path.len() == 2 {
            if let Some(exports) = self.imports.get(first).cloned() {
                return match exports.public.get(callee_path[1]) {
                    Some(Export::Fn { params, ret, inout }) => {
                        let params = params.clone();
                        let ret = ret.clone();
                        let inout = inout.clone();
                        let actual: Vec<NodeId> = args
                            .map(|a| {
                                self.cst
                                    .children_of_kind(a, K::Arg)
                                    .into_iter()
                                    .filter_map(|g| self.cst.node_children(g).last())
                                    .collect()
                            })
                            .unwrap_or_default();
                        if actual.len() != params.len() {
                            let span = self.span(node);
                            self.diag(
                                "E3001",
                                span,
                                &[
                                    ("expected", format!("{} 个实参", params.len())),
                                    ("actual", format!("{} 个实参", actual.len())),
                                ],
                            );
                        }
                        for (i, e) in actual.iter().enumerate() {
                            let want = params.get(i).cloned().unwrap_or(Type::Error);
                            let t = self.expr_ty(*e, Some(&want));
                            let span = self.span(*e);
                            let mutable = inout.get(i).copied().unwrap_or(false);
                            self.check_arg_type(span, &want, &t, mutable, *e);
                        }
                        self.check_inout_aliasing(&inout, &actual);
                        ret
                    }
                    _ => {
                        let t = self.imported_ty(&exports, first, callee_path[1], node);
                        let _ = t;
                        self.check_args_unknown(args);
                        Type::Error
                    }
                };
            }
        }
        // 跨包外设方法：`board.led1.high()` / `board.led1.writes()`（task-50/52）。
        //
        // 跨包外设**不占运行时句柄**，所以以前这里没有分支：`zl check` 静默通过（只查实参），
        // 到降级阶段才报「外部命名空间调用」。现在：
        // ① 登记这条**跨包外设引用**（属性取自导出表：kind/pin/active_low/open_drain）——
        //    MIR 据此合成句柄：生产驱动的调用合成**带引脚的真外设**（task-52），
        //    `bind` 之后的调用合成替身句柄（task-50）；
        // ② 方法表：`bind` 覆盖后按**替身族**查（`board.led1.writes()` 只在 bind 之后才解析
        //    得到，与单名同一套作用域规则）；没 bind 时按导入包导出的真实种类查。
        if callee_path.len() == 3
            && let Some(exports) = self.imports.get(callee_path[0]).cloned()
        {
            let key = format!("{}.{}", callee_path[0], callee_path[1]);
            let exported = match exports.public.get(callee_path[1]) {
                Some(Export::Periph {
                    kind,
                    pin,
                    active_low,
                    open_drain,
                }) => Some((
                    kind.clone(),
                    pin.as_ref().map(|p| (p.port, p.bit)),
                    *active_low,
                    *open_drain,
                )),
                _ => None,
            };
            let exported_kind = exported.as_ref().map(|(k, ..)| k.clone());
            if let Some((kind, pin, active_low, open_drain)) = exported.as_ref() {
                self.record_cross_periph(
                    callee_path[0],
                    callee_path[1],
                    kind,
                    *pin,
                    *active_low,
                    *open_drain,
                );
            }
            let kind = match self.lookup_local(&key) {
                Some(Type::Periph(k)) => Some(k),
                _ => exported_kind,
            };
            if let Some(kind) = kind {
                // **生产驱动需要声明配置**的外设族（task-52）：跨包外设只能通过
                // `别名.外设.方法()` 使用，**没有语法**在调用点补 `baud = …` / `hz = …` /
                // `speed = …` / `mode = …`；直接合成会拿到 0（波特率 0、总线速率 0、
                // SPI 模式越界都由芯片驱动在启动时停机）—— 那是"编得过、跑起来炸"。
                // 所以这几族**点名**并给出等价写法；Gpio/AnalogIn 不需要声明配置，
                // 生产驱动照常合成真外设（见 `zl-mir` 的 `ensure_cross_periph`）。
                //
                // `bind` 覆盖优先：test 里的替身不需要这些配置（宿主运行时按句柄记账），
                // 所以绑过之后照常按替身族解析、不报这条。
                let bound_by_test = matches!(self.lookup_local(&key), Some(Type::Periph(_)));
                if !bound_by_test
                    && let Some(fam) = zl_spec::kind_of_path(&kind).map(|k| k.family)
                    && matches!(fam, "Uart" | "Pwm" | "I2c" | "Spi")
                {
                    let cfg = match fam {
                        "Uart" => "Uart(baud = …)",
                        "Pwm" => "Pwm(hz = …)",
                        "I2c" => "I2c.Master(speed = Fast)",
                        _ => "Spi.Master(mode = 0, hz = …)",
                    };
                    let d = Diagnostic::new("E8002")
                        .span(self.span(node))
                        .arg(
                            "what",
                            format!(
                                "跨包外设 `{key}`（{fam} 族）**没有声明配置**：直接驱动 \
                                 `{}.{}()` 拿不到 {fam} 的配置；请改成 \
                                 `periph <名字>: {cfg} on {key}` 再驱动（`bind` 测试替身不受影响）",
                                callee_path[0], callee_path[1]
                            ),
                        )
                        .note(format!(
                            "为什么不能自动补：板级包的 `pub periph` 导出里没有这类配置值，\
                             语言层也没有「在调用点写配置」的语法 —— 猜一个（如 115200 / 1kHz / \
                             400kHz）就是假实现。`{key}` 只可以 `bind` 成测试替身，或在 \
                             `periph` 声明里补上配置后使用。"
                        ));
                    self.diagnostics.push(d);
                    self.check_args_unknown(args);
                    return Type::Error;
                }
                return self.periph_method_ty(&kind, &key, callee_path[2], node, args, expected);
            }
            // 别名存在、但包里没有这个 `pub` 项：**点名**（以前会一路静默落到兜底，
            // `zl check` 报"无问题"、到降级阶段才变成含糊的"外部命名空间调用"）。
            // 只处理 `别名.名字.方法()` 这种三段形状，不碰 `state.buf.x()` 等既有路径。
            if exported.is_none() && !exports.public.contains_key(callee_path[1]) {
                let name = format!("{}.{}", callee_path[0], callee_path[1]);
                let d = Diagnostic::new("E2001")
                    .span(self.span(node))
                    .arg("name", name.clone())
                    .note(format!(
                        "导入包 `{}` 里没有名为 `{}` 的 `pub periph`/`pub fn`：\
                         跨包外设调用要写成 `别名.外设.方法(…)`（如 `board.led1.high()`），\
                         且该外设必须是导入包的 `pub periph`",
                        callee_path[0], callee_path[1]
                    ));
                self.diagnostics.push(d);
                self.check_args_unknown(args);
                return Type::Error;
            }
        }
        // **局部作用域先查**（正确的遮蔽语义）：
        // ① 句柄作为形参（决策 1 路线 A）：`fn f(dev: Gpio.Output) { dev.set(v) }`；
        // ② `bind` 的替身覆盖：`bind led1 = FakeGpio()` 之后，本作用域里 `led1` 是替身 ——
        //    于是 `led1.writes()` 能解析，而 bind 之前解析不到（规范约束由类型系统保证）。
        if callee_path.len() == 2 {
            if let Some(Type::Periph(path)) = self.lookup_local(first) {
                return self.periph_method_ty(&path, first, callee_path[1], node, args, expected);
            }
        }
        // 外设/引脚方法：签名来自 spec/stdlib.json
        if let Some(Global::Periph(path)) | Some(Global::Pin(path)) = self.lookup(first) {
            if callee_path.len() == 2 {
                return self.periph_method_ty(&path, first, callee_path[1], node, args, expected);
            }
        }
        // ── 下面这段是 Lead 第 15 轮插的 `dbg_uart_of` 特判：**目前不可达，保留待清理** ──
        //
        // 事实（第 23 轮实测核对）：`periph dbg: Dbg on console` 的句柄**确实**被登记进
        // `Global::Periph`（`periph` 声明在第一遍里不分种类地 insert，见 ~1135 行），
        // 于是 `dbg.println(…)` 走的是**上面** `Global::Periph` 那条分支 → `periph_method_ty`：
        //   · `dbg.println("x", 1.5f32)` → `E3001`（变参类型检查生效）；
        //   · `dbg.nope(1)` → `E2001`（未解析方法，文案 `name=dbg.nope`）；
        //   · `dbg.println("t=", nosuchvalue)`（debug 档）→ `E2001`。
        // 而本块的判据 `dbg_uart_of(first)` 判的是 **`Uart` 族**（`is_uart`），对 `Dbg` 句柄
        // **恒为假** ⇒ 这个 `if` 永远不会进，里面的 `pending` 判定与 `return` 都是死代码。
        //
        // 为什么还留着：删除它**不会**改变任何行为（不可达），但**也不修复**更广的那个洞 ——
        // 未解析的基名（`nope.frobnicate(1)`）会落到下面的兜底分支，只查实参、不查基名是否
        // 存在，于是**静默接受**（实测 `zl check` 报"无问题"）。那个洞属于另一条路径，必须
        // 与「未知基名/未知方法一并点名」一起改（Lead 明确要求：不许为了删这段而重新引入静默）。
        // 修那条洞时本块应一并删除（已登记在 docs/15 §6.8）。
        if callee_path.len() == 2 {
            let method = callee_path[1];
            if self.dbg_uart_of(&[first][..]).is_some() {
                if zl_spec::method("Dbg", method).is_none() {
                    if let Some(note) = pending_method_note("Dbg", method) {
                        let d = Diagnostic::new("E2001")
                            .span(self.span(node))
                            .arg("name", format!("{first}.{method}"))
                            .note(note);
                        self.diagnostics.push(d);
                    }
                }
                self.check_args_unknown(args);
                return Type::Error;
            }
        }
        // 兜底：`x.y(…)` 里 `x` 没解析出来（既不是局部名、全局项，也不是 import 别名）时，
        // **以前只查实参、不报基名** —— `nope.frobnicate(1)` 因此在 `zl check` 与 `zl build`
        // 下都是"无问题"（静默接受）。这里如实标注：**未修**（改动面覆盖 Callsite 的
        // 未知基名判定，需要连同 `state.字段`、寄存器块等合法形态一起核对），已登记。
        if callee_path.len() > 1 {
            self.check_args_unknown(args);
            return expected.cloned().unwrap_or(Type::Error);
        }
        // 内建函数：`ctx` 参数与返回按**实参类型**定型（spec/stdlib.md §1）
        if let Some(b) = zl_spec::BUILTINS.iter().find(|b| b.name == first) {
            // `step` **只允许在 test 块里**：以前不查，它会一路漏到 C 编译器
            //（报 `zl_step_ms` 未声明）—— 那正是"报错离真因很远"。
            if first == "step" && !self.in_test {
                self.diag(
                    "E2005",
                    self.span(node),
                    &[("what", "step（虚拟时间推进）".to_string())],
                );
            }
            // 假微秒时钟的查询/推进（`fake_clock_us` / `fake_waited_us` / `fake_wait_us` /
            // `fake_clock_advance_us` / `fake_clock_reset`）与 `step` 同一条规矩：
            // **只在 test 块里**。它们是宿主档的测试设施（真机档没有"假时钟"这回事），
            // 漏进生产代码只会变成真机档的链接期缺符号 —— 那离真因太远。
            if first.starts_with("fake_") && !self.in_test {
                self.diag(
                    "E2005",
                    self.span(node),
                    &[("what", format!("{first}（假时钟：仅 test 块）"))],
                );
            }
            let actual: Vec<NodeId> = args
                .map(|a| {
                    self.cst
                        .children_of_kind(a, K::Arg)
                        .into_iter()
                        .filter_map(|g| self.cst.node_children(g).last())
                        .collect()
                })
                .unwrap_or_default();
            if matches!(first, "min" | "max" | "clamp" | "abs") && !actual.is_empty() {
                let t0 = self.expr_ty(actual[0], expected);
                // 多参内建要求各实参同型
                for e in actual.iter().skip(1) {
                    let t = self.expr_ty(*e, Some(&t0));
                    let span = self.span(*e);
                    self.expect_type(span, &t0, &t);
                }
                // `clamp(v, lo, hi)`：两侧都是字面量时检查 lo <= hi
                if first == "clamp" && actual.len() == 3 {
                    if let (Some(lo), Some(hi)) =
                        (self.int_literal(actual[1]), self.int_literal(actual[2]))
                    {
                        if lo > hi {
                            let d = Diagnostic::new("E3004")
                                .span(self.span(actual[1]))
                                .arg("detail", format!("clamp 的下界 {lo} 大于上界 {hi}"));
                            self.diagnostics.push(d);
                        }
                    }
                }
                // `abs(iN) -> uN`：同宽无符号
                if first == "abs" {
                    if let Type::Int(i) = t0 {
                        if let Some(u) = i.unsigned() {
                            return Type::Int(u);
                        }
                    }
                }
                return t0;
            }
            // 其余内建：参数类型是**具体**的（`busy_wait_us(u32)`、`fake_wait_us(u32)`、
            // `step(Duration)`）⇒ 按规范逐个**定型**（`ctx` 参数由实参决定，跳过）。
            //
            // 为什么必须定型（真 bug）：MIR 的 `as` 要靠 HIR 记住**类型节点**的类型
            //（`type_from_node` 的 `record`），而"参数类型未知"时这条路根本不进实参 ——
            // 于是 `busy_wait_us(T_RSTL_US as u32)` 报「该类型转换」，
            // 而 `g(T_RSTL_US as u32)`（用户函数、形参类型已知）却是好的。
            // 顺手把"实参类型不对"变成真正的 `E3001`（以前内建实参不做类型检查）。
            for (i, e) in actual.iter().enumerate() {
                let want = match b.params.get(i) {
                    Some(zl_spec::StdTy::Ctx) | None => continue,
                    Some(t) => std_ty(*t),
                };
                let got = self.expr_ty(*e, Some(&want));
                let span = self.span(*e);
                self.expect_type(span, &want, &got);
            }
            return std_ty(b.ret);
        }
        // 记录构造 `Point(x = 1i16, y = 2i16)`：
        // 先校验具名字段（未知字段 / 缺失字段）——否则错误会一路漏到后端，
        // 报成含糊的 `E8002 记录初值必须是常量`，用户看不出真正原因。
        if callee_path.len() == 1 && matches!(self.lookup(first), Some(Global::Type)) {
            let ty = self.resolve_type_named(first);
            if let Type::Record(r) = ty.clone() {
                // **内建记录（含经别名的）不能字面量构造**（task-111/task-115）：别名
                // `type Frame = CanFrame` 解析出来的仍是内建记录 ⇒ 同样的具名诊断。
                if zl_spec::record(&r.name).is_some() {
                    let span = self.span(node);
                    let d = Diagnostic::new("E8002")
                        .span(span)
                        .arg(
                            "what",
                            format!("内建记录 `{}` 的字面量构造（`{first}`）", r.name),
                        )
                        .note(format!(
                            "`{}` 是**运行时构造的内置记录**（如 `Can.recv()` 的返回载荷），\
                             应用侧只读：字段访问、`match` 解构、`f.data[i]` 下标都可以，\
                             但**不能**用 `{first}(…)` 自己构造（`spec/stdlib.md` 的 `Can` 一节）",
                            r.name
                        ));
                    self.diagnostics.push(d);
                    return Type::Error;
                }
                let given: Vec<(String, NodeId)> = args
                    .map(|a| {
                        self.cst
                            .children_of_kind(a, K::Arg)
                            .into_iter()
                            .filter_map(|g| {
                                let name = self
                                    .cst
                                    .token_children(g)
                                    .find(|t| t.kind == K::Ident)
                                    .map(|t| {
                                        self.src[t.start as usize..t.end as usize].to_string()
                                    })?;
                                let value = self.cst.node_children(g).last()?;
                                Some((name, value))
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                // 未知字段
                for (n, node) in &given {
                    if !r.fields.iter().any(|(f, _)| f == n) {
                        let span = self.span(*node);
                        let d = Diagnostic::new("E2001")
                            .span(span)
                            .arg("name", format!("{first}.{n}"))
                            .note(format!(
                                "`{first}` 的字段是：{}",
                                r.fields
                                    .iter()
                                    .map(|(f, _)| f.as_str())
                                    .collect::<Vec<_>>()
                                    .join("、")
                            ));
                        self.diagnostics.push(d);
                    }
                }
                // 缺失字段（有未知字段时不再报缺失：真正的原因是那个未知字段，
                // 同时报"缺 x"只会制造噪音）
                let has_unknown = given
                    .iter()
                    .any(|(n, _)| !r.fields.iter().any(|(f, _)| f == n));
                let defaults = self
                    .record_defaults
                    .get(&r.name)
                    .cloned()
                    .unwrap_or_default();
                for (f, _) in &r.fields {
                    if !has_unknown
                        && !given.iter().any(|(n, _)| n == f)
                        && !defaults.contains_key(f)
                    {
                        let span = self.span(node);
                        let d = Diagnostic::new("E3001")
                            .span(span)
                            .arg("expected", format!("`{first}` 的字段 {f}"))
                            .arg("actual", "缺失")
                            .note(format!(
                                "构造 `{first}` 时要给出没有默认值的字段：{}",
                                r.fields
                                    .iter()
                                    .filter(|(f, _)| !defaults.contains_key(f))
                                    .map(|(f, _)| f.as_str())
                                    .collect::<Vec<_>>()
                                    .join("、")
                            ));
                        self.diagnostics.push(d);
                    }
                }
                // 字段值类型
                for (n, value) in &given {
                    if let Some((_, want)) = r.fields.iter().find(|(f, _)| f == n) {
                        let want = want.clone();
                        let t = self.expr_ty(*value, Some(&want));
                        let span = self.span(*value);
                        self.expect_type(span, &want, &t);
                    }
                }
                return ty;
            }
            return Type::Error;
        }
        match self.lookup(first) {
            Some(Global::Fn { params, ret, inout }) => {
                let inout = inout.clone();
                let actual: Vec<NodeId> = args
                    .map(|a| {
                        self.cst
                            .children_of_kind(a, K::Arg)
                            .into_iter()
                            .filter_map(|g| self.cst.node_children(g).last())
                            .collect()
                    })
                    .unwrap_or_default();
                self.check_inout_aliasing(&inout, &actual);
                for (i, e) in actual.iter().enumerate() {
                    let want = params.get(i).cloned().unwrap_or(Type::Error);
                    let t = self.expr_ty(*e, Some(&want));
                    let span = self.span(*e);
                    let mutable = inout.get(i).copied().unwrap_or(false);
                    self.check_arg_type(span, &want, &t, mutable, *e);
                }
                ret
            }
            _ => {
                // 变体构造：`Lux(v)` —— 按变体载荷类型检查实参，结果是该联合
                if let Some(union_ty) = self.variant_union(first) {
                    if let Type::Union(u) = &union_ty {
                        let payload = u
                            .variants
                            .iter()
                            .find(|(n, _)| n == first)
                            .and_then(|(_, p)| p.clone());
                        if let (Some(p), Some(a)) = (
                            payload,
                            args.and_then(|a| {
                                self.cst.children_of_kind(a, K::Arg).into_iter().next()
                            }),
                        ) {
                            if let Some(e) = self.cst.node_children(a).last() {
                                let t = self.expr_ty(e, Some(&p));
                                self.expect_type(self.span(e), &p, &t);
                            }
                        } else {
                            self.check_args_unknown(args);
                        }
                    }
                    return union_ty;
                }
                self.name_ty(callee);
                self.check_args_unknown(args);
                Type::Error
            }
        }
    }
}

impl IntTy {
    /// 同宽的无符号类型（`abs(iN) -> uN` 用）；无符号自身返回自己。
    fn unsigned(self) -> Option<IntTy> {
        Some(match self {
            IntTy::U8 => IntTy::U8,
            IntTy::U16 => IntTy::U16,
            IntTy::U32 => IntTy::U32,
            IntTy::U64 => IntTy::U64,
            IntTy::I8 => IntTy::U8,
            IntTy::I16 => IntTy::U16,
            IntTy::I32 => IntTy::U32,
            IntTy::I64 => IntTy::U64,
        })
    }
}

/// 「已在 `spec/stdlib.md` 声明、尚未实现」这句说明 —— **文案只有这一处**。
///
/// 判据是「这个**方法名**在规范的**任何一个**种类里是 `pending`」，而不是「当前句柄的
/// 种类里是 `pending`」：`println` 是 `Dbg` 的 pending 方法，把它写在别的句柄上
/// （`led.println()`）时，只比当前种类的话用户看到的是干巴巴的 `E2001 未解析的引用` ——
/// 会以为自己把名字拼错了，而规范里确实有这个声明。
/// 门禁 `tools/check-stdlib-methods.py` 的 pending 断言正是这条形状（它按族合成句柄，
/// `Dbg` 这种**命名空间式伪种类**没有引脚可绑 ⇒ 合成出来的句柄是别的族）。
/// `pending` 方法的说明：**先用具名原因**（`spec/stdlib.json` 的 `pendingNotes`），
/// 没有就退回一句通用说明 —— 绝不编造原因。
///
/// 为什么按**族**查：`pending` 只在某一种类上成立，同一个方法名在别的族里可能是已实现的。
/// 只按方法名查会拿**别的族**的原因去解释这个族，那是假信息。
/// 是否是**测试替身**的查询方法名（`spec/stdlib.md` §1.1 的 Fake 族方法）。
///
/// 用途：用户没 `bind` 就调 `led.writes()` 时，`E2001` 的 note 直说"缺 `bind`"，
/// 而不是只报"未解析的引用"（第一次用替身的人 100% 会踩这一下）。
/// 这些名字**只在 Fake 族**存在，生产外设族没有，所以判定不会误伤。
fn is_fake_query_method(method: &str) -> bool {
    matches!(
        method,
        // FakeGpio（含假 1-Wire 从机）
        "writes" | "transitions" | "last" | "onewire" | "onewire_presence" | "onewire_wave"
        // FakeAnalog
        | "reads"
        // FakeUart / FakeI2c / FakeSpi 共用/各自
        | "bytes" | "frames" | "lines" | "flushes" | "served" | "feed"
        | "transactions" | "nak" | "mosi_bytes" | "miso_bytes" | "short"
    )
}

fn pending_method_note(family: &str, method: &str) -> Option<String> {
    let own = zl_spec::kind(family).is_some_and(|k| k.pending.contains(&method));
    if own {
        return Some(match zl_spec::pending_note(family, method) {
            Some(why) => format!("`{family}.{method}` 已在 spec/stdlib.md 声明但尚未实现：{why}"),
            None => {
                format!(
                    "`{family}.{method}` 已在 spec/stdlib.md 声明但尚未实现（随数组/总线能力落地）"
                )
            }
        });
    }
    // 名字挂在**别的**族上（`led.rx_errors()`：`rx_errors` 是 `Uart` 的 pending 方法，
    // 却写在 `Gpio` 句柄上）。如果只按当前族查，用户看到的是干巴巴的「未解析的引用」——
    // 会以为自己把名字拼错了，而规范里确实有这个声明。判据是"这个名字在任何族里 pending"；
    // 拼错的名字不命中任何族 ⇒ 仍然没有这句说明（不把拼错说成"尚未实现"）。
    let other = zl_spec::KINDS
        .iter()
        .find(|k| k.pending.contains(&method))?;
    let who = other.family;
    Some(match zl_spec::pending_note(who, method) {
        Some(why) => format!("`{family}.{method}` 尚未实现：`{who}` 族声明了 `{method}`（{why}）"),
        None => format!(
            "`{family}.{method}` 尚未实现：`{who}` 族声明了 `{method}`（随数组/总线能力落地）"
        ),
    })
}

/// 把字符串字面量的**原始文本**（含两侧引号）按 `spec/syntax.md` §1.2 的转义表解码成字节。
///
/// 转义表：`\n` `\r` `\t` `\\` `\"` `\0` `\xNN` `\u{...}`；其它 → `E1005`（**词法**报，
/// 到不了这里）。`\xNN` 恰好两位（词法保证），`\u{...}` 是码点 → UTF-8 字节。
///
/// **为什么必须解码、不能"交给 C 编译器解释"**（实测踩过）：生成 C 里的字节要经过 cgen
/// 重新编码，只要重新编码就得先解源码转义，否则 `"A\x41B"` 会被原样打印；反过来直接塞进
/// C 字面量时，C 的 `\x` 是**贪婪的**（`"\x41B"` 并成 `0x41B` 再截断）——两种后果都是静默错。
/// 唯一自洽的做法：**HIR 解码成字节、cgen 逐字节重编码**（八进制，见 `zl-cgen::c_bytes`）。
///
/// 这是**唯一一份**解码实现：HIR（折叠/校验/调试标签）与 MIR（静态数组）都调它。
#[must_use]
pub fn decode_str_literal(raw: &str) -> Vec<u8> {
    let body = raw.strip_prefix('"').unwrap_or(raw);
    let body = body.strip_suffix('"').unwrap_or(body);
    let b = body.as_bytes();
    let hex = |c: u8| (c as char).to_digit(16);
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0usize;
    while i < b.len() {
        if b[i] != b'\\' {
            // 逐字节复制：非 ASCII 的 UTF-8 序列原样保留（续字节都 >= 0x80，不会误判 `\`）
            out.push(b[i]);
            i += 1;
            continue;
        }
        i += 1;
        let Some(&c) = b.get(i) else { break };
        i += 1;
        match c {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'\\' => out.push(b'\\'),
            b'"' => out.push(b'"'),
            b'0' => out.push(0),
            b'x' => {
                let hi = b.get(i).copied().and_then(hex);
                let lo = b.get(i + 1).copied().and_then(hex);
                match (hi, lo) {
                    (Some(hi), Some(lo)) => {
                        out.push((hi * 16 + lo) as u8);
                        i += 2;
                    }
                    // 词法已报 E1005；保留原字节，不猜
                    _ => out.push(b'\\'),
                }
            }
            b'u' => {
                let mut j = i;
                let mut v: u32 = 0;
                let mut n = 0u32;
                let closed = if b.get(j) == Some(&b'{') {
                    j += 1;
                    while let Some(d) = b.get(j).copied().and_then(hex) {
                        v = v.saturating_mul(16).saturating_add(d);
                        n += 1;
                        j += 1;
                    }
                    n > 0 && b.get(j) == Some(&b'}')
                } else {
                    false
                };
                match (closed, char::from_u32(v)) {
                    (true, Some(ch)) => {
                        let mut buf = [0u8; 4];
                        out.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                        i = j + 1;
                    }
                    // 非法码点/残缺：词法已报 E1005；保留原字节
                    _ => out.push(b'\\'),
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// 规范类型 → HIR 类型（`ctx` 视为未知）。
/// spec 的 `accepts` 候选 → 期望类型（给 `expr_ty` 当 hint）。
///
/// 切片候选（`in u8[]`）用「元素类型 + 长度未知」的数组类型：`str` 也会被归进这个候选
/// （只读视图，见 [`accepts_match`]）。
fn accepts_want(p: &zl_spec::StdParam) -> Type {
    if p.slice {
        Type::array(std_ty(p.ty), None)
    } else if p.ty == zl_spec::StdTy::Str {
        Type::Str
    } else {
        std_ty(p.ty)
    }
}

/// `accepts` 候选匹配：切片接受数组；`in u8[]` 还接受 `str`（零拷贝只读视图）；
/// 标量候选按类型相等匹配。
fn accepts_match(p: &zl_spec::StdParam, actual: &Type) -> bool {
    let elem = std_ty(p.ty);
    if p.slice {
        match actual {
            Type::Array(e, _) => **e == elem,
            Type::Str => p.mode == zl_spec::StdMode::In && elem == Type::Int(IntTy::U8),
            _ => false,
        }
    } else if p.ty == zl_spec::StdTy::Str {
        matches!(actual, Type::Str)
    } else {
        actual == &elem
    }
}

fn std_ty(t: zl_spec::StdTy) -> Type {
    match t {
        zl_spec::StdTy::Void => Type::Void,
        zl_spec::StdTy::Bool => Type::Bool,
        zl_spec::StdTy::U8 => Type::Int(IntTy::U8),
        zl_spec::StdTy::U16 => Type::Int(IntTy::U16),
        zl_spec::StdTy::U32 => Type::Int(IntTy::U32),
        zl_spec::StdTy::U64 => Type::Int(IntTy::U64),
        zl_spec::StdTy::I8 => Type::Int(IntTy::I8),
        zl_spec::StdTy::I16 => Type::Int(IntTy::I16),
        zl_spec::StdTy::I32 => Type::Int(IntTy::I32),
        zl_spec::StdTy::I64 => Type::Int(IntTy::I64),
        zl_spec::StdTy::F32 => Type::Float,
        zl_spec::StdTy::Duration => Type::Duration,
        zl_spec::StdTy::Str => Type::Str,
        // 只读字节切片 `u8[]`：长度未知（交给调用位置）
        zl_spec::StdTy::U8Slice => Type::array(Type::Int(IntTy::U8), None),
        // 定长数组（记录字段，如 `CanFrame.data: u8[8]`）
        zl_spec::StdTy::Array(elem, n) => Type::array(std_ty(*elem), Some(n as u32)),
        // **内建记录**（`records` 段，如 `CanFrame`）：字段表来自 `zl-spec`（唯一来源）。
        // 只有真的用到（`Can.recv()` 的联合载荷）时才会走到这里 ⇒ 不用的程序
        // `program.records` 不变（C 产物逐字节不变）。
        zl_spec::StdTy::Record(name) => match zl_spec::record(name) {
            Some(r) => Type::Record(crate::ty::RecordTy {
                name: r.name.to_string(),
                fields: r
                    .fields
                    .iter()
                    .map(|(fname, fty)| ((*fname).to_string(), std_ty(*fty)))
                    .collect(),
            }),
            None => Type::Error,
        },
        // 由上下文决定：本层当作"未知"，由调用方按上下文补
        zl_spec::StdTy::Ctx => Type::Error,
    }
}

#[cfg(test)]
mod tests {
    /// 外设句柄可以作为函数参数（驱动包的基础）。
    ///
    /// 以前只有带点的 `Gpio.Output` 能解析，单段的 `Uart`/`Pwm`/`AnalogIn`/`Gpio`
    /// 都报 `E3002 未知类型` —— 那意味着 UART/PWM/ADC 驱动包根本没法接收句柄。
    #[test]
    fn periph_handles_are_valid_parameter_types() {
        for ty in ["Gpio.Output", "Gpio", "Pwm", "AnalogIn", "Uart"] {
            // 只关心**类型解析**：写成不带绑定的参数，直接看有没有 E3002
            let src = format!("pub fn use_it(d: {ty}) {{\n}}\n");
            let a = check(&src);
            assert!(
                !codes(&a).contains(&"E3002"),
                "{ty} 应当能作为参数类型：{:?}",
                codes(&a)
            );
        }
        // 真不存在的类型仍然要报
        let a = check("pub fn use_it(d: NotAType) {\n}\n");
        assert!(
            codes(&a).contains(&"E3002"),
            "未知类型仍要报 E3002：{:?}",
            codes(&a)
        );
    }

    /// `state` 相关的三类检查：未声明、重复声明、字段名写错。
    ///
    /// 这三条以前都没有：访问未声明的 `state` 能过 check，一路漏到后端变成
    /// 「C 编译失败：zl_state 未声明」；示例里写三个 `state` 也能过。
    #[test]
    fn state_must_be_declared_once_with_known_fields() {
        // 未声明就访问
        let a = check("fn f() -> bool {\n  state.lit\n}\n");
        assert!(
            a.diagnostics.iter().any(|d| d.code() == "E2001"
                && d.notes().iter().any(|n| n.contains("没有 `state` 声明"))),
            "应报未声明 state：{:?}",
            a.diagnostics
        );
        // 重复声明
        let a = check(
            "state A = { x: u16 = 0 }\nstate B = { y: u16 = 0 }\nfn f() -> u16 { state.x }\n",
        );
        assert!(
            a.diagnostics.iter().any(|d| d.code() == "E2002"),
            "第二个 state 应报 E2002：{:?}",
            a.diagnostics
        );
        // 字段名写错 → 列出可用字段
        let a = check("state A = { x: u16 = 0 }\nfn f() -> u16 { state.y }\n");
        assert!(
            a.diagnostics
                .iter()
                .any(|d| d.code() == "E2001" && d.notes().iter().any(|n| n.contains("字段是"))),
            "字段名写错应列出可用字段：{:?}",
            a.diagnostics
        );
        // 正常情况不该有诊断
        let a = check("state A = { x: u16 = 0 }\nfn f() -> u16 { state.x }\n");
        assert!(
            a.diagnostics.is_empty(),
            "正常代码不该有诊断：{:?}",
            a.diagnostics
        );
    }

    /// 记录构造的具名字段校验：未知字段给 E2001（附字段清单），缺失字段给 E3001。
    ///
    /// 这两条以前**漏到后端**，报成含糊的「记录初值必须是常量」，用户看不出原因。
    #[test]
    fn record_construction_validates_fields() {
        // 未知字段
        let a = check(
            "type P = { x: i16 }\nstate S = { p: P = P(z = 1i16) }\nfn f() -> i16 { state.p.x }\n",
        );
        assert!(
            codes(&a).contains(&"E2001"),
            "应报未知字段：{:?}",
            codes(&a)
        );
        assert!(
            a.diagnostics
                .iter()
                .any(|x| x.notes().iter().any(|n| n.contains("字段是"))),
            "报错应列出可用字段：{:?}",
            a.diagnostics
        );
        // 缺失字段
        let a = check(
            "type P = { x: i16, y: i16 }\nstate S = { p: P = P(x = 1i16) }\nfn f() -> i16 { state.p.x }\n",
        );
        assert!(
            codes(&a).contains(&"E3001"),
            "应报缺失字段：{:?}",
            codes(&a)
        );
        // 完整构造不应报错
        let a = check(
            "type P = { x: i16, y: i16 }\nstate S = { p: P = P(x = 1i16, y = 2i16) }\nfn f() -> i16 { state.p.x + state.p.y }\n",
        );
        assert!(
            a.diagnostics.is_empty(),
            "完整构造不该有诊断：{:?}",
            a.diagnostics
        );
    }

    use super::*;
    use zl_syntax::parse;
    use zl_text::FileId;

    fn check(src: &str) -> Analysis {
        let p = parse(FileId(0), src);
        assert!(p.errors.is_empty(), "解析失败：{:?}", p.errors);
        analyze(FileId(0), src, &p.cst)
    }

    fn codes(a: &Analysis) -> Vec<&'static str> {
        a.diagnostics.iter().map(|d| d.code()).collect()
    }

    /// 诊断按 `行:列 码 消息` 打印（失败时定位用）。
    fn dump(a: &Analysis, src: &str) -> String {
        let f = zl_text::SourceFile::new(FileId(0), "t.zl", src);
        a.diagnostics
            .iter()
            .map(|d| {
                let (line, col) = d
                    .spans()
                    .first()
                    .map(|s| f.line_col(s.start))
                    .unwrap_or((0, 0));
                format!("{line}:{col} {} {}", d.code(), d.message())
            })
            .collect::<Vec<_>>()
            .join(" / ")
    }

    fn assert_has(a: &Analysis, want: &str) {
        assert!(
            codes(a).contains(&want),
            "期望 {want}，实际 {:?}（{}）",
            codes(a),
            a.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
                .join(" / ")
        );
    }

    /// spec/syntax.md §8 第 4 行：字面量超出类型范围
    #[test]
    fn e4001_literal_out_of_range() {
        let a = check("fn f() { let x: u8 = 300 }");
        assert_has(&a, "E4001");
        let ok = check("fn f() { let x: u8 = 200 }");
        assert!(ok.diagnostics.is_empty(), "{:?}", codes(&ok));
    }

    /// §8 第 5 行：整数没有默认类型
    #[test]
    fn e1004_integer_without_context() {
        let a = check("fn f() { let z = 5 }");
        assert_has(&a, "E1004");
        // 有标注、有后缀、或有上下文，都不报
        for ok_src in [
            "fn f() { let z: u16 = 5 }",
            "fn f() { let z = 5u8 }",
            "fn f() { let a: u16 = 1\n let b = a }",
        ] {
            let ok = check(ok_src);
            assert!(ok.diagnostics.is_empty(), "{ok_src} → {:?}", codes(&ok));
        }
    }

    /// §8 第 7 行：match 分支不穷尽
    #[test]
    fn e3007_non_exhaustive_match() {
        let src = "type P = A | B\nfn f(p: P) -> u8 { match p { A => 1u8 } }";
        let a = check(src);
        assert_has(&a, "E3007");
        let ok = check("type P = A | B\nfn f(p: P) -> u8 { match p { A => 1u8, B => 2u8 } }");
        assert!(ok.diagnostics.is_empty(), "{:?}", codes(&ok));
    }

    /// §8 第 8 行：状态字段必须有初始值
    /// **句柄作形参**（task-71）：`fn blink(led: Gpio.Output)` + 传替身句柄应无诊断。
    #[test]
    fn handle_as_function_param_is_accepted() {
        // 句柄形参 → 句柄形参（不需要芯片/替身：形参本身就是一个句柄值）
        let a = check(
            "fn blink(led: Gpio.Output) {\n  led.high()\n}\n\
             fn relay(led: Gpio.Output) {\n  blink(led)\n}\n",
        );
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
    }

    /// **句柄族校验**（task-71）：`Gpio.Output` 传给 `Timer` 形参 ⇒ `E3001`。
    #[test]
    fn handle_param_family_mismatch_is_e3001() {
        // `Gpio.Output` 实参传给 `Timer` 形参：族不符 ⇒ E3001
        let a = check(
            "fn stop(t: Timer) {\n  t.stop()\n}\n\
             fn bad(led: Gpio.Output) {\n  stop(led)\n}\n",
        );
        assert!(codes(&a).contains(&"E3001"), "{:?}", codes(&a));
    }

    /// **句柄作返回值**（task-71）：形参类型/返回类型都是句柄 ⇒ 不应报诊断。
    #[test]
    fn handle_as_function_return_is_accepted() {
        let a = check("fn id(dev: Gpio.Output) -> Gpio.Output {\n  dev\n}\n");
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
    }

    /// **state 禁止存句柄**（task-71）：`state` 字段类型是句柄 ⇒ `E3001`，
    /// 且注释要点名"作形参"的改法。
    #[test]
    fn state_field_handle_is_rejected() {
        let a = check("state S = {\n  h: Gpio.Output\n}\nfn main() {}\n");
        assert!(codes(&a).contains(&"E3001"), "{:?}", codes(&a));
        assert!(
            a.diagnostics
                .iter()
                .any(|d| d.notes().iter().any(|n| n.contains("形参"))),
            "诊断应提示改成形参：{:?}",
            a.diagnostics
        );
    }

    #[test]
    fn e3020_state_field_without_default() {
        let src = "type P = A | B\nstate S = { p: P }";
        let a = check(src);
        assert_has(&a, "E3020");
        let ok = check("type P = A | B\nstate S = {\n  p: P = A\n}");
        assert!(ok.diagnostics.is_empty(), "{:?}", codes(&ok));
    }

    #[test]
    fn e2001_unresolved_reference() {
        let a = check("fn f() { let x = nope }");
        assert_has(&a, "E2001");
        // 导入的命名空间不报
        let ok =
            check("import \"zhul/modbus-rtu\" as modbus\nfn f() { let x = modbus.decode(1u8) }");
        assert!(ok.diagnostics.is_empty(), "{:?}", codes(&ok));
    }

    #[test]
    fn e2002_duplicate_definition() {
        let a = check("type A = X | Y\ntype A = Z | W");
        assert_has(&a, "E2002");
        let ok = check("type A = X | Y\ntype B = Z | W");
        assert!(ok.diagnostics.is_empty(), "{:?}", codes(&ok));
    }

    #[test]
    fn e3002_unknown_type() {
        let a = check("state S = { p: Missing = 0 }");
        assert_has(&a, "E3002");
    }

    #[test]
    fn e3001_type_mismatch() {
        let a = check("fn f() { let x: u16 = true }");
        assert_has(&a, "E3001");
        // 联合类型是名义的：字段相同但名字不同 → 不兼容
        let nominal = check("type A = { x: u8 }\ntype B = { x: u8 }\nfn f(a: A) -> B { a }");
        assert_has(&nominal, "E3001");
    }

    #[test]
    fn variant_names_are_values() {
        let src = "type P = A | B\nstate S = {\n  p: P = A\n} invariant p == B or p == A";
        let a = check(src);
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
    }

    #[test]
    fn untyped_literal_in_unknown_context_is_not_reported() {
        // 外设参数的类型来自 stdlib 签名表（P1a 未接入）→ 不报 E1004
        let a = check("periph p: Pwm(hz = 1_000) on board.pwm1");
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
    }

    const APP: &str = r#"import "st/stm32f103c8t6" as chip
import "zhul/bluepill"  as board

type Phase   = Red | Green | Yellow
type Reading = Lux(u16) | NoData

state StreetLight = {
  phase: Phase = Red
  lux: u16 = 0
  presses: u16 = 0
  line: u8[80] = 0
} invariant phase != Green or lux >= 30

pub const THRESHOLD: u16 = 30

periph led:  Gpio.Output on board.led1
periph sun:  AnalogIn    on board.ldr1
periph lamp: Pwm(hz = 1_000) on board.pwm1
periph console: Uart(baud = 115_200, parity = None) on board.usart1 {
  rx: Ring(512)
  tx: Queue(256)
  rx_overflow = "drop_oldest"
}

fn decide(lux: u16) -> Phase {
  if lux < THRESHOLD { Yellow } else { Red }
}

every 100ms {
  state.lux = match sun.read() {
    Lux(v) => v
    NoData => state.lux
  }
  state.phase = decide(state.lux)
  led.set(state.phase == Green)
  lamp.set(if state.phase == Green { 100 } else { 0 })
}

on console.rx_line(max = 80) {
  critical {
    state.presses = state.presses +% 1
  }
  console.write([65, 66])
}

on stall(state.phase, 5s) { state.phase = Red }

interrupt EXTI0 priority 2 {
  critical {
    state.presses = state.presses +% 1
  }
}

test "夜间自动开灯" {
  bind led = FakeGpio()
  bind sun = FakeAnalog(series = [120, 25, 5])
  step(10ms)
  assert led.last_write() == true
}
"#;

    /// **`bind` 作用域**（`spec/stdlib.md` §1.1 硬规矩 3）：`led.writes()` 只在
    /// **同一作用域**里 `bind led = FakeGpio()` 之后才解析得到；块外查询 → `E2001`。
    #[test]
    fn bind_scope_is_lexical() {
        // 同一作用域：合法
        let ok = check(
            "periph led: Gpio.Output on board.led1\n\
             fn main() {}\n\
             test \"同一作用域\" {\n  bind led = FakeGpio()\n  led.high()\n  assert led.writes() == 1u32\n}\n",
        );
        assert!(ok.diagnostics.is_empty(), "{}", dump(&ok, "ok"));
        // 块外查询：`bind` 只在 `if` 块里生效 ⇒ 外面 `writes()` 不解析
        let outside = "periph led: Gpio.Output on board.led1\n\
                       fn main() {}\n\
                       test \"块外\" {\n  if true { bind led = FakeGpio() }\n  assert led.writes() == 1u32\n}\n";
        let a = check(outside);
        assert_has(&a, "E2001");
        assert!(
            a.diagnostics
                .iter()
                .any(|d| d.notes().iter().any(|n| n.contains("bind"))),
            "未绑定就查替身方法时，note 要点名「先 bind」：{:?}",
            a.diagnostics
        );
    }

    /// 未 `bind` 就查替身方法：`E2001` 的 note 直说"在 `test` 块里先 `bind …`"
    ///（第一次用替身最容易踩的一步；比只报"未解析的引用"有用）。
    #[test]
    fn unbound_fake_query_hints_at_bind() {
        let src = "periph led: Gpio.Output on board.led1\n\
                   fn main() {}\n\
                   test \"忘了 bind\" { assert led.writes() == 1u32 }\n";
        let a = check(src);
        assert_has(&a, "E2001");
        let notes: Vec<&str> = a
            .diagnostics
            .iter()
            .flat_map(|d| d.notes().iter().map(|s| s.as_str()))
            .collect();
        assert!(
            notes.iter().any(|n| n.contains("bind led = FakeGpio()")),
            "note 应给出可照抄的 `bind led = FakeGpio()`：{notes:?}"
        );
        assert!(
            notes.iter().any(|n| n.contains("spec/stdlib.md")),
            "note 应指向规范：{notes:?}"
        );
    }

    /// **`Uart.write`/`write_line` 的实参类型集合**（spec 的 `accepts`）：
    /// `str` / `u8[]` / `u8` / `u16` / `u32` 都能过；其它类型仍 `E3001`。
    ///
    /// 背景：2026-11 之前 `write` 的签名只有 `in u8[]`，于是 `console.write(123u8)` 在 HIR
    /// 就报 `E3001 期望 u8[]` —— 四个后端的十进制打印（8051 已实现、C 已接）全被挡在门外。
    #[test]
    fn uart_write_accepts_str_array_and_scalar_ints() {
        let src = "periph console: Uart(baud = 115_200)\n\
                   state S = {\n  n: u32 = 0\n}\n\
                   fn main() {\n\
                   \x20 console.write(\"hi\")\n\
                   \x20 console.write([65u8, 66u8])\n\
                   \x20 console.write(123u8)\n\
                   \x20 console.write(1000u16)\n\
                   \x20 console.write(state.n)\n\
                   \x20 console.write(123)\n\
                   \x20 console.write_line(\"ok\")\n\
                   \x20 console.write_line(42u8)\n\
                   \x20 console.write_line([1u8, 2u8])\n\
                   }\n";
        let a = check(src);
        assert!(
            a.diagnostics.is_empty(),
            "`write`/`write_line` 收 str/u8[]/u8/u16/u32，不该有诊断：{}",
            dump(&a, src)
        );
        // 无后缀整数字面量按 accepts 里第一个整数类型（u8）定型；超出 u8 仍是 E4001
        // （不是被 accepts 吞掉的静默截断）。
        let over = "periph console: Uart(baud = 115_200)\nfn main() { console.write(300) }\n";
        let a = check(over);
        assert_has(&a, "E4001");
    }

    /// `write` 的实参**类型集合**之外的实参仍 `E3001`（不静默、不 panic）：
    /// `bool`、元素不是 u8 的数组、u64 标量都是错的。
    #[test]
    fn uart_write_rejects_other_types() {
        for (bad, actual) in [
            ("console.write(true)", "bool"),
            ("console.write([1u16, 2u16])", "u16[2]"),
            ("console.write(1u64)", "u64"),
        ] {
            let src = format!("periph console: Uart(baud = 115_200)\nfn main() {{ {bad} }}\n");
            let a = check(&src);
            assert_has(&a, "E3001");
            let msg = a
                .diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
                .join(" / ");
            assert!(
                msg.contains("u8[] | u8 | u16 | u32") && msg.contains(actual),
                "诊断应写清类型集合与实际类型（{actual}）：{msg}"
            );
        }
        // 实参个数仍按 `params` 校验（`write` 只收 1 个）。
        let two = "periph console: Uart(baud = 115_200)\nfn main() { console.write(1u8, 2u8) }\n";
        let a = check(two);
        assert_has(&a, "E3001");
    }

    /// 并发检查（docs/04 §5）：双写一律报；写+读只在字段非原子时报。
    #[test]
    fn e6001_data_race_across_contexts() {
        // ① 不同优先级的中断双写同一字段且未加 critical → E6001
        let bad = "state C = {\n  hi: u8 = 0\n}\ninterrupt A priority 3 {\n  state.hi = 1\n}\ninterrupt B priority 1 {\n  state.hi = 2\n}\n";
        let a = check(bad);
        assert_has(&a, "E6001");
        // 两端都在 critical 内 → 合法
        let ok = "state C = {\n  hi: u8 = 0\n}\ninterrupt A priority 3 {\n  critical {\n    state.hi = 1\n  }\n}\ninterrupt B priority 1 {\n  critical {\n    state.hi = 2\n  }\n}\n";
        let ok_a = check(ok);
        assert!(ok_a.diagnostics.is_empty(), "{}", dump(&ok_a, ok));
        // ② 同优先级中断之间不会互相嵌套 → 不算竞争
        let same = "state C = {\n  n: u8 = 0\n}\ninterrupt A priority 3 {\n  state.n = 1\n}\ninterrupt B priority 3 {\n  state.n = 2\n}\n";
        let same_a = check(same);
        assert!(
            !codes(&same_a).contains(&"E6001"),
            "同优先级不应报竞争：{}",
            dump(&same_a, same)
        );
        // ③ 非原子字段（u64）的写+读 → E6001
        let wide = "state C = {\n  big: u64 = 0\n}\ninterrupt A priority 1 {\n  state.big = 1u64\n}\nevery 10ms {\n  let x = state.big\n}\n";
        let wide_a = check(wide);
        assert_has(&wide_a, "E6001");
        // ④ 原子字段（u8）的写+读 → **不报**（单次原子访问不会撕裂）
        let atomic_rw = "state C = {\n  n: u8 = 0\n}\ninterrupt A priority 1 {\n  state.n = 1\n}\nevery 10ms {\n  let x = state.n\n}\n";
        let atomic_a = check(atomic_rw);
        assert!(
            !codes(&atomic_a).contains(&"E6001"),
            "原子写+读不应报竞争：{}",
            dump(&atomic_a, atomic_rw)
        );
        // ⑤ 只有读 → 无竞争
        let reads = "state C = {\n  n: u8 = 0\n}\ninterrupt A priority 1 {\n  let x = state.n\n}\nevery 10ms {\n  let y = state.n\n}\n";
        let reads_a = check(reads);
        assert!(
            !codes(&reads_a).contains(&"E6001"),
            "只读不应报竞争：{}",
            dump(&reads_a, reads)
        );
        // ⑥ 只有中断、没有任务时，main 上下文为空 → 中断之间照常检查
        let no_main = "state C = {\n  n: u8 = 0\n}\ninterrupt A priority 3 {\n  state.n = 1\n}\ninterrupt B priority 1 {\n  state.n = 2\n}\n";
        assert_has(&check(no_main), "E6001");
    }

    /// 数组与切片：常量越界、非常量长度、切片实参、inout 位置
    #[test]
    fn arrays_and_slices_are_checked() {
        let ok_src = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  buf: u8[4] = 0\n}\nevery 10ms {\n  state.buf[3] = 1\n  c.write(state.buf)\n  let n: u16 = match c.take_line(inout state.buf) {\n    got => got\n    Empty => 0\n  }\n  assert n <= 4\n}\n";
        let ok = check(ok_src);
        assert!(ok.diagnostics.is_empty(), "{}", dump(&ok, ok_src));
        // 常量下标越界 → E4002
        let bad_idx =
            "state S = {\n  buf: u8[4] = 0\n}\nevery 10ms {\n  let x: u8 = state.buf[4]\n}\n";
        assert_has(&check(bad_idx), "E4002");
        // 长度不是编译期常量 → E3010
        assert_has(&check("type T = u8[K]\n"), "E3010");
        // `write` 的实参不在 spec 的 `accepts`（str/u8[]/u8/u16/u32）里 → E3001。
        // （`u16` 标量自 task-31 起是**合法**的十进制打印实参，不再报 E3001 —— 用 bool 测。）
        let not_accepted = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  flag: bool = false\n}\nevery 10ms {\n  c.write(state.flag)\n}\n";
        assert_has(&check(not_accepted), "E3001");
        // 元素类型不符（u16[] 传给 in u8[]）→ E3001
        let wrong_elem = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  w: u16[4] = 0\n}\nevery 10ms {\n  c.write(state.w)\n}\n";
        assert_has(&check(wrong_elem), "E3001");
        // inout 实参必须是可写位置 → E3001
        let not_place = "periph c: Uart(baud = 115_200) on board.usart1\nevery 10ms {\n  let n: u16 = match c.take_line(inout [1, 2, 3]) {\n    got => got\n    Empty => 0\n  }\n}\n";
        assert_has(&check(not_place), "E3001");
        // 动态下标无编译期错误（由后端插入运行期检查）
        let dyn_idx = "state S = {\n  buf: u8[4] = 0\n  i: u16 = 0\n}\nevery 10ms {\n  let x: u8 = state.buf[state.i]\n}\n";
        let dyn_a = check(dyn_idx);
        assert!(dyn_a.diagnostics.is_empty(), "{}", dump(&dyn_a, dyn_idx));
    }

    /// 调用图：禁止递归（E7001）与无界循环（E9207）
    #[test]
    fn call_graph_and_boundedness() {
        // 互递归 → E7001（报一次，带调用环）
        let rec = "fn a() { b() }\nfn b() { a() }\nevery 10ms {\n  a()\n}\n";
        assert_has(&check(rec), "E7001");
        // 自递归 → E7001
        assert_has(&check("fn f() { f() }\nevery 10ms {\n  f()\n}\n"), "E7001");
        // 无环调用链 → 无错
        let dag =
            "fn c() { let x = 1u8 }\nfn b() { c() }\nfn a() { b() }\nevery 10ms {\n  a()\n}\n";
        let d = check(dag);
        assert!(d.diagnostics.is_empty(), "{}", dump(&d, dag));
        // 任务体里的 loop / while → E9207
        assert_has(&check("every 10ms {\n  loop { }\n}\n"), "E9207");
        assert_has(
            &check("fn spin() { loop { } }\nevery 10ms {\n  spin()\n}\n"),
            "E9207",
        );
        assert_has(
            &check("interrupt T priority 1 {\n  while true { }\n}\n"),
            "E9207",
        );
        // 不可达的无界函数 → 不报
        let dead = "fn unused() { loop { } }\nevery 10ms {\n  let x = 1u8\n  assert x == 1u8\n}\n";
        let dead_a = check(dead);
        assert!(
            !codes(&dead_a).contains(&"E9207"),
            "不可达函数不应报有界约束：{}",
            dump(&dead_a, dead)
        );
        // 中断里循环也被拦
        let isr = "interrupt T priority 1 {\n  loop { }\n}\n";
        assert_has(&check(isr), "E9207");
    }

    /// 下标赋值：左值必须是数组元素，右值类型与元素一致
    #[test]
    fn indexed_assignment_is_checked() {
        let ok = "state S = {\n  buf: u8[4] = 0\n  i: u16 = 0\n}\nevery 10ms {\n  state.buf[0] = 1\n  state.buf[state.i] = 2\n}\n";
        let a = check(ok);
        assert!(a.diagnostics.is_empty(), "{}", dump(&a, ok));
        // 常量越界 → E4002
        assert_has(
            &check("state S = {\n  buf: u8[4] = 0\n}\nevery 10ms {\n  state.buf[9] = 1\n}\n"),
            "E4002",
        );
        // 右值类型不符 → E3001（无隐式转换）
        assert_has(
            &check("state S = {\n  buf: u8[4] = 0\n}\nevery 10ms {\n  state.buf[0] = 1u16\n}\n"),
            "E3001",
        );
        // 对非数组做下标赋值 → E3001
        assert_has(
            &check("state S = {\n  n: u16 = 0\n}\nevery 10ms {\n  state.n[0] = 1\n}\n"),
            "E3001",
        );
    }

    /// pending 方法用到时，说明「已声明但尚未实现」——**包括名字挂在别的种类上的情形**。
    ///
    /// 判据是"这个名字在规范的**任何一个**种类里是 pending"：门禁
    /// `tools/check-stdlib-methods.py` 的 pending 断言按族合成句柄，`Dbg` 这种
    /// 命名空间式伪种类合成出来的句柄是别的族（绑不到引脚），于是 `println` 会
    /// 出现在 `Gpio` 的句柄上。以前那里没有任何说明，用户只看到「未解析的引用」。
    #[test]
    fn pending_method_names_get_the_declared_but_unimplemented_note() {
        // `rx_errors` 是 `Uart` 的 pending 方法，这里写在 `Gpio` 句柄上
        let src = "import \"zhul/bluepill\" as board\nperiph led: Gpio.Output on board.led1\nstate S = {\n  n: u16 = 0\n}\nevery 10ms {\n  let _n: u16 = led.rx_errors()\n}\n";
        let a = check(src);
        assert_has(&a, "E2001");
        assert!(
            a.diagnostics
                .iter()
                .any(|d| d.notes().iter().any(|n| n.contains("尚未实现"))),
            "应说明「已声明但尚未实现」：{}",
            dump(&a, src)
        );
        // 名字根本不在规范里 → 不给这句说明（免得把拼错的名字说成"尚未实现"）
        let typo = "import \"zhul/bluepill\" as board\nperiph led: Gpio.Output on board.led1\nstate S = {\n  n: u16 = 0\n}\nevery 10ms {\n  let _n: u16 = led.rx_errros()\n}\n";
        let b = check(typo);
        assert_has(&b, "E2001");
        assert!(
            b.diagnostics
                .iter()
                .all(|d| d.notes().iter().all(|n| !n.contains("尚未实现"))),
            "拼错的名字不该说成「尚未实现」：{}",
            dump(&b, typo)
        );
    }

    /// 事件名必须是该 kind 的闭集成员（spec/stdlib.md §4）
    #[test]
    fn event_names_are_checked_against_the_closed_set() {
        let ok = "import \"zhul/bluepill\" as board\nperiph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  n: u16 = 0\n}\non c.rx_line(max = 80) {\n  state.n = state.n +% 1\n}\n";
        let a = check(ok);
        assert!(a.diagnostics.is_empty(), "{}", dump(&a, ok));
        // 拼错事件名 → E2001 + 列出可用事件
        let bad = "import \"zhul/bluepill\" as board\nperiph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  n: u16 = 0\n}\non c.rx_lien {\n  state.n = state.n +% 1\n}\n";
        let b = check(bad);
        assert_has(&b, "E2001");
        assert!(
            b.diagnostics
                .iter()
                .any(|d| d.notes().iter().any(|n| n.contains("rx_line"))),
            "应列出可用事件：{}",
            dump(&b, bad)
        );
        // Gpio 没有 rx_line → E2001
        let wrong_kind = "import \"zhul/bluepill\" as board\nperiph led: Gpio.Output on board.led1\nstate S = {\n  n: u16 = 0\n}\non led.rx_line {\n  state.n = state.n +% 1\n}\n";
        assert_has(&check(wrong_kind), "E2001");
    }

    /// 内建联合返回类型（`u16 | Empty`）：裸绑定、穷尽性、载荷类型
    #[test]
    fn builtin_unions_from_stdlib() {
        let ok = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  buf: u8[16] = 0\n  n: u16 = 0\n}\nevery 10ms {\n  state.n = match c.take_line(inout state.buf) {\n    got => got\n    Empty => 0\n  }\n}\n";
        let a = check(ok);
        assert!(a.diagnostics.is_empty(), "{}", dump(&a, ok));
        // 缺 `Empty` → 穷尽性 E3007
        let missing = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  buf: u8[16] = 0\n  n: u16 = 0\n}\nevery 10ms {\n  state.n = match c.take_line(inout state.buf) {\n    got => got\n  }\n}\n";
        assert_has(&check(missing), "E3007");
        // 裸绑定拿到的是**载荷类型**（u16），不是整个联合 → 赋给 u8 字段报 E3001
        let wrong = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  buf: u8[16] = 0\n  b: u8 = 0\n}\nevery 10ms {\n  state.b = match c.take_line(inout state.buf) {\n    got => got\n    Empty => 0\n  }\n}\n";
        assert_has(&check(wrong), "E3001");
        // `Ok | Timeout`：两个无载荷变体
        let flush = "periph c: Uart(baud = 115_200) on board.usart1\nstate S = {\n  ok: u16 = 0\n}\nevery 10ms {\n  match c.flush(10ms) {\n    Ok => state.ok = state.ok +% 1\n    Timeout => state.ok = state.ok\n  }\n}\n";
        let f = check(flush);
        assert!(f.diagnostics.is_empty(), "{}", dump(&f, flush));
    }

    /// 项目级分析辅助：`(包名, 源码, 是否根)`；依赖在前。
    fn check_project(mods: &[(&str, &str, bool)]) -> ProjectAnalysis {
        let parsed: Vec<_> = mods
            .iter()
            .map(|(_, src, _)| zl_syntax::parse(FileId(0), src))
            .collect();
        let prefixes: Vec<String> = mods
            .iter()
            .map(|(pkg, _, is_root)| {
                if *is_root {
                    String::new()
                } else {
                    zl_spec_test_prefix(pkg)
                }
            })
            .collect();
        let inputs: Vec<ModuleInput<'_>> = mods
            .iter()
            .zip(parsed.iter())
            .zip(prefixes.iter())
            .map(|(((pkg, src, is_root), p), prefix)| ModuleInput {
                debug: false, // 最小补全（R13 线中断，语义由后续实现定）
                package: pkg,
                prefix,
                src,
                cst: &p.cst,
                is_root: *is_root,
                chip: None,
                import_aliases: &[],
            })
            .collect();
        analyze_project(&inputs)
    }

    /// 工程级诊断码（与 `codes` 对应的项目版）。
    fn codes_of(pa: &ProjectAnalysis) -> Vec<&'static str> {
        pa.diagnostics.iter().map(|d| d.code()).collect()
    }

    /// 测试用前缀规则（与 zl-pkg 一致）
    fn zl_spec_test_prefix(package: &str) -> String {
        format!("{}__", package.replace(['/', '-', '.'], "_"))
    }

    /// 跨模块：`pub` 可见性（E2003）、`state` 位置（E2004）、跨模块调用/常量
    #[test]
    fn cross_module_visibility_and_calls() {
        let dep = "pub const SCALE: u16 = 2\npub fn adjust(v: u16) -> u16 { v *% SCALE }\nfn hidden() -> u16 { 1u16 }\n";
        // 正常使用 pub 函数与常量
        let root_ok = "import \"zhul/sensor\" as sensor\nstate S = {\n  n: u16 = 0\n}\nevery 10ms {\n  state.n = sensor.adjust(state.n) +% sensor.SCALE\n}\n";
        let pa = check_project(&[("zhul/sensor", dep, false), ("app", root_ok, true)]);
        assert!(
            pa.diagnostics.is_empty(),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        // 调用非 pub 函数 → E2003
        let root_priv = "import \"zhul/sensor\" as sensor\nstate S = {\n  n: u16 = 0\n}\nevery 10ms {\n  state.n = sensor.hidden()\n}\n";
        let pa = check_project(&[("zhul/sensor", dep, false), ("app", root_priv, true)]);
        assert!(
            pa.diagnostics.iter().any(|d| d.code() == "E2003"),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        // 跨模块调用实参类型不符 → E3001
        let root_bad = "import \"zhul/sensor\" as sensor\nstate S = {\n  b: u8 = 0\n}\nevery 10ms {\n  state.b = sensor.adjust(state.b)\n}\n";
        let pa = check_project(&[("zhul/sensor", dep, false), ("app", root_bad, true)]);
        assert!(pa.diagnostics.iter().any(|d| d.code() == "E3001"));
        // 未知导出 → E2001（并列出可用项）
        let root_none = "import \"zhul/sensor\" as sensor\nstate S = {\n  n: u16 = 0\n}\nevery 10ms {\n  state.n = sensor.nope\n}\n";
        let pa = check_project(&[("zhul/sensor", dep, false), ("app", root_none, true)]);
        let e = pa
            .diagnostics
            .iter()
            .find(|d| d.code() == "E2001")
            .expect("E2001");
        assert!(
            e.notes().iter().any(|n| n.contains("adjust")),
            "应列出导出项：{:?}",
            e.notes()
        );
        // 依赖包里声明 state → E2004
        let dep_state = "pub const X: u16 = 1\nstate Bad = {\n  n: u16 = 0\n}\n";
        let pa = check_project(&[("zhul/sensor", dep_state, false), ("app", root_ok, true)]);
        assert!(
            pa.diagnostics.iter().any(|d| d.code() == "E2004"),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
    }

    /// **双引脚种类（`PwmPair`）**：`on <主脚>` ＋ periph 体内 `pin_b = <从脚>`
    /// （`spec/stdlib.json` 的 `kinds[].pins == 2`，task-56）。
    ///
    /// zl-syntax 的 `periph_body`/`setting` 本来就收 `path = path`，**不需要改语法**；
    /// HIR 负责：两根脚都做能力检查（E9010）/重复占用检查（E9011），第二根脚记进
    /// [`Analysis::pair_pins`]（MIR 的 `UnitInput.hir` 是同一个结构，驱动不用改）。
    #[test]
    fn pwm_pair_two_pin_binding_is_checked() {
        let chip = ChipInfo {
            package: "espressif/esp32s3".to_string(),
            interrupts: Vec::new(),
            pins: [
                (
                    "pa4".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 4,
                        caps: vec!["PwmPair".to_string()],
                    },
                ),
                (
                    "pa5".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 5,
                        caps: vec!["PwmPair".to_string()],
                    },
                ),
                (
                    "pa6".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 6,
                        caps: vec!["Gpio.Output".to_string()],
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let run = |src: &str| {
            let parsed = zl_syntax::parse(FileId(0), src);
            let inputs = vec![ModuleInput {
                debug: false,
                package: "app",
                prefix: "",
                src,
                cst: &parsed.cst,
                is_root: true,
                chip: Some(&chip),
                import_aliases: &[],
            }];
            analyze_project(&inputs)
        };
        // ① 正常：两根脚都记下来（主脚走 bindings，从脚走 pair_pins）
        let ok = "import \"espressif/esp32s3\" as chip\n\n\
                  periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.pa4 {\n  pin_b = chip.pa5\n}\n\n\
                  fn main() {\n  drv.set(50)\n}\n";
        let pa = run(ok);
        assert!(
            pa.diagnostics.is_empty(),
            "合法的双引脚声明不该有诊断：{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        assert!(
            pa.bindings[0]
                .iter()
                .any(|(n, p, b, _, _)| n == "drv" && *p == 'A' && *b == 4),
            "主脚绑定（on chip.pa4）应在 bindings 里：{:?}",
            pa.bindings
        );
        assert_eq!(
            pa.modules[0].pair_pins.get("drv"),
            Some(&('A', 5)),
            "第二根脚（pin_b = chip.pa5）应记在 Analysis::pair_pins：{:?}",
            pa.modules[0].pair_pins
        );
        // ② 缺 `pin_b` ⇒ E2001
        let missing = "import \"espressif/esp32s3\" as chip\n\n\
                       periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.pa4\n\n\
                       fn main() {\n}\n";
        let pa = run(missing);
        let codes: Vec<&str> = pa.diagnostics.iter().map(|d| d.code()).collect();
        assert!(
            codes.contains(&"E2001"),
            "缺 `pin_b` 要点名 E2001：{codes:?} / {:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        // ③ `pin_b` 与主脚是同一根 ⇒ E9011（重复占用）
        let dup = "import \"espressif/esp32s3\" as chip\n\n\
                   periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.pa4 {\n  pin_b = chip.pa4\n}\n\n\
                   fn main() {\n}\n";
        let pa = run(dup);
        let codes: Vec<&str> = pa.diagnostics.iter().map(|d| d.code()).collect();
        assert!(codes.contains(&"E9011"), "同脚互补对要报 E9011：{codes:?}");
        // ④ `pin_b` 的脚没有 `PwmPair` 能力 ⇒ E9010
        let bad_cap = "import \"espressif/esp32s3\" as chip\n\n\
                       periph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.pa4 {\n  pin_b = chip.pa6\n}\n\n\
                       fn main() {\n}\n";
        let pa = run(bad_cap);
        let codes: Vec<&str> = pa.diagnostics.iter().map(|d| d.code()).collect();
        assert!(
            codes.contains(&"E9010"),
            "第二根脚能力不符要报 E9010：{codes:?}"
        );
        // ⑤ 单引脚种类写 `pin_b` ⇒ E2001（`pin_b` 只对 `pins == 2` 有意义）
        let wrong_kind = "import \"espressif/esp32s3\" as chip\n\n\
                          periph led: Gpio.Output on chip.pa6 {\n  pin_b = chip.pa5\n}\n\n\
                          fn main() {\n  led.set(true)\n}\n";
        let pa = run(wrong_kind);
        let codes: Vec<&str> = pa.diagnostics.iter().map(|d| d.code()).collect();
        assert!(
            codes.contains(&"E2001"),
            "单引脚种类不该接受 `pin_b`：{codes:?} / {:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
    }

    /// 引脚绑定：能力不符 E9010、重复绑定 E9011（docs/07 §5）
    #[test]
    fn pin_binding_is_checked() {
        let chip = ChipInfo {
            package: "st/stm32f103c8t6".to_string(),
            interrupts: Vec::new(),
            pins: [
                (
                    "pc13".to_string(),
                    ChipPinInfo {
                        port: 'C',
                        bit: 13,
                        caps: vec!["Gpio.Output".to_string(), "Gpio.Input".to_string()],
                    },
                ),
                (
                    "pa0".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 0,
                        caps: vec!["Gpio.Input".to_string()],
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let board = "import \"st/stm32f103c8t6\" as chip\npub periph led1: Gpio.Output on chip.pc13\npub periph btn1: Gpio.Input on chip.pa0\n";
        let app = "import \"zhul/bluepill\" as board\nperiph ok: Gpio.Output on board.led1\nperiph bad: Gpio.Output on board.btn1\nperiph dup: Gpio.Output on board.led1\nevery 10ms {\n  ok.set(true)\n}\n";
        let parsed: Vec<_> = [board, app]
            .iter()
            .map(|src| zl_syntax::parse(FileId(0), src))
            .collect();
        let inputs: Vec<ModuleInput<'_>> = vec![
            ModuleInput {
                debug: false, // 最小补全（R13 线中断，语义由后续实现定）
                package: "zhul/bluepill",
                prefix: "zhul_bluepill__",
                src: board,
                cst: &parsed[0].cst,
                is_root: false,
                chip: Some(&chip),
                import_aliases: &[],
            },
            ModuleInput {
                debug: false, // 最小补全（R13 线中断，语义由后续实现定）
                package: "app",
                prefix: "",
                src: app,
                cst: &parsed[1].cst,
                is_root: true,
                chip: Some(&chip),
                import_aliases: &[],
            },
        ];
        let pa = analyze_project(&inputs);
        let codes: Vec<&str> = pa.diagnostics.iter().map(|d| d.code()).collect();
        assert!(
            codes.contains(&"E9010"),
            "应按能力报 E9010：{:?} / {:?}",
            codes,
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        assert!(codes.contains(&"E9011"), "应报重复绑定 E9011：{codes:?}");
        // 绑定结果可用于代码生成（端口/位）
        assert!(
            pa.bindings[1]
                .iter()
                .any(|(n, p, b, _, _)| n == "ok" && *p == 'C' && *b == 13),
            "缺少 ok 的引脚绑定：{:?}",
            pa.bindings
        );
    }

    /// **跨包 `bind`**（task-50）：`bind board.led1 = FakeGpio()` 要在工程级解析出
    /// 目标外设（种类来自导入包的 `pub periph` 导出），并把结果记进
    /// [`Analysis::cross_binds`]（MIR 合成替身句柄要用）；族校验/未定义/更深路径照常点名。
    #[test]
    fn cross_package_bind_resolves_and_is_recorded() {
        let chip = ChipInfo {
            package: "st/stm32f103c8t6".to_string(),
            interrupts: Vec::new(),
            pins: [
                (
                    "pc13".to_string(),
                    ChipPinInfo {
                        port: 'C',
                        bit: 13,
                        caps: vec!["Gpio.Output".to_string()],
                    },
                ),
                (
                    "pa9".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 9,
                        caps: vec!["Uart".to_string()],
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let board = "import \"st/stm32f103c8t6\" as chip\npub periph led1: Gpio.Output on chip.pc13\npub periph usart1: Uart on chip.pa9\n";
        let project = |app: &'static str| {
            let parsed: Vec<_> = [board, app]
                .iter()
                .map(|src| zl_syntax::parse(FileId(0), src))
                .collect();
            let inputs: Vec<ModuleInput<'_>> = vec![
                ModuleInput {
                    debug: true,
                    package: "zhul/bluepill",
                    prefix: "zhul_bluepill__",
                    src: board,
                    cst: &parsed[0].cst,
                    is_root: false,
                    chip: Some(&chip),
                    import_aliases: &[],
                },
                ModuleInput {
                    debug: true,
                    package: "app",
                    prefix: "",
                    src: app,
                    cst: &parsed[1].cst,
                    is_root: true,
                    chip: Some(&chip),
                    import_aliases: &[],
                },
            ];
            analyze_project(&inputs)
        };

        // ① 合法：Gpio 与 Uart 两条跨包替身，方法调用按替身族解析（writes/bytes 存在）
        let ok = "import \"zhul/bluepill\" as board\n\
                  fn main() {}\n\
                  test \"跨包 bind\" {\n\
                    bind board.led1 = FakeGpio()\n\
                    board.led1.high()\n\
                    assert board.led1.writes() == 1u32\n\
                    bind board.usart1 = FakeUart(rx = [1u8])\n\
                    board.usart1.write([65u8])\n\
                    assert board.usart1.bytes() == 1u32\n\
                  }\n";
        let pa = project(ok);
        assert!(
            pa.diagnostics.is_empty(),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let cb = &pa.modules[1].cross_binds;
        assert!(
            cb.iter()
                .any(|b| b.alias == "board" && b.name == "led1" && b.kind == "Gpio.Output"),
            "应记录 led1 的跨包 bind：{cb:?}"
        );
        assert!(
            cb.iter()
                .any(|b| b.alias == "board" && b.name == "usart1" && b.kind == "Uart"),
            "应记录 usart1 的跨包 bind：{cb:?}"
        );

        // ② 族错误：`board.led1` 是 Gpio 族，FakeUart 替不了 ⇒ E3001
        let fam = "import \"zhul/bluepill\" as board\n\
                   fn main() {}\n\
                   test \"族错误\" { bind board.led1 = FakeUart() }\n";
        assert!(
            codes_of(&project(fam)).contains(&"E3001"),
            "{:?}",
            codes_of(&project(fam))
        );

        // ③ 导入包里没有这个 `pub periph` ⇒ E2001
        let nope = "import \"zhul/bluepill\" as board\n\
                    fn main() {}\n\
                    test \"不存在\" { bind board.nope = FakeGpio() }\n";
        assert!(
            codes_of(&project(nope)).contains(&"E2001"),
            "{:?}",
            codes_of(&project(nope))
        );

        // ④ 三段路径没有对应语义 ⇒ E2001（且 note 说清只收两段）
        let deep = "import \"zhul/bluepill\" as board\n\
                    fn main() {}\n\
                    test \"三段\" { bind board.led1.x = FakeGpio() }\n";
        assert!(
            codes_of(&project(deep)).contains(&"E2001"),
            "{:?}",
            codes_of(&project(deep))
        );
    }

    /// **跨包外设的生产驱动**（task-52）：`board.led1.high()` 不在 test 里也要被识别成
    /// 跨包外设引用，并把**导出属性**（种类/引脚/极性/开漏）记进 `cross_binds` ——
    /// MIR 据此合成带引脚的真外设（`pin: Some((2, 13))`、`active_low: true`）。
    #[test]
    fn cross_package_periph_production_use_is_recorded() {
        let chip = ChipInfo {
            package: "st/stm32f103c8t6".to_string(),
            interrupts: Vec::new(),
            pins: [
                (
                    "pc13".to_string(),
                    ChipPinInfo {
                        port: 'C',
                        bit: 13,
                        caps: vec!["Gpio.Output".to_string()],
                    },
                ),
                (
                    "pb12".to_string(),
                    ChipPinInfo {
                        port: 'B',
                        bit: 12,
                        caps: vec!["Gpio.Output".to_string()],
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        // 板级包：led1 低电平有效（active_low 随绑定链继承）、led2 正常极性
        let board = "import \"st/stm32f103c8t6\" as chip\n\
                     pub periph led1: Gpio.Output(active_low = true) on chip.pc13\n\
                     pub periph led2: Gpio.Output on chip.pb12\n";
        let project = |app: &'static str| {
            let parsed: Vec<_> = [board, app]
                .iter()
                .map(|src| zl_syntax::parse(FileId(0), src))
                .collect();
            let inputs: Vec<ModuleInput<'_>> = vec![
                ModuleInput {
                    debug: true,
                    package: "zhul/bluepill",
                    prefix: "zhul_bluepill__",
                    src: board,
                    cst: &parsed[0].cst,
                    is_root: false,
                    chip: Some(&chip),
                    import_aliases: &[],
                },
                ModuleInput {
                    debug: true,
                    package: "app",
                    prefix: "",
                    src: app,
                    cst: &parsed[1].cst,
                    is_root: true,
                    chip: Some(&chip),
                    import_aliases: &[],
                },
            ];
            analyze_project(&inputs)
        };

        // ① 生产代码里直接用（不在 test 里）：合法，且属性进 cross_binds
        let ok = "import \"zhul/bluepill\" as board\n\
                  fn main() {\n\
                    board.led1.high()\n\
                    board.led2.set(true)\n\
                  }\n";
        let pa = project(ok);
        assert!(
            pa.diagnostics.is_empty(),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        let cb = &pa.modules[1].cross_binds;
        let led1 = cb
            .iter()
            .find(|b| b.alias == "board" && b.name == "led1")
            .expect("应记录 led1");
        assert_eq!(led1.kind, "Gpio.Output");
        assert_eq!(led1.pin, Some(('C', 13)), "引脚要来自板级包导出链");
        assert!(led1.active_low, "低电平有效要随绑定链继承");
        assert!(!led1.open_drain);
        let led2 = cb
            .iter()
            .find(|b| b.alias == "board" && b.name == "led2")
            .expect("应记录 led2");
        assert_eq!(led2.pin, Some(('B', 12)));
        assert!(!led2.active_low);

        // ② 不存在的外设：E2001（以前静默到降级才含糊报错）
        let nope = "import \"zhul/bluepill\" as board\n\
                    fn main() { board.nope.high() }\n";
        assert!(
            codes_of(&project(nope)).contains(&"E2001"),
            "{:?}",
            codes_of(&project(nope))
        );

        // ③ 外设存在但方法不存在：E2001（方法表来自真实种类）
        let bad = "import \"zhul/bluepill\" as board\n\
                   fn main() { board.led1.frobnicate() }\n";
        assert!(
            codes_of(&project(bad)).contains(&"E2001"),
            "{:?}",
            codes_of(&project(bad))
        );
    }

    /// **`on (a, b)` 元组双引脚**（task-63，`PwmPair` 语法糖）：
    /// ① 元组与 `pin_b` **两种写法等价**（`pair_pins`/`bindings` 结果相同）；
    /// ② 两种写法**同时写** ⇒ `E2001` 点名歧义（不静默取舍）；
    /// ③ 单脚种类写元组 ⇒ `E2001`（不静默忽略第二根脚）；
    /// ④ 缺第二根脚、能力不符（`E9010`）、两根脚写同一物理脚（`E9011`）照常点名。
    #[test]
    fn periph_pin_tuple_is_sugar_for_pin_b() {
        let chip = ChipInfo {
            package: "espressif/esp32s3".to_string(),
            interrupts: Vec::new(),
            pins: [
                (
                    "gpio4".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 4,
                        caps: vec!["Gpio.Output".to_string(), "PwmPair".to_string()],
                    },
                ),
                (
                    "gpio5".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 5,
                        caps: vec!["Gpio.Output".to_string(), "PwmPair".to_string()],
                    },
                ),
                (
                    "gpio6".to_string(),
                    ChipPinInfo {
                        port: 'A',
                        bit: 6,
                        caps: vec!["Gpio.Output".to_string()],
                    },
                ),
            ]
            .into_iter()
            .collect(),
        };
        let run = |src: &'static str| {
            let parsed = zl_syntax::parse(FileId(0), src);
            let inputs = vec![ModuleInput {
                debug: true,
                package: "app",
                prefix: "",
                src,
                cst: &parsed.cst,
                is_root: true,
                chip: Some(&chip),
                import_aliases: &[],
            }];
            analyze_project(&inputs)
        };
        let note_text = |pa: &ProjectAnalysis| -> String { format!("{:?}", pa.diagnostics) };

        // ① 元组写法：合法，且语义与 `pin_b` 相同（主脚进 bindings，第二脚进 pair_pins）
        let tuple = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5)\n\nfn main() { drv.set(50) }\n";
        let pa = run(tuple);
        assert!(
            pa.diagnostics.is_empty(),
            "元组写法应当合法：{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            pa.modules[0].pair_pins.get("drv"),
            Some(&('A', 5)),
            "互补脚应是元组第 2 位"
        );
        assert!(
            pa.bindings[0]
                .iter()
                .any(|(n, p, b, _, _)| n == "drv" && *p == 'A' && *b == 4),
            "主脚应是元组第 1 位：{:?}",
            pa.bindings[0]
        );

        // 旧写法（`pin_b`）：结果必须与元组**完全一致**（这就是"语法糖"的判据）
        let pinb = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4 {\n  pin_b = chip.gpio5\n}\n\nfn main() { drv.set(50) }\n";
        let pb = run(pinb);
        assert!(pb.diagnostics.is_empty(), "{}", note_text(&pb));
        assert_eq!(pb.modules[0].pair_pins, pa.modules[0].pair_pins);
        assert_eq!(pb.bindings, pa.bindings);

        // ② 两种写法同时写 ⇒ E2001（歧义点名，不静默取舍）
        let both = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio5) {\n  pin_b = chip.gpio5\n}\n\nfn main() { drv.set(50) }\n";
        let mut b = run(both);
        assert!(
            b.diagnostics.iter().any(|d| d.code() == "E2001"),
            "两种写法同时写应当点名：{}",
            note_text(&b)
        );
        assert!(
            note_text(&b).contains("等价"),
            "note 应说明两种写法等价、只能二选一：{}",
            note_text(&b)
        );

        // ③ 单脚种类写元组 ⇒ E2001（不静默忽略第二根脚）
        let single = "import \"espressif/esp32s3\" as chip\n\nperiph led: Pwm(hz = 1_000) on (chip.gpio4, chip.gpio5)\n\nfn main() { led.set(50) }\n";
        let s1 = run(single);
        assert!(
            s1.diagnostics.iter().any(|d| d.code() == "E2001"),
            "单脚种类写元组应当点名：{}",
            note_text(&s1)
        );
        assert!(
            note_text(&s1).contains("一根"),
            "note 应写清该种类只有一根脚：{}",
            note_text(&s1)
        );

        // ④ 双引脚种类只写主脚、既无元组也无 `pin_b` ⇒ E2001（缺第二根脚）
        let missing = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on chip.gpio4\n\nfn main() { drv.set(50) }\n";
        assert!(
            run(missing).diagnostics.iter().any(|d| d.code() == "E2001"),
            "缺第二根脚应当点名"
        );

        // ⑤ 元组第 2 根脚没有该种类能力 ⇒ E9010（与 `pin_b` 同一规则）
        let nocap = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio6)\n\nfn main() { drv.set(50) }\n";
        let nc = run(nocap);
        assert!(
            nc.diagnostics.iter().any(|d| d.code() == "E9010"),
            "第二根脚能力不符应 E9010：{}",
            note_text(&nc)
        );

        // ⑥ 两根脚写同一物理引脚 ⇒ E9011（重复占用，不静默）
        let dup = "import \"espressif/esp32s3\" as chip\n\nperiph drv: PwmPair(hz = 20_000, dead_time_ns = 500) on (chip.gpio4, chip.gpio4)\n\nfn main() { drv.set(50) }\n";
        let dp = run(dup);
        assert!(
            dp.diagnostics.iter().any(|d| d.code() == "E9011"),
            "两脚同引脚应 E9011：{}",
            note_text(&dp)
        );
        let _ = &mut b;
    }

    /// **`as` 宽→窄 + 常量 ⇒ 编译期 `E4001`**（task-65；`spec/type-system.md §3`
    /// 「`E4001` 覆盖常量情形」）。等宽位重解释与窄→宽扩展**不报**（它们不越界）。
    #[test]
    fn e4001_cast_constant_narrowing() {
        // 字面量：300u16 as u8（300 ∉ 0..=255）
        assert_has(&check("fn f() -> u8 { 300u16 as u8 }"), "E4001");
        // const 名：值可确定（本模块 const 表）
        assert_has(
            &check("const X: u16 = 300\nfn f() -> u8 { X as u8 }"),
            "E4001",
        );
        // 负字面量窄化：-200i16 as u8（不在 0..=255）
        // 注意优先级：`-200i16 as u8` 会解析成 `-(200i16 as u8)`（一元负号在 as 之外），
        // 要表达"负值窄化"必须写括号。
        assert_has(&check("fn f() -> u8 { (-200i16) as u8 }"), "E4001");
        // 合法常量：200u16 as u8 / -1i8 as u8（等宽重解释）/ 5u8 as u16（扩展）
        for ok_src in [
            "const X: u16 = 200\nfn f() -> u8 { X as u8 }",
            "fn f() -> u8 { 200u16 as u8 }",
            "fn f() -> u8 { -1i8 as u8 }",
            "fn f() -> u16 { 5u8 as u16 }",
        ] {
            let a = check(ok_src);
            assert!(
                a.diagnostics.is_empty(),
                "`{ok_src}` 不该报错：{:?}",
                codes(&a)
            );
        }
    }

    /// **`test` 块直接读写 `state.<字段>`**（task-81，S7 收口）：`test` 块按普通作用域检查，
    /// `state` 访问与生产函数同一套规则 —— 标量/嵌套字段/数组元素/写都允许；
    /// 缺字段仍 `E2001`（错误码不变）。
    #[test]
    fn test_block_reads_and_writes_state_fields() {
        for src in [
            "state S = { n: u16 = 3 }\nfn main() {}\ntest \"t\" { assert state.n == 3u16 }",
            "state S = { n: u16 = 3 }\nfn main() {}\ntest \"t\" { state.n = 42u16\nassert state.n == 42u16 }",
            "state S = { buf: u8[3] = [1u8,2u8,3u8] }\nfn main() {}\ntest \"t\" { assert state.buf[1] == 2u8 }",
        ] {
            let a = check(src);
            assert!(
                a.diagnostics.is_empty(),
                "`test` 里读写 state 应当允许：{src}\n{:?}",
                codes(&a)
            );
        }
        // 缺字段：错误码不变（E2001，带字段清单）
        let bad = check(
            "state S = { n: u16 = 1 }\nfn main() {}\ntest \"t\" { assert state.nope == 1u16 }",
        );
        assert_has(&bad, "E2001");
    }

    /// **`Can.recv() -> CanFrame | Empty`**（task-111）：`CanFrame` 是**内建记录**
    /// （`spec/stdlib.json` 的 `records` 段，运行时构造、应用只读）。这里钉住：
    /// ① `match` 解构后的字段访问/数组字段下标放行；② 空分支放行；
    /// ③ **应用侧字面量构造 `CanFrame(…)` 被具名拒绝**（E8002，不是"未解析的引用"）。
    #[test]
    fn can_recv_returns_builtin_canframe_record() {
        let ok = check(
            "state S = { n: u32 = 0 }\n\
             periph bus: Can(bitrate = 500_000)\n\n\
             fn main() {}\n\n\
             test \"CanFrame：解构/字段/数组下标\" {\n\
             \x20 bind bus = FakeCan(rx = [0u8,0u8,0x01u8,0x23u8,0x01u8,0x02u8,0xAAu8,0xBBu8])\n\
             \x20 match bus.recv() {\n\
             \x20   Ok(f) => {\n\
             \x20     state.n = f.id\n\
             \x20     assert f.len == 2u8\n\
             \x20     assert f.ext == true\n\
             \x20     assert f.data[0] == 0xAAu8\n\
             \x20   }\n\
             \x20   Empty => { state.n = 0u32 }\n\
             \x20 }\n\
             }\n",
        );
        assert!(
            ok.diagnostics.is_empty(),
            "`Can.recv()` 的 CanFrame 解构/字段/数组下标应当放行：{:?}",
            codes(&ok)
        );
        // ② 空分支也放行（同一段源码直接调 recv 两次即可覆盖；上面已含 Empty 分支）
        // ③ 构造被具名拒绝
        let bad = check(
            "periph bus: Can(bitrate = 500_000)\n\nfn main() {}\n\n\
             test \"构造 CanFrame\" {\n\
             \x20 let f = CanFrame(id = 1u32, ext = false, rtr = false, len = 0u8, data = [0u8,0u8,0u8,0u8,0u8,0u8,0u8,0u8])\n\
             }\n",
        );
        let d = bad
            .diagnostics
            .iter()
            .find(|d| d.code() == "E8002")
            .unwrap_or_else(|| panic!("构造内建记录应当被点名：{:?}", codes(&bad)));
        let text = format!("{d:?}");
        assert!(
            text.contains("CanFrame") && text.contains("只读"),
            "诊断应说明 CanFrame 是运行时构造、应用只读：{text}"
        );
    }

    /// **`CanFrame` 可用于显式类型标注与类型别名**（task-115）：内建记录名全局可用、
    /// 不需要 import；`type Frame = CanFrame` 别名可用；**构造仍被具名拒绝**（E8002）；
    /// 未知类型名仍走原错误路径（E3002）。
    #[test]
    fn canframe_annotation_alias_and_unconstructable() {
        let ok = check(
            "periph bus: Can(bitrate = 500_000)\n\
             state S = { n: u32 = 0 }\n\n\
             fn id_of(f: CanFrame) -> u32 { f.id }\n\n\
             type Frame = CanFrame\n\
             fn id2(f: Frame) -> u32 { f.id }\n\n\
             fn main() {}\n\n\
             test \"标注 + 别名\" {\n\
             \x20 bind bus = FakeCan()\n\
             \x20 match bus.recv() {\n\
             \x20   Ok(f) => {\n\
             \x20     let g: CanFrame = f\n\
             \x20     let h: Frame = g\n\
             \x20     state.n = id2(h)\n\
             \x20   }\n\
             \x20   Empty => {}\n\
             \x20 }\n\
             }\n",
        );
        assert!(
            ok.diagnostics.is_empty(),
            "`CanFrame` 标注/`type Frame = CanFrame` 别名应当放行：{:?}",
            codes(&ok)
        );
        // 未知类型名：原错误路径不变（E3002）
        assert_has(&check("fn f(x: Nope) -> u32 { 0u32 }"), "E3002");
        // 经别名的构造也被具名拒绝（E8002，文案指向内建记录 CanFrame）
        let bad = check(
            "type Frame = CanFrame\n\nfn main() {}\n\n\
             test \"构造别名\" { let f = Frame(id = 1u32) }\n",
        );
        let d = bad
            .diagnostics
            .iter()
            .find(|d| d.code() == "E8002")
            .unwrap_or_else(|| panic!("经别名构造内建记录应被点名：{:?}", codes(&bad)));
        assert!(
            format!("{d:?}").contains("CanFrame") && format!("{d:?}").contains("只读"),
            "诊断应指向内建记录并说明只读：{d:?}"
        );
    }

    /// **`on <本地periph>.<事件>` 的两种既有误报形状**（task-136）：
    /// ① `state` 声明在 `periph` 之前（以前顶层 `on` 被上一个 periph 吞掉 ⇒ 报"绑两根引脚"）；
    /// ② 未知事件源仍 `E2001`；③ 跨包三段路径点名未支持（不静默）。
    #[test]
    fn event_target_after_state_resolves_and_unknown_is_named() {
        // ① state 先于 periph + 顶层 `on bus.frame`（以前 E2001）
        let a = check(
            "state S = { n: u16 = 0 }\n\n\
             periph bus: Can(bitrate = 500_000)\n\n\
             on bus.frame {\n\
             \x20 state.n = 1u16\n\
             }\n\n\
             fn main() {}\n",
        );
        assert!(
            a.diagnostics.is_empty(),
            "`state` 在 `periph` 前时 `on bus.frame` 应能解析（task-136 修复）：{:?}",
            codes(&a)
        );
        // 同一形状：多行 state / 单行 state 都覆盖
        let b = check(
            "state S = {\n\x20 n: u16 = 0\n}\n\n\
             periph console: Uart(baud = 115_200)\n\n\
             on console.rx_line {\n}\n\n\
             fn main() {}\n",
        );
        assert!(
            b.diagnostics.is_empty(),
            "多行 state + Uart 事件应能解析：{:?}",
            codes(&b)
        );
        // ② 未知事件源仍 E2001
        assert_has(&check("on nope.edge {\n}\n\nfn main() {}\n"), "E2001");
        // ③ 跨包三段路径：点名"跨包事件未支持"，不静默
        let cross = check("on board.led.edge {\n}\n\nfn main() {}\n");
        assert!(
            cross
                .diagnostics
                .iter()
                .any(|d| d.code() == "E2001" && format!("{d:?}").contains("跨包")),
            "跨包事件应点名未支持：{:?}",
            codes(&cross)
        );
    }

    /// **每外设每事件只允许 1 个处理器**（task-136）：重复 ⇒ E2001（note 指明 handle.event）；
    /// 不同 periph / 不同 event 不误报。
    #[test]
    fn duplicate_event_handler_is_named() {
        let dup = check(
            "periph bus: Can(bitrate = 500_000)\n\n\
             on bus.frame {\n}\n\n\
             on bus.frame {\n}\n\n\
             fn main() {}\n",
        );
        let d = dup
            .diagnostics
            .iter()
            .find(|d| d.code() == "E2001")
            .unwrap_or_else(|| panic!("重复事件处理器应报 E2001：{:?}", codes(&dup)));
        let text = format!("{d:?}");
        assert!(
            text.contains("bus.frame") && text.contains("只允许"),
            "诊断应指出 handle.event 与\"只允许一个\"：{text}"
        );
        // 不同 periph / 不同 event：不误报
        let ok = check(
            "periph a: Can(bitrate = 500_000)\n\
             periph b: Can(bitrate = 500_000)\n\n\
             on a.frame {\n}\n\
             on b.frame {\n}\n\
             on a.error {\n}\n\n\
             fn main() {}\n",
        );
        assert!(
            ok.diagnostics.is_empty(),
            "不同 periph/不同事件不该报重复：{:?}",
            codes(&ok)
        );
    }

    /// 内建函数：按实参定型（`abs(iN) -> uN`），参数不同型/边界反了要报错
    #[test]
    fn builtins_are_typed_from_arguments() {
        // abs 转同宽无符号
        let a = check("state S = {\n  v: u16 = 0\n}\nevery 10ms {\n  state.v = abs(-7i16)\n}\n");
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
        // 多参内建要求同型
        let b =
            check("state S = {\n  v: u16 = 0\n}\nevery 10ms {\n  state.v = min(1u16, 2u32)\n}\n");
        assert!(codes(&b).contains(&"E3001"), "{:?}", codes(&b));
        // clamp 边界反了（两侧字面量）
        let c = check(
            "state S = {\n  v: u16 = 0\n}\nevery 10ms {\n  state.v = clamp(5u16, 20u16, 10u16)\n}\n",
        );
        assert!(codes(&c).contains(&"E3004"), "{:?}", codes(&c));
    }

    /// 配置参数：未声明的参数名与类型不符都报 E9210（docs/05 §2.1）
    #[test]
    fn periph_config_params_are_checked() {
        let src = "periph a: Gpio.Output(fast = true) on board.led1\nperiph b: Gpio.Output(active_low = 3u16) on board.led2\n";
        let a = check(src);
        assert!(codes(&a).contains(&"E9210"));
        let e = a
            .diagnostics
            .iter()
            .find(|d| d.code() == "E9210")
            .expect("E9210");
        assert!(
            e.notes().iter().any(|n| n.contains("active_low")),
            "应列出可用参数：{:?}",
            e.notes()
        );
        // 合法参数不报错
        let ok = "periph a: Gpio.Output(active_low = true) on board.led1\n";
        let a2 = check(ok);
        assert!(
            a2.diagnostics.is_empty(),
            "{:?}",
            a2.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
    }

    /// 极性沿绑定链继承：板级包声明 active_low，应用不写也知道
    #[test]
    fn active_low_is_inherited_through_binding() {
        let chip = ChipInfo {
            package: "st/stm32f103c8t6".to_string(),
            interrupts: Vec::new(),
            pins: [(
                "pc13".to_string(),
                ChipPinInfo {
                    port: 'C',
                    bit: 13,
                    caps: vec!["Gpio.Output".to_string()],
                },
            )]
            .into_iter()
            .collect(),
        };
        let board = "import \"st/stm32f103c8t6\" as chip\npub periph led1: Gpio.Output(active_low = true) on chip.pc13\n";
        let app = "import \"zhul/bluepill\" as board\nperiph led: Gpio.Output on board.led1\nevery 10ms {\n  led.set(true)\n}\n";
        let parsed: Vec<_> = [board, app]
            .iter()
            .map(|src| zl_syntax::parse(FileId(0), src))
            .collect();
        let inputs: Vec<ModuleInput<'_>> = vec![
            ModuleInput {
                debug: false, // 最小补全（R13 线中断，语义由后续实现定）
                package: "zhul/bluepill",
                prefix: "zhul_bluepill__",
                src: board,
                cst: &parsed[0].cst,
                is_root: false,
                chip: Some(&chip),
                import_aliases: &[],
            },
            ModuleInput {
                debug: false, // 最小补全（R13 线中断，语义由后续实现定）
                package: "app",
                prefix: "",
                src: app,
                cst: &parsed[1].cst,
                is_root: true,
                chip: Some(&chip),
                import_aliases: &[],
            },
        ];
        let pa = analyze_project(&inputs);
        assert!(
            pa.diagnostics.is_empty(),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        assert!(
            pa.bindings[1]
                .iter()
                .any(|(n, p, b, inv, _)| n == "led" && *p == 'C' && *b == 13 && *inv),
            "应用应继承板级包的极性：{:?}",
            pa.bindings
        );
    }

    /// 跨模块类型：依赖导出 `pub type`，应用在类型位置与变体位置都能用
    #[test]
    fn cross_module_types() {
        let dep = "pub type Level = Dim | Normal | Bright\n";
        let root = "import \"zhul/sensor\" as sensor\nstate S = {\n  level: sensor.Level = Dim\n}\nevery 10ms {\n  state.level = Normal\n  match state.level {\n    Dim => state.level = Dim\n    Normal => state.level = Normal\n    Bright => state.level = Bright\n  }\n}\n";
        let pa = check_project(&[("zhul/sensor", dep, false), ("app", root, true)]);
        assert!(
            pa.diagnostics.is_empty(),
            "{:?}",
            pa.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
        // 非 pub 类型不可见 → E2001
        let dep_priv = "type Hidden = A | B\npub type Level = Dim | Normal | Bright\n";
        let root2 = "import \"zhul/sensor\" as sensor\nstate S = {\n  x: sensor.Hidden = A\n}\n";
        let pa2 = check_project(&[("zhul/sensor", dep_priv, false), ("app", root2, true)]);
        assert!(
            pa2.diagnostics.iter().any(|d| d.code() == "E2001"),
            "{:?}",
            pa2.diagnostics
                .iter()
                .map(|d| d.message())
                .collect::<Vec<_>>()
        );
    }

    /// 应用示例必须**零诊断** —— 这是 P1a 最重要的一条回归
    #[test]
    fn application_example_is_clean() {
        let a = check(APP);
        assert!(a.diagnostics.is_empty(), "示例出现诊断：{}", dump(&a, APP));
        // 顶层符号表
        let kinds: Vec<ItemKind> = a.items.iter().map(|i| i.kind).collect();
        assert!(kinds.contains(&ItemKind::State));
        assert!(kinds.contains(&ItemKind::Periph));
        assert!(kinds.contains(&ItemKind::Fn));
        assert!(kinds.contains(&ItemKind::Task));
        assert!(kinds.contains(&ItemKind::Event));
        assert!(kinds.contains(&ItemKind::Interrupt));
        assert!(kinds.contains(&ItemKind::Test));
        // 外设的种类路径被记录
        let led = a.items.iter().find(|i| i.name == "led").expect("led");
        assert_eq!(
            led.ty.as_ref().map(Type::name),
            Some("Gpio.Output".to_string())
        );
        // 常量类型被推导出来
        let th = a
            .items
            .iter()
            .find(|i| i.name == "THRESHOLD")
            .expect("THRESHOLD");
        assert_eq!(th.ty.as_ref().map(Type::name), Some("u16".to_string()));
    }

    #[test]
    fn expression_types_are_recorded() {
        let src = "fn f() -> u16 { let a: u16 = 1\n a }";
        let a = check(src);
        assert!(a.diagnostics.is_empty(), "{:?}", codes(&a));
        // 至少记录了一些表达式的类型
        assert!(a.expr_types.values().any(|t| *t == Type::Int(IntTy::U16)));
    }
}
