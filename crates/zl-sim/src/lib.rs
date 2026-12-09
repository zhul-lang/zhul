//! `zl-sim` —— MIR 确定性解释器与虚拟时间仿真（第一批切片）。
//!
//! 设计依据：
//! - [`docs/12-仿真与设备模型.md`](../../docs/12-仿真与设备模型.md)（虚拟时间、确定性、诚实边界）
//! - [`spec/type-system.md`](../../spec/type-system.md) §3（`as` 宽→窄转换越界运行期 trap `E4001`）
//! - [`spec/language-semantics.md`](../../spec/language-semantics.md)（整数溢出/回绕/饱和、除零、数组越界）
//!
//! 诚实边界（项目铁律）：
//! - 遇到尚未建模的外设方法或硬件特性，一律返回 [`SimExit::Unsupported`] 并写清原因，
//!   **绝不静默跳过或假装返回 0**。
//! - 虚拟时间由计数器确定性推进，**绝不调用真实睡眠**。

use std::collections::BTreeMap;

use zl_mir::{BinOp, Const, Expr, Init, Program, Stmt, Target, Ty, UnOp};

/// 运行时值。
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// 整数值（携带精确 MIR 整数类型，便于按位宽/符号执行运算与窄化检查）。
    Int(i128, Ty),
    /// 布尔值。
    Bool(bool),
    /// 浮点值（`f32`）。
    Float(f64),
    /// 字节字符串。
    Str(Vec<u8>),
    /// 定长数组。
    Array(Vec<Value>, Ty),
    /// 记录（字段按声明序）。
    Record(Vec<Value>, Ty),
    /// 联合变体。
    Variant {
        /// 所属联合类型。
        ty: Ty,
        /// 变体索引。
        variant: u16,
        /// 可选载荷。
        payload: Option<Box<Value>>,
    },
    /// 无值（`void`）。
    Void,
}

impl Value {
    /// 读取整数值（非整数返回 `None`）。
    pub fn as_i128(&self) -> Option<i128> {
        match self {
            Value::Int(v, _) => Some(*v),
            _ => None,
        }
    }

    /// 读取布尔值（非布尔返回 `None`）。
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }
}

/// 仿真退出原因。
#[derive(Debug, Clone, PartialEq)]
pub enum SimExit {
    /// 正常结束（`main` 或调度窗口运行完毕）。
    Ok,
    /// `main` 显式返回值。
    Return(Value),
    /// 运行期 trap（如 `E4001` 窄化越界、除零、数组越界、断言失败、检查溢出）。
    Trap(String),
    /// 用户显式 `panic "..."`。
    Panic(String),
    /// 达到步数上限（防止死循环）。
    StepLimitExceeded,
    /// 遇到尚未支持的外设/内建/构造（不静默跳过）。
    Unsupported(String),
}

/// 仿真配置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SimOptions {
    /// 最大执行步数（默认 100,000）。
    pub max_steps: u64,
    /// 执行完 `main` 后额外推进的虚拟时间（毫秒；用于驱动 `every` / `after`）。
    pub virtual_ms: u64,
    /// 最大函数调用栈深度（默认 64）。
    pub max_depth: usize,
}

impl Default for SimOptions {
    fn default() -> Self {
        Self {
            max_steps: 100_000,
            virtual_ms: 0,
            max_depth: 64,
        }
    }
}

/// 一次 MIR 仿真的完整观测结果。
#[derive(Debug, Clone, PartialEq)]
pub struct SimOutcome {
    /// 已执行的语句/表达式步数。
    pub steps: u64,
    /// 观测到的最大调用栈深度。
    pub max_stack_depth: usize,
    /// 当前虚拟时间（毫秒）。
    pub virtual_time_ms: u64,
    /// 执行轨迹（`dbg.println` / 调度事件等）。
    pub trace: Vec<String>,
    /// 结束时的 `state` 字段快照（按字段名排序）。
    pub state: BTreeMap<String, Value>,
    /// 退出原因。
    pub exit: SimExit,
}

/// 使用默认配置运行 MIR 程序。
pub fn run_mir(program: &Program) -> SimOutcome {
    run_mir_with(program, SimOptions::default())
}

/// 使用指定配置运行 MIR 程序（先初始化 `state`，若存在 `fn main` 则执行，再推进 `opts.virtual_ms` 虚拟时间）。
pub fn run_mir_with(program: &Program, opts: SimOptions) -> SimOutcome {
    let mut vm = Vm::new(program, opts);
    if let Err(exit) = vm.init_state() {
        return vm.finish(exit);
    }

    // 1. 执行 `main`（若存在）
    if program.fns.iter().any(|f| f.name == "main") {
        match vm.call_fn("main", Vec::new()) {
            Ok(Value::Void) => {}
            Ok(v) if opts.virtual_ms == 0 => return vm.finish(SimExit::Return(v)),
            Ok(_) => {}
            Err(Flow::Exit(exit)) => return vm.finish(exit),
            Err(Flow::Return(v)) if opts.virtual_ms == 0 => return vm.finish(SimExit::Return(v)),
            Err(Flow::Return(_)) => {}
            Err(Flow::Break | Flow::Continue) => {
                return vm.finish(SimExit::Trap("循环外出现 break/continue".to_string()));
            }
        }
    }

    // 2. 按虚拟时间推进 `every` / `after` 调度（不睡真实时间）
    if opts.virtual_ms > 0 {
        if let Err(exit) = vm.advance_virtual_time(opts.virtual_ms) {
            return vm.finish(exit);
        }
    }

    vm.finish(SimExit::Ok)
}

