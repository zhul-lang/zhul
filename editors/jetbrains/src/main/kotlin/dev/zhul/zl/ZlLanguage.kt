package dev.zhul.zl

import com.intellij.lang.Language

/**
 * zhul（Zhul）语言实例。
 *
 * 这里刻意只注册"语言身份"：语法分析、类型检查、诊断全部由语言服务器（`zl lsp`）负责，
 * 插件侧不重复实现，避免两套实现给出不一致的答案。
 */
object ZlLanguage : Language("zl") {
    private const val serialVersionUID: Long = 1L

    override fun getDisplayName(): String = "Zhul"

    override fun isCaseSensitive(): Boolean = true
}
