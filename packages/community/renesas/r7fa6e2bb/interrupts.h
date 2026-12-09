/* 由 `zl svd` 生成 —— 请勿手工编辑（改中断请改 SVD 后重新生成） */
/* 来源：R7FA6E2BB（96 条中断） */
#ifndef ZL_CHIP_INTERRUPTS_H
#define ZL_CHIP_INTERRUPTS_H

/* 外设中断号（IRQ0 起；向量表下标 = 16 + 中断号） */
#define ZL_IRQ_IEL0 0
#define ZL_IRQ_IEL1 1
#define ZL_IRQ_IEL10 10
#define ZL_IRQ_IEL11 11
#define ZL_IRQ_IEL12 12
#define ZL_IRQ_IEL13 13
#define ZL_IRQ_IEL14 14
#define ZL_IRQ_IEL15 15
#define ZL_IRQ_IEL16 16
#define ZL_IRQ_IEL17 17
#define ZL_IRQ_IEL18 18
#define ZL_IRQ_IEL19 19
#define ZL_IRQ_IEL2 2
#define ZL_IRQ_IEL20 20
#define ZL_IRQ_IEL21 21
#define ZL_IRQ_IEL22 22
#define ZL_IRQ_IEL23 23
#define ZL_IRQ_IEL24 24
#define ZL_IRQ_IEL25 25
#define ZL_IRQ_IEL26 26
#define ZL_IRQ_IEL27 27
#define ZL_IRQ_IEL28 28
#define ZL_IRQ_IEL29 29
#define ZL_IRQ_IEL3 3
#define ZL_IRQ_IEL30 30
#define ZL_IRQ_IEL31 31
#define ZL_IRQ_IEL32 32
#define ZL_IRQ_IEL33 33
#define ZL_IRQ_IEL34 34
#define ZL_IRQ_IEL35 35
#define ZL_IRQ_IEL36 36
#define ZL_IRQ_IEL37 37
#define ZL_IRQ_IEL38 38
#define ZL_IRQ_IEL39 39
#define ZL_IRQ_IEL4 4
#define ZL_IRQ_IEL40 40
#define ZL_IRQ_IEL41 41
#define ZL_IRQ_IEL42 42
#define ZL_IRQ_IEL43 43
#define ZL_IRQ_IEL44 44
#define ZL_IRQ_IEL45 45
#define ZL_IRQ_IEL46 46
#define ZL_IRQ_IEL47 47
#define ZL_IRQ_IEL48 48
#define ZL_IRQ_IEL49 49
#define ZL_IRQ_IEL5 5
#define ZL_IRQ_IEL50 50
#define ZL_IRQ_IEL51 51
#define ZL_IRQ_IEL52 52
#define ZL_IRQ_IEL53 53
#define ZL_IRQ_IEL54 54
#define ZL_IRQ_IEL55 55
#define ZL_IRQ_IEL56 56
#define ZL_IRQ_IEL57 57
#define ZL_IRQ_IEL58 58
#define ZL_IRQ_IEL59 59
#define ZL_IRQ_IEL6 6
#define ZL_IRQ_IEL60 60
#define ZL_IRQ_IEL61 61
#define ZL_IRQ_IEL62 62
#define ZL_IRQ_IEL63 63
#define ZL_IRQ_IEL64 64
#define ZL_IRQ_IEL65 65
#define ZL_IRQ_IEL66 66
#define ZL_IRQ_IEL67 67
#define ZL_IRQ_IEL68 68
#define ZL_IRQ_IEL69 69
#define ZL_IRQ_IEL7 7
#define ZL_IRQ_IEL70 70
#define ZL_IRQ_IEL71 71
#define ZL_IRQ_IEL72 72
#define ZL_IRQ_IEL73 73
#define ZL_IRQ_IEL74 74
#define ZL_IRQ_IEL75 75
#define ZL_IRQ_IEL76 76
#define ZL_IRQ_IEL77 77
#define ZL_IRQ_IEL78 78
#define ZL_IRQ_IEL79 79
#define ZL_IRQ_IEL8 8
#define ZL_IRQ_IEL80 80
#define ZL_IRQ_IEL81 81
#define ZL_IRQ_IEL82 82
#define ZL_IRQ_IEL83 83
#define ZL_IRQ_IEL84 84
#define ZL_IRQ_IEL85 85
#define ZL_IRQ_IEL86 86
#define ZL_IRQ_IEL87 87
#define ZL_IRQ_IEL88 88
#define ZL_IRQ_IEL89 89
#define ZL_IRQ_IEL9 9
#define ZL_IRQ_IEL90 90
#define ZL_IRQ_IEL91 91
#define ZL_IRQ_IEL92 92
#define ZL_IRQ_IEL93 93
#define ZL_IRQ_IEL94 94
#define ZL_IRQ_IEL95 95

/* 最大中断号与向量表规模（16 个内核异常 + 外设中断） */
#define ZL_IRQ_MAX 95
#define ZL_VECTOR_COUNT 112

#endif /* ZL_CHIP_INTERRUPTS_H */
