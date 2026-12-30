# KaTie 0.2.0 — 咔贴首个正式版

> 一咔即贴。原生、轻量、免安装的 Windows 截图、贴图与标注工具。

## 本版亮点

- 基于 MIT 许可的 sniplite 原生代码基线，使用 Win32 自绘界面与 DXGI/GDI 截图管线。
- F1 区域截图、F3 贴图、Enter/Ctrl+Enter 复制、Esc 取消，完整对齐 Snipaste 工作流。
- 矩形、椭圆、直线、箭头、画笔、马克笔、马赛克、文字、序号、聚光灯、放大镜等标注工具。
- 选区进入标注前自动复制原图，可在首选项 → 截图关闭或恢复。
- 拖动贴图时自动吸附显示器工作区边缘与中心线，按住 Alt 可临时禁用。
- 新贴图默认不透明度可配置。
- 单键标注工具别名：R 矩形、E 椭圆、L 直线、P 画笔、M 马赛克、T 文字。
- 中文、Emoji、输入法文本、Unicode 与便携 INI 配置完整支持。
- 便携 extreme 版单文件约 800 KiB，无控制台窗口、无安装器。

## 下载

- `katie-portable.zip`：解压即用，包含 `katie.exe`、`README.md`、`config.example.ini`
- `katie.exe`：单文件免安装主程序

## 验证

- 63 个 Zig 单元测试全部通过
- 真实 F1/Esc 全局热键冒烟通过
- 真实剪贴板自动复制冒烟通过
- 真实贴图边缘吸附冒烟通过
- 2560×1600 全屏 CLI 基准：DXGI 平均约 164ms，GDI 平均约 273ms

## 许可与致谢

KaTie 继承 sniplite 的 MIT License。上游版权与修改说明见仓库内 `NOTICE.md`。