/// 推进虚拟时间 `dt_ms` 并返回结果（便捷入口，等价于 `run_mir_with` 设置 `virtual_ms = dt_ms`）。
pub fn step_virtual_time(program: &Program, dt_ms: u64, mut opts: SimOptions) -> SimOutcome {
    opts.virtual_ms = dt_ms;
    run_mir_with(program, opts)
}

enum Flow {
    Return(Value),
    Break,
    Continue,
    Exit(SimExit),
}

struct Vm<'a> {
    program: &'a Program,
    opts: SimOptions,
    state: BTreeMap<String, Value>,
    consts: BTreeMap<String, Value>,
    frames: Vec<BTreeMap<String, Value>>,
    steps: u64,
    max_stack_depth: usize,
    virtual_time_ms: u64,
    trace: Vec<String>,
    /// 记录已触发过的 `after` 一次性任务下标。
    oneshot_fired: Vec<bool>,
}

impl<'a> Vm<'a> {
    fn new(program: &'a Program, opts: SimOptions) -> Self {
        let oneshot_fired = vec![false; program.tasks.len()];
        Self {
            program,
            opts,
            state: BTreeMap::new(),
            consts: BTreeMap::new(),
            frames: Vec::new(),
            steps: 0,
            max_stack_depth: 0,
            virtual_time_ms: 0,
            trace: Vec::new(),
            oneshot_fired,
        }
    }

    fn finish(self, exit: SimExit) -> SimOutcome {
        SimOutcome {
            steps: self.steps,
            max_stack_depth: self.max_stack_depth,
            virtual_time_ms: self.virtual_time_ms,
            trace: self.trace,
            state: self.state,
            exit,
        }
    }

    fn tick_step(&mut self) -> Result<(), Flow> {
        self.steps += 1;
        if self.steps > self.opts.max_steps {
            return Err(Flow::Exit(SimExit::StepLimitExceeded));
        }
        Ok(())
    }

    fn init_state(&mut self) -> Result<(), SimExit> {
        for c in &self.program.consts {
            let v = eval_init(self.program, &c.value, c.ty)?;
            self.consts.insert(c.name.clone(), v);
        }
        for (name, bytes) in &self.program.str_consts {
            self.consts.insert(name.clone(), Value::Str(bytes.clone()));
        }
        for f in &self.program.state {
            let v = eval_init(self.program, &f.init, f.ty)?;
            self.state.insert(f.name.clone(), v);
        }
        Ok(())
    }

    /// 确定性推进虚拟时间（逐毫秒检查 `every` 与 `after` 到期条件，见 `docs/12 §5`）。
    fn advance_virtual_time(&mut self, dt_ms: u64) -> Result<(), SimExit> {
        for _ in 0..dt_ms {
            self.virtual_time_ms = self.virtual_time_ms.saturating_add(1);
            let now = self.virtual_time_ms;
            for idx in 0..self.program.tasks.len() {
                let task = &self.program.tasks[idx];
                if task.period_ms == 0 {
                    continue;
                }
                let due = if task.oneshot {
                    !self.oneshot_fired[idx] && now >= task.period_ms
                } else {
                    now % task.period_ms == 0
                };
                if !due {
                    continue;
                }
                if task.oneshot {
                    self.oneshot_fired[idx] = true;
                }
                self.trace.push(format!("task:{}@{}ms", task.name, now));
                self.frames.push(BTreeMap::new());
                self.max_stack_depth = self.max_stack_depth.max(self.frames.len());
                let res = self.exec_block(&task.body);
                self.frames.pop();
                match res {
                    Ok(_) | Err(Flow::Return(_)) => {}
                    Err(Flow::Exit(e)) => return Err(e),
                    Err(Flow::Break | Flow::Continue) => {
                        return Err(SimExit::Trap("任务顶层出现 break/continue".to_string()));
                    }
                }
            }
        }
        Ok(())
    }

    fn call_fn(&mut self, name: &str, args: Vec<Value>) -> Result<Value, Flow> {
        let Some(f) = self
            .program
            .fns
            .iter()
            .find(|f| f.name == name || format!("{}{}", f.prefix, f.name) == name)
        else {
            return Err(Flow::Exit(SimExit::Unsupported(format!(
                "找不到函数 `{name}`"
            ))));
        };
        if self.frames.len() >= self.opts.max_depth {
            return Err(Flow::Exit(SimExit::Trap(format!(
                "调用栈深度超过上限 {}",
                self.opts.max_depth
            ))));
        }
        let mut frame = BTreeMap::new();
        for ((pname, _pty), val) in f.params.iter().zip(args) {
            frame.insert(pname.clone(), val);
        }
        self.frames.push(frame);
        self.max_stack_depth = self.max_stack_depth.max(self.frames.len());
        let res = self.exec_block(&f.body);
        self.frames.pop();
        match res {
            Ok(v) => Ok(v),
            Err(Flow::Return(v)) => Ok(v),
            Err(other) => Err(other),
        }
    }

    fn exec_block(&mut self, stmts: &[Stmt]) -> Result<Value, Flow> {
        let mut last = Value::Void;
        for s in stmts {
            last = self.exec_stmt(s)?;
        }
        Ok(last)
    }

