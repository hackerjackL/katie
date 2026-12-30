# 咔贴 KaTie

![KaTie light geek logo](docs/assets/katie-logo-light.svg)

> 一咔即贴。原生、轻量、免安装的 Windows 截图、贴图与标注工具。

KaTie 基于 MIT 许可的 [sniplite](https://github.com/MrTangLuyao/sniplite) 原生代码基线构建，保留其高性能 Windows 捕获、自绘 UI、贴图和标注引擎，并加入 KaTie 的品牌、默认工作流与便携发布改造。

## 功能

- **区域截图**：F1 呼出，支持窗口/控件智能识别、八向缩放、选区旋转、像素级微调。
- **放大镜与取色**：4× 放大镜实时显示像素坐标、HEX/RGB，点击即可复制颜色。
- **完整标注**：矩形、椭圆、直线、箭头、画笔、马克笔、马赛克、文字、序号、聚光灯、放大镜等。
- **贴图**：F3 将剪贴板图片或 Unicode 文本贴到桌面；支持缩放、旋转、透明度、穿透和再次编辑。
- **历史记录**：截图与关闭的贴图共享有界历史，可快速恢复。
- **可视化热键**：托盘菜单打开首选项，点击快捷键字段直接录制，支持冲突检测与事务式更新。
- **Unicode**：中文、Emoji、组合字符和输入法文本均按 UTF-8 处理。
- **命令行**：支持脚本化截图、贴图、取色、导出和编辑。

## KaTie 自有增强

- **选区后自动复制原图**：进入标注前自动把未标注截图写入剪贴板；按 Esc 取消标注后原图仍保留。
- **自动复制开关**：可在首选项 → 截图中关闭或恢复“进入标注前自动复制原图”。
- **贴图智能吸附**：拖动贴图时自动吸附显示器工作区边缘、中心线以及其他贴图的边缘/中心，按住 Alt 可临时禁用。
- **贴图位置锁定**：右键贴图可锁定/解锁位置；锁定后禁止拖动、缩放和方向键移动。
- **新贴图默认不透明度**：可在首选项 → 贴图中设置，新建贴图直接使用该透明度。
- **单键标注工具**：R 矩形、E 椭圆、L 直线、P 画笔、M 马赛克、T 文字；W/A/S/D 仍保留方向微调。
- **Snipaste 式工作流**：F1 截图，F3 在遮罩中直接贴图，Enter/Ctrl+Enter 复制，Esc 取消。
- **Release 自动更新**：启动后后台检查新版本，优先读取 GitHub Release；GitHub 不可达时自动回退到 AtomGit Release（面向国内网络环境）。下载后校验 SHA-256，便携版可就地替换 `katie.exe` 并自动重启。可在首选项或 `katie.ini` 的 `auto_update` 中关闭自动检查。
- **原生极简 UI**：复用 sniplite 的自绘工具栏、属性栏、选区手柄和放大镜，不依赖 egui、Electron 或 WebView。
- **便携优先**：`portable_extreme` 单文件 release 约数百 KiB，无安装器、无运行时下载、无控制台窗口。
- **按需与低空闲**：原生消息循环、脏矩形合成、缓存图层和事件唤醒，避免持续轮询。

## 默认快捷键

| 快捷键 | 功能 |
| --- | --- |
| **F1** | 区域截图 |
| **Shift+F1** | 保存光标所在屏幕 |
| **F3** | 剪贴板图片/文本贴图；截图遮罩中直接贴出选区 |
| **Shift+F3** | 显示/隐藏全部贴图 |
| **Enter / Ctrl+Enter** | 复制当前选区并结束标注 |
| **Ctrl+C** | 复制当前选区 |
| **Ctrl+S** | 保存当前选区 |
| **Ctrl+T** | 贴出当前选区 |
| **Ctrl+Z / Ctrl+Y** | 撤销 / 重做 |
| **Space** | 编辑贴图 |
| **Esc** | 取消或关闭当前操作 |

快捷键可在托盘菜单的 **Preferences → Hotkeys** 中修改。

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

生成：

- `dist\katie-portable.zip`
- `dist\katie-portable\katie.exe`
- `dist\katie-portable\README.md`
- `dist\katie-portable\config.example.ini`

配置使用 exe 旁的 `katie.ini`，便携目录保持可写即可。可将 `config.example.ini` 复制为 `katie.ini` 后修改。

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

![KaTie capture performance](docs/assets/katie-performance-light.svg)

命令行自检：

```powershell
.\zig-out\bin\katie.exe capture --full --out .\dist\katie-selftest.png
.\zig-out\bin\katie.exe version
.\zig-out\bin\katie.exe quit
```

检查或安装更新：

```powershell
.\katie.exe update --json
.\katie.exe update --install --json
```

调试时可设置环境变量 `KATIE_UPDATE_FORCE_ATOMGIT=1`，跳过 GitHub 直接走 AtomGit 回退路径。

## 项目结构

```text
src/
├── main.zig                 # 共享核心 C ABI
├── core/                    # 配置、快捷键、CLI、INI、事件
├── capture/                 # 截图状态机、选区、放大镜、贴图、历史
├── editor/                  # 标注图元、历史、文字、工具
├── graphics/                # CPU/SIMD 像素、绘制、变换、PNG
├── ui/                      # 自绘工具栏、属性栏、首选项、图标
├── platform/windows/        # Win32 宿主、DXGI/GDI/WGC、剪贴板、贴图
└── record/                  # 录屏与 GIF
```

## 设计参考

- [Snipaste](https://snipaste.com/)：F1/F3 工作流、贴图交互与截图工具布局。
- [sniplite](https://github.com/MrTangLuyao/sniplite)：KaTie 的直接代码基线，MIT 许可。
- [ksnip](https://github.com/ksnip/ksnip)：截图标注工具栏与动作组织。
- [Snow Shot](https://github.com/mg-chao/snow-shot)：浮动工具面板、主题色与选区工具呈现。

## 许可

KaTie 继承 sniplite 的 [MIT License](LICENSE)。上游版权与修改说明见 [NOTICE.md](NOTICE.md)。
