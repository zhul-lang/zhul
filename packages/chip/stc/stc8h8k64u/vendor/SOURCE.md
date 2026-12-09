# STC8H8K64U 官方资料（入库副本）

| 文件 | SHA-256 | 用途 | 关键位置 |
| --- | --- | --- | --- |
| `STC8H.h` | `36bd885141b6e433d6601bcc0723d215ddde2955ff30a99829ec8dbdba093b75` | **寄存器地址**（SFR / XSFR 定义） | 按 SFR 名查地址 |
| `STC8H-manual-cn.pdf` | `23c2b357ad5ebacda5a114aa33257e99d4efbdd70518b6b056a09c85d2ec9b26` | 存储空间 / ISP 协议 / **指令集** | **指令集：PDF 第 364–367 页**（用户确认）／ DATA 128 B、IDATA 128 B、XDATA 8192 B：p.834 ／ AUXR(8EH).EXTRAM：p.836 ／ ISP 协议：§8.2 p.797-799 |

> 来源：用户 2026-10-20 提供（`STC8H.h`、`STC8H-cn.pdf`；指令集页码 364–367 由用户指定）。
> 注意：Keil 写法 `sfr P0 = 0x80;` **不能直接喂外部编译器**（静默编成赋值）；我们走**自己生成机器码**，不经过 C 方言。