    fn exec_stmt(&mut self, stmt: &Stmt) -> Result<Value, Flow> {
        self.tick_step()?;
        match stmt {
            Stmt::Let { name, value, .. } => {
                let v = self.eval_expr(value)?;
                if let Some(frame) = self.frames.last_mut() {
                    frame.insert(name.clone(), v);
                }
                Ok(Value::Void)
            }
            Stmt::Assign { target, value } => {
                let v = self.eval_expr(value)?;
                self.assign(target, v)?;
                Ok(Value::Void)
            }
            Stmt::Expr(e) => self.eval_expr(e),
            Stmt::If { cond, then, els } => {
                let c = self.eval_bool(cond)?;
                if c {
                    self.exec_block(then)
                } else {
                    self.exec_block(els)
                }
            }
            Stmt::While { cond, body } => {
                while self.eval_bool(cond)? {
                    self.tick_step()?;
                    match self.exec_block(body) {
                        Ok(_) => {}
                        Err(Flow::Continue) => continue,
                        Err(Flow::Break) => break,
                        Err(other) => return Err(other),
                    }
                }
                Ok(Value::Void)
            }
            Stmt::ForRange { name, lo, hi, body } => {
                let lo_val = self.eval_expr(lo)?;
                let hi_val = self.eval_expr(hi)?;
                let (mut cur, ty) = match lo_val {
                    Value::Int(v, t) => (v, t),
                    _ => return Err(Flow::Exit(SimExit::Trap("for 起点不是整数".to_string()))),
                };
                let end = hi_val
                    .as_i128()
                    .ok_or_else(|| Flow::Exit(SimExit::Trap("for 终点不是整数".to_string())))?;
                while cur < end {
                    self.tick_step()?;
                    if let Some(frame) = self.frames.last_mut() {
                        frame.insert(name.clone(), Value::Int(cur, ty));
                    }
                    match self.exec_block(body) {
                        Ok(_) | Err(Flow::Continue) => {}
                        Err(Flow::Break) => break,
                        Err(other) => return Err(other),
                    }
                    cur += 1;
                }
                Ok(Value::Void)
            }
            Stmt::Loop { body } => {
                loop {
                    self.tick_step()?;
                    match self.exec_block(body) {
                        Ok(_) | Err(Flow::Continue) => {}
                        Err(Flow::Break) => break,
                        Err(other) => return Err(other),
                    }
                }
                Ok(Value::Void)
            }
            Stmt::Break => Err(Flow::Break),
            Stmt::Continue => Err(Flow::Continue),
            Stmt::Match { scrutinee, arms } => {
                let sv = self.eval_expr(scrutinee)?;
                self.exec_match(sv, arms)
            }
            Stmt::Critical(body) => self.exec_block(body),
            Stmt::Assert(cond) => {
                if !self.eval_bool(cond)? {
                    return Err(Flow::Exit(SimExit::Trap("assert 失败".to_string())));
                }
                Ok(Value::Void)
            }
            Stmt::Dbg(d) => {
                let mut line = String::new();
                for arg in &d.args {
                    match arg {
                        zl_mir::DbgArg::Label(b) => {
                            line.push_str(&String::from_utf8_lossy(b));
                        }
                        zl_mir::DbgArg::Value(e, _) => {
                            let v = self.eval_expr(e)?;
                            line.push_str(&format_value(&v));
                        }
                    }
                }
                self.trace.push(line);
                Ok(Value::Void)
            }
            Stmt::Panic(msg) => Err(Flow::Exit(SimExit::Panic(msg.clone()))),
            Stmt::Return(expr) => {
                let v = match expr {
                    Some(e) => self.eval_expr(e)?,
                    None => Value::Void,
                };
                Err(Flow::Return(v))
            }
            Stmt::Bind { name, fake, .. } => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未建模测试替身 bind {name} = {}",
                fake.name()
            )))),
        }
    }

    fn exec_match(&mut self, scrutinee: Value, arms: &[zl_mir::Arm]) -> Result<Value, Flow> {
        let (variant, payload) = match scrutinee {
            Value::Variant {
                variant, payload, ..
            } => (variant, payload),
            _ => {
                return Err(Flow::Exit(SimExit::Trap(
                    "match 判别式不是联合值".to_string(),
                )));
            }
        };
        for arm in arms {
            if arm.variant == variant {
                if let (Some((bname, _)), Some(pv)) = (&arm.binding, payload) {
                    if let Some(frame) = self.frames.last_mut() {
                        frame.insert(bname.clone(), *pv);
                    }
                }
                return self.exec_block(&arm.body);
            }
        }
        Err(Flow::Exit(SimExit::Trap(format!(
            "match 未命中任何变体（variant={variant}）"
        ))))
    }

    fn assign(&mut self, target: &Target, value: Value) -> Result<(), Flow> {
        match target {
            Target::StateField(name) => {
                self.state.insert(name.clone(), value);
                Ok(())
            }
            Target::Local(name) => {
                if let Some(frame) = self.frames.last_mut() {
                    frame.insert(name.clone(), value);
                }
                Ok(())
            }
            Target::Index {
                name,
                is_state,
                index,
                len,
                ..
            } => {
                let idx_val = self.eval_expr(index)?;
                let idx = idx_val
                    .as_i128()
                    .ok_or_else(|| Flow::Exit(SimExit::Trap("数组下标不是整数".to_string())))?;
                if idx < 0 || idx >= i128::from(*len) {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "数组下标越界：{idx} 不在 0..{len}"
                    ))));
                }
                let arr_ref = if *is_state {
                    self.state.get_mut(name)
                } else {
                    self.frames.last_mut().and_then(|f| f.get_mut(name))
                };
                match arr_ref {
                    Some(Value::Array(elems, _)) => {
                        elems[idx as usize] = value;
                        Ok(())
                    }
                    _ => Err(Flow::Exit(SimExit::Trap(format!("目标 `{name}` 不是数组")))),
                }
            }
            Target::StatePath { field, path } => {
                let Some(root) = self.state.get_mut(field) else {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "找不到 state 字段 `{field}`"
                    ))));
                };
                set_record_path(self.program, root, path, value)
            }
            Target::LocalPath { name, path } => {
                let Some(root) = self.frames.last_mut().and_then(|f| f.get_mut(name)) else {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "找不到局部变量 `{name}`"
                    ))));
                };
                set_record_path(self.program, root, path, value)
            }
            Target::IndexPath {
                field,
                index,
                len,
                path,
            } => {
                let idx = self
                    .eval_expr(index)?
                    .as_i128()
                    .ok_or_else(|| Flow::Exit(SimExit::Trap("数组下标不是整数".to_string())))?;
                if idx < 0 || idx >= i128::from(*len) {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "数组下标越界：{idx} 不在 0..{len}"
                    ))));
                }
                let Some(Value::Array(elems, _)) = self.state.get_mut(field) else {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "state 字段 `{field}` 不是数组"
                    ))));
                };
                set_record_path(self.program, &mut elems[idx as usize], path, value)
            }
            Target::BufIndex { name, .. } => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未实现 Buf 下标写入：{name}"
            )))),
        }
    }

    fn eval_bool(&mut self, expr: &Expr) -> Result<bool, Flow> {
        let v = self.eval_expr(expr)?;
        v.as_bool()
            .ok_or_else(|| Flow::Exit(SimExit::Trap("期望 bool 表达式".to_string())))
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, Flow> {
        self.tick_step()?;
        match expr {
            Expr::Const(c, ty) => Ok(match *c {
                Const::Int(v) => Value::Int(v, *ty),
                Const::Bool(b) => Value::Bool(b),
                Const::Float(f) => Value::Float(f),
            }),
            Expr::StateField(name, _) => self
                .state
                .get(name)
                .cloned()
                .ok_or_else(|| Flow::Exit(SimExit::Trap(format!("未找到 state 字段 `{name}`")))),
            Expr::Local(name, _) => self
                .frames
                .last()
                .and_then(|f| f.get(name))
                .cloned()
                .ok_or_else(|| Flow::Exit(SimExit::Trap(format!("未找到局部变量 `{name}`")))),
            Expr::ConstRef(name, _) => self
                .consts
                .get(name)
                .cloned()
                .ok_or_else(|| Flow::Exit(SimExit::Trap(format!("未找到常量 `{name}`")))),
            Expr::Un(op, inner, ty) => {
                let v = self.eval_expr(inner)?;
                eval_unary(*op, v, *ty)
            }
            Expr::Bin(op, lhs, rhs, ty) => {
                // `bool` 的 `and` / `or` 必须短路（spec/language-semantics.md）
                if *ty == Ty::Bool && matches!(op, BinOp::And | BinOp::Or) {
                    let lv = self.eval_expr(lhs)?;
                    if let Value::Bool(lb) = lv {
                        return match op {
                            BinOp::And => {
                                if !lb {
                                    Ok(Value::Bool(false))
                                } else {
                                    Ok(Value::Bool(self.eval_bool(rhs)?))
                                }
                            }
                            BinOp::Or => {
                                if lb {
                                    Ok(Value::Bool(true))
                                } else {
                                    Ok(Value::Bool(self.eval_bool(rhs)?))
                                }
                            }
                            _ => unreachable!(),
                        };
                    }
                    let rv = self.eval_expr(rhs)?;
                    return eval_binary(*op, lv, rv, *ty);
                }
                let lv = self.eval_expr(lhs)?;
                let rv = self.eval_expr(rhs)?;
                eval_binary(*op, lv, rv, *ty)
            }
            Expr::Cast(inner, dst) => {
                let v = self.eval_expr(inner)?;
                eval_cast(v, *dst, false)
            }
            Expr::CastChecked(inner, dst) => {
                let v = self.eval_expr(inner)?;
                eval_cast(v, *dst, true)
            }
            Expr::Call(name, args, _) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval_expr(a)?);
                }
                self.call_fn(name, vals)
            }
            Expr::Intrinsic(name, args, ty) => {
                let mut vals = Vec::with_capacity(args.len());
                for a in args {
                    vals.push(self.eval_expr(a)?);
                }
                self.eval_intrinsic(name, vals, *ty)
            }
            Expr::If(cond, then, els, _) => {
                if self.eval_bool(cond)? {
                    self.exec_block(then)
                } else {
                    self.exec_block(els)
                }
            }
            Expr::Index { base, index, .. } => {
                let bv = self.eval_expr(base)?;
                let iv = self.eval_expr(index)?;
                let idx = iv
                    .as_i128()
                    .ok_or_else(|| Flow::Exit(SimExit::Trap("数组下标不是整数".to_string())))?;
                match bv {
                    Value::Array(elems, _) => {
                        if idx < 0 || idx >= elems.len() as i128 {
                            return Err(Flow::Exit(SimExit::Trap(format!(
                                "数组下标越界：{idx} 不在 0..{}",
                                elems.len()
                            ))));
                        }
                        Ok(elems[idx as usize].clone())
                    }
                    _ => Err(Flow::Exit(SimExit::Trap("下标基址不是数组".to_string()))),
                }
            }
            Expr::ArrayLit { elems, ty } => {
                let mut out = Vec::with_capacity(elems.len());
                for e in elems {
                    out.push(self.eval_expr(e)?);
                }
                Ok(Value::Array(out, *ty))
            }
            Expr::RecordLit(ty, fields) => {
                let mut out = Vec::with_capacity(fields.len());
                for e in fields {
                    out.push(self.eval_expr(e)?);
                }
                Ok(Value::Record(out, *ty))
            }
            Expr::Field(base, field, _) => {
                let bv = self.eval_expr(base)?;
                match bv {
                    Value::Record(fields, Ty::Record(id)) => {
                        let rec = self.program.records.get(id as usize).ok_or_else(|| {
                            Flow::Exit(SimExit::Trap(format!("未知记录类型 #{id}")))
                        })?;
                        let pos =
                            rec.fields
                                .iter()
                                .position(|(n, _)| n == field)
                                .ok_or_else(|| {
                                    Flow::Exit(SimExit::Trap(format!(
                                        "记录 `{}` 无字段 `{field}`",
                                        rec.name
                                    )))
                                })?;
                        Ok(fields[pos].clone())
                    }
                    _ => Err(Flow::Exit(SimExit::Trap(format!(
                        "字段访问 `{field}` 的基址不是记录"
                    )))),
                }
            }
            Expr::Variant { ty, variant, arg } => {
                let payload = match arg {
                    Some(e) => Some(Box::new(self.eval_expr(e)?)),
                    None => None,
                };
                Ok(Value::Variant {
                    ty: *ty,
                    variant: *variant,
                    payload,
                })
            }
            Expr::Match {
                scrutinee, arms, ..
            } => {
                let sv = self.eval_expr(scrutinee)?;
                self.exec_match(sv, arms)
            }
            Expr::StrLit(idx) => {
                let bytes = self
                    .program
                    .strings
                    .get(*idx as usize)
                    .cloned()
                    .unwrap_or_default();
                Ok(Value::Str(bytes))
            }
            Expr::Periph { handle, method, .. } => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未建模外设调用：{handle}.{method}()"
            )))),
            Expr::Handle(h) => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未建模外设句柄值：{h}"
            )))),
            Expr::BufCall { method, .. } => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未建模 Buf 方法：{method}()"
            )))),
            Expr::StrView { .. } | Expr::StrAsArray(_) => Err(Flow::Exit(SimExit::Unsupported(
                "批次 1 尚未建模字符串视图/字节视图".to_string(),
            ))),
        }
    }

    fn eval_intrinsic(&mut self, name: &str, args: Vec<Value>, ty: Ty) -> Result<Value, Flow> {
        match name {
            "zl_step_ms" | "step" => {
                let dt = args.first().and_then(Value::as_i128).unwrap_or(0);
                if dt < 0 {
                    return Err(Flow::Exit(SimExit::Trap("step(dt) 不能为负".to_string())));
                }
                self.advance_virtual_time(dt as u64).map_err(Flow::Exit)?;
                Ok(Value::Void)
            }
            "zl_now_ms" | "now_ms" => Ok(Value::Int(i128::from(self.virtual_time_ms), ty)),
            n if n.starts_with("zl_clamp_") || n == "clamp" => {
                if args.len() == 3 {
                    if let (Some(x), Some(lo), Some(hi)) =
                        (args[0].as_i128(), args[1].as_i128(), args[2].as_i128())
                    {
                        return Ok(Value::Int(x.clamp(lo, hi), ty));
                    }
                }
                Err(Flow::Exit(SimExit::Trap("clamp 参数非法".to_string())))
            }
            n if n.starts_with("zl_min_") || n == "min" => {
                if args.len() == 2 {
                    if let (Some(a), Some(b)) = (args[0].as_i128(), args[1].as_i128()) {
                        return Ok(Value::Int(a.min(b), ty));
                    }
                }
                Err(Flow::Exit(SimExit::Trap("min 参数非法".to_string())))
            }
            n if n.starts_with("zl_max_") || n == "max" => {
                if args.len() == 2 {
                    if let (Some(a), Some(b)) = (args[0].as_i128(), args[1].as_i128()) {
                        return Ok(Value::Int(a.max(b), ty));
                    }
                }
                Err(Flow::Exit(SimExit::Trap("max 参数非法".to_string())))
            }
            n if n.starts_with("zl_abs_") || n == "abs" => {
                if let Some(a) = args.first().and_then(Value::as_i128) {
                    let (min, max) = int_bounds(ty).ok_or_else(|| {
                        Flow::Exit(SimExit::Trap("abs 仅支持整数类型".to_string()))
                    })?;
                    let r = a.abs();
                    if r < min || r > max {
                        return Err(Flow::Exit(SimExit::Trap("abs 溢出".to_string())));
                    }
                    return Ok(Value::Int(r, ty));
                }
                Err(Flow::Exit(SimExit::Trap("abs 参数非法".to_string())))
            }
            other => Err(Flow::Exit(SimExit::Unsupported(format!(
                "批次 1 尚未实现内建函数：{other}"
            )))),
        }
    }
}

