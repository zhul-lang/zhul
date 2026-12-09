# `dist/` 发行产物说明

本目录存放由 [`tools/release-package.py`](../tools/release-package.py) 生成的发布归档文件（`zl-<版本>-<平台>.tar.gz`）。

- **请勿手工解包后提交到仓库**：解包目录（`zl-<版本>-<平台>/` 与 `*-verify/`）会在后续修改中与 `SHA256SUMS` 漂移，造成校验失败。
- 本地打包与从零解包验证：
  ```bash
  python3 tools/release-package.py
  ```
- 版本一致性校验（`CHANGELOG.md` == `Cargo.toml` == 发行包文件名版本）：
  ```bash
  python3 tools/check-release.py
  ```
- 跨平台正式发行（`darwin-arm64` / `linux-x86_64` / `windows-x86_64`）由 `.github/workflows/release.yml` 在各平台 runner 上触发 `v*` tag 构建。
