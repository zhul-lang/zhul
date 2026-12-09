# 金标准基线（持久化，2026-11-01 起入库）

`/tmp` 会被系统清理——2026-11-01 这轮就把两个金标准的外部依赖清掉了
（`/tmp/hello-before-h9.bin` 基线、`/tmp/esp_venv` 的 esptool）。为了让判据可长期复跑，
把基线**入库**：

## ① `gd32vf103-hello.app.bin`（C 路径零行为变化）

- 文件：`tools/golden/gd32vf103-hello.app.bin`（**3600 B**）
- **sha256 = `07d6dffaae8c044d350449622e7092a6dba4086ac0c18ca651f2e9fe2a19bf4c`**
- 来源：2026-11-01 由 `zl build --release --target zhul/rv32imac --cc /opt/homebrew/opt/llvm/bin/clang examples/gd32vf103-hello/main.zl`
  产出；此前每一个批次都用 `cmp` 和 **H9 改动前的基线**（`/tmp/hello-before-h9.bin`）比过**逐字节相同**
  （最近一次 2026-11-01 批次·六/七仍 ✅）。`/tmp` 清理后原始基线丢失，本文件就是同一份字节
  （2026-11-01 的构建在改动前/后都通过过比对），**从此作为持久基线**。
- 复跑：

  ```sh
  ./target/debug/zl build --release --rebuild --target zhul/rv32imac \
      --cc /opt/homebrew/opt/llvm/bin/clang examples/gd32vf103-hello/main.zl
  cmp tools/golden/gd32vf103-hello.app.bin \
      target/zl-build/rv32imac-release-gd32vf103-hello-main/app.bin
  ```

  逐字节相同 ⇒ C 后端路径（ARM/RISC-V 目标）**零行为变化**。

## ② esptool 对拍（`tools/xtensa-elf2image-compare.py`）

esptool **不要装在 `/tmp`**（会被清理）。可复用本机任一 Python：

```sh
python3 -m pip install --target .esp_pkgs --no-deps esptool==4.7.0
python3 -m pip install --target .esp_pkgs intelhex ecdsa reedsolo pyserial
PYTHONPATH=$PWD/.esp_pkgs python3 tools/xtensa-elf2image-compare.py \
    --flat  target/zl-build/xtensa-release-blink-s3-main/app.bin \
    --origin 0x42000000 \
    --ours  target/zl-build/xtensa-release-blink-s3-main/app.espimage.bin \
    --esptool-python python3
```

需要网络（首次装包）；`esptool 4.7.0` 的 `elf2image` 与 `zl-esp-image` 必须**逐字节相同**
（2026-11-01 复跑：65856 B ✅）。