fn eval_init(program: &Program, init: &Init, ty: Ty) -> Result<Value, SimExit> {
    match init {
        Init::Scalar(Const::Int(v)) => Ok(Value::Int(*v, ty)),
        Init::Scalar(Const::Bool(b)) => Ok(Value::Bool(*b)),
        Init::Scalar(Const::Float(f)) => Ok(Value::Float(*f)),
        Init::Variant(idx) => Ok(Value::Variant {
            ty,
            variant: *idx,
            payload: None,
        }),
        Init::ArrayLit(elems) => {
            let elem_ty = match ty {
                Ty::Array(id) => program
                    .arrays
                    .get(id as usize)
                    .map(|a| a.elem)
                    .unwrap_or(Ty::U8),
                _ => Ty::U8,
            };
            let mut out = Vec::with_capacity(elems.len());
            for e in elems {
                out.push(eval_init(program, e, elem_ty)?);
            }
            Ok(Value::Array(out, ty))
        }
        Init::RecordLit(fields) => {
            let field_tys: Vec<Ty> = match ty {
                Ty::Record(id) => program
                    .records
                    .get(id as usize)
                    .map(|r| r.fields.iter().map(|(_, t)| *t).collect())
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            let mut out = Vec::with_capacity(fields.len());
            for (i, f) in fields.iter().enumerate() {
                let ft = field_tys.get(i).copied().unwrap_or(Ty::U32);
                out.push(eval_init(program, f, ft)?);
            }
            Ok(Value::Record(out, ty))
        }
    }
}

fn set_record_path(
    program: &Program,
    cur: &mut Value,
    path: &[String],
    val: Value,
) -> Result<(), Flow> {
    if path.is_empty() {
        *cur = val;
        return Ok(());
    }
    match cur {
        Value::Record(fields, Ty::Record(id)) => {
            let rec = program
                .records
                .get(*id as usize)
                .ok_or_else(|| Flow::Exit(SimExit::Trap(format!("未知记录类型 #{id}"))))?;
            let pos = rec
                .fields
                .iter()
                .position(|(n, _)| n == &path[0])
                .ok_or_else(|| {
                    Flow::Exit(SimExit::Trap(format!(
                        "记录 `{}` 无字段 `{}`",
                        rec.name, path[0]
                    )))
                })?;
            set_record_path(program, &mut fields[pos], &path[1..], val)
        }
        _ => Err(Flow::Exit(SimExit::Trap(
            "路径赋值目标不是记录".to_string(),
        ))),
    }
}

/// 整数类型的精确表示区间 `[min, max]`（`spec/type-system.md` §1）。
fn int_bounds(ty: Ty) -> Option<(i128, i128)> {
    Some(match ty {
        Ty::U8 => (0, i128::from(u8::MAX)),
        Ty::U16 => (0, i128::from(u16::MAX)),
        Ty::U32 | Ty::Duration => (0, i128::from(u32::MAX)),
        Ty::U64 => (0, i128::from(u64::MAX)),
        Ty::I8 => (i128::from(i8::MIN), i128::from(i8::MAX)),
        Ty::I16 => (i128::from(i16::MIN), i128::from(i16::MAX)),
        Ty::I32 => (i128::from(i32::MIN), i128::from(i32::MAX)),
        Ty::I64 => (i128::from(i64::MIN), i128::from(i64::MAX)),
        _ => return None,
    })
}

/// 按目标整数位宽做二补码回绕截断。
fn wrap_int(v: i128, ty: Ty) -> Option<i128> {
    Some(match ty {
        Ty::U8 => i128::from(v as u8),
        Ty::U16 => i128::from(v as u16),
        Ty::U32 | Ty::Duration => i128::from(v as u32),
        Ty::U64 => i128::from(v as u64),
        Ty::I8 => i128::from(v as i8),
        Ty::I16 => i128::from(v as i16),
        Ty::I32 => i128::from(v as i32),
        Ty::I64 => i128::from(v as i64),
        _ => return None,
    })
}

fn eval_cast(v: Value, dst: Ty, checked: bool) -> Result<Value, Flow> {
    match v {
        Value::Int(x, _) => {
            let Some((min, max)) = int_bounds(dst) else {
                if dst == Ty::Bool {
                    return Ok(Value::Bool(x != 0));
                }
                if dst == Ty::F32 {
                    return Ok(Value::Float(x as f64));
                }
                return Err(Flow::Exit(SimExit::Unsupported(format!(
                    "不支持转换到目标类型 {:?}",
                    dst
                ))));
            };
            if checked && (x < min || x > max) {
                // `spec/type-system.md §3`：宽→窄越界必须触发 E4001 trap（与 C 后端一致）
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "E4001: 运行期窄化转换越界：{x} 超出 {} 范围 [{min}..={max}]",
                    dst.c_name()
                ))));
            }
            let wrapped = wrap_int(x, dst).unwrap_or(x);
            Ok(Value::Int(wrapped, dst))
        }
        Value::Bool(b) => {
            if int_bounds(dst).is_some() {
                Ok(Value::Int(if b { 1 } else { 0 }, dst))
            } else if dst == Ty::Bool {
                Ok(Value::Bool(b))
            } else {
                Err(Flow::Exit(SimExit::Unsupported(format!(
                    "不支持 bool 转换到 {:?}",
                    dst
                ))))
            }
        }
        Value::Float(f) => {
            if dst == Ty::F32 {
                Ok(Value::Float(f))
            } else if let Some((min, max)) = int_bounds(dst) {
                let x = f as i128;
                if checked && (x < min || x > max) {
                    return Err(Flow::Exit(SimExit::Trap(format!(
                        "E4001: 浮点窄化越界：{f} 超出 {}",
                        dst.c_name()
                    ))));
                }
                Ok(Value::Int(wrap_int(x, dst).unwrap_or(x), dst))
            } else {
                Err(Flow::Exit(SimExit::Unsupported(format!(
                    "不支持浮点转换到 {:?}",
                    dst
                ))))
            }
        }
        other => Err(Flow::Exit(SimExit::Unsupported(format!(
            "不支持从 {:?} 转换到 {:?}",
            other, dst
        )))),
    }
}

