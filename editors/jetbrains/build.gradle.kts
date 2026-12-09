// zhul（Zhul）JetBrains 插件构建脚本。
//
// 目标：最少的依赖 + 可复现构建。
// 只做三件事：注册 .zl 语言（文件类型、注释、括号匹配）、打包 TextMate 语法做高亮、
// 提供 LSP 服务器定义片段（配合 LSP4IJ 或 IDE 内置 LSP 客户端接入 `zl lsp`）。
//
// 构建：
//   ./gradlew buildPlugin        # 产出 build/distributions/*.zip
//   ./gradlew runIde             # 起一个带插件的沙箱 IDE
//   ./gradlew verifyPlugin       # 插件兼容性校验（需要联网）
plugins {
    id("java")
    id("org.jetbrains.kotlin.jvm") version "2.0.21"
    id("org.jetbrains.intellij.platform") version "2.1.0"
}

group = providers.gradleProperty("pluginGroup").get()
version = providers.gradleProperty("pluginVersion").get()

repositories {
    mavenCentral()
    intellijPlatform {
        defaultRepositories()
    }
}

dependencies {
    intellijPlatform {
        create(
            providers.gradleProperty("platformType").get(),
            providers.gradleProperty("platformVersion").get(),
        )
        // TextMate 高亮由平台的 textmate 插件提供（可选依赖，见 plugin.xml）
        bundledPlugin("org.jetbrains.plugins.textmate")
    }
}

kotlin {
    jvmToolchain(17)
}

intellijPlatform {
    pluginConfiguration {
        id = "dev.zhul.zl"
        name = providers.gradleProperty("pluginName")
        version = providers.gradleProperty("pluginVersion")
        description = """
            zhul（Zhul）语言支持：.zl 语法高亮、注释与括号匹配，
            并可通过 LSP 接入 <code>zl lsp</code> 获得诊断、补全、跳转与格式化。
        """.trimIndent()
        vendor {
            name = "Zhul"
            url = "https://example.invalid/zhul"
        }
        ideaVersion {
            sinceBuild = providers.gradleProperty("pluginSinceBuild")
            untilBuild = providers.gradleProperty("pluginUntilBuild")
        }
    }
    buildSearchableOptions = false
}

// 语法文件由单一来源同步（tools/sync-editor-grammars.py），这里只做存在性校验，
// 避免"插件里打包了一份过期的语法"。
tasks.register("checkGrammarSynced") {
    val grammar = layout.projectDirectory.file("src/main/resources/textmate/zl.tmLanguage.json")
    val source = layout.projectDirectory.file("../../editors/syntaxes/zl.tmLanguage.json")
    doLast {
        val g = grammar.asFile
        val s = source.asFile
        if (!g.isFile) error("缺少语法文件：${g.path}（运行 python3 tools/sync-editor-grammars.py）")
        if (s.isFile && s.readText() != g.readText()) {
            error("插件里的语法与单一来源不一致：运行 python3 tools/sync-editor-grammars.py")
        }
        println("语法文件与单一来源一致 ✓")
    }
}

tasks.named("buildPlugin") {
    dependsOn("checkGrammarSynced")
}
