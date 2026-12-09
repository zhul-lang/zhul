package dev.zhul.zl

import com.intellij.lang.Commenter

/** 注释风格：`//` 行注释与 `/* … */` 块注释（与语言规范一致）。 */
class ZlCommenter : Commenter {
    override fun getLineCommentPrefix(): String = "//"

    override fun getBlockCommentPrefix(): String = "/*"

    override fun getBlockCommentSuffix(): String = "*/"

    override fun getCommentedBlockCommentPrefix(): String? = null

    override fun getCommentedBlockCommentSuffix(): String? = null
}