fn eval_unary(op: UnOp, v: Value, ty: Ty) -> Result<Value, Flow> {
    match (op, v) {
        (UnOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
        (UnOp::Neg, Value::Int(x, _)) => {
            let (min, max) = int_bounds(ty)
                .ok_or_else(|| Flow::Exit(SimExit::Trap("取负目标不是整数".to_string())))?;
            let r = -x;
            if r < min || r > max {
                return Err(Flow::Exit(SimExit::Trap(format!("取负溢出：-{x}"))));
            }
            Ok(Value::Int(r, ty))
        }
        (UnOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
        (UnOp::BitNot, Value::Int(x, _)) => {
            let r = wrap_int(!x, ty)
                .ok_or_else(|| Flow::Exit(SimExit::Trap("按位取反目标不是整数".to_string())))?;
            Ok(Value::Int(r, ty))
        }
        _ => Err(Flow::Exit(SimExit::Trap("一元运算类型不匹配".to_string()))),
    }
}

fn eval_binary(op: BinOp, lhs: Value, rhs: Value, ty: Ty) -> Result<Value, Flow> {
    // 布尔运算
    if let (Value::Bool(a), Value::Bool(b)) = (&lhs, &rhs) {
        return Ok(Value::Bool(match op {
            BinOp::Eq => a == b,
            BinOp::Ne => a != b,
            BinOp::And => *a && *b,
            BinOp::Or => *a || *b,
            BinOp::Xor => a ^ b,
            _ => {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "bool 不支持二元运算 {op:?}"
                ))));
            }
        }));
    }

    // 联合等值比较（无载荷变体）
    if let (
        Value::Variant {
            variant: va,
            payload: pa,
            ..
        },
        Value::Variant {
            variant: vb,
            payload: pb,
            ..
        },
    ) = (&lhs, &rhs)
    {
        return match op {
            BinOp::Eq => Ok(Value::Bool(va == vb && pa == pb)),
            BinOp::Ne => Ok(Value::Bool(va != vb || pa != pb)),
            _ => Err(Flow::Exit(SimExit::Trap(format!(
                "联合不支持二元运算 {op:?}"
            )))),
        };
    }

    // 整数运算（含 u64 / i64）
    let (Some(a), Some(b)) = (lhs.as_i128(), rhs.as_i128()) else {
        return Err(Flow::Exit(SimExit::Unsupported(format!(
            "二元运算 {op:?} 的操作数类型暂不支持"
        ))));
    };

    if op.is_cmp() {
        return Ok(Value::Bool(match op {
            BinOp::Eq => a == b,
            BinOp::Ne => a != b,
            BinOp::Lt => a < b,
            BinOp::Le => a <= b,
            BinOp::Gt => a > b,
            BinOp::Ge => a >= b,
            _ => unreachable!(),
        }));
    }

    let (min, max) = int_bounds(ty)
        .ok_or_else(|| Flow::Exit(SimExit::Trap(format!("整数运算结果类型非法：{ty:?}"))))?;
    let bits = ty.bits().unwrap_or(32);

    let res = match op {
        BinOp::Add | BinOp::AddChk => {
            let r = a + b;
            if r < min || r > max {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "整数加法溢出：{a} + {b} 超出 {}",
                    ty.c_name()
                ))));
            }
            r
        }
        BinOp::Sub | BinOp::SubChk => {
            let r = a - b;
            if r < min || r > max {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "整数减法溢出：{a} - {b} 超出 {}",
                    ty.c_name()
                ))));
            }
            r
        }
        BinOp::Mul | BinOp::MulChk => {
            let r = a * b;
            if r < min || r > max {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "整数乘法溢出：{a} * {b} 超出 {}",
                    ty.c_name()
                ))));
            }
            r
        }
        BinOp::Div => {
            if b == 0 {
                return Err(Flow::Exit(SimExit::Trap("整数除零".to_string())));
            }
            let r = a / b;
            if r < min || r > max {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "整数除法溢出：{a} / {b}"
                ))));
            }
            r
        }
        BinOp::Rem => {
            if b == 0 {
                return Err(Flow::Exit(SimExit::Trap("整数取模除零".to_string())));
            }
            // 有符号 MIN % -1 会触发硬件异常，与 C / Rust 一致 trap
            if a == min && b == -1 && !ty.is_unsigned() {
                return Err(Flow::Exit(SimExit::Trap(
                    "整数取模溢出：MIN % -1".to_string(),
                )));
            }
            a % b
        }
        BinOp::AddWrap => wrap_int(a.wrapping_add(b), ty).unwrap_or(0),
        BinOp::SubWrap => wrap_int(a.wrapping_sub(b), ty).unwrap_or(0),
        BinOp::MulWrap => wrap_int(a.wrapping_mul(b), ty).unwrap_or(0),
        BinOp::AddSat => (a + b).clamp(min, max),
        BinOp::SubSat => (a - b).clamp(min, max),
        BinOp::MulSat => (a * b).clamp(min, max),
        BinOp::And => wrap_int(a & b, ty).unwrap_or(0),
        BinOp::Or => wrap_int(a | b, ty).unwrap_or(0),
        BinOp::Xor => wrap_int(a ^ b, ty).unwrap_or(0),
        BinOp::Shl => {
            if b < 0 || b >= i128::from(bits) {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "左移位数越界：{b} >= {bits}"
                ))));
            }
            wrap_int(a << (b as u32), ty).unwrap_or(0)
        }
        BinOp::Shr => {
            if b < 0 || b >= i128::from(bits) {
                return Err(Flow::Exit(SimExit::Trap(format!(
                    "右移位数越界：{b} >= {bits}"
                ))));
            }
            if ty.is_unsigned() {
                let u = match ty {
                    Ty::U8 => u64::from(a as u8),
                    Ty::U16 => u64::from(a as u16),
                    Ty::U32 | Ty::Duration => u64::from(a as u32),
                    Ty::U64 => a as u64,
                    _ => a as u64,
                };
                i128::from(u >> (b as u32))
            } else {
                a >> (b as u32)
            }
        }
        _ => unreachable!(),
    };
    Ok(Value::Int(res, ty))
}

