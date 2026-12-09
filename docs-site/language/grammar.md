<!-- 本页由 tools/gen-docs-site.py 生成，请勿手改：改 spec/ 或源码后重新生成 -->

# 文法（EBNF）

下面是完整文法，与 `spec/grammar.ebnf` 同源。写法约定：`=` 定义、`|` 选择、`{ }` 重复、`[ ]` 可选、`"…"` 终结符。


## 说明

- **空白与注释**在词法阶段丢弃；换行**不是**语句分隔符，语句以换行或 `;` 结束均可。
- **记录构造**只有 `Type(field = value)` 一种写法，没有记录字面量（`{ }` 已被块表达式占用）。
- **联合变体**：无载荷写 `Red`，带载荷写 `Lux(v)`；`match` 必须穷尽。
- **时间字面量**：数字紧跟单位（`100ms`、`1s`、`250us`），类型是 `Duration`。


## 完整文法

```ebnf
(* ============================================================================
   zhul（Zhul）文法 —— 规范性文本
   版本 0.3 ｜ 记号：ISO/IEC 14977 风格
     = 定义   , 连接   | 选择   { } 重复   [ ] 可选   ( ) 分组   (* *) 注释
   本文件是语法的唯一权威；与 docs/ 冲突时以本文件为准。
   语义规则见 spec/language-semantics.md；诊断码见 spec/diagnostics.json。
   ============================================================================ *)

(* ── 1. 词法 ───────────────────────────────────────────────────────────── *)

program        = { import_decl | item } ;

identifier     = letter , { letter | digit | "_" } ;
letter         = "A".."Z" | "a".."z" | "_" ;
digit          = "0".."9" ;

(* 保留字：不可用作标识符（共 29 个） *)
reserved       = "type" | "state" | "const" | "let" | "fn" | "periph" | "pin"
               | "import" | "on" | "if" | "else" | "match" | "every" | "after"
               | "interrupt" | "priority" | "critical" | "assert" | "panic"
               | "pub" | "true" | "false" | "loop" | "while"
               | "and" | "or" | "not" | "xor" | "test" ;

(* 运算符关键字（1 个） *)
op_keyword     = "as" ;

(* 上下文关键字：仅在固定位置有意义，别处可作标识符（共 9 个） *)
ctx_keyword    = "in" | "inout"          (* 参数修饰；`in` 也用于 for 区间 *)
               | "break" | "continue"     (* 循环控制语句，别处可作标识符 *)
               | "for"                    (* 受限 for 的语句头 *)
               | "hard" | "queue" | "budget"   (* 任务修饰 *)
               | "bind"                   (* 测试块语句 *)
               | "invariant" | "static"   (* 状态不变式 *)
               | "stall" ;                (* 状态超时事件 *)

whitespace     = { " " | tab | newline | comment } ;
comment        = line_comment | block_comment ;
line_comment   = "//" , { any - newline } , newline ;
block_comment  = "/*" , { block_comment | any - "*/" } , "*/" ;   (* 可嵌套 *)

(* 语句分隔：newline 结束一条语句；";" 可用于同一行写多条。
   括号 ( [ { 内的换行不结束语句（续行自由）。
   行尾停在双目运算符或 "," 上时，语句继续。 *)

(* ── 2. 字面量 ─────────────────────────────────────────────────────────── *)

literal        = int_lit | float_lit | duration_lit | string_lit | "true" | "false" ;
int_lit        = ( dec_int | hex_int | bin_int ) , [ type_suffix ] ;
dec_int        = digit , { digit | ( "_" , digit ) } ;
hex_int        = "0x" , hex_digit , { hex_digit | ( "_" , hex_digit ) } ;
bin_int        = "0b" , bin_digit , { bin_digit | ( "_" , bin_digit ) } ;
type_suffix    = "u8" | "u16" | "u32" | "u64" | "i8" | "i16" | "i32" | "i64" ;
float_lit      = dec_int , "." , digit , { digit | ( "_" , digit ) } , [ exp ] , [ "f32" ] ;
exp            = ( "e" | "E" ) , [ "+" | "-" ] , digit , { digit } ;
duration_lit   = ( dec_int | hex_int ) , time_unit ;      (* 数字与单位间不得有空格 *)
time_unit      = "ns" | "us" | "ms" | "s" ;
string_lit     = '"' , { string_char | escape } , '"' ;
escape         = "\\" , ( "n" | "r" | "t" | "\\" | '"' | "0"
                        | ( "x" , hex_digit , hex_digit )
                        | ( "u" , "{" , hex_digit , { hex_digit } , "}" ) ) ;

(* ── 3. 导入与项 ───────────────────────────────────────────────────────── *)

import_decl    = "import" , string_lit , [ "as" , identifier ] ;

item           = [ "pub" ] , ( type_decl | const_decl | state_decl | fn_decl
                             | periph_decl | pin_decl )
               | task_decl | interrupt_decl | event_decl | test_decl ;

(* ── 4. 类型 ───────────────────────────────────────────────────────────── *)

type_decl      = "type" , identifier , "=" , type_expr ;
type_expr      = union_type | record_type | primary_type ;
union_type     = variant , "|" , variant , { "|" , variant } ;
variant        = identifier , [ "(" , primary_type , ")" ] ;
record_type    = "{" , { field_decl } , "}" ;
field_decl     = identifier , ":" , primary_type , [ "=" , expr ] ;
primary_type   = identifier , [ type_args ] , { "[" , expr , "]" } ;
type_args      = "(" , [ arg_list ] , ")" ;

(* 歧义消解：`type A = B` 中 B 是裸标识符且无 `|` 无载荷 → 类型别名（引用 B）；
   有 `|` 或有载荷 → 联合类型（变体）。见 spec/syntax.md §7.1。 *)

(* ── 5. 声明 ───────────────────────────────────────────────────────────── *)

const_decl     = "const" , identifier , [ ":" , type_expr ] , "=" , expr ;
state_decl     = "state" , identifier , "=" , record_type , [ invariant_clause ] ;
invariant_clause = "invariant" , expr , [ "static" ] ;
fn_decl        = "fn" , identifier , "(" , [ param_list ] , ")"
                 , [ "->" , type_expr ] , block ;
param_list     = param , { "," , param } , [ "," ] ;
param          = [ "in" | "inout" ] , identifier , ":" , type_expr ;

periph_decl    = "periph" , identifier , ":" , kind
                 , [ "(" , [ arg_list ] , ")" ] , [ "on" , ref ] , [ periph_body ] ;
pin_decl       = "pin" , identifier , "=" , kind ;
kind           = identifier , { "." , identifier } ;
periph_body    = "{" , { channel_decl | setting } , "}" ;
channel_decl   = identifier , ":" , kind , "(" , [ arg_list ] , ")" ;   (* rx: Ring(512) *)
setting        = ref , "=" , expr ;        (* rx_overflow = "drop_oldest" / cr2 = cr2 or (1 << 0) *)

(* ── 6. 任务、中断与事件 ───────────────────────────────────────────────── *)

task_decl      = "every" , duration_lit , { task_mod } , block
               | "after" , duration_lit , block ;
task_mod       = "hard"
               | "queue" , "(" , expr , ")"
               | "budget" , duration_lit ;
interrupt_decl = "interrupt" , identifier , "priority" , expr , block ;
event_decl     = "on" , event_target , block ;
event_target   = ref                                (* on console.rx_line / on bus.frame *)
               | "stall" , "(" , expr , "," , duration_lit , ")" ;
test_decl      = "test" , string_lit , block ;

(* ── 7. 语句与块 ───────────────────────────────────────────────────────── *)

block          = "{" , { stmt } , "}" ;
stmt           = let_stmt | bind_stmt | assign_stmt | assert_stmt | panic_stmt
               | critical_stmt | while_stmt | for_stmt | loop_stmt
               | break_stmt | continue_stmt | expr_stmt ;
break_stmt     = "break" ;                     (* 跳出最近一层循环；上下文关键字 *)
continue_stmt  = "continue" ;                  (* 跳到下一次迭代；上下文关键字 *)
let_stmt       = "let" , identifier , [ ":" , type_expr ] , "=" , expr ;
bind_stmt      = "bind" , identifier , "=" , expr ;              (* 仅 test 块内 *)
assign_stmt    = ref , "=" , expr ;
assert_stmt    = "assert" , expr ;
panic_stmt     = "panic" , string_lit ;
critical_stmt  = "critical" , block ;
while_stmt     = "while" , expr , block ;
for_stmt       = "for" , identifier , "in" , expr , ".." , expr , block ;
                                               (* 受限 for：整数**半开**区间 [起点, 终点) *)
                                               (* for/in 是上下文关键字，别处可作标识符 *)
loop_stmt      = "loop" , block ;
expr_stmt      = expr ;

(* 块的值 = 块内最后一条表达式语句的值；无表达式则为 () 。 *)

(* ── 8. 表达式（优先级由文法层级体现） ─────────────────────────────────── *)

expr           = or_expr ;
or_expr        = xor_expr , { "or" , xor_expr } ;
xor_expr       = and_expr , { "xor" , and_expr } ;
and_expr       = not_expr , { "and" , not_expr } ;
not_expr       = [ "not" ] , cmp_expr ;
cmp_expr       = shift_expr , [ cmp_op , shift_expr ] ;          (* 非结合：a < b < c 非法 *)
cmp_op         = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
shift_expr     = add_expr , { shift_op , add_expr } ;
shift_op       = "<<" | ">>" ;
add_expr       = mul_expr , { add_op , mul_expr } ;
add_op         = "+" | "++" | "-" | "+%" | "-%" | "+|" | "-|" | "+?" | "-?" ;
                 (* "++"：编译期字符串拼接（两个操作数都必须是编译期常量 str） *)
mul_expr       = unary_expr , { mul_op , unary_expr } ;
mul_op         = "*" | "/" | "%" | "*%" | "*|" | "*?" ;
unary_expr     = [ "-" | "~" ] , postfix_expr ;   (* "~" = 按位取反（仅整数） *)
postfix_expr   = primary_expr , { "." , identifier
                                | "[" , expr , "]"
                                | "(" , [ arg_list ] , ")"
                                | "as" , type_expr } ;
primary_expr   = literal
               | ref                                (* 记录值也用 ref ：ClockConfig(x = 1) *)
               | "state" , { "." , identifier }      (* 内建单例 *)
               | "(" , expr , ")"
               | if_expr
               | match_expr
               | block
               | array_lit ;
ref            = identifier , { "." , identifier } ;
array_lit      = "[" , [ arg_list ] , "]" ;
arg_list       = arg , { "," , arg } , [ "," ] ;
arg            = [ "in" | "inout" ] , [ identifier , "=" ] , expr ;   (* 实参可带引用标记 *)

if_expr        = "if" , expr , block , [ "else" , ( block | if_expr ) ] ;
match_expr     = "match" , expr , "{" , { match_arm } , "}" ;
match_arm      = pattern , "=>" , expr , [ "," ] ;
pattern        = identifier , [ "(" , binding , { "," , binding } , ")" ]
               | literal ;                    (* 也叫绑定模式：n => n *)
binding        = identifier ;
```


## 相关

- [语法规范原文](/reference/syntax)
- [关键字速查](/language/keywords)
