<div align="center">

<img src="assets/katie-logo-light.svg" width="100%" alt="KaTie 浅色极客风格 Logo">

# 咔贴 KaTie

**一咔即贴。原生、轻量、免安装的 Windows 截图、贴图与标注工具。**

[English](../README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md)

[![最新版本](https://img.shields.io/github/v/release/hackerjackL/katie?style=flat-square&color=2563EB&label=%E7%89%88%E6%9C%AC)](https://github.com/hackerjackL/katie/releases)
[![AtomGit 镜像](https://img.shields.io/badge/AtomGit-%E9%95%9C%E5%83%8F-0891B2?style=flat-square)](https://atomgit.com/lhwLHWjackL/katie)
[![系统](https://img.shields.io/badge/Windows%2010%20%2F%2011-x64-7C3AED?style=flat-square)](https://github.com/hackerjackL/katie/releases)
[![许可](https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF%E8%AF%81-MIT-059669?style=flat-square)](../LICENSE)

</div>

KaTie（咔贴）基于 MIT 许可的 [sniplite](https://github.com/MrTangLuyao/sniplite) 原生代码基线构建，保留其高性能 Windows 捕获、自绘 UI、贴图和标注引擎，并加入 KaTie 的品牌、默认工作流与便携发布改造，以及 GitHub / AtomGit 双源自动更新。

## 功能

- **区域截图**：`F1` 呼出，支持窗口/控件智能识别、八向缩放、选区旋转、像素级微调。
- **放大镜与取色**：4× 放大镜实时显示像素坐标、HEX/RGB，点击即可复制颜色。
- **完整标注**：矩形、椭圆、直线、箭头、画笔、马克笔、马赛克、文字、序号、聚光灯、放大镜等。
- **贴图**：`F3` 将剪贴板图片或 Unicode 文本贴到桌面；支持缩放、旋转、透明度、穿透和再次编辑。
- **历史记录**：截图与关闭的贴图共享有界历史，可快速恢复。
- **可视化热键**：托盘菜单打开首选项，点击快捷键字段直接录制，支持冲突检测与事务式更新。
- **Unicode**：中文、Emoji、组合字符和输入法文本均按 UTF-8 处理。
- **命令行**：支持脚本化截图、贴图、取色、导出和编辑。

## KaTie 自有增强

- **选区后自动复制原图**：进入标注前自动把未标注截图写入剪贴板；按 Esc 取消标注后原图仍保留。可在首选项 → 截图中关闭。
- **贴图智能吸附**：拖动贴图时自动吸附显示器工作区边缘、中心线以及其他贴图的边缘/中心，按住 Alt 可临时禁用。
- **贴图位置锁定**：右键贴图可锁定/解锁位置；锁定后禁止拖动、缩放和方向键移动。
- **新贴图默认不透明度**：可在首选项 → 贴图中设置，新建贴图直接使用该透明度。
- **单键标注工具**：R 矩形、E 椭圆、L 直线、P 画笔、M 马赛克、T 文字；W/A/S/D 仍保留方向微调。
- **Snipaste 式工作流**：F1 截图，F3 在遮罩中直接贴图，Enter/Ctrl+Enter 复制，Esc 取消。
- **Release 自动更新**：优先读取 GitHub Release，GitHub 不可达时自动回退到 AtomGit Release。下载后校验 SHA-256，便携版就地替换 `katie.exe` 并重启；可在 `katie.ini` 的 `auto_update` 或首选项中关闭。
- **原生极简 UI**：复用 sniplite 的自绘工具栏、属性栏、选区手柄和放大镜，不依赖 Electron、WebView 或 egui。
- **便携优先**：`portable_extreme` 单文件 release 约数百 KiB，无安装器、无运行时下载、无控制台窗口。
- **按需与低空闲**：原生消息循环、脏矩形合成、缓存图层和事件唤醒，避免持续轮询。

## 默认快捷键

| 快捷键 | 功能 |
| --- | --- |
| `F1` | 区域截图 |
| `Shift+F1` | 保存光标所在屏幕 |
| `F3` | 剪贴板图片/文本贴图；截图遮罩中直接贴出选区 |
| `Shift+F3` | 显示/隐藏全部贴图 |
| `Enter` / `Ctrl+Enter` | 复制当前选区并结束标注 |
| `Ctrl+C` | 复制当前选区 |
| `Ctrl+S` | 保存当前选区 |
| `Ctrl+T` | 贴出当前选区 |
| `Ctrl+Z` / `Ctrl+Y` | 撤销 / 重做 |
| `Space` | 编辑贴图 |
| `Esc` | 取消或关闭当前操作 |

快捷键可在托盘菜单的 **首选项 → 快捷键** 中修改。

## 下载

| 文件 | 说明 |
| --- | --- |
| `katie.exe` | 单文件免安装主程序 |
| `katie-portable.zip` | 便携包：`katie.exe`、`README.md`、`config.example.ini` |

- GitHub Releases：<https://github.com/hackerjackL/katie/releases>
- AtomGit Releases（国内镜像）：<https://atomgit.com/lhwLHWjackL/katie/releases>

解压即用，无需安装。默认配置保存在 `%APPDATA%\KaTie\katie.ini`，不会在桌面等目录留下文件；如需完全便携，把 `config.example.ini` 复制为 `katie.ini` 放在 `katie.exe` 旁即可优先使用它。偏好与工具状态会批量暂存，在关闭首选项或退出 KaTie 时一次写入。

## 自动更新

KaTie 会在后台检查新版本（启动 15 秒后检查一次，之后每天一次），发现新版本时弹出托盘通知。更新流程：

1. 先读取 GitHub Release 的最新稳定标签；失败则改问 AtomGit Release API。
2. 从同一来源获取该标签对应的 Release 元数据。
3. 下载 `katie.exe`，并按元数据校验文件大小与 SHA-256。
4. 原子替换当前可执行文件并重启 KaTie。

```powershell
.\katie.exe update --json                        # 检查更新（GitHub 优先，AtomGit 回退）
.\katie.exe update --source github --json        # 强制走 GitHub
.\katie.exe update --source atomgit --json       # 强制走 AtomGit
.\katie.exe update --install --json              # 下载、校验并安装
```

调试时可设置环境变量 `KATIE_UPDATE_FORCE_ATOMGIT=1` 强制走 AtomGit。`katie status --json` 也会返回 `update.auto` 与待安装的 `update.available` 标签。

## 构建免安装版本

需要 Zig 0.17.1。

```powershell
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

产物：

- `zig-out\bin\katie.exe` — 单文件免安装主程序
- 根目录 `katie.exe` — 便携脚本同步的根目录副本

推荐直接运行便携打包脚本：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\build-portable.ps1
```

同时生成：

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

## 测试与 CI

```powershell
zig fmt --check build.zig build.zig.zon src scripts
zig build test -Dedition=portable_extreme
zig build -Dedition=portable_extreme -Doptimize=ReleaseFast
```

GitHub Actions 的 Windows Runner 会执行格式检查、上游与 KaTie 单元测试、release 构建、便携打包，并上传 `katie-portable.zip`。

真实热键冒烟测试（会临时注册 F1，请先关闭其他 KaTie 实例）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\smoke-hotkey.ps1
```

性能基准（默认 DXGI，可加 `-Backend gdi` 对比）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\benchmark.ps1 -Runs 10 -Warmup 2
```

最新实测数据保存在 [`benchmark-results.json`](benchmark-results.json)，重新跑分后运行 `python scripts/generate-brand.py` 即可刷新图表。

![KaTie 截图性能](assets/katie-performance-light.svg)

命令行自检：

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe status --json
.\zig-out\bin\katie.exe quit
```

## 项目结构

```text
src/
├── main.zig                 # 共享核心 C ABI
├── core/                    # 配置、快捷键、CLI、INI、事件、更新状态机
├── capture/                 # 截图状态机、选区、放大镜、贴图、历史
├── editor/                  # 标注图元、历史、文字、工具
├── graphics/                # CPU/SIMD 像素、绘制、变换、PNG
├── ui/                      # 自绘工具栏、属性栏、首选项、图标
├── platform/windows/        # Win32 宿主、DXGI/GDI/WGC、剪贴板、贴图、更新器
└── record/                  # 录屏与 GIF
```

## 设计参考

- [Snipaste](https://snipaste.com/)：F1/F3 工作流、贴图交互与截图工具布局。
- [sniplite](https://github.com/MrTangLuyao/sniplite)：KaTie 的直接代码基线，MIT 许可。
- [ksnip](https://github.com/ksnip/ksnip)：截图标注工具栏与动作组织。
- [Snow Shot](https://github.com/mg-chao/snow-shot)：浮动工具面板、主题色与选区工具呈现。

## 作者

由 lhwLHWjackL 维护 — [AtomGit](https://atomgit.com/lhwLHWjackL) · [GitHub](https://github.com/hackerjackL) · <1832259@aliyun.com>

## 许可

KaTie 继承 sniplite 的 [MIT License](../LICENSE)。上游版权与修改说明见 [NOTICE.md](../NOTICE.md)。

KaTie 的 Logo、图标与品牌视觉均为原创设计，详见 [NOTICE.md](../NOTICE.md)。
