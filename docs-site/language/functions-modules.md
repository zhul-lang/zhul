---
title: 函数与模块
description: 函数定义、按值传参、pub 可见性与 import 的四种写法
---

# 函数与模块

<!-- capabilities:page-status -->

::: info 本页能力状态（由脚本实测生成）
下面这些能力都出现在本页。状态来自 [能力矩阵](/reference/capabilities)，每一行都有对应的编译/构建断言，不是手写的。

| 能力 | clang 后端 | zl 后端 | 说明 |
| --- | --- | --- | --- |
| 递归调用被禁止（E7001） | ✅ | ✅ | 裸机没有栈溢出保护，语言层面禁止递归 |
| 模块：依赖包导入 `import "厂商/包"` | ✅ | ✅ | 路径依赖与传递依赖已实现（板卡依赖芯片，应用只写板卡） |
| 模块：包内模块导入 `import "util"` | ✅ | ✅ | 包内模块也能被导入并复用（示例见 examples/multi-file） |
| `pub` 可见性（非 pub 跨包引用报 E2003） | ✅ | ✅ | 未导出的名字在别的包里不可见，错误在编译期给出 |
:::

<!-- capabilities:page-status:end -->


## 函数

```zl
// 无返回值：返回类型可省略
fn toggle_once() {
  state.lit = not state.lit
}

// 有返回值：函数体最后一个表达式的值就是返回值（**没有 return 语句**）
fn add(a: u16, b: u16) -> u16 {
  a + b
}

// 多参数；形参是局部不可变绑定
fn scale(v: u16, num: u16, den: u16) -> u16 {
  v * num / den
}
```

| 规则 | 说明 |
| --- | --- |
| 返回值 | **函数体最后一个表达式**；没有 `return` 语句 |
| 形参 | 默认按值传递，形参在函数内不可重新赋值 |
| 记录 | 可以按值传参与返回（记录会整体复制） |
| 递归 | **禁止**：静态检测到递归报 `E7001`（裸机没有栈溢出保护） |
| 提前返回 | 不支持；需要分支时把结果写成最后一个表达式（`if`/`match` 都是表达式） |

::: danger 递归是编译错误
zhul没有栈保护（裸机上栈溢出是不可恢复的故障），所以**语言层面禁止递归**。
替代做法：显式栈（数组 + 下标）、迭代、或用状态机重写。
:::

## 作用域与遮蔽

```zl
state S = { level: u16 = 3 }

fn pick(level: u16) -> u16 {
  let base: u16 = 10
  if level > 0 {
    let bonus: u16 = 5      // 只在 if 块里可见
    base + bonus
  } else {
    base
  }
}
```

- 局部变量作用域限于所在块；
- 内层可遮蔽外层同名局部；
- 状态字段用 `state.名字` 访问，永远不会被局部变量遮蔽（必须写 `state.`）。

## `pub` 可见性

```zl
// in: packages/board/zhul/bluepill/src/lib.zl
pub periph led1: Gpio.Output(active_low = true) on chip.pc13
pub pin    pa5 = Gpio.Output

pub const MAX_LEVEL: u16 = 1023

pub fn read_level() -> u16 {
  MAX_LEVEL
}
```

| 规则 | 说明 |
| --- | --- |
| 默认 | 不导出（包内可见） |
| `pub` | 导出给导入它的模块/包 |
| 未 `pub` 却被外部引用 | 报 `E2003`（不是"找不到"，而是"存在但没导出"） |
| `state` | **只能在根模块声明**（一个程序一个状态单例）；在别处写报 `E2004` |

## import 的四种写法

| 写法 | 指向 | 模块身份 | 例子 |
| --- | --- | --- | --- |
| `import "厂商/包名" as 别名` | 依赖包的入口 `<pkg>/src/lib.zl` | 包名 | `import "zhul/bluepill" as board` |
| `import "util" as 别名` | 同包内的 `<包根>/src/util.zl` | `util.zl` | `import "util" as u` |
| `import "./driver/scale.zl" as 别名` | 相对当前文件的路径（后缀可省） | 包根相对路径 | `import "./driver/scale.zl" as s` |
| `import "../util.zl" as 别名` | 相对上一级目录 | 同上 | `import "../util.zl" as u` |

```zl
// src/main.zl —— 混合使用四种写法
import "zhul/bluepill" as board          // 依赖包
import "util" as util                       // 同包模块
import "./driver/scale.zl" as scale         // 子目录
import "../shared/limits.zl" as limits      // 上一级

periph led: Gpio.Output(active_low = true) on board.led1

every 100ms {
  led.set(util.dark(state.lux))
  state.lux = scale.apply(state.lux, limits.MAX)
}
```

### 模块身份是**规范化**的

同一个文件无论怎么被引用，都算**同一个模块**：

```
"util"  ≡  "./util.zl"  ≡  "../src/util.zl"
```

因此不会出现"同一个文件被加载两次、里面有两个不同实例"的问题。
路径里 `.`、`/` 会被规范化后比较；后缀 `.zl` 可省略。

### 导入可选：模块化文件

- **包**（`"厂商/包名"`）适合发布与复用；
- **相对路径**适合把一个程序拆成几个文件（不需要建包、不需要改 `zl.toml`）。

两种可以混用：把稳定接口放包，把工程内部分解用相对路径。

## 跨模块引用什么

| 被引用的东西 | 写法 | 可见性要求 |
| --- | --- | --- |
| 常量 | `别名.常量名` | `pub const` |
| 函数 | `别名.函数名(...)` | `pub fn` |
| 类型（记录/联合/别名） | `别名.类型名` | `pub type` |
| 外设句柄 | `别名.句柄名` | `pub periph` |
| 引脚 | `别名.引脚名` | `pub pin` |

引用未导出的项报 `E2003`；完全不存在的名字报 `E2001`。

## 一个多文件工程长什么样

```
my-firmware/
├── zl.toml
└── src/
    ├── main.zl          # 业务：任务与调度
    ├── util.zl          # 判定函数（纯逻辑）
    └── driver/
        └── scale.zl     # 标定：把原始 ADC 值转成物理量
```

```zl
// src/util.zl
pub fn dark(lux: u16) -> bool {
  lux < 100
}
```

```zl
// src/driver/scale.zl
pub fn apply(raw: u16, max: u16) -> u16 {
  raw * 100u16 / max
}
```

```zl
// src/main.zl
import "zhul/bluepill" as board
import "util" as util
import "./driver/scale.zl" as scale

periph led: Gpio.Output(active_low = true) on board.led1
periph sun: AnalogIn on board.ldr1

const MAX: u16 = 4095

state S = { lux: u16 = 0 }

every 100ms {
  state.lux = scale.apply(sun.read(), MAX)
  led.set(util.dark(state.lux))
}
```

::: tip 多文件示例的完整版本
上面的三段代码在仓库里有一个**能直接跑**的完整工程：
[`examples/multi-file`](/guide/examples#multi-file)（宿主档与真机档都已通过构建测试）。
本页为了讲清 `import` 的写法把它们拆开展示，因此不参与"片段必须能单独编译"的校验。
:::

::: info `state` 只能有一个
上例里只有 `main.zl` 声明了 `state`（根模块）。
如果 `util.zl` 也想存数据，正确做法是让**根模块持有状态**，
把值作为参数传进函数——这样状态布局始终在一个地方可读。
:::

## 相关

- [项目结构与 zl.toml](/guide/project)
- [包、依赖与构建](/packages/)
- [语法与类型系统（设计）](/design/03-语法与类型系统)