fn format_value(v: &Value) -> String {
    match v {
        Value::Int(x, _) => x.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Float(f) => f.to_string(),
        Value::Str(b) => String::from_utf8_lossy(b).into_owned(),
        Value::Void => "()".to_string(),
        other => format!("{other:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zl_mir::{Fn as MirFn, StateField, Task};

    fn compile_to_mir(src: &str) -> Program {
        let id = zl_text::FileId(0);
        let parsed = zl_syntax::parse(id, src);
        assert!(
            parsed.errors.is_empty(),
            "syntax errors: {:?}",
            parsed.errors
        );
        let hir = zl_hir::analyze(id, src, &parsed.cst);
        assert!(
            !hir.diagnostics.iter().any(|d| d.is_error()),
            "hir errors: {:?}",
            hir.diagnostics
        );
        let lowered = zl_mir::lower(src, &parsed.cst, &hir);
        assert!(
            lowered.diagnostics.is_empty(),
            "mir errors: {:?}",
            lowered.diagnostics
        );
        lowered.program
    }

    #[test]
    fn executes_u64_i64_arithmetic_loops_and_calls() {
        let src = "\
state S = {
  acc: u64 = 0u64
  sum: u64 = 0u64
  neg: i64 = 0i64
}

fn add_pair(a: u64, b: u64) -> u64 {
  a + b
}

fn main() {
  for i in 1u32..6u32 {
    state.acc = add_pair(state.acc, (i as u64) * 10000000000u64)
  }
  state.sum = state.acc / 5u64
  state.neg = -42i64 * 3i64
}
";
        let prog = compile_to_mir(src);
        let out = run_mir(&prog);
        assert_eq!(out.exit, SimExit::Ok);
        assert_eq!(
            out.state.get("sum"),
            Some(&Value::Int(30_000_000_000, Ty::U64))
        );
        assert_eq!(out.state.get("neg"), Some(&Value::Int(-126, Ty::I64)));
        assert!(out.steps > 0);
        assert!(out.max_stack_depth >= 2);
    }

    #[test]
    fn narrowing_cast_traps_on_overflow_and_succeeds_in_range() {
        let ok_src = "\
state S = { out: u8 = 0u8 }
fn narrow(x: u16) -> u8 { x as u8 }
fn main() { state.out = narrow(255u16) }
";
        let ok = run_mir(&compile_to_mir(ok_src));
        assert_eq!(ok.exit, SimExit::Ok);
        assert_eq!(ok.state.get("out"), Some(&Value::Int(255, Ty::U8)));

        let bad_src = "\
state S = { out: u8 = 0u8 }
fn narrow(x: u16) -> u8 { x as u8 }
fn main() { state.out = narrow(256u16) }
";
        let bad = run_mir(&compile_to_mir(bad_src));
        match bad.exit {
            SimExit::Trap(msg) => assert!(msg.contains("E4001"), "expected E4001 trap, got {msg}"),
            other => panic!("expected E4001 trap, got {other:?}"),
        }
    }

    #[test]
    fn array_indexing_works_and_traps_out_of_bounds() {
        let ok_src = "\
state S = {
  buf: u8[4] = [10u8, 20u8, 30u8, 40u8]
  res: u8 = 0u8
}
fn main() {
  state.buf[2] = 99u8
  state.res = state.buf[1] + state.buf[2]
}
";
        let ok = run_mir(&compile_to_mir(ok_src));
        assert_eq!(ok.exit, SimExit::Ok);
        assert_eq!(ok.state.get("res"), Some(&Value::Int(119, Ty::U8)));

        let oob_src = "\
state S = {
  buf: u8[2] = [1u8, 2u8]
  res: u8 = 0u8
}
fn get(i: u32) -> u8 { state.buf[i] }
fn main() { state.res = get(5u32) }
";
        let oob = run_mir(&compile_to_mir(oob_src));
        assert!(matches!(oob.exit, SimExit::Trap(ref m) if m.contains("越界")));
    }

    #[test]
    fn virtual_time_advances_every_and_after_deterministically() {
        let prog = Program {
            state: vec![
                StateField {
                    name: "ticks".to_string(),
                    ty: Ty::U32,
                    init: Init::Scalar(Const::Int(0)),
                },
                StateField {
                    name: "once".to_string(),
                    ty: Ty::U32,
                    init: Init::Scalar(Const::Int(0)),
                },
            ],
            tasks: vec![
                Task {
                    name: "tick_10ms".to_string(),
                    period_ms: 10,
                    oneshot: false,
                    body: vec![Stmt::Assign {
                        target: Target::StateField("ticks".to_string()),
                        value: Expr::Bin(
                            BinOp::Add,
                            Box::new(Expr::StateField("ticks".to_string(), Ty::U32)),
                            Box::new(Expr::Const(Const::Int(1), Ty::U32)),
                            Ty::U32,
                        ),
                    }],
                },
                Task {
                    name: "after_25ms".to_string(),
                    period_ms: 25,
                    oneshot: true,
                    body: vec![Stmt::Assign {
                        target: Target::StateField("once".to_string()),
                        value: Expr::Const(Const::Int(7), Ty::U32),
                    }],
                },
            ],
            ..Program::default()
        };

        let out = step_virtual_time(&prog, 50, SimOptions::default());
        assert_eq!(out.exit, SimExit::Ok);
        assert_eq!(out.virtual_time_ms, 50);
        assert_eq!(out.state.get("ticks"), Some(&Value::Int(5, Ty::U32)));
        assert_eq!(out.state.get("once"), Some(&Value::Int(7, Ty::U32)));
    }

    #[test]
    fn unsupported_periph_returns_unsupported_not_silent_zero() {
        let prog = Program {
            fns: vec![MirFn {
                name: "main".to_string(),
                prefix: String::new(),
                params: Vec::new(),
                ret: Ty::Void,
                body: vec![Stmt::Expr(Expr::Periph {
                    handle: "led".to_string(),
                    kind: Some("Gpio.Output".to_string()),
                    fake: None,
                    method: "high".to_string(),
                    args: Vec::new(),
                    ret: Ty::Void,
                })],
            }],
            ..Program::default()
        };
        let out = run_mir(&prog);
        match out.exit {
            SimExit::Unsupported(reason) => {
                assert!(reason.contains("led.high"), "unexpected reason: {reason}");
            }
            other => panic!("must return Unsupported, got {other:?}"),
        }
    }
}
