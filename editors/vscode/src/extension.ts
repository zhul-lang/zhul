/**
 * zhul VSCode 扩展：语言注册（语法高亮）由 `package.json` 声明，
 * 这里只做一件事——**把 `zl lsp` 拉起来并接成语言客户端**。
 *
 * 设计取舍：
 * - 不在插件里重复实现类型检查（那是 `zl-lsp` 的职责，插件只是客户端）；
 * - 服务器路径三级发现：设置 → 工作区 `target/{release,debug}/zl` → `PATH`；
 * - 找不到服务器时给出**可操作的提示**（怎么构建、怎么配路径），而不是静默失效。
 */

import * as fs from 'node:fs'
import * as path from 'node:path'
import * as vscode from 'vscode'
import {
  LanguageClient,
  LanguageClientOptions,
  ServerOptions,
  TransportKind,
} from 'vscode-languageclient/node'

let client: LanguageClient | undefined
let output: vscode.LogOutputChannel

/** 依次尝试：用户设置 → 工作区构建产物 → PATH。 */
function findServer(): string | undefined {
  const configured = vscode.workspace.getConfiguration('zl').get<string>('serverPath', '')
  if (configured) {
    return configured
  }
  const folders = vscode.workspace.workspaceFolders ?? []
  for (const folder of folders) {
    for (const profile of ['release', 'debug']) {
      const candidate = path.join(folder.uri.fsPath, 'target', profile, 'zl')
      if (fs.existsSync(candidate)) {
        return candidate
      }
    }
  }
  // 交给 PATH 解析（`zl`）
  return undefined
}

function serverCommand(): { command: string; args: string[] } {
  const args = vscode.workspace.getConfiguration('zl').get<string[]>('serverArgs', ['lsp'])
  const found = findServer()
  return { command: found ?? 'zl', args: args.length > 0 ? args : ['lsp'] }
}

async function startClient(): Promise<void> {
  const { command, args } = serverCommand()
  output.info(`启动语言服务器：${command} ${args.join(' ')}`)

  const serverOptions: ServerOptions = {
    run: { command, args, transport: TransportKind.stdio },
    debug: { command, args, transport: TransportKind.stdio },
  }

  const clientOptions: LanguageClientOptions = {
    documentSelector: [{ scheme: 'file', language: 'zl' }],
    synchronize: {
      fileEvents: vscode.workspace.createFileSystemWatcher('**/*.zl'),
    },
    outputChannel: output,
    traceOutputChannel: output,
  }

  client = new LanguageClient('zl', 'zhul语言服务器', serverOptions, clientOptions)
  try {
    await client.start()
    output.info('语言服务器已就绪')
  } catch (err) {
    const message = err instanceof Error ? err.message : String(err)
    output.error(`语言服务器启动失败：${message}`)
    const pick = await vscode.window.showErrorMessage(
      `zhul语言服务器启动失败（${command}）：${message}`,
      '配置路径',
      '查看日志',
    )
    if (pick === '配置路径') {
      await vscode.commands.executeCommand(
        'workbench.action.openSettings',
        'zl.serverPath',
      )
    } else if (pick === '查看日志') {
      output.show()
    }
  }
}

async function stopClient(): Promise<void> {
  if (client) {
    await client.stop()
    client = undefined
  }
}

export async function activate(context: vscode.ExtensionContext): Promise<void> {
  output = vscode.window.createOutputChannel('zhul Zhul', { log: true })
  context.subscriptions.push(output)

  context.subscriptions.push(
    vscode.commands.registerCommand('zl.restartServer', async () => {
      output.info('按要求重启语言服务器')
      await stopClient()
      await startClient()
      void vscode.window.showInformationMessage('zhul语言服务器已重启')
    }),
    vscode.commands.registerCommand('zl.showServerOutput', () => output.show()),
  )

  // 保存时格式化（可选；走语言服务器的 documentFormatting）
  context.subscriptions.push(
    vscode.workspace.onWillSaveTextDocument((event) => {
      if (event.document.languageId !== 'zl') {
        return
      }
      if (!vscode.workspace.getConfiguration('zl').get<boolean>('formatOnSave', false)) {
        return
      }
      event.waitUntil(
        vscode.commands.executeCommand<vscode.TextEdit[]>(
          'vscode.executeFormatDocumentProvider',
          event.document.uri,
          { tabSize: 2, insertSpaces: true },
        ).then((edits) => edits ?? []),
      )
    }),
  )

  await startClient()
}

export async function deactivate(): Promise<void> {
  await stopClient()
}
