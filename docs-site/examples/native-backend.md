<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 自研后端示例（zl-arm）

这个示例用 **`--backend zl`** 构建：`zl` 自己把语言降级成 Thumb-2 机器码，并自己写出 ELF —— **既不生成 C，也不调用 C 编译器，也不调用链接器**。


```console
$ cargo build -p zl        # 或已安装的 zl
$ zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
后端：zl（自研 ARMv7-M 后端，不经 C 编译器/链接器）
已生成 target/zl-build/thumbv7m-debug-native-backend-main/app.elf
已生成 target/zl-build/thumbv7m-debug-native-backend-main/app.bin
```


## 源码


```zl
// 自研后端示例：**整数计算 + 控制流**（原生后端当前覆盖的构造）。
//
//   zl build --target thumbv7m-none-eabi --backend zl examples/native-backend/main.zl
//
// 与 clang 后端相比：不生成 C、不调用 C 编译器、也不调用链接器——
// 由 zl 自己编码 Thumb-2 指令、自己写出 ELF。
// （进程内还有个极简 Thumb 解释器，用于在开发机上验证这些指令真的算对了。）
fn sum3(a: u16, b: u16, c: u16) -> u16 {
  a + b + c
}

fn scaled(v: u16) -> u16 {
  let k: u16 = 3
  v * k
}

// 条件分支：两个分支都要能走对
fn bigger(a: u16, b: u16) -> u16 {
  if a > b {
    a
  } else {
    b
  }
}

// 循环：1+2+…+n
fn sum_to(n: u16) -> u16 {
  let i: u16 = 1
  let acc: u16 = 0
  while i <= n {
    acc = acc + i
    i = i + 1u16
  }
  acc
}

// 函数间调用（含嵌套调用）
fn twice(v: u16) -> u16 {
  v * 2u16
}

fn quad(v: u16) -> u16 {
  twice(twice(v))
}

fn mix(n: u16) -> u16 {
  sum3(sum_to(n), bigger(n, 3u16), quad(2u16))
}

// 状态单例：一个程序只能有一个 `state`，所有字段都放进去
// （数组写入 + 变量下标读取，含运行期越界检查；越界跳陷阱而不是静默访问）
type Point = { x: i16, y: i16 }
type Phase = Red | Green | Blue

state S = {
  slots: u16[4] = 0
  p: Point = Point(x = 3i16, y = 4i16)
  phase: Phase = Green
}

fn fill(a: u16, b: u16) -> u16 {
  state.slots[0] = 1u16
  state.slots[1] = 2u16
  state.slots[2] = 3u16
  state.slots[3] = 4u16
  let s: u16 = state.slots[0] + state.slots[1]
  s + state.slots[2] + state.slots[3] + a + b
}

fn at(i: u16) -> u16 {
  state.slots[i]
}

// 记录：字段读写（布局与 C 结构体一致：声明序、自然对齐）

fn shift_x(dx: i16) -> i16 {
  state.p.x = state.p.x + dx
  state.p.x + state.p.y
}

// 联合 + match：判别值分派（穷尽 match 由 HIR 保证）

fn phase_code() -> u16 {
  match state.phase {
    Red => 1u16
    Green => 2u16
    Blue => 3u16
  }
}

fn to_blue() -> u16 {
  state.phase = Blue
  phase_code()
}
```


## 当前覆盖范围

整数算术与位运算、局部变量、`if`/`else`、`while`、`loop`、比较、函数调用（含嵌套）、状态字段、数组下标（含运行期越界检查 → 陷阱）、记录字段、联合 + 穷尽 `match`、向量表 + `Reset_Handler`。


**未覆盖**的构造（外设、周期任务、中断、常量、除法/取余、带载荷的联合分支等）会报 `E8002` 并**点名缺什么**，不会静默生成错码。


## 怎么验证它是对的

开发机是 x86，跑不了 ARM 机器码，所以 `zl-arm` 自带一个**极简 Thumb 解释器**（`crates/zl-arm/src/sim.rs`）：把生成的机器码真的执行一遍，再与手算结果对照。指令编码则以 **clang 汇编同一指令得到的字节**为黄金值。


```console
$ cargo test -p zl-arm        # 编码黄金测试 + 解释执行语义测试
```


## 相关

- [代码生成后端](/toolchain/backends)
- [编译器后端与运行时（设计）](/design/06-编译器后端与运行时)
