package dev.zhul.zl

import com.intellij.lang.BracePair
import com.intellij.lang.PairedBraceMatcher
import com.intellij.psi.PsiFile
import com.intellij.psi.tree.IElementType

/**
 * 括号匹配：`{}`、`[]`、`()`。
 *
 * 语言没有独立的词法层（词法/语法由 `zl lsp` 负责），这里用文本层的能力就够了：
 * 编辑器只想知道配对位置，不需要真的建 AST。
 */
class ZlBraceMatcher : PairedBraceMatcher {
    private val pairs = arrayOf(
        BracePair(ZlTokens.LBRACE, ZlTokens.RBRACE, true),
        BracePair(ZlTokens.LBRACKET, ZlTokens.RBRACKET, false),
        BracePair(ZlTokens.LPAREN, ZlTokens.RPAREN, false),
    )

    override fun getPairs(): Array<BracePair> = pairs

    override fun isPairedBracesAllowedBeforeType(
        lbraceType: IElementType,
        contextType: IElementType?,
    ): Boolean = true

    override fun getCodeConstructStart(file: PsiFile?, openingBraceOffset: Int): Int = openingBraceOffset
}
