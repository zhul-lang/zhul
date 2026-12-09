package dev.zhul.zl

import com.intellij.openapi.fileTypes.LanguageFileType
import javax.swing.Icon

/** `.zl` 文件类型：扩展名、图标与语言绑定。 */
object ZlFileType : LanguageFileType(ZlLanguage) {
    override fun getName(): String = "Zhul"

    override fun getDescription(): String = "zhul（Zhul）源码"

    override fun getDefaultExtension(): String = "zl"

    /** 图标由 `plugin.xml` 的 `fileType` 声明；这里返回 null 表示用默认。 */
    override fun getIcon(): Icon? = null
}
