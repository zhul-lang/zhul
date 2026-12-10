# 机器可读接口 schema

JSON Schema（draft 2020-12），与 [`../../docs/08-诊断接口与编辑器.md`](../../docs/08-诊断接口与编辑器.md)§1
和 [`../../docs/13-硬件产出与电气检查.md`](../../docs/13-硬件产出与电气检查.md)§4 一致。

| 文件 | 对应命令 | 稳定字段 |
| --- | --- | --- |
| [`diagnostics.schema.json`](diagnostics.schema.json) | `zl check --json` / `zl build --json` | `code` `severity` `message` `spans` `fixes[].edits` `exitCode` `summary` |
| [`netlist.schema.json`](netlist.schema.json) | `zl hw export --out <dir>` | `target` `components[].ref` `nets[].name` `nets[].pins` |
| [`erc-report.schema.json`](erc-report.schema.json) | `zl hw check --json` | `schemaVersion` `errors` `warnings` `findings[].code` |
| [`report.schema.json`](report.schema.json) | `zl report --json` | `memory` `tasks` `packages` |
| [`probe-report.schema.json`](probe-report.schema.json) | `zl probe … --format json` / `zl flash --format json` | `schemaVersion` `ok` `capability` `probe{}` `target{}` `result` `steps[]` `error{code,message,detail}` |

**兼容策略**：`schemaVersion` 为 `MAJOR.MINOR`；MINOR 只增字段，消费者必须忽略未知字段
（因此所有 schema 都设 `additionalProperties: true`）；MAJOR 表示删除或语义变化。
