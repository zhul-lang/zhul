<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 关键字速查

zhul的保留字与运算符关键字共 **30** 个（下表与 `crates/zl-syntax/src/kinds.rs` 的关键字表**逐项对应**，由生成脚本校验，不会出现「文档里有、语言里没有」或反之）。

上下文关键字（如 `Gpio`、`Output`、`Red` 这类类型名与变体名）不是保留字，它们是普通标识符。


## 类型

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `type` | 声明类型：记录、联合（枚举）、别名、定长数组 | `type Point = { x: i16, y: i16 }` |
| `as` | 显式类型转换（不做隐式提升） | `let v: u32 = w as u32` |

## 状态

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `state` | 声明**状态单例**；字段在裸机上是静态分配的 RAM | `state S = { lux: u16 = 0 }` |

## 常量

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `const` | 编译期常量（可跨模块 `pub` 引用） | `const LEVEL: u16 = 512` |

## 变量

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `let` | 局部不可变绑定 | `let k: u16 = 3` |

## 函数

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `fn` | 函数定义（记录按值传参/返回） | `fn add(a: u16, b: u16) -> u16 { a + b }` |

## 外设

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `periph` | 声明外设句柄并绑定到具体引脚（板级包提供引脚） | `periph led: Gpio.Output on board.led1` |
| `pin` | 导出**原始引脚**（不经外设类型），给需要自己配置的场景 | `pub pin pa5` |
| `on` | 把外设绑定到引脚 / 在绑定时指定附加项 | `periph btn: Gpio.Input on board.btn1` |

## 模块

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `import` | 导入包或模块（四种写法，见「函数与模块」） | `import "zhul/bluepill" as board` |

## 控制流

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `if` | 条件表达式（**有值**，可直接赋给变量） | `let x: u16 = if a > b { a } else { b }` |
| `else` | `if` 的否则分支 | `if c { 1 } else { 0 }` |
| `match` | 对联合做**穷尽**匹配（漏分支报 E3007） | `match state.phase { Red => 1  Green => 2 }` |
| `loop` | 无条件循环（永不退出，放在不返回的函数/任务末尾） | `loop { ... }` |
| `while` | 条件循环 | `while i <= n { i = i + 1u16 }` |

## 并发

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `every` | 周期任务：每 N 时间单位调度一次 | `every 100ms { led.set(true) }` |
| `after` | 一次性延时任务 | `after 1s { state.ready = true }` |
| `interrupt` | 中断服务程序（含优先级） | `interrupt priority 2 { ... }` |
| `priority` | 中断优先级（数值语义由芯片包/运行时映射） | `interrupt priority 1 { ... }` |
| `critical` | 临界区：关中断执行，退出后恢复 | `critical { state.count = state.count + 1 }` |

## 诊断

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `assert` | 断言（调试档生效；失败走 `zl_panic`） | `assert state.len <= 16` |
| `panic` | 显式进入故障处理（打印消息 → 停机） | `panic "unreachable"` |

## 可见性

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `pub` | 导出给其它模块/包使用（未导出报 E2003） | `pub fn read() -> u16 { ... }` |

## 字面量

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `true` | 布尔真 | `let ok: bool = true` |
| `false` | 布尔假 | `let bad: bool = false` |

## 运算符

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `and` | 逻辑与（`bool`）/ 逐位与（整数） | `if a > 0 and b > 0 { ... }` |
| `or` | 逻辑或 / 逐位或 | `if a > 0 or b > 0 { ... }` |
| `not` | 逻辑非 | `if not ready { ... }` |
| `xor` | 逻辑异或 / 逐位异或 | `let p: u16 = a xor b` |

## 测试

| 关键字 | 说明 | 典型写法 |
| --- | --- | --- |
| `test` | 测试块（宿主档 / 仿真下运行） | `test { ... }` |

## 相关

- [运算符速查](/language/operators)
- [文法（EBNF）](/language/grammar)
- [词法与关键字](/language/lexical)
