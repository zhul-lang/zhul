package dev.zhul.zl

import com.intellij.psi.tree.IElementType

/**
 * 编辑器需要的少量 token 类型（只用于括号匹配）。
 *
 * 完整词法在 `zl-lsp` 里；这里不重复定义关键字/运算符集合，
 * 否则改语言时又多一处要同步的地方。
 */
object ZlTokens {
    val LBRACE = IElementType("ZL_LBRACE")
    val RBRACE = IElementType("ZL_RBRACE")
    val LBRACKET = IElementType("ZL_LBRACKET")
    val RBRACKET = IElementType("ZL_RBRACKET")
    val LPAREN = IElementType("ZL_LPAREN")
    val RPAREN = IElementType("ZL_RPAREN")
}
