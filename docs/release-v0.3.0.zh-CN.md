# KaTie 0.3.0 — 极客新形象与 Release 自动更新

> 一咔即贴。原生、轻量、免安装的 Windows 截图、贴图与标注工具。

[English](release-v0.3.0.md)

## 本版亮点

- **全新浅色极客 Logo**：浅色网格底、深墨描边与蓝/青/柠檬绿/品红/紫撞色，几何 K + 贴图圆点；同步替换应用图标（`res/katie.ico`）、README 与图标资源。
- **基于 Release 的自动更新**：
  - 优先访问 GitHub Release（`hackerjackL/katie`），获取最新稳定标签。
  - GitHub 不可达或返回异常时，自动回退到 AtomGit Release（`lhwLHWjackL/katie`），适配国内网络环境。
  - 通过 Release API 按标签与平台精确匹配资产，校验 SHA-256 与文件大小后再安装。
  - 便携版更新：下载 `katie.exe` 到当前目录临时文件，原子替换旧程序并自动重启，清理 `.old` 残留。
  - 安装版更新：沿用原安装器静默更新流程。
  - 所有便携版本默认开启自动检查，可通过首选项或 `katie.ini` 的 `auto_update=0` 关闭。
  - 修复便携版开启更新后配置键可用性判断错误（误暴露 OCR/录屏相关配置键）。
- 版本号统一显示为三段式（`0.3.0`），与 Release 标签保持一致。

## 下载

- `katie-portable.zip`：解压即用，包含 `katie.exe`、`README.md`、`config.example.ini`
- `katie.exe`：单文件免安装主程序

## 升级方式

- 自动：运行旧版后在首选项检查更新，或执行 `katie.exe update --install`。
- 手动：下载新版 `katie.exe` 覆盖旧文件即可，配置 `katie.ini` 保持不变。

## 验证

- 68 个 Zig 单元测试全部通过（含 AtomGit 标签前缀、latest-release JSON 解析、资产校验等新增用例）
- GitHub 优先更新检查与安装流程通过
- `KATIE_UPDATE_FORCE_ATOMGIT=1` 回退 AtomGit 更新检查与安装流程通过
- 便携版替换后版本号正确升级到 `0.3.0`

## 许可与致谢

KaTie 继承 sniplite 的 MIT License。上游版权与修改说明见仓库内 `NOTICE.md`。
